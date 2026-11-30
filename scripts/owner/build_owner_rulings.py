#!/usr/bin/env python3
"""Build the first `registries/owner_rulings.toml` from the plan (bead BD-001). Run once; it refuses to overwrite.

Text fields come verbatim from the plan's tables, with bold markers removed (the `durable_output_blocker` flag
carries them):
  - §69.2's ruling queue (decider, decide by, lead recommendation, cost of keeping the default, reversible);
  - §69.2's item table (R1 alias, question, options, fail-closed default, deciding evidence, blocks);
  - §69.4 (the cost of OPEN-OWN-17's default);
  - §70.16 (OPEN-DEL-01/-02/-03);
  - §63.9 (OPEN-SEC-01/-02);
  - Part VII's OPEN-DATA-03 paragraph;
  - §0.8 ADR-005/ADR-017 and §62.1 (OPEN-R1-04).
Where the plan gives no wording (for example, the options of a row minted outside §69.2), the row's `sources` table
says so, as "lead wording". The structured overlay (decide-by beads, blocked beads, refusal codes, readers) cites
BD-001's own bead text.

Usage: build_owner_rulings.py [--out registries/owner_rulings.toml]
"""
import argparse
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import owner_rulings as orl  # noqa: E402

PLAN = "planning/plan_parts"
PX = f"{PLAN}/13_partX.md"


def strip_bold(s):
    return s.replace("**", "").strip()


def split_top(s, sep=";"):
    """Split on `sep` outside parentheses and backticks."""
    out, cur, depth, tick = [], [], 0, False
    for ch in s:
        if ch == "`":
            tick = not tick
        elif not tick and ch == "(":
            depth += 1
        elif not tick and ch == ")":
            depth = max(0, depth - 1)
        if ch == sep and depth == 0 and not tick:
            out.append("".join(cur).strip()); cur = []
        else:
            cur.append(ch)
    out.append("".join(cur).strip())
    return [x for x in out if x]


def beads_in(text):
    out = []
    for m in re.finditer(r"BD-(\d{3})((?:/\d{3})*)", text):
        out.append(f"BD-{m.group(1)}")
        out += [f"BD-{n}" for n in m.group(2).split("/") if n]
    seen = []
    for b in out:
        if b not in seen:
            seen.append(b)
    return seen


def table_row(path, row_id):
    with open(path, encoding="utf-8") as fh:
        for line in fh:
            if line.startswith(f"| {row_id} |"):
                return orl.cells(line)
    raise KeyError(f"{row_id} not found in {path}")


# Blocked beads, readers and refusal codes per row: the §69.2 decide-by beads, plus BD-001's "Outputs and
# downstream consumers" and "Design and contracts" lists.
OVERLAY = {
    "OPEN-OWN-01": {"beads": ["BD-234", "BD-271"], "read_by": ["BD-271"]},
    "OPEN-OWN-02": {"beads": ["BD-248"], "read_by": ["BD-020", "BD-248", "BD-329"],
                    "refusal_codes": ["914 pack_prefix_unratified"]},
    "OPEN-OWN-03": {"beads": ["BD-228"], "read_by": ["BD-335"]},
    "OPEN-OWN-04": {"beads": ["BD-135", "BD-248"], "read_by": ["BD-135", "BD-248", "BD-329"],
                    "refusal_codes": ["508 licence_taint"]},
    "OPEN-OWN-05": {"beads": ["BD-200"]},
    "OPEN-OWN-06": {"beads": ["BD-159"]},
    "OPEN-OWN-07": {"beads": ["BD-016"]},
    "OPEN-OWN-08": {"beads": ["BD-150", "BD-184"]},
    "OPEN-OWN-09": {"beads": ["BD-023"]},
    "OPEN-OWN-10": {"beads": ["BD-266"]},
    "OPEN-OWN-11": {"beads": ["BD-271"]},
    "OPEN-OWN-12": {"beads": ["BD-240"]},
    "OPEN-OWN-13": {"beads": ["BD-271"], "read_by": ["BD-271"]},
    "OPEN-OWN-14": {"beads": ["BD-262"]},
    "OPEN-OWN-15": {"beads": ["BD-020"], "read_by": ["BD-020"]},
    "OPEN-OWN-16": {"beads": ["BD-026"]},
    "OPEN-OWN-17": {"beads": ["BD-096"], "refusal_codes": ["935 opt_backend_not_admitted"]},
    "OPEN-OWN-18": {"beads": ["BD-059", "BD-282"], "read_by": ["BD-020", "BD-059"],
                    "refusal_codes": ["304 freeze_without_ruling"]},
    "OPEN-OWN-19": {"beads": ["BD-286"]},
    "OPEN-OWN-20": {"beads": ["BD-193", "BD-239"]},
    "OPEN-OWN-21": {"beads": ["BD-234"]},
    "OPEN-DATA-03": {"beads": ["BD-002", "BD-289"]},
    "OPEN-DEL-01": {"beads": ["BD-014", "BD-015"]},
    "OPEN-DEL-03": {"beads": ["BD-077", "BD-017"]},
    "OPEN-SEC-01": {"beads": ["BD-286"]},
    "OPEN-R1-04": {"beads": ["BD-059", "BD-282"], "read_by": ["BD-059"],
                   "refusal_codes": ["304 freeze_without_ruling"]},
    "OPEN-SEC-02": {"beads": []},
}


def build():
    text, queue, items = orl.plan_tables(PX)
    item_by_id = {r["ID"]: r for r in items}
    rows = []
    for rank, q in enumerate(queue, 1):
        qid = q["Ruling"].split(" / ")[0].strip()
        db_cell = q["Decide by"]
        date = None
        m = re.match(r"^(\d{4}-\d{2}-\d{2}) · (.*)$", db_cell)
        if m:
            date, db_text = m.group(1), m.group(2)
        else:
            db_text = db_cell
        decider = q["Decider"]
        row = {"id": qid, "alias": [], "claims": [], "owner_role": decider.split(" / ")[0].strip(),
               "decider": decider, "status": "Default", "in_force": "until ADR",
               "durable_output_blocker": qid in orl.BLOCKERS, "queue_rank": rank, "packet_section": "queue",
               "recommendation": strip_bold(q["Lead recommendation"]),
               "cost_of_default": strip_bold(q["Cost of keeping the default"]),
               "reversible": strip_bold(q["Reversible?"])}
        src = {"decider": "§69.2 ruling queue", "decide_by": "§69.2 ruling queue",
               "recommendation": "§69.2 ruling queue", "cost_of_default": "§69.2 ruling queue",
               "reversible": "§69.2 ruling queue"}
        if qid in item_by_id:
            it = item_by_id[qid]
            row["alias"], row["claims"] = orl.parse_aliases(it["R1 alias"])
            row["question"] = strip_bold(it["Question"])
            row["options"] = [strip_bold(o) for o in split_top(it["Options"])]
            row["default"] = strip_bold(it["Fail-closed default"])
            row["deciding_evidence"] = strip_bold(it["Deciding evidence"])
            arts = [strip_bold(x) for x in split_top(it["Blocks"])]
            src.update({k: "§69.2 item table" for k in ("alias", "question", "options", "default",
                                                        "deciding_evidence", "blocks.artifact_classes")})
        else:
            arts = None
        row["decide_by"] = {"bead": beads_in(db_text), "text": db_text}
        if date:
            row["decide_by"]["date"] = date
        row["_arts"] = arts
        row["sources"] = src
        rows.append(row)
    by = {r["id"]: r for r in rows}

    # OPEN-OWN-17: the cost of its default is named in §69.4
    sec694 = orl.plan_section(text, "**What OPEN-OWN-17's fail-closed default costs", "### 69.5")
    bullets, cur = [], None
    for line in sec694.splitlines()[1:]:
        if line.startswith("- "):
            if cur:
                bullets.append(cur)
            cur = line[2:].strip()
        elif cur is not None and line.startswith("  "):
            cur += " " + line.strip()
    if cur:
        bullets.append(cur)
    by["OPEN-OWN-17"]["cost_detail"] = [strip_bold(b) for b in bullets]
    by["OPEN-OWN-17"]["sources"]["cost_detail"] = "§69.4"

    # OPEN-DATA-03 / OPEN-DEL-02 (§70.16; Part VII; §69.6)
    d02 = table_row(f"{PLAN}/14_partXI.md", "OPEN-DEL-02")
    r = by["OPEN-DATA-03"]
    r["alias"] = ["OPEN-DEL-02"]
    r["question"] = "Which durable store holds the WK0 archive? The meta requires a named durable store, but no store is named."
    r["options"] = ["the default: two independent operator-owned durable copies on different media, one off-site and neither on scratch storage",
                    "other stores the owner names; the snapshots are then copied there and re-hashed, and the M0 report records the move"]
    dflt = strip_bold(d02[2])
    r["default"] = dflt.split("; one `owner_rulings.toml` row keyed")[0].strip()
    r["deciding_evidence"] = "the operator's store choice"
    r["_arts"] = ["G-DATA-SNAP-00's durability arm 00b at WK0 exit (BD-289's two copies, BLAKE3-verified from a second machine by BD-038)",
                  "naming stores other than the default's two copies"]
    r["notes"] = ["Capture (G-DATA-SNAP-00 arm 00a) never waits on this ruling, and no default may use a scratch volume (Part VII)."]
    r["sources"].update({"alias": "§70.16; §69.2", "question": "§70.16 OPEN-DEL-02; Part VII OPEN-DATA-03 paragraph",
                         "options": "lead wording from Part VII OPEN-DATA-03 (the ruling decides only which stores)",
                         "default": "§70.16 OPEN-DEL-02", "deciding_evidence": "§69.6 OPEN-DATA-01..05 row",
                         "blocks.artifact_classes": "lead wording from §69.6 and §66 G-DATA-SNAP-00"})

    # OPEN-DEL-01 (§70.16)
    d01 = table_row(f"{PLAN}/14_partXI.md", "OPEN-DEL-01")
    r = by["OPEN-DEL-01"]
    r["question"] = strip_bold(d01[1])
    r["options"] = ["two independent RFC 3161 authorities (timestamp_policy = TwoIndependentTsa), the pair declared in the ledger format before any registration that uses it",
                    "another pair of independent RFC 3161 authorities, declared in a new ledger format before any registration that uses it"]
    r["default"] = strip_bold(d01[2])
    r["deciding_evidence"] = "the authorities' policies and trust roots, and that the two are independent (different operators and roots)"
    r["_arts"] = ["counting a registration toward G-M0-FORECAST with fewer than two independent verified receipts",
                  "a change of authorities without a new declared ledger format"]
    r["notes"] = ["BD-014 closed on 2026-11-30 under this default: forecasts/wk0/format.json declares DigiCert and FreeTSA (the OPEN-RET-04 DESIGN default, the pair mining's forecasts/fy2026 used). The decide-by is past for BD-014, so a default, not a decision, governs (§69.1). BD-015 still waits."]
    r["sources"].update({"question": "§70.16", "default": "§70.16",
                         "options": "lead wording from §52.4 and §70.16", "deciding_evidence": "lead wording",
                         "blocks.artifact_classes": "lead wording from §70.16 and G-M0-FORECAST"})

    # OPEN-DEL-03 (§70.16)
    d03 = table_row(f"{PLAN}/14_partXI.md", "OPEN-DEL-03")
    r = by["OPEN-DEL-03"]
    r["question"] = strip_bold(d03[1])
    r["options"] = ["name two independent reviewers by role under DR-X1-9", "leave the reviewer arm Pending"]
    r["default"] = strip_bold(d03[2])
    r["deciding_evidence"] = "two reviewers named by role under DR-X1-9, with their independence recorded"
    r["_arts"] = ["KILL-M0-1's reviewer arm (it stays Pending)"]
    r["sources"].update({"question": "§70.16", "default": "§70.16", "options": "lead wording from §69.2",
                         "deciding_evidence": "lead wording from DR-X1-9", "blocks.artifact_classes": "§69.2 ruling queue"})

    # OPEN-SEC-01 (§63.9)
    s01 = table_row(f"{PLAN}/12_partIX.md", "OPEN-SEC-01")
    r = by["OPEN-SEC-01"]
    r["question"] = f"{strip_bold(s01[1])}: which tool signs FORL releases?"
    r["options"] = ["select the tool together with the OPEN-OWN-19 signer ruling (custody, algorithm, FD-21 crate)",
                    "ship no release-signing tool"]
    r["default"] = strip_bold(s01[2]).replace("default: ", "", 1)
    r["deciding_evidence"] = "the OPEN-OWN-19 ruling (DR-X5-1)"
    r["_arts"] = ["a shipped release-signing tool", "signed releases"]
    r["sources"].update({"question": "§63.9", "default": "§63.9", "options": "lead wording from §69.2",
                         "deciding_evidence": "lead wording from §69.2 OPEN-OWN-19", "blocks.artifact_classes": "lead wording from §63.9"})

    # OPEN-R1-04 (lead-ratified; §0.8 ADR-005 and ADR-017, §62.1, §69.1)
    rows.append({
        "id": "OPEN-R1-04", "alias": [], "claims": [], "owner_role": "lead", "decider": "lead",
        "status": "Default", "in_force": "until ADR", "durable_output_blocker": False, "packet_section": "lead",
        "question": "Refusal numbering: does the §60.9 refusal registry keep R1's numbering (R1 §3.5 as proposed, amended by FE-06)? R1 departs from mining in four places: lookahead in 5xx with exit 3 (mining uses 1xx: 108, 110); 507's exit 8 becomes 6; 604 is re-homed to 715; and the B3 string-code exits.",
        "options": ["ratify R1's numbering as amended by FE-06 (§60.9)",
                    "renumber to mining's codes where R1 departs from them"],
        "default": "the §60.9 refusal registry as designed (R1 §3.5 as proposed, amended by FE-06); no durable schema freezes until the lead ratifies it (ADR-017 registry lock, §62.1)",
        "deciding_evidence": "the lead's review of the four departures against mining's codes, recorded at BD-059's freeze evidence",
        "recommendation": "Ratify at BD-059's freeze evidence, before BD-282",
        "cost_of_default": "No durable schema freeze: a durable write under the registry lock refuses 304 freeze_without_ruling",
        "reversible": "Yes, before the freeze",
        "decide_by": {"bead": ["BD-059", "BD-282"], "text": "BD-059's freeze guard, before BD-282"},
        "_arts": ["every frozen schema under the registry lock (ADR-017; §62.1)", "BD-059's freeze-boundary guard"],
        "notes": ["Listed apart from the owner queue: the lead role ratifies it, and the owner is never asked to decide it (P1 ruling S1 G01-Q9; P3R-R1 row 40)."],
        "sources": {"question": "§0.8 ADR-005 and ADR-017; R1 crate map OPEN-R1-04 row", "default": "§0.8 ADR-005, ADR-017; §62.1",
                    "options": "lead wording", "deciding_evidence": "lead wording", "recommendation": "lead wording",
                    "cost_of_default": "§60.9 304 freeze_without_ruling; §69.4", "reversible": "lead wording",
                    "decide_by": "BD-001 (P3R-R1 row 40)", "blocks.artifact_classes": "§62.1; §0.8 ADR-017"}})

    # OPEN-SEC-02: resolved by evidence (R2), an evidence-linked Superseded record
    s02 = table_row(f"{PLAN}/12_partIX.md", "OPEN-SEC-02")
    rows.append({
        "id": "OPEN-SEC-02", "alias": [], "claims": [], "owner_role": "owner", "decider": "owner / security lead",
        "status": "Superseded", "evidence": [f"{PLAN}/12_partIX.md#63.9-OPEN-SEC-02", f"{PLAN}/01_part0_partI.md#0.8"],
        "durable_output_blocker": False, "packet_section": "superseded",
        "question": f"{strip_bold(s02[1])}: which entropy source?",
        "options": ["asupersync 0.7.0's OsEntropy through Cx::random_bytes (adopted)",
                    "an independent entropy crate (needs its own ADR)"],
        "default": strip_bold(s02[2]),
        "deciding_evidence": "asupersync 0.7.0's admitted pin already carries getrandom in its closure (§58.2, §58.4)",
        "recommendation": "None: resolved by evidence (R2)",
        "cost_of_default": "None",
        "reversible": "An independent entropy crate needs its own ADR",
        "decide_by": {"bead": [], "text": "resolved by evidence (R2)"},
        "_arts": [],
        "sources": {"question": "§63.9", "default": "§63.9", "options": "lead wording from §63.9",
                    "deciding_evidence": "§63.9", "recommendation": "lead wording", "cost_of_default": "lead wording",
                    "reversible": "§63.9"}})

    for r in rows:
        ov = OVERLAY[r["id"]]
        decide_beads = r["decide_by"]["bead"]
        beads = list(dict.fromkeys(decide_beads + ov["beads"]))
        r["blocks"] = {"beads": beads, "artifact_classes": r.pop("_arts") or [], "refusal_codes": ov.get("refusal_codes", [])}
        if ov.get("read_by"):
            r["read_by"] = ov["read_by"]
        r["sources"].setdefault("blocks.beads", "§69.2 decide-by; BD-001 outputs and design rows")
        if not r["claims"]:
            r.pop("claims")
        if not r.get("notes"):
            r.pop("notes", None)
    reg = {"registry": {"schema": orl.SCHEMA, "row_count": 0,
                        "plan_sections": ["§69.1", "§69.2", "§69.4", "§69.6", "§70.2 rule 7", "§70.13", "§70.16", "§63.9", "§62.1", "§0.8"],
                        "adr_dir": "docs/adr", "adr_numbering": "from ADR-030, assigned by the lead at ruling time",
                        "statuses": list(orl.STATUSES)},
           "ruling": rows}
    return orl.seal(reg)


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--out", default="registries/owner_rulings.toml")
    a = p.parse_args()
    if os.path.exists(a.out):
        print(f'{{"refused": true, "name": "registry_exists", "path": "{a.out}"}}')
        return 2
    text = orl.dump_registry(build())
    with open(a.out, "x", encoding="utf-8") as fh:
        fh.write(text)
    print(f'{{"written": "{a.out}", "rows": {orl.load(a.out)["registry"]["row_count"]}}}')
    return 0


if __name__ == "__main__":
    sys.exit(main())
