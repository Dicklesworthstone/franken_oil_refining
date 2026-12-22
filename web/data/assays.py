"""Turns the Strategic Petroleum Reserve's crude assay workbooks into assays.json, cell by cell, with no rounding.

The workbooks are the US Department of Energy's, public, from https://www.spr.doe.gov/reports/Crude_Oil_Assays.html.
Download the eight, then:
    uv run --no-project --with openpyxl --with xlrd python -I web/data/assays.py <folder>
"""
import datetime
import json
import sys
from pathlib import Path

import openpyxl
import xlrd

FILES = [
    ("bc-sweet", "Bayou Choctaw", "sweet", "bc-sweet.xls"),
    ("wh-sweet", "West Hackberry", "sweet", "wh-sweet.xlsx"),
    ("bm-sweet", "Bryan Mound", "sweet", "bm-sweet.xlsx"),
    ("bh-sweet", "Big Hill", "sweet", "bh-sweet.xlsx"),
    ("bm-sour", "Bryan Mound", "sour", "bm-sour.xlsx"),
    ("wh-sour", "West Hackberry", "sour", "wh-sour.xlsx"),
    ("bc-sour", "Bayou Choctaw", "sour", "bc-sour.xls"),
    ("bh-sour", "Big Hill", "sour", "bh-sour.xlsx"),
]
# Rows count from 1 and columns from 0, as in the workbooks.
CUTS = {"mass": 26, "volume": 24, "density": 28, "sulfur": 30, "hydrogen": 43, "nitrogen": 45, "nickel": 58, "vanadium": 59}
COLUMNS = range(2, 10)  # gas, then seven distilled cuts
ATMOSPHERIC, VACUUM = 10, 12  # what is left above 650 °F and above 1050 °F


def sheet(path):
    if path.read_bytes()[:2] == b"PK":
        book = openpyxl.load_workbook(path, data_only=True, read_only=True)
        return [list(r) for r in book.worksheets[0].iter_rows(values_only=True)]
    first = xlrd.open_workbook(path).sheets()[0]
    return [first.row_values(r) for r in range(first.nrows)]


def text(value):
    """A reading as the workbook has it. A star marks a calculated value; "less than" reads as none found."""
    if value in (None, ""):
        return None
    words = f"{value:.10g}" if isinstance(value, (int, float)) else str(value).strip().replace("*", "").strip()
    if words.startswith("<"):
        return "0"
    float(words)
    return words


def day(value):
    if isinstance(value, datetime.datetime):
        return value.date().isoformat()
    return (datetime.date(1899, 12, 30) + datetime.timedelta(days=int(value))).isoformat()


crudes = []
for key, site, kind, name in FILES:
    rows = sheet(Path(sys.argv[1]) / name)

    def at(row, column):
        return rows[row - 1][column]

    def cut(c):
        return {k: text(at(r, c)) for k, r in CUTS.items()}

    crudes.append({
        "id": key, "site": site, "kind": kind, "reported": day(at(6, 12)),
        "api": text(at(13, 3)), "density": text(at(12, 3)), "sulfur": text(at(14, 3)),
        "cuts": [cut(c) for c in COLUMNS],
        "vacuum_residue": cut(VACUUM),
        "atmospheric_residue": cut(ATMOSPHERIC) | {"cst_130f": text(at(49, ATMOSPHERIC)), "cst_180f": text(at(50, ATMOSPHERIC))},
        "diesel_cst": {"cst_100f": text(at(48, 7)), "cst_130f": text(at(49, 7))},
    })

json.dump({
    "publisher": "US Department of Energy, Strategic Petroleum Reserve",
    "page": "https://www.spr.doe.gov/reports/Crude_Oil_Assays.html",
    "read": "2026-12-22",
    "upper_f": [None, 175, 250, 375, 530, 650, 850, 1050],
    "crudes": crudes,
}, sys.stdout, indent=1, ensure_ascii=False)
print()
