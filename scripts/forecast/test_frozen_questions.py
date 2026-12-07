"""Successive rounds retain exact question evidence and replay through real ledger admissions."""
import datetime as dt
import json
import os
import sys
import unittest
from concurrent.futures import ThreadPoolExecutor
from unittest import mock

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import forl_forecast as fl
import frozen_questions as frozen
import test_bd_014 as t14
import test_bd_015 as t15
import wk0_registrations as w


def setUpModule():
    t14.setUpModule()


def tearDownModule():
    t14.tearDownModule()


def document(path, questions):
    raw = (json.dumps({"questions": questions}, indent=2, ensure_ascii=False) + "\n").encode()
    with open(path, "wb") as fh:
        fh.write(raw)
    return raw


class FrozenQuestions(unittest.TestCase):
    def test_exact_bytes_concurrent_freeze_and_conflicting_identifiers(self):
        case = t15.Case()
        path = os.path.join(case.ledger, "questions.json")
        q = t15.question(instance="An exact-byte document: Québec")
        raw = document(path, [q])
        with ThreadPoolExecutor(max_workers=3) as pool:
            sets = list(pool.map(lambda _: frozen.freeze(case.ledger, path), range(3)))
        digest = fl.b3(raw)
        self.assertEqual({s.current_digest for s in sets}, {digest})
        self.assertEqual(fl.read_bytes(frozen.archive_path(case.ledger, digest)), raw)
        self.assertEqual(sets[0].documents(), [{"digest": digest, "bytes": len(raw)}])

        q2 = t15.question()
        document(path, [q, q2])
        cumulative = frozen.freeze(case.ledger, path)
        self.assertEqual(cumulative.resolve(digest, q["qid"]), q)
        self.assertEqual(len(cumulative.documents()), 2)
        document(path, [dict(q, unit="different")])
        with self.assertRaises(fl.Refused) as conflict:
            frozen.freeze(case.ledger, path)
        self.assertEqual((conflict.exception.code, conflict.exception.exit_code), (505, 8))
        self.assertEqual(len(os.listdir(os.path.join(case.ledger, frozen.DIRECTORY))), 2)

        for qid in ("", ".", "..", "../escape", "/absolute", "nested/name", "nested\\name", "C:relative", "zero\x00byte"):
            with self.subTest(qid=qid):
                document(path, [dict(q, qid=qid)])
                with self.assertRaises(fl.Refused) as unsafe:
                    frozen.freeze(case.ledger, path)
                self.assertEqual((unsafe.exception.code, unsafe.exception.exit_code), (902, 5))
        document(path, [q, q])
        with self.assertRaises(fl.Refused) as duplicate:
            frozen.freeze(case.ledger, path)
        self.assertEqual(duplicate.exception.code, 902)

    def test_new_period_cannot_change_preregistered_scoring_policy(self):
        case = t15.Case()
        case.preregister()
        path = os.path.join(case.ledger, "questions.json")
        args = ["--ledger", case.ledger, "--questions", path, "--store", os.path.join(case.e.d, "inputs")]
        changes = [{"rule": "LogPmf"}, {"baselines": ["SeasonalNaive"]},
                   {"primary_baseline": "Persistence"}, {"baselines": ["SeasonalNaive", "Persistence", "Persistence"]}]
        for change in changes:
            document(path, [t15.question(**change)])
            for operation in ("build", "register"):
                code, out = t15.wcli(operation, *args)
                self.assertEqual((code, out["code"]), (3, 213), out)
            self.assertFalse(fl.Ledger(case.ledger).entries())
            self.assertFalse(os.path.exists(os.path.join(case.ledger, "drafts")))
            self.assertFalse(os.path.exists(os.path.join(case.ledger, frozen.DIRECTORY)))

    def test_count_rejects_a_self_consistent_primary_changed_from_the_question(self):
        case = t15.Case()
        q = t15.question()
        raw = document(os.path.join(case.ledger, "questions.json"), [q])
        case.questions_digest = fl.b3(raw)
        changed = dict(q, primary_baseline="Persistence")
        rid, _ = case.question_set(changed)
        code, count = case.count()
        self.assertEqual((code, count["counted_total"]), (3, 0))
        self.assertTrue(any("scoring_contract_missing" in why for why in case.row(count, rid)["why"]))


class SuccessiveRounds(unittest.TestCase):
    def test_two_rounds_build_register_admit_submit_replay_and_score_without_current_file(self):
        case = t15.Case()
        proof = case.preregister()
        ledger = fl.Ledger(case.ledger)
        store = os.path.join(case.e.d, "archive")
        active = ledger.p("questions.json")
        args = ["--ledger", case.ledger, "--questions", active, "--store", store]
        url = "https://example.invalid/cer-runs"
        anchor = fl.now().date() - dt.timedelta(days=14)
        original = t15.Models().series()
        shift = anchor - original[-1][0]
        series = [(day + shift, value) for day, value in original]

        def capture(values, instant):
            payload = ("Region,Week End,Percent Of Capacity\n" + "".join(
                f"Ontario,{day:%m/%d/%Y},{value}\n" for day, value in values)).encode()
            digest = fl.b3(payload)
            fl.write_once(os.path.join(store, digest[7:]), payload)
            row = {"source_id": "SRC:CA-13", "url": url, "blake3": digest, "bytes": len(payload),
                   "utc": fl.iso(instant), "time_basis": "response_complete", "http_status": 200}
            fl.append_line(ledger.p("inputs.jsonl"), row)
            return row

        def question(target, name):
            q = t15.question(qid=name, family="F3", source_id="SRC:CA-13", region="Ontario",
                             region_kind="province_ge3", input_urls=[url], cer_region="Ontario", decimals=2,
                             baselines=["Persistence"], primary_baseline="Persistence", target_week=target.isoformat(),
                             horizon={"start": (target - dt.timedelta(days=6)).isoformat() + "T00:00:00Z",
                                      "end": (target + dt.timedelta(days=1)).isoformat() + "T00:00:00Z"},
                             release_due=(target + dt.timedelta(days=7)).isoformat() + "T12:00:00Z")
            q.pop("inputs")
            return q

        def admit_new(label):
            head = case.e.commit_push([case.ledger], label)
            for entry in ledger.entries():
                if os.path.exists(ledger.envelope_path(entry["id"])):
                    continue
                self.assertEqual(t14.cli(case.ledger, "index", entry["id"], head)[0], 0)
                code, out = t14.cli(case.ledger, "admit", entry["id"])
                self.assertEqual(code, 0, out)
                self.assertEqual(case.e.env(entry["id"])["timestamp_policy"], "TwoIndependentTsa")
            case.await_proven(ledger.entries()[-1]["id"])

        loc1 = capture(series, fl.now())
        q1 = question(anchor + dt.timedelta(days=21), "F3-Ontario-round-1")
        raw1 = document(active, [q1])
        digest1 = fl.b3(raw1)
        self.assertEqual(t15.wcli("build", *args, "--inputs-as-of", loc1["utc"])[0], 0)
        with mock.patch.object(w, "TSAS", ("local-a", "local-b")):
            with mock.patch.object(t14.Responder, "unavailable", {"local-b"}):
                code, out = t15.wcli("register", *args)
            self.assertEqual((code, out["code"]), (8, 505), out)
            attempts = [r for r in out["results"] if "tsa" in r]
            self.assertEqual({r["tsa"] for r in attempts if r["exit"] == 0}, {"local-a"})
            self.assertEqual({r["tsa"] for r in attempts if r["exit"] != 0}, {"local-b"})
            before_retry = ledger.entries()
            code, out = t15.wcli("register", *args)
            self.assertEqual(code, 0, out)
            self.assertEqual({r["tsa"] for r in out["results"] if "tsa" in r}, {"local-b"})
            self.assertEqual(ledger.entries(), before_retry)
        admit_new("round one")
        original_bodies = {e["id"]: fl.read_bytes(ledger.body_path(e["id"])) for e in ledger.entries()}
        first_as_of = fl.iso(fl.now())

        # A pre-archive ledger still resolves its exact legacy questions.json. Explicitly retaining it migrates it.
        archive1 = frozen.archive_path(ledger, digest1)
        legacy = os.path.join(case.e.d, "round-one-original.json")
        os.rename(archive1, legacy)
        code, replay = t15.wcli("replay", *args)
        self.assertEqual((code, replay["replayed"]), (0, 2), replay)
        self.assertEqual(t15.wcli("count", *args)[1]["counted_total"], 1)
        code, retained = t15.wcli("retain-questions", *args)
        self.assertEqual((code, retained["retained"]), (0, digest1), retained)
        self.assertEqual(fl.read_bytes(archive1), raw1)

        loc2 = capture(series + [(anchor + dt.timedelta(days=7), 92)], fl.now())
        q2 = question(anchor + dt.timedelta(days=28), "F3-Ontario-round-2")
        raw2 = document(active, [q1, q2])
        digest2 = fl.b3(raw2)
        code, built = t15.wcli("build", *args, "--inputs-as-of", loc2["utc"])
        self.assertEqual(code, 0, built)
        self.assertEqual([(row["questions_digest"], row["retained_build"]) for row in built["built"]],
                         [(digest1, True), (digest2, False)])
        with mock.patch.object(w, "TSAS", ("local-a", "local-b")):
            for _ in range(2):
                code, out = t15.wcli("register", *args)
                self.assertEqual(code, 0, out)
        self.assertEqual(len(ledger.entries()), 4)
        self.assertEqual(t15.wcli("build", *args, "--inputs-as-of", loc2["utc"])[0], 0)
        admit_new("round two")
        self.assertEqual({rid: fl.read_bytes(ledger.body_path(rid)) for rid in original_bodies}, original_bodies)
        templates = {}
        for entry in ledger.entries():
            body = json.loads(fl.read_bytes(ledger.body_path(entry["id"])))
            self.assertEqual(body["segment"]["preregistration"], proof["blake3"])
            if body["segment"]["role"] == "forecast":
                templates[body["segment"]["question"]] = (entry["id"], body)

        # Active next-round file no longer mentions round one; either immutable template still accepts entrants.
        document(active, [q2])
        external = []
        for q in (q1, q2):
            rid, body = templates[q["qid"]]
            submission = {"schema": w.submissions.SCHEMA, "template": rid,
                          "author": {"kind": "Entrant", "id": "both-rounds-v1"},
                          "model": "An externally supplied distribution", "dist": body["dist"]}
            path = os.path.join(case.e.d, q["qid"] + "-submission.json")
            fl.write_once(path, fl.canonical(submission))
            code, out = t15.wcli("submit", *args, "--submission", path)
            self.assertEqual(code, 0, out)
            external.append(out["id"])
            case.full(out["id"])
        case.await_proven(external[-1])
        code, replay = t15.wcli("replay", *args)
        self.assertEqual((code, replay["replayed"], replay["questions"]), (0, 4, 2), replay)
        self.assertEqual({r["id"] for r in replay["external_submissions_verified"]}, set(external))
        self.assertEqual(t15.wcli("count", *args)[1]["counted_total"], 4)
        code, historical = t15.wcli("scorecard-observed", *args, "--as-of", first_as_of)
        self.assertEqual(code, 0, historical)
        self.assertEqual(historical["by_status"], {"PendingObservation": 1})

        self.assertEqual([row["author"] for row in historical["by_author"]], [w.ENTRANT])
        only, = historical["common_question_comparisons"]
        self.assertEqual((only["offered_questions"], only["pending"], only["observed"]), (1, 1, 0))

        observed_at = dt.datetime.combine(dt.date.fromisoformat(q2["target_week"]) + dt.timedelta(days=2),
                                          dt.time(12), dt.timezone.utc)
        capture([(dt.date.fromisoformat(q1["target_week"]), 91), (dt.date.fromisoformat(q2["target_week"]), 94)],
                observed_at)
        with mock.patch.object(fl, "now", return_value=observed_at + dt.timedelta(seconds=1)):
            code, card = t15.wcli("scorecard-observed", *args)
            self.assertEqual(code, 0, card)
            self.assertEqual(card["by_status"], {"DescriptiveFirstObserved": 4})
            self.assertEqual([r["matched_questions"] for r in card["comparisons"]], [2, 2])
            expected_docs = sorted([{"digest": digest1, "bytes": len(raw1)}, {"digest": digest2, "bytes": len(raw2)}],
                                   key=lambda doc: doc["digest"])
            self.assertEqual(card["question_sets"], expected_docs)
            os.rename(active, os.path.join(case.e.d, "inactive-current.json"))
            self.assertEqual(t15.wcli("scorecard-observed", *args), (0, card))
            self.assertEqual(t15.wcli("replay", *args), (0, replay))
            for q, expected in ((q1, "91"), (q2, "94")):
                code, result = t15.wcli("score-observed", *args, "--registration", templates[q["qid"]][0])
                self.assertEqual((code, result["observed"]), (0, expected), result)

            # Even another document containing q1 cannot replace the exact document pinned by round one.
            with open(archive1, "ab") as fh:
                fh.write(b" ")
            for operation in ("replay", "scorecard-observed", "count"):
                code, result = t15.wcli(operation, *args)
                self.assertEqual((code, result["code"]), (8, 505), result)
            with open(archive1, "wb") as fh:
                fh.write(raw1)
            os.rename(archive1, os.path.join(case.e.d, "missing-original.json"))
            for operation in ("replay", "scorecard-observed", "count"):
                code, result = t15.wcli(operation, *args)
                self.assertEqual((code, result["code"]), (5, 506), result)
            code, out = t15.wcli("retain-questions", "--ledger", case.ledger, "--questions", legacy)
            self.assertEqual((code, out["retained"]), (0, digest1))
            self.assertEqual(t15.wcli("scorecard-observed", *args), (0, card))


if __name__ == "__main__":
    unittest.main()
