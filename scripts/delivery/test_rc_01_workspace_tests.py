#!/usr/bin/env python3
"""RC-01: the workspace test runner reads libtest output correctly and never hides a failure."""
import json
import pathlib
import unittest

import workspace_tests as wt

KNOWN = json.loads((pathlib.Path(__file__).resolve().parents[1] / "e2e/rc_01_known_failures.json").read_text())["known"]
FAILED = """running 2 tests
test one::fits ... ok
test two::breaks ... FAILED

failures:

---- two::breaks stdout ----
assertion failed

failures:
    two::breaks

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.47s
"""


def row(crate, target, output, code):
    passed, failed, _, names = wt.tally(output, code)
    return {"crate": crate, "target": target, "passed": passed, "failed": failed, "failures": names}


class WorkspaceTests(unittest.TestCase):
    def test_counts_and_names_come_from_the_output(self):
        self.assertEqual(wt.tally(FAILED, 101), (1, 1, 0, ["two::breaks"]))
        self.assertEqual(wt.tally("test result: ok. 3 passed; 0 failed; 2 ignored; 0 measured", 0), (3, 0, 2, []))

    def test_a_crash_without_a_named_test_is_still_a_failure(self):
        crashed = row("forl-x", "bd_1", "running 4 tests\n", 134)
        self.assertEqual(wt.judge([crashed], KNOWN)[1], [("forl-x", "bd_1", "<exit without a named test>")])

    def test_a_new_failure_beside_a_known_one_is_outside_the_list(self):
        first = KNOWN[0]
        output = FAILED.replace("one::fits ... ok", f"{first['test']} ... FAILED")
        on_list, outside, _ = wt.judge([row(first["crate"], first["target"], output, 101)], KNOWN)
        self.assertEqual(on_list, [(first["crate"], first["target"], first["test"])])
        self.assertEqual(outside, [(first["crate"], first["target"], "two::breaks")])

    def test_the_same_test_name_in_another_binary_is_not_known(self):
        output = FAILED.replace("two::breaks", KNOWN[0]["test"])
        self.assertEqual(len(wt.judge([row("forl-x", "other", output, 101)], KNOWN)[1]), 1)

    def test_a_known_failure_that_passes_is_reported(self):
        good = row(KNOWN[0]["crate"], KNOWN[0]["target"], "test result: ok. 9 passed; 0 failed; 0 ignored;", 0)
        self.assertEqual(wt.judge([good], KNOWN)[2][0][:2], (KNOWN[0]["crate"], KNOWN[0]["target"]))

    def test_only_test_binaries_are_run(self):
        def message(test, executable):
            return json.dumps({"reason": "compiler-artifact", "executable": executable, "profile": {"test": test},
                               "manifest_path": "/w/crates/forl-x/Cargo.toml", "target": {"kind": ["test"], "name": "bd_1"}})
        lines = "\n".join((message(True, "/t/a"), message(False, "/t/b"), message(True, None), '{"reason":"build-finished"}'))
        self.assertEqual(wt.executables(lines), {"/t/a": ("forl-x", "test", "bd_1", "/w/crates/forl-x")})


if __name__ == "__main__":
    unittest.main()
