"""Judgments 1 to 7 of RC-33.80. Written before a measured temperature or pressure of either plant was opened.

Usage: judge81.py SCRIPTS FORECAST.tsv MEASURED.tsv
MEASURED.tsv: case <tab> quantity <tab> number as printed. For humboldt-a1 to -d4: turning, outlet (degrees Fahrenheit). For humboldt-a to -d:
cleanliness. For poland-200-1 to -5: outlet, steam_temperature (degrees Celsius), pressure, pressure_authors (kPa, second table)."""
import csv
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, sys.argv[1])
import condenser_service_reference as cs
from condenser_reference import HANDBOOK

ZERO = cs.ZERO
own = {(r["case"], r["law"], r["quantity"]): float(r["value"]) for r in csv.DictReader(open(sys.argv[2], encoding="utf-8"), delimiter="\t")}
seen = {}
for case, quantity, printed in csv.reader(open(sys.argv[3], encoding="utf-8"), delimiter="\t"):
    assert (case, quantity) not in seen, (case, quantity)
    seen[case, quantity] = float(printed)
PASSES = ("first_pass", "second_pass")


def rms(x):
    return float(np.sqrt(np.mean(np.square(x))))


def verdict(good):
    return "HOLDS" if good else "FAILS"


def measured(name):
    """The two coefficients of an instrumented tube from its own thermometers, W/(m2 K)."""
    h = lambda quantity: cs.said("humboldt", quantity)
    steam = cs.celsius(h("steam_temperature")) + ZERO
    ends = [cs.celsius(cs.said(name, "inlet")) + ZERO] + [cs.celsius(seen[name, spot]) + ZERO for spot in ("turning", "outlet")]
    m3_s = cs.said(name, "water_flow") * cs.GALLON / 60
    salt = m3_s * h("salt_water_density") * cs.POUND / cs.FOOT**3 * h("salt_water_heat") * cs.BTU_LB_F
    kg_s = m3_s * cs.density(ends[0])
    surface = h("tube_area") * cs.FOOT**2
    return np.array([cs.told(kg_s * cs.heat_capacity((ends[i] + ends[i + 1]) / 2) if name.endswith("1") else salt, steam, ends[i], ends[i + 1], surface) for i in (0, 1)])


def foretold(name, law="laboratory"):
    return np.array([own[name, law, quantity] for quantity in PASSES])


tubes = [name for name in dict.fromkeys(case for case, _ in seen) if name.startswith("humboldt-") and name[-1].isdigit()]
assert len(tubes) == 15, tubes
real = {name: measured(name) for name in tubes}
print("tube        measured W/(m2 K)     FORL laboratory   miss in 100     in service      no factor")
for name in tubes:
    parts = [100 * (foretold(name, law) / real[name] - 1) for law in ("laboratory", "in_service", "single")]
    print(f"{name:12}{real[name][0]:8.1f}{real[name][1]:8.1f}  {foretold(name)[0]:8.1f}{foretold(name)[1]:8.1f}  " + "  ".join(f"{p[0]:+7.2f}{p[1]:+7.2f}" for p in parts))

for number, words, tube in ((1, "new tubes, distilled water", "1"), (2, "new tubes, plant's water", "2")):
    names = [f"humboldt-{place}{tube}" for place in "abcd"]
    miss = np.array([foretold(name) / real[name] - 1 for name in names])
    print(f"{number} {words}: {100 * rms(miss):.2f} in 100 over {miss.size}, allowed 10: {verdict(rms(miss) <= 0.10)}; without D {100 * rms(miss[:3]):.2f}; mean {100 * miss.mean():+.2f}; "
          f"first pass {100 * miss[:, 0].mean():+.2f}, second {100 * miss[:, 1].mean():+.2f}")
    for law in ("in_service", "single"):
        other = np.array([foretold(name, law) / real[name] - 1 for name in names])
        print(f"  told {law}: {100 * rms(other):.2f} in 100, mean {100 * other.mean():+.2f}")

names = [f"humboldt-{place}1" for place in "abcd"]
both = np.array([real[name].mean() for name in names])
standard = both / np.array([seen[f"humboldt-{place}", "cleanliness"] for place in "abcd"])
mine = np.array([foretold(name).mean() for name in names])
first = rms(mine / both - 1) < rms(standard / both - 1)
print(f"3a mean of both passes: FORL misses by {100 * rms(mine / both - 1):.2f} in 100, the Heat Exchange Institute by {100 * rms(standard / both - 1):.2f}: {verdict(first)}; "
      f"measured {np.round(both, 0).tolist()}, standard {np.round(standard, 0).tolist()}, FORL {np.round(mine, 0).tolist()}")
new = [name for name in tubes if name[-1] in "12"]
sixteen = np.concatenate([foretold(name) / real[name] - 1 for name in new])
flat = np.concatenate([HANDBOOK / real[name] - 1 for name in new])
second = rms(sixteen) < rms(flat)
print(f"3b sixteen passes: FORL {100 * rms(sixteen):.2f} in 100, the handbook's {HANDBOOK:.0f} W/(m2 K) {100 * rms(flat):.2f}: {verdict(second)}")
print(f"3 better than two rivals: {verdict(first and second)}")
for spot, words in enumerate(("first pass", "second pass")):
    order = lambda of: "".join(sorted("abcd", key=lambda place: -of(f"humboldt-{place}1")[spot]))
    print(f"  told, places from best to worst in the {words}: measured {order(lambda n: real[n])}, FORL {order(foretold)}")
for name in tubes:
    if name[-1] in "34":
        dirt = 1 / real[name] - 1 / foretold(name)
        print(f"  told {name}, old: FORL {100 * (foretold(name) / real[name] - 1).mean():+.1f} in 100; dirt that would explain it {1e5 * dirt[0]:.2f} and {1e5 * dirt[1]:.2f} e-5 m2 K/W")

cold, flow, brings = cs.loads()
warm, pressure, authors, printed = (np.array([seen[f"poland-200-{n}", q] for n in range(1, 6)]) for q in ("outlet", "pressure", "pressure_authors", "steam_temperature"))


def boiling(pascal):
    """The temperature of saturated steam, K, by halving."""
    low, high = 273.2, 373.0
    for _ in range(60):
        middle = (low + high) / 2
        low, high = (middle, high) if cs.saturated(middle)[0] < pascal else (low, middle)
    return (low + high) / 2


at = lambda kpa: np.array([boiling(1000 * p) for p in kpa])
steam = at(pressure)
whole = cs.polish(steam, cold, warm + ZERO, flow)
of = lambda law, quantity: np.array([own[f"poland-200-{n}", law, quantity] for n in range(1, 6)])
print("load  measured kPa  FORL kPa  authors kPa | W/(m2 K) measured  FORL  laboratory | steam C from kPa  printed  FORL | outlet C measured  FORL")
for i in range(5):
    print(f"{i + 1}  {pressure[i]:.2f} {of('in_service', 'pressure')[i] / 1000:.3f} {authors[i]:.2f} | {whole[i]:.0f} {of('in_service', 'coefficient')[i]:.0f} {of('laboratory', 'coefficient')[i]:.0f} | "
          f"{steam[i] - ZERO:.2f} {printed[i]:.2f} {of('in_service', 'steam')[i] - ZERO:.2f} | {warm[i]:.2f} {of('in_service', 'outlet')[i] - ZERO:.2f}")
four = of("in_service", "coefficient") / whole - 1
print(f"4 the whole condenser: {100 * rms(four):.2f} in 100, allowed 15: {verdict(rms(four) <= 0.15)}; mean {100 * four.mean():+.2f}")
off = of("in_service", "pressure") / 1000 - pressure
print(f"5 the steam's pressure: {rms(off):.3f} kPa, allowed 0.2: {verdict(rms(off) <= 0.2)}; mean {off.mean():+.3f}")
old = of("laboratory", "coefficient") / whole - 1
print(f"6 service against laboratory: {100 * rms(four):.2f} and {100 * rms(old):.2f} in 100: {verdict(rms(four) < rms(old))}")
theirs = authors - pressure
print(f"7 against the authors' formula: {rms(off):.3f} and {rms(theirs):.3f} kPa: {verdict(rms(off) < rms(theirs))}")
for law in dict.fromkeys(law for case, law, _ in own if case.startswith("poland")):
    c, p = of(law, "coefficient") / whole - 1, of(law, "pressure") / 1000 - pressure
    print(f"  told {law}: coefficient {100 * rms(c):.2f} in 100, mean {100 * c.mean():+.2f}; pressure {rms(p):.3f} kPa, mean {p.mean():+.3f}")
gap = of("in_service", "outlet") - ZERO - warm
print(f"  told water's outlet: {rms(gap):.2f} K, mean {gap.mean():+.2f}")
took = flow * cs.heat_capacity((cold + warm + ZERO) / 2) * (warm + ZERO - cold)
print(f"  told heat of the water over heat of the steam: {np.round(took / brings, 3).tolist()}")
again, _ = cs.settles(cs.laws()["in_service"], cold, flow, took)
p = np.array([cs.saturated(t)[0] for t in again]) / 1000 - pressure
print(f"  told pressure with the heat that the water took: {rms(p):.3f} kPa, mean {p.mean():+.3f}")
print(f"  told printed steam temperature less the one of the printed pressure: {np.round(printed + ZERO - steam, 2).tolist()} K")
for name, by in (("less", -0.05), ("more", 0.05)):
    print(f"  told 0.05 kPa {name} on the gauge moves the measured coefficient by {np.round(100 * (cs.polish(at(pressure + by), cold, warm + ZERO, flow) / whole - 1), 1).tolist()} in 100")
