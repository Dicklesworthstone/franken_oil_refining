#!/usr/bin/env python3
"""A cracker's chimney and the bed of its regenerator, calculated a second time, and tests/fixtures/plant/cracker_chimney_reference.tsv.

    python3 scripts/plant/cracker_chimney_reference.py [--check | --show]

A second calculation for `crates/forl-flowsheet/tests/cracker_chimney.rs` (RC-33.59). It foretells the sulfur dioxide and the bed of six runs of commercial
crackers (US 4,153,535) with the coke's share of the sulfur that RC-33.58 had, compares two base lines and a pilot plant with it, and makes the average of
the plants that the library has held since. Every measured number comes from figures.tsv and cracker_runs.tsv, none from FORL's code. The gases are those of
GRI-Mech 3.0 and NASA's sulfur dioxide. `--check` compares with the file, `--show` prints the table and writes nothing.
"""
import csv
import sys
from collections import defaultdict
from math import exp, log
from pathlib import Path
from statistics import fmean, median

FIXTURES = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
PATH = FIXTURES / "cracker_chimney_reference.tsv"
CARBON, HYDROGEN, SULFUR = 12.011, 1.008, 32.06
R = 8.314462618
POUND, SHORT_TON, BARREL = 0.45359237, 907.18474, 0.158987
OXYGEN_IN_AIR, DRY_AIR = 0.209476, 28.9651159  # NASA CEA, the record "Air"
RUNS = (55, 56, 57, 58, 59, 60)
PLAIN = (55, 57, 59)
# In 100 of the feed's sulfur: hydrogen sulfide, all liquids and coke, as RC-33.58 left them, and the number in FORL's older example.
FORETOLD, RIVAL = (42.254, 54.496, 3.25), 15.0
GASOLINE, CYCLE_OILS = 4.612, 49.884

# GRI-Mech 3.0 (from Cantera 3.2.0): a1 to a6 below 1000 K and above.
GRI = {
    "CO2": ((2.35677352, 0.00898459677, -7.12356269e-06, 2.45919022e-09, -1.43699548e-13, -48371.9697), (3.85746029, 0.00441437026, -2.21481404e-06, 5.23490188e-10, -4.72084164e-14, -48759.166)),
    "CO": ((3.57953347, -0.00061035368, 1.01681433e-06, 9.07005884e-10, -9.04424499e-13, -14344.086), (2.71518561, 0.00206252743, -9.98825771e-07, 2.30053008e-10, -2.03647716e-14, -14151.8724)),
    "H2O": ((4.19864056, -0.0020364341, 6.52040211e-06, -5.48797062e-09, 1.77197817e-12, -30293.7267), (3.03399249, 0.00217691804, -1.64072518e-07, -9.7041987e-11, 1.68200992e-14, -30004.2971)),
    "N2": ((3.298677, 0.0014082404, -3.963222e-06, 5.641515e-09, -2.444854e-12, -1020.8999), (2.92664, 0.0014879768, -5.68476e-07, 1.0097038e-10, -6.753351e-15, -922.7977)),
    "O2": ((3.78245636, -0.00299673416, 9.84730201e-06, -9.68129509e-09, 3.24372837e-12, -1063.94356), (3.28253784, 0.00148308754, -7.57966669e-07, 2.09470555e-10, -2.16717794e-14, -1088.45772)),
}


def table(name):
    with open(FIXTURES / name, encoding="utf-8", newline="") as file:
        return list(csv.DictReader(file, delimiter="\t"))


def figures():
    found = defaultdict(dict)
    for row in table("figures.tsv"):
        if row["case"].startswith("cracker/") and row["quantity"]:
            try:
                found[row["case"].removeprefix("cracker/")][row["quantity"]] = float(row["printed"].replace(",", ""))
            except ValueError:
                pass
    return found


SAID = figures()
# NASA's record of sulfur dioxide, as heat_records.py copied it.
SO2 = sorted((float(r["low"]), [float(r[k]) for k in ("a1", "a2", "a3", "a4", "a5", "a6", "a7", "b1")]) for r in table("heat_records.tsv") if r["name"] == "SO2")
assert len(SO2) == 2


def enthalpy(gas, t):
    """J/mol with the heat of formation."""
    if gas == "SO2":
        a = SO2[t > 1000][1]
        return R * (-a[0] / t + a[1] * log(t) + a[7] + sum(a[2 + k] * t ** (k + 1) / (k + 1) for k in range(5)))
    a = GRI[gas][t > 1000]
    return R * (a[5] + sum(a[k] * t ** (k + 1) / (k + 1) for k in range(5)))


def half(low, high, below):
    for _ in range(80):
        middle = (low + high) / 2
        low, high = (middle, high) if below(middle) else (low, middle)
    return (low + high) / 2


def run(number, share=FORETOLD[2], density=None, air_k=None, loss_kw=1500.0, moisture=0.0, gas_k=None):
    """One commercial run by the hour, from its gas analysis back to the coke and on to the bed."""
    of, plant, card = SAID[f"us-4153535-{number}"], SAID["pashikanti"], SAID["ali-rohani"]
    density = density or 1000 * plant["feed_gravity"]
    air_k = air_k or plant["air_temperature"] + 273.15
    total = of["feed_rate"] * BARREL * density / 24
    fresh = total / of["throughput_ratio"]
    burnt = fresh * of["feed_sulfur"] / 100 * share / 100 / SULFUR
    air = of["combustion_air"] * POUND * (1 - moisture) / DRY_AIR
    part = {gas: of[f"flue_{name}"] / 100 for gas, name in (("CO2", "carbon_dioxide"), ("CO", "carbon_monoxide"), ("O2", "oxygen"))}
    dry = ((1 - OXYGEN_IN_AIR) * air + burnt) / (1 - sum(part.values()))
    gas = {name: dry * value for name, value in part.items()} | {"SO2": burnt, "N2": (1 - OXYGEN_IN_AIR) * air}
    gas["H2O"] = 2 * (OXYGEN_IN_AIR * air - gas["CO2"] - gas["CO"] / 2 - gas["O2"] - burnt)
    hydrogen = 2 * HYDROGEN * gas["H2O"]
    coke = CARBON * (gas["CO2"] + gas["CO"]) + hydrogen + SULFUR * burnt
    stripper = (of["stripping_temperature"] - 32) / 1.8 + 273.15
    catalyst = of["catalyst_circulation"] * SHORT_TON * 60
    brought = 1000 * air * (OXYGEN_IN_AIR * enthalpy("O2", air_k) + (1 - OXYGEN_IN_AIR) * enthalpy("N2", air_k))
    brought += 1000 * coke * card["coke_heat_capacity"] * (stripper - 298.15) - 3.6e6 * loss_kw

    def colder(bed):
        kept = 1000 * sum(kmol * enthalpy(name, gas_k or bed) for name, kmol in gas.items())
        return kept + 1000 * catalyst * card["catalyst_heat_capacity"] * (bed - stripper) < brought

    return {
        "sulfur_dioxide": 1e6 * burnt / dry,
        "bed": half(600.0, 2000.0, colder) - 273.15,
        "coke": 100 * coke / fresh,
        "coke_hydrogen": 100 * hydrogen / coke,
        "catalyst_to_oil": catalyst / total,
    }


def share_of(number):
    """The share of the feed's sulfur that a measured ppm means. The ppm are a fraction linear in the share, so two of them give it."""
    of = SAID[f"us-4153535-{number}"]
    fresh = of["feed_rate"] * BARREL * 1000 * SAID["pashikanti"]["feed_gravity"] / 24 / of["throughput_ratio"]
    nitrogen = (1 - OXYGEN_IN_AIR) * of["combustion_air"] * POUND / DRY_AIR
    listed = (of["flue_carbon_dioxide"] + of["flue_carbon_monoxide"] + of["flue_oxygen"]) / 100
    y = of["flue_sulfur_dioxide"] / 1e6
    # y = s (1 - listed) / (nitrogen + s)
    burnt = y * nitrogen / (1 - listed - y)
    return 100 * burnt * SULFUR / (fresh * of["feed_sulfur"] / 100)


def rms(values):
    values = list(values)
    return fmean(v * v for v in values) ** 0.5


def factor(ratios):
    return exp(rms(log(r) for r in ratios))


def mean_and_spread(values):
    logs = [log(v) for v in values]
    middle = fmean(logs)
    return exp(middle), exp((sum((v - middle) ** 2 for v in logs) / (len(logs) - 1)) ** 0.5)


def calculate():
    out = {}
    plant = SAID["pashikanti"]
    hot = plant["air_temperature"] + 273.15 + 50
    copy = median(float(row["bed_c"]) for row in table("cracker_runs.tsv"))
    beds = {n: (SAID[f"us-4153535-{n}"]["bed_temperature"] - 32) / 1.8 for n in RUNS}
    ppm = {n: SAID[f"us-4153535-{n}"]["flue_sulfur_dioxide"] for n in RUNS}
    for n in RUNS:
        case, usual = f"run-{n}", run(n)
        out |= {(case, name): value for name, value in usual.items()}
        out[case, "sulfur_share"] = share_of(n)
        out[case, "sulfur_dioxide_by_denser_feed"] = run(n, density=1000 * plant["feed_gravity"] + 30)["sulfur_dioxide"] - usual["sulfur_dioxide"]
        for name, change in (("bed_by_hotter_air", {"air_k": hot}), ("bed_by_no_loss", {"loss_kw": 0.0}), ("bed_by_more_loss", {"loss_kw": 5000.0}), ("bed_by_wet_air", {"moisture": 0.05})):
            out[case, name] = run(n, **change)["bed"] - usual["bed"]
    for n in (59, 60):  # the patent also prints how hot the gas is above these beds
        above = (SAID[f"us-4153535-{n}"]["cyclone_inlet_temperature"] - 32) / 1.8 + 273.15
        out[f"run-{n}", "bed_by_hot_gas"] = run(n, gas_k=above)["bed"] - out[f"run-{n}", "bed"]
    out["miss", "bed"] = rms(out[f"run-{n}", "bed"] - beds[n] for n in RUNS)
    out["miss", "bed_rival"] = rms(copy - beds[n] for n in RUNS)
    chimney = lambda share: factor(run(n, share)["sulfur_dioxide"] / ppm[n] for n in PLAIN)
    out["miss", "sulfur_dioxide"] = chimney(FORETOLD[2])
    out["miss", "sulfur_dioxide_rival"] = chimney(RIVAL)

    slurry = 100 * plant["bottoms_flow"] * plant["bottoms_sulfur"] / (plant["feed_flow"] * plant["feed_sulfur"])
    api = 141.5 / plant["bottoms_gravity"] - 131.5
    law = SAID["lake-charles"]
    out["plant", "sulfur_in_slurry"], out["plant", "slurry_gravity"] = slurry, api
    out["base-line", "lake_charles"] = lake = slurry * law["slurry_sulfur_factor"] + api * law["slurry_gravity_factor"] - law["constant_taken_off"]
    out["base-line", "lake_charles_in_fractions"] = fractions = 100 * (slurry / 100 * law["slurry_sulfur_factor"] + api * law["slurry_gravity_factor"] - law["constant_taken_off"])
    out["base-line", "alma"] = alma = slurry * SAID["alma"]["slurry_sulfur_factor"]

    pilot = [SAID["healy-hertwig"][f"sulfur_in_{name}"] for name in ("gas", "liquid", "coke")]
    laboratory = [fmean(SAID[f"niper-658-{n}"][f"sulfur_in_{name}"] for n in range(1, 15)) for name in ("liquid", "coke")]
    out["miss", "split"] = rms(a - b for a, b in zip(FORETOLD, pilot, strict=True))
    out["miss", "split_rival"] = rms(a - b for a, b in zip([100 - sum(laboratory), *laboratory], pilot, strict=True))

    # The average of the plants, and what it does.
    gulf = SAID["us-3997430-raw"]
    unit = mean_and_spread([share_of(n) for n in PLAIN])[0]
    share, spread = mean_and_spread([unit, lake, alma, gulf["sulfur_in_flue_gas"]])
    out["plants", "patent"], out["plants", "share"], out["plants", "spread"] = unit, share, spread
    out["plants", "hydrogen_sulfide"] = 100 - GASOLINE - CYCLE_OILS - share
    out["plants", "share_in_fractions"], out["plants", "spread_in_fractions"] = mean_and_spread([unit, fractions, alma, gulf["sulfur_in_flue_gas"]])
    held = round(share, 2)
    sour = 100 - GASOLINE - CYCLE_OILS - held
    there = [gulf[f"sulfur_in_{name}"] for name in ("hydrogen_sulfide", "gasoline", "cycle_oil", "flue_gas")]
    out["miss", "gulf_with_plants_share"] = rms(a - b for a, b in zip((sour, GASOLINE, CYCLE_OILS, held), there, strict=True))
    out["miss", "sulfur_dioxide_with_plants_share"] = chimney(held)

    # Leona's two vacuum gas oils together, from RC-33.54.
    tower = defaultdict(dict)
    for row in table("crude_vacuum_reference.tsv"):
        tower[row["place"]][row["name"]] = (float(row["value"]), row["unit"])
    oils = [tower[place] for place in ("light_gas_oil", "heavy_gas_oil")]
    out["leona", "sulfur"] = brought = sum(sum(v for v, unit in oil.values() if unit == "kg/h") * oil["sulfur"][0] for oil in oils) / 1e5
    out["leona", "sulfur_burnt"] = brought * held / 100
    out["leona", "sulfur_as_hydrogen_sulfide"] = brought * sour / 100
    return out


def main():
    lines = ["case\tquantity\tvalue"] + [f"{case}\t{quantity}\t{value:.9g}" for (case, quantity), value in calculate().items()]
    text = "\n".join(lines) + "\n"
    if "--show" in sys.argv:
        print(text, end="")
    elif "--check" in sys.argv:
        same = PATH.read_text(encoding="utf-8") == text
        print(f"{len(lines) - 1} numbers, {'the same as in the table' if same else 'NOT the same as in the table'}")
        sys.exit(int(not same))
    else:
        PATH.write_text(text, encoding="utf-8")
        print(f"{len(lines) - 1} numbers written")


if __name__ == "__main__":
    main()
