#!/usr/bin/env python3
"""The second calculation of the air cooler (RC-33.37). It gave the forecast that was posted before the answers were read. It writes nothing.

    python3 scripts/plant/air_cooler_reference.py [--check] [--score] [--after]

`--check` fits the law, its variants and its rivals to campaign DC-cal again and calculates every column of tests/fixtures/plant/air_cooler_forecast.tsv
once more. `--score` compares that forecast with the measured points. `--after` shows how sure the lead over the best rival is. That was looked at once
the answers were known.

Water is IAPWS SR6-08(2011) here, at one atmosphere, and FrankenSim's IF97 in FORL. Dry air is NASA's in both. The marching goes the other way: here from
the warm end with the air settled in rounds, in FORL (`crates/forl-flowsheet/src/air_cooler.rs`) from the cold end with the outlet searched.
"""
import csv
import sys
from pathlib import Path

import numpy as np
from scipy.optimize import least_squares

sys.path.insert(0, str(Path(__file__).resolve().parent))
import condenser_reference as water
import cooling_tower_reference as moist


def table(name):
    with open(water.PLANT / name, encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


ZERO = water.ZERO
SIZE = {f["quantity"]: float(f["printed"]) for f in table("figures.tsv") if f["case"] == "air_cooler/almeria"}
HANDBOOK = sum(float(f["printed"]) for f in table("figures.tsv") if f["case"] == "air_cooler/handbook") / 2
TUBES, PASSES, LENGTH = int(SIZE["tubes"]), int(SIZE["passes"]), SIZE["length"]
OUTER, INNER = SIZE["outer_diameter"] / 1000, SIZE["inner_diameter"] / 1000
FULL = 100 * SIZE["air_a_percent"] - SIZE["air_less"]  # kg/s of air at full speed
CELLS = 10  # along each pass
SHARE = 0.1  # by which the range of the fit is widened

POSTED = table("air_cooler_forecast.tsv")
RUNS = [r for r in table("air_cooler_runs.tsv") if float(r["w_fan"]) > 0]  # the cooler stands still at six points of CC-val
CAMPAIGN = np.array([r["campaign"] for r in RUNS])
AIR, WARM, FAN, FLOW, COOLED = (np.array([float(r[k]) for r in RUNS]) for k in ("Tamb", "Tin", "w_fan", "q", "Tout"))
KG_S = FLOW / 3600 * water.density(WARM + ZERO)
WIND = SIZE["air_a_percent"] * FAN - SIZE["air_less"]
CAL = CAMPAIGN == "DC-cal"
EVERY = np.ones(len(RUNS), bool)
MEAN_AIR = AIR[CAL].mean() + ZERO


def film(t, each):
    """Gnielinski inside a tube that carries `each` kg/s."""
    mu, k, c = water.viscosity(t), water.conductivity(t), water.heat_capacity(t)
    re, pr = 4 * each / (np.pi * INNER * mu), mu * c / k
    f8 = 1 / (8 * (0.79 * np.log(re) - 1.64) ** 2)
    return f8 * (re - 1000) * pr / (1 + 12.7 * np.sqrt(f8) * (pr ** (2 / 3) - 1)) * k / INNER


def cooler(ambient, warm, water_kg_s, air_kg_s, fins, tubes=TUBES, against=True, inside=film):
    """Outlet of the water, K. `fins` is the conductance in W/(m K) of tube from the water's film to the air."""
    piece = LENGTH / CELLS * tubes
    c_air = air_kg_s / CELLS * (moist.dry(ambient + 1.0) - moist.dry(ambient))
    rows = list(range(PASSES - 1, -1, -1)) if against else list(range(PASSES))  # row 0 meets the fresh air
    enters = np.repeat(ambient[None, None, :], PASSES, axis=0).repeat(CELLS, axis=1)
    leaves = warm
    for _ in range(200):
        t, after = warm, np.empty_like(enters)
        for number, row in enumerate(rows):
            for x in range(CELLS) if number % 2 == 0 else range(CELLS - 1, -1, -1):
                passes = piece / (1 / (inside(t, water_kg_s / tubes) * np.pi * INNER) + 1 / fins)
                share, c_water = 1 - np.exp(-passes / c_air), water_kg_s * water.heat_capacity(t)
                heat = c_air * share * (t - enters[row, x]) / (1 + c_air * share / (2 * c_water))
                after[row, x] = enters[row, x] + heat / c_air
                t = t - heat / c_water
        moved, leaves = np.max(np.abs(t - leaves)), t
        enters[1:] = after[:-1]
        if moved < 1e-10:
            return leaves
    raise ArithmeticError("the air does not settle")


def law(p, at, volume=False, **how):
    """p is the logarithm of the fins' conductance at full air, its exponent, and perhaps an exponent for the water's flow."""
    wind = WIND[at] * (MEAN_AIR / (AIR[at] + ZERO) if volume else 1.0)
    fins = np.exp(p[0]) * (wind / FULL) ** p[1] * (KG_S[at] / 6.0) ** (p[2] if len(p) > 2 else 0.0)
    return cooler(AIR[at] + ZERO, WARM[at] + ZERO, KG_S[at], wind, fins, **how) - ZERO


def share_of_flows(p, at):
    return WARM[at] - (WARM[at] - AIR[at]) * (1 - np.exp(-np.exp(p[0]) * (FAN[at] / 50) ** p[1] * (FLOW[at] / 15) ** p[2]))


START = [4.1, 0.5]
LOGARITHM = ("law", "with_the_air", "20_a_pass", "air_by_volume", "third_number", "share_of_flows")  # the first number is one
FITTED = {
    "law": (law, START),
    "with_the_air": (lambda p, at: law(p, at, against=False), START),
    "20_a_pass": (lambda p, at: law(p, at, tubes=20), START),
    "air_by_volume": (lambda p, at: law(p, at, volume=True), START),
    "third_number": (law, [*START, 0.0]),
    "constant_approach": (lambda p, at: AIR[at] + p[0], [5.0]),
    "constant_share": (lambda p, at: WARM[at] - p[0] * (WARM[at] - AIR[at]), [0.5]),
    "share_of_flows": (share_of_flows, [0.0, 0.5, -0.5]),
    "straight_line": (lambda p, at: p[0] + p[1] * AIR[at] + p[2] * WARM[at] + p[3] * FAN[at] + p[4] * FLOW[at], [0.0, 0.5, 0.5, 0.0, 0.0]),
}


def rms(x):
    return float(np.sqrt(np.mean(np.square(x))))


def refused():
    def outside(values):
        return (values < values[CAL].min() * (1 - SHARE)) | (values > values[CAL].max() * (1 + SHARE))

    return outside(FAN) | outside(FLOW)


def handbook():
    """One coefficient on the bare tubes, and no film of water."""
    fins = np.full(len(RUNS), HANDBOOK * np.pi * OUTER)
    return cooler(AIR + ZERO, WARM + ZERO, KG_S, WIND, fins, inside=lambda t, _: np.full(t.shape, 1e9)) - ZERO


def check():
    again = {}
    for name, (rule, start) in FITTED.items():
        fit = least_squares(lambda p: rule(p, CAL) - COOLED[CAL], start, diff_step=1e-4)
        again[name] = rule(fit.x, EVERY)
        shown = [np.exp(fit.x[0]), *fit.x[1:]] if name in LOGARITHM else fit.x
        print(f"{name:18} misses DC-cal by {rms(fit.fun):.3f} K with", *(f"{v:.4f}" for v in shown))
    again["handbook"] = handbook()
    print(f"{'handbook':18} misses DC-cal by {rms((again['handbook'] - COOLED)[CAL]):.3f} K with nothing fitted")
    assert ["campaign", "source_row", "refused", *again] == list(POSTED[0])
    asked = [(r["campaign"], r["source_row"], "yes" if no else "no") for r, no in zip(RUNS, refused()) if r["campaign"] != "DC-cal"]
    assert asked == [(r["campaign"], r["source_row"], r["refused"]) for r in POSTED]
    wrong = 0
    for name, values in again.items():
        for row, value in zip(POSTED, values[~CAL], strict=True):
            if not abs(value - float(row[name])) <= 0.0015:
                wrong += 1
                print(f"{row['campaign']} {row['source_row']} {name}: posted {row[name]}, now {value}")
    print(f"{len(again) * len(POSTED)} numbers of the posted forecast calculated again, {wrong} differ")
    return wrong


def sets():
    kept, of = ~refused()[~CAL], CAMPAIGN[~CAL]
    judged = {name: kept & (of == name) for name in ("DC-val", "CC-val")}
    return judged | {f"{name} refused": ~kept & (of == name) for name in judged}


def miss(name):
    return np.array([float(r[name]) for r in POSTED]) - COOLED[~CAL]


def score():
    print("Miss of the water's outlet temperature, K, root mean square of", {name: int(k.sum()) for name, k in sets().items()}, "points")
    for name in list(POSTED[0])[3:]:
        print(f"{name:18}", *(f"{rms(miss(name)[k]):7.3f}" for k in sets().values()))
    for name, k in list(sets().items())[:2]:
        off, took = miss("law")[k], (WARM - COOLED)[~CAL][k]
        print(f"the law in {name}: mean {off.mean():+.2f} K, at most {np.abs(off).max():.2f} K, {100 * rms(off / took):.1f}% of the heat; the water cools by {took.min():.1f} to {took.max():.1f} K")


def after():
    draws = np.random.default_rng(37)
    for name, k in list(sets().items())[:2]:
        places = np.flatnonzero(k)
        picked = draws.choice(places, (20000, len(places)))
        lead = np.sqrt((miss("share_of_flows")[picked] ** 2).mean(1)) - np.sqrt((miss("law")[picked] ** 2).mean(1))
        print(f"{name}: when its points are drawn again, the law is nearer than the share that follows both flows in {100 * np.mean(lead > 0):.0f}% of the draws")


if __name__ == "__main__":
    asked = sys.argv[1:] or ["--check", "--score", "--after"]
    failed = check() if "--check" in asked else 0
    if "--score" in asked:
        score()
    if "--after" in asked:
        after()
    sys.exit(1 if failed else 0)
