#!/usr/bin/env python3
"""What a refinery's heaters burn for each barrel. Calculates tests/fixtures/plant/heaters_reference.tsv again, without FORL (RC-33.66).

    python3 scripts/plant/heaters_reference.py --check [--day DAY] [--table TABLE]
    python3 scripts/plant/heaters_reference.py --write --day DAY

A second calculation for `crates/forl-flowsheet/tests/heaters_per_barrel.rs`, from the program whose forecast was stamped by two outside authorities at
00:41:47 UTC on 2026-12-25. It fails both judgments as FORL does, by the same numbers.

DAY is the file that `examples/crude_state.rs` writes (.tsv or .tsv.gz). From it come the heats of the towers' heaters and of the heaters between the
reformer's beds, the flows of naphtha and recycle gas, and the temperatures of the first bed's inlet and the last bed's outlet. What the exchanger
passes on, and so what the first heater still has to give, is calculated here: with the lumps' ideal heats above 500 K (GRI-Mech 3.0 up to propane, NASA's records beyond,
as in `crude_refinery_reference.py`), and below with Peng
and Robinson's equation (`light_column_reference.py`). The two scales meet at 38 °C, where the books of FORL's refinery hand over from one to the other:
there a lump counts the same whatever substances stand for it. For fresh naphtha those are the ones of Porvoo's dehexanizer, as in FORL, and for all that
passed the reactors those of `reformer_drum_reference.py`. The flue gas is `crude_heater_reference.py`'s. Without DAY those numbers are taken from the
table, and the fires, the tests and the rivals are calculated from them.

`--check` passes if every number is within 0.1 in 100 of the table's. With DAY the exchanger's closest approach in the first hour must also be within
0.5 K of the day's. Exit 0 if so, 1 if not.
"""
import argparse
import csv
import gzip
import math
import pathlib
import sys

import numpy as np

import crude_heater_reference as heater
import detroit_heaters_reference as detroit
from gaps import sized

FIXTURES = pathlib.Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
PATH = FIXTURES / "heaters_reference.tsv"
CLOSE = 1e-3
BTU, BARREL, WATER = 1055.05585262, 0.158987294928, 999.016  # J, m3, kg/m3 at 60 °F
APPROACH, CLOSER, WALL, AIR_K = 80.0, 48.0, 0.02, 293.15
BOILED_K = 500.0  # both streams are all vapor here, and the lumps' own heats take over
CRUDE = ("crude-2017-08", "crude-2018-06", "crude-2019-01", "crude-2019-06", "crude-2019-08", "crude-2019-10")
YEARS = ("2015", "2018", "2020")
FIRES = ("TOWER/heater", "VACUUM/heater", *(f"REFORMER/heater.{k}" for k in (1, 2, 3, 4)))
mean = lambda values: sum(values) / len(values)


def plain(text):
    """1,191,609 and 1.191.609 are the same number. One dot alone is a decimal one, and so is a comma that other than three digits follow: 285,9."""
    if len(text.rpartition(",")[2]) != 3:
        text = text.replace(",", ".")
    text = text.replace(",", "")
    return float(text.replace(".", "") if text.count(".") > 1 else text)


with open(FIXTURES / "figures.tsv", encoding="utf-8", newline="") as f:
    CASES = ("stack/crude-20", "stack/charge-20", "stack/inter-20", "refinery/trecate-heaters", "crude/leona")
    PRINTED = {(r["case"], r["quantity"]): r["printed"] for r in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE) if r["case"].startswith(CASES)}


def printed(case, quantity):
    """A test's average. The interheaters' test of 2015 prints three runs and none."""
    if (case, quantity) in PRINTED:
        return plain(PRINTED[case, quantity])
    return mean([plain(PRINTED[case, f"{quantity}_{run}"]) for run in (1, 2, 3)])


def stack(case):
    """Oxygen in the dry gas, and K. June 2018's reports print no temperature: the same stack's other two tests stand in."""
    heater_name, year = case.rsplit("-", 1)
    cases = [f"{heater_name}-{other}" for other in ("2015", "2020")] if year == "2018" else [case]
    return printed(f"stack/{case}", "oxygen") / 100, heater.kelvin(mean([printed(f"stack/{c}", "stack_temperature") for c in cases]))


def left(oxygen, kelvin):
    """What the tubes get of a joule of the fuel's gross heat, and the stack's loss."""
    gas = detroit.FUEL
    loss = heater.Flue(gas.atoms, oxygen).loss(kelvin, AIR_K) / gas.gross
    return 1 - loss - WALL, loss


STACKS = {"TOWER/heater": CRUDE, "REFORMER/heater.1": [f"charge-{year}" for year in YEARS], "REFORMER/heater.2": [f"inter-{year}" for year in YEARS]}
STACKS |= {"VACUUM/heater": CRUDE} | {f"REFORMER/heater.{k}": STACKS["REFORMER/heater.2"] for k in (3, 4)}


def read(day):
    """Each hour's numbers of the places that count, and the atoms of the components."""
    places = {"TOWER/heater", "VACUUM/heater", "NAPHTHA.0", "DEHEXANIZER.0", "REFSPLIT.0", "REFSEP.1", "REFORMER.0", "REFORMER/bed.1@0", "REFORMER/bed.1", "REFORMER/exchanger", *FIRES}
    rows, atoms = {}, {}
    with gzip.open(day, "rt", encoding="utf-8") if day.suffix == ".gz" else open(day, encoding="utf-8") as text:
        for line in text:
            cells = line.rstrip("\n").split("\t")
            if cells[0] == "# component":
                atoms[cells[1]] = {a.split(":")[0]: int(a.split(":")[1]) for a in cells[2].split()}
            elif cells[0].isdigit() and cells[1] in places:
                rows.setdefault((cells[1], cells[2]), []).append(float(cells[3]) if cells[3] else math.nan)
    hours = len(rows.get(("TOWER/heater", "heat"), []))
    if not hours or len(rows.get(("REFORMER/exchanger", "heat_passed"), [])) != hours:
        raise SystemExit("the day has no heaters, or no exchanger before the reformer")
    return rows, atoms


def of_day(day):
    """The numbers that need the day: barrels, heats into the tubes and the exchanger. Means over its hours, in J an hour and K."""
    import reformer_reference as reformer  # NASA's heats of the lumps
    from crude_refinery_reference import GRI  # and those of the light gases that FORL uses, from GRI-Mech 3.0
    from light_column_reference import Mixture, constants, printed as analysis  # Peng and Robinson's equation
    from reformer_drum_reference import Network

    reformer.RECORD.update({k: [0.0, 0.0, *terms] for k, terms in GRI.items()})
    rows, atoms = read(day)
    hours = range(len(rows["TOWER/heater", "heat"]))
    net = Network()

    def lump(name):
        c, h = atoms[name].get("C", 0), atoms[name]["H"]
        return "H2" if c == 0 else {2 * c + 2: "P", 2 * c: "N", 2 * c - 6: "A"}[h] + str(c)

    amounts = lambda stream, hour: {q[7:]: v[hour] for (place, q), v in rows.items() if place == stream and q.startswith("amount.") and v[hour] > 0}
    average = lambda place, quantity: mean(rows[place, quantity])

    def warming(hour, low, high):
        """J that the feed takes up as a gas."""
        cold, hot = (dict(zip(reformer.LUMPS, reformer.heats(t)[:, 1])) for t in (low, high))
        return sum(mol * (hot[lump(name)] - cold[lump(name)]) for name, mol in amounts("NAPHTHA.0", hour).items())

    # Every lump is as dense as the mean of the pure substances of its family and carbon number.
    dense = {}
    with open(FIXTURES / "naphtha_hydrocarbons.tsv", encoding="utf-8", newline="") as f:
        for r in csv.DictReader(f, delimiter="\t"):
            family = r["family"][0].upper()
            carbon = round((float(r["kg_kmol"]) + {"P": -2.016, "N": 0.0, "A": 6.048}[family]) / 14.027)
            dense.setdefault(family + str(carbon), []).append(float(r["gravity_60f"]))
    kg = lambda name, mol: mol * (atoms[name]["C"] * 12.011 + atoms[name]["H"] * 1.008) / 1000
    fresh = [(kg(name, mol), mean(dense[lump(name)])) for hour in hours for name, mol in amounts("DEHEXANIZER.0", hour).items() if atoms[name].get("C", 0) >= 5]
    naphtha = sum(weight / (gravity * WATER) for weight, gravity in fresh) / BARREL / len(hours)

    def straight_run():
        """Porvoo's substances of each formula by their shares. A formula that its feed does not name has the drum's."""
        feed = {q[5:]: w for q, w in analysis("dehexanizer/porvoo").items() if q.startswith("feed_") and w < 100 and q not in ("feed_tray", "feed_temperature")}
        spread = {}
        for name in net.lumps:
            same = {s: w for s, w in feed.items() if constants(s)[:2] == (atoms[name].get("C", 0), atoms[name]["H"])}
            spread[name] = {s: w / sum(same.values()) for s, w in same.items()} or net.of[name]
        pure = sorted({s for shares in spread.values() for s in shares})
        return Mixture(pure), np.array([[spread[name].get(s, 0.0) for name in net.lumps] for s in pure])

    behind, ahead = (net.mix, net.spread), straight_run()
    datum = net.DATUM

    def moles(stream, hour):
        got = amounts(stream, hour)
        return np.array([got.get(name, 0.0) for name in net.lumps])

    def heat(lumps, t, p, substances=behind, gas=None):
        """J above the ideal gases at 38 °C, with the phases that the stream has. `gas` is the share of it that is a gas, where the day says 0 or 1."""
        if t > BOILED_K:
            hot, cold = (dict(zip(reformer.LUMPS, reformer.heats(k)[:, 1])) for k in (t, datum))
            return sum(mol * (hot[lump(name)] - cold[lump(name)]) for name, mol in zip(net.lumps, lumps) if mol > 0)
        mix, spread = substances
        n = spread @ lumps
        z = n / n.sum()
        share, x, y = mix.flash(t, p, z) if gas is None else (gas, z, z)
        one = lambda part, liquid, t=t, p=p: mix.phase([t], [p], part[None], liquid)[1][0]
        real = (share * one(y, False) if share > 0 else 0) + ((1 - share) * one(x, True) if share < 1 else 0)
        return n.sum() * (real - one(z, False, datum, 1.0))

    def kelvin_with(n, p, joule, low, high):
        """Where the stream holds this much heat."""
        at_low, at_high = heat(n, low, p), heat(n, high, p)
        while high - low > 1e-3:
            middle = min(max(low + (joule - at_low) / (at_high - at_low) * (high - low), low + 0.05 * (high - low)), high - 0.05 * (high - low))
            here = heat(n, middle, p)
            low, at_low, high, at_high = (middle, here, high, at_high) if here < joule else (low, at_low, middle, here)
        return (low + high) / 2

    def whole(stream, gas):
        assert set(rows[stream, "gas_share"]) == {gas}, stream
        return gas

    first, first_closer, passed, comes, goes = [], [], [], [], []
    for hour in hours:
        at = lambda place, quantity: rows[place, quantity][hour]
        enter, leave = at("REFORMER/bed.1@0", "temperature"), at("REFORMER.0", "temperature")
        feed_pa, outlet_pa = at("REFORMER/bed.1", "pressure"), at("REFORMER.0", "pressure")
        first.append(warming(hour, leave - APPROACH, enter))
        first_closer.append(warming(hour, leave - CLOSER, enter))
        feed, outlet = moles("NAPHTHA.0", hour), moles("REFORMER.0", hour)
        # Naphtha and recycle gas as they come, each with its own heat. The one leaves a column's reboiler as a liquid and the other a drum as a gas, and
        # so they are priced: the isomers of a lump move apart in a column, and by the shares of its feed a little of the naphtha would seem to boil.
        liquid = heat(moles("DEHEXANIZER.0", hour), at("DEHEXANIZER.0", "temperature"), at("DEHEXANIZER.0", "pressure"), ahead, whole("DEHEXANIZER.0", 0))
        gas = heat(moles("REFSPLIT.0", hour), at("REFSPLIT.0", "temperature"), at("REFSEP.1", "pressure"), behind, whole("REFSPLIT.0", 1))
        comes.append(kelvin_with(feed, feed_pa, liquid + gas, 300.0, 450.0))
        passed.append(heat(feed, leave - APPROACH, feed_pa) - liquid - gas)
        goes.append(kelvin_with(outlet, outlet_pa, heat(outlet, leave, outlet_pa) - passed[-1], 330.0, 500.0))
        if hour == 0:
            # Along the way from the hot end, the feed at every 2.5 K.
            warm = np.arange(comes[0], leave - APPROACH, 2.5)
            given = [heat(feed, leave - APPROACH, feed_pa) - heat(feed, t, feed_pa) for t in warm]
            grid = np.arange(goes[0] - 5, leave + 5, 2.5)
            spent = heat(outlet, leave, outlet_pa) - np.array([heat(outlet, t, outlet_pa) for t in grid])
            closest = min(np.interp(given, spent[::-1], grid[::-1]) - warm)
    found = {
        "day/crude_barrels": 637_500 / (printed("crude/leona", "specific_gravity") * WATER) / BARREL,
        "day/naphtha_barrels": naphtha,
        "day/naphtha_kg": 3600 * average("DEHEXANIZER.0", "mass_flow") / naphtha,
        "REFORMER/exchanger/heat_passed": mean(passed),
        "REFORMER/exchanger/feed_in_temperature": mean(comes),
        "REFORMER/exchanger/outlet_out_temperature": mean(goes),
        "REFORMER/exchanger/heater_at_48_K": mean(first_closer),
        "REFORMER/heater.1/heat": mean(first),
    }
    found |= {f"{place}/heat": average(place, "heat") for place in FIRES if place != "REFORMER/heater.1"}
    return found, abs(closest - rows["REFORMER/exchanger", "closest_approach"][0])


def results(given):
    """All rows, from the numbers that need the day."""
    out = dict(given)
    burned = heater.Flue(detroit.FUEL.atoms, 0.05).moles["CO2"] / detroit.FUEL.gross  # mol of CO2 with each joule
    for place in FIRES:
        oxygen, kelvin = (mean(values) for values in zip(*map(stack, STACKS[place])))
        tubes, loss = left(oxygen, kelvin)
        gross = given[f"{place}/heat"] / tubes
        out |= {f"{place}/gross_heat": gross, f"{place}/stack_loss": gross * loss, f"{place}/flue_gas.CO2": gross * burned}
        out[f"{place}/air"] = gross / detroit.FUEL.gross * heater.Flue(detroit.FUEL.atoms, oxygen).air / heater.AIR_O2
    crude, naphtha = given["day/crude_barrels"], given["day/naphtha_barrels"]
    between = sum(given[f"REFORMER/heater.{k}/heat"] for k in (2, 3, 4)) / naphtha
    tests = [(case, "fired", (given["TOWER/heater/heat"] + given["VACUUM/heater/heat"]) / crude) for case in CRUDE]
    for year in YEARS:
        tests.append((f"charge-{year}", "fired", given["REFORMER/heater.1/heat"] / naphtha))
        tests.append((f"charge-{year}", "fired_at_48_K", given["REFORMER/exchanger/heater_at_48_K"] / naphtha))
        tests.append((f"inter-{year}", "fired", between))
    for case, quantity, a_barrel in tests:
        out[f"{case}/{quantity}"] = a_barrel * printed(f"stack/{case}", "charge_rate") / 24 / left(*stack(case))[0]
    days = [heater.Day(day) for day in heater.DAYS]
    out["rivals/tosco"] = mean([sum(d.fired()) / (d.mean("crude") * d.all["crude_reading_unit"] / 24) for d in days])
    trecate = lambda quantity: printed("refinery/trecate-heaters", quantity)
    # MWh, of which two of the three are printed with one dot.
    yearly = [1000 * trecate("crude_2_yearly"), trecate("crude_3_yearly"), 1000 * trecate("vacuum_yearly")]
    tonnes = 1000 * (yearly[0] / trecate("crude_2_per_tonne") + yearly[1] / trecate("crude_3_per_tonne"))
    out["rivals/trecate_crude"] = sum(yearly) / tonnes * 3.6e9
    for name, quantity in (("semi", "reformer_per_tonne"), ("cyclic", "cyclic_reformer_per_tonne")):
        out[f"rivals/{name}"] = trecate(quantity) * 3600 * given["day/naphtha_kg"]
    out["fuel/gross_heat"] = detroit.FUEL.gross
    return out


def main():
    ask = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ask.add_argument("--check", action="store_true")
    ask.add_argument("--write", action="store_true")
    ask.add_argument("--day", type=pathlib.Path)
    ask.add_argument("--table", type=pathlib.Path, default=PATH, help="another table to compare with")
    asked = ask.parse_args()
    if asked.check == asked.write or asked.write and asked.day is None:
        ask.error("--check, or --write with --day")
    apart = None
    if asked.day is not None:
        sys.argv = sys.argv[:1]
        given, apart = of_day(asked.day)
    if asked.write:
        lines = (f"{key.rpartition('/')[0]}\t{key.rpartition('/')[2]}\t{value:.9g}\n" for key, value in results(given).items())
        PATH.write_text("place\tquantity\tvalue\n" + "".join(lines), encoding="utf-8")
        return 0
    cells = [line.split("\t") for line in asked.table.read_text(encoding="utf-8").splitlines()[1:]]
    table = {f"{place}/{quantity}": float(value) for place, quantity, value in cells}
    if asked.day is None:
        needed = [f"{place}/heat" for place in FIRES] + [k for k in table if k.startswith(("day/", "REFORMER/exchanger/"))]
        given = {key: table[key] for key in needed}
    found = results(given)
    if set(found) != set(table):
        print(f"rows that only one of the two has: {sorted(set(found) ^ set(table))[:4]}")
        return 1
    gaps = {key: sized(abs(value / table[key] - 1)) for key, value in found.items()}
    worst = max(gaps, key=gaps.get)
    print(f"{len(gaps)} numbers, {len(given)} of them {'from the table' if asked.day is None else 'from the day'}, the largest gap {100 * gaps[worst]:.1e} in 100 at {worst}")
    if apart is not None:
        print(f"closest approach in the first hour: {apart:.2f} K beside the day's")
    return int(not (gaps[worst] < CLOSE and (apart is None or apart < 0.5)))


if __name__ == "__main__":
    sys.exit(main())
