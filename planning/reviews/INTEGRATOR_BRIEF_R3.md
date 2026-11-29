# Round-3 integrator brief (all groups)

You integrate review revisions into the plan's part files in place. Be meticulous. This is the planning-workflow
integration step: "integrate these revisions to the markdown plan in-place … at the end, tell me which changes you
wholeheartedly agree with, which you somewhat agree with, and which you disagree with."

## Hard rules

- First read the first 100 lines of `/Users/jemanuel/projects/AGENTS.md`.
- **Never delete any file or directory.** Never touch `~/.local/share/coding-agent-search` or `/private/tmp/claude-501`.
  Signal no process you did not start.
- Edit **only** the files of your group (table below). Other groups are editing other files at the same time.
- Keep every heading (`# PART`, `## n.`, `### n.m`). Keep the labels FACT / DESIGN / HYPOTHESIS / TARGET / OPEN / TOY /
  [U]. Never invent a citation. Do not drop features or depth. Where you dedupe, keep one home and leave a
  cross-reference.
- Backups: `planning/plan_parts/.bak_pre_dref/*.pre_R3` (03–07 also have `*.post_R3cod`, taken after the Codex pass).

## Groups

| Group | Files (edit only these) | Integrator | Disposition file |
|---|---|---|---|
| G-B | `08_partV.md`, `09_partVI.md`, `10_partVII_appI.md` | Codex | `R3_G_B_DISPOSITION.md` |
| G-C | `01_part0_partI.md`, `02_partII.md`, `11_partVIII.md` | Claude | `R3_G_C_DISPOSITION.md` |
| G-A2 | `03_partIII_a.md` … `07_partIV.md` (second pass; R3_cod_1 is already integrated, see `R3_III_IV_DISPOSITION.md`) | Gemini | `R3_G_A2_DISPOSITION.md` |
| G-D | `12_partIX.md`, `13_partX.md`, `15_appendices.md`, `gen_partXI/` sources (then regenerate `14_partXI.md`) | runs **last**, after the others | `R3_G_D_DISPOSITION.md` |

## What to integrate

Every proposal, or the part of one, that targets your files, from these reviews:

- `planning/reviews/R3_agy_1.md`: Gemini, whole plan, 30 proposals.
- `planning/reviews/R3_cc_A.md`: scenario traces NS-01/02/03/10, 16 proposals.
- `planning/reviews/R3_cc_B.md`: scenario traces NS-06/07/09/11, 17 proposals.
- `planning/reviews/R3_cc_C.md`: scenario traces NS-04/05/08/12, 20 proposals.

G-D additionally integrates:

- `planning/reviews/R3_LEAD_CHECKS.md` (checker findings, with rulings);
- every "Cross-part follow-up" written by G-A2, G-B, G-C and by `R3_III_IV_DISPOSITION.md` into 12–15 or gen.

For each multi-file proposal, apply the portion in your files. For every other file, write a "Cross-part follow-up"
with the target file, an exact quoted anchor, the replacement text and the proposal id. G-D lists the follow-ups it
cannot apply (those into 01–11) under "Not mine: 01–11".

Most anchors were quoted before round-3 edits landed, so match them by meaning.

## Lead rulings (binding)

1. **R3-cc_A-01: netbacks, not spot.**
   - The CVC (§15) and the Slate LP (§24) value products at the **§29.1 netback**: RVO cost, own-terminal D6
     capture, LCFS/CFR and the non-RFS program costs, exactly as §29.1 defines them.
   - Spot product value is kept as a sensitivity column. No second netback formula: §29.1 is the single home.
   - The worked card in §15 is recomputed so that it shows the ranking flip.
2. **R3-cc_A-02 / -06: gates.** P* correctness and the first powered lever each get a §66 gate with a producer bead,
   G-D files them. Suggested P* test: the CVC's P* against a brute-force re-solve on true parameters, with range
   coverage.
3. **R3-cc_A-03: internal movements reach the books.**
   - Internal movements (unit charges, rundowns, tank-to-tank) journal to the books through a typed internal-movement
     event.
   - Valuation is at standard cost or transfer price, per §31.
   - No custody ticket or human act is needed for internal moves. Custody transfers keep the human act.
4. **R3-cc_B-01: capital seasons score.**
   - A capital decision's skill is its paired difference averaged over sealed regime draws: regimes form a declared
     stratified nuisance with a stated δ and σ (TOY until calibrated), not an excluded pool.
   - DC-CAPEX verbs are enabled in capital seasons and stay at A1 (human approval per FE-26).
   - The power arithmetic must be shown.
5. **R3-cc_B-02: approver information limits.** A gym approver principal sees only what a real approver would see:
   the agent's evidence pack and public lane, never sealed truth. Approval latency and approver error are modelled
   (the §44 approver gate stays ≥ 300 trials, ≤ 21 errors).
6. **R3-cc_B-03: the classifier assigns the decision class.**
   - Warrant's classifier assigns the class from the effect content (equipment criticality, safety-critical-element
     flags, MOC triggers), not from the agent's declaration.
   - A mismatch with the declared class refuses, with an existing code if one fits; otherwise G-D mints it in §60.9.
   - A safety-critical deferral can never ride a DC-WO move.
7. **R3-cc_C-01: the entrant surface.**
   - The Researcher/Entrant principal gets its own verb group: register a study, enter a battery, commit
     confirmation, show scores. It is a separate tool set **outside** the seats' 7-tool caps, since an entrant is
     not a seat.
   - `FixKind::RegisterStudy` and the 705/713 fixes name those verbs.
8. **R3-cc_C-02: exposure P&L.** Define `exposure_pnl` as an explicit mark-to-market formula (37.4).
   - Inventory price moves at constant physical position are exposure, not skill.
   - The board ranks the skill component.
   - FOIL-7 is checked against the new formula.
9. **R3-cc_C-05: company crude desk.** Give a company-scope seat (or the existing company role, if one fits) ownership
   of cross-site crude allocation. Add a company scope to `plan_solve`, matching what the reference cast already
   does.
10. **R3-agy_1-01 / -04: layering.**
    - Resolve each upward dependency by moving the trait or type to the lowest layer that both sides may use under
      §60.2 (`forl-types` or a K-layer crate), so that no crate depends on a higher layer. G-D owns §60.2/§60.3.
      Groups B and C write the move as a follow-up if it touches their text.
    - GRD-CONDUCT-01's phase becomes M2-PILOT (R3_LEAD_CHECKS). Its kind stays I.
11. **No codes are minted outside G-D.** G-D assigns new refusal numbers after a plan-wide grep, as in R2, and adds new
    gates to §66 with producer beads.
12. **The rulings of rounds 1 and 2 stand unless a proposal shows they are wrong.** In particular:
    - 702 `same_tick_conflict` exits 6;
    - 214/215/719/927;
    - FE-25 is 1.30–3.26;
    - F7r is Internal;
    - shadow-replay salts are diagnostic only;
    - OPEN-OWN-17 is fail-closed (no production QP/SOCP; equality WLS; 935).

## Binding context

- `planning/PLAN_SPINE.md` §3, §6 and §9.
- Prior dispositions: `planning/reviews/R2_*_DISPOSITION.md`, `R2_SWEEP_01_11.md` and `R3_III_IV_DISPOSITION.md`.
- Verify each claim about another part by grepping `COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md`. Do not read it
  whole. Recompute every number you change (python3).

## When done

1. Run `cd planning/plan_parts && python3 assemble.py --check-only`. It must report 72 sections, nothing missing or
   duplicated, and appendices A–L.
2. G-D only:
   - `python3 gen_partXI/gen.py 14_partXI.md`;
   - `python3 check_beads.py`;
   - `python3 check_gates.py`.

   All must exit 0.
3. Write your disposition file in `planning/reviews/`. It contains:
   - one row per proposal touched (id, severity, verdict, reason, sections);
   - recomputations;
   - cross-part follow-ups;
   - lead questions;
   - assemble output (and the check outputs, for G-D);
   - the three agreement lists.
4. Print exactly: `PASS INTEGRATE DONE reviews/<your disposition file>`.

## Lead rulings added during round 3 (binding for G-D and the final mini-sweep)

13. **G-GYM-11 collision.** G-C and G-B report that R3-agy_1-07 (the VOI baseline gate) and R3-cc_A-06 (the
    first-powered-lever gate) both mint `G-GYM-11`. G-D gives them distinct ids. The VOI baseline gets the first
    free G-GYM id; the first-powered-lever gate gets the next one. Check both against a plan-wide grep. Both gates
    need producer beads, and `check_gates.py` must pass.
14. **Regime pools, two rows (§37.8).** Confirmed:
    - The realized regime path is excluded from skill.
    - The regime-stratified decision, averaged over sealed draws (ruling 4), is skill.
15. **BET-20.** The spine now says the narrowed claim is a registered mixed cast scored as a whole-company cast on a
    fresh block, never a single-seat board. Any §66 or Part XI wording for BET-20's falsifier must agree with it.
16. **New refusal subcases.** These are subcases, not new numbers. G-D mirrors each one in §60.9:
    - 212 `assay_missing` (G-C);
    - the subcases R3_III_IV asks for on 201, 211 and 403.
17. **§8.6 ↔ §15.8.** Part II §8.6 quotes §15.8's worked-card P\* values (82.50 / 86.10 at netback). G-A2 may change
    them under ruling 1. The final mini-sweep, not G-D, reconciles §8.6 with whatever §15.8 ends at.
18. **302 `class_misdeclared`.** This is a subcase of the existing 302, the class-in-scope check in Warrant's chain
    (§44). It is not a new code. G-D mirrors it in §60.9, alongside 212 `assay_missing` and the 201, 211 and 403
    subcases.
19. **Gate-id back-fill.** Parts I–VII cite the seven newly requested gates by function. Once G-D allocates their
    final ids, the final mini-sweep back-fills those ids into 01–11. Suggested names from G-A2: `G-CVC-02`,
    `G-TANK-05`, the next G-GYM id, `G-REG-05`, `G-ACC-02`, `G-TA-01`, `G-TA-02`. G-D's grep decides the actual ids.
20. **Ruling 1 reading (R3 sweep, LQ-2).** "§29.1 netback" means equation (29.1), which is defined in §29.3. Cite it
    as "(29.1) netback (§29.3)".
21. **IW-23 phase (R3 sweep, LQ-1).** At M2/M2′ the Hse seat reads TCEQ ST-25 emission events as public-lane
    observations, with no prior fitted. The fitted IW-23 unit-class priors arrive at M4 via BD-314, ahead of
    G-INTEG-06.
