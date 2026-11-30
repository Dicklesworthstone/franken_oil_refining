#!/usr/bin/env python3
"""BD-018 tests: the human-budget schema check and the audit-load sizing (§72.2 rule 3), standalone at WK0.

Every case runs the real checker on a real registry: the committed registries/human_budget.toml or a fixture under
tests/fixtures/bd_018/ (generated from it by make_fixtures.py). BD-032 later runs the same fixtures under
`cargo test -p forl-registry --test bd_032`; the end-to-end doctor check is BD-101's.

Run: python3 scripts/budget/test_bd_018.py
"""
import json
import os
import random
import subprocess
import sys
import time
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import human_budget as hb  # noqa: E402

ROOT = hb.REPO
FIX = os.path.join(ROOT, "tests", "fixtures", "bd_018")
WORK = os.path.join(ROOT, "tests", ".work", f"bd018-{time.strftime('%Y%m%dT%H%M%S')}-{os.getpid()}")
SCRIPT = os.path.join(HERE, "human_budget.py")


def fx(name):
    return os.path.join(FIX, name)


def chk(path):
    return hb.check_data(hb.load(path))


def rules(rej):
    return {(r["role"], r["rule"]) for r in rej}


def size(path):
    d = hb.load(path)
    assert not hb.check_data(d), "the fixture must pass the schema before sizing"
    return hb.size_data(d)


class Honest(unittest.TestCase):
    def test_committed_registry_accepted(self):
        self.assertEqual(chk(hb.REGISTRY), [])

    def test_committed_default_is_exactly_120_6_20(self):
        a = hb.load(hb.REGISTRY)["approver"]
        self.assertEqual((a["minutes_per_day"], a["minutes_per_card"], a["cards_per_day_cap"]), (120, 6, 20))
        self.assertEqual(hb.n_max(120, 6), 20)

    def test_all_four_roles_declared_with_unit_source_label(self):
        rows = {r["role"]: r for r in hb.load(hb.REGISTRY)["role"]}
        self.assertEqual(sorted(rows), sorted(hb.ROLES))
        for r in rows.values():
            self.assertTrue(r["unit"] and r["source"] and r["label"] in hb.LABELS, r)
        self.assertEqual({rows[x]["label"] for x in ("reviewer", "key_ceremony", "sponsor")}, {"[U]"})

    def test_boundary_quota_zero_accepted_and_plans_zero_load(self):
        self.assertEqual(chk(fx("accept_zero_quota_sponsor.toml")), [])

    def test_positive_remainder_accepted(self):
        self.assertEqual(chk(fx("accept_remainder_121_6_20.toml")), [])
        self.assertEqual(hb.n_max(121, 6), 20)

    def test_sizing_fits_and_records_both_arms(self):
        rows, rej = size(hb.REGISTRY)
        self.assertEqual(rej, [])
        arms = sorted(r["arm"] for r in rows if r["consumer"] == "G-SG-01")
        self.assertEqual(arms, ["gym", "surface"])
        for r in rows:
            self.assertTrue(r["fits"], r)
        war = next(r for r in rows if r["consumer"] == "G-WAR-04")
        self.assertEqual(war["salt_calendar_approver_days"], 150)
        self.assertEqual(war["demand"], 120)

    def test_salt_calendar_matches_section_45_4(self):
        self.assertEqual(hb.salt_calendar(300, 0.10, 1, 20), 150)
        self.assertEqual(hb.salt_calendar(300, 0.05, 1, 20), 300)
        self.assertEqual(hb.salt_calendar(300, 0.10, 1, 4), 750)

    def test_property_cap_is_floor_and_check_accepts_exactly_the_consistent_triples(self):
        rng = random.Random(18)
        base = hb.load(hb.REGISTRY)
        for _ in range(400):
            B, t = rng.randint(0, 600), rng.randint(1, 60)
            for cap, ok in ((B // t, True), (B // t + 1, False), (B // t - 1, False)):
                if cap < 0:
                    continue
                d = json.loads(json.dumps(base))
                d["approver"] = {"minutes_per_day": B, "minutes_per_card": t, "cards_per_day_cap": cap}
                for r in d["role"]:
                    if r["role"] == "approver":
                        r["quota"] = B
                self.assertEqual(hb.check_data(d) == [], ok, (B, t, cap, hb.check_data(d)))


class PlantedSchema(unittest.TestCase):
    def test_approver_negative_names_role(self):
        r = chk(fx("reject_approver_negative.toml"))
        self.assertIn(("approver", "quota_negative"), rules(r))

    def test_role_missing(self):
        self.assertIn(("sponsor", "role_missing"), rules(chk(fx("reject_sponsor_missing.toml"))))

    def test_unit_missing(self):
        self.assertIn(("reviewer", "unit_missing"), rules(chk(fx("reject_reviewer_no_unit.toml"))))

    def test_source_missing(self):
        self.assertIn(("reviewer", "source_missing"), rules(chk(fx("reject_reviewer_no_source.toml"))))

    def test_triple_inconsistent_120_5_20(self):
        self.assertIn(("approver", "approver_inconsistent"), rules(chk(fx("reject_triple_120_5_20.toml"))))

    def test_positive_remainder_wrong_cap_rejected(self):
        self.assertIn(("approver", "approver_inconsistent"), rules(chk(fx("reject_remainder_121_6_21.toml"))))

    def test_zero_minutes_per_card_names_approver_line(self):
        r = chk(fx("reject_zero_minutes_per_card.toml"))
        self.assertIn(("approver", "approver_zero_minutes_per_card"), rules(r))

    def test_undeclared_hour_value_fails_before_sizing(self):
        r = chk(fx("reject_undeclared_reviewer_hours.toml"))
        self.assertIn(("reviewer", "quota_undeclared"), rules(r))
        out = subprocess.run([sys.executable, SCRIPT, "size", "--registry", fx("reject_undeclared_reviewer_hours.toml")],
                             capture_output=True, text=True)
        self.assertEqual(out.returncode, 1)
        self.assertEqual(json.loads(out.stdout)["stage"], "schema")

    def test_quota_missing_entirely(self):
        self.assertIn(("key_ceremony", "quota_missing"), rules(chk(fx("reject_key_ceremony_no_quota.toml"))))

    def test_label_missing(self):
        self.assertIn(("reviewer", "label_invalid"), rules(chk(fx("reject_label_missing.toml"))))

    def test_non_approver_cannot_claim_a_plan_value(self):
        self.assertIn(("reviewer", "label_claims_plan_value"), rules(chk(fx("reject_reviewer_claims_fact.toml"))))


class PlantedSizing(unittest.TestCase):
    def test_reviewer_quota_below_one_arm_names_consumer_arm_and_figures(self):
        rows, rej = size(fx("size_reject_reviewer_below_one_arm.toml"))
        self.assertEqual({(r["consumer"], r["arm"], r["rule"]) for r in rej},
                         {("G-SG-01", "gym", "sizing_demand_exceeds_quota"),
                          ("G-SG-01", "surface", "sizing_demand_exceeds_quota")})
        self.assertIn("10 h/week", rej[0]["detail"])
        self.assertIn("5 h/week", rej[0]["detail"])

    def test_undeclared_audit_rate_rejected_never_defaulted(self):
        rows, rej = size(fx("size_reject_undeclared_audit_rate.toml"))
        self.assertEqual([(r["consumer"], r["arm"], r["rule"]) for r in rej],
                         [("G-SG-01", "gym", "sizing_audit_rate_undeclared")])
        self.assertEqual([r["arm"] for r in rows if r["consumer"] == "G-SG-01"], ["surface"])

    def test_unit_with_no_declared_conversion_rejected(self):
        rows, rej = size(fx("size_reject_unit_without_conversion.toml"))
        self.assertIn(("G-SG-01", "surface", "sizing_unit_unconvertible"), {(r["consumer"], r["arm"], r["rule"]) for r in rej})
        self.assertIn("h/ceremony", [r["detail"] for r in rej if r["rule"] == "sizing_unit_unconvertible"][0])

    def test_war04_planned_volume_beyond_cap_rejected(self):
        rows, rej = size(fx("size_reject_salts_beyond_cap.toml"))
        self.assertEqual([(r["consumer"], r["rule"]) for r in rej], [("G-WAR-04", "sizing_demand_exceeds_quota")])
        self.assertIn("150", rej[0]["detail"])  # 25 cards x 6 min
        self.assertIn("120", rej[0]["detail"])

    def test_zero_quota_role_plans_zero_load(self):
        d = hb.load(hb.REGISTRY)
        for r in d["role"]:
            if r["role"] == "reviewer":
                r["quota"] = 0
        rows, rej = hb.size_data(d)
        self.assertEqual({r["arm"] for r in rej}, {"gym", "surface"})  # any positive demand exceeds a zero quota
        for x in d["demand"]:
            if x["consumer"] == "G-SG-01":
                x["tasks"] = 0
        rows, rej = hb.size_data(d)
        self.assertEqual(rej, [])  # zero planned load fits a zero quota


class Cli(unittest.TestCase):
    def test_exit_codes_and_log_line(self):
        os.makedirs(WORK, exist_ok=True)
        log = os.path.join(WORK, "log.jsonl")
        ok = subprocess.run([sys.executable, SCRIPT, "check", "--log", log, "--case", "honest"], capture_output=True, text=True)
        self.assertEqual(ok.returncode, 0, ok.stderr)
        bad = subprocess.run([sys.executable, SCRIPT, "check", "--registry", fx("reject_approver_negative.toml"),
                              "--log", log, "--case", "approver_negative"], capture_output=True, text=True)
        self.assertEqual(bad.returncode, 1)
        self.assertIn("role=approver", bad.stderr)
        lines = [json.loads(x) for x in open(log)]
        self.assertEqual([x["verdict"] for x in lines], ["accepted", "rejected"])
        for x in lines:
            self.assertEqual({"act", "role", "utc", "artefact_digest", "case", "verdict", "reason"}, set(x))
        over = subprocess.run([sys.executable, SCRIPT, "size", "--registry", fx("size_reject_reviewer_below_one_arm.toml")],
                              capture_output=True, text=True)
        self.assertEqual(over.returncode, 3)
        self.assertIn("consumer=G-SG-01 arm=gym sizing_demand_exceeds_quota", over.stderr)


if __name__ == "__main__":
    unittest.main(verbosity=2)
