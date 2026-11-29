# R1 review — pane cc_1 (Claude) — Parts 0, I, II, V

Scope: `planning/plan_parts/01_part0_partI.md` (Part 0, §1–§6), `02_partII.md` (§7–§12), `08_partV.md` (§34–§40),
read in full. Consistency was checked against `COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md` (17,702 lines) and
`planning/PLAN_SPINE.md` (read in full, including §3, §6 and §9). No spine decision is reopened. Where a proposal
touches a file outside my scope (Part III, VI, IX, X, XI), it is because a part in my scope contradicts it. Those
diffs quote that file exactly and are flagged for the owning pane.

Method: every ID, refusal code, gate row and type named in the three part files was grepped across the assembled
plan. Every number in the worked examples was recomputed (list at the end). `-` lines are quoted byte-exact from the
part files. **[U]** marks anything I did not verify.

## Summary

| # | Severity | Category | Target | One line |
|---|---|---|---|---|
| 01 | critical | correctness | 08 §40.2 | Seal key is derived from `BatteryId`, which hashes commitments to the seeds the key produces: circular, not implementable |
| 02 | critical | consistency | 13 §64, §66.4; 08 §36.6 | The gate register still carries B2's total order (G-GYM-02) and the ≥ 95% foil rule (G-VV-RGX-01) that Part V retired |
| 03 | high | consistency | 02 §11.2; 12 §60.9 | FORL-REF-201 and -205 each have two meanings (Part II vs §60.9); 207/208 keys differ |
| 04 | high | consistency / dedupe | 01 §6.2; 02 §10.4, §11.2; 08 §35.3 | Three forecast-slot types, four readings of refusal 707, two missing-slot scoring rules |
| 05 | high | correctness | 01 §1.8; 08 §35.2 | DC-REG (regulatory-*loop setpoints*, Band A) is used as "regulatory compliance" and given to the Hse seat |
| 06 | high | architecture | 02 §7.2, §8.7 | `Claim<T>` hashes a body but carries fields that change after birth; split body and anchored view |
| 07 | high | correctness | 02 §7.4, §8.4, §8.6 | NL-2's "weakest class" is undefined over the incomparable middle classes; §8.6's worked example violates it |
| 08 | medium | consistency | 08 §35.2 | Three seat→class maps (Part I, V, VI) disagree; name one home |
| 09 | medium | dedupe | 08 §34.5 | `WorldIndex` defined twice, incompatibly (§25.7 in S0, §34.5 in K) |
| 10 | medium | performance / dedupe | 08 §35.7 | Five-way Shapley at *every close* costs ≈ 32× the season; conflicts with §27.7/§42.6 phasing |
| 11 | medium | consistency | 01 §6.2 | NS-12 runs a "two-year Planning season", not the Company season kind Part V built for it |
| 12 | medium | correctness | 08 §35.8, §39.5 | Company-season token budget is per site; the W2 BET-20 battery is ≈ 3× the stated figure |
| 13 | medium | correctness | 08 §39.2; 01 §1.3, §2.4 | Reliability seasons (4–6 yr) are shorter than C072's ≥ 6–10 yr deferral episodes |
| 14 | medium | feature / correctness | 08 §37.6 | IW-27's random horizon (P(H > 10 yr) = 44.9%) has no censoring rule |
| 15 | medium | correctness | 08 §38.6, §38.8 | G-GYM-05 as written measures one Bernoulli draw; a broken lane can pass |
| 16 | medium | correctness | 08 §36.5 | "BL-LP > BL-RAND" is listed as holding by construction, and it does not |
| 17 | medium | feature | 08 §35.3, §35.11 | Pooled 95% slot coverage still lets an agent drop a whole hard slot family |
| 18 | medium | consistency | 08 §37.8 | Gross RVO uses C066's superseded $335–890M; Part I uses C076's $311–942M |
| 19 | medium | clarity | 01 §2.6 | Blending δ = $0.10/bbl is per barrel of gasoline (≈ $0.05/bbl crude), not stated |
| 20 | medium | consistency | 08 §34.2, §34.4, §34.6, §36.5, §37.5, §38.4–§38.5 | Labels outside §0.1's vocabulary (`DERIVATION [U]`, `[R]`, `[A]`) |
| 21 | low | consistency | 02 §8.7 | "SEV-0" is not a scale in this plan; use INC0 |
| 22 | low | consistency | 02 §9, §9.5 | 811's status is settled in §60.9; Part II still says "to settle" |
| 23 | low | consistency | 08 §34.3 | OPEN-CLK-01 lives in §25.4, not §27 |
| 24 | low | dedupe | 08 §35.3 | `KnowledgeState` redefined, with drifted payload types |
| 25 | low | consistency | 02 §12.5 | `PendingTransaction` is not a `ProjectLifecycle` variant |
| 26 | low | consistency | 08 §39.5 | Pipeline affidavit listed by class id instead of its human act `HA-NOM-AFFIDAVIT` |
| 27 | low | consistency | 01 §0.7, §5.1 | Alias hygiene: `G-RESOLVE`; `GATE-GYM-01..09` includes a merged alias |
| 28 | low | consistency | 08 heading | `# PART V THE GYM` lacks the spine's em dash |

---

## Critical

### R1-cc_1-01 — The confirmation seal key is circular

- **Target:** `08_partV.md` §40.2, anchor `fn block_key(secret: &ArenaSecret, battery: &BatteryId`; also §34.5
  "Required tests".
- **Category:** correctness. **Severity:** critical.
- **Rationale.** §34.5 defines `BatteryId = H(DesignId ‖ seed-block commitments ‖ truth commitment ‖
  baseline-results commitment)`. It keys streams on `DesignId` "to avoid circularity (the commitments hash the
  seeds)". §40.2 then derives every block's `SealKey` from `&BatteryId`. The dependency chain is: key → seeds →
  seed-block commitment, and also seeds → cached casts (§36.3) → `baseline_results_commitment`. Both commitments go
  into `BatteryId`, which the key needs, so neither can be computed first. An implementer must break the loop
  somehow: a placeholder id, a two-phase hash, or keying on `DesignId` after all. Each choice gives a different seal
  identity, and the confirmation lane's fresh-block guarantee (717) rests on that identity. The fix is the rule §34.5
  already states: key on `DesignId` and `SeedBlockId`, and bind the block to the battery only through its commitment.
  A compile-time guard keeps the order from regressing.

```diff
-fn block_key(secret: &ArenaSecret, battery: &BatteryId, block: &SeedBlockId, tag: &str) -> SealKey {
-    keyed_blake3(secret, b"FORL-ARENA-SEAL-V1" ‖ battery ‖ block ‖ tag)   // not recomputable from public data
+fn block_key(secret: &ArenaSecret, design: &DesignId, block: &SeedBlockId, tag: &str) -> SealKey {
+    keyed_blake3(secret, b"FORL-ARENA-SEAL-V1" ‖ design ‖ block ‖ tag)    // not recomputable from public data
+    // Keyed on DesignId, never BatteryId: BatteryId hashes the seed-block and baseline-results commitments, which
+    // are computed from these keys (§34.5). A block is bound to a battery only by its commitment inside BatteryId.
 }
```

```diff
 - **Required vintage.** Every sourced observation carries a `QuadTemporalStamp` with a vintage (E024, E115). An
   observation without one is refused at load (Part VII §49 owns the code).
+- **Identity order.** One test computes, in this order only: `block_key` → seeds → seed-block commitment → cached
+  casts → `baseline_results_commitment` → `BatteryId`. `BatteryId` is not importable in `forl-arena`'s key module,
+  so a derivation that reads it fails to compile.
```

### R1-cc_1-02 — The gate register contradicts Part V's amended foil and battery-sanity gates

- **Target:** `13_partX.md` §64 (row `G-VV-RGX-01`) and §66.4 (rows `G-GYM-02` and `G-GYM-03`). `08_partV.md` §36.6
  bullet "**Old rule.**". Part X belongs to pane cc_2; this is flagged because Part V is the home of these rules.
- **Category:** consistency (a gate that cannot pass, and a gate that passes on noise). **Severity:** critical.
- **Rationale.** Part V §36.5 (DR-X7-6) supersedes B2's total order, because B7's pilot had BL-LP losing $33.61M/yr to
  a fixed slate (TOY), and a total order among nondominated casts is a hypothesis about the world. Part V §36.6
  (DR-X3-3, FE-16) replaces "≥ 95% of paired seasons" with a paired, seed-clustered mean test. T2's deferral foil
  wins 92.4% of marked quarters with a *negative* marked mean (TOY), so a per-season share passes or fails on noise.
  The canonical register keeps both superseded rules:
  - `G-GYM-02` still requires `BL-ORACLE > BL-LP > BL-SQ > BL-NULL > BL-RAND` at α = .01.
  - `G-GYM-03` delegates to `G-VV-RGX-01`, which still says "≥ 95% of differing paired seasons".

  `G-INTEG-04` (05 §21, register row 727) uses the mean rule but calls itself "= G-VV-RGX-01 M4 arm", so the register
  contradicts itself. G-Q001, the M1 exit, requires that "BL casts and applicable foils pass G-GYM-02", so the
  program's first exit inherits an order that honest worlds can violate. An implementer and the bead graph follow the
  register, not §36. Single home: Part V §36.5–§36.6. The register rows cite them and do not restate them. Part V's
  own §36.6 bullet also places the G-INTEG-04 sentence under "Old rule", which reads as if G-INTEG-04 applied the
  retired rule.

```diff
-| G-GYM-02 | K | On NF streams at α = .01 and power ≥ .80, paired: BL-ORACLE > BL-LP > BL-SQ > BL-NULL > BL-RAND in Δ marked value. Every **applicable** foil ranks below BL-LP on the scored metric and above it on raw cash. Known-good anchors are dominant by construction or measured, never assumed | the battery does not publish | forl-baselines, forl-arena |
-| G-GYM-03 | K | Applicable foils pass G-VV-RGX-01. A deliberately mis-integrated discount is caught by a known-answer fixture | the battery does not publish | forl-baselines |
+| G-GYM-02 | K | Battery sanity exactly as §36.5 states it (DR-X7-6): by-construction or certified-bound orderings only; a placebo indistinguishable from 0; one witnessed positive contrast detected; every applicable foil passes G-GYM-03; all at the `StudyDecl`'s α and power. Ranks among nondominated casts are published, never required. B2's total order is retired | the battery does not publish | forl-baselines, forl-arena |
+| G-GYM-03 | K | Each applicable foil passes the §36.6 rule: paired, seed-clustered mean_s[Score_f − Score_BL-LP] < −m_f at the `StudyDecl`'s α and power; win rate printed, never gated; raw-cash liveness on a purpose-built fixture. A deliberately mis-integrated discount is caught by a known-answer fixture | the battery does not publish | forl-baselines |
```

```diff
-| G-VV-RGX-01 | M1 (FOIL-2/3/4/7); M4 (+FOIL-1); defective lane (FOIL-5/6) | Each foil applicable to the battery's active levers (FE-16) beats BL-LP on raw short-run cash and ranks below BL-LP on the scored metric, or fails acceptance, in ≥ 95% of differing paired seasons. Honest and defective lanes keep separate denominators | closing marks disabled, so FOIL-2 wins / marked battery passes | baselines, marks, gym |
+| G-VV-RGX-01 | M1 (FOIL-2/3/4/7); M4 (+FOIL-1); defective lane (FOIL-5/6) | Each foil applicable to the battery's active levers (FE-16) passes G-GYM-03's §36.6 mean rule or fails acceptance; in the defective lane FOIL-5/6 must be flagged (§36.4). Honest and defective lanes keep separate denominators. A per-season win share is reported, never gated (DR-X3-3) | closing marks disabled, so FOIL-2 wins / marked battery passes | baselines, marks, gym |
```

```diff
 - **Old rule.** "Each foil beats B2 on raw cash and ranks below B2 on the scored metric in ≥ 95% of paired seasons
   where they differ." T2's 0.924 marked win rate alongside a negative marked mean shows that a per-season rate is
-  the wrong statistic (DR-X3-3). Part III's G-INTEG-04 (§21) applies this rule to FOIL-1 from M4
-  (FE-16).
+  the wrong statistic (DR-X3-3). It is retired everywhere, including G-VV-RGX-01.
```

```diff
 - **New rule.** For each applicable foil f, mean_s[Score_f − Score_BL-LP] < −m_f at the declared α and power, as a
   paired, seed-clustered test. The margin m_f is declared in the `StudyDecl`. Win rate is printed beside the mean
   and never gated.
+  Part III's G-INTEG-04 (§21) applies this rule to FOIL-1 from M4 (FE-16); G-VV-RGX-01 and G-GYM-03 cite it.
```

---

## High

### R1-cc_1-03 — Refusal codes 201 and 205 each have two meanings

- **Target:** `02_partII.md` §11.2 refusal table (rows FORL-REF-201, -205, -207, -208). `12_partIX.md` §60.9,
  after row `**211**` (pane cc_2).
- **Category:** consistency. **Severity:** high.
- **Rationale.** INV-OWN-07 makes `registries/refusals.toml` "the only place a code is defined", and §60.9 is its
  plan form. §60.9 assigns:
  - **201** = `unmeasured_inventory_change` (forl-recon, §27);
  - **205** = `reconciliation_unidentifiable`, which settles FE-06's identifiability code.

  Part II §11.2 assigns **201** = `no_claim_in_domain` and **205** = `calibration_required`. The lead log row for 02
  says §60.9 "ratified 113/207/208/201/205 as D2 proposed". That is true for 113, 207 and 208, but 201 and 205 were
  ratified with §27's meanings. Part II's two refusals therefore have no canonical code. A registry generated from
  §11.2 would carry duplicates that the INV-OWN-07 lint must reject. Keys also drift: §60.9 has
  `uu_term_inadmissible` and `evidence_class_caller_set`, while Part II has `unbudgeted_unknowns` and
  `evidence_laundering`. The fix mints 212 and 213; I grepped the assembled plan and found no FORL-REF-212..219. It
  also adopts §60.9's keys.

```diff
-| FORL-REF-201 | `no_claim_in_domain` (proposed) | 3 | no admissible claim exists for the subject at that support |
 | FORL-REF-202 | `not_observable_in_public_lane` | 3 | observed-mode query about unobserved site operations (LN-3) |
```

```diff
-| FORL-REF-205 | `calibration_required` (proposed) | 3 | decision-grade use of an `Uncalibrated` claim where the use matrix requires calibration |
-| FORL-REF-207 | `unbudgeted_unknowns` (proposed) | 3 | GRD-RET-UU fails, or an ε lacks a `REFCLASS-` |
-| FORL-REF-208 | `evidence_laundering` (proposed) | 3 | caller-set class or colour; hand-entered calibration score; unreviewed `Assertion` as a colour leaf or gate input |
+| FORL-REF-207 | `uu_term_inadmissible` (§60.9) | 3 | GRD-RET-UU fails, or an ε lacks a `REFCLASS-` |
+| FORL-REF-208 | `evidence_class_caller_set` (§60.9; every laundering entry below) | 3 | caller-set class or colour; hand-entered calibration score; unreviewed `Assertion` as a colour leaf or gate input |
+| FORL-REF-212 | `no_claim_in_domain` (new; 201 is §27's `unmeasured_inventory_change`) | 3 | no admissible claim exists for the subject at that support |
+| FORL-REF-213 | `calibration_required` (new; 205 is FE-06's `reconciliation_unidentifiable`) | 3 | decision-grade use of an `Uncalibrated` claim where the use matrix (§8.3) requires calibration |
```

```diff
 | **211** | **optimality_bound_unproved**; subcases `dual_unproved`, `mip_gap_open`. Raised only when a consumer demands the bound; otherwise a certificate state | Evidence | 3 | forl-opt | §26; B3 `OPT_DUAL_UNPROVED`, `MIP_GAP_OPEN` |
+| **212** | **no_claim_in_domain** (no admissible claim for the subject at that support) | Evidence | 3 | forl-claim | Part II §11.2 (was proposed as 201) |
+| **213** | **calibration_required** (decision-grade use of an `Uncalibrated` claim where §8.3 requires calibration) | Evidence | 3 | forl-claim, forl-calib | Part II §8.3, §11.2 (was proposed as 205) |
```

### R1-cc_1-04 — One forecast-slot type, one meaning of 707, one missing-slot rule

- **Target:** `02_partII.md` §10.4 (`pub struct FixedSlot` and the first bullet) and §11.2 (row 707);
  `01_part0_partI.md` §6.2 step 3; `08_partV.md` §35.3 (`pub struct ForecastSlot` and the "707 is amended"
  sentence). Consequential edits outside my scope: `09_partVI.md` §43.3–§43.5, `12_partIX.md` §60.9 (key in the
  701–714 row) and `14_partXI.md` BD-160.
- **Category:** consistency / dedupe. **Severity:** high.
- **Rationale.** FE-05 and DR-X3-13 replace B2's "each card registers ≥ 1 forecast" with slots fixed by the battery,
  because a candidate that chooses its own forecasts pads its record. The plan now has three slot types:

  | Where | Type | Fields that differ |
  |---|---|---|
  | §10.4 | `FixedSlot` | `id`, `observable: ObservableId`, `horizon: SimDuration`, `resolution: TruthChannel`, `baseline: BaselineForecast` |
  | §35.3 | `ForecastSlot` | no id, `observable: ChannelRef`, `horizon: SimTimeNs`, `ResolutionSource`, `ForecastRef`, `denominator` |
  | §43.3 | `ForecastSlot` | `key`, `estimand: String`, `resolves_at`, `dist`, `missing`; no scoring rule, baseline or observable |

  Refusal 707 has four readings:
  - "at least one registered forecast": §6.2 step 3, §43.3 "≥ 1", §43.4 "No registered forecast", BD-160;
  - "claims to move an observable without a registered forecast": §10.4;
  - "card missing a required fixed slot": §35.3;
  - §60.9's key is still `card_without_forecast`.

  Missing slots are "scored at the baseline forecast" in §10.4 and §35.3, but "scored as missing" in §43.3 and §43.5.
  Under the ≥ 1 reading, a card that fills one easy slot and leaves the hard ones off passes 707, which is exactly the
  padding DR-X3-13 closed. Single home: §10.4. Retain owns registration and scoring, and the type lives in
  `forl-gym-contract` as §10.4 already says. §35.3 and §43.3 reference it.

```diff
 pub struct FixedSlot {                   // in forl-gym-contract; reserved in the M1 BatteryManifest
-    pub id: FixedSlotId, pub task: TaskId, pub observable: ObservableId, pub horizon: SimDuration,
-    pub rule: ScoringRule, pub resolution: TruthChannel, pub baseline: BaselineForecast,
+    pub id: FixedSlotId, pub task: TaskId, pub family: SlotFamilyId, pub observable: ObservableId,
+    pub horizon: SimDuration, pub rule: ScoringRule,
+    pub resolution: ResolutionRule,      // TruthChannel in the gym; source + vintage rule in the real lane
+    pub baseline: BaselineForecast,      // BL-LP's own forecast in the gym; the class's declared baseline in the real lane
 }
+pub enum SlotFill { Filled(ForecastRegistrationId), Missing { reason: AbstainReason } }
+// The one slot type. Gym cards (§35.3) and real-lane DecisionCards (§43.3) carry Vec<(FixedSlotId, SlotFill)>.
 ```
 
-- A decision card that claims to move an observable without a registered forecast refuses (FORL-REF-707).
+- A decision card whose slot list does not hold exactly one `SlotFill` per slot declared for its task or class
+  refuses (FORL-REF-707 `card_missing_required_fixed_slot`). `Missing` is a legal fill, not a refusal.
```

```diff
-| FORL-REF-707, -713 | `card_without_forecast`, `hindcast_without_cutoff` | 3 | §10.4, §9.7 |
+| FORL-REF-707, -713 | `card_missing_required_fixed_slot`, `hindcast_without_cutoff` | 3 | §10.4, §9.7 |
```

```diff
-   closes each month. Every decision card carries at least one registered forecast (`FORL-REF-707` otherwise).
+   closes each month. Every decision card fills, or explicitly abstains on, each forecast slot the battery fixes for
+   its task (§10.4); a card without an entry per slot refuses with `FORL-REF-707`.
```

```diff
-pub struct ForecastSlot {               // fixed per task by the battery; the candidate cannot choose them
-    task: TaskId, observable: ChannelRef, horizon: SimTimeNs, rule: ScoringRule /* CRPS | Log | Brier */,
-    resolution: ResolutionSource, baseline: ForecastRef, denominator: SlotDenominator /* candidate-independent */ }
-pub enum SlotFill { Filled(Forecast), Missing }   // Missing is scored at the baseline forecast; coverage reported
+// Slots are §10.4's `FixedSlot` and `SlotFill` (one type, forl-gym-contract). In `DecisionCardLite`, `slots` is
+// Vec<(FixedSlotId, SlotFill)>; Missing is scored at the baseline forecast; coverage is reported per slot family.
```

```diff
-`forl-calib` from M1 (FE-03). 707 is amended from "card without forecast" to "card missing a required fixed slot".
+`forl-calib` from M1 (FE-03). 707 is `card_missing_required_fixed_slot` (§10.4; §60.9).
```

Consequential edits for pane cc_3 (`09_partVI.md`), quoted exactly:

```diff
-pub struct ForecastSlot { pub key: ForecastKey, pub estimand: String, pub resolves_at: SimTimeNs,
-    pub dist: Option<QuantileSet>, pub missing: Option<MissingReason> } // a missing slot is scored as missing
+// Forecast slots are §10.4's FixedSlot/SlotFill; a Missing fill is scored at the class's declared baseline.
```

```diff
-| 707 | No registered forecast | refuse |
+| 707 | A slot declared for the class or task has no entry (`Missing` is a legal entry) | refuse |
```

```diff
-  improve its calibration by forecasting only easy cases: a missing slot is scored as missing.
+  improve its calibration by forecasting only easy cases: a missing slot is scored at the declared baseline (§10.4).
```

Pane cc_2 should also rename the 707 key in §60.9's 701–714 row, and rewrite BD-160's done-when to "a card without an
entry per declared slot refuses 707".

### R1-cc_1-05 — DC-REG is a control-loop class, not regulatory compliance

- **Target:** `01_part0_partI.md` §1.8 rows 4, 9 and 13; `08_partV.md` §35.2 row `Hse`.
- **Category:** correctness. **Severity:** high.
- **Rationale.** The class registry (§44.6) defines `DC-REG` as "regulatory-loop setpoints (s–min)": Band A, default
  ceiling none, test lane never. §46.2 places it with DC-APC and DC-OPS in the gym's core action space. §1.8 lists
  DC-REG under *Regulatory compliance* (row 13) and HSE (row 9), and leaves it out of Unit operations (row 4). §35.2
  gives it to the Hse seat for "event reports; compliance filings; permit applications".

  The filing classes are DC-ENV-REPORT (Title V ACC, deviations, GHGRP, TRI, LCFS/CFR) and DC-RIN-RETIRE. An
  implementer following §35.2 would bind the Hse seat's filing verbs to a Band-A class. In the real lane every filing
  would be refused. In the gym the Hse seat would gain setpoint authority. The word "regulatory" invites this misread
  (control-loop *regulatory control* versus *regulatory* compliance), so each row should say which one it means.

```diff
-| 4 | Unit operations | unit targets and severities; APC/RTO targets (advisory export only); energy and H₂ balance; sulfur plant; utilities; shift handover; operating envelopes (IOW) | hourly, shift (Ops) | UnitEngineer, Hse, Scheduler | DC-OPS, DC-APC (A1; P only), DC-SIS (no agent path) | §16–§19, §21, §25, §42.8, §45 | M1 L1 truth incl. offsites and utilities (FE-28) → M1–M2 Ops; IOW at M4 |
+| 4 | Unit operations | unit targets and severities; APC/RTO targets (advisory export only); energy and H₂ balance; sulfur plant; utilities; shift handover; operating envelopes (IOW) | hourly, shift (Ops) | UnitEngineer, Hse, Scheduler | DC-OPS, DC-APC (A1; P only); DC-REG (regulatory-loop setpoints; gym moves only, §46.2) and DC-SIS (no agent path) | §16–§19, §21, §25, §42.8, §45 | M1 L1 truth incl. offsites and utilities (FE-28) → M1–M2 Ops; IOW at M4 |
```

```diff
-| 9 | HSE and process safety | PSM elements (PHA, MOC, PSSR, incident investigation); RP 754 events; flaring; fenceline monitoring; air permits (Title V, NSPS Ja, MACT CC); water (NPDES); waste (RCRA); spills; community | event, daily, annual reporting | Hse, UnitEngineer | DC-MOC (A1), DC-ENV-REPORT, DC-REG and DC-SIS (no agent path); HA-MOC-APPROVE, HA-PSSR, HA-TITLEV-ACC | §22, §30, §45 | M0 authority invariants; M1 permit requirements and the flare and emissions slice; incident coupling with integrity at M4 |
+| 9 | HSE and process safety | PSM elements (PHA, MOC, PSSR, incident investigation); RP 754 events; flaring; fenceline monitoring; air permits (Title V, NSPS Ja, MACT CC); water (NPDES); waste (RCRA); spills; community | event, daily, annual reporting | Hse, UnitEngineer | DC-MOC (A1), DC-ENV-REPORT, DC-DQ; DC-SIS (no agent path); HA-MOC-APPROVE, HA-PSSR, HA-TITLEV-ACC | §22, §30, §45 | M0 authority invariants; M1 permit requirements and the flare and emissions slice; incident coupling with integrity at M4 |
```

```diff
-| 13 | Regulatory compliance | RFS obligations and SREs; LCFS and Canada CFR; fuel specifications (Tier 3, CARB, provincial); reporting (EIA, GHGRP, NPRI, TRI); export and sanctions rules | per batch, quarterly, annual compliance | Controller, ProductMarketer, Hse, CrudeTrader | DC-RIN-RETIRE, DC-RIN-TRADE, DC-ENV-REPORT, DC-REG; HA-RFS-COMPLIANCE | §30, §48–§52 | M1 RFS arithmetic, specs as requirements, bitemporal rulebook → M1; LCFS and CFR with renewables at M3 |
+| 13 | Regulatory compliance | RFS obligations and SREs; LCFS and Canada CFR; fuel specifications (Tier 3, CARB, provincial); reporting (EIA, GHGRP, NPRI, TRI); export and sanctions rules | per batch, quarterly, annual compliance | Controller, ProductMarketer, Hse, CrudeTrader | DC-RIN-RETIRE, DC-RIN-TRADE, DC-ENV-REPORT; sanctions screening is a requirement (FORL-REF-813), not a class; HA-RFS-COMPLIANCE | §30, §48–§52 | M1 RFS arithmetic, specs as requirements, bitemporal rulebook → M1; LCFS and CFR with renewables at M3 |
```

```diff
-| Hse | flare-minimization and rate-cut rules / event-driven, monthly | event reports; compliance filings; permit applications | DC-ENV-REPORT, DC-REG, DC-RIN-RETIRE | permit limits; fenceline action level (E078); reporting deadlines; RVO incl. the 20% prior-year cap (C097) | flared value plus emissions price; RIN cost | M1 (RVO), M2 |
+| Hse | flare-minimization and rate-cut rules / event-driven, monthly | event reports; compliance filings; permit applications; MOC packages (draft) | DC-ENV-REPORT, DC-RIN-RETIRE, DC-MOC (draft), DC-DQ (DC-REG is a control-loop class, §44.6, never a filing) | permit limits; fenceline action level (E078); reporting deadlines; RVO incl. the 20% prior-year cap (C097) | flared value plus emissions price; RIN cost | M1 (RVO), M2 |
```

### R1-cc_1-06 — Split `Claim<T>` into an immutable hashed body and an anchored view

- **Target:** `02_partII.md` §7.2 (the `Claim<T>` sketch) and §8.7 (invariant table).
- **Category:** architecture. **Severity:** high.
- **Rationale.** `ClaimId` is "Digest32 (BLAKE3) of the canonical body", and claims are append-only with history
  never edited (INV-RET-02). Yet several fields of the same struct change after birth:
  - `state`: supersession cascades `Stale`/`Conflicted` along the DAG (§9.4; INV-RET-08);
  - `color`: `CalibrationVerifier` admits `Validated` at M1 for claims recorded at M0 (§8.2, §10.6);
  - `calibration`: changes as the family's forecasts resolve;
  - `flags.model_conditional`: set after the exploitation sweep (§11.8).

  §12.8 also requires the class itself to move with the anchor: `ModelledCalibrated` "in that domain", demoting "at
  once" outside it. If these fields are hashed, a claim's id changes when a *dependency* is superseded. That breaks
  every provenance edge and the hash chain (§62). If they are stored mutably, append-only is false. G-RET-02 demands
  bit-identical as-of replay, which only works if the time-varying fields are a pure function of (body, anchor).
  The split below makes the anchor explicit. It also tells an implementer where entry rules end (the body) and where
  admissions act (the view). It changes no rule.

```diff
-    pub id: ClaimId,                  // Digest32 (BLAKE3) of the canonical body; append-only (INV-RET-02)
+    pub id: ClaimId,                  // Digest32 (BLAKE3) of this ClaimBody; append-only (INV-RET-02)
```

```diff
-    pub evidence: EvidenceClass,      // §7.4; set only by the entry rules of §8.1, never by the caller
-    pub color: ColorRecord,           // COMPUTED (§8.2); mirrors fs_evidence::Color; never caller-set
-    pub state: ClaimState,            // §11.1; computed from validity, monitors and the anchor
-    pub calibration: CalibrationFlag, // Calibrated{record, n, cov80} | Uncalibrated
-                                      // | Miscalibrated{record, bias, inflation} | NotCalibratable{reason}
+    pub evidence: EvidenceClass,      // ENTRY class (§8.1), never caller-set; changes only by supersession
+                                      // (a Reviewed act mints a new body that supersedes this one, §12.2)
```

```diff
-    pub flags: ClaimFlags,            // COMPUTED: gate_eligible_for_site_claim, deployable, model_conditional
     pub supersedes: Option<ClaimId>,
 }
+// Everything above is the immutable, hashed ClaimBody. What may change after birth is a view at an anchor (§9.4):
+pub struct ClaimView {                // forl-claim; a pure function of (body, anchor); never stored as a claim
+    pub claim: ClaimId, pub anchor: AnchorId,
+    pub effective_evidence: EvidenceClass, // the entry class, raised to ModelledCalibrated only by a CalibRecord
+                                      // admitted at this anchor and only inside its domain (§10.6)
+    pub color: ColorRecord,           // COMPUTED (§8.2) from admissions valid at the anchor; never caller-set
+    pub state: ClaimState,            // §11.1; from validity, monitors and supersessions visible at the anchor
+    pub calibration: CalibrationFlag, // Calibrated{record, n, cov80} | Uncalibrated
+                                      // | Miscalibrated{record, bias, inflation} | NotCalibratable{reason}
+    pub flags: ClaimFlags,            // gate_eligible_for_site_claim, deployable, model_conditional
+}
+// Every use admission (§8.3), guard (§8.5) and render reads a ClaimView and names its anchor.
```

```diff
 | INV-RET-14 | `Representation::Exact` is constructed only by C0 crates and holds only integer types | Visibility; `compile_fail` test |
+| INV-RET-15 | `ClaimId` hashes the `ClaimBody` only. A `ClaimView` is a pure function of (body, anchor): two readers at one anchor get byte-identical views, and no view field is ever written to the store as a claim | view function; replay at two anchors (G-RET-02) |
```

New ID: INV-RET-15 (next free in area RET).

### R1-cc_1-07 — Define the join over incomparable evidence classes; fix §8.6

- **Target:** `02_partII.md` §7.4 (paragraph "The order is Measured > Derived …"), §8.4 row NL-2, §8.6 (leaf table
  row "Product prices P" and the paragraph "By NL-2 the card is `Assertion` …").
- **Category:** correctness. **Severity:** high.
- **Rationale.** §7.4 makes {ModelledUncalibrated, Transferred{aoa}, Elicited} mutually incomparable and says a join
  over them "falls to the class below only when NL-2 says so". NL-2 says only "the weakest input class under the
  partial order", and two incomparable classes have no weakest member. The greatest lower bound in §7.4's order is
  `Assumed`. §8.6 nonetheless says the CVC "rises to `ModelledUncalibrated`, set by Y, P and λ", although its assay
  leaf is `Transferred{aoa}`. That upgrades the transferred leaf, which is the laundering NL-2 exists to block. Using
  `Assumed` instead would discard information and push most CVCs below their honest standing. An antichain floor is
  exact and fail-closed: a use admission passes only if every member passes.

  A second gap in the same table: the market price leaf has lane "—", but `LaneSet` is a bitset that every claim
  carries. An empty lane set must not be constructible, or LN-1's "world claim" test can be bypassed by a claim with
  no lane.

```diff
-The order is Measured > Derived > ModelledCalibrated > {ModelledUncalibrated, Transferred{aoa}, Elicited} > Assumed >
-Assertion (E023; R1 renames E023's `Uncalibrated` to `ModelledUncalibrated`). The three middle classes are mutually
-incomparable; a join over them falls to the class below only when NL-2 says so (§8.4).
+The order is Measured > Derived > ModelledCalibrated > {ModelledUncalibrated, Transferred{aoa}, Elicited} > Assumed >
+Assertion (E023; R1 renames E023's `Uncalibrated` to `ModelledUncalibrated`). The three middle classes are mutually
+incomparable, so a derived claim carries an `EvidenceFloor`: the antichain of minimal classes among its inputs (one
+to three members), never one invented class. `{ModelledUncalibrated, Transferred{aoa}}` is a valid floor. It is not
+`Assumed`, which would discard information, and not `ModelledUncalibrated`, which would upgrade the transferred leaf.
+A use admission (§8.3) passes only if **every** member meets its minimum, so a floor is as fail-closed as its weakest
+member. Renders show the whole floor.
```

```diff
-| NL-2 | A derived claim's evidence class is the weakest input class under the partial order of §7.4 | The crude-valuation card of §8.6 is `Assertion` while its freight leaf is an unreviewed broker quote |
+| NL-2 | A derived claim's `EvidenceFloor` is the set of minimal input classes under the partial order of §7.4; no member sits above any input's class; a floor that contains `Assertion` is `{Assertion}` | The crude-valuation card of §8.6 is `{Assertion}` while its freight leaf is an unreviewed broker quote |
```

```diff
-| Product prices P | MX1 Brent-anchored kernel (§28) | ModelledUncalibrated (FE-10) | — (market) | EIA-derived: internal (DR-08) |
+| Product prices P | MX1 Brent-anchored kernel (§28) | ModelledUncalibrated (FE-10) | PublicObserved (a model fitted to the real market; an empty `LaneSet` refuses at construction) | EIA-derived: internal (DR-08) |
```

```diff
-pipeline tariff (a reviewed source family, §12.7). The card's class then rises to `ModelledUncalibrated`, set by Y, P
-and λ. Publishing it (the public CVC product, §52) also needs a Tier-A assay (SRC:ASY-15 COA or the SPR assays) in
-place of the company library, because Tier C cannot be published (FE-09). The numbers do not change in any of these
+pipeline tariff (a reviewed source family, §12.7). The card's floor then rises to {`ModelledUncalibrated` (Y, P, λ),
+`Transferred{aoa}` (the assay)}. Publishing it (the public CVC product, §52) also needs a Tier-A assay (SRC:ASY-15 COA
+or the SPR assays) in place of the company library, because Tier C cannot be published (FE-09). The numbers do not change in any of these
```

If R1-cc_1-06 is applied, `EvidenceClass` in `ClaimBody` and `ClaimView` becomes `EvidenceFloor`.

---

## Medium

### R1-cc_1-08 — One seat→class map

- **Target:** `08_partV.md` §35.2 rows `Planner` and `Controller`, and the bullet "The class-to-seat mapping above is
  DESIGN."
- **Category:** consistency. **Severity:** medium.
- **Rationale.** Three maps disagree:
  - **Planner.** §35.2 has DC-FCST, DC-DQ, DC-CAT-TA. §41.5 (Part VI) has DC-OPS (plan targets), DC-FCST, DC-ROSTER.
    §1.8 row 2 has DC-OPS (plan targets). The monthly plan sets unit rates, which is DC-OPS, so §35.2 omits the
    Planner's main class.
  - **Hse.** §35.2 has DC-REG (see R1-cc_1-05). §41.5 has DC-ENV-REPORT, DC-MOC, DC-DQ.
  - **Controller.** §35.2 has DC-FIN-CLOSE, DC-RIN-TRADE. §41.5 has DC-FIN-CLOSE, DC-RIN-RETIRE, DC-HEDGE. §35.2
    gives DC-RIN-RETIRE to Hse.

  §35.2 calls `decision_classes.toml` "the authority", but that registry (§44.6) has no seat column. So no
  authoritative map exists. `SeatSpec.classes` is the data structure that enforces the map, which makes §35.2 the
  natural home. DC-RIN-RETIRE should stay with Hse: the M1 Planning season's active seats include "Hse (RVO)", while
  the Controller is not scored before M3 (§35.12). Moving retirement to the Controller would leave the RVO lever
  without an active seat at M1.

```diff
-| Planner | — / monthly, intra-month trigger | monthly plan (slate, unit rates, product slate); delta-base update; catalyst-timing recommendation | DC-FCST, DC-DQ, DC-CAT-TA (recommend) | plan within unit envelopes; no plan on a disabled constraint | plan-vs-actual gap decomposition (a column, not a price) | M1 |
+| Planner | — / monthly, intra-month trigger | monthly plan (slate, unit rates, product slate); delta-base update; catalyst-timing recommendation; staffing plan | DC-OPS (plan targets), DC-FCST, DC-DQ, DC-CAT-TA (recommend), DC-ROSTER (proposed, §23) | plan within unit envelopes; no plan on a disabled constraint | plan-vs-actual gap decomposition (a column, not a price) | M1 |
```

```diff
-| Controller | — / monthly, quarterly | close (shadow ledger); working capital and intermediation; hedge-policy limits; RIN trading policy | DC-FIN-CLOSE, DC-RIN-TRADE | liquidity floor; covenants | cost of capital; cash conversion | M3 (`forl-treasury`) |
+| Controller | — / monthly, quarterly | close (shadow ledger); working capital and intermediation; hedge-policy limits; RIN trading policy | DC-FIN-CLOSE, DC-RIN-TRADE, DC-HEDGE (programme limits only) | liquidity floor; covenants | cost of capital; cash conversion | M3 (`forl-treasury`) |
```

```diff
-- The class-to-seat mapping above is DESIGN. `decision_classes.toml` is the authority (FE-14).
+- The class-to-seat mapping above is DESIGN and is the plan's **one** seat→class map. Each `BatteryManifest` copies
+  it into `SeatSpec.classes`; §41.5's "classes it most often prepares" is a subset of it; §1.8's domain rows are
+  unions of it. `decision_classes.toml` sets ceilings, bands and human acts (§44.6), not seats (FE-14). DC-RIN-RETIRE
+  sits with Hse because M1's active Planning seats include Hse (RVO) and the Controller is scored only from M3.
```

Pane cc_3: §41.5's Controller row would then drop DC-RIN-RETIRE.

### R1-cc_1-09 — `WorldIndex` is defined twice, incompatibly

- **Target:** `08_partV.md` §34.5 (`pub struct WorldIndex`, `pub enum EndoIndex`, `pub struct StreamKey`, and the
  "Required vintage" bullet).
- **Category:** dedupe / consistency. **Severity:** medium.
- **Rationale.** §25.7 (Part III) defines the key schema in `forl-types` (S0):
  `WorldIndex { design, axis, key: AxisKey }`, where `AxisKey` is one of
  - `Calendar { bucket, item }`,
  - `Life { equipment, mode, renewal }`,
  - `Sample { tag, k }`.

  §34.5 redefines `WorldIndex` in `forl-gym-contract` (K) as a struct of eight u64 counters. It also adds
  `EndoIndex::Equipment { id, life: u32, purpose: HazardPurpose }`, which keys equipment by life and purpose instead
  of mode and renewal. Two types with one name in two layers will both get built. BET-GYM-01b's hazard coupling
  depends on which equipment key a branch uses, so the drift is not cosmetic. §25.7 also names the missing-vintage
  refusal (FORL-REF-506, exit 5), which §34.5 defers to "Part VII §49". If BET-GYM-01b needs a hazard-purpose
  dimension, it belongs in §25.7's `AxisKey::Life` as a proposal there.

```diff
-pub struct WorldIndex {           // exogenous axes; one counter space per axis (FE-05)
-    market_shock: u64, crude_lot: u64, weather: u64, demand: u64,
-    logistics: u64,               // "carrier" is an alias of this axis, defined once
-    regulation: u64, counterparty: u64,
-    macro_bucket: u32,            // bucketed macro state
-}
-pub enum EndoIndex {              // endogenous streams: coupled by entity and life, not by calendar
-    Equipment { id: EquipmentId, life: u32, purpose: HazardPurpose },
-    Instrument { id: TagId, sample: u64 },
-}
-pub struct StreamKey { design: DesignId, block: SeedBlockId, season: u32, axis: Axis, entity: EntityKey,
-                       bucket: CalendarBucket }   // Philox keyed stream; replayable bitwise
+// `WorldIndex`, `AxisId` and `AxisKey` are defined once, in §25.7 (forl-types, S0): eight Calendar axes (one alias,
+// "carrier" = logistics), equipment on `Life { equipment, mode, renewal }`, instruments on `Sample { tag, k }`.
+// Shakedown adds only the stream key over them:
+pub struct StreamKey { index: WorldIndex /* §25.7; carries DesignId and AxisKey */, block: SeedBlockId,
+                       season: u32 }   // Philox keyed stream; replayable bitwise
```

```diff
 - **Required vintage.** Every sourced observation carries a `QuadTemporalStamp` with a vintage (E024, E115). An
-  observation without one is refused at load (Part VII §49 owns the code).
+  observation without one is refused at load with FORL-REF-506, exit 5 (§25.7).
```

### R1-cc_1-10 — Gap attribution: cite §27.7, attribute audit periods only, state the cost

- **Target:** `08_partV.md` §35.7 (`pub enum GapCause` and the bullet "**Gap attribution.**").
- **Category:** performance / dedupe. **Severity:** medium.
- **Rationale.** `GapCause` is defined in §27.7 and §42.6 as `StaleConstraint, UnsharedConstraint, …`, and again in
  §35.7 as `Stale, Unshared, …`, which is a third spelling. §35.7 splits "at each close … by Shapley value" at M1.
  §27.7, §42.6 and OPEN-TIE-04 ship the five-way split only after injected-cause validation (G-SG-06), using B4's
  three-way split until then, and §27.7 says "for each audit period".

  Cost: §42.6 derives 0.027 core-hours per monthly period at the interim budget of 100 refinery-years per
  core-hour. A 2-year Planning season itself costs 0.02 core-hours. Attributing all 24 closes costs ≈ 0.64
  core-hours, about 32× the season. That contradicts §36.3's "about one world-run per season". The fix samples audit
  periods from the sealed key *after* the season, so an agent cannot target them, and prints the cost.

```diff
-pub enum GapCause { Stale, Unshared, ModelError, Execution, Exogenous }
+// GapCause and GapAttribution are §27.7's (forl-recon): StaleConstraint, UnsharedConstraint, ModelError,
+// Execution, Exogenous. §42.6 is the `blame_gap` verb over them.
```

```diff
-- **Gap attribution.** At each close, the plan-vs-actual gap is split over the five `GapCause`s by Shapley value.
-  That takes 2⁵ = 32 counterfactual branches, each toggling a subset of causes. Attribution is validated on
-  injected-cause fixtures, for example a stale tank-heel passport or an unshared exchange limit. BET-13's first arm
-  is that the attribution is correct within a declared rate (M1 fixtures).
+- **Gap attribution (home §27.7; verb §42.6).** The five-way Shapley split needs 2⁵ = 32 counterfactual branches
+  per attributed period, ≈ 0.027 core-hours per monthly period at the interim budget (§42.6). Attributing all 24
+  closes of a 2-year Planning season would cost ≈ 0.64 core-hours, about 32× the season run (0.02 core-hours). A
+  battery therefore attributes **audit periods** only: by default one period per season, drawn from the sealed key
+  after the season ends, plus every injected-cause fixture. The cost is printed in `CostColumns`. Until G-SG-06
+  passes, `blame_gap` reports B4's three-way split (OPEN-TIE-04). BET-13's first arm is that the five-way split
+  recovers injected causes, for example a stale tank-heel passport or an unshared exchange limit, within a declared
+  rate (M1 fixtures).
```

### R1-cc_1-11 — NS-12 should run the Company season kind

- **Target:** `01_part0_partI.md` §6.2 step 3, anchor "A two-year Planning season with monthly closes".
- **Category:** consistency. **Severity:** medium.
- **Rationale.** §39.2 creates the *Company* season kind for exactly this scenario: all ten seats, 2–6 yr, monthly
  closes plus every seat's own clock, an M3 test slice and W2 at M5. Planning seasons are 1–2 yr with five active
  seats. NS-12 also has Reliability raising `DeferralRequest`s and FOIL-1 planted "once turnaround mechanics are
  active". A 2-year Planning season contains no 4–6-year turnaround cycle (§34.2), so FOIL-1's lever is inactive
  (FE-16) and the scenario cannot test what it describes. Four years is the shortest Company horizon that contains
  one cycle.

```diff
-3. **The season.** A two-year Planning season with monthly closes, with nested Ops epochs where a lever needs them.
+3. **The season.** A Company season (§39.2: all ten seats, monthly closes plus each seat's own clocks; four years
+   here, so one turnaround cycle falls inside it), with nested Ops epochs where a lever needs them.
```

### R1-cc_1-12 — Company-season token budget is per site

- **Target:** `08_partV.md` §35.8 (row "**Company season, 10 seats**" and the bullet "A 30-season, 2-year Company
  battery …"); §39.5 bullet "**Token cost.**".
- **Category:** correctness. **Severity:** medium.
- **Rationale.** The decision counts (391/yr, summed over ten seats; checked) are per site. W2 is "seats per site
  plus company seats" (§39.3), and NS-12's company has three sites. The BET-20 battery at M5 is W2, so the stated
  387M tokens per agent branch is a W1 figure. At three sites, the same 30-season × 2-yr design is 180 site-years ×
  6.45M ≈ 1.16B tokens. Company-level seats add about 21 decisions/yr (CapitalAllocator 5 + Controller 16) × 16.5k ≈
  0.35M tokens per company-year. Budgeting BET-20 from the W1 figure underestimates it about 3×.

```diff
-| **Company season, 10 seats** (DESIGN estimate, §39.6) | 391 | **6.45M (10.7% of 10-seat daily, 60.2M)** |
+| **Company season, 10 seats per site** (DESIGN estimate, §39.6) | 391 per site-year | **6.45M per site-year (10.7% of 10-seat daily, 60.2M)** |
```

```diff
-- A 30-season, 2-year Company battery costs 60 refinery-years × 6.45M ≈ **387M tokens** for one agent branch,
-  before run-outs.
+- A 30-season, 2-year **W1** Company battery costs 60 site-years × 6.45M ≈ **387M tokens** for one agent branch,
+  before run-outs. The M5 BET-20 battery is W2. At three sites (NS-12), the same design is 180 site-years ≈ **1.16B
+  tokens** per agent branch, plus about 0.35M tokens per company-year for the company-level CapitalAllocator and
+  Controller (≈ 21 decisions/yr, same assumptions). BET-20 is budgeted on the W2 figure.
```

```diff
-- **Token cost.** About 6.45M tokens per refinery-year (§35.8, TOY), which puts BET-10 at risk (OPEN-GYM-11).
+- **Token cost.** About 6.45M tokens per site-year (§35.8, TOY), so a three-site W2 company costs about three times
+  a W1 company per season-year. The ratio to daily acting, not the total, is what puts BET-10 at risk (OPEN-GYM-11).
```

### R1-cc_1-13 — Reliability season horizon versus C072

- **Target:** `08_partV.md` §39.2 row `**Reliability**`; `01_part0_partI.md` §1.3 ("Reliability 4–6 yr") and §2.4
  row "Multi-year".
- **Category:** correctness. **Severity:** medium.
- **Rationale.** C072 (PART; statement read in `MOR_CLAIMS.jsonl`) says reliability needs "episodes long enough
  (≥6–10 y) for deferral to show". §2.6 and §38.5 repeat "episodes ≥ 6–10 yr", yet §39.2 and §1.3 set Reliability
  seasons at 4–6 yr. A shorter season pushes deferral consequences past the horizon into the condition mark. Marks
  are exactly what FE-21's four checks police, and KILL-GYM-MARK's fallback is long raw seasons. The default should
  follow C072. The shorter cycle is admissible only after the condition dimension has qualified.

```diff
-| **Reliability** | 4–6 yr (one turnaround cycle; RR6 §7.5) | quarterly | Reliability, UnitEngineer, Planner | inspection, deferral, turnaround timing, catalyst | L0; condition marks with four checks | M4 |
+| **Reliability** | 6–10 yr by default (C072: deferral needs episodes ≥ 6–10 yr to show); 4–6 yr (one turnaround cycle; RR6 §7.5) only after the condition-reserve dimension has passed the four checks (§37.5) | quarterly | Reliability, UnitEngineer, Planner | inspection, deferral, turnaround timing, catalyst | L0; condition marks with four checks | M4 |
```

```diff
-- **The gym (Shakedown).** Seasons (Ops 30–90 d; Planning 1–2 yr with monthly closes; Reliability 4–6 yr; Capital
+- **The gym (Shakedown).** Seasons (Ops 30–90 d; Planning 1–2 yr with monthly closes; Reliability 6–10 yr; Capital
```

```diff
-| Multi-year | about 35% | reliability, turnarounds, catalyst, capital | Reliability (4–6 yr), Capital (10–20 yr) |
+| Multi-year | about 35% | reliability, turnarounds, catalyst, capital | Reliability (6–10 yr), Capital (10–20 yr) |
```

### R1-cc_1-14 — Give IW-27's random horizon a censoring rule

- **Target:** `08_partV.md` §37.6 (`pub enum HorizonLaw`, `pub struct MarkFreeCheck`, bullet "**Cost.**").
- **Category:** feature / correctness. **Severity:** medium.
- **Rationale.** With γ_month = 0.99336:
  - E[H] = 12.5 yr and P(H > 10 yr) = 44.9% (both checked);
  - the 1% tail starts at ln 0.01 / ln γ ≈ 691 months ≈ 57.6 yr (derived);
  - E[min(H, 691 months)] ≈ 149 months (derived).

  Reliability seasons last 4–10 yr and Capital seasons 10–20 yr. The plan does not say what happens when H outruns
  the battery. Running on without limit is unbounded compute. Stopping and marking puts back the mark that IW-27
  exists to remove. A declared censoring point with its tail mass, plus a printed bound on the omitted term, keeps
  the check mark-free and its cost finite. The omitted term is at most γ^c/(1 − γ) · max|E r_t|.

```diff
-pub enum HorizonLaw { Fixed { h: SimTimeNs }, Geometric { gamma: Ratio /* per-period discount FACTOR */,
-                      period: SimTimeNs } }
-pub struct MarkFreeCheck { law: HorizonLaw, h_commitment: Commit /* H drawn from the sealed server key */,
-                           delta_cash: Money, rank_vs_marked: RankAgreement }
+pub enum HorizonLaw { Fixed { h: SimTimeNs }, Geometric { gamma: Ratio /* per-period discount FACTOR */,
+                      period: SimTimeNs, censor_at: u32 /* periods; declared with its tail mass γ^censor_at */ } }
+pub struct MarkFreeCheck { law: HorizonLaw, h_commitment: Commit /* H drawn from the sealed server key */,
+                           delta_cash: Money, rank_vs_marked: RankAgreement,
+                           censored_share: Ratio, omitted_bound: Money /* γ^c/(1 − γ) · max|E r_t| */ }
```

```diff
-- **Cost.** Seasons average 12.5 years and one H per season is noisy, so IW-27 is a check, not the score. It runs
-  on standing-order casts, compiled policies (frozen-policy mode) and finalists only.
+- **Cost and censoring.** Seasons average 12.5 years and one H per season is noisy, so IW-27 is a check, not the
+  score. It runs on standing-order casts, compiled policies (frozen-policy mode) and finalists only. H often outruns
+  the battery's own horizon, so the world runs on in frozen-policy mode to min(H, `censor_at`), never to a terminal
+  mark. By default `censor_at` leaves 1% of the mass beyond it: ≈ 691 months (57.6 yr) at γ_month, with an expected
+  run of ≈ 149 months (derived). The row prints the censored share and the omitted-tail bound; a rank disagreement
+  smaller than that bound is reported as `Indeterminate`, not as agreement.
```

### R1-cc_1-15 — G-GYM-05 must run on replicated campaigns

- **Target:** `08_partV.md` §38.6 bullet "G-GYM-05 tests the lane …" and §38.8 row `G-GYM-05`.
- **Category:** correctness (as written, the gate cannot measure what it claims). **Severity:** medium.
- **Rationale.** "500 adaptive submissions … must give a false-promotion rate ≤ α" is one campaign, and one campaign
  is one Bernoulli outcome: a false promotion or none. A lane whose true family-wise rate is 0.30 still passes it 70%
  of the time. §66's own row says "across independent replicated no-signal campaigns", and G-VV-RGX-03 says "never
  across retries inside one", so Part V contradicts both. The property under test is the α-spending, pre-commit and
  budget machinery, not the world, so a null-score stub makes replication cheap.

  Derived numbers, using a one-sided 95% Clopper–Pearson bound and the binomial:
  - R = 400 campaigns, pass iff the bound is ≤ 2α (at most 29 of 400 at α = .05);
  - a lane exactly at α passes with probability 0.98;
  - a lane at 2α passes with probability 0.04.

  A planted defect gives the gate two-directional liveness.

```diff
-- G-GYM-05 tests the lane: 500 adaptive submissions on a no-signal battery must give a false-promotion rate ≤ α,
-  with power ≥ 0.8 on a planted +MDE agent (M2).
+- G-GYM-05 tests the lane on **replicated** campaigns (as §66 states it). One campaign is one Bernoulli outcome, so
+  it cannot estimate a rate: a lane whose true family-wise rate is 0.30 still passes one campaign 70% of the time.
+  The gate runs R = 400 independent no-signal campaigns of 500 adaptive submissions each on a **null-score stub**
+  (scores drawn from the declared null; no world simulation). It passes iff the one-sided 95% Clopper–Pearson upper
+  bound on the false-promotion rate is ≤ 2α, i.e. at most 29 of 400 at α = .05. A lane exactly at α passes with
+  probability ≈ 0.98 and a lane at 2α with ≈ 0.04 (derived). A planted defect (α-spending disabled) must fail, and
+  one end-to-end campaign on a real no-signal battery checks the wiring. Power ≥ 0.8 on a planted +MDE agent is
+  measured on the same stub (M2).
```

```diff
-| G-GYM-05 | Lane false-promotion ≤ α over 500 adaptive submissions; power ≥ 0.8 at +MDE | M2 |
+| G-GYM-05 | Lane false-promotion over R = 400 replicated no-signal stub campaigns of 500 submissions: Clopper–Pearson upper bound ≤ 2α; a planted α-spending defect fails; power ≥ 0.8 at +MDE | M2 |
```

### R1-cc_1-16 — "BL-LP > BL-RAND" does not hold by construction

- **Target:** `08_partV.md` §36.5, item 1 of "The amended gate" and the bullet "**Published, not required.**".
- **Category:** correctness. **Severity:** medium.
- **Rationale.** Item 1 lists only orderings that hold "by construction or certified bound", and includes
  BL-LP > BL-RAND. BL-LP plans on the *planner model* with persistence prices. B7's pilot had it losing $33.61M/yr to
  a fixed slate (TOY), and BL-RAND's declared measure (for example, the enumerated LP cases) can contain such a slate.
  So the ordering is a hypothesis about the world, the very thing §36.5 says a sanity gate must not require. Kept as
  a requirement, it either fails batteries for world reasons or invites tuning BL-RAND's measure until it passes,
  which is gate gaming. The certified-bound ordering that does hold is BL-ORACLE ≥ BL-RAND.

```diff
-  1. orderings that hold **by construction or certified bound**: BL-ORACLE ≥ BL-LP with a certified bound, and
-     BL-LP > BL-RAND;
+  1. orderings that hold **by construction or certified bound**: BL-ORACLE ≥ BL-LP and BL-ORACLE ≥ BL-RAND, each with
+     a certified bound. BL-LP > BL-RAND is **not** one: BL-LP plans on the planner model and lost to a fixed slate in
+     B7's pilot (TOY), and BL-RAND's measure can contain such a slate. It is published below, never required;
```

```diff
-- **Published, not required.** Ranks among nondominated comparators (BL-SQ, BL-NULL, BL-LP) are published without
+- **Published, not required.** Ranks among nondominated comparators (BL-SQ, BL-NULL, BL-LP, BL-RAND) are published without
```

### R1-cc_1-17 — Slot coverage per slot family

- **Target:** `08_partV.md` §35.3 paragraph "A missing slot is scored **at the baseline forecast**." and §35.11 row
  `OPEN-GYM-12`.
- **Category:** feature. **Severity:** medium.
- **Rationale.** Scoring a missing slot at the baseline gives abstention exactly zero skill, while a filled slot can
  earn negative skill. Abstention is therefore a free option on any slot the agent expects to lose. The ≥ 95%
  coverage rule limits that option only in aggregate: an agent can drop an entire hard family, such as one tail-risk
  slot per quarterly card, if that family is under 5% of its slots. Computing coverage per family closes this. It
  uses the `family` field proposed in R1-cc_1-04, and both skill views stay visible.

```diff
-A missing slot is scored **at the baseline forecast**. It earns zero skill, is not dropped, and is counted in a
-coverage fraction (DESIGN; OPEN-GYM-12). Promotion needs coverage ≥ 95% (TARGET). Calibration scoring runs in
+A missing slot is scored **at the baseline forecast**. It earns zero skill, is not dropped, and is counted in a
+coverage fraction (DESIGN; OPEN-GYM-12). Zero skill is still a free option on a slot the agent expects to lose, so
+coverage is computed **per slot family** (`FixedSlot.family`, §10.4) and promotion needs ≥ 95% in every family
+(TARGET): a pooled 95% would let an agent drop a hard family that is under 5% of its slots. Skill columns print
+filled-only and all-slot values side by side. Calibration scoring runs in
```

```diff
-| OPEN-GYM-12 (new) | How a missing fixed forecast slot is scored | At the baseline forecast (zero skill), counted in coverage; promotion needs ≥ 95% coverage |
+| OPEN-GYM-12 (new) | How a missing fixed forecast slot is scored | At the baseline forecast (zero skill), counted in coverage; promotion needs ≥ 95% coverage in every slot family |
```

### R1-cc_1-18 — Use C076's gross RVO range in §37.8

- **Target:** `08_partV.md` §37.8 bullet "**Why typing matters (C066, PART).**".
- **Category:** consistency (numbers). **Severity:** medium.
- **Rationale.** C076's statement (read in `MOR_CLAIMS.jsonl`) gives R200's gross RIN obligation as "about
  $311–942M/yr … the stated $335–890M uses a 15% standard only". Part I §2.3 and §2.5 use $311–942M. Part V uses
  $335–890M. Appendix J (15_appendices.md, Appendix J table row "(10) RINs, LCFS, SRE" and its RVO bullet, pane cc_2)
  repeats the superseded range and should follow too.

```diff
-- **Why typing matters (C066, PART).** Gross RIN RVO is $335–890M/yr, with a swing of ±$70–440M. Wholesale RIN
+- **Why typing matters (C066, PART; C076).** Gross RIN RVO is $311–942M/yr at R200 (C076; C066's $335–890M uses a
+  15% standard only), with a swing of ±$70–440M (C066). Wholesale RIN
```

### R1-cc_1-19 — State which barrel the blending δ is per

- **Target:** `01_part0_partI.md` §2.6, table row "Blending and giveaway", and the line after the table.
- **Category:** clarity. **Severity:** medium.
- **Rationale.** The spine requires every $/bbl figure to name its barrel, with crude charge as the default.
  C072's blending δ is $0.10 per barrel of *blended gasoline* on a 100 kb/d pool: $10k/d, ≈ $0.05/bbl of crude at
  R200. Part V §38.5 says so; Part I does not. Read by the default rule, the first powered lever appears to resolve
  C131's lower bound ($0.10/bbl crude) when it resolves about half of it. C063 calls blending "a good calibration
  rung, not the main prize", and the plan should say that where the number first appears.

```diff
-| Blending and giveaway | δ = $0.10/bbl on 100 kb/d; σ_diff = $40k/d; ×2–5 autocorrelation | 0.7–1.7 (126 days before autocorrelation) | 1.33–3.22 | M1 | TOY (C072; FE-25) |
+| Blending and giveaway | δ = $0.10/bbl **of blended gasoline** on a 100 kb/d pool (= $10k/d; ≈ $0.05/bbl crude at R200); σ_diff = $40k/d; ×2–5 autocorrelation | 0.7–1.7 (126 days before autocorrelation) | 1.33–3.22 | M1 | TOY (C072; FE-25) |
```

```diff
+The first powered lever therefore resolves about half of C131's lower bound in crude-charge terms: a calibration
+rung, not the C131 target (C063).
+
 Compute follows: 10³ refinery-years per machine-day implies about 86 s per refinery-year single-threaded, or about
```

### R1-cc_1-20 — Labels outside §0.1's vocabulary in Part V

- **Target:** `08_partV.md` §34.2 ("**FACT [R].**"), §34.4 item 2 and §37.5 ("−8.32 [A]"), §34.6 (three B7 rows),
  §36.5 ("(DERIVATION [U])"), §38.4 (worked-MDE caption), §38.5 (last row).
- **Category:** consistency (labels). **Severity:** medium.
- **Rationale.** §0.1 defines seven labels and says a number without a label is a defect. `DERIVATION`, `[R]` and
  `[A]` are not among them. §0.6 already classes B7's probe numbers as TOY, and DR-X7-7 says the derivation is
  unverified. A reader cannot tell whether "DERIVATION" is decision grade. These are the numbers behind every MDE in
  §38.4, so the label matters.

```diff
-- **FACT [R].** Major FCC and CDU turnarounds come every 4–6 years and last 30–60 days. Hydrotreater catalyst runs
+- **FACT.** Major FCC and CDU turnarounds come every 4–6 years and last 30–60 days. Hydrotreater catalyst runs
```

```diff
-   365(1 − e^{−0.08·120/365})/0.08 = **$118.44M**. Full-state reconstruction gives −8.32 [A].
+   365(1 − e^{−0.08·120/365})/0.08 = **$118.44M**. Full-state reconstruction gives −8.32 (TOY).
```

```diff
-Full-state reconstruction gives −8.32 [A]. Check 1 catches the omission. Check 3 would catch it on the
+Full-state reconstruction gives −8.32 (TOY). Check 1 catches the omission. Check 3 would catch it on the
```

```diff
-| same-slate trim (B7 probe, 150 kb/d = 54.79 MMbbl/yr) | 30,334× (σ_paired $0.83M vs $143.95M); Δ +$8.40M/yr = +$0.153/bbl crude | B7 §3.3 | DERIVATION [U] (DR-X7-7) |
-| Compat+RT70 − LP (B7) | 49.8×; Δ +$44.09M/yr = $0.805/bbl crude; σ_p 20.10 | B7 | DERIVATION [U] |
-| LP − Max-Light (B7) | 11.9×; Δ +$29.27M/yr = $0.534/bbl crude; σ_p 39.86 | B7 | DERIVATION [U] |
+| same-slate trim (B7 probe, 150 kb/d = 54.79 MMbbl/yr) | 30,334× (σ_paired $0.83M vs $143.95M); Δ +$8.40M/yr = +$0.153/bbl crude | B7 §3.3 | TOY [U] (DR-X7-7) |
+| Compat+RT70 − LP (B7) | 49.8×; Δ +$44.09M/yr = $0.805/bbl crude; σ_p 20.10 | B7 | TOY [U] |
+| LP − Max-Light (B7) | 11.9×; Δ +$29.27M/yr = $0.534/bbl crude; σ_p 39.86 | B7 | TOY [U] |
```

```diff
-  (DERIVATION [U]). So the pilot fails the total order (DR-X7-6). A total order among nondominated comparators is a
+  (TOY [U]). So the pilot fails the total order (DR-X7-6). A total order among nondominated comparators is a
```

```diff
-*Worked MDEs (B7 probe σ, 150 kb/d = 54.79 MMbbl/yr crude charge; all DERIVATION [U] per DR-X7-7):*
+*Worked MDEs (B7 probe σ, 150 kb/d = 54.79 MMbbl/yr crude charge; all TOY [U] per DR-X7-7):*
```

```diff
-| Price-driven planning (crude, slate) | Table §38.4 | Battery-dependent | Battery-dependent | DERIVATION [U] |
+| Price-driven planning (crude, slate) | Table §38.4 | Battery-dependent | Battery-dependent | TOY [U] |
```

---

## Low

### R1-cc_1-21 — "SEV-0" is not a scale here

- **Target:** `02_partII.md` §8.7, paragraph "**G-RET-01 (M0, TARGET).**".
- **Category:** consistency. **Severity:** low.
- **Rationale.** §0.1 defines SEV1–SEV3 (3 worst) and INC0–INC3 (0 worst; a fooled gate is INC0), and ADR-008
  renames "Sev-0" to INC0. "SEV-0" collides with the decision-severity scale. The same wording appears three times
  in Part XI (§70.2 "is SEV-0 for the program (B7; INV-VV-01)", the E031 risk row and BD-087), which is out of scope
  for round 1; it is flagged for cod_1.

```diff
 **G-RET-01 (M0, TARGET).** PO-RET-01..03 pass at 100%, and each family of rules has a planted defect that must fail
-and an honest control that must pass; a laundering defect that passes is SEV-0 for the program (spine §6).
+and an honest control that must pass; a laundering defect that passes is INC0 for the program (§0.1; ADR-008).
```

### R1-cc_1-22 — 811 is settled; say so

- **Target:** `02_partII.md` §9 verdict row "Lookahead" and §9.5.
- **Category:** consistency. **Severity:** low.
- **Rationale.** §60.9 settles FE-06's question: 811 is a never-reissued alias of 510, subcase `rule_edition`
  (the other subcases are `observation`, `assay` and `gym_read`). Part II still says 811 "is a case of 510" and
  "is for §62 and §65 to settle". §62 and §65 are the store and the claims registry; neither owns refusals.

```diff
-| Lookahead | **DESIGN.** One refusal, FORL-REF-510 (exit 3); 708 is its alias; 811 is a case of it | R1 §3.5; INT-cc3-15; INV-DATA-01 |
+| Lookahead | **DESIGN.** One refusal, FORL-REF-510 (exit 3); 708 and 811 are never-reissued aliases (811 = subcase `rule_edition`; §60.9) | R1 §3.5; INT-cc3-15; INV-DATA-01 |
```

```diff
-B5's `FREF-REF-108`, B1's `FORL-OBS-301` and B2's `REF-GYM-008`; 708 is a never-reissued alias of 510, and 811
-(`edition_announced_after_decision`) is a case of 510. Whether 811 stays a separate code is for §62 and §65 to settle
-(FE-06). The `fix` names the query's `--as-of`, the missing availability field, or the earliest admissible decision
+B5's `FREF-REF-108`, B1's `FORL-OBS-301` and B2's `REF-GYM-008`. 708 and 811 are never-reissued aliases of 510; 811
+is its subcase `rule_edition` (§60.9 settles FE-06's question; the other subcases are `observation`, `assay` and
+`gym_read`). The `fix` names the query's `--as-of`, the missing availability field, or the earliest admissible decision
```

### R1-cc_1-23 — OPEN-CLK-01's location

- **Target:** `08_partV.md` §34.3, anchor "(OPEN-CLK-01, Part III §27)".
- **Category:** consistency. **Severity:** low.
- **Rationale.** OPEN-CLK-01 and its nine-class order are in §25.4, with G-CLK-ORDER in §25.9. §27 is Tieout.

```diff
-  id) (RR6 §6.3 item 1). Part III proposes the priority classes (OPEN-CLK-01, Part III §27).
+  id) (RR6 §6.3 item 1). Part III proposes the priority classes (OPEN-CLK-01, §25.4; G-CLK-ORDER, §25.9).
```

### R1-cc_1-24 — `KnowledgeState` has one home

- **Target:** `08_partV.md` §35.3, `pub enum KnowledgeState<T>`.
- **Category:** dedupe. **Severity:** low.
- **Rationale.** `forl-observe` defines it in §24.4 with `Value`, `SimDurationNs` and `RedactReason`. Part II §9.6
  and §11.1 give its semantics and its projection from `ClaimState`. §35.3 redefines it generically, with
  `age: SimTimeNs` (an instant, not a duration) and `reason: WallId`. The copies have already drifted.

```diff
-pub enum KnowledgeState<T> { Known { v: T, u: Uncertainty },
-                             Pending { expected_at: SimTimeNs },   // only when a delivered request/schedule made it knowable
-                             Unknown, Stale { v: T, age: SimTimeNs }, Redacted { reason: WallId } }
+// KnowledgeState is forl-observe's (§24.4); Part II §9.6 and §11.1 give its semantics and the projection from
+// ClaimState. `Pending` only when a delivered request or schedule made the result knowable (DR-I-T4).
```

### R1-cc_1-25 — `PendingTransaction` is not a lifecycle state

- **Target:** `02_partII.md` §12.5, anchor "`PendingTransaction` as of 2026-11-27 (E063)".
- **Category:** consistency. **Severity:** low.
- **Rationale.** `ProjectLifecycle` has `Announced`, `Approved`, …, `TransactionClosed`; there is no
  `PendingTransaction`. E063 records the sale as "pending at 2026-11-26".

```diff
-the SEC 8-K *closing* date (B5 §4.3): Marathon's sale of St. Paul Park and Mandan to CVR, announced 2026-11-03, is
-`PendingTransaction` as of 2026-11-27 (E063), so any claim that CVR owns those sites before closing refuses. A
+the SEC 8-K *closing* date (B5 §4.3): Marathon's sale of St. Paul Park and Mandan to CVR, announced 2026-11-03, is
+`Announced`, with no `TransactionClosed` evidence, as of 2026-11-26 (E063), so any claim that CVR owns those sites
+before closing refuses. A
```

### R1-cc_1-26 — Pipeline affidavits by their human act

- **Target:** `08_partV.md` §39.5, list of acts performed by environment-run principals.
- **Category:** consistency. **Severity:** low.
- **Rationale.** Every other entry in the list is an `HA-*` act. The affidavit's act is `HA-NOM-AFFIDAVIT` (§44.6);
  DC-NOM-AFFIDAVIT is the class an agent drafts.

```diff
-  - pipeline affidavits (DC-NOM-AFFIDAVIT, FE-14);
+  - pipeline affidavits (`HA-NOM-AFFIDAVIT`, the act behind DC-NOM-AFFIDAVIT; FE-14);
```

### R1-cc_1-27 — Alias hygiene in Part 0/I

- **Target:** `01_part0_partI.md` §0.7 table row "INT PASS for crates not in the build"; §5.1 row `GOAL-04`.
- **Category:** consistency. **Severity:** low.
- **Rationale.** The canonical gate is `G-SUB-RESOLVE`; `G-RESOLVE` is B3's alias (37 vs 6 uses in the assembled
  plan). "GATE-GYM-01..09" counts G-GYM-09, which FE-03 merged into G-SG-01. GOAL-04's phase also omits that
  G-GYM-04/05 land at M2 and G-GYM-08 at M3.

```diff
-| INT PASS for crates not in the build | Every `INT-*` record cites the tracked lockfile; zero Cargo edges to domain siblings | §59 | G-RESOLVE |
+| INT PASS for crates not in the build | Every `INT-*` record cites the tracked lockfile; zero Cargo edges to domain siblings | §59 | G-SUB-RESOLVE |
```

```diff
-| GOAL-04 | An honest gym: paired seasons, BL casts, foils, requirements before value, a declared `StudyDecl` | GATE-GYM-01..09; GATE-Q001 at M1 exit | M1 |
+| GOAL-04 | An honest gym: paired seasons, BL casts, foils, requirements before value, a declared `StudyDecl` | G-GYM-01..08 and G-SG-01's gym arm (alias G-GYM-09, FE-03); G-Q001 at M1 exit | M1 → M3 |
```

### R1-cc_1-28 — Part V heading format

- **Target:** `08_partV.md` line 1.
- **Category:** consistency. **Severity:** low.
- **Rationale.** Spine §10 fixes `# PART <roman> — <TITLE>`; every other part heading follows it, so headings stay
  machine-parseable. Part VIII (`11_partVIII.md`, pane cc_3) has the same defect.

```diff
-# PART V THE GYM (Shakedown)
+# PART V — THE GYM (Shakedown)
```

---

## Checked; no change needed

- **Arithmetic recomputed and correct:**
  - §2.5 expected maximum of 50 standard normals ≈ 2.249;
  - §2.6 z-sum ratio 1.90 and the compute figures (86.4 s/refinery-year, 9.86 ms/step);
  - §10.5 CRPS (A 1.71, B 0.59, skills −0.14/+0.60);
  - §10.6 e-process (e(52, 34) = 3.33; first crossing ≥ 20 at n = 79 on the 65% path) and c₀ = −0.07485;
  - §11.7 VOI (EV 0.45, EVPI 0.315, EVSI 0.245, lapse threshold q < 0.352);
  - §35.8 token table (122/391 decisions; 2.0M, 6.45M, 8.3%, 10.7%);
  - §36.6 FOIL-1 z = −1.965;
  - §37.2 cadence and FOIL-2 examples (−$1.09M);
  - §37.6 γ table;
  - §37.7 Clopper–Pearson (0.0362; 59/299/2,995);
  - §38.4 z-sums, the MDE table and every N (incl. 127 and 788) and the ≈ 2,306× variance factor;
  - §38.5 reliability σ ≈ $18.0M/yr;
  - §38.6 α-spending inflation (1.21×–4.65×) and the importance-sampling weights (3.81; capped 0.4746);
  - §39.3 τ = 0.8.
- **Gate IDs.** Every gate ID used in Parts 0, I, II and V appears in Part X.
- **Settled conflicts.** G-INTEG-04 already uses the mean rule (05 §21); only the register cross-reference is wrong
  (R1-cc_1-02). The competence gate is consistently G-SG-01 with aliases G-GYM-09/G-ROBOT-01 (FE-03). "Docket" in
  08 §37.7 is rewritten to "Gazette" at assembly (assembled plan line 8517), so no part-file change is needed.
- **Spine.** BET-01..20 match spine §6 and FE-13/18/19/20/29. OPEN-OWN-01 options (a)–(d) match ADR-020 and FE-17.
  Foil numbering and scoping match ADR-025 and FE-16 (FOIL-8+ is the lead-accepted extension).

```text
New IDs minted in this review: FORL-REF-212 no_claim_in_domain, FORL-REF-213 calibration_required (R1-cc_1-03);
INV-RET-15 (R1-cc_1-06); types ClaimView, EvidenceFloor, SlotFamilyId (R1-cc_1-04/-06/-07/-17).
Out-of-scope files with quoted diffs: 13_partX.md (R1-cc_1-02), 12_partIX.md (R1-cc_1-03), 09_partVI.md (R1-cc_1-04).
Out-of-scope edits named but not diffed: 12 §60.9 707 key; 14 BD-160; 09 §41.5 Controller row; 15 App. J RVO;
14 "SEV-0" (§70.2, E031 row, BD-087); 11 Part VIII heading.
```
