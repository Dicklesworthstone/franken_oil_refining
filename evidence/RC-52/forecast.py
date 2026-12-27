"""What FORL's refinery from crude would have earned a year, 1983 to 2009, at the prices that US refiners got and paid, in 2009 dollars a barrel sold.

Written before the judge was opened: figure 6 of EIA's "Performance Profiles of Major Energy Producers 2009", the gross margin of the companies of its
Financial Reporting System. Beside it the rival, the 3-2-1 crack spread out of the same tables. `python3 -I -B forecast.py > forecast.tsv`
"""
import json
import pathlib
import statistics
import sys

HERE = pathlib.Path(__file__).resolve().parent
EIA = HERE.parent / "eia"
prices = {}
for name in ("prices.tsv", "more_a.tsv"):
    for line in (EIA / name).read_text().splitlines():
        cells = line.split("\t")
        if cells[1].isdigit():
            for month, cell in enumerate(cells[2:], 1):
                try:
                    prices[(cells[0], int(cells[1]), month)] = float(cell)
                except ValueError:
                    pass
index = {int(y): float(v) for y, v in (line.split("\t") for line in (HERE / "deflator.tsv").read_text().splitlines()[1:])}
# Metric tons in a barrel: table MM-1 to subpart MM of 40 CFR part 98; Leona's own specific gravity of 0.910 for the crude.
SOLD = {
    "lpg": ("propane", 0.0806),
    "gasoline": ("gasoline", (0.1181 + 0.1155) / 2),
    "kerosene": ("jet", 0.1294),
    "diesel": ("fueloil", 0.1342),
    "coker-naphtha": ("gasoline", 0.1158),
    "heavy-oil": ("sourresidual", 0.1528),
}
CRUDE_T = 0.910 * 0.99904 * 0.158987294928
hour = next(h for h in json.loads((HERE / "makes.json").read_text()) if h["setting"] == "1000/1000/1000")["tons_an_hour"]
crude_bbl = 637.5 / CRUDE_T
sold_bbl = sum(hour[stock] / tons for stock, (_, tons) in SOLD.items())
print(f"crude {crude_bbl:.1f} bbl an hour, sold {sold_bbl:.1f} bbl an hour", file=sys.stderr)
print("year\tmonths\tforl\tcrack_321")
for year in range(1983, 2010):
    own, rival = [], []
    for month in range(1, 13):
        wanted = ("heavycrude", "crude", "propane", "gasoline", "jet", "fueloil", "sourresidual", "diesel")
        at = {name: prices.get((name, year, month)) for name in wanted}
        if any(value is None for value in at.values()):
            continue
        income = sum(hour[stock] / tons * 42 * at[series] for stock, (series, tons) in SOLD.items())
        own.append((income - crude_bbl * at["heavycrude"]) / sold_bbl)
        rival.append((2 * at["gasoline"] + at["diesel"]) * 42 / 3 - at["crude"])
    to_2009 = index[2009] / index[year]
    print(f"{year}\t{len(own)}\t{statistics.mean(own) * to_2009:.3f}\t{statistics.mean(rival) * to_2009:.3f}")
