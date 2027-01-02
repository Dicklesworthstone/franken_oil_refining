#!/usr/bin/env python3
"""The vacuum tower of Luján de Cuyo behind Leona's residue. The second calculation of RC-33.54.

    python3 scripts/plant/crude_vacuum_reference.py [--check | --judge | --told]

Writes tests/fixtures/plant/crude_vacuum_reference.tsv: the pieces of the residue, the temperature of every stage in degC, each component of the products
in kg/h, and their sulfur, nitrogen and metals in 100 of their weight. The rows `next_cut` foretell the sulfur (36 crudes) and the density (37) from 490 to 540 degC
from the two cuts below it (`crude_cuts.tsv`), and `judgment` says how well, with the rivals that the bead named. `--check` calculates all of it again and compares. `--judge`
prints the judgments. `--told` runs the tower with other curves above the assay's last cut.

The crude tower is leona_reference.py's and the vacuum tower vacuum_tower_reference.py's. What boils in each slice of the residue comes from the first and
goes into the second. FORL solves both towers in another way.
"""
import sys
from pathlib import Path
from types import SimpleNamespace

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import leona_reference as leona
import vacuum_tower_reference as vacuum
from crude_cuts_reference import table as crudes
from heavy_end_reference import printed
from gaps import greatest  # noqa: E402

PATH = leona.PLANT / "crude_vacuum_reference.tsv"
TRACE = 1e-6  # slices of the residue are joined from the light end until together they weigh this share of it
PRODUCTS = ["light_gas_oil", "heavy_gas_oil", "residue"]
CELSIUS = lambda f: (f - 32) / 1.8
HELD = ["hydrogen", "sulfur", "nitrogen", "vanadium", "carbon_residue"]
MORE = {"P": 2, "N": 0, "A": -6}  # atoms of hydrogen beyond two for each atom of carbon, by family


class Refinery:
    """Both towers."""

    def __init__(self, above="law", cuts=None):
        self.cuts = cuts or leona.leona(above)
        self.crude, self.mass = leona.solved(self.cuts, wet=True)
        w = self.crude
        residue = w.l[leona.tower.TRAYS] * w.molar
        edges = np.append(w.edges[:-1], self.cuts[-1]["high"])
        whole = w.g["crude"] * 1000 / 24
        # kg/h of each component in each slice of the residue. Butane leaves the crude tower as a gas.
        self.parts = {k: p / 100 * whole * residue / self.mass for k, p in leona.lumps(self.cuts, edges).items() if k != "P4"}
        first = int(np.argmax(np.cumsum(residue) >= TRACE * residue.sum()))
        join = lambda kg: np.append(kg[: first + 1].sum(), kg[first + 1 :])
        self.parts = {k: join(p) for k, p in self.parts.items()}
        self.fed = join(residue)
        self.edges = np.append(edges[first], edges[first + 1 :])
        self.oil = SimpleNamespace(boil=w.boil[first:], gravity=w.gravity[first:], molar=w.molar[first:])
        below = lambda t: np.interp(t, *leona.curve(self.cuts))
        plant = vacuum.AFTER
        self.ends = [leona.CUT_POINTS[-1], *(CELSIUS(plant[f"{k}_gas_oil_cut_point"]) for k in ("light", "heavy"))]
        self.light, self.heavy = np.diff([below(t) for t in self.ends]) * whole
        self.part = vacuum.PART
        self.tower = vacuum.Tower(
            self.oil, self.fed, vacuum.kelvin(plant["flash_zone_temperature"]), plant["top_pressure"] * vacuum.MMHG, plant["flash_zone_pressure"] * vacuum.MMHG,
            plant["coil_steam"] / 100 * self.fed.sum(), self.light, self.heavy, self.part * vacuum.OTHER_HEAT[1] * vacuum.BTU * (self.light + self.heavy),
        ).solve()

    def products(self):
        w = self.tower
        assert w.keep.all()
        shares = w.shares
        leaves = {"light_gas_oil": shares[0] * w.l[w.light] + w.v[0], "heavy_gas_oil": shares[1] * w.l[w.heavy], "residue": w.l[w.trays]}
        return {name: {k: float(np.sum(p * kg / self.fed)) for k, p in self.parts.items()} for name, kg in leaves.items()}

    def held(self, product):
        """Of a product's weight, in 100."""
        kg = np.array([product.get(f"cut_{i}", 0.0) for i in range(4, len(self.cuts))])
        held = kg @ [c["held"] for c in self.cuts[4:]]
        for name, light in product.items():
            if name[0] in MORE:  # a lump of the naphthas, such as P10: carbon and hydrogen only
                carbon = int(name[1:])
                hydrogen = 1.008 * (2 * carbon + MORE[name[0]])
                held[0] += 100 * light * hydrogen / (hydrogen + 12.011 * carbon)
        return dict(zip(HELD, held / sum(product.values())))


def table():
    r = Refinery()
    rows = [("judgment" if row[0].count("/") == 0 else "next_cut", *row) for row in judgments()]
    for i, piece in enumerate(r.cuts[10:], 10):
        rows += [(f"piece/cut_{i}", "yield", "wt%", piece["yield"]), (f"piece/cut_{i}", "gravity", "1", piece["specific_gravity"])]
        rows += [(f"piece/cut_{i}", k, "wt%", v) for k, v in zip(HELD, piece["held"])]
    rows += [("stage", str(i), "degC", t - 273.15) for i, t in enumerate(r.tower.t)]
    rows += [("tower", "overflash", "kg/h", r.tower.overflash), ("tower", "to_the_ejectors", "kg/h", r.tower.v[0].sum()), ("tower", "top_heat", "J/h", r.tower.top_heat)]
    for name, product in r.products().items():
        rows += [(name, k, "kg/h", v) for k, v in product.items()]
        rows += [(name, k, "wt%", v) for k, v in r.held(product).items()]
    return "place\tname\tunit\tvalue\n" + "".join(f"{a}\t{b}\t{u}\t{v:.9g}\n" for a, b, u, v in rows)


def judgments():
    rms = lambda v: float(np.sqrt(np.mean(np.square(v))))
    sulfur, density = [], []
    for name, crude in crudes().items():
        y, s, d = crude["yield"], dict(crude["sulfur"]), dict(crude["density"])
        for cells in (s, d):  # one crude prints no density from 540 to 550 degC. Only a rival uses it.
            if (490, 540) in cells:
                cells.setdefault((540, 550), cells[490, 540])
        two = np.array([y[430, 470], y[470, 490]])
        above = np.array([y[490, 550] * 5 / 6, y[490, 550] / 6, y[550, None]])
        parts = [(490, 540), (540, 550), (550, None)]
        last = two.sum() / (two / [d[430, 470], d[470, 490]]).sum()
        density.append((d[490, 540], last * np.cbrt((515 + 273.15) / (460 + 273.15)), last, above.sum() / (above / [d[k] for k in parts]).sum()))
        yield f"density/{name}", "g/cm3", density[-1][1]
        if (490, 540) in s:
            last = two @ [s[430, 470], s[470, 490]] / two.sum()
            sulfur.append((s[490, 540], last + (last - s[390, 430]) * (515 - 460) / (460 - 410), last, above @ [s[k] for k in parts] / above.sum()))
            yield f"sulfur/{name}", "wt%", sulfur[-1][1]
    sulfur, density = np.array(sulfur), np.array(density)
    off = 100 * (sulfur[:, 1:] / sulfur[:, :1] - 1)
    ways = ("foretold", "as_the_last_cut", "all_above_as_one")
    yield from ((f"sulfur_{way}", "%", rms(off[:, i])) for i, way in enumerate(ways))
    yield "sulfur_foretold_on_average", "%", off[:, 0].mean()
    yield "sulfur_crudes", "1", len(sulfur)
    off = density[:, 1:] - density[:, :1]
    yield from ((f"density_{way}", "g/cm3", rms(off[:, i])) for i, way in enumerate(ways))
    yield "density_foretold_on_average", "g/cm3", off[:, 0].mean()
    yield "density_crudes", "1", len(density)


def told():
    for above in ("law", "line", "average"):
        r = Refinery(above)
        fed = r.tower.mass
        volume = lambda kg: 100 * np.sum(kg / r.oil.gravity) / np.sum(r.fed / r.oil.gravity)
        fall, wash = r.tower.l[r.tower.trays - 1], r.tower.l[r.tower.heavy] * (1 - r.tower.shares[1] - r.tower.shares[2])
        made = r.held(r.products()["heavy_gas_oil"])
        print(f"{above:8} gas oil {100 * (r.light + r.heavy) / fed:.2f} wt% of the residue ({(r.light + r.heavy) / 1000:.1f} t/h), overflash {volume(fall):.2f} vol%, "
              f"wash oil {volume(wash):.2f} vol%, lowest stage {r.tower.t[-1] - 273.15:.1f} C; heavy gas oil: sulfur {made['sulfur']:.3f} wt%, "
              f"vanadium {1e4 * made['vanadium']:.2f} ppm, carbon residue {made['carbon_residue']:.3f} wt%", flush=True)
    r = printed()
    cuts = {i: r[f"crude/leona-{i}"] for i in range(4, 11)}
    for start, first in ((650, 7), (756, 8), (862, 9)):
        own, weight = r[f"residue/leona-{start}"], sum(cuts[i]["yield"] for i in range(first, 11))
        parts = lambda k: sum(cuts[i]["yield"] * cuts[i].get(k, 0.0) for i in range(first, 11)) / weight
        print(f"residue above {start} F, printed and as the sum of its cuts: " + ", ".join(f"{k} {own[k]:g} {parts(k):.4g}" for k in ("yield", "sulfur", "nitrogen", "vanadium", "nickel", "carbon_residue") if k != "yield") + f"; weight {own['yield']} {weight:.2f}")


def main():
    if "--judge" in sys.argv[1:]:
        return print("\n".join(f"{name} {value:.6f} {unit}" for name, unit, value in judgments()))
    if "--told" in sys.argv[1:]:
        return told()
    text = table()
    if "--check" not in sys.argv[1:]:
        PATH.write_text(text, encoding="utf-8")
        return print(f"{PATH.name}: {text.count(chr(10)) - 1} rows")
    old, new = ([line.split("\t") for line in t.splitlines()[1:]] for t in (PATH.read_text(encoding="utf-8"), text))
    if [r[:3] for r in old] != [r[:3] for r in new]:
        raise SystemExit("other rows than in the file")
    worst = greatest(abs(float(a[3]) - float(b[3])) / max(1.0, abs(float(b[3]))) for a, b in zip(old, new))
    print(f"{len(new)} rows, largest difference {worst:.1e}")
    if worst > 1e-6:
        raise SystemExit("the file differs")


if __name__ == "__main__":
    main()
