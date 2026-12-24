"""The second calculation of the drum and the recontactor behind a reformer (RC-33.45). It shares no code with FORL.

What leaves the plant that Pashikanti followed (2011) goes round with its own recycle gas until the drum gives back what it was assumed to receive. The rest
of the drum's gas is compressed, cooled and parted, and its gas meets the drum's liquid at a higher pressure, as the thesis draws it on page 332. The
printed recycle gas enters nothing. Equilibrium is Peng and Robinson's equation, from light_column_reference.py. Nothing is fitted.

Without an option it prints every number. `--check` compares them with reformer_drum.tsv, `--score` holds them against the plant's analyses by the rule of
the bead, and `--after` moves the settings.
"""
import csv
import math
import sys

import numpy as np

from light_column_reference import GASES, PLANT, ZERO, BehindReformer, Mixture, printed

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


def main():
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
    apart = max(abs(there[q] - v) for q, (v, _) in found.items())
    print(f"{len(found)} numbers, at most {apart:.1e} from {TABLE}")
    return int(there.keys() != found.keys() or apart > 6e-7)


if __name__ == "__main__":
    sys.exit(main())
