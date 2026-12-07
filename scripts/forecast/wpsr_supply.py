#!/usr/bin/env python3
"""Compare stocks and refinery runs in each PADD for a single EIA reporting week.

  python3 scripts/forecast/wpsr_supply.py --ledger LEDGER --store STORE \
    --week 2017-09-01 --mode PubliclyAvailableAtTime --as-of 2017-09-09T00:00:00Z \
    --cores 1 --mem-gb 1 --wall-min 1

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


def crude_cover(stock, rate):
    if stock is None or rate is None:
        return {"status": "missing_input", "exact_days": None, "days_2dp": None}
    if Fraction(rate) == 0:
        return {"status": "zero_crude_input_rate", "exact_days": None, "days_2dp": None}
    ratio = Fraction(stock) / Fraction(rate)
    hundredths = round(100 * ratio)
    return {"status": "available", "exact_days": str(ratio),
            "days_2dp": f"{hundredths // 100}.{hundredths % 100:02}"}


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


def supply(ledger, store, week, as_of, mode):
    runs.check_cutoff(as_of, mode)
    if wpsr.day(week).weekday() != 4:
        wpsr.unsupported("supply comparison requires a Friday reporting date")
    bundles = [b for b in wpsr.releases(ledger, store) if b["target_week"] == week]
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
            "week": week, "mode": mode, "as_of": as_of, "provenance": wpsr.PROVENANCE,
            "reported_rate_units": runs.UNITS, "regions": regions, "sources": sources,
            "coverage": "partial" if missing else "complete", "missing_inputs": missing,
            "derived_indicator": "regional commercial crude stock excluding SPR divided by weekly average regional crude inputs",
            "qualification_asserted": False}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    for flag in ("ledger", "store", "week", "as-of"):
        parser.add_argument("--" + flag, required=True)
    parser.add_argument("--mode", choices=wpsr.MODES, required=True)
    for flag in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        print(json.dumps(supply(args.ledger, args.store, args.week, args.as_of, args.mode), sort_keys=True, indent=1))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
