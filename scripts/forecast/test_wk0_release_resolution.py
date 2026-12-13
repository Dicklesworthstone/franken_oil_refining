#!/usr/bin/env python3
"""Publisher WPSR capture through real signed WK0 forecasts, scorecards and history.

HTTP bodies and the later decision clock are explicit fixtures. Registration,
git publication, both RFC 3161 signatures and both verification paths are real.
"""
import contextlib
import copy
import datetime as dt
import io
import json
import os
import sys
import unittest
from pathlib import Path
from unittest import mock
from zoneinfo import ZoneInfo

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import forl_forecast as ff
import observed_score_history as history
import test_bd_015 as t15
import test_wpsr_releases as source_tests
import wk0_registrations as wk0
import wpsr_releases as wpsr


def setUpModule():
    t15.setUpModule()


def tearDownModule():
    t15.tearDownModule()


def at(day, hour=12):
    return dt.datetime.combine(day, dt.time(hour), dt.timezone.utc)


def cli(case, clock, operation, *extra):
    output = io.StringIO()
    with mock.patch.object(ff, "now", return_value=clock), contextlib.redirect_stdout(output):
        code = wk0.main([operation, "--ledger", case.ledger, "--store", case.store, *extra, *t15.BUDGET])
    return code, json.loads(output.getvalue())


def make_case(target, release_due=None, preregister=False):
    case = t15.Case(tsas=("local-a", "local-b"))
    case.store = os.path.join(case.e.d, "archive")
    if preregister:
        case.prereg = case.preregister()["blake3"]
    case.question = t15.question(
        family="F1", region="PADD 3", series="PET.W_NA_YUP_R30_PER.W", unit="percent",
        target_week=target.isoformat(),
        release=f"WPSR for the week ending {target.isoformat()}, first release",
        release_due=release_due or ff.iso(at(target + dt.timedelta(days=5), 20)),
        horizon={"start": ff.iso(at(target - dt.timedelta(days=6), 0)),
                 "end": ff.iso(at(target + dt.timedelta(days=1), 0))},
        input_urls=["https://www.eia.gov/dnav/pet/hist/LeafHandler.ashx?n=PET&s=W_NA_YUP_R30_PER&f=W"])
    case.question["inputs"][0]["url"] = case.question["input_urls"][0]
    if preregister:
        raw = b"<html>archived common template input</html>"
        digest = ff.b3(raw)
        ff.write_once(os.path.join(case.store, digest[7:]), raw)
        case.question["inputs"][0].update(blake3=digest, bytes=len(raw), utc=ff.iso(ff.now()))
    case.registration, case.companions = case.question_set(case.question)
    case.await_proven(case.registration)
    return case


def add_descriptive(case, clock, value):
    target = dt.date.fromisoformat(case.question["target_week"])
    raw = (f"<tr><td class='B6'>{target:%Y-%b}</td><td class='B5'>{target:%m/%d}&nbsp;</td>"
           f"<td class='B3'>{value}</td></tr>").encode()
    digest = ff.b3(raw)
    ff.write_once(os.path.join(case.store, digest[7:]), raw)
    ff.append_line(os.path.join(case.ledger, "inputs.jsonl"),
                   {"source_id": "SRC:EIA-03", "url": case.question["input_urls"][0], "blake3": digest,
                    "bytes": len(raw), "utc": ff.iso(clock), "time_basis": "response_complete", "http_status": 200})


def capture(case, release_date, clock):
    target = dt.date.fromisoformat(case.question["target_week"])
    page_url, bodies = source_tests.fixtures(release_date.isoformat(), target.isoformat())

    def fetch(request, **kwargs):
        return source_tests.response(request, bodies, **kwargs)

    with mock.patch.object(ff, "now", return_value=clock), mock.patch.object(wpsr.urllib.request, "urlopen", fetch):
        return wpsr.capture(page_url, case.ledger, case.store)


class Wk0ReleaseResolution(unittest.TestCase):
    def test_release_published_during_submission_validation_prevents_append(self):
        local_day = ff.now().astimezone(ZoneInfo("America/New_York")).date()
        target = local_day - dt.timedelta(days=(local_day.weekday() - 4) % 7 or 7)
        case = make_case(target, release_due=ff.iso(ff.now() + dt.timedelta(days=10)), preregister=True)
        ledger = ff.Ledger(case.ledger)
        template = json.loads(ff.read_bytes(ledger.body_path(case.registration)))
        submission = {"schema": wk0.submissions.SCHEMA, "template": case.registration,
                      "author": {"kind": "Entrant", "id": "release-race-entrant"},
                      "model": "external forecast with the admitted common input", "dist": template["dist"]}
        path = os.path.join(case.e.d, "submission.json")
        ff.write_once(path, ff.canonical(submission))
        original = ff.read_bytes(ledger.p("ledger.jsonl"))
        captured = at(local_day + dt.timedelta(days=2))
        verify = wk0.cmd_verify_prereg

        def publish_between_validation_and_lock(args):
            proof = verify(args)
            # run.score(template) has already seen an empty release index. The
            # capture publishes with the same registration lock submit will take.
            capture(case, local_day, captured)
            return proof

        with mock.patch.object(wk0, "cmd_verify_prereg", side_effect=publish_between_validation_and_lock):
            code, refused = cli(case, captured, "submit", "--submission", path)
        self.assertEqual((code, refused.get("code"), refused.get("subcase")), (3, 510, "registration"), refused)
        self.assertEqual(ff.read_bytes(ledger.p("ledger.jsonl")), original)
        self.assertTrue(os.path.exists(ledger.p("wpsr_releases.jsonl")))

    def test_capture_to_first_release_score_preserves_both_temporal_modes_and_history(self):
        today = ff.now().date()
        target = today + dt.timedelta(days=(4 - today.weekday()) % 7 + 7)
        case = make_case(target)
        released = target + dt.timedelta(days=5)
        fetched = at(released + dt.timedelta(days=1), 8)
        captured = fetched + dt.timedelta(hours=2)
        add_descriptive(case, fetched, "99.7")
        code, descriptive = cli(case, captured, "record-observed", "--as-of", ff.iso(fetched))
        self.assertEqual(code, 0, descriptive)
        old = descriptive["record"]
        row, = old["report"]["registrations"]
        self.assertEqual((row["status"], row["observed"], row["release_mode"]),
                         ("DescriptiveFirstObserved", "99.7", "RecordedBySystem"))
        code, pending = cli(case, captured, "score-observed", "--registration", case.registration,
                            "--as-of", ff.iso(fetched), "--release-mode", "PubliclyAvailableAtTime")
        self.assertEqual(code, 0, pending)
        self.assertEqual(pending["status"], "PendingFirstReleaseEvidence")
        self.assertNotIn("crps", pending)

        capture(case, released, captured)
        edition = wpsr.select(case.ledger, case.store, target.isoformat(), ff.iso(captured), "RecordedBySystem")
        expected = next(row["value"] for row in edition["rows"] if row["series"] == case.question["series"])
        self.assertNotEqual(expected, "99.7")
        code, scored = cli(case, captured, "record-observed", "--expected-head", descriptive["head"])
        self.assertEqual(code, 0, scored)
        self.assertEqual(scored["record"]["supersedes"], descriptive["head"])
        report = scored["record"]["report"]
        row, = report["registrations"]
        self.assertEqual((row["status"], row["observed"], row["official_resolution"]),
                         ("DescriptiveFirstRelease", expected, "FirstRelease"))
        self.assertEqual(row["outcome_basis"], "PublisherArchivedCurrentWeek")
        self.assertEqual(row["archive"]["blake3"], edition["bundle"]["blake3"])
        self.assertFalse(report["qualification_asserted"])
        self.assertEqual({r["registration"] for r in row["companions"]}, set(case.companions.values()))
        self.assertTrue(all(r["outcome_basis"] == "PublisherArchivedCurrentWeek" for r in report["comparisons"]))
        cohort, = report["common_question_comparisons"]
        self.assertEqual((cohort["outcome_basis"], cohort["author_filled"], cohort["baseline_filled"]),
                         ("PublisherArchivedCurrentWeek", 1, 0))
        self.assertTrue(all(r["outcome_basis"] == "PublisherArchivedCurrentWeek"
                            for r in report["descriptive_calibration"]))
        self.assertIn("wpsr_releases.jsonl", scored["record"]["evidence"]["ledger_files"])
        self.assertIn("wpsr_releases.py", scored["record"]["evidence"]["scorer_files"])

        # The same historical instant has different, explicitly requested information sets.
        code, recorded = cli(case, captured, "score-observed", "--registration", case.registration,
                             "--as-of", ff.iso(fetched), "--release-mode", "RecordedBySystem")
        self.assertEqual(code, 0, recorded)
        self.assertEqual((recorded["status"], recorded["observed"]), ("DescriptiveFirstObserved", "99.7"))
        code, public = cli(case, captured, "score-observed", "--registration", case.registration,
                           "--as-of", ff.iso(fetched), "--release-mode", "PubliclyAvailableAtTime")
        self.assertEqual(code, 0, public)
        self.assertEqual((public["status"], public["observed"], public["release_mode"]),
                         ("DescriptiveFirstRelease", expected, "PubliclyAvailableAtTime"))
        before_latest = (dt.datetime.fromisoformat(edition["availability"]["latest"].replace("Z", "+00:00"))
                         - dt.timedelta(seconds=1))
        code, not_visible = cli(case, captured, "score-observed", "--registration", case.registration,
                                "--as-of", ff.iso(before_latest), "--release-mode", "PubliclyAvailableAtTime")
        self.assertEqual(code, 0, not_visible)
        self.assertEqual(not_visible["status"], "PendingFirstReleaseEvidence")
        code, public_snapshot = cli(case, captured, "record-observed", "--as-of", ff.iso(fetched),
                                    "--release-mode", "PubliclyAvailableAtTime")
        self.assertEqual(code, 0, public_snapshot)
        self.assertTrue(public_snapshot["appended"])
        self.assertEqual(public_snapshot["record"]["report"]["release_mode"], "PubliclyAvailableAtTime")
        code, repeated = cli(case, captured, "record-observed", "--as-of", ff.iso(fetched),
                             "--release-mode", "PubliclyAvailableAtTime")
        self.assertEqual(code, 0, repeated)
        self.assertFalse(repeated["appended"])
        code, retained = cli(case, captured, "score-history", "--expected-head", descriptive["head"])
        self.assertEqual(code, 0, retained)
        self.assertEqual(retained["records"], [old, scored["record"], public_snapshot["record"]])

        abstain = case.register(case.question, "forecast", registrations=case.companions, dist={"kind": "abstain"})
        case.full(abstain)
        case.await_proven(abstain)
        code, abstained = cli(case, captured, "score-observed", "--registration", abstain)
        self.assertEqual(code, 0, abstained)
        self.assertEqual((abstained["status"], abstained["official_resolution"]), ("Abstained", "FirstRelease"))
        self.assertEqual(abstained["archive"]["blake3"], edition["bundle"]["blake3"])
        self.assertEqual(abstained["outcome_basis"], "PublisherArchivedCurrentWeek")

        raw_path = Path(case.store, edition["bundle"]["blake3"][7:])
        raw_path.write_bytes(raw_path.read_bytes() + b"tampered")
        code, corrupt = cli(case, captured, "score-observed", "--registration", case.registration)
        self.assertEqual((code, corrupt["code"]), (8, 505))

    def test_registration_during_uncertain_release_day_is_excluded_from_scores_and_count(self):
        local_day = ff.now().astimezone(ZoneInfo("America/New_York")).date()
        target = local_day - dt.timedelta(days=(local_day.weekday() - 4) % 7 or 7)
        case = make_case(target, release_due=ff.iso(ff.now() + dt.timedelta(days=10)))
        captured = at(local_day + dt.timedelta(days=2))
        capture(case, local_day, captured)
        edition = wpsr.select(case.ledger, case.store, target.isoformat(), ff.iso(captured), "RecordedBySystem")
        proof = ff.epoch(case.e.env(case.registration)["proven_commit_time"])
        self.assertLessEqual(ff.epoch(edition["availability"]["earliest"]), proof)
        self.assertLess(proof, ff.epoch(edition["availability"]["latest"]))
        code, refused = cli(case, captured, "score-observed", "--registration", case.registration)
        self.assertEqual((code, refused["code"], refused["subcase"]), (3, 510, "registration"))
        code, scorecard = cli(case, captured, "scorecard-observed")
        self.assertEqual(code, 0, scorecard)
        self.assertEqual(scorecard["by_status"], {"Excluded": 1})
        self.assertEqual(scorecard["comparisons"], [])
        code, count = cli(case, captured, "count")
        self.assertEqual(code, 3, count)
        row = next(row for row in count["registrations"] if row["id"] == case.registration)
        self.assertFalse(row["counted"])
        self.assertTrue(any("510 lookahead_violation" in why for why in row["why"]), row)

    def test_release_binding_refuses_wrong_units_periods_and_reconstructed_payloads(self):
        q = t15.question(target_week="2030-01-04", input_urls=["https://www.eia.gov/test"],
                         horizon={"start": "2029-12-29T00:00:00Z", "end": "2030-01-05T00:00:00Z"})
        edition = {"source_id": "SRC:EIA-03", "target_week": q["target_week"],
                   "payload_kind": "ObservedPayload", "provenance": "PublisherArchivedCurrentWeek",
                   "binding_verified": True, "captured_utc": "2030-01-10T12:00:00Z",
                   "release_label": "WPSR:2030-01-09", "release_date": "2030-01-09",
                   "availability": {"earliest": "2030-01-09T05:00:00Z", "latest": "2030-01-10T04:59:59Z",
                                    "basis": "ReleaseCalendar"},
                   "bundle": {"blake3": "blake3:" + "1" * 64, "bytes": 1},
                   "rows": [{"series": q["series"], "period": q["target_week"], "value": "91.5", "unit": "percent",
                             "region": "PADD 3", "observation_kind": "ReportedPercent", "table": "table2",
                             "published_value": "91.5", "published_unit": "Percent"}]}
        for field, bad in (("unit", "thousand barrels"), ("period", "2029-12-28"),
                           ("region", "PADD 2"), ("observation_kind", "PeriodEndStock")):
            changed = copy.deepcopy(edition)
            changed["rows"][0][field] = bad
            with (self.subTest(field=field), mock.patch.object(wpsr, "releases", return_value=[]),
                  mock.patch.object(wpsr, "select_verified", return_value=changed)):
                with self.assertRaises(ff.Refused) as raised:
                    wk0.first_release(q, ff.Ledger("unused"), "unused", "2030-01-10T12:00:00Z", "RecordedBySystem")
                self.assertEqual(raised.exception.code, 213)
        for change in ({"payload_kind": "ReconstructedLatest"}, {"binding_verified": False},
                       {"provenance": "FirstFetch"}):
            with (self.subTest(change=change), mock.patch.object(wpsr, "releases", return_value=[]),
                  mock.patch.object(wpsr, "select_verified", return_value=dict(edition, **change))):
                with self.assertRaises(ff.Refused) as raised:
                    wk0.first_release(q, ff.Ledger("unused"), "unused", "2030-01-10T12:00:00Z", "RecordedBySystem")
                self.assertEqual(raised.exception.code, 510)


if __name__ == "__main__":
    unittest.main(verbosity=2)
