"""Applies rule.md: judge61.py FORECAST.tsv PRICES.tsv HEAVY.tsv. Changes nothing and sets nothing on the answer."""
import collections
import math
import sys


def rows(path):
    return [line.split("\t") for line in open(path, encoding="utf-8").read().splitlines()]


forecast = {(int(y), int(m)): (float(crude), float(gap)) for y, m, crude, gap in rows(sys.argv[1])[1:]}
heavy = {(int(y), m): float(cell) for _, y, *cells in rows(sys.argv[3]) for m, cell in enumerate(cells, 1) if cell not in ("NA", "W", "-")}
lighter = {(int(y), m): float(cell) for name, y, *cells in rows(sys.argv[2])[1:] if name == "crude-20-25-api" for m, cell in enumerate(cells, 1) if cell not in ("NA", "W", "-")}
both = sorted(set(forecast) & set(heavy) & set(lighter))
assert all(abs(forecast[key][0] - lighter[key]) < 0.006 for key in both)
says = [forecast[key][1] for key in both]
gap = [lighter[key] - heavy[key] for key in both]
crude = [lighter[key] for key in both]
n = len(both)
mean = lambda x: math.fsum(x) / len(x)
rms = lambda x: math.sqrt(math.fsum(d * d for d in x) / len(x))


def correlation(x, y):
    a, b = mean(x), mean(y)
    return math.fsum((p - a) * (q - b) for p, q in zip(x, y)) / math.sqrt(math.fsum((p - a) ** 2 for p in x) * math.fsum((q - b) ** 2 for q in y))


print(f"{n} months from {both[0]} to {both[-1]}, gap below zero in {sum(g < 0 for g in gap)}")
print(f"mean gap {mean(gap):.3f}, FORL's discount {mean(says):.3f}, ratio {mean(says) / mean(gap):.3f}")
yearly = collections.defaultdict(list)
for key, s, g in zip(both, says, gap):
    yearly[key[0]].append((s, g))
years = {y: (mean([s for s, _ in v]), mean([g for _, g in v])) for y, v in yearly.items() if len(v) >= 6}
r = correlation([s for s, _ in years.values()], [g for _, g in years.values()])
constant, share = mean(says), mean(says) / mean(crude)
forl, one, two = rms([s - g for s, g in zip(says, gap)]), rms([constant - g for g in gap]), rms([share * c - g for c, g in zip(crude, gap)])
print(f"A level within 30 in 100: {'HOLDS' if abs(mean(says) - mean(gap)) <= 0.3 * abs(mean(gap)) else 'FAILS'} ({100 * (mean(says) / mean(gap) - 1):+.1f} in 100)")
print(f"B correlation of {len(years)} yearly means at least 0.70: {'HOLDS' if r >= 0.7 else 'FAILS'} ({r:.3f})")
print(f"C miss smaller than both guesses: {'HOLDS' if forl < one and forl < two else 'FAILS'} (FORL {forl:.3f}, one number {one:.3f}, a share {100 * share:.2f} in 100 {two:.3f})")
print("not judged: correlation of the months", f"{correlation(says, gap):.3f}")
print("year\tforl\tgap")
for y, (s, g) in years.items():
    print(f"{y}\t{s:.2f}\t{g:.2f}")
