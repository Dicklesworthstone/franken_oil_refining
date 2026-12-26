#!/usr/bin/env python3
"""Solve a second refinery's crude tower with SciPy and write tests/fixtures/plant/crude_second_reference.tsv.

    python3 scripts/plant/crude_second_reference.py [--check | --score]

The tower is Salahaldin 1 at Baiji (`crude-column/baiji` in tests/fixtures/plant/figures.tsv). The solver is that of crude_tower_reference.py,
a Newton system for every cut on every tray, with this tower's trays, draws and pumparounds. No constant was changed for it. The rule by which
the tower is judged was written on the bead (RC-33.25) before the first run. `--check` compares with the file. `--score` prints the rule's numbers
and how the tower moves with what the print leaves open.
"""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import crude_tower_reference as first
from gaps import greatest  # noqa: E402

PATH = first.FIXTURES / "crude_second_reference.tsv"
ZERO, WATER_KG_M3, LAST, KPA = 273.15, 999.019, 600.0, 1e-2  # K, kg/m3 at 60 °F, °C, bar
CRUDES = ("ajeel", "basrah", "kirkuk")
READ = (1, 3, 22, 31)
SIDES = {"kerosene": (3, 2), "gas_oil": (22, 21)}  # tray drawn from, tray its vapors return to
PUMPS = {"top": (3, 1), "middle": (14, 11)}
# Of the first refinery's tower: the top tray, the draw of the top pumparound, the draw of the heaviest side product, the bottom tray.
COPY = ("tray_1_temperature", "tray_4_temperature", "gas_oil_temperature", "tray_42_temperature")


def curves():
    """°C and the share by volume that boils below, for each crude."""
    out = {}
    for name in ("basrah", "kirkuk"):
        g = first.figures(f"crude-column/baiji-{name}")
        out[name] = [(v, float(k.split("_")[1]) / 100) for k, v in g.items() if k.startswith("boils_")]
    g = first.figures("crude-column/baiji-ajeel")
    known = [(g["first_boils"], 0.0)] + [(float(k.split("_")[1]), v / 100) for k, v in g.items() if k.startswith("at_")]
    # The laboratory stopped at 300 °C. The rest boils like that of Kirkuk, a crude of nearly the same density.
    end, over = known[-1]
    at, share = np.array(out["kirkuk"]).T
    there = float(np.interp(end, at, share))
    known += [(c, over + (1 - over) * (s - there) / (1 - there)) for c, s in out["kirkuk"] if c > end]
    return out | {"ajeel": known}


def cube(boil):
    return np.cbrt(1.8 * boil)


class Tower(first.Tower):
    def __init__(self, width=15.0, efficiency=1.0, shaped=True, basrah=None, hot=False, back=0.0, **change):
        g = first.figures("crude-column/baiji")
        self.g, self.efficiency, self.factor, self.hot = g, efficiency, (1.0, 1.0), hot
        edges = np.linspace(0, LAST, int(round(LAST / width)) + 1)
        self.boil = np.append((edges[1:] + edges[:-1]) / 2, LAST) + ZERO
        parts = {k: g[f"{k}_share"] for k in CRUDES}
        if basrah is not None:
            others = 1 - parts["basrah"]
            parts = {k: basrah if k == "basrah" else v * (1 - basrah) / others for k, v in parts.items()}
        volume, mass, self.over, ends = 0.0, 0.0, 0.0, []
        for name, curve in curves().items():
            at, share = np.array(curve).T
            below = np.interp(edges, at, share, left=0.0)
            below[0] = 0.0  # what boils below 0 °C goes with the lowest cut
            v = np.append(np.diff(below), 1 - below[-1])
            light = cube(self.boil) / (first.SHAPE[np.searchsorted(first.SHAPE_ENDS, self.boil - ZERO, side="right")] if shaped else 1.0)
            gravity = light * first.figures(f"crude-column/baiji-{name}")["density"] / WATER_KG_M3 / (v @ light)
            volume, mass = volume + parts[name] * v, mass + parts[name] * v * gravity
            ends.append(at[-1])
            self.over = self.over + parts[name] * np.interp(np.arange(0, 961), at, share, left=0.0)
        self.edges = np.append(edges, max(ends))
        self.gravity = mass / volume
        b, s = self.boil, self.gravity
        self.molar = 42.965 * np.exp(2.097e-4 * b - 7.78712 * s + 2.08476e-3 * b * s) * b**1.26007 * s**4.98308
        self.fed = mass * g["crude_volume"] * WATER_KG_M3 / self.molar
        self.c = len(b)
        self.o = dict(
            feed_c=g["feed_temperature"], condenser_c=g["condenser_temperature"], top=first.figures("crude-column/baiji-simulated")["top_pressure"] * KPA,
            bottom=g["bottom_pressure"] * KPA, main_steam=g["steam"] / 1000, steam=dict(kerosene=0.0, gas_oil=g["gas_oil_steam"] / 1000),
            steam_c=g["steam_temperature"],
        ) | change
        # Volume and temperature of what each pumparound brings back.
        self.pumped = {k: (g[f"{k}_pumparound_volume"], g[f"{k}_pumparound_return"]) for k in PUMPS}
        pumps = dict(PUMPS)
        if back:
            self.pumped["gas_oil"] = (back, g["middle_pumparound_return"])
            pumps["gas_oil"] = (22, 21)
        # A first guess of densities and temperatures. `run` corrects it.
        self.o["duty"] = {k: v * 800 * 2400 * 60 / 1e9 for k, (v, _) in self.pumped.items()}
        self.o["cooling"] = {k: 60.0 for k in self.pumped}
        flows = {"light": g["light_volume"] * 740, "kerosene": g["kerosene_volume"] * 800, "gas_oil": g["gas_oil_volume"] * 860}
        self.arrange(int(g["trays"]), int(g["feed_tray"]), SIDES, pumps, flows, 0.0)

    def start(self):
        """The first tower's start piles up what boils between this tower's two draws, which lie 19 trays apart. So: flows from the products alone,
        then boiling points of the liquids that follow from them, half a step at a time. Newton's method takes over from there."""
        n, c, all_kmol = self.n, self.c, self.fed.sum()
        ends, made, low = np.append(0.0, np.cumsum(self.fed * self.molar)), {}, 0.0
        for name, kg in self.flows.items():
            made[name] = np.sum(np.clip(np.minimum(ends[1:], low + kg) - np.maximum(ends[:-1], low), 0, None) / self.molar)
            low += kg
        light = made["light"]
        pumped = {k: v * 800 / 180 for k, (v, _) in self.pumped.items()}  # kmol/h
        liquid, vapor = np.empty(n), np.full(n, 3 * light)
        liquid[0], vapor[0] = 3 * light, 0.3 * light
        for j in range(1, self.trays + 1):
            liquid[j] = 2 * light - sum(made[k] for k, (draw, _) in self.sides.items() if j > draw)
            if j >= self.feed:
                liquid[j], vapor[j] = all_kmol - sum(made.values()), 0.15 * all_kmol
            liquid[j] = max(liquid[j], 0.1 * light) + sum(pumped[k] for k, (draw, back) in self.pumps.items() if back <= j <= draw)
        split = [2 / 3] + [1.2 * made[k] / liquid[draw] for k, (draw, _) in self.sides.items()] + [pumped[k] / liquid[draw] for k, (draw, _) in self.pumps.items()]
        t = np.empty(n)
        t[: self.trays + 1] = np.interp(np.arange(self.trays + 1), [0, 1, self.feed], [self.o["condenser_c"], 130, self.o["feed_c"]]) + ZERO
        for name, s0 in self.first.items():
            stages = slice(s0, s0 + first.SIX)
            liquid[stages], vapor[stages], t[stages] = made[name], 0.2 * made[name], t[self.sides[name][0]]
        down = self.fall + sum(s * m for s, m in zip(split, self.change))
        l = np.empty((n, c))
        for _ in range(60):
            strip = first.vapor_pressure(t[:, None], self.boil[None])[0] / self.p[:, None] * ((vapor + self.steam) / liquid)[:, None]
            for i in range(c):
                fed = np.zeros(n)
                fed[self.feed] = self.fed[i]
                l[:, i] = np.linalg.solve(np.eye(n) - down + (np.eye(n) - self.up) * strip[:, i], fed)
            x, wanted = l / l.sum(1)[:, None], vapor / (vapor + self.steam)
            low, high = np.full(n, 250.0), np.full(n, 800.0)
            for _ in range(40):
                mid = (low + high) / 2
                cold = (first.vapor_pressure(mid[:, None], self.boil[None])[0] * x).sum(1) / self.p < wanted
                low, high = np.where(cold, mid, low), np.where(cold, high, mid)
            low[0] = t[0]
            if np.abs(low - t).max() < 1:
                break
            t = (t + low) / 2
        return l, strip * l, t, np.array(split)

    def density(self, kg):
        return kg.sum() / np.sum(kg / self.gravity) * WATER_KG_M3

    def run(self, start=None):
        """Until products and pumparounds have their printed volumes at 60 °F, and the pumparounds their printed temperatures of return."""
        for turn in range(60):
            l, v, t, split = start = self.solve(start)
            worst = 0.0
            for name in self.flows:
                kg = self.g[f"{name}_volume"] * self.density(self.product(name, l, split))
                worst = max(worst, abs(kg / self.flows[name] - 1))
                self.flows[name] = kg
            for i, (name, (draw, _)) in enumerate(self.pumps.items(), 1 + len(self.sides)):
                volume, back_c = self.pumped[name]
                kg = l[draw] * self.molar
                density = self.density(kg)
                if self.hot:
                    density = hot_density(t[draw], density)
                x = kg / kg.sum()
                cooling = t[draw] - back_c - ZERO
                duty = volume * density * float(x @ (self.heats(t[draw])[0] - self.heats(t[draw] - cooling)[0])) / 1e9
                worst = max(worst, abs(duty / self.o["duty"][name] - 1), abs(cooling - self.o["cooling"][name]) / 100)
                self.o["duty"][name] += 0.7 * (duty - self.o["duty"][name])
                self.o["cooling"][name] = cooling
            if worst < 1e-9:
                return start
        raise SystemExit(f"the volumes do not settle, {worst:.1e} left")

    def solve(self, start=None):
        """The equations also hold for a condenser that leaves no gas at all, whatever its temperature. That is true only of a liquid that would
        not boil. Otherwise the liquid is flashed by hand and the tower solved from there."""
        for turn in range(2):
            l, v, t, split = start = super().solve(start)
            over = l[0] + v[0]
            k = first.vapor_pressure(np.array([[t[0]]]), self.boil[None])[0][0] / (self.p[0] - first.water(t[0])[0])
            if v[0].sum() > 1e-9 * over.sum() or k @ over < over.sum():
                return start
            low, high = 0.0, 1.0
            for _ in range(100):
                gas = (low + high) / 2
                low, high = (gas, high) if np.sum(over * (k - 1) / (1 + gas * (k - 1))) > 0 else (low, gas)
            v[0] = gas * k * over / (1 + gas * (k - 1))
            l[0] = over - v[0]
        raise SystemExit("a condenser without gas, though its liquid would boil")

    def read(self):
        return [self.t[k] - ZERO for k in READ]

    def guess(self):
        """What one would say without a tower: a draw is as hot as the crude boils, at the tower's pressure, once all lighter products are over."""
        share, line = 0.0, {0: self.o["condenser_c"]}
        for lighter, name in (("light", "kerosene"), ("kerosene", "gas_oil")):
            share += self.g[f"{lighter}_volume"] / self.g["crude_volume"]
            boil, low, high = float(np.interp(share, self.over, np.arange(0, 961))) + ZERO, 250.0, 900.0
            draw = SIDES[name][0]
            for _ in range(100):
                mid = (low + high) / 2
                low, high = (mid, high) if first.vapor_pressure(np.array([[mid]]), np.array([boil]))[0][0, 0] < self.p[draw] else (low, mid)
            line[draw] = low - ZERO
        line[self.feed] = line[self.trays] = self.o["feed_c"]
        return [float(np.interp(k, sorted(line), [line[i] for i in sorted(line)])) for k in READ]


def hot_density(kelvin, kg_m3):
    """Standing and Katz at one atmosphere (RSC Advances 10 (2020) 33911, eq. 41)."""
    unit = 0.45359237 / 0.028316846592
    cold, warmer = kg_m3 / unit, 1.8 * kelvin - 520
    return unit * (cold - (0.0133 + 152.4 * cold**-2.45) * warmer + (8.1e-6 - 0.0622 * 10 ** (-0.764 * cold)) * warmer**2)


def plant():
    g = first.figures("crude-column/baiji")
    return [g[f"tray_{k}_temperature"] for k in READ]


def miss(found, trays=(0, 1, 2, 3)):
    return float(np.sqrt(np.mean([(found[i] - plant()[i]) ** 2 for i in trays])))


VARIANTS = {
    "one factor per crude": dict(shaped=False),
    "basrah 0.4": dict(basrah=0.4),
    "basrah 0.6": dict(basrah=0.6),
    "pumparounds measured hot": dict(hot=True),
    "10 m3/h of gas oil to tray 21": dict(back=10.0),
    "steam to the kerosene": dict(steam=dict(kerosene=0.73, gas_oil=0.73)),
    "efficiency 0.7": dict(efficiency=0.7),
    "feed 10 K cooler": dict(feed_c=328.0),
    "feed 10 K hotter": dict(feed_c=348.0),
}


def rivals():
    g, theirs = first.figures("crude-column/radu"), first.figures("crude-column/baiji-simulated")
    return {"copy": [g[k] for k in COPY], "authors": [theirs[f"tray_{k}_temperature"] for k in READ]}


def table():
    lines = ["case\tquantity\tstage\tvalue"]
    w = Tower()
    l, v, t, split = w.run()
    for j in range(w.n):
        lines.append(f"as_printed\tkelvin\t{j}\t{t[j]:.6f}")
        lines.append(f"as_printed\tliquid_kg_h\t{j}\t{l[j] @ w.molar:.4f}")
        lines.append(f"as_printed\tvapor_kg_h\t{j}\t{v[j] @ w.molar:.4f}")
    for name, kg in w.flows.items():
        lines.append(f"as_printed\t{name}_kg_h\t-\t{kg:.4f}")
    for name in w.pumps:
        lines.append(f"as_printed\t{name}_pumparound_gj_h\t-\t{w.o['duty'][name]:.6f}")
    lines += [f"guess\tcelsius\t{k}\t{c:.4f}" for k, c in zip(READ, w.guess())]
    for name, change in VARIANTS.items():
        w = Tower(**change)
        w.run()
        lines += [f"{name}\tcelsius\t{k}\t{c:.6f}" for k, c in zip(READ, w.read())]
    return "\n".join(lines) + "\n"


def score():
    w = Tower()
    l, v, t, split = w.run()
    say = lambda name, found: print(f"{name:32}" + "".join(f"{c:8.1f}" for c in found) + f"   miss {miss(found):5.1f}   without tray 3 {miss(found, (0, 2, 3)):5.1f}", flush=True)
    print(f"{'tray':32}" + "".join(f"{k:8}" for k in READ))
    print(f"{'plant':32}" + "".join(f"{c:8.1f}" for c in plant()))
    say("tower", w.read())
    say("guess", w.guess())
    for name, found in rivals().items():
        say(name, found)
    kg = lambda x: x @ w.molar / 1000
    print(f"crude {w.fed @ w.molar / 1000:.1f} t/h of {w.density(w.fed * w.molar):.1f} kg/m3, {w.flashed:.3f} of it vapor at the inlet, residue {kg(l[w.trays]):.1f}, gas {kg(v[0]):.2f}")
    print("t/h:", {k: round(x / 1000, 1) for k, x in w.flows.items()}, "GJ/h:", {k: round(x, 1) for k, x in w.o["duty"].items()}, f"reflux {split[0] * kg(l[0]):.1f} t/h")
    for name, change in VARIANTS.items():
        w = Tower(**change)
        w.run()
        say(name, w.read())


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
