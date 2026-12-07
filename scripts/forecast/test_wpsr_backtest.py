"""Cutoff and denominator tests using real Harvey publisher pages and tables."""
import contextlib
import datetime as dt
from decimal import Decimal
from fractions import Fraction
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import forl_forecast as ff
import test_wpsr_history as archive
import wk0_registrations as wk0
import wpsr_backtest as replay
import wpsr_releases as wpsr


class Backtest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        temp = tempfile.TemporaryDirectory()
        cls.addClassCleanup(temp.cleanup)
        cls.ledger, cls.store = (str(Path(temp.name) / name) for name in ("ledger", "store"))
        receipts = json.loads((archive.FIXTURES / "provenance.json").read_text())["files"]
        by_url = {r["url"]: r for r in receipts}
        def response(request, **kwargs):
            return archive.PublisherResponse(by_url[request.full_url])
        with mock.patch.object(wpsr.urllib.request, "urlopen", side_effect=response):
            for stamp in ("2017_08_30", "2017_09_07", "2017_09_13", "2017_09_20"):
                address = next(r["url"] for r in receipts if r["path"] == stamp + "/edition.html")
                wpsr.capture(address, cls.ledger, cls.store, tables=(2,))

    def run_case(self, **updates):
        args = dict(ledger=self.ledger, store=self.store, series=archive.UTILIZATION, first_week="2017-09-01",
                    last_week="2017-09-22", lead_days=7, as_of="2017-10-01T00:00:00Z", mode="PubliclyAvailableAtTime")
        return replay.backtest(**dict(args, **updates))

    def test_rolling_origins_reconstruct_the_knowable_week_and_all_denominators(self):
        result = self.run_case()
        first, second, third, fourth = result["origins"]
        self.assertEqual([r["anchor_week"] for r in result["origins"]], [None, "2017-08-25", "2017-08-25", "2017-09-08"])
        self.assertEqual(first["forecasts"][replay.POINT]["status"], "unavailable")
        self.assertEqual(second["forecasts"][replay.POINT]["point"], "96.0")
        self.assertEqual(second["forecasts"][replay.POINT]["crps"], "35.3")
        self.assertEqual(third["forecasts"][replay.POINT]["crps"], "23")
        self.assertIsNone(fourth["observed_value"])
        self.assertNotIn("crps", fourth["forecasts"][replay.POINT])
        self.assertEqual(result["models"][replay.POINT], dict(requested=4, issued=3, scored=2, mean_crps="29.15"))
        self.assertEqual(result["points"]["2017-09-01"]["visible_at"], "2017-09-08T04:00:00.000000Z")
        self.assertFalse(result["qualification_asserted"])

    def test_cutoff_and_recorded_basis_change_what_can_be_known(self):
        recorded = self.run_case(mode="RecordedBySystem")
        self.assertEqual(recorded["points"], {})
        self.assertEqual(recorded["models"][replay.POINT]["issued"], 0)
        early = self.run_case(first_week="2017-09-08", last_week="2017-09-08", as_of="2017-09-09T00:00:00Z")
        self.assertEqual(early["models"][replay.POINT]["issued"], 1)
        self.assertEqual(early["models"][replay.POINT]["scored"], 0)
        self.assertIsNone(early["models"][replay.POINT]["mean_crps"])

    def test_reject_invalid_or_nonprospective_schedule(self):
        for changes in ({"lead_days": 6}, {"as_of": "2017-08-25T00:00:00Z"}, {"last_week": "2017-09-16"},
                        {"series": "unknown"}, {"last_week": "2017-08-25"}):
            with self.subTest(changes=changes), self.assertRaises(ff.Refused):
                self.run_case(**changes)

    def test_wk0_quantiles_use_the_production_fit_with_the_exact_visible_history(self):
        start = dt.date(2014, 1, 3)
        rows = [(start + dt.timedelta(weeks=i), Decimal(70 + (7 * i) % 17)) for i in range(180)]
        target = rows[-1][0] + dt.timedelta(weeks=2)
        fitted = replay.predictions(rows, target, 1)
        expected = wk0.models(rows, rows[-1][0], target, 7, 1)
        for name in replay.DISTRIBUTIONS:
            self.assertEqual(fitted[name]["status"], "issued")
            self.assertEqual(fitted[name]["historical_errors"], expected[name]["n"])
            self.assertEqual(fitted[name]["quantiles"], expected[name]["values"])
        gapped = replay.predictions(rows[:90] + rows[91:], target, 1)
        self.assertEqual(gapped[replay.POINT]["status"], "issued")
        self.assertEqual(gapped["Entrant"]["status"], "unavailable")
        beyond = replay.predictions(rows, rows[-1][0] + dt.timedelta(weeks=53), 1)
        self.assertEqual(beyond["SeasonalNaive"]["status"], "unavailable")
        short = self.run_case()
        self.assertEqual(short["models"]["Entrant"]["issued"], 0)
        self.assertIsNone(short["entrant_vs_benchmark"][replay.POINT]["mean_entrant_minus_benchmark"])

    def test_rolling_fit_is_blind_to_the_target_and_scores_identical_weeks(self):
        # Long training history exercises the quantile path. Only transport and
        # raw archive verification are replaced; vintage selection and fits are real.
        start = dt.date(2010, 1, 1)
        bundles = []
        for i in range(170):
            week = start + dt.timedelta(weeks=i)
            visible = str(week + dt.timedelta(days=5)) + "T00:00:00Z"
            bundles.append({"target_week": str(week), "release_label": str(week), "captured_utc": visible,
                            "availability": {"latest": visible}, "evidence": {"payloads": []},
                            "bundle": {"blake3": f"blake3:{i:064x}"}, "rows": [{"series": archive.UTILIZATION,
                            "value": str(70 + (i % 13)), "unit": "percent", "observation_kind": "ReportedPercent"}]})
        target = bundles[-1]["target_week"]
        with mock.patch.object(wpsr, "releases", return_value=bundles):
            original = self.run_case(first_week=target, last_week=target)
            bundles[-1]["rows"][0]["value"] = "31"
            changed = self.run_case(first_week=target, last_week=target)
        for name in replay.MODELS:
            original_fc = original["origins"][0]["forecasts"][name]
            changed_fc = changed["origins"][0]["forecasts"][name]
            self.assertEqual(original_fc["quantiles"], changed_fc["quantiles"])
            self.assertNotEqual(original_fc["crps"], changed_fc["crps"])
            self.assertEqual(changed["models"][name]["scored"], 1)
        self.assertEqual(changed["entrant_vs_benchmark"]["SeasonalNaive"]["paired"], 1)

    def test_paired_summary_uses_identical_target_weeks(self):
        result = replay.paired_summary({"a": Fraction(13, 2), "b": Fraction(500)},
                                       {"a": Fraction(18), "c": Fraction(7)}, 4)
        self.assertEqual(result, {"requested": 4, "paired": 1, "mean_entrant_crps": "6.5",
                                  "mean_benchmark_crps": "18", "mean_entrant_minus_benchmark": "-11.5"})

    def test_interval_diagnostics_keep_delayed_anchors_and_missing_outcomes_separate(self):
        report = self.run_case()
        groups = {(g["model"], g["model_horizon_weeks"]): g for g in report["calibration_by_horizon"]}
        h2 = groups[replay.POINT, 2]
        self.assertEqual((h2["requested"], h2["issued"], h2["scored"]), (2, 2, 1))
        self.assertEqual(h2["central_intervals"]["80"],
                         {"hits": 0, "coverage": "0", "mean_width": "0", "mean_interval_score": "353"})
        self.assertEqual(groups[replay.POINT, 3]["central_intervals"]["80"]["mean_interval_score"], "230")
        self.assertIsNone(groups["Entrant", 2]["central_intervals"]["80"]["coverage"])
        self.assertEqual(groups[replay.POINT, None]["issued"], 0)

    def test_interval_width_and_score_respect_the_completed_quantile_tails(self):
        values = [str(p) for p in range(5, 100, 5)]
        forecasts = {name: {"status": "issued", "quantiles": values} for name in replay.MODELS}
        rows = [{"model_horizon_weeks": 1, "observed_value": y, "forecasts": forecasts} for y in ("5", "105")]
        summaries = replay.calibration_by_horizon(rows, list(map(Fraction, wk0.LEVELS)))
        intervals = summaries[0]["central_intervals"]
        # 95% central interval clips to the endpoint atoms [5, 95].
        # The second observation incurs a further 10/(.025) penalty.
        self.assertEqual(intervals["95"], {"hits": 1, "coverage": "0.5", "mean_width": "90",
                                           "mean_interval_score": "290"})
        self.assertEqual(intervals["50"]["mean_width"], "50")
        self.assertEqual(intervals["50"]["mean_interval_score"], "150")

    def test_cli_runs_offline_and_requires_budget(self):
        flags = ["--ledger", self.ledger, "--store", self.store, "--series", archive.UTILIZATION,
                 "--first-week", "2017-09-08", "--last-week", "2017-09-08", "--lead-days", "7",
                 "--as-of", "2017-10-01T00:00:00Z", "--mode", "PubliclyAvailableAtTime"]
        with contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(replay.main(flags), 2)
        self.assertEqual(json.loads(out.getvalue())["code"], 919)
        with contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(replay.main(flags + ["--cores", "1", "--mem-gb", "1", "--wall-min", "2"]), 0)
        self.assertEqual(json.loads(out.getvalue())["origins"][0]["observed_value"], "60.7")


if __name__ == "__main__":
    unittest.main()
