"""ratios.py PRICES.tsv: the price of a ton over the price of a ton of crude in every month that has all prices, beside the month's made-up usual prices."""
import math
import pathlib
import statistics
import sys

# The survey's product, metric tons a barrel (table MM-1 to 40 CFR part 98), the month's usual price in dollars a ton. Its crude costs 480.
STOCKS = {"lpg": ("propane", 0.0806, 450), "gasoline": ("gasoline", 0.1168, 700), "kerosene": ("jet", 0.1294, 740), "diesel": ("fuel-oil-no-2", 0.1342, 710),
          "heavy-oil": ("residual-over-1-sulfur", 0.1528, 430)}
CRUDE, CRUDE_T = "crude-20-25-api", 0.14453954708
rows = [line.split("\t") for line in pathlib.Path(sys.argv[1]).read_text(encoding="utf-8").splitlines()[1:]]
price = {(s, int(y), m): float(c) for s, y, *cells in rows for m, c in enumerate(cells, 1) if c not in ("NA", "-", "W")}
wanted = {CRUDE, *(series for series, *_ in STOCKS.values())}
months = [(y, m) for y in range(1983, 2023) for m in range(1, 13) if all((s, y, m) in price for s in wanted)]


def place(values, share):
    return sorted(values)[int(share * (len(values) - 1))]


def moves(logs):
    pairs = zip(zip(months, logs), zip(months[1:], logs[1:]))
    return statistics.pstdev([b - a for ((y, m), a), ((v, n), b) in pairs if 12 * v + n - 12 * y - m == 1])


crude = [price[(CRUDE, *at)] / CRUDE_T for at in months]
print(f"{len(months)} months; made up, 5 in 100 lower, middle, 5 in 100 higher; spread of the monthly change of the ratio's logarithm")
for stock, (series, tons, usual) in STOCKS.items():
    ratio = [price[(series, *at)] * 42 / tons / one for at, one in zip(months, crude)]
    print(f"{stock}: {usual / 480:.2f}; {place(ratio, 0.05):.2f} {place(ratio, 0.5):.2f} {place(ratio, 0.95):.2f}; {moves([math.log(r) for r in ratio]):.3f}")
print(f"crude itself: {moves([math.log(c) for c in crude]):.3f}")
