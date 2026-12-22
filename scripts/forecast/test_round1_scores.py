#!/usr/bin/env python3
"""RC-06: the results page repeats the ledger's scores, shows the misses and claims nothing more."""
import copy
import json
import pathlib
import unittest
from fractions import Fraction

import round1_scores as rs

ROOT = pathlib.Path(__file__).resolve().parents[2]
LEDGER = ROOT / "forecasts/wk0"
CARD = ROOT / "evidence/RC-06/scorecard.json"


class RoundOneScores(unittest.TestCase):
    def setUp(self):
        self.card = json.loads(CARD.read_text(encoding="utf-8"))

    def test_a_score_worked_by_hand(self):
        # Quantiles 0.25, 0.5 and 0.75 at 0, 2 and 4, so F rises by 1/8 per unit between the point masses.
        # Outcome 2: the integral of F^2 over [0, 2] is (1/16 + 1/8 + 1/4) * 2/3 = 7/24, and 7/24 again above it.
        self.assertEqual(rs.crps(["0.25", "0.5", "0.75"], ["0", "2", "4"], "2"), Fraction(7, 12))
        # Outcome -1 adds one unit of (1 - 0)^2 below the first quantile, then the integral of (1 - F)^2 over [0, 4].
        self.assertEqual(rs.crps(["0.25", "0.5", "0.75"], ["0", "2", "4"], "-1"), 1 + Fraction(13, 12))

    def test_a_point_forecast_scores_its_absolute_error(self):
        self.assertEqual(rs.crps(["0.05", "0.95"], ["10", "10"], "7"), 3)

    def test_the_page_on_disk_is_what_the_scorecard_gives(self):
        page = (ROOT / "docs/forecast/round_1_results.md").read_text(encoding="utf-8")
        self.assertEqual(rs.page(self.card, LEDGER), page)

    def test_every_question_and_every_miss_is_on_the_page(self):
        page = rs.page(self.card, LEDGER)
        data = rs.rows(self.card, LEDGER)
        self.assertEqual(len(data), 14)
        for r in data:
            self.assertIn(rs.label(r["question"]), page)
        misses = page.split("## The misses")[1].split("##")[0]
        self.assertIn("PADD5 utilization", misses)
        self.assertIn("One week is one observation", page)
        self.assertIn("no claim of skill or calibration", page)

    def test_an_altered_score_is_refused(self):
        card = copy.deepcopy(self.card)
        scored = next(r for r in card["registrations"] if "crps" in r)
        scored["crps"] = "0.5"
        with self.assertRaises(ValueError):
            rs.page(card, LEDGER)

    def test_an_altered_outcome_is_refused(self):
        card = copy.deepcopy(self.card)
        next(r for r in card["registrations"] if "crps" in r)["observed"] = "99.9"
        with self.assertRaises(ValueError):
            rs.page(card, LEDGER)


if __name__ == "__main__":
    unittest.main()
