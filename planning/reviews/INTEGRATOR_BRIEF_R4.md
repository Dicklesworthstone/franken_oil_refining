# Round-4 integrator brief (all groups)

You integrate review revisions into the plan's part files in place. Be meticulous. This is the planning-workflow
integration step: "integrate these revisions to the markdown plan in-place … at the end, tell me which changes you
wholeheartedly agree with, which you somewhat agree with, and which you disagree with."

Round 4 is the convergence round. Both convergence reviewers found nothing critical, and Gemini judged the plan
"structurally converged". The work now is to tighten edge-case correctness, consistency, rationale and
self-containment. Do not add new feature tiers.

## Hard rules

- First read the first 100 lines of `/Users/jemanuel/projects/AGENTS.md`.
- **Never delete any file or directory.** Never touch `~/.local/share/coding-agent-search` or `/private/tmp/claude-501`.
  Signal no process you did not start.
- Edit **only** your group's files, listed below. Other groups are editing other files concurrently. Never edit
  `planning/PLAN_SPINE.md`. The lead owns it, and FE-26 and FE-13 have already been clarified there this round.
- Keep every heading. Keep the labels FACT / DESIGN / HYPOTHESIS / TARGET / OPEN / TOY / [U]. Never invent a citation.
  Do not drop features or depth. Where you dedupe, keep one home and leave a cross-reference.
- Backups are `planning/plan_parts/.bak_pre_dref/*.pre_R4` and `.bak_pre_dref/gen_partXI.pre_R4/`.

## Groups

| Group | Files (edit only these) | Integrator | Reviews and portions | Disposition |
|---|---|---|---|---|
| R4-G1 | `01_part0_partI.md`, `02_partII.md`, `11_partVIII.md` | Claude | all 23 of `R4_cod_1.md`; the 01/02/11 portions of `R4_agy_1.md` and `R4_cc_J.md`; **the ADR register** (ruling 1) | `R4_G1_DISPOSITION.md` |
| R4-G2 | `03_partIII_a.md` … `10_partVII_appI.md` | Gemini | the 03–10 portions of `R4_agy_1.md` and `R4_cc_J.md` | `R4_G2_DISPOSITION.md` |
| R4-G3 | `12_partIX.md`, `13_partX.md`, `15_appendices.md`, `gen_partXI/` **including `gen.py`** (then regenerate `14_partXI.md`) | Codex | all 25 of `R4_cc_S.md`; the 12–15 portions of `R4_agy_1.md` and `R4_cc_J.md` | `R4_G3_DISPOSITION.md` |

For a multi-file proposal, apply only the portion in your files. Write every other portion as a "Cross-part
follow-up" with the target file, an exact quoted anchor, the replacement text and the proposal id. The lead's final
mini-sweep applies those follow-ups.

## Lead rulings (binding)

1. **ADR register (R4-cc_J-02), R4-G1.**
   - Add a new section `## 0.8 Architecture decision register` to `01_part0_partI.md`, after §0.7. It is the plan's
     single home for ADR-001..028.
   - Each ADR gets about 3–6 lines: id, decision, the *why* (mechanism, cost or risk), the rejected alternative and
     why it was rejected, status (binding / amended by FE-nn / split), and where it applies (§ refs).
   - Sources:
     - ADR-001..017: `planning/brenner/analyses/R1_unified_crate_map_and_schema.md` (the table at its top, and the
       text around each ADR);
     - ADR-018..028: `planning/PLAN_SPINE.md` §6.
   - Carry the reasons the plan already holds. Where a source gives no reason, write "reason not recorded in the
     source [U]" rather than inventing one.
   - List every "see R1 §n" or "R1 §n" pointer in 01–15 that stands *in place of* an ADR's content as a follow-up, so
     that it can be re-pointed to §0.8. R4-G1 fixes the ones in its own files.
2. **Gate naming in beads (R4-cc_S; `check_gates.py` warning `gate_not_named_in_producer_row`, currently 115 of 284
   keys), R4-G3.**
   - Change `gen_partXI/gen.py` so that every bead with `gate=` keys renders them in its acceptance cell as "Produces
     G-X (§66.n predicate)", with the §66 subsection looked up from the register. This is one convention, not 115
     hand edits.
   - Ids stay pinned.
   - After regeneration the warning must be 0, and `check_beads.py` and `check_gates.py` must both exit 0.
3. **ADR-010 seam (R4-cc_J-01).**
   - Move `ChannelValue` (or the portion `ActorPort` returns) to the K layer or `forl-types`, so that the `ActorPort`
     contract depends only on K/S0.
   - Make "no path from `forl-plannermodel` to `forl-truth`" true in the crate graph (§60.3).
   - Add the check that proves it: an `xtask`/`cargo-deny`-style graph assertion. R4-G3 adds it to §60 and to a
     bead. R4-G2 edits §24.4–§24.5 to match.
4. **The NEEDS-PLAN beads (BD-008, BD-096, BD-278, BD-311, BD-332).** R4-G3 supplies the missing facts in the bead
   text when they live in 12–15. Otherwise it writes follow-ups to the part that must supply them. Missing producer
   edges named by cc_S (EIA-814 and assay parsers → BD-075/078; coker and sulfur cards → BD-300; BD-312 → BD-220;
   `franken-stack.lock` and refusal 901 → BD-039; `fs-eproc` in BD-028's closure) get real dependency edges. No edge
   may point to a later phase.
5. **FE-26 and FE-13 are already clarified in the spine.**
   - M4 capital is dev-lane scored (`gate_eligible=false`); M5 is battery-scored.
   - BET-14b includes DC-WO and DC-DQ's CMMS requests.
   - A failed G-WAR-05 does **not** falsify BET-14a. Only §3's six-month unsigned-grant condition does.
   - Align your files with this.
6. **No new codes or gates unless unavoidable.** Prefer subcases of existing codes. If R4-G3 must mint one, it does so
   after a plan-wide grep, as in R2 and R3. R4-G1 and R4-G2 name by function and write a follow-up.
7. **Rounds 1–3 rulings stand unless a proposal shows they are wrong.** This includes `INTEGRATOR_BRIEF_R3.md` rulings
   1–21.

## Binding context

- `planning/PLAN_SPINE.md`, chiefly §3, §6 and §9.
- Prior dispositions in `planning/reviews/R3_*`.
- Verify claims about other parts by grepping `COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md`. Do not read it whole.
- Recompute every number you change, using python3.

## When done

1. Run `cd planning/plan_parts && python3 assemble.py --check-only`. It must report 72 sections, appendices A–L, and
   no missing, duplicate or out-of-order sections.
2. R4-G3 also runs `python3 gen_partXI/gen.py 14_partXI.md && python3 check_beads.py && python3 check_gates.py`.
   Every check must exit 0, and the gate-naming warning must be 0.
3. Write your disposition file in `planning/reviews/`. It must contain:
   - one row per proposal touched (id, severity, verdict, reason, sections);
   - recomputations;
   - cross-part follow-ups;
   - lead questions;
   - check outputs;
   - the three agreement lists.
4. Print exactly: `PASS INTEGRATE DONE reviews/<your disposition file>`.

## Lead rulings added during integration

8. **Simulation-skip guard (R4-G2 LQ-1; R4-cc_J-07).** No new id. `G-HELM-1..7` are mining's ids, adopted rather than
   minted (§66.7), so a `G-HELM-8` would mislabel a FORL guard. The guard is two subcases of 405, the
   feasibility-witness refusal:
   - `simulate_skipped_with_effect`: `Skipped(NoExecutionEffect)` on a card that has an execution-effect alternative;
   - `loss_matrix_unsimulated`: `Ran`, but with no simulate-stage record behind the `LossMatrix`.

   Register both in §60.9 and back-fill §43.1, §43.3 and §43.4 (lead mini-sweep).
9. **`KnowledgeState` home (R4-G2 LQ-2).**
   - `KnowledgeState` is an epistemic status, so it lives in K0 `forl-claim`, beside `ClaimState` and the stamps.
     `ChannelValue` stays in `forl-gym-contract`. `forl-contract::Obligation.status` then reaches `KnowledgeState`
     through its existing `claim` dependency, with no new K1→K1 edge.
   - `NoAuthorityFlags`, a plain data struct, moves to S0 `forl-types`. `forl-warrant` keeps `check()`, which
     enforces it.

   Lead mini-sweep: §60.3 and §24.4–§24.5.
10. **BET-19 falsifier (R4-G1 LQ-1).** The spine now reads: "no tested lane makes a qualifying correction (toward the
    admitted oracle, > $0.25/bbl, on a frozen pair) by M5". G1's rejection of "an incomplete lane set → `Untested`"
    is confirmed. Falsifying on the tested set narrows the claim, which is the conservative direction. An untested
    set must not be a way to avoid falsification.
11. **Ledger-up scope (LQ-2).** The spine §2 sentence now names physical quantities. Decision outputs carry typed
    evidence instead.
12. **The ADR-022 example pin (LQ-3).** The spine now cites `fmine-recon@a99a6eccb5` (FD-15).
13. **Calibration unit (LQ-4).** The claim needs a unit that can actually pass, so fix the declared unit now:
    - The unit is the resolved forecast interval per (family, version, lead class), clustered by calendar quarter.
      The interval is a cluster-robust sequential interval. Either a cluster bootstrap over quarters or the design
      effect n_eff = n / (1 + (m̄ − 1) ρ̂) qualifies, with ρ̂ at its dev-lane upper 90% bound. Freeze the choice
      before any coverage is observed.
    - 24 resolved quarters remain the minimum span.
    - The claim passes only when the interval lies wholly inside [0.72, 0.88]. Otherwise it stays open, with the
      named uncalibrated fallback.
    - Print the hits, the n, n_eff and the quarter count per scope.
    - Lead recomputation: the band passes a coverage-0.80 model 69.7% of the time, a 0.65 model 20.8% and a 0.90
      model 42.8%. The CP minimum is 105; the OC ≥ 0.9 point is n ≈ 346.

    Apply in 02 §10.x and in 13 §66.6's G-M4-CALIB-CLAIM row (sweep).
14. **BET-02 falsifier (LQ-5).** It stays < 30 (meta BET-2; FE-03), with G1's three readouts: ≥ 300 passes, 30 to
    < 300 is neither pass nor falsification, and every 300-dependent claim stays unclaimed. The falsifier tests the
    bet's architectural premise. A shortfall under 10× is an optimization gap, and the claims that need 300 already
    stay unclaimed.
15. **[U] ADR reasons (LQ-6).** The lead has recorded DESIGN rationales in §0.8 for ADR-003, 011, 012, 014 and 015.
    Each is labelled "lead rationale recorded in R4; R1 records none". The other items stay [U], because they are
    facts no source records: the reason-for-name parts of ADR-009 and ADR-024, ADR-018's gates-over-dates reason,
    and ADR-014's UA-FORL-21 acceptance difference.
15a. **Ruling 15 amended (R5-cc_J2-08).** ADR-018's gates-over-dates reason is not unrecorded. B5 §7 (from
     chemistry:ADR-014), B5 §9.1's five calendar-bound governors (HYPOTHESIS) and App. L.1 E030 (mining's M0
     unaccepted after 1,471 commits) ground it. Apply R5-cc_J2-08; chemistry's own reason stays [U].
