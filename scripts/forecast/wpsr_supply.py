#!/usr/bin/env python3
"""Compare stocks and refinery runs in each PADD for a single EIA reporting week.

  python3 scripts/forecast/wpsr_supply.py --ledger LEDGER --store STORE \
    --week 2017-09-01 --mode PubliclyAvailableAtTime --as-of 2017-09-09T00:00:00Z \
    --cores 1 --mem-gb 1 --wall-min 1

Add --baseline-week YYYY-MM-DD and --baseline-as-of UTC to compare two profiles.
The change in crude cover is split by first changing stocks at the baseline run
rate, then changing the run rate at the ending stock level. This is arithmetic
attribution; the order is explicit and carries no causal claim.

Capture WPSR tables 2, 4, 5 and 6 with wpsr_releases.py. Separate captures of
the same edition can supply different tables at different times. Only evidence
visible by the common cutoff is used. Stocks are reported period-end levels in
thousand barrels; runs are weekly averages in thousand barrels per day. The
derived crude-stock-to-runs ratio describes the whole PADD's commercial stocks
at that week's crude input rate. It does not estimate days a site can operate.
"""
import argparse
from fractions import Fraction
import json
import math
import sys

import forl_forecast as ff
import wpsr_releases as wpsr
import wpsr_throughput as runs


STOCKS = {4: "commercial_crude_excluding_spr", 5: "total_motor_gasoline", 6: "distillate_fuel_oil"}
AREAS = tuple(f"PADD {padd}" for padd in range(1, 6))


def days_2dp(days):
    hundredths = round(100 * days)
    whole, cents = divmod(abs(hundredths), 100)
    return f"{'-' if hundredths < 0 else ''}{whole}.{cents:02}"


def crude_cover(stock, rate):
    if stock is None or rate is None:
        return {"status": "missing_input", "exact_days": None, "days_2dp": None}
    if Fraction(rate) == 0:
        return {"status": "zero_crude_input_rate", "exact_days": None, "days_2dp": None}
    ratio = Fraction(stock) / Fraction(rate)
    return {"status": "available", "exact_days": str(ratio), "days_2dp": days_2dp(ratio)}


def regional_stocks(bundles, number, week, as_of, mode):
    # The verified stock parser admits either all five PADDs for a table or none.
    target = wpsr.select_verified(bundles, week, as_of, mode, series=wpsr.series(number, 1))
    if target is None:
        return None, {}
    series = {wpsr.series(number, i): f"PADD {i}" for i in range(1, 6)}
    rows = [row for row in target["rows"] if row["series"] in series]
    if len(rows) != 5 or {row["region"] for row in rows} != set(AREAS):
        wpsr.unsupported("selected stock series lacks the complete PADD breakdown")
    levels = {}
    for row in rows:
        if (series[row["series"]] != row["region"] or row["period"] != week or
                row["unit"] != "thousand barrels" or row["observation_kind"] != "PeriodEndStock"):
            wpsr.unsupported("verified stock period, region, units or observation kind differs")
        levels[row["region"]] = row["value"]
    tables = {row["table"] for row in rows}
    receipts = [r for r in target["evidence"]["payloads"] if r["table"] in tables]
    if len(tables) != 1 or len(receipts) != 1:
        wpsr.unsupported("stock series must identify exactly one publisher table")
    provenance = {key: target[key] for key in ("release_label", "release_date", "captured_utc", "availability", "bundle")}
    provenance["publisher_table"] = {k: receipts[0][k] for k in ("url", "bytes", "blake3")}
    return provenance, levels


def supply_from_verified(inventory, store, week, as_of, mode):
    runs.check_cutoff(as_of, mode)
    if wpsr.day(week).weekday() != 4:
        wpsr.unsupported("supply comparison requires a Friday reporting date")
    bundles = [b for b in inventory if b["target_week"] == week]
    flow = runs.from_verified(bundles, store, week, as_of, mode)
    sources = {"refinery_runs": None}
    levels = {name: {} for name in STOCKS.values()}
    if flow is not None:
        sources["refinery_runs"] = {k: flow[k] for k in ("release_label", "release_date", "captured_utc",
                                                          "availability", "bundle", "publisher_table")}
    for number, name in STOCKS.items():
        sources[name], levels[name] = regional_stocks(bundles, number, week, as_of, mode)
    missing = [name for name, evidence in sources.items() if evidence is None]
    if len(missing) == len(sources):
        raise ff.Refused(510, "lookahead_violation", 3, week=week, subcase="vintage_not_observed",
                         detail="no PADD supply observations visible by the cutoff")
    regions = {}
    for region in AREAS:
        rates = flow["regions"][region] if flow is not None else None
        stocks = {name: series.get(region) for name, series in levels.items()}
        ratio = crude_cover(stocks["commercial_crude_excluding_spr"], rates["crude_inputs"] if rates else None)
        regions[region] = {"reported_rates": rates, "reported_stocks_thousand_barrels": stocks,
                           "commercial_crude_stock_to_runs": ratio}
    return {"schema": "forl.wpsr.regional-supply.v1", "source_id": wpsr.SOURCE,
            "week": week, "mode": mode, "as_of": as_of,
            "provenance": wpsr.provenance_of(s["publisher_table"]["url"] for s in sources.values() if s is not None),
            "reported_rate_units": runs.UNITS, "regions": regions, "sources": sources,
            "coverage": "partial" if missing else "complete", "missing_inputs": missing,
            "derived_indicator": "regional commercial crude stock excluding SPR divided by weekly average regional crude inputs",
            "qualification_asserted": False}


def supply(ledger, store, week, as_of, mode):
    return supply_from_verified(wpsr.releases(ledger, store), store, week, as_of, mode)


def compare_regions(before, after):
    first_stocks = before["reported_stocks_thousand_barrels"]
    last_stocks = after["reported_stocks_thousand_barrels"]
    first_run = (before["reported_rates"] or {}).get("crude_inputs")
    last_run = (after["reported_rates"] or {}).get("crude_inputs")
    deltas = {}
    for key in STOCKS.values():
        older, newer = first_stocks[key], last_stocks[key]
        deltas[key] = str(Fraction(newer) - Fraction(older)) if older is not None and newer is not None else None
    run_change = None
    if first_run is not None and last_run is not None:
        run_change = str(Fraction(last_run) - Fraction(first_run))
    first_crude = first_stocks["commercial_crude_excluding_spr"]
    last_crude = last_stocks["commercial_crude_excluding_spr"]
    components = rounded = None
    if None in (first_crude, last_crude, first_run, last_run):
        status = "missing_input"
    elif not Fraction(first_run) or not Fraction(last_run):
        status = "zero_crude_input_rate"
    else:
        baseline = Fraction(first_crude) / Fraction(first_run)
        stocked = Fraction(last_crude) / Fraction(first_run)
        ending = Fraction(last_crude) / Fraction(last_run)
        components = {"stock_change_at_baseline_run": str(stocked - baseline),
                      "run_change_at_ending_stock": str(ending - stocked),
                      "total_change": str(ending - baseline)}
        rounded = {key: days_2dp(Fraction(value)) for key, value in components.items()}
        status = "available"
    return {"stock_changes_thousand_barrels": deltas, "crude_input_rate_change_thousand_barrels_per_day": run_change,
            "cover_change_status": status, "cover_change_days": components, "cover_change_days_2dp": rounded}


def compare(ledger, store, baseline_week, baseline_as_of, week, as_of, mode):
    if wpsr.day(baseline_week) >= wpsr.day(week):
        wpsr.unsupported("baseline reporting week must precede the comparison week")
    if wpsr.instant(baseline_as_of) > wpsr.instant(as_of):
        raise ff.Refused(510, "lookahead_violation", 3, detail="baseline cutoff follows the comparison cutoff")
    inventory = wpsr.releases(ledger, store)
    baseline = supply_from_verified(inventory, store, baseline_week, baseline_as_of, mode)
    current = supply_from_verified(inventory, store, week, as_of, mode)
    regions = {region: compare_regions(baseline["regions"][region], current["regions"][region]) for region in AREAS}
    return {"schema": "forl.wpsr.regional-supply-comparison.v1", "source_id": wpsr.SOURCE,
            "baseline": baseline, "current": current, "changes": regions, "mode": mode,
            "change_convention": "ending minus baseline",
            "cover_change_order": "change stock holding baseline crude runs, then change runs holding ending stock",
            "qualification_asserted": False}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    for flag in ("ledger", "store", "week", "as-of"):
        parser.add_argument("--" + flag, required=True)
    parser.add_argument("--mode", choices=wpsr.MODES, required=True)
    parser.add_argument("--baseline-week", help="earlier Friday for an optional comparison")
    parser.add_argument("--baseline-as-of", help="independent cutoff for the earlier week")
    for flag in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        if (args.baseline_week is None) != (args.baseline_as_of is None):
            wpsr.unsupported("a supply comparison requires both baseline week and baseline cutoff")
        if args.baseline_week is None:
            result = supply(args.ledger, args.store, args.week, args.as_of, args.mode)
        else:
            result = compare(args.ledger, args.store, args.baseline_week, args.baseline_as_of,
                             args.week, args.as_of, args.mode)
        print(json.dumps(result, sort_keys=True, indent=1))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
