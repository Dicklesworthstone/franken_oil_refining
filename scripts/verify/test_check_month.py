"""check_month.py, held against months that are made up here: no FORL, no file. Players with dice play them by the rules, and no list of worths, however bad, may
prove a bound that one of them passes. Then lies are planted one at a time, and each has to be found."""
import copy
import os
import random
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import check_month
from check_month import TON

SHIP, ROOM, JETTY = 120, 120, 60


def month(dice, days):
    """A small refinery with a crude, two products and three settings, and nothing done yet."""
    crude = dice.randrange(100, 900) * TON + dice.randrange(TON)
    usual = [48_000, dice.randrange(40_000, 90_000), dice.randrange(9_000, 70_000)]
    settings = []
    for number in range(3):
        first = crude * dice.randrange(30, 60) // 100
        settings.append({"setting": str(number), "wear_cents_h": dice.randrange(0, 40_000), "makes_fg_h": [first, crude * dice.randrange(80, 97) // 100 - first]})
    makes = [0, *settings[0]["makes_fg_h"]]
    tanks = [{"name": "crude", "room_fg": 264 * crude, "opens_fg": SHIP * crude}]
    tanks += [{"name": str(k), "room_fg": ROOM * makes[k], "opens_fg": 48 * makes[k]} for k in (1, 2)]
    prices = [[price * dice.randrange(800, 1200) // 1000 for price in usual] for _ in range(days)]
    ships = [[(3 + 5 * k) * 24 + dice.randrange(49), SHIP] for k in range(days)]
    return {
        "proof": 1, "manager": "dice", "usual": usual, "crude_fg_h": crude, "tanks": tanks, "jetty_fg": [JETTY * fg for fg in makes], "settings": settings,
        "prices": prices, "ships": [ship for ship in ships if ship[0] < 24 * days], "ran": [], "sold": [], "landed": [],
        "worths": [[usual[0], usual[1], usual[2], 0] for _ in range(2 * days)], "most_cents": 0,
    }


def play(m, dice, eager):
    """Plays by the rules, one hour at a time. An eager player sells dear and never stands of its own will."""
    held = [tank["opens_fg"] for tank in m["tanks"]]
    room = [tank["room_fg"] for tank in m["tanks"]]
    ships = dict(map(tuple, m["ships"]))
    for hour in range(24 * len(m["prices"])):
        if hour in ships:
            lands = min(ships[hour], (room[0] - held[0]) // m["crude_fg_h"])
            held[0] += lands * m["crude_fg_h"]
            m["landed"].append([hour, lands])
        if hour % 24 == 0:
            setting = dice.randrange(3)
            for tank in (1, 2):
                dear = m["prices"][hour // 24][tank] > m["usual"][tank]
                fg = min(held[tank], m["jetty_fg"][tank]) * (100 * dear if eager else dice.randrange(101)) // 100
                if fg:
                    m["sold"].append([hour, tank, fg])
                    held[tank] -= fg
        makes = m["settings"][setting]["makes_fg_h"]
        runs = held[0] >= m["crude_fg_h"] and all(held[k] + makes[k - 1] <= room[k] for k in (1, 2)) and (eager or dice.random() < 0.8)
        m["ran"].append([hour, 1, setting, int(runs)])
        if runs:
            held[0] -= m["crude_fg_h"]
            held = [held[0], *(held[k] + makes[k - 1] for k in (1, 2))]
    wrong, money, m["earned_cents"] = check_month.replay(m)
    m["most_cents"] = check_month.cents(check_month.bound(m))
    # Whoever may let the refinery stand can do more than the game allows, and the bound has to hold for them too.
    return [one for one in wrong if eager or "fit" not in one], money


def random_worths(m, dice):
    wild = dice.choice([0, 100, 3_000, 60_000])
    return [[worth + dice.randrange(-wild, wild + 1) for worth in step] for step in m["worths"]]


class CheckMonth(unittest.TestCase):
    def test_no_list_of_worths_proves_a_bound_that_a_player_passes(self):
        nearest = 0
        for seed in range(300):
            dice = random.Random(seed)
            m = month(dice, dice.randrange(1, 14))
            m["worths"] = random_worths(m, dice)
            wrong, money = play(m, dice, eager=seed % 2 == 0)
            self.assertEqual(wrong, [], seed)
            self.assertLessEqual(money, check_month.bound(m), seed)
            nearest = max(nearest, money / max(1, check_month.bound(m)))
        # The test would say nothing if every bound were far away.
        self.assertGreater(nearest, 0.6)

    def test_the_bound_is_met_when_there_is_only_one_thing_to_do(self):
        m = month(random.Random(5), 2)
        # Dear on the first morning, so all is sold that the jetty loads. What is made later counts the last morning's price, sold or not.
        m["settings"], m["prices"] = m["settings"][:1], [[48_000, 90_000, 70_000], [47_000, 80_000, 65_000]]
        m["settings"][0]["wear_cents_h"] = 0
        for tank in (1, 2):
            m["tanks"][tank]["opens_fg"] = m["jetty_fg"][tank]
        m["worths"] = [[*m["prices"][1], 0] for _ in range(4)]
        m["sold"] = [[0, tank, m["jetty_fg"][tank]] for tank in (1, 2)]
        m["ran"] = [[0, 24, 0, 24], [24, 24, 0, 24]]
        for sold_on_the_last_morning in (0, 7, 24):
            m["sold"][2:] = [[24, tank, m["settings"][0]["makes_fg_h"][tank - 1] * sold_on_the_last_morning] for tank in (1, 2)]
            wrong, money, told = check_month.replay(m)
            self.assertEqual(wrong, [])
            self.assertEqual(money, check_month.bound(m))
            self.assertLessEqual(abs(told - money // TON), 2)

    def test_ships_too_close_together_are_refused(self):
        # With a ship each day crude stays behind although the refinery never stands. These worths would then prove less than nothing for a month that earns well.
        m = month(random.Random(5), 30)
        m["ships"] = [[24 * day + 1, SHIP] for day in range(30)]
        m["worths"] = [[0, *m["usual"][1:], 60_000] for _ in range(60)]
        with self.assertRaisesRegex(ValueError, "never stood"):
            check_month.bound(m)
        # As close as they may come: whoever runs all the time has just enough room for each.
        close = month(random.Random(5), 30)
        close["ships"] = [[hour, SHIP] for hour in range(0, 720, SHIP)]
        check_month.bound(close)
        close["tanks"][0]["room_fg"] = close["tanks"][0]["opens_fg"] + SHIP * close["crude_fg_h"]
        check_month.bound(close)
        close["tanks"][0]["room_fg"] -= 1
        with self.assertRaises(ValueError):
            check_month.bound(close)

    def test_every_lie_is_found(self):
        dice = random.Random(11)
        honest = month(dice, 12)
        play(honest, dice, eager=True)
        self.assertEqual(check_month.judge(honest)[0], [])
        self.assertTrue(honest["sold"] and len(honest["landed"]) == 2)

        def more_sold(m):
            m["sold"][0][2] += 10**15

        def a_sale_is_missing(m):
            m["sold"].pop()

        def earned_a_cent_more(m):
            m["earned_cents"] += 1

        def a_better_price(m):
            m["prices"][m["sold"][0][0] // 24][m["sold"][0][1]] += 1

        def a_longer_day(m):
            m["ran"][3][1] += 1

        def a_run_twice(m):
            m["ran"].append(m["ran"][5])

        def crude_left_behind(m):
            m["landed"][0][1] -= 1

        def a_run_over_a_ship(m):
            at = next(k for k, ran in enumerate(m["ran"]) if ran[0] + 1 == m["ships"][0][0] and ran[0] % 24 < 22)
            m["ran"][at][1] += 1
            del m["ran"][at + 1]

        def a_ship_unseen(m):
            m["landed"].pop()

        def bought_cheap(m):
            # A sale of less than nothing in the cheapest morning, given back at the end at the last one's price.
            day = min(range(12), key=lambda day: m["prices"][day][1])
            m["sold"].append([24 * day, 1, -m["tanks"][1]["opens_fg"] // 100])
            m["earned_cents"] = check_month.replay(m)[2]

        def the_tanks_count_the_usual_prices(m):
            # The rule until RC-48, which paid whoever filled the tanks in a cheap last week.
            last, m["prices"][-1] = m["prices"][-1], m["usual"]
            sales = sum(fg * (last[tank] - m["usual"][tank]) for at, tank, fg in m["sold"] if at // 24 == 11)
            m["earned_cents"] = check_month.replay(m)[2] + sales // TON
            m["prices"][-1] = last

        def sold_before_the_month(m):
            m["tanks"][1]["room_fg"] *= 9
            m["sold"].insert(0, [-24, 1, m["jetty_fg"][1] // 9])
            m["earned_cents"] = check_month.replay(m)[2]

        def a_second_jetty(m):
            first = next(sold for sold in m["sold"] if sold[1] == 2)
            first[2] -= first[2] // 2
            m["sold"].append([first[0], -1, first[2]])
            m["earned_cents"] = check_month.replay(m)[2]

        def full_before_it_began(m):
            m["tanks"][1]["opens_fg"] = m["tanks"][1]["room_fg"] + 1

        def crude_for_a_ship_that_never_came(m):
            # Crude goes back over the side on the dearest day, and is paid for.
            day = max(range(12), key=lambda day: m["prices"][day][0])
            m["landed"].append([24 * day + 1, -1])
            m["earned_cents"] = check_month.replay(m)[2]

        def a_ship_twice(m):
            # In a tank that has room for both.
            m["tanks"][0]["room_fg"] *= 2
            m["ships"].insert(1, m["ships"][0])

        def a_ship_that_takes_crude_away(m):
            m["ships"].append([285, -100])
            m["landed"].append([285, -100])
            m["earned_cents"], m["most_cents"] = check_month.replay(m)[2], 10**12

        def stood_by_choice(m):
            next(ran for ran in reversed(m["ran"]) if ran[3])[3] = 0
            m["earned_cents"] = check_month.replay(m)[2]

        def the_last_day_is_not_told(m):
            m["ran"] = [ran for ran in m["ran"] if ran[0] < 24 * 11]
            m["earned_cents"] = check_month.replay(m)[2]

        def another_setting_at_noon(m):
            for ran in m["ran"][12:24]:
                ran[2] = (ran[2] + 1) % 3
            m["earned_cents"] = check_month.replay(m)[2]

        def a_setting_from_the_end_of_the_list(m):
            for ran in m["ran"]:
                ran[2] -= 3

        def a_day_that_the_month_has_not(m):
            m["sold"].append([24 * 12, 1, 1])

        def a_lower_ceiling(m):
            m["most_cents"] -= 1

        def a_worth_too_few(m):
            m["worths"].pop()

        def oil_from_nowhere(m):
            m["settings"][m["ran"][0][2]]["makes_fg_h"][0] += m["crude_fg_h"]

        def a_tank_too_small(m):
            m["tanks"][1]["room_fg"] //= 4

        # Each lie, and words that have to stand in one of the reasons for which it is refused.
        lies = {
            more_sold: "nobody can", a_sale_is_missing: "the moves earn", earned_a_cent_more: "the moves earn", a_better_price: "the moves earn",
            a_longer_day: "told twice", a_run_twice: "told twice", a_run_over_a_ship: "go on over a ship", crude_left_behind: "of crude land",
            a_ship_unseen: "ships that nobody saw", bought_cheap: "nobody can", sold_before_the_month: "nobody can", a_second_jetty: "nobody can",
            full_before_it_began: "opens with", crude_for_a_ship_that_never_came: "there is no ship", a_ship_twice: "two ships in one hour",
            a_ship_that_takes_crude_away: "cannot be", stood_by_choice: "fit", the_last_day_is_not_told: "told until",
            another_setting_at_noon: "it is no morning", a_setting_from_the_end_of_the_list: "no setting", a_day_that_the_month_has_not: "nobody can",
            a_lower_ceiling: "prove only", a_worth_too_few: "a list of worths", oil_from_nowhere: "fit", a_tank_too_small: "opens with",
            the_tanks_count_the_usual_prices: "the moves earn",
        }
        for lie, words in lies.items():
            m = copy.deepcopy(honest)
            lie(m)
            wrong = check_month.judge(m)[0]
            with self.subTest(lie=lie.__name__):
                self.assertTrue(any(words in one for one in wrong), wrong[:3])

    def test_only_whole_numbers_are_read(self):
        self.assertEqual(check_month.read('{"earned_cents": 5}'), {"earned_cents": 5})
        for text in ("NaN", "Infinity", "-Infinity", "5.0", "1e400"):
            with self.subTest(text=text), self.assertRaises(ValueError):
                check_month.read(f'{{"earned_cents": {text}}}')


if __name__ == "__main__":
    unittest.main()
