# Round-4 closing sweep (all part files): brief

All three round-4 group integrations have finished:
- R4-G1 (01, 02, 11 + the §0.8 ADR register);
- R4-G2 (03–10);
- R4-G3 (12, 13, 15 + `gen_partXI/`, regenerated 14).

Each wrote cross-part follow-ups for files it could not touch. You are the only agent editing the plan now. Your job:

1. Apply every follow-up that is still open.
2. Apply lead rulings 8–9.
3. Run one consistency pass.

## Hard rules

- First read the first 100 lines of `/Users/jemanuel/projects/AGENTS.md`.
- **Never delete any file or directory.** Never touch `~/.local/share/coding-agent-search` or `/private/tmp/claude-501`.
  Signal no process you did not start.
- You may edit `planning/plan_parts/01_*.md` … `15_appendices.md` and `planning/plan_parts/gen_partXI/` (data files;
  `gen.py` only if a follow-up requires it).
  - If you touch `gen_partXI/`, regenerate with `python3 gen_partXI/gen.py 14_partXI.md`.
  - Never hand-edit `14_partXI.md`.
  - Never edit `planning/PLAN_SPINE.md`; list spine issues as lead questions.
- Snapshots taken before you start: `planning/plan_parts/.bak_pre_dref/*.pre_R4sweep` and
  `.bak_pre_dref/gen_partXI.pre_R4sweep/`.
- Keep every heading and every label (FACT / DESIGN / HYPOTHESIS / TARGET / OPEN / TOY / [U]). Never invent a
  citation. Do not drop features or depth.
- Mint no new refusal code or gate id.

## Worklist sources

| Source | Section |
|---|---|
| `R4_G1_DISPOSITION.md` | its cross-part follow-ups, including the "R1 §n" pointers to re-point at §0.8 |
| `R4_G2_DISPOSITION.md` | §3 FU-G2-01..09. Many are marked "also in R4-G3 scope": check whether G3 already applied them, and mark those "already done" |
| `R4_G3_DISPOSITION.md` | "Cross-part follow-ups" table. Rows marked "Verified" need only a spot check |

Many anchors were quoted before the other groups' edits landed, so match them by meaning. If a follow-up would
reverse a round-4 change recorded in the target group's disposition, apply its intent in a way that keeps that
change, and note how.

## Lead rulings to apply (`INTEGRATOR_BRIEF_R4.md` rulings 8–9; rulings 1–7 stand)

- **Ruling 8, the simulation-skip guard.** It is two named subcases of 405, the feasibility-witness refusal:
  - `simulate_skipped_with_effect`: `Skipped(NoExecutionEffect)` on a card that has an execution-effect alternative;
  - `loss_matrix_unsimulated`: `Ran`, but with no simulate-stage record behind the `LossMatrix`.

  Where to apply it:
  - In 12 §60.9's 401–408 row, change "405 … includes an execution effect for which simulation was skipped (§43.4)"
    to name both subcases.
  - In 09 §43.1, §43.3 and §43.4, use the subcase names. Keep the functional guard name.
  - Do **not** describe it as `G-HELM-7`. That id is mining's scenario-set guard, adopted unchanged (§66.7); keep
    G-HELM-7's own row as it is.
  - Keep "Exercised by BD-196" if the bead covers it. If BD-196's row lacks the two subcases, add them in
    `gen_partXI/`.
- **Ruling 9, `KnowledgeState` home.**
  - `KnowledgeState` moves to K0 `forl-claim`, beside `ClaimState` and the stamps. `ChannelValue` stays in K1
    `forl-gym-contract`.
  - `NoAuthorityFlags`, a plain data struct, moves to S0 `forl-types`. `forl-warrant::check()` enforces it.
  - Update the §60.3 crate rows (forl-claim, forl-types, forl-gym-contract, forl-warrant) and §24.4–§24.5's comments.
  - Update every "KnowledgeState is …'s" home statement, including §29.7's `Obligation` note.
  - No new crate edge: `forl-contract` already depends on `claim` and `types`. Confirm that by reading its row.

- **Ruling 13 (calibration unit).** Rewrite 02 §10's "the declared independent unit must be finer than the quarter,
  with its cluster correction, or the claim stays open" and 13 §66.6's G-M4-CALIB-CLAIM row to the fixed unit:
  - the unit is the resolved forecast interval per (family, version, lead class), clustered by calendar quarter;
  - the interval is cluster-robust and sequential: a cluster bootstrap over quarters, or n_eff by design effect with
    ρ̂ at its dev-lane upper 90% bound, frozen before coverage is observed;
  - 24 quarters remain the minimum span;
  - pass only when the interval is wholly inside [0.72, 0.88], else open;
  - print the hits, n, n_eff and quarters.

  Keep G1's verified figures (69.7 / 20.8 / 42.8%; 105; ≈ 350). Update BD-287's acceptance in `gen_partXI/` to match.
- **Rulings 10–12, 14 and 15** are already applied, in the spine and in §0.8. Align any 01–15 text that contradicts
  them: BET-19's falsifier wording, the ledger-up scope, and the a99a6eccb5 pin.

## Consistency pass over 01–15

Grep each item below, fix what you find, and list every fix:

- A scored-at-M4 CapitalAllocator, or an "unscored" M4 seat, contradicting FE-26 as now written. The correct reading
  is M4 dev-lane scored with `gate_eligible=false`, and M5 battery-scored.
- A BET-14b class list without DC-WO and DC-DQ's CMMS requests. A G-WAR-05 failure that "falsifies BET-14a".
- `site: SiteId` in a seat type. `pinned libm`. `gap_to_edge_q05`. `KnowledgeState` homed in `forl-observe`.
  `forl-plannermodel` depending on `forl-observe`.
- "R1 §n" or "see R1" standing *in place of* an ADR's content. Re-point it to §0.8. Provenance citations next to
  full local content may stay.
- §0.8's ADR statuses against `PLAN_SPINE.md` §6 and §9: ADRs amended by FE-nn, split, or under `lead_default`.
  Report mismatches as lead questions; do not edit the spine.
- The round-3 items still hold: "Docket" outside `DOCKET_KEEP`; `RightsSet`; Clarabel as a production default;
  FE-25 written as 1.33–3.22; 702 with exit 2; spot P\* as the default rather than (29.1) netback (§29.3).

## Finish

1. In `planning/plan_parts` run:
   - `python3 assemble.py --check-only`: 72 sections, appendices A–L;
   - `python3 check_beads.py`;
   - `python3 check_gates.py`.

   All must exit 0, with the gate-naming warning still at 0.
2. Write `planning/reviews/R4_SWEEP.md` containing:
   - the worklist with a verdict per item (applied / already done / adapted / rejected, with reason);
   - the ruling 8–9 edits;
   - the consistency-pass fixes;
   - lead questions;
   - check outputs;
   - changed-line counts per file against `*.pre_R4sweep`.
3. Reply in at most 150 words.
