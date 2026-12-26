#!/usr/bin/env python3
"""Solve the cracker's riser with SciPy and write tests/fixtures/plant/riser_reference.tsv.

    python3 scripts/plant/riser_reference.py [--check]

This is a second implementation of `crates/forl-unitops/src/fcc/riser.rs`. It integrates kilograms per second along metres of
pipe with an implicit variable-step method, where the Rust card takes 20 fixed steps in dimensionless form. Every constant
comes from figures.tsv. The two factors of the unit are inputs here; any values serve. `--check` compares with the file.
"""
import csv
import math
import sys
from pathlib import Path

from scipy.integrate import solve_ivp
from gaps import greatest

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
GAS_CONSTANT = 8.314462618
GRAVITY = 9.80665
REACTIONS = ("gas_oil_to_gasoline", "gas_oil_to_gas", "gas_oil_to_coke", "gasoline_to_gas", "gasoline_to_coke")
COLUMNS = ("point", "activity", "coke_factor", "unconverted", "gasoline", "gas", "coke", "outlet_k")
FACTORS = ((0.130, 2.17), (0.30, 1.0))

with open(PLANT / "figures.tsv") as f:
    FIGURES = {(r["case"], r["quantity"]): float(r["printed"].replace(",", "")) for r in csv.DictReader(f, delimiter="\t") if r["case"].startswith("cracker/")}


def outlet(point, activity, coke_factor):
    at = lambda q: FIGURES[f"cracker/ali-rohani-{point}", q]
    unit = lambda q: FIGURES["cracker/ali-rohani", q]
    slip = lambda q: FIGURES["cracker/slip", q]
    kinetic = lambda q: [FIGURES["cracker/han-chung", f"{r}_{q}"] for r in REACTIONS]
    oil = at("feed_flow")
    steam = oil * at("steam") / 100
    catalyst = oil * at("catalyst_to_oil")
    frequency, activation, heat = kinetic("frequency"), kinetic("activation"), kinetic("heat")
    gasoline, gas = unit("gasoline_molar_mass"), unit("gas_molar_mass")
    diameter = unit("riser_diameter")
    size, density = FIGURES["cracker/han-chung", "particle_diameter"], FIGURES["cracker/han-chung", "particle_density"]
    settling = GRAVITY * size**2 * density / (18 * unit("gas_viscosity") * 1e-5)
    # kW per kelvin of everything that moves up the riser.
    capacity = catalyst * unit("catalyst_heat_capacity") + steam * unit("steam_heat_capacity") + oil * unit("oil_vapor_heat_capacity")
    boil = unit("vaporization_temperature")
    brought = catalyst * unit("catalyst_heat_capacity") * at("catalyst_temperature") + steam * unit("steam_heat_capacity") * at("steam_temperature")
    to_vapor = oil * (unit("oil_liquid_heat_capacity") * (boil - at("feed_temperature")) + unit("vaporization_heat"))
    inlet_k = (brought - to_vapor + oil * unit("oil_vapor_heat_capacity") * boil) / capacity

    def per_metre(_, state):
        flow_oil, flow_gasoline, flow_gas, _, kelvin = state
        kmol = flow_oil / unit("gas_oil_molar_mass") + flow_gasoline / gasoline + flow_gas / gas + steam / unit("steam_molar_mass")
        gas_speed = 1000 * kmol * GAS_CONSTANT * kelvin / (at("inlet_pressure") * 1000) / (math.pi * diameter**2 / 4)
        froude = gas_speed / math.sqrt(GRAVITY * diameter)
        lag = 1 + slip("inverse_froude") / froude + slip("settling_factor") * (settling / math.sqrt(GRAVITY * diameter)) ** slip("settling_exponent")
        holdup = catalyst * lag / gas_speed  # kg of catalyst per metre
        k = [activity * a * math.exp(-e / (GAS_CONSTANT * kelvin)) for a, e in zip(frequency, activation)]
        k[2] *= coke_factor
        share, made = flow_oil / oil, flow_gasoline / oil
        rate = [holdup * k[0] * share**2, holdup * k[1] * share**2, holdup * k[2] * share**2, holdup * k[3] * made, holdup * k[4] * made]
        return [-rate[0] - rate[1] - rate[2], rate[0] - rate[3] - rate[4], rate[1] + rate[3], rate[2] + rate[4], -sum(r * h for r, h in zip(rate, heat)) / capacity]

    run = solve_ivp(per_metre, (0, unit("riser_height")), [oil, 0, 0, 0, inlet_k], method="Radau", rtol=1e-11, atol=1e-11)
    if not run.success:
        sys.exit(run.message)
    return [run.y[i, -1] / oil for i in range(4)] + [run.y[4, -1]]


rows = [(p, *f, *outlet(p, *f)) for f in FACTORS for p in (1, 2, 3, 4)]
path = PLANT / "riser_reference.tsv"
if "--check" in sys.argv[1:]:
    with open(path) as f:
        kept = [[float(v) for v in line.split("\t")] for line in f.read().splitlines()[1:]]
    worst = greatest(abs(a - b) for new, old in zip(rows, kept, strict=True) for a, b in zip(new, old, strict=True))
    print(f"{len(rows)} rows, largest difference {worst:.1e}")
    sys.exit(1 if worst > 1e-6 else 0)
path.write_text("\n".join(["\t".join(COLUMNS)] + ["\t".join([str(r[0]), *(f"{v:.9f}" for v in r[1:])]) for r in rows]) + "\n")
print(f"wrote {len(rows)} rows")
