"""Independent retail-model oracles through the retained EIA capture path.

Synthetic prices exercise exact distributions and information cutoffs. The
tests do not call the implementation's quantile or prediction helpers.
"""
import contextlib
import datetime as dt
from decimal import Decimal
from fractions import Fraction
import io
import json
import os
from pathlib import Path
import subprocess
import sys
from unittest import mock

import eia_retail_forecast as retail
import eia_vintages as eia
import forl_forecast as ff
from test_eia_market_tapes import BUDGET, MarketFixture, NOW, RETAIL, RETAIL_ID, SPOT, quote


SERIES = "EMM_EPM0_PTE_R10_DPG"
ANCHOR = dt.date(2026, 12, 7)
HISTORY = 104
WEEK = dt.timedelta(days=7)
LEVELS = [f"0.{number:02d}" for number in range(5, 100, 5)]
MODELS = ("RandomWalk", "SeasonalNaive", "SeasonalRandomWalk")


def observations(prices=None, *, anchor=ANCHOR, **dimensions):
    prices = ["3.125"] * (HISTORY + 52) if prices is None else prices
    start = anchor - (len(prices) - 1) * WEEK
    identity = {"series": SERIES, "duoarea": "R10", "product": "EPM0", "process": "PTE",
                "units": "Dollars per Gallon", **dimensions}
    return [quote(str(start + index * WEEK), price, **identity) for index, price in enumerate(prices)]


def fraction_quantile(values, numerator):
    """Independent type-7 order-statistic interpolation in exact rational arithmetic."""
    ordered = sorted(values)
    rank = Fraction(numerator * (len(ordered) - 1), 100)
    low, remainder = divmod(rank.numerator, rank.denominator)
    if not remainder:
        return ordered[low]
    return (ordered[low] * (rank.denominator - remainder)
            + ordered[low + 1] * remainder) / rank.denominator


class RetailForecast(MarketFixture):
    def capture_retail(self, rows=None, *, at=None):
        stamp = at or NOW - dt.timedelta(hours=2) + dt.timedelta(seconds=len(self.captures))
        return self.capture(observations() if rows is None else rows, source=RETAIL_ID, url=RETAIL, at=stamp)

    def forecast(self, *, cutoff=None, series=SERIES, **kwargs):
        return retail.forecast(RETAIL, self.ledger, self.store, cutoff or ff.iso(NOW), series,
                               **dict({"history_weeks": HISTORY}, **kwargs))

    def assert_refused(self, code, function, *args, **kwargs):
        with self.assertRaises(ff.Refused) as caught:
            function(*args, **kwargs)
        self.assertEqual(caught.exception.code, code)
        return caught.exception.record()

    def assert_models(self, report, expected):
        self.assertEqual([row["horizon_weeks"] for row in report["rows"]], [1, 2, 3, 4])
        for row in report["rows"]:
            horizon = row["horizon_weeks"]
            self.assertEqual(row["anchor_period"], str(ANCHOR))
            self.assertEqual(row["target_period"], str(ANCHOR + horizon * WEEK))
            self.assertEqual(set(row["models"]), set(MODELS))
            self.assert_internal(row, "F7r")
            for name, model in row["models"].items():
                self.assertEqual(model["n"], HISTORY - horizon)
                self.assertEqual(model["error_origins"], {
                    "first": str(ANCHOR - (HISTORY - 1) * WEEK),
                    "last": str(ANCHOR - horizon * WEEK)})
                self.assertEqual(len(model["values"]), 19)
                self.assertTrue(all(isinstance(value, str) for value in model["values"]))
                self.assertEqual(model["median"], model["values"][9])
                actual = [Fraction(value) for value in model["values"]]
                self.assertEqual(actual, sorted(actual))
                self.assertEqual(actual, expected(horizon, name))
                self.assert_internal(model, "F7r")

    def test_constant_prices_produce_exact_point_masses_with_retained_rights(self):
        receipt = self.capture_retail()
        report = self.forecast()
        self.assert_models(report, lambda horizon, name: [Fraction(25, 8)] * 19)
        self.assertEqual(report["schema"], "forl.eia.retail-forecast.v1")
        self.assertEqual(report["status"], "UnregisteredModelOutput")
        self.assertFalse(report["qualification_asserted"])
        self.assert_internal(report, "F7r")
        self.assertEqual(report["source_id"], RETAIL_ID)
        self.assertEqual(report["archive"], receipt)
        self.assertEqual(report["query_url"], RETAIL)
        self.assertEqual(report["series"], SERIES)
        self.assertEqual(report["region"], "PADD 1")
        self.assertEqual(report["unit"], "Dollars per Gallon")
        self.assertEqual(report["availability_basis"], "FirstFetch")
        self.assertEqual(report["history"], {
            "support_start": str(ANCHOR - (HISTORY + 51) * WEEK), "support_end": str(ANCHOR),
            "training_start": str(ANCHOR - (HISTORY - 1) * WEEK), "observations": HISTORY + 52})
        self.assertEqual(report["parameters"], {"history_weeks": HISTORY, "season_weeks": 52, "minimum_errors": 100})
        self.assertEqual(report["distribution"], {
            "representation": "quantiles", "levels": LEVELS, "interpolation": "LinearQuantile",
            "tails": "EndpointAtoms", "support": "Real", "empirical_quantile": "HyndmanFanType7"})
        self.assertEqual(report["fit_authorization"]["decision"], "Permit")
        self.assertEqual(report["fit_authorization"]["source_id"], RETAIL_ID)
        self.assertEqual(report["fit_authorization"]["action"], "Fit")
        self.assertEqual(report["fit_authorization"]["basis"]["kind"], "PublicDomain")
        self.assertEqual(report["fit_authorization"]["visibility"], "Internal")
        self.assertEqual(report["use_authorization"]["action"], "Analyze")
        self.assertEqual(report["use_authorization"]["grant_ids"], [])
        self.assertFalse((Path(self.ledger) / "use_grants.jsonl").exists())
        self.assertIn("Attribution", report["archive"]["source_policy"]["obligations"])
        self.assertNotIn("synthetic-market-test-key", json.dumps(report))

    def test_linear_trend_preserves_sub_decimal_context_precision_without_rounding(self):
        prices = ["1." + str(index).zfill(36) for index in range(HISTORY + 52)]
        self.capture_retail(observations(prices))
        report = self.forecast()
        anchor = Fraction(prices[-1])
        slope = Fraction(1, 10 ** 36)
        self.assert_models(report, lambda horizon, name: [anchor + horizon * slope] * 19)
        for row in report["rows"]:
            horizon, models = row["horizon_weeks"], row["models"]
            self.assertEqual(Fraction(models["RandomWalk"]["base_point"]), anchor)
            self.assertEqual(Fraction(models["SeasonalNaive"]["base_point"]), anchor + (horizon - 52) * slope)
            self.assertEqual(Fraction(models["SeasonalRandomWalk"]["base_point"]), anchor + horizon * slope)

    def test_periodic_signal_has_perfect_seasonal_distributions_including_negative_targets(self):
        prices = [str(index % 52 - 30) for index in range(HISTORY + 52)]
        self.capture_retail(observations(prices))
        report = self.forecast()
        for row in report["rows"]:
            horizon = row["horizon_weeks"]
            expected = Fraction(horizon - 31)
            for name in ("SeasonalNaive", "SeasonalRandomWalk"):
                self.assertEqual(Fraction(row["models"][name]["base_point"]), expected)
                self.assertEqual([Fraction(value) for value in row["models"][name]["values"]], [expected] * 19)
            self.assertNotEqual(row["models"]["RandomWalk"]["values"], row["models"]["SeasonalNaive"]["values"])

    def test_irregular_prices_match_independent_fraction_order_statistic_oracles(self):
        prices = [str(Decimal((index * index * 19) % 97 - 60) / 10) for index in range(HISTORY + 52)]
        values = [Fraction(price) for price in prices]
        self.capture_retail(observations(prices))
        report = self.forecast()

        def expected(horizon, model):
            anchor = len(values) - 1
            origins = range(anchor - HISTORY + 1, anchor - horizon + 1)
            if model == "RandomWalk":
                base = values[anchor]
                errors = [values[index + horizon] - values[index] for index in origins]
            elif model == "SeasonalNaive":
                base = values[anchor + horizon - 52]
                errors = [values[index + horizon] - values[index + horizon - 52] for index in origins]
            else:
                base = values[anchor] + values[anchor + horizon - 52] - values[anchor - 52]
                errors = [values[index + horizon] - values[index] - values[index + horizon - 52]
                          + values[index - 52] for index in origins]
            return [base + fraction_quantile(errors, level) for level in range(5, 100, 5)]

        self.assert_models(report, expected)

    def test_negative_prices_are_not_clamped_and_units_are_not_rescaled(self):
        for unit in ("Dollars per Gallon", "$/GAL"):
            with self.subTest(unit=unit):
                self.capture_retail(observations(["-0.125"] * (HISTORY + 52), units=unit))
                report = self.forecast()
                self.assertEqual(report["unit"], unit)
                self.assert_models(report, lambda horizon, name: [Fraction(-1, 8)] * 19)

    def test_unrelated_series_and_publisher_row_order_cannot_change_the_selected_forecast(self):
        self.capture_retail()
        original = self.forecast()
        unrelated = observations(["900"] * (HISTORY + 52), series="OTHER_RETAIL", duoarea="R50")
        self.capture_retail(list(reversed(observations() + unrelated)))
        selected = self.forecast()
        self.assertEqual(selected["rows"], original["rows"])
        self.assertEqual(selected["dimensions"], original["dimensions"])
        self.assert_refused(506, self.forecast, series="ABSENT")

    def test_all_five_padds_are_supported_but_other_geographies_refuse(self):
        for number in range(1, 6):
            with self.subTest(padd=number):
                self.capture_retail(observations(duoarea=f"R{number}0"))
                self.assertEqual(self.forecast()["region"], f"PADD {number}")
        for area in ("NUS", "SCA", "R1X"):
            with self.subTest(area=area):
                self.capture_retail(observations(duoarea=area))
                self.assert_refused(902, self.forecast)

    def test_one_series_cannot_change_dimensions_or_units_across_its_history(self):
        for update in ({"duoarea": "R20"}, {"product": "EPMR"}, {"process": "PWA"},
                       {"units": "$/GAL"}, {"units": "Dollars per Barrel"}):
            with self.subTest(update=update):
                rows = observations()
                rows[len(rows) // 2].update(update)
                self.capture_retail(rows)
                self.assert_refused(902, self.forecast)

    def test_missing_week_null_and_seasonal_support_do_not_interpolate_or_fall_back(self):
        self.capture_retail()
        for missing_index, null in ((0, False), (52, False), (100, True), (HISTORY + 51, True)):
            with self.subTest(index=missing_index, null=null):
                rows = observations()
                missing_period = rows[missing_index]["period"]
                if null:
                    rows[missing_index]["value"] = None
                else:
                    del rows[missing_index]
                self.capture_retail(rows)
                refusal = self.assert_refused(506, self.forecast)
                self.assertIn(missing_period, json.dumps(refusal))

    def test_extra_off_grid_observation_is_not_treated_as_another_week(self):
        rows = observations()
        rows.append(dict(rows[-2], period=str(ANCHOR - dt.timedelta(days=1))))
        self.capture_retail(rows)
        self.assert_refused(902, self.forecast)

    def test_bounded_history_does_not_require_unconsumed_older_missing_values(self):
        rows = observations()
        older = dict(rows[0], period=str(ANCHOR - (HISTORY + 52) * WEEK), value=None)
        self.capture_retail([older] + rows)
        self.assert_models(self.forecast(), lambda horizon, name: [Fraction(25, 8)] * 19)

    def test_vintage_cutoff_replays_old_prices_and_retains_later_revisions(self):
        early = NOW - dt.timedelta(hours=4)
        later = NOW - dt.timedelta(hours=2)
        first = self.capture_retail(observations(["2"] * (HISTORY + 52)), at=early)
        old = self.forecast(cutoff=ff.iso(early))
        revision = self.capture_retail(observations(["5"] * (HISTORY + 52)), at=later)
        replay = self.forecast(cutoff=ff.iso(early))
        current = self.forecast(cutoff=ff.iso(later))
        self.assertEqual(replay, old)
        self.assertEqual(replay["archive"], first)
        self.assertEqual(current["archive"], revision)
        self.assert_models(replay, lambda horizon, name: [Fraction(2)] * 19)
        self.assert_models(current, lambda horizon, name: [Fraction(5)] * 19)
        self.assert_refused(510, self.forecast, cutoff=ff.iso(early - dt.timedelta(microseconds=1)))

    def test_future_cutoff_or_selected_observation_refuses(self):
        with mock.patch.object(eia, "as_of", side_effect=AssertionError("future cutoff read the archive")):
            self.assert_refused(510, self.forecast, cutoff=ff.iso(NOW + dt.timedelta(microseconds=1)))
        self.capture_retail(observations(anchor=ANCHOR + WEEK))
        self.assert_refused(510, self.forecast)

    def test_first_target_must_follow_cutoff_even_when_later_horizons_are_future(self):
        for anchor in (ANCHOR - WEEK, ANCHOR - 2 * WEEK):
            with self.subTest(anchor=anchor):
                self.capture_retail(observations(anchor=anchor))
                self.assert_refused(510, self.forecast)

    def test_retrospective_recomputation_uses_frozen_information_without_claiming_registration(self):
        self.capture_retail()
        report = self.forecast()
        self.time = NOW + dt.timedelta(days=90)
        replay = self.forecast()
        self.assertEqual(replay["rows"], report["rows"])
        self.assertEqual(replay["archive"], report["archive"])
        self.assertEqual(replay["status"], "UnregisteredModelOutput")
        self.assertEqual(replay["fit_authorization"]["checked_utc"], ff.iso(self.time))
        self.assertFalse(replay["qualification_asserted"])

    def test_corrupt_current_payload_and_conflicting_same_time_receipts_refuse(self):
        receipt = self.capture_retail()
        location = Path(self.store) / receipt["blake3"][7:]
        original = location.read_bytes()
        location.write_bytes(original + b" ")
        self.assert_refused(505, self.forecast)
        location.write_bytes(original)
        self.capture_retail(observations(["9"] * (HISTORY + 52)),
                            at=dt.datetime.fromisoformat(receipt["utc"].replace("Z", "+00:00")))
        self.assert_refused(505, self.forecast)

    def test_public_output_is_refused_before_archive_or_network_access(self):
        with mock.patch.object(eia, "as_of", side_effect=AssertionError("Public request accessed archive")), \
                mock.patch.object(eia.urllib.request, "urlopen", side_effect=AssertionError("forecast made network call")):
            self.assert_refused(513, self.forecast, visibility="Public")

    def test_spot_analyze_grant_cannot_authorize_a_retail_fit_or_relabel_its_source(self):
        self.capture([quote()], at=NOW - dt.timedelta(hours=2))
        self.grant()
        self.assert_refused(902, retail.forecast, SPOT, self.ledger, self.store, ff.iso(NOW), "RWTC",
                            history_weeks=HISTORY)
        self.capture_retail()
        report = self.forecast()
        self.assertEqual(report["fit_authorization"]["source_id"], RETAIL_ID)
        self.assertEqual(report["fit_authorization"]["basis"]["kind"], "PublicDomain")
        self.assertEqual(report["use_authorization"]["grant_ids"], [])

    def test_history_limits_and_explicit_identifiers_refuse_before_archive_access(self):
        with mock.patch.object(eia, "as_of", side_effect=AssertionError("invalid parameter accessed archive")):
            for value in (103, 521, True, 104.0, "104", None):
                with self.subTest(history_weeks=value):
                    self.assert_refused(902, self.forecast, history_weeks=value)
            for series in ("", " ", "*", "  " + SERIES):
                with self.subTest(series=series):
                    self.assert_refused(902, self.forecast, series=series)

    def test_default_window_and_longer_history_keep_horizon_specific_sample_counts(self):
        self.capture_retail(observations(["3"] * (260 + 52)))
        result = retail.forecast(RETAIL, self.ledger, self.store, ff.iso(NOW), SERIES)
        self.assertEqual(result["parameters"]["history_weeks"], 260)
        self.assertEqual(result["history"]["observations"], 312)
        for row in result["rows"]:
            for model in row["models"].values():
                self.assertEqual(model["n"], 260 - row["horizon_weeks"])

    def test_positive_cli_subprocess_and_missing_budget_refusal(self):
        self.capture_retail()
        arguments = ["--url", RETAIL, "--ledger", self.ledger, "--store", self.store,
                     "--as-of", ff.iso(NOW), "--series", SERIES, "--history-weeks", str(HISTORY)]
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            code = retail.main(arguments)
        self.assertEqual(code, 2)
        self.assertEqual(json.loads(output.getvalue())["code"], 919)
        environment = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
        result = subprocess.run([sys.executable, str(Path(retail.__file__)), *arguments, *BUDGET],
                                text=True, capture_output=True, env=environment, timeout=30, check=False)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        report = json.loads(result.stdout)
        self.assertEqual(report["status"], "UnregisteredModelOutput")
        self.assert_models(report, lambda horizon, name: [Fraction(25, 8)] * 19)


if __name__ == "__main__":
    import unittest
    unittest.main()
