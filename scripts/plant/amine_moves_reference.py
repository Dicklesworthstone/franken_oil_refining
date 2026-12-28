#!/usr/bin/env python3
"""Second calculation of the amine plant that moves (crates/forl-unitops/src/amine/moving.rs), laid on the CO2 plant beside the refinery at Mongstad.

    python3 scripts/plant/amine_moves_reference.py                      write tests/fixtures/plant/amine_moves_reference.tsv
    python3 scripts/plant/amine_moves_reference.py --check [TABLE]      compare with that table, and MEA's constants with the measured rows
    python3 scripts/plant/amine_moves_reference.py --fit                fit MEA's constants and say how far they miss
    python3 scripts/plant/amine_moves_reference.py --forecast OUT       the ten settings and every quarter minute of the three tests
    python3 scripts/plant/amine_moves_reference.py --judge FORECAST ANSWERS   the verdicts of the rule RC-33.90

Absorber and stripper are cut into cells of well mixed solvent. Gas passes at once and stands at the water's equilibrium over every cell. CO2 crosses
at the rate Dugas measured on a wetted wall, over all of the packing's surface. Water that evaporates in one place comes back in another as liquid, so
the solvent keeps its strength. Sumps are stirred, pipes do not mix. Flows are kg of solvent without its CO2, loadings mol CO2 per mol MEA.

ONE number is set on the plant: the exchanger's conductance, so that case 1 gives its 0.95 kg/s. Everything else is a size, a setting or a law.
Water is IAPWS SR1-86(1992), typed in again; the equations are typed anew, but they are the same equations as in Rust. So this tests the programming
and not the physics.
"""
import csv
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
from gaps import greatest

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
TABLE = PLANT / "amine_moves_reference.tsv"
R, CO2, H2O, MEA = 8.314462618, 0.04401, 0.018015, 0.06108
T0 = 313.15  # the gases' own heat is counted from here
GAS_J_MOL_K, CO2_J_MOL_K = 29.3, 38.5
DRY_KG_MOL = 0.02877  # nitrogen, oxygen and argon
DENSE = 1010.0  # kg of solvent without its CO2 in a cubic metre
SOLUTION = 1030.0  # kg/m3, the law's own
LAW = (8.18021, 9152.06, 6.10651, 5126.57)  # --fit
UPTAKE = (-13.6866, -10.0112, -19.9833, -0.0707, -0.1966)  # --fit
EXCHANGER_W_K, AT_KG_S = 421.6e3, 15.6  # set on case 1
STRIPPER_CELLS = 8
CASES = range(1, 11)
TESTS = ("gas_down", "gas_up", "solvent_down")
STILL = {"gas_down": 1.0, "gas_up": 1.0, "solvent_down": 5.0}  # minutes at the start over which the plant is taken to stand still
CARBON, MOIST = 3.62, 3.7  # vol% in the gas of the three tests; the record does not say


def table(name):
    """The rows of a table in the repository, or of another one by its whole path."""
    with open(PLANT / name, encoding="utf-8") as f:
        return list(csv.DictReader((line for line in f if not line.startswith("#")), delimiter="\t", quoting=csv.QUOTE_NONE))


SAID = {(f["case"], f["quantity"]): float(f["printed"].replace(",", "")) for f in table("figures.tsv")
        if f["case"].startswith(("amine-plant/mongstad", "exchanger/between-plates", "amine-solution/mea", "amine-chemistry/henry"))}
HERE = {q: v for (case, q), v in SAID.items() if case == "amine-plant/mongstad"}
PLATES = SAID["exchanger/between-plates", "power_of_the_flow"]
HENRY, HENRY_K = 1e-4 * SAID["amine-chemistry/henry", "co2"], SAID["amine-chemistry/henry", "co2_temperature"]
CAPACITY = (SAID["amine-solution/mea", "heat_capacity_303.15_K"], (SAID["amine-solution/mea", "heat_capacity_353.15_K"] - SAID["amine-solution/mea", "heat_capacity_303.15_K"]) / 50)


# ---- water and solvent


def water(t):
    """Vapor pressure in Pa, enthalpies of boiling water and of steam in J/kg."""
    tc, pc, rc = 647.096, 22.064e6, 322.0
    x, y = 1 - t / tc, t / tc
    a = ((-7.85951783, 1), (1.84408259, 1.5), (-11.7866497, 3), (22.6807411, 3.5), (-15.9618719, 4), (1.80122502, 7.5))
    p = pc * np.exp(sum(c * x**n for c, n in a) / y)
    slope = -p / t * (np.log(p / pc) + sum(c * n * x ** (n - 1) for c, n in a))
    dense = ((1.99274064, 1), (1.09965342, 2), (-0.510839303, 5), (-1.75493479, 16), (-45.5170352, 43), (-6.74694450e5, 110))
    thin = ((-2.03150240, 2), (-2.68302940, 4), (-5.38626492, 8), (-17.2991605, 18), (-44.7586581, 37), (-63.9201063, 71))
    liquid = rc * (1 + sum(c * x ** (n / 3) for c, n in dense))
    steam = rc * np.exp(sum(c * x ** (n / 6) for c, n in thin))
    alpha = 1000 * (-1135.905627715 - 5.65134998e-8 * y**-19 + 2690.66631 * y + 127.287297 * y**4.5 - 135.003439 * y**5 + 0.981825814 * y**54.5)
    return p, alpha + t / liquid * slope, alpha + t / steam * slope


GRID = np.linspace(275.0, 425.0, 6001)
_P, _L, _S = water(GRID)
LN_P, LIQUID, STEAM = np.log(_P), _L * H2O, _S * H2O


def look(t, column):
    """From the table of water, 40 places to a kelvin."""
    x = np.clip((t - 275.0) * 40.0, 0, 5999.999)
    i = x.astype(int)
    return column[i] + (x - i) * (column[i + 1] - column[i])


def over_water(t):
    return np.exp(look(t, LN_P))


def law(k, t, w, a):
    """Pa of CO2 over MEA of mass share w at loading a, and the J per mole of CO2 given off since the solvent was without any."""
    total = w * SOLUTION / MEA / 1000
    u = 1 / t - 1 / 350
    kc, kb = np.exp(k[0] + k[1] * u), np.exp(k[2] + k[3] * u)
    acid = np.maximum(a, 1e-6) * total
    low, high = np.zeros_like(kc * acid), np.zeros_like(kc * acid) + total
    for _ in range(46):
        free = 0.5 * (low + high)
        q = (kc * free + kb) * free
        h = 0.5 * (np.sqrt(q * q + 4 * q * acid) - q)
        over = free + h + acid * kc * free * free / (h + q) > total
        low, high = np.where(over, low, free), np.where(over, free, high)
    henry = HENRY * np.exp(HENRY_K * (1 / t - 1 / 298.15))
    return 1000 * acid * h / (h + q) / henry, R * (kc * free * free / (h + q) * k[1] + kb * free / (h + q) * k[3] + HENRY_K)


class Solvent:
    def __init__(self, w):
        self.w, self.n = w, w / MEA  # mol of MEA in a kg
        self.water = ((1 - w) / H2O) / ((1 - w) / H2O + w / MEA)

    def back(self, a, t):
        """Pa of CO2 over the solvent, and J per kg given off since it was without CO2."""
        pascal, heat = law(LAW, t, self.w, a)
        return pascal, self.n * np.maximum(a, 1e-6) * heat

    def cold(self, t):
        """J per kg of the solvent without CO2."""
        above = t - 303.2
        return (1 - self.w) / H2O * look(t, LIQUID) + self.n * above * (CAPACITY[0] + 0.5 * CAPACITY[1] * above)

    def enthalpy(self, a, t):
        return self.cold(t) - self.back(a, t)[1]


def uptake(k, a, t):
    """mol/(s Pa m2). Dugas measured from 40 to 100 C at loadings of 0.23 to 0.50; beyond 0.2 and 0.55 the last value stays."""
    a, u = np.clip(a, 0.2, 0.55) - 0.4, (1 / t - 1 / 333.15) / 1e-3
    return np.exp(k[0] + k[1] * a + k[2] * a * a + k[3] * u + k[4] * u * a)


# ---- the plant


def newton(miss, x, scale):
    """Solves miss(x) = 0; miss takes a stack of vectors. No step is longer than one `scale`."""
    for _ in range(40):
        step = scale * 1e-6
        found = miss(np.vstack([x[None], x[None] + np.diag(step)]))
        move = np.linalg.solve((found[1:] - found[0]).T / step, -found[0])
        size = np.max(np.abs(move) / scale)
        x = x + move * min(1.0, 1.0 / max(size, 1e-12))
        if size < 1e-9:
            return x
    raise RuntimeError(f"no solution, last step {size:.1e}")


class Absorber:
    def __init__(self, solvent, cells, area, mass, pascal):
        self.s, self.n, self.area, self.mass, self.p = solvent, cells, area / cells, mass / cells, pascal
        self.scale = np.concatenate([np.full(cells, 0.1), np.full(cells, 10.0)])

    def gas(self, a, t, feed):
        """From below upward: CO2 taken (mol/s) and heat given to each cell (W), and the solvent's enthalpies."""
        inert, co2, kelvin = feed
        back, held = self.s.back(a, t)
        wet = np.minimum(self.s.water * over_water(t), 0.9 * self.p)
        liquid, steam = look(t, LIQUID), look(t, STEAM)
        push = self.area * uptake(UPTAKE, a, t)
        taken, warmth = np.zeros_like(t), np.zeros_like(t)
        n, k = np.full(t.shape[0], co2), np.full(t.shape[0], kelvin)
        vapor = over_water(k)
        w, above = (inert + n) * vapor / (self.p - vapor), look(k, STEAM)
        for i in range(self.n - 1, -1, -1):
            dry = self.p - wet[:, i]
            b = inert - n - push[:, i] * back[:, i] + push[:, i] * dry
            out = 0.5 * (-b + np.sqrt(b * b + 4 * inert * (n + push[:, i] * back[:, i])))
            up = (inert + out) * wet[:, i] / dry
            comes = inert * GAS_J_MOL_K * (k - T0) + n * CO2_J_MOL_K * (k - T0) + w * (above - liquid[:, i])
            goes = inert * GAS_J_MOL_K * (t[:, i] - T0) + out * CO2_J_MOL_K * (t[:, i] - T0) + up * (steam[:, i] - liquid[:, i])
            taken[:, i], warmth[:, i] = n - out, comes - goes
            n, w, k, above = out, up, t[:, i], steam[:, i]
        return taken, warmth, self.s.cold(t) - held

    def step(self, x, lean, flow, feed, dt):
        """One implicit step. `lean` is (loading, kelvin), `flow` kg/s."""
        n, was = self.n, x.copy()
        held, fed = self.s.enthalpy(was[None, :n], was[None, n:])[0], float(self.s.enthalpy(np.array([lean[0]]), np.array([lean[1]]))[0])
        keep = self.mass / dt

        def miss(xs):
            a, t = xs[:, :n], xs[:, n:]
            taken, warmth, h = self.gas(a, t, feed)
            above_a = np.hstack([np.full((len(xs), 1), lean[0]), a[:, :-1]])
            above_h = np.hstack([np.full((len(xs), 1), fed), h[:, :-1]])
            return np.hstack([keep * (a - was[:n]) - flow * (above_a - a) - taken / self.s.n, (keep * (h - held) - flow * (above_h - h) - warmth) / 4e4])

        x = newton(miss, x, self.scale)
        return x, float(self.gas(x[None, :n], x[None, n:], feed)[0].sum())


class Stripper:
    """Packed cells above a sump that is boiled. The last cell is the boiled one: it stands at its boiling point."""

    def __init__(self, solvent, cells, area, masses, pascal, top_k=298.15):
        self.s, self.n, self.area, self.p = solvent, cells + 1, area / cells, pascal
        self.mass = np.concatenate([np.full(cells, masses[0] / cells), [masses[1]]])
        self.scale = np.concatenate([np.full(self.n, 0.1), np.full(self.n, 5.0)])
        self.reflux = float(look(np.array([top_k]), LIQUID)[0])

    def vapor(self, a, t, back, heat):
        """Upward: CO2 driven out of each cell (mol/s), heat given to it by the vapor (W), and the CO2 at the top."""
        wet = np.minimum(self.s.water * over_water(t), 0.99999 * self.p)
        liquid, steam = look(t, LIQUID), look(t, STEAM)
        out, warmth = np.zeros_like(t), np.zeros_like(t)
        last = self.n - 1
        share = back[:, last] / wet[:, last]
        s = np.maximum(heat / (steam[:, last] - liquid[:, last] + share * CO2_J_MOL_K * (t[:, last] - T0)), 0.0)
        c, k, above = s * share, t[:, last], steam[:, last]
        out[:, last] = c
        for i in range(last - 1, -1, -1):
            gas = self.p - wet[:, i]
            up = np.maximum(c + self.area * uptake(UPTAKE, a[:, i], t[:, i]) * (back[:, i] - gas), 1e-9)
            raised = up * wet[:, i] / gas
            comes = c * CO2_J_MOL_K * (k - T0) + s * (above - liquid[:, i])
            goes = up * CO2_J_MOL_K * (t[:, i] - T0) + raised * (steam[:, i] - liquid[:, i])
            out[:, i], warmth[:, i] = up - c, comes - goes
            c, s, k, above = up, raised, t[:, i], steam[:, i]
        warmth[:, 0] += s * (self.reflux - liquid[:, 0])  # the condensate comes back cold
        return out, warmth, c

    def step(self, x, rich, flow, heat, dt):
        """`rich` is (loading, J/kg)."""
        n, was = self.n, x.copy()
        held, keep = self.s.enthalpy(was[None, :n], was[None, n:])[0], self.mass / dt

        def every(xs):
            a, t = xs[:, :n], xs[:, n:]
            back, bound = self.s.back(a, t)
            h = self.s.cold(t) - bound
            above_a = np.hstack([np.full((len(xs), 1), rich[0]), a[:, :-1]])
            above_h = np.hstack([np.full((len(xs), 1), rich[1]), h[:, :-1]])
            gains = keep * (h - held) - flow * (above_h - h)
            out, warmth, c = self.vapor(a, t, back, heat - gains[:, -1])
            heats = (gains - warmth) / 1e4
            heats[:, -1] = (back[:, -1] + self.s.water * over_water(t[:, -1]) - self.p) / 1e3
            return np.hstack([keep * (a - was[:n]) - flow * (above_a - a) + out / self.s.n, heats]), c

        x = newton(lambda xs: every(xs)[0], x, self.scale)
        return x, float(every(x[None])[1][0])


class Pipe:
    """Solvent that moves on without mixing: portions of (kg, loading, J/kg), the oldest first."""

    def __init__(self, kg, load):
        self.inside = [(kg, *load)]

    def take(self, kg):
        left, out = kg, np.zeros(2)
        while left > 0:
            held, a, h = self.inside.pop(0)
            goes = min(held, left)
            out += goes * np.array([a, h])
            left -= goes
            if held > goes:
                self.inside.insert(0, (held - goes, a, h))
        return out / kg

    def push(self, kg, load):
        self.inside.append((kg, *load))


class Plant:
    def __init__(self, metres=24, exchanger=EXCHANGER_W_K):
        holds = {q[6:]: DENSE * v for q, v in HERE.items() if q.startswith("holds_")}
        self.s, self.exchanger, self.metres = Solvent(HERE["amine"] / 100), exchanger, metres
        self.absorber = Absorber(self.s, int(metres), HERE["absorber_length"] * HERE["absorber_width"] * metres * HERE["packing_area"],
                                 holds["absorber_packing"] * metres / 24, 1e5 * HERE["gas_pressure"])
        self.stripper = Stripper(self.s, STRIPPER_CELLS, HERE["stripper_section"] * HERE["stripper_packing"] * HERE["packing_area"],
                                 (holds["stripper_packing"], holds["stripper_sump"] + holds["reboiler"]),
                                 0.5e5 * (HERE["stripper_pressure_least"] + HERE["stripper_pressure_most"]))
        n, m = self.absorber.n, self.stripper.n
        self.lean_k = 273.15 + HERE["lean_temperature"]
        self.x = np.concatenate([np.linspace(0.25, 0.48, n), np.full(n, 318.0)])
        self.y = np.concatenate([np.linspace(0.42, 0.25, m), np.linspace(372.0, 392.0, m)])
        rich, warm, hot, cold = self.load(0.48, 308.0), self.load(0.48, 375.0), self.load(0.25, 392.0), self.load(0.25, self.lean_k)
        self.sump, self.sump_kg = rich, holds["absorber_sump"]
        half = 0.5 * holds["exchanger_rich"], 0.5 * holds["exchanger_lean"]
        self.cold_rich, self.hot_rich = Pipe(holds["cold_rich_pipe"] + half[0], rich), Pipe(holds["hot_rich_pipe"] + half[0], warm)
        self.hot_lean, self.cold_lean = Pipe(holds["hot_lean_pipes"] + half[1], hot), Pipe(holds["cold_lean_pipes"] + half[1] + holds["lean_cooler"], cold)

    def h(self, a, t):
        return float(self.s.enthalpy(np.array([a]), np.array([t]))[0])

    def load(self, a, t):
        return np.array([a, self.h(a, t)])

    def kelvin(self, load, low=300.0, high=395.0):
        """By secants."""
        f, g = self.h(load[0], low) - load[1], self.h(load[0], high) - load[1]
        for _ in range(30):
            t = high - g * (high - low) / (g - f)
            low, f, high, g = high, g, t, self.h(load[0], t) - load[1]
            if abs(g) < 1e-6:
                return t
        raise RuntimeError("no temperature")

    def step(self, rich_kg_s, gas, heat, dt):
        """`gas` is (mol/s without CO2 and water, mol/s of CO2, kelvin). Returns kg/s of CO2 taken up and driven out, both loadings, and the sump in C."""
        n, m = self.absorber.n, self.stripper.n
        flow = rich_kg_s / (1 + self.sump[0] * self.s.n * CO2)
        kg = flow * dt
        lean, hot = self.cold_lean.take(kg), self.hot_lean.take(kg)
        self.x, taken = self.absorber.step(self.x, (lean[0], self.lean_k), flow, gas, dt)
        self.sump = (self.sump_kg * self.sump + kg * self.load(self.x[n - 1], self.x[-1])) / (self.sump_kg + kg)
        self.cold_rich.push(kg, self.sump)
        rich = self.cold_rich.take(kg)
        warm_k, cold_k = self.kelvin(hot), self.kelvin(rich)
        most = hot[1] - self.h(hot[0], cold_k)
        units = self.exchanger * (flow / AT_KG_S) ** PLATES / flow * (warm_k - cold_k) / most
        passed = most * units / (1 + units)
        self.hot_rich.push(kg, rich + np.array([0.0, passed]))
        self.y, driven = self.stripper.step(self.y, self.hot_rich.take(kg), flow, heat, dt)
        self.hot_lean.push(kg, self.load(self.y[m - 1], self.y[-1]))
        self.cold_lean.push(kg, hot + np.array([0.0, -passed]))
        return taken * CO2, driven * CO2, self.sump[0], lean[0], self.y[-1] - 273.15

    def settle(self, *inputs):
        """Steps of two minutes until uptake and product agree to 1e-9."""
        was = None
        for k in range(2000):
            now = self.step(*inputs, 120.0)
            if was and k > 60 and abs(now[0] - now[1]) < 1e-9 * now[1] and abs(now[3] - was[3]) < 1e-9 * now[3]:
                return now
            was = now
        raise RuntimeError("the plant does not come to rest")


def gas_of(mol_s, co2, moist):
    return mol_s * (1 - (co2 + moist) / 100), mol_s * co2 / 100, 273.15 + HERE["gas_temperature"]


def setting(case):
    """The inputs of one of the ten cases, and the metres of packing in use."""
    s = {q: v for (place, q), v in SAID.items() if place == f"amine-plant/mongstad-case-{case}"}
    mol_s = s["gas"] * 1e3 * HERE["standard_pressure"] / R / (273.15 + HERE["standard_temperature"]) / 3600
    return (s["rich_solvent"], gas_of(mol_s, s["gas_co2"], s["gas_water"]), 1e3 * s["reboiler"]), s["packing"]


def record(test):
    return np.array([[float(r[c]) for c in ("minute", "gas_kg_s", "solvent_kg_s", "reboiler_kw")] for r in table("amine_moves_inputs.tsv") if r["test"] == test])


def steady(case):
    inputs, metres = setting(case)
    return Plant(metres).settle(*inputs)


def moves(test, dt=15.0):
    """Minute, kg/s of CO2 taken up and driven out, and the lean loading, from the record's inputs alone."""
    rec = record(test)
    kg_mol = CARBON / 100 * CO2 + MOIST / 100 * H2O + (1 - (CARBON + MOIST) / 100) * DRY_KG_MOL
    inputs = lambda gas, solvent, kw: (solvent, gas_of(gas / kg_mol, CARBON, MOIST), 1e3 * kw)
    plant = Plant()
    now = plant.settle(*inputs(*rec[rec[:, 0] <= STILL[test], 1:].mean(axis=0)))
    out = [(0.0, now[0], now[1], now[3])]
    for k in range(int(rec[-1, 0] * 60 / dt)):
        now = plant.step(*inputs(*(np.interp((k + 0.5) * dt / 60, rec[:, 0], rec[:, i]) for i in (1, 2, 3))), dt)
        out.append(((k + 1) * dt / 60, now[0], now[1], now[3]))
    return np.array(out)


def told():
    """Everything the table holds: {key: numbers}."""
    with ProcessPoolExecutor(4) as pool:
        curves = [pool.submit(moves, test) for test in TESTS]
        points = [pool.submit(steady, case) for case in CASES]
        out = {(f"case-{case}", "steady"): p.result() for case, p in zip(CASES, points)}
        whole = {test: c.result() for test, c in zip(TESTS, curves)}
    for test, curve in whole.items():
        for row in curve[40::40]:
            out[test, f"{row[0]:g}"] = tuple(row[1:])
    return out, whole


# ---- MEA's constants


def fit():
    """The law's four constants and the uptake's five, on the rows marked `fit`; and how far they miss on the others."""
    from scipy.optimize import least_squares

    share = lambda molal: 1 / (1 + 1 / (molal * MEA))
    number = lambda rows, *names: np.array([[float(r[n]) for n in names] for r in rows])
    wagner = {}
    for role in ("fit", "check"):
        d = number([r for r in table("amine_solubility.tsv") if r["amine"] == "MEA" and r["role"] == role], "temperature_k", "strength", "co2", "co2_pressure")
        wagner[role] = np.column_stack([d[:, 0], share(d[:, 1]), d[:, 2] / d[:, 1], 1e3 * d[:, 3]])
    wall = {role: [r for r in table("mea_uptake.tsv") if r["role"] == role] for role in ("fit", "check")}
    dugas = {role: number(rows, "celsius", "mol_kg_water", "loading", "co2_pa") for role, rows in wall.items()}
    dugas = {role: np.column_stack([d[:, 0] + 273.15, share(d[:, 1]), d[:, 2], d[:, 3]]) for role, d in dugas.items()}
    heats = {}
    for role in ("fit", "check"):
        d = number([r for r in table("mea_heat.tsv") if r["role"] == role], "kelvin", "amine_mass_fraction", "co2_mole_fraction", "kj_mol_co2")
        a = d[:, 2] / (1 - d[:, 2]) * (1 + (1 - d[:, 1]) / H2O * MEA / d[:, 1])
        heats[role] = np.column_stack([d[:, 0], d[:, 1], a, -1e3 * d[:, 3]])
    ln = lambda k, d: np.log(law(k, *d[:, :3].T)[0] / d[:, 3])
    off = lambda k, d: law(k, *d[:, :3].T)[1] - d[:, 3]
    weigh = lambda miss, scale: miss / scale / len(miss) ** 0.5
    k = least_squares(lambda k: np.concatenate([weigh(ln(k, wagner["fit"]), 0.15), weigh(ln(k, dugas["fit"]), 0.15), weigh(off(k, heats["fit"]), 4e3)]),
                      (8.3, 9000, 6.1, 4600), x_scale=(1, 1000, 1, 1000), loss="soft_l1").x
    rates = number([r for r in wall["fit"] if r["uptake_mol_s_pa_m2"] != "-"], "celsius", "loading", "uptake_mol_s_pa_m2")
    a, u = rates[:, 1] - 0.4, (1 / (rates[:, 0] + 273.15) - 1 / 333.15) / 1e-3
    by = np.linalg.lstsq(np.column_stack([np.ones_like(a), a, a * a, u, u * a]), np.log(rates[:, 2]), rcond=None)[0]
    factor = lambda miss: f"{len(miss)} points, mean factor {np.exp(np.abs(miss).mean()):.3f}, on average {np.exp(miss.mean()):.3f} of the measured"
    say = [f"pressure over Wagner's points in the fit: {factor(ln(k, wagner['fit']))}", f"pressure over Wagner's others: {factor(ln(k, wagner['check']))}",
           f"  of the fit's, at 393 K: {factor(ln(k, wagner['fit'][wagner['fit'][:, 0] > 390]))}",
           f"pressure over Dugas' points in the fit (7 and 9 mol/kg): {factor(ln(k, dugas['fit']))}", f"pressure over his others (11 and 13): {factor(ln(k, dugas['check']))}"]
    say += [f"heat, {name}: {len(d)} points, mean miss {np.abs(off(k, d)).mean() / 1e3:.1f}, on average {off(k, d).mean() / 1e3:+.1f} kJ/mol" for name, d in (("in the fit", heats["fit"]), ("at 298 K, not in the fit", heats["check"]))]
    for role in ("fit", "check"):
        d = number([r for r in wall[role] if r["uptake_mol_s_pa_m2"] != "-"], "celsius", "loading", "uptake_mol_s_pa_m2")
        say.append(f"uptake, {role}: {factor(np.log(uptake(by, d[:, 1], d[:, 0] + 273.15) / d[:, 2]))}")
    return k, by, say


# ---- the judgment

WINDOW = 5.0  # minutes
TRAVEL = "travels with the solvent"
RESTLESS = 0.0045  # kg/s; a meter that wavers more than this cannot judge the third test


def windows(minutes, values, last):
    """Means over [0, 5), [5, 10) ...; NaN where fewer than half of the quarter minutes were read."""
    out = np.full(int(last // WINDOW), np.nan)
    for i in range(len(out)):
        inside = (minutes >= i * WINDOW) & (minutes < (i + 1) * WINDOW) & np.isfinite(values)
        if inside.sum() * 0.25 >= 0.5 * WINDOW:
            out[i] = values[inside].mean()
    return out


def score(minutes, forecast, at, seen, last):
    """How far a forecast lies from a record, both about their own means over the windows read. `miss`: root mean square of the difference, in 100
    parts of the record's own. `size`: by how much the forecast has to be multiplied to miss least. `late`: by how many minutes it has to be moved."""
    mine = lambda shift: windows(at, np.interp(at - shift, minutes, forecast), last)
    theirs = windows(at, seen, last)

    def about(shift):
        f = mine(shift)
        both = np.isfinite(f) & np.isfinite(theirs)
        return f[both] - f[both].mean(), theirs[both] - theirs[both].mean()

    f, r = about(0.0)
    shifts = np.arange(-60.0, 61.0)
    far = [np.mean((a - b) ** 2) for a, b in map(about, shifts)]
    moved = np.sqrt(np.mean(r**2))
    return dict(miss=100 * np.sqrt(np.mean((f - r) ** 2)) / moved, size=(f * r).sum() / max((f * f).sum(), 1e-30), late=shifts[int(np.argmin(far))],
                windows=len(r), of=len(theirs), moved=moved)


def travels(minutes, what, solvent, pipe, tank):
    """`what` behind `pipe` cubic metres that do not mix and one stirred tank of `tank` cubic metres, both full of solvent that flows."""
    kg = 60 * np.diff(minutes, prepend=minutes[0]) * solvent
    run = np.cumsum(kg)
    late = np.interp(run - pipe * DENSE, run, what)
    out = [what[0]]
    for i in range(1, len(minutes)):
        out.append(out[-1] + (late[i] - out[-1]) * (1 - np.exp(-kg[i] / (tank * DENSE))))
    return np.array(out)


def guesses(test, minutes, taken):
    """What a reader without FORL's plant could say of the product: it stays, it goes with the gas, it goes with the reboiler's heat, it is the uptake of
    the same moment, or one stirred tank with all of the plant's solvent lies between uptake and product. The strongest has no chemistry in it either:
    the gas's change travels through the rich side, and a change of heat drives out as much more until the solvent has gone round once."""
    rec = record(test)
    gas, solvent, heat = (np.interp(minutes, rec[:, 0], rec[:, i]) for i in (1, 2, 3))
    holds = lambda *names: sum(HERE["holds_" + name] for name in names)
    everything, share = holds("everything"), heat / heat[0]
    way = travels(minutes, gas / gas[0], solvent, holds("cold_rich_pipe", "exchanger_rich", "hot_rich_pipe"), holds("absorber_packing", "absorber_sump"))
    return {"stays": np.full(len(minutes), taken[0]), "goes with the gas": taken[0] * gas / gas[0], "goes with the heat": taken[0] * share,
            "is the uptake": taken, "one tank": travels(minutes, taken, solvent, 0.0, everything),
            TRAVEL: taken[0] * (way + share - travels(minutes, share, solvent, 0.0, everything))}


def wavers(minutes, seen, last):
    """How far a record's five-minute means scatter about their neighbours, kg/s: from the median of their second differences."""
    means = windows(minutes, seen, last)
    bends = np.abs(means[2:] - 2 * means[1:-1] + means[:-2])
    return float(np.median(bends[np.isfinite(bends)]) / 0.6745 / 6**0.5) if np.isfinite(bends).any() else float("inf")


def judge(forecast, answers):
    """The verdicts of the rule RC-33.90. Both are {test: array of minute, driven, taken}, and under "steady" {case: kg/s driven out}."""
    verdicts, products = {}, answers["steady"]
    for test in TESTS:
        f, a = forecast[test], answers[test]
        last = min(f[-1, 0], a[-1, 0]) + 0.25
        for column, name in ((1, "product"), (2, "uptake")):
            s = score(f[:, 0], f[:, column], a[:, 0], a[:, column], last)
            rivals = {k: score(f[:, 0], g, a[:, 0], a[:, column], last)["miss"] for k, g in guesses(test, f[:, 0], f[:, 2]).items()}
            verdicts[test, name] = (s, rivals)
            level = np.nanmean(windows(f[:, 0], f[:, column], last)) - np.nanmean(windows(a[:, 0], a[:, column], last))
            print(f"{test} {name}: miss {s['miss']:.1f} in 100, size {s['size']:.2f}, late {s['late']:+.0f} min, {s['windows']} of {s['of']} windows, the record moves by "
                  f"{s['moved']:.4f} kg/s, FORL's mean lies {level:+.4f} kg/s off; guesses " + ", ".join(f"{k} {v:.1f}" for k, v in rivals.items()))
    enough = lambda test: verdicts[test, "product"][0]["windows"] >= 0.8 * verdicts[test, "product"][0]["of"]
    miss = lambda test: verdicts[test, "product"][0]["miss"]
    rival = lambda test, name: verdicts[test, "product"][1][name]
    beats = lambda test, but="": np.isfinite(miss(test)) and all(miss(test) <= rival(test, k) - 5 for k in verdicts[test, "product"][1] if k != but)
    word = lambda tests, holds: "UNDECIDED" if not all(map(enough, tests)) else "HOLDS" if holds else "FAILS"
    both = ("gas_down", "gas_up")
    s = {t: verdicts[t, "product"][0] for t in TESTS}
    print("1 the product follows the gas:", word(both, all(miss(t) <= 40 for t in both)))
    print("2 by as much and when:", word(both, all(0.8 <= s[t]["size"] <= 1.25 and abs(s[t]["late"]) <= 6 for t in both)))
    print("3 nearer than five guesses:", word(both, all(beats(t, but=TRAVEL) for t in both)))
    ours, theirs = (np.hypot(*pair) / 2**0.5 for pair in (list(map(miss, both)), [rival(t, TRAVEL) for t in both]))
    print(f"4 nearer than solvent that only travels, {ours:.1f} and {theirs:.1f} over both tests:", word(both, bool(np.isfinite(ours) and ours <= theirs - 5)))
    third = answers["solvent_down"]
    restless = wavers(third[:, 0], third[:, 1], min(forecast["solvent_down"][-1, 0], third[-1, 0]) + 0.25)
    needed = restless < RESTLESS or not enough("solvent_down")
    print(f"5 less solvent, a meter that wavers by {restless:.4f} kg/s, so level 4 " + ("needs this:" if needed else "does not need this:"),
          word(("solvent_down",), miss("solvent_down") <= 40 and beats("solvent_down")))
    first = SAID["amine-plant/mongstad-case-1", "co2_product"]
    heat = lambda case: first * setting(case)[0][2] / setting(1)[0][2]
    share = lambda case: first * setting(case)[0][1][1] / setting(1)[0][1][1]
    rows = {"FORL": forecast["steady"], "same heat for each kg": {c: heat(c) for c in range(2, 11)}, "same share taken": {c: share(c) for c in range(2, 11)}, "as in case 1": {c: first for c in range(2, 11)}}
    off, blind = {}, {}
    size = lambda gaps: 100 * np.sqrt(np.mean(gaps**2))
    for name, says in rows.items():
        gaps = np.array([says[c] / products[c] - 1 for c in range(2, 11)])
        off[name], blind[name] = size(gaps), size(gaps[:4])
        print(f"{name}: {off[name]:.2f} in 100, in the four blind ones {blind[name]:.2f}; case by case " + " ".join(f"{100 * g:+.1f}" for g in gaps))
    mine = off.pop("FORL")
    print("6 nine settings at rest:", "HOLDS" if mine <= 8 and blind["FORL"] <= 8 and all(mine <= v - 1 for v in off.values()) else "FAILS")


def curves(path):
    """{test: array of minute, driven, taken} from a file with the columns test, minute, driven_kg_s, taken_kg_s; `-` was not read."""
    out = {}
    with open(path, encoding="utf-8") as f:
        for r in csv.DictReader(f, delimiter="\t"):
            if r["test"] in TESTS:
                out.setdefault(r["test"], []).append([float(r["minute"])] + [np.nan if r[c] == "-" else float(r[c]) for c in ("driven_kg_s", "taken_kg_s")])
            else:
                out.setdefault("steady", {})[int(r["test"].removeprefix("case-"))] = float(r["driven_kg_s"])
    return {k: v if k == "steady" else np.array(v) for k, v in out.items()}


def main():
    what = sys.argv[1:2]
    if what == ["--fit"]:
        k, by, say = fit()
        print("law", " ".join(f"{v:.6g}" for v in k), "\nuptake", " ".join(f"{v:.4f}" for v in by), "\n" + "\n".join(say))
        return 0
    if what == ["--judge"]:
        forecast, answers = curves(sys.argv[2]), curves(sys.argv[3])
        for name, said in (("forecast", forecast), ("answers", answers)):
            if set(said) != {*TESTS, "steady"} or sorted(said["steady"]) != list(CASES):
                raise SystemExit(f"the {name} must hold the three tests and the ten settings, no more and no fewer")
            if not abs(said["steady"][1] - SAID["amine-plant/mongstad-case-1", "co2_product"]) < 1e-3:
                raise SystemExit(f"case 1 of the {name} is not the product that the plant was set on")
        judge(forecast, answers)
        return 0
    out, whole = told()
    if what == ["--forecast"]:
        with open(sys.argv[2], "x", encoding="utf-8") as f:
            f.write("test\tminute\tdriven_kg_s\ttaken_kg_s\n")
            f.writelines(f"case-{case}\t-\t{out[f'case-{case}', 'steady'][1]:.5f}\t{out[f'case-{case}', 'steady'][0]:.5f}\n" for case in CASES)
            f.writelines(f"{test}\t{r[0]:g}\t{r[2]:.5f}\t{r[1]:.5f}\n" for test in TESTS for r in whole[test])
        return 0
    rows = [(*key, *(f"{v:.8g}" for v in values), *["-"] * (5 - len(values))) for key, values in out.items()]
    names = ("run", "minute", "taken_kg_s", "driven_kg_s", "rich_or_lean", "lean", "sump_c")
    if what == []:
        TABLE.write_text("\n".join("\t".join(r) for r in [names, *rows]) + "\n", encoding="utf-8")
        print(len(rows), "rows written")
        return 0
    if what != ["--check"]:
        raise SystemExit(__doc__)
    kept = {(r["run"], r["minute"]): [float(r[n]) for n in names[2:] if r[n] != "-"] for r in table(Path(sys.argv[2]).resolve() if sys.argv[2:] else TABLE)}
    if set(kept) != set(out):
        print("the table holds other rows")
        return 1
    apart = greatest(abs(a / b - 1) if len(kept[key]) == len(out[key]) else float("nan") for key in out for a, b in zip(kept[key], out[key]))
    k, by, _ = fit()
    constants = greatest(abs(a / b - 1) for a, b in zip([*k, *by], [*LAW, *UPTAKE]))
    case_1 = abs(out["case-1", "steady"][1] - SAID["amine-plant/mongstad-case-1", "co2_product"])
    print(f"{len(out)} rows, at most {apart:.1e} apart; MEA's constants at most {constants:.1e} from the fit; case 1 is {case_1:.1e} kg/s off the number it is set on")
    return int(not (apart < 1e-6 and constants < 2e-3 and case_1 < 5e-4))


if __name__ == "__main__":
    sys.exit(main())
