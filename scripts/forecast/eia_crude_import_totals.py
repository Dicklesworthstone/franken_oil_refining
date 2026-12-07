#!/usr/bin/env python3
"""Capture EIA monthly crude import totals and compare the two geographic definitions.

    python scripts/forecast/eia_crude_import_totals.py fetch --basis entry --ledger LEDGER --store STORE --cores 1 --mem-gb 1 --wall-min 2
    python scripts/forecast/eia_crude_import_totals.py fetch --basis processing --ledger LEDGER --store STORE --cores 1 --mem-gb 1 --wall-min 2
    python scripts/forecast/eia_crude_import_totals.py compare --period 2026-09 --as-of UTC --ledger LEDGER --store STORE --cores 1 --mem-gb 1 --wall-min 1

The entry table measures where imported crude entered the US. The processing
table measures the PADD assigned for processing. Their difference is a change
of geographic classification of customs-month receipts. The tables include
crude imported for SPR storage. Each original XLS workbook is kept under its
content digest and is visible from its completed download onward. Reading the
publisher's legacy XLS format requires Python xlrd.
"""
import argparse
import io
import json
import math
import struct
import sys

import eia_vintages as eia
import eia_workbook_archive as archive
import forl_forecast as ff

SOURCE = "SRC:EIA-04"
PARSER = "forl.eia.import-geography@1"
BASE = "https://www.eia.gov/dnav/pet/xls/"
URLS = {"entry": BASE + "PET_MOVE_IMP_A_EPC0_IM0_MBBL_M.xls",
        "processing": BASE + "PET_MOVE_IMPCP_A1_Z00_EPC0_IP0_MBBL_M.xls"}
TITLES = {"entry": "Crude Oil Imports by Area of Entry", "processing": "Crude Oil Imports from All Countries"}
AREAS = ("East Coast", "Midwest", "Gulf Coast", "Rocky Mountain", "West Coast")
PADDS = tuple(f"PADD {n}" for n in range(1, 6))
UNIT = "thousand barrels"


def read_workbook(data, basis):
    """Return published monthly values indexed by period and region, including gaps."""
    try:
        import xlrd
    except ImportError:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="Python xlrd is required for EIA XLS files")
    if basis not in URLS:
        eia.unsupported("expected entry or processing import geography")
    columns = {}
    if basis == "entry":
        columns["MCRIMUS1"] = ("US", "U.S. Imports of Crude Oil (Thousand Barrels)")
    for n, (area, padd) in enumerate(zip(AREAS, PADDS), 1):
        series = f"MCRIMP{n}1" if basis == "entry" else f"MCRIPP{n}1"
        qualifier = "" if basis == "entry" else " by PADD of Processing"
        columns[series] = (padd, f"{area} ({padd}) Imports{qualifier} of Crude Oil (Thousand Barrels)")
    try:
        book = xlrd.open_workbook(file_contents=data, on_demand=True, logfile=io.StringIO())
        try:
            contents = book.sheet_by_name("Contents")
            sheet = book.sheet_by_name("Data 1")
            if (contents.cell_value(2, 1) != TITLES[basis] or contents.cell_value(6, 4) != "Monthly"
                    or sheet.cell_value(1, 0) != "Sourcekey" or sheet.cell_value(2, 0) != "Date"):
                eia.unsupported("EIA import workbook title, frequency or source header differs")
            keys = sheet.row_values(1)[1:]
            if len(keys) != len(columns) or set(keys) != set(columns):
                eia.unsupported("EIA import source series are missing, repeated or unexpected")
            for i, key in enumerate(keys, 1):
                if sheet.cell_value(2, i) != columns[key][1]:
                    eia.unsupported("EIA import geography, product or unit differs from the source series")
            months = {}
            for i in range(3, sheet.nrows):
                cell = sheet.cell(i, 0)
                if cell.ctype != xlrd.XL_CELL_DATE:
                    eia.unsupported("EIA monthly row has no Excel date")
                period = xlrd.xldate_as_datetime(cell.value, book.datemode).strftime("%Y-%m")
                if period in months:
                    eia.unsupported("EIA import workbook repeats a month")
                values = {}
                for j, key in enumerate(keys, 1):
                    value = sheet.cell(i, j)
                    if value.ctype in (xlrd.XL_CELL_EMPTY, xlrd.XL_CELL_BLANK) or (
                            value.ctype == xlrd.XL_CELL_TEXT and value.value in ("", "-", "--", "NA", "W")):
                        quantity = None
                    elif value.ctype == xlrd.XL_CELL_NUMBER and value.value.is_integer() and value.value >= 0:
                        quantity = int(value.value)
                    else:
                        eia.unsupported("expected a nonnegative monthly volume or a publisher missing value")
                    values[columns[key][0]] = quantity
                months[period] = values
            if not months:
                eia.unsupported("EIA import workbook has no months")
            return months
        finally:
            book.release_resources()
    except (xlrd.XLRDError, xlrd.compdoc.CompDocError, IndexError, ValueError, OverflowError, struct.error) as exc:
        eia.unsupported(f"unreadable EIA import workbook ({type(exc).__name__})")


def fetch(ledger, store, basis):
    return archive.capture(ledger, store, url=URLS[basis], source_id=SOURCE, parser=PARSER,
                           validate=lambda data: read_workbook(data, basis))


def as_of(ledger, store, cutoff, period, basis):
    eia.period_date(period, "monthly")
    data, receipt = archive.select(ledger, store, cutoff, url=URLS[basis], source_id=SOURCE, parser=PARSER)
    if period >= receipt["utc"][:7]:
        raise ff.Refused(510, "lookahead_violation", 3, period=period, detail="import month incomplete at capture")
    values = read_workbook(data, basis).get(period)
    if values is None or not any(v is not None for v in values.values()):
        raise ff.Refused(506, "input_missing_or_unreadable", 5, period=period, detail="no published imports for this month")
    return {"schema": "forl.eia.crude-import-totals.v1", "period": period, "as_of": cutoff, "basis": basis,
            "unit": UNIT, "source_id": SOURCE, "archive": receipt, "quantities": values,
            "publisher": "U.S. Energy Information Administration", "availability_basis": "FirstFetch"}


def compare(ledger, store, cutoff, period):
    entry = as_of(ledger, store, cutoff, period, "entry")
    processing = as_of(ledger, store, cutoff, period, "processing")
    regions = {}
    for padd in PADDS:
        a, b = entry["quantities"][padd], processing["quantities"][padd]
        regions[padd] = {"entry": a, "processing": b, "processing_minus_entry": b - a if None not in (a, b) else None}
    national = entry["quantities"]["US"]
    reconciliation = {}
    for basis in URLS:
        values = [row[basis] for row in regions.values()]
        subtotal = sum(values) if None not in values else None
        reconciliation[basis] = {"five_padd_sum": subtotal, "national_minus_padds":
                                 national - subtotal if None not in (national, subtotal) else None}
    return {"schema": "forl.eia.crude-import-geography.v1", "period": period, "as_of": cutoff, "unit": UNIT,
            "national_reported": national, "regions": regions, "reconciliation": reconciliation,
            "entry_archive": entry["archive"], "processing_archive": processing["archive"],
            "publisher": entry["publisher"], "availability_basis": "FirstFetch"}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="command", required=True)
    for cmd in ("fetch", "as-of", "compare"):
        p = sub.add_parser(cmd)
        for flag in ("ledger", "store"):
            p.add_argument("--" + flag, required=True)
        if cmd != "compare":
            p.add_argument("--basis", choices=URLS, required=True)
        if cmd != "fetch":
            p.add_argument("--as-of", required=True)
            p.add_argument("--period", required=True)
        for flag in ("cores", "mem-gb", "wall-min"):
            p.add_argument("--" + flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        if args.command == "fetch":
            result = fetch(args.ledger, args.store, args.basis)
        elif args.command == "as-of":
            result = as_of(args.ledger, args.store, args.as_of, args.period, args.basis)
        else:
            result = compare(args.ledger, args.store, args.as_of, args.period)
        print(json.dumps(result, sort_keys=True))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
