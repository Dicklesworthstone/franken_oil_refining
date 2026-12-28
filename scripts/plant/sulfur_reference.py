#!/usr/bin/env python3
"""Work out a sulfur plant without FORL (RC-60): furnace, boiler, two beds with a heater before and a condenser behind each.

    python3 scripts/plant/sulfur_reference.py --write     write sulfur_reference.tsv: the plant of Ibrahim and others (2023), with dry air
    python3 scripts/plant/sulfur_reference.py [--check]   the same numbers again, compared with that table

`own_gas_reference.py` takes `balanced` from here for the plant of FORL's refinery.

What differs from FORL's way:
- FORL finds the molecules by NASA's own iteration, where moles and potentials go to their places together. Here the moles are never unknowns: for a given
  sum of all moles the potentials of the elements are the top of a concave hill, and a root finder asks for the sum.
- The flame's temperature, the air and the activity of sulfur in the vapor come from Brent's method, where FORL has a root finder of its own.
What is the same: NASA's records of heat and entropy (crates/forl-thermo-bridge/src/sulfur_records.tsv), and what atoms and halves of molecules become when
the flame cools.

What the paper prints stands in figures.tsv. It does not print the condensers' temperature, the second bed's inlet or how pressure falls: they are set here.
"""
import argparse
import csv
import math
import sys
from pathlib import Path

import numpy as np
from scipy.optimize import brentq

ROOT = Path(__file__).resolve().parents[2]
PLANT = ROOT / "tests/fixtures/plant"
PATH = PLANT / "sulfur_reference.tsv"
RECORDS = ROOT / "crates/forl-thermo-bridge/src/sulfur_records.tsv"
R, ZERO, RECORD_PA = 8.314462618, 273.15, 1e5
ELEMENTS = "HSOCN"
WEIGHTS = {"H": 1.008, "S": 32.06, "O": 15.999, "C": 12.011, "N": 14.007}
AIR_O2 = 0.209476
INERT = (1 - AIR_O2) / AIR_O2
SULFUR = [f"S{n}" for n in range(2, 9)]
BED = ["H2S", "SO2", "H2O", "COS", "CS2", "CO2", *SULFUR]
FLAME_K, BED_K = (900.0, 2600.0), 400.0
CLOSE, CLOSE_K = 1e-7, 1e-5


def rows(path):
    with open(path, encoding="utf-8", newline="") as text:
        return list(csv.DictReader(text, delimiter="\t", quoting=csv.QUOTE_NONE))


def records():
    atoms, spans = {}, {}
    for row in rows(RECORDS):
        name = row["name"]
        atoms[name] = np.array([float(row[e]) for e in ELEMENTS])
        numbers = [float(row[key]) for key in ("low", "high", *(f"a{i}" for i in range(1, 8)), "b1", "b2")]
        spans.setdefault(name, []).append(numbers)
    return atoms, spans


ATOMS, SPANS = records()
LIQUID = next(name for name in ATOMS if name not in SULFUR and name.startswith("S(") or name == "liquid")
GASES = [name for name in ATOMS if name != LIQUID]


def heat_of(name, t):
    """J/mol, from the elements at 298.15 K."""
    _, _, a1, a2, a3, a4, a5, a6, a7, b1, _ = next(span for span in SPANS[name] if t <= span[1])
    return R * (-a1 / t + a2 * math.log(t) + t * (a3 + t * (a4 / 2 + t * (a5 / 3 + t * (a6 / 4 + t * a7 / 5)))) + b1)


def free(name, t):
    """The free energy at one bar by R T."""
    _, _, a1, a2, a3, a4, a5, a6, a7, _, b2 = next(span for span in SPANS[name] if t <= span[1])
    entropy = -a1 / (2 * t * t) - a2 / t + a3 * math.log(t) + t * (a4 + t * (a5 / 2 + t * (a6 / 3 + t * a7 / 4))) + b2
    return heat_of(name, t) / (R * t) - entropy


def heat(gas, t):
    return math.fsum(mol * heat_of(name, t) for name, mol in gas.items())


def count(gas):
    return sum((mol * ATOMS[name] for name, mol in gas.items()), np.zeros(len(ELEMENTS)))


def free_sulfur(gas):
    return math.fsum(int(name[1]) * mol for name, mol in gas.items() if name in SULFUR)


class Hill:
    """The gas that `among` become at some temperature and pressure. It remembers the potentials, from which the next search starts."""

    def __init__(self):
        self.last = {}

    def top(self, key, a, b, g, moles):
        """The potentials at which `moles` times each share of the pressure hold the atoms `b`."""
        at = self.last.get(key)
        if at is None:
            at = np.linalg.lstsq(a.T, g - 5.0, rcond=None)[0]
        height = lambda x: b @ x - moles * np.exp(np.minimum(a.T @ x - g, 600.0)).sum()
        now = height(at)
        for _ in range(500):
            shares = np.exp(np.minimum(a.T @ at - g, 600.0))
            slope = b - moles * a @ shares
            step = np.linalg.lstsq(moles * (a * shares) @ a.T, slope, rcond=None)[0]
            part = min(1.0, 20.0 / max(np.abs(step).max(), 1e-300))
            while part > 1e-12 and not (higher := height(at + part * step)) >= now - 1e-13 * abs(now):
                part /= 2
            at, now = at + part * step, higher
            if np.abs(part * step).max() < 1e-12 * max(1.0, np.abs(at).max()):
                self.last[key] = at
                return at, np.exp(a.T @ at - g)
        raise RuntimeError("the hill has no top")

    def gas(self, among, gas, t, pascal):
        """What `gas` becomes when the molecules of `among` may turn into each other. All others only thin them."""
        idle = {name: mol for name, mol in gas.items() if name not in among and mol}
        atoms = count({name: mol for name, mol in gas.items() if name in among})
        size = atoms.sum()
        there = atoms > 0
        names = [name for name in among if not ATOMS[name][~there].any()]
        a = np.array([ATOMS[name][there] for name in names]).T
        g = np.array([free(name, t) for name in names]) + math.log(pascal / RECORD_PA)
        b, rest = atoms[there] / size, math.fsum(idle.values()) / size
        key = (tuple(names), there.tobytes())

        def spare(moles):
            return moles - rest - moles * self.top(key, a, b, g, moles)[1].sum()

        moles = brentq(spare, rest + 0.1, rest + 1.0, xtol=1e-15, rtol=1e-14)
        shares = self.top(key, a, b, g, moles)[1]
        return idle | {name: float(moles * size * share) for name, share in zip(names, shares)}

    def flame(self, among, gas, joules, pascal, inside):
        t = brentq(lambda t: heat(self.gas(among, gas, t, pascal), t) - joules, *inside, xtol=1e-10, rtol=1e-14)
        return t, self.gas(among, gas, t, pascal)


def over_liquid(t):
    return {name: RECORD_PA * math.exp(int(name[1]) * free(LIQUID, t) - free(name, t)) for name in SULFUR}


def condensed(gas, t, pascal):
    """The gas at another temperature, where only sulfur's own molecules follow each other, and the atoms that turn liquid."""
    full, wanted = over_liquid(t), free_sulfur(gas)
    others = {name: mol for name, mol in gas.items() if name not in SULFUR}
    carries = math.fsum(others.values())

    def held(level):
        each = {name: p * level ** int(name[1]) for name, p in full.items()}
        behind = pascal - math.fsum(each.values())
        return {name: carries * p / behind for name, p in each.items()} if behind > 0 else None

    most = held(1.0)
    if most is not None and free_sulfur(most) <= wanted:
        return others | most, wanted - free_sulfur(most)
    # Where sulfur alone would fill the pipe, no gas has room.
    top = 1.0 if most is not None else brentq(lambda level: math.fsum(p * level ** int(n[1]) for n, p in full.items()) - pascal, 0.0, 1.0) * (1 - 1e-12)
    level = brentq(lambda level: free_sulfur(held(level)) / wanted - 1, 0.0, top, xtol=1e-16, rtol=1e-14)
    return others | held(level), 0.0


def cooled_down(flame):
    """SH, SO, S, H and OH end as hydrogen sulfide, sulfur dioxide, sulfur, hydrogen and water's oxygen on sulfur."""
    gas = dict(flame)
    sh, so, s, h, oh = (gas.pop(name, 0.0) for name in ("SH", "SO", "S", "H", "OH"))
    gas["H2S"] += sh / 2
    gas["SO2"] += (so + oh) / 2
    gas["H2"] += (h + oh) / 2
    gas["S2"] += (sh + so - oh) / 4 + s / 2
    return gas


def train(hill, fresh, joules, beds_k, condenser_k, pascal):
    """All numbers of the train, by place and quantity, and the gas behind it."""
    furnace_k, flame = hill.flame(GASES, fresh, joules, pascal[0], FLAME_K)
    found = {("furnace", "temperature"): furnace_k}
    gas, comes = cooled_down(flame), heat(flame, furnace_k)
    brought = count(fresh)[1]
    found["furnace", "made"] = free_sulfur(gas) / brought
    made = 0.0
    for i in range(3):
        if i:
            before, behind = pascal[2 * i], pascal[2 * i + 1]
            cold = heat(gas, condenser_k)
            gas, wet = condensed(gas, beds_k[i - 1], before)
            assert wet == 0.0, f"sulfur would wet bed {i}"
            comes = heat(gas, beds_k[i - 1])
            found[f"heater.{i}", "heat"] = comes - cold
            t, gas = hill.flame(BED, gas, comes, before, (beds_k[i - 1], beds_k[i - 1] + BED_K))
            found[f"bed.{i}", "outlet_temperature"] = t
        gas, liquid = condensed(gas, condenser_k, pascal[2 * i + 1])
        made += liquid
        found[f"condenser.{i + 1}", "atoms"] = liquid
        found[f"condenser.{i + 1}", "heat"] = comes - heat(gas, condenser_k) - liquid * heat_of(LIQUID, condenser_k)
    found["train", "recovered"] = made / brought
    return found, gas


def balanced(acid, acid_j, air_j, beds_k, condenser_k, pascal, hill=None):
    """The train whose tail gas holds two hydrogen sulfide for each sulfur dioxide. `air_j`: J with each mole of oxygen and its nitrogen."""
    hill = hill or Hill()

    def run(oxygen):
        fresh = {name: acid.get(name, 0.0) for name in GASES}
        fresh["O2"] += oxygen
        fresh["N2"] += oxygen * INERT
        return train(hill, fresh, acid_j + oxygen * air_j, beds_k, condenser_k, pascal)

    h, s, o, c, _ = count(acid)
    needs = c + s + h / 4 - o / 2 - acid["H2S"]
    oxygen = brentq(lambda x: 2 * (tail := run(x)[1])["SO2"] / tail["H2S"] - 1, 0.7 * needs, 1.15 * needs, xtol=1e-12 * needs, rtol=1e-14)
    found, tail = run(oxygen)
    return found | {("train", "oxygen"): oxygen}, tail


# ---------------------------------------------------------------------------------------------------------------------------
# The plant in the Middle East
# ---------------------------------------------------------------------------------------------------------------------------
def figures(case):
    return {row["quantity"]: float(row["printed"].replace(",", "")) for row in rows(PLANT / "figures.tsv") if row["case"] == case}


def work_out():
    said = figures("sulfur-plant/industrial")
    acid, acid_j = {}, 0.0
    for feed in ("acid_gas", "stripper_gas"):
        shares = {name: said[f"{feed}_{name.lower()}"] for name in GASES if f"{feed}_{name.lower()}" in said}
        gram = math.fsum(x * sum(n * WEIGHTS[e] for e, n in zip(ELEMENTS, ATOMS[name])) for name, x in shares.items())
        gas = {name: said[feed] * 1e3 / gram * x for name, x in shares.items()}
        acid_j += heat(gas, said[f"{feed}_temperature"] + ZERO)
        acid = {name: acid.get(name, 0.0) + gas.get(name, 0.0) for name in GASES}
    air_k = said["air_temperature"] + ZERO
    came = {("acid", name): mol for name, mol in acid.items() if mol} | {("acid", "heat"): acid_j}
    came["air", "heat"] = heat_of("O2", air_k) + INERT * heat_of("N2", air_k)
    beds_k = (said["first_reactor_inlet"] + ZERO, 483.15)  # the second is set here
    came |= {(f"bed.{i}", "inlet_temperature"): t for i, t in enumerate(beds_k, 1)}
    came["condenser", "temperature"] = 433.15  # set here
    # The furnace at the feed's 1.75 bar less 0.1, then what is lost on the way: set here.
    feed = 101325 + said["acid_gas_pressure"] * 98066.5
    pascal = [feed - 1e4 - 1e5 * lost for lost in (0.0, 0.07, 0.10, 0.14, 0.17, 0.21)]
    came |= {("train", f"pressure.{i}"): p for i, p in enumerate(pascal, 1)}
    found, tail = balanced(acid, acid_j, came["air", "heat"], beds_k, 433.15, pascal)
    return came, found | {("tail", name): mol for name, mol in tail.items()}


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--table", type=Path, default=PATH, help="another table to check")
    asked = parser.parse_args()
    came, found = work_out()
    lines = [("role", "place", "quantity", "value")]
    lines += [("came", *name, repr(float(value))) for name, value in came.items()]
    lines += [("found", *name, f"{value:.12g}") for name, value in found.items()]
    if asked.write:
        PATH.write_text("".join("\t".join(line) + "\n" for line in lines), encoding="utf-8")
    kept = {(row["role"], row["place"], row["quantity"]): float(row["value"]) for row in rows(asked.table)}
    mine = {tuple(line[:3]): float(line[3]) for line in lines[1:]}
    if kept.keys() != mine.keys():
        print("not the same numbers:", *sorted(kept.keys() ^ mine.keys())[:5])
        return 1
    warm = {name: abs(mine[name] - kept[name]) for name in kept if "temperature" in name[2]}
    # Traces below a billionth of the tail gas count as nothing.
    small = 1e-9 * math.fsum(value for name, value in kept.items() if name[1] == "tail")
    share = {name: abs(mine[name] - kept[name]) / max(abs(kept[name]), small) for name in kept if name not in warm}
    print(f"{len(kept)} numbers, at most {max(share.values()):.1e} of a number and {max(warm.values()):.1e} K from the table's")
    print(f"furnace {found['furnace', 'temperature'] - ZERO:.1f} °C, first bed {found['bed.1', 'outlet_temperature'] - ZERO:.1f} °C, "
          f"second {found['bed.2', 'outlet_temperature'] - ZERO:.1f} °C, {100 * found['train', 'recovered']:.2f}% of the sulfur liquid")
    good = all(gap <= CLOSE for gap in share.values()) and all(gap <= CLOSE_K for gap in warm.values())
    return int(not good)


if __name__ == "__main__":
    sys.exit(main())
