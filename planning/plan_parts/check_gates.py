#!/usr/bin/env python3
"""Read-only check that every gate in the Part X §66 register has a producer in Part XI, and that the two agree.

Guards R2-cc_3-01 (a gate with no producer bead can never fail) and the R3-agy_1-08 blind spots against
regressions. The checks:
  1. Every registered gate, WK0–M6, has a row in Part XI's "Gate-to-producer index". The row's phase must be no
     later than the gate's registered phase, and its producer bead must exist in a work package no later than that.
     A §66 pointer row ("*Pointer to G-X*", "not a second gate") is produced by the gate it points to.
  2. No id is both a §66.7 alias and a canonical register row (the double-listing that hid G-WAR-07).
  3. Every id in the index is a registered gate or a known alias (no ghost entries).
  4. Every `gate=` key in gen_partXI/beads_*.txt appears in the index with that bead as a producer. The index is
     hand-kept in tmpl.md, so this catches drift between the two.
Rows whose phase cannot be read are listed as warnings, never skipped silently.

Usage: python3 check_gates.py [13_partX.md] [14_partXI.md]. Exit 1 on any failure in 1–4.
"""
import re, sys, glob, os

reg_f = sys.argv[1] if len(sys.argv) > 1 else "13_partX.md"
xi_f = sys.argv[2] if len(sys.argv) > 2 else "14_partXI.md"
here = os.path.dirname(os.path.abspath(__file__))
ORDER = {'WK0': -1, 'M0': 0, 'M1': 1, 'M2': 2, 'M2-PILOT': 2.2, 'M2-PUBLIC': 2.5, "M2′": 2.5,
         'M3': 3, 'M4': 4, 'M5': 5, 'M6': 6}
HEAD_PHASE = {'66.4': 'M1', '66.5': 'M2', '66.6': 'M3'}
PH = r'(WK0|M\d(?:-PILOT|-PUBLIC|′)?)'
GID = r'(?:G|GATE|GRD|INV|INT|PK)-[A-Z0-9][A-Z0-9-]*[A-Z0-9][a-z]?(?![A-Za-z])'  # G-SP-03a/03b keep their suffix


def phase_of(text, anywhere=False):
    t = text.replace('`', '').strip()
    if re.match(r'commit\s*1\b', t): return 'WK0'          # G-WS-01: "commit 1" of the workspace
    if re.match(r'Pilot\b', t): return 'M2-PILOT'
    if re.match(r'(Public|both)\b', t): return 'M2-PUBLIC'   # §66.5 lanes run parallel to M2 (FE-04)
    if re.match(r'M2\s+public\b', t, re.I): return 'M2-PUBLIC'
    if re.match(r'M2\s+pilot\b', t, re.I): return 'M2-PILOT'
    m = (re.search if anywhere else re.match)(r'\s*' + PH if not anywhere else r'\b' + PH, t)
    return m.group(1) if m else None


def expand(cell):
    """Gate ids in a cell, with ranges like G-RET-01..03 expanded and arm suffixes (:00a) stripped."""
    out = []
    for m in re.finditer(GID + r'(?:\.\.(\d+))?', cell.replace('`', '')):
        g, hi = m.group(0).split('..')[0], m.group(1)
        mm = re.match(r'(.*?)(\d+)$', g)
        if hi and mm:
            w = len(mm.group(2))
            out += [f"{mm.group(1)}{i:0{w}d}" for i in range(int(mm.group(2)), int(hi) + 1)]
        else:
            out.append(g)
    return out


# 1. Register.
reg, alias, sub, unphased, alias_rows = {}, {}, None, [], set()
reg_text = {}   # gate id -> concatenated text of its §64–§66 rows (liveness check)
in66 = False
for ln in open(reg_f).read().split('\n'):
    if re.match(r'^## 66\.', ln): in66 = True; continue
    if re.match(r'^## 67\.', ln): break
    if not in66:   # §64–§65 define gauntlet arms (G-VV-RGn-NN) with their own phase column
        if ln.startswith('| ') and not ln.startswith('|---'):
            cells = [c.strip() for c in ln.strip().strip('|').split('|')]
            ids = expand(cells[0])
            for g in ids: reg_text[g] = reg_text.get(g, '') + ' ' + ln
            ph = next((phase_of(c) or phase_of(c, True) for c in cells[1:3] if phase_of(c) or phase_of(c, True)), None)
            for g in ids if ph else []:
                if g not in reg or ORDER[ph] < ORDER[reg[g]]: reg[g] = ph
        continue
    m = re.match(r'^### (66\.\d+)', ln)
    if m: sub = m.group(1); continue
    if not ln.startswith('| ') or ln.startswith('|---'): continue
    cells = [c.strip() for c in ln.strip().strip('|').split('|')]
    ids = expand(cells[0])
    if not ids: continue
    for g in ids: reg_text[g] = reg_text.get(g, '') + ' ' + ln
    if sub == '66.7':
        canon = expand(cells[2]) if len(cells) > 2 else []
        for a in ids:
            if a in canon: continue          # a split that keeps its own id (G-SUB-FA, G-M3-SIMPLEX) is canonical
            alias[a] = canon[0] if canon else None
            alias_rows.add(a)
        continue
    ph = next((phase_of(c) for c in cells[1:4] if phase_of(c)), None) \
        or next((phase_of(c, True) for c in cells[1:4] if phase_of(c, True)), None) or HEAD_PHASE.get(sub)
    if not ph:
        unphased.append(f"{ids[0]}({sub}: {cells[1][:24]!r})"); continue
    ptr = next((c for c in cells[1:] if c.lstrip('*').startswith('Pointer to')), None)
    if ptr:
        tgt = expand(ptr)
        for g in ids: alias[g] = tgt[0] if tgt else None
    for g in ids:
        if g not in reg or ORDER[ph] < ORDER[reg[g]]:
            reg[g] = ph

# 2. Part XI: bead -> WP phase; gate -> [(index phase, producer beads)].
bead_ph, idx, wp_ph, in_idx = {}, {}, None, False
for ln in open(xi_f).read().split('\n'):
    m = re.match(r'^#### (WP-[A-Z0-9]+-\d+) · .*\(' + PH + r'[;)]', ln)
    if m: wp_ph = m.group(2); continue
    m = re.match(r'^\| (BD-\d{3}) \| \d \|', ln)
    if m and wp_ph: bead_ph[m.group(1)] = wp_ph
    if ln.startswith('| First delivery or rerun |'): in_idx = True; continue
    if in_idx:
        if not ln.startswith('|'): in_idx = False; continue
        if ln.startswith('|---'): continue
        cells = [c.strip() for c in ln.strip().strip('|').split('|')]
        ph = phase_of(cells[0]) or phase_of(cells[0], True)
        for g in expand(cells[1]):
            idx.setdefault(g, []).append((ph, re.findall(r'BD-\d{3}', cells[2])))

# 3. Checks.
missing, late = [], []
for g in sorted(reg):
    rows = idx.get(g) or idx.get(alias.get(g) or '', [])
    if not rows:
        missing.append(f"{g}({reg[g]})"); continue
    ok = any(ph is not None and ORDER[ph] <= ORDER[reg[g]] and
             any(b in bead_ph and ORDER[bead_ph[b]] <= ORDER[reg[g]] for b in beads) for ph, beads in rows)
    if not ok:
        late.append(f"{g}({reg[g]}): " + "; ".join(f"{ph} {[(b, bead_ph.get(b)) for b in beads]}" for ph, beads in rows))
both = sorted(a for a in alias_rows if a in reg)
ghost = sorted(g for g in idx if g not in reg and g not in alias and not g.startswith(('INV-', 'INT-')))  # invariants are not §66 gates
keys, drift = 0, []
for f in sorted(glob.glob(os.path.join(here, 'gen_partXI', 'beads_*.txt'))):
    for ln in open(f):
        if not ln.startswith('@ '): continue
        mi, mg = re.search(r'\bid=(\d+)', ln), re.search(r'\bgate=(\S+)', ln)
        if not (mi and mg): continue
        bd = f"BD-{int(mi.group(1)):03d}"
        for g in expand(mg.group(1).replace(',', ' ')):
            keys += 1
            if not any(bd in beads for _, beads in idx.get(g, [])):
                drift.append(f"{g}←{bd}")
# 5. (warning, R4-cc_S) A bead that produces a gate should name it in its own row, so its acceptance cannot be
#    met by a stub that never runs the gate. Counted per gate= key; reported, not yet fatal.
row_text = {}
for ln in open(xi_f).read().split('\n'):
    m = re.match(r'^\| (BD-\d{3}) \| \d \|(.*)$', ln)
    if m: row_text[m.group(1)] = m.group(2)
unnamed = []
for f in sorted(glob.glob(os.path.join(here, 'gen_partXI', 'beads_*.txt'))):
    for ln in open(f):
        if not ln.startswith('@ '): continue
        mi, mg = re.search(r'\bid=(\d+)', ln), re.search(r'\bgate=(\S+)', ln)
        if not (mi and mg): continue
        bd = f"BD-{int(mi.group(1)):03d}"
        for g in expand(mg.group(1).replace(',', ' ')):
            rt = row_text.get(bd, '')
            if g not in rt and g not in set(expand(rt)): unnamed.append(f"{g}@{bd}")
per_phase = {}
for g, p in reg.items(): per_phase[p] = per_phase.get(p, 0) + 1
print(f"register gates {len(reg)} {dict(sorted(per_phase.items(), key=lambda kv: ORDER[kv[0]]))}; "
      f"aliases {len(alias)}; index ids {len(idx)}; beads {len(bead_ph)}; gate= keys {keys}")
print(f"missing_producer {len(missing)} {missing[:40]}")
print(f"late_or_absent_producer {len(late)} {late[:12]}")
print(f"alias_and_canonical {len(both)} {both}")
print(f"ghost_index_ids {len(ghost)} {ghost[:20]}")
print(f"gate_key_not_in_index {len(drift)} {drift[:20]}")
print(f"warning_unphased_rows {len(unphased)} {unphased}")
print(f"warning_gate_not_named_in_producer_row {len(unnamed)} of {keys} keys {unnamed[:12]}")

# 6. (R5-cc_S2) Kill criteria (§67.2) must be decided by a bead: a `kill=` key in gen_partXI/beads_*.txt, named in that
#    bead's own row, from a WP at or before the kill's phase. The Phase column must carry a phase (a § home goes in the
#    trigger text). Warnings until the R5 integration lands; then promoted to failures.
k_sec = open(os.path.join(here, '13_partX.md')).read().split('### 67.2')[1].split('### 67.3')[0]
kills = {}
for ln in k_sec.split('\n'):
    m = re.match(r'^\| *\**(KILL-[A-Z0-9-]+)\**(?: *\([^|]*\))? *\| *([^|]*)\|', ln)
    if m: kills[m.group(1)] = m.group(2).strip()
deciders = {}
for f in sorted(glob.glob(os.path.join(here, 'gen_partXI', 'beads_*.txt'))):
    for ln in open(f):
        if not ln.startswith('@ '): continue
        mi, mk = re.search(r'\bid=(\d+)', ln), re.search(r'\bkill=(\S+)', ln)
        if mi and mk:
            for k in mk.group(1).split(','): deciders.setdefault(k, []).append(f"BD-{int(mi.group(1)):03d}")
k_undecided = [k for k in kills if k not in deciders]
k_unnamed = [f"{k}@{b}" for k, bs in deciders.items() for b in bs if k not in row_text.get(b, '')]
k_ghost = [k for k in deciders if k not in kills]
k_unphased = [k for k, ph in kills.items() if not (phase_of(ph) or phase_of(ph, True))]
k_late = []
for k, bs in deciders.items():
    kp = (phase_of(kills[k]) or phase_of(kills[k], True)) if k in kills else None
    if not kp: continue
    for b in bs:
        bp = bead_ph.get(b)
        if bp and ORDER.get(bp, 99) > ORDER.get(kp, 99): k_late.append(f"{k}({kp})@{b}({bp})")
print(f"kills {len(kills)}; decider keys {sum(len(v) for v in deciders.values())}")
print(f"warning_kill_undecided {len(k_undecided)} {k_undecided[:12]}")
print(f"warning_kill_not_named_in_decider_row {len(k_unnamed)} {k_unnamed[:12]}")
print(f"warning_kill_decider_late {len(k_late)} {k_late[:12]}")
print(f"warning_kill_key_not_in_register {len(k_ghost)} {k_ghost[:12]}")
print(f"warning_kill_phase_unparsed {len(k_unphased)} {k_unphased}")

# 7. (R5-cc_S2-10) Gate liveness: a gate bead's row, or the gate's own §64–§66 register row, names the planted defect
#    that must fail and the honest control that must pass, or points to where they are defined ("Liveness: §n" /
#    "Liveness: G-VV-..."). Counted per (gate, bead); a warning, never fatal: some gates are evidence-only.
LIVE = re.compile(r'planted|liveness|mutant|negative control|placebo|\bfoil|honest|defect|must fail|leaked|seeded|'
                  r'fault[- ]inject|canary|null[- ]score|sham', re.I)
no_live = []
for f in sorted(glob.glob(os.path.join(here, 'gen_partXI', 'beads_*.txt'))):
    for ln in open(f):
        if not ln.startswith('@ '): continue
        mi, mg = re.search(r'\bid=(\d+)', ln), re.search(r'\bgate=(\S+)', ln)
        if not (mi and mg): continue
        bd = f"BD-{int(mi.group(1)):03d}"
        for g in expand(mg.group(1).replace(',', ' ')):
            g0 = alias.get(g) or g
            if not (LIVE.search(row_text.get(bd, '')) or LIVE.search(reg_text.get(g, '')) or LIVE.search(reg_text.get(g0, ''))):
                no_live.append(f"{g}@{bd}")
print(f"warning_gate_row_without_liveness {len(no_live)} of {keys} keys {no_live[:12]}")
# Promoted to failures at R5 close (each reached 0 under rulings 2 and 16): gate naming and the five kill checks.
# The liveness count (7) stays a warning: some gates are evidence-only.
promoted = unnamed or k_undecided or k_unnamed or k_late or k_ghost or k_unphased
print(f"promoted_failures {bool(promoted)}")
sys.exit(1 if (missing or late or both or ghost or drift or promoted) else 0)
