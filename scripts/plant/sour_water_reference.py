#!/usr/bin/env python3
"""Solve four sour water strippers with SciPy and write tests/fixtures/plant/sour_water_reference.tsv.

    python3 scripts/plant/sour_water_reference.py [--check | --column]

A second implementation of `crates/forl-unitops/src/sws/{equilibrium,column}.rs`. The Rust code finds the acidity of each tray in a
loop of its own, carries one gas after another through the column and repeats. Here temperature, steam, gases, acidity, free ammonia
and ionic strength of all trays are the unknowns of one system for a general root finder. The constants are typed in again from
tables 1, 3, 6 and 7 of Wilson 1980 (EPA-600/2-80-067). Water is IAPWS SR1-86(1992). `--check` compares with the file.
`--column` solves one column instead, given on standard input as a line of the example `sour_water_strippers`, and prints the ammonia
and hydrogen sulfide left in ppm.
"""
import json
import sys
from pathlib import Path

import numpy as np
from scipy.optimize import root

sys.path.insert(0, str(Path(__file__).resolve().parent))
from amine_reference import water
from gaps import greatest  # noqa: E402

PATH = Path(__file__).resolve().parents[2] / "tests/fixtures/plant/sour_water_reference.tsv"
R, WATER, PSI = 8.314462618, 0.018015, 6894.757293
ROUNDS = 40, 80, 160, 320, 640  # of the start for the root finder: a longer one if the last found no answer
MOLAR = np.array([0.017031, 0.04401, 0.03408])  # ammonia, carbon dioxide, hydrogen sulfide


def law(t, a, b, c=0.0, d=0.0, e=0.0):
    """ln K and its slope with 1/t."""
    return a + b / t + c / t**2 + d / t**3 + e / t**4, b + 2 * c / t + 3 * d / t**2 + 4 * e / t**3


def tray(kelvin, moles, kg, ph, free, strength, base):
    """Pressures in Pa, share of water, heat given off in J, and what is left of three equations. moles: of each gas in the liquid."""
    t = 1.8 * kelvin
    na, nc, ns = (n / kg for n in moles)
    h = 10.0 ** -ph
    hs, q_hs = law(t, -293.88, 683858, -6.27125e8, 2.5551e11, -3.91757e13)
    s2, q_s2 = law(t, -657.965, 1649360, -15.8964e8, 6.72472e11, -10.6043e13)
    hco3, q_hco3 = law(t, -241.79, 536256, -4.8123e8, 1.94e11, -2.96445e13)
    co3, q_co3 = law(t, -295.6, 655893, -5.9667e8, 2.4249e11, -3.7192e13)
    oh, q_oh = law(t, 39.5554, -177822, 1.843e8, -0.8541e11, 1.4292e13)
    nh4, q_nh4 = law(t, 1.587, 11160)
    cbm, q_cbm = law(t, -5.40, 1925 * 1.8)
    ion = strength**0.4 if nc.max() > 0 else 0.0 * strength
    hco3, q_hco3 = hco3 - 0.278 * ns + (-1.32 + 1558.8 / t) * ion, q_hco3 + 1558.8 * ion

    x1 = np.exp(hs + 0.427 * nc) / h
    x2 = x1 * np.exp(s2) / h
    h2s = ns / (1 + x1 + x2)
    y1 = np.exp(hco3) / h
    y2 = y1 * np.exp(co3) / h
    y3 = y1 * np.exp(cbm) * free
    co2 = nc / (1 + y1 + y2 + y3)
    ammonium, hydroxide = np.exp(nh4) * free * h, np.exp(oh) / h
    left = [
        (free + ammonium + y3 * co2) / na - 1,
        (ammonium + h + base / kg - hydroxide - (x1 + 2 * x2) * h2s - (y1 + 2 * y2 + y3) * co2) / na,
        (ammonium + h + hydroxide + (x1 + 4 * x2) * h2s + (y1 + 4 * y2 + y3) * co2 + abs(base) / kg) / 2 / strength - 1,
    ]
    ln_a = 178.339 - 15517.91 / t - 25.6767 * np.log(t) + 0.01966 * t + (131.4 / t - 0.1682) * free + 0.06 * (2 * nc + ns)
    ln_c, q_c = law(t, 18.33, -24895.1, 0.223996e8, -0.090918e11, 0.12601e13)
    ln_s, q_s = law(t, 100.684, -24.6254e4, 2.39029e8, -1.01898e11, 1.59734e13)
    ln_s, q_s = ln_s - 0.05 * free + (0.965 - 486 / t) * nc, q_s - 486 * nc
    q_a = -15517.91 + 25.6767 * t - 0.01966 * t**2 + 131.4 / 2 * free
    pressures = PSI * np.array([np.exp(ln_a) * free, np.exp(ln_c) * co2, np.exp(ln_s) * h2s])
    of_water = (1 - MOLAR @ np.array([na, nc, ns])) / WATER
    others = free + ammonium + (1 + y1 + y2 + y3) * co2 + (1 + x1 + x2) * h2s + h + hydroxide + abs(base) / kg
    heat = -na * q_a - nc * q_c - ns * q_s + ammonium * q_nh4 + hydroxide * q_oh + (x1 + x2) * h2s * q_hs + x2 * h2s * q_s2
    heat = heat + (y1 + y2 + y3) * co2 * q_hco3 + y2 * co2 * q_co3 + y3 * co2 * q_cbm
    return pressures, of_water / (of_water + others), heat * R / 1.8 * kg, left


def settle(kelvin, moles, kg, base):
    """Acidity, free ammonia and ionic strength of one liquid."""
    one = lambda v: np.array([v], float)
    na = moles[0] / kg

    def equations(x):
        return np.ravel(tray(one(kelvin), [one(n) for n in moles], one(kg), one(x[0]), one(np.exp(x[1])), one(np.exp(x[2])), base)[3])

    for ph in (8.0, 7.0, 9.0, 6.0, 10.0, 5.0):
        for share in (0.3, 0.03, 0.9):
            found = root(equations, [ph, np.log(share * na), np.log(0.5 * na)], tol=1e-13)
            if found.success and np.abs(found.fun).max() < 1e-9:
                return found.x
    raise SystemExit("no acidity found")


def strip(rounds, trays, above, efficiency, bottom, top, condenser, gases, base, feed_k, steam=None, duty=None):
    """All flows are for one kilogram of feed. steam: kg and J/kg blown in; duty: J into a reboiler; gases: mol per kg of feed."""
    fed = np.array(gases, float)
    live = fed > 0
    water_fed = (1 - MOLAR @ fed) / WATER
    ph, free, strength = settle(feed_k, fed, 1.0, base)
    one = lambda v: np.array([v], float)
    held = tray(one(feed_k), [one(n) for n in fed], one(1.0), one(ph), one(np.exp(free)), one(np.exp(strength)), base)[2][0]
    fed_j = water_fed * water(feed_k)[1] * WATER - held
    n = trays + (duty is not None)
    on = n - 1 - above
    reach = np.full(n, efficiency)
    if duty is not None:
        reach[0] = 1.0
    full = reach.copy()
    blown, brought = (steam[0] / WATER, steam[0] * steam[1]) if steam else (0.0, duty)
    pressure = np.linspace(bottom, top, n) if n > 1 else np.array([top])
    cold = condenser is not None
    m = n + cold  # liquids: one from each stage, and the reflux
    into_water, into_heat = np.where(np.arange(n) >= on, water_fed, 0) + blown, np.where(np.arange(n) >= on, fed_j, 0) + brought
    caustic = np.where(np.arange(m) <= on, base, 0.0)

    def unpack(x):
        kelvin = np.r_[x[:n], [condenser] * cold]
        vapor = np.exp(x[n : 2 * n])
        rest = x[2 * n :].reshape(-1, m)
        gas = np.zeros((3, m))
        gas[live] = np.exp(rest[: live.sum()])
        ph, free, strength = rest[live.sum()], np.exp(rest[live.sum() + 1]), np.exp(rest[live.sum() + 2])
        return kelvin, vapor, gas, ph, free, strength

    def equations(x, answer=False):
        kelvin, vapor, gas, ph, free, strength = unpack(x[:-1])
        lost = np.exp(x[-1])  # water that leaves overhead
        below = blown + water_fed - lost
        liquid = np.r_[below, below + vapor - into_water]  # of each stage, then the reflux if there is one
        if not cold:
            liquid = liquid[:n]
        kg = liquid * WATER + MOLAR @ gas
        pressures, share, held, acid = tray(kelvin, gas, kg, ph, free, strength, caustic)
        boiling, falling, rising = water(kelvin)
        of_water = boiling * share
        over = pressures / of_water
        # Moles of gas per mole of steam above each stage.
        carried = np.zeros((3, n))
        before = np.zeros(3)
        for i in range(n):
            before = before + reach[i] * (over[:, i] - before)
            carried[:, i] = before
        up = carried * vapor
        out = fed - gas[:, 0]
        down = np.zeros((3, n))
        down[:, : m - 1] = gas[:, 1:]
        enter = np.where(np.arange(n) >= on, fed[:, None], 0.0)
        balance = (down + enter - gas[:, [0]] - up) / (gas[:, [0]] + up)
        heat_down = np.zeros(n)
        heat_down[: m - 1] = liquid[1:] * falling[1:] * WATER - held[1:]
        heat = (into_heat + heat_down - liquid[0] * falling[0] * WATER + held[0]) / (vapor * rising[:n] * WATER) - 1
        left = [(of_water + pressures.sum(0))[:n] / pressure - 1, heat, balance[live].ravel(), np.ravel(acid)]
        if cold:
            left += [lost * over[live, n] / out[live] - 1, [(of_water + pressures.sum(0))[n] / top - 1]]
        else:
            left += [[lost / vapor[-1] - 1]]
        if answer:
            return kelvin, vapor, gas, liquid, kg, ph, lost, out
        return np.concatenate([np.ravel(v) for v in left])

    # A start for the root finder: the balances are linear once each tray's equilibrium and steam are taken from the last round.
    boiling = np.array([root(lambda k: water(k)[0] / p - 1, 380.0).x[0] for p in pressure])
    kelvin = np.r_[boiling, [condenser] * cold]
    latent = (water(boiling)[2] - water(boiling)[1]) * WATER
    net = max((brought + fed_j + held - (blown + water_fed) * water(boiling[0])[1] * WATER) / latent.mean(), 0.02 * water_fed)
    vapor, lost = np.full(n, net), net * (0.3 if cold else 1.0)
    gas = np.outer(fed, np.linspace(0.05, 1.0, m))
    for _ in range(rounds):
        below = blown + water_fed - lost
        liquid = np.r_[below, below + vapor - into_water][:m]
        kg = liquid * WATER + MOLAR @ gas
        acid = np.array([settle(kelvin[i], gas[:, i], kg[i], caustic[i]) for i in range(m)]).T
        pressures, share, gave, _ = tray(kelvin, gas, kg, acid[0], np.exp(acid[1]), np.exp(acid[2]), caustic)
        of_water = water(kelvin)[0] * share
        ratio = pressures / of_water / np.where(gas > 0, gas, 1.0)
        for g in np.flatnonzero(live):
            rises = np.zeros((n, m))  # gas that leaves each stage upward, for a mole in each liquid
            share_up = np.zeros(m)
            for i in range(n):
                share_up *= 1 - reach[i]
                share_up[i] += reach[i] * ratio[g, i]
                rises[i] = share_up * vapor[i]
            balance = np.vstack([-rises, np.zeros((int(cold), m))])
            balance[:, 0] -= 1
            balance[np.arange(m - 1), np.arange(1, m)] += 1
            if cold:
                balance[n, n] = -lost * ratio[g, n]
            wanted = np.r_[np.where(np.arange(n) >= on, -fed[g], 0.0), [-fed[g]] * cold]
            gas[g] = np.sqrt(gas[g] * np.maximum(np.linalg.solve(balance, wanted), 1e-25 * fed[g]))
        kelvin[:n] += np.clip(np.log(pressure / (of_water + pressures.sum(0))[:n]) * R * kelvin[:n] ** 2 / latent, -5, 5)
        falls, rising = water(kelvin)[1] * WATER, water(kelvin)[2] * WATER
        comes = np.r_[falls[1:] if cold else np.r_[falls[1:], falls[0]]]
        with_gas = np.r_[gave[1:] if cold else np.r_[gave[1:], gave[0]]]
        steam_up = (into_heat + (below - into_water) * comes - with_gas - below * falls[0] + gave[0]) / (rising[:n] - comes)
        vapor = np.sqrt(vapor * np.maximum(steam_up, 1e-3 * water_fed))
        if cold:
            alone = of_water[n]
            lost = np.sqrt(lost * min((fed.sum() - gas[:, 0].sum()) * alone / max(top - alone, 1e-3 * top), 0.95 * vapor[-1]))
        else:
            lost = vapor[-1]
    x = np.r_[kelvin[:n], np.log(vapor), np.log(gas[live]).ravel(), acid.ravel(), np.log(lost)]
    found = root(equations, x, tol=1e-12, options={"maxfev": 40000})
    return equations(found.x, True) if np.abs(found.fun).max() <= 1e-8 else None


def solve(**column):
    return next(filter(None, (strip(rounds, **column) for rounds in ROUNDS)), None) or sys.exit("no answer")


# Name, then the arguments of strip(). The feeds are round numbers in the range of the survey of 1972 and of crackers' water.
BLOWN, WARM = (0.30, 2.75e6), dict(base=0.0, condenser=None)
CASES = {
    "live_steam": dict(WARM, trays=8, above=0, efficiency=0.3, bottom=112e3, top=106e3, gases=(0.26, 0.0, 0.07), feed_k=336.0, steam=BLOWN),
    "equilibrium": dict(WARM, trays=5, above=0, efficiency=1.0, bottom=150e3, top=140e3, gases=(0.15, 0.01, 0.12), feed_k=360.0, steam=(0.15, 2.75e6)),
    "refluxed": dict(trays=12, above=2, efficiency=0.4, bottom=180e3, top=160e3, condenser=363.15, gases=(0.20, 0.02, 0.14), base=0.0, feed_k=370.0, duty=4.5e5),
    "caustic": dict(trays=10, above=0, efficiency=0.4, bottom=170e3, top=160e3, condenser=358.15, gases=(0.20, 0.0, 0.10), base=0.03, feed_k=365.0, steam=(0.20, 2.75e6)),
}
HEAD = ["case", "stage", "kelvin", "steam", "nh3", "co2", "h2s", "ph"]


def table():
    """From the bottom up: temperature, steam that rises, gases in the liquid that falls (mol per kg of feed), and pH."""
    rows = []
    for name, case in CASES.items():
        kelvin, vapor, gas, liquid, kg, ph, lost, out = solve(**case)
        n = len(vapor)
        for i in range(len(kelvin)):
            numbers = [kelvin[i], vapor[i] if i < n else lost, *gas[:, i], ph[i]]
            rows.append([name, "reflux" if i == n else str(i), *numbers])
    return rows


def main():
    np.seterr(all="ignore")  # the root finder may step outside the laws on its way
    if "--column" in sys.argv[1:]:
        given = json.load(sys.stdin)
        del given["column"], given["left"]
        kelvin, vapor, gas, liquid, kg, ph, lost, out = solve(**given)
        print(json.dumps([gas[g, 0] * MOLAR[g] / kg[0] * 1e6 for g in (0, 2)]))
        return 0
    rows = table()
    if "--check" not in sys.argv[1:]:
        with open(PATH, "w", encoding="utf-8") as f:
            for row in [HEAD, *rows]:
                print(*(f"{v:.8g}" if isinstance(v, float) else v for v in row), sep="\t", file=f)
        return 0
    with open(PATH, encoding="utf-8") as f:
        old = [line.rstrip("\n").split("\t") for line in f][1:]
    same = [a[:2] for a in old] == [b[:2] for b in rows]
    far = greatest((abs(float(x) - y) / max(abs(y), 1e-300) for a, b in zip(old, rows) for x, y in zip(a[2:], b[2:]) if y))
    print(f"{len(rows)} stages, largest difference {far:.1e}")
    return 0 if same and far < 1e-6 else 1


if __name__ == "__main__":
    sys.exit(main())
