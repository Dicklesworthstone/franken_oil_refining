"""Turns NASA's sun photometer record at Liberty, Texas into haze.txt: how hazy the air is in each month.

UH Liberty is the AERONET station nearest to Lake Charles, 149 km west of its airport on the same latitude. Its data are
public and quality-assured (version 3, level 2.0, daily averages; principal investigator James Flynn, University of
Houston):
https://aeronet.gsfc.nasa.gov/cgi-bin/print_web_data_v3?site=UH_Liberty&year=2012&month=1&day=1&year2=2026&month2=11&day2=30&AOD20=1&AVG=20&if_no_html=1
Download that, then:
    python3 -I web/data/haze.py <file>
"""
import csv
import hashlib
import statistics
import sys
from pathlib import Path

path = Path(sys.argv[1])
lines = path.read_text(encoding="latin-1").splitlines()
table = next(i for i, line in enumerate(lines) if line.startswith("AERONET_Site,"))
months, days = {m: [] for m in range(1, 13)}, []
for row in csv.DictReader(lines[table:]):
    depth, exponent = float(row["AOD_500nm"]), float(row["440-870_Angstrom_Exponent"])
    if depth > -900 and exponent > -900:
        d, m, y = row["Date(dd:mm:yyyy)"].split(":")
        months[int(m)].append((depth, exponent))
        days.append(f"{y}-{m}-{d}")
out = [
    f"# NASA AERONET, UH_Liberty (30.097 N, 94.763 W), version 3 level 2.0, {len(days)} days from {min(days)} to {max(days)}",
    f"# Medians of the daily averages. File read: sha256 {hashlib.sha256(path.read_bytes()).hexdigest()}",
    "# month, optical depth of the haze at 500 nm, Angstrom exponent from 440 to 870 nm, days",
]
for m, v in months.items():
    out.append(f"{m} {statistics.median(a for a, _ in v):.3f} {statistics.median(b for _, b in v):.2f} {len(v)}")
Path(__file__).with_name("haze.txt").write_text("\n".join(out) + "\n")
print("\n".join(out))
