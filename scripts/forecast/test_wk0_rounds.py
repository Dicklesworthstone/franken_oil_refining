"""Recurring rounds preserve the source cohort, calendar and frozen information set."""
import contextlib
import copy
import datetime as dt
import io
import json
import os
from pathlib import Path
import sys
import tempfile
import unittest
from concurrent.futures import ThreadPoolExecutor
from unittest import mock

import forl_forecast as ff
import frozen_questions as frozen
import test_bd_014 as t14
import test_bd_015 as t15
import test_wpsr_releases as releases_test
import wk0_registrations as wk
import wk0_rounds as rounds
import wpsr_model_inputs as manifests
import wpsr_releases as releases

UTC = dt.timezone.utc
NOW = dt.datetime(2030, 1, 7, 12, tzinfo=UTC)
BUDGET = ["--cores", "1", "--mem-gb", "1", "--wall-min", "5"]
ORIGINAL = json.loads(Path(wk.LEDGER, "questions.json").read_bytes())["questions"]


def at(day, hour=5):
    return dt.datetime.combine(day, dt.time(hour), UTC)


def horizon(target):
    return {"start": ff.iso(at(target - dt.timedelta(days=6))),
            "end": ff.iso(at(target + dt.timedelta(days=1)))}


def write_json(path, value):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(ff.canonical(value) + b"\n")
    return path


def question(family, target):
    old = next(q for q in ORIGINAL if q["family"] == family
               and (q["region"] == "PADD 3" if family != "F3" else q["cer_region"] == "Ontario"))
    q = copy.deepcopy(old)
    q.update(qid=family + "-original", target_week=target.isoformat(), horizon=horizon(target),
             instance="test template week", cutoff_source="declared",
             cutoff_note="Explicit fixture calendar", release_due=ff.iso(at(target + dt.timedelta(days=7), 15)),
             cutoff_pinned_utc=ff.iso(at(target - dt.timedelta(days=30))),
             input_urls=["https://example.invalid/" + family])
    q.pop("inputs", None)
    return q


def schedule_for(template, round_id="next", advance=7, cutoff=None):
    raw = Path(template).read_bytes()
    questions = json.loads(raw)["questions"]
    return {"schema": rounds.SCHEDULE_SCHEMA, "round_id": round_id, "template_blake3": ff.b3(raw),
            "inputs_as_of": cutoff or ff.iso(NOW - dt.timedelta(hours=1)),
            "releases": [
                {"questions": [q["qid"]], "target_week": (target := dt.date.fromisoformat(q["target_week"])
                                                         + dt.timedelta(days=advance)).isoformat(),
                 "horizon": horizon(target), "release_due": ff.iso(at(target + dt.timedelta(days=7), 15)),
                 "release": "Explicit fixture release for " + target.isoformat(),
                 "cutoff_source": "declared", "cutoff_note": "An explicit test calendar; no publisher assertion"}
                for q in questions]}


def leaf(week, value):
    return (f"<table><tr><td class='B6'>{week:%Y-%b}</td><td class='B5'>{week:%m/%d}&nbsp;</td>"
            f"<td class='B3'>{value}</td></tr></table>").encode()


def capture(ledger, store, q, when, values=None):
    if values is None:
        day = dt.date(2030, 1, 1 if q["family"] == "F3" else 4)
        values = [(day, "85.0" if q["family"] != "F2" else "12345")]
    if q["family"] == "F3":
        data = ("Region,Week End,Percent Of Capacity\n" + "".join(
            f"{q['cer_region']},{day:%m/%d/%Y},{value}\n" for day, value in values)).encode()
    else:
        data = b"".join(leaf(day, value) for day, value in values)
    digest = ff.b3(data)
    path = Path(store, digest[7:])
    if not path.exists():
        ff.write_once(str(path), data)
    row = {"source_id": q["source_id"], "url": q["input_urls"][0], "utc": ff.iso(when),
           "bytes": len(data), "blake3": digest, "time_basis": "response_complete", "http_status": 200}
    ff.append_line(str(Path(ledger, "inputs.jsonl")), row)
    return row


class RecurringRounds(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="forl-rounds-")
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.ledger, self.store = str(self.root / "ledger"), str(self.root / "store")
        write_json(Path(self.ledger, "format.json"), {"ledger": "round-fixture"})
        # Numerical unit cases bind genuine policy bytes; signed admission is exercised separately below.
        body = ff.canonical(wk.prereg_doc(ff.iso(NOW - dt.timedelta(days=1))))
        ff.write_once(wk.PreregLedger(self.ledger).body_path("x"), body)
        ff.append_line(str(Path(self.ledger, "preregistration", "proof.jsonl")), {"blake3": ff.b3(body)})
        self.questions = [question("F1", dt.date(2030, 1, 11)), question("F2", dt.date(2030, 1, 11)),
                          question("F3", dt.date(2030, 1, 8))]
        self.template = write_json(self.root / "template.json", {"questions": self.questions})
        self.schedule = write_json(self.root / "schedule.json", schedule_for(self.template))
        self.receipts = {q["qid"]: capture(self.ledger, self.store, q, NOW - dt.timedelta(hours=2))
                         for q in self.questions}
        patcher = mock.patch.object(ff, "now", return_value=NOW)
        self.clock = patcher.start()
        self.addCleanup(patcher.stop)

    def freeze(self):
        return rounds.freeze_round(self.ledger, str(self.template), str(self.schedule), self.store)

    def doc(self, result):
        return json.loads(Path(result["questions_path"]).read_bytes())

    def files(self):
        root = Path(self.ledger, frozen.DIRECTORY)
        return {p.name: p.read_bytes() for p in root.glob("*.json")} if root.exists() else {}

    def refuse(self, code, operation=None):
        with self.assertRaises(ff.Refused) as failure:
            (operation or self.freeze)()
        self.assertEqual(failure.exception.code, code, failure.exception.record())
        return failure.exception

    def test_complete_cohort_preview_and_actionable_commands(self):
        summary = rounds.describe(str(self.template))
        self.assertEqual(summary["template_blake3"], ff.b3(self.template.read_bytes()))
        preview = rounds.preview_round(self.ledger, str(self.template), str(self.schedule), self.store)
        self.assertFalse(preview["retained"])
        self.assertEqual(self.files(), {})
        result = self.freeze()
        self.assertEqual((result["questions"], result["reused"], result["retained"]), (3, False, True))
        self.assertEqual(result["questions_digest"], preview["questions_digest"])
        document = self.doc(result)
        self.assertEqual(result["questions_digest"], ff.b3(Path(result["questions_path"]).read_bytes()))
        self.assertEqual(len(self.files()), 2)
        by_id = {q["qid"]: q for q in document["questions"]}
        for mapping in document[rounds.MARKER]["lineage"]:
            old = next(q for q in self.questions if q["qid"] == mapping["template_question"])
            new = by_id[mapping["question"]]
            self.assertNotEqual(new["qid"], old["qid"])
            for key in ("family", "source_id", "series", "unit", "aggregation", "region", "primary_baseline", "baselines"):
                self.assertEqual(new[key], old[key])
            self.assertEqual(new["inputs_as_of"], result["inputs_as_of"])
            self.assertEqual(new["cutoff_pinned_utc"], result["frozen_utc"])
        for command in result["next_commands"].values():
            self.assertIn(result["questions_path"], command)
            self.assertIn("--cores", command)
        self.assertFalse(Path(self.ledger, "drafts").exists())
        self.assertFalse(ff.Ledger(self.ledger).entries())

    def test_exact_retry_after_deadline_and_successive_round_lineage(self):
        first = self.freeze()
        raw = Path(first["questions_path"]).read_bytes()
        self.clock.return_value = NOW + dt.timedelta(days=30)
        again = self.freeze()
        self.assertTrue(again["reused"])
        self.assertEqual((again["questions_digest"], again["frozen_utc"]),
                         (first["questions_digest"], first["frozen_utc"]))
        self.assertEqual(Path(first["questions_path"]).read_bytes(), raw)
        self.template = Path(first["questions_path"])
        self.schedule = write_json(self.root / "later.json", schedule_for(
            self.template, "later", advance=35, cutoff=ff.iso(self.clock.return_value - dt.timedelta(hours=1))))
        second = self.freeze()
        self.assertEqual(second["template_blake3"], first["questions_digest"])
        self.assertFalse(set(first["question_ids"]) & set(second["question_ids"]))
        self.assertEqual(Path(first["questions_path"]).read_bytes(), raw)
        self.assertEqual(len(self.files()), 3)

    def test_concurrent_exact_retries_publish_one_document(self):
        with ThreadPoolExecutor(max_workers=3) as pool:
            results = list(pool.map(lambda _: self.freeze(), range(3)))
        self.assertEqual(len({r["questions_digest"] for r in results}), 1)
        self.assertEqual(sorted(r["reused"] for r in results), [False, True, True])
        self.assertEqual(len(self.files()), 2)

    def test_conflicting_round_identity_and_incomplete_cohorts_refuse_without_mutation(self):
        self.freeze()
        original = self.files()
        schedule = json.loads(self.schedule.read_bytes())
        changed = dict(schedule, inputs_as_of=ff.iso(NOW - dt.timedelta(hours=3)))
        write_json(self.schedule, changed)
        self.refuse(505)
        self.assertEqual(self.files(), original)
        for change in ("missing", "extra", "duplicate"):
            bad = copy.deepcopy(schedule)
            bad["round_id"] = change
            if change == "missing":
                bad["releases"].pop()
            elif change == "extra":
                bad["releases"][0]["questions"].append("unoffered")
            else:
                bad["releases"][0]["questions"].append(bad["releases"][0]["questions"][0])
            write_json(self.schedule, bad)
            self.refuse(902)
            self.assertEqual(self.files(), original)

    def test_policy_calendar_and_template_digest_cannot_be_rebound(self):
        original = json.loads(self.schedule.read_bytes())
        changed = copy.deepcopy(original)
        changed["template_blake3"] = "blake3:" + "0" * 64
        write_json(self.schedule, changed)
        self.refuse(505)
        changed = copy.deepcopy(original)
        changed["releases"][0]["cutoff_source"] = "observed_update"
        write_json(self.schedule, changed)
        self.refuse(902)
        changed = copy.deepcopy(original)
        changed["releases"][0]["primary_baseline"] = "Persistence"
        write_json(self.schedule, changed)
        self.refuse(902)
        self.questions[0]["primary_baseline"] = "Persistence"
        write_json(self.template, {"questions": self.questions})
        write_json(self.schedule, schedule_for(self.template))
        self.refuse(213)
        self.assertEqual(self.files(), {})

    def test_missing_future_and_corrupt_inputs_refuse_before_retention(self):
        path = Path(self.ledger, "inputs.jsonl")
        original = path.read_bytes()
        rows = [json.loads(line) for line in original.splitlines()]
        for changed, code in ((rows[1:], 506),
                              ([dict(rows[0], utc=ff.iso(NOW))] + rows[1:], 510),
                              ([{k: v for k, v in rows[0].items() if k != "time_basis"}] + rows[1:], 510)):
            path.write_text("".join(json.dumps(row) + "\n" for row in changed))
            self.refuse(code)
            self.assertEqual(self.files(), {})
        path.write_bytes(original)
        Path(self.store, rows[0]["blake3"][7:]).write_bytes(b"damaged evidence")
        self.refuse(505)
        self.assertEqual(self.files(), {})

    def test_frozen_input_cutoff_controls_build_and_replay_binding(self):
        result = self.freeze()
        q = self.doc(result)["questions"][0]
        old = next(old for old in self.questions if old["family"] == q["family"])
        newer = capture(self.ledger, self.store, old, NOW, [(dt.date(2030, 1, 4), "999.0")])
        resolved = wk.resolve_inputs(q, self.ledger)
        self.assertEqual(resolved["inputs"][0]["blake3"], self.receipts[old["qid"]]["blake3"])
        self.assertNotEqual(resolved["inputs"][0]["blake3"], newer["blake3"])
        self.refuse(505, lambda: wk.resolve_inputs(q, self.ledger, ff.iso(NOW)))
        forged = [dict(resolved["inputs"][0], inputs_as_of=ff.iso(NOW))]
        self.assertFalse(wk.input_binding_matches(q, forged))
        self.refuse(505, lambda: wk.verify_input_vintage(dict(q, inputs=forged), self.ledger, self.store))
        draft = wk.draft(resolved, "baseline", dict(t15.model(), target_week=q["target_week"]),
                         wk.BASELINE_AUTHOR[q["primary_baseline"]],
                         {"kind": q["primary_baseline"], "role": "companion", "primary": True},
                         "blake3:" + "1" * 64, result["questions_digest"])
        wk.verify_question_binding(draft, q)
        draft["segment"]["inputs"] = forged
        self.refuse(505, lambda: wk.verify_question_binding(draft, q))

    def test_target_must_follow_selected_anchor_on_the_source_weekly_grid(self):
        q = self.questions[0]
        capture(self.ledger, self.store, q, NOW - dt.timedelta(minutes=90),
                [(dt.date(2030, 1, 5), "80")])
        self.refuse(902)
        self.assertEqual(self.files(), {})
        self.clock.return_value = dt.datetime(2030, 1, 19, 12, tzinfo=UTC)
        schedule = json.loads(self.schedule.read_bytes())
        schedule["inputs_as_of"] = ff.iso(self.clock.return_value - dt.timedelta(hours=1))
        write_json(self.schedule, schedule)
        capture(self.ledger, self.store, q, self.clock.return_value - dt.timedelta(hours=2),
                [(dt.date(2030, 1, 18), "80")])
        self.refuse(902)
        self.assertEqual(self.files(), {})

    def test_elapsed_cutoff_and_future_input_cutoff_cannot_backdate_a_new_round(self):
        schedule = json.loads(self.schedule.read_bytes())
        due = min(ff.epoch(r["release_due"]) for r in schedule["releases"])
        self.clock.return_value = dt.datetime.fromtimestamp(float(due), UTC)
        self.refuse(510)
        self.assertEqual(self.files(), {})
        self.clock.return_value = NOW
        schedule["inputs_as_of"] = ff.iso(NOW + dt.timedelta(microseconds=1))
        write_json(self.schedule, schedule)
        self.refuse(510)
        self.assertEqual(self.files(), {})

    def test_clock_rollback_and_time_consumed_by_validation_or_writes_refuse_publication(self):
        declared = json.loads(self.schedule.read_bytes())
        due = min(dt.datetime.fromisoformat(r["release_due"]) for r in declared["releases"])
        real_prepare = rounds.prepare
        for after in (due, NOW - dt.timedelta(seconds=1)):
            self.clock.return_value = NOW
            def delayed_prepare(*args, **kwargs):
                prepared = real_prepare(*args, **kwargs)
                self.clock.return_value = after
                return prepared
            with mock.patch.object(rounds, "prepare", side_effect=delayed_prepare):
                self.refuse(510)
            self.assertEqual(self.files(), {})
        real_retain = frozen.retain
        source = ff.b3(self.template.read_bytes())
        for delayed_digest in ("source", "generated"):
            self.clock.return_value = NOW
            def delayed_retain(sets, digest, **kwargs):
                if delayed_digest == "generated" and digest != source:
                    self.clock.return_value = due
                result = real_retain(sets, digest, **kwargs)
                if delayed_digest == "source" and digest == source:
                    self.clock.return_value = due
                return result
            with mock.patch.object(frozen, "retain", side_effect=delayed_retain):
                self.refuse(510)
            self.assertEqual(list(self.files().values()), [self.template.read_bytes()])

    def test_reporting_period_is_preserved_and_civil_adjustments_are_explicit(self):
        original = json.loads(self.schedule.read_bytes())
        for seconds, declared in ((86400, None), (3600, None), (3600, True),
                                  (3600, "3600"), (3600, 3601), (3600, 86400)):
            changed = copy.deepcopy(original)
            release = changed["releases"][0]
            release["horizon"]["end"] = ff.iso(dt.datetime.fromisoformat(release["horizon"]["end"])
                                               + dt.timedelta(seconds=seconds))
            if declared is not None:
                release[rounds.BOUNDARY_ADJUSTMENT] = {"start": 0, "end": declared}
            write_json(self.schedule, changed)
            self.refuse(902)
            self.assertEqual(self.files(), {})
        changed = copy.deepcopy(original)
        release = changed["releases"][0]
        release["horizon"]["end"] = ff.iso(dt.datetime.fromisoformat(release["horizon"]["end"])
                                          + dt.timedelta(hours=1))
        release[rounds.BOUNDARY_ADJUSTMENT] = {"start": 0, "end": 3600}
        write_json(self.schedule, changed)
        result = self.freeze()
        document = self.doc(result)
        self.assertEqual(document["questions"][0]["horizon"], release["horizon"])
        self.assertEqual(document[rounds.MARKER]["schedule"]["releases"][0][rounds.BOUNDARY_ADJUSTMENT],
                         {"start": 0, "end": 3600})
        normalized = rounds.schedule_document(ff.canonical(original))
        explicit = copy.deepcopy(original)
        for row in explicit["releases"]:
            row[rounds.BOUNDARY_ADJUSTMENT] = {"start": 0, "end": 0}
        self.assertEqual(normalized, rounds.schedule_document(ff.canonical(explicit)))

    def test_derived_manifest_is_verified_and_assembly_is_distinct_from_selection(self):
        self.clock.return_value = dt.datetime(2030, 1, 12, 12, tzinfo=UTC)
        raw_page, bodies = releases_test.fixtures()
        captured = releases_test.CAPTURED
        with mock.patch.object(ff, "now", return_value=captured), mock.patch.object(
                releases.urllib.request, "urlopen",
                side_effect=lambda request, **kw: releases_test.response(request, bodies)):
            releases.capture(raw_page, self.ledger, self.store)
        q = self.questions[0]
        write_json(self.template, {"questions": [q]})
        loc = manifests.freeze(self.ledger, self.store, q["series"], ff.iso(captured), "RecordedBySystem")
        schedule = schedule_for(self.template, cutoff=ff.iso(captured))
        schedule["input_manifests"] = {q["qid"]: loc}
        write_json(self.schedule, schedule)
        result = self.freeze()
        generated = self.doc(result)["questions"][0]
        self.assertGreater(ff.epoch(loc["utc"]), ff.epoch(loc["selection"]["as_of"]))
        self.assertEqual(generated["input_format"], manifests.FORMAT)
        self.assertEqual(generated["input_manifest"], loc)
        self.assertNotIn("input_urls", generated)
        self.assertEqual(wk.resolve_inputs(generated, self.ledger)["inputs"], [loc])
        changed = copy.deepcopy(generated)
        changed["inputs_as_of"] = ff.iso(captured - dt.timedelta(seconds=1))
        self.refuse(505, lambda: wk.pinned_input_manifest(changed))
        # A retry continues to require the exact raw publisher evidence.
        entry = releases.verify_entries(eia_rows := wk.eia.read_receipts(str(Path(self.ledger, releases.INDEX))),
                                         self.store)[0]
        Path(self.store, entry["evidence"]["payloads"][0]["blake3"][7:]).write_bytes(b"altered publisher bytes")
        self.refuse(505)

    def test_cli_budget_duplicate_members_and_read_only_preview(self):
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            code = rounds.main(["describe", "--template", str(self.template)])
        self.assertEqual((code, json.loads(output.getvalue())["code"]), (2, 919))
        original = self.schedule.read_bytes()
        self.schedule.write_bytes(b'{"schema":"wrong",' + original[1:])
        self.refuse(902)
        self.schedule.write_bytes(original)
        output = io.StringIO()
        with mock.patch.object(wk, "ff_cli", side_effect=AssertionError("no timestamping in a freeze")), \
                mock.patch.object(ff.urllib.request, "urlopen", side_effect=AssertionError("no network")), \
                contextlib.redirect_stdout(output):
            code = rounds.main(["preview", "--template", str(self.template), "--schedule", str(self.schedule),
                                "--ledger", self.ledger, "--store", self.store, *BUDGET])
        self.assertEqual(code, 0, output.getvalue())
        self.assertFalse(json.loads(output.getvalue())["retained"])
        self.assertEqual(self.files(), {})


class SignedRound(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        t14.setUpModule()

    @classmethod
    def tearDownClass(cls):
        t14.tearDownModule()

    def test_generated_round_builds_registers_admits_and_replays_at_its_original_cutoff(self):
        case = t15.Case()
        case.preregister()
        ledger = ff.Ledger(case.ledger)
        store = str(Path(case.e.d, "inputs"))
        today = ff.now().date()
        anchor = today - dt.timedelta(days=(today.weekday() - 1) % 7 + 7)
        q = question("F3", anchor + dt.timedelta(days=21))
        original = t15.Models().series()
        shift = anchor - original[-1][0]
        series = [(day + shift, value) for day, value in original]
        first = capture(case.ledger, store, q, ff.now(), series)
        template = write_json(Path(case.e.d, "template.json"), {"questions": [q]})
        schedule = write_json(Path(case.e.d, "schedule.json"), schedule_for(
            template, "signed-next", cutoff=first["utc"]))
        frozen_round = rounds.freeze_round(case.ledger, str(template), str(schedule), store)
        generated = json.loads(Path(frozen_round["questions_path"]).read_bytes())["questions"][0]
        capture(case.ledger, store, q, ff.now(), series[:-1] + [(anchor, 999)])
        args = ["--ledger", case.ledger, "--questions", frozen_round["questions_path"], "--store", store]
        code, built = t15.wcli("build", *args)
        self.assertEqual(code, 0, built)
        self.assertEqual(built["built"][0]["anchor"], anchor.isoformat())
        baseline = json.loads(Path(case.ledger, "drafts", generated["qid"], "baseline-Persistence.json").read_bytes())
        self.assertEqual(baseline["segment"]["inputs"][0]["blake3"], first["blake3"])
        code, rejected = t15.wcli("build", *args, "--inputs-as-of", ff.iso(ff.now()))
        self.assertEqual((code, rejected["code"]), (8, 505), rejected)
        with mock.patch.object(wk, "TSAS", ("local-a", "local-b")):
            code, registered = t15.wcli("register", *args)
        self.assertEqual(code, 0, registered)
        self.assertEqual(len(ledger.entries()), 2)
        head = case.e.commit_push([case.ledger], "generated recurring round")
        for entry in ledger.entries():
            self.assertEqual(t14.cli(case.ledger, "index", entry["id"], head)[0], 0)
            code, admitted = t14.cli(case.ledger, "admit", entry["id"])
            self.assertEqual(code, 0, admitted)
            self.assertEqual(case.e.env(entry["id"])["timestamp_policy"], "TwoIndependentTsa")
        case.await_proven(ledger.entries()[-1]["id"])
        code, replay = t15.wcli("replay", *args)
        self.assertEqual((code, replay["replayed"], replay["questions"]), (0, 2, 1), replay)
        self.assertEqual(rounds.freeze_round(case.ledger, str(template), str(schedule), store)["questions_digest"],
                         frozen_round["questions_digest"])


if __name__ == "__main__":
    unittest.main()
