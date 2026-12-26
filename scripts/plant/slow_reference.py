#!/usr/bin/env python3
"""Solve the three slow states with SciPy and write tests/fixtures/plant/slow_reference.tsv.

    python3 scripts/plant/slow_reference.py [--check]

A second implementation of `crates/forl-unitops/src/{fouling/preheat,coker/wall,hydrotreater/catalyst}.rs` in runs that a plant recorded.
- Two fouling exchangers: the Rust code takes daily steps and iterates on the outlets. Here an adaptive integrator carries the deposit, and
  the duty is the root of duty = U A (logarithmic mean temperature difference).
- The wall of a coke drum: the Rust code takes implicit steps. Here the wall's equations are solved exactly in time by their eigenvectors.
- A hydrotreater's temperature: the Rust code projects the ageing and searches for the temperature. Here both have a closed form.
The constants that a plant has to set are found here, by least squares, and stand in the table; the Rust tests take them from it.
`--check` compares with the file.
"""
import csv
import math
import sys
from pathlib import Path

import numpy as np
from scipy.integrate import solve_ivp
from scipy.optimize import brentq, least_squares, minimize_scalar
from gaps import greatest

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
R, DAY = 8.314462618, 86400.0


def table(name):
    with open(PLANT / name, encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter="\t"))


# ---- Crude preheat. Tubes and clean coefficient: Diaz-Bejarano et al. 2017, table 3.
INNER, OUTER, PER_PASS, CLEAN, SPEED = 0.01986, 0.0254, 880 / 4, 436.0, 2.0
CRUDE, RESIDUE = 141.5 / (131.5 + 35.0), 141.5 / (131.5 + 18.4)
VISCOSITY = 0.7e-6  # m2/s, hot: not printed, assumed. From 0.4 to 1.2 the two judged periods miss by 0.79 to 1.00 and 0.57 to 0.61
WATER = 999.016  # kg/m3 at 60 F


def heat(gravity, c):
    """Enthalpy above 0 °C in J/kg: the integral of NBS Miscellaneous Publication 97, eq. 5."""
    return 4186.8 / math.sqrt(gravity) * ((0.388 + 0.00045 * 32) * c + 0.00045 * 0.9 * c * c)


def windows(period):
    rows = [r for r in table("preheat_fouling.tsv") if r["period"] == period]
    start = int(rows[0]["first_day"])
    out = []
    for r in rows:
        v = {k: float(r[k]) for k in r if k != "period"}
        v["residue"] = v["residue_m3_h"] * WATER * RESIDUE / 3600
        v["crude"] = v["crude_m3_h"] * WATER * CRUDE / 3600
        out.append((v["from_day"] - start, v))
    return out


def exchange(v, ua):
    hot_in, cold_in = v["residue_in_c"], v["crude_in_c"]
    top_hot, top_cold = heat(RESIDUE, hot_in), heat(CRUDE, cold_in)

    def outlets(duty):
        hot = brentq(lambda c: heat(RESIDUE, c) - top_hot + duty / v["residue"], -100, hot_in + 1e-9, xtol=1e-12)
        cold = brentq(lambda c: heat(CRUDE, c) - top_cold - duty / v["crude"], cold_in - 1e-9, 900, xtol=1e-12)
        return hot, cold

    def miss(duty):
        hot, cold = outlets(duty)
        a, b = hot_in - cold, hot - cold_in
        mean = (a - b) / math.log(a / b) if abs(a - b) > 1e-9 else a
        return duty - ua * mean

    most = min(v["residue"] * (top_hot - heat(RESIDUE, cold_in)), v["crude"] * (heat(CRUDE, hot_in) - top_cold))
    duty = brentq(miss, 0, most * (1 - 1e-12), xtol=1e-6, rtol=1e-14)
    return (duty, *outlets(duty))


def deposit_rate(v, area, r, alpha, density):
    duty, _, cold = exchange(v, area / (1 / CLEAN + r))
    c = (v["crude_in_c"] + cold) / 2
    speed = v["crude"] / density / (PER_PASS * math.pi / 4 * INNER**2)
    k = 0.813 / CRUDE * (1 - 0.0003 * 1.8 * c) * 0.1442279
    cp = 4186.8 / math.sqrt(CRUDE) * (0.388 + 0.00045 * (1.8 * c + 32))
    re, pr = speed * INNER / VISCOSITY, cp * density * VISCOSITY / k
    f = (0.79 * math.log(re) - 1.64) ** -2
    film = f / 8 * (re - 1000) * pr / (1 + 12.7 * math.sqrt(f / 8) * (pr ** (2 / 3) - 1)) * k / INNER
    kelvin = c + 273.15 + 0.55 * duty / area * OUTER / INNER / film
    return alpha * re**-0.66 * pr**-0.33 * math.exp(-48000 / R / kelvin) - 4.03e-11 * f / 8 * density * speed**2


def run(period, area, alpha, density, first, days):
    """The deposit (m2 K/W) on `days`, from the first reading. The inlets hold for 25 days each."""
    out, r, at = {}, first, 0.0
    held = windows(period)
    for n, (begin, v) in enumerate(held):
        end = held[n + 1][0] if n + 1 < len(held) else days[-1]
        end = min(end, days[-1])
        if end <= at:
            continue
        stops = sorted({d for d in days if at < d <= end} | {end})
        found = solve_ivp(lambda t, y: [DAY * deposit_rate(v, area, max(y[0], 0.0), alpha, density)], (at, end), [r], t_eval=stops, rtol=1e-9, atol=1e-13)
        out.update(zip(stops, found.y[0]))
        r, at = found.y[0][-1], end
    return out


def preheat():
    seen = {}
    for row in table("preheat_resistance.tsv"):
        seen.setdefault(row["period"], {})[int(row["days_after_start"])] = float(row["m2_k_kw"]) / 1e3
    first = windows("E05-P1")
    density = np.median([v["crude"] for _, v in first]) / (SPEED * PER_PASS * math.pi / 4 * INNER**2)
    areas = []
    for begin, v in first:
        r = np.interp(max(begin, 0) + 12.5, list(seen["E05-P1"]), list(seen["E05-P1"].values()))
        areas.append(brentq(lambda a: exchange(v, a / (1 / CLEAN + r))[2] - v["crude_out_c"], 50, 5000))
    area = float(np.median(areas))
    marks = [50, 100, 150, 200, 250, 300]

    def miss(logarithm):
        got = run("E05-P1", area, math.exp(logarithm), density, seen["E05-P1"][0], marks)
        return sum((got[d] - seen["E05-P1"][d]) ** 2 for d in marks) * 1e6

    alpha = math.exp(minimize_scalar(miss, bounds=(math.log(0.02), math.log(2.0)), method="bounded", options={"xatol": 1e-9}).x)
    rows = [("preheat", "set", "density_kg_m3", density), ("preheat", "set", "area_m2", area), ("preheat", "set", "alpha", alpha)]
    for period, plant in seen.items():
        days = [d for d in plant if d]
        got = run(period, area, alpha, density, plant[0], days)
        held = windows(period)
        for d in days:
            v = [v for begin, v in held if begin < d][-1]
            _, hot, cold = exchange(v, area / (1 / CLEAN + got[d]))
            rows += [(period, d, "m2_k_kw", got[d] * 1e3), (period, d, "crude_out_c", cold), (period, d, "residue_out_c", hot)]
    return rows


# ---- Coke drum: a steel wall, and coke that stands still behind it. Steel's figures are assumed; the fit takes up their error.
STEEL, STEEL_CELLS = (0.03175, 7850.0, 620.0, 36.0), 4
COKE_DEPTH, COKE_HEAT, COKE_CELLS = 1.2, 1.35e6, 120
AIR_K = 305.37


def cool(peak_k, effusivity, loss, hours):
    """The outer face's temperature so many hours after the coke stands still, all of it at the peak temperature."""
    k = (effusivity / COKE_HEAT) ** 2 * COKE_HEAT
    cells = [(COKE_DEPTH / COKE_CELLS * COKE_HEAT, COKE_DEPTH / COKE_CELLS / 2 / k)] * COKE_CELLS
    cells += [(STEEL[0] / STEEL_CELLS * STEEL[1] * STEEL[2], STEEL[0] / STEEL_CELLS / 2 / STEEL[3])] * STEEL_CELLS
    size = np.array([c for c, _ in cells])
    half = np.array([r for _, r in cells])
    link = 1 / (half[1:] + half[:-1])
    out = 1 / (half[-1] + 1 / loss)
    m = np.diag(np.append(link, out)) + np.diag(np.append(0.0, link)) - np.diag(link, 1) - np.diag(link, -1)
    scale = 1 / np.sqrt(size)
    rate, shape = np.linalg.eigh(m * np.outer(scale, scale))
    start = shape.T @ (np.full(len(size), peak_k - AIR_K) / scale)
    t = np.maximum(np.asarray(hours, float), 0.0) * 3600
    last = (shape[-1] * scale[-1]) @ (np.exp(-np.outer(rate, t)) * start[:, None])
    return AIR_K + last * out / loss


def drum():
    kelvin = lambda f: (f - 32) / 1.8 + 273.15
    fills = {}
    for row in table("coke_drum_wall.tsv"):
        fills.setdefault(int(row["fill"]), []).append((float(row["hours_after_start"]), kelvin(float(row["fahrenheit"]))))
    rows = []
    for fill, curve in fills.items():
        hour, seen = np.array(curve).T
        peak, late = seen.max(), hour >= 2.0
        found = least_squares(lambda q: cool(peak, math.exp(q[2]), math.exp(q[1]), hour[late] - q[0]) - seen[late], [2.0, math.log(6.0), math.log(600.0)],
                              bounds=([0, math.log(0.3), math.log(50)], [6, math.log(60), math.log(8000)]), xtol=1e-12, ftol=1e-12, gtol=1e-12)
        settled, loss, effusivity = found.x[0], math.exp(found.x[1]), math.exp(found.x[2])
        rows += [(f"fill-{fill}", "set", "settled_h", settled), (f"fill-{fill}", "set", "loss_w_m2_k", loss), (f"fill-{fill}", "set", "effusivity", effusivity)]
        for h, k in zip(range(2, 17), cool(peak, effusivity, loss, np.arange(2, 17) - settled)):
            rows.append((f"fill-{fill}", h, "outer_face_k", float(k)))
    return rows


# ---- Hydrotreater: Shokri's order and activation energy; a unit that makes 10 ppm at 640 K when its catalyst is new.
ORDER, ENERGY_K, FED, NEW_K = 1.4, 11144.4, 11000.0, 640.0
MONTH = 365.25 / 12


def creep():
    need = lambda left: (left ** (1 - ORDER) - FED ** (1 - ORDER)) / (ORDER - 1)
    kelvin = lambda days, rate, left: 1 / (1 / NEW_K - math.log(need(left) / need(10.0) * (1 + rate * 24 * days)) / ENERGY_K)
    # The first leg: 1.1 °F a month up to day 216.
    rise = 1.1 / 1.8 * 216 / MONTH
    rate = brentq(lambda k: kelvin(216, k, 10.0) - NEW_K - rise, 0, 1e-3, xtol=1e-18)
    rows = [("hydrotreater", "set", "ageing_per_hour", rate)]
    rows += [("hydrotreater", d, "wabt_k_10_ppm", kelvin(d, rate, 10.0)) for d in (0, 108, 216, 306)]
    rows += [("hydrotreater", d, "wabt_k_severe", kelvin(d, rate, 6.9)) for d in (216, 306)]
    return rows


def main():
    rows = preheat() + drum() + creep()
    path = PLANT / "slow_reference.tsv"
    if "--check" not in sys.argv[1:]:
        path.write_text("case\tat\tquantity\tvalue\n" + "".join(f"{a}\t{b}\t{c}\t{v:.10g}\n" for a, b, c, v in rows), encoding="utf-8")
        print(f"wrote {len(rows)} rows")
        return 0
    kept = table(path.name)
    if [(a, str(b), c) for a, b, c, _ in rows] != [(k["case"], k["at"], k["quantity"]) for k in kept]:
        print("other rows than in the file")
        return 1
    worst = greatest(abs(r[3] / float(k["value"]) - 1) for r, k in zip(rows, kept))
    print(f"{len(rows)} rows, largest difference {worst:.1e} of the value")
    return 1 if worst > 1e-4 else 0


if __name__ == "__main__":
    sys.exit(main())
