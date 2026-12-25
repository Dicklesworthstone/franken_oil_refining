"""month_study.py [MONTHS] [WORKERS]: a small day-by-day copy of the made-up month, to see which facts announced ahead let a plan beat a rule (for RC-11.4).

This is not the project's world: it has no grades, no hours and no atoms. Stocks are in kg, prices in cents a kg. The first line repeats the present
month, whose true figures are known: rule and planner level, each 76% of the way from idling to the ceiling.

The bar is one rule with 90 settings, tried on months 1000 and up. The best setting then plays months 0 and up against a plan that is made again
every morning. Rule and plan know the same: today's prices, the week's shape of the product's price, the days without a barge and what a barge
takes. The plan also knows the next cargoes. Needs numpy and scipy."""
import itertools
import sys
from concurrent.futures import ProcessPoolExecutor

import numpy as np
from scipy.optimize import linprog

DAYS, FULL, TOP = 30, np.array([4.0, 1.0, 2.0, 1.2]), 1.623
# What a kilogram of oil that is run does to oil, hydrogen, product and residue.
MADE = np.array([-1.0, -0.0223, 0.7603, 0.25])
FIRST = np.array([46.0, 200.0, 65.0, 36.0])
OPENING = np.array([2.704, 0.0605, 0.0, 0.0])
KINDS = {
    "the present month": {},
    "no barge on 3 of 10 days": {"closed": (4, 5, 6)},
    "barge takes 1.5 kg, none on 3 of 10 days": {"barge": 1.5, "closed": (4, 5, 6)},
    "weekly wave of 10%": {"wave": 0.10},
    "wave 10%, no barge on 3 of 10": {"wave": 0.10, "closed": (4, 5, 6)},
    "wave 10%, 1.5 kg, no barge on 3 of 10": {"wave": 0.10, "barge": 1.5, "closed": (4, 5, 6)},
    "wave 10%, 1.0 kg, no barge on 3 of 10": {"wave": 0.10, "barge": 1.0, "closed": (4, 5, 6)},
    "wave 5%, 1.5 kg, no barge on 3 of 10": {"wave": 0.05, "barge": 1.5, "closed": (4, 5, 6)},
}


class Month:
    def __init__(self, seed, wave=0.0, closed=(), barge=9.0):
        dice = np.random.default_rng(seed)
        steps = np.where(dice.random((DAYS, 4)) < 0.5, 1, -1) * FIRST / 50
        self.walk = np.vstack([FIRST, FIRST + np.cumsum(steps, axis=0)])
        # The week's shape is 1 on the first and on the last day, so holding stock over the month earns nothing on average.
        self.shape = np.ones((DAYS + 1, 4))
        self.shape[:, 2] += wave * np.sin(2 * np.pi * np.arange(DAYS + 1) / 7)
        self.shape[DAYS] = 1.0
        self.prices = self.walk * self.shape
        self.lots = np.zeros((DAYS, 2))
        for cargo in range(1, 10):
            self.lots[3 * cargo] = [dice.uniform(1.69, 2.434), dice.uniform(0.04, 0.0543)]
        self.up = np.ones(DAYS)
        for day in range(DAYS):
            if dice.random() < 0.1:
                self.up[day] = 1 - min(24 - dice.integers(0, 24), dice.integers(6, 25)) / 24
        self.barge = np.array([0.0 if day % 10 in closed else barge for day in range(DAYS)])


def play(month, manager):
    """Each day the manager says how much to run and what to keep of product and residue. Gives what the month earned."""
    stocks, money = OPENING.copy(), -(OPENING @ month.prices[0])
    for day in range(DAYS):
        price, free = month.prices[day], month.barge[day]
        run, keep = manager(month, day, stocks)
        landed = np.minimum(month.lots[day], FULL[:2] - stocks[:2])
        run = max(min(run, TOP * month.up[day], stocks[0] + landed[0], (stocks[1] + landed[1]) / -MADE[1]), 0.0)

        def shipped(run):
            made = stocks[2:] + run * MADE[2:]
            product = min(max(made[0] - keep[0], 0), free)
            sold = np.array([product, min(max(made[1] - keep[1], 0), free - product)])
            return made - sold, sold

        # The unit stops when a tank is full. Whoever sells makes room, if only by selling what would not fit.
        low, high = 0.0, run
        if (shipped(run)[0] <= FULL[2:] + 1e-9).all():
            low = run
        else:
            for _ in range(20):
                middle = (low + high) / 2
                low, high = (middle, high) if (shipped(middle)[0] <= FULL[2:] + 1e-9).all() else (low, middle)
        left, sold = shipped(low)
        # What does not fit stays on the ship and is not paid for.
        landed = np.minimum(month.lots[day], FULL[:2] - stocks[:2] - low * MADE[:2])
        stocks = np.concatenate([stocks[:2] + landed + low * MADE[:2], left])
        money += sold @ price[2:] - landed @ price[:2]
    return money + stocks @ month.prices[DAYS]


def best_days(month, first, stocks, prices, up, last):
    """The best days from `first` to `last` at these prices. For each day: run, oil and hydrogen taken, product and residue sold."""
    n, end = last - first, prices[last]
    cost, bounds, rows, right = np.zeros(5 * n), [], [], []
    effect = np.array([[-1, 1, 0, 0, 0], [MADE[1], 0, 1, 0, 0], [MADE[2], 0, 0, -1, 0], [MADE[3], 0, 0, 0, -1]], float)
    for t in range(n):
        day, price = slice(5 * t, 5 * t + 5), prices[first + t]
        # Of two plans that are worth the same, the one that acts sooner.
        cost[day] = np.array([-(MADE @ end), price[0] - end[0], price[1] - end[1], end[2] - price[2], end[3] - price[3]]) + 1e-4 * (t - n)
        lot = month.lots[first + t]
        bounds += [(0, TOP * up[first + t]), (0, lot[0]), (0, lot[1]), (0, None), (0, None)]
        for stock in range(4):
            row = np.concatenate([np.tile(effect[stock], t + 1), np.zeros(5 * (n - t - 1))])
            rows += [row, -row]
            right += [FULL[stock] - stocks[stock], stocks[stock]]
        row = np.zeros(5 * n)
        row[5 * t + 3:5 * t + 5] = 1
        rows.append(row)
        right.append(month.barge[first + t])
    done = linprog(cost, np.array(rows), np.array(right), bounds=bounds, method="highs")
    assert done.status == 0, done.message
    return done.x.reshape(n, 5), stocks @ end - done.fun


def pays(prices):
    return MADE @ prices > 0


def idle(month, day, stocks):
    return TOP / 2, (np.inf, np.inf)


def greedy(month, day, stocks):
    return TOP if pays(month.prices[day]) else 0, (0, 0)


def rule(ahead, least, room, first):
    """Keep the product if a barge day within `ahead` days has a shape that is better by more than `least`, but leave room for `room` days of
    running. `first` says which of the two goes on a barge that does not take both."""
    def manager(month, day, stocks):
        coming = [d for d in range(day, min(day + ahead + 1, DAYS)) if month.barge[d] > 0]
        best = max((month.shape[d][2] for d in coming), default=1.0)
        run = TOP if pays(month.walk[day] * np.array([1, 1, best, 1])) else 0
        keep = max(FULL[2] - room * TOP * MADE[2], 0) if month.shape[day][2] < best - least else 0
        if first == "residue":
            made = stocks[2:] + run * MADE[2:]
            keep = max(keep, made[0] - max(month.barge[day] - made[1], 0))
        return run, (keep, 0)
    return manager


SETTINGS = list(itertools.product((1, 2, 3, 4, 6), (0.0, 0.03, 0.08), (0.0, 0.5, 1.0), ("residue", "product")))


def planner(month, day, stocks):
    """Plans ten days ahead. Every price is expected to stay but for the week's shape, and no breakdown is expected."""
    amounts, _ = best_days(month, day, stocks, month.walk[day] * month.shape, np.ones(DAYS), min(day + 10, DAYS))
    run, *_, product, residue = amounts[0]
    return run, np.maximum(stocks[2:] + run * MADE[2:] - [product, residue], 0)


def score(task):
    seed, facts, chosen = task
    month = Month(seed, **facts)
    if chosen is None:
        return [play(month, rule(*setting)) for setting in SETTINGS]
    _, most = best_days(month, 0, OPENING, month.prices, month.up, DAYS)
    return [play(month, cast) for cast in (idle, greedy, rule(*chosen), planner)] + [most - OPENING @ month.prices[0]]


if __name__ == "__main__":
    count, workers = int(sys.argv[1]) if len(sys.argv) > 1 else 40, int(sys.argv[2]) if len(sys.argv) > 2 else 6
    print(f"{count} months of each kind, the rule chosen on {count} others. How far on the way from idling to the ceiling, in %")
    print(" " * 42, "no look ahead  best rule    plan   ceiling   plan less rule, cents a month   the rule")
    with ProcessPoolExecutor(workers) as pool:
        for name, facts in KINDS.items():
            tries = np.array(list(pool.map(score, [(1000 + seed, facts, None) for seed in range(count)], chunksize=2)))
            chosen = SETTINGS[int(np.argmax(tries.mean(axis=0)))]
            rows = np.array(list(pool.map(score, [(seed, facts, chosen) for seed in range(count)], chunksize=2)))
            mean, apart = rows.mean(axis=0), rows[:, 3] - rows[:, 2]
            share = 100 * (mean[1:4] - mean[0]) / (mean[4] - mean[0])
            lead = f"{apart.mean():+.2f} ± {apart.std(ddof=1) / count ** 0.5:.2f}"
            print(name.ljust(42), "{:13.1f} {:10.1f} {:7.1f}".format(*share), f"{mean[4]:9.0f} {lead:>17}                ", chosen, flush=True)
