#!/usr/bin/env python3
"""BD-016 tests: the pilot-packet content check (§72.2 rule 3), standalone at WK0.

Every case runs the real checker on the committed packet and outreach log or on a fixture under tests/fixtures/bd_016/
(planted copies of the packet and planted logs). The planted names and e-mail addresses are fictional placeholders on a
reserved invalid domain; they exercise the privacy rule and identify no one.

Run: python3 scripts/delivery/test_bd_016.py
"""
import json
import os
import subprocess
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import pilot_packet as pp  # noqa: E402

FIX = os.path.join(pp.REPO, "tests", "fixtures", "bd_016")
TEXT = open(pp.PACKET, encoding="utf-8").read()
ROLES = pp.block(TEXT)["roles"]


def fx(n):
    with open(os.path.join(FIX, n), encoding="utf-8") as fh:
        return fh.read()


def items(out):
    return " | ".join(r["item"] + " " + r["detail"] for r in out["rejections"])


class Honest(unittest.TestCase):
    def test_committed_packet_and_log_pass(self):
        self.assertEqual(pp.check_packet(TEXT)["verdict"], "accepted")
        log = open(pp.LOG, encoding="utf-8").read().splitlines()
        self.assertEqual(pp.check_log(log, ROLES)["verdict"], "accepted")

    def test_packet_has_required_items(self):
        for needle in pp.EXPORTS + pp.HEADINGS + [pp.PHRASE, "air-gapped", "no-egress", "p_pilot = 0", "M2-PUBLIC",
                                                   "coexist and parity-test"]:
            self.assertIn(needle, TEXT)

    def test_closed_role_list(self):
        self.assertEqual(ROLES, ["delivery lead", "site sponsor", "data steward", "OT/cyber reviewer"])

    def test_honest_line_with_data_steward_passes(self):
        self.assertEqual(pp.check_log(fx("log_honest_data_steward.jsonl").splitlines(), ROLES)["verdict"], "accepted")

    def test_no_review_passed_and_no_sent_line_is_fabricated(self):
        acts = [json.loads(l)["act"] for l in open(pp.LOG, encoding="utf-8")]
        self.assertNotIn("ot_review_passed", acts)
        self.assertNotIn("packet_sent", acts)  # delivery is a human act, pending
        self.assertNotIn("ot_review_opened", acts)

    def test_negated_offer_is_not_flagged(self):
        self.assertEqual(pp.check_packet(TEXT.replace("## 5.", "FORL will never offer write access.\n\n## 5."))["verdict"],
                         "accepted")


class PlantedPacket(unittest.TestCase):
    def rejected(self, name, needle):
        out = pp.check_packet(fx(name))
        self.assertEqual(out["verdict"], "rejected", name)
        self.assertIn(needle, items(out), name)

    def test_missing_historian_export(self):
        self.rejected("packet_missing_historian.md", "historian extract")

    def test_missing_lims_export(self):
        self.rejected("packet_missing_lims.md", "LIMS extract")

    def test_missing_planning_model_case(self):
        out = pp.check_packet(TEXT.replace("planning-model case", "model"))
        self.assertIn("planning-model case", items(out))

    def test_missing_reconciliation_pack(self):
        out = pp.check_packet(TEXT.replace("reconciliation pack", "pack"))
        self.assertIn("reconciliation pack", items(out))

    def test_missing_no_egress_posture(self):
        self.rejected("packet_missing_noegress.md", "no-egress")

    def test_missing_air_gapped(self):
        out = pp.check_packet(TEXT.replace("air-gapped", "isolated").replace("Air-gapped", "Isolated"))
        self.assertIn("air-gapped", items(out))

    def test_missing_gdata_heading(self):
        self.rejected("packet_missing_gdata02.md", "G-DATA-02")

    def test_missing_exact_phrase(self):
        self.rejected("packet_missing_phrase.md", "not offered before M5")

    def test_offers_external_write_class(self):
        self.rejected("packet_offers_write_class.md", "external-write class offered")

    def test_offers_data_egress(self):
        self.rejected("packet_offers_egress.md", "data egress offered")

    def test_states_p_pilot_as_probability(self):
        self.rejected("packet_p_pilot_probability.md", "p_pilot probability")

    def test_prose_offers_write_access(self):
        self.rejected("packet_prose_offers_write.md", "external-write or egress offered")

    def test_autonomy_milestone(self):
        out = pp.check_packet(TEXT.replace("autonomy_milestone_offered = false", "autonomy_milestone_offered = true"))
        self.assertIn("autonomy milestone", items(out))

    def test_privacy_absolute_path_and_email(self):
        self.assertIn("privacy", items(pp.check_packet(TEXT + "\nsee /Us" + "ers/x\n")))
        self.assertIn("e-mail", items(pp.check_packet(TEXT + "\ncontact planted@example.invalid\n")))


class PlantedLog(unittest.TestCase):
    def rejected(self, name, needle):
        out = pp.check_log(fx(name).splitlines(), ROLES)
        self.assertEqual(out["verdict"], "rejected", name)
        self.assertIn(needle, items(out), name)
        return out

    def test_extra_key_name(self):
        self.rejected("log_extra_key_name.jsonl", "'name'")

    def test_extra_key_email(self):
        self.rejected("log_extra_key_email.jsonl", "'email'")

    def test_non_utc_timestamp(self):
        self.rejected("log_non_utc.jsonl", "not UTC")

    def test_role_holds_personal_name_names_the_line(self):
        out = self.rejected("log_role_is_personal_name.jsonl", "Planted Person")
        self.assertEqual({r["item"] for r in out["rejections"]}, {"line 2"})

    def test_role_holds_email(self):
        out = self.rejected("log_role_is_email.jsonl", "planted@example.invalid")
        self.assertTrue(any("e-mail" in r["detail"] for r in out["rejections"]))

    def test_review_passed_line_refused(self):
        self.rejected("log_review_passed.jsonl", "ot_review_passed")

    def test_bad_digest(self):
        line = json.loads(fx("log_honest_data_steward.jsonl"))
        line["artefact_digest"] = "xyz"
        self.assertIn("artefact_digest", items(pp.check_log([json.dumps(line)], ROLES)))


class Cli(unittest.TestCase):
    def test_exit_codes(self):
        script = os.path.join(HERE, "pilot_packet.py")
        self.assertEqual(subprocess.run([sys.executable, script, "check"], capture_output=True).returncode, 0)
        r = subprocess.run([sys.executable, script, "check-packet", "--packet", os.path.join(FIX, "packet_missing_phrase.md")],
                           capture_output=True, text=True)
        self.assertEqual(r.returncode, 1)
        self.assertIn("not offered before M5", r.stderr)


if __name__ == "__main__":
    unittest.main(verbosity=2)
