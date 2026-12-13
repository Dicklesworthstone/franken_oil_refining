#!/usr/bin/env python3
"""Read the EIA-820 annual refinery census and report atmospheric capacity for each PADD and the US.

  python scripts/forecast/refinery_capacity.py profile --xlsx refcap26.xlsx --year 2026 \
    --cores 1 --mem-gb 1 --wall-min 2

To capture or replay the publisher's year-specific edition:
  python scripts/forecast/refinery_capacity.py fetch --year 2026 --ledger LEDGER --store STORE --cores 1 --mem-gb 1 --wall-min 2
  python scripts/forecast/refinery_capacity.py compare --baseline-year 2025 --year 2026 --as-of UTC --ledger LEDGER --store STORE --cores 1 --mem-gb 1 --wall-min 2

The reference date is January 1. Operating and idle capacity are components of
operable capacity. Calendar-day and stream-day capacities have different bases.
The report counts every census filing key, including facilities without a CDU.
Only regional aggregates are emitted. The readers require openpyxl for XLSX and xlrd for historical XLS editions.
"""
import argparse
from collections import defaultdict
import io
import json
import math
import re
import subprocess
import struct
import sys
import zipfile
from xml.etree.ElementTree import ParseError

import eia_vintages as eia
import forl_forecast as ff


SOURCE = "SRC:EIA-06"
PARSER = "forl.eia-820.long-form.v1"
COLUMNS = ("CORPORATION", "SURVEY", "PERIOD", "COMPANY_NAME", "RDIST_LABEL", "STATE_NAME",
           "SITE", "PADD", "PRODUCT", "SUPPLY", "QUANTITY")
AREAS = ("PADD 1", "PADD 2", "PADD 3", "PADD 4", "PADD 5")
BASES = ("barrels_per_calendar_day", "barrels_per_stream_day")
CDU = {f"Atmospheric Crude Distillation Capacity ({basis.replace('_', ' ')})": basis for basis in BASES}
STATUS = {"TOTAL OPERABLE CAPACITY": "operable", "OPERATING CAPACITY": "operating", "IDLE CAPACITY": "idle"}
PROJECTED = "TOTAL OPER CAP (PROJECTED, NEXT YEAR)"
DOWNSTREAM = frozenset({
    "CAT CRACKING: FRESH FEED", "CAT CRACKING: RECYCLED FEED", "CAT HYDROCRACKING, DISTILLATE",
    "CAT HYDROCRACKING, GAS OIL", "CAT HYDROCRACKING, RESIDUAL", "CAT REFORMING: HIGH PRESSURE",
    "CAT REFORMING: LOW PRESSURE", "DESULFURIZATION, DIESEL FUEL", "DESULFURIZATION, GASOLINE",
    "DESULFURIZATION, HEAVY GAS OIL", "DESULFURIZATION, KEROSENE AND JET", "DESULFURIZATION, NAPHTHA/REFORMER FEED",
    "DESULFURIZATION, OTHER", "DESULFURIZATION, OTHER DISTILLATE", "DESULFURIZATION, RESIDUAL",
    "FUELS SOLVENT DEASPHALTING", "THERM CRACKING, DELAYED COKING", "THERM CRACKING, FLUID COKING",
    "THERM CRACKING, OTHER (INCLDNG GAS OIL)", "THERM CRACKING, VISBREAKING", "VACUUM DISTILLATION",
})
PRODUCTION = frozenset({"ALKYLATES", "AROMATICS", "ASPHALT & ROAD OIL", "HYDROGEN (MMCFD)",
                        "ISOMERIZATION (ISOBUTANE)", "ISOMERIZATION (ISOPENTANE/ISOHEXANE)",
                        "LUBRICANTS", "PETCOKE,MARKET", "SULFUR (SHORT TONS/DAY)"})
CURRENT_CHARGE_CD = "Downstream Charge Capacity, Current Year (barrels per calendar day)"
CURRENT_CHARGE_SD = "Downstream Charge Capacity, Current Year (barrels per stream day)"
NEXT_CHARGE_SD = "Downstream Charge Capacity, Next Year (barrels per stream day)"
# The 2026 EIA workbook spells "stream" as "steam" on this one supply line.
CURRENT_PRODUCTION = "Production Capacity, Current Year (barrels per steam day except sulfur and hydrogen)"
NEXT_PRODUCTION = "Production Capacity, Next Year (barrels per stream day except sulfur and hydrogen)"
OTHER_PRODUCTS = {CURRENT_CHARGE_CD: DOWNSTREAM, CURRENT_CHARGE_SD: DOWNSTREAM, NEXT_CHARGE_SD: DOWNSTREAM,
                  CURRENT_PRODUCTION: PRODUCTION, CURRENT_PRODUCTION.replace("steam", "stream"): PRODUCTION,
                  NEXT_PRODUCTION: PRODUCTION}


def check_year(year):
    if type(year) is not int or not 1994 <= year <= ff.now().year or year in (1996, 1998):
        eia.unsupported("expected a surveyed EIA-820 reference year from 1994 through the current year")


def unit_vector(areas, observations, region, year):
    """Sum like product, horizon and unit only. Sparse measures remain unreported."""
    units = {}
    for key, measures in observations.items():
        if region != "US" and areas[key] != region:
            continue
        for (product, supply), value in measures.items():
            if supply in CDU:
                if CDU[supply] != BASES[1] or product not in ("TOTAL OPERABLE CAPACITY", PROJECTED):
                    continue
                kind, unit = "AtmosphericCrudeDistillationCapacity", BASES[1]
            elif product in DOWNSTREAM:
                kind = "DownstreamChargeCapacity"
                unit = BASES[0] if supply == CURRENT_CHARGE_CD else BASES[1]
            else:
                kind = "ProductionCapacity"
                unit = {"HYDROGEN (MMCFD)": "million_cubic_feet_per_day",
                        "SULFUR (SHORT TONS/DAY)": "short_tons_per_day"}.get(product, BASES[1])
            label = "TOTAL OPERABLE CAPACITY" if product == PROJECTED else product
            pair = units.setdefault((label, kind, unit), {})
            projected = product == PROJECTED or supply in (NEXT_CHARGE_SD, NEXT_PRODUCTION)
            horizon = "projected_next_year" if projected else "current"
            cell = pair.setdefault(horizon, {"sum_reported": 0, "reporting_sites": 0})
            cell["sum_reported"] += value
            cell["reporting_sites"] += 1
    return [{"product": product, "capacity_kind": kind, "unit": unit, "current": pair.get("current"),
             "projected_next_year": pair.get("projected_next_year"), "projection_reference_date": f"{year+1}-01-01"}
            for (product, kind, unit), pair in sorted(units.items())]


def aggregate(rows, year, unit_region=None):
    header = next(rows, ())
    if len(header) != len(COLUMNS) or set(header) != set(COLUMNS):
        eia.unsupported("unexpected EIA-820 capacity workbook columns")
    areas, observations = {}, defaultdict(dict)
    for line, values in enumerate(rows, 2):
        if all(v is None for v in values):
            continue
        if len(values) != len(header):
            eia.unsupported(f"unexpected cell count on EIA-820 row {line}")
        row = dict(zip(header, values))
        if str(row["SURVEY"]) != "820" or str(row["PERIOD"]) not in (str(year), f"{year % 100:02}"):
            eia.unsupported(f"EIA-820 survey or reference period mismatch on row {line}")
        area = f'PADD {row["PADD"]}'
        key = tuple(row[f] for f in ("COMPANY_NAME", "SITE", "STATE_NAME", "CORPORATION"))
        if area not in AREAS or any(not isinstance(v, str) or not v.strip() for v in key):
            eia.unsupported(f"invalid EIA-820 filing key or PADD on row {line}")
        if areas.setdefault(key, area) != area:
            eia.unsupported(f"one EIA-820 filing key occurs in multiple PADDs on row {line}")
        product, supply, quantity = row["PRODUCT"], row["SUPPLY"], row["QUANTITY"]
        if type(quantity) is not int or quantity < 0:
            eia.unsupported(f"expected a nonnegative integer quantity on EIA-820 row {line}")
        if supply == CURRENT_PRODUCTION.replace("steam", "stream"):
            supply = CURRENT_PRODUCTION
        if supply in CDU:
            if product not in STATUS and not (product == PROJECTED and CDU[supply] == BASES[1]):
                eia.unsupported(f"unrecognized atmospheric capacity measure on row {line}")
        elif supply not in OTHER_PRODUCTS or product not in OTHER_PRODUCTS[supply]:
            eia.unsupported(f"unrecognized EIA-820 PRODUCT or SUPPLY on row {line}")
        if (product, supply) in observations[key]:
            eia.unsupported(f"duplicate product and supply observation for a filing on row {line}")
        observations[key][product, supply] = quantity
    if set(areas.values()) != set(AREAS):
        eia.unsupported("a complete national EIA-820 workbook must contain all five PADDs")

    def empty():
        return {"census_sites": 0, "sites_with_positive_cdu": 0,
                **{basis: {status: 0 for status in STATUS.values()} for basis in BASES}}

    regions = {area: empty() for area in ("US", *AREAS)}
    for key, measures in observations.items():
        regional = regions[areas[key]]
        regional["census_sites"] += 1
        if not any(supply in CDU for _, supply in measures):
            continue
        for supply, basis in CDU.items():
            total = measures.get(("TOTAL OPERABLE CAPACITY", supply))
            parts = {STATUS[p]: measures[p, supply] for p in ("OPERATING CAPACITY", "IDLE CAPACITY")
                     if (p, supply) in measures}
            # Sparse reports omit a zero component. Accept the omission only when
            # the reported component accounts for the entire independently reported total.
            if total is None or not parts or sum(parts.values()) != total:
                eia.unsupported("a filing's atmospheric capacity does not reconcile within its reporting basis")
            regional[basis]["operable"] += total
            for status, value in parts.items():
                regional[basis][status] += value
            if basis == BASES[0] and total > 0:
                regional["sites_with_positive_cdu"] += 1
    national = regions["US"]
    for area in AREAS:
        for count in ("census_sites", "sites_with_positive_cdu"):
            national[count] += regions[area][count]
        for basis in BASES:
            for status in STATUS.values():
                national[basis][status] += regions[area][basis][status]
    if unit_region is not None:
        return unit_vector(areas, observations, unit_region, year)
    return regions


def xlsx_profile(data, year, unit_region):
    from openpyxl import load_workbook
    from openpyxl.utils.exceptions import InvalidFileException

    try:
        with zipfile.ZipFile(io.BytesIO(data)) as files:
            if sum(f.file_size for f in files.infolist()) > 80 * 1024 * 1024:
                eia.unsupported("EIA-820 workbook exceeds the supported uncompressed size")
        book = load_workbook(io.BytesIO(data), read_only=True, data_only=False, keep_links=False)
        try:
            if len(book.worksheets) != 1:
                eia.unsupported("expected one long-format EIA-820 worksheet")
            sheet = book.worksheets[0]
            sheet.reset_dimensions()
            return aggregate(sheet.values, year, unit_region)
        finally:
            book.close()
    except (zipfile.BadZipFile, InvalidFileException, KeyError, ValueError, OSError, ParseError, EOFError) as exc:
        eia.unsupported(f"unreadable EIA-820 workbook ({type(exc).__name__})")


def xls_profile(data, year, unit_region):
    import xlrd
    from xlrd.compdoc import CompDocError

    if len(data) > 40 * 1024 * 1024:
        eia.unsupported("legacy EIA-820 workbook exceeds the supported size")
    try:
        book = xlrd.open_workbook(file_contents=data, on_demand=True)
        try:
            if book.nsheets != 1:
                eia.unsupported("expected one long-format EIA-820 worksheet")
            sheet = book.sheet_by_index(0)
            rows = (tuple(legacy_cell(cell, xlrd) for cell in cells) for cells in sheet.get_rows())
            return aggregate(rows, year, unit_region)
        finally:
            book.release_resources()
    except (xlrd.XLRDError, CompDocError, ValueError, IndexError, EOFError, struct.error) as exc:
        eia.unsupported(f"unreadable EIA-820 XLS workbook ({type(exc).__name__})")


def legacy_cell(cell, xlrd):
    if cell.ctype in (xlrd.XL_CELL_EMPTY, xlrd.XL_CELL_BLANK):
        return None
    if cell.ctype == xlrd.XL_CELL_NUMBER and cell.value.is_integer():
        return int(cell.value)
    if cell.ctype == xlrd.XL_CELL_TEXT:
        return cell.value
    eia.unsupported("unexpected cell type or non-integer quantity in EIA-820 XLS")


def parse_workbook(data, year, *, unit_region=None):
    check_year(year)
    if unit_region is not None and unit_region not in ("US", *AREAS):
        eia.unsupported("expected US or PADD 1 through 5")
    reader = xls_profile if data.startswith(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1") else xlsx_profile
    profile = reader(data, year, unit_region)
    evidence = {"source_id": SOURCE, "publisher": "U.S. Energy Information Administration, Form EIA-820",
                "reference_date": f"{year}-01-01", "blake3": ff.b3(data)}
    if unit_region is not None:
        atmospheric = next((r for r in profile if r["capacity_kind"] == "AtmosphericCrudeDistillationCapacity"), None)
        return dict(evidence, schema="forl.regional.refinery-unit-capacities.v1", region=unit_region,
                    capacities=[r for r in profile if r is not atmospheric], atmospheric_stream_day=atmospheric)
    return dict(evidence, schema="forl.regional.refinery-capacity.v1", regions=profile)


def edition_url(year):
    check_year(year)
    extension = "xlsx" if year >= 2024 else "xls"
    return f"https://www.eia.gov/petroleum/refinerycapacity/archive/{year}/refcap{year % 100:02}.{extension}"


def capture_edition(year, ledger, store):
    import eia_workbook_archive as archive

    return archive.capture(ledger, store, url=edition_url(year), source_id=SOURCE, parser=PARSER,
                           validate=lambda data: parse_workbook(data, year))


def observed_edition(year, ledger, store, cutoff, *, unit_region=None):
    import eia_workbook_archive as archive

    data, receipt = archive.select(ledger, store, cutoff, url=edition_url(year), source_id=SOURCE, parser=PARSER)
    result = parse_workbook(data, year, unit_region=unit_region)
    if receipt["utc"][:10] < result["reference_date"]:
        raise ff.Refused(510, "lookahead_violation", 3, detail="capture predates the EIA-820 reference date")
    return dict(result, archive=receipt, as_of=cutoff, availability_basis="FirstFetch")


def compare_editions(baseline_year, year, ledger, store, cutoff):
    if baseline_year >= year:
        eia.unsupported("the baseline edition must precede the comparison edition")
    first = observed_edition(baseline_year, ledger, store, cutoff)
    second = observed_edition(year, ledger, store, cutoff)
    regions = {}
    for area in ("US", *AREAS):
        before, after = first["regions"][area], second["regions"][area]
        change = {count: after[count] - before[count] for count in ("census_sites", "sites_with_positive_cdu")}
        for basis in BASES:
            change[basis] = {status: after[basis][status] - before[basis][status] for status in STATUS.values()}
        regions[area] = {"baseline": before, "comparison": after, "change": change}
    return {"schema": "forl.regional.refinery-capacity-change.v1", "source_id": SOURCE, "as_of": cutoff,
            "availability_basis": "FirstFetch", "publisher": second["publisher"],
            "baseline_reference_date": first["reference_date"], "comparison_reference_date": second["reference_date"],
            "baseline_archive": first["archive"], "comparison_archive": second["archive"], "regions": regions}


def realization(year, region, plan_cutoff, outcome_cutoff, ledger, store, *, require_prospective=False):
    """Match the prior edition's next-year estimates to current reported capacities."""
    check_year(year)
    try:
        plan_time, outcome_time = ff.epoch(plan_cutoff), ff.epoch(outcome_cutoff)
    except (TypeError, ValueError):
        eia.unsupported("expected UTC cutoffs for both plan and outcome")
    if plan_time > outcome_time:
        eia.unsupported("plan cutoff must be at or before the outcome cutoff")
    prospective = plan_time < ff.epoch(f"{year}-01-01T00:00:00Z")
    if require_prospective and not prospective:
        raise ff.Refused(510, "lookahead_violation", 3, detail="the plan cutoff must precede the target reference date")
    baseline = observed_edition(year - 1, ledger, store, plan_cutoff, unit_region=region)
    outcome = observed_edition(year, ledger, store, outcome_cutoff, unit_region=region)

    def reported(edition, horizon):
        rows = list(edition["capacities"])
        if edition["atmospheric_stream_day"] is not None:
            rows.append(edition["atmospheric_stream_day"])
        # No calendar-day projection is reported on this form. Converting a
        # stream-day plan to fill that denominator would change the quantity.
        return {(r["product"], r["capacity_kind"], r["unit"]): r[horizon] for r in rows
                if r[horizon] is not None and r["unit"] != BASES[0]}

    plans, observations = reported(baseline, "projected_next_year"), reported(outcome, "current")
    comparisons = []
    for key in sorted(plans.keys() | observations.keys()):
        plan, actual = plans.get(key), observations.get(key)
        gap = None
        if plan is None:
            status = "MissingProjectedValue"
        elif actual is None:
            status = "MissingRealizedValue"
        else:
            status = "MatchedReportedSums"
            gap = actual["sum_reported"] - plan["sum_reported"]
        comparisons.append({"product": key[0], "capacity_kind": key[1], "unit": key[2], "status": status,
                            "projected": plan, "realized": actual, "realized_minus_projected": gap})
    return {"schema": "forl.regional.refinery-capacity-realization.v1", "source_id": SOURCE,
            "publisher": outcome["publisher"], "region": region, "target_reference_date": outcome["reference_date"],
            "plan_reference_date": baseline["reference_date"], "plan_as_of": plan_cutoff, "outcome_as_of": outcome_cutoff,
            "plan_selection": "BeforeTargetDate" if prospective else "Retrospective",
            "comparison_basis": "SumOfReportedRegionalCapacities", "plan_archive": baseline["archive"],
            "outcome_archive": outcome["archive"], "comparisons": comparisons}


def published_table(text, year):
    """Read the distinct regional rows on page one of EIA Table 1."""
    heading = " ".join(text.split())
    if (f"by PAD District and State as of January 1, {year}" not in heading
            or "Number and Capacity of Operable Petroleum Refineries" not in heading
            or not all(term in heading for term in ("Atmospheric Crude Oil Distillation Capacity",
                                                     "Calendar Day", "Stream Day", "Operating", "Idle"))):
        eia.unsupported("Table 1 capacity title, year or units differ from the expected edition")
    names = {"PAD District " + roman: area for roman, area in zip(("I", "II", "III", "IV", "V"), AREAS)}
    names["U.S. Total"] = "US"
    result = {}
    number = re.compile(r"(?:0|[1-9][0-9]*|[1-9][0-9]{0,2}(?:,[0-9]{3})+)")
    lines = [re.sub(r"\.{2,}", " ", line).split() for line in text.splitlines()]
    for index, fields in enumerate(lines):
        for label, area in names.items():
            tokens = label.split()
            if fields[:len(tokens)] != tokens:
                continue
            values = fields[len(tokens):]
            # Poppler can place a dot leader and the nine values on the next
            # line. Read only uninterrupted numeric continuations of this row.
            offset = index + 1
            while len(values) < 9 and offset < len(lines):
                more = lines[offset]
                if any(not number.fullmatch(value) for value in more):
                    break
                values += more
                offset += 1
            if area in result or len(values) != 9 or not all(number.fullmatch(s) for s in values):
                eia.unsupported("ambiguous regional row or numeric format in published EIA Table 1")
            count, operating, idle, *quantities = (int(value.replace(",", "")) for value in values)
            if count != operating + idle:
                eia.unsupported("published Table 1 refinery counts do not reconcile")
            row = {"census_sites": count}
            for basis, i in zip(BASES, (0, 3)):
                total, operating, idle = quantities[i:i + 3]
                if total != operating + idle:
                    eia.unsupported("published Table 1 capacity components do not reconcile")
                row[basis] = {"operable": total, "operating": operating, "idle": idle}
            result[area] = row
            break
    if set(result) != {"US", *AREAS}:
        eia.unsupported("Table 1 must contain all five PADDs and the separately published national row")
    return result


def reconcile_table(workbook, published_pdf, year):
    """Compare two independently published forms of the same annual EIA census."""
    profile = parse_workbook(workbook, year)
    if not published_pdf.startswith(b"%PDF-"):
        eia.unsupported("expected EIA Table 1 in PDF format")
    try:
        run = subprocess.run(["pdftotext", "-f", "1", "-l", "1", "-layout", "-", "-"],
                             input=published_pdf, capture_output=True, timeout=45)
    except (OSError, subprocess.TimeoutExpired):
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="pdftotext is required to read Table 1") from None
    if run.returncode:
        eia.unsupported("could not extract the first page of EIA Table 1")
    published = published_table(run.stdout.decode("utf-8", errors="replace"), year)
    regions = {}
    differing = 0
    for area in ("US", *AREAS):
        computed, official = profile["regions"][area], published[area]
        diff = {"census_sites": computed["census_sites"] - official["census_sites"]}
        differing += int(diff["census_sites"] != 0)
        for basis in BASES:
            diff[basis] = {s: computed[basis][s] - official[basis][s] for s in STATUS.values()}
            differing += sum(v != 0 for v in diff[basis].values())
        regions[area] = {"computed": computed, "published": official, "computed_minus_published": diff}
    return {"schema": "forl.regional.refinery-capacity-reconciliation.v1",
            "reference_date": profile["reference_date"], "publisher": profile["publisher"],
            "workbook": {"source_id": SOURCE, "blake3": profile["blake3"]},
            "table_1": {"source_id": "SRC:EIA-07", "blake3": ff.b3(published_pdf)},
            "status": "Reconciled" if differing == 0 else "Mismatch",
            "comparisons": len(regions) * (1 + len(BASES) * len(STATUS)),
            "differing_measures": differing, "regions": regions}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="command", required=True)
    profile = sub.add_parser("profile", help="summarize a local long-format EIA-820 edition")
    profile.add_argument("--workbook", "--xlsx", dest="xlsx", required=True)
    audit = sub.add_parser("audit", help="reconcile a census workbook against EIA Table 1 (requires pdftotext)")
    audit.add_argument("--workbook", "--xlsx", dest="xlsx", required=True)
    audit.add_argument("--table-pdf", required=True)
    fetch = sub.add_parser("fetch", help="retain an edition from EIA's annual report archive")
    as_of = sub.add_parser("as-of", help="replay an edition visible at a cutoff")
    units = sub.add_parser("units", help="report a region's process charge and production capacities")
    units.add_argument("--region", required=True, choices=("US", *AREAS))
    units.add_argument("--product", choices=sorted(DOWNSTREAM | PRODUCTION), help="publisher product label")
    realized = sub.add_parser("realization", help="compare last edition's next-year plan with current reported capacity")
    realized.add_argument("--plan-as-of", required=True, help="UTC cutoff selecting the prior year's published plan")
    realized.add_argument("--region", required=True, choices=("US", *AREAS))
    realized.add_argument("--require-prospective", action="store_true", help="require a plan cutoff before January 1")
    compare = sub.add_parser("compare", help="compare two observed editions at one cutoff")
    compare.add_argument("--baseline-year", type=int, required=True)
    for command in (as_of, units, realized, compare):
        command.add_argument("--as-of", required=True)
    for command in (fetch, as_of, units, realized, compare):
        command.add_argument("--ledger", required=True)
        command.add_argument("--store", required=True)
    for command in (profile, audit, fetch, as_of, units, realized, compare):
        command.add_argument("--year", type=int, required=True)
        for flag in ("cores", "mem-gb", "wall-min"):
            command.add_argument("--" + flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        if args.command == "profile":
            result = parse_workbook(ff.read_bytes(args.xlsx), args.year)
        elif args.command == "audit":
            result = reconcile_table(ff.read_bytes(args.xlsx), ff.read_bytes(args.table_pdf), args.year)
        elif args.command == "fetch":
            result = capture_edition(args.year, args.ledger, args.store)
        elif args.command == "as-of":
            result = observed_edition(args.year, args.ledger, args.store, args.as_of)
        elif args.command == "units":
            result = observed_edition(args.year, args.ledger, args.store, args.as_of, unit_region=args.region)
            if args.product is not None:
                result["selected_product"] = args.product
                result["capacities"] = [row for row in result["capacities"] if row["product"] == args.product]
        elif args.command == "realization":
            result = realization(args.year, args.region, args.plan_as_of, args.as_of, args.ledger, args.store,
                                 require_prospective=args.require_prospective)
        else:
            result = compare_editions(args.baseline_year, args.year, args.ledger, args.store, args.as_of)
        print(json.dumps(result, sort_keys=True, indent=2))
        return 3 if result.get("status") == "Mismatch" else 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
