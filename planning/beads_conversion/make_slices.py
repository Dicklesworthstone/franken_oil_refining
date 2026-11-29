#!/usr/bin/env python3
"""Cut the live br beads into polishing slices of about --size beads.

  python3 make_slices.py <themes.json> <out.json> [--size 45]

themes.json maps a theme name to a list of WP ids. Each bead goes to the theme of its wp: label, and the WP epic goes
with its own beads. Beads stay in plan order, and the children of a split bead stay with their parent. PLAN-FORL and
the PHASE-* epics go to the first theme. Each theme is cut into ceil(n / size) slices.
"""
import json, math, os, pathlib, re, subprocess, sys
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
ENV = {**os.environ, "RUST_LOG": "error"}
def brj(*a):
    p = subprocess.run(["br", *a, "--json"], capture_output=True, text=True, env=ENV, cwd=ROOT)
    p.check_returncode(); return json.loads(p.stdout)
themes = json.loads(pathlib.Path(sys.argv[1]).read_text()); out = pathlib.Path(sys.argv[2])
size = int(sys.argv[sys.argv.index("--size") + 1]) if "--size" in sys.argv else 45
lst = brj("list", "--all", "--limit", "0"); issues = lst["issues"] if isinstance(lst, dict) else lst
wp_theme = {w: t for t, ws in themes.items() for w in ws}
first = next(iter(themes))
def key(ref):
    m = re.match(r"BD-(\d+)((?:\.t?\d+)*)", ref or "")
    if not m: return (0, ref or "")
    return (int(m.group(1)), m.group(2))
buckets = {t: [] for t in themes}
for x in issues:
    ref = x.get("external_ref") or x["id"]
    labs = x.get("labels") or []
    wp = next((l[3:] for l in labs if l.startswith("wp:")), None)
    if ref.startswith("WP-"): wp = ref
    t = wp_theme.get(wp) if wp else (first if ref == "PLAN-FORL" or ref.startswith("PHASE-") else None)
    if t is None:
        sys.exit(f"no theme for {ref} ({x['id']})")
    buckets[t].append((ref, x["id"], wp or ""))
slices = {}
for t, items in buckets.items():
    wps = themes[t]
    items.sort(key=lambda r: (wps.index(r[2]) if r[2] in wps else -1, 0 if r[0].startswith(("WP-", "PHASE-", "PLAN-")) else 1, key(r[0])))
    k = max(1, math.ceil(len(items) / size)); per = math.ceil(len(items) / k)
    # cut on parent boundaries so a split bead and its children stay together
    chunks, cur = [], []
    for it in items:
        base = re.match(r"(BD-\d+)", it[0]); base = base.group(1) if base else it[0]
        if len(cur) >= per and len(chunks) < k - 1 and not (cur and re.match(rf"{re.escape(base)}(\.|$)", cur[-1][0])):
            chunks.append(cur); cur = []
        cur.append(it)
    chunks.append(cur)
    for n, c in enumerate(chunks, 1):
        slices[f"{t}_{n}"] = {"refs": [r for r, _, _ in c], "ids": [i for _, i, _ in c], "wps": sorted({w for _, _, w in c if w})}
out.write_text(json.dumps(slices, indent=1))
for s, v in slices.items():
    print(s, len(v["refs"]), v["refs"][0], "…", v["refs"][-1])
print("total", sum(len(v["refs"]) for v in slices.values()), "of", len(issues))
