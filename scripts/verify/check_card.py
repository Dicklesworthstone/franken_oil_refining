#!/usr/bin/env python3
"""check_card.py [FILE]: checks what a parcel of crude is worth to the refinery, without FORL. It reads what `refinery_month crude` prints: a line about the parcel, and
behind it two cards, one after the fuel certificates and one at the printed prices.

Python's own library is all it needs, and every sum is exact. Masses are kilograms and prices cents for a ton, so a kilogram times a price is a thousandth of a cent.

A line holds the facts of some weeks (prices, ships, tanks, what the refinery makes of its oil in each way that it can run), a parcel, and two plans: the
weeks with the parcel, which costs nothing here, and without it. What the first earns more is the most that the parcel may cost. For each plan this program finds

1. what it earns, from what is done in it. The refinery may not run longer than the weeks have hours, the jetty may not load more than it can, and no tank may be
   emptier than empty or fuller than full at the end of a step. So the best plan earns at least this.

2. what no plan can earn more than. Take the list of worths as given, wherever it comes from: what a ton in each tank shall count at the end of each step.
   Whatever is done in a step moves oil at those worths. A sale earns its price less the worth. An hour earns at most what the best way makes of its oil, less what
   the oil is worth, or nothing. A ton that stays earns the difference between two worths, and a tank holds at most its room. What a ship brings counts its worth.
   Added up this is a bound for every plan, for any list. Bad worths give a high bound, never a wrong one.

Both together leave the parcel's worth no more room than the difference between the two, and that must be less than five cents a barrel.

Two plans can be equally good, and then another solver may split the same worth into other terms. What the line about the parcel says of parcels that miss their
papers rests on hours of the refinery that are not on it. Of that this program checks the sum only. The month's number, the reasons of refusals and what a barrel of the
usual crude counts are not checked at all."""
import json
import math
import sys
from fractions import Fraction

MILLION = 10**6
A_DOLLAR = 10**5  # thousandths of a cent
# A parcel misses its papers in seven ways, and the range is made of the papers and two sides of each. There is a range for parcels that land on one of the first
# TRIED_DAYS days and last so many hours, or a line says that one of those cargos has no price.
MISSES = 7
TRIED_DAYS, TRIED_HOURS = 12, [40, 60]
# So many spreads to each side: what FORL's first trial of 200 cargos asked for.
WIDTH = 1.871
NO_PRICE = "a cargo that misses its papers has no price here"
TANKS = ["crude", "lpg", "gasoline", "kerosene", "diesel", "coker-naphtha", "heavy-oil", "coke"]
GASOLINE = TANKS.index("gasoline")
# A barrel of water at 60 F: 42 US gallons at 999.016 kg/m3.
WATER_KG = Fraction("999.016") * Fraction("0.158987294928")


def read(text):
    def refuse(number):
        raise ValueError(f"{number} is no number")

    def once(pairs):
        if len(dict(pairs)) != len(pairs):
            raise ValueError("a name stands twice")
        return dict(pairs)
    return json.loads(text, parse_float=Fraction, parse_constant=refuse, object_pairs_hook=once)


def weeks(card, parcels):
    """The facts, step by step: oil that the refinery can take, what arrives in each tank, and prices. The parcels have a tank of their own behind the others, and
    one that lands within a step counts from the next, because nobody can run oil that is still at sea."""
    days, tanks = card["step_days"], len(TANKS)
    if not days > 0 or len(card["prices"]) % days or not card["prices"]:
        raise ValueError("the days do not fit the steps")
    if any(len(list_of) != tanks for list_of in [card["room_kg"], card["opens_kg"], card["jetty_kg"], card["ends"], *card["prices"]]):
        raise ValueError("a tank is missing")
    parcels = [(-(-day // days) * days, kg) for day, kg in parcels]
    steps = []
    for first in range(0, len(card["prices"]), days):
        here = range(first, first + days)
        stands = min(24 * days, sum(hours for day, hours in card["stands"] if day in here))
        arrives = [0] * (tanks + 1)
        arrives[0] = sum(kg for day, kg in card["ships"] if day in here)
        arrives[tanks] = sum(kg for day, kg in parcels if day in here)
        prices = [sum(card["prices"][day][tank] for day in here) // days for tank in range(tanks)]
        steps.append(((24 * days - stands) * card["hour_kg"], arrives, prices))
    for day, amount in [*card["ships"], *card["stands"], *parcels]:
        if not 0 <= day < len(card["prices"]) or amount < 0:
            raise ValueError(f"day {day} with {amount} is not in these weeks")
    room = [*card["room_kg"], sum(kg for _, kg in parcels)]
    # What is left of a parcel at the end is worth nothing.
    return steps, room, [*card["opens_kg"], 0], [*card["ends"], 0]


def ways(card):
    """For a kilogram of the usual crude in each way: how much oil goes in, and what each tank gains by it. The crude's tank loses one, and the
    parcels' loses its share."""
    known = []
    for way in card["ways"]:
        if not 0 <= way["heavy"] < 1000:
            raise ValueError(f"{way['way']} is no way to run")
        oil, made = Fraction(1000, 1000 - way["heavy"]), [Fraction(part, MILLION) for part in way["millionths"]]
        if min(made) < 0 or sum(made) > oil:
            raise ValueError(f"{way['way']} makes more than it takes")
        known.append((oil, [-1, *made, 1 - oil]))
    return known


def earns(card, parcels, plan):
    """What each tank brings in a plan, by what is done in it, what is wrong with it, what is left of the parcels, and what held the plan back."""
    steps, room, held, ends = weeks(card, parcels)
    known, wrong, brings = ways(card), [], [Fraction(0)] * (len(room) - 1)
    through, full, loaded = 0, dict.fromkeys(TANKS, 0), dict.fromkeys(TANKS, 0)
    if len(plan["moves"]) != len(steps):
        raise ValueError("a plan with another number of steps")
    for step, ((oil, arrives, prices), moves) in enumerate(zip(steps, plan["moves"])):
        moves = [Fraction(move) for move in moves]
        if len(moves) != len(known) + len(prices) - 1 or min(moves) < 0:
            raise ValueError(f"step {step}: a move that nobody can make")
        runs, sales = moves[:len(known)], [0, *moves[len(known):], 0]
        took = sum(run * all_of_it for run, (all_of_it, _) in zip(runs, known))
        if took > oil:
            wrong.append(f"step {step}: the refinery takes {float(took):.0f} kg, and it has hours for {oil}")
        through += took == oil
        for tank, sold in enumerate(sales[:-1]):
            if sold > card["jetty_kg"][tank] * card["step_days"]:
                wrong.append(f"step {step}: {float(sold):.0f} kg are sold from tank {tank}")
            brings[tank] += sold * prices[tank]
            loaded[TANKS[tank]] += tank > 0 and sold == card["jetty_kg"][tank] * card["step_days"]
        held = [kg + came - sold + sum(run * gains[tank] for run, (_, gains) in zip(runs, known))
                for tank, (kg, came, sold) in enumerate(zip(held, arrives, sales))]
        wrong += [f"step {step}: tank {tank} holds {float(kg):.0f} kg" for tank, kg in enumerate(held) if not 0 <= kg <= room[tank]]
        for name, kg, most in zip(TANKS, held, room):
            full[name] += kg == most
    for tank in range(len(brings)):
        brings[tank] += held[tank] * ends[tank]
    full, loaded = ({name: count for name, count in some.items() if count} for some in (full, loaded))
    binds = {"steps_that_ran_through": through, "tank_full_at_the_end_of_steps": full, "jetty_loaded_all_it_can_in_steps": loaded}
    return wrong, brings, held[-1], binds


def bound(card, parcels, plan):
    """What no plan can earn more than, by the worths on the line."""
    steps, room, held, ends = weeks(card, parcels)
    known, worths = ways(card), [[Fraction(worth, MILLION) for worth in step] for step in plan["worths"]]
    if len(worths) != len(steps) or any(len(step) != len(room) for step in worths):
        raise ValueError("a list of worths for each step, and one worth for each tank")
    total = sum(kg * worth for kg, worth in zip(held, worths[0]))
    for step, ((oil, arrives, prices), worth) in enumerate(zip(steps, worths)):
        total += sum(kg * each for kg, each in zip(arrives, worth))
        total += oil * max(0, *(sum(part * each for part, each in zip(gains, worth)) / all_of_it for all_of_it, gains in known))
        for tank in range(1, len(prices)):
            total += card["jetty_kg"][tank] * card["step_days"] * max(0, prices[tank] - worth[tank])
        later = worths[step + 1] if step + 1 < len(steps) else ends
        total += sum(most * max(0, after - now) for most, after, now in zip(room, later, worth))
    return total


def judge(card):
    """What does not hold, and the bounds of the parcel's worth in dollars for a barrel."""
    bought = card["bought"]
    if not 0 < card["micro_bbl"] or card["parcel"][1] <= 0 or card["specific_gravity"] <= 0:
        return ["a parcel of nothing"], None
    wrong, found = [], {}
    # The line's own number is rounded, from a gravity in floating point.
    if abs(card["parcel"][1] * MILLION / (card["specific_gravity"] * WATER_KG) - card["micro_bbl"]) > 1:
        wrong.append("so much oil fills another number of barrels")
    if list(card["terms_usd"]) != TANKS or len(card["usd_a_barrel"]) != 2 or len(card["binds"]) != 2:
        return ["each tank has one term, a price has two bounds, and there are two plans"], None
    for name, parcels, told in (("without", bought, card["binds"][0]), ("with", [*bought, card["parcel"]], card["binds"][1])):
        try:
            faults, brings, left, binds = earns(card, parcels, card[name])
            most = bound(card, parcels, card[name])
        except ValueError as why:
            return [f"{name} the parcel: {why}"], None
        wrong += [f"{name} the parcel, {fault}" for fault in faults]
        if told != binds:
            wrong.append(f"{name} the parcel something else holds the plan back: {binds}")
        if sum(brings) > most:
            wrong.append(f"{name} the parcel a plan earns more than any can: one of the two is wrong")
        found[name] = brings, most
    if left != Fraction(card["left_of_the_parcels_kg"]):
        wrong.append(f"{float(left):.0f} kg of the parcels are left")
    if wrong:
        return wrong, None
    (none, none_most), (some, some_most) = found["without"], found["with"]
    a_barrel = A_DOLLAR * Fraction(card["micro_bbl"], MILLION)
    worth = [(sum(some) - none_most) / a_barrel, (some_most - sum(none)) / a_barrel]
    if worth[1] - worth[0] >= Fraction(5, 100):
        wrong.append(f"the worths leave {float(worth[1] - worth[0]):.4f} dollars open")
    # The line's own bounds come from the solver's exact worths, and these from printed ones.
    if any(abs(told - each) > Fraction(1, 1000) for told, each in zip(card["usd_a_barrel"], worth)):
        wrong.append(f"the line says {float(card['usd_a_barrel'][0]):.4f}, and it is {float(worth[0]):.4f} to {float(worth[1]):.4f}")
    terms = [(with_it - without) / A_DOLLAR for with_it, without in zip(some, none)]
    for (name, told), term in zip(card["terms_usd"].items(), terms):
        if abs(told - term) > Fraction(1, 1000):
            wrong.append(f"{name} changes {float(term):.2f} dollars, and the line says {float(told):.2f}")
    return wrong, worth


def rounded(ways, parts):
    """The ways with each yield rounded down to one of so many parts of a kilogram."""
    step = MILLION // parts
    return [{**way, "millionths": [part // step * step for part in way["millionths"]]} for way in ways]


def together(line, cards):
    """What does not hold between the line about a parcel and its two cards. The first card decides, and in it a ton of gasoline brings less by its certificates."""
    if [card["decides"] for card in cards] != [True, False] or not cards[0]["prices_are"].startswith("after ") or cards[1]["prices_are"] != "as printed":
        return ["one card decides, after the certificates, and behind it stands one as printed"]
    after, printed = cards
    wrong = []
    own = {"decides", "prices_are", "usd_a_barrel", "terms_usd", "left_of_the_parcels_kg", "binds", "with", "without", "prices", "ends", "parts", "ways"}
    if any(after[name] != printed[name] for name in {*after, *printed} - own):
        wrong.append("the two cards are about different weeks")
    # Where the exact fractions of one card outgrow FORL's numbers, it rounds the yields of that card more coarsely, and says so.
    parts = [card["parts"] for card in cards]
    if any(part < 1 or MILLION % part for part in parts):
        return [*wrong, "a yield is a whole number of parts, and a million is not one of these parts"]
    if any(card["ways"] != rounded(card["ways"], card["parts"]) for card in cards):
        wrong.append("a card has finer yields than it says")
    if rounded(after["ways"], min(parts)) != rounded(printed["ways"], min(parts)):
        wrong.append("the two cards make different things of the oil")
    owes = line["certificates_usd_a_ton_of_gasoline"] * 100
    for less, full in zip([*after["prices"], after["ends"]], [*printed["prices"], printed["ends"]]):
        if less != [price - owes * (tank == GASOLINE) for tank, price in enumerate(full)]:
            wrong.append("the prices of the two cards differ by something else than the certificates")
            break
    if [line["day"], line["barrels"]] != [after["parcel"][0], after["micro_bbl"] // MILLION]:
        wrong.append("the line is about another parcel than its cards")
    if line["ways"] != len(after["ways"]):
        wrong.append("the line counts other ways to run than its cards")
    tried = after["parcel"][0] < TRIED_DAYS and TRIED_HOURS[0] <= Fraction(after["parcel"][1], after["hour_kg"]) <= TRIED_HOURS[1]
    if "no_range" in line:
        if any("sides" in name or "ninety" in name for name in line):
            wrong.append("a line has a range and says that it has none")
        if tried and not line["no_range"].startswith(NO_PRICE):
            wrong.append("there should be a range")
        return wrong
    if not tried:
        wrong.append("nobody tried a range for such a parcel")
    paper, *sides = line["sides_usd_a_barrel"]
    if len(sides) != 2 * MISSES:
        return [*wrong, f"{len(sides)} sides, and there are {MISSES} misses with two each"]
    pairs = list(zip(sides[::2], sides[1::2]))
    middle = paper + sum((up + down) / 2 - paper for up, down in pairs)
    half = WIDTH * math.sqrt(sum(((up - down) / 2) ** 2 for up, down in pairs))
    if abs(paper - sum(after["usd_a_barrel"]) / 2) > Fraction(1, 1000):
        wrong.append("the papers are worth something else on the card that decides")
    told = line["ninety_in_100_usd_a_barrel"]
    if len(told) != 2 or max(abs(told[0] - middle + half), abs(told[1] - middle - half)) > 0.001:
        wrong.append(f"the range runs from {float(middle) - half:.4f} to {float(middle) + half:.4f}")
    return wrong


def main():
    lines = open(sys.argv[1], encoding="utf-8") if len(sys.argv) > 1 else sys.stdin
    found = [read(text) for text in lines if text.strip().startswith("{")]
    # A line about a parcel and two cards, again and again. Whatever else stands there is no reason to look away.
    sets = [found[first:first + 3] for first in range(0, len(found), 3)]
    if not sets or any([len(one), *("terms_usd" in line for line in one)] != [3, False, True, True] for one in sets):
        sys.exit("a line about a parcel and two cards belong together, and something else stands here")
    bad = 0
    for number, (line, *cards) in enumerate(sets, 1):
        for card in cards:
            wrong, worth = judge(card)
            bad += bool(wrong)
            value = "no value" if worth is None else f"worth {float(worth[0]):.4f} to {float(worth[1]):.4f} USD a barrel"
            print(f"parcel {number}, {card['prices_are']}, {value}:", "; ".join(wrong[:3]) or "holds")
        wrong = together(line, cards)
        bad += bool(wrong)
        print(f"parcel {number}, the line and its cards:", "; ".join(wrong) or "hold together")
    print(len(sets), "parcels,", bad, "faults")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
