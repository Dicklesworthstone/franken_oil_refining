#!/usr/bin/env python3
"""Every number of result.md again, from jet_fuels.tsv beside this file and the few cuts below: python3 judge.py

The rules are rule.md and rule2.md, the stamped forecasts forecast.md and the table in rule2.md."""
import math
import pathlib
import re

HERE = pathlib.Path(__file__).resolve().parent
# °F at both ends, °API, printed freezing point in °C.
CLAIR = [(302, 374, 52.1, (-96 - 32) / 1.8), (374, 455, 40.7, (-60 - 32) / 1.8), (455, 536, 35.0, (-25 - 32) / 1.8)]
AGBAMI = [(350, 425, 49.7, -45.2), (425, 500, 43.3, -23.1), (500, 575, 41.3, -0.7), (575, 650, 37.7, 16.4)]
DOBA = [(302, 392, 38.7, -102), (392, 500, 31.0, -83), (500, 644, 25.1, -45)]
SLOPE = 0.4606


def freezes_c(api, boils_f):
    """The equation on slide 141 of J. Jechura, CBEN 409, Colorado School of Mines, 1 July 2019."""
    gravity, rankine = 141.5 / (131.5 + api), boils_f + 459.67
    return (-2390.42 + 1826 * gravity + 122.49 * rankine ** (1 / 3) / gravity - 0.135 * rankine - 459.67 - 32) / 1.8


def boils_f(ten, twenty, fifty, ninety):
    """Mean average boiling point from test D86, slide 119. The points at 30 and 70% lie on straight lines."""
    mean = (ten + twenty + (fifty - twenty) / 3 + fifty + (fifty + ninety) / 2 + ninety) / 5
    slope = (ninety - ten) / 80
    return mean - math.exp(-0.94402 - 0.00865 * (mean - 32) ** 0.6667 + 2.99791 * slope**0.333)


def rms(misses):
    return math.sqrt(sum(m * m for m in misses) / len(misses))


def correlation(a, b):
    ma, mb = sum(a) / len(a), sum(b) / len(b)
    both = sum((x - ma) * (y - mb) for x, y in zip(a, b))
    return both / math.sqrt(sum((x - ma) ** 2 for x in a) * sum((y - mb) ** 2 for y in b))


def cut(from_f, to_f, api, _printed):
    return freezes_c(api, (from_f + to_f) / 2)


stamped = {m[1]: float(m[3]) for m in re.finditer(r"^\| (?:JP-4|JP-5|Jet A) \| (\d+) \| ([\d.]+) \| (-[\d.]+) \|", (HERE / "forecast.md").read_text(), re.M)}
assert len(stamped) == 98
grades = {}
for line in (HERE / "jet_fuels.tsv").read_text().splitlines()[1:]:
    grade, item, api, _, *points, _, printed = line.split("\t")
    foretold = freezes_c(float(api), boils_f(*map(float, points)))
    assert abs(foretold - stamped[item]) < 0.006, item
    if printed not in "-" and not printed.startswith("<"):
        grades.setdefault(grade, []).append((foretold, (float(printed) - 32) / 1.8, item))
print("first rule")
for grade, fuels in grades.items():
    foretold, printed = [f[0] for f in fuels], [f[1] for f in fuels]
    own = sum(printed) / len(printed)
    print(f"  {grade}: {len(fuels)} fuels, {rms([a - b for a, b in zip(foretold, printed)]):.2f} K, mean {sum(foretold) / len(foretold) - own:+.1f};",
          f"flat -40: {rms([-40 - b for b in printed]):.2f}; own mean {own:.1f}: {rms([own - b for b in printed]):.2f}; correlation {correlation(foretold, printed):.2f}")
rest = [a - b for a, b, item in grades["Jet A"] if item != "35"]
print(f"  Jet A without item 35: {rms(rest):.2f} K")
print(f"  Clair: {rms([cut(*c) - c[3] for c in CLAIR]):.2f} K,", ", ".join(f"{cut(*c) - c[3]:+.1f}" for c in CLAIR))
print("second rule")
steps, slopes, alone = [], [], []
for crude in (AGBAMI, DOBA):
    for low, high in zip(crude, crude[1:]):
        real, further = high[3] - low[3], (sum(high[:2]) - sum(low[:2])) / 3.6
        steps.append(cut(*high) - cut(*low) - real)
        slopes.append(SLOPE * further - real)
        alone.append(cut(*low) - low[3])
        print(f"  {low[3]} to {high[3]} C: printed {real:.1f} K, equation {steps[-1] + real:.2f} ({steps[-1]:+.1f}), slope {slopes[-1] + real:.2f} ({slopes[-1]:+.1f})")
print(f"  equation {rms(steps):.2f} K, slope {rms(slopes):.2f} K, equation alone {rms(alone):.2f} K")
