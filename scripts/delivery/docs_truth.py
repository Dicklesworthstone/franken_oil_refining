#!/usr/bin/env python3
"""RC-15.1: check statements in README.md and AGENTS.md against the repository, without cargo.

  docs_truth.py --statements [--root DIR] [--output FILE]

Each row names a file, a statement, the command or file that decides it, and a verdict. Two kinds of check:
  - named statements: a sentence that was false on 2026-12-22 must stay gone, and what replaced it must still be true;
  - paths: every repository path that the two documents link or put in backticks must exist, unless the text beside it
    says that it does not exist yet, or the path is listed in ELSEWHERE with the reason.

--output writes one JSON object: the check's name, the commit, the exit code, the failing rows and every row.

Exit 0: every row passes. Exit 8: at least one row fails. Exit 5: an input could not be read.
"""
import argparse
import json
import pathlib
import re
import subprocess
import sys

DOCS = ("README.md", "AGENTS.md")
RAISERS = "scripts/e2e/rc_02_raisers_for_ruling.json"
TOP = ("crates", "docs", "evidence", "forecasts", "planning", "registries", "scripts", "tests", "tools", "xtask", ".beads",
       ".github", ".mor")
NOT_YET = re.compile(r"arrives with|not (?:there|built|present|created|included)|does not exist|no longer|until then", re.I)
# Paths the documents name on purpose although this repository does not hold them.
ELSEWHERE = {
    "planning/brenner": "README says that this workspace is not included",
}


def closed_beads(root):
    status = {}
    with open(root / ".beads/issues.jsonl", encoding="utf-8") as lines:
        for line in lines:
            row = json.loads(line)
            if row.get("external_ref"):
                status[row["external_ref"]] = row["status"]
    return status


def paths(text):
    """(line number, path) for each repository path in a link target or in backticks."""
    for number, line in enumerate(text.splitlines(), 1):
        found = re.findall(r"\]\(([^)#\s]+)", line) + re.findall(r"`([^`\s]+)`", line)
        for raw in dict.fromkeys(found):
            path = raw.rstrip("/.,;:")
            if re.match(r"[a-z]+://|\$|/|~|<", path) or any(c in path for c in "*<>{}$…="):
                continue
            if path.split("/")[0] in TOP and "/" in path:
                yield number, path


def path_rows(root, name, text):
    lines = text.splitlines()
    for number, path in paths(text):
        near = " ".join(lines[max(0, number - 2):number + 1])
        if (root / path).exists():
            verdict, why = "pass", "exists"
        elif any(path == p or path.startswith(p + "/") for p in ELSEWHERE):
            verdict, why = "pass", next(r for p, r in ELSEWHERE.items() if path.startswith(p))
        elif NOT_YET.search(near):
            verdict, why = "pass", "the text says it is not there yet"
        else:
            verdict, why = "fail", "no such path"
        yield {"file": name, "line": number, "statement": f"path {path}", "command": f"test -e {path}",
               "verdict": verdict, "detail": why}


def statement_rows(root, texts):
    readme, agents = (" ".join(re.sub(r"(?m)^> ?", "", texts[n]).split()) for n in DOCS)
    beads = closed_beads(root)

    def row(name, statement, command, ok, detail):
        return {"file": name, "statement": statement, "command": command, "verdict": "pass" if ok else "fail",
                "detail": detail}

    week1 = {b: beads.get(b) for b in ("BD-021", "BD-022", "BD-023", "BD-024", "BD-025")}
    yield row("README.md", "BD-021 to BD-025 are closed", "br show BD-02x (tracker export)",
              set(week1.values()) == {"closed"} and "None of these beads is closed yet" not in readme, week1)
    gates = (root / "registries/gates.toml").read_text(encoding="utf-8").count("[[gate]]")
    yield row("README.md", "registries/gates.toml exists", "grep -c '[[gate]]' registries/gates.toml",
              gates > 0 and "until BD-086 creates `registries/gates.toml`" not in readme, f"{gates} gates")
    waiting = len(json.loads((root / RAISERS).read_text(encoding="utf-8"))["raisers"])
    said = f"it reported {waiting} sites" if waiting else "It passes on the live tree since the owner's ruling"
    yield row("README.md", "lint refusals: the open sites", f"count the raisers in {RAISERS}",
              said in readme and "at 93 sites" not in readme and (waiting or "on the live tree: on" not in readme),
              f"{waiting} sites; rc_02_workspace_lints.sh holds the list to the lint")
    index = root / "forecasts/wk0/wpsr_releases.jsonl"
    resolved = index.is_file() and any(json.loads(x)["target_week"] == "2026-12-11"
                                       for x in index.read_text(encoding="utf-8").splitlines())
    yield row("README.md", "the first eleven questions have a captured answer", "forecasts/wk0/wpsr_releases.jsonl",
              resolved and "None has resolved yet" not in readme, "week ending 2026-12-11" if resolved else "not captured")
    yield row("README.md", "BD-023 no longer blocks BD-032", "br show BD-032",
              "BD-031, BD-023 and BD-002 block it" not in readme, {b: beads.get(b) for b in ("BD-002", "BD-023", "BD-031", "BD-032")})
    arm = sorted(p.name for p in (root / "evidence/BD-028").glob("**/*aarch64*"))
    yield row("README.md", "BD-028 has aarch64 receipts", "find evidence/BD-028 -name '*aarch64*'",
              bool(arm) and beads.get("BD-028") == "closed" and "No aarch64 receipt exists yet" not in readme, arm[:4])
    yield row("README.md", "says what does not work, and that the numbers are synthetic and not calibrated", "grep README.md",
              all(s in readme for s in ("**What does not work:**", "synthetic and nothing is calibrated")), "")
    yield row("AGENTS.md", "names the generator that exists", "test -e planning/plan_parts/gen_partXI/gen.py",
              "planning/plan_parts/gen_partXI/gen.py" in agents and "planning/plan_parts/gen.py" not in agents, "")
    for script in ("check_beads.py", "check_gates.py"):
        yield row("AGENTS.md", f"runs {script} from the folder it reads", f"grep '{script}' AGENTS.md",
                  f"(cd planning/plan_parts && python3 {script})" in agents and f"plan_parts/{script}`" not in agents, "")
    yield row("AGENTS.md", "gives gen.py the output path it needs", "grep 'gen.py OUT' AGENTS.md",
              "gen_partXI/gen.py OUT`" in agents, "")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--statements", action="store_true", required=True)
    parser.add_argument("--root", type=pathlib.Path, default=pathlib.Path(__file__).resolve().parents[2])
    parser.add_argument("--output", type=pathlib.Path)
    args = parser.parse_args(argv)
    try:
        texts = {name: (args.root / name).read_text(encoding="utf-8") for name in DOCS}
        rows = list(statement_rows(args.root, texts))
        for name in DOCS:
            rows += path_rows(args.root, name, texts[name])
        head = subprocess.run(["git", "rev-parse", "HEAD"], cwd=args.root, capture_output=True, text=True)
        commit = head.stdout.strip() or "unknown"
    except (OSError, ValueError, KeyError) as exc:
        print(f"docs_truth: unreadable input: {exc}", file=sys.stderr)
        return 5
    bad = [r for r in rows if r["verdict"] == "fail"]
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        record = {"check": "docs statement check", "commit": commit, "exit": 8 if bad else 0, "problems": bad, "rows": rows}
        args.output.write_text(json.dumps(record, indent=1, sort_keys=True, ensure_ascii=False) + "\n", encoding="utf-8")
    for r in bad:
        print(f"FAIL {r['file']}:{r.get('line', '-')}: {r['statement']}: {r['detail']}")
    print(f"docs statement check: {len(rows) - len(bad)} of {len(rows)} rows pass")
    return 8 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
