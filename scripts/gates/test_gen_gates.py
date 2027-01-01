#!/usr/bin/env python3
"""Tests for scripts/gates/gen_gates.py (BD-086, partial): the gate register transcribed from the real plan, with
planted defects that must each be refused and named. Real subprocess, real plan bytes, real `b3sum`; nothing mocked.

Run: python3 scripts/gates/test_gen_gates.py   (work under tests/.work/gates/, kept for inspection)
"""
import json
import os
import re
import shutil
import subprocess
import sys
import time
import tomllib
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
TOOL = os.path.join(ROOT, "scripts", "gates", "gen_gates.py")
PLAN = os.path.join(ROOT, "planning", "plan_parts")
WORK = os.path.join(ROOT, "tests", ".work", "gates", time.strftime("run-%Y%m%dT%H%M%S") + f"-{os.getpid()}")
# Pinned vector: the BLAKE3 of the four bytes "forl" (Digest32::of_content in forl-types; `printf forl | b3sum`).
PINNED_TEXT, PINNED_DIGEST = "forl", "b5246870cbb1ae43c934c21f3b5faacbe6d4f33ae2cfcd3680d741ac2fed4823"


def b3(data):
    return subprocess.run(["b3sum", "--no-names", "-"], input=data, capture_output=True, check=True).stdout.decode().strip()


def digest(text):
    return b3(text.encode())


def run(*args):
    p = subprocess.run([sys.executable, "-I", TOOL, *args], capture_output=True, text=True, cwd=ROOT)
    return p.returncode, p.stdout, p.stderr


def plan_copy(name, edit_register=None, edit_index=None):
    """A copy of the two plan files under WORK/<name>/plan, edited by the given functions of their text."""
    d = os.path.join(WORK, name, "plan")
    os.makedirs(d)
    for f, edit in (("13_partX.md", edit_register), ("14_partXI.md", edit_index)):
        with open(os.path.join(PLAN, f), encoding="utf-8") as fh:
            text = fh.read()
        if edit:
            new = edit(text)
            assert new != text, f"the planted edit to {f} changed nothing"
            text = new
        with open(os.path.join(d, f), "w", encoding="utf-8") as fh:
            fh.write(text)
    return d


def generate(name, plan=PLAN):
    out = os.path.join(WORK, name, "gates.toml")
    os.makedirs(os.path.dirname(out), exist_ok=True)
    rc, so, se = run("--plan", plan, "--output", out)
    return rc, out, so, se


def read_text(path):
    with open(path, encoding="utf-8") as fh:
        return fh.read()


def plan_row(prefix):
    return next(ln for ln in read_text(os.path.join(PLAN, "13_partX.md")).split("\n") if ln.startswith(prefix))


def load(path):
    with open(path, "rb") as fh:
        return tomllib.load(fh)


def check_gates_register():
    """The plan's own checker's register (planning/plan_parts/check_gates.py, its parsing half)."""
    src = read_text(os.path.join(PLAN, "check_gates.py")).split("# 3. Checks.")[0]
    ns = {"__file__": os.path.join(PLAN, "check_gates.py")}
    old = sys.argv, os.getcwd()
    try:
        sys.argv = ["check_gates.py", "13_partX.md", "14_partXI.md"]
        os.chdir(PLAN)
        exec(compile(src, "check_gates.py", "exec"), ns)
    finally:
        sys.argv = old[0]
        os.chdir(old[1])
    return ns["reg"], ns["idx"]


class Honest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rc, cls.out, cls.so, cls.se = generate("honest")
        cls.doc = load(cls.out) if cls.rc == 0 else {}
        cls.rows = {r["id"]: r for r in cls.doc.get("gate", [])}

    def test_the_real_plan_transcribes(self):
        self.assertEqual(self.rc, 0, self.se)
        self.assertEqual(self.doc["schema_version"], 1)
        self.assertEqual(self.doc["gate_count"], len(self.doc["gate"]))
        self.assertEqual(len(self.rows), len(self.doc["gate"]), "one row per gate id")

    def test_every_register_gate_and_index_key_has_one_row(self):
        reg, idx = check_gates_register()
        register_rows = {k for k, r in self.rows.items() if r["section"] != "index"}
        self.assertEqual(register_rows, set(reg), "the same gate ids as the plan's own checker")
        aliases = {a: k for k, r in self.rows.items() for a in r.get("aliases", [])}
        for key in idx:
            self.assertTrue(key in self.rows or key in aliases, f"index key {key} has no row")

    def test_phases_follow_the_register_not_text_inside_a_predicate(self):
        reg, _ = check_gates_register()
        differ = {k for k in reg if {"M2′": "M2-PUBLIC"}.get(reg[k], reg[k]) != self.rows[k]["phase"]}
        # check_gates.py reads §66.4 rows (no phase column) from phases named inside their predicates; §66.4's
        # heading registers M1, and the §70.17 index delivers each of these four at M1
        self.assertEqual(differ, {"G-GYM-01", "G-M1-ANCHOR-LIFT", "G-M1-GYM-POWER", "G-SP-05"})
        for k in differ:
            self.assertEqual(self.rows[k]["section"], "66.4")
            self.assertEqual(self.rows[k]["phase"], "M1")
        self.assertEqual(self.rows["G-XT-08"]["phase"], "M4")         # "M4 (W2 slice M3)"
        self.assertEqual(self.rows["G-WS-01"]["phase"], "WK0")        # "commit 1"
        self.assertEqual(self.rows["G-VV-RGV-01"]["phase"], "M1")     # "M1–M2′"

    def test_every_digest_recomputes_independently(self):
        with_text = [r for r in self.rows.values() if "predicate_text" in r]
        self.assertGreater(len(with_text), 230)
        for r in with_text:
            self.assertRegex(r["predicate_digest"], r"^[0-9a-f]{64}$")
            self.assertEqual(r["predicate_digest"], digest(r["predicate_text"]), r["id"])
        self.assertEqual(len({r["predicate_digest"] for r in with_text}),
                         len({r["predicate_text"] for r in with_text}), "distinct texts, distinct digests")

    def test_the_pinned_vector(self):
        # the generator's own encoding must give the literal for a plan whose G-WS-01 predicate is exactly "forl"
        self.assertEqual(digest(PINNED_TEXT), PINNED_DIGEST)
        plan = plan_copy("pinned", edit_register=lambda t: re.sub(
            r"(\| G-WS-01 \| §60\.5 \| commit 1 \| I \| )[^|]*(\|)", r"\1forl \2", t, count=1))
        rc, out, _, se = generate("pinned-out", plan)
        self.assertEqual(rc, 0, se)
        row = next(r for r in load(out)["gate"] if r["id"] == "G-WS-01")
        self.assertEqual((row["predicate_text"], row["predicate_digest"]), (PINNED_TEXT, PINNED_DIGEST))

    def test_the_canonical_text_keeps_the_plan_characters(self):
        rg1 = self.rows["G-VV-RG1-01"]["predicate_text"]
        self.assertIn("|p_obs − p_th| ≤ 0.2", rg1, "\\| is unescaped; the minus sign and ≤ are kept")
        snap = self.rows["G-DATA-SNAP-00"]["predicate_text"]
        self.assertTrue(snap.startswith("§49.7, two arms: (00a, capture"), snap[:60])
        self.assertNotIn("  ", snap)
        self.assertIn("`", snap, "markdown is kept, never reworded")

    def test_kinds(self):
        for r in self.rows.values():
            if r["section"] == "index":
                self.assertNotIn("kind", r)
                continue
            self.assertIn(r["kind"], "PKRFIADX", r["id"])
            if r["kind"] in "PKRF":
                self.assertEqual(r["claim_kind"], {"P": "Parity", "K": "KnownAnswers",
                                                   "R": "ReconciliationPlausibility", "F": "Performance"}[r["kind"]])
            else:
                self.assertNotIn("claim_kind", r, f"{r['id']}: a control gate names no claim kind (§64.2)")
        self.assertEqual(self.rows["G-VV-RGR-05"]["kind"], "I")
        self.assertEqual(self.rows["G-VV-RG2-04"]["kind"], "R")           # RG2 (FA)
        self.assertEqual(self.rows["G-VV-RG2-06"]["kind"], "K")           # §66.5's explicit Kind outranks the tier map
        self.assertIn("§66.5", self.rows["G-VV-RG2-06"]["cross_reference"])
        self.assertEqual(self.rows["G-DATA-SNAP-00"]["kind"], "D")
        self.assertEqual(self.rows["G-WS-01"]["kind"], "I")

    def test_arms_are_the_index_arms_plus_the_prose_arm(self):
        snap = self.rows["G-DATA-SNAP-00"]
        self.assertEqual([(a["arm"], a["producers"]) for a in snap["arms"]], [("00a", ["BD-013"]), ("00b", ["BD-038"])])
        self.assertEqual([a["arm"] for a in self.rows["G-RT-01"]["arms"]], ["M0", "M1"])
        self.assertNotIn("arms", self.rows["G-WS-01"])
        self.assertEqual(self.rows["G-WS-01"]["index"], [{"phase": "WK0", "producers": ["BD-024"],
                                                          "disposition": "Pass"}])
        index_text = read_text(os.path.join(PLAN, "14_partXI.md"))
        registered = {(g, a["arm"]) for g, r in self.rows.items() for a in r.get("arms", [])}
        in_index = set(re.findall(r"\b((?:G|PD)-[A-Z0-9-]+[a-z]?):([A-Za-z0-9-]+)\b",
                                  index_text.split("| First delivery or rerun |")[1].split("\n\n")[0]))
        # §70.7 registers G-GYM-01:M2 in prose ("so the generated index does not list it"); it alone carries a source
        self.assertEqual(registered - in_index, {("G-GYM-01", "M2")})
        self.assertEqual(in_index - registered, set())
        prose = [(g, a["arm"]) for g, r in self.rows.items() for a in r.get("arms", []) if "source" in a]
        self.assertEqual(prose, [("G-GYM-01", "M2")])
        gym = self.rows["G-GYM-01"]["arms"][0]
        self.assertEqual((gym["phase"], gym["producers"], gym["disposition"]), ("M2", ["BD-344.1"], "Pass"))
        self.assertIn("§70.7", gym["source"])

    def test_cited_only_rows_carry_no_predicate(self):
        cited = {k for k, r in self.rows.items() if r.get("cited_only")}
        self.assertIn("G-DISC", cited)
        self.assertTrue({"PD-01", "PD-08", "INV-RT-03", "FIRST-CONTRAST", "W-4"} <= cited)
        for k in cited:
            self.assertNotIn("predicate_digest", self.rows[k])
            self.assertNotIn("predicate_text", self.rows[k])

    def test_summary_rows_name_their_home(self):
        for r in self.rows.values():
            if r.get("predicate_authority") == "summary":
                self.assertEqual(r["section"], "66.9")
                self.assertTrue(r["predicate_home"].startswith("§"), r["id"])

    def test_aliases_splits_and_unlisted_rows(self):
        self.assertIn("GATE-Q001", self.rows["G-Q001"]["aliases"])
        self.assertEqual(sorted(self.rows["G-SG-01"]["aliases"]), ["G-GYM-09", "G-ROBOT-01"])
        self.assertEqual(self.rows["G-SUB-RESOLVE"]["aliases"], ["G-RESOLVE"])
        splits = {s["from"]: s["into"] for s in self.doc["split"]}
        self.assertEqual(splits["G-SP-03"], ["G-SP-03a", "G-SP-03b"])
        self.assertEqual(splits["G-SUB-FA"], ["G-SUB-FA", "G-SUB-FA-RECON", "G-SUB-FA-PERF"])
        self.assertEqual([r["from"] for r in self.doc["retired"]], ["G-PHASE-LOCK-Mk"])
        self.assertIn("C0 cross-ISA replay", [x["cell"] for x in self.doc["id_less_row"]])

    def test_each_statistical_row_states_its_chances_or_leaves_them_to_the_study(self):
        marked = {k: r["oc"] for k, r in self.rows.items() if r.get("statistical")}
        self.assertEqual({k for k, r in self.rows.items() if "oc" in r}, set(marked))
        study = {k for k, oc in marked.items() if oc == {"study_decl": True}}
        self.assertEqual((len(marked), len(study)), (40, 29))
        self.assertTrue({"G-M1-REVEALED-SLATE", "G-GYM-04", "G-MKT-02", "G-RET-05"} <= study)
        self.assertEqual(marked["G-RET-06"], {"trials": 1000, "at_least": 0, "at_most": 38, "p_good": 0.025, "pass_at_good": 0.9949,
                                              "p_bad": 0.05, "pass_at_bad": 0.0433})

    def test_the_xtask_reader_finds_g_ws_01(self):
        # xtask's registered_predicate_digest: exactly one row with that `id`, in any array of tables, 64 hex
        hits = [t for v in self.doc.values() if isinstance(v, list) for t in v if t.get("id") == "G-WS-01"]
        self.assertEqual(len(hits), 1)
        self.assertRegex(hits[0]["predicate_digest"], r"^[0-9a-f]{64}$")

    def test_rerun_is_byte_identical_and_check_passes(self):
        rc, again, _, se = generate("honest-rerun")
        self.assertEqual(rc, 0, se)
        self.assertEqual(read_text(self.out), read_text(again))
        rc, so, se = run("--check", "--output", self.out)
        self.assertEqual(rc, 0, so + se)
        self.assertEqual(json.loads(so)["check"], "equal")

    def test_the_committed_register_matches_the_plan(self):
        committed = os.path.join(ROOT, "registries", "gates.toml")
        if not os.path.exists(committed):
            self.skipTest("registries/gates.toml is not written yet")
        rc, so, se = run("--check")
        self.assertEqual(rc, 0, so + se)


class Planted(unittest.TestCase):
    def test_a_changed_predicate_is_drift_naming_only_that_gate(self):
        _, honest, _, _ = generate("drift-base")
        plan = plan_copy("drift", edit_register=lambda t: t.replace(
            "| G-WS-01 | §60.5 | commit 1 | I | Workspace lints:", "| G-WS-01 | §60.5 | commit 1 | I | Workspace lint:"))
        rc, so, se = run("--check", "--plan", plan, "--output", honest)
        self.assertEqual(rc, 8, so + se)
        head = json.loads(so.split("\n")[0])
        self.assertEqual((head["code"], head["name"]), (505, "digest_mismatch"))
        named = [ln for ln in so.split("\n")[1:] if ln.strip()]
        self.assertIn('  differs: id = "G-WS-01"', named)
        self.assertIn("  differs: header", named, "the plan's digest moved too")
        self.assertEqual(len(named), 2, named)

    def test_a_whitespace_only_change_keeps_every_digest(self):
        _, honest, _, _ = generate("ws-base")
        plan = plan_copy("ws", edit_register=lambda t: t.replace(
            "| G-WS-01 | §60.5 | commit 1 | I | Workspace lints: every",
            "| G-WS-01 | §60.5 | commit 1 | I |   Workspace   lints:  every"))
        rc, out, _, se = generate("ws-out", plan)
        self.assertEqual(rc, 0, se)
        a, b = load(honest), load(out)
        self.assertEqual([r.get("predicate_digest") for r in a["gate"]], [r.get("predicate_digest") for r in b["gate"]])
        self.assertNotEqual(a["source_register_blake3"], b["source_register_blake3"])

    def test_a_hand_edited_digest_is_drift(self):
        _, path, _, _ = generate("hand-edit")
        text = read_text(path)
        row = load(path)["gate"]
        snap = next(r for r in row if r["id"] == "G-DATA-SNAP-00")
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(text.replace(snap["predicate_digest"], "0" * 64))
        rc, so, se = run("--check", "--output", path)
        self.assertEqual(rc, 8, so + se)
        self.assertIn('  differs: id = "G-DATA-SNAP-00"', so)

    def test_a_deleted_row_is_named(self):
        _, path, _, _ = generate("deleted")
        text = read_text(path)
        start = text.index('[[gate]]\nid = "G-WS-01"')
        end = text.index("[[", start + 3)
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(text[:start] + text[end:])
        rc, so, se = run("--check", "--output", path)
        self.assertEqual(rc, 8, so + se)
        self.assertIn('  differs: id = "G-WS-01" (absent from the committed file)', so)

    def test_a_gate_in_two_register_rows(self):
        row = plan_row("| G-M0-CROSSWALK |")
        plan = plan_copy("dup", edit_register=lambda t: t.replace(
            "| G-ACC-01 | M3 |", row.replace("| M0 |", "| M3 |", 1) + "\n| G-ACC-01 | M3 |", 1))
        rc, out, so, se = generate("dup-out", plan)
        self.assertEqual(rc, 5, so + se)
        err = json.loads(se)
        self.assertEqual((err["code"], err["name"]), (902, "registry_load_rejected"))
        self.assertIn("G-M0-CROSSWALK has two register rows (§66.3", err["message"])
        self.assertIn("§66.6", err["message"])
        self.assertFalse(os.path.exists(out), "nothing is written on a refusal")

    def test_an_index_key_with_no_row(self):
        plan = plan_copy("ghost", edit_index=lambda t: t.replace(
            "| WK0 | G-WS-01 | BD-024 | Pass |", "| WK0 | G-WS-01 | BD-024 | Pass |\n| M0 | G-NOPE-01 | BD-999 | Pass |"))
        rc, _, so, se = generate("ghost-out", plan)
        self.assertEqual(rc, 5, so + se)
        self.assertIn("index key G-NOPE-01 has no register row or alias", json.loads(se)["message"])

    def test_a_rule_that_changed_and_a_new_statistical_gate(self):
        # the plan's rule and the transcribed one must agree
        plan = plan_copy("oc-moved", edit_register=lambda t: t.replace("accepts ≤ 38 alarms", "accepts ≤ 39 alarms"))
        rc, _, so, se = generate("oc-moved-out", plan)
        self.assertEqual(rc, 5, so + se)
        self.assertIn("G-RET-06: '≤ 38 alarms' is no longer in its predicate", json.loads(se)["message"])
        # a predicate that begins to speak of chances has to be put into one of the lists
        plan = plan_copy("oc-new", edit_register=lambda t: t.replace(
            "| G-WS-01 | §60.5 | commit 1 | I | Workspace lints:", "| G-WS-01 | §60.5 | commit 1 | I | A sign test over workspace lints:"))
        rc, _, so, se = generate("oc-new-out", plan)
        self.assertEqual(rc, 5, so + se)
        self.assertIn("G-WS-01: its predicate speaks of statistics", json.loads(se)["message"])

    def test_an_unknown_kind_letter(self):
        plan = plan_copy("kind", edit_register=lambda t: t.replace("| G-M0-CROSSWALK | M0 | K |",
                                                                   "| G-M0-CROSSWALK | M0 | Q |"))
        rc, _, so, se = generate("kind-out", plan)
        self.assertEqual(rc, 5, so + se)
        self.assertIn("kind 'Q' is not one of", json.loads(se)["message"])

    def test_an_empty_predicate(self):
        row = plan_row("| G-M0-CROSSWALK |")
        cells = row.split(" | ")
        emptied = " | ".join(cells[:3] + [""] + cells[4:])
        plan = plan_copy("empty", edit_register=lambda t: t.replace(row, emptied))
        rc, _, so, se = generate("empty-out", plan)
        self.assertEqual(rc, 5, so + se)
        self.assertIn("empty predicate cell", json.loads(se)["message"])

    def test_an_arm_listed_twice(self):
        plan = plan_copy("arm2", edit_index=lambda t: t.replace(
            "| WK0 | G-DATA-SNAP-00:00b | BD-038 | Pass |",
            "| WK0 | G-DATA-SNAP-00:00b | BD-038 | Pass |\n| WK0 | G-DATA-SNAP-00:00b | BD-013 | Pass |"))
        rc, _, so, se = generate("arm2-out", plan)
        self.assertEqual(rc, 5, so + se)
        self.assertIn("arm G-DATA-SNAP-00:00b listed twice", json.loads(se)["message"])

    def test_a_prose_arm_gone_from_the_plan(self):
        plan = plan_copy("prose-gone", edit_index=lambda t: t.replace(
            "Its producer is BD-344.1, a child of BD-344 held in", "Its producer is BD-344.2, a child of BD-344 held in"))
        rc, out, so, se = generate("prose-gone-out", plan)
        self.assertEqual(rc, 5, so + se)
        self.assertIn("the prose arm G-GYM-01:M2 is no longer in the plan", json.loads(se)["message"])
        self.assertFalse(os.path.exists(out), "nothing is written on a refusal")

    def test_a_prose_arm_the_table_also_lists(self):
        plan = plan_copy("prose-twice", edit_index=lambda t: t.replace(
            "| WK0 | G-WS-01 | BD-024 | Pass |", "| WK0 | G-WS-01 | BD-024 | Pass |\n| M2 | G-GYM-01:M2 | BD-344.1 | Pass |"))
        rc, _, so, se = generate("prose-twice-out", plan)
        self.assertEqual(rc, 5, so + se)
        self.assertIn("is in the index table and in PROSE_ARMS", json.loads(se)["message"])

    def test_a_missing_plan_file(self):
        d = os.path.join(WORK, "missing", "plan")
        os.makedirs(d)
        shutil.copy(os.path.join(PLAN, "13_partX.md"), d)
        rc, _, so, se = generate("missing-out", d)
        self.assertEqual(rc, 5, so + se)
        self.assertEqual(json.loads(se)["code"], 506)

    def test_check_without_a_committed_file(self):
        rc, so, se = run("--check", "--output", os.path.join(WORK, "nowhere", "gates.toml"))
        self.assertEqual(rc, 5, so + se)


if __name__ == "__main__":
    os.makedirs(WORK, exist_ok=True)
    unittest.main(verbosity=2)
