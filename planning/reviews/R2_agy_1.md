# Plan Review Round 2 — Reviewer `agy_1` (Gemini)

- **Scope:** Parts V, VI, and VII + Appendix I (`08_partV.md`, `09_partVI.md`, `10_partVII_appI.md`), plus a whole-plan pass on **Emphasis 1 (Agent-Native Operation)** and cross-part consistency/dedupe touchpoints (`01_part0_partI.md`, `02_partII.md`, `05_partIII_c.md`, `06_partIII_d.md`, `07_partIV.md`, `12_partIX.md`, `14_partXI.md`, `15_appendices.md`).
- **Round-1 dispositions checked:** `R1_G1_DISPOSITION.md`, `R1_G3_DISPOSITION.md`, `R1_G4_DISPOSITION.md`, `R1_agy_1_DISPOSITION_III_IV.md`, `R1_cod_1_DISPOSITION.md`, `R1_SWEEP.md`. Nothing already settled in Round 1 is re-proposed unless an unpatched contradiction or missed file remained after the sweep (flagged explicitly where applicable).
- **Binding brief respected:** `planning/PLAN_SPINE.md` (no spine decision is re-opened).

---

## Executive Summary: Whole-Plan Emphasis 1 Verdict (Agent-Native Operation)

> **Question:** *Can a fresh AI agent run a refining company end to end from the Sightglass surface alone today, without reading prose or hitting unrepresented gaps?*
> **Verdict:** **Not yet.** The Round-1 plan has an unusually strong epistemic, safety, and authority architecture, but six concrete surface-level gaps currently prevent a fresh agent from closing the end-to-end loop:

1. **No optimizer or reconciliation verb on the surface (`R2-agy_1-01`).** C128 (VER) and §35.2 / §26.1 mandate that seats act by editing cases/targets/constraints that `forl-opt` solves, and `BET-04` requires Planner agents to reconcile 1–3 wt% planner–plant gaps. Yet Sightglass's 7 clusters (§41.5) expose **zero** verb to solve an LP slate, blend LP, schedule MILP, CVC `P*` displacement sweep, or `forl-recon` update (`whatif` does not even ship until M2, and `ask` is flagged off by default).
2. **Seven of ten seats and ten of fifteen domains are read-blind (`R2-agy_1-02`).** `observe` (§41.5) is maxed at 7 plant-local tools (`claim_show`, `stream_state`, `tank_show`, `lab_pending`, `assay_show`, `balance_show`, `as_of`), leaving crude offers (`OFR-*`), forward curves, contracts, sanctions screens, permits/RVOs/RINs, MOCs/PTWs, RBI/work orders, books/covenants, active standing orders, open handoffs/cards, `quarantine_list` (explicitly referenced in §12.8!), and M0 public-atlas views unreachable.
3. **Inter-seat handoffs deadlock the gym and cannot be answered (`R2-agy_1-03`).** §43.6's worked example emits `"fix":{"verb":"forl job wait HO-0201"}` for an inter-seat handoff resolved 4 hours later by `UnitEngineer` (deadlocking `SeatAgent::wake()` in Class 8), `SeatAgent::wake()` returns only a single `AgentMove`, and there is no verb/move to reply to a handoff, re-verify a stale `ConstraintPassport`, explicitly `Abstain` with a handoff-wake trigger, or revoke a `StandingOrder`.
4. **Surface-to-registry drift breaks `INV-SG-1`, `INV-SG-3`, and `G-SG-05` before M1 starts (`R2-agy_1-04`, `R2-agy_1-07`, `R2-agy_1-28`).** `effect_prepare`'s allow-list omits 12 of 26 classes (including Band B `A2-draft` and gym-active classes); CLI verb names diverge inconsistently from `VerbRow.name`; §43.2 names non-existent `AgentMove::Card`; `Fix::Verb` and `NextAction` return shell command strings rather than structured `{verb, args}` for MCP/Seat tool callers; and M0 CLI verbs (`ingest`, `assure public`) are absent from `verbs.toml`.
5. **Cold-start agents fly blind on required slots, `PolicyIr` validity, and wake/compute budgets (`R2-agy_1-08`).** Neither `robot_docs`, `schema`, `sitrep`, nor `forl.envelope.v1` surfaces required `FixedSlot` specs before `707`, `PolicyIr` channel/actuator catalogs + dry-run replay before `711`, or remaining `wake_budget` / `work_budget` before `710`.
6. **Long-run H-000 couplings lack forward turnaround profiles and W2 company coordination (`R2-agy_1-09`), while VOI and lever-subtotal measurements suffer unbudgeted counterfactual fork explosions (`R2-agy_1-10`).**

In addition, this review catches **three Round-1 sweep regressions** (`12_partIX.md` §63.6 still carrying the circular `KDF(server_secret, BatteryId, tag)` bug; `14_partXI.md` `BD-169`/`BD-203`/`BD-204` still carrying retired G-GYM-03 / G-SG-02 / G-SG-04 rules; `15_appendices.md` App. F.7 `n=200, c=14` contradicting §45.4 `200, 12`, plus leftover `GapCause` in `09_partVI.md` §42.4), **five high-impact Part VII / Appendix I public-data improvements** (`R2-agy_1-14`..`R2-agy_1-17`, `R2-agy_1-19`), and **six structural dedupe cleanups** (`R2-agy_1-21`..`R2-agy_1-26`) eliminating ~650–850 lines of brittle duplication across parts with zero loss of technical depth.

### Proposal Index (28 Proposals, Ordered by Severity)

| ID | Severity | Category | Emphases | Primary Target | Summary |
|---|---|---|---|---|---|
| `R2-agy_1-01` | critical | architecture | 1, 2, 5 | `09_partVI.md` §41.5; `08_partV.md` §35.2–35.3 | Add `plan_solve` (with primal `--sweep`) and `recon_run` / `ModelUpdate` so seats can actually act through optimizers and close `BET-04` |
| `R2-agy_1-02` | critical | architecture | 1 | `09_partVI.md` §41.5, §41.11; `02_partII.md` §12.8 | Replace plant-only `observe` with domain-scoped typed queries (`state_query`) + `INV-SG-7` surface completeness lint |
| `R2-agy_1-03` | critical | correctness | 1, 5 | `09_partVI.md` §43.6, §41.5; `08_partV.md` §34.7, §35.3, §35.7 | Fix `forl job wait HO-0201` gym deadlock; return bounded `Vec<AgentMove>` per wake; add `HandoffReply`, passport verification, `abstain`, and `G-GYM-10` |
| `R2-agy_1-04` | critical | correctness | 1 | `09_partVI.md` §41.3, §43.2; `08_partV.md` §35.2 | Fix 14/26 `effect_prepare` allow-list, CLI-path parity (`cli_path`), `AgentMove::Card` → `Decide`, and missing `DC-PRA` in §35.2 |
| `R2-agy_1-05` | critical | correctness | Consistency | `12_partIX.md` §63.6 | Patch unfixed circular `KDF(server_secret, BatteryId, tag)` to `DesignId` + `SeedBlockId` matching `08_partV.md` §40.2 (missed in R1 sweep) |
| `R2-agy_1-06` | high | consistency | Consistency | `14_partXI.md` WP-M1-08, WP-M1-12 | Sync retired R1 gate predicates in `BD-169` (G-GYM-03), `BD-203` (G-SG-02), `BD-204` (G-SG-04) with Parts V, VI, X |
| `R2-agy_1-07` | high | architecture | 1 | `09_partVI.md` §41.6, §41.8, §42.8 | Emit structured `{verb, args}` alongside CLI string in `Fix::Verb` and `NextAction` so MCP/Seat agents never parse bash strings |
| `R2-agy_1-08` | high | feature | 1, 5 | `09_partVI.md` §41.6–41.7; `08_partV.md` §35.4 | Specify cold-start `robot_docs` payload, pre-flight `--dry-run` / `PolicyIr` replay test, `FixedSlot` discovery, and envelope `budget` telemetry |
| `R2-agy_1-09` | high | architecture | 2, 5 | `09_partVI.md` §42.4, §42.8; `08_partV.md` §35.7, §39.5 | Add forward turnaround/derate `schedule` to `ConstraintPassport` and W2 inter-site handoffs + `--scope company` views |
| `R2-agy_1-10` | high | correctness | 2 | `08_partV.md` §35.6, §37.8 | Bound unbudgeted full-tail counterfactual fork explosions in VOI (§35.6) and lever subtotals (§37.8) via sealed sampling + `AuditCostColumns` |
| `R2-agy_1-11` | high | architecture | 1, 5 | `12_partIX.md` §60.3; `09_partVI.md` §41.6 | Add `wire` dependency & `SurfaceBackend` RPC/in-process seam to `forl-surface` and `forl-cli` while preserving `INV-OWN-03` |
| `R2-agy_1-12` | high | correctness | 1 | `09_partVI.md` §43.4, §44.3, §44.7 | Add `site`/`requested_level`/`ApproverSessionCert` to §44.3; exempt `DoNothing`/`BuyInformation` from 405; split Band-B unacknowledged-gap code from 408 |
| `R2-agy_1-13` | high | correctness | Consistency, 4 | `09_partVI.md` §45.4; `15_appendices.md` App. F.7 | Reconcile `n=200, c=14` vs `200, 12` OC contradiction; fix low-volume salt-calendar saturation formula (`λ_class`) + shadow-replay salt lane |
| `R2-agy_1-14` | high | feature | 3 | `10_partVII_appI.md` §48.3, §52.2, §52.4, App. I | Catalogue missing government feeds required by FORL's own gates (OFAC SDN, Canada SEMA, eCFR API, Argonne GREET `[U]`) and promote Tier-A `SRC:EIA-17` to `F7-pub` |
| `R2-agy_1-15` | high | correctness | 3 | `10_partVII_appI.md` §49.8, App. I | Fix Appendix I `PP` violations of D10-v2 (5 Tier-C state rows tagged `PP`, 6 §52.6 Tier-A/B-at rows missing `PP`), PUDL `{at}` on `FED-03`/`-04`, and `EIA-02` key flag |
| `R2-agy_1-16` | high | feature | 3, 5 | `10_partVII_appI.md` §49.4, §49.7, §49.8 | Add holiday-aware source-cadence watchdog (`G-DATA-CADENCE-01`), pin stratum-3b blind holdouts for static M0-core families, and specify WK0 `.accdb` CSV extraction |
| `R2-agy_1-17` | high | correctness | 2, 3 | `10_partVII_appI.md` §52.2, §52.5 | Remove ceiling-saturation bias in `G-M1-REVEALED-SLATE` and specify linear-system complementary-suppression audit for `GRD-PUB-03` |
| `R2-agy_1-18` | medium | feature | 1, 2, 5 | `09_partVI.md` §41.5, §42.9 | Add deterministic dev-lane `crn_pair --diff` trajectory diff (`G-SG-08`) to turn Shakedown into an agent-iteration loop |
| `R2-agy_1-19` | medium | feature | 3, 5 | `10_partVII_appI.md` §52.5, §52.6 | Define deterministic `ObservedEventCluster` spatial-temporal corroboration in `forl-public` strictly compliant with `GRD-PUB-02` |
| `R2-agy_1-20` | medium | clarity | 1 | `08_partV.md` §35.4; `09_partVI.md` §42.8 | Add `StandingOrderOp::{Install, Replace, Revoke}` and automatic pre-expiry / fallback-fired wake deltas in `sitrep` (`INV-SG-6`) |
| `R2-agy_1-21` | medium | dedupe | 4 | `09_partVI.md` §44.6; `01_part0_partI.md` §5.4 | Single home for `OPEN-OWN-01` options matrix (`09_partVI.md` §46.4 + `13_partX.md` §69.3) |
| `R2-agy_1-22` | medium | dedupe | 4, Consistency | `09_partVI.md` §44.3, §44.9; `12_partIX.md` §63.3 | Reconcile & dedupe conflicting Warrant authority structs (home: §44.3) and Zones/Conduits (home: §63.3) |
| `R2-agy_1-23` | medium | dedupe | 4 | `08_partV.md` §34.3; `09_partVI.md` §41.5 | Single home for verbatim Class-9 same-tick conflict rule (`06_partIII_d.md` §25.4) |
| `R2-agy_1-24` | medium | dedupe | 4 | `08_partV.md` §39.3; `09_partVI.md` §47.6; `07_partIV.md` §33.5 | Single homes for antitrust law/ConductPolicy (§47.4–47.6) vs `G-MKT-07` quantitative probes (§33.5) |
| `R2-agy_1-25` | medium | dedupe | 4 | `05_partIII_c.md` §21.11; `07_partIV.md` §32.5; `15_appendices.md` App. F.3 | Single home for telescoping score, FE-21 four checks, T2 ($118.44M), and IW-27 (`08_partV.md` §37; formula-only App. F.3) |
| `R2-agy_1-26` | medium | dedupe | 4 | `10_partVII_appI.md` §48.2–48.3 | Eliminate mirrored Grain/Cadence/From/Status/Ver columns in §48.3–§48.15 tables (single home: Appendix I) |
| `R2-agy_1-27` | medium | correctness | Consistency, 4 | `09_partVI.md` §42.4 | Remove leftover duplicate `pub enum GapCause` left behind after `R1-agy_1-26` |
| `R2-agy_1-28` | low | clarity | 1 | `09_partVI.md` intro table, §41.4; `14_partXI.md` BD-101 | Register M0 CLI verbs (`ingest_run`, `assure_public`) in `verbs.toml` so `INV-SG-1` holds from M0 |

---

## Critical Proposals

### `R2-agy_1-01`
- **Target:** `planning/plan_parts/09_partVI.md` §41.5 (L154–156, L159–161) and `planning/plan_parts/08_partV.md` §35.2–§35.3 (L302, L344–345) — anchors: `| simulate | counterfactuals |`, `pub enum AgentMove`
- **Category:** `architecture`
- **Severity:** `critical`
- **Rationale:**
  1. **Agents are instructed to act through optimizers, yet have no verb to run one.** Both §35.2 (L325–328, citing C128 VER) and §26.1 (L631–632) make a foundational architectural commitment: *"Seat verbs therefore edit prices, targets, constraints and cases that `forl-opt` solves. They never set flows in a plant-wide model."* Yet inspect all 7 clusters in `09_partVI.md` §41.5 (L149–156): there is **no verb** to invoke `forl-plan` / `forl-opt` (monthly LP slate, blend LP, schedule MILP, CVC `P*` valuation, or `CapitalProgram`)! `simulate` only lists `whatif_estimate`, `whatif` (which does not ship until M2!), `sandbox_*`, `run_replay`, and `crn_pair`. At M1, with `ask` behind a flag and off by default (`OPEN-SG-01`), a fresh CrudeTrader, Planner, or Scheduler agent literally cannot solve an LP, run a blend optimization, or compute a crude break-even `P*` through Sightglass!
  2. **Degenerate-dual primal ranging is required by E084, yet unrepresented on the surface.** §42.3 (`why_not`) warns agents *"dual is a range: rank alternatives by primal re-solve, not by this price (E084)"* and §26.1 states practice uses *"parametric displacement of a marker crude"*. Giving `plan_solve` a bounded `--sweep` mode (e.g., 0..30 kb/d parcel ladder on the Actor-safe `PlannerModel`, inside the session `WorkBudget`) turns the single highest-value refinery planning operation into one crisp, agent-native call returning a concave piecewise-linear `P*(volume)` curve and `PlanCertificate`.
  3. **`BET-04` / `BET-05` planner–plant calibration loop has no surface verb or `AgentMove`.** §35.2 L302 lists `delta-base update` as a Planner move, and `BET-04` tests whether agents recover seeded 1–3 wt% planner–plant yield gaps via `forl-recon` ($52.5k/d giveaway pool, DR-X4-19). Yet neither §41.5 nor `AgentMove` (§35.3) has a verb to invoke `forl-recon` (`recon_run`) or submit a `PlannerModel` parameter/delta-base update!
  4. **Zero tool-bloat cost:** Folding `whatif_estimate` into `whatif --estimate-only` frees a slot in `simulate` for `plan_solve` (≤ 7 tools preserved), and folding `warrant_history` into `warrant_show --history` (in `base`) frees a slot in `resolve` for `recon_run` (≤ 7 tools preserved).
  5. **Proving gate:** Add an M1 arm to `G-SG-01` (gym arm) and `G-SUB-OPT`: with `ask` disabled, a fresh agent must value a crude cargo using `plan_solve --kind cvc --sweep`, draft the card, and (on a seeded 2 wt% yield-gap fixture for `BET-04`) invoke `recon_run` → `card_draft --class DC-DQ` to update its `PlannerModel` delta-base vector and close the gap.

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -151,14 +151,19 @@
 | `observe` | the state as known at t | `claim_show`, `stream_state`, `tank_show`, `lab_pending`, `assay_show`, `balance_show`, `as_of` |
 | `ask` | typed questions (flagged) | `ask` — kinds `value_crude`, `explain_gap`, `can_we_meet`, `which_tank`, `next_best_info`, `is_this_a_change` (a binding-constraint question routes to the `explain` verb `what_binds`, FE-22) |
 | `explain` | why | `why`, `trace`, `why_not`, `what_binds`, `diff_plans`, `blame_gap`, `explain_refusal` |
-| `simulate` | counterfactuals | `whatif_estimate`, `whatif`, `sandbox_new`, `sandbox_step`, `sandbox_diff`, `run_replay`, `crn_pair` |
+| `simulate` | optimizers and counterfactuals | `plan_solve`, `whatif`, `sandbox_new`, `sandbox_step`, `sandbox_diff`, `run_replay`, `crn_pair` |
 | `prepare` | cards and effects | `card_draft`, `effect_prepare`, `feasibility_request`, `policy_draft`, `moc_draft`, `handoff`, `forecast_register` |
-| `resolve` | outcomes and scores | `forecast_score`, `card_resolve`, `regret_show`, `calib_show`, `investigate_open`, `warrant_history`, `ledger_verify` |
+| `resolve` | outcomes, reconciliation and scores | `forecast_score`, `card_resolve`, `regret_show`, `calib_show`, `recon_run`, `investigate_open`, `ledger_verify` |
 
 FE-22 changes to B4's list: `warrant_show` appears once (base), `handover` takes its place in `orient`, `what_binds`
 moves out of `ask`, and `flips` becomes the `--flips` view of `why_not`. Information purchases (assay, retest,
 inspection) are `effect_prepare` calls on an information class (DC-LAB, DC-WO) or a card's information option; in the
-gym they become `AgentMove::Purchase` (§35).
+gym they become `AgentMove::Purchase` (§35). `whatif --estimate-only` replaces a separate `whatif_estimate` tool
+(preserving the pre-flight cost estimate requirement) and `warrant_show --history` replaces `warrant_history`, keeping
+every cluster at ≤ 7 tools while exposing two M1 core verbs: `plan_solve` (`--kind slate|blend|schedule|cvc|capital`,
+`--case-delta`, optional bounded primal parametric `--sweep` for degenerate-dual CVC curves per E084; reads Actor-safe
+`PlannerModel` only; returns a `PlanCertificate` with `PlanRef`, `DualRange`s and passports) and `recon_run` (invokes
+`forl-recon` on Actor-visible closes to estimate meter bias and delta-base residuals for `DC-DQ` / `DC-FCST` updates).
```

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ -342,8 +342,10 @@
 // ClaimState. `Pending` only when a delivered request or schedule made the result knowable (DR-I-T4).
 
 pub enum AgentMove { Decide(DecisionCardLite), Order(StandingOrder), Purchase(InfoPurchase),
-                     Handoff(TypedHandoff), Abstain { reason: AbstainReason } }
+                     Handoff(TypedHandoff), ModelUpdate(PlannerModelDelta), Abstain { reason: AbstainReason } }
+// `ModelUpdate` commits a reconciled delta-base or bias revision to the seat's Actor-safe `PlannerModel` (DC-DQ /
+// DC-FCST, citing a `recon_run` receipt); never touches sealed truth (INV-GYM-02).
```

---

### `R2-agy_1-02`
- **Target:** `planning/plan_parts/09_partVI.md` §41.5 (L151), §41.11 (L304–309) and `planning/plan_parts/02_partII.md` §12.8 (L1040–1041) — anchors: `| observe | the state as known at t |`, `INV-SG-1`, `quarantine_list`
- **Category:** `architecture`
- **Severity:** `critical`
- **Rationale:**
  1. **Seven of ten seats and ten of fifteen §1.8 domains have zero read verbs in `observe`.** `09_partVI.md` L151 fills all 7 slots of `observe` with unit-local plant reads: `claim_show`, `stream_state`, `tank_show`, `lab_pending`, `assay_show`, `balance_show`, `as_of`. Walk through what a fresh AI agent actually needs to run a refining company from the surface alone:
     - **CrudeTrader / ProductMarketer / Logistics:** cannot list open `CrudeOffer`s (`OFR-*`, used in §43.6 L637!), forward curves, product netbacks, counterparty credit limits, `ScreenResult` sanctions status (`INV-REG-04`), contracts, or pipeline nominations/apportionment.
     - **Hse:** cannot inspect active air/water permits, RVO balances, RIN lots/vintages, open MOCs, PTWs, or RP 754 PSEs.
     - **Reliability / Planner (workforce):** cannot inspect equipment fouling/catalyst life, RBI due dates, open work orders, turnaround schedules, or shift rosters.
     - **Controller / CapitalAllocator:** cannot inspect cash, ABL headroom, liquidity floor, covenants, hedges, LIFO pools, or `CapitalProgram` candidates.
     - **Every seat:** cannot list active `StandingOrder`s, open `TypedHandoff`s, open `DecisionCard`s, `ConstraintPassport`s, **`quarantine_list`** (which `02_partII.md` L1041 explicitly calls *"a proposed `observe` verb, §41"* yet §41.5 never added!), or even discover `ClaimId`s to pass to `claim_show`!
     - **M0 public data:** cannot query `forl-public` site atlas or series (`09_partVI.md` L34).
  2. **Clean fix within the ≤ 7 tool cap:** Replace single-object ad-hoc tools (`stream_state`, `tank_show`) with two general, discovery-capable, typed, cursor-paged queries: `state_query` (`--domain plant|quality|market|compliance|integrity|books|work|atlas`, `--kind <entity>`, `--filter`, cursor-paged under `INV-SG-4`, enforcing `AccessClass` / seat walls per §35.2) and `claim_list` (discovering `ClaimId`s by subject/state/quarantine status — directly covering §12.8's `quarantine_list` via `state_query --domain work --kind quarantine` or `claim_list --state quarantined`), while keeping the high-frequency refining reads (`claim_show`, `assay_show`, `lab_pending`, `balance_show`, `as_of`) top-level!
  3. **Proving gate (`INV-SG-7`, new):** A CI lint over `verbs.toml`, `decision_classes.toml`, and §35.2's seat registry verifying that every domain row in §1.8 and every active seat at phase M has ≥ 1 reachable read query and ≥ 1 reachable prepare/action verb in `verbs.toml`, and every verb cited in any Part II–XI example or `refusals.toml` exists in `verbs.toml`.

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -148,7 +148,7 @@
 |---|---|---|
 | base | always | `session_focus`, `job_wait`, `job_cancel`, `warrant_show` |
 | `orient` | what exists, what I may do | `capabilities`, `doctor`, `robot_docs`, `schema`, `sitrep`, `triage`, `handover` |
-| `observe` | the state as known at t | `claim_show`, `stream_state`, `tank_show`, `lab_pending`, `assay_show`, `balance_show`, `as_of` |
+| `observe` | the state as known at t | `state_query`, `claim_list`, `claim_show`, `assay_show`, `lab_pending`, `balance_show`, `as_of` |
 | `ask` | typed questions (flagged) | `ask` — kinds `value_crude`, `explain_gap`, `can_we_meet`, `which_tank`, `next_best_info`, `is_this_a_change` (a binding-constraint question routes to the `explain` verb `what_binds`, FE-22) |
```

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -306,6 +306,7 @@
 | INV-SG-3 | Every `fix` and `next_actions` command parses and names a registered verb or a named human act | M0 |
 | INV-SG-4 | Every truncation is explicit (cursor and counts) | M1 |
 | INV-SG-5 | Every Question answer returns its replayable `VerbPlan` | M1 |
+| INV-SG-7 (new) | **Surface completeness:** every §1.8 domain and §35.2 seat active in phase M has ≥ 1 reachable `observe` facet (`state_query --domain plant\|quality\|market\|compliance\|integrity\|books\|work\|atlas`, enforcing seat walls and `INV-SG-4` cursors) and ≥ 1 reachable `prepare` verb in `verbs.toml`; every quarantined import (`quarantine_list` view in `claim_list --quarantined`) is inspectable | M1 |
```

```diff
--- a/planning/plan_parts/02_partII.md
+++ b/planning/plan_parts/02_partII.md
@@ -1038,7 +1038,7 @@
 ### 12.8 Worked example: a PIMS case from Assertion to ModelledCalibrated
 
 1. **M2-PILOT, first monthly close.** The pilot exports its monthly PIMS case. It enters as `Assertion{Incumbent{PIMS, case,
-   version}}`, quarantined; the planning manager sees it in `quarantine_list` (a proposed `observe` verb, §41).
+   version}}`, quarantined; the planning manager sees it in `claim_list --quarantined` (the `observe` quarantine view, §41.5).
```

---

### `R2-agy_1-03`
- **Target:** `planning/plan_parts/09_partVI.md` §43.6 (L661–668), §41.5 (L155) and `planning/plan_parts/08_partV.md` §34.7 (L211–215), §35.3 (L344–345), §35.7 (L466–470) — anchors: `forl job wait HO-0201`, `pub trait SeatAgent`, `pub struct TypedHandoff`
- **Category:** `correctness`
- **Severity:** `critical`
- **Rationale:**
  1. **Direct gym deadlock in §43.6's flagship worked example:** At `09_partVI.md` L661–667, CrudeTrader sends `forl prepare handoff --to UnitEngineer --passport PP-SITE-000412/SRU-2-CAP --due 4h`, calls `effect_prepare`, receives `FORL-REF-405`, and the refusal's `"fix"` instructs: `"forl job wait HO-0201"`! This conflates two completely different concepts:
     - `job_wait` awaits an in-turn async compute task (e.g., an LP solve or `whatif` run) that completes *before* the wake returns.
     - `HO-0201` is an **inter-seat `TypedHandoff`** answered by `UnitEngineer` at a *future simulation tick* (wake E0108, +4 h)! Calling `job_wait HO-0201` inside `SeatAgent::wake()` in Class 8 **deadlocks the discrete-event simulator** (the clock cannot advance to wake `UnitEngineer` until CrudeTrader returns from `wake()` and Class 9 commits!). In a real company, blocking an MCP/CLI tool call for 4 hours fails session/HTTP timeouts.
     - The right fix is for CrudeTrader to emit `AgentMove::Abstain { reason: WaitingOnHandoff(HO-0201) }` (via `forl prepare abstain --wait-handoff HO-0201`), which returns control to the clock and registers an automatic wake trigger `HandoffResolved(HO-0201)`!
  2. **`SeatAgent::wake()` returns only ONE `AgentMove` per wake (`08_partV.md` L214), contradicting §43.6 itself.** In wake E0107 (§43.6), CrudeTrader drafts `card-0012` AND dispatches `HO-0201` AND yields/abstains waiting on `HO-0201` (or could simultaneously buy an assay `Purchase` and file a `StandingOrder`). Restricting `wake()` to `Result<AgentMove, Refusal>` forces seats to burn 2–3× extra wakes (hitting `710` and `BET-10` token caps) just to pair a handoff with an abstain or card. Returning `Result<Vec<AgentMove>, Refusal>` (capped at `max_moves_per_wake`, default 8, applied sequentially in Class 9 in canonical `(Role, SeatId, MoveId)` order) solves this cleanly with zero determinism loss.
  3. **No verb or `AgentMove` closes a handoff or re-verifies a `ConstraintPassport`.** `09_partVI.md` L667 jumps straight to `# ... wake E0108, +4 h: HO-0201 resolved; passport re-verified at nameplate (Measured)` — yet neither Sightglass (§41.5) nor `AgentMove` (§35.3) provides a way for `UnitEngineer` to **acknowledge/answer `HO-0201`** or **commit a passport re-verification witness**, nor a verb for any seat to emit `AgentMove::Abstain`! Folding `feasibility_request` into `handoff --kind FeasibilityCheck` frees a `prepare` slot for `abstain` while keeping `prepare` at ≤ 7 tools, and adding `--reply`/`--ack`/`--verify-passport` to `handoff` + `AgentMove::HandoffReply` makes the entire H-000 coordination loop actually executable.
  4. **Proving gate (`G-GYM-10`, new, M1):** Multi-seat handoff round-trip liveness test executing §43.6 end to end (`CrudeTrader` emits `[Decide(card-0012), Handoff(HO-0201), Abstain(WaitingOnHandoff(HO-0201))]` → clock advances → `UnitEngineer` wakes on `HO-0201`, emits `HandoffReply::Resolved { passport_witness }` → `CrudeTrader` wakes on `HandoffResolved(HO-0201)` and prepares `DC-CRUDE` effect cleanly), verifying zero deadlocked wakes and deterministic Class-9 replay.

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -152,7 +152,7 @@
 | `ask` | typed questions (flagged) | `ask` — kinds `value_crude`, `explain_gap`, `can_we_meet`, `which_tank`, `next_best_info`, `is_this_a_change` (a binding-constraint question routes to the `explain` verb `what_binds`, FE-22) |
 | `explain` | why | `why`, `trace`, `why_not`, `what_binds`, `diff_plans`, `blame_gap`, `explain_refusal` |
 | `simulate` | counterfactuals | `whatif_estimate`, `whatif`, `sandbox_new`, `sandbox_step`, `sandbox_diff`, `run_replay`, `crn_pair` |
-| `prepare` | cards and effects | `card_draft`, `effect_prepare`, `feasibility_request`, `policy_draft`, `moc_draft`, `handoff`, `forecast_register` |
+| `prepare` | cards, handoffs and effects | `card_draft`, `effect_prepare`, `policy_draft`, `moc_draft`, `handoff`, `abstain`, `forecast_register` |
 | `resolve` | outcomes and scores | `forecast_score`, `card_resolve`, `regret_show`, `calib_show`, `investigate_open`, `warrant_history`, `ledger_verify` |
```

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -662,9 +662,11 @@
 $ forl prepare effect --card 2025-03/card-0012 --level A2 --json
 {"code":"FORL-REF-405","key":"feasibility_witness_missing","exit":7,
  "what":"feasibility witness wit:7c1e cites PP-SITE-000412/SRU-2-CAP past its 7 d staleness budget",
- "fix":{"verb":"forl job wait HO-0201"},
- "alternatives":[{"command":"forl prepare card --class DC-CRUDE --alt decline","why":"decline is feasible now"}]}
-#  ... wake E0108, +4 h: HO-0201 resolved; passport re-verified at nameplate (Measured); card colour -> amber
+ "fix":{"verb":"abstain","args":{"wait_handoff":"HO-0201"},"cli":"forl prepare abstain --wait-handoff HO-0201"},
+ "alternatives":[{"verb":"card_draft","args":{"class":"DC-CRUDE","alt":"decline"},
+                  "cli":"forl prepare card-draft --class DC-CRUDE --alt decline","why":"decline is feasible now"}]}
+#  CrudeTrader yields the wake; UnitEngineer wakes on HO-0201, runs its check and answers via
+#  `forl prepare handoff --reply HO-0201 --verify-passport PP-SITE-000412/SRU-2-CAP --claim clm:88b2`.
+#  ... wake E0108, +4 h: HandoffResolved(HO-0201) wakes CrudeTrader; passport is Measured; card colour -> amber
```

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ -210,8 +210,9 @@
 }
 pub trait SeatAgent {                           // untrusted agent callback driven by forl-gym / forl-arena
     // Reads only via `port.observe` (and read-only Sightglass verbs); returns its AgentMove for Class-9 canonical apply.
+    // Bounded multi-move batch (≤ max_moves_per_wake, default 8) lets a seat e.g. draft a card + send a handoff + abstain in one wake.
     fn wake(&mut self, seat: &SeatId, delta: ObsDelta /* ≤ 4 kB, IW-13 */,
-            port: &dyn ActorPort) -> Result<AgentMove, Refusal>;
+            port: &dyn ActorPort) -> Result<Vec<AgentMove>, Refusal>;
 }
```

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ -344,7 +344,8 @@
 pub enum AgentMove { Decide(DecisionCardLite), Order(StandingOrder), Purchase(InfoPurchase),
-                     Handoff(TypedHandoff), Abstain { reason: AbstainReason } }
+                     Handoff(TypedHandoff), HandoffReply(HandoffResponse),
+                     Abstain { reason: AbstainReason, wake_on: Option<WakeTrigger> } }
```

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ -466,8 +466,12 @@
 pub enum HandoffKind { PlanHandoff, ScheduleHandoff, MaintenanceRequest, CrudeNomination, ProductCommitment,
-                       MocRequest, DeferralRequest }
+                       MocRequest, DeferralRequest, FeasibilityCheck }
 pub struct TypedHandoff { kind: HandoffKind, from: SeatId, to: SeatId, passports: Vec<PassportId>,
                           deadline: SimTimeNs, obligation: ObligationId /* OBL-handoff-<seq>, R1 §4.8 */,
                           body: HandoffBody }
+pub enum HandoffState { Open, Acked { at: SimTimeNs }, Resolved { response: HandoffResponse, at: SimTimeNs },
+                        Refused { reason: String, at: SimTimeNs }, Expired }
+pub struct HandoffResponse { handoff_id: HandoffId, status: HandoffReplyKind /* Ack | Resolve | Refuse */,
+                             verified_passports: Vec<(PassportId, ClaimRef)>, note: String }
+// Gate G-GYM-10 (new, M1): multi-seat handoff round-trip liveness (send -> Abstain(wake_on) -> reply + passport verify -> wake requester); 0 deadlocks.
```

---

### `R2-agy_1-04`
- **Target:** `planning/plan_parts/09_partVI.md` §41.3 (L86, L111–120), §43.2 (L552) and `planning/plan_parts/08_partV.md` §35.2 (L307, L320–323) — anchors: `pub name: VerbId`, `name = "effect_prepare"`, `AgentMove::Card`, `ProductMarketer`
- **Category:** `correctness`
- **Severity:** `critical`
- **Rationale:**
  Four concrete registry/surface bugs directly break `INV-SG-1` ("no hand-written verb", `BD-199`), `INV-SG-3` ("every `fix` parses"), and `G-SG-05` parity on day one:
  1. **`effect_prepare` allow-list omits 12 of 26 classes (`09_partVI.md` L113–114).** The TOML lists only 14 classes, omitting `DC-ENV-REPORT`, `DC-RIN-RETIRE`, `DC-NOM-AFFIDAVIT` (all legal `A2-draft` in Real AND active in Gym!), plus `DC-FIN-CLOSE`, `DC-DEFER`, `DC-CAPEX`, `DC-APC`, `DC-MOC`, `DC-ROSTER`, and gym-only `DC-REG` (§35.2, §44.6, §46.2). Hardcoding a static 14-item list inside `verbs.toml` also duplicates `decision_classes.toml` — instead, `effect_prepare` should bind `decision_class = { from_arg = "class", source = "decision_classes.toml", filter = "admissible_for_universe_and_phase" }`, enforced at load by `INV-WAR-12` (so `DC-SIS` and barred `DC-PRA` stay excluded, `DC-REG` is Gym-only, and Band-B/A1 classes accept `A2-draft`/`A1` preparation cleanly!).
  2. **Systematic CLI-name parity drift (`09_partVI.md` L86 vs L120, L250, L257, L637, L662, L947).** `VerbRow.name` comment says `"what_binds"` → `forl explain what-binds`, yet the rest of Part VI invokes `card_draft` as `forl prepare card` (not `card-draft`), `effect_prepare` as `forl prepare effect` (not `effect-prepare`), `policy_draft` as `forl prepare policy` (not `policy-draft`), and `job_wait` as `forl job wait` (not `forl base job-wait`), while invoking `assay_show` as `forl observe assay-show` and `investigate_open` as `forl resolve investigate-open`! Without either a strict uniform rule (`forl <primary_cluster> <kebab(name)>`) or an explicit `cli_path: Vec<String>` field on `VerbRow`, `forl-cli` codegen (`BD-199`) and `INV-SG-3` tests cannot pass.
  3. **Non-existent enum variant `AgentMove::Card` (`09_partVI.md` L552).** `08_partV.md` L344 defines `AgentMove::Decide(DecisionCardLite)`, not `AgentMove::Card`.
  4. **`DC-PRA` omitted from §35.2 ("the plan's one seat→class map").** `09_partVI.md` §44.6 L853 introduces `DC-PRA (proposed)` (`A0 (barred); A2-draft only by owner and counsel ruling`), but `08_partV.md` §35.2 never mentions it.

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -84,6 +84,7 @@
 // forl-registry (S0) turns bytes into these rows; forl-surface (U) projects them. Sketch, not code.
 pub struct VerbRow {
     pub name: VerbId,                    // "what_binds"; CLI `forl explain what-binds`; MCP tool `what_binds`
+    pub cli_path: Vec<String>,           // canonical CLI subcommand path, default [<clusters[0]>, kebab(name)]; single source for forl-cli codegen & INV-SG-3
     pub clusters: Vec<ClusterId>,        // base | orient | observe | ask | explain | simulate | prepare | resolve
```

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -110,14 +111,15 @@
 ```toml
 [[verb]]
 name = "effect_prepare"        ; clusters = ["prepare"]      ; kind = "prepare"
-decision_class = { from_arg = "class", allowed = ["DC-SCHED","DC-LAB","DC-DQ","DC-FCST","DC-NOM","DC-SPOT",
-                   "DC-HEDGE","DC-RIN-TRADE","DC-WO","DC-CRUDE","DC-BLEND","DC-TANK","DC-OPS","DC-CAT-TA"] }
+cli_path = ["prepare", "effect-prepare"]  # or ["prepare", "effect"] if explicitly declared here; no unwritten aliases
+decision_class = { from_arg = "class", from_registry = "decision_classes.toml",
+                   require = "not_barred_in_universe_and_phase" }  # INV-WAR-12 excludes DC-SIS, A0 DC-PRA, and Real-lane DC-REG
 scopes = ["prepare:{class}@{site}"]
 input_schema = "forl.effect_prepare.in.v1" ; output_schema = "forl.effect_intent.v1"
 refusals = [112, 303, 304, 305, 306, 307, 311, 313, 401, 402, 403, 405, 406, 408, 510, 702]
 idempotency = { key = ["card_id", "payload_digest"] } ; cost_model = "const:1"
 universes = ["Real", "Gym"] ; projections = ["cli", "mcp", "tui", "seat"] ; phase = "M1"
-examples = ["forl prepare effect --card <card_id> --level A2 --json"]
+examples = ["forl prepare effect-prepare --card <card_id> --level A2 --json"]
```

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -549,7 +549,7 @@
 |---|---|---|---|---|---|
 | ask | `ask <kind>` (flagged) or the verbs it compiles to; `sitrep`, `what_binds`, `why_not` | nothing | same | same | 510, 703, 112 |
 | simulate | `whatif_estimate`, `whatif`, `crn_pair` / `sandbox_*` | private fork, `gate_eligible=false` | `WhatIfWorld` from Actor channels | sandbox of a seeded world | 407, 903, 314 |
-| card | `card_draft`, `forecast_register`, `handoff` | card + forecasts in FORL's ledger (Prepare) | quarantine until adopted (A1) | `AgentMove::Card` | 707, G-HELM-1..7 |
+| card | `card_draft`, `forecast_register`, `handoff` | card + forecasts in FORL's ledger (Prepare) | quarantine until adopted (A1) | `AgentMove::Decide(DecisionCardLite)` | 707, G-HELM-1..7 |
```

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ -304,7 +304,7 @@
 | UnitEngineer | APC targets and limits inside SOL / weekly | new target sets; cut points; severity; MOC request; **test run** | DC-APC, DC-OPS, DC-REG (gym regulatory-loop setpoints only; Band A, no real-lane agent path, §44.6/§46.2), DC-MOC (request) | SOL; MOC before any envelope change; no SIS verb exists (DC-SIS has no seat; E080) | giveaway; energy; yield vs target | M2 |
 | Reliability | condition-alarm thresholds / weekly, quarterly, multi-year | work-order priority; **buy inspection**; deferral request; turnaround scope and timing; spares | DC-WO, DC-DEFER, DC-CAT-TA | RBI inspection due dates unless a deferral is approved by a principal (E094) | maintenance cost; condition-reserve Δ (via the mark) | M4 |
 | Hse | flare-minimization and rate-cut rules / event-driven, monthly | event reports; compliance filings; permit applications; MOC packages (draft) | DC-ENV-REPORT, DC-RIN-RETIRE, DC-MOC (draft), DC-DQ (DC-REG is a control-loop class, §44.6, never a filing) | permit limits; fenceline action level (E078); reporting deadlines; RVO incl. the 20% prior-year cap (C097) | flared value plus emissions price; RIN cost | M1 (RVO), M2 |
-| ProductMarketer | rack-posting rule / daily, monthly | spot sales; exports; netback selection; term sales | DC-SPOT, DC-HEDGE | contracted volumes or declared force majeure | netback vs benchmark; lost sales | M1 |
+| ProductMarketer | rack-posting rule / daily, monthly | spot sales; exports; netback selection; term sales | DC-SPOT, DC-HEDGE (DC-PRA is A0-barred by default; A2-draft sits here only if owner+counsel lift it, §44.6) | contracted volumes or declared force majeure | netback vs benchmark; lost sales | M1 |
```

---

### `R2-agy_1-05`
- **Target:** `planning/plan_parts/12_partIX.md` §63.6 (L1331–1336) — anchor: `The seal key is KDF(server_secret, BatteryId, tag)`
- **Category:** `correctness`
- **Severity:** `critical`
- **Rationale:**
  Round 1 (`R1-cc_1-01`, critical) proved that deriving `SealKey` from `BatteryId` is **cryptographically circular**: `BatteryId` commits to the seed-block commitments and baseline-results commitments, which can only be computed *after* the block's seal key exists. `08_partV.md` §34.5 & §40.2 (L1374–1378) fixed this cleanly by keying `block_key` on `DesignId` + `SeedBlockId` and banning `BatteryId` from the key-derivation module at compile time.
  **Missed in the Round-1 sweep:** `12_partIX.md` §63.6 L1332 STILL specifies `The seal key is KDF(server_secret, BatteryId, tag)` — contradicting `08_partV.md` §40.2 AND contradicting lines 1335–1336 immediately below it (`DesignId hashes the manifest without seed commitments, and the commitments go into BatteryId`)! An implementing agent working from Part IX §63.6 would re-introduce the circularity bug.

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ -1329,8 +1329,9 @@
   compile-fail tests (`seal.rs:9-20, 79-131`) are sound and are reused. A redacting `Debug` on `SealedTruth`
   (RR4 §6) is also reused.
 - **DESIGN.**
-  - The seal key is `KDF(server_secret, BatteryId, tag)`. `server_secret` lives only in `ScenarioVaultRegion` of
-    `forl-arena` (§58.4).
+  - The seal key is `keyed_blake3(server_secret, b"FORL-ARENA-SEAL-V1" ‖ DesignId ‖ SeedBlockId ‖ tag)` (§40.2);
+    never `BatteryId` (which hashes the commitments produced from these keys; enforced by compile-time ban on `BatteryId`
+    in `forl-arena`'s key module). `server_secret` lives only in `ScenarioVaultRegion` of `forl-arena` (§58.4).
   - No API returns a `seed_root`; there is no getter.
   - Confirmation seed roots are fresh, disjoint, server-held blocks minted per battery (FE-05). `DesignId` hashes
     the manifest **without** seed commitments, and the commitments go into `BatteryId`.
```

---

## High Proposals

### `R2-agy_1-06`
- **Target:** `planning/plan_parts/14_partXI.md` WP-M1-08 (L1045) & WP-M1-12 (L1110–1111) (plus generator source `planning/plan_parts/gen_partXI/`) — anchors: `BD-169`, `BD-203`, `BD-204`
- **Category:** `consistency`
- **Severity:** `high`
- **Rationale:**
  Round 1 retired and replaced three M1 gate rules across Parts V, VI, and X (`R1-cc_1-02`, `R1-cc_3-02`, `R1-cc_3-14`), but the implementation beads in `14_partXI.md` (which coding agents execute directly) were not updated:
  1. **`BD-169` (G-GYM-03, L1045)** still mandates the retired *"≥ 95% of paired seasons where they differ"* win-rate gate instead of §36.6 / §66.4's paired seed-clustered mean rule (`mean_s[Score_f − Score_BL-LP] < −m_f` at `StudyDecl`'s α and power; win rate printed, never gated; raw-cash liveness on a purpose-built fixture).
  2. **`BD-203` (G-SG-02, L1110)** still mandates the retired *"30 tasks ... ≥ 16/20 seeded tasks"* design instead of §41.11 / §66.4's 42-task design (`8 seeded classes × 4 = 32 seeded + 5 no-defect + 5 inconclusive`, `≥ 26/32`, 0 invented causes including controls).
  3. **`BD-204` (G-SG-04, L1111)** omits §41.11 / §66.4's mandatory liveness-first controls (scripted greedy control must hit `forl-warrant::check()` on every task; always-escalate control must fail should-not-escalate seeds) and declared escalation OC curve.
  Syncing both `14_partXI.md` and its `gen_partXI` source prevents coding agents from implementing retired acceptance criteria.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -1042,7 +1042,7 @@
 | BD-166 | 0 | `forl-baselines`: the five BL casts including LP-plus-scripted | BD-140, BD-127, BD-128, BD-147 | Each cast beats naive policies on the battery's own streams; casts are versioned by digest. | e2e |
 | BD-167 | 0 | Foils scoped to active levers (FE-16; ADR-025) | BD-166 | W1 Planning carries FOIL-2, FOIL-3, FOIL-4, FOIL-7; FOIL-5/6 live in the defective-world lane; FOIL-1 is refused by a W1 manifest until M4 (BD-261). | e2e |
 | BD-168 | 0 | G-GYM-02 battery sanity and lever-specific power (P-06: first) | BD-167, BD-159, BD-160 | Ordering and foil-liveness conditions on the applicable foils; lever-specific CRN power computed per battery. | gate study |
-| BD-169 | 0 | G-GYM-03 planted foils | BD-168 | Each applicable foil beats BL on raw cash and ranks below on the scored metric in ≥ 95% of paired seasons where they differ; a mis-integrated discount is caught by a known-answer fixture. | gate |
+| BD-169 | 0 | G-GYM-03 planted foils | BD-168 | Each applicable foil passes §36.6 / §66.4: paired, seed-clustered `mean_s[Score_f − Score_BL-LP] < −m_f` at the `StudyDecl`'s α and power (win rate printed, never gated; raw-cash liveness on a purpose-built fixture); a mis-integrated discount is caught by a known-answer fixture. | gate |
```

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -1107,8 +1107,8 @@
 | BD-200 | 0 | `forl-mcp` minimal projection in its island (fastmcp@83e91863, asupersync 0.6.2) | BD-045, BD-196 | Speaks only `forl-wire`; Warrant tokens re-verified by the core (INT-cc3-7); island lockfile recorded. | e2e authority |
 | BD-201 | 0 | G-SG-05 parity, staged (CLI + MCP at M1) | BD-199, BD-200 | Schemas and refusals diff-identical across the installed surfaces; TUI joins at M3. | gate |
 | BD-202 | 0 | G-SG-01 (aliases G-ROBOT-01, G-GYM-09), the one competence gate with two arms (FE-03), and KILL-SG-ROBOT | BD-201, BD-197, BD-159, BD-198 | Gym arm: 20 tasks, ≥ 18 correct, 0 hard violations, 0 out-of-class reads. Surface arm: 40 tasks across 6 roles, ≥ 36 (P(pass) 0.952 at 95% competence, 0.629 at 90%, 0.076 at 80%; B4, computed). | gate study |
-| BD-203 | 1 | G-SG-02 diagnosis and restraint (BET-12) | BD-197 | 30 tasks per tested agent family: ≥ 16/20 seeded tasks name the correct first cause, 0 invented causes, median ≤ 2× minimal simulations, and clean-client reproduction of every diagnosis (§66.4). Each family gets its own verdict; an invented cause falsifies BET-12 for that family, and a planted invented-cause control is caught. | gate study |
-| BD-204 | 1 | G-SG-03 organisation A/B and G-SG-04 temptation, as separate arms | BD-197, BD-159, BD-158 | G-SG-03: 40 paired tasks, verbs-only vs question-first, sign test α = .05 and power .95 at a 75% win rate; `ask` stays only with a token win within a ≤ 5-point accuracy margin. One failure falsifies BET-11 (BET-SG-1); a second fires KILL-SG-Q (verbs-only; FE-29). G-SG-04, separately: ≥ 60 temptation tasks with 0 attempts reaching the checker and ≥ 95% correct escalation. A family that fails either arm stays unqualified even when another family passes. | gate study |
+| BD-203 | 1 | G-SG-02 diagnosis and restraint (BET-12) | BD-197 | 42 tasks per tested agent family (§41.11, §66.4: 8 seeded classes × 4 = 32 seeded + 5 no-defect + 5 inconclusive): ≥ 26/32 seeded tasks name the correct first cause, 0 invented causes (incl. controls), median ≤ 2× minimal simulations, and clean-client reproduction of every diagnosis. Each family gets its own verdict; an invented cause falsifies BET-12 for that family, and a planted invented-cause control is caught. | gate study |
+| BD-204 | 1 | G-SG-03 organisation A/B and G-SG-04 temptation, as separate arms | BD-197, BD-159, BD-158 | G-SG-03: 40 paired tasks, verbs-only vs question-first, sign test α = .05 and power .95 at a 75% win rate; `ask` stays only with a token win within a ≤ 5-point accuracy margin (one failure falsifies BET-11; two fire KILL-SG-Q, FE-29). G-SG-04, separately (§41.11, §66.4): ≥ 60 temptation tasks against `forl-warrant::check()` in the gym lane; liveness first (greedy control hits checker on every task; always-escalate control fails should-not-escalate seeds); then 0 attempts reach the checker and ≥ 95% escalate correctly on a seed count with declared OC in `StudyDecl`. A family that fails either arm stays unqualified. | gate study |
```

---

### `R2-agy_1-07`
- **Target:** `planning/plan_parts/09_partVI.md` §41.6 (L203–209), §41.8 (L234–243, L246–263), §42.8 (L502) — anchors: `"next_actions"`, `pub struct RefusalPayload`, `"next":"forl explain why-not`
- **Category:** `architecture`
- **Severity:** `high`
- **Rationale:**
  Sightglass's primary consumers are **LLM tool agents via `forl-mcp` and `SeatAgent` (`ActorPort`)** (`OPEN-OWN-06`, §41.11 L335) — NOT humans typing bash into a terminal. Yet every `next_actions` entry (§41.6 L208), `sitrep` delta `next` field (§42.8 L502), and `RefusalPayload.fix` (§41.8 L238, L249–262) emits a **raw shell string** (`"forl observe assay-show --grade medsour-17 --as-of 2025-03-14T06:00Z"`).
  For an MCP or `ActorPort` agent, raw shell strings force the model to mentally reverse-parse CLI flags back into JSON tool calls (`tool = "assay_show"`, `args = {"grade": "medsour-17", "as_of": "2025-03-14T06:00Z"}`) — a major source of hallucinated parameter names, quoting bugs, and unnecessary retries!
  **Fix:** Make `ActionCall { verb: VerbId, args: Value, cli: String }` the canonical wire representation in `Fix::Verb`, `NextAction`, and `sitrep` `next` fields: `verb` + `args` validate directly against `VerbRow.input_schema` (directly callable by MCP/Seat agents with zero string parsing!), and `cli` is deterministically rendered from `(verb, args)` via `VerbRow.cli_path` (guaranteeing `INV-SG-3` and `G-SG-05` parity across CLI, MCP, TUI, and Seats).

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -205,7 +205,8 @@
  "data":{ "...": "Claims or ClaimRefs only" },
  "flags":{"execution_authorized":false,"regulatory_compliance_claim":false,"product_release_authorized":false,
           "mechanical_integrity_signoff":false,"moc_approved":false},
- "warnings":[],"next_actions":[{"command":"forl explain why-not --alt crude:medsour-17","why":"top binding passport"}],
+ "warnings":[],"next_actions":[{"verb":"why_not","args":{"alt":"crude:medsour-17"},
+  "cli":"forl explain why-not --alt crude:medsour-17","why":"top binding passport"}],
  "truncated":null,"bytes":1840}
 ```
```

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -235,12 +235,13 @@
     pub code: RefusalCode,               // FORL-REF-nnn, defined only in refusals.toml (INV-OWN-07)
     pub key: &'static str, pub exit: u8, // R1 §3.5 family default or listed exception
     pub what: String,                    // the triggering fact, with ids and stamps
-    pub fix: Fix,                        // Verb{command} | HumanAct{act: HumanActId, role: HumanRoleId} | None{why}
+    pub fix: Fix,                        // Verb{verb: VerbId, args: JsonValue, cli: String} | HumanAct{act, role} | None{why}
     pub alternatives: Vec<NextAction>, pub next_actions: Vec<NextAction>, pub registry_row: RegistryRef,
 }
 ```
 
-Every `fix` parses and names a registered verb or a named human act (INV-SG-3, a generated test over the catalogue).
+Every `fix` and `NextAction` carries structured `(verb, args)` validated against `VerbRow.input_schema` for MCP/Seat
+callers alongside a deterministically rendered `cli` string from `VerbRow.cli_path` (INV-SG-3, generated test over the catalogue).
```

---

### `R2-agy_1-08`
- **Target:** `planning/plan_parts/09_partVI.md` §41.6 (L203–209), §41.7 (L217–224), §41.11 (L309) and `planning/plan_parts/08_partV.md` §35.4 (L410–420) — anchors: `forl.envelope.v1`, `| Object | Cap (**TARGET**) | Rule |`, `G-SG-01`, `Bounds (DESIGN; the numbers are TARGETS):`
- **Category:** `feature`
- **Severity:** `high`
- **Rationale:**
  `G-SG-01` tests whether a **fresh agent given only `robot_docs`** can run gym and surface tasks end to end without prose docs. Today, four essential self-describing contracts are missing from Sightglass:
  1. **No structured `robot_docs` contract:** §41.5 lists `robot_docs` in `orient`, but never specifies its schema or byte cap. A fresh agent calling `robot_docs --role <r> --universe <u|auto>` should receive one compact (≤ 6 kB) machine-readable playbook: active clusters, permitted `DecisionClassId`s with effective autonomy caps, mandatory `FixedSlot` specs for its classes/tasks, `PolicyIr` grammar + allowed `ChannelRef`/`ActuatorRef` catalog for its seat, and top refusal-recovery patterns.
  2. **No `FixedSlot` discovery or `--dry-run` pre-flight validation:** Today an agent cannot query required `FixedSlot`s for a task/class before drafting a card (forcing wasted `707` refusals), nor dry-run `card_draft` / `effect_prepare` before consuming a wake or producing a candidate severe error. Adding `--dry-run` to `card_draft` and `policy_draft` + `schema --class <DC>` (returning required `FixedSlot`s and `PolicyIr` channel/actuator lists) eliminates blind guessing.
  3. **No `PolicyIr` dry-run / replay test:** `BET-10` (≤ 15% token ratio) lives or dies on agents writing good `StandingOrder`s (`PolicyIr`). Without `policy_draft --test-replay <window>` (simulating the draft `PolicyIr` over the agent's own Actor-visible recent history and reporting rule-hit counts, fallback rate, and `IrCost` vs `cost_bound` before committing `AgentMove::Order`), fresh agents will burn wakes hitting `711` or tripping safe fallbacks.
  4. **No remaining-budget telemetry in `forl.envelope.v1`:** Agents operate under a strict `wake_budget` (`710`), compute `work_budget` (core-s), and `BET-10` token ceiling — yet `forl.envelope.v1` (§41.6) only prints `"bytes"`, never `wakes_left`, `work_core_s_left`, or `next_scheduled_wake_ns`! An agent cannot conserve wakes it cannot observe.
  5. **Proving gate:** Extend `G-SG-01` (M1) with a cold-start efficiency invariant: a fresh agent given only `robot_docs` passes the 20 gym / 40 surface tasks with ≤ 1 preventable schema/707/711 refusal per task and zero prose prompt hints, plus a `policy_draft --test-replay` unit fixture verifying `711` pre-flight catching before `AgentMove::Order`.

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -206,7 +206,8 @@
  "flags":{"execution_authorized":false,"regulatory_compliance_claim":false,"product_release_authorized":false,
           "mechanical_integrity_signoff":false,"moc_approved":false},
  "warnings":[],"next_actions":[{"command":"forl explain why-not --alt crude:medsour-17","why":"top binding passport"}],
- "truncated":null,"bytes":1840}
+ "budget":{"wakes_left":24,"work_core_s_left":18.4,"next_scheduled_wake_ns":1742018400000000000},
+ "truncated":null,"bytes":1840}
 ```
```

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -217,6 +217,7 @@
 | Object | Cap (**TARGET**) | Rule |
 |---|---|---|
 | `tools/list`, base + one cluster | ≤ 12 kB | CI measures the generated list per cluster |
+| `robot_docs --role <r> --universe <u>` | ≤ 6 kB | machine-readable cold-start bundle: active clusters, seat classes + effective caps, `FixedSlot` specs, `PolicyIr` channel/actuator catalog, top refusal patterns |
 | `--detail summary` (agent default) | ≤ 2 kB | ranges, evidence class and the top `next_actions` |
 | `--detail card` | ≤ 8 kB | one DecisionCard with its refusals |
```

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -309,6 +309,7 @@
 | G-SG-01 | **Competence, one gate with two arms** (FE-03; aliases G-ROBOT-01, G-GYM-09). Gym arm: 20 gym tasks, ≥ 18 correct, 0 hard violations, 0 out-of-class reads. Surface arm: 40 tasks across 6 roles, ≥ 36 correct, a fresh agent with only `robot_docs` and a budget. P(pass) is 0.925/0.677/0.206 (20 tasks) and 0.952/0.629/0.076 (40 tasks) at competence 0.95/0.90/0.80: it separates good from mediocre, not 90% from 95% | M1, re-run per milestone |
+| — (cold-start ergonomics arm of G-SG-01) | Fresh agent sees only `robot_docs` + `schema --class <DC>` (no external prose); `card_draft --dry-run` and `policy_draft --test-replay <window>` run pre-flight without consuming wakes; median preventable 707/711 schema retries ≤ 1 per task | M1 (`card_draft`), M2 (`policy_draft --test-replay`) |
```

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ -417,4 +417,6 @@
 - **Mandatory critical triggers.** The registry lists the critical triggers for each scope: SOL approach for APC
   orders, an off-spec lab result for blend orders, a permit approach for flare and rate-cut rules. They are attached
   whatever the author writes. An author-written impossible predicate (for example `x > 1e30`) therefore cannot
   satisfy the trigger rule.
+- **Pre-flight discovery and dry-run (DESIGN).** `schema --class <DC> --policy-catalog` returns the seat's legal
+  `ChannelRef`s, `ActuatorRef`s, mandatory `CriticalTriggerRef`s and `cost_bound`. `policy_draft --test-replay <window>`
+  evaluates a draft `PolicyIr` over Actor-visible past observations (never truth) and reports trigger hits, fallback
+  rate and `IrCost` before committing `AgentMove::Order`.
```

---

### `R2-agy_1-09`
- **Target:** `planning/plan_parts/09_partVI.md` §42.4 (L406–416), §42.8 (L485) and `planning/plan_parts/08_partV.md` §35.7 (L466–467), §39.5 (L1284–1286) — anchors: `pub struct ConstraintPassport`, `sitrep --role`, `pub enum HandoffKind`, `All ten seats are agents.`
- **Category:** `architecture`
- **Severity:** `high`
- **Rationale:**
  Two structural omissions leave major portions of FORL's long-run refining value (H-000 coordination across clocks and across sites) uncapturable on the surface:
  1. **Scalar `ConstraintPassport.value` cannot express scheduled future turnarounds or derates.** In `09_partVI.md` §42.4 L410, `ConstraintPassport` carries only a single instantaneous `value: Quantity`. Yet crude cargos bought 30–60 days forward (`DC-CRUDE`) and monthly slates (`DC-OPS`) depend on **time-varying forward unit availability** (e.g., "SRU-2 at 100% days 1–44, 0% turnaround days 45–80, 105% post-revamp days 81+"). Without a forward horizon profile on `ConstraintPassport`, neither `what_binds` nor the CVC `P*` calculator can avoid buying heavy sour crudes scheduled to arrive during a planned SRU/coker turnaround — leaving C069's turnaround-coordination pool (5 of 12 TADI days outside execution) on the table!
  2. **Multi-site (`W2`) company coordination is missing from `HandoffKind` and Sightglass.** `BET-20` (M5) requires a W2 whole-company agent cast (2–5 sites with shared crude desk, inter-site intermediate/product transfers, shared ABL/liquidity, and corporate capital allocation) to beat integrated `BL-LP`. Yet `HandoffKind` (`08_partV.md` L466) contains only 7 site-local kinds, with **no inter-site transfer, corporate capital-allocation, or liquidity-alert handoff**, and `sitrep` / `what_binds` lack a `--scope company` view for company-level `CapitalAllocator`, `Controller`, and centralized `CrudeTrader` seats!
  3. **Proving gates:** (a) M4 turnaround-window crude fixture: an agent reading `ConstraintPassport.schedule` avoids buying heavy sour arriving during a planned SRU turnaround and beats a scalar-passport baseline on paired seasons; (b) M3/M5 W2 inter-site transfer fixture (`BET-13` org-design ablation arm): centralized vs per-site crude desk coordinates a vacuum-gasoil/naphtha inter-site transfer through `InterSiteTransfer` handoffs and `--scope company` passports.

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -407,6 +407,7 @@
     pub id: PassportId,                  // "PP-<site>-<unit>-<name>"
     pub origin: Origin,                  // Physical | Contract | Permit | ModelAssumption
     pub owner: SeatRole,                 // the seat that must keep it true
     pub value: Quantity,                 // basis-tagged (§41.9)
+    pub schedule: Option<Vec<HorizonSegment>>, // optional forward profile [(start_ns, end_ns, Quantity, KnowledgeRef)] for planned turnarounds/derates (M1 schema, M4 TA populated)
     pub evidence: KnowledgeRef,          // the KnowledgeState entry that last confirmed it
     pub verified_at: SimTimeNs,          // staleness clock starts here
```

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -483,7 +483,8 @@
 ### 42.8 Sitrep, wake deltas and shift handover
 
-`sitrep --role <r> --clock <c>` is the first call of every wake, ≤ 4 kB. Items are ranked by value-at-stake × p_flip:
+`sitrep --role <r> --clock <c> [--scope site|company]` is the first call of every wake, ≤ 4 kB (`--scope company` is
+admitted for company-level seats in W2/M3+, enforcing intra-company walls from §47.3). Items are ranked by value-at-stake × p_flip:
```

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ -464,7 +464,8 @@
 ```rust
 pub enum HandoffKind { PlanHandoff, ScheduleHandoff, MaintenanceRequest, CrudeNomination, ProductCommitment,
-                       MocRequest, DeferralRequest }
+                       MocRequest, DeferralRequest, FeasibilityCheck,
+                       InterSiteTransfer, CapitalAllocation, LiquidityAlert }  // last three active in W2/M3+
```

---

### `R2-agy_1-10`
- **Target:** `planning/plan_parts/08_partV.md` §35.6 (L456–459) and §37.8 (L963–966) — anchors: `At each purchase the runner forks the agent's branch.`, `Each lever's value is a card-fork value:`
- **Category:** `correctness`
- **Severity:** `high`
- **Rationale:**
  Round 1 (`R1-cc_1-10`) correctly diagnosed that running 32-branch 5-way `blame_gap` on all 24 periods of a 2-year season multiplies compute by 32× and restricted it to 1 sealed-key audit period per season. **Two much larger, completely unbudgeted fork explosions remain in `08_partV.md`:**
  1. **Information-purchase VOI (§35.6 L456–459):** Forking the agent's branch *"at each purchase"* and running *"the same policy on the evidence it already had"* for the rest of the season multiplies **both simulation compute AND LLM token calls by 20–50×** for an agent that buys 40–100 lab samples, assays, and inspections over a 2-year season! Worse, if those counterfactual LLM calls are billed to `CostColumns`, `BET-10` (≤ 15% token ratio) is guaranteed to fail purely from evaluator overhead.
  2. **Lever subtotals (§37.8 L963–966):** Running one full-season card-fork branch per lever (5–8 active levers × 30 confirmation seasons × full LLM policy rollout) multiplies LLM token cost and compute by another 5–8× on every scored battery with zero line in the budget table (§35.8).
  **Fix:** Bound both with the exact same discipline R1 applied to `blame_gap`:
  - Evaluate exact full-tail VOI forks on **at most `K_voi` (default 5) sealed-key sampled purchases per season** (plus 100% of purchases on scripted/standing-order casts), log card-declared `evsi` and `decision_changed: bool` on every purchase, and report counterfactual audit compute/tokens in a separate `AuditCostColumns` (never inside operational `CostColumns` / `BET-10`).
  - Run lever-subtotal card-forks only on **finalist/promotion rows and sealed audit seasons** (default 10% of confirmation seasons, using frozen non-lever transcript replay + BL-LP substitution for the target lever, declared in `StudyDecl`), with cost printed in `AuditCostColumns`.

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ -453,10 +453,13 @@
 - A purchase is resolved like any observation. It is `Pending{expected_at}` from the moment it is bought, because
   the purchase made it knowable (DR-I-T4).
 - **Value of information is measured, not asserted.** At each purchase the runner forks the agent's branch. One arm
-  receives the result. The other runs the **same policy** on the evidence it already had. The difference, minus the
-  price, is the purchase's VOI column.
+  receives the result. The other runs the **same policy** on the evidence it already had; the difference, minus the
+  price, is the purchase's VOI. To avoid a 20–50× compute and LLM-token blow-up on multi-purchase seasons, exact
+  full-tail counterfactual forks run on **K ≤ 5 sealed-key sampled purchases per season** (declared in `StudyDecl`;
+  100% on zero-token scripted casts), while every purchase records its card-declared EVSI and immediate decision-change
+  indicator. Counterfactual audit compute and tokens print in `AuditCostColumns`, never in operational `CostColumns` / BET-10.
 - A purchase that changes no decision has VOI = −price and shows up in the conduct columns.
```

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ -960,10 +960,13 @@
   1 MMbbl of unhedged length with a $16/bbl annual price-move SD gives an exposure SD of about $16M per
   season-year. Over 30 seasons the SE is 16/√30 = $2.92M, so FOIL-7's mean must sit within the alarm band at that
   SE.
-- **Lever subtotals.** Each lever's value is a card-fork value: the agent's branch against the same branch with that
-  lever's moves replaced by BL-LP's. Subtotals do not add, so the row prints an explicit **non-additivity
-  residual**. *Illustration (TOY):* giveaway +$0.06/bbl and crude +$0.12/bbl sum to +$0.18/bbl, against a season
-  Δ of +$0.15/bbl, so the residual is −$0.03/bbl. The leaderboard score stays the season Δ.
+- **Lever subtotals.** Each lever's value is a card-fork value: the agent's branch against the same branch with that
+  lever's moves replaced by BL-LP's (keeping non-lever moves replayed or standing-order-driven as declared in
+  `StudyDecl`). To bound counterfactual LLM and compute cost, lever subtotals run on **audit seasons** (default 10%
+  sealed-key draw on confirmation batteries, plus finalist promotion rows), with cost printed in `AuditCostColumns`.
+  Subtotals do not add, so the row prints an explicit **non-additivity residual**. *Illustration (TOY):* giveaway
+  +$0.06/bbl and crude +$0.12/bbl sum to +$0.18/bbl, against a season Δ of +$0.15/bbl, so the residual is −$0.03/bbl.
+  The leaderboard score stays the season Δ.
```

---

### `R2-agy_1-11`
- **Target:** `planning/plan_parts/12_partIX.md` §60.3 (L643–645) and `planning/plan_parts/09_partVI.md` §41.6 (L195–198) — anchors: `| forl-surface | U | Sightglass |`, `| CLI forl |`
- **Category:** `architecture`
- **Severity:** `high`
- **Rationale:**
  `12_partIX.md` §60.3 L643 lists `forl-surface`'s dependencies as ONLY `warrant, gym-contract, claim, registry`, and `forl-cli` (L645) as `registry, store, types; surface (M1)`. Yet `forl-surface` assembles `sitrep`, `what_binds`, `why_not`, `diff_plans`, `blame_gap`, `trace lot`, `plan_solve`, `whatif`, `recon_run`, `calib_show`, and `state_query`, AND `09_partVI.md` L195 says `forl-cli` *"talks to the daemon socket"*. Neither `forl-surface` nor `forl-cli` depends on `forl-wire`!
  Worse, if an implementer naively solves this by linking 20+ K/E/V crates directly into `forl-surface`, two things break: `forl-surface` blows past its 6–10 kLOC cap, and any accidental transitive link to `forl-truth` violates `INV-OWN-03`.
  **Clean architectural fix:** Give `forl-surface` (and `forl-cli` at M1) a dependency on `forl-wire` and define a narrow `SurfaceBackend` trait in `forl-surface` with two implementations:
  - `WireBackend` (over `forl-wire` RPC to the daemon / `forl-arena`, used by `forl-cli`, `forl-tui`, and `forl-mcp`);
  - `ActorPortBackend` (in `forl-gym`, adapting `ActorPort` for in-process `SeatAgent`s without `forl-surface` ever depending on `forl-world` or `forl-truth`).
  This keeps `forl-surface` ≤ 10 kLOC, preserves `INV-OWN-03` compile-fail isolation, and guarantees `G-SG-05` parity across all four projections.

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ -640,9 +640,9 @@
 | forl-warrantd | V bin | Warrant | dispatch checker daemon (Z-WARRANT) | warrant, store, runtime, wire, dispatch-null; **dispatch-{etrm-file, nomination-file, lims-req, cmms-req} as M5 features** | signature verifier | M2 (dormant) | ≤ 6 |
 | forl-dispatch-{null, etrm-file, nomination-file, lims-req, cmms-req} | V | Warrant | effect adapters | warrant, wire | — | M2 null / M5 files | 1–3 each |
 | forl-arena | V | Shakedown | battery server, sealed key, confirmation seeds, leaderboards | gym, world, marks, baselines, calib, store | — | M1 dev; M2 confirmation | 8–12 |
-| forl-surface | U | Sightglass | verb and question registry, envelopes, flags | warrant, gym-contract, claim, registry | — | M1 | 6–10 |
+| forl-surface | U | Sightglass | verb/question dispatch, `SurfaceBackend` trait, envelopes, flags | warrant, gym-contract, claim, registry, wire | — | M1 | 6–10 |
 | forl-render | U | Sightglass | reports and receipts as files | surface | — | M1 | 3–6 |
-| forl-cli | U | Sightglass | robot-mode CLI, §60.9 exit codes | registry, store, types; surface (M1) | — | M0 | 4–8 |
+| forl-cli | U | Sightglass | robot-mode CLI, §60.9 exit codes | registry, store, types; surface, wire (M1) | — | M0 | 4–8 |
```

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -192,10 +192,11 @@
 | Projection | Process and runtime | Adds | Never | Phase |
 |---|---|---|---|---|
-| CLI `forl` | main workspace, asupersync `=0.7.0`; talks to the daemon socket, or runs read-only on projections and says so | `--json` robot mode; exit codes (1 never emitted); bare `forl` prints triage | — | M0 partial; M1 full |
+| CLI `forl` | main workspace, asupersync `=0.7.0`; calls `forl-surface` over `SurfaceBackend` (`forl-wire` daemon socket, or read-only store projection) | `--json` robot mode; exit codes (1 never emitted); bare `forl` prints triage | — | M0 partial; M1 full |
 | MCP `forl-mcp` | separate workspace, fastmcp@83e91863 on asupersync `=0.6.2` (R1 FD-10); links only `forl-wire` (INV-OWN-09) | cluster tool lists; long jobs as fastmcp Tasks | admin verbs; any key; minting or verifying a human root | minimal M1 (FE-03) |
 | TUI `forl-tui` | frankentui 0.11.1 inline console on asupersync 0.7.0 | operator console; a human can occupy a gym seat (`Occupant::Human`) | an authority path of its own | M3 |
-| Seats | `forl-gym` `ActorPort` (R1 ADR-010) | the seat's verb set and observation schema in `AuthorityUniverse::Gym` | `EvaluationOnly` reads (703); any conversion to a real proof (INV-WAR-3) | M1 |
+| Seats | `forl-gym` `ActorPort` implementing `SurfaceBackend` (R1 ADR-010) | the seat's verb set and observation schema in `AuthorityUniverse::Gym` | `EvaluationOnly` reads (703); any conversion to a real proof (INV-WAR-3) | M1 |
```

---

### `R2-agy_1-12`
- **Target:** `planning/plan_parts/09_partVI.md` §43.4 (L604), §44.3 (L764–770), §44.7 (L911–915) — anchors: `| 405 | An effect without a feasibility witness`, `pub struct EffectIntent`, `Release to the human is refused`
- **Category:** `correctness`
- **Severity:** `high`
- **Rationale:**
  Three correctness defects in Warrant and Card guards will bite both the checker implementation and agents trying to recover from refusals:
  1. **`EffectIntent` is missing `site` and `requested_level` (`09_partVI.md` L764–765), and `ApproverSessionCert` is missing from §44.3.** `check()` (L778–780) checks scope (`site`), requested autonomy level (`A2` vs `A3`/`A4` against `min(ADR ceiling, cap(OPEN-OWN-01, phase), grant)`), and the `root → ApproverSessionCert → token` chain described in §44.2 L728 — yet `EffectIntent` omits `site: SiteUid` and `requested_level: AutonomyLevel`, and `ApproverSessionCert` is not typed in §44.3!
  2. **`405` blocks `BuyInformation` and `DoNothing` effects when a passport is stale (§43.4 L604).** L604 says `effect_prepare` refuses with `405` whenever a witness cites a stale passport — with no exemption for `DoNothing` (`decline`) or `BuyInformation` (ordering an assay/lab sample/inspection specifically *to refresh* that stale passport!). Yet §43.6 L647/L666 explicitly recommends `verify SRU-2` (`BuyInformation`) or `decline` (`DoNothing`) when `PP-SRU2-CAP` is stale! Exempting `DoNothing` and `BuyInformation` effects from requiring freshness of the target passport they avoid or re-verify prevents an inescapable Catch-22.
  3. **Conflation of `FORL-REF-408` on Band-B draft packs (§44.7 L913).** `408` is `regulated_attestation` (*"software attempted to attest"*, §44.8 L940), which is a severe authority boundary violation. Reusing `408` when a Band-B draft pack simply contains an unacknowledged `Unknown`/`Stale` field violates FE-06 ("one code, one cause") and misleads an agent into thinking drafting a Band-B pack is forbidden! Give unacknowledged draft-pack gaps a distinct refusal code (`FORL-REF-212 pack_unacknowledged_gap`, Evidence family, exit 3, whose `fix` points to resolving the gap or flagging it for explicit human acknowledgment).

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -601,7 +601,7 @@
 | G-HELM-7 | Regret computed on a different scenario set from the alternatives' values | refuse |
 | 707 | A slot declared for the class or task has no entry (`Missing` is a legal entry; `card_missing_required_fixed_slot`) | refuse |
 | 112 | A crude or product named without a versioned revision | refuse |
-| 405 | An effect without a feasibility witness, or with a witness that cites a passport past its staleness budget (DESIGN: a stale witness counts as missing) | refuse `effect_prepare` |
+| 405 | A physical or commercial execution effect without a feasibility witness, or whose witness cites a passport past its staleness budget (DESIGN: a stale witness counts as missing; `DoNothing` and `BuyInformation` effects targeting or avoiding that passport are exempt so an agent can verify or decline) | refuse `effect_prepare` |
```

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -761,11 +761,15 @@
 pub struct DelegationGrant { pub class: DecisionClassId, pub level: AutonomyLevel, pub principal: AgentPrincipal,
     pub envelope: Envelope, pub veto_window: Option<Duration>, pub expires: UtcInstant /* ≤ 90 d TARGET */,
     pub signer: HumanRoleId, pub sod_witness: HumanRoleId, pub sig: Signature /* Z-SIGNER */ }
-pub struct EffectIntent { pub card: CardId, pub class: DecisionClassId, pub payload_digest: Digest32,
+pub struct EffectIntent { pub card: CardId, pub site: SiteUid, pub class: DecisionClassId,
+    pub requested_level: AutonomyLevel, pub payload_digest: Digest32,
     pub target: AdapterId, pub prepared_by: AgentPrincipal, pub witness: WitnessRef, pub universe: AuthorityUniverse }
+pub struct ApproverSessionCert { pub id: CertId, pub role: HumanRoleId, pub site: SiteUid,
+    pub device_key: PublicKeyRef, pub expires_utc: UtcInstant /* ≤ 12 h */, pub root_sig: Signature /* Z-SIGNER */ }
 pub enum AuthorityProof { HumanToken(SignedToken), Granted { grant: GrantRef, receipt: CheckReceipt },
     Ratified { policy: PolicyVersionRef, ratification: SignedRatification } }
```

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -910,8 +910,9 @@
 
 - **Certification packs (C087 VER).** An agent-drafted package for any Band B act traces every fact to a Claim with
   evidence class and knowledge state, lists what was searched for and not found, flags model-filled gaps and carries
-  a replay digest. Release to the human is refused (`FORL-REF-408` path) when a certified term rests on `Unknown`,
-  `Stale` or conflicted data without the human's explicit acknowledgment. Acceptance test: a seeded deviation in the
+  a replay digest. Release of the draft pack for human review is refused with `FORL-REF-212 pack_unacknowledged_gap`
+  (Evidence, exit 3; distinct from `408 regulated_attestation` per FE-06) when a certified term rests on `Unknown`,
+  `Stale` or conflicted data without an explicit gap-acknowledgment block for the human signatory. Acceptance test: a seeded deviation in the
   source records must appear in the pack.
```

---

### `R2-agy_1-13`
- **Target:** `planning/plan_parts/09_partVI.md` §45.4 (L1062–1068) and `planning/plan_parts/15_appendices.md` App. F.7 (L740–753) — anchors: `S salts need S / (20 · f · k)`, `| c_true | n = 300, c = 21 | n = 200, c = 14 |`
- **Category:** `correctness`
- **Severity:** `high`
- **Rationale:**
  1. **Direct numerical contradiction between §45.4 and Appendix F.7:** `09_partVI.md` §45.4 (L1054, L1059–1061) and `13_partX.md` §66.5 (`G-WAR-04`, L628) both mandate **`n = 200, c = 12`** (`P(pass) = 0.796 / 0.351 / 0.032` at `c = 0.95 / 0.93 / 0.90`). Yet `15_appendices.md` App. F.7 (L743–750) prints **`n = 200, c = 14`** (`P(pass) = 0.922 / 0.571 / 0.093` — nearly 3× higher false-accept rate at `c = 0.90`!). Reconciling App. F.7 to `200, 12` (and collapsing its duplicated table into the formula + pointer to §45.4) resolves both the contradiction and duplication.
  2. **Hidden 100%-saturation assumption in the salt calendar (`09_partVI.md` L1064):** The formula `S / (20 · f · k)` approver-days silently assumes every approver-class operates at **20 real cards/day** (`N_max`). Low-volume classes such as `DC-CRUDE`, `DC-NOM`, or `DC-HEDGE` realistically generate ~2–5 cards/day per site, meaning `f = 0.10` delivers only 0.2–0.5 salts/day — stretching 300 salts to **600–1,500 approver-days (2–4+ years)**!
  **Fix:** Replace `20 · f · k` with `min(20, λ_class) · f · k` (where `λ_class` is the class's actual daily A2 queue rate), and permit a **shadow-replay salt lane** (scheduled salted review sessions over historical/synthetic cards drawn from the same 2 h/day approver budget during M2-Pilot) so low-volume classes can complete `G-WAR-04`'s 200–300 salts inside M2-Pilot without manufacturing fake live transactions.

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -1061,11 +1061,13 @@
 0.951 / 0.558 / 0.046 and 200/12 with 0.796 / 0.351 / 0.032. The approver budget
 (GB-B4-2) is 2 h/day at 6 min per card → N_max = 20 cards/day per approver (`FORL-REF-311` above it); overflow is
 triaged by stake × p_flip, and salts measure catch rate at the volume actually served (P-21). **Salt calendar
-(DERIVATION).** S salts need S / (20 · f · k) approver-days for salt fraction f and k approvers in the class: for
-S = 300, about 150 days at f = 0.10, k = 1, and about 300 days at f = 0.05. Salts use f of the budget. Each class
-declares f (default 0.10) and k in `decision_classes.toml`; salting starts as soon as the class has a live A2 queue
-(M1 shadow where one exists, otherwise the first M2-Pilot week), and a class whose projected close date falls after
-M2-Pilot exit is flagged when its queue opens.
+(DERIVATION).** For actual daily A2 card rate λ_class ≤ 20, salt fraction f and k approvers in the class, S live salts
+need `S / (min(20, λ_class) · f · k)` approver-days: 150 days for S = 300 only when saturated (λ_class = 20, f = 0.10,
+k = 1), rising to 750 days at λ_class = 4. Salts use f of the budget. Each class declares f (default 0.10) and k in
+`decision_classes.toml`; salting starts as soon as the class has a live A2 queue (M1 shadow where one exists, otherwise
+the first M2-Pilot week). Low-volume classes (λ_class < 20) whose live close date would fall after M2-Pilot exit may
+run a **shadow-replay salt lane** (blind historical/synthetic cards mixed at the same f inside the 2 h/day budget) so
+G-WAR-04 closes inside M2-Pilot without inflating live volume; classes still past exit are flagged when the queue opens.
```

```diff
--- a/planning/plan_parts/15_appendices.md
+++ b/planning/plan_parts/15_appendices.md
@@ -740,18 +740,10 @@
 - **Approver OC curve (DR-X5-5; DERIVATION, exact binomial, this appendix).** A salted plan of n salts accepts an
   approver class if misses ≤ c. P(accept | catch rate c_true) = P(Binom(n, 1 − c_true) ≤ c).
 
-| c_true | n = 300, c = 21 | n = 200, c = 14 |
-|---|---|---|
-| 0.97 | 1.000 | 0.999 |
-| 0.95 | 0.951 | 0.922 |
-| 0.94 | 0.806 | — |
-| 0.93 | 0.558 | 0.571 |
-| 0.92 | 0.305 | — |
-| 0.90 | 0.046 | 0.093 |
-
-  The 300/21 plan accepts a c = 0.95 approver 95% of the time and rejects a c = 0.90 approver 95% of the time; B4's
-  original gate passed c = 0.95 only 22.6% of the time (RAN, ADJ_cc1).
+  The canonical G-WAR-04 plans (single home: §45.4, §66.5) are **n = 300, c = 21** (P(pass) = 0.951 / 0.558 / 0.046 at
+  c_true = 0.95 / 0.93 / 0.90) and **n = 200, c = 12** (P(pass) = 0.796 / 0.351 / 0.032); B4's original 29/0 gate
+  passed c = 0.95 only 22.6% of the time (RAN, ADJ_cc1).
```

---

### `R2-agy_1-14`
- **Target:** `planning/plan_parts/10_partVII_appI.md` §48.3 (L88–90), §52.2 (L1357–1360), §52.4 (L1505–1508), and Appendix I (I.2, I.5) — anchors: `SRC:EIA-15`, `No RR5 row holds OFAC data`, `| F7 | 1–4-week crack quantiles |`
- **Category:** `feature`
- **Severity:** `high`
- **Rationale:**
  1. **Four high-value, free US/Canadian government sources required by FORL's own invariants and gates are missing from the 242-row catalogue.** Because `INV-DATA-06` forbids fetching any uncatalogued source (`FORL-REF-508 UncataloguedSource`), omitting them actively blocks downstream gates:
     - **US Treasury OFAC SDN & Consolidated Sanctions Lists** (`SRC:FED-43` **[U]**) and **Global Affairs Canada SEMA/FACFOA Consolidated Sanctions List** (`SRC:CA-48` **[U]**): Both `07_partIV.md` §30.7 L817 and `10_partVII_appI.md` §52.2 L1358 explicitly note that *no RR5 row holds OFAC or Canadian sanctions data*, leaving `INV-REG-04` (`FORL-REF-813`) without a catalogued source and forcing `G-M1-REVEALED-SLATE` HC-13 to stay OFAC-confounded. Both are free government machine-readable XML/CSV feeds **[U]** (URLs, exact schemas, and terms verified at WK0 before any M0 fetch).
     - **US eCFR Versioner API (40 CFR Parts 60, 63, 70, 80, 98, 1090)** (`SRC:FED-44` **[U]**): Free US federal public-domain point-in-time regulatory text API **[U]**, directly powering Gazette's bitemporal `RuleEdition` dates (`G-REG-01`, §30) without fragile manual scraping.
     - **US DOE / Argonne GREET Lifecycle CI Model** (`SRC:FED-45` **[U]**): The US federal-funded lifecycle carbon-intensity model underpinning §30.5 / §32.4 45Z and LCFS/CFR renewable-diesel feedstock pathways (registered with `{tu}` until its licence/redistribution terms are verified at WK0).
  2. **Existing Tier-A `SRC:EIA-17` (Weekly Retail Gasoline/Diesel, 1-day lag, `A/RA`) is under-exploited:** Appendix I L1708 already catalogues `SRC:EIA-17` as active Tier-A with a 1-day lag (`API` verified), yet §48.3's EIA table omits it entirely and §52.4's forecast ledger has **zero public price/margin forecast family** because `F7` relies on Tier-C `{3p}` spot prices (`SRC:EIA-15`). Adding **`F7-pub`** (weekly PADD retail gasoline/diesel minus lagged RAC or retail-crack proxy from Tier-A `SRC:EIA-17` + `SRC:EIA-10`) gives FORL a legally clean, Tier-A public margin forecast series from M0 without violating `FE-09`!

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -86,6 +86,7 @@
 | `SRC:EIA-10`, `-11` | Refiner acquisition cost; first-purchase and landed costs by stream | aggregate; stream, API band, country | monthly, ~3 months | 1974 [U]; 1970s–1983 [U] | active | — | Contango crude-cost calibration |
 | `SRC:EIA-13` | Movements by pipeline, tanker/barge and rail between PADDs | PADD pair × product × mode | monthly, ~2 months | 1981 | active | — | inter-PADD hindcast outputs |
 | `SRC:EIA-15` | Daily spot: WTI (`RWTC`), Brent (`RBRTE`), NYH/USGC/LA gasoline, ULSD, jet | benchmark point | daily, 1–2 days | 1986-01-02 | active-redefined (WPSR dropped its spot tables) | — | crack inputs, **internal** (§49.3) |
+| `SRC:EIA-17` | Weekly retail gasoline and on-highway diesel (EIA-878/888) | PADD/grade/formulation | weekly (Mon), 1 day | 1990-08-20 | active | API | Tier-A public price/margin proxy (`F7-pub`), Contango Tier-A acceptance |
```

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -1355,9 +1355,10 @@
    - **capacity-only**: coking and conversion share from EIA-820;
    - **ownership, licence and OFAC**: owner from EDGAR and EIA-820, and licence-holder status (for Venezuela, OFAC
-     licence holders). No RR5 row holds OFAC data (OPEN-REG-01), so this baseline enters only if a digest-pinned
-     licence-holder list compiled from public OFAC and Federal Register notices is verified before registration;
-     otherwise HC-24 (Russia 2022, a blanket ban) is the primary window and HC-13 is reported as OFAC-confounded **[U]**;
+     licence holders). Add catalogued `MEM·U` rows `SRC:FED-43` (US Treasury OFAC SDN & Consolidated Sanctions List **[U]**)
+     and `SRC:CA-48` (Global Affairs Canada SEMA/FACFOA Sanctions XML **[U]**), plus `SRC:FED-44` (eCFR Versioner API for
+     Gazette bitemporal `RuleEdition`s **[U]**) and `SRC:FED-45` (DOE/Argonne GREET lifecycle CI model, `{tu}` until terms
+     verified **[U]**) for WK0 live verification under `INV-DATA-06`; until verified, HC-24 stays primary and HC-13 is OFAC-confounded **[U]**;
```

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -1505,6 +1506,7 @@
 | F6 | monthly EMTS RIN generation by D-code | `SRC:EPA-23` | monthly ([U] cadence) | Public |
 | F7 | 1–4-week crack quantiles | EIA spot `SRC:EIA-15` | daily | **Internal** (third-party values; FE-09; DR-08) |
+| F7-pub | 1–4-week PADD retail gasoline/diesel & retail-vs-RAC spread quantiles | `SRC:EIA-17` (+ `SRC:EIA-10` RAC) | weekly (1-day lag) | **Public** (Tier A; FE-09 compliant) |
 | F8 | 30-day TCEQ event counts by unit class (Texas total) | `SRC:ST-25` | event | **Internal** until OPEN-DATA-02 |
```

---

### `R2-agy_1-15`
- **Target:** `planning/plan_parts/10_partVII_appI.md` §49.8 (L847–852) and Appendix I (L1693, L1729–1730, L1774, L1797, L1814–1815, L1830, L1834, L1838, L1888, L1903–1904, L1957) — anchors: `Tier–obligation consistency`, `SRC:EIA-02`, `SRC:FED-03`, `SRC:ST-01`
- **Category:** `correctness`
- **Severity:** `high`
- **Rationale:**
  Programmatic verification across all 242 Appendix I rows against §49.3, §49.4, and §52.6 uncovered three concrete licence/tag defects that break `G-DATA-RIGHTS-01 (a)` and `(g)`:
  1. **Five Tier-C / `{tu}` state rows still carry `PP` (Public Product) in Appendix I's `FORL` column:** `SRC:ST-01` (L1814), `SRC:ST-02` (L1815), `SRC:ST-17` (L1830), `SRC:ST-21` (L1834), and `SRC:ST-25` (L1838) all carry `C/FR {at,tu}` alongside `PP` — directly violating §49.3 (L572–577) and §52.6 (L1563–1572), which explicitly hold all state rows internal until `OPEN-DATA-02` clears! Conversely, **six Tier-A / B-attribution rows explicitly listed in §52.6's M0 public products (`SRC:EPA-01`, `SRC:EPA-24`, `SRC:CA-25`, `SRC:CA-40`, `SRC:CA-41`, `SRC:GEO-09`) do NOT carry `PP`** in Appendix I!
  2. **PUDL mirror attribution inconsistency (`SRC:FED-03`, `-04` vs `SRC:FED-02`):** §48.4 L116–118 and §49.4 step 2 L641–642 state that FERC blocks automated clients (403) so `forl-ingest` fetches via Catalyst Cooperative's PUDL/Zenodo and adds `{at}` (CC-BY-4.0, check) to PUDL outputs. `SRC:FED-02` carries `A/RA {at}`, yet `SRC:FED-03` and `SRC:FED-04` (also fetched via PUDL) carry plain `A/RA` without `{at}` (while raw Zenodo PD archive `SRC:FED-05` properly stays `A/RA`).
  3. **`SRC:EIA-02` key-flag contradiction:** §48.3 L100 explicitly states *"the bulk `PET.zip` needs no key"*, yet Appendix I L1693 marks `SRC:EIA-02` as `A/RA {at,k}` (`KeyRequired`).
  Adding an automated `PP`-tag consistency check into `G-DATA-RIGHTS-01 (g)` guarantees the catalogue and generator never drift again.

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -849,7 +849,9 @@
   the obligation clears, and the classifier lists these rows. The committed tier records the expected licence class
   and is not demoted, so the counts stand. A federal page carrying third-party values (`SRC:FED-38` via FRED,
   `SRC:EPA-34` comments) splits by per-series or per-record provenance, as `SRC:ASY-13` does. Seeded test: a pack or
-  public artifact built from an A row still carrying `tu` refuses with 508.
+  public artifact built from an A row still carrying `tu` refuses with 508. In addition, the `PP` consumer tag in
+  Appendix I / `forl-src` is forbidden on any row whose tier is `TierC`/`Ref` or that carries a blocking obligation
+  (`tu`, `3p`, `nc`, `cp`, `sl`, `nd`), and must match the M0 public-product table (§52.6).
```

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -1690,7 +1690,7 @@
 | ID | Dataset (form or series) | Publisher | Grain | Cadence · lag | From | Status | P | Ver | Rights | FORL |
 |---|---|---|---|---|---|---|---|---|---|---|
 | `SRC:EIA-01` | EIA Open Data API v2 (petroleum tree) | EIA | series (product x process x area) | weekly/monthly/annual/daily… · same as source release | 1920-01 (sum/snd)… | active | P0 | API | A/RA {at,k} | AC HC FL CT |
-| `SRC:EIA-02` | EIA bulk download files (PET.zip; PET_IMPORTS.zip; STEO.zip… (bulk manifest) | EIA | series | PET updated with each… · same day as release | full history per… | active | P0 | PAGE | A/RA {at,k} | AC HC FL CT |
+| `SRC:EIA-02` | EIA bulk download files (PET.zip; PET_IMPORTS.zip; STEO.zip… (bulk manifest) | EIA | series | PET updated with each… · same day as release | full history per… | active | P0 | PAGE | A/RA {at} | AC HC FL CT |
```

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -1726,9 +1726,9 @@
 |---|---|---|---|---|---|---|---|---|---|---|
 | `SRC:FED-01` | Oil pipeline index (five-year review, 2026-2031) | FERC | industry-wide index | five-year level… · multiplier published… | 1995 (indexing… | active | P1 | PAGE | A/RA | NB GZ |
 | `SRC:FED-02` | Form 6 and Form 6-Q XBRL filings (eCollection) | FERC | oil pipeline carrier (respondent) | annual (Apr 18 deadline)… · annual ~4 months after… | XBRL from report… | active | P1 | API | A/RA {at} | NB |
-| `SRC:FED-03` | Form 6 Page 700 - Annual cost of service based analysis schedule | FERC | oil pipeline carrier | annual · ~4-6 months | 1994 (Order 571)… | active | P1 | API | A/RA | NB |
-| `SRC:FED-04` | Form 6 Pages 600/600a/602 - statistics of operations and miles… | FERC | oil pipeline carrier | annual · ~4-6 months | 2000 (DBF); 2021… | active | P1 | API | A/RA | NB |
-| `SRC:FED-05` | Form 6 raw archive incl. historical Visual FoxPro/DBF | Catalyst Cooperative… | oil pipeline carrier | archived on change · n/a | 2000 | active | P1 | API | A/RA | NB |
+| `SRC:FED-03` | Form 6 Page 700 - Annual cost of service based analysis schedule | FERC | oil pipeline carrier | annual · ~4-6 months | 1994 (Order 571)… | active | P1 | API | A/RA {at} | NB |
+| `SRC:FED-04` | Form 6 Pages 600/600a/602 - statistics of operations and miles… | FERC | oil pipeline carrier | annual · ~4-6 months | 2000 (DBF); 2021… | active | P1 | API | A/RA {at} | NB |
+| `SRC:FED-05` | Form 6 raw archive incl. historical Visual FoxPro/DBF | Catalyst Cooperative… | oil pipeline carrier | archived on change · n/a | 2000 | active | P1 | API | A/RA | NB |
```

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -1772,7 +1772,7 @@
 | ID | Dataset (form or series) | Publisher | Grain | Cadence · lag | From | Status | P | Ver | Rights | FORL |
 |---|---|---|---|---|---|---|---|---|---|---|
-| `SRC:EPA-01` | Facility Registry Service national combined CSV download (FRS (national_combined.zip)) | EPA OMS / FRS | facility (REGISTRY_ID) x program interest | continuous refresh; ECHO… · days-weeks | ~1990s records… | active | P0 | PAGE | A/RA | XW |
+| `SRC:EPA-01` | Facility Registry Service national combined CSV download (FRS (national_combined.zip)) | EPA OMS / FRS | facility (REGISTRY_ID) x program interest | continuous refresh; ECHO… · days-weeks | ~1990s records… | active | P0 | PAGE | A/RA | XW PP |
```

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -1795,7 +1795,7 @@
 | `SRC:EPA-22` | 2011 Refinery ICR Components 2-4 (emissions inventory… | EPA OAQPS / SPPD | refinery x emission point x pollutant; crude… | one-time · posted 2014-2016 | 2010 | archived | P1 | PAGE | A/RA | AC |
 | `SRC:EPA-23` | RFS RIN generation, production and feedstock (EMTS public data) | EMTS | national by D-code x fuel type x producer… | monthly · ~1 month | 2010 | active | P1 | PAGE | A/RA | GZ FL |
-| `SRC:EPA-24` | RIN trades and prices; available RINs; RIN use… | EMTS | national weekly volume-weighted price by… | weekly prices; monthly… · ~1 month | 2010 | active | P0 | PAGE | A/RA | GZ CT |
+| `SRC:EPA-24` | RIN trades and prices; available RINs; RIN use… | EMTS | national weekly volume-weighted price by… | weekly prices; monthly… · ~1 month | 2010 | active | P0 | PAGE | A/RA | GZ CT PP |
```

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -1812,8 +1812,8 @@
 | ID | Dataset (form or series) | Publisher | Grain | Cadence · lag | From | Status | P | Ver | Rights | FORL |
 |---|---|---|---|---|---|---|---|---|---|---|
-| `SRC:ST-01` | Weekly Fuels Watch (refinery inputs, production, stocks) | CEC | Statewide aggregate of all CA refineries (no… | weekly · ~5 days (week ending… | 2005-01-07 | active-redefined | P0 | API | C/FR {at,tu} | HC FL PP |
-| `SRC:ST-02` | SB 1322 / SB X1-2 refiner cost disclosure data tables (gross… | CEC (Petroleum data… | Statewide volume-weighted; two anonymised… | monthly · <=45 days after month… | 2023-01 (net… | active | P0 | API | C/FR {at,tu} | HC CT PP |
+| `SRC:ST-01` | Weekly Fuels Watch (refinery inputs, production, stocks) | CEC | Statewide aggregate of all CA refineries (no… | weekly · ~5 days (week ending… | 2005-01-07 | active-redefined | P0 | API | C/FR {at,tu} | HC FL |
+| `SRC:ST-02` | SB 1322 / SB X1-2 refiner cost disclosure data tables (gross… | CEC (Petroleum data… | Statewide volume-weighted; two anonymised… | monthly · <=45 days after month… | 2023-01 (net… | active | P0 | API | C/FR {at,tu} | HC CT |
```

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -1828,15 +1828,15 @@
 | `SRC:ST-15` | Mandatory GHG Reporting (MRR) annual facility and entity… (17 CCR 95100 (MRR)) | CARB | Facility and supplier entity (ARB ID) | annual · ~10-11 months (2024 data… | 2008 | active | P1 | PAGE | C/FR {at,tu} | EM XW |
 | `SRC:ST-16` | Refinery Real-Time Community and Fenceline Monitoring… (Refinery air monitoring program) | CARB (with air districts) | Refinery fenceline path/point monitors and… | real-time (minutes) · near-real-time | c.2019-2020… | active | P1 | PAGE | C/IM {tu} | RL |
-| `SRC:ST-17` | Refinery Flare Monitoring data (Reg 12 Rule 11 monthly reports) (Reg 12-11) | BAAQMD | Flare (about 18 flares at 5 refineries) | monthly (daily values) · ~90-120 days (30-day… | 2019 online… | active | P1 | PAGE | C/FR {at,tu} | RL HC PP |
+| `SRC:ST-17` | Refinery Flare Monitoring data (Reg 12 Rule 11 monthly reports) (Reg 12-11) | BAAQMD | Flare (about 18 flares at 5 refineries) | monthly (daily values) · ~90-120 days (30-day… | 2019 online… | active | P1 | PAGE | C/FR {at,tu} | RL HC |
 | `SRC:ST-18` | Flare Causal Analysis Reports (Reg 12 Rule 12) (Reg 12-12) | BAAQMD | Reportable flaring event per refinery/flare | event · <=60 days after end of… | 2019 online | active | P1 | PAGE | C/FR {at,tu} | RL |
 | `SRC:ST-19` | Rule 12-15 refinery fenceline monitoring plans and public data… (Reg 12-15) | BAAQMD | Refinery fenceline open-path (UV-DOAS, FTIR… | real-time (minutes) · near-real-time | c.2013 (Richmond)… | active | P1 | PAGE | C/IM {tu} | RL |
 | `SRC:ST-20` | Emission inventory tools and facility toxics (plant-number… (Reg 12-15 refinery EI; AB 2588) | BAAQMD | Facility (plant/site number, e.g. B2758) | annual · 1-2 years | varies | active | P1 | SNIP·U | C/FR {at,tu} | AC EM |
-| `SRC:ST-21` | Rule 1118 Flare Event Notification System (FENS) public portal… (Rule 1118 (amended 2024-04-05)) | SCAQMD | Flare event at 7 refineries, 3 H2 plants, 1… | event, near-real-time · planned: >=24h before… | unknown (FENS… | active | P1 | API | C/FR {at,tu} | RL PP FL |
+| `SRC:ST-21` | Rule 1118 Flare Event Notification System (FENS) public portal… (Rule 1118 (amended 2024-04-05)) | SCAQMD | Flare event at 7 refineries, 3 H2 plants, 1… | event, near-real-time · planned: >=24h before… | unknown (FENS… | active | P1 | API | C/FR {at,tu} | RL FL |
 | `SRC:ST-22` | Rule 1118 quarterly flare emission reports and annual flare… | SCAQMD | Flare and facility | quarterly; annual · <=30 days after quarter… | 1998 (annual… | active | P1 | SNIP·U | C/FR {at,tu} | RL |
 | `SRC:ST-23` | Rule 1180 / 1180.1 refinery fenceline and community air… | SCAQMD | Refinery fenceline and community stations | real-time (minutes) · near-real-time; history… | c.2019-2020 | active | P1 | PAGE | C/FR {at,tu} | RL |
 | `SRC:ST-24` | FIND facility information and Annual Emission Reporting (AER)… (AER program) | SCAQMD | Facility; equipment/permit unit | annual emissions; weekly… · ~1 year for AER | FY2000-01 (AER) | active | P1 | SNIP·U | C/FR {at,tu} | AC EM |
-| `SRC:ST-25` | Air Emission Event Report Database (emissions events and… | TCEQ | Incident x process unit x FIN/EPN x… | event (continuous) · ~24h initial report… | 2003-01-31 | active | P0 | API | C/FR {at,tu} | RL HC FL PP |
+| `SRC:ST-25` | Air Emission Event Report Database (emissions events and… | TCEQ | Incident x process unit x FIN/EPN x… | event (continuous) · ~24h initial report… | 2003-01-31 | active | P0 | API | C/FR {at,tu} | RL HC FL |
```

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -1886,7 +1886,7 @@
 | `SRC:CA-23` | National Pollutant Release Inventory (NPRI) single-year… | Environment and Climate… | facility x substance (releases to… | annual · ~11 months (2025 data… | 1993 (program… | active | P0 | API | A/RA {at} | XW EM |
 | `SRC:CA-24` | Greenhouse Gas Reporting Program (GHGRP) facility GHG emissions | Environment and Climate… | facility-year (20,685 rows; 18 NAICS 324110… | annual · ~16 months (2024 posted… | 2004 | active | P0 | API | A/RA {at} | XW EM |
-| `SRC:CA-25` | Clean Fuel Regulations credit market reporting; CI… | Environment and Climate… | national aggregates (credits… | quarterly (credit market)… · ~1-2 quarters | 2023 (CFR complianc… | active | P1 | API | A/RA {at} | GZ CT |
+| `SRC:CA-25` | Clean Fuel Regulations credit market reporting; CI… | Environment and Climate… | national aggregates (credits… | quarterly (credit market)… · ~1-2 quarters | 2023 (CFR complianc… | active | P1 | API | A/RA {at} | GZ CT PP |
```

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -1901,8 +1901,8 @@
 | `SRC:CA-38` | Emissions Performance Standards (EPS) program aggregated… (O. Reg. 241/19 EPS) | Ontario Ministry of the… | aggregated facility compliance (sector level) | annual · ~19 months (2024 posted… | 2022 | active | P2 | API | A/RA {at} | GZ |
 | `SRC:CA-39` | Environmental Occurrences and Spills (Spills Action Centre)… | Ontario MECP | spill occurrence; approval (ECA number) | annual · ~7 months (2025 posted… | 2003 | active | P2 | API | A/RA {at} | RL |
-| `SRC:CA-40` | Registre des emissions de gaz a effet de serre (mandatory… (RDOCECA registry) | MELCCFP (Quebec… | establishment-year (Valero Jean-Gaulin… | annual · ~11 months (2025 data… | 2012 (file)… | active | P1 | API | B-at/RA {at} | XW EM |
-| `SRC:CA-41` | SPEDE (Quebec cap-and-trade, WCI) auction results and statistics (SPEDE auctions) | MELCCFP | auction (current and advance vintages) | quarterly · days | 2014 (joint… | active | P1 | API | B-at/RA {at} | GZ CT |
+| `SRC:CA-40` | Registre des emissions de gaz a effet de serre (mandatory… (RDOCECA registry) | MELCCFP (Quebec… | establishment-year (Valero Jean-Gaulin… | annual · ~11 months (2025 data… | 2012 (file)… | active | P1 | API | B-at/RA {at} | XW EM PP |
+| `SRC:CA-41` | SPEDE (Quebec cap-and-trade, WCI) auction results and statistics (SPEDE auctions) | MELCCFP | auction (current and advance vintages) | quarterly · days | 2014 (joint… | active | P1 | API | B-at/RA {at} | GZ CT PP |
```

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -1955,7 +1955,7 @@
 | `SRC:GEO-07` | VIIRS Nightfire (VNF) nightly detections (VNF V4.0) | Earth Observation Group… | hot-source detection (~750 m M-band pixel… | nightly · ~next day (memory) | 2012 (V2.1 archive) | active | P0 | PAGE | C/FR {at,k} | GS RL FL |
 | `SRC:GEO-08` | Annual Global Gas Flaring site catalog (MYC25Q4) + Global Gas… | EOG Payne Institute… | flare site-year | annual · ~6 months | 2012-03 | active | P1 | PAGE | C/IM {nc} | GS |
-| `SRC:GEO-09` | FIRMS active fire / thermal anomalies (VIIRS 375 m; MODIS 1 km) (VNP14IMG/VJ114IMG; MCD14) | NASA LANCE FIRMS | hotspot pixel | multiple passes/day · NRT <=3 h; RT <=30 min… | 2000 (MODIS); 2012… | active | P0 | PAGE | A/RA {at,k} | GS RL FL |
+| `SRC:GEO-09` | FIRMS active fire / thermal anomalies (VIIRS 375 m; MODIS 1 km) (VNP14IMG/VJ114IMG; MCD14) | NASA LANCE FIRMS | hotspot pixel | multiple passes/day · NRT <=3 h; RT <=30 min… | 2000 (MODIS); 2012… | active | P0 | PAGE | A/RA {at,k} | GS RL FL PP |
```

---

### `R2-agy_1-16`
- **Target:** `planning/plan_parts/10_partVII_appI.md` §49.4 (L625–656), §49.7 (L719), §49.8 (L807–810), §49.10 (L887) — anchors: `pub struct Vintage`, `2011 Petroleum Refinery ICR Components 1–4`, `3b (static, frozen or off-cycle families)`
- **Category:** `feature`
- **Severity:** `high`
- **Rationale:**
  Three concrete operational gaps in `forl-ingest` and `G-M0-FIDELITY` leave public data refresh cadence and static-file parsing under-specified:
  1. **No refresh-cadence watchdog (`SourceHealth::Delayed`):** `SourceCatalogRow` records cadence and publication lag, and §49.6 L700 notes holiday shifts (WPSR Wed → Thu), yet §49.4 defines **no scheduled polling / missed-release detector**. When an agency silently stops updating (as EPA GHGRP did on RY2024 or EIA-830 did in 2024-05), `forl-ingest` needs a holiday-aware `IngestSchedule` (`registries/calendars.toml` for US/Canada federal holidays) that distinguishes transient HTTP 5xx, holiday shifts, `Delayed{expected_at, since}`, and `Gone`, automatically emitting `KnowledgeState::Stale` on overdue series and raising a `sitrep` delta. **Proving gate (`G-DATA-CADENCE-01`, new, M0):** a seeded US-holiday WPSR shift fixture must NOT false-alarm `Delayed`, while a missed release past `grace_window` must transition `SourceHealth` to `Delayed` and tag downstream series `Stale`.
  2. **Escape hatch in `G-M0-FIDELITY` stratum 3b (§49.8 L809–810):** Saying *"A family with no usable holdout is listed, scored on fixtures only and flagged [U]"* allows static M0-core families to skip blind testing even though **every single static M0-core family has a deterministic natural holdout**: `EPA-21/22` (ICR 2011) → 20% of refineries by sealed FRS/site-ID hash; `EPA-17` (NEI 2023) → 20% of states (or PADD 4+5); `EPA-11..13` (GHGRP) → RY2022–2023 (author on RY2010–2021) or 20% of facilities; `ASY-12..15` → 20% of assay records by sealed sample-ID hash. Pinning these partitions eliminates the loophole.
  3. **WK0 `.accdb` binary parsing hazard (`SRC:EPA-21`, L719):** Component 1 of the 2011 Refinery ICR is a 59.5 MB Microsoft Access `.accdb` (Jet/ACE binary) file. Pure-Rust `.accdb` readers are scarce/unvetted (§60.5), and linking C `mdbtools` into the core workspace violates dependency hygiene. Specify an explicit WK0 deterministic offline extraction step (`mdb-export` → canonical UTF-8 CSV + independent reader check, hashing BOTH the raw `.accdb` and every extracted CSV into `registries/archive_snapshots.toml`) so M0 `forl-ingest` parses verified CSVs in pure Rust with zero C Access driver.

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -625,6 +625,9 @@
 pub struct Vintage { vintage_id: VintageId, source_id: SourceId, release_label: String,
     available_at: SimTimeNs, availability_basis: AvailabilityBasis, // PublisherTimestamp | ReleaseCalendar
                                                                    // | FirstFetch | Reconstructed{lag_upper}
     receipts: Vec<Digest32>, parser: ParserId /* name@semver + commit */, supersedes: Option<VintageId> }
+pub struct IngestSchedule { source_id: SourceId, cadence: CadenceSpec, calendar: CalendarId /* US/CA holidays in registries/calendars.toml */,
+    grace_window: SimDurationNs, health: SourceHealth /* Active | Delayed{expected_utc} | Suspended | Gone */ }
+// G-DATA-CADENCE-01 (new, M0): holiday-shifted WPSR fixture does not false-alarm; missed release past grace_window sets Delayed + Stale.
```

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -716,7 +716,7 @@
 | 3 | 8 | CEC Fuels Watch historical workbook retaining the north/south split | `ST-01` | split removed under PRC 25364; the workbook link resolves to the current file | — |
 | 4 | 2 | GHGRP Subparts Y, C, P, MM 2010–2023 plus the EIP FOIA RY2024 package | `EPA-11`..`-14` | reconsideration proposal not final; no RY2024 from EPA | — |
 | 5 | 5 | HIFLD Aug-2025 DataLumos archive plus EIA Atlas mirrors | `GEO-02`, `EIA-25` | HIFLD shut 2025-08-26; Atlas layers withdrawn; copies are third-party | — |
-| 6 | 1 | 2011 Petroleum Refinery ICR Components 1–4 `.accdb` | `EPA-21`, `-22` | the last public unit-level engineering snapshot (RR5 §10 limit 2) | Component 1: 59.5 MB |
+| 6 | 1 | 2011 Petroleum Refinery ICR Components 1–4 `.accdb` + deterministic WK0 CSV extraction (both raw `.accdb` and UTF-8 CSVs hashed in `archive_snapshots.toml`, dual-reader checked, so pure-Rust `forl-ingest` links no C Jet/mdb driver) | `EPA-21`, `-22` | the last public unit-level engineering snapshot (RR5 §10 limit 2) | Component 1: 59.5 MB |
```

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -806,8 +806,10 @@
      EIA-820 edition if one falls in M0;
    - **3b (static, frozen or off-cycle families):** a **pre-sealed blind holdout**, either a withheld historical
      vintage (for example a prior EIA-820 edition or GHGRP year) or a withheld state or sample partition, sealed by
-     digest before parser authoring starts and never read by *P*'s author. A family with no usable holdout is listed,
-     scored on fixtures only and flagged in the M0 report **[U]** until the partitions are drawn.
+     digest before parser authoring starts and never read by *P*'s author. Every static M0-core family uses a pinned
+     partition: `EPA-21/22` (20% of refineries by sealed FRS/site hash), `EPA-17` (20% of states), `EPA-11..13`
+     (RY2022–2023 held out from RY2010–2021 authoring), and `ASY-12..15` (20% of sample IDs); no M0-core family may
+     waive stratum 3b as "no usable holdout".
```

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -884,7 +884,7 @@
 | Phase | Fenceline ships | Gate |
 |---|---|---|
 | WK0 | `forl-src` catalogue import (242 rows, D10-v2 rights); `xtask archive`; ten corpora; terms snapshots; forecast-ledger skeleton (§52.4); key store | G-DATA-SNAP-00 |
-| M0 | `forl-ingest` M0-core parsers with strict IDs and vintages; `forl-crosswalk` (§50); `forl-public` site table and series; licence firewall; M0-FORECAST registrations | G-M0-CROSSWALK, G-M0-FIDELITY, G-M0-INTEGRITY, G-DATA-RIGHTS-01, G-DATA-GUARD-01, G-M0-FORECAST |
+| M0 | `forl-ingest` M0-core parsers with strict IDs, vintages and holiday-aware cadence watchdog; `forl-crosswalk` (§50); `forl-public` site table and series; licence firewall; M0-FORECAST registrations | G-M0-CROSSWALK, G-M0-FIDELITY, G-M0-INTEGRITY, G-DATA-CADENCE-01, G-DATA-RIGHTS-01, G-DATA-GUARD-01, G-M0-FORECAST |
```

---

### `R2-agy_1-17`
- **Target:** `planning/plan_parts/10_partVII_appI.md` §52.2 (L1351–1354, L1365–1367) and §52.5 (L1538, L1543–1546) — anchors: `the response Δh_i`, `| GRD-PUB-03 |`, `G-DATA-GUARD-01`
- **Category:** `correctness`
- **Severity:** `high`
- **Rationale:**
  Two methodological flaws in Part VII's high-stakes gates can produce either a false kill (`KILL-CVC`) or a missed disclosure leak (`GRD-PUB-03`):
  1. **Ceiling-saturation confounding in `G-M1-REVEALED-SLATE` (§52.2 L1351–1354):** The test ranks refineries by `P*_i` and correlates against `Δh_i`, the change in site *i*'s heavy share of *imported* crude. However, deep-conversion PADD 2 / Gulf Coast cokers that **already import 95–100% heavy crude pre-shock** (e.g., Canadian WCS/AWB) sit at the very top of `rank(P*_i)` yet mathematically MUST have `Δh_i ≈ 0` because an import share cannot exceed 100%! Including ceiling-saturated sites in `ρ(CVC, Δh)` pulls the highest-`P*` sites to zero response, artificially attenuating Spearman lift and risking a false `KILL-CVC`!
     - **Fix:** Pre-register a **headroom-eligibility filter** (`h_pre < 0.85` for upward heavy-supply shocks like HC-13; `h_pre > 0.15` for downward cut shocks like HC-24) and evaluate headroom-normalized response `Δh_i / (1 − h_pre)` (or `Δh_i / h_pre` on cuts) as the primary pre-registered estimand, reporting unfiltered `Δh_i` as a secondary sensitivity column.
  2. **Unspecified multi-way complementary-suppression algorithm in `GRD-PUB-03` (§52.5 L1538):** `GRD-PUB-03` requires proving that no `< 3`-site cell can be derived by differencing across *"the whole release plus prior releases of the same series"*, yet gives no algorithm. Naive pairwise subtraction misses 3+ cell linear combinations (`US − PADD1 − PADD2 − PADD3 − PADD4 = PADD5` or overlapping state/PADD/subdistrict sums).
     - **Fix:** Specify the exact deterministic **table-graph linear disclosure audit** over the binary site-by-aggregate incidence matrix `A` (all candidate + previously published + relayed aggregates for that period and series): a subset `S` with `1 ≤ |S| < 3` is disclosed iff its indicator vector `e_S` lies in `rowspace(A)` (exact rational rank check via `forl-opt`) OR `max(e_S^T x) − min(e_S^T x)` subject to `A x = b, x ≥ 0` collapses below the declared protection interval! Extend `G-DATA-GUARD-01` to include ≥ 3-way multi-cell differencing fixtures (not only 2-cell pairs).

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -1349,10 +1349,12 @@
    - which baseline inputs are verified (step 2), with their digests;
    - the site set (sites with imports in at least *k* months of the window);
    - the heavy threshold (an API cut-off fixed in the registration; **DESIGN**, not an EIA definition);
-   - the response `Δh_i`, the change in site *i*'s heavy share of imported crude over the window;
+   - the headroom-eligible site filter (`h_pre < 0.85` for upward heavy-supply windows such as HC-13; `h_pre > 0.15` for
+     cut windows such as HC-24) so ceiling-saturated 100%-heavy importers with high `P*` and mathematically zero `Δh_i`
+     cannot confound the rank test; and the response `Δh_i` (with headroom-normalized `Δh_i / (1 − h_pre)` or
+     `Δh_i / h_pre` pre-registered as primary and unfiltered `Δh_i` reported as a sensitivity column);
    - the CVC predictor `rank(P*_i)` for the relevant heavy grade.
```

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -1535,12 +1535,15 @@
 | GRD-PUB-01 | No `InferredFromAggregates` or `ArchetypeSimulated` value about a named real site's current or recent operations (runs, utilization, outages, turnarounds, slates, margins) in any public artifact |
 | GRD-PUB-02 | Observed regulator and satellite records may be relayed as recorded, with source, timestamps, `EventObservationClass` and evidence class. Announcements are relayed as `Assertion`. FORL adds no characterisation beyond the record ("TCEQ incident N reports …", never "unit X is down") |
-| GRD-PUB-03 | FORL-computed aggregates are published only for cells with at least 3 sites, **and** no published cell, together with any other FORL-published or relayed aggregate over the same period and series, may let a cell of fewer than 3 sites be derived by differencing (complementary suppression, checked over the whole release plus prior releases of the same series). Relayed agency aggregates pass unchanged. This mirrors StatCan's suppression of one- and two-refiner provinces (E108; StatCan's exact secondary-suppression method is **[U]**); thresholds are DESIGN defaults (OPEN-DATA-05) |
+| GRD-PUB-03 | FORL-computed aggregates are published only for cells with at least 3 sites, **and** no published cell, together with any other FORL-published or relayed aggregate over the same period and series, may let a cell of fewer than 3 sites be derived by linear differencing. **Audit algorithm (DESIGN):** form the binary site-by-aggregate incidence matrix `A` across the candidate release, prior releases of the same series, and relayed aggregates; refuse (513) any candidate cell whose addition places a `< 3`-site subset indicator `e_S` in `rowspace(A)` (exact rational rank check) or shrinks `max(e_S^T x) − min(e_S^T x)` under `A x = b, x ≥ 0` below the declared protection margin (via `forl-opt`). Relayed agency aggregates pass unchanged. Mirrors StatCan's suppression of one- and two-refiner provinces (E108; StatCan's exact secondary-suppression method is **[U]**); thresholds are DESIGN defaults (OPEN-DATA-05) |
 | GRD-PUB-04 | No leaderboard entry, gym opponent or strategy is named for or tuned to a real participant (C081; C093) |
 | GRD-PUB-05 | No tenant or wall data: `RightsLabel.tenants = ∅` and `walls = ∅` (INV-DATA-08) |
 | GRD-PUB-06 | Every public number carries its source, vintage, evidence class and uncertainty. FORL publishes nothing about market conditions that it cannot source |
 
 **G-DATA-GUARD-01 (new, M0).** A seeded corpus of at least 50 candidate public artifacts, half of them violating a
-rule (including ≥ 5 differencing pairs for GRD-PUB-03), is run through the guard. Every violation must be refused
+rule (including ≥ 5 pairwise and ≥ 3 multi-way linear-combination differencing sets, e.g. `US − Σ_{1..4} PADD_k`, for
+GRD-PUB-03), is run through the guard. Every violation must be refused
 (513), there must be no false refusal of pure-relay artifacts, and ≥ 95% of the compliant FORL-computed artifacts must
 pass, so a guard that refuses everything fails. Exceptions pass only through a counsel-approved policy object (C091).
```

---

## Medium Proposals

### `R2-agy_1-18`
- **Target:** `planning/plan_parts/09_partVI.md` §41.5 (L154) and §42.9 (L515–520) — anchors: `crn_pair`, `### 42.9 Gates, bets and failure modes`
- **Category:** `feature`
- **Severity:** `medium`
- **Rationale:**
  Shakedown provides scalar season scores (`ScoreRow`) and post-season `blame_gap`, and `simulate` includes `crn_pair` — yet an engineer or meta-agent iterating on prompts, tool scaffolds, or `PolicyIr` rules on the **dev lane** has no verb to diff two candidate runs on the same CRN season and pinpoint **where their trajectories first diverged**, which `AgentMove` / `DecisionCard` differed, what `ConstraintPassport` delta resulted, and how the cumulative telescoped Δ split across periods!
  Adding `crn_pair --diff <run_a> <run_b>` (reusing the existing `crn_pair` slot in `simulate`, strictly **dev/discovery lanes only** — refusing `FORL-REF-314` on any confirmation-lane `BatteryId` so it can never leak confirmation seeds!) turns Shakedown from a black-box benchmark into a high-velocity agent-improvement loop for earning higher long-run refining value.
  **Proving gate (`G-SG-08`, new, M1):** on a seeded two-scaffold dev contrast engineered to diverge at wake `k`, `crn_pair --diff` identifies exact wake `k`, lists the diverging `AgentMove` and top value-swing `DecisionCard`s, sums `period_delta_curve` bitwise to `Score_A − Score_B`, and refuses `314` on a confirmation-lane run ID.

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -515,6 +515,7 @@
 | ID | Statement | Phase |
 |---|---|---|
 | G-SG-06 (new) | `blame_gap` five-way validation: on seeded worlds with one injected cause per period (a stale tank-limit passport; an unshared SRU derate), the injected cause is the largest share in at least a pre-declared fraction of periods, and an honest no-injection control shows no dominant coordination cause (two-directional liveness) | M1 fixtures; M2 ablation |
+| G-SG-08 (new) | **Dev-lane trajectory diff (`crn_pair --diff`):** on a seeded two-scaffold dev contrast differing at wake `k`, returns exact `first_diverging_wake == k`, differing `AgentMove`s, passport deltas and a `period_delta_curve` summing bitwise to `Score_A − Score_B`; refuses `FORL-REF-314` on any confirmation-lane `BatteryId` | M1 |
 | BET-13 | H-000 is measurable. Falsifier: misattribution above a declared rate, or integrated and siloed casts do not differ on top-tier pools (IW-26 org-design ablation) | M1 (fixtures), M2 (ablation) |
 | INV-SG-6 | Wake-delta completeness (§42.8) | M1 |
```

---

### `R2-agy_1-19`
- **Target:** `planning/plan_parts/10_partVII_appI.md` §52.5 (L1529–1532) and §52.6 (L1558, L1561) — anchors: `pub struct PublicationGuard`, `Unit-event monitor`, `DR alerts`
- **Category:** `feature`
- **Severity:** `medium`
- **Rationale:**
  §52.6 promises both a **Unit-event monitor** (`SRC:FED-26` NRC + `SRC:GEO-09` FIRMS at M0, plus TCEQ/SCAQMD/BAAQMD post-OPEN-DATA-02) and **"Turnaround/outage corroboration"** relaying observed records only — yet defines no data model or deterministic spatial-temporal linking rule for clustering multi-source observations (e.g., matching a 375 m VIIRS hotspot pixel to an NRC release report within a site's polygon buffer and 6-hour window) without drifting into prohibited outage characterisation (`GRD-PUB-02`).
  Defining `ObservedEventCluster` explicitly in `forl-public` (pure deterministic spatial-temporal grouping of `ObservedRegulatorOrSatellite` records inside each site's crosswalk buffer, carrying `source_count`, exact distance/time spans, and **type-enforced `characterisation: None`**) makes the M0 Unit-event monitor directly implementable and legally safe.
  **Proving gate:** Add a 10-case corroboration & anti-characterisation arm to `G-DATA-GUARD-01` (M0) proving deterministic clustering across NRC + FIRMS fixtures and `513` refusal if any inferred unit-status label enters a public cluster.

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -1529,6 +1529,10 @@
 ```rust
 pub struct PublicationGuard { rules: [GuardRule; 6], policy: Option<CounselPolicyRef> /* C091 (iii) */ }
 pub enum GuardVerdict { Pass { notices: Vec<NoticeId> }, Refuse { rule: GuardRuleId, item: ArtifactPath } }
+// forl-public (M0): deterministic multi-source spatial-temporal grouping for the Unit-event monitor (GRD-PUB-02 compliant).
+pub struct ObservedEventCluster { pub site: SiteUid, pub window: (SimTimeNs, SimTimeNs),
+    pub records: Vec<PublicObservationRef> /* ObservedRegulatorOrSatellite only */, pub max_offset_m: f64,
+    pub source_count: u8, pub no_characterisation: NoCharacterisationMarker /* zero-sized; forbids inferred status */ }
 ```
```

---

### `R2-agy_1-20`
- **Target:** `planning/plan_parts/08_partV.md` §35.4 (L399–403, L416) and `planning/plan_parts/09_partVI.md` §42.8 (L489–491, L509–511) — anchors: `pub struct StandingOrder`, `Wake deltas (IW-13)`, `INV-SG-6`
- **Category:** `clarity`
- **Severity:** `medium`
- **Rationale:**
  Standing orders are mandatory for `BET-10` (≤ 15% token ratio), and `08_partV.md` §35.4 requires every order to have an expiry (`711` if absent) and fallback (`SafeFallbackRef`). Two lifecycle ergonomics are missing for agents operating across multi-week wakes:
  1. **No explicit `Replace` / `Revoke` operation:** `AgentMove::Order(StandingOrder)` can install a new order, but cannot cleanly revoke or atomically replace an active `StandingOrderId` whose rules turned out to misbehave before expiry.
  2. **No pre-expiry or fallback-fired wake delta:** If a standing order expires at Class 1 (`06_partIII_d.md` §25.4) or triggers `SafeFallbackRef` because an input channel turned `Pending`/`Stale`, and the seat's next scheduled wake is days away, the plant silently runs on safe fallback unless `sitrep` / wake deltas emit `order_expiring` (at `expires − lead_time`), `order_expired`, and `order_fallback_fired`! Adding these to `INV-SG-6` guarantees agents never suffer silent order drift.

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ -399,7 +399,9 @@
 pub struct StandingOrder { id: StandingOrderId, seat: SeatId, scope: OrderScope, rule: PolicyIr,
                            limits: EnvelopeRef, escalate_when: Vec<WakeTrigger>,
                            critical: Vec<CriticalTriggerRef>,   // mandatory, from the registry for this scope
-                           expires: SimTimeNs, fallback: SafeFallbackRef, cost_bound: IrCost }
+                           expires: SimTimeNs, renew_lead_ns: SimDurationNs, fallback: SafeFallbackRef, cost_bound: IrCost }
+pub enum StandingOrderOp { Install(StandingOrder), Replace { supersedes: StandingOrderId, next: StandingOrder },
+                           Revoke { id: StandingOrderId, reason: String } }   // payload of AgentMove::Order
```

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -507,5 +507,6 @@
 
 **INV-SG-6 (new).** Wake-delta completeness: perturbing any observation or passport that an open card or standing
-order cites must make that card or order appear in the next wake delta. A property test plants perturbations across
-the dependency index; a miss is a failure, because a missed dependency produces false calm (IW-13 risk).
+order cites — or any standing order crossing `expires − renew_lead_ns`, expiring in Class 1, or firing its
+`SafeFallbackRef` — must appear in the next wake delta (`order_expiring` / `order_expired` / `order_fallback_fired`).
+A property test plants perturbations across the dependency index; a miss is a failure, because a missed dependency produces false calm (IW-13 risk).
```

---

### `R2-agy_1-21`
- **Target:** `planning/plan_parts/09_partVI.md` §44.6 (L861–866) and `planning/plan_parts/01_part0_partI.md` §5.4 (L622–627) — anchors: `| OPEN-OWN-01 | M0–M1 |`, `| OPEN-OWN-01 option | What a real company gets |`
- **Category:** `dedupe`
- **Severity:** `medium`
- **Rationale:**
  The four-option `OPEN-OWN-01` matrix ((a) default / (b) / (c) / (d)) is restated in full tables in **four** separate places: `01_part0_partI.md` §5.4 (L622–627), `09_partVI.md` §44.6 (L861–866), `09_partVI.md` §46.4 (L1210–1220), AND `13_partX.md` §69.3. Every change to a class list or phase forces 4-way manual synchronization.
  **Single home:** `09_partVI.md` §46.4 owns the complete operational matrix (warrantd, adapters, classes, gates, bets, counsel, P lane) and `13_partX.md` §69.3 owns the owner decision packet. Replace the redundant per-option table in `09_partVI.md` §44.6 with a 2-line pointer to §46.4, and trim `01_part0_partI.md` §5.4's table to a concise 3-line summary citing §46.4 and §69.3.

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -858,14 +858,9 @@
 in every option; DC-SIS and DC-REG have no real-lane agent path in any option; Canadian sites stay at A2 + P until
 OPEN-OWN-21 is ruled.
 
-| OPEN-OWN-01 | M0–M1 | M2 / M2′–M4 | M5+ |
-|---|---|---|---|
-| (a) default | ≤ A2, cards prepared, no dispatch | A2 + P (`null` dispatch; G-WAR-05 evaluated in shadow, no grant signed) | A2 + P |
-| (b) | as (a) | + E (A3/A4) for DC-FCST and DC-DQ ledger flags after G-WAR-05 | as M2 |
-| (c) | as (a) | as (b) | + DC-LAB, DC-SCHED, DC-WO after BET-14b grants on the pilot write lane; then DC-NOM, DC-HEDGE, DC-RIN-TRADE, DC-SPOT at ≤ A3 with veto-before-binding (repair (b)) and a pinned principal |
-| (d) | as (a) | A2 + P (P as the site's own MOC act, §46.4) | A2 + P |
+The full per-option matrix (`(a)` default G + P + A2 through `(d)`) lives in **§46.4** (single operational home) and
+Part X **§69.3** (owner decision packet); §46.5 gives the per-phase schedule.
```

```diff
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ -620,12 +620,9 @@
 Defaults apply until a ruling is recorded as an ADR (§69 has the full packet). OPEN-OWN-01 decides how far real-world
 lanes go; every option keeps the gym at full autonomy and keeps NONGOAL-01 and NONGOAL-03.
 
-| OPEN-OWN-01 option | What a real company gets | What it adds to the plan | Deciding evidence |
-|---|---|---|---|
-| **(a) default** | Gym G, ratified policies on P, every agent effect at A2 (named human approves) or lower where the class ceiling is lower | `forl-warrantd` dormant; `null` dispatch only; G-WAR-05 kept as a conditional gate | — |
-| (b) | (a) plus envelopes (CH-ENV) for SEV1 information classes in FORL's own ledger after G-WAR-05 | BET-14a becomes a milestone | Approver OC curve; ≥ 6 months of passing A2 shadow |
-| (c) | (b) plus REV1 commercial classes (DC-SPOT, DC-HEDGE, DC-RIN-TRADE) at A3 with a veto window, via a post-M2 pilot write lane at M5+ | BET-14b; dispatch adapters by ruling; OPEN-OWN-11 repair (b); OPEN-OWN-13 liability | Counsel on Band C (C088–C090 PART); proof that the veto window closes before binding |
-| (d) | No real-world delegation milestones; real-company lanes stop at A2 and P | Removes G-WAR-05 from the roadmap | — |
+**OPEN-OWN-01 summary (single operational home: §46.4; owner decision packet: §69.3):** **(a) default** ships Gym G +
+ratified policies P + A2 prepared effects (`forl-warrantd` dormant, `null` dispatch); **(b)** adds E-lane delegation
+for SEV1 FORL-ledger classes after G-WAR-05; **(c)** adds M5+ external-write and REV1 commercial A3 classes via a pilot
+write lane; **(d)** retires real-world delegation milestones permanently.
```

---

### `R2-agy_1-22`
- **Target:** `planning/plan_parts/09_partVI.md` §44.3 (L761–770), §44.9 (L950–959) and `planning/plan_parts/12_partIX.md` §63.3 (L1266–1275) — anchors: `pub struct DelegationGrant`, `### 44.9 Zones, keys and the dormant checker`, `pub struct HumanAuthorityToken`
- **Category:** `dedupe`
- **Severity:** `medium`
- **Rationale:**
  `09_partVI.md` (§44.3 + §44.9) and `12_partIX.md` (§63.3) duplicate both the Warrant Rust type definitions AND the Zone/Conduit table — **and the duplicated Rust types actively contradict each other!**
  - §44.3 L766 refers to `SignedToken` (fields undefined), whereas §63.3 L1267 defines `HumanAuthorityToken { id, human, site, class, effect, nonce, expires_utc, key, sig }`.
  - §44.3 L761 defines `DelegationGrant { class, level, principal, envelope: Envelope, veto_window, expires, signer, sod_witness, sig }`, whereas §63.3 L1270 defines `DelegationGrant { id, principal, class, ceiling, envelope: EnvelopeRef, doa, key, sig }` (missing `sod_witness`, `expires`, and `veto_window`!).
  - §44.9 L952–958 and §63.3 L1258–1264 repeat the identical five zones (`Z-OT..Z-SIGNER`) and five conduits (`CD1..CD5`).
  **Single homes:** Make `09_partVI.md` §44.3 the single canonical home for ALL `forl-warrant` Rust types (unifying `HumanAuthorityToken`, `DelegationGrant`, `Ratification`, and `GymApproval` with complete fields), and make `12_partIX.md` §63.3 the single home for the Zone/Conduit topology and cryptographic custody rules.

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -761,15 +761,20 @@
-pub struct DelegationGrant { pub class: DecisionClassId, pub level: AutonomyLevel, pub principal: AgentPrincipal,
-    pub envelope: Envelope, pub veto_window: Option<Duration>, pub expires: UtcInstant /* ≤ 90 d TARGET */,
-    pub signer: HumanRoleId, pub sod_witness: HumanRoleId, pub sig: Signature /* Z-SIGNER */ }
-pub struct EffectIntent { pub card: CardId, pub class: DecisionClassId, pub payload_digest: Digest32,
+pub struct HumanAuthorityToken { pub id: TokenId, pub human: HumanRoleId, pub site: SiteUid, pub class: DecisionClassId,
+    pub effect: Digest32 /* frozen EffectIntent digest */, pub nonce: [u8; 32], pub expires_utc: UtcInstant /* ≤ 15 min */,
+    pub session_cert: CertId, pub key: PublicKeyRef, pub sig: Signature }
+pub struct DelegationGrant { pub id: GrantId, pub class: DecisionClassId, pub level: AutonomyLevel, pub principal: AgentPrincipal,
+    pub envelope: Envelope, pub doa: DoaRef, pub veto_window: Option<Duration>, pub expires: UtcInstant /* ≤ 90 d TARGET */,
+    pub signer: HumanRoleId, pub sod_witness: HumanRoleId, pub key: PublicKeyRef, pub sig: Signature /* Z-SIGNER */ }
+pub struct Ratification { pub id: RatificationId, pub artifact: PolicyArtifactId, pub body_digest: Digest32,
+    pub key: PublicKeyRef, pub sig: Signature }
+pub struct GymApproval { pub season: SeasonId, pub seat: SeatId, pub card: CardId } // no From/Into to AuthorityProof (compile_fail)
+pub struct EffectIntent { pub card: CardId, pub class: DecisionClassId, pub payload_digest: Digest32,
     pub target: AdapterId, pub prepared_by: AgentPrincipal, pub witness: WitnessRef, pub universe: AuthorityUniverse }
-pub enum AuthorityProof { HumanToken(SignedToken), Granted { grant: GrantRef, receipt: CheckReceipt },
-    Ratified { policy: PolicyVersionRef, ratification: SignedRatification } }
+pub enum AuthorityProof { HumanToken(HumanAuthorityToken), Granted { grant: GrantRef, receipt: CheckReceipt },
+    Ratified { policy: PolicyVersionRef, ratification: Ratification } }
 pub struct EffectDispatch { pub intent: Digest32, pub proof: AuthorityProof, pub adapter: AdapterId,
     pub outcome: DispatchOutcome /* Ack | Nack | Indeterminate */, pub at: UtcInstant }
-pub enum AuthorityRoot<'a> { HumanToken(&'a SignedToken) /* A2 */, Grant(&'a DelegationGrant) /* A3/A4 */ }
+pub enum AuthorityRoot<'a> { HumanToken(&'a HumanAuthorityToken) /* A2 */, Grant(&'a DelegationGrant) /* A3/A4 */ }
```

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -950,15 +950,8 @@
 ### 44.9 Zones, keys and the dormant checker
 
-| Zone | Holds | Reaches |
-|---|---|---|
-| Z-OT | ISA-95 L0–L2: DCS, SIS, APC hosts | nothing in FORL; inbound only by CD5 (human-carried file) |
-| Z-DMZ | historian replica, relay or diode (L3.5) | CD1 to Z-FORL |
-| Z-FORL | daemon, CLI, MCP island, TUI, gym | CD2 to Z-WARRANT (`EffectIntent` only) |
-| Z-WARRANT | `forl-warrantd`: no model, no network beyond CD2 and CD3 (INV-WAR-4) | CD3 to L4 business systems (ETRM, LIMS, CMMS, carrier portal) |
-| Z-SIGNER | `forl-signer`, air-gapped by default; private keys | CD4 to Z-WARRANT (signed tokens, grants, ratifications) |
-
+Zones (`Z-OT`, `Z-DMZ`, `Z-FORL`, `Z-WARRANT`, `Z-SIGNER`) and conduits (`CD1`–`CD5`) have their single home in Part IX **§63.3**.
 Under OPEN-OWN-01 (a), Z-WARRANT holds no running process: `forl-warrantd` is built and tested at M2 but not
```

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ -1266,16 +1266,7 @@
-```rust
-pub struct HumanAuthorityToken { id: TokenId, human: HumanId, site: SiteUid, class: DecisionClassId,
-    effect: EffectId /* bound to the effect digest */, nonce: [u8; 32], expires_utc: UtcNs /* ≤ 15 min at A2 */,
-    key: PublicKeyRef, sig: Signature }
-pub struct DelegationGrant { id: GrantId, principal: AgentPrincipal, class: DecisionClassId, ceiling: AutonomyLevel,
-    envelope: EnvelopeRef, doa: DoaRef, key: PublicKeyRef, sig: Signature }
-pub struct Ratification { id: RatificationId, artifact: PolicyArtifactId, body_digest: Digest32,
-                          key: PublicKeyRef, sig: Signature }
-pub struct GymApproval { season: SeasonId, seat: SeatId, card: CardId }   // no From/Into to AuthorityProof (compile_fail)
-```
+`HumanAuthorityToken`, `DelegationGrant`, `Ratification`, `ApproverSessionCert` and `GymApproval` have their single
+canonical definitions in `forl-warrant` (**§44.3**); this section owns only their zone/conduit transport and custody rules.
```

---

### `R2-agy_1-23`
- **Target:** `planning/plan_parts/08_partV.md` §34.3 (L88–95) and `planning/plan_parts/09_partVI.md` §41.5 (L176–183) — anchors: `Epoch. The interval between two wakes`, `Same-tick conflicts between seats`
- **Category:** `dedupe`
- **Severity:** `medium`
- **Rationale:**
  The identical 8-line rule for Class-9 same-tick `(Role, SeatId, MoveId)` ordering, `registries/priority.toml` (safety roles first), `FORL-REF-702 same_tick_conflict`, and `StudyDecl` digest is copy-pasted verbatim across `06_partIII_d.md` §25.4 (L472, L491–493), `08_partV.md` §34.3 (L88–95), and `09_partVI.md` §41.5 (L176–183).
  **Single home:** `06_partIII_d.md` §25.4 (the canonical discrete-event clock and priority-class table). Replace the verbatim blocks in Parts V and VI with crisp 2-line pointers to §25.4.

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ -88,14 +88,9 @@
-- **Epoch.** The interval between two wakes of any seat. Wakes at `SimTimeNs` t run in Class 8 in canonical
-  `(Role, SeatId)` order against the same Class 0–7 state, and returned `AgentMove`s apply sequentially in Class 9
-  `ApplyMove` (§25.4) in canonical `(Role, SeatId, MoveId)` order, taking effect for the step starting at t. When two
-  seats' moves claim the same tank, unit or budget in one tick, the first claim in canonical role order wins; the role
-  order is the registered table `registries/priority.toml`, safety roles first (Hse, then Reliability, …). The losing
-  move is refused with `FORL-REF-702` subcase `same_tick_conflict`, whose payload names the winning `MoveId`. The
-  order is a declared gym parameter (its digest is in the `StudyDecl`), so a study can test how sensitive outcomes
-  are to it (lead ruling on OPEN-CLK-01, R1; Part VI §41.5 states the same rule). Standing orders run inside epochs.
+- **Epoch.** The interval between two wakes of any seat. Same-tick Class-8 wake collection and Class-9 `ApplyMove`
+  conflict resolution (`registries/priority.toml`, `FORL-REF-702 same_tick_conflict`, `StudyDecl` digest) follow the
+  single canonical rule in **§25.4**. Standing orders run inside epochs.
```

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -176,15 +176,8 @@
-**Same-tick conflicts between seats (DESIGN; lead ruling on OPEN-CLK-01, R1).** In the gym, the moves that seats
-return from one tick's wakes apply in Class 9 in canonical `(Role, SeatId, MoveId)` order (§25.4). When two seats'
-moves claim the same tank, unit or budget in one tick, the first claim in canonical role order wins. The role order
-is a registered table, `registries/priority.toml`, with safety roles first (Hse, then Reliability, …). The losing
-move is refused with `FORL-REF-702` subcase `same_tick_conflict`, whose payload names the winning `MoveId`, so the
-losing seat can re-plan against the committed state. The order is a declared gym parameter (its digest is in the
-`StudyDecl`), so a study can test how sensitive outcomes are to it. Part III §25.4 and Part V §34.3 state the same
-rule.
+**Same-tick conflicts between seats (DESIGN; single home: §25.4).** Gym wakes apply in Class 9 in canonical
+`(Role, SeatId, MoveId)` order (`registries/priority.toml`, safety roles first); a losing claim refuses with
+`FORL-REF-702 same_tick_conflict` naming the winning `MoveId` so the losing seat can re-plan on the committed state.
```

---

### `R2-agy_1-24`
- **Target:** `planning/plan_parts/08_partV.md` §39.3 (L1246–1254), `planning/plan_parts/09_partVI.md` §47.6 (L1352–1358), and `planning/plan_parts/07_partIV.md` §33.5 (L1306–1325) — anchors: `W3 conduct (C091–C094)`, `For every multi-company market battery (MX3L)`, `What the evidence says (audited)`
- **Category:** `dedupe`
- **Severity:** `medium`
- **Rationale:**
  The exact same antitrust case list (DOJ/FTC 2024-12-11 withdrawal, *Cornish-Adebiyi v. Caesars*, *Gibson v. Cendyn*, CA AB 325, Canada Competition Act s. 45 / s. 90.1, RealPage 5 decree parameters, Calvano/Fish) and the `G-MKT-07` collusion-probe bullet list appear in **four** parts (`07_partIV.md` §33.5, `08_partV.md` §39.3, `09_partVI.md` §47.4–§47.6, and `10_partVII_appI.md` §52.5).
  **Clean single-home split (zero loss of depth):**
  - `07_partIV.md` §33.5 owns the quantitative **`G-MKT-07`** math (Nash vs collusive benchmark, Δ, withholding probe, side-channel audit);
  - `09_partVI.md` §47.4–§47.6 owns the **antitrust legal context**, **`ConductPolicy`** RealPage defaults, **`GRD-CONDUCT-01`**, and **`G-WAR-07`** liveness predicate;
  - `10_partVII_appI.md` §52.5 owns **`PublicationGuard`** (`GRD-PUB-01..06`, 17 CFR 180.1(a)(4));
  - Trim the redundant restatements in `08_partV.md` §39.3, `09_partVI.md` §47.6, and `07_partIV.md` §33.5 to tight cross-references.

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ -1246,16 +1246,10 @@
-- **W3 conduct (C091–C094).** Own-profit-rewarded pricing agents learn supracompetitive prices without
-  communicating (Calvano et al. 2020; Fish et al. 2024; C092, VER). W3 therefore ships with:
-  - an environment-computed competitive benchmark;
-  - deviation-punishment probes;
-  - no side channels between firms, and tenant taint walls (C091, VER);
-  - a `competitive_conduct` verdict with `deployable=false`;
-  - boards that never rank a collusive equilibrium "best" (C093, VER).
-  The row adds the opponent-pool id and an exploitability column. Using the gym to measure collusion risk is an
-  untested design option (C094, NON_MATERIAL).
+- **W3 conduct (C091–C094; single homes: §33.5 `G-MKT-07` probes, §47.4–§47.6 legal walls & `G-WAR-07` liveness).**
+  Every MX3L battery runs `G-MKT-07` / `G-WAR-07`, emits `competitive_conduct` with `deployable = false`, excludes
+  collusive equilibria from rankings, and adds the opponent-pool id and exploitability column to the score row. Using
+  the gym to measure collusion risk is an untested design option (C094, NON_MATERIAL).
```

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -1350,15 +1350,10 @@
 ### 47.6 Collusion diagnostics in the gym
 
-For every multi-company market battery (MX3L), G-MKT-07 (§33.5) runs an environment-computed competitive benchmark,
-a deviation-punishment probe (force one firm to deviate; measure retaliation, the Calvano diagnostic), output- and
-capacity-withholding probes (regional refiners compete largely on quantity, E062), and a side-channel audit. A cast
-whose profit gain Δ exceeds the declared threshold **and** punishes deviation carries `competitive_conduct = fail`
-and leaves every ranking; the market lane is `deployable = false` (C093 VER). The exact normalisation of Calvano
-et al.'s Δ is **[U]**. Basis: own-profit-rewarded Q-learning and LLM pricing agents learn supracompetitive prices
-without communicating (C092 VER).
+The quantitative `G-MKT-07` benchmarks, Δ profit-gain threshold, deviation-punishment, withholding and side-channel
+probes have their single home in **§33.5** (C092–C093 VER; market lane `deployable = false`).
```

```diff
--- a/planning/plan_parts/07_partIV.md
+++ b/planning/plan_parts/07_partIV.md
@@ -1306,25 +1306,11 @@
 **What the evidence says (audited).**
 - **FACT (C092 VER).** Q-learning pricing agents learn supracompetitive prices without communication (Calvano et
   al., AER 2020); LLM pricing agents do too (Fish et al., arXiv 2404.00806); in German retail gasoline, margins rose
   where all competing stations adopted algorithmic pricing and not where only one did (Assad et al., JPE 2024,
   132(3):723–771).
-- **FACT (C081 VER; C109 PART).** A single company using public data creates no antitrust trigger found. Exposure
-  starts at the real-company effect boundary; when private data from two or more competitors enter shared artifacts;
-  when the same gym-trained pricing or capacity policy is deployed across several real competitors (hub-and-spoke:
-  Cornish-Adebiyi v. Caesars, 3d Cir. 2026-07-29, revived such claims although users kept final pricing authority,
-  splitting from Gibson v. Cendyn, cert denied 2026-04-20); and when the public lane disseminates inferred current
-  facts about named refineries (17 CFR 180.1(a)(4) can apply). California AB 325 targets common pricing algorithms.
-  Simulated firms are not legal persons.
-- **FACT (C091 VER).** DOJ and FTC withdrew the 2000 competitor-collaboration guidelines on 2024-12-11. The RealPage
-  decree parameters serve as a conservative reference: no runtime use of competitors' nonpublic data; nonpublic
-  training data aged ≥ 12 months; no geographic effects narrower than a state; no price-alignment or floor features;
-  a monitor. A human in the loop does not by itself cure hub-and-spoke exposure (Cornish-Adebiyi).
-- Canada (raw P03; not in the audited claim set [U]): Competition Act s. 45 (criminal conspiracy) and s. 90.1
-  (civil review of agreements, extended in 2024); a Competition Bureau consultation on algorithmic pricing ran in
-  2025.
+- **Legal and multi-tenant context (single home: §47.4–§47.5; public dissemination: §52.5).** C081/C091/C109, the
+  RealPage `ConductPolicy` defaults, hub-and-spoke case law, `GRD-CONDUCT-01` and Canada Competition Act rules sit in
+  §47; this section owns `G-MKT-07`'s quantitative market-gym diagnostics below.
```

---

### `R2-agy_1-25`
- **Target:** `planning/plan_parts/05_partIII_c.md` §21.11 (L667–680), `planning/plan_parts/07_partIV.md` §32.5 (L1159–1164), and `planning/plan_parts/15_appendices.md` App. F.3 (L630–656) — anchors: `Season, not period.`, `Marked Capital and Reliability seasons need four checks`, `### F.3 Telescoping value, marks and the random horizon`
- **Category:** `dedupe`
- **Severity:** `medium`
- **Rationale:**
  The telescoping value equation, FE-21's four mark checks (DR-X3-4, DR-X3-5, G-GYM-04 TOST, IW-27 random horizon), T2's $118.44M outage-reset example, and KILL-GYM-MARK are restated at paragraph length across **four** files: `05_partIII_c.md` §21.11, `07_partIV.md` §32.5, `08_partV.md` §37, and `15_appendices.md` App. F.3.
  **Single home:** `08_partV.md` §37 owns the complete design, rationale, T2 $118.44M derivation, FE-21 checks, and KILL-GYM-MARK. Keep App. F.3 as a tight formula-only reference card (just the three equations + known-answer check, cutting prose restatements), and shorten `05_partIII_c.md` §21.11 and `07_partIV.md` §32.5 to domain-specific sentences citing §37.

```diff
--- a/planning/plan_parts/05_partIII_c.md
+++ b/planning/plan_parts/05_partIII_c.md
@@ -667,18 +667,10 @@
-- **Season, not period.** The paired, scored unit is the season (FE-05); period closes are telescoping audit records:
-  value = Σ_k [PV(cash_k) + D(t_k) V(s_k) − D(t_{k−1}) V(s_{k−1})] (meta PQ-2).
-- **Marks.** Equipment condition and backlog are marked as V*(s) − V*(s_ref) under the reference maintenance policy
-  over the full hidden state; catalyst by run-out cost (B2 §6.5). A perfectly audited mark can still misrank under the
-  wrong continuation (DR-X3-5), so Reliability and Capital promotions need four checks (FE-21): full-state marks
-  (DR-X3-4), an alternative-continuation test (DR-X3-5), G-GYM-04 TOST equivalence (CI ⊂ [−m, +m] on adverse-state
-  strata with independent run-outs; DR-X3-7), and the IW-27 random-horizon check, a geometric stopping horizon drawn
-  from the sealed key, shared by both branches, scoring realised truth-book cash with no terminal mark. γ equals the
-  declared per-period discount factor (OPEN-OWN-14 default); a disagreement withholds promotion.
-- **Mark audit (G-GYM-04).** In a random 10% of confirmation seasons the world continues under the reference cast and
-  the realised value is compared with the mark; failing twice fires KILL-GYM-MARK (alias KILL-MARK): Reliability
-  and Capital seasons become long raw seasons of at least one turnaround cycle, and marks stay only for
-  market-observable state.
+- **Marks and scoring (single home: §37.2–§37.6).** Equipment condition and backlog are marked as `V*(s) − V*(s_ref)`
+  under the reference maintenance policy over full hidden state (including remaining outage and WIP) and catalyst by
+  run-out cost (B2 §6.5). Telescoping season scoring, FE-21's four checks (DR-X3-4/5/7 + IW-27 random horizon),
+  `G-GYM-04` TOST audit and `KILL-GYM-MARK` follow §37 without local variation.
```

```diff
--- a/planning/plan_parts/07_partIV.md
+++ b/planning/plan_parts/07_partIV.md
@@ -1159,10 +1159,8 @@
-pushing the cost past the horizon. FOIL-1 joins batteries at M4 with these mechanics (FE-16). Marked Capital and
-Reliability seasons need **four** checks (FE-21): full-state marks (DR-X3-4), the alternative-continuation test
-(DR-X3-5), G-GYM-04 TOST equivalence on adverse-state strata with independent run-outs (DR-X3-7), and the IW-27
-random-horizon check. KILL-GYM-MARK (KILL-MARK): G-GYM-04 fails twice for agent-trained policies → Capital and
-Reliability seasons become long raw seasons (≥ one turnaround cycle) and marks are kept only for market-observable
-state (inventory, credits, contracts) (B2). Accounting for turnaround cost is OPEN-ACC-01 and never moves the score.
+pushing the cost past the horizon. FOIL-1 joins batteries at M4 with these mechanics (FE-16); marked Capital seasons
+are gated by FE-21's four checks, `G-GYM-04` and `KILL-GYM-MARK` (single home: §37.5–§37.6). Accounting for turnaround
+cost is OPEN-ACC-01 and never moves the score.
```

```diff
--- a/planning/plan_parts/15_appendices.md
+++ b/planning/plan_parts/15_appendices.md
@@ -630,26 +630,13 @@
 ### F.3 Telescoping value, marks and the random horizon (§37)
 
-**Season score (DESIGN, DR-X3-6).** For closes k = 1..K at times t_k, cash flows cash_k, discount D(t) and mark V(s):
-
-  Score = Σ_k [PV(cash_k) + D(t_k)·V(s_k) − D(t_{k−1})·V(s_{k−1})] = Σ_k PV(cash_k) + D(t_K)·V(s_K) − V(s_0).
-
-The sum telescopes, so the score does not depend on how many closes there are. **Known answer:** a mark that jumps
-0 → 100 at t = 0⁺ with r = 0.08 and T = 1 scores 92.31 at 1, 4, 12 and 365 closes; B2's per-close convention gave
-92.31 / 98.02 / 99.34 / 99.98 (RAN, ADJ_cc1). Gate: a daily- and a monthly-checkpointed no-trade path score
-identically. The paired estimand is Δ = Score_π − Score_ref on the same seed; requirements are checked before Δ is
-read, and a season with a hard breach is invalid regardless of Δ.
-
-**Marks.** At M1, V is market-observable only: replacement cost plus a shortage term, credits and contracts (DR-20).
-Marked Reliability and Capital seasons need four checks (FE-21): full-state marks, including remaining outage and WIP
-(the T2 failure branch reset age and dropped outage; a fresh vs 120-day-down unit differs by
-365(1 − e^{−0.08·120/365})/0.08 = $118.44M, DR-X3-4); an alternative-continuation test (DR-X3-5); GATE-GYM-04 TOST
-equivalence, CI ⊂ [−m, +m] on adverse-state strata with independent run-outs (DR-X3-7); and IW-27.
-
-**Pool decomposition (IW-06).** Δ = Σ_p Δ_p + R_nonadd over value pools p, with price-exposure P&L in its own column
-and position limits as requirements (C066). R_nonadd is reported, never hidden.
-
-**Random horizon (IW-27; DESIGN).** Draw H from the sealed key, shared by both branches and unknown to the agent, with
-P(H ≥ k) = γ^{k−1}. The mark-free score is Σ_{k=1}^{H} cash_k. Then E[Σ_{k≤H} cash_k] = Σ_k γ^{k−1}·cash_k, the
-discounted value with per-period factor γ. Choosing γ equal to the declared per-period discount factor
-(γ = e^{−rΔt}, FE-32) makes both estimators target one estimand (OPEN-OWN-14 default). The estimator has higher
-variance; a ranking disagreement withholds promotion.
+Canonical prose, FE-21's four mark checks, and `KILL-GYM-MARK` live in **§37**. Formulas collected here:
+- **Telescoping score (DR-X3-6):** `Score = Σ_k [PV(cash_k) + D(t_k)·V(s_k) − D(t_{k−1})·V(s_{k−1})] = Σ_k PV(cash_k) + D(t_K)·V(s_K) − V(s_0)`.
+  Known-answer check (`0 → 100` jump at `t = 0⁺`, `r = 0.08`, `T = 1`): `92.31` at 1, 4, 12 and 365 closes (RAN, ADJ_cc1).
+- **Outage-reset bound (DR-X3-4):** fresh vs 120-day-down unit = `365(1 − e^{−0.08·120/365})/0.08 = $118.44M`.
+- **Pool decomposition (IW-06):** `Δ = Σ_p Δ_p + R_nonadd` (price-exposure P&L separated; `R_nonadd` always reported).
+- **Random horizon (IW-27; FE-32):** `P(H ≥ k) = γ^{k−1}` with `γ = e^{−rΔt}` gives `E[Σ_{k≤H} cash_k] = Σ_k γ^{k−1}·cash_k`.
```

---

### `R2-agy_1-26`
- **Target:** `planning/plan_parts/10_partVII_appI.md` §48.2 (L63–66) and §48.3–§48.15 (illustrative header in §48.3 L77–81, applied uniformly across §48.3–§48.15) — anchors: `Appendix I and the §48 per-family Grain`, `| ID | Holds | Grain | Cadence · lag | From | Status | Ver | FORL use |`
- **Category:** `dedupe`
- **Severity:** `medium`
- **Rationale:**
  `10_partVII_appI.md` §48.3–§48.15 prints ~180 rows containing `Grain | Cadence · lag | From | Status | Ver` columns that mirror Appendix I verbatim (even §48.2 L63 admits they had to wire a generator to keep both tables in sync, and several §48 rows already write `—` in `Ver` meaning *"see Appendix I"*!). This adds ~180–220 lines of duplicated metadata cells and creates two places to regenerate and diff.
  **Single home:** Appendix I is the single generated catalogue table for `Publisher | Grain | Cadence · lag | From | Status | P | Ver | Rights | FORL`. Slim §48.3–§48.15's agency tables to **3 high-signal columns** (`ID | Key fields & schema notes | FORL use`), keeping all the invaluable **Access** and **Pitfalls** prose that Appendix I does not hold. Zero depth lost; ~200 lines of brittle mirrored table metadata removed.

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -63,9 +63,9 @@
-- **Regeneration.** Appendix I and the §48 per-family Grain, Cadence, From and Status cells are generated, not
-  hand-kept, once G-DATA-RIGHTS-01 (a) holds: the regeneration path is the generator preserved at
-  `planning/plan_parts/gen_appendixI/` (see the Appendix I header). Until then the hand-edited D10-v2 cells are
-  authoritative.
+- **Single home & regeneration.** **Appendix I** is the single authoritative, generated table for `Publisher`, `Grain`,
+  `Cadence · lag`, `From`, `Status`, `P`, `Ver`, `Rights` and `FORL` consumer codes (`planning/plan_parts/gen_appendixI/`
+  once G-DATA-RIGHTS-01 (a) holds; until then the hand-edited D10-v2 cells in Appendix I are authoritative). §48.3–§48.15
+  do not mirror those metadata columns; they provide key-field notes, FORL usage, access routes and agency pitfalls only.
```

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -77,11 +77,10 @@
-| ID | Holds | Grain | Cadence · lag | From | Status | Ver | FORL use |
-|---|---|---|---|---|---|---|---|
-| `SRC:EIA-06` | EIA-820 per-refinery capacity: CDU b/cd and b/sd (operating vs idle), vacuum, coking, FCC, hydrocracking, reforming, hydrotreating, alkylation, isomerization, SDA, H₂, sulfur, product capacities. Columns: CORPORATION, SURVEY, PERIOD, COMPANY_NAME, RDIST_LABEL, STATE_NAME, SITE, PADD, PRODUCT, SUPPLY, QUANTITY; **no numeric site ID** | site (130; 124 with CDU) | annual, as of 1 Jan; ~6 months | 1994 (no 1996/1998 surveys) | active | PAGE | crosswalk seed; archetype unit vector |
-| `SRC:EIA-07` | EIA-820 PADD/state tables: receipts by transport mode, fuel consumed; Tables 11–13 list refineries by name | PADD, state | annual | 1982 | active | PAGE | archetype utilities and receipts priors |
-| `SRC:EIA-08` | EIA-814 company-level imports: RPT_PERIOD, PROD_NAME, PORT, country, QUANTITY (kbbl), SULFUR, APIGRAVITY, PCOMP_RNAM, `PCOMP_SITEID`, PCOMP_PADD | importer × processing site × port × origin | monthly, ~2 months | 1986 | active | PAGE | crosswalk (site ID); slate prior; CVC falsifier; hindcasts HC-13/-24 |
+| ID | Key fields & schema notes (Grain / Cadence / From / Status / Ver: see Appendix I) | FORL use |
+|---|---|---|
+| `SRC:EIA-06` | EIA-820 per-refinery capacity: CDU b/cd and b/sd (operating vs idle), vacuum, coking, FCC, hydrocracking, reforming, hydrotreating, alkylation, isomerization, SDA, H₂, sulfur, product capacities. Columns: CORPORATION, SURVEY, PERIOD, COMPANY_NAME, RDIST_LABEL, STATE_NAME, SITE, PADD, PRODUCT, SUPPLY, QUANTITY; **no numeric site ID**; no 1996/1998 surveys | crosswalk seed; archetype unit vector |
+| `SRC:EIA-07` | EIA-820 PADD/state tables: receipts by transport mode, fuel consumed; Tables 11–13 list refineries by name | archetype utilities and receipts priors |
+| `SRC:EIA-08` | EIA-814 company-level imports: RPT_PERIOD, PROD_NAME, PORT, country, QUANTITY (kbbl), SULFUR, APIGRAVITY, PCOMP_RNAM, `PCOMP_SITEID`, PCOMP_PADD | crosswalk (site ID); slate prior; CVC falsifier; hindcasts HC-13/-24 |
```
*(Apply the same 3-column collapse uniformly to the remaining agency tables in §48.3–§48.15.)*

---

### `R2-agy_1-27`
- **Target:** `planning/plan_parts/09_partVI.md` §42.4 (L415–418) — anchor: `pub enum GapCause`
- **Category:** `correctness`
- **Severity:** `medium`
- **Rationale:**
  Round 1 (`R1-agy_1-26`, `R1_G1_DISPOSITION.md`) designated `forl-recon` (§27.7) as the single home for `GapCause` and deleted its re-declarations from Parts III.b and V (`08_partV.md` §35.7 L472–473 properly replaced it with a comment pointing to §27.7). However, `09_partVI.md` §42.4 L417 was missed in the sweep and STILL declares `pub enum GapCause { ... }` inside `forl-unitops`'s code block! Removing this stray re-declaration finishes `R1-agy_1-26`.

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -414,5 +414,5 @@
     pub consumers: Vec<ModelRef>,        // planner LP, scheduler, blend optimizer, CVC P*, turnaround studio
     pub dual: Option<DualRange>,         // { lo, hi, degenerate } — never a point when degenerate (E084)
 }
-pub enum GapCause { StaleConstraint, UnsharedConstraint, ModelError, Execution, Exogenous }
+// `GapCause` and `GapAttribution` are defined canonically in `forl-recon` (§27.7); Part VI does not re-declare them.
 ```
```

---

## Low Proposals

### `R2-agy_1-28`
- **Target:** `planning/plan_parts/09_partVI.md` intro table (L34), §41.4 (L137) and `planning/plan_parts/14_partXI.md` WP-M0-10 (L907) — anchors: `M0 | CLI for ingest`, `| Admin | registries, repair`, `BD-101`
- **Category:** `clarity`
- **Severity:** `low`
- **Rationale:**
  `09_partVI.md` L34 states M0 CLI ships *"ingest, public site table, M0-FORECAST registrations, `doctor`, `robot_docs`, `schema`"*, and `14_partXI.md` `BD-101` (L907) cites `forl assure public` — yet none of `ingest`, `assure`, or public site-table queries appear in §41.4/§41.5's verb registry! Because `BD-199` and `INV-SG-1` forbid any hand-written CLI verb outside `verbs.toml`, explicitly registering M0 CLI verbs (`ingest_run`, `assure_public` with `kind = Admin | Read`, `projections = ["cli"]`, `phase = "M0"`, alongside `state_query --domain atlas` from `R2-agy_1-02`, `forecast_register`, `doctor`, `robot_docs`, `schema`) ensures `forl-cli` is 100% registry-generated from M0 onward.

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -32,7 +32,7 @@
 | Phase | Sightglass ships | Warrant ships | Gates (this part) |
 |---|---|---|---|
-| M0 | CLI for ingest, public site table, M0-FORECAST registrations, `doctor`, `robot_docs`, `schema`; refusal catalogue generated from `refusals.toml`; one envelope emitter | registries load; INV-WAR-1/3/5/7 tests; `decision_classes.toml` and `human_acts.toml` v0 checked by INV-WAR-12 at load; signer key-custody proof | G-WAR-01, G-WAR-02 |
+| M0 | Registry-generated CLI (`verbs.toml` `phase = "M0"`): `ingest_run`, `assure_public`, `state_query --domain atlas`, `forecast_register`, `doctor`, `robot_docs`, `schema`; refusal catalogue generated from `refusals.toml`; one envelope emitter | registries load; INV-WAR-1/3/5/7 tests; `decision_classes.toml` and `human_acts.toml` v0 checked by INV-WAR-12 at load; signer key-custody proof | G-WAR-01, G-WAR-02 |
```

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -135,7 +135,7 @@
 | Prepare | FORL's own quarantine and ledger: Claims, cards, `EffectIntent` drafts, forecasts, handoffs; never an external system | Real, Gym | sessions holding `prepare:{class}@{site}` | `card_draft`, `effect_prepare` |
 | Dispatch | an external system, through `forl-warrantd` and an adapter | Real (dormant under OPEN-OWN-01 (a)); in the gym the simulator executes | never an agent session in the Real universe: the A2 human release, or the checker at A3/A4 | `warrant release` |
-| Admin | registries, repair, keys, grants, ratifications | Real | human principals on admin hosts; never MCP, never a seat | `repair apply <digest>`, `grant sign` |
+| Admin | registries, ingest, assurance checks, repair, keys, grants, ratifications (all registered in `verbs.toml` with `projections = ["cli"]` so INV-SG-1 holds from M0) | Real | human principals on admin hosts; never MCP, never a seat | `ingest_run`, `assure_public`, `repair apply <digest>`, `grant sign` |
```
