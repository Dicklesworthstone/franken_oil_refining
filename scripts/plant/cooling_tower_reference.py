#!/usr/bin/env python3
"""The second calculation of the cooling tower (RC-33.34, RC-33.35). It gave both forecasts that were posted before their answers were read. It writes nothing.

    python3 scripts/plant/cooling_tower_reference.py [--check] [--fit] [--score]

`--check` calculates every column of tests/fixtures/plant/cooling_tower_forecast.tsv and cooling_tower_later_forecast.tsv once more from the posted
constants. `--fit` finds the constants of the tower and its rivals again on the sixteen points of the fit, and then those that the later campaign would
have asked for. `--score` compares both posted forecasts with the measured points.

Poppe's equations are integrated along the height of the fill with Runge and Kutta's rule, and Newton's rule finds the cold water and the evaporated water.
FORL (`crates/forl-flowsheet/src/cooling_tower.rs`) integrates over the water's temperature. Heats are NASA's nine-term records here and FrankenSim's gas data
in FORL. Water at saturation is IAPWS SR1-86(1992) in both.
"""
import csv
import math
import sys
from pathlib import Path

import numpy as np
from scipy.optimize import least_squares

sys.path.insert(0, str(Path(__file__).resolve().parent))
from amine_reference import water as saturated
from crude_heater_reference import GASES

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
R, ZERO = 8.314462618, 273.15
FOOT = 0.3048


def table(name):
    with open(PLANT / name, encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


FIGURES = {(f["case"], f["quantity"]): float(f["printed"].replace(",", ".")) for f in table("figures.tsv") if f["case"].startswith(("tower/", "air/"))}
AIR, WATER = FIGURES["air/nasa", "molar_mass"] / 1000, FIGURES["air/nasa", "water_molar_mass"] / 1000
SHARES = {g: FIGURES["air/nasa", n] / 100 for g, n in (("N2", "nitrogen"), ("O2", "oxygen"), ("Ar", "argon"), ("CO2", "carbon_dioxide"))}
RECORDS = GASES | {"Ar": (0.0, 0.0, 2.5, 0.0, 0.0, 0.0, 0.0, -745.375)}  # argon in the same file
RATIO = WATER / AIR
LEWIS, LEWIS_RATIO = FIGURES["air/bosnjakovic", "lewis_base"] ** (2 / 3), FIGURES["air/bosnjakovic", "lewis_humidity"]
SEA_LEVEL = 100 * FIGURES["air/nws", "sea_level_pressure"]
PRESSURE = SEA_LEVEL * (1 - FIGURES["tower/almeria", "elevation"] / FOOT / FIGURES["air/nws", "pressure_altitude"]) ** (1 / FIGURES["air/nws", "pressure_exponent"])
# As they were posted on 2026-12-23, 18:39:43 UTC. The last is the tower with its own exponents for water and air.
CONSTANTS = {
    "tower": (1.2898, 0.7607),
    "Merkel": (1.2101, 0.8064),
    "Lewis factor one": (1.2971, 0.7705),
    "curve in percent": (0.8027, 0.9615),
    "sea level": (1.4399, 0.7402),
    "two exponents": (1.1513, 0.6941, 0.7972),
}
OPTIONS = {"Merkel": {"merkel": True}, "Lewis factor one": {"lewis": False}}
RIVALS = ("constant approach", "constant effectiveness", "power of the flow ratio", "straight line")
LITRES = "/litres_h"


def molar(gas, t):
    a = RECORDS[gas]
    return R * (-a[0] / t + a[1] * np.log(t) + a[2] * t + a[3] * t**2 / 2 + a[4] * t**3 / 3 + a[5] * t**4 / 4 + a[6] * t**5 / 5 + a[7])


MELT = molar("liquid water", ZERO) / WATER  # enthalpies count from liquid water at 0 °C


def dry(t):
    return sum(x * molar(g, t) for g, x in SHARES.items()) / AIR


def vapor(t):
    return molar("H2O", t) / WATER - MELT


def liquid(t):
    return molar("liquid water", t) / WATER - MELT


def density(t):
    x = 1 - t / 647.096
    b = ((1.99274064, 1), (1.09965342, 2), (-0.510839303, 5), (-1.75493479, 16), (-45.5170352, 43), (-6.74694450e5, 110))
    return 322.0 * (1 + sum(c * x ** (n / 3) for c, n in b))


def full(t, p):
    """The most water that air holds, kg per kg of dry air."""
    s = saturated(t)[0]
    return RATIO * s / (p - s)


def moist(t, w, p):
    """Enthalpy of air with its water, per kg of dry air. What the air cannot hold is mist."""
    v = np.minimum(w, full(t, p))
    return dry(t) + v * vapor(t) + (w - v) * liquid(t)


def wet_bulb(t, w, p):
    low, high = np.full_like(t, 250.0), t.copy()
    for _ in range(50):
        b = (low + high) / 2
        up = moist(b, full(b, p), p) - moist(t, w, p) - (full(b, p) - w) * liquid(b) > 0
        high, low = np.where(up, b, high), np.where(up, low, b)
    return (low + high) / 2


def warmth(h, w, p, t):
    """The temperature of air with this enthalpy, near `t`."""
    for _ in range(8):
        step = (moist(t, w, p) - h) / ((moist(t + 1e-3, w, p) - moist(t - 1e-3, w, p)) / 2e-3)
        t = t - np.clip(step, -10, 10)
        if np.max(np.abs(step)) < 1e-8:
            break
    return t


def climb(cold, evaporated, flow, air_k, w_in, air, number, p, lewis, merkel, steps):
    """Air rises from 0 to 1 past falling water. The air's water and enthalpy at the top, and the water's enthalpy there."""
    h_in, lose = moist(air_k, w_in, p), 0 if merkel else 1
    base = (flow - evaporated) * liquid(cold)

    def fallen(w, h):
        return (base + air * (h - h_in)) / (flow - evaporated + lose * air * (w - w_in))

    def change(w, h, t):
        heat = fallen(w, h)
        water = np.clip(cold + (heat - liquid(cold)) / 4180.0, 274.0, 355.0)
        for _ in range(2):
            water = np.clip(water - (liquid(water) - heat) / 4180.0, 274.0, 355.0)
        t = warmth(h, w, p, t)
        at_water, holds = full(water, p), np.minimum(w, full(t, p))
        if merkel:
            return number * (at_water - w), number * (moist(water, at_water, p) - h), t
        factor = 1.0
        if lewis:
            q = (LEWIS_RATIO + at_water) / (LEWIS_RATIO + holds)
            even = np.abs(q - 1) < 1e-9
            factor = LEWIS * np.where(even, 1.0, (q - 1) / np.where(even, 1.0, np.log(np.where(even, 2.0, q))))
        warming = dry(water) - dry(t) + holds * (vapor(water) - vapor(t)) + (w - holds) * (liquid(water) - liquid(t))
        return number * (at_water - holds), number * (factor * warming + vapor(water) * (at_water - holds)), t

    w, h, t, d = w_in, h_in, air_k, 1 / steps
    for _ in range(steps):
        a1, b1, t = change(w, h, t)
        a2, b2, t2 = change(w + d / 2 * a1, h + d / 2 * b1, t)
        a3, b3, _ = change(w + d / 2 * a2, h + d / 2 * b2, t2)
        a4, b4, t = change(w + d * a3, h + d * b3, t2)
        w = np.clip(w + d / 6 * (a1 + 2 * a2 + 2 * a3 + a4), 0.0, 0.4)
        h = h + d / 6 * (b1 + 2 * b2 + 2 * b3 + b4)
    return w, h, fallen(w, h)


def tower(warm, flow, air_k, w_in, air, me, p, bulb, lewis=True, merkel=False, steps=8, guess=None):
    """Cold water and evaporated water. `me`: the transfer number on the water's flow at the inlet."""
    if guess is None:
        cold = bulb + 0.4 * (warm - bulb)
        guess = cold, 0.8 * flow * 4180.0 * (warm - cold) / 2.42e6
    cold, evaporated = guess
    d_cold, d_lost = 1e-3, 1e-6
    three = lambda x: np.concatenate([x, x, x])
    fixed = [three(x) for x in (flow, air_k, w_in, air, me * flow / air)]
    for _ in range(40):
        w, _, top = climb(np.concatenate([cold, cold + d_cold, cold]), np.concatenate([evaporated, evaporated, evaporated + d_lost]), *fixed, p, lewis, merkel, steps)
        lost = np.zeros_like(w) if merkel else fixed[3] * (w - fixed[2])
        f = (top - three(liquid(warm))).reshape(3, -1)
        g = lost.reshape(3, -1) - np.stack([evaporated, evaporated, evaporated + d_lost])
        if np.abs(f[0]).max() < 1e-3 and np.abs(g[0]).max() < 1e-9:
            return cold, air * (w[: len(warm)] - w_in)
        fc, fl, gc, gl = (f[1] - f[0]) / d_cold, (f[2] - f[0]) / d_lost, (g[1] - g[0]) / d_cold, (g[2] - g[0]) / d_lost
        det = fc * gl - fl * gc
        step = (f[0] * gl - fl * g[0]) / det
        cut = np.minimum(1.0, 5.0 / np.maximum(np.abs(step), 1e-300))
        cold = np.clip(cold - cut * step, np.minimum(bulb, warm), warm)
        evaporated = np.clip(evaporated - cut * (fc * g[0] - gc * f[0]) / det, -0.1 * flow, 0.2 * flow)
    raise ValueError("no solution")


class Points:
    def __init__(self, rows, p=PRESSURE):
        air_c, humidity, warm_c, flow, self.fan = np.array([[float(r[k]) for k in ("air_c", "humidity_pct", "warm_c", "water_m3_h", "fan_pct")] for r in rows]).T
        self.air_k, self.warm, self.p, self.last = air_c + ZERO, warm_c + ZERO, p, {}
        self.flow = flow / 3600 * density(self.warm)
        steam = humidity / 100 * saturated(self.air_k)[0]
        self.w = RATIO * steam / (p - steam)
        self.bulb = wet_bulb(self.air_k, self.w, p)
        self.cold = np.array([float(r["cold_c"]) for r in rows]) + ZERO
        self.consumed = np.array([float(r["consumed_l_h"]) for r in rows])

    def air(self, percent=False):
        """The README's curve of the air's flow, kg/s. At 100% the fan runs at 50 Hz."""
        f = self.fan if percent else self.fan / 2
        return sum(FIGURES["tower/almeria", n] * f**k for n, k in (("air_square", 2), ("air_linear", 1), ("air_constant", 0)))

    def run(self, law, constants):
        air = self.air(law == "curve in percent")
        c, n, m = constants if len(constants) == 3 else (*constants, constants[1])
        found = tower(self.warm, self.flow, self.air_k, self.w, air, c * self.flow**-n * air**m, self.p, self.bulb, guess=self.last.get(law), **OPTIONS.get(law, {}))
        self.last[law] = found
        return found


def rms(x):
    return float(np.sqrt(np.mean(np.square(x))))


def refit(law, points):
    start = (1.2, 0.7, 0.7) if law == "two exponents" else (1.0, 0.6)
    found = least_squares(lambda x: points.run(law, (math.exp(x[0]), *x[1:]))[0] - points.cold, (math.log(start[0]), *start[1:]), x_scale=0.1, diff_step=1e-4)
    return (math.exp(found.x[0]), *(float(v) for v in found.x[1:])), rms(found.fun)


def rivals(points):
    """Each rival fitted to the same points with the same measure: a rule from points to cold water."""
    reach = points.warm - points.bulb
    approach = float(np.mean(points.cold - points.bulb))
    share = float(np.sum(reach * (points.warm - points.cold)) / np.sum(reach**2))
    c, n = least_squares(lambda x: points.warm - math.exp(x[0]) * (points.flow / points.air()) ** x[1] * reach - points.cold, (math.log(share), -0.3)).x
    columns = lambda q: np.column_stack([np.ones(len(q.warm)), q.bulb - ZERO, q.air_k - ZERO, q.warm - ZERO, q.flow, q.air()])
    line = np.linalg.lstsq(columns(points), points.cold - ZERO, rcond=None)[0]
    rules = (
        lambda q: q.bulb + approach,
        lambda q: q.warm - share * (q.warm - q.bulb),
        lambda q: q.warm - math.exp(c) * (q.flow / q.air()) ** n * (q.warm - q.bulb),
        lambda q: columns(q) @ line + ZERO,
    )
    return dict(zip(RIVALS, rules))


# The later record's own names for the columns.
LATER = {"air_c": "Tamb", "humidity_pct": "HR", "warm_c": "Twct_in", "water_m3_h": "qwct", "fan_pct": "wwct", "cold_c": "Twct_out", "consumed_l_h": "Cw"}


def later_points():
    """The later campaign in the form of the first record. Row 9 has the tower off, and row 15 repeats row 7."""
    rows = [r for r in table("cooling_tower_later.tsv") if float(r["wwct"]) > 0]
    return [{"campaign": "CC-val", "point": r["source_row"], "same_as": "CC-val:7" if r["source_row"] == "15" else "-"} | {k: r[v] for k, v in LATER.items()} for r in rows]


def split(rows):
    """The points of the fit and the points that were foretold."""
    return [r for r in rows if r["campaign"] == "Exp1" and r["same_as"] == "-"], [r for r in rows if r["campaign"] != "Exp1"]


def forecast(rows):
    own, new = split(rows)
    out, points, sea = {}, Points(new), Points(new, SEA_LEVEL)
    for law, constants in CONSTANTS.items():
        cold, lost = (sea if law == "sea level" else points).run(law, constants)
        out[law], out[law + LITRES] = cold - ZERO, lost * 3.6e6 / density(cold)
        if law == "tower":
            middle = (points.warm + cold) / 2
            heat = points.flow * (liquid(points.warm) - liquid(cold))
            out["all heat evaporates" + LITRES] = heat / (vapor(middle) - liquid(middle)) * 3.6e6 / density(cold)
    return out | {name: rule(points) - ZERO for name, rule in rivals(Points(own)).items()}


def score(rows, posted):
    """Misses of a posted forecast: the judged points of Exp2, those of Exp3, which were known before, and those of the later campaign."""
    _, new = split(rows)
    out = {}
    for label, campaign in (("judged", "Exp2"), ("known", "Exp3"), ("later", "CC-val")):
        chosen = [(r, f) for r, f in zip(new, posted, strict=True) if r["campaign"] == campaign and r["same_as"] == "-"]
        for name in list(posted[0])[2:] if chosen else ():
            measured = np.array([float(r["consumed_l_h" if name.endswith(LITRES) else "cold_c"]) for r, _ in chosen])
            miss = np.array([float(f[name]) for _, f in chosen]) - measured
            mape = 100 * float(np.mean(np.abs(miss / measured)))
            if name.endswith(LITRES):
                out[label, name] = {"sum": 100 * float(miss.sum() / measured.sum()), "rms": 100 * rms(miss / measured), "mape": mape}
            else:
                out[label, name] = {"mean": float(miss.mean()), "rms": rms(miss), "mape": mape}
    return out


def main():
    asked = set(sys.argv[1:]) or {"--check"}
    if not asked <= {"--check", "--fit", "--score"}:
        sys.exit(__doc__)
    rows, wrong = table("cooling_tower_runs.tsv"), []
    own = split(rows)[0]
    both = (rows, table("cooling_tower_forecast.tsv")), (own + later_points(), table("cooling_tower_later_forecast.tsv"))
    if "--check" in asked:
        for points, posted in both:
            largest = {}
            for name, found in forecast(points).items():
                miss = np.nan_to_num(np.abs(found - np.array([float(f[name]) for f in posted])), nan=np.inf)
                unit = LITRES if name.endswith(LITRES) else "K"
                largest[unit] = max(largest.get(unit, 0), float(miss.max()))
                if miss.max() > (0.02 if unit == LITRES else 0.001):
                    wrong.append(f"{name}: {miss.max():.5f} at {posted[int(miss.argmax())]['campaign']}:{posted[int(miss.argmax())]['point']}")
            print(f"check: {len(posted)} points, {len(posted[0]) - 2} columns, largest difference {largest['K']:.5f} K and {largest[LITRES]:.5f} l/h, {len(wrong)} wrong")
    if "--fit" in asked:
        points = Points(own)
        for law in ("tower", "curve in percent"):
            constants, miss = refit(law, points)
            print(f"fit {law}: {' '.join(f'{v:.4f}' for v in constants)}, miss {miss:.4f} K")
            if any(abs(a - b) > 1.5e-4 for a, b in zip(constants, CONSTANTS[law])):
                wrong.append(f"{law}: {constants}")
        for name, rule in rivals(points).items():
            print(f"fit {name}: miss {rms(rule(points) - points.cold):.4f} K")
        after = Points([r for r in later_points() if r["same_as"] == "-"])
        for law in ("tower", "two exponents"):
            constants, miss = refit(law, after)
            print(f"fit to the later campaign, after its answers were known, {law}: {' '.join(f'{v:.4f}' for v in constants)}, miss {miss:.4f} K")
    if "--score" in asked:
        for points, posted in both:
            for (label, name), numbers in score(points, posted).items():
                print(f"score {label} {name}: {' '.join(f'{k} {v:.4f}' for k, v in numbers.items())}")
    if wrong:
        sys.exit("\n".join(wrong))


if __name__ == "__main__":
    main()
