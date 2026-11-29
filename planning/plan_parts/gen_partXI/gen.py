#!/usr/bin/env python3
"""Generate Part XI (§70-§72) from bead DSL files and a prose template. Validates the bead graph."""
import re, sys, pathlib, collections

D = pathlib.Path(__file__).parent
ORD = {"WK0": 0, "M0": 1, "M1": 2, "M2": 3, "M2-PILOT": 3, "M2-PUBLIC": 3, "M3": 4, "M4": 5, "M5": 6, "M6": 7}
LOGS = {"e2e", "refusal", "receipt", "gate", "archive", "ingest", "perf", "seal", "authority", "study",
        "forecast", "human", "wip"}
EXEMPT = {"outreach", "archive", "forecast", "blind-vintage"}
GATE_KEY = re.compile(r"[A-Z][A-Z0-9]*(?:-[A-Z0-9]+)+[a-z]?(?::[A-Za-z0-9]+(?:-[A-Za-z0-9]+)*)?")
# The index also carries evidence that has a home outside the gate register.
OTHER_PREDICATES = {"INV-RT-03": "58.8", "FIRST-CONTRAST": "66.4",
                    "MARKED-SEASON-CHECKS": "37.5", "W-4": "56"}
# Per-kill cells of the §70.17 kill index that differ from the generic row: kill -> (phase cell, decision record).
KILL_INDEX_OVERRIDES = {
    "KILL-VV-COST": ("WK0 (measured; binds M1+ per §67.2)",
                     "NotFired or Pending at WK0; Fired, NotFired or Pending from M1"),
    "KILL-VV-FOOLED": ('M0 (recorded at every exit from M0; §67.2 "M0 onward")',
                       "Fired, NotFired or Pending (§70.2 rule 6) at each exit for its phase scope; a cited `Revoked` "
                       "row fails the exit (§67.3)"),
}
# Per-kill note appended to the decider cell of the §70.17 kill index, where the decision is recorded by a child bead
# or completed by a later scoped record: kill -> note.
KILL_DECIDER_NOTES = {
    "KILL-WF-01": "(BD-267.4 records NotFired or Pending; the turnaround half and any Fired are in BD-347.1's M4-scoped "
                  "completion record citing BD-267.4's digest; BD-268 reads that record)",
}
# Per-bead permitted-verdict text in the generated exit inventories, where the bead's named fallback must be spelled
# out: BD id -> verdict cell.
XV_OVERRIDES = {
    "BD-275": "Pass, or Fail/Pending under its registered scoped disposition (named fallback: calibrated L1/L2 path "
              "runs, L3 calibration-only; claims withheld)",
}


def predicate_sections(register):
    sections = {}
    section = None
    for line in register.splitlines():
        heading = re.match(r"^##(?:#)? (\d+(?:\.\d+)?)\b", line)
        if heading:
            section = heading[1]
        if not (section == "64.5" or (section and section.startswith("66.") and section != "66.7")):
            continue
        if not line.startswith("| "):
            continue
        cell = line.split("|", 2)[1].strip()
        for match in re.finditer(r"[A-Z][A-Z0-9]*(?:-[A-Z0-9]+)+[a-z]?(?:\.\.(\d+))?", cell):
            key, _, _ = match[0].partition("..")
            high = match[1]
            if high:
                number = re.search(r"\d+$", key)
                if not number:
                    raise SystemExit(f"§{section}: invalid gate range {match[0]}")
                prefix = key[:number.start()]
                for n in range(int(number[0]), int(high) + 1):
                    sections.setdefault(prefix + str(n).zfill(len(number[0])), section)
            else:
                # A §66 pointer to an earlier full predicate does not displace it.
                sections.setdefault(key, section)
    if "G-M6-REPLAY" in sections:
        sections["G-SUB-REPLAY:M6"] = sections["G-M6-REPLAY"]
    return sections


register = (D.parent / "13_partX.md").read_text()
predicates = predicate_sections(register)
kill_section = register.split("\n### 67.2 ", 1)[1].split("\n### 67.3 ", 1)[0]
registered_kills = re.findall(r"^\|\s*\**(KILL-[A-Z0-9-]+)\**(?:\s*\([^|]*\))?\s*\|", kill_section, re.M)


def predicate_section(key):
    base = key.split(":", 1)[0]
    section = predicates.get(key) or predicates.get(base) or OTHER_PREDICATES.get(base)
    if section:
        return section
    if re.fullmatch(r"PD-0[1-8]", base):
        return "64.6"
    raise SystemExit(f"{key}: no predicate in the gate register or evidence index")


# permitted verdict of a producer at a phase exit (rendered in the generated exit inventories)
XV = {"pass": "Pass, with its §66 record or acceptance evidence",
      "scoped": "Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld)",
      "decision": "Fired with the named fallback's acceptance passed, or NotFired (§67)",
      "readout": "a recorded readout; the measured verdict itself does not block",
      "cond": "Pass, or NotTriggered with the trigger evidence; a pending trigger blocks",
      "exit": "the earlier exit record closed",
      "observed": "observed: recorded if available, never blocks (FE-04)"}

wps, beads = [], []
cur = None
for fname in ["beads_a.txt", "beads_b.txt", "beads_c.txt"]:
    lines = (D / fname).read_text().split("\n")
    i = 0
    while i < len(lines):
        ln = lines[i]
        if ln.startswith("# WP-"):
            parts = [p.strip() for p in ln[2:].split("|")]
            wid, phase, name, code, crates, gates, home = parts
            assert phase in ORD, (wid, phase)
            assert home.startswith("§"), (wid, "missing plan section")
            cur = dict(id=wid, phase=phase, name=name, code=code, crates=crates, gates=gates, home=home, beads=[])
            wps.append(cur)
        elif ln.startswith("@ "):
            parts = [p.strip() for p in ln[2:].split("|")]
            key, pri, deps, logs = parts[:4]
            flags = parts[4] if len(parts) > 4 else ""
            t = lines[i + 1]; a = lines[i + 2]
            assert t.startswith("T ") and a.startswith("A "), key
            fl = dict(f.split("=", 1) for f in flags.split()) if flags else {}
            assert "id" in fl, f"{key}: every bead needs a pinned id= (ids are never renumbered)"
            b = dict(key=key, pri=int(pri), deps=[] if deps == "-" else deps.split(), logs=logs.split(),
                     title=t[2:].strip(), acc=a[2:].strip(), ex=fl.get("ex"), cond=fl.get("cond"),
                     xv=fl.get("xv"), exit=fl.get("exit"), n=int(fl["id"]), obs=[], trig=None, inputs=[],
                     wp=cur["id"], phase=cur["phase"],
                     gates=fl["gate"].split(",") if fl.get("gate") else [],
                     kills=fl["kill"].split(",") if "kill" in fl else [], index_verdict=None)
            assert b["xv"] in (None,) + tuple(XV), (key, b["xv"])
            j = i + 3
            while j < len(lines) and lines[j][:2] in ("O ", "C ", "I ", "P "):
                if lines[j].startswith("O "):
                    b["obs"] = lines[j][2:].split()
                elif lines[j].startswith("P "):
                    b["inputs"].extend(lines[j][2:].split())
                elif lines[j].startswith("I "):
                    assert b["gates"] and b["index_verdict"] is None, (key, lines[j])
                    b["index_verdict"] = lines[j][2:].strip()
                    assert b["index_verdict"], (key, "empty gate index verdict")
                else:
                    pr, _, by = lines[j][2:].partition("|")
                    b["trig"] = (pr.split(), by.strip())
                j += 1
            assert (b["trig"] is None) == (b["cond"] is None), f"{key}: cond= and a C line go together"
            for l in b["logs"]:
                assert l in LOGS, (key, l)
            if b["ex"]:
                assert b["ex"] in EXEMPT, key
            beads.append(b); cur["beads"].append(b)
            i = j - 1
        i += 1

# validation
idx = {}
errs = []
seen_n = {}
deciders = {}
for pos, b in enumerate(beads, 1):
    if b["key"] in idx:
        errs.append(f"duplicate key {b['key']}")
    if b["n"] in seen_n:
        errs.append(f"duplicate id BD-{b['n']:03d} ({b['key']}, {seen_n[b['n']]})")
    seen_n[b["n"]] = b["key"]
    b["pos"] = pos
    b["bd"] = f"BD-{b['n']:03d}"
    idx[b["key"]] = b
for b in beads:
    if any(not GATE_KEY.fullmatch(gate) for gate in b["gates"]):
        errs.append(f"{b['key']}: invalid gate key in {b['gates']}")
    if len(set(b["gates"])) != len(b["gates"]):
        errs.append(f"{b['key']}: repeated gate key")
    for kill in b["kills"]:
        if kill not in registered_kills:
            errs.append(f"{b['key']}: unknown §67.2 kill {kill!r}")
        elif kill in deciders:
            errs.append(f"{b['key']}: duplicate decider for {kill} (already {deciders[kill]['bd']})")
        else:
            deciders[kill] = b
    for d in b["deps"]:
        if d not in idx:
            errs.append(f"{b['key']}: unknown dep {d}")
        elif idx[d]["pos"] >= b["pos"]:
            errs.append(f"{b['key']}: dep {d} not listed earlier")
        elif ORD[idx[d]["phase"]] > ORD[b["phase"]]:
            errs.append(f"{b['key']}: dep {d} is in a later phase")
    if len(set(b["deps"])) != len(b["deps"]):
        errs.append(f"{b['key']}: repeated dep")
for kill in registered_kills:
    if kill not in deciders:
        errs.append(f"{kill}: no deciding bead")
for kill in KILL_INDEX_OVERRIDES:
    if kill not in registered_kills:
        errs.append(f"KILL_INDEX_OVERRIDES: unknown §67.2 kill {kill}")
for kill in KILL_DECIDER_NOTES:
    if kill not in registered_kills:
        errs.append(f"KILL_DECIDER_NOTES: unknown §67.2 kill {kill}")
for bd in XV_OVERRIDES:
    if bd not in {b["bd"] for b in beads}:
        errs.append(f"XV_OVERRIDES: unknown bead {bd}")
REF = re.compile(r"⟦([a-z0-9_]+)⟧")
for b in beads:
    for k in b["obs"] + b["inputs"] + (b["trig"][0] if b["trig"] else []):
        if k not in idx:
            errs.append(f"{b['key']}: unknown observed/trigger/input key {k}")
    for k in b["obs"]:
        if k in b["deps"]:
            errs.append(f"{b['key']}: {k} is both a dependency and observed")
    if b["obs"] and not b["exit"]:
        errs.append(f"{b['key']}: only exit beads observe")
exit_by_phase = {b["exit"]: b for b in beads if b["exit"]}
for b in beads:
    if not b["gates"]:
        continue
    phase = "M2" if b["phase"] == "M2-PUBLIC" else b["phase"]
    exit_bead = exit_by_phase.get(phase)
    if exit_bead is None or b["key"] not in exit_bead["deps"] + exit_bead["obs"]:
        errs.append(f"{b['bd']}: gate producer must be listed directly on the {phase} exit (dependency or observation)")
for b in beads:
    for k in REF.findall(b["acc"] + b["title"]):
        if k not in idx:
            errs.append(f"{b['key']}: unknown ref {k}")
# prerequisite lint: a bead an acceptance names as required or consumed must be a graph ancestor or trigger producer
if not errs:
    anc = {}
    for b in beads:
        a_ = set()
        for d in b["deps"]:
            a_ |= {d} | anc[d]
        anc[b["key"]] = a_
    PRE = re.compile(r"\b(?:requires|consumes|needs)\b[^.;⟦]{0,40}⟦([a-z0-9_]+)⟧", re.I)
    for b in beads:
        for k in dict.fromkeys(b["inputs"] + PRE.findall(b["acc"])):
            if k not in anc[b["key"]] and not (b["trig"] and k in b["trig"][0]):
                errs.append(f"{b['key']}: acceptance requires {k}, which is not an ancestor or trigger producer")
if errs:
    print("\n".join(errs)); sys.exit(1)

def sub(text):
    def r(m):
        k = m.group(1)
        if k not in idx:
            raise SystemExit(f"unknown ref {k}")
        return idx[k]["bd"]
    return REF.sub(r, text)

LAST = f"BD-{max(b['n'] for b in beads):03d}"
# graph facts
depth, pred = {}, {}
for b in beads:
    if b["deps"]:
        best = max(b["deps"], key=lambda d: (depth[d], -idx[d]["n"]))
        depth[b["key"]] = depth[best] + 1; pred[b["key"]] = best
    else:
        depth[b["key"]] = 1; pred[b["key"]] = None
end = max(beads, key=lambda b: (depth[b["key"]], -b["n"]))["key"]
chain = []
k = end
while k:
    chain.append(k); k = pred[k]
chain.reverse()
edges = sum(len(b["deps"]) for b in beads)
roots = [b for b in beads if not b["deps"]]
indeg_out = collections.Counter()
for b in beads:
    for d in b["deps"]:
        indeg_out[d] += 1
top_fan = indeg_out.most_common(5)

# m1 chain (to m1exit)
def chain_to(k):
    c = []
    while k:
        c.append(k); k = pred[k]
    return list(reversed(c))

phase_counts = collections.OrderedDict()
for b in beads:
    ph = b["phase"]
    phase_counts.setdefault(ph, []).append(b)
ex_counts = collections.Counter(b["ex"] for b in beads if b["ex"])
cond_beads = [b for b in beads if b["cond"]]
epics = [b for b in beads if b["title"].startswith("EPIC")]
pri_counts = collections.Counter(b["pri"] for b in beads)

# WP-level graph and transitive reduction
wpidx = {w["id"]: w for w in wps}
wdeps = {w["id"]: set() for w in wps}
for b in beads:
    for d in b["deps"]:
        if idx[d]["wp"] != b["wp"]:
            wdeps[b["wp"]].add(idx[d]["wp"])
order = [w["id"] for w in wps]
reach = {}
for w in order:
    r = set()
    for d in wdeps[w]:
        r |= {d} | reach[d]
    reach[w] = r
red = {}
for w in order:
    ds = wdeps[w]
    red[w] = sorted([d for d in ds if not any(d in reach[o] for o in ds if o != d)], key=order.index)

def short(w):
    return w.replace("WP-", "")

def esc(s):
    return s.replace("|", "\\|")

def title_cell(b):
    t = b["title"]
    tags = []
    if b["ex"]:
        tags.append(f"exempt: {b['ex']}")
    if b["cond"]:
        tags.append(f"conditional: {b['cond']}")
    if tags:
        t += " *(" + "; ".join(tags) + ")*"
    return esc(sub(t))

def runs_(bs):
    ns = sorted(b["n"] for b in bs); out = []; a = p = ns[0]
    for n in ns[1:]:
        if n == p + 1:
            p = n; continue
        out.append((a, p)); a = p = n
    out.append((a, p))
    return ", ".join(f"BD-{x:03d}" if x == y else f"BD-{x:03d}–BD-{y:03d}" for x, y in out)
runs = runs_
# render WP table
wp_rows = ["| WP | Name | Codename | Phase | Owner crates and features | Prerequisite WPs (reduced) | Acceptance gates | Beads |",
           "|---|---|---|---|---|---|---|---|"]
for w in wps:
    bs = w["beads"]
    rng = f"{runs(bs)} ({len(bs)})"
    pre = ", ".join(short(x) for x in red[w["id"]]) or "—"
    wp_rows.append(f"| {w['id']} | {esc(w['name'])} | {w['code']} | {w['phase']} | {esc(w['crates'])} | {pre} | "
                   f"{esc(w['gates'])} | {rng} |")
WP_TABLE = "\n".join(wp_rows)

# bead tables
out = []
for w in wps:
    pre = ", ".join(red[w["id"]]) or "none"
    out.append(f"#### {w['id']} · {w['name']} ({w['phase']}; {w['code']})\n")
    out.append(f"Owner crates: {w['crates']}. Gates: {w['gates']}. Prerequisite WPs: {pre}. "
               f"Plan sections: {w['home']}.\n")
    out.append("| Bead | P | Title | Depends on | Acceptance (test) | Log |")
    out.append("|---|---|---|---|---|---|")
    for b in w["beads"]:
        deps = ", ".join(idx[d]["bd"] for d in b["deps"]) or "—"
        acceptance = sub(b["acc"])
        if b["gates"]:
            produced = ", ".join(f"{key} (§{predicate_section(key)} predicate)" for key in b["gates"])
            acceptance += f" Produces {produced}."
        for kill in b["kills"]:
            acceptance += f" Decides {kill} (§67.2 trigger)."
        out.append(f"| {b['bd']} | {b['pri']} | {title_cell(b)} | {deps} | {esc(acceptance)} | "
                   f"{' '.join(b['logs'])} |")
    out.append("")
BEAD_TABLES = "\n".join(out).rstrip()

def rng(ph):
    return runs(phase_counts[ph])

phase_names = {"WK0": "WK0", "M0": "M0", "M1": "M1", "M2": "M2 (shared)", "M2-PILOT": "M2-PILOT",
               "M2-PUBLIC": "M2-PUBLIC", "M3": "M3", "M4": "M4", "M5": "M5", "M6": "M6"}
pc_rows = ["| Phase | Beads | Range | Exempt | Conditional | Epic |", "|---|---|---|---|---|---|"]
for ph, bs in phase_counts.items():
    pc_rows.append(f"| {phase_names[ph]} | {len(bs)} | {runs(bs)} | "
                   f"{sum(1 for b in bs if b['ex'])} | {sum(1 for b in bs if b['cond'])} | "
                   f"{sum(1 for b in bs if b['title'].startswith('EPIC'))} |")
pc_rows.append(f"| **Total** | **{len(beads)}** | BD-001–{LAST} | {sum(ex_counts.values())} | "
               f"{len(cond_beads)} | {len(epics)} |")
PHASE_COUNTS = "\n".join(pc_rows)

chain_txt = " → ".join(idx[k]["bd"] for k in chain)
m1c = chain_to("m1exit")
GRAPH = "\n".join([
    f"- **Beads:** {len(beads)} (BD-001–{LAST}); **edges:** {edges}; **cycles:** 0 (every dependency "
    f"is listed earlier, so the order is a topological order); **backward-phase edges:** 0.",
    f"- **Roots (ready on day one):** {len(roots)}: {', '.join(b['bd'] for b in roots)}.",
    f"- **Longest chain:** {len(chain)} beads, {chain_txt}.",
    f"- **Longest chain to the M1 exit ({idx['m1exit']['bd']}):** {len(m1c)} beads.",
    f"- **Highest fan-out:** " + "; ".join(f"{idx[k]['bd']} ({idx[k]['title'].split(':')[0].split(' (')[0]}) "
                                           f"blocks {c}" for k, c in top_fan) + ".",
    f"- **Priorities:** " + ", ".join(f"P{p} {pri_counts[p]}" for p in sorted(pri_counts)) + ".",
    f"- **Exempt from the WIP numerator:** {sum(ex_counts.values())} (" +
    ", ".join(f"{k} {v}" for k, v in sorted(ex_counts.items())) + f"); **conditional:** {len(cond_beads)} (" +
    ", ".join(b["bd"] for b in cond_beads) + f"); **epic (split at the preceding exit):** {len(epics)}.",
])
READY = "\n".join(f"| {b['bd']} | {b['pri']} | {title_cell(b)} | {b['wp']} |" for b in roots)
READY = "| Bead | P | Title | WP |\n|---|---|---|---|\n" + READY

# Gate-to-producer index (§70.17). Phase and gate/arm ids come from the producer bead.
index_phase = {"M2": "M2 shared", "M2-PILOT": "M2 pilot", "M2-PUBLIC": "M2 public"}
index_rows = ["| First delivery or rerun | Canonical gate or arm | Producer | Permitted disposition |",
              "|---|---|---|---|"]
for b in beads:
    if not b["gates"]:
        continue
    phase = index_phase.get(b["phase"], b["phase"])
    gates = ", ".join(b["gates"])
    verdict = b["index_verdict"] or "Pass"
    index_rows.append(f"| {phase} | {gates} | {b['bd']} | {esc(verdict)} |")
GATE_INDEX = "\n".join(index_rows)

kill_rows = ["| Canonical kill | Decider WP phase | Decider | Decision record |", "|---|---|---|---|"]
for kill in registered_kills:
    b = deciders[kill]
    phase, record = KILL_INDEX_OVERRIDES.get(kill, (b["phase"], "Fired, NotFired or Pending (§70.2 rule 6)"))
    decider = b["bd"] + (" " + KILL_DECIDER_NOTES[kill] if kill in KILL_DECIDER_NOTES else "")
    kill_rows.append(f"| {kill} | {esc(phase)} | {esc(decider)} | {esc(record)} |")
KILL_INDEX = "\n".join(kill_rows)

# generated exit inventories (§70.17) and conditional-bead triggers (§72.2 rule 6)
def exit_title(b):
    title = title_cell(b)
    if b["kills"]:
        title += f" (decides {', '.join(b['kills'])})"
    return title

ex_out = []
for b in beads:
    if not b["exit"]:
        continue
    ex_out.append(f"**{b['exit']} exit, {b['bd']}:** {exit_title(b)}.\n")
    ex_out.append("| Producer | Gate, arm, decision or slice | Permitted verdict at this exit |")
    ex_out.append("|---|---|---|")
    for d in b["deps"]:
        p_ = idx[d]
        cls = "exit" if p_["exit"] else (p_["xv"] or ("cond" if p_["cond"] else "pass"))
        ex_out.append(f"| {p_['bd']} | {exit_title(p_)} | {esc(XV_OVERRIDES.get(p_['bd'], XV[cls]))} |")
    for d in b["obs"]:
        p_ = idx[d]
        ex_out.append(f"| {p_['bd']} | {exit_title(p_)} | {XV['observed']} |")
    ex_out.append("")
EXITS = "\n".join(ex_out).rstrip()
cd_rows = ["| Bead | Trigger | Trigger producer | Decided by | Until decided |", "|---|---|---|---|---|"]
for b in cond_beads:
    pr, by = b["trig"]
    cd_rows.append(f"| {b['bd']} | `{b['cond']}` | {', '.join(idx[k]['bd'] for k in pr)} | {esc(sub(by))} | "
                   f"held; not offered by the ready-set selector |")
CONDS = "\n".join(cd_rows)
tmpl = (D / "tmpl.md").read_text()
vals = dict(WP_TABLE=WP_TABLE, BEAD_TABLES=BEAD_TABLES, PHASE_COUNTS=PHASE_COUNTS, GRAPH=GRAPH, READY=READY,
            NBEADS=str(len(beads)), NEDGES=str(edges), NWPS=str(len(wps)), CHAIN=str(len(chain)),
            NROOTS=str(len(roots)), LASTBD=LAST, EXITS=EXITS, CONDS=CONDS, GATE_INDEX=GATE_INDEX, KILL_INDEX=KILL_INDEX)
for ph in phase_counts:
    vals[f"RANGE_{ph}"] = rng(ph)
    vals[f"COUNT_{ph}"] = str(len(phase_counts[ph]))
def fill(m):
    k = m.group(1)
    if k not in vals:
        raise SystemExit(f"unknown placeholder {k}")
    return vals[k]
text = re.sub(r"\{\{([A-Z0-9_-]+)\}\}", fill, tmpl)
text = sub(text)
import textwrap
LIST = re.compile(r"^(\s*)((?:[-*]|\d+\.)\s+)")
def kind(ln):
    if not ln.strip(): return "blank"
    if ln.startswith("```"): return "fence"
    if ln.lstrip().startswith("|"): return "table"
    if ln.startswith("#"): return "head"
    if LIST.match(ln): return "list"
    return "text"
def rewrap(text, width=118):
    lines = text.split("\n"); out = []; i = 0; code = False
    while i < len(lines):
        ln = lines[i]; k = kind(ln)
        if k == "fence":
            code = not code; out.append(ln); i += 1; continue
        if code or k in ("blank", "table", "head"):
            out.append(ln); i += 1; continue
        j = i + 1
        while j < len(lines) and kind(lines[j]) == "text" and not code:
            j += 1
        para = lines[i:j]
        if max(len(x) for x in para) <= width:
            out.extend(para)
        else:
            m = LIST.match(para[0])
            lead = (m.group(1) + m.group(2)) if m else re.match(r"^\s*", para[0]).group(0)
            body = " ".join([para[0][len(lead):].strip()] + [x.strip() for x in para[1:]])
            out.extend(textwrap.wrap(body, width=width, initial_indent=lead, subsequent_indent=" " * len(lead),
                                     break_on_hyphens=False, break_long_words=False))
        i = j
    return "\n".join(out)
text = rewrap(text)
outp = pathlib.Path(sys.argv[1])
outp.write_text(text)
print(f"beads {len(beads)} edges {edges} wps {len(wps)} chain {len(chain)} roots {len(roots)}")
print("lines", text.count("\n"))
print("phase", {k: len(v) for k, v in phase_counts.items()})
print("chain", [idx[k]["bd"] + ":" + k for k in chain])
