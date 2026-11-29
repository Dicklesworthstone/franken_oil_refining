#!/usr/bin/env python3
"""Snapshot the br beads and measure change between polishing rounds (steady-state check).

  python3 snap.py take <name>            write snapshots/<name>.json (every issue with all fields and deps, via br)
  python3 snap.py diff <old> <new>       changed issues, field-level counts, description lines changed, new/removed
                                         issues, dependency edges added/removed
"""
import difflib, json, os, pathlib, subprocess, sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
ENV = {**os.environ, "RUST_LOG": "error"}
SNAP = HERE / "snapshots"


def brj(*a):
    p = subprocess.run(["br", *a, "--json"], capture_output=True, text=True, env=ENV, cwd=ROOT)
    if p.returncode != 0:
        sys.exit(p.stderr[-800:])
    return json.loads(p.stdout)


def take(name):
    lst = brj("list", "--all", "--limit", "0")
    issues = lst["issues"] if isinstance(lst, dict) else lst
    ids = [i["id"] for i in issues]
    full = {}
    for k in range(0, len(ids), 50):
        for x in brj("show", *ids[k:k + 50]):
            full[x["id"]] = x
    SNAP.mkdir(exist_ok=True)
    (SNAP / f"{name}.json").write_text(json.dumps(full, indent=0, sort_keys=True))
    print(f"snapshot {name}: {len(full)} issues")


FIELDS = ["title", "description", "acceptance_criteria", "notes", "design", "priority", "status", "issue_type", "labels"]


def edges(x):
    return {(x["id"], d["id"], d["dependency_type"]) for d in x.get("dependencies", [])}


def diff(a, b):
    A = json.loads((SNAP / f"{a}.json").read_text())
    B = json.loads((SNAP / f"{b}.json").read_text())
    changed, fc, dlines = 0, {}, 0
    for i, y in B.items():
        x = A.get(i)
        if not x:
            continue
        ch = False
        for f in FIELDS:
            if x.get(f) != y.get(f):
                fc[f] = fc.get(f, 0) + 1
                ch = True
                if f == "description":
                    dl = difflib.unified_diff((x.get(f) or "").split("\n"), (y.get(f) or "").split("\n"), n=0)
                    dlines += sum(1 for ln in dl if ln[:1] in "+-" and ln[:3] not in ("+++", "---"))
        changed += ch
    ea = set().union(*[edges(x) for x in A.values()]) if A else set()
    eb = set().union(*[edges(x) for x in B.values()]) if B else set()
    tot = sum(len((x.get("description") or "").split("\n")) for x in B.values())
    out = dict(issues_old=len(A), issues_new=len(B), new=len(set(B) - set(A)), removed=len(set(A) - set(B)),
               changed=changed, field_changes=fc, description_lines_changed=dlines, description_lines_total=tot,
               churn_pct=round(100 * dlines / max(tot, 1), 2), edges_added=len(eb - ea), edges_removed=len(ea - eb))
    print(json.dumps(out, indent=1))


if __name__ == "__main__":
    {"take": lambda: take(sys.argv[2]), "diff": lambda: diff(sys.argv[2], sys.argv[3])}[sys.argv[1]]()
