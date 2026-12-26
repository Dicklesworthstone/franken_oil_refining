#!/usr/bin/env python3
"""Solve the cracker of the second plant with SciPy and write tests/fixtures/plant/cracker_second_reference.tsv.

    python3 scripts/plant/cracker_second_reference.py [--check | --score]

A second implementation of the coupled solve in `crates/forl-unitops/src/fcc.rs`, without FORL. It integrates the riser over conversion
with a variable-step method, where the card takes 20 steps over time, so the time of contact comes out instead of going in. The
enthalpies of the gases are NASA's nine-term records, where the card takes FrankenSim's GRI-Mech polynomials. Every other number comes
from figures.tsv, apart from the three that the card itself assumes. Unlike the card it has no upper limit for the bed.

Each way to burn the coke has two rows. `foretold` closes the regenerator's heat and gives the bed. `held` keeps the bed at the plant's
temperature. There `needed_coke` is the coke that would close the heat, and `cooler_kw` is the heat that a cooler would have to take away
from the riser's own coke. In both, the conversion is the plant's.
`--check` compares with the file. `--score` prints the comparison with the plant and with the rival, which copies the first plant.
"""
import csv
import math
import sys
from pathlib import Path

import numpy as np
from scipy.integrate import solve_ivp
from scipy.optimize import brentq
from gaps import greatest

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
GAS_CONSTANT = 8.314462618
REACTIONS = ("gas_oil_to_gasoline", "gas_oil_to_gas", "gas_oil_to_coke", "gasoline_to_gas", "gasoline_to_coke")
COLUMNS = ("burn", "row", "co_to_co2", "dry_o2", "bed_k", "catalyst_to_oil", "activity_seconds", "gasoline", "gas", "coke", "needed_coke", "cooler_kw")
# The card's own assumptions: hydrogen in the coke, heat lost by the regenerator (kW), and carbon monoxide per carbon dioxide in full burn.
HYDROGEN, LOSS, FULL_BURN = 0.07, 1500.0, 0.005
# Extra coke of the first plant, fitted by RC-33.2. Heats of combustion in kJ/kg, and oxygen's part of the air by weight, as in the card.
EXTRA_COKE, TO_CO2, TO_CO, TO_WATER, OXYGEN = 2.17, 32760.0, 9200.0, 119900.0, 0.232
MOLAR = {"N2": 28.014, "CO": 28.010, "CO2": 44.009, "H2S": 34.08, "H2": 2.016, "C1": 16.043, "C2": 30.07, "C2=": 28.054, "C3": 44.097, "C3=": 42.081}
MOLAR |= {"NC4": 58.123, "IC4": 58.123, "IC4=": 56.108, "C2-C5=": 70.134, "T2-C5=": 70.134}

with open(PLANT / "figures.tsv", encoding="utf-8") as f:
    ROWS = [r for r in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE) if r["case"].startswith("cracker/")]
FIGURES = {(r["case"], r["quantity"]): float(r["printed"].replace(",", "")) for r in ROWS}
AT = lambda quantity: FIGURES["cracker/pashikanti", quantity]
FIRST = lambda quantity: FIGURES["cracker/ali-rohani", quantity]
CATALYST, OIL_VAPOR, OIL_LIQUID = FIRST("catalyst_heat_capacity"), FIRST("oil_vapor_heat_capacity"), FIRST("oil_liquid_heat_capacity")
STEAM, COKE = FIRST("steam_heat_capacity"), FIRST("coke_heat_capacity")
A, E, HEAT = (np.array([FIGURES["cracker/han-chung", f"{r}_{q}"] for r in REACTIONS]) for q in ("frequency", "activation", "heat"))
A[2] *= EXTRA_COKE

RECORDS = {
    # NASA's thermo.inp, record O2 (source nasa-cea). The other gases stand in reforming_records.tsv.
    "O2": [
        (1000.0, [-3.425563420e4, 4.847000970e2, 1.119010961, 4.293889240e-3, -6.836300520e-7, -2.023372700e-9, 1.039040018e-12, -3.391454870e3]),
        (6000.0, [-1.037939022e6, 2.344830282e3, 1.819732036, 1.267847582e-3, -2.188067988e-7, 2.053719572e-11, -8.193467050e-16, -1.689010929e4]),
    ]
}
with open(PLANT / "reforming_records.tsv", encoding="utf-8") as f:
    for r in csv.DictReader(f, delimiter="\t"):
        if r["property"] == "heat":
            RECORDS.setdefault(r["gas"], []).append((float(r["high_k"]), [float(v) for v in r["values"].split()[:8]]))


def warmth(gas, kelvin):
    """Heat of a gas above 300 K in kJ/mol."""

    def enthalpy(t):
        a = next((terms for high, terms in RECORDS[gas] if t <= high), RECORDS[gas][-1][1])
        return GAS_CONSTANT * math.fsum(c * b for c, b in zip(a, [-1 / t, math.log(t), t, t**2 / 2, t**3 / 3, t**4 / 4, t**5 / 5, 1.0]))

    return (enthalpy(kelvin) - enthalpy(300.0)) / 1000


def kmol(stream, gas):
    """Of one gas in the dry or the sour gas, kmol/h."""
    part = {q[len(stream) + 1 :].upper(): v for (case, q), v in FIGURES.items() if case == "cracker/pashikanti" and q.startswith(f"{stream}_") and not q.endswith("_flow")}
    return AT(f"{stream}_flow") / sum(v * MOLAR[g] for g, v in part.items()) * part.get(gas, 0.0)


CARRIED = {gas: kmol("dry_gas", gas) + kmol("sour_gas", gas) for gas in ("N2", "CO", "CO2")}
LIQUIDS = ("naphtha_flow", "light_cycle_oil_flow", "bottoms_flow")
FEED = AT("feed_flow")
OIL = FEED / 3600
CONVERSION = 1 - (AT("light_cycle_oil_flow") + AT("bottoms_flow")) / FEED
OUTLET, BED, AIR = (AT(q) + 273.15 for q in ("outlet_temperature", "bed_temperature", "air_temperature"))
LIFT = AT("riser_steam") / FEED * STEAM
# The steam of the stripper cools the catalyst on its way to the regenerator.
STRIPPING = AT("stripping_steam") / 3600 * STEAM * (AT("outlet_temperature") - AT("steam_temperature"))


def riser(ratio, bed):
    """Gasoline, gas, coke, outlet temperature and activity times seconds at the plant's conversion."""
    capacity = ratio * CATALYST + LIFT + OIL_VAPOR
    boil = FIRST("vaporization_temperature")
    to_vapor = OIL_LIQUID * (boil - AT("feed_temperature") - 273.15) + FIRST("vaporization_heat")
    foot = (ratio * CATALYST * bed + LIFT * (AT("steam_temperature") + 273.15) + OIL_VAPOR * boil - to_vapor) / capacity

    def over_conversion(x, y):
        k = ratio * A * np.exp(-E / (GAS_CONSTANT * y[3]))
        left = (1 - x) ** 2
        rate = k * [left, left, left, y[0], y[0]]
        made = [rate[0] - rate[3] - rate[4], rate[1] + rate[3], rate[2] + rate[4], -(rate @ HEAT) / capacity, 1.0]
        return np.array(made) / rate[:3].sum()

    run = solve_ivp(over_conversion, (0, CONVERSION), [0, 0, 0, foot, 0], method="DOP853", rtol=1e-10, atol=1e-12)
    if not run.success:
        sys.exit(run.message)
    return run.y[:, -1]


def at_bed(bed):
    """The catalyst that brings the riser's outlet to the plant's, and what the riser makes with it."""
    least = 700 / (CATALYST * (bed - OUTLET))
    ratio = brentq(lambda c: riser(c, bed)[3] - OUTLET, least, 6 * least, xtol=1e-11, rtol=1e-13)
    return ratio, riser(ratio, bed)


def regenerator(bed, ratio, co_to_co2, dry_o2):
    """Heat taken from the regenerator for each kg of oil, and what each kg of coke leaves for it, in kJ."""
    carbon, water = (1 - HYDROGEN) / 0.012011, HYDROGEN / 0.002016  # mol for each kg of coke
    co = carbon * co_to_co2 / (1 + co_to_co2)
    co2 = carbon - co
    nitrogen = 31.998 * (1 / OXYGEN - 1) / 28.014  # mol for each mol of oxygen in the air
    burned = co2 + co / 2 + water / 2
    left = dry_o2 * (carbon + nitrogen * burned) / (1 - dry_o2 * (1 + nitrogen))
    air = burned + left
    released = (1 - HYDROGEN) * (TO_CO2 * co2 + TO_CO * co) / carbon + HYDROGEN * TO_WATER
    flue = {"CO2": co2, "CO": co, "H2O": water, "O2": left, "N2": nitrogen * air}
    warmed = sum(n * warmth(gas, bed) for gas, n in flue.items()) - air * (warmth("O2", AIR) + nitrogen * warmth("N2", AIR))
    taken = ratio * CATALYST * (bed - OUTLET) + (LOSS + STRIPPING) / OIL
    return taken, released + COKE * (OUTLET - 300) - warmed


def rows():
    carried = CARRIED["CO"] / CARRIED["CO2"]
    dry = AT("flue_gas_o2") / 100
    for burn, co_to_co2, oxygen in (("full", FULL_BURN, dry), ("carried", carried, dry), ("carried-no-oxygen", carried, 0.0)):

        def balance(bed):
            ratio, made = at_bed(bed)
            return ratio, made, *regenerator(bed, ratio, co_to_co2, oxygen)

        def too_much(bed):
            _, made, taken, left = balance(bed)
            return made[2] - taken / left

        for row, bed in (("foretold", brentq(too_much, OUTLET + 60, 2000.0, xtol=1e-9)), ("held", BED)):
            ratio, (gasoline, gas, coke, _, seconds), taken, left = balance(bed)
            yield burn, row, co_to_co2, oxygen, bed, ratio, seconds, gasoline, gas, coke, taken / left, OIL * (coke * left - taken)


def score(found):
    first = lambda q: sum(FIGURES[f"cracker/ali-rohani-{p}", q] for p in (1, 2, 3, 4)) / 4
    days = lambda q: [FIGURES[f"cracker/pashikanti-day-{d}", q] for d in range(1, 7)]
    inert = sum(CARRIED[g] * MOLAR[g] for g in CARRIED)
    gases = AT("dry_gas_flow") + AT("sour_gas_flow") + AT("lpg_flow") - inert
    weighed = gases + sum(AT(q) for q in LIQUIDS)
    print(f"plant: {100 * CONVERSION:.2f} wt% converted; {inert:.0f} kg/h of carried flue gas taken out; {weighed:.0f} kg/h weighed, {100 * (1 - weighed / FEED):.2f} wt% missing")
    print("carried over, kmol/h: " + ", ".join(f"{g} {n:.2f}" for g, n in CARRIED.items()) + f"; {100 * CARRIED['CO'] / (CARRIED['CO'] + CARRIED['CO2']):.1f}% of the carbon as CO")
    coke = sum(days("coke")) / 6
    truth = {"bed K": BED, "gasoline": 100 * AT("naphtha_flow") / FEED, "gas": 100 * gases / FEED, "coke": coke}
    rival = {"bed K": first("catalyst_temperature"), "gasoline": first("gasoline"), "coke": first("coke")}
    rival["gas"] = 100 * CONVERSION - rival["gasoline"] - rival["coke"]
    spread = {q: max(abs(v - sum(days(q)) / 6) for v in days(q)) for q in ("gasoline", "coke")}
    print("the six other days: " + ", ".join(f"{q} {sum(days(q)) / 6:.2f}, at most {spread[q]:.2f} off" for q in spread))
    print("plant and rival: " + "; ".join(f"{q} {truth[q]:.2f}, rival {rival[q] - truth[q]:+.2f}" for q in truth))
    for burn, row, _, _, bed, ratio, _, gasoline, gas, made, needed, cooler in found:
        ours = {"bed K": bed, "gasoline": 100 * gasoline, "gas": 100 * gas, "coke": 100 * made}
        print(f"{burn:18}{row:9}" + "; ".join(f"{q} {ours[q]:.2f} ({ours[q] - truth[q]:+.2f})" for q in truth) + f"; catalyst to oil {ratio:.2f}; coke that closes the heat {100 * needed:.2f}, or a cooler of {cooler / 1000:.1f} MW")


if __name__ == "__main__":
    found = list(rows())
    path = PLANT / "cracker_second_reference.tsv"
    if "--score" in sys.argv[1:]:
        score(found)
    elif "--check" in sys.argv[1:]:
        with open(path, encoding="utf-8") as f:
            kept = [line.split("\t") for line in f.read().splitlines()[1:]]
        assert [k[:2] for k in kept] == [list(r[:2]) for r in found]
        worst = greatest(abs(a - float(b)) for new, old in zip(found, kept) for a, b in zip(new[2:], old[2:]))
        print(f"{len(found)} rows, largest difference {worst:.1e}")
        sys.exit(1 if worst > 1e-6 else 0)
    else:
        lines = ["\t".join(COLUMNS)] + ["\t".join([*r[:2], *(f"{v:.9f}" for v in r[2:])]) for r in found]
        path.write_text("\n".join(lines) + "\n")
        print(f"wrote {len(found)} rows")
