#!/usr/bin/env python3
"""FORL owner-ruling registry: the Day-1 checker, the packet renderer and the delivery receipt (bead BD-001; plan
§69.1–§69.4, §70.2 rule 7, §70.13, §70.16, §63.9, §62.1, §72.2).

`registries/owner_rulings.toml` is the single home of owner-ruling state (§69.1, DESIGN). This script needs no
workspace build: Python 3.11+ stdlib (`tomllib`) and the `b3sum` CLI for BLAKE3. BD-032 replays the same fixtures
against the compiled `forl-registry` parser once the workspace exists.

Subcommands:
  check      the "owner-rulings Day-1 checker": schema, ids, aliases, blockers, digests, ADR files, evidence links;
  render     generate docs/owner/packet.md and docs/owner/rulings_rendering.md (never hand-edited; byte-stable);
  deliver    append a `human`-profile record (role, act, UTC, artefact digests) to evidence/BD-001/delivery.jsonl;
  verify-delivery  the latest `packet_delivered` record's digests must equal the files on disk.

Exit codes: 0 pass | 3 schema rejection | 5 input missing or unreadable | 8 integrity (a digest that does not match
its bytes). Declared budget (§72.2 rule 8): cores 1, memory <= 256 MiB, wall <= 60 s; each check records what it used.
People appear by role only (§72.2 rule 10).
"""
import argparse
import datetime as dt
import json
import os
import platform
import re
import resource
import subprocess
import sys
import time
import tomllib
import unicodedata

SCHEMA = "forl.owner_rulings.v1"
ROW_DOMAIN = "forl.owner_rulings.row.v1\n"
BUDGET = {"cores": 1, "memory_mib": 256, "wall_s": 60}
HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
PLAN_X = os.path.join("planning", "plan_parts", "13_partX.md")

ID_RE = re.compile(r"^OPEN-(?:OWN-\d{2}|[A-Z][A-Z0-9]*-\d{2})$")  # §60.9: OPEN-<AREA>-<NN>, OPEN-OWN-<NN>, OPEN-<TOKEN>-<NN>
ALIAS_RE = re.compile(r"^(?:OPEN-OWN-U\d{2}|OPEN-[A-Z][A-Z0-9]*-\d{2}|DR-\d{2}|DR-X\d+-\d+)$")
BEAD_RE = re.compile(r"^BD-\d{3}(?:\.\d+)?$")
ADR_RE = re.compile(r"^ADR-(\d{3})(?:[-_.].*)?\.md$")
EMAIL_RE = re.compile(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}")
OWN_IDS = [f"OPEN-OWN-{n:02d}" for n in range(1, 22)]
BLOCKERS = {"OPEN-OWN-02", "OPEN-OWN-04", "OPEN-OWN-15", "OPEN-OWN-17", "OPEN-OWN-18", "OPEN-OWN-19"}  # §69.4, FE-17
OWNER_ROUTED = ["OPEN-DATA-03", "OPEN-DEL-01", "OPEN-DEL-03", "OPEN-SEC-01"]
SUPERSEDED_REQUIRED = ["OPEN-SEC-02"]
LEAD_ROW = "OPEN-R1-04"
STATUSES = ("Default", "Ruled", "Superseded")
REQUIRED = ("id", "alias", "owner_role", "decider", "question", "options", "deciding_evidence", "default",
            "default_digest", "status", "decide_by", "recommendation", "cost_of_default", "reversible", "blocks",
            "durable_output_blocker", "row_digest")
TEXT_FIELDS = ("owner_role", "decider", "question", "deciding_evidence", "default", "recommendation",
               "cost_of_default", "reversible")
ROLES = ("delivery lead", "owner", "lead", "archive owner")
ACTS = ("packet_generated", "packet_delivered")


# ── digests and canonical bytes ─────────────────────────────────────────────────────────────────────────────────
def b3(data):
    if isinstance(data, str):
        data = data.encode("utf-8")
    return "blake3:" + subprocess.run(["b3sum", "--no-names", "-"], input=data, capture_output=True,
                                      check=True).stdout.decode().strip()


def b3_file(path):
    with open(path, "rb") as fh:
        return b3(fh.read())


def default_digest(text):
    """BLAKE3 over the default's canonical UTF-8 text (NFC, no surrounding whitespace; the checker refuses others)."""
    return b3(text)


def canonical_row(row):
    body = {k: v for k, v in row.items() if k != "row_digest"}
    return json.dumps(body, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def row_digest(row):
    return b3(ROW_DOMAIN + canonical_row(row))


# ── the §69.2 tables, read from the plan (the checker's source for R1 aliases) ──────────────────────────────────
def cells(line):
    """Split one markdown table row on `|` that is neither escaped nor inside backticks."""
    out, cur, tick, i = [], [], False, 0
    s = line.strip()
    while i < len(s):
        c = s[i]
        if c == "\\" and i + 1 < len(s) and s[i + 1] == "|":
            cur.append("|"); i += 2; continue
        if c == "`":
            tick = not tick
        if c == "|" and not tick:
            out.append("".join(cur).strip()); cur = []
        else:
            cur.append(c)
        i += 1
    out.append("".join(cur).strip())
    return out[1:-1] if s.startswith("|") and s.endswith("|") else out


def plan_section(text, start, end):
    i = text.index(start)
    j = text.index(end, i)
    return text[i:j]


def plan_table(section, header_first_cell, header_second_cell):
    lines = section.splitlines()
    for k, line in enumerate(lines):
        c = cells(line) if line.startswith("|") else []
        if len(c) > 1 and c[0] == header_first_cell and c[1] == header_second_cell:
            head = c
            rows = []
            for l2 in lines[k + 2:]:
                if not l2.startswith("|"):
                    break
                rows.append(dict(zip(head, cells(l2))))
            return head, rows
    raise KeyError(f"table with header {header_first_cell!r} | {header_second_cell!r} not found")


def plan_tables(plan_path):
    with open(plan_path, encoding="utf-8") as fh:
        text = fh.read()
    sec = plan_section(text, "### 69.2 The owner-ruling packet", "### 69.3")
    _, queue = plan_table(sec, "Ruling", "Decider")
    _, items = plan_table(sec, "ID", "R1 alias")
    return text, queue, items


def parse_aliases(cell):
    """Alias ids in a §69.2 "R1 alias" cell. `OPEN-OWN-U03, -U11` expands the short form; claim ids (C008) are not
    aliases and are returned separately."""
    cell = cell.replace("**", "")
    aliases = []
    for m in re.finditer(r"OPEN-OWN-U\d{2}(?:\s*,\s*-U\d{2})*|OPEN-[A-Z][A-Z0-9]*-\d{2}|DR-X\d+-\d+|DR-\d{2}", cell):
        tok = m.group(0)
        if tok.startswith("OPEN-OWN-U"):
            parts = [p.strip() for p in tok.split(",")]
            aliases.append(parts[0])
            aliases += ["OPEN-OWN" + p for p in parts[1:]]
        else:
            aliases.append(tok)
    claims = re.findall(r"\bC\d{3}\b", cell)
    seen = []
    for a in aliases:
        if a not in seen:
            seen.append(a)
    return seen, claims


def plan_r1_aliases(plan_path):
    _, _, items = plan_tables(plan_path)
    return {row["ID"]: parse_aliases(row["R1 alias"])[0] for row in items}


# ── TOML emission (the builder and the tests write registries with it; tomllib reads them back) ─────────────────
def tq(s):
    """A TOML basic string. JSON escapes are valid TOML escapes; DEL and other controls are escaped explicitly."""
    out = json.dumps(s, ensure_ascii=False)
    return re.sub(r"[\x7f]", lambda m: "\\u%04x" % ord(m.group(0)), out)


def tv(v):
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, int):
        return str(v)
    if isinstance(v, str):
        return tq(v)
    if isinstance(v, list):
        if not v:
            return "[]"
        if all(isinstance(x, str) and len(x) < 40 for x in v):
            return "[" + ", ".join(tq(x) for x in v) + "]"
        return "[\n" + "".join(f"  {tv(x)},\n" for x in v) + "]"
    raise TypeError(f"no TOML form for {type(v).__name__}")


def tk(k):
    """A TOML key: bare when it can be, quoted otherwise (a dotted bare key would nest a table)."""
    return k if re.match(r"^[A-Za-z0-9_-]+$", k) else tq(k)


ROW_ORDER = ("id", "alias", "claims", "owner_role", "decider", "status", "adr", "evidence", "in_force",
             "durable_output_blocker", "queue_rank", "packet_section", "question", "options", "default",
             "default_digest", "deciding_evidence", "recommendation", "cost_of_default", "cost_detail", "reversible",
             "notes", "read_by", "row_digest")
SUB_ORDER = ("decide_by", "blocks", "sources")


def dump_registry(reg):
    out = ["# FORL owner-ruling registry (plan §69.1, DESIGN): the single home of owner-ruling state.",
           "# Generated rows are edited only by an ADR (status Ruled) or an evidence-linked supersession; the packet",
           "# docs/owner/packet.md is generated from this file by scripts/owner/owner_rulings.py render.",
           "# default_digest = BLAKE3(default text, UTF-8 NFC). row_digest = BLAKE3(\"forl.owner_rulings.row.v1\\n\" ||",
           "# canonical JSON of the row without row_digest: sorted keys, compact separators, UTF-8).", ""]
    out.append("[registry]")
    for k, v in reg["registry"].items():
        out.append(f"{tk(k)} = {tv(v)}")
    for row in reg["ruling"]:
        out += ["", "[[ruling]]"]
        keys = [k for k in ROW_ORDER if k in row] + sorted(k for k in row if k not in ROW_ORDER and k not in SUB_ORDER)
        for k in keys:
            out.append(f"{tk(k)} = {tv(row[k])}")
        for sub in SUB_ORDER:
            if sub in row:
                out.append(f"[ruling.{sub}]")
                for k, v in row[sub].items():
                    out.append(f"{tk(k)} = {tv(v)}")
    return "\n".join(out) + "\n"


def seal(reg):
    """Recompute every row's default_digest and row_digest, and the declared row count (builder and fixtures)."""
    for row in reg["ruling"]:
        row["default_digest"] = default_digest(row["default"])
        row["row_digest"] = row_digest(row)
    reg["registry"]["row_count"] = len(reg["ruling"])
    back = tomllib.loads(dump_registry(reg))
    if back != reg:
        raise ValueError("the registry does not survive a TOML round trip")
    return reg


def load(path):
    with open(path, "rb") as fh:
        return tomllib.load(fh)


# ── the Day-1 checker ───────────────────────────────────────────────────────────────────────────────────────────
class Rejections:
    def __init__(self):
        self.items = []

    def add(self, row, field, rule, detail, kind="schema"):
        self.items.append({"row": row, "field": field, "rule": rule, "detail": detail, "kind": kind})

    def exit_code(self):
        kinds = {r["kind"] for r in self.items}
        return 8 if "integrity" in kinds else 5 if "input" in kinds else 3 if kinds else 0


def _strings(obj):
    if isinstance(obj, str):
        yield obj
    elif isinstance(obj, list):
        for x in obj:
            yield from _strings(x)
    elif isinstance(obj, dict):
        for x in obj.values():
            yield from _strings(x)


def _link_path(root, link):
    return os.path.join(root, link.split("#", 1)[0])


def check(reg_path, root=REPO, plan_path=None, bead_map=None):
    rej = Rejections()
    plan_path = plan_path or os.path.join(root, PLAN_X)
    try:
        reg = load(reg_path)
    except FileNotFoundError:
        rej.add("-", "-", "registry_missing", reg_path, "input")
        return rej, None
    except (tomllib.TOMLDecodeError, UnicodeDecodeError) as e:
        rej.add("-", "-", "toml_unparsable", str(e))
        return rej, None
    try:
        r1 = plan_r1_aliases(plan_path)
    except (OSError, KeyError, ValueError) as e:
        rej.add("-", "-", "plan_unreadable", f"{plan_path}: {e}", "input")
        r1 = {}
    beads = None
    if bead_map:
        try:
            with open(bead_map, encoding="utf-8") as fh:
                beads = set(json.load(fh))
        except (OSError, ValueError) as e:
            rej.add("-", "-", "bead_map_unreadable", f"{bead_map}: {e}", "input")

    head = reg.get("registry")
    rows = reg.get("ruling")
    if not isinstance(head, dict) or head.get("schema") != SCHEMA:
        rej.add("-", "registry.schema", "schema_unsupported", f"expected {SCHEMA}")
    if not isinstance(rows, list) or not rows:
        rej.add("-", "ruling", "no_rows", "the registry holds no [[ruling]] rows")
        return rej, reg
    if isinstance(head, dict) and head.get("row_count") != len(rows):
        rej.add("-", "registry.row_count", "row_count_mismatch",
                f"declared {head.get('row_count')!r}, found {len(rows)}")

    seen_ids, seen_alias = {}, {}
    for idx, row in enumerate(rows):
        rid = row.get("id") if isinstance(row.get("id"), str) else f"<row {idx + 1}>"
        # required fields
        for f in REQUIRED:
            v = row.get(f)
            if v is None or (isinstance(v, str) and not v.strip()):
                rej.add(rid, f, "field_missing", f"required field {f!r} is missing or empty")
        for f in TEXT_FIELDS:
            if f in row and not isinstance(row[f], str):
                rej.add(rid, f, "field_type", "must be a string")
        if "options" in row and (not isinstance(row["options"], list) or not row["options"]
                                 or not all(isinstance(o, str) and o.strip() for o in row["options"])):
            rej.add(rid, "options", "field_missing", "options must be a non-empty list of non-empty strings")
        if "alias" in row and not (isinstance(row["alias"], list) and all(isinstance(a, str) for a in row["alias"])):
            rej.add(rid, "alias", "field_type", "alias must be a list of strings")
        if "durable_output_blocker" in row and not isinstance(row["durable_output_blocker"], bool):
            rej.add(rid, "durable_output_blocker", "field_type", "must be true or false")
        # ids and aliases (§60.9 grammar; one row per item, OPEN-DEL-02 resolves to OPEN-DATA-03)
        if isinstance(row.get("id"), str):
            if not ID_RE.match(row["id"]):
                rej.add(rid, "id", "id_unparsable", "expected OPEN-OWN-<NN>, OPEN-<AREA>-<NN> or OPEN-<TOKEN>-<NN>")
            if row["id"] in seen_ids or row["id"] in seen_alias:
                rej.add(rid, "id", "duplicate_id",
                        f"also row {seen_ids.get(row['id']) or 'alias of ' + seen_alias[row['id']]}")
            seen_ids.setdefault(row["id"], rid)
        for a in row.get("alias") or []:
            if not isinstance(a, str):
                continue
            if not ALIAS_RE.match(a):
                rej.add(rid, "alias", "alias_unparsable", f"{a!r}: expected OPEN-OWN-U<NN> or another OPEN/DR id")
            if a in seen_ids or a in seen_alias:
                rej.add(rid, "alias", "duplicate_id", f"{a} is already {seen_ids.get(a) or 'an alias of ' + seen_alias[a]}")
            seen_alias.setdefault(a, rid)
        # FE-24: every R1 alias §69.2 lists is on the row
        if isinstance(row.get("id"), str) and row["id"] in r1:
            missing = [a for a in r1[row["id"]] if a not in (row.get("alias") or [])]
            if missing:
                rej.add(rid, "alias", "r1_alias_missing", f"§69.2 lists {', '.join(missing)}")
        # default text and its digest
        d = row.get("default")
        if isinstance(d, str) and d:
            if unicodedata.normalize("NFC", d) != d or d != d.strip():
                rej.add(rid, "default", "default_not_canonical", "the default must be NFC with no surrounding space")
            elif row.get("default_digest") != default_digest(d):
                rej.add(rid, "default_digest", "default_digest_mismatch",
                        f"recorded {row.get('default_digest')}, bytes give {default_digest(d)}", "integrity")
        # status: Default | Ruled{adr} | Superseded (evidence-linked)
        st = row.get("status")
        if st not in STATUSES:
            rej.add(rid, "status", "status_unknown", f"{st!r}: expected one of {', '.join(STATUSES)}")
        if st == "Ruled":
            adr = row.get("adr")
            if not isinstance(adr, str) or not adr:
                rej.add(rid, "adr", "ruled_without_adr", "status Ruled names no ADR file (§69.1 lint)")
            elif not ADR_RE.match(os.path.basename(adr)) or int(ADR_RE.match(os.path.basename(adr)).group(1)) < 30:
                rej.add(rid, "adr", "adr_unparsable", f"{adr}: expected ADR-<NNN>[-slug].md numbered from ADR-030")
            elif not os.path.isfile(os.path.join(root, adr)):
                rej.add(rid, "adr", "ruled_without_adr", f"status Ruled but the ADR file {adr} does not exist (§69.1 lint)")
            else:
                with open(os.path.join(root, adr), encoding="utf-8", errors="replace") as fh:
                    if row.get("id") not in fh.read():
                        rej.add(rid, "adr", "adr_does_not_name_row", f"{adr} does not name {row.get('id')}")
        elif "adr" in row:
            rej.add(rid, "adr", "adr_without_ruling", f"an ADR is named but the status is {st!r}")
        if st == "Superseded":
            ev = row.get("evidence")
            if not isinstance(ev, list) or not ev:
                rej.add(rid, "evidence", "superseded_without_evidence", "a Superseded record needs an evidence link")
            else:
                for link in ev:
                    if not isinstance(link, str) or not os.path.isfile(_link_path(root, link)):
                        rej.add(rid, "evidence", "evidence_link_broken", f"{link!r} names no file in the repository")
        if st == "Default" and row.get("in_force") != "until ADR":
            rej.add(rid, "in_force", "default_not_marked", "a Default row is marked in_force = \"until ADR\"")
        # decide_by = {bead, date?}; blocks = {beads, artifact_classes, refusal_codes}
        db = row.get("decide_by")
        if isinstance(db, dict):
            if not isinstance(db.get("bead"), list) or not all(isinstance(b, str) for b in db["bead"]):
                rej.add(rid, "decide_by.bead", "field_type", "a list of bead ids")
            if not isinstance(db.get("text"), str) or not db["text"].strip():
                rej.add(rid, "decide_by.text", "field_missing", "the plan's decide-by wording")
            if "date" in db:
                try:
                    dt.date.fromisoformat(db["date"])
                except (TypeError, ValueError):
                    rej.add(rid, "decide_by.date", "date_unparsable", f"{db['date']!r}")
        elif db is not None:
            rej.add(rid, "decide_by", "field_type", "decide_by must be a table {bead, text, date?}")
        bl = row.get("blocks")
        if isinstance(bl, dict):
            for k in ("beads", "artifact_classes", "refusal_codes"):
                if not isinstance(bl.get(k), list) or not all(isinstance(x, str) for x in bl[k]):
                    rej.add(rid, f"blocks.{k}", "field_missing", "a list (empty only for a Superseded record)")
            if st != "Superseded" and isinstance(bl.get("artifact_classes"), list) and not bl["artifact_classes"]:
                rej.add(rid, "blocks.artifact_classes", "field_missing", "a live row names what it holds back")
            for code in bl.get("refusal_codes") or []:
                if isinstance(code, str) and not re.match(r"^\d{3} [a-z_]+$", code):
                    rej.add(rid, "blocks.refusal_codes", "refusal_code_unparsable", f"{code!r}: expected '<NNN> <name>'")
        elif bl is not None:
            rej.add(rid, "blocks", "field_type", "blocks must be a table {beads, artifact_classes, refusal_codes}")
        bead_refs = (list((db or {}).get("bead") or []) if isinstance(db, dict) else []) + \
                    (list((bl or {}).get("beads") or []) if isinstance(bl, dict) else []) + list(row.get("read_by") or [])
        for b in bead_refs:
            if not isinstance(b, str) or not BEAD_RE.match(b):
                rej.add(rid, "beads", "bead_id_unparsable", f"{b!r}")
            elif beads is not None and b not in beads:
                rej.add(rid, "beads", "bead_unknown", f"{b} is not in the bead map")
        # roles only, never personal data (§72.2 rule 10)
        for s in _strings(row):
            if EMAIL_RE.search(s):
                rej.add(rid, "-", "personal_data", "an e-mail address; rows name roles only")
                break
        # the row's recorded digest equals its bytes (P1 rulings S5 D2, D3)
        if isinstance(row.get("row_digest"), str) and row["row_digest"] != row_digest(row):
            rej.add(rid, "row_digest", "row_digest_mismatch",
                    f"recorded {row['row_digest']}, bytes give {row_digest(row)}", "integrity")

    by_id = {r.get("id"): r for r in rows if isinstance(r.get("id"), str)}
    # 21 OPEN-OWN rows, ids 01..21, exactly once; no unknown OPEN-OWN number
    for oid in OWN_IDS:
        if oid not in by_id:
            rej.add(oid, "id", "own_row_missing", "every OPEN-OWN-01..21 row exists exactly once (spine §6; FE-24)")
    for r in rows:
        if isinstance(r.get("id"), str) and r["id"].startswith("OPEN-OWN-") and r["id"] not in OWN_IDS and ID_RE.match(r["id"]):
            rej.add(r["id"], "id", "own_row_unknown", "the plan defines OPEN-OWN-01..21 only")
    for oid in OWNER_ROUTED + SUPERSEDED_REQUIRED + [LEAD_ROW]:
        if oid not in by_id:
            rej.add(oid, "id", "owner_routed_row_missing", "an owner-routed row (§69.2, §70.16, §63.9, §62.1) is absent")
    if "OPEN-DATA-03" in by_id and "OPEN-DEL-02" not in (by_id["OPEN-DATA-03"].get("alias") or []):
        rej.add("OPEN-DATA-03", "alias", "alias_missing", "one row keyed OPEN-DATA-03 with alias OPEN-DEL-02 (P1 S1 G01-11)")
    # durable-output blockers: exactly 02, 04, 15, 17, 18, 19 (§69.4; FE-17); never 03
    for r in rows:
        rid = r.get("id")
        if not isinstance(rid, str) or not isinstance(r.get("durable_output_blocker"), bool):
            continue
        if rid in BLOCKERS and not r["durable_output_blocker"]:
            rej.add(rid, "durable_output_blocker", "blocker_flag_missing", "a §69.4 durable-output blocker")
        if rid not in BLOCKERS and r["durable_output_blocker"]:
            rej.add(rid, "durable_output_blocker", "blocker_flag_wrong",
                    "only OPEN-OWN-02, -04, -15, -17, -18 and -19 block durable output (§69.4; FE-17)")
    # OPEN-SEC-02 is an evidence-linked Superseded record
    s2 = by_id.get("OPEN-SEC-02")
    if s2 is not None and s2.get("status") != "Superseded":
        rej.add("OPEN-SEC-02", "status", "superseded_required", "resolved by evidence (R2): status Superseded")
    # OPEN-R1-04 (P3R-R1 row 40): exactly once, owner_role lead, status Default or Ruled with its ADR
    r104 = [r for r in rows if r.get("id") == LEAD_ROW]
    if len(r104) == 1:
        if r104[0].get("owner_role") != "lead":
            rej.add(LEAD_ROW, "owner_role", "open_r1_04_role", "OPEN-R1-04 is ratified by the lead role (P1 S1 G01-Q9)")
        if r104[0].get("status") not in ("Default", "Ruled"):
            rej.add(LEAD_ROW, "status", "open_r1_04_status", "Default, or Ruled with its ADR file")
        wanted = {"BD-059", "BD-282"}
        got = set((r104[0].get("blocks") or {}).get("beads") or []) if isinstance(r104[0].get("blocks"), dict) else set()
        if not wanted <= got:
            rej.add(LEAD_ROW, "blocks.beads", "open_r1_04_blocks", "blocks names BD-059 and BD-282 (P3R-R1 row 40)")
    for r in rows:
        if r.get("owner_role") == "lead" and r.get("id") != LEAD_ROW:
            rej.add(r.get("id", "-"), "owner_role", "lead_row_unexpected", "only OPEN-R1-04 is lead-ratified here")
    # the ruling queue: ranks 1..N, contiguous, date-bound asks first, OPEN-DATA-03 first
    queue = [r for r in rows if r.get("packet_section") == "queue"]
    ranks = sorted(r.get("queue_rank") for r in queue if isinstance(r.get("queue_rank"), int))
    if ranks != list(range(1, len(queue) + 1)):
        rej.add("-", "queue_rank", "queue_rank_invalid", f"ranks {ranks} are not 1..{len(queue)}")
    else:
        ordered = sorted(queue, key=lambda r: r["queue_rank"])
        dated = [isinstance(r.get("decide_by"), dict) and "date" in r["decide_by"] for r in ordered]
        if dated != sorted(dated, reverse=True):
            rej.add("-", "queue_rank", "dated_asks_not_first", "date-bound asks come first (§69.2)")
        if ordered and ordered[0].get("id") != "OPEN-DATA-03":
            rej.add(ordered[0].get("id", "-"), "queue_rank", "queue_head", "OPEN-DATA-03 heads the queue (§69.2)")
    for r in rows:
        sec = r.get("packet_section")
        want = "superseded" if r.get("status") == "Superseded" else "lead" if r.get("owner_role") == "lead" else "queue"
        if sec != want:
            rej.add(r.get("id", "-"), "packet_section", "packet_section_wrong", f"{sec!r}, expected {want!r}")
    return rej, reg


def counts(reg):
    rows = reg["ruling"]
    return {"rows": len(rows), "declared": reg["registry"].get("row_count"),
            "open_own": sum(1 for r in rows if str(r.get("id", "")).startswith("OPEN-OWN-")),
            "owner_routed": [r["id"] for r in rows if r.get("id") in OWNER_ROUTED],
            "superseded": [r["id"] for r in rows if r.get("status") == "Superseded"],
            "lead_ratified": [r["id"] for r in rows if r.get("owner_role") == "lead"],
            "durable_output_blockers": sorted(r["id"] for r in rows if r.get("durable_output_blocker") is True),
            "status": {s: sum(1 for r in rows if r.get("status") == s) for s in STATUSES}}


def host_triple():
    return f"{platform.machine()}-{platform.system().lower()}"


def cmd_check(a):
    t0 = time.monotonic()
    rej, reg = check(a.registry, root=a.root, plan_path=a.plan, bead_map=a.bead_map)
    wall = time.monotonic() - t0
    rss = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss + resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    rss_mib = rss / (1024 * 1024) if sys.platform == "darwin" else rss / 1024
    code = rej.exit_code()
    out = {"check": "owner-rulings Day-1 checker", "registry": os.path.relpath(a.registry, a.root),
           "verdict": "accepted" if code == 0 else "rejected", "exit": code, "rejections": rej.items,
           "budget": BUDGET, "used": {"wall_s": round(wall, 3), "max_rss_mib": round(rss_mib, 1)},
           "within_budget": wall <= BUDGET["wall_s"] and rss_mib <= BUDGET["memory_mib"]}
    if code == 0:
        out["counts"] = counts(reg)
        out["registry_blake3"] = b3_file(a.registry)
    for r in rej.items:
        print(f"REJECTED {r['row']} {r['field']}: {r['rule']}: {r['detail']}", file=sys.stderr)
    if a.log:
        rec = {"profile": "gate", "utc": utcnow(), "gate": "BD-001-day1-checker", **out,
               "verifier": {"script": os.path.relpath(os.path.abspath(__file__), a.root),
                            "blake3": b3_file(os.path.abspath(__file__))},
               "trust_root": {"registry": os.path.relpath(a.registry, a.root),
                              "blake3": b3_file(a.registry) if os.path.isfile(a.registry) else None},
               "host": host_triple()}
        append_jsonl(a.log, rec)
    print(json.dumps(out, sort_keys=True))
    return code


# ── the packet and the WK0 rendering ────────────────────────────────────────────────────────────────────────────
def md_cell(s):
    return s.replace("|", "\\|").replace("\n", " ")


def decide_by_text(row):
    db = row["decide_by"]
    return db["text"]


def render_rendering(reg, reg_digest):
    rows = [r for r in reg["ruling"] if r.get("durable_output_blocker")]
    rows.sort(key=lambda r: r["id"])
    out = ["# WK0 owner-ruling rendering: the durable-output blockers", "",
           f"Generated from `registries/owner_rulings.toml` (`{reg_digest}`) by `scripts/owner/owner_rulings.py "
           "render`. Do not edit by hand. Plan §70.2 rule 7 and §69.4: only these six rulings block durable output, "
           "each only for the artifacts named. BD-280 reads this rendering at WK0, and `forl doctor --rulings` "
           "(BD-101.2) must reproduce it byte for byte from M0.", "",
           "| Ruling | Beads | Held artifact | Effective default | Status | Default digest |",
           "|---|---|---|---|---|---|"]
    for r in rows:
        beads = ", ".join(r["blocks"]["beads"])
        held = "; ".join(r["blocks"]["artifact_classes"])
        status = r["status"] + (" (in force until ADR)" if r["status"] == "Default" else f" ({r.get('adr')})")
        out.append(f"| {r['id']} | {beads} | {md_cell(held)} | {md_cell(r['default'])} | {status} | "
                   f"`{r['default_digest']}` |")
    out += ["", "OPEN-OWN-03 is not a durable-output blocker: the pilot sponsor decides a branch, not a format (§69.4)."]
    return "\n".join(out) + "\n"


def _row_section(r, level="###"):
    alias = f" (alias {', '.join(r['alias'])})" if r["alias"] else ""
    out = [f"{level} {r['id']}{alias}", ""]
    out.append(f"- **Question.** {r['question']}")
    out.append("- **Options.**")
    out += [f"  - {o}" for o in r["options"]]
    if r["status"] == "Superseded":
        out.append(f"- **Resolution.** {r['default']} Digest `{r['default_digest']}`.")
        out.append("- **Evidence.** " + "; ".join(f"`{e}`" for e in r["evidence"]))
    else:
        tail = "in force until ADR" if r["status"] == "Default" else f"ruled by `{r.get('adr')}`"
        out.append(f"- **Fail-closed default** ({tail}). {r['default']} Digest `{r['default_digest']}`.")
    out.append(f"- **Deciding evidence.** {r['deciding_evidence']}")
    out.append(f"- **Decider.** {r['decider']} (`owner_role = \"{r['owner_role']}\"`)")
    date = f" Date: {r['decide_by']['date']}." if "date" in r["decide_by"] else ""
    beads = f" Beads: {', '.join(r['decide_by']['bead'])}." if r["decide_by"]["bead"] else ""
    out.append(f"- **Decide by.** {r['decide_by']['text']}.{date}{beads}")
    out.append(f"- **Recommendation.** {r['recommendation']}")
    out.append(f"- **Cost of keeping the default.** {r['cost_of_default']}")
    if r.get("cost_detail"):
        out.append("- **What that cost means.**")
        out += [f"  - {c}" for c in r["cost_detail"]]
    out.append(f"- **Reversible?** {r['reversible']}")
    bl = r["blocks"]
    out.append("- **Blocks.**")
    out.append(f"  - Beads: {', '.join(bl['beads']) or 'none'}")
    out.append("  - Artifacts: " + ("; ".join(bl["artifact_classes"]) or "none"))
    out.append(f"  - Refusal codes: {', '.join('`' + c + '`' for c in bl['refusal_codes']) or 'none'}")
    if r.get("read_by"):
        out.append(f"- **Read by id and digest.** {', '.join(r['read_by'])}")
    if r.get("claims"):
        out.append(f"- **Claims.** {', '.join(r['claims'])} (VER)")
    out.append(f"- **Durable-output blocker.** {'yes' if r['durable_output_blocker'] else 'no'}")
    out.append(f"- **Status.** {r['status']}")
    for n in r.get("notes") or []:
        out.append(f"- **Note.** {n}")
    out.append(f"- **Row digest.** `{r['row_digest']}`")
    return out + [""]


def render_packet(reg, reg_digest, rendering_text):
    rows = reg["ruling"]
    queue = sorted((r for r in rows if r["packet_section"] == "queue"), key=lambda r: r["queue_rank"])
    lead = [r for r in rows if r["packet_section"] == "lead"]
    sup = [r for r in rows if r["packet_section"] == "superseded"]
    c = counts(reg)
    out = ["# FORL owner-ruling packet", "",
           f"Generated from `registries/owner_rulings.toml` (`{reg_digest}`) by `scripts/owner/owner_rulings.py "
           "render`. Do not edit by hand: a change is an ADR plus a row update, then a regenerated packet.", "",
           f"The registry holds {c['rows']} rows: the {c['open_own']} OPEN-OWN rulings, the owner-routed "
           f"{', '.join(c['owner_routed'])}, the lead-ratified {', '.join(c['lead_ratified'])} and the superseded "
           f"{', '.join(c['superseded'])}. Every default below governs until an ADR records a ruling. Nothing is "
           "decided by silence: an item past its blocking gate is escalated at the next milestone review, its default "
           "stays in force, and the plan records that a default, not a decision, governs (§69.1). Rulings are "
           "numbered from ADR-030, assigned by the lead.", "",
           "## 1. The ruling queue", "",
           "Blocked-artifact order, date-bound asks first (§69.2). Milestone dates are indicative; the named bead or "
           "gate binds.", "",
           "| # | Ruling | Decider | Decide by | Lead recommendation | Cost of keeping the default | Reversible? |",
           "|---|---|---|---|---|---|---|"]
    for r in queue:
        name = r["id"] + (" / " + " / ".join(a for a in r["alias"] if a.startswith("OPEN-DEL-")) if
                          any(a.startswith("OPEN-DEL-") for a in r["alias"]) else "")
        db = r["decide_by"]
        when = (db["date"] + " · " if "date" in db else "") + db["text"]
        out.append(f"| {r['queue_rank']} | {name} | {md_cell(r['decider'])} | {md_cell(when)} | "
                   f"{md_cell(r['recommendation'])} | {md_cell(r['cost_of_default'])} | {md_cell(r['reversible'])} |")
    out += ["", "## 2. Durable-output blockers", ""]
    rendering_body = rendering_text.split("\n", 2)[2]  # drop the rendering's own title line and blank line
    out += [rendering_body.rstrip("\n"), ""]
    out += ["## 3. The rulings, in queue order", ""]
    for r in queue:
        out += _row_section(r)
    out += ["## 4. Rows ratified by the lead role", "",
            "These rows are listed apart from the owner queue: the lead role ratifies them, and the owner is not "
            "asked to decide them (§69.1; P1 ruling S1 G01-Q9; P3R-R1 row 40).", ""]
    for r in lead:
        out += _row_section(r)
    out += ["## 5. Superseded records", ""]
    for r in sup:
        out += _row_section(r)
    out += ["## 6. Row digests", "",
            "Beads that read a row by id and digest (BD-329, BD-335 and others) compare against these.", "",
            "| Row | Status | Default digest | Row digest |", "|---|---|---|---|"]
    for r in sorted(rows, key=lambda r: r["id"]):
        out.append(f"| {r['id']} | {r['status']} | `{r['default_digest']}` | `{r['row_digest']}` |")
    return "\n".join(out) + "\n"


def render(reg_path):
    reg = load(reg_path)
    reg_digest = b3_file(reg_path)
    rendering = render_rendering(reg, reg_digest)
    return render_packet(reg, reg_digest, rendering), rendering


def write_if_changed(path, text):
    os.makedirs(os.path.dirname(path) or ".", exist_ok=True)
    data = text.encode("utf-8")
    if os.path.isfile(path):
        with open(path, "rb") as fh:
            if fh.read() == data:
                return False
    tmp = path + ".tmp"
    with open(tmp, "wb") as fh:
        fh.write(data)
    os.replace(tmp, path)
    return True


def cmd_render(a):
    rej, _ = check(a.registry, root=a.root, plan_path=a.plan, bead_map=a.bead_map)
    if rej.items:
        for r in rej.items:
            print(f"REJECTED {r['row']} {r['field']}: {r['rule']}: {r['detail']}", file=sys.stderr)
        print(json.dumps({"render": "refused", "reason": "the registry does not pass the Day-1 checker",
                          "exit": rej.exit_code()}))
        return rej.exit_code()
    packet, rendering = render(a.registry)
    if a.check_only:
        same = {p: os.path.isfile(p) and open(p, "rb").read() == t.encode() for p, t in
                ((a.packet, packet), (a.rendering, rendering))}
        print(json.dumps({"render": "compare", "identical": same}))
        return 0 if all(same.values()) else 8
    changed = {a.packet: write_if_changed(a.packet, packet), a.rendering: write_if_changed(a.rendering, rendering)}
    print(json.dumps({"render": "written", "changed": {os.path.relpath(k, a.root): v for k, v in changed.items()},
                      "packet_blake3": b3(packet), "rendering_blake3": b3(rendering)}))
    return 0


# ── delivery receipt (`human` profile) ──────────────────────────────────────────────────────────────────────────
def utcnow():
    return dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def append_jsonl(path, rec):
    os.makedirs(os.path.dirname(path) or ".", exist_ok=True)
    with open(path, "a", encoding="utf-8") as fh:
        fh.write(json.dumps(rec, sort_keys=True, ensure_ascii=False) + "\n")


def artefacts(a):
    return {os.path.relpath(p, a.root): b3_file(p) for p in (a.registry, a.packet, a.rendering)}


def cmd_deliver(a):
    for v in (a.role, a.to_role or "", a.channel or "", a.note or ""):
        if EMAIL_RE.search(v):
            print(json.dumps({"refused": True, "name": "personal_data", "hint": "roles only (§72.2 rule 10)"}))
            return 3
    if a.role not in ROLES or (a.to_role and a.to_role not in ROLES):
        print(json.dumps({"refused": True, "name": "role_unknown", "roles": ROLES}))
        return 3
    rej, reg = check(a.registry, root=a.root, plan_path=a.plan, bead_map=a.bead_map)
    if rej.items:
        print(json.dumps({"refused": True, "name": "registry_rejected", "exit": rej.exit_code()}))
        return rej.exit_code()
    packet, rendering = render(a.registry)
    for p, t in ((a.packet, packet), (a.rendering, rendering)):
        if not os.path.isfile(p) or open(p, "rb").read() != t.encode():
            print(json.dumps({"refused": True, "name": "packet_stale", "path": os.path.relpath(p, a.root),
                              "hint": "run render first; the delivered packet must be the generated one"}))
            return 8
    rec = {"profile": "human", "role": a.role, "act": a.act, "utc": utcnow(), "artefacts": artefacts(a),
           "defaults_in_force": {r["id"]: r["default_digest"] for r in reg["ruling"] if r["status"] == "Default"},
           "row_digests": {r["id"]: r["row_digest"] for r in reg["ruling"]}}
    if a.to_role:
        rec["to_role"] = a.to_role
    if a.channel:
        rec["channel"] = a.channel
    if a.note:
        rec["note"] = a.note
    append_jsonl(a.out, rec)
    print(json.dumps({k: rec[k] for k in ("profile", "role", "act", "utc", "artefacts")}))
    return 0


def cmd_verify_delivery(a):
    try:
        with open(a.out, encoding="utf-8") as fh:
            recs = [json.loads(l) for l in fh if l.strip()]
    except FileNotFoundError:
        print(json.dumps({"verified": False, "reason": "no delivery receipt", "path": a.out}))
        return 5
    delivered = [r for r in recs if r.get("act") == "packet_delivered"]
    if not delivered:
        print(json.dumps({"verified": False, "reason": "no packet_delivered record"}))
        return 5
    last = delivered[-1]
    problems = []
    for k in ("role", "utc", "artefacts"):
        if not last.get(k):
            problems.append(f"missing {k}")
    disk = artefacts(a)
    for path, dg in disk.items():
        if last.get("artefacts", {}).get(path) != dg:
            problems.append(f"{path}: receipt {last.get('artefacts', {}).get(path)} but disk {dg}")
    print(json.dumps({"verified": not problems, "receipt_utc": last.get("utc"), "role": last.get("role"),
                      "to_role": last.get("to_role"), "problems": problems}))
    return 0 if not problems else 8


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    p.add_argument("--root", default=REPO)
    p.add_argument("--registry", default=None)
    p.add_argument("--plan", default=None, help="the plan file holding §69.2 (default planning/plan_parts/13_partX.md)")
    p.add_argument("--bead-map", default=None, help="planning/beads_conversion/bd_map.json (bead ids must exist)")
    p.add_argument("--packet", default=None)
    p.add_argument("--rendering", default=None)
    sub = p.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("check")
    c.add_argument("--log", default=None, help="append the gate-profile record to this JSONL")
    r = sub.add_parser("render")
    r.add_argument("--check-only", action="store_true", help="compare with the files on disk; write nothing")
    d = sub.add_parser("deliver")
    d.add_argument("--role", required=True)
    d.add_argument("--act", required=True, choices=ACTS)
    d.add_argument("--to-role", default=None)
    d.add_argument("--channel", default=None)
    d.add_argument("--note", default=None)
    d.add_argument("--out", default=None)
    v = sub.add_parser("verify-delivery")
    v.add_argument("--out", default=None)
    a = p.parse_args(argv)
    a.root = os.path.abspath(a.root)
    a.registry = os.path.abspath(a.registry or os.path.join(a.root, "registries", "owner_rulings.toml"))
    a.plan = os.path.abspath(a.plan) if a.plan else None
    a.bead_map = os.path.abspath(a.bead_map) if a.bead_map else None
    a.packet = os.path.abspath(a.packet or os.path.join(a.root, "docs", "owner", "packet.md"))
    a.rendering = os.path.abspath(a.rendering or os.path.join(a.root, "docs", "owner", "rulings_rendering.md"))
    if getattr(a, "out", None) is not None or a.cmd in ("deliver", "verify-delivery"):
        a.out = os.path.abspath(a.out or os.path.join(a.root, "evidence", "BD-001", "delivery.jsonl"))
    return {"check": cmd_check, "render": cmd_render, "deliver": cmd_deliver,
            "verify-delivery": cmd_verify_delivery}[a.cmd](a)


if __name__ == "__main__":
    sys.exit(main())
