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

    def replica(self, report, observations=None, **updates):
        value = {"schema": hc.REPLICA_SCHEMA, "case_digest": report["case_digest"], "model": "test-run",
                 "unit": "percent", "baseline": {"week": "2017-08-25", "value": "95"},
                 "observations": [{"week": "2017-09-01", "value": "70"}] if observations is None else observations}
        return dict(value, **updates)

    def test_replica_separates_baseline_bias_from_response_error(self):
        report = self.run_case()
        result = hc.compare_replica(report, self.replica(report))
        self.assertEqual(result["baseline_level_error"], "-1.0")
        self.assertEqual(result["weeks"][0]["modeled_change"], "-25")
        self.assertEqual(result["weeks"][0]["change_error"], "7.6")
        self.assertEqual(result["complete_window_summary"],
                         {"mean_absolute_change_error": "38/5", "mean_signed_change_error": "38/5",
                          "direction_matches": 1, "weeks": 1})
        for modeled in ("95", "96"):
            other = hc.compare_replica(report, self.replica(report, [{"week": "2017-09-01", "value": modeled}]))
            self.assertFalse(other["weeks"][0]["direction_matches"])
        self.assertEqual(hc.difference("1000000000000000000000000000000.0001",
                                       "1000000000000000000000000000000"), hc.Decimal("0.0001"))

    def test_partial_comparisons_account_for_both_unmatched_sides(self):
        report = self.run_case(last_week="2017-09-08")
        result = hc.compare_replica(report, self.replica(report, [{"week": "2017-09-08", "value": "83"}]))
        self.assertEqual((result["weeks_requested"], result["weeks_paired"]), (2, 0))
        self.assertIsNone(result["complete_window_summary"])
        self.assertEqual([row["observed_change"] for row in result["weeks"]], ["-32.6", None])
        self.assertEqual([row["modeled_change"] for row in result["weeks"]], [None, "-12"])
        self.assertTrue(all(row["change_error"] is None for row in result["weeks"]))

    def test_replica_identity_units_dates_and_values_are_bound(self):
        report = self.run_case()
        item = {"week": "2017-09-01", "value": "70"}
        for updates in ({"unit": "percentage points"}, {"case_digest": "wrong"},
                        {"baseline": dict(item)}, {"observations": [item, item]},
                        {"observations": [dict(item, week="2017-09-08")]},
                        {"observations": [dict(item, value="NaN")]},
                        {"observations": [dict(item, value=70)]}):
            with self.subTest(updates=updates), self.assertRaises(ff.Refused):
                hc.compare_replica(report, self.replica(report, **updates))

    def test_utilization_recovery_has_explicit_censoring_and_observed_bounds(self):
        report = self.run_case()
        self.assertEqual(report["utilization_recovery"]["status"], "unreached_by_window_end")
        self.assertEqual(report["utilization_recovery"]["days_followed_from_trough"], 0)
        self.assertEqual(report["utilization_recovery"]["half_recovered_change_pp"], "-163/10")
        self.assertEqual(self.run_case(last_week="2017-09-08")["utilization_recovery"]["status"], "incomplete_window")
        self.assertNotIn("utilization_recovery", self.run_case(series=archive.CRUDE))
        saved = hc.read_spec(archive.FIXTURES / "harvey_padd3_utilization.json")
        partial = hc.response(self.ledger, self.store, saved, "2017-09-30T00:00:00Z")
        self.assertEqual(partial["missing_reporting_weeks"], ["2017-09-08", "2017-09-15", "2017-09-22"])
        self.assertEqual(partial["weeks_observed"], 1)
        weeks = ["2017-09-01", "2017-09-08", "2017-09-15", "2017-09-22"]
        def recovery(values):
            return hc.utilization_recovery(weeks, dict(zip(weeks, map(hc.Decimal, values))))
        self.assertEqual(recovery(["0", "1", "2", "0"]), {"status": "no_observed_decline"})
        # Synthetic levels: first tied trough sets the clock; exact threshold equality counts.
        found = recovery(["-8.5", "-8.5", "-4.26", "-4.25"])
        self.assertEqual((found["trough_week"], found["last_week_below_threshold"],
                          found["first_week_at_or_above_threshold"], found["days_to_first_observed_crossing"]),
                         (weeks[0], weeks[2], weeks[3], 21))
        self.assertEqual(recovery(["-8.5", "-7", "-6", "-5"])["days_followed_from_trough"], 21)

    def test_modeled_and_observed_recovery_use_their_own_troughs(self):
        report = self.run_case()
        # Extend the real fixture with two explicitly synthetic weeks to exercise a later crossing.
        report["case"] = dict(report["case"], last_week="2017-09-15")
        report["case_digest"] = ff.b3(ff.canonical(report["case"]))
        for week, value, delta in (("2017-09-08", "76.0", "-20.0"), ("2017-09-15", "84.0", "-12.0")):
            report["observations"].append({"period": week, "value": value, "change_from_baseline": delta})
        changes = {r["period"]: hc.Decimal(r["change_from_baseline"]) for r in report["observations"]}
        report["utilization_recovery"] = hc.utilization_recovery(sorted(changes), changes)
        replica = self.replica(report, [{"week": week, "value": value} for week, value in
                                        zip(sorted(changes), ("63", "79", "87"))])
        comparison = hc.compare_replica(report, replica)
        self.assertEqual(comparison["modeled_utilization_recovery"]["days_to_first_observed_crossing"], 7)
        self.assertEqual(comparison["days_to_crossing_error"], -7)

    def test_harvey_reference_can_be_checked_across_captures(self):
        spec = hc.read_spec(archive.FIXTURES / "harvey_padd3_reference.json")
        initial = dict(spec, points=spec["points"][:2])
        report = self.run_case()
        check = hc.verify_reference(report, initial)
        self.assertEqual(check["weeks_matched"], ["2017-08-25", "2017-09-01"])
        # A bundle identifies the local capture; the publisher table identifies its original bytes.
        report["baseline"]["bundle"] = dict(report["baseline"]["bundle"], blake3="different local bundle")
        self.assertEqual(hc.verify_reference(report, initial), check)
        for field, value in (("blake3", "blake3:" + "f" * 64), ("bytes", 1), ("url", "different")):
            first = initial["points"][0]
            bad = dict(first, publisher_table=dict(first["publisher_table"], **{field: value}))
            with self.assertRaises(ff.Refused) as caught:
                hc.verify_reference(report, dict(spec, points=[bad]))
            self.assertEqual(caught.exception.code, 505)
        with self.assertRaises(ff.Refused) as caught:
            hc.verify_reference(report, spec)
        self.assertEqual(caught.exception.code, 506)
        with self.assertRaises(ff.Refused) as caught:
            hc.verify_reference(report, dict(spec, points=initial["points"] * 2))
        self.assertEqual(caught.exception.code, 902)
        # The checked-in levels reproduce the admitted three-week recovery calculation offline.
        baseline, *outcomes = spec["points"]
        changes = {p["week"]: hc.difference(p["value"], baseline["value"]) for p in outcomes}
        observed = hc.utilization_recovery(sorted(changes), changes)
        self.assertEqual((observed["status"], observed["trough_loss_pp"], observed["days_followed_from_trough"]),
                         ("unreached_by_window_end", "353/10", 7))

    def test_publisher_editions_trace_the_harvey_decline_and_partial_recovery(self):
        receipts = json.loads((archive.FIXTURES / "provenance.json").read_text())["files"]
        by_url = {r["url"]: r for r in receipts}
        def publisher(request, **kwargs):
            receipt = by_url[request.full_url]
            data = (archive.FIXTURES / receipt["path"]).read_bytes()
            self.assertEqual((ff.b3(data), len(data)), (receipt["blake3"], receipt["bytes"]))
            return archive.PublisherResponse(receipt)
        with mock.patch.object(archive.wr.urllib.request, "urlopen", side_effect=publisher):
            for stamp in ("2017_09_13", "2017_09_20"):
                address = next(r["url"] for r in receipts if r["path"] == stamp + "/edition.html")
                archive.wr.capture(address, self.ledger, self.store, tables=(2,))
        case = hc.read_spec(archive.FIXTURES / "harvey_padd3_utilization.json")
        result = hc.response(self.ledger, self.store, case, "2017-09-30T00:00:00Z")
        reference = hc.read_spec(archive.FIXTURES / "harvey_padd3_reference.json")
        self.assertEqual(len(hc.verify_reference(result, reference)["weeks_matched"]), 4)
        self.assertEqual(result["baseline"]["value"], "96.0")
        self.assertEqual([row["value"] for row in result["observations"]], ["63.4", "60.7", "73.0"])
        self.assertEqual(result["missing_reporting_weeks"], ["2017-09-22"])
        self.assertEqual(result["utilization_recovery"]["status"], "incomplete_window")
        through_sept_15 = hc.response(self.ledger, self.store, dict(case, last_week="2017-09-15"),
                                      "2017-09-30T00:00:00Z")
        self.assertEqual(through_sept_15["utilization_recovery"],
                         {"status": "unreached_by_window_end", "trough_week": "2017-09-08",
                          "trough_loss_pp": "353/10", "half_recovered_change_pp": "-353/20",
                          "last_week_below_threshold": "2017-09-15", "days_followed_from_trough": 7})

    def test_cli_replica_compares_model_levels(self):
        report = self.run_case()
        case, replica = self.root / "case.json", self.root / "replica.json"
        case.write_text(json.dumps(self.case))
        replica.write_text(json.dumps(self.replica(report)))
        argv = ["--case", str(case), "--ledger", self.ledger, "--store", self.store, "--as-of", self.cutoff,
                "--replica", str(replica), "--cores", "1", "--mem-gb", "1", "--wall-min", "1"]
        with mock.patch("builtins.print") as output:
            self.assertEqual(hc.main(argv), 0)
        result = json.loads(output.call_args.args[0])
        self.assertEqual(result["replica_comparison"]["weeks_paired"], 1)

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
