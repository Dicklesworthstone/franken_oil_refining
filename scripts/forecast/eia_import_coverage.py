#!/usr/bin/env python3
"""Reconcile EIA-814 reported crude imports against published aggregate volumes.

    python scripts/forecast/eia_import_coverage.py --period 2026-09 --basis both --as-of UTC --ledger LEDGER --store STORE --cores 1 --mem-gb 1 --wall-min 1

Capture the monthly company edition with eia_company_imports.py fetch and the
matching entry or processing table with eia_crude_import_totals.py fetch. Both
programs write to the same ledger and store. The cutoff applies to all sources.

EIA can add estimates to its aggregate tables that do not appear as company
lines. The signed coverage residual is aggregate minus company volume within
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


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    for flag in ("ledger", "store", "period", "as-of"):
        parser.add_argument("--" + flag, required=True)
    parser.add_argument("--basis", choices=("entry", "processing", "both"), default="both")
    for flag in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        result = coverage(args.ledger, args.store, args.as_of, args.period, args.basis)
        print(json.dumps(result, sort_keys=True))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
