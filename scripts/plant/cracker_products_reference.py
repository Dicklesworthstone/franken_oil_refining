#!/usr/bin/env python3
"""What a catalytic cracker leaves in its products, calculated a second time, and tests/fixtures/plant/cracker_products_reference.tsv.

    python3 scripts/plant/cracker_products_reference.py [--check | --show]

A second calculation for `crates/forl-flowsheet/tests/cracker_products.rs` (RC-33.58). The laws are set on one industrial plant (Pashikanti 2011) and on the
average of fourteen feeds in a laboratory bed (NIPER-658, Table IV). They foretell a gas oil in Gulf's riser, six feeds of Petro-Canada, and the hydrogen in
three liquids of that laboratory. Every number comes from figures.tsv and cracker_runs.tsv, none from FORL's code. `--check` compares with the file, `--show`
prints the table and writes nothing.
"""
import csv
import sys
from collections import defaultdict
from math import exp
from pathlib import Path
from statistics import fmean, median

FIXTURES = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
PATH = FIXTURES / "cracker_products_reference.tsv"
HYDROGEN, CARBON, NITROGEN, OXYGEN, SULFUR = 1.008, 12.011, 14.007, 15.999, 32.06
INERT = {"n2": 2 * NITROGEN, "co": CARBON + OXYGEN, "co2": CARBON + 2 * OXYGEN, "h2s": 2 * HYDROGEN + SULFUR}
# Carbon and hydrogen atoms of each gas by the name that the plant's sheet gives it.
ATOMS = {"h2": (0, 2), "c1": (1, 4), "c2": (2, 6), "c2=": (2, 4), "c3": (3, 8), "c3=": (3, 6), "nc4": (4, 10), "ic4": (4, 10), "ic4=": (4, 8),
         "c2-c4=": (4, 8), "t2-c4=": (4, 8), "c2-c5=": (5, 10), "t2-c5=": (5, 10)}
FEEDS = ("raw", "hydrotreated-1", "hydrotreated-2", "hydrotreated-3", "tar-sands", "hydrocracker-bottoms")
MEASURED_LIQUIDS = (1, 4, 6)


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


def rms(ours, theirs):
    return fmean((a - b) ** 2 for a, b in zip(ours, theirs, strict=True)) ** 0.5


def weight(gas):
    carbon, hydrogen = ATOMS[gas]
    return carbon * CARBON + hydrogen * HYDROGEN


def calculate():
    said = figures()
    plant, law = said["pashikanti"], said["crackability"]
    bed = [said[f"niper-658-{n}"] for n in range(1, 15)]
    out = {}

    # Sulfur and nitrogen of the plant, in 100 of the feed's.
    def part(stream, element, times):
        return 100 * plant[f"{stream}_flow"] * plant[f"{stream}_{element}"] / (plant["feed_flow"] * plant[f"feed_{element}"]) * times

    sulfur = {stream: part(stream, "sulfur", 1) for stream in ("naphtha", "light_cycle_oil", "bottoms")}
    out["bed", "sulfur_in_coke"] = coke = fmean(row["sulfur_in_coke"] for row in bed)
    out["bed", "sulfur_in_liquid"] = fmean(row["sulfur_in_liquid"] for row in bed)
    out["bed", "sulfur_in_hydrogen_sulfide"] = 100 - coke - out["bed", "sulfur_in_liquid"]
    out["bed", "nitrogen_in_liquid"] = fmean(row["nitrogen_in_liquid"] for row in bed)
    sour = {name.removeprefix("sour_gas_"): value for name, value in plant.items() if name.startswith("sour_gas_") and name != "sour_gas_flow"}
    sour_weight = sum(share * (INERT[gas] if gas in INERT else weight(gas)) for gas, share in sour.items())
    sour_sulfur = plant["sour_gas_flow"] * sour["h2s"] * SULFUR / sour_weight
    out["plant", "sulfur_in_hydrogen_sulfide"] = 10_000 * sour_sulfur / (plant["feed_flow"] * plant["feed_sulfur"])
    out["plant", "sulfur_found"] = sum(sulfur.values()) + out["plant", "sulfur_in_hydrogen_sulfide"]
    assert out["plant", "sulfur_found"] > 100, "the plant's sheet closes, and the rule asks for its own coke"
    out["law", "sulfur_in_gasoline"] = sulfur["naphtha"]
    out["law", "sulfur_in_cycle_oil"] = sulfur["light_cycle_oil"] + sulfur["bottoms"]
    out["law", "sulfur_in_coke"] = coke
    out["law", "sulfur_in_hydrogen_sulfide"] = hydrogen_sulfide = 100 - sum(sulfur.values()) - coke
    out["law", "light_cycle_oil_sulfur"] = 100 * plant["light_cycle_oil_sulfur"] / plant["feed_sulfur"]
    out["law", "heavy_cycle_oil_sulfur"] = 100 * plant["bottoms_sulfur"] / plant["feed_sulfur"]
    out["law", "nitrogen_in_coke"] = 100 - sum(part(stream, "nitrogen", 1) for stream in sulfur)
    out["law", "coke_hydrogen"] = coke_hydrogen = median(float(row["coke_hydrogen"]) for row in table("cracker_runs.tsv"))

    # The gas: both streams in the proportion of their flows, without what came with the catalyst and without hydrogen sulfide.
    kmol = defaultdict(float)
    for stream in ("dry_gas", "lpg"):
        shares = {name.removeprefix(stream + "_"): value for name, value in plant.items() if name.startswith(stream + "_") and name != stream + "_flow"}
        together = sum(share * (INERT[gas] if gas in INERT else weight(gas)) for gas, share in shares.items())
        for gas, share in shares.items():
            if gas not in INERT:
                kmol[ATOMS[gas]] += plant[f"{stream}_flow"] * share / together
    for (carbon, hydrogen), amount in kmol.items():
        out["gas", f"c{carbon}h{hydrogen}"] = 100 * amount / sum(kmol.values())
    gas_weight = sum(amount * (c * CARBON + h * HYDROGEN) for (c, h), amount in kmol.items())
    out["gas", "hydrogen"] = gas_hydrogen = 100 * sum(amount * h * HYDROGEN for (_, h), amount in kmol.items()) / gas_weight

    # Conversion at the most gasoline.
    def conversion(hydrogen):
        assert law["hydrogen_low"] <= hydrogen <= law["hydrogen_high"]
        return law["most"] / (1 + law["factor"] * exp(-law["steepness"] * hydrogen))

    for feed in FEEDS:
        density = said[f"us-7591939-{feed}"]["feed_density"]
        out[f"us-7591939-{feed}", "conversion"] = conversion(law["hydrogen_at_no_density"] - law["hydrogen_per_density"] * density)

    # What gas, hydrogen sulfide and coke leave of the hydrogen, 100 kg of feed.
    for number in MEASURED_LIQUIDS:
        row = bed[number - 1]
        yields = {name: row[name] for name in ("gas", "gasoline", "light_cycle_oil", "heavy_cycle_oil", "coke")}
        whole = sum(yields.values())
        gas, burnt = 100 * yields["gas"] / whole, 100 * yields["coke"] / whole
        sour_kg = hydrogen_sulfide / 100 * row["feed_sulfur"] * INERT["h2s"] / SULFUR
        left = row["feed_hydrogen"] - (gas - sour_kg) * gas_hydrogen / 100 - sour_kg * 2 * HYDROGEN / INERT["h2s"] - burnt * coke_hydrogen / 100
        out[f"niper-658-{number}", "liquid_hydrogen"] = 100 * left / (100 - gas - burnt)

    # The scores.
    ours = [out["law", f"sulfur_in_{name}"] for name in ("hydrogen_sulfide", "gasoline", "cycle_oil", "coke")]
    gulf = [said["us-3997430-raw"][f"sulfur_in_{name}"] for name in ("hydrogen_sulfide", "gasoline", "cycle_oil", "flue_gas")]
    three = lambda four: [four[0], four[1] + four[2], four[3]]
    rival = [out["bed", f"sulfur_in_{name}"] for name in ("hydrogen_sulfide", "liquid", "coke")]
    ace = [said[f"us-7591939-{feed}"]["conversion"] for feed in FEEDS]
    law_says = [out[f"us-7591939-{feed}", "conversion"] for feed in FEEDS]
    liquid = [out[f"niper-658-{n}", "liquid_hydrogen"] for n in MEASURED_LIQUIDS]
    there = [bed[n - 1]["liquid_hydrogen"] for n in MEASURED_LIQUIDS]
    from_raw = lambda six: [value - six[0] for value in six[1:]]
    out["miss", "conversion"] = rms(from_raw(law_says), from_raw(ace))
    out["miss", "conversion_rival"] = rms([0] * 5, from_raw(ace))
    out["miss", "conversion_absolute"] = rms(law_says, ace)
    out["miss", "sulfur"] = rms(ours, gulf)
    out["miss", "sulfur_without_coke"] = rms(ours[:3], gulf[:3])
    out["miss", "sulfur_of_three"] = rms(three(ours), three(gulf))
    out["miss", "sulfur_of_three_rival"] = rms(rival, three(gulf))
    raw = said["us-7591939-raw"]
    for name, value in (("light_cycle_oil_sulfur", out["law", "light_cycle_oil_sulfur"]), ("heavy_cycle_oil_sulfur", out["law", "heavy_cycle_oil_sulfur"]),
                        ("sulfur_in_gasoline", out["law", "sulfur_in_gasoline"])):
        out["miss", name] = 100 * (value / raw[name] - 1)
    out["miss", "hydrogen"] = rms(liquid, there)
    out["miss", "hydrogen_rival"] = rms([bed[n - 1]["feed_hydrogen"] for n in MEASURED_LIQUIDS], there)

    # Leona's two vacuum gas oils together, from RC-33.54.
    tower = defaultdict(dict)
    for row in table("crude_vacuum_reference.tsv"):
        tower[row["place"]][row["name"]] = (float(row["value"]), row["unit"])
    kg = {place: sum(value for value, unit in tower[place].values() if unit == "kg/h") for place in ("light_gas_oil", "heavy_gas_oil")}
    mixed = {element: sum(kg[p] * tower[p][element][0] for p in kg) / sum(kg.values()) for element in ("hydrogen", "sulfur")}
    brought = sum(kg.values()) * mixed["sulfur"] / 1e5  # t/h
    out["leona", "conversion"] = conversion(mixed["hydrogen"])
    out["leona", "sulfur"] = brought
    out["leona", "sulfur_as_hydrogen_sulfide"] = brought * hydrogen_sulfide / 100
    out["leona", "sulfur_burnt"] = brought * coke / 100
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
