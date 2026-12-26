"""Judgments 1 to 5 of RC-33.79. Written before a measured number of the twelve classes was opened.

Usage: judge80.py SCRIPTS SETTINGS FORECAST.tsv MEASURED.tsv
MEASURED.tsv, in the forecast's order: wind class <tab> count <tab> air C <tab> power MW <tab> lost t/h <tab> cooled C <tab> lost t/MWh, as printed."""
import csv
import sys
from pathlib import Path

import numpy as np

settings, told, seen = (Path(p) for p in sys.argv[2:5])
sys.path.insert(0, sys.argv[1])
import cooling_tower_reference as ct

ZERO, NATURAL = 273.15, 0.00088e-2
s = {row[0]: float(row[1]) for row in csv.reader(open(settings, encoding="utf-8"), delimiter="\t") if row and not row[0].startswith("#")}
own = {k: np.array([float(row[k]) for row in csv.DictReader(open(told, encoding="utf-8"), delimiter="\t")])
       for k in ("air_c", "power_mw", "wind", "lost_t_h", "lost_t_mwh", "cooled_c", "warm_c", "rival_t_h", "formula_c", "heat_mw", "zone_k")}
rows = [row for row in csv.reader(open(seen, encoding="utf-8"), delimiter="\t") if row and not row[0].startswith("#")]
assert len(rows) == 12 and all(len(row) == 7 for row in rows), "twelve classes with seven numbers"
wind, count, air, power, lost, cooled, each = (np.array([float(row[i]) for row in rows]) for i in range(7))
assert np.array_equal(air, own["air_c"]) and np.array_equal(power, own["power_mw"]), "another order of the classes"
P = ct.SEA_LEVEL * (1 - s["station_m"] / ct.FOOT / ct.FIGURES["air/nws", "pressure_altitude"]) ** (1 / ct.FIGURES["air/nws", "pressure_exponent"])
WATER_T = (s["water_low"] + s["water_high"]) / 2
humid = np.full(12, s["humidity"] / 100)


def balance(cold, warm, joule):
    """The authors' balance: the air leaves saturated at the mean of the warm and the cooled water. t/h from both towers."""
    steam = humid * ct.saturated(air + ZERO)[0]
    w_in = ct.RATIO * steam / (P - steam)
    out = (warm + cold) / 2 + ZERO
    w_out = ct.full(out, P)
    gain = ct.moist(out, w_out, P) - ct.moist(air + ZERO, w_in, P) - (w_out - w_in) * ct.liquid(cold + ZERO)
    return 2 * WATER_T * (joule / gain * (w_out - w_in) + NATURAL)


def rms(x):
    return float(np.sqrt(np.mean(np.square(x))))


def shape(x):
    return rms(x - np.mean(x))


def verdict(good):
    return "HOLDS" if good else "FAILS"


# The table's own consistency: loss over power as it is printed.
worst = np.abs(lost / power - each).max()
print(f"the table's own loss over power parts from its last column by at most {worst:.4f} t/MWh")
print("wind order in the rows:", wind.astype(int).tolist(), "as in the forecast:", bool(np.array_equal(wind, own["wind"])))
miss = own["lost_t_h"] / lost - 1
print("air C   power MW wind hours | lost measured  FORL  miss in 100 | t/MWh measured FORL | cooled measured  FORL  formula")
for i in range(12):
    print(f"{air[i]:6.3f} {power[i]:8.3f} {wind[i]:4.0f} {count[i]:5.0f} | {lost[i]:9.3f} {own['lost_t_h'][i]:9.2f} {100 * miss[i]:+7.2f} | {each[i]:.3f} {own['lost_t_mwh'][i]:.4f} | "
          f"{cooled[i]:7.3f} {own['cooled_c'][i]:7.3f} {own['formula_c'][i]:7.3f}")
calm = [int(np.where((wind == wind.min()) & (np.arange(12) // 4 == k))[0][0]) for k in range(3)]
one = 100 * rms(miss[calm])
print(f"1 lost water in calm air: {one:.2f} in 100, allowed 10: {verdict(one <= 10)}")
two = 100 * rms(miss)
print(f"2 lost water in twelve classes: {two:.2f} in 100, allowed 15: {verdict(two <= 15)}")
mine, real = own["lost_t_mwh"][calm[2]] / own["lost_t_mwh"][calm[0]], each[calm[2]] / each[calm[0]]
print(f"3 warm calm over cold calm: FORL {mine:.4f}, measured {real:.4f}, apart {100 * (mine / real - 1):+.2f} in 100, allowed 10: {verdict(abs(mine / real - 1) <= 0.10)}")
four = rms(own["cooled_c"] - cooled)
print(f"4 cooled water: {four:.3f} K, allowed 2.0: {verdict(four <= 2.0)}; mean {np.mean(own['cooled_c'] - cooled):+.3f}; the designers' formula {rms(own['formula_c'] - cooled):.3f} K")
joule = own["heat_mw"] * 1e6 / (2 * WATER_T / 3.6)
again = balance(own["cooled_c"], own["warm_c"], joule)
print(f"  the balance worked out again parts from the forecast's by at most {np.abs(again / own['rival_t_h'] - 1).max():.1e}")
measured_water = balance(cooled, cooled + own["zone_k"], joule)
rivals = {"with FORL's cooled water": own["rival_t_h"] / lost - 1, "with the measured cooled water": measured_water / lost - 1}
for name, r in rivals.items():
    print(f"  rival {name}: shape {100 * shape(r):.2f}, plain {100 * rms(r):.2f}, mean {100 * np.mean(r):+.2f} in 100; calm {100 * rms(r[calm]):.2f}")
best = min(shape(r) for r in rivals.values())
print(f"5 what is left without the mean: FORL {100 * shape(miss):.2f}, the better rival {100 * best:.2f}: {verdict(shape(miss) < best)}; plain FORL {two:.2f}, mean {100 * np.mean(miss):+.2f}")
thumb = 2 * WATER_T * own["zone_k"] * 1.8 * 0.0008
t = thumb / lost - 1
print(f"told rule of thumb: twelve classes {100 * rms(t):.2f} in 100, calm {100 * rms(t[calm]):.2f}, shape {100 * shape(t):.2f}, mean {100 * np.mean(t):+.2f}; "
      f"calm warm over cold {thumb[calm[2]] / power[calm[2]] / (thumb[calm[0]] / power[calm[0]]):.4f}")
for w in sorted(set(wind)):
    print(f"told wind class {w:.0f}: mean miss {100 * np.mean(miss[wind == w]):+.2f} in 100")
dry = (own["lost_t_h"] - 2 * WATER_T * NATURAL) / lost - 1
print(f"told no drift: twelve classes {100 * rms(dry):.2f}, calm {100 * rms(dry[calm]):.2f}")
print("JUDGED")
