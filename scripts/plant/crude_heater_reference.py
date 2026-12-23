#!/usr/bin/env python3
"""Work out how much fuel a refinery's crude heater burns, without FORL, and write tests/fixtures/plant/crude_heater_reference.tsv.

    python3 scripts/plant/crude_heater_reference.py [--check | --score]

The heater is 11H13 of Tosco's refinery in Bakersfield on 18 and 19 June 1981 (`crude-heater/tosco` in tests/fixtures/plant/figures.tsv and
the hourly readings in crude_heater.tsv, both from DeRosier and DaRos 1984). The rule by which the law is judged was written on the bead
(RC-33.26) before the first run. The gases' heats are NASA's nine-term records here and FrankenSim's in FORL. `--check` compares with the file.
`--score` prints the rule's numbers and how they move with what was not measured.
"""
import csv
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import crude_cuts_reference as cuts
import crude_tower_reference as tower

PATH = tower.FIXTURES / "crude_heater_reference.tsv"
R, BASE, ZERO = 8.314462618, 300.0, 273.15  # FrankenSim's records begin at 300 K, and all heats count from there
ATOM = {"C": 12.011, "H": 1.008, "S": 32.06, "O": 15.999, "N": 14.007}  # kg/kmol
BTU, POUND, FOOT3, BARREL = 1055.05585262, 0.45359237, 0.028316846592, 0.158987294928
PSI, INCH_HG, ATMOSPHERE = 6894.757293168, 3386.389, 101325.0
AIR_O2 = 0.209476  # of dry air, by NASA's CEA; the rest counts as nitrogen
WALL = 0.02  # invented, as the rule says
# Nine-term records of NASA's CEA (`nasa-cea` in sources.tsv), 200 to 1000 K, with the heats of formation in J/mol.
GASES = {
    "CO2": (4.943650540e04, -6.264116010e02, 5.301725240, 2.503813816e-03, -2.127308728e-07, -7.689988780e-10, 2.849677801e-13, -4.528198460e04),
    "H2O": (-3.947960830e04, 5.755731020e02, 9.317826530e-01, 7.222712860e-03, -7.342557370e-06, 4.955043490e-09, -1.336933246e-12, -3.303974310e04),
    "N2": (2.210371497e04, -3.818461820e02, 6.082738360, -8.530914410e-03, 1.384646189e-05, -9.625793620e-09, 2.519705809e-12, 7.108460860e02),
    "O2": (-3.425563420e04, 4.847000970e02, 1.119010961, 4.293889240e-03, -6.836300520e-07, -2.023372700e-09, 1.039040018e-12, -3.391454870e03),
    "liquid water": (1.326371304e09, -2.448295388e07, 1.879428776e05, -7.678995050e02, 1.761556813, -2.151167128e-03, 1.092570813e-06, 1.101760476e08),
}
CARBON_DIOXIDE, WATER = -393510.0, -285830.0  # heats of formation in the same file, J/mol, the water's as a liquid
# Atoms of carbon and hydrogen in the gas laboratory's columns, and NASA's heat of formation in J/mol. "Total C6 plus" counts as hexane, butenes as 1-butene.
MOLECULES = {
    "hydrogen": (0, 2, 0.0), "carbon_monoxide": (1, 0, -110535.196), "methane": (1, 4, -74600.0), "ethane": (2, 6, -83851.544), "ethylene": (2, 4, 52500.0),
    "propane": (3, 8, -104680.0), "propylene": (3, 6, 20000.0), "isobutane": (4, 10, -134990.0), "normal_butane": (4, 10, -125790.0), "butenes": (4, 8, -540.0),
    "isopentane": (5, 12, -153700.0), "normal_pentane": (5, 12, -146760.0), "hexanes_and_heavier": (6, 14, -166920.0),
}
DAYS = (1, 2)
HEAVIEST = 1.044  # gravity of a cut that FORL still takes
# Handwriting that can be read in two ways: day, time, column and the other reading.
OTHER = ((1, "16:50", "out_east", "646"), (2, "10:00", "out_psig", "34"))


def enthalpy(gas, t):
    basis = (-1 / t, math.log(t), t, t**2 / 2, t**3 / 3, t**4 / 4, t**5 / 5, 1)
    return R * math.fsum(a * b for a, b in zip(GASES[gas], basis))


def kelvin(fahrenheit):
    return (fahrenheit - 32) / 1.8 + ZERO


def per_foot3(fahrenheit):
    """Moles in a cubic foot at one atmosphere."""
    return ATMOSPHERE * FOOT3 / R / kelvin(fahrenheit)


class Flue:
    """What leaves the stack for each joule of higher heating value: atoms of the fuel burned completely, and dry air for the oxygen that is left."""

    def __init__(self, atoms, oxygen):
        c, h, s, o, n = (atoms[k] for k in "CHSON")
        needed = c + h / 4 + s - o / 2
        air_n2 = (1 - AIR_O2) / AIR_O2
        burned = c + s + n / 2 + needed * air_n2  # dry gas without spare air
        spare = oxygen * burned / (1 - oxygen / AIR_O2)
        self.o2 = spare
        self.air = needed + spare  # moles of oxygen in the air
        self.moles = {"CO2": c + s, "H2O": h / 2, "N2": n / 2 + self.air * air_n2, "O2": spare}
        self.dry = c + s + self.moles["N2"] + spare
        self.co2, self.water = c / self.dry, self.moles["H2O"] / (self.dry + self.moles["H2O"])

    def loss(self, stack, air):
        """The share of the higher heating value that leaves with the gas: its heat above that of the same gas with liquid water at 300 K, less what the air brought."""
        out = sum(n * (enthalpy(g, stack) - enthalpy("liquid water" if g == "H2O" else g, BASE)) for g, n in self.moles.items())
        air_n2 = (1 - AIR_O2) / AIR_O2
        return out - self.air * (enthalpy("O2", air) - enthalpy("O2", BASE) + air_n2 * (enthalpy("N2", air) - enthalpy("N2", BASE)))


class Day:
    def __init__(self, day, other=False):
        self.day, self.all = day, tower.figures("crude-heater/tosco")
        self.g = g = tower.figures(f"crude-heater/tosco-{day}")
        with open(tower.FIXTURES / "crude_heater.tsv", newline="") as f:
            self.hours = [r for r in csv.DictReader(f, delimiter="\t") if int(r["day"]) == day]
        for d, time, column, value in OTHER if other else ():
            for r in self.hours:
                if (d, time) == (day, r["time"]):
                    r[column] = value
        self.oil = {k: g[f"oil_{name}"] / 100 / ATOM[k] * 1000 for k, name in zip("CHSON", ("carbon", "hydrogen", "sulfur", "oxygen", "nitrogen"))}  # mol/kg
        self.oil_heat = g["oil_heating_value"] * BTU / POUND  # J/kg
        self.gas = dict(
            C=sum(g[f"gas_{k}"] * c for k, (c, _, _) in MOLECULES.items()) / 100, H=sum(g[f"gas_{k}"] * h for k, (_, h, _) in MOLECULES.items()) / 100,
            S=0.0, O=g["gas_carbon_monoxide"] / 100, N=2 * g["gas_nitrogen"] / 100,
        )
        self.gas_heat = g["gas_heating_value"] * BTU / per_foot3(60)  # J/mol
        barometer = g["barometer"] * INCH_HG
        self.crude_kg_h = self.mean("crude") * self.all["crude_reading_unit"] * BARREL / 24 * self.density() * 1000
        self.inlet = kelvin(self.mean("in")), (self.mean("in_east_psig") + self.mean("in_west_psig")) / 2 * PSI + barometer
        self.outlet = kelvin((self.mean("out_east") + self.mean("out_west")) / 2), self.mean("out_psig") * PSI + barometer

    def mean(self, name):
        values = [float(r[name]) for r in self.hours if r[name] != "-"]
        return sum(values) / len(values)

    def density(self):
        """g/cm3 at 60 °F."""
        return 141.5 / (131.5 + self.g["crude_api"]) * cuts.WATER

    def fuel(self, oil_share):
        """Atoms for each joule of the mixed fuels' higher heating value."""
        return {k: oil_share * self.oil[k] / self.oil_heat + (1 - oil_share) * self.gas[k] / self.gas_heat for k in "CHSON"}

    # What was measured.
    def stack_flow(self):
        """Dry mol/h in the stack from its speed, by the sheet's own formula, and the same in its unit."""
        g = self.g
        minute = 60 * (1 - g["stack_water"]) * g["stack_speed"] * self.all["stack_area"] * 528 / (g["stack_temperature"] + 460) * g["stack_pressure"] / 29.92
        return minute * 60 * per_foot3(68), minute

    def gas_mol_h(self, factor=None):
        return self.mean("gas") * self.all["gas_reading_unit"] / 24 * (factor or self.all["gas_meter_factor"]) * per_foot3(60)

    def fired(self, factor=None, by="carbon"):
        """J/h of gas and of oil."""
        gas = self.gas_mol_h(factor)
        dry = self.stack_flow()[0] if self.day == 2 else self.g["stack_dry_flow"] * 60 * per_foot3(68)
        if by == "carbon":
            oil = (dry * self.g["carbon_dioxide_dry"] / 100 - gas * self.gas["C"]) / self.oil["C"]
        else:
            oil = dry / (1 - self.g["stack_water"]) * self.g["sulfur_dioxide_wet"] / 1e6 / self.oil["S"]
        return gas * self.gas_heat, oil * self.oil_heat

    def gas_heat_by_analysis(self):
        """J/mol, from the heats of formation of the parts and of what they burn to."""
        return sum(self.g[f"gas_{k}"] / 100 * (f - c * CARBON_DIOXIDE - h / 2 * WATER) for k, (c, h, f) in MOLECULES.items())

    # What the law foretells.
    def flue(self, oil_share=None):
        return Flue(self.fuel(self.g["oil_share_of_heat"] / 100 if oil_share is None else oil_share), self.g["oxygen_dry"] / 100)

    def efficiency(self, stack=None, wall=WALL, air=None, oil_share=None):
        stack = kelvin(self.g["stack_temperature"] if stack is None else stack)
        air = kelvin((self.all["air_lowest"] + self.all["air_highest"]) / 2 if air is None else air)
        return 1 - self.flue(oil_share).loss(stack, air) - wall

    def taken_up(self):
        """For each crude that stands in: J/kg that it takes up, its shares of vapor before and after, and whether FORL takes all its cuts."""
        out = {}
        for name, crude in cuts.table().items():
            if abs(crude["whole"][0] - self.density()) <= 0.02:
                oil = cuts.Oil(crude)
                gravity = oil.twin() / cuts.WATER
                molar = 42.965 * np.exp(2.097e-4 * oil.boil - 7.78712 * gravity + 2.08476e-3 * oil.boil * gravity) * oil.boil**1.26007 * gravity**4.98308
                (cold, light), (hot, boiled) = (heat(oil.mass, molar, oil.boil, gravity, *state) for state in (self.inlet, self.outlet))
                out[name] = hot - cold, light, boiled, gravity.max() <= HEAVIEST
        return out


def heat(mass, molar, boil, gravity, t, pascal):
    """J/kg of an oil at equilibrium, and the share of its mass that is vapor."""
    k, z = tower.vapor_pressure(np.array([[t]]), boil[None])[0][0] / pascal, mass / molar / np.sum(mass / molar)
    low, high = 0.0, 1.0
    for _ in range(100):
        share = (low + high) / 2
        low, high = (share, high) if np.sum(z * (k - 1) / (1 + share * (k - 1))) > 0 else (low, share)
    vapor = mass * low * k / (1 + low * (k - 1))
    liquid, _, gas, _ = tower.heats(t, gravity)
    return float((mass - vapor) @ liquid + vapor @ gas), float(vapor.sum())


def middle(values):
    return float(np.median(list(values)))


def rivals(day, duty):
    return {"habit": duty / 0.8, "nameplate": day.all["heat_capacity"] * 1e6 * BTU * day.mean("crude") * day.all["crude_reading_unit"] / day.all["crude_capacity"]}


def results(d):
    crudes = d.taken_up()
    up = {k: v[0] * d.crude_kg_h for k, v in crudes.items()}
    duty, gas_oil, flue = middle(up.values()), d.fired(), d.flue()
    row = {
        "crude": d.crude_kg_h, "inlet_kelvin": d.inlet[0], "outlet_kelvin": d.outlet[0], "outlet_pascal": d.outlet[1],
        **{f"taken_up_{k}": v for k, v in up.items()}, "taken_up": duty, "gas_heat": gas_oil[0], "oil_heat": gas_oil[1], "measured": sum(gas_oil),
        "efficiency": d.efficiency(), "foretold": duty / d.efficiency(), **rivals(d, duty),
        "co2": flue.co2 * 100, "water": flue.water * 100, "stack_minute": d.stack_flow()[1],
        "foretold_lowest_crude": min(up.values()) / d.efficiency(), "foretold_highest_crude": max(up.values()) / d.efficiency(),
        "foretold_crudes_in_range": middle(up[k] for k in up if crudes[k][3]) / d.efficiency(),
    }
    for name, change in {
        "walls_1": dict(wall=0.01), "walls_4": dict(wall=0.04), "thermocouple": dict(stack=d.mean("stack")), "air_75": dict(air=75), "air_102": dict(air=102),
        "own_shares": dict(oil_share=gas_oil[1] / sum(gas_oil)),
    }.items():
        row[f"foretold_{name}"] = duty / d.efficiency(**change)
    other = Day(d.day, other=True)
    row["foretold_other_digits"] = middle(v[0] * other.crude_kg_h for v in other.taken_up().values()) / other.efficiency()
    return row | {"measured_by_sulfur": sum(d.fired(by="sulfur")), "measured_meter_as_read": sum(d.fired(factor=1.0))}


def table():
    yield "day\tquantity\tvalue"
    for day in DAYS:
        for k, v in results(Day(day)).items():
            yield f"{day}\t{k}\t{v:.9g}"


def score():
    days = {k: Day(k) for k in DAYS}
    rows = {k: results(d) for k, d in days.items()}
    print(f"the sheet's formula gives {rows[1]['stack_minute']:.0f} dry cubic feet a minute on day 1, printed {days[1].g['stack_dry_flow']:.0f}; day 2: {rows[2]['stack_minute']:.0f}")
    for day, r in rows.items():
        d, plant = days[day], r["measured"]
        print(f"day {day}: {r['crude'] / 1000:.1f} t/h of crude, {d.inlet[0] - ZERO:.1f} to {d.outlet[0] - ZERO:.1f} °C at {d.outlet[1] / 1000:.0f} kPa")
        for name, (up, light, boiled, taken) in d.taken_up().items():
            print(f"  {name:12} {up / 1000:6.1f} kJ/kg, vapor {100 * light:.1f} to {100 * boiled:.1f} wt%{'' if taken else ', too heavy for FORL'}")
        print(f"  measured {plant / 3.6e9:.2f} MW ({r['gas_heat'] / 3.6e9:.2f} gas, {r['oil_heat'] / 3.6e9:.2f} oil: {100 * r['oil_heat'] / plant:.0f}% oil, by the authors {d.g['oil_share_of_heat']:.0f}%)")
        print(f"  taken up {r['taken_up'] / 3.6e9:.2f} MW, efficiency {100 * r['efficiency']:.2f}% of the higher heating value")
        for name in r:
            if name in ("foretold", "habit", "nameplate") or name.startswith("foretold_"):
                print(f"  {name:24} {r[name] / 3.6e9:6.2f} MW {100 * (r[name] / plant - 1):+6.1f}%")
        for name in ("measured_by_sulfur", "measured_meter_as_read"):
            print(f"  {name:24} {r[name] / 3.6e9:6.2f} MW, foretold {100 * (r['foretold'] / r[name] - 1):+.1f}%")
        print(f"  CO2 {r['co2']:.2f}% (measured {d.g['carbon_dioxide_dry']}), water {r['water']:.2f}% (measured {100 * d.g['stack_water']:.2f})")
        print(f"  the gas's heating value by its analysis {d.gas_heat_by_analysis() / d.gas_heat - 1:+.2%} against the laboratory's")
        # Looked at after the verdict.
        dry, wet = d.stack_flow()[0], d.g["stack_water"]
        steam = dry * (wet / (1 - wet) - d.flue().moles["H2O"] / d.flue().dry) * 18.015 / 1000
        print(f"  afterwards: {steam / (r['oil_heat'] / d.oil_heat):.1f} kg of steam for each kg of oil would explain the water; the dry gas alone means {dry / d.flue().dry / 3.6e9:.2f} MW")
    for name in ("foretold", "habit", "nameplate"):
        misses = [r[name] / r["measured"] - 1 for r in rows.values()]
        print(f"{name}: root mean square {100 * math.sqrt(sum(v * v for v in misses) / len(misses)):.1f}%")
    print(f"day 2 against day 1: measured {rows[2]['measured'] / rows[1]['measured'] - 1:+.1%}, foretold {rows[2]['foretold'] / rows[1]['foretold'] - 1:+.1%}")


def main():
    if "--score" in sys.argv:
        score()
        return
    rows = list(table())
    if "--check" not in sys.argv:
        PATH.write_text("\n".join(rows) + "\n", encoding="utf-8")
        return
    old = PATH.read_text(encoding="utf-8").splitlines()
    assert [r.split("\t")[:2] for r in rows] == [r.split("\t")[:2] for r in old], "other rows"
    worst = max(abs(float(a.split("\t")[2]) / float(b.split("\t")[2]) - 1) for a, b in zip(rows[1:], old[1:]))
    print(f"{len(rows) - 1} rows, largest difference {worst:.1e}")
    assert worst < 1e-7


if __name__ == "__main__":
    main()
