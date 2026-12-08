"""Calendar and numerical oracles for the separately versioned monthly F6 models."""
import datetime as dt
from decimal import Decimal
from fractions import Fraction
import unittest

import forl_forecast as ff
import monthly_rin_models as monthly


def sequence(anchor=dt.date(2024, 12, 1), count=72, values=None):
    periods = [monthly.shift(anchor, i - count + 1) for i in range(count)]
    return [(period, Decimal(1000 + 10 * i + 100 * (period.month - 1)) if values is None else Decimal(values[i]))
            for i, period in enumerate(periods)]


class MonthlyModels(unittest.TestCase):
    def refuse(self, code, fn, *args):
        with self.assertRaises(ff.Refused) as failure:
            fn(*args)
        self.assertEqual(failure.exception.code, code, failure.exception.record())

    def test_calendar_month_arithmetic_and_full_leap_month_boundaries(self):
        february = monthly.month("2024-02")
        self.assertEqual(monthly.shift(february, -2), dt.date(2023, 12, 1))
        self.assertEqual(monthly.shift(february, 12), dt.date(2025, 2, 1))
        self.assertEqual(monthly.distance(dt.date(2025, 1, 1), dt.date(2024, 12, 1)), 1)
        self.assertEqual(monthly.horizon("2024-02"), {"start": "2024-02-01T00:00:00Z", "end": "2024-03-01T00:00:00Z"})
        for year, days in ((2024, 29), (2025, 28)):
            start, end = monthly.validate_horizon(monthly.horizon(f"{year}-02"), monthly.month(f"{year}-02"))
            self.assertEqual(end - start, days * 86400)
        for value in ("2024-2", "2024-00", "2024-13", "2024-02-01", "0000-01", None, 202402):
            self.refuse(902, monthly.month, value)
        self.refuse(902, monthly.validate_horizon,
                    {"start": "2024-02-01T00:00:00Z", "end": "2024-02-29T23:59:59Z"}, february)
        self.refuse(902, monthly.shift, monthly.month("0001-01"), -1)

    def test_all_horizons_use_matched_errors_and_calendar_seasonality(self):
        rows = sequence()
        anchor = rows[-1][0]
        for h in range(1, 13):
            with self.subTest(horizon=h):
                target = monthly.shift(anchor, h)
                models = monthly.models(rows, anchor, target)
                actual = 1000 + 10 * (71 + h) + 100 * (target.month - 1)
                self.assertEqual(set(models), {"SeasonalNaive", "Entrant"})
                for name, model in models.items():
                    self.assertEqual(model["values"], [str(actual)] * 19)
                    self.assertEqual(model["n"], 60 - h)
                    self.assertEqual(model["horizon_months"], h)
                    self.assertEqual(model["target_month"], monthly.label(target))
                    self.assertEqual(model["anchor_month"], "2024-12")
                    self.assertEqual(model["version"], monthly.VERSION)
                    self.assertEqual(model["minimum_errors"], 48)
                    self.assertNotIn("horizon_weeks", model)
                self.assertEqual(models["Entrant"]["point"], str(actual))
                self.assertEqual(int(models["SeasonalNaive"]["point"]) + 120, actual)

    def test_independent_fraction_oracle_for_nontrivial_horizon_error_quantiles(self):
        values = [2000 + i * i + (i % 12) * 50 + ((i * 7) % 17) for i in range(72)]
        rows = sequence(values=values)
        h = 3
        point = values[-1] + values[71 + h - 12] - values[71 - 12]
        errors = sorted(values[i + h] - values[i] - (values[i + h - 12] - values[i - 12])
                        for i in range(12, 72 - h))
        expected = []
        for numerator in range(5, 100, 5):
            index = Fraction((len(errors) - 1) * numerator, 100)
            low = index.numerator // index.denominator
            high = min(low + 1, len(errors) - 1)
            value = point + errors[low] + (errors[high] - errors[low]) * (index - low)
            expected.append(str(round(max(Fraction(0), value))))
        actual = monthly.models(rows, rows[-1][0], monthly.shift(rows[-1][0], h))["Entrant"]
        self.assertEqual(actual["point"], str(point))
        self.assertEqual(actual["values"], expected)
        self.assertEqual(actual["n"], 57)

    def test_missing_months_never_become_zero_but_early_sparse_history_is_allowed(self):
        rows = sequence(count=90)
        anchor, target = rows[-1][0], monthly.shift(rows[-1][0], 1)
        self.assertEqual(monthly.models(rows, anchor, target), monthly.models(rows[5:], anchor, target))
        self.assertEqual(monthly.models(rows, anchor, target), monthly.models(rows[:2] + rows[3:], anchor, target))
        for broken in (rows[:30] + rows[31:], rows[-71:], rows + [rows[-1]], list(reversed(rows)),
                       rows[:-1] + [(anchor, Decimal("0.5"))], rows[:-1] + [(anchor, Decimal("NaN"))],
                       rows[:-1] + [(anchor, Decimal(-1))]):
            with self.subTest(length=len(broken)):
                self.refuse(506 if len(broken) in (71, 89) else 902, monthly.models, broken, anchor, target)

    def test_bound_horizon_count_precision_and_half_even_rounding(self):
        rows = sequence()
        anchor = rows[-1][0]
        for h in (0, -1, 13):
            self.refuse(902, monthly.models, rows, anchor, monthly.shift(anchor, h))
        self.refuse(902, monthly.models, rows, anchor, monthly.shift(anchor, 1), 1)
        self.refuse(902, monthly.models, rows, anchor, monthly.shift(anchor, 1), False)
        self.assertEqual(monthly.quantiles(0, [0, 1])[9], "0")
        self.assertEqual(monthly.quantiles(1, [0, 1])[9], "2")
        self.assertEqual(monthly.quantiles(-500, [-20, 20]), ["0"] * 19)
        scale = 10 ** 40
        big = [(day, Decimal(int(value) + scale)) for day, value in rows]
        model = monthly.models(big, anchor, monthly.shift(anchor, 1))["Entrant"]
        expected = str(scale + 1000 + 10 * 72)
        self.assertEqual(model["point"], expected)
        self.assertEqual(model["values"], [expected] * 19)


if __name__ == "__main__":
    unittest.main()
