#!/usr/bin/env python3
"""The heat that crosses the border of FORL's refinery, calculated a second time without FORL (RC-33.89).

    python3 scripts/plant/site_balance_reference.py [--check] [--table TABLE]  the first hour, as in tests/fixtures/plant/site_balance_reference.tsv
    python3 scripts/plant/site_balance_reference.py --day DAY.tsv[.gz] [--hours N]  a refinery's day, or its first hours: each line, the sum, exchangers and reboilers
    python3 scripts/plant/site_balance_reference.py --faults DAY.tsv[.gz]      a kilowatt is planted in each group of rows, and each transfer loses one end
    python3 scripts/plant/site_balance_reference.py --beside DAY.tsv[.gz]      told: what other water for the boilers would do in the first hour
    python3 scripts/plant/site_balance_reference.py --write DAY.tsv[.gz]       write site_balance_reference.tsv

`DAY` is what `crates/forl-flowsheet/examples/crude_state.rs` prints.

What differs from FORL's way:
- Which streams cross the border is read from the ends that the file's header gives them, and not from a list of names.
- Gas from its pipe, air from outside and the smoke of every chimney get their heat from the records of `own_gas_reference.py`, at the temperature that stands
  beside them. Water that comes from outside or is let out follows IAPWS SR1-86, typed anew in `amine_reference.py`. The mains' steam is IF97, typed anew in
  `steam_turbine_reference.py`.
- The brine's heat comes from the water and the temperatures of the desalter's streams.
- Power, walls, motors and the tower are added up from the rows of the machines, the pumps, the fires and the units, and not from the border's own.
- The feeds of both columns come out of `reformer_drum_reference.py` and `crude_refinery_reference.py`, with their own flash, from the streams before them. No
  number of FORL's columns or exchangers goes in. How much passes is found by halving, where FORL draws a line through two guesses.
- What steam's reboilers take, and the condensers over them give, is worked out anew for those three columns, for the gas plant's two towers by
  `gas_plant_unit_reference.py` from the raw gas and both oils, and for the regenerator behind the hydrotreater from the test's steam for a gallon of solvent.

What is the same: the network's enthalpies of liquids that leave the site, which the network's own second calculations check, and the published laws themselves.
The fired heaters' duties are the file's too, and what a unit's coolers give to the tower follows from them. So a duty that is too large by a megawatt opens no
gap here, and neither does a reboiler that takes too much steam. Others hold the heaters: `check_state.py` ("heats") those of the two crude towers against their columns' own trays, `own_gas_reference.py` those of the coker, the
cracker and the gas oil's reactor, with the reboiler of the own gas circuit, `naphtha_treater_reference.py` both of the naphtha's, and `tests/heaters_per_barrel.rs` the reformer's four.

A balance can close and still be wrong: it proves that each heat has a giver and a taker, and not how much it is. Exits 1 if a line, the sum or an exchanger is
further away than the rule allows.
"""

import argparse
import gzip
import math
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
from scipy.optimize import brentq

sys.path.insert(0, str(Path(__file__).resolve().parent))
import crude_refinery_reference as crude  # noqa: E402
import gas_plant_unit_reference as gas_plant  # noqa: E402
import own_gas_reference as own  # noqa: E402
import preheat_train_reference as train  # noqa: E402
import pumps_reference as pumps  # noqa: E402
import reformer_drum_reference as reformate  # noqa: E402
import steam_turbine_reference as turbine  # noqa: E402
from gaps import greatest, sized  # noqa: E402
from light_column_reference import Mixture  # noqa: E402

PATH = own.PLANT / "site_balance_reference.tsv"
HOUR, STEAM_KG = 3600.0, own.STEAM / 1000
# As the rule has it, of what all fires burn: how far a line may be away, how far the sum may be open, and how large each kind of named line may get. A line
# without a limit could take in any mistake.
LINE, SUM, NAMED = 1e-6, 1e-7, 1e-3
HEAT, KELVIN = 1e-6, 1e-4  # of the heat that the gas before the pressure-swing unit takes, and K
COOLED, NEAREST, PLACES = 311.0, 15.0, 20
DUTY = 1e-6  # of itself: how far the duty of a reboiler or a condenser may be away
# The reboilers that the mains' steam heats, but for the own gas circuit's, which `own_gas_reference.py` holds, and the condensers over them.
DUTIES = (
    "DEHEXANIZER/reboiler", "STABILIZER/reboiler", "SPLITTER/reboiler", "GASPLANT/desorber.20", "GASPLANT/stabilizer.20", "REGENERATOR/reboiler",
    "DEHEXANIZER/condenser", "STABILIZER/condenser", "SPLITTER/condenser", "GASPLANT/stabilizer.1",
)
# What the gas plant's second calculation calls the network's lumps. The others have the same name there.
SUBSTANCES = {
    "H2": "hydrogen", "CH4": "methane", "C2H6": "ethane", "C3H8": "propane", "C4H10": "n-butane", "C5H12": "n-pentane", "C6H14": "n-hexane",
    "H2S": "hydrogen sulfide",
}
AIR_K, PIPE_K = own.AIR_K, own.FIRED
WARMTH = {
    ("heavy-reformate", "STABILIZER-feed"): "STEAM/to.STABILIZER-feed",
    ("diesel", "STABILIZER-feed"): "STEAM/to.STABILIZER-feed",
    ("diesel", "DEHEXANIZER-feed"): "STEAM/to.DEHEXANIZER-feed",
    ("kerosene", "PSA-gas"): "STEAM/to.PSA-gas",
}
# Steam that comes from the boilers' mains: inside the border.
STEAMS = {"feed.tower-steam": "TOWER", "feed.vacuum-steam": "VACUUM", "feed.cracker-steam": "CRACKER", "feed.natural-gas-and-steam": "SMR"}
TOLD = {  # how the state file calls a stream that the border names otherwise
    "in.crude": "feed.crude", "in.crude-water": "feed.crude-water", "in.furnace-gas": "feed.furnace-gas", "in.naphtha-to-be-treated,-a-copy": "feed.NAPHTHATREATER-naphtha",
}


# ---------------------------------------------------------------------------------------------------------------------------
# The border
# ---------------------------------------------------------------------------------------------------------------------------
def border(day, heat, ends):
    """Every line in J: what comes, what leaves, and what has a name because FORL still gives or loses it. Keys as in the state file where it has the line."""
    boiling = lambda t: own.liquid_j_kg(t)
    zero = own.liquid_water(own.START) / STEAM_KG - boiling(own.START)  # J/kg between the network's ledger and the boilers' law
    into, out, named = {}, {}, {}
    gas = lambda name, water=True: {g: n for g, n in day.some(name, "amount.").items() if water or g != "H2O"}

    for name in ends["in"]:
        stated = day(name, "enthalpy")
        if name in STEAMS:
            unit = STEAMS[name]
            kelvin, dry = day(name, "temperature"), gas(name, False)
            kg = day(name, "amount.H2O") * STEAM_KG
            law = kg * (zero + turbine.at(day(f"STEAM/to.{unit}", "main_pressure"), kelvin).heat)
            named[f"steam-records-{unit}"] = stated - heat.gas(dry, kelvin) - law
            if dry:
                into["natural-gas"] = heat.gas(dry, PIPE_K)
        elif name in ("feed.cracker-air", "feed.air"):
            place = "cracker" if name == "feed.cracker-air" else "furnace"
            outside = heat.gas(gas(name), AIR_K)
            into[f"air-{place}"] = outside
            work = math.fsum(day(*key) for key in machines(day, "air-blower")) * HOUR if place == "cracker" else 0.0
            named[f"warmer-air-{place}"] = heat.gas(gas(name), day(name, "temperature")) - outside - work
        elif name.endswith("-air"):
            into[f"air-{name[5:-4]}"] = heat.gas(gas(name), day(name, "temperature"))
        else:
            into[name] = stated
    into["make-up-water"] = HOUR * day("DEAERATOR", "make_up") * (zero + boiling(day("DEAERATOR", "make_up_temperature")))

    smoke_k = own.said("cracker/trecate", "boiler_outlet_temperature") + own.ZERO
    for name in ends["out"]:
        if name == "SULFUR.1":  # a liquid
            sulfur, melt = own.claus, day(name, "amount.S8")
            out[name] = 8 * melt * sulfur.heat_of(sulfur.LIQUID, day(name, "temperature"))
        elif name == "SULFUR.2":  # the water of the quench behind it
            out[name] = day(name, "amount.H2O") * own.liquid_water(day(name, "temperature"))
        elif name == "CRACKER.3":  # its boiler stands behind the regenerator
            out[name] = heat.gas(gas(name), smoke_k)
        elif name.split(".")[0] == "FURNACE" or name.split(".")[0] in ends["fires"]:
            out[name] = heat.gas(gas(name), day(name, "temperature"))
        else:
            out[name] = day(name, "enthalpy")
    pascal = day("STEAM", "pressure")
    out["water-let-out"] = HOUR * day("DEAERATOR", "let_out_by_the_boilers") * (zero + boiling(own.brentq(lambda t: float(own.amine.water(t)[0]) - pascal, 400, 600, xtol=1e-10)))
    burnt = [day(place, "gross_heat") for place in ends["heaters"]]
    out["walls-of-the-fires"] = own.WALLS * math.fsum(burnt)
    burned = {}
    for name in ("feed.furnace-gas", "PURIFIER.1", "PURGE.1"):
        for g, mol in gas(name).items():
            burned[g] = burned.get(g, 0.0) + mol
    furnace = own.gross(heat, burned, {}, {})[0]
    out["walls-of-the-furnace"] = own.WALLS * furnace
    each = [(day(place, "power"), day(place, "shaft_power")) for place in ends["pumps"]]
    wires, shafts = (math.fsum(one[i] for one in each) for i in (0, 1))
    pushed = math.fsum(day(*key) for key in machines(day))
    parts = math.fsum(day(f"TURBINE/part.{i}", "power") for i in (1, 2, 3))
    fans, propane = day("COOLING/fans", "power"), day("COLD/machine", "power")
    out["motors"] = HOUR * (wires - shafts)
    out["fans"] = HOUR * fans
    out["power-left"] = HOUR * (parts - pushed - wires - fans - propane)
    out["cooling-tower"] = HOUR * math.fsum(day(place, "cooled") for place in ends["cooled"])
    # The desalter's water passes no unit of the network. By the train's law a kilogram of it holds the same for each kelvin.
    holds = lambda name, kg=None: train.WATER * (day(name, "water") if kg is None else kg) * (day(name, "temperature") - own.ZERO)
    washed_out = day("PREHEAT/crude", "water") - day("PREHEAT/crude.desalted", "water")
    out["brine"] = holds("DESALTER/brine.cooled") - holds("DESALTER/wash.1") - holds("DESALTER/wash.2") - holds("PREHEAT/crude", washed_out)

    # What the refinery's own gas brings beyond the 300 K at which the law of the fires counts it.
    fuel, oils = gas("FUELGAS.0"), day.some("FUELGAS.0", "oil_mass.")
    oil = day.some("FUELGAS.0", "oil.") if oils else {}
    named["warmth-of-the-fuel"] = own.gross(heat, fuel, oil, oils)[2] - day("FUELGAS.0", "enthalpy")
    return into, out, named, math.fsum(burnt) + furnace


def machines(day, only=""):
    """The rows with the power of each step of the machines for gas."""
    found = [(place, quantity) for place, quantity in day.rows if place.startswith(f"MACHINES/{only}") and quantity == "power"]
    return found


def gap(into, out, named):
    return math.fsum(out.values()) - math.fsum(into.values()) - math.fsum(named.values())


def grouped(into, out, named):
    """All lines, each by its side and its name."""
    return {(side, name): joules for side, lines in (("in", into), ("out", out), ("named", named)) for name, joules in lines.items()}


# ---------------------------------------------------------------------------------------------------------------------------
# The exchangers
# ---------------------------------------------------------------------------------------------------------------------------
class Feed:
    """The feed of a column between where it comes and its tray."""

    def __init__(self, tower, warming):
        self.tower, self.pascal, self.warming = tower, tower.p[tower.at], warming
        self.ends_j, self.ends_k = tower.feed_j_s, tower.feed_k
        self.came_k = self.kelvin(0.0, 0.0)

    def kelvin(self, taken, low=None):
        """How warm it is once so many joules have come to it."""
        wanted = (self.ends_j - self.warming + taken) / self.tower.feed
        low = 280.0 if not low else low
        return brentq(lambda t: self.tower.heat(t, self.pascal)[0] - wanted, low, self.ends_k + 1.0, xtol=1e-9)


def meet(hot, cold, most):
    """The heat that passes with 15 K between the two at both ends and at nineteen places between them, or all of it. J, and how near they come."""

    def nearest(passes):
        return min(hot((1 - i / PLACES) * passes) - cold(i / PLACES * passes) for i in range(PLACES + 1))

    if nearest(most) >= NEAREST:
        return most, nearest(most)
    low, high = 0.0, most
    while high - low > 1e-10 * most:
        middle = (low + high) / 2
        low, high = (middle, high) if nearest(middle) >= NEAREST else (low, middle)
    return low, nearest(low)


def dehexanizer(day):
    """The first column, from the drum's naphtha as the day has it, each lump as the substances that the network makes of it."""
    amounts = day.some("OVERHEAD.0", "amount.")
    one = object.__new__(crude.Naphtha)
    one.lumps = [k for k in crude.LUMPS if amounts.get(crude.formula(k), 0.0) > 0]
    assert {crude.formula(k) for k in one.lumps} == set(amounts), sorted(amounts)
    rows = [(i, name, share) for i, k in enumerate(one.lumps) for name, share in crude.isomers()[crude.formula(k)].items()]
    one.names, one.mix = [name for _, name, _ in rows], Mixture([name for _, name, _ in rows])
    one.owner = np.array([i for i, *_ in rows])
    moles = np.array([amounts[crude.formula(k)] for k in one.lumps])
    one.liquid = moles[one.owner] * np.array([s for *_, s in rows])
    one.column()
    tower = one.tower
    # It comes from the drum as a liquid.
    drum = day("OVERHEAD.0", "temperature"), day("OVERHEAD.0", "pressure")
    comes = tower.mix.phase([drum[0]], [drum[1]], tower.z[None], True)[1][0]
    return tower, tower.feed_j_s - tower.feed * comes


def columns(day):
    """The two columns behind the reformer, from its outlet on, with the heat that the first one's feed takes on its way, J."""
    network = reformate.Network()
    amounts = lambda stream: np.array([day.some(stream, "amount.").get(lump, 0.0) for lump in network.lumps])
    (liquid, _), _ = network.drum(0, amounts("REFORMER.0"))
    (first, first_j), (rest, _) = network.drum(1, amounts("REFSPLIT.1"))
    (second, second_j), _ = network.drum(2, rest + liquid)
    streams, light, warming = network.column(301, first + second, first.sum() * first_j + second.sum() * second_j)
    foot, foot_j = streams[0]
    _, heavy, _ = network.column(302, foot, foot_j)
    return light, warming, heavy


def steamed(day, towers):
    """What the reboilers take and the condensers over them give, J: of the three columns, the gas plant's two and the regenerator behind the hydrotreater."""
    rows = {}
    for name, tower in towers.items():
        rows |= {(f"{name}/reboiler", "heat"): tower.reboiler, (f"{name}/condenser", "heat"): -tower.condenser}
    raw = {SUBSTANCES.get(name, name): moles for name, moles in day.some("GASPLANT/raw-gas", "amount.").items() if moles > 0}
    plant = gas_plant.Unit({
        "CRACKER.0": raw, "COKER.1": {}, "CRACKER.1": {"gasoline": day("GASPLANT/raw-gasoline", "oil_mass.cracked-gasoline")},
        "CRACKER.2": {"cycle oils": day("GASPLANT/cycle-oils", "oil_mass.cycle-oils")},
    }).run()
    rows["GASPLANT/desorber.20", "heat"] = plant.desorber.given[-1] * HOUR
    rows |= {(f"GASPLANT/stabilizer.{place}", "heat"): plant.stabilizer.given[i] * HOUR for i, place in ((0, 1), (-1, 20))}
    # The test's steam for each gallon of solvent. The solvent is what comes out of the absorber without its sulfide.
    solvent = day.some("REGENERATOR.0", "amount.")
    kilograms = solvent["C5H13NO2"] * own.amine.MOLAR["MDEA"] + solvent["H2O"] * own.amine.WATER
    rows["REGENERATOR/reboiler", "heat"] = own.Wash().heat * kilograms
    assert {place for place, _ in rows} == set(DUTIES)
    return {name: float(joules) for name, joules in rows.items()}


def warmth(day):
    """The rows of the four exchangers and of the steam that helps them, J and K."""
    first, first_heat = dehexanizer(day)
    second, second_heat, heavy = columns(day)
    light, reformed = Feed(first, first_heat), Feed(second, second_heat)
    held = steamed(day, {"DEHEXANIZER": first, "STABILIZER": second, "SPLITTER": heavy})

    foot, foot_k, foot_pa = heavy.B * heavy.b, heavy.T[-1], heavy.p[-1]
    holds = lambda t: foot.sum() * heavy.mix.phase([t], [foot_pa], heavy.b[None], True)[1][0]
    full = holds(foot_k)
    heavy_k = lambda joules: brentq(lambda t: holds(t) - full + joules, COOLED - 1.0, foot_k + 1.0, xtol=1e-9)
    # The network's cooler counts a lump's isomers as one mixture, and so it takes a kilowatt less than the column's own foot holds.
    heavy_most = min(full - holds(COOLED), -day("HEAVYCOOLER", "heat"))

    def oil(name):
        """A product of the crude tower behind the preheat train. An oil's heat grows alike at every gravity."""
        warm, content = day(f"TOWER/{name}.warm", "temperature"), day(f"TOWER/{name}.warm", "heat_content")
        per = content / own.law(warm, 0.9)
        kelvin = lambda joules: brentq(lambda t: per * own.law(t, 0.9) - content + joules, COOLED - 1.0, warm + 1.0, xtol=1e-9)
        return kelvin, content - per * own.law(COOLED, 0.9)

    kerosene, kerosene_most = oil("kerosene")
    diesel, diesel_most = oil("diesel")
    gas, cold = day("PSA", "heat"), day("RECONTACT2.1", "temperature")
    rows = {}

    def passes(giver, taker, hot, cold_k, most):
        heat, near = meet(hot, cold_k, most)
        numbers = {
            "heat_passed": heat, "giver_in_temperature": hot(0.0), "giver_out_temperature": hot(heat), "taker_in_temperature": cold_k(0.0),
            "taker_out_temperature": cold_k(heat), "closest_approach": near,
        }
        rows.update({(f"WARMTH/{giver}-to-{taker}", q): float(v) for q, v in numbers.items()})
        return heat

    one = passes("heavy-reformate", "STABILIZER-feed", heavy_k, reformed.kelvin, min(heavy_most, reformed.warming))
    two = passes("diesel", "STABILIZER-feed", diesel, lambda j: reformed.kelvin(one + j), min(diesel_most, reformed.warming - one))
    three = passes("diesel", "DEHEXANIZER-feed", lambda j: diesel(two + j), light.kelvin, min(diesel_most - two, light.warming))
    four = passes("kerosene", "PSA-gas", kerosene, lambda j: cold + (COOLED - cold) * j / gas, min(kerosene_most, gas))
    for taker, wanted, given, kelvin in (
        ("STABILIZER-feed", reformed.warming, one + two, reformed.ends_k), ("DEHEXANIZER-feed", light.warming, three, light.ends_k), ("PSA-gas", gas, four, COOLED),
    ):
        rest = wanted - given
        rows[f"STEAM/to.{taker}", "heat"] = float(rest) if rest > 1e-9 * wanted else 0.0
        rows[f"STEAM/to.{taker}", "reboiler_temperature"] = float(kelvin)
    rows["STABILIZER/feed", "heat"], rows["DEHEXANIZER/feed", "heat"] = float(reformed.warming), float(light.warming)
    return rows | held


# ---------------------------------------------------------------------------------------------------------------------------
# The day
# ---------------------------------------------------------------------------------------------------------------------------
def read(path, last=math.inf):
    """Components, oils, hours, and what the header and the first hour say about ends, fires, pumps and those whom the water cools."""
    atoms, oils, hours = own.read(path, last)
    ends = {"in": [], "out": []}
    with gzip.open(path, "rt", encoding="utf-8") if path.suffix == ".gz" else open(path, encoding="utf-8") as text:
        for line in text:
            cells = line.rstrip("\n").split("\t")
            if cells[0] == "# connect":
                if cells[2] == "-":
                    ends["in"].append(cells[1])
                if cells[3] == "-":
                    ends["out"].append(cells[1])
            elif cells[0].isdigit():
                break
    ends["heaters"] = [place for place, quantity in hours[0] if quantity == "gross_heat"]
    ends["fires"] = [name[5:-4] for name in ends["in"] if name.endswith("-air") and name != "feed.cracker-air"]
    ends["pumps"] = [place for place, quantity in hours[0] if quantity == "shaft_power"]
    ends["cooled"] = [place for place, quantity in hours[0] if quantity == "cooled" and place.startswith("COOLING/")]
    assert len(ends["fires"]) == len(ends["heaters"]) == 13 and len(ends["pumps"]) == 22 and len(ends["cooled"]) == 20, ends
    return atoms, oils, hours, ends


def told(rows):
    """The border's lines as the state file has them."""
    return {(name.removeprefix("BORDER/").split(".", 1)[0], name.split(".", 1)[1]): value for (name, _), value in rows.items() if name.startswith("BORDER/")}


def matched(mine, theirs):
    """Pairs of a line of FORL's and the one that says the same here. A stream has another name in the header than at the border, so streams are paired by their
    heat, and each may be taken once: a wrong stream would leave a gap. `left` is what FORL has no line for."""
    pairs, left = {}, dict(mine)
    for key, joules in theirs.items():
        side, name = key
        here = (side, TOLD.get(f"{side}.{name}", name))
        if here not in left:
            here = min((one for one in left if one[0] == side), key=lambda one: abs(left[one] - joules))
        pairs[key] = here, left.pop(here)
    return pairs, left


def one_hour(asked):
    number, rows, atoms, oils, ends = asked
    day = own.Hour(rows)
    into, out, named, burnt = border(day, own.Heat(atoms, oils, own.RECORDS), ends)
    return number, into, out, named, burnt, warmth(day), day.asked


def compare(number, into, out, named, burnt, exchangers, rows):
    """Prints what is too far away, and gives the widest gaps: of a line and of the sum as shares of what burns, of a heat, and in K."""
    pairs, left = matched(grouped(into, out, named), told(rows))
    assert not left, sorted(left)
    line = max((sized(abs(mine - told(rows)[key]) / burnt), f"{key[0]}.{key[1]}") for key, (_, mine) in pairs.items())
    left_open = gap(into, out, named)
    size = max(rows["PSA", "heat"], 1.0)
    heats, kelvins, duties = (0.0, ""), (0.0, ""), (0.0, "")
    for name, mine in exchangers.items():
        theirs = rows[name]
        if "temperature" in name[1] or name[1] == "closest_approach":
            kelvins = max(kelvins, (sized(abs(mine - theirs)), " ".join(name)))
        elif name[0] in DUTIES:
            duties = max(duties, (sized(abs(mine / theirs - 1)), name[0]))
        else:
            heats = max(heats, (sized(abs(mine - theirs) / size), " ".join(name)))
    near = min(value for (_, quantity), value in exchangers.items() if quantity == "closest_approach")
    return line, sized(abs(left_open) / burnt), sized(abs(burnt / rows["BORDER", "burnt"] - 1)), heats, kelvins, duties, near, left_open, len(pairs) + len(exchangers)


def whole_day(path, asked):
    atoms, oils, hours, ends = read(path, asked)
    bad, count, opens, widest = 0, 0, [], {}
    with ProcessPoolExecutor(max_workers=6) as pool:
        for number, into, out, named, burnt, exchangers, _ in pool.map(one_hour, [(i, rows, atoms, oils, ends) for i, rows in enumerate(hours)]):
            line, still, fires, heats, kelvins, duties, near, left_open, numbers = compare(number, into, out, named, burnt, exchangers, hours[number])
            count += numbers
            opens.append(left_open / HOUR)
            kinds = {kind: sum(value for name, value in named.items() if name.startswith(kind)) / burnt for kind in ("steam-records", "warmer-air", "warmth-of-the-fuel")}
            assert all(any(name.startswith(kind) for kind in kinds) for name in named), sorted(named)
            parts = ", ".join(f"{name} {value / HOUR / 1e6:+.4f}" for name, value in named.items())
            print(f"told hour {number}: open by {left_open / HOUR:.2f} W of {burnt / HOUR / 1e6:.3f} MW that burn; MW: {parts}")
            for name, one, most in (("line", line, LINE), ("sum", (still, "all lines"), SUM), ("fires", (fires, "burnt"), LINE),
                                    *((kind, (sized(abs(size)), "its kind of line"), NAMED) for kind, size in kinds.items()), ("heat", heats, HEAT), ("K", kelvins, KELVIN),
                                    ("duty", duties, DUTY)):
                widest[name] = max(widest.get(name, (0.0, "", 0, most)), (*one, number, most))
                if not one[0] <= most:
                    bad += 1
                    print(f"hour {number}: {name}: {one[0]:.3e} at {one[1]}, {most:.0e} allowed")
            if not near >= NEAREST - 1e-6:
                bad += 1
                print(f"hour {number}: an exchanger comes as near as {near:.6f} K")
    for name, (size, where, number, most) in widest.items():
        print(f"number {name}: at most {size:.2e} at {where} in hour {number} (allowed {most:.0e})")
    print(f"number the balance is open by {min(opens):.2f} to {max(opens):.2f} W")
    good = len(hours) == asked and not bad
    print(f"{len(hours)} hours, {count} numbers: second calculation {'holds' if good else f'fails in {bad} places'}")
    return int(not good)


# ---------------------------------------------------------------------------------------------------------------------------
# Planted faults
# ---------------------------------------------------------------------------------------------------------------------------
def faults(path):
    """A kilowatt more in one row of each group must open the sum by a kilowatt. So must each transfer inside the site that keeps one of its ends only."""
    atoms, oils, hours, ends = read(path, 1)
    heat, rows = own.Heat(atoms, oils, own.RECORDS), hours[0]
    balance = lambda some: gap(*border(own.Hour(some), heat, ends)[:3]) / HOUR
    start, bad = balance(rows), 0
    kilowatt = 1e3 * HOUR
    groups = [  # row, what a kilowatt is there, and how the sum answers in W
        (("feed.crude", "enthalpy"), kilowatt, -1000), (("HEAVYCOOLER.0", "enthalpy"), kilowatt, 1000), (("COOLING/PUMPS", "cooled"), 1e3, 1000),
        (("COOLING/oils", "cooled"), 1e3, 1000), (("TURBINE/part.2", "power"), 1e3, 1000), (("MACHINES/rich-gas.1", "power"), 1e3, -1000),
        (("PUMPS/feed-water", "shaft_power"), 1e3, -1000), (("COLD/machine", "power"), 1e3, -1000), (("COOLING/COLD", "cooled"), 1e3, 1000),
        (("FUELGAS.0", "enthalpy"), kilowatt, 1000), (("feed.tower-steam", "enthalpy"), kilowatt, -1000), (("BOILERS/tubes", "gross_heat"), kilowatt / own.WALLS, 1000),
    ]
    for name, more, answer in groups:
        moved = balance(rows | {name: rows[name] + more}) - start
        good = abs(moved - answer) < 1.0
        bad += not good
        print(f"fault hour 0, {' '.join(name)}: a kilowatt more moves the sum by {moved:+.3f} W: {'seen' if good else 'NOT AS IT SHOULD BE'}")
    # One end of each transfer taken away: what the taker or the giver did not give back must be missing.
    ends_of = {
        "heavy reformate warms a feed": ("COOLING/HEAVYCOOLER", "cooled", rows["WARMTH/heavy-reformate-to-STABILIZER-feed", "heat_passed"] / HOUR),
        "diesel warms two feeds": ("COOLING/oils", "cooled", (rows["WARMTH/diesel-to-STABILIZER-feed", "heat_passed"] + rows["WARMTH/diesel-to-DEHEXANIZER-feed", "heat_passed"]) / HOUR),
        "brine takes heat out": ("COOLING/oils", "cooled", border(own.Hour(rows), heat, ends)[1]["brine"] / HOUR),
        "kerosene warms a gas": ("COOLING/oils", "cooled", rows["WARMTH/kerosene-to-PSA-gas", "heat_passed"] / HOUR),
        "pumps warm what they lift": ("COOLING/PUMPS", "cooled", -rows["COOLING/PUMPS", "cooled"]),
        "propane takes the drum's work": ("COOLING/COLD", "cooled", -(rows["COLD/RECONTACT2", "cooled"] + rows["RECONTACT2", "heat"] / HOUR)),
    }
    for name, (place, quantity, watt) in ends_of.items():
        moved = balance(rows | {(place, quantity): rows[place, quantity] + watt}) - start
        good = abs(moved - watt) < 1.0 and abs(watt) > 1e4
        bad += not good
        print(f"fault hour 0, {name}, one end only: the sum opens by {moved / 1e3:+.3f} kW of {watt / 1e3:+.3f}: {'seen' if good else 'NOT AS IT SHOULD BE'}")
    print(f"{len(groups) + len(ends_of)} faults, {bad} not seen as they should be")
    return int(bad > 0)


# ---------------------------------------------------------------------------------------------------------------------------
# Told beside
# ---------------------------------------------------------------------------------------------------------------------------
def beside(path):
    """What other water for the boilers would do in the first hour: the steam that the deaerator takes and the power of the turbine's last part, with cooling
    water of 16 °C."""
    import condensing_reference as condensing

    _, _, hours, _ = read(path, 1)
    of = lambda quantity: hours[0]["DEAERATOR", quantity]
    before = turbine.found(hours[0]["STEAM/low", "pressure"], heat=hours[0]["STEAM/low", "specific_enthalpy"])
    feed, tank, back, back_w = of("mass_flow"), of("temperature"), of("condensate_of_the_reboilers"), of("condensate_of_the_reboilers_heat") / HOUR
    left = of("condensate_of_the_turbine") + of("steam") / HOUR

    def settles(make_up_k, share=1.0):
        """`share` of the reboilers' condensate comes back, and cold water stands for the rest."""
        make_up, own_make_up = of("make_up") + (1 - share) * back, own.MAKE_UP_K
        shell = 5000.0
        try:
            own.MAKE_UP_K = make_up_k
            for _ in range(20):
                draws = own.draws(feed, tank, left, make_up, share * back_w, before.heat, shell)
                state = condensing.settle([(before, left - draws, pumps.COLD)])[0]
                if abs(state["TURBINE/condenser", "pressure"] / shell - 1) < 1e-10:
                    return draws * HOUR, state["TURBINE/part.3", "power"]
                shell = state["TURBINE/condenser", "pressure"]
        finally:
            own.MAKE_UP_K = own_make_up
        raise ValueError("a deaerator that does not settle")

    usual = settles(own.MAKE_UP_K)
    print(f"told as it is: {usual[0]:.1f} kg/h of steam into the deaerator, the turbine's last part gives {usual[1] / 1e6:.4f} MW")
    for name, asked in (("make-up at 278 K", (278.0,)), ("make-up at 298 K", (298.0,)), ("four fifths of the reboilers' condensate back", (own.MAKE_UP_K, 0.8)),
                        ("make-up warmed by hot products to 20 K below the deaerator", (tank - 20,))):
        draws, power = settles(*asked)
        warmed = of("make_up") * (own.liquid_j_kg(asked[0]) - own.liquid_j_kg(own.MAKE_UP_K)) if asked[0] > 300 else 0.0
        heat = f", for {warmed / 1e6:.3f} MW from hot products" if warmed else ""
        print(f"told {name}: {draws:.1f} kg/h, {(power - usual[1]) / 1e6:+.4f} MW{heat}")
    return 0


# ---------------------------------------------------------------------------------------------------------------------------
# The table
# ---------------------------------------------------------------------------------------------------------------------------
def write(path):
    atoms, oils, hours, ends = read(path, 1)
    _, into, out, named, burnt, exchangers, asked = one_hour((0, hours[0], atoms, oils, ends))
    lines = ["role\tplace\tquantity\tvalue"]
    lines += [f"component\t{name}\t{' '.join(f'{e}:{n}' for e, n in held.items())}\t" for name, held in atoms.items()]
    lines += [f"oil\t{name}\t{' '.join('-' if v is None else repr(v) for v in held)}\t" for name, held in oils.items()]
    lines += [f"{kind}\t{name}\t\t" for kind, names in ends.items() for name in names]
    lines += [f"came\t{place}\t{quantity}\t{value!r}" for (place, quantity), value in asked.items()]
    # A line of the balance stands under FORL's name for it, and beside that the name that its stream has in the header.
    pairs, left = matched(grouped(into, out, named), told(hours[0]))
    assert not left, sorted(left)
    lines += [f"found\tBORDER/{side}.{name}\t{side}.{here[1]}\t{value:.12g}" for (side, name), (here, value) in pairs.items()]
    lines += [f"found\tBORDER\tburnt\t{burnt:.12g}"]
    lines += [f"found\t{place}\t{quantity}\t{value:.12g}" for (place, quantity), value in exchangers.items()]
    PATH.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(asked)} numbers came in and {len(into) + len(out) + len(named) + len(exchangers) + 1} came out")
    return 0


def check(path):
    atoms, oils, came, kept, ends = {}, {}, {}, {}, {kind: [] for kind in ("in", "out", "heaters", "fires", "pumps", "cooled")}
    for row in own.table(path.absolute()):
        role, place, quantity = row["role"], row["place"], row["quantity"]
        if role == "component":
            atoms[place] = {a.split(":")[0]: int(a.split(":")[1]) for a in quantity.split()}
        elif role == "oil":
            oils[place] = tuple(None if v == "-" else float(v) for v in quantity.split())
        elif role in ends:
            ends[role].append(place)
        else:
            (came if role == "came" else kept)[place, quantity] = float(row["value"])
    numbers = [*came.values(), *kept.values(), *(value for held in oils.values() for value in held if value is not None)]
    if not all(map(math.isfinite, numbers)):  # not every oil's numbers are needed
        print("a number of the table is not finite")
        return 1
    _, into, out, named, burnt, exchangers, _ = one_hour((0, came, atoms, oils, ends))
    # FORL's names of the lines are for the test that reads this table.
    kept = {("", quantity) if place.startswith("BORDER/") else (place, quantity): value for (place, quantity), value in kept.items()}
    found = {("", f"{side}.{name}"): value for (side, name), value in grouped(into, out, named).items()} | {("BORDER", "burnt"): burnt} | exchangers
    assert found.keys() == kept.keys(), sorted(found.keys() ^ kept.keys())[:5]
    lines = greatest(abs(value - kept[name]) / burnt for name, value in found.items() if name not in exchangers)
    others = greatest(abs(value - kept[name]) / max(abs(kept[name]), 1.0) for name, value in exchangers.items())
    still = sized(abs(gap(into, out, named)) / burnt)
    near = min(value for (_, quantity), value in exchangers.items() if quantity == "closest_approach")
    print(f"{len(found)} numbers, lines at most {lines:.1e} of what burns and exchangers at most {others:.1e} from the table's; the sum is open by {still:.2e} of it")
    return int(not (len(found) > 90 and lines <= 1e-9 and others <= 1e-6 and still <= SUM and near >= NEAREST - 1e-6))


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    choice = parser.add_mutually_exclusive_group()
    for name in ("day", "faults", "beside", "write"):
        choice.add_argument(f"--{name}", type=Path, metavar="DAY")
    choice.add_argument("--check", action="store_true", help="the default")
    parser.add_argument("--table", type=Path, default=PATH, help="another table to check")
    parser.add_argument("--hours", type=int, default=24, help="how many hours of the day to look at")
    asked = parser.parse_args()
    if asked.day:
        return whole_day(asked.day, asked.hours)
    for name, do in (("faults", faults), ("beside", beside), ("write", write)):
        if getattr(asked, name):
            return do(getattr(asked, name))
    return check(asked.table)


if __name__ == "__main__":
    sys.exit(main())
