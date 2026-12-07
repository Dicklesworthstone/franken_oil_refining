#!/usr/bin/env python3
"""Read regional refinery runs and operable capacity from archived EIA WPSR Table 2.

Capture an edition with wpsr_releases.py fetch --tables 2 first. For example:

  python3 scripts/forecast/wpsr_throughput.py profile --ledger LEDGER --store STORE \
    --week 2017-09-01 --as-of 2017-09-09T00:00:00Z --mode PubliclyAvailableAtTime \
    --cores 1 --mem-gb 1 --wall-min 1

An event report accepts the same PADD utilization case as wpsr_hindcast.py:

  python3 scripts/forecast/wpsr_throughput.py event --ledger LEDGER --store STORE \
    --case tests/fixtures/wpsr_archive/harvey_padd3_utilization.json \
    --as-of 2017-09-30T00:00:00Z --cores 1 --mem-gb 1 --wall-min 1

It compares each observed weekly average with the baseline rate known at the
case decision. Signed volume differences are seven days times the rate change,
in thousand barrels. They describe a constant-baseline comparison, not the
causal number of barrels lost. Missing weeks leave the full-window total null.
Derived quantities are exact rational strings (integers when possible).

Each profile uses only the current-week column. Its US row is the separately
published national total; the five PADD rows are its regional breakdown.
Crude inputs and gross inputs are different weekly average rates. Operable
capacity is reported capacity, and reported utilization can exceed 100 percent.
"""
import argparse
import datetime as dt
from fractions import Fraction
import json
import math
import sys

import eia_vintages as eia
import forl_forecast as ff
import wpsr_hindcast as hc
import wpsr_releases as wpsr


METRICS = {"Crude Oil Inputs": "crude_inputs", "Gross Inputs": "gross_inputs",
           "Operable Capacity": "operable_capacity", "Percent Utilization": "utilization"}
REGIONS = {"East Coast (PADD 1)": "PADD 1", "Midwest (PADD 2)": "PADD 2", "Gulf Coast (PADD 3)": "PADD 3",
           "Rocky Mountain (PADD 4)": "PADD 4", "West Coast (PADD 5)": "PADD 5"}
UNITS = {"crude_inputs": "thousand barrels per day", "gross_inputs": "thousand barrels per day",
         "operable_capacity": "thousand barrels per day", "utilization": "percent"}


def parse_table2(data, week):
    rows = wpsr.csv_rows(data)
    header = rows[0]
    if len(header) < 3 or header[:2] != ["STUB_1", "STUB_2"]:
        wpsr.unsupported("expected the WPSR Table 2 section and row label columns")
    try:
        period = dt.datetime.strptime(header[2], "%m/%d/%y").date()
    except ValueError:
        wpsr.unsupported("invalid current-week header in WPSR Table 2")
    if period != wpsr.day(week):
        wpsr.unsupported("Table 2 current-week column differs from the edition week")
    result = {region: {} for region in ("US", *REGIONS.values())}
    metric = None
    for row in rows[1:]:
        if not row or row[0].strip() != "Refiner Inputs and Utilization":
            metric = None
            continue
        if len(row) != len(header):
            wpsr.unsupported("refinery input row width differs from Table 2 header")
        label = row[1].strip()
        if label in METRICS:
            region, metric = "US", METRICS[label]
        elif label in REGIONS and metric is not None:
            region = REGIONS[label]
        else:
            wpsr.unsupported("unrecognized row or region in Table 2 refinery inputs")
        if metric in result[region]:
            wpsr.unsupported("duplicate refinery input observation in Table 2")
        result[region][metric] = format(wpsr.numeric(row[2]), "f")
    if any(row.keys() != UNITS.keys() for row in result.values()):
        wpsr.unsupported("Table 2 lacks a required national or regional observation")
    return result


def check_cutoff(as_of, mode):
    if mode not in wpsr.MODES:
        wpsr.unsupported("explicit WPSR selection mode required")
    if wpsr.instant(as_of) > ff.epoch(ff.iso(ff.now())):
        raise ff.Refused(510, "lookahead_violation", 3, detail="throughput cutoff is in the future")


def from_verified(week_bundles, store, week, as_of, mode):
    # The bound utilization series identifies an admitted Table 2 capture even
    # when other captures of this edition contain only stock tables.
    chosen = wpsr.select_verified(week_bundles, week, as_of, mode, series=wpsr.series(2, 1))
    if chosen is None:
        return None
    receipts = [p for p in chosen["evidence"]["payloads"] if p["table"] == "table2"]
    if len(receipts) != 1:
        wpsr.unsupported("throughput profile requires the dated publisher table2.csv payload")
    receipt = receipts[0]
    regions = parse_table2(eia.load_locator(receipt, store), week)
    return {"week": week, "regions": regions,
            "publisher_table": {key: receipt[key] for key in ("url", "bytes", "blake3")},
            **{key: chosen[key] for key in ("release_label", "release_date", "availability", "captured_utc", "bundle")}}


def profile(ledger, store, week, as_of, mode):
    check_cutoff(as_of, mode)
    if wpsr.day(week).weekday() != 4:
        wpsr.unsupported("throughput reporting week must end on a Friday")
    point = from_verified(wpsr.releases(ledger, store), store, week, as_of, mode)
    if point is None:
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed", week=week,
                         detail="no verified refinery throughput table visible by the cutoff")
    return {"schema": "forl.wpsr.throughput-profile.v1", "source_id": wpsr.SOURCE, "mode": mode, "as_of": as_of,
            "units": UNITS, "provenance": wpsr.PROVENANCE, "qualification_asserted": False, **point}


def event(ledger, store, case, as_of):
    """Reuse the hindcast's decisions, week selection and verified table locators."""
    if not isinstance(case, dict) or case.get("series") not in tuple(wpsr.series(2, i) for i in range(1, 6)):
        wpsr.unsupported("throughput event requires a PADD utilization case")
    report = hc.response(ledger, store, case, as_of)
    region = report["region"]

    def regional_level(point):
        if point["table"] != "table2":
            wpsr.unsupported("throughput event requires the dated publisher table2.csv payload")
        data = eia.load_locator(point["publisher_table"], store)
        rates = parse_table2(data, point["period"])[region]
        return {"week": point["period"], **rates, **{key: point[key] for key in
                ("release_date", "availability", "captured_utc", "bundle", "publisher_table")}}

    baseline = regional_level(report["baseline"])
    flows = ("crude_inputs", "gross_inputs")
    totals = dict.fromkeys(flows, Fraction(0))
    points = []
    for observation in report["observations"]:
        point = regional_level(observation)
        delta = {key: Fraction(point[key]) - Fraction(baseline[key]) for key in UNITS}
        point["change_from_baseline"] = {key: str(value) for key, value in delta.items()}
        point["volume_change_thousand_barrels"] = {}
        for key in flows:
            volume = 7 * delta[key]
            totals[key] += volume
            point["volume_change_thousand_barrels"][key] = str(volume)
        points.append(point)
    # An observed-only sum retains its actual denominator. Never represent
    # an empty set as zero change or unobserved weeks as zero production.
    summed = {key: str(value) for key, value in totals.items()} if points else None
    missing = report["missing_reporting_weeks"]
    return {"schema": "forl.wpsr.throughput-event.v1", "source_id": wpsr.SOURCE, "region": region,
            "case": case, "case_digest": report["case_digest"], "as_of": as_of, "mode": case["mode"],
            "provenance": wpsr.PROVENANCE, "qualification_asserted": False,
            "units": UNITS, "change_units": {**UNITS, "utilization": "percentage points"},
            "comparison": "observed minus fixed decision-time baseline",
            "baseline": baseline, "observations": points, "missing_reporting_weeks": missing,
            "weeks_observed": len(points), "weeks_requested": len(points) + len(missing),
            "observed_weeks_volume_change_thousand_barrels": summed,
            "window_volume_change_thousand_barrels": None if missing else summed}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    shared = argparse.ArgumentParser(add_help=False)
    for name in ("ledger", "store", "as-of"):
        shared.add_argument("--" + name, required=True)
    for name in ("cores", "mem-gb", "wall-min"):
        shared.add_argument("--" + name, type=float)
    commands = parser.add_subparsers(dest="command", required=True)
    one = commands.add_parser("profile", parents=[shared], help="US and five PADDs in a verified reporting week")
    one.add_argument("--week", required=True)
    one.add_argument("--mode", required=True, choices=wpsr.MODES)
    compare = commands.add_parser("event", parents=[shared], help="rate and volume changes over a PADD event window")
    compare.add_argument("--case", required=True)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        if args.command == "profile":
            result = profile(args.ledger, args.store, args.week, args.as_of, args.mode)
        else:
            result = event(args.ledger, args.store, hc.read_spec(args.case), args.as_of)
        print(json.dumps(result, sort_keys=True, indent=1))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
