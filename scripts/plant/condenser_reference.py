#!/usr/bin/env python3
"""The second calculation of the steam condenser (RC-33.36). It gave the forecast that was posted before the answers were read. It writes nothing.

    python3 scripts/plant/condenser_reference.py [--check] [--score] [--after]

`--check` calculates every column of tests/fixtures/plant/condenser_forecast.tsv once more. `--score` compares that forecast and its rivals with the
measured points. `--after` shows what was tried once the answers were known. None of that is a forecast.

Water is IAPWS SR6-08(2011) here, at one atmosphere, and FrankenSim's IF97 at 5 bar in FORL (`crates/forl-thermo-bridge/src/tube.rs`). Steam at saturation is
IAPWS SR1-86(1992) in both. The laws for film, bundle and tube are the same ones, written twice. FrankenSim's own are a third.
"""
import csv
import sys
from pathlib import Path

import numpy as np
from scipy.optimize import least_squares, minimize_scalar

sys.path.insert(0, str(Path(__file__).resolve().parent))
from amine_reference import water as saturated

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
ZERO, G, R = 273.15, 9.80665, 8.314462618


def table(name):
    with open(PLANT / name, encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


FIGURES = {(f["case"], f["quantity"]): float(f["printed"].replace(",", "")) for f in table("figures.tsv") if f["case"].startswith(("condenser/", "air/nasa"))}
WATER = FIGURES["air/nasa", "water_molar_mass"] / 1000
SIZE = {quantity: value for (case, quantity), value in FIGURES.items() if case == "condenser/almeria"}
TUBES, PASSES, LENGTH = int(SIZE["tubes"]), int(SIZE["passes"]), SIZE["length"]
OUTER, INNER = SIZE["outer_diameter"] / 1000, (SIZE["outer_diameter"] - 2 * SIZE["wall"]) / 1000
METAL, FOULING = SIZE["conductivity"], SIZE["fouling"] * 1e-5
BUNDLE = FIGURES["condenser/bundle", "side_drainage"], FIGURES["condenser/bundle", "inundation"]
HANDBOOK = (FIGURES["condenser/handbook", "least"] + FIGURES["condenser/handbook", "most"]) / 2
ROW = TUBES / np.sqrt(4 * TUBES / np.pi)  # the mean of a round bundle on a square pitch
SURFACE = np.pi * OUTER * LENGTH * TUBES
CELLS = 10  # in each pass

# IAPWS SR6-08(2011), liquid water at 0.1 MPa: equations 2, 7 and 8, and the heat capacity of table 2.
RW, TR, TA, TB, P0 = 461.51805, 10.0, 593.0, 232.0, 1e5
V_A = ((None, 1.93763157e-2), (4, 6.74458446e3), (5, -2.22521604e5), (7, 1.00231247e8), (8, -1.63552118e9), (9, 8.32299658e9))
V_B = ((1, 5.78545292e-3), (2, -1.53195665e-2), (3, 3.11337859e-2), (4, -4.23546241e-2), (5, 3.38713507e-2), (6, -1.19946761e-2))
G_A = ((4, -1.661470539e5), (5, 2.708781640e6), (7, -1.557191544e8))
G_B = ((2, -8.237426256e-1), (3, 1.908956353), (4, -2.017597384), (5, 8.546361348e-1))
C3 = -8.983025854
MU = ((280.68, -1.9), (511.45, -7.7), (61.131, -19.6), (0.45903, -40.0))
LAMBDA = ((1.6630, -1.15), (-1.7781, -3.4), (1.1567, -6.0), (-0.432115, -7.6))


def density(t):
    a, b = TR / (TA - t), TR / (t - TB)
    v = V_A[0][1] + sum(c * a**n for n, c in V_A[1:]) + sum(c * b**m for m, c in V_B)
    return P0 / (RW * TR * v)


def heat_capacity(t):
    a, b, tau = TR / (TA - t), TR / (t - TB), t / TR
    return -RW * (C3 + tau * sum(n * (n + 1) * c * a ** (n + 2) for n, c in G_A) + tau * sum(m * (m + 1) * c * b ** (m + 2) for m, c in G_B))


def viscosity(t):
    return 1e-6 * sum(c * (t / 300) ** e for c, e in MU)


def conductivity(t):
    return sum(c * (t / 300) ** e for c, e in LAMBDA)


def inside(t, flow, tubes, entrance=False):
    """Gnielinski's law, W/(m²·K) of inner surface, and the Reynolds number. `flow` in kg/s for the whole pass."""
    re = 4 * flow / tubes / (np.pi * INNER * viscosity(t))
    pr = viscosity(t) * heat_capacity(t) / conductivity(t)
    f = (0.79 * np.log(re) - 1.64) ** -2
    nu = f / 8 * (re - 1000) * pr / (1 + 12.7 * np.sqrt(f / 8) * (pr ** (2 / 3) - 1))
    if entrance:
        nu *= 1 + (INNER / LENGTH) ** (2 / 3)
    return nu * conductivity(t) / INNER, re


def outside(steam, saturation, wall, factor):
    """Nusselt's film on one tube, lowered by the bundle's factor."""
    pressure, boiling, dry = saturation
    film = (steam + wall) / 2
    rho, vapor = density(film), pressure * WATER / (R * steam)
    raised = dry - boiling + 0.68 * heat_capacity(film) * (steam - wall)
    return factor * 0.729 * (G * rho * (rho - vapor) * conductivity(film) ** 3 * raised / (viscosity(film) * (steam - wall) * OUTER)) ** 0.25


def coefficient(steam, saturation, t, flow, tubes, factor, fouling, entrance):
    """From steam to water, W/(m²·K) of outer surface."""
    rest = OUTER * np.log(OUTER / INNER) / (2 * METAL) + (fouling + 1 / inside(t, flow, tubes, entrance)[0]) * OUTER / INNER
    wall = (steam + t) / 2
    for _ in range(14):  # each step cuts the error to less than a quarter, because the film's coefficient goes with the difference to the power -1/4
        wall = steam - (steam - t) / (1 + rest * outside(steam, saturation, wall, factor))
    return (wall - t) / rest / (steam - t)


def condenser(steam, cold, m3_h, tubes=TUBES / PASSES, factor=BUNDLE[0] + BUNDLE[1] * ROW**-0.25, fouling=FOULING, entrance=False):
    """The water's outlet temperature, K, and what it took up, W."""
    flow = m3_h / 3600 * density(cold)
    area = np.pi * OUTER * LENGTH * tubes / CELLS
    saturation = saturated(steam)
    t, heat = cold, 0.0
    for _ in range(PASSES * CELLS):
        out = t
        for _ in range(5):
            mean = (t + out) / 2
            cp = heat_capacity(mean)
            out = steam - (steam - t) * np.exp(-coefficient(steam, saturation, mean, flow, tubes, factor, fouling, entrance) * area / (flow * cp))
        heat = heat + flow * cp * (out - t)
        t = out
    return t, heat


def one_number(u, steam, cold, m3_h):
    """The outlet when one coefficient holds for the whole surface."""
    return steam - (steam - cold) * np.exp(-u * SURFACE / (m3_h / 3600 * density(cold) * heat_capacity(cold)))


def seen(steam, cold, warm, m3_h):
    """The coefficient that an outlet temperature means."""
    return -np.log((steam - warm) / (steam - cold)) * m3_h / 3600 * density(cold) * heat_capacity((cold + warm) / 2) / SURFACE


VARIANTS = {
    "no_bundle": {"factor": 1.0},
    "nusselt_bundle": {"factor": ROW**-0.25},
    "no_fouling": {"fouling": 0.0},
    "96_a_pass": {"tubes": float(TUBES)},
    "entrance": {"entrance": True},
}
RUNS, POSTED = table("condenser_runs.tsv"), table("condenser_forecast.tsv")
STEAM, FLOW, COLD, WARM, CONDENSED, DRAINED = (np.array([float(r[c]) for r in RUNS]) for c in ("Tv", "qc", "Tc_in", "Tc_out", "mv", "Tcond"))
STEAM_K, COLD_K = STEAM + ZERO, COLD + ZERO
CAMPAIGN = np.array([r["campaign"] for r in RUNS])
SETS = {
    "all": np.array([(r["campaign"], r["source_row"]) != ("CC-val", "15") for r in RUNS]),  # its inputs are those of row 7
}
SETS |= {c: SETS["all"] & (CAMPAIGN == c) for c in ("SC-cal", "SC-val", "CC-val")}
SETS["the last two"] = SETS["all"] & (CAMPAIGN != "SC-cal")
FIT = SETS["SC-cal"]


def column(name):
    return np.array([float(r[name]) for r in POSTED])


def rms(x):
    return float(np.sqrt(np.mean(np.square(x))))


def fitted():
    miss = lambda u: rms(one_number(u, STEAM_K[FIT], COLD_K[FIT], FLOW[FIT]) - ZERO - WARM[FIT])
    return minimize_scalar(miss, bounds=(100, 20000), method="bounded").x


def line(name, warm):
    print(f"{name:34}", *(f"{rms((warm - WARM)[k]):7.3f}" for k in SETS.values()), f"{np.mean((warm - WARM)[SETS['all']]):+8.3f}")


def check():
    warm, heat = condenser(STEAM_K, COLD_K, FLOW)
    _, boiling, dry = saturated(STEAM_K)
    again = {
        "steam_c": (STEAM, 3), "water_m3_h": (FLOW, 3), "cold_c": (COLD, 3), "warm_c": (warm - ZERO, 3), "heat_kw": (heat / 1000, 2),
        "steam_kg_h": (heat / (dry - boiling) * 3600, 1), "coefficient": (seen(STEAM_K, COLD_K, warm, FLOW), 0),
        "reynolds": (inside(COLD_K, FLOW * density(COLD_K) / 3600, TUBES / PASSES)[1], 0), "perfect": (STEAM, 3),
        "handbook": (one_number(HANDBOOK, STEAM_K, COLD_K, FLOW) - ZERO, 3),
    }
    again |= {name: (condenser(STEAM_K, COLD_K, FLOW, **options)[0] - ZERO, 3) for name, options in VARIANTS.items()}
    assert ["campaign", "source_row", *again] == list(POSTED[0])
    wrong = 0
    for name, (values, digits) in again.items():
        for run, value, was in zip(RUNS, values, column(name), strict=True):
            if not abs(value - was) <= 0.6 * 10**-digits:
                wrong += 1
                print(f"{run['campaign']} {run['source_row']} {name}: posted {was}, now {value}")
    print(f"{len(again) * len(RUNS)} numbers of the posted forecast calculated again, {wrong} differ")
    return wrong


def score():
    print("Miss of the water's outlet temperature, K, root mean square of", {name: int(k.sum()) for name, k in SETS.items()}, "points, and the mean of all")
    line("the law, nothing fitted", column("warm_c"))
    line("perfect", STEAM)
    line(f"handbook, {HANDBOOK:.0f} W/(m2 K)", column("handbook"))
    u = fitted()
    line(f"one number of SC-cal, {u:.0f}", one_number(u, STEAM_K, COLD_K, FLOW) - ZERO)
    for name in VARIANTS:
        line(name, column(name))
    everything = SETS["all"]
    plant, law = seen(STEAM_K, COLD_K, WARM + ZERO, FLOW)[everything], column("coefficient")[everything]
    print(f"coefficient, W/(m2 K): plant {plant.min():.0f} to {plant.max():.0f}, law {law.min():.0f} to {law.max():.0f}, plant over law {np.mean(plant / law):.2f}")
    _, boiling, dry = saturated(STEAM_K)
    took = FLOW / 3600 * density(COLD_K) * heat_capacity((COLD_K + WARM + ZERO) / 2) * (WARM - COLD)
    ratio = (CONDENSED / 3600 * (dry - boiling) / took)[everything]
    print(f"steam's heat over water's heat in the plant: {ratio.min():.3f} to {ratio.max():.3f}, mean {ratio.mean():.3f}")
    print(f"steam flow, law over plant: mean {np.mean((column('steam_kg_h') / CONDENSED)[everything]):.2f}")


def after():
    everything, colder = SETS["all"], STEAM - DRAINED
    lacks = 1 / seen(STEAM_K, COLD_K, WARM + ZERO, FLOW) - 1 / seen(STEAM_K, COLD_K, condenser(STEAM_K, COLD_K, FLOW)[0], FLOW)
    print(f"resistance that the law lacks, 1e-4 m2 K/W of outer surface: {1e4 * lacks[everything].min():.2f} to {1e4 * lacks[everything].max():.2f}")
    for low, high in ((0, 0.6), (0.6, 1.0), (1.0, 1.5), (1.5, 3.0)):
        k = everything & (colder >= low) & (colder < high)
        print(f"  condensate {low} to {high} K colder than the steam: {k.sum()} points, {1e4 * lacks[k].mean():.2f}, spread {1e4 * lacks[k].std():.2f}")
    line("fouling ten times the table's", condenser(STEAM_K, COLD_K, FLOW, fouling=10 * FOULING)[0] - ZERO)
    dirty = lambda x: (x[0] + (x[1] * colder if len(x) > 1 else 0.0)) * 1e-4
    for name, start in (("fouling", [3.0]), ("fouling and colder condensate", [2.0, 1.0])):
        miss = lambda x: (condenser(STEAM_K, COLD_K, FLOW, fouling=dirty(x) * np.ones(len(FLOW)))[0] - ZERO - WARM)[FIT]
        x = least_squares(miss, start).x
        line(name + " fitted " + " ".join(f"{v:.2f}" for v in x), condenser(STEAM_K, COLD_K, FLOW, fouling=dirty(x) * np.ones(len(FLOW)))[0] - ZERO)


if __name__ == "__main__":
    asked = sys.argv[1:] or ["--check", "--score", "--after"]
    failed = check() if "--check" in asked else 0
    if "--score" in asked:
        score()
    if "--after" in asked:
        after()
    sys.exit(1 if failed else 0)
