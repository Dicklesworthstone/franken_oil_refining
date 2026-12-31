#!/usr/bin/env python3
"""RC-25: independent score check. The two scorers agree on what is stored, and the comparison would have noticed if not."""
import copy
import json
import pathlib
import sys
import unittest
from fractions import Fraction

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import compare_scores

ROOT = HERE.parent.parent
LEDGER = ROOT / "forecasts/wk0"
CARD = json.loads((ROOT / "evidence/RC-06/scorecard.json").read_text(encoding="utf-8"))
SECOND = [json.loads(line) for line in (ROOT / "evidence/RC-25/second_scores.jsonl").read_text(encoding="utf-8").splitlines()]


def differences(card, second):
    return [(r["question"], r["what"]) for r in compare_scores.compare(card, second, LEDGER) if r["verdict"] != "equal"]


class Comparison(unittest.TestCase):
    def setUp(self):
        self.card, self.second = copy.deepcopy(CARD), copy.deepcopy(SECOND)
        self.line = next(line for line in self.second if line.get("status") != "pending" and "qid" in line)
        self.qid = self.line["qid"]

    def test_the_stored_scores_agree(self):
        self.assertEqual(differences(self.card, self.second), [])

    def test_a_loss_that_differs_beyond_the_printed_digits_is_noticed(self):
        loss = Fraction(self.line["forecast"]["loss"]) + Fraction(1, 10**40)
        self.line["forecast"]["loss"] = f"{loss.numerator}/{loss.denominator}"
        self.assertEqual(differences(self.card, self.second), [(self.qid, "forecast")])

    def test_a_published_digit_that_differs_is_noticed(self):
        row = next(r for r in self.card["registrations"] if r["question"] == self.qid)
        row["crps"] = row["crps"][:-1] + ("1" if row["crps"][-1] != "1" else "2")
        self.assertEqual(differences(self.card, self.second), [(self.qid, "forecast")])

    def test_another_outcome_or_baseline_is_noticed(self):
        self.line["outcome"] = "1.0"
        first, other = sorted(self.line["baselines"])
        ids = self.line["baselines"]
        ids[first]["id"], ids[other]["id"] = ids[other]["id"], ids[first]["id"]
        found = differences(self.card, self.second)
        self.assertIn((self.qid, "outcome"), found)
        self.assertIn((self.qid, first + " registration"), found)

    def test_a_question_that_only_one_of_them_scores_is_noticed(self):
        self.second.remove(self.line)
        self.assertIn(("all", "scored"), differences(self.card, self.second))

    def test_a_mean_that_differs_is_noticed(self):
        line = next(line for line in self.second if "qid" not in line)
        line["mean_forecast_loss"] = "1/3"
        self.assertTrue(all(q == line["family"] for q, _ in differences(self.card, self.second)))
        self.assertTrue(differences(self.card, self.second))


if __name__ == "__main__":
    unittest.main()
