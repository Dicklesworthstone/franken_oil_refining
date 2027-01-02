#!/usr/bin/env python3
"""The plant's crude tower (Radu 2022) on Leona crude, in the network's components. The second calculation of RC-33.50.

    python3 scripts/plant/leona_reference.py [--check]

Writes tests/fixtures/plant/leona_reference.tsv: the temperature of every stage in degC, the crude's components in wt%, and the share of each component
that leaves with each product. `--check` calculates them again and compares.

The tower is crude_tower_reference.py's. Its own start is too far from Leona, so it walks there from the plant's crude in steps. The carbon numbers follow
carbon_numbers_reference.py: families and slices of the boiling curve are scaled in turn until both sums are right. FORL has a closed formula instead.
The residue above 968 degF is divided as the bead of RC-33.54 says. Its volumes follow the law of heavy_end_reference.py.
"""
import csv
import sys
from pathlib import Path

import numpy as np
from scipy.sparse.linalg import spsolve

sys.path.insert(0, str(Path(__file__).resolve().parent))
import carbon_numbers_reference as carbon
import crude_tower_reference as tower
from crude_cuts_reference import table as crudes
from heavy_end_reference import Law, mean_of_families, printed, volumes
from vacuum_tower_reference import molar_mass
from gaps import greatest  # noqa: E402

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
PATH = PLANT / "leona_reference.tsv"
CUT_POINTS = [153.0, 216.4, 246.4, 308.9, 326.9]  # degC, the bead's rule
DIVIDED = [550.0, 600.0]  # degC, where the residue is divided: the vacuum tower's cut point of 1,022 degF, and 600
LAST, STEP = 700.0, 10.0  # degC, the end of the slices, and the distance of the curve's points above the last measured cut
PIECES = 20_000  # of each measured naphtha
GROUPS = ["paraffins", "naphthenes", "aromatics"]
PRODUCTS = ["gas", "naphtha", *tower.SIDES, "residue"]


def leona(above="law"):
    return measured("leona", above)


def measured(crude, above="law"):
    """The cuts as printed: from and to in degC, wt%, gravity, and the totals of the three naphthas. A cut begins where its neighbor ends: once Merey's
    page prints 765 for 756 degF. What Leona holds below 68 degF is its gas, and Merey holds none."""
    out = {0: {"yield": 0.0, "cut_to": 68.0}}
    with open(PLANT / "figures.tsv", encoding="utf-8") as f:
        for r in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE):
            kind, _, number = r["case"].partition(f"/{crude}-")
            if kind in ("crude", "naphtha") and number:
                out.setdefault(int(number), {})[r["quantity"]] = float(r["printed"].replace(",", "").lstrip("<"))
    c = lambda f: (f - 32) / 1.8
    cuts = [dict(v, low=0.0, high=c(v["cut_to"]) if "cut_to" in v else None) for _, v in sorted(out.items())]
    for before, cut in zip(cuts, cuts[1:]):
        cut["low"] = before["high"]
    for cut in cuts[4:]:
        cut["held"] = held(cut)
    return cuts[:-1] + divided(cuts, *heavy_end(crude, above))


def mixed(parts):
    """[(cuts, share of the weight)] in one tank: weights, volumes and what the cuts hold add up."""
    if len(parts) == 1:
        return parts[0][0]
    out = []
    for number, same in enumerate(zip(*(cuts for cuts, _ in parts), strict=True)):
        weight = np.array([share * cut["yield"] for cut, (_, share) in zip(same, parts)])
        whole = weight.sum()
        high = max(cut["high"] for cut in same)
        volume = sum(w / cut.get("specific_gravity", 0.63) for w, cut in zip(weight, same))
        cut = {"low": same[0]["low"], "high": high, "yield": whole, "specific_gravity": whole / volume}
        if 1 <= number <= 3:
            for group in GROUPS:
                cut[group] = sum(w * c[group] / sum(c[g] for g in GROUPS) for w, c in zip(weight, same)) / whole
        if number > 3:
            cut["held"] = sum(w * c["held"] for w, c in zip(weight, same)) / whole
        if any("inside" in c for c in same):
            t = np.unique(np.concatenate([c["inside"][0] for c in same]))
            cut["inside"] = t, sum(w * np.interp(t, *c["inside"]) for w, c in zip(weight, same)) / whole
        out.append(cut)
    return out


def held(cut):
    """Hydrogen, sulfur, nitrogen, vanadium and carbon residue in 100 of a cut's weight."""
    sulfur, nitrogen = cut["sulfur"], cut.get("nitrogen", 0.0) / 1e4
    rest = 100 - sulfur - nitrogen
    # The assay prints no carbon to hydrogen for its residue: National Bureau of Standards, Miscellaneous Publication 97 (1929).
    hydrogen = rest / (1 + cut["carbon_to_hydrogen"]) if "carbon_to_hydrogen" in cut else 26 - 15 * cut["specific_gravity"]
    return np.array([hydrogen, sulfur, nitrogen, cut.get("vanadium", 0.0) / 1e4, cut.get("carbon_residue", 0.0)])


def heavy_end(crude, above):
    """What boils above the last measured cut: the share of the residue's volume below a temperature in degC, and where the curve ends.

    `law`: Riazi's distribution, led through the end of the last cut. `line`: on with the slope of the last 100 K. `average`: up to 550 degC half of what
    other crudes have by weight between 490 and 550 degC, and the law from there on."""
    points = volumes(crude, printed())
    last, share = points[-1]
    law, *_ = Law.fit(points)

    def through(at, there):
        law.a = law.b * ((at + tower.ZERO - law.start) / law.start) ** law.b / -np.log(1 - there)

    through(last, share)
    below = lambda t: law.share(t + tower.ZERO)
    if above == "line":
        slope = (share - np.interp(last - 100, *points.T)) / 100
        return lambda t: np.minimum((np.asarray(t) - last) * slope / (1 - share), 1.0), last + (1 - share) / slope
    if above == "average":
        more = mean_of_families({name: crude["yield"][490, 550] for name, crude in crudes().items()}) / 200
        through(550.0, share + more)
        below = lambda t: np.where(np.asarray(t) < 550, share + more * (np.asarray(t) - last) / (550 - last), law.share(np.asarray(t) + tower.ZERO))
    end = law.start * (1 + (-law.a / law.b * np.log(0.01)) ** (1 / law.b)) - tower.ZERO  # 99 vol% have boiled
    return lambda t: (below(t) - share) / (1 - share), end


def divided(cuts, over, end):
    """The residue in pieces. Volumes by the law, density by the last cut's Watson factor, contents on the line through the last two cuts."""
    before, last, whole = cuts[-3:]
    middle = lambda cut: (cut["low"] + cut["high"]) / 2
    pieces, left = [], np.array([1.0, 1.0, *whole["held"]])
    for low, high in zip([whole["low"], *DIVIDED], DIVIDED):
        at = (low + high) / 2
        volume = over(high) - over(low)
        gravity = last["specific_gravity"] * np.cbrt((at + tower.ZERO) / (middle(last) + tower.ZERO))
        weight = volume * gravity / whole["specific_gravity"]
        inside = last["held"] + (last["held"] - before["held"]) * (at - middle(last)) / (middle(last) - middle(before))
        left -= [volume, weight, *(weight * inside)]
        pieces.append({"low": low, "high": high, "specific_gravity": gravity, "yield": weight * whole["yield"], "held": inside})
    pieces.append({"low": DIVIDED[-1], "high": end, "specific_gravity": left[1] / left[0] * whole["specific_gravity"], "yield": left[1] * whole["yield"], "held": left[2:] / left[1]})
    for piece in pieces:
        t = np.append(np.arange(piece["low"], min(piece["high"], LAST) - 1e-9, STEP), piece["high"])
        if piece["high"] > LAST:
            t = np.insert(t, -1, LAST)
        inside = (over(t) - over(t[0])) / (over(t[-1]) - over(t[0]))
        piece["inside"] = t, inside
    return pieces


def curve(cuts):
    """degC, and what boils below in shares of the weight."""
    t, over, below = [0.0], [0.0], 0.0
    for cut in cuts:
        ends, inside = cut.get("inside", ([cut["low"], cut["high"]], np.array([0.0, 1.0])))
        t += list(ends[1:])
        over += list(below + cut["yield"] / 100 * inside[1:])
        below += cut["yield"] / 100
    return np.array(t), np.minimum(over, 1.0)


def lumps(cuts, edges):
    """{component: wt% of the crude in each slice}"""
    count = len(edges) - 1
    out = {}

    def add(name, t, weight):
        row = out.setdefault(name, np.zeros(count))
        np.add.at(row, np.clip(np.searchsorted(edges, t, side="right") - 1, 0, count - 1), weight)

    below = lambda t: np.interp(t, *curve(cuts))
    for number, cut in enumerate(cuts):
        t = cut["low"] + (cut["high"] - cut["low"]) * (np.arange(PIECES) + 0.5) / PIECES
        if number == 0:
            add("P4", t, cut["yield"] / PIECES)
        elif number > 3:
            out[f"cut_{number}"] = 100 * np.diff(below(np.clip(edges, cut["low"], cut["high"])))
        else:
            row = np.array([cut[k] for k in GROUPS])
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


def solved(cuts, wet=False):
    """The plant's tower on Leona at the plant's cut points, and Leona's weight in each slice, kg/h. `wet`: with the water that a desalter leaves in the
    crude, as much as a refinery in Southeast Asia prints for its own. The heater has made steam of it."""
    plant = tower.Tower(last=LAST)
    at = plant.solve()
    ends = np.array([0.0] + [c["high"] for c in cuts])
    below = lambda t: np.interp(t, *curve(cuts))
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
    molar = molar_mass(plant.boil, gravity)
    with open(PLANT / "figures.tsv", encoding="utf-8") as file:
        percent = [float(line.split("\t")[2]) for line in file if line.startswith("desalter/southeast-asia\twater_and_sediment_out\t")]
    water = percent[0] / 100 * np.sum(mass / gravity) / 1000 if wet else 0.0  # t/h: a cubic meter of it weighs as much as the gravities count from
    first = plant.fed * plant.molar
    reached = below(np.array(CUT_POINTS))
    gone = sum(plant.g[f"{k}_flow"] for k in [*tower.SIDES, "residue"]) * 1000
    liquid = plant.g["naphtha_flow"] * 1000 / (kg_h - gone)
    names = list(plant.flows)
    wanted = {names[0]: liquid * reached[0] * kg_h} | dict(zip(names[1:], np.diff(reached) * kg_h))
    x, step = 0.0, 0.25
    while x < 1.0:
        y = min(1.0, x + step)
        w = tower.Tower(last=LAST, feed_steam=y * water)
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


def table(cuts):
    w, mass = solved(cuts)
    edges = np.append(w.edges[:-1], cuts[-1]["high"])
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
    text = table(leona())
    if "--check" not in sys.argv[1:]:
        PATH.write_text(text, encoding="utf-8")
        return print(f"{PATH.name}: {text.count(chr(10)) - 1} rows")
    old, new = ([line.split("\t") for line in t.splitlines()[1:]] for t in (PATH.read_text(encoding="utf-8"), text))
    if [r[:2] for r in old] != [r[:2] for r in new]:
        raise SystemExit("other rows than in the file")
    worst = greatest(abs(float(a[2]) - float(b[2])) for a, b in zip(old, new))
    print(f"{len(new)} rows, largest difference {worst:.1e}")
    if worst > 1e-6:
        raise SystemExit("the file differs")


if __name__ == "__main__":
    main()
