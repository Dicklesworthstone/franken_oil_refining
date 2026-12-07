#!/usr/bin/env python3
"""BD-015 tests: eligibility, the baseline models, the pre-registration and the counting of the first registrations.

No mocks of the cryptography or of git. The ledger cases reuse BD-014's harness: real `openssl ts -reply` responders
behind a real HTTP server, and a real git repository with a bare `origin`. Work files go to a fresh
tests/.work/bd014-<utc>-<pid>/ directory (BD-014's harness root); nothing is deleted, and a planted variant is made in a
copy.

Every planted case states the exact refusal (code, name, subcase, exit) or the exact exclusion reason. A refusal that is
the specified outcome passes (§72.2 rule 4). Counting a nowcast, an internal family or a single-receipt entry fails.
"""
import contextlib
import datetime as dt
import io
import json
import os
import random
import subprocess
import sys
import time
import unittest
from unittest import mock
from decimal import Decimal
from fractions import Fraction

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
import forl_forecast as fl  # noqa: E402
import test_bd_014 as t14  # noqa: E402
import wk0_registrations as w  # noqa: E402

FIX = os.path.join(ROOT, "tests", "fixtures", "bd_015")
BUDGET = ["--cores", "1", "--mem-gb", "1", "--wall-min", "10"]


def setUpModule():
    t14.setUpModule()


def tearDownModule():
    t14.tearDownModule()


def wcli(*args):
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        code = w.main([*args, *BUDGET])
    return code, json.loads(buf.getvalue())


def iso(t):
    return t.strftime("%Y-%m-%dT%H:%M:%SZ")


def now():
    return dt.datetime.now(dt.timezone.utc)


def question(**changes):
    """A frozen F1 public question whose valid time starts in three days."""
    n = now()
    q = {"qid": f"F1-PADD3-test-{random.randrange(1 << 30)}", "family": "F1", "visibility": "Public",
         "source_id": "SRC:EIA-03", "region": "PADD 3", "region_kind": "PADD",
         "series": "PET.W_NA_YUP_R30_PER.W", "observable": "Weekly PADD 3 utilization", "propkey": "util_pct",
         "support": "PADD 3, one report week", "instance": "a test week", "release": "WPSR, first release",
         "release_due": iso(n + dt.timedelta(days=10)), "vintage_rule": "FirstRelease",
         "cutoff_source": "published_schedule", "cutoff_pinned_utc": iso(n - dt.timedelta(hours=1)),
         "horizon": {"start": iso(n + dt.timedelta(days=3)), "end": iso(n + dt.timedelta(days=5))},
         "quantity": "refinery utilization", "unit": "percent", "aggregation": "weekly",
         "baselines": ["SeasonalNaive", "Persistence"], "primary_baseline": "SeasonalNaive",
         "inputs": [{"url": "https://www.eia.gov/test", "utc": iso(n), "blake3": "blake3:" + "0" * 64, "bytes": 1,
                     "source_id": "SRC:EIA-03"}]}
    q.update(changes)
    return q


def model(point=90):
    vals = [str(Decimal(point - 9 + i)) for i in range(19)]
    return {"values": vals, "method": "test", "point": str(point), "n": 100, "anchor_week": "2026-11-20",
            "target_week": "2026-12-11", "horizon_weeks": 3, "history": "test"}


class Case:
    """A BD-014 ledger in a git repository with a bare origin, signed by two independent local TSAs (roots A, B)."""

    def __init__(self, tsas=("local-a", "local-b", "local-a2")):
        self.e = t14.Env(tsas=tsas)
        self.ledger = self.e.ledger
        self.prereg = "blake3:" + "1" * 64
        self.questions_digest = "blake3:" + "2" * 64

    def preregister(self):
        code, out = wcli("prereg", "--ledger", self.ledger, "--tsas", "local-a", "local-b")
        assert code == 0, out
        delay = float(fl.epoch(out["proven_commit_time"]) - fl.epoch(fl.iso(fl.now())))
        if delay >= 0:
            time.sleep(delay + 0.01)
        return out

    def register(self, q, role, kind=None, registrations=None, **extra):
        if role == "baseline":
            b = {"kind": kind, "role": "companion", "primary": kind == q["primary_baseline"]}
            author = w.BASELINE_AUTHOR[kind]
        else:
            b = {"kind": q["primary_baseline"], "primary": q["primary_baseline"], "registrations": registrations}
            author = w.ENTRANT
        m = model()
        m["target_week"] = q.get("target_week", m["target_week"])
        digest = self.questions_digest
        if digest == "blake3:" + "2" * 64:
            # Low-level ledger tests retain genuine question evidence while remaining able to plant bad bodies.
            raw = fl.canonical({"questions": [q]})
            digest = fl.b3(raw)
            path = w.frozen_questions.archive_path(self.ledger, digest)
            if not os.path.exists(path):
                fl.write_once(path, raw)
        d = w.draft(q, role, m, author, b, self.prereg, digest)
        d.update(extra)
        t14._n[0] += 1
        p = os.path.join(self.e.d, f"draft-{t14._n[0]}.json")
        with open(p, "w") as fh:
            json.dump(d, fh)
        code, out = t14.cli(self.ledger, "register", p)
        assert code == 0, out
        return out["id"]

    def full(self, rid, tsas=("local-a", "local-b"), publish=True):
        self.e.stamp(rid, *tsas)
        if publish:
            self.e.publish(rid)
        code, out = t14.cli(self.ledger, "admit", rid)
        assert code == 0, out
        return self.e.env(rid)

    def question_set(self, q, tsas=("local-a", "local-b"), baseline_tsas=("local-a", "local-b")):
        ids = {k: self.register(q, "baseline", kind=k) for k in q["baselines"]}
        for rid in ids.values():
            self.full(rid, baseline_tsas)
        fid = self.register(q, "forecast", registrations=ids)
        self.full(fid, tsas)
        return fid, ids

    def await_proven(self, rid):
        """The local TSA's declared accuracy may place its latest issuance just ahead of now."""
        delay = float(fl.epoch(self.e.env(rid)["proven_commit_time"]) - fl.epoch(fl.iso(fl.now())))
        if delay >= 0:
            time.sleep(delay + 0.01)

    def count(self):
        code, out = wcli("count", "--ledger", self.ledger)
        return code, out

    def row(self, out, rid):
        return next(r for r in out["registrations"] if r["id"] == rid)


# ---------------------------------------------------------------------------------------------------------------

class Eligibility(unittest.TestCase):

    def test_planted_questions(self):
        with open(os.path.join(FIX, "planted_questions.json"), encoding="utf-8") as fh:
            fx = json.load(fh)
        self.assertGreaterEqual(len(fx["cases"]), 25)
        for c in fx["cases"]:
            with self.subTest(c["name"]):
                q = dict(fx["base"], **c["changes"])
                got = w.eligibility(q, c.get("grants", []), c.get("terms", []))
                for k, v in c["expect"].items():
                    self.assertEqual(got[k], v, f"{c['name']}: {k} = {got[k]!r}, expected {v!r}; {got['reasons']}")
                if got["status"] != "eligible":
                    self.assertTrue(got["reasons"], "every refusal or Pending names its reason")
                self.assertTrue(got["status"] != "eligible" or got["code"] is None)

    def test_the_registered_question_set(self):
        """The frozen WK0 set: every question eligible for the public count, >= 10 across >= 3 families."""
        with open(os.path.join(w.LEDGER, "questions.json"), encoding="utf-8") as fh:
            qs = json.load(fh)["questions"]
        res = [w.eligibility(q, *w.run_inputs(w.LEDGER)) for q in qs]
        self.assertTrue(all(r["status"] == "eligible" and r["lane"] == "public" for r in res), res)
        self.assertGreaterEqual(len(res), 10)
        self.assertGreaterEqual(len({r["family"] for r in res}), 3)
        for q in qs:
            self.assertLess(fl.epoch(q["cutoff_pinned_utc"]), fl.epoch(q["horizon"]["start"]))
            self.assertLess(fl.epoch(q["horizon"]["end"]), fl.epoch(q["release_due"]))

    def test_cli_exit_is_the_worst_refusal(self):
        d = os.path.join(t14.WORK, "bd015-cli")
        os.makedirs(d, exist_ok=True)
        p = os.path.join(d, "questions.json")
        with open(p, "w") as fh:
            json.dump({"questions": [question(), question(family="F7", source_id="SRC:EIA-15")]}, fh)
        code, out = wcli("eligibility", "--ledger", d, "--questions", p)
        self.assertEqual(code, 7)
        self.assertEqual([q["code"] for q in out["questions"]], [None, 513])

    def test_undeclared_budget_is_919_exit_2(self):
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            code = w.main(["count", "--ledger", w.LEDGER])
        self.assertEqual(code, 2)
        self.assertEqual(json.loads(buf.getvalue())["code"], 919)


class Inputs(unittest.TestCase):

    def test_eia_leaf_parse(self):
        with open(os.path.join(FIX, "eia_leaf_sample.html"), "rb") as fh:
            s = w.parse_eia_leaf(fh.read())
        self.assertEqual([d.isoformat() for d, _ in s[:1]], ["2025-12-05"])
        self.assertIn((dt.date(2026, 11, 20), Decimal("99.0")), s)
        self.assertEqual(s, sorted(s))
        self.assertTrue(all(d.weekday() == 4 for d, _ in s), "WPSR weeks end on Friday")

    def test_cer_runs_parse(self):
        with open(os.path.join(FIX, "cer_runs_sample.csv"), "rb") as fh:
            data = fh.read()
        s = w.parse_cer_runs(data, "Ontario")
        self.assertEqual(s, [(dt.date(2026, 10, 13), Decimal("86.650")), (dt.date(2026, 10, 20), Decimal("90.420"))])
        self.assertTrue(all(d.weekday() == 1 for d, _ in s), "CER weeks end on Tuesday")
        self.assertEqual(w.parse_cer_runs(data, "Nowhere"), [])

    def test_archived_input_digest_is_checked(self):
        d = os.path.join(t14.WORK, "bd015-store")
        os.makedirs(d, exist_ok=True)
        good = b"some bytes"
        dig = fl.b3(good)
        with open(os.path.join(d, dig.split(":", 1)[1]), "wb") as fh:
            fh.write(b"other bytes")
        with self.assertRaises(fl.Refused) as cm:
            w.load_input(dig, d)
        self.assertEqual((cm.exception.code, cm.exception.exit_code), (505, 8))

    def test_historical_input_selection(self):
        d = os.path.join(t14.WORK, "bd015-as-of")
        os.makedirs(d, exist_ok=True)
        index = os.path.join(d, "inputs.jsonl")
        url = "https://example.invalid/runs"
        q = {"input_urls": [url]}
        cutoff = "2026-11-30T11:00:00Z"
        row = {"source_id": "SRC:CA-13", "url": url, "utc": cutoff, "bytes": 100,
               "blake3": "blake3:" + "1" * 64}
        fl.append_line(index, row)  # Legacy request-start timestamps do not prove a completed fetch.
        with self.assertRaises(fl.Refused) as missing:
            w.resolve_inputs(q, d, cutoff)
        self.assertEqual((missing.exception.code, missing.exception.kw["subcase"]), (510, "vintage_not_observed"))
        complete = dict(row, time_basis="response_complete")
        fl.append_line(index, dict(complete, utc="2026-11-30T11:00:00.000000001Z", blake3="blake3:" + "2" * 64))
        with self.assertRaises(fl.Refused) as future:
            w.resolve_inputs(q, d, cutoff)
        self.assertEqual(future.exception.code, 510)
        fl.append_line(index, complete)
        fl.append_line(index, dict(complete, utc="2026-11-29T10:00:00Z", blake3="blake3:" + "3" * 64))
        chosen = w.resolve_inputs(q, d, cutoff)["inputs"][0]
        self.assertEqual((chosen["blake3"], chosen["inputs_as_of"]), (row["blake3"], cutoff))
        fl.append_line(index, dict(complete, blake3="blake3:" + "4" * 64))
        with self.assertRaises(fl.Refused) as ambiguous:
            w.resolve_inputs(q, d, cutoff)
        self.assertEqual(ambiguous.exception.code, 505)

    def test_unfetched_input_is_506(self):
        with self.assertRaises(fl.Refused) as cm:
            w.resolve_inputs({"input_urls": ["https://example.invalid/x"]}, os.path.join(t14.WORK, "nowhere"))
        self.assertEqual(cm.exception.code, 506)

    def test_analyze_needs_a_rights_basis(self):
        w.require_analyze("SRC:EIA-03", [])
        w.require_analyze("SRC:ST-25", [{"source_id": "SRC:ST-25", "uses": ["Analyze"]}])
        with self.assertRaises(fl.Refused) as cm:
            w.require_analyze("SRC:ST-25", [{"source_id": "SRC:ST-25", "uses": ["Fetch", "Retain"]}])
        self.assertEqual((cm.exception.code, cm.exception.name, cm.exception.exit_code), (508, "licence_taint", 7))

    def test_terms_text_digest_ignores_markup_and_scripts(self):
        a = b"<html><script>var t=1</script><p>Terms  of\n use</p></html>"
        b = b"<html><script>var t=2</script><div>Terms of use</div><!-- c --></html>"
        self.assertEqual(w.terms_text_digest(a), w.terms_text_digest(b))
        self.assertNotEqual(w.terms_text_digest(a), w.terms_text_digest(b"<p>Terms of reuse</p>"))


class SourceTerms(unittest.TestCase):

    def test_changed_canadian_terms_block_build_and_registration(self):
        d = os.path.join(t14.WORK, "changed-cer-terms")
        os.makedirs(os.path.join(d, "preregistration"))
        fl.append_line(os.path.join(d, "preregistration", "proof.jsonl"),
                       {"blake3": "test", "proven_commit_time": "2020-01-01T00:00:00Z"})
        src = "SRC:CA-13"
        path = os.path.join(d, w.TERMS_FILE)
        for kind, digest in [("classification", "before"), ("check", "after")]:
            fl.append_line(path, {"source_id": src, "kind": kind, "text_blake3": digest, "utc": iso(now())})
        q = question(family="F3", source_id=src, region_kind="province_ge3")
        questions = os.path.join(d, "questions.json")
        with open(questions, "w") as fh:
            json.dump({"questions": [q]}, fh)
        for cmd, key in [("build", "skipped"), ("register", "results")]:
            _, result = wcli(cmd, "--ledger", d, "--questions", questions)
            self.assertEqual(result[key][0]["code"], 514)
        self.assertFalse(os.path.exists(os.path.join(d, "drafts")))
        with self.assertRaises(fl.Refused) as cm:
            w.require_analyze(src, [], fl.read_jsonl(path))
        self.assertEqual(cm.exception.code, 514)
        fl.append_line(path, {"source_id": src, "kind": "classification", "text_blake3": "after", "utc": iso(now())})
        self.assertEqual(w.eligibility(q, [], fl.read_jsonl(path))["lane"], "public")


class Models(unittest.TestCase):

    def series(self, weeks=400, seed=7):
        rnd = random.Random(seed)
        start = dt.date(2019, 1, 4)
        out = []
        for i in range(weeks):
            out.append((start + dt.timedelta(days=7 * i), Decimal(90 + 5 * ((i % 52) / 52) + rnd.randint(-3, 3))))
        return out

    def test_points_and_quantiles(self):
        s = self.series()
        anchor = s[-1][0]
        target = anchor + dt.timedelta(days=21)
        m = w.models(s, anchor, target, 7, 1)
        val = dict(s)
        self.assertEqual(Decimal(m["Persistence"]["point"]), val[anchor])
        self.assertEqual(Decimal(m["SeasonalNaive"]["point"]), val[target - dt.timedelta(days=364)])
        for k in ("Persistence", "SeasonalNaive", "Entrant"):
            v = [Decimal(x) for x in m[k]["values"]]
            self.assertEqual(len(v), 19)
            self.assertEqual(v, sorted(v), f"{k} quantiles cross")
            self.assertEqual(m[k]["horizon_weeks"], 3)

    def test_replay_uses_original_archive_after_a_refetch(self):
        c = Case()
        store = os.path.join(c.e.d, "archive")
        os.makedirs(store)
        c.preregister()
        url = "https://example.invalid/cer-runs"
        src = "SRC:CA-13"
        original = self.series()
        # Keep the synthetic observation weeks in the past on every runner's clock.
        shift = now().date() - dt.timedelta(days=28) - original[-1][0]
        series = [(day + shift, value) for day, value in original]
        csv = "Region,Week End,Percent Of Capacity\n" + "".join(
            f"Ontario,{day:%m/%d/%Y},{value}\n" for day, value in series)
        raw = csv.encode()
        digest = fl.b3(raw)
        blob = os.path.join(store, digest.split(":")[1])
        fl.write_once(blob, raw)
        loc = {"source_id": src, "url": url, "blake3": digest, "bytes": len(raw), "utc": iso(now()),
               "time_basis": "response_complete"}
        locpath = os.path.join(c.ledger, "inputs.jsonl")
        fl.append_line(locpath, loc)
        q = question(family="F3", source_id=src, input_urls=[url], cer_region="Ontario", region_kind="province_ge3",
                     baselines=["Persistence"], primary_baseline="Persistence", decimals=2,
                     target_week=(series[-1][0] + dt.timedelta(days=21)).isoformat())
        qs = os.path.join(c.ledger, "questions.json")
        fl.write_once(qs, fl.canonical({"questions": [q]}))
        args = ["--ledger", c.ledger, "--questions", qs, "--store", store]
        # Only the original capture was visible at the requested instant. Never read the later revision.
        fl.append_line(locpath, dict(loc, utc=iso(now() + dt.timedelta(days=1)), blake3="blake3:" + "8" * 64))
        build = ["build", *args, "--inputs-as-of", loc["utc"]]
        self.assertEqual(wcli(*build)[0], 0)
        self.assertEqual(wcli(*build)[0], 0)
        qdir = os.path.join(c.ledger, "drafts", q["qid"])
        basepath = os.path.join(qdir, "baseline-Persistence.json")
        entrantpath = os.path.join(qdir, "entrant.json")
        original_draft = fl.read_bytes(entrantpath)
        # A conflicting cutoff must leave the completed bundle intact.
        other_cutoff = iso(now() + dt.timedelta(hours=1))
        status, result = wcli("build", *args, "--inputs-as-of", other_cutoff)
        self.assertEqual((status, result["code"]), (8, 505))
        self.assertEqual(fl.read_bytes(entrantpath), original_draft)
        self.assertTrue(os.path.isfile(basepath))
        # An edited entrant must fail before any companion is issued.
        altered = dict(json.loads(original_draft), point="0")
        with open(entrantpath, "wb") as fh:
            fh.write(fl.canonical(altered))
        status, result = wcli("register", *args)
        self.assertEqual((status, result["code"]), (8, 505))
        self.assertEqual(fl.Ledger(c.ledger).entries(), [])
        with open(entrantpath, "wb") as fh:
            fh.write(original_draft)
        # Simulate a refetch between build and registration. No archive bytes exist for that later locator.
        fl.append_line(locpath, dict(loc, utc=iso(now() + dt.timedelta(days=2)), blake3="blake3:" + "9" * 64))
        with mock.patch.object(w, "TSAS", ("local-a", "local-b")):
            code, out = wcli("register", *args)
            self.assertEqual(code, 0, out)
            self.assertEqual(wcli("register", *args)[0], 0)
        code, out = wcli("replay", *args, "--only", q["qid"])
        self.assertEqual((code, out["replayed"], out["questions"]), (0, 2, 1))
        template_id = next(row["id"] for row in out["registrations"] if row["model"] == "Entrant")
        ledger = fl.Ledger(c.ledger)
        template = json.loads(fl.read_bytes(ledger.body_path(template_id)))
        submitted = {"schema": w.submissions.SCHEMA, "template": template_id,
                     "author": {"kind": "Entrant", "id": "replay-external"},
                     "model": "External submitted distribution", "dist": template["dist"]}
        with fl.registration_lock(ledger, exclusive=True):
            external = fl.append_registration(ledger, w.submissions.draft(submitted, template))["id"]
        code, replayed = wcli("replay", *args, "--only", q["qid"])
        self.assertEqual((code, replayed["replayed"]), (0, 2))
        self.assertEqual([r["id"] for r in replayed["external_submissions_verified"]], [external])
        archive_index = fl.read_bytes(locpath)
        with open(locpath, "w") as fh:
            fh.write(json.dumps(dict(loc, blake3="blake3:" + "7" * 64)) + "\n")
        code, out = wcli("replay", *args)
        self.assertEqual((code, out["code"]), (8, 505))
        with open(locpath, "wb") as fh:
            fh.write(archive_index)
        with open(blob, "ab") as fh:
            fh.write(b"changed")
        code, out = wcli("replay", *args)
        self.assertEqual((code, out["code"]), (8, 505))

    def test_no_lookahead(self):
        """Weeks after the anchor never change the models: they are computed from data available at the anchor."""
        s = self.series()
        anchor = s[-10][0]
        target = anchor + dt.timedelta(days=21)
        cut = [x for x in s if x[0] <= anchor]
        spiked = cut + [(d, v + 500) for d, v in s if d > anchor]
        self.assertEqual(w.models(cut, anchor, target, 7, 1), w.models(spiked, anchor, target, 7, 1))

    def test_short_history_and_off_grid_targets_refuse(self):
        s = self.series(weeks=60)
        with self.assertRaises(fl.Refused) as cm:
            w.models(s, s[-1][0], s[-1][0] + dt.timedelta(days=21), 7, 1)
        self.assertEqual(cm.exception.code, 506)
        s = self.series()
        with self.assertRaises(fl.Refused) as cm:
            w.models(s, s[-1][0], s[-1][0] + dt.timedelta(days=20), 7, 1)
        self.assertEqual(cm.exception.code, 902)

    def test_draft_is_a_valid_body_once_the_ledger_assigns_its_fields(self):
        q = question()
        d = w.draft(q, "forecast", model(), w.ENTRANT, {"kind": "SeasonalNaive", "registrations": {}},
                    "blake3:" + "1" * 64, "blake3:" + "2" * 64)
        self.assertEqual(d["dist"]["levels"], w.LEVELS)
        self.assertEqual(d["contract"]["grid"], w.LEVELS)
        self.assertEqual(d["author"], {"kind": "ModelVersion", "id": "forl-wk0-seasonal-rw:v1"})
        self.assertEqual(d["segment"]["preregistration"], "blake3:" + "1" * 64)


class ObservedScores(unittest.TestCase):
    def test_pit_atoms_and_completed_interval_coverage(self):
        levels = [Fraction(v) for v in w.LEVELS]
        values = [Fraction(v) for v in [0, 1, 1, 1, *range(2, 17)]]
        question = {"qid": "frozen-q"}
        def diagnostics(y, q=question):
            return w.calibration.diagnostics(levels, values, Fraction(y), q)

        # CDF bounds include the 5% endpoint atoms and interior tied quantiles.
        self.assertEqual(diagnostics(0)[1:], (0, levels[0], None))
        self.assertEqual(diagnostics(1)[1:], (levels[1], levels[3], None))
        self.assertEqual(diagnostics(16)[1:], (levels[-1], 1, None))
        self.assertEqual(diagnostics(Fraction(1, 2))[1:], (Fraction(3, 40),) * 3)
        self.assertEqual(diagnostics(20)[1:], (1, 1, 1))
        self.assertEqual(diagnostics(16)[0], {"50": False, "80": False, "95": True})
        q = dict(question, pit_seed="12" * 32)
        _, lo, hi, pit = diagnostics(1, q)
        self.assertTrue(lo < pit < hi)
        self.assertEqual(pit, diagnostics(1, q)[-1])
        self.assertNotEqual(pit, diagnostics(1, dict(q, qid="another-question"))[-1])
        with self.assertRaises(fl.Refused):
            diagnostics(1, dict(question, pit_seed="malformed"))

    def test_calibration_uses_one_resolved_author_fill_per_question_and_stratum(self):
        row = {"question": "a", "family": "F3", "lead": "Forecast", "unit": "percent", "horizon_weeks": 3,
               "score_version": "1", "author": w.ENTRANT, "status": "DescriptiveFirstObserved",
               "central_interval_contains": {"50": False, "80": True, "95": True}, "pit": {"decile": 8}}
        rows = [row, row, dict(row, question="b", pit={"decile": None}),
                dict(row, question="c", status="Abstained"), dict(row, lead="Nowcast")]
        first, second = w.calibration.summarize(rows)
        self.assertEqual(first["unique_author_fills"], 1)
        self.assertEqual(first["ambiguous_questions"], ["a"])
        self.assertEqual(first["central_interval_hits_by_percent"], {"50": 0, "80": 1, "95": 1})
        self.assertEqual(first["pit_histogram"]["missing_seed"], 1)
        self.assertEqual(second["lead"], "Nowcast")
        self.assertEqual(second["pit_histogram"]["deciles"][8], 1)

    def test_reused_companion_still_obeys_each_observation_cutoff(self):
        run = w.ObservedRun.__new__(w.ObservedRun)
        run.instant = fl.epoch("2026-12-01T12:00:00Z")
        run.admissions = {"companion": {"proven_commit_time": "2026-11-30T12:00:00Z",
                                       "cutoff": "2026-12-01T12:00:00Z", "counted": True}}
        cutoff = fl.epoch("2026-11-30T12:00:00Z")
        self.assertEqual(run.admission("companion", cutoff + 1), run.admissions["companion"])
        with self.assertRaises(fl.Refused) as cm:
            run.admission("companion", cutoff)
        self.assertEqual((cm.exception.code, cm.exception.kw["subcase"]), (510, "registration"))
        run.instant = cutoff - 1
        with self.assertRaises(fl.Refused) as cm:
            run.admission("companion", cutoff + 1)
        self.assertEqual((cm.exception.code, cm.exception.kw["subcase"]), (510, "registration"))

    def test_common_question_cohort_counts_skipped_strata_and_ambiguous_fills(self):
        complete, selective = ("Entrant", "complete"), ("Entrant", "selective")
        easy = ("F3", "Forecast", "Ontario", 1, "percent", "v1", "Persistence", "FirstObserved")
        hard = ("F3", "Nowcast", "Quebec", 1, "percent", "v1", "Persistence", "FirstObserved")
        offers = {(easy, "e"): {"b1": Fraction(5)}, (hard, "h"): {"b2": Fraction(3)},
                  (hard, "p"): {"b3": None}}
        good = ("DescriptiveFirstObserved", "b1", (Fraction(1), Fraction(5)))
        other = ("DescriptiveFirstObserved", "b2", (Fraction(2), Fraction(3)))
        fills = {(complete, (easy, "e")): [good], (complete, (hard, "h")): [other, other],
                 (selective, (easy, "e")): [good]}
        excluded = ("Entrant", "ineligible")
        result = w.common_question_comparisons([complete, selective, excluded], offers, fills,
                                               {(excluded, "h", "b2")})
        columns = {(row["author"]["id"], row["region"]): row for row in result}
        skipped = columns["selective", "Quebec"]
        self.assertEqual((skipped["offered_questions"], skipped["pending"], skipped["observed"],
                          skipped["author_filled"], skipped["baseline_filled"], skipped["missing"]), (2, 1, 1, 0, 1, 1))
        self.assertEqual((skipped["mean_completed_crps"], skipped["mean_entrant_minus_baseline"]), ("3", "0"))
        self.assertEqual(columns["selective", "Ontario"]["mean_entrant_minus_baseline"], "-4")
        ineligible = columns["ineligible", "Quebec"]
        self.assertEqual((ineligible["excluded_only"], ineligible["missing"], ineligible["baseline_filled"]), (1, 0, 1))
        ambiguous = columns["complete", "Quebec"]
        self.assertEqual((ambiguous["ambiguous"], ambiguous["mean_completed_crps"]), (1, None))

        # Different outcome vintages cannot become a single full-cohort average.
        official = (*easy[:-1], "PublisherArchivedCurrentWeek")
        split = w.common_question_comparisons([complete],
                    {(easy, "observed"): {"b1": Fraction(5)}, (official, "released"): {"b2": Fraction(3)}},
                    {}, set())
        self.assertEqual({row["outcome_basis"]: row["mean_completed_crps"] for row in split},
                         {"FirstObserved": "5", "PublisherArchivedCurrentWeek": "3"})

    def test_paired_versions_keep_calendar_blocks_symmetric_and_separate(self):
        key = ("F2", "Forecast", "PADD3", 1, "kbbl", "v1", "Persistence", "FirstObserved")
        left, right = ("ModelVersion", "a"), ("ModelVersion", "b")
        offers, fills, rows = {}, {}, []
        def slot(qid, week, candidate, reference, *, series="crude", stratum=key, baseline=5):
            k = (stratum, qid)
            offers[k] = {qid: Fraction(baseline) if baseline is not None else None}
            rows.append({"series": series, "question": qid, "target_week": week})
            for author, value in [(left, candidate), (right, reference)]:
                if value is not None:
                    fills[(author, k)] = [("DescriptiveFirstObserved", qid, (Fraction(value), Fraction(baseline)))]
        slot("q1", "2026-01-09", 3, 1)
        slot("q2", "2026-03-27", 4, 2)
        slot("q3", "2026-04-03", 1, 8)
        slot("q4", "2026-04-10", None, 6)
        slot("p", "2026-07-03", None, None, stratum=key[:-1] + ("Pending",), baseline=None)
        slot("other-series", "2026-04-03", 99, 1, series="diesel")
        slot("official", "2026-04-03", 6, 1, stratum=key[:-1] + ("PublisherArchivedCurrentWeek",))
        def summaries(authors):
            return {(s["series"], s["outcome_basis"]): s
                    for s in w.compare_entrants(authors, offers, fills, set(), rows)}
        results = summaries([left, right])
        cohort = results["crude", "FirstObserved"]
        matched = cohort["matched_author_fills"]
        self.assertEqual((cohort["offered_questions"], matched["scorable_questions"]), (4, 3))
        self.assertEqual(matched["mean_candidate_minus_reference"], "-1")
        first, second = matched["quarter_sensitivity"]
        self.assertEqual((first["questions"], first["mean_without_quarter"]), (2, "-7"))
        self.assertEqual((second["questions"], second["mean_without_quarter"]), (1, "2"))
        self.assertEqual(cohort["baseline_completed"]["mean_candidate_minus_reference"], "-1")
        self.assertEqual(cohort["questions"][-1]["candidate_fill"], "missing")
        self.assertEqual(results["crude", "Pending"]["pending_questions"], 1)
        self.assertIsNone(results["crude", "Pending"]["baseline_completed"]["mean_candidate_crps"])
        self.assertEqual(results["diesel", "FirstObserved"]["matched_author_fills"]["mean_candidate_minus_reference"], "98")
        self.assertEqual(results["crude", "PublisherArchivedCurrentWeek"]["offered_questions"], 1)
        self.assertEqual(summaries([right, left])["crude", "FirstObserved"]["matched_author_fills"]
                         ["mean_candidate_minus_reference"], "1")

        fills[(left, (key, "q1"))] *= 2
        tied = summaries([left, right])["crude", "FirstObserved"]
        self.assertEqual((tied["ambiguous_questions"], tied["matched_author_fills"]["scorable_questions"]), (1, 2))
        self.assertIsNone(tied["baseline_completed"]["mean_candidate_minus_reference"])

    def test_completed_crps_known_answers(self):
        def body(values):
            return {"contract": w.CONTRACT, "rule": {"name": "CRPS"},
                    "dist": {"kind": "quantiles", "levels": w.LEVELS, "values": values}}

        # Five percent at zero, five percent uniform over [0,1], ninety percent at one.
        mixture = body(["0"] + ["1"] * 18)
        self.assertEqual(w.completed_grid_crps(mixture, 1), Fraction(7, 1200))
        self.assertEqual(w.completed_grid_crps(mixture, Fraction(1, 2)), Fraction(251, 600))
        for outcome in (0, 3, 4, 7):
            self.assertEqual(w.completed_grid_crps(body(["4"] * 19), outcome), abs(outcome - 4))
        with self.assertRaises(fl.Refused):
            w.completed_grid_crps(dict(mixture, contract=dict(w.CONTRACT, tails="extrapolate")), 1)

    def test_offline_descriptive_score_binds_admissions_and_earliest_observation(self):
        c = Case()
        url = "https://www.cer-rec.gc.ca/example.csv"
        target = (now() + dt.timedelta(days=4)).date()
        q = question(family="F3", source_id="SRC:CA-13", region="Ontario", region_kind="province_ge3",
                     input_urls=[url], cer_region="Ontario", baselines=["Persistence"], primary_baseline="Persistence",
                     target_week=target.isoformat())
        q["inputs"][0].update(url=url, source_id=q["source_id"])
        qpath = os.path.join(c.ledger, "questions.json")
        raw = fl.canonical({"questions": [q]})
        fl.write_once(qpath, raw)
        c.questions_digest = fl.b3(raw)
        rid, companions = c.question_set(q)
        c.await_proven(rid)
        archive = os.path.join(c.e.d, "archive")
        args = ["score-observed", "--registration", rid, "--questions", qpath, "--ledger", c.ledger, "--store", archive]
        card = ["scorecard-observed", "--questions", qpath, "--ledger", c.ledger, "--store", archive]
        pending = wcli(*args)
        self.assertEqual((pending[0], pending[1]["status"]), (0, "PendingObservation"))
        abstain = c.register(q, "forecast", registrations=companions, dist={"kind": "abstain"})
        c.full(abstain)
        c.await_proven(abstain)
        c.register(q, "forecast", registrations=companions)
        code, waiting = wcli(*card)
        self.assertEqual(code, 0, waiting)
        self.assertEqual(waiting["by_status"], {"PendingObservation": 1, "Abstained": 1, "Excluded": 1})
        self.assertEqual(waiting["comparisons"], [])
        observed_at = now() + dt.timedelta(days=10)
        corrected_at = observed_at + dt.timedelta(days=2)

        def archive_row(value, stamp):
            payload = f"Region,Week End,Percent Of Capacity\nOntario,{target:%m/%d/%Y},{value}\n".encode()
            digest = fl.b3(payload)
            fl.write_once(os.path.join(archive, digest[7:]), payload)
            loc = {"source_id": q["source_id"], "url": url, "bytes": len(payload), "blake3": digest,
                   "utc": iso(stamp), "time_basis": "response_complete", "http_status": 200}
            fl.append_line(os.path.join(c.ledger, "inputs.jsonl"), loc)
            return loc

        archive_row(100, corrected_at)
        original = archive_row(91, observed_at)
        with mock.patch.object(fl, "now", return_value=corrected_at + dt.timedelta(days=1)):
            # The log lists the later correction first. Its value must never replace the earlier observation.
            code, out = wcli(*args)
            self.assertEqual(code, 0, out)
            self.assertEqual((out["status"], out["observed"], out["archive"]["blake3"]),
                             ("DescriptiveFirstObserved", "91", original["blake3"]))
            self.assertEqual(out["official_resolution"], "PendingFirstReleaseEvidence")
            self.assertFalse(out["qualification_asserted"])
            self.assertEqual(Decimal(out["companions"][0]["entrant_minus_baseline"]), 0)
            self.assertEqual(out["companions"][0]["registration"], companions["Persistence"])
            self.assertEqual(wcli(*args, "--as-of", iso(observed_at - dt.timedelta(seconds=1)))[1]["status"],
                             "PendingObservation")
            code, scored = wcli(*card)
            self.assertEqual(code, 0, scored)
            self.assertEqual(scored["by_status"], {"DescriptiveFirstObserved": 1, "Abstained": 1, "Excluded": 1})
            self.assertEqual(scored["registrations_considered"], 3)
            curve, = scored["descriptive_calibration"]
            self.assertEqual(curve["unique_author_fills"], 1)
            self.assertEqual(curve["central_interval_hits_by_percent"],
                             {k: int(v) for k, v in out["central_interval_contains"].items()})
            self.assertEqual(curve["pit_histogram"]["n"], 1)
            author, = scored["by_author"]
            self.assertEqual(author, {"author": w.ENTRANT, "registrations_considered": 3, "by_status": scored["by_status"]})
            summary, = scored["comparisons"]
            self.assertEqual(summary["matched_questions"], 1)
            self.assertEqual(summary["mean_crps"], out["crps"])
            self.assertEqual(summary["mean_baseline_crps"], out["companions"][0]["crps"])
            self.assertEqual((summary["lead"], summary["mean_entrant_minus_baseline"]), ("Forecast", "0"))
            self.assertEqual(summary["ambiguous_questions"], [])
            # Discovered earlier availability invalidates the committed pair even with two valid receipts.
            fl.append_line(os.path.join(c.ledger, "first_availability.jsonl"),
                           {"question": q["qid"], "first_availability_utc": q["cutoff_pinned_utc"]})
            self.assertEqual(wcli(*args)[1]["code"], 510)
            code, excluded = wcli(*card)
            self.assertEqual(code, 0, excluded)
            self.assertEqual(excluded["by_status"], {"Excluded": 3})
            self.assertEqual(excluded["comparisons"], [])
            archive_row(80, observed_at)
            self.assertEqual(wcli(*args)[1]["code"], 505)
            self.assertEqual(wcli(*card)[1]["code"], 505)


class Registrations(unittest.TestCase):
    """Ledger-level planted cases, counted exactly as the real ledger is."""

    def test_companions_must_match_question_method_and_primary(self):
        c = Case()
        q = question()
        _, ids = c.question_set(q)
        cases = [(question(), ids), (q, {"SeasonalNaive": ids["Persistence"], "Persistence": ids["SeasonalNaive"]}),
                 (q, {"SeasonalNaive": ids["SeasonalNaive"]})]
        for other, companions in cases:
            rid = c.register(other, "forecast", registrations=companions)
            c.full(rid)
            result = c.count()[1]
            self.assertFalse(c.row(result, rid)["counted"])
            self.assertTrue(any("scoring_contract_missing" in r for r in c.row(result, rid)["why"]))
            self.assertEqual(result["counted_total"], 1)

    def test_happy_path_counts_the_forecast_not_the_baselines(self):
        c = Case()
        fid, ids = c.question_set(question())
        code, out = c.count()
        self.assertEqual(out["counted_total"], 1, out)
        self.assertEqual(out["by_family_and_lead"], [{"family": "F1", "lead": "Forecast", "n": 1}])
        self.assertEqual(c.row(out, fid)["why"], [])
        for b in ids.values():
            self.assertEqual(c.row(out, b)["why"], ["a companion baseline, not an entrant forecast"])
        self.assertEqual(code, 3, "one entry does not meet >= 10 across >= 3 families")

    def test_ten_across_three_families_meets_the_target(self):
        c = Case()
        qs = [question(qid=f"F1-{i}") for i in range(4)] + [question(qid=f"F2-{i}", family="F2") for i in range(3)] + \
             [question(qid=f"F3-{i}", family="F3", source_id="SRC:CA-13", region_kind="province_ge3",
                       cutoff_source="declared", baselines=["Persistence"], primary_baseline="Persistence")
              for i in range(3)]
        for q in qs:
            ids = {k: c.register(q, "baseline", kind=k) for k in q["baselines"]}
            fid = c.register(q, "forecast", registrations=ids)
            for rid in [*ids.values(), fid]:
                c.e.stamp(rid, "local-a", "local-b")
        h = c.e.commit_push([c.ledger], "all")
        for e in fl.Ledger(c.ledger).entries():
            self.assertEqual(t14.cli(c.ledger, "index", e["id"], h)[0], 0)
            self.assertEqual(t14.cli(c.ledger, "admit", e["id"])[0], 0)
        code, out = c.count()
        self.assertEqual((code, out["counted_total"], out["families"], out["meets_target"]),
                         (0, 10, ["F1", "F2", "F3"], True))

    def test_nowcast_is_stored_and_not_counted(self):
        c = Case()
        n = now()
        q = question(horizon={"start": iso(n - dt.timedelta(days=1)), "end": iso(n + dt.timedelta(days=1))})
        fid, _ = c.question_set(q)
        self.assertEqual(c.e.env(fid)["lead"], "Nowcast")
        code, out = c.count()
        self.assertEqual(out["counted_total"], 0)
        self.assertIn("lead class Nowcast", c.row(out, fid)["why"])

    def test_single_receipt_is_weaker_and_not_counted(self):
        c = Case()
        fid, _ = c.question_set(question(), tsas=("local-a",))
        env = c.e.env(fid)
        self.assertEqual((env["timestamp_policy"], env["counted"]), ("SingleTsaPlusGit", False))
        code, out = c.count()
        self.assertEqual(out["counted_total"], 0)
        self.assertTrue(any(r.startswith("not counted") for r in c.row(out, fid)["why"]))

    def test_count_rechecks_companion_admission_against_retained_receipts(self):
        case = Case()
        _, companions = case.question_set(question(), baseline_tsas=("local-a",))
        baseline = companions["SeasonalNaive"]
        ledger = fl.Ledger(case.ledger)
        stored = case.e.env(baseline)
        self.assertFalse(stored["counted"])
        stored["counted"] = True
        with open(ledger.envelope_path(baseline), "wb") as fh:
            fh.write(fl.canonical(stored))
        code, out = case.count()
        self.assertEqual((code, out["code"], out["id"]), (8, 505, baseline))

    def test_same_root_tsas_are_not_two_independent_receipts(self):
        c = Case()
        fid, _ = c.question_set(question(), tsas=("local-a", "local-a2"))
        self.assertFalse(c.e.env(fid)["counted"])
        self.assertEqual(c.count()[1]["counted_total"], 0)

    def test_internal_family_is_outside_the_public_count(self):
        c = Case()
        with open(os.path.join(c.ledger, w.GRANT_FILE), "w") as fh:
            fh.write(json.dumps({"source_id": "SRC:EIA-15", "uses": ["Fetch", "Retain", "Analyze"]}) + "\n")
        fid, _ = c.question_set(question(family="F7", source_id="SRC:EIA-15", visibility="Internal"))
        self.assertTrue(c.e.env(fid)["counted"], "BD-014 counts the receipts; BD-015's lane excludes it")
        code, out = c.count()
        self.assertEqual(out["counted_total"], 0)
        self.assertIn("eligibility lane internal (eligible)", c.row(out, fid)["why"])

    def test_missing_companion_baseline_is_213(self):
        c = Case()
        q = question()
        fid = c.register(q, "forecast", registrations={"SeasonalNaive": "blake3:" + "9" * 64})
        c.full(fid)
        out = c.count()[1]
        self.assertIn("213 scoring_contract_missing: no registered companion baseline", c.row(out, fid)["why"])
        fid2 = c.register(question(), "forecast", registrations={})
        c.full(fid2)
        self.assertIn("213 scoring_contract_missing: no registered companion baseline",
                      c.row(c.count()[1], fid2)["why"])

    def test_uncounted_companion_baseline_excludes_the_forecast(self):
        c = Case()
        fid, _ = c.question_set(question(), baseline_tsas=("local-a",))
        out = c.count()[1]
        self.assertIn("a companion baseline is not counted (receipts or commit hash missing)", c.row(out, fid)["why"])

    def test_registration_at_or_after_release_due_refuses_510(self):
        c = Case()
        n = now()
        q = question(release_due=iso(n - dt.timedelta(seconds=1)))
        d = w.draft(q, "forecast", model(), w.ENTRANT, {"kind": "SeasonalNaive", "registrations": {}}, c.prereg,
                    "blake3:" + "2" * 64)
        p = os.path.join(c.e.d, "late.json")
        with open(p, "w") as fh:
            json.dump(d, fh)
        code, out = t14.cli(c.ledger, "register", p)
        self.assertEqual((code, out["code"], out.get("subcase")), (3, 510, "registration"))

    def test_discovered_early_release_excludes_later_entries(self):
        c = Case()
        q = question(family="F3", source_id="SRC:CA-13", region_kind="province_ge3", cutoff_source="declared",
                     baselines=["Persistence"], primary_baseline="Persistence")
        fid, _ = c.question_set(q)
        self.assertEqual(c.count()[1]["counted_total"], 1)
        early = iso(now() - dt.timedelta(minutes=5))
        code, out = wcli("first-availability", "--ledger", c.ledger, "--question", q["qid"], "--utc", early,
                         "--source-url", "https://www.cer-rec.gc.ca/open/imports-exports/crude-runs-weekly.csv")
        self.assertEqual(code, 0, out)
        late = iso(now() + dt.timedelta(days=1))
        wcli("first-availability", "--ledger", c.ledger, "--question", q["qid"], "--utc", late, "--source-url", "x")
        out = c.count()[1]
        self.assertEqual(out["counted_total"], 0, "the earlier instant binds")
        self.assertIn("510 lookahead_violation (registration): at or after the observed first availability",
                      c.row(out, fid)["why"])

    def test_edit_is_a_new_record_and_the_original_stays(self):
        c = Case()
        fid, ids = c.question_set(question())
        L = fl.Ledger(c.ledger)
        before = fl.read_bytes(L.body_path(fid))
        tokens = {f: fl.read_bytes(os.path.join(L.receipt_dir(fid), f)) for f in os.listdir(L.receipt_dir(fid))}
        q = json.loads(before)["segment"]
        fix = c.register(question(qid=q["question"]), "forecast", registrations=ids, replaces=fid)
        self.assertNotEqual(fix, fid)
        self.assertEqual(fl.read_bytes(L.body_path(fid)), before)
        self.assertEqual({f: fl.read_bytes(os.path.join(L.receipt_dir(fid), f)) for f in os.listdir(L.receipt_dir(fid))},
                         tokens)
        self.assertEqual(json.loads(fl.read_bytes(L.body_path(fix)))["replaces"], fid)
        c.full(fix)
        self.assertEqual(t14.cli(c.ledger, "check")[0], 0)

    def test_chain_deletion_is_detected(self):
        c = Case()
        c.question_set(question())
        self.assertEqual(t14.cli(c.ledger, "check")[0], 0)
        cp = c.e.copy()
        p = os.path.join(cp.ledger, "ledger.jsonl")
        with open(p, encoding="utf-8") as fh:
            lines = fh.readlines()
        with open(p, "w", encoding="utf-8") as fh:
            fh.writelines(lines[:1] + lines[2:])
        code, out = t14.cli(cp.ledger, "check")
        self.assertEqual(code, 8)
        self.assertTrue(any(x.get("link") == "chain_prev" for x in out["problems"]), out["problems"])


class Preregistration(unittest.TestCase):

    def test_prereg_first_then_forecasts(self):
        c = Case()
        code, out = wcli("prereg", "--ledger", c.ledger, "--tsas", "local-a", "local-b")
        self.assertEqual(code, 0, out)
        doc = json.loads(fl.read_bytes(os.path.join(c.ledger, "preregistration", "preregistration.json")))
        self.assertEqual([f["family"] for f in doc["families"]], ["F1", "F2", "F3", "F4", "F5", "F6"])
        prim = {f["family"]: f["primary_baseline"]["Forecast"] for f in doc["families"]}
        self.assertEqual(prim, {"F1": "SeasonalNaive", "F2": "SeasonalNaive", "F3": "Persistence",
                                "F4": "Persistence", "F5": "Climatology", "F6": "SeasonalNaive"})
        self.assertEqual(doc["lead_classes"], ["Forecast", "Nowcast"])
        code, out = wcli("prereg", "--ledger", c.ledger, "--tsas", "local-a", "local-b")
        self.assertEqual((code, out["code"]), (2, 902), "the pre-registration is write-once")
        later = fl.now() + dt.timedelta(seconds=5)
        with t14.Clock(later):
            c.question_set(question())
        code, out = wcli("verify-prereg", "--ledger", c.ledger)
        self.assertEqual(code, 0, out)
        self.assertLess(fl.epoch(out["proven_commit_time"]), fl.epoch(out["first_recorded"]))

    def test_weak_or_shared_root_cannot_freeze_a_preregistration(self):
        c = Case()
        for tsas in [[], ["local-a"], ["local-a", "local-a"], ["local-a", "local-a2"]]:
            code, out = wcli("prereg", "--ledger", c.ledger, "--tsas", *tsas)
            self.assertEqual((code, out["code"]), (5, 506))
            self.assertFalse(os.path.exists(w.PreregLedger(c.ledger).body_path("x")))
        self.assertEqual(wcli("prereg", "--ledger", c.ledger, "--tsas", "local-a", "local-b")[0], 0)

    def test_verified_legacy_proof_and_interrupted_freeze(self):
        c = Case()
        code, proof = wcli("prereg", "--ledger", c.ledger, "--tsas", "local-a", "local-b")
        self.assertEqual(code, 0, proof)
        L = w.PreregLedger(c.ledger)
        path = L.p("preregistration", "proof.jsonl")
        os.unlink(path)  # interrupted after both immutable token responses, before the proof write
        self.assertEqual(wcli("prereg", "--ledger", c.ledger, "--tsas", "local-a", "local-b"), (0, proof))
        legacy = {k: v for k, v in proof.items() if k != "schema"}
        legacy["receipts"] = [{k: r[k] for k in ("tsa", "gen_time", "tsr_blake3")} for r in proof["receipts"]]
        with open(path, "wb") as fh:
            fh.write(fl.canonical(legacy) + b"\n")
        self.assertEqual(w.prereg_proven(c.ledger), proof)

    def test_signed_accuracy_and_proof_fields_are_bound_before_registration(self):
        c = Case(tsas=("local-a", "local-c"))
        code, proof = wcli("prereg", "--ledger", c.ledger, "--tsas", "local-a", "local-c")
        self.assertEqual(code, 0, proof)
        token = proof["receipts"][1]
        self.assertEqual((token["accuracy_source"], token["accuracy_used_s"]), ("token", "60"))
        self.assertEqual(fl.epoch(proof["proven_commit_time"]), fl.epoch(token["gen_time"]) + 60)
        ledger = w.PreregLedger(c.ledger)
        fl.write_once(ledger.p("questions.json"), fl.canonical({"questions": [question()]}))
        path = ledger.p("preregistration", "proof.jsonl")
        for field, value in [("proven_commit_time", "2020-01-01T00:00:00Z"),
                             ("tsr_blake3", "blake3:" + "0" * 64), ("operator", "other")]:
            changed = json.loads(fl.canonical(proof))
            (changed if field == "proven_commit_time" else changed["receipts"][1])[field] = value
            with open(path, "wb") as fh:
                fh.write(fl.canonical(changed) + b"\n")
            code, out = wcli("register", "--ledger", c.ledger, "--questions", ledger.p("questions.json"))
            self.assertEqual((code, out["code"]), (8, 505))
            self.assertFalse(ledger.entries())

    def test_forecast_before_the_preregistration_refuses(self):
        c = Case()
        c.register(question(), "baseline", kind="SeasonalNaive")
        code, out = wcli("prereg", "--ledger", c.ledger, "--tsas", "local-a", "local-b")
        self.assertEqual((code, out["code"], out["subcase"]), (3, 510, "registration"))

    def test_forecast_recorded_inside_the_receipt_window_fails_verification(self):
        c = Case()
        self.assertEqual(wcli("prereg", "--ledger", c.ledger, "--tsas", "local-a", "local-b")[0], 0)
        pr = w.prereg_proven(c.ledger)
        inside = dt.datetime.fromtimestamp(float(fl.epoch(pr["proven_commit_time"])) - 1, dt.timezone.utc)
        with t14.Clock(inside):  # recorded one second before the pre-registration's latest possible issuance
            c.register(question(), "baseline", kind="SeasonalNaive")
        code, out = wcli("verify-prereg", "--ledger", c.ledger)
        self.assertEqual((code, out["code"]), (3, 510))

    def test_altered_preregistration_is_505(self):
        c = Case()
        self.assertEqual(wcli("prereg", "--ledger", c.ledger, "--tsas", "local-a", "local-b")[0], 0)
        cp = c.e.copy()
        p = os.path.join(cp.ledger, "preregistration", "preregistration.json")
        data = fl.read_bytes(p).replace(b"Nowcast", b"NowCast")
        with open(p, "wb") as fh:
            fh.write(data)
        code, out = wcli("verify-prereg", "--ledger", cp.ledger)
        self.assertEqual((code, out["code"]), (8, 505))


def git(*args):
    return subprocess.run(["git", "-C", ROOT, *args], capture_output=True)


class CleanCheckout(unittest.TestCase):
    """The public ledger verifies from what is committed, not from files only this machine holds.

    Regression: a blanket `*.pem` ignore rule kept the TSA trust anchors and receipt chains out of git, so the receipts
    verified here and nowhere else (found by BD-022's pre-lint re-verification, which runs each check in a `git archive`
    tree)."""

    def setUp(self):
        if git("rev-parse", "--git-dir").returncode:
            self.skipTest("not a git checkout: nothing committed to check")

    def test_tracked_pem_files_hold_only_certificates(self):
        pems = [p for p in git("ls-files", "-z", "*.pem").stdout.decode().split("\0") if p]
        self.assertIn("forecasts/wk0/tsa/digicert/anchor.pem", pems)
        self.assertIn("forecasts/wk0/tsa/freetsa/anchor.pem", pems)
        for p in pems:
            kinds = {ln for ln in fl.read_bytes(os.path.join(ROOT, p)).decode().splitlines() if ln.startswith("-----BEGIN")}
            self.assertEqual(kinds, {"-----BEGIN CERTIFICATE-----"}, p)

    def test_public_ledger_verifies_from_a_clean_checkout(self):
        tree = os.path.join(t14.WORK, "clean-checkout")
        os.makedirs(tree)
        archive = git("archive", "HEAD")
        self.assertEqual(archive.returncode, 0, archive.stderr)
        subprocess.run(["tar", "-x", "-C", tree], input=archive.stdout, check=True)
        env = dict(os.environ, GIT_DIR=os.path.join(ROOT, ".git"), GIT_WORK_TREE=tree)
        report = os.path.join(tree, "check.json")
        run = subprocess.run([sys.executable, "scripts/forecast/forl_forecast.py", "--ledger", "forecasts/wk0", *BUDGET,
                              "check", "--output", report], cwd=tree, env=env, capture_output=True)
        self.assertTrue(os.path.exists(report), run.stderr.decode()[-2000:])
        with open(report, encoding="utf-8") as fh:
            out = json.load(fh)
        self.assertEqual((run.returncode, out["problems"][:3]), (0, []), run.stderr.decode()[-2000:])
        self.assertGreaterEqual(len(out["registrations"]), 39)


if __name__ == "__main__":
    unittest.main(verbosity=2)
