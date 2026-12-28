#!/usr/bin/env python3
"""Work out without FORL how the refinery's turbine and its condenser agree on a pressure, and compare with the state of a day (RC-33.82).

    python3 scripts/plant/condensing_reference.py --day DAY.tsv[.gz]    every hour of the day: the bead's seventh judgment
    python3 scripts/plant/condensing_reference.py --write DAY.tsv[.gz]  write condensing_reference.tsv from the day's first and hardest hour
    python3 scripts/plant/condensing_reference.py [--check]             the steam that came in, in that table, gives what came out again

`DAY` is what `crates/forl-flowsheet/examples/crude_state.rs` prints. From it come the steam before the turbine's last part and how much of it there is. Both
are checked by `own_gas_reference.py`.

What differs from FORL's way:
- Newton's rule looks for the steam's temperature at which the water leaves as warm as it must, in all hours side by side. FORL looks for the one at which two heats are equal.
- The tubes are followed by the rule of Runge and Kutta in 20 steps for each pass, with the wall by Newton's rule at each. FORL takes ten pieces and their
  equations for the film and the water in turn.
- Water on its way through the tubes has the properties that `condenser_reference.py` typed in from their prints, its boiling line is IAPWS SR1-86(1992), and
  steam is IAPWS R7-97(2012), region 2, as in `steam_turbine_reference.py`. The mean coefficient is that of the whole condenser between its ends. FORL's is the
  mean of its pieces.

What is the same: the published laws and the figures they are fed with.
"""

import argparse
import csv
import math
import sys
from pathlib import Path

import numpy as np
from scipy.optimize import brentq

sys.path.insert(0, str(Path(__file__).resolve().parent))
import condenser_service_reference as service  # noqa: E402
import pumps_reference as pumps  # noqa: E402
import steam_turbine_reference as turbine  # noqa: E402
from gaps import sized  # noqa: E402
from heaters_reference import plain  # noqa: E402
from own_gas_reference import FULL, read  # noqa: E402

PATH = Path(__file__).resolve().parents[2] / "tests/fixtures/plant/condensing_reference.tsv"
HOUR = 3600.0
DESIGN = plain(turbine.SAID["turbine/taranto-tap", "condenser_pressure"]) * 100  # Pa
# As the rule has it: of a pressure, of a power and of any other number, and K.
CLOSE = {"pressure": 2e-3, "power": 1e-3, "share": 2e-3, "K": 0.01}
TUBES = 888
own = lambda quantity: service.said("poland-200", quantity)
OUTER, INNER, LENGTH, PASSES = own("outer_diameter") / 1000, own("inner_diameter") / 1000, own("length") / 1000, int(own("passes"))
JOULES = pumps.water_j_kg(pumps.WARM) - pumps.water_j_kg(pumps.COLD)


def turned(before, flow, pascal):
    """The last part of the turbine against this pressure, and the heat that its steam still holds above boiling water, W."""
    fall = turbine.part("condensing", before, pascal, flow, full=FULL[2], valve=True)
    return fall, flow * (fall.behind.heat - pumps.water_j_kg(turbine.boils(pascal)))


def warmed(steam, cold, flow, tubes):
    """The water behind all passes, K. All cases side by side."""
    water = cold
    for _ in range(PASSES):
        water = service.along(steam, water, flow / tubes, OUTER, INNER, service.BRASS, LENGTH, 0.0, service.IN_SERVICE)
    return water


def pressure(kelvin):
    return float(service.saturated(kelvin)[0])


def service_boils(pascal):
    """The temperature of this pressure on the boiling line of IAPWS SR1-86, K."""
    return brentq(lambda kelvin: pressure(kelvin) - pascal, 275.0, 373.0, xtol=1e-10)


def settle(cases, tubes=TUBES):
    """Each case is the steam before the last part, its flow and the cold water, K. Gives for each the state behind the turbine, its last part, and the water,
    by the names that the day gives them. Newton's rule for all of them side by side."""
    cold = np.array([case[2] for case in cases])
    goal = [pumps.water_j_kg(t) + JOULES for t in cold]
    warm = np.array([brentq(lambda k, h=h: pumps.water_j_kg(k) - h, t + 1, t + 20, xtol=1e-10) for h, t in zip(goal, cold)])

    def miss(steam):
        heats = np.array([turned(before, flow, pressure(t))[1] for (before, flow, _), t in zip(cases, steam)])
        return warmed(steam, cold, heats / JOULES, tubes) - warm

    steam, step = warm + 6.0, np.inf
    for _ in range(40):
        here = miss(steam)
        step = here / ((miss(steam + 1e-3) - here) / 1e-3)
        # Never below the water, and never above 100 °C.
        steam = np.clip(steam - step, warm + (steam - warm) / 4, 373.0)
        if np.all(np.abs(step) < 1e-8):
            break
    assert np.all(np.abs(step) < 1e-8), "a pressure that does not settle"
    return [named(*case, float(t), float(k), tubes) for case, t, k in zip(cases, steam, warm)]


def named(before, flow, cold, steam, warm, tubes):
    fall, heat = turned(before, flow, pressure(steam))
    water = heat / JOULES
    surface = math.pi * OUTER * LENGTH * tubes * PASSES
    condenser, stream, part = "TURBINE/condenser", "TURBINE/condenser-water", "TURBINE/part.3"
    return {
        (condenser, "pressure"): pressure(steam),
        (condenser, "temperature"): fall.behind.kelvin,
        (condenser, "dryness"): fall.behind.dry,
        (condenser, "specific_enthalpy"): fall.behind.heat,
        (condenser, "tubes_a_pass"): float(tubes),
        (condenser, "passes"): float(PASSES),
        (condenser, "tube_length"): LENGTH,
        (condenser, "tube_outer_diameter"): OUTER,
        (condenser, "tube_inner_diameter"): INNER,
        (condenser, "pressure_at_design"): DESIGN,
        (condenser, "condensate"): flow,
        (condenser, "surface"): surface,
        (condenser, "coefficient"): float(service.told(heat / (warm - cold), steam, cold, warm, surface)),
        (condenser, "heat_into_water"): heat,
        (stream, "mass_flow"): water,
        (stream, "water_speed"): water / pumps.water_kg_m3(cold) / (tubes * math.pi / 4 * INNER**2),
        (stream, "temperature_before"): cold,
        (stream, "temperature_warmed"): warm,
        (part, "steam"): fall.through * HOUR,
        (part, "steam_around"): fall.around * HOUR,
        (part, "greatest_steam"): fall.full,
        (part, "power"): fall.watt,
        (part, "ideal_power"): fall.ideal,
    }


def fewest(before):
    """The least tubes in a pass that keep the design's pressure when the last part is full."""
    few, many = 100, 5000
    while many - few > 1:
        tubes = (few + many) // 2
        few, many = (tubes, many) if settle([(before, FULL[2], pumps.COLD)], tubes)[0]["TURBINE/condenser", "pressure"] > DESIGN else (few, tubes)
    return many


def comes(day):
    """The steam before the last part, and its flow, kg/s."""
    before = turbine.found(day["STEAM/low", "pressure"], heat=day["STEAM/low", "specific_enthalpy"])
    return before, (day["TURBINE/part.3", "steam"] + day["TURBINE/part.3", "steam_around"]) / HOUR


def compare(found, day):
    """The gap of every number as a part of what is allowed, with its kind."""
    for (place, quantity), mine in found.items():
        theirs = day[place, quantity]
        kind = "K" if quantity.startswith("temperature") else quantity if quantity in CLOSE else "share"
        size = {"K": 1.0, "share": abs(theirs)}.get(kind, abs(theirs)) or 1.0
        yield kind, sized(abs(mine - theirs) / size), (place, quantity), mine, theirs


def judge(hours):
    """Compares every row of the condenser and of the last part in these hours. Gives the exit code."""
    worst, count, bad = {}, 0, 0
    cases = [(*comes(day), day["TURBINE/condenser-water", "temperature_before"]) for _, day in hours]
    for (i, day), found in zip(hours, settle(cases) if cases else []):
        theirs = {name for name in day if name[0].startswith("TURBINE/condenser") or name[0] == "TURBINE/part.3"}
        assert theirs == found.keys(), sorted(theirs ^ found.keys())[:5]
        for kind, gap, name, mine, forl in compare(found, day):
            count += 1
            worst[kind] = max(worst.get(kind, (-1.0, "", 0)), (gap, " ".join(name), i))
            if not gap <= CLOSE[kind]:
                bad += 1
                if bad <= 12:
                    print(f"hour {i}: {' '.join(name)}: here {mine:.9g}, FORL {forl:.9g}")
    for kind, (gap, name, i) in sorted(worst.items()):
        print(f"{kind}: at most {gap:.1e}{' K' if kind == 'K' else ' of a number'} (allowed {CLOSE[kind]}), at {name} in hour {i}")
    print(f"{len(hours)} hours, {count} numbers: second calculation {'holds' if hours and not bad else f'fails in {bad} numbers'}")
    return int(bad > 0 or not hours)


def whole_day(path):
    _, _, hours = read(path)
    code = judge(list(enumerate(hours)))
    before = comes(hours[0])[0]
    tubes = fewest(before)
    # A tube more or less moves the pressure by 1 in 2,000, and the two calculations may be 1 in 500 apart. So FORL's number has to be the fewest within that.
    # `the_tubes_are_the_fewest_that_keep_the_design_pressure` in FORL's own tests holds it to the tube.
    built, fewer = (settle([(before, FULL[2], pumps.COLD)], n)[0]["TURBINE/condenser", "pressure"] / DESIGN - 1 for n in (TUBES, TUBES - 1))
    fits = built <= CLOSE["pressure"] and fewer > -CLOSE["pressure"]
    print(f"{tubes} tubes in a pass are the fewest that keep {DESIGN:.0f} Pa with {FULL[2]} kg/s of steam (FORL has {TUBES}, with {built:+.1e} of the pressure)")
    speeds = [day["TURBINE/condenser-water", "water_speed"] for day in hours]
    pascals = [day["TURBINE/condenser", "pressure"] for day in hours]
    print(f"told the steam stands under {min(pascals):.0f} to {max(pascals):.0f} Pa, and the water runs at {min(speeds):.2f} to {max(speeds):.2f} m/s")
    return code or int(not fits)


def write(path):
    """The first hour and the one with the most steam, all rows that go in or come out."""
    _, _, hours = read(path)
    most = max(range(len(hours)), key=lambda i: comes(hours[i])[1])
    names = [("STEAM/low", "pressure"), ("STEAM/low", "specific_enthalpy"), *settle([(*comes(hours[0]), pumps.COLD)])[0]]
    with open(PATH, "w", encoding="utf-8", newline="") as file:
        out = csv.writer(file, delimiter="\t", lineterminator="\n")
        out.writerow(["hour", "place", "quantity", "value"])
        for i in dict.fromkeys((0, most)):
            out.writerows([i, *name, repr(hours[i][name])] for name in names)
    print(f"{PATH.name}: hours 0 and {most}, {len(names)} numbers each")
    return 0


def check(path):
    days = {}
    with open(path, encoding="utf-8", newline="") as file:
        for row in csv.DictReader(file, delimiter="\t"):
            days.setdefault(int(row["hour"]), {})[row["place"], row["quantity"]] = float(row["value"])
    if not all(math.isfinite(value) for day in days.values() for value in day.values()):
        print("a number of the table is not finite")
        return 1
    return judge(sorted(days.items()))


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    choice = parser.add_mutually_exclusive_group()
    choice.add_argument("--day", type=Path, metavar="DAY")
    choice.add_argument("--write", type=Path, metavar="DAY")
    choice.add_argument("--check", action="store_true", help="the default")
    parser.add_argument("--table", type=Path, default=PATH, help="another table to check")
    asked = parser.parse_args()
    if asked.day:
        return whole_day(asked.day)
    return write(asked.write) if asked.write else check(asked.table)


if __name__ == "__main__":
    sys.exit(main())
