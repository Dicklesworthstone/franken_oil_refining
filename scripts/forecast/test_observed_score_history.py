#!/usr/bin/env python3
"""Real CLI, archived outcomes, RFC 3161 receipts, and publication failure tests for score history."""
import datetime as dt
import json
import os
import shutil
import subprocess
import sys
import time
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import forl_forecast as ff
import observed_score_history as history
import test_bd_015 as t15
import wk0_registrations as wk0

TOOL = os.path.join(HERE, "wk0_registrations.py")


def setUpModule():
    t15.setUpModule()


def tearDownModule():
    t15.tearDownModule()


def command(args, operation, *extra):
    return [sys.executable, TOOL, operation, "--ledger", args.ledger, "--questions", args.questions,
            "--store", args.store, *t15.BUDGET, *extra]


def cli(args, operation, *extra):
    result = subprocess.run(command(args, operation, *extra), capture_output=True, text=True, timeout=120)
    return result.returncode, json.loads(result.stdout)


def empty_case():
    root = t15.Case(tsas=("local-a", "local-b")).ledger
    qpath = os.path.join(root, "questions.json")
    ff.write_once(qpath, ff.canonical({"questions": []}))
    return SimpleNamespace(ledger=root, questions=qpath, store=os.path.join(root, "archive"),
                           as_of=None, expected_head=None)


class ObservedScoreHistory(unittest.TestCase):
    def test_actual_score_updates_preserve_prior_records_and_detect_tampering(self):
        case = t15.Case(tsas=("local-a", "local-b"))
        now = ff.now()
        target = (now - dt.timedelta(days=1)).date()
        url = "https://www.cer-rec.gc.ca/observed-history-fixture.csv"
        q = t15.question(family="F3", source_id="SRC:CA-13", region="Ontario", region_kind="province_ge3",
                         input_urls=[url], cer_region="Ontario", baselines=["Persistence"],
                         primary_baseline="Persistence", target_week=target.isoformat(),
                         horizon={"start": t15.iso(now - dt.timedelta(days=2)),
                                  "end": t15.iso(now - dt.timedelta(days=1))})
        q["inputs"][0].update(url=url, source_id=q["source_id"])
        qpath = os.path.join(case.ledger, "questions.json")
        raw = ff.canonical({"questions": [q]})
        ff.write_once(qpath, raw)
        case.questions_digest = ff.b3(raw)
        rid, companions = case.question_set(q)
        latest = max(ff.epoch(case.e.env(r)["proven_commit_time"]) for r in [rid, *companions.values()])
        wait = float(latest - ff.epoch(ff.iso(ff.now())))
        if wait >= 0:
            time.sleep(wait + 0.01)
        args = SimpleNamespace(ledger=case.ledger, questions=qpath, store=os.path.join(case.e.d, "archive"),
                               as_of=None, expected_head=None)
        code, pending = cli(args, "record-observed")
        self.assertEqual(code, 0, pending)
        self.assertTrue(pending["appended"])
        self.assertEqual(pending["record"]["report"]["by_status"], {"PendingObservation": 1})
        first_path, = Path(case.ledger, history.DIRECTORY).glob("*.json")
        first_bytes = first_path.read_bytes()

        data = f"Region,Week End,Percent Of Capacity\nOntario,{target:%m/%d/%Y},91\n".encode()
        digest = ff.b3(data)
        ff.write_once(os.path.join(args.store, digest[7:]), data)
        ff.append_line(os.path.join(case.ledger, "inputs.jsonl"),
                       {"source_id": q["source_id"], "url": url, "bytes": len(data), "blake3": digest,
                        "utc": ff.iso(ff.now()), "time_basis": "response_complete", "http_status": 200})
        code, scored = cli(args, "record-observed")
        self.assertEqual(code, 0, scored)
        self.assertEqual(scored["record"]["supersedes"], pending["head"])
        row, = scored["record"]["report"]["registrations"]
        self.assertEqual((row["observed"], row["archive"]["blake3"], row["lead"]), ("91", digest, "Nowcast"))
        self.assertFalse(scored["record"]["report"]["qualification_asserted"])
        self.assertEqual(scored["record"]["report"]["official_resolution"], "PendingFirstReleaseEvidence")
        code, replayed = cli(args, "record-observed")
        self.assertEqual(code, 0, replayed)
        self.assertFalse(replayed["appended"])
        self.assertEqual(replayed["record"], scored["record"])
        self.assertEqual(first_path.read_bytes(), first_bytes)

        ff.append_line(os.path.join(case.ledger, "first_availability.jsonl"),
                       {"question": q["qid"], "first_availability_utc": q["cutoff_pinned_utc"]})
        code, excluded = cli(args, "record-observed", "--expected-head", scored["head"])
        self.assertEqual(code, 0, excluded)
        self.assertEqual(excluded["record"]["report"]["by_status"], {"Excluded": 1})
        self.assertEqual(excluded["record"]["supersedes"], scored["head"])
        code, read = cli(args, "score-history", "--expected-head", pending["head"])
        self.assertEqual(code, 0, read)
        self.assertEqual(len(read["records"]), 3)
        self.assertEqual(read["records"][1], scored["record"])
        self.assertEqual(first_path.read_bytes(), first_bytes)
        self.assertIn("first_availability.jsonl", excluded["record"]["evidence"]["ledger_files"])

        source = Path(case.ledger, history.DIRECTORY)
        names = sorted(p.name for p in source.glob("*.json"))
        for label, missing in (("interior", names[1]), ("tail", names[2])):
            copied = empty_case()
            shutil.copytree(source, Path(copied.ledger, history.DIRECTORY),
                            ignore=lambda _, files: [name for name in files if name == missing])
            code, out = cli(copied, "score-history", "--expected-head", excluded["head"])
            self.assertEqual((code, out["code"]), (8, 505), label)
        copied = empty_case()
        shutil.copytree(source, Path(copied.ledger, history.DIRECTORY))
        corrupt = Path(copied.ledger, history.DIRECTORY, names[0])
        corrupt.write_bytes(corrupt.read_bytes().replace(b"PendingObservation", b"TamperedObservation", 1))
        code, out = cli(copied, "score-history")
        self.assertEqual((code, out["code"]), (8, 505))

    def test_concurrent_retries_and_failed_publication(self):
        args = empty_case()
        jobs = [subprocess.Popen(command(args, "record-observed"), stdout=subprocess.PIPE,
                                 stderr=subprocess.PIPE, text=True) for _ in range(3)]
        results = []
        for job in jobs:
            out, err = job.communicate(timeout=120)
            self.assertEqual(job.returncode, 0, out + err)
            results.append(json.loads(out))
        self.assertEqual(sum(r["appended"] for r in results), 1)
        self.assertEqual(len({r["head"] for r in results}), 1)
        ff.append_line(os.path.join(args.ledger, "first_availability.jsonl"),
                       {"question": "unrelated", "first_availability_utc": "2026-01-01T00:00:00Z"})
        with mock.patch.object(history.os, "link", side_effect=PermissionError("fixture failed publication")):
            with self.assertRaises(ff.Refused) as raised:
                history.record(args, wk0.cmd_scorecard_observed)
        self.assertEqual(raised.exception.code, 506)
        self.assertEqual(len(history.history(args)["records"]), 1)
        self.assertFalse(any(p.name.startswith(".pending-") for p in Path(args.ledger, history.DIRECTORY).iterdir()))
        recovered = history.record(args, wk0.cmd_scorecard_observed)
        self.assertTrue(recovered["appended"])
        self.assertEqual(recovered["record"]["seq"], 2)
        self.assertFalse(history.record(args, wk0.cmd_scorecard_observed)["appended"])

        ff.append_line(os.path.join(args.ledger, "first_availability.jsonl"),
                       {"question": "another", "first_availability_utc": "2026-01-02T00:00:00Z"})
        sync = ff.fa._fsync_dir

        def fail_after_link(path):
            if path == os.path.join(args.ledger, history.DIRECTORY):
                raise OSError("fixture lost acknowledgment after publication")
            sync(path)

        with mock.patch.object(ff.fa, "_fsync_dir", side_effect=fail_after_link):
            with self.assertRaises(ff.Refused) as raised:
                history.record(args, wk0.cmd_scorecard_observed)
        self.assertEqual(raised.exception.code, 506)
        acknowledged = history.record(args, wk0.cmd_scorecard_observed)
        self.assertFalse(acknowledged["appended"])
        self.assertEqual(acknowledged["record"]["seq"], 3)

    def test_changed_frontier_refuses_before_any_publication(self):
        args = empty_case()

        def changing_scorecard(a):
            report = wk0.cmd_scorecard_observed(a)
            ff.append_line(os.path.join(a.ledger, "inputs.jsonl"), {"changed": True})
            return report

        with self.assertRaises(ff.Refused) as raised:
            history.record(args, changing_scorecard)
        self.assertEqual(raised.exception.code, 902)
        self.assertEqual(history.history(args)["records"], [])


if __name__ == "__main__":
    unittest.main(verbosity=2)
