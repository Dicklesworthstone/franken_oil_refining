#!/usr/bin/env python3
"""The second calculation of a gas plant (RC-33.67): drum, absorber with side coolers, reabsorber, desorber, stabilizer, and gasoline that goes round.

    python3 scripts/plant/gas_plant_reference.py [--write | --check | --score] [--table FILE] [NAME ...]

It foretells the plant of Sun, Yu, Yin and others (Processes 11 (2023) 2140) from its tables of feeds and specifications. The first form of this script gave
the forecast that two outside authorities stamped before the plant's temperatures and products were opened. Without an option it prints the forecast's numbers.

`--write` writes gas_plant_reference.tsv: the forecast, the rival without a column, and the same plant with one choice made otherwise in each column. `--check`
calculates that table again and compares, and with it the ideal gases' heats in gases.tsv; with NAMEs only those columns. `--table` compares with a copy. `--score` sets each column against the plant by the bead's rule.

Equation of state, columns and the constants of 40 hydrocarbons come from light_column_reference.py and staged_reference.py. Everything else is written here.
"""
import csv
import math
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np

from light_column_reference import PLANT, STANDARD, ZERO, Mixture, constants, table
from staged_reference import Tower

CASE, ATMOSPHERE, R = "gas-plant/sun-2023", 101325.0, 8.31446261815324
MOLAR = {"carbon": 12.011, "hydrogen": 1.008, "sulfur": 32.06, "nitrogen": 14.007, "oxygen": 15.999}  # g/mol
WATER_60F = 999.019  # kg/m³, as crude::cuts::WATER_KG_M3 in FORL
LB_FT3 = 0.45359237 / 0.028316846592
HEAT_GRAVITIES = (0.64, 1.0)  # The oils of the Bureau's comparison, its Table 11. FORL gives a cut outside the heat of the nearer end.
SHARES = (0, 10, 30, 50, 70, 90, 100)  # points of the boiling curves
TOWERS = ("absorber", "reabsorber", "desorber", "stabilizer")
PRODUCTS = ("dry_gas", "lpg", "gasoline", "rich_oil")
FEEDS = ("rich_gas", "naphtha", "lean_oil")
SAME = 1e-4  # The table has six decimals. Another processor may end a loop a little elsewhere: a flow in t/h, a temperature in K, a heat in MW.
# One choice made otherwise in each: what the rule names as told and not judged.
WAYS = {
    "forecast": {}, "drum_35": {"drum_c": 35.0}, "drum_45": {"drum_c": 45.0}, "cuts_6": {"width": 6.0}, "gauge": {"gauge": ATMOSPHERE}, "no_coolers": {"chill": False},
    "lean_oil_of_table_2": {"lean": "lean_oil_flow"}, "riazi": {"riazi": True}, "by_mass": {"by_mass": True}, "all_pairs": {"all_pairs": True},
}


def printed():
    out = {}
    for row in table("figures.tsv"):
        if row["case"] == CASE:
            out[row["quantity"]] = float(row["printed"].replace(",", ""))
    return out


def lee_kesler(t, s):
    """Critical temperature in K and pressure in Pa of an oil cut: Lee and Kesler 1976, as Fuels 6 (2025) 36 prints them."""
    kelvin = 189.8 + 450.6 * s + (0.4244 + 0.1174 * s) * t + (0.1441 - 1.0069 * s) * 1e5 / t
    ln_bar = (5.689 - 0.0566 / s - (0.43639 + 4.1216 / s + 0.21343 / s ** 2) * 1e-3 * t + (0.47579 + 1.182 / s + 0.15302 / s ** 2) * 1e-6 * t ** 2
              - (2.4505 + 9.9099 / s ** 2) * 1e-10 * t ** 3)
    return kelvin, math.exp(ln_bar) * 1e5


def riazi(t, s):
    """The same by Riazi and Daubert 1980, from the same paper."""
    return 19.06232 * t ** 0.58848 * s ** 0.3596, 5.53027e7 * t ** -2.3125 * s ** 2.3201 * 1e5


def molar_mass(boils, s):
    """kg/mol: Processes 11 (2023) 426, equation 9."""
    return 1e-3 * 42.965 * math.exp(2.097e-4 * boils - 7.78712 * s + 2.08476e-3 * boils * s) * boils ** 1.26007 * s ** 4.98308


def hot_density(kelvin, kg_m3):
    """kg/m³ at a temperature from kg/m³ at 60 °F: RSC Advances 10 (2020) 33911, equation 41."""
    cold, warmer = kg_m3 / LB_FT3, 1.8 * kelvin - 520.0
    return LB_FT3 * (cold - (0.0133 + 152.4 * cold ** -2.45) * warmer + (8.1e-6 - 0.0622 * 10 ** (-0.764 * cold)) * warmer ** 2)


def bisect(f, low, high, turns=100):
    """Where a rising function passes zero."""
    for _ in range(turns):
        middle = (low + high) / 2
        low, high = (middle, high) if f(middle) < 0 else (low, middle)
    return (low + high) / 2


def acentric(kelvin, pascal, boils):
    """The one with which the equation of state boils at the cut's own boiling point under one atmosphere."""
    def above(w):
        m = 0.37464 + 1.54226 * w - 0.26992 * w * w
        a = 0.45724 * (R * kelvin) ** 2 / pascal * (1 + m * (1 - math.sqrt(boils / kelvin))) ** 2
        b = 0.07780 * R * kelvin / pascal
        A, B = a * ATMOSPHERE / (R * boils) ** 2, b * ATMOSPHERE / (R * boils)
        z = np.roots([1, B - 1, A - 3 * B * B - 2 * B, -(A * B - B * B - B ** 3)])
        z = np.sort(z[abs(z.imag) < 1e-9].real)
        z = z[z > B]
        f = lambda q: q - 1 - math.log(q - B) - A / (2 * math.sqrt(2) * B) * math.log((q + (1 + math.sqrt(2)) * B) / (q + (1 - math.sqrt(2)) * B))
        # The liquid's fugacity is the greater one as long as the vapor pressure is above one atmosphere.
        return -1.0 if len(z) < 2 or f(z[0]) > f(z[-1]) else 1.0
    return bisect(above, 0.0, 1.5, 60)


class Oil:
    """An oil with a boiling curve, (part that boils below, °C), and a density at 20 °C, in cuts of about `width` K. Each cut boils in its middle, and one
    Watson factor for all makes their volumes and masses add up to the oil's own."""

    def __init__(self, label, curve, kg_m3, width, by_mass):
        s = bisect(lambda at_60: hot_density(20.0 + ZERO, at_60) - kg_m3, 400.0, 1200.0) / WATER_60F
        first, last = curve[0][1], curve[-1][1]
        edges = np.linspace(first, last, max(1, round((last - first) / width)) + 1)
        parts = np.diff(np.interp(edges, [c for _, c in curve], [v for v, _ in curve]))
        boils = (edges[1:] + edges[:-1]) / 2 + ZERO
        roots = np.cbrt(1.8 * boils)
        self.watson = float(parts @ roots) / s
        gravity = roots / self.watson
        self.mass = parts if by_mass else parts * gravity / (parts @ gravity)
        self.cuts = [(f"{label} {t - ZERO:.0f}", t, g) for t, g in zip(boils.tolist(), gravity.tolist())]


class Blend(Mixture):
    """Named substances and cuts of oils in one equation. Pairs with a gas that is no hydrocarbon have ChemSep's interaction coefficients, all others none."""

    def __init__(self, names, cuts=(), critical=lee_kesler, all_pairs=False):
        gases = {row["substance"]: row for row in table("gases.tsv")}
        self.names, kg, crit, ideal, inert = [*names, *(c[0] for c in cuts)], [], [], [], []
        for name in names:
            if name in gases:
                row = gases[name]
                atoms = {element: int(row[element]) for element in MOLAR}
                kg.append(sum(MOLAR[e] * n for e, n in atoms.items()) * 1e-3)
                crit.append([float(row[c]) for c in ("critical_k", "critical_pa", "acentric")])
                ideal.append([float(row[f"a{i}"]) for i in range(8)])
                inert.append(atoms["carbon"] == 0 or atoms["hydrogen"] == 0)
            else:
                carbon, hydrogen, known, heat, *_ = constants(name)
                kg.append((carbon * MOLAR["carbon"] + hydrogen * MOLAR["hydrogen"]) * 1e-3)
                crit.append(known)
                ideal.append(heat)
                inert.append(carbon == 0)
        for _, boils, s in cuts:
            kelvin, pascal = critical(boils, s)
            kg.append(molar_mass(boils, s))
            crit.append((kelvin, pascal, acentric(kelvin, pascal, boils)))
            ideal.append([0.0] * 8)
            inert.append(False)
        self.kg_mol, (self.tc, self.pc, self.w) = np.array(kg), np.array(crit).T
        self.k = 0.37464 + 1.54226 * self.w - 0.26992 * self.w ** 2
        self.a0 = 0.45724 * (R * self.tc) ** 2 / self.pc
        self.b = 0.07780 * R * self.tc / self.pc
        self.gas, self.cuts, self.named = np.array(ideal[:len(names)]).T, list(cuts), len(names)
        self.pairs = np.zeros((len(kg),) * 2)
        place = {name: i for i, name in enumerate(names)}
        for row in table("interactions.tsv"):
            if row["first"] in place and row["second"] in place:
                i, j = place[row["first"]], place[row["second"]]
                if all_pairs or inert[i] or inert[j]:
                    self.pairs[i, j] = self.pairs[j, i] = float(row["coefficient"])
        self.zero = self.gas_enthalpy(np.array([STANDARD]))[0]

    def gas_enthalpy(self, t):
        """J/mol. The vapor of a cut by National Bureau of Standards Miscellaneous Publication 97, equations 5 and 6."""
        t = np.asarray(t, float)
        with np.errstate(divide="ignore", invalid="ignore"):
            named = super().gas_enthalpy(t)
        f = (t - ZERO) * 1.8 + 32
        within = [min(max(s, HEAT_GRAVITIES[0]), HEAT_GRAVITIES[1]) for *_, s in self.cuts]
        vapor = [2326 * kg * ((0.388 * (f - 32) + 0.000225 * (f * f - 1024)) / math.sqrt(s) + (110.9 - 0.09 * f) / s)
                 for s, kg in zip(within, self.kg_mol[self.named:])]
        return np.concatenate([named, np.array(vapor).T], axis=1) if vapor else named

    def joules(self, kelvin, pascal, moles):
        """W that a stream brings, with the phases that it has at a temperature and pressure."""
        share, x, y = self.flash(kelvin, pascal, moles / moles.sum())
        one = lambda c, liquid: self.phase([kelvin], [pascal], c[None], liquid)[1][0]
        return moles.sum() * ((1 - share) * (one(x, True) if share < 1 else 0.0) + share * (one(y, False) if share > 0 else 0.0))


class Plant:
    """The four towers and the drum, for one way to fill what the paper leaves open."""

    def __init__(self, drum_c=40.0, width=12.0, gauge=0.0, chill=True, lean="industrial_lean_oil", riazi=False, by_mass=False, all_pairs=False):
        x = self.x = printed()
        law = globals()["riazi"] if riazi else lee_kesler
        gases = {q.removeprefix("rich_gas_"): v for q, v in x.items() if q.startswith("rich_gas_")}
        curve = lambda oil: [(share / 100, x[f"{oil}_tbp_{share}"]) for share in SHARES]
        light, heavy = (Oil(name, curve(oil), x[f"{oil}_density"], width, by_mass) for name, oil in (("gasoline", "naphtha"), ("lean oil", "lean_oil")))
        self.mix, self.wide = Blend(list(gases), light.cuts, law, all_pairs), Blend(list(gases), light.cuts + heavy.cuts, law, all_pairs)
        self.many, m, kg = len(gases), len(gases), self.wide.kg_mol
        t_h = lambda q: x[q] / (3600.0 if q == "lean_oil_flow" else 1.0) / (1.0 if q == "lean_oil_flow" else 3.6)
        moles = np.array(list(gases.values()))
        none = np.zeros(len(light.cuts))
        self.gas = np.append(moles * t_h("industrial_rich_gas") / (moles @ kg[:m]), none)
        self.oil = np.append(np.zeros(m), light.mass * t_h("industrial_naphtha") / kg[m:m + len(none)])
        self.lean = np.append(np.zeros(m + len(none)), heavy.mass * t_h(lean) / kg[m + len(none):])
        self.lean_kg = t_h(lean)
        self.pascal = {tower: 1e6 * x[f"{tower}_pressure"] + gauge for tower in TOWERS}
        self.kelvin = {"drum": drum_c + ZERO, "naphtha": x["naphtha_temperature"] + ZERO, "back": x["stabilized_gasoline_cooled"] + ZERO, "lean": x["lean_oil_temperature"] + ZERO}
        self.stages = {tower: int(x[f"{tower}_stages"]) for tower in TOWERS}
        # Not printed: the side coolers stand after one and two thirds of the stages and bring the liquid to the temperature of the cooled gasoline.
        n = self.stages["absorber"]
        self.chill = {row: self.kelvin["back"] for row in (n // 3, 2 * n // 3 - 1)} if chill else {}
        atoms = [(constants(g)[:2] if g in {r["substance"] for r in table("hydrocarbons.tsv")} else self.formula(g)) for g in gases]
        self.light = [i for i, (c, h) in enumerate(atoms) if c in (1, 2) and h > 0]
        self.middle = [i for i, (c, h) in enumerate(atoms) if c in (3, 4) and h > 0]
        self.heavy = [i for i, (c, _) in enumerate(atoms) if c > 4] + list(range(m, len(self.mix.names)))
        self.sharp = [i for i in range(m) if i not in self.middle and i not in self.heavy]
        self.last = {}

    @staticmethod
    def formula(name):
        row = next(r for r in table("gases.tsv") if r["substance"] == name)
        return int(row["carbon"]), int(row["hydrogen"])

    def settle(self, name, tower, t, v, w=None):
        """From the last round's answer if there is one, else from a guess."""
        try:
            if name not in self.last:
                raise ArithmeticError
            tower.run(*self.last[name], within=1e-9)
        except ArithmeticError:
            tower.run(t, v, w=w, within=1e-9)
        self.last[name] = tower.t, np.maximum(tower.v.sum(1), 1e-9), tower.x, tower.y, tower.w
        return tower

    def around(self, z):
        """One round: what leaves the absorber below, the desorber above, and what goes back as gasoline."""
        mix, x, k, m = self.mix, self.x, self.kelvin, len(self.gas)
        part = lambda q: x[q] / 100
        none, (bottoms, desorbed, back) = np.zeros(m), (z[:m], z[m:2 * m], z[2 * m:])
        self.meets = self.gas + bottoms + desorbed
        all_ = self.meets.sum()
        share, liquid, vapor = mix.flash(k["drum"], self.pascal["absorber"], self.meets / all_)
        self.up, down = share * all_ * vapor, (1 - share) * all_ * liquid

        n, p = self.stages["absorber"], self.pascal["absorber"]
        wash = back / back.sum() * self.oil.sum()
        feeds = [(0, none, wash, mix.joules(k["back"], p, wash)), (int(x["absorber_feed_stage_naphtha"]) - 1, none, self.oil, mix.joules(k["naphtha"], p, self.oil)),
                 (n - 1, self.up, none, mix.joules(k["drum"], p, self.up))]
        tower = Tower(mix, np.full(n, p), feeds, chill=self.chill, free=[(("feed", 0), ("in vapor", self.middle, part("absorber_middle_limit")))])
        self.absorber = a = self.settle("absorber", tower, np.full(n, k["naphtha"] + 8), np.linspace(0.7, 0.95, n) * self.up.sum(), [0.6])

        n, p = self.stages["desorber"], self.pascal["desorber"]
        tower = Tower(mix, np.full(n, p), [(0, none, down, mix.joules(k["drum"], self.pascal["absorber"], down))], close=("in bottoms", self.light, part("desorber_light_limit")))
        self.desorber = d = self.settle("desorber", tower, k["drum"] + np.linspace(10, 85, n), np.full(n, 0.4 * down.sum()))

        n, p, feed = self.stages["stabilizer"], self.pascal["stabilizer"], d.l[-1]
        self.boils = mix.boil(p, feed, 390.0)[0]
        joules = mix.phase([self.boils], [p], feed[None] / feed.sum(), True)[1][0] * feed.sum()
        tower = Tower(mix, np.full(n, p), [(int(x["stabilizer_feed_stage"]) - 1, none, feed, joules)], cold={"boiling": True},
                      close=("in bottoms", self.middle, part("stabilizer_middle_limit")), free=[(("reflux",), ("in drawn", self.heavy, part("stabilizer_heavy_limit")))])
        guess = np.append(318.0, np.linspace(335.0, 445.0, n - 1)), np.append(1e-3, np.full(n - 1, 3 * (feed.sum() - feed[self.heavy].sum())))
        self.stabilizer = b = self.settle("stabilizer", tower, *guess, [2.0])
        self.rate = a.w[0] * self.oil.sum()
        return np.concatenate([a.l[-1], d.v[0], b.x[-1] * self.rate])

    def guess(self):
        return np.concatenate([1.7 * self.oil + 0.4 * self.gas, 0.3 * self.gas, 0.6 * self.oil + 1e-3 * self.gas])

    def run(self):
        """Plain rounds while the flows are far off, then Anderson's mixing. After it, the reabsorber."""
        z = self.guess() + 1e-12
        points, moves = [], []
        for self.rounds in range(1, 121):
            to = self.around(z) + 1e-12
            move = to - z
            size = np.abs(move).max() / (self.gas.sum() + self.oil.sum())
            if size < 1e-9:
                break
            if size > 0.02:
                z = to
                continue
            points.append(z)
            moves.append(move)
            step = to
            if len(moves) > 1:
                changed = np.array([moves[-1] - q for q in moves[-6:-1]]).T
                went = np.array([points[-1] - q for q in points[-6:-1]]).T
                step = to - (went + changed) @ np.linalg.lstsq(changed, move, rcond=1e-10)[0]
            z = np.clip(step, 0.5 * to, 2.0 * to)
        else:
            raise ArithmeticError("the plant did not settle")
        b = self.stabilizer
        self.out = {"gas": self.absorber.v[0], "lpg": b.drawn, "gasoline": b.l[-1] - b.x[-1] * self.rate}
        self.wash()
        return self

    def wash(self):
        gas = np.append(self.absorber.v[0], np.zeros(len(self.lean) - len(self.gas)))
        n, p, k = self.stages["reabsorber"], self.pascal["reabsorber"], self.kelvin["lean"]
        none = np.zeros(len(gas))
        feeds = [(0, none, self.lean, self.wide.joules(k, p, self.lean)), (n - 1, gas, none, self.wide.joules(self.absorber.t[0], self.pascal["absorber"], gas))]
        self.reabsorber = self.settle("reabsorber", Tower(self.wide, np.full(n, p), feeds), np.full(n, k + 5), np.linspace(0.8, 1.0, n) * gas.sum())

    def numbers(self):
        """Eight temperatures in °C, four products in t/h, and what is told beside them."""
        a, r, d, b, mix, wide = self.absorber, self.reabsorber, self.desorber, self.stabilizer, self.mix, self.wide
        t_h = lambda moles, m: 3.6 * float(moles @ m.kg_mol)
        out = {}
        for name, tower in zip(TOWERS, (a, r, d, b)):
            out[f"{name}_top"], out[f"{name}_bottom"] = tower.t[int(name == "stabilizer")] - ZERO, tower.t[-1] - ZERO
        out |= {"dry_gas": t_h(r.v[0], wide), "lpg": t_h(self.out["lpg"], mix), "gasoline": t_h(self.out["gasoline"], mix), "rich_oil": t_h(r.l[-1], wide)}
        dry, lpg = r.v[0], self.out["lpg"]
        six = [i for i in range(self.many) if i in self.middle or i in self.heavy]
        out |= {"gasoline_that_goes_round": t_h(b.x[-1] * self.rate, mix), "reflux_ratio": b.w[0], "desorber_reboiler": d.given[-1] / 1e6, "stabilizer_reboiler": b.given[-1] / 1e6,
                "stabilizer_condenser": -b.given[0] / 1e6, "stabilizer_condenser_temperature": b.t[0] - ZERO, "stabilizer_feed_temperature": self.boils - ZERO,
                "middle_and_heavy_in_dry_gas": 100 * dry[six].sum() / dry.sum(), "light_in_lpg": 100 * lpg[self.light].sum() / lpg.sum()}
        for i, row in enumerate(sorted(self.chill), 1):
            out[f"side_cooler_{i}"] = a.taken[row] / 1e6
        return {q: float(v) for q, v in out.items()}

    def rival(self):
        """The rule's towers without a column, and the sharp cut."""
        mix, k, feed = self.mix, {n: v - ZERO for n, v in self.kelvin.items()}, self.gas + self.oil
        take = lambda which: np.where(np.isin(np.arange(len(feed)), which), feed, 0.0)
        lpg, gasoline, gas = take(self.middle), take(self.heavy), take(self.sharp)
        washes = max(k["back"], k["naphtha"])
        boils = lambda moles, tower, dew=False: mix.boil(self.pascal[tower], moles + 1e-12, 390.0, dew)[0] - ZERO
        t_h = lambda moles: 3.6 * float(moles @ mix.kg_mol)
        return {"absorber_top": washes, "absorber_bottom": k["drum"], "reabsorber_top": k["lean"], "reabsorber_bottom": washes, "desorber_top": k["drum"],
                "desorber_bottom": boils(lpg + gasoline, "desorber"), "stabilizer_top": boils(lpg, "stabilizer", True), "stabilizer_bottom": boils(gasoline, "stabilizer"),
                "dry_gas": t_h(gas), "lpg": t_h(lpg), "gasoline": t_h(gasoline), "rich_oil": 3.6 * self.lean_kg}


def column(way):
    """One column of the table, and with the forecast the rival's."""
    plant = Plant(**WAYS[way]).run()
    return {way: plant.numbers()} | ({"rival": plant.rival()} if way == "forecast" else {})


def judged(found, x):
    """Root mean square misses: eight temperatures in K, four products in t/h."""
    rms = lambda names: math.sqrt(sum((found[q] - x[f"industrial_{q}"]) ** 2 for q in names) / len(names))
    return rms([f"{t}_{end}" for t in TOWERS for end in ("top", "bottom")]), rms(PRODUCTS)


def score(columns):
    x = printed()
    allowed = 5.0, 0.02 * sum(x[f"industrial_{q}"] for q in FEEDS)
    for name, found in columns.items():
        kelvin, products = judged(found, x)
        print(f"{name:22}temperatures {kelvin:7.3f} of {allowed[0]:.0f} K, products {products:7.3f} of {allowed[1]:.3f} t/h")
    print(f"the plant's own products lack {sum(x[f'industrial_{q}'] for q in FEEDS) - sum(x[f'industrial_{q}'] for q in PRODUCTS):.3f} t/h of its feeds")


def heats():
    """The largest difference to the last column of gases.tsv, J/mol: the ideal gas at 600 K above the one at 25 °C."""
    rows = table("gases.tsv")
    blend = Blend([row["substance"] for row in rows])
    found = blend.gas_enthalpy(np.array([600.0]))[0] - blend.zero
    return len(rows), max(abs(float(row["ideal_600_k_j_mol"]) - heat) for row, heat in zip(rows, found))


def main():
    asked, against = sys.argv[1:], PLANT / "gas_plant_reference.tsv"
    if "--table" in asked:
        at = asked.index("--table")
        against = Path(asked[at + 1])
        del asked[at : at + 2]
    options, names = [a for a in asked if a.startswith("--")], [a for a in asked if not a.startswith("--")]
    ways = [w for w in WAYS if not names or w in names] if options else ["forecast"]
    columns = {}
    with ProcessPoolExecutor(max_workers=min(4, len(ways))) as pool:
        for found in pool.map(column, ways):
            columns |= found
    order = [c for c in ("forecast", "rival", *list(WAYS)[1:]) if c in columns]
    lines = {q: "\t".join([q, *(f"{columns[c][q]:.6f}" if q in columns[c] else "-" for c in order)]) for q in columns[order[0]]}
    if "--score" in options:
        return score({c: columns[c] for c in order})
    if "--check" not in options:
        text = "\n".join(["\t".join(["quantity", *order]), *lines.values()]) + "\n"
        if "--write" in options:
            assert len(ways) == len(WAYS), "a table with all columns"
            against.write_text(text, encoding="utf-8")
        else:
            sys.stdout.write(text)
        return None
    apart, looked, worst = 0.0, 0, ""
    with open(against, encoding="utf-8", newline="") as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    for row in rows:
        for c in order:
            there = columns[c].get(row["quantity"])
            if (row[c] == "-") != (there is None):
                raise ValueError(f"{row['quantity']} {c}")
            if there is not None:
                gap, looked = abs(there - float(row[c])), looked + 1
                if not gap <= apart:
                    apart, worst = gap if gap == gap else math.inf, f" at {row['quantity']} {c}"
    gases, heat = heats()
    print(f"{looked} numbers in {len(order)} columns, largest difference {apart:.1e}{worst}")
    print(f"heats of {gases} ideal gases, largest difference {heat:.1e} J/mol")
    return sys.exit(int(apart > SAME or heat > 1e-5))


if __name__ == "__main__":
    main()
