#!/usr/bin/env python3
"""RC-07: the weekly line (`weekly_change.py`). It looks at nothing after its anchor, its coefficients solve their own equations exactly, and only a
question that names it gets it."""
import datetime as dt
from decimal import Decimal
from fractions import Fraction
import json
from pathlib import Path
import random
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))

import forl_forecast as ff  # noqa: E402
import weekly_change as weekly  # noqa: E402
import wk0_registrations as wk  # noqa: E402

FIRST = dt.date(2015, 1, 2)
STEP = dt.timedelta(days=7)
H = 2


def noise(weeks, seed=7):
    """Whole numbers that wander around 1,000 and come back, with a season."""
    draw, value, out = random.Random(seed), 0, []
    for week in range(weeks):
        value = value * 9 // 10 + draw.randint(-40, 40)
        out.append(1000 + value + (week % 52) * (52 - week % 52) // 10)
    return out


def dated(values):
    return [(FIRST + i * STEP, Decimal(value)) for i, value in enumerate(values)]


def made(values, anchor=None, decimals=0, h=H):
    series = dated(values)
    anchor = series[-1][0] if anchor is None else series[anchor][0]
    return weekly.model(series, anchor, anchor + h * STEP, 7, decimals, wk.LEVELS)


class Line(unittest.TestCase):
    def test_the_six_numbers_of_a_week_by_hand(self):
        """The square of the week's number: every mean below can be worked out on paper."""
        v = [Fraction(i * i) for i in range(400)]
        s = 300
        now = weekly.row(v, s, H)
        starts = [s - 52 * k + d for k in range(1, 6) for d in (-1, 0, 1)]
        self.assertEqual(now[1], Fraction(sum(4 * i + 4 for i in starts), 15))
        self.assertEqual(now[2], s * s - Fraction(sum((s - 52 * k + d) ** 2 for k in range(1, 6) for d in (-2, 0, 2)), 15))
        self.assertEqual(now[3], s * s - Fraction(sum(i * i for i in range(275, 301)), 26))
        self.assertEqual((now[0], now[4], now[5]), (1, 2 * s - 1, 4 * s - 4))
        self.assertIsNone(weekly.row(v, 261, H))
        self.assertIsNotNone(weekly.row(v, 262, H))

    def test_the_line_solves_its_equations_to_the_last_digit(self):
        """At the best line, the errors times a column give what the ridge takes from that column, and nothing for the constant."""
        values = noise(420)
        v, t = [Fraction(x) for x in values], 419
        point, _, n, line = weekly.predict(values, H, ["0.50"])
        weeks = range(max(262, t - H - weekly.FIT + 1), t - H + 1)
        self.assertEqual(n, len(weeks))
        rows = [weekly.row(v, s, H) for s in weeks]
        errors = [v[s + H] - v[s] - sum(c * x for c, x in zip(line, row)) for s, row in zip(weeks, rows)]
        for i, c in enumerate(line):
            held = 0 if i == 0 else weekly.RIDGE * c * sum(row[i] ** 2 for row in rows)
            self.assertEqual(sum(e * row[i] for e, row in zip(errors, rows)), held)
        self.assertEqual(point, v[t] + sum(c * x for c, x in zip(line, weekly.row(v, t, H))))

    def test_nothing_after_the_anchor_moves_it_and_the_anchor_does(self):
        values = noise(430)
        before = made(values, anchor=399)
        self.assertEqual(before, made(values[:400]))
        self.assertEqual(before, made(values[:400] + [5000] * 30, anchor=399))
        other = list(values)
        other[399] += 25
        self.assertNotEqual(before["values"], made(other, anchor=399)["values"])

    def test_a_weight_counts_like_as_many_equal_errors(self):
        errors = [(Fraction(-3), 1), (Fraction(0), 3), (Fraction(5), 1)]
        # The values stand at 0.1, 0.5 and 0.9 of the weight.
        for level, value in (("0.05", -3), ("0.10", -3), ("0.30", Fraction(-3, 2)), ("0.50", 0), ("0.70", Fraction(5, 2)), ("0.95", 5)):
            self.assertEqual(weekly.quantile(errors, Fraction(level)), value, level)

    def test_the_quantiles_rise_and_are_rounded_as_the_question_wants(self):
        for decimals in (0, 1):
            answer = made(noise(400), decimals=decimals)
            values = [Decimal(value) for value in answer["values"]]
            self.assertEqual(values, sorted(values))
            self.assertEqual({-Decimal(value).as_tuple().exponent for value in answer["values"]}, {decimals})
            self.assertEqual(len(values), len(wk.LEVELS))
        self.assertEqual([weekly.text(Fraction(x), 1) for x in ("0.25", "0.35", "-2")], ["0.2", "0.4", "0.0"])

    def test_a_gap_a_short_history_and_a_target_between_two_weeks_are_refused(self):
        values = noise(420)
        series = dated(values)
        anchor = series[-1][0]
        for name, rows, target in (("a gap", series[:200] + series[201:], anchor + H * STEP), ("too short", series[-363:], anchor + H * STEP),
                                   ("a Tuesday", series, anchor + dt.timedelta(days=11)), ("no later week", series, anchor)):
            with self.subTest(name), self.assertRaises(ValueError):
                weekly.model(rows, anchor, target, 7, 0, wk.LEVELS)
        self.assertEqual(weekly.model(series[-364:], anchor, anchor + H * STEP, 7, 0, wk.LEVELS)["n"], weekly.LEAST)


class Question(unittest.TestCase):
    def test_a_question_gets_the_model_that_it_names_and_no_other(self):
        old = json.loads(Path(wk.LEDGER, "questions.json").read_bytes())["questions"]
        new = json.loads(Path(wk.LEDGER, "standing", "template.json").read_bytes())["questions"]
        self.assertNotIn(weekly.MODEL, [wk.entrant_author(q) for q in old])
        self.assertEqual({q["entrant"] for q in new}, {weekly.MODEL["id"]})
        for q in new:
            self.assertEqual(wk.entrant_author(q), weekly.MODEL)
        for wrong in (dict(new[0], entrant="forl-weekly-change:v2"), dict(new[0], entrant=wk.ENTRANT["id"]), dict(new[0], entrant=None),
                      dict(new[0], family="F4"), dict(new[0], family="F6"), dict(new[0], entrant="forl-monthly-change:v1")):
            with self.assertRaises(ff.Refused) as refusal:
                wk.entrant_author(wrong)
            self.assertEqual(refusal.exception.code, 902)


if __name__ == "__main__":
    unittest.main()
