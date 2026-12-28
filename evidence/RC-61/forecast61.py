"""What FORL says a barrel of Merey may cost beside a barrel of Leona, month by month (RC-61). Plain Python, no FORL code.

    forecast61.py HOURS.jsonl PRICES.tsv [SHARE] [--table]

HOURS.jsonl holds lines of `forl refinery hour --merey N --json`. PRICES.tsv is tests/fixtures/eia_refiner_prices/prices.tsv. It never reads the prices of
crude of 20.0 degrees or less, which are the answer. SHARE is in thousandths, 200 if it is not given.
"""
import json
import math
import sys

CRUDE_T_H = 637.5
WATER_KG = 999.04 * 0.158987294928
LEONA, MEREY = 0.910, 0.968
SOLD = [  # name, streams, the survey's product, tons in a barrel of it (table MM-1 to 40 CFR part 98, subpart MM)
    ("LPG", ("LPG", "cracked_LPG"), "propane", 0.0806),
    ("gasoline", ("light_naphtha", "cracked_gasoline", "light_reformate", "heavy_reformate"), "gasoline", 0.1168),
    ("kerosene", ("kerosene",), "jet", 0.1294),
    ("diesel", ("diesel",), "fuel-oil-no-2", 0.1342),
    ("coker naphtha", ("coker_naphtha",), "gasoline", 0.1158),
    ("heavy oil", ("coker_gas_oil", "cycle_oils"), "residual-over-1-sulfur", 0.1528),
]


def hours(path):
    found = {}
    for line in open(path, encoding="utf-8"):
        said = json.loads(line)
        if "rows" in said and (said["kerosene"], said["diesel"], said["gas_oil"]) == (1000, 1000, 1000):
            made = {row["name"]: row["value"] for row in said["rows"]}
            found[said["merey"]] = [sum(made["product." + one] for one in streams) / tons / CRUDE_T_H for _, streams, _, tons in SOLD]
    return found


def survey(path):
    table = {}
    for line in open(path, encoding="utf-8").read().splitlines()[1:]:
        name, year, *cells = line.split("\t")
        for month, cell in enumerate(cells, 1):
            try:
                table[name, int(year), month] = float(cell)
            except ValueError:
                pass
    return table


def months(table):
    for name, year, month in sorted(table):
        if name != "crude-20-25-api":
            continue
        try:
            yield year, month, table[name, year, month], [42 * table[product, year, month] for _, _, product, _ in SOLD]
        except KeyError:
            pass


def discount(crude, prices, usual, mixed, share):
    merey = [a + (b - a) / share for a, b in zip(usual, mixed)]
    more = sum((m - u) * p for m, u, p in zip(merey, usual, prices))
    return crude - MEREY * WATER_KG / 1e3 * (crude / (LEONA * WATER_KG / 1e3) + more)


def main():
    told = [word for word in sys.argv[1:] if not word.startswith("--")]
    made, table = hours(told[0]), survey(told[1])
    share = int(told[2]) if len(told) > 2 else 200
    found = [(y, m, crude, discount(crude, prices, made[0], made[share], share / 1e3)) for y, m, crude, prices in months(table)]
    if "--table" in sys.argv:
        print("year\tmonth\tcrude_20_25\tforl_discount")
        for y, m, crude, gap in found:
            print(f"{y}\t{m}\t{crude:.2f}\t{gap:.4f}")
        return
    print("barrels a ton of crude: " + ", ".join(f"{name} {u:.4f} -> {u + (x - u) / (share / 1e3):.4f}"
                                                for (name, *_), u, x in zip(SOLD, made[0], made[share])))
    for first, last in ((1983, 1989), (1990, 1999), (2000, 2009), (2010, 2022), (1983, 2022)):
        some = [(crude, gap) for y, _, crude, gap in found if first <= y <= last]
        n = len(some)
        mean = math.fsum(gap for _, gap in some) / n
        price = math.fsum(crude for crude, _ in some) / n
        spread = math.sqrt(math.fsum((gap - mean) ** 2 for _, gap in some) / n)
        print(f"{first}-{last}: {n} months, crude {price:6.2f}, FORL's discount {mean:6.2f} (spread {spread:.2f}), {100 * mean / price:.1f} in 100")


main()
