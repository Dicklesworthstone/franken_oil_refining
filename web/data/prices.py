"""Turns prices.tsv, seven monthly surveys of the US Energy Information Administration, into prices.json: every month that has all seven prices.

    python3 -I web/data/prices.py web/data/prices.tsv > web/data/prices.json

The table was copied from EIA's public pages by two readers who did not see each other's copy, and the copies agree in every cell. The surveys are works of the
federal government and in the public domain. What refiners got for their products was asked until March 2022. NA is a price that the survey withheld or lacked, and a
hyphen is a month without a survey.
"""
import json
import sys

# Name on the site, the unit, and the survey's series: https://www.eia.gov/dnav/pet/hist/LeafHandler.ashx?n=PET&s=SERIES&f=M
SERIES = {
    "wti": ("$/bbl", "F003048623", "West Texas Intermediate, first purchase price"),
    "gasoline": ("$/gal", "EMA_EPM0_PWG_NUS_DPG", "motor gasoline, refiners' sales for resale"),
    "diesel": ("$/gal", "EMA_EPD2D_PWG_NUS_DPG", "No. 2 diesel, refiners' sales for resale"),
    "jet": ("$/gal", "EMA_EPJK_PWG_NUS_DPG", "kerosene-type jet fuel, refiners' sales for resale"),
    "propane": ("$/gal", "EMA_EPLLPA_PWG_NUS_DPG", "propane, refiners' sales for resale"),
    "fuel_oil": ("$/gal", "EMA_EPPRH_PWG_NUS_DPG", "residual fuel oil over 1% sulfur, refiners' sales for resale"),
    "wts": ("$/bbl", "F003048633", "West Texas Sour, first purchase price"),
}
found = {name: {} for name in SERIES}
with open(sys.argv[1], encoding="utf-8") as table:
    for line in list(table)[1:]:
        name, year, *cells = line.rstrip("\n").split("\t")
        if len(cells) != 12:
            sys.exit(f"{name} {year} has {len(cells)} months")
        found[name] |= {f"{year}-{month:02d}": cell for month, cell in enumerate(cells, 1) if cell not in ("NA", "-", "W")}
months = sorted(set.intersection(*(set(v) for v in found.values())))
json.dump({
    "publisher": "US Energy Information Administration",
    "read": "2026-12-27",
    "series": {name: {"unit": unit, "id": code, "what": what} for name, (unit, code, what) in SERIES.items()},
    "columns": ["month", *SERIES],
    "months": [[month, *(found[name][month] for name in SERIES)] for month in months],
}, sys.stdout, separators=(",", ":"))
print()
