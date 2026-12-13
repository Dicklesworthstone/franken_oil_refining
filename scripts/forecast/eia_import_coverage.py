#!/usr/bin/env python3
"""Reconcile EIA-814 reported crude imports against published aggregate volumes.

    python scripts/forecast/eia_import_coverage.py --period 2026-09 --basis both --as-of UTC --ledger LEDGER --store STORE --cores 1 --mem-gb 1 --wall-min 1

For a new observation use --capture in place of --as-of. This downloads the
company edition and each requested monthly control directly from EIA, retains
their original workbooks and returns the comparison at the latest completion
time. For offline replay use that time with --as-of. Previously captured
workbooks from the individual source CLIs work with the same ledger and store.

EIA can add estimates to its aggregate tables that do not appear as company
lines. Use --baseline-as-of to compare revisions to the same reporting month
from two observed vintages. The signed coverage residual is aggregate minus company volume within
the same geographic definition. Its cause is unresolved. Where a company line
has no district, the report bounds its possible effect and keeps it unallocated.
"""
import argparse
import calendar
from fractions import Fraction
import json
import math
import sys

import eia_company_imports as company
import eia_crude_import_totals as psm
import eia_vintages as eia
import forl_forecast as ff


def difference(published, assigned, unassigned, days):
    """Bounds allow none or all geographically unassigned crude to belong here."""
    result = {"published_quantity": published, "company_assigned_quantity": assigned,
              "published_minus_assigned": None, "coverage_residual": None, "residual_bounds": None,
              "coverage_residual_thousand_barrels_per_day": None, "coverage_residual_share_of_published": None}
    if published is None:
        return dict(result, status="PublishedVolumeUnavailable")
    gap = published - assigned
    result.update(published_minus_assigned=gap, residual_bounds={"min": gap - unassigned, "max": gap})
    if unassigned:
        return dict(result, status="CompanyGeographyUnresolved")
    return dict(result, status="Compared", coverage_residual=gap,
                coverage_residual_thousand_barrels_per_day=str(Fraction(gap, days)),
                coverage_residual_share_of_published=str(Fraction(gap, published)) if published else None)


def by_basis(lines, table):
    basis = table["basis"]
    if (lines["period"] != table["period"] or lines["as_of"] != table["as_of"]
            or lines["unit"] != table["unit"] or table["unit"] != psm.UNIT):
        eia.unsupported("company and aggregate vintages must share a period, cutoff and volume unit")
    first_day = eia.period_date(lines["period"], "monthly")
    days = calendar.monthrange(first_day.year, first_day.month)[1]
    assigned = {p: int(v) for p, v in lines[f"crude_by_{basis}_padd"].items()}
    outside = int(lines[f"outside_five_{basis}_padd"])
    unknown = int(lines[f"unassigned_{basis}_padd"])
    assigned_total = sum(assigned.values())
    if assigned_total + outside + unknown != int(lines["crude_total"]):
        eia.unsupported("five PADD, territory and unassigned volumes do not account for all company crude")
    quantities = table["quantities"]
    regions = {p: difference(quantities[p], assigned[p], unknown, days) for p in psm.PADDS}
    five = [quantities[p] for p in psm.PADDS]
    total = sum(five) if None not in five else None
    result = {"basis": basis, "aggregate_archive": table["archive"], "regions": regions,
              "company_outside_five_padds": outside, "company_unassigned_padd": unknown,
              "five_padd_sum": difference(total, assigned_total, unknown, days)}
    if "US" in quantities:
        result["national_reported"] = difference(quantities["US"], assigned_total, unknown, days)
        result["published_national_minus_padd_sum"] = (
            quantities["US"] - total if None not in (quantities["US"], total) else None)
    return result


def coverage(ledger, store, cutoff, period, basis):
    lines = company.as_of(ledger, store, cutoff, period)
    bases = psm.URLS if basis == "both" else (basis,)
    comparisons = {b: by_basis(lines, psm.as_of(ledger, store, cutoff, period, b)) for b in bases}
    return {"schema": "forl.eia.crude-import-coverage.v1", "period": period, "as_of": cutoff,
            "unit": psm.UNIT, "publisher": "U.S. Energy Information Administration",
            "company_archive": lines["archive"], "company_crude_total": int(lines["crude_total"]),
            "company_crude_lines": lines["crude_row_count"], "company_unknown_processor_crude": int(lines["placeholder_crude_total"]),
            "comparisons": comparisons, "availability_basis": "FirstFetch", "allocation": "Unallocated",
            "observation_kind": "ImportedReceiptsByCustomsMonth", "methodology_url": company.NOTES}


def revision(before, after, same_company):
    """Separate a revision to published volumes from a revision to company lines."""
    old, new = before["published_quantity"], after["published_quantity"]
    assigned = after["company_assigned_quantity"] - before["company_assigned_quantity"]
    entry = {"company_assigned_change": assigned, "published_change": None,
             "published_minus_assigned_change": None, "coverage_residual_change": None,
             "coverage_residual_change_bounds": None}
    if old is None or new is None:
        status = "StillUnavailable" if old is new else ("Appeared" if old is None else "Withdrawn")
        return dict(entry, observation_change=status)
    aggregate = new - old
    measured_change = aggregate - assigned
    # The same company workbook implies the exact same unresolved lines. Their
    # geography cancels when comparing the same region and reporting month.
    if same_company:
        low = high = measured_change
    else:
        earlier, later = before["residual_bounds"], after["residual_bounds"]
        low, high = later["min"] - earlier["max"], later["max"] - earlier["min"]
    return dict(entry, published_change=aggregate, published_minus_assigned_change=measured_change,
                coverage_residual_change=low if low == high else None, observation_change="Compared",
                coverage_residual_change_bounds={"min": low, "max": high})


def changes(before, after):
    if before["period"] != after["period"] or before["comparisons"].keys() != after["comparisons"].keys():
        eia.unsupported("revision comparison requires the same reporting month and geographic definitions")
    if ff.epoch(before["as_of"]) >= ff.epoch(after["as_of"]):
        eia.unsupported("baseline cutoff must be earlier than the comparison cutoff")
    same = before["company_archive"]["blake3"] == after["company_archive"]["blake3"]
    results = {}
    for basis, new in after["comparisons"].items():
        old = before["comparisons"][basis]
        regions = {p: revision(old["regions"][p], new["regions"][p], same) for p in psm.PADDS}
        r = {"earlier_aggregate_archive": old["aggregate_archive"], "regions": regions,
             "aggregate_workbook_changed": old["aggregate_archive"]["blake3"] != new["aggregate_archive"]["blake3"],
             "company_unassigned_padd_change": new["company_unassigned_padd"] - old["company_unassigned_padd"],
             "company_outside_five_padds_change": new["company_outside_five_padds"] - old["company_outside_five_padds"],
             "five_padd_sum": revision(old["five_padd_sum"], new["five_padd_sum"], same)}
        if "national_reported" in new:
            r["national_reported"] = revision(old["national_reported"], new["national_reported"], same)
        results[basis] = r
    return {"as_of": before["as_of"], "earlier_company_archive": before["company_archive"],
            "company_workbook_changed": not same, "comparisons": results}


def capture_and_compare(ledger, store, period, basis):
    bases = psm.URLS if basis == "both" else (basis,)
    received = {"company": company.fetch_input(ledger, store, period)}
    for b in bases:
        received[b] = psm.fetch(ledger, store, b)
    cutoff = max((r["utc"] for r in received.values()), key=ff.epoch)
    result = coverage(ledger, store, cutoff, period, basis)
    # A concurrent observer may have captured a revision of the first source
    # while the remaining requests were in flight. Keep both receipt identities.
    selected = {"company": result["company_archive"]}
    selected.update({b: result["comparisons"][b]["aggregate_archive"] for b in bases})
    result["fetch_receipts"] = received
    result["selected_revisions_since_fetch"] = [
        key for key, r in received.items() if r["blake3"] != selected[key]["blake3"]]
    return result


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    for flag in ("ledger", "store", "period"):
        parser.add_argument("--" + flag, required=True)
    observation = parser.add_mutually_exclusive_group(required=True)
    observation.add_argument("--as-of", help="use only archived workbooks visible at this UTC cutoff")
    observation.add_argument("--capture", action="store_true", help="download and compare a new observation")
    parser.add_argument("--baseline-as-of", help="earlier UTC cutoff for revisions to the same reporting month")
    parser.add_argument("--basis", choices=("entry", "processing", "both"), default="both")
    for flag in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        if args.capture:
            result = capture_and_compare(args.ledger, args.store, args.period, args.basis)
        else:
            result = coverage(args.ledger, args.store, args.as_of, args.period, args.basis)
        if args.baseline_as_of is not None:
            baseline = coverage(args.ledger, args.store, args.baseline_as_of, args.period, args.basis)
            result["revision_since"] = changes(baseline, result)
        print(json.dumps(result, sort_keys=True))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
