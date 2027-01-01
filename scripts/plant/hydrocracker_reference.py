#!/usr/bin/env python3
"""The yields and the hydrogen of Chang's hydrocracker a second time, apart from the Rust (BD-119).

    python3 -I scripts/plant/hydrocracker_reference.py

It counts in moles where the kernel counts in kilograms: every gas becomes kilomoles of carbon and hydrogen, and the hydrogen that goes in is what the products
hold beyond the oil. The lines are those of `crates/forl-archetype/tests/bd_119.rs`.
"""
import csv
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CARBON, HYDROGEN, SULFUR, NITROGEN = 12.011, 1.008, 32.06, 14.007
ALKANES = {"methane": 1, "ethane": 2, "propane": 3, "butane": 4, "pentane": 5}
MOLAR = {"nitrogen": 2 * NITROGEN, "hydrogen_sulfide": 2 * HYDROGEN + SULFUR, "hydrogen": 2 * HYDROGEN}
MOLAR |= {name: n * CARBON + (2 * n + 2) * HYDROGEN for name, n in ALKANES.items()}
# kg/m3, NIST Chemistry WebBook: saturated liquids at 288.71 K. Butane stands for two isomers in equal volumes.
LIQUID = {"hydrogen_sulfide": 798.06, "ethane": 355.92, "propane": 506.68, "butane": (583.62 + 562.27) / 2, "pentane": 630.51}
OILS = ["light_naphtha", "heavy_naphtha", "diesel", "bottom"]
KILOMOLE = 8.314462618 * 288.15 / 101.325


def main():
    with open(ROOT / "tests/fixtures/plant/figures.tsv", encoding="utf-8", newline="") as table:
        rows = csv.DictReader(table, delimiter="\t", quoting=csv.QUOTE_NONE)
        day = {row["quantity"]: float(row["printed"]) for row in rows if row["case"] == "hydrocracker/chang"}
    feed = day["feed"]

    moles = dict.fromkeys(MOLAR, 0.0)
    for gas in ("fuel_gas_1", "fuel_gas_2"):
        mean = sum(day[f"{gas}_{name}"] * molar for name, molar in MOLAR.items()) / 100
        for name in MOLAR:
            moles[name] += day[gas] / mean * day[f"{gas}_{name}"] / 100
    density = sum(day[f"lpg_{name}"] * liquid for name, liquid in LIQUID.items()) / 100
    for name, liquid in LIQUID.items():
        moles[name] += day["lpg"] / density * day[f"lpg_{name}"] / 100 * liquid / MOLAR[name]
    for name in ALKANES:
        print(f"{name}\t{moles[name] * MOLAR[name] / feed * 100:.5f}")

    sulfur = feed * day["feed_sulfur"] / 100 - sum(day[oil] * day[f"{oil}_sulfur"] for oil in OILS) / 100
    nitrogen = feed * day["feed_nitrogen"] / 1e6 - sum(day[oil] * day[f"{oil}_nitrogen"] for oil in OILS) / 100
    print(f"sulfur taken out\t{sulfur / (feed * day['feed_sulfur'] / 100) * 100:.5f}")
    print(f"nitrogen taken out\t{nitrogen / (feed * day['feed_nitrogen'] / 1e6) * 100:.5f}")
    for oil in OILS:
        print(f"{oil}\t{day[oil] / feed * 100:.5f}")

    def atoms(gravity, sulfur):
        """Kilomoles of atoms of hydrogen in a kilogram."""
        return (26 - 15 * gravity) / 100 * (1 - sulfur / 100) / HYDROGEN

    # The oils weigh what the carbon says that the gases leave them.
    oil = day["feed_sulfur"] / 100, day["feed_nitrogen"] / 1e6, atoms(day["feed_gravity"], day["feed_sulfur"])
    carbon = feed * (1 - oil[0] - oil[1] - oil[2] * HYDROGEN) / CARBON - sum(n * moles[name] for name, n in ALKANES.items())
    share = {o: day[o] * (1 - atoms(day[f"{o}_gravity"], day[f"{o}_sulfur"]) * HYDROGEN) for o in OILS}
    grown = carbon * CARBON / sum(share.values())
    held = sum(grown * day[o] * atoms(day[f"{o}_gravity"], day[f"{o}_sulfur"]) for o in OILS)
    held += sum((2 * n + 2) * moles[name] for name, n in ALKANES.items()) + 2 * sulfur / SULFUR + 3 * nitrogen / NITROGEN
    taken = (held - feed * oil[2]) * HYDROGEN / feed * 100
    plant = day["hydrogen_consumption"] * day["feed_volume"] / KILOMOLE * 2 * HYDROGEN / feed * 100
    print(f"hydrogen\t{taken:.3f}\tmeasured {plant:.3f}\t{100 * (taken / plant - 1):+.1f} %")


if __name__ == "__main__":
    main()
