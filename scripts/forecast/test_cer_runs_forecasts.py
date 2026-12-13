"""Native CER source evidence reaches public F3 rounds, registration, replay and outcomes."""
import copy
import datetime as dt
import json
from decimal import Decimal
from pathlib import Path
import unittest
from unittest import mock

import cer_runs as cer
import forl_forecast as ff
import frozen_questions as frozen
import test_bd_014 as t14
import test_bd_015 as t15
import test_cer_runs as source
import test_wk0_rounds as round_tests
import wk0_registrations as wk
import wk0_rounds as rounds

UTC = dt.timezone.utc
ANCHOR = dt.date(2026, 11, 24)


def question(target=None):
    target = target or ANCHOR + dt.timedelta(days=21)
    q = round_tests.question("F3", target)
    q.update(qid="F3-native-" + target.isoformat(), input_format=cer.FORMAT, unit="%",
             input_urls=[cer.DATA_URL])
    return q


def observations(anchor=ANCHOR, count=400):
    return [(anchor - dt.timedelta(weeks=count - 1 - i), Decimal("103") + Decimal(i % 52) / 100)
            for i in range(count)]


def payload(series):
    return source.payload([source.quote(day.isoformat(), **{"Percent Of Capacity": "" if value is None else str(value)})
                           for day, value in series])


def questions_document(q):
    return {"inputs": [{"source_id": cer.SOURCE, "url": cer.DATA_URL, "format": cer.FORMAT}], "questions": [q]}


class NativeF3(source.RunsFixture):
    def setUp(self):
        super().setUp()
        round_tests.write_json(Path(self.ledger, "format.json"), {"ledger": "native-cer-fixture"})
        policy = ff.canonical(wk.prereg_doc(ff.iso(source.T1 - dt.timedelta(days=1))))
        ff.write_once(wk.PreregLedger(self.ledger).body_path("x"), policy)
        ff.append_line(str(Path(self.ledger, "preregistration", "proof.jsonl")), {"blake3": ff.b3(policy)})
        self.q = question()
        self.series = observations()
        self.data = payload(self.series)
        self.first = self.capture(self.data)
        self.clock = source.T3
        self.template = round_tests.write_json(self.root / "template.json", questions_document(self.q))
        self.schedule = round_tests.write_json(self.root / "schedule.json", round_tests.schedule_for(
            self.template, "native-next", cutoff=self.first["utc"]))

    def resolved(self, q=None, cutoff=None):
        return wk.resolve_inputs(q or self.q, self.ledger, cutoff)

    def models(self, q=None):
        resolved = self.resolved(q)
        return wk.archived_models(resolved, self.store, [], [], {}, ledger=self.ledger)

    def freeze(self):
        return rounds.freeze_round(self.ledger, str(self.template), str(self.schedule), self.store)

    def test_native_fetch_uses_both_publisher_objects_and_preserves_overutilization(self):
        with mock.patch.object(cer.cer_io.urllib.request, "urlopen", side_effect=self.opener(self.data)) as fetch:
            receipt = wk.fetch_input(cer.DATA_URL, cer.SOURCE, self.store, str(Path(self.ledger, "inputs.jsonl")),
                                     cer.FORMAT)
        self.assertEqual([call.args[0].full_url for call in fetch.call_args_list],
                         [cer.DICTIONARY_URL, cer.DATA_URL])
        selected = self.resolved()["inputs"][0]
        self.assertEqual(selected, dict(receipt, inputs_as_of=receipt["utc"]))
        self.assertEqual(selected["dictionary"]["blake3"], cer.DICTIONARY_DIGEST)
        model = self.models()["Persistence"]
        self.assertEqual(Decimal(model["point"]), self.series[-1][1])
        self.assertGreater(Decimal(model["values"][-1]), 100)
        self.assertEqual(wk.parse_source(self.resolved(), self.data, store=self.store), self.series)

    def test_question_identity_cannot_change_source_region_measure_or_unit(self):
        variants = [{"unit": "fraction"}, {"unit": "percent"}, {"region": "Western Canada"},
                    {"cer_region": "Canada"}, {"cer_region": ["Ontario"]}, {"series": "Crude Volumes For The Week"},
                    {"source_id": "SRC:CA-12"}, {"family": "F1"}, {"aggregation": "monthly"},
                    {"input_urls": [cer.DICTIONARY_URL]}, {"input_urls": [cer.DATA_URL, cer.DICTIONARY_URL]}]
        for changes in variants:
            with self.subTest(changes=changes):
                bad = dict(self.q, **changes)
                self.assert_refused(902, wk.validate_cer_question, bad)
                self.assert_refused(902, rounds.template_document, ff.canonical(questions_document(bad)))
        self.assert_refused(902, wk.fetch_input, cer.DICTIONARY_URL, cer.SOURCE, self.store,
                            str(Path(self.ledger, "inputs.jsonl")), cer.FORMAT)

    def test_native_and_legacy_captures_at_the_same_url_never_substitute(self):
        raw = b"Region,Week End,Percent Of Capacity\nOntario,11/24/2026,81.5\n"
        legacy = dict(self.first, blake3=ff.b3(raw), bytes=len(raw), utc=ff.iso(source.T2))
        for key in ("format", "parser", "dictionary", "rows", "source_policy", "availability_basis", "payload_kind", "store"):
            legacy.pop(key, None)
        ff.write_once(str(Path(self.store, legacy["blake3"][7:])), raw)
        ff.append_line(str(Path(self.ledger, "inputs.jsonl")), legacy)
        self.assertEqual(self.resolved()["inputs"][0]["blake3"], self.first["blake3"])
        old = dict(self.q, unit="percent")
        old.pop("input_format")
        resolved = self.resolved(old, ff.iso(source.T3))
        self.assertEqual(resolved["inputs"][0]["blake3"], legacy["blake3"])
        self.assertEqual(wk.parse_source(resolved, raw), [(ANCHOR, Decimal("81.5"))])
        # A dictionary-free capture cannot establish native availability before the native receipt.
        self.rewrite(dict(legacy, utc=ff.iso(source.T1 - dt.timedelta(hours=1))), self.first)
        self.assert_refused(510, wk.resolve_inputs, self.q, self.ledger,
                            ff.iso(source.T1 - dt.timedelta(minutes=30)))

    def test_frozen_cutoff_survives_revisions_and_rejects_equal_time_conflicts(self):
        latest = self.capture(payload(self.series[:-1] + [(ANCHOR, "90")]), at=source.T2)
        self.clock = source.T3
        pinned = dict(self.q, inputs_as_of=self.first["utc"])
        self.assertEqual(self.resolved(pinned)["inputs"][0]["blake3"], self.first["blake3"])
        self.assertEqual(self.resolved()["inputs"][0]["blake3"], latest["blake3"])
        self.assert_refused(505, wk.resolve_inputs, pinned, self.ledger, latest["utc"])
        self.assert_refused(510, wk.resolve_inputs, self.q, self.ledger, ff.iso(source.T3 + dt.timedelta(days=1)))
        original = self.resolved(pinned)
        wk.verify_input_vintage(original, self.ledger, self.store)
        conflict = copy.deepcopy(self.first)
        conflict["dictionary"]["bytes"] += 1
        ff.append_line(str(Path(self.ledger, "inputs.jsonl")), conflict)
        self.assert_refused(505, wk.verify_input_vintage, original, self.ledger, self.store)
        self.assert_refused(505, self.freeze)

    def test_dictionary_and_csv_bytes_are_required_before_model_or_round_retention(self):
        dictionary = Path(self.store, cer.DICTIONARY_DIGEST[7:])
        dictionary.write_bytes(source.DICTIONARY + b"changed")
        self.assert_refused(505, self.models)
        self.assert_refused(505, self.freeze)
        self.assertEqual(list(Path(self.ledger, frozen.DIRECTORY).glob("*.json")), [])
        dictionary.write_bytes(source.DICTIONARY)
        resolved = self.resolved()
        self.assert_refused(506, wk.verify_input_vintage, resolved, self.ledger)
        changed = copy.deepcopy(resolved)
        changed["inputs"][0]["dictionary"]["blake3"] = "blake3:" + "0" * 64
        self.assert_refused(902, wk.verify_source_format, self.q, changed["inputs"][0])
        changed = copy.deepcopy(resolved)
        changed["inputs"][0]["payload_kind"] = "ReconstructedLatest"
        self.assert_refused(510, wk.verify_source_format, self.q, changed["inputs"][0])
        Path(self.store, self.first["blake3"][7:]).write_bytes(b"corrupt source CSV")
        self.assert_refused(505, self.models)

    def test_model_history_requires_numeric_weekly_utilization_without_imputation(self):
        self.capture(payload(self.series[:-1] + [(ANCHOR, None)]), at=source.T2)
        self.clock = source.T3
        self.assert_refused(506, self.models)
        self.capture(payload(self.series[:100] + self.series[101:]), at=source.T2 + dt.timedelta(hours=1))
        self.clock = source.T3
        self.assert_refused(506, self.models)
        wrong_day = self.series[:-1] + [(ANCHOR + dt.timedelta(days=1), "105")]
        self.capture(payload(wrong_day), at=source.T2 + dt.timedelta(hours=2))
        self.clock = source.T3
        self.assert_refused(902, self.models)

    def test_first_observed_preserves_dictionary_and_ignores_unrelated_missing_values(self):
        target = dt.date.fromisoformat(self.q["target_week"])
        observed_at = dt.datetime.combine(target + dt.timedelta(days=2), dt.time(12), UTC)
        sparse = [(self.series[0][0], None), (target, None)]
        self.capture(payload(sparse), at=observed_at)
        ledger = ff.Ledger(self.ledger)
        self.assertIsNone(wk.first_observed(self.q, ledger, self.store, ff.epoch(ff.iso(self.clock))))
        first_numeric = self.capture(payload([sparse[0], (target, "105.760")]),
                                     at=observed_at + dt.timedelta(hours=1))
        self.capture(payload([(target, "93.120")]), at=observed_at + dt.timedelta(days=1))
        value, evidence = wk.first_observed(self.q, ledger, self.store, ff.epoch(ff.iso(self.clock)))
        self.assertEqual(value, Decimal("105.760"))
        self.assertEqual(evidence, first_numeric)
        self.assertEqual(evidence["dictionary"]["blake3"], cer.DICTIONARY_DIGEST)
        self.assertEqual(evidence["availability_basis"], "FirstFetch")
        self.assertEqual(evidence["parser"], cer.PARSER)
        # A conflicting dictionary descriptor at that first observed instant cannot be ignored.
        wrong = copy.deepcopy(first_numeric)
        wrong["dictionary"]["bytes"] += 1
        ff.append_line(str(Path(self.ledger, "inputs.jsonl")), wrong)
        self.assert_refused(505, wk.first_observed, self.q, ledger, self.store, ff.epoch(ff.iso(self.clock)))

    def test_native_recurring_round_retains_its_original_capture_and_dictionary(self):
        result = self.freeze()
        document = json.loads(Path(result["questions_path"]).read_bytes())
        generated = document["questions"][0]
        self.assertEqual(generated["input_format"], cer.FORMAT)
        self.assertEqual(generated["unit"], "%")
        self.assertEqual(generated["cer_region"], self.q["cer_region"])
        self.capture(payload(self.series[:-1] + [(ANCHOR, "90")]), at=source.T2)
        self.clock = source.T3
        resolved = self.resolved(generated)
        self.assertEqual(resolved["inputs"], [dict(self.first, inputs_as_of=self.first["utc"])])
        wk.verify_input_vintage(resolved, self.ledger, self.store)
        self.assertEqual(self.freeze()["questions_digest"], result["questions_digest"])
        self.assertFalse(result["qualification_asserted"])

    def test_newly_observed_target_closes_registration_despite_an_older_model_cutoff(self):
        resolved = self.resolved(dict(self.q, inputs_as_of=self.first["utc"]))
        target = dt.date.fromisoformat(self.q["target_week"])
        observed_at = dt.datetime.combine(target + dt.timedelta(days=2), dt.time(12), UTC)
        self.capture(payload([*self.series, (target, "105.760")]), at=observed_at)
        draft = {"segment": {"inputs": resolved["inputs"]}}
        path = round_tests.write_json(self.root / "not-yet-registered.json", draft)
        with mock.patch.object(ff, "append_registration", side_effect=AssertionError("late registration appended")), \
                mock.patch.object(wk, "ff_cli", side_effect=AssertionError("late registration timestamped")):
            self.assert_refused(510, wk.register_one, self.ledger, str(path), None, [],
                                derived_context={"question": resolved, "store": self.store}, expected_draft=draft)
        self.assertEqual(ff.Ledger(self.ledger).entries(), [])

    def test_recorded_registration_cannot_precede_its_native_input_cutoff(self):
        resolved = self.resolved()
        body = {"segment": {"inputs": resolved["inputs"]}, "recorded": ff.iso(source.T1 - dt.timedelta(seconds=1))}
        self.assert_refused(510, wk.registered_manifest, body, self.q)
        body["recorded"] = ff.iso(source.T3)
        wk.registered_manifest(body, self.q)
        future = copy.deepcopy(body)
        future["segment"]["inputs"][0]["inputs_as_of"] = ff.iso(source.T3 + dt.timedelta(seconds=1))
        self.assert_refused(510, wk.registered_manifest, future, self.q)


class SignedNativeF3(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        t14.setUpModule()

    @classmethod
    def tearDownClass(cls):
        t14.tearDownModule()

    def test_native_round_build_register_admit_replay_and_first_observed_score(self):
        case = t15.Case()
        case.preregister()
        ledger = ff.Ledger(case.ledger)
        store = str(Path(case.e.d, "inputs"))
        today = ff.now().date()
        anchor = today - dt.timedelta(days=(today.weekday() - 1) % 7 + 7)
        series = observations(anchor)
        q = question(anchor + dt.timedelta(days=21))

        def capture(data, at=None):
            bodies = {cer.DATA_URL: data, cer.DICTIONARY_URL: source.DICTIONARY}
            opener = lambda request, **kwargs: source.Response(request.full_url, bodies[request.full_url])
            with mock.patch.object(cer.cer_io.urllib.request, "urlopen", side_effect=opener):
                if at is None:
                    return wk.fetch_input(cer.DATA_URL, cer.SOURCE, store, ledger.p("inputs.jsonl"), cer.FORMAT)
                with mock.patch.object(ff, "now", return_value=at):
                    return wk.fetch_input(cer.DATA_URL, cer.SOURCE, store, ledger.p("inputs.jsonl"), cer.FORMAT)

        first = capture(payload(series))
        template = round_tests.write_json(Path(case.e.d, "native-template.json"), questions_document(q))
        schedule = round_tests.write_json(Path(case.e.d, "native-schedule.json"), round_tests.schedule_for(
            template, "signed-native", cutoff=first["utc"]))
        frozen_round = rounds.freeze_round(case.ledger, str(template), str(schedule), store)
        generated = json.loads(Path(frozen_round["questions_path"]).read_bytes())["questions"][0]
        capture(payload(series[:-1] + [(anchor, "91.0")]))
        args = ["--ledger", case.ledger, "--questions", frozen_round["questions_path"], "--store", store]
        for _ in range(2):
            code, built = t15.wcli("build", *args)
            self.assertEqual(code, 0, built)
            self.assertEqual(Decimal(built["built"][0]["Persistence"]["point"]), series[-1][1])
        draft = json.loads(Path(case.ledger, "drafts", generated["qid"], "baseline-Persistence.json").read_bytes())
        self.assertEqual(draft["segment"]["inputs"], [dict(first, inputs_as_of=first["utc"])])
        dictionary = Path(store, cer.DICTIONARY_DIGEST[7:])
        dictionary.write_bytes(b"changed dictionary")
        code, refused = t15.wcli("register", *args)
        self.assertEqual((code, refused["code"]), (8, 505), refused)
        self.assertEqual(ledger.entries(), [])
        dictionary.write_bytes(source.DICTIONARY)
        with mock.patch.object(wk, "TSAS", ("local-a", "local-b")):
            code, registered = t15.wcli("register", *args)
        self.assertEqual(code, 0, registered)
        self.assertEqual(len(ledger.entries()), 2)
        head = case.e.commit_push([case.ledger], "native CER round with pinned dictionary")
        entrant = None
        for entry in ledger.entries():
            self.assertEqual(t14.cli(case.ledger, "index", entry["id"], head)[0], 0)
            code, admitted = t14.cli(case.ledger, "admit", entry["id"])
            self.assertEqual(code, 0, admitted)
            self.assertEqual(case.e.env(entry["id"])["timestamp_policy"], "TwoIndependentTsa")
            body = json.loads(Path(ledger.body_path(entry["id"])).read_bytes())
            self.assertEqual(body["segment"]["inputs"], [dict(first, inputs_as_of=first["utc"])])
            if body["segment"]["role"] == "forecast":
                entrant = entry["id"]
        self.assertIsNotNone(entrant)
        case.await_proven(entrant)
        code, replay = t15.wcli("replay", *args)
        self.assertEqual((code, replay["replayed"], replay["questions"]), (0, 2, 1), replay)
        target = dt.date.fromisoformat(generated["target_week"])
        observed_at = dt.datetime.combine(target + dt.timedelta(days=2), dt.time(12), UTC)
        first_outcome = capture(payload([*series, (target, "105.760")]), at=observed_at)
        capture(payload([*series, (target, "93.120")]), at=observed_at + dt.timedelta(days=1))
        with mock.patch.object(ff, "now", return_value=observed_at + dt.timedelta(days=2)):
            code, scored = t15.wcli("score-observed", *args, "--registration", entrant, "--as-of", ff.iso(ff.now()))
        self.assertEqual(code, 0, scored)
        self.assertEqual(Decimal(scored["observed"]), Decimal("105.760"))
        self.assertEqual(scored["archive"], first_outcome)
        self.assertEqual(scored["outcome_basis"], "FirstObserved")
        self.assertEqual(scored["official_resolution"], "PendingFirstReleaseEvidence")
        self.assertFalse(scored["qualification_asserted"])
        self.assertEqual(t15.wcli("replay", *args)[0], 0)
        dictionary.write_bytes(b"corrupt after admission")
        code, refused = t15.wcli("replay", *args)
        self.assertEqual((code, refused["code"]), (8, 505), refused)
        dictionary.write_bytes(source.DICTIONARY)
        self.assertEqual(rounds.freeze_round(case.ledger, str(template), str(schedule), store)["questions_digest"],
                         frozen_round["questions_digest"])


if __name__ == "__main__":
    unittest.main()
