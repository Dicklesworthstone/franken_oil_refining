"""Verified WPSR throughput profiles and event-window calculations."""
import contextlib
import io
import json
from pathlib import Path
import unittest
from unittest import mock

import forl_forecast as ff
import test_wpsr_history as history
import wpsr_throughput as runs


class Throughput(unittest.TestCase):
    def setUp(self):
        self.archive = history.HistoricalSeries()
        self.archive.setUp()
        self.addCleanup(self.archive.doCleanups)
        self.ledger, self.store = self.archive.ledger, self.archive.store

    def profile(self, week="2017-09-01", cutoff="2017-09-09T00:00:00Z", mode="PubliclyAvailableAtTime"):
        return runs.profile(self.ledger, self.store, week, cutoff, mode)

    def test_archive_profile_preserves_published_totals_and_region_rates(self):
        point = self.profile()
        self.assertEqual(point["regions"]["US"]["crude_inputs"], "14472")
        self.assertEqual(point["regions"]["PADD 3"], {"crude_inputs": "6026", "gross_inputs": "6178",
                                                       "operable_capacity": "9752", "utilization": "63.4"})
        self.assertEqual(point["regions"]["PADD 2"]["utilization"], "101.6")
        self.assertEqual(len(point["regions"]), 6)
        self.assertEqual(point["publisher_table"]["blake3"],
                         self.archive.receipts[point["publisher_table"]["url"]]["blake3"])
        self.assertEqual(point["bundle"], self.archive.bundles[1]["bundle"])
        self.assertFalse(point["qualification_asserted"])

    def test_visibility_and_content_addressed_integrity(self):
        for cutoff, mode in [("2017-09-07T12:00:00Z", "PubliclyAvailableAtTime"),
                             ("2017-09-09T00:00:00Z", "RecordedBySystem")]:
            with self.assertRaises(ff.Refused) as caught:
                self.profile(cutoff=cutoff, mode=mode)
            self.assertEqual(caught.exception.code, 510)
        point = self.profile(cutoff=ff.iso(history.SECOND_CAPTURE), mode="RecordedBySystem")
        Path(self.store, point["publisher_table"]["blake3"][7:]).write_bytes(b"truncated")
        with self.assertRaises(ff.Refused) as caught:
            self.profile()
        self.assertEqual(caught.exception.code, 505)

    def test_wrong_week_and_incomplete_or_suppressed_table_refuse(self):
        raw = (history.FIXTURES / "2017_09_07" / "table2.csv").read_bytes()
        for data, week in [(raw, "2017-08-25"), (raw.replace(b'"6,026"', b'"--"', 1), "2017-09-01"),
                           (raw.replace(b"Gulf Coast (PADD 3)", b"Midwest (PADD 2)", 1), "2017-09-01"),
                           (raw.replace(b"Gross Inputs", b"Unrelated Inputs", 1), "2017-09-01")]:
            with self.assertRaises(ff.Refused):
                runs.parse_table2(data, week)

    def test_harvey_three_week_volume_and_missing_fourth_week(self):
        case = json.loads((history.FIXTURES / "harvey_padd3_utilization.json").read_text())
        with mock.patch.object(history.wr.urllib.request, "urlopen", side_effect=self.archive.response):
            for stamp in ("2017_09_13", "2017_09_20"):
                url = next(url for url, row in self.archive.receipts.items() if row["path"] == stamp + "/edition.html")
                history.wr.capture(url, self.ledger, self.store, tables=(2,))
        cutoff = "2017-09-30T00:00:00Z"
        full = runs.event(self.ledger, self.store, dict(case, last_week="2017-09-15"), cutoff)
        self.assertEqual(full["baseline"]["crude_inputs"], "9293")
        self.assertEqual([r["crude_inputs"] for r in full["observations"]], ["6026", "5721", "6982"])
        self.assertEqual(full["window_volume_change_thousand_barrels"],
                         {"crude_inputs": "-64050", "gross_inputs": "-62048"})
        self.assertEqual(full["observations"][0]["change_from_baseline"],
                         {"crude_inputs": "-3267", "gross_inputs": "-3180", "operable_capacity": "0",
                          "utilization": "-163/5"})
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            self.assertEqual(runs.main(["event", "--case", str(history.FIXTURES / "harvey_padd3_utilization.json"),
                                        "--ledger", self.ledger, "--store", self.store, "--as-of", cutoff,
                                        "--cores", "1", "--mem-gb", "1", "--wall-min", "1"]), 0)
        partial = json.loads(output.getvalue())
        self.assertEqual((partial["weeks_observed"], partial["weeks_requested"]), (3, 4))
        self.assertEqual(partial["missing_reporting_weeks"], ["2017-09-22"])
        self.assertEqual(partial["observed_weeks_volume_change_thousand_barrels"],
                         full["window_volume_change_thousand_barrels"])
        self.assertIsNone(partial["window_volume_change_thousand_barrels"])

    def test_event_preserves_positive_differences_and_lookahead_rules(self):
        case = json.loads((history.FIXTURES / "harvey_padd3_utilization.json").read_text())
        case.update(series=history.wr.series(2, 1), last_week="2017-09-01")
        result = runs.event(self.ledger, self.store, case, "2017-09-09T00:00:00Z")
        self.assertEqual(result["window_volume_change_thousand_barrels"]["crude_inputs"], "147")
        unseen = runs.event(self.ledger, self.store, case, case["decision_at"])
        self.assertIsNone(unseen["observed_weeks_volume_change_thousand_barrels"])
        with self.assertRaises(ff.Refused) as caught:
            runs.event(self.ledger, self.store, dict(case, decision_at="2017-09-07T12:00:00Z"),
                       "2017-09-09T00:00:00Z")
        self.assertEqual(caught.exception.code, 510)
        with self.assertRaises(ff.Refused):
            runs.event(self.ledger, self.store, dict(case, series=history.CRUDE), "2017-09-09T00:00:00Z")

    def test_profile_cli(self):
        args = ["profile", "--ledger", self.ledger, "--store", self.store, "--week", "2017-09-01",
                "--as-of", "2017-09-09T00:00:00Z", "--mode", "PubliclyAvailableAtTime"]
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            self.assertEqual(runs.main(args), 2)
        self.assertEqual(json.loads(output.getvalue())["code"], 919)
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            self.assertEqual(runs.main(args + ["--cores", "1", "--mem-gb", "1", "--wall-min", "1"]), 0)
        self.assertEqual(json.loads(output.getvalue())["units"]["gross_inputs"], "thousand barrels per day")


if __name__ == "__main__":
    unittest.main()
