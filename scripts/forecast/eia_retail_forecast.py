#!/usr/bin/env python3
"""Internal one-to-four-week PADD retail-price distributions from EIA-17.

Select one complete retained weekly tape by its actual capture cutoff. Three
explicit models use the same fixed training window and report their own
historical errors. No observation is filled, rescaled or clamped. These are
unregistered model outputs, not timestamped ledger submissions or skill claims.
"""
import argparse
import datetime as dt
from decimal import Decimal, InvalidOperation
from fractions import Fraction
import json
import math
import sys

import eia_market_rights as market
import eia_vintages as eia
import forl_forecast as ff

SOURCE = "SRC:EIA-17"
VERSION = "forl.eia.retail-forecast@1"
LEVELS = [f"{n / 100:.2f}" for n in range(5, 100, 5)]
PADD_REGIONS = {f"R{n}0": f"PADD {n}" for n in range(1, 6)}
UNITS = {"Dollars per Gallon", "$/GAL"}
SEASON_WEEKS = 52
MINIMUM_ERRORS = 100
WEEK = dt.timedelta(days=7)
YEAR = SEASON_WEEKS * WEEK


def unsupported(detail, **context):
    raise ff.Refused(902, "input_schema_unsupported", 5, detail=detail, **context)


def instant(value):
    try:
        return ff.epoch(value)
    except (ValueError, TypeError):
        unsupported("as-of must be an explicit UTC instant")


def number(value):
    """Bound decimal expansion before exact arithmetic, preserving its value."""
    try:
        decimal = Decimal(value)
        if not decimal.is_finite() or abs(decimal.as_tuple().exponent) > 1000 or len(decimal.as_tuple().digits) > 1000:
            unsupported("retail value exceeds the supported finite decimal representation")
        return Fraction(decimal)
    except (InvalidOperation, ValueError, TypeError):
        unsupported("retail value must be a finite decimal")


def decimal_text(value):
    """An exact decimal for a terminating rational, without context rounding.

    Decimal source values, differences and the fixed type-7 quantiles all have
    denominators containing only factors of two and five.
    """
    numerator, denominator = value.numerator, value.denominator
    twos = fives = 0
    while denominator % 2 == 0:
        denominator //= 2
        twos += 1
    while denominator % 5 == 0:
        denominator //= 5
        fives += 1
    if denominator != 1:
        unsupported("model result has a nonterminating decimal representation")
    places = max(twos, fives)
    scaled = abs(numerator) * 2 ** (places - twos) * 5 ** (places - fives)
    digits = str(scaled).zfill(places + 1)
    if places:
        digits = (digits[:-places] + "." + digits[-places:]).rstrip("0").rstrip(".")
    return ("-" if numerator < 0 else "") + digits


def empirical_quantile(sorted_values, probability):
    position = (len(sorted_values) - 1) * probability
    lower = position.numerator // position.denominator
    upper = min(lower + 1, len(sorted_values) - 1)
    return sorted_values[lower] + (position - lower) * (sorted_values[upper] - sorted_values[lower])


def selected_series(rows, series):
    chosen = [row for row in rows if row["series"] == series]
    if not chosen:
        raise ff.Refused(506, "input_missing_or_unreadable", 5,
                         detail="selected retail series is absent from the archived query", series=series)
    identity, unit = chosen[0]["dimensions"], chosen[0]["unit"]
    if identity["duoarea"] not in PADD_REGIONS or unit not in UNITS:
        unsupported("F7r requires a published PADD retail series in USD per gallon")
    points = {}
    for row in chosen:
        if (row["dimensions"] != identity or row["unit"] != unit
                or row["frequency"] != "weekly" or row["observation_kind"] != "WeeklyRetailPrice"):
            unsupported("selected retail series changes identity, units or observation meaning")
        try:
            day = dt.date.fromisoformat(row["period"])
        except (ValueError, TypeError):
            unsupported("retail period must be an ISO calendar date")
        if day in points:
            unsupported("selected retail series contains duplicate weeks")
        points[day] = None if row["value"] is None else number(row["value"])
    return points, identity, unit


def training_window(points, cutoff, history_weeks):
    anchor = max(points)
    if instant(str(anchor) + "T00:00:00Z") > cutoff:
        raise ff.Refused(510, "lookahead_violation", 3, subcase="observation",
                         detail="retail payload contains an observation after its decision cutoff")
    try:
        first_target = anchor + WEEK
        training_start = anchor - (history_weeks - 1) * WEEK
        support_start = training_start - YEAR
        last_target = anchor + 4 * WEEK
    except OverflowError:
        unsupported("retail observation dates cannot support the forecast window")
    if instant(str(first_target) + "T00:00:00Z") <= cutoff:
        raise ff.Refused(510, "lookahead_violation", 3, subcase="observation",
                         detail="retail anchor is too old for one-to-four-week forecasts after this cutoff")
    off_grid = [str(day) for day in sorted(points) if day >= support_start and (anchor - day).days % 7]
    if off_grid:
        unsupported("retail observations do not share one seven-day reporting grid", off_grid_periods=off_grid)
    required = [support_start + offset * WEEK for offset in range(history_weeks + SEASON_WEEKS)]
    gaps = [{"period": str(day), "reason": "ObservationAbsent" if day not in points else "PublisherValueMissing"}
            for day in required if points.get(day) is None]
    if gaps:
        raise ff.Refused(506, "input_missing_or_unreadable", 5,
                         detail="retail models require complete weekly training and seasonal operands",
                         missing_periods=gaps)
    return anchor, training_start, support_start, last_target


def predictions(points, anchor, training_start, history_weeks):
    rows = []
    levels = [Fraction(level) for level in LEVELS]
    for horizon in range(1, 5):
        target = anchor + horizon * WEEK
        errors = {name: [] for name in ("RandomWalk", "SeasonalNaive", "SeasonalRandomWalk")}
        origins = [training_start + offset * WEEK for offset in range(history_weeks - horizon)]
        for origin in origins:
            endpoint = origin + horizon * WEEK
            errors["RandomWalk"].append(points[endpoint] - points[origin])
            errors["SeasonalNaive"].append(points[endpoint] - points[endpoint - YEAR])
            errors["SeasonalRandomWalk"].append((points[endpoint] - points[origin])
                                                - (points[endpoint - YEAR] - points[origin - YEAR]))
        bases = {"RandomWalk": points[anchor], "SeasonalNaive": points[target - YEAR],
                 "SeasonalRandomWalk": points[anchor] + points[target - YEAR] - points[anchor - YEAR]}
        models = {}
        for name, residuals in errors.items():
            if len(residuals) < MINIMUM_ERRORS:
                raise ff.Refused(506, "input_missing_or_unreadable", 5,
                                 detail="fewer than 100 historical model errors", model=name, horizon=horizon)
            ordered = sorted(residuals)
            values = [decimal_text(bases[name] + empirical_quantile(ordered, p)) for p in levels]
            models[name] = {"base_point": decimal_text(bases[name]), "median": values[9], "values": values,
                            "n": len(residuals), "error_origins": {"first": str(origins[0]), "last": str(origins[-1])},
                            "source_policy": market.source_policy(SOURCE)}
        rows.append({"horizon_weeks": horizon, "anchor_period": str(anchor), "target_period": str(target),
                     "models": models, "observation_kind": "ModeledRetailPrice"})
    return rows


def forecast(url, ledger, store, cutoff, series, *, history_weeks=260, visibility="Internal"):
    """Recompute one unregistered model output from an observed information set."""
    market.require_internal(SOURCE, visibility)
    if not market.identifier(series):
        unsupported("select an explicit retail series identifier")
    if type(history_weeks) is not int or not 104 <= history_weeks <= 520:
        unsupported("history-weeks must be an integer from 104 through 520")
    at = instant(cutoff)
    if at > instant(ff.iso(ff.now())):
        raise ff.Refused(510, "lookahead_violation", 3, detail="retail decision cutoff is in the future")
    snapshot = eia.as_of(url, SOURCE, ledger, store, cutoff, visibility=visibility)
    points, dimensions, unit = selected_series(snapshot["rows"], series)
    anchor, training_start, support_start, last_target = training_window(points, at, history_weeks)
    # The catalogue's standing grant for EIA's own-survey retail observations
    # covers Fit. This code never consults or widens an EIA-15 Analyze grant.
    fit = {"decision": "Permit", "source_id": SOURCE, "action": "Fit", "checked_utc": ff.iso(ff.now()),
           "basis": {"kind": "PublicDomain", "reference": "EIA own-survey retail (17 U.S.C. §105)"},
           "visibility": "Internal"}
    result = {"schema": "forl.eia.retail-forecast.v1", "model_version": VERSION,
              "status": "UnregisteredModelOutput", "source_id": SOURCE, "query_url": url,
              "as_of": cutoff, "series": series, "dimensions": dimensions, "unit": unit,
              "region": PADD_REGIONS[dimensions["duoarea"]], "archive": snapshot["archive"],
              "parser": snapshot["parser"], "availability_basis": snapshot["availability_basis"],
              "fit_authorization": fit,
              "parameters": {"history_weeks": history_weeks, "season_weeks": SEASON_WEEKS,
                             "minimum_errors": MINIMUM_ERRORS},
              "history": {"support_start": str(support_start), "support_end": str(anchor),
                          "training_start": str(training_start), "observations": history_weeks + SEASON_WEEKS},
              "distribution": {"representation": "quantiles", "levels": LEVELS,
                               "interpolation": "LinearQuantile", "tails": "EndpointAtoms", "support": "Real",
                               "empirical_quantile": "HyndmanFanType7"},
              "model_meaning": {"RandomWalk": "last price plus empirical horizon-specific changes",
                                "SeasonalNaive": "price 52 weeks before target plus empirical seasonal errors",
                                "SeasonalRandomWalk": "last price plus last year's same-horizon change, plus own errors"},
              "last_target_period": str(last_target), "qualification_asserted": False,
              "rows": predictions(points, anchor, training_start, history_weeks)}
    return market.label_result(result, SOURCE, snapshot["use_authorization"])


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    for name in ("url", "ledger", "store", "as-of", "series"):
        parser.add_argument("--" + name, required=True)
    parser.add_argument("--history-weeks", type=int, default=260)
    parser.add_argument("--visibility", choices=("Internal", "Public"), default="Internal")
    for name in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + name, type=float)
    args = parser.parse_args(argv)
    try:
        if any(value is None or not math.isfinite(value) or value <= 0
               for value in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        result = forecast(args.url, args.ledger, args.store, args.as_of, args.series,
                          history_weeks=args.history_weeks, visibility=args.visibility)
        print(json.dumps(result, sort_keys=True, indent=1))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
