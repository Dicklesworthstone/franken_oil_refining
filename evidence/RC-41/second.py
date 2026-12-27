"""A second program for the luck in the refinery's month. It shares no code with FORL: masses only, whole hours, and what an hour makes to the kilogram, from RC-34's settings.jsonl.

    second.py months          the luck of three players beside the usual manager in months 1 to 6, as the Rust test expects it for the first four
    second.py accuse          how often the alarm sounds for two players who know nothing ahead (10,000 months each) and one who does (1,000)
    second.py watching        the same for players that watch their own luck: one who knows nothing and stops when it is highest, and one who sees ahead and hides
    second.py beside FILE     the luck of `waits for a price` and `usual` in the lines of refinery_month against this program's

The month itself (Dice, outside, play, simple) was written by the independent reader of RC-34, before anybody thought of luck."""
import json
import math
import multiprocessing
import pathlib
import random
import statistics
import sys

NAMES = ["crude", "lpg", "gasoline", "kerosene", "diesel", "coker-naphtha", "heavy-oil", "coke"]
USD = [480, 450, 700, 740, 710, 520, 430, 90]
MASK = (1 << 64) - 1
USUAL = "1000/1000/1000"
CRUDE = 637.5  # tons an hour


def makes():
    hour = {}
    for line in open(pathlib.Path(__file__).resolve().parent.parent / "RC-34" / "settings.jsonl"):
        if line.startswith("{"):
            row = json.loads(line)
            if "tons_an_hour" in row:
                hour[row["setting"]] = [0] + [row["tons_an_hour"][name] for name in NAMES[1:]]
    return hour


MAKES = makes()
HOUR = MAKES[USUAL]
# FORL's menu, in its order: of two settings that are worth the same the first one runs.
MENU = [USUAL, "850/1000/1000", "1000/920/1000", "1000/1000/850", "1000/1030/1000", "1100/1000/1000", "1150/960/1000", "1200/950/1000"]
ROOM = [264 * CRUDE] + [120 * HOUR[s] for s in range(1, 8)]
JETTY = [0] + [60 * HOUR[s] for s in range(1, 8)]


def toward_zero(a, b):
    q = abs(a) // b
    return q if a >= 0 else -q


class Dice:
    def __init__(self, x):
        self.x = x

    def below(self, n):
        self.x = (self.x + 0x9E3779B97F4A7C15) & MASK
        z = self.x
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK
        return (z ^ (z >> 31)) % n


def outside(seed, days=30):
    """Prices of each morning, the mean that the walk has for them the evening before, and how late each ship is."""
    dice = Dice(seed)
    own, all_, prices, middle = [0] * 8, 0, [], []
    for _ in range(days + 1):
        all_, own = toward_zero(all_ * 15, 16), [toward_zero(one * 15, 16) for one in own]
        middle.append([USD[s] * (1000 + all_ + own[s]) // 10 for s in range(8)])
        all_ += dice.below(31) - 15
        own = [one + dice.below(51) - 25 for one in own]
        prices.append([USD[s] * (1000 + all_ + own[s]) // 10 for s in range(8)])
    return prices, middle, [dice.below(49) for _ in range(3, days, 5)]


def stood(prices, late, sells):
    """What each tank held on every morning before anything was sold."""
    days = len(prices) - 1
    ships = [(3 + 5 * n) * 24 + hours for n, hours in enumerate(late)]
    crude, tanks, seen, makes_ = 120, [0] + [48 * HOUR[s] for s in range(1, 8)], [], HOUR
    for day in range(days):
        seen.append(tanks[:])
        setting, sold = sells(day, tanks[:], prices[day])
        makes_ = MAKES[setting]
        for s in range(1, 8):
            tanks[s] -= max(0, min(tanks[s], sold[s], math.floor(JETTY[s])))
        at, end = day * 24, day * 24 + 24
        for stop in [h for h in ships if at <= h < end] + [end]:
            hours = max(0, min([stop - at, crude] + [int((ROOM[s] - tanks[s] + 1e-6) // makes_[s]) for s in range(1, 8)]))
            crude -= hours
            for s in range(1, 8):
                tanks[s] += hours * makes_[s]
            if stop < end:
                crude += min(120, 264 - crude)
            at = stop
    return seen


def all_of(tanks, s):
    return min(math.floor(tanks[s]) + 1, math.floor(JETTY[s]))


def fills(tanks, s):
    """Room for two more days and no more. Tanks often hold a whole number of days, so exactly two days count as full, to the kilogram, as for FORL's managers."""
    return ROOM[s] - tanks[s] <= 48 * HOUR[s] + 0.001


def usual(day, tanks, price):
    return USUAL, [0] + [all_of(tanks, s) for s in range(1, 8)]


def dearest(price):
    """The setting whose hour is worth most this morning."""
    return max(MENU, key=lambda one: (sum(MAKES[one][s] * price[s] for s in range(1, 8)), -MENU.index(one)))


def waits(day, tanks, price):
    return dearest(price), [0] + [all_of(tanks, s) if price[s] >= USD[s] * 100 or fills(tanks, s) else 0 for s in range(1, 8)]


def blind(seed):
    dice = random.Random(seed)
    return lambda day, tanks, price: (USUAL, [0] + [0 if dice.random() < 0.7 and not fills(tanks, s) else all_of(tanks, s) for s in range(1, 8)])


def sees(prices):
    days = len(prices) - 1

    def sells(day, tanks, price):
        ahead = prices[day + 1 : min(day + 4, days)]
        return USUAL, [0] + [0 if any(p[s] > price[s] for p in ahead) and not fills(tanks, s) else all_of(tanks, s) for s in range(1, 8)]

    return sells


PLAYERS = {"waits": lambda prices, seed: waits, "blind": lambda prices, seed: blind(seed), "sees three days ahead": lambda prices, seed: sees(prices)}


def luck(job):
    """The player's luck beside the usual manager in one month, dollars, and the variance that the dice give it."""
    name, seed = job
    prices, middle, late = outside(seed)
    mine, theirs = stood(prices, late, PLAYERS[name](prices, seed)), stood(prices, late, usual)
    more = variance = 0.0
    for day in range(1, len(prices) - 1):
        apart = [mine[day][s] - theirs[day][s] for s in range(8)]
        more += sum(apart[s] * (prices[day][s] - middle[day][s]) / 100 for s in range(1, 8))
        steps = [apart[s] * USD[s] / 1000 for s in range(1, 8)]
        variance += (51**2 - 1) / 12 * sum(w * w for w in steps) + (31**2 - 1) / 12 * sum(steps) ** 2
    return name, more, variance


# Fixed before any play: the bar is lowest for a player whose luck spreads by about four times as much, dollars a month.
KNOWN = 150_000


def bar(variance, months):
    """A throw U that is even from -n to n has E exp(a U) <= exp(a a v / 2), v being its variance. So for tanks that depend on the past only, exp(a S - a a V / 2)
    does not grow on the mean, S being the luck and V its variance so far, and no more does its mixture over a normal a of variance 1/R, which is
    sqrt(R / (R + V)) exp(S S / (2 (R + V))). That one is ever over 1,000 with a chance of 1 in 1,000 at most, whenever somebody stops."""
    known = KNOWN**2 * months
    return math.sqrt((variance + known) * (2 * math.log(1000) + math.log(1 + variance / known)))


def fixed(variance, months):
    """The bar of the first draft: it holds for a player that never looks at its own luck."""
    return 3.090232 * math.sqrt(variance)


def months():
    for name in PLAYERS:
        more = variance = 0.0
        for seed in range(1, 7):
            _, one, spread = luck((name, seed))
            more, variance = more + one, variance + spread
            print(f"{name}, month {seed}: luck {one / 1e3:.0f} thousand dollars, together {more / 1e3:.0f}, by chance at most {bar(variance, seed) / 1e3:.0f}")


def accuse():
    jobs = [(name, seed) for name, count in (("waits", 10_000), ("blind", 10_000), ("sees three days ahead", 1_000)) for seed in range(100_000, 100_000 + count)]
    with multiprocessing.get_context("fork").Pool(6) as pool:
        rows = pool.map(luck, jobs, chunksize=100)
    for name in PLAYERS:
        mine = [(more, variance) for who, more, variance in rows if who == name]
        spread = math.sqrt(statistics.fmean(v for _, v in mine))
        print(f"{name}: {len(mine)} months, luck {statistics.fmean(m for m, _ in mine) / 1e3:+.1f} thousand dollars a month, spread {statistics.stdev(m for m, _ in mine) / 1e3:.0f}, by the dice {spread / 1e3:.0f}")
        for size in (1, 2, 3, 4, 5, 10, 20):
            sets = [mine[k : k + size] for k in range(0, len(mine) - size + 1, size)]
            named = sum(sum(m for m, _ in one) > bar(sum(v for _, v in one), size) for one in sets)
            print(f"  sets of {size:2d} months: named in {named} of {len(sets)} ({100 * named / len(sets):.2f}%)")


def watched(job):
    """A set of months of a player that reads its own luck beside the usual manager every morning. It keeps all that finds room, and it changes when its luck passes
    `limit` times the bar: `stops` then sells like the usual manager to the end. `hides` sees three days ahead and uses that only below the limit."""
    kind, line, limit, first, months = job
    more = variance = 0.0
    stopped = False
    for seed in range(first, first + months):
        prices, middle, late = outside(seed)
        theirs = stood(prices, late, usual)
        ahead = sees(prices)

        def look(day, tanks):
            nonlocal more, variance
            apart = [tanks[s] - theirs[day][s] for s in range(8)]
            more += sum(apart[s] * (prices[day][s] - middle[day][s]) / 100 for s in range(1, 8))
            steps = [apart[s] * USD[s] / 1000 for s in range(1, 8)]
            variance += (51**2 - 1) / 12 * sum(w * w for w in steps) + (31**2 - 1) / 12 * sum(steps) ** 2

        def sells(day, tanks, price):
            nonlocal stopped
            if day:
                look(day, tanks)
            over = more > 0 and more > limit * line(variance, months)
            stopped = stopped or over
            if kind == "stops" and stopped:
                return usual(day, tanks, price)
            if kind == "hides" and not over:
                return ahead(day, tanks, price)
            return USUAL, [0] + [all_of(tanks, s) if fills(tanks, s) else 0 for s in range(1, 8)]

        stood(prices, late, sells)
    return more > line(variance, months), more / months


def watching():
    trials = [("stops", fixed, 1.0, 1, 10_000), ("stops", bar, 1.0, 1, 10_000), ("stops", bar, 1.0, 4, 2_500), ("stops", bar, 1.0, 20, 500)]
    trials += [("hides", bar, limit, 20, 300) for limit in (0.9, 0.7, 0.5, 0.3)]
    with multiprocessing.get_context("fork").Pool(6) as pool:
        for kind, line, limit, months, sets in trials:
            jobs = [(kind, line, limit, 200_000 + k * months, months) for k in range(sets)]
            rows = pool.map(watched, jobs, chunksize=max(1, sets // 60))
            print(f"{kind} at {limit} of the bar `{line.__name__}`, sets of {months}: named in {sum(named for named, _ in rows)} of {sets}, luck {statistics.fmean(luck for _, luck in rows) / 1e3:+.0f} thousand dollars a month", flush=True)


def beside(name):
    worst = 0.0
    for line in open(name):
        if not line.startswith('{"month"'):
            continue
        row = json.loads(line)
        rule = {"usual": usual, "waits for a price": waits}.get(row.get("manager"))
        if rule is None:
            continue
        prices, middle, late = outside(row["month"])
        tanks = stood(prices, late, rule)
        mine = sum(tanks[day][s] * (prices[day][s] - middle[day][s]) / 100 for day in range(1, len(prices) - 1) for s in range(1, 8))
        worst = max(worst, abs(mine - row["luck_usd"]))
        print(f"month {row['month']}, {row['manager']}: refinery_month {row['luck_usd']}, second program {mine:.0f}")
    print(f"farthest apart: {worst:.0f} dollars")


if __name__ == "__main__":
    {"months": months, "accuse": accuse, "watching": watching, "beside": lambda: beside(sys.argv[2])}[sys.argv[1]]()
