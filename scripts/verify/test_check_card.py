#!/usr/bin/env python3
"""What `check_card.py` accepts and what it refuses, on a refinery small enough for paper."""
import copy
import json
import pathlib
import subprocess
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import check_card  # noqa: E402

PRICES = [48_000, 45_000, 70_000, 74_000, 71_000, 52_000, 43_000, 9_000]
MILLION = check_card.MILLION


def moves(light, fifth, gasoline, diesel, oil):
    return [f"{kg}/1" for kg in (light, fifth, 0, gasoline, 0, diesel, 0, oil, 0)]


def on_paper(owes=0):
    """Four days, a ton of oil in an hour. A parcel of 9,600 kg goes in as a fifth of the oil of 48 hours. It saves as much crude at 48 cents, and 4,800 kg of
    gasoline at 70 become heavy oil at 43. That makes 3,312 dollars: 55.20 for each of sixty barrels. Where a ton of gasoline OWES some dollars, less of it is lost."""
    prices = [price - 100 * owes * (tank == check_card.GASOLINE) for tank, price in enumerate(PRICES)]
    value = 3_312 + check_card.Fraction(48, 10) * owes
    # A ton of the parcel is worth what makes both ways equally good: 345 dollars. A plan without it needs that worth as well, or heavy oil would count as free.
    worths = [[int(price * MILLION) for price in [*prices, value / 96 * 1000]]] * 2
    usual = moves(48_000, 0, 24_000, 14_400, 7_200)
    held_back = {"steps_that_ran_through": 2, "tank_full_at_the_end_of_steps": {}, "jetty_loaded_all_it_can_in_steps": {}}
    return {
        "prices_are": "after the fuel certificates of 2026" if owes else "as printed", "decides": owes > 0,
        "parcel": [0, 9_600], "specific_gravity": 160 / check_card.WATER_KG, "micro_bbl": 60 * MILLION, "usd_a_barrel": [value / 60, value / 60],
        "terms_usd": dict(zip(check_card.TANKS, [4608, 0, check_card.Fraction(48, 10) * owes - 3360, 0, 0, 0, 2064, 0])),
        "left_of_the_parcels_kg": "0/1", "binds": [held_back, held_back],
        "step_days": 2, "hour_kg": 1000, "parts": MILLION,
        # For a kilogram of the usual crude. In the second way it is four fifths of the oil.
        "ways": [{"way": "light", "heavy": 0, "millionths": [0, 500_000, 0, 300_000, 0, 150_000, 0]},
                 {"way": "fifth", "heavy": 200, "millionths": [0, 500_000, 0, 375_000, 0, 312_500, 0]}],
        "room_kg": [1_000_000] * 8, "opens_kg": [96_000, *[0] * 7], "jetty_kg": [100_000] * 8, "prices": [list(prices) for _ in range(4)], "ends": list(prices),
        "ships": [], "stands": [], "bought": [],
        "without": {"moves": [usual, usual], "worths": worths},
        "with": {"moves": [moves(0, 38_400, 19_200, 14_400, 12_000), usual], "worths": worths},
    }


def about(**change):
    """The line about that parcel. A ton of gasoline owes 100 dollars, so the papers say 63.20. Two misses move that by one and by two dollars, and five by nothing."""
    sides = [63.2, 64.2, 62.2, 65.2, 61.2, *[63.2] * 10]
    half = 1.871 * 5**0.5
    line = {"month": 1, "day": 0, "barrels": 60, "ways": 2, "certificates_usd_a_ton_of_gasoline": 100, "ninety_in_100_usd_a_barrel": [63.2 - half, 63.2 + half], "sides_usd_a_barrel": sides}
    return {**line, **change}


def without_a_range(why, **change):
    line = {name: value for name, value in about(**change).items() if "ninety" not in name and "sides" not in name}
    return {**line, "no_range": why}


def two_cards(coarse=None, fine=None):
    """The two cards of that parcel, the first with yields in tenths of a thousandth. COARSE and FINE change them."""
    cards = [on_paper(100), on_paper()]
    # In millionths these yields end in digits that the first card cannot tell.
    cards[1]["ways"][0]["millionths"][3] = 299_999
    cards[0]["ways"][0]["millionths"][3] = 299_900
    cards[0]["parts"] = 10_000
    for change, card in ((coarse, cards[0]), (fine, cards[1])):
        if change:
            change(card)
    return cards


class Rounding(unittest.TestCase):
    def setUp(self):
        hours, check_card.TRIED_HOURS = check_card.TRIED_HOURS, [9, 60]
        self.addCleanup(setattr, check_card, "TRIED_HOURS", hours)

    def refused(self, why, **change):
        self.assertEqual(check_card.together(about(), two_cards(**change)), [why])

    def test_a_card_may_round_its_yields_more_coarsely_than_the_other(self):
        self.assertEqual(check_card.together(about(), two_cards()), [])

    def test_the_coarse_yield_is_the_fine_one_rounded_down(self):
        for wrong in (299_800, 300_000):
            self.refused("the two cards make different things of the oil", coarse=lambda card, wrong=wrong: card["ways"][0]["millionths"].__setitem__(3, wrong))

    def test_only_the_yields_may_differ(self):
        self.refused("the two cards make different things of the oil", coarse=lambda card: card["ways"][1].update(heavy=300))
        self.refused("the two cards are about different weeks", coarse=lambda card: card.update(hour_kg=1001))

    def test_a_card_does_not_say_that_it_is_coarser_than_it_is(self):
        self.refused("a card has finer yields than it says", fine=lambda card: card.update(parts=100_000))

    def test_parts_that_do_not_make_a_million_are_refused(self):
        for parts in (0, -10, 3, 2 * MILLION):
            self.refused("a yield is a whole number of parts, and a million is not one of these parts", coarse=lambda card, parts=parts: card.update(parts=parts))


class Cards(unittest.TestCase):
    def setUp(self):
        # The parcel on paper lasts 9.6 hours.
        hours, check_card.TRIED_HOURS = check_card.TRIED_HOURS, [9, 60]
        self.addCleanup(setattr, check_card, "TRIED_HOURS", hours)

    def judge(self, change=None):
        card = copy.deepcopy(on_paper())
        if change:
            change(card)
        return check_card.judge(card)

    def test_a_card_on_paper_holds_to_the_last_cent(self):
        self.assertEqual(self.judge(), ([], [check_card.Fraction(552, 10)] * 2))

    def test_bad_worths_loosen_the_bound_and_never_break_it(self):
        card = on_paper()
        best = check_card.bound(card, [card["parcel"]], card["with"])
        for step in range(2):
            for tank in range(9):
                for by in (-10**10, -1, 1, 10**10):
                    other = copy.deepcopy(card["with"])
                    other["worths"][step][tank] += by
                    self.assertGreaterEqual(check_card.bound(card, [card["parcel"]], other), best)

    def test_lies_are_refused(self):
        def put(*path, to):
            def change(card):
                at = card
                for key in path[:-1]:
                    at = at[key]
                at[path[-1]] = to
            return change

        lies = {
            "a dearer barrel": put("usd_a_barrel", to=[56.0, 56.0]),
            "a term that is not there": lambda card: card["terms_usd"].pop("gasoline"),
            "a term that is nothing": put("terms_usd", "gasoline", to=0),
            "more oil than there are hours": put("with", "moves", 0, 1, to="38401/1"),
            "oil out of nothing": put("with", "moves", 0, 7, to="12001/1"),
            "less than nothing": put("with", "moves", 0, 7, to="-1/1"),
            "a step too few": lambda card: card["with"]["moves"].pop(),
            "worths for a step too few": lambda card: card["with"]["worths"].pop(),
            "worths that prove nothing": put("with", "worths", 0, 8, to=10**12),
            "an outage": put("stands", to=[[0, 24]]),
            "a jetty that loads less": put("jetty_kg", 6, to=4_000),
            "a tank with less room": put("room_kg", 0, to=40_000),
            "another price": put("prices", 0, 2, to=71_000),
            "tanks that are worth less at the end": put("ends", 0, to=47_000),
            "a parcel that was bought before": put("bought", to=[[0, 9_600]]),
            "a parcel that lands later": put("parcel", to=[2, 9_600]),
            "a parcel that is run on the day before it lands": put("parcel", to=[1, 9_600]),
            "half the barrels at twice the price": lambda card: card.update(micro_bbl=30 * MILLION, usd_a_barrel=[110.4, 110.4]),
            "no price": put("usd_a_barrel", to=[]),
            "a third bound": put("usd_a_barrel", to=[55.2, 55.2, 99.0]),
            "two terms with each other's names": lambda card: card.update(terms_usd=dict(zip(
                ["crude", "lpg", "heavy-oil", "kerosene", "diesel", "coker-naphtha", "gasoline", "coke"], card["terms_usd"].values()))),
            "oil that is left": put("left_of_the_parcels_kg", to="1/1"),
            "a full tank": put("binds", 1, to={"steps_that_ran_through": 2, "tank_full_at_the_end_of_steps": {"diesel": 1}, "jetty_loaded_all_it_can_in_steps": {}}),
            "a parcel behind the last day": put("parcel", to=[4, 9_600]),
            "a parcel of nothing": put("parcel", to=[0, 0]),
            "a way that makes more than it takes": put("ways", 0, "millionths", 0, to=60_000),
            "a way with nothing but the parcel": put("ways", 1, "heavy", to=1000),
            "days that do not fit the steps": lambda card: card["prices"].pop(),
        }
        for name, change in lies.items():
            with self.subTest(name):
                wrong, _ = self.judge(change)
                self.assertTrue(wrong, name)

    def test_a_number_that_is_none_and_a_name_that_stands_twice_are_refused(self):
        for text in ('{"micro_bbl": NaN}', '{"usd_a_barrel": [99.0, 99.0], "usd_a_barrel": [55.2, 55.2]}'):
            with self.assertRaises(ValueError):
                check_card.read(text)

    def test_a_line_and_its_two_cards_hold_together(self):
        cards = [on_paper(owes=100), on_paper()]
        self.assertEqual(check_card.judge(cards[0]), ([], [check_card.Fraction(632, 10)] * 2))
        self.assertEqual(check_card.together(about(), cards), [])
        self.assertEqual(check_card.together(without_a_range(check_card.NO_PRICE + ": why"), cards), [])
        other = on_paper()
        other["room_kg"][3] = 0
        lies = {
            "the cards the other way round": (about(), cards[::-1]),
            "two that decide": (about(), [cards[0], cards[0]]),
            "other certificates": (about(certificates_usd_a_ton_of_gasoline=99), cards),
            "another day": (about(day=2), cards),
            "another number of barrels": (about(barrels=61), cards),
            "a narrower range": (about(ninety_in_100_usd_a_barrel=[61.0, 65.0]), cards),
            "half a range": (about(ninety_in_100_usd_a_barrel=[about()["ninety_in_100_usd_a_barrel"][0]]), cards),
            "papers that are worth something else": (about(sides_usd_a_barrel=[64.0, *about()["sides_usd_a_barrel"][1:]]), cards),
            "a range of the papers alone": (about(sides_usd_a_barrel=[63.2], ninety_in_100_usd_a_barrel=[63.2, 63.2]), cards),
            "a side without its other": (about(sides_usd_a_barrel=about()["sides_usd_a_barrel"][:-1]), cards),
            "another number of ways": (about(ways=3), cards),
            "no range, and no good reason": (without_a_range("why"), cards),
            "no range and yet one": (about(no_range=check_card.NO_PRICE), cards),
            "cards about different weeks": (about(), [cards[0], other]),
        }
        for name, (line, some) in lies.items():
            with self.subTest(name):
                self.assertTrue(check_card.together(line, some), name)
        check_card.TRIED_HOURS = [40, 60]
        self.assertTrue(check_card.together(about(), cards), "a range that nobody tried")
        self.assertEqual(check_card.together(without_a_range("why"), cards), [])

    def test_no_line_is_passed_over(self):
        def run(*lines):
            text = "\n".join(line if isinstance(line, str) else json.dumps(line, default=float) for line in lines)
            return subprocess.run([sys.executable, "-I", "-B", check_card.__file__], input=text, capture_output=True, text=True).returncode

        good = [without_a_range("too small"), on_paper(owes=100), on_paper()]
        bad = [good[0], on_paper(owes=100), {**on_paper(), "usd_a_barrel": [99.0, 99.0]}]
        misspelt = {("terms_USD" if name == "terms_usd" else name): value for name, value in bad[2].items()}
        self.assertEqual(run(*good, *good, "lane=synthetic gate_eligible=false"), 0)
        self.assertNotEqual(run(), 0)
        self.assertNotEqual(run(*good[1:]), 0)
        self.assertNotEqual(run(*good, *bad), 0)
        self.assertNotEqual(run(*good, *bad[:2], "  " + json.dumps(bad[2], default=float)), 0)
        self.assertNotEqual(run(*good, *bad[:2], misspelt), 0)


if __name__ == "__main__":
    unittest.main()
