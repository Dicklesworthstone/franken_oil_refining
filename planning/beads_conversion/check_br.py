#!/usr/bin/env python3
"""Validate the br beads against the plan's §72 graph and the description contract.

Usage: python3 check_br.py [--stage 1|2] [--root DIR] [--ids BD-001,BD-002] [--quiet]
  --stage 1  graph checks only (import)
  --stage 2  graph checks plus description checks (elaborated beads; the default)
Exit 0 when every hard check passes. Prints a JSON summary last.

Hard checks
  G1 one issue per plan bead (external ref BD-nnn), WP (WP-*), phase (PHASE-*) and the program epic (PLAN-FORL)
  G2 every plan dependency is a blocking edge between the mapped issues (no plan edge lost)
  G3 every plan bead is a child (parent-child) of its WP epic; every WP epic of its phase epic
  G4 no blocking cycles (br dep cycles)
  G5 every conditional bead is still held (deferred) or closed, and carries conditional:<trigger>
  G6 labels: phase:, wp:, exit:, gate:<key> for each gate, kill:<key> for each kill
  G7 consumers of a split EPIC bead also block on its last child, which blocks on every sibling
Description checks (stage 2)
  D1 required section headings present in every plan bead and every child of a split bead
  D2 no stage-1 card marker left
  D3 every gate key and kill id of the bead is named in its description
  D4 the test plan names a cargo test target or a named evidence check, an e2e script path and log fields
  D5 length floor (plan beads >= 60 non-empty lines; exits and gate beads >= 80)
Reported, not failing: blocking edges beyond the plan (with their source), new child beads, ready set vs §72.6.
"""
import json, pathlib, re, subprocess, sys, os

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
args = sys.argv[1:]
def opt(name, default=None):
    if name in args:
        return args[args.index(name) + 1]
    return default
STAGE = int(opt("--stage", "2"))
BR_ROOT = pathlib.Path(opt("--root", str(ROOT)))
ONLY = set(opt("--ids", "").split(",")) - {""}
QUIET = "--quiet" in args
ENV = {**os.environ, "RUST_LOG": "error"}

REQUIRED = ["## Purpose and value", "## Background and governing rules", "## Scope", "## Design and contracts",
            "## Inputs and dependencies", "## Outputs and downstream consumers", "## Acceptance Criteria",
            "## Gates, statistics and kill criteria", "## Test plan", "### Unit and property tests",
            "### End-to-end scripts", "### Logging and evidence", "## Failure modes, refusals and edge cases",
            "## Open questions, owner rulings and risks", "## Definition of done", "## Provenance"]
MARKER = "Stage-1 import card"


def brj(*a):
    p = subprocess.run(["br", *a, "--json"], capture_output=True, text=True, env=ENV, cwd=BR_ROOT)
    if p.returncode != 0:
        sys.exit(f"br {' '.join(a)} failed: {p.stderr[-800:]}")
    return json.loads(p.stdout or "null")


d = json.loads((HERE / "beads_export.json").read_text())
lst = brj("list", "--all", "--limit", "0")
issues = lst["issues"] if isinstance(lst, dict) else lst
full = {}
# br list may omit long fields; fetch details in batches through br show
ids = [i["id"] for i in issues]
for k in range(0, len(ids), 50):
    for x in brj("show", *ids[k:k + 50]):
        full[x["id"]] = x
byref = {}
for x in full.values():
    r = x.get("external_ref")
    if r:
        byref.setdefault(r, []).append(x["id"])

errs, warns = [], []
def E(code, msg):
    errs.append(f"{code} {msg}")

# G1
need = ["PLAN-FORL"] + [f"PHASE-{p}" for p in sorted({w['phase'] for w in d['wps']})] + [w["id"] for w in d["wps"]] \
       + [b["bd"] for b in d["beads"]]
m = {}
for r in need:
    v = byref.get(r, [])
    if len(v) != 1:
        E("G1", f"{r}: {len(v)} issues")
    else:
        m[r] = v[0]

def deps_of(i, typ=None):
    return [(x["id"], x["dependency_type"]) for x in full.get(i, {}).get("dependencies", []) if typ is None or x["dependency_type"] == typ]

# G2, G3, G6
plan_block = set()
for b in d["beads"]:
    if b["bd"] not in m:
        continue
    i = m[b["bd"]]
    blk = {z for z, t in deps_of(i, "blocks")}
    for x in b["deps"]:
        plan_block.add((i, m.get(x)))
        if m.get(x) not in blk:
            E("G2", f"{b['bd']} lost plan dep {x}")
    trig = set(b["trigger"]["producers"]) if b["trigger"] else set()
    for z in blk:
        zr = full.get(z, {}).get("external_ref", z)
        if zr not in b["deps"] and zr not in trig:
            warns.append(f"extra blocking edge {b['bd']} -> {zr} ({full.get(z, {}).get('title', '?')[:60]})")
    par = {z for z, t in deps_of(i, "parent-child")}
    if m.get(b["wp"]) not in par:
        E("G3", f"{b['bd']} not a child of {b['wp']}")
    labels = set(full[i].get("labels") or [])
    for lab in [f"phase:{b['phase']}", f"wp:{b['wp']}"] + [f"gate:{g}" for g in b["gates"]] + \
               [f"kill:{k}" for k in b["kills"]] + ([f"exit:{b['exit']}"] if b["exit"] else []):
        if lab not in labels:
            E("G6", f"{b['bd']} missing label {lab}")
    # G5
    if b["cond"]:
        if f"conditional:{b['cond']}" not in labels:
            E("G5", f"{b['bd']} missing conditional label")
        if full[i]["status"] not in ("deferred", "closed"):
            E("G5", f"{b['bd']} conditional bead not held (status {full[i]['status']})")
for w in d["wps"]:
    if w["id"] in m and m.get(f"PHASE-{w['phase']}") not in {z for z, t in deps_of(m[w["id"]], "parent-child")}:
        E("G3", f"{w['id']} not a child of PHASE-{w['phase']}")

# G4
cyc = brj("dep", "cycles")
if cyc and cyc.get("count"):
    E("G4", f"{cyc['count']} cycles: {cyc.get('cycles')[:3]}")

# G7: br passes a blocked parent's state down to its children, so a split EPIC bead can't block on its own children.
# Its acceptance lives in its last child (BD-nnn.k, highest k). Every bead that blocks on the EPIC bead must also block
# on that last child, and the last child must transitively block on every sibling.
blk_of = {i: {z for z, t in deps_of(i, "blocks")} for i in full}
def _anc(i, seen):
    for j in blk_of.get(i, ()):
        if j not in seen:
            seen.add(j); _anc(j, seen)
    return seen
for e, xe in full.items():
    re_ = xe.get("external_ref") or ""
    if xe["issue_type"] != "epic" or not re_.startswith("BD-"):
        continue
    ch = [i for i in full if (e, "parent-child") in set(deps_of(i))]
    def _k(i):
        mm = re.match(r"BD-\d+\.(\d+)$", full[i].get("external_ref") or ""); return int(mm.group(1)) if mm else -1
    ch.sort(key=_k)
    if not ch:
        continue
    last = ch[-1]
    a = _anc(last, set())
    for c in ch[:-1]:
        if c not in a:
            E("G7", f"{re_}: last child {full[last].get('external_ref')} does not block on sibling {full[c].get('external_ref')}")
    for i in full:
        if e in blk_of[i] and last not in blk_of[i] and i not in ch:
            E("G7", f"{full[i].get('external_ref') or i} blocks on EPIC {re_} but not on its last child {full[last].get('external_ref')}")

# child beads created by splits or test beads
known = set(m.values())
extra = [x for x in full.values() if x["id"] not in known]

# description checks
dstats = {"checked": 0, "failing": 0}
if STAGE >= 2:
    targets = [(b["bd"], m[b["bd"]], b) for b in d["beads"] if b["bd"] in m and (not ONLY or b["bd"] in ONLY)]
    targets += [(x.get("external_ref") or x["id"], x["id"], None) for x in extra
                if x["issue_type"] != "epic" and (not ONLY or (x.get("external_ref") or "") in ONLY)]
    for ref, i, b in targets:
        desc = full[i].get("description") or ""
        bad = []
        miss = [h for h in REQUIRED if not re.search(rf"^{re.escape(h)}\s*$", desc, re.M)]
        if miss:
            bad.append(f"D1 missing {miss}")
        if MARKER in desc:
            bad.append("D2 stage-1 card left")
        if b:
            for g in b["gates"] + b["kills"]:
                if g not in desc:
                    bad.append(f"D3 {g} not named")
        tp = desc.split("## Test plan", 1)[-1] if "## Test plan" in desc else ""
        if not re.search(r"cargo test|evidence check|receipt verifier|adjudication", tp):
            bad.append("D4 no cargo test / named evidence check")
        if not re.search(r"scripts/e2e/|e2e script|tests/e2e", tp):
            bad.append("D4 no e2e script path")
        if not re.search(r"log|field", tp, re.I):
            bad.append("D4 no logging fields")
        n = sum(1 for ln in desc.split("\n") if ln.strip())
        floor = 80 if (b and (b["gates"] or b["exit"])) else 60
        if b is None:
            floor = 40
        if n < floor:
            bad.append(f"D5 {n} lines < {floor}")
        dstats["checked"] += 1
        if bad:
            dstats["failing"] += 1
            E("D", f"{ref} ({i}): " + "; ".join(bad))

ready = brj("ready", "--limit", "0")
ready = ready["issues"] if isinstance(ready, dict) else ready
ready_refs = sorted((full.get(x["id"], x).get("external_ref") or x["id"]) for x in ready)
roots = sorted(b["bd"] for b in d["beads"] if not b["deps"] and not b["cond"])
summary = dict(issues=len(full), plan_beads_mapped=sum(1 for b in d["beads"] if b["bd"] in m), extra_issues=len(extra),
               blocking_edges=sum(len(deps_of(i, "blocks")) for i in full), errors=len(errs), warnings=len(warns),
               ready=len(ready_refs), ready_equals_plan_roots=(ready_refs == roots),
               ready_not_in_roots=[r for r in ready_refs if r not in roots][:20], descriptions=dstats)
if not QUIET:
    for e in errs[:200]:
        print("ERR", e)
    if len(errs) > 200:
        print(f"... {len(errs) - 200} more errors")
    for w in warns[:60]:
        print("WARN", w)
print(json.dumps(summary))
sys.exit(1 if errs else 0)
