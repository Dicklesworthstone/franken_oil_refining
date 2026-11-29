# Plan Review — Round 5 (Confirmation Round) · `agy_1`

- **Reviewer:** `agy_1` (Gemini)
- **Scope:** Whole assembled plan (`/Users/jemanuel/projects/franken_oil_refining/COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md`, 20,760 lines; all 15 source part files under `planning/plan_parts/01_*.md`–`15_*.md`), fresh review against `planning/PLAN_SPINE.md` (§3, §6, §9 FE-01..33), `planning/reviews/INTEGRATOR_BRIEF_R4.md` (rulings 1–15), `planning/reviews/R4_SWEEP.md`, and `planning/reviews/R4_G{1,2,3}_DISPOSITION.md`.
- **Date:** 2026-11-28
- **Target output:** `planning/reviews/R5_agy_1.md` (no plan or part files edited).

---

## 1. Steady-State Verdict

**Verdict: Nearly at steady state — 4 bounded STRUCTURAL contract residuals (2 high, 2 medium) and 3 MARGINAL consistency residuals (1 medium, 2 low) remain, all directly inside Round 4's changed contracts.**

No new refusal code, no new gate ID, no new crate, no new feature tier, and no re-opening of `PLAN_SPINE.md` or Round 4 Lead Rulings 1–15 is proposed. Once the 4 compact contract residuals below are closed, the plan is at full steady state.

### Independent Verification Summary (Pass Checks)

All mechanical and mathematical invariants checked clean on the current Round 4 tree:

- **Assembly & IDs (`assemble.py --check-only`):** 72 sections, appendices A–L, 20,760 lines, 0 missing/duplicate/out-of-order sections, 0 stale `Docket`/`RightsSet` renames.
- **Bead & gate graphs (`check_beads.py`, `check_gates.py`):** 347 beads, 1,051 edges, 0 duplicate/unknown deps, 0 cycles, 0 later-phase deps; 228 register gates, 284 `gate=` keys, 0 missing/late producers, **0/284** gate-naming warnings.
- **Crate DAG (§60.3, 71 crates, independently parsed and traversed in `python3`):** 0 cycles; 0 upward layer edges; 0 K→S1 edges; 0 K-tier inversions (the only two same-tier K edges are the explicitly declared `forl-contract → forl-rulebook` K1→K1 and `forl-plan → forl-unitops` K3→K3); 0 K crates reaching `forl-runtime`; 0 S0 crates reaching non-S0; **0 transitive paths** from `forl-plannermodel`, `forl-whatif`, `forl-surface`, `forl-cli`, `forl-render`, `forl-tui`, `forl-mcp`, or `forl-baselines` to `forl-truth` or `forl-signer`; 0 base-dependency phase inversions.
- **Refusal registry (§60.9):** 141 active codes across all 15 parts; **0 unregistered `FORL-REF-nnn` citations**; **0 misused retired/alias codes** (`507`, `604`, `708`, `811` appear only in tombstone/alias documentation).
- **ADR numbering (§0.8):** All 28 ADRs (`ADR-001..028`) present with Decision / Why / Rejected / Status / Applies; 0 out-of-range bare `ADR-nnn` citations; all 318 citing sites verified semantically consistent with §0.8.
- **`exposure_pnl` summation-by-parts (§37.8, App. F.3, `BD-164`, verified in `python3`):** Exact discrete summation by parts reproduces to `~1e-14` for arbitrary random position/price/discount trajectories at `r = 0` and `r > 0`: `Δ_season − E = 0` identically for daily-variation-margined hedges at any `r ≥ 0`, and `Δ_season − E = Σ_j Σ_{d=1..N} x_j(t_{d−1})·P_j(t_{d−1})·(D(t_d) − D(t_{d−1}))` for unmargined physical/RIN inventory (zero iff `r = 0`, and deviation from price-flat carry `x_j·P_j(0)·(D(H) − 1)` has zero expectation under a martingale price). TOY SE `16/√30 = $2.92M` and one-sided upper bounds `$4.80M` (`α = .05`) / `$6.80M` (`α = .01`) match.
- **Calibration unit (§10.6, ADR-028, Lead Ruling R4-13, verified in `python3`):** `P(18 ≤ K ≤ 21 | n = 24)` equals `69.66%` (`p = 0.80`), `20.75%` (`p = 0.65`), `42.83%` (`p = 0.90`); fixed-sample 95% Clopper–Pearson interval cannot lie wholly in `[0.72, 0.88]` below `n_eff = 105` (`k = 85`) and stays `≥ 0.90` at `p = 0.80` from `n_eff = 346` (`0.9119`, vs `0.8964` at `345`); Bernoulli mixture coverage e-process gives `e(52, 34) = 3.326` and first crosses `e ≥ 20` at `n = 79, k = 51` (`e = 21.559`).

### Round 5 Confirmation Table (Six Emphasis Areas)

| Round 5 emphasis area | Verified clean | Residual found |
|---|---|---|
| 1. §0.8 ADR register vs citing sites | All 28 ADRs, statuses, Lead Ruling 15 rationales, and 318 citing sites consistent; 0 stale `R1 §0`/`§3` pointers replacing ADR content | `R5-agy_1-07` (**MARGINAL**, low): intra-sentence `R4` collision in ADR-014 (`R4 §8` = Research Report 4 vs `recorded in R4` = Review Round 4) and `R4 §6.5` in §35.5 |
| 2. Refusal 405 subcases vs `G-HELM-7` | Lead Ruling 8 landed cleanly across §43.1/§43.3/§43.4/§60.9/§66.4/`BD-196`; 0 hits for `G-HELM-8` or `GRD-SG-SIM`; `G-HELM-7` keeps mining's scenario-set check | `R5-agy_1-02` (**STRUCTURAL**, high): no simulate-stage `FixKind` / `fix_routes.toml` route (`INV-SG-3`/`INV-SG-7`), non-optional `DecisionCard.loss: LossMatrix` vs `Skipped(NoExecutionEffect)`, `forl-warrant` single-owner raising boundary (`INV-OWN-07`) at `card_draft`, and `BD-031` missing 405 subcase round-trip |
| 3. `KnowledgeState` home in K0 `forl-claim` | §60.3 DAG clean (0 K1→K1 edge added on `forl-contract`; `NoAuthorityFlags` in S0 `forl-types`; `ChannelValue` in `forl-gym-contract`; 0 `forl-plannermodel` → `forl-truth` path) | `R5-agy_1-03` (**STRUCTURAL**, medium): `PublicObservation` (`10_partVII_appI.md:646`) still writes generic `KnowledgeState<Quantity>`, and 6 FORL schemas still use FrankenSim's `PropertyKey` instead of FORL's `PropKey` (`INV-OWN-08`) |
| 4. Calibration unit (ADR-028, R4-13) | Every numerical bound in §10.6 reproduces; §0.8, §10.6, §66.6, §69.6, §70, `BD-287` align on unit, span, interval, fallback, and printout | `R5-agy_1-04` (**STRUCTURAL**, medium): `WP-M4-03` (holding `BD-265`/`BD-287`, codename `Retain`) omits `forl-calib` from `Owner crates:` in violation of §71.2 Rule 1 (same Rule 1 omission on `WP-M0-01` for conditional `BD-040` / `forl-fsim-worker`) |
| 5. `exposure_pnl` residual (§37.8, App. F.3, `BD-164`) | Exact summation-by-parts identity, martingale deviation wording, TOY SE/bounds, App. F.3, and `BD-164` all match to machine precision | `R5-agy_1-06` (**MARGINAL**, low): stale `/yr` suffix on `±$40–80M/yr` missed by `R4-cod_1-20` in §31.5 (`07_partIV.md:1094`) and §37.8 (`08_partV.md:1102`) |
| 6. `SeatScope` (`Site(SiteUid) \| Company`, `@{scope}`) | S0 `forl-types` owns `SeatScope`; `SeatBinding`, `SeatSpec`, `VerbRow.scopes`, `effect_prepare.scopes` aligned; 0 `SiteId` hits plan-wide | `R5-agy_1-01` (**STRUCTURAL**, high): `DecisionCard`, `HumanAuthorityToken`, and `EffectIntent` still hardcode `pub site: SiteUid`, blocking `SeatScope::Company` seats; §41.4 line 155 still reads `prepare:{class}@{site}` |
| *(Outside the 6 bullets — R4-cod_1-01 residual)* | `INV-RET-06`, `G-M0-FORECAST`, and `PO-RET-04`'s Verification cell use proven commit time | `R5-agy_1-05` (**MARGINAL**, medium): `PO-RET-04`'s Statement column (`02_partII.md:868`) still says `recorded` instead of proven commit time, contradicting `INV-RET-06` and its own Verification cell; §52.4 (`10_partVII_appI.md:1560-1562`) omits proven commit time |

---

## 2. Proposals (Ordered by Severity; STRUCTURAL First Within Each Tier)

### `R5-agy_1-01` · High · **STRUCTURAL** · Consistency / Architecture

- **Title:** Generalize `DecisionCard`, `HumanAuthorityToken`, and `EffectIntent` from `site: SiteUid` to `scope: SeatScope`, and fix remaining `prepare:{class}@{site}` in §41.4
- **Target:** `planning/plan_parts/09_partVI.md`
  - §41.4 (line 155), anchor: `sessions holding prepare:{class}@{site}`
  - §43.3 (line 718), anchor: `pub class: DecisionClassId, pub site: SiteUid, pub universe: AuthorityUniverse`
  - §44.3 (lines 946, 959), anchors: `pub struct HumanAuthorityToken { ... pub site: SiteUid,` and `pub struct EffectIntent { pub card: CardId, pub site: SiteUid,`
- **Rationale:**
  Round 4 (`R4-agy_1-06`, `R4-agy_1-08`) placed `SeatScope` (`Site(SiteUid) | Company`, §33.2) in S0 `forl-types` (`12_partIX.md:617`, `BD-029`), updated `SeatSpec` (`08_partV.md:343`) from `site: SiteId` to `scope: SeatScope`, and updated `VerbRow.scopes` (`09_partVI.md:93`) and `effect_prepare.scopes` (`09_partVI.md:119`) from `@{site}` to `@{scope}` (`scope = site:<SiteUid> | company`). Likewise, §44.2 item 4 (`09_partVI.md:914`) already states *"A token names a role at a scope"*, `ApproverSessionCert` (`09_partVI.md:943`) carries `pub scope: ScopeRef /* role@scope */`, and `DecisionCard.authority` (`09_partVI.md:732`) already speaks of `scope`.

  However, the three core card/authority structs in Part VI still hardcode a single-refinery `pub site: SiteUid`:
  1. `DecisionCard` (`09_partVI.md:718`, in `forl-gym-contract`)
  2. `HumanAuthorityToken` (`09_partVI.md:946`, in `forl-warrant`)
  3. `EffectIntent` (`09_partVI.md:959`, in `forl-warrant`)

  As written, no company-scoped seat (`SeatScope::Company` — `CapitalAllocator` for `DC-CAPEX`, `Controller`/Treasury for `DC-FIN-CLOSE`/`DC-HEDGE`/`DC-RIN-RETIRE`, or W2 shared `CrudeTrader`/`ProductMarketer` for cross-site crude/product allocation) can construct a `DecisionCard`, emit an `EffectIntent` from `effect_prepare` under `prepare:{class}@{scope}`, or receive a signed A2 `HumanAuthorityToken` bound to a company-scoped `ApproverSessionCert` without fabricating a single-refinery `SiteUid`. Both `forl-gym-contract` and `forl-warrant` already depend on S0 `forl-types` (§60.3 lines 641–642), so switching these three fields to `pub scope: SeatScope` introduces **zero new crate edges** and closes the schema contract end to end. Simultaneously fix the missed `prepare:{class}@{site}` cell in §41.4 line 155.

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -152,7 +152,7 @@
 | Kind | May change | Universe | Who may call it | Examples |
 |---|---|---|---|---|
 | Read | nothing | Real, Gym | any session, within its access class | `why`, `what_binds`, `sitrep` |
 | Simulate | a private fork (`WhatIfWorld` or sandbox), marked `gate_eligible = false` | Real (what-if), Gym (sandbox) | any session; charged to its budget | `whatif`, `sandbox_step` |
-| Prepare | FORL's own quarantine and ledger: Claims, cards, `EffectIntent` drafts, forecasts, handoffs; never an external system | Real, Gym | sessions holding `prepare:{class}@{site}` | `card_draft`, `effect_prepare` |
+| Prepare | FORL's own quarantine and ledger: Claims, cards, `EffectIntent` drafts, forecasts, handoffs; never an external system | Real, Gym | sessions holding `prepare:{class}@{scope}` (`site:<SiteUid> \| company`, §33.2) | `card_draft`, `effect_prepare` |
 | Dispatch | an external system, through `forl-warrantd` and an adapter | Real (dormant under OPEN-OWN-01 (a)); in the gym the simulator executes | never an agent session in the Real universe: the A2 human release, or the checker at A3/A4 | `warrant release` |
@@ -715,7 +715,7 @@
 ```rust
 pub struct DecisionCard {                    // forl-gym-contract; identical in both universes
     pub id: CardId,                          // "<period>/card-<seq>" + Digest32 (R1 §4)
-    pub class: DecisionClassId, pub site: SiteUid, pub universe: AuthorityUniverse, // Real | Gym
+    pub class: DecisionClassId, pub scope: SeatScope, pub universe: AuthorityUniverse, // Real | Gym; SeatScope in forl-types (S0, §33.2)
     pub anchor: AsKnownAt,                   // every input read at or before this instant (G-HELM-4)
@@ -943,7 +943,7 @@
 pub struct ApproverSessionCert { pub id: CertId, pub role: HumanRoleId, pub scope: ScopeRef /* role@scope */,
     pub device_key: PublicKeyRef, pub expires_utc: UtcInstant /* ≤ 12 h; OPEN-OWN-19 rules TTL [U] */,
     pub root_sig: Signature /* presence ceremony on Z-SIGNER, §44.2 */ }
-pub struct HumanAuthorityToken { pub id: TokenId, pub human: HumanId, pub role: HumanRoleId, pub site: SiteUid,
+pub struct HumanAuthorityToken { pub id: TokenId, pub human: HumanId, pub role: HumanRoleId, pub scope: SeatScope,
     pub class: DecisionClassId, pub effect: Digest32 /* the frozen EffectIntent digest */, pub nonce: [u8; 32],
     pub expires_utc: UtcInstant /* ≤ 15 min at A2 */, pub session_cert: CertId /* root → cert → token, 303 */,
     pub key: PublicKeyRef, pub sig: Signature /* single use, INV-WAR-14 */ }
@@ -956,7 +956,7 @@
 pub struct GymApproval { pub season: SeasonId, pub seat: SeatId, pub principal: SimPrincipalId,
     pub card: CardId, pub act: HumanActId } // no From/Into to AuthorityProof
                                                                                       // (compile_fail; INV-WAR-3)
-pub struct EffectIntent { pub card: CardId, pub site: SiteUid, pub class: DecisionClassId,
+pub struct EffectIntent { pub card: CardId, pub scope: SeatScope, pub class: DecisionClassId,
     pub requested_level: AutonomyLevel /* checked at 312 */, pub payload_digest: Digest32, pub target: AdapterId,
     pub prepared_by: AgentPrincipal, pub witness: WitnessRef, pub universe: AuthorityUniverse }  // R2-agy_1-12
```

---

### `R5-agy_1-02` · High · **STRUCTURAL** · Consistency / Correctness

- **Title:** Complete the refusal-405 simulation-skip guard contract: add a simulate-stage `FixKind` route (`INV-SG-3`/`INV-SG-7`), make `DecisionCard.loss` optional for `Skipped(NoExecutionEffect)`, bind `forl-warrant` as single raising owner (`INV-OWN-07`), and include 405 subcases in `BD-031`
- **Target:**
  - `planning/plan_parts/12_partIX.md` §60.9 (lines 813–833, 865), anchors: `pub enum FixKind {`, `Every FixKind variant has a route in registries/fix_routes.toml`, `| 401–408 |`
  - `planning/plan_parts/09_partVI.md` §43.2 (line 700), §43.3 (lines 722, 739–741), §43.4 (line 762), anchors: `| card | card_draft`, `pub loss: LossMatrix,`, `pub simulation: SimulationRecord,`, `| Simulation-skip guard |`
  - `planning/plan_parts/14_partXI.md` §72.7 (`BD-031`, line 962; generator source `planning/plan_parts/gen_partXI/beads_a.txt` line 136), anchor: `Round-trip the 201, 211, 212, 302 and 403 subcases`
- **Rationale:**
  Round 4 Lead Ruling 8 cleanly resolved the simulation-skip guard as two subcases of 405 (`simulate_skipped_with_effect`, `loss_matrix_unsimulated`) without minting a new code or mislabelling a FORL guard as `G-HELM-8`. That ruling stands untouched. However, four concrete contract edges around those two subcases were left open in the sweep:
  1. **Missing `FixKind` / `fix_routes.toml` route (`INV-SG-3`, `INV-SG-7`).** Under §60.9 (`12_partIX.md:808–810, 823–833`) and `INV-SG-7` (`09_partVI.md:430`), every refusal and overriding subcase carries a typed `fix: FixKind` routed in `registries/fix_routes.toml`, and a workflow refusal may not fall back to `Fix::None` when an installed surface can perform the remedy. Neither §60.9's 401–408 row (`12_partIX.md:865`) nor `FixKind` (`12_partIX.md:813–818`) defines a remedy for `simulate_skipped_with_effect` or `loss_matrix_unsimulated` — in fact, **none of the 22 `FixKind` variants routes to any simulate-stage verb** (`plan_solve`, `whatif`, or gym `sandbox_step`). Adding `RunSimulation` to `FixKind`, routing it in `fix_routes.toml` to the installed simulate verb (`plan_solve` from M1; `whatif` / `sandbox_step` when installed), and attaching it to both 405 subcases closes the `INV-SG-3`/`INV-SG-7` gap without minting any refusal code or gate ID.
  2. **`DecisionCard.loss: LossMatrix` vs `Skipped(NoExecutionEffect)`.** In `09_partVI.md:722, 739–741`, `DecisionCard` declares a non-optional `pub loss: LossMatrix` alongside `simulation: SimulationRecord` (`Ran { ... } | Skipped(NoExecutionEffect)`). A legitimate no-execution-effect card that skips simulation has no simulate-stage `LossMatrix`; forcing a non-optional field invites placeholder matrices that contradict `loss_matrix_unsimulated`. Changing `pub loss: Option<LossMatrix>` (`None` when `Skipped(NoExecutionEffect)`; `Some` backed by a simulate-stage record when `Ran`; mismatch refuses 405 `loss_matrix_unsimulated`) aligns the schema with the guard.
  3. **Single-owner raising boundary (`INV-OWN-07`).** `12_partIX.md:806` defines `RefusalRow.owner` as `"the one crate that raises it"` and assigns `401–408` solely to `forl-warrant`. Yet §43.4 (`09_partVI.md:762`) refuses at card drafting (`card_draft`, exercised in `forl-surface` by `BD-196`). Because `forl-surface` already depends on `forl-warrant` (§60.3 line 672), specifying that `forl-warrant` exports the pure simulation-skip card guard (invoked by `forl-surface` at `card_draft` and re-checked by `forl-warrant::check()` at `effect_prepare`) preserves `INV-OWN-07`'s single-owner rule with zero new crate edges, and adds `405` (subcases) to §43.2's `card`-stage typical refusals.
  4. **`BD-031` registry round-trip coverage.** `BD-031` (`14_partXI.md:962`) explicitly round-trips `"the 201, 211, 212, 302 and 403 subcases and their typed remedies"` but omits Round 4's two 405 subcases.

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ -815,7 +815,7 @@
     AddMeasurement, DeclareIntegralPeriod, DeclarePrecedence, ResolveEffectFirst, RegisterStudy, ObtainRights,
     ReplanAfter { winner: MoveId, at: SimTimeNs }, // re-read state after the winning move
     AttachAdmissibleClaimOrRemoveDecisiveness,
-    ResolveOrAcknowledgeGap, SourceBinaryInteraction { pair: SpeciesPair }, UseAttestedOsEntropy }
+    ResolveOrAcknowledgeGap, RunSimulation, SourceBinaryInteraction { pair: SpeciesPair }, UseAttestedOsEntropy }
 ```
 
 Lint: every code used in a crate exists here (INV-OWN-07); alias and retired codes are never reissued; a `fix`
@@ -824,8 +824,9 @@
 `HumanAct`, a retry of the refusing verb with typed parameter changes, or a host or manifest remedy with
 `Fix::None { why }`. Registered routes include `OpenReconCase` → `investigate_open`, `RegisterStudy` →
 `study_declare`, `ObtainGrant` → authorized admin `grant sign`, `ReplanAfter` → `sitrep` or `state_query`,
-and `AddMeasurement` → `effect_prepare --class DC-LAB` where that verb is installed. Parameter retries cover
-`SupplyInput`, `NarrowDomain`, `RaiseWorkBudget`, `Reanchor`, `NarrowClaim`, `ResolveEffectFirst`,
+`RunSimulation` → `plan_solve` (from M1; `whatif` or gym `sandbox_step` where installed), and `AddMeasurement`
+→ `effect_prepare --class DC-LAB` where that verb is installed. Parameter retries cover `SupplyInput`,
+`NarrowDomain`, `RaiseWorkBudget`, `Reanchor`, `NarrowClaim`, `ResolveEffectFirst`,
 `AttachAdmissibleClaimOrRemoveDecisiveness` and `ResolveOrAcknowledgeGap`. `UseAttestedOsEntropy`,
 `UseAdmittedPin`, `RerunOnAdmittedCatalogue`, `DeclareIntegralPeriod`, `DeclarePrecedence`, `FixBasisMap`,
 `SourceBinaryInteraction` and `ObtainRights` are host or manifest remedies. Preserve 705 → `confirm_commit`
@@ -862,7 +863,7 @@
 | **215** | **pack_unacknowledged_gap** (Band-B certification review requested for a certified term resting on Unknown, Stale or conflicted evidence without acknowledgment); fix `ResolveOrAcknowledgeGap` | Evidence | 3 | forl-warrant | §44.7 |
 | 301–313 | info_wall … unadjudicated_imported_text (R1 order); 302 (class in scope) includes `class_misdeclared` when the declared class differs from the effect-derived class (e.g. DC-WO on a safety-critical deferral, §21.9, §44.3). The typed fix names the derived class and its valid draft action or required human act | Authority | 7 | warrant, warrantd | B4 |
 | 314 | sealed_truth_access | Authority | 7 | forl-truth | B1 `FORL-OBS-302` |
-| 401–408 | isa_l0_l2_or_sis_write … regulated_attestation; 403 `release_without_coa` includes `stale_quality_generation` and `coverage_exhausted` (§20.6); fix routes to the applicable retest or off-spec remedy. 405 is Warrant's feasibility-witness refusal. Its simulation-skip guard subcases (§43.4; lead ruling R4-8) are `simulate_skipped_with_effect` (`Skipped(NoExecutionEffect)` on a card that has an execution-effect alternative) and `loss_matrix_unsimulated` (`Ran`, but no simulate-stage record behind the `LossMatrix`); G-HELM-7 stays mining's scenario-set guard (§66.7) | Safety | 7 | forl-warrant | B4 |
+| 401–408 | isa_l0_l2_or_sis_write … regulated_attestation; 403 `release_without_coa` includes `stale_quality_generation` and `coverage_exhausted` (§20.6); fix routes to the applicable retest or off-spec remedy. 405 is Warrant's feasibility-witness refusal. Its simulation-skip guard subcases (§43.4; lead ruling R4-8) are `simulate_skipped_with_effect` (`Skipped(NoExecutionEffect)` on a card that has an execution-effect alternative) and `loss_matrix_unsimulated` (`Ran` without a backing simulate-stage record or matching `LossMatrix`), both with subcase fix `RunSimulation` (`plan_solve` / `whatif` / `sandbox_step` per phase) and raised via `forl-warrant`'s pure card check called from `card_draft` and `effect_prepare`; G-HELM-7 stays mining's scenario-set guard (§66.7) | Safety | 7 | forl-warrant | B4 |
```

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -697,7 +697,7 @@
 | Stage | Verbs | Writes | Real universe | Gym universe | Typical refusals |
 |---|---|---|---|---|---|
 | ask | `ask <kind>` (flagged) or the verbs it compiles to; `sitrep`, `what_binds`, `why_not` | nothing | same | same | 510, 703, 112 |
 | simulate | `plan_solve`, `whatif --estimate-only`, `whatif`, `crn_pair` / `sandbox_*` | private fork, `gate_eligible=false` (`plan_solve` writes only its `PlanCertificate`) | `WhatIfWorld` and `PlannerModel` from Actor channels | sandbox of a seeded world | 407, 903, 314, 211 |
-| card | `card_draft`, `forecast_register`, `handoff` (incl. `--reply`), `abstain` | card + forecasts in FORL's ledger (Prepare) | quarantine until adopted (A1) | `AgentMove::Decide(DecisionCardLite)`, `Handoff`, `HandoffReply`, `Abstain` (R2-agy_1-04 corrects R1's nonexistent `AgentMove::Card`) | 707, G-HELM-1..7 |
+| card | `card_draft`, `forecast_register`, `handoff` (incl. `--reply`), `abstain` | card + forecasts in FORL's ledger (Prepare) | quarantine until adopted (A1) | `AgentMove::Decide(DecisionCardLite)`, `Handoff`, `HandoffReply`, `Abstain` (R2-agy_1-04 corrects R1's nonexistent `AgentMove::Card`) | 707, 405 (simulation-skip subcases), G-HELM-1..7 |
 | authorize | `effect_prepare` → `EffectIntent`; human act on Z-SIGNER, or `check()` at A3/A4 | `EffectIntent` (digest frozen) | role-bound A2 token, grant + receipt, or P ratification | `GymApproval` from an environment-run principal | 302–312, 401–408 |
@@ -719,7 +719,7 @@
     pub anchor: AsKnownAt,                   // every input read at or before this instant (G-HELM-4)
     pub question: String,                    // one sentence a role-holder would ask
     pub alternatives: Vec<Alternative>,      // always DoNothing (G-HELM-2); BuyInformation if any info option exists
-    pub loss: LossMatrix,                    // alternatives × scenarios on CRN pairs; one scenario set (G-HELM-7)
+    pub loss: Option<LossMatrix>,            // Some(..) when simulation = Ran (one scenario set, G-HELM-7); None iff Skipped(NoExecutionEffect)
     pub recommendation: Option<AltId>, pub conditional_on: Vec<InfoOptionId>,
@@ -736,9 +736,9 @@
                                              // states, IW-27 outcome, evidence class); information only, never an
                                              // authority input (INV-WAR-3; 309); empty means "no qualified record"
     pub simulation: SimulationRecord,        // Ran { plan: Option<PlanCertificateRef>, forks: Vec<Digest32> } |
-                                             // Skipped(NoExecutionEffect); §43.4's simulation-skip guard refuses 405
-                                             // `simulate_skipped_with_effect` or `loss_matrix_unsimulated`
+                                             // Skipped(NoExecutionEffect); §43.4's pure `forl-warrant` card guard
+                                             // refuses 405 `simulate_skipped_with_effect` or `loss_matrix_unsimulated`
+                                             // (fix: `RunSimulation`, §60.9)
     pub refusals: Vec<RefusalPayload>,       // every refusal met while drafting stays on the card
@@ -759,7 +759,7 @@
 | G-HELM-5 | A top-3 sensitivity input is `Assumed` | banner "decision rests on assumption X" |
 | G-HELM-6 | EVSI shown without its Monte Carlo SE or status | refuse the info column |
 | G-HELM-7 | Regret computed on a different scenario set from the alternatives' values | refuse |
-| Simulation-skip guard | Two subcases of 405, the feasibility-witness refusal (§60.9). `simulate_skipped_with_effect`: `simulation = Skipped(NoExecutionEffect)` on a card that has a physical or commercial execution-effect alternative. `loss_matrix_unsimulated`: `simulation = Ran`, but no simulate-stage record stands behind the `LossMatrix`. No new code or gate id; G-HELM-7 keeps its own scenario-set row above (R4-cc_J-07; lead ruling R4-8). Exercised by BD-196 | refuse the card with 405 and the subcase |
+| Simulation-skip guard | Two subcases of 405, the feasibility-witness refusal (§60.9; raised by `forl-warrant`'s pure card check, called by `forl-surface` at `card_draft` and re-checked at `effect_prepare`). `simulate_skipped_with_effect`: `simulation = Skipped(NoExecutionEffect)` on a card that has a physical or commercial execution-effect alternative. `loss_matrix_unsimulated`: `simulation = Ran` without a backing simulate-stage record or `Some(LossMatrix)` (or `Some(LossMatrix)` with `Skipped`). Typed fix: `FixKind::RunSimulation` (§60.9). No new code or gate id; G-HELM-7 keeps its own scenario-set row above (R4-cc_J-07; lead ruling R4-8). Exercised by BD-196 | refuse the card with 405 and the subcase |
```

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -962,1 +962,1 @@
-| BD-031 | 0 | `RefusalCode` and `registries/refusals.toml` with generated catalogue (§60.9) | BD-029, BD-020 | Rows carry code, key, class, exit, owner, typed `fix`, status. Lint (INV-OWN-07) fails on: an unregistered code in source; reissue of retired 507 or of alias 604, 708, 811; a `fix` that clamps; an exit outside the family rule without a listed exception. Round-trip 702 subcase overrides and preserve the base exit 2; registries enforce listed family exceptions. Prove 214/215/719/927 names resolve, with a typed fix and owner each. Round-trip the 201, 211, 212, 302 and 403 subcases and their typed remedies; each entrant remedy resolves to the installed verb for its phase. | refusal gate |
+| BD-031 | 0 | `RefusalCode` and `registries/refusals.toml` with generated catalogue (§60.9) | BD-029, BD-020 | Rows carry code, key, class, exit, owner, typed `fix`, status. Lint (INV-OWN-07) fails on: an unregistered code in source; reissue of retired 507 or of alias 604, 708, 811; a `fix` that clamps; an exit outside the family rule without a listed exception. Round-trip 702 subcase overrides and preserve the base exit 2; registries enforce listed family exceptions. Prove 214/215/719/927 names resolve, with a typed fix and owner each. Round-trip the 201, 211, 212, 302, 403 and 405 (`simulate_skipped_with_effect`, `loss_matrix_unsimulated`) subcases and their typed remedies; each entrant remedy resolves to the installed verb for its phase. | refusal gate |
```
*(Generator note: apply the corresponding `BD-031` acceptance update in `planning/plan_parts/gen_partXI/beads_a.txt` under `@ types_ref` and regenerate `14_partXI.md`.)*

---

### `R5-agy_1-03` · Medium · **STRUCTURAL** · Consistency / Correctness

- **Title:** Fix non-compiling generic `KnowledgeState<Quantity>` in `PublicObservation` (Lead Ruling 9) and replace FrankenSim's `PropertyKey` with FORL's `PropKey` across six FORL schemas (`INV-OWN-08`)
- **Target:**
  - `planning/plan_parts/10_partVII_appI.md` §49.5 (line 646), §49.6 (line 714), §51.3 (lines 1253, 1255), anchors: `key: PropertyKey, value: KnowledgeState<Quantity>,`, `fn as_known_at(source: SourceId, key: PropertyKey,`, `pub struct DeclaredPrior { key: PropertyKey,`, `sensitive_to: Vec<PropertyKey>,`
  - `planning/plan_parts/05_partIII_c.md` §22.5 (line 966), anchor: `pub struct EffluentReport { outfall: OutfallId, param: PropertyKey,`
  - `planning/plan_parts/07_partIV.md` §29.7 (line 627), anchor: `quantity: PropertyKey, limit: LimitSpec,`
- **Rationale:**
  1. **Generic `KnowledgeState<Quantity>` breaks Lead Ruling 9's canonical type.** Lead Ruling 9 settled `KnowledgeState` in K0 `forl-claim` (`06_partIII_d.md:120`, `12_partIX.md:625`) as a **non-generic** enum: `Known { v: Value, u: Uncertainty } | Pending { expected_at: SimTimeNs } | Unknown | Stale { v: Value, age: SimDurationNs } | Redacted { reason: RedactReason }`. Yet `PublicObservation` in `forl-ingest` (`10_partVII_appI.md:646`, which depends on `forl-claim`) still declares `value: KnowledgeState<Quantity>`, which does not compile against K0 `forl-claim::KnowledgeState`.
  2. **`PropertyKey` vs `PropKey` violates `INV-OWN-08`.** In Part VIII (`11_partVIII.md:65`), `PropertyKey` is explicitly FrankenSim's `fs-matdb` type (`crates/fs-matdb/src/lib.rs:581`), whereas FORL's own registered property key is `PropKey` (`02_partII.md:46`, `02_partII.md:598`, `05_partIII_c.md:559`, `06_partIII_d.md:153–154`, `11_partVIII.md:350`). Under `ADR-016` / `INV-OWN-08`, no upstream FS type may appear in a durable FORL schema. Six FORL schema lines across Parts III.c, IV, and VII still name `PropertyKey` instead of `PropKey`.

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -643,7 +643,7 @@
     receipts: Vec<Digest32>, parser: ParserId /* name@semver + commit */, supersedes: Option<VintageId> }
 pub struct PublicObservation { source_id: SourceId, vintage: VintageId, stamp: QuadTemporalStamp,
     subject: SubjectRef,               // SiteUid | UnitId | LegalEntityId | Padd | Province | Region | Corridor | Pixel
-    key: PropertyKey, value: KnowledgeState<Quantity>, lane: EvidenceLane,
+    key: PropKey, value: KnowledgeState, lane: EvidenceLane,  // K0 forl-claim::KnowledgeState (§9.6, §24.4)
     event_class: Option<EventObservationClass>, evidence: EvidenceClass, rights: RightsLabel }
@@ -711,7 +711,7 @@
 // Spine name SimTimeNs (ADR-024); R1 writes Tick.
 pub struct QuadTemporalStamp { axis: TimeAxis /* Utc for public data */, valid: (SimTimeNs, SimTimeNs),
     collected: Option<SimTimeNs>, available: SimTimeNs, recorded: SimTimeNs, vintage: Option<VintageId> }
-fn as_known_at(source: SourceId, key: PropertyKey, t_dec: SimTimeNs) -> Result<PublicObservation, Refusal>;
+fn as_known_at(source: SourceId, key: PropKey, t_dec: SimTimeNs) -> Result<PublicObservation, Refusal>;
 // returns the latest vintage with available <= t_dec; any read with available > t_dec refuses with 510
@@ -1250,9 +1250,9 @@
     no_authority: NoAuthorityFlags,            // five fields, hard false (R1 §4.6)
     rights: RightsLabel,                         // union of input rights (INV-DATA-07)
 }
-pub struct DeclaredPrior { key: PropertyKey, dist: PriorDist, basis: EvidenceClass /* Transferred | Elicited | Assumed */,
+pub struct DeclaredPrior { key: PropKey, dist: PriorDist, basis: EvidenceClass /* Transferred | Elicited | Assumed */,
     source: Option<SourceId>, rationale: String }
-pub enum RobustnessVerdict { ArchetypeRobust { win_stability: f64 }, ModelConditional { sensitive_to: Vec<PropertyKey>,
+pub enum RobustnessVerdict { ArchetypeRobust { win_stability: f64 }, ModelConditional { sensitive_to: Vec<PropKey>,
     voi_hint: Option<MeasurementHint> } }
```

```diff
--- a/planning/plan_parts/05_partIII_c.md
+++ b/planning/plan_parts/05_partIII_c.md
@@ -963,7 +963,7 @@
 // `certifier: HA-TITLEV-ACC, HA-RFS-COMPLIANCE, ...`.
 pub struct FencelineWindow { station_set: Vec<SamplerId>, window: (CivilDate, CivilDate) /* 14 d */,
     c_ugm3: BTreeMap<SamplerId, Claim<Fixed>>, delta_c: Claim<Fixed>, rolling_annual_delta_c: Claim<Fixed> }
-pub struct EffluentReport { outfall: OutfallId, param: PropertyKey, limit_lb_per_kbbl: Fixed, production_kbbl: i64,
+pub struct EffluentReport { outfall: OutfallId, param: PropKey, limit_lb_per_kbbl: Fixed, production_kbbl: i64,
     measured: Claim<Fixed>, period: (CivilDate, CivilDate) }
```

```diff
--- a/planning/plan_parts/07_partIV.md
+++ b/planning/plan_parts/07_partIV.md
@@ -624,7 +624,7 @@
     id: ObligationId,                         // "OBL-<source>-<seq>"
     source: ObligationSource,                 // Contract(ContractId) | Program(ProgramId, RuleEditionId) | Handoff(HandoffId)
                                               // | Permit { site: SiteUid, permit: ExternalIdLink, condition }
-    quantity: PropertyKey, limit: LimitSpec,  // averaging law per §30.2 (PerUnit | Rolling | AnnualAverage | PerBatch)
+    quantity: PropKey, limit: LimitSpec,      // averaging law per §30.2 (PerUnit | Rolling | AnnualAverage | PerBatch)
     monitor: MonitorRule,                     // CEMS | stack test | passive sampler 325A/B | DMR grab | parametric | ledger
```

---

### `R5-agy_1-04` · Medium · **STRUCTURAL** · Consistency

- **Title:** Add missing WP owner crates under §71.2 Rule 1: `forl-calib` on `WP-M4-03` (for Lead Ruling 13's `BD-265`/`BD-287`) and conditional `forl-fsim-worker` on `WP-M0-01` (for `BD-040`)
- **Target:** `planning/plan_parts/14_partXI.md`
  - §71.3 (lines 685, 721), anchors: `| WP-M0-01 | Substrate admission |` and `| WP-M4-03 | Revamp: capital and calibration (epic beads) |`
  - §72.7 (lines 981, 1553), anchors: `Owner crates: forl-runtime, xtask. Gates: G-SUB-RESOLVE` and `Owner crates: forl-capital. Gates: G-CAP-01, G-M4-CAP, G-M4-CALIB-MECH`
  - *(Generator sources: `planning/plan_parts/gen_partXI/beads_a.txt` line 172 and `beads_c.txt` line 320.)*
- **Rationale:**
  §71.2 Rule 1 (`14_partXI.md:666`) establishes a binding delivery/CI contract: *"A WP's owner crates are the only crates its beads may change, except tests and fixtures in `forl-vv`."* `BD-027` (phase LOC reconciliation), `BD-036` (`crate:<name>` labels), `BD-037` (WIP share), and §72.2 Rule 3 (`cargo test -p <crate> --test bd_nnn`) all key off WP owner crates. Auditing all 47 WPs shows two genuine Rule 1 omissions:
  1. **`WP-M4-03` omits `forl-calib`.** `WP-M4-03` carries codenames `Revamp, Retain` and owns `BD-265` (`G-M4-CALIB-MECH`) and `BD-287` (`G-M4-CALIB-CLAIM`), which implement and execute Lead Ruling 13's quarter-clustered sequential coverage interval (`n_eff = n / (1 + (m̄ − 1) ρ̂)` or quarter cluster bootstrap) and per-scope `hits, n, n_eff, quarter count` readout. M1's `BD-131` only builds CRPS, Brier, e-process, and fixed-slot scoring in `forl-calib`. Listing only `forl-capital` forbids `BD-265`/`BD-287` from modifying `forl-calib` to deliver Lead Ruling 13's estimator.
  2. **`WP-M0-01` omits conditional `forl-fsim-worker`.** `WP-M0-01` carries codenames `Piperack, Flange` and owns conditional `BD-040` (`F-TOOL fallback: FS leaves behind forl-fsim-worker`), which runs strictly before `WP-M0-10` if `BD-028` fails. Listing only `forl-runtime, xtask` forbids `BD-040` from writing the F-TOOL slices in `forl-fsim-worker`.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -682,7 +682,7 @@
 | WP-WK0-01 | Archive, owner packet, forecasts and outreach | Fenceline, Retain | WK0 | xtask (archive runbook), docs/owner, docs/delivery | — | G-DATA-SNAP-00; registered arms in §70.17 | BD-001–BD-020, BD-289, BD-342 (22) |
 | WP-WK0-02 | Workspace skeleton and Piperack foundations | Piperack, Crosscheck | WK0 | forl-types, forl-registry, forl-runtime, forl-store, forl-src, xtask | WK0-01 | G-WS-01, FS leaf-closure receipt (BD-028); registered arms in §70.17 | BD-021–BD-038 (18) |
 | WP-WK0-03 | WK0 exit | Crosscheck | WK0 | — | WK0-02 | WK0 exit record | BD-280 (1) |
-| WP-M0-01 | Substrate admission | Piperack, Flange | M0 | forl-runtime, xtask | WK0-02 | G-SUB-RESOLVE (alias G-RESOLVE), INT-AS-001, G-RT-01; registered arms in §70.17 | BD-039–BD-042, BD-281, BD-294–BD-295 (7) |
+| WP-M0-01 | Substrate admission | Piperack, Flange | M0 | forl-runtime, xtask; forl-fsim-worker (conditional: BD-040) | WK0-02 | G-SUB-RESOLVE (alias G-RESOLVE), INT-AS-001, G-RT-01; registered arms in §70.17 | BD-039–BD-042, BD-281, BD-294–BD-295 (7) |
@@ -718,7 +718,7 @@
 | WP-M3-04 | M3 exit | Crosscheck | M3 | — | M3-03 | M3 exit record | BD-259 (1) |
 | WP-M4-01 | Integrity, reliability and marked seasons (epic beads) | Pipestill, Shakedown | M4 | forl-integrity | M3-04 | FE-21 four checks, KILL-GYM-MARK; registered arms in §70.17 | BD-260–BD-262, BD-314–BD-315 (5) |
 | WP-M4-02 | Scheduling (epic beads) | Slate, Gantry | M4 | forl-plan `scheduling` | M3-04 | G-M4-SCHED, KILL-M4-MILP; registered arms in §70.17 | BD-263 (1) |
-| WP-M4-03 | Revamp: capital and calibration (epic beads) | Revamp, Retain | M4 | forl-capital | M4-01 | G-CAP-01, G-M4-CAP, G-M4-CALIB-MECH, G-M4-CALIB-CLAIM, BET-19; registered arms in §70.17 | BD-264–BD-266, BD-287, BD-323, BD-346 (6) |
+| WP-M4-03 | Revamp: capital and calibration (epic beads) | Revamp, Retain | M4 | forl-capital, forl-calib | M4-01 | G-CAP-01, G-M4-CAP, G-M4-CALIB-MECH, G-M4-CALIB-CLAIM, BET-19; registered arms in §70.17 | BD-264–BD-266, BD-287, BD-323, BD-346 (6) |
@@ -978,7 +978,7 @@
 
 #### WP-M0-01 · Substrate admission (M0; Piperack, Flange)
 
-Owner crates: forl-runtime, xtask. Gates: G-SUB-RESOLVE (alias G-RESOLVE), INT-AS-001, G-RT-01; registered arms in
+Owner crates: forl-runtime, xtask; forl-fsim-worker (conditional: BD-040). Gates: G-SUB-RESOLVE (alias G-RESOLVE), INT-AS-001, G-RT-01; registered arms in
 §70.17. Prerequisite WPs: WP-WK0-02. Plan sections: §58.7–§58.8, §59, §66.2.
@@ -1550,7 +1550,7 @@
 
 #### WP-M4-03 · Revamp: capital and calibration (epic beads) (M4; Revamp, Retain)
 
-Owner crates: forl-capital. Gates: G-CAP-01, G-M4-CAP, G-M4-CALIB-MECH, G-M4-CALIB-CLAIM, BET-19; registered arms in
+Owner crates: forl-capital, forl-calib. Gates: G-CAP-01, G-M4-CAP, G-M4-CALIB-MECH, G-M4-CALIB-CLAIM, BET-19; registered arms in
 §70.17. Prerequisite WPs: WP-M4-01. Plan sections: §32, §38, §56, §66.6.
```
*(Generator note: update the `# WP-M0-01` header in `gen_partXI/beads_a.txt` line 172 and `# WP-M4-03` header in `gen_partXI/beads_c.txt` line 320, then regenerate `14_partXI.md` so both §71.3 and §72.7 update together.)*

---

### `R5-agy_1-05` · Medium · **MARGINAL** · Consistency

- **Title:** Align `PO-RET-04`'s Statement column (and §52.4's UTC bullet) with `INV-RET-06` and `PO-RET-04`'s own Verification column on **proven commit time** (`R4-cod_1-01` residual)
- **Target:**
  - `planning/plan_parts/02_partII.md` §10.10 (line 868), anchor: `| PO-RET-04 | The ledger is append-only and hash-chained; every scored registration had recorded before`
  - `planning/plan_parts/10_partVII_appI.md` §52.4 (lines 1560–1562), anchor: `release_due_utc supplies the pinned UTC cutoff in INV-RET-06.`
- **Rationale:**
  `R4-cod_1-01` settled that admissibility and `Forecast` vs `Nowcast` classification depend on **proven commit time** (the latest of ledger `recorded` and each verified RFC 3161 receipt's latest possible issuance time on UTC, or the sealed season-log position on Sim), and updated `INV-RET-06` (`02_partII.md:858–864`), `G-M0-FORECAST` (`02_partII.md:845`, `13_partX.md`), and `PO-RET-04`'s Verification column (`02_partII.md:868`). However, `PO-RET-04`'s Statement column on the same line still writes `recorded` instead of `proven commit time`, contradicting both `INV-RET-06` and its own Verification cell, and §52.4's summary bullet omits naming proven commit time. Because `INV-RET-06` and `G-M0-FORECAST` already carry the authoritative contract, this is a local consistency cleanup (**MARGINAL**).

```diff
--- a/planning/plan_parts/02_partII.md
+++ b/planning/plan_parts/02_partII.md
@@ -865,7 +865,7 @@
 
 | PO | Statement | Verification | If violated |
 |---|---|---|---|
-| PO-RET-04 | The ledger is append-only and hash-chained; every scored registration had `recorded` before the pinned cutoff and actual first availability, and every `Forecast` had `recorded` < its outcome's valid-time start, on its own axis; no published score pools lead classes; as-of replay is bit-identical | chain audit; planted late and mid-period registrations land in the right class or refuse, 100%; a planted pre-start ledger `recorded` with one post-start receipt scores only as a `Nowcast` and never counts toward G-M0-FORECAST's `Forecast` threshold | Quarantine the segment |
+| PO-RET-04 | The ledger is append-only and hash-chained; every scored registration had its proven commit time (INV-RET-06) before the pinned cutoff and actual first availability, and every `Forecast` had its proven commit time < its outcome's valid-time start, on its own axis; no published score pools lead classes; as-of replay is bit-identical | chain audit; planted late and mid-period registrations land in the right class or refuse, 100%; a planted pre-start ledger `recorded` with one post-start receipt scores only as a `Nowcast` and never counts toward G-M0-FORECAST's `Forecast` threshold | Quarantine the segment |
```

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -1557,9 +1557,9 @@
 **Mechanics (DESIGN; IW-18).**
 - Each registration is hashed into a chain and time-stamped under RFC 3161 by two TSAs (§10.2 `receipts`) before the
   resolving release.
-- `release_due_utc` supplies the pinned UTC cutoff in INV-RET-06. At registration and scoring, reject at or after the
-  earlier of that time or the outcome's first availability (510; INV-DATA-12). Compute `Forecast` before valid-time
-  start and `Nowcast` from valid-time start to the cutoff. Score the classes separately and report lead hours.
+- `release_due_utc` supplies the pinned UTC cutoff in INV-RET-06. At registration and scoring, test the proven commit
+  time (latest of `recorded` and both receipts' latest issuance times) against the earlier of that cutoff or the
+  outcome's first availability (510; INV-DATA-12); classify `Forecast` strictly before valid-time start and `Nowcast`
+  from valid-time start to the cutoff, frozen at admission. Score the classes separately and report lead hours.
```

---

### `R5-agy_1-06` · Low · **MARGINAL** · Consistency

- **Title:** Remove stale `/yr` suffix on the `±$40–80M` inventory price-shock variance pool in §31.5 and §37.8 (`R4-cod_1-20` residual)
- **Target:**
  - `planning/plan_parts/07_partIV.md` §31.5 (line 1094), anchor: `variance pool for inventory price lag is ±$40–80M/yr at a 200 kb/d refinery`
  - `planning/plan_parts/08_partV.md` §37.8 (line 1102), anchor: `Inventory price lag (±$40–80M/yr at R200 = 4 MMbbl × $10–20/bbl)`
- **Rationale:**
  `R4-cod_1-20` (`R4_G1_DISPOSITION.md` row `cod-20`) verified that `4 MMbbl × $10–20/bbl = ±$40–80M` is a per-shock price sensitivity rather than an annual rate (App. J.3) and corrected `01_part0_partI.md` §2.3 (line 673), §2.5 (line 701), and §2.6. Because R4-G1 owned only `01`/`02`/`11`, the two restatements in `07_partIV.md:1094` and `08_partV.md:1102` (inside §37.8) retained the stale `/yr` suffix. No gate or formula depends on the suffix.

```diff
--- a/planning/plan_parts/07_partIV.md
+++ b/planning/plan_parts/07_partIV.md
@@ -1091,7 +1091,7 @@
 - **Exposure is a requirement.** Each battery declares a mandate (`PositionMandate` from M1; `HedgeMandate` from M2
   fixtures: position limits and a CVaR budget). The IW-06
-  variance pool for inventory price lag is ±$40–80M/yr at a 200 kb/d refinery (4 MMbbl × $10–20/bbl; C066 PART),
+  variance pool for inventory price lag is ±$40–80M per $10–20/bbl price shock at a 200 kb/d refinery (4 MMbbl × $10–20/bbl; C066 PART; App. J.3),
   against a mean pool of $1.5–8M; a policy that "wins" by taking exposure wins on the market-outcome column (37.4), not
```

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ -1099,7 +1099,7 @@
 | Pool type | Examples | Scored as | Why |
 |---|---|---|---|
 | **Mean** | Giveaway, crude substitution, slate, yields, energy, scheduling, reliability (marked) | Contribution to the paired skill contrast (37.5) | Expected edge exists and pairing isolates it |
-| **Variance** | Inventory price lag (±$40–80M/yr at R200 = 4 MMbbl × $10–20/bbl); net RIN timing and position | The physical and RIN position limits and later hedge mandate are **requirements**. Formula (37.4) reports mark-to-market P&L in the exposure column | Little expected edge; selection on variance (C066, PART) |
+| **Variance** | Inventory price lag (±$40–80M per $10–20/bbl shock at R200 = 4 MMbbl × $10–20/bbl; App. J.3); net RIN timing and position | The physical and RIN position limits and later hedge mandate are **requirements**. Formula (37.4) reports mark-to-market P&L in the exposure column | Little expected edge; selection on variance (C066, PART) |
```

---

### `R5-agy_1-07` · Low · **MARGINAL** · Clarity

- **Title:** Disambiguate `R4 §8` → `RR4 §8` in §0.8 ADR-014 (and `R4 §6.5` → `RR4 §6.5` in §35.5) to eliminate the intra-sentence collision with Review Round 4 (`R4`)
- **Target:**
  - `planning/plan_parts/01_part0_partI.md` §0.8 (line 376), anchor: `*Why:* R1 cites only its basis (R4 §8). *Why (DESIGN, lead rationale recorded in R4; R1 records none):*`
  - `planning/plan_parts/08_partV.md` §35.5 (line 475), anchor: `mission loop (R4 §6.5).`
- **Rationale:**
  In `01_part0_partI.md:376`, ADR-014 uses `R4` with two different meanings ten words apart: `(R4 §8)` (copied verbatim from `R1_unified_crate_map_and_schema.md:30`, where `R4` stands for Research Report 4, cited throughout the rest of the plan as `RR4`, e.g., `01_part0_partI.md:204` and `15_appendices.md:880, 965`) immediately followed by `recorded in R4` (Review Round 4, Lead Ruling 15). The same legacy `R4 §` shorthand appears once more in `08_partV.md:475` (`R4 §6.5`, referring to `RR4` — compare `RR4 §6.6` at `06_partIII_d.md:33` and `RR4 §6` at `12_partIX.md:1391`). Using `RR4` in both places removes the collision while keeping Lead Ruling 15's text intact.

```diff
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ -373,7 +373,7 @@
   it closes U04 (FE-24) and reopens at UA-FCHEM-19. *Applies:* §58, §60.6; INV-OWN-09.
 - **ADR-014 · Upstream ask ids.** *Decision:* asks raised here are `UA-FORL-nn`; asks co-filed with chemistry keep
-  `UA-FCHEM-nn`. *Why:* R1 cites only its basis (R4 §8). *Why (DESIGN, lead rationale recorded in R4; R1 records none):* one ask carries one id across repositories, so an owner can trace
+  `UA-FCHEM-nn`. *Why:* R1 cites only its basis (RR4 §8). *Why (DESIGN, lead rationale recorded in R4; R1 records none):* one ask carries one id across repositories, so an owner can trace
   it from either side, and the repository prefix says who must accept it. Related rules: ids
```

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ -472,7 +472,7 @@
 ```
 
 - The world wakes a seat on its clock or on a trigger. This is Grid2Op's alarm pattern (RR6 §6.3) and the FSS
-  mission loop (R4 §6.5).
+  mission loop (RR4 §6.5).
```
