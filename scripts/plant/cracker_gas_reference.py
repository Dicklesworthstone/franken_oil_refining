#!/usr/bin/env python3
"""Judge the cracker's riser with a factor on its gas at three plants (RC-33.18), and write tests/fixtures/plant/cracker_gas_reference.tsv.

    python3 scripts/plant/cracker_gas_reference.py [--check | --score]

Along a riser the yields and the temperature depend on the conversion reached and not on the activity. So each case is one integration over
conversion with SciPy, without FORL. Plants: A, Ali and Rohani's unit; B, the unit in the Asia-Pacific region; C, Khartoum; D, the design of
Port Harcourt, which is shown and does not count. Three factors belong to a unit: activity on every rate, `gas` on gas oil to gas, and `coke`
on gas oil to coke. The table is long: case, quantity, value. `--check` compares with the file. `--score` prints the five parts of the bead's
rule beside the rival of each. Neither C nor D prints the temperature of the riser's steam. It is taken as 473.15 K, as at B.
"""
import functools
import math
import sys
from dataclasses import dataclass

import numpy as np
from scipy.integrate import solve_ivp
from scipy.optimize import brentq, fsolve

import cracker_second_reference as second
from cracker_second_reference import CATALYST, E, FIGURES, FIRST, GAS_CONSTANT, HEAT, OIL_LIQUID, OIL_VAPOR, PLANT, REACTIONS, STEAM
from gaps import greatest

PRINTED = np.array([FIGURES["cracker/han-chung", f"{r}_frequency"] for r in REACTIONS])
BOIL = FIRST("vaporization_temperature")


@dataclass(frozen=True)
class Riser:
    ratio: float  # catalyst to oil
    catalyst_k: float
    oil_k: float
    steam: float  # kg for each kg of oil
    steam_k: float
    pipe: tuple = None  # oil in kg/s and inlet pressure in Pa, for the time spent in plant A's riser


def run(riser, gas, coke, reach):
    """State over conversion up to `reach`: gasoline, gas, coke, kelvin, and activity times metres of A's pipe (or times seconds)."""
    frequency = PRINTED * [1, gas, coke, 1, 1]
    capacity = riser.ratio * CATALYST + riser.steam * STEAM + OIL_VAPOR
    to_vapor = OIL_LIQUID * (BOIL - riser.oil_k) + FIRST("vaporization_heat")
    foot = (riser.ratio * CATALYST * riser.catalyst_k + riser.steam * STEAM * riser.steam_k + OIL_VAPOR * BOIL - to_vapor) / capacity

    def slope(x, y):
        k = frequency * np.exp(-E / (GAS_CONSTANT * y[3]))
        left = (1 - x) ** 2
        rate = k * [left, left, left, y[0], y[0]]
        held = riser.ratio if riser.pipe is None else holdup(riser, 1 - x, y)
        made = [rate[0] - rate[3] - rate[4], rate[1] + rate[3], rate[2] + rate[4], -(rate @ HEAT) / capacity, 1 / held]
        return np.array(made) / rate[:3].sum()

    out = solve_ivp(slope, (0, reach), [0, 0, 0, foot, 0], method="DOP853", rtol=1e-10, atol=1e-12, dense_output=True)
    if not out.success:
        sys.exit(out.message)
    return out.sol


def holdup(riser, oil, y):
    """kg of catalyst on a metre of A's riser for each kg/s of oil: the gas law and the slip factor, as in riser_reference.py."""
    flow, pressure = riser.pipe
    unit, slip = FIRST, lambda q: FIGURES["cracker/slip", q]
    kmol = flow * (oil / unit("gas_oil_molar_mass") + y[0] / unit("gasoline_molar_mass") + y[1] / unit("gas_molar_mass") + riser.steam / unit("steam_molar_mass"))
    root = math.sqrt(9.80665 * unit("riser_diameter"))
    speed = 1000 * kmol * GAS_CONSTANT * y[3] / pressure / (math.pi * unit("riser_diameter") ** 2 / 4)
    settling = 9.80665 * FIGURES["cracker/han-chung", "particle_diameter"] ** 2 * FIGURES["cracker/han-chung", "particle_density"] / (18 * unit("gas_viscosity") * 1e-5)
    lag = 1 + slip("inverse_froude") * root / speed + slip("settling_factor") * (settling / root) ** slip("settling_exponent")
    return riser.ratio * lag / speed


# ---- the plants. Products are scaled up to the conversion: at B 3.6 of 73.7 wt% are missing, at C 0.4 of 76.6.
def scaled(made, conversion):
    return np.array(made) * conversion / sum(made)


def first(p, quantity):
    return FIGURES[f"cracker/ali-rohani-{p}", quantity]


def day(d, flue=0.0):
    """Conversion and scaled products of one of B's six other days, less some flue gas in its dry gas."""
    v = DAYS[d]
    conversion = 1 - v["diesel"] - v["slurry"]
    return conversion, scaled([v["gasoline"], v["lpg"] + v["dry_gas"] - flue, v["coke"]], conversion)


POINTS = (1, 2, 3, 4)
DAYS = {d: {q: FIGURES[f"cracker/pashikanti-day-{d}", q] / 100 for q in ("gasoline", "diesel", "lpg", "dry_gas", "slurry", "coke")} for d in range(1, 7)}
B, C, D = second.AT, (lambda q: FIGURES["cracker/khartoum", q]), (lambda q: FIGURES["cracker/port-harcourt", q])
FLUE = sum(second.CARRIED[g] * second.MOLAR[g] for g in second.CARRIED) / second.FEED
RAW = {
    "B": [B("naphtha_flow") / second.FEED, (B("dry_gas_flow") + B("sour_gas_flow") + B("lpg_flow")) / second.FEED - FLUE, sum(v["coke"] for v in DAYS.values()) / 6],
    "C": [C("gasoline"), C("lpg") + C("dry_gas"), C("coke")],
    "D": [D("gasoline_flow") / D("feed_flow"), (D("fuel_gas_flow") + D("c3_flow") + D("c4_flow")) / D("feed_flow"), D("coke_flow") / D("feed_flow")],
}
CONVERSION = {"B": second.CONVERSION, "C": 1 - C("gas_oil") - C("diesel"), "D": 1 - (D("light_cycle_oil_flow") + D("bottoms_flow")) / D("feed_flow")}
TRUTH = {p: scaled(RAW[p], CONVERSION[p]) for p in RAW}
WAYS = (("B", "C"), ("C", "B"), ("B", "D"), ("D", "B"), ("C", "D"), ("D", "C"))
SETTINGS = {"C-905-dry": (905.0, 0.0), "C-905-steam": (905.0, 0.05), "C-933-dry": (933.0, 0.0), "C-933-steam": (933.0, 0.05)}
CARRIED = second.CARRIED["CO"] / second.CARRIED["CO2"]
BURNS = {"bed-full": (second.FULL_BURN, B("flue_gas_o2") / 100), "bed-carried": (CARRIED, B("flue_gas_o2") / 100), "bed-carried-no-oxygen": (CARRIED, 0.0)}


def khartoum(catalyst_k, steam):
    return Riser(C("catalyst_flow") / C("feed_flow"), catalyst_k, C("feed_temperature"), steam, 473.15)


def asia(bed, gas, coke, conversion):
    """B's riser with the catalyst that brings its outlet to the plant's, for the bed's temperature."""
    make = lambda ratio: Riser(ratio, bed, B("feed_temperature") + 273.15, B("riser_steam") / second.FEED, B("steam_temperature") + 273.15)
    least = 700 / (CATALYST * (bed - second.OUTLET))
    ratio = brentq(lambda c: made(make(c), gas, coke, conversion)[3] - second.OUTLET, least, 6 * least, xtol=1e-11, rtol=1e-13)
    return make(ratio)


def riser_at(plant, gas, coke, conversion):
    """The riser of B, C or D. B's catalyst flow is not printed, so there it depends on the factors."""
    if plant == "B":
        return asia(second.BED, gas, coke, conversion)
    if plant == "C":
        return khartoum(C("catalyst_temperature"), 0.0)
    return Riser(D("catalyst_flow") / D("feed_flow"), D("bed_temperature"), D("feed_temperature"), D("riser_steam") / D("feed_flow"), 473.15)


def made(riser, gas, coke, conversion):
    return run(riser, gas, coke, conversion)(conversion)


def factors(yields, conversion, riser_for):
    """gas and coke that give these yields. `riser_for(gas, coke)` is the riser they work in."""
    miss = lambda v: made(riser_for(*np.exp(v)), *np.exp(v), conversion)[1:3] / yields[1:3] - 1
    found, _, ok, why = fsolve(miss, [0.5, 0.5], full_output=True, xtol=1e-12)
    if ok != 1:
        sys.exit(why)
    return np.exp(found)


# ---- part 4: the first plant, whose riser's size is printed and whose conversion is not.
@functools.lru_cache(maxsize=None)
def along_first(p, gas, coke):
    at = functools.partial(first, p)
    pipe = (at("feed_flow"), at("inlet_pressure") * 1000)
    return run(Riser(at("catalyst_to_oil"), at("catalyst_temperature"), at("feed_temperature"), at("steam") / 100, at("steam_temperature"), pipe), gas, coke, 0.97)


def judge_first(p, activity, gas, coke):
    """Model minus plant at one of A's points: gasoline and coke in wt%, outlet in K."""
    sol = along_first(p, gas, coke)
    y = sol(brentq(lambda x: sol(x)[4] / FIRST("riser_height") - activity, 1e-6, 0.97, xtol=1e-12))
    return np.array([100 * y[0] - first(p, "gasoline"), 100 * y[2] - first(p, "coke"), y[3] - first(p, "outlet_temperature")])


def fit_first(p, gas):
    """Activity and coke with the least squared relative error in gasoline and coke at one of A's points, by the search of plant_cracker.rs."""
    seen = {}

    def cost(activity, coke):
        key = round(math.log(activity), 9), round(math.log(coke), 9)
        if key not in seen:
            miss = judge_first(p, activity, gas, coke)
            seen[key] = (miss[0] / first(p, "gasoline")) ** 2 + (miss[1] / first(p, "coke")) ** 2
        return seen[key]

    best = min((cost(a, c), a, c) for a in (0.05, 0.1, 0.2) for c in (1.0, 2.0, 3.0))
    step = 1.25
    while step > 1.0005:
        nearby = min((cost(best[1] * a, best[2] * c), best[1] * a, best[2] * c) for a in (1 / step, 1.0, step) for c in (1 / step, 1.0, step))
        if nearby[0] < best[0]:
            best = nearby
        else:
            step = math.sqrt(step)
    return best[1:]


def table():
    """Every case with its numbers. All risers but A's are solved for a conversion, so the activity comes out, as activity times seconds."""
    found = {}

    def add(case, riser, gas, coke, conversion):
        y = made(riser, gas, coke, conversion)
        names = ("catalyst_to_oil", "catalyst_k", "steam", "gas_factor", "coke_factor", "conversion", "gasoline", "gas", "coke", "outlet_k", "activity_seconds")
        found[case] = dict(zip(names, (riser.ratio, riser.catalyst_k, riser.steam, gas, coke, conversion, *y)))

    def at_plant(case, plant, two, conversion):
        add(case, riser_at(plant, *two, conversion), *two, conversion)

    own = {p: factors(TRUTH[p], CONVERSION[p], lambda g, c, p=p: riser_at(p, g, c, CONVERSION[p])) for p in RAW}
    for p in RAW:
        at_plant(f"own-{p}", p, own[p], CONVERSION[p])
    for source, target in WAYS:
        at_plant(f"{source}-to-{target}", target, own[source], CONVERSION[target])
    for d in DAYS:
        at_plant(f"day-{d}", "B", own["B"], day(d)[0])
    for case, setting in SETTINGS.items():
        riser = khartoum(*setting)
        add(case, riser, *factors(TRUTH["C"], CONVERSION["C"], lambda g, c, riser=riser: riser), CONVERSION["C"])
    for case, (co, oxygen) in BURNS.items():

        def too_much(bed):
            riser = asia(bed, *own["B"], CONVERSION["B"])
            taken, left = second.regenerator(bed, riser.ratio, co, oxygen)
            return made(riser, *own["B"], CONVERSION["B"])[2] - taken / left

        bed = brentq(too_much, second.OUTLET + 60, 1700, xtol=1e-9)
        add(case, asia(bed, *own["B"], CONVERSION["B"]), *own["B"], CONVERSION["B"])
    for name, gas in (("printed", 1.0), ("B", own["B"][0])):
        for p in POINTS:
            activity, coke = fit_first(p, gas)
            misses = np.abs([judge_first(q, activity, gas, coke) for q in POINTS if q != p]).mean(0)
            found[f"first-{name}-{p}"] = {"activity": activity, "coke_factor": coke, "gasoline_miss": misses[0], "coke_miss": misses[1], "outlet_miss": misses[2]}
    return found


def score(found):
    three = lambda case: np.array([found[case][q] for q in ("gasoline", "gas", "coke")])
    show = lambda v: " ".join(f"{100 * a:+.2f}" for a in v)
    size = lambda v: 100 * np.abs(v).sum()
    for p in RAW:
        f = found[f"own-{p}"]
        print(f"{p}: {100 * CONVERSION[p]:.2f} wt% converted, products weigh {100 * sum(RAW[p]):.2f}; gasoline, gas, coke scaled {show(TRUTH[p])}; gas x {f['gas_factor']:.3f}, coke x {f['coke_factor']:.3f}")
    print("1. yields from another plant: gasoline, gas and coke, wt%, model minus plant; sum of the sizes (against the unscaled products)")
    for source, target in WAYS:
        rival = TRUTH[source] * CONVERSION[target] / CONVERSION[source]
        for name, value in (("model", three(f"{source}-to-{target}")), ("rival", rival)):
            print(f"   {source} to {target} {name}: {show(value - TRUTH[target])}; {size(value - TRUTH[target]):.2f} ({size(value - RAW[target]):.2f})")
    print("2. six other days of B: mean sizes of the misses in gasoline, gas and coke, wt%")
    for name, flue in (("as printed", 0.0), ("seen afterwards, with B's flue gas taken out of each day's dry gas", FLUE)):
        truth = {d: day(d, flue)[1] for d in DAYS}
        ours = [three(f"day-{d}") - truth[d] for d in DAYS]
        rival = [TRUTH["B"] * day(d)[0] / CONVERSION["B"] - truth[d] for d in DAYS]
        print(f"   {name}: model {show(np.abs(ours).mean(0))}; rival {show(np.abs(rival).mean(0))}")
    fall = sum(first(p, "catalyst_temperature") - first(p, "outlet_temperature") for p in POINTS) / 4
    print(f"3. the riser's outlet against C's; the rival takes A's mean fall of {fall:.2f} K")
    for case, plant, printed in [(c, t, C("outlet_temperature")) for c, (t, _) in SETTINGS.items()] + [("own-D", D("bed_temperature"), D("outlet_temperature"))]:
        print(f"   {case}: {found[case]['outlet_k'] - printed:+.2f} K, rival {plant - fall - printed:+.2f} K")
    print("4. the first plant, fitted on one point and judged on the other three: mean misses in gasoline and coke, wt%, and at the outlet, K")
    for name, gas in (("printed", 1.0), ("B", found["own-B"]["gas_factor"])):
        rows = [[found[f"first-{name}-{p}"][q] for q in ("gasoline_miss", "coke_miss", "outlet_miss")] for p in POINTS]
        print(f"   gas x {gas:.2f}: " + "; ".join(" ".join(f"{v:.2f}" for v in r) for r in rows) + "; mean " + " ".join(f"{v:.2f}" for v in np.mean(rows, 0)))
    print("5. the regenerator's bed at B with B's own factors, model minus plant")
    for case in BURNS:
        print(f"   {case}: {found[case]['catalyst_k'] - second.BED:+.1f} K")


if __name__ == "__main__":
    found = table()
    path = PLANT / "cracker_gas_reference.tsv"
    rows = [(case, quantity, value) for case, numbers in found.items() for quantity, value in numbers.items()]
    if "--score" in sys.argv[1:]:
        score(found)
    elif "--check" in sys.argv[1:]:
        kept = [line.split("\t") for line in path.read_text().splitlines()[1:]]
        assert [k[:2] for k in kept] == [list(r[:2]) for r in rows]
        worst = greatest(abs(new[2] - float(old[2])) for new, old in zip(rows, kept))
        print(f"{len(rows)} numbers, largest difference {worst:.1e}")
        sys.exit(1 if worst > 1e-6 else 0)
    else:
        path.write_text("case\tquantity\tvalue\n" + "".join(f"{c}\t{q}\t{v:.9f}\n" for c, q, v in rows))
        print(f"wrote {len(rows)} numbers")
