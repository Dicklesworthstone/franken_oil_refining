#!/usr/bin/env python3
"""Preheat trains, calculated a second time without FORL's code, and tests/fixtures/plant/preheat_train_reference.tsv (RC-33.63).

    python3 scripts/plant/preheat_train_reference.py --write          make the table again
    python3 scripts/plant/preheat_train_reference.py --check [TABLE]  calculate it again and compare
    python3 scripts/plant/preheat_train_reference.py --day FILE       the train in a day of FORL's refinery (examples/crude_state.rs)

**Three plants.** Gothenburg, Suez and a design in South Africa, from the rows `train/` of figures.tsv. Every exchanger passes heat in counterflow with the
same number of transfer units. Heat capacity rates are constant there, so the textbook's closed form gives the heat. FORL's library counts through the
exchanger instead. The number is set on Gothenburg (first law) or on Suez (second law).

**FORL's own train.** An oil's heat grows with the temperature as NBS Miscellaneous Publication 97 has it, equation 5: for each gravity another size, and
the same shape for all. So one temperature and one heat content fix a stream. This script takes from the file only what comes to the train: the crude from
its tank, the water around the desalter, each hot stream as it leaves its tower, and how cold a tower wants its pumparound back. It counts through every
exchanger and through the desalter, and compares all temperatures behind them with the file's. Water's heat grows evenly.
"""
import collections
import math
import sys
from pathlib import Path
from gaps import sized

FIXTURES = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
PATH = FIXTURES / "preheat_train_reference.tsv"
ALLOWED_K = 0.01  # by the rule of the bead


def figures():
    found = {}
    for line in (FIXTURES / "figures.tsv").read_text(encoding="utf-8").splitlines():
        case, quantity, printed = line.split("\t")[:3]
        if case.startswith("train/"):
            found[case.removeprefix("train/"), quantity] = float(printed.replace(",", ""))
    return found


F = figures()


def share(units, ratio):
    """The part of the largest possible heat that a counterflow exchanger passes."""
    if abs(1.0 - ratio) < 1e-9:
        return units / (1.0 + units)
    left = math.exp(-units * (1.0 - ratio))
    return (1.0 - left) / (1.0 - ratio * left)


def run(first, stages, units):
    """A stage is the crude's change in a vessel, or branches side by side: each a list of (name, hot rate, crude rate, where the hot stream comes from),
    the last a temperature or the name of an exchanger. Returns the crude's last temperature, and {name: (hot in, hot out, crude in, crude out)}."""
    found = {}
    for _ in range(1000):
        before = {name: ends[1] for name, ends in found.items()}
        crude = first
        for stage in stages:
            if isinstance(stage, float):
                crude += stage
                continue
            ends = []
            for branch in stage:
                own = crude
                for name, hot, cold, source in branch:
                    enters = before.get(source, own + 50.0) if isinstance(source, str) else source
                    small, large = min(hot, cold), max(hot, cold)
                    heat = max(0.0, share(units, small / large) * small * (enters - own))
                    found[name] = (enters, enters - heat / hot, own, own + heat / cold)
                    own += heat / cold
                ends.append((branch[0][2], own))
            crude = math.fsum(rate * end for rate, end in ends) / math.fsum(rate for rate, _ in ends)
        if before and all(abs(ends[1] - before[name]) < 1e-11 for name, ends in found.items()):
            return crude, found
    raise SystemExit("a train does not settle")


def set_on(train, last):
    low, high = 1e-3, 30.0
    for _ in range(100):
        middle = 0.5 * (low + high)
        low, high = (middle, high) if run(*train, middle)[0] < last else (low, middle)
    return 0.5 * (low + high)


def gothenburg():
    own = lambda place, quantity: F["gothenburg", f"{place}/{quantity}"]
    one = lambda name, source=None: [(name, own(name, "hot_rate"), own(name, "crude_rate"), source or own(name, "hot_in"))]
    both = ("E-102", "E-103")
    mixed = math.fsum(own(n, "crude_rate") * own(n, "crude_out") for n in both) / math.fsum(own(n, "crude_rate") for n in both)
    return own("E-101AB", "crude_in"), [
        [one("E-101AB", "E-102")],
        [one("E-107C"), one("E-107D", "E-103")],
        [one("E-122ABCD")],
        [one("E-102"), one("E-103")],
        own("E-104", "crude_in") - mixed,
        [one("E-104", "E-106AB")],
        [one("E-105AB", "E-105C")],
        [one("E-107AB", "E-120CD")],
        own("E-106AB", "crude_in") - own("E-107AB", "crude_out"),
        [one("E-106AB", "E-120AB")],
        [one("E-105C")],
        [one("E-120AB"), one("E-120CD")],
        [one("E-121")],
    ]


OILS = {"gas_oil": ("E-1", "E-9"), "fuel_oil": ("E-2", "E-6", "E-7", "E-10"), "kerosene": ("E-3",), "top_pumparound": ("E-4",),
        "bottom_pumparound": ("E-5", "E-8")}


def suez(capacity=None):
    """The crude's heat capacity in kcal/(kg K), or None for what the hot streams give it in each part of the train."""
    crude = lambda quantity: F["suez", f"crude/{quantity}"]
    oil = {name: stream for stream, names in OILS.items() for name in names}
    hot = {name: F["suez", f"{s}/flow"] * F["suez", f"{s}/heat_capacity"] for name, s in oil.items()}
    parts = (
        ("E-1 E-2 E-3 E-4", 3, "in", "before_desalter", "flow"),
        ("E-5 E-6", 2, "behind_desalter", "before_drum", "flow"),
        ("E-7 E-8 E-9", 3, "behind_drum", "before_E-10", "liquid_behind_the_drum"),
        ("E-10", 1, "before_E-10", "heater_inlet", "liquid_behind_the_drum"),
    )
    cold = {}
    for names, branches, start, end, flow in parts:
        given = math.fsum(hot[n] * (F["suez", f"{n}/hot_in"] - F["suez", f"{n}/hot_out"]) for n in names.split())
        whole = capacity * crude(flow) if capacity else given / (crude(end) - crude(start))
        cold |= {name: whole / branches for name in names.split()}
    one = lambda name, source=None: (name, hot[name], cold[name], source or F["suez", f"{oil[name]}/hot_in"])
    return crude("in"), [
        [[one("E-1", "E-9")], [one("E-2", "E-6")], [one("E-3"), one("E-4")]],
        crude("behind_desalter") - crude("before_desalter"),
        [[one("E-5", "E-8")], [one("E-6", "E-7")]],
        crude("behind_drum") - crude("before_drum"),
        [[one("E-9")], [one("E-7", "E-10")], [one("E-8")]],
        [[one("E-10")]],
    ]


def south_africa(units):
    own = lambda place, quantity: F["south-africa", f"{place}/{quantity}"]
    one = lambda name, source=None: [[(name, own(name, "hot_rate"), own(name, "crude_rate"), source or own(name, "hot_in"))]]
    second, behind = run(own("10-E-08", "crude_in"), [one("10-E-08"), one("10-E-22")], units)
    first, before = run(own("10-E-01", "crude_in"), [
        one("10-E-01"),
        one("10-E-02"),
        one("10-E-04"),
        one("10-E-03", "10-E-17&18"),
        own("10-E-17&18", "crude_in") - own("10-E-03", "crude_out"),
        one("10-E-17&18"),
        one("10-E-06", behind["10-E-22"][1]),
        one("10-E-07", behind["10-E-08"][1]),
        one("10-E-05"),
        one("10-E-21"),
    ], units)
    return first, second, before | behind


def second_law():
    return set_on(suez(), F["suez", "crude/heater_inlet"])


def table():
    rows = []

    def tell(case, found):
        for name, (_, hot, _, crude) in found.items():
            rows.extend(((case, f"{name}/hot_out", hot), (case, f"{name}/crude_out", crude)))

    first_law = set_on(gothenburg(), F["gothenburg", "E-121/crude_out"])
    rows.append(("first-law", "units", first_law))
    tell("gothenburg", run(*gothenburg(), first_law)[1])
    for case in ("suez", "suez-stabilizer"):
        last, found = run(*suez(F[case, "crude/heat_capacity"]), first_law)
        rows.append((case, "heater_inlet", last))
        tell(case, found)
    second = second_law()
    rows.append(("second-law", "units", second))
    tell("suez-second", run(*suez(), second)[1])
    for case, units in (("south-africa", first_law), ("south-africa-second", second)):
        last, behind, found = south_africa(units)
        rows.extend(((case, "heater_inlet", last), (case, "second_heater_inlet", behind)))
        tell(case, found)
    return rows


def check(path):
    lines = [line.split("\t") for line in path.read_text(encoding="utf-8").splitlines()[1:]]
    kept = {(case, quantity): float(value) for case, quantity, value in lines}
    again = {(case, quantity): value for case, quantity, value in table()}
    if len(kept) != len(lines) or kept.keys() != again.keys():
        sys.exit("the table has other rows")
    worst = max(again, key=lambda key: sized(abs(again[key] - kept[key])))
    gap = sized(abs(again[worst] - kept[worst]))
    print(f"{len(again)} numbers, largest gap {gap:.1e} at {' '.join(worst)}")
    return gap < 1e-6


# ------------------------------------------------------------------------------------------------------------------------------- FORL's own train
# NBS Miscellaneous Publication 97, equation 5: (0.388 + 0.00045 t) / sqrt(d) Btu/(lb degF), t in degF. From 0 degC on, t in degC, without the size.
LINE = (0.388 + 0.00045 * 32.0, 0.5 * 0.00045 * 1.8)
# Liquid water, J/(kg K): between 0 and 126 degC on its boiling line, by IAPWS-IF97.
WATER = 4200.0


def shape(celsius):
    return (LINE[0] + LINE[1] * celsius) * celsius


class Stream:
    """An oil of this size with so many kg of liquid water in it: its heat above 0 degC in J, and the temperature at which it holds so much."""

    def __init__(self, size, water=0.0):
        self.line = size * LINE[0] + WATER * water, size * LINE[1]

    def heat(self, celsius):
        return (self.line[0] + self.line[1] * celsius) * celsius

    def back(self, heat):
        return 2.0 * heat / (self.line[0] + math.sqrt(self.line[0] ** 2 + 4.0 * self.line[1] * heat))


def needs(hot, cold, enters, comes, heat, pieces=300):
    """The transfer units that it takes to pass this heat, on the side whose temperature changes more. Streams, temperatures in degC, J."""
    top, low = hot.heat(enters) - heat, cold.heat(comes)
    left, warm = hot.back(top), cold.back(low + heat)
    if left <= comes or warm >= enters:
        return math.inf
    middles = ((i + 0.5) / pieces * heat for i in range(pieces))
    inverse = math.fsum(1.0 / (hot.back(top + q) - cold.back(low + q)) for q in middles) / pieces
    return inverse * max(enters - left, warm - comes)


def passes(hot, cold, enters, comes, units):
    low, high = 0.0, min(one.heat(enters) - one.heat(comes) for one in (hot, cold))
    for _ in range(60):
        middle = 0.5 * (low + high)
        low, high = (middle, high) if needs(hot, cold, enters, comes, middle) < units else (low, middle)
    return 0.5 * (low + high)


def desalter(size, water, comes, wash, tap, stays, units):
    """Crude that comes with `water` kg meets `wash` kg more, which the brine has warmed. Returns the crude behind it, the wash before it, and the brine
    behind the exchanger, in degC."""
    wet, both, valve, brine = Stream(size, water), Stream(size, water + wash), Stream(0.0, wash), Stream(0.0, water + wash - stays)
    mixed = comes
    for _ in range(30):
        given = passes(brine, valve, mixed, tap, units)
        warmed = valve.back(valve.heat(tap) + given)
        before, mixed = mixed, both.back(wet.heat(comes) + valve.heat(warmed))
        if abs(mixed - before) < 1e-9:
            break
    return mixed, warmed, brine.back(brine.heat(mixed) - given)


def day(path):
    wanted = ("temperature", "heat_content", "water")
    inside, hours = {}, collections.defaultdict(dict)
    with open(path, encoding="utf-8") as file:
        for line in file:
            cells = line.rstrip("\n").split("\t")
            if cells[0] == "# inside":
                inside[cells[1]] = cells[2:4]
            elif cells[2:3] and cells[2] in wanted and cells[1] in inside and cells[3]:
                hours[int(cells[0])][cells[1], cells[2]] = float(cells[3])
    units = second_law()
    into = lambda place: sorted((name for name, ends in inside.items() if ends[1] == place), key=lambda name: not name.startswith("PREHEAT/"))
    out = lambda place: sorted((name for name, ends in inside.items() if ends[0] == place), key=lambda name: not name.startswith("PREHEAT/"))
    count = sum(1 for place in {ends[1] for ends in inside.values()} if place.startswith("PREHEAT/exchanger."))
    compared, worst, last = 0, (0.0, ""), []
    for time, state in sorted(hours.items()):
        celsius = lambda name: state[name, "temperature"] - 273.15
        water = lambda name: state[name, "water"]

        def told(pairs):
            nonlocal compared, worst
            for name, found in pairs:
                gap = abs(found - celsius(name))
                gap = gap if gap == gap else float("inf")
                compared += 1
                worst = max(worst, (gap, f"{name} in hour {time // 3600}"))

        outdoors, tap = celsius("PREHEAT/crude"), celsius("DESALTER/wash.1")
        size = state["PREHEAT/crude", "heat_content"] - Stream(0.0, water("PREHEAT/crude")).heat(outdoors)
        size /= shape(outdoors)
        wash = [water(f"DESALTER/wash.{i}") for i in (1, 2)]
        crude = Stream(size, water("PREHEAT/crude") + wash[0])
        warm = crude.back(Stream(size, water("PREHEAT/crude")).heat(outdoors) + Stream(0.0, wash[0]).heat(tap))
        told([("PREHEAT/crude.mixed", warm)])
        for i in range(1, count + 1):
            place = f"PREHEAT/exchanger.{i}"
            (comes, hot), (behind, cooled) = into(place), out(place)
            if comes == "PREHEAT/crude.desalted":
                stays = water(comes)
                warm, *others = desalter(size, water("PREHEAT/crude") + wash[0], warm, wash[1], tap, stays, units)
                told(zip((comes, "DESALTER/wash.warm", "DESALTER/brine.cooled"), (warm, *others)))
                crude = Stream(size, stays)
            oil = Stream(state[hot, "heat_content"] / shape(celsius(hot)))
            heat = passes(oil, crude, celsius(hot), warm, units)
            if hot.endswith(".hot"):
                # A pumparound. What it may give is the heat between its draw and its return.
                returns = hot.removesuffix(".hot") + ".cold"
                heat = min(heat, state[hot, "heat_content"] - state[returns, "heat_content"])
            warm = crude.back(crude.heat(warm) + heat)
            told([(behind, warm), (cooled, oil.back(oil.heat(celsius(hot)) - heat))])
        last.append(warm)
    good = bool(count) and compared == (2 * count + 4) * len(hours) and worst[0] <= ALLOWED_K
    print(f"{count} exchangers, {len(hours)} hours, {compared} temperatures, largest gap {worst[0]:.1e} K at {worst[1]}, {ALLOWED_K} allowed; "
          f"the heater's inlet {min(last):.2f} to {max(last):.2f} degC")
    return good


def main():
    how, *names = sys.argv[1:] or [""]
    if how == "--write" and not names:
        rows = [f"{case}\t{quantity}\t{value:.9f}" for case, quantity, value in table()]
        PATH.write_text("\n".join(["case\tquantity\tvalue", *rows]) + "\n", encoding="utf-8")
        print(f"{len(rows)} numbers")
    elif how == "--check" and len(names) < 2:
        sys.exit(0 if check(Path(*names) if names else PATH) else 1)
    elif how == "--day" and len(names) == 1:
        sys.exit(0 if day(names[0]) else 1)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
