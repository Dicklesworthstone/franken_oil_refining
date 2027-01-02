#!/usr/bin/env python3
"""A refinery that starts from crude: Leona through the crude tower, its naphtha through the reformer's loop. The second calculation of RC-33.51.

    python3 scripts/plant/crude_refinery_reference.py [--check | --nasa]

Writes tests/fixtures/plant/crude_refinery_reference.tsv: what every stream between the crude and the products of the reformer's two columns holds, kg/h of
each component, the temperatures of stages and reactors in degC, and what the hydrotreater's bed leaves of the sulfur. `--check` calculates them again and
compares. It shares no code with FORL and reads nothing that FORL has calculated.

Both calculations take the heats of hydrogen, methane, ethane and propane from GRI-Mech 3.0. NASA's data file, which reformer_reference.py uses for them, has
826 J/mol less for propane. `--nasa` calculates with that file and prints how far each kind of number moves.

The parts are the second calculations of earlier beads: crude_tower_reference.py and leona_reference.py (tower), light_column_reference.py (equation of
state and columns), reformer_reference.py (reactors) and reformer_drum_reference.py (three drums, two columns). New here are what joins them and the
hydrotreater's bed.

The bed gets hydrogen alone. In the refinery its gas also brings a few percent of methane and of what the purifiers let through, which this calculation
leaves out. The crude brings the water that the refinery's desalter leaves in it (BD-112.1).
"""
import csv
import math
import sys
from pathlib import Path

import numpy as np
from scipy.integrate import solve_ivp
from scipy.optimize import brentq

sys.path.insert(0, str(Path(__file__).resolve().parent))
import crude_tower_reference as crude_tower
import leona_reference as leona
import reformer_drum_reference as behind
import reformer_reference as reformer
from light_column_reference import STANDARD, ZERO, Column, Mixture, constants, keys, oconnell, printed
from gaps import greatest  # noqa: E402

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
PATH = PLANT / "crude_refinery_reference.tsv"
COOLED = 311.0  # K, the refinery's choice
FACTORS = (3.10, 1.11, 1.47)  # on Krane's rates, set on one day of another plant
WATER = 999.019  # kg/m3 at 60 degF
HYDROGEN_PER_SULFUR = 3
SETTLED = 1e-11
LUMPS = reformer.LUMPS
MOLAR = dict(zip(LUMPS, reformer.MASS))
SIDES = list(crude_tower.SIDES)


# GRI-Mech 3.0 up to 1000 K, a1 to a6, as FrankenSim carries it (fs-thermochem, kinetics/gri30/data.rs, from Cantera 3.2.0).
GRI = {
    "H2": (2.34433112, 0.00798052075, -1.9478151e-05, 2.01572094e-08, -7.37611761e-12, -917.935173),
    "P1": (5.14987613, -0.0136709788, 4.91800599e-05, -4.84743026e-08, 1.66693956e-11, -10246.6476),
    "P2": (4.29142492, -0.0055015427, 5.99438288e-05, -7.08466285e-08, 2.68685771e-11, -11522.2055),
    "P3": (0.93355381, 0.026424579, 6.1059727e-06, -2.1977499e-08, 9.5149253e-12, -13958.52),
}


def formula(lump):
    carbon, hydrogen = reformer.atoms(lump)
    return f"C{carbon}H{hydrogen}" if carbon > 1 else "CH4" if carbon else "H2"


class Tower:
    """The plant's crude tower on Leona or on other cuts, and what the network makes of its products."""

    def __init__(self, cuts=None):
        cuts = cuts or leona.leona()
        self.tower, mass = leona.solved(cuts, wet=True)
        w = self.tower
        self.parts = leona.lumps(cuts, np.append(w.edges[:-1], cuts[-1]["high"]))
        self.cuts = {f"cut_{i}": cut for i, cut in enumerate(cuts) if i > 3}
        hundredth = w.g["crude"] * 1000 / 24 / 100
        leaves = {"gas": w.v[0] * w.molar, "residue": w.l[crude_tower.TRAYS] * w.molar} | {k: w.product(k, w.l, w.split) for k in w.flows}
        self.slices = {k: leaves[k] for k in SIDES}
        self.products = {k: {} for k in leona.PRODUCTS}
        for name, p in self.parts.items():
            found = {k: float(np.sum(p / p.sum() * leaves[k] / mass)) for k in leona.PRODUCTS}
            if name == "P4":  # the network knows butane only as a gas
                found = {k: float(k == "gas") for k in found}
            elif name in self.cuts:  # and the equation of state knows no heavy cut
                found["kerosene"] += found["gas"] + found["naphtha"]
                found["gas"] = found["naphtha"] = 0.0
            for k, share in found.items():
                self.products[k][name] = share * p.sum() * hundredth


def isomers():
    """The substances of each lump with their shares: Porvoo's, or those behind the reformer where its feed names none."""
    others, out = behind.Network().of, {}
    for key, weight in printed("dehexanizer/porvoo").items():
        if key.startswith("feed_") and key not in ("feed_tray", "feed_temperature"):
            carbon, hydrogen, *_ = constants(key[5:])
            out.setdefault(f"C{carbon}H{hydrogen}", {})[key[5:]] = weight
    out = {k: {n: w / sum(v.values()) for n, w in v.items()} for k, v in out.items()}
    return others | out


class Naphtha:
    """A drum and a dehexanizer in front of the reformer."""

    def __init__(self, kilograms, drum_pa):
        """`kilograms` of each lump in an hour."""
        self.lumps = [k for k in LUMPS if kilograms.get(k, 0.0) > 0]
        of = isomers()
        rows = [(i, name, share) for i, k in enumerate(self.lumps) for name, share in of[formula(k)].items()]
        self.names, self.mix = [name for _, name, _ in rows], Mixture([name for _, name, _ in rows])
        self.owner, share = np.array([i for i, *_ in rows]), np.array([s for *_, s in rows])
        moles = np.array([kilograms[k] / MOLAR[k] for k in self.lumps])[self.owner] * share * 1000
        vapor, x, y = self.mix.flash(COOLED, drum_pa, moles / moles.sum())
        self.liquid, self.gas = (1 - vapor) * moles.sum() * x, vapor * moles.sum() * y
        self.column()

    def kilograms(self, moles):
        return {k: float(moles[self.owner == i].sum()) * MOLAR[k] / 1000 for i, k in enumerate(self.lumps)}

    def column(self):
        x, plant, mix = printed("dehexanizer/porvoo"), printed("reformer/pashikanti"), self.mix
        weights = self.liquid * mix.kg_mol
        feed, trays, at = weights.sum(), int(x["trays"]), int(x["feed_tray"])
        top, bottom = 1000 * x["top_pressure"], 1000 * x["bottom_pressure"]
        ratio, still = x["reflux"] / x["distillate"], (plant["feed_p5"] + plant["feed_n5"]) / 100
        hot = mix.boil(top + (bottom - top) * (trays - at) / (trays - 1), self.liquid)[0]
        held = self.owner == self.lumps.index("P5")
        over = (weights[mix.kg_mol < 0.073].sum() - still * feed) / (1 - still)
        tower, part, last = Column(mix, trays, at, top, bottom, feed, hot, weights, over, ratio * over, None), 0.7, None
        for _ in range(300):
            tower.d_kg, tower.r_kg = over, ratio * over
            tower.run(part)
            kelvin = (tower.T[0] + tower.T[-1]) / 2
            volatility = keys(mix, tower, kelvin, (top + bottom) / 2)[2]
            new = oconnell(mix.viscosity(kelvin, tower.z), volatility)
            miss = tower.B * (tower.b[held] @ mix.kg_mol[held]) - still * (feed - over)
            if abs(new - part) < SETTLED and abs(miss) < SETTLED * feed:
                break
            step = miss if last is None or miss == last[1] else -miss * (over - last[0]) / (miss - last[1])
            last, part = (over, miss), new
            over += max(-0.1 * over, min(0.1 * over, step))
        else:
            raise ArithmeticError("the dehexanizer did not settle")
        self.tower, self.part = tower, part
        self.bottoms, self.distillate = tower.B * tower.b, tower.D * tower.d


class Reformer:
    """The reactors with their recycle, three drums and two columns."""

    def __init__(self, kilograms, size=None, cooler_k=0.0):
        """`kilograms` of each lump in the fresh oil of an hour. The catalyst follows that oil, unless a `size` stands already."""
        self.net = behind.Network()
        self.order = [self.net.lumps.index(formula(k)) for k in LUMPS]
        self.fresh = np.array([kilograms.get(k, 0.0) / MOLAR[k] for k in LUMPS])  # kmol/h
        _, beds = reformer.UNITS["pashikanti"]
        at = lambda q: reformer.FIGURES["reformer/pashikanti", q]
        self.size = size or sum(kilograms.values()) / (at("feed_rate") * 1000)
        self.beds = [(catalyst * self.size, inlet - cooler_k, kpa) for catalyst, inlet, kpa in beds]
        # What comes back is a fixed share of the drum's gas: the one that gives the plant's hydrogen with the plant's own recycle gas.
        hydrogen = at("hydrogen_to_oil") * self.fresh.sum()
        rows = (("h2",), ("c1",), ("c2",), ("c3", "propylene"), ("ic4", "nc4"), ("ic5", "nc5"))
        gas = np.array([sum(at(f"recycle_{q}") for q in row) for row in rows])
        back = np.append(hydrogen * gas / gas[0], np.zeros(15))
        share = round(1e6 * back[0] / self.drum(self.fresh + back)[1][0]) / 1e6
        self.behind(1 - share, *self.settle(share, back))

    def settle(self, share, back):
        """Liquid and gas of the drum once what comes back is that share of the gas. Methane goes round for long, so each guess also looks at the last few
        (Anderson's method)."""
        guesses, misses = [], []
        for self.turns in range(1, 60):
            liquid, gas = self.drum(self.fresh + back)
            miss = share * gas - back
            if np.abs(miss).max() < 1e-10 * back.sum():
                return liquid, gas
            guesses, misses = [*guesses[-5:], back], [*misses[-5:], miss]
            back = back + miss
            if len(misses) > 1:
                steps, changes = np.diff(guesses, axis=0).T, np.diff(misses, axis=0).T
                back = back - (steps + changes) @ np.linalg.lstsq(changes, miss, rcond=1e-12)[0]
            back = np.maximum(back, 0.0)
        raise ArithmeticError("the recycle did not settle")

    def ours(self, lumps):
        """From the drums' order of lumps to the reactors'."""
        return lumps[self.order]

    def theirs(self, flows):
        out = np.zeros(len(flows))
        out[self.order] = flows
        return out

    def drum(self, feed):
        """Liquid and gas of the drum behind the reactors, kmol/h."""
        self.outlets, self.effluent = reformer.run((feed, self.beds), FACTORS)
        (liquid, self.wet), (gas, self.dry) = self.net.drum(0, self.theirs(self.effluent))
        return self.ours(liquid), self.ours(gas)

    def behind(self, on, liquid, gas):
        """`on` is the share of the drum's gas that does not go round."""
        self.streams = {"REFORMER.0": self.effluent, "REFSEP.0": liquid, "REFSEP.1": gas}
        (first, first_j), (rest, _) = self.net.drum(1, self.theirs(on * gas))
        (second, second_j), (rich, _) = self.net.drum(2, rest + self.theirs(liquid))
        self.streams["RECONTACT2.1"] = self.ours(rich)
        # The columns take a second's moles and joules, or an hour's.
        joules, self.towers = first.sum() * first_j + second.sum() * second_j, {}
        feed = first + second
        self.streams["REFOIL.0"] = self.ours(feed)
        for name, number in (("STABILIZER", 301), ("SPLITTER", 302)):
            streams, self.towers[name], _ = self.net.column(number, feed, joules)
            for i, (lumps, _) in enumerate(streams):
                self.streams[f"{name}.{i}"] = self.ours(lumps)
            feed, joules = streams[0]


def oil_heat(gravity, boils):
    """J/kg of a liquid oil above its elements' heat of formation at 25 degC: Watson and Nelson's law, as the refinery with the plants' own feeds uses it."""
    law = printed("oil/watson-nelson")
    factor = np.cbrt((boils + ZERO) * 1.8) / gravity
    scale = 4186.8 * (law["k_constant"] + law["k_slope"] * factor)
    slope, level = scale * (law["slope"] - law["slope_gravity"] * gravity) / 1e3, scale * (law["constant"] - law["gravity"] * gravity)
    above = lambda t: level * t + slope * (1.8 * t - 459.67) ** 2 / 3.6
    return lambda t: above(t) - above(STANDARD)


class Bed:
    """The hydrotreater. The sulfur follows the pilot plant's law, and at every depth the temperature is that at which the heat of what came is kept."""

    def __init__(self, tower, stands=None):
        """The gas follows the oil, and so does the bed, unless another `Bed` stands already."""
        plant, law = printed("hydrotreater/bandar-abbas"), printed("hydrotreater/shokri")
        rate, activity, middle = 0.7123, 0.170, 624.15  # fitted to 18 runs of a pilot plant, and to one of the refinery
        names = ("light_diesel", "diesel", "gas_oil")
        oil = {k: sum(tower.products[n].get(k, 0.0) for n in names) for k in tower.parts}
        self.m3 = sum(float(np.sum(tower.slices[n] / tower.tower.gravity)) for n in names) / WATER
        self.volume, self.density = stands.volume if stands else self.m3 / plant["lhsv"], sum(oil.values()) / self.m3
        velocity = self.m3 / self.volume
        heavy = {k: kg for k, kg in oil.items() if k in tower.cuts and kg > 0}
        light = {k: kg for k, kg in oil.items() if k not in tower.cuts and kg > 0}
        self.kg = sum(heavy.values())
        elements = {k: self.elements(tower.cuts[k]) for k in heavy}
        sulfur = sum(kg * elements[k][2] / 100 for k, kg in heavy.items())
        self.ppmw = 1e6 * sulfur / self.kg
        atoms = {k: kg * elements[k][2] / 100 / 0.03206 for k, kg in heavy.items()}  # moles of sulfur in each cut
        moles = sum(atoms.values())
        gas = self.gas = plant["gas_to_oil"] * self.m3 / (8.314462618 * 273.15 / 101325)
        laws = {k: oil_heat(tower.cuts[k]["specific_gravity"], (tower.cuts[k]["low"] + tower.cuts[k]["high"]) / 2) for k in heavy}
        sour = sulfide()
        # What a cut's hydrogen and sulfur hold, by Channiwala and Parikh's heating value, over what they burn to.
        water, dioxide = -285_830.0, -296_810.0
        hydrogen_j, sulfur_j = 1.1783e8 * 1.008e-3 + water / 2, 0.1005e8 * 3.206e-2 + dioxide

        def held(t, gone):
            """J in everything at a temperature, with a share of the sulfur gone."""
            q = reformer.heats(t)[:, 1]
            taken = HYDROGEN_PER_SULFUR * moles * gone
            total = (gas - taken) * q[0] + moles * gone * reformer.heat(sour, t)[1] + sum(kg / MOLAR[k] * 1000 * q[LUMPS.index(k)] for k, kg in light.items())
            for k, kg in heavy.items():
                left = kg + atoms[k] * gone * (2 * (HYDROGEN_PER_SULFUR - 1) * 1.008e-3 - 3.206e-2)
                total += left * laws[k](t)
            return total + moles * gone * (2 * (HYDROGEN_PER_SULFUR - 1) * hydrogen_j - sulfur_j)

        self.inlet = plant["inlet_temperature"] + ZERO
        came = held(self.inlet, 0.0)
        warm = lambda gone: brentq(lambda t: held(t, gone) - came, self.inlet - 5, self.inlet + 60, xtol=1e-10)
        activation = law["activation"] * 1000 / reformer.GAS_CONSTANT

        def down(_, state):
            left = max(state[0], 0.0)
            t = warm(1 - left)
            speed = rate * activity * math.exp(activation * (1 / middle - 1 / t)) / velocity
            return [-speed * (self.ppmw * left) ** law["order"] / self.ppmw]

        found = solve_ivp(down, (0, 1), [1.0], method="LSODA", rtol=1e-10, atol=1e-13)
        self.left = float(found.y[0, -1])
        self.outlet, self.taken = warm(1 - self.left), HYDROGEN_PER_SULFUR * moles * (1 - self.left) / 1000

    @staticmethod
    def elements(cut):
        hydrogen, sulfur, nitrogen, *_ = cut["held"]
        return 100 - hydrogen - sulfur - nitrogen, hydrogen, sulfur, nitrogen


def sulfide():
    """The terms of hydrogen sulfide below 1000 K, from the copy of NASA's data in heat_records.tsv."""
    with open(PLANT / "heat_records.tsv", encoding="utf-8") as f:
        row = next(row for row in csv.DictReader(f, delimiter="\t") if row["name"] == "H2S" and float(row["high"]) == 1000)
    return [float(row[c]) for c in ("a1", "a2", "a3", "a4", "a5", "a6", "a7", "b1")]


def table():
    rows = []
    stream = lambda name, kilograms: rows.extend((name, k, "kg/h", kg) for k, kg in kilograms.items())
    tower = Tower()
    for i, name in enumerate(leona.PRODUCTS):
        stream(f"TOWER.{i}", tower.products[name])
    both = {k: tower.products["gas"][k] + tower.products["naphtha"][k] for k in tower.parts if k not in tower.cuts}
    naphtha = Naphtha(both, tower.tower.p[0])
    for name, moles in (("OVERHEAD.0", naphtha.liquid), ("OVERHEAD.1", naphtha.gas), ("DEHEXANIZER.0", naphtha.bottoms), ("DEHEXANIZER.1", naphtha.distillate)):
        stream(name, naphtha.kilograms(moles))
    rows.append(("DEHEXANIZER", "efficiency", "1", naphtha.part))
    plant = Reformer(naphtha.kilograms(naphtha.bottoms))
    rows.append(("REFORMER", "catalyst", "1", plant.size))
    rows.extend((f"REFORMER/bed.{i}", "outlet", "degC", t - ZERO) for i, t in enumerate(plant.outlets, 1))
    for name, flows in plant.streams.items():
        stream(name, dict(zip(LUMPS, flows * reformer.MASS)))
    for name, column in {"DEHEXANIZER": naphtha.tower, **plant.towers}.items():
        rows.append((f"{name}/condenser", "temperature", "degC", column.cooled[0] - ZERO))
        rows.extend((f"{name}/stage.{i}", "temperature", "degC", t - ZERO) for i, t in enumerate(column.T, 1))
    bed = Bed(tower)
    rows += [("HYDROTREATER", "bed", "m3", bed.volume), ("HYDROTREATER", "density", "kg/m3", bed.density), ("HYDROTREATER", "sulfur_in", "ppmw", bed.ppmw),
             ("HYDROTREATER", "sulfur_left_per_feed", "ppmw", bed.ppmw * bed.left), ("HYDROTREATER", "outlet", "degC", bed.outlet - ZERO),
             ("HYDROTREATER", "hydrogen_taken", "kmol/h", bed.taken)]
    return "place\tname\tunit\tvalue\n" + "".join(f"{a}\t{b}\t{u}\t{v:.7f}\n" for a, b, u, v in rows)


def moved(old, new):
    """The largest difference of each unit, and for streams the largest share of the stream's weight."""
    weight, most = {}, {}
    for place, _, unit, value in new:
        if unit == "kg/h":
            weight[place] = weight.get(place, 0.0) + float(value)
    for (place, name, unit, there), (*_, here) in zip(old, new):
        apart = abs(float(here) - float(there))
        kind, apart = ("% of a stream", 100 * apart / max(weight[place], 1.0)) if unit == "kg/h" else (f"{unit}, {name}", apart)
        most[kind] = max(most.get(kind, (0.0, "")), (apart, f"{place} {name}"))
    for kind, (apart, where) in most.items():
        print(f"{apart:.4f} {kind}, at {where}")


def main():
    nasa = "--nasa" in sys.argv[1:]
    if not nasa:
        reformer.RECORD.update({k: [0.0, 0.0, *terms] for k, terms in GRI.items()})
    text = table()
    if not nasa and "--check" not in sys.argv[1:]:
        PATH.write_text(text, encoding="utf-8")
        return print(f"{PATH.name}: {text.count(chr(10)) - 1} rows")
    old, new = ([line.split("\t") for line in t.splitlines()[1:]] for t in (PATH.read_text(encoding="utf-8"), text))
    if [r[:3] for r in old] != [r[:3] for r in new]:
        raise SystemExit("other rows than in the file")
    if nasa:
        return moved(old, new)
    worst = greatest(abs(float(a[3]) - float(b[3])) / max(1.0, abs(float(b[3]))) for a, b in zip(old, new))
    print(f"{len(new)} rows, largest difference {worst:.1e} of the value")
    if worst > 1e-5:
        raise SystemExit("the file differs")


if __name__ == "__main__":
    main()
