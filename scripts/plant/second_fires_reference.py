#!/usr/bin/env python3
"""Foretell the carbon dioxide, the heat and the chimneys of a second refinery from its fuels (RC-33.38), without FORL.

    python3 scripts/plant/second_fires_reference.py [--check | --score | --forecast 1 | --forecast 2]

Known are the tonnes of five fuels that Trecate's refinery burned in each of three years, and what it would burn at full capacity. Its fuel oil
and its fuel gas are those that a laboratory took apart at another refinery (Tosco, 1981). The gas is thinned with nitrogen, or enriched with
hydrogen, until it has the net heating value that the refinery prints. The rule stood on the bead before any number was read.

`--forecast` prints the forecast alone, `--check` compares with tests/fixtures/plant/second_fires_reference.tsv, and without either that table
is written.
"""
import functools
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import crude_heater_reference as heater
import refinery_fires_reference as first
from gaps import greatest  # noqa: E402

PATH = first.PLANT / "second_fires_reference.tsv"
CASES = ("refinery/trecate", "fuel/", "oil/nbs-1929", "stack/detroit-fuel")
FIGURES = {(f["case"], f["quantity"]): (first.number(f["printed"]), f["unit"]) for f in first.table("figures.tsv") if f["case"].startswith(CASES)}
PLAN, YEARS = "refinery/trecate-plan", (2009, 2010, 2011)
FUELS = ("fuel_gas", "butane", "kerosene", "fuel_oil", "coke")
OFFICIAL = dict(zip(FUELS, ("refinery_gas", "liquefied_gas", "kerosene", "residual_fuel_oil", "petroleum_coke")))
CALORIE = 4.1868  # J, of the international steam table
COKE_HYDROGEN = 0.07  # FORL's cracker card
MASS = first.MASS
DIOXIDE, SULFUR_DIOXIDE = MASS[0] + 2 * MASS[3], MASS[2] + 2 * MASS[3]


def plant(quantity, case=PLAN):
    return FIGURES[case, quantity][0]


def tonnes(case, fuel):
    value, unit = FIGURES[case, fuel]
    return value * {"kt/yr": 1e3, "t/yr": 1.0}[unit]


def printed_heat(fuel):
    """J/kg, the mean of the two cases of the sheet."""
    return sum(plant(f"net_heat_of_{fuel}_{n}") for n in (1, 2)) / 2 * CALORIE * 1e3


@functools.lru_cache
def tosco():
    return first.tosco_fuels()


@functools.lru_cache
def laboratory_gas(calorimeter=True):
    """Tosco's gas by the mean of two days, with the heat that the laboratory measured or that follows from NASA's heats of formation."""
    gas = tosco()[1]
    if not calorimeter:
        return gas
    days = [heater.tower.figures(f"crude-heater/tosco-{day}") for day in (1, 2)]
    foot3 = first.ATMOSPHERE * heater.FOOT3 / first.R / ((60 - 32) / 1.8 + first.ZERO)  # moles
    gross = np.mean([g["gas_heating_value"] for g in days]) * heater.BTU / foot3
    moles = np.mean([first.tosco(d)[1] for d in (1, 2)], axis=0)
    parts = first.tosco(1)[2]
    atoms = np.array([[c, h, 0, o, n] for c, h, o, n, _ in parts.values()]).T @ moles
    assert np.allclose(atoms / (atoms @ MASS), gas.atoms)
    return first.Fuel(gas.atoms, gross / (atoms @ MASS) - gas.atoms[1] / 2 * first.CONDENSED)


def met(gas, net):
    """The gas with so much hydrogen or nitrogen that a kilogram gives this net heat."""
    if net > gas.net:
        other = first.Fuel([0, 2 / (2 * MASS[1]), 0, 0, 0], -first.VAPOR / (2 * MASS[1]))
    else:
        other = first.Fuel([0, 0, 0, 0, 2 / (2 * MASS[4])], 0.0)
    share = (net - other.net) / (gas.net - other.net)
    return first.Fuel(share * gas.atoms + (1 - share) * other.atoms, net), share


def kerosene():
    """From its net heat alone, by the National Bureau of Standards' two laws of 1929: gravity, then hydrogen. Sulfur is the refinery's."""
    law = lambda quantity: plant(quantity, "oil/nbs-1929")
    net = printed_heat("kerosene") / (CALORIE * 1e3)
    lost = (law("steam_of_hydrogen") * law("latent_heat_of_water") - law("volume_correction")) / 100
    # net = top - slope d^2 - (26 - 15 d) lost
    a, b, c = law("gross_heat_slope"), -law("hydrogen_slope") * lost, net + 26 * lost - law("gross_heat_at_zero")
    gravity = (-b + math.sqrt(b * b - 4 * a * c)) / (2 * a)
    hydrogen, sulfur = (26 - law("hydrogen_slope") * gravity) / 100, plant("sulfur_of_kerosene") / 100
    share = np.array([1 - hydrogen - sulfur, hydrogen, sulfur, 0, 0])
    return first.Fuel(share / MASS, printed_heat("kerosene")), gravity


def butane():
    c, h, formation = heater.MOLECULES["normal_butane"]
    kg = c * MASS[0] + h * MASS[1]
    return first.Fuel([c / kg, h / kg, 0, 0, 0], (formation - c * heater.CARBON_DIOXIDE - h / 2 * first.VAPOR) / kg)


def coke(hydrogen=COKE_HYDROGEN, sulfur=0.0):
    """Its heat is not used."""
    return first.Fuel(np.array([1 - hydrogen - sulfur, hydrogen, sulfur, 0, 0]) / MASS, 0.0)


def fuels(gas=None, coke_=None):
    return dict(zip(FUELS, (gas or met(laboratory_gas(), printed_heat("fuel_gas"))[0], butane(), kerosene()[0], tosco()[0], coke_ or coke())))


def foretold(burned):
    """Carbon dioxide of each year in t, and heat at full capacity without the coke in MWh."""
    out = {}
    for year in YEARS:
        case = f"refinery/trecate-{year}"
        out[f"carbon_dioxide_{year}"] = sum(tonnes(case, k) * f.atoms[0] * DIOXIDE for k, f in burned.items())
    out["heat_without_coke"] = sum(tonnes(PLAN, k) * 1e3 * f.net for k, f in burned.items() if k != "coke") / 3.6e9
    return out


def official():
    """The same with the European Union's default factors."""
    heat = {k: plant(f"{name}_heat", "fuel/eu-defaults") for k, name in OFFICIAL.items()}  # MJ/kg
    carbon = {k: plant(f"{name}_carbon_dioxide", "fuel/eu-defaults") for k, name in OFFICIAL.items()}  # kg/GJ
    out = {f"carbon_dioxide_{y}": sum(tonnes(f"refinery/trecate-{y}", k) * heat[k] * carbon[k] / 1e3 for k in FUELS) for y in YEARS}
    out["heat_without_coke"] = sum(tonnes(PLAN, k) * heat[k] / 3.6 for k in FUELS if k != "coke")
    return out


@functools.lru_cache
def detroit():
    """The gas of Detroit's sheet, whose laboratory printed no heat. NASA's heats of formation give it."""
    sheet = {q[4:]: v for (case, q), (v, _) in FIGURES.items() if case == "stack/detroit-fuel" and q.startswith("gas_")}
    parts = {k: (c, h, int(k == "carbon_monoxide"), 0, f) for k, (c, h, f) in heater.MOLECULES.items()}
    parts |= {"nitrogen": (0, 0, 0, 2, 0.0), "carbon_dioxide": (1, 0, 2, 0, heater.CARBON_DIOXIDE), "oxygen": (0, 0, 2, 0, 0.0)}
    parts |= {name: parts["butenes"] for name in ("butene_1", "trans_butene", "cis_butene", "isobutylene")}
    names = [k for k in parts if k in sheet and k not in ("butenes", "carbon_monoxide")]
    moles = np.array([sheet[k] for k in names]) / 100
    assert abs(moles.sum() - 1) < 2e-4, moles.sum()
    return first.mixture(moles, {k: parts[k] for k in names})


def laws():
    found = {"law": foretold(fuels()), "official": official()}
    found["laboratory_gas"] = foretold(fuels(gas=laboratory_gas()))
    found["heats_of_formation"] = foretold(fuels(gas=met(laboratory_gas(False), printed_heat("fuel_gas"))[0]))
    found["detroit_gas"] = foretold(fuels(gas=detroit()))
    found["detroit_gas_met"] = foretold(fuels(gas=met(detroit(), printed_heat("fuel_gas"))[0]))
    for percent in (6, 9):
        found[f"coke_hydrogen_{percent}"] = foretold(fuels(coke_=coke(percent / 100)))
    found["coke_with_sulfur"] = foretold(fuels(coke_=coke(sulfur=plant("sulfur_of_coke") / 100)))
    return found


# The chimneys that serve only heaters of one row in the table of heats, and those heaters. Chimneys with the cracker, an incinerator, the gas
# turbine or a flare are left out.
GROUPS = {
    "1": ("crude_3", (1,)), "2": ("crude_2_at_capacity", (2,)), "3_4": ("reformer", (3, 4)), "5_13": ("cyclic_reformer", (5, 13)), "7": ("vacuum", (7,)),
    "8": ("bitumen", (8,)), "9": ("gas_oil_hydrotreater", (9,)), "10": ("boiler_1", (10,)), "11": ("boiler_2", (11,)), "12": ("boiler_3", (12,)),
    "21": ("diesel_hydrotreater", (21,)), "22": ("gasoline_hydrotreater", (22,)), "24": ("naphtha_hydrotreater", (24,)),
}
HEATERS, HOURS = "refinery/trecate-heaters", 8760.0
IN_METHOD = 20.9  # percent of oxygen in dry air


def power(heater_, of_the_year=False):
    """W, as printed for the heater, or its heat of the year over all hours."""
    if of_the_year:
        name = {"crude_2_at_capacity": "crude_2"}.get(heater_, heater_)
        if name.startswith("boiler_"):
            return power(name) * watt_hours("boilers") / HOURS / (plant("boilers_power", HEATERS) * 1e6)
        return watt_hours(name) / HOURS
    value, unit = FIGURES[HEATERS, f"{heater_}_power"]
    return value * {"MW": 1e6, "kW": 1e3}[unit]


def watt_hours(heater_):
    value, unit = FIGURES[HEATERS, f"{heater_}_heat"]
    return value * {"GWh/yr": 1e9, "MWh/yr": 1e6}[unit]


def wet(fuel, oxygen):
    """Moles of wet gas from a kilogram, with dry air and this share of oxygen in the dry gas."""
    return fuel.flue(oxygen) / first.NORMAL_M3 + fuel.atoms[1] / 2


def by_method_19(fuel, name, oxygen):
    """The same in moles by the wet and dry factors of method 19 for the fuel's gross heat."""
    dry, moist = (plant(f"{name}_{q}_flue_gas", "fuel/method-19") for q in ("dry", "wet"))
    foot3 = moist + dry * 100 * oxygen / (IN_METHOD - 100 * oxygen)
    return foot3 * heater.FOOT3 / (1e6 * heater.BTU) * fuel.gross / (first.R * (first.ZERO + 20) / first.ATMOSPHERE)


def chimneys(oxygen=0.03, moles=None, of_the_year=False, design=False):
    """m3/s of wet gas in each group. Fuel oil goes to the third crude unit alone, at its rate over a full year. Everything else burns gas."""
    burned, out = fuels(), {}
    each = [moles(burned[k], name, oxygen) if moles else wet(burned[k], oxygen) for k, name in (("fuel_gas", "gas"), ("fuel_oil", "oil"))]
    for group, (heater_, those) in GROUPS.items():
        heat = power("crude_2" if design and group == "2" else heater_, of_the_year)
        oil = tonnes(PLAN, "fuel_oil") * 1e3 / (HOURS * 3600) if group == "1" else 0.0
        gas = (heat - oil * burned["fuel_oil"].net) / burned["fuel_gas"].net
        assert gas > 0, group
        area, kelvin = (np.array([plant(q, f"refinery/trecate-chimney-{n}") for n in those]) for q in ("area", "temperature"))
        # Two chimneys of one group have the same speed.
        out[f"flue_gas_{group}"] = (gas * each[0] + oil * each[1]) * first.R / first.ATMOSPHERE * area.sum() / (area / kelvin).sum()
    return out


def flue_gas_of_the_year(oxygen=0.03):
    """Nm3 of dry gas in millions."""
    burned = fuels()
    return {f"flue_gas_{y}": sum(tonnes(f"refinery/trecate-{y}", k) * 1e3 * f.flue(oxygen) for k, f in burned.items()) / 1e6 for y in YEARS}


def second():
    found = {"law": chimneys(), "official": chimneys(moles=by_method_19), "oxygen_2": chimneys(0.02), "oxygen_6": chimneys(0.06)}
    found["heat_of_the_year"], found["design_power"] = chimneys(of_the_year=True), chimneys(design=True)
    return [(law, q, v) for law, f in found.items() for q, v in f.items()] + [("law", q, v) for q, v in flue_gas_of_the_year().items()]


def rows():
    out = [(law, q, v) for law, found in laws().items() for q, v in found.items()]
    for k, f in fuels().items():
        out += [("fuel", f"carbon_{k}", 100 * f.atoms[0] * MASS[0])] + ([("fuel", f"net_heat_{k}", f.net / 1e3)] if k != "coke" else [])
    out += [("fuel", "laboratory_gas_share", met(laboratory_gas(), printed_heat("fuel_gas"))[1]), ("fuel", "laboratory_gas_heat", laboratory_gas().net / 1e3)]
    out.append(("fuel", "gravity_kerosene", kerosene()[1]))
    for year in YEARS:
        case = f"refinery/trecate-{year}"
        sulfur = sum(tonnes(case, k) * plant(f"sulfur_of_{k}") / 100 for k in FUELS if k != "butane")
        out.append(("law", f"sulfur_dioxide_{year}", sulfur * SULFUR_DIOXIDE / MASS[2]))
    return out


def answers():
    """The refinery's own numbers in the order and the units of the forecasts, and the shares of the gas that its two pollutants ask for."""
    out = {f"carbon_dioxide_{y}": plant("carbon_dioxide", f"refinery/trecate-{y}") for y in YEARS}
    # The cracker's row holds the heat of its coke. In its place stands its heater at the printed power for the whole year.
    out["heat_without_coke"] = plant("all_heat", HEATERS) - watt_hours("cracker") / 1e6 + power("cracker") * HOURS / 1e6
    for group, (_, those) in GROUPS.items():
        out[f"flue_gas_{group}"] = sum(plant("speed", f"refinery/trecate-chimney-{n}") * plant("area", f"refinery/trecate-chimney-{n}") for n in those)
    for y in YEARS:
        case = f"refinery/trecate-{y}"
        gas = [plant(name, case) * 1e3 / plant(f"{name}_in_the_gas", case) for name in ("sulfur_dioxide", "nitrogen_oxides")]
        out[f"flue_gas_{y}"] = sum(gas) / 2
        out[f"sulfur_dioxide_{y}"] = plant("sulfur_dioxide", case)
    return out


SETS = {
    "carbon_dioxide": [f"carbon_dioxide_{y}" for y in YEARS], "heat": ["heat_without_coke"], "chimneys": [f"flue_gas_{g}" for g in GROUPS],
    "gas_of_the_year": [f"flue_gas_{y}" for y in YEARS], "sulfur_dioxide": [f"sulfur_dioxide_{y}" for y in YEARS],
}
ALLOWED = {"carbon_dioxide": 5.0, "heat": 5.0, "chimneys": 10.0, "gas_of_the_year": 10.0}


def scores(found):
    """Root mean square miss in percent, for each law and each set that it foretells."""
    printed, out = answers(), {}
    for law in dict.fromkeys(law for law, _, _ in found):
        own = {q: v for name, q, v in found if name == law}
        for name, those in SETS.items():
            if all(q in own for q in those):
                out[law, name] = 100 * math.sqrt(sum((own[q] / printed[q] - 1) ** 2 for q in those) / len(those))
    return out


def score(found):
    printed = answers()
    own = {(law, q): v for law, q, v in found}
    for name, those in SETS.items():
        print(f"{name + ', percent':26}{'printed':>14}{'forecast':>14}{'miss':>9}{'official':>10}")
        for q in those:
            other = own.get(("official", q))
            print(f"  {q:24}{printed[q]:14.1f}{own['law', q]:14.1f}{100 * (own['law', q] / printed[q] - 1):+9.2f}" + (f"{100 * (other / printed[q] - 1):+10.2f}" if other else ""))
    for (law, name), miss in scores(found).items():
        limit = f" of at most {ALLOWED[name]:.0f}" if law == "law" and name in ALLOWED else ""
        print(f"rms {name:16} {law:20}{miss:8.2f}{limit}")


def main():
    found = rows() + second()
    if "--forecast" in sys.argv[1:]:
        # As posted on the bead, in two steps.
        for name, part in (("1", rows()), ("2", second())):
            if name in sys.argv[1:]:
                print("".join(f"{law:20} {q:24} {v:14.7g}\n" for law, q, v in part), end="")
        return 0
    if "--score" in sys.argv[1:]:
        score(found)
        return 0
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
