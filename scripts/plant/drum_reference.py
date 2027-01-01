"""A boiler's pressure over time, calculated without FORL, and judged by the records of a 160 MW oil-fired power station (RC-33.86).

    drum_reference.py --check [--table FILE] [--forecast FILE]
                                 calculates the six runs again from tests/fixtures/plant/drum_levels.tsv, compares with drum_reference.tsv, and judges the
                                 excerpt drum_forecast.tsv
    drum_reference.py --write    writes drum_reference.tsv
    drum_reference.py --trip FILE          calculates the output of examples/boiler_trip.rs again
    drum_reference.py --shed FILE          calculates the runs of `forl refinery trip --json` again
    drum_reference.py --settings INPUTS    prints what examples/boiler_runs.rs reads, from the whole records (they are not in the repository)
    drum_reference.py --runs FORECAST TOLD compares the output of examples/boiler_runs.rs with the whole stamped forecast

The records are figures in Bell and Åström, TFRT-3192, Lund 1987. The report may be downloaded for private study and not passed on. So the repository holds
255 levels of the moved flows in place of 4,200 samples, and each tenth value of the pressure:
  drum_levels.tsv    run, input, second, value: a value holds until the next one. Fuel and feed water in kg/s; the valve's opening over its mean
  drum_forecast.tsv  run, second, the pressure as read (kg/cm2, empty where the figures give no clear value), the steam of the fuel runs (kg/s), and
                     FORL's forecast from all samples, stamped before the pressure of any run but feed-low was read

The law: a fixed volume holds M kilograms and U joules, dM/dt = feed - steam, dU/dt = heat + feed * h(feed) - steam * h(dry steam), and water, steam and steel
stand at the one boiling temperature that fits both. Steam leaves in proportion to the pressure and to the valve's opening. Heat goes with the fuel. The plant
stood still at the mean flows of each run. Saturated water: IAPWS SR1-86(1992), typed here a second time.
"""
import argparse
import bisect
import csv
import functools
import hashlib
import json
import math
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from gaps import greatest

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
TECHNICAL = 98_066.5  # Pa in 1 kg/cm2
SAMPLES, SAMPLE_S, PARTS = 300, 10.0, 2
SET_ON = "feed-low"
# The one number that was set on this plant: the temperature with which feed water seems to enter, K. Set on the run feed-low.
FEED_K = 513.918803
FUEL, FEED, VALVE = ("fuel-low", "fuel-high"), ("feed-high",), ("valve-low", "valve-high")
# As the rule set them: miss in 100 of the plant's movement in the fuel, feed water and valve runs; the miss of judgment 3; how much nearer than a guess;
# the size; the power of the pressure.
MOST = {"fuel": 25.0, "feed": 60.0, "valve": 35.0}
MOST_AT_ALL, NEARER, SIZE, POWER = 50.0, 5.0, (0.8, 1.25), (0.8, 1.2)
# How far this script and FORL may differ, relatively; and how far a forecast from the levels may miss that from all samples, in 100 of the run's movement.
SAME, THIN = 1e-6, 4.0
STAMPED = "b1e36a4d5e8aa6a3817ea35b74a6a3f0ff45e011bfcacf852f111e5e7330f41b"

TC, PC, RC = 647.096, 22.064e6, 322.0
A = ((-7.85951783, 1), (1.84408259, 1.5), (-11.7866497, 3), (22.6807411, 3.5), (-15.9618719, 4), (1.80122502, 7.5))
DENSE = ((1.99274064, 1), (1.09965342, 2), (-0.510839303, 5), (-1.75493479, 16), (-45.5170352, 43), (-6.74694450e5, 110))
THIN_STEAM = ((-2.03150240, 2), (-2.68302940, 4), (-5.38626492, 8), (-17.2991605, 18), (-44.7586581, 37), (-63.9201063, 71))


def saturated(t):
    """Pa, kg/m3 of water and of steam, J/kg of water and of steam at a boiling temperature (K)."""
    y = t / TC
    x = 1 - y
    p = PC * math.exp(sum(c * x**n for c, n in A) / y)
    slope = -p / t * (math.log(p / PC) + sum(c * n * x ** (n - 1) for c, n in A))
    water = RC * (1 + sum(c * x ** (n / 3) for c, n in DENSE))
    steam = RC * math.exp(sum(c * x ** (n / 6) for c, n in THIN_STEAM))
    alpha = 1000 * (-1135.905627715 - 5.65134998e-8 * y**-19 + 2690.66631 * y + 127.287297 * y**4.5 - 135.003439 * y**5 + 0.981825814 * y**54.5)
    return p, water, steam, alpha + t / water * slope, alpha + t / steam * slope


def boiling(pascal):
    low, high = 300.0, 646.0
    for _ in range(80):
        middle = (low + high) / 2
        low, high = (middle, high) if saturated(middle)[0] < pascal else (low, middle)
    return (low + high) / 2


class Boiler:
    def __init__(self, volume_m3, steel_j_k):
        self.volume, self.steel = volume_m3, steel_j_k

    def filled(self, pascal, water_kg):
        t = boiling(pascal)
        _, liquid, vapor, _, _ = saturated(t)
        kg = water_kg + vapor * (self.volume - water_kg / liquid)
        return kg, self.holds(t, kg)[0], t

    def holds(self, t, kg):
        """Joules held at a boiling temperature with so many kg of water and steam; then pressure, heat of dry steam, m3 of water."""
        p, liquid, vapor, h_liquid, h_vapor = saturated(t)
        water = (kg - vapor * self.volume) / (liquid - vapor)
        return liquid * water * h_liquid + vapor * (self.volume - water) * h_vapor - p * self.volume + self.steel * t, p, h_vapor, water

    def stands(self, kg, joules, near):
        """The boiling temperature at which kg and joules fit."""
        t = near
        gap = self.holds(t, kg)[0] - joules
        slope = (self.holds(t + 0.01, kg)[0] - self.holds(t, kg)[0]) / 0.01
        for _ in range(40):
            if abs(gap) < 1e-3:
                return t
            t -= gap / slope
            gap = self.holds(t, kg)[0] - joules
        raise ArithmeticError(f"no temperature fits {kg} kg and {joules} J")

    def after(self, kg, joules, t, seconds, flows):
        """One step by its middle. `flows(pascal)` = watt, kg/s and J/kg of the feed water, kg/s of steam. Returns kg, joules, temperature, Pa in the middle."""
        def moved(at, dt):
            _, p, h, _ = self.holds(*at)
            watt, feed, h_feed, steam = flows(p)
            return kg + dt * (feed - steam), joules + dt * (watt + feed * h_feed - steam * h), p
        half_kg, half_joules, _ = moved((t, kg), seconds / 2)
        half = self.stands(half_kg, half_joules, t)
        end_kg, end_joules, p = moved((half, half_kg), seconds)
        return end_kg, end_joules, self.stands(end_kg, end_joules, half), p


def number(text):
    """A finite number, or None for an empty cell."""
    if text == "":
        return None
    value = float(text)
    if not math.isfinite(value):
        raise ValueError(f"{text} is no number")
    return value


def rows(path, columns):
    with open(path, encoding="utf-8", newline="") as text:
        found = list(csv.DictReader(text, delimiter="\t"))
    if not found or list(found[0]) != columns:
        raise ValueError(f"{path}: not the columns {columns}")
    return found


def printed():
    """The sizes and starting pressures as the reports print them."""
    found = {}
    for row in csv.DictReader(open(PLANT / "figures.tsv", encoding="utf-8", newline=""), delimiter="\t", quoting=csv.QUOTE_NONE):
        if row["case"].startswith("boiler/oresund"):
            found[row["case"].removeprefix("boiler/oresund").removeprefix("-"), row["quantity"]] = number(row["printed"].replace(",", ""))
    return found


def settings():
    """run -> (fuel, feed water, opening), 300 values each, from the levels."""
    steps = {}
    for row in rows(PLANT / "drum_levels.tsv", ["run", "input", "second", "value"]):
        steps.setdefault(row["run"], {}).setdefault(row["input"], []).append((int(row["second"]), number(row["value"])))
    runs = {}
    for name, inputs in steps.items():
        whole = {}
        for what, levels in inputs.items():
            starts = [at for at, _ in levels]
            if starts[0] != 0 or starts != sorted(set(starts)) or starts[-1] >= SAMPLES * SAMPLE_S or None in [v for _, v in levels]:
                raise ValueError(f"{name}, {what}: the levels do not follow one another")
            ends = starts[1:] + [int(SAMPLES * SAMPLE_S)]
            whole[what] = [v for (at, v), end in zip(levels, ends) for _ in range(round((end - at) / SAMPLE_S))]
        runs[name] = (whole["fuel"], whole["feed_water"], whole.get("opening", [1.0] * SAMPLES))
    return runs


def mean(values):
    return sum(values) / len(values)


def foretell(name, inputs, sizes, steel=True):
    """[(Pa in the middle of a sample, kg/s of steam, m3 of water at its end)]."""
    fuel, feed, opening = inputs
    volume = sum(sizes["", f"volume_{part}"] for part in ("drum", "risers", "downcomers"))
    boiler = Boiler(volume, sizes["", "steel"] * sizes["", "steel_heat_capacity"] if steel else 0.0)
    start = sizes[name, "starting_pressure"] * TECHNICAL
    kg, joules, t = boiler.filled(start, sizes["", "water"])
    h_feed, burnt, fed, opened = saturated(FEED_K)[3], mean(fuel), mean(feed), mean(opening)
    watt = fed * (saturated(t)[4] - h_feed)
    told = []
    for f, w, o in zip(fuel, feed, opening):
        through = lambda pascal: o / opened * fed * pascal / start
        seen = []
        for _ in range(PARTS):
            kg, joules, t, p = boiler.after(kg, joules, t, SAMPLE_S / PARTS, lambda pascal: (watt * f / burnt, w, h_feed, through(pascal)))
            seen.append(p)
        told.append((mean(seen), through(mean(seen)), boiler.holds(t, kg)[3]))
    return told


def at_once(name, inputs, sizes):
    """The guess without storage: what the heat boils off leaves at once, and the pressure is the one that drives it through the valve."""
    fuel, feed, opening = inputs
    start = sizes[name, "starting_pressure"] * TECHNICAL
    _, _, _, h_liquid, h_vapor = saturated(boiling(start))
    h_feed, burnt, fed, opened = saturated(FEED_K)[3], mean(fuel), mean(feed), mean(opening)
    made = [(fed * (h_vapor - h_feed) * f / burnt - w * (h_liquid - h_feed)) / (h_vapor - h_liquid) for f, w in zip(fuel, feed)]
    return [start * m / fed * opened / o for m, o in zip(made, opening)]


def about(pairs):
    a, b = mean([x for x, _ in pairs]), mean([y for _, y in pairs])
    return [(x - a, y - b) for x, y in pairs]


def compare(told, seen):
    """Miss in 100 of the plant's movement, both about their means; the movement; and how large the forecast is beside the record."""
    pairs = about([(x, y) for x, y in zip(told, seen) if y is not None])
    own = sum(y * y for _, y in pairs)
    return 100 * math.sqrt(sum((x - y) ** 2 for x, y in pairs) / own), math.sqrt(own / len(pairs)), sum(x * y for x, y in pairs) / own


def power(pairs):
    pairs = about([(math.log(p), math.log(s)) for p, s in pairs if p is not None and s is not None])
    return sum(x * y for x, y in pairs) / sum(x * x for x, _ in pairs)


def excerpt(path):
    found = {}
    for row in rows(path, ["run", "second", "pressure_kg_cm2", "steam_kg_s", "foretold_kg_cm2"]):
        found.setdefault(row["run"], []).append((int(row["second"]), *(number(row[c]) for c in ("pressure_kg_cm2", "steam_kg_s", "foretold_kg_cm2"))))
    for name, lines in found.items():
        if [line[0] for line in lines] != list(range(0, 3000, 100)) or any(line[3] is None for line in lines):
            raise ValueError(f"{name}: not each tenth sample")
    return found


def judge(seen, runs, sizes):
    """The rule's judgments 1 to 6 over each tenth sample. The shift in time (2) and the unclear samples (5) need the whole record."""
    facts = {}
    for name in FUEL + FEED + VALVE:
        record = [p for _, p, _, _ in seen[name]]
        thin = lambda pascal: [p / TECHNICAL for p in pascal[::10]]
        miss, own, size = compare([told for *_, told in seen[name]], record)
        rivals = {"stays": 100.0, "at once": compare(thin(at_once(name, runs[name], sizes)), record)[0],
                  "without steel": compare(thin([p for p, _, _ in foretell(name, runs[name], sizes, steel=False)]), record)[0]}
        facts[name] = (miss, own, size, rivals)
    laws = {name: power([(p, s) for _, p, s, _ in seen[name]]) for name in FUEL}
    misses = lambda names: ", ".join(f"{name} {facts[name][0]:.1f} in 100 of {facts[name][1]:.2f} kg/cm2" for name in names)
    under = lambda names, most: all(facts[name][0] <= most for name in names)
    yield 1, under(FUEL, MOST["fuel"]), f"{misses(FUEL)} ({MOST['fuel']:.0f})"
    yield 2, all(SIZE[0] <= facts[n][2] <= SIZE[1] for n in FUEL), ", ".join(f"{n} {facts[n][2]:.3f} times as large" for n in FUEL) + " (0.8 to 1.25)"
    yield 3, under(FUEL, MOST_AT_ALL) and all(facts[n][0] + NEARER <= r for n in FUEL for r in facts[n][3].values()), "; ".join(
        f"{n} against " + ", ".join(f"{rival} {r:.1f}" for rival, r in facts[n][3].items()) for n in FUEL)
    yield 4, under(FEED, MOST["feed"]), f"{misses(FEED)} ({MOST['feed']:.0f})"
    yield 5, under(VALVE, MOST["valve"]), f"{misses(VALVE)} ({MOST['valve']:.0f})"
    yield 6, all(POWER[0] <= n <= POWER[1] for n in laws.values()), "steam goes with the pressure to the power " + ", ".join(f"{n:.3f} in {name}" for name, n in laws.items()) + " (0.8 to 1.2)"


def table(runs, sizes):
    lines = ["run\tsecond\tpressure_pa\tsteam_kg_s\twater_m3"]
    for name, inputs in runs.items():
        told = foretell(name, inputs, sizes)
        lines += [f"{name}\t{10 * i}\t" + "\t".join(repr(v) for v in told[i]) for i in range(9, SAMPLES, 10)]
    return lines


def apart(lines, others):
    """The greatest relative gap between two tables whose first two cells name the row."""
    if [line.split("\t")[:2] for line in lines] != [line.split("\t")[:2] for line in others]:
        return math.inf
    return greatest(abs(float(a) / float(b) - 1) for x, y in zip(lines[1:], others[1:]) for a, b in zip(x.split("\t")[2:], y.split("\t")[2:], strict=True))


def check(options):
    runs, sizes = settings(), printed()
    gap = apart(table(runs, sizes), Path(options.table).read_text(encoding="utf-8").splitlines())
    seen = excerpt(options.forecast)
    thin = {}
    for name, inputs in runs.items():
        stamped = [told for *_, told in seen[name]]
        thin[name] = compare([p / TECHNICAL for p, _, _ in foretell(name, inputs, sizes)[::10]], stamped)[0]
    print("from the levels, miss of the stamped forecast in 100 of its movement:", ", ".join(f"{name} {miss:.1f}" for name, miss in thin.items()))
    for n, holds, words in judge(seen, runs, sizes):
        print(f"short {n} {'holds' if holds else 'fails'} {words}")
    miss, own, _ = compare([told for *_, told in seen[SET_ON]], [p for _, p, _, _ in seen[SET_ON]])
    print(f"given up to set one number: {SET_ON} misses {miss:.1f} in 100 of {own:.2f} kg/cm2")
    print(f"{sum(map(len, seen.values()))} samples of {len(runs)} runs; largest difference from the table {gap:.1e}")
    return int(not (gap <= SAME and greatest(thin.values()) <= THIN))


def whole_settings(path):
    """The settings of the six runs from the whole records, in the form that examples/boiler_runs.rs reads."""
    sizes, records = printed(), {}
    for row in rows(path, ["run", "second", "fuel", "feed", "steam"]):
        records.setdefault(row["run"], []).append([number(row[c]) for c in ("fuel", "feed", "steam")])
    volume = sum(sizes["", f"volume_{part}"] for part in ("drum", "risers", "downcomers"))
    print("run\tstart_pa\tvolume_m3\tsteel_j_k\twater_kg\tfeed_k\tseconds\tfuel\tfeed_kg_s\topening")
    for name, samples in records.items():
        opening = valve([s for *_, s in samples]) if name.startswith("valve") else [1.0] * len(samples)
        fixed = (sizes[name, "starting_pressure"] * TECHNICAL, volume, sizes["", "steel"] * sizes["", "steel_heat_capacity"], sizes["", "water"], FEED_K, SAMPLE_S)
        for (fuel, feed, _), o in zip(samples, opening):
            print(name, *(repr(float(v)) for v in (*fixed, fuel, feed, o)), sep="\t")


def valve(steam):
    """The valve's opening over its mean, from the jumps of the steam flow, during which the pressure stands still."""
    order = sorted(steam)
    middle = (order[int(0.05 * len(order))] + order[int(0.95 * len(order)) - 1]) / 2
    below, above = sorted(s for s in steam if s < middle), sorted(s for s in steam if s > middle)
    low, high = below[len(below) // 2], above[len(above) // 2]
    middle = (low + high) / 2
    up = [s > middle for s in steam]
    ratios = []
    for j in range(4, len(steam) - 6):
        # A jump with a rest of four values before and after it. The two values beside it are left out: the valve travels in them.
        if up[j] != up[j + 1] and len(set(up[j - 3:j + 1])) == 1 and len(set(up[j + 1:j + 5])) == 1:
            before, after = sum(steam[j - 2:j]) / 2, sum(steam[j + 2:j + 4]) / 2
            ratios.append(max(before, after) / min(before, after))
    ratios.sort()
    ratio = (ratios[(len(ratios) - 1) // 2] + ratios[len(ratios) // 2]) / 2
    places = []
    for s, u in zip(steam, up):
        share = min(1.0, max(0.0, (s - low) / (high - low)))
        places.append(1 + (ratio - 1) * (share if 0.25 < share < 0.75 else float(u)))
    return [p / mean(places) for p in places]


def whole_runs(forecast, told):
    """The whole stamped forecast against the output of examples/boiler_runs.rs (judgment 7)."""
    text = Path(forecast).read_bytes()
    if hashlib.sha256(text).hexdigest() != STAMPED:
        sys.exit(f"{forecast} is not the stamped forecast")
    stamped = {}
    for line in text.decode().splitlines()[2:]:
        run, second, law, pascal, steam = line.split("\t")
        if law == "forl":
            stamped[run, int(second)] = (float(pascal) * TECHNICAL, float(steam))
    found, amiss = {}, []
    for line in Path(told).read_text(encoding="utf-8").splitlines()[1:]:
        cells = line.split("\t")
        if line.startswith("# "):
            amiss += [float(cell) for cell in cells[2:]]
        else:
            found[cells[0], 10 * int(cells[1])] = (float(cells[2]), float(cells[3]))
    # The stamped forecast has five decimals. Half of the last one is no difference.
    digits = {0: 0.5e-5 * TECHNICAL, 1: 0.5e-5}
    gap = greatest(max(0.0, abs(a - b) - digits[i]) / b for key, pair in stamped.items() for i, (a, b) in enumerate(zip(found.get(key, (math.nan, math.nan)), pair)))
    whole = found.keys() == stamped.keys() and len(amiss) == 12
    print(f"{len(stamped)} samples; largest difference from the stamped forecast, beyond the rounding of its last decimal, {gap:.1e}; the balances miss by {greatest(amiss):.1e}")
    return int(not (whole and gap <= SAME and greatest(amiss) <= 1e-12))


def trip(path):
    """The steam main of examples/boiler_trip.rs a second time: the boilers' fire is out, the others go on, and what is taken goes with the pressure."""
    main_pa, feed_k, step, sizes = 3_951_325.0, 398.45, 2.0, printed()
    text = Path(path).read_text(encoding="utf-8")
    boilers, others = (float(re.search(rf"^# steam of the {who}\t(\S+)\tkg/s$", text, re.M)[1]) for who in ("boilers", "others"))
    colder = float(re.search(r"^# it needs more than\t(\S+)\tPa$", text, re.M)[1])
    said = re.findall(r"^# (\S+) times the borrowed size: a tenth lost\tSome\((\S+)\)\ttoo cold for that reboiler\tSome\((\S+)\)\thalf lost\tSome\((\S+)\)\ts$", text, re.M)
    shown = [[number(cell) for cell in line.split("\t")] for line in text.splitlines() if line[:1].isdigit()]
    if [size for size, *_ in said] != ["0.5", "1", "2"] or [row[0] for row in shown] != [10.0 * i for i in range(181)]:
        print("not the output of boiler_trip")
        return 1
    volume = sum(sizes["", f"volume_{part}"] for part in ("drum", "risers", "downcomers"))
    h_feed, gaps = saturated(feed_k)[3], []
    for column, (size, *times) in enumerate(said, 1):
        share = float(size) * (boilers + others) / sizes["", "steam_at_full_load"]
        vessel = Boiler(share * volume, share * sizes["", "steel"] * sizes["", "steel_heat_capacity"])
        kg, joules, t = vessel.filled(main_pa, share * sizes["", "water"])
        watt = others * (saturated(t)[4] - h_feed)
        pascal = [main_pa]
        for _ in range(900):
            def flows(p):
                steam = (boilers + others) * p / main_pa
                return watt, steam, h_feed, steam
            kg, joules, t, _ = vessel.after(kg, joules, t, step, flows)
            pascal.append(vessel.holds(t, kg)[1])
        gaps += [abs(row[column] / pascal[5 * i] - 1) for i, row in enumerate(shown)]
        for limit, time in zip((0.9 * main_pa, colder, 0.5 * main_pa), times):
            i = next(i for i, p in enumerate(pascal[1:]) if p <= limit)
            gaps.append(abs(step * (i + (pascal[i] - limit) / (pascal[i] - pascal[i + 1])) / float(time) - 1))
    print(f"{len(gaps)} numbers of the refinery's steam main; largest difference {greatest(gaps):.1e}")
    return int(not greatest(gaps) <= SAME)


def shed(path):
    """The runs of `forl refinery trip --json` a second time, from the steam of each user and the pressure at which it stops."""
    main_pa, feed_k, seconds, sizes = 3_951_325.0, 398.45, 1_800, printed()
    told = json.loads(Path(path).read_text(encoding="utf-8"))
    users, others = told["users"], told["others_kg_s"]
    made = told["boilers_kg_s"] + others
    gaps = [abs(sum(user["kg_s"] for user in users) / made - 1)]
    share = told["size"] / 1000 * made / sizes["", "steam_at_full_load"]
    volume = sum(sizes["", f"volume_{part}"] for part in ("drum", "risers", "downcomers"))
    vessel = Boiler(share * volume, share * sizes["", "steel"] * sizes["", "steel_heat_capacity"])
    full, h_feed = vessel.filled(main_pa, share * sizes["", "water"]), saturated(feed_k)[3]
    watt = others * (saturated(full[2])[4] - h_feed)

    def falls(stay, after):
        (kg, joules, t), pascal = full, [main_pa]
        for second in range(seconds):
            asked = made if second < after else stay

            def flows(p):
                steam = asked * p / main_pa
                return watt, steam, h_feed, steam
            kg, joules, t, _ = vessel.after(kg, joules, t, 1.0, flows)
            pascal.append(vessel.holds(t, kg)[1])
            if pascal[-1] > main_pa:
                (kg, joules, t), pascal[-1] = full, main_pa
        return pascal

    def until(pascal, limit):
        i = next((i for i, p in enumerate(pascal[1:]) if p <= limit), None)
        return None if i is None else i + (pascal[i] - limit) / (pascal[i] - pascal[i + 1])

    same, nobody = len(told["runs"]) == 5, falls(made, 0)
    for groups, run in enumerate(told["runs"]):
        stays = [user for user in users if user["gives_up"] is None or user["gives_up"] > groups]
        stay = sum(user["kg_s"] for user in stays)
        pascal = falls(stay, told["after_s"])
        stops = [(second, user["name"]) for user in stays if (second := until(pascal, user["stops_bar"] * 1e5)) is not None]
        first = min(stops, default=None)
        needs = max(user["stops_bar"] for user in stays) * 1e5
        late = until(nobody, needs)

        @functools.cache
        def low(after):
            return min(falls(stay, after))
        enough = late is None or low(0) > needs
        if enough and late is not None and low(math.floor(late)) <= needs:
            # Below the limit in the end, but not within the run if they act soon.
            too_late = bisect.bisect_left(range(math.floor(late)), True, key=lambda after: low(after) <= needs)
            above, below = low(too_late - 1) - needs, needs - low(too_late)
            late = too_late - 1 + above / (above + below)
        same &= run["groups"] == groups and (run["stops_first"] or {}).get("name") == (first or (None, None))[1] and run["enough"] == enough
        pairs = [(run["stay_kg_s"], stay), (run["lowest_bar"], min(pascal) / 1e5), (run["last_bar"], pascal[-1] / 1e5)]
        if first and run["stops_first"]:
            pairs.append((run["stops_first"]["second"], first[0]))
        if enough and late is not None:
            same &= run["until_second"] is not None
            pairs.append((run["until_second"] or 0.0, late))
        gaps += [abs(there / here - 1) for there, here in pairs]
    print(f"{len(gaps)} numbers of the refinery without its boilers' fire; largest difference {greatest(gaps):.1e}; who stops and what is enough: {'the same' if same else 'NOT the same'}")
    return int(not (same and greatest(gaps) <= SAME))


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    what = parser.add_mutually_exclusive_group(required=True)
    what.add_argument("--check", action="store_true")
    what.add_argument("--write", action="store_true")
    what.add_argument("--trip", metavar="FILE")
    what.add_argument("--shed", metavar="FILE")
    what.add_argument("--settings", metavar="INPUTS")
    what.add_argument("--runs", nargs=2, metavar=("FORECAST", "TOLD"))
    parser.add_argument("--table", default=PLANT / "drum_reference.tsv")
    parser.add_argument("--forecast", default=PLANT / "drum_forecast.tsv")
    options = parser.parse_args()
    if options.write:
        (PLANT / "drum_reference.tsv").write_text("\n".join(table(settings(), printed())) + "\n", encoding="utf-8")
        return 0
    if options.settings:
        whole_settings(options.settings)
        return 0
    if options.shed:
        return shed(options.shed)
    return check(options) if options.check else trip(options.trip) if options.trip else whole_runs(*options.runs)


if __name__ == "__main__":
    sys.exit(main())
