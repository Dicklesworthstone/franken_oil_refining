#!/usr/bin/env python3
"""RC-07: the claim rule against known answers, a fine grid of outcomes, and simulated years without skill."""
import os
import random
import unittest
from concurrent.futures import ProcessPoolExecutor
from decimal import Decimal
from fractions import Fraction as F

import standing_claim as claim
import standing_claim_power as power
from round1_scores import crps

LEVELS = [str(Decimal(n) / 100) for n in range(5, 100, 5)]


def grid(rng, low=60, high=140):
    """A registered distribution: 19 values in order, now and then with a point mass inside."""
    values = sorted(Decimal(rng.randrange(low * 10, high * 10)) / 10 for _ in range(19))
    if rng.random() < 0.3:
        at = rng.randrange(18)
        values[at + 1] = values[at]
    return LEVELS, [str(v) for v in values]


class Rule(unittest.TestCase):
    def test_known_answers(self):
        # Two uniform distributions, [0, 1] and [1, 2], with a mass of nothing at the ends.
        low, high = (["0", "1"], ["0", "1"]), (["0", "1"], ["1", "2"])
        # Their scores differ by the distance of the means at either end, and by nothing where they cross.
        self.assertEqual(claim.most_lost(low, high), 1)
        self.assertEqual(claim.score(low, high, "0"), 1)
        self.assertEqual(claim.score(low, high, "2"), -1)
        self.assertEqual(claim.score(low, high, "1"), 0)
        # A narrow forecast inside a wide baseline loses most at the far ends.
        narrow, wide = (["0", "1"], ["4", "6"]), (["0", "1"], ["0", "10"])
        at_the_end = crps(*narrow, "0") - crps(*wide, "0")
        self.assertEqual(at_the_end, F(14, 3) - F(10, 3))
        self.assertEqual(claim.most_lost(narrow, wide), at_the_end)
        self.assertEqual(claim.score(narrow, wide, "0"), -1)
        self.assertGreater(claim.score(narrow, wide, "5"), 0)
        self.assertEqual(claim.score(wide, wide, "3"), 0)

    def test_wealth_by_hand(self):
        self.assertEqual(claim.wealth([]), 1)
        self.assertEqual(claim.wealth([F(1)]), F(3, 2))  # the stakes average one half
        self.assertEqual(claim.wealth([F(-1)]), F(1, 2))
        squares = sum((1 + F(n, 20)) ** 2 for n in range(1, 20)) / 19
        self.assertEqual(claim.wealth([F(1), F(1)]), squares)
        # Two accounts take turns, and a week without a round shifts nobody.
        paths = claim.accounts([(0, F(1)), (1, F(-1)), (3, F(-1)), (2, F(1))])
        self.assertEqual(paths, {0: [F(3, 2), squares], 1: [F(1, 2), sum((1 - F(n, 20)) ** 2 for n in range(1, 20)) / 19]})
        self.assertEqual(claim.REACH, 40)

    def test_a_claim_needs_forty_in_one_account_and_then_stands(self):
        wins = next(n for n in range(1, 40) if claim.wealth([F(1, 2)] * n) >= 40)
        rounds = [(2 * n, F(1, 2)) for n in range(wins)]
        self.assertTrue(claim.claimed(rounds))
        self.assertFalse(claim.claimed(rounds[:-1]))
        # The same scores spread over both accounts are not enough, and a loss after the claim does not undo it.
        self.assertFalse(claim.claimed([(n, F(1, 2)) for n in range(wins)]))
        self.assertTrue(claim.claimed(rounds + [(2 * wins, F(-1))]))

    def test_the_scale_is_the_largest_loss_on_a_fine_grid_of_outcomes(self):
        rng = random.Random(20261228)
        for _ in range(1000):
            forecast, baseline = grid(rng), grid(rng)
            exact = claim.most_lost(forecast, baseline)
            f = [float(v) for v in forecast[1]]
            g = [float(v) for v in baseline[1]]
            low, high = min(f[0], g[0]), max(f[-1], g[-1])
            scanned = max(power.grid_crps(f, y) - power.grid_crps(g, y)
                          for y in (low - 1 + (high - low + 2) * n / 400 for n in range(401)))
            step = (high - low + 2) / 400
            # The difference moves by at most 2 for each unit of the outcome, so no grid point can miss it by more.
            self.assertGreaterEqual(float(exact) + 1e-9, scanned)
            self.assertLessEqual(float(exact), scanned + 2 * step)
            self.assertGreater(exact, 0)

    def test_no_outcome_scores_below_minus_one(self):
        rng = random.Random(7)
        for _ in range(200):
            forecast, baseline = grid(rng), grid(rng)
            lost = claim.losses(forecast, baseline)
            # The running sum gives exactly what the two scores give, one outcome at a time.
            self.assertEqual(lost, {y: crps(*forecast, y) - crps(*baseline, y) for y in lost})
            self.assertEqual(min(claim.score(forecast, baseline, y, max(lost.values())) for y in lost), -1)
            for y in (0, 1, 10**6):
                self.assertGreaterEqual(claim.score(forecast, baseline, y), -1)


class WithoutSkill(unittest.TestCase):
    """Watched every week for 104 weeks, the rule may claim in at most 5% of years without skill."""

    RUNS = 10_000
    CASES = {"one open round": dict(open_rounds=1, accounts=1),
             "two linked rounds, two accounts": dict(open_rounds=2, accounts=2),
             "three linked rounds, three accounts": dict(open_rounds=3, accounts=3),
             "planted: two linked rounds, one account": dict(open_rounds=2, accounts=1),
             "planted: the worst rounds left out": dict(open_rounds=1, accounts=1, drop_worst=0.25)}

    @classmethod
    def setUpClass(cls):
        with ProcessPoolExecutor(min(len(cls.CASES), os.cpu_count() or 1)) as pool:
            asked = {name: pool.submit(power.false_claims, runs=cls.RUNS, weeks=104, seed=20261228, **case)
                     for name, case in cls.CASES.items()}
            cls.rate = {name: job.result() for name, job in asked.items()}
        cls.allowed = 0.05 + 3 * (0.05 * 0.95 / cls.RUNS) ** 0.5

    def test_the_rule_seldom_claims_without_skill(self):
        for name, rate in self.rate.items():
            if not name.startswith("planted"):
                with self.subTest(name):
                    self.assertLessEqual(rate, self.allowed)

    def test_planted_one_account_for_linked_rounds_breaks_the_limit(self):
        # The fault that the second account exists for. If this passes, the simulation cannot see it.
        self.assertGreater(self.rate["planted: two linked rounds, one account"], self.allowed)

    def test_planted_dropping_the_missed_outcomes_breaks_the_limit(self):
        # Whoever leaves out the losing rounds claims skill nearly every year.
        self.assertGreater(self.rate["planted: the worst rounds left out"], 0.5)


if __name__ == "__main__":
    unittest.main()
