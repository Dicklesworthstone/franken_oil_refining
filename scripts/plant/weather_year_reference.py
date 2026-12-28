#!/usr/bin/env python3
"""A year of weather behind the refinery's own condenser, judged, and some of its hours calculated a second time without FORL (RC-33.82).

    python3 scripts/plant/weather_year_reference.py --year YEAR.tsv[.gz]   every hour counted, the books and the order of the hours; then the hours below
    python3 scripts/plant/weather_year_reference.py --year YEAR.tsv[.gz] --cells N   told: what N cells would lose, also outside the fill's law
    python3 scripts/plant/weather_year_reference.py --write YEAR.tsv[.gz]  write weather_year_reference.tsv: every 73rd hour of the year and the warmest water
    python3 scripts/plant/weather_year_reference.py [--check]              the second calculation for the hours of that table

`YEAR` is what `crates/forl-flowsheet/examples/weather_year.rs` prints. Its first lines name what the usual hour brings: the steam that the boilers make, what
the refinery takes of it and gives back, the heat of everybody else, and what the rest of the refinery leaves of the turbine's work. Those come out of the
network and are checked by the scripts for its days. How much steam is left for the turbine's last part hangs on the deaerator, and that on the condenser's own
water (RC-33.89).

What differs from FORL's way:
- FORL works out a circuit: it looks for the cold water at which the fill's transfer number is right, and searches the evaporated water anew for each. Here
  Newton's rule says how much water a pilot tower cools to a wanted temperature, for all hours side by side, and a line through the last two temperatures leads
  to the one at which that is the water that has to be cooled.
- The heat of the condenser comes from a curve through sixteen temperatures of the water. Each pressure and power is worked out at the end for its own hour.
- Tower, tubes, turbine and pumps are those of `cooling_reference.py`, `condensing_reference.py` and `pumps_reference.py`, with their own tables of water, steam and
  gases. The loop of propane is that of `cold_reference.py` (RC-33.83).
- Whether an hour is complete, incomplete or without a report is read from the table of the weather again.

What is the same: the published laws, the figures they are fed with, and the rule for frost.

**By the rule's own limits the second calculation fails in the fans' power.** It allows 1 in 1,000, and in 8 of the 71 hours the two lie up to 1.4 in 1,000 apart.
The gases' heats make that: FORL has GRI-Mech's records and the script NASA's. With GRI-Mech's, read below 300 K as FORL reads them, the same equations here came
within 6 in a million of the fans' power and 0.00002 K of the water (tried on 26 December 2026). The verdict stays a failure. The rule of RC-33.83, written with
that in mind, allows 3 in 1,000 for the fans, 2 in 1,000 for all else and 0.05 K. Its verdict stands beside the other.

Exits 1 if judgment 4, 5 or 6 fails, or if a number lies further away than it did when it was judged.
"""

import argparse
import csv
import gzip
import math
import sys
from collections import Counter
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cold_reference as propane  # noqa: E402
import condensing_reference as condensing  # noqa: E402
import cooling_reference as cooling  # noqa: E402
import cooling_tower_reference as wet  # noqa: E402
import own_gas_reference as steam  # noqa: E402
import pumps_reference as pumps  # noqa: E402
import steam_turbine_reference as turbine  # noqa: E402
from cooling_reference import COLD, FULL_AIR, WARM, ZERO, said  # noqa: E402
from gaps import greatest, sized  # noqa: E402

PATH = wet.PLANT / "weather_year_reference.tsv"
STEP, FROST = 73, 273.16  # 73 and 24 share no factor, so all hours of the day are met
ANSWERED, UNSAID, INCOMPLETE, NONE = "answered", "fans unsaid", "incomplete report", "no report"
# As the rule has it: of a pressure, of a power, which counts for heats and flows too, and K. What is left is measured against the last part's power.
KELVINS = ("cold_water", "steam_temperature", "wet_bulb", "cold_water_at_full_speed", "propane_condenses")
PRESSURE, POWER, KELVIN = 2e-3, 1e-3, 0.01
RECORDS = {"fans": 2e-3}  # what two published sets of records make of the fans' power, beyond the rule
# The rule of RC-33.83, for the same numbers: of every flow, power, heat and pressure, of the fans' power, and K.
LATER, LATER_FANS, LATER_KELVIN = 2e-3, 3e-3, 0.05
MAIN_PA, FED_K = said("cracker/trecate", "steam_pressure") * 1e5 + steam.ATMOSPHERE, said("cogeneration/trecate-frost", "feed_water_temperature") + ZERO
CONDENSER = "TURBINE/condenser"
MONTHS = "January February March April May June July August September October November December".split()


def read(path):
    """The usual hour's numbers, and the rows with None in empty cells. A number that is not finite is refused."""
    opener = gzip.open if str(path).endswith(".gz") else open
    with opener(path, "rt", encoding="utf-8", newline="") as file:
        lines = file.read().splitlines()
    usual = {name: float(value) for name, value in (line[2:].split("\t") for line in lines if line.startswith("# "))}
    rows = list(csv.DictReader([line for line in lines if not line.startswith("# ")], delimiter="\t"))
    for row in rows:
        for name in row.keys() - {"hour", "kind"}:
            row[name] = float(row[name]) if row[name] else None
    numbers = [*usual.values(), *(value for row in rows for value in row.values() if isinstance(value, float))]
    if not all(math.isfinite(value) for value in numbers):
        raise SystemExit(f"{path}: a number is not finite")
    return usual, rows


def weather():
    """The air of each hour of the table that has all three values, and the kind of the others."""
    found = {}
    for row in wet.table("refinery_year_weather.tsv"):
        texts = [row[name] for name in ("air", "dew_point", "air_pressure")]
        if not row["minute"]:
            found[row["hour"]] = NONE
        elif any(text in ("", "9999", "99999") for text in texts):
            found[row["hour"]] = INCOMPLETE
        else:
            air, dew, pressure = (float(text) / 10 for text in texts)
            found[row["hour"]] = air + ZERO, dew + ZERO, 100 * pressure
    return found


class Usual:
    """What the usual hour brings, and the condenser's heat for any cold water."""

    def __init__(self, usual):
        self.before = turbine.found(usual["steam_pressure"], heat=usual["steam_enthalpy"])
        self.others, self.power, self.cells = (usual[name] for name in ("other_heats", "other_power", "cells"))
        made, used, let_out, back, self.back_w = (usual[f"{name}"] for name in ("steam_made", "steam_used", "water_let_out", "reboilers_condensate", "reboilers_condensate_heat"))
        self.feed, self.make_up, self.left = made + let_out, used + let_out, made - used - back
        self.tank_k = steam.tank_k(self.feed, MAIN_PA, FED_K)
        share = said("pumps/netl-b1a", "tower_fans") * 1e3 / (said("pumps/netl-b1a", "tower_load") * 1e9 / cooling.HOUR)
        self.fans = share * usual["hardest_heat"]
        self.joules = pumps.water_j_kg(WARM) - pumps.water_j_kg(COLD)
        ends = np.linspace(COLD - 16, COLD + 16, 16)
        heats = [one[CONDENSER, "heat_into_water"] for one in self.condenser(ends)]
        self.curve = np.polynomial.Polynomial.fit(ends, heats, 6)
        # What the loop of propane and the head of the stabilizer give to the water. Below 16 °C they give what they give there.
        moles = {name.removeprefix("head "): value for name, value in usual.items() if name.startswith("head ")}
        self.place, self.known = propane.head_of(usual, moles), {}
        warmer = np.linspace(0, 16, 9)
        self.chilled = np.polynomial.Polynomial.fit(warmer, [self.into_water(self.loop(COLD + x)) for x in warmer], 5)

    def loop(self, cold):
        warmer = max(float(cold) - COLD, 0.0)
        if warmer not in self.known:
            self.known[warmer] = propane.loop(*self.place, warmer=warmer)
        return self.known[warmer]

    @staticmethod
    def into_water(rows):
        return rows["COOLING/STABILIZER", "cooled"] + rows["COOLING/COLD", "cooled"]

    def condenser(self, colds):
        """Deaerator and condenser for each cold water: steam that the one takes does not come to the other, and the other's water cools the one."""
        flows = np.full(len(colds), 0.8 * self.left)
        for _ in range(20):
            states = condensing.settle([(self.before, float(flow), float(cold)) for flow, cold in zip(flows, colds)])
            shells = [state[CONDENSER, "pressure"] for state in states]
            new = np.array([self.left - steam.draws(self.feed, self.tank_k, self.left, self.make_up, self.back_w, self.before.heat, shell) for shell in shells])
            if np.all(np.abs(new / flows - 1) < 1e-10):
                return states
            flows = new
        raise ValueError("a deaerator that does not settle")

    def lifts(self, others, cold):
        """The pump for the cooling water, which also takes the pump's own work, and all heat that comes to the tower then, W."""
        dense, own = pumps.water_kg_m3(cold), 0.0
        head = said("pumps/netl-b1a", "circulating_head") * dense * pumps.G
        for _ in range(40):
            driven = pumps.lifted((others + own) / self.joules, dense, pumps.AIR, pumps.AIR + head)
            if abs(driven["shaft_power"] - own) <= 1e-12 * others:
                return driven, others + own
            own = driven["shaft_power"]
        raise ValueError("a pump that does not settle")

    def water(self, cold):
        """In each cell, kg/s."""
        others = self.others + self.curve(cold) + self.chilled(np.maximum(cold - COLD, 0.0))
        each = [self.lifts(float(watt), float(kelvin))[1] for watt, kelvin in zip(np.atleast_1d(others), np.atleast_1d(cold))]
        return (np.array(each) if np.ndim(cold) else each[0]) / self.joules / self.cells

    def pumps(self, one, cold):
        """The pump for the condensate and that for the cooling water, W."""
        pascal = one[CONDENSER, "pressure"]
        condensate = pumps.lifted(one[CONDENSER, "condensate"], pumps.water_kg_m3(pumps.boils(pascal)), pascal, pumps.pressure(self.tank_k))
        return condensate["power"] + self.lifts(self.others + one[CONDENSER, "heat_into_water"] + self.into_water(self.loop(cold)), float(cold))[0]["power"]


def swallows(cold, sky, start=None):
    """The water that a pilot tower at full speed cools to `cold` if each kilogram brings what it brings between 16 and 27 °C, and what evaporates.
    Newton's rule for both, from `start` on if something near is known."""
    enter = float(wet.liquid(np.array([WARM]))[0]) - float(wet.liquid(np.array([COLD]))[0])
    hours = len(cold)
    air = np.full(hours, FULL_AIR)
    sought, evaporated = start or (0.6 * air, 0.013 * 0.6 * air)
    three = lambda x: np.concatenate([x, x, x])
    enters, falls = three(wet.liquid(cold) + enter), three(cold)
    outside, pressure, dry_air = [three(x) for x in (sky.air_k, sky.w)], three(sky.p), three(air)
    for _ in range(80):
        steps = 1e-6 * sought, 1e-6 * air
        moved = np.concatenate([sought, sought + steps[0], sought])
        lost = np.concatenate([evaporated, evaporated, evaporated + steps[1]])
        transfer = cooling.NUMBER * moved**-cooling.EXPONENT * dry_air**cooling.EXPONENT * moved / dry_air
        w, _, top = wet.climb(falls, lost, moved, *outside, dry_air, transfer, pressure, True, False, 16)
        miss, wetter = (top - enters).reshape(3, hours), (dry_air * (w - outside[1]) - lost).reshape(3, hours)
        done = (np.abs(miss[0]) < 1e-3) & (np.abs(wetter[0]) < 1e-9)
        if done.all():
            return sought, evaporated
        a, b = (miss[1] - miss[0]) / steps[0], (miss[2] - miss[0]) / steps[1]
        c, d = (wetter[1] - wetter[0]) / steps[0], (wetter[2] - wetter[0]) / steps[1]
        whole = a * d - b * c
        change = (miss[0] * d - b * wetter[0]) / whole
        cut = np.minimum(1.0, 0.3 * sought / np.maximum(np.abs(change), 1e-300))
        sought = np.where(done, sought, sought - cut * change)
        evaporated = np.where(done, evaporated, evaporated - cut * (a * wetter[0] - c * miss[0]) / whole)
    raise ValueError(f"{int((~done).sum())} of {hours} hours do not settle")


def circuit(usual, sky):
    """The cold water of the whole tower at full speed, K."""
    low, high = sky.bulb + 0.3, sky.bulb + 32.0
    before, here, found = sky.bulb + 6.0, sky.bulb + 8.0, None

    def miss(cold):
        nonlocal found
        found = swallows(cold, sky, found)
        return np.log(found[0] / usual.water(cold))

    was = miss(before)
    for _ in range(40):
        now = miss(here)
        low, high = np.where(now < 0, here, low), np.where(now < 0, high, here)
        slope = (now - was) / np.where(here == before, 1.0, here - before)
        there = here - now / np.where(slope > 0, slope, 0.1)
        # Outside the interval in which the answer lies, its middle is the better guess.
        there = np.where((there >= low) & (there <= high), there, (low + high) / 2)
        before, was, here = here, now, there
        if np.abs(here - before).max() < 1e-6:
            return here
    raise ValueError("a circuit that does not settle")


class Some:
    """Some hours of a `cooling_reference.Weather`."""

    def __init__(self, sky, which):
        for name in ("air_k", "dew_k", "p", "w", "bulb"):
            setattr(self, name, getattr(sky, name)[which])


def work_out(usual, rows, sky_of):
    """The same columns as FORL's for these hours. All have an answer there."""
    real = np.array([sky_of[row["hour"]] for row in rows])
    frost = (real[:, :2] < FROST).any(axis=1)
    sky = cooling.Weather(np.maximum(real[:, 0], FROST) - ZERO, np.maximum(real[:, 1], FROST) - ZERO, real[:, 2])
    # In frost it is enough that the tower holds 16 °C in the lifted air. Its fans' speed and what they would do at full speed stay unsaid.
    fast = circuit(usual, sky)
    warm = fast > COLD
    assert not (warm & frost).any(), "an hour of frost that does not hold 16 °C"
    cold = np.where(warm, fast, COLD)
    slow = np.flatnonzero(~warm & ~frost)
    air = np.full(len(rows), FULL_AIR)
    some = Some(sky, slow)
    air[slow] = cooling.settle(some.air_k, some.w, some.p, flow=float(usual.water(COLD)))["air"]
    fans = usual.fans * np.where(warm, 1.0, cooling.speed(air)) ** cooling.SLOWER
    said_too = ~frost & (air >= cooling.AIR[0])
    states = usual.condenser(cold), usual.condenser(np.maximum(sky.bulb, COLD)), usual.condenser(np.where(frost, COLD, fast))
    out = []
    for i in range(len(rows)):
        here, allowed, quick = (state[i] for state in states)
        heat, power = here["TURBINE/condenser", "heat_into_water"], here["TURBINE/part.3", "power"]
        two = usual.pumps(here, cold[i])
        cooled = usual.loop(cold[i])
        machine = cooled["COLD/machine", "power"]
        full = None
        if not frost[i]:
            full = usual.power + quick["TURBINE/part.3", "power"] - usual.pumps(quick, fast[i]) - usual.fans - usual.loop(fast[i])["COLD/machine", "power"]
        out.append({
            "kind": ANSWERED if said_too[i] else UNSAID,
            "cold_water": cold[i],
            "steam_temperature": condensing.service_boils(here["TURBINE/condenser", "pressure"]),
            "steam_pressure": here["TURBINE/condenser", "pressure"],
            "last_part": power,
            "into_water": heat,
            "last_part_steam": here["TURBINE/condenser", "condensate"],
            "cooling_water": usual.lifts(usual.others + heat + usual.into_water(cooled), float(cold[i]))[1] / usual.joules,
            "two_pumps": two,
            "fans": fans[i] if said_too[i] else None,
            "left": usual.power + power - two - fans[i] - machine if said_too[i] else None,
            "wet_bulb": sky.bulb[i],
            "last_part_at_wet_bulb": allowed["TURBINE/part.3", "power"],
            "cold_water_at_full_speed": None if frost[i] else fast[i],
            "left_at_full_speed": full,
            **{name: cooled[there] for name, there in propane.COLUMNS.items()},
        })
    return out


def verdict(name, good):
    print(f"verdict {name}: {'holds' if good else 'FAILS'}")
    return int(not good)


def allowed(name):
    return KELVIN if name in KELVINS else PRESSURE if name == "steam_pressure" else POWER


def later(name):
    return LATER_KELVIN if name in KELVINS else LATER_FANS if name == "fans" else LATER


def second(usual, rows, sky_of):
    """Compares the answered ones of these hours. Gives the exit code."""
    rows = [row for row in rows if row["cold_water"] is not None]
    worst, count, bad, over, empty, beyond_later = {}, 0, 0, Counter(), 0, 0
    for row, mine in zip(rows, work_out(Usual(usual), rows, sky_of)):
        if row["kind"] != mine["kind"]:
            bad += 1
            print(f"{row['hour']}: here {mine['kind']}, FORL {row['kind']}")
        for name in mine.keys() - {"kind"}:
            theirs, here = row[name], mine[name]
            if theirs is None or here is None:
                # Both speak or neither: in frost and in air that asks for less than the slowest fan, some cells stay empty.
                empty += 1
                if (theirs is None) != (here is None):
                    bad += 1
                    print(f"{row['hour']}: {name}: here {here}, FORL {theirs}")
                continue
            size = 1.0 if name in KELVINS else row["last_part"] if name.startswith("left") else abs(theirs)
            gap = sized(abs(here - theirs) / size)
            count += 1
            worst[name] = max(worst.get(name, (-1.0, "")), (gap, row["hour"]))
            over[name] += not gap <= allowed(name)
            beyond_later += not gap <= later(name)
            if not gap <= RECORDS.get(name, allowed(name)):
                bad += 1
                if bad <= 12:
                    print(f"{row['hour']}: {name}: here {here:.9g}, FORL {theirs:.9g}")
    for name, (gap, hour) in sorted(worst.items()):
        beyond = f", and {over[name]} of them lie further away" if over[name] else ""
        print(f"{name}: at most {gap:.1e}{' K' if name in KELVINS else ' of a number'} in {hour} (allowed {allowed(name)}{beyond})")
    enough = len(rows) >= 100
    verdict("7 the year a second time, by the rule's limits", enough and not bad and not sum(over.values()))
    verdict("83-7 the same by the limits of RC-33.83", enough and not bad and not beyond_later)
    good = enough and not bad
    print(f"{len(rows)} hours, {count} numbers and {empty} empty cells: {'as it was judged' if good else f'{bad} are not as they were judged' if enough else 'fewer than 100 hours'}")
    return int(not good)


def chosen(rows):
    """Every 73rd hour, and the one with the warmest water."""
    warmest = max((row for row in rows if row["cold_water"]), key=lambda row: row["cold_water"])["hour"]
    return [row for i, row in enumerate(rows) if i % STEP == 0 or row["hour"] == warmest]


def whole_year(path):
    usual, rows = read(path)
    sky_of = weather()
    # Every hour counted once, and no kind where the table of the weather has another.
    kinds = Counter(row["kind"] for row in rows)
    named = {ANSWERED, UNSAID, INCOMPLETE, NONE}
    refused = sum(count for kind, count in kinds.items() if kind not in named)
    same = [row["hour"] for row in rows] == list(sky_of) and len(set(sky_of)) == len(rows) == 8760
    fits = all((sky_of[row["hour"]] == row["kind"]) if row["kind"] in (INCOMPLETE, NONE) else isinstance(sky_of[row["hour"]], tuple) for row in rows) if same else False
    print(f"number hours of 2019: {kinds[ANSWERED]} answered, {kinds[UNSAID]} with the fans' power unsaid, {refused} refused, {kinds[INCOMPLETE]} with incomplete reports only, {kinds[NONE]} without a report")
    code = verdict("5 every hour counted once", same and fits)
    told = [row for row in rows if row["cold_water"] is not None]
    shell = greatest(abs(row["condenser_gap"]) for row in told)
    tower = greatest(math.inf if row["tower_gap"] is None else abs(row["tower_gap"]) for row in told)
    print(f"number books of the condenser and of the tower in {len(told)} hours: at most {shell:.1e} and {tower:.1e}")
    code |= verdict("4 the books of the year", shell <= 1e-9 and tower <= 1e-9)
    above = [row["cold_water"] - row["wet_bulb"] for row in told]
    order = sorted(told, key=lambda row: row["cold_water"])
    pairs = list(zip(order, order[1:]))
    drops = greatest(a["steam_pressure"] / b["steam_pressure"] - 1 for a, b in pairs), greatest(b["last_part"] / a["last_part"] - 1 for a, b in pairs)
    print(f"number water at least {min(above):.3f} K above the wet bulb in {len(above)} hours; against the order of the water the pressure falls by {drops[0]:.1e} and the power rises by {drops[1]:.1e}")
    code |= verdict("6 the year behaves", min(above) >= 0 and max(drops) <= 1e-9)

    best = next(row["last_part"] for row in told if row["cold_water"] == COLD)
    warm = [row for row in told if row["cold_water"] > COLD]
    worst = max(warm, key=lambda row: row["cold_water"])
    lost = lambda some, name="last_part": sum(best - row[name] for row in some) / 1e9
    print(f"told at 16 °C the last part gives {best / 1e6:.3f} MW against {told[0]['steam_pressure']:.0f} Pa")
    print(f"told {len(warm)} hours with warmer water. The warmest is {worst['cold_water'] - ZERO:.2f} °C in the hour {worst['hour']}: {worst['steam_pressure']:.0f} Pa, {worst['last_part'] / 1e6:.3f} MW")
    print(f"told lost to warm water: {lost(told):.3f} GWh in {len(told)} answered hours; {lost(told, 'last_part_at_wet_bulb'):.3f} of them no tower can win back")
    print(f"told the loop of propane takes {min(row['propane_machine'] for row in told) / 1e3:.1f} to {max(row['propane_machine'] for row in told) / 1e3:.1f} kW, {sum(row['propane_machine'] for row in told) / 1e9:.3f} GWh in all answered hours")
    left = [row for row in rows if row["left"] is not None]
    short = [row for row in left if row["left"] < 0]
    print(f"told short of electricity in {len(short)} of {len(left)} hours; at least {min(row['left'] for row in left) / 1e6:.3f} MW are left, at most {max(row['left'] for row in left) / 1e6:.3f}")
    slow = [row for row in left if row["cold_water"] == COLD and row["left_at_full_speed"] is not None]
    gain = [row["left_at_full_speed"] - row["left"] for row in slow]
    if gain:
        print(f"told all fans always at full speed: {sum(gain) / 1e9:+.3f} GWh over {len(gain)} hours that hold 16 °C without, better in {sum(x > 0 for x in gain)} of them, from {min(gain) / 1e6:+.3f} to {max(gain) / 1e6:+.3f} MW")
    print("told month: answered hours of all, hours with warmer water, mean and warmest water, MWh lost")
    for i, month in enumerate(MONTHS, 1):
        inside = [row for row in rows if int(row["hour"][5:7]) == i]
        some = [row for row in inside if row["cold_water"] is not None]
        colds = [row["cold_water"] - ZERO for row in some]
        print(f"told {month:9s} {len(some):4d} of {len(inside)}  {sum(cold > COLD - ZERO for cold in colds):4d}  {sum(colds) / len(colds):6.2f} {max(colds):6.2f}  {1e3 * lost(some):7.1f}")
    return code | second(usual, chosen(rows), sky_of)


def other_cells(path, cells):
    """What another number of cells would lose to warm water, in the hours without frost that have an answer. FORL refuses less water in a cell than the pilot had."""
    numbers, rows = read(path)
    usual, sky_of = Usual(numbers), weather()
    real = np.array([sky_of[row["hour"]] for row in rows if row["cold_water"] is not None])
    real = real[(real[:, :2] >= FROST).all(axis=1)]
    ends = np.linspace(COLD, COLD + 16, 12)
    power = np.polynomial.Polynomial.fit(ends, [one["TURBINE/part.3", "power"] for one in usual.condenser(ends)], 5)
    for count in dict.fromkeys((usual.cells, cells)):
        usual.cells = count
        cold = np.maximum(circuit(usual, cooling.Weather(real[:, 0] - ZERO, real[:, 1] - ZERO, real[:, 2])), COLD)
        each = float(usual.water(COLD))
        where = "inside" if cooling.WATER[0] <= each <= cooling.WATER[1] else "OUTSIDE"
        print(f"told {count:.0f} cells, each with {each:.2f} kg/s of water, {where} the pilot's range from {cooling.WATER[0]} on: {(cold > COLD).sum()} hours of {len(cold)} with warmer water, at most "
              f"{cold.max() - ZERO:.2f} °C, and {(power(COLD) - power(cold)).sum() / 1e9:.3f} GWh lost")
    return 0


def write(path):
    usual, rows = read(path)
    some = chosen(rows)
    with open(PATH, "w", encoding="utf-8", newline="") as file:
        file.writelines(f"# {name}\t{value!r}\n" for name, value in usual.items())
        out = csv.writer(file, delimiter="\t", lineterminator="\n")
        out.writerow(some[0].keys())
        out.writerows(["" if value is None else value if isinstance(value, str) else repr(value) for value in row.values()] for row in some)
    print(f"{PATH.name}: {len(some)} hours")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    choice = parser.add_mutually_exclusive_group()
    choice.add_argument("--year", type=Path, metavar="YEAR")
    choice.add_argument("--write", type=Path, metavar="YEAR")
    choice.add_argument("--check", action="store_true", help="the default")
    parser.add_argument("--table", type=Path, default=PATH, help="another table to check")
    parser.add_argument("--cells", type=float, help="with --year")
    asked = parser.parse_args()
    if asked.year and asked.cells:
        return other_cells(asked.year, asked.cells)
    if asked.year:
        return whole_year(asked.year)
    if asked.write:
        return write(asked.write)
    usual, rows = read(asked.table)
    return second(usual, rows, weather())


if __name__ == "__main__":
    sys.exit(main())
