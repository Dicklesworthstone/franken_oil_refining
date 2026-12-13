#!/usr/bin/env python3
"""Capture and replay EIA's monthly, key-free regional refinery series workbooks.

  python scripts/forecast/eia_refinery_controls.py capture --metric all --region 'PADD 3' \
      --ledger LEDGER --store STORE --cores 1 --mem-gb 1 --wall-min 2
  python scripts/forecast/eia_refinery_controls.py as-of --metric charge --region 'PADD 3' \
      --start 2023-01 --end 2023-03 --as-of UTC --ledger LEDGER --store STORE --cores 1 --mem-gb 1 --wall-min 1

select(ledger, store, cutoff, region, start, end, metric, digest=None) returns
the authenticated capture receipt and one status and value per requested month.
Refinery net input is a monthly volume; stocks are month-end refinery inventories.
Gravity and sulfur are the publisher's receipts-or-inputs weighted averages.
"""
import argparse
import io
import json
import math
import struct
import sys
from decimal import Decimal

import crude_stock_flow as stock
import eia_vintages as eia
import eia_workbook_archive as archive
import forl_forecast as ff
import refinery_quality as quality


SOURCE = "SRC:EIA-04"
PARSER = "forl.eia.refinery-series@1"
AREAS = ("East Coast", "Midwest", "Gulf Coast", "Rocky Mountain", "West Coast")
METRICS = {
    "charge": ("Refinery Net Input of Crude Oil (Thousand Barrels)", stock.UNIT),
    "stocks": ("Crude Oil Stocks at Refineries (Thousand Barrels)", stock.UNIT),
    "api_gravity": ("API Gravity (Weighted Average) of Crude Oil Input to Refineries (Degrees)", "degrees API at 60 F"),
    "sulfur_percent": ("Sulfur Content (Weighted Average) of Crude Oil Input to Refineries (Percent)", "percent by weight"),
}


def identity(region, metric):
    if not isinstance(region, str) or region not in stock.REGIONS or not isinstance(metric, str) or metric not in METRICS:
        eia.unsupported("expected a U.S. or PADD refinery control and a known metric")
    us = region == "US"
    area = "U.S." if us else f"{AREAS[int(region[-1])-1]} ({region})"
    suffix = "US" if us else "P"+region[-1]
    keys = {"charge": "MCRRO_"+("NUS" if us else "R"+region[-1]+"0")+"_1",
            "stocks": "MCRRS"+suffix+"1", "api_gravity": "MCRAP"+suffix+"2", "sulfur_percent": "MCRS1"+suffix+"2"}
    series = keys[metric]
    title, unit = METRICS[metric]
    return {"series": series, "title": f"{area} {title}", "unit": unit,
            "url": f"https://www.eia.gov/dnav/pet/hist_xls/{series}m.xls"}


def published_value(cell, metric, xlrd):
    if cell.ctype in (xlrd.XL_CELL_EMPTY, xlrd.XL_CELL_BLANK):
        return {"value": None, "status": "Unreported"}
    if cell.ctype == xlrd.XL_CELL_TEXT and cell.value in ("", "-", "--", "NA", "W"):
        return {"value": None, "status": "Withheld" if cell.value == "W" else "Unreported"}
    if cell.ctype != xlrd.XL_CELL_NUMBER or not math.isfinite(cell.value):
        eia.unsupported("unexpected numeric cell in EIA refinery series")
    v = Decimal(str(cell.value))
    if metric in ("charge", "stocks"):
        if v < 0 or v != v.to_integral_value():
            eia.unsupported("expected a whole nonnegative monthly volume in thousand barrels")
        value = str(int(v))
    else:
        if (metric == "api_gravity" and v <= Decimal("-131.5")) or (metric == "sulfur_percent" and not 0 <= v <= 100):
            eia.unsupported("published refinery quality is outside its physical domain")
        value = format(v, "f")
    return {"value": value, "status": "Reported"}


def read_series(data, region, metric):
    spec = identity(region, metric)
    try:
        import xlrd
    except ImportError:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="Python xlrd is required for EIA XLS files") from None
    try:
        book = xlrd.open_workbook(file_contents=data, on_demand=True, logfile=io.StringIO())
        try:
            contents = book.sheet_by_name("Contents")
            title = contents.cell_value(2, 1)
            # EIA uses both Degree and Degrees in its labels for API gravity.
            allowed = {spec["title"]}
            if metric == "api_gravity":
                allowed.add(spec["title"].replace("(Degrees)", "(Degree)"))
            if title not in allowed or contents.row_values(6)[1:5] != ["Data 1", title, 1, "Monthly"]:
                eia.unsupported("EIA contents must identify one monthly series with the requested title")
            sheet = book.sheet_by_name("Data 1")
            if (sheet.ncols != 2 or sheet.row_values(1) != ["Sourcekey", spec["series"]]
                    or sheet.row_values(2) != ["Date", title]):
                eia.unsupported("EIA workbook series, refinery region, measure or unit differs from the requested control")
            results = {}
            for idx in range(3, sheet.nrows):
                date = sheet.cell(idx, 0)
                if date.ctype != xlrd.XL_CELL_DATE:
                    eia.unsupported("EIA refinery series requires dated monthly observations")
                period = xlrd.xldate_as_datetime(date.value, book.datemode).strftime("%Y-%m")
                if period in results:
                    eia.unsupported("EIA refinery series repeats a month")
                results[period] = published_value(sheet.cell(idx, 1), metric, xlrd)
            if not results:
                eia.unsupported("EIA refinery workbook contains no months")
            return results
        finally:
            book.release_resources()
    except (xlrd.XLRDError, xlrd.compdoc.CompDocError, IndexError, KeyError, ValueError, OverflowError, struct.error) as exc:
        eia.unsupported(f"invalid EIA refinery XLS workbook: {exc}")


def capture(ledger, store, region, metric):
    spec = identity(region, metric)
    return archive.capture(ledger, store, url=spec["url"], source_id=SOURCE, parser=PARSER,
                           validate=lambda data: read_series(data, region, metric))


def select(ledger, store, cutoff, region, start, end, metric, digest=None):
    """Select one authenticated workbook and project its exact monthly observations."""
    spec = identity(region, metric)
    periods = quality.month_window(start, end, cutoff)
    data, receipt = archive.select(ledger, store, cutoff, url=spec["url"], source_id=SOURCE, parser=PARSER)
    if digest is not None and receipt["blake3"] != digest:
        raise ff.Refused(505, "digest_mismatch", 8, detail="selected refinery workbook differs from the supplied digest")
    if end >= receipt["utc"][:7]:
        raise ff.Refused(510, "lookahead_violation", 3, detail="the captured edition predates the reporting month's end")
    observations = read_series(data, region, metric)
    return {"source_id": SOURCE, "region": region, "metric": metric, **spec, "archive": receipt, "as_of": cutoff,
            "months": {p: observations.get(p, {"value": None, "status": "Absent"}) for p in periods}}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    cmd = parser.add_subparsers(dest="command", required=True)
    fetch = cmd.add_parser("capture", help="retain original EIA monthly series workbooks")
    replay = cmd.add_parser("as-of", help="replay controls visible at a UTC cutoff")
    for arg in ("as-of", "start", "end"):
        replay.add_argument("--"+arg, required=True)
    for action in (fetch, replay):
        action.add_argument("--region", required=True, choices=sorted(stock.REGIONS))
        action.add_argument("--metric", required=True, choices=("all", *METRICS))
        for arg in ("ledger", "store"):
            action.add_argument("--"+arg, required=True)
        for arg in ("cores", "mem-gb", "wall-min"):
            action.add_argument("--"+arg, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        keys = METRICS if args.metric == "all" else (args.metric,)
        if args.command == "capture":
            receipts = {k: capture(args.ledger, args.store, args.region, k) for k in keys}
            result = {"region": args.region, "receipts": receipts,
                      "as_of": max((r["utc"] for r in receipts.values()), key=ff.epoch)}
        else:
            result = {k: select(args.ledger, args.store, args.as_of, args.region, args.start, args.end, k) for k in keys}
        print(json.dumps(result, sort_keys=True))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
