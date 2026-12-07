#!/usr/bin/env python3
"""Replay weekly regional forecasts at successive historical decision times.

Each decision is at 00:00 UTC at least seven days before the target Friday.
The point-persistence benchmark forecasts the last visible value, as a point
mass. Its CRPS is its absolute error in the publisher's normalized unit.
The three WK0 quantile models use their production training function with
the information visible at each decision. The paired summaries compare the
seasonal-random-walk entrant to each benchmark on their common outcomes.
Central interval coverage, width and interval scores are reported separately
by effective model horizon, including when a delayed release ages the anchor.

A replay reads the archive but never registers a forecast or asserts skill.
Each source point identifies the first eligible archived table for that week.
Original public release times and completed capture times are separate modes.

  python scripts/forecast/wpsr_backtest.py --ledger forecasts/wk0 --store STORE \
    --series PET.W_NA_YUP_R30_PER.W --first-week 2017-09-01 --last-week 2017-09-22 \
    --lead-days 7 --as-of 2017-10-01T00:00:00Z --mode PubliclyAvailableAtTime \
    --cores 1 --mem-gb 1 --wall-min 2
"""
import argparse
from collections import defaultdict
import datetime as dt
from decimal import Decimal
from fractions import Fraction
import json
import math
import sys

import forl_forecast as ff
import wk0_calibration as calibration
import wk0_registrations as wk0
import wpsr_releases as wpsr


POINT = "PointPersistence"
DISTRIBUTIONS = ("Persistence", "SeasonalNaive", "Entrant")
MODELS = (POINT, *DISTRIBUTIONS)


def schedule(first_week, last_week, lead_days, as_of):
    first, last = wpsr.day(first_week), wpsr.day(last_week)
    if first.weekday() != 4 or last.weekday() != 4 or first > last:
        wpsr.unsupported("expected an inclusive range of Friday reporting weeks")
    if type(lead_days) is not int or not 7 <= lead_days < first.toordinal():
        wpsr.unsupported("each decision must precede the reporting week by using a lead of at least seven days")
    cutoff = wpsr.instant(as_of)
    if cutoff > wpsr.instant(ff.iso(ff.now())):
        raise ff.Refused(510, "lookahead_violation", 3, detail="evaluation cutoff is in the future")
    rows = []
    for offset in range(0, (last - first).days + 1, 7):
        target = first + dt.timedelta(days=offset)
        origin = str(target - dt.timedelta(days=lead_days)) + "T00:00:00Z"
        if wpsr.instant(origin) > cutoff:
            raise ff.Refused(510, "lookahead_violation", 3, detail="decision time is after the evaluation cutoff")
        rows.append((target, origin))
    return rows


def first_points(bundles, series, mode, as_of, last_week):
    """Index one evidence-backed, first-visible observation per reporting week."""
    groups = defaultdict(list)
    for bundle in bundles:
        if bundle["target_week"] <= last_week:
            groups[bundle["target_week"]].append(bundle)
    points = {}
    cutoff = wpsr.instant(as_of)
    for week, editions in sorted(groups.items()):
        times = [b["availability"]["latest"] if mode == "PubliclyAvailableAtTime" else b["captured_utc"]
                 for b in editions if any(row["series"] == series for row in b["rows"])]
        if not times:
            continue
        first = min(times, key=wpsr.instant)
        if wpsr.instant(first) > cutoff:
            continue
        # The selector rejects inconsistent captures, including a later capture
        # that conflicts with the proposed first release.
        edition = wpsr.select_verified(editions, week, first, mode, series=series)
        row, = [r for r in edition["rows"] if r["series"] == series]
        points[week] = {"value": row["value"], "visible_at": first, "bundle": edition["bundle"],
                        "release_label": edition["release_label"], "captured_utc": edition["captured_utc"]}
    return points


def predictions(history, target, decimals):
    if not history:
        return {name: {"status": "unavailable", "reason": "no prior observation visible at decision"} for name in MODELS}
    anchor, value = history[-1]
    forecasts = {POINT: {"status": "issued", "point": str(value), "quantiles": [str(value)] * len(wk0.LEVELS)}}
    # WK0 fits its last five years of errors, with another 52 weeks for the
    # seasonal operands. Gaps outside that support cannot influence the fit.
    lower = anchor.toordinal() - (365 * wk0.HISTORY_YEARS + 364)
    training = [(day, level) for day, level in history if day.toordinal() >= lower]
    if (training[-1][0] - training[0][0]).days != 7 * (len(training) - 1):
        reason = "missing reporting weeks in the WK0 training window"
    elif (target - anchor).days > 364:
        reason = "last-year target would be after the available anchor"
    else:
        try:
            fitted = wk0.models(training, anchor, target, 7, decimals)
        except ff.Refused as exc:
            if exc.code != 506:
                raise
            reason = exc.kw["detail"]
        else:
            for name in DISTRIBUTIONS:
                model = fitted[name]
                forecasts[name] = {"status": "issued", "point": model["point"], "quantiles": model["values"],
                                   "historical_errors": model["n"]}
            return forecasts
    forecasts.update({name: {"status": "unavailable", "reason": reason} for name in DISTRIBUTIONS})
    return forecasts


def calibration_by_horizon(rows, levels):
    """Compute coverage, sharpness and proper central interval scores on scored origins."""
    grouped = defaultdict(list)
    for row in rows:
        grouped[row["model_horizon_weeks"]].append(row)
    summaries = []
    for horizon in sorted(grouped, key=lambda h: h if h is not None else -1):
        origins = grouped[horizon]
        for name in MODELS:
            issued = 0
            scored = 0
            totals = {pct: [0, Fraction(0), Fraction(0)] for pct in calibration.COVERAGES}
            for origin in origins:
                forecast = origin["forecasts"][name]
                if forecast["status"] != "issued":
                    continue
                issued += 1
                if origin["observed_value"] is None:
                    continue
                scored += 1
                y = Fraction(origin["observed_value"])
                values = list(map(Fraction, forecast["quantiles"]))
                for pct, total in totals.items():
                    tail = Fraction(100 - pct, 200)
                    lo = calibration.quantile(levels, values, tail)
                    hi = calibration.quantile(levels, values, 1 - tail)
                    width = hi - lo
                    total[0] += int(lo <= y <= hi)
                    total[1] += width
                    total[2] += width + max(lo - y, y - hi, 0) / tail
            intervals = {}
            for pct, (hits, widths, scores) in totals.items():
                intervals[str(pct)] = {"hits": hits,
                                       "coverage": wk0.decimal_text(Fraction(hits, scored)) if scored else None,
                                       "mean_width": wk0.decimal_text(widths / scored) if scored else None,
                                       "mean_interval_score": wk0.decimal_text(scores / scored) if scored else None}
            summaries.append({"model": name, "model_horizon_weeks": horizon, "requested": len(origins),
                              "issued": issued, "scored": scored, "central_intervals": intervals})
    return summaries


def paired_summary(entrant, benchmark, count):
    weeks = sorted(entrant.keys() & benchmark.keys())
    n = len(weeks)
    if not n:
        return {"requested": count, "paired": 0, "mean_entrant_crps": None, "mean_benchmark_crps": None,
                "mean_entrant_minus_benchmark": None}
    left = sum(entrant[w] for w in weeks) / n
    right = sum(benchmark[w] for w in weeks) / n
    return {"requested": count, "paired": n, "mean_entrant_crps": wk0.decimal_text(left),
            "mean_benchmark_crps": wk0.decimal_text(right), "mean_entrant_minus_benchmark": wk0.decimal_text(left - right)}


def backtest(ledger, store, series, first_week, last_week, lead_days, as_of, mode):
    regions = {wpsr.series(n, padd): (n, padd) for n in wpsr.TABLES for padd in range(1, 6)}
    if series not in regions or mode not in wpsr.MODES:
        wpsr.unsupported("expected a supported WPSR regional series and explicit vintage mode")
    number, padd = regions[series]
    origins = schedule(first_week, last_week, lead_days, as_of)
    points = first_points(wpsr.releases(ledger, store), series, mode, as_of, last_week)
    inputs = [(wpsr.day(week), Decimal(row["value"]), wpsr.instant(row["visible_at"]))
              for week, row in points.items()]
    rows = []
    losses = {name: {} for name in MODELS}
    levels = [Fraction(p) for p in wk0.LEVELS]
    for target, origin in origins:
        cutoff = wpsr.instant(origin)
        history = [(day, val) for day, val, known in inputs if day < target and known <= cutoff]
        forecasts = predictions(history, target, 1 if number == 2 else 0)
        anchor = history[-1][0] if history else None
        observed = points.get(str(target))
        for name, forecast in forecasts.items():
            if forecast["status"] == "issued" and observed is not None:
                loss = wk0.grid_crps(levels, list(map(Fraction, forecast["quantiles"])), observed["value"])
                losses[name][target] = loss
                forecast["crps"] = wk0.decimal_text(loss)
        rows.append({"decision_at": origin, "target_week": str(target), "anchor_week": str(anchor) if anchor else None,
                     "history_weeks": len(history), "model_horizon_weeks": (target - anchor).days // 7 if anchor else None,
                     "observed_value": observed["value"] if observed else None, "forecasts": forecasts})
    summary = {}
    for name in MODELS:
        scored = losses[name]
        summary[name] = {"requested": len(rows), "issued": sum(r["forecasts"][name]["status"] == "issued" for r in rows),
                         "scored": len(scored), "mean_crps": wk0.decimal_text(sum(scored.values()) / len(scored)) if scored else None}
    return {"schema": "forl.wpsr.rolling-backtest.v1", "series": series, "region": f"PADD {padd}",
            "unit": "percent" if number == 2 else "thousand barrels", "lead_days": lead_days, "as_of": as_of,
            "mode": mode, "qualification_asserted": False, "contract": wk0.CONTRACT, "points": points,
            "origins": rows, "models": summary, "calibration_by_horizon": calibration_by_horizon(rows, levels),
            "entrant_vs_benchmark": {name: paired_summary(losses["Entrant"], losses[name], len(rows))
                                     for name in (POINT, "Persistence", "SeasonalNaive")}}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    for flag in ("ledger", "store", "series", "first-week", "last-week", "as-of"):
        parser.add_argument("--" + flag, required=True)
    parser.add_argument("--lead-days", required=True, type=int)
    parser.add_argument("--mode", required=True, choices=wpsr.MODES)
    for flag in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        report = backtest(args.ledger, args.store, args.series, args.first_week, args.last_week,
                          args.lead_days, args.as_of, args.mode)
        print(json.dumps(report, indent=1, sort_keys=True))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
