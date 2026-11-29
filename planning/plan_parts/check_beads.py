#!/usr/bin/env python3
"""Independent check of Part XI §72.7 bead tables: ids, deps, phases, cycles, acceptance. Read-only."""
import re, sys, collections
f = sys.argv[1] if len(sys.argv) > 1 else "14_partXI.md"
order = {'WK0': -1, 'M0': 0, 'M1': 1, 'M2': 2, 'M2-PILOT': 2.2, 'M2-PUBLIC': 2.5, "M2′": 2.5,
         'M3': 3, 'M4': 4, 'M5': 5, 'M6': 6}
ph = None; ids = {}; deps = {}; acc = {}; dups = []
for ln in open(f).read().split('\n'):
    m = re.match(r'^#### (WP-[A-Z0-9]+-\d+) · .*\((WK0|M\d(?:-PILOT|-PUBLIC|′)?)[;)]', ln)
    if m: ph = m.group(2); continue
    m = re.match(r'^\| (BD-\d{3}) \| (\d) \| (.*?) \| (.*?) \| (.*?) \| (.*?) \|\s*$', ln)
    if m and ph:
        b = m.group(1)
        if b in ids: dups.append(b)
        ids[b] = ph; deps[b] = re.findall(r'BD-\d{3}', m.group(4)); acc[b] = m.group(5).strip()
E = sum(len(v) for v in deps.values())
unk = sorted({d for v in deps.values() for d in v if d not in ids})
later = [(b, ids[b], d, ids[d]) for b, v in deps.items() for d in v if d in ids and order[ids[d]] > order[ids[b]]]
weak = [b for b in ids if len(acc[b]) < 15]
state = {}; cyc = []
def dfs(u, path):
    state[u] = 1
    for w in deps[u]:
        if w not in ids: continue
        if state.get(w) == 1: cyc.append(path + [w])
        elif not state.get(w): dfs(w, path + [w])
    state[u] = 2
sys.setrecursionlimit(10000)
for b in ids:
    if not state.get(b): dfs(b, [b])
print(f"beads {len(ids)} edges {E} by_phase {dict(collections.Counter(ids.values()))}")
print(f"dups {dups} unknown_deps {unk} cycles {len(cyc)} weak_acceptance {weak}")
print(f"deps_on_later_phase {len(later)} {later[:8]}")
sys.exit(1 if (dups or unk or cyc or weak) else 0)
