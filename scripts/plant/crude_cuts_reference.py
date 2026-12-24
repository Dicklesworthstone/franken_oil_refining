#!/usr/bin/env python3
"""Give the cuts of 37 real crudes their density by Watson's factor and write tests/fixtures/plant/crude_cuts_reference.tsv.

    python3 scripts/plant/crude_cuts_reference.py [--check | --score]

A second calculation for `Cuts` of `crates/forl-unitops/src/crude/cuts.rs`. The crudes are those of `crude_cuts.tsv`: yield, density and sulfur of
each cut as Stratiev and others print them (Energies 2022, 15, 7765, supplement). The rule by which the laws are judged was written on the
bead (RC-33.20) before the first run. `--check` compares with the file. `--score` prints the rule's numbers.
"""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from crude_tower_reference import FIXTURES, SHAPE, SHAPE_ENDS

PATH = FIXTURES / "crude_cuts_reference.tsv"
ZERO, WATER = 273.15, 0.999019  # K, g/cm3 at 60 °F
STEP, LAST, END = 10, 600, 900  # °C: width of a cut, what boils above is one cut there, all has boiled
SLIP = 0.05  # g/cm3 from the mean of both neighbors
BANDS = {"naphtha": (70, 180), "middle distillate": (180, 360), "gas oil": (380, 550)}


def table():
    borders, crudes = {}, {}
    for line in (FIXTURES / "crude_cuts.tsv").read_text(encoding="utf-8").splitlines()[1:]:
        nr, name, quantity, _, printed = line.split("\t")
        if nr == "0":
            borders[quantity] = [tuple(int(e) if e else None for e in cut.split("-")) for cut in printed.split()]
        else:
            cells = [None if c == "-" else float(c.replace(",", ".")) for c in printed.split()]
            crudes.setdefault(name, {})[quantity] = cells
    for name, crude in crudes.items():
        crude["yield"] = dict(zip(borders["yield"], crude["yield"]))
        for quantity in ("density", "sulfur"):
            cells = crude[quantity]
            if name == "Caspian H":  # printed one column too far to the left
                assert cells[-1] is None
                cells = [None, *cells[:-1]]
            cells = dict(zip(borders[quantity], cells))
            pair = [cells[70, 100], cells[100, 110]]
            if pair.count(None) == 1:  # one cell for both
                cells[70, 110] = pair[0] or pair[1]
                cells[70, 100] = cells[100, 110] = None
            crude[quantity] = {cut: v for cut, v in cells.items() if v is not None}
    return crudes


def family(name):
    """Crudes that count as one among "all others"."""
    if not name or name in ("KEB", "Kuwait L"):
        return name and "Kuwait"
    first = name.split()[0].rstrip("12")
    return first if first in ("Arab", "Basrah", "CPC", "Kazakh") else name


def slips(density):
    """Densities far from the mean of their neighbors: slips of the print."""
    cuts = sorted((c for c in density if c[1] is not None))
    return [b for a, b, c in zip(cuts, cuts[1:], cuts[2:]) if abs(density[b] - (density[a] + density[c]) / 2) > SLIP]


def borders(crudes):
    return sorted({c for crude in crudes.values() for c in crude["density"] if c != (70, 110)}, key=lambda c: c[0])


class Oil:
    """A crude as the twin sees it: its boiling curve and the density of the whole."""

    def __init__(self, crude, end=END):
        yields = list(crude["yield"].values())
        self.total = sum(yields)
        at, share = [0.0], [0.0]
        below = (100 - self.total) / 100
        for (_, high), y in crude["yield"].items():
            below += y / 100
            if high is None:
                high, below = end, 1.0
            if below > share[-1] + 1e-12:
                at.append(float(high))
                share.append(below)
        self.edges = np.append(np.arange(0, LAST + STEP, STEP), end).astype(float)
        self.mass = np.diff(np.interp(self.edges, at, share))
        self.boil = np.append((self.edges[:-2] + self.edges[1:-1]) / 2, LAST) + ZERO
        self.root = np.cbrt(1.8 * self.boil)
        self.whole = crude["whole"][0]
        self.watson, self.density = self.even(np.ones(len(self.mass)))

    def even(self, shape):
        """The factor with which the volumes add up, and each narrow cut's density in g/cm3."""
        watson = 1 / self.whole / np.sum(self.mass * shape / self.root) * WATER
        return watson, WATER * self.root / (watson * shape)

    def inside(self, cut):
        low, high = cut
        return (self.edges[:-1] >= low) & (self.edges[:-1] < (high or 1e9))

    def of(self, cut, density=None):
        """Density of a printed cut from its narrow ones."""
        d = self.density if density is None else density
        i = self.inside(cut)
        return self.mass[i].sum() / (self.mass[i] / d[i]).sum()

    def twin(self):
        """Densities as `Cuts` gives them, with the shape of all 37 crudes."""
        return self.even(SHAPE[np.searchsorted(SHAPE_ENDS, self.boil - ZERO, side="right")])[1]


def outside(density, low, high):
    return not low <= density.min() / WATER <= density.max() / WATER <= high


def judged(crude):
    out = set(slips(crude["density"]))
    return [c for c in crude["density"] if c[0] >= 70 and c[1] is not None and c not in out]


def mean_of_others(name, crudes, value):
    """The mean over all crudes that are not related to this one. Relatives count as one. `value`: of a crude, or None."""
    families = {}
    for other in crudes:
        if family(other) != family(name) and (v := value(other)) is not None:
            families.setdefault(family(other), []).append(v)
    return np.mean([np.mean(v) for v in families.values()])


def measured(crude, cut):
    return crude["density"].get(cut) if cut not in slips(crude["density"]) else None


def ratios(name, crudes, oils):
    """The mean ratio of each cut's Watson factor to its crude's own, in all crudes that are not related to this one."""
    means = {}
    for cut in borders(crudes):
        means[cut] = mean_of_others(name, crudes, lambda n: (d := measured(crudes[n], cut)) and oils[n].of(cut) / d)
    means[360, 380] = (means[340, 360] + means[380, 390]) / 2
    return means


def shape_for(name, crudes, oils):
    means = ratios(name, crudes, oils)
    shape = np.ones(len(oils[name].mass))
    for cut, value in means.items():
        shape[oils[name].inside(cut)] = value
    return shape


def typical(name, cut, crudes, oils):
    if cut == (70, 110):
        i, j = (oils[name].mass[oils[name].inside(c)].sum() for c in ((70, 100), (100, 110)))
        a, b = (typical(name, c, crudes, oils) for c in ((70, 100), (100, 110)))
        return (i + j) / (i / a + j / b)
    return mean_of_others(name, crudes, lambda n: measured(crudes[n], cut))


def sulfur_ratio(name, cut, crudes):
    wanted = [cut] if cut != (70, 110) else [(70, 100), (100, 110)]
    share = lambda c: mean_of_others(name, crudes, lambda n: (s := crudes[n]["sulfur"].get(c)) and np.log(s / crudes[n]["whole"][1]))
    return np.exp(np.mean([share(c) for c in wanted]))


rms = lambda v: float(np.sqrt(np.mean(np.square(v))))


def score(end=END, say=print):
    crudes = table()
    oils = {n: Oil(c, end) for n, c in crudes.items()}
    left_out = [n for n, o in oils.items() if not 95 <= o.total <= 100.5]
    kept = [n for n in crudes if n not in left_out]
    refused = [n for n in kept if outside(oils[n].density, 0.64, 1.0)]
    rows = {}
    for n in kept:
        shape = shape_for(n, crudes, oils)
        shaped = oils[n].even(shape)[1]
        cuts = judged(crudes[n])
        rows[n] = {
            "cuts": cuts,
            "one": np.array([oils[n].of(c) - crudes[n]["density"][c] for c in cuts]),
            "typical": np.array([typical(n, c, crudes, oils) - crudes[n]["density"][c] for c in cuts]),
            "shape": np.array([oils[n].of(c, shaped) - crudes[n]["density"][c] for c in cuts]),
        }
    say(f"end {end} °C; left out {left_out}; refused before {refused}, now {[n for n in kept if outside(oils[n].twin(), 0.62, 1.076)]}; slips {[(n, c) for n in crudes for c in slips(crudes[n]['density'])]}")
    for title, names in (("accepted by the twin", [n for n in kept if n not in refused]), ("all", kept)):
        total = {k: rms(np.concatenate([rows[n][k] for n in names])) for k in ("one", "typical", "shape")}
        each = {n: {k: rms(rows[n][k]) for k in total} for n in names}
        count = sum(len(rows[n]["cuts"]) for n in names)
        say(f"{title}: {len(names)} crudes, {count} cuts: one factor {total['one']:.5f}, typical crude {total['typical']:.5f}, typical shape {total['shape']:.5f} g/cm3")
        say(f"   one beats typical crude in {sum(e['one'] < e['typical'] for e in each.values())}, shape beats one in {sum(e['shape'] < e['one'] for e in each.values())}, shape beats typical crude in {sum(e['shape'] < e['typical'] for e in each.values())}")
    return crudes, oils, rows, refused


def details(crudes, oils, rows, refused):
    print("\ncrude, factor, sum of yields, RMS one / typical / shape, light end and residue one factor minus measured")
    for n, r in rows.items():
        o, d = oils[n], crudes[n]["density"]
        ends = [f"{o.of(c) - d[c]:+.3f}" if c in d else "-" for c in ((0, 70), (550, None))]
        print(f"{n:12} {o.watson:6.3f} {o.total:7.2f}  {rms(r['one']):.4f} {rms(r['typical']):.4f} {rms(r['shape']):.4f}  {ends} {'refused' if n in refused else ''}")
    print("\nby cut: mean and RMS of one factor minus measured, RMS with the shape")
    for cut in sorted({c for r in rows.values() for c in r["cuts"]}):
        one = [r["one"][r["cuts"].index(cut)] for r in rows.values() if cut in r["cuts"]]
        shaped = [r["shape"][r["cuts"].index(cut)] for r in rows.values() if cut in r["cuts"]]
        print(f"{cut[0]}-{cut[1]}: {np.mean(one):+.4f} {rms(one):.4f} {rms(shaped):.4f} ({len(one)})")
    print("\nsulfur: factor of the typical error, typical distribution and rival 'as in the crude'")
    for band, (low, high) in BANDS.items():
        own, rival = [], []
        for n in rows:
            for cut, s in crudes[n]["sulfur"].items():
                if cut[0] >= low and cut[1] is not None and cut[1] <= high:
                    whole = crudes[n]["whole"][1]
                    own.append(np.log(whole * sulfur_ratio(n, cut, crudes) / s))
                    rival.append(np.log(whole / s))
        print(f"{band}: {np.exp(rms(own)):.2f} against {np.exp(rms(rival)):.2f} ({len(own)} cuts)")
    print("\nclosure: density and sulfur of the whole crude from its cuts, over the printed ones")
    for n, crude in crudes.items():
        o = oils[n]
        out = []
        for quantity in ("density", "sulfur"):
            cells = dict(crude[quantity])
            cells = {c: v for c, v in cells.items() if not (quantity == "density" and c in slips(crude["density"]))}
            value = np.full(len(o.mass), np.nan)
            for c, v in cells.items():
                value[o.inside(c)] = v
            known = ~np.isnan(value)
            if known[-1]:
                value = np.interp(o.boil, o.boil[known], value[known])
                got = 1 / np.sum(o.mass / value) if quantity == "density" else np.sum(o.mass * value)
                out.append(got / crude["whole"][quantity == "sulfur"])
            else:
                out.append(np.nan)
        print(f"{n:12} {out[0]:.4f} {out[1]:.3f}")


def text():
    """A crude's row has one value for each printed density cut. One value for 70 to 110 °C stands under 70 to 100."""
    crudes = table()
    oils = {n: Oil(c) for n, c in crudes.items()}
    found = [round(v, 4) for _, v in sorted(ratios(None, crudes, oils).items(), key=lambda r: r[0][0])]
    if found != SHAPE.tolist():
        raise SystemExit(f"the twin's shape is not the one of these crudes: {found}")
    cuts = borders(crudes)
    lines = ["crude\tquantity\t" + " ".join(f"{a}-{b or ''}" for a, b in cuts)]
    for n, crude in crudes.items():
        oil = oils[n]
        shaped = oil.even(shape_for(n, crudes, oils))[1]
        twin = oil.twin()
        cells = lambda have, value: " ".join(f"{value(c):.6f}" if c in have else "-" for c in [(70, 110) if c == (70, 100) and (70, 110) in have else c for c in cuts])
        d, s = crude["density"], crude["sulfur"]
        lines += [
            f"{n}\tone_factor\t{cells(d, oil.of)}",
            f"{n}\ttypical_crude\t{cells(d, lambda c: typical(n, c, crudes, oils))}",
            f"{n}\ttypical_shape\t{cells(d, lambda c: oil.of(c, shaped))}",
            f"{n}\ttwin\t{cells(d, lambda c: oil.of(c, twin))}",
            f"{n}\tsulfur\t{cells(s, lambda c: crude['whole'][1] * sulfur_ratio(n, c, crudes))}",
        ]
    return "\n".join(lines) + "\n"


def main():
    if "--score" in sys.argv[1:]:
        details(*score())
        for end in (750, 1100):
            score(end)
        return
    new = text()
    if "--check" not in sys.argv[1:]:
        PATH.write_text(new, encoding="utf-8")
        return print(f"{PATH.name}: {new.count(chr(10)) - 1} rows")
    if new != PATH.read_text(encoding="utf-8"):
        raise SystemExit("the file differs")
    print(f"{new.count(chr(10)) - 1} rows as in the file")


if __name__ == "__main__":
    main()
