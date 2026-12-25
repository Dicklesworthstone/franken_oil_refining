#!/usr/bin/env python3
"""BD-342 tests: the counsel-packet completeness check (§72.2 rule 3), standalone at WK0.

Every case runs the real check on real files: the committed source registries/open_data_02_rows.toml, the committed
packet and the real stored snapshot bytes in the archive intake (outside git). Planted cases are copies written under
tests/.work/ with patches from tests/fixtures/bd_342/. The counsel opinion digest in the cleared fixtures is a
synthetic stand-in used only to exercise the rule; no counsel opinion exists and none is claimed.

Run: python3 scripts/counsel/test_bd_342.py
"""
import copy
import json
import os
import re
import subprocess
import sys
import time
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import open_data_02 as od  # noqa: E402

ROOT = od.REPO
FIX = os.path.join(ROOT, "tests", "fixtures", "bd_342")
WORK = os.path.join(ROOT, "tests", ".work", f"bd342-{time.strftime('%Y%m%dT%H%M%S')}-{os.getpid()}")
INTAKE = od.default_intake()
# What is stored lies in the operator's archive, which a build host does not have.
archived = unittest.skipUnless(os.path.isdir(os.path.join(INTAKE, "bd342")), "archive absent")
PACKET, ROWS = od.load(od.SOURCE)
_n = [0]


def workfile(name):
    _n[0] += 1
    d = os.path.join(WORK, f"{_n[0]:02d}-{name}")
    os.makedirs(d)
    return os.path.join(d, "rows.toml"), d


def run(rows, name="case", intake=INTAKE, packet=None, verify=True):
    path, _ = workfile(name)
    od.write_source(path, PACKET, rows)
    return od.check(path, packet, intake, verify_bytes=verify)


def rules(out):
    return {(r["id"], r["rule"]) for r in out["rejections"]}


def patched(fixture):
    rows = copy.deepcopy(ROWS)
    with open(os.path.join(FIX, fixture)) as fh:
        patch = json.load(fh)
    for r in rows:
        p = patch.get(r["src_id"].replace("SRC:", ""))
        if p:
            r.update(p)
    return rows


class Honest(unittest.TestCase):
    @archived
    def test_committed_source_and_packet_pass(self):
        out = od.check(od.SOURCE, od.PACKET, INTAKE)
        self.assertEqual(out["verdict"], "accepted", out["rejections"])
        self.assertEqual(out["rows"], 45)
        self.assertEqual(out["pending"], 45)
        self.assertEqual(out["activation_eligible"], [])

    def test_ids_order_and_every_row_internal(self):
        self.assertEqual([r["src_id"] for r in ROWS], [f"SRC:{i}" for i in od.ORDER])
        for r in ROWS:
            self.assertTrue(r["fail_closed_default"].startswith("internal"), r["src_id"])
            self.assertFalse(r["pp"], r["src_id"])
            self.assertIn("tu", r["rights_current"], r["src_id"])
            self.assertEqual(r["ruling"], "Pending")

    def test_priority_publishers_first(self):
        first = [r["src_id"] for r in ROWS[:21]]
        self.assertEqual(first[:4], ["SRC:ST-25", "SRC:ST-26", "SRC:ST-27", "SRC:ST-28"])  # TCEQ
        self.assertEqual(first[4:8], ["SRC:ST-21", "SRC:ST-22", "SRC:ST-23", "SRC:ST-24"])  # SCAQMD
        self.assertEqual(first[8:12], ["SRC:ST-17", "SRC:ST-18", "SRC:ST-19", "SRC:ST-20"])  # BAAQMD
        self.assertEqual(first[12:], [f"SRC:ST-0{n}" for n in range(1, 10)])  # CEC

    def test_catalogue_has_exactly_45_st_rows_with_matching_wording(self):
        import csv
        with open(od.CSV_PATH, encoding="utf-8") as fh:
            cat = {r["id"]: r for r in csv.DictReader(fh) if r["id"].startswith("ST-")}
        self.assertEqual(len(cat), 45)
        for r in ROWS:
            self.assertEqual(r["rr5_licence_terms"], cat[r["src_id"][4:]]["licence_terms"])

    def test_render_is_deterministic(self):
        self.assertEqual(od.render(PACKET, ROWS), open(od.PACKET, encoding="utf-8").read())

    @archived
    def test_property_every_row_has_hex_digest_utc_and_stored_bytes(self):
        for r in ROWS:
            t = r["terms_snapshot"]
            self.assertRegex(t["blake3"], od.HEX64)
            self.assertRegex(t["captured_utc"], od.UTC_RE)
            self.assertTrue(os.path.isfile(od.blob_path(INTAKE, t["blake3"])), r["src_id"])

    def test_products_follow_52_6(self):
        by = {r["src_id"]: r["public_products"] for r in ROWS}
        for sid in ("ST-25", "ST-21", "ST-17", "ST-18"):
            self.assertEqual(by[f"SRC:{sid}"], [od.UNIT_EVENT])
        for sid in ("ST-01", "ST-02", "ST-16", "ST-19", "ST-29"):
            self.assertEqual(by[f"SRC:{sid}"], [])

    def test_no_personal_or_absolute_paths_in_committed_files(self):
        for p in (od.SOURCE, od.PACKET):
            text = open(p, encoding="utf-8").read()
            self.assertNotIn("/Us" + "ers/", text)
            self.assertNotIn("/Vol" + "umes/", text)
            self.assertIsNone(re.search(r"[\w.+-]+@[\w-]+\.[\w.]+", text), "an e-mail address")


class Planted(unittest.TestCase):
    def test_row_missing_names_the_id(self):
        out = run([r for r in ROWS if r["src_id"] != "SRC:ST-30"], "missing")
        self.assertEqual(out["verdict"], "rejected")
        self.assertIn(("SRC:ST-30", "row_missing"), rules(out))
        self.assertIn(("packet", "row_count"), rules(out))

    def test_row_duplicated_names_the_id(self):
        rows = copy.deepcopy(ROWS)
        rows.append(copy.deepcopy(rows[-1]))
        out = run(rows, "dup")
        self.assertIn(("SRC:ST-45", "row_duplicated"), rules(out))

    def test_digest_not_matching_stored_bytes(self):
        # a stored object exists under the claimed digest but its bytes hash to something else
        rows = copy.deepcopy(ROWS)
        fake = "ab" * 32
        _, d = workfile("badintake")
        os.makedirs(os.path.join(d, "bd342"))
        with open(os.path.join(d, "bd342", fake + ".bin"), "wb") as fh:
            fh.write(b"not the snapshot")
        rows[3]["terms_snapshot"]["blake3"] = fake
        path, _ = workfile("mismatch")
        od.write_source(path, PACKET, rows)
        # the other rows are absent from this tiny intake; only the tampered row's rule is asserted
        out = od.check(path, None, d)
        self.assertIn((rows[3]["src_id"], "terms_digest_mismatch"), rules(out))
        detail = [r["detail"] for r in out["rejections"] if r["rule"] == "terms_digest_mismatch"][0]
        self.assertIn(fake, detail)
        self.assertEqual(out["verdict"], "rejected")

    def test_digest_with_no_stored_snapshot(self):
        rows = copy.deepcopy(ROWS)
        rows[0]["terms_snapshot"]["blake3"] = "cd" * 32
        out = run(rows, "nosnap")
        self.assertIn((rows[0]["src_id"], "terms_snapshot_missing"), rules(out))

    def test_digest_not_hex(self):
        rows = copy.deepcopy(ROWS)
        rows[5]["terms_snapshot"]["blake3"] = "xyz"
        out = run(rows, "nothex", verify=False)
        self.assertIn((rows[5]["src_id"], "terms_digest_invalid"), rules(out))

    def test_order_non_priority_before_last_priority(self):
        rows = copy.deepcopy(ROWS)
        rows.insert(2, rows.pop(30))  # a priority-2 row jumps in among TCEQ
        out = run(rows, "order", verify=False)
        self.assertTrue(any(r == "order" for _, r in rules(out)), out["rejections"])

    def test_order_cec_before_tceq(self):
        rows = copy.deepcopy(ROWS)
        rows = rows[12:21] + rows[:12] + rows[21:]
        out = run(rows, "order2", verify=False)
        self.assertIn("order", {r for _, r in rules(out)})

    def test_pp_while_tu(self):
        out = run(patched("planted_pp_while_tu.json"), "ppTu", verify=False)
        self.assertIn(("SRC:ST-25", "pp_while_tu"), rules(out))

    def test_cleared_rights_and_pp_not_in_same_change(self):
        out = run(patched("planted_rights_pp_split_change.json"), "split", verify=False)
        self.assertIn(("SRC:ST-01", "rights_pp_not_same_change"), rules(out))

    def test_cec_notice_missing_retrieval_date(self):
        out = run(patched("planted_cec_missing_retrieved.json"), "cecnotice1", verify=False)
        self.assertIn(("SRC:ST-01", "cleared_notice_missing"), rules(out))
        self.assertNotIn("SRC:ST-01", out["activation_eligible"])

    def test_cec_notice_missing_last_updated(self):
        out = run(patched("planted_cec_missing_last_updated.json"), "cecnotice2", verify=False)
        self.assertIn(("SRC:ST-01", "cleared_notice_missing"), rules(out))

    def test_non_cec_monitor_row_without_citation(self):
        out = run(patched("planted_tceq_no_citation.json"), "nocite", verify=False)
        self.assertIn(("SRC:ST-25", "cleared_notice_missing"), rules(out))
        self.assertNotIn("SRC:ST-25", out["activation_eligible"])

    def test_citation_only_cleared_without_counsel_opinion(self):
        out = run(patched("planted_cleared_no_opinion.json"), "noopinion", verify=False)
        self.assertIn(("SRC:ST-01", "cleared_without_counsel_opinion"), rules(out))

    def test_packet_drift_from_source(self):
        _, d = workfile("drift")
        pkt = os.path.join(d, "open_data_02.md")
        with open(pkt, "w") as fh:
            fh.write(od.render(PACKET, ROWS).replace("Ruling: Pending", "Ruling: Cleared", 1))
        out = run(ROWS, "drift2", packet=pkt, verify=False)
        self.assertIn(("packet", "packet_not_rendered_from_source"), rules(out))

    def test_default_not_internal(self):
        rows = copy.deepcopy(ROWS)
        rows[7]["fail_closed_default"] = "public"
        out = run(rows, "default", verify=False)
        self.assertIn((rows[7]["src_id"], "default_not_internal"), rules(out))

    def test_missing_decide_by(self):
        rows = copy.deepcopy(ROWS)
        rows[9]["decide_by"] = {}
        out = run(rows, "decide", verify=False)
        self.assertIn((rows[9]["src_id"], "decide_by_missing"), rules(out))


class HonestCleared(unittest.TestCase):
    """The honest controls for the planted cleared cases above: they must pass."""

    def test_cleared_cec_with_both_dates(self):
        out = run(patched("honest_cleared_cec.json"), "cecok", verify=False)
        self.assertEqual(out["verdict"], "accepted", out["rejections"])
        # a cleared CEC row has no §52.6 product, so it never becomes eligible for a public product by itself
        self.assertNotIn("SRC:ST-01", out["activation_eligible"])

    def test_cleared_tceq_with_citation(self):
        out = run(patched("honest_cleared_tceq.json"), "tceqok", verify=False)
        self.assertEqual(out["verdict"], "accepted", out["rejections"])
        self.assertIn("SRC:ST-25", out["activation_eligible"])
        self.assertEqual(out["pending"], 44)


class Cli(unittest.TestCase):
    @archived
    def test_check_exit_codes(self):
        script = os.path.join(HERE, "open_data_02.py")
        ok = subprocess.run([sys.executable, script, "check"], capture_output=True, text=True)
        self.assertEqual(ok.returncode, 0, ok.stderr)
        path, _ = workfile("cli")
        od.write_source(path, PACKET, [r for r in ROWS if r["src_id"] != "SRC:ST-30"])
        bad = subprocess.run([sys.executable, script, "check", "--source", path, "--packet", ""],
                             capture_output=True, text=True)
        self.assertEqual(bad.returncode, 1)
        self.assertIn("SRC:ST-30", bad.stderr)


if __name__ == "__main__":
    unittest.main(verbosity=2)
