#!/usr/bin/env python3
"""Check a plant state file (RC-33.7, RC-33.15, RC-33.29, RC-33.62 to RC-33.64, RC-33.66, RC-33.68, RC-33.70, RC-33.72 to RC-33.75, RC-33.77, RC-33.78, RC-33.83, RC-33.89) without FORL: what the header promises, and every balance.

    python3 -I scripts/plant/check_state.py FILE [--levels docs/twin.md] [--figures tests/fixtures/plant/figures.tsv] [--tables tests/fixtures/plant]
    python3 -I scripts/plant/check_state.py FILE --levels ... --figures ... --tables ... --self-test

The format is described in crates/forl-flowsheet/examples/plant_state.rs, for a file that names cuts of a crude in
crates/forl-unitops/examples/crude_tower_state.rs, for a refinery that starts from crude in crates/forl-flowsheet/examples/crude_state.rs, and for a
whole site in crates/forl-flowsheet/examples/whole_site.rs. One JSON line per check goes to standard output, with
ts, check, ok and what was counted. Exit 0 only if every check passes, 1 if one fails, 2 if the file cannot be read.

- rows:      seven columns, a known unit, one unit and at most one row per time, object and quantity
- time:      whole steps from the start, each one named in the header with its hour, and the start in UTC
- order:     every hour has the same rows in the same order, and the same values are empty
- origins:   a model's number has a level from 1 to 4, an invented one 0, one from a figure or a table `printed`; an empty value has
             neither level nor source
- levels:    every unit has one level; with --levels it is the one in docs/twin.md
- figures:   with --figures, every number from a figure is the printed one in SI units
- streams:   the header names every stream once, with both ends, and its rows are there
- elements:  for every hour, unit and element, as much leaves as comes
- energy:    for every hour and unit, enthalpy in + heat = enthalpy out + work
- mass:      the mass flows printed for the streams agree with their elements, and the feeds' with the products'
- places:    what a model says inside a unit ends in what leaves the unit, and the parts of its heat add up
- fires:     a fuel holds what its heater's tubes, the stack and the walls take. All fires burn the same fuel, in air. The exchanger before the
             reformer's first heater, and each of the hydrotreaters' if the file has them, never brings the feed to the warmth of the outlet.
             With --levels these rows have the level of docs/twin.md
- changes:   the stream named in the header brings its share of the first hour's mass, and another one in every hour

A file of cuts has kilograms, printed with 16 digits, where the other has whole numbers of molecules. Its gaps may be 1 part in 10^9
of the crude, or of the heat that the crude brings. In place of elements and places it has these:

- cuts:      for every hour, as much of each cut and of the water leaves the unit as comes
- trays:     for every hour, tray, condenser and cooler, mass and heat in = out, from the flows of its neighbours and the streams
             that the header leads there. Nothing falls past the last tray and nothing rises past the first
- density:   the vapor's density is that of an ideal gas with the pressure, temperature and amount printed beside it
- measured:  with --figures, what the header calls measured is what the plant printed

The file of a refinery that starts from crude has all checks of the first list, and these for its two towers, its preheat train, its cracker and its
gas plant:

- trays:     as above, and for each exchanger, the desalter and both heaters too, from the flows that the header calls `inside`. A gap is a part of
             the smaller tower's feed. In the gas plant for each stage of its four towers, each cooler and the drum, as a part of what comes to the
             plant and of what its reboilers and its drum give
- exchangers: each passes the whole number of joules that its hot stream loses and the crude gains, and at neither end is the crude warmer than
             the hot stream
- density:   as above. The gas plant's vapors are no ideal gases, so their compressibility stands beside them
- parted:    as much of each molecule and each oil leaves a tower, a cooler or the drum of the gas plant as comes
- joined:    what comes to the gas plant and leaves it is what the refinery sends there and gets back, molecule by molecule and as warm, and the
             heats of its parts are the unit's heat
- layers:    every stream inside a tower is its oil and its water. A product weighs in the refinery what its oil weighs when the
             tower lets it go, with its `moved_in` and without its `moved_out`; what all products give is what all get, and as much
             as the tower's three `moved_...` rows name. The refinery's water is the water of all products
- sizes:     the header names the crude tower's width and height and the distance of its trays, in metres and with the level that docs/twin.md
             gives them, and the tower is taller than its trays need
- burnt:     every fire gets its share of the refinery's own gas and of each molecule in it. What the unit on the ledger draws in, blows out and
             gives is what the rows of its heater say. The wash's solvent is as warm and as laden inside the tower as where it leaves
- law:       in no hour more than 162 millionths of the gas that burns are hydrogen sulfide, and on average not more than 60 (40 CFR 60.102a)
- steam:     what is made goes to the feeds, to the reboilers, to the deaerator or is left over. The feeds and the reboilers take what stands in their own
             rows, and steam gives a feed what hot products could not
- water:     what comes to the deaerator is what the reboilers and the turbine leave, make-up for all that the feeds take, and steam. As much goes to the boilers
             as they make and let out
- sulfur:    all sulfur of both acid gases is in the liquid or in the clean gas, which leaves the chimney burnt. The tail gas holds two hydrogen sulfide for each
             sulfur dioxide, and its atoms are those of the gas behind the last bed. What that has more than the clean gas is what the solvent took up, or
             water. What the condensers take is what makes the plant's steam, and the ledger's heat of the unit is that and what cooling water takes, less
             what steam gives
- warmth:    where a hot stream warms a cold one, or a fire's gas warms steam or crude, the cold one is colder at both ends, by 15 K at the least
- turbine:   what no unit takes from a main goes on through the next part of the turbine or around it, and the last part gets what is left over. The steam
             behind a part holds what it held before, less the part's power. No part gives more than steam gives without friction, none gets more
             than it can swallow, and only what is too much goes around
- condenser: all the steam behind the turbine condenses, its heat is what the tower's water takes there, that water is its share of the tower's, and
             surface, coefficient and temperatures pass that heat to 3 in 10,000
- machines:  the power of each step of a machine is the heat that its gas gains, and is never below what the pressures ask for without losses. Each step
             takes up the gas where the one before it left it, and all steps add up to what the turbine gives away
- pumps:     each pump lifts all of the stream that the header names. Its shaft gives volume times rise in pressure over its efficiency, the wires give
             that over the motor's, and all pumps add up to what the turbine gives away once more
- cooling:   what fires and steam give a unit, less what its streams keep and what they give to other streams, is what the cooling water takes from it, with the
             work of machines and pumps. All of that warms the water that the pump lifts. The water that is missing behind the cooling tower has gone away
             with the air and as drops, and the air took up the heat
- cold:      what the stabilizer's condenser and the second drum have to lose goes to the water or to a loop of propane, with the work that the drum's gas and
             liquid bring. The loop's four corners close: what it takes in and the electricity of its machine are what it gives to the water. It is colder
             than both places by the distance that the file names, and no machine needs less than Carnot's
- border:    all that crosses the border of the site, heat, work and what streams bring, adds up to the named lines, to 1 part in 10^7 of what the fires burn
- copies:    a stream that the header calls a copy holds the same matter and the same heat as the one that it repeats, and is as warm
- treated:   the hydrogen that the naphtha takes up behind its bed is missing from what is sold, and as many molecules leave every tray of the stripper
             behind it, its condenser and its reboiler as come
- runs:      with --tables, every number from a table stands in the row of the run that the header names for that hour, and no two
             hours follow the same run

A file of a whole site has no composition and one step of a year. After the figures it has these alone:

- lines:     the header names every line once, with both ends and what stands behind its flow, and its rows are there
- boxes:     as much leaves a box as comes, within 1 part in 10^9 of what the site takes in
- ranges:    every flow lies between its least and its greatest, and these are as far apart as the header says
- chimneys:  every chimney has a place and a height, and the speed at its outlet follows from its gas, temperature and area

The checks after the first three need those three, and are left out when one of them fails.

--self-test puts one fault for each check into a copy of the file and passes only if that check finds it.
"""

import argparse
import collections
import datetime
import fractions
import json
import math
import pathlib
import re
import sys

COLUMNS = ["time_s", "object", "quantity", "value", "unit", "level", "source"]
UNITS = {"kg/s", "K", "Pa", "J", "mol", "kg", "m", "1", "W/m", "kg/kg", "mol/mol", "kg/m3", "W", "m2", "m3/s", "m/s", "N/m", "J/kg", "1/s", "W/(m2 K)", "m2/s"}
GRAMS = {"C": 12.011, "H": 1.008, "N": 14.007, "O": 15.999, "S": 32.06}
# Only the oils of a crude hold these.
METALS = {"Ni": 58.693, "V": 50.942}
# The fires on the refinery's own gas, in the order of the burners' outlets, and the heater whose rows say where the heat goes.
BURNT = {
    "TOWERFIRE": "TOWER/heater",
    "VACUUMFIRE": "VACUUM/heater",
    "REFORMERFIRE1": "REFORMER/heater.1",
    "REFORMERFIRE2": "REFORMER/heater.2",
    "REFORMERFIRE3": "REFORMER/heater.3",
    "REFORMERFIRE4": "REFORMER/heater.4",
    "TREATERFIRE": "HYDROTREATER/heater",
    "COKERFIRE": "COKER/heater",
    "CRACKERFIRE": "CRACKER/heater",
    "BOILERS": "BOILERS/tubes",
    "NAPHTHAFIRE": "NAPHTHATREATER/heater",
    "STRIPPERFIRE": "NAPHTHATREATER/reboiler",
    "SULFUR": "SULFUR/burner",
}
# Millionths of hydrogen sulfide in a refinery's fuel gas, in one hour and on average: 40 CFR 60.102a(g)(1)(ii).
LAW = (162.0, 60.0)
# Who blows steam into its feed, and the feed's name.
BLOWN = {"TOWER": "tower-steam", "VACUUM": "vacuum-steam", "CRACKER": "cracker-steam", "SMR": "natural-gas-and-steam"}
# Whose heat the cooling water takes, and what gives them heat: fires, steam, and hot products that warm a feed.
COOLED = {
    "oils": ("TOWER OVERHEAD VACUUM COKER CRACKER", "TOWER/heater VACUUM/heater COKER/heater CRACKER/heater"),
    "DEHEXANIZER": ("DEHEXANIZER", "DEHEXANIZER/reboiler DEHEXANIZER/feed"),
    "LIGHTCOOLER": ("LIGHTCOOLER", ""),
    "HEAVYCOOLER": ("HEAVYCOOLER", ""),
    "GASPLANT": ("GASPLANT", "GASPLANT/desorber.20 GASPLANT/stabilizer.20"),
    "REFSEP": ("REFORMER REFSEP", "REFORMER/heater.1 REFORMER/heater.2 REFORMER/heater.3 REFORMER/heater.4"),
    "RECONTACT1": ("RECONTACT1", ""),
    "SPLITTER": ("SPLITTER", "SPLITTER/reboiler SPLITTER/feed"),
    "SHIFT": ("SHIFT", ""),
    "KNOCKOUT": ("KNOCKOUT", ""),
    "HTSEP": ("HYDROTREATER HTSEP", "HYDROTREATER/heater"),
    "REGENERATOR": ("REGENERATOR", "REGENERATOR/reboiler"),
    "GASREGENERATOR": ("GASREGENERATOR", "GASREGENERATOR/reboiler"),
    "NAPHTHATREATER": ("NAPHTHATREATER", "NAPHTHATREATER/heater NAPHTHATREATER/reboiler"),
}
# What the coolers of a unit no longer have to take, because its product warms a feed first (RC-33.89).
WARMS = {
    "oils": ("diesel-to-STABILIZER-feed", "diesel-to-DEHEXANIZER-feed", "kerosene-to-PSA-gas"),
    "HEAVYCOOLER": ("heavy-reformate-to-STABILIZER-feed",),
}
# Who takes heat from hot products, where that stands, and what gives the rest.
WARMED = {
    "STABILIZER/feed": (("heavy-reformate-to-STABILIZER-feed", "diesel-to-STABILIZER-feed"), "STEAM/to.STABILIZER-feed"),
    "DEHEXANIZER/feed": (("diesel-to-DEHEXANIZER-feed",), "STEAM/to.DEHEXANIZER-feed"),
    "PSA": (("kerosene-to-PSA-gas",), "STEAM/to.PSA-gas"),
}
NEAREST = 15.0  # K between two streams that exchange heat
# Heat that no cooling water takes: hot products warm the gas of the pressure-swing unit, and the hydrogen plant's furnace heats its tubes and raises steam.
UNCOOLED = {"PSA", "SMR", "FURNACE"}
# How many atoms of each element the molecules of the sulfur plant's gases hold.
HELD = {"S": {"H2S": 1, "SO2": 1, "COS": 1, "CS2": 2} | {f"S{n}": n for n in range(2, 9)}, "C": {"CO": 1, "CO2": 1, "COS": 1, "CS2": 1, "CH4": 1},
        "H": {"H2S": 2, "H2O": 2, "H2": 2, "CH4": 4, "NH3": 3}, "O": {"SO2": 2, "H2O": 1, "CO": 1, "CO2": 2, "COS": 1, "O2": 2}}
SOLVENT = 0.362 / 0.11916  # moles of amine in a kilogram of the solvent behind it: 36.2 wt% of MDEA, as in the Signalta plant
# Pumps whose work does not come to the cooling water at once: the boilers' water keeps that of two, and the propane takes the third's.
ELSEWHERE = {"PUMPS/feed-water", "PUMPS/condensate", "PUMPS/reformer-liquid"}
BORDER = 1e-7  # of what the fires burn: what the rule allows
# These two are colder than the water that comes. A loop of propane takes what water cannot.
CHILLED = ("STABILIZER", "RECONTACT2")
WEATHER = "refinery_weather.tsv"
WATER_KG_MOL = 0.018015
# The rows of docs/twin.md that speak for the units with a published model. The others have level 0.
TWIN = {
    "REFORMER": "Catalytic reformer",
    "REFSEP": "Drum and recontactor behind the reformer",
    "RECONTACT1": "Drum and recontactor behind the reformer",
    "RECONTACT2": "Drum and recontactor behind the reformer",
    "STABILIZER": "Column for light hydrocarbons",
    "SPLITTER": "Column for light hydrocarbons",
    "SMR": "Steam reformer, tubes",
    "SHIFT": "Shift beds",
    "FURNACE": "Stack of a hydrogen plant",
    "HYDROTREATER": "Hydrotreater, bed",
    "ABSORBER": "Amine absorber and its regenerator, MDEA",
    "REGENERATOR": "Amine absorber and its regenerator, MDEA",
    "CDU": "Crude column",
    "TOWER": "Crude tower in the network",
    "OVERHEAD": "Drum and recontactor behind the reformer",
    "DEHEXANIZER": "Column for light hydrocarbons",
    "VACUUM": "Vacuum tower in the network",
    "COKER": "Delayed coker in the network",
    "CRACKER": "Catalytic cracker in the network",
    "GASPLANT": "Gas plant",
    "GASABSORBER": "Refinery from crude",
    "GASREGENERATOR": "Refinery from crude",
    "NAPHTHATREATER": "Naphtha hydrotreater",
    **dict.fromkeys(BURNT, "Fired heaters, coolers"),
    "SULFUR": "Sulfur plant",
}
# The row of docs/twin.md for the sizes that the header names, and these.
WIDTH = "Width of a crude tower"
SIZES = {("TOWER", "diameter"), ("TOWER", "height"), ("TOWER/tray", "distance")}
# The row of docs/twin.md for every row of this model, and the oxygen in dry air.
HEATERS = "Heaters, heat for each barrel"
FIRE = "model:forl_flowsheet::heaters"
# The same for the mains behind a turbine and its parts.
TURBINE = "Steam turbine"
TURNED = "model:forl_flowsheet::steam_turbine"
# And for the machines that move gas.
MACHINES = "Machines that move gas"
PUSHED = "model:forl_flowsheet::gas_machines"
# And for the pumps that lift liquids.
PUMPS = "Pumps and their motors"
LIFTED = "model:forl_flowsheet::pumps"
FANS = "Fans of cooling tower and air cooler"
BLOWN_BY = "model:forl_flowsheet::fans"
# And for what cleans the sulfur plant's tail gas.
TAILGAS = "Tail gas unit"
CLEANED_BY = "model:forl_archetype::site::tail_gas"
# And for the loop of propane.
REFRIGERATION = "Refrigeration of the refinery"
CHILLED_BY = "model:forl_flowsheet::chiller"
PULL = 9.80665  # m/s2
AIR_OXYGEN = 0.209476
# What leaves the two towers inside, and the stream of the refinery that it becomes.
LAYERS = {
    "TOWER": ["gas", "naphtha", "kerosene", "light_diesel", "diesel", "gas_oil", "residue", "water"],
    "VACUUM": ["gas", None, "light_gas_oil", "heavy_gas_oil", "residue", "water"],
}
# The last place in a unit and the stream that leaves there.
ENDS = {
    "REFORMER/bed.4@1": "REFORMER.0",
    "SMR/tube@1": "SMR.0",
    "SHIFT/bed.3@1": "SHIFT.0",
    "HYDROTREATER/bed@1": "HYDROTREATER.0",
    "ABSORBER/stage.1": "ABSORBER.0",
    "ABSORBER/stage.7": "ABSORBER.1",
}
# The gas plant's streams, and the refinery's that become them or come from them.
PLANT = "GASPLANT"
JOINED = {
    "raw-gas": ["CRACKER.0", "COKER.1"],
    "raw-gasoline": ["CRACKER.1"],
    "cycle-oils": ["CRACKER.2"],
    "dry-gas": ["GASPLANT.0"],
    "lpg": ["GASPLANT.1"],
    "gasoline": ["GASPLANT.2"],
    "cycle-oils.cooled": ["GASPLANT.3"],
}
GAS_J_MOL_K = 8.314462618
# The largest gap in a file of cuts.
CLOSE = 1e-9
# The largest gap between the two heats of a tower: the one that its trays need and the one in the refinery's books. They take light molecules from
# different records. Of the heat that warms the tower's feed from cold, and fixed before the first file was read. Then the heater gave all of it.
HEATS = 0.01
# The row of docs/twin.md for a whole site.
SITE = "A refinery's year as one network"
YEAR_S = 365 * 86400
FOLLOWS = 0.5e6 / YEAR_S  # half a kiloton in a year
SI = {
    "1": lambda x: x,
    "degC": lambda x: x + 273.15,
    "degF": lambda x: (x + 459.67) / 1.8,
    "K": lambda x: x,
    "m": lambda x: x,
    "kg": lambda x: x,
    "t": lambda x: 1e3 * x,
    "t/h": lambda x: x / 3.6,
    "t/day": lambda x: x / 86.4,
    "GJ/h": lambda x: 1e9 * x / 3600,
    "bar": lambda x: 1e5 * x,
    "mbar": lambda x: 100 * x,
    "bar(g)": lambda x: 1e5 * x + 101325,
    "barg": lambda x: 1e5 * x + 101325,
    "kPa": lambda x: 1e3 * x,
    "kg/cm2": lambda x: 98066.5 * x,
    "MPa": lambda x: 1e6 * x,
    "psia": lambda x: 6894.757 * x,
    "psig": lambda x: 6894.757 * x + 101325,
    "kg/m3": lambda x: x,
    "g/cm3": lambda x: 1e3 * x,
    "°C": lambda x: x + 273.15,
    "m2": lambda x: x,
    "kt/yr": lambda x: 1e6 * x / YEAR_S,
    "MWh/yr": lambda x: 3.6e9 * x / YEAR_S,
    "1000 Nm3/yr": lambda x: 1e3 * x / YEAR_S,
    "1000 Nm3/h": lambda x: x / 3.6,
}


class Unreadable(Exception):
    pass


def check(lines, levels=None, figures=None, tables=None):
    """Yields the name of each check, whether it passed, and what it counted."""
    header = collections.defaultdict(list)
    first = 0
    while first < len(lines) and lines[first].startswith("# "):
        key, *rest = lines[first][2:].split("\t")
        header[key].append(rest)
        first += 1
    if header["format"] != [["forl.plant-state", "1"]] or lines[first].split("\t") != COLUMNS:
        raise Unreadable("not a plant state of version 1")
    rows = [line.split("\t") for line in lines[first + 1 :]]
    wrong = [row for row in rows if len(row) != 7 or row[4] not in UNITS]
    if wrong or not rows:
        yield "rows", False, {"rows": len(rows), "wrong": wrong[:1]}
        return

    units = collections.defaultdict(set)
    table, seen = collections.defaultdict(dict), collections.Counter()
    each = collections.defaultdict(list)
    for time, thing, quantity, value, unit, level, source in rows:
        units[quantity].add(unit)
        seen[time, thing, quantity] += 1
        table[int(time)][thing, quantity] = fractions.Fraction(value) if value else None
        each[int(time)].append((thing, quantity, value == "", level, source))
    two = sorted(quantity for quantity, found in units.items() if len(found) > 1)
    twice = [key for key, n in seen.items() if n > 1]
    sound = not two and not twice
    yield "rows", sound, {"rows": len(rows), "quantities": len(units), "two_units": two, "twice": twice[:3]}

    step = int(header["step_s"][0][0])
    start = datetime.datetime.fromisoformat(header["start"][0][0].replace("Z", "+00:00"))
    times = list(table)
    named = [int(hour[0]) for hour in header["hour"]]
    whole = times == sorted(times) and all(time % step == 0 for time in times)
    timely = whole and named == times and start.utcoffset() == datetime.timedelta(0)
    yield "time", timely, {"hours": len(times), "step_s": step}

    opening = each[times[0]]
    same = all(each[time] == opening for time in times)
    yield "order", same, {"rows_per_hour": len(opening), "empty_values": sum(row[2] for row in opening)}
    if not (sound and timely and same):
        return

    def fits(row):
        kind = row[4].split(":")[0]
        allowed = {"model": "1234", "invented": "0", "figure": ["printed"], "table": ["printed"], "none": [""]}.get(kind, "")
        return row[3] in list(allowed) and (kind == "none") == row[2]

    odd = [row for row in opening if not fits(row)]
    kinds = collections.Counter(row[4].split(":")[0] for row in opening)
    yield "origins", not odd, {**kinds, "odd": odd[:3]}

    streams = {name: (start, end) for name, start, end in header["connect"]}
    if header["site"]:
        found = {row[3] for row in opening if row[4].startswith("model:")}
        twin = dict(re.findall(r"^\| ([^|]+) \| (\d) \|", levels or "", re.M))
        yield "levels", found == {twin.get(SITE) if levels else "1"}, {"compared": levels is not None, "found": sorted(found)}
        if figures is not None:
            yield compare(rows, step, figures)[0]
        yield from site(header, table[times[0]], streams)
        return
    places = sorted({end for ends in streams.values() for end in ends} - {"-"})
    at = collections.defaultdict(set)
    for thing, quantity, _, level, _ in opening:
        if quantity in ("heat", "work") and "/" not in thing:
            at[thing].add(level)
    good = set(at) == set(places) and all(len(found) == 1 for found in at.values())
    if levels is not None:
        twin = dict(re.findall(r"^\| ([^|]+) \| (\d) \|", levels, re.M))
        good = good and all(at[place] == {twin.get(TWIN[place]) if place in TWIN else "0"} for place in places)
        good = good and all({row[3] for row in opening if row[4] == model} <= {twin.get(name)} for name, model in ((TURBINE, TURNED), (MACHINES, PUSHED), (PUMPS, LIFTED), (FANS, BLOWN_BY), (TAILGAS, CLEANED_BY), (REFRIGERATION, CHILLED_BY)))
    yield "levels", good, {"compared": levels is not None, "at": {p: "".join(sorted(at[p])) for p in places}}

    if figures is not None:
        verdict, printed = compare(rows, step, figures)
        yield verdict
        if header["measured"]:
            off = []
            for thing, quantity, value, unit, source in header["measured"]:
                known = printed.get(source.removeprefix("figure:"))
                if known is None or not math.isclose(float(value), known, rel_tol=1e-6) or quantity not in units:
                    off.append([thing, quantity, value, known])
            yield "measured", not off, {"compared": len(header["measured"]), "off": off[:3]}
    if tables is not None and header["run"]:
        yield runs(header, rows, tables)
    if header["run"]:
        twin = dict(re.findall(r"^\| ([^|]+) \| (\d) \|", levels or "", re.M))
        yield sizes(header, "1" if levels is None else twin.get(WIDTH))

    if not header["cut"]:
        twin = dict(re.findall(r"^\| ([^|]+) \| (\d) \|", levels or "", re.M))
        yield fires(table, {row[3] for row in opening if row[4] == FIRE}, "1" if levels is None else twin.get(HEATERS))

    present ={thing for thing, quantity, *_ in opening if quantity == "enthalpy"}
    good = len(streams) == len(header["connect"]) and ("-", "-") not in streams.values()
    inside = {name: (start, end) for name, start, end in header["inside"]}
    if header["cut"]:
        # Every stream has its place inside the unit, and one that crosses the unit's border does so at the same end there.
        good = good and len(inside) == len(header["inside"]) and present == set(inside) and set(streams) <= present
        good = good and all(
            [place == "-" for place in ends] == [place == "-" for place in streams.get(name, ("in", "in"))]
            for name, ends in inside.items()
        )
    else:
        good = good and present == set(streams) and len(inside) == len(header["inside"])
        good = good and {thing for thing, quantity, *_ in opening if quantity == "heat_content"} == set(inside)
    yield "streams", good, {"streams": len(present)}
    if not good:
        return

    if header["cut"]:
        yield from tower(header, table, streams, inside, step)
    else:
        yield from molecules(header, table, streams, places, step)
        if inside:
            yield from towers(header, table, inside, step)
        if "BURNERS" in places:
            yield from own_gas(header, table, step)
        if header["copy"]:
            yield from naphtha(header, table)
    shares = {hour[2] for hour in header["hour"]}
    first = {hour[1]: (table[times[0]][hour[1], "mass_flow"], float(hour[2])) for hour in header["hour"][:1]}
    late = []
    for (time, stream, share), state in zip(header["hour"], table.values()):
        flow, usual = first.get(stream, (0, 1.0))
        if not math.isclose(state[stream, "mass_flow"] * usual, flow * float(share), rel_tol=1e-9):
            late.append([time, stream, share])
    yield "changes", len(shares) == len(times) and not late, {"different": len(shares), "off": late[:3]}


def compare(rows, step, figures):
    """The check of every number that a row takes from a figure, and all figures in SI units."""
    printed = {}
    for line in figures.splitlines()[1:]:
        case, quantity, value, unit, *_ = line.split("\t")
        if re.fullmatch(r"-?(0,\d+|\d+,\d{1,2})", value):
            value = value.replace(",", ".")
        value = value.replace(",", "") if re.fullmatch(r"\d{1,3}(,\d{3})+", value) else value
        value = value.replace(".", "") if re.fullmatch(r"\d{1,3}(\.\d{3}){2,}", value) else value
        value = value.replace(" ", "") if re.fullmatch(r"\d{1,3}( \d{3})+", value) else value
        # 1.028.9 is 1028.9: with two dots, only the last one can be the decimal one.
        value = value.replace(".", "", value.count(".") - 1) if re.fullmatch(r"\d{1,3}(\.\d{3})+\.\d{1,2}", value) else value
        # A range such as 138-145 is nothing to compare with.
        number = re.match(r"[-+]?\d[\d.]*(?:[eE][-+]?\d+)?(?![-,\d.eE])", value)
        if number and unit in SI:
            printed[f"{case}/{quantity}"] = SI[unit](float(number[0]))
    compared, off = 0, []
    for time, thing, quantity, value, unit, _, source in rows:
        # A feed's joules and molecules come from its printed flow, but only its mass can be compared with it. The heat of a cooler is
        # printed itself, as what it takes out in an hour.
        if source.startswith("figure:") and (quantity == "heat" or unit not in ("J", "mol")):
            compared += 1
            known = printed.get(source.removeprefix("figure:"))
            number = -float(value) / step if quantity == "heat" else float(value)
            if known is None or not math.isclose(number, known, rel_tol=1e-6):
                off.append([time, thing, quantity, value, known])
    return ("figures", compared > 0 and not off, {"compared": compared, "off": off[:3]}), printed


def sizes(header, level):
    """The crude tower's width and height and the distance of its trays, once each. The trays together are not as tall as the tower."""
    found = {(place, quantity): float(value) for place, quantity, value, *_ in header["size"]}
    good = set(found) == SIZES and len(header["size"]) == len(SIZES)
    good = good and all(row[3:5] == ["m", level] and row[5].startswith("model:") for row in header["size"])
    if good:
        trays = {name: int(count) for name, count in header["column"]}["TOWER/tray"]
        good = 0 < trays * found["TOWER/tray", "distance"] < found["TOWER", "height"] and found["TOWER", "diameter"] > 0
    return "sizes", good, {"named": len(header["size"]), "metres": {"/".join(key): value for key, value in found.items()}}


def runs(header, rows, tables):
    """The check of every number that a row takes from a table, in the row of the run that its hour follows."""
    named = {int(time): (unit, date) for time, unit, date in header["run"]}
    read, compared, off = {}, 0, []
    for time, thing, quantity, value, unit, _, source in rows:
        if not source.startswith("table:"):
            continue
        compared += 1
        name, column = source.removeprefix("table:").split("/")
        if name == WEATHER:
            heads, *lines = (line.split("\t") for line in tables[name].splitlines())
            tenths = float(lines[int(time) // 3600][heads.index(column)])
            known, kind = (10.0 * tenths, "Pa") if column == "air_pressure" else (SI["degC"](tenths / 10.0), "K")
            if thing != "COOLING/air" or unit != kind or not math.isclose(float(value), known, rel_tol=1e-12):
                off.append([time, thing, quantity, value, known])
            continue
        if name not in read:
            heads, *lines = (line.split("\t") for line in tables[name].splitlines())
            found = (dict(zip(heads, line)) for line in lines)
            read[name] = {datetime.datetime.strptime(run["date"], "%d.%m.%Y").date().isoformat(): run for run in found}
        place, date = named[int(time)]
        known = SI["degC"](float(read[name][date][column])) if column.endswith("_c") else float(read[name][date][column])
        fits = (thing == place or thing.startswith((f"{place}.", f"{place}/"))) and unit == ("K" if column.endswith("_c") else unit)
        if not fits or not math.isclose(float(value), known, rel_tol=1e-12):
            off.append([time, thing, quantity, value, known])
    dates = [date for _, date in named.values()]
    good = compared > 0 and not off and len(set(dates)) == len(dates) and [str(time) for time in named] == [hour[0] for hour in header["hour"]]
    return "runs", good, {"compared": compared, "runs": len(set(dates)), "off": off[:3]}


def site(header, state, lines):
    """The checks of a whole site: boxes, lines and chimneys."""
    known = dict(header["known"])
    kinds = {"printed", "follows", "range", "unexplained"}
    good = len(lines) == len(header["connect"]) == len(header["known"]) and set(known) == set(lines) and set(known.values()) <= kinds
    good = good and all(("?" in ends) == (known[name] == "unexplained") for name, ends in lines.items())
    good = good and {name for name, quantity in state if quantity == "mass_flow"} == set(lines)
    good = good and all(((name, "mass_flow_printed") in state) == (known[name] == "printed") for name in lines)
    yield "lines", good, dict(collections.Counter(known.values()))
    if not good:
        return

    outside = lambda end: end in ("-", "?") or "/" in end
    flow = {name: state[name, "mass_flow"] for name in lines}
    taken = float(sum(flow[name] for name, ends in lines.items() if ends[0] == "-"))
    gaps = collections.defaultdict(fractions.Fraction)
    for name, (start, end) in lines.items():
        gaps[start] -= flow[name]
        gaps[end] += flow[name]
    boxes = {box: abs(float(gap)) / taken for box, gap in gaps.items() if not outside(box)}
    worst = max(boxes, key=boxes.get)
    yield "boxes", boxes[worst] <= CLOSE, {"boxes": len(boxes), "largest_gap": boxes[worst], "at": worst}

    off = []
    for name in lines:
        least, most = (float(state[name, f"mass_flow_{end}"]) for end in ("least", "most"))
        close = CLOSE * taken
        fits = least - close <= flow[name] <= most + close
        if known[name] in ("follows", "range"):
            fits = fits and (most - least <= FOLLOWS + close) == (known[name] == "follows")
        elif known[name] == "printed":
            fits = fits and all(abs(x - float(state[name, "mass_flow_printed"])) <= FOLLOWS + close for x in (least, most))
        if not fits:
            off.append([name, least, float(flow[name]), most])
    yield "ranges", not off, {"lines": len(lines), "off": off[:3]}

    chimneys = sorted({name for name, _ in state if name.startswith("chimney.")})
    burning = {f"chimney.{name}" for name, *_ in header["chimney"]}
    off = [name for name in chimneys if not all((name, q) in state for q in ("gauss_boaga_x", "gauss_boaga_y", "height"))]
    for name in burning:
        dry, wet, warm, area, speed = (
            float(state[name, q]) for q in ("flue_gas_dry", "flue_gas_wet", "temperature", "outlet_area", "outlet_speed")
        )
        if not (dry < wet and math.isclose(speed, wet * warm / 273.15 / area, rel_tol=1e-9)):
            off.append(name)
    yield "chimneys", burning <= set(chimneys) and not off, {"chimneys": len(chimneys), "burning": len(burning), "off": off[:3]}


def molecules(header, table, streams, places, step):
    """The balances of a file that counts molecules, in exact arithmetic."""
    formulas = {name: {a.split(":")[0]: int(a.split(":")[1]) for a in atoms.split()} for name, atoms in header["component"]}
    metals = any(quantity == "oil.Ni" for _, quantity in next(iter(table.values())))
    weights = GRAMS | METALS if metals else GRAMS

    def atoms(state, stream):
        found = collections.Counter()
        for name, formula in formulas.items():
            for element, count in formula.items():
                found[element] += count * state[stream, f"amount.{name}"]
        for element in weights:
            found[element] += state[stream, f"oil.{element}"]
        return found

    checked, off, joules, heaviest, inside = 0, [], [], 0.0, []
    for time, state in table.items():
        of = {name: atoms(state, name) for name in streams}
        for place in places:
            came = [name for name, ends in streams.items() if ends[1] == place]
            left = [name for name, ends in streams.items() if ends[0] == place]
            for element in weights:
                checked += 1
                gap = sum(of[name][element] for name in came) - sum(of[name][element] for name in left)
                if gap:
                    off.append([time, place, element, str(gap)])
            gap = sum(state[name, "enthalpy"] for name in came) + state[place, "heat"]
            gap -= sum(state[name, "enthalpy"] for name in left) + state[place, "work"]
            if gap:
                joules.append([time, place, str(gap)])
        flows = {name: float(state[name, "mass_flow"]) for name in streams}
        for name, flow in flows.items():
            grams = float(sum(n * fractions.Fraction(str(weights[e])) for e, n in of[name].items()))
            heaviest = max(heaviest, abs(flow - grams / 1e3 / step) / max(flow, 1e-9))
        came = sum(flows[name] for name, ends in streams.items() if ends[0] == "-")
        left = sum(flows[name] for name, ends in streams.items() if ends[1] == "-")
        heaviest = max(heaviest, abs(came / left - 1.0))
        inside += places_off(state, time, formulas, weights)
    yield "elements", not off, {"balances": checked, "off": off[:3]}
    yield "energy", not joules, {"balances": len(places) * len(table), "off": joules[:3]}
    yield "mass", heaviest < 1e-9, {"largest_relative_gap": heaviest}
    yield "places", not inside, {"ends": len(ENDS) * len(table), "off": inside[:3]}


def tower(header, table, streams, inside, step):
    """The balances of a file that weighs cuts: over the unit, and over every tray from its neighbours' flows."""
    kinds = [cut[0] for cut in header["cut"]] + ["water"]
    gaps = Gaps("cuts", "energy", "mass", "trays", "density")
    gap = gaps.add
    for time, exact in table.items():
        state = {key: float(value) for key, value in exact.items() if value is not None}
        into = [name for name, both in streams.items() if both[0] == "-"]
        away = [name for name, both in streams.items() if both[1] == "-"]
        crude = sum(state[name, "mass_flow"] for name in into) * step
        warmth = max(abs(state[name, "enthalpy"]) for name in into)
        for kind in kinds:
            came, left = (math.fsum(state[name, kind] for name in names) for names in (into, away))
            gap("cuts", (came - left) / crude, time, kind)
        came, left = (math.fsum(state[name, "enthalpy"] for name in names) for names in (into, away))
        units = {place for both in streams.values() for place in both} - {"-"}
        heat, work = (math.fsum(state[unit, quantity] for unit in units) for quantity in ("heat", "work"))
        gap("energy", (came + heat - left - work) / warmth, time)
        parts = math.fsum(n for (name, quantity), n in state.items() if quantity == "heat" and "/" in name)
        gap("energy", (heat - parts) / warmth, time, "the parts of the heat")
        for name in inside:
            kilograms = math.fsum(state[name, kind] for kind in kinds)
            gap("mass", (state[name, "mass_flow"] * step - kilograms) / crude, time, name)

        trays(gap, header, state, inside, step, time, "enthalpy", (crude, warmth))
    yield from gaps.told()


class Gaps:
    """The largest gap that each check found, and where."""

    def __init__(self, *checks, **limits):
        self.limits = dict.fromkeys(checks, CLOSE) | limits
        checks = list(self.limits)
        self.widest = dict.fromkeys(checks, 0.0)
        self.worst = dict.fromkeys(checks)
        self.counted = collections.Counter()

    def add(self, check, size, *where):
        self.counted[check] += 1
        size = size if size == size else math.inf  # no number is no small gap, and no later one may cover it
        if not abs(size) <= self.widest[check]:
            self.widest[check], self.worst[check] = abs(size), where

    def told(self):
        for check, size in self.widest.items():
            good = size <= self.limits[check]
            yield check, good, {"balances": self.counted[check], "largest_gap": size, "off": [] if good else [self.worst[check]]}


def trays(gap, header, state, inside, step, time, heat, wholes, arrives=()):
    """What comes to each place of a tower less what leaves it, in kg and J.

    `heat` is the quantity that its streams carry, and `wholes` are the kg and J that a gap is a part of. `arrives` names the streams of which
    only a share comes to their end.
    """
    arrives = dict(arrives)
    # The place that a tray's liquid falls to and the one that its vapor rises to. None at the ends of a column.
    below, above = {}, {}
    for name, count in header["column"]:
        for k in range(1, int(count) + 1):
            below[f"{name}.{k}"] = f"{name}.{k + 1}" if k < int(count) else None
            above[f"{name}.{k}"] = f"{name}.{k - 1}" if k > 1 else None
    ends = sorted(({place for both in inside.values() for place in both} | set(below)) - {"-"})
    balance = {place: [[], [state.get((place, "heat"), 0.0)]] for place in ends}
    fallen = {place: [state[place, "liquid_flow"] * step, state[place, "liquid_enthalpy"]] for place in below}
    risen = {
        place: [(state[place, "vapor_flow"] + state.get((place, "steam_flow"), 0.0)) * step, state[place, "vapor_enthalpy"]]
        for place in below
    }
    for place in below:
        for i in (0, 1):
            balance[place][i] += [-fallen[place][i], -risen[place][i]]
    for name, (start, end) in inside.items():
        carried = state[name, "mass_flow"] * step, state[name, heat]
        for i in (0, 1):
            if end != "-":
                balance[end][i].append(carried[i] * arrives.get(name, 1.0))
            if start in below:
                (risen if state[name, "gas_share"] == 1 else fallen)[start][i] -= carried[i]
            elif start != "-":
                balance[start][i].append(-carried[i])
    for flows, to in ((fallen, below), (risen, above)):
        for place, carried in flows.items():
            for i, whole in enumerate(wholes):
                if to[place] is None:
                    gap("trays", carried[i] / whole, time, place, "what passes the end")
                else:
                    balance[to[place]][i].append(carried[i])
    for place, (kilograms, joules) in balance.items():
        gap("trays", math.fsum(kilograms) / wholes[0], time, place, "mass")
        gap("trays", math.fsum(joules) / wholes[1], time, place, "heat")
    for place in ends:
        if (place, "vapor_density") not in state:
            continue
        kilograms = (state[place, "vapor_flow"] + state.get((place, "steam_flow"), 0.0)) * step
        volume = state[place, "gas_amount"] * GAS_J_MOL_K * state[place, "temperature"] / state[place, "pressure"]
        volume *= state.get((place, "compressibility"), 1.0)
        gap("density", state[place, "vapor_density"] * volume / kilograms - 1.0, time, place)


def washed_away(state):
    """The heat that the desalter's water took along, J: what it holds as brine, less what it held as it came."""
    held = lambda name: state[f"DESALTER/{name}", "heat_content"]
    zero = 273.15
    tap, crude = "DESALTER/wash.1", "PREHEAT/crude"
    a_kelvin = held("wash.1") / state[tap, "water"] / (state[tap, "temperature"] - zero)
    left = state[crude, "water"] - state["PREHEAT/crude.desalted", "water"]
    return held("brine.cooled") - held("wash.1") - held("wash.2") - left * a_kelvin * (state[crude, "temperature"] - zero)


def exchangers(gap, state, inside, time, whole):
    """Every exchanger of the preheat train. Returns the heat that each tower's hot streams gave there."""
    gave = collections.Counter()
    for place in sorted({end for ends in inside.values() for end in ends if end.startswith("PREHEAT/exchanger.")}):
        # The crude's streams are the train's own. The other two belong to a tower.
        crude, hot = ([None, None] for _ in range(2))
        for name, ends in inside.items():
            for i in (0, 1):
                if ends[1 - i] == place:
                    (crude if name.startswith("PREHEAT/") else hot)[i] = name
        passed = state[place, "heat_passed"]
        lost = state[hot[0], "heat_content"] - state[hot[1], "heat_content"]
        gained = state[crude[1], "heat_content"] - state[crude[0], "heat_content"]
        for size in (lost - passed, gained - passed, passed - round(passed)):
            gap("exchangers", size / whole, time, place)
        for warmer, colder in ((hot[0], crude[1]), (hot[1], crude[0])):
            gap("exchangers", max(0.0, state[colder, "temperature"] - state[warmer, "temperature"]), time, place, "crosses")
        gave[hot[0].split("/")[0]] += passed
    return gave


def gas_plant(gap, header, state, inside, step, time):
    """The gas plant's four towers stage by stage, every substance through each of its places, and the streams that it has in common with the refinery."""
    columns = [column for column in header["column"] if column[0].startswith(f"{PLANT}/")]
    came = [name for name, ends in inside.items() if ends[0] == "-"]
    whole = math.fsum(state[name, "mass_flow"] for name in came) * step
    heated = math.fsum(n for (name, quantity), n in state.items() if quantity == "heat" and name.startswith(f"{PLANT}/") and n > 0)
    trays(gap, {"column": columns}, state, inside, step, time, "heat_content", (whole, heated))

    # A tower counts as one place here: its stages say only how much flows, not of what.
    tower = {f"{name}.{k}": name for name, count in columns for k in range(1, int(count) + 1)}
    kinds = sorted({q for name, q in state if name in inside and q.startswith(("amount.", "oil_mass."))})
    most = {kind: math.fsum(state[name, kind] for name in came) for kind in kinds}
    left = collections.Counter()
    for name, ends in inside.items():
        for place, sign in zip(ends, (-1, 1)):
            for kind in kinds:
                left[tower.get(place, place), kind] += sign * state[name, kind]
    for (place, kind), amount in left.items():
        if place != "-":
            gap("parted", amount / most[kind] if most[kind] else amount, time, place, kind)

    for name, outside in JOINED.items():
        name = f"{PLANT}/{name}"
        for kind in ["mass_flow", *kinds]:
            other = math.fsum(state[stream, kind] for stream in outside)
            size = whole / step if kind == "mass_flow" else most[kind] or 1.0
            gap("joined", (state[name, kind] - other) / size, time, name, kind)
        for stream in outside:
            gap("joined", state[name, "temperature"] - state[stream, "temperature"], time, name, "temperature")
    # The refinery's books and the plant's have another zero, so only what comes in from outside can be compared.
    heat = math.fsum(n for (name, quantity), n in state.items() if quantity == "heat" and name.startswith(f"{PLANT}/"))
    gap("joined", (heat - state[PLANT, "heat"]) / heated, time, PLANT, "heat")


def towers(header, table, inside, step):
    """The two towers of a refinery that starts from crude and the train between them, what the refinery makes of their products, and its gas plant."""
    parting = {name: ends for name, ends in inside.items() if name.startswith(f"{PLANT}/")}
    inside = {name: ends for name, ends in inside.items() if name not in parting}
    gaps = Gaps("trays", "exchangers", "density", "layers", "parted", "joined", heats=HEATS)
    # The feeds of each tower's trays.
    feeds = {unit: [name for name, ends in inside.items() if name.startswith(f"{unit}/feed.") and ends[1] != f"{unit}/heater"] for unit in LAYERS}
    columns = [column for column in header["column"] if column[0].split("/")[0] in LAYERS]
    for time, exact in table.items():
        state = {key: float(value) for key, value in exact.items() if value is not None}
        fed = {unit: math.fsum(state[name, "mass_flow"] for name in names) * step for unit, names in feeds.items()}
        warmth = {unit: math.fsum(state[name, "heat_content"] for name in names) for unit, names in feeds.items()}
        smaller = min(fed.values()), min(warmth.values())
        # The refinery hands a trace of the residue on elsewhere: see `layers`.
        residue = "TOWER/residue"
        handed = (state[residue, "moved_in"] - state[residue, "moved_out"]) / state[residue, "oil"]
        trays(gaps.add, {"column": columns}, state, inside, step, time, "heat_content", smaller, {residue: 1.0 + handed})
        gas_plant(gaps.add, header, state, parting, step, time)
        gave = exchangers(gaps.add, state, inside, time, smaller[1])
        for name in inside:
            parts = state[name, "oil"] + state[name, "water"]
            gaps.add("layers", (state[name, "mass_flow"] * step - parts) / smaller[0], time, name)
        for unit, products in LAYERS.items():
            whole = fed[unit]
            read = [("oil", "moved_in", "moved_out") if product != "water" else ("oil",) for product in products]
            of = [[state[f"{unit}/{product}", what] if product else 0.0 for what in whats] for product, whats in zip(products, read)]
            of = [(row + [0.0, 0.0])[:3] for row in of]
            for i, (let_go, more, less) in enumerate(of):
                if products[i] == "water":
                    let_go = math.fsum(state[f"{unit}/{product}", "water"] for product in products if product)
                kept = state[f"{unit}.{i}", "mass_flow"] * step
                gaps.add("layers", (kept - let_go - more + less) / whole, time, f"{unit}.{i}")
            moved = math.fsum(state[unit, f"moved_{where}"] for where in ("to_the_gas", "to_the_naphtha", "behind_the_naphtha"))
            for i, what in ((1, "moved_in"), (2, "moved_out")):
                gaps.add("layers", (math.fsum(product[i] for product in of) - moved) / whole, time, f"{unit}, all {what}")
            within = math.fsum(joule for (name, quantity), joule in state.items() if quantity == "heat" and name.startswith(f"{unit}/"))
            # The refinery's books know neither the train nor a hot residue: they take in all products cold.
            kept, taken = state[residue, "heat_kept"], sum(gave.values())
            spared, handed_on = (taken, kept) if unit == "TOWER" else (kept, 0.0)
            within += spared - gave[unit] - handed_on
            # Nor do they know the water that only passes the desalter, and carries heat away.
            within -= washed_away(state) if unit == "TOWER" else 0.0
            gaps.add("heats", (within - state[unit, "heat"]) / (state[f"{unit}/heater", "heat"] + spared), time, unit)
    yield from gaps.told()


def lifted(gap, header, state, condensed):
    """The pumps of one hour. `condensed` are the kg/s of steam that leave the turbine's last part."""
    streams, wires = dict(header["lifts"]), 0.0
    places = {name for name, _ in state if name.startswith("PUMPS/")}
    gap("pumps", 0.0 if streams.keys() < places else 1.0, "a pump of the header without rows")
    flows = {pump: state[stream, "mass_flow"] for pump, stream in streams.items()} | {"PUMPS/feed-water": state["DEAERATOR", "mass_flow"], "PUMPS/condensate": condensed}
    for place in places:
        one = {quantity: value for (name, quantity), value in state.items() if name == place}
        flow, rise = one["mass_flow"], one["pressure_behind"] - one["pressure_before"]
        gap("pumps", 0.0 if rise > 0 else 1.0, place, "pressure")
        gap("pumps", one["head"] * one["density"] * PULL / rise - 1, place, "head")
        if place in flows:
            gap("pumps", (flow - flows[place]) / (flows[place] or 1.0), place, "liquid")
        if flow:
            gap("pumps", one["shaft_power"] * one["efficiency"] * one["density"] / (flow * rise) - 1, place, "shaft")
            gap("pumps", one["power"] * one["motor_efficiency"] / one["shaft_power"] - 1, place, "motor")
            gap("pumps", max(0.0, one["efficiency"] - 1, one["motor_efficiency"] - 1), place, "more than all")
        else:
            gap("pumps", one["shaft_power"] + one["power"] + one["efficiency"] + one["speed"], place, "stands still")
        wires += one["power"]
    # The unit behind a machine counts the gas as it came to the machine. So its coolers take the machine's work as well. The cracker keeps its blower's.
    of = lambda machine, quantity: math.fsum(value for (name, q), value in state.items() if name.startswith(f"MACHINES/{machine}") and q == quantity)
    work = of("", "power") - of("air-blower.", "power") - of("net-gas-2.", "power") + of("net-gas-2.", "cooled")
    gap("pumps", state["PUMPS/cooling-water", "from_coolers"] / work - 1, "what the machines leave")
    shafts = math.fsum(state[place, "shaft_power"] for place in places if place not in ELSEWHERE)
    gap("pumps", shafts / state["COOLING/PUMPS", "cooled"] - 1, "the work that ends in the water")
    gap("pumps", wires / state["PUMPS", "power"] - 1, "all pumps", "power")
    left = state["TURBINE", "power_left"] - wires - state["TURBINE", "power_after_pumps"]
    gap("pumps", left / state["TURBINE", "power"], "what the turbine has left")


def shed(gap, state, step):
    """The cooling tower of one hour: what each unit gives to its water, from all that the unit gets and keeps, and the books of water and air. What a
    kilogram of water takes comes back."""
    whole = state["COOLING", "cooled"]
    for name, (units, givers) in COOLED.items():
        gave = math.fsum(state[giver, "heat"] for giver in givers.split()) - math.fsum(state[unit, "heat"] for unit in units.split())
        gave -= math.fsum(state[f"WARMTH/{place}", "heat_passed"] for place in WARMS.get(name, ()))
        gave -= washed_away(state) if name == "oils" else 0.0
        gap("cooling", (gave / step - state[f"COOLING/{name}", "cooled"]) / whole, name)
    for name, source in (("TURBINE", "from_condenser"), ("MACHINES", "from_coolers")):
        gap("cooling", (state["PUMPS/cooling-water", source] - state[f"COOLING/{name}", "cooled"]) / whole, name)
    gap("cooling", (state["SULFUR", "heat_into_cooling_water"] / step - state["COOLING/SULFUR", "cooled"]) / whole, "SULFUR")
    givers = [name for name, quantity in state if name.startswith("COOLING/") and quantity == "cooled"]
    gap("cooling", 0.0 if len(givers) == len(COOLED) + 6 else 1.0, "heat that nobody checks")
    gap("cooling", math.fsum(state[name, "cooled"] for name in givers) / whole - 1, "all heat")
    known = UNCOOLED.union(BURNT, CHILLED, *(units.split() for units, _ in COOLED.values()))
    stray = [name for (name, quantity), joule in state.items() if quantity == "heat" and "/" not in name and joule and name not in known]
    gap("cooling", 1.0 if stray else 0.0, "heat that nobody takes", *stray)
    flow = lambda name: state[f"COOLING/{name}", "mass_flow"]
    warm = flow("warm-water")
    gap("cooling", state["PUMPS/cooling-water", "mass_flow"] / warm - 1, "the pump's water")
    gap("cooling", (warm - flow("evaporated") - flow("drift") - flow("cold-water")) / warm, "the water that falls")
    gap("cooling", (flow("evaporated") + flow("drift") + flow("blowdown") - flow("make-up")) / warm, "the water that is lost")
    more = state["COOLING/moist-air", "water_share"] - state["COOLING/air", "water_share"]
    gap("cooling", (flow("air") * more - flow("evaporated")) / warm, "the water in the air")
    # The make-up comes as cold as the water that falls out, and brings its heat above freezing along. Two records of water's heat meet here.
    cold, hot = (state[f"COOLING/{name}", "temperature"] for name in ("cold-water", "warm-water"))
    brought = flow("evaporated") * whole / warm * (cold - 273.15) / (hot - cold)
    apart = abs((state["COOLING/moist-air", "heat_taken"] - brought) / whole - 1)
    gap("cooling", 0.0 if apart <= 5e-3 else apart, "the heat in the air")
    gap("cooling", 0.0 if 0 < state["COOLING/fans", "speed_share"] <= 1 else 1.0, "the speed of the fans")
    left = state["TURBINE", "power_after_pumps"] - state["COOLING/fans", "power"] - state["TURBINE", "power_after_fans"]
    gap("cooling", left / state["TURBINE", "power"], "what the turbine has left")
    return whole / warm


def chilled(gap, state, step):
    """The loop of propane in one hour: the cold that two places need, the electricity of its machine, and the heat that both leave in the water."""
    column, drum = (state[f"COLD/{unit}", "cooled"] for unit in CHILLED)
    flow, cold, watt = state["COLD/propane", "mass_flow"], state["COLD", "cooled"], state["COLD/machine", "power"]
    before, compressed, liquid, valve = ({quantity: value for (name, quantity), value in state.items() if name == f"COLD/{place}"} for place in ("before", "compressed", "condensed", "valve"))
    heat = lambda place: place["specific_enthalpy"]
    gap("cold", (column + state["COOLING/STABILIZER", "cooled"]) * step / -state["STABILIZER/condenser", "heat"] - 1, "the column's head")
    of = lambda quantity: math.fsum(value for (name, q), value in state.items() if name.startswith("MACHINES/net-gas-2.") and q == quantity)
    work = of("power") - of("cooled") + state["PUMPS/reformer-liquid", "shaft_power"]
    gap("cold", drum * step / (work * step - state["RECONTACT2", "heat"]) - 1, "the drum")
    gap("cold", (column + drum) / cold - 1, "all cold")
    gap("cold", flow * (heat(before) - heat(valve)) / cold - 1, "what the propane takes in")
    gap("cold", flow * (heat(compressed) - heat(before)) / watt - 1, "the machine")
    gap("cold", (cold + watt) / state["COOLING/COLD", "cooled"] - 1, "heat for the tower")
    gap("cold", (heat(valve) - heat(liquid)) / heat(liquid), "the valve")
    level = [before["pressure"] / valve["pressure"] - 1, compressed["pressure"] / liquid["pressure"] - 1, before["temperature"] / valve["temperature"] - 1]
    gap("cold", max(level, key=abs), "two pressures")
    # It is colder than both places by the distance that the file names, and warmer than the water where it gives its heat away.
    coldest = min(state["RECONTACT2.0", "temperature"], state["STABILIZER/condenser", "temperature"])
    gap("cold", (coldest - state["COLD", "temperature_apart"]) / valve["temperature"] - 1, "colder than both places")
    warm = state["COOLING/warm-water", "temperature"]
    gap("cold", 0.0 if warm < liquid["temperature"] <= compressed["temperature"] else 1.0, "warmer than the water")
    # No machine does better than Carnot's.
    least = cold * (liquid["temperature"] / valve["temperature"] - 1)
    gap("cold", max(0.0, least / watt - 1), "less than any machine needs")
    gap("cold", 0.0 if 0 < state["COLD/machine", "efficiency"] < 1 else 1.0, "more than all")
    share = [before["dryness"] - 1, compressed["dryness"] - 1, liquid["dryness"], 0.0 if 0 < valve["dryness"] < 1 else 1.0]
    gap("cold", max(share, key=abs), "vapor and liquid")
    left = state["TURBINE", "power_after_fans"] - watt - state["TURBINE", "power_after_cold"]
    gap("cold", left / state["TURBINE", "power"], "what the turbine has left")


def condensed(gap, state, step):
    """The condenser behind the turbine in one hour: all the steam that is left, its heat in the water, and tubes that pass that heat."""
    own = {quantity: value for (name, quantity), value in state.items() if name == "TURBINE/condenser"}
    water = {quantity: value for (name, quantity), value in state.items() if name == "TURBINE/condenser-water"}
    heat, steam, cold, warm = own["heat_into_water"], own["temperature"], water["temperature_before"], water["temperature_warmed"]
    gap("condenser", own["condensate"] * step / state["STEAM", "left_over"] - 1, "steam")
    gap("condenser", heat / state["COOLING/TURBINE", "cooled"] - 1, "heat for the tower")
    gap("condenser", water["mass_flow"] / state["PUMPS/cooling-water", "mass_flow"] - heat / state["COOLING", "cooled"], "its share of the tower's water")
    gap("condenser", own["tubes_a_pass"] * own["passes"] * math.pi * own["tube_outer_diameter"] * own["tube_length"] / own["surface"] - 1, "surface")
    if not cold < warm < steam:
        gap("condenser", 1.0, "water warmer than the steam")
        return
    # The coefficient is the mean of the pieces that the tubes are cut into. That is not quite the one that belongs to the logarithmic mean difference.
    means = (warm - cold) / math.log((steam - cold) / (steam - warm))
    apart = abs(own["coefficient"] * own["surface"] * means / heat - 1)
    gap("condenser", 0.0 if apart <= 3e-4 else apart, "what the tubes pass")
    gap("condenser", own["tube_inner_diameter"] / own["tube_outer_diameter"] if own["tube_inner_diameter"] >= own["tube_outer_diameter"] else 0.0, "wall")


def watered(gap, state, step, steam, made):
    """The boilers' own water in one hour. `steam`: kg by the names of the rows, `made`: kg that all boilers make."""
    of = {quantity: value for (name, quantity), value in state.items() if name == "DEAERATOR"}
    let_go = math.fsum(n for name, n in steam.items() if name.startswith("to.") and (name.endswith(("-reboiler", "-feed", "-gas", "-heater.1", "-heater.2", "-heater.3"))))
    used = math.fsum(steam[f"to.{unit}"] for unit in BLOWN)
    whole = of["mass_flow"] * step
    gap("water", (of["condensate_of_the_reboilers"] * step - let_go) / whole, "what the reboilers leave")
    gap("water", (of["condensate_of_the_turbine"] * step - state["STEAM", "left_over"]) / whole, "what the turbine leaves")
    gap("water", (of["make_up"] * step - used - of["let_out_by_the_boilers"] * step) / whole, "make-up")
    comes = of["condensate_of_the_reboilers"] + of["condensate_of_the_turbine"] + of["make_up"]
    gap("water", (comes * step + steam["DEAERATOR"] - whole) / whole, "what comes")
    gap("water", (whole - made - of["let_out_by_the_boilers"] * step) / whole, "what goes to the boilers")
    ends = of["make_up_temperature"], of["temperature"], state["STEAM", "feed_water_temperature"]
    gap("water", 0.0 if ends[0] < ends[1] < ends[2] else 1.0, "the pump warms it")


def claus(gap, state):
    """The sulfur plant of one hour. Its burner stands among the fires."""
    of = lambda place, quantity: state[f"SULFUR/{place}", quantity]
    gas = lambda what: {name[1].removeprefix(f"{what}_gas."): n for name, n in state.items() if name[0] == "SULFUR" and name[1].startswith(f"{what}_gas.")}
    tail, reduced, clean = (gas(what) for what in ("tail", "reduced", "clean"))
    count = lambda gas, e: math.fsum(n * gas[name] for name, n in HELD[e].items())
    atoms = lambda e: count(clean, e)
    whole = math.fsum(tail.values())
    for e in HELD:
        gap("tailgas", (count(tail, e) - count(reduced, e)) / whole, "the last bed", e)
    amine = of("absorber", "solvent") * 3600 * SOLVENT
    for kind in ("H2S", "CO2"):
        taken = amine * (of("absorber", f"loading.{kind}") - of("regenerator", f"loading.{kind}"))
        gap("tailgas", (reduced[kind] - clean[kind] - taken) / reduced["H2S"], "the solvent", kind)
        gap("tailgas", clean[kind] / math.fsum(clean.values()) - of("absorber", f"treated_gas.{kind}"), "the clean gas", kind)
    gap("tailgas", (reduced["H2O"] - clean["H2O"] - state["SULFUR.2", "amount.H2O"]) / whole, "the quench")
    gap("tailgas", of("quench", "condensed_water") / state["SULFUR.2", "amount.H2O"] - 1, "its water")
    comes = state["REGENERATOR.1", "amount.H2S"] + state["GASREGENERATOR.1", "amount.H2S"]
    liquid = 8 * state["SULFUR.1", "amount.S8"]
    gap("sulfur", (liquid + atoms("S")) / comes - 1, "all sulfur")
    gap("sulfur", math.fsum(of(f"condenser.{i}", "sulfur") for i in (1, 2, 3)) * 1e3 / GRAMS["S"] / liquid - 1, "the liquid")
    gap("sulfur", liquid / comes / state["SULFUR", "recovered"] - 1, "what is recovered")
    gap("sulfur", tail["H2S"] / tail["SO2"] / 2 - 1, "the air")
    smoke = math.fsum(n for (name, quantity), n in state.items() if name == "SULFUR.0" and quantity.startswith("amount."))
    for kind, e in (("SO2", "S"), ("CO2", "C")):
        gap("sulfur", (state["SULFUR.0", f"amount.{kind}"] - atoms(e) - of("burner", f"flue_gas.{kind}")) / smoke, "the chimney", kind)
    air = math.fsum(state["feed.SULFUR-air", f"amount.{kind}"] for kind in ("O2", "N2"))
    gap("sulfur", (of("furnace", "air") + of("burner", "air_for_the_tail_gas") + of("burner", "air")) / air - 1, "all air")
    gives = state["SULFUR", "heat_into_steam"]
    gap("sulfur", math.fsum(of(f"condenser.{i}", "heat") for i in (1, 2, 3)) / gives - 1, "the condensers' heat")
    back = math.fsum(state[f"STEAM/to.SULFUR-{name}", "heat"] for name in ("heater.1", "heater.2", "heater.3", "regenerator-reboiler"))
    gives_all = gives + state["SULFUR", "heat_into_cooling_water"]
    gap("sulfur", (gives_all - back + of("burner", "wall_loss") + of("burner", "fuel_warmth") + state["SULFUR", "heat"]) / gives, "the unit's heat")
    takes = lambda name: state[f"STEAM/from.{name}", "steam"]
    gap("sulfur", (takes("sulfur-plant") / takes("boilers")) / (gives / (state["BOILERS/tubes", "heat"])) - 1, "the plant's steam")
    for i in (1, 2):
        kelvin = of(f"condenser.{i}", "temperature"), of(f"bed.{i}", "inlet_temperature"), of(f"bed.{i}", "outlet_temperature"), of("furnace", "temperature")
        gap("sulfur", 0.0 if sorted(kelvin) == list(kelvin) else 1.0, f"bed.{i}")


def warmed(gap, state):
    """Streams that warm each other in one hour: how near they come, and that all of the heat has a giver."""
    for feed, (givers, steam) in WARMED.items():
        gave = math.fsum(state[f"WARMTH/{giver}", "heat_passed"] for giver in givers) + state[steam, "heat"]
        gap("warmth", gave / state[feed, "heat"] - 1, feed)
    for place in sorted({name for name, _ in state if name.startswith("WARMTH/")}):
        of = {quantity: value for (name, quantity), value in state.items() if name == place}
        near = min(of["giver_in_temperature"] - of["taker_out_temperature"], of["giver_out_temperature"] - of["taker_in_temperature"])
        told = of["closest_approach"]
        good = of["heat_passed"] > 0 and of["giver_in_temperature"] > of["giver_out_temperature"] and of["taker_out_temperature"] > of["taker_in_temperature"]
        gap("warmth", 0.0 if good and NEAREST - 1e-6 <= told <= near + 1e-6 else 1.0, place)
    for place in ("TOWER/steam-coil", "TOWER/last-tubes", "FURNACE/feed-coil"):
        of = {quantity: value for (name, quantity), value in state.items() if name == place}
        near = min(of["flue_gas_before"] - of["temperature_warmed"], of["flue_gas_behind"] - of["temperature_before"])
        good = of["heat_passed"] > 0 and of["flue_gas_before"] > of["flue_gas_behind"] and of["temperature_warmed"] > of["temperature_before"]
        gap("warmth", 0.0 if good and near >= NEAREST - 1e-6 else 1.0, place)
    superheat = math.fsum(state[f"STEAM/to.{unit}", "superheat"] for unit in BLOWN if unit != "SMR")
    gap("warmth", state["TOWER/steam-coil", "heat_passed"] / superheat - 1, "the steam that the crude heater warms")
    gap("warmth", state["TOWER/last-tubes", "flue_gas_before"] / state["TOWER/steam-coil", "flue_gas_behind"] - 1, "the gas behind the coil")


def bordered(gap, state, step):
    """The balance at the border of the site in one hour, from rows of the file alone where they stand in it."""
    lines = {name.removeprefix("BORDER/"): value for (name, quantity), value in state.items() if name.startswith("BORDER/")}
    side = lambda word: math.fsum(value for name, value in lines.items() if name.startswith(f"{word}."))
    burnt = state["BORDER", "burnt"]
    left = side("in") + side("named") - side("out")
    gap("border", (left + state["BORDER", "open"]) / burnt, "what the file calls open")
    gap("border", left / burnt, "all lines")
    of = lambda what: math.fsum(value for (_, quantity), value in state.items() if quantity == what)
    # The furnace loses the same share through its walls as the others.
    furnace = lines["out.walls-of-the-furnace"] * of("gross_heat") / of("wall_loss")
    gap("border", (of("gross_heat") + furnace) / burnt - 1, "what burns")
    gap("border", lines["out.cooling-tower"] / (state["COOLING", "cooled"] * step) - 1, "the tower")
    gap("border", lines["out.fans"] / (state["COOLING/fans", "power"] * step) - 1, "the fans")
    gap("border", lines["out.brine"] / washed_away(state) - 1, "the brine")
    gap("border", (lines["out.power-left"] - state["TURBINE", "power_after_cold"] * step) / burnt, "power")
    motors = state["PUMPS", "power"] - math.fsum(value for (name, quantity), value in state.items() if name.startswith("PUMPS/") and quantity == "shaft_power")
    gap("border", lines["out.motors"] / (motors * step) - 1, "motors")
    gap("border", lines["out.walls-of-the-fires"] / of("wall_loss") - 1, "walls")


def own_gas(header, table, step):
    """The refinery's own gas from the wash to the chimneys, the steam that it raises, what that steam's turbine drives, and who takes the heat."""
    gaps, sulfide, warming = Gaps("burnt", "steam", "water", "sulfur", "tailgas", "warmth", "turbine", "condenser", "machines", "pumps", "cooling", "cold", border=BORDER), [], []
    pushes = collections.defaultdict(list)
    for machine, stream in header["pushes"]:
        pushes[machine].append(stream)
    last = {name: count for name, count in header["column"]}
    for time, exact in table.items():
        state = {key: float(value) for key, value in exact.items() if value is not None}
        amounts = lambda stream: {q: n for (name, q), n in state.items() if name == stream and q.startswith("amount.")}
        gap = lambda check, size, *where: gaps.add(check, size, time, *where)

        gas = amounts("FUELGAS.0")
        whole = math.fsum(gas.values())
        sulfide.append(1e6 * gas["amount.H2S"] / whole)
        shares, warm = [], []
        for i, (unit, heater) in enumerate(BURNT.items()):
            of = {quantity: value for (name, quantity), value in state.items() if name == heater}
            shares.append(of["fuel_share"])
            warm.append(of["fuel_warmth"] / of["gross_heat"])
            for kind, amount in amounts(f"BURNERS.{i}").items():
                gap("burnt", (amount - shares[-1] * gas[kind]) / whole, unit, kind)
            gap("burnt", of["fuel"] / (shares[-1] * state["FUELGAS.0", "mass_flow"] * step) - 1, unit, "fuel")
            if unit == "SULFUR":
                continue
            flue = amounts(f"{unit}.0")
            blown = math.fsum(flue.values())
            for kind, amount in flue.items():
                gap("burnt", (amount - of.get(f"flue_gas.{kind[7:]}", 0.0)) / blown, unit, "flue gas", kind)
            gap("burnt", math.fsum(amounts(f"feed.{unit}-air").values()) / of["air"] - 1, unit, "air")
            gap("burnt", state[f"{unit}.0", "temperature"] / of["stack_temperature"] - 1, unit, "chimney")
            gave = of["heat"] + coil(state, heater, float) + of["wall_loss"] + of["fuel_warmth"]
            gap("burnt", (gave + state[unit, "heat"]) / of["gross_heat"], unit, "heat")
        gap("burnt", math.fsum(shares) - 1, "all shares")
        # The law of the fire takes the heat of sulfur dioxide for that of carbon dioxide, and the ledger knows both. That is worth 3e-8 of the fuel.
        gap("burnt", max(0.0, max(warm) - min(warm) - 1e-7), "the warmth that the gas brings")
        gap("burnt", min(0.0, *shares), "a share below nothing")
        for stage, stream in (("stage.1", "GASABSORBER.0"), ("stage.7", "GASABSORBER.1")):
            gap("burnt", state[f"GASABSORBER/{stage}", "temperature"] / state[stream, "temperature"] - 1, stream)
        rich = amounts("GASABSORBER.1")
        load = rich["amount.H2S"] / rich["amount.C5H13NO2"]
        gap("burnt", load / state["GASABSORBER", "loading.H2S"] - 1, "the load of the solvent")
        gap("burnt", load / state["GASABSORBER/stage.7", "loading.H2S"] - 1, "the load in the last stage")
        column = state["GASREGENERATOR/reboiler", "heat"] + state["GASREGENERATOR/coolers", "heat"]
        gap("burnt", (column - state["GASREGENERATOR", "heat"]) / state["GASREGENERATOR/reboiler", "heat"], "the regenerator's heats")

        steam = {name.removeprefix("STEAM/"): n for (name, quantity), n in state.items() if quantity == "steam"}
        made = math.fsum(n for name, n in steam.items() if name.startswith("from."))
        used = math.fsum(n for name, n in steam.items() if name.startswith("to.")) + steam["DEAERATOR"]
        watered(gap, state, step, steam, made)
        claus(gap, state)
        warmed(gap, state)
        bordered(gap, state, step)
        gap("steam", (made - used - state["STEAM", "left_over"]) / made, "all steam")
        for unit, feed in BLOWN.items():
            kilograms = state[f"feed.{feed}", "amount.H2O"] * WATER_KG_MOL
            # The molar masses of water here and in FORL need not have the same last digit.
            gap("steam", max(0.0, abs(kilograms / steam[f"to.{unit}"] - 1) - 1e-4), unit)
        for name in [name for name in steam if name.endswith("-reboiler")]:
            place = name.removeprefix("to.").removesuffix("-reboiler").replace("-", "/")
            whole = (place, "heat") in state and "/" in place
            place = place if whole else f"{place}.{last[place]}" if place in last else f"{place}/reboiler"
            gap("steam", state[f"STEAM/{name}", "heat"] / state[place, "heat"] - 1, place, "heat")
            if (place, "temperature") in state:
                gap("steam", state[f"STEAM/{name}", "reboiler_temperature"] / state[place, "temperature"] - 1, place, "temperature")

        mains = ("STEAM", "STEAM/middle", "STEAM/low", "TURBINE/condenser")
        level = {state[main, "pressure"]: i for i, main in enumerate(mains)}
        takes = [0.0] * 4
        for name in [name for name in steam if name.startswith("to.")]:
            pressure = state[f"STEAM/{name}", "main_pressure"]
            # A feed that needs no steam names no main.
            gap("steam", 0.0 if pressure or steam[name] == 0 else 1.0, name, "from no main")
            if pressure:
                takes[level[pressure]] += steam[name]
        takes[2] += steam["DEAERATOR"]
        flow, power = made, 0.0
        for i, (before, behind) in enumerate(zip(mains, mains[1:])):
            flow -= takes[i]
            part = {quantity: value for (name, quantity), value in state.items() if name == f"TURBINE/part.{i + 1}"}
            full = part["greatest_steam"] * step
            gap("turbine", (part["steam"] + part["steam_around"]) / flow - 1, before, "steam")
            fall = flow * (state[before, "specific_enthalpy"] - state[behind, "specific_enthalpy"])
            gap("turbine", fall / (part["power"] * step) - 1, behind, "heat")
            gap("turbine", max(0.0, part["power"] / part["ideal_power"] - 1), behind, "more than its ideal power")
            gap("turbine", max(0.0, part["steam"] / full - 1), behind, "more than it can swallow")
            gap("turbine", 0.0 if part["steam_around"] == 0 else part["steam"] / full - 1, behind, "steam goes around a part that is not full")
            gap("turbine", max(0.0, state[behind, "dryness"] - 1, -state[behind, "dryness"]), behind, "dryness")
            power += part["power"]
        gap("turbine", flow / state["STEAM", "left_over"] - 1, "the condenser", "steam")
        gap("turbine", power / state["TURBINE", "power"] - 1, "all parts", "power")
        condensed(gap, state, step)

        needed = 0.0
        for machine, streams in pushes.items():
            flow, came = math.fsum(state[stream, "mass_flow"] for stream in streams), None
            count = sum(name.startswith(f"{machine}.") and quantity == "power" for name, quantity in state)
            for place in (f"{machine}.{i + 1}" for i in range(count)):
                one = {quantity: value for (name, quantity), value in state.items() if name == place}
                gap("machines", one["mass_flow"] / flow - 1, place, "gas")
                gained = flow * (one["specific_enthalpy_behind"] - one["specific_enthalpy_before"])
                gap("machines", gained / one["power"] - 1, place, "heat")
                gap("machines", max(0.0, one["ideal_power"] / one["power"] - 1), place, "less than its ideal power")
                gap("machines", max(0.0, one["pressure_before"] / one["pressure_behind"] - 1), place, "pressure")
                if came:
                    gap("machines", one["pressure_before"] / came["pressure_behind"] - 1, place, "pressure before it")
                    if not came.get("drained"):
                        given = flow * (came["specific_enthalpy_behind"] - one["specific_enthalpy_before"])
                        gap("machines", given / came["cooled"] - 1, place, "the cooler before it")
                flow -= one.get("drained", 0.0)
                needed, came = needed + one["power"], one
            gap("machines", 0.0 if count else 1.0, machine, "no step")
        gap("machines", needed / state["MACHINES", "power"] - 1, "all machines", "power")
        left = state["TURBINE", "power"] - needed - state["TURBINE", "power_left"]
        gap("machines", left / state["TURBINE", "power"], "what the turbine has left")
        lifted(gap, header, state, state["STEAM", "left_over"] / step)
        # The water's two temperatures stay, so each kilogram takes the same heat in every hour.
        warming.append(shed(gap, state, step))
        gap("cooling", warming[-1] / warming[0] - 1, "the warming of the water")
        chilled(gap, state, step)
    yield from gaps.told()
    most, mean = max(sulfide), math.fsum(sulfide) / len(sulfide)
    yield "law", 0 < mean <= LAW[1] and most <= LAW[0], {"hours": len(sulfide), "most_ppm": most, "mean_ppm": mean, "allowed": LAW}


def naphtha(header, table):
    """The naphtha that is treated once more beside the reformer's, and the stripper behind its bed."""
    off, gaps = [], Gaps("treated")
    for time, exact in table.items():
        for copy, stream in header["copy"]:
            same = [quantity for name, quantity in exact if name == stream and quantity.startswith(("amount.", "oil", "enthalpy", "mass_flow"))]
            off += [[time, copy, quantity] for quantity in same if exact[copy, quantity] != exact[stream, quantity]]
            if not same or abs(exact[copy, "temperature"] - exact[stream, "temperature"]) > 1e-6:
                off.append([time, copy, "temperature"])
        state = {key: float(value) for key, value in exact.items() if value is not None}
        held = lambda stream: math.fsum(n for (name, quantity), n in state.items() if name == stream and quantity.startswith("amount."))
        taken = exact["HEADER.1", "amount.H2"] - exact["NAPHTHATREATER.2", "amount.H2"]
        gaps.add("treated", (float(taken) - state["NAPHTHATREATER/drum", "hydrogen_dissolved"]) / float(taken), time, "hydrogen")
        treated, vapor = held("NAPHTHATREATER.0"), held("NAPHTHATREATER.1")
        # From the condenser down to the reboiler: what falls from above, and what rises from below.
        trays = sum(name.startswith("NAPHTHATREATER/stage.") and quantity == "temperature" for name, quantity in state)
        places = ["condenser", *(f"stage.{i + 1}" for i in range(trays)), "reboiler"]
        at = lambda i, quantity: state[f"NAPHTHATREATER/{places[i]}", quantity]
        rises = lambda i: vapor if i == 0 else at(i, "gas_amount") if i < len(places) else 0.0
        fed = int(state["NAPHTHATREATER/feed", "stage"])
        for i, place in enumerate(places):
            comes = (at(i - 1, "liquid_amount") if i else 0.0) + rises(i + 1) + (treated + vapor if i == fed else 0.0)
            gaps.add("treated", (comes - at(i, "liquid_amount") - rises(i)) / treated, time, place)
        gaps.add("treated", at(-1, "liquid_amount") / treated - 1, time, "the bottoms")
    yield "copies", not off, {"streams": len(header["copy"]), "off": off[:3]}
    yield from gaps.told()


def coil(state, heater, number):
    """What a heater gives to steam besides, J (RC-33.89)."""
    return number(state.get(("TOWER/steam-coil", "heat_passed")) or 0) if heater == "TOWER/heater" else number(0)


def fires(table, found, level):
    """Every heater's fire, and every exchanger between a unit's feed and its outlet."""
    off, count, worst = [], 0, 0.0
    for time, state in table.items():
        burned = []
        for place in [place for place, quantity in state if quantity == "gross_heat"]:
            count += 1
            of = {quantity: float(value) for (name, quantity), value in state.items() if name == place and value is not None}
            gross = of["gross_heat"]
            gives = of["heat"] + coil(state, place, float)
            worst = max(worst, abs((gives + of["stack_loss"] + of["wall_loss"]) / gross - 1))
            carbon, water, nitrogen, oxygen = (of[f"flue_gas.{gas}"] / gross for gas in ("CO2", "H2O", "N2", "O2"))
            sulfur = of.get("flue_gas.SO2", 0.0) / gross
            air = of["air"] / gross
            # Per joule of fuel: its carbon, its hydrogen, its sulfur, and what oxygen and nitrogen the flue gas holds beyond the air's.
            more = carbon + sulfur + water / 2 + oxygen - air * AIR_OXYGEN
            burned.append((carbon, water, sulfur, more, nitrogen - air * (1 - AIR_OXYGEN)))
            if min(of["heat"], of["stack_loss"], of["wall_loss"], oxygen) <= 0:
                off.append([time, place, "a part that is not there"])
        for one in burned[1:]:
            if any(abs(a - b) > CLOSE * burned[0][0] for a, b in zip(one, burned[0])):
                off.append([time, "another fuel, or not burned in air"])
        for place in sorted({place for place, quantity in state if quantity == "heat_passed" and not place.startswith(("PREHEAT/", "DESALTER/", "WARMTH/", "TOWER/", "FURNACE/"))}):
            at = lambda quantity: float(state.get((place, quantity)) or 0)
            ends = [at(f"{stream}_temperature") for stream in ("feed_in", "outlet_out", "feed_out", "outlet_in")]
            near = min(ends[1] - ends[0], ends[3] - ends[2])
            if not (0 < ends[0] < ends[2] and 0 < at("closest_approach") <= near * (1 + CLOSE) and at("heat_passed") > 0):
                off.append([time, place, ends])
    good = count > 0 and not off and worst < CLOSE and found == {level}
    return "fires", good, {"fires": count, "largest_relative_gap": worst, "levels": sorted(found), "off": off[:3]}


def places_off(state, time, formulas, weights):
    """What does not fit between the places inside the units and the streams that leave them, in one hour."""
    off = []

    def same(what, inner, outer, allowed):
        if not math.isclose(inner, outer, rel_tol=allowed):
            off.append([time, what, float(inner), float(outer)])

    for place, stream in ENDS.items():
        same(place, state[place, "temperature"], state[stream, "temperature"], 1e-9)
    # Every place whose gas is given in full holds a whole.
    whole = collections.Counter()
    for (name, quantity), share in state.items():
        if quantity.startswith("mole_fraction.") and name.startswith(("SMR/", "SHIFT/", "REFORMER/")):
            whole[name] += share
    for name, share in whole.items():
        same(f"the gas at {name}", share, 1, 1e-12)
    # What leaves the last bed, by kind of molecule. A ring has two hydrogen atoms fewer than a chain and an aromatic eight.
    kinds = collections.Counter()
    for name, formula in formulas.items():
        carbon, hydrogen = formula.get("C", 0), formula.get("H", 0)
        kind = {2: "paraffins", 0: "naphthenes", -6: "aromatics"}.get(hydrogen - 2 * carbon) if carbon else name
        kinds[kind] += state["REFORMER.0", f"amount.{name}"]
    for kind in ("H2", "paraffins", "naphthenes", "aromatics"):
        share = kinds[kind] / sum(kinds.values())
        same(f"the reformer's {kind}", state["REFORMER/bed.4@1", f"mole_fraction.{kind}"], share, 1e-6)
    # All the gas at a place is what the streams around the unit carry, and between two beds only heat comes in.
    for place, stream in [
        ("REFORMER/bed.1@0", "NAPHTHA.0"),
        ("REFORMER/bed.4@1", "REFORMER.0"),
        ("SMR/tube@0", "feed.natural-gas-and-steam"),
        ("SMR/tube@1", "SMR.0"),
        ("SHIFT/bed.1@0", "SMR.0"),
        ("SHIFT/bed.3@1", "SHIFT.0"),
    ]:
        carried = sum(n for (name, quantity), n in state.items() if name == stream and quantity.startswith("amount."))
        same(f"the gas through {place}", state[place, "gas_amount"], carried, 1e-6)
    for bed in (1, 2, 3):
        out, into = (state[f"REFORMER/bed.{n}", "gas_amount"] for n in (f"{bed}@1", f"{bed + 1}@0"))
        same(f"the gas between beds {bed} and {bed + 1}", out, into, 0.0)
    for bed in (1, 2):
        out, into = (state[f"SHIFT/bed.{n}", "gas_amount"] for n in (f"{bed}@1", f"{bed + 1}@0"))
        same(f"the gas between shift beds {bed} and {bed + 1}", out, into, 0.0)
    # A stream that carries oil and gas is as much gas as is not oil. Inside a tower oil and water are weighed, and part of the oil is vapor.
    for (name, quantity), share in state.items():
        if quantity == "gas_share" and "/" not in name and share not in (None, 0, 1):
            oil = sum(fractions.Fraction(str(weights[e])) * state[name, f"oil.{e}"] for e in weights) / 1000
            same(f"the gas in {name}", share, 1 - oil / (state[name, "mass_flow"] * 3600), 1e-9)
    for place in ("SMR/tube@1", "SHIFT/bed.3@1", "ABSORBER/stage.1"):
        amounts = {q.split(".")[1]: n for (name, q), n in state.items() if name == ENDS[place] and q.startswith("amount.")}
        for (name, quantity), share in state.items():
            if name == place and quantity.startswith("mole_fraction."):
                gas = quantity.split(".")[1]
                same(f"{place} {gas}", share, amounts[gas] / sum(amounts.values()), 1e-6)

    heaters = sum(n for (name, quantity), n in state.items() if name.startswith("REFORMER/heater.") and quantity == "heat")
    passed = state["REFORMER/exchanger", "heat_passed"]
    same("the reformer's heaters and its exchanger", heaters + passed, state["REFORMER", "heat"], 1e-9)
    same("the drum's cooler and the exchanger", state["REFSEP/cooler", "heat"] - passed, state["REFSEP", "heat"], 0.0)
    coolers = sum(n for (name, quantity), n in state.items() if name.startswith("SHIFT/cooler.") and quantity == "heat")
    same("the coolers before the shift beds", coolers, state["SHIFT", "heat"], 1e-9)
    tubes, rest = (state[f"FURNACE/{part}", "heat"] for part in ("tubes", "steam-and-walls"))
    same("the furnace's heats", tubes + rest, state["FURNACE", "heat"], 0.0)
    same("the heat from the furnace to the tubes", -tubes, state["SMR", "heat"], 0.0)
    fired = sum(n for (_, quantity), n in state.items() if quantity == "net_heat")
    same("the tubes' share of the fire", -tubes, fired * state["FURNACE", "tubes_share"], 1e-6)
    column = state["REGENERATOR/reboiler", "heat"] + state["REGENERATOR/coolers", "heat"]
    same("the regenerator's heats", column, state["REGENERATOR", "heat"], 0.0)
    tube = sorted((float(state[name, "depth"]), float(n)) for (name, quantity), n in state.items() if quantity == "heat_per_length")
    watts = sum((b[0] - a[0]) * (a[1] + b[1]) / 2 for a, b in zip(tube, tube[1:])) * float(state["SMR", "tubes"])
    # Straight lines between the places. The tubes' own sum is also a tenth of a percent off the ledger's.
    same("the steam reformer's heat", watts * 3600, state["SMR", "heat"], 5e-3)
    for unit, before, after, sign, quantity in [
        ("REFORMER", "NAPHTHA.0", "REFORMER.0", 1, "hydrogen_made"),
        ("SMR", "feed.natural-gas-and-steam", "SMR.0", 1, "hydrogen_made"),
        ("SHIFT", "SMR.0", "SHIFT.0", 1, "hydrogen_made"),
        ("HYDROTREATER", "HTGAS.0", "HYDROTREATER.0", -1, "hydrogen_used"),
    ]:
        if sign * (state[after, "amount.H2"] - state[before, "amount.H2"]) != state[unit, quantity]:
            off.append([time, unit, quantity])
    return off


# One fault for each check: the row it goes into (object, quantity), its column, and what becomes of it there. The first
# three go into the last hour only, the others into every hour.
FAULTS = {
    "rows": ("SMR.0", "temperature", 4, lambda _: "Pa"),
    "time": ("SMR.0", "temperature", 0, lambda x: str(int(x) + 1)),
    "order": ("NAPHTHA.0", "temperature", 3, lambda _: "300"),
    "origins": ("HEADER.0", "amount.H2", 5, lambda _: "printed"),
    "levels": ("SMR", "work", 5, lambda _: "2"),
    "figures": ("REFORMER/bed.2@0", "temperature", 3, lambda x: str(float(x) + 0.1)),
    "streams": ("SMR.0", "enthalpy", 1, lambda _: "SMR.9"),
    "elements": ("PURGE.1", "amount.CH4", 3, lambda x: x[:-1] + str((int(x[-1]) + 1) % 10)),
    "energy": ("KNOCKOUT", "heat", 3, lambda x: str(int(x) + 1)),
    "mass": ("PSA.1", "mass_flow", 3, lambda x: str(float(x) * 1.0001)),
    "places": ("REFORMER/bed.4@1", "temperature", 3, lambda x: str(float(x) + 1.0)),
    "fires": ("REFORMER/heater.2", "stack_loss", 3, lambda x: str(float(x) * 1.000001)),
}
FAULTS_OF_A_CRUDE_REFINERY = {
    **FAULTS,
    "levels": ("COKER", "work", 5, lambda _: "2"),
    "figures": ("COKER/drum", "pressure", 3, lambda x: str(float(x) + 1.0)),
    "streams": ("VACUUM/reflux", "heat_content", 1, lambda _: "VACUUM/flux"),
    "trays": ("VACUUM/tray.5", "liquid_flow", 3, lambda x: str(float(x) * 1.000001)),
    "exchangers": ("TOWER/gas_oil.warm", "temperature", 3, lambda x: str(float(x) - 60.0)),
    "density": ("TOWER/tray.17", "vapor_density", 3, lambda x: str(float(x) * 1.000001)),
    "layers": ("TOWER/diesel", "oil", 3, lambda x: str(float(x) * 1.000001)),
    "parted": ("GASPLANT/lean-gas", "amount.H2", 3, lambda x: str(float(x) * 1.000001)),
    "joined": ("GASPLANT.1", "temperature", 3, lambda x: str(float(x) + 0.001)),
    "heats": ("TOWER/heater", "heat", 3, lambda x: str(float(x) * 1.05)),
    "burnt": ("COKER/heater", "flue_gas.SO2", 3, lambda x: str(float(x) * 1.001)),
    "law": ("FUELGAS.0", "amount.H2S", 3, lambda x: str(float(x) * 20)),
    "steam": ("STEAM/to.SPLITTER-reboiler", "steam", 3, lambda x: str(float(x) * 1.0001)),
    "water": ("DEAERATOR", "make_up", 3, lambda x: str(float(x) * 1.0001)),
    "sulfur": ("SULFUR/condenser.3", "sulfur", 3, lambda x: str(float(x) * 1.0001)),
    "tailgas": ("SULFUR", "clean_gas.H2S", 3, lambda x: str(float(x) * 1.0001)),
    "warmth": ("WARMTH/diesel-to-DEHEXANIZER-feed", "taker_out_temperature", 3, lambda x: str(float(x) + 60.0)),
    "border": ("BORDER/out.cooling-tower", "heat", 3, lambda x: str(float(x) * 1.000001)),
    "turbine": ("TURBINE/part.2", "power", 3, lambda x: str(float(x) * 1.0001)),
    "condenser": ("TURBINE/condenser", "coefficient", 3, lambda x: str(float(x) * 1.001)),
    "machines": ("MACHINES/rich-gas.2", "power", 3, lambda x: str(float(x) * 1.0001)),
    "pumps": ("PUMPS/diesels", "shaft_power", 3, lambda x: str(float(x) * 1.0001)),
    "cooling": ("COOLING/evaporated", "mass_flow", 3, lambda x: str(float(x) * 1.0001)),
    "cold": ("COLD/machine", "power", 3, lambda x: str(float(x) * 1.0001)),
    "copies": ("feed.NAPHTHATREATER-naphtha", "temperature", 3, lambda x: str(float(x) + 0.001)),
    "treated": ("NAPHTHATREATER/stage.9", "liquid_amount", 3, lambda x: str(float(x) * 1.000001)),
    # The line in the header. The tower gets shorter than its trays need.
    "sizes": ("TOWER", "height", 3, lambda _: "20"),
    "runs": ("CRACKER/regenerator", "temperature", 3, lambda x: str(float(x) + 0.1)),
}
FAULTS_OF_CUTS = {
    "rows": ("CDU.diesel", "temperature", 4, lambda _: "Pa"),
    "time": ("CDU.diesel", "temperature", 0, lambda x: str(int(x) + 1)),
    "order": ("feed.steam", "pressure", 3, lambda _: "300000"),
    "origins": ("CDU.diesel", "water", 5, lambda _: "printed"),
    "levels": ("CDU", "work", 5, lambda _: "2"),
    "figures": ("feed.crude", "temperature", 3, lambda x: str(float(x) + 0.1)),
    "streams": ("CDU.reflux", "enthalpy", 1, lambda _: "CDU.flux"),
    "cuts": ("CDU.residue", "cut.30", 3, lambda x: str(float(x) + 0.01)),
    "energy": ("CDU/condenser", "heat", 3, lambda x: str(float(x) * 1.000001)),
    "mass": ("CDU.reflux", "mass_flow", 3, lambda x: str(float(x) * 1.000001)),
    "trays": ("CDU/tray.17", "liquid_flow", 3, lambda x: str(float(x) * 1.000001)),
    "density": ("CDU/tray.17", "vapor_density", 3, lambda x: str(float(x) * 1.000001)),
}


FAULTS_OF_A_SITE = {
    "rows": ("crude", "mass_flow", 4, lambda _: "Pa"),
    "time": ("crude", "mass_flow", 0, lambda x: str(int(x) + 1)),
    "origins": ("crude", "mass_flow", 5, lambda _: "printed"),
    "levels": ("crude", "mass_flow", 5, lambda _: "2"),
    "figures": ("reformer", "electricity", 3, lambda x: str(float(x) * 1.0001)),
    "lines": ("crude", "mass_flow_printed", 1, lambda _: "crud"),
    "boxes": ("reformate", "mass_flow", 3, lambda x: str(float(x) * 1.000001)),
    "ranges": ("lpg_to_sale", "mass_flow_most", 3, lambda x: str(float(x) / 2)),
    "chimneys": ("chimney.e1", "outlet_speed", 3, lambda x: str(float(x) * 1.0001)),
}


def self_test(lines, levels, figures, tables):
    passed = True
    cuts, whole, crude = (any(line.startswith(key) for line in lines) for key in ("# cut\t", "# site\t", "# run\t"))
    faults = FAULTS_OF_A_SITE if whole else FAULTS_OF_CUTS if cuts else FAULTS_OF_A_CRUDE_REFINERY if crude else FAULTS
    for name, (thing, quantity, column, change) in faults.items():
        places = [i for i, line in enumerate(lines) if line.split("\t")[1:3] == [thing, quantity]]
        spoiled = list(lines)
        for i in places[-1:] if name in ("rows", "time", "order") else places:
            cells = lines[i].split("\t")
            cells[column] = change(cells[column])
            spoiled[i] = "\t".join(cells)
        found = [known for known, ok, _ in check(spoiled, levels, figures, tables) if not ok]
        say("self-test", name in found, fault=name, found=found)
        passed = passed and name in found
    if whole:
        return passed
    if cuts:
        spoiled = [re.sub(r"^(# measured\tCDU/tray\.42\ttemperature\t).*?\t", r"\g<1>600.15\t", line) for line in lines]
        found = [known for known, ok, _ in check(spoiled, levels, figures, tables) if not ok]
        say("self-test", found == ["measured"], fault="measured", found=found)
        passed = passed and found == ["measured"]
    still = [re.sub(r"^(# hour\t\d+\t[\w.]+\t).*", r"\g<1>1.000", line) for line in lines]
    found = [known for known, ok, _ in check(still, levels, figures, tables) if not ok]
    say("self-test", found == ["changes"], fault="changes", found=found)
    return passed and found == ["changes"]


def say(name, ok, **counted):
    now = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
    print(json.dumps({"ts": now, "check": name, "ok": bool(ok), **counted}))


def main():
    options = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    options.add_argument("file", type=pathlib.Path)
    options.add_argument("--levels", type=pathlib.Path)
    options.add_argument("--figures", type=pathlib.Path)
    options.add_argument("--tables", type=pathlib.Path, help="the folder of the tables that the file names")
    options.add_argument("--self-test", action="store_true")
    options = options.parse_args()
    lines = options.file.read_text().splitlines()
    levels, figures = (path and path.read_text() for path in (options.levels, options.figures))
    tables = options.tables and {table.name: table.read_text() for table in [*options.tables.glob("*_runs.tsv"), options.tables / WEATHER]}
    if options.self_test:
        return self_test(lines, levels, figures, tables)
    passed = True
    for name, ok, counted in check(lines, levels, figures, tables):
        say(name, ok, **counted)
        passed = passed and ok
    return passed


if __name__ == "__main__":
    try:
        sys.exit(0 if main() else 1)
    except (OSError, Unreadable, KeyError, ValueError, IndexError) as error:
        print(f"check_state: {type(error).__name__}: {error}", file=sys.stderr)
        sys.exit(2)
