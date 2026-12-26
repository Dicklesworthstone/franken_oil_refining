#!/usr/bin/env python3
"""A delayed coker with closed element books, whose liquids get the hydrogen that coke and gas leave (RC-33.57).

    python3 scripts/plant/coker_unit_reference.py [--check | --show | --write]

A second calculation for `crates/forl-flowsheet/tests/coker_unit.rs`. Amounts are kilograms for 100 kg of feed. Every number comes from figures.tsv, from
the averages of eight residues in coker_residues_reference.tsv and from the cuts of Chevron's liquids in coker_cuts.tsv (read_coker_cuts.py), none from
FORL's code. The coker behind Leona gets its residue from crude_vacuum_reference.tsv, the second calculation of the vacuum tower, and its heat from the laws
and records of crude_refinery_reference.py. `--check` compares with tests/fixtures/plant/coker_unit_reference.tsv, `--show` prints the table and `--write`
writes it.
"""
import csv
import sys
from pathlib import Path
from statistics import fmean

sys.path.insert(0, str(Path(__file__).resolve().parent))
from coker_runs_reference import FIXTURES, PSI, figures, yields
from gaps import greatest  # noqa: E402

PATH = FIXTURES / "coker_unit_reference.tsv"
ALL = figures()
number = lambda case, quantity: float(ALL[case][quantity])
C, H, S, N = 12.011, 1.008, 32.06, 14.007
FORMULAS = {"hydrogen": (0, 2), "methane": (1, 4), "ethane": (2, 6), "propane": (3, 8), "c4": (4, 10), "c5": (5, 12), "c6_and_more": (6, 14), "olefins": (3, 6)}
PATENT = ("a", "b", "oil-a", "oil-b")
CUTS = ("gasoline", "diesel", "gas_oil")


def averages():
    """The eight residues' averages, rounded as the library holds them."""
    with open(FIXTURES / "coker_residues_reference.tsv", encoding="utf-8", newline="") as table:
        rows = {(r["case"], r["quantity"]): float(r["value"]) for r in csv.DictReader(table, delimiter="\t")}
    gas = {name: round(rows["average", f"gas_{name}_filled"], 2) for name in FORMULAS}
    return gas, round(rows["average", "coke_drawn"], 2), round(rows["average", "gas_drawn"], 2), round(rows["average", "hydrogen_per_carbon"], 3), round(rows["patent", "nitrogen_share"] / 100, 3)


GAS, SULFUR_COKE, SULFUR_GAS, HYDROGEN_PER_CARBON, NITROGEN_COKE = averages()


def two_liquids():
    """Specific gravity of the patent's gasoline and of its diesel with its gas oil, and the gasoline's sulfur as a part of theirs, averaged over the runs."""
    light, heavy, sulfur = [], [], []
    for run in PATENT:
        of = lambda quantity: number(f"us-6673234-{run}", quantity)
        behind = of("diesel") + of("gas_oil")
        light.append(of("gasoline_density"))
        heavy.append(behind / (of("diesel") / of("diesel_density") + of("gas_oil") / of("gas_oil_density")))
        sulfur.append(of("gasoline_sulfur") * behind / (of("diesel") * of("diesel_sulfur") + of("gas_oil") * of("gas_oil_sulfur")))
    return [round(fmean(each), 3) for each in (light, heavy, sulfur)]


def by_density(gravity):
    """Wt% of hydrogen in an oil: National Bureau of Standards, Miscellaneous Publication 97."""
    return 26.0 - 15.0 * gravity


def unit(made, feed, olefins=(3, 6)):
    """`made`: coke, gas and liquid in kg. `feed`: hydrogen, sulfur, nitrogen and metals in wt%. Returns kg of each element in each product."""
    metals = {e: feed[w] for e, w in (("Ni", "nickel"), ("V", "vanadium")) if w in feed}
    coke = {"S": feed["sulfur"] * SULFUR_COKE / 100, "N": feed["nitrogen"] * NITROGEN_COKE} | metals
    rest = made["coke"] - sum(coke.values())
    coke["H"] = rest * HYDROGEN_PER_CARBON * H / (C + HYDROGEN_PER_CARBON * H)
    coke["C"] = rest - coke["H"]

    sulfide = feed["sulfur"] * SULFUR_GAS / 100
    rest = made["gas"] - sulfide * (2 * H + S) / S
    formulas = FORMULAS | {"olefins": olefins}
    weight = sum(GAS[g] * (c * C + h * H) for g, (c, h) in formulas.items())
    carbon, hydrogen = (sum(GAS[g] * formulas[g][i] for g in GAS) * (C, H)[i] * rest / weight for i in (0, 1))
    gas = {"S": sulfide, "N": 0.0, "H": hydrogen + sulfide * 2 * H / S, "C": carbon}

    liquid = {e: feed[w] - coke[e] - gas[e] for e, w in (("H", "hydrogen"), ("S", "sulfur"), ("N", "nitrogen"))}
    liquid["C"] = made["liquid"] - sum(liquid.values())
    return {"coke": coke, "gas": gas, "liquid": liquid}


def divided(liquid, light, heavy):
    """The elements of two liquids of `light` and `heavy` kg, and by how many wt% of hydrogen both differ from oils of their densities."""
    naphtha, behind, part = two_liquids()
    total = light + heavy
    shift = (100 * liquid["H"] - light * by_density(naphtha) - heavy * by_density(behind)) / total
    share = 1 / (1 + heavy / (part * light))
    first = {"H": light * (by_density(naphtha) + shift) / 100, "S": share * liquid["S"], "N": share * liquid["N"]}
    first["C"] = light - sum(first.values())
    return first, {e: liquid[e] - first[e] for e in first}, shift


def leona():
    """The coker behind Leona's vacuum tower: 100 kg of residue at refinery 1's outlet (925 degF) and drum pressure (20 psig), and the unit's heat."""
    from crude_refinery_reference import COOLED, GRI, oil_heat, printed, sulfide
    from leona_reference import leona as assay
    from reformer_reference import RECORD, heat

    with open(FIXTURES / "crude_vacuum_reference.tsv", encoding="utf-8", newline="") as table:
        rows = {r["name"]: (r["unit"], float(r["value"])) for r in csv.DictReader(table, delimiter="\t") if r["place"] == "residue"}
    feed = {name: value for name, (unit, value) in rows.items() if unit == "wt%"}
    residue = printed("crude/leona-10")
    feed["nickel"] = feed["vanadium"] * residue["nickel"] / residue["vanadium"]
    case = ALL["tulsa-refinery-1"]
    made = yields(feed["carbon_residue"], float(case["drum_temperature_100F_below_feed"]) + 100, 20.0)
    products = unit(made, feed)
    naphtha, gas_oil, shift = divided(products.pop("liquid"), made["gasoline"], made["liquid"] - made["gasoline"])
    products |= {"naphtha": naphtha, "gas_oil": gas_oil}

    # Joules for 100 kg. An oil or a coke of these elements gives off Channiwala and Parikh's heat when it burns to CO2, liquid water, SO2 and N2.
    per_kg = {"C": 34.91e6 - 393510 / 0.012011, "H": 117.83e6 - 285830 / 0.002016, "S": 10.05e6 - 296810 / 0.03206, "N": -1.51e6, "Ni": 0.0, "V": 0.0}
    bound = lambda elements: sum(per_kg[e] * kg for e, kg in elements.items())
    kilograms = {int(name[4:]): value for name, (unit_, value) in rows.items() if name.startswith("cut_")}
    whole = sum(value for unit_, value in rows.values() if unit_ == "kg/h")
    cuts = assay()
    into = 0.0
    for i, kg in kilograms.items():
        into += 100 * kg / whole * oil_heat(cuts[i]["specific_gravity"], (cuts[i]["low"] + cuts[i]["high"]) / 2)(COOLED)
    held = {"H": feed["hydrogen"], "S": feed["sulfur"], "N": feed["nitrogen"], "Ni": feed["nickel"], "V": feed["vanadium"]}
    into += bound(held | {"C": 100 - sum(held.values())})

    light, behind, _ = two_liquids()
    records = nasa()
    # Graphite's heat capacity as a line between 300 and 700 K, and what it takes from 25 degC to the products' temperature.
    ends = [heat(records["C(gr)", t], t)[0] / 0.012011 for t in (300, 700)]
    line = lambda t: ends[0] + (ends[1] - ends[0]) * (t - 300) / 400
    warm = made["coke"] * line((COOLED + 298.15) / 2) * (COOLED - 298.15)
    warm += made["gasoline"] * oil_heat(light, 125.0)(COOLED) + (made["liquid"] - made["gasoline"]) * oil_heat(behind, 371.0)(COOLED)
    out = warm + sum(bound(products[p]) for p in ("coke", "naphtha", "gas_oil"))
    names = {"hydrogen": "H2", "methane": "P1", "ethane": "P2", "propane": "P3", "c4": "P4", "c5": "P5", "c6_and_more": "P6"}
    of = {g: [0.0, 0.0, *GRI[lump]] if lump in GRI else RECORD[lump] for g, lump in names.items()} | {"olefins": records["C3H6,propylene", COOLED]}
    # Kilomoles of each gas, from the carbon that they hold together.
    kmol = products["gas"]["C"] / C / sum(GAS[g] * FORMULAS[g][0] for g in GAS)
    out += sum(1e3 * kmol * GAS[g] * heat(of[g], COOLED)[1] for g in GAS)
    out += 1e3 * products["gas"]["S"] / S * heat(sulfide(), COOLED)[1]

    found = {("leona", "carbon_residue"): feed["carbon_residue"], ("leona", "shift"): shift, ("leona", "duty"): (out - into) / 1e8}
    weights = {"coke": made["coke"], "gas": made["gas"], "naphtha": made["gasoline"], "gas_oil": made["liquid"] - made["gasoline"]}
    for product, kg in weights.items():
        found["leona", product] = kg
        for e, held in products[product].items():
            found["leona", f"{product}_{e}"] = 100 * held / kg
    return found


def nasa():
    """The terms of NASA's record of a species around a temperature."""
    with open(FIXTURES / "heat_records.tsv", encoding="utf-8", newline="") as table:
        rows = list(csv.DictReader(table, delimiter="\t"))
    terms = lambda r: [float(r[c]) for c in ("a1", "a2", "a3", "a4", "a5", "a6", "a7", "b1")]
    wanted = [("C(gr)", 300), ("C(gr)", 700), ("C3H6,propylene", 311.0)]
    return {(name, t): next(terms(r) for r in rows if r["name"] == name and float(r["low"]) <= t <= float(r["high"])) for name, t in wanted}


def feed_of(case):
    held = ALL[case]
    return {w: float(held[w]) if w in held else 0.0 for w in ("hydrogen", "sulfur", "nitrogen")}


def patent(run):
    """What the liquids of one run of the patent hold by their densities, and what the unit gives them with the run's own yields."""
    case = f"us-6673234-{run}"
    weights = {cut: number(case, cut) for cut in CUTS}
    measured = sum(weights[c] * by_density(number(case, f"{c}_density")) for c in CUTS) / sum(weights.values())
    made = {p: number(case, p) for p in ("coke", "gas", "liquid")}
    found = unit(made, feed_of(case))
    return measured, 100 * found["liquid"]["H"] / made["liquid"], found, made


def chevron(outlet, pressure, hydrogen, olefins=(3, 6)):
    made = yields(number("tulsa-final-chevron", "carbon_residue"), outlet, pressure)
    feed = {"hydrogen": hydrogen, "sulfur": number("tulsa-fluid-3", "sulfur"), "nitrogen": number("tulsa-fluid-3", "nitrogen")}
    found = unit(made, feed, olefins)
    return 100 * found["liquid"]["H"] / made["liquid"], found, made


def cuts():
    """{(cut, quantity): [(run, value)]} of Chevron's liquids at the lower pressure."""
    found = {}
    with open(FIXTURES / "coker_cuts.tsv", encoding="utf-8", newline="") as table:
        for row in csv.DictReader(table, delimiter="\t"):
            found.setdefault((row["cut"], row["quantity"]), []).append((row["run"], float(row["value"])))
    return found


def specific(api):
    return 141.5 / (131.5 + api)


def liquids(weights, gravities):
    """Wt% of hydrogen in the sum of cuts, by their weights and °API."""
    return sum(weights[c] * by_density(specific(gravities[c])) for c in weights) / sum(weights.values())


def table():
    found = {}
    low, high = (number("tulsa-final", f"outlet_{n}") for n in ("low", "high"))
    psig, middle = number("tulsa-final", "pressure_low"), (low + high) / 2
    hydrogen, total = number("tulsa-fluid-3", "hydrogen"), number("tulsa-fluid-3", "total")

    held, elements, made = chevron(middle, psig, hydrogen)
    for product, parts in elements.items():
        found["chevron", product] = made[product]
        for e, kg in parts.items():
            found["chevron", f"{product}_{e}"] = 100 * kg / made[product]
    found["chevron", "foretold"] = held
    found["chevron", "foretold_low"], found["chevron", "foretold_high"] = chevron(low, psig, hydrogen)[0], chevron(high, psig, hydrogen)[0]
    found["chevron", "foretold_ethylene"], found["chevron", "foretold_butene"] = (chevron(middle, psig, hydrogen, o)[0] for o in ((2, 4), (4, 8)))
    found["chevron", "foretold_to_100"] = chevron(middle, psig, 100 * hydrogen / total)[0]

    misses, ratios = [], []
    for run in PATENT:
        measured, by_unit, parts, weights = patent(run)
        misses.append(by_unit - measured)
        ratios.append(measured / number(f"us-6673234-{run}", "hydrogen"))
        found[f"patent-{run}", "measured"], found[f"patent-{run}", "unit"] = measured, by_unit
        found[f"patent-{run}", "gas_H"] = 100 * parts["gas"]["H"] / weights["gas"]
        residue = number(f"us-6673234-{run}", "carbon_residue")
        if residue >= 16:  # where the yields' law begins
            case = f"us-6673234-{run}"
            own = yields(residue, 1.8 * number(case, "outlet") + 32, gauge(case))
            found[f"patent-{run}", "unit_own_yields"] = 100 * unit(own, feed_of(case))["liquid"]["H"] / own["liquid"]
    found["patent", "miss"] = fmean(m * m for m in misses) ** 0.5
    found["patent", "ratio"] = fmean(ratios)
    found["chevron", "rival_feed"], found["chevron", "rival_copy"] = hydrogen, fmean(ratios) * hydrogen
    found["chevron", "rival_copy_to_100"] = fmean(ratios) * 100 * hydrogen / total

    read = cuts()
    names = list(dict.fromkeys(cut for cut, _ in read))
    weight = {c: fmean(v for _, v in read[c, "weight"]) for c in names}
    gravity = {c: fmean(v for _, v in read[c, "gravity"]) for c in names}
    for c in names:
        found[f"chevron-{c}", "weight"], found[f"chevron-{c}", "gravity"] = weight[c], gravity[c]
        found[f"chevron-{c}", "hydrogen"] = by_density(specific(gravity[c]))
    found["chevron", "measured"], found["chevron", "measured_liquid"] = liquids(weight, gravity), sum(weight.values())
    # The weights carry no run's name, but their temperatures come in the order of the runs' numbers.
    order = ("1", "2a", "4", "5", "13", "14")
    each = [liquids({c: read[c, "weight"][n][1] for c in names}, {c: dict(read[c, "gravity"])[run] for c in names}) for n, run in enumerate(order)]
    for run, value in zip(order, each):
        found[f"chevron-run-{run}", "measured"] = value
    for name in ("foretold", "rival_feed", "rival_copy"):
        found["miss", name] = found["chevron", name] - found["chevron", "measured"]
    for name, value in zip(("naphtha_gravity", "behind_gravity", "naphtha_sulfur"), two_liquids()):
        found["patent", name] = value
    found |= leona()
    return "case\tquantity\tvalue\n" + "".join(f"{case}\t{quantity}\t{value:.6f}\n" for (case, quantity), value in found.items())


def gauge(case):
    """The patent's pressure in psig, read as a gauge pressure like in coker_runs_reference.py."""
    return number(case, "drum_pressure") / PSI


def main():
    text = table()
    if "--write" in sys.argv[1:]:
        PATH.write_text(text, encoding="utf-8")
    elif "--show" in sys.argv[1:]:
        print(text, end="")
    else:
        rows = lambda t: {tuple(line.split("\t")[:2]): float(line.split("\t")[2]) for line in t.splitlines()[1:]}
        kept, found = rows(PATH.read_text(encoding="utf-8")), rows(text)
        apart = greatest(abs(kept[k] - found[k]) for k in kept) if kept.keys() == found.keys() else float("inf")
        print(f"{len(kept)} numbers, at most {apart:.1e} apart")
        sys.exit(int(not apart < 1e-6))


if __name__ == "__main__":
    main()
