#!/usr/bin/env python3
"""BD-001 tests: the owner-rulings Day-1 checker, the packet renderer and the delivery receipt.

Every case runs the real script on real files: the committed registry, the plan's §69.2 tables and mutated copies
written under tests/.work/. Nothing is mocked and nothing is deleted. BD-032 replays the same fixtures against the
compiled `forl-registry` parser.

Run: python3 scripts/owner/test_bd_001.py
"""
import copy
import io
import json
import os
import sys
import time
import unittest
from contextlib import redirect_stderr, redirect_stdout

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import owner_rulings as orl  # noqa: E402

ROOT = orl.REPO
REG = os.path.join(ROOT, "registries", "owner_rulings.toml")
PLAN = os.path.join(ROOT, orl.PLAN_X)
BEADS = os.path.join(ROOT, "planning", "beads_conversion", "bd_map.json")
FIX = os.path.join(ROOT, "tests", "fixtures", "bd_001")
WORK = os.path.join(ROOT, "tests", ".work", f"bd001-{time.strftime('%Y%m%dT%H%M%S')}-{os.getpid()}")
_n = [0]


def work(name):
    _n[0] += 1
    d = os.path.join(WORK, f"{_n[0]:03d}-{name}")
    os.makedirs(d)
    return d


def run(*argv):
    out, err = io.StringIO(), io.StringIO()
    with redirect_stdout(out), redirect_stderr(err):
        code = orl.main(list(argv))
    lines = [l for l in out.getvalue().splitlines() if l.strip()]
    return code, (json.loads(lines[-1]) if lines else None), err.getvalue()


def honest():
    return orl.load(REG)


def row(reg, rid):
    return next(r for r in reg["ruling"] if r["id"] == rid)


def write(reg, name, seal=True, raw=None):
    d = work(name)
    p = os.path.join(d, "owner_rulings.toml")
    if seal:
        orl.seal(reg)
    with open(p, "x", encoding="utf-8") as fh:
        fh.write(raw if raw is not None else orl.dump_registry(reg))
    return p


def reseal_rows_only(reg):
    """Recompute row digests (and the count) but keep every default_digest as written."""
    for r in reg["ruling"]:
        r["row_digest"] = orl.row_digest(r)
    reg["registry"]["row_count"] = len(reg["ruling"])
    return reg


def check(path, root=ROOT, bead_map=BEADS):
    rej, _ = orl.check(path, root=root, plan_path=PLAN, bead_map=bead_map)
    return rej


def rules(rej):
    return {(r["row"], r["field"], r["rule"]) for r in rej.items}


class Honest(unittest.TestCase):
    def test_committed_registry_is_accepted(self):
        code, out, err = run("--bead-map", BEADS, "check")
        self.assertEqual(code, 0, err)
        self.assertEqual(out["verdict"], "accepted")
        c = out["counts"]
        self.assertEqual(c["open_own"], 21)
        self.assertEqual(c["rows"], c["declared"])
        self.assertEqual(sorted(c["owner_routed"]), ["OPEN-DATA-03", "OPEN-DEL-01", "OPEN-DEL-03", "OPEN-SEC-01"])
        self.assertEqual(c["superseded"], ["OPEN-SEC-02"])
        self.assertEqual(c["lead_ratified"], ["OPEN-R1-04"])
        self.assertEqual(c["durable_output_blockers"], sorted(orl.BLOCKERS))
        self.assertTrue(out["within_budget"])

    def test_open_own_ids_01_to_21_exactly_once_zero_padded(self):
        ids = [r["id"] for r in honest()["ruling"] if r["id"].startswith("OPEN-OWN-")]
        self.assertEqual(sorted(ids), [f"OPEN-OWN-{n:02d}" for n in range(1, 22)])

    def test_lookup_by_alias_open_del_02_resolves_to_open_data_03(self):
        reg = honest()
        hits = [r["id"] for r in reg["ruling"] if "OPEN-DEL-02" in r["alias"] or r["id"] == "OPEN-DEL-02"]
        self.assertEqual(hits, ["OPEN-DATA-03"])

    def test_registry_round_trips_through_the_emitter(self):
        with open(REG, encoding="utf-8") as fh:
            self.assertEqual(orl.dump_registry(honest()), fh.read())

    def test_defaults_are_verbatim_plan_text_for_open_own_rows(self):
        _, _, items = orl.plan_tables(PLAN)
        plan = {i["ID"]: i["Fail-closed default"].replace("**", "").strip() for i in items}
        for r in honest()["ruling"]:
            if r["id"].startswith("OPEN-OWN-"):
                self.assertEqual(r["default"], plan[r["id"]], r["id"])


class Planted(unittest.TestCase):
    def test_fixture_ruled_without_adr_is_rejected_naming_the_row(self):
        code, out, err = run("--registry", os.path.join(FIX, "planted_ruled_without_adr.toml"), "check")
        self.assertEqual(code, 3)
        self.assertIn("OPEN-OWN-02", err)
        self.assertEqual({r["rule"] for r in out["rejections"]}, {"ruled_without_adr"})

    def test_ruled_with_its_adr_file_is_accepted(self):
        d = work("adr-root")
        os.symlink(os.path.join(ROOT, "planning"), os.path.join(d, "planning"))
        os.makedirs(os.path.join(d, "docs", "adr"))
        with open(os.path.join(d, "docs", "adr", "ADR-030-crate-prefix.md"), "x") as fh:
            fh.write("# ADR-030 · Crate prefix\n\nRules OPEN-OWN-02: `forl-` kept.\n")
        reg = honest()
        r = row(reg, "OPEN-OWN-02")
        r.update(status="Ruled", adr="docs/adr/ADR-030-crate-prefix.md")
        r.pop("in_force")
        self.assertEqual(rules(check(write(reg, "ruled-ok"), root=d)), set())

    def test_adr_that_does_not_name_the_row_or_predates_030_is_rejected(self):
        d = work("adr-root2")
        os.symlink(os.path.join(ROOT, "planning"), os.path.join(d, "planning"))
        os.makedirs(os.path.join(d, "docs", "adr"))
        for n in ("ADR-031-other.md", "ADR-017-lock.md"):
            with open(os.path.join(d, "docs", "adr", n), "x") as fh:
                fh.write("# an ADR about something else\n")
        reg = honest()
        r = row(reg, "OPEN-OWN-02")
        r.update(status="Ruled", adr="docs/adr/ADR-031-other.md")
        r.pop("in_force")
        self.assertIn(("OPEN-OWN-02", "adr", "adr_does_not_name_row"), rules(check(write(reg, "adr-noname"), root=d)))
        r["adr"] = "docs/adr/ADR-017-lock.md"
        self.assertIn(("OPEN-OWN-02", "adr", "adr_unparsable"), rules(check(write(reg, "adr-old"), root=d)))

    def test_an_adr_on_a_default_row_is_rejected(self):
        reg = honest()
        row(reg, "OPEN-OWN-05")["adr"] = "docs/adr/ADR-030-x.md"
        self.assertIn(("OPEN-OWN-05", "adr", "adr_without_ruling"), rules(check(write(reg, "adr-default"))))

    def test_each_missing_required_field_is_rejected_naming_row_and_field(self):
        for f in ("question", "options", "default", "default_digest", "decide_by", "recommendation",
                  "cost_of_default", "reversible", "blocks", "deciding_evidence", "owner_role", "status"):
            with self.subTest(field=f):
                reg = honest()
                row(reg, "OPEN-OWN-06").pop(f)
                reg = reseal_rows_only(reg)
                got = rules(check(write(reg, f"missing-{f}", seal=False)))
                self.assertIn(("OPEN-OWN-06", f, "field_missing"), got)

    def test_empty_options_and_empty_question_are_rejected(self):
        reg = honest()
        row(reg, "OPEN-OWN-06")["options"] = []
        row(reg, "OPEN-OWN-07")["question"] = "  "
        got = rules(check(write(reg, "empty")))
        self.assertIn(("OPEN-OWN-06", "options", "field_missing"), got)
        self.assertIn(("OPEN-OWN-07", "question", "field_missing"), got)

    def test_blocker_flag_on_03_is_rejected(self):
        reg = honest()
        row(reg, "OPEN-OWN-03")["durable_output_blocker"] = True
        self.assertIn(("OPEN-OWN-03", "durable_output_blocker", "blocker_flag_wrong"), rules(check(write(reg, "b03"))))

    def test_blocker_flag_missing_on_each_of_the_six_is_rejected(self):
        for rid in sorted(orl.BLOCKERS):
            with self.subTest(row=rid):
                reg = honest()
                row(reg, rid)["durable_output_blocker"] = False
                self.assertIn((rid, "durable_output_blocker", "blocker_flag_missing"),
                              rules(check(write(reg, f"nob-{rid}"))))

    def test_r1_alias_listed_in_69_2_but_absent_is_rejected(self):
        for rid, alias in (("OPEN-OWN-01", "OPEN-OWN-U02"), ("OPEN-OWN-08", "OPEN-OWN-U11"),
                           ("OPEN-OWN-18", "OPEN-C0BASIS-01")):
            with self.subTest(row=rid):
                reg = honest()
                row(reg, rid)["alias"].remove(alias)
                self.assertIn((rid, "alias", "r1_alias_missing"), rules(check(write(reg, f"r1-{rid}"))))

    def test_default_digest_that_does_not_match_the_text_is_rejected(self):
        reg = honest()
        row(reg, "OPEN-OWN-16")["default"] += " (edited)"
        reg = reseal_rows_only(reg)
        rej = check(write(reg, "ddig", seal=False))
        self.assertIn(("OPEN-OWN-16", "default_digest", "default_digest_mismatch"), rules(rej))
        self.assertEqual(rej.exit_code(), 8)

    def test_non_nfc_default_is_rejected(self):
        reg = honest()
        row(reg, "OPEN-OWN-16")["default"] = "é " + row(reg, "OPEN-OWN-16")["default"]
        self.assertIn(("OPEN-OWN-16", "default", "default_not_canonical"), rules(check(write(reg, "nfc"))))

    def test_row_whose_recorded_digest_differs_from_its_bytes_is_rejected(self):
        with open(REG, encoding="utf-8") as fh:
            text = fh.read()
        planted = text.replace('recommendation = "Use W1 Planning first"', 'recommendation = "Use W3 first"', 1)
        self.assertNotEqual(planted, text)
        rej = check(write(None, "rowdig", seal=False, raw=planted))
        self.assertIn(("OPEN-OWN-08", "row_digest", "row_digest_mismatch"), rules(rej))
        self.assertEqual(rej.exit_code(), 8)

    def test_open_sec_02_must_be_an_evidence_linked_superseded_record(self):
        reg = honest()
        r = row(reg, "OPEN-SEC-02")
        r["status"] = "Default"; r["in_force"] = "until ADR"; r.pop("evidence")
        self.assertIn(("OPEN-SEC-02", "status", "superseded_required"), rules(check(write(reg, "s02-default"))))
        reg = honest()
        row(reg, "OPEN-SEC-02")["evidence"] = []
        self.assertIn(("OPEN-SEC-02", "evidence", "superseded_without_evidence"), rules(check(write(reg, "s02-noev"))))
        reg = honest()
        row(reg, "OPEN-SEC-02")["evidence"] = ["planning/plan_parts/no_such_part.md#63.9"]
        self.assertIn(("OPEN-SEC-02", "evidence", "evidence_link_broken"), rules(check(write(reg, "s02-badev"))))

    def test_duplicate_id_and_duplicate_alias_are_rejected(self):
        reg = honest()
        reg["ruling"].append(copy.deepcopy(row(reg, "OPEN-OWN-09")))
        self.assertIn(("OPEN-OWN-09", "id", "duplicate_id"), rules(check(write(reg, "dup"))))
        reg = honest()
        extra = copy.deepcopy(row(reg, "OPEN-DEL-01"))
        extra["id"] = "OPEN-DEL-02"
        reg["ruling"].append(extra)
        self.assertIn(("OPEN-DEL-02", "id", "duplicate_id"), rules(check(write(reg, "dup-del02"))))

    def test_unparsable_ids_and_aliases_are_rejected(self):
        for bad in ("OPEN-OWN-1", "OPEN-OWN-U02", "OWN-02", "open-own-02"):
            with self.subTest(id=bad):
                reg = honest()
                row(reg, "OPEN-OWN-12")["id"] = bad
                self.assertIn((bad, "id", "id_unparsable"), rules(check(write(reg, "badid"))))
        reg = honest()
        row(reg, "OPEN-OWN-13")["alias"] = ["OWN-U13"]
        self.assertIn(("OPEN-OWN-13", "alias", "alias_unparsable"), rules(check(write(reg, "badalias"))))

    def test_open_r1_04_present_once_lead_role_default_status(self):
        code, out, err = run("--registry", os.path.join(FIX, "planted_r1_04_owner_role.toml"), "check")
        self.assertEqual(code, 3)
        self.assertIn(("OPEN-R1-04", "owner_role", "open_r1_04_role"),
                      {(r["row"], r["field"], r["rule"]) for r in out["rejections"]})
        reg = honest()
        reg["ruling"] = [r for r in reg["ruling"] if r["id"] != "OPEN-R1-04"]
        self.assertIn(("OPEN-R1-04", "id", "owner_routed_row_missing"), rules(check(write(reg, "no-r104"))))
        reg = honest()
        r = row(reg, "OPEN-R1-04")
        r.update(status="Ruled", adr="docs/adr/ADR-030-refusal-numbering.md")
        r.pop("in_force")
        self.assertIn(("OPEN-R1-04", "adr", "ruled_without_adr"), rules(check(write(reg, "r104-ruled"))))
        reg = honest()
        row(reg, "OPEN-R1-04")["blocks"]["beads"] = ["BD-059"]
        self.assertIn(("OPEN-R1-04", "blocks.beads", "open_r1_04_blocks"), rules(check(write(reg, "r104-blocks"))))

    def test_missing_open_own_row_and_unknown_number(self):
        reg = honest()
        reg["ruling"] = [r for r in reg["ruling"] if r["id"] != "OPEN-OWN-21"]
        self.assertIn(("OPEN-OWN-21", "id", "own_row_missing"), rules(check(write(reg, "no21"))))
        reg = honest()
        row(reg, "OPEN-OWN-21")["id"] = "OPEN-OWN-22"
        got = rules(check(write(reg, "own22")))
        self.assertIn(("OPEN-OWN-22", "id", "own_row_unknown"), got)
        self.assertIn(("OPEN-OWN-21", "id", "own_row_missing"), got)

    def test_declared_row_count_must_match(self):
        reg = orl.seal(honest())
        reg["registry"]["row_count"] = 26
        self.assertIn(("-", "registry.row_count", "row_count_mismatch"), rules(check(write(reg, "count", seal=False))))

    def test_queue_order_dated_first_open_data_03_first(self):
        reg = honest()
        row(reg, "OPEN-DATA-03")["queue_rank"], row(reg, "OPEN-OWN-15")["queue_rank"] = 2, 1
        got = rules(check(write(reg, "queue")))
        self.assertIn(("-", "queue_rank", "dated_asks_not_first"), got)
        self.assertIn(("OPEN-OWN-15", "queue_rank", "queue_head"), got)

    def test_personal_data_in_a_row_is_rejected(self):
        reg = honest()
        row(reg, "OPEN-OWN-07")["notes"] = ["contact someone@example.org"]
        self.assertIn(("OPEN-OWN-07", "-", "personal_data"), rules(check(write(reg, "pii"))))

    def test_unknown_bead_is_rejected_against_the_bead_map(self):
        reg = honest()
        row(reg, "OPEN-OWN-10")["blocks"]["beads"].append("BD-999")
        self.assertIn(("OPEN-OWN-10", "beads", "bead_unknown"), rules(check(write(reg, "bead"))))

    def test_unparsable_toml_and_missing_registry(self):
        rej = check(write(None, "garbage", seal=False, raw="[registry\nschema = 1\n"))
        self.assertIn(("-", "-", "toml_unparsable"), rules(rej))
        rej = check(os.path.join(work("absent"), "owner_rulings.toml"))
        self.assertEqual(rej.exit_code(), 5)


class Packet(unittest.TestCase):
    def test_regeneration_is_byte_identical_to_the_committed_packet(self):
        packet, rendering = orl.render(REG)
        for path, text in ((os.path.join(ROOT, "docs", "owner", "packet.md"), packet),
                           (os.path.join(ROOT, "docs", "owner", "rulings_rendering.md"), rendering)):
            with open(path, encoding="utf-8") as fh:
                self.assertEqual(fh.read(), text, path)
        self.assertEqual(orl.render(REG), (packet, rendering))

    def test_first_section_is_the_ruling_queue_led_by_open_data_03(self):
        packet, _ = orl.render(REG)
        sections = [l for l in packet.splitlines() if l.startswith("## ")]
        self.assertEqual(sections[0], "## 1. The ruling queue")
        first_row = next(l for l in packet.splitlines() if l.startswith("| 1 |"))
        self.assertIn("OPEN-DATA-03 / OPEN-DEL-02", first_row)
        self.assertIn("2026-12-15", first_row)

    def test_every_default_shows_its_digest_and_in_force_until_adr(self):
        packet, _ = orl.render(REG)
        for r in honest()["ruling"]:
            self.assertIn(r["default_digest"], packet)
            self.assertIn(r["row_digest"], packet)
        self.assertEqual(packet.count("- **Fail-closed default** (in force until ADR)."),
                         sum(1 for r in honest()["ruling"] if r["status"] == "Default"))

    def test_rendering_lists_the_six_blockers_and_no_other(self):
        _, rendering = orl.render(REG)
        listed = {l.split("|")[1].strip() for l in rendering.splitlines() if l.startswith("| OPEN-")}
        self.assertEqual(listed, orl.BLOCKERS)

    def test_lead_row_is_listed_apart_from_the_queue(self):
        packet, _ = orl.render(REG)
        queue_rows = [l for l in packet.split("## 2.")[0].splitlines() if l.startswith("| ") and l[2].isdigit()]
        self.assertEqual(len(queue_rows), 25)
        self.assertFalse(any("OPEN-R1-04" in l or "OPEN-SEC-02" in l for l in queue_rows))
        self.assertIn("### OPEN-R1-04", packet.split("## 4. Rows ratified by the lead role")[1].split("## 5.")[0])

    def test_render_refuses_a_rejected_registry(self):
        code, out, _ = run("--registry", os.path.join(FIX, "planted_ruled_without_adr.toml"),
                           "--packet", os.path.join(work("r"), "p.md"), "--rendering", os.path.join(WORK, "x.md"),
                           "render")
        self.assertEqual(code, 3)
        self.assertEqual(out["render"], "refused")


class Delivery(unittest.TestCase):
    def setUp(self):
        self.d = work("deliver")
        self.reg = os.path.join(self.d, "owner_rulings.toml")
        with open(REG, "rb") as src, open(self.reg, "xb") as dst:
            dst.write(src.read())
        self.packet = os.path.join(self.d, "packet.md")
        self.rendering = os.path.join(self.d, "rendering.md")
        self.out = os.path.join(self.d, "delivery.jsonl")
        self.base = ["--registry", self.reg, "--packet", self.packet, "--rendering", self.rendering]

    def test_receipt_records_role_act_utc_and_digests_and_verifies(self):
        self.assertEqual(run(*self.base, "render")[0], 0)
        code, rec, _ = run(*self.base, "deliver", "--role", "delivery lead", "--act", "packet_delivered",
                           "--to-role", "owner", "--channel", "test", "--out", self.out)
        self.assertEqual(code, 0)
        self.assertEqual(rec["role"], "delivery lead")
        self.assertEqual(set(rec["artefacts"].values()),
                         {orl.b3_file(self.reg), orl.b3_file(self.packet), orl.b3_file(self.rendering)})
        code, v, _ = run(*self.base, "verify-delivery", "--out", self.out)
        self.assertEqual(code, 0, v)
        with open(self.out) as fh:
            line = json.loads(fh.readline())
        self.assertEqual(len(line["defaults_in_force"]), 26)

    def test_a_changed_artefact_after_delivery_fails_verification(self):
        run(*self.base, "render")
        run(*self.base, "deliver", "--role", "delivery lead", "--act", "packet_delivered", "--to-role", "owner",
            "--out", self.out)
        with open(self.rendering, "a") as fh:
            fh.write("\nedited\n")
        code, v, _ = run(*self.base, "verify-delivery", "--out", self.out)
        self.assertEqual(code, 8)
        self.assertTrue(any("rendering.md" in p for p in v["problems"]))

    def test_delivery_refuses_personal_data_unknown_roles_and_a_stale_packet(self):
        code, out, _ = run(*self.base, "deliver", "--role", "delivery lead", "--act", "packet_delivered",
                           "--out", self.out)
        self.assertEqual((code, out["name"]), (8, "packet_stale"))
        run(*self.base, "render")
        code, out, _ = run(*self.base, "deliver", "--role", "delivery lead", "--act", "packet_delivered",
                           "--channel", "mailed to a.person@example.com", "--out", self.out)
        self.assertEqual((code, out["name"]), (3, "personal_data"))
        code, out, _ = run(*self.base, "deliver", "--role", "Jane", "--act", "packet_delivered", "--out", self.out)
        self.assertEqual((code, out["name"]), (3, "role_unknown"))
        self.assertFalse(os.path.exists(self.out))

    def test_verify_without_a_receipt_is_an_input_failure(self):
        self.assertEqual(run(*self.base, "verify-delivery", "--out", self.out)[0], 5)


if __name__ == "__main__":
    unittest.main(verbosity=1)
