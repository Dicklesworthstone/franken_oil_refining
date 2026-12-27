"""Where the water stands in a boiler's drum over time, calculated without FORL, and held against the records of a 160 MW power station (RC-33.88).

    drum_level_reference.py --check [--table FILE] [--forecast FILE]
                                     calculates the six runs again from drum_levels.tsv, compares with drum_level_reference.tsv, and judges the excerpt
                                     drum_level_forecast.tsv
    drum_level_reference.py --write  writes drum_level_reference.tsv
    drum_level_reference.py --settings   prints what examples/drum_runs.rs reads, from the same levels of the flows
    drum_level_reference.py --runs TOLD  compares the output of examples/drum_runs.rs with this calculation, sample by sample
    drum_level_reference.py --trip FILE  calculates the drum in the output of examples/boiler_trip.rs again

Two laws stand beside the record:
  1  The one that was foretold (column foretold_mm). It let the steam rise through the drum as bubbles do through a wide pool, by a correlation of Kataoka and
     Ishii (Argonne, 1986). It was stamped before the level of any judged run was read, and it FAILED all five judgments. It is not in FORL.
  2  The one in FORL (forl_thermo_bridge::drum): Åström and Bell, Drum-Boiler Dynamics, TFRT-7577, Lund 1998, equations 14 to 22. Its authors had these
     records before them when they chose the form of equation 19. So its misses are told here and prove no forecast.
What is known of the records and of their rights stands in drum_reference.py. Tables:
  drum_level_forecast.tsv    run, second, the level as read (mm, empty where the figures show no clear value), and beside it, stamped: what was foretold, and
                             three guesses: the balance of the water alone, water that also swells as it warms, and the same behind a slow gauge
  drum_level_reference.tsv   run, sample, and what drum_runs prints: the mean level and what the water's weight alone would make of it (mm above the start),
                             the pressure at the end (Pa), the steam's share of the tubes and of the drum's pool

This calculation takes the water's volume, its temperature, the steam's share by weight at the head of the tubes and the steam under the surface as its four
unknowns, as the report's program does. FORL takes weight, heat, the mean share of steam in the tubes and the weight of the steam under the surface.
"""
import argparse
import csv
import math
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import drum_reference as pressure
from drum_reference import FEED_K, PLANT, SAMPLE_S, SAMPLES, TECHNICAL, mean, number, printed, rows, saturated, settings
from gaps import greatest

STEPS = 20  # in a sample
FUEL, VALVE, GIVEN_UP = ("fuel-low", "fuel-high"), ("valve-low", "valve-high"), "feed-low"
GUESSES = {"balance": "balance_mm", "warm water": "warm_mm", "warm water, slow gauge": "warm_gauge_mm"}
# As the rule set them, in 100 of the plant's own movement: the miss in the fuel and the valve runs, and how much nearer than each guess. The size.
MOST_FUEL, MOST_VALVE, NEARER, SIZE = 35.0, 40.0, 5.0, (0.75, 1.33)
# How far this calculation and FORL may differ: the levels in mm, and the rest relatively. Their unknowns differ, so each leaves another error in a step.
SAME_MM, SAME = 0.01, 5e-5
# When a fire goes out at once, the level moves by 200 mm within seconds, and the error of a step is larger.
SAME_TRIP_MM = 0.2
COLUMNS = ["run", "sample", "level_mm", "water_alone_mm", "pressure_pa", "tubes", "pool"]


class Drum:
    def __init__(self, times=1.0):
        """The power station's boiler, or one that is so many times as large in everything."""
        sizes = printed()
        of = lambda quantity: sizes["", quantity] * (1.0 if quantity in ("steel_heat_capacity", "surge_through_the_surface") else times)
        self.drum, self.tubes, self.down = of("volume_drum"), of("volume_risers"), of("volume_downcomers")
        self.surface, self.round = of("surface_drum"), of("circulation")
        heat = of("steel_heat_capacity")
        self.steel, self.tube_steel, self.drum_steel = heat * of("steel"), heat * of("steel_risers"), heat * of("steel_drum")
        self.rest, self.surge = of("steam_in_the_drum_without_cold"), of("surge_through_the_surface")
        self.starts = {run: value * TECHNICAL for (run, quantity), value in sizes.items() if quantity == "starting_pressure"}

    def settings(self):
        """What examples/drum_runs.rs reads of the boiler, without the start."""
        return (self.drum, self.tubes, self.down, self.surface, self.tube_steel, self.drum_steel, self.steel - self.tube_steel - self.drum_steel, self.round, self.rest, self.surge)

    @staticmethod
    def share(x, liquid, vapor):
        """The mean share of the tubes' volume that is steam, when a kilogram at their head holds x kilograms of it and it is made evenly from the foot."""
        z = x * (liquid - vapor) / vapor
        return liquid / (liquid - vapor) * (1 - math.log1p(z) / z)

    def goes(self, share, liquid, vapor):
        return math.sqrt(self.round * (liquid - vapor) * self.tubes * share)

    def slopes(self, state, watt, feed, h_feed, steam):
        """By how much the four unknowns grow in a second: the report's four balances, solved for the slopes."""
        water, t, x, bubbles = state
        d = 0.02
        a, b, c = saturated(t - d), saturated(t), saturated(t + d)
        pascal, liquid, vapor, h_liquid, h_vapor = b
        by_pascal = [(high - low) / (c[0] - a[0]) for low, high in zip(a, c)]
        _, d_liquid, d_vapor, dh_liquid, dh_vapor = by_pascal
        kelvin = 2 * d / (c[0] - a[0])
        latent = h_vapor - h_liquid
        share, hair, push = self.share(x, liquid, vapor), 1e-6, 1e3
        share_x = (self.share(x + hair, liquid, vapor) - self.share(x - hair, liquid, vapor)) / (2 * hair)
        share_p = (self.share(x, liquid + push * d_liquid, vapor + push * d_vapor) - self.share(x, liquid - push * d_liquid, vapor - push * d_vapor)) / (2 * push)
        whole = self.drum + self.tubes + self.down
        void, pool = whole - water, water - self.down - (1 - share) * self.tubes
        # Weight and heat of the whole give the water's volume and the pressure.
        m_v, m_p = liquid - vapor, void * d_vapor + water * d_liquid
        u_v = h_liquid * liquid - h_vapor * vapor
        u_p = void * (h_vapor * d_vapor + vapor * dh_vapor) + water * (h_liquid * d_liquid + liquid * dh_liquid) - whole + self.steel * kelvin
        m, u = feed - steam, watt + feed * h_feed - steam * h_vapor
        rises = (m_v * u - u_v * m) / (m_v * u_p - u_v * m_p)
        fills = (m - m_p * rises) / m_v
        # Heat and weight of the tubes give the steam at their head.
        lifts = (vapor + (liquid - vapor) * x) * latent * self.tubes
        r_p = ((liquid * dh_liquid - x * latent * d_liquid) * (1 - share) * self.tubes + ((1 - x) * latent * d_vapor + vapor * dh_vapor) * share * self.tubes
               + lifts * share_p - self.tubes + self.tube_steel * kelvin)
        head = (watt - self.goes(share, liquid, vapor) * x * latent - r_p * rises) / (lifts * share_x)
        # The balance of the steam under the surface.
        s_p = (bubbles * d_vapor + (vapor * bubbles * dh_vapor + liquid * pool * dh_liquid - (bubbles + pool) + self.drum_steel * kelvin) / latent
               + (1 + self.surge) * x * self.tubes * ((1 - share) * d_liquid + share * d_vapor + (vapor - liquid) * share_p))
        s_x = (1 + self.surge) * x * self.tubes * (vapor - liquid) * share_x
        condensed = feed * (h_liquid - h_feed) / latent
        grows = (steam * (1 - bubbles / self.rest) - condensed - s_p * rises - s_x * head) / vapor
        return fills, rises * kelvin, head, grows

    def seen(self, state, first_kg):
        """Level and the level of the water alone (mm), pressure, and the shares of steam in the tubes and in the pool."""
        water, t, x, bubbles = state
        pascal, liquid, vapor, _, _ = saturated(t)
        share = self.share(x, liquid, vapor)
        pool = water - self.down - (1 - share) * self.tubes + bubbles
        kg = liquid * water + vapor * (self.drum + self.tubes + self.down - water)
        return 1e3 * (pool - self.drum / 2) / self.surface, 1e3 * (kg - first_kg) / liquid / self.surface, pascal, share, bubbles / pool

    def at_rest(self, start, fed, h_feed):
        """The four unknowns when as much feed water comes as steam leaves and the water stands in the middle; the fire in watts; the kilograms inside."""
        t = pressure.boiling(start)
        _, liquid, vapor, h_liquid, h_vapor = saturated(t)
        watt, latent = fed * (h_vapor - h_feed), h_vapor - h_liquid
        low, high = 1e-4, 0.9
        for _ in range(60):
            x = (low + high) / 2
            low, high = (x, high) if self.goes(self.share(x, liquid, vapor), liquid, vapor) * x * latent < watt else (low, x)
        bubbles = self.rest * (1 - (h_liquid - h_feed) / latent)
        state = (self.drum / 2 - bubbles + self.down + (1 - self.share(x, liquid, vapor)) * self.tubes, t, x, bubbles)
        return state, watt, liquid * state[0] + vapor * (self.drum + self.tubes + self.down - state[0])

    def step(self, state, dt, h_feed, flows):
        """The unknowns after `dt` seconds, by the middle of the step. `flows(pascal)` = watt, feed water and steam in kg/s."""
        def slopes(at):
            watt, feed, steam = flows(saturated(at[1])[0])
            return self.slopes(at, watt, feed, h_feed, steam)
        half = tuple(v + dt / 2 * s for v, s in zip(state, slopes(state)))
        return tuple(v + dt * s for v, s in zip(state, slopes(half)))

    def run(self, start, inputs, steps=STEPS):
        """[(mean level, mean level of the water alone, pressure, share of the tubes, share of the pool)] for each sample."""
        fuel, feed, opening = inputs
        h_feed, burnt, fed, opened = saturated(FEED_K)[3], mean(fuel), mean(feed), mean(opening)
        state, watt, first_kg = self.at_rest(start, fed, h_feed)
        told, dt = [], SAMPLE_S / steps
        for f, w, o in zip(fuel, feed, opening):
            flows = lambda pascal, f=f, w=w, o=o: (watt * f / burnt, w, o / opened * fed * pascal / start)
            level = water = 0.0
            now = self.seen(state, first_kg)
            for _ in range(steps):
                before = now
                state = self.step(state, dt, h_feed, flows)
                now = self.seen(state, first_kg)
                level += (before[0] + now[0]) / 2 / steps
                water += (before[1] + now[1]) / 2 / steps
            told.append((level, water, *now[2:]))
        return told


def whole(runs):
    drum = Drum()
    return {name: drum.run(drum.starts[name], inputs) for name, inputs in runs.items()}


def lines(told, every=1):
    return ["\t".join(COLUMNS)] + [f"{name}\t{i}\t" + "\t".join(repr(v) for v in told[name][i]) for name in told for i in range(0, SAMPLES, every)]


def apart(ours, others):
    """The greatest gap of the levels (mm), and the greatest relative gap of the rest, between two tables with the same rows."""
    cells = [[line.split("\t") for line in some] for some in (ours, others)]
    if [row[:2] for row in cells[0]] != [row[:2] for row in cells[1]] or cells[0][0] != cells[1][0]:
        return math.inf, math.inf
    pairs = [([float(v) for v in a[2:]], [float(v) for v in b[2:]]) for a, b in zip(cells[0][1:], cells[1][1:])]
    return greatest(abs(a[k] - b[k]) for a, b in pairs for k in (0, 1)), greatest(abs(a[k] / b[k] - 1) for a, b in pairs for k in (2, 3, 4))


def same(gaps):
    return gaps[0] <= SAME_MM and gaps[1] <= SAME


def off_line(pairs):
    """[(place, value)] without their best straight line. Two meters that differ by a constant tilt a level by a line."""
    x, y = mean([i for i, _ in pairs]), mean([v for _, v in pairs])
    slope = sum((i - x) * (v - y) for i, v in pairs) / sum((i - x) ** 2 for i, _ in pairs)
    return [v - y - slope * (i - x) for i, v in pairs]


def compare(told, seen):
    """Miss in 100 of the plant's movement, the movement in mm, and how large the forecast is beside the record; over what was read, without lines."""
    at = [i for i, y in enumerate(seen) if y is not None]
    ours, plant = off_line([(i, told[i]) for i in at]), off_line([(i, seen[i]) for i in at])
    own = sum(y * y for y in plant)
    return 100 * math.sqrt(sum((x - y) ** 2 for x, y in zip(ours, plant)) / own), math.sqrt(own / len(at)), sum(x * y for x, y in zip(ours, plant)) / own


def excerpt(path):
    """run -> column -> each tenth sample."""
    names = ["run", "second", "level_mm", "foretold_mm", *GUESSES.values()]
    found = {}
    for row in rows(path, names):
        run = found.setdefault(row["run"], {name: [] for name in names[1:]})
        for name in names[1:]:
            run[name].append(number(row[name]))
    if sorted(found) != sorted((*FUEL, *VALVE, GIVEN_UP)):
        raise ValueError(f"{path}: not the runs whose level was read")
    for name, run in found.items():
        if run["second"] != [100.0 * i for i in range(SAMPLES // 10)] or any(None in run[column] for column in names[3:]) or sum(v is not None for v in run["level_mm"]) < 20:
            raise ValueError(f"{path}, {name}: not each tenth sample")
    return found


def judge(seen):
    """The rule's judgments 1, 2, 3 and 5 of what was foretold, over each tenth sample. The shift in time (2) and the bend (4) need the whole record."""
    facts = {}
    for name in FUEL + VALVE:
        record = seen[name]["level_mm"]
        miss, own, size = compare(seen[name]["foretold_mm"], record)
        facts[name] = miss, own, size, {guess: compare(seen[name][column], record)[0] for guess, column in GUESSES.items()} | {"stays": 100.0}
    misses = lambda names, most: ", ".join(f"{n} {facts[n][0]:.1f} in 100 of {facts[n][1]:.1f} mm" for n in names) + f" ({most:.0f})"
    against = lambda names: "; ".join(f"{n} {facts[n][0]:.1f} against " + ", ".join(f"{guess} {miss:.1f}" for guess, miss in facts[n][3].items()) for n in names)
    nearer = lambda n: all(facts[n][0] + NEARER <= miss for miss in facts[n][3].values())
    yield 1, all(facts[n][0] <= MOST_FUEL for n in FUEL), misses(FUEL, MOST_FUEL)
    yield 2, all(SIZE[0] <= facts[n][2] <= SIZE[1] for n in FUEL), ", ".join(f"{n} {facts[n][2]:.3f} times as large" for n in FUEL) + " (0.75 to 1.33)"
    yield 3, all(map(nearer, FUEL)), against(FUEL)
    yield 5, all(facts[n][0] <= MOST_VALVE and nearer(n) for n in VALVE), misses(VALVE, MOST_VALVE) + "; " + against(VALVE)


def check(options):
    told, seen = whole(settings()), excerpt(options.forecast)
    gaps = apart(lines(told, 10), Path(options.table).read_text(encoding="utf-8").splitlines())
    for n, holds, words in judge(seen):
        print(f"short {n} {'holds' if holds else 'fails'} {words}")
    laws = {name: compare([level for level, *_ in told[name][::10]], seen[name]["level_mm"])[:2] for name in seen}
    print("told, no forecast: the law in FORL misses " + ", ".join(f"{name} {miss:.1f} in 100 of {own:.1f} mm" for name, (miss, own) in laws.items()))
    miss, own, _ = compare(seen[GIVEN_UP]["foretold_mm"], seen[GIVEN_UP]["level_mm"])
    print(f"given up before the forecast: {GIVEN_UP} was missed by {miss:.1f} in 100 of {own:.1f} mm")
    print(f"{(len(lines(told, 10)) - 1)} rows of {len(told)} runs; largest difference from the table {gaps[0]:.1e} mm, {gaps[1]:.1e} of the rest")
    return int(not same(gaps))


def print_settings():
    drum = Drum()
    print("run start_pa drum_m3 risers_m3 downcomers_m3 surface_m2 riser_steel_j_k drum_steel_j_k other_steel_j_k round_kg_s2 rest_m3 surge feed_k seconds parts fuel feed "
          "opening".replace(" ", "\t"))
    for name, inputs in settings().items():
        for flows in zip(*inputs):
            print(name, *(repr(float(v)) for v in (drum.starts[name], *drum.settings(), FEED_K, SAMPLE_S, STEPS, *flows)), sep="\t")
    return 0


def compare_runs(path):
    found = Path(path).read_text(encoding="utf-8").splitlines()
    gaps = apart(lines(whole(settings())), found)
    print(f"{len(found) - 1} samples; largest difference {gaps[0]:.1e} mm, {gaps[1]:.1e} of the rest")
    return int(not same(gaps))


def trip(path):
    """A boiler of the refinery on its own, whose fire goes out or falls to a half, a second time. Its valve stands still, and feed water follows the steam."""
    main_pa, h_feed, dt = 3_951_325.0, saturated(398.45)[3], 0.25
    text = Path(path).read_text(encoding="utf-8")
    boilers = float(re.search(r"^# steam of the boilers\t(\S+)\tkg/s$", text, re.M)[1])
    shown = [[number(cell) for cell in line.split("\t")[1:]] for line in text.splitlines() if line.startswith("drum\t")]
    if [row[0] for row in shown] != [5.0 * i for i in range(61)] or any(len(row) != 7 for row in shown):
        print("not the drum of boiler_trip")
        return 1
    drum, levels, pressures = Drum(boilers / printed()["", "steam_at_full_load"]), [], []
    for k, left in enumerate((0.0, 0.5)):
        state, watt, first_kg = drum.at_rest(main_pa, boilers, h_feed)
        flows = lambda pascal, left=left, watt=watt: (left * watt, boilers * pascal / main_pa, boilers * pascal / main_pa)
        for i, row in enumerate(shown):
            for _ in range(20 if i else 0):
                state = drum.step(state, dt, h_feed, flows)
            level, water, pascal, _, _ = drum.seen(state, first_kg)
            levels += [abs(row[1 + 3 * k] - level), abs(row[2 + 3 * k] - water)]
            pressures.append(abs(row[3 + 3 * k] / pascal - 1))
    print(f"{len(levels) + len(pressures)} numbers of a boiler without its fire; largest difference {greatest(levels):.1e} mm, {greatest(pressures):.1e} of the pressure")
    return int(not (greatest(levels) <= SAME_TRIP_MM and greatest(pressures) <= SAME))


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    what = parser.add_mutually_exclusive_group(required=True)
    what.add_argument("--check", action="store_true")
    what.add_argument("--write", action="store_true")
    what.add_argument("--settings", action="store_true")
    what.add_argument("--runs", metavar="TOLD")
    what.add_argument("--trip", metavar="FILE")
    parser.add_argument("--table", default=PLANT / "drum_level_reference.tsv")
    parser.add_argument("--forecast", default=PLANT / "drum_level_forecast.tsv")
    options = parser.parse_args()
    if options.write:
        (PLANT / "drum_level_reference.tsv").write_text("\n".join(lines(whole(settings()), 10)) + "\n", encoding="utf-8")
        return 0
    return check(options) if options.check else print_settings() if options.settings else trip(options.trip) if options.trip else compare_runs(options.runs)


if __name__ == "__main__":
    sys.exit(main())
