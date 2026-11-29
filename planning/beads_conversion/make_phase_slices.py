#!/usr/bin/env python3
"""Cut the live br beads into plan-order slices for polishing round P4 (fresh-eyes, implementer's read).

  python3 make_phase_slices.py <snapshot.json> <out.json> [--size N]

Beads are ordered by phase, then by WP in plan order (beads_export.json), then by BD number. A WP epic sits with its
WP. Whole WPs are packed into slices of about N beads (default 48); a WP larger than N is cut at N. PLAN-FORL and the
PHASE-* epics are left out (the lead refreshes them, P3-L3)."""
import json, re, sys, pathlib
S = json.loads(pathlib.Path(sys.argv[1]).read_text())
N = int(sys.argv[sys.argv.index("--size") + 1]) if "--size" in sys.argv else 48
E = json.loads((pathlib.Path(__file__).parent / "beads_export.json").read_text())
wp_pos = {w["id"]: k for k, w in enumerate(E["wps"])}
PH = ["WK0", "M0", "M1", "M2", "M2-PILOT", "M2-PUBLIC", "M3", "M4", "M5", "M6"]
ref = {i: (x.get("external_ref") or i) for i, x in S.items()}
def lab(x, p):
    return next((l[len(p):] for l in x.get("labels") or [] if l.startswith(p)), None)
groups = {}
for i, x in S.items():
    r = ref[i]
    if r == "PLAN-FORL" or r.startswith("PHASE-"):
        continue
    w = r if r.startswith("WP-") else lab(x, "wp:")
    if w is None:
        sys.exit(f"no wp for {r}")
    groups.setdefault(w, []).append(i)
def bkey(i):
    r = ref[i]
    if r.startswith("WP-"):
        return (-1, "")
    m = re.match(r"BD-(\d+)(?:\.(\d+))?", r)
    return (int(m.group(1)), int(m.group(2) or 0)) if m else (10**6, r)
wps = sorted(groups, key=lambda w: wp_pos.get(w, 10**6))
slices, cur = [], []
for w in wps:
    items = sorted(groups[w], key=bkey)
    if cur and len(cur) + len(items) > N:
        slices.append(cur); cur = []
    while len(items) > N:
        slices.append(items[:N]); items = items[N:]
    cur += items
if cur:
    slices.append(cur)
out = {}
for k, sl in enumerate(slices, 1):
    phs = sorted({lab(S[i], "phase:") or "?" for i in sl}, key=lambda p: PH.index(p) if p in PH else 99)
    name = f"P4_{k:02d}_{phs[0]}" + (f"-{phs[-1]}" if len(phs) > 1 else "")
    out[name] = {"refs": [ref[i] for i in sl], "ids": sl}
pathlib.Path(sys.argv[2]).write_text(json.dumps(out, indent=1))
for n, v in out.items():
    print(n, len(v["ids"]))
print("total", sum(len(v["ids"]) for v in out.values()))
