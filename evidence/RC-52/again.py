"""again.py PRICES.tsv SETTINGS.jsonl: makes both columns of forecast.tsv again from the table in the repository, and judges them by rule.md once more.

PRICES.tsv is tests/fixtures/eia_refiner_prices/prices.tsv, SETTINGS.jsonl what `refinery_month settings 1000/1000/1000` printed. deflator.tsv, forecast.tsv and
figure6.tsv stand beside this script. Ends with 1 if a number of the forecast differs."""
import json
import math
import pathlib
import statistics
import sys

HERE = pathlib.Path(__file__).resolve().parent
SOLD = {"lpg": ("propane", 0.0806), "gasoline": ("gasoline", (0.1181 + 0.1155) / 2), "kerosene": ("jet", 0.1294), "diesel": ("fuel-oil-no-2", 0.1342),
        "coker-naphtha": ("gasoline", 0.1158), "heavy-oil": ("residual-over-1-sulfur", 0.1528)}
BARRELS = 637.5 / (0.910 * 0.99904 * 0.158987294928)


def table(path):
    return [line.split("\t") for line in pathlib.Path(path).read_text(encoding="utf-8").splitlines()[1:]]


price = {(s, int(y), m): float(c) for s, y, *cells in table(sys.argv[1]) for m, c in enumerate(cells, 1) if c not in ("NA", "-", "W")}
index = {int(year): float(value) for year, value in table(HERE / "deflator.tsv")}
with open(sys.argv[2], encoding="utf-8") as file:
    hour = next(line["tons_an_hour"] for line in map(json.loads, (t for t in file if t.startswith("{"))) if line.get("setting") == "1000/1000/1000")
sold = sum(hour[stock] / tons for stock, (_, tons) in SOLD.items())
wanted = {"crude-20-25-api", "crude-average", "diesel-no-2", *(series for series, _ in SOLD.values())}
judge = {int(year): float(value) for year, value in table(HERE / "figure6.tsv")}
years, columns, differs = [], ([], []), 0
for year, months, *said in table(HERE / "forecast.tsv"):
    year = int(year)
    own, rival = [], []
    for month in range(1, 13):
        if all((series, year, month) in price for series in wanted):
            at = {series: price[series, year, month] for series in wanted}
            income = sum(hour[stock] / tons * 42 * at[series] for stock, (series, tons) in SOLD.items())
            own.append((income - BARRELS * at["crude-20-25-api"]) / sold)
            rival.append((2 * at["gasoline"] + at["diesel-no-2"]) * 14 - at["crude-average"])
    years.append(year)
    for side, found, text in zip(columns, (own, rival), said):
        side.append(float(text))
        found = statistics.fmean(found) * index[2009] / index[year]
        if abs(found - float(text)) > 0.0006 or len(own) != int(months):
            differs += 1
            print("DIFFERS", year, text, round(found, 4))
print(f"forecast.tsv: {len(years)} years, {2 * len(years)} numbers made again, {differs} differ")


def rms(values):
    return math.sqrt(statistics.fmean(value * value for value in values))


truth = [judge[year] for year in years]
spread = rms([t - statistics.fmean(truth) for t in truth])
corr, miss = [], []
for name, side in zip(("FORL's refinery", "3-2-1 crack spread"), columns):
    shift = statistics.fmean(t - s for t, s in zip(truth, side))
    corr.append(statistics.correlation(truth, side))
    miss.append(rms([t - s - shift for t, s in zip(truth, side)]))
    turns = sum((b - a) * (d - c) > 0 for a, b, c, d in zip(truth, truth[1:], side, side[1:]))
    print(f"{name}: correlation {corr[-1]:.3f}; {miss[-1]:.3f} dollars off after a shift of {shift:+.2f}; the direction right {turns} times of {len(years) - 1}")
print(f"the companies' own margin strays {spread:.3f} dollars from its mean")
holds = (corr[0] > corr[1], miss[0] < miss[1], miss[0] < spread)
print("A, B, C:", *("holds" if one else "fails" for one in holds), "->", "passed" if all(holds) else "FAILED")
sys.exit(1 if differs else 0)
