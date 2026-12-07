"""External forecasts use the frozen WK0 question, companions and existing ledger admission."""
import copy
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
import test_bd_014 as t14
import test_bd_015 as t15
import wk0_registrations as w
import wk0_submissions as submissions


def setUpModule():
    t14.setUpModule()


def tearDownModule():
    t14.tearDownModule()


class ExternalEntrants(unittest.TestCase):
    def fixture(self, nowcast=False):
        case = t15.Case()
        case.prereg = case.preregister()["blake3"]
        instant = fl.now()
        target = (instant + dt.timedelta(days=-2 if nowcast else 4)).date()
        url = "https://www.cer-rec.gc.ca/fixture.csv"
        payload = f"Region,Week End,Percent Of Capacity\nOntario,{instant.date() - dt.timedelta(days=14):%m/%d/%Y},89\n".encode()
        digest = fl.b3(payload)
        store = os.path.join(case.e.d, "archive")
        fl.write_once(os.path.join(store, digest[7:]), payload)
        loc = {"source_id": "SRC:CA-13", "url": url, "blake3": digest, "bytes": len(payload), "utc": fl.iso(instant)}
        q = t15.question(family="F3", source_id="SRC:CA-13", region="Ontario", region_kind="province_ge3",
                         input_urls=[url], cer_region="Ontario", baselines=["Persistence"],
                         primary_baseline="Persistence", target_week=target.isoformat(), inputs=[loc])
        if nowcast:
            q["horizon"] = {"start": fl.iso(instant - dt.timedelta(days=8)),
                            "end": fl.iso(instant - dt.timedelta(days=1))}
        path = os.path.join(case.ledger, "questions.json")
        raw = fl.canonical({"questions": [q]})
        fl.write_once(path, raw)
        case.questions_digest = fl.b3(raw)
        template, companions = case.question_set(q)
        case.await_proven(template)
        doc = {"schema": submissions.SCHEMA, "template": template, "author": {"kind": "Entrant", "id": "outside-v1"},
               "model": "External method supplied by the entrant",
               "dist": json.loads(fl.read_bytes(fl.Ledger(case.ledger).body_path(template)))["dist"]}
        args = ["--ledger", case.ledger, "--questions", path, "--store", store]
        return case, q, doc, args

    def submit(self, case, doc, args):
        path = os.path.join(case.e.d, "submission-" + fl.b3(fl.canonical(doc))[7:] + ".json")
        if not os.path.exists(path):
            fl.write_once(path, fl.canonical(doc))
        return t15.wcli("submit", *args, "--submission", path)

    def test_external_entry_retries_abstention_and_two_tsa_scoring(self):
        case, q, doc, args = self.fixture()
        code, created = self.submit(case, doc, args)
        self.assertEqual(code, 0, created)
        self.assertFalse(created["resumed"])
        rid = created["id"]
        ledger = fl.Ledger(case.ledger)
        body = json.loads(fl.read_bytes(ledger.body_path(rid)))
        self.assertEqual(body["author"], doc["author"])
        self.assertEqual(body["dist"], doc["dist"])
        self.assertEqual(set(body["segment"]["model"]), {"method", "target_week", "horizon_weeks"})
        self.assertEqual(body["segment"]["submission"]["inputs_role"], "common_template_context")
        env = case.full(rid)
        self.assertEqual(env["timestamp_policy"], "TwoIndependentTsa")
        code, retried = self.submit(case, doc, args)
        self.assertEqual((code, retried["id"], retried["resumed"]), (0, rid, True))
        self.assertEqual(len(ledger.entries()), 3)

        # Earlier snapshot cannot use a registration that had not yet been recorded.
        past = fl.iso(dt.datetime.fromtimestamp(float(fl.epoch(body["recorded"])) - 1, dt.timezone.utc))
        code, out = t15.wcli("score-observed", *args, "--registration", rid, "--as-of", past)
        self.assertEqual((code, out["code"]), (3, 510))

        abstain = dict(doc, author={"kind": "Agent", "id": "outside-abstain"}, dist={"kind": "abstain"})
        code, empty = self.submit(case, abstain, args)
        self.assertEqual(code, 0, empty)
        case.full(empty["id"])
        code, counted = case.count()
        self.assertEqual(counted["counted_total"], 3)
        self.assertEqual(counted["abstentions"]["outside-abstain"], 1)

        observed_at = fl.now() + dt.timedelta(days=7)
        payload = f"Region,Week End,Percent Of Capacity\nOntario,{dt.date.fromisoformat(q['target_week']):%m/%d/%Y},91\n".encode()
        digest = fl.b3(payload)
        store = args[-1]
        fl.write_once(os.path.join(store, digest[7:]), payload)
        fl.append_line(ledger.p("inputs.jsonl"), {"source_id": q["source_id"], "url": q["input_urls"][0],
                      "blake3": digest, "bytes": len(payload), "utc": fl.iso(observed_at),
                      "time_basis": "response_complete", "http_status": 200})
        with mock.patch.object(fl, "now", return_value=observed_at + dt.timedelta(days=1)):
            code, scored = t15.wcli("scorecard-observed", *args)
            self.assertEqual(code, 0, scored)
            rows = {r["registration"]: r for r in scored["registrations"]}
            self.assertEqual(rows[rid]["crps"], rows[doc["template"]]["crps"])
            self.assertEqual(rows[empty["id"]]["status"], "Abstained")
            self.assertEqual(len(scored["descriptive_calibration"]), 2)
            population = {row["author"]["id"]: row for row in scored["common_question_comparisons"]}
            withheld = population["outside-abstain"]
            self.assertEqual((withheld["offered_questions"], withheld["observed"], withheld["author_filled"],
                              withheld["baseline_filled"], withheld["abstained"]), (1, 1, 0, 1, 1))
            self.assertEqual(withheld["mean_entrant_minus_baseline"], "0")
            numeric = population["outside-v1"]
            self.assertEqual((numeric["author_filled"], numeric["baseline_filled"]), (1, 0))
            self.assertEqual(numeric["mean_completed_crps"], rows[rid]["crps"])
            template_id = f"{w.ENTRANT['kind']}:{w.ENTRANT['id']}"
            compare = ["compare-entrants", *args, "--authors", "Entrant:outside-v1", template_id]
            code, versions = t15.wcli(*compare)
            self.assertEqual(code, 0, versions)
            pair, = versions["strata"]
            self.assertEqual((pair["series"], pair["region"], pair["offered_questions"]), (q["series"], "Ontario", 1))
            self.assertEqual(pair["matched_author_fills"]["mean_candidate_minus_reference"], "0")
            self.assertIsNone(pair["matched_author_fills"]["quarter_sensitivity"][0]["mean_without_quarter"])
            code, abstained = t15.wcli("compare-entrants", *args, "--authors", "Agent:outside-abstain", template_id)
            self.assertEqual(code, 0, abstained)
            pair, = abstained["strata"]
            self.assertEqual(pair["questions"][0]["candidate_fill"], "abstained")
            self.assertEqual(pair["baseline_completed"]["scorable_questions"], 1)
            self.assertIsNone(pair["matched_author_fills"]["mean_candidate_minus_reference"])
            self.assertEqual(t15.wcli(*compare, "--as-of", past)[1]["code"], 506)
            self.assertEqual(t15.wcli("compare-entrants", *args, "--authors", template_id, template_id)[1]["code"], 902)
            code, retry = self.submit(case, doc, args)
            self.assertEqual((code, retry["id"], retry["resumed"]), (0, rid, True))
            late = dict(doc, author={"kind": "Entrant", "id": "late-v1"})
            code, out = self.submit(case, late, args)
            self.assertEqual((code, out["code"]), (3, 510))

    def test_concurrent_submissions_append_once_and_builtin_registration_resumes(self):
        case, q, doc, args = self.fixture()
        path = os.path.join(case.e.d, "concurrent.json")
        fl.write_once(path, fl.canonical(doc))
        opts = w.argparse.Namespace(ledger=case.ledger, questions=args[3], store=args[5], submission=path, as_of=None)
        with ThreadPoolExecutor(max_workers=3) as pool:
            results = list(pool.map(lambda _: w.cmd_submit(opts), range(3)))
        self.assertEqual(len({row["id"] for row in results}), 1)
        self.assertEqual(sum(not row["resumed"] for row in results), 1)
        ledger = fl.Ledger(case.ledger)
        self.assertEqual(len(ledger.entries()), 3)

        # The internal register command must recover its own forecast even if a later entrant exists.
        directory = ledger.p("drafts", q["qid"])
        os.makedirs(directory)
        for entry in ledger.entries()[:2]:
            body = json.loads(fl.read_bytes(ledger.body_path(entry["id"])))
            draft = {k: v for k, v in body.items() if k not in fl.LEDGER_ASSIGNED}
            filename = "forecast.json" if body["segment"]["role"] == "forecast" else "baseline-Persistence.json"
            fl.write_once(os.path.join(directory, filename), fl.canonical(draft))
        model = t15.model()
        model["target_week"] = q["target_week"]
        fl.write_once(os.path.join(directory, "entrant.json"), fl.canonical(model))
        with mock.patch.object(w, "TSAS", ("local-a", "local-b")):
            code, out = t15.wcli("register", *args)
        self.assertEqual(code, 0, out)
        self.assertEqual(out["results"][-1]["id"], doc["template"])
        self.assertEqual(len(ledger.entries()), 3)

    def test_overrides_mutations_and_bad_archives_are_refused_before_append(self):
        case, q, doc, args = self.fixture()
        ledger = fl.Ledger(case.ledger)
        variants = [dict(doc, recorded="2020-01-01T00:00:00Z"), dict(doc, contract={}),
                    dict(doc, author=w.ENTRANT), dict(doc, dist={"kind": "bernoulli", "p": "0.5"})]
        crossed = copy.deepcopy(doc)
        crossed["dist"]["values"].reverse()
        variants.append(crossed)
        for changed in variants:
            code, _ = self.submit(case, changed, args)
            self.assertIn(code, (3, 5))
            self.assertEqual(len(ledger.entries()), 2)
        template = json.loads(fl.read_bytes(ledger.body_path(doc["template"])))
        draft = submissions.draft(doc, template)
        draft["quantity"]["unit"] = "other"
        with self.assertRaises(fl.Refused):
            submissions.verify(draft, template)

        with open(os.path.join(args[-1], q["inputs"][0]["blake3"][7:]), "wb") as fh:
            fh.write(b"altered input")
        code, out = self.submit(case, doc, args)
        self.assertEqual((code, out["code"]), (8, 505))
        self.assertEqual(len(ledger.entries()), 2)

    def test_new_outcome_discovered_during_validation_prevents_registration(self):
        case, q, doc, args = self.fixture(nowcast=True)
        ledger = fl.Ledger(case.ledger)
        verify = w.cmd_verify_prereg

        def publish_outcome(a):
            proof = verify(a)
            payload = f"Region,Week End,Percent Of Capacity\nOntario,{dt.date.fromisoformat(q['target_week']):%m/%d/%Y},91\n".encode()
            digest = fl.b3(payload)
            fl.write_once(os.path.join(args[-1], digest[7:]), payload)
            fl.append_line(ledger.p("inputs.jsonl"), {"source_id": q["source_id"], "url": q["input_urls"][0],
                          "blake3": digest, "bytes": len(payload), "utc": fl.iso(fl.now()),
                          "time_basis": "response_complete", "http_status": 200})
            return proof

        with mock.patch.object(w, "cmd_verify_prereg", side_effect=publish_outcome):
            code, out = self.submit(case, doc, args)
        self.assertEqual((code, out["code"]), (3, 510))
        self.assertEqual(len(ledger.entries()), 2)


if __name__ == "__main__":
    unittest.main()
