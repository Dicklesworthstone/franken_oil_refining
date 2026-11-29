# Round-3 mini-sweep (part files 01–11): brief

The round-3 group integrations have each edited their own files and written cross-part follow-ups for files they
could not touch. Your job is to apply every follow-up that targets part files **01–11** and does not yet have an
owner. Then reconcile §8.6 with §15.8 and run a consistency pass. You start only after G-A2 (Gemini, 03–07) and G-D
(Codex, 12–15 + gen) are finished. No other agent is editing parts while you work.

## Hard rules

- First read the first 100 lines of `/Users/jemanuel/projects/AGENTS.md`.
- **Never delete any file or directory.** Never touch `~/.local/share/coding-agent-search` or `/private/tmp/claude-501`.
  Signal no process you did not start.
- Edit **only** `planning/plan_parts/01_*.md` … `11_partVIII.md`, plus your output file. Do not edit 12–15 or
  `gen_partXI/`. If a fix is needed there, list it under "Not mine: 12–15", with an exact anchor and the
  replacement text.
- Snapshots taken before you start are `planning/plan_parts/.bak_pre_dref/*.pre_R3sweep`.
- Keep every heading. Keep the labels FACT / DESIGN / HYPOTHESIS / TARGET / OPEN / TOY / [U]. Never invent a
  citation. Do not drop features or depth.

## Worklist sources: follow-ups into 01–11 that no group has applied

| Source disposition | Its follow-ups into | Why they are yours |
|---|---|---|
| `R3_III_IV_DISPOSITION.md` (Codex review, integrated into 03–07) | 08, 09, 10 | G-B was not given them |
| `R3_G_C_DISPOSITION.md` (01, 02, 11) | 03–07 and 08–10 | G-C finished after G-A2 and G-B started |
| `R3_G_B_DISPOSITION.md` (08–10) | 01, 02, 11 | G-C was not given them. G-A2 handled B's items into 03–07. Check that it did, and mark any it missed |
| `R3_G_A2_DISPOSITION.md` (03–07, second pass) | 01, 02, 08–11 | — |
| `R3_G_D_DISPOSITION.md` (12–15 + gen) | "Not mine: 01–11" | — |

Many anchors were quoted before other edits landed, so match them by meaning. If a follow-up is already satisfied,
mark it "already done". If it would reverse a round-3 change recorded in the target group's disposition, apply its
intent in a way that keeps that change, and note how.

## Lead rulings

- **§8.6 ↔ §15.8 (LQ-G-C-4).** Part II §8.6 quotes §15.8's worked-card P\* values and derives the spot-pricing flip from
  them. Read the final §15.8 card (after G-A2) and make §8.6 agree with it exactly. Recompute the flip, the $ gap and
  the δ multiple with python3.
- **New refusal numbers, subcases and gate ids minted by G-D** (see `R3_G_D_DISPOSITION.md`). Wherever 01–11 name a new
  code, subcase or gate only by function, or with a placeholder, replace that with G-D's id.
- **INTEGRATOR_BRIEF_R3 rulings 1–17 stand.**

## Consistency pass over 01–11

Grep for each of the following, then fix what falls in 01–11 and list every fix:

- refusal codes used with a meaning that differs from §60.9;
- gate ids absent from §66 and not aliases (`check_gates.py` lists the register);
- the new round-3 ids used inconsistently: the entrant verb group, `exposure_pnl` (37.4), the internal-movement event,
  the company crude desk, the `plan_solve` company scope, the regime-stratified decision row, the G-GYM ids;
- spot-priced P\* presented as the default (ruling 1: §29.1 netback; spot is a sensitivity);
- a decision class declared by the agent (ruling 6: the classifier assigns it);
- an approver that sees sealed truth (ruling 5);
- the old items:
  - "Docket" outside `DOCKET_KEEP`;
  - `RightsSet`;
  - bare `G-SP-03` / `G-M4-CALIB`;
  - Clarabel as a production default;
  - FE-25 1.33–3.22;
  - 702 `same_tick_conflict` with exit 2 (it is 6).

## Finish

1. Run, in `planning/plan_parts`:
   - `python3 assemble.py --check-only`: 72 sections, appendices A–L;
   - `python3 check_beads.py`;
   - `python3 check_gates.py`.

   All must pass. Report any `check_gates` failure that only 12–15 can fix under "Not mine: 12–15".
2. Write `planning/reviews/R3_SWEEP_01_11.md` containing:
   - the worklist with a verdict per item;
   - the conflicts and how each was resolved;
   - the §8.6 recomputation;
   - the consistency-pass fixes;
   - "Not mine: 12–15";
   - lead questions;
   - the check outputs.
3. Reply in at most 150 words.
