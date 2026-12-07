#!/usr/bin/env python3
"""Verified publisher history through frozen WK0 inputs and real signed forecasts.

The transport fixtures describe synthetic official editions; every capture, raw
CAS object, manifest, model, registration, local TSA signature and replay uses
the production implementation. Historical assembly never backdates a forecast.
"""
import contextlib
import copy
import datetime as dt
import io
import json
import os
import shutil
import sys
import unittest
from decimal import Decimal
from pathlib import Path
from unittest import mock

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import forl_forecast as ff
import test_bd_014 as t14
import test_bd_015 as t15
import test_wpsr_releases as source_tests
import wk0_registrations as wk0
import wpsr_model_inputs as model_inputs
import wpsr_releases as wpsr

SERIES = "PET.W_NA_YUP_R30_PER.W"


def setUpModule():
    t15.setUpModule()


def tearDownModule():
    t15.tearDownModule()


def instant(day, hour=12):
    return ff.iso(dt.datetime.combine(day, dt.time(hour), dt.timezone.utc))


def capture(ledger, store, week, value="93.2"):
    released = week + dt.timedelta(days=5)
    page, bodies = source_tests.fixtures(released.isoformat(), week.isoformat(), tables=(2,))
    table = page.rsplit("/", 1)[0] + "/csv/table2.csv"
    bodies[table] = source_tests.make_table(2, week.isoformat(),
                                           {padd: value if padd == 3 else str(80 + padd) for padd in range(1, 6)})
    with mock.patch.object(wpsr.urllib.request, "urlopen",
                           side_effect=lambda request, **kw: source_tests.response(request, bodies, **kw)):
        return wpsr.capture(page, ledger, store, tables=(2,))


def freeze(case, as_of, mode="PubliclyAvailableAtTime", *extra):
    output = io.StringIO()
    with contextlib.redirect_stdout(output):
        code = model_inputs.main(["freeze", "--ledger", case.ledger, "--store", case.store,
                                  "--series", SERIES, "--as-of", as_of, "--mode", mode, *extra, *t15.BUDGET])
    result = json.loads(output.getvalue())
    if code:
        raise AssertionError(result)
    return result


def question(case, locator, target, **changes):
    released = target + dt.timedelta(days=5)
    fields = {"input_format": model_inputs.FORMAT, "input_manifest": copy.deepcopy(locator), "decimals": 1,
              "target_week": target.isoformat(), "release_due": instant(released, 20),
              "cutoff_pinned_utc": instant(released - dt.timedelta(days=30)),
              "horizon": {"start": instant(target - dt.timedelta(days=6), 0),
                          "end": instant(target + dt.timedelta(days=1), 0)}}
    fields.update(changes)
    q = t15.question(**fields)
    q.pop("inputs")
    path = Path(case.ledger, "questions.json")
    path.write_bytes(ff.canonical({"inputs": [], "questions": [q]}))
    return q


class ArchiveModelInputs(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.directory = Path(t14.WORK, "publisher-model-inputs")
        cls.source = cls.directory / "source"
        cls.store = str(cls.directory / "cas")
        cls.source.mkdir(parents=True, exist_ok=True)
        today = ff.now().date()
        cls.anchor = today - dt.timedelta(days=(today.weekday() - 4) % 7 + 7)
        cls.target = cls.anchor + dt.timedelta(days=21)
        cls.cutoff = instant(cls.anchor + dt.timedelta(days=6))
        for index in range(160):
            week = cls.anchor - dt.timedelta(weeks=159 - index)
            value = str(Decimal("90") + Decimal((index * 7) % 17) / 10)
            capture(str(cls.source), cls.store, week, value)

    def case(self, index=None):
        case = t15.Case(tsas=("local-a", "local-b"))
        case.store = self.store
        source = self.source / wpsr.INDEX
        if index is None:
            shutil.copyfile(source, Path(case.ledger, wpsr.INDEX))
        else:
            rows = ff.read_jsonl(str(source))
            Path(case.ledger, wpsr.INDEX).write_bytes(b"".join(ff.canonical(rows[i]) + b"\n" for i in index))
        case.preregister()
        return case

    def cli(self, case, command, *extra):
        return t15.wcli(command, "--ledger", case.ledger, "--store", case.store, *extra)

    def test_capture_build_register_replay_keeps_frozen_history_and_external_context(self):
        case = self.case()
        locator = freeze(case, self.cutoff)
        self.assertEqual(locator["artifact_kind"], "DerivedInputManifest")
        self.assertGreater(ff.epoch(locator["utc"]), ff.epoch(locator["selection"]["as_of"]))
        self.assertNotIn("http_status", locator)
        self.assertNotIn("payload_kind", locator)
        q = question(case, locator, self.target)
        code, built = self.cli(case, "build")
        self.assertEqual(code, 0, built)
        row, = built["built"]
        self.assertEqual((row["anchor"], row["target"]), (self.anchor.isoformat(), self.target.isoformat()))
        self.assertEqual(row["input_manifest"], locator)
        for name in ("Persistence", "SeasonalNaive", "Entrant"):
            self.assertGreaterEqual(row[name]["n"], 100)
        self.assertEqual(self.cli(case, "build", "--inputs-as-of", self.cutoff)[0], 0)
        directory = Path(case.ledger, "drafts", q["qid"])
        original = (directory / "entrant.json").read_bytes()
        code, refused = self.cli(case, "build", "--inputs-as-of", instant(self.anchor + dt.timedelta(days=7)))
        self.assertEqual((code, refused["code"]), (8, 505), refused)
        self.assertEqual((directory / "entrant.json").read_bytes(), original)
        changed = json.loads(original)
        changed["point"] = "0"
        (directory / "entrant.json").write_bytes(ff.canonical(changed))
        code, refused = self.cli(case, "register")
        self.assertEqual((code, refused["code"]), (8, 505), refused)
        self.assertEqual(ff.Ledger(case.ledger).entries(), [])
        (directory / "entrant.json").write_bytes(original)
        with mock.patch.object(wk0, "TSAS", ("local-a", "local-b")):
            code, registered = self.cli(case, "register")
        self.assertEqual(code, 0, registered)
        ledger = ff.Ledger(case.ledger)
        self.assertEqual(len(ledger.entries()), 3)
        for entry in ledger.entries():
            body = json.loads(ff.read_bytes(ledger.body_path(entry["id"])))
            self.assertEqual(body["segment"]["inputs"], [locator])
            self.assertLessEqual(ff.epoch(locator["utc"]), ff.epoch(body["recorded"]))
            case.e.publish(entry["id"])
            code, admitted = t14.cli(case.ledger, "admit", entry["id"])
            self.assertEqual(code, 0, admitted)
            if body["author"] == wk0.ENTRANT:
                entrant, template = entry["id"], body
        case.await_proven(entrant)
        code, replay = self.cli(case, "replay")
        self.assertEqual((code, replay.get("replayed")), (0, 3), replay)
        code, pending = self.cli(case, "score-observed", "--registration", entrant)
        self.assertEqual((code, pending.get("status")), (0, "PendingObservation"), pending)
        self.assertEqual(pending["input_manifest"], locator)
        self.assertNotIn("observed", pending)
        self.assertIsNone(wk0.first_observed(q, ledger, case.store, ff.epoch(ff.iso(ff.now()))))

        submission = {"schema": wk0.submissions.SCHEMA, "template": entrant,
                      "author": {"kind": "Entrant", "id": "publisher-history-entrant"},
                      "model": "external distribution on the frozen publisher history", "dist": template["dist"]}
        path = Path(case.e.d, "submission.json")
        path.write_bytes(ff.canonical(submission))
        code, submitted = self.cli(case, "submit", "--submission", str(path))
        self.assertEqual(code, 0, submitted)
        external = json.loads(ff.read_bytes(ledger.body_path(submitted["id"])))
        self.assertEqual(external["segment"]["inputs"], [locator])
        code, reread = self.cli(case, "replay")
        self.assertEqual((code, reread.get("registrations")), (0, replay["registrations"]), reread)
        self.assertEqual(len(reread["external_submissions_verified"]), 1)

        code, saved = self.cli(case, "record-observed")
        self.assertEqual(code, 0, saved)
        scorer_files = saved["record"]["evidence"]["scorer_files"]
        self.assertIn("wpsr_model_inputs.py", scorer_files)
        self.assertIn("wpsr_history.py", scorer_files)
        captured = capture(case.ledger, case.store, self.anchor - dt.timedelta(weeks=160), "87.4")
        self.assertLessEqual(ff.epoch(captured["availability"]["latest"]), ff.epoch(self.cutoff))
        # This backfill was historically visible but absent from the frozen
        # inventory. A dynamic re-query would add a calibration error.
        code, stable = self.cli(case, "replay")
        self.assertEqual((code, stable.get("registrations")), (0, replay["registrations"]), stable)
        report = model_inputs.verify(locator, case.ledger, case.store)
        self.assertEqual(report["count"], 160)
        Path(case.ledger, "questions.json").rename(Path(case.e.d, "inactive-questions.json"))
        self.assertEqual(self.cli(case, "replay")[0], 0)
        # Publish a contradictory historical input after the initial template
        # proof, before submit takes its lock. The target remains unresolved, so
        # a fresh target-outcome check alone cannot reject this entrant.
        submission["author"]["id"] = "history-conflict-window-entrant"
        path.write_bytes(ff.canonical(submission))
        original_ledger = ff.read_bytes(ledger.p("ledger.jsonl"))
        verify = wk0.verify_input_vintage
        published = []

        def publish_after_validation(*args, **kwargs):
            result = verify(*args, **kwargs)
            if len(args) == 3 and not published:
                published.append(capture(case.ledger, case.store, self.anchor, "31.2"))
            return result

        with mock.patch.object(wk0, "verify_input_vintage", side_effect=publish_after_validation):
            code, refused = self.cli(case, "submit", "--submission", str(path))
        self.assertTrue(published)
        self.assertEqual((code, refused.get("code"), refused.get("subcase")),
                         (3, 510, "release_ambiguous"), refused)
        self.assertEqual(ff.read_bytes(ledger.p("ledger.jsonl")), original_ledger)
        # A known contradictory value cannot be hidden behind the older cutoff.
        code, conflict = self.cli(case, "replay")
        self.assertEqual((code, conflict["code"], conflict["subcase"]), (3, 510, "release_ambiguous"), conflict)

    def test_new_captures_during_companion_stamping_stop_later_registrations(self):
        for event in ("historical_conflict", "target_release"):
            with self.subTest(event=event):
                case = self.case(index=range(158) if event == "target_release" else None)
                cutoff = instant(self.anchor - dt.timedelta(days=8)) if event == "target_release" else self.cutoff
                locator = freeze(case, cutoff)
                target = self.anchor if event == "target_release" else self.target
                overrides = {"release_due": ff.iso(ff.now() + dt.timedelta(days=10))} if event == "target_release" else {}
                question(case, locator, target, **overrides)
                code, built = self.cli(case, "build")
                self.assertEqual(code, 0, built)
                call = wk0.ff_cli
                published = []

                def publish_during_timestamp(ledger, *args):
                    result = call(ledger, *args)
                    if args[0] == "timestamp" and not published:
                        published.append(capture(case.ledger, case.store, self.anchor, "31.2"))
                    return result

                with mock.patch.object(wk0, "TSAS", ("local-a", "local-b")), \
                        mock.patch.object(wk0, "ff_cli", side_effect=publish_during_timestamp):
                    code, refused = self.cli(case, "register")
                self.assertTrue(published)
                expected = "registration" if event == "target_release" else "release_ambiguous"
                self.assertEqual((code, refused.get("code"), refused.get("subcase")), (3, 510, expected), refused)
                ledger = ff.Ledger(case.ledger)
                first, = ledger.entries()
                body = json.loads(ff.read_bytes(ledger.body_path(first["id"])))
                self.assertEqual(body["segment"]["role"], "baseline")
                self.assertTrue(all(Path(ledger.receipt_dir(first["id"]), name + ".tsr").exists()
                                    for name in ("local-a", "local-b")))

    def test_frozen_identity_and_weekly_gaps_refuse_before_model_publication(self):
        case = self.case()
        locator = freeze(case, self.cutoff)
        for fields in ({"unit": "thousand barrels"}, {"series": "PET.W_NA_YUP_R10_PER.W"}, {"region": "PADD 1"}):
            with self.subTest(fields=fields):
                q = question(case, locator, self.target, **fields)
                code, refused = self.cli(case, "build")
                self.assertEqual((code, refused["code"]), (5, 902), refused)
                self.assertFalse(Path(case.ledger, "drafts", q["qid"]).exists())
        valid = question(case, locator, self.target)
        changed = copy.deepcopy(valid)
        changed["qid"] += "-changed-selection"
        changed["input_manifest"]["selection"]["mode"] = "RecordedBySystem"
        Path(case.ledger, "questions.json").write_bytes(ff.canonical({"questions": [valid, changed]}))
        code, refused = self.cli(case, "build")
        self.assertEqual((code, refused["code"]), (8, 505), refused)
        # The first question populated this command's cache using the same
        # manifest digest. Its proof must not validate another locator's mode.
        self.assertTrue(Path(case.ledger, "drafts", valid["qid"]).exists())
        self.assertFalse(Path(case.ledger, "drafts", changed["qid"]).exists())
        gap = self.case(index=[i for i in range(160) if i != 80])
        locator = freeze(gap, self.cutoff)
        q = question(gap, locator, self.target)
        code, refused = self.cli(gap, "build")
        self.assertEqual((code, refused["code"]), (5, 506), refused)
        self.assertIn("missing reporting weeks", refused["detail"])
        self.assertFalse(Path(gap.ledger, "drafts", q["qid"]).exists())

    def test_historical_assembly_can_build_but_cannot_backdate_registration(self):
        case = self.case()
        anchor = self.anchor - dt.timedelta(days=21)
        cutoff = instant(anchor + dt.timedelta(days=6))
        locator = freeze(case, cutoff, "PubliclyAvailableAtTime", "--end", anchor.isoformat())
        q = question(case, locator, anchor + dt.timedelta(days=14))
        self.assertLess(ff.epoch(q["release_due"]), ff.epoch(ff.iso(ff.now())))
        self.assertGreater(ff.epoch(locator["utc"]), ff.epoch(q["release_due"]))
        code, built = self.cli(case, "build")
        self.assertEqual(code, 0, built)
        self.assertGreaterEqual(built["built"][0]["Entrant"]["n"], 100)
        code, refused = self.cli(case, "register")
        self.assertEqual((code, refused["code"], refused["subcase"]), (3, 510, "registration"), refused)
        self.assertEqual(ff.Ledger(case.ledger).entries(), [])
        before_assembly = dt.datetime.fromisoformat(locator["utc"].replace("Z", "+00:00")) - dt.timedelta(seconds=1)
        with mock.patch.object(ff, "now", return_value=before_assembly):
            code, refused = self.cli(case, "build")
        self.assertEqual((code, refused["code"]), (3, 510), refused)

    def test_real_harvey_editions_keep_the_minimum_history_requirement(self):
        case = self.case(index=[])
        root = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "wpsr_archive"
        for released, week in (("2017-08-30", "2017-08-25"), ("2017-09-07", "2017-09-01")):
            page, bodies = source_tests.fixtures(released, week)
            directory = root / released.replace("-", "_")
            bodies[page] = (directory / "edition.html").read_bytes()
            for number in wpsr.TABLES:
                bodies[page.rsplit("/", 1)[0] + f"/csv/table{number}.csv"] = (directory / f"table{number}.csv").read_bytes()
            with mock.patch.object(wpsr.urllib.request, "urlopen",
                                   side_effect=lambda request, **kw: source_tests.response(request, bodies, **kw)):
                wpsr.capture(page, case.ledger, case.store)
        locator = freeze(case, "2017-09-09T12:00:00Z")
        q = question(case, locator, dt.date(2017, 9, 15))
        code, refused = self.cli(case, "build")
        self.assertEqual((code, refused["code"]), (5, 506), refused)
        self.assertIn("fewer than 100 historical errors", refused["detail"])
        self.assertFalse(Path(case.ledger, "drafts", q["qid"]).exists())


if __name__ == "__main__":
    unittest.main()
