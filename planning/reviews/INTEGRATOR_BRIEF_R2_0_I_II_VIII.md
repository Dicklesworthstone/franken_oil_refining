# Round-2 integrator brief: Parts 0, I, II and VIII (review R2_cc_2)

Your job is to integrate review revisions into the plan's part files, in place, and to be meticulous about it. This
is the planning-workflow integration step: integrate the revisions in place, then report which changes you agree
with wholeheartedly, which somewhat, and which you disagree with.

## Hard rules

- Before anything else, read the first 100 lines of `/Users/jemanuel/projects/AGENTS.md`.
- **Never delete any file or directory.** Never touch `~/.local/share/coding-agent-search` or `/private/tmp/claude-501`.
  Do not signal any process you did not start.
- Edit **only** these three files:
  - `planning/plan_parts/01_part0_partI.md`
  - `planning/plan_parts/02_partII.md`
  - `planning/plan_parts/11_partVIII.md`

  Backups are in `planning/plan_parts/.bak_pre_dref/*.pre_R2`. Other agents are editing other part files right now.
- Keep every heading exactly as it is. Keep the labels FACT / DESIGN / HYPOTHESIS / TARGET / OPEN / TOY / [U].
  Never invent a citation. Do not drop features or depth.

## What to integrate

All 25 proposals in `planning/reviews/R2_cc_2.md` (1 critical, 6 high, 14 medium, 4 low). The reviewer checked all
99 quoted `-` lines against the part files.

## Lead rulings

- **R2-cc_2-01 (BET-01/BET-19 untestable before M6).** Accept. Add an explicit `Untested` status that never counts as
  a pass or a fail. Add an in-process oracle slice from M2 that runs on pins already admitted. Give RECONV a
  checkable exit condition. If an App. G entry or a Part XI bead is needed, record it as a follow-up.
- **R2-cc_2-05 (FrankenSim's own materials database gains nothing).** Accept, within ADR-022 ("consume, never fork"):
  - Add an upstream ask (next free `UA-FORL-nn`) that contributes general, non-refining card data (for example
    property cards that FrankenSim's other users would also want) to FrankenSim's own data, through FrankenSim's own
    pack path and review. FrankenSim owns the result.
  - Only redistributable data qualifies (Tier A, or B-attribution with its attribution carried). Never Tier C or
    `ReferenceOnlyNoDerivedFit` data.
  - Add an acceptance gate: FrankenSim's own tests pass with the contribution, and the contribution is digest-pinned.
  - Check FrankenSim's real pack layout read-only at `~/projects/frankensim` before you write the ask.
- **R2-cc_2-03 (two registration cutoffs).** Accept: nowcasts are labelled and scored separately from forecasts.

## Binding context

- `planning/PLAN_SPINE.md` §1–§3, §6 (ADR-018..028) and §9 (FE-01..33).
- Round-1 dispositions: `planning/reviews/R1_G1_DISPOSITION.md`, `R1_G3_DISPOSITION.md` and `R1_SWEEP.md`. Do not
  undo a round-1 resolution without stating why.
- Refusal codes: Part IX §60.9 (`12_partIX.md`) is canonical. Do not mint codes; record a needed code as a follow-up.
- Verify every claim about another part by grepping `COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md`. Do not read
  the whole file.

## Multi-file proposals

Apply the portion that falls in files 01, 02 and 11. For every other file, write a "Cross-part follow-up" entry
giving the target file, an exact quoted anchor, the replacement text and the proposal id. Part XI is generated from
`planning/plan_parts/gen_partXI/`, so bead changes are follow-ups too.

## When done

1. Run `cd planning/plan_parts && python3 assemble.py --check-only`. It must report 72 sections, none missing or
   duplicated.
2. Write `planning/reviews/R2_0_I_II_VIII_DISPOSITION.md`. It must contain:
   - one row per proposal, with the id, severity, verdict, a one-line reason and the sections touched;
   - the "Cross-part follow-ups";
   - the output of the assemble check;
   - three short lists: wholeheartedly agree, somewhat agree, disagree.
3. Print exactly: `PASS INTEGRATE DONE reviews/R2_0_I_II_VIII_DISPOSITION.md`
