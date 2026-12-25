#!/usr/bin/env python3
"""RC-03.2: the nightly run names what is red, what changed, what the owner's records gained and what the host lacks."""
import contextlib
import io
import json
import os
import pathlib
import subprocess
import tempfile
import unittest

import nightly

ME = {"GIT_AUTHOR_NAME": "n", "GIT_AUTHOR_EMAIL": "n@localhost", "GIT_COMMITTER_NAME": "n", "GIT_COMMITTER_EMAIL": "n@localhost"}


def row(target, passed=3, ignored=0, failures=(), code=0):
    return {"crate": "forl-x", "kind": "test", "target": target, "passed": passed, "ignored": ignored, "failures": list(failures), "exit": code}


class Pure(unittest.TestCase):
    def test_a_missing_tool_or_module_is_named(self):
        self.assertEqual(nightly.missing(("git", "no-such-tool"), ("json", "no_such_module")), ["no-such-tool", "no_such_module"])

    def test_a_change_is_red_gone_or_mended_and_a_new_good_unit_is_none(self):
        before = {"rust a": "ok", "rust b": "fails: x", "rust c": "ok", "rust d": "ok"}
        now = {"rust a": "fails: y", "rust b": "ok", "rust c": "ok", "rust e": "ok", "rust f": "exit 1", "python g": "ok, 2 skipped"}
        self.assertEqual(nightly.changes(before, now), [("rust a", "ok", "fails: y"), ("rust b", "fails: x", "ok"), ("rust d", "ok", "gone"),
                                                        ("rust f", "new", "exit 1")])

    def test_an_owners_record_a_slow_entry_and_a_replaced_test_are_news(self):
        diff = ("--- a/registries/owner_rulings.toml\n+++ b/registries/owner_rulings.toml\n@@ -3,0 +4,2 @@\n+# a remark\n+id = \"ADR-031\"\n"
                "--- a/xtask/push_gate.toml\n+++ b/xtask/push_gate.toml\n@@ -9 +9 @@\n-old = 1\n+\"forl-x/slow\" = \"why\"\n")
        self.assertEqual(nightly.news(diff, "Rename a test\n\nreplaces-test: a::b => a::c\n"),
                         ['registries/owner_rulings.toml: id = "ADR-031"', 'xtask/push_gate.toml: "forl-x/slow" = "why"', "replaces-test: a::b => a::c"])

    def test_a_suite_that_names_the_linux_folder_is_reported(self):
        # Written in two parts, or this suite would report itself.
        planted = 'tempfile.TemporaryDirectory(dir="/dev' + '/shm")'
        self.assertEqual(nightly.unportable({"a.py": planted, "b.py": "tempfile.TemporaryDirectory()"}), ["a.py"])

    def test_a_suite_is_good_only_if_it_ran_tests_and_ended_well_and_its_skipped_tests_are_counted(self):
        ends = [nightly.verdict_of_suite(*end) for end in ((0, "Ran 3 tests in 1s\n\nOK"), (0, "Ran 0 tests in 0s\n\nNO TESTS RAN"), (5, "Ran 0 tests"),
                                                          (1, "skipped 'archive absent'\nRan 3 tests\nFAILED (skipped=1)"),
                                                          (0, "Ran 3 tests in 1s\n\nOK (skipped=2)"), ("after 1800 s", ""), (0, ""))]
        self.assertEqual(ends, ["ok", "no tests", "exit 5", "exit 1", "ok, 2 skipped", "exit after 1800 s", "no tests"])
        self.assertEqual([nightly.good(end) for end in ends], [True, False, False, False, True, False, False])

    def test_a_program_is_red_if_a_test_fails_or_if_it_ends_otherwise(self):
        ends = [nightly.verdict_of_program(r) for r in (row("a"), row("a", failures=["t"], code=101), row("a", code=134))]
        self.assertEqual(ends, ["ok", "fails: t", "exit 134"])

    def test_an_hour_is_slow_when_it_takes_more_than_a_tenth_longer_than_the_best(self):
        best = {"a": 100.0, "b": 100.0, "c": 100.0}
        self.assertEqual(nightly.slower(best, {"a": 110.0, "b": 112.0, "c": 50.0, "new": 900.0}), {"b": "12% over the best, 112 us"})

    def test_the_unoptimised_night_names_each_other_end(self):
        optimised = [row("a"), row("b"), row("c"), row("d")]
        plain = [row("a"), row("b", passed=2, failures=["t"], code=101), row("c", passed=2, ignored=1)]
        self.assertEqual([line.split(":")[0] for line in nightly.differ(plain, optimised)], ["forl-x/test/b", "forl-x/test/c", "forl-x/test/d"])


class Fixture(unittest.TestCase):
    """A small history with a stand-in for cargo, which answers like `xtask prepush --receipts`."""

    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="forl-nightly-")
        self.addCleanup(temp.cleanup)
        self.top = pathlib.Path(temp.name)
        self.root, self.folder, tools = self.top / "clone", self.top / "night", self.top / "tools"
        (self.root / "xtask").mkdir(parents=True)
        (self.root / "registries").mkdir()
        tools.mkdir()
        cargo = tools / "cargo"
        cargo.write_text('#!/bin/sh\necho "$*" >> "$ANSWER.calls"\ncat "$ANSWER"\n')
        cargo.chmod(0o755)
        self.old = dict(os.environ)
        self.addCleanup(lambda: (os.environ.clear(), os.environ.update(self.old)))
        os.environ.update(ME, PATH=f"{tools}:{os.environ['PATH']}", ANSWER=str(self.top / "answer"))
        self.git("init", "-q")
        (self.root / nightly.GATE).write_text("[slow]\n")
        self.commit("the gate")

    def git(self, *args):
        return subprocess.run(["git", "-C", str(self.root), *args], capture_output=True, text=True, check=True).stdout.strip()

    def commit(self, message):
        self.git("add", "-A")
        self.git("commit", "-q", "--allow-empty", "-m", message)
        return self.git("rev-parse", "HEAD")

    def answer(self, *rows):
        (self.top / "answer").write_text("".join(json.dumps(r) + "\n" for r in rows))

    def night(self, *args):
        out = io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(io.StringIO()):
            code = nightly.main([str(self.folder), "--root", str(self.root), *args])
        return code, out.getvalue()

    def test_a_commit_without_a_receipt_and_one_that_waits_too_long_are_red(self):
        ids = [self.commit(f"no-bead: {n}") for n in range(3)]
        answers = [{"commit": ids[0], "verdict": "none", "finding": True, "hours": 1}, {"commit": ids[1], "verdict": "open", "finding": True, "hours": 30},
                   {"commit": ids[2], "verdict": "pass", "finding": False, "hours": 1}]
        self.answer(*answers)
        code, out = self.night("--only", "receipts")
        self.assertEqual(code, 8, out)
        self.assertIn(f"receipt {ids[0][:12]}: no receipt", out)
        self.assertIn(f"receipt {ids[1][:12]}: open for 30 hours", out)
        self.assertNotIn(f"receipt {ids[2][:12]}", out)

    def test_a_commit_that_nobody_looked_up_is_red(self):
        self.commit("no-bead: one")
        self.answer()
        code, out = self.night("--only", "receipts")
        self.assertEqual((code, "not every commit was looked up" in out), (8, True), out)

    def test_a_part_beyond_the_budget_does_not_run_and_is_red(self):
        self.answer()
        code, out = self.night("--only", "receipts,stall", "--core-hours", "-1")
        self.assertEqual(code, 8)
        self.assertIn("stall: not run", out)

    def test_the_plants_checks_run_with_their_option_and_one_that_fails_is_red(self):
        folder = self.root / "scripts/plant"
        folder.mkdir(parents=True)
        (self.root / "scripts/e2e").mkdir()
        # Each stand-in ends well only if it was called as it should be.
        ends = 'import sys\nsys.exit(sys.argv[1:] != ["--check"])\n'
        for name, text in {"good_reference.py": ends, "bad_reference.py": 'import sys\nsys.exit("--check" in sys.argv and 3)\n',
                           "writer_reference.py": "raise SystemExit(4)\n", "check_labels.py": ""}.items():
            (folder / name).write_text(text)
        (self.root / "scripts/e2e/rc_33_crude_day.sh").write_text('echo day > "$1"\n')
        self.commit("no-bead: the plant's checks")
        code, out = self.night("--only", "plant")
        self.assertEqual(code, 8, out)
        tally = json.loads(next(self.folder.glob("*-*.json")).read_text())
        self.assertEqual({unit: end for unit, end in tally["results"].items() if unit.startswith("plant ")},
                         {"plant good_reference.py --check": "ok", "plant bad_reference.py --check": "exit 3", "plant check_labels.py": "ok",
                          "plant check_labels.py --self-test": "ok", "plant a day from crude": "ok"})
        self.assertTrue((self.folder / "crude-day").exists())
        self.assertIn("check_figures.py did not run", out)

    def test_an_hour_is_held_against_the_best_on_this_host_until_the_table_of_its_digests_changes(self):
        table = self.root / nightly.HOUR_COST
        table.parent.mkdir(parents=True)
        table.write_text("small 0 1 1 first table\n")
        self.commit("no-bead: the table")
        sizes = [(size, releases) for size in ("small", "middle", "large") for releases in (0, 365)]

        def timed(slow=1.0, hours=6):
            rows = [{"kind": "time", "size": size, "releases": releases, "median_us": 100.0} for size, releases in sizes[:hours]]
            rows[-1]["median_us"] = 100.0 * slow
            self.answer(*rows)
            calls = pathlib.Path(f"{self.top / 'answer'}.calls")
            calls.write_text("")
            code, out = self.night("--only", "speed")
            return code, len(calls.read_text().splitlines()), "speed large after 365 releases" in out, out

        self.assertEqual(timed()[:3], (0, 5, False))
        self.assertEqual(timed(slow=1.09)[:3], (0, 5, False))
        code, rounds, named, out = timed(slow=1.2)
        self.assertEqual((code, rounds, named), (8, 20, True), out)
        self.assertIn("20% over the best, 120 us", out)
        # A slow night is no new best, and neither is one within the limit: many small steps do not add up unseen.
        self.assertEqual(timed(slow=1.12)[:3], (8, 20, True))
        self.assertEqual(timed(slow=0.9)[:3], (0, 5, False))
        self.assertEqual(timed(slow=1.0)[:3], (8, 20, True))
        table.write_text("small 0 1 2 a longer record, for a reason\n")
        self.commit("no-bead: more to digest")
        self.assertEqual(timed(slow=1.2)[:3], (0, 5, False))
        self.assertEqual(timed(hours=5)[:2], (8, 1))

    def test_a_dirty_clone_a_commit_without_a_gate_and_a_wrong_part_give_no_tally(self):
        (self.root / "stray").touch()
        self.assertEqual(self.night("--only", "stall")[0], 5)
        (self.root / "stray").unlink()
        self.assertEqual(self.night("--only", "stool")[0], 9)
        self.assertEqual(self.night("--plain")[0], 5)
        self.git("rm", "-q", nightly.GATE)
        self.git("commit", "-q", "--amend", "-m", "no gate", "--allow-empty")
        self.assertEqual(self.night("--only", "stall")[0], 5)


if __name__ == "__main__":
    unittest.main()
