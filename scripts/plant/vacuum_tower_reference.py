#!/usr/bin/env python3
"""Solve a vacuum tower with SciPy and write tests/fixtures/plant/vacuum_tower_reference.tsv.

    python3 scripts/plant/vacuum_tower_reference.py [--check | --score]

A second calculation for `flash` and `Tower` of `crates/forl-unitops/src/crude/tower.rs` in a vacuum tower. The flash is a root search on the
printed boiling curve. The tower is one Newton system in the logarithms of every cut's flow in the liquid and the vapor of every stage,
all temperatures and the shares that are drawn; its slopes come from complex steps, so none is derived by hand. The laws are typed in once
more. The plant is `vacuum-column/lujan-before` and `-after` in tests/fixtures/plant/figures.tsv. The rule by which it is judged was written on
the bead (RC-33.19) before the first run. `--check` compares with the file. `--score` prints the rule's numbers, what was tried after they were
seen, and how the tower moves with what nobody printed.
"""
import sys
from pathlib import Path

import numpy as np
from scipy.optimize import brentq

sys.path.insert(0, str(Path(__file__).resolve().parent))
import crude_tower_reference as crude
from gaps import greatest  # noqa: E402

PATH = crude.FIXTURES / "vacuum_tower_reference.tsv"
ZERO, MMHG, WATER, BTU = 273.15, 133.322368, 18.015, 2326.0  # K, Pa, kg/kmol, J/kg per Btu/lb
BARREL = 0.158987294928  # m3
BEFORE, AFTER = crude.figures("vacuum-column/lujan-before"), crude.figures("vacuum-column/lujan-after")
OTHER = crude.figures("vacuum-column/glitsch-3")
LITTLE_STEAM = AFTER | {"coil_steam": 0.2 * AFTER["coil_steam"]}
kelvin = lambda f: (f + 459.67) / 1.8
fahrenheit = lambda k: 1.8 * k - 459.67

# Nobody printed these. Stages: 2 where light gas oil is drawn, 3 between the gas oils, 2 where the heavy one is drawn, 2 to wash the vapor, the
# flash zone. The top is as cold as the light pumparound comes back.
LIGHT, HEAVY, TRAYS, TOP_K, COOLING = 2, 7, 10, 333.15, 120.0
# The tower of 1992 took 201 Btu for each lb of gas oil out in its heavy pumparound and 108 in its light one. This feed does not bring that much:
# with 201 the light section runs dry. With 0.7 of it the two share the heat as they did there.
PART = 0.7
OTHER_HEAT = [OTHER[f"{name}_pumparound"] * 1e6 / (OTHER["light_gas_oil"] + OTHER["heavy_gas_oil"]) for name in ("light", "heavy")]
HEAVY_HEAT = PART * OTHER_HEAT[1] * BTU  # J/kg


def vapor_pressure(t, boil):
    """Maxwell and Bonnell's charts for a Watson factor of 12, in Pa. Takes complex temperatures."""
    per = 748.1 * (1 / (1.8 * boil) - 0.0002867)
    x = (1 / (1.8 * t) - 0.0002867) / per
    low, high = x.real > 0.002184346, x.real < 0.001201343
    a, b, c, d = (
        np.where(low, p, np.where(high, q, r))
        for p, q, r in ((3000.538, 2770.085, 2663.129), (6.761560, 6.412631, 5.994296), (43.0, 36.0, 95.76), (0.987672, 0.989679, 0.972546))
    )
    return np.exp(np.log(10) * (a * x - b) / (c * x - d)) * MMHG


def molar_mass(b, s):
    """The API's law up to 600 °C, Goossens' above (Processes 2023, 11, 426, equations 9 and 7)."""
    api = 42.965 * np.exp(2.097e-4 * b - 7.78712 * s + 2.08476e-3 * b * s) * b**1.26007 * s**4.98308
    heavy = np.minimum(b, 1012.0)
    return np.where(b > 600.0 + ZERO + 1e-9, 0.010770 * heavy ** (1.52869 + 0.06486 * np.log(heavy / (1078 - heavy))) / s, api)


class Oil:
    """The feed in narrow cuts: vol% of the crude, kg and kmol per m3 of crude."""

    def __init__(self, last_c=680.0, watson=12.0, start="wide", width=5.0, shaped=False):
        cut = lambda state, product: (state[f"{product}_gas_oil_cut_point"], 100 - state["residue"] - (state["heavy_gas_oil"] if product == "light" else 0))
        lines = [cut(BEFORE, "light"), cut(AFTER, "light"), cut(BEFORE, "heavy"), cut(AFTER, "heavy")]
        self.first = first = 100 - sum(BEFORE[k] for k in ("light_gas_oil", "heavy_gas_oil", "residue"))
        slope = lambda a, b: (b[0] - a[0]) / (b[1] - a[1])
        low = slope(lines[0], lines[2 if start == "wide" else 1])
        lines.insert(0, (lines[0][0] - low * (lines[0][1] - first), first))
        lines.append((lines[-1][0] + slope(lines[-2], lines[-1]) * (100 - lines[-1][1]), 100.0))
        self.curve_k, self.curve_v = np.array([kelvin(a) for a, _ in lines]), np.array([b for _, b in lines])
        edges = np.linspace(0, last_c, int(round(last_c / width)) + 1) + ZERO
        over = np.interp(edges, self.curve_k, self.curve_v)
        self.boil = np.append((edges[1:] + edges[:-1]) / 2, edges[-1])
        self.volume = np.append(np.diff(over), 100 - over[-1])
        self.edges = np.append(edges, self.curve_k[-1])
        self.gravity = np.cbrt(1.8 * self.boil) / watson
        if shaped:
            self.gravity /= crude.SHAPE[np.searchsorted(crude.SHAPE_ENDS, self.boil - ZERO, side="right")]
        self.kg = self.volume / 100 * self.gravity * 999.019
        self.molar = molar_mass(self.boil, self.gravity)

    def flash(self, t, pa, steam):
        """Share of each cut in the vapor. `steam`: kg for each kg of oil."""
        return split(self.kg / self.molar, vapor_pressure(np.full(len(self.boil), t), self.boil) / pa, steam * self.kg.sum() / WATER)

    def gas_oil(self, state, t=None):
        """Vol% of the crude that goes up."""
        t = kelvin(state["flash_zone_temperature"]) if t is None else t
        return float(self.flash(t, state["flash_zone_pressure"] * MMHG, state.get("coil_steam", 0.0) / 100) @ self.volume)

    def warm_enough(self, state, wanted):
        return brentq(lambda t: self.gas_oil(state, t) - wanted, 600, 672)

    def slice(self, low, high):
        """kg of what boils between two shares of the crude, for each m3 of crude."""
        k = np.interp([low, high], self.curve_v, self.curve_k)
        share = np.clip((np.minimum(self.edges[1:], k[1]) - np.maximum(self.edges[:-1], k[0])) / np.diff(self.edges), 0, 1)
        return float(share @ self.kg)


def split(n, k, steam):
    """Share of each part in the vapor at equilibrium: Rachford and Rice's sum, with steam as a part that never condenses. All in moles."""
    left = lambda b: np.sum(n * (k - 1) / (1 + b * (k - 1))) + (steam / b if steam else 0.0)
    low = steam / (n.sum() + steam)
    if left(low) <= 0:
        return np.zeros(len(n))
    b = 1.0 if left(1.0) >= 0 else brentq(left, low, 1.0, xtol=1e-15, rtol=1e-14)
    return b * k / (1 + b * (k - 1))


def yields(state):
    return state["light_gas_oil"] + state["heavy_gas_oil"]


def pure():
    """The rival without a mixture: what boils below the temperature that the flash zone's becomes at one atmosphere, vol% of the crude."""
    t, pa, oil = kelvin(AFTER["flash_zone_temperature"]), AFTER["flash_zone_pressure"] * MMHG, Oil()
    boil = brentq(lambda b: vapor_pressure(np.array([t]), np.array([b]))[0] - pa, 600, 1000)
    return boil, float(np.interp(boil, oil.curve_k, oil.curve_v)) - oil.first


class Tower:
    """Stage 0 is the cold top, 1 to `trays` the trays, the last of them the flash zone. All in kg/h, kmol/h, J/h."""

    def __init__(self, oil, kg, feed_k, top, bottom, steam, light, heavy, heavy_heat, places=(LIGHT, HEAVY, TRAYS), top_k=TOP_K, cooling=COOLING):
        keep = kg > 1e-12 * kg.sum()
        self.keep, self.boil, self.gravity, self.molar = keep, oil.boil[keep], oil.gravity[keep], oil.molar[keep]
        self.fed = kg[keep] / self.molar
        self.mass = kg[keep].sum()
        self.top_k, self.feed_k, self.cooling = top_k, feed_k, cooling
        self.light, self.heavy, self.trays = places
        self.back = self.heavy - 1
        self.p = np.append(top, np.linspace(top, bottom, self.trays))
        self.steam, self.wanted, self.heat = steam / WATER, (light, heavy), heavy_heat
        vapor = split(self.fed, vapor_pressure(np.full(len(self.boil), feed_k), self.boil) / bottom, self.steam) * self.fed * self.molar
        liquid, _, gas, _ = crude.heats(feed_k, self.gravity)
        self.flashed = vapor.sum()
        self.fed_j = float(np.sum((self.fed * self.molar - vapor) * liquid + vapor * gas) + self.steam * WATER * crude.steam(feed_k)[0])

    def left(self, x):
        """What the balances leave. x[..., unknowns]: logarithms of the flows over the feed's, hundreds of K, shares."""
        n, c, scale, lead = self.trays + 1, len(self.boil), self.fed.sum(), x.shape[:-1]
        logs = x[..., : 2 * n * c].reshape(*lead, 2, n, c)
        l, v = np.moveaxis(np.exp(logs) * scale, -3, 0)
        t = np.concatenate([np.full((*lead, 1), self.top_k + 0j), x[..., 2 * n * c : 2 * n * c + n - 1] * 100], -1)
        light, heavy, pumped = np.moveaxis(x[..., -3:], -1, 0)
        falls = np.ones((*lead, n), complex)
        falls[..., self.light] -= light
        falls[..., self.heavy] -= heavy + pumped
        # Cuts: what comes to a stage leaves it.
        come = np.zeros_like(l)
        come[..., 1:, :] += falls[..., :-1, None] * l[..., :-1, :]
        come[..., :-1, :] += v[..., 1:, :]
        come[..., self.back, :] += pumped[..., None] * l[..., self.heavy, :]
        come[..., self.trays, :] += self.fed
        mass = np.log(come / (l + v))
        # Equilibrium, with steam in the vapor.
        gas = v.sum(-1) + self.steam
        k = vapor_pressure(t[..., None], self.boil) / self.p[:, None]
        equal = logs[..., 1, :, :] - logs[..., 0, :, :] - np.log(k * (gas / l.sum(-1))[..., None])
        # Heat, on every stage but the cold top.
        hl, _, hv, _ = crude.heats(t[..., None], self.gravity)
        liquid_j = (l * self.molar * hl).sum(-1)
        vapor_j = (v * self.molar * hv).sum(-1) + crude.steam(t)[0] * WATER * self.steam
        heat = -liquid_j - vapor_j
        heat[..., 1:] += falls[..., :-1] * liquid_j[..., :-1]
        heat[..., :-1] += vapor_j[..., 1:]
        heat[..., self.trays] += self.fed_j
        heat[..., self.back] += pumped * liquid_j[..., self.heavy] - self.heat
        # The two draws and the pumparound's heat.
        cold = crude.heats(t[..., self.heavy, None] - self.cooling, self.gravity)[0]
        given = pumped * (l[..., self.heavy, :] * self.molar * (hl[..., self.heavy, :] - cold)).sum(-1)
        kg = (l * self.molar).sum(-1)
        specs = [(light * kg[..., self.light] - self.wanted[0]) / self.mass, (heavy * kg[..., self.heavy] - self.wanted[1]) / self.mass, (given - self.heat) / self.fed_j]
        return np.concatenate([mass.reshape(*lead, -1), equal.reshape(*lead, -1), heat[..., 1:] / self.fed_j, np.stack(specs, -1)], -1)

    def start(self):
        """Straight lines of temperatures, round shares, and the flows that follow from them."""
        n, c = self.trays + 1, len(self.boil)
        t = np.interp(np.arange(n), [0, 1, self.light, self.heavy, self.trays], [self.top_k, self.top_k + 60, 440, 560, self.feed_k - 5])
        ratio = np.where(np.arange(n) < self.trays, 1.5, 1.0)
        ratio[0] = 0.02
        share = np.array([0.4, 0.2, 0.6])
        falls = np.ones(n)
        falls[self.light] -= share[0]
        falls[self.heavy] -= share[1] + share[2]
        l = np.empty((n, c))
        strip = vapor_pressure(t[:, None] + 0j, self.boil).real / self.p[:, None] * ratio[:, None]
        for i in range(c):
            m = np.diag(1 + strip[:, i])
            m[np.arange(1, n), np.arange(n - 1)] -= falls[:-1]
            m[np.arange(n - 1), np.arange(1, n)] -= strip[1:, i]
            m[self.back, self.heavy] -= share[2]
            right = np.zeros(n)
            right[self.trays] = self.fed[i]
            l[:, i] = np.linalg.solve(m, right)
        scale = self.fed.sum()
        return np.concatenate([np.log(l / scale).ravel(), np.log(strip * l / scale).ravel(), t[1:] / 100, share])

    def solve(self, say=False):
        x = self.start()
        flows, step = 2 * (self.trays + 1) * len(self.boil), 1e-30
        left = self.left(x + 0j).real
        for turn in range(200):
            worst, size = np.abs(left).max(), np.linalg.norm(left)
            if say:
                print(turn, f"{worst:.1e} {size:.1e}")
            if worst < 1e-13:
                break
            slopes = np.empty((len(x), len(x)))
            for some in np.array_split(np.arange(len(x)), max(1, len(x) // 100)):
                y = np.tile(x + 0j, (len(some), 1))
                y[np.arange(len(some)), some] += 1j * step
                slopes[:, some] = self.left(y).imag.T / step
            by = np.linalg.solve(slopes, -left)
            # At most 20 K, a factor of 7 in a flow and 0.15 of a share in one step, and shorter while that brings the balances no closer.
            share = min(1.0, 2 / np.abs(by[:flows]).max(), 0.2 / np.abs(by[flows:-3]).max(), 0.15 / np.abs(by[-3:]).max())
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
        self.l, self.v = (np.exp(part).reshape(n, c) * scale * self.molar for part in np.split(x[:flows], 2))
        self.t, self.shares = np.append(self.top_k, x[flows:-3] * 100), x[-3:]
        # Heat that the cold top takes out: what comes from tray 1 less what leaves.
        (liquid, _, _, _), (_, _, gas, _), (_, _, below, _) = (crude.heats(self.t[i], self.gravity) for i in (0, 0, 1))
        dry = float(self.v[1] @ below - self.v[0] @ gas - self.l[0] @ liquid)
        self.top_heat = dry + self.steam * WATER * (crude.steam(self.t[1])[0] - crude.steam(self.t[0])[0])
        self.overflash = self.l[self.trays - 1].sum()
        self.washed = self.l[self.heavy].sum() * (1 - self.shares[1] - self.shares[2])
        return self


def lujan(oil, state=AFTER, **change):
    """The rebuilt tower for 70,000 barrels of crude a day."""
    m3 = AFTER["feed"] * BARREL / 24
    middle = oil.first + state["light_gas_oil"]
    asked = [m3 * oil.slice(oil.first, middle), m3 * oil.slice(middle, 100 - state["residue"])]
    kg = oil.kg * m3
    o = dict(
        feed_k=kelvin(AFTER["flash_zone_temperature"]), top=state["top_pressure"] * MMHG, bottom=state["flash_zone_pressure"] * MMHG,
        steam=state.get("coil_steam", 0.0) / 100 * kg.sum(), light=asked[0], heavy=asked[1], heavy_heat=HEAVY_HEAT * sum(asked),
    )
    return Tower(oil, kg, **(o | change))


def points(tower, kg, edges, shares=(0.05, 0.95)):
    """K at which shares of a product are over by volume, in true boiling points."""
    volume = np.append(0, np.cumsum(kg / tower.gravity))
    k = np.append(edges[:-1][tower.keep], edges[1:][tower.keep][-1])
    return [float(np.interp(s, volume / volume[-1], k)) for s in shares]


def say(name, w, oil):
    gas_oil, percent = sum(w.wanted), 100 / w.mass
    light, heavy = (points(w, w.l[i], oil.edges) for i in (w.light, w.heavy))
    f = fahrenheit
    print(f"   {name:36} light {f(w.t[w.light]):.0f} F, heavy {f(w.t[w.heavy]):.0f} F, flash zone {f(w.t[-1]):.0f} F; overflash {percent * w.overflash:.2f}, wash oil {percent * w.washed:.2f} wt% of the feed;")
    print(f"   {'':36} Btu for each lb of gas oil: light {w.top_heat / gas_oil / BTU:.0f}, heavy {w.heat / gas_oil / BTU:.0f}; light 95% {f(light[1]):.0f} F, heavy 5% {f(heavy[0]):.0f} F; {percent * w.v[0].sum():.3f} wt% to the ejectors", flush=True)


def score():
    print("1 and 2. vol% of the crude that goes up after the rebuild (plant 31), and the flash zone before it, F (between 690 and 750)")
    boil, share = pure()
    print(f"   rivals: as before {yields(BEFORE):.0f}; without a mixture {share:.2f} ({fahrenheit(boil):.0f} F)")
    kinds = {
        "by the rule: one cut above 600 C": dict(last_c=600.0), "- Watson factor 11.8": dict(last_c=600.0, watson=11.8), "- Watson factor 12.2": dict(last_c=600.0, watson=12.2),
        "- narrower light end": dict(last_c=600.0, start="narrow"), "seen afterwards: cuts up to 680 C": {}, "+ Watson factor 11.98": dict(watson=11.98),
        "+ Watson factor 12.2": dict(watson=12.2), "+ narrower light end": dict(start="narrow"), "+ cuts of 15 K": dict(width=15.0), "+ cuts up to 660 C": dict(last_c=660.0),
        "by the rule, shape of RC-33.20": dict(last_c=600.0, shaped=True), "+ shape of RC-33.20": dict(shaped=True),
    }
    for name, kind in kinds.items():
        oil = Oil(**kind)
        print(f"   {name:36} {oil.gas_oil(AFTER):6.2f}   {fahrenheit(oil.warm_enough(BEFORE, yields(BEFORE))):6.1f}")
    oil = Oil()
    print(f"   the flash gives the plant's 31 at {fahrenheit(oil.warm_enough(AFTER, yields(AFTER))):.1f} F; at 720 F before the rebuild {oil.gas_oil(BEFORE, kelvin(720.0)):.2f}")
    print("the tower above the flash zone, with the plant's yields; the tower of 1992 took {:.0f} Btu out in its light and {:.0f} in its heavy pumparound".format(*OTHER_HEAT))
    oil = Oil(width=15.0)
    base = lujan(oil).solve()
    say("as assumed", base, oil)
    others = {
        "one stage more between the gas oils": dict(places=(2, 8, 11)), "one stage less there": dict(places=(2, 6, 9)), "one stage less to wash": dict(places=(2, 7, 9)),
        "heavy pumparound -15%": dict(heavy_heat=0.85 * base.heat), "heavy pumparound +10%": dict(heavy_heat=1.1 * base.heat),
        "top 20 K warmer": dict(top_k=TOP_K + 20), "a fifth of the steam": dict(state=LITTLE_STEAM),
    }
    for name, change in others.items():
        say(name, lujan(oil, **change).solve(), oil)


def table():
    lines = ["case\tquantity\tstage\tvalue"]
    boil, share = pure()
    lines += [f"rival\twithout_a_mixture\t-\t{share:.8f}", f"rival\tboiling_k\t-\t{boil:.8f}"]
    kinds = {"rule": dict(last_c=600.0), "spread": {}, "watson-12.2": dict(watson=12.2), "narrow": dict(start="narrow")}
    for name, kind in kinds.items():
        oil = Oil(width=15.0, **kind)
        lines += [f"{name}\tgas_oil_after\t-\t{oil.gas_oil(AFTER):.8f}", f"{name}\tkelvin_before\t-\t{oil.warm_enough(BEFORE, yields(BEFORE)):.8f}"]
    oil = Oil(width=15.0)
    # The second is a tower that no plant runs, to compare the solvers once more.
    for name, change in {"after": {}, "little-steam": dict(state=LITTLE_STEAM, top_k=TOP_K + 20, cooling=90.0)}.items():
        w = lujan(oil, **change).solve()
        for j in range(w.trays + 1):
            lines += [f"{name}\tkelvin\t{j}\t{w.t[j]:.6f}", f"{name}\tliquid_kg_h\t{j}\t{w.l[j].sum():.4f}", f"{name}\tvapor_kg_h\t{j}\t{w.v[j].sum():.4f}"]
        lines.append(f"{name}\ttop_heat\t-\t{w.top_heat:.6e}")
    return "\n".join(lines) + "\n"


def main():
    if "--score" in sys.argv[1:]:
        return score()
    text = table()
    if "--check" not in sys.argv[1:]:
        PATH.write_text(text)
        return print(f"{PATH.name}: {text.count(chr(10)) - 1} rows")
    old, new = ([line.split("\t") for line in t.splitlines()] for t in (PATH.read_text(), text))
    if [r[:3] for r in old] != [r[:3] for r in new]:
        raise SystemExit("other rows than in the file")
    worst = greatest(abs(float(a[3]) / float(b[3]) - 1) for a, b in zip(old[1:], new[1:]))
    print(f"{len(new) - 1} rows, largest difference {worst:.1e} of the value")
    if worst > 1e-6:
        raise SystemExit("the file differs")


if __name__ == "__main__":
    main()
