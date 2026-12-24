#!/usr/bin/env python3
"""The plant's crude tower (Radu 2022) on Leona crude, in the network's components. The second calculation of RC-33.50.

    python3 scripts/plant/leona_reference.py [--check]

Writes tests/fixtures/plant/leona_reference.tsv: the temperature of every stage in degC, the crude's components in wt%, and the share of each component
that leaves with each product. `--check` calculates them again and compares.

The tower is crude_tower_reference.py's. Its own start is too far from Leona, so it walks there from the plant's crude in steps. The carbon numbers follow
carbon_numbers_reference.py: families and slices of the boiling curve are scaled in turn until both sums are right. FORL has a closed formula instead.
"""
import csv
import sys
from pathlib import Path

import numpy as np
from scipy.sparse.linalg import spsolve

sys.path.insert(0, str(Path(__file__).resolve().parent))
import carbon_numbers_reference as carbon
import crude_tower_reference as tower

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
PATH = PLANT / "leona_reference.tsv"
CUT_POINTS = [153.0, 216.4, 246.4, 308.9, 326.9]  # degC, the bead's rule
END = 900.0  # degC, where the curve above the assay's last cut is made to end
PIECES = 20_000  # of each measured naphtha
PRODUCTS = ["gas", "naphtha", *tower.SIDES, "residue"]


def leona():
    """The cuts as printed: from and to in degC, wt%, gravity, and the totals of the three naphthas."""
    out = {}
    with open(PLANT / "figures.tsv", encoding="utf-8") as f:
        for r in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE):
            kind, _, number = r["case"].partition("/leona-")
            if kind in ("crude", "naphtha") and number:
                out.setdefault(int(number), {})[r["quantity"]] = float(r["printed"].replace(",", ""))
    c = lambda f: (f - 32) / 1.8
    return [dict(v, low=c(v["cut_from"]) if "cut_from" in v else 0.0, high=c(v["cut_to"]) if "cut_to" in v else END) for _, v in sorted(out.items())]


def lumps(cuts, edges):
    """{component: wt% of the crude in each slice}"""
    count = len(edges) - 1
    out = {}

    def add(name, t, weight):
        row = out.setdefault(name, np.zeros(count))
        np.add.at(row, np.clip(np.searchsorted(edges, t, side="right") - 1, 0, count - 1), weight)

    for number, cut in enumerate(cuts):
        t = cut["low"] + (cut["high"] - cut["low"]) * (np.arange(PIECES) + 0.5) / PIECES
        if number == 0:
            add("P4", t, cut["yield"] / PIECES)
        elif number > 3:
            add(f"cut_{number}", t, cut["yield"] / PIECES)
        else:
            row = np.array([cut[k] for k in ("paraffins", "naphthenes", "aromatics")])
            row *= cut["yield"] / row.sum()
            cells = np.array([(t >= carbon.OPEN[f]).astype(float) for f in "PNA"])
            for _ in range(5000):
                before = cells.copy()
                cells *= (row / cells.sum(1))[:, None]
                cells *= row.sum() / PIECES / cells.sum(0)
                if np.abs(cells - before).max() < 1e-13 * row.sum() / PIECES:
                    break
            for f, weights in zip("PNA", cells):
                for n, low, high in carbon.groups(f):
                    here = (t > low) & (t <= high)
                    if here.any():
                        add("P5" if (f, n) == ("N", 5) else f"{f}{min(n, 10)}", t[here], weights[here])
    return out


def settle(w, at):
    """Newton's steps of crude_tower_reference.py from a neighbor's answer. This one gives up early."""
    l, v, t, split = [a.copy() for a in at]
    n, cuts, best, idle = w.n, w.c, np.inf, 0
    for _ in range(60):
        left, jacobian = w.system(l, v, t, split)
        worst = np.abs(left).max()
        if worst < 1e-12:
            w.l, w.v, w.t, w.split = l, v, t, split
            return l, v, t, split
        best, idle = (worst, 0) if worst < best else (best, idle + 1)
        if idle > 12:
            break
        a, b, d, e = np.split(spsolve(jacobian, -left), [n * cuts, 2 * n * cuts, 2 * n * cuts + n - 1])
        share = min(1.0, 15.0 / np.abs(d).max(), 0.15 / np.abs(e).max())
        l = np.maximum(l + share * a.reshape(n, cuts), 0.1 * l)
        v = np.maximum(v + share * b.reshape(n, cuts), 0.1 * v)
        t[1:] += share * d
        split = split + share * e
    raise ValueError(f"{best:.1e} left")


def solved(cuts):
    """The plant's tower on Leona at the plant's cut points, and Leona's weight in each slice, kg/h."""
    plant = tower.Tower()
    at = plant.solve()
    ends = np.array([0.0] + [c["high"] for c in cuts])
    over = np.minimum(np.append(0, np.cumsum([c["yield"] for c in cuts])) / 100, 1.0)
    below = lambda t: np.interp(t, ends, over)
    kg_h = plant.g["crude"] * 1000 / 24
    edges = plant.edges[:-1]
    mass = np.append(np.diff(below(edges)), 1 - below(edges[-1])) * kg_h
    # Inside a measured cut one Watson factor holds.
    cube = np.cbrt(1.8 * plant.boil)
    own = np.searchsorted(ends[1:], plant.boil - tower.ZERO, side="right")
    gravity = cube.copy()
    for i, cut in enumerate(cuts):
        here = own == i
        if here.any():
            gravity[here] *= cut.get("specific_gravity", 0.63) * np.sum(mass[here] / cube[here]) / np.sum(mass[here])
    b = plant.boil
    molar = 42.965 * np.exp(2.097e-4 * b - 7.78712 * gravity + 2.08476e-3 * b * gravity) * b**1.26007 * gravity**4.98308
    first = plant.fed * plant.molar
    reached = below(np.array(CUT_POINTS))
    gone = sum(plant.g[f"{k}_flow"] for k in [*tower.SIDES, "residue"]) * 1000
    liquid = plant.g["naphtha_flow"] * 1000 / (kg_h - gone)
    names = list(plant.flows)
    wanted = {names[0]: liquid * reached[0] * kg_h} | dict(zip(names[1:], np.diff(reached) * kg_h))
    x, step = 0.0, 0.25
    while x < 1.0:
        y = min(1.0, x + step)
        w = tower.Tower()
        w.gravity = (1 - y) * plant.gravity + y * gravity
        w.molar = (1 - y) * plant.molar + y * molar
        w.fed = ((1 - y) * first + y * mass) / w.molar
        w.arrange(tower.TRAYS, tower.FEED, tower.SIDES, tower.PUMPS, {k: (1 - y) * plant.flows[k] + y * wanted[k] for k in names}, 101325.0)
        try:
            at = settle(w, at)
            x = y
        except ValueError:
            step /= 2
            if step < 0.004:
                raise
    return w, mass


def table():
    cuts = leona()
    w, mass = solved(cuts)
    edges = np.append(w.edges[:-1], END)
    parts = lumps(cuts, edges)
    rows = [("stage", str(i), t - tower.ZERO) for i, t in enumerate(w.t)]
    whole = sum(p.sum() for p in parts.values())
    rows += [("crude", k, 100 * p.sum() / whole) for k, p in parts.items()]
    leaves = {"gas": w.v[0] * w.molar, "residue": w.l[tower.TRAYS] * w.molar} | {k: w.product(k, w.l, w.split) for k in w.flows}
    for product in PRODUCTS:
        for name, p in parts.items():
            share = lambda which: float(np.sum(p / p.sum() * leaves[which] / mass))
            if name == "P4":  # the network knows butane only as a gas, and the heavy cuts only as liquids
                found = float(product == "gas")
            elif name.startswith("cut_"):
                found = {"gas": 0.0, "naphtha": share("gas") + share("naphtha")}.get(product, None)
                found = share(product) if found is None else found
            else:
                found = share(product)
            rows.append((product, name, found))
    return "place\tname\tvalue\n" + "".join(f"{a}\t{b}\t{v:.8f}\n" for a, b, v in rows)


def main():
    text = table()
    if "--check" not in sys.argv[1:]:
        PATH.write_text(text, encoding="utf-8")
        return print(f"{PATH.name}: {text.count(chr(10)) - 1} rows")
    old, new = ([line.split("\t") for line in t.splitlines()[1:]] for t in (PATH.read_text(encoding="utf-8"), text))
    if [r[:2] for r in old] != [r[:2] for r in new]:
        raise SystemExit("other rows than in the file")
    worst = max(abs(float(a[2]) - float(b[2])) for a, b in zip(old, new))
    print(f"{len(new)} rows, largest difference {worst:.1e}")
    if worst > 1e-6:
        raise SystemExit("the file differs")


if __name__ == "__main__":
    main()
