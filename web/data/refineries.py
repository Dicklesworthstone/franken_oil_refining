"""Turns EIA's refinery survey into refineries.json: what each US refinery can recover in sulfur, as reported.

The workbook is public: refcap26.xlsx of https://www.eia.gov/petroleum/refinerycapacity/ (Form EIA-820, capacities on
January 1, 2026). Download it, then:
    python3 -I web/data/refineries.py <refcap26.xlsx>
"""
import hashlib
import json
import statistics
import sys
import zipfile
from pathlib import Path
from xml.etree import ElementTree

N = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
path = Path(sys.argv[1])
with zipfile.ZipFile(path) as book:
    words = ["".join(t.text or "" for t in s.iter(N + "t")) for s in ElementTree.fromstring(book.read("xl/sharedStrings.xml"))]
    cells = []
    for r in ElementTree.fromstring(book.read("xl/worksheets/sheet1.xml")).iter(N + "row"):
        row = {}
        for c in r.findall(N + "c"):
            v = c.find(N + "v")
            if v is not None:
                row[c.get("r").rstrip("0123456789")] = words[int(v.text)] if c.get("t") == "s" else v.text
        cells.append(row)
names = cells[0]
rows = [{names[k]: v for k, v in r.items()} for r in cells[1:]]

# What is read, and from which of the survey's columns.
WANTED = {
    "SULFUR (SHORT TONS/DAY)": ("sulfur", "Production Capacity, Current Year"),
    "HYDROGEN (MMCFD)": ("hydrogen", "Production Capacity, Current Year"),
    "TOTAL OPERABLE CAPACITY": ("crude", "Atmospheric Crude Distillation Capacity (barrels per calendar day)"),
}
sites = {}
for r in rows:
    key, column = WANTED.get(r.get("PRODUCT", "").strip(), (None, ""))
    if key and r["SUPPLY"].startswith(column):
        site = sites.setdefault((r["COMPANY_NAME"], r["SITE"], r["STATE_NAME"]), {})
        if key in site:
            sys.exit(f"{r['SITE']} reports {key} twice")
        site[key] = float(r["QUANTITY"])

plants = [{"company": c, "site": s, "state": st, **v} for (c, s, st), v in sorted(sites.items()) if v.get("sulfur")]
median = statistics.median(p["sulfur"] for p in plants)
out = Path(__file__).with_name("refineries.json")
out.write_text(json.dumps({
    "source": "US Energy Information Administration, Refinery Capacity Report, Form EIA-820, January 1, 2026",
    "url": "https://www.eia.gov/petroleum/refinerycapacity/refcap26.xlsx",
    "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
    "units": {"sulfur": "short tons a day", "hydrogen": "million cubic feet a day", "crude": "barrels a calendar day"},
    "median_sulfur": median,
    "refineries": plants,
}, indent=1) + "\n")
print(f"{out.name}: {len(plants)} refineries recover sulfur, median {median} short tons a day, {sum(p['sulfur'] for p in plants):,.0f} in all")
