#!/usr/bin/env python3
"""The stamped forecast for Qinshan's condenser, worked out again from the figures' table without FORL (RC-33.82).

    python3 scripts/plant/condenser_qinshan_reference.py [--check] [--table TABLE]   condensing_forecast.tsv, row by row, and then its judgment

The forecast was stamped by two outside authorities on 26 December 2026 before any result of the tests was read. The program that made it read its settings from
files outside this repository. Here the same calculation takes them from `figures.tsv`. It is that of `condenser_service_reference.py`: the tubes followed by the
rule of Runge and Kutta, with other equations for water than FORL's.

- The rows `first/digits` and `second/digits` say what the covered table seemed to give away by the number of its digits. **That was wrong for the second test.**
  The forecast says that its coefficient is at most 2,460, and the paper prints 2,483: two percentages of one table are shares of different numbers. The rows
  stay as they were stamped.
- For unit 8 in Indonesia only every fourth of 28 days is in this repository, because its paper reserves all rights. The other days' rows are only read.

`crates/forl-flowsheet/tests/condenser_qinshan.rs` holds FORL's own library against the same table. Exits 1 if a row is missing or differs.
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
from condenser_service_reference import FOOT, PLANT, POUND, said  # noqa: E402
from gaps import greatest, sized  # noqa: E402

PATH = PLANT / "condensing_forecast.tsv"
ZERO, STATES, DAYS = 273.15, ("design", "first", "second"), range(1, 29)
CLOSE = 1e-7  # of a number: the searches end at 1e-9 K, and the pressure moves by about 6 in 100 for each kelvin
OTHER_METAL = 16.4  # W/(m K), what other makers print for titanium grade 2. Told and not judged, so it is no figure of the table.
SEA = said("humboldt", "salt_water_density") * POUND / FOOT**3 * said("humboldt", "salt_water_heat") * 4186.8  # J/(m3 K)
WALL_8 = 0.5e-3  # m, unit 8's paper prints none


def pressure(kelvin):
    return np.asarray(service.saturated(np.asarray(kelvin))[0], dtype=float)


def steam_from(coefficient, area, heat, cold, warm):
    """The steam's temperature at which this coefficient passes the heat."""
    share = np.exp(coefficient * area * (warm - cold) / heat)
    return (warm * share - cold) / (share - 1)


def by_law(area, heat, cold, warm, speed, outer, inner, metal, factor, tubes=None):
    """The steam's temperature and the mean coefficient by FORL's law. As many tubes as carry the heat at this speed, together as large as the area."""
    kg_s = heat / (service.heat_capacity((cold + warm) / 2) * (warm - cold))
    if tubes is None:
        tubes = kg_s / (service.density(cold) * speed * math.pi / 4 * inner**2)
    length = area / (math.pi * outer * tubes)
    leaves = lambda steam: service.along(steam, cold, kg_s / tubes, outer, inner, metal, length, 0.0, factor)
    steam, step = warm + 5.0, np.inf
    for _ in range(60):
        miss = leaves(steam) - warm
        step = miss / ((leaves(steam + 1e-3) - warm - miss) / 1e-3)
        steam = np.maximum(steam - step, warm + (steam - warm) / 4)
        if np.all(np.abs(step) < 1e-9):
            break
    if not np.all(np.abs(step) < 1e-9):
        raise ValueError("a steam temperature that does not settle")
    return steam, service.told(heat / (warm - cold), steam, cold, warm, area)


def of_states(quantity):
    return np.array([said(f"qinshan-{state}", quantity) for state in STATES])


def by_the_standard(speed, inlet, wall):
    """The paper's equations for the standard of the Heat Exchange Institute, before the cleanliness."""
    law = lambda name, x, sign: said("qinshan-equations", f"{name}_a") + sign * (said("qinshan-equations", f"{name}_b") * x - said("qinshan-equations", f"{name}_c") * x * x)
    return law("speed", speed, 1) * law("inlet", inlet, 1) * law("wall", wall, -1)


def qinshan(rows):
    outer = said("qinshan-design", "outer_diameter") / 1e3
    inner = outer - 2 * said("qinshan-design", "wall") / 1e3
    heat, speed, flow = 1e3 * of_states("heat"), of_states("speed"), of_states("sea_water")
    cold, warm = of_states("inlet") + ZERO, of_states("outlet") + ZERO
    design = said("qinshan-design", "coefficient")
    design_pa = 1e3 * said("qinshan-design", "pressure")
    for i, state in enumerate(STATES):
        rows[state, "heat_over_flow"] = heat[i] / (flow[i] * SEA * (warm - cold)[i])
    steam = brentq(lambda t: float(pressure(t)) - design_pa, 280.0, 373.0, xtol=1e-10)
    area = heat[0] * math.log((steam - cold[0]) / (steam - warm[0])) / (design * (warm - cold)[0])
    tubes = flow[0] / (speed[0] * math.pi / 4 * inner**2)
    rows |= {("design", "steam_temperature"): steam, ("design", "area"): area, ("design", "tubes_a_pass"): tubes}
    for miss in (-15, 15):
        there = float(pressure(steam_from(design * (1 + miss / 100), area, heat[0], cold[0], warm[0])))
        rows["design", f"coefficient_{miss:+d}_in_100"] = (there - design_pa) / 1e3
    standard = by_the_standard(speed, of_states("inlet"), said("qinshan-design", "wall"))
    rows["design", "by_the_papers_equations"] = standard[0] * said("qinshan-design", "cleanliness")
    rows["design", "equations_over_design"] = rows["design", "by_the_papers_equations"] / design

    titanium = said("titanium-grade-2", "conductivity")
    law = lambda metal, factor: by_law(area, heat, cold, warm, speed, outer, inner, metal, factor)
    # Two shells, each a round bundle: the tubes that lie above one another.
    laboratory = service.of_bundle(tubes / 2 / math.sqrt(4 * (tubes / 2) / math.pi))
    right = brentq(lambda f: float(law(titanium, f)[1][0]) / design - 1, 0.02, 20.0, xtol=1e-10)
    rows |= {("design", "factor_laboratory"): laboratory, ("design", "factor_that_is_right_there"): right}
    informed = design * standard / standard[0]
    for name, (steams, coefficients) in {
        "forl": law(titanium, service.IN_SERVICE),
        "copy": (steam_from(design, area, heat, cold, warm), np.full(3, design)),
        "informed": (steam_from(informed, area, heat, cold, warm), informed),
        "laboratory": law(titanium, laboratory),
        "metal_16": law(OTHER_METAL, service.IN_SERVICE),
        "right_at_design": law(titanium, right),
    }.items():
        for i, state in enumerate(STATES):
            place = f"{state}/{name}"
            rows |= {(place, "coefficient"): coefficients[i], (place, "steam_temperature"): steams[i], (place, "pressure"): float(pressure(steams[i])) / 1e3}

    # The covered table says that the coefficient changed by -##.# in the first test and by -###.# in the second.
    bounds = {"first": (design - 99.9, design - 10.0), "second": (design - 999.9, design - 100.0 - 100.0 + 9.9)}
    for i, (state, (low, high)) in enumerate(bounds.items(), 1):
        place = f"{state}/digits"
        rows |= {(place, "coefficient_at_least"): low, (place, "coefficient_at_most"): high}
        for bound, name in ((high, "at_least"), (low, "at_most")):
            rows[place, f"pressure_{name}"] = float(pressure(steam_from(bound, area, heat[i], cold[i], warm[i]))) / 1e3
        for other in ("forl", "copy", "informed"):
            mine = rows[f"{state}/{other}", "coefficient"]
            rows |= {(place, f"{other}_too_high_at_least"): 100 * (mine / high - 1), (place, f"{other}_too_high_at_most"): 100 * (mine / low - 1)}


def unit_8(rows):
    """The width of the tubes and their number follow from area, length, flow and speed, with the fewest passes that give a usual tube."""
    unit = lambda quantity: said("indonesia-8", quantity)
    m3_s = unit("water_flow") / 3.6 / float(service.density(unit("inlet") + ZERO))
    tubes_of = lambda inner: m3_s / (unit("speed") * math.pi / 4 * inner**2)
    for passes in (1, 2, 3, 4):
        wants = lambda inner, passes=passes: passes * tubes_of(inner) * math.pi * (inner + 2 * WALL_8) * unit("length") - unit("surface")
        inner = brentq(wants, 1e-3, 0.5)
        if 0.019 <= inner + 2 * WALL_8 <= 0.033:
            break
    else:
        raise ValueError("no number of passes leads to such a tube")
    rows |= {("unit8", "passes"): passes, ("unit8", "outer_diameter"): inner + 2 * WALL_8, ("unit8", "tubes_a_pass"): tubes_of(inner)}
    days = [day for day in DAYS if (f"condenser/indonesia-8-day-{day}", "heat") in service.FIGURES]
    of_days = lambda quantity: np.array([said(f"indonesia-8-day-{day}", quantity) for day in days])
    cold, warm = of_days("inlet") + ZERO, of_days("outlet") + ZERO
    steams, coefficients = by_law(unit("surface"), 1e6 * of_days("heat"), cold, warm, None, inner + 2 * WALL_8, inner, said("titanium-grade-2", "conductivity"), service.IN_SERVICE, tubes_of(inner))
    for i, day in enumerate(days):
        place = f"unit8/{day}"
        rows |= {(place, "coefficient"): coefficients[i], (place, "steam_temperature"): steams[i], (place, "above_the_leaving_water"): steams[i] - warm[i]}
    return days


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="the default")
    parser.add_argument("--table", type=Path, default=PATH, help="another table to check")
    path = parser.parse_args().table
    with open(path, encoding="utf-8", newline="") as file:
        kept = {(row["place"], row["quantity"]): float(row["value"]) for row in csv.DictReader(file, delimiter="\t")}
    mine = {}
    qinshan(mine)
    days = unit_8(mine)
    away = {f"unit8/{day}" for day in DAYS if day not in days}
    code = 0
    for name in sorted(mine.keys() ^ {name for name in kept if name[0] not in away}):
        code = 1
        print(f"{' '.join(name)} stands only {'here' if name in mine else 'in the table'}")
    worst = (-1.0, ("nothing",))
    for name in mine.keys() & kept.keys():
        gap = sized(abs(mine[name] / kept[name] - 1))
        worst = max(worst, (gap, name))
        if not gap <= CLOSE:
            code = 1
            print(f"{' '.join(name)}: here {float(mine[name]):.9g}, forecast {kept[name]:.9g}")
    read_only = [name for name in kept if name[0] in away]
    if not all(math.isfinite(kept[name]) for name in read_only):
        code = 1
        print("a number of the other days is not finite")
    print(f"at most {worst[0]:.1e} of a number (allowed {CLOSE}), at {' '.join(worst[1])}")

    square = lambda gaps: math.sqrt(sum(gap * gap for gap in gaps) / len(gaps))
    tests = STATES[1:]
    printed = {state: (said(f"qinshan-{state}", "coefficient"), said(f"qinshan-{state}", "pressure")) for state in tests}
    by_coefficient = 100 * square([kept[f"{state}/forl", "coefficient"] / printed[state][0] - 1 for state in tests])
    by_pressure = {name: square([kept[f"{state}/{name}", "pressure"] - printed[state][1] for state in tests]) for name in ("forl", "copy", "informed")}
    word = lambda good: "holds" if good else "FAILS"
    print(f"told judgment 1, coefficient {by_coefficient:.2f} in 100 where 15 were allowed: {word(by_coefficient <= 15)}")
    print(f"told judgment 2, pressure {by_pressure['forl']:.4f} kPa where 0.2 were allowed: {word(by_pressure['forl'] <= 0.2)}")
    print(f"told judgment 3, against {by_pressure['copy']:.4f} by the design's coefficient and {by_pressure['informed']:.4f} by the informed guess: {word(by_pressure['forl'] < min(by_pressure['copy'], by_pressure['informed']))}")
    # Known only afterwards: what the authors charge to fouling, which nobody had told FORL.
    clean = [100 * (kept[f"{state}/forl", "coefficient"] / (printed[state][0] + said(f"qinshan-{state}", "taken_by_fouling")) - 1) for state in tests]
    print(f"told with what the authors charge to fouling given back, FORL's coefficient would lie {clean[0]:+.1f} and {clean[1]:+.1f} in 100 beside the tests'")
    change = lambda name: 100 * (kept[f"second/{name}", "coefficient"] / kept[f"design/{name}", "coefficient"] - 1)
    real = 100 * (printed["second"][0] / said("qinshan-design", "coefficient") - 1)
    print(f"told from the design to the second test the coefficient changes by {real:+.1f} in 100, by {change('forl'):+.1f} with FORL and by {change('informed'):+.1f} with the paper's equations")
    above = [said(f"indonesia-8-day-{day}", "steam_temperature") + ZERO - kept[f"unit8/{day}", "steam_temperature"] for day in days]
    print(f"told unit 8's steam is {sum(above) / len(above):.2f} K warmer than foretold on {len(days)} days, at most {greatest(above):.2f}")
    # With so much resistance inside its tubes FORL's water would leave as warm as the plant's under the plant's steam.
    more = []
    outer, tubes = mine["unit8", "outer_diameter"], mine["unit8", "tubes_a_pass"]
    inner, length = outer - 2 * WALL_8, said("indonesia-8", "surface") / (math.pi * outer * tubes)
    for day in days:
        case = f"indonesia-8-day-{day}"
        cold, warm, steam = (said(case, name) + ZERO for name in ("inlet", "outlet", "steam_temperature"))
        kg_s = 1e6 * said(case, "heat") / (float(service.heat_capacity((cold + warm) / 2)) * (warm - cold)) / tubes
        leaves = lambda dirt: float(service.along(steam, cold, kg_s, outer, inner, said("titanium-grade-2", "conductivity"), length, dirt, service.IN_SERVICE))
        more.append(1e5 * brentq(lambda dirt: leaves(dirt) - warm, 0.0, 0.05, xtol=1e-9))
    print(f"told {min(more):.1f} to {max(more):.1f} x 1e-5 m2 K/W more resistance inside its tubes would explain that")
    print(f"{len(mine)} rows calculated again and {len(read_only)} only read: the forecast {'comes out again' if not code else 'does not come out again'}")
    return code


if __name__ == "__main__":
    sys.exit(main())
