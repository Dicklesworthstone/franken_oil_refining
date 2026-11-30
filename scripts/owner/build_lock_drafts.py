#!/usr/bin/env python3
"""Build the seven registry-lock ADR drafts and the premise-attribution records from the plan text (BD-020).

Outputs (it refuses to overwrite an existing file):
  docs/adr/drafts/DRAFT-<topic>.md    one unnumbered ADR draft per topic, TOML front matter between `+++` lines
  registries/premise_attribution.toml the NONGOAL rows, ADR-022 and the data-lane schema with their attribution

Text comes verbatim from the assembled plan:
- the decision, why and rejected fields of an ADR-backed draft are the *Decision:*, *Why:* and *Rejected:* parts of
  its §0.8 entry;
- the code sketches are the plan's own blocks;
- where the plan has no ADR entry (`ComponentRef`, `WorldIndex`), the fields are marked `wording = "lead"` and quote
  the section they summarise.

The ratifier routes and unblocked beads are the bead's scope list (BD-020, "Scope" items 1-7). No draft assigns
itself an ADR number; the lead does (§0.3: the next free number is ADR-030).
"""
import argparse
import os
import re
import sys

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
PLAN = "COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md"


def read_plan(root):
    with open(os.path.join(root, PLAN), encoding="utf-8") as fh:
        return fh.read().split("\n")


def section(lines, heading):
    """Lines of the section whose heading starts with `heading`, up to the next heading of the same or higher level."""
    level = len(heading) - len(heading.lstrip("#"))
    start = next(i for i, l in enumerate(lines) if l.startswith(heading))
    for j in range(start + 1, len(lines)):
        m = re.match(r"^(#+) ", lines[j])
        if m and len(m.group(1)) <= level:
            return lines[start:j]
    return lines[start:]


def adr_entry(lines, adr):
    blk = section(lines, "## 0.8 ")
    out, on = [], False
    for l in blk:
        if re.match(r"- \*\*ADR-\d{3} · ", l):
            on = l.startswith(f"- **{adr} · ")
            if on:
                out.append(l)
            continue
        if on and l.startswith("  "):
            out.append(l)
        elif on:
            on = False
    if not out:
        raise SystemExit(f"{adr} not found in §0.8")
    return out


def adr_parts(lines, adr):
    text = " ".join(l.strip() for l in adr_entry(lines, adr))
    text = re.sub(r"\s+", " ", text)
    parts = {}
    keys = ["Decision", "Why", "Rejected", "Status", "Applies"]
    for i, k in enumerate(keys):
        m = re.search(rf"\*{k}:\* (.*?)(?= \*({'|'.join(keys[i + 1:])}):\*|$)", text) if i < len(keys) - 1 else \
            re.search(rf"\*{k}:\* (.*)$", text)
        if not m:
            raise SystemExit(f"{adr}: no *{k}:* part")
        parts[k.lower()] = m.group(1).strip()
    return parts


def code_block(lines, needle):
    """The fenced block containing `needle`."""
    for i, l in enumerate(lines):
        if needle in l:
            s = max(j for j in range(i + 1) if lines[j].startswith("```"))
            e = next(j for j in range(i, len(lines)) if lines[j].startswith("```") and j > s)
            return lines[s:e + 1]
    raise SystemExit(f"no code block contains {needle!r}")


def table_rows(lines, first_cell_re):
    rows = []
    for l in lines:
        if not l.startswith("|"):
            continue
        cells = [c.strip() for c in l.strip().strip("|").split(" | ")]
        if cells and re.match(first_cell_re, cells[0]):
            rows.append(cells)
    return rows


def tq(s):
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n") + '"'


def tlist(xs):
    return "[" + ", ".join(tq(x) for x in xs) + "]"


def bullet_quote(src_lines):
    return "\n".join("> " + l if l else ">" for l in src_lines)


def build_drafts(lines):
    p001, p003, p005 = adr_parts(lines, "ADR-001"), adr_parts(lines, "ADR-003"), adr_parts(lines, "ADR-005")
    p017, p024, p025, p026 = (adr_parts(lines, a) for a in ("ADR-017", "ADR-024", "ADR-025", "ADR-026"))
    s143, s144 = section(lines, "### 14.3 "), section(lines, "### 14.4 ")
    s251, s257 = section(lines, "### 25.1 "), section(lines, "### 25.7 ")
    lock_row = [c for c in table_rows(section(lines, "### 62.1 "), r"Registry lock")][0]
    i05 = next(i for i, l in enumerate(s257) if l.startswith("- **DESIGN (FE-05).**"))
    fe05_full = [s257[i05]]
    for l in s257[i05 + 1:]:
        if not l.startswith("  "):
            break
        fe05_full.append(l)
    refusal_row = code_block(lines, "pub struct RefusalRow")
    drafts = [
        dict(topic="prefix", title="Prefix: crates `forl-*`, refusals `FORL-REF-nnn`, packs `forl-refining-v1-*`",
             wording="verbatim (§0.8 ADR-001)", decision=p001["decision"], why=p001["why"], rejected=p001["rejected"],
             ratifier=("owner", "OPEN-OWN-02"), unblocks=["BD-248", "BD-053"],
             unblocks_other=["crate and pack publication: lifts refusal 914 `pack_prefix_unratified` (exit 7)"],
             waits_on=["OPEN-OWN-02"], sources=["§0.8 ADR-001", "§0.3", "§54.1", "§60.9", "§69.2 OPEN-OWN-02"],
             note=("Default in force: `forl-` (OPEN-OWN-02, a durable-output blocker). If the owner rules `frefine-`, the "
                   "rename stays mechanical: the source digest excludes the prefix (§54.1) and §60.9 lists the "
                   "`FREF-REF-nnn` aliases. Refusal 914 still blocks publication until the ADR exists."),
             quote=adr_entry(lines, "ADR-001")),
        dict(topic="refusal_registry", title="One refusal registry: `registries/refusals.toml`",
             wording="verbatim (§0.8 ADR-005, amended by FE-06)", decision=p005["decision"], why=p005["why"],
             rejected=p005["rejected"], ratifier=("lead", "OPEN-R1-04"), unblocks=["BD-031", "BD-059"], unblocks_other=[],
             waits_on=["OPEN-R1-04", "ADR-017"], sources=["§0.8 ADR-005", "§0.8 ADR-017", "§11", "§60.9", "§62.1"],
             note=("Ratified by the lead role (P1 ruling S1 G01-Q9). BD-059's freeze guard reads OPEN-R1-04's status from "
                   "`registries/owner_rulings.toml` (§62.1). Rows carry code, key, class, exit, owner, typed `fix` and "
                   "status; retired and alias codes are never reissued. Numbering waits for OPEN-R1-04 under ADR-017."),
             quote=adr_entry(lines, "ADR-005") + [""] + refusal_row),
        dict(topic="time_triad", title="Time: `SimTimeNs`, `SimDurationNs`, `UtcInstant` and the §25.1 `TimeTriad`",
             wording="verbatim (§0.8 ADR-024, amending ADR-003)",
             decision=p024["decision"] + " ADR-003: " + p003["decision"], why=p024["why"] + " ADR-003: " + p003["why"],
             rejected=p024["rejected"] + " ADR-003: " + p003["rejected"], ratifier=("lead", "ADR-024"),
             unblocks=["BD-030", "BD-060", "BD-291"], unblocks_other=[], waits_on=["OPEN-OWN-18", "ADR-017"],
             sources=["§0.8 ADR-003", "§0.8 ADR-024", "§9.1", "§25.1", "§57.4"],
             note=("A lead ADR held by the registry lock with ADR-003 (the OPEN-OWN-18 set). The triad is §25.1's "
                   "`TimeTriad { sim: SimTimeNs, civil: (CivilDate, PeriodCode), stamp: QuadTemporalStamp<SimTimeNs> }` "
                   "(INT-cc2-4; world time only). Wall-clock UTC is the separate `UtcInstant`; stamps are generic over "
                   "the instant type, so mixing the two axes fails to compile (P1 ruling S1 G01-14/Q10)."),
             quote=adr_entry(lines, "ADR-024") + [""] + adr_entry(lines, "ADR-003") + [""] + code_block(s251, "TimeTriad")),
        dict(topic="component_ref", title="`ComponentRef`: component identity in `forl-types`",
             wording="lead (summarising §14.3 and ADR-004; INT-cc2-3)",
             decision=("`ComponentRef` is the four-variant enum of §14.3, defined in `forl-types` (ADR-004): `Defined { species, "
                       "standard_state }`, `Pseudo { cut, characterization }`, `AttributedLump { lump, card }` and "
                       "`OpaqueGrade { grade, specification }`. A pseudo-component or lump is never a `MoleculeId` (FE-35)."),
             why=("INT-cc2-1 puts ids such as `BasisId` and `ComponentRef` in `forl-types` while INT-cc3-3 keeps physics out "
                  "of it (ADR-004); FE-35 types every column by `ComponentKind` so a lump or a pseudo-component cannot be "
                  "read as a molecule."),
             rejected="B3's single `forl-core` (ADR-004); a `MoleculeId` for pseudo-components or lumps (FE-35).",
             ratifier=("owner", "OPEN-OWN-18"), unblocks=["BD-029", "BD-054"], unblocks_other=[],
             waits_on=["OPEN-OWN-18", "ADR-017"], sources=["§14.3", "§0.8 ADR-004", "INT-cc2-3", "FE-35"],
             note="Within INT-cc2-1..6, which OPEN-OWN-18 rules together with ADR-003, ADR-004, ADR-005 and OPEN-C0BASIS-01.",
             quote=code_block(s143, "enum ComponentRef") + [""] + adr_entry(lines, "ADR-004")),
        dict(topic="stream_state", title="`StreamState` conserved columns (ADR-026)",
             wording="verbatim (§0.8 ADR-026)", decision=p026["decision"], why=p026["why"], rejected=p026["rejected"],
             ratifier=("owner", "OPEN-OWN-18"), unblocks=["BD-054", "BD-282"],
             unblocks_other=["BD-054 stays non-durable until ratified"], waits_on=["OPEN-OWN-18", "BD-058", "ADR-017"],
             sources=["§0.8 ADR-026", "§14.4", "FE-01", "FE-31", "FE-35"],
             note=("The owner ratifies through OPEN-OWN-18 after BD-058's 10⁵-step HT/SRU/FCC property test; BD-059 carries "
                   "the request. Conserved element columns, balanced species columns, `i128` cumulative ledgers, no "
                   "`mass_mg` (FE-01, FE-31, FE-35)."),
             quote=adr_entry(lines, "ADR-026") + [""] + code_block(s144, "pub struct StreamState")),
        dict(topic="world_index", title="`WorldIndex` on `DesignId` (FE-05)",
             wording="lead (summarising §25.7; FE-05 accepted amendment)",
             decision=("`WorldIndex { design: DesignId, axis: AxisId, key: AxisKey }` in `forl-types` (S0), with `AxisKey` "
                       "`Calendar`, `Life` or `Sample`. `DesignId` is the hash of the pre-execution manifest without seed "
                       "commitments; `BatteryId` = H(DesignId ‖ commitments). The scored unit is the season."),
             why=("Paired arms must see identical exogenous draws on every calendar axis, a new draw per equipment renewal "
                  "and the same instrument error for the same sample index (§25.7); keeping seed commitments out of "
                  "`DesignId` lets confirmation use fresh, disjoint blocks held on the server (FE-05)."),
             rejected="R1 §4.10's wording that `DesignId` includes the seed-tree commitment (superseded by FE-05).",
             ratifier=("lead", "FE-05"), unblocks=["BD-140", "BD-141"], unblocks_other=[], waits_on=["ADR-017"],
             sources=["§25.7", "FE-05", "R1 §3.3", "DR-I-K1"],
             note="FE-05 is an accepted amendment; the lead ratifies the schema draft.",
             quote=code_block(s257, "pub struct WorldIndex") + [""] + fe05_full),
        dict(topic="foil_ids", title="Foil ids (ADR-025)", wording="verbatim (§0.8 ADR-025)", decision=p025["decision"],
             why=p025["why"], rejected=p025["rejected"], ratifier=("lead", "ADR-025"), unblocks=["BD-167"],
             unblocks_other=[], waits_on=["ADR-017"], sources=["§0.8 ADR-025", "§0.3", "§37.8", "§64.9", "FE-16", "FE-34"],
             note="FOIL-8+ is minted only from a reproduced G-VV-RGX-02 finding (§64.9).", quote=adr_entry(lines, "ADR-025")),
    ]
    lock = {"row": lock_row, "adr017": adr_entry(lines, "ADR-017"), "p017": p017}
    return drafts, lock


def render_draft(d, lock):
    fm = [
        "+++",
        'schema = "forl.adr_draft.v1"',
        f"topic = {tq(d['topic'])}",
        f"title = {tq(d['title'])}",
        'status = "Draft"',
        'number = "unassigned"',
        'attribution = "lead_default"',
        f"wording = {tq(d['wording'])}",
        f"ratifier = {{ role = {tq(d['ratifier'][0])}, ruling_id = {tq(d['ratifier'][1])} }}",
        f"unblocks = {tlist(d['unblocks'])}",
        f"unblocks_other = {tlist(d['unblocks_other'])}",
        f"waits_on = {tlist(d['waits_on'])}",
        f"sources = {tlist(d['sources'])}",
        f"decision = {tq(d['decision'])}",
        f"why = {tq(d['why'])}",
        f"rejected = {tq(d['rejected'])}",
        "+++",
    ]
    body = [
        "",
        f"# DRAFT: {d['title']}",
        "",
        "**Status: Draft. Number unassigned (the lead assigns ADR numbers; §0.3). This draft freezes nothing: no durable",
        "schema freezes before ADR-017's conditions hold (§62.1).**",
        "",
        f"- Ratifier: the **{d['ratifier'][0]}** role, through `{d['ratifier'][1]}`.",
        f"- Unblocks: {', '.join(d['unblocks'])}" + (f"; also {'; '.join(d['unblocks_other'])}." if d["unblocks_other"] else "."),
        f"- Waits on: {', '.join(d['waits_on'])}.",
        "- Attribution: `lead_default`. This is a lead draft, not an owner statement.",
        f"- Wording: {d['wording']}.",
        "",
        "## Decision",
        "",
        d["decision"],
        "",
        "## Why",
        "",
        d["why"],
        "",
        "## Rejected alternative",
        "",
        d["rejected"],
        "",
        "## Ratifier route and what it unblocks",
        "",
        d["note"],
        "",
        "## Registry lock (ADR-017, §62.1 single home)",
        "",
        f"> {lock['row'][1]}",
        "",
        "## Source text (verbatim from the plan)",
        "",
        bullet_quote(d["quote"]),
        "",
        "## What this draft does not do",
        "",
        "- It does not rule: the ruling is the ratifier's act, recorded as an ADR with a number the lead assigns.",
        "- It does not freeze a schema: BD-282 freezes after OPEN-OWN-18; BD-031, BD-054 and the other unblocked beads",
        "  start from it as a proposal.",
        "- It emits no refusal. The refusals it anticipates are raised later by their owner crates.",
        "",
    ]
    return "\n".join(fm + body)


def build_records(lines):
    nongoals = table_rows(section(lines, "### 5.2 "), r"NONGOAL-0\d")
    premise = {"NONGOAL-01": "no_real_time_control", "NONGOAL-03": "no_real_time_control", "NONGOAL-06": "no_fork",
               "NONGOAL-07": "mor_case_boundaries"}
    policy = {
        "NONGOAL-01": ("ot_write", "refuse", "FORL-REF-401"),
        "NONGOAL-02": ("rip_and_replace_incumbent", "out_of_scope", ""),
        "NONGOAL-03": ("plant_autonomy_milestone", "out_of_scope", ""),
        "NONGOAL-04": ("llm_plan_explainer_as_wedge", "out_of_scope", ""),
        "NONGOAL-05": ("value_at_stake_as_justification", "refuse", ""),
        "NONGOAL-06": ("fork_sibling", "refuse_route_upstream_ask", ""),
        "NONGOAL-07": ("sibling_owned_scope", "route_to_sibling_owner", ""),
    }
    out = [
        "# Premise-attribution records (plan §5.2, §0.8 ADR-022, §7.5/§49; BD-020).",
        "# While OPEN-OWN-15 is `Default` in registries/owner_rulings.toml, every record here carries",
        "# attribution = \"lead_default\". `owner` becomes valid only for a record that an OPEN-OWN-15 ruling's ADR confirms",
        "# (its `Confirms:` line). The policy behaviour of a record never depends on its attribution.",
        "# Built by scripts/owner/build_lock_drafts.py; checked by scripts/owner/lock_drafts.py attribution.",
        'schema = "forl.premise_attribution.v1"',
        'owner_ruling = "OPEN-OWN-15"',
        "",
    ]
    for c in nongoals:
        rid = c[0]
        a, dcs, ref = policy[rid]
        out += ["[[record]]", f"id = {tq(rid)}", 'kind = "nongoal"', f"premise = {tq(premise.get(rid, 'none'))}",
                f"text = {tq(c[1])}", f"why = {tq(c[2])}", f"source = {tq('§5.2; ' + c[3])}", 'attribution = "lead_default"',
                f"policy = {{ action = {tq(a)}, decision = {tq(dcs)}, refusal = {tq(ref)} }}", ""]
    p022 = adr_parts(lines, "ADR-022")
    out += ["[[record]]", 'id = "ADR-022"', 'kind = "adr"', 'premise = "no_fork"', f"text = {tq(p022['decision'])}",
            f"why = {tq(p022['why'])}", 'source = "§0.8 ADR-022"', 'attribution = "lead_default"',
            'policy = { action = "fork_sibling", decision = "refuse_route_upstream_ask", refusal = "" }', ""]
    lanes = table_rows(section(lines, "## 49. ") if any(l.startswith("## 49. ") for l in lines) else lines, r"LANE-")
    lane_ids = [c[0] for c in lanes]
    out += ["[[record]]", 'id = "DATA-LANES"', 'kind = "data_lane_schema"', 'premise = "no_private_data_at_start"',
            f"text = {tq('Data lanes ' + ', '.join(lane_ids) + ': where bytes live and under which licence (§49); not EvidenceLanes and not access classes (§7.5).')}",
            f"why = {tq('LANE-PILOT (TIER-D, M2+) is the only lane for private site data, air-gapped on premises: ' + lanes[-1][2])}",
            'source = "§7.5; §49 lanes table (R1 §4.6; B5 §4.1 amended)"', 'attribution = "lead_default"',
            'policy = { action = "private_data_outside_pilot_lane", decision = "refuse", refusal = "" }',
            f"lanes = {tlist(lane_ids)}", ""]
    return "\n".join(out)


def write_new(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    if os.path.exists(path):
        print(f"refusing to overwrite {os.path.basename(path)}", file=sys.stderr)
        sys.exit(2)
    with open(path, "x", encoding="utf-8") as fh:
        fh.write(text if text.endswith("\n") else text + "\n")


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--root", default=REPO, help="the repository whose plan is read")
    ap.add_argument("--out", default=None, help="where to write (default: --root); tests rebuild into a work dir")
    a = ap.parse_args()
    out = a.out or a.root
    lines = read_plan(a.root)
    drafts, lock = build_drafts(lines)
    for d in drafts:
        write_new(os.path.join(out, "docs/adr/drafts", f"DRAFT-{d['topic'].replace('_', '-')}.md"), render_draft(d, lock))
    write_new(os.path.join(out, "registries/premise_attribution.toml"), build_records(lines))
    print(f"wrote {len(drafts)} drafts and registries/premise_attribution.toml")


if __name__ == "__main__":
    main()
