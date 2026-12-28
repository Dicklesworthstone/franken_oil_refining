#!/usr/bin/env python3
"""The cold that cooling water cannot give, calculated a second time without FORL, and the machines that judge its law (RC-33.83).

    python3 scripts/plant/cold_reference.py [--check]            the judged machines, and the loop of cold_reference.tsv
    python3 scripts/plant/cold_reference.py --day DAY.tsv[.gz]   the loop in every hour of a refinery's day, and its books
    python3 scripts/plant/cold_reference.py --year YEAR.tsv[.gz] the loop in every 73rd hour of 2019, and the books of all hours
    python3 scripts/plant/cold_reference.py --write DAY YEAR     write cold_reference.tsv
    python3 scripts/plant/cold_reference.py --after              told: other distances, some superheat, a turbo machine

`DAY` is what `crates/forl-flowsheet/examples/crude_state.rs` prints, `YEAR` what `weather_year.rs` prints.

What differs from FORL's way:
- For a day the vapor at the stabilizer's head is not read from FORL. It comes from the drums and the column of `reformer_drum_reference.py`, which start at the
  reformer's outlet. For the year it stands in the head of the file. The work that comes to the second drum with its gas and its liquid (RC-33.89) is read from
  the day, where `gas_machines_reference.py` and `pumps_reference.py` find it a second time.
- Entropy is an integral of the ideal gas's heat capacity by Gauss's rule and the departures of the equation of state. FORL's library has a formula for it.
- Boiling points are found with Newton's rule at the two fugacities.
What is the same: Peng and Robinson's equation with the same constants of propane, and the published law of the machine.

The forecast for the measured and the listed machines was made with this calculation and stamped before their answers were read (columns told_*). The judgment
is made again here from the same tables, and has to come out as it did on 26 December 2026.
"""

import argparse
import csv
import gzip
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import light_column_reference as columns  # noqa: E402
import pumps_reference as pumps  # noqa: E402
from cooling_reference import COLD, said  # noqa: E402
from gaps import greatest, sized  # noqa: E402

PLANT, ZERO, R = columns.PLANT, columns.ZERO, columns.R
PATH = PLANT / "cold_reference.tsv"
MACHINES = "cold_aachen_forecast.tsv", "cold_barcelona_forecast.tsv", "cold_makers_forecast.tsv", "cold_machines_reference.tsv", "cold_set_on_reference.tsv"
PROPANE = columns.Mixture(["propane"])
KG = float(PROPANE.kg_mol[0])
CRITICAL_K, CRITICAL_PA, ACENTRIC = (float(v[0]) for v in (PROPANE.tc, PROPANE.pc, PROPANE.w))
NODES, WEIGHTS = np.polynomial.legendre.leggauss(24)
BEST, LOST, STEEP, WARM, SLOWER, POWER = (said("compressor/doughty", name) for name in ("best", "lost", "steep", "warm", "slower", "hydrocarbons"))
RATIOS = said("compressor/doughty", "ratio_from"), said("compressor/doughty", "ratio_to")
PISTONS, TURBO = 0.88, 0.74  # FORL's laws for machines without a motor (RC-33.74)
TURNS = 1450 / 60  # of a motor with four poles, a second
UNSURE = 0.235e5  # Pa, what the rule names: twice the standard deviation of the pressure before the compressor in Aachen
COOLED = 311.0  # K, to which water cools everything in this refinery
APPROACH = 5.0  # K, invented
HOUR = 3600.0
SHARE, KELVIN, CLOSED = 2e-3, 0.05, 1e-9  # the rule's limits: of flows, powers, heats and pressures; of temperatures; of books


# Propane.
def one(value):
    return np.atleast_1d(np.asarray(value, float))


def phase(kelvin, pascal, liquid):
    """Logarithm of the fugacity coefficient and its slope, J/kg above the ideal gas at 25 °C, and the compressibility."""
    kelvin, pascal = (np.asarray(v, float) for v in np.broadcast_arrays(one(kelvin), one(pascal)))
    ln, slope, heat, z = PROPANE.partials(kelvin, pascal, np.ones((kelvin.size, 1)), liquid)
    return ln[:, 0], slope[:, 0], heat[:, 0] / KG, z


def boils(pascal):
    """K."""
    pascal = one(pascal)
    kelvin = 1 / (1 / CRITICAL_K - np.log(pascal / CRITICAL_PA) / (CRITICAL_K * 5.373 * (1 + ACENTRIC)))
    for _ in range(80):
        (a, da, _, za), (b, db, _, zb) = phase(kelvin, pascal, True), phase(kelvin, pascal, False)
        single = np.abs(zb - za) < 1e-7  # only one phase is known here
        step = np.where(single, np.where(zb < 0.3, 2.0, -2.0), -(a - b) / np.where(single, 1.0, da - db))
        kelvin = kelvin + np.clip(step, -8, 8)
        if not np.max(np.abs(step)) > 1e-9:
            assert np.all(np.isfinite(kelvin)) and not single.any()
            return kelvin
    raise ArithmeticError("no boiling point")


def boils_under(kelvin):
    """Pa."""
    kelvin = one(kelvin)
    x = np.log(CRITICAL_PA) + 5.373 * (1 + ACENTRIC) * (1 - CRITICAL_K / kelvin)
    for _ in range(80):
        (a, _, _, za), (b, _, _, zb) = phase(kelvin, np.exp(x), True), phase(kelvin, np.exp(x), False)
        single = np.abs(zb - za) < 1e-7
        step = np.where(single, np.where(zb < 0.3, -0.05, 0.05), (a - b) / np.where(single, 1.0, zb - za))
        x = x + np.clip(step, -0.3, 0.3)
        if not np.max(np.abs(step)) > 1e-11:
            assert np.all(np.isfinite(x)) and not single.any()
            return np.exp(x)
    raise ArithmeticError("no boiling pressure")


def capacity(kelvin):
    a0, a1, a2, a3, a4, a5, a6, a7 = PROPANE.gas[:, 0]
    above = kelvin > a7
    y = np.where(above, (kelvin - a7) / (kelvin + a6), 0.0)
    away = np.where(above, kelvin - a7, 1.0)
    return R * (a0 + a1 / kelvin**2 * np.exp(-a2 / kelvin) + a3 * y**2 + np.where(above, (a4 - a5 / away**2) * y**8, 0.0))


def gains(cold, low, warm, high):
    """J/(kg K) that vapor gains on its way."""
    middle, half = (warm + cold) / 2, (warm - cold) / 2
    at = middle[:, None] + half[:, None] * NODES
    ideal = (WEIGHTS * capacity(at) / at).sum(1) * half - R * np.log(high / low)

    def real(kelvin, pascal):
        ln, _, heat, _ = phase(kelvin, pascal, False)
        return (heat * KG - (PROPANE.gas_enthalpy(kelvin)[:, 0] - PROPANE.zero[0])) / kelvin - R * ln

    return (ideal + real(warm, high) - real(cold, low)) / KG


def without_loss(kelvin, low, high):
    """J/kg for a machine without losses."""
    kelvin, low, high = one(kelvin), one(low), one(high)
    warm = kelvin * (high / low) ** 0.12
    for _ in range(60):
        slope = (phase(warm * 1.0001, high, False)[2] - phase(warm * 0.9999, high, False)[2]) / (0.0002 * warm)
        step = -gains(kelvin, low, warm, high) * warm / slope
        warm = warm + np.clip(step, -40, 40)
        if not np.max(np.abs(step)) > 1e-8:
            return phase(warm, high, False)[2] - phase(kelvin, low, False)[2]
    raise ArithmeticError("no state without loss")


def with_heat(joules, pascal, near):
    """K of vapor with this heat, J/kg."""
    kelvin = near
    for _ in range(80):
        slope = float((phase(kelvin * 1.0001, pascal, False)[2] - phase(kelvin * 0.9999, pascal, False)[2])[0]) / (0.0002 * kelvin)
        step = (joules - float(phase(kelvin, pascal, False)[2][0])) / slope
        kelvin += step
        if abs(step) < 1e-9 * kelvin:
            return kelvin
    raise ArithmeticError("no vapor with this heat")


def dense(kelvin, pascal, liquid):
    """kg/m3."""
    return float(KG * pascal / (phase(kelvin, pascal, liquid)[3][0] * R * kelvin))


# The laws of machines: work without losses over electricity.
def doughty(low, ratio, warmer, unit=1e3):
    """Doughty and others for hydrocarbons, as Müller and others print it."""
    return BEST - LOST / ratio ** (SLOWER * low / unit) - STEEP * ratio**POWER + WARM * warmer


def mueller(compressibility, ratio, warmer):
    """The newer law that Müller and others print beside it (their Equation 3)."""
    return 0.595 + warmer / CRITICAL_K - compressibility**61.4 - ACENTRIC**ratio


def pistons(ideal_w):
    """FORL's law for machines with pistons, and its motor."""
    return np.array([PISTONS * pumps.motor(max(watt / PISTONS, 120.0)) for watt in ideal_w])


# The refinery's loop.
class Head:
    """What comes to the stabilizer's condenser in a second: moles by name, the heat that the condenser takes, W, its pressure and what it leaves behind, K."""

    def __init__(self, moles, watt, pascal, behind):
        moles = {name: amount for name, amount in moles.items() if amount > 0}
        self.mix, amounts = columns.Mixture(list(moles)), np.array(list(moles.values()))
        self.mol_s, self.shares = amounts.sum(), amounts / amounts.sum()
        self.watt, self.pascal, self.behind = watt, pascal, behind
        self.colder = self.heat(behind)

    def heat(self, kelvin):
        """W that it still holds at a temperature."""
        share, x, y = self.mix.flash(kelvin, self.pascal, self.shares)
        each = lambda some, liquid: self.mix.phase([kelvin], [self.pascal], some[None], liquid)[1][0]
        return self.mol_s * ((1 - share) * each(x, True) + share * each(y, False))


def loop(head, drum_w, drum_k, warmer=0.0, approach=APPROACH, superheat=0.0, law=None):
    """The rows that `crates/forl-archetype/src/state/cold.rs` writes for one hour. `law` is another machine: the work, J/kg, for a state and two pressures."""
    water = COOLED + warmer
    colder = head.heat(water) - head.colder
    taken = colder + drum_w
    boiling = min(drum_k, head.behind) - approach
    low, high = (float(boils_under(kelvin)[0]) for kelvin in (boiling, water))
    leaves = boiling + superheat
    ideal = float(without_loss(leaves, low, high)[0])
    efficiency = float(doughty(low, high / low, superheat))
    work = law(leaves, low, high) if law else ideal / efficiency
    before = float(phase(leaves, low, False)[2][0])
    liquid = float(phase(water, high, True)[2][0])
    pool, dry = (float(phase(boiling, low, wet)[2][0]) for wet in (True, False))
    flow = taken / (before - liquid)
    share = (liquid - pool) / (dry - pool)
    behind = with_heat(before + work, high, leaves * (high / low) ** 0.12)
    mixed = 1 / ((1 - share) / dense(boiling, low, True) + share / dense(boiling, low, False))
    states = {
        "before": (leaves, low, dense(leaves, low, False), before, 1.0),
        "compressed": (behind, high, dense(behind, high, False), before + work, 1.0),
        "condensed": (water, high, dense(water, high, True), liquid, 0.0),
        "valve": (boiling, low, mixed, liquid, share),
    }
    rows = {(f"COLD/{place}", name): value for place, state in states.items()
            for name, value in zip(("temperature", "pressure", "density", "specific_enthalpy", "dryness"), state)}
    return rows | {
        ("COLD/propane", "mass_flow"): flow,
        ("COLD/STABILIZER", "cooled"): colder,
        ("COLD/STABILIZER", "temperature_before"): water,
        ("COLD/RECONTACT2", "cooled"): drum_w,
        ("COLD", "cooled"): taken,
        ("COLD", "temperature_apart"): approach,
        ("COLD/machine", "efficiency"): efficiency,
        ("COLD/machine", "power"): flow * work,
        ("COOLING/STABILIZER", "cooled"): head.watt - colder,
        ("COOLING/COLD", "cooled"): flow * (before + work - liquid),
    }


def carnot(rows):
    """What the machine takes, over the least that any machine could."""
    cold, water = rows["COLD/before", "temperature"], rows["COLD/condensed", "temperature"]
    return rows["COLD/machine", "power"] / (rows["COLD", "cooled"] * (water / cold - 1))


def apart(name, here, there):
    """How far two numbers lie apart, by the rule's measure, and the rule's limit."""
    quantity = name[1]
    if quantity.startswith("temperature"):
        return sized(abs(here - there)), KELVIN
    if quantity == "dryness":
        return sized(abs(here - there)), SHARE
    if quantity == "specific_enthalpy":
        return sized(abs(here - there) / LATENT), SHARE  # its zero is a convention
    return sized(abs(here / there - 1)), SHARE


LATENT = float((phase(COOLED - 33, boils_under(COOLED - 33)[0], False)[2] - phase(COOLED - 33, boils_under(COOLED - 33)[0], True)[2])[0])


class Worst:
    """The greatest gap by kind of number."""

    def __init__(self):
        self.gaps, self.count, self.bad = {}, 0, 0

    def compare(self, when, name, here, there):
        gap, limit = apart(name, here, there)
        self.count += 1
        kind = "temperatures" if limit == KELVIN else name[1]
        self.gaps[kind] = max(self.gaps.get(kind, (-1.0, "")), (gap, when))
        if not gap <= limit:
            self.bad += 1
            if self.bad < 12:
                print(f"{when}: {name[0]} {name[1]}: here {here:.9g}, FORL {there:.9g}")

    def tell(self):
        for kind, (gap, when) in sorted(self.gaps.items()):
            print(f"number {kind}: at most {gap:.1e}{' K' if kind == 'temperatures' else ''} in {when}")


def verdict(name, good):
    print(f"verdict {name}: {'holds' if good else 'FAILS'}")
    return int(not good)


def lines(path):
    opener = gzip.open if str(path).endswith(".gz") else open
    with opener(path, "rt", encoding="utf-8", newline="") as file:
        yield from (line.rstrip("\n") for line in file)


def finite(text):
    value = float(text)
    if not math.isfinite(value):
        raise SystemExit(f"a number is not finite: {text}")
    return value


# The day.
def read_day(path):
    """For each hour the rows that this script needs, and the moles of two streams."""
    hours = {}
    wanted = ("COLD", "COOLING/STABILIZER", "COOLING/COLD", "STABILIZER/condenser", "RECONTACT2", "TURBINE", "PUMPS/reformer-liquid")
    for line in lines(path):
        cells = line.split("\t")
        if len(cells) != 7 or not cells[0].isdigit():
            continue
        time, place, quantity, value = cells[:4]
        if place in ("REFORMER.0", "REFSPLIT.1"):
            if quantity.startswith("amount."):
                hours.setdefault(time, ({}, {}))[1][place, quantity[7:]] = finite(value)
        elif place in wanted or place.startswith(("COLD/", "MACHINES/net-gas-2.")):
            hours.setdefault(time, ({}, {}))[0][place, quantity] = finite(value)
    if not hours:
        raise SystemExit(f"{path}: no hours")
    return hours


def own_head(network, moles):
    """The stabilizer's head, the second drum's heat, W, and its temperature: from the reformer's outlet on, without a number of FORL's column."""
    amounts = lambda stream: np.array([moles[stream, lump] for lump in network.lumps])
    (liquid, wet), _ = network.drum(0, amounts("REFORMER.0"))
    (first, first_j), (rest, rest_j) = network.drum(1, amounts("REFSPLIT.1"))
    (second, second_j), (rich, rich_j) = network.drum(2, rest + liquid)
    drum = second.sum() * second_j + rich.sum() * rich_j - rest.sum() * rest_j - liquid.sum() * wet
    _, tower, _ = network.column(301, first + second, first.sum() * first_j + second.sum() * second_j)
    kelvin, share, left, vapor = tower.cooled
    comes = tower.V[0] / HOUR * ((1 - share) * left + share * vapor)
    return Head(dict(zip(tower.mix.names, comes)), tower.condenser / HOUR, tower.p0, kelvin), -drum / HOUR, network.at[2][0]


def work_w(rows):
    """What the last machine for the net gas leaves in it behind its coolers, and what the pump for the separator's liquid gives to that, W."""
    of = lambda what: math.fsum(value for (place, quantity), value in rows.items() if place.startswith("MACHINES/net-gas-2.") and quantity == what)
    return of("power") - of("cooled") + rows["PUMPS/reformer-liquid", "shaft_power"]


def books(rows):
    """How far each of the loop's books is open, as a share."""
    flow, heat = rows["COLD/propane", "mass_flow"], {place: rows[f"COLD/{place}", "specific_enthalpy"] for place in ("before", "compressed", "condensed", "valve")}
    power, taken = rows["COLD/machine", "power"], rows["COLD", "cooled"]
    given = rows["COOLING/COLD", "cooled"]
    return {
        "cold and electricity against the water's heat": (taken + power) / given - 1,
        "machine": flow * (heat["compressed"] - heat["before"]) / power - 1,
        "condenser": flow * (heat["compressed"] - heat["condensed"]) / given - 1,
        "valve": (heat["valve"] - heat["condensed"]) / LATENT,
        "cold places": flow * (heat["before"] - heat["valve"]) / taken - 1,
        "sum of the cold": (rows["COLD/STABILIZER", "cooled"] + rows["COLD/RECONTACT2", "cooled"]) / taken - 1,
    }


def day(path):
    from reformer_drum_reference import Network

    network, worst, hours = Network(), Worst(), read_day(path)
    open_most, least, powers, lefts, known = 0.0, math.inf, [], [], {}
    for time, (rows, moles) in hours.items():
        work = work_w(rows)
        key = (work, *moles.items())
        if key not in known:
            head, drum_w, drum_k = own_head(network, moles)
            known[key] = loop(head, drum_w + work, drum_k)
        for name, here in known[key].items():
            worst.compare(f"hour {int(time) // 3600}", name, here, rows[name])
        gaps = books(rows)
        # Signs as the unit counts them: what leaves it is below zero.
        gaps["the stabilizer's condenser"] = -HOUR * (rows["COLD/STABILIZER", "cooled"] + rows["COOLING/STABILIZER", "cooled"]) / rows["STABILIZER/condenser", "heat"] - 1
        gaps["the second drum"] = HOUR * rows["COLD/RECONTACT2", "cooled"] / (HOUR * work - rows["RECONTACT2", "heat"]) - 1
        gaps["the turbine"] = (rows["TURBINE", "power_after_fans"] - rows["COLD/machine", "power"] - rows["TURBINE", "power_after_cold"]) / rows["COLD/machine", "power"]
        open_most = max(open_most, greatest(abs(gap) for gap in gaps.values()))
        least = min(least, carnot(rows))
        powers.append(rows["COLD/machine", "power"])
        lefts.append((rows["TURBINE", "power_after_cold"], int(time) // 3600))
    worst.tell()
    print(f"number the day's books, {len(gaps)} in each of {len(hours)} hours: at most {open_most:.1e} open; the machine takes at least {least:.3f} times what Carnot's would")
    print(f"told the loop takes {min(powers) / 1e3:.2f} to {max(powers) / 1e3:.2f} kW; behind it the turbine has {min(lefts)[0] / 1e6:.3f} MW left in hour {min(lefts)[1]} and {max(lefts)[0] / 1e6:.3f} in hour {max(lefts)[1]}, short in {sum(x < 0 for x, _ in lefts)} hours")
    code = verdict("6 the day's books", open_most <= CLOSED and least >= 1)
    return code | verdict(f"7 the day a second time, {worst.count} numbers", worst.count >= 24 * len(hours) and not worst.bad)


# The year.
def read_year(path):
    """What stands in the head of the file, and the rows that have an answer."""
    usual, moles, rows, names = {}, {}, [], None
    for line in lines(path):
        cells = line.split("\t")
        if line.startswith("# head "):
            moles[cells[0][7:]] = finite(cells[1])
        elif line.startswith("# "):
            usual[cells[0][2:]] = finite(cells[1])
        elif names is None:
            names = cells
        else:
            row = dict(zip(names, cells))
            if row["cold_water"]:
                rows.append({name: value if name in ("hour", "kind") else finite(value) if value else None for name, value in row.items()})
    return usual, moles, rows


def head_of(usual, moles):
    return Head(moles, usual["head_heat"], usual["head_pressure"], usual["head_behind"]), usual["drum_heat"], usual["drum_temperature"]


COLUMNS = {
    "propane_condenses": ("COLD/condensed", "temperature"),
    "head_into_water": ("COOLING/STABILIZER", "cooled"),
    "propane_into_water": ("COOLING/COLD", "cooled"),
    "propane_machine": ("COLD/machine", "power"),
}


def year(path):
    usual, moles, rows = read_year(path)
    place = head_of(usual, moles)
    # The books of every hour that has an answer. The propane takes in what water leaves of the head, and the drum's heat.
    taken = lambda row: usual["head_heat"] - row["head_into_water"] + usual["drum_heat"]
    open_most = greatest(max(abs(row["propane_gap"]), abs((taken(row) + row["propane_machine"]) / row["propane_into_water"] - 1)) for row in rows)
    boiling = min(usual["drum_temperature"], usual["head_behind"]) - APPROACH
    least = min(row["propane_machine"] / (taken(row) * (row["propane_condenses"] / boiling - 1)) for row in rows)
    print(f"number the loop's books in {len(rows)} hours: at most {open_most:.1e} open; the machine takes at least {least:.3f} times what Carnot's would")
    code = verdict("6 the year's books", open_most <= CLOSED and least >= 1)
    some = rows[::73] + [max(rows, key=lambda row: row["cold_water"])]
    worst, known = Worst(), {}
    for row in some:
        warmer = max(row["cold_water"] - COLD, 0.0)
        if warmer not in known:
            known[warmer] = loop(*place, warmer=warmer)
        for name, there in COLUMNS.items():
            worst.compare(row["hour"], there, known[warmer][there], row[name])
    worst.tell()
    code |= verdict(f"7 the year a second time, {len(some)} hours, {worst.count} numbers", len(some) >= 100 and not worst.bad)
    usually = min(row["propane_machine"] for row in rows)
    warmest = max(rows, key=lambda row: row["cold_water"])
    more = sum(row["propane_machine"] - usually for row in rows) / 1e9
    print(f"told the loop takes {usually / 1e3:.1f} kW where water has 16 °C, and {warmest['propane_machine'] / 1e3:.1f} in the hour {warmest['hour']} with water of {warmest['cold_water'] - ZERO:.2f} °C, where it condenses at {warmest['propane_condenses'] - ZERO:.2f}")
    print(f"told over {len(rows)} answered hours {sum(row['propane_machine'] for row in rows) / 1e9:.3f} GWh, {more:.3f} of them because of warm water")
    return code


# The judged machines.
def table(name):
    text = (PLANT / name).read_text(encoding="utf-8").splitlines()
    rows = list(csv.DictReader((line for line in text if not line.startswith("# ")), delimiter="\t"))
    assert rows, name
    for cell in (cell for row in rows for cell in row.values()):
        try:
            value = float(cell)
        except ValueError:
            continue  # a name, or a machine without a number at this point
        if not math.isfinite(value):
            sys.exit(f"{name} has a number that is not finite")
    return rows


def numbers(rows, name):
    return np.array([finite(row[name]) for row in rows])


def rms(values):
    values = np.asarray(list(values), float)
    assert values.size and np.all(np.isfinite(values)), "nothing to judge"
    return float(math.sqrt(np.mean(values**2)))


# As judged on 26 December 2026: the numbers in 100, and whether the judgment holds.
JUDGED = {
    "1 water's heat": (7.43, False), "2 heat": (1.43, True), "2 work": (0.68, True), "3 makers": (23.80, False),
    "4 Aachen": (5.38, True), "4 Barcelona": (12.97, True), "4 shape": (2.61, True), "4 shape of one number": (3.60, True),
    "5 Müller and others": (10.23, False), "5 pistons": (21.22, False), "5 one number": (10.10, False),
}
KIN = "Bitzer 2DESP-2Z", "Bock HG22e"  # they have the size of the two on which the law was set


def machines():
    """The forecast once more, against the stamped one, and the judgment."""
    found, gaps = {}, []

    def same(rows, columns):
        """Every column that was foretold, against what comes out here."""
        assert {f"told_{name}" for name in columns} == {name for name in rows[0] if name.startswith("told_")}
        gaps.extend(greatest(abs(here / numbers(rows, f"told_{name}") - 1)) for name, here in columns.items())

    set_on = table("cold_set_on_reference.tsv")
    low, high, warmer, printed = (numbers(set_on, name) for name in ("p_suc_bar", "p_dis_bar", "DeltaT_sh_K", "eta_is"))
    with np.errstate(over="ignore"):
        units = {name: float(np.mean(np.abs(doughty(low * 1e5, high / low, warmer, unit) - printed))) for name, unit in (("Pa", 1.0), ("kPa", 1e3), ("bar", 1e5), ("MPa", 1e6))}
    flat = float(np.mean(printed))
    print(f"number {len(set_on)} points of hydrocarbons on which the law was set: mean {flat:.4f}; the law's mean miss by the unit of its pressure:", ", ".join(f"{k} {v:.4f}" for k, v in units.items()))
    wrong = min(units, key=units.get) != "kPa"

    rows = table("cold_aachen_forecast.tsv")
    bar, warm = (lambda name: 1e5 * numbers(rows, name)), (lambda name: ZERO + numbers(rows, name))
    low, high, comes, flow = bar("p_com_in_bar"), bar("p_com_out_bar"), warm("T_com_in_C"), numbers(rows, "m_flow_ref_gs") / 1e3
    work, dew, starts = without_loss(comes, low, high), boils(low), boils(bar("p_con_out_bar"))
    gives = phase(warm("T_con_in_C"), bar("p_con_in_bar"), False)[2] - phase(warm("T_con_out_C"), bar("p_con_out_bar"), True)[2]
    law = doughty(low, high / low, comes - dew)
    rivals = {"eta_mueller": mueller(phase(comes, low, False)[3], high / low, comes - dew), "eta_pistons": pistons(flow * work)}
    same(rows, {"boils_low_k": dew, "boils_high_k": starts, "work_j_kg": work, "gives_j_kg": gives, "eta_doughty": law} | rivals)
    water, unsure = numbers(rows, "Q_flow_con_hyd_kW"), numbers(rows, "U_Q_flow_con_hyd_kW")
    counts = (warm("T_con_out_C") <= starts - 1) & (unsure <= 0.1 * water)
    assert 2 * counts.sum() >= len(rows)
    found["1 water's heat"] = 100 * rms((flow * gives / (1e3 * water) - 1)[counts])
    found["2 heat"] = 100 * rms((gives / (1e3 * (numbers(rows, "h_con_in_kJkg") - numbers(rows, "h_con_out_kJkg"))) - 1)[counts])
    found["2 work"] = 100 * rms(work / (1e3 * (numbers(rows, "h_com_out_is_kJkg") - numbers(rows, "h_com_in_kJkg"))) - 1)
    boiling = [rms(here - ZERO - numbers(rows, there)) for here, there in ((starts, "T_c_C"), (dew, "T_e_C"))]
    ratio = flow * work / law / (1e3 * numbers(rows, "P_el_com_kW"))
    found["4 Aachen"] = 100 * rms(ratio - 1)
    speed = numbers(rows, "f_comp_set_Hz")

    def scatter(ratio):
        ln = np.log(ratio)
        return 100 * rms(np.concatenate([ln[speed == at] - ln[speed == at].mean() for at in np.unique(speed)]))

    found["4 shape"], found["4 shape of one number"] = scatter(ratio), scatter(ratio * law / flat)
    for more in (-UNSURE, UNSURE):
        under = low + more
        other = flow * without_loss(comes, under, high) / doughty(under, high / under, comes - boils(under)) / (1e3 * numbers(rows, "P_el_com_kW"))
        print(f"told Aachen with {more / 1e5:+.3f} bar on the gauge before the machine: mean {100 * np.mean(other - 1):+.2f}, root mean square {100 * rms(other - 1):.2f} in 100, as printed {100 * np.mean(ratio - 1):+.2f}")

    rows = table("cold_barcelona_forecast.tsv")
    cold, hot = (ZERO + numbers(rows, f"{name}_saturation_temperature") for name in ("Evaporator", "Condenser"))
    low, high, warmer, flow = boils_under(cold), boils_under(hot), numbers(rows, "Superheating"), numbers(rows, "Refrigerant_Mass_flow") / 1e3
    work = without_loss(cold + warmer, low, high)
    law = doughty(low, high / low, cold + warmer - boils(low))
    rivals = {"eta_mueller": mueller(phase(cold + warmer, low, False)[3], high / low, cold + warmer - boils(low)), "eta_pistons": pistons(flow * work)}
    same(rows, {"low_pa": low, "boils_low_k": boils(low), "work_j_kg": work, "eta_doughty": law} | rivals)
    found["4 Barcelona"] = 100 * rms(flow * work / law / (1e3 * numbers(rows, "Compressor_power_consumption")) - 1)

    rows = table("cold_makers_forecast.tsv")
    low, high, comes = 1e5 * numbers(rows, "p_suc_bar"), 1e5 * numbers(rows, "p_dis_bar"), ZERO + numbers(rows, "T_suc_C")
    work, z = without_loss(comes, low, high), phase(comes, low, False)[3]
    warmer, ratio = comes - boils(low), high / low
    laws = {"3 makers": doughty(low, ratio, warmer), "5 Müller and others": mueller(z, ratio, warmer), "5 one number": np.full(len(rows), flat)}
    same(rows, {"work_j_kg": work, "eta_doughty": laws["3 makers"], "eta_mueller": laws["5 Müller and others"]})
    inside = (ratio >= RATIOS[0]) & (ratio <= RATIOS[1])
    each = {name: [] for name in (*laws, "5 pistons")}
    for machine in table("cold_machines_reference.tsv"):
        name, weight = machine["machine"], len(machine["names"].split(", "))
        there = np.array([row[name] != "" for row in rows]) & inside
        listed = numbers([row for row, some in zip(rows, there) if some], name)
        swept = math.pi / 4 * finite(machine["bore_mm"]) ** 2 * finite(machine["stroke_mm"]) * 1e-9 * finite(machine["cylinders"]) * TURNS
        flow = swept * low * KG / (z * R * comes)
        ln = np.log(listed / laws["3 makers"][there])
        misses = {law: rms(listed / values[there] - 1) for law, values in laws.items()} | {"5 pistons": rms(listed / pistons((flow * work)[there]) - 1)}
        print(f"told {machine['names']}: {there.sum()} points, root mean square {100 * misses['3 makers']:.2f}, mean {100 * np.mean(listed / laws['3 makers'][there] - 1):+.2f}, scatter {100 * np.std(ln):.2f} in 100{', kin to the machines that the law was set on, not judged' if name in KIN else ''}")
        for law, miss in misses.items():
            each[law] += [miss] * (0 if name in KIN else weight)
    assert all(len(some) == 13 for some in each.values())
    found |= {law: 100 * rms(some) for law, some in each.items()}

    holds = {
        "1 water's heat": found["1 water's heat"] <= 5, "2 heat": found["2 heat"] <= 2, "2 work": found["2 work"] <= 2, "3 makers": found["3 makers"] <= 10,
        "4 Aachen": found["4 Aachen"] <= 15, "4 Barcelona": found["4 Barcelona"] <= 15,
        "4 shape": found["4 shape"] < found["4 shape of one number"], "4 shape of one number": found["4 shape"] < found["4 shape of one number"],
    } | {law: found["3 makers"] < found[law] for law in ("5 Müller and others", "5 pistons", "5 one number")}
    for name, (then, held) in JUDGED.items():
        fits = abs(found[name] - then) < 0.0051 and holds[name] == held
        wrong |= not fits
        print(f"number {name}: {found[name]:.2f} in 100, judged {then:.2f}{'' if fits else ' <- NOT AS JUDGED'}")
    print(f"number 2 boiling: {boiling[0]:.3f} and {boiling[1]:.3f} K")
    wrong |= not max(boiling) <= 0.5
    for name, good in (("1", holds["1 water's heat"]), ("2", holds["2 heat"] and holds["2 work"] and max(boiling) <= 0.5), ("3", holds["3 makers"]),
                       ("4", holds["4 Aachen"] and holds["4 Barcelona"] and holds["4 shape"]), ("5", all(holds[law] for law in holds if law.startswith("5")))):
        verdict(f"{name} of the stamped rule", good)
    most = greatest(gaps)
    print(f"number the stamped forecast, {len(gaps)} columns: at most {most:.1e} from it")
    return int(wrong or not most <= 1e-7)


# The table of this script: the loop of one day's first hour, and some hours of the year.
def write(day_path, year_path):
    (rows, moles), *_ = read_day(day_path).values()
    usual, head, hours = read_year(year_path)
    warm = sorted({row["cold_water"]: row for row in hours}.values(), key=lambda row: row["cold_water"])
    with open(PATH, "w", encoding="utf-8", newline="") as file:
        out = csv.writer(file, delimiter="\t", lineterminator="\n")
        out.writerow(["part", "place", "quantity", "forl"])
        out.writerows(["head", name, "", repr(value)] for name, value in head.items())
        out.writerows(["usual", name, "", repr(usual[name])] for name in ("head_heat", "head_pressure", "head_behind", "drum_heat", "drum_temperature"))
        out.writerows(["day", *name, repr(rows[name])] for name in loop(*head_of(usual, head)))
        for row in warm[:: max(1, len(warm) // 12)] + [warm[-1]]:
            out.writerows([f"water {row['cold_water']!r}", *there, repr(row[name])] for name, there in COLUMNS.items())
    print(f"{PATH.name}: {sum(1 for _ in lines(PATH)) - 1} rows")
    return 0


def check(path):
    parts = {}
    for row in csv.DictReader(lines(path), delimiter="\t"):
        parts.setdefault(row["part"], {})[row["place"], row["quantity"]] = finite(row["forl"])
    usual = {name: value for (name, _), value in parts.pop("usual").items()}
    place = head_of(usual, {name: value for (name, _), value in parts.pop("head").items()})
    worst = Worst()
    for part, rows in parts.items():
        here = loop(*place, warmer=max(float(part.split()[1]) - COLD, 0.0) if part.startswith("water ") else 0.0)
        for name, there in rows.items():
            worst.compare(part, name, here[name], there)
    worst.tell()
    good = len(parts) > 10 and worst.count > 60 and not worst.bad
    print(f"the refinery's loop, {worst.count} numbers of {path.name}: {'they agree' if good else f'{worst.bad} do not agree'}")
    return int(not good)


def after(path):
    """What the refinery's loop would need otherwise. Told, not judged."""
    parts = {}
    for row in csv.DictReader(lines(path), delimiter="\t"):
        parts.setdefault(row["part"], {})[row["place"]] = finite(row["forl"])
    place = head_of(parts["usual"], parts["head"])

    def turbo(kelvin, low, high, steps=60):
        """J/kg of electricity: a turbo machine with the same loss in every small step, and a motor whose size follows from its load."""
        ends, start = np.geomspace(low, high, steps + 1), float(phase(kelvin, low, False)[2][0])
        held, warm = start, kelvin
        for a, b in zip(ends, ends[1:]):
            held += float(without_loss(warm, a, b)[0]) / TURBO
            warm = with_heat(held, b, warm)
        return held - start

    usual = loop(*place)
    largest = max(math.pi / 4 * finite(m["bore_mm"]) ** 2 * finite(m["stroke_mm"]) * 1e-9 * finite(m["cylinders"]) * TURNS for m in table("cold_machines_reference.tsv") if m["machine"] not in KIN)
    vapor = usual["COLD/propane", "mass_flow"] / usual["COLD/before", "density"]
    tell = lambda text, rows: print(f"told {text}: {rows['COLD/machine', 'power'] / 1e3:.1f} kW, {rows['COLD/propane', 'mass_flow']:.3f} kg/s, ratio {rows['COLD/condensed', 'pressure'] / rows['COLD/before', 'pressure']:.3f}, efficiency {rows['COLD/machine', 'efficiency']:.4f}, cold over electricity {rows['COLD', 'cooled'] / rows['COLD/machine', 'power']:.3f}")
    tell("as it stands", usual)
    tell("with 3 K between propane and the coldest stream", loop(*place, approach=3.0))
    tell("with 10 K", loop(*place, approach=10.0))
    tell("with 5 K of superheat before the machine", loop(*place, superheat=5.0))
    shaft = loop(*place, law=turbo)
    watt = shaft["COLD/machine", "power"]
    print(f"told with a turbo machine of {TURBO} polytropic: {watt / 1e3:.1f} kW at the shaft, {watt / pumps.motor(watt) / 1e3:.1f} from the wires with FORL's motor")
    print(f"told {HOUR * vapor:.0f} m3/h of vapor before the machine, {vapor / largest:.1f} times what the largest judged machine sweeps ({HOUR * largest:.1f} m3/h)")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    choice = parser.add_mutually_exclusive_group()
    choice.add_argument("--day", type=Path, metavar="DAY")
    choice.add_argument("--year", type=Path, metavar="YEAR")
    choice.add_argument("--write", type=Path, nargs=2, metavar=("DAY", "YEAR"))
    choice.add_argument("--after", action="store_true")
    choice.add_argument("--check", action="store_true", help="the default")
    parser.add_argument("--table", type=Path, default=PATH, help="another table to check")
    asked = parser.parse_args()
    if asked.day:
        return day(asked.day)
    if asked.year:
        return year(asked.year)
    if asked.write:
        return write(*asked.write)
    if asked.after:
        return after(asked.table)
    return machines() | check(asked.table)


if __name__ == "__main__":
    sys.exit(main())
