"""WK0 monthly F4 observations and forecasts from the archived Form EIA-814 editions."""
import os
from decimal import Decimal
from fractions import Fraction
import argparse
import json
import math
import sys
import re

import eia_workbook_archive as archive
import forl_forecast as ff
from monthly_rin_models import distance, horizon as month_horizon, month


SOURCE = "SRC:EIA-08"
FORMAT = archive.FORMAT
MODEL = {"kind": "ModelVersion", "id": "forl-wk0-f4-empirical-months:v1"}
MODEL_FIELDS = ("method", "point", "n", "anchor_month", "target_month", "horizon_months", "history")
METRICS = ("heavy", "sour", "heavy_and_sour")


def company():
    try:
        import eia_company_imports
    except ImportError as exc:
        raise ff.Refused(506, "input_missing_or_unreadable", 5,
                         detail="F4 requires the monthly EIA-814 workbook reader") from exc
    return eia_company_imports


def unsupported(detail):
    raise ff.Refused(902, "input_schema_unsupported", 5, detail=detail)


def series_name(q):
    return (f"EIA-814 reported crude volume share; {q['region']}; {q['geography']}; {q['quality_metric']}; "
            f"heavy API < {q['heavy_below_api']}; sour sulfur wt% > {q['sour_above_pct']}")


def validate(q):
    c = company()
    target = month(q.get("target_month"))
    if (q.get("family") != "F4" or q.get("source_id") != SOURCE or q.get("input_format") != FORMAT
            or q.get("visibility") != "Public" or q.get("region_kind") != "PADD" or q.get("region") not in c.PADD
            or q.get("aggregation") != "monthly" or q.get("unit") != "fraction"
            or q.get("quantity") != "volume fraction" or q.get("support") != "[0, 1]"
            or q.get("geography") not in ("entry", "processing") or q.get("quality_metric") not in METRICS
            or q.get("vintage_rule") != "FirstRelease" or q.get("horizon") != month_horizon(q["target_month"])
            or "target_week" in q or type(q.get("decimals")) is not int or not 0 <= q["decimals"] <= 18):
        unsupported("F4 requires a public PADD, exact monthly horizon, declared geography, metric and fraction unit")
    try:
        deadline = ff.epoch(q.get("release_due"))
    except (TypeError, ValueError):
        unsupported("F4 requires an explicit UTC release cutoff")
    if deadline <= ff.epoch(q["horizon"]["end"]):
        unsupported("F4 release cutoff must follow the reporting month")
    c.declared_cut(q.get("heavy_below_api"), "API")
    c.declared_cut(q.get("sour_above_pct"), "sulfur")
    periods = q.get("history_months")
    if (not isinstance(periods, list) or not periods or any(month(p) >= target for p in periods)
            or periods != sorted(set(periods)) or q.get("input_urls") != [c.source_url(p) for p in periods]
            or q.get("series") != series_name(q)):
        unsupported("F4 requires the declared series and increasing distinct pre-target history months and URLs")


def capture_url(url, source_id, log_path, store):
    c = company()
    pattern = re.escape(c.LANDING) + r"archive/([0-9]{4})/\1_([0-9]{2})/data/import\.xlsx"
    found = re.fullmatch(pattern, url) if isinstance(url, str) else None
    if not found or source_id != SOURCE or os.path.basename(log_path) != "inputs.jsonl":
        unsupported("native F4 capture requires a dated EIA-814 monthly workbook URL")
    return c.fetch_input(os.path.dirname(log_path), store, found[1] + "-" + found[2])


def verify_locator(q, loc):
    c = company()
    if (loc.get("format") != FORMAT or loc.get("parser") != c.PARSER or loc.get("source_id") != SOURCE
            or loc.get("url") not in [*q["input_urls"], c.source_url(q["target_month"])]):
        unsupported("EIA-814 archive identity differs from its question")
    if (loc.get("http_status"), loc.get("time_basis"), loc.get("availability_basis"), loc.get("payload_kind")) != (
            200, "response_complete", "FirstFetch", "ObservedPayload"):
        raise ff.Refused(510, "lookahead_violation", 3, detail="EIA-814 requires a completed first-fetch receipt")


def observed_share(q, period, loc, data, cache):
    c = company()
    verify_locator(q, loc)
    if loc["url"] != c.source_url(period):
        unsupported("F4 input edition does not match the reporting month")
    c.completed_month(period, loc["utc"])
    key = ("f4-share", loc["blake3"], period, q["region"], q["geography"], q["heavy_below_api"], q["sour_above_pct"])
    if key not in cache:
        if type(loc.get("bytes")) is not int or len(data) != loc["bytes"] or ff.b3(data) != loc["blake3"]:
            raise ff.Refused(505, "digest_mismatch", 8, detail="EIA-814 bytes differ from the archived edition")
        report = c.quality_shares(data, period, q["region"], q["geography"], q["heavy_below_api"], q["sour_above_pct"])
        cache[key] = report["shares"]
    value = cache[key][q["quality_metric"]]["share_of_all_receipts"]
    return Fraction(value) if value is not None else None


def history(q, cache):
    validate(q)
    if len(q.get("inputs", ())) != len(q["history_months"]):
        unsupported("each F4 history month requires its selected archived edition")
    series = []
    for period, loc in zip(q["history_months"], q["inputs"]):
        value = observed_share(q, period, loc, cache[loc["blake3"]], cache)
        if value is None:
            raise ff.Refused(506, "input_missing_or_unreadable", 5, period=period,
                             detail="declared historical EIA-814 share is unresolved or has zero denominator")
        series.append((month(period), value))
    return series


def forecast(series, target, decimals, levels):
    """Persistence is a point mass; the entrant's grid is the empirical distribution of observed months."""
    anchor, last = series[-1]
    horizon = distance(month(target), anchor)
    if horizon < 1:
        unsupported("F4 target must follow each selected monthly observation")
    def rounded(x):
        # Round the exact rational directly, including ties to even.
        scale = 10 ** decimals
        n = round(x * scale)
        return format(Decimal(n).scaleb(-decimals), f".{decimals}f")
    ordered = sorted(x for _, x in series)
    grid = []
    for lv in levels:
        rank = Fraction(lv) * len(ordered)
        grid.append(rounded(ordered[-(-rank.numerator // rank.denominator) - 1]))
    meta = {"anchor_month": anchor.strftime("%Y-%m"), "target_month": target, "horizon_months": horizon,
            "history": [day.isoformat()[:7] for day, _ in series]}
    return {"Persistence": dict(meta, point=rounded(last), n=1, values=[rounded(last)] * len(levels),
                                method="point persistence of the latest declared monthly reported-volume share"),
            "Entrant": dict(meta, point=grid[len(grid)//2], n=len(series), values=grid,
                            method="nearest-rank empirical quantiles of the declared monthly reported-volume shares")}


def first_edition(q, ledger, store, cutoff):
    """Select the first observed target workbook even when its share is unresolved."""
    import eia_vintages as eia
    validate(q)
    period = q["target_month"]
    url = company().source_url(period)
    stamps = []
    for row in eia.read_receipts(ledger.p("inputs.jsonl")):
        if (row.get("source_id"), row.get("url"), row.get("format")) == (SOURCE, url, FORMAT):
            try:
                stamp = ff.epoch(row.get("utc"))
            except (TypeError, ValueError):
                unsupported("malformed EIA-814 completion time")
            if stamp <= cutoff:
                stamps.append((stamp, row["utc"]))
    if not stamps:
        return None
    _, first = min(stamps)
    data, loc = company().verified_month(ledger.root, store, first, period)
    return observed_share(q, period, loc, data, {}), loc


def new_question(target, periods, region, geography, metric, heavy, sour, as_of, due, decimals):
    """Freeze the measure and information cutoff from the operator's explicit declarations."""
    c = company()
    created = ff.iso(ff.now())
    horizon = month_horizon(target)
    try:
        cutoff, deadline = ff.epoch(as_of), ff.epoch(due)
    except (ValueError, TypeError):
        unsupported("F4 requires UTC input and release cutoffs")
    if cutoff > ff.epoch(created) or deadline <= max(ff.epoch(created), ff.epoch(horizon["end"])):
        raise ff.Refused(510, "lookahead_violation", 3, detail="cutoff must be observed and release deadline prospective")
    q = {"family": "F4", "source_id": SOURCE, "input_format": FORMAT, "target_month": target,
         "history_months": list(periods), "input_urls": [c.source_url(p) for p in periods],
         "region": region, "region_kind": "PADD", "visibility": "Public", "geography": geography,
         "quality_metric": metric, "heavy_below_api": heavy, "sour_above_pct": sour, "decimals": decimals,
         "aggregate_basis": "crude receipts assigned to the declared PADD in reported company rows",
         "unit": "fraction", "aggregation": "monthly", "support": "[0, 1]", "horizon": horizon,
         "observable": "reported crude import volume share", "propkey": "reported_crude_import_share",
         "quantity": "volume fraction", "instance": "reporting month " + target,
         "vintage_rule": "FirstRelease", "baselines": ["Persistence"], "primary_baseline": "Persistence",
         "release": "Form EIA-814 monthly company imports for " + target,
         "cutoff_source": "declared", "cutoff_note": "Operator-declared decision deadline",
         "cutoff_pinned_utc": created, "inputs_as_of": as_of, "release_due": due}
    q["series"] = series_name(q)
    validate(q)
    q["qid"] = "F4-" + target + "-" + ff.b3(ff.canonical(q))[7:39]
    return {"schema": "forl.forecast.questions.v1", "frozen_utc": created,
            "inputs": [{"source_id": SOURCE, "url": url, "format": FORMAT} for url in q["input_urls"]],
            "questions": [q]}


def main(argv=None):
    parser = argparse.ArgumentParser(
        description="Create an F4 question JSON for WK0 build/register, or as a WK0 recurring round template.")
    for name in ("target-month", "region", "geography", "quality-metric", "heavy-below-api",
                 "sour-above-pct", "inputs-as-of", "release-due"):
        parser.add_argument("--" + name, required=True)
    parser.add_argument("--history-month", action="append", required=True,
                        help="earlier EIA-814 report month; repeat in chronological order")
    parser.add_argument("--decimals", type=int, default=6)
    for name in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + name, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        result = new_question(args.target_month, args.history_month, args.region, args.geography, args.quality_metric,
                              args.heavy_below_api, args.sour_above_pct, args.inputs_as_of, args.release_due,
                              args.decimals)
        print(json.dumps(result, sort_keys=True, indent=2))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
