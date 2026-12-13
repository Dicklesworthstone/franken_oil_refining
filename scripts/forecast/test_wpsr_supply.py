"""PADD stocks-and-runs view from exact retained WPSR bytes."""
import contextlib
import datetime as dt
from fractions import Fraction
import io
import json
from pathlib import Path
import unittest
from unittest import mock

import forl_forecast as ff
import test_wpsr_history as history
import wpsr_releases as wr
import wpsr_supply as dashboard


class RegionalSupply(unittest.TestCase):
    def setUp(self):
        self.archive = history.HistoricalSeries()
        self.archive.setUp()
        self.addCleanup(self.archive.doCleanups)
        self.ledger, self.store = self.archive.ledger, self.archive.store

    def test_reported_stocks_and_derived_cover_replay_through_cli(self):
        args = ["--ledger", self.ledger, "--store", self.store, "--week", "2017-09-01",
                "--as-of", "2017-09-09T00:00:00Z", "--mode", "PubliclyAvailableAtTime",
                "--cores", "1", "--mem-gb", "1", "--wall-min", "1"]
        result = io.StringIO()
        with contextlib.redirect_stdout(result):
            self.assertEqual(dashboard.main(args), 0)
        result = json.loads(result.getvalue())
        self.assertEqual(result["coverage"], "complete")
        self.assertEqual(result["missing_inputs"], [])
        self.assertEqual(len(result["regions"]), 5)
        region = result["regions"]["PADD 3"]
        self.assertEqual(region["reported_rates"]["crude_inputs"], "6026")
        self.assertEqual(region["reported_stocks_thousand_barrels"]["commercial_crude_excluding_spr"], "231950")
        self.assertEqual(region["commercial_crude_stock_to_runs"]["days_2dp"], "38.49")
        self.assertEqual(len({s["publisher_table"]["blake3"] for s in result["sources"].values()}), 4)
        for source in result["sources"].values():
            url = source["publisher_table"]["url"]
            self.assertEqual(source["publisher_table"]["blake3"], self.archive.receipts[url]["blake3"])

    def test_separate_captures_use_the_common_cutoff_and_keep_missing_explicit(self):
        ledger = str(self.archive.root / "partial-ledger")
        address = next(url for url, meta in self.archive.receipts.items()
                       if meta["path"] == "2017_09_07/edition.html")
        times = [history.FIRST_CAPTURE, history.SECOND_CAPTURE]
        with mock.patch.object(wr.urllib.request, "urlopen", side_effect=self.archive.response):
            for tables, captured in zip([(4,), (2,)], times):
                with mock.patch.object(ff, "now", return_value=captured):
                    wr.capture(address, ledger, self.store, tables=tables)
        def view(cutoff):
            return dashboard.supply(ledger, self.store, "2017-09-01", ff.iso(cutoff), "RecordedBySystem")
        with self.assertRaises(ff.Refused):
            view(times[0] - dt.timedelta(seconds=1))
        early = view(times[0])
        self.assertIsNone(early["regions"]["PADD 1"]["reported_rates"])
        self.assertEqual(early["regions"]["PADD 1"]["commercial_crude_stock_to_runs"]["status"], "missing_input")
        self.assertEqual(early["missing_inputs"], ["refinery_runs", "total_motor_gasoline", "distillate_fuel_oil"])
        later = view(times[1])
        self.assertEqual(later["coverage"], "partial")
        self.assertEqual(later["regions"]["PADD 3"]["commercial_crude_stock_to_runs"]["days_2dp"], "38.49")
        self.assertIsNone(later["regions"]["PADD 3"]["reported_stocks_thousand_barrels"]["total_motor_gasoline"])
        self.assertNotEqual(later["sources"]["commercial_crude_excluding_spr"]["bundle"],
                            later["sources"]["refinery_runs"]["bundle"])
        receipt = later["sources"]["commercial_crude_excluding_spr"]["publisher_table"]
        Path(self.store, receipt["blake3"][7:]).write_bytes(b"wrong")
        with self.assertRaises(ff.Refused) as caught:
            view(times[1])
        self.assertEqual(caught.exception.code, 505)

    def test_comparison_separates_stock_build_from_falling_runs(self):
        argv = ["--ledger", self.ledger, "--store", self.store, "--mode", "PubliclyAvailableAtTime",
                "--week", "2017-09-01", "--as-of", "2017-09-09T00:00:00Z", "--cores", "1", "--mem-gb", "1",
                "--wall-min", "1", "--baseline-week", "2017-08-25", "--baseline-as-of", "2017-09-01T00:00:00Z"]
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            self.assertEqual(dashboard.main(argv), 0)
        report = json.loads(output.getvalue())
        before = report["baseline"]["regions"]["PADD 3"]
        after = report["current"]["regions"]["PADD 3"]
        self.assertEqual((before["commercial_crude_stock_to_runs"]["days_2dp"],
                          after["commercial_crude_stock_to_runs"]["days_2dp"]), ("24.77", "38.49"))
        change = report["changes"]["PADD 3"]
        self.assertEqual(change["stock_changes_thousand_barrels"]["commercial_crude_excluding_spr"], "1729")
        self.assertEqual(change["crude_input_rate_change_thousand_barrels_per_day"], "-3267")
        self.assertEqual(change["cover_change_days_2dp"],
                         {"stock_change_at_baseline_run": "0.19", "run_change_at_ending_stock": "13.53",
                          "total_change": "13.72"})
        self.assertEqual(Fraction(change["cover_change_days"]["total_change"]),
                         Fraction(231950, 6026) - Fraction(230221, 9293))
        self.assertEqual(Fraction(change["cover_change_days"]["stock_change_at_baseline_run"]), Fraction(1729, 9293))
        reverse = dashboard.compare_regions(after, before)
        self.assertEqual(reverse["cover_change_days_2dp"]["total_change"], "-13.72")

    def test_comparison_retains_missing_and_zero_denominators(self):
        snap = dashboard.supply(self.ledger, self.store, "2017-09-01", "2017-09-09T00:00:00Z",
                                "PubliclyAvailableAtTime")["regions"]["PADD 3"]
        zero = dict(snap, reported_rates=dict(snap["reported_rates"], crude_inputs="0"))
        change = dashboard.compare_regions(snap, zero)
        self.assertEqual((change["cover_change_status"], change["cover_change_days"]), ("zero_crude_input_rate", None))
        no_rates = dashboard.compare_regions(dict(snap, reported_rates=None), snap)
        self.assertIsNone(no_rates["cover_change_days_2dp"])
        self.assertEqual(no_rates["stock_changes_thousand_barrels"]["commercial_crude_excluding_spr"], "0")
        with self.assertRaises(ff.Refused) as caught:
            dashboard.compare(self.ledger, self.store, "2017-08-25", "2017-09-11T00:00:00Z",
                              "2017-09-01", "2017-09-10T00:00:00Z", "PubliclyAvailableAtTime")
        self.assertEqual(caught.exception.code, 510)

    def test_zero_stock_zero_run_and_rounding(self):
        self.assertEqual(dashboard.crude_cover("0", "2")["days_2dp"], "0.00")
        self.assertEqual(dashboard.crude_cover("12", "0")["status"], "zero_crude_input_rate")
        self.assertIsNone(dashboard.crude_cover(None, "0")["exact_days"])
        self.assertEqual(dashboard.crude_cover("5", "8"), {"status": "available", "exact_days": "5/8", "days_2dp": "0.62"})


if __name__ == "__main__":
    unittest.main()
