#!/usr/bin/env python3
"""The second calculation of two real condensers (RC-33.80): new tubes at Humboldt Bay and five loads of a Polish 200 MW unit. It writes nothing.

    python3 scripts/plant/condenser_service_reference.py --check [--table TABLE]

`--check` calculates every number of tests/fixtures/plant/condenser_service_forecast.tsv once more, which FORL foretold and stamped before the answers were
read. Exit 0 only if every temperature is within 0.01 K and every coefficient and pressure within 2 in 1,000.

Water in the tubes is IAPWS SR6-08(2011) here, at one atmosphere, and IF97 at 2 and 3 bar in FORL. Steam at saturation is IAPWS SR1-86(1992) in both. FORL
goes along a pass in ten pieces and lets the difference die away in each. Here a Runge-Kutta rule of the fourth order goes along the whole pass in twenty
steps, and the steam's temperature is found by Newton's rule in the logarithm of the heat.
"""
import argparse
import csv
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from amine_reference import water as saturated
from condenser_reference import FIGURES, G, R, WATER, ZERO, conductivity, density, heat_capacity, viscosity
from gaps import greatest

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
INCH, POUND = 0.0254, 0.45359237
FOOT, GALLON, BTU_LB_F = 12 * INCH, 231 * INCH**3, 4186.8
BRASS = FIGURES["condenser/admiralty", "conductivity"] * BTU_LB_F * POUND / FOOT / 3600
STEPS = 20
WITHIN = {"K": 0.01, "W/(m2 K)": 2e-3, "Pa": 2e-3}


def said(case, quantity):
    return FIGURES[f"condenser/{case}", quantity]


def celsius(fahrenheit):
    return (fahrenheit - 32) / 1.8


def of_bundle(row):
    return said("bundle", "side_drainage") + said("bundle", "inundation") * row**-0.25


DESIGNS = {}
for (case, quantity), value in FIGURES.items():
    if quantity.startswith("factor_unit_"):
        DESIGNS.setdefault(case.removeprefix("condenser/"), []).append(value)
DESIGNS = {design: float(np.mean(units)) for design, units in DESIGNS.items()}
IN_SERVICE = float(np.mean(list(DESIGNS.values())))
NAMES = {"Gallatin 1 and 2": "gallatin-1-2", "Gallatin 3 and 4": "gallatin-3-4", "Shawnee": "shawnee", "Kingston": "kingston"}


def flux(steam, sat, t, kg_s, outer, inner, metal, dirt, factor):
    """W for each meter of one tube, from steam to water. The wall follows from both sides by Newton's rule."""
    pressure, boiling, dry = sat
    re = 4 * kg_s / (np.pi * inner * viscosity(t))
    pr = viscosity(t) * heat_capacity(t) / conductivity(t)
    f = (0.79 * np.log(re) - 1.64) ** -2 / 8
    nu = f * (re - 1000) * pr / (1 + 12.7 * np.sqrt(f) * (pr ** (2 / 3) - 1))
    rest = np.log(outer / inner) / (2 * metal) + dirt / inner + 1 / (nu * conductivity(t))  # over pi, for each meter

    def arrives(wall):
        film = (steam + wall) / 2
        rho, vapor = density(film), pressure * WATER / (R * steam)
        latent = dry - boiling + 0.68 * heat_capacity(film) * (steam - wall)
        ways = G * rho * (rho - vapor) * conductivity(film) ** 3 * latent / (viscosity(film) * outer)
        return factor * 0.729 * outer * ways**0.25 * (steam - wall) ** 0.75

    below = 0.3 * (steam - t)
    for _ in range(30):
        miss = arrives(steam - below) - (steam - below - t) / rest
        slope = (arrives(steam - below * 1.0001) - (steam - below * 1.0001 - t) / rest - miss) / (0.0001 * below)
        step = miss / slope
        below = np.where(step < below, below - step, below / 2)
        if np.all(np.abs(step) < 1e-10 * (steam - t)):
            break
    return np.pi * (steam - below - t) / rest


def along(steam, cold, kg_s, outer, inner, metal, length, dirt, factor):
    """The water behind one pass, K, by the classic rule of Runge and Kutta."""
    sat = saturated(steam)

    def rise(t):
        return flux(steam, sat, t, kg_s, outer, inner, metal, dirt, factor) / (kg_s * heat_capacity(t))

    t, h = cold, length / STEPS
    for _ in range(STEPS):
        a = rise(t)
        b = rise(t + h * a / 2)
        c = rise(t + h * b / 2)
        t = t + h * (a + 2 * b + 2 * c + rise(t + h * c)) / 6
    return t


def told(carries, steam, before, behind, surface):
    return carries * np.log((steam - before) / (steam - behind)) / surface


def humboldt():
    """Every instrumented tube: the water behind both passes and both coefficients, by three laws."""
    out = {}
    own = lambda quantity: said("humboldt", quantity)
    outer = own("outer_diameter") / 1000
    inner = outer - 2 * own("wall") / 1000
    surface = own("tube_area") * FOOT**2
    length = surface / (np.pi * outer)
    half = own("surface") / 2 * FOOT**2 / (np.pi * outer * own("length") * FOOT)
    high = np.sqrt(half / (own("drawing_width") / 100))
    steam = celsius(own("steam_temperature")) + ZERO
    names = [case.removeprefix("condenser/") for case, quantity in FIGURES if case.startswith("condenser/humboldt-") and quantity == "water_flow"]
    cold = celsius(np.array([said(name, "inlet") for name in names])) + ZERO
    m3_s = np.array([said(name, "water_flow") for name in names]) * GALLON / 60
    salty = np.array([not name.endswith("1") for name in names])
    salt = m3_s * own("salt_water_density") * POUND / FOOT**3 * own("salt_water_heat") * BTU_LB_F
    kg_s = np.where(salty, salt / (own("fresh_water_heat") * BTU_LB_F), m3_s * density(cold))
    rows = [np.array([own(f"depth_{p}{name[-2]}") / 100 * high for name in names]) for p in (1, 2)]
    for law, factors in (("laboratory", [of_bundle(r) for r in rows]), ("in_service", [IN_SERVICE] * 2), ("single", [1.0] * 2)):
        ends = [cold]
        for factor in factors:
            ends.append(along(steam, ends[-1], kg_s, outer, inner, BRASS, length, 0.0, factor))
        found = {"turning": ends[1], "outlet": ends[2]}
        for spot, quantity in enumerate(("first_pass", "second_pass")):
            carries = np.where(salty, salt, kg_s * heat_capacity((ends[spot] + ends[spot + 1]) / 2))
            found[quantity] = told(carries, steam, ends[spot], ends[spot + 1], surface)
        out |= {(name, law, quantity): values[i] for quantity, values in found.items() for i, name in enumerate(names)}
    return out


def rated_j_kg():
    own = lambda quantity: said("poland-200", quantity)
    ends = [own("rated_inlet") + ZERO, own("rated_outlet") + ZERO]
    return own("rated_water_flow") * heat_capacity(sum(ends) / 2) * (ends[1] - ends[0]) / own("rated_steam_flow")


def laws():
    """The Polish condenser as eight laws see it: the factor, the metal and the dirt."""
    own = lambda quantity: said("poland-200", quantity)
    bundle = own("tubes") / 2
    out = {
        "in_service": (IN_SERVICE, BRASS, 0.0),
        "laboratory": (of_bundle(bundle / np.sqrt(4 * bundle / np.pi)), BRASS, 0.0),
        "metal_45": (IN_SERVICE, 45.0, 0.0),
        "little_dirt": (IN_SERVICE, BRASS, said("almeria", "fouling") * 1e-5),
    }
    return out | {name: (DESIGNS[case], BRASS, 0.0) for name, case in NAMES.items()}


def polish(steam, cold, warm, flow):
    """The coefficient of the whole condenser between these temperatures, W/(m2 K)."""
    own = lambda quantity: said("poland-200", quantity)
    surface = own("tubes") * np.pi * own("outer_diameter") / 1000 * own("length") / 1000
    return told(flow * heat_capacity((cold + warm) / 2), steam, cold, warm, surface)


def settles(law, cold, flow, brings):
    """The steam and the water behind the Polish condenser that takes so much heat, K. All cases side by side."""
    own = lambda quantity: said("poland-200", quantity)
    each = flow / (own("tubes") / own("passes"))
    outer, inner, length = (own(quantity) / 1000 for quantity in ("outer_diameter", "inner_diameter", "length"))
    factor, metal, dirt = law

    def runs(steam):
        warm = cold
        for _ in range(int(own("passes"))):
            warm = along(steam, warm, each, outer, inner, metal, length, dirt, factor)
        return warm, flow * heat_capacity((cold + warm) / 2) * (warm - cold)

    above = np.log(brings / (flow * 4180) * 1.6)
    for _ in range(12):
        _, takes = runs(cold + np.exp(above))
        _, more = runs(cold + np.exp(above + 1e-5))
        step = np.log(takes / brings) / (np.log(more / takes) / 1e-5)
        above = above - step
        if np.all(np.abs(step) < 1e-10):
            break
    warm, takes = runs(cold + np.exp(above))
    assert np.all(np.abs(takes / brings - 1) < 1e-9)
    return cold + np.exp(above), warm


def loads():
    """Inlet, K, flow of water, kg/s, and heat of the steam, W, at the five loads."""
    seen = {q: np.array([said(f"poland-200-{n}", q) for n in range(1, 6)]) for q in ("steam_flow", "water_flow", "inlet")}
    return seen["inlet"] + ZERO, seen["water_flow"], seen["steam_flow"] * rated_j_kg()


def poland():
    """Five loads of the Polish condenser: steam, water, pressure and coefficient, by eight laws."""
    out = {}
    cold, flow, brings = loads()
    for name, law in laws().items():
        steam, warm = settles(law, cold, flow, brings)
        found = {"steam": steam, "outlet": warm, "pressure": np.array([saturated(t)[0] for t in steam]), "coefficient": polish(steam, cold, warm, flow)}
        out |= {(f"poland-200-{n + 1}", name, quantity): values[n] for quantity, values in found.items() for n in range(5)}
    return out


def check(path):
    with open(path, encoding="utf-8") as f:
        rows = list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))
    mine = humboldt() | poland()
    keys = {(r["case"], r["law"], r["quantity"]) for r in rows}
    gaps = {unit: [] for unit in WITHIN}
    for r in rows:
        value, own = float(r["value"]), float(mine.get((r["case"], r["law"], r["quantity"]), np.nan))
        gaps[r["unit"]].append(abs(own - value) if r["unit"] == "K" else abs(own / value - 1))
    good = keys == set(mine) and len(rows) == len(mine)
    for unit, limit in WITHIN.items():
        gap = greatest(gaps[unit])
        good &= bool(gap <= limit)
        print(f"{len(gaps[unit])} numbers in {unit}: at most {gap:.1e} apart, allowed {limit:g}{' K' if unit == 'K' else ''}")
    print("the forecast is found again" if good else "NOT the same as the table")
    return 0 if good else 1


if __name__ == "__main__":
    ask = argparse.ArgumentParser()
    ask.add_argument("--check", action="store_true", required=True)
    ask.add_argument("--table", type=Path, default=PLANT / "condenser_service_forecast.tsv")
    sys.exit(check(ask.parse_args().table))
