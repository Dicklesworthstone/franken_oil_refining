#!/usr/bin/env python3
"""Check a plant state file (RC-33.7) without FORL: what the header promises, and every balance, in exact arithmetic.

    python3 -I scripts/plant/check_state.py FILE [--levels docs/twin.md] [--figures tests/fixtures/plant/figures.tsv]
    python3 -I scripts/plant/check_state.py FILE --levels ... --figures ... --self-test

The format is described in crates/forl-flowsheet/examples/plant_state.rs. One JSON line per check goes to standard output, with
ts, check, ok and what was counted. Exit 0 only if every check passes, 1 if one fails, 2 if the file cannot be read.

- rows:      seven columns, a known unit, one unit and at most one row per time, object and quantity
- time:      whole steps from the start, each one named in the header with its hour, and the start in UTC
- order:     every hour has the same rows in the same order, and the same values are empty
- origins:   a model's number has a level from 1 to 4, an invented one 0, a figure `printed`; an empty value has neither level
             nor source
- levels:    every unit has one level; with --levels it is the one in docs/twin.md
- figures:   with --figures, every number from a figure is the printed one in SI units
- streams:   the header names every stream once, with both ends, and its rows are there
- elements:  for every hour, unit and element, as much leaves as comes
- energy:    for every hour and unit, enthalpy in + heat = enthalpy out + work
- mass:      the mass flows printed for the streams agree with their elements, and the feeds' with the products'
- places:    what a model says inside a unit ends in what leaves the unit, and the parts of its heat add up
- changes:   the stream named in the header brings its share of the first hour's mass, and another one in every hour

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
UNITS = {"kg/s", "K", "Pa", "J", "mol", "kg", "m", "1", "W/m", "kg/kg", "mol/mol", "kg/m3"}
GRAMS = {"C": 12.011, "H": 1.008, "N": 14.007, "O": 15.999, "S": 32.06}
# The rows of docs/twin.md that speak for the units with a published model.
TWIN = {
    "REFORMER": "Catalytic reformer",
    "SMR": "Steam reformer, tubes",
    "HYDROTREATER": "Hydrotreater, bed",
    "ABSORBER": "Amine absorber and its regenerator, MDEA",
    "REGENERATOR": "Amine absorber and its regenerator, MDEA",
}
# The last place in a unit and the stream that leaves there.
ENDS = {
    "REFORMER/bed.4@1": "REFORMER.0",
    "SMR/tube@1": "SMR.0",
    "HYDROTREATER/bed@1": "HYDROTREATER.0",
    "ABSORBER/stage.1": "ABSORBER.0",
    "ABSORBER/stage.7": "ABSORBER.1",
}
SI = {
    "1": lambda x: x,
    "degC": lambda x: x + 273.15,
    "degF": lambda x: (x + 459.67) / 1.8,
    "K": lambda x: x,
    "m": lambda x: x,
    "kg": lambda x: x,
    "t": lambda x: 1e3 * x,
    "t/h": lambda x: x / 3.6,
    "bar": lambda x: 1e5 * x,
    "kPa": lambda x: 1e3 * x,
    "MPa": lambda x: 1e6 * x,
    "psia": lambda x: 6894.757 * x,
    "kg/m3": lambda x: x,
    "g/cm3": lambda x: 1e3 * x,
}


class Unreadable(Exception):
    pass


def check(lines, levels=None, figures=None):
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
        allowed = {"model": "1234", "invented": "0", "figure": ["printed"], "none": [""]}.get(kind, "")
        return row[3] in list(allowed) and (kind == "none") == row[2]

    odd = [row for row in opening if not fits(row)]
    kinds = collections.Counter(row[4].split(":")[0] for row in opening)
    yield "origins", not odd, {**kinds, "odd": odd[:3]}

    streams = {name: (start, end) for name, start, end in header["connect"]}
    places = sorted({end for ends in streams.values() for end in ends} - {"-"})
    at = collections.defaultdict(set)
    for thing, quantity, _, level, _ in opening:
        if quantity in ("heat", "work") and "/" not in thing:
            at[thing].add(level)
    good = set(at) == set(places) and all(len(found) == 1 for found in at.values())
    if levels is not None:
        twin = dict(re.findall(r"^\| ([^|]+) \| (\d) \|", levels, re.M))
        good = good and all(at[place] == {twin.get(TWIN[place]) if place in TWIN else "0"} for place in places)
    yield "levels", good, {"compared": levels is not None, "at": {p: "".join(sorted(at[p])) for p in places}}

    if figures is not None:
        printed = {}
        for line in figures.splitlines()[1:]:
            case, quantity, value, unit, *_ = line.split("\t")
            # A range such as 138-145 or a decimal comma is nothing to compare with.
            number = re.match(r"[-+]?\d[\d.]*(?:[eE][-+]?\d+)?(?![-,\d.eE])", value)
            if number and unit in SI:
                printed[f"{case}/{quantity}"] = SI[unit](float(number[0]))
        compared, off = 0, []
        for time, thing, quantity, value, unit, _, source in rows:
            # A feed's joules and molecules come from its printed flow, but only its mass can be compared with it.
            if source.startswith("figure:") and unit not in ("J", "mol"):
                compared += 1
                known = printed.get(source.removeprefix("figure:"))
                if known is None or not math.isclose(float(value), known, rel_tol=1e-6):
                    off.append([time, thing, quantity, value, known])
        yield "figures", compared > 0 and not off, {"compared": compared, "off": off[:3]}

    present = {thing for thing, quantity, *_ in opening if quantity == "enthalpy"}
    good = len(streams) == len(header["connect"]) and present == set(streams) and ("-", "-") not in streams.values()
    yield "streams", good, {"streams": len(streams)}
    if not good:
        return

    formulas = {name: {a.split(":")[0]: int(a.split(":")[1]) for a in atoms.split()} for name, atoms in header["component"]}

    def atoms(state, stream):
        found = collections.Counter()
        for name, formula in formulas.items():
            for element, count in formula.items():
                found[element] += count * state[stream, f"amount.{name}"]
        for element in GRAMS:
            found[element] += state[stream, f"oil.{element}"]
        return found

    checked, off, joules, heaviest, inside = 0, [], [], 0.0, []
    for time, state in table.items():
        of = {name: atoms(state, name) for name in streams}
        for place in places:
            came = [name for name, ends in streams.items() if ends[1] == place]
            left = [name for name, ends in streams.items() if ends[0] == place]
            for element in GRAMS:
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
            grams = float(sum(n * fractions.Fraction(str(GRAMS[e])) for e, n in of[name].items()))
            heaviest = max(heaviest, abs(flow - grams / 1e3 / step) / max(flow, 1e-9))
        came = sum(flows[name] for name, ends in streams.items() if ends[0] == "-")
        left = sum(flows[name] for name, ends in streams.items() if ends[1] == "-")
        heaviest = max(heaviest, abs(came / left - 1.0))
        inside += places_off(state, time, formulas)
    yield "elements", not off, {"balances": checked, "off": off[:3]}
    yield "energy", not joules, {"balances": len(places) * len(times), "off": joules[:3]}
    yield "mass", heaviest < 1e-9, {"largest_relative_gap": heaviest}
    yield "places", not inside, {"ends": len(ENDS) * len(times), "off": inside[:3]}
    shares = {hour[2] for hour in header["hour"]}
    first = {hour[1]: (table[times[0]][hour[1], "mass_flow"], float(hour[2])) for hour in header["hour"][:1]}
    late = []
    for (time, stream, share), state in zip(header["hour"], table.values()):
        flow, usual = first.get(stream, (0, 1.0))
        if not math.isclose(state[stream, "mass_flow"] * usual, flow * float(share), rel_tol=1e-9):
            late.append([time, stream, share])
    yield "changes", len(shares) == len(times) and not late, {"different": len(shares), "off": late[:3]}


def places_off(state, time, formulas):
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
        if quantity.startswith("mole_fraction.") and name.startswith(("SMR/", "REFORMER/")):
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
    ]:
        carried = sum(n for (name, quantity), n in state.items() if name == stream and quantity.startswith("amount."))
        same(f"the gas through {place}", state[place, "gas_amount"], carried, 1e-6)
    for bed in (1, 2, 3):
        out, into = (state[f"REFORMER/bed.{n}", "gas_amount"] for n in (f"{bed}@1", f"{bed + 1}@0"))
        same(f"the gas between beds {bed} and {bed + 1}", out, into, 0.0)
    # A stream that carries oil and gas is as much gas as is not oil.
    for (name, quantity), share in state.items():
        if quantity == "gas_share" and share not in (None, 0, 1):
            oil = sum(fractions.Fraction(str(GRAMS[e])) * state[name, f"oil.{e}"] for e in GRAMS) / 1000
            same(f"the gas in {name}", share, 1 - oil / (state[name, "mass_flow"] * 3600), 1e-9)
    for place in ("SMR/tube@1", "ABSORBER/stage.1"):
        amounts = {q.split(".")[1]: n for (name, q), n in state.items() if name == ENDS[place] and q.startswith("amount.")}
        for (name, quantity), share in state.items():
            if name == place and quantity.startswith("mole_fraction."):
                gas = quantity.split(".")[1]
                same(f"{place} {gas}", share, amounts[gas] / sum(amounts.values()), 1e-6)

    heaters = sum(n for (name, quantity), n in state.items() if name.startswith("REFORMER/heater.") and quantity == "heat")
    same("the reformer's heaters", heaters, state["REFORMER", "heat"], 1e-9)
    column = state["REGENERATOR/reboiler", "heat"] + state["REGENERATOR/coolers", "heat"]
    same("the regenerator's heats", column, state["REGENERATOR", "heat"], 0.0)
    tube = sorted((float(state[name, "depth"]), float(n)) for (name, quantity), n in state.items() if quantity == "heat_per_length")
    watts = sum((b[0] - a[0]) * (a[1] + b[1]) / 2 for a, b in zip(tube, tube[1:])) * float(state["SMR", "tubes"])
    # Straight lines between the places. The tubes' own sum is also a tenth of a percent off the ledger's.
    same("the steam reformer's heat", watts * 3600, state["SMR", "heat"], 5e-3)
    for unit, before, after, sign, quantity in [
        ("REFORMER", "NAPHTHA.0", "REFORMER.0", 1, "hydrogen_made"),
        ("SMR", "feed.natural-gas-and-steam", "SMR.0", 1, "hydrogen_made"),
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
}


def self_test(lines, levels, figures):
    passed = True
    for name, (thing, quantity, column, change) in FAULTS.items():
        places = [i for i, line in enumerate(lines) if line.split("\t")[1:3] == [thing, quantity]]
        spoiled = list(lines)
        for i in places[-1:] if name in ("rows", "time", "order") else places:
            cells = lines[i].split("\t")
            cells[column] = change(cells[column])
            spoiled[i] = "\t".join(cells)
        found = [known for known, ok, _ in check(spoiled, levels, figures) if not ok]
        say("self-test", name in found, fault=name, found=found)
        passed = passed and name in found
    still = [re.sub(r"^(# hour\t\d+\t[\w.]+\t).*", r"\g<1>1.000", line) for line in lines]
    found = [known for known, ok, _ in check(still, levels, figures) if not ok]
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
    options.add_argument("--self-test", action="store_true")
    options = options.parse_args()
    lines = options.file.read_text().splitlines()
    levels, figures = (path and path.read_text() for path in (options.levels, options.figures))
    if options.self_test:
        return self_test(lines, levels, figures)
    passed = True
    for name, ok, counted in check(lines, levels, figures):
        say(name, ok, **counted)
        passed = passed and ok
    return passed


if __name__ == "__main__":
    try:
        sys.exit(0 if main() else 1)
    except (OSError, Unreadable, KeyError, ValueError, IndexError) as error:
        print(f"check_state: {type(error).__name__}: {error}", file=sys.stderr)
        sys.exit(2)
