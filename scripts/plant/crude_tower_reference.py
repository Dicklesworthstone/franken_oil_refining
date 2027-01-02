#!/usr/bin/env python3
"""Solve a crude tower with SciPy and write tests/fixtures/plant/crude_tower_reference.tsv.

    python3 scripts/plant/crude_tower_reference.py [--check | --score]

A second implementation of `crates/forl-unitops/src/crude/{cuts,tower}.rs`. The Rust code solves the balance of one cut after another
and iterates on temperatures and vapor ratios. Here the flow of every cut in the liquid and in the vapor of every tray, the
temperatures and the splits are the unknowns of one sparse Newton system, with each balance written out (Naphtali and Sandholm's way).
The laws are typed in again from their prints; water is IAPWS SR1-86(1992) and GRI-Mech 3.0.
The inputs are the printed ones of `crude-column/radu` in tests/fixtures/plant/figures.tsv. `--check` compares with the file.
`--score` prints how far the tower is from the plant, and how that moves with everything that the prints leave open.
"""
import csv
import sys
from pathlib import Path

import numpy as np
import scipy.sparse as sp
from scipy.sparse.linalg import spsolve

sys.path.insert(0, str(Path(__file__).resolve().parent))
from amine_reference import water
from gaps import greatest  # noqa: E402

FIXTURES = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
PATH = FIXTURES / "crude_tower_reference.tsv"
R, WATER, ZERO, BTU = 8.31446261815324, 18.015, 273.15, 2326.0  # J/(mol K), kg/kmol, K, J/kg per Btu/lb
TRAYS, FEED, SIX = 42, 39, 6
SIDES = {"kerosene": (12, 10), "light_diesel": (20, 19), "diesel": (25, 23), "gas_oil": (35, 34)}  # tray drawn from, returned to
PUMPS = {"naphtha": (4, 1), "kerosene": (12, 10), "diesel": (25, 23)}


# How a cut's Watson factor stands to its crude's: upper end of the cut in °C, mean ratio in 37 crudes (crude_cuts_reference.py --score).
SHAPE_ENDS = [70, 100, 110, 130, 150, 170, 180, 200, 220, 240, 260, 280, 300, 320, 340, 360, 380, 390, 430, 470, 490, 540, 550]
SHAPE = np.array([1.0432, 1.0176, 1.0099, 1.0070, 1.0043, 1.0031, 1.0024, 0.9993, 1.0020, 1.0032, 0.9991, 0.9934, 1.0020, 1.0070, 1.0009, 0.9995, 1.0038, 1.0081, 1.0119, 1.0145, 1.0170, 1.0207, 1.0231, 0.9670])


def figures(case):
    with open(FIXTURES / "figures.tsv", newline="") as f:
        rows = [r for r in csv.DictReader(f, delimiter="\t") if r["case"] == case]
    return {r["quantity"]: float(r["printed"].replace(",", "")) for r in rows}


def vapor_pressure(t, boil):
    """Maxwell and Bonnell's charts for a Watson factor of 12 (Jechura's slides, p. 93, there in °R), in Pa, and its slope."""
    per = 748.1 * (1 / (1.8 * boil) - 0.0002867)
    x = (1 / (1.8 * t) - 0.0002867) / per
    a, b, c, d = np.where(
        x > 0.002184346,
        np.array([3000.538, 6.761560, 43.0, 0.987672])[:, None, None],
        np.where(x < 0.001201343, np.array([2770.085, 6.412631, 36.0, 0.989679])[:, None, None], np.array([2663.129, 5.994296, 95.76, 0.972546])[:, None, None]),
    )
    p = 10 ** ((a * x - b) / (c * x - d)) * 133.322368
    return p, p * np.log(10) * (b * c - a * d) / (c * x - d) ** 2 * (-1 / (1.8 * t**2)) / per


def heats(t, gravity):
    """Of the liquid and of its vapor, J/kg above the liquid at 0 °C, with their slopes: NBS Miscellaneous Publication 97, eqs. 5 and 6."""
    gravity = np.clip(gravity, 0.64, 1.0)
    f, root = 1.8 * (t - ZERO) + 32, np.sqrt(gravity)
    liquid = BTU * (0.388 * (f - 32) + 0.000225 * (f**2 - 32**2)) / root
    slope = 1.8 * BTU * (0.388 + 0.00045 * f) / root
    return liquid, slope, liquid + BTU * (110.9 - 0.09 * f) / gravity, slope - 1.8 * BTU * 0.09 / gravity


def steam(t):
    """J/kg, GRI-Mech 3.0, 200 to 1000 K."""
    a = (4.19864056, -2.0364341e-03, 6.52040211e-06, -5.48797062e-09, 1.77197817e-12)
    return R / WATER * 1000 * sum(c * t ** (i + 1) / (i + 1) for i, c in enumerate(a)), R / WATER * 1000 * sum(c * t**i for i, c in enumerate(a))


class Tower:
    def __init__(self, width=15.0, efficiency=1.0, liquid=1.0, latent=1.0, gauge=True, smooth=False, shaped=True, last=600.0, **change):
        g = figures("crude-column/radu")
        curve = figures("crude-column/radu-boiling")
        at = np.array([0.0] + [float(k.split("_")[1]) for k in curve])
        share = np.array([0.0] + [v / 100 for v in curve.values()])
        self.below = (lambda c: np.interp(c, at, share)) if not smooth else __import__("scipy.interpolate").interpolate.PchipInterpolator(at, share)
        duty = figures("crude-column/radu-simulated")
        o = dict(
            feed_c=g["feed_temperature"], condenser_c=g["condenser_temperature"], top=g["top_pressure"], bottom=g["bottom_pressure"],
            main_steam=g["steam"], steam={k: duty.get(f"{k}_steam", 0.0) for k in SIDES}, steam_c=duty["steam_temperature"],
            duty={k: duty[f"{k}_pumparound"] for k in PUMPS}, cooling={k: g[f"{k}_pumparound_cooling"] for k in PUMPS},
            feed_steam=0.0,  # t/h, as hot as the feed
        )
        o.update(change)
        self.o, self.g, self.efficiency, self.factor = o, g, efficiency, (liquid, latent)
        kg_h = g["crude"] * 1000 / 24
        # Cuts of equal width up to 600 °C, and what boils above as one cut at 600 °C, where the law for the molar mass ends. Another `last` needs another law.
        edges = np.linspace(0, last, int(round(last / width)) + 1)
        self.edges = np.append(edges, at[-1])
        self.boil = np.append((edges[1:] + edges[:-1]) / 2, last) + ZERO
        mass = np.append(np.diff(self.below(edges)), 1 - self.below(last)) * kg_h
        # The cuts have the crude's mass and volume. Water at 60 °F: 8.33722 pounds in a US gallon.
        cube = np.cbrt(1.8 * self.boil)
        self.watson = g["crude_volume"] * 999.019 / np.sum(mass / cube)
        if shaped:
            cube /= SHAPE[np.searchsorted(SHAPE_ENDS, self.boil - ZERO, side="right")]
        self.gravity = cube / (g["crude_volume"] * 999.019 / np.sum(mass / cube))
        b, s = self.boil, self.gravity
        self.molar = 42.965 * np.exp(2.097e-4 * b - 7.78712 * s + 2.08476e-3 * b * s) * b**1.26007 * s**4.98308
        self.fed = mass / self.molar  # kmol/h
        self.c = len(b)
        flows = {k: g[f"{k}_flow"] * 1000 for k in ["naphtha", *SIDES]}
        self.arrange(TRAYS, FEED, SIDES, PUMPS, flows, 101325.0 if gauge else 0.0)

    def arrange(self, trays, feed, sides, pumps, flows, atmosphere):
        """The stages and what runs between them. `flows`: kg/h of the products, the light one first. Its name is also that of the first split."""
        o = self.o
        self.trays, self.feed, self.sides, self.pumps, self.flows = trays, feed, sides, pumps, flows
        self.m = 1 + len(sides) + len(pumps)  # splits: the reflux, the draws, the pumparounds
        self.stripped = [k for k in sides if o["steam"][k] > 0]
        self.n = n = 1 + trays + SIX * len(self.stripped)
        self.first = {k: 1 + trays + SIX * i for i, k in enumerate(self.stripped)}
        p = np.append(o["top"], np.linspace(o["top"], o["bottom"], trays)) * 1e5 + atmosphere
        self.p = np.concatenate([p] + [np.full(SIX, p[sides[k][0]]) for k in self.stripped])
        self.steam = np.zeros(n)  # kmol/h that rises from each stage
        self.steam[1 : trays + 1] = o["main_steam"] * 1000 / WATER
        self.steam[1 : feed + 1] += o["feed_steam"] * 1000 / WATER
        up = np.zeros((n, n))  # up[i, j]: the vapor of stage j comes to stage i
        fall = np.zeros((n, n))
        for j in range(1, trays + 1):
            up[j - 1, j] = 1
            if j < trays:
                fall[j + 1, j] = 1
        for k, s0 in self.first.items():
            draw, back = sides[k]
            blown = o["steam"][k] * 1000 / WATER
            self.steam[s0 : s0 + SIX] = blown
            self.steam[1 : back + 1] += blown
            up[back, s0] = 1
            for r in range(1, SIX):
                up[s0 + r - 1, s0 + r] = 1
                fall[s0 + r, s0 + r - 1] = 1
        # The liquid that comes to each stage is (fall + sum of split times change) of the liquid that leaves the stages.
        self.change = []
        first = np.zeros((n, n))
        first[1, 0] = 1  # reflux
        self.change.append(first)
        for k, (draw, back) in list(sides.items()) + list(pumps.items()):
            m = np.zeros((n, n))
            m[draw + 1, draw] = -1
            self.change.append(m)
        for i, k in enumerate(sides, 1):
            if k in self.first:
                self.change[i][self.first[k], sides[k][0]] = 1
        for i, (draw, back) in enumerate(pumps.values(), 1 + len(sides)):
            self.change[i][back, draw] = 1
        self.up, self.fall = up, fall
        self.reach = np.full(n, self.efficiency)
        self.reach[0] = 1.0
        self.fed_heat, self.flashed = self.flash(o["feed_c"] + ZERO, self.p[feed])

    def heats(self, t):
        l, dl, v, dv = heats(t, self.gravity)
        a, b = self.factor
        return a * l, a * dl, a * l + b * (v - l), a * dl + b * (dv - dl)

    def flash(self, t, p):
        k = vapor_pressure(np.array([[t]]), self.boil)[0][0] / p
        z = self.fed / self.fed.sum()
        # Steam in the feed is a part that never condenses. `f`: the share of all vapor, steam included, in vapor and liquid.
        blown = self.o["feed_steam"] * 1000 / WATER / self.fed.sum()
        lo, hi = 0.0, 1.0
        for _ in range(200):
            f = (lo + hi) / 2
            lo, hi = (f, hi) if np.sum(z * (k - 1) / (1 + f * (k - 1))) + blown / f > 0 else (lo, f)
        vapor = f * k * z / (1 + f * (k - 1)) * self.fed.sum() * self.molar
        l, _, v, _ = self.heats(t)
        kg = self.fed * self.molar
        return np.sum((kg - vapor) * l + vapor * v), vapor.sum() / kg.sum()

    def product(self, name, l, split):
        """kg/h of each cut."""
        if name == next(iter(self.flows)):
            return l[0] * (1 - split[0]) * self.molar
        i = 1 + list(self.sides).index(name)
        return (l[self.first[name] + SIX - 1] if name in self.first else split[i] * l[self.sides[name][0]]) * self.molar

    def system(self, l, v, t, split):
        n, c, o = self.n, self.c, self.o
        one, many = sp.identity(n), sp.identity(c)
        down = self.fall + sum(s * m for s, m in zip(split, self.change))
        fed = np.zeros((n, c))
        fed[self.feed] = self.fed
        total = self.fed.sum()
        rows, jac = [], []
        # 1. What comes to a stage leaves it, cut by cut.
        rows.append((down @ l + self.up @ v + fed - l - v) / total)
        jac.append([sp.kron(down - one, many), sp.kron(self.up - one, many), None, sp.csr_matrix(np.stack([(m @ l).ravel() for m in self.change], 1))])
        jac[-1] = [None if b is None else b / total for b in jac[-1]]
        # 2. The vapor that a stage makes itself is in equilibrium with its liquid; steam fills its share of the pressure.
        pass_by = np.eye(n) - (1 - self.reach)[:, None] * self.up
        made = pass_by @ v
        k, dk = vapor_pressure(t[:, None], self.boil[None])
        lsum, msum = l.sum(1), made.sum(1)
        wet = water(t[0])[0] / self.p[0]
        condensing = msum[0] * wet / (1 - wet) < self.steam[1]
        gas = msum + self.reach * self.steam
        gas[0] = msum[0] / (1 - wet) if condensing else msum[0] + self.steam[1]
        self.gone = gas[0] - msum[0]
        per = np.ones(n)
        per[0] = 1 / (1 - wet) if condensing else 1.0
        size = (total**2 * self.p)[:, None]
        rows.append((made * (lsum * self.p)[:, None] - k * l * gas[:, None]) / size)
        spread = lambda a: sp.diags((a / size).ravel())
        blocks = sp.kron(one, np.ones((c, c)), format="csr")  # sums over the cuts of one stage
        d_made = spread(np.repeat((lsum * self.p)[:, None], c, 1)) - spread(k * l * per[:, None]) @ blocks
        d_l = spread(made * self.p[:, None]) @ blocks - spread(k * gas[:, None])
        by_t = sp.csr_matrix(((-dk * l * gas[:, None] / size).ravel(), (np.arange(n * c), np.repeat(np.arange(n), c))), shape=(n * c, n))
        jac.append([d_l, d_made @ sp.kron(sp.csr_matrix(pass_by), many), by_t[:, 1:], None])
        # 3. Heat, on every stage but the condenser.
        hl, cl, hv, cv = self.heats(t[:, None])
        lm, vm = l * self.molar, v * self.molar
        hs, cs = steam(t)
        rising = (vm * hv).sum(1) + self.steam * WATER * hs
        warm = (vm * cv).sum(1) + self.steam * WATER * cs
        heat = (down - np.eye(n)) @ (lm * hl).sum(1) + (self.up - np.eye(n)) @ rising
        heat[self.feed] += self.fed_heat
        blown = steam(o["steam_c"] + ZERO)[0] * 1000
        heat[self.trays] += o["main_steam"] * blown
        heat[self.feed] += o["feed_steam"] * 1000 * steam(o["feed_c"] + ZERO)[0]
        for name, s0 in self.first.items():
            heat[s0 + SIX - 1] += o["steam"][name] * blown
        for name, (_, back) in self.pumps.items():
            heat[back] -= o["duty"][name] * 1e9
        big = 1e11
        rows.append(heat[1:] / big)
        beside = lambda m, a: sp.csr_matrix(m) @ sp.csr_matrix(((a * self.molar).ravel(), (np.repeat(np.arange(n), c), np.arange(n * c))), shape=(n, n * c))
        jac.append(
            [
                beside(down - np.eye(n), hl)[1:] / big,
                beside(self.up - np.eye(n), hv)[1:] / big,
                sp.csr_matrix((down - np.eye(n)) * (lm * cl).sum(1) + (self.up - np.eye(n)) * warm)[1:, 1:] / big,
                sp.csr_matrix(np.stack([m @ (lm * hl).sum(1) for m in self.change], 1))[1:] / big,
            ]
        )
        # 4. The products' flows and the heat that each pumparound gives off.
        kg = CRUDE = self.fed @ self.molar
        m, light = self.m, next(iter(self.flows))
        by_l, by_v, by_temp, by_split = np.zeros((m, n, c)), np.zeros((m, n * c)), np.zeros((m, n)), np.zeros((m, m))
        spec = np.empty(m)
        spec[0] = (1 - split[0]) * lm[0].sum() / kg - self.flows[light] / kg
        by_l[0, 0], by_split[0, 0] = (1 - split[0]) * self.molar / kg, -lm[0].sum() / kg
        for i, name in enumerate(self.sides, 1):
            j = self.first[name] + SIX - 1 if name in self.first else self.sides[name][0]
            s = 1.0 if name in self.first else split[i]
            spec[i] = (s * lm[j].sum() - self.flows[name]) / kg
            by_l[i, j] = s * self.molar / kg
            if name not in self.first:
                by_split[i, i] = lm[j].sum() / kg
        for i, (name, (j, _)) in enumerate(self.pumps.items(), 1 + len(self.sides)):
            cold, cool, _, _ = self.heats(t[j] - o["cooling"][name])
            given = np.sum(lm[j] * (hl[j] - cold))
            spec[i] = (split[i] * given - o["duty"][name] * 1e9) / big
            by_l[i, j] = split[i] * self.molar * (hl[j] - cold) / big
            by_temp[i, j] = split[i] * np.sum(lm[j] * (cl[j] - cool)) / big
            by_split[i, i] = given / big
        rows.append(spec)
        jac.append([sp.csr_matrix(by_l.reshape(m, n * c)), sp.csr_matrix(by_v), sp.csr_matrix(by_temp[:, 1:]), sp.csr_matrix(by_split)])
        return np.concatenate([np.ravel(r) for r in rows]), sp.bmat(jac, format="csc")

    def start(self):
        """A straight line of temperatures between the condenser and the feed, constant vapor ratios, and the flows that follow from them."""
        n, c = self.n, self.c
        t = np.empty(n)
        t[: self.trays + 1] = np.interp(np.arange(self.trays + 1), [0, 1, self.feed, self.trays], [self.o["condenser_c"], 130, 340, 335]) + ZERO
        for name, s0 in self.first.items():
            t[s0 : s0 + SIX] = t[self.sides[name][0]] - 5
        ratio = np.full(n, 0.3)  # vapor made over liquid, kmol/kmol
        ratio[0], ratio[1 : self.feed] = 0.4, 3.0
        split = np.array([0.7, 0.25, 0.1, 0.3, 0.2, 0.4, 0.3, 0.3])
        l = np.empty((n, c))
        strip = vapor_pressure(t[:, None], self.boil[None])[0] / self.p[:, None] * ratio[:, None]
        down = self.fall + sum(s * m for s, m in zip(split, self.change))
        for i in range(c):
            fed = np.zeros(n)
            fed[self.feed] = self.fed[i]
            l[:, i] = np.linalg.solve(np.eye(n) - down + (np.eye(n) - self.up) * strip[:, i], fed)
        return l, strip * l, t, split

    def solve(self, start=None, say=False):
        l, v, t, split = [a.copy() for a in (start or self.start())]
        n, c = self.n, self.c
        for turn in range(200):
            left, jac = self.system(l, v, t, split)
            worst = np.abs(left).max()
            if say:
                print(turn, f"{worst:.2e}")
            if worst < 1e-12:
                break
            step = spsolve(jac, -left)
            a, b, d, e = np.split(step, [n * c, 2 * n * c, 2 * n * c + n - 1])
            a, b = a.reshape(n, c), b.reshape(n, c)
            share = min(1.0, 15.0 / np.abs(d).max(), 0.15 / np.abs(e).max())
            # Flows stay positive: none shrinks below a tenth of what it was in one step.
            l, v = np.maximum(l + share * a, 0.1 * l), np.maximum(v + share * b, 0.1 * v)
            t[1:] += share * d
            split = split + share * e
        else:
            raise SystemExit(f"no solution, {worst:.1e} left")
        self.l, self.v, self.t, self.split = l, v, t, split
        return l, v, t, split

    # ---- the seventeen numbers
    def d86_95(self, kg):
        """°C at which 95 % by volume are over in test D86, API method of 1987 (Jechura's slides, p. 97)."""
        volume = np.cumsum(kg / self.gravity)
        at = np.interp(0.95, np.append(0.0, volume / volume[-1]), self.edges)
        return ((1.8 * (at + ZERO) / 0.8008) ** (1 / 1.0355)) / 1.8 - ZERO

    def numbers(self):
        c = self.t - ZERO
        out = {f"tray_{k}_temperature": c[k] for k in (1, 2, 4, 12, 14, 20, 25, 42)}
        out |= {f"{k}_temperature": c[self.first[k] + SIX - 1 if k in self.first else SIDES[k][0]] for k in SIDES}
        return out | {f"{k}_d86_95_percent": self.d86_95(self.product(k, self.l, self.split)) for k in ["naphtha", *SIDES]}

    def guess(self):
        """What one would say without a tower: temperatures from the boiling curve alone, and cuts that do not overlap."""
        g, kg = self.g, self.g["crude"] * 1000 / 24
        fine = np.linspace(0, self.edges[-1], 96101)
        over = self.below(fine)
        reach = lambda share: float(np.interp(share, over, fine))
        names = ["naphtha", *SIDES]
        flow = [g[f"{k}_flow"] * 1000 / kg for k in names]
        lower = 1 - sum(flow) - g["residue_flow"] * 1000 / kg
        trays, out = {0: self.o["condenser_c"]}, {}
        for name, f in zip(names, flow):
            draw = SIDES[name][0] if name in SIDES else 4
            boil, lo, hi = reach(lower) + ZERO, 250.0, 900.0
            for _ in range(100):
                mid = (lo + hi) / 2
                lo, hi = (mid, hi) if vapor_pressure(np.array([[mid]]), np.array([boil]))[0][0, 0] < self.p[draw] else (lo, mid)
            trays[draw] = lo - ZERO
            if name in SIDES:
                out[f"{name}_temperature"] = trays[draw]
            sl = np.linspace(lower, lower + f, 2001)
            e = np.array([reach(s) for s in sl])
            volume = np.cumsum(np.diff(sl) / np.cbrt(1.8 * ((e[1:] + e[:-1]) / 2 + ZERO)))
            at = np.interp(0.95, np.append(0, volume / volume[-1]), e)
            out[f"{name}_d86_95_percent"] = ((1.8 * (at + ZERO) / 0.8008) ** (1 / 1.0355)) / 1.8 - ZERO
            lower += f
        trays[FEED] = trays[TRAYS] = self.o["feed_c"]
        for k in (1, 2, 4, 12, 14, 20, 25, 42):
            out[f"tray_{k}_temperature"] = float(np.interp(k, sorted(trays), [trays[i] for i in sorted(trays)]))
        return out


def misses(found, plant):
    d = {k: found[k] - plant[k] for k in found}
    rms = lambda part: float(np.sqrt(np.mean([v * v for k, v in d.items() if (part in k)])))
    return d, rms("temperature"), rms("d86")


CASES = {
    "as_printed": {},
    # Four strippers at work, other pressures and heats: a tower that no plant runs, only for the comparison of two solvers.
    "four_strippers": dict(steam=dict(kerosene=2.0, light_diesel=1.0, diesel=0.8, gas_oil=0.5), feed_c=364.0, efficiency=0.7),
}


def table():
    lines = ["case\tquantity\tstage\tvalue"]
    for name, change in CASES.items():
        w = Tower(**change)
        l, v, t, split = w.solve()
        for j in range(w.n):
            lines.append(f"{name}\tkelvin\t{j}\t{t[j]:.6f}")
            lines.append(f"{name}\tliquid_kg_h\t{j}\t{l[j] @ w.molar:.4f}")
            lines.append(f"{name}\tvapor_kg_h\t{j}\t{v[j] @ w.molar:.4f}")
        for k, value in w.numbers().items():
            lines.append(f"{name}\t{k}\t-\t{value:.6f}")
        if name == "as_printed":
            lines += [f"guess\t{k}\t-\t{value:.4f}" for k, value in w.guess().items()]
    return "\n".join(lines) + "\n"


def score():
    base = Tower()
    plant = base.g
    start = base.solve()
    found, guess = base.numbers(), base.guess()
    d, warm, cut = misses(found, plant)
    g, warm_g, cut_g = misses(guess, plant)
    for k in found:
        print(f"{k:30} plant {plant[k]:6.0f}  tower {found[k]:7.1f} ({d[k]:+6.1f})  guess {guess[k]:7.1f} ({g[k]:+6.1f})")
    print(f"rms, K: temperatures {warm:.1f} against {warm_g:.1f}, 95% points {cut:.1f} against {cut_g:.1f}")
    print(f"residue {base.l[TRAYS] @ base.molar / 1000:.1f} t/h (plant {plant['residue_flow']:.0f}), gas {base.v[0] @ base.molar / 1000:.1f}, Watson factor {base.watson:.3f}")
    # Steam and oil that rise from a tray between the pumparounds, t/h.
    rising = lambda w: (w.v[16] @ w.molar + w.steam[16] * WATER) / 1000
    print(f"vapor on tray 16: {rising(base):.0f} t/h")
    others = {
        "one Watson factor": dict(shaped=False), "cuts of 30 K": dict(width=30.0), "cuts of 7.5 K": dict(width=7.5), "a smooth boiling curve": dict(smooth=True),
        "efficiency 0.7": dict(efficiency=0.7), "efficiency 0.5": dict(efficiency=0.5),
        "diesel steam 0.8": dict(steam=base.o["steam"] | {"diesel": 0.8}),
        "liquid heat +5%": dict(liquid=1.05), "liquid heat -5%": dict(liquid=0.95), "latent heat +10%": dict(latent=1.1), "latent heat -10%": dict(latent=0.9),
        # Far beyond the law's stated 10%: what it would take to come near the vapor in the authors' simulation.
        "latent heat +30%": dict(latent=1.3),
        "pressures absolute": dict(gauge=False),
        "pumparounds +10%": dict(duty={k: 1.1 * v for k, v in base.o["duty"].items()}), "pumparounds -10%": dict(duty={k: 0.9 * v for k, v in base.o["duty"].items()}),
    }
    for name, change in others.items():
        w = Tower(**change)
        w.solve(start if w.c == base.c else None)
        _, a, b = misses(w.numbers(), plant)
        print(f"{name:24} temperatures {a:5.1f}  95% points {b:5.1f}  residue {w.l[TRAYS] @ w.molar / 1000:.1f}  vapor on tray 16 {rising(w):.0f}", flush=True)


def main():
    if "--score" in sys.argv[1:]:
        return score()
    text = table()
    if "--check" not in sys.argv[1:]:
        PATH.write_text(text)
        return print(f"{PATH.name}: {text.count(chr(10)) - 1} rows")
    old = [line.split("\t") for line in PATH.read_text().splitlines()]
    new = [line.split("\t") for line in text.splitlines()]
    if [r[:3] for r in old] != [r[:3] for r in new]:
        raise SystemExit("other rows than in the file")
    worst = greatest(abs(float(a[3]) / float(b[3]) - 1) for a, b in zip(old[1:], new[1:]))
    print(f"{len(new) - 1} rows, largest difference {worst:.1e} of the value")
    if worst > 1e-6:
        raise SystemExit("the file differs")


if __name__ == "__main__":
    main()
