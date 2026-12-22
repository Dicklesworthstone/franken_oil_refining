#!/usr/bin/env python3
"""Write registries/decision_classes.toml and registries/human_acts.toml (BD-079; plan §44.5-§44.8, FE-14).

The plan's cells are copied verbatim: every §44.6 class row, every §44.7 act row and every §44.8 control row, read
from the assembled plan. The typed fields beside them come from the interpretation tables below, one entry per row,
each a stated reading of its cell. The import stops on any disagreement: a plan row without an interpretation, an
interpretation without a plan row, a cell count that is not the table's, or an act whose role cell does not carry
the delegation the table below gives it.

Stated rules (the plan names the field, not every value):
- `rev.worst` / `sev.worst`: the worst case of a range ("1-0" is REV0, "1-2" is SEV2; BD-079: "the effective value
  at check time is the worst case of the range"). DC-FIN-CLOSE's REV is "per FA" and stays so.
- `sev.rule = "worst_case"` only where the cell says L_wc (DC-SPOT, §44.5 DR-X5-3). Its consequence horizon and
  reversal model are §44.5's GA-19 bullets applied to spot trades (lead reading; owner to confirm).
- `ceiling_basis` (C110; §44.5 "every registry row labels which one sets its ceiling"; lead reading, owner to
  confirm): Band B rows are `legal_fact` (acts assigned by rule to a named human role); Band C rows are `owner_value`
  (OPEN-OWN-11's default ceilings; §44.5 "owner value and prudence, not law"); Band A rows, DC-PRA (barred pending
  an owner and counsel ruling) and DC-FIN-CLOSE (the FA agent profile, C102) are `prudence`.
- Jurisdiction rows (§44.6): US-federal and US-CA carry the class ceiling; CA-federal and CA-provinces carry it cut to
  A2 with lane E dropped (Canadian sites run at A2 + P until OPEN-OWN-21) and are labelled [U] (FE-14). US-CA rows of
  the classes whose acts include HA-MOC-APPROVE carry the California legal floor (8 CCR 5189.1(n); MOOC (t) and MOC
  (n), with DMR/HCA (n)(3) and HF (s)(5) on a Major Change); DC-ROSTER's carries MOOC (t) (HA-MOOC-CERT). Each row's
  `acts` are the class's acts (its cell's HA ids and every act naming the class) whose jurisdiction covers the row.
- Act delegation: the role cell's parenthetical (`site_policy`, `none`, `designee{...}`); a role cell with none is
  `none` (P1 ruling S2 G03-I26, binding, the most restrictive value).

Python 3.11+ and the standard library suffice. `--check` compares the committed files and exits 1 on drift.
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PLAN_PATH = "COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md"
CLASSES_OUT = "registries/decision_classes.toml"
ACTS_OUT = "registries/human_acts.toml"

CLASS_HEADER = "| Class | Decision (clock) | REV | SEV | Band | ADR ceiling"
ACT_HEADER = "| ID | Act | Rule and label | Jurisdiction | Role (delegation) | Classes |"
CONTROL_HEADER = "| Control | Applies to | Mechanism | Source |"

LEVELS = ["A0", "A1", "A2", "A3", "A4"]
JURISDICTIONS = ["US-federal", "US-CA", "CA-federal", "CA-provinces"]
# Act jurisdiction selector -> the class jurisdiction rows it covers (P1 S2 G03-I24; `per carrier` reads as every one).
ACT_COVERS = {
    "all": JURISDICTIONS,
    "US": ["US-federal", "US-CA"],
    "US-CA": ["US-CA"],
    "CA": ["CA-federal", "CA-provinces"],
    "CA-federal": ["CA-federal"],
    "per carrier": JURISDICTIONS,
}

# §44.8 control ids, in the table's row order.
CONTROL_IDS = {
    "Tag 50 and ATS operator": "tag50_ats_operator",
    "Position aggregation": "position_aggregation",
    "Bona fide hedge status": "bona_fide_hedge_status",
    "PRA submissions": "pra_barred",
    "Ordinary-course guard and clean team": "ordinary_course_guard",
    "Verified receipt capacity": "verified_receipt_capacity",
    "Obligation register": "obligation_register",
    "RIN usage rules": "rin_usage_rules",
}

SPOT_HORIZON = (
    "every consequence of the sales and purchases the envelope admits before T_detect, whenever it realizes: "
    "binding terms through delivery and settlement (§44.5, EDR GA-19)"
)
SPOT_REVERSAL = (
    "offsetting trades after detection, sized by the realistic reversal time and its cost, liquidity and margin "
    "calls, and common-cause exposure under one cumulative limit (§44.5, EDR GA-19)"
)


def lvl(level: str, **extra) -> dict:
    return {"kind": "level", "level": level, **extra}


NONE = {"kind": "none"}
DRAFT = {"kind": "draft"}
RANGE_A1_A2 = {"kind": "range", "low": "A1", "high": "A2"}
OB = ("obligation_register", None)

# One entry per §44.6 row: rev worst, sev (rule, worst), bands, ceiling, basis, lane, acts, controls, extras.
CLASSES: dict[str, dict] = {
    "DC-SIS": dict(rev="REV0", sev=("fixed", "SEV3"), bands=["A"], ceiling=NONE, basis="prudence", lane="none",
                   acts=[], controls=[], verbs_real=[], verbs_gym=[]),
    "DC-REG": dict(rev="REV2", sev=("fixed", "SEV3"), bands=["A"], ceiling=NONE, basis="prudence", lane="none",
                   acts=[], controls=[], verbs_real=[]),
    "DC-APC": dict(rev="REV2", sev=("fixed", "SEV3"), bands=["C"], ceiling=lvl("A1"), basis="owner_value", lane="P",
                   acts=["HA-MOC-APPROVE"], controls=[]),
    "DC-OPS": dict(rev="REV2", sev=("fixed", "SEV2"), bands=["C"], ceiling=lvl("A2"), basis="owner_value", lane="P",
                   acts=[], controls=[], refusals=[402]),
    "DC-BLEND": dict(rev="REV1", sev=("fixed", "SEV2"), bands=["C"], ceiling=lvl("A2"), basis="owner_value",
                     lane="P", acts=["HA-COA-RELEASE", "HA-CUSTODY-TICKET"], controls=[]),
    "DC-TANK": dict(rev="REV0", sev=("fixed", "SEV2"), bands=["C"], ceiling=lvl("A2"), basis="owner_value", lane="P",
                    acts=["HA-PTW-ISSUE"], controls=[]),
    "DC-SCHED": dict(rev="REV3", sev=("fixed", "SEV2"), bands=["C"],
                     ceiling={"kind": "by_sev", "sev1": "A3", "sev2": "A2"}, basis="owner_value", lane="E", acts=[],
                     controls=[]),
    "DC-LAB": dict(rev="REV3", sev=("fixed", "SEV1"), bands=["C"], ceiling=lvl("A4"), basis="owner_value", lane="E",
                   acts=[], controls=[]),
    "DC-DQ": dict(rev="REV3", sev=("fixed", "SEV1"), bands=["C"], ceiling=lvl("A4"), basis="owner_value", lane="E",
                  acts=[], controls=[]),
    "DC-FCST": dict(rev="REV3", sev=("fixed", "SEV1"), bands=["C"], ceiling=lvl("A4"), basis="owner_value", lane="E",
                    acts=[], controls=[]),
    "DC-NOM": dict(rev="REV2", sev=("fixed", "SEV2"), bands=["C"], ceiling=lvl("A2"), basis="owner_value", lane="E",
                   acts=[], controls=[("verified_receipt_capacity", None)], b4="A3 + witness"),
    "DC-NOM-AFFIDAVIT": dict(rev="REV1", sev=("fixed", "SEV3"), bands=["B"], ceiling=DRAFT, basis="legal_fact",
                             lane="none", acts=["HA-NOM-AFFIDAVIT"], controls=[OB]),
    "DC-SPOT": dict(rev="REV1", sev=("worst_case", "SEV2"), bands=["C"], ceiling=lvl("A2"), basis="owner_value",
                    lane="E", acts=[],
                    controls=[("tag50_ats_operator", "futures legs"), ("position_aggregation", None)],
                    b4="A4 + witness: inadmissible"),
    "DC-HEDGE": dict(rev="REV1", sev=("fixed", "SEV2"), bands=["C"], ceiling=lvl("A2"), basis="owner_value",
                     lane="E", acts=["HA-ATS-OPERATOR"],
                     controls=[("tag50_ats_operator", None), ("position_aggregation", None),
                               ("bona_fide_hedge_status", None)], b4="A3"),
    "DC-RIN-TRADE": dict(rev="REV1", sev=("fixed", "SEV2"), bands=["C"], ceiling=lvl("A2"), basis="owner_value",
                         lane="E", acts=[], controls=[("rin_usage_rules", None)], b4="A3"),
    "DC-RIN-RETIRE": dict(rev="REV1", sev=("fixed", "SEV3"), bands=["B"], ceiling=DRAFT, basis="legal_fact",
                          lane="none", acts=["HA-RFS-COMPLIANCE"], controls=[("rin_usage_rules", None), OB]),
    "DC-WO": dict(rev="REV3", sev=("fixed", "SEV1"), bands=["C"], ceiling=lvl("A4"), basis="owner_value", lane="E",
                  acts=[], controls=[]),
    "DC-DEFER": dict(rev="REV0", sev=("fixed", "SEV3"), bands=["B"], ceiling=lvl("A1"), basis="legal_fact",
                     lane="none", acts=["HA-DEFER-APPROVE", "HA-MI-SIGNOFF"], controls=[OB]),
    "DC-CRUDE": dict(rev="REV1", sev=("fixed", "SEV3"), bands=["C"], ceiling=lvl("A2", permanent=True),
                     basis="owner_value", lane="none", acts=["HA-CUSTODY-TICKET"], controls=[]),
    "DC-CAT-TA-TIME": dict(rev="REV1", sev=("fixed", "SEV3"), bands=["C"], ceiling=RANGE_A1_A2, basis="owner_value",
                           lane="none", acts=["HA-MOC-APPROVE"], controls=[], status=("ratified", "R3-agy_1-28"),
                           plan_refs=["§21.11–§21.12"]),
    "DC-CAT-TA": dict(rev="REV0", sev=("fixed", "SEV3"), bands=["C"], ceiling=RANGE_A1_A2, basis="owner_value",
                      lane="none", acts=["HA-MOC-APPROVE", "HA-PSSR", "HA-PTW-ISSUE"], controls=[]),
    "DC-MOC": dict(rev="REV0", sev=("fixed", "SEV3"), bands=["B"], ceiling=lvl("A1"), basis="legal_fact",
                   lane="none", acts=["HA-MOC-APPROVE", "HA-PSSR"], controls=[OB]),
    "DC-ENV-REPORT": dict(rev="REV1", sev=("fixed", "SEV3"), bands=["B"], ceiling=DRAFT, basis="legal_fact",
                          lane="none", acts=["HA-TITLEV-ACC", "HA-GHGRP-CERT", "HA-LCFS-CFR-REPORT", "HA-RMP-CERT"],
                          controls=[OB]),
    "DC-FIN-CLOSE": dict(rev="per_fa", sev=("fixed", "SEV3"), bands=["B", "C"], ceiling={"kind": "fa_profile"},
                         basis="prudence", lane="none",
                         acts=["HA-FA-PERIOD-LOCK", "HA-SEC-CERT", "HA-NI52109-CERT"], controls=[OB]),
    "DC-CAPEX": dict(rev="REV0", sev=("fixed", "SEV3"), bands=["C"], ceiling=lvl("A1"), basis="owner_value",
                     lane="none", acts=["HA-CAPEX-APPROVE", "HA-BOARD-RESOLUTION"],
                     controls=[("ordinary_course_guard", "M&A")]),
    "DC-ROSTER": dict(rev="REV2", sev=("fixed", "SEV3"), sev_condition="psm_sensitive", bands=["B", "C"],
                      ceiling=lvl("A1"), basis="owner_value", lane="none",
                      acts=["HA-MOOC-CERT", "HA-HOURS-EXCEPTION"], controls=[("obligation_register", "US-CA")],
                      status=("ratified", "R3-agy_1-28"), plan_refs=["§23"]),
    "DC-PRA": dict(rev="REV1", sev=("fixed", "SEV3"), bands=["C"], ceiling={"kind": "barred"}, basis="prudence",
                   lane="none", acts=[], controls=[("pra_barred", None)], verbs_real=[], verbs_gym=[],
                   status=("proposed", None)),
}

# One entry per §44.7 row: jurisdiction tokens and note, role, delegation (kind, designee rule, conditions), classes,
# and the class cell's trailing note.
ACTS: dict[str, dict] = {
    "HA-COA-RELEASE": dict(j=["all"], role="QA/lab authority", deleg=("site_policy",), classes=["DC-BLEND"]),
    "HA-CUSTODY-TICKET": dict(j=["all"], role="measurement/custody role", deleg=("site_policy",),
                              classes=["DC-BLEND", "DC-CRUDE", "DC-NOM"]),
    "HA-MOC-APPROVE": dict(j=["US", "US-CA"], role="MOC authority", deleg=("site_policy",),
                           classes=["DC-MOC", "DC-CAT-TA", "DC-APC", "promotions"]),
    "HA-PSSR": dict(j=["US"], role="PSSR team", deleg=("site_policy",), classes=["DC-MOC", "DC-CAT-TA"]),
    "HA-MOOC-CERT": dict(j=["US-CA"], role="refinery manager",
                         deleg=("designee", "(t)(5)", "refinery manager or designee (C099 VER)"),
                         classes=["DC-ROSTER", "promotions"]),
    "HA-PTW-ISSUE": dict(j=["all"], role="permit issuer", deleg=("site_policy",),
                         classes=["DC-WO", "DC-CAT-TA", "DC-TANK"]),
    "HA-DEFER-APPROVE": dict(j=["US"], role="MI authority", deleg=("site_policy",), classes=["DC-DEFER"]),
    "HA-MI-SIGNOFF": dict(j=["US"], role="inspector of record", deleg=("site_policy",),
                          classes=["DC-WO", "DC-DEFER"]),
    "HA-HOURS-EXCEPTION": dict(j=["all"], role="site manager", deleg=("site_policy",), classes=["DC-ROSTER"]),
    "HA-PSM-AUDIT-CERT": dict(j=["US"], role="employer certifier", deleg=("site_policy",), classes=["DC-MOC"]),
    "HA-RMP-CERT": dict(j=["US"], role="qualified person; signer", deleg=("site_policy",),
                        classes=["DC-ENV-REPORT"]),
    "HA-TITLEV-ACC": dict(j=["US"], role="responsible official",
                          deleg=("designee", "70.2", "designee only if > 250 persons or > $25M sales, or with "
                                 "advance approval (X5 L25; C085 VER)"),
                          classes=["DC-ENV-REPORT"]),
    "HA-GHGRP-CERT": dict(j=["US"], role="designated representative [U]", deleg=("none",),
                          classes=["DC-ENV-REPORT"]),
    "HA-RFS-COMPLIANCE": dict(j=["US"], role="responsible corporate officer", deleg=("none",),
                              classes=["DC-RIN-RETIRE"]),
    "HA-LCFS-CFR-REPORT": dict(j=["US-CA", "CA-federal"], role="reporting officer [U]", deleg=("none",),
                               classes=["DC-ENV-REPORT"]),
    "HA-SEC-CERT": dict(j=["US"], role="principal executive and financial officers", deleg=("none",),
                        classes=["DC-FIN-CLOSE"]),
    "HA-NI52109-CERT": dict(j=["CA"], role="certifying officers", deleg=("none",), classes=["DC-FIN-CLOSE"]),
    "HA-FA-PERIOD-LOCK": dict(j=["all"], role="controller", deleg=("site_policy",), classes=["DC-FIN-CLOSE"]),
    "HA-NOM-AFFIDAVIT": dict(j=["per carrier"], role="officer",
                             deleg=("designee", "carrier rule", "carrier tariff, e.g. Enbridge DVP (C084, C088, C107, "
                                    "C108)"),
                             classes=["DC-NOM-AFFIDAVIT"]),
    "HA-ATS-OPERATOR": dict(j=["US"], role="named ATS operator", deleg=("site_policy",),
                            classes=["DC-HEDGE", "DC-SPOT"]),
    "HA-GRANT-SIGN": dict(j=["all"], role="DoA holder + SoD witness", deleg=("none",),
                          classes=["every E-lane class"]),
    "HA-RATIFY": dict(j=["all"], role="MOC authority + class owner", deleg=("none",),
                      classes=["every P-lane class"]),
    "HA-APPROVER-BUDGET": dict(j=["all"], role="budget owner", deleg=("site_policy",), classes=["every A2 class"],
                               classes_note="`FORL-REF-311`", refusals=[311]),
    "HA-WORK-DIRECTION": dict(j=["CA"], role="the human with authority to direct", deleg=("site_policy",),
                              classes=["DC-WO", "DC-ROSTER", "DC-CAT-TA"]),
    "HA-STOP-WORK": dict(j=["US-CA"], j_note="(site policy elsewhere)", role="any employee", deleg=("none",),
                         classes=["all"], classes_note="INV-WAR-13"),
    "HA-CAPEX-APPROVE": dict(j=["all"], role="DoA holder for the tier", deleg=("site_policy",),
                             classes=["DC-CAPEX"], classes_note="`StageGate.human_act`"),
    "HA-BOARD-RESOLUTION": dict(j=["all"], role="board of directors", deleg=("none",), classes=["DC-CAPEX"]),
    # The human steps that §60.9 remedies name (ADR-030, ruling B). They cover no class.
    "HA-OWNER-RULING": dict(j=["all"], role="project owner", deleg=("none",), classes=["refusal remedies"],
                            classes_note="`FORL-REF-301`, `FORL-REF-304`", refusals=[301, 304]),
    "HA-COUNSEL-REVIEW": dict(j=["all"], role="counsel", deleg=("none",), classes=["refusal remedies"],
                              classes_note="`FORL-REF-301`", refusals=[301]),
    "HA-TOKEN-PRESENT": dict(j=["all"], role="the human the token names", deleg=("none",), classes=["refusal remedies"],
                             classes_note="`FORL-REF-303`", refusals=[303]),
    "HA-ROW-REATTEST": dict(j=["all"], role="the row's own role", deleg=("none",), classes=["refusal remedies"],
                            classes_note="`FORL-REF-304`", refusals=[304]),
    "HA-SUSPENSION-RELEASE": dict(j=["all"], role="releasing role [U]", deleg=("none",), classes=["refusal remedies"],
                                  classes_note="`FORL-REF-307`", refusals=[307]),
    "HA-SOD-WITNESS": dict(j=["all"], role="SoD witness, neither preparer nor signer", deleg=("none",), classes=["refusal remedies"],
                           classes_note="`FORL-REF-308`", refusals=[308]),
    "HA-POLICY-ACTIVATE": dict(j=["all"], role="acknowledging role at the site [U]", deleg=("none",), classes=["refusal remedies"],
                               classes_note="`FORL-REF-312`", refusals=[312]),
    "HA-REGULATED-SIGN": dict(j=["all"], role="the signatory that the regulated act's own row names", deleg=("none",), classes=["refusal remedies"],
                              classes_note="`FORL-REF-408`", refusals=[408]),
    "HA-SANCTIONS-REVIEW": dict(j=["all"], role="sanctions reviewer [U]", deleg=("none",), classes=["refusal remedies"],
                                classes_note="`FORL-REF-813`", refusals=[813]),
}

CA_MOC_PACKAGES = [
    ("MOOC (t)", None),
    ("MOC (n)", None),
    ("DMR/HCA (n)(3)", "a Major Change that introduces or worsens a hazard"),
    ("HF (s)(5)", "a Major Change that introduces or worsens a hazard"),
]
CA_MOC_NOTE = (
    "8 CCR 5189.1(n)(4)–(5): qualified personnel, appropriate methods, employee participation (FACT legal floor; C086 "
    "PART); promotions emit MOOC under (t) and MOC under (n); operator shutdown and stop-work rights ((q)(5)(A)) are "
    "never countermanded (FE-14)"
)
US_MOC_NOTE = (
    "29 CFR 1910.119(l)(2)(v) requires procedures to address authorization requirements and names no human (DESIGN "
    "prudence floor; C086 PART)"
)
CA_MOOC_NOTE = "8 CCR 5189.1(t)(2), (t)(5): MOOC certification by the refinery manager or designee (C099 VER)"
CANADA_NOTE = (
    "Canadian sites run at A2 + P only until OPEN-OWN-21 is ruled (§44.6); CSA Z767 and the E2 Regulations "
    "(SOR/2019-51) are [U] (FE-14)"
)
PROVINCES_NOTE = "every province; provincial rows are [U] (FE-14) and run at A2 + P until OPEN-OWN-21 is ruled"


def fail(msg: str) -> None:
    raise SystemExit(f"import_authority: {msg}")


def table(lines: list[str], header: str, ncells: int) -> list[list[str]]:
    starts = [i for i, l in enumerate(lines) if l.startswith(header)]
    if len(starts) != 1:
        fail(f"expected one table headed {header!r}, found {len(starts)}")
    rows = []
    for l in lines[starts[0] + 2:]:
        if not l.startswith("|"):
            break
        cells = [c.strip() for c in l.strip().strip("|").split("|")]
        if len(cells) != ncells:
            fail(f"{len(cells)} cells, not {ncells}: {l}")
        rows.append(cells)
    return rows


def q(s: str) -> str:
    return json.dumps(s, ensure_ascii=False)


def inline(d: dict) -> str:
    parts = []
    for k, v in d.items():
        if isinstance(v, bool):
            parts.append(f"{k} = {'true' if v else 'false'}")
        else:
            parts.append(f"{k} = {q(v)}")
    return "{ " + ", ".join(parts) + " }"


def strs(xs: list[str]) -> str:
    return "[" + ", ".join(q(x) for x in xs) + "]"


def canada_cap(c: dict) -> dict:
    kind = c["kind"]
    if kind == "level":
        return {"kind": "level", "level": min(c["level"], "A2", key=LEVELS.index)}
    if kind == "range":
        high = min(c["high"], "A2", key=LEVELS.index)
        return {"kind": "level", "level": high} if high == c["low"] else {"kind": "range", "low": c["low"], "high": high}
    if kind == "by_sev":
        return {"kind": "level", "level": "A2"}
    return dict(c)


def class_id(cell: str) -> str:
    return cell.split()[0]


def build(plan: str) -> tuple[str, str]:
    lines = plan.splitlines()
    class_rows = table(lines, CLASS_HEADER, 10)
    act_rows = table(lines, ACT_HEADER, 6)
    control_rows = table(lines, CONTROL_HEADER, 4)
    ids = [class_id(r[0]) for r in class_rows]
    if sorted(ids) != sorted(CLASSES) or len(ids) != len(set(ids)):
        fail(f"class rows {ids} do not match the interpretation table {sorted(CLASSES)}")
    act_ids = [class_id(r[0]) for r in act_rows]
    if sorted(act_ids) != sorted(ACTS) or len(act_ids) != len(set(act_ids)):
        fail(f"act rows {act_ids} do not match the interpretation table {sorted(ACTS)}")
    controls = {}
    for name, applies, mechanism, source in control_rows:
        if name not in CONTROL_IDS:
            fail(f"§44.8 control {name!r} has no id")
        controls[CONTROL_IDS[name]] = (applies, mechanism, source)
    if len(controls) != len(CONTROL_IDS):
        fail("§44.8 has a control the id table lacks")

    # Every act's covered jurisdictions and the classes it names by id.
    act_covers = {a: sorted({j for t in ACTS[a]["j"] for j in ACT_COVERS[t]}, key=JURISDICTIONS.index) for a in ACTS}
    named = {c: [a for a in act_ids if c in ACTS[a]["classes"]] for c in ids}

    out = [
        "# BD-079: the §44.6 decision-class registry (FE-14). Written by scripts/registry/import_authority.py from the",
        "# assembled plan: `cell`, `decision`, the `text` fields, `test_lane`, `controls_text`, `on_demotion` and every",
        "# control's `applies`/`mechanism`/`source` are the plan's cells verbatim; the typed fields are the script's",
        "# stated readings (see its docstring). `ceiling_basis` and DC-SPOT's horizon and reversal model are lead",
        "# readings for the owner to confirm. Re-run the import; `--check` reports drift.",
        "schema_version = 1",
        'source = "plan §44.5-§44.8 (09_partVI.md); P1 rulings S2 G03-I23..I28; BD-079"',
        "",
    ]
    for r in class_rows:
        cid = class_id(r[0])
        c = CLASSES[cid]
        out.append("[[class]]")
        out.append(f"id = {q(cid)}")
        out.append(f"cell = {q(r[0])}")
        out.append(f"decision = {q(r[1])}")
        status = c.get("status", ("active", None))
        out.append(f"status = {q(status[0])}")
        if status[1]:
            out.append(f"status_ref = {q(status[1])}")
        if c.get("plan_refs"):
            out.append(f"plan_refs = {strs(c['plan_refs'])}")
        out.append(f"rev = {inline({'text': r[2], 'worst': c['rev']})}")
        sev = {"text": r[3], "rule": c["sev"][0], "worst": c["sev"][1]}
        if c.get("sev_condition"):
            sev["condition"] = c["sev_condition"]
        if c["sev"][0] == "worst_case":
            sev["consequence_horizon"] = SPOT_HORIZON
            sev["reversal_model"] = SPOT_REVERSAL
        out.append(f"sev = {inline(sev)}")
        out.append(f"band = {inline({'text': r[4]})}")
        out.append(f"bands = {strs(c['bands'])}")
        out.append(f"ceiling = {inline({'text': r[5], **c['ceiling']})}")
        out.append(f"ceiling_basis = {q(c['basis'])}")
        if c.get("b4"):
            out.append(f"b4_ceiling = {q(c['b4'])}")
        out.append(f"lane = {inline({'text': r[6], 'lane': c['lane']})}")
        out.append(f"test_lane = {q(r[7])}")
        cell_acts = re.findall(r"HA-[A-Z0-9]+(?:-[A-Z0-9]+)*", r[8])
        if cell_acts != c["acts"]:
            fail(f"{cid}: the cell names {cell_acts}, the table {c['acts']}")
        out.append(f"acts = {strs(c['acts'])}")
        out.append(f"controls_text = {q(r[8])}")
        out.append(f"on_demotion = {q(r[9])}")
        if c.get("refusals"):
            out.append("refusals = [" + ", ".join(str(x) for x in c["refusals"]) + "]")
        for k in ("verbs_real", "verbs_gym"):
            if k in c:
                out.append(f"{k} = {strs(c[k])}")
        for cid_control, scope in c["controls"]:
            applies, mechanism, source = controls[cid_control]
            out.append("")
            out.append("[[class.control]]")
            out.append(f"id = {q(cid_control)}")
            if scope:
                out.append(f"scope = {q(scope)}")
            out.append(f"applies = {q(applies)}")
            out.append(f"mechanism = {q(mechanism)}")
            out.append(f"source = {q(source)}")
        class_acts = list(dict.fromkeys(c["acts"] + named[cid]))
        moc = "HA-MOC-APPROVE" in class_acts
        for j in JURISDICTIONS:
            canadian = j.startswith("CA-")
            row: dict = {"j": j}
            cap = canada_cap(c["ceiling"]) if canadian else dict(c["ceiling"])
            lane = ("none" if c["lane"] == "E" else c["lane"]) if canadian else c["lane"]
            label, basis, note, packages = "DESIGN", c["basis"], None, []
            if canadian:
                label, note = "[U]", CANADA_NOTE if j == "CA-federal" else PROVINCES_NOTE
            elif j == "US-CA" and moc:
                label, basis, note, packages = "FACT", "legal_fact", CA_MOC_NOTE, CA_MOC_PACKAGES
            elif j == "US-CA" and cid == "DC-ROSTER":
                label, basis, note, packages = "FACT", "legal_fact", CA_MOOC_NOTE, [("MOOC (t)", None)]
            elif j == "US-federal" and moc:
                basis, note = "prudence", US_MOC_NOTE
            acts = [a for a in class_acts if j in act_covers[a]]
            out.append("")
            out.append("[[class.jurisdiction]]")
            out.append(f"j = {q(j)}")
            out.append(f"cap = {inline(cap)}")
            out.append(f"lane = {q(lane)}")
            out.append(f"label = {q(label)}")
            out.append(f"basis = {q(basis)}")
            out.append(f"acts = {strs(acts)}")
            if packages:
                pk = [inline({"id": p} if w is None else {"id": p, "when": w}) for p, w in packages]
                out.append("packages = [" + ", ".join(pk) + "]")
            if note:
                out.append(f"note = {q(note)}")
        out.append("")
    classes_toml = "\n".join(out)

    out = [
        "# BD-079: the §44.7 never-delegable act registry (FE-14). Written by scripts/registry/import_authority.py from",
        "# the assembled plan: `cell`, `act`, `rule`, `jurisdiction_text`, `role_text` and `classes_text` are the plan's",
        "# cells verbatim; `jurisdiction`, `role`, `delegation` and `classes` are the script's stated readings. A role",
        "# cell without a delegation token is `none` (P1 ruling S2 G03-I26). Re-run the import; `--check` reports drift.",
        "schema_version = 1",
        'source = "plan §44.7 (09_partVI.md); P1 rulings S2 G03-I23..I26; BD-079"',
        "",
    ]
    for r in act_rows:
        aid = class_id(r[0])
        a = ACTS[aid]
        deleg = a["deleg"]
        role_cell = r[4]
        token = {"site_policy": "site_policy", "none": "**none**", "designee": "designee{"}[deleg[0]]
        if deleg[0] == "designee":
            if f"designee{{{deleg[1]}}}" not in role_cell:
                fail(f"{aid}: role cell {role_cell!r} lacks designee{{{deleg[1]}}}")
        elif deleg[0] == "site_policy" and token not in role_cell:
            fail(f"{aid}: role cell {role_cell!r} lacks site_policy")
        elif deleg[0] == "none" and ("site_policy" in role_cell or "designee{" in role_cell):
            fail(f"{aid}: role cell {role_cell!r} names a delegation; the table says none")
        if deleg[0] == "designee" and deleg[2] not in r[2] and deleg[2] not in role_cell:
            fail(f"{aid}: the designee conditions are not the rule cell's text")
        for t in a["j"]:
            if t not in r[3]:
                fail(f"{aid}: jurisdiction token {t!r} not in {r[3]!r}")
        cls_tokens = [t.strip() for t in r[5].split(";")[0].split(",")]
        if cls_tokens != a["classes"]:
            fail(f"{aid}: classes cell {r[5]!r} reads {cls_tokens}, the table {a['classes']}")
        out.append("[[act]]")
        out.append(f"id = {q(aid)}")
        out.append(f"cell = {q(r[0])}")
        out.append(f"act = {q(r[1])}")
        out.append(f"rule = {q(r[2])}")
        out.append(f"jurisdiction = {strs(a['j'])}")
        out.append(f"jurisdiction_text = {q(r[3])}")
        if a.get("j_note"):
            out.append(f"jurisdiction_note = {q(a['j_note'])}")
        out.append(f"role = {q(a['role'])}")
        out.append(f"role_text = {q(role_cell)}")
        d = {"kind": deleg[0]}
        if deleg[0] == "designee":
            d["rule"], d["conditions"] = deleg[1], deleg[2]
        out.append(f"delegation = {inline(d)}")
        out.append(f"classes = {strs(a['classes'])}")
        out.append(f"classes_text = {q(r[5])}")
        if a.get("classes_note"):
            out.append(f"classes_note = {q(a['classes_note'])}")
        if a.get("refusals"):
            out.append("refusals = [" + ", ".join(str(x) for x in a["refusals"]) + "]")
        out.append("")
    acts_toml = "\n".join(out)
    return classes_toml, acts_toml


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--check", action="store_true", help="compare the committed files; exit 1 on drift")
    parser.add_argument("--plan", default=str(ROOT / PLAN_PATH), help="the assembled plan")
    args = parser.parse_args(argv)
    classes_toml, acts_toml = build(Path(args.plan).read_text(encoding="utf-8"))
    drift = 0
    for rel, text in ((CLASSES_OUT, classes_toml), (ACTS_OUT, acts_toml)):
        path = ROOT / rel
        if args.check:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                print(f"import_authority: {rel} drifts from the plan import", file=sys.stderr)
                drift = 1
        else:
            path.write_text(text, encoding="utf-8")
            print(f"import_authority: wrote {rel}")
    return drift


if __name__ == "__main__":
    sys.exit(main())
