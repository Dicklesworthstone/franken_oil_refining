"""EPA monthly evidence reaches frozen F6 rounds, signed registration and scoring."""
import copy
import datetime as dt
import json
from concurrent.futures import ThreadPoolExecutor
from decimal import Decimal
from pathlib import Path
import unittest
from unittest import mock

import epa_rins as epa
import forl_forecast as ff
import frozen_questions as frozen
import monthly_rin_models as monthly
import test_bd_014 as t14
import test_bd_015 as t15
import test_epa_rins as source
import test_wk0_rounds as round_tests
import wk0_registrations as wk
import wk0_rounds as rounds
import wk0_submissions as submissions

UTC = dt.timezone.utc
ANCHOR = dt.date(2026, 10, 1)


def question(target="2026-12", code="4"):
    target = monthly.month(target)
    return {"qid": f"F6-D{code}-{monthly.label(target)}", "family": "F6", "visibility": "Public",
            "source_id": epa.SOURCE, "region": "US", "region_kind": "national", "d_code": code,
            "series": f"D{code}", "observable": "Reported monthly RIN generation", "propkey": "rin_generation",
            "support": f"US D{code} reported generation during one calendar month", "instance": "month " + monthly.label(target),
            "release": "EPA monthly production export; explicit fixture cutoff",
            "release_due": monthly.horizon(monthly.shift(target, 2))["start"], "vintage_rule": "FirstRelease",
            "cutoff_source": "declared", "cutoff_note": "Explicit fixture cutoff; no publisher schedule assertion",
            "cutoff_pinned_utc": monthly.horizon(monthly.shift(target, -2))["start"],
            "target_month": monthly.label(target), "horizon": monthly.horizon(target),
            "quantity": "Count", "unit": "RINs", "aggregation": "monthly", "decimals": 0,
            "baselines": ["SeasonalNaive"], "primary_baseline": "SeasonalNaive", "input_format": epa.FORMAT,
            "input_urls": [epa.CATALOGUE_URL]}


def observations(anchor=ANCHOR, count=96):
    return [(monthly.shift(anchor, i - count + 1), Decimal(1000000 + 1100 * i + 2000 * (i % 12)))
            for i in range(count)]


def payload(rows, code="4"):
    return source.payload([source.quote(monthly.label(day), code,
                                        RIN_QUANTITY="" if value is None else str(value), BATCH_VOLUME="17")
                           for day, value in rows])


def document(q):
    return {"inputs": [{"source_id": epa.SOURCE, "url": epa.CATALOGUE_URL, "format": epa.FORMAT}], "questions": [q]}


def schedule_for(template, cutoff, name="monthly-next", advance=1):
    raw = Path(template).read_bytes()
    qs = json.loads(raw)["questions"]
    releases = []
    for q in qs:
        target = monthly.shift(monthly.month(q["target_month"]), advance)
        releases.append({"questions": [q["qid"]], "target_month": monthly.label(target),
                         "horizon": monthly.horizon(target),
                         "release_due": monthly.horizon(monthly.shift(target, 2))["start"],
                         "release": "EPA monthly production export; declared fixture deadline",
                         "cutoff_source": "declared", "cutoff_note": "Explicit monthly test calendar"})
    return {"schema": rounds.SCHEDULE_SCHEMA, "round_id": name, "template_blake3": ff.b3(raw),
            "inputs_as_of": cutoff, "releases": releases}


class NativeF6(source.RinsFixture):
    def setUp(self):
        super().setUp()
        round_tests.write_json(Path(self.ledger, "format.json"), {"ledger": "native-epa-fixture"})
        policy = ff.canonical(wk.prereg_doc(ff.iso(source.T1 - dt.timedelta(days=1))))
        ff.write_once(wk.PreregLedger(self.ledger).body_path("x"), policy)
        ff.append_line(str(Path(self.ledger, "preregistration", "proof.jsonl")), {"blake3": ff.b3(policy)})
        self.q = question()
        self.series = observations()
        self.data = payload(self.series)
        self.first = self.capture(self.data)
        self.clock = source.T3
        self.template = round_tests.write_json(self.root / "template.json", document(self.q))
        self.schedule = round_tests.write_json(self.root / "schedule.json", schedule_for(self.template, self.first["utc"]))

    def resolved(self, q=None, cutoff=None):
        return wk.resolve_inputs(q or self.q, self.ledger, cutoff)

    def models(self, q=None):
        return wk.archived_models(self.resolved(q), self.store, [], [], {}, ledger=self.ledger)

    def freeze(self):
        return rounds.freeze_round(self.ledger, str(self.template), str(self.schedule), self.store)

    def test_native_fetch_and_models_preserve_reported_rins_not_fuel_gallons(self):
        with mock.patch.object(epa.urllib.request, "urlopen", side_effect=self.opener(self.data)) as fetch:
            receipt = wk.fetch_input(epa.CATALOGUE_URL, epa.SOURCE, self.store,
                                     str(Path(self.ledger, "inputs.jsonl")), epa.FORMAT)
        self.assertEqual([call.args[0].full_url for call in fetch.call_args_list],
                         [epa.CATALOGUE_URL, source.edition_url("2026-10")])
        selected = self.resolved()["inputs"][0]
        self.assertEqual(selected, dict(receipt, inputs_as_of=receipt["utc"]))
        self.assertTrue(wk.input_binding_matches(self.q, [selected]))
        self.assertEqual(wk.parse_source(self.resolved(), self.data, store=self.store), self.series)
        models = self.models()
        self.assertEqual(models["Entrant"]["horizon_months"], 2)
        self.assertEqual(models["Entrant"]["n"], 58)
        self.assertGreater(Decimal(models["Entrant"]["point"]), 1000000)
        self.assertNotEqual(models["Entrant"]["point"], "17")
        self.assert_refused(902, wk.fetch_input, source.edition_url("2026-10"), epa.SOURCE,
                            self.store, str(Path(self.ledger, "inputs.jsonl")), epa.FORMAT)

    def test_question_identity_requires_exact_count_measure_region_calendar_and_source(self):
        variants = [{"unit": "gallons"}, {"unit": "RIN"}, {"quantity": "Volume"}, {"region": "PADD 3"},
                    {"region_kind": "state"}, {"series": "RIN_QUANTITY"}, {"d_code": 4}, {"d_code": "D4"},
                    {"source_id": "SRC:EIA-17"}, {"family": "F3"}, {"aggregation": "weekly"},
                    {"input_urls": [source.edition_url("2026-10")]}, {"decimals": 1}, {"decimals": False},
                    {"target_week": "2026-12-01"}, {"target_month": "2026-12-01"}, {"visibility": "Internal"}]
        for changes in variants:
            with self.subTest(changes=changes):
                bad = dict(self.q, **changes)
                self.assert_refused(902, wk.validate_epa_question, bad)
                self.assert_refused(902, rounds.template_document, ff.canonical(document(bad)))
        self.assert_refused(902, wk.validate_epa_question,
                            dict(self.q, horizon={"start": "2026-12-01T00:00:00Z", "end": "2026-12-31T23:59:59Z"}))

    def test_frozen_cutoff_revision_and_older_edition_precedence(self):
        later = self.capture(payload(self.series[:-1] + [(ANCHOR, Decimal("9999999"))]), at=source.T2)
        older = self.capture(payload(self.series[:-1]), at=source.T3, edition="2026-09")
        pinned = dict(self.q, inputs_as_of=self.first["utc"])
        self.assertEqual(self.resolved(pinned)["inputs"], [dict(self.first, inputs_as_of=self.first["utc"])])
        self.assertEqual(self.resolved()["inputs"][0]["blake3"], later["blake3"])
        self.assertNotEqual(self.resolved()["inputs"][0]["blake3"], older["blake3"])
        self.assert_refused(505, wk.resolve_inputs, pinned, self.ledger, later["utc"])
        self.assert_refused(510, wk.resolve_inputs, self.q, self.ledger, ff.iso(source.T4))
        bound = self.resolved(pinned)
        wk.verify_input_vintage(bound, self.ledger, self.store)
        conflict = copy.deepcopy(self.first)
        conflict["catalogue"]["bytes"] += 1
        ff.append_line(str(Path(self.ledger, "inputs.jsonl")), conflict)
        self.assert_refused(505, wk.verify_input_vintage, bound, self.ledger, self.store)
        self.assert_refused(505, self.freeze)

    def test_catalogue_and_csv_are_required_before_build_and_round_retention(self):
        catalogue_path = Path(self.store, self.first["catalogue"]["blake3"][7:])
        original = catalogue_path.read_bytes()
        catalogue_path.write_bytes(b"changed catalogue")
        self.assert_refused(505, self.models)
        self.assert_refused(505, self.freeze)
        self.assertEqual(list(Path(self.ledger, frozen.DIRECTORY).glob("*.json")), [])
        catalogue_path.write_bytes(original)
        self.assert_refused(506, wk.verify_input_vintage, self.resolved(), self.ledger)
        changed = copy.deepcopy(self.first)
        changed["payload_kind"] = "ReconstructedLatest"
        self.assert_refused(510, wk.verify_source_format, self.q, changed)
        Path(self.store, self.first["blake3"][7:]).write_bytes(b"changed CSV")
        self.assert_refused(505, self.models)

    def test_active_history_requires_complete_months_and_latest_code_without_imputation(self):
        variations = [self.series[:-1] + [(ANCHOR, None)], self.series[:40] + self.series[41:]]
        for i, rows in enumerate(variations):
            self.capture(payload(rows), at=source.T2 + dt.timedelta(hours=i))
            self.assert_refused(506, self.models)
        sparse_rows = [source.quote(monthly.label(day), "7", RIN_QUANTITY=str(value)) for day, value in self.series[:-1]]
        sparse_rows.append(source.quote("2026-10", "6"))
        self.capture(source.payload(sparse_rows), at=source.T3)
        self.assert_refused(506, self.models, question(code="7"))
        self.capture(payload(self.series[:4] + self.series[5:]), at=source.T4)
        self.assertEqual(self.models()["Entrant"]["n"], 58)

    def test_full_reporting_month_must_end_before_the_frozen_input_cutoff(self):
        future_period = monthly.shift(ANCHOR, 2)
        data = payload([*self.series, (monthly.shift(ANCHOR, 1), Decimal(2000000)), (future_period, Decimal(3000000))])
        self.assert_refused(510, self.capture, data, at=source.T2, edition=monthly.label(future_period))
        self.assertEqual(epa.archive.read_receipts(str(Path(self.ledger, "inputs.jsonl"))), [self.first])
        self.assertEqual(self.models(question("2027-01"))["Entrant"]["anchor_month"], "2026-10")

    def test_first_observed_uses_effective_editions_and_preserves_full_evidence(self):
        # A later download of an old edition cannot replace a newer visible snapshot.
        at = dt.datetime(2027, 2, 3, 12, tzinfo=UTC)
        newer = source.payload([source.quote("2026-12", RIN_QUANTITY=""), source.quote("2027-01", "6")])
        self.capture(newer, at=at, edition="2027-01")
        old = self.capture(source.payload([source.quote("2026-12", RIN_QUANTITY="123")]),
                           at=at + dt.timedelta(days=1), edition="2026-12")
        ledger = ff.Ledger(self.ledger)
        self.assertIsNone(wk.first_observed(self.q, ledger, self.store, ff.epoch(ff.iso(self.clock))))
        final = source.payload([source.quote("2020-01", RIN_QUANTITY=""),
                                source.quote("2026-12", RIN_QUANTITY="777"), source.quote("2027-02", "6")])
        first = self.capture(final, at=dt.datetime(2027, 3, 3, 12, tzinfo=UTC), edition="2027-02")
        self.capture(source.payload([source.quote("2026-12", RIN_QUANTITY="888"), source.quote("2027-03", "6")]),
                     at=dt.datetime(2027, 4, 3, 12, tzinfo=UTC), edition="2027-03")
        value, locator = wk.first_observed(self.q, ledger, self.store, ff.epoch(ff.iso(self.clock)))
        self.assertEqual(value, Decimal(777))
        self.assertEqual(locator, first)
        self.assertNotEqual(locator, old)
        self.assertEqual(locator["availability_basis"], "FirstFetch")
        self.assertEqual(locator["catalogue"]["url"], epa.CATALOGUE_URL)
        conflict = copy.deepcopy(first)
        conflict["catalogue"]["bytes"] += 1
        ff.append_line(ledger.p("inputs.jsonl"), conflict)
        self.assert_refused(505, wk.first_observed, self.q, ledger, self.store, ff.epoch(ff.iso(self.clock)))

    def test_monthly_rounds_are_immutable_concurrent_and_keep_the_input_cutoff(self):
        described = rounds.describe(str(self.template))
        self.assertIn("target_month", described["monthly_release_fields"])
        self.assertNotIn("target_week", described["cohort"][0])
        with ThreadPoolExecutor(max_workers=2) as pool:
            results = list(pool.map(lambda _: self.freeze(), range(2)))
        self.assertEqual(len({row["questions_digest"] for row in results}), 1)
        self.assertEqual(sum(not row["reused"] for row in results), 1)
        saved = json.loads(Path(results[0]["questions_path"]).read_bytes())
        generated = saved["questions"][0]
        self.assertEqual(generated["target_month"], "2027-01")
        self.assertEqual(generated["horizon"], monthly.horizon("2027-01"))
        self.assertNotIn("target_week", generated)
        self.assertEqual(generated["cutoff_pinned_utc"], ff.iso(source.T3))
        self.capture(payload([*self.series, (monthly.shift(ANCHOR, 1), Decimal(9999999))]), at=source.T4, edition="2026-11")
        self.assertEqual(self.resolved(generated)["inputs"], [dict(self.first, inputs_as_of=self.first["utc"])])
        self.assertTrue(self.freeze()["reused"])
        changed = schedule_for(self.template, self.first["utc"])
        changed["releases"][0]["release_due"] = "2027-03-02T00:00:00Z"
        round_tests.write_json(self.schedule, changed)
        self.assert_refused(505, self.freeze)

    def test_mixed_weekly_monthly_round_builds_keep_distinct_periods(self):
        monthly_schedule = schedule_for(self.template, self.first["utc"])
        weekly = round_tests.question("F1", dt.date(2026, 12, 11))
        weekly_template = round_tests.write_json(self.root / "weekly.json", {"questions": [weekly]})
        weekly_schedule = round_tests.schedule_for(weekly_template, cutoff=self.first["utc"])
        template = document(self.q)
        template["questions"].append(weekly)
        round_tests.write_json(self.template, template)
        monthly_schedule["template_blake3"] = ff.b3(self.template.read_bytes())
        monthly_schedule["releases"].extend(weekly_schedule["releases"])
        round_tests.write_json(self.schedule, monthly_schedule)
        anchor = dt.date(2026, 11, 27)
        values = [(anchor - dt.timedelta(weeks=399 - i), str(Decimal(80) + Decimal(i % 52) / 10))
                  for i in range(400)]
        round_tests.capture(self.ledger, self.store, weekly, source.T1 - dt.timedelta(hours=2), values)
        created = self.freeze()
        code, output = t15.wcli("build", "--ledger", self.ledger, "--questions", created["questions_path"],
                                "--store", self.store)
        self.assertEqual(code, 0, output)
        built = {row["qid"].split("-")[0]: row for row in output["built"]}
        self.assertEqual(set(built), {"F1", "F6"})
        self.assertEqual((built["F1"]["anchor"], built["F1"]["target"]), ("2026-11-27", "2026-12-18"))
        self.assertNotIn("horizon_months", built["F1"])
        self.assertEqual((built["F6"]["anchor_month"], built["F6"]["target_month"], built["F6"]["horizon_months"]),
                         ("2026-10", "2027-01", 3))
        self.assertNotIn("target_week", built["F6"])

    def test_monthly_schedules_refuse_week_mixing_bad_boundaries_and_nonadvancement(self):
        base = schedule_for(self.template, self.first["utc"])
        for changes in ({"target_week": "2027-01-01"}, {rounds.BOUNDARY_ADJUSTMENT: {"start": 3600, "end": 0}},
                        {"horizon": {"start": "2027-01-01T00:00:00Z", "end": "2027-01-29T00:00:00Z"}}):
            bad = copy.deepcopy(base)
            bad["releases"][0].update(changes)
            self.assert_refused(902, rounds.schedule_document, ff.canonical(bad))
        round_tests.write_json(self.schedule, schedule_for(self.template, self.first["utc"], advance=0))
        self.assert_refused(902, self.freeze)
        weekly = round_tests.question("F1", dt.date(2026, 12, 11))
        bad = rounds.schedule_document(ff.canonical(base))
        bad["releases"][0]["questions"] = [weekly["qid"]]
        self.assert_refused(902, rounds.generate, {"questions": [weekly]}, bad, ff.iso(source.T3), "x", wk.prereg_doc("x"))

    def test_input_or_outcome_discovered_at_the_append_boundary_blocks_registration(self):
        resolved = self.resolved(dict(self.q, inputs_as_of=self.first["utc"]))
        wk.verify_input_vintage(resolved, self.ledger, self.store)
        draft = {"segment": {"inputs": resolved["inputs"]}}
        path = round_tests.write_json(self.root / "pending-registration.json", draft)
        kwargs = {"derived_context": {"question": resolved, "store": self.store}, "expected_draft": draft}
        catalogue_path = Path(self.store, self.first["catalogue"]["blake3"][7:])
        original = catalogue_path.read_bytes()
        with mock.patch.object(ff, "append_registration", side_effect=AssertionError("invalid registration appended")), \
                mock.patch.object(wk, "ff_cli", side_effect=AssertionError("invalid registration timestamped")):
            catalogue_path.write_bytes(b"changed after preflight")
            self.assert_refused(505, wk.register_one, self.ledger, str(path), None, [], **kwargs)
            catalogue_path.write_bytes(original)
            self.capture(source.payload([source.quote("2026-12", RIN_QUANTITY="123")]),
                         at=dt.datetime(2027, 1, 3, 12, tzinfo=UTC), edition="2026-12")
            self.assert_refused(510, wk.register_one, self.ledger, str(path), None, [], **kwargs)
        self.assertEqual(ff.Ledger(self.ledger).entries(), [])

    def test_model_cutoff_cannot_postdate_registration_and_preregistration_bytes_are_preserved(self):
        resolved = self.resolved()
        body = {"segment": {"inputs": resolved["inputs"]}, "recorded": ff.iso(source.T1 - dt.timedelta(seconds=1))}
        self.assert_refused(510, wk.registered_manifest, body, self.q)
        body["recorded"] = ff.iso(source.T3)
        wk.registered_manifest(body, self.q)
        historic = json.loads(Path(wk.LEDGER, "preregistration", "preregistration.json").read_bytes())
        self.assertEqual(wk.prereg_doc(historic["written_utc"]), historic)


class SignedMonthlyF6(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        t14.setUpModule()

    @classmethod
    def tearDownClass(cls):
        t14.tearDownModule()

    def test_monthly_round_register_admit_submit_replay_and_observed_scoring(self):
        case = t15.Case()
        case.preregister()
        ledger = ff.Ledger(case.ledger)
        store = str(Path(case.e.d, "inputs"))
        current_month = ff.now().date().replace(day=1)
        anchor = monthly.shift(current_month, -2)
        series = observations(anchor)
        q = question(monthly.label(current_month))

        def capture(data, edition, at=None):
            bodies = {epa.CATALOGUE_URL: source.catalogue([edition]), source.edition_url(edition): data}
            opener = lambda request, **kwargs: source.Response(request.full_url, bodies[request.full_url])
            with mock.patch.object(epa.urllib.request, "urlopen", side_effect=opener):
                if at is None:
                    return wk.fetch_input(epa.CATALOGUE_URL, epa.SOURCE, store, ledger.p("inputs.jsonl"), epa.FORMAT)
                with mock.patch.object(ff, "now", return_value=at):
                    return wk.fetch_input(epa.CATALOGUE_URL, epa.SOURCE, store, ledger.p("inputs.jsonl"), epa.FORMAT)

        first = capture(payload(series), monthly.label(anchor))
        template = round_tests.write_json(Path(case.e.d, "monthly-template.json"), document(q))
        schedule = round_tests.write_json(Path(case.e.d, "monthly-schedule.json"), schedule_for(template, first["utc"], "signed-monthly"))
        created = rounds.freeze_round(case.ledger, str(template), str(schedule), store)
        generated = json.loads(Path(created["questions_path"]).read_bytes())["questions"][0]
        capture(payload(series[:-1] + [(anchor, Decimal(9999999))]), monthly.label(anchor))
        args = ["--ledger", case.ledger, "--questions", created["questions_path"], "--store", store]
        for _ in range(2):
            code, built = t15.wcli("build", *args)
            self.assertEqual(code, 0, built)
            self.assertEqual(built["built"][0]["target_month"], generated["target_month"])
            self.assertEqual(built["built"][0]["Entrant"]["n"], 57)
        draft = json.loads(Path(case.ledger, "drafts", generated["qid"], "baseline-SeasonalNaive.json").read_bytes())
        self.assertEqual(draft["author"], monthly.BASELINE)
        self.assertEqual(draft["segment"]["inputs"], [dict(first, inputs_as_of=first["utc"])])
        self.assertEqual(draft["segment"]["model"]["horizon_months"], 3)
        self.assertNotIn("target_week", draft["segment"]["model"])
        catalogue_path = Path(store, first["catalogue"]["blake3"][7:])
        original = catalogue_path.read_bytes()
        catalogue_path.write_bytes(b"changed before registration")
        code, refused = t15.wcli("register", *args)
        self.assertEqual((code, refused["code"]), (8, 505), refused)
        self.assertEqual(ledger.entries(), [])
        catalogue_path.write_bytes(original)
        with mock.patch.object(wk, "TSAS", ("local-a", "local-b")):
            code, registered = t15.wcli("register", *args)
        self.assertEqual(code, 0, registered)
        self.assertEqual(len(ledger.entries()), 2)
        commit = case.e.commit_push([case.ledger], "monthly RIN forecast and seasonal companion")
        entrant = None
        for entry in ledger.entries():
            self.assertEqual(t14.cli(case.ledger, "index", entry["id"], commit)[0], 0)
            code, admitted = t14.cli(case.ledger, "admit", entry["id"])
            self.assertEqual(code, 0, admitted)
            self.assertEqual(case.e.env(entry["id"])["timestamp_policy"], "TwoIndependentTsa")
            body = json.loads(Path(ledger.body_path(entry["id"])).read_bytes())
            if body["segment"]["role"] == "forecast":
                entrant = entry["id"]
                self.assertEqual(body["author"], monthly.ENTRANT)
        self.assertIsNotNone(entrant)
        case.await_proven(entrant)
        code, replay = t15.wcli("replay", *args)
        self.assertEqual((code, replay["replayed"]), (0, 2), replay)
        template_body = json.loads(Path(ledger.body_path(entrant)).read_bytes())
        submission = {"schema": submissions.SCHEMA, "template": entrant,
                      "author": {"kind": "Entrant", "id": "monthly-external-v1"},
                      "model": "External monthly RIN quantiles", "dist": template_body["dist"]}
        submitted_path = round_tests.write_json(Path(case.e.d, "monthly-submission.json"), submission)
        code, submitted = t15.wcli("submit", *args, "--submission", str(submitted_path))
        self.assertEqual(code, 0, submitted)
        external = submitted["id"]
        external_body = json.loads(Path(ledger.body_path(external)).read_bytes())
        self.assertEqual(set(external_body["segment"]["model"]), {"method", "target_month", "horizon_months"})
        case.full(external)
        case.await_proven(external)
        self.assertEqual(t15.wcli("submit", *args, "--submission", str(submitted_path))[1]["id"], external)
        code, replay = t15.wcli("replay", *args)
        self.assertEqual((code, len(replay["external_submissions_verified"])), (0, 1), replay)
        target = monthly.month(generated["target_month"])
        observed_at = dt.datetime.combine(monthly.shift(target, 1), dt.time(12), UTC) + dt.timedelta(days=2)
        first_outcome = capture(source.payload([source.quote(monthly.label(target), RIN_QUANTITY="7777777")]),
                                monthly.label(target), at=observed_at)
        capture(source.payload([source.quote(monthly.label(target), RIN_QUANTITY="8888888")]),
                monthly.label(target), at=observed_at + dt.timedelta(days=1))
        with mock.patch.object(ff, "now", return_value=observed_at + dt.timedelta(days=2)):
            code, score = t15.wcli("score-observed", *args, "--registration", entrant)
            self.assertEqual(code, 0, score)
            self.assertEqual((score["observed"], score["horizon_months"], score["target_month"]),
                             ("7777777", 3, generated["target_month"]))
            self.assertEqual(score["archive"], first_outcome)
            self.assertEqual(score["outcome_basis"], "FirstObserved")
            self.assertEqual(score["official_resolution"], "PendingFirstReleaseEvidence")
            self.assertFalse(score["qualification_asserted"])
            self.assertNotIn("horizon_weeks", score)
            code, pending = t15.wcli("score-observed", *args, "--registration", entrant,
                                    "--release-mode", "PubliclyAvailableAtTime")
            self.assertEqual((code, pending["status"]), (0, "PendingFirstReleaseEvidence"), pending)
            code, report = t15.wcli("scorecard-observed", *args)
            self.assertEqual(code, 0, report)
            self.assertEqual(report["by_status"], {"DescriptiveFirstObserved": 2})
            for key in ("comparisons", "descriptive_calibration", "common_question_comparisons"):
                self.assertEqual(len(report[key]), 2)
                self.assertTrue(all(row["horizon_months"] == 3 and "horizon_weeks" not in row for row in report[key]))
            model_id = f"{monthly.ENTRANT['kind']}:{monthly.ENTRANT['id']}"
            code, comparison = t15.wcli("compare-entrants", *args, "--authors", "Entrant:monthly-external-v1", model_id)
            self.assertEqual(code, 0, comparison)
            row, = comparison["strata"]
            self.assertEqual(row["horizon_months"], 3)
            self.assertEqual(row["questions"][0]["target_month"], generated["target_month"])
            self.assertEqual(row["matched_author_fills"]["mean_candidate_minus_reference"], "0")
            code, recorded = t15.wcli("record-observed", *args)
            self.assertEqual((code, recorded["appended"]), (0, True), recorded)
            self.assertIn("monthly_rin_models.py", recorded["record"]["evidence"]["scorer_files"])
            self.assertIn("epa_rins.py", recorded["record"]["evidence"]["scorer_files"])
            code, history = t15.wcli("score-history", *args, "--expected-head", recorded["head"])
            self.assertEqual((code, history["head"]), (0, recorded["head"]), history)
            code, counted = t15.wcli("count", *args)
            self.assertEqual(counted["counted_total"], 2, counted)
            self.assertEqual(counted["families"], ["F6"])
            late = dict(submission, author={"kind": "Entrant", "id": "late-monthly"})
            late_path = round_tests.write_json(Path(case.e.d, "late-monthly.json"), late)
            code, refused = t15.wcli("submit", *args, "--submission", str(late_path))
            self.assertEqual((code, refused["code"]), (3, 510), refused)
        self.assertEqual(t15.wcli("replay", *args)[0], 0)
        catalogue_path.write_bytes(b"changed after admission")
        code, refused = t15.wcli("replay", *args)
        self.assertEqual((code, refused["code"]), (8, 505), refused)
        catalogue_path.write_bytes(original)
        self.assertEqual(rounds.freeze_round(case.ledger, str(template), str(schedule), store)["questions_digest"],
                         created["questions_digest"])


if __name__ == "__main__":
    unittest.main()
