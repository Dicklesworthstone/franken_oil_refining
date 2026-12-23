#!/usr/bin/env python3
"""The second calculation of a boiler behind a gas turbine (RC-33.41). It gave the three forecasts that were posted before their answers were read.

    python3 scripts/plant/exhaust_boiler_reference.py [--step 1|2|3] [--nasa] [--check] [--score] [--after]

Trecate prints its gas turbine and the boiler behind it in two states, `winter` and `frost`. Step 1 foretells the winter steam by the first law, from
everything that goes in and the temperature of the chimney. Step 2 fits one number, how much hotter than the boiling water the gas is where the boiling
begins (the pinch), to the winter steam, and foretells steam and chimney of the frost. Step 3 foretells the frost steam by the first law,
once its chimney is known. `--check` compares that with exhaust_boiler_forecast.tsv, and `--score` sets it against the printed answers.
`--after` shows what was looked at once they were known. None of that is a forecast.

Gases are FrankenSim's records, as in FORL, or NASA's with `--nasa`. Superheated steam is IAPWS R7-97(2012), boiling water IAPWS SR1-86(1992).
"""
import csv
import math
import sys
from pathlib import Path

from scipy.optimize import brentq

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gas_turbine_reference as turbine
from amine_reference import water as saturated
from cracker_catalyst_reference import steam_kj_kg

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
POSTED = PLANT / "exhaust_boiler_forecast.tsv"
ZERO, STANDARD, ATMOSPHERE, KCAL = 273.15, 298.15, 101325.0, 4.1868
# NETL's cost and performance baseline, volume 5 (2023): the generator of a gas turbine, heat lost to the surroundings and fuel (higher heating value)
# in GJ/h for a turbine alone (exhibit 3-62) and with boiler and steam turbine (3-101), and both heating values of its natural gas (2-4).
GENERATOR = 0.986
NITROGEN = 28.0134e-3  # kg/mol, NASA CEA
LOST_TURBINE, LOST_ALL = 10 / 1056, 26 / 2513
HIGHER = 52295 / 47201
ETHYLENE = 28.0531600e-3, 52500.0  # kg/mol and J/mol at 25 °C, NASA CEA
PINCH_K = (3.0, 60.0)  # our choice: outside it the law is refused


def table(name):
    with open(PLANT / name, encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


def sheet(state):
    return {r["quantity"]: float(r["printed"].replace(",", "")) for r in table("figures.tsv") if r["case"] == f"cogeneration/trecate-{state}"}


class Plant:
    """One state of the turbine with its boiler. Flows in kg/s, heat in kW, enthalpies in kJ/kg. Heats of gas count from 25 °C."""

    def __init__(self, x, ethylene=False):
        self.x = x
        # What one mole of the fuel weighs, gives, and needs or leaves of each gas.
        weight, gives = (ETHYLENE[0], self.lower_heat(ETHYLENE[1], 3, 2)) if ethylene else (turbine.METHANE, self.lower_heat())
        oxygen, dioxide = (3, 2) if ethylene else (2, 1)
        kg = lambda name: x[name] / 3.6
        self.fuel = kg("fuel_gas") * x["fuel_gas_lhv"] * KCAL + kg("kerosene") * x["kerosene_lhv"] * KCAL
        burned = self.fuel / gives  # mol/s with the same heat; the rest of the fuel's mass counts as nitrogen
        rest = kg("fuel_gas") + kg("kerosene") - burned * weight
        self.injected, self.blown = kg("nox_steam"), kg("blowdown")
        air = kg("air") / turbine.AIR
        shares = dict(turbine.SHARES)
        shares["N2"] = 1.0 - sum(v for g, v in shares.items() if g != "N2")
        self.air = turbine.Gas({g: air * v for g, v in shares.items()})
        gas = {g: air * v for g, v in shares.items()} | {"H2O": 2 * burned + self.injected / turbine.WATER}
        gas["O2"] -= oxygen * burned
        gas["CO2"] += dioxide * burned
        gas["N2"] += rest / NITROGEN
        self.gas = turbine.Gas(gas)
        self.gas_kg = kg("air") + kg("fuel_gas") + kg("kerosene") + self.injected
        self.shaft = x["electricity_net"] * 1000 / GENERATOR
        self.lost_turbine, self.lost = (share * HIGHER * self.fuel for share in (LOST_TURBINE, LOST_ALL))
        self.feed = saturated(x["feed_water_temperature"] + ZERO)[1] / 1000
        self.steam = steam_kj_kg(x["steam_pressure"] * 1e5 + ATMOSPHERE, x["steam_temperature"] + ZERO)
        self.nox = steam_kj_kg(x["nox_steam_pressure"] * 1e5 + ATMOSPHERE, x["nox_steam_temperature"] + ZERO)
        self.vapor = saturated(STANDARD)[2] / 1000  # steam at 25 °C, where the gas's own scale begins
        drum = x["blowdown_pressure"] * 1e5 + ATMOSPHERE
        self.boils = brentq(lambda t: saturated(t)[0] - drum, 373.15, 640.0)
        self.boiling = saturated(self.boils)[1] / 1000

    @staticmethod
    def lower_heat(forms_from=None, oxygen=2, dioxide=1):
        """kJ/mol of methane at 25 °C, with water as vapor, or of another fuel with four atoms of hydrogen."""
        forms = {g: float(turbine.Gas({g: 1.0}).enthalpy(STANDARD)) for g in ("O2", "CO2", "H2O")}
        begins = turbine.METHANE_FORMS if forms_from is None else forms_from
        return (begins + oxygen * forms["O2"] - dioxide * forms["CO2"] - 2 * forms["H2O"]) / 1000

    def heat(self, gas, kelvin):
        """kW above 25 °C, no matter how it was made."""
        return float(gas.enthalpy(kelvin) - gas.enthalpy(STANDARD)) / 1000

    def first_law(self, chimney_k):
        """Net steam from everything else. The steam for the burner comes from this boiler, as `net` on the sheet says."""
        came = self.fuel + self.heat(self.air, self.x["air_temperature"] + ZERO)
        went = self.shaft + self.lost + self.heat(self.gas, chimney_k) + self.injected * (self.vapor - self.feed) + self.blown * (self.boiling - self.feed)
        return (came - went) / (self.steam - self.feed)

    def exhaust(self):
        """The turbine's exhaust, K, by the first law over the turbine alone."""
        kept = self.fuel + self.heat(self.air, self.x["air_temperature"] + ZERO) + self.injected * (self.nox - self.vapor) - self.shaft - self.lost_turbine
        return brentq(lambda t: self.heat(self.gas, t) - kept, 400.0, 1500.0)

    def boiler(self, pinch):
        """Net steam and the chimney's temperature, if the gas is so many kelvin hotter than the boiling water where the boiling begins."""
        begins = self.boils + pinch
        given = self.heat(self.gas, self.exhaust()) - self.heat(self.gas, begins) - (self.lost - self.lost_turbine)
        net = (given - self.injected * (self.nox - self.boiling)) / (self.steam - self.boiling)
        warmed = (net + self.injected + self.blown) * (self.boiling - self.feed)
        return net, brentq(lambda t: self.heat(self.gas, t) - self.heat(self.gas, begins) + warmed, 300.0, begins)

    def pinch(self, net):
        return brentq(lambda k: self.boiler(k)[0] - net, -40.0, 200.0)


def steps(up_to):
    """(step, state, who, quantity, value, unit) for every forecast up to this step."""
    out, winter = [], Plant(sheet("winter"))
    out.append((1, "winter", "first_law", "steam_net", winter.first_law(winter.x["chimney_temperature"] + ZERO) * 3.6, "t/h"))
    out.append((1, "winter", "beside", "gas_to_chimney", winter.gas_kg * 3.6, "t/h"))
    out.append((1, "winter", "beside", "exhaust", winter.exhaust() - ZERO, "C"))
    if up_to >= 2:
        frost = Plant(sheet("frost"))
        pinch = winter.pinch(winter.x["steam_net"] / 3.6)
        out.append((2, "winter", "fitted", "pinch", pinch, "K"))
        out.append((2, "winter", "beside", "chimney_temperature", winter.boiler(pinch)[1] - ZERO, "C"))
        if PINCH_K[0] <= pinch <= PINCH_K[1]:
            net, chimney = frost.boiler(pinch)
            out.append((2, "frost", "boiler_law", "steam_net", net * 3.6, "t/h"))
            out.append((2, "frost", "boiler_law", "chimney_temperature", chimney - ZERO, "C"))
        out.append((2, "frost", "copy", "steam_net", winter.x["steam_net"] * frost.fuel / winter.fuel, "t/h"))
        out.append((2, "frost", "copy", "chimney_temperature", winter.x["chimney_temperature"], "C"))
        out.append((2, "frost", "beside", "gas_to_chimney", frost.gas_kg * 3.6, "t/h"))
        out.append((2, "frost", "beside", "exhaust", frost.exhaust() - ZERO, "C"))
    if up_to >= 3:
        out.append((3, "frost", "first_law", "steam_net", frost.first_law(frost.x["chimney_temperature"] + ZERO) * 3.6, "t/h"))
    return out


def after():
    """Once the answers were known: where the heat of each sheet goes, and what else was said to decide nothing."""
    for state in ("winter", "frost"):
        plant = Plant(sheet(state))
        x, printed = plant.x, plant.x["steam_net"]
        net, chimney = printed / 3.6, x["chimney_temperature"] + ZERO
        parts = {
            "fuel": plant.fuel,
            "air, against 25 C": plant.heat(plant.air, x["air_temperature"] + ZERO),
            "shaft": -plant.shaft,
            "lost, by NETL's shares": -plant.lost,
            "gas in the chimney": -plant.heat(plant.gas, chimney),
            "burner's steam and blowdown": -plant.injected * (plant.vapor - plant.feed) - plant.blown * (plant.boiling - plant.feed),
            "net steam, printed": -net * (plant.steam - plant.feed),
        }
        for name, kw in parts.items():
            print(f"{state:7}{name:30}{kw / 1000:+10.3f} MW")
        left = sum(parts.values())
        print(f"{state:7}{'without a place':30}{left / 1000:+10.3f} MW, {100 * left / plant.fuel:.2f} % of the fuel")
        needed = brentq(lambda t: plant.first_law(t) - net, 400.0, 800.0)
        print(f"{state:7}chimney that the printed steam needs {needed - ZERO:.2f} C, pinch {plant.pinch(net):.2f} K")
        other = Plant(x, ethylene=True)
        print(f"{state:7}first law with ethylene for methane  {other.first_law(chimney) * 3.6:.3f} t/h")
        network = plant.first_law(chimney) + plant.injected * (plant.nox - plant.feed) / (plant.steam - plant.feed)
        print(f"{state:7}burner's steam from the network      {network * 3.6:.3f} t/h")
        gross = Plant(x | {"electricity_net": x["capacity"]})
        print(f"{state:7}printed capacity for net electricity {gross.first_law(chimney) * 3.6:.3f} t/h")
        print(f"{state:7}feed water less all it becomes       {x['feed_water'] - printed - x['nox_steam'] - x['blowdown']:+.2f} t/h")
        print(f"{state:7}fuel's heat {plant.fuel / 1000:.2f} MW, printed {x['heat_total']:.0f}")
    winter, frost = (Plant(sheet(state)) for state in ("winter", "frost"))
    flue = sheet("chimney")
    mol = ATMOSPHERE * math.pi / 4 * flue["diameter"] ** 2 * flue["speed"] / (8.314462618 * flue["temperature"])
    gas = mol * winter.gas_kg / sum(winter.gas.mol.values()) * 3.6
    print(f"the same chimney in the study of the air: {gas:.2f} t/h at {flue['temperature'] - ZERO:.2f} C")
    refused, chimney = frost.boiler(winter.pinch(winter.x["steam_net"] / 3.6))
    print(f"frost  the refused boiler law with the winter's pinch {refused * 3.6:.3f} t/h, chimney {chimney - ZERO:.2f} C")


def main():
    if "--nasa" not in sys.argv:
        turbine.take_frankensims()
    up_to = int(sys.argv[sys.argv.index("--step") + 1]) if "--step" in sys.argv else 3
    if "--after" in sys.argv:
        return after()
    if "--check" in sys.argv:
        found = [f"{step}\t{state}\t{who}\t{quantity}\t{value:.4f}\t{unit}" for step, state, who, quantity, value, unit in steps(3)]
        posted = POSTED.read_text(encoding="utf-8").splitlines()[1:]
        print(f"{len(posted)} posted numbers, {sum(a != b for a, b in zip(posted, found)) + abs(len(posted) - len(found))} differ")
        return sys.exit(posted != found)
    print("step\tstate\twho\tquantity\tforecast\tunit" + ("\tprinted\tmiss" if "--score" in sys.argv else ""))
    for step, state, who, quantity, value, unit in steps(up_to):
        line = f"{step}\t{state}\t{who}\t{quantity}\t{value:.4f}\t{unit}"
        if "--score" in sys.argv:
            printed = sheet(state).get(quantity)
            miss = "" if printed is None else f"{value - printed:+.2f} K" if unit == "C" else f"{100 * (value / printed - 1):+.2f} %"
            line += f"\t{'' if printed is None else printed}\t{miss}"
        print(line)


if __name__ == "__main__":
    main()
