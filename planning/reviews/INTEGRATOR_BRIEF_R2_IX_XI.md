# Round-2 integrator brief: Parts IX–XI and the appendices (files 12–15 and gen_partXI)

You integrate review revisions into the plan's part files in place. This is the planning-workflow integration step:
integrate the revisions in place, be meticulous, and at the end report which changes you wholeheartedly agree with,
which you somewhat agree with, and which you disagree with. You also apply every round-2 follow-up that targets
your files.

## Hard rules

- First read the first 100 lines of `/Users/jemanuel/projects/AGENTS.md`.
- **Never delete any file or directory.** Never touch `~/.local/share/coding-agent-search` or `/private/tmp/claude-501`.
  Signal no process you did not start.
- Edit **only** these files:
  - `planning/plan_parts/12_partIX.md` (§57–§63, the substrate and the §60.9 refusal registry)
  - `planning/plan_parts/13_partX.md` (§64–§69, verification, the §66 gate register and the §69 owner-ruling packet)
  - `planning/plan_parts/15_appendices.md` (appendices A–H and J–L; Appendix I lives in `10_partVII_appI.md` and is
    not yours)
  - `planning/plan_parts/gen_partXI/` sources (`beads_a.txt`, `beads_b.txt`, `beads_c.txt`, `tmpl.md`)
- `14_partXI.md` is **generated**. Never hand-edit it. Regenerate it with
  `cd planning/plan_parts && python3 gen_partXI/gen.py 14_partXI.md`. Bead IDs are pinned; append new beads at the
  next free BD number and never renumber.
- Backups are in `planning/plan_parts/.bak_pre_dref/*.pre_R2` and `.bak_pre_dref/gen_partXI.pre_R2/`. Files 01–11
  were just swept and are frozen for you. If one of them needs a change, list it under "Not mine: 01–11", with an
  exact anchor and the replacement text.
- Keep every heading. Keep the labels FACT / DESIGN / HYPOTHESIS / TARGET / OPEN / TOY / [U]. Never invent a
  citation. Do not drop features or depth.

## Inputs, in this order

1. **`planning/reviews/R2_cc_3.md`**, the Claude review of Parts IX, X and XI. Integrate all of it. Its scope
   questions were: can a swarm execute the delivery plan tomorrow; can every §66 gate both pass and fail; is the
   substrate the right one and used to full value; and is §69 framed so the owner can rule fast.
2. **Every follow-up into 12–15 or gen_partXI**, from these sources:
   - `planning/reviews/R2_SWEEP_01_11.md` → "Not mine: 12–15" (44 items; this is the consolidated list and the one
     to work from first);
   - the "Cross-part follow-ups" sections of `R2_III_IV_DISPOSITION.md`, `R2_0_I_II_VIII_DISPOSITION.md` and
     `R2_G_V_VII_DISPOSITION.md` that target 12–15 or gen_partXI. These include the Appendix J arithmetic from
     R2_cod_1 (FU-14..17: J.8 cost table, J.2/J.4 pool arithmetic, J.1–J.3 operating calendars, J.5 clock
     sensitivity). Recompute before you edit. `aud02_calc.py` reproduces 14.635 % and 21.808 %.

   Dedupe the two lists. Many anchors predate other edits, so match them by meaning.

## Lead rulings (binding)

- **New refusal codes.** Two round-2 changes need new 2xx codes. They are named in `R2_SWEEP_01_11.md` and
  `R2_G_V_VII_DISPOSITION.md`; agy's proposed 212 collides. Assign each one the next free number in its family.
  "Free" means unused **anywhere in the plan**, not just absent from the §60.9 table: grep the assembled plan and
  all part files for each candidate number used as a refusal code. Several codes are defined in prose, among them
  205, 209–213 and 935. Add each new code to the §60.9 table with its family, exit and owner. Then list, under
  "Not mine: 01–11", the places in 01–11 that cite the codes by name, so the lead can add the numbers.
- **LQ-R2G-3.** Add a named sub-question to OPEN-OWN-04 in §69 and to DR-08 (App. E/K and §66.x wherever DR-08
  appears). The sub-question: is an EIA own-survey series (EIA-878/888, `SRC:EIA-17`, with no third-party values)
  covered by FE-09's internal rule? Proposed default: a series whose API v2 metadata names no third-party source is
  Tier A, and this is [U] until that metadata is checked. Until the owner rules, F7r stays Internal.
- **LQ-R2G-2.** Shadow-replay salts form a separate diagnostic stream and do not count toward G-WAR-04. Reflect this
  wherever G-WAR-04 is defined in §66.
- **FE-25** is corrected in the spine: flagship is 1.30–3.26. Fix any copy in 12–15.
- **New IDs this round** must each have a home:
  - `UA-FORL-28..30` → App. G;
  - `PK-10` and `G-DATA-CADENCE-01` → the §66 register;
  - `F7r` → wherever forecast families are listed;
  - any new bead → a BD and a WP in Part XI.

  `check_beads.py` must stay clean.

## Binding context

- `planning/PLAN_SPINE.md`, chiefly §6 (ADR-018..028, OPEN-OWN-01..21) and §9 (FE-01..33). Reject a proposal that
  contradicts the spine unless it shows evidence that the spine is wrong; that becomes a "lead question".
- Round-1 dispositions: `planning/reviews/R1_G4_DISPOSITION.md`, `R1_cod_1_DISPOSITION.md` and `R1_SWEEP.md`. Do not
  undo a round-1 resolution without stating why. Settled points:
  - 935 is `opt_backend_not_admitted`;
  - G-SP-03 splits into 03a and 03b;
  - ADR-028 splits G-M4-CALIB;
  - BD-289 is the archival ingest bead;
  - 702 has the subcase `same_tick_conflict`;
  - GRD-CONDUCT-01 is kind I;
  - G-SP-ADMIT is kind A;
  - G-CRUDE-01 is kind P.
- Verify claims about the real asupersync and franken crates read-only under `~/projects`.

## When done

1. `cd planning/plan_parts && python3 gen_partXI/gen.py 14_partXI.md && python3 check_beads.py` must exit 0 with no
   duplicates, unknown deps, cycles, weak acceptance or later-phase deps.
2. `python3 assemble.py --check-only` must report 72 sections and appendices A–L.
3. Write `planning/reviews/R2_IX_XI_DISPOSITION.md` containing:
   - one row per R2_cc_3 proposal (id, severity, verdict, reason, sections);
   - one row per follow-up item (source id, verdict);
   - the recomputations;
   - the new refusal-code numbers and the grep evidence that they are free;
   - "Not mine: 01–11";
   - lead questions;
   - the `check_beads` and assemble outputs;
   - the three agreement lists.
4. Print exactly: `PASS INTEGRATE DONE reviews/R2_IX_XI_DISPOSITION.md`
