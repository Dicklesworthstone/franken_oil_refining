#!/usr/bin/env python3
"""Tests for scripts/beads/reverify_pre_lint.py (BD-022 pre-lint re-verification; P1 ruling S1 G01-4).

Each test builds a small git repository under tests/.work/ (kept, never deleted) with a standalone check, its committed
record and a policy, then runs the real script there. No mocks: real git, a real subprocess per check.

Run: python3 scripts/beads/test_reverify_pre_lint.py
"""

import datetime as dt
import json
import os
import subprocess
import sys
import unittest

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
SCRIPT = os.path.join(ROOT, "scripts", "beads", "reverify_pre_lint.py")
WORK = os.path.join(ROOT, "tests", ".work", f"bd022-reverify-test-{dt.datetime.now(dt.timezone.utc):%Y%m%dT%H%M%SZ}-{os.getpid()}")
_n = [0]

# The fixture check: reads data.txt (in git), the intake file named by FIX_INTAKE when set (outside git) and, when
# --need-pem is given, cert.pem (which the repository ignores, like the TSA certificates before 90d1d1e).
CHECK = r'''import argparse, datetime, json, os, sys
ap = argparse.ArgumentParser(); ap.add_argument("--output"); ap.add_argument("--need-pem", action="store_true")
ap.add_argument("--intake"); a = ap.parse_args()
data = open("data.txt").read()
extra = open(os.path.join(a.intake, "input.txt")).read() if a.intake else ""
if a.need_pem and not os.path.exists("cert.pem"):
    print("cert.pem missing", file=sys.stderr); sys.exit(5)
rec = {"check": "fixture check", "exit": 0, "problems": [], "chars": len(data) + len(extra),
       "utc": datetime.datetime.now(datetime.timezone.utc).isoformat()}
open(a.output, "w").write(json.dumps(rec, sort_keys=True, indent=1) + "\n")
'''


def sh(cwd, *args, env=None):
    p = subprocess.run(list(args), cwd=cwd, capture_output=True, text=True, env=env)
    if p.returncode:
        raise AssertionError(f"{args} failed: {p.stderr}")
    return p.stdout


def git(cwd, *args):
    env = dict(os.environ, GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL="/dev/null")
    env.pop("GIT_DIR", None)
    env.pop("GIT_WORK_TREE", None)
    return sh(cwd, "git", "-c", "user.name=BD-022 fixture", "-c", "user.email=fixture@invalid", "-c",
              "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null", *args, env=env)


class Repo:
    """A repository holding the fixture check, its record (made by running the check) and a policy."""

    def __init__(self, check_args=(), intake=None, pem=False):
        _n[0] += 1
        self.d = os.path.join(WORK, f"case-{_n[0]:02d}")
        os.makedirs(os.path.join(self.d, "evidence", "BD-990"))
        git(self.d, "init", "-q", "-b", "main")
        self.write(".gitignore", "*.pem\ntests/.work/\n")
        self.write("check.py", CHECK)
        self.write("data.txt", "the committed check input\n")
        if pem:
            self.write("cert.pem", "-----BEGIN CERTIFICATE-----\nZml4dHVyZQ==\n-----END CERTIFICATE-----\n")
        self.args = ["python3", "check.py", *check_args, "--output"]
        env = dict(os.environ, FIX_INTAKE=intake) if intake else None
        cmd = [a.replace("{env:FIX_INTAKE}", intake or "") for a in self.args]
        sh(self.d, *cmd, "evidence/BD-990/check_output.json", env=env)
        git(self.d, "add", "-A")
        git(self.d, "commit", "-q", "-m", "close BD-990 with its record")
        self.record_commit = git(self.d, "rev-parse", "HEAD").strip()

    def write(self, rel, text):
        p = os.path.join(self.d, rel)
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with open(p, "w", encoding="utf-8") as fh:
            fh.write(text)

    def policy(self, expect=(0,), extra=""):
        cmd = json.dumps(self.args + ["{out}"])
        self.write("policy.toml", f'schema = "forl.close_policy.v1"\n\n[[pre_lint]]\nbead = "BD-990"\n'
                                  f'record = "evidence/BD-990/check_output.json"\nvolatile = ["utc"]\n'
                                  f'expect_exit = {json.dumps(list(expect))}\ncommands = [{cmd}]\n{extra}')

    def run(self, env=None):
        e = dict(os.environ)
        e.pop("FIX_INTAKE", None)
        e.update(env or {})
        p = subprocess.run([sys.executable, SCRIPT, "--policy", "policy.toml", "--out", "out.jsonl"], cwd=self.d,
                           capture_output=True, text=True, env=e)
        rows = []
        if os.path.exists(os.path.join(self.d, "out.jsonl")):
            with open(os.path.join(self.d, "out.jsonl"), encoding="utf-8") as fh:
                rows = [json.loads(ln) for ln in fh if ln.strip()]
        print(json.dumps({"bead": "BD-022", "test": self.id_hint, "exit": p.returncode,
                          "verdicts": [r["verdict"] for r in rows], "stderr": p.stderr.splitlines()[-3:]}))
        return p.returncode, rows, p.stderr

    id_hint = ""


class Reverify(unittest.TestCase):
    def setUp(self):
        Repo.id_hint = self.id()

    def test_reproduces_at_the_record_commit(self):
        r = Repo()
        r.policy()
        code, rows, _ = r.run()
        self.assertEqual(code, 0)
        self.assertEqual(rows[0]["verdict"], "reproduced")
        self.assertEqual(rows[0]["record_commit"], r.record_commit)
        self.assertEqual(rows[0]["recorded_norm_blake3"], rows[0]["reproduced_norm_blake3"])
        b3 = subprocess.run(["b3sum", "--no-names", os.path.join(r.d, "evidence/BD-990/check_output.json")],
                            capture_output=True, text=True, check=True).stdout.strip()
        self.assertEqual(rows[0]["recorded_blake3"], b3)

    def test_a_later_change_to_the_check_is_not_what_runs(self):
        """The check runs as it was at the record commit, not as it is now."""
        r = Repo()
        r.write("check.py", CHECK.replace('"exit": 0', '"exit": 0, "new_field": 1'))
        git(r.d, "commit", "-q", "-am", "change the check after the close")
        r.policy()
        code, rows, _ = r.run()
        self.assertEqual((code, rows[0]["verdict"]), (0, "reproduced"))

    def test_changed_input_outside_git_is_drift(self):
        intake = os.path.join(WORK, f"intake-{_n[0] + 1}")
        os.makedirs(intake)
        with open(os.path.join(intake, "input.txt"), "w") as fh:
            fh.write("intake as captured\n")
        r = Repo(check_args=["--intake", "{env:FIX_INTAKE}"], intake=intake)
        r.policy()
        code, rows, _ = r.run({"FIX_INTAKE": intake})
        self.assertEqual((code, rows[0]["verdict"]), (0, "reproduced"))
        with open(os.path.join(intake, "input.txt"), "a") as fh:
            fh.write("a byte the capture never had\n")
        code, rows, _ = r.run({"FIX_INTAKE": intake})
        self.assertEqual((code, rows[0]["verdict"]), (8, "drift"))
        self.assertNotEqual(rows[0]["recorded_norm_blake3"], rows[0]["reproduced_norm_blake3"])

    def test_unset_intake_is_unavailable_never_reproduced(self):
        intake = os.path.join(WORK, f"intake-{_n[0] + 1}")
        os.makedirs(intake)
        with open(os.path.join(intake, "input.txt"), "w") as fh:
            fh.write("intake\n")
        r = Repo(check_args=["--intake", "{env:FIX_INTAKE}"], intake=intake)
        r.policy()
        code, rows, _ = r.run()
        self.assertEqual((code, rows[0]["verdict"]), (8, "unavailable"))
        self.assertIn("FIX_INTAKE", rows[0]["detail"])

    def test_unexpected_exit_is_exit_mismatch(self):
        r = Repo()
        r.policy(expect=(3,))
        code, rows, _ = r.run()
        self.assertEqual((code, rows[0]["verdict"]), (8, "exit_mismatch"))

    def test_input_missing_from_git_fails_until_overlaid(self):
        """The TSA-certificate case: an ignored input breaks the re-run; an overlay from a later commit repairs it."""
        r = Repo(check_args=["--need-pem"], pem=True)
        r.policy()
        code, rows, _ = r.run()
        self.assertEqual((code, rows[0]["verdict"]), (8, "exit_mismatch"))
        self.assertEqual(rows[0]["exits"], [5])
        git(r.d, "add", "-f", "cert.pem")
        git(r.d, "commit", "-q", "-m", "commit the certificate the ignore rule hid")
        fix = git(r.d, "rev-parse", "HEAD").strip()
        r.policy(extra=f'overlay_commit = "{fix}"\noverlay = ["*.pem"]\n')
        code, rows, _ = r.run()
        self.assertEqual((code, rows[0]["verdict"]), (0, "reproduced"))
        self.assertEqual(rows[0]["overlay"], {"commit": fix, "pathspecs": ["*.pem"], "files": 1})
        self.assertIn("1 input files the record commit lacked", rows[0]["detail"])

    def test_overlay_matching_nothing_is_a_malformed_row(self):
        r = Repo()
        r.policy(extra=f'overlay_commit = "{r.record_commit}"\noverlay = ["nowhere/**/*.pem"]\n')
        code, _, err = r.run()
        self.assertEqual(code, 2)
        self.assertIn("matches nothing", err)

    def test_working_tree_record_that_is_not_committed_is_unavailable(self):
        r = Repo()
        r.policy()
        with open(os.path.join(r.d, "evidence/BD-990/check_output.json"), "a") as fh:
            fh.write(" ")
        code, rows, _ = r.run()
        self.assertEqual((code, rows[0]["verdict"]), (8, "unavailable"))

    def test_malformed_and_unreadable_policy(self):
        r = Repo()
        r.write("policy.toml", "schema = [unterminated\n")
        self.assertEqual(r.run()[0], 2)
        os.rename(os.path.join(r.d, "policy.toml"), os.path.join(r.d, "policy.toml.moved"))
        self.assertEqual(r.run()[0], 5)


if __name__ == "__main__":
    unittest.main(verbosity=2)
