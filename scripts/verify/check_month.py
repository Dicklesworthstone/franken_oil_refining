#!/usr/bin/env python3
"""check_month.py [FILE]: checks a month at the refinery without FORL. It reads what `refinery_month proof` prints, one month a line.

Python's own library is all it needs, and every number is a whole one: femtograms, cents for a ton, hours. Money is counted in femtograms times cents for
a ton, and 10^21 of those are a cent. A month's line holds its facts (prices, ships, tanks, what an hour under each setting makes), what was done in it, and
a list of worths: what a ton in each tank shall count at the end of each morning's sales and at the end of each day.

1. The month is played again from what was done, by the rules of the game. Every hour is told, each ship lands once and as much of it as finds room, a setting changes only
   in the morning, and the refinery runs as many hours as its crude and the room in its tanks allow. No tank may run dry or over, no morning may sell more than the jetty
   loads, and the money has to be what the line says, to the cent. At the end a ton in a tank counts the last morning's price, and what the tanks held at first is taken off at
   the same prices.

2. The most that anybody could have earned. Take the worths as given, wherever they come from. Whatever a player does, each step moves oil at those worths:

   - A morning's sale of a ton earns its price and gives up its worth. So a morning earns at most the jetty's load times (price - worth), or nothing.
   - An hour runs under one setting, or the refinery stands. It earns at most the best of these: the worth of what it makes, less that of the crude and the
     catalyst's wear.
   - A ton that stays in a tank from one step to the next earns the difference between two worths, and a tank holds at most its room.
   - A ship's crude is paid and counts its worth. Crude stays on the ship only when its tank is full, and that needs hours in which the refinery stood: an hour
     of standing is a stock of its own, with a worth of its own, that crude left on a ship uses up. This is so only while the ships come no closer together than
     a refinery that never stands can make room for. A line whose ships do is refused, because for such a line the bound could be too low.

   Added up over the month these are a bound for everybody, for any list of worths, and also for whoever could let the refinery stand or change its setting at any hour. Bad worths give a high bound, never a wrong one: nobody has to trust
   whoever wrote the list. The bound holds for the settings on the line and for this month's prices, ships and tanks."""
import json
import sys

TON = 10**21  # fg


def cents(money):
    """Rounded up to a whole cent."""
    return -(-money // TON)


def dollars(whole):
    return f"{'-' if whole < 0 else ''}{abs(whole) // 100}.{abs(whole) % 100:02d}"


def read(text):
    """A line, if it holds whole numbers only. `NaN` would pass every comparison below."""
    def refuse(number):
        raise ValueError(f"{number} is no whole number")
    return json.loads(text, parse_float=refuse, parse_constant=refuse)


def replay(m):
    """The month once more, from its moves alone. Returns what is wrong, what was earned in femtograms times cents for a ton, and the same as the month tells it,
    which rounds three sums to a cent: what it sold, what its crude cost, and what its tanks gained."""
    held = [tank["opens_fg"] for tank in m["tanks"]]
    crude, room, end = m["crude_fg_h"], [tank["room_fg"] for tank in m["tanks"]], 24 * len(m["prices"])
    wrong = [f"tank {tank} opens with {fg} fg" for tank, fg in enumerate(held) if not 0 <= fg <= room[tank]]
    opened, sales, paid, wear = list(held), 0, 0, 0
    lands = {hour: hours for hour, hours in m["ships"]}
    if len(lands) < len(m["ships"]):
        wrong.append("two ships in one hour")
    loaded, free, last = {}, 0, None
    moves = [(at + of, 0, (at, of, setting, hours)) for at, of, setting, hours in m["ran"]]
    moves += [(at, 1, hours) for at, hours in m["landed"]] + [(at, 2, (tank, fg)) for at, tank, fg in m["sold"]]
    for at, kind, what in sorted(moves):
        day = at // 24
        if kind == 0:
            start, of, setting, hours = what
            if start != free or of < 1 or start // 24 != (at - 1) // 24 or any(start < hour < at for hour, _ in m["ships"]):
                wrong.append(f"hour {start}: the hours from {free} on are told twice or not at all, or go on over a ship or a morning")
            if not 0 <= setting < len(m["settings"]):
                return [*wrong, f"hour {start}: no setting {setting}"], 0, 0
            if start % 24 and setting != last:
                wrong.append(f"hour {start}: another setting, and it is no morning")
            free, last, makes = at, setting, m["settings"][setting]["makes_fg_h"]
            fits = min([of, held[0] // crude, *((room[tank] - held[tank]) // max(1, fg) for tank, fg in enumerate(makes, 1))])
            if hours != fits:
                wrong.append(f"hour {start}: the refinery runs {hours} hours of {of}, and {fits} fit")
            held[0] -= crude * hours
            for tank, fg in enumerate(makes, 1):
                held[tank] += fg * hours
            wear += m["settings"][setting]["wear_cents_h"] * hours
        elif kind == 1:
            # What finds room lands, in whole hours of crude. The rest stays on the ship.
            if at not in lands:
                return [*wrong, f"hour {at}: crude lands, and there is no ship"], 0, 0
            if what != min(lands.pop(at), (room[0] - held[0]) // crude):
                wrong.append(f"hour {at}: {what} hours of crude land")
            held[0] += crude * what
            paid += crude * what * m["prices"][day][0]
        else:
            tank, fg = what
            if at % 24 or not 0 <= at < end or not 0 < tank < len(held):
                return [*wrong, f"hour {at}: a sale from tank {tank}, which nobody can"], 0, 0
            loaded[day, tank] = loaded.get((day, tank), 0) + fg
            if fg < 0 or loaded[day, tank] > m["jetty_fg"][tank]:
                wrong.append(f"hour {at}: {fg} fg sold from tank {tank}, which nobody can")
            held[tank] -= fg
            sales += fg * m["prices"][day][tank]
        wrong += [f"hour {at}: tank {tank} holds {fg} fg" for tank, fg in enumerate(held) if not 0 <= fg <= room[tank]]
    if lands:
        wrong.append(f"ships that nobody saw: {sorted(lands)}")
    if free != end:
        wrong.append(f"the hours are told until {free}, and the month has {end}")
    grew = sum((now - first) * price for now, first, price in zip(held, opened, m["prices"][-1]))
    told = sales // TON - paid // TON + (grew // TON if grew >= 0 else -(-grew // TON)) - wear
    return wrong, sales - paid + grew - wear * TON, told


def bound(m):
    """What nobody can pass, by the worths on the line."""
    tanks, days = len(m["tanks"]), len(m["prices"])
    crude, worth = m["crude_fg_h"], m["worths"]
    if len(worth) != 2 * days or any(len(step) != tanks + 1 for step in worth):
        raise ValueError("a list of worths for each morning and each day, and one worth more than there are tanks")
    ships, sent = [0] * days, m["tanks"][0]["opens_fg"]
    for hour, hours in sorted(m["ships"]):
        if not 0 <= hour < 24 * days or hours < 1:
            raise ValueError(f"a ship with {hours} hours of crude at hour {hour}, which cannot be")
        ships[hour // 24] += crude * hours
        sent += crude * hours
        if sent - crude * hour > m["tanks"][0]["room_fg"]:
            raise ValueError(f"the ship of hour {hour} could find the crude tank full although the refinery never stood: for such ships this proves nothing")
    # What the refinery can have stood at most, as crude that it did not take.
    room = [tank["room_fg"] for tank in m["tanks"]] + [24 * days * crude]
    # What the tanks hold at first counts its first worth, and it is paid as what they hold at the end is sold: at the last morning's prices.
    total = sum(tank["opens_fg"] * (first - price) for tank, first, price in zip(m["tanks"], worth[0], m["prices"][-1]))
    ends = [*m["prices"][-1], 0]
    for day, prices in enumerate(m["prices"]):
        morning, evening = worth[2 * day], worth[2 * day + 1]
        for tank in range(1, tanks):
            total += max(0, prices[tank] - morning[tank]) * m["jetty_fg"][tank]
        hour = [evening[tanks] * crude]
        for setting in m["settings"]:
            made = sum(fg * each for fg, each in zip(setting["makes_fg_h"], evening[1:tanks]))
            hour.append(made - evening[0] * crude - setting["wear_cents_h"] * TON)
        total += 24 * max(hour)
        total += ships[day] * (evening[0] - prices[0])
        total += ships[day] * max(0, prices[0] - evening[0] - evening[tanks])
        later = worth[2 * day + 2] if day + 1 < days else ends
        for tank, most in enumerate(room):
            total += max(0, evening[tank] - morning[tank]) * most + max(0, later[tank] - evening[tank]) * most
    return total


def judge(m):
    """What does not hold, what was earned, and what nobody can pass in whole cents."""
    try:
        most = cents(bound(m))
    except ValueError as why:
        return [str(why)], 0, None
    wrong, earned, told = replay(m)
    if told != m["earned_cents"]:
        wrong.append(f"the moves earn {dollars(told)}")
    if most > m["most_cents"]:
        wrong.append(f"the worths prove only {dollars(most)}")
    if earned > most * TON:
        wrong.append("it earned more than anybody could: one of the two is wrong")
    return wrong, earned, most


def main():
    lines = open(sys.argv[1], encoding="utf-8") if len(sys.argv) > 1 else sys.stdin
    months = bad = 0
    for text in lines:
        if not text.startswith("{"):
            continue
        m = read(text)
        if "worths" not in m:
            continue
        months += 1
        wrong, earned, most = judge(m)
        bad += bool(wrong)
        share = f" ({100 * earned / (most * TON):.1f}%)" if most and most > 0 else ""
        ceiling = "nobody knows what" if most is None else dollars(most)
        print(f"month {m['proof']}, {m['manager']}: earned {dollars(m['earned_cents'])} of at most {ceiling} USD{share}:", "; ".join(wrong[:3]) or "holds")
    print(months, "months,", bad, "do not hold")
    sys.exit(1 if bad or not months else 0)


if __name__ == "__main__":
    main()
