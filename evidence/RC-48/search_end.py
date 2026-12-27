"""search_end.py PROOF MONTHS [STEPS] [SEED]: does knowing when a month ends pay, and is it true?

It needs numpy and no part of FORL. PROOF is what `refinery_month proof` printed: from there come the hourly tons, the tanks and the jetty. MONTHS is what
`refinery_month 25 30 2001` printed: the program first plays these months with the manager `waits for a price` and says how far it is
from FORL's own sums. A few hundred dollars stay, because FORL sells whole tons.

Two players, the same but for one thing. One goes on for ever. The other knows the last day, and in the days before it leaves in each tank what three numbers say: how many days,
how full, and how much fuller or emptier what is dear just then. After the end both play on for 30 days, alike. What the second is ahead at the end is what the rule PAYS for knowing
the end. What it is not ahead any more 30 days later was a GIFT. A search over the three numbers (random tries, then Nelder and Mead) makes either the pay as large as it can, or the
smaller of the two. It searches on 100 months, and 400 others decide.

This was written after the rule had been chosen. Its first form compared the second player with another manager, and so it took better sales in the middle of the month for a hole in its end."""
import json
import math
import sys

import numpy as np

DAYS, USD = 30, [480, 450, 700, 740, 710, 520, 430, 90]
WORD = (1 << 64) - 1


def lines(name):
    with open(name, encoding="utf-8") as file:
        return [json.loads(line) for line in file if line.startswith("{")]


proof = next(line for line in lines(sys.argv[1]) if "worths" in line)
CRUDE = proof["crude_fg_h"] / 1e21
MAKES = np.array([[0.0] + [fg / 1e21 for fg in way["makes_fg_h"]] for way in proof["settings"]])
ROOM = np.array([tank["room_fg"] / 1e21 for tank in proof["tanks"]])
OPENS = np.array([tank["opens_fg"] / 1e21 for tank in proof["tanks"]])
JETTY = np.array([fg / 1e21 for fg in proof["jetty_fg"]])
# The jetty loads what the usual setting makes in 60 hours, in whole tons.
SHIP_H, CRUDE_ROOM_H = 120.0, round(ROOM[0] / CRUDE)
USUAL = np.array(USD) * 100.0


def outside(seed, days):
    """The month's prices and ships from its number, as FORL draws them: SplitMix64, and whole numbers rounded toward zero."""
    at = seed

    def below(sides):
        nonlocal at
        at = (at + 0x9E3779B97F4A7C15) & WORD
        z = at
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & WORD
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & WORD
        return (z ^ (z >> 31)) % sides

    def back(value):
        return -(-value * 15 // 16) if value < 0 else value * 15 // 16
    every, own, prices = 0, [0] * 8, []
    for _ in range(days + 1):
        every, own = back(every), [back(one) for one in own]
        every += below(31) - 15
        for stock in range(8):
            own[stock] += below(51) - 25
        prices.append([USD[stock] * (1000 + every + own[stock]) // 10 for stock in range(8)])
    lands = [(day * 24 + below(49)) for day in range(3, days, 5)]
    return prices, [hour for hour in lands if hour < days * 24]


class Months:
    def __init__(self, seeds, days):
        both = [outside(seed, days) for seed in seeds]
        self.days, self.count = days, len(both)
        self.prices = np.array([prices for prices, _ in both], dtype=float)
        self.ship = np.full((self.count, days), -1)
        for month, (_, lands) in enumerate(both):
            for hour in lands:
                assert self.ship[month, hour // 24] < 0, "two ships on one day"
                self.ship[month, hour // 24] = hour % 24


def waits(prices, tanks):
    # The manager reckons in whole kilograms: 120 hours of the usual make less what the tank holds, against 48 hours of it.
    hour, holds = np.floor(ROOM / 120 * 1000 + 1e-6), np.floor(tanks * 1000 + 1e-6)
    keeps = (prices < USUAL) & (120 * hour - holds > 48 * hour)
    return np.where(keeps, 0.0, np.minimum(tanks, JETTY))


def steady(prices, tanks):
    return np.where((prices >= USUAL) | (tanks >= 0.8 * ROOM), np.minimum(tanks, JETTY), 0.0)


def play(months, rule, ending=None):
    """What a player holds after each 30 days: money, hours of crude, tanks, and the last morning's prices."""
    money, crude = np.zeros(months.count), np.full(months.count, float(round(OPENS[0] / CRUDE)))
    tanks, held = np.tile(OPENS, (months.count, 1)), []
    for day in range(months.days):
        prices = months.prices[:, day]
        if ending is not None and 0 < DAYS - day <= ending[0]:
            leaves = np.clip(ending[1] + ending[2] * (prices / USUAL - 1) / 0.05, 0, 0.8) * ROOM
            out = np.clip(tanks - leaves, 0, JETTY)
        else:
            out = rule(prices, tanks)
        out[:, 0] = 0
        tanks, money = tanks - out, money + (out * prices).sum(1) / 100
        makes = MAKES[np.argmax(prices[:, 1:] @ MAKES[:, 1:].T, axis=1)]
        ship = months.ship[:, day]
        before = np.where(ship >= 0, ship, 24)
        for hours, lands in ((before, True), (24 - before, False)):
            fits = np.floor((ROOM[1:] - tanks[:, 1:] + 1e-6) / makes[:, 1:]).min(axis=1)
            ran = np.maximum(np.minimum(np.minimum(hours, crude), fits), 0)
            crude, tanks = crude - ran, tanks + ran[:, None] * makes
            if lands:
                takes = np.where(ship >= 0, np.minimum(SHIP_H, CRUDE_ROOM_H - crude), 0.0)
                crude, money = crude + takes, money - takes * CRUDE * prices[:, 0] / 100
        if (day + 1) % DAYS == 0:
            held.append((money, crude, tanks, prices))
    return held


def earned(held, rule):
    money, crude, tanks, last = held
    price = last if rule == "last" else np.tile(USUAL, (len(money), 1))
    grew = (tanks - OPENS) * price
    grew[:, 0] = (crude * CRUDE - OPENS[0]) * price[:, 0]
    return money + grew.sum(1) / 100


def knowing(months, ending, rule):
    if not hasattr(months, "steady"):
        months.steady = play(months, steady)
    knows = play(months, steady, ending)
    paid = earned(knows[0], rule) - earned(months.steady[0], rule)
    # 30 days later both hold nearly the same, and the market decides.
    true = earned(knows[1], "last") - earned(months.steady[1], "last")
    return paid, paid - true


def nelder_mead(cost, start, steps, dice, low, high):
    points = [start] + [np.clip(start + (high - low) * 0.25 * np.eye(3)[k] * dice.choice([-1, 1]), low, high) for k in range(3)]
    costs = [cost(point) for point in points]
    used = 4
    while used < steps:
        order = np.argsort(costs)
        points, costs = [points[k] for k in order], [costs[k] for k in order]
        if costs[-1] - costs[0] < 1:
            break
        centre = np.mean(points[:-1], axis=0)

        def at(by):
            point = np.clip(centre + by * (points[-1] - centre), low, high)
            return point, cost(point)
        point, value = at(-1.0)
        used += 1
        if value < costs[0]:
            further, best = at(-2.0)
            used += 1
            points[-1], costs[-1] = (further, best) if best < value else (point, value)
        elif value < costs[-2]:
            points[-1], costs[-1] = point, value
        else:
            nearer, value = at(0.5)
            used += 1
            if value < costs[-1]:
                points[-1], costs[-1] = nearer, value
            else:
                points = [points[0]] + [(point + points[0]) / 2 for point in points[1:]]
                costs = [costs[0]] + [cost(point) for point in points[1:]]
                used += 3
    k = int(np.argmin(costs))
    return costs[k], points[k], used


def around(values):
    half = 1.966 * values.std(ddof=1) / math.sqrt(len(values))
    return f"{values.mean():9,.0f} [{values.mean() - half:9,.0f}, {values.mean() + half:9,.0f}]"


def main():
    steps = int(sys.argv[3]) if len(sys.argv) > 3 else 300
    seed = int(sys.argv[4]) if len(sys.argv) > 4 else 1
    theirs = {line["month"]: line["earned_usd"] for line in lines(sys.argv[2]) if line.get("manager") == "waits for a price"}
    numbers = sorted(theirs)
    mine = {rule: earned(play(Months(numbers, DAYS), waits)[0], rule) for rule in ("last", "usual")}
    apart = {rule: np.abs(sums - np.array([theirs[number] for number in numbers])).max() for rule, sums in mine.items()}
    print(f"FORL's own {len(numbers)} months: at most {apart['last']:,.0f} dollars apart by the last morning's prices, {apart['usual']:,.0f} by the usual ones")
    search, others = Months(range(5001, 5101), 2 * DAYS), Months(range(6001, 6401), 2 * DAYS)
    low, high = np.array([1.0, 0.0, -1.5]), np.array([10.0, 0.8, 1.5])
    for rule, name in (("last", "the last morning's prices"), ("usual", "the usual prices")):
        for aim in ("pay", "hole"):
            dice = np.random.default_rng(seed)

            def cost(ending):
                paid, gift = (values.mean() for values in knowing(search, ending, rule))
                return -(paid if aim == "pay" else min(paid, gift))
            tries = [low + (high - low) * dice.random(3) for _ in range(steps // 2)]
            costs = [cost(ending) for ending in tries]
            found, used = [], len(tries)
            for k in np.argsort(costs):
                if used >= steps:
                    break
                *best, more = nelder_mead(cost, tries[k], min(120, steps - used), dice, low, high)
                used += more
                found.append(best)
            ending = min(found, key=lambda one: one[0])[1]
            paid, gift = knowing(others, ending, rule)
            print(f"{name:26} search for the {aim:4}: pays {around(paid)} dollars a month, of it a gift {around(gift)}; "
                  f"{ending[0]:4.1f} days, {ending[1]:.2f} full, {ending[2]:+.2f} for what is 5% dear", flush=True)


main()
