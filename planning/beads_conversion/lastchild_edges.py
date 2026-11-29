#!/usr/bin/env python3
"""Consumers of a split EPIC bead must also block on its last child.

br passes a blocked parent's state down to its children, so an EPIC bead cannot block on its own children without
deadlocking. Its acceptance lives in the last child (`BD-nnn.k` with the highest k). A bead that blocks on the EPIC
bead therefore also gets a blocking edge to that last child. This script:
  1. checks that each last child transitively blocks on every sibling (so waiting on it means waiting on all);
  2. lists, or with --apply adds, the missing consumer -> last-child edges.

  python3 lastchild_edges.py <snapshot.json> [--apply]
"""
import json, os, pathlib, re, subprocess, sys
ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
ENV = {**os.environ, "RUST_LOG": "error"}
S = json.loads(pathlib.Path(sys.argv[1]).read_text())
ref = {i: (x.get("external_ref") or i) for i, x in S.items()}
blocks = {i: {d["id"] for d in x.get("dependencies", []) if d["dependency_type"] == "blocks"} for i, x in S.items()}
epics = [i for i, x in S.items() if x["issue_type"] == "epic" and ref[i].startswith("BD-")]
kids = {e: [] for e in epics}
for i, x in S.items():
    for d in x.get("dependencies", []):
        if d["dependency_type"] == "parent-child" and d["id"] in kids:
            kids[d["id"]].append(i)
def k(r):
    m = re.match(r"BD-\d+\.(\d+)$", r); return int(m.group(1)) if m else -1
def anc(i, seen=None):
    seen = set() if seen is None else seen
    for j in blocks.get(i, ()):
        if j not in seen:
            seen.add(j); anc(j, seen)
    return seen
todo, bad = [], []
for e in epics:
    ch = sorted(kids[e], key=lambda i: k(ref[i]))
    if not ch:
        continue
    last = ch[-1]
    missing = [ref[c] for c in ch[:-1] if c not in anc(last)]
    if missing:
        bad.append((ref[e], ref[last], missing))
    for i in S:
        if e in blocks[i] and last not in blocks[i] and i not in kids[e] and i != last:
            todo.append((i, last))
print("last child not covering siblings:", bad)
print("edges to add:", len(todo))
if "--apply" in sys.argv:
    ok = 0
    for i, last in todo:
        p = subprocess.run(["br", "dep", "add", i, last, "--lock-timeout", "60000"], capture_output=True, text=True, env=ENV, cwd=ROOT)
        if p.returncode == 0:
            ok += 1
        else:
            print("FAIL", ref[i], ref[last], p.stderr.strip()[-160:])
    print("added", ok)
