#!/usr/bin/env python3
"""RC-25: the second scorer on made-up grids, two of them scored by hand."""
import json
import random
import sys
import tempfile
import unittest
from fractions import Fraction as Q
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import independent_scores as rc25

# The made-up grid of the hand examples.
# Levels 1/4, 1/2, 3/4 with quantiles 1, 2, 3. The completion is:
#   mass 1/4 at x = 1, F rises linearly from 1/4 to 3/4 on [1, 3), mass 1/4 at x = 3.
# So F(x) = 1/4 + (x - 1)/4 on [1, 3).
# CRPS = integral of (F(x) - H(x))^2, with H(x) = 0 below y and 1 from y on.
# For a straight line g on an interval of width w:  integral g^2 = w/3 (g0^2 + g0 g1 + g1^2).
LEVELS = [Q(1, 4), Q(1, 2), Q(3, 4)]
VALUES = [Q(1), Q(2), Q(3)]


def pinball_crps(levels, values, y):
    """2 * integral over tau in (0, 1) of rho_tau(y - Q(tau)).

    Q is values[0] up to levels[0], linear between levels, values[-1] above
    levels[-1]. Between the cuts the integrand is at most quadratic in tau, so
    Simpson's rule is exact.
    """
    knots = [(Q(0), values[0])] + list(zip(levels, values)) + [(Q(1), values[-1])]
    total = Q(0)
    for (t0, q0), (t1, q1) in zip(knots, knots[1:]):
        def at(t):
            return q0 + (q1 - q0) * (t - t0) / (t1 - t0)
        cuts = [t0, t1]
        if q0 != q1 and min(q0, q1) < y < max(q0, q1):
            cuts.insert(1, t0 + (y - q0) * (t1 - t0) / (q1 - q0))
        for a, b in zip(cuts, cuts[1:]):
            below = 1 if y - at((a + b) / 2) < 0 else 0

            def rho(t):
                return (y - at(t)) * (t - below)
            total += (b - a) / 6 * (rho(a) + 4 * rho((a + b) / 2) + rho(b))
    return 2 * total


class HandScored(unittest.TestCase):
    def test_outcome_between_two_quantiles(self):
        # y = 3/2.
        # [1, 3/2]: g = F, from 1/4 to 3/8, w = 1/2:
        #   1/6 * (1/16 + 3/32 + 9/64) = 1/6 * 19/64 = 19/384
        # [3/2, 3]: g = F - 1, from -5/8 to -1/4, w = 3/2:
        #   1/2 * (25/64 + 10/64 + 4/64) = 39/128 = 117/384
        # sum: 136/384 = 17/48
        self.assertEqual(rc25.crps(LEVELS, VALUES, Q(3, 2)), Q(17, 48))

    def test_outcome_above_the_grid(self):
        # y = 5.
        # [1, 3]: g = F, from 1/4 to 3/4, w = 2:
        #   2/3 * (1/16 + 3/16 + 9/16) = 2/3 * 13/16 = 13/24
        # [3, 5]: F = 1 (the mass at q = 3 is included), H = 0, so g = 1: 2
        # sum: 13/24 + 2 = 61/24
        self.assertEqual(rc25.crps(LEVELS, VALUES, Q(5)), Q(61, 24))

    def test_outcome_below_the_grid(self):
        # y = 0. [0, 1]: F = 0, H = 1: 1. [1, 3]: g = F - 1 from -3/4 to -1/4: 13/24.
        self.assertEqual(rc25.crps(LEVELS, VALUES, Q(0)), Q(37, 24))

    def test_outcome_on_a_quantile(self):
        # y = 2.
        # [1, 2]: g from 1/4 to 1/2:   1/3 * (1/16 + 1/8 + 1/4)  = 7/48
        # [2, 3]: g from -1/2 to -1/4: 1/3 * (1/4 + 1/8 + 1/16) = 7/48
        # sum: 7/24
        self.assertEqual(rc25.crps(LEVELS, VALUES, Q(2)), Q(7, 24))

    def test_equal_neighbouring_quantiles(self):
        # Quantiles 1, 1, 3: F jumps from 0 to 1/2 at 1, rises to 3/4 at 3, jumps to 1.
        # y = 2.
        # [1, 2]: g from 1/2 to 5/8:    1/3 * (16 + 20 + 25)/64 = 61/192
        # [2, 3]: g from -3/8 to -1/4:  1/3 * (9 + 6 + 4)/64    = 19/192
        # sum: 80/192 = 5/12
        self.assertEqual(rc25.crps(LEVELS, [Q(1), Q(1), Q(3)], Q(2)), Q(5, 12))

    def test_point_distribution(self):
        # All quantiles 4: the CRPS is the absolute error.
        for y in (Q(1), Q(4), Q(13, 2)):
            self.assertEqual(rc25.crps(LEVELS, [Q(4)] * 3, y), abs(y - 4))

    def test_hand_values_by_the_pinball_formula(self):
        self.assertEqual(pinball_crps(LEVELS, VALUES, Q(3, 2)), Q(17, 48))
        self.assertEqual(pinball_crps(LEVELS, VALUES, Q(5)), Q(61, 24))


class TwoFormulas(unittest.TestCase):
    def test_equal_on_random_rational_grids(self):
        rng = random.Random(25)
        for _ in range(600):
            size = rng.randint(2, 8)
            levels = sorted(Q(n, 97) for n in rng.sample(range(1, 97), size))
            # A small pool of numbers, so that ties occur often.
            values = sorted(Q(rng.randint(0, 12), rng.choice((1, 2, 3))) for _ in range(size))
            y = rng.choice(values) if rng.random() < 0.3 else Q(rng.randint(0, 60), rng.randint(1, 4))
            self.assertEqual(rc25.crps(levels, values, y), pinball_crps(levels, values, y),
                             (levels, values, y))


class Skill(unittest.TestCase):
    def test_zero_baseline_has_no_skill(self):
        self.assertIsNone(rc25.relative_skill(Q(1), Q(0)))
        self.assertEqual(rc25.relative_skill(Q(1), Q(2)), Q(1, 2))


URL = "https://example.invalid/crude-runs-weekly.csv"
HEADER = '"Week End","Region","Percent Of Capacity"'
# Made-up numbers. The week before the target stands in every file.
BEFORE = '"12/08/2026","Ontario","11.000"'


def week_row(percent, region="Ontario"):
    return '"12/15/2026","%s","%s"' % (region, percent)


def registration():
    return {
        "segment": {"inputs": [{"source_id": "SRC:CA-13", "url": URL}]},
        "target_series": {"series": "CER crude-runs-weekly.csv; Region=Ontario; Percent Of Capacity",
                          "instance": "week ending 2026-12-15"},
        "quantity": {"region": "Ontario", "horizon": {"end": "2026-12-16T05:00:00Z"}},
        "resolution": {"vintage_rule": {"kind": "FirstRelease"},
                       "release": rc25.CER_RELEASE % "2026-12-15"},
    }


class CerResolution(unittest.TestCase):
    def resolve(self, *captures):
        """captures: (utc, rows) in the order of the lines in inputs.jsonl."""
        with tempfile.TemporaryDirectory() as folder:
            folder = Path(folder)
            lines = []
            for when, rows in captures:
                data = ("\r\n".join([HEADER, *rows]) + "\r\n").encode()
                digest = rc25.b3(data)
                (folder / digest[7:]).write_bytes(data)
                lines.append(json.dumps({"url": URL, "utc": when, "blake3": digest,
                                         "source_id": "SRC:CA-13", "http_status": 200}))
            (folder / "inputs.jsonl").write_text("\n".join(lines) + "\n")
            return rc25.cer_outcome(registration(), folder, folder)

    def test_week_missing_is_pending(self):
        self.assertEqual(self.resolve(("2026-12-22T00:00:00Z", [BEFORE])), ("pending", None))

    def test_no_capture_is_pending(self):
        self.assertEqual(self.resolve(), ("pending", None))

    def test_week_present(self):
        self.assertEqual(self.resolve(("2027-01-02T00:00:00Z", [BEFORE, week_row("22.500")])),
                         ("resolved", "22.500"))

    def test_month_comes_before_day(self):
        with self.assertRaises(ValueError):
            self.resolve(("2027-01-02T00:00:00Z", ['"15/12/2026","Ontario","22.500"']))

    def test_first_capture_wins_over_a_revision(self):
        first = ("2027-01-02T00:00:00Z", [week_row("22.500")])
        revised = ("2027-02-02T00:00:00Z", [week_row("33.000")])
        self.assertEqual(self.resolve(first, revised), ("resolved", "22.500"))
        # The time of the capture decides, not the order of the lines.
        self.assertEqual(self.resolve(revised, first), ("resolved", "22.500"))

    def test_empty_percent_is_not_filled_from_a_later_file(self):
        status, _ = self.resolve(("2027-01-02T00:00:00Z", [week_row("")]),
                                 ("2027-02-02T00:00:00Z", [week_row("33.000")]))
        self.assertEqual(status, "unresolved")

    def test_two_rows_fail(self):
        with self.assertRaisesRegex(rc25.CheckFailed, "2 rows"):
            self.resolve(("2027-01-02T00:00:00Z", [week_row("22.500"), week_row("22.500")]))

    def test_a_file_with_other_regions_only_is_passed_over(self):
        early = ("2027-01-02T00:00:00Z", [BEFORE, week_row("44.000", "Western Canada")])
        later = ("2027-01-09T00:00:00Z", [week_row("22.500")])
        self.assertEqual(self.resolve(early, later), ("resolved", "22.500"))

    def test_first_capture_after_release_due_still_resolves(self):
        self.assertEqual(self.resolve(("2027-03-01T00:00:00Z", [week_row("22.500")])),
                         ("resolved", "22.500"))

    def test_the_week_before_it_was_over_fails(self):
        with self.assertRaisesRegex(rc25.CheckFailed, "before that week was over"):
            self.resolve(("2026-12-16T04:59:59Z", [week_row("22.500")]))

    def test_a_renamed_region_fails(self):
        with self.assertRaisesRegex(rc25.CheckFailed, "no row at all"):
            self.resolve(("2027-01-02T00:00:00Z", [week_row("22.500", "Ontario Region")]))


if __name__ == "__main__":
    unittest.main()
