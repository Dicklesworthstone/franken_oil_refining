#!/usr/bin/env python3
"""Check a table of acceptance criteria against the tracker, the tests and a test run (RC-13.2, RC-13.3).

    criterion_tables.py check TABLE --crates a,b [--issues FILE] [--suite LOG]...
    criterion_tables.py rows TABLE --crates a,b [--issues FILE]
    criterion_tables.py todo --crates a,b [--issues FILE]

A table has one row for each criterion of each bead that carries one of the crate labels, tab-separated:

    bead  number  verdict  tests  note

`number` counts the `- [ ]` items of the bead's acceptance criteria from 1. `verdict` is one of
  met      every clause is asserted by the tests that are named
  partly   some clauses are; the note says which are not
  missing  no test asserts any of it; the note may say what code there is
  waits    the code is there and tested, and only evidence, an oracle or an owner is missing; the note says which
  closed   the bead is closed; its close record has the evidence
`tests` is a list of CRATE/TARGET::NAME, separated by spaces, and may be empty for `missing` and `closed`. NAME is the test's path in its target.

`check` finds: a bead or criterion without a row, a row for something that is not there, a verdict without the tests or note that it needs, a
test that is not in the source, and, with --suite, a test that did not pass in that run of `cargo test`. It prints a summary, and ends with 0,
or with 8 if there are findings. `rows` prints each row as a line of JSON, with the commit that last wrote the head of each test. `todo` prints rows for all criteria, with `closed` filled in and the others left open."""
import argparse
import collections
import json
import pathlib
import re
import subprocess
import sys

VERDICTS = ("met", "partly", "missing", "waits", "closed")
ITEM = re.compile(r"^- \[[ xX]\]", re.M)


def beads(issues, crates):
    """Every bead with one of the labels: its status and the number of its criteria."""
    labels = {f"crate:forl-{crate}" for crate in crates}
    found = {}
    for line in issues.read_text(encoding="utf-8").splitlines():
        issue = json.loads(line)
        if issue["status"] != "tombstone" and labels & set(issue.get("labels") or []):
            found[issue.get("external_ref") or issue["id"]] = (issue["status"], len(ITEM.findall(issue.get("acceptance_criteria") or "")))
    return found


def passed(logs):
    """CRATE/TARGET::NAME of every test that passed. A log is the output of `cargo test`, whose `Running` line names file and binary."""
    good = set()
    for log in logs:
        target = None
        for line in log.read_text(encoding="utf-8", errors="replace").splitlines():
            running = re.match(r"\s+Running (?:unittests )?\S+ \((\S+)\)", line)
            if running:
                target = re.sub(r"-[0-9a-f]+$", "", pathlib.Path(running[1]).name)
            result = re.match(r"test (\S+)(?: - should panic)? \.\.\. ok", line)
            if result and target:
                good.add((target, result[1]))
    return good


def find(root, test):
    """The file and line of CRATE/TARGET::NAME, or what is wrong with it. A target may have modules in a folder of its name."""
    parts = re.fullmatch(r"([a-z0-9-]+)/([a-z0-9_]+)::([A-Za-z0-9_:]+)", test)
    if not parts:
        return "is not CRATE/TARGET::NAME"
    crate = root / ("xtask" if parts[1] == "xtask" else f"crates/{parts[1]}")
    file = crate / f"tests/{parts[2]}.rs"
    files = [file, *sorted((crate / "tests" / parts[2]).rglob("*.rs"))]
    if parts[2] == parts[1].replace("-", "_"):
        files = sorted((crate / "src").rglob("*.rs"))
    elif not file.is_file():
        return f"has no file {file.relative_to(root)}"
    name = parts[3].rsplit("::", 1)[-1]
    for file in files:
        text = file.read_text(encoding="utf-8")
        # A test that a macro makes has its name at the start of a line.
        head = re.search(rf"\bfn {name}\b|^\s*{name}\b", text, re.M)
        if head:
            return file, text.count("\n", 0, head.end()) + 1
    return "is not in the source"


def written(root, places):
    """The commit that last wrote each (file, line)."""
    commits = {}
    for file in sorted({file for file, _ in places}):
        blame = subprocess.run(["git", "-C", root, "blame", "-s", "-l", "HEAD", "--", file], capture_output=True, text=True, check=True).stdout.splitlines()
        commits |= {(file, line): blame[line - 1].split()[0].lstrip("^") for at, line in places if at == file}
    return commits


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("what", choices=("check", "rows", "todo"))
    parser.add_argument("table", nargs="?", type=pathlib.Path)
    parser.add_argument("--crates", required=True, type=lambda text: text.split(","))
    parser.add_argument("--root", type=pathlib.Path, default=pathlib.Path(__file__).resolve().parents[2])
    parser.add_argument("--issues", type=pathlib.Path)
    parser.add_argument("--suite", type=pathlib.Path, action="append", default=[])
    args = parser.parse_args()
    known = beads(args.issues or args.root / ".beads/issues.jsonl", args.crates)
    if args.what == "todo":
        for bead, (status, count) in sorted(known.items()):
            for number in range(1, count + 1):
                print(bead, number, "closed" if status == "closed" else "?", "", "", sep="\t")
        return 0
    findings, rows = [], {}
    for at, line in enumerate(args.table.read_text(encoding="utf-8").splitlines(), 1):
        if not line or line.startswith("#"):
            continue
        cells = line.split("\t")
        if len(cells) != 5 or not cells[1].isdigit() or cells[2] not in VERDICTS:
            findings.append(f"line {at}: not `bead number verdict tests note` with a verdict of {', '.join(VERDICTS)}")
            continue
        key = (cells[0], int(cells[1]))
        if key in rows:
            findings.append(f"line {at}: {key[0]} {key[1]} has two rows")
        rows[key] = (cells[2], cells[3].split(), cells[4].strip())
    wanted = {(bead, number) for bead, (_, count) in known.items() for number in range(1, count + 1)}
    findings += [f"{bead} {number}: no row" for bead, number in sorted(wanted - set(rows))]
    findings += [f"{bead} {number}: no such criterion on a bead with these labels" for bead, number in sorted(set(rows) - wanted)]
    good, places = passed(args.suite), {}
    for (bead, number), (verdict, tests, note) in sorted(rows.items()):
        if bead not in known:
            continue
        name, closed = f"{bead} {number}", known[bead][0] == "closed"
        if (verdict == "closed") != closed:
            findings.append(f"{name}: `{verdict}`, and the bead is {known[bead][0]}")
        if verdict in ("met", "partly", "waits") and not tests:
            findings.append(f"{name}: `{verdict}` names no test")
        if verdict in ("partly", "waits") and not note:
            findings.append(f"{name}: `{verdict}` does not say what is missing")
        if verdict == "missing" and tests:
            findings.append(f"{name}: `missing` names a test")
        for test in tests:
            places[test] = place = find(args.root, test)
            if isinstance(place, str):
                findings.append(f"{name}: {test} {place}")
            elif args.suite and (test.split("/")[1].split("::")[0], test.split("::", 1)[1]) not in good:
                findings.append(f"{name}: {test} did not pass in the run")
    for finding in findings:
        print(f"criterion_tables: {finding}", file=sys.stderr)
    if args.what == "rows" and not findings:
        commits = written(args.root, set(places.values()))
        for (bead, number), (verdict, tests, note) in sorted(rows.items()):
            print(json.dumps({"bead": bead, "criterion": number, "verdict": verdict, "tests": {test: commits[places[test]] for test in tests}, "note": note}, ensure_ascii=False))
    counts = collections.Counter(verdict for verdict, _, _ in rows.values())
    whole = [bead for bead, (status, count) in known.items() if status != "closed" and count and all(rows.get((bead, n), ("",))[0] in ("met", "waits") for n in range(1, count + 1))]
    head = subprocess.run(["git", "-C", args.root, "rev-parse", "HEAD"], capture_output=True, text=True, check=True).stdout.strip()
    print(json.dumps({"check": "criterion table check", "commit": head, "exit": 8 if findings else 0, "crates": sorted(args.crates), "beads": len(known), "criteria": len(wanted), **{verdict: counts[verdict] for verdict in VERDICTS}, "tests_named": len({t for _, ts, _ in rows.values() for t in ts}),
                      "open_beads_without_missing_code": sorted(whole), "findings": len(findings)}))
    return 8 if findings else 0


if __name__ == "__main__":
    sys.exit(main())
