#!/usr/bin/env python3
"""Assemble COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md from planning/plan_parts/NN_*.md.

- Concatenates parts in numeric order.
- Moves each fenced block whose first line contains "DRAFTER NOTES" into
  planning/plan_parts/INTEGRATION_NOTES.md (with the part name), removing it from the plan.
- Checks that every fixed section heading from the spine (## 1. .. ## 72., PART headings, appendices A-L) appears
  exactly once, and reports duplicates, gaps and out-of-order sections.
- Writes to the path given by --out (default: the project's plan file). Never deletes anything.
"""
import argparse
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
PARTS = ROOT / "planning" / "plan_parts"
DEFAULT_OUT = ROOT / "COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md"

FENCE = re.compile(r"^(```+|~~~+)")


def split_notes(text: str):
    """Return (body_without_notes, [notes_blocks])."""
    lines = text.split("\n")
    out, notes, i = [], [], 0
    while i < len(lines):
        m = FENCE.match(lines[i])
        if m and "DRAFTER NOTES" in "\n".join(lines[i:i + 2]).upper():
            fence = m.group(1)
            j = i + 1
            while j < len(lines) and not lines[j].startswith(fence):
                j += 1
            notes.append("\n".join(lines[i:j + 1]))
            i = j + 1
            continue
        # also catch a heading-style notes section at the end: "## DRAFTER NOTES" or "DRAFTER NOTES" line
        if re.match(r"^#{1,4}\s*DRAFTER NOTES", lines[i], re.I):
            notes.append("\n".join(lines[i:]))
            break
        out.append(lines[i])
        i += 1
    return "\n".join(out).rstrip() + "\n", notes


def relocate_appendix_i(plan: str) -> str:
    """Appendix I is drafted inside part 10 (after Part VII). Move it to just before Appendix J."""
    m = re.search(r"^## Appendix I\b.*?(?=^# PART |^# APPENDICES|\Z)", plan, re.M | re.S)
    if not m:
        print("appendix I: not found (no move)")
        return plan
    block = m.group(0).rstrip() + "\n\n"
    rest = plan[:m.start()] + plan[m.end():]
    j = re.search(r"^## Appendix J\b", rest, re.M)
    if not j:
        print("appendix I: no Appendix J anchor; appended at end")
        return rest.rstrip() + "\n\n" + block
    print(f"appendix I: moved ({block.count(chr(10))} lines) before Appendix J")
    return rest[:j.start()] + block + rest[j.start():]


# Codename rename (ADR-027) and type-name unification (lead ruling on D7/D10/D11).
DOCKET_KEEP = re.compile(r"FA Docket|FA's Docket|franken_accounting.{0,40}Docket|Docket No|Docket EP|Docket Number"
                         r"|Docket ID|SRC:FED-25|SRC:ST-08|retired|Docket→Gazette|Docket -> Gazette|\"Docket\""
                         r"|FA plan §9|Docket: Evidence|Docket \d|ADR-027", re.I)


def renames(plan: str, verbose: bool = False) -> str:
    out, n_d, kept = [], 0, 0
    for ln in plan.split("\n"):
        if re.search(r"\bDocket\b", ln):
            if DOCKET_KEEP.search(ln):
                kept += 1
                if verbose:
                    print("  KEEP  ", ln[:150])
            else:
                new = re.sub(r"\bDocket\b", "Gazette", ln)
                n_d += new != ln
                if verbose:
                    print("  RENAME", ln[:150])
                ln = new
        out.append(ln)
    plan = "\n".join(out)
    n_r = len(re.findall(r"\bRightsSet\b", plan))
    plan = re.sub(r"\bRightsSet\b", "RightsLabel", plan)
    print(f"renames: Docket→Gazette on {n_d} lines ({kept} lines kept for review); RightsSet→RightsLabel ×{n_r}")
    return plan


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=str(DEFAULT_OUT))
    ap.add_argument("--check-only", action="store_true")
    ap.add_argument("--show-renames", action="store_true")
    a = ap.parse_args()

    files = sorted(p for p in PARTS.glob("[0-9][0-9]_*.md"))
    if not files:
        sys.exit("no parts found")
    bodies, all_notes = [], []
    for f in files:
        body, notes = split_notes(f.read_text())
        bodies.append(body)
        for n in notes:
            all_notes.append(f"## {f.name}\n\n{n}\n")
        print(f"{f.name}: {body.count(chr(10))} lines, {len(notes)} notes block(s)")
    plan = "\n\n".join(b.rstrip() for b in bodies) + "\n"
    plan = relocate_appendix_i(plan)
    plan = renames(plan, verbose=a.show_renames)

    # section checks
    secs = [int(m.group(1)) for m in re.finditer(r"^## (\d+)\. ", plan, re.M)]
    missing = sorted(set(range(1, 73)) - set(secs))
    dups = sorted({s for s in secs if secs.count(s) > 1})
    order_bad = [b for a_, b in zip(secs, secs[1:]) if b < a_]
    apps = re.findall(r"^## Appendix ([A-L])\b", plan, re.M)
    print(f"sections found {len(secs)}; missing {missing}; duplicates {dups}; out-of-order {order_bad[:10]}")
    print(f"appendices {apps}; missing {sorted(set('ABCDEFGHIJKL') - set(apps))}")
    parts = re.findall(r"^# PART [0IVX]+", plan, re.M)
    print(f"parts {parts}")
    print(f"total lines {plan.count(chr(10))}, bytes {len(plan.encode())}")
    if a.check_only:
        return
    pathlib.Path(a.out).write_text(plan)
    (PARTS / "INTEGRATION_NOTES.md").write_text("# Drafter notes collected at assembly\n\n" + "\n".join(all_notes))
    print(f"wrote {a.out} and {PARTS / 'INTEGRATION_NOTES.md'}")


if __name__ == "__main__":
    main()
