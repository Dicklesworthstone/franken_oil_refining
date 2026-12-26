#!/usr/bin/env python3
"""Fit the amine equilibrium law, solve an absorber and two regenerators with SciPy, write tests/fixtures/plant/amine_reference.tsv.

    python3 scripts/plant/amine_reference.py [--check]

The constants are fitted on the points marked `fit` in amine_solubility.tsv and printed.
`crates/forl-unitops/src/amine/equilibrium.rs` holds them as printed here. The columns are a second implementation of
`stripper.rs` and `contactor.rs`: every equation of every stage goes into one system for a general root finder, where the Rust
code sweeps. Water is IAPWS SR1-86(1992), typed in again. `--check` compares with the file.
"""
import csv
import math
import sys
from pathlib import Path

import numpy as np
from scipy.optimize import least_squares, root
from gaps import greatest

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
R, WATER, DENSITY = 8.314462618, 0.018015, 1030.0
MOLAR = {"DEA": 0.10514, "MDEA": 0.11916}
TINY = 1e-300


def table(name):
    with open(PLANT / name, encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


FIGURES = {(f["case"], f["quantity"]): float(f["printed"]) for f in table("figures.tsv") if f["case"].startswith(("amine-chemistry", "amine-solution"))}


def henry(gas, scale):
    return FIGURES["amine-chemistry/henry", gas] * scale, FIGURES["amine-chemistry/henry", gas + "_temperature"]


H2S, CO2 = henry("h2s", 1e-3), henry("co2", 1e-4)
ACID = [[FIGURES[f"amine-chemistry/{name}", f"log_k_{i}"] for i in range(1, 6 if name != "hydrogen_sulfide" else 4)] for name in ("bicarbonate", "carbonic_acid", "hydrogen_sulfide")]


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


def acid_ratio(t):
    """ln of the first dissociation constant of CO2 over that of H2S, and its slope with 1/T."""
    full = [c + [0.0] * (5 - len(c)) for c in ACID]
    ln = [math.log(10) * (c[0] + c[1] * t + c[2] / t + c[3] * np.log10(t) + c[4] / t**2) for c in full]
    slope = [math.log(10) * (-c[1] * t**2 + c[2] + 2 * c[4] / t) - c[3] * t for c in full]
    return ln[0] - ln[1] + ln[2], slope[0] - slope[1] + slope[2]


def equilibrium(law, t, w, s, c, bound=0.0):
    """Pressures of H2S and CO2 in Pa, free amine in mol/m3, heat in J/mol amine. Bisection throughout."""
    amine, k = law
    t, w, s, c = np.broadcast_arrays(*(np.asarray(v, float) for v in (t, w, s, c)))
    total = w * DENSITY / MOLAR[amine] / 1000
    u = 1 / t - 1 / 350
    if amine == "DEA":
        ln = (k[0] + k[1] * u, k[2] + k[3] * u, k[4] + k[5] * u)
        heats = (k[1], k[3], k[5])
    else:
        sulfide = k[0] + k[1] * u + k[2] * (s + c) + k[3] * (total - 3)
        ratio, slope = acid_ratio(t)
        ln = (sulfide, np.full(t.shape, -np.inf), sulfide + ratio + k[4])
        heats = (k[1], 0.0, k[1] + slope)
    ks, kc, kb = (np.exp(v) for v in ln)
    ns, nc = s * total, c * total

    def ions(free):
        qs, qc = ks * free, (kc * free + kb) * free
        low, high = np.zeros(t.shape), bound * total + ns + nc + TINY
        for _ in range(70):
            h = (low + high) / 2
            short = bound * total + ns * qs / (h + qs + TINY) + nc * qc / (h + qc + TINY) > h
            low, high = np.where(short, h, low), np.where(short, high, h)
        return (low + high) / 2, qs, qc

    low, high = np.zeros(t.shape), total.copy()
    for _ in range(60):
        free = (low + high) / 2
        h, qs, qc = ions(free)
        over = free + h + nc * kc * free**2 / (h + qc + TINY) > total
        low, high = np.where(over, low, free), np.where(over, free, high)
    h, qs, qc = ions(free)
    made = (ns * qs / (h + qs + TINY), nc * kc * free**2 / (h + qc + TINY), nc * kb * free / (h + qc + TINY))
    heat = R * (sum(m * q for m, q in zip(made, heats)) / total + s * H2S[1] + c * CO2[1])

    def pressure(n, q, law_of_henry):
        return 1000 * n * h / (h + q + TINY) / (law_of_henry[0] * np.exp(law_of_henry[1] * (1 / t - 1 / 298.15)))

    return pressure(ns, qs, H2S), pressure(nc, qc, CO2), 1000 * free, heat


# Heat given off by the first carbon dioxide in DEA: temperature, amine mass fraction, kJ/mol by calorimeter.
HEATS = [(t, w, FIGURES["amine-solution/dea-little-co2", f"heat_of_co2_{100 * w:.0f}wt_{t}_K"]) for t in (322.5, 372.9) for w in (0.15, 0.30)]


def heat_miss(law):
    return np.array([float(equilibrium(law, t, w, 0, 0.1)[3]) / 100 - measured for t, w, measured in HEATS])


def points(role, amine, gas=None):
    out = []
    for p in table("amine_solubility.tsv"):
        if (p["role"], p["amine"]) != (role, amine) or (gas and p[gas] == "-"):
            continue
        read = {q: 0.0 if p[q] == "-" else float(p[q]) for q in ("temperature_k", "strength", "h2s", "co2", "h2s_pressure", "co2_pressure")}
        t, s, c = read["temperature_k"], read["h2s"], read["co2"]
        if p["strength_unit"] == "mol/kg water":
            w = 1 / (1 + 1 / (read["strength"] * MOLAR[amine]))
        else:
            w = read["strength"] * {"mol/l": 1000 * MOLAR[amine] / DENSITY, "wt%": 0.01, "mass fraction": 1}[p["strength_unit"]]
        if p["loading_unit"] == "mole fraction":  # of the gas in the liquid
            per = (w / MOLAR[amine]) / (w / MOLAR[amine] + (1 - w) / WATER)
            s, c = s / (1 - s) / per, c / (1 - c) / per
        elif p["loading_unit"] == "mass fraction":  # of the carbon dioxide in the liquid
            c = c / (1 - c) / 0.04401 / (w / MOLAR[amine])
        scale = 1e5 if p["pressure_unit"] == "bar" else 1e3
        ps, pc = read["h2s_pressure"] * scale, read["co2_pressure"] * scale
        if p["pressure_unit"] == "kPa total":
            pc -= water(t)[0] * ((1 - w) / WATER) / ((1 - w) / WATER + w / MOLAR[amine])
        if s + c <= 0.8:
            out.append((t, w, s, c, ps, pc))
    return np.array(out).T


def miss(law, data):
    """ln(model / measured) for each pressure that was measured."""
    t, w, s, c, ps, pc = data
    a, b, _, _ = equilibrium(law, t, w, s, c)
    return np.log(a[ps > 0] / ps[ps > 0]), np.log(b[pc > 0] / pc[pc > 0])


def fit():
    def best(law_of, start, data, scale, low, high, heats=lambda law: []):
        def misses(k):
            return np.concatenate([*miss(law_of(k), data), heats(law_of(k))])

        found = least_squares(misses, start, x_scale=scale, loss="soft_l1", bounds=(low, high))
        return [float(v) for v in found.x]

    # Carbon dioxide over DEA comes from two temperatures only, which left its heat 20 to 35 kJ/mol wrong. Four calorimeter readings
    # therefore join the fit; a miss of 2 kJ/mol weighs as much as a pressure that is wrong by a factor of e.
    k = best(lambda k: ("DEA", k), (3.6, 3300, 4, 7000, 4.5, 4000), points("fit", "DEA"), (1, 1000) * 3, (0, 0) * 3, (9, 16000) * 3, lambda law: heat_miss(law) / 2)
    m = best(lambda k: ("MDEA", (*k, -1)), (3, 3000, 1, 0), points("fit", "MDEA", "h2s"), (1, 1000, 1, 1), (0, 0, -4, -1), (9, 16000, 4, 1))
    m = [round(v, d) for v, d in zip(m, (4, 1, 4, 4))]
    f = best(lambda f: ("MDEA", (*m, f[0])), (-1,), points("fit", "MDEA", "co2"), 1, -5, 5)
    return {"DEA": ("DEA", tuple(round(v, d) for v, d in zip(k, (4, 1) * 3))), "MDEA": ("MDEA", (*m, round(f[0], 3)))}


def solution(amine, w, t):
    """Sensible enthalpy of the unloaded solution, J/kg."""
    c, rise = {"DEA": (269.0, 1.06), "MDEA": (279.0, 1.16)}[amine]
    return (1 - w) * water(t)[1] + w / MOLAR[amine] * (c + rise / 2 * (t - 303.2)) * (t - 303.2)


def stripper(law, w, bound, rich_s, rich_c, feed_k, heat, stages, efficiency, bottom, top, condenser, guess):
    """All balances of all stages at once: lean loadings, reflux in kg/kg, top and reboiler temperature."""
    amine = law[0]
    n, na, nw = stages + 1, w / MOLAR[amine], (1 - w) / WATER
    pressure = np.linspace(bottom, top, n)
    feed = solution(amine, w, feed_k) - na * equilibrium(law, feed_k, w, rich_s, rich_c, bound)[3]

    def equations(x, full=False):
        t, s, c, steam = x[:n] * 100, np.exp(x[n : 2 * n]), np.exp(x[2 * n : 3 * n]), np.exp(x[3 * n :])
        reflux = np.r_[0, steam[:-1]]
        ps, pc, _, held = equilibrium(law, t, w / (1 + reflux * WATER), s, c, bound)
        psat, liquid, vapor = water(t)
        of_water = psat * (nw + reflux) / (nw + reflux + na)
        up_s, ideal = steam * ps / of_water / na, steam * pc / of_water / na
        up_c = ideal.copy()
        for i in range(1, n):
            up_c[i] = up_c[i - 1] + efficiency * (ideal[i] - up_c[i - 1])
        enthalpy = solution(amine, w, t) - na * held
        fall = np.r_[liquid[1:], water(condenser)[1]] * WATER
        out = np.r_[
            (of_water + ps + pc) / pressure - 1,
            np.log((s[0] + up_s) / np.r_[s[1:], rich_s]),
            np.log((c[0] + up_c) / np.r_[c[1:], rich_c]),
            (heat + np.r_[enthalpy[1:], feed] - enthalpy[0]) / (steam * (vapor * WATER - fall)) - 1,
        ]
        return (s[0], c[0], steam[-1] * WATER, t[-1], t[0]) if full else out

    lean_s, lean_c, reflux = guess
    up = np.linspace(0, 1, n)
    start = np.r_[np.linspace(3.98, 3.86, n), np.log(lean_s) + up * np.log(0.95 * rich_s / lean_s), np.log(lean_c) + up * np.log(0.95 * rich_c / lean_c), np.log(reflux / WATER * (1.3 - 0.3 * up))]
    found = root(equations, start, method="hybr", options={"xtol": 1e-12, "maxfev": 40000})
    assert np.abs(found.fun).max() < 1e-8, found.message
    return equations(found.x, True)


def absorber(law, w, bound, lean_s, lean_c, lean_k, kg_s, rate, mol_s, sour_s, sour_c, gas_k, pascal, gas_cp, shares, volumes, guess):
    """Mole fractions of H2S and CO2 in the treated gas, rich loadings, temperatures of treated gas and rich solvent."""
    amine, n = law[0], len(shares)
    shares, volumes = np.asarray(shares), np.asarray(volumes)
    passing, na = np.cumsum(shares) * kg_s, w / MOLAR[amine]
    inert = 1 - sour_s - sour_c
    carrier, entering_s, entering_c = mol_s * inert, sour_s / inert, sour_c / inert
    lean_state = solution(amine, w, lean_k) - na * equilibrium(law, lean_k, w, lean_s, lean_c, bound)[3]

    def gained(v, start):
        return v * passing - np.r_[0, v[:-1] * passing[:-1]] - shares * kg_s * start

    def equations(x, full=False):
        t = x[:n] * 100
        s, c, ys, yc = (np.exp(x[i * n : (i + 1) * n]) for i in range(1, 5))
        ps, pc, free, held = equilibrium(law, t, w, s, c, bound)
        ideal = pascal / (1 + ys + yc)
        taken = rate * free * volumes * CO2[0] * np.exp(CO2[1] * (1 / t - 1 / 298.15)) * (yc * ideal - pc)
        warmed = gained(solution(amine, w, t) - na * held, lean_state) - mol_s * gas_cp * (np.r_[t[1:], gas_k] - t)
        out = np.r_[
            np.log(ps / (ys * ideal)),
            (carrier * (np.r_[ys[1:], entering_s] - ys) - na * gained(s, lean_s)) / (carrier * entering_s),
            (carrier * (np.r_[yc[1:], entering_c] - yc) - taken) / (carrier * entering_c),
            (na * gained(c, lean_c) - taken) / (carrier * entering_c),
            warmed / (kg_s * 37000),
        ]
        whole = 1 + ys[0] + yc[0]
        return (ys[0] / whole, yc[0] / whole, s[-1], c[-1], t[0], t[-1]) if full else out

    out_s, out_c, rich_s, rich_c = guess
    down = np.linspace(0, 1, n)
    start = np.r_[np.full(n, 3.02), np.log(3 * lean_s) + down * np.log(rich_s / (3 * lean_s)), np.log(0.2 * rich_c) + down * np.log(5),
                  np.log(out_s) + down * np.log(0.5 * entering_s / out_s), np.log(out_c) + down * np.log(0.95 * entering_c / out_c)]
    found = least_squares(equations, start, xtol=1e-15, ftol=1e-15, gtol=1e-15, max_nfev=400)
    assert np.abs(found.fun).max() < 1e-8, (np.abs(found.fun).max(), found.message)
    return equations(found.x, True)


STATES = (
    # temperature, amine mass fraction, bound acid, loadings of H2S and CO2
    ("DEA", (310.0, 0.25, 0.0, 0.05, 0.2)), ("DEA", (397.0, 0.33, 0.01, 0.001, 0.012)), ("DEA", (373.15, 0.5, 0.0, 0.4, 0.3)), ("DEA", (350.0, 0.3, 0.02, 0.1, 0.0)),
    ("MDEA", (303.0, 0.34, 0.0, 0.05, 0.2)), ("MDEA", (389.0, 0.36, 0.02, 0.001, 1e-6)), ("MDEA", (330.0, 0.48, 0.0, 0.5, 0.2)),
)
STRIPPER = ("amine", "bound_acid", "rich_h2s", "rich_co2", "feed_k", "heat", "stages", "co2_efficiency", "reboiler_pa", "top_pa", "condenser_k")
STRIPPERS = (
    ("DEA", (0.33, 0.004, 0.02, 0.24, 373.0, 280e3, 8, 0.5, 2.25e5, 1.95e5, 318.0), (0.001, 0.012, 0.04)),
    ("MDEA", (0.34, 0.015, 0.05, 0.18, 369.0, 390e3, 6, 1.0, 1.6e5, 1.4e5, 304.0), (0.001, 1e-5, 0.09)),
)
ABSORBER = ("amine", "bound_acid", "lean_h2s", "lean_co2", "lean_k", "solvent_kg_s", "rate", "gas_mol_s", "gas_h2s", "gas_co2", "gas_k", "pressure_pa", "gas_heat_capacity")
ABSORBED = (0.34, 0.015, 0.0015, 1e-5, 298.0, 4.6, 2.2e-4, 200.0, 0.0035, 0.03, 289.0, 2.8e6, 36.0)
SHARES, VOLUMES = (0.4, 0.0, 0.6, 0.0, 0.0), (0.012, 0.012, 0.013, 0.013, 0.013)


def main():
    laws = fit()
    for amine, law in laws.items():
        print(amine, *law[1])
        for role in ("fit", "check"):
            a, b = miss(law, points(role, amine))
            print(f"  {role}: H2S {len(a)} points, mean |ln| {np.abs(a).mean():.2f}; CO2 {len(b)} points, mean {b.mean():+.2f}, mean |ln| {np.abs(b).mean():.2f}")
    print("DEA, heat of absorption minus the calorimeter's, kJ/mol:", *(f"{m:+.1f}" for m in heat_miss(laws["DEA"])))
    rows = []

    def add(case, names, values):
        rows.extend((case, name, f"{float(value):.9g}") for name, value in zip(names, values, strict=True))

    for i, (amine, (t, w, bound, s, c)) in enumerate(STATES, 1):
        names = ("temperature_k", "amine", "bound_acid", "h2s", "co2", "h2s_pa", "co2_pa", "free_amine", "heat")
        add(f"law/{amine}-{i}", names, (t, w, bound, s, c, *equilibrium(laws[amine], t, w, s, c, bound)))
    for amine, given, guess in STRIPPERS:
        add(f"stripper/{amine}", STRIPPER + ("lean_h2s", "lean_co2", "reflux", "top_k", "reboiler_k"), (*given, *stripper(laws[amine], *given, guess)))
    found = absorber(laws["MDEA"], *ABSORBED, SHARES, VOLUMES, (3e-6, 0.02, 0.055, 0.17))
    stages = tuple(f"{what}_{i}" for what in ("share", "liquid") for i in range(1, 6))
    add("absorber/MDEA", ABSORBER + stages + ("treated_h2s", "treated_co2", "rich_h2s", "rich_co2", "gas_out_k", "rich_k"), (*ABSORBED, *SHARES, *VOLUMES, *found))

    path = PLANT / "amine_reference.tsv"
    if "--check" not in sys.argv:
        path.write_text("case\tquantity\tvalue\n" + "".join("\t".join(r) + "\n" for r in rows))
        return 0
    kept = {(r["case"], r["quantity"]): float(r["value"]) for r in table(path.name)}
    worst = greatest(abs(float(v) - kept.get((c, q), math.inf)) / max(abs(float(v)), 1e-12) for c, q, v in rows)
    print(f"largest relative difference from the file: {worst:.1e}")
    return int(worst > 1e-5 or len(kept) != len(rows))


if __name__ == "__main__":
    sys.exit(main())
