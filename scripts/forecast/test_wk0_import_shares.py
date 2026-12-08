"""Monthly F4 applicability, native model inputs, issuance, replay and resolution."""
import copy
import datetime as dt
import json
from fractions import Fraction
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import eia_company_imports as company
import forl_forecast as ff
import test_eia_company_imports as samples
import wk0_import_shares as f4
import wk0_registrations as wk


def question(target="2026-09", history=("2026-06", "2026-07")):
    q = {"qid": "F4-PADD2-" + target, "family": "F4", "source_id": company.SOURCE,
         "input_format": f4.FORMAT, "history_months": list(history),
         "input_urls": [company.source_url(p) for p in history], "target_month": target,
         "region_kind": "PADD", "region": "PADD 2", "geography": "processing",
         "quality_metric": "heavy_and_sour", "heavy_below_api": "22", "sour_above_pct": "1",
         "decimals": 6, "unit": "fraction", "aggregation": "monthly", "visibility": "Public",
         "vintage_rule": "FirstRelease", "horizon": f4.month_horizon(target),
         "instance": "reporting month " + target, "observable": "reported import volume share",
         "propkey": "heavy_sour_import_share", "support": "[0, 1]", "quantity": "volume fraction",
         "baselines": ["Persistence"], "primary_baseline": "Persistence", "release": "monthly EIA-814",
         "release_due": "2026-12-01T12:00:00Z", "cutoff_source": "declared",
         "cutoff_pinned_utc": "2026-08-15T00:00:00Z", "inputs_as_of": "2026-08-15T00:00:00Z"}
    q["series"] = f4.series_name(q)
    return q


def payload(period, heavy, light, missing=False):
    day = f4.month(period)
    return samples.workbook([
        samples.row(1, QUANTITY=heavy, APIGRAVITY=None if missing else 18, SULFUR=2, RPT_PERIOD=day),
        samples.row(2, QUANTITY=light, APIGRAVITY=30, SULFUR=0.5, RPT_PERIOD=day)])


def capture(ledger, store, period, data, stamp):
    url = company.source_url(period)
    response = {"url": url, "utc": stamp, "http_status": 200, "time_basis": "response_complete",
                "response_headers": {}}
    with mock.patch.object(company.workbooks.transport, "fetch_bytes", return_value=(data, response)):
        return wk.fetch_input(url, company.SOURCE, store, ledger.p("inputs.jsonl"), f4.FORMAT)


class NativeF4(unittest.TestCase):
    def setUp(self):
        root = tempfile.TemporaryDirectory()
        self.addCleanup(root.cleanup)
        self.ledger = ff.Ledger(str(Path(root.name, "ledger")))
        Path(self.ledger.root).mkdir()
        Path(self.ledger.p("format.json")).write_bytes(Path(wk.REPO, "forecasts", "wk0", "format.json").read_bytes())
        self.store = str(Path(root.name, "store"))
        self.q = question()
        self.clock = mock.patch.object(ff, "now", return_value=dt.datetime(2026, 12, 7, tzinfo=dt.timezone.utc))
        self.clock.start()
        self.addCleanup(self.clock.stop)
        self.june = self.add("2026-06", 2, 8, "2026-08-10T00:00:00Z")
        self.july = self.add("2026-07", 6, 4, "2026-08-11T00:00:00Z")

    def add(self, period, heavy, light, at, missing=False):
        return capture(self.ledger, self.store, period, payload(period, heavy, light, missing), at)

    def models(self, q=None):
        resolved = wk.resolve_inputs(q or self.q, self.ledger.root)
        return wk.archived_models(resolved, self.store, [], [], {}, ledger=self.ledger.root)

    def test_build_replays_monthly_vintages_and_declared_series(self):
        old = self.models()
        self.assertEqual(old["Persistence"]["values"], ["0.600000"] * 19)
        self.assertEqual(old["Entrant"]["values"], ["0.200000"] * 10 + ["0.600000"] * 9)
        self.assertEqual((old["Entrant"]["anchor_month"], old["Entrant"]["horizon_months"]), ("2026-07", 2))
        self.add("2026-07", 9, 1, "2026-08-16T00:00:00Z")
        self.assertEqual(self.models(), old)
        revised = self.models(dict(self.q, inputs_as_of="2026-08-17T00:00:00Z"))
        self.assertEqual(revised["Persistence"]["point"], "0.900000")
        q = wk.resolve_inputs(self.q, self.ledger.root)
        wk.verify_input_vintage(q, self.ledger.root, self.store)
        drafts = wk.model_drafts(q, old, "pr", "qs")
        segment = drafts["baseline-Persistence.json"]["segment"]
        self.assertEqual([loc["blake3"] for loc in segment["inputs"]], [self.june["blake3"], self.july["blake3"]])
        self.assertEqual(segment["model"]["horizon_months"], 2)
        self.assertNotIn("horizon_weeks", segment["model"])
        self.assertEqual(wk.eligibility(q)["lane"], "none")

    def test_question_identity_geography_visibility_and_missingness(self):
        for changed in ({"visibility": "Internal"}, {"region": "named site"}, {"region_kind": "site"},
                        {"series": "another measure"}, {"heavy_below_api": "23"}, {"geography": "entry"},
                        {"target_month": "2026-07"}, {"input_urls": [company.source_url("2026-07")]},
                        {"history_months": ["2026-07", "2026-07"]}, {"unit": "%"},
                        {"input_format": None}, {"sour_above_pct": "101"}):
            with self.subTest(changed=changed), self.assertRaises(ff.Refused) as ctx:
                self.models(dict(self.q, **changed))
            self.assertEqual(ctx.exception.code, 902)
        self.add("2026-07", 1, 2, "2026-08-12T00:00:00Z", missing=True)
        with self.assertRaises(ff.Refused) as ctx:
            self.models()
        self.assertEqual(ctx.exception.code, 506)

    def test_tampering_conflict_future_cutoffs_and_preobserved_outcome(self):
        original = wk.resolve_inputs(self.q, self.ledger.root)
        for when in ("2026-08-04T00:00:00Z", "2027-01-01T00:00:00Z"):
            with self.assertRaises(ff.Refused) as ctx:
                self.models(dict(self.q, inputs_as_of=when))
            self.assertEqual(ctx.exception.code, 510)
        data = Path(self.store, self.july["blake3"][7:])
        real = data.read_bytes()
        data.write_bytes(b"tamper")
        with self.assertRaises(ff.Refused) as ctx:
            wk.verify_input_vintage(original, self.ledger.root, self.store)
        self.assertEqual(ctx.exception.code, 505)
        data.write_bytes(real)
        self.add("2026-09", 3, 7, "2026-10-10T00:00:00Z", missing=True)
        drafts = wk.model_drafts(original, self.models(), "pr", "qs")
        path = Path(self.ledger.p("baseline.json"))
        draft = drafts["baseline-Persistence.json"]
        path.write_text(json.dumps(draft))
        with self.assertRaises(ff.Refused) as ctx:
            wk.register_one(self.ledger.root, str(path), None, [], derived_context={"question": original,
                            "store": self.store}, expected_draft=draft)
        self.assertEqual(ctx.exception.code, 510)
        self.add("2026-07", 1, 9, self.july["utc"])
        with self.assertRaises(ff.Refused) as ctx:
            wk.verify_input_vintage(original, self.ledger.root, self.store)
        self.assertEqual(ctx.exception.code, 505)

    def test_prospective_question_document_names_explicit_history_and_measure(self):
        ff.now.return_value = dt.datetime(2026, 8, 16, tzinfo=dt.timezone.utc)
        args = ("2026-09", ["2026-06", "2026-07"], "PADD 2", "processing", "heavy_and_sour", "22", "1",
                "2026-08-15T00:00:00Z", "2026-11-15T12:00:00Z", 6)
        doc = f4.new_question(*args)
        generated = doc["questions"][0]
        self.assertEqual(generated["series"], self.q["series"])
        self.assertEqual(doc["frozen_utc"], generated["cutoff_pinned_utc"])
        self.assertEqual([r["url"] for r in doc["inputs"]], self.q["input_urls"])
        self.assertEqual(self.models(generated), self.models())
        self.assertEqual(wk.eligibility(generated)["status"], "eligible")
        with self.assertRaises(ff.Refused) as ctx:
            f4.new_question(*args[:-3], "2026-08-17T00:00:00Z", *args[-2:])
        self.assertEqual(ctx.exception.code, 510)


    def test_first_target_observation_remains_fixed_across_revisions_and_missing_assays(self):
        first = self.add("2026-09", 1, 2, "2026-10-10T00:00:00Z")
        self.add("2026-09", 9, 1, "2026-10-12T00:00:00Z")
        before = ff.epoch("2026-10-09T23:59:59Z")
        after = ff.epoch("2026-12-01T00:00:00Z")
        self.assertIsNone(wk.first_observed(self.q, self.ledger, self.store, before))
        self.assertEqual(wk.first_observed(self.q, self.ledger, self.store, after), (Fraction(1, 3), first))
        # A correction with full assays cannot turn an incomplete first edition into a scored first observation.
        october = question("2026-10")
        incomplete = self.add("2026-10", 1, 2, "2026-11-10T00:00:00Z", missing=True)
        self.add("2026-10", 9, 1, "2026-11-12T00:00:00Z")
        self.assertEqual(wk.first_observed(october, self.ledger, self.store, after), (None, incomplete))

    def test_monthly_round_registration_and_crps_on_pinned_first_observation(self):
        # Timestamp authority and admission envelopes have their own cryptographic integration suite.
        # Use fixed bounds at these two boundaries while exercising actual append, replay and scoring.
        import argparse
        import wk0_rounds as rounds

        ff.now.return_value = dt.datetime(2026, 8, 18, tzinfo=dt.timezone.utc)
        pr = wk.PreregLedger(self.ledger.root)
        policy = ff.canonical(wk.prereg_doc("2026-08-01T00:00:00Z"))
        ff.write_once(pr.body_path("unused"), policy)
        proof = {"blake3": ff.b3(policy), "proven_commit_time": "2026-08-01T00:01:00Z"}
        ff.append_line(pr.p("preregistration", "proof.jsonl"), proof)
        template = Path(self.ledger.p("template.json"))
        template.write_bytes(ff.canonical({"questions": [self.q]}))
        target, due = "2026-10", "2026-12-01T00:00:00Z"
        release = {"questions": [self.q["qid"]], "target_month": target, "horizon": f4.month_horizon(target),
                   "release": "October imports", "release_due": due, "cutoff_source": "declared",
                   "cutoff_note": "explicit fixture deadline", "history_months": self.q["history_months"]}
        schedule = {"schema": rounds.SCHEDULE_SCHEMA, "round_id": "oct", "template_blake3": ff.b3(template.read_bytes()),
                    "inputs_as_of": self.q["inputs_as_of"], "releases": [release]}
        schedule_path = Path(self.ledger.p("schedule.json"))
        schedule_path.write_bytes(ff.canonical(schedule))
        frozen = rounds.freeze_round(self.ledger.root, str(template), str(schedule_path), self.store)
        q = json.loads(Path(frozen["questions_path"]).read_bytes())["questions"][0]
        self.assertEqual((q["target_month"], q["horizon"]["end"]), (target, "2026-11-01T00:00:00Z"))
        args = argparse.Namespace(ledger=self.ledger.root, questions=frozen["questions_path"], store=self.store,
                                  inputs_as_of=None, only=[], as_of=None, release_mode="RecordedBySystem")
        self.assertEqual(wk.cmd_build(args)["built"][0]["target_month"], target)
        with mock.patch.object(wk, "cmd_verify_prereg", return_value=proof), mock.patch.object(wk, "TSAS", ()):
            wk.cmd_register(args)
            wk.cmd_register(args)
        self.assertEqual(len(self.ledger.entries()), 2)
        entrant = self.ledger.entries()[1]["id"]
        self.assertEqual(wk.cmd_replay(args)["replayed"], 2)
        body = json.loads(Path(self.ledger.body_path(entrant)).read_bytes())
        self.assertEqual(body["author"], f4.MODEL)
        self.assertEqual(body["segment"]["model"]["horizon_months"], 3)
        ff.now.return_value = dt.datetime(2026, 11, 2, 12, tzinfo=dt.timezone.utc)
        first = self.add(target, 1, 3, "2026-11-02T12:00:00Z")
        ff.now.return_value = dt.datetime(2026, 11, 4, 12, tzinfo=dt.timezone.utc)
        self.add(target, 3, 1, "2026-11-04T12:00:00Z")
        ff.now.return_value = dt.datetime(2026, 12, 7, tzinfo=dt.timezone.utc)
        env = {"proven_commit_time": "2026-08-19T00:00:00Z", "lead": "Forecast", "counted": True}
        with mock.patch.object(wk.ObservedRun, "admission", return_value=env):
            score, _ = wk.ObservedRun(args).score(entrant)
            card = wk.cmd_scorecard_observed(args)
            args.release_mode = "PubliclyAvailableAtTime"
            publisher, _ = wk.ObservedRun(args).score(entrant)
        self.assertEqual((score["observed"], score["archive"], score["target_month"]), ("1/4", first, target))
        self.assertEqual((score["companions"][0]["crps"], score["horizon_months"]), ("0.35", 3))
        self.assertEqual(score["official_resolution"], "PendingFirstReleaseEvidence")
        self.assertEqual(card["comparisons"][0]["horizon_months"], 3)
        self.assertEqual(publisher["status"], "PendingFirstReleaseEvidence")
        external = wk.submissions.draft({"schema": wk.submissions.SCHEMA, "template": entrant,
                    "author": {"kind": "ModelVersion", "id": "external-model"}, "model": "outside forecast",
                    "dist": body["dist"]}, body)
        self.assertEqual(external["segment"]["model"]["target_month"], target)
        self.assertEqual(external["segment"]["model"]["horizon_months"], 3)
        malformed = dict(body, dist=dict(body["dist"], values=["2"] * len(wk.LEVELS)))
        with self.assertRaises(ff.Refused) as ctx:
            wk.completed_grid(malformed)
        self.assertEqual(ctx.exception.code, 213)

    def test_round_rejects_misaligned_calendar_and_historical_advance(self):
        import wk0_rounds as rounds
        q = question("2024-02", ("2023-12",))
        q["horizon"]["end"] = "2024-02-28T23:59:59Z"
        with self.assertRaises(ff.Refused):
            rounds.template_document(ff.canonical({"questions": [q]}))
        good = f4.month_horizon("2024-02")
        self.assertEqual(good["end"], "2024-03-01T00:00:00Z")
        release = {"questions": [self.q["qid"]], "target_month": "2026-08", "horizon": f4.month_horizon("2026-08"),
                   "release": "August imports", "release_due": "2026-12-01T00:00:00Z", "cutoff_source": "declared",
                   "cutoff_note": "explicit deadline"}
        schedule = {"schema": rounds.SCHEDULE_SCHEMA, "round_id": "aug", "template_blake3": "blake3:" + "a"*64,
                    "inputs_as_of": self.q["inputs_as_of"], "releases": [release]}
        valid = rounds.schedule_document(ff.canonical(schedule))
        with self.assertRaises(ff.Refused) as ctx:
            rounds.generate({"questions": [self.q]}, valid, "2026-08-18T00:00:00Z", "pr", wk.prereg_doc("now"))
        self.assertEqual(ctx.exception.code, 902)


class SignedF4(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        import test_bd_014
        test_bd_014.setUpModule()

    @classmethod
    def tearDownClass(cls):
        import test_bd_014
        test_bd_014.tearDownModule()

    def test_two_signed_admissions_replay_and_score_outside_bd015_count(self):
        import test_bd_014 as t14
        import test_bd_015 as t15

        case = t15.Case()
        case.preregister()
        ledger = ff.Ledger(case.ledger)
        store = str(Path(case.e.d, "company-editions"))
        now = ff.now()
        month0 = now.date().replace(day=1)
        target = (month0 + dt.timedelta(days=32)).replace(day=1)
        outcome_at = dt.datetime.combine((target + dt.timedelta(days=32)).replace(day=2),
                                         dt.time(12), dt.timezone.utc)
        target = target.isoformat()[:7]
        anchors = sorted([(month0 - dt.timedelta(days=offset)).isoformat()[:7] for offset in (45, 1)])
        for p, (a, b) in zip(anchors, ((1, 4), (3, 2))):
            capture(ledger, store, p, payload(p, a, b), ff.iso(ff.now()))
        qdoc = f4.new_question(target, anchors, "PADD 2", "processing", "heavy_and_sour", "22", "1",
                              ff.iso(ff.now()), ff.iso(outcome_at + dt.timedelta(days=7)), 6)
        path = Path(case.e.d, "f4.json")
        path.write_bytes(ff.canonical(qdoc))
        args = ["--ledger", case.ledger, "--questions", str(path), "--store", store]
        code, built = t15.wcli("build", *args)
        self.assertEqual(code, 0, built)
        with mock.patch.object(wk, "TSAS", ("local-a", "local-b")):
            code, result = t15.wcli("register", *args)
        self.assertEqual(code, 0, result)
        head = case.e.commit_push([case.ledger], "F4 synthetic monthly registrations")
        self.assertEqual(len(ledger.entries()), 2)
        for ent in ledger.entries():
            self.assertEqual(t14.cli(case.ledger, "index", ent["id"], head)[0], 0)
            code, result = t14.cli(case.ledger, "admit", ent["id"])
            self.assertEqual(code, 0, result)
        entrant = ledger.entries()[1]["id"]
        case.await_proven(entrant)
        code, replay = t15.wcli("replay", *args)
        self.assertEqual((code, replay.get("replayed")), (0, 2), replay)
        code, counts = t15.wcli("count", *args)
        self.assertEqual((code, counts.get("counted_total")), (3, 0), counts)
        self.assertTrue(case.e.env(entrant)["counted"])
        entry = json.loads(Path(ledger.body_path(entrant)).read_bytes())
        submitted = {"schema": wk.submissions.SCHEMA, "template": entrant,
                     "author": {"kind": "Entrant", "id": "independent-share-model"},
                     "model": "Independent monthly distribution", "dist": entry["dist"]}
        submission_path = Path(case.e.d, "share-submission.json")
        submission_path.write_bytes(ff.canonical(submitted))
        code, result = t15.wcli("submit", *args, "--submission", str(submission_path))
        self.assertEqual(code, 0, result)
        external = result["id"]
        case.full(external)
        case.await_proven(external)
        code, replay = t15.wcli("replay", *args)
        self.assertEqual((code, len(replay.get("external_submissions_verified", ()))), (0, 1), replay)
        with mock.patch.object(ff, "now", return_value=outcome_at):
            first = capture(ledger, store, target, payload(target, 1, 3), ff.iso(outcome_at))
            code, score = t15.wcli("score-observed", *args, "--registration", entrant)
            ext_code, ext_score = t15.wcli("score-observed", *args, "--registration", external)
            saved_code, snapshot = t15.wcli("record-observed", *args)
        self.assertEqual(ext_code, 0, ext_score)
        self.assertEqual((ext_score["observed"], ext_score["crps"]), ("1/4", score["crps"]))
        self.assertEqual(saved_code, 0, snapshot)
        self.assertIn("wk0_import_shares.py", snapshot["record"]["evidence"]["scorer_files"])
        self.assertEqual(code, 0, score)
        self.assertEqual((score["observed"], score["archive"], score["target_month"]), ("1/4", first, target))
        self.assertEqual(score["companions"][0]["crps"], "0.35")
        self.assertEqual(score["official_resolution"], "PendingFirstReleaseEvidence")

if __name__ == "__main__":
    unittest.main()
