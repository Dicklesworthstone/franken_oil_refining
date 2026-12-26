#!/usr/bin/env python3
"""The gas plant inside FORL's refinery, calculated a second time (RC-33.68).

    python3 scripts/plant/gas_plant_unit_reference.py [--write | --check] [--table FILE]

tests/fixtures/plant/gas_plant_unit_reference.tsv begins with rows of the kind `feed`: what FORL's cracker and coker send to the gas plant in the usual hour.
They are the only numbers here that FORL has calculated, and `cargo test -p forl-flowsheet --test gas_plant_unit` prints them. All other rows are what this
script makes of them: every stage of the four towers, the drum, the products and the heats. `--write` keeps the feeds and writes the rest again, `--check`
compares.

The towers and their loop are those of gas_plant_reference.py, the second calculation of RC-33.67. New here are the oils' boiling curves and the way back
of what the wash oil takes up: it joins the gas in front of the drum.
"""
import csv
import sys
from pathlib import Path

import numpy as np

import gas_plant_reference as ref
from carbon_numbers_reference import true_boiling
from light_column_reference import PLANT, ZERO, constants, table

OILS, COLD = "cracker/pashikanti", 311.0 - ZERO  # °C: how the refinery cools what goes from one unit to the next
WIDTH = (12.0, 24.0)
KINDS = ("feed", "stage", "drum", "product", "heat", "told")
UNITS = {"temperature": "degC", "reflux": "kg/kg"}
SAME = 1e-4  # In the units of the table, of which every flow of a stage is t/h and every heat MW. A product's substances: parts of what comes of them.


def curve(oil, first=None):
    """True boiling points from the measured D-86. Behind 90% they run on as steeply as it does. With `first`, nothing boils below it."""
    d86 = {int(row["quantity"].rsplit("_", 1)[1]): float(row["printed"]) for row in table("figures.tsv")
           if row["case"] == OILS and row["quantity"].startswith(f"{oil}_d86_")}
    d86 = {share: d86[share] for share in ref.SHARES}
    true = true_boiling(d86)
    true[100] = true[90] + d86[100] - d86[90]
    knots = [(share / 100, c) for share, c in true.items()]
    if first is None:
        return knots
    edge = first + WIDTH[0] / 2
    below = float(np.interp(edge, [c for _, c in knots], [v for v, _ in knots]))
    return [(0.0, first - WIDTH[0] / 2), (below, edge), *(knot for knot in knots if knot[1] > edge)]


class Unit(ref.Plant):
    """The plant of RC-33.67 with other feeds, and with the wash oil's gas on its way back."""

    def __init__(self, feeds):
        super().__init__()
        known = {row["quantity"]: row["printed"] for row in table("figures.tsv") if row["case"] == OILS}
        at_20 = lambda oil: ref.hot_density(20.0 + ZERO, float(known[f"{oil}_gravity"]) * ref.WATER_60F)
        isopentane = next(float(row["boils_k"]) for row in table("critical_points.tsv") if row["substance"] == "isopentane") - ZERO
        light = ref.Oil("gasoline", curve("naphtha", isopentane), at_20("naphtha"), WIDTH[0], False)
        heavy = ref.Oil("cycle oil", curve("light_cycle_oil"), at_20("light_cycle_oil"), WIDTH[1], False)
        gas = {}
        for place in ("CRACKER.0", "COKER.1"):
            for name, moles in feeds[place].items():
                gas[name] = gas.get(name, 0.0) + moles
        names = [name for name, moles in gas.items() if moles > 0]
        self.mix, self.wide = ref.Blend(names, light.cuts), ref.Blend(names, light.cuts + heavy.cuts)
        self.many = m = len(names)
        kg, n = self.wide.kg_mol, m + len(light.cuts)
        self.fresh = np.append([gas[name] / 3600 for name in names], np.zeros(n - m))
        self.oil = np.append(np.zeros(m), light.mass * feeds["CRACKER.1"]["gasoline"] / 3600 / kg[m:n])
        self.cycle = np.append(np.zeros(n), heavy.mass * feeds["CRACKER.2"]["cycle oils"] / 3600 / kg[n:])
        # As many kilograms of oil for each one of gas as in China, where the rich oil holds what the gas has lost.
        flow = lambda stream: self.x[f"industrial_{stream}"]
        self.ratio = flow("lean_oil") / (flow("dry_gas") + flow("rich_oil") - flow("lean_oil"))
        listed = {row["substance"] for row in table("hydrocarbons.tsv")}
        atoms = [constants(name)[:2] if name in listed else self.formula(name) for name in names]
        self.light = [i for i, (c, h) in enumerate(atoms) if c in (1, 2) and h > 0]
        self.middle = [i for i, (c, h) in enumerate(atoms) if c in (3, 4) and h > 0]
        self.heavy = [i for i, (c, _) in enumerate(atoms) if c > 4] + list(range(m, n))
        self.gas = self.fresh

    def guess(self):
        return np.concatenate([super().guess(), np.zeros(len(self.fresh))])

    def around(self, z):
        m = len(self.fresh)
        self.gas = self.fresh + z[3 * m:]
        round_ = super().around(z[:3 * m])
        self.lean = self.cycle * (self.ratio * float(self.absorber.v[0] @ self.mix.kg_mol) / float(self.cycle @ self.wide.kg_mol))
        super().wash()
        return np.concatenate([round_, self.reabsorber.l[-1][:m]])

    def wash(self):
        """Every round has washed its gas."""

    def rows(self):
        """Everything that the table holds behind the feeds: (kind, place, quantity, value)."""
        wide, mix, kelvin, pascal = self.wide, self.mix, self.kelvin, self.pascal
        out, m, n = [], self.many, len(self.fresh)
        towers = dict(zip(ref.TOWERS, (self.absorber, self.reabsorber, self.desorber, self.stabilizer)))
        for name, tower in towers.items():
            for i in range(len(tower.t)):
                place = f"{name}.{i + 1}"
                out.append(("stage", place, "temperature", tower.t[i] - ZERO))
                for what, flows in (("liquid", tower.l), ("vapor", tower.v)):
                    out.append(("stage", place, f"{what}_flow", 3.6 * float(flows[i] @ tower.mix.kg_mol)))
        a, r, d, b = towers.values()
        out.append(("drum", "drum", "gas_flow", 3.6 * float(self.up @ mix.kg_mol)))
        out.append(("drum", "drum", "liquid_flow", 3.6 * float(d.feeds[0][2] @ mix.kg_mol)))
        full = lambda moles: np.append(moles, np.zeros(len(self.cycle) - n))
        dry = r.v[0]
        products = {
            "dry gas": (dry, r.t[0], pascal["reabsorber"], False),
            "LPG": (full(self.out["lpg"]), b.t[0], pascal["stabilizer"], True),
            "gasoline": (full(self.out["gasoline"]), kelvin["back"], pascal["stabilizer"], True),
            "cycle oils": (np.append(np.zeros(n), self.cycle[n:] - dry[n:]), COLD + ZERO, pascal["reabsorber"], True),
        }
        for name, (moles, *_) in products.items():
            for i, substance in enumerate(wide.names[:m]):
                out.append(("product", name, substance, 3600 * moles[i]))
            out.append(("product", name, "gasoline", 3600 * float(moles[m:n] @ wide.kg_mol[m:n])))
            out.append(("product", name, "cycle oils", 3600 * float(moles[n:] @ wide.kg_mol[n:])))
        for place, watts in {"desorber reboiler": d.given[-1], "stabilizer reboiler": b.given[-1], "condenser": b.given[0]}.items():
            out.append(("heat", place, "heat", watts / 1e6))
        for i, stage in enumerate(sorted(self.chill), 1):
            out.append(("heat", f"side cooler {i}", "heat", -a.taken[stage] / 1e6))
        # Both gases come as ideal ones and both oils as liquids under 1 bar.
        one = lambda t, p, moles, liquid: moles.sum() * wide.phase([t], [p], moles[None] / moles.sum(), liquid)[1][0]
        came = full(self.fresh)
        heat = -float(came @ (wide.gas_enthalpy(np.array([COLD + ZERO]))[0] - wide.zero))
        heat -= sum(one(COLD + ZERO, 1e5, moles, True) for moles in (full(self.oil), self.cycle))
        heat += sum(one(t, p, moles, liquid) for moles, t, p, liquid in products.values())
        out.append(("heat", "whole plant", "heat", heat / 1e6))
        out.append(("told", "stabilizer", "feed_temperature", self.boils - ZERO))
        out.append(("told", "stabilizer", "reflux", b.w[0]))
        out.append(("told", "gasoline", "goes_round", 3.6 * float(b.x[-1] @ mix.kg_mol) * self.rate))
        out.append(("told", "cycle oils", "washes", 3.6 * float(self.lean @ wide.kg_mol)))
        return [(kind, place, quantity, float(value)) for kind, place, quantity, value in out]


def unit(kind, quantity):
    if kind in ("feed", "product"):
        return "kg/h" if quantity in ("gasoline", "cycle oils") else "mol/h"
    return "MW" if kind == "heat" else "degC" if quantity.endswith("temperature") else UNITS.get(quantity, "t/h")


def main():
    asked, against = sys.argv[1:], PLANT / "gas_plant_unit_reference.tsv"
    if "--table" in asked:
        against = Path(asked[asked.index("--table") + 1])
    with open(against, encoding="utf-8", newline="") as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    feeds = {}
    for row in rows:
        if row["kind"] == "feed":
            assert row["unit"] == unit("feed", row["quantity"]), row
            feeds.setdefault(row["place"], {})[row["quantity"]] = float(row["value"])
    plant = Unit(feeds).run()
    found = plant.rows()
    print(f"{len(plant.wide.names)} substances, {plant.rounds} rounds", file=sys.stderr)
    if "--write" in asked:
        kept = [[row[c] for c in ("kind", "place", "quantity", "unit", "value")] for row in rows if row["kind"] == "feed"]
        new = [[kind, place, quantity, unit(kind, quantity), f"{value:.6f}"] for kind, place, quantity, value in found]
        text = "\n".join("\t".join(row) for row in [["kind", "place", "quantity", "unit", "value"], *kept, *new]) + "\n"
        against.write_text(text, encoding="utf-8")
        return 0
    if "--check" not in asked:
        for kind, place, quantity, value in found:
            print(f"{kind}\t{place}\t{quantity}\t{unit(kind, quantity)}\t{value:.6f}")
        return 0
    there = {(row["kind"], row["place"], row["quantity"]): float(row["value"]) for row in rows if row["kind"] != "feed"}
    assert list(there) == [row[:3] for row in found], "other rows than the table has"
    came = {}
    for flows in feeds.values():
        for name, moles in flows.items():
            came[name] = came.get(name, 0.0) + moles
    apart, worst = 0.0, ""
    for *key, value in found:
        gap = abs(value - there[tuple(key)]) / (came[key[2]] if key[0] == "product" else 1.0)
        if not gap <= apart:
            apart, worst = gap if gap == gap else float("inf"), " at " + " ".join(key)
    print(f"{len(found)} numbers, largest difference {apart:.1e}{worst}")
    return int(apart > SAME)


if __name__ == "__main__":
    sys.exit(main())
