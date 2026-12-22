#!/usr/bin/env python3
"""RC-15.1: the document check passes on this tree and reports planted faults."""
import contextlib
import io
import json
import pathlib
import shutil
import tempfile
import unittest

import docs_truth

ROOT = pathlib.Path(__file__).resolve().parents[2]


class DocsTruth(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="forl-docs-truth-")
        self.addCleanup(temp.cleanup)
        self.root = pathlib.Path(temp.name)
        # A small stand-in repository: real documents and registries, and an empty file for every path they name.
        for name in (*docs_truth.DOCS, docs_truth.RAISERS, ".beads/issues.jsonl", "registries/gates.toml",
                     "forecasts/wk0/wpsr_releases.jsonl"):
            target = self.root / name
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, target)
        receipt = self.root / "evidence/BD-028/dsr-aarch64/B-aarch64-apple-darwin.log"
        receipt.parent.mkdir(parents=True)
        receipt.touch()
        for name in docs_truth.DOCS:
            for _, path in docs_truth.paths((ROOT / name).read_text(encoding="utf-8")):
                source, target = ROOT / path, self.root / path
                if source.is_dir():
                    target.mkdir(parents=True, exist_ok=True)
                elif source.exists() and not target.exists():
                    target.parent.mkdir(parents=True, exist_ok=True)
                    target.touch()

    def run_check(self, root=None):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = docs_truth.main(["--statements", "--root", str(root or self.root),
                                    "--output", str(self.root / "out/record.json")])
        record = json.loads((self.root / "out/record.json").read_text(encoding="utf-8"))
        self.assertEqual((record["check"], record["exit"]), ("docs statement check", code))
        self.assertEqual(record["problems"], [r for r in record["rows"] if r["verdict"] == "fail"])
        return code, out.getvalue(), record["rows"]

    def change(self, name, old, new):
        path = self.root / name
        text = path.read_text(encoding="utf-8")
        self.assertIn(old, text)
        path.write_text(text.replace(old, new), encoding="utf-8")

    def test_the_repository_passes(self):
        code, out, rows = self.run_check(ROOT)
        self.assertEqual(code, 0, out)
        self.assertGreater(len(rows), 50)

    def test_the_stand_in_passes_before_any_fault_is_planted(self):
        code, out, _ = self.run_check()
        self.assertEqual(code, 0, out)

    def test_a_wrong_count_of_open_refusal_sites_is_reported(self):
        self.change("README.md", "It passes on the live tree since", "It fails on the live tree: on 2026-12-22 it reported 25 sites, before")
        code, out, _ = self.run_check()
        self.assertEqual(code, 8)
        self.assertIn("lint refusals: the open sites", out)

    def test_a_missing_path_is_reported_with_its_line(self):
        self.change("AGENTS.md", "`registries/gates.toml`", "`registries/no_such_table.toml`")
        code, out, rows = self.run_check()
        self.assertEqual(code, 8)
        self.assertIn("path registries/no_such_table.toml", out)
        self.assertTrue(any(r["verdict"] == "fail" and r["line"] > 0 for r in rows))

    def test_a_missing_path_is_allowed_only_where_the_text_says_so(self):
        with open(self.root / "AGENTS.md", "a", encoding="utf-8") as doc:
            doc.write("\n\n`registries/later.toml` arrives with BD-196.\n")
        self.assertEqual(self.run_check()[0], 0)
        with open(self.root / "AGENTS.md", "a", encoding="utf-8") as doc:
            doc.write("\n\n\nRead `registries/later_still.toml` first.\n")
        self.assertEqual(self.run_check()[0], 8)

    def test_each_old_false_statement_is_reported_if_it_returns(self):
        original = (self.root / "README.md").read_text(encoding="utf-8")
        for sentence in ("None of these beads is closed yet.", "None has resolved yet, and no score is published;",
                         "It fails on the live tree: at 93 sites", "No aarch64 receipt exists yet",
                         "BD-031, BD-023 and BD-002 block it", "until BD-086 creates `registries/gates.toml`"):
            (self.root / "README.md").write_text(original + "\n" + sentence + "\n", encoding="utf-8")
            self.assertEqual(self.run_check()[0], 8, sentence)

    def test_the_status_paragraph_cannot_be_dropped(self):
        self.change("README.md", "nothing is calibrated", "results are ready")
        self.assertEqual(self.run_check()[0], 8)

    def test_an_unreadable_input_is_not_a_pass(self):
        (self.root / "registries/gates.toml").unlink()
        with contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(docs_truth.main(["--statements", "--root", str(self.root)]), 5)


if __name__ == "__main__":
    unittest.main()
