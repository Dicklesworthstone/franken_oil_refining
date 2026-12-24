#!/usr/bin/env python3
"""The coke of a catalytic cracker from its own heat balance, calculated a second time, and tests/fixtures/plant/cracker_unit_reference.tsv.

    python3 scripts/plant/cracker_unit_reference.py [--check | --show | --write]

A second calculation for `crates/forl-flowsheet/tests/cracker_unit.rs` (RC-33.60). A cracker burns as much coke as it takes to warm, boil and crack its oil,
to warm its steam and to heat its air to the flue gas that leaves. The heat of cracking follows from heats of formation: gases by NASA's records, oils and
coke by the heating value of Channiwala and Parikh. It is held against 35 runs of the cracker in Burgas (cracker_runs.tsv) and against a second plant
(Pashikanti 2011). Every measured number comes from the tables in tests/fixtures/plant, none from FORL's code. The case `leona` is the cracker of
`examples/crude_refinery.rs` behind the vacuum tower of crude_vacuum_reference.tsv. The cases `if-` say what moves the answer and judge nothing.

Everything is in J for one kilogram of feed unless a name says otherwise.
"""
import csv
import sys
from collections import defaultdict
from math import log, sqrt
from pathlib import Path
from statistics import fmean, median

FIXTURES = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
PATH = FIXTURES / "cracker_unit_reference.tsv"
R, ZERO, BTU_LB = 8.314462618, 273.15, 2326.0
C, H, S, N = 0.012011, 0.001008, 0.03206, 0.014007  # kg/mol
OXYGEN_IN_AIR, LITERS = 0.209476, 22.414  # NASA CEA, the record "Air"; a mole of gas at 0 degC and one atmosphere
# J that a kilogram of an element brings to an oil or a coke: its heating value plus the heat of formation of what it burns to.
BOUND = {"C": 34.91e6 - 393510 / C, "H": 117.83e6 - 285830 / (2 * H), "S": 10.05e6 - 296810 / S, "N": -1.51e6}
# Name in the second plant's analysis: NASA's record, atoms of carbon, hydrogen and sulfur, and the group that a refinery reports.
GASES = {
    "h2": ("H2", 0, 2, 0, "dry_gas"),
    "c1": ("CH4", 1, 4, 0, "dry_gas"),
    "c2": ("C2H6", 2, 6, 0, "dry_gas"),
    "c2=": ("C2H4", 2, 4, 0, "dry_gas"),
    "c3": ("C3H8", 3, 8, 0, "c3"),
    "c3=": ("C3H6,propylene", 3, 6, 0, "c3"),
    "nc4": ("C4H10,n-butane", 4, 10, 0, "c4"),
    "ic4": ("C4H10,isobutane", 4, 10, 0, "c4"),
    "ic4=": ("C4H8,isobutene", 4, 8, 0, "c4"),
    "c2-c4=": ("C4H8,cis2-buten", 4, 8, 0, "c4"),
    "t2-c4=": ("C4H8,tr2-butene", 4, 8, 0, "c4"),
    "c5=": ("C5H10,1-pentene", 5, 10, 0, "c4"),
    "h2s": ("H2S", 0, 2, 1, "sour"),
}
STRANGERS = {"n2": 0.0280134, "co": 0.0280101, "co2": 0.0440095}  # come with the catalyst from the regenerator


def table(name):
    with open(FIXTURES / name, encoding="utf-8", newline="") as file:
        return list(csv.DictReader(file, delimiter="\t", quoting=csv.QUOTE_NONE))


def figures():
    found = defaultdict(dict)
    for row in table("figures.tsv"):
        if row["case"].startswith("cracker/") and row["quantity"]:
            try:
                found[row["case"].removeprefix("cracker/")][row["quantity"]] = float(row["printed"].replace(",", ""))
            except ValueError:
                pass
    return found


SAID, RUNS = figures(), [{k: float(v) for k, v in row.items() if k != "date"} for row in table("cracker_runs.tsv")]
RECORDS = defaultdict(list)
for _row in table("heat_records.tsv"):
    RECORDS[_row["name"]].append((float(_row["high"]), [float(_row[k]) for k in ("a1", "a2", "a3", "a4", "a5", "a6", "a7", "b1")]))


def enthalpy(name, t):
    """J/mol with the heat of formation."""
    a = next(terms for high, terms in RECORDS[name] if t <= high)
    return R * (-a[0] / t + a[1] * log(t) + a[7] + sum(a[2 + k] * t ** (k + 1) / (k + 1) for k in range(5)))


def liquid(gravity, t):
    """NBS Miscellaneous Publication 97, equation 5, above 25 degC."""
    g = min(max(gravity, 0.64), 1.0)
    above = lambda f: BTU_LB * (0.388 * (f - 32) + 0.000225 * (f * f - 1024)) / sqrt(g)
    return above(1.8 * (t - ZERO) + 32) - above(77.0)


def vapor(gravity, t):
    """The same with equation 6."""
    return liquid(gravity, t) + BTU_LB * (110.9 - 0.09 * (1.8 * (t - ZERO) + 32)) / min(max(gravity, 0.64), 1.0)


def second_plants_gas():
    """kg/h of each molecule that the second plant's cracker makes, from three streams and their analyses."""
    plant, made = SAID["pashikanti"], defaultdict(float)
    for stream in ("dry_gas", "sour_gas", "lpg"):
        part = {k.removeprefix(stream + "_"): v for k, v in plant.items() if k.startswith(stream + "_") and k != stream + "_flow"}
        pentenes = [k for k in part if k.endswith("c5=")]
        part["c5="] = sum(part.pop(k) for k in pentenes)
        weigh = {g: STRANGERS[g] if g in STRANGERS else weight(g) for g in part}
        whole = sum(part[g] * weigh[g] for g in part)
        for g, share in part.items():
            if g not in STRANGERS:
                made[g] += plant[stream + "_flow"] * share * weigh[g] / whole
    return made


def weight(gas):
    _, c, h, s, _ = GASES[gas]
    return c * C + h * H + s * S


GAS = second_plants_gas()


def of_group(group):
    """Parts by weight of a group."""
    there = {g: GAS[g] for g in GASES if GASES[g][4] == group}
    return {g: kg / sum(there.values()) for g, kg in there.items()}


def gas_heat(gas, t):
    """Heat that a kilogram of a gas holds beyond the oil that it came from: its record less the law's heat of formation of its elements."""
    name, c, h, s, _ = GASES[gas]
    return (enthalpy(name, t) - c * C * BOUND["C"] - h * H * BOUND["H"] - s * S * BOUND["S"]) / weight(gas)


class Case:
    """One cracker: temperatures in K, amounts in kg for a kilogram of feed, air in mol."""

    def __init__(self, gas, liquids, feed_gravity, feed_k, outlet_k, flue_k, coke_hydrogen, steam, steam_k, air_k, air=None, oxygen_left=None):
        self.gas, self.liquids, self.feed_gravity, self.feed_k, self.outlet_k, self.flue_k = gas, liquids, feed_gravity, feed_k, outlet_k, flue_k
        self.coke_hydrogen, self.steam, self.steam_k, self.air_k, self.air, self.oxygen_left = coke_hydrogen, steam, steam_k, air_k, air, oxygen_left
        self.lost = 0.0

    def change(self, **new):
        other = Case.__new__(Case)
        other.__dict__ = self.__dict__ | new
        return other

    def oil(self):
        return sum(kg for kg, _ in self.liquids)

    def warm_air(self):
        """What a mole of air takes up on its way."""
        parts = (("O2", OXYGEN_IN_AIR), ("N2", 1 - OXYGEN_IN_AIR))
        return sum(x * (enthalpy(name, self.flue_k) - enthalpy(name, self.air_k)) for name, x in parts)

    def fixed(self):
        """What leaves less what comes, without coke."""
        out = sum(kg * gas_heat(g, self.outlet_k) for g, kg in self.gas.items())
        out += sum(kg * vapor(gravity, self.outlet_k) for kg, gravity in self.liquids)
        out += self.steam / (2 * H + 0.015999) * (enthalpy("H2O", self.outlet_k) - enthalpy("H2O", self.steam_k))
        out += self.lost - liquid(self.feed_gravity, self.feed_k)
        return out + (self.air * self.warm_air() if self.air else 0.0)

    def burnt(self):
        """What a kilogram of coke gives."""
        carbon, water = (1 - self.coke_hydrogen) / C, self.coke_hydrogen / (2 * H)
        oxygen = carbon + water / 2
        t = self.flue_k
        given = (1 - self.coke_hydrogen) * BOUND["C"] + self.coke_hydrogen * BOUND["H"]
        given -= carbon * enthalpy("CO2", t) + water * enthalpy("H2O", t) - oxygen * enthalpy("O2", t)
        if self.air is None:  # as much air as leaves the measured oxygen in the dry flue gas
            each = (1 - OXYGEN_IN_AIR) / OXYGEN_IN_AIR
            left = self.oxygen_left * (carbon + each * oxygen) / (1 - self.oxygen_left * (1 + each))
            given -= (oxygen + left) / OXYGEN_IN_AIR * self.warm_air()
        return given

    def coke(self, more=0.0):
        """kg, with `more` J that each kilogram of gasoline and cycle oils holds beyond the law."""
        return (self.fixed() + more * self.oil()) / self.burnt()

    def more(self, coke):
        """J that each kilogram of gasoline and cycle oils must hold beyond the law for that coke."""
        return (self.burnt() * coke - self.fixed()) / self.oil()

    def cracking(self, coke, more=0.0):
        """Heat of cracking at the riser's outlet."""
        t = self.outlet_k
        out = sum(kg * gas_heat(g, t) for g, kg in self.gas.items()) + sum(kg * (vapor(gravity, t) + more) for kg, gravity in self.liquids)
        return out + coke * 1000 * SAID["ali-rohani"]["coke_heat_capacity"] * (t - 298.15) - vapor(self.feed_gravity, t)


def burgas(run):
    plant, feed = SAID["pashikanti"], 1000 * run["feed_t_h"]
    gas = {g: run[group] / 100 * part for group in ("dry_gas", "c3", "c4") for g, part in of_group(group).items()}
    light, middle, heavy = (plant[f"{name}_gravity"] for name in ("naphtha", "light_cycle_oil", "bottoms"))
    liquids = [(run["naphtha"] / 100, light), (run["light_cycle_oil"] / 100, middle), (run["heavy_cycle_oil"] / 100, middle), (run["slurry"] / 100, heavy)]
    density = fmean(SAID[f"burgas-{when}"]["feed_density"] for when in ("2022-09", "2022-10"))
    steam = (run["stripping_steam_kg_h"] + run["lift_steam_kg_h"]) / feed
    kelvin = {name: run[f"{name}_c"] + ZERO for name in ("feed", "outlet", "dilute")}
    air = 1e6 * run["air_nm3_h"] / LITERS / 1e3 / feed
    return Case(gas, liquids, density, kelvin["feed"], kelvin["outlet"], kelvin["dilute"], run["coke_hydrogen"] / 100, steam, plant["steam_temperature"] + ZERO, plant["air_temperature"] + ZERO, air=air)


def second_plant():
    of = SAID["pashikanti"]
    feed = of["feed_flow"]
    liquids = [(of[f"{name}_flow"] / feed, of[f"{name}_gravity"]) for name in ("naphtha", "light_cycle_oil", "bottoms")]
    kelvin = {name: of[f"{name}_temperature"] + ZERO for name in ("feed", "outlet", "bed", "steam", "air")}
    steam = (of["riser_steam"] + of["stripping_steam"]) / feed
    return Case({g: kg / feed for g, kg in GAS.items()}, liquids, of["feed_gravity"], kelvin["feed"], kelvin["outlet"], kelvin["bed"], of["authors_coke_hydrogen"] / 100, steam, kelvin["steam"], kelvin["air"], oxygen_left=of["flue_gas_o2"] / 100)


def if_other():
    """What moves the number and both plants' coke. The second plant's own inputs stay, but for the gas."""
    coke, percent = [run["coke"] / 100 for run in RUNS], [run["coke"] for run in RUNS]
    first, second = [burgas(run) for run in RUNS], second_plant()
    by_formula = lambda gas, swaps: {swaps.get(g, g): sum(kg for h, kg in gas.items() if swaps.get(h, h) == swaps.get(g, g)) for g in gas}
    butenes = {g: "ic4=" for g in ("c2-c4=", "t2-c4=")}
    paraffins = {"c2=": "c2", "c3=": "c3", "ic4=": "nc4", "c2-c4=": "nc4", "t2-c4=": "nc4", "c5=": "nc4"}
    olefins = {"c2": "c2=", "c3": "c3=", "nc4": "ic4=", "ic4": "ic4="}
    denser = lambda case: case.change(liquids=[(kg, gravity + 0.05) for kg, gravity in case.liquids])
    # 1.5 MW over a feed in t/h, for a kilogram.
    changes = {
        "as-judged": (first, second),
        "1.5-mw-lost": ([case.change(lost=1.5e6 * 3.6 / run["feed_t_h"]) for case, run in zip(first, RUNS, strict=True)], second),
        "air-50-k-hotter": ([case.change(air_k=case.air_k + 50) for case in first], second),
        "steam-50-k-hotter": ([case.change(steam_k=case.steam_k + 50) for case in first], second),
        "products-0.05-denser": ([denser(case) for case in first], second),
        "oxygen-instead-of-air": ([case.change(air=None, oxygen_left=second.oxygen_left) for case in first], second),
    }
    for name, swaps in (("butenes-as-isobutene", butenes), ("gas-as-paraffins", paraffins), ("gas-as-olefins", olefins)):
        changes[name] = ([case.change(gas=by_formula(case.gas, swaps)) for case in first], second.change(gas=by_formula(second.gas, swaps)))
    out = {}
    for name, (cases, other) in changes.items():
        more = [case.more(kg) for case, kg in zip(cases, coke, strict=True)]
        found = [100 * case.coke(others(more, i)) for i, case in enumerate(cases)]
        out[f"if-{name}", "more"] = median(more) / 1e3
        out[f"if-{name}", "miss"] = 100 * rms(a / b - 1 for a, b in zip(found, percent, strict=True))
        out[f"if-{name}", "second_coke"] = 100 * other.coke(median(more))
    return out


SULFUR = {"hydrogen_sulfide": 41.164, "gasoline": 4.612, "cycle_oils": 49.884, "coke": 4.34}  # RC-33.59, in 100 of the feed's
NITROGEN_IN_COKE = 98.13


def leona(more):
    """The refinery's cracker: 1 kg of both vacuum gas oils of Leona together, on the medians of the 35 runs."""
    from crude_refinery_reference import COOLED, oil_heat
    from leona_reference import leona as assay

    rows = [r for r in table("crude_vacuum_reference.tsv") if r["place"] in ("light_gas_oil", "heavy_gas_oil")]
    by_place = {p: {r["name"]: float(r["value"]) for r in rows if r["place"] == p} for p in ("light_gas_oil", "heavy_gas_oil")}
    of_oil = ("hydrogen", "sulfur", "nitrogen", "vanadium", "carbon_residue")
    kg_h = {p: sum(v for k, v in held.items() if k not in of_oil) for p, held in by_place.items()}
    whole = sum(kg_h.values())
    feed = {q: sum(kg_h[p] * by_place[p][q] for p in kg_h) / whole / 100 for q in of_oil[:4]}
    residue = {r["quantity"]: float(r["printed"].replace(",", "")) for r in table("figures.tsv") if r["case"] == "crude/leona-10" and r["quantity"] in ("nickel", "vanadium")}
    feed["nickel"] = feed["vanadium"] * residue["nickel"] / residue["vanadium"]
    feed["carbon"] = 1 - sum(feed.values())
    cuts, heavy = assay(), {}
    for held in by_place.values():
        for name, kg in held.items():
            if name.startswith("cut_"):
                heavy[int(name[4:])] = heavy.get(int(name[4:]), 0.0) + kg
    gravity = sum(heavy.values()) / sum(kg / cuts[i]["specific_gravity"] for i, kg in heavy.items())

    plant = SAID["pashikanti"]
    middle = lambda q: median(run[q] for run in RUNS)
    gas = {g: middle(group) / 100 * part for group in ("dry_gas", "c3", "c4") for g, part in of_group(group).items()}
    gas["h2s"] = SULFUR["hydrogen_sulfide"] / 100 * feed["sulfur"] * weight("h2s") / S
    burnt_sulfur, burnt_nitrogen = SULFUR["coke"] / 100 * feed["sulfur"], NITROGEN_IN_COKE / 100 * feed["nitrogen"]
    rest = 1 - sum(gas.values()) - burnt_sulfur - burnt_nitrogen - feed["nickel"] - feed["vanadium"]
    behind = sum(middle(q) for q in ("light_cycle_oil", "heavy_cycle_oil", "slurry"))
    part = middle("naphtha") / (middle("naphtha") + behind)
    outlet, flue = middle("outlet_c") + ZERO, middle("dilute_c") + ZERO
    steam = median((run["stripping_steam_kg_h"] + run["lift_steam_kg_h"]) / 1e3 / run["feed_t_h"] for run in RUNS)
    held, left = middle("coke_hydrogen") / 100, plant["flue_gas_o2"] / 100
    air_k, steam_k, preheat = plant["air_temperature"] + ZERO, plant["steam_temperature"] + ZERO, middle("feed_c") + ZERO

    def smoke(coke):
        """mol of what leaves the regenerator, with the air that leaves the oxygen."""
        made = {"CO2": coke * (1 - held) / C, "H2O": coke * held / (2 * H), "SO2": burnt_sulfur / S, "N2": burnt_nitrogen / (2 * N)}
        need = made["CO2"] + made["H2O"] / 2 + made["SO2"]
        # left = (x air - need) / (CO2 + SO2 + N2 + air - need)
        air = (need + left * (made["CO2"] + made["SO2"] + made["N2"] - need)) / (OXYGEN_IN_AIR - left)
        made["O2"] = OXYGEN_IN_AIR * air - need
        made["N2"] += (1 - OXYGEN_IN_AIR) * air
        return made, air

    def bound(kg):
        return sum(kg.get(e, 0.0) * BOUND[e] for e in BOUND)

    air_heat = lambda air, t: air * (OXYGEN_IN_AIR * enthalpy("O2", t) + (1 - OXYGEN_IN_AIR) * enthalpy("N2", t))
    water = steam / (2 * H + 0.015999)

    def heavier(coke):
        """What leaves less what comes, J: an oil's elements count at its heat of formation."""
        made, air = smoke(coke)
        oils = {"C": -coke * (1 - held), "H": -coke * held, "S": -burnt_sulfur, "N": -burnt_nitrogen}
        out = sum(kg * gas_heat(g, outlet) for g, kg in gas.items()) + bound(oils)
        for share, density in ((part, plant["naphtha_gravity"]), (1 - part, plant["light_cycle_oil_gravity"])):
            out += share * (rest - coke) * (vapor(density, outlet) + more)
        out += sum(mol * enthalpy(g, flue) for g, mol in made.items()) - air_heat(air, air_k)
        return out + water * (enthalpy("H2O", outlet) - enthalpy("H2O", steam_k)) - liquid(gravity, preheat)

    # It is a straight line in the coke.
    ends = heavier(0.0), heavier(0.05)
    coke = 0.05 * ends[0] / (ends[0] - ends[1])
    made, air = smoke(coke)

    fuel = {"C": C, "H": H, "S": S}
    in_gas = {e: sum(kg * n * fuel[e] / weight(g) for g, kg in gas.items() for n in [GASES[g][1 + "CHS".index(e)]]) for e in fuel}
    liquids = {
        "C": feed["carbon"] - in_gas["C"] - coke * (1 - held),
        "H": feed["hydrogen"] - in_gas["H"] - coke * held,
        "S": feed["sulfur"] - in_gas["S"] - burnt_sulfur,
        "N": feed["nitrogen"] - burnt_nitrogen,
    }
    all_liquids = sum(liquids.values())
    light = part * all_liquids
    by_density = lambda density: (26 - 15 * density) / 100
    first, last = by_density(141.5 / (131.5 + SAID["us-5770046"]["naphtha_api"])), by_density(plant["light_cycle_oil_gravity"])
    shift = (liquids["H"] - light * first - (all_liquids - light) * last) / all_liquids
    gasoline = {"H": light * (first + shift), "S": SULFUR["gasoline"] / 100 * feed["sulfur"], "N": 0.0}
    gasoline["C"] = light - gasoline["H"] - gasoline["S"]
    cycle_oils = {e: liquids[e] - gasoline[e] for e in liquids}

    # What the unit gives off when all but its flue gas is cooled and its feed comes cold.
    into = sum(kg / whole * oil_heat(cuts[i]["specific_gravity"], (cuts[i]["low"] + cuts[i]["high"]) / 2)(COOLED) for i, kg in heavy.items())
    into += bound({"C": feed["carbon"], "H": feed["hydrogen"], "S": feed["sulfur"], "N": feed["nitrogen"]})
    into += air_heat(air, air_k) + water * enthalpy("H2O", steam_k)
    out = sum(kg / weight(g) * enthalpy(GASES[g][0], COOLED) for g, kg in gas.items())
    for product, density in ((gasoline, plant["naphtha_gravity"]), (cycle_oils, plant["light_cycle_oil_gravity"])):
        out += bound(product) + sum(product.values()) * (liquid(density, COOLED) + more)
    out += sum(mol * enthalpy(g, flue) for g, mol in made.items()) + water * enthalpy("H2O(L)", COOLED)
    metals = feed["nickel"] + feed["vanadium"]
    out += metals * 1e3 * SAID["ali-rohani"]["catalyst_heat_capacity"] * (COOLED - 298.15)

    found = {"feed": whole / 1e3, "feed_gravity": gravity, "coke": 100 * (coke + burnt_sulfur + burnt_nitrogen), "shift": 100 * shift, "duty": (out - into) / 1e3}
    cracked = sum(kg * gas_heat(g, outlet) for g, kg in gas.items()) - vapor(gravity, outlet) + coke * 1e3 * SAID["ali-rohani"]["coke_heat_capacity"] * (outlet - 298.15)
    cracked += sum(share * (rest - coke) * (vapor(density, outlet) + more) for share, density in ((part, plant["naphtha_gravity"]), (1 - part, plant["light_cycle_oil_gravity"])))
    found["heat_of_cracking"] = cracked / 1e3
    molar = {"CO2": C + 2 * 0.015999, "H2O": 2 * H + 0.015999, "SO2": S + 2 * 0.015999, "N2": 2 * N, "O2": 2 * 0.015999}
    weights = {"gas": sum(gas.values()), "gasoline": light, "cycle_oils": all_liquids - light, "flue_gas": sum(mol * molar[g] for g, mol in made.items()), "steam": steam, "metals": metals}
    weights["air"] = air * (OXYGEN_IN_AIR * molar["O2"] + (1 - OXYGEN_IN_AIR) * molar["N2"])
    found |= {name: 100 * kg for name, kg in weights.items()}
    found |= {f"flue_gas_{g}": 100 * mol * molar[g] / weights["flue_gas"] for g, mol in made.items()}
    for name, product in (("gas", in_gas), ("gasoline", gasoline), ("cycle_oils", cycle_oils)):
        found |= {f"{name}_{e}": 100 * kg / weights[name] for e, kg in product.items()}
    return {("leona", quantity): value for quantity, value in found.items()}


def leona_with_gri(more):
    """The same with GRI-Mech 3.0's records of hydrogen, methane, ethane and propane, which FrankenSim carries and FORL uses. For propane they are 838 J/mol
    above NASA's at the riser's outlet, and only that record matters here."""
    from crude_refinery_reference import GRI

    names = {"H2": "H2", "P1": "CH4", "P2": "C2H6", "P3": "C3H8"}
    before = dict(RECORDS)
    RECORDS.update({names[k]: [(1000.0, [0.0, 0.0, *terms])] for k, terms in GRI.items()})
    try:
        found = leona(more)
    finally:
        RECORDS.update(before)
    wanted = ("coke", "duty", "heat_of_cracking", "gas", "gasoline", "cycle_oils", "flue_gas", "air")
    return {("leona-gri", quantity): found["leona", quantity] for quantity in wanted}


def rms(values):
    values = list(values)
    return sqrt(fmean(v * v for v in values))


def others(values, i):
    return median(values[:i] + values[i + 1 :])


def judged():
    out, cases = {}, [burgas(run) for run in RUNS]
    coke = [run["coke"] / 100 for run in RUNS]
    printed = [run["heat_of_reaction_kj_kg"] for run in RUNS]
    heats = {r: SAID["han-chung"][f"{r}_heat"] for r in ("gas_oil_to_gasoline", "gas_oil_to_gas", "gas_oil_to_coke", "gasoline_to_gas")}
    lumps = lambda run: (heats["gas_oil_to_gasoline"] * run["naphtha"] + heats["gas_oil_to_gas"] * (run["dry_gas"] + run["c3"] + run["c4"]) + heats["gas_oil_to_coke"] * run["coke"]) / 100
    more = [case.more(kg) for case, kg in zip(cases, coke, strict=True)]
    number = median(more)
    for i, (run, case) in enumerate(zip(RUNS, cases, strict=True)):
        name = f"run-{int(run['run'])}"
        out[name, "heat_of_cracking"] = case.cracking(coke[i]) / 1e3
        out[name, "coke"] = 100 * case.coke()
        out[name, "more"] = more[i] / 1e3
        out[name, "coke_with_others"] = 100 * case.coke(others(more, i))
        out[name, "heat_of_cracking_with_more"] = case.cracking(coke[i], number) / 1e3
    column = lambda quantity: [out[f"run-{int(run['run'])}", quantity] for run in RUNS]
    percent = [100 * kg for kg in coke]
    against = lambda found, there: 100 * rms(a / b - 1 for a, b in zip(found, there, strict=True))
    out["miss", "heat_of_cracking"] = against(column("heat_of_cracking"), printed)
    out["miss", "heat_of_cracking_lumps"] = against([lumps(run) for run in RUNS], printed)
    out["miss", "coke"] = against(column("coke"), percent)
    out["miss", "coke_copy"] = against([others(percent, i) for i in range(len(percent))], percent)
    out["miss", "coke_with_others"] = against(column("coke_with_others"), percent)
    out["miss", "heat_of_cracking_with_more"] = against(column("heat_of_cracking_with_more"), printed)
    out["mean", "heat_of_cracking_with_more"] = fmean(column("heat_of_cracking_with_more"))
    out["mean", "heat_of_cracking"], out["mean", "heat_of_cracking_printed"] = fmean(column("heat_of_cracking")), fmean(printed)
    out["mean", "heat_of_cracking_lumps"] = fmean(lumps(run) for run in RUNS)
    out["mean", "coke"], out["mean", "coke_printed"] = fmean(column("coke")), fmean(percent)
    out["number", "more"], out["number", "more_low"], out["number", "more_high"] = number / 1e3, min(more) / 1e3, max(more) / 1e3

    second = second_plant()
    there = [SAID[f"pashikanti-day-{day}"]["coke"] for day in range(1, 7)]
    out["second", "coke_printed"], out["second", "coke_copy"] = fmean(there), median(percent)
    out["second", "coke"], out["second", "coke_with_more"] = 100 * second.coke(), 100 * second.coke(number)
    out["second", "more"] = second.more(out["second", "coke_printed"] / 100) / 1e3
    out["second", "heat_of_cracking"] = second.cracking(second.coke()) / 1e3
    out["second", "heat_of_cracking_with_more"] = second.cracking(second.coke(number), number) / 1e3
    whole = 1e3 * round(number / 1e3)
    return out | if_other() | leona(whole) | leona_with_gri(whole)


def main():
    lines = ["case\tquantity\tvalue"] + [f"{case}\t{quantity}\t{value:.9g}" for (case, quantity), value in judged().items()]
    text = "\n".join(lines) + "\n"
    if "--write" in sys.argv:
        PATH.write_text(text, encoding="utf-8")
        print(f"{len(lines) - 1} numbers written")
    elif "--show" in sys.argv:
        print(text, end="")
    else:
        same = PATH.read_text(encoding="utf-8") == text
        print(f"{len(lines) - 1} numbers, {'the same as in the table' if same else 'NOT the same as in the table'}")
        sys.exit(int(not same))


if __name__ == "__main__":
    main()
