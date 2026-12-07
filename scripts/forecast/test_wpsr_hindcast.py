"""End-to-end event windows on retained editions before and after Harvey."""
import json
from pathlib import Path
import unittest
from unittest import mock

import forl_forecast as ff
import test_wpsr_history as archive
import wpsr_hindcast as hc


class EventResponse(unittest.TestCase):
    def setUp(self):
        capture = archive.HistoricalSeries()
        self.addCleanup(capture.doCleanups)
        capture.setUp()
        self.ledger, self.store = capture.ledger, capture.store
        self.root = capture.root
        self.case = {"schema": hc.CASE_SCHEMA, "event": "Harvey/Gulf utilization",
                     "series": archive.UTILIZATION, "baseline_week": "2017-08-25",
                     "first_week": "2017-09-01", "last_week": "2017-09-01",
                     "decision_at": "2017-09-01T00:00:00Z", "mode": "PubliclyAvailableAtTime"}
        self.cutoff = "2017-09-09T00:00:00Z"

    def run_case(self, **updates):
        return hc.response(self.ledger, self.store, dict(self.case, **updates), self.cutoff)

    def test_signed_change_units_and_evidence(self):
        result = self.run_case()
        self.assertEqual((result["baseline"]["value"], result["observations"][0]["value"]), ("96.0", "63.4"))
        self.assertEqual(result["observations"][0]["change_from_baseline"], "-32.6")
        self.assertEqual(result["window_extrema"]["minimum_change"], {"week": "2017-09-01", "change": "-32.6"})
        self.assertEqual(result["change_unit"], "percentage points")
        self.assertNotEqual(result["baseline"]["bundle"], result["observations"][0]["bundle"])
        self.assertFalse(result["qualification_asserted"])
        stocks = self.run_case(series=archive.CRUDE)
        self.assertEqual(stocks["change_unit"], "thousand barrels")
        self.assertEqual(stocks["observations"][0]["change_from_baseline"], "1729")
        self.assertNotEqual(result["case_digest"], stocks["case_digest"])

    def test_unseen_and_partially_seen_windows_keep_their_denominator(self):
        partial = self.run_case(last_week="2017-09-08")
        self.assertEqual((partial["weeks_requested"], partial["weeks_observed"]), (2, 1))
        self.assertEqual(partial["missing_reporting_weeks"], ["2017-09-08"])
        self.assertIsNone(partial["window_extrema"])
        self.cutoff = "2017-09-07T12:00:00Z"
        blank = self.run_case()
        self.assertEqual(blank["observations"], [])
        self.assertEqual(blank["missing_reporting_weeks"], ["2017-09-01"])
        self.assertIsNone(blank["window_extrema"])

    def test_baseline_and_outcome_cutoffs_are_independent(self):
        for updates in ({"decision_at": "2017-08-30T17:00:00Z"}, {"decision_at": "2017-09-07T04:00:00Z"},
                        {"mode": "RecordedBySystem"}):
            with self.subTest(updates=updates), self.assertRaises(ff.Refused) as caught:
                self.run_case(**updates)
            self.assertEqual(caught.exception.code, 510)
        self.cutoff = ff.iso(archive.SECOND_CAPTURE)
        replay = self.run_case(mode="RecordedBySystem", decision_at=ff.iso(archive.FIRST_CAPTURE))
        self.assertEqual(replay["weeks_observed"], 1)
        self.assertEqual(replay["information_set"], "recording-order replay")

    def test_invalid_week_or_tampered_input_fails_closed(self):
        with self.assertRaises(ff.Refused):
            self.run_case(first_week="2017-08-31")
        with self.assertRaises(ff.Refused):
            self.run_case(baseline_week="2017-09-01")
        with self.assertRaises(ff.Refused):
            self.run_case(unknown="ignored?")
        report = self.run_case()
        Path(self.store, report["baseline"]["bundle"]["blake3"][7:]).write_bytes(b"tampered")
        with self.assertRaises(ff.Refused) as caught:
            self.run_case()
        self.assertEqual(caught.exception.code, 505)

    def test_cli_reads_case_and_enforces_budget(self):
        spec = self.root / "case.json"
        spec.write_text(json.dumps(self.case))
        argv = ["--case", str(spec), "--ledger", self.ledger, "--store", self.store, "--as-of", self.cutoff]
        with mock.patch("builtins.print") as output:
            self.assertEqual(hc.main(argv), 2)
            self.assertEqual(json.loads(output.call_args.args[0])["code"], 919)
            self.assertEqual(hc.main(argv + ["--cores", "1", "--mem-gb", "1", "--wall-min", "1"]), 0)
            self.assertEqual(json.loads(output.call_args.args[0])["weeks_observed"], 1)


if __name__ == "__main__":
    unittest.main()
