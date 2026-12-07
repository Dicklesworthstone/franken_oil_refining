"""F4 persistence evaluated against archived synthetic monthly workbooks."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

import eia_company_imports as company
import eia_import_backtest as replay
import forl_forecast as ff
from test_eia_company_imports import BUDGET, row, workbook


class ImportBenchmark(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.ledger, self.store = str(Path(temp.name, "ledger")), str(Path(temp.name, "store"))
        self.options = dict(ledger=self.ledger, store=self.store, first_month="2025-01", last_month="2025-06",
                            lead_days=1, as_of="2025-06-30T23:59:59Z", region="PADD 2", basis="processing",
                            heavy_below_api="22", sour_above_pct="1")

    def capture(self, period, day, heavy, *, api=15, sulfur=2):
        # Each month has exactly 10 kbbl. The heavy/sour line can have withheld measurements.
        lines = [row(1, RPT_PERIOD=period.replace("-", ""), QUANTITY=heavy, APIGRAVITY=api, SULFUR=sulfur),
                 row(2, RPT_PERIOD=period.replace("-", ""), QUANTITY=10-heavy, APIGRAVITY=30, SULFUR=0.1)]
        data = workbook(lines)
        url = company.source_url(period)
        receipt = {"url": url, "utc": day + "T12:00:00Z", "time_basis": "response_complete", "http_status": 200}
        with mock.patch.object(company.workbooks.transport, "fetch_bytes", return_value=(data, receipt)):
            return company.fetch_input(self.ledger, self.store, period)

    def test_decisions_use_visible_latest_vintage_and_outcomes_use_earliest(self):
        self.capture("2024-12", "2025-02-15", 2)
        jan = self.capture("2025-01", "2025-03-10", 6)
        self.capture("2025-01", "2025-04-10", 8)
        feb = self.capture("2025-02", "2025-04-12", 4)
        self.capture("2025-02", "2025-05-02", 8)
        march = self.capture("2025-03", "2025-05-12", 2)
        revised_march = self.capture("2025-03", "2025-05-18", 9)
        self.capture("2025-04", "2025-06-16", 7, api=None)
        report = replay.backtest(**self.options)
        jan_row, feb_row, mar, apr, may, june = report["origins"]
        self.assertIsNone(jan_row["anchor"])
        self.assertEqual(feb_row["outcome"]["blake3"], feb["blake3"])
        self.assertEqual(mar["anchor"]["period"], "2024-12")
        self.assertEqual(mar["model_horizon_months"], 3)
        self.assertEqual(mar["outcome"]["blake3"], march["blake3"])
        self.assertEqual(mar["metrics"]["heavy"]["absolute_error"], "0")
        self.assertEqual(apr["anchor"]["blake3"], jan["blake3"])
        self.assertEqual(apr["metrics"]["heavy"]["outcome_status"], "TargetShareUnresolved")
        self.assertEqual(apr["metrics"]["sour"]["absolute_error"], "1/10")
        self.assertEqual(may["anchor"]["blake3"], feb["blake3"])
        self.assertEqual(may["metrics"]["heavy"]["outcome_status"], "TargetNotCaptured")
        self.assertEqual(june["anchor"]["blake3"], revised_march["blake3"])
        self.assertEqual(report["metrics"]["heavy"], {"requested": 6, "issued": 4, "resolved_outcomes": 3,
                                                   "scored": 1, "mean_absolute_error": "0"})
        self.assertEqual(report["metrics"]["sour"], {"requested": 6, "issued": 4, "resolved_outcomes": 4,
                                                   "scored": 2, "mean_absolute_error": "1/20"})

    def test_latest_visible_unresolved_anchor_keeps_denominator(self):
        self.capture("2024-12", "2025-01-12", 2)
        self.capture("2025-01", "2025-02-15", 5, api=None)
        report = replay.backtest(**dict(self.options, first_month="2025-03", last_month="2025-03"))
        origin, = report["origins"]
        self.assertEqual(origin["anchor"]["period"], "2025-01")
        self.assertEqual(origin["metrics"]["heavy"]["forecast_status"], "AnchorShareUnresolved")
        self.assertEqual(origin["metrics"]["sour"]["forecast_share"], "1/2")
        self.assertEqual(origin["anchor"]["shares"]["heavy"]["share_bounds_all_receipts"], {"min": "0", "max": "1/2"})
        self.assertIsNone(report["metrics"]["heavy"]["mean_absolute_error"])

    def test_future_editions_are_invisible_and_used_payloads_are_reverified(self):
        loc = self.capture("2024-12", "2025-01-15", 3)
        self.capture("2025-01", "2025-02-19", 8)
        options = dict(self.options, last_month="2025-02", as_of="2025-02-01T12:00:00Z")
        report = replay.backtest(**options)
        self.assertIsNone(report["origins"][0]["outcome"])
        self.assertEqual(report["origins"][1]["metrics"]["heavy"]["forecast_share"], "3/10")
        Path(self.store, loc["blake3"][7:]).write_bytes(b"tamper")
        with self.assertRaises(ff.Refused) as error:
            replay.backtest(**options)
        self.assertEqual(error.exception.code, 505)

    def test_cli_with_empty_archive_preserves_all_origins_and_requires_budget(self):
        args = [sys.executable, replay.__file__, "--ledger", self.ledger, "--store", self.store,
                "--first-month", "2025-01", "--last-month", "2025-02", "--as-of", self.options["as_of"],
                "--lead-days", "3", "--region", "PADD 2", "--basis", "processing", "--heavy-below-api", "22",
                "--sour-above-pct", "1"]
        run = subprocess.run(args, capture_output=True, text=True)
        self.assertEqual((run.returncode, json.loads(run.stdout)["code"]), (2, 919))
        run = subprocess.run(args + BUDGET, capture_output=True, text=True)
        self.assertEqual(run.returncode, 0, run.stderr + run.stdout)
        report = json.loads(run.stdout)
        self.assertEqual((report["metrics"]["sour"]["requested"], report["metrics"]["sour"]["issued"]), (2, 0))
        self.assertEqual(report["origins"][0]["decision_at"], "2024-12-29T00:00:00Z")

    def test_window_identity_and_cutoffs_fail_without_leaking_targets(self):
        for updates, code in (({"lead_days": 0}, 902), ({"first_month": "2025-09"}, 902),
                              ({"region": "named processor"}, 902), ({"heavy_below_api": None}, 902),
                              ({"as_of": "2025-01-15T00:00:00Z"}, 510)):
            with self.subTest(updates=updates), self.assertRaises(ff.Refused) as error:
                replay.backtest(**dict(self.options, **updates))
            self.assertEqual(error.exception.code, code)


if __name__ == "__main__":
    unittest.main()
