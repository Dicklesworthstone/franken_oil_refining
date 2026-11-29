# Round-2 integrator brief: Parts III–IV (review R2_cc_1)

You integrate review revisions into the plan's part files, in place. Be meticulous. This is the planning-workflow
integration step: "integrate these revisions to the markdown plan in-place … at the end, tell me which changes you
wholeheartedly agree with, which you somewhat agree with, and which you disagree with."

## Hard rules

- Read the first 100 lines of `/Users/jemanuel/projects/AGENTS.md` first.
- **Never delete any file or directory.** Never touch `~/.local/share/coding-agent-search` or `/private/tmp/claude-501`.
  Signal no process you did not start.
- Edit **only** these files under `planning/plan_parts/`:
  - `03_partIII_a.md` (§13–§15)
  - `04_partIII_b.md` (§16–§19)
  - `05_partIII_c.md` (§20–§23)
  - `06_partIII_d.md` (§24–§27)
  - `07_partIV.md` (§28–§33)
- Backups are in `planning/plan_parts/.bak_pre_dref/*.pre_R2`. Another agent is editing Parts V–VII right now; do not
  touch other files.
- Keep every heading exactly as it is (`# PART …`, `## <n>. <title>`). Keep the labels FACT / DESIGN / HYPOTHESIS /
  TARGET / OPEN / TOY / [U].
- Never invent a citation. Do not drop features or depth.

## What to integrate

All 23 proposals in `planning/reviews/R2_cc_1.md`: 0 critical, 11 high, 10 medium, 2 low. The reviewer
script-checked every `-` line against the part files, so quotes should match exactly.

**Recompute every disputed number yourself before you change it.** These include:
- the D6 RIN value per barrel of E10;
- the crude-valuation range width;
- processing gain (6% vs 5%);
- the hydrotreater ageing band;
- the tank fill-order compatibility claim;
- the binding compute budget.

Use these sources: the deep-research reports in the project root (`deep-research-*.md`), the plan's cited claims
(`MOR_CLAIMS.jsonl` C-ids) and standard refining knowledge. Apply what is right. Where a correction cannot be
verified, mark it [U] or turn it into an OPEN item with a fail-closed default.

## Binding context

- `planning/PLAN_SPINE.md` §3, §6 (ADR-018..028) and §9 (FE-01..33). Reject a proposal that contradicts the spine
  unless it shows with evidence that the spine is wrong; that is a "lead question".
- Round 1 already integrated these parts. See `planning/reviews/R1_agy_1_DISPOSITION_III_IV.md` and `R1_SWEEP.md`.
  Do not undo a round-1 resolution without stating why. In particular:
  - the RFS additive cost was recomputed to $18.8/bbl;
  - E10 RVP is 7.49 psi;
  - RVO gross is $311–942M (C076);
  - same-tick conflicts resolve in role order;
  - `RightsLabel` is defined only in §28.10.
- Refusal codes: Part IX §60.9 (`12_partIX.md`) is canonical. Do not mint codes. If one is needed, record it as a
  follow-up.
- Verify every claim about another part by grepping `COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md`. Do not read it
  whole.

## Multi-file proposals

Apply the portion in files 03–07. For every other file, write a "Cross-part follow-up" entry with:
- the target file;
- an exact quoted anchor;
- the replacement text;
- the proposal id.

## When done

1. Run `cd planning/plan_parts && python3 assemble.py --check-only`. It must report 72 sections, none missing or
   duplicated.
2. Write `planning/reviews/R2_III_IV_DISPOSITION.md` containing:
   - one row per proposal: id, severity, verdict (applied / partially applied / rejected / lead question / other part
     only), a one-line reason, and the sections touched;
   - the recomputations, with numbers;
   - the "Cross-part follow-ups";
   - the assemble output;
   - three short lists: wholeheartedly agree, somewhat agree, disagree.
3. Print exactly: `PASS INTEGRATE DONE reviews/R2_III_IV_DISPOSITION.md`
