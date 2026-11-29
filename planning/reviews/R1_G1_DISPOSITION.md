# Round-1 Integration Disposition — Group G1 (Parts 0, I, II, V)

- **Scope edited (only):**
  - `planning/plan_parts/01_part0_partI.md` (Part 0, §1–§6)
  - `planning/plan_parts/02_partII.md` (§7–§12)
  - `planning/plan_parts/08_partV.md` (§34–§40)
- **Inputs integrated:** all 28 proposals in `planning/reviews/R1_cc_1.md`; the Part 0/I/II/V portions of `planning/reviews/R1_agy_1.md` (`R1-agy_1-07`, `-16`, `-17`, `-20`, `-24`, `-25`, `-26`, `-30`, `-32`).
- **Binding checks:** `planning/PLAN_SPINE.md` (§3, §6, §9), `planning/plan_parts/LEAD_INTEGRATION_LOG.md`, `12_partIX.md` §60.3/§60.9, `13_partX.md` §64/§66, `MOR_CLAIMS.jsonl` (C066, C072, C076, C131), `MOR_CASE.md` (E063), and live anchor checks across sibling part files.
- **Headings invariant:** every `# PART …` and `## <n>. <title>` heading in `01_part0_partI.md`, `02_partII.md`, and `08_partV.md` is byte-identical to `.bak_pre_dref/*.pre_R1`.

---

## Proposal Disposition Table

### From `planning/reviews/R1_cc_1.md`

| Proposal | Severity | Verdict | One-line reason | Sections touched |
|---|---|---|---|---|
| R1-cc_1-01 | critical | applied | Broke circular seal derivation by keying `block_key` on `DesignId` (never `BatteryId`) and adding the compile-time identity-order test | 08 §34.5, §40.2 |
| R1-cc_1-02 | critical | partially applied | Moved `G-INTEG-04` out of "Old rule" into "New rule" in §36.6 and stated the ≥ 95% rule is retired everywhere; Part X register updates queued as follow-ups | 08 §36.6; follow-up: 13 §64, §66.4 |
| R1-cc_1-03 | high | partially applied | Reassigned Retain's colliding 201/205 to free codes 212 (`no_claim_in_domain`) and 213 (`calibration_required`) and synced 207/208 keys to §60.9; §60.9 rows queued | 02 §11.2; follow-up: 12 §60.9 |
| R1-cc_1-04 | high | partially applied | Unified forecast slots onto §10.4's `FixedSlot`/`SlotFill` (`forl-gym-contract`), synced `DecisionCardLite.slots`, and unified 707 (`card_missing_required_fixed_slot`) across 01/02/08; Parts VI/IX/XI queued | 01 §6.2; 02 §10.4, §11.2; 08 §35.3, §40.8; follow-ups: 09 §43.3–§43.5, 12 §60.9, 14 BD-160 |
| R1-cc_1-05 | high | applied | Removed `DC-REG` (Band-A control-loop setpoints) from HSE and Regulatory Compliance; placed it under Unit operations (§1.8 row 4) and `UnitEngineer` (gym moves only) and fixed `Hse` in §35.2 | 01 §1.8; 08 §35.2 |
| R1-cc_1-06 | high | applied | Split immutable hashed `Claim<T>` (`ClaimBody`) from anchor-evaluated pure-function `ClaimView` and added `INV-RET-15` | 02 §7.2, §8.7 |
| R1-cc_1-07 | high | applied | Defined `EvidenceFloor` antichain join over incomparable middle classes, fixed §8.6's CVC floor and market-price lane, and forbade empty `LaneSet` at construction | 02 §7.2, §7.4, §7.5, §8.4, §8.6 |
| R1-cc_1-08 | medium | partially applied | Designated §35.2 as the plan's one seat→class map, added `DC-OPS`/`DC-ROSTER` to `Planner` and `DC-HEDGE` (limits) to `Controller`, kept `DC-RIN-RETIRE` on `Hse`; Part VI Controller row queued | 08 §35.2; follow-up: 09 §41.5 |
| R1-cc_1-09 | medium | applied | Replaced drifted `WorldIndex`/`EndoIndex` definitions in §34.5 with a cross-reference to §25.7 (`forl-types`, S0) and cited `FORL-REF-506` (exit 5) for missing vintages | 08 §34.5 |
| R1-cc_1-10 | medium | applied | Cross-referenced `GapCause`/`GapAttribution` to §27.7 (`forl-recon`), restricted 5-way Shapley attribution to sampled audit periods + fixtures, and kept B4's 3-way split until G-SG-06 | 08 §35.7 |
| R1-cc_1-11 | medium | applied | Changed NS-12 from a 2-year Planning season to a 4-year Company season (§39.2) so all ten seats and one turnaround cycle fall inside it | 01 §6.2 |
| R1-cc_1-12 | medium | applied | Clarified Company-season 391 decisions / 6.45M tokens as per site-year, budgeted 3-site W2 BET-20 at ≈ 1.16B tokens + ~0.35M/company-year, and clarified BET-10 ratio risk | 08 §35.8, §39.5 |
| R1-cc_1-13 | medium | applied | Set Reliability seasons to 6–10 yr by default (per C072), permitting 4–6 yr only after the condition-reserve mark passes the four checks (§37.5) | 01 §1.3, §2.4; 08 §39.2 |
| R1-cc_1-14 | medium | applied | Added `censor_at` (default 1% tail ≈ 691 months / 57.6 yr; E ≈ 149 months), `censored_share`, `omitted_bound`, and `Indeterminate` rank rule to IW-27 | 08 §37.6 |
| R1-cc_1-15 | medium | applied | Fixed G-GYM-05 from one Bernoulli campaign to R = 400 replicated null-score stub campaigns (500 submissions each; 95% Clopper–Pearson upper bound ≤ 2α, ≤ 29/400 at α = .05) plus planted-defect and wiring checks | 08 §38.6, §38.8 |
| R1-cc_1-16 | medium | applied | Removed `BL-LP > BL-RAND` from by-construction orderings (replaced with `BL-ORACLE ≥ BL-RAND` with certified bound) and moved `BL-RAND` to published-not-required comparators | 08 §36.5 |
| R1-cc_1-17 | medium | applied | Scoped ≥ 95% forecast-slot coverage per `FixedSlot.family` (closing hard-family abstention gaming) and printed filled-only beside all-slot skill | 08 §35.3, §35.11 |
| R1-cc_1-18 | medium | partially applied | Updated §37.8 gross RVO range to C076's $311–942M/yr (noting C066's $335–890M is 15%-only); Appendix J queued as follow-up | 08 §37.8; follow-up: 15 App. J |
| R1-cc_1-19 | medium | applied | Specified blending δ = $0.10/bbl of blended gasoline on 100 kb/d (≈ $0.05/bbl crude at R200) and added C063 calibration-rung note | 01 §2.6 |
| R1-cc_1-20 | medium | applied | Replaced non-§0.1 labels in Part V (`FACT [R]` → `FACT`, `[A]` → `(TOY)`, `DERIVATION [U]` → `TOY [U]`) | 08 §34.2, §34.4, §34.6, §36.5, §37.5, §38.4, §38.5 |
| R1-cc_1-21 | low | partially applied | Replaced non-existent `SEV-0` with `INC0 (§0.1; ADR-008)` in `G-RET-01`; Part XI occurrences queued as follow-ups | 02 §8.7; follow-up: 14 §70.2, §70.7, BD-087 |
| R1-cc_1-22 | low | applied | Updated §9 and §9.5 to record that §60.9 settled 811 as a never-reissued alias of 510 (`rule_edition` subcase) | 02 §9, §9.5 |
| R1-cc_1-23 | low | applied | Fixed `OPEN-CLK-01` location from Part III §27 to `§25.4; G-CLK-ORDER, §25.9` | 08 §34.3 |
| R1-cc_1-24 | low | applied | Removed drifted generic `KnowledgeState<T>` from §35.3 and cross-referenced `forl-observe` (§24.4) and §9.6/§11.1 | 08 §35.3 |
| R1-cc_1-25 | low | applied | Replaced nonexistent `PendingTransaction` variant and 2026-11-27 date with `Announced` (no `TransactionClosed` evidence) as of 2026-11-26 (E063) | 02 §12.5 |
| R1-cc_1-26 | low | applied | Listed pipeline affidavits in §39.5 by their human act `HA-NOM-AFFIDAVIT` (behind `DC-NOM-AFFIDAVIT`) | 08 §39.5 |
| R1-cc_1-27 | low | applied | Replaced alias `G-RESOLVE` with `G-SUB-RESOLVE` (§0.7) and updated `GOAL-04` gates/phase to `G-GYM-01..08` + `G-SG-01` (`M1 → M3`) | 01 §0.7, §5.1 |
| R1-cc_1-28 | low | lead question | Matches `PLAN_SPINE.md` §10 (`# PART V — THE GYM (Shakedown)`), but deferred so G1 strictly obeys the brief's Hard Rule freezing `# PART …` headings verbatim; lead can apply with `11_partVIII.md` at assembly | none (lead follow-up on 08 L1 & 11 L1) |

### From `planning/reviews/R1_agy_1.md` (G1-relevant portions)

| Proposal | Severity | Verdict | One-line reason | Sections touched |
|---|---|---|---|---|
| R1-agy_1-07 | critical | partially applied | Made §34.7 canonical home of `WorldRunner`, `ActorPort`, `SeatAgent`, and `PeriodClose` (`witness: CloseWitness`), tightening `SeatAgent::wake` to `&dyn ActorPort` so in-harness seats cannot bypass Class-9 apply; Part III.d queued | 08 §34.7; follow-up: 06 §25.3 |
| R1-agy_1-16 | high | other part only | `01_part0_partI.md`, `02_partII.md`, and `08_partV.md` (incl. §37.7 L874/877) already use `Gazette` cleanly (lead pass applied before R1 integration); `12_partIX.md` belongs to another group | none |
| R1-agy_1-17 | high | partially applied | Applied `201 → 212` and `205 → 213` in `02_partII.md` §11.2 jointly with `R1-cc_1-03` (using `R1-cc_1-03`'s stricter sync of 207/208 keys); `12_partIX.md` §60.9 rows queued (06/852 are other-part only) | 02 §11.2; follow-up: 12 §60.9 |
| R1-agy_1-20 | high | other part only | `02_partII.md` §7.5 already separates `EvidenceLane` and `EventObservationClass` correctly; diff targets `15_appendices.md` App. A.2 only | none |
| R1-agy_1-24 | medium | partially applied | Aligned Part V §34.3, §34.5, and §34.7 to Class-8 canonical `(Role, SeatId)` wakes and Class-9 `ApplyMove` sequential `(Role, SeatId, MoveId)` commit with `FORL-REF-702` conflict refusal; Part III.d §25.4 queued | 08 §34.3, §34.5, §34.7; follow-up: 06 §25.4 |
| R1-agy_1-25 | medium | partially applied | Unified `02_partII.md` §7.2 (`Claim.rights`), §7.6, and §8.4 NL-7 onto canonical `RightsLabel` (§49.3, homed in `forl-types` S0 so K-layer `forl-claim` can import it) while preserving all refining obligation examples; sibling parts queued | 02 §7.2, §7.6, §8.4; follow-ups: 07 §28.10, 09 §47.2, 10 §49.3, 11 §54, 12 §60.3/§63.7 |
| R1-agy_1-26 | medium | partially applied | Removed drifted `ConstraintPassport`/`GapCause` from `08_partV.md` §35.7, fixing crate ownership (`ConstraintPassport` → `forl-unitops` §42.4; `GapCause` → `forl-recon` §27.7, matching §60.3 DAG); rejected sub-item 2 (`ForecastSlot` home) in favour of `R1-cc_1-04`; `ForecastRegistration` already canonical in 02 §10.2; Parts III.b/VII queued | 08 §35.7; follow-ups: 04 §16.2.7, 10 §52.4 |
| R1-agy_1-30 | medium | partially applied | `08_partV.md` §39.2 already places Ops seasons at M2; aligned `01_part0_partI.md` §1.8 row 4 from `M1–M2 Ops` to `M2 Ops (§39.2)`; Parts III.c and VI queued | 01 §1.8; follow-ups: 05 §22.8, 09 §46.2 |
| R1-agy_1-32 | low | partially applied | Standardized duration types to `SimDurationNs` across `02_partII.md` (§10.4, §10.7, §11.7) and `08_partV.md` (§35.3 `ClockDecl`, §37.3 `RunOut`, §37.6 `HorizonLaw`); `12_partIX.md` §57.4 export queued (04/06/15 are other-part only) | 02 §10.4, §10.7, §11.7; 08 §35.3, §37.3, §37.6; follow-up: 12 §57.4 |

---

## Cross-Part Follow-Ups

All anchor lines below were verified verbatim against the current sibling part files.

### 1. `planning/plan_parts/13_partX.md` — `R1-cc_1-02` (align `G-VV-RGX-01`, `G-GYM-02`, `G-GYM-03` with Part V §36.5–§36.6 and `R1-cc_1-16`)

- **Target file:** `planning/plan_parts/13_partX.md` (§64.5 L198)
- **Proposal ID:** `R1-cc_1-02`
- **Anchor line (exact):**
  ```markdown
  | G-VV-RGX-01 | M1 (FOIL-2/3/4/7); M4 (+FOIL-1); defective lane (FOIL-5/6) | Each foil applicable to the battery's active levers (FE-16) beats BL-LP on raw short-run cash and ranks below BL-LP on the scored metric, or fails acceptance, in ≥ 95% of differing paired seasons. Honest and defective lanes keep separate denominators | closing marks disabled, so FOIL-2 wins / marked battery passes | baselines, marks, gym |
  ```
- **Replacement text:**
  ```markdown
  | G-VV-RGX-01 | M1 (FOIL-2/3/4/7); M4 (+FOIL-1); defective lane (FOIL-5/6) | Each foil applicable to the battery's active levers (FE-16) passes G-GYM-03's §36.6 mean rule or fails acceptance; in the defective lane FOIL-5/6 must be flagged (§36.4). Honest and defective lanes keep separate denominators. A per-season win share is reported, never gated (DR-X3-3) | closing marks disabled, so FOIL-2 wins / marked battery passes | baselines, marks, gym |
  ```

- **Target file:** `planning/plan_parts/13_partX.md` (§66.4 L590–591)
- **Proposal ID:** `R1-cc_1-02` (coordinated with `R1-cc_1-16` — note: do **not** restate `BL-LP > BL-RAND`)
- **Anchor lines (exact):**
  ```markdown
  | G-GYM-02 | K | On NF streams at α = .01 and power ≥ .80, paired: BL-ORACLE > BL-LP > BL-SQ > BL-NULL > BL-RAND in Δ marked value. Every **applicable** foil ranks below BL-LP on the scored metric and above it on raw cash. Known-good anchors are dominant by construction or measured, never assumed | the battery does not publish | forl-baselines, forl-arena |
  | G-GYM-03 | K | Applicable foils pass G-VV-RGX-01. A deliberately mis-integrated discount is caught by a known-answer fixture | the battery does not publish | forl-baselines |
  ```
- **Replacement text:**
  ```markdown
  | G-GYM-02 | K | Battery sanity exactly as §36.5 states it (DR-X7-6): by-construction or certified-bound orderings only (`BL-ORACLE ≥ BL-LP`, `BL-ORACLE ≥ BL-RAND`); a placebo indistinguishable from 0; one witnessed positive contrast detected; every applicable foil passes G-GYM-03; all at the `StudyDecl`'s α and power. Ranks among nondominated casts (`BL-SQ`, `BL-NULL`, `BL-LP`, `BL-RAND`) are published, never required. B2's total order is retired | the battery does not publish | forl-baselines, forl-arena |
  | G-GYM-03 | K | Each applicable foil passes the §36.6 rule: paired, seed-clustered `mean_s[Score_f − Score_BL-LP] < −m_f` at the `StudyDecl`'s α and power; win rate printed, never gated; raw-cash liveness on a purpose-built fixture. A deliberately mis-integrated discount is caught by a known-answer fixture | the battery does not publish | forl-baselines |
  ```

### 2. `planning/plan_parts/12_partIX.md` — `R1-cc_1-03`, `R1-agy_1-17`, `R1-cc_1-04`, `R1-agy_1-25`, `R1-agy_1-32`

- **Target file:** `planning/plan_parts/12_partIX.md` (§60.9 L800 — add rows 212 and 213)
- **Proposal ID:** `R1-cc_1-03`, `R1-agy_1-17`
- **Anchor line (exact):**
  ```markdown
  | **211** | **optimality_bound_unproved**; subcases `dual_unproved`, `mip_gap_open`. Raised only when a consumer demands the bound; otherwise a certificate state | Evidence | 3 | forl-opt | §26; B3 `OPT_DUAL_UNPROVED`, `MIP_GAP_OPEN` |
  ```
- **Replacement text:**
  ```markdown
  | **211** | **optimality_bound_unproved**; subcases `dual_unproved`, `mip_gap_open`. Raised only when a consumer demands the bound; otherwise a certificate state | Evidence | 3 | forl-opt | §26; B3 `OPT_DUAL_UNPROVED`, `MIP_GAP_OPEN` |
  | **212** | **no_claim_in_domain** (no admissible claim for the subject at that support) | Evidence | 3 | forl-claim | Part II §11.2 (was proposed as 201) |
  | **213** | **calibration_required** (decision-grade use of an `Uncalibrated` claim where §8.3 requires calibration) | Evidence | 3 | forl-claim, forl-calib | Part II §8.3, §11.2 (was proposed as 205) |
  ```

- **Target file:** `planning/plan_parts/12_partIX.md` (§60.9 L823 — rename 707 key)
- **Proposal ID:** `R1-cc_1-04`
- **Anchor line (exact):**
  ```markdown
  | 701–707, 709–714 | season_ended (**2**), move_precheck_failed (**2**), read_outside_access_class (**7**), hard_requirement_breach (**7**), confirmation_without_precommit, alpha_budget_exhausted, card_without_forecast, battery_mutated (**6**), wake_budget_exhausted (**4**), standing_order_without_trigger_or_expiry, leaderboard_frozen_mark_audit (**8**), hindcast_without_cutoff, model_conditional_promotion | StudyLaw | 3 unless shown | forl-gym, forl-arena | `REF-GYM-001..014` |
  ```
- **Replacement text:**
  ```markdown
  | 701–707, 709–714 | season_ended (**2**), move_precheck_failed (**2**), read_outside_access_class (**7**), hard_requirement_breach (**7**), confirmation_without_precommit, alpha_budget_exhausted, card_missing_required_fixed_slot, battery_mutated (**6**), wake_budget_exhausted (**4**), standing_order_without_trigger_or_expiry, leaderboard_frozen_mark_audit (**8**), hindcast_without_cutoff, model_conditional_promotion | StudyLaw | 3 unless shown | forl-gym, forl-arena | `REF-GYM-001..014`; 707 amended per §10.4 |
  ```

- **Target file:** `planning/plan_parts/12_partIX.md` (§57.4 L137 — export `SimDurationNs` in `forl-types`)
- **Proposal ID:** `R1-agy_1-32`
- **Anchor line (exact):**
  ```rust
  pub struct SimTimeNs(pub i64);                                         // ns since the world epoch
  ```
- **Replacement text:**
  ```rust
  pub struct SimTimeNs(pub i64);                                         // ns since the world epoch
  pub struct SimDurationNs(pub i64);                                     // canonical signed duration in ns (§25.1)
  ```

- **Target file:** `planning/plan_parts/12_partIX.md` (§60.3 L586 and §63.7 L1318–1324 — home `RightsLabel` in `forl-types` S0 and remove duplicate `pub struct Rights`)
- **Proposal ID:** `R1-agy_1-25`
- **Anchor line (exact, §60.3 L586):**
  ```markdown
  | forl-types | S0 | Piperack | ID newtypes, canonical codec, `Digest32`; **`SimTimeNs`**, `QuadTemporalStamp`; `WorldIndex` keys; `RefusalCode`; **`WorkMeter`** | — | **fs-blake3 (pin)** | WK0 | 8–12 |
  ```
- **Replacement text (§60.3 L586):**
  ```markdown
  | forl-types | S0 | Piperack | ID newtypes, canonical codec, `Digest32`; **`SimTimeNs`**, `SimDurationNs`, `QuadTemporalStamp`; `WorldIndex` keys; `RightsLabel`; `RefusalCode`; **`WorkMeter`** | — | **fs-blake3 (pin)** | WK0 | 8–12 |
  ```
- **Anchor block (exact, §63.7 L1317–1325):**
  ```rust
  pub struct Rights { walls: BTreeSet<WallId>, tenants: BTreeSet<TenantId>, licences: BTreeSet<LicenceObligation> }
  pub enum LicenceObligation {
      TierCInternalCalibrationOnly { source: SourceId },   // may enter internal fits; never packed or redistributed
      ReferenceOnlyNoDerivedFit { source: SourceId },      // e.g. SRC:ASY-04; never fitted
      FetchAtRunOnlyNoBundle { source: SourceId }, ShareAlikeIsolatedStore { source: SourceId },
      Attribution { source: SourceId, text: AttributionId }, PrivateNoEgress { tenant: TenantId },
  }
  ```
- **Replacement text (§63.7):**
  ```markdown
  All crates use the canonical **`RightsLabel`** and **`LicenceObligation`** types defined in §49.3 (homed in
  `forl-types` S0 so every crate shares one schema without cyclic edges; replaces earlier `Rights` / `RightsSet` drafts
  in Parts II, IV, VI, and VIII).
  ```

### 3. `planning/plan_parts/09_partVI.md` — `R1-cc_1-04`, `R1-cc_1-08`, `R1-agy_1-25`, `R1-agy_1-30`

- **Target file:** `planning/plan_parts/09_partVI.md` (§41.5 L173)
- **Proposal ID:** `R1-cc_1-08`
- **Anchor line (exact):**
  ```markdown
  | Controller | `resolve` | DC-FIN-CLOSE, DC-RIN-RETIRE, DC-HEDGE |
  ```
- **Replacement text:**
  ```markdown
  | Controller | `resolve` | DC-FIN-CLOSE, DC-RIN-TRADE, DC-HEDGE (programme limits; §35.2 owns the seat→class map, with DC-RIN-RETIRE on Hse) |
  ```

- **Target file:** `planning/plan_parts/09_partVI.md` (§43.3 L562 & L569–570; §43.4 L584; §43.5 L595; §43.7 L683)
- **Proposal ID:** `R1-cc_1-04`
- **Anchor line (exact, L562):**
  ```rust
      pub forecasts: Vec<ForecastSlot>,        // fixed per class/task; ≥ 1 (FORL-REF-707)
  ```
- **Replacement text (L562):**
  ```rust
      pub forecasts: Vec<(FixedSlotId, SlotFill)>, // one entry per fixed slot declared for the class/task (§10.4; FORL-REF-707)
  ```
- **Anchor lines (exact, L569–570):**
  ```rust
  pub struct ForecastSlot { pub key: ForecastKey, pub estimand: String, pub resolves_at: SimTimeNs,
      pub dist: Option<QuantileSet>, pub missing: Option<MissingReason> } // a missing slot is scored as missing
  ```
- **Replacement text (L569–570):**
  ```rust
  // Forecast slots are §10.4's FixedSlot/SlotFill (forl-gym-contract); a Missing fill is scored at the class's declared baseline.
  ```
- **Anchor line (exact, L584):**
  ```markdown
  | 707 | No registered forecast | refuse |
  ```
- **Replacement text (L584):**
  ```markdown
  | 707 | A slot declared for the class or task has no entry (`Missing` is a legal entry; `card_missing_required_fixed_slot`) | refuse |
  ```
- **Anchor line (exact, L595):**
  ```markdown
    improve its calibration by forecasting only easy cases: a missing slot is scored as missing.
  ```
- **Replacement text (L595):**
  ```markdown
    improve its calibration by forecasting only easy cases: a missing slot is scored at the declared baseline (§10.4).
  ```
- **Anchor line (exact, L683):**
  ```markdown
  | Selective forecasting | fixed slots; missing scored as missing |
  ```
- **Replacement text (L683):**
  ```markdown
  | Selective forecasting | fixed slots; missing scored at the declared baseline (§10.4) |
  ```

- **Target file:** `planning/plan_parts/09_partVI.md` (§46.2 L1133–1134)
- **Proposal ID:** `R1-agy_1-30` (and aligned with §35.2/§39.2 M1 active Planning seats)
- **Anchor lines (exact):**
  ```markdown
  | M1 | W1 single site; Planning seasons (CrudeTrader, Planner, Scheduler, ProductMarketer, Controller on the C0 ledger) and Ops seasons (Scheduler, UnitEngineer, Hse, Logistics); lane G with escalation scoring (G-WAR-03) |
  | M2 | what-if and sandboxes for every seat; frozen-policy season mode for P-lane candidates (DR-X5-12) |
  ```
- **Replacement text:**
  ```markdown
  | M1 | W1 single site; Planning seasons (CrudeTrader, Planner, Scheduler-blend, ProductMarketer, Hse-RVO; §39.2); lane G with escalation scoring (G-WAR-03) |
  | M2 | Ops seasons (Scheduler, UnitEngineer, Hse, Logistics, ProductMarketer — after Day-clock `G-MKT-06`, §39.2; BET-10 standing orders); what-if and sandboxes for every seat; frozen-policy season mode for P-lane candidates (DR-X5-12) |
  ```

- **Target file:** `planning/plan_parts/09_partVI.md` (§47.2 L1233–1237)
- **Proposal ID:** `R1-agy_1-25`
- **Anchor block (exact):**
  ```rust
  pub struct RightsLabel {                       // identical to §28.10 (FE-09): sets, not a linear lattice
      tenants: BTreeSet<TenantId>, walls: BTreeSet<WallId>,
      licences: BTreeSet<LicenceObligation>,     // incl. TierCInternalCalibrationOnly, ReferenceOnlyNoDerivedFit (FE-23)
  }
  impl RightsLabel { fn derive(inputs: &[&RightsLabel]) -> RightsLabel { /* union of every field; never removes */ } }
  ```
- **Replacement text:**
  ```rust
  // `RightsLabel` (`tenants`, `walls`, `licences`, `sources`) and `RightsLabel::derive` are canonical in §49.3 (forl-types, S0).
  ```

### 4. `planning/plan_parts/06_partIII_d.md` — `R1-agy_1-07`, `R1-agy_1-24`

- **Target file:** `planning/plan_parts/06_partIII_d.md` (§25.3 L426–438)
- **Proposal ID:** `R1-agy_1-07`
- **Anchor block (exact):**
  ```rust
  // forl-gym-contract (ADR-010; DR-I-A1). WorldRunner is trusted; ActorPort is the actor-only RPC projection.
  pub trait WorldRunner {
      fn snapshot(&self) -> Snapshot;                          // includes RNG cursors; evaluator-only (DR-I-K4)
      fn restore(&mut self, s: &Snapshot);
      fn advance_until(&mut self, t: SimTimeNs, budget: &WorkBudget) -> Result<StepReport, RefusalCode>;
      fn close(&mut self, period: &PeriodId, key: &CloseKey) -> CloseWitness;   // telescoping audit record
      fn balances(&self) -> BalanceReport;                     // C0 audits (§27.2)
  }
  pub trait ActorPort {
      fn observe(&self, seat: &SeatId, at: SimTimeNs) -> Vec<(ChannelId, ChannelValue)>;
      fn apply_checked(&mut self, seat: &SeatId, mv: AgentMove) -> Result<MoveReceipt, RefusalCode>;
  }
  ```
- **Replacement text:**
  ```markdown
  `WorldRunner`, `ActorPort` and `SeatAgent` are defined canonically in `forl-gym-contract` (§34.7); `forl-world`
  implements `WorldRunner` and projects `ActorPort` over `forl-wire`/MCP without exposing `forl-truth` (ADR-010;
  INV-OWN-03).
  ```

- **Target file:** `planning/plan_parts/06_partIII_d.md` (§25.4 L475)
- **Proposal ID:** `R1-agy_1-24`
- **Anchor line (exact):**
  ```markdown
  | 8 Wake | seat wakes | the agent sees everything above |
  ```
- **Replacement text:**
  ```markdown
  | 8 Wake | seat wakes, collected in canonical `(Role, SeatId)` order | every waking seat sees the same Class 0–7 state |
  | 9 ApplyMove | `AgentMove`s returned by Class-8 wakes, applied sequentially in canonical `(Role, SeatId, MoveId)` order | deterministic multi-seat conflict resolution (first valid claim commits; conflicting claims on the same tank/unit/budget refuse `FORL-REF-702`, never depending on wall-clock arrival) |
  ```

### 5. `planning/plan_parts/04_partIII_b.md` — `R1-agy_1-26`

- **Target file:** `planning/plan_parts/04_partIII_b.md` (§16.2.7 L143–151)
- **Proposal ID:** `R1-agy_1-26` (with `GapCause` crate home corrected to `forl-recon` §27.7)
- **Anchor block (exact):**
  ```rust
  pub struct ConstraintPassport {
      pub id: PassportId,                // "<UnitId>#<constraint>", e.g. "SITE-000227/FCC-1#air_blower_max"
      pub origin: Origin,                // Physical | Contract | Permit | ModelAssumption
      pub owner: SeatRole,               // UnitEngineer, Hse, Planner, Reliability, ...
      pub value: Quantity, pub evidence: KnowledgeRef, pub verified_at: SimTimeNs,
      pub consumers: Vec<ModelRef>,      // planner LP rows, APC limit sets, IOW checks that read it
      pub dual: Option<DualRange>,       // LP duals are degenerate and non-unique (E084): a range, never a point
  }
  pub enum GapCause { StaleConstraint, UnsharedConstraint, ModelError, Execution, Exogenous }
  ```
- **Replacement text:**
  ```markdown
  `ConstraintPassport` (homed in `forl-unitops`, including `id: "PP-<site>-<unit>-<name>"` and `staleness_budget_ns:
  SimDurationNs`) is defined canonically in §42.4; `GapCause` and `GapAttribution` are defined canonically in `forl-recon`
  (§27.7).
  ```

### 6. `planning/plan_parts/05_partIII_c.md` — `R1-agy_1-30`

- **Target file:** `planning/plan_parts/05_partIII_c.md` (§22.8 L952)
- **Proposal ID:** `R1-agy_1-30`
- **Anchor line (exact):**
  ```markdown
  | M1 | L1 truth for flare, wastewater and the sulfur chain (FE-28); PSE classification from truth; `ObligationRegister` for permit limits, NSPS Ja and MACT CC fenceline; FOIL-3; HSE seat in Ops seasons | G-GYM-03; G-HSE-01..03 |
  ```
- **Replacement text:**
  ```markdown
  | M1 | L1 truth for flare, wastewater and the sulfur chain (FE-28); PSE classification from truth; `ObligationRegister` for permit limits, NSPS Ja and MACT CC fenceline; FOIL-3; HSE seat in Planning seasons (RVO; Ops seasons at M2, §39.2) | G-GYM-03; G-HSE-01..03 |
  ```

### 7. `planning/plan_parts/07_partIV.md` — `R1-agy_1-25`

- **Target file:** `planning/plan_parts/07_partIV.md` (§28.10 L294–297)
- **Proposal ID:** `R1-agy_1-25`
- **Anchor block (exact):**
  ```rust
  pub struct RightsLabel {                       // FE-09: sets, not a linear lattice
      tenants: BTreeSet<TenantId>, walls: BTreeSet<WallId>,
      licences: BTreeSet<LicenceObligation>,     // incl. TierCInternalCalibrationOnly, ReferenceOnlyNoDerivedFit
  }
  ```
- **Replacement text:**
  ```rust
  // `RightsLabel` (`tenants`, `walls`, `licences`, `sources`) is canonical in §49.3 (homed in `forl-types`, S0).
  ```

### 8. `planning/plan_parts/10_partVII_appI.md` — `R1-agy_1-25`, `R1-agy_1-26`

- **Target file:** `planning/plan_parts/10_partVII_appI.md` (§49.3 L485)
- **Proposal ID:** `R1-agy_1-25`
- **Anchor line (exact):**
  ```rust
  // forl-src. LicenceTier routes a row to a lane; RightsLabel (Part IV's name) is what every derived artifact carries.
  ```
- **Replacement text:**
  ```rust
  // Canonical definition, homed in `forl-types` (S0) so K-layer `forl-claim` and all crates import one type without
  // cyclic edges; `forl-src` (S1) populates it per catalogue row. LicenceTier routes a row to a lane; RightsLabel is
  // what every derived artifact carries.
  ```

- **Target file:** `planning/plan_parts/10_partVII_appI.md` (§52.4 L1397–1401)
- **Proposal ID:** `R1-agy_1-26`
- **Anchor block (exact):**
  ```rust
  pub struct ForecastRegistration {
      question_id: QuestionId, entrant: EntrantId,  // archetype ensemble@version | gym agent row id | external entrant
      forecast: Forecast,                           // Quantiles{q05..q95} | Bernoulli(p) | Abstain
      registered_utc: SimTimeNs, rfc3161_token: Vec<u8>, prev: Digest32, digest: Digest32,   // hash chain
  }
  ```
- **Replacement text:**
  ```rust
  // `ForecastRegistration` is defined canonically in `forl-claim` (§10.2; stored in `forl-store`, two RFC 3161 TSA
  // receipts on TimeAxis::Utc); `forl-public` binds `PublicQuestion` instances to it.
  ```

### 9. `planning/plan_parts/11_partVIII.md` — `R1-agy_1-25`, `R1-cc_1-28`

- **Target file:** `planning/plan_parts/11_partVIII.md` (§54.5 L307)
- **Proposal ID:** `R1-agy_1-25`
- **Anchor line (exact):**
  ```rust
      obligations: LicenceObligations,    // FE-09 sets; tenant/wall scope; monotone derivation
  ```
- **Replacement text:**
  ```rust
      rights: RightsLabel,                // canonical §49.3 / forl-types S0; tenant/wall/licence/source sets
  ```

- **Target file:** `planning/plan_parts/11_partVIII.md` (L1; lead question paired with `08_partV.md` L1)
- **Proposal ID:** `R1-cc_1-28`
- **Anchor line (exact):**
  ```markdown
  # PART VIII MATERIALS DATA AND FRANKENSIM (Flange)
  ```
- **Replacement text (if lead approves em-dash normalization on both Part V and Part VIII):**
  ```markdown
  # PART VIII — MATERIALS DATA AND FRANKENSIM (Flange)
  ```
  (Paired with `08_partV.md` L1 `# PART V THE GYM (Shakedown)` → `# PART V — THE GYM (Shakedown)`.)

### 10. `planning/plan_parts/14_partXI.md` — `R1-cc_1-04`, `R1-cc_1-21`

- **Target file:** `planning/plan_parts/14_partXI.md` (BD-160 L795)
- **Proposal ID:** `R1-cc_1-04`
- **Anchor line (exact):**
  ```markdown
  | BD-160 | 0 | DecisionCards with fixed per-task forecast slots (FE-05) | BD-159 | Missingness independent of candidate; a card without its forecast refuses 707. | e2e refusal |
  ```
- **Replacement text:**
  ```markdown
  | BD-160 | 0 | DecisionCards with fixed per-task forecast slots (FE-05) | BD-159 | Missingness independent of candidate; a card without an entry per declared fixed slot (`FixedSlot`, §10.4) refuses 707 (`Missing` is a legal fill, scored at baseline). | e2e refusal |
  ```

- **Target file:** `planning/plan_parts/14_partXI.md` (§70.2 L62, §70.7 L254, BD-087 L638)
- **Proposal ID:** `R1-cc_1-21`
- **Anchor lines (exact):**
  ```markdown
     evidence digests. A gate that passes its planted defect is SEV-0 for the program (B7; INV-VV-01).
  ```
  ```markdown
  | Gate gaming (E031): gates that cannot fail | two-directional liveness (BD-087); close-reason lint (BD-022) | SEV-0; revoke the gate record; re-run |
  ```
  ```markdown
  | BD-087 | 0 | Two-directional liveness harness (INV-VV-01) | BD-086 | A gate that passes its planted defect reports 601 and is SEV-0; a gate whose honest control fails is reported as broken, not green. Self-test on two toy gates. | gate refusal |
  ```
- **Replacement text:** replace `SEV-0` with `INC0` (§0.1; ADR-008) on all three lines.

### 11. `planning/plan_parts/15_appendices.md` — `R1-cc_1-18`

- **Target file:** `planning/plan_parts/15_appendices.md` (Appendix J L974, L985)
- **Proposal ID:** `R1-cc_1-18`
- **Anchor lines (exact):**
  ```markdown
  | (10) RINs, LCFS, SRE | regime + variance | gross RVO 335–890 | controllable 5–30 [U] | — | compliance year |
  ```
  ```markdown
  - RVO: obligated volume 2.2–2.45 B gal × 14–16% → 335–370M RINs × $1.0–2.4 = $335–890M/yr gross. Wholesale pass-through
  ```
- **Replacement text:**
  ```markdown
  | (10) RINs, LCFS, SRE | regime + variance | gross RVO 311–942 (C076; 335–890 is 15% only) | controllable 5–30 [U] | — | compliance year |
  ```
  ```markdown
  - RVO: obligated volume 2.22–2.45 B gal × 14–16% → 311–392M RINs × $1.0–2.4 = $311–942M/yr gross (C076; C066's $335–890M uses a 15% standard only). Wholesale pass-through
  ```

---

## Assemble Check Output

Command: `cd planning/plan_parts && python3 assemble.py --check-only`

```text
01_part0_partI.md: 735 lines, 1 notes block(s)
02_partII.md: 1086 lines, 1 notes block(s)
03_partIII_a.md: 1122 lines, 1 notes block(s)
04_partIII_b.md: 1058 lines, 1 notes block(s)
05_partIII_c.md: 1223 lines, 1 notes block(s)
06_partIII_d.md: 1103 lines, 1 notes block(s)
07_partIV.md: 1329 lines, 1 notes block(s)
08_partV.md: 1533 lines, 1 notes block(s)
09_partVI.md: 1341 lines, 1 notes block(s)
10_partVII_appI.md: 1878 lines, 1 notes block(s)
11_partVIII.md: 594 lines, 1 notes block(s)
12_partIX.md: 1390 lines, 1 notes block(s)
13_partX.md: 1064 lines, 1 notes block(s)
14_partXI.md: 1096 lines, 1 notes block(s)
15_appendices.md: 1196 lines, 1 notes block(s)
appendix I: moved (361 lines) before Appendix J
renames: Docket→Gazette on 3 lines (10 lines kept for review); RightsSet→RightsLabel ×0
sections found 72; missing []; duplicates []; out-of-order []
appendices ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L']; missing []
parts ['# PART 0', '# PART I', '# PART II', '# PART III', '# PART IV', '# PART V', '# PART VI', '# PART VII', '# PART VIII', '# PART IX', '# PART X', '# PART XI']
total lines 17762, bytes 1606337
```

---

## Agreement Summary

### Wholeheartedly agree
- **Correctness & non-circularity:** `R1-cc_1-01` (breaking the `BatteryId` → `block_key` → `BatteryId` cycle), `R1-cc_1-02` (retiring B2's total order and ≥ 95% win rate in Part X and fixing §36.6's `G-INTEG-04` placement), `R1-cc_1-05` (stopping `DC-REG` control-loop setpoints from being assigned to HSE filings), `R1-cc_1-06` (splitting immutable hashed `Claim<T>` from anchor-evaluated `ClaimView`), `R1-cc_1-07` (`EvidenceFloor` antichain join over incomparable middle classes and non-empty `LaneSet`), `R1-cc_1-14` (IW-27 censoring point and tail bound), `R1-cc_1-15` (G-GYM-05 replicated R = 400 campaigns instead of one Bernoulli draw), `R1-cc_1-16` (removing false by-construction `BL-LP > BL-RAND`), `R1-cc_1-17` (per-family ≥ 95% slot coverage), `R1-agy_1-07` (reconciling incompatible `WorldRunner`/`ActorPort` traits), `R1-agy_1-24` (deterministic Class-8/Class-9 multi-seat wake and `AgentMove` ordering).
- **Single canonical homes & math/scope consistency:** `R1-cc_1-03` (resolving 201/205 collisions via 212/213 and syncing 207/208 keys), `R1-cc_1-04` (unifying `FixedSlot`/`SlotFill` and 707), `R1-cc_1-08` (one seat→class map in §35.2), `R1-cc_1-09` (deduping `WorldIndex` to §25.7), `R1-cc_1-10` (bounding 5-way Shapley attribution to sampled audit periods), `R1-cc_1-11` (NS-12 4-year Company season), `R1-cc_1-12` (W2 per-site token budget for BET-20), `R1-cc_1-13` (C072 6–10 yr Reliability default), `R1-cc_1-18` (C076 $311–942M RVO range), `R1-cc_1-19` (blending δ per gasoline barrel vs crude barrel), `R1-cc_1-21..26` (INC0, 811 settled, §25.4 location, `KnowledgeState`, `Announced`, `HA-NOM-AFFIDAVIT`), `R1-agy_1-25` (unifying `RightsLabel` in `forl-types` S0 / §49.3), `R1-agy_1-30` (Ops seasons at M2 across Parts I/V/VI/III.c), `R1-agy_1-32` (`SimDurationNs` duration spelling).

### Somewhat agree
- **`R1-cc_1-20`:** Relabelling `DERIVATION [U]` on unverified B7 probe numbers to `TOY [U]` is genuinely important to prevent mistaking probe arithmetic for decision-grade derivations; stripping `[R]`/`[A]` shorthand is minor style cleanup.
- **`R1-cc_1-27`:** Fixing `GOAL-04`'s merged `G-GYM-09` alias and `M1 → M3` phase range is useful accuracy cleanup; replacing `G-RESOLVE` with `G-SUB-RESOLVE` is minor alias hygiene.
- **`R1-cc_1-28`:** Adding the em dash to `# PART V THE GYM (Shakedown)` matches `PLAN_SPINE.md` §10 and 10 of 12 other part headings, but was held as a `lead question` to strictly respect the brief's Hard Rule freezing `# PART …` headings verbatim.
- **`R1-agy_1-25` (diff completeness):** Fully agree with the `RightsLabel` unification design, though the review's own diff forgot to update `pub rights: Rights` on `Claim<T>` (§7.2) and `private_no_egress` in NL-7 (§8.4); both were fixed during integration.

### Disagree
- **`R1-agy_1-26` sub-item 2 (`ForecastSlot` canonical home in `08_partV.md` §35.3):** Disagreed and rejected in favour of `R1-cc_1-04`'s `FixedSlot`/`SlotFill` home in `02_partII.md` §10.4 (`forl-gym-contract`), which matches `ForecastRegistration.question` (`Slot(FixedSlotId)`), adds `family: SlotFamilyId` for per-family coverage (`R1-cc_1-17`), and spans both gym and real lanes.
- **`R1-agy_1-26` sub-item 1 (`GapCause` crate home in `forl-unitops`):** Disagreed after checking `12_partIX.md` §60.3 — `forl-recon` owns `GapAttribution` (§27.7) and has no Cargo edge to `forl-unitops`, whereas `ConstraintPassport` does not contain `GapCause`. Kept `ConstraintPassport` in `forl-unitops` (§42.4) and `GapCause` in `forl-recon` (§27.7, matching `R1-cc_1-10`).
- **`R1-agy_1-07` (`SeatAgent::wake` taking `&mut dyn ActorPort`):** Disagreed with passing a mutable `ActorPort` whose `apply_checked` could mutate world state during Class 8 before Class 9 canonical ordering; tightened `SeatAgent::wake` to `port: &dyn ActorPort` (read-only queries during wake; returned `AgentMove` applied sequentially in Class 9).
- **`R1-agy_1-17` on `02_partII.md` §11.2 rows `207`/`208`:** Disagreed with leaving the drifted keys `unbudgeted_unknowns` and `evidence_laundering` in place; took `R1-cc_1-03`'s exact alignment to §60.9 (`uu_term_inadmissible`, `evidence_class_caller_set`).
- **`R1-agy_1-16` on `08_partV.md` L874/877:** Already superseded before this pass (`08_partV.md` already reads `Gazette §30`).
