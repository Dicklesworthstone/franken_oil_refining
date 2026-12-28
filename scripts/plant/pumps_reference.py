#!/usr/bin/env python3
"""The pumps that lift FORL's liquids, calculated a second time without FORL (RC-33.75).

    python3 scripts/plant/pumps_reference.py --check [--table TABLE]   the judges' pumps, as in tests/fixtures/plant/pumps_reference.tsv
    python3 scripts/plant/pumps_reference.py --day DAY                 the refinery's 22 pumps in every hour of a state file (.tsv or .tsv.gz)
    python3 scripts/plant/pumps_reference.py --write                   makes the table again

What differs from FORL's way:
- Every number of the two regulations, and every pressure, comes from the figures' table. FORL holds the regulations' numbers in its code.
- All speeds and stages are worked out at once, with the logarithms to base ten, and the best allowed pump is picked from the grid.
- The summit of the formula is the best of the whole curve over the flow, found by a search. FORL has its place from the slope.
- Water is IAPWS-IF97, written anew from `steam_if97.tsv`: its density, its heats and where it boils. FORL has FrankenSim's IF97, and asks IAPWS SR1-86(1992)
  where water boils. With the heats of SR1-86 the cooling water would differ by 1.6 in 10,000, more than the rule allows two calculations to be apart.
- An oil's volume is summed up from the state file: its cuts by the densities of the header, naphtha by its molecules.

What is the same: the laws themselves, and which unit's pressure stands at each end. How warm and how much the deaerator's water is stands in the day, and
`own_gas_reference.py` finds that a second time. So does `gas_machines_reference.py` with the work of the machines. Exits 1 if a number is too far away.
"""
import argparse
import csv
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from cracker_catalyst_reference import STEAM  # noqa: E402
from heaters_reference import plain  # noqa: E402
from naphtha_treater_reference import densities  # noqa: E402
from own_gas_reference import read  # noqa: E402
from steam_turbine_reference import SAID, ZERO, R, boils  # noqa: E402

PATH = Path(__file__).resolve().parents[2] / "tests/fixtures/plant/pumps_reference.tsv"
CLOSE, CLOSE_K = 1e-4, 1e-6  # as the rule has it: of a number; and K, for the two temperatures that are copied
said = lambda case, quantity: plain(SAID[case, quantity].replace(" ", ""))  # the regulation writes 2 900
AIR, G, WATER, HOUR = 101325.0, 9.80665, 999.019, 3600.0
RULES, MOTOR = "pump/eu-547-2012", "motor/eu-2019-1781"
FAST, SLOW = said(RULES, "speed_fast"), said(RULES, "speed_slow")
SPEEDS = np.array([FAST, SLOW, *(SLOW / part for part in range(2, 7))])  # the slowest is FORL's own choice
STAGES = np.arange(1, 8)  # as many as CIRA's pump has
DOE = said("pump/doe-2006", "pump_and_motor") / 100
LN10 = math.log(10)
FLOWS = np.logspace(-1, 7, 4001)


def percent(shape, flow, constant):
    """The regulation's formula, from the decimal logarithms of the specific speed and of the flow."""
    x, y = shape * LN10, flow * LN10
    terms = {"x": x, "y": y, "x_squared": -x * x, "y_squared": -y * y, "x_y": -x * y}
    return sum(said(RULES, name) * term for name, term in terms.items()) - constant


def summit(shape):
    """Where the formula is best over the flow: the greatest of a row of flows, and from there a parabola, which the formula is."""
    at = np.log10(FLOWS)
    rows = percent(shape[..., None], at, 0.0)
    i = np.clip(rows.argmax(-1), 1, len(at) - 2)
    low, middle, high = (np.take_along_axis(rows, (i + d)[..., None], -1)[..., 0] for d in (-1, 0, 1))
    return at[i] + (at[1] - at[0]) * (low - high) / (2 * (low - 2 * middle + high))


def pumps(flow, head, speeds, stages, index):
    """All pumps with these speeds (down) and stages (across): efficiency, specific speed, lift of a stage, and whether the regulation has such a stage."""
    speeds, lift = np.asarray(speeds, float)[:, None], head / np.asarray(stages, float)[None, :]
    slow = speeds <= SLOW
    constant = np.where(slow, said(RULES, f"constant_1450_index_{index}"), said(RULES, f"constant_2900_index_{index}"))
    shape = np.log10(speeds) + 0.5 * math.log10(flow / HOUR) - 0.75 * np.log10(lift)
    found = percent(shape, np.minimum(math.log10(flow), summit(shape)), constant) / 100
    specific = 10**shape
    shaped = (specific >= said(RULES, "specific_speed_from")) & (specific <= said(RULES, "specific_speed_to"))
    return found, specific, shaped, shaped & (lift <= np.where(slow, said(RULES, "head_slow"), said(RULES, "head_fast")))


def choose(flow, head, index="40"):
    """Efficiency, speed and stages of the best pump."""
    found, specific, shaped, sound = pumps(flow, head, SPEEDS, STAGES, index)
    for allowed in (sound, shaped & (STAGES == STAGES[-1])):
        if (allowed & (found > 0)).any():
            i, j = np.unravel_index(np.where(allowed, found, -np.inf).argmax(), found.shape)
            return float(found[i, j]), float(SPEEDS[i]), int(STAGES[j])
    # Even the slowest pump is too quick for so much flow. It is taken all the same, with one stage.
    assert specific[0, -1] >= said(RULES, "specific_speed_from"), "too little flow for so much head"
    return float(found[-1, 0]), float(SPEEDS[-1]), 1


def motor(watt):
    """Shaft over wires."""
    kw = watt / 1e3
    if kw >= said(MOTOR, "power_200"):
        return said(MOTOR, "efficiency_200") / 100
    assert kw >= 0.12
    small = "" if kw >= 0.75 else "small_"
    return float(np.polyval([said(MOTOR, small + letter) for letter in "abcd"], math.log10(kw))) / 100


def lifted(kg_s, kg_m3, low, high, index="40"):
    """The rows of one pump, with their names in the state file."""
    m3_s, rise = kg_s / kg_m3, high - low
    head = rise / kg_m3 / G
    efficiency, speed, stages = choose(m3_s * HOUR, head, index)
    shaft = m3_s * rise / efficiency
    return {
        "mass_flow": kg_s, "density": kg_m3, "pressure_before": low, "pressure_behind": high, "head": head, "speed": speed / 60, "stages": stages,
        "efficiency": efficiency, "motor_efficiency": motor(shaft), "shaft_power": shaft, "power": shaft / motor(shaft),
    }


# ---------------------------------------------------------------------------------------------------------------------------
# The judges' pumps
# ---------------------------------------------------------------------------------------------------------------------------
def rows():
    """What FORL and its rival give for each number of a judge, in the order of the stamped forecast."""
    water = lambda flow, head: (flow / 3.6, 1000.0, 0.0, head * 1000 * G)
    liquid = lambda flow, head: flow / HOUR * head * 1000 * G

    def rivals_pump(work):
        shaft = work / DOE
        for _ in range(200):
            shaft = work * motor(shaft) / DOE
        return work / shaft

    out = []
    rated = sorted(case for case, quantity in SAID if quantity == "best_efficiency" and case.startswith("pump/"))
    for case in rated:
        flow, head = said(case, "flow"), said(case, "head")
        if case == "pump/cira":
            efficiency = float(pumps(flow, head, [said(case, "speed")], [STAGES[-1]], "40")[0][0, 0])
        else:
            efficiency = choose(flow, head)[0]
        out.append((case, "best_efficiency", 100 * efficiency, 100 * rivals_pump(liquid(flow, head))))
    for station, flow in sorted(key for key in SAID if key[0].startswith("pumps/") and key[1].startswith("flow_")):
        members = [f"{station.replace('pumps/', 'pump/')}-{i}" for i in flow.split("_")[1:]]
        whole = sum(said(member, "flow") for member in members)
        forl = rival = 0.0
        for member in members:
            share = said(station, flow) * said(member, "flow") / whole
            # 140 "bar" beside a rated head of 130 m are metres.
            gauge = said(member, "gauge")
            head = gauge if "high-lift" in member else gauge * 1e5 / (1000 * G)
            forl += lifted(*water(share, head))["power"]
            rival += liquid(share, head) / DOE
        out.append((station, flow, forl / 1e3, rival / 1e3))
    more = {name: 1 + said("pumps/netl", f"allowance_{name}") / 100 for name in ("flow", "head")}
    # The same plants' towers have a load too (RC-33.78). It belongs to fans.
    for plant, load in sorted(key for key in SAID if key[0].startswith("pumps/netl-") and key[1].endswith("_load") and key[1] != "tower_load"):
        kind = load.removesuffix("_load")
        names = [name for name in ([f"feed_{i}" for i in (1, 2, 3)] if kind == "feed" else [kind]) if (plant, f"{name}_flow") in SAID]
        forl = rival = 0.0
        for name in names:
            count = said(plant, f"{name}_running") if (plant, f"{name}_running") in SAID else said(plant, f"{kind}_1_running")
            flow, head = said(plant, f"{name}_flow") * 0.06 / more["flow"], said(plant, f"{name}_head") / more["head"]
            forl += count * lifted(*water(flow, head))["power"]
            rival += count * liquid(flow, head) / DOE
        out.append((plant, load, forl / 1e3, rival / 1e3))
    # The unit designed for Taranto (RC-33.77): t/h, bar and kg/m³ from its table of streams.
    for case in sorted({case for case, _ in SAID if case.startswith("unit-pump/")}):
        kg_s = (said(case, "flow") + (said(case, "second_flow") if (case, "second_flow") in SAID else 0.0)) / 3.6
        low, high = (said(case, f"pressure_{end}") * 1e5 for end in ("before", "behind"))
        out.append((case, "power", lifted(kg_s, said(case, "density"), low, high)["power"] / 1e3, kg_s / said(case, "density") * (high - low) / DOE / 1e3))
    return out


def check(path):
    with open(path, encoding="utf-8", newline="") as table:
        kept = {(r["case"], r["quantity"], name): float(r[name]) for r in csv.DictReader(table, delimiter="\t") for name in ("forl", "rival")}
    now = {(case, quantity, name): value for case, quantity, *both in rows() for name, value in zip(("forl", "rival"), both)}
    far = [name for name in now.keys() | kept.keys() if name not in now or name not in kept or not abs(now[name] / kept[name] - 1) <= 1e-8]  # so that a NaN fails too
    print(f"{len(now)} numbers, {len(far)} are not as in the table")
    for name in sorted(far)[:10]:
        print(" ".join(name), now.get(name), kept.get(name))
    return int(bool(far) or not kept)


# ---------------------------------------------------------------------------------------------------------------------------
# The pumps of FORL's refinery
# ---------------------------------------------------------------------------------------------------------------------------
FIRE = said("crude-unit/dewania", "heater_loss") * 1e5
OTHER = sum(said("crude-unit/dewania", f"{which}_exchanger_loss") for which in ("first", "second")) * 1e5
COLD, WARM = (said("pumps/netl-b1a", f"{end}_water") + ZERO for end in ("cold", "hot"))
LEAN = 316.0  # K, FORL's own choice for amine behind its cooler


def liquid_water(kelvin):
    """Boiling water after IF97: density in kg/m3 and heat in J/kg, from the slopes of its Gibbs energy over pressure and temperature."""
    p, t = pressure(kelvin) / 16.53e6, 1386 / kelvin
    terms = [(i, j, n) for part, i, j, n in STEAM if part == "liquid"]
    squeezed = -sum(n * i * (7.1 - p) ** (i - 1) * (t - 1.222) ** j for i, j, n in terms if i)
    warmed = sum(n * (7.1 - p) ** i * j * (t - 1.222) ** (j - 1) for i, j, n in terms if j)
    return 16.53e6 / (R * kelvin * squeezed), R * 1386 * warmed


water_kg_m3 = lambda kelvin: liquid_water(kelvin)[0]
water_j_kg = lambda kelvin: liquid_water(kelvin)[1]


def pressure(kelvin):
    """Where water of this temperature boils after IF97, whose formula gives the temperature."""
    low, high = 1e3, 1e7
    for _ in range(100):
        middle = math.sqrt(low * high)
        low, high = (middle, high) if boils(middle) < kelvin else (low, middle)
    return low


def rise(service):
    """By how much the pump of a service raises the pressure in the unit designed for Taranto, Pa."""
    return (said(f"unit-pump/{service}", "pressure_behind") - said(f"unit-pump/{service}", "pressure_before")) * 1e5


# Two pumps for the boilers' own water, which keeps their work, and one whose work the propane takes behind it.
ELSEWHERE = {"feed-water", "condensate", "reformer-liquid"}


def machines_w(day):
    """W that the cooling water takes behind the machines for gas. The unit that a machine blows into counts the gas as it came to the machine, so its coolers
    have the machine's work to take away. The cracker keeps its blower's. Behind the last machine for the net gas the propane takes what its cooler leaves."""
    left = {"air-blower": None, "net-gas-2": "cooled"}
    each = [(place.split("/")[1].split(".")[0], quantity, value) for (place, quantity), value in day.items() if place.startswith("MACHINES/")]
    return sum(value for name, quantity, value in each if quantity == left.get(name, "power"))


class Pumps:
    """What each lifts, from which pressure to which."""

    def __init__(self, atoms, oils):
        reformer = lambda quantity: said("reformer/pashikanti", quantity) * 1e3
        self.atoms, self.cuts, self.dense = atoms, {name: known[0] for name, known in oils.items()}, densities()
        loop, regenerator = said("hydrotreater/bandar-abbas", "pressure") * 1e6, said("amine-circuit/signalta-a", "reboiler_pressure") * 6894.757
        self.condenser = said("turbine/taranto-tap", "condenser_pressure")
        # Stream, the density's kind, before, behind, fires and exchangers on the way. A pressure given as a pair stands in the state file.
        self.all = {
            "crude": ("feed.crude", said("crude/leona", "specific_gravity") * WATER, AIR, AIR + said("crude-unit/dewania", "charge_pump") * 1e5, 0, 0),
            "crude-residue": ("TOWER.6", "cuts", ("TOWER/residue", "pressure"), ("VACUUM/residue", "pressure"), 1, 0),
            "vacuum-residue": ("VACUUM.4", "cuts", ("VACUUM/residue", "pressure"), ("COKER/drum", "pressure"), 1, 1),
            "gas-oils": ("GASOILS.0", "cuts", None, AIR + said("cracker/trecate", "flue_gas_pressure") * 1e5, 1, 1),
            "diesels": ("DIESELS.0", "cuts", None, loop, 1, 2),
            "naphtha": ("DEHEXANIZER.0", "molecules", None, said("naphtha-treater/kaduna", "pressure") * G * 1e4, 1, 1),
            "treated-naphtha": ("NAPHTHATREATER.0", "molecules", None, reformer("pressure_1"), 1, 2),
            "reformer-liquid": ("REFSEP.0", "molecules", reformer("separator_pressure"), reformer("second_recontactor_pressure"), 0, 0),
            "amine": ("REGENERATOR.0", water_kg_m3(LEAN), regenerator, loop, 0, 0),
            "fuel-gas-amine": ("GASREGENERATOR.0", water_kg_m3(LEAN), regenerator, said("gas-plant/sun-2023", "reabsorber_pressure") * 1e6, 0, 0),
            "cracked-gasoline": ("CRACKER.1", 0.7 * WATER, said("compressor/sun-2023", "suction_pressure") * 1e6, said("gas-plant/sun-2023", "absorber_pressure") * 1e6, 0, 0),
        }
        # At the towers (RC-33.77): stream, the density's kind or the stage whose row holds it, where the pressure stands, and the service of the design
        # that lends its rise. The file prints no oils for a stage, so the density of its hot liquid is FORL's own row.
        self.towers = {
            "tower-reflux": ("TOWER/reflux", ("TOWER/condenser", "liquid_density"), "TOWER/reflux", "unstabilized-naphtha"),
            "tower-top-pumparound": ("TOWER/pump.naphtha.hot", ("tray", "TOWER"), "TOWER/pump.naphtha.hot", "top-pumparound"),
            "tower-middle-pumparound": ("TOWER/pump.kerosene.hot", ("tray", "TOWER"), "TOWER/pump.kerosene.hot", "middle-pumparound"),
            "tower-bottom-pumparound": ("TOWER/pump.diesel.hot", ("tray", "TOWER"), "TOWER/pump.diesel.hot", "bottom-pumparound"),
            "unstabilized-naphtha": ("OVERHEAD.0", "molecules", "TOWER/reflux", "unstabilized-naphtha"),
            "kerosene": ("TOWER.2", "cuts", "TOWER/draw.kerosene", "kerosene"),
            "vacuum-reflux": ("VACUUM/reflux", ("VACUUM/condenser", "liquid_density"), "VACUUM/reflux", "light-vacuum-gas-oil"),
            "vacuum-pumparound": ("VACUUM/pump.heavy_gas_oil.hot", ("tray", "VACUUM"), "VACUUM/pump.heavy_gas_oil.hot", "heavy-vacuum-gas-oil"),
        }

    def density(self, day, stream, kind):
        if not isinstance(kind, str):
            return kind
        kg = {name: day.get((stream, f"oil_mass.{name}"), 0.0) for name in self.cuts}
        if kind == "cuts":
            there = {name: mass for name, mass in kg.items() if mass and name.startswith("leona-")}
            return sum(there.values()) / sum(mass / self.cuts[name] for name, mass in there.items())
        volume = 0.0
        for (place, quantity), mol in day.items():
            if place == stream and quantity.startswith("amount.") and mol > 0:
                atoms = self.atoms[quantity.removeprefix("amount.")]
                if atoms.keys() == {"C", "H"} and atoms["C"] >= 5:
                    volume += mol / 1000 * (12.011 * atoms["C"] + 1.008 * atoms["H"]) / self.dense[atoms["C"], atoms["H"]] / WATER
        return day[stream, "mass_flow"] * HOUR / volume

    def hour(self, day):
        """The rows of an hour."""
        found = {}
        for name, (stream, kind, low, high, fires, others) in self.all.items():
            ends = [day[f"PUMPS/{name}", "pressure_before"] if end is None else day[end] if isinstance(end, tuple) else end for end in (low, high)]
            flow = day[stream, "mass_flow"]
            if flow:
                found[name] = lifted(flow, self.density(day, stream, kind), ends[0], ends[1] + fires * FIRE + others * OTHER)
        for name, (stream, kind, at, service) in self.towers.items():
            flow, low = day[stream, "mass_flow"], day[at, "pressure"]
            if isinstance(kind, str):
                dense = self.density(day, stream, kind)
            elif kind[0] == "tray":
                # The stage that is as warm as the liquid drawn from it.
                warm = [place for (place, quantity), value in day.items() if place.startswith(f"{kind[1]}/tray.") and quantity == "temperature" and value == day[stream, "temperature"]]
                assert len(warm) == 1, (stream, warm)
                dense = day[warm[0], "liquid_density"]
            else:
                dense = day[kind]
            if flow:
                found[name] = lifted(flow, dense, low, low + rise(service))
        # The deaerator is a tank of boiling water between two pumps.
        warm = day["DEAERATOR", "temperature"]
        tank = pressure(warm)
        found["feed-water"] = lifted(day["DEAERATOR", "mass_flow"], water_kg_m3(warm), tank, said("cracker/trecate", "steam_pressure") * 1e5 + AIR)
        last = [day["TURBINE/part.3", name] / HOUR for name in ("steam", "steam_around")]
        pascal = day["TURBINE/condenser", "pressure"]
        cool = boils(pascal)
        found["condensate"] = lifted(sum(last), water_kg_m3(cool), pascal, tank)
        steam = sum(last) * (day["TURBINE/condenser", "specific_enthalpy"] - water_j_kg(cool))
        coolers = machines_w(day)
        warmth = water_j_kg(WARM) - water_j_kg(COLD)
        kg_m3 = water_kg_m3(COLD)
        head = said("pumps/netl-b1a", "circulating_head") * kg_m3 * G
        cooling = lifted(day["COOLING", "cooled"] / warmth, kg_m3, AIR, AIR + head)
        found["cooling-water"] = cooling | {"temperature_before": COLD, "temperature_warmed": WARM, "from_condenser": steam, "from_coolers": coolers}
        rows = {(f"PUMPS/{name}", quantity): value for name, one in found.items() for quantity, value in one.items()}
        # The work of the others ends in a liquid that a cooler takes in, and the cooling water keeps its own pump's.
        rows["COOLING/PUMPS", "cooled"] = sum(one["shaft_power"] for name, one in found.items() if name not in ELSEWHERE)
        total = sum(one["power"] for one in found.values())
        return rows | {("PUMPS", "power"): total, ("TURBINE", "power_after_pumps"): day["TURBINE", "power_left"] - total}


def whole_day(path):
    atoms, oils, hours = read(path)
    every, bad, count, still = Pumps(atoms, oils), 0, 0, 0
    worst = {"K": (-1.0, None), "share": (-1.0, None)}
    for i, day in enumerate(hours):
        found = every.hour(day)
        theirs = {name for name in day if name[0].startswith("PUMPS") or name in {("TURBINE", "power_after_pumps"), ("COOLING/PUMPS", "cooled")}}
        missing = theirs ^ found.keys()
        # A pump to which nothing comes stands still, and all its rows but these are zero.
        stands = {name for name in missing if day.get((name[0], "mass_flow")) == 0}
        still += len({place for place, _ in stands})
        idle = [name for name in stands if name[1] not in ("density", "pressure_before", "pressure_behind", "head") and day[name] != 0]
        assert not idle and not missing - stands, sorted(missing - stands or idle)[:5]
        for name, mine in found.items():
            kind = "K" if name[1].startswith("temperature") else "share"
            # What is left of the turbine's power can be near nothing.
            size = 1.0 if kind == "K" else abs(day["TURBINE", "power"] if name[1] == "power_after_pumps" else day[name])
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
    print(f"{still} times a pump stood still")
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
    lines = ["case\tquantity\tforl\trival", *("\t".join([case, quantity, *(f"{value:.12g}" for value in both)]) for case, quantity, *both in rows())]
    PATH.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(lines) - 1} pumps and groups written")
    return 0


if __name__ == "__main__":
    sys.exit(main())
