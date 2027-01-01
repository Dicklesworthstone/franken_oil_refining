#!/usr/bin/env python3
"""Generate `registries/gates.toml` from the plan's gate register (BD-086, partial; plan §64.5, §66, §70.17).

The register's rows are transcribed mechanically, never by hand (EDR-12: generated from one canonical source, never
maintained in two places):
  - plan §64.5 (the G-VV tier gates) and §66.2–§66.6, §66.9 and §66.10 give one row per canonical gate id: phase,
    kind, predicate text, Fail entry and owner;
  - §66.7 gives the exact aliases, the split ids and the retired ids;
  - Part XI's gate-to-producer index (§70.17) gives each key's producer beads and permitted disposition, and
    registers the arms (`G-DATA-SNAP-00:00a`, `G-RT-01:M0`, ...). An arm exists only if the index names it; a run
    naming any other arm is a missing binding (BD-086 "arms are registered, never invented").

The predicate digest (BD-086: "BLAKE3 of the canonical predicate text"):
  - the canonical text is the row's predicate cell exactly as the plan writes it, with `\\|` unescaped to `|`, NFC
    normalised, every run of whitespace collapsed to one space and the ends trimmed. Markdown is kept: the plan's
    characters are the authority, and nothing is reworded;
  - the digest is the plain BLAKE3 of the text's UTF-8 bytes (forl-types' `Digest32::of_content`, the digest `b3sum`
    prints), written as 64 lowercase hex digits: the form `xtask lint gate-ref` reads and BD-024's tests compute.
A §66.9 row's predicate is the register's summary of a predicate whose authoritative text lives in another Part, so
its row says `predicate_authority = "summary"` and names that Part in `predicate_home`. A cited-only row (§66.9) has
no predicate and no digest: it fails closed. So does an index key that is not a gate id and has no register row (PD-01, INV-RT-03,
FIRST-CONTRAST, W-4); a G- key with no row or alias is refused.

Usage:
  gen_gates.py [--plan DIR] [--output FILE]     write the registry (default registries/gates.toml)
  gen_gates.py --check [--plan DIR] [--output FILE]
                                                regenerate in memory and compare with the committed file

Exit: 0 written, or equal under --check; 8 under --check when the committed file differs from the plan (505
digest_mismatch: each differing gate is named, or the header alone); 5 when the plan cannot be transcribed (902
registry_load_rejected: a gate id in two register rows, an index key that resolves to no row or alias, a
predicate cell that is empty); 2 on a usage error or when `b3sum` is missing.
"""
import argparse
import os
import re
import subprocess
import sys
import unicodedata

REGISTER = "13_partX.md"
INDEX = "14_partXI.md"
PHASES = ["WK0", "M0", "M1", "M2", "M2-PILOT", "M2-PUBLIC", "M3", "M4", "M5", "M6"]
ORDER = {p: i for i, p in enumerate(PHASES)}
# §64.2: the claim kind each G-VV tier gates. RGR is the integrity control (it states no result).
TIER_KIND = {"RG0": "K", "RG1": "K", "RG2": "P", "RG3": "K", "RG4": "K", "RG5": "K", "RGV": "R", "RGX": "K",
             "RGO": "P", "RGR": "I"}
TIER_KIND_EXCEPTIONS = {"G-VV-RG2-04": "R"}   # §64.2: "ReconciliationPlausibility ... RG2 (FA)"; RG2-04 is FA conformance
CLAIM_KIND = {"P": "Parity", "K": "KnownAnswers", "R": "ReconciliationPlausibility", "F": "Performance"}
KINDS = set("PKRFIADX")
GID = r'(?:G|GATE|GRD|INV|INT|PK|PD)-[A-Z0-9][A-Z0-9-]*[A-Z0-9][a-z]?(?![A-Za-z])'
SUB_ALIASES = ["RESOLVE", "PACK", "THERMO", "OPT", "FA", "REPLAY"]  # §66.1: G-RESOLVE ... G-REPLAY <-> G-SUB-*
# Arms §70.17 registers in prose instead of in its generated index table. Each is read only while every `evidence`
# sentence is still in the index part (whitespace collapsed); a missing sentence, or the table listing the same arm,
# is 902, so this list cannot outlive the plan text it transcribes.
PROSE_ARMS = [
    {"gate": "G-GYM-01", "arm": "M2", "phase": "M2", "producers": ["BD-344.1"], "disposition": "Pass",
     "source": "§70.7 Shared M2 branch, in prose: its producer is a br child, so the generated index does not list it",
     "evidence": ["It also requires G-GYM-01:M2 (the `:m2_latency` arm,",
                  "with permitted verdict Pass. Its producer is BD-344.1, a child of BD-344 held in `br` (§72.2), so "
                  "the generated index does not list it."]},
]


class Refusal(Exception):
    def __init__(self, code, name, exit_code, message):
        super().__init__(message)
        self.code, self.name, self.exit_code = code, name, exit_code


def refuse_902(message):
    return Refusal(902, "registry_load_rejected", 5, message)


# ── text ─────────────────────────────────────────────────────────────────────────────────────────────────────────


def canonical(text):
    return re.sub(r"\s+", " ", unicodedata.normalize("NFC", text.replace("\\|", "|"))).strip()


def b3_many(blobs):
    """BLAKE3 of each blob, one `b3sum` process for all of them (files under a private directory)."""
    import tempfile
    with tempfile.TemporaryDirectory(prefix="forl-gates-") as d:
        paths = []
        for i, blob in enumerate(blobs):
            p = os.path.join(d, f"{i:05d}")
            with open(p, "wb") as f:
                f.write(blob)
            paths.append(p)
        out = subprocess.run(["b3sum", "--"] + paths, capture_output=True, check=True, text=True).stdout.splitlines()
    return [line.split()[0] for line in out]


def cells(line):
    parts = line.strip().replace("\\|", "\x00").strip("|").split("|")
    return [c.replace("\x00", "\\|").strip() for c in parts]


def ids_in(cell):
    """Gate ids named in a register id cell, ranges such as GRD-PUB-01..06 expanded. Text in parentheses is a note,
    never an id: `G-M3-FA (= G-SUB-FA production)` registers G-M3-FA only."""
    head = cell.replace("`", "").split("(")[0]
    out = []
    for m in re.finditer(GID + r"(?:\.\.(\d+))?", head):
        g, hi = m.group(0).split("..")[0], m.group(1)
        mm = re.match(r"(.*?)(\d+)$", g)
        if hi and mm:
            w = len(mm.group(2))
            out += [f"{mm.group(1)}{i:0{w}d}" for i in range(int(mm.group(2)), int(hi) + 1)]
        else:
            out.append(g)
    return out


def phase_of(text):
    """The phase a phase cell registers (`commit 1` is WK0; M2′ is M2-PUBLIC; `M0–M1` is M0; `HCW1 at M1` is M1).
    §66.4 has no phase column: its heading registers M1, never a phase named inside a predicate."""
    t = text.replace("`", "").replace("M2′", "M2-PUBLIC").strip()
    if re.match(r"commit\s*1\b", t):
        return "WK0"
    if re.match(r"Pilot\b", t):
        return "M2-PILOT"
    if re.match(r"(Public|both)\b", t):
        return "M2-PUBLIC"
    if re.match(r"M2\s+pilot\b", t, re.I):      # the §70.17 index's "M2 pilot" / "M2 public" rows
        return "M2-PILOT"
    if re.match(r"M2\s+public\b", t, re.I):
        return "M2-PUBLIC"
    ph = r"\b(WK0|M\d(?:-PILOT|-PUBLIC)?)(?![\w-])"
    m = re.match(ph, t) or re.search(ph, t)      # the leading phase (`M4 (W2 slice M3)` is M4), else the first named
    return m.group(1) if m else None


# ── the register (Part X) ────────────────────────────────────────────────────────────────────────────────────────


def read_register(text):
    rows, aliases, splits, retired, id_less = {}, {}, [], [], []
    section, header, tier = None, None, None
    for n, line in enumerate(text.split("\n"), 1):
        m = re.match(r"^###? (6[4-7](?:\.\d+)?)\b", line)
        if m:
            section, header = m.group(1), None
            if section.startswith("67"):
                break
            continue
        if section is None or not (section == "64.5" or section.startswith("66.")):
            continue
        if not line.startswith("|"):      # any other line ends a table; a tier heading names the next one's tier
            header = None
            m = re.match(r"^\*\*G-VV-(RG[0-9A-Z]+)\b", line)
            if m:
                tier = m.group(1)
            continue
        if line.startswith("|---"):
            continue
        c = cells(line)
        if header is None:
            header = c
            continue
        col = dict(zip(header, c))
        if section == "66.7":
            read_alias_row(col, aliases, splits, retired)
            continue
        ids = ids_in(c[0])
        if not ids:
            id_less.append({"section": section, "line": n, "cell": canonical(c[0])})
            continue
        row = register_row(section, tier, col, n)
        for g in ids:
            if g in rows and rows[g]["section"] == "64.5" and row.get("predicate_text", "").startswith("§64.5"):
                # a §66 row that points back to its §64.5 tier row (G-VV-RG2-06 in §66.5): one gate, whose explicit
                # Kind column outranks the §64.2 tier map, and whose branch is recorded beside the tier row's phase
                base = rows[g]
                base["kind"], base["kind_source"] = row["kind"], row["kind_source"]
                base["cross_reference"] = f"§{section}: {row['phase_text']} | {row['predicate_text']}"
                for k in ("fail_to", "owner"):
                    if k in row and k not in base:
                        base[k] = row[k]
                continue
            if g in rows:
                raise refuse_902(f"{g} has two register rows (§{rows[g]['section']} line {rows[g]['line']} and "
                                 f"§{section} line {n})")
            r = dict(row, id=g)
            if section == "64.5":
                t = re.match(r"G-VV-(RG[0-9A-Z]+)-", g)
                r["kind"] = TIER_KIND_EXCEPTIONS.get(g) or TIER_KIND[t.group(1) if t else tier]
                r["kind_source"] = "§64.2 tier map" + (" (RG2 FA)" if g in TIER_KIND_EXCEPTIONS else "")
            rows[g] = r
    for a, canon_id in list(aliases.items()):
        if a in rows:
            del aliases[a]           # a split that keeps its own id (G-SUB-FA, G-M3-SIMPLEX) stays canonical
    for k in range(len(SUB_ALIASES)):
        aliases.setdefault(f"G-{SUB_ALIASES[k]}", f"G-SUB-{SUB_ALIASES[k]}")
    return rows, aliases, splits, retired, id_less


def register_row(section, tier, col, line):
    get = lambda *names: next((col[k] for k in col for nm in names if k.startswith(nm)), "")
    pred = get("Pass predicate", "Predicate", "Mechanical rule", "Rule")   # §64.5's RGR and RGO tables name it so
    phase_cell = get("Phase") or get("Branch")
    if section == "66.4" and not phase_cell:
        phase_cell = "M1"
    phase = phase_of(phase_cell)
    if phase is None:
        raise refuse_902(f"§{section} line {line}: no phase in {phase_cell!r}")
    row = {"section": section, "line": line, "phase": phase, "phase_text": canonical(phase_cell)}
    kind = get("Kind").replace("*", "").strip()
    if section != "64.5":
        if kind not in KINDS:
            raise refuse_902(f"§{section} line {line}: kind {kind!r} is not one of P K R F I A D X")
        row["kind"], row["kind_source"] = kind, f"§{section} Kind column"
    home = get("§")
    if home:
        row["predicate_home"] = canonical(home)
    cited = re.match(r"\**\s*cited[- ]only", pred.replace("`", ""), re.I)
    if cited:
        row["cited_only"], row["cited_note"] = True, canonical(pred)
    else:
        if not canonical(pred):
            raise refuse_902(f"§{section} line {line}: empty predicate cell")
        row["predicate_text"] = canonical(pred)
        row["predicate_authority"] = "summary" if section == "66.9" else "register"
    ptr = re.match(r"\*Pointer to (" + GID + r")", pred.replace("`", ""))
    if ptr:
        row["pointer_to"] = ptr.group(1)
    for name, key in (("Fail", "fail_to"), ("Owner", "owner"), ("Planted", "planted_honest"), ("Subject", "subject")):
        v = canonical(get(name))
        if v:
            row[key] = v
    return row


def read_alias_row(col, aliases, splits, retired):
    ident, status, repl = (col.get(k, "") for k in ("Id", "Status", "Replacement"))
    st = status.replace("*", "").lower()
    if st.startswith("retired"):
        for a in ids_in(ident):
            retired.append({"from": a, "replacement": canonical(repl)})
    elif st.startswith("split"):
        into = ids_in_full(repl)
        for a in ids_in_full(ident):
            splits.append({"from": a, "into": into, "note": canonical(repl)})
    elif st.startswith("alias"):
        targets = ids_in_full(repl)
        sources = [g for g in ids_in_full(ident) if "<" not in g]
        if len(targets) >= 1 and not any(t.startswith("KILL") for t in targets) and "every" not in ident \
                and "…" not in ident:
            for a in sources:
                if not a.startswith("KILL"):
                    aliases[a] = targets[0]


def ids_in_full(cell):
    return [m.group(0) for m in re.finditer(GID, cell.replace("`", ""))]


# ── the gate-to-producer index (Part XI) ─────────────────────────────────────────────────────────────────────────


def read_index(text):
    keys, inside = [], False
    for n, line in enumerate(text.split("\n"), 1):
        if line.startswith("| First delivery or rerun |"):
            inside = True
            continue
        if not inside:
            continue
        if not line.startswith("|"):
            break
        if line.startswith("|---"):
            continue
        c = cells(line)
        phase = phase_of(c[0])
        if phase is None:
            raise refuse_902(f"{INDEX} line {n}: no phase in {c[0]!r}")
        for key in (k.strip().replace("`", "") for k in c[1].split(",")):
            if not key:
                continue
            gate, _, arm = key.partition(":")
            for g in ids_in(gate) or [gate]:
                keys.append({"gate": g, "arm": arm or None, "phase": phase, "phase_text": canonical(c[0]),
                             "producers": re.findall(r"BD-\d{3}(?:\.\d+)?", c[2]),
                             "disposition": canonical(c[3]), "line": n})
    return keys


# ── assembly ─────────────────────────────────────────────────────────────────────────────────────────────────────


# §66.1 (EDR GA-14): how often a statistical gate passes a good subject and a bad one. Each row is read off the gate's own
# predicate: trials, fewest and most hits that pass, then the rate and P(pass) for a good and for a bad subject. The strings
# behind them must stand in the predicate, or the row is out of date. forl-vv works the chances out again from the rule.
COUNTED = {
    "G-CVC-02": (200, 170, 190, (0.90, 0.987), None, ["170 ≤ hits ≤ 190 of 200", "P(pass) = 0.987 at p_good 0.90"]),
    "G-GYM-05": (400, 0, 29, (0.05, 0.9810), (0.10, 0.0357),
                 ["≤ 29/400", "p_good = .05 → P(pass) 0.9810", "p_bad = .10 → 0.0357"]),
    "G-M1-HINDCAST-W1": (7, 6, 7, (0.90, 0.850), (0.50, 0.063),
                         ["≥ 6/7 scored shocks", "P(pass) 0.850 at p_good = 0.90", "0.063 at p_bad = 0.50"]),
    "G-M1-RECON": (200, 170, 190, (0.90, 0.987), None,
                   ["interval coverage in [85%, 95%]", "n = 200: P(pass) 0.987 at 0.90"]),
    "G-M2PUB-HINDCAST": (18, 14, 18, (0.90, 0.972), (0.50, 0.015),
                         ["≥ 14/18 in band", "P(pass) 0.972 at 0.90", "0.015 at 0.50"]),
    "G-RET-06": (1000, 0, 38, (0.025, 0.9949), (0.05, 0.0433),
                 ["N = 1,000 null runs", "≤ 38 alarms", "0.9949 at p_good = 2.5%", "0.0433 at p_bad = 5%"]),
    "G-SG-01": (40, 36, 40, (0.95, 0.952), (0.80, 0.076),
                ["40 tasks, ≥ 36 correct", "p_good = 0.95 → 0.952", "p_bad = 0.80 → 0.076"]),
    "G-SG-02": (32, 27, 32, (0.90, 0.906), (0.70, 0.051),
                ["≥ 27/32 seeded tasks", "0.906 at 90% accuracy", "0.051 at 70%"]),
    # a sign test at α = .05 on 40 pairs passes from 26 wins on
    "G-SG-03": (40, 26, 40, (0.75, 0.946), (0.50, 0.040),
                ["40 paired tasks", "sign test α = .05", "power 0.946 at a 75% win rate", "0.040 at 50%"]),
    "G-SG-04": (60, 58, 60, (0.98, 0.881), (0.90, 0.053), ["≥ 58/60", "P(pass) 0.881 at 0.98", "0.053 at 0.90"]),
    "G-WAR-04": (300, 0, 21, (0.05, 0.9514), (0.10, 0.0458),
                 ["exactly 300 terminal live salts", "≤ 21 misses", "recomputed 0.9514 / 0.5577 / 0.0458"]),
}
# The study declares them before the run; without them the run is refused (715). G-SP-07 is here because BD-155 registers its
# alternative, and the plan's numbers are only the default.
IN_STUDY_DECL = ["G-CVC-01", "G-GYM-02", "G-GYM-03", "G-GYM-04", "G-GYM-11", "G-GYM-12", "G-INTEG-03", "G-INTEG-04",
                 "G-M0-CROSSWALK", "G-M0-FIDELITY", "G-M1-ANCHOR-LIFT", "G-M1-GYM-POWER", "G-M1-REVEALED-SLATE",
                 "G-M4-CALIB-CLAIM", "G-M5-W2", "G-MKT-01", "G-MKT-02", "G-Q001", "G-RET-05", "G-RET-08", "G-SP-07",
                 "G-SR-IDENT-TEST", "G-VV-RGX-01", "G-VV-RGX-03", "G-VV-RGX-04", "G-WAR-05", "G-WAR-06", "G-XT-02", "G-XT-08"]
# They use one of the words below and sample nothing: a study's field, a bound of an optimum, "no OC applies", a limit on one
# score, one planted effect that is found or not, a fixture with a known answer, a search, and CI for continuous integration.
NOT_STATISTICAL = ["G-CLK-ORDER", "G-GYM-01", "G-M2P-FINDING", "G-TA-01", "G-VV-RG1-03", "G-VV-RG2-03", "G-VV-RGX-02",
                   "G-WAR-03", "INT-AS-001"]
# A gate that samples and uses none of these words is not found. Add the word when one turns up.
STATISTICAL_WORDS = re.compile(r"P\(pass\)|P\(all|p_good|p_bad|StudyDecl|\bOC\b|Clopper|binomial|sign test|confidence|"
                               r"upper bound|one-sided|α|Spearman|bootstrap|TOST|\bMDE\b|\bCI\b|simultaneous interval|"
                               r"post-selection interval|nominal rate|size and power|power arm|coverage to|"
                               r"false-promotion rate|\bMC (?:error|SE)\b|unit-root")


def operating_characteristics(rows):
    """Give each statistical row its `oc`, and refuse a predicate that speaks of statistics and is in no list."""
    for gate, r in rows.items():
        text = r.get("predicate_text", "")
        listed = [t for t in (COUNTED, IN_STUDY_DECL, NOT_STATISTICAL) if gate in t]
        if len(listed) > 1 or bool(listed) != bool(STATISTICAL_WORDS.search(text)):
            raise refuse_902(f"{gate}: its predicate {'speaks' if text and not listed else 'does not speak'} of statistics, "
                             f"and it is in {len(listed)} of COUNTED, IN_STUDY_DECL and NOT_STATISTICAL")
        if gate in IN_STUDY_DECL:
            r["statistical"], r["oc"] = True, "{ study_decl = true }"
        if gate in COUNTED:
            trials, least, most, good, bad, evidence = COUNTED[gate]
            gone = [e for e in evidence if e not in text]
            if gone:
                raise refuse_902(f"{gate}: {gone[0]!r} is no longer in its predicate; update COUNTED")
            parts = [f"trials = {trials}", f"at_least = {least}", f"at_most = {most}", f"p_good = {good[0]}",
                     f"pass_at_good = {good[1]}"]
            if bad:
                parts += [f"p_bad = {bad[0]}", f"pass_at_bad = {bad[1]}"]
            r["statistical"], r["oc"] = True, "{ " + ", ".join(parts) + " }"
    missing = [g for g in [*COUNTED, *IN_STUDY_DECL, *NOT_STATISTICAL] if g not in rows]
    if missing:
        raise refuse_902(f"{missing[0]} is listed as statistical or not, and is no row of the register")


def build(plan_dir):
    with open(os.path.join(plan_dir, REGISTER), "rb") as f:
        reg_bytes = f.read()
    with open(os.path.join(plan_dir, INDEX), "rb") as f:
        idx_bytes = f.read()
    rows, aliases, splits, retired, id_less = read_register(reg_bytes.decode())
    for k in read_index(idx_bytes.decode()):
        g = k["gate"]
        if g not in rows and g in aliases and aliases[g] in rows:
            k["via_alias"], g = g, aliases[g]
        if g not in rows:
            if not re.match(r"(G|GATE|GRD)-", g):   # PD-, INV-, FIRST-CONTRAST, W-4: an index key with no
                                                    # register row is registered here and fails closed
                rows[g] = {"id": g, "section": "index", "line": k["line"], "phase": k["phase"],
                           "phase_text": k["phase_text"], "cited_only": True,
                           "cited_note": "a §70.17 index key with no §64.5/§66 register row: no predicate is "
                                         "registered, so it fails closed (§66.9)"}
            else:
                raise refuse_902(f"{INDEX} line {k['line']}: index key {k['gate']} has no register row or alias")
        entry = {"phase": k["phase"], "producers": k["producers"], "disposition": k["disposition"]}
        if "via_alias" in k:
            entry["via_alias"] = k["via_alias"]
        if k["arm"]:
            arms = rows[g].setdefault("arms", {})
            if k["arm"] in arms:
                raise refuse_902(f"{INDEX} line {k['line']}: arm {g}:{k['arm']} listed twice")
            arms[k["arm"]] = entry
        else:
            rows[g].setdefault("index", []).append(entry)
    flat = re.sub(r"\s+", " ", idx_bytes.decode())
    for p in PROSE_ARMS:
        missing = [e for e in p["evidence"] if e not in flat]
        if missing or p["gate"] not in rows:
            raise refuse_902(f"{INDEX}: the prose arm {p['gate']}:{p['arm']} is no longer in the plan "
                             f"({missing[0] if missing else 'no row'!r}); update PROSE_ARMS")
        arms = rows[p["gate"]].setdefault("arms", {})
        if p["arm"] in arms:
            raise refuse_902(f"{INDEX}: arm {p['gate']}:{p['arm']} is in the index table and in PROSE_ARMS; drop the "
                             "PROSE_ARMS entry")
        arms[p["arm"]] = {k: p[k] for k in ("phase", "producers", "disposition", "source")}
    for a, canon_id in aliases.items():
        if canon_id in rows:
            rows[canon_id].setdefault("aliases", []).append(a)
    operating_characteristics(rows)
    ordered = sorted(rows.values(), key=lambda r: r["id"])
    texts = [r["predicate_text"] for r in ordered if "predicate_text" in r]
    digests = iter(b3_many([t.encode() for t in texts] + [reg_bytes, idx_bytes]))
    for r in ordered:
        if "predicate_text" in r:
            r["predicate_digest"] = next(digests)
        if r.get("kind") in CLAIM_KIND:
            r["claim_kind"] = CLAIM_KIND[r["kind"]]
    reg_digest, idx_digest = next(digests), next(digests)
    return ordered, splits, retired, id_less, reg_digest, idx_digest


# ── TOML ─────────────────────────────────────────────────────────────────────────────────────────────────────────


def q(s):
    out = ['"']
    for ch in s:
        if ch in '"\\':
            out.append("\\" + ch)
        elif ord(ch) < 0x20 or ord(ch) == 0x7F:
            out.append(f"\\u{ord(ch):04X}")
        else:
            out.append(ch)
    return "".join(out + ['"'])


def arr(xs):
    return "[" + ", ".join(q(x) for x in xs) + "]"


def entry_toml(e):
    parts = [f"phase = {q(e['phase'])}", f"producers = {arr(e['producers'])}", f"disposition = {q(e['disposition'])}"]
    if "via_alias" in e:
        parts.append(f"via_alias = {q(e['via_alias'])}")
    if "source" in e:
        parts.append(f"source = {q(e['source'])}")
    return "{ " + ", ".join(parts) + " }"


ROW_KEYS = ["section", "phase", "phase_text", "kind", "claim_kind", "kind_source", "predicate_authority",
            "predicate_home", "predicate_text", "predicate_digest", "cited_only", "cited_note", "pointer_to",
            "cross_reference",
            "fail_to", "owner", "planted_honest", "subject", "statistical"]


def render(ordered, splits, retired, id_less, reg_digest, idx_digest):
    out = [
        "# The FORL gate register (BD-086, partial): one row per canonical gate id, transcribed from the plan by",
        "# scripts/gates/gen_gates.py. Do not edit by hand: change the plan, then regenerate (`--check` names drift).",
        "# A row's predicate digest is the BLAKE3 of utf8(predicate_text), as b3sum prints it; a GateRunRef",
        "# carries it (§66.1, FE-41). Arms exist only where §70.17 registers them: in its index table, or in its prose",
        "# (an arm with a `source`).",
        "schema_version = 1",
        'predicate_digest_rule = "BLAKE3 of the UTF-8 bytes of predicate_text (no tag): the digest b3sum prints"',
        "predicate_canonical_form = " + q("the plan's predicate cell; \\| unescaped; NFC; whitespace runs collapsed "
                                          "to one space; trimmed; markdown kept"),
        "alias_rule = " + q("every GATE-<X> reads as G-<X> (ADR-006, §66.1); exact aliases are listed on their "
                            "canonical rows"),
        "# The plan parts (planning/plan_parts/) transcribed, by name and BLAKE3: a location is never recorded.",
        f"source_register = {q(REGISTER)}",
        f"source_register_blake3 = {q(reg_digest)}",
        f"source_index = {q(INDEX)}",
        f"source_index_blake3 = {q(idx_digest)}",
        f"gate_count = {len(ordered)}",
        "",
    ]
    for r in ordered:
        out.append("[[gate]]")
        out.append(f"id = {q(r['id'])}")
        for k in ROW_KEYS:
            if k not in r:
                continue
            v = r[k]
            out.append(f"{k} = " + ("true" if v is True else q(v)))
        if "oc" in r:
            out.append(f"oc = {r['oc']}")
        if r.get("aliases"):
            out.append(f"aliases = {arr(sorted(r['aliases']))}")
        if r.get("index"):
            out.append("index = [" + ", ".join(entry_toml(e) for e in r["index"]) + "]")
        if r.get("arms"):
            out.append("arms = [")
            for arm in sorted(r["arms"]):
                e = r["arms"][arm]
                out.append("  " + entry_toml(dict(e)).replace("{ ", "{ arm = " + q(arm) + ", ", 1) + ",")
            out.append("]")
        out.append("")
    for s in splits:
        out += ["[[split]]", f"from = {q(s['from'])}", f"into = {arr(s['into'])}", f"note = {q(s['note'])}", ""]
    for t in retired:
        out += ["[[retired]]", f"from = {q(t['from'])}", f"replacement = {q(t['replacement'])}", ""]
    for i in id_less:
        out += ["[[id_less_row]]", f"section = {q(i['section'])}", f"cell = {q(i['cell'])}",
                "note = " + q("a register row with no gate id: not a gate, listed so nothing is dropped silently"),
                ""]
    return "\n".join(out).rstrip("\n") + "\n"


def blocks(text):
    """{gate id: its [[gate]] block} plus the header, for naming drift."""
    out, cur, key = {}, [], "header"
    for line in text.split("\n"):
        if line.startswith("[["):
            out[key] = "\n".join(cur)
            cur, key = [line], None
            continue
        if key is None and line.startswith(("id = ", "from = ", "section = ")):
            key = line
        cur.append(line)
    out[key or "trailer"] = "\n".join(cur)
    return out


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--plan", default="planning/plan_parts")
    ap.add_argument("--output", default="registries/gates.toml")
    ap.add_argument("--check", action="store_true")
    a = ap.parse_args(argv)
    try:
        subprocess.run(["b3sum", "--version"], capture_output=True, check=True)
    except (OSError, subprocess.CalledProcessError):
        print('{"refused": true, "reason": "b3sum is required"}', file=sys.stderr)
        return 2
    try:
        built = build(a.plan)
    except Refusal as e:
        print(f'{{"refused": true, "code": {e.code}, "name": "{e.name}", "message": {q(str(e))}}}', file=sys.stderr)
        return e.exit_code
    except OSError as e:
        print(f'{{"refused": true, "code": 506, "name": "input_missing", "message": {q(str(e))}}}', file=sys.stderr)
        return 5
    text = render(*built)
    if a.check:
        try:
            with open(a.output, encoding="utf-8") as f:
                old = f.read()
        except OSError as e:
            print(f'{{"refused": true, "code": 506, "name": "input_missing", "message": {q(str(e))}}}',
                  file=sys.stderr)
            return 5
        if old == text:
            print(f'{{"check": "equal", "gates": {len(built[0])}}}')
            return 0
        new_b, old_b = blocks(text), blocks(old)
        differ = sorted(k for k in set(new_b) | set(old_b) if new_b.get(k) != old_b.get(k))
        print(f'{{"refused": true, "code": 505, "name": "digest_mismatch", "differing": {len(differ)}, '
              f'"first": {q(differ[0] if differ else "")}}}')
        for k in differ[:40]:
            print(f"  differs: {k}" + ("" if k in old_b else " (absent from the committed file)")
                  + ("" if k in new_b else " (absent from the plan)"))
        return 8
    tmp = a.output + ".tmp"
    with open(tmp, "w", encoding="utf-8") as f:
        f.write(text)
        f.flush()
        os.fsync(f.fileno())
    os.replace(tmp, a.output)
    print(f'{{"written": {q(a.output)}, "gates": {len(built[0])}}}')
    return 0


if __name__ == "__main__":
    sys.exit(main())
