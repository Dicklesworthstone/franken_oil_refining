"""Turns NOAA's hourly reports from Lake Charles Regional Airport into weather.json: one year, and the hour that the page opens with in full.

The reports are public: Global Historical Climatology Network hourly (GHCNh), station USW00003937,
https://www.ncei.noaa.gov/oa/global-historical-climatology-network/hourly/access/by-year/<year>/psv/GHCNh_USW00003937_<year>.psv
Download 2025 and 2026, then:
    python3 -I web/data/weather.py <folder>
"""
import csv
import datetime
import hashlib
import json
import re
import sys
from pathlib import Path

STATION = "USW00003937"
FIRST, HOURS = datetime.datetime(2025, 12, 1), 365 * 24  # UTC
OPENING = datetime.datetime(2026, 1, 1, 12, 53)  # the hour that the page opens with: a clear, still, misty dawn
FIELDS = {"temperature": 10, "dew_point_temperature": 10, "sea_level_pressure": 10, "wind_direction": 1, "wind_speed": 10,
          "visibility": 10, "precipitation": 10}
# Eighths of the sky that a METAR's words stand for (WMO table 2700); for those that span a range, its middle. The
# station's ceilometer sees no cloud above 12,000 feet. VV is a sky that fog or rain hides.
EIGHTHS = {"CLR": 0, "FEW": 1.5, "SCT": 3.5, "BKN": 6, "OVC": 8, "VV": 8}

files, reports = {}, {}
for year in (2025, 2026):
    path = Path(sys.argv[1]) / f"GHCNh_{STATION}_{year}.psv"
    files[path.name] = hashlib.sha256(path.read_bytes()).hexdigest()
    with path.open(newline="") as f:
        for row in csv.DictReader(f, delimiter="|"):
            when = datetime.datetime.fromisoformat(row["DATE"])
            # The routine report of the hour, made at 53 minutes past.
            if when.minute == 53 and row["temperature"]:
                reports[when] = row


def value(row, name):
    text = row[name].strip()
    if row[f"{name}_Report_Type"].strip() not in ("", "FM15"):
        # Not from the airport's own hourly report: a gap was filled from elsewhere. For rain that is often the sum of
        # many hours. The hour's own is in the remarks, in hundredths of an inch, unless the gauge was out.
        if name != "precipitation" or "PNO" in row["REM"]:
            return None
        fell = re.search(r"\bP(\d{4})\b", row["REM"].partition("RMK")[2])
        return round(int(fell[1]) * 0.254 * FIELDS[name]) if fell else 0
    if name == "wind_direction" and text in ("", "999"):
        return None  # calm, or too variable to name
    if name == "precipitation" and not text:
        return 0  # what is not reported did not fall
    return round(float(text) * FIELDS[name]) if text else None


def clouds(row):
    """Sixteenths of the sky under cloud, and the height [m] of the lowest layer that covers more than half of it, or
    else of the lowest."""
    layers = re.findall(r"\b(CLR|FEW|SCT|BKN|OVC|VV)(\d{3})?\b", row["REM"].split("RMK")[0])
    if not layers:
        return None, None
    heights = [(EIGHTHS[word], int(feet) * 30.48) for word, feet in layers if feet]
    ceiling = [h for eighths, h in heights if eighths > 4] or [h for _, h in heights]
    return round(2 * max(EIGHTHS[word] for word, _ in layers)), round(min(ceiling)) if ceiling else None


year = {name: [] for name in (*FIELDS, "cloud", "cloud_base")}
for h in range(HOURS):
    row = reports.get(FIRST + datetime.timedelta(hours=h, minutes=53))
    for name in FIELDS:
        year[name].append(value(row, name) if row else None)
    for name, v in zip(("cloud", "cloud_base"), clouds(row) if row else (None, None)):
        year[name].append(v)

row = reports[OPENING]
since = [reports.get(OPENING - datetime.timedelta(hours=h)) for h in range(24)]
rain = [float(r["precipitation"]) if r and r["precipitation"].strip() else 0.0 for r in since]
cloud, base = clouds(row)
out = Path(__file__).with_name("weather.json")
out.write_text(json.dumps({
    "source": "NOAA NCEI, Global Historical Climatology Network hourly (GHCNh)",
    "station": {"id": STATION, "name": "Lake Charles Regional Airport, Louisiana", "latitude": float(row["LATITUDE"]), "longitude": float(row["LONGITUDE"])},
    "files": files,
    "opening": {
        "utc": OPENING.isoformat(), "temperature": float(row["temperature"]), "dew_point": float(row["dew_point_temperature"]),
        "relative_humidity": float(row["relative_humidity"]), "sea_level_pressure": float(row["sea_level_pressure"]),
        "wind_direction": value(row, "wind_direction") if float(row["wind_speed"]) else None, "wind_speed": float(row["wind_speed"]), "visibility": float(row["visibility"]),
        "cloud": cloud / 16, "cloud_base": base, "rain_24h": round(sum(rain), 1), "report": row["REM"].strip(),
    },
    "units": {"temperature": "°C", "dew_point": "°C", "sea_level_pressure": "hPa", "wind_direction": "degrees from north, where it comes from; none in a calm",
              "wind_speed": "m/s", "visibility": "km, 16.1 for that or more", "precipitation": "mm in the hour", "rain_24h": "mm",
              "cloud": "share of the sky", "cloud_base": "m"},
    "year": {"from": FIRST.isoformat(), "every": "hour, at 53 minutes past, UTC", "scale": {**FIELDS, "cloud": 16, "cloud_base": 1}, **year},
}, separators=(",", ":"), ensure_ascii=False) + "\n")
have = {name: sum(v is not None for v in values) for name, values in year.items()}
print(f"{out.name}: {HOURS} hours, of which reported {have}")
print(json.loads(out.read_text())["opening"])
