#!/usr/bin/env python3
"""Foretell what a whole refinery burned in a year and what left its two main chimneys (RC-33.28), without FORL.

    python3 scripts/plant/refinery_fires_reference.py [--check | --forecast | --score]

Known are the tonnes of three fuels in each unit of Taranto's refinery in 2005, and what its hydrogen units took and gave. The fuel oil and the
fuel gas are those that a laboratory took apart at another refinery (Tosco, 1981). The off-gas follows from atoms. The rule was written on
the bead before the first run. The fuel gas has its heat from NASA's heats of formation here, and from the laboratory's calorimeter in FORL.

`--forecast` prints the forecast alone, `--score` holds it against the refinery, `--check` compares with
tests/fixtures/plant/refinery_fires_reference.tsv, and without any of them that table is written.
"""
import csv
import itertools
import re
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import crude_heater_reference as heater
from gaps import greatest  # noqa: E402

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
PATH = PLANT / "refinery_fires_reference.tsv"
R, ZERO, ATMOSPHERE, STANDARD = 8.314462618, 273.15, 101325.0, 298.15
NORMAL_M3 = R * ZERO / ATMOSPHERE  # of a mole
HOURS, OXYGEN = 8760.0, 0.03  # the sheets of both chimneys: kg a year over kg an hour, and the oxygen in dry gas
ELEMENTS = "CHSON"
MASS = np.array([heater.ATOM[e] for e in ELEMENTS]) * 1e-3  # kg/mol
VAPOR = heater.enthalpy("H2O", STANDARD)  # J/mol, water as a gas
CONDENSED = VAPOR - heater.WATER
CHIMNEYS = {
    "e1": ["crude_units", "naphtha_hydrotreater", "reformer", "hds_1"],
    "e2": ["cracker", "hds_2", "claus", "est", "hydrogen_from_naphtha", "hydrogen_from_gas"],
}
FUELS = ["fuel_oil", "fuel_gas", "off_gas"]
JUDGED = ["heat_fuel_oil", "heat_fuel_gas", "heat_off_gas", "heat_of_the_year", "carbon_dioxide_e1", "carbon_dioxide_e2", "flue_gas_e1", "flue_gas_e2"]
UNITS = dict(zip(JUDGED, ["kJ/kg"] * 3 + ["MWh"] + ["t"] * 2 + ["Nm3/h"] * 2))
LOST = {"law": 13.0, "lost_11.0": 11.0, "lost_8.5": 8.5}  # percent of the hydrogen made that goes with the off-gas: three purifiers of one maker


def table(name):
    with open(PLANT / name, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


def number(printed):
    """9190 of 9,190, 0.8 of 0,8, 1450530594 of 1.450.530.594 and 40.4 of 40,4."""
    text = re.match(r"-?[\d.,]+", printed)[0]
    if text.count(".") > 1 or re.fullmatch(r"-?\d+(,\d{3})+", text):
        return float(text.replace(".", "").replace(",", ""))
    return float(text.replace(".", "").replace(",", ".") if "," in text else text)


FIGURES = {(f["case"], f["quantity"]): number(f["printed"]) for f in table("figures.tsv") if f["case"].startswith(("refinery/taranto", "fuel/", "crude-heater/"))}
plant = lambda quantity, case="refinery/taranto-2005": FIGURES.get((case, quantity), 0.0)
PLAN = "refinery/taranto-plan"
# What the refinery prints, in the units above. The heating values stand in the form for full capacity, everything else in those for 2005.
PRINTED = {
    "heat_fuel_oil": plant("net_heat_of_fuel_oil", PLAN) * 1e3, "heat_fuel_gas": plant("net_heat_of_fuel_gas", PLAN) * 1e3, "heat_off_gas": plant("net_heat_of_off_gas", PLAN),
    "heat_of_the_year": plant("heat_from_fuel"), "carbon_dioxide_e1": plant("carbon_dioxide_e1") / 1e3, "carbon_dioxide_e2": plant("carbon_dioxide_e2") / 1e3,
    "flue_gas_e1": plant("flue_gas_e1") * 1e3, "flue_gas_e2": plant("flue_gas_e2") * 1e3,
}
FED = {"naphtha": (5, 12), "gas": (1, 4)}  # atoms of carbon and hydrogen in the feeds of the two hydrogen units


class Fuel:
    """A kilogram: atoms in mol, and net heat in J."""

    def __init__(self, atoms, net):
        self.atoms, self.net = np.asarray(atoms, float), net
        assert (self.atoms >= 0).all() and abs(self.atoms @ MASS - 1) < 5e-3, self.atoms

    @property
    def gross(self):
        return self.net + self.atoms[1] / 2 * CONDENSED

    def flue(self, oxygen=OXYGEN):
        """Dry Nm3 when it burns completely with dry air and this much oxygen is left."""
        c, h, s, o, n = self.atoms
        needed, nitrogen = c + h / 4 + s - o / 2, 1 / heater.AIR_O2 - 1
        burned = c + s + n / 2 + needed * nitrogen
        return burned / (1 - oxygen / heater.AIR_O2) * NORMAL_M3


def mixture(moles, parts):
    """A gas of known parts: (carbon, hydrogen, oxygen, nitrogen, heat of formation) for each."""
    total = np.array([[c, h, 0, o, n] for c, h, o, n, _ in parts.values()]).T @ moles
    kg = total @ MASS
    heat = sum(m * (f - c * heater.CARBON_DIOXIDE - h / 2 * VAPOR) for m, (c, h, _, _, f) in zip(moles, parts.values()))
    return Fuel(total / kg, heat / kg)


def tosco(day):
    """The two fuels of Tosco's heater on one day, and the oil's sulfur."""
    g = heater.tower.figures(f"crude-heater/tosco-{day}")
    share = np.array([g[f"oil_{name}"] / 100 for name in ("carbon", "hydrogen", "sulfur", "oxygen", "nitrogen")])
    atoms = share / share.sum() / MASS
    oil = Fuel(atoms, g["oil_heating_value"] * heater.BTU / heater.POUND - atoms[1] / 2 * CONDENSED)
    parts = {k: (c, h, int(k == "carbon_monoxide"), 0, f) for k, (c, h, f) in heater.MOLECULES.items()} | {"nitrogen": (0, 0, 0, 2, 0.0)}
    return oil, np.array([g[f"gas_{k}"] for k in parts]) / 100, parts


def tosco_fuels(days=(1, 2)):
    oils, gases = [tosco(d)[0] for d in days], [tosco(d)[1] for d in days]
    return Fuel(np.mean([o.atoms for o in oils], axis=0), np.mean([o.net for o in oils])), mixture(np.mean(gases, axis=0), tosco(1)[2])


OFF = {"methane": (1, 4, 0, 0, -74600.0), "carbon_monoxide": (1, 0, 1, 0, -110535.196), "carbon_dioxide": (1, 0, 2, 0, heater.CARBON_DIOXIDE), "hydrogen": (0, 2, 0, 0, 0.0)}


def off_gas(unit, feed, lost):
    """Mol of each part for a kg that the unit fed. `feed` counts the feed's carbon and hydrogen atoms, `lost` the percent of its hydrogen that goes along."""
    fed, steam, made = (plant(f"hydrogen_from_{unit}_{q}") for q in ("feed", "steam", "hydrogen"))
    carbon, hydrogen = np.array(feed) / (np.array(feed) @ MASS[:2])
    water = steam / fed / (2 * MASS[1] + MASS[3])
    product = made / fed / (2 * MASS[1])
    gone = product * lost / (100 - lost)
    methane = (hydrogen + 2 * water - 2 * product - 2 * gone) / 4
    dioxide = water - (carbon - methane)
    parts = np.array([methane, carbon - methane - dioxide, dioxide, gone])
    if (parts < 0).any():
        raise ValueError(f"off-gas of the {unit} unit with less than nothing: {parts}")
    return parts


def off_gases(naphtha=FED["naphtha"], lost=13.0, shifted=False):
    """The refinery's off-gas: that of both units, by mass."""
    total = plant("hydrogen_from_naphtha_feed") * off_gas("naphtha", naphtha, lost) + plant("hydrogen_from_gas_feed") * off_gas("gas", FED["gas"], lost)
    if shifted:
        total[2] += total[1]
        total[1] = 0
    return mixture(total, OFF)


def poorest_off_gas():
    """The least net heat in J/kg that the diagram's tonnes allow, whatever the reactors did: methane, both oxides of carbon, hydrogen and water vapor."""
    parts = OFF | {"water": (0, 2, 1, 0, VAPOR)}
    heat = np.array([f - c * heater.CARBON_DIOXIDE - h / 2 * VAPOR for c, h, _, _, f in parts.values()])
    atoms = np.array([[c, h, o] for c, h, o, _, _ in parts.values()], float).T
    joules = kilograms = 0.0
    for unit, feed in FED.items():
        fed, steam, made = (plant(f"hydrogen_from_{unit}_{q}") for q in ("feed", "steam", "hydrogen"))
        carbon, hydrogen = np.array(feed) / (np.array(feed) @ MASS[:2])
        water, product = steam / fed / (2 * MASS[1] + MASS[3]), made / fed / (2 * MASS[1])
        left = np.array([carbon, hydrogen + 2 * water - 2 * product, water])
        # The least stands at a corner, where no more than three gases are left.
        corners = []
        for three in itertools.combinations(range(len(parts)), 3):
            if abs(np.linalg.det(atoms[:, three])) > 1e-9:
                moles = np.linalg.solve(atoms[:, three], left)
                if (moles >= -1e-9).all():
                    corners.append(moles @ heat[list(three)])
        joules += fed * min(corners)
        kilograms += fed * left @ MASS[[0, 1, 3]]
    return joules / kilograms


def dioxide(tonnes, flow):
    """Percent by volume in the dry gas of a chimney: tonnes a year and Nm3/h."""
    return 100 * tonnes * 1e6 / (1e3 * (MASS[0] + 2 * MASS[3])) * NORMAL_M3 / HOURS / flow


def burned(oil, gas, off):
    """The eight numbers for three fuels, and the sulfur dioxide of the fuel oil on each chimney."""
    fuels = dict(zip(FUELS, (oil, gas, off)))
    out = {f"heat_{k}": f.net / 1e3 for k, f in fuels.items()}
    out["heat_of_the_year"] = sum(plant(f"all_{k}") * 1e6 * f.net for k, f in fuels.items()) / 3.6e9
    for e, units in CHIMNEYS.items():
        kg = {k: sum(plant(f"{u}_{k}") for u in units) * 1e6 for k in FUELS}
        out[f"carbon_dioxide_{e}"] = sum(kg[k] * f.atoms[0] for k, f in fuels.items()) * (MASS[0] + 2 * MASS[3]) / 1e3
        out[f"flue_gas_{e}"] = sum(kg[k] * f.flue() for k, f in fuels.items()) / HOURS
        out[f"sulfur_dioxide_of_the_fuel_{e}"] = sum(kg[k] * f.atoms[2] for k, f in fuels.items()) * (MASS[2] + 2 * MASS[3]) / 1e3
    return out


def accountant(count_off_gas=True):
    """The same tonnes with official factors. The ratio of gross to net heat is the twin's."""
    oil, gas = tosco_fuels()
    heat = {"fuel_oil": plant("residual_fuel_oil_heat", "fuel/eu-defaults"), "fuel_gas": plant("refinery_gas_heat", "fuel/eu-defaults")}  # MJ/kg
    carbon = {"fuel_oil": plant("residual_fuel_oil_carbon_dioxide", "fuel/eu-defaults"), "fuel_gas": plant("refinery_gas_carbon_dioxide", "fuel/eu-defaults")}
    ratio = {"fuel_oil": oil.gross / oil.net, "fuel_gas": gas.gross / gas.net}
    per_joule = {k: plant(f"{k[5:]}_dry_flue_gas", "fuel/method-19") * heater.FOOT3 / (1e6 * heater.BTU) for k in ("fuel_oil", "fuel_gas")}  # m3 at 20 °C, no spare air
    for each in (heat, carbon, ratio, per_joule):
        each["off_gas"] = each["fuel_gas"]
    if not count_off_gas:
        heat["off_gas"] = 0.0
    out = {f"heat_{k}": heat[k] * 1e3 for k in FUELS}
    out["heat_of_the_year"] = sum(plant(f"all_{k}") * heat[k] for k in FUELS) * 1e12 / 3.6e9
    for e, units in CHIMNEYS.items():
        joules = {k: sum(plant(f"{u}_{k}") for u in units) * 1e12 * heat[k] for k in FUELS}
        out[f"carbon_dioxide_{e}"] = sum(joules[k] / 1e12 * carbon[k] for k in FUELS)
        spare = 1 / (1 - OXYGEN / 0.209)  # the method's own oxygen of air
        out[f"flue_gas_{e}"] = sum(joules[k] * ratio[k] * per_joule[k] for k in FUELS) * spare * ZERO / (ZERO + 20) / HOURS
    return out


def laws():
    """The forecast, the two rivals and every variant that the rule names."""
    oil, gas = tosco_fuels()
    found = {"law": burned(oil, gas, off_gases()), "accountant": accountant(), "without_off_gas": accountant(False)}
    for name, lost in list(LOST.items())[1:]:
        found[name] = burned(oil, gas, off_gases(lost=lost))
    for day in (1, 2):
        found[f"day_{day}"] = burned(*tosco_fuels((day,)), off_gases())
    found["hexane"] = burned(oil, gas, off_gases(naphtha=(6, 14)))
    found["shifted"] = burned(oil, gas, off_gases(shifted=True))
    return found


def rows():
    out = [(law, q, v) for law, found in laws().items() for q, v in found.items()]
    for unit, feed in FED.items():
        parts = off_gas(unit, feed, LOST["law"])
        out += [(f"off_gas_from_{unit}", part, v) for part, v in zip(OFF, 100 * parts / parts.sum())]
    # What the refinery's own numbers say about each other.
    oil, gas = tosco_fuels()
    out += [("printed", f"dioxide_{e}", dioxide(PRINTED[f"carbon_dioxide_{e}"], PRINTED[f"flue_gas_{e}"])) for e in CHIMNEYS]
    out += [("alone", f"dioxide_{k}", 100 * f.atoms[0] / (f.flue() / NORMAL_M3)) for k, f in zip(FUELS, (oil, gas, off_gases()))]
    out.append(("atoms", "poorest_off_gas", poorest_off_gas() / 1e3))
    out.append(("printed", "heat_by_heating_values", sum(plant(f"all_{k}") * 1e6 * PRINTED[f"heat_{k}"] * 1e3 for k in FUELS) / 3.6e9))
    out += [("plan", f"over_2005_{k}", plant(f"all_{k}", PLAN) / plant(f"all_{k}")) for k in FUELS]
    return out


def score():
    found = laws()
    miss = {law: np.array([f[q] / PRINTED[q] - 1 for q in JUDGED]) for law, f in found.items()}
    rms = lambda v: 100 * float(np.sqrt(np.mean(v**2)))
    print(f"{'':18}{'printed':>11}{'law':>11}" + "".join(f"{law:>12.11}" for law in found))
    for i, q in enumerate(JUDGED):
        print(f"{q:18}{PRINTED[q]:11.0f}{found['law'][q]:11.0f}" + "".join(f"{100 * m[i]:+11.1f}%" for m in miss.values()))
    seven = [i for i, q in enumerate(JUDGED) if q != "heat_off_gas"]
    for name, those in (("rms of eight", slice(None)), ("rms of seven", seven)):
        print(f"{name:40}" + "".join(f"{rms(m[those]):11.1f}%" for m in miss.values()))
    law = rms(miss["law"])
    beats = law < rms(miss["accountant"]) and rms(miss["law"][seven]) < rms(miss["without_off_gas"][seven])
    print(f"verdict: {law:.1f} percent of at most 10, {'nearer than both rivals' if beats else 'a rival is nearer'}; level {3 if law <= 10 and beats else 2 if law <= 10 else 1}")


def main():
    if "--forecast" in sys.argv[1:]:
        for law, q, v in rows():
            print(f"{law:18} {q:30} {v:14.6g}")
        return 0
    if "--score" in sys.argv[1:]:
        score()
        return 0
    found = rows()
    if "--check" in sys.argv[1:]:
        kept = [tuple(line.split("\t")) for line in PATH.read_text(encoding="utf-8").splitlines()[1:]]
        assert [k[:2] for k in kept] == [f[:2] for f in found], "other rows than in the file"
        worst = greatest(abs(float(k[2]) - f[2]) / max(abs(f[2]), 1e-9) for k, f in zip(kept, found) if f[2])
        print(f"{len(found)} numbers, largest difference {worst:.1e}")
        return int(worst > 1e-8)
    PATH.write_text("law\tquantity\tvalue\n" + "".join(f"{a}\t{b}\t{v:.12g}\n" for a, b, v in found), encoding="utf-8")
    print(f"wrote {len(found)} rows")
    return 0


if __name__ == "__main__":
    sys.exit(main())
