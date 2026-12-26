#!/usr/bin/env python3
"""The second calculation of a real turbine and its condenser in January and July (RC-33.81). It writes nothing.

    python3 scripts/plant/turbine_seasons_reference.py --check [--hours HOURS] [--table TABLE]

HOURS is tests/fixtures/plant/turbine_seasons_hours.tsv, the first hour of every twelve that the plant's charts show, with the settings above it. TABLE is
tests/fixtures/plant/turbine_seasons_forecast.tsv, what FORL foretold for these hours and stamped, with the numbers that it had learned from January above it.
`--check` calculates every number of TABLE once more. Exit 0 only if every temperature is within 0.01 K and every power within 1 in 1,000.

Water in the tubes is IAPWS SR6-08(2011) here and IF97 in FORL. FORL looks for the steam's temperature with the turbine inside the search. Here turbine and
condenser take turns until neither moves the other. The steam in the turbine is IF97 in both, written twice.
"""
import argparse
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from condenser_service_reference import BRASS, IN_SERVICE, ZERO, heat_capacity, rated_j_kg, saturated, settles
from gaps import greatest
from steam_turbine_reference import at, part

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
MONTHS = ("january", "july")
KELVIN = ("first_steam_k", "first_copy_k", "steam_k", "copy_k", "warm_k")
WATT = ("power_w", "line_w", "share_w")
COLUMNS = ["month", "mark", *KELVIN, *WATT]


def read(path):
    """The numbers above a table and its columns. Every number must be there and finite."""
    lines = Path(path).read_text(encoding="utf-8").splitlines()
    sets = {name: float(value) for name, value in (line.split(" ")[2:] for line in lines if line.startswith("# set "))}
    head, *rows = (line.split("\t") for line in lines if not line.startswith("#"))
    if not all(len(row) == len(head) and np.isfinite([float(cell) for cell in row[1:]]).all() for row in rows) or not np.isfinite(list(sets.values())).all():
        sys.exit(f"{Path(path).name} has a number that is missing or not finite")
    return sets, head, rows


def column(head, rows, name):
    return np.array([float(row[head.index(name)]) for row in rows])


def one_coefficient(w_k, cold, flow, heat):
    """The steam above a condenser that carries so many W for each kelvin of the mean logarithmic difference."""
    rise = heat / flow / heat_capacity(cold)
    rise = heat / flow / heat_capacity(cold + rise / 2)
    return cold - rise / np.expm1(-w_k * rise / heat)


def forecast(plant, learned, month, cold, steam):
    """Every number of the table for hours that lie side by side."""
    nothing_set = (IN_SERVICE, BRASS, 0.0)
    brings = steam * rated_j_kg()
    first, _ = settles(nothing_set, cold, plant["design_water"], brings)
    # The design's one coefficient, from the state that the paper prints.
    design_cold, design_steam = plant["design_cold"] + ZERO, plant["design_steam_temperature"] + ZERO
    heat = plant["design_steam"] * rated_j_kg()
    rise = heat / plant["design_water"] / heat_capacity(design_cold)
    rise = heat / plant["design_water"] / heat_capacity(design_cold + rise / 2)
    design = heat / rise * np.log((design_steam - design_cold) / (design_steam - design_cold - rise))

    flow = np.array([plant[f"{name}_water"] for name in month])
    before = [at(learned["before_pa_s_kg"] * kg_s, learned["before_k"]) for kg_s in steam]
    condenser = (learned["bundle"], BRASS, 0.0)

    def turbine(kelvin):
        """Power and power without friction down to the pressure of saturated steam, and the heat that the condensate leaves behind."""
        falls = [part("condensing", state, float(saturated(k)[0]), kg_s, full=plant["design_steam"]) for state, k, kg_s in zip(before, kelvin, steam, strict=True)]
        watt = np.array([fall.watt for fall in falls]) * learned["power"]
        ideal = np.array([fall.ideal for fall in falls])
        liquid = np.array([float(saturated(k)[1]) for k in kelvin])
        return watt, ideal, steam * (np.array([state.heat for state in before]) - liquid) - watt

    kelvin = first
    for _ in range(12):
        *_, heat = turbine(kelvin)
        last, (kelvin, warm) = kelvin, settles(condenser, cold, flow, heat)
        if greatest(np.abs(kelvin - last)) < 1e-7:
            break
    else:
        sys.exit("turbine and condenser do not settle")
    watt, ideal, heat = turbine(kelvin)
    return {
        "first_steam_k": first,
        "first_copy_k": one_coefficient(design, cold, plant["design_water"], brings),
        "steam_k": kelvin,
        "copy_k": one_coefficient(learned["copy_w_k"], cold, flow, heat),
        "warm_k": warm,
        "power_w": watt,
        "line_w": learned["line_w"] + learned["line_j_kg"] * steam,
        "share_w": learned["efficiency"] * ideal,
    }


def check(hours, table):
    plant, head, rows = read(hours)
    learned, told_head, told = read(table)
    same = told_head == COLUMNS and [row[:2] for row in rows] == [row[:2] for row in told] and len(rows) > 0
    if not same:
        print("NOT the same hours in both tables")
        return 1
    month = [row[0] for row in rows]
    mine = forecast(plant, learned, month, column(head, rows, "water_c") + ZERO, column(head, rows, "steam_t_h") / 3.6)
    theirs = {name: column(told_head, told, name) for name in KELVIN + WATT}
    kelvin = greatest(greatest(np.abs(mine[name] - theirs[name])) for name in KELVIN)
    watt = greatest(greatest(np.abs(mine[name] / theirs[name] - 1)) for name in WATT)
    print(f"{len(KELVIN) * len(rows)} temperatures: at most {kelvin:.1e} K apart, allowed 0.01")
    print(f"{len(WATT) * len(rows)} powers: at most {watt:.1e} apart, allowed 0.001")
    good = kelvin <= 0.01 and watt <= 1e-3
    print("the forecast is found again" if good else "NOT the same as the table")
    return 0 if good else 1


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--check", action="store_true", required=True)
    parser.add_argument("--hours", default=PLANT / "turbine_seasons_hours.tsv")
    parser.add_argument("--table", default=PLANT / "turbine_seasons_forecast.tsv")
    said = parser.parse_args()
    return check(said.hours, said.table)


if __name__ == "__main__":
    sys.exit(main())
