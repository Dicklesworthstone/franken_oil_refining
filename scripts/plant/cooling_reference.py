#!/usr/bin/env python3
"""The fans of cooling towers, and the tower that cools FORL's refinery, calculated a second time without FORL (RC-33.78).

    python3 scripts/plant/cooling_reference.py --check [--table TABLE]   the powers that were foretold, as in tests/fixtures/plant/cooling_fans_foretold.tsv
    python3 scripts/plant/cooling_reference.py --day DAY                 the tower in every hour of a state file (.tsv or .tsv.gz)
    python3 scripts/plant/cooling_reference.py --day DAY --year YEAR     and which day of a year of weather the rule picks (NOAA's file of one station)

What differs from FORL's way:
- For a wanted cold water FORL tries one flow of air after another, and searches the evaporated water anew for each. Here Newton's method finds air and
  evaporated water together, for all hours at once. The foretold powers were first calculated by a search of one flow after another, and this way finds them again.
- The number of cells and the full power of the fans stand in FORL's example as numbers. Here they come from the hour for which RC-33.83 built the tower,
  with every fan at full speed. Since RC-33.89 the refinery leaves less heat, and the tower keeps its size. That it is enough in every hour is checked.
- The water that has to be pumped is the heat over the warming by an IAPWS-IF97 written anew (`pumps_reference.py`).
- Heats of the gases are NASA's nine-term records, and FORL has GRI-Mech's. Air comes out 4 in 10,000 apart by that, and the wet bulb 1.4 mK. With GRI's
  records and FORL's way below 300 K the same equations here gave FORL's air within 3 in a million (tried on 26 December 2026).
- The foretold powers are those of the stamped calculation of 26 December 2026, but every load and every temperature comes from the figures' table.

What is the same: Poppe's equations with the two fitted numbers of Almería's fill. What each unit gives to the water is checked by `check_state.py`.
Exits 1 if a number is too far away.
"""
import argparse
import csv
import functools
import math
import sys
from collections import defaultdict
from pathlib import Path

import numpy as np
from scipy.optimize import brentq

sys.path.insert(0, str(Path(__file__).resolve().parent))
import air_cooler_reference as dry  # noqa: E402
import cooling_tower_reference as wet  # noqa: E402
import pumps_reference as pumps  # noqa: E402
from pumps_reference import COLD, G, HOUR, WARM, ZERO, read, said  # noqa: E402

PATH = wet.PLANT / "cooling_fans_foretold.tsv"
CLOSE, CLOSE_K = 1e-3, 3e-3  # as the rule has it, of a number; and K, twice what the records of heat make at the wet bulb
BUILT_W, BUILT_HOUR = 385.53e6, 18  # the heat and the hour of the day that needed the most cells when the tower got its size (RC-33.83)
PRINTED, ROUND = 5e-5, 1e-8  # the foretold numbers have four decimals, and their search ended a little earlier
GALLON_A_MINUTE = 231 * 0.0254**3 / 60  # m³/s: a US gallon is 231 cubic inches
HORSEPOWER = 550 * 0.3048 * 0.45359237 * 9.80665  # W
NUMBER, EXPONENT = wet.CONSTANTS["tower"]
WATER, AIR = (2.16, 6.55), (0.94, 4.49)  # kg/s in a pilot tower, the range of the fit
SLOWER = 1.6905  # how the pilot fan's power follows its speed, fitted to the 23 states after the judgment
FULL_HERTZ = 50.0
CURVE = [wet.FIGURES["tower/almeria", name] for name in ("air_square", "air_linear", "air_constant")]
FULL_AIR = float(np.polyval(CURVE, FULL_HERTZ))
PLANTS = "b1a b1b b4a b4b b5a b5b b5b-q b11b.90 b11b.95 b12b.90 b12b.95 b31a b31b.90 b31b.95 b32a b32b.90 b32b.95 b11b.99 b12b.99 b31b.97 b32b.97".split()

one = lambda x: np.array([float(x)])
kelvin = lambda fahrenheit: (fahrenheit - 32) / 1.8 + ZERO
density = lambda k: float(wet.density(one(k))[0])
warmth = lambda warm_k, cold_k: float(wet.liquid(one(warm_k))[0] - wet.liquid(one(cold_k))[0])


# ---------------------------------------------------------------------------------------------------------------------------
# What was foretold
# ---------------------------------------------------------------------------------------------------------------------------
def moisture(air_k, relative, pressure):
    steam = relative * wet.saturated(np.asarray(air_k, dtype=float))[0]
    return wet.RATIO * steam / (pressure - steam)


def bulb_of(air_k, w):
    return float(wet.wet_bulb(one(air_k), one(w), wet.SEA_LEVEL)[0])


def half_full(bulb_k):
    """Air of this wet bulb that holds half of the water it can hold: its temperature and its water."""
    holds = lambda t: float(moisture(one(t), 0.5, wet.SEA_LEVEL)[0])
    air_k = brentq(lambda t: bulb_of(t, holds(t)) - bulb_k, bulb_k + 0.1, bulb_k + 30)
    return air_k, holds(air_k)


def settle(air_k, w_in, pressure, warm=WARM, cold=COLD, flow=None, air=None):
    """A pilot tower whose water comes `warm` and leaves `cold`: from its water the air, or from its air the water. Newton's method, with what evaporates."""
    hours = len(air_k)
    ask_air = air is None
    given = np.broadcast_to(np.asarray(flow if ask_air else air, dtype=float), hours)
    sought, evaporated = given / 0.6 if ask_air else 0.6 * given, 0.013 * (given if ask_air else 0.6 * given)
    three = lambda x: np.concatenate([x, x, x])
    enters, falls = float(wet.liquid(one(warm))[0]), three(np.full(hours, cold))
    outside = [three(x) for x in (air_k, w_in)]
    for _ in range(50):
        steps = 1e-6 * sought, 1e-6 * given
        moved = np.concatenate([sought, sought + steps[0], sought])
        lost = np.concatenate([evaporated, evaporated, evaporated + steps[1]])
        water, dry_air = (three(given), moved) if ask_air else (moved, three(given))
        transfer = NUMBER * water**-EXPONENT * dry_air**EXPONENT * water / dry_air
        w, h, top = wet.climb(falls, lost, water, *outside, dry_air, transfer, three(pressure), True, False, 16)
        heat = (top - enters).reshape(3, hours)
        wetter = (dry_air * (w - outside[1]) - lost).reshape(3, hours)
        if np.abs(heat[0]).max() < 1e-5 and np.abs(wetter[0] / given).max() < 1e-11:
            w, h = w[:hours], h[:hours]
            leaves = wet.warmth(h, w, pressure, air_k + 8.0)
            water, dry_air = (given, sought) if ask_air else (sought, given)
            return {"water": water, "air": dry_air, "evaporated": evaporated, "w": w, "leaves": leaves, "mist": np.maximum(w - wet.full(leaves, pressure), 0.0)}
        a, b = (heat[1] - heat[0]) / steps[0], (heat[2] - heat[0]) / steps[1]
        c, d = (wetter[1] - wetter[0]) / steps[0], (wetter[2] - wetter[0]) / steps[1]
        whole = a * d - b * c
        change = (heat[0] * d - b * wetter[0]) / whole
        cut = np.minimum(1.0, 0.3 * sought / np.maximum(np.abs(change), 1e-300))
        sought = sought - cut * change
        evaporated = evaporated - cut * (a * wetter[0] - c * heat[0]) / whole
    raise ValueError("no solution")


@functools.lru_cache(None)
def flow_ratio(warm_k, cold_k, air_k, w):
    """Water for each kilogram of dry air that lets the water leave this cold."""
    return float(settle(one(air_k), one(w), one(wet.SEA_LEVEL), warm_k, cold_k, air=1.0)["water"][0])


@functools.lru_cache(None)
def rated():
    """Both fans at the code's rating points: work of the tower's shaft for a kilogram of air, both shafts, W, and the heat for each watt of either shaft."""
    ends = lambda case, *names: [kelvin(said(case, name)) for name in names]
    warm, cold, bulb = ends("fans/code-tower", "hot_water", "cold_water", "wet_bulb")
    for_water = HORSEPOWER / (said("fans/code-tower", "flow_for_power") * GALLON_A_MINUTE * density(warm))
    for_air = for_water * flow_ratio(warm, cold, *half_full(bulb))
    hot, cooled, outside = ends("fans/code-cooler", "hot_water", "cold_water", "dry_bulb")
    leaves = lambda flow: float(dry.cooler(one(outside), one(hot), one(flow), one(dry.FULL), one(37.61))[0])
    flow = brentq(lambda m: leaves(m) - cooled, 1.5, 30.0, xtol=1e-10)
    for_hot = HORSEPOWER / (said("fans/code-cooler", "flow_for_power") * GALLON_A_MINUTE * density(hot))
    return for_air, for_air * FULL_AIR, for_hot * flow, warmth(warm, cold) / for_water, warmth(hot, cooled) / for_hot


def great(heat, warm_k, cold_k, air_k, w):
    """Fans of a great tower at full speed, and the rival's, W from the wires."""
    for_air, _, _, for_watt, _ = rated()
    fan, rough = for_air * heat / warmth(warm_k, cold_k) / flow_ratio(warm_k, cold_k, air_k, w), heat / for_watt
    return fan / pumps.motor(fan), rough / pumps.motor(rough)


def rows():
    """Every foretold number: case, quantity, FORL's and the rival's."""
    _, tower_w, cooler_w, *for_watt = rated()
    found = [("rating", "tower_shaft_w", tower_w, None), ("rating", "cooler_shaft_w", cooler_w, None)]
    wires = [watt / pumps.motor(watt) for watt in (tower_w, cooler_w)]
    heats_a_watt = [heat * watt / wire for heat, watt, wire in zip(for_watt, (tower_w, cooler_w), wires)]
    coolers = {r["source_row"]: r for r in dry.table("air_cooler_runs.tsv") if r["campaign"] == "CC-val"}
    for r in wet.table("cooling_tower_later.tsv"):
        if r["source_row"] == "15":  # the same as row 7
            continue
        c = coolers[r["source_row"]]
        fans = [wire * (float(speed) / 100) ** 3 / 1e3 for wire, speed in zip(wires, (r["wwct"], r["wdc"]))]
        thumb = 0.0
        for speed, flow, enters, out, heat in ((r["wwct"], r["qwct"], r["Twct_in"], r["Twct_out"], heats_a_watt[0]), (c["w_fan"], c["q"], c["Tin"], c["Tout"], heats_a_watt[1])):
            if float(speed) > 0:
                warm, cold = float(enters) + ZERO, float(out) + ZERO
                thumb += float(flow) / HOUR * density(warm) * warmth(warm, cold) / heat / 1e3
        case = f"almeria-{int(r['source_row']):02}"
        found += [(case, "Ce_cc", sum(fans), thumb), (case, "tower_fan", fans[0], None)]
    site = lambda name: kelvin(said("cooling-water/netl", name))
    cold, outer, bulb = site("cold_water"), site("dry_bulb"), site("wet_bulb")
    w = brentq(lambda x: bulb_of(outer, x) - bulb, 1e-4, 0.0106)
    for name in PLANTS:
        load = said(f"pumps/netl-{name}", "tower_load") * 1e9 / HOUR
        fan, rough = great(load, cold + said("cooling-water/netl", "range") / 1.8, cold, outer, w)
        found.append((f"netl-{name}", "tower_fans_kw", fan / 1e3, rough / 1e3))
    site = lambda name: said("cooling-water/taranto-new-unit", name)
    cold = site("cold_water") + ZERO
    fan, rough = great(site("load") * 1e9 * 4.1868 / HOUR, site("hot_water") + ZERO, cold, *half_full(site("wet_bulb") + ZERO))
    pump = pumps.lifted(site("pump_flow") / HOUR * density(cold), density(cold), 0.0, site("pump_head") * density(cold) * G)["power"]
    for name, running, fans in (("one_pump_kw", 1, 0), ("fan_kw", 0, 1), ("acqua_torre_kw", 2, 1), ("with_one_pump_kw", 1, 1)):
        found.append(("taranto", name, (running * pump + fans * fan) / 1e3, (running * pump + rough) / 1e3 if fans else None))
    return found


def check(path):
    with open(path, encoding="utf-8", newline="") as table:
        kept = {(r["case"], r["quantity"], name): float(r[name]) for r in csv.DictReader(table, delimiter="\t") for name in ("forl", "rival") if r[name]}
    now = {(case, quantity, name): value for case, quantity, *both in rows() for name, value in zip(("forl", "rival"), both) if value is not None}
    far = [name for name in now.keys() | kept.keys() if name not in now or name not in kept or not abs(now[name] - kept[name]) <= PRINTED + ROUND * abs(kept[name])]  # so that a NaN fails too
    print(f"{len(now)} numbers, {len(far)} are not as they were foretold")
    for name in sorted(far)[:10]:
        print(" ".join(name), now.get(name), kept.get(name))
    return int(bool(far) or not kept)


# ---------------------------------------------------------------------------------------------------------------------------
# The tower of FORL's refinery
# ---------------------------------------------------------------------------------------------------------------------------
class Weather:
    """Air at one place in several hours, from temperatures in °C and pressures in Pa."""

    def __init__(self, air_c, dew_c, pressure):
        self.air_k, self.dew_k, self.p = (np.asarray(x, dtype=float) for x in (np.add(air_c, ZERO), np.add(dew_c, ZERO), pressure))
        steam = wet.saturated(self.dew_k)[0]
        self.w = wet.RATIO * steam / (self.p - steam)
        self.bulb = wet.wet_bulb(self.air_k, self.w, self.p)


def speed(air):
    """The share of the full speed at which the pilot's fan moves this air."""
    square, line, constant = CURVE
    less = constant - air
    return 2 * less / (-line - np.sqrt(line * line - 4 * square * less)) / FULL_HERTZ


def whole_tower(heats, weather, built=None):
    """The rows of the state file in all hours, by name, and the hour that needs the most cells. `built`: the W and the air of the hour that gave the tower its
    size. Without them it is as large as these heats need it."""
    water = heats / (pumps.water_j_kg(WARM) - pumps.water_j_kg(COLD))
    outside = weather.air_k, weather.w, weather.p
    needs = water / settle(*outside, air=FULL_AIR)["water"]
    hardest = int(needs.argmax())
    full_w, cells = heats[hardest], math.ceil(needs[hardest])
    if built:
        full_w, air = built
        most = full_w / (pumps.water_j_kg(WARM) - pumps.water_j_kg(COLD))
        size = math.ceil(most / settle(air.air_k, air.w, air.p, air=FULL_AIR)["water"][0])
        assert cells <= size, f"the tower has {size} cells and needs {cells}"
        cells = size
    cell = settle(*outside, flow=water / cells)
    turns = speed(cell["air"])
    full = said("pumps/netl-b1a", "tower_fans") * 1e3 / (said("pumps/netl-b1a", "tower_load") * 1e9 / HOUR) * full_w
    site = lambda name: said("cooling-water/taranto-new-unit", name)
    evaporated = cells * cell["evaporated"]
    drift = water * site("drift") / 100
    blowdown = evaporated / (site("cycles") - 1) - drift
    liquid = lambda k: float(wet.liquid(one(k))[0])
    always = np.ones(len(heats))
    return {
        ("warm-water", "mass_flow"): water,
        ("warm-water", "temperature"): WARM * always,
        ("cold-water", "mass_flow"): water - evaporated - drift,
        ("cold-water", "temperature"): COLD * always,
        ("air", "mass_flow"): cells * cell["air"],
        ("air", "temperature"): weather.air_k,
        ("air", "dew_point"): weather.dew_k,
        ("air", "wet_bulb"): weather.bulb,
        ("air", "pressure"): weather.p,
        ("air", "water_share"): weather.w,
        ("moist-air", "temperature"): cell["leaves"],
        ("moist-air", "water_share"): cell["w"],
        ("moist-air", "mist_share"): cell["mist"],
        ("moist-air", "heat_taken"): water * liquid(WARM) - (water - evaporated) * liquid(COLD),
        ("evaporated", "mass_flow"): evaporated,
        ("drift", "mass_flow"): drift,
        ("blowdown", "mass_flow"): blowdown,
        ("make-up", "mass_flow"): evaporated + drift + blowdown,
        ("fans", "cells"): cells * always,
        ("fans", "speed_share"): turns,
        ("fans", "power"): full * turns**SLOWER,
    }, hardest, needs


def day_weather():
    rows = wet.table("refinery_weather.tsv")
    air, dew, pressure = (np.array([float(r[name]) / 10 for r in rows]) for name in ("air", "dew_point", "air_pressure"))
    return Weather(air, dew, 100 * pressure), [r["utc"] for r in rows]


def whole_day(path):
    """Compares every row of the tower. Gives the exit code and the heats, W."""
    _, _, hours = read(path)
    heats = np.array([day["COOLING", "cooled"] for day in hours])
    weather, _ = day_weather()
    some = Weather(weather.air_k[: len(hours)] - ZERO, weather.dew_k[: len(hours)] - ZERO, weather.p[: len(hours)])
    i = BUILT_HOUR
    found, hardest, needs = whole_tower(heats, some, (BUILT_W, Weather(weather.air_k[i : i + 1] - ZERO, weather.dew_k[i : i + 1] - ZERO, weather.p[i : i + 1])))
    count, bad = 0, 0
    worst = {"K": (-1.0, None), "share": (-1.0, None)}
    for i, day in enumerate(hours):
        mine = {(f"COOLING/{place}", quantity): float(values[i]) for (place, quantity), values in found.items()}
        mine["TURBINE", "power_after_fans"] = day["TURBINE", "power_after_pumps"] - mine["COOLING/fans", "power"]
        theirs = {name for name in day if name[0].startswith("COOLING/") and name[1] != "cooled"} | {name for name in day if name == ("TURBINE", "power_after_fans")}
        assert theirs == mine.keys(), sorted(theirs ^ mine.keys())[:5]
        for name, value in mine.items():
            kind = "K" if name[1] in ("temperature", "dew_point", "wet_bulb") else "share"
            # What is left of the turbine's power can be near nothing, and so can the mist.
            size = {"power_after_fans": day["TURBINE", "power"], "mist_share": day["COOLING/moist-air", "water_share"]}.get(name[1], day[name])
            gap = abs(value - day[name]) / (1.0 if kind == "K" else abs(size))
            count += 1
            worst[kind] = max(worst[kind], (math.inf if math.isnan(gap) else gap, (*name, i)), key=lambda one: one[0])
            if not gap <= (CLOSE_K if kind == "K" else CLOSE):  # so that no number at all fails too
                bad += 1
                if bad <= 12:
                    print(f"hour {i}: {' '.join(name)}: here {value:.9g}, FORL {day[name]:.9g}")
    for kind, unit in (("share", " of a number"), ("K", " K")):
        gap, (place, quantity, hour) = worst[kind]
        print(f"at most {gap:.1e}{unit} (allowed {CLOSE if kind == 'share' else CLOSE_K}), at {place} {quantity} in hour {hour}")
    print(f"hour {hardest} needs the most cells: {needs[hardest]:.2f} for {heats[hardest] / 1e6:.3f} MW. The most heat has hour {int(heats.argmax())}, {heats.max() / 1e6:.3f} MW")
    print(f"{len(hours)} hours, {count} numbers: second calculation {'holds' if not bad else f'fails in {bad} numbers'}")
    return int(bad > 0 or not hours), heats


def choose(path, heats):
    """The day whose mean wet bulb is the middle one of all days with a routine report in every hour, or the next colder one whose hours the tower can cool."""
    days = defaultdict(dict)
    with open(path, encoding="utf-8", newline="") as file:
        for row in csv.DictReader(file):
            if row["REPORT_TYPE"].strip() != "FM-15":
                continue
            air, dew, station = row["TMP"].split(","), row["DEW"].split(","), row["MA1"].split(",")
            if "9999" in air[0] or "9999" in dew[0] or len(station) < 4 or station[2] == "99999":
                continue
            date, clock = row["DATE"].split("T")
            days[date][int(clock[:2])] = float(air[0]) / 10, float(dew[0]) / 10, float(station[2]) * 10
    whole = {date: Weather(*np.array([hours[i] for i in range(24)]).T) for date, hours in days.items() if len(hours) == 24}
    order = sorted(whole, key=lambda date: whole[date].bulb.mean())
    middle = (len(order) - 1) // 2
    print(f"{len(days)} days, {len(order)} of them with a routine report in every hour, and {order[middle]} is the middle one")
    for date in reversed(order[: middle + 1]):
        found, hardest, needs = whole_tower(heats, whole[date])
        cells = found["fans", "cells"][0]
        water, air = (found[name, "mass_flow"] / cells for name in ("warm-water", "air"))
        fits = WATER[0] <= water.min() and water.max() <= WATER[1] and AIR[0] <= air.min()
        bulbs = whole[date].bulb - ZERO
        print(f"{date}: wet bulb {bulbs.mean():.2f} °C, {bulbs.min():.2f} to {bulbs.max():.2f}; {needs[hardest]:.2f} cells in hour {hardest}, each with {water.min():.3f} to {water.max():.3f} kg/s of water: {'taken' if fits else 'not in the range of the fill'}")
        if fits:
            break
    kept, stamps = day_weather()
    same = [np.array_equal(getattr(kept, name), getattr(whole[date], name)) for name in ("air_k", "dew_k", "p")]
    good = all(same) and {stamp[:10] for stamp in stamps} == {date}
    print(f"refinery_weather.tsv {'has' if good else 'does not have'} this day")
    return int(not good)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="the default")
    parser.add_argument("--table", type=Path, default=PATH, help="another table to check")
    parser.add_argument("--day", type=Path)
    parser.add_argument("--year", type=Path)
    asked = parser.parse_args()
    if not asked.day:
        return check(asked.table)
    code, heats = whole_day(asked.day)
    return code or (choose(asked.year, heats) if asked.year else 0)


if __name__ == "__main__":
    sys.exit(main())
