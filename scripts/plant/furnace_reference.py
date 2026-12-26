#!/usr/bin/env python3
"""Solve the reforming tubes with SciPy and write tests/fixtures/plant/furnace_reference.tsv.

    python3 scripts/plant/furnace_reference.py [--check]
    python3 scripts/plant/furnace_reference.py --records thermo.inp trans.inp gri30.yaml

This is a second implementation of `crates/forl-unitops/src/smr/{kinetics,pellet,tube}.rs` and of the properties in
`crates/forl-thermo-bridge/src/reforming.rs`. It finds the pellet's profile with an adaptive collocation method where the
Rust takes 60 fixed cells, and it integrates temperature as a differential equation with variable steps where the Rust
closes the heat balance at fixed ones. Its heats and equilibrium constants are NASA's nine-term records, where the Rust
takes FrankenSim's GRI-Mech polynomials. The plant's figures and the published constants come from figures.tsv.

One case, `tube-840-nasa`, replaces kinetic theory by NASA's fits of measured viscosity and conductivity. `--check`
compares with the file. `--records` copies the six gases out of CEA's two data files and Cantera's mechanism.
"""
import csv
import math
import re
import sys
from concurrent.futures import ProcessPoolExecutor
from multiprocessing import get_context
from pathlib import Path

import numpy as np
from scipy.integrate import solve_bvp, solve_ivp
from gaps import greatest

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
R, BOLTZMANN, AVOGADRO = 8.314462618, 1.380649e-23, 6.02214076e23
GASES = ["CH4", "CO", "CO2", "H2", "H2O", "N2"]
MASS = np.array([16.043, 28.010, 44.009, 2.016, 18.015, 28.014]) * 1e-3
CHANGES = np.array([[-1, 1, 0, 3, -1, 0], [0, -1, 1, 1, -1, 0]], float)


def write_records(thermo, trans, mechanism):
    lines = Path(thermo).read_text(encoding="utf-8", errors="replace").splitlines()
    rows = []
    for gas in GASES:
        start = next(i for i, line in enumerate(lines) if line[:16].strip() == gas)
        for block in range(start + 2, start + 8, 3):
            low, high = float(lines[block][:11]), float(lines[block][11:22])
            first, second = lines[block + 1], lines[block + 2]
            fields = [first[i : i + 16] for i in range(0, 80, 16)] + [second[0:16], second[16:32], second[48:64], second[64:80]]
            rows.append((gas, "heat", low, high, [float(f.replace("D", "e")) for f in fields]))
    current = []
    for line in Path(trans).read_text(encoding="utf-8", errors="replace").splitlines():
        if re.match(r"[A-Z]", line):
            current = line.split()
        found = re.match(r" ([VC])\s+([\d.]+)\s+([\d.]+)\s", line)
        if found and len(current) > 1 and current[0] in GASES and re.match(r"V\dC\d", current[1]) and float(found[2]) < 5000:
            values = [float(x.replace(" ", "")) for x in re.findall(r"[ -]\d\.\d+E[ +-]\d\d", " " + line[20:].rstrip())]
            rows.append((current[0], {"V": "viscosity", "C": "conductivity"}[found[1]], float(found[2]), float(found[3]), values))
    text = Path(mechanism).read_text(encoding="utf-8")
    for gas in GASES:
        entry = re.search(rf"^- name: {gas}\n(.*?)(?=^- name: |\Z)", text, re.S | re.M)[1]
        pick = lambda key: float(re.search(rf"\b{key}: ([\d.]+)", entry)[1])
        rows.append((gas, "collision", 0.0, 0.0, [pick("diameter"), pick("well-depth")]))
    rows.sort(key=lambda r: (GASES.index(r[0]), r[1], r[2]))
    out = ["gas\tproperty\tlow_k\thigh_k\tvalues"] + ["\t".join([g, p, f"{a:g}", f"{b:g}", " ".join(map(repr, v))]) for g, p, a, b, v in rows]
    (PLANT / "reforming_records.tsv").write_text("\n".join(out) + "\n")
    print(f"wrote {len(rows)} records")


def table(name):
    with open(PLANT / name, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


if "--records" in sys.argv[1:]:
    at = sys.argv.index("--records")
    write_records(*sys.argv[at + 1 : at + 4])
    sys.exit()

RECORDS = {}
for r in table("reforming_records.tsv"):
    RECORDS.setdefault((r["gas"], r["property"]), []).append((float(r["high_k"]), np.array([float(x) for x in r["values"].split()])))
FIGURES = {(r["case"], r["quantity"]): float(re.match(r"-?[\d.]+", r["printed"].replace(",", ""))[0]) for r in table("figures.tsv") if r["case"].startswith(("smr/petrokemija", "furnace/"))}
PLANT_AT = lambda q: FIGURES["smr/petrokemija", q]
XU = lambda q: FIGURES["furnace/xu-froment", q]


def record(gas, name, t):
    rows = RECORDS[gas, name]
    return next((v for high, v in rows if t <= high), rows[-1][1])


def heat(t):
    """Heat capacity, enthalpy and Gibbs energy of the six gases, J/(mol K) and J/mol."""
    out = np.empty((3, 6))
    for i, gas in enumerate(GASES):
        a = record(gas, "heat", t)
        c = np.dot(a[:7], [t**-2, 1 / t, 1, t, t**2, t**3, t**4])
        h = np.dot(a[:7], [-1 / t, math.log(t), t, t**2 / 2, t**3 / 3, t**4 / 4, t**5 / 5]) + a[7]
        s = np.dot(a[:7], [-(t**-2) / 2, -1 / t, math.log(t), t, t**2 / 2, t**3 / 3, t**4 / 4]) + a[8]
        out[:, i] = R * c, R * h, R * (h - t * s)
    return out


COLLISION = np.array([RECORDS[g, "collision"][0][1] for g in GASES])


def omega11(t):
    return 1.06036 * t**-0.15610 + 0.193 * np.exp(-0.47635 * t) + 1.03587 * np.exp(-1.52996 * t) + 1.76474 * np.exp(-3.89411 * t)


def omega22(t):
    return 1.16145 * t**-0.14874 + 0.52487 * np.exp(-0.7732 * t) + 2.16178 * np.exp(-2.43787 * t) - 6.435e-4 * t**0.14874 * np.sin(18.0323 * t**-0.7683 - 7.27371)


def pure(t, nasa):
    if nasa:
        fit = lambda g, p: np.exp(np.dot(record(g, p, t), [math.log(t), 1 / t, t**-2, 1]))
        return np.array([fit(g, "viscosity") for g in GASES]) * 1e-7, np.array([fit(g, "conductivity") for g in GASES]) * 1e-4
    size, depth = COLLISION.T
    viscosity = 5 / 16 * np.sqrt(MASS / AVOGADRO * BOLTZMANN * t / np.pi) / (size * 1e-10) ** 2 / omega22(t / depth)
    return viscosity, viscosity / MASS * (heat(t)[0] + 1.25 * R)


def mixture(y, t, nasa):
    viscosity, conductivity = pure(t, nasa)
    ratio = np.sqrt(viscosity[:, None] / viscosity) * (MASS / MASS[:, None]) ** 0.25
    phi = (1 + ratio) ** 2 / np.sqrt(8 * (1 + MASS[:, None] / MASS))
    return (y * viscosity / (phi @ y)).sum(), 0.5 * (y @ conductivity) + 0.5 / (y / conductivity).sum()


def diffusivity(y, t, bar):
    """Effective diffusivity in the pores, m2/s."""
    size, depth = COLLISION.T
    weight = 1 / (1 / MASS[:, None] + 1 / MASS) / AVOGADRO
    pair = 3 * BOLTZMANN * t * np.sqrt(2 * BOLTZMANN * t / (np.pi * weight)) / (16 * bar * 1e5 * ((size[:, None] + size) / 2 * 1e-10) ** 2 * omega11(t / np.sqrt(depth[:, None] * depth)))
    others = np.array([sum(y[j] / pair[i, j] for j in range(6) if j != i) for i in range(6)])
    knudsen = 4 / 3 * PLANT_AT("catalyst_pore_radius") * 1e-10 * np.sqrt(2 * R * t / (np.pi * MASS))
    return PLANT_AT("catalyst_porosity") / PLANT_AT("catalyst_tortuosity") / (others / (1 - y) + 1 / knudsen)


def law(t):
    """Rates of methane consumed and carbon dioxide made, mol/(kg s), as a function of partial pressures in bar."""
    k = [XU(q + "_factor") * scale * math.exp(-XU(q + "_energy") / (R * t)) for q, scale in (("reforming", 1e15), ("shift", 1e5), ("total_reforming", 1e14))]
    on = [XU(q + "_factor") * scale * math.exp(-XU(q + "_heat") / (R * t)) for q, scale in (("methane", 1e-4), ("monoxide", 1e-5), ("hydrogen", 1e-9), ("steam", 1e5))]
    first, shift = CHANGES @ heat(t)[2]
    equilibrium = [math.exp(-first / (R * t)) * 1.01325**2, math.exp(-shift / (R * t))]

    def made(p):
        ch4, co, co2, h2, h2o, _ = p
        covered = 1 + on[0] * ch4 + on[1] * co + on[2] * h2 + on[3] * h2o / h2
        r1 = k[0] / h2**2.5 * (ch4 * h2o - h2**3 * co / equilibrium[0]) / covered**2
        r2 = k[1] / h2 * (co * h2o - h2 * co2 / equilibrium[1]) / covered**2
        r3 = k[2] / h2**3.5 * (ch4 * h2o**2 - h2**4 * co2 / (equilibrium[0] * equilibrium[1])) / covered**2
        return np.array([r1 + r3, r2 + r3])

    return made


# The paper prints 0.001948 cm, a fiftieth of a millimeter. Its rings are 19 mm wide and 12 or 16 mm high. Without their holes
# their volume over surface would be 2.9 mm, so the number is read in meters.
DEPTH = PLANT_AT("catalyst_characteristic_length")
VOID = PLANT_AT("catalyst_porosity")
DENSITY = PLANT_AT("catalyst_bulk_density") / (1 - VOID)
LAST = {}


def pellet(y, t, bar):
    """Mean rates in the pellet, mol/(kg s), and the effectiveness for methane."""
    outside, inward, made = y * bar, diffusivity(y, t, bar), law(t)
    size = DENSITY * R * t / 1e5
    scale = inward[3] * bar / 3

    ends = lambda a, b: np.array([a[0], a[1], b[2], b[3]])
    # Without a neighbor to start from, let the catalyst wake up slowly.
    if "profile" not in LAST:
        mesh = np.linspace(0, 1, 60) ** 3
        LAST["profile"], stages = (mesh, np.zeros((4, mesh.size))), 10.0 ** np.arange(-6, 1)
    else:
        stages = [1.0]
    for activity in stages:

        def slopes(_, u):
            p = outside[:, None] + (CHANGES.T @ u[:2]) * scale / inward[:, None]
            p[3] = np.maximum(p[3], outside[3] / 10)
            return np.vstack([u[2:], -made(p) * activity * size * DEPTH**2 / scale])

        found = solve_bvp(slopes, ends, *LAST["profile"], tol=1e-6, max_nodes=20000)
        if found.status:
            raise RuntimeError(f"{t:.1f} K, {bar:.2f} bar, activity {activity}: {found.message}")
        # The solver only ever adds points. Keep a neighbor's mesh from growing without end.
        thin = max(1, len(found.x) // 100)
        keep = np.unique(np.append(np.arange(0, len(found.x), thin), len(found.x) - 1))
        LAST["profile"] = (found.x[keep], found.y[:, keep])
    mean = found.y[2:, 0] * scale / DEPTH**2 / size
    return mean, mean[0] / made(outside)[0]


COUNT, LENGTH, INNER, OUTER = (PLANT_AT(q) for q in ("tubes", "tube_heated_length", "tube_inside_diameter", "tube_outside_diameter"))
METAL, RING = FIGURES["furnace/aguirre", "tube_metal_conductivity"], PLANT_AT("ring_outside_diameter") * 1e-3
AREA = COUNT * math.pi / 4 * INNER**2
SHARE = lambda q: PLANT_AT(q) / 100 * PLANT_AT("feed_flow")
INERT = SHARE("feed_nitrogen") + SHARE("feed_argon_helium")
METHANE = PLANT_AT("feed_flow") - SHARE("feed_hydrogen") - SHARE("feed_carbon_dioxide") - INERT
# mol/s
FEED = np.array([METHANE, 0, SHARE("feed_carbon_dioxide"), SHARE("feed_hydrogen"), METHANE * PLANT_AT("steam_to_carbon"), INERT]) / 3.6


def tube(wall, nasa, depths):
    flux = FEED @ MASS / AREA
    size = 6 * DEPTH

    def slopes(_, u):
        flows, t, bar = FEED + CHANGES.T @ u[:2], u[2], u[3]
        y = flows / flows.sum()
        viscosity, conductivity = mixture(y, t, nasa)
        capacity, enthalpy, _ = heat(t)
        film = 0.813 * conductivity / INNER * math.exp(-6 * RING / INNER) * (RING * flux / viscosity) ** 0.9
        overall = 1 / (1 / film + INNER / 2 / METAL * math.log(OUTER / INNER))
        made = pellet(y, t, bar)[0] * AREA * (1 - VOID) * DENSITY
        taken = overall * (wall - t) * math.pi * INNER * COUNT
        density = bar * 1e5 * (y @ MASS) / (R * t)
        falls = (1 - VOID) / VOID**3 * flux / density / size * (150 * (1 - VOID) * viscosity / size + 1.75 * flux)
        return [*made, (taken - made @ (CHANGES @ enthalpy)) / (flows @ capacity), -falls / 1e5]

    start = [0, 0, PLANT_AT("inlet_temperature"), PLANT_AT("inlet_pressure")]
    LAST.clear()
    found = solve_ivp(slopes, (0, LENGTH), start, method="LSODA", rtol=1e-6, atol=[1e-4, 1e-4, 1e-4, 1e-6], t_eval=depths)
    if not found.success:
        raise RuntimeError(found.message)
    fed = FEED @ heat(start[2])[1]
    for depth, u in zip(found.t, found.y.T):
        flows = FEED + CHANGES.T @ u[:2]
        yield depth, [u[2], u[3], (flows @ heat(u[2])[1] - fed) / 1e6, *(flows[:5] * 3.6)]


def solve(case):
    name, wall, nasa = case
    return [(name, f"{depth:g}", q, v) for depth, values in tube(wall, nasa, [1.0, 5.0, 10.0]) for q, v in zip(("kelvin", "bar", "megawatt", *GASES[:5]), values)]


rows = []
GAS = np.array([0.12, 0.04, 0.055, 0.20, 0.58, 0.005])
for t in (850, 950, 1050):
    LAST.clear()
    mean, share = pellet(GAS / GAS.sum(), float(t), 29.5)
    rows += [(f"pellet-{t}", 0, q, v) for q, v in zip(("methane_consumed", "dioxide_made", "effectiveness"), (*mean, share))]
CASES = [("tube-840", 1113.15, False), ("tube-820", 1093.15, False), ("tube-840-nasa", 1113.15, True)]
with ProcessPoolExecutor(3, mp_context=get_context("fork")) as pool:
    for found in pool.map(solve, CASES):
        rows += found

path = PLANT / "furnace_reference.tsv"
if "--check" in sys.argv[1:]:
    kept = table(path.name)
    if [(a, str(b), c) for a, b, c, _ in rows] != [(k["case"], k["depth_m"], k["quantity"]) for k in kept]:
        sys.exit("other rows than in the file")
    worst = greatest(abs(r[3] / float(k["value"]) - 1) for r, k in zip(rows, kept))
    print(f"{len(rows)} rows, largest difference {worst:.1e} of the value")
    sys.exit(1 if worst > 1e-4 else 0)
path.write_text("case\tdepth_m\tquantity\tvalue\n" + "".join(f"{a}\t{b}\t{c}\t{v:.8g}\n" for a, b, c, v in rows))
print(f"wrote {len(rows)} rows")
