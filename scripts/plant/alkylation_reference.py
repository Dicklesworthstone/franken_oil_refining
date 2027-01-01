#!/usr/bin/env python3
"""The isobutane, the alkylate and the heat of an alkylation a second time, apart from the Rust (BD-119).

    python3 -I scripts/plant/alkylation_reference.py

It knows neither FORL's layout nor its heat records: only the printed balance, atoms, and heats of formation at 298.15 K. The lines are those of
`crates/forl-archetype/tests/bd_119_alkylation.rs`.
"""
import csv
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CARBON, HYDROGEN = 12.011, 1.008
SATURATES = ["propane", "isobutane", "butane", "pentanes"]


def molar(carbon, hydrogen):
    return carbon * CARBON + hydrogen * HYDROGEN


def figures(case):
    with open(ROOT / "tests/fixtures/plant/figures.tsv", encoding="utf-8", newline="") as table:
        rows = csv.DictReader(table, delimiter="\t", quoting=csv.QUOTE_NONE)
        return {row["quantity"]: float(row["printed"]) for row in rows if row["case"] == case}


def main():
    of = figures("alkylation/phillips")
    out = {s: sum(of.get(f"{stream}_{s}", 0.0) for stream in ("propane_yield", "butane_yield", "alkylate_yield")) for s in SATURATES}
    came = {s: of[f"olefins_{s}"] + of[f"butanes_{s}"] for s in SATURATES}
    isobutane, alkylate = came["isobutane"] - out["isobutane"], of["alkylate_yield_alkylate"]

    # Kilomoles, with the printed parts as tons.
    propylene, butenes = of["olefins_propylene"] / molar(3, 6) * 1e3, of["olefins_butenes"] / molar(4, 8) * 1e3
    propane = (out["propane"] - came["propane"]) / molar(3, 8) * 1e3
    takes = (propylene + butenes + propane) * molar(4, 10) / 1e3
    makes = ((propylene - propane) * molar(7, 16) + (butenes + propane) * molar(8, 18)) / 1e3
    print(f"propylene that becomes propane\t{propane / propylene * 100:.2f} %")
    print(f"isobutane\t{takes:.2f}\tprinted {isobutane:.2f}\t{100 * (takes / isobutane - 1):+.2f} %")
    print(f"alkylate\t{makes:.2f}\tprinted {alkylate:.2f}\t{100 * (makes / alkylate - 1):+.2f} %")
    olefins = of["olefins_propylene"] + of["olefins_butenes"]
    print(f"for 100 kg of olefins\t{makes / olefins * 100:.1f} kg of alkylate\t{takes / olefins * 100:.1f} kg of isobutane")

    # What the alkylate holds if the printed weights are right: not told to the unit, and no molecule is assumed.
    hydrogen = olefins * 2 * HYDROGEN / molar(1, 2) + isobutane * 10 * HYDROGEN / molar(4, 10) - propane / 1e3 * 8 * HYDROGEN
    share = hydrogen / (alkylate + of["acid_oils"]) * 100
    print(f"hydrogen in the alkylate by the printed weights\t{share:.2f} wt%\tan octane has {1800 * HYDROGEN / molar(8, 18):.2f}")

    # kJ/mol, gases at 298.15 K, from the head of each record in NASA's thermo.inp.
    heat = {"propylene": 20.0, "isobutane": -134.99, "propane": -104.68, "methylhexane": -194.6, "isooctane": -224.01}
    butene = (-17.1 - 7.4 - 11.0) / 3
    joined = heat["isooctane"] - heat["isobutane"] - butene
    heptane = heat["methylhexane"] - heat["isobutane"] - heat["propylene"]
    twice = heat["propane"] + heat["isooctane"] - heat["propylene"] - 2 * heat["isobutane"]
    mean = (butenes * joined + (propylene - propane) * heptane + propane * twice) / (butenes + propylene)
    print(f"heat\t{mean:.2f} kJ for a mole of olefin (butenes {joined:.1f}, propylene {heptane:.1f}, to propane {twice:.1f})")


if __name__ == "__main__":
    main()
