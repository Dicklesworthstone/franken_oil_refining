#!/usr/bin/env python3
"""Solve a small refinery's vacuum tower with NumPy and SciPy and write tests/fixtures/plant/small_vacuum_reference.tsv.

    python3 scripts/plant/small_vacuum_reference.py [--check]

A second calculation for `crates/forl-flowsheet/tests/small_vacuum.rs` (RC-33.53), from the printed distillation to the products. The tower is one
Newton system in the logarithms of every cut's flow in the liquid and the vapor of every stage, all temperatures, and what the Rust test searches
for from outside: the gas oil's flow, the share that is pumped back, and the heat that it gives off. Its slopes come from complex steps. The plant is
`vacuum-column/osipov*` in tests/fixtures/plant/figures.tsv. `--check` compares with the file.
"""
import sys
from pathlib import Path

import numpy as np
from scipy.optimize import brentq, least_squares, minimize_scalar

sys.path.insert(0, str(Path(__file__).resolve().parent))
import crude_tower_reference as crude
import vacuum_tower_reference as vacuum
from gaps import greatest  # noqa: E402

PATH = crude.FIXTURES / "small_vacuum_reference.tsv"
ZERO, MMHG, WATER, DENSITY = vacuum.ZERO, vacuum.MMHG, vacuum.WATER, 999.019  # K, Pa, kg/kmol, kg/m3 of water at 60 °F
PLANT = crude.figures("vacuum-column/osipov")
WAYS = {way: crude.figures(f"vacuum-column/osipov-{way}") for way in ("1", "2")}
EFFICIENCY = crude.figures("tray-efficiency/oconnell")["coefficient"] / 100
OVERFLASH = crude.figures("crude-column/jechura")["overflash"] / 100
SHARES = np.array([0.0, 0.1, 0.3, 0.5])
TAR = np.array([0.06, 0.12, 0.23, 0.34])
WIDTH, LAST_C = 15.0, 700.0


def at_ten(normal):
    """K at 10 mm Hg for a boiling point at one atmosphere."""
    return brentq(lambda t: vacuum.vapor_pressure(np.array([t]), np.array([normal]))[0] - 10 * MMHG, 0.4 * normal, normal, xtol=1e-11, rtol=1e-14)


def normal(kelvin):
    return brentq(lambda b: vacuum.vapor_pressure(np.array([kelvin]), np.array([b]))[0] - 10 * MMHG, kelvin, 2.6 * kelvin, xtol=1e-11, rtol=1e-14)


def wider(first, d):
    """Riazi (2005), equation 3.34, with its distances taken along the true curve: K at 10 mm Hg."""
    if first:
        return 0.3 + 1.2775 * d - 5.539e-3 * d**2 + 2.7486e-5 * d**3
    most = 120 / 1.8
    law = lambda x: 2.2566 * x - 266.2e-4 * x**2 + 1.4093e-4 * x**3
    return law(d) if d <= most else d + law(most) - most


def lifted(d1160):
    """What the true curve lies above D1160 at SHARES, K at 10 mm Hg."""
    printed = np.array([at_ten(k) for k in d1160])
    boils = printed.copy()
    for i in (2, 1, 0):
        boils[i] = boils[i + 1] - wider(i, printed[i + 1] - printed[i])
    return boils - printed


def lowered(true):
    """The same difference, found from the true curve."""
    boils = np.array([at_ten(k) for k in true])
    printed = boils.copy()
    for i in (2, 1, 0):
        distance = boils[i + 1] - boils[i]
        printed[i] = printed[i + 1] - brentq(lambda d: wider(i, d) - distance, 0, 2 * distance + 1, xtol=1e-11, rtol=1e-14)
    return boils - printed


def heavy_end(points):
    """T0, c and B of Riazi's distribution, 1 - exp(-c ((T - T0) / T0)^B), by least squares in the share."""
    t, x = np.array(points).T

    def at(start):
        """The best ln c and B for one T0."""
        y = np.maximum(t - start, 0.0) / start
        missed = lambda p: 1 - np.exp(-np.exp(p[0]) * y ** p[1]) - x
        tries = (least_squares(missed, [c, b], bounds=([-30, 0.5], [30, 5]), xtol=1e-15, ftol=1e-15, gtol=1e-15) for c, b in ((0.0, 1.5), (2.0, 3.0)))
        return min(tries, key=lambda r: r.cost)

    # The bounds are those of `heavy_end.rs`: T0 between 150 K and the first point, B between 0.5 and 5.
    grid = np.linspace(150.0, t[0], 25)
    costs = [at(s).cost for s in grid]
    i = int(np.argmin(costs))
    inside = minimize_scalar(lambda s: at(s).cost, bounds=(grid[max(i - 1, 0)], grid[min(i + 1, 24)]), method="bounded", options=dict(xatol=1e-9))
    best = grid[i] if costs[i] <= inside.fun else inside.x
    return best, np.exp(at(best).x[0]), at(best).x[1]


def curve():
    """The feed's true boiling curve as a function that gives the volume below a temperature, and its first point."""
    share = np.array([0.0, 0.08, 0.24, 0.32])
    printed = np.array([PLANT[f"d1160_{p}"] for p in (0, 8, 24, 32)]) + ZERO
    start, c, b = heavy_end(np.stack([printed, share], 1))
    half = start * (1 + (np.log(2) / c) ** (1 / b))
    lift = lifted([*np.interp(SHARES[:3], share, printed), half])
    true = np.array([normal(at_ten(k) + np.interp(x, SHARES, lift)) for k, x in zip(printed, share)])
    start, _, b = heavy_end(np.stack([true, share], 1))
    c = -np.log(1 - share[-1]) / ((true[-1] - start) / start) ** b
    law = lambda k: 1 - np.exp(-c * ((np.maximum(k, start) - start) / start) ** b)
    return (lambda k: np.where(k > true[-1], law(k), np.interp(k, true, share))), true


class Feed:
    """The slices: boiling points, gravities, kg/kmol and m3 for each m3 of feed."""

    def __init__(self):
        below, true = curve()
        self.true = true
        self.edges = np.linspace(true[0], LAST_C + ZERO, int(np.ceil((LAST_C + ZERO - true[0]) / WIDTH)) + 1)
        over = below(self.edges)
        self.boil = np.append((self.edges[1:] + self.edges[:-1]) / 2, self.edges[-1])
        self.volume = np.append(np.diff(over), 1 - over[-1])
        root = np.cbrt(1.8 * self.boil)
        self.gravity = root * PLANT["density"] / DENSITY / (root @ self.volume)
        self.molar = vacuum.molar_mass(self.boil, self.gravity)


class Tower:
    """Stage 0 is the top at its measured temperature, 1 to `trays` the trays. All in kg/h, kmol/h, J/h."""

    def __init__(self, feed, way):
        o, self.feed = WAYS[way], feed
        self.m3 = o["feed"]
        self.boil, self.gravity, self.molar = feed.boil, feed.gravity, feed.molar
        self.m3_kmol = self.molar / (self.gravity * DENSITY)
        self.fed = feed.volume * self.m3 / self.m3_kmol
        self.trays, self.zone, self.draw = (int(PLANT[k]) for k in ("trays", "feed_tray", "draw_tray"))
        self.top_k, self.feed_k, self.cold_k = (o[k] + ZERO for k in ("top_temperature", "feed_zone_temperature", "returning_temperature"))
        bottom = o["tar_pressure"] if o["tar_pressure"] <= 200 else o["feed_pressure"]
        self.p = np.append(o["top_pressure"], np.linspace(o["top_pressure"], bottom, self.trays)) * MMHG
        self.steam = o["steam"] / WATER
        self.reach = np.append(1.0, np.full(self.trays, EFFICIENCY))
        # The feed comes in as an equilibrium of its own at the feed zone's temperature and pressure, without the steam.
        k = vacuum.vapor_pressure(np.full(len(self.boil), self.feed_k), self.boil) / self.p[self.zone]
        mass, liquid, gas = self.fed * self.molar, *crude.heats(self.feed_k, self.gravity)[::2]
        vapor = vacuum.split(self.fed, k, 0.0) * mass
        self.fed_j = float(np.sum((mass - vapor) * liquid + vapor * gas))
        self.blown_j = self.steam * WATER * crude.steam(o["steam_temperature"] + ZERO)[0]
        # The rival: all that rises in one equilibrium with the unit's steam.
        self.risen = float(vacuum.split(self.fed, k, self.steam) @ (self.fed * self.m3_kmol))

    def left(self, x):
        """What the balances leave. x[..., unknowns]: logarithms of the flows over the feed's, hundreds of K, the shares drawn and pumped."""
        n, c, scale, lead = self.trays + 1, len(self.boil), self.fed.sum(), x.shape[:-1]
        logs = x[..., : 2 * n * c].reshape(*lead, 2, n, c)
        l, v = np.moveaxis(np.exp(logs) * scale, -3, 0)
        t = x[..., 2 * n * c : 2 * n * c + n] * 100
        product, pumped = np.moveaxis(x[..., -2:], -1, 0)
        falls = np.ones((*lead, n), complex)
        falls[..., self.draw] -= product + pumped
        come = np.zeros_like(l)
        come[..., 1:, :] += falls[..., :-1, None] * l[..., :-1, :]
        come[..., :-1, :] += v[..., 1:, :]
        come[..., 1, :] += pumped[..., None] * l[..., self.draw, :]
        come[..., self.zone, :] += self.fed
        mass = np.log(come / (l + v))
        # Murphree: a tray adds the reached part of what an equilibrium would, and lets the rest of the vapor from below pass. Steam passes too.
        gas = v.sum(-1) + self.steam
        k = vacuum.vapor_pressure(t[..., None], self.boil) / self.p[:, None]
        below = np.zeros_like(v)
        below[..., :-1, :] = v[..., 1:, :]
        rest = (1 - self.reach)[:, None] * below
        made = v - rest
        whole = made.sum(-1) + self.reach * self.steam
        equal = np.log((rest + k * l * (whole / l.sum(-1))[..., None]) / v)
        hl, _, hv, _ = crude.heats(t[..., None], self.gravity)
        liquid_j = (l * self.molar * hl).sum(-1)
        vapor_j = (v * self.molar * hv).sum(-1) + crude.steam(t)[0] * WATER * self.steam
        cold = crude.heats(self.cold_k, self.gravity)[0]
        heat = -liquid_j - vapor_j
        heat[..., 1:] += falls[..., :-1] * liquid_j[..., :-1]
        heat[..., :-1] += vapor_j[..., 1:]
        heat[..., self.zone] += self.fed_j
        heat[..., self.trays] += self.blown_j
        heat[..., 1] += pumped * (l[..., self.draw, :] * self.molar * cold).sum(-1)
        # Tray 1 and the top are as warm as measured, and so much liquid falls onto the feed tray.
        falling = (l[..., self.zone - 1, :] * self.m3_kmol).sum(-1) / self.m3
        specs = [t[..., 0] / self.top_k - 1, t[..., 1] / self.top_k - 1, falling / OVERFLASH - 1]
        return np.concatenate([mass.reshape(*lead, -1), equal.reshape(*lead, -1), heat[..., 1:] / self.fed_j, np.stack(specs, -1)], -1)

    def start(self):
        n, c = self.trays + 1, len(self.boil)
        t = np.interp(np.arange(n), [0, 1, self.draw, self.zone, self.trays], [self.top_k, self.top_k, 0.5 * (self.top_k + self.feed_k), self.feed_k - 5, self.feed_k - 15])
        ratio = np.where(np.arange(n) < self.zone, 1.5, 0.3)
        ratio[0] = 30.0
        share = np.array([0.2, 0.6])
        falls = np.ones(n)
        falls[self.draw] -= share.sum()
        l = np.empty((n, c))
        strip = vacuum.vapor_pressure(t[:, None] + 0j, self.boil).real / self.p[:, None] * ratio[:, None]
        for i in range(c):
            m = np.diag(1 + strip[:, i])
            m[np.arange(1, n), np.arange(n - 1)] -= falls[:-1]
            m[np.arange(n - 1), np.arange(1, n)] -= strip[1:, i]
            m[1, self.draw] -= share[1]
            right = np.zeros(n)
            right[self.zone] = self.fed[i]
            l[:, i] = np.linalg.solve(m, right)
        scale = self.fed.sum()
        return np.concatenate([np.log(l / scale).ravel(), np.log(strip * l / scale).ravel(), t / 100, share])

    def solve(self, say=False, start=None):
        x = self.start() if start is None else start
        flows, step = 2 * (self.trays + 1) * len(self.boil), 1e-30
        left = self.left(x + 0j).real
        for turn in range(400):
            worst, size = np.abs(left).max(), np.linalg.norm(left)
            if say:
                print(turn, f"{worst:.1e} {size:.1e}", x[-2:], flush=True)
            if worst < 1e-12:
                break
            slopes = np.empty((len(x), len(x)))
            for some in np.array_split(np.arange(len(x)), max(1, len(x) // 100)):
                y = np.tile(x + 0j, (len(some), 1))
                y[np.arange(len(some)), some] += 1j * step
                slopes[:, some] = self.left(y).imag.T / step
            by = np.linalg.solve(slopes, -left)
            share = min(1.0, 2 / np.abs(by[:flows]).max(), 0.2 / np.abs(by[flows:-2]).max(), 0.1 / np.abs(by[-2:]).max())
            for _ in range(12):
                new = x + share * by
                left = self.left(new + 0j).real
                if np.linalg.norm(left) < size * (1 - 0.1 * share):
                    break
                share /= 2
            still = np.abs(new - x).max() < 1e-13
            x = new
            if still:
                break
        else:
            raise SystemExit(f"no solution, {worst:.1e} left")
        n, c, scale = self.trays + 1, len(self.boil), self.fed.sum()
        self.l, self.v = (np.exp(part).reshape(n, c) * scale for part in np.split(x[:flows], 2))
        self.x, self.t, self.shares = x, x[flows:-2] * 100, x[-2:]
        return self

    def numbers(self):
        cold = lambda kmol: float(kmol @ self.m3_kmol)
        oil, tar = self.shares[0] * self.l[self.draw], self.l[self.trays]
        each = tar * self.m3_kmol
        over = np.append(0, np.cumsum(each) / each.sum())
        at = lambda share: np.interp(share, over[:-1], self.feed.edges)
        drop = lowered(at(np.array([0.01, 0.1, 0.3, 0.5])))
        found = {"gas_oil": 100 * cold(oil) / self.m3, "top": 100 * cold(self.v[0]) / self.m3, "tar": 100 * each.sum() / self.m3, "flash": 100 * self.risen / self.m3}
        found |= {f"tar_{round(100 * s)}": normal(at_ten(at(s)) - np.interp(s, SHARES, drop)) - ZERO for s in TAR}
        found["tar_density"] = float(tar @ self.molar / each.sum())
        return found | {f"stage_{i}": t - ZERO for i, t in enumerate(self.t)}


def table(say=False):
    feed = Feed()
    lines = ["way\tquantity\tvalue"] + [f"feed\ttrue_{i}\t{k - ZERO:.5f}" for i, k in enumerate(feed.true)]
    for way in WAYS:
        found = Tower(feed, way).solve(say).numbers()
        lines += [f"{way}\t{name}\t{value:.5f}" for name, value in found.items()]
    return "\n".join(lines) + "\n"


def main():
    if "--check" not in sys.argv[1:]:
        PATH.write_text(table("--say" in sys.argv[1:]), encoding="utf-8")
        return
    rows = lambda text: {tuple(line.split("\t")[:2]): line.split("\t")[2] for line in text.splitlines()[1:]}
    kept, found = rows(PATH.read_text(encoding="utf-8")), rows(table())
    apart = greatest(abs(float(kept[k]) - float(found[k])) for k in kept)
    good = kept.keys() == found.keys() and apart < 1e-3
    print(f"{len(kept)} numbers, at most {apart:.1e} apart")
    sys.exit(int(not good))


if __name__ == "__main__":
    main()
