#!/usr/bin/env python3
"""BD-019 tests: the watch-list readout check (§72.2 rule 3), standalone at WK0.

Every case runs the real check on the committed docs/delivery/watch_list.md or a copy of it with one planted defect
(text edits, or a planted entry block from tests/fixtures/bd_019/ in the Honeywell slot). Copies are written under
tests/.work/. The planted systems are fictional fixtures that exercise the fire rule; they are not claims about any
real system.

Run: python3 scripts/delivery/test_bd_019.py
"""
import json
import os
import re
import subprocess
import sys
import time
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import watch_list as wl  # noqa: E402

ROOT = wl.REPO
FIX = os.path.join(ROOT, "tests", "fixtures", "bd_019")
WORK = os.path.join(ROOT, "tests", ".work", f"bd019-{time.strftime('%Y%m%dT%H%M%S')}-{os.getpid()}")
HONEST = open(wl.DOC, encoding="utf-8").read()
# What is stored lies in the operator's archive, which a build host does not have.
archived = unittest.skipUnless(os.path.isdir(os.path.join(wl.intake(), "bd019")), "archive absent")
BLOCK = re.compile(r"```toml\n(.*?)```", re.S)
_n = [0]


def rules(out):
    return {(r["item"], r["rule"]) for r in out["rejections"]}


def names(out):
    return {r["rule"] for r in out["rejections"]}


def refresh_readout(text):
    """Recompute the readout's digest and aggregate verdict so only the planted entry's own rule is exercised."""
    entries, _ = wl.parse(text)
    agg = "fires" if any(e["verdict"] == "fires" for e in entries) else "does not fire"
    new = re.sub(r'entries_digest = "[0-9a-f]+"', f'entries_digest = "{wl.entries_digest(entries)}"', text)
    return re.sub(r'(\[readout\].*?verdict = )"[^"]+"', rf'\1"{agg}"', new, flags=re.S)


def swap_block(text, item_prefix, fixture):
    with open(os.path.join(FIX, fixture), encoding="utf-8") as fh:
        new = fh.read()
    for m in BLOCK.finditer(text):
        if f'item = "{item_prefix}' in m.group(1):
            return refresh_readout(text[:m.start(1)] + new + text[m.end(1):])
    raise AssertionError(item_prefix)


def cut_entry(text, item_prefix):
    for m in re.finditer(r"### [^\n]+\n\n[^\n]*\n\n```toml\n(.*?)```\n", text, re.S):
        if f'item = "{item_prefix}' in m.group(1):
            return refresh_readout(text[:m.start()] + text[m.end():])
    raise AssertionError(item_prefix)


def edit(text, old, new, count=1):
    assert old in text, old
    return text.replace(old, new, count)


class Honest(unittest.TestCase):
    def test_committed_list_passes(self):
        out = wl.check(HONEST)
        self.assertEqual(out["verdict"], "accepted", out["rejections"])
        self.assertEqual(out["entries"], 5)
        self.assertEqual(out["readout_verdict"], "does not fire")
        self.assertFalse(out["blocks_wk0_exit"])

    def test_five_named_items_each_with_claims_coverage_checked_utc_search_and_verdict(self):
        entries, readout = wl.parse(HONEST)
        self.assertEqual(len(entries), 5)
        for req in wl.REQUIRED:
            self.assertEqual(sum(req in e["item"] for e in entries), 1, req)
        for e in entries:
            self.assertTrue(e["claims"] and e["checked_utc"] and e["search"]["queries"] and e["search"]["cutoff_utc"])
            self.assertEqual(set(e["coverage"]) - {"note"}, {"P1", "P2", "P3"})
            self.assertEqual(e["verdict"], "does not fire")
            for c in e["claims"]:
                self.assertEqual(c["status"], "Assertion")
        self.assertEqual(readout["phase"], "WK0")

    def test_ops_only_system_does_not_fire(self):
        text = swap_block(HONEST, "Honeywell", "planted_ops_only_does_not_fire.toml")
        out = wl.check(text)
        self.assertEqual(out["verdict"], "accepted", out["rejections"])
        e = wl.parse(text)[0][0]
        self.assertFalse(e["fire_condition"]["sealed_scoring_contract"])
        self.assertTrue(e["fire_condition"]["multi_unit_assay_model"] and e["fire_condition"]["output_uncertainty"])
        self.assertEqual(wl.expected_verdict(e), "does not fire")

    def test_all_three_domains_evidenced_fires_consistently(self):
        text = swap_block(HONEST, "Honeywell", "planted_all_three_fires.toml")
        out = wl.check(text)
        self.assertEqual(out["verdict"], "accepted", out["rejections"])
        self.assertEqual(out["readout_verdict"], "fires")
        self.assertFalse(out["blocks_wk0_exit"])  # a firing list opens an ADR; the readout never blocks

    @archived
    def test_verify_pages_recomputes_stored_bytes(self):
        ok, bad = wl.verify_pages(HONEST, wl.intake())
        self.assertEqual(bad, [])
        self.assertEqual(len(ok), 10)  # 9 captured pages plus the stale BCG page

    def test_no_personal_or_absolute_paths(self):
        self.assertNotIn("/Us" + "ers/", HONEST)
        self.assertNotIn("/Vol" + "umes/", HONEST)
        self.assertIsNone(re.search(r"[\w.+-]+@[\w-]+\.[\w.]+", HONEST))


class Planted(unittest.TestCase):
    def test_entry_missing_checked_utc(self):
        out = wl.check(edit(HONEST, 'checked_utc = "2026-11-30T17:35:20Z"\nverdict', 'verdict'))
        self.assertIn("checked_utc_missing", names(out))

    def test_entry_missing_claims(self):
        entries, _ = wl.parse(HONEST)
        text = HONEST
        # remove the single AspenTech claim block
        m = re.search(r"\[\[claims\]\]\ntext = \"AspenTech describes.*?deployment = false\n\n", text, re.S)
        text = refresh_readout(text[:m.start()] + text[m.end():])
        out = wl.check(text)
        self.assertIn(("AspenTech AVA over Unified PIMS", "claims_missing"), rules(out))

    def test_named_system_missing_bcg(self):
        out = wl.check(cut_entry(HONEST, "BCG agentic optimizer"))
        self.assertIn(("BCG agentic optimizer", "watch_item_missing"), rules(out))
        self.assertIn("entry_count", names(out))

    def test_verdict_fires_with_a_flag_false(self):
        text = refresh_readout(edit(HONEST, 'verdict = "does not fire"', 'verdict = "fires"'))
        out = wl.check(text)
        self.assertIn("verdict_inconsistent", names(out))

    def test_verdict_does_not_fire_with_all_three_true(self):
        text = swap_block(HONEST, "Honeywell", "planted_all_three_marked_not_firing.toml")
        out = wl.check(text)
        self.assertIn(("Honeywell Forge Plant Cognition", "verdict_inconsistent"), rules(out))

    def test_operations_only_marked_fires(self):
        out = wl.check(swap_block(HONEST, "Honeywell", "planted_ops_only_marked_fires.toml"))
        self.assertIn(("Honeywell Forge Plant Cognition", "verdict_inconsistent"), rules(out))

    def test_sealed_true_without_evidence_for_each_domain(self):
        out = wl.check(swap_block(HONEST, "Honeywell", "planted_sealed_true_ops_only.toml"))
        self.assertIn(("Honeywell Forge Plant Cognition", "sealed_without_domain_evidence"), rules(out))

    def test_announcement_marked_as_deployment(self):
        text = refresh_readout(edit(HONEST, 'source_kind = "announcement"\nstatus = "Assertion"\ndeployment = false',
                                    'source_kind = "announcement"\nstatus = "Assertion"\ndeployment = true'))
        self.assertIn("announcement_marked_deployment", names(wl.check(text)))

    def test_claim_not_an_assertion(self):
        text = refresh_readout(edit(HONEST, 'status = "Assertion"', 'status = "Verified"'))
        self.assertIn("claim_not_assertion", names(wl.check(text)))

    def test_missing_search_cutoff_and_queries(self):
        text = refresh_readout(edit(HONEST, 'cutoff_utc = "', 'cutoff_x = "'))
        self.assertIn("search_cutoff_missing", names(wl.check(text)))

    def test_recheck_procedure_removed(self):
        self.assertIn("procedure_missing", names(wl.check(HONEST.replace("## Re-check procedure", "## Notes"))))

    def test_readout_digest_tamper(self):
        text = re.sub(r'entries_digest = "[0-9a-f]{64}"', 'entries_digest = "' + "0" * 64 + '"', HONEST)
        self.assertIn("readout_digest_mismatch", names(wl.check(text)))

    @archived
    def test_page_digest_tamper_detected_by_verify_pages(self):
        m = re.search(r'blake3 = "([0-9a-f]{64})"', HONEST)
        text = HONEST.replace(m.group(1), "ab" * 32, 1)
        ok, bad = wl.verify_pages(text, wl.intake())
        self.assertEqual(len(bad), 1)


class Cli(unittest.TestCase):
    def test_exit_codes(self):
        script = os.path.join(HERE, "watch_list.py")
        self.assertEqual(subprocess.run([sys.executable, script, "check"], capture_output=True).returncode, 0)
        os.makedirs(WORK, exist_ok=True)
        p = os.path.join(WORK, "bad.md")
        with open(p, "w", encoding="utf-8") as fh:
            fh.write(cut_entry(HONEST, "BCG agentic optimizer"))
        r = subprocess.run([sys.executable, script, "check", "--file", p], capture_output=True, text=True)
        self.assertEqual(r.returncode, 1)
        self.assertIn("watch_item_missing", r.stderr)
        r = subprocess.run([sys.executable, script, "readout"], capture_output=True, text=True)
        row = json.loads(r.stdout)
        self.assertEqual((row["phase"], row["verdict"]), ("WK0", "does not fire"))


if __name__ == "__main__":
    unittest.main(verbosity=2)
