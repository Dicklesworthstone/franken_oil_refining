#!/usr/bin/env python3
"""Re-verify the closes made before `xtask lint close-reasons` existed (BD-022; P1 ruling S1 G01-4).

For each `[[pre_lint]]` row of registries/close_policy.toml, this script:
1. re-runs the row's registered check commands as they were at the record's commit, the last commit that touched the
   record ("resolve the cited check at the close commit"). The tree at that commit is extracted with `git archive` into
   a fresh work directory (tests/.work/bd022-reverify-<utc>-<pid>/, kept, never deleted) and the commands run there,
   with GIT_DIR pointing at this repository and GIT_WORK_TREE at the extracted tree, for checks that consult git.
   Output goes to a work file (or stdout is captured).
   A row may name inputs its record commit lacked (`overlay` pathspecs, taken from `overlay_commit`): the files are
   written into the tree before the commands run, and the result row says how many and from which commit. This exists
   for one defect class: inputs that were on the closing machine but not in git (the TSA certificates of BD-014 and
   BD-015, ignored by `*.pem` until 90d1d1e);
2. compares the reproduced record with the committed one, after dropping the row's `volatile` keys from each JSON object
   and keeping the first `rows` rows of a JSONL record;
3. writes one result row per bead to evidence/BD-022/pre_lint_reverify.jsonl.

`xtask lint close-reasons` reads those rows. A missing row, or a row whose reproduced digest differs from the recorded
one, is a finding naming the bead. A finding leads to a reopen through the normal process; the close is never edited.

The archive checks read the archive intakes outside git: set FORL_ARCHIVE_INTAKE and FORL_QUARANTINE_INTAKE. A command
whose variable is unset is recorded as `unavailable`, never as reproduced. The committed evidence is only read: every
command writes to the scratch directory.

Usage: python3 scripts/beads/reverify_pre_lint.py [--policy FILE] [--out FILE] [--only BD-nnn ...]
Exits: 0 every row reproduced; 8 a row did not reproduce or was unavailable; 2 malformed policy; 5 unreadable input.
"""

import argparse
import datetime
import itertools
import json
import os
import pathlib
import subprocess
import sys
import tomllib

SCHEMA = "forl.pre_lint_reverify.v1"


def b3(data: bytes) -> str:
    r = subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True)
    return r.stdout.decode().strip()


def canonical(obj, volatile):
    if isinstance(obj, dict):
        obj = {k: v for k, v in obj.items() if k not in volatile}
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def normalise(data: bytes, volatile, rows):
    """The canonical text of a JSON record, or of the first `rows` rows of a JSONL record."""
    text = data.decode("utf-8")
    if rows:
        lines = [ln for ln in text.splitlines() if ln.strip()][:rows]
        if len(lines) < rows:
            raise ValueError(f"record has {len(lines)} rows, the policy compares {rows}")
        return "\n".join(canonical(json.loads(ln), volatile) for ln in lines)
    return canonical(json.loads(text), volatile)


def expand(arg, out):
    if arg == "{out}":
        return out
    if arg.startswith("{env:") and arg.endswith("}"):
        name = arg[5:-1]
        val = os.environ.get(name)
        if not val:
            raise LookupError(name)
        return val
    return arg


def git(*args):
    return subprocess.run(["git", *args], capture_output=True, check=True).stdout


def tree_at(commit, scratch, name):
    """Extract the repository tree at `commit` into a fresh directory of the work dir (one per bead)."""
    dest = os.path.join(scratch, f"tree-{name}-{commit[:12]}")
    os.makedirs(dest)
    tar = git("archive", "--format=tar", commit)
    subprocess.run(["tar", "-x", "-C", dest], input=tar, check=True)
    return dest


def apply_overlay(tree, commit, pathspecs):
    """Write the files matching `pathspecs` at `commit` into `tree`; return their paths (none is a policy error)."""
    paths = []
    for spec in pathspecs:  # ls-tree takes no glob magic: list the literal prefix, then match the glob
        prefix = "/".join(itertools.takewhile(lambda s: not any(c in s for c in "*?["), spec.split("/")))
        names = git("ls-tree", "-r", "--name-only", "-z", commit, *(["--", prefix] if prefix else []))
        paths += [p for p in names.decode().split("\0") if p and pathlib.PurePosixPath(p).full_match(spec)]
    if not paths:
        raise ValueError(f"overlay {pathspecs} matches nothing at {commit}")
    for p in paths:
        dest = os.path.join(tree, p)
        os.makedirs(os.path.dirname(dest), exist_ok=True)
        with open(dest, "wb") as fh:
            fh.write(git("show", f"{commit}:{p}"))
    return paths


def reverify(row, scratch):
    bead, record = row["bead"], row["record"]
    volatile = set(row.get("volatile", []))
    rows = int(row.get("rows", 0))
    stdout_mode = row.get("output") == "stdout"
    expect = row.get("expect_exit", [0] * len(row["commands"]))
    res = {"schema": SCHEMA, "bead": bead, "record": record, "volatile": sorted(volatile), "rows": rows or None,
           "host_scope": "archive host", "utc": datetime.datetime.now(datetime.UTC).strftime("%Y-%m-%dT%H:%M:%SZ")}
    committed = open(record, "rb").read()
    res["recorded_blake3"] = b3(committed)
    commit = git("log", "-1", "--format=%H", "--", record).decode().strip()
    if not commit or git("show", f"{commit}:{record}") != committed:
        res.update(verdict="unavailable", detail="the working-tree record is not the committed one", exits=[])
        return res
    res["record_commit"] = commit
    cwd = tree_at(commit, scratch, bead)
    if row.get("overlay"):
        oc = git("rev-parse", "--verify", f"{row['overlay_commit']}^{{commit}}").decode().strip()
        paths = apply_overlay(cwd, oc, row["overlay"])
        res["overlay"] = {"commit": oc, "pathspecs": row["overlay"], "files": len(paths)}
    env = dict(os.environ, GIT_DIR=os.path.abspath(".git"), GIT_WORK_TREE=cwd,
               **{k: str(v) for k, v in row.get("env", {}).items()})
    res["recorded_norm_blake3"] = b3(normalise(committed, volatile, rows).encode())
    out = os.path.join(scratch, bead.replace("/", "_") + ".out")
    exits = []
    captured = b""
    for argv in row["commands"]:
        try:
            cmd = [expand(a, out) for a in argv]
        except LookupError as e:
            res.update(verdict="unavailable", detail=f"environment variable {e.args[0]} is not set", exits=exits)
            return res
        p = subprocess.run(cmd, capture_output=True, timeout=3600, cwd=cwd, env=env)
        exits.append(p.returncode)
        captured += p.stdout
    res["exits"] = exits
    if exits != list(expect):
        res.update(verdict="exit_mismatch", detail=f"exits {exits}, expected {list(expect)}")
        return res
    produced = captured if stdout_mode else open(out, "rb").read()
    try:
        res["reproduced_norm_blake3"] = b3(normalise(produced, volatile, rows).encode())
    except (ValueError, json.JSONDecodeError) as e:
        res.update(verdict="drift", detail=f"reproduced record does not parse: {e}")
        return res
    same = res["reproduced_norm_blake3"] == res["recorded_norm_blake3"]
    res["verdict"] = "reproduced" if same else "drift"
    res["detail"] = "the re-run reproduces the committed record" if same else "the re-run differs from the committed record"
    if "overlay" in res:
        o = res["overlay"]
        res["detail"] += f", with {o['files']} input files the record commit lacked, taken from {o['commit'][:12]}"
    return res


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--policy", default="registries/close_policy.toml")
    ap.add_argument("--out", default="evidence/BD-022/pre_lint_reverify.jsonl")
    ap.add_argument("--only", nargs="*", default=None, help="re-verify only these beads (the output then holds only them)")
    a = ap.parse_args(argv)
    try:
        with open(a.policy, "rb") as f:
            policy = tomllib.load(f)
    except OSError as e:
        print(f"reverify_pre_lint: unreadable policy: {e}", file=sys.stderr)
        return 5
    except tomllib.TOMLDecodeError as e:
        print(f"reverify_pre_lint: malformed policy: {e}", file=sys.stderr)
        return 2
    rows = policy.get("pre_lint", [])
    if a.only:
        rows = [r for r in rows if r["bead"] in a.only]
    results = []
    utc = datetime.datetime.now(datetime.UTC).strftime("%Y%m%dT%H%M%SZ")
    scratch = os.path.abspath(os.path.join("tests", ".work", f"bd022-reverify-{utc}-{os.getpid()}"))
    os.makedirs(scratch)
    print(f"reverify_pre_lint: work dir {scratch} (kept)", file=sys.stderr)
    for row in rows:
        try:
            results.append(reverify(row, scratch))
        except OSError as e:
            print(f"reverify_pre_lint: {row['bead']}: unreadable: {e}", file=sys.stderr)
            return 5
        except (ValueError, KeyError, subprocess.CalledProcessError) as e:
            print(f"reverify_pre_lint: {row['bead']}: malformed policy row: {e}", file=sys.stderr)
            return 2
        r = results[-1]
        print(f"{r['bead']}: {r['verdict']} ({r.get('detail', '')})", file=sys.stderr)
    os.makedirs(os.path.dirname(os.path.abspath(a.out)), exist_ok=True)
    with open(a.out, "w", encoding="utf-8") as f:
        for r in sorted(results, key=lambda r: r["bead"]):
            f.write(json.dumps(r, sort_keys=True, ensure_ascii=False) + "\n")
    bad = [r["bead"] for r in results if r["verdict"] != "reproduced"]
    print(json.dumps({"rows": len(results), "reproduced": len(results) - len(bad), "not_reproduced": bad}))
    return 8 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
