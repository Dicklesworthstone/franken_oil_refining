"""second_crude.py CARDS [LIMIT]: the worth of each card's parcel once more, from its facts alone and with another solver (HiGHS in SciPy, floating point).

It reads neither the plans nor the worths on a line. Written from the description of the weeks, not from FORL's code: a step has one amount of oil for each way to
run, one sale for each product, and one stock for each tank at its end."""
import json
import math
import sys
import numpy as np
from scipy.optimize import linprog
from scipy.sparse import lil_matrix


def best(card, parcels):
    days, prices = card["step_days"], np.array(card["prices"], float)
    steps, tanks, ways = len(prices) // days, len(card["room_kg"]) + 1, card["ways"]
    # For a kilogram of oil, whichever it is. The line counts for a kilogram of the usual crude.
    made = np.zeros((len(ways), tanks))
    for w, way in enumerate(ways):
        light = 1 - way["heavy"] / 1000
        made[w] = [-light, *(light * part / 1e6 for part in way["millionths"]), light - 1]
    wide = len(ways) + (tanks - 2) + tanks
    cost, bounds = np.zeros(steps * wide), []
    limit, limits = lil_matrix((steps, steps * wide)), np.zeros(steps)
    keep, keeps = lil_matrix((steps * tanks, steps * wide)), np.zeros(steps * tanks)
    room = [*card["room_kg"], sum(kg for _, kg in parcels)]
    for t in range(steps):
        at, here = t * wide, range(t * days, (t + 1) * days)
        limit[t, at:at + len(ways)] = 1
        stands = min(24 * days, sum(h for day, h in card["stands"] if day in here))
        limits[t] = (24 * days - stands) * card["hour_kg"]
        # The mean of the days, rounded down to a cent as the card's rule says.
        price = np.floor(prices[here[0]:here[-1] + 1].sum(axis=0) / days)
        cost[at + len(ways):at + len(ways) + tanks - 2] = -price[1:]
        bounds += [(0, None)] * len(ways) + [(0, card["jetty_kg"][k] * days) for k in range(1, tanks - 1)] + [(0, r) for r in room]
        for k in range(tanks):
            row = t * tanks + k
            keep[row, at + len(ways) + tanks - 2 + k] = 1
            for w in range(len(ways)):
                keep[row, at + w] = -made[w, k]
            if 0 < k < tanks - 1:
                keep[row, at + len(ways) + k - 1] = 1
            if t:
                keep[row, at - wide + len(ways) + tanks - 2 + k] = -1
            else:
                keeps[row] += [*card["opens_kg"], 0][k]
        keeps[t * tanks] += sum(kg for day, kg in card["ships"] if day in here)
        # Nobody runs a parcel before it is there: one that lands within a step counts from the next.
        keeps[t * tanks + tanks - 1] += sum(kg for day, kg in parcels if math.ceil(day / days) == t)
    cost[-tanks:-1] = -np.array(card["ends"], float)
    done = linprog(cost, A_ub=limit.tocsr(), b_ub=limits, A_eq=keep.tocsr(), b_eq=keeps, bounds=bounds, method="highs")
    if done.status:
        raise SystemExit(done.message)
    return -done.fun


worst = cards = 0
for text in open(sys.argv[1], encoding="utf-8"):
    card = json.loads(text) if text.startswith("{") else {}
    if "terms_usd" not in card or cards == int(sys.argv[2] if len(sys.argv) > 2 else 10**9):
        continue
    cards += 1
    more = best(card, [*card["bought"], card["parcel"]]) - best(card, card["bought"])
    worth, (low, high) = more / 1e5 / (card["micro_bbl"] / 1e6), card["usd_a_barrel"]
    apart = max(low - worth, worth - high, 0.0)
    worst = max(worst, apart)
    if cards <= 5 or apart > 1e-4:
        print(f"card {cards}: {worth:.6f} USD a barrel by HiGHS, {low:.6f} to {high:.6f} on the line")
print(f"{cards} cards, at most {worst:.2e} USD a barrel apart")
sys.exit(0 if cards and worst < 1e-3 else 1)
