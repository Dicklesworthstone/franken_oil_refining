#!/usr/bin/env python3
"""Bootstrap import of the plan's §72 bead graph into br (the §72.4 contract).

Usage: python3 import_to_br.py [--dry-run]
Run from the project root's planning/beads_conversion directory after export_beads.py has written beads_export.json.

Creates, through the br CLI only:
  - one program epic, one epic per phase (10), one epic per work package (52), all linked parent-child;
  - one issue per plan bead (BD-001..BD-377), external ref BD-nnn, slug from the plan key, priority from the plan,
    labels phase/wp/crate/exempt/conditional/gate/kill/log/exit, the plan acceptance as acceptance criteria,
    a stage-1 context card as the description (replaced by the elaborated description in stage 2), provenance notes;
  - every plan dependency as a blocking edge, every exit observation as a non-blocking `related` edge, every
    conditional trigger producer as a blocking edge, and every conditional bead deferred (held, §72.2 rule 6).
Idempotent: issues are found by external ref (PLAN-*, PHASE-*, WP-*, BD-*) and never duplicated; existing edges are
skipped. Writes bd_map.json (external ref -> br id). Aborts on any br failure or empty id.
"""
import json, pathlib, re, subprocess, sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
import os as _os
BR_ROOT = pathlib.Path(_os.environ.get("FORL_BR_ROOT", str(ROOT)))
DRY = "--dry-run" in sys.argv
d = json.loads((HERE / "beads_export.json").read_text())
ENV = {"RUST_LOG": "error"}
import os
ENV = {**os.environ, **ENV}
PHASE_NAMES = {
    "WK0": "Week zero: archive, owner packet, forecasts, outreach, workspace skeleton",
    "M0": "M0: public-data substrate, claims ledger, element ledger C0, first fidelity and forecast gates",
    "M1": "M1: sealed L1 refinery world, gym lanes, first agent batteries and competence gates",
    "M2": "M2: market kernel, decision service, shared M2 branch",
    "M2-PILOT": "M2-PILOT: signed-pilot real-lane arm (conditional on a signed pilot)",
    "M2-PUBLIC": "M2-PUBLIC: public delivery arm",
    "M3": "M3: production packs, treasury and title, FA bridge, scale-out",
    "M4": "M4: scheduling, capital, integrity, calibration claims",
    "M5": "M5: company board, MX3L, multi-site",
    "M6": "M6: L2/L3 admission, calibrate-down, DAE lane",
}


def br(*args, check=True):
    cmd = ["br", *args, "--no-auto-flush", "--lock-timeout", "30000"]
    if DRY:
        print("DRY", " ".join(a if len(a) < 80 else a[:77] + "..." for a in cmd))
        return "DRY-ID"
    import time
    for attempt in range(5):
        p = subprocess.run(cmd, capture_output=True, text=True, env=ENV, cwd=BR_ROOT)
        transient = p.returncode != 0 and any(s in p.stderr for s in ("Interrupted system call", "database is locked", "busy"))
        if not transient:
            break
        time.sleep(1 + attempt)
        if args[0] == "create":
            ref = args[args.index("--external-ref") + 1]
            again = existing_map().get(ref)
            if again:
                return again
    if check and p.returncode != 0:
        sys.exit(f"br failed ({p.returncode}): {' '.join(cmd[:4])} …\n{p.stderr[-2000:]}")
    return p.stdout.strip()


def existing_map():
    if DRY or not (BR_ROOT / ".beads").exists():
        return {}
    out = subprocess.run(["br", "list", "--json", "--all", "--limit", "0"], capture_output=True, text=True,
                         env=ENV, cwd=BR_ROOT)
    if out.returncode != 0:
        out = subprocess.run(["br", "list", "--json", "--limit", "0"], capture_output=True, text=True, env=ENV, cwd=BR_ROOT)
    data = json.loads(out.stdout or "[]")
    issues = data["issues"] if isinstance(data, dict) else data
    m = {}
    for i in issues:
        ref = i.get("external_ref")
        if ref:
            if ref in m:
                sys.exit(f"ambiguous external ref {ref}: {m[ref]} and {i['id']}")
            m[ref] = i["id"]
    return m


def slug(s):
    return re.sub(r"[^a-z0-9]+", "-", s.lower()).strip("-")[:48]


def crates_of(w):
    return sorted(set(re.findall(r"\b(forl-[a-z0-9-]+[a-z0-9]|xtask)\b", w["crates"])))


def write_tmp(name, text):
    p = HERE / "tmp_import"
    p.mkdir(exist_ok=True)
    f = p / name
    f.write_text(text)
    return str(f)


idx = {b["bd"]: b for b in d["beads"]}
wps = {w["id"]: w for w in d["wps"]}
m = existing_map()
created = 0


def ensure(ref, title, typ, pri, slg, labels, desc, acc, notes, deps=()):
    global created
    if ref in m:
        return m[ref]
    f = write_tmp(f"{ref}.md", desc)
    args = ["create", title, "-t", typ, "-p", str(pri), "--slug", slg, "--external-ref", ref,
            "--description-file", f, "--silent"]
    if labels:
        args += ["-l", ",".join(labels)]
    if acc:
        args += ["--acceptance-criteria", acc]
    if deps:
        args += ["--deps", ",".join(deps)]
    i = br(*args)
    if not i:
        sys.exit(f"empty id for {ref}")
    m[ref] = i
    created += 1
    if not DRY:
        (BR_ROOT / ".bd_map.json" if BR_ROOT != ROOT else HERE / "bd_map.json").write_text(json.dumps(m, indent=1, sort_keys=True))
    if notes and not DRY:
        br("update", i, "--notes", notes)
    return i


# 1. program epic
prog_desc = (HERE / "program_epic.md").read_text() if (HERE / "program_epic.md").exists() else \
    "# FrankenOilRefining program\n\n## Success Criteria\n- Every phase epic closes with its exit receipt.\n"
P = ensure("PLAN-FORL", "FrankenOilRefining program (all phases WK0-M6)", "epic", 0, "program", ["program"],
           prog_desc, "", "Source: COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md (assembled 2026-11-28).")

# 2. phase epics
order = ["WK0", "M0", "M1", "M2", "M2-PILOT", "M2-PUBLIC", "M3", "M4", "M5", "M6"]
exit_of = {b["exit"]: b for b in d["beads"] if b["exit"]}
for ph in order:
    ex = exit_of.get(ph)
    wl = [w for w in d["wps"] if w["phase"] == ph]
    desc = (f"# Phase {ph}\n\n{PHASE_NAMES[ph]}.\n\nWork packages: "
            + ", ".join(f"{w['id']} ({w['name']})" for w in wl)
            + f".\n\nBeads in phase: {sum(len(w['beads']) for w in wl)}.\n\n## Success Criteria\n"
            + (f"- The phase exit bead {ex['bd']} ({ex['title']}) closes with its exit record.\n"
               f"- Exit acceptance (plan, verbatim): {ex['acceptance']}\n" if ex else
               "- Every child work package closes; this phase has no separate exit bead (it is an arm of another exit).\n"))
    ensure(f"PHASE-{ph}", f"Phase {ph}: {PHASE_NAMES[ph]}", "epic", 0, f"phase-{ph}", [f"phase:{ph}"], desc, "",
           f"Phase epic. Exit bead: {ex['bd'] if ex else '(none)'}.", deps=[f"parent-child:{P}"])

# 3. WP epics
for w in d["wps"]:
    desc = (f"# {w['id']} · {w['name']}\n\nPhase {w['phase']}. Codenames: {w['codenames']}. Crates: {w['crates']}.\n"
            f"Plan home sections: {w['home']}.\n\nBeads: " + ", ".join(w["beads"]) +
            f"\n\n## Success Criteria\n- Every child bead closes with evidence (§72.2 rule 3).\n"
            f"- WP gates recorded as scoped `GateRunRef`s: {w['gates']}.\n")
    labels = [f"phase:{w['phase']}", f"wp:{w['id']}"] + [f"crate:{c}" for c in crates_of(w)]
    ensure(w["id"], f"{w['id']} {w['name']}", "epic", min(idx[x]["pri"] for x in w["beads"]), slug(w["id"]),
           labels, desc, "", f"Work-package epic; plan home {w['home']}.", deps=[f"parent-child:{m['PHASE-' + w['phase']]}"])

# 4. plan beads (plan order: every dep is listed earlier)
for b in d["beads"]:
    w = wps[b["wp"]]
    labels = [f"phase:{b['phase']}", f"wp:{b['wp']}"] + [f"crate:{c}" for c in crates_of(w)]
    labels += [f"log:{l}" for l in b["logs"]] + [f"gate:{g}" for g in b["gates"]] + [f"kill:{k}" for k in b["kills"]]
    if b["exempt"]:
        labels.append(f"exempt:{b['exempt']}")
    if b["cond"]:
        labels.append(f"conditional:{b['cond']}")
    if b["exit"]:
        labels.append(f"exit:{b['exit']}")
    if b["title"].startswith("EPIC"):
        labels.append("plan-epic")
    card = subprocess.run([sys.executable, str(HERE / "plan_tool.py"), "card", b["bd"]], capture_output=True,
                          text=True).stdout
    desc = (f"{card}\n\n## Acceptance Criteria\n- [ ] Plan acceptance (verbatim): {b['acceptance']}\n"
            + "".join(f"- [ ] Produces {g} as a scoped GateRunRef meeting its registered predicate (rows above).\n"
                      for g in b["gates"])
            + "".join(f"- [ ] Decides {k} with a recorded decision receipt (§67.2 row above).\n" for k in b["kills"])
            + "\n_Stage-1 import card. Stage 2 replaces this with the elaborated, self-contained description._\n")
    deps = [f"parent-child:{m[b['wp']]}"] + [f"blocks:{m[x]}" for x in b["deps"]]
    notes = (f"Plan bead {b['bd']} (key `{b['key']}`), {b['wp']}, phase {b['phase']}, plan priority P{b['pri']}. "
             f"Exit verdict rule: {b['exit_verdict'] or 'default'}. Index verdict: {b['index_verdict'] or '-'}.")
    typ = "epic" if b["title"].startswith("EPIC") else "task"
    ensure(b["bd"], f"{b['bd']} {b['title']}", typ, b["pri"], slug(b["key"]), labels, desc, b["acceptance"], notes,
           deps=deps)

# 5. non-blocking observations, trigger producers, deferral of conditional beads
for b in d["beads"]:
    for o in b["observed"]:
        br("dep", "add", m[b["bd"]], m[o], "-t", "related", check=False)
    if b["trigger"]:
        for p in b["trigger"]["producers"]:
            if p not in b["deps"]:
                br("dep", "add", m[b["bd"]], m[p], check=False)
        br("defer", m[b["bd"]], "--transition-comment",
           f"Held (§72.2 rule 6): trigger `{b['cond']}` from {', '.join(b['trigger']['producers'])}; "
           f"decided by: {b['trigger']['by'] or 'see description'}. Undefer only when the trigger is decided.",
           check=False)

if not DRY:
    (BR_ROOT / ".bd_map.json" if BR_ROOT != ROOT else HERE / "bd_map.json").write_text(json.dumps(m, indent=1, sort_keys=True))
    br("sync", "--flush-only")
print(f"created {created}; map size {len(m)}")
