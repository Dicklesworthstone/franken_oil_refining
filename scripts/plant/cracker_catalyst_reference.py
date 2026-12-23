#!/usr/bin/env python3
"""The second calculation of the catalyst that the cracker in Trecate moves (RC-33.40). It gave the forecast that was posted before the answers were read.

    python3 scripts/plant/cracker_catalyst_reference.py [--write] [--check] [--score] [--after]

Without an argument it prints the forecast. `--write` writes it to tests/fixtures/plant/cracker_catalyst_forecast.tsv, `--check` compares it with that
file, and `--score` sets it against the printed answers. `--after` shows what was tried once they were known. None of that is a forecast.

The coke of the sheet burns in the bed. What is left of its heat, after its own air has become flue gas, is carried off by the catalyst. The flue gas then
raises steam. Nothing is fitted to Trecate: the coke's hydrogen, the oxygen left over and the rivals' coke on catalyst are medians of the 35 runs in Burgas.

Gases are NASA's here and FrankenSim's in FORL. Superheated steam is IAPWS R7-97(2012) from `steam_if97.tsv`, boiling water IAPWS SR1-86(1992).
"""
import csv
import sys
from pathlib import Path

import numpy as np
from scipy.optimize import brentq

sys.path.insert(0, str(Path(__file__).resolve().parent))
from amine_reference import water as saturated
from cracker_runs_reference import AIR_K, CATALYST, CO_TO_CO2, COKE, DRY, INSIDE, LOSS, NITROGEN, RUNS, TO_CO, TO_CO2, TO_WATER, warmth

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
POSTED = PLANT / "cracker_catalyst_forecast.tsv"
ZERO, NM3, ATMOSPHERE = 273.15, 0.022414, 101325.0
# Burgas: only the 35 dated runs, not the two of the other paper.
HYDROGEN, ON_CATALYST, OUTLET, BED = (np.array([float(run[name]) for run in RUNS]) for name in ("coke_hydrogen", "delta_coke", "outlet_c", "bed_c"))
USUAL_HYDROGEN, USUAL_OXYGEN = float(np.median(HYDROGEN)) / 100, float(np.median(DRY[:INSIDE]))


def table(name):
    with open(PLANT / name, encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


SHEET = {r["quantity"]: float(r["printed"].replace(",", "")) for r in table("figures.tsv") if r["case"] == "cracker/trecate"}
STEAM = [(r["part"], int(r["pressure_power"]), int(r["temperature_power"]), float(r["coefficient"])) for r in table("steam_if97.tsv")]


def steam_kj_kg(pascal, kelvin):
    """Enthalpy of superheated steam, region 2 of IAPWS R7-97(2012): h = R T tau d(gamma)/d(tau), with 540 K and 1 MPa as units."""
    p, tau = pascal / 1e6, 540.0 / kelvin
    slope = sum(n * j * tau ** (j - 1) for part, _, j, n in STEAM if part == "ideal")
    slope += sum(n * p**i * j * (tau - 0.5) ** (j - 1) for part, i, j, n in STEAM if part == "residual" and j)
    return 0.461526 * 540.0 * slope


def flame(hydrogen, co_to_co2, dry):
    """Mol of each gas from a kilogram of coke with this share of oxygen in the dry flue gas, the mol of oxygen brought, and the heat released in kJ."""
    carbon, water = (1 - hydrogen) / 0.012011, hydrogen / 0.002016
    co = carbon * co_to_co2 / (1 + co_to_co2)
    burned = carbon - co / 2 + water / 2
    left = dry * (carbon + NITROGEN * burned) / (1 - dry * (1 + NITROGEN))
    air = burned + left
    released = ((carbon - co) * TO_CO2 + co * TO_CO) * 0.012011 + hydrogen * TO_WATER
    return {"CO2": carbon - co, "CO": co, "H2O": water, "O2": left, "N2": NITROGEN * air}, air, released


def heat(gases, kelvin):
    return sum(mol * float(warmth(gas, kelvin)) for gas, mol in gases.items())


def cracker(hydrogen=USUAL_HYDROGEN, co_to_co2=CO_TO_CO2, dry=USUAL_OXYGEN, loss=LOSS):
    """Catalyst in t/min, steam in t/h, and the flue gas behind the boiler in thousand Nm³/h, wet and dry."""
    spent, bed = SHEET["spent_catalyst_temperature"] + ZERO, SHEET["regenerated_catalyst_temperature"] + ZERO
    coke = SHEET["coke_burned"] / 3.6
    gases, air, released = flame(hydrogen, co_to_co2, dry)
    brought = {"O2": air, "N2": NITROGEN * air}
    kept = released + COKE * (spent - 300) + heat(brought, AIR_K) - heat(gases, bed)
    catalyst = (coke * kept - loss) / (CATALYST * (bed - spent))
    # In the boiler any carbon monoxide burns to the end, with as much oxygen left as usual. Where the bed left its trace, the gas only cools.
    behind, boiler_air, released = gases, 0.0, 0.0
    if co_to_co2 > CO_TO_CO2:
        behind, all_air, everything = flame(hydrogen, 0.0, USUAL_OXYGEN)
        boiler_air, released = all_air - air, everything - flame(hydrogen, co_to_co2, dry)[2]
    given = heat(gases, SHEET["flue_gas_temperature"] + ZERO) - heat(behind, SHEET["boiler_outlet_temperature"] + ZERO)
    given += released + heat({"O2": boiler_air, "N2": NITROGEN * boiler_air}, AIR_K)
    steam = steam_kj_kg(SHEET["steam_pressure"] * 1e5 + ATMOSPHERE, SHEET["steam_temperature"] + ZERO)
    water = saturated(SHEET["feed_water_temperature"] + ZERO)[1] / 1000
    wet = sum(behind.values())
    volumes = [coke * mol * NM3 * 3.6 for mol in (wet, wet - behind["H2O"])]
    return [catalyst * 0.06, coke * given / (steam - water) * 3.6, *volumes]


NAMES = ("catalyst_circulation", "steam", "flue_gas_wet", "flue_gas_dry")
UNITS = dict(zip(NAMES, ("t/min", "t/h", "1000 Nm3/h", "1000 Nm3/h")))


def rows():
    """Law, rivals and variants: role, quantity, value, unit."""
    out = [("law", name, value, UNITS[name]) for name, value in zip(NAMES, cracker())]
    coke = SHEET["coke_burned"] / 60
    apart = SHEET["regenerated_catalyst_temperature"] - SHEET["spent_catalyst_temperature"]
    usual, burgas = float(np.median(ON_CATALYST)), float(np.median(BED - OUTLET))
    out.append(("rival_burgas", NAMES[0], coke / (usual / 100), "t/min"))
    out.append(("rival_scaled", NAMES[0], coke / (usual / 100 * apart / burgas), "t/min"))
    variants = {
        "least_hydrogen": {"hydrogen": float(HYDROGEN.min()) / 100},
        "most_hydrogen": {"hydrogen": float(HYDROGEN.max()) / 100},
        "half_monoxide": {"co_to_co2": 1.0, "dry": 0.0},
        "no_loss": {"loss": 0.0},
    }
    for name, change in variants.items():
        out += [(name, quantity, value, UNITS[quantity]) for quantity, value in zip(NAMES, cracker(**change))]
    return out


def after():
    """Once the answers were known: how much monoxide the printed circulation asks for, the steam that follows, and the first law over bed and boiler."""
    catalyst, steam = SHEET["catalyst_circulation"], SHEET["steam"]
    ratio = brentq(lambda x: cracker(co_to_co2=x, dry=0.0)[0] - catalyst, 0.01, 3.0)
    then = cracker(co_to_co2=ratio, dry=0.0)[1]
    print(f"monoxide per dioxide that gives {catalyst:.0f} t/min  {ratio:.4f}")
    print(f"steam with it, t/h  {then:.3f}  miss {100 * (then / steam - 1):+.2f} %")
    behind, air, released = flame(USUAL_HYDROGEN, 0.0, USUAL_OXYGEN)
    coke, spent = SHEET["coke_burned"] / 3.6, SHEET["spent_catalyst_temperature"]
    enthalpy = steam_kj_kg(SHEET["steam_pressure"] * 1e5 + ATMOSPHERE, SHEET["steam_temperature"] + ZERO) - saturated(SHEET["feed_water_temperature"] + ZERO)[1] / 1000
    parts = {
        "coke, burned to the end": coke * released,
        "hot coke and air": coke * (COKE * (spent + ZERO - 300) + heat({"O2": air, "N2": NITROGEN * air}, AIR_K)),
        "catalyst, printed": -catalyst / 0.06 * CATALYST * (SHEET["regenerated_catalyst_temperature"] - spent),
        "steam, printed": -steam / 3.6 * enthalpy,
        "gas behind the boiler": -coke * heat(behind, SHEET["boiler_outlet_temperature"] + ZERO),
        "loss of the bed, assumed": -LOSS,
    }
    for name, kw in parts.items():
        print(f"{name:26} {kw / 1000:+9.3f} MW")
    left = sum(parts.values())
    print(f"{'left over':26} {left / 1000:+9.3f} MW, {100 * left / parts['coke, burned to the end']:.2f} % of the coke's heat")
    print(f"coke on the catalyst, printed  {100 * SHEET['coke_burned'] / 60 / catalyst:.3f} wt%")


def main():
    lines = ["role\tquantity\tforecast\tunit"] + [f"{role}\t{quantity}\t{value:.4f}\t{unit}" for role, quantity, value, unit in rows()]
    text = "\n".join(lines) + "\n"
    if "--write" in sys.argv:
        POSTED.write_text(text, encoding="utf-8")
    elif "--check" in sys.argv:
        same = POSTED.read_text(encoding="utf-8") == text
        print(f"{len(lines) - 1} numbers calculated again, {'all the same' if same else 'NOT the same'}")
        sys.exit(not same)
    elif not {"--score", "--after"} & set(sys.argv):
        print(text, end="")
        print(f"# coke's hydrogen {USUAL_HYDROGEN:.4f}, dry oxygen {USUAL_OXYGEN:.5f}, air at {AIR_K - ZERO:.0f} degC")
        print(f"# steam {steam_kj_kg(SHEET['steam_pressure'] * 1e5 + ATMOSPHERE, SHEET['steam_temperature'] + ZERO):.2f} kJ/kg, water {saturated(SHEET['feed_water_temperature'] + ZERO)[1] / 1000:.2f} kJ/kg")
    if "--score" in sys.argv:
        for role, quantity, value, _ in rows():
            if quantity in SHEET:
                print(f"{role:16} {quantity:22} {value:8.3f} printed {SHEET[quantity]:8.3f} miss {100 * (value / SHEET[quantity] - 1):+7.2f} %")
    if "--after" in sys.argv:
        after()


if __name__ == "__main__":
    main()
