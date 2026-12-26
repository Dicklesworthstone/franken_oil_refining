"""The second calculation of the drum and the recontactor behind a reformer (RC-33.45). It shares no code with FORL.

What leaves the plant that Pashikanti followed (2011) goes round with its own recycle gas until the drum gives back what it was assumed to receive. The rest
of the drum's gas is compressed, cooled and parted, and its gas meets the drum's liquid at a higher pressure, as the thesis draws it on page 332. The
printed recycle gas enters nothing. Equilibrium is Peng and Robinson's equation, from light_column_reference.py. Nothing is fitted.

Without an option it prints every number. `--check` compares them with reformer_drum.tsv, `--score` holds them against the plant's analyses by the rule of
the bead, and `--after` moves the settings.

`--network STATE` takes the state file of the example refinery (examples/plant_state.rs, RC-33.46). From the outlet of its reactors it calculates the same
three drums again, hour by hour, and compares what leaves them and the heat and work of both recontacting steps. From the drums' liquid it calculates the
two columns behind them (RC-33.47) and compares their products, their heats and every stage.
"""
import csv
import math
import sys

import numpy as np

from light_column_reference import GASES, PLANT, ZERO, BehindReformer, Column, Mixture, printed
from gaps import greatest

TABLE = "reformer_drum.tsv"
STEPS = ("separator", "first_recontactor", "second_recontactor")
JUDGED = ("hydrogen", "methane", "ethane", "propane", "isobutane", "n-butane", "isopentane", "n-pentane")
HEAVY = JUDGED[3:]


def naphtha(plant):
    """Moles a second of the reactors' feed. Its analysis is in percent by weight."""
    lumps = {"p": 2, "n": 0, "a": -6}  # hydrogen atoms beyond two for each carbon
    kg = lambda kind, n: n * 12.011e-3 + (2 * n + lumps[kind]) * 1.008e-3
    parts = [(kind, n, plant.get(f"feed_{kind}{n}", 0.0)) for kind in lumps for n in range(5, 11)]
    parts += [("a", 8, plant[f"feed_a8_{i}"]) for i in range(1, 5)]
    return plant["feed_rate"] / 3.6 * sum(w / 100 / kg(kind, n) for kind, n, w in parts)


class Drums:
    def __init__(self, warmer=0.0, higher=0.0, printed_rows=False):
        """`warmer` and `higher` move the first drum, in K and Pa."""
        plant = self.plant = printed("reformer/pashikanti")
        below = BehindReformer(301, printed_rows)
        self.names, self.mix = below.names, Mixture(below.names)
        kg = self.mix.kg_mol
        rich = self.analysis("rich_gas")
        self.rich = rich * plant["rich_gas_rate"] / 3.6 / (rich @ kg)
        self.net = self.rich + below.streams.sum(0)
        self.hydrogen = plant["hydrogen_to_oil"] * naphtha(plant)
        at = [(plant[f"{step}_temperature"] + ZERO, plant[f"{step}_pressure"] * 1e3) for step in STEPS]
        at[0] = (at[0][0] + warmer, at[0][1] + higher)
        self.run(at)

    def analysis(self, stream):
        """Shares of a printed gas. Olefins count as the paraffin of their size."""
        x = np.zeros(len(self.names))
        for key, name in GASES.items():
            x[self.names.index(name)] += self.plant.get(f"{stream}_{key}", 0.0)
        return x / x.sum()

    def run(self, at):
        y = self.net * (self.mix.kg_mol < 0.06)  # to begin with, everything up to butane
        y /= y.sum()
        for self.turns in range(1, 1000):
            recycle = self.hydrogen / y[0]
            feed = self.net + recycle * y
            vapor, x, new = self.mix.flash(*at[0], feed / feed.sum())
            change, y = np.abs(new - y).max(), new
            if change < 1e-14:
                break
        else:
            raise ArithmeticError("the loop does not settle")
        self.recycle = recycle * y
        gas = vapor * feed.sum() - recycle
        self.drum, self.liquid = gas * y, (1 - vapor) * feed.sum() * x
        self.joules = {}
        first = self.part("first", at[1], [(self.drum, at[0], False)])
        self.product, second = self.part("second", at[2], [(first[0], at[1], False), (self.liquid, at[0], True)])
        self.reformate = first[1] + second

    def part(self, name, to, streams):
        """What a mixture of streams parts into, and the heat and work that it takes together."""
        feed = sum(moles for moles, *_ in streams)
        vapor, x, y = self.mix.flash(*to, feed / feed.sum())
        gas, liquid = vapor * feed.sum() * y, (1 - vapor) * feed.sum() * x
        heat = lambda moles, at, wet: moles.sum() * self.mix.phase([at[0]], [at[1]], (moles / moles.sum())[None], wet)[1][0]
        self.joules[name] = heat(gas, to, False) + heat(liquid, to, True) - sum(heat(*stream) for stream in streams)
        return gas, liquid

    def gases(self):
        return {"recycle_gas": self.recycle, "rich_gas": self.product}

    def answers(self):
        tons = lambda moles: 3.6 * moles @ self.mix.kg_mol
        out = {}
        for stream, moles in [*self.gases().items(), ("drum_liquid", self.liquid), ("to_the_column", self.reformate)]:
            out |= {f"{stream}_{n}": (100 * v / moles.sum(), "mol%") for n, v in zip(self.names, moles)}
            out[f"{stream}_rate"] = tons(moles), "t/h"
        out |= {f"{name}_step_heat_and_work": (joules / 1e6, "MW") for name, joules in self.joules.items()}
        return out

    def judged(self, moles):
        share = np.array([moles[self.names.index(n)] for n in JUDGED])
        return share / share.sum()

    def score(self, stream, moles):
        """Moles in the wrong place among 100, and how far propane to pentane are from the analysis, as the root mean square of ln(calculated/measured)."""
        here, there = self.judged(moles), self.judged(self.analysis({"recycle_gas": "recycle", "rich_gas": "rich_gas"}[stream]))
        ratio = np.array([here[JUDGED.index(n)] / there[JUDGED.index(n)] for n in HEAVY])
        off = math.sqrt(np.mean(np.log(ratio) ** 2)) if ratio.min() > 0 else math.inf
        return 50 * np.abs(here - there).sum(), off, ratio


def score(plant, label=""):
    perfect = plant.net * (plant.mix.kg_mol < 0.06)
    for stream, moles in plant.gases().items():
        ways = [("drums", moles), ("perfect", perfect)] + ([("no recontactor", plant.drum)] if stream == "rich_gas" else [])
        for way, there in ways if not label else ways[:1]:
            wrong, off, ratio = plant.score(stream, there)
            print(f"{label}{stream:12}{way:15} {wrong:7.4f} mol in 100 (1.0)  {off:7.4f} (0.20)  calculated/measured " + " ".join(f"{n} {r:.3f}" for n, r in zip(HEAVY, ratio)))
    rate, there = plant.answers()["rich_gas_rate"][0], plant.plant["rich_gas_rate"]
    print(f"{label}rich gas {rate:.4f} t/h, {there} printed: {100 * (rate / there - 1):+.2f}% (5)")


def beside():
    for label, options in (("5 K colder", {"warmer": -5.0}), ("5 K warmer", {"warmer": 5.0}), ("100 kPa lower", {"higher": -1e5}), ("100 kPa higher", {"higher": 1e5}), ("paraffins as printed", {"printed_rows": True})):
        score(Drums(**options), f"{label:22}")
    plant = Drums()
    kg = plant.mix.kg_mol
    beyond = [i for i, n in enumerate(plant.names) if n not in JUDGED]
    for stream, moles in plant.gases().items():
        print(f"{stream}: beyond pentane {100 * moles[beyond].sum() / moles.sum():.3f} mol%, {100 * (moles @ (kg * np.isin(np.arange(len(kg)), beyond))) / (moles @ kg):.2f}% of the weight")
        lump = lambda n: np.append([n[plant.names.index(name)] for name in JUDGED[:6]], n[[i for i, name in enumerate(plant.names) if name not in JUDGED[:6]]].sum()) / n.sum()
        here, there = lump(moles), lump(plant.analysis({"recycle_gas": "recycle"}.get(stream, stream)))
        print(f"{stream}: everything from pentane on as pentane {100 * here[-1]:.3f} mol%, printed {100 * there[-1]:.3f}. Then {50 * abs(here - there).sum():.4f} mol in 100 and {math.sqrt(np.mean(np.log(here / there)[3:] ** 2)):.4f}")
    print(f"hydrogen in the liquid to the column {plant.reformate[0]:.3f} mol/s, in the plant's vapor and LPG {plant.net[0] - plant.rich[0]:.3f}")
    print(f"recycle {plant.recycle.sum():.1f} mol/s, net products {plant.net.sum():.1f}, turns {plant.turns}")


class Network:
    """The drums of the example refinery, whose reactors know 21 lumps. Which substances stand for a lump is that refinery's choice."""

    DATUM = 311.0  # K, where the refinery's heat records hand over to the equation of state
    PAIRS = {"C6H14": ("n-hexane", "2-methylpentane"), "C7H16": ("n-heptane", "2-methylhexane"), "C8H18": ("n-octane", "2-methylheptane")}
    ALONE = {
        "H2": "hydrogen", "CH4": "methane", "C2H6": "ethane", "C3H8": "propane", "C9H20": "n-nonane", "C10H22": "n-decane", "C6H12": "methylcyclopentane",
        "C7H14": "methylcyclohexane", "C8H16": "ethylcyclohexane", "C9H18": "n-propylcyclohexane", "C10H20": "n-butylcyclohexane", "C6H6": "benzene",
        "C7H8": "toluene", "C9H12": "1,2,4-trimethylbenzene", "C10H14": "1,2,4,5-tetramethylbenzene",
    }

    def __init__(self):
        plant = Drums()
        made = dict(zip(plant.names, plant.net))
        printed_a8 = [plant.plant[f"reformate_a8_{i}"] for i in range(1, 5)]
        self.of = {lump: {name: 1.0} for lump, name in self.ALONE.items()} | {lump: dict.fromkeys(pair, 0.5) for lump, pair in self.PAIRS.items()}
        for lump, straight, branched in (("C4H10", "n-butane", "isobutane"), ("C5H12", "n-pentane", "isopentane")):
            share = round(made[branched] / (made[branched] + made[straight]), 4)
            self.of[lump] = {straight: 1 - share, branched: share}
        self.of["C8H10"] = {n: w / sum(printed_a8) for n, w in zip(("ethylbenzene", "p-xylene", "m-xylene", "o-xylene"), printed_a8)}
        self.lumps = list(self.of)
        names = [(i, name, share) for i, lump in enumerate(self.lumps) for name, share in self.of[lump].items()]
        self.mix = Mixture([name for _, name, _ in names])
        self.spread = np.zeros((len(names), len(self.lumps)))
        for row, (i, _, share) in enumerate(names):
            self.spread[row, i] = share
        self.at = [(plant.plant[f"{step}_temperature"] + ZERO, plant.plant[f"{step}_pressure"] * 1e3) for step in STEPS]

    def drum(self, step, lumps):
        """Liquid and gas in lumps, and the heat of a mole of each above the ideal gases at the datum."""
        at, feed = self.at[step], self.spread @ lumps
        vapor, *phases = self.mix.flash(*at, feed / feed.sum())
        datum = self.mix.gas_enthalpy(np.array([self.DATUM]))[0] - self.mix.zero
        out = []
        for part, shares, wet in ((1 - vapor, phases[0], True), (vapor, phases[1], False)):
            joules = self.mix.phase([at[0]], [at[1]], shares[None], wet)[1][0] - shares @ datum
            out.append(((self.spread > 0).T @ (part * feed.sum() * shares), joules))
        return out

    def column(self, number, lumps, joules):
        """One of the two columns: what leaves it, in lumps and with the heat of all of it as `drum` counts heat, and the column itself. `joules` is the heat
        of its whole feed, and all heats are J in the time in which the moles flow."""
        x, plant = printed(f"reformer/pashikanti-da{number}"), printed("reformer/pashikanti")
        moles = self.spread @ lumps
        here = moles > 0
        moles, mix = moles[here], Mixture([name for name, there in zip(self.mix.names, here) if there])
        datum = mix.gas_enthalpy(np.array([self.DATUM]))[0] - mix.zero
        trays, stage = int(x["stages"]), int(x["feed_stage"])
        top, bottom, cold = 1e3 * (x["condenser_pressure"] + x["condenser_pressure_loss"]), 1e3 * x["reboiler_pressure"], 1e3 * x["condenser_pressure"]
        feed_kg, joules = moles @ mix.kg_mol, joules + moles @ datum
        pentanes = np.array([name in ("n-pentane", "isopentane") for name in mix.names])
        if number == 301:
            still, gas = plant["reformate_paraffin_row_printed_C6"] / 100, plant["vapor_rate"] / (plant["vapor_rate"] + plant["lpg_rate"])
            light = [name in ("hydrogen", "methane", "ethane") for name in mix.names]
            rest = np.where(light, 0.0, moles)
            hot, heat = mix.boil(top + (bottom - top) * (stage - 1) / (trays - 1), rest, 430.0)[0], None
            over = (moles @ (mix.kg_mol * (mix.kg_mol < 0.073)) - still * feed_kg) / (1 - still)
        else:
            still, gas, hot, heat = None, 0.0, 600.0, joules / moles.sum()
            over = feed_kg * sum(printed(f"reformer/pashikanti-month-{m}")["splitter_overhead"] for m in range(1, 7)) / 600
        tower = Column(mix, trays, trays - stage + 1, top, bottom, feed_kg, hot, moles * mix.kg_mol, over, x["reflux_ratio"] * over, None, None, gas * over, cold, heat)
        last = None
        for _ in range(60):
            tower.d_kg, tower.leaves_kg = over, gas * over
            tower.run(1.0)
            reflux = x["reflux_ratio"] * tower.D * (tower.cooled[2] @ mix.kg_mol)
            miss = tower.B * (tower.b[pentanes] @ mix.kg_mol[pentanes]) - still * (feed_kg - over) if number == 301 else 0.0
            if abs(reflux / tower.r_kg - 1) < 1e-11 and abs(miss) < 1e-11 * feed_kg:
                break
            step = miss if last is None or miss == last[1] else -miss * (over - last[0]) / (miss - last[1])
            last = over, miss
            tower.r_kg, over = reflux, over + max(-0.1 * over, min(0.1 * over, step))
        else:
            raise ArithmeticError("the products did not settle")
        kelvin, share, liquid, vapor = tower.cooled
        leaves = share * tower.V[0]
        out = [(tower.B * tower.b, tower.T[-1], tower.p[-1], True), (tower.D * tower.d - leaves * vapor, kelvin, tower.p0, True)]
        if gas:
            out.append((leaves * vapor, kelvin, tower.p0, False))
        streams = []
        for amounts, t, p, wet in out:
            j = mix.phase([t], [p], (amounts / amounts.sum())[None], wet)[1][0]
            streams.append(((self.spread[here] > 0).T @ amounts, amounts.sum() * j - amounts @ datum))
        return streams, tower, tower.feed_j_s - joules

    def columns(self, moles, joules, rows):
        """Both columns of one hour against the rows of the state file."""
        count, worst = 0, {"moles": 0.0, "K": 0.0, "flows": 0.0, "heat": 0.0}

        def note(kind, apart):
            nonlocal count
            worst[kind], count = max(worst[kind], apart if apart == apart else float("inf")), count + 1

        for name, number, feed in (("STABILIZER", 301, "REFOIL.0"), ("SPLITTER", 302, "STABILIZER.0")):
            streams, tower, warming = self.column(number, moles(feed), joules)
            heat = sum(j for _, j in streams) - joules
            for i, (lumps, _) in enumerate(streams):
                there = moles(f"{name}.{i}")
                for a, b in zip(there, lumps):
                    note("moles", abs(a - b) / there.sum())
            for place, watts in (("", heat), ("/condenser", -tower.condenser), ("/reboiler", tower.reboiler), ("/feed", warming)):
                note("heat", abs(rows[name + place, "heat"] - watts) / tower.condenser)
            note("K", abs(rows[f"{name}/condenser", "temperature"] - tower.cooled[0]))
            note("K", abs(rows[f"{name}/feed", "temperature"] - tower.feed_k))
            for j, kelvin in enumerate(tower.T):
                place = f"{name}/stage.{j + 1}" if j < tower.trays else f"{name}/reboiler"
                note("K", abs(rows[place, "temperature"] - kelvin))
                note("flows", abs(rows[place, "gas_amount"] / tower.V[j] - 1))
                liquid = tower.L[j] if j < tower.trays else tower.B
                note("flows", abs(rows[place, "liquid_amount"] / liquid - 1))
            print(f"{name}: condenser {tower.cooled[0] - ZERO:.2f} °C, reboiler {tower.T[-1] - ZERO:.2f} °C, {heat / 3.6e9:.4f} MW into the unit")
            joules = streams[0][1]
        apart = ", ".join(f"{kind} {value:.1e}" for kind, value in worst.items())
        print(f"both columns, {count} numbers: at most apart by {apart}")
        return worst["moles"] > 1e-7 or worst["K"] > 1e-4 or worst["flows"] > 1e-6 or worst["heat"] > 1e-6

    def compare(self, path):
        amounts, heats, towers = {}, {}, {}
        with open(path, encoding="utf-8") as file:
            for line in file:
                cells = line.rstrip("\n").split("\t")
                if line.startswith("#") or len(cells) != 7:
                    continue
                time, thing, quantity, value = cells[:4]
                if quantity.startswith("amount.") and quantity[7:] in self.of:
                    amounts.setdefault((time, thing), {})[quantity[7:]] = float(value)
                elif quantity == "heat" and thing.startswith("RECONTACT"):
                    heats[time, thing] = float(value)
                elif thing.startswith(("STABILIZER", "SPLITTER")) and quantity in ("heat", "temperature", "gas_amount", "liquid_amount"):
                    towers.setdefault(time, {})[thing, quantity] = float(value)
        moles = lambda time, thing: np.array([amounts[time, thing][lump] for lump in self.lumps])
        count, apart, off, hours = 0, 0.0, 0.0, sorted({time for time, _ in heats}, key=int)
        wrong, solved = False, set()
        for time in hours:
            (liquid, wet), (gas, dry) = self.drum(0, moles(time, "REFORMER.0"))
            on = moles(time, "REFSPLIT.1")
            (first, first_j), (rest, rest_j) = self.drum(1, on)
            (second, second_j), (rich, rich_j) = self.drum(2, rest + liquid)
            for thing, found in (("REFSEP.0", liquid), ("REFSEP.1", gas), ("RECONTACT1.0", first), ("RECONTACT1.1", rest), ("RECONTACT2.0", second), ("RECONTACT2.1", rich)):
                there = moles(time, thing)
                apart, count = max(apart, np.abs(there - found).max() / there.sum()), count + len(there)
            sums = {"RECONTACT1": first.sum() * first_j + rest.sum() * rest_j - on.sum() * dry}
            sums["RECONTACT2"] = second.sum() * second_j + rich.sum() * rich_j - rest.sum() * rest_j - liquid.sum() * wet
            for thing, joules in sums.items():
                off, count = max(off, abs(heats[time, thing] / joules - 1)), count + 1
                if time == hours[0]:
                    print(f"{thing} takes {joules / 3.6e9:.4f} MW of heat and work")
            # An hour that has the same rows as one that was checked needs no second calculation.
            streams = ("REFOIL.0", "STABILIZER.0", "STABILIZER.1", "STABILIZER.2", "SPLITTER.0", "SPLITTER.1")
            asked = (tuple(towers[time].items()), tuple(tuple(moles(time, thing)) for thing in streams))
            if asked not in solved:
                solved.add(asked)
                joules = first.sum() * first_j + second.sum() * second_j
                wrong |= self.columns(lambda thing: moles(time, thing), joules, towers[time])
        print(f"{len(hours)} hours, {count} numbers: at most {apart:.1e} of a stream's moles and {off:.1e} of a step's heat apart")
        return int(not hours or apart > 1e-9 or off > 1e-6 or wrong or not solved)


def main():
    if "--network" in sys.argv:
        return Network().compare(sys.argv[sys.argv.index("--network") + 1])
    if "--after" in sys.argv:
        return beside()
    plant = Drums()
    if "--score" in sys.argv:
        return score(plant)
    found = plant.answers()
    if "--check" not in sys.argv:
        out = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
        out.writerow(("quantity", "drums", "unit"))
        out.writerows((q, f"{v:.6f}", unit) for q, (v, unit) in found.items())
        return None
    with open(PLANT / TABLE, encoding="utf-8") as file:
        there = {row["quantity"]: float(row["drums"]) for row in csv.DictReader(file, delimiter="\t")}
    apart = greatest(abs(there[q] - v) for q, (v, _) in found.items())
    print(f"{len(found)} numbers, at most {apart:.1e} from {TABLE}")
    return int(there.keys() != found.keys() or apart > 6e-7)


if __name__ == "__main__":
    sys.exit(main())
