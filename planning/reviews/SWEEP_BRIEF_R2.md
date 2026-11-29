# Round-2 cross-part follow-up sweep (part files 01–11): brief

Round 2's per-group integrators have each edited their own parts. Each one also wrote "Cross-part follow-ups" for
files it was not allowed to touch. Your job is to apply every follow-up that targets part files **01–11**,
resolve conflicts between them, and run a global consistency pass. Another agent is at the same time integrating
Parts IX–XI (files 12–15 and `gen_partXI/`). That agent also owns every follow-up into those files.

## Hard rules

- First read the first 100 lines of `/Users/jemanuel/projects/AGENTS.md`.
- **Never delete any file or directory.** Never touch `~/.local/share/coding-agent-search` or `/private/tmp/claude-501`.
  Signal no process you did not start.
- Edit **only** `planning/plan_parts/01_*.md` through `11_partVIII.md`, plus your output file.
  - Do **not** edit `12_partIX.md`, `13_partX.md`, `14_partXI.md`, `15_appendices.md` or `gen_partXI/`.
  - When a follow-up targets those files, list it under "Not mine: 12–15" and leave it.
- Snapshots of 01–11 taken before you start are `planning/plan_parts/.bak_pre_dref/*.post_R2int`.
- Keep every heading. Keep the labels FACT / DESIGN / HYPOTHESIS / TARGET / OPEN / TOY / [U]. Never invent a
  citation. Do not drop features or depth.

## Inputs

The "Cross-part follow-ups" sections of:
- `planning/reviews/R2_III_IV_DISPOSITION.md` (§3), written by Gemini, who integrated R2_cc_1 into 03–07;
- `planning/reviews/R2_0_I_II_VIII_DISPOSITION.md`, written by Codex, who integrated R2_cc_2 into 01, 02 and 11;
- `planning/reviews/R2_G_V_VII_DISPOSITION.md`, written by Claude, who integrated R2_agy_1 and R2_cod_1 into 08–10.
  Also read its subsection "Conflicts with other groups' follow-ups into Parts V–VII".

The source reviews are `planning/reviews/R2_{cc_1,cc_2,agy_1,cod_1}.md`. Consult them only when a follow-up is
ambiguous.

The binding context is `planning/PLAN_SPINE.md`, chiefly §6 and §9. Note that FE-25 was corrected this round to a
flagship range of 1.30–3.26. The lead log is `planning/plan_parts/LEAD_INTEGRATION_LOG.md`.

## Lead rulings (binding for this sweep)

1. **§41.5 `observe` verbs (R2-cc_2-09/-14 vs agy-02).**
   - Keep `state_query` and `claim_list`.
   - Express the three views of cc_2's `status` as `claim_list --quarantined`, `state_query --kind material_gaps`
     and `capabilities --coverage`.
   - The cap stays at 7 tools.
   - Apply the rest of cc_2's intent: `as_of` and the per-verb coverage disclosure.
2. **§43.2 (R2-cc_2-11).** Re-anchor to «| simulate | `plan_solve`, `whatif --estimate-only`,». The
   `SelectionRecord` text applies unchanged.
3. **§35.9 (R2-cc_2-02/-19).** Wrap the "BET-10 (§3), standing-orders study" pointer around the new frozen-m paired
   row from cod-11.
4. **LQ-R2G-2.** Shadow-replay salts are a separate diagnostic stream and do not count toward G-WAR-04.
5. **LQ-R2G-3.** F7r stays Internal under FE-09. The own-survey distinction is recorded for OPEN-OWN-04 / DR-08. Those
   records live in files 12–15, so they are not yours.
6. Follow-ups written by Gemini (III–IV) and Codex (0/I/II/VIII) into 08–10 were quoted against **pre-R2** text,
   and 08–10 have since changed substantially. Match each one by meaning against the current text. If the current
   text already does what it asks, mark it "already done". If a follow-up would reverse a round-2 change recorded in
   `R2_G_V_VII_DISPOSITION.md`, apply its intent in a way that keeps that change, and note how you did it.
7. The same rule applies to follow-ups from 08–10 into 01–07 and 11. Those parts changed in round 2 too.

## Procedure

1. Build one worklist grouped by target file, with an id for each item (e.g. `III_IV:FU-3`, `0_VIII:§66 #2`,
   `V_VII:FU-12`). Note every conflict where two items change the same line or the same ID differently.
2. Resolve conflicts with this order of precedence:
   - the spine;
   - §60.9 for refusal codes;
   - §66 for gate IDs;
   - the round-2 change of the part's own integrator;
   - consistency with the most parts.

   Where it is still unclear, write a "lead question" and pick a fail-closed default.
3. Apply the items file by file. Give each item one verdict: applied, already done, rejected (with a reason), lead
   question, or not mine: 12–15.
4. Run a global consistency pass over 01–11, covering both round-1 and round-2 items. Grep for each of these:
   - refusal codes used with a meaning that differs from §60.9 (read `12_partIX.md` §60.9; do not edit it);
   - gate IDs absent from §66 and not listed as aliases;
   - "Docket" outside the forms kept by `assemble.py` `DOCKET_KEEP`;
   - `RightsSet`;
   - bare `G-SP-03`;
   - `7ccdef62` as the live pin;
   - Clarabel as a production default;
   - FE-25's old 1.33–3.22;
   - `RightsLabel` defined anywhere except §28.10;
   - any verb used in Part V or Part VII that §41's tool table no longer lists;
   - new IDs this round (`UA-FORL-28..30`, `PK-10`, `G-DATA-CADENCE-01`, `F7r`, the new §44.3 authority types) that
     are used inconsistently.

   Fix what falls in 01–11. List each fix. Anything that needs an edit to 12–15 goes under "Not mine: 12–15".
5. Run `cd planning/plan_parts && python3 assemble.py --check-only`. It must report 72 sections with none missing,
   duplicated or out of order, and appendices A–L.

## Output

Write `planning/reviews/R2_SWEEP_01_11.md`. It must contain:
- the worklist with a verdict for each item;
- the conflicts and their resolutions;
- the fixes from the global pass;
- "Not mine: 12–15", with an exact anchor and the replacement text for each item;
- lead questions;
- the assemble output.

Then reply in at most 150 words.
