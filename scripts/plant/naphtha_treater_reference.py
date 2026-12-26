#!/usr/bin/env python3
"""Work out without FORL what its naphtha hydrotreater does, and compare with the state of a day (RC-33.72).

    python3 scripts/plant/naphtha_treater_reference.py --day DAY.tsv[.gz] [--hours N]   every hour of the day, or its first N: the bead's fifth judgment
    python3 scripts/plant/naphtha_treater_reference.py --write DAY.tsv[.gz]             write naphtha_treater_reference.tsv from the day's first hour
    python3 scripts/plant/naphtha_treater_reference.py [--check]                        the numbers that came in, in that table, give those that came out

`DAY` is what `crates/forl-flowsheet/examples/crude_state.rs` prints. From it come the naphtha and the header's hydrogen, each with its heat, and the
pressure of the stripper. The temperatures, the trays and the flows of the stripper come from the figures of Kaduna and Balikpapan.

What differs from FORL's way:
- The hydrogen that the drum dissolves is the root of one equation, where FORL repeats a substitution.
- The equation of state, its flash and the column are those of `light_column_reference.py` and `staged_reference.py`.
- An exchanger's far end follows from its heat by a root finder, and its narrowest place from a search along it, where FORL walks along both streams in
  steps that it halves where they boil.

What is the same: the tables of constants and heat records, two conventions of the ledger that `own_gas_reference.py` names, and that a phase beyond its
critical point is called a gas if its compressibility is 0.3 or more.
"""
import argparse
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
from scipy.optimize import brentq, minimize_scalar

sys.path.insert(0, str(Path(__file__).resolve().parent))
from crude_refinery_reference import isomers
from light_column_reference import R, Column, Mixture
from own_gas_reference import CLOSE, CLOSE_K, PLANT, RECORDS, ZERO, Heat, Hour, apart, compare, read, said, table

PATH = PLANT / "naphtha_treater_reference.tsv"
UNIT, NAPHTHA, HEADER = "NAPHTHATREATER", "feed.NAPHTHATREATER-naphtha", "HEADER.1"
ROUND = 100.0  # normal m3 of hydrogen for each m3 of naphtha, chosen
NORMAL = 0.022413969545  # m3/mol at 0 degC and 101325 Pa
WATER = 999.016  # kg/m3 at 60 degF
DATUM = 311.0  # K, where the ledger's records hand over to the equation of state
LAST_K, LAST_PA = 620.0, 2.6e6  # up to here the equation of state was held against measurements
KG_CM2 = 98066.5

kaduna = lambda quantity: said("naphtha-treater/kaduna", quantity)
design = lambda quantity: said("naphtha-stripper/balikpapan", quantity)
measured = lambda quantity: said("naphtha-stripper/balikpapan-2016-11-02", quantity)


def densities():
    """Beside water, by carbon and hydrogen atoms: the mean of the pure substances that a table lists."""
    found = {}
    for row in table("naphtha_hydrocarbons.tsv"):
        more = {"paraffin": 2, "naphthene": 0}.get(row["family"], -6)
        carbon = round((float(row["kg_kmol"]) - more * 1.008) / 14.027)
        found.setdefault((carbon, 2 * carbon + more), []).append(float(row["gravity_60f"]))
    return {atoms: sum(all_) / len(all_) for atoms, all_ in found.items()}


class Simple(Mixture):
    """Wilson's equation: volatilities that know nothing of the mixture, and the heats of boiling that belong to them."""

    def partials(self, t, p, x, liquid):
        t, p = np.asarray(t, float)[:, None], np.asarray(p, float)[:, None]
        gas, steep = self.gas_enthalpy(t[:, 0]) - self.zero, 5.373 * (1 + self.w) * self.tc
        if not liquid:
            return np.zeros_like(gas), np.zeros_like(gas), gas, np.ones(len(t))
        return np.log(self.pc / p) + steep * (1 / self.tc - 1 / t), steep / t ** 2, gas - R * steep, np.full(len(t), 0.05)


def strip(mix, trays, feed_tray, pascal, warm, moles, leaves, risen, part):
    """The column settles with simple volatilities first. Where a first guess is too hot for a light liquid, the equation of state knows one phase only, all its
    volatilities are 1, and nothing tells the column which way to go. The vapor is guessed from the lightest substances that vapor and reflux can hold together:
    the vapor alone is mostly hydrogen, and as many moles of reflux as that would weigh are far too many."""
    simple, up, left = Simple(mix.names), np.zeros(len(moles)), leaves + risen
    for i in np.argsort(mix.tc):
        up[i] = min(moles[i], left / mix.kg_mol[i])
        left -= up[i] * mix.kg_mol[i]
    top = simple.boil(pascal, up + 1e-9 * moles.sum(), dew=True)[0]
    bottom = simple.boil(pascal, np.where(mix.tc > 300, moles, 0) + 1e-12 * moles.sum())[0]
    kelvin = np.append(top - 40, top + (bottom - top) * np.arange(trays + 1) / trays)
    settled = kelvin, np.append(moles[0], np.full(trays + 1, up.sum())), None, None
    for one in (simple, mix):
        kg = moles * mix.kg_mol
        column = Column(one, trays, feed_tray, pascal, pascal, kg.sum(), warm, kg, leaves, risen, None, None, leaves)
        column.settled = settled
        settled = column.run(part).settled
    return column


def exchange(feed, feed_in, top, closer, outlet, feed_k):
    """The outlet, `top` K hot, warms a feed that comes with `feed_in` J until it is `closer` K colder than the outlet comes."""
    leaves = top - closer
    passed = feed(leaves) - feed_in
    hot = outlet(top)
    cools = lambda joules: brentq(lambda t: outlet(t) - hot + joules, 280, top, xtol=1e-10) if joules > 0 else top
    apart = lambda t: cools(feed(leaves) - feed(t)) - t
    # Tables show where the two come closest, and the exact heats say how close.
    warm = np.linspace(feed_k, leaves, 121)
    warms = np.array([feed(t) for t in warm])
    cold = np.linspace(cools(passed), top, 121)
    cooled = np.interp(warms - warms[-1] + hot, [outlet(t) for t in cold], cold)
    i = int((cooled - warm).argmin())
    near = minimize_scalar(apart, bounds=(warm[max(i - 1, 0)], warm[min(i + 1, 120)]), method="bounded", options={"xatol": 1e-3})
    closest = min(near.fun, apart(leaves), apart(feed_k))
    return {
        "heat_passed": passed, "feed_in_temperature": feed_k, "feed_out_temperature": leaves, "outlet_in_temperature": top,
        "outlet_out_temperature": cools(passed), "closest_approach": closest,
    }


def work_out(day, atoms, records=RECORDS):
    """Every number of the hour, by the place and the name that the day gives it."""
    heat, found = Heat(atoms, {}, records), {}
    fresh, header = day.some(NAPHTHA, "amount."), day.some(HEADER, "amount.")
    came_j, header_j = day(NAPHTHA, "enthalpy"), day(HEADER, "enthalpy")
    came_pa, strip_pa = day(NAPHTHA, "pressure"), day(f"{UNIT}/reboiler", "pressure")
    formula = {name: f"C{held['C']}H{held['H']}" for name, held in atoms.items() if set(held) == {"C", "H"}}
    of = isomers()
    rows = [("H2", "hydrogen", 1.0)] + [(name, pure, share) for name in fresh for pure, share in of[formula[name]].items()]
    owner, names = np.array([name for name, *_ in rows]), [pure for _, pure, _ in rows]
    mix = Mixture(names)
    raw = np.array([fresh.get(name, 0.0) * share for name, _, share in rows])
    kg = raw @ mix.kg_mol
    lumps = lambda moles: {name: float(moles[owner == name].sum()) for name in ("H2", *fresh)}

    def stand(moles, t, p, liquid=None):
        """J above the ideal gases, and the vapor's share: with the phases that they have, or as one that is given."""
        n = moles.sum()
        one = lambda part, side: mix.phase([t], [p], part[None], side)[1][0]
        if liquid is not None:
            return n * one(moles / n, liquid), float(not liquid)
        share, x, y = mix.flash(t, p, moles / n)
        joules = n * ((share * one(y, False) if share > 0 else 0) + ((1 - share) * one(x, True) if share < 1 else 0))
        if share in (0, 1):  # beyond its critical point a phase is neither, and gets its name from its density, as in FORL
            share = float(mix.volume(t, p, moles / n, share == 0) >= 0.3)
        return joules, share

    # An ideal gas is a real one at no pressure. The ledger's records and the equation meet at one temperature.
    zero = lambda moles: moles.sum() * mix.phase([DATUM], [1e-3], (moles / moles.sum())[None], False)[1][0]
    ledger = lambda moles, joules: heat.gas(lumps(moles), DATUM) - zero(moles) + joules

    dense = densities()
    heavy = {name: mol * (atoms[name]["C"] * 12.011 + atoms[name]["H"] * 1.008) / 1000 for name, mol in fresh.items()}
    volume = sum(mass / dense[atoms[name]["C"], atoms[name]["H"]] / WATER for name, mass in heavy.items() if atoms[name]["C"] >= 5)
    round_h2 = ROUND / NORMAL * volume * kg / sum(heavy.values())

    # The drum behind the bed: naphtha takes up hydrogen until liquid and gas agree.
    cold, bed_pa = kaduna("feed_supply") + ZERO, min(kaduna("pressure") * KG_CM2, LAST_PA)

    def rests(dissolved):
        """The liquid, the gas above it, and how many moles of gas the liquid asks for beyond one. Hydrogen is what the naphtha's vapors leave of the gas:
        without that the equation has a second solution at every amount, a gas that is the liquid itself."""
        liquid = raw.copy()
        liquid[0] = dissolved
        x, gas = liquid / liquid.sum(), np.eye(len(raw))[0]
        for _ in range(200):
            y = mix.ratio([cold], [bed_pa], x[None], gas[None])[0] * x
            new = np.append(1 - y[1:].sum(), y[1:])
            settled, gas = np.abs(new - gas).max() < 1e-15, new
            if settled:
                break
        return liquid, gas, y.sum() - 1

    dissolved = brentq(lambda mol: rests(mol)[2], 1e-4 * raw.sum(), 0.2 * raw.sum(), xtol=1e-9 * raw.sum(), rtol=1e-14)
    liquid, gas, _ = rests(dissolved)
    whole = round_h2 / gas[0]
    charge = liquid + whole * gas
    found |= {(f"{UNIT}/drum", "gas_amount"): whole, (f"{UNIT}/drum", "mole_fraction.H2"): gas[0], (f"{UNIT}/drum", "hydrogen_dissolved"): dissolved}

    # Around the bed. Beyond the last temperature of the equation the heat goes on as the records' does.
    beyond = {}

    def around(t):
        last = min(t, LAST_K)
        joules = stand(charge, last, bed_pa)[0]
        if t > last:
            if not beyond:
                beyond["last"] = heat.gas(lumps(charge), LAST_K)
            joules += heat.gas(lumps(charge), t) - beyond["last"]
        return joules

    warmed, inlet, outlet = (kaduna(q) + ZERO for q in ("feed_target", "charge_target", "effluent_supply"))
    cold_j = around(cold)
    passed = exchange(around, cold_j, outlet, outlet - warmed, around, cold)
    found |= {(f"{UNIT}/exchanger", q): v for q, v in passed.items()}
    found[f"{UNIT}/heater", "heat"] = around(inlet) - around(warmed)
    found[f"{UNIT}/heater", "boiled_before"] = stand(charge, warmed, bed_pa)[1]
    found[f"{UNIT}/cooler", "heat"] = -(around(outlet) - passed["heat_passed"] - cold_j)

    # The stripper. The paper counts its trays from the top.
    fed = liquid @ mix.kg_mol
    risen = (design("top") - (design("feed") - design("bottom"))) / design("feed") * fed
    leaves, trays = measured("top") / measured("feed") * fed, int(design("trays"))
    warm = kaduna("stripper_feed_target") + ZERO
    column = strip(mix, trays, trays + 1 - int(design("feed_tray")), strip_pa, warm, liquid, leaves, risen, design("tray_efficiency") / 100)
    up, under = column.D * column.d, column.B * column.b
    top_k = column.cooled[0]
    for i, t in enumerate(column.T):
        place = f"{UNIT}/stage.{i + 1}" if i < trays else f"{UNIT}/reboiler"
        found |= {(place, "temperature"): t, (place, "gas_amount"): column.V[i], (place, "liquid_amount"): column.L[i]}
    found[f"{UNIT}/reboiler", "heat"] = column.reboiler
    found |= {(f"{UNIT}/condenser", "temperature"): top_k, (f"{UNIT}/condenser", "heat"): -column.condenser}
    feed_heat = lambda t: stand(liquid, t, strip_pa)[0]
    passed = exchange(feed_heat, feed_heat(cold), column.T[-1], column.T[-1] - warm, lambda t: stand(under, t, strip_pa, True)[0], cold)
    found |= {(f"{UNIT}/bottoms-exchanger", q): v for q, v in passed.items()}
    found |= {(f"{UNIT}/feed", "temperature"): column.feed_k, (f"{UNIT}/feed", "heat"): passed["heat_passed"]}

    # What leaves, on the ledger. The naphtha leaves as warm as it came.
    came = brentq(lambda t: ledger(raw, stand(raw, t, came_pa)[0]) - came_j, 280, LAST_K, xtol=1e-10)
    header_k = brentq(lambda t: heat.gas(header, t) - header_j, 250, 500, xtol=1e-10)
    rest = header | {"H2": header["H2"] - dissolved}
    streams = (
        (f"{UNIT}.0", lumps(under), ledger(under, stand(under, came, came_pa, True)[0]), came),
        (f"{UNIT}.1", lumps(up), ledger(up, stand(up, top_k, strip_pa, False)[0]), top_k), (f"{UNIT}.2", rest, heat.gas(rest, header_k), header_k),
    )
    for name, held, joules, t in streams:
        found |= {(name, "enthalpy"): joules, (name, "temperature"): t, (name, "mass_flow"): heat.kg(held) / 3600}
        found |= {(name, f"amount.{k}"): mol for k, mol in held.items() if mol > 1e-6}
    found[UNIT, "heat"] = sum(joules for _, _, joules, _ in streams) - came_j - header_j
    return found


def whole_day(path, last):
    atoms, _, hours = read(path, last)
    bad, total, worst = 0, 0, {"K": (0.0, None, 0), "share": (0.0, None, 0)}
    with ProcessPoolExecutor(min(len(hours), 8)) as pool:
        all_found = list(pool.map(work_out, map(Hour, hours), [atoms] * len(hours)))
    for i, (rows, found) in enumerate(zip(hours, all_found)):
        most, missing, count = compare(found, rows)
        assert not missing, missing[:5]
        total += count
        for kind, one in most.items():
            worst[kind] = max(worst[kind], (*one, i), key=lambda k: k[0])
        for name, mine in found.items():
            kind, gap = apart(name, mine, rows[name])
            if not gap <= (CLOSE_K if kind == "K" else CLOSE):  # so that no number at all fails too
                bad += 1
                if bad <= 30:
                    print(f"hour {i}: {' '.join(name)}: here {mine:.9g}, FORL {rows[name]:.9g}")
    print(f"{len(hours)} hours, {total} numbers: at most {worst['share'][0]:.1e} of a number (allowed {CLOSE:.0e}), at {worst['share'][1]} in hour {worst['share'][2]}")
    print(f"and at most {worst['K'][0]:.1e} K (allowed {CLOSE_K}), at {worst['K'][1]} in hour {worst['K'][2]}")
    print(f"second calculation: {f'fails in {bad} numbers' if bad else 'holds' if total else 'has nothing to compare'}")
    return int(bad > 0 or not total)


def write(path):
    atoms, _, hours = read(path, 1)
    day = Hour(hours[0])
    found = work_out(day, atoms)
    lines = ["role\tplace\tquantity\tvalue"]
    lines += [f"component\t{name}\t{' '.join(f'{e}:{n}' for e, n in held.items())}\t" for name, held in atoms.items()]
    lines += [f"came\t{place}\t{quantity}\t{value!r}" for (place, quantity), value in day.asked.items()]
    lines += [f"found\t{place}\t{quantity}\t{float(value):.10g}" for (place, quantity), value in found.items()]
    PATH.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(day.asked)} numbers came in and {len(found)} came out")
    return 0


def check(path):
    atoms, came, kept = {}, {}, {}
    for row in table(path.absolute()):
        if row["role"] == "component":
            atoms[row["place"]] = {a.split(":")[0]: int(a.split(":")[1]) for a in row["quantity"].split()}
        else:
            (came if row["role"] == "came" else kept)[row["place"], row["quantity"]] = float(row["value"])
    found = work_out(Hour(came), atoms)
    most, missing, count = compare(found, kept)
    print(f"{count} numbers, at most {most['share'][0]:.1e} of a number and {most['K'][0]:.1e} K from the table's")
    for name in missing:
        print(f"the table lacks {' '.join(name)}")
    return int(bool(missing) or count != len(kept) or most["share"][0] > 1e-7 or most["K"][0] > 1e-5)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    choice = parser.add_mutually_exclusive_group()
    choice.add_argument("--day", type=Path, metavar="DAY")
    choice.add_argument("--write", type=Path, metavar="DAY")
    choice.add_argument("--check", action="store_true")
    parser.add_argument("--hours", type=int, default=24)
    parser.add_argument("--table", type=Path, default=PATH, help="another table to check")
    asked = parser.parse_args()
    if asked.day:
        return whole_day(asked.day, asked.hours)
    return write(asked.write) if asked.write else check(asked.table)


if __name__ == "__main__":
    sys.exit(main())
