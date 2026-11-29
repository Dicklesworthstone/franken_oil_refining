#!/usr/bin/env python3
"""Cut the live br beads into crate slices for polishing round P3.

  python3 make_crate_slices.py <snapshot.json> <crate_groups.json> <out.json>

A bead's primary crate is the first of its crate: labels named in its title, or in the opening of its description.
Failing that, it is its first crate: label. A bead with no crate label (program, phase and WP epics) gets "-". Children
of a split bead follow their parent's slice."""
import json, re, sys, pathlib
S = json.loads(pathlib.Path(sys.argv[1]).read_text()); G = json.loads(pathlib.Path(sys.argv[2]).read_text())
c2g = {c: g for g, cs in G.items() for c in cs}
ref = {i: (x.get("external_ref") or i) for i, x in S.items()}
def prim(x):
    cr = [l[6:] for l in x.get("labels") or [] if l.startswith("crate:")]
    for m in re.finditer(r"(forl-[a-z0-9-]+|xtask)", (x.get("title") or "") + " " + (x.get("description") or "")[:600]):
        if m.group(1) in cr: return m.group(1)
    return cr[0] if cr else "-"
g_of = {}
for i, x in S.items():
    g_of[i] = c2g.get(prim(x))
    if g_of[i] is None: sys.exit(f"no group for {ref[i]} crate {prim(x)}")
byref = {ref[i]: i for i in S}
for i in S:  # children follow parent
    m = re.match(r"(BD-\d+)\.", ref[i])
    if m and m.group(1) in byref: g_of[i] = g_of[byref[m.group(1)]]
out = {g: {"refs": [], "ids": []} for g in G}
def key(r):
    m = re.match(r"BD-(\d+)(.*)", r); return (int(m.group(1)), m.group(2)) if m else (0, r)
for i in sorted(S, key=lambda i: key(ref[i])):
    out[g_of[i]]["refs"].append(ref[i]); out[g_of[i]]["ids"].append(i)
pathlib.Path(sys.argv[3]).write_text(json.dumps(out, indent=1))
for g, v in out.items(): print(g, len(v["refs"]))
print("total", sum(len(v["refs"]) for v in out.values()))
