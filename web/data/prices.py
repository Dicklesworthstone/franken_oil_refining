"""Turns the US Energy Information Administration's daily spot price workbook into prices.json: the last year of trading days.

The workbook is public: https://www.eia.gov/dnav/pet/xls/PET_PRI_SPT_S1_D.xls (page: https://www.eia.gov/dnav/pet/pet_pri_spt_s1_d.htm).
    uv run --no-project --with xlrd python -I web/data/prices.py <workbook>
"""
import datetime
import json
import sys

import xlrd

# Name on the site, then the words that pick out one column in the workbook.
SERIES = [
    ("wti", "Cushing, OK WTI Spot Price"),
    ("gasoline", "U.S. Gulf Coast Conventional Gasoline Regular"),
    ("diesel", "U.S. Gulf Coast Ultra-Low Sulfur No 2 Diesel"),
    ("jet", "U.S. Gulf Coast Kerosene-Type Jet Fuel"),
    ("propane", "Mont Belvieu, TX Propane"),
]
DAYS = 250

book = xlrd.open_workbook(sys.argv[1])
found = {}
for sheet in book.sheets():
    if sheet.name == "Contents":
        continue
    titles = sheet.row_values(2)
    for name, words in SERIES:
        for column, title in enumerate(titles):
            if str(title).startswith(words):
                found[name] = {
                    datetime.date(1899, 12, 30) + datetime.timedelta(days=int(sheet.cell_value(r, 0))): sheet.cell_value(r, column)
                    for r in range(3, sheet.nrows)
                    if sheet.cell_value(r, column) != ""
                }
missing = [name for name, _ in SERIES if name not in found]
if missing:
    sys.exit(f"The workbook has no column for {missing}")
days = sorted(set.intersection(*(set(v) for v in found.values())))[-DAYS:]
json.dump({
    "publisher": "US Energy Information Administration",
    "page": "https://www.eia.gov/dnav/pet/pet_pri_spt_s1_d.htm",
    "read": "2026-12-22",
    "units": {"wti": "$/bbl", "gasoline": "$/gal", "diesel": "$/gal", "jet": "$/gal", "propane": "$/gal"},
    "columns": ["day"] + [name for name, _ in SERIES],
    "days": [[d.isoformat()] + [f"{found[name][d]:.10g}" for name, _ in SERIES] for d in days],
}, sys.stdout, separators=(",", ":"))
print()
