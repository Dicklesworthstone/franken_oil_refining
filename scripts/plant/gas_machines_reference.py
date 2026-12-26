#!/usr/bin/env python3
"""The machines that move FORL's gas, calculated a second time without FORL (RC-33.74).

    python3 scripts/plant/gas_machines_reference.py --check [--table TABLE]   the judge's machines, as in tests/fixtures/plant/gas_machines_reference.tsv
    python3 scripts/plant/gas_machines_reference.py --day DAY                 the refinery's eight machines in every hour of a state file (.tsv or .tsv.gz)
    python3 scripts/plant/gas_machines_reference.py --write                   makes the table again

FORL looks for the temperature at which FrankenSim's gas has the entropy that it had before the machine, and follows a loss along the pressure in small steps.
This script never asks for an entropy. It takes dh = v dp / efficiency for both kinds of machine, puts a polynomial through 16 temperatures along the logarithm
of the pressure, and moves all of them until each has gained the heat that belongs to it. Peng and Robinson's equation is the one of gas_plant_reference.py.
Pressures and temperatures come from the figures' table and not from the state file, which gives the gas alone. Exits 1 if a number is too far away.
"""
import argparse
import csv
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import reformer_drum_reference as drums  # noqa: E402
import steam_turbine_reference as turbine  # noqa: E402
from gas_plant_reference import Blend  # noqa: E402
from own_gas_reference import read  # noqa: E402
from steam_turbine_reference import ZERO, said  # noqa: E402

PATH = Path(__file__).resolve().parents[2] / "tests/fixtures/plant/gas_machines_reference.tsv"
CLOSE, CLOSE_K = 1e-4, 0.01  # as the rule has it: of a number, and K
R = 8.31446261815324
POUND, INCH, FOOT, GRAVITY = 0.45359237, 0.0254, 0.3048, 9.80665
PSI, HORSE = POUND * GRAVITY / INCH ** 2, 550 * FOOT * POUND * GRAVITY
AIR_PSI, AIR = 14.696, 101325.0
MMSCFD = AIR_PSI * PSI * FOOT ** 3 * 1e6 / 86400 / (R * (60 + 459.67) / 1.8)  # mol/s: a million cubic feet a day at 60 °F
MERCURY, AIR_INCHES = 3386.389, 29.921  # Pa in an inch of mercury at 0 °C, and the air's pressure in such inches
PISTONS, TURBO = said("compressor/doe-2015", "pistons_isentropic") / 100, said("compressor/us-10724793", "widely_available")
COLD, LEAN, HEADER, OUTDOORS = 311.0, 316.0, 2.8e6, 293.15  # FORL's own choices: behind coolers, behind the amine unit, the hydrogen header, the air
MIDDLE_PSIG = 256.5  # the chart over suction pressure has its middle point here

NODES, WEIGHTS = np.polynomial.legendre.leggauss(24)
PLACES = np.cos(np.pi * (2 * np.arange(16) + 1) / 32)[::-1]
ENDS = np.append(PLACES, 1.0)
GRID = (ENDS[:, None] + 1) / 2 * (NODES + 1) - 1
THROUGH = np.polynomial.chebyshev.chebvander(GRID.ravel(), 15) @ np.linalg.inv(np.polynomial.chebyshev.chebvander(PLACES, 15))
# The integral from -1 to each place, and to 1, of a polynomial that is known at all places.
UP_TO = np.einsum("ij,ijk->ik", (ENDS[:, None] + 1) / 2 * WEIGHTS, THROUGH.reshape(17, 24, 16))


def state(mix, x, t, p):
    """Heat in J/mol and volume in m3/mol of the vapor."""
    t, p = np.atleast_1d(t).astype(float), np.atleast_1d(p).astype(float)
    many = np.tile(x, (len(t), 1))
    return mix.phase(t, p, many, False)[1], mix.partials(t, p, many, False)[3] * R * t / p


def warm_to(mix, x, heat, p, t):
    """The temperatures at which the vapor holds this heat."""
    for _ in range(60):
        now = state(mix, x, t, p)[0]
        step = (heat - now) * 0.01 / (state(mix, x, t + 0.01, p)[0] - now)
        t = t + step
        if abs(step).max() < 1e-10:
            return t
    raise RuntimeError("no temperature")


def pushed(mix, x, t0, p0, p1, efficiency):
    """Temperature behind the machine, and the heat that each mole gains, J."""
    low, width = math.log(p0), math.log(p1 / p0)
    p, t = np.exp(low + width * (PLACES + 1) / 2), np.full(16, float(t0))
    h0 = state(mix, x, t0, p0)[0][0]
    for _ in range(200):
        gain = UP_TO @ (state(mix, x, t, p)[1] * p * width / 2) / efficiency
        t, was = warm_to(mix, x, h0 + gain[:-1], p, t), t
        if abs(t - was).max() < 1e-10:
            break
    else:
        raise RuntimeError("no state behind the machine")
    return warm_to(mix, x, h0 + gain[-1], p1, t[-1:])[0], gain[-1]


MOST = ((1450 + AIR_PSI) / (250 + AIR_PSI)) ** (1 / 3)  # the ratio of a step in the maker's machine, which none of FORL's may pass
assert (said("compressor/ogj-midwest", "suction_pressure"), said("compressor/ogj-midwest", "discharge_pressure")) == (250, 1450)


def machine(mix, x, mol_s, kelvin, ends, pistons, steps=None, dampers=0.0, drum=None, efficiency=None):
    """Each step of a machine: kg/s, K before and behind, W, W without losses, W to the cooler, kg/s to the drum."""
    ratio = ends[1] / ends[0]
    steps = steps or (max(1, math.ceil(math.log(ratio) / math.log(MOST) - 1e-9)) if pistons else 1)
    efficiency = efficiency or (PISTONS if pistons else TURBO)
    found, t0 = [], kelvin
    for i in range(steps):
        p0, p1 = ends[0] * ratio ** (i / steps) * (1 - dampers), ends[0] * ratio ** ((i + 1) / steps) / (1 - dampers)
        ideal_k, ideal = pushed(mix, x, t0, p0, p1, 1.0)
        if pistons:
            gain = ideal / efficiency
            t1 = warm_to(mix, x, state(mix, x, t0, p0)[0] + gain, p1, np.array([ideal_k]))[0]
        else:
            t1, gain = pushed(mix, x, t0, p0, p1, efficiency)
        kg_s, hot, before = mol_s * (x @ mix.kg_mol), state(mix, x, t1, p1)[0][0], t0
        if drum and i + 1 < steps:
            part, liquid, vapor = mix.flash(drum, p1, x)
            part, vapor = (part, vapor) if part < 1 else (1.0, x)
            cold = part * state(mix, vapor, drum, p1)[0][0]
            if part < 1:
                cold += (1 - part) * mix.phase(np.array([drum]), np.array([p1]), np.array([liquid]), True)[1][0]
            next_x, next_mol, t0 = vapor, mol_s * part, drum
        else:
            t0, next_x, next_mol = kelvin, x, mol_s
            cold = state(mix, x, kelvin, p1)[0][0]
        found.append({
            "mass_flow": kg_s, "temperature_before": before, "temperature_behind": t1, "power": mol_s * gain, "ideal_power": mol_s * ideal,
            "cooled": mol_s * (hot - cold), "drained": kg_s - next_mol * (next_x @ mix.kg_mol),
        })
        x, mol_s = next_x, next_mol
    return found


power = lambda steps: sum(step["power"] for step in steps)


# ---------------------------------------------------------------------------------------------------------------------------
# The judge's machines
# ---------------------------------------------------------------------------------------------------------------------------
def rows():
    h2, one, out = Blend(["hydrogen"]), np.array([1.0]), []
    made, more = "compressor/ogj-midwest", "compressor/ogj-options"
    absolute = lambda psig: (psig + AIR_PSI) * PSI
    drawn, given = said(made, "suction_pressure"), said(made, "discharge_pressure")
    share = lambda name: said(more, name) / 100
    options = {"ends": (absolute(share("suction_share") * drawn), absolute(share("discharge_share") * given)), "dampers": share("damper_loss"), "safe": 1 + share("margin")}

    def makers(flow, ends, dampers, safe=1.0, **other):
        return safe * power(machine(h2, one, flow * MMSCFD, COLD, ends, steps=3, dampers=dampers, **other))

    first = {"ends": (absolute(drawn), absolute(given)), "dampers": said(made, "damper_loss") / 100}
    flows = ["27.9", "29.4", "30.9", "31.4", "32.0", "39.6", "48.3", "58.0", "63.3"]
    for name, flow, how in [(made, said(made, "flow"), first), *((f"compressor/ogj-option-{f}", said(f"compressor/ogj-option-{f}", "flow"), options) for f in flows)]:
        out.append((name, "power", makers(flow, pistons=True, **how)))
        out.append((name, "power_of_the_rival", makers(flow, pistons=False, **how)))
    for i in (1, 2, 3):
        name = f"compressor/ogj-suction-{i}"
        ends = (absolute(said(name, "suction_pressure")), options["ends"][1])
        out.append((name, "power", makers(said(name, "flow"), pistons=True, **options | {"ends": ends})))
    for loss in ("0", "2.5", "5"):
        name = f"compressor/ogj-dampers-{loss}"
        ends = (absolute(MIDDLE_PSIG), options["ends"][1])
        out.append((name, "power", makers(said(name, "flow"), pistons=True, **options | {"ends": ends, "dampers": said(name, "loss") / 100})))

    gas = ["hydrogen", "methane", "ethane", "propane", "isobutane", "n-butane", "n-hexane", "nitrogen"]
    mix, x = Blend(gas), np.array([said("compressor/oklahoma-gas", name) for name in gas])
    fahrenheit = lambda t: (t + 459.67) / 1.8
    for hour in ("730", "1030"):
        case, steam = f"compressor/oklahoma-{hour}", f"turbine/oklahoma-{hour}"
        ends = [said(case, f"{end}_pressure") * PSI for end in ("suction", "discharge")]
        found = machine(mix, x / x.sum(), said(case, "flow") * MMSCFD, fahrenheit(said(case, "suction_temperature")), ends, pistons=False)[0]
        out += [(case, name, found[name]) for name in ("power", "ideal_power", "temperature_behind")]
        before = turbine.at((said(steam, "steam_pressure") + AIR_PSI) * PSI, fahrenheit(said(steam, "steam_temperature")))
        kg_s = said(steam, "steam") * 1000 * POUND / 3600
        behind = (AIR_INCHES - said(steam, "vacuum")) * MERCURY
        out.append((steam, "power", turbine.part("condensing", before, behind, kg_s, full=kg_s).watt))
        out.append((steam, "power_of_the_rival", turbine.part("condensing", before, behind, kg_s, full=kg_s, share=turbine.rival()).watt))

    plant = "gas-plant/sun-2023"
    gas = [q.removeprefix("rich_gas_") for (case, q) in turbine.SAID if case == plant and q.startswith("rich_gas_") and (case, q) in SHARES]
    mix, x = Blend(gas), np.array([said(plant, f"rich_gas_{name}") for name in gas])
    case, x = "compressor/sun-2023", x / x.sum()
    ends = [said(case, f"{end}_pressure") * 1e6 for end in ("suction", "discharge")]
    mol_s = said(case, "flow") / 3.6 / (x @ mix.kg_mol)
    for casings in (1, 2):
        found = machine(mix, x, mol_s, said(case, "suction_temperature") + ZERO, ends, pistons=False, steps=casings, drum=COLD)
        out += [(f"{case}/{casings}", "power", power(found)), (f"{case}/{casings}", "temperature_behind", found[-1]["temperature_behind"])]
    case = "turbine/sun-2023"
    before, kg_s = turbine.at(said(case, "steam_pressure") * 1e6, said(case, "steam_temperature") + ZERO), said(case, "steam") / 3600
    found = turbine.part("back", before, said(case, "pressure_behind") * 1e6, kg_s, full=kg_s)
    return [*out, (case, "power", found.watt), (case, "temperature_behind", found.behind.kelvin)]


with open(PATH.parent / "figures.tsv", encoding="utf-8", newline="") as _table:
    SHARES = {(r["case"], r["quantity"]) for r in csv.DictReader(_table, delimiter="\t", quoting=csv.QUOTE_NONE) if r["unit"] == "mol%"}


def check(path):
    with open(path, encoding="utf-8", newline="") as table:
        kept = {(r["machine"], r["quantity"]): float(r["value"]) for r in csv.DictReader(table, delimiter="\t")}
    now = {(m, q): v for m, q, v in rows()}
    far = [name for name in now.keys() | kept.keys() if name not in now or name not in kept or not abs(now[name] / kept[name] - 1) <= 1e-8]
    print(f"{len(now)} numbers, {len(far)} are not as in the table")
    for name in sorted(far)[:10]:
        print(" ".join(name), now.get(name), kept.get(name))
    return int(bool(far) or not kept)


# ---------------------------------------------------------------------------------------------------------------------------
# The machines of FORL's refinery
# ---------------------------------------------------------------------------------------------------------------------------
class Machines:
    """What each pushes, from which pressure to which."""

    def __init__(self):
        reformer = lambda step: said("reformer/pashikanti", f"{step}_pressure") * 1e3
        warm = lambda step: said("reformer/pashikanti", f"{step}_temperature") + ZERO
        bed = said("reformer/pashikanti", "pressure_1") * 1e3
        loop = said("hydrotreater/bandar-abbas", "pressure") * 1e6
        copied = said("compressor/oklahoma-730", "discharge_pressure") / said("compressor/oklahoma-730", "suction_pressure")
        kaduna = said("naphtha-treater/kaduna", "pressure") * GRAVITY * 1e4
        air = {"N2": {"nitrogen": 1.0}, "O2": {"oxygen": 1.0}}
        lumps = drums.Network().of
        plain = {"H2": "hydrogen", "CH4": "methane", "C2H6": "ethane", "C3H8": "propane", "C4H10": "n-butane", "C5H12": "n-pentane", "C6H14": "n-hexane", "H2S": "hydrogen sulfide"}
        cracked = ("propylene", "ethylene", "isobutane", "isobutene", "cis-2-butene", "trans-2-butene", "1-pentene")
        rich = {k: {v: 1.0} for k, v in plain.items()} | {k: {k: 1.0} for k in cracked}
        traces = {"CO": {"carbon monoxide": 1.0}, "CO2": {"carbon dioxide": 1.0}, "N2": {"nitrogen": 1.0}, "H2S": {"hydrogen sulfide": 1.0}}
        hydrogen = {k: lumps[k] for k in ("H2", "CH4", "C2H6", "C3H8", "C4H10")} | traces
        first, second, separator = reformer("first_recontactor"), reformer("second_recontactor"), reformer("separator")
        self.all = {
            "air-blower": (["feed.cracker-air"], air, OUTDOORS, (AIR, AIR + said("cracker/trecate", "flue_gas_pressure") * 1e5), False, {}),
            "rich-gas": (["CRACKER.0", "COKER.1"], rich, COLD, (said("compressor/sun-2023", "suction_pressure") * 1e6, said("gas-plant/sun-2023", "absorber_pressure") * 1e6), False, {"steps": 2, "drum": COLD}),
            "reformer-recycle": (["REFSPLIT.0"], lumps, warm("separator"), (separator, bed), False, {}),
            "net-gas-1": (["REFSPLIT.1"], lumps, warm("separator"), (separator, first), True, {}),
            "net-gas-2": (["RECONTACT1.1"], lumps, warm("first_recontactor"), (first, second), True, {}),
            "gas-oil-recycle": (["PURGE.0"], hydrogen, LEAN, (loop / copied, loop), False, {}),
            "gas-oil-hydrogen": (["HEADER.0"], hydrogen, COLD, (HEADER, loop), True, {}),
            "naphtha-hydrogen": (["HEADER.1"], hydrogen, COLD, (HEADER, kaduna), True, {}),
        }
        self.mixes = {name: Blend(sorted({s for of in one[1].values() for s in of})) for name, one in self.all.items()}

    def hour(self, day):
        """The rows of an hour, from the amounts of gas in it."""
        found, total = {}, 0.0
        for name, (streams, known, kelvin, ends, pistons, more) in self.all.items():
            mix, mol = self.mixes[name], {}
            for stream in streams:
                for (place, quantity), n in day.items():
                    if place == stream and quantity.startswith("amount.") and n:
                        for substance, share in known[quantity.removeprefix("amount.")].items():
                            mol[substance] = mol.get(substance, 0.0) + n * share / 3600
            flows = np.array([mol.get(substance, 0.0) for substance in mix.names])
            steps = machine(mix, flows / flows.sum(), flows.sum(), kelvin, ends, pistons, **more)
            for i, step in enumerate(steps, 1):
                found |= {(f"MACHINES/{name}.{i}", quantity): value for quantity, value in step.items()}
                if name == "air-blower":
                    del found[f"MACHINES/{name}.{i}", "cooled"]
                if not (more.get("drum") and i < len(steps)):
                    del found[f"MACHINES/{name}.{i}", "drained"]
            total += power(steps)
        return found | {("MACHINES", "power"): total, ("TURBINE", "power_left"): day["TURBINE", "power"] - total}


def whole_day(path):
    _, _, hours = read(path)
    machines, bad, count = Machines(), 0, 0
    worst = {"K": (0.0, None), "share": (0.0, None)}
    for i, day in enumerate(hours):
        found = machines.hour(day)
        theirs = {name for name in day if name[0].startswith("MACHINES") and (name[1] in ("power", "ideal_power", "mass_flow", "cooled", "drained") or name[1].startswith("temperature_be"))}
        missing = theirs ^ (found.keys() - {("TURBINE", "power_left")})
        assert not missing, sorted(missing)[:5]
        for name, mine in found.items():
            kind = "K" if name[1].startswith("temperature") else "share"
            # What is left of the turbine's power can be near nothing, and so can what falls into the drum.
            whole = {"power_left": ("TURBINE", "power"), "drained": (name[0], "mass_flow")}.get(name[1], name)
            size = 1.0 if kind == "K" else abs(day[whole])
            gap = abs(mine - day[name]) / size
            count += 1
            worst[kind] = max(worst[kind], (gap, (*name, i)), key=lambda one: one[0])
            if not gap <= (CLOSE_K if kind == "K" else CLOSE):  # so that no number at all fails too
                bad += 1
                if bad <= 12:
                    print(f"hour {i}: {' '.join(name)}: here {mine:.9g}, FORL {day[name]:.9g}")
    for kind, unit in (("share", " of a number"), ("K", " K")):
        gap, (place, quantity, hour) = worst[kind]
        print(f"at most {gap:.1e}{unit} (allowed {CLOSE if kind == 'share' else CLOSE_K}), at {place} {quantity} in hour {hour}")
    print(f"{len(hours)} hours, {count} numbers: second calculation {'holds' if not bad else f'fails in {bad} numbers'}")
    return int(bad > 0 or not hours)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--day", type=Path)
    parser.add_argument("--table", type=Path, default=PATH, help="another table to check")
    asked = parser.parse_args()
    if asked.day:
        return whole_day(asked.day)
    if not asked.write:
        return check(asked.table)
    lines = ["machine\tquantity\tvalue", *(f"{m}\t{q}\t{v:.12g}" for m, q, v in rows())]
    PATH.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(lines) - 1} numbers written")
    return 0


if __name__ == "__main__":
    sys.exit(main())
