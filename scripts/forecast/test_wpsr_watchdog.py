"""Operational watchdog regressions using real archive parsing and retained bytes.

Only HTTP transport and the current clock are substituted. Release identity,
content addressing, correction checks and offline rereading use production code.
"""
import contextlib
import copy
import datetime as dt
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import forl_forecast as ff
import frozen_questions
import test_wpsr_releases as fixtures
import wpsr_releases as releases
import wpsr_watchdog as watchdog


NOW = dt.datetime(2030, 2, 1, tzinfo=dt.timezone.utc)
WEEK = "2030-01-04"
EXPECTED = "2030-01-09T15:30:00Z"
DEADLINE = "2030-01-09T16:30:00Z"


def slot(week=WEEK, expected=EXPECTED, grace=3600, tables=(2, 4)):
    return {"target_week": week, "expected_utc": expected, "grace_seconds": grace,
            "tables": list(tables), "consumers": ["wk0.forecasts", "refinery.data"]}


def schedule(rows=None):
    return {"schema": watchdog.SCHEDULE_SCHEMA, "source_id": releases.SOURCE,
            "calendar": {"id": "publisher-fixture-2030", "source_url": watchdog.SCHEDULE_URL},
            "releases": rows if rows is not None else [slot()]}


def question(qid, table=2, week=WEEK, **extra):
    return {"qid": qid, "source_id": releases.SOURCE, "target_week": week,
            "series": releases.series(table, 3), **extra}


class Watchdog(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="forl-wpsr-watch-")
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.ledger, self.store = str(self.root / "ledger"), str(self.root / "store")
        self.schedule_path, self.questions_path = self.root / "schedule.json", self.root / "questions.json"
        self.write_schedule(schedule())
        self.questions_path.write_text(json.dumps({"questions": [question("utilization"), question("crude", 4)]}))
        self.bodies = {}
        clock = mock.patch.object(ff, "now", return_value=NOW)
        transport = mock.patch.object(releases.urllib.request, "urlopen",
                                      side_effect=lambda request, **kwargs: fixtures.response(request, self.bodies, **kwargs))
        clock.start()
        transport.start()
        self.addCleanup(clock.stop)
        self.addCleanup(transport.stop)

    def write_schedule(self, value):
        self.schedule_path.write_text(json.dumps(value))

    def capture(self, at, date="2030-01-09", week=WEEK, tables=(2, 4)):
        url, bodies = fixtures.fixtures(date, week, tables=tables)
        self.bodies.update(bodies)
        time = dt.datetime.fromisoformat(at.replace("Z", "+00:00"))
        with mock.patch.object(ff, "now", return_value=time):
            return releases.capture(url, self.ledger, self.store, tables=tables)

    def report(self, at="2030-01-10T12:00:00Z", mode="RecordedBySystem", questions=True):
        with mock.patch.object(releases.urllib.request, "urlopen", side_effect=AssertionError("watchdog must be offline")):
            return watchdog.report(str(self.schedule_path), self.ledger, self.store, at, mode,
                                   str(self.questions_path) if questions else None)

    def tables(self, report, index=0):
        return {row["table"]: row for row in report["releases"][index]["tables"]}

    def snapshot(self):
        return {str(path.relative_to(self.root)): path.read_bytes() for path in self.root.rglob("*") if path.is_file()}

    def cli(self, at="2030-01-10T12:00:00Z", budget=True, **extra):
        args = ["--schedule", str(self.schedule_path), "--ledger", self.ledger, "--store", self.store,
                "--as-of", at, "--mode", "RecordedBySystem", "--questions", str(self.questions_path)]
        if budget:
            args += ["--cores", "1", "--mem-gb", "1", "--wall-min", "1"]
        for key, value in extra.items():
            args += ["--" + key, str(value)]
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            code = watchdog.main(args)
        return code, json.loads(output.getvalue())

    def test_absent_archive_distinguishes_not_due_grace_and_overdue(self):
        before = self.snapshot()
        for at, status in (("2030-01-09T15:29:59Z", "NotYetDue"),
                           (EXPECTED, "AwaitingRelease"), (DEADLINE, "AwaitingRelease"),
                           ("2030-01-09T16:30:00.000001Z", "Overdue")):
            with self.subTest(at=at):
                report = self.report(at)
                self.assertEqual(report["releases"][0]["status"], status)
                self.assertEqual(self.tables(report)[2]["release_evidence"], "NotObserved")
                self.assertEqual(self.tables(report)[2]["publisher_timing"], "Unknown")
                self.assertFalse(report["qualification_asserted"])
                self.assertEqual(report["stale_questions"], ["crude", "utilization"] if status == "Overdue" else [])
        self.assertEqual(report["monitored_health"], "Delayed")
        self.assertEqual(self.tables(report)[2]["stale_interval"], {
            "after_utc": DEADLINE, "through_utc": "2030-01-09T16:30:00.000001Z",
            "recovery_availability": None, "current": True})
        self.assertEqual(report["consumers"][0]["stale_releases"], [WEEK])
        self.assertEqual(self.snapshot(), before)
        self.assertFalse(Path(self.ledger).exists())
        self.assertFalse(Path(self.store).exists())

    def test_capture_at_deadline_is_on_time_and_later_recapture_keeps_first_arrival(self):
        original = self.capture(DEADLINE)
        self.capture("2030-01-10T18:00:00Z")
        at_boundary = self.report(DEADLINE)
        self.assertEqual(at_boundary["releases"][0]["status"], "OnTime")
        self.assertEqual(at_boundary["monitored_health"], "Active")
        self.assertEqual(self.tables(at_boundary)[2]["evidence"]["bundle"], original["bundle"])
        self.assertEqual(self.tables(self.report("2030-01-11T00:00:00Z"))[2]["evidence"]["bundle"], original["bundle"])
        self.assertIsNone(self.tables(at_boundary)[2]["stale_interval"])
        self.assertEqual(self.tables(at_boundary)[2]["delay_seconds"], {"minimum": "0", "maximum": "0"})

    def test_late_capture_recovers_without_backdating_historical_read(self):
        self.capture("2030-01-10T12:00:00Z")
        pending = self.report("2030-01-10T11:59:59Z")
        self.assertEqual(pending["releases"][0]["status"], "Overdue")
        self.assertIsNone(self.tables(pending)[2]["evidence"])
        recovered = self.report()
        row = self.tables(recovered)[2]
        self.assertEqual(row["status"], "Recovered")
        self.assertEqual(row["delay_seconds"], {"minimum": "70200", "maximum": "70200"})
        self.assertEqual(row["stale_interval"]["after_utc"], DEADLINE)
        self.assertEqual(row["stale_interval"]["recovery_availability"]["latest"], "2030-01-10T12:00:00.000000Z")
        self.assertFalse(row["stale_interval"]["current"])
        self.assertEqual(recovered["stale_questions"], [])
        self.assertEqual(recovered["monitored_health"], "Active")
        self.assertEqual(row["publisher_timing"], "Indeterminate")

    def test_partial_tables_recover_only_their_own_questions(self):
        early = self.capture("2030-01-09T16:00:00Z", tables=(2,))
        first = self.report("2030-01-09T17:00:00Z")
        rows = self.tables(first)
        self.assertEqual((rows[2]["status"], rows[4]["status"]), ("OnTime", "Overdue"))
        self.assertEqual(first["stale_questions"], ["crude"])
        late = self.capture("2030-01-10T12:00:00Z")
        second = self.report()
        rows = self.tables(second)
        self.assertEqual((rows[2]["status"], rows[4]["status"]), ("OnTime", "Recovered"))
        self.assertEqual(rows[2]["evidence"]["bundle"], early["bundle"])
        self.assertEqual(rows[4]["evidence"]["bundle"], late["bundle"])
        self.assertEqual(second["stale_questions"], [])
        self.assertEqual(second["releases"][0]["status"], "Recovered")

    def test_explicit_holiday_shift_is_used_without_weekday_inference(self):
        self.write_schedule(schedule([slot(expected="2030-01-10T16:00:00Z")]))
        wednesday = self.report("2030-01-09T23:00:00Z")
        self.assertEqual(wednesday["releases"][0]["status"], "NotYetDue")
        self.capture("2030-01-10T16:20:00Z", date="2030-01-10")
        thursday = self.report("2030-01-10T16:20:00Z")
        self.assertEqual(thursday["releases"][0]["status"], "OnTime")
        self.assertEqual(thursday["releases"][0]["deadline_utc"], "2030-01-10T17:00:00Z")

    def test_old_republication_does_not_satisfy_another_scheduled_week(self):
        self.write_schedule(schedule([slot(), slot("2030-01-11", "2030-01-16T15:30:00Z")]))
        self.capture("2030-01-09T16:00:00Z")
        self.capture("2030-01-17T12:00:00Z")  # Same old edition fetched again, after the new deadline.
        report = self.report("2030-01-17T12:00:00Z")
        self.assertEqual([row["status"] for row in report["releases"]], ["OnTime", "Overdue"])
        self.capture("2030-01-17T12:10:00Z", date="2030-01-16", week="2030-01-11")
        report = self.report("2030-01-17T12:10:00Z")
        # Fixture numerical values are identical. The independently evidenced
        # new reporting week, not whether its values changed, establishes arrival.
        self.assertEqual([row["status"] for row in report["releases"]], ["OnTime", "Recovered"])
        self.assertEqual(self.tables(report, 1)[2]["evidence"]["target_week"], "2030-01-11")

    def test_publisher_day_interval_does_not_claim_exact_timing(self):
        self.capture("2030-01-11T12:00:00Z")
        before = self.report("2030-01-09T04:59:59Z", "PubliclyAvailableAtTime")
        self.assertEqual(self.tables(before)[2]["release_evidence"], "NotObserved")
        uncertain = self.report("2030-01-09T17:00:00Z", "PubliclyAvailableAtTime")
        row = self.tables(uncertain)[2]
        self.assertEqual((row["status"], row["release_evidence"]), ("AvailabilityUncertain", "IntervalOnly"))
        self.assertEqual(uncertain["stale_questions"], [])
        self.assertEqual(uncertain["uncertain_questions"], ["crude", "utilization"])
        self.assertIsNone(row["stale_interval"])
        observed = self.report("2030-01-10T05:00:00Z", "PubliclyAvailableAtTime")
        row = self.tables(observed)[2]
        self.assertEqual((row["status"], row["release_evidence"]), ("ObservedTimingUncertain", "Observed"))
        self.assertEqual(row["publisher_timing"], "Indeterminate")
        self.assertEqual(row["delay_seconds"], {"minimum": "0", "maximum": "45000"})
        self.assertEqual(observed["monitored_health"], "Active")
        self.assertFalse(row["stale"])

    def test_public_bounds_establish_on_time_or_late_only_when_disjoint_from_deadline(self):
        self.capture("2030-01-11T12:00:00Z")
        self.write_schedule(schedule([slot(grace=14 * 3600)]))
        on_time = self.report("2030-01-10T06:00:00Z", "PubliclyAvailableAtTime")
        self.assertEqual(self.tables(on_time)[2]["status"], "OnTime")
        self.assertEqual(self.tables(on_time)[2]["publisher_timing"], "OnTime")
        # Use another archive to establish an actual next-day edition without
        # creating two conflicting edition identities for the same reporting week.
        self.ledger, self.store = str(self.root / "late-ledger"), str(self.root / "late-store")
        self.write_schedule(schedule())
        self.capture("2030-01-11T12:00:00Z", date="2030-01-10")
        late = self.report("2030-01-11T05:00:00Z", "PubliclyAvailableAtTime")
        row = self.tables(late)[2]
        self.assertEqual((row["status"], row["publisher_timing"]), ("Recovered", "Late"))
        self.assertEqual(row["delay_seconds"], {"minimum": "45000", "maximum": "131400"})
        self.assertEqual(row["stale_interval"]["recovery_availability"]["basis"], "ReleaseCalendar")

    def test_known_conflicting_edition_invalidates_even_an_earlier_read(self):
        self.capture("2030-01-09T16:00:00Z")
        self.capture("2030-01-11T12:00:00Z", date="2030-01-10")
        with self.assertRaises(ff.Refused) as caught:
            self.report("2030-01-09T17:00:00Z")
        self.assertEqual((caught.exception.code, caught.exception.kw.get("subcase")), (510, "release_ambiguous"))

    def test_archive_corruption_and_forged_index_identity_are_not_missing_release_status(self):
        bundle = self.capture("2030-01-09T16:00:00Z")
        payload = Path(self.store, bundle["evidence"]["payloads"][0]["blake3"][7:])
        original = payload.read_bytes()
        payload.write_bytes(b"changed")
        self.assertEqual(self.cli()[0], 8)
        payload.write_bytes(original)
        path = Path(self.ledger, releases.INDEX)
        entry = json.loads(path.read_text())
        entry["target_week"] = "2030-01-11"
        path.write_text(json.dumps(entry) + "\n")
        code, result = self.cli()
        self.assertEqual((code, result["code"]), (5, 902))

    def test_question_coverage_is_explicit_and_table_specific(self):
        self.write_schedule(schedule([slot(tables=(2,))]))
        questions = [question("api-id", series="W_NA_YUP_R30_PER"),
                     question("unmonitored", 4), question("next-week", week="2030-01-11"),
                     question("unsupported", series="PET.UNSUPPORTED.W"),
                     question("other-source", source_id="SRC:CA-13")]
        self.questions_path.write_text(json.dumps({"questions": questions}))
        report = self.report()
        self.assertEqual(report["question_coverage"]["matched"], ["api-id"])
        self.assertEqual(report["stale_questions"], ["api-id"])
        reasons = {row["qid"]: row["reason"] for row in report["question_coverage"]["uncovered"]}
        self.assertEqual(reasons, {"unmonitored": "TableNotMonitored", "next-week": "ReportingWeekNotScheduled",
                                  "unsupported": "SeriesOutsideWatchScope", "other-source": "SourceOutsideWatchScope"})
        absent = self.report(questions=False)
        self.assertEqual(absent["question_coverage"]["scope"], "NotSupplied")
        self.assertEqual(absent["stale_questions"], [])
        # A duplicate source key must not silently turn an overdue WPSR
        # dependency into an out-of-scope source through JSON last-key wins.
        raw = json.dumps({"questions": [question("duplicate-source")]})
        raw = raw.replace('"source_id": "SRC:EIA-03"',
                          '"source_id": "SRC:EIA-03", "source_id": "SRC:CA-13"')
        self.questions_path.write_text(raw)
        self.assertEqual(self.cli()[1]["code"], 902)

    def test_changed_frozen_question_is_rejected_and_reader_does_not_rewrite_it(self):
        original = self.questions_path.read_bytes()
        digest = ff.b3(original)
        archive = Path(frozen_questions.archive_path(self.ledger, digest))
        archive.parent.mkdir(parents=True)
        archive.write_bytes(original)
        self.questions_path.write_text(json.dumps({"questions": [question("utilization", 4)]}))
        before = self.snapshot()
        with self.assertRaises(ff.Refused) as caught:
            self.report()
        self.assertEqual(caught.exception.code, 505)
        self.assertEqual(self.snapshot(), before)

    def test_invalid_or_undeclared_schedule_fields_refuse_before_archive_read(self):
        base = schedule()
        variants = []
        for change in ({"grace_seconds": -1}, {"grace_seconds": True}, {"grace_seconds": 0.5},
                       {"tables": [2, 2]}, {"tables": [True]}, {"tables": []},
                       {"consumers": ["same", "same"]}, {"expected_utc": "2030-01-09T15:30:00.1Z"},
                       {"expected_utc": "2030-01-04T23:00:00Z"}, {"target_week": "2030-01-05"}):
            value = copy.deepcopy(base)
            value["releases"][0].update(change)
            variants.append(value)
        value = copy.deepcopy(base)
        del value["releases"][0]["grace_seconds"]
        variants.append(value)
        value = copy.deepcopy(base)
        value["releases"] *= 2
        variants.append(value)
        value = copy.deepcopy(base)
        value["calendar"]["source_url"] = "https://example.invalid/schedule"
        variants.append(value)
        for value in variants:
            self.write_schedule(value)
            with self.subTest(value=value), self.assertRaises(ff.Refused) as caught:
                self.report()
            self.assertEqual(caught.exception.code, 902)
        self.schedule_path.write_text('{"schema":"one","schema":"two"}')
        self.assertEqual(self.cli()[1]["code"], 902)

    def test_cli_budget_future_cutoff_missing_input_and_repeatability(self):
        self.assertEqual(self.cli(budget=False)[0], 2)
        self.assertEqual(self.cli(budget=False)[1]["code"], 919)
        self.assertEqual(self.cli(cores="nan")[1]["code"], 919)
        self.assertEqual(self.cli(at="2031-01-01T00:00:00Z")[1]["code"], 510)
        self.capture("2030-01-09T16:00:00Z")
        before = self.snapshot()
        first, second = self.cli(), self.cli()
        self.assertEqual(first[0], 0)
        self.assertEqual(first, second)
        self.assertEqual(self.snapshot(), before)
        self.assertEqual(first[1]["schedule"]["blake3"], ff.b3(self.schedule_path.read_bytes()))
        self.assertFalse(first[1]["schedule"]["publisher_schedule_independently_verified"])
        self.assertEqual(self.cli(questions=str(self.root / "absent.json"))[1]["code"], 506)


if __name__ == "__main__":
    unittest.main()
