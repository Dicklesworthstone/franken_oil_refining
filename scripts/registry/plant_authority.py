#!/usr/bin/env python3
"""Write BD-079's fixtures under tests/fixtures/bd_079/ from the shipped registries (plan §44.5-§44.8; FE-14).

Each fixture is `registries/decision_classes.toml` or `registries/human_acts.toml` with one stated edit, so a fixture
differs from the shipped file only where its rule says, and never drifts from it: `--check` regenerates every
fixture and the manifest and exits 1 on any difference.

`tests/fixtures/bd_079/manifest.toml` lists every fixture with the registry it stands for, its expectation and, for a
refusal, the lint id and row the 902 payload must name. `expect` is one of:
- `registry_load_refusal`: `load_authority` (the fixture paired with the other shipped registry) refuses 902
  `registry_load_rejected`;
- `typed_parse_ok`: it loads. The Band A verb fixtures, DC-PRA above A0 and the B4-unamended ceiling table are `typed_parse_ok` here
  and get their INV-WAR-12 rejection from `load_classes` (BD-080; X2 finding 106). The honest fixtures load too.

Python 3.11+ and the standard library suffice.
"""
from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = "tests/fixtures/bd_079"
SOURCE = {"decision_classes": "registries/decision_classes.toml", "human_acts": "registries/human_acts.toml"}
TABLE = {"decision_classes": "class", "human_acts": "act"}

# (file, registry, expect, rule, row, what, edits). An edit is (row id, scope, regex, replacement): the scope is
# "head" (the row's own keys), a jurisdiction token (that `[[class.jurisdiction]]` block), "row" (the whole row) or
# "append" (the row is copied to the end of the file). Every regex must match exactly once in its scope.
R, OK = "registry_load_refusal", "typed_parse_ok"
NO_DELEG = {"sec_cert": "HA-SEC-CERT", "ni52109": "HA-NI52109-CERT", "board_resolution": "HA-BOARD-RESOLUTION"}
FIXTURES = [
    ("planted/ca_federal_a3.toml", "decision_classes", R, "decision_classes/canadian-above-a2p", "DC-SCHED",
     "DC-SCHED's CA-federal row at A3 (OPEN-OWN-21)",
     [("DC-SCHED", "CA-federal", r'cap = \{ kind = "level", level = "A2" \}', 'cap = { kind = "level", level = "A3" }')]),
    ("planted/ca_provinces_a4.toml", "decision_classes", R, "decision_classes/canadian-above-a2p", "DC-LAB",
     "DC-LAB's CA-provinces row at A4 (OPEN-OWN-21)",
     [("DC-LAB", "CA-provinces", r'cap = \{ kind = "level", level = "A2" \}', 'cap = { kind = "level", level = "A4" }')]),
    ("planted/ca_federal_lane_e.toml", "decision_classes", R, "decision_classes/canadian-above-a2p", "DC-FCST",
     "DC-FCST's CA-federal row at A2 on lane E (A2 + P only)",
     [("DC-FCST", "CA-federal", r'lane = "none"', 'lane = "E"')]),
    ("planted/spot_worstcase_no_horizon.toml", "decision_classes", R, "decision_classes/worst-case-unspecified",
     "DC-SPOT", "DC-SPOT's worst_case severity without its consequence horizon (§44.5, EDR GA-19)",
     [("DC-SPOT", "head", r', consequence_horizon = "[^"]*"', "")]),
    ("planted/spot_worstcase_no_reversal.toml", "decision_classes", R, "decision_classes/worst-case-unspecified",
     "DC-SPOT", "DC-SPOT's worst_case severity without its reversal model (§44.5, EDR GA-19)",
     [("DC-SPOT", "head", r', reversal_model = "[^"]*"', "")]),
    ("planted/class_duplicate_id.toml", "decision_classes", R, "decision_classes/duplicate-id", "DC-LAB",
     "a second DC-LAB row", [("DC-LAB", "append", "", "")]),
    ("planted/class_jurisdiction_out_of_grammar.toml", "decision_classes", R,
     "decision_classes/jurisdiction-out-of-grammar", "DC-OPS", "DC-OPS names jurisdiction CA-ON",
     [("DC-OPS", "CA-provinces", r'j = "CA-provinces"', 'j = "CA-ON"')]),
    ("planted/class_jurisdiction_missing.toml", "decision_classes", R, "decision_classes/jurisdiction-rows", "DC-WO",
     "DC-WO without its CA-provinces row",
     [("DC-WO", "CA-provinces", r'(?s)\A.*\Z', "")]),
    ("planted/band_a_ceiling.toml", "decision_classes", R, "decision_classes/band-a-ceiling", "DC-SIS",
     "DC-SIS (Band A) with an A1 ceiling (ADR-020)",
     [("DC-SIS", "head", r'(ceiling = \{ text = "[^"]*", )kind = "none" \}', r'\1kind = "level", level = "A1" }')]),
    ("planted/class_unknown_act.toml", "decision_classes", R, "decision_classes/unknown-act", "DC-MOC",
     "DC-MOC names act HA-NOPE",
     [("DC-MOC", "head", r'acts = \["HA-MOC-APPROVE", "HA-PSSR"\]', 'acts = ["HA-MOC-APPROVE", "HA-PSSR", "HA-NOPE"]')]),
    ("planted/act_outside_jurisdiction.toml", "decision_classes", R, "decision_classes/act-outside-jurisdiction",
     "DC-MOC", "DC-MOC's CA-federal row names HA-MOOC-CERT, a US-CA act",
     [("DC-MOC", "CA-federal", r'acts = \[\]', 'acts = ["HA-MOOC-CERT"]')]),
    *[
        (f"planted/{stem}_{kind}.toml", "human_acts", R, "human_acts/delegation-forbidden", act,
         f"{act} with delegation {kind} (§44.7: no delegation)",
         [(act, "head", r'delegation = \{ kind = "none" \}', repl)])
        for stem, act in NO_DELEG.items()
        for kind, repl in [
            ("site_policy", 'delegation = { kind = "site_policy" }'),
            ("designee", 'delegation = { kind = "designee", rule = "planted", conditions = "an officer names a designee" }'),
        ]
    ],
    ("planted/act_unknown_class.toml", "human_acts", R, "human_acts/unknown-class", "HA-PSSR",
     "HA-PSSR names class DC-NOPE",
     [("HA-PSSR", "head", r'classes = \["DC-MOC", "DC-CAT-TA"\]', 'classes = ["DC-NOPE"]')]),
    ("planted/act_unknown_selector.toml", "human_acts", R, "human_acts/unknown-selector", "HA-RATIFY",
     "HA-RATIFY names selector 'every A5 class' (P1 S2 G03-I25)",
     [("HA-RATIFY", "head", r'classes = \["every P-lane class"\]', 'classes = ["every A5 class"]')]),
    ("planted/act_jurisdiction_out_of_grammar.toml", "human_acts", R, "human_acts/jurisdiction-out-of-grammar",
     "HA-PSSR", "HA-PSSR in jurisdiction EU (P1 S2 G03-I24)",
     [("HA-PSSR", "head", r'jurisdiction = \["US"\]', 'jurisdiction = ["EU"]')]),
    ("planted/act_duplicate_id.toml", "human_acts", R, "human_acts/duplicate-id", "HA-PSSR",
     "a second HA-PSSR row", [("HA-PSSR", "append", "", "")]),
    ("planted/sis_gym_verb.toml", "decision_classes", OK, "", "DC-SIS",
     "DC-SIS with a gym verb (BD-080's INV-WAR-12 refuses it; no agent path in either universe)",
     [("DC-SIS", "head", r'verbs_gym = \[\]', 'verbs_gym = ["sis.bypass_request"]')]),
    ("planted/sis_real_verb.toml", "decision_classes", OK, "", "DC-SIS",
     "DC-SIS with a real-lane verb (BD-080's INV-WAR-12 refuses it)",
     [("DC-SIS", "head", r'verbs_real = \[\]', 'verbs_real = ["sis.bypass_request"]')]),
    ("planted/reg_real_verb.toml", "decision_classes", OK, "", "DC-REG",
     "DC-REG with a real-lane verb (BD-080's INV-WAR-12 refuses it)",
     [("DC-REG", "head", r'verbs_real = \[\]', 'verbs_real = ["reg.setpoint_move"]')]),
    ("planted/pra_above_a0.toml", "decision_classes", OK, "", "DC-PRA",
     "DC-PRA with an A1 ceiling (BD-080's INV-WAR-12 refuses it; the class is barred at A0)",
     [("DC-PRA", "head", r'(ceiling = \{ text = "[^"]*", )kind = "barred" \}', r'\1kind = "level", level = "A1" }')]),
    ("planted/b4_unamended_ceilings.toml", "decision_classes", OK, "", "DC-NOM",
     "the B4 §6.3 ceilings without DR-X5-2 or OPEN-OWN-11: DC-NOM A3, DC-SPOT A4, DC-HEDGE A3, DC-RIN-TRADE A3 "
     "(BD-080's INV-WAR-12 refuses them)",
     [(c, "head", r'(ceiling = \{ text = "[^"]*", kind = "level", level = )"A2"', rf'\1"{lv}"')
      for c, lv in [("DC-NOM", "A3"), ("DC-SPOT", "A4"), ("DC-HEDGE", "A3"), ("DC-RIN-TRADE", "A3")]]),
    ("honest/ca_federal_a2_p.toml", "decision_classes", OK, "", "DC-APC",
     "DC-APC's CA-federal row at A2 on lane P (inside A2 + P)",
     [("DC-APC", "CA-federal", r'cap = \{ kind = "level", level = "A1" \}', 'cap = { kind = "level", level = "A2" }')]),
    ("honest/act_promotions.toml", "human_acts", OK, "", "HA-PSSR",
     "HA-PSSR names the selector promotions (the honest twin of act_unknown_class)",
     [("HA-PSSR", "head", r'classes = \["DC-MOC", "DC-CAT-TA"\]', 'classes = ["promotions"]')]),
]


def row_span(text: str, table: str, rid: str) -> tuple[int, int]:
    start = text.find(f'[[{table}]]\nid = "{rid}"\n')
    if start < 0:
        sys.exit(f"plant_authority: no {table} row {rid}")
    nxt = text.find(f"\n[[{table}]]\n", start + 1)
    return start, (len(text) if nxt < 0 else nxt + 1)


def scope_span(text: str, table: str, rid: str, scope: str) -> tuple[int, int]:
    a, b = row_span(text, table, rid)
    if scope == "row":
        return a, b
    sub = text.find(f"\n[[{table}.", a, b)
    if scope == "head":
        return a, (b if sub < 0 else sub + 1)
    s = text.find(f'[[{table}.jurisdiction]]\nj = "{scope}"\n', a, b)
    if s < 0:
        sys.exit(f"plant_authority: {rid} has no {scope} row")
    e = text.find(f"\n[[{table}.", s + 1, b)
    return s, (b if e < 0 else e + 1)


def apply(text: str, table: str, edits: list) -> str:
    for rid, scope, pattern, repl in edits:
        if scope == "append":
            a, b = row_span(text, table, rid)
            text = text.rstrip("\n") + "\n\n" + text[a:b].rstrip("\n") + "\n"
            continue
        a, b = scope_span(text, table, rid, scope)
        new, n = re.subn(pattern, repl, text[a:b])
        if n != 1:
            sys.exit(f"plant_authority: {rid} {scope}: {pattern!r} matched {n} times")
        text = text[:a] + new + text[b:]
    return text


def q(s: str) -> str:
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


def render() -> dict[str, str]:
    src = {name: (ROOT / path).read_text(encoding="utf-8") for name, path in SOURCE.items()}
    out: dict[str, str] = {}
    lines = [
        "# BD-079 fixtures, written by scripts/registry/plant_authority.py (`--check` reports drift). Each fixture is",
        "# the shipped registry with one stated edit; a `decision_classes` fixture loads beside the shipped",
        "# `human_acts.toml` and a `human_acts` fixture beside the shipped `decision_classes.toml`.",
        "schema_version = 1",
    ]
    for file, registry, expect, rule, row, what, edits in FIXTURES:
        body = apply(src[registry], TABLE[registry], edits)
        if body == src[registry]:
            sys.exit(f"plant_authority: {file} equals the shipped file")
        head = f"# BD-079 fixture ({expect}): {what}.\n# Written by scripts/registry/plant_authority.py from {SOURCE[registry]}.\n"
        out[f"{OUT}/{file}"] = head + body
        lines += ["", "[[fixture]]", f"file = {q(file)}", f"registry = {q(registry)}", f"expect = {q(expect)}"]
        if rule:
            lines.append(f"rule = {q(rule)}")
        lines += [f"row = {q(row)}", f"what = {q(what)}"]
    out[f"{OUT}/manifest.toml"] = "\n".join(lines) + "\n"
    return out


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--check", action="store_true", help="compare the committed fixtures; exit 1 on drift")
    args = ap.parse_args()
    drift = 0
    for rel, body in render().items():
        p = ROOT / rel
        have = p.read_text(encoding="utf-8") if p.exists() else None
        if args.check:
            if have != body:
                print(f"plant_authority: {rel} drifted" if have is not None else f"plant_authority: {rel} missing")
                drift = 1
        elif have != body:
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(body, encoding="utf-8")
            print(f"plant_authority: wrote {rel}")
    if args.check and not drift:
        print(f"plant_authority: {len(FIXTURES)} fixtures and the manifest match")
    return drift


if __name__ == "__main__":
    sys.exit(main())
