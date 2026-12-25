#!/usr/bin/env python3
"""RC-01: run every test binary and doc test of the workspace and compare the failures with a list of known ones.

  workspace_tests.py --commit SHA --known FILE --output ROWS.jsonl --logs DIR [--jobs N] [--parallel N] [--root DIR] [--before ROWS.jsonl]

`cargo test` runs one binary after another. This runs them side by side, each in its own package folder with the
variables that cargo sets, so the slowest binary decides the time. With the rows of an earlier run the slowest start first. A binary
that takes longer than half an hour is stopped, and has failed. One JSON row is written per binary and per doc-test
crate: commit, crate, target, kind, passed, failed, ignored, seconds, host, exit code, failing tests.

Exit 0: no failure outside the known list. Exit 8: at least one. Exit 5: the build failed, or there was nothing to run.
A known failure that now passes is printed, so that the list can shrink.
"""
import argparse
import concurrent.futures
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import time

LONGEST = 1800
RESULT = re.compile(r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored", re.M)


def executables(messages):
    """The test binaries in cargo's JSON messages: {executable: (crate, kind, target, package folder)}."""
    found = {}
    for line in messages.splitlines():
        if not line.startswith("{"):
            continue
        m = json.loads(line)
        if m.get("reason") == "compiler-artifact" and m.get("executable") and m["profile"]["test"]:
            folder = os.path.dirname(m["manifest_path"])
            found[m["executable"]] = (os.path.basename(folder), m["target"]["kind"][0], m["target"]["name"], folder)
    return found


def tally(output, code):
    """(passed, failed, ignored, failing test names) of one or more libtest runs."""
    sums = [sum(int(r[i]) for r in RESULT.findall(output)) for i in range(3)]
    names = set(re.findall(r"^test (.+?) \.\.\. FAILED$", output, re.M))
    for block in re.findall(r"^failures:\n((?:    \S.*\n)+)", output, re.M):
        names.update(line.strip() for line in block.splitlines())
    if code and not names:
        names.add("<exit without a named test>")
    return (*sums, sorted(names))


def judge(rows, known):
    """Split the failures into those on the known list and those outside it; also the known ones that passed."""
    failed = {(r["crate"], r["target"], t) for r in rows for t in r["failures"]}
    ran = {(r["crate"], r["target"]) for r in rows}
    listed = {(k["crate"], k["target"], k["test"]) for k in known}
    return sorted(failed & listed), sorted(failed - listed), sorted(k for k in listed - failed if k[:2] in ran)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--root", type=pathlib.Path, default=pathlib.Path(__file__).resolve().parents[2])
    parser.add_argument("--commit", required=True)
    parser.add_argument("--known", type=pathlib.Path, required=True)
    parser.add_argument("--output", type=pathlib.Path, required=True)
    parser.add_argument("--logs", type=pathlib.Path, required=True)
    parser.add_argument("--jobs", type=int, default=4)
    parser.add_argument("--parallel", type=int, default=4)
    parser.add_argument("--before", type=pathlib.Path)
    args = parser.parse_args(argv)
    known = json.loads(args.known.read_text(encoding="utf-8"))["known"]
    took = {}
    if args.before and args.before.exists():
        earlier = [json.loads(line) for line in args.before.read_text(encoding="utf-8").splitlines()]
        took = {(r["crate"], r["kind"], r["target"]): r["seconds"] for r in earlier}
    args.logs.mkdir(parents=True, exist_ok=True)
    cargo = shutil.which("cargo")
    env = dict(os.environ, FORL_SOURCE_COMMIT=args.commit)
    host = re.search(r"^host: (\S+)", subprocess.run(["rustc", "-vV"], cwd=args.root, capture_output=True,
                                                     text=True).stdout, re.M)

    with open(args.logs / "build.err", "w") as err:
        build = subprocess.run([cargo, "test", "--workspace", "--locked", "--no-run", "--message-format=json",
                                "-j", str(args.jobs)], cwd=args.root, env=env, stdout=subprocess.PIPE, stderr=err, text=True)
    binaries = executables(build.stdout)
    if build.returncode or not binaries:
        print(f"workspace_tests: build exit {build.returncode}, {len(binaries)} test binaries", file=sys.stderr)
        return 5

    def row(crate, kind, target, output, code, seconds):
        passed, failed, ignored, names = tally(output, code)
        (args.logs / f"{crate}.{kind}.{target}.log").write_text(output, encoding="utf-8")
        return {"commit": args.commit, "crate": crate, "kind": kind, "target": target, "passed": passed, "failed": failed,
                "ignored": ignored, "failures": names, "seconds": round(seconds, 1), "exit": code,
                "host": host[1] if host else "unknown"}

    def run_binary(item):
        exe, (crate, kind, target, folder) = item
        start = time.time()
        try:
            p = subprocess.run([exe], cwd=folder, env=dict(env, CARGO=cargo, CARGO_MANIFEST_DIR=folder, CARGO_PKG_NAME=crate),
                               stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace", timeout=LONGEST)
        except subprocess.TimeoutExpired:
            return row(crate, kind, target, f"stopped after {LONGEST} s\n", 124, time.time() - start)
        return row(crate, kind, target, p.stdout, p.returncode, time.time() - start)

    def run_docs(_):
        start = time.time()
        p = subprocess.run([cargo, "test", "--workspace", "--doc", "--locked", "--no-fail-fast", "-j", str(args.jobs)],
                           cwd=args.root, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace")
        return row("workspace", "doc", "doc-tests", p.stdout, p.returncode, time.time() - start)

    with concurrent.futures.ThreadPoolExecutor(args.parallel) as pool:
        docs = pool.submit(run_docs, None)
        # The slowest first; one that no earlier run knows may be slow too.
        order = sorted(binaries.items(), key=lambda x: (-took.get(x[1][:3], LONGEST), x[1]))
        rows = list(pool.map(run_binary, order)) + [docs.result()]
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text("".join(json.dumps(r, sort_keys=True) + "\n" for r in rows), encoding="utf-8")

    on_list, outside, now_pass = judge(rows, known)
    crates = {}
    for r in rows:
        c = crates.setdefault(r["crate"], [0, 0])
        c[0], c[1] = c[0] + r["passed"], c[1] + r["failed"]
    for crate, (passed, failed) in sorted(crates.items()):
        print(f"{crate:22} {passed:5} passed {failed:3} failed")
    for label, items in (("known", on_list), ("known, now passes", now_pass), ("OUTSIDE THE LIST", outside)):
        for item in items:
            print(f"{label}: {item[0]} {item[1]} {item[2]}")
    print(f"{len(rows)} runs, {sum(r['passed'] for r in rows)} passed, {sum(r['failed'] for r in rows)} failed, "
          f"{len(outside)} outside the known list")
    return 8 if outside else 0


if __name__ == "__main__":
    sys.exit(main())
