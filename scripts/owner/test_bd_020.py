#!/usr/bin/env python3
"""BD-020 tests: the registry-lock draft and attribution check (§72.2 rule 3), standalone at WK0.

Every case runs the real check on real files: the committed drafts, registries/premise_attribution.toml,
registries/owner_rulings.toml (BD-001) and the fixtures under tests/fixtures/bd_020/. Case directories are copies
written under tests/.work/. Nothing is mocked and nothing is deleted. BD-032 later carries the compiled lint under
`cargo test -p forl-registry --test bd_032`.

Run: python3 scripts/owner/test_bd_020.py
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

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import lock_drafts as ld  # noqa: E402

ROOT = ld.REPO
DRAFTS = os.path.join(ROOT, "docs", "adr", "drafts")
RECORDS = os.path.join(ROOT, "registries", "premise_attribution.toml")
OWNER = os.path.join(ROOT, "registries", "owner_rulings.toml")
BEADS = os.path.join(ROOT, "planning", "beads_conversion", "bd_map.json")
PLAN = os.path.join(ROOT, "COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md")
FIX = os.path.join(ROOT, "tests", "fixtures", "bd_020")
WORK = os.path.join(ROOT, "tests", ".work", f"bd020-{time.strftime('%Y%m%dT%H%M%S')}-{os.getpid()}")
SCRIPT = os.path.join(HERE, "lock_drafts.py")
_n = [0]


def workdir(name):
    _n[0] += 1
    d = os.path.join(WORK, f"{_n[0]:02d}-{name}")
    os.makedirs(d)
    return d


def drafts_with(planted=None, drop=None):
    """A copy of the seven committed drafts; `planted` replaces DRAFT-foil-ids.md, `drop` omits a draft."""
    d = workdir(f"drafts-{planted or drop or 'honest'}")
    for f in sorted(os.listdir(DRAFTS)):
        if f == drop:
            continue
        src = os.path.join(FIX, "drafts_planted", planted) if planted and f == "DRAFT-foil-ids.md" else os.path.join(DRAFTS, f)
        shutil.copyfile(src, os.path.join(d, f))
    return d


def drafts(dir_=DRAFTS, owner=OWNER):
    res = ld.Result()
    summary = ld.check_drafts(dir_, BEADS, owner, res)
    return res.json(), summary


def attribution(records, root=ROOT, owner=None):
    res = ld.Result()
    owner = owner or os.path.join(root, "registries", "owner_rulings.toml")
    info = ld.check_attribution(records, owner, root, res)
    return res.json(), info


def rules(out):
    return {(r["subject"], r["rule"]) for r in out["rejections"]}


class Drafts(unittest.TestCase):
    def test_honest_seven_drafts_pass(self):
        out, summary = drafts()
        self.assertEqual(out["exit"], 0, out)
        self.assertEqual(sorted(s["topic"] for s in summary), sorted(ld.TOPICS))
        for s in summary:
            self.assertIn(s["ratifier"]["role"], ("owner", "lead"))
            self.assertTrue(s["ratifier"]["ruling_id"])
            self.assertTrue(s["unblocks"])
            self.assertRegex(s["digest"], r"^[0-9a-f]{64}$")

    def test_each_draft_is_unnumbered_lead_default_and_unfrozen(self):
        for f in sorted(os.listdir(DRAFTS)):
            d, body = ld.load_draft(os.path.join(DRAFTS, f))
            self.assertEqual(d["number"], "unassigned", f)
            self.assertEqual(d["status"], "Draft", f)
            self.assertEqual(d["attribution"], "lead_default", f)
            self.assertNotIn("freeze", d, f)
            self.assertIn("freezes nothing", body, f)

    def test_ratifier_routes_match_the_bead(self):
        want = {"prefix": ("owner", "OPEN-OWN-02", ["BD-248", "BD-053"]),
                "refusal_registry": ("lead", "OPEN-R1-04", ["BD-031", "BD-059"]),
                "time_triad": ("lead", "ADR-024", ["BD-030", "BD-060", "BD-291"]),
                "component_ref": ("owner", "OPEN-OWN-18", ["BD-029", "BD-054"]),
                "stream_state": ("owner", "OPEN-OWN-18", ["BD-054", "BD-282"]),
                "world_index": ("lead", "FE-05", ["BD-140", "BD-141"]),
                "foil_ids": ("lead", "ADR-025", ["BD-167"])}
        _, summary = drafts()
        got = {s["topic"]: (s["ratifier"]["role"], s["ratifier"]["ruling_id"], s["unblocks"]) for s in summary}
        self.assertEqual(got, want)

    def test_time_triad_draft_names_the_three_types_and_the_triad(self):
        _, body = ld.load_draft(os.path.join(DRAFTS, "DRAFT-time-triad.md"))
        for t in ("SimTimeNs", "SimDurationNs", "UtcInstant",
                  "TimeTriad { sim: SimTimeNs, civil: (CivilDate, PeriodCode), stamp: QuadTemporalStamp<SimTimeNs> }"):
            self.assertIn(t, body)

    def test_verbatim_fields_occur_in_the_plan(self):
        with open(PLAN, encoding="utf-8") as fh:
            plan = re.sub(r"\s+", " ", fh.read())
        for f in sorted(os.listdir(DRAFTS)):
            d, _ = ld.load_draft(os.path.join(DRAFTS, f))
            if not d["wording"].startswith("verbatim"):
                continue
            for k in ("decision", "why", "rejected"):
                for part in d[k].split(" ADR-003: "):
                    self.assertIn(part, plan, f"{f} {k}")

    def test_missing_draft_fails_naming_it(self):
        out, _ = drafts(drafts_with(drop="DRAFT-foil-ids.md"))
        self.assertEqual(out["exit"], 3)
        self.assertIn(("DRAFT-foil-ids.md", "draft_missing"), rules(out))

    def test_no_ratifier_fails(self):
        out, _ = drafts(drafts_with(planted="no_ratifier.md"))
        self.assertEqual(out["exit"], 3)
        self.assertIn(("DRAFT-foil-ids.md", "draft_no_ratifier"), rules(out))

    def test_empty_unblocks_fails(self):
        out, _ = drafts(drafts_with(planted="empty_unblocks.md"))
        self.assertIn(("DRAFT-foil-ids.md", "draft_unblocks_empty"), rules(out))

    def test_self_numbered_draft_fails(self):
        out, _ = drafts(drafts_with(planted="self_numbered.md"))
        self.assertIn(("DRAFT-foil-ids.md", "draft_self_numbered"), rules(out))

    def test_draft_that_freezes_fails(self):
        out, _ = drafts(drafts_with(planted="freezes.md"))
        self.assertIn(("DRAFT-foil-ids.md", "draft_freezes"), rules(out))

    def test_unknown_unblocked_bead_fails(self):
        out, _ = drafts(drafts_with(planted="unknown_bead.md"))
        self.assertIn(("DRAFT-foil-ids.md", "draft_unblocks_unknown"), rules(out))

    def test_owner_attribution_on_a_draft_while_unruled_fails(self):
        d = drafts_with()
        p = os.path.join(d, "DRAFT-prefix.md")
        with open(p, encoding="utf-8") as fh:
            text = fh.read().replace('attribution = "lead_default"', 'attribution = "owner"', 1)
        with open(p, "w", encoding="utf-8") as fh:
            fh.write(text)
        out, _ = drafts(d)
        self.assertIn(("DRAFT-prefix.md", "draft_owner_attribution_unruled"), rules(out))

    def test_unparseable_draft_is_an_input_failure(self):
        d = drafts_with()
        with open(os.path.join(d, "DRAFT-foil-ids.md"), "w", encoding="utf-8") as fh:
            fh.write("no front matter\n")
        out, _ = drafts(d)
        self.assertEqual(out["exit"], 5)
        self.assertIn(("DRAFT-foil-ids.md", "draft_unparseable"), rules(out))

    def test_builder_reproduces_the_committed_drafts_and_records(self):
        out = workdir("rebuild")
        r = subprocess.run([sys.executable, os.path.join(HERE, "build_lock_drafts.py"), "--out", out],
                           capture_output=True, text=True)
        self.assertEqual(r.returncode, 0, r.stderr)
        for f in sorted(os.listdir(DRAFTS)):
            with open(os.path.join(DRAFTS, f), "rb") as a, open(os.path.join(out, "docs/adr/drafts", f), "rb") as b:
                self.assertEqual(a.read(), b.read(), f)
        with open(RECORDS, "rb") as a, open(os.path.join(out, "registries/premise_attribution.toml"), "rb") as b:
            self.assertEqual(a.read(), b.read())


class Attribution(unittest.TestCase):
    def test_committed_records_are_lead_default_and_pass_under_default(self):
        out, info = attribution(RECORDS)
        self.assertEqual(out["exit"], 0, out)
        self.assertEqual(info["status"], "Default")
        with open(RECORDS, "rb") as fh:
            recs = tomllib.load(fh)["record"]
        self.assertEqual(sorted(r["id"] for r in recs), sorted(ld.RECORDS_REQUIRED))
        self.assertTrue(all(r["attribution"] == "lead_default" for r in recs))

    def test_planted_owner_nongoal03_fails_and_twin_passes(self):
        out, _ = attribution(os.path.join(FIX, "records_owner_nongoal03.toml"))
        self.assertEqual(out["exit"], 3)
        self.assertEqual(rules(out), {("NONGOAL-03", "attribution_owner_while_default")})
        out, _ = attribution(os.path.join(FIX, "records_lead_default.toml"))
        self.assertEqual(out["exit"], 0, out)

    def test_policy_behaviour_is_invariant_under_attribution(self):
        with open(RECORDS, "rb") as fh:
            ng01 = next(r for r in tomllib.load(fh)["record"] if r["id"] == "NONGOAL-01")
        lead = ld.policy_decision(dict(ng01, attribution="lead_default"), "ot_write")
        owner = ld.policy_decision(dict(ng01, attribution="owner"), "ot_write")
        self.assertEqual(lead, owner)
        self.assertEqual(lead, {"decision": "refuse", "refusal": "FORL-REF-401"})
        cli = [subprocess.run([sys.executable, SCRIPT, "policy", "--action", "ot_write", "--attribution", a],
                              capture_output=True, text=True) for a in ("lead_default", "owner")]
        self.assertEqual([c.returncode for c in cli], [0, 0])
        strip = [[{k: v for k, v in x.items() if k != "attribution"} for x in json.loads(c.stdout)] for c in cli]
        self.assertEqual(strip[0], strip[1])

    def test_ruling_on_the_four_premises_admits_owner_on_premise_records_only(self):
        root = os.path.join(FIX, "ruled_all")
        out, info = attribution(os.path.join(FIX, "records_owner_premises.toml"), root)
        self.assertEqual(out["exit"], 0, out)
        self.assertEqual(info["status"], "Ruled")
        self.assertEqual(info["premises_confirmed"], sorted(ld.PREMISES))
        # NONGOAL-02, -04, -05 and -07 carry no premise key: confirming the four premises does not cover them
        out, _ = attribution(os.path.join(FIX, "records_owner_all.toml"), root)
        self.assertEqual(rules(out), {(i, "attribution_outside_ruling")
                                      for i in ("NONGOAL-02", "NONGOAL-04", "NONGOAL-05", "NONGOAL-07")})

    def test_full_ruling_admits_owner_everywhere(self):
        out, info = attribution(os.path.join(FIX, "records_owner_all.toml"), os.path.join(FIX, "ruled_full"))
        self.assertEqual(out["exit"], 0, out)
        self.assertEqual(info["owner_records"], sorted(ld.RECORDS_REQUIRED))

    def test_partial_ruling_scopes_owner_attribution(self):
        root = os.path.join(FIX, "ruled_adr022")
        out, info = attribution(os.path.join(FIX, "records_owner_adr022.toml"), root)
        self.assertEqual(out["exit"], 0, out)
        self.assertEqual(info["confirms"], ["ADR-022"])
        out, _ = attribution(os.path.join(FIX, "records_owner_adr022_nongoal03.toml"), root)
        self.assertEqual(out["exit"], 3)
        self.assertEqual(rules(out), {("NONGOAL-03", "attribution_outside_ruling")})
        out, _ = attribution(os.path.join(FIX, "records_lead_default.toml"), root)
        self.assertEqual(out["exit"], 0, out)

    def test_partial_ruling_does_not_confirm_the_same_premise_elsewhere(self):
        # ADR-022 confirmed by id does not confirm NONGOAL-06 (same premise, no_fork): only a premise key would.
        src = os.path.join(FIX, "records_owner_adr022.toml")
        d = workdir("ng06")
        p = os.path.join(d, "records.toml")
        with open(src, encoding="utf-8") as fh:
            text = fh.read()
        text = re.sub(r'(id = "NONGOAL-06"\n(?:.*\n)*?)attribution = "lead_default"', r'\1attribution = "owner"', text, count=1)
        with open(p, "w", encoding="utf-8") as fh:
            fh.write(text)
        out, _ = attribution(p, os.path.join(FIX, "ruled_adr022"))
        self.assertEqual(rules(out), {("NONGOAL-06", "attribution_outside_ruling")})

    def test_ruled_with_missing_adr_fails(self):
        out, _ = attribution(os.path.join(FIX, "records_owner_all.toml"), os.path.join(FIX, "ruled_adr_missing"))
        self.assertEqual(out["exit"], 3)
        self.assertIn(("OPEN-OWN-15", "ruling_adr_missing"), rules(out))

    def test_ruled_with_differing_digest_fails_with_8(self):
        out, _ = attribution(os.path.join(FIX, "records_owner_all.toml"), os.path.join(FIX, "ruled_digest_differs"))
        self.assertEqual(out["exit"], 8)
        self.assertIn(("OPEN-OWN-15", "ruling_adr_digest"), rules(out))

    def test_unexpected_status_fails(self):
        d = workdir("superseded")
        os.makedirs(os.path.join(d, "registries"))
        with open(os.path.join(FIX, "ruled_all", "registries", "owner_rulings.toml"), encoding="utf-8") as fh:
            text = fh.read().replace('status = "Ruled"', 'status = "Superseded"', 1)
        with open(os.path.join(d, "registries", "owner_rulings.toml"), "w", encoding="utf-8") as fh:
            fh.write(text)
        out, _ = attribution(os.path.join(FIX, "records_lead_default.toml"), d)
        self.assertIn(("OPEN-OWN-15", "ruling_status_unexpected"), rules(out))

    def test_missing_record_and_bad_premise_fail(self):
        d = workdir("records-missing")
        p = os.path.join(d, "records.toml")
        with open(RECORDS, encoding="utf-8") as fh:
            text = fh.read()
        text = text.replace('id = "DATA-LANES"', 'id = "DATA-LANES-X"').replace('premise = "no_fork"', 'premise = "fork_ok"', 1)
        with open(p, "w", encoding="utf-8") as fh:
            fh.write(text)
        out, _ = attribution(p)
        self.assertIn(("DATA-LANES", "record_missing"), rules(out))
        self.assertIn(("NONGOAL-06", "record_premise"), rules(out))

    def test_unreadable_records_exit_5(self):
        out, _ = attribution(os.path.join(WORK, "absent.toml"))
        self.assertEqual(out["exit"], 5)


class Cli(unittest.TestCase):
    def test_check_cli_passes_and_writes_output(self):
        o = os.path.join(workdir("cli"), "check.json")
        r = subprocess.run([sys.executable, SCRIPT, "check", "--output", o], capture_output=True, text=True)
        self.assertEqual(r.returncode, 0, r.stdout[-800:])
        with open(o, encoding="utf-8") as fh:
            d = json.load(fh)
        self.assertEqual(d["exit"], 0)
        self.assertEqual(len(d["drafts"]), 7)
        self.assertNotIn("/Users/", json.dumps(d))

    def test_liveness_logs_gate_record(self):
        log = os.path.join(workdir("liveness"), "gate.jsonl")
        r = subprocess.run([sys.executable, SCRIPT, "liveness", "--log", log], capture_output=True, text=True)
        self.assertEqual(r.returncode, 0, r.stdout)
        with open(log, encoding="utf-8") as fh:
            rec = json.loads(fh.read().strip().splitlines()[-1])
        self.assertEqual(rec["profile"], "gate")
        self.assertEqual(rec["gate"], "BD-020-attribution-check")
        self.assertEqual(rec["planted_defect"]["result"], "rejected")
        self.assertEqual(rec["honest_control"]["result"], "accepted")
        self.assertFalse(rec["decides_gate"])
        self.assertRegex(rec["trust_root"]["blake3"], r"^[0-9a-f]{64}$")
        self.assertNotIn("/Users/", json.dumps(rec))

    def test_deliver_refuses_without_commit(self):
        log = os.path.join(workdir("deliver"), "delivery.jsonl")
        r = subprocess.run([sys.executable, SCRIPT, "deliver", "--log", log], capture_output=True, text=True)
        self.assertEqual(r.returncode, 2)
        self.assertFalse(os.path.exists(log))


if __name__ == "__main__":
    unittest.main(verbosity=2)
