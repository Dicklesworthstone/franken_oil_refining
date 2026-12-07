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

    def test_paired_summary_uses_identical_target_weeks(self):
        result = replay.paired_summary({"a": Fraction(13, 2), "b": Fraction(500)},
                                       {"a": Fraction(18), "c": Fraction(7)}, 4)
        self.assertEqual(result, {"requested": 4, "paired": 1, "mean_entrant_crps": "6.5",
                                  "mean_benchmark_crps": "18", "mean_entrant_minus_benchmark": "-11.5"})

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
