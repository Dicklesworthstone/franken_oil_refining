# Round-4 Integration Disposition — R4-G2 (`03_partIII_a.md` … `10_partVII_appI.md`)

**Integrator:** R4-G2 (Gemini)  
**Scope edited:** `planning/plan_parts/03_partIII_a.md` through `planning/plan_parts/10_partVII_appI.md` only (`10_partVII_appI.md` required zero edits after audit). No files outside `03`–`10` were modified.  
**Inputs:** All `03`–`10` portions of `planning/reviews/R4_agy_1.md` (10 of 15 proposals) and `planning/reviews/R4_cc_J.md` (10 of 16 proposals), plus binding Lead Rulings 1, 3, 5, 6, and 7 from `planning/reviews/INTEGRATOR_BRIEF_R4.md`.  
**Date:** 2026-11-28

---

## 1. Proposal Disposition Table

All 20 proposals from `R4_agy_1.md` and `R4_cc_J.md` with targets in `03`–`10` are listed below (one row per proposal touched). Proposals targeting only files outside `03`–`10` (`R4-agy_1-02, -04, -11, -12, -14` and `R4-cc_J-02, -05, -10, -12, -13, -15`) were not edited here and remain with R4-G1 and R4-G3.

| ID | Severity | Verdict | Reason | Sections edited (03–10) |
|---|---|---|---|---|
| `R4-agy_1-01` | high | Accepted with modification | Exact summation by parts verified by `python3` to machine precision (`1e-15`): daily-variation-margined hedges satisfy `Δ_season − E = 0` for any `r ≥ 0`, whereas unmargined physical/RIN stocks satisfy `Δ_season − E = Σ_j Σ_{d=1..N} x_j(t_{d−1})·P_j(t_{d−1})·(D(t_d) − D(t_{d−1}))` (zero iff `r = 0`). Refined the proposal's phrase "remains zero-drift under a martingale price" because at `r > 0` the financing-carry sum itself has negative mean `x_j·P_j(0)·(D(H) − 1)` (the expected financing cost of holding inventory); what has zero expectation under a martingale price is its **deviation from the price-flat financing carry**. Follow-ups filed for `14_partXI.md`/`gen_partXI/beads_b.txt` (`BD-164`) and `15_appendices.md` (App. F.3). | `08_partV.md` §37.8 |
| `R4-agy_1-03` | high | Accepted | Assigned S0 (`forl-types`) homes to `ValuationPolicyRef`, `WoCriticality`, `SceFlags`, and `MocTriggerId`, and concretely defined `VerifiedEffect` in `forl-warrant` (K1) alongside K1 enums `EffectKind` and `TargetKind`. Eliminates the backward tier/phase edge from M1 K1 `forl-warrant` to M4 K4 `forl-integrity` and gives `forl-tankage` (K2) an S0 home for `ValuationPolicyRef`. Follow-up filed for `12_partIX.md` §60.3. | `05_partIII_c.md` §20.5, §21.9; `09_partVI.md` §44.3 |
| `R4-agy_1-05` | high | Accepted | Verified all 22 `FixKind` variants in `12_partIX.md` §60.9 (5 verb-mapped, 1 `HumanAct`, 8 parameter-retries, 8 host/manifest `Fix::None { why }`). Updated `INV-SG-7` to validate `FixKind` routes via `registries/fix_routes.toml` (§60.9), and harmonized `09_partVI.md` §41.8 and `INV-SG-3` so declared host/manifest `Fix::None { why }` routes do not contradict `INV-SG-3`. Follow-up filed for `12_partIX.md` §60.9. | `09_partVI.md` §41.8, §41.11 (`INV-SG-3`, `INV-SG-7`) |
| `R4-agy_1-06` | medium | Accepted | Verified every added refusal code (`214, 215, 301, 302, 309, 310, 312, 411, 813, 852`) against §44.3 `check()`, §44.7, §41.11, §30.7, §32.6, and §60.9. Completed `effect_prepare`'s `verbs.toml` refusal list to satisfy `INV-OWN-07`, and generalized `scopes` (plus the `VerbRow` struct comment) from `@{site}` to `@{scope}` (`site:<SiteUid> \| company`, §33.2) for company-scoped seats. | `09_partVI.md` §41.3 |
| `R4-agy_1-07` | medium | Accepted with modification | Replaced retired `gap_to_edge_q05` in `ImpactTest` with `ImpactBranch` (`SignedSlackTail` / `BoundedImpactModel`) to match Round-3's amended `IMP-1` predicate in §28.7 (`R3-cod_1-17`). Substituted the plan's established types `UsdPerBbl` (used in §15.8, §29, §37.9) and `Digest32` in place of the proposal's unestablished `MoneyPerBbl` and `ReceiptRef`. Confirmed zero remaining hits of `gap_to_edge_q05` in the plan. | `07_partIV.md` §28.10 |
| `R4-agy_1-08` | medium | Accepted | Replaced non-canonical `site: SiteId` in `SeatSpec` with `scope: SeatScope /* Site(SiteUid) \| Company, §33.2 */` and aligned the opening sentence of §35.2 ("bound to a site or to the company"). Confirmed `SiteId` occurs nowhere else in `03`–`10`. Paired `SeatScope` S0 placement in the `12_partIX.md` §60.3 follow-up. | `08_partV.md` §35.2, §35.3 |
| `R4-agy_1-09` | medium | Accepted with modification | Caught genuine stale `"scored CapitalAllocator seat"` phrasing in `07_partIV.md` §32.8 and `15_appendices.md` App. C.5. Per binding Lead Ruling 5 and `R4-cc_J-03`, replaced the proposal's `"(unscored; BD-346)"` wording with the settled FE-26 rule: **dev-lane scored** in the M4 qualification pilot (`BD-346`; `gate_eligible=false`, no leaderboard or promotion claim) and **battery-scored** at M5. Follow-up filed for `15_appendices.md` App. C.5 with the Lead Ruling 5 wording. | `07_partIV.md` §32.8 |
| `R4-agy_1-10` | medium | Accepted | Replaced stale `"with a pinned libm [U crate]"` in `INV-PS-04` with §61's settled `fs-math` strict `det` policy (`forl-qty` re-export, `check-libm` L-8 ban, `G-NUM-01` cross-ISA gate). Note: the actual subsection heading in `04_partIII_b.md` is §16.9 (proposal summary cited §16.7). | `04_partIII_b.md` §16.9 (`INV-PS-04`) |
| `R4-agy_1-13` | low | Accepted | Aligned Reliability season default length to `6–10 yr by default (4–6 yr only after FE-21's four mark checks, §39.2)`, matching `01_part0_partI.md` and `08_partV.md` §39.2. Note: the actual subsection heading in `06_partIII_d.md` is §25.2 (proposal cited §25.1). | `06_partIII_d.md` §25.2 |
| `R4-agy_1-15` | low | Accepted | Verified `FORL-REF-801`, `803`, and `804` carry exit `3` while only `802` overrides to exit `7` (`12_partIX.md` §60.9). Explicitly annotated `(exit 3)` on `801`, `803`, and `804` in §28.11. | `07_partIV.md` §28.11 |
| `R4-cc_J-01` | high | Accepted (Lead Ruling 3) | Moved canonical home of actor-visible `KnowledgeState` and `ChannelValue` from E-layer `forl-observe` to K-layer `forl-gym-contract` (`deps: types, qty, claim`) so `ActorPort` depends only on K/S0; dropped `observe` from `forl-plannermodel` deps (`plan, gym-contract, opt`) and documented the CI `xtask`/`cargo metadata` closure check proving no path to `forl-truth`. Updated §24.4, §24.5, §34.7, and §35.3. Follow-ups filed for `12_partIX.md` §60.3 (plus `forl-contract::Obligation` note) and `14_partXI.md`/`gen_partXI/beads_b.txt`. | `06_partIII_d.md` §24.4, §24.5; `08_partV.md` §34.7, §35.3 |
| `R4-cc_J-03` | medium | Accepted (Lead Ruling 5) | Aligned every FE-26 / `CapitalAllocator` site across `03`–`10` to M4 dev-lane scored (`gate_eligible=false`, no leaderboard or promotion claim; unscored if `G-M4-CAP` fails) and M5 battery-scored, added the single-home **"Why the capital seat is scored in two steps (FE-26; FE-10)"** rationale below §32.1's table, and harmonized remaining FE-26 cells in `04`, `05`, `08`, and `09`. | `04_partIII_b.md` §18.8, §19.9; `05_partIII_c.md` §21, §21.12; `07_partIV.md` Part IV phase map, §32.1, §32.8; `08_partV.md` §35.2, §35.12, §39.2, §39.7; `09_partVI.md` §46.2 |
| `R4-cc_J-04` | medium | Accepted (Lead Ruling 5) | Updated `09_partVI.md` §46.7 `BET-14b` row (plus §46.4 and §46.5 summary cells) to explicitly include `DC-WO` and `DC-DQ`'s CMMS requests via `cmms-req`. Verified `09_partVI.md` §45.9 `G-WAR-05` and §46.7 `BET-14a` rows already comply with Lead Ruling 5 (a failed `G-WAR-05` does not falsify `BET-14a`). Follow-ups filed for `01_part0_partI.md` §3, `13_partX.md` §66.5 (`G-WAR-05`), and `14_partXI.md` (`gen_partXI/tmpl.md`, `beads_c.txt`). | `09_partVI.md` §46.4, §46.5, §46.7 |
| `R4-cc_J-06` | medium | Accepted with modification (Lead Ruling 1) | Updated `03_partIII_a.md` §13.8 to replace `"does not move"` with `ADR-022`'s `attribution = lead_default` status under `OPEN-OWN-15` (C023 VER). Changed the cross-reference from `§0.3.1` to **`§0.8`** (`## 0.8 Architecture decision register`) per Lead Ruling 1. Follow-up filed for `01_part0_partI.md` §1.7 (also pointing to `§0.8`). | `03_partIII_a.md` §13.8 |
| `R4-cc_J-07` | medium | Accepted with modification (Lead Ruling 6) | Replaced the unenforceable `"when the card says why"` clause in §43.1 with the checkable no-execution-effect skip rule (`DoNothing`, `BuyInformation`, or FORL-ledger information write such as `DC-FCST`/`DC-DQ` flags), added `pub simulation: SimulationRecord` to `DecisionCard` (§43.3), and added the guard row to §43.4. Per binding Lead Ruling 6 ("No new codes or gates unless unavoidable ... R4-G1 and R4-G2 name by function and write a follow-up"), named the guard by function (`Simulation-skip guard`) instead of minting `GRD-SG-SIM`, and filed a cross-part follow-up for R4-G3/lead to either register `GRD-SG-SIM` in §66.9/Part XI or fold it into `G-HELM-7`/405. | `09_partVI.md` §43.1, §43.3, §43.4 |
| `R4-cc_J-08` | medium | Accepted | Aligned `09_partVI.md` §44.10 `G-WAR-02` row with FE-03, §63.3, and canonical §66.3: at M0 minting requires the interactive presence step with non-durable development keys (the presence ceremony arrives at M2). | `09_partVI.md` §44.10 (`G-WAR-02`) |
| `R4-cc_J-09` | low | Accepted | Added the rationale paragraph **"Why offsites and utilities are L1 truth at M1 (FE-28; E068)"** directly below §13.4's rung-map table, tying together E068, spine thesis sentence 3, §15.8's CVC offsite screen, §19.1 IF97 steam, §16.2.9's per-step budget, and §24.3's `G-SP-LEVER` rule. Verified all cited sections exist. | `03_partIII_a.md` §13.4 |
| `R4-cc_J-11` | low | Accepted | Relabeled §15.5's contaminant table column header to `First consumer (every account exists from M0, §14.4; INV-SP-15)` and removed misleading `"account(s)"` suffixes on the Chloride, Na, Hg, and As/Si rows so M0 `StreamState` implementers do not omit trace accounts. | `03_partIII_a.md` §15.5 |
| `R4-cc_J-14` | low | Accepted | Changed `INV-SG-1` phase in `09_partVI.md` §41.11 from `M1` to `M0` with explicit per-phase surface scope (`CLI from M0; MCP and seats from M1; TUI from M3`), matching §41's phase table (`INV-SG-1 holds from M0`). | `09_partVI.md` §41.11 (`INV-SG-1`) |
| `R4-cc_J-16` | low | Accepted | Made integer µmol C largest-remainder apportionment explicit in §13.3 kernel order step 5 so carbon closure holds by construction alongside heteroatoms and hydrogen. | `03_partIII_a.md` §13.3 |

---

## 2. Recomputations (`python3`)

All arithmetic touched or validated in `R4-agy_1-01` was independently recomputed in `python3` under the plan's §37.2 discount factor `D(t) = exp(-r * t)` (with `r = 0.08`, `H = 1 yr`, `N = 365`, `dt = 1/365`, `x = 1.0 MMbbl`):

1. **Exact summation-by-parts identity (constant and varying zero-spread paths):**
   - For any position path `x_j(t)` with zero-spread trades executed at `P_j(t_d)`:
     - Daily-variation-margined hedges: `Δ_season − E = 0` identically for all `r ≥ 0`.
     - Unmargined physical/RIN stocks:
       `Δ_season = E + Σ_j Σ_{d=1..N} x_j(t_{d−1})·P_j(t_{d−1})·(D(t_d) − D(t_{d−1}))`.
   - **Day-1 jump `$64 → $80/bbl` (`x = 1.0 MMbbl`, `r = 0.08`, `D(t) = e^{-rt}`):**
     - `Δ_season = e^{-0.08} · 80 − 64 = +$9.849308M`
     - `E = e^{-0.08/365} · 16 = +$15.996494M`
     - `Δ_season − E = −$6.147186M`
     - Exact SBP sum `Σ x·P_{d−1}·(D_d − D_{d−1}) = −$6.147186M` (numerical residual `-1.776e-15`)
     - Price-flat carry at `$64`: `(e^{-0.08} − 1)·64 = −$4.920554M`; deviation from price-flat carry = `−$1.226632M`.
   - **Day-1 crash `$80 → $64/bbl`:**
     - `Δ_season = −$20.920554M`, `E = −$15.996494M`, `Δ_season − E = −$4.924060M`
     - Exact SBP sum = `−$4.924060M` (numerical residual `0.000e+00`)
     - Price-flat carry at `$80`: `−$6.150692M`; deviation from price-flat carry = `+$1.226632M`.
   - **Random varying `x_d` and `P_d` path (`N = 365`, zero-spread trades at `P_d`):**
     - `Δ_season − E − Σ x_{d−1}·P_{d−1}·(D_d − D_{d−1}) = -1.155e-14` (holds identically for arbitrary trading paths).
2. **Martingale expectation and variance reduction check (`P_0 = $64`, `σ = $16/bbl/yr`, `r = 0.08`, `5,000` MC paths + analytical formula):**
   - Analytical price-flat carry: `x·P_0·(e^{-r} − 1) = −$4.920554M` (nonzero negative financing cost!).
   - MC `mean(carry) = −$4.931938M` (SE `$0.009816M`), confirming the financing-carry sum itself is **not** zero-mean at `r > 0`.
   - MC `mean(carry − flat_carry) = −$0.011384M` (consistent with `0`), confirming the **deviation from price-flat carry** has zero expectation under a martingale price.
   - Analytical SD of carry leak: `σ · sqrt(e^{-2r} − 2e^{-r}(1 − e^{-r})/r + (1 − e^{-2r})/(2r)) = $0.703122M` (MC `$0.694091M`), a `22.76×` SD reduction versus unhedged `$16.0M`.
   *(Note: this motivated refining `R4-agy_1-01`'s wording in §37.8 from "remains zero-drift under a martingale price" to "for a predictable constant position its deviation from the price-flat financing carry `x_j·P_j(0)·(D(H) − 1)` has zero expectation under a martingale price".)*

---

## 3. Cross-Part Follow-ups

All portions of multi-file proposals targeting files outside `03`–`10` (plus follow-ups from Lead Rulings 3, 5, and 6) are listed below with exact anchors verified against current files. Several overlap with R4-G1/R4-G3's concurrent assignments and are marked so the lead's final mini-sweep can verify convergence.

### FU-G2-01 (`R4-agy_1-01`, `14_partXI.md` via `gen_partXI/beads_b.txt` `iw06` / `BD-164`) — *also in R4-G3 scope*
- **Target file:** `planning/plan_parts/gen_partXI/beads_b.txt` (`@ iw06`, `id=164`, line 338)
- **Exact anchor:**
  ```text
  A Compute exposure (37.4) and rank only the skill column (37.5). On a constant-position seeded case, reconcile the physical and RIN mark-to-market by dimension; Δ equals skill + exposure + regime residual exactly. Run the uninformed excess-length and planted predictable-price arms of §37.8, preserving the FOIL-7 sign gate. Value-at-stake remains a HYPOTHESIS prior.
  ```
- **Replacement:**
  ```text
  A Compute exposure (37.4) and rank only the skill column (37.5). On a constant-position seeded case, reconcile physical and RIN mark-to-market by dimension: zero skill residual at r = 0 (and at any r on daily-margined hedges when M2 hedges enter) and exact reconciliation of Δ − E to the §37.8 discounted mark-to-market financing-carry sum at r > 0; Δ equals skill + exposure + regime residual exactly. Run the uninformed excess-length and planted predictable-price arms of §37.8, preserving the FOIL-7 sign gate. Value-at-stake remains a HYPOTHESIS prior.
  ```

### FU-G2-02 (`R4-agy_1-01`, `15_appendices.md` Appendix F.3) — *also in R4-G3 scope*
- **Target file:** `planning/plan_parts/15_appendices.md` (Appendix F.3, lines 647–648)
- **Exact anchor:**
  ```text
  read, and §37.7 determines admissibility. The board ranks the skill contrast in (37.5). Constant-position price
  moves enter exposure through (37.4). For Capital, skill averages the exposure-adjusted paired decision over sealed
  ```
- **Replacement:**
  ```text
  read, and §37.7 determines admissibility. The board ranks the skill contrast in (37.5). Constant-position price
  moves enter exposure through (37.4), leaving zero skill residual at r = 0 (and at any r for daily-margined hedges) and the exact §37.8 discounted mark-to-market financing-carry sum for unmargined physical/RIN stocks at r > 0. For Capital, skill averages the exposure-adjusted paired decision over sealed
  ```

### FU-G2-03 (`R4-agy_1-03` & `R4-agy_1-08`, `12_partIX.md` §60.3 `forl-types` & `forl-warrant`) — *also in R4-G3 scope*
- **Target file:** `planning/plan_parts/12_partIX.md` (§60.3, lines 607 and 631)
- **Exact anchor 1 (`forl-types`):**
  ```text
  | forl-types | S0 | Piperack | ID newtypes (including `RegionId`), canonical codec, `Digest32`; **`SimTimeNs`**, `SimDurationNs`, `UtcInstant`, `QuadTemporalStamp`, **`AccessClass`**, `ClockDecl`, `ClockPeriod`; `WorldIndex` keys; **`RightsLabel`** (single home §28.10: tenant, wall, licence-obligation and source ids, catalogue-free `union`; lead ruling, R1); `RefusalCode`; **`WorkMeter`** | — | **fs-blake3 (pin)** | WK0 | 8–12 |
  ```
- **Replacement 1:**
  ```text
  | forl-types | S0 | Piperack | ID newtypes (including `RegionId`, `MocTriggerId`, `ValuationPolicyRef`), `SeatScope`, `WoCriticality`, `SceFlags`, canonical codec, `Digest32`; **`SimTimeNs`**, `SimDurationNs`, `UtcInstant`, `QuadTemporalStamp`, **`AccessClass`**, `ClockDecl`, `ClockPeriod`; `WorldIndex` keys; **`RightsLabel`** (single home §28.10: tenant, wall, licence-obligation and source ids, catalogue-free `union`; lead ruling, R1); `RefusalCode`; **`WorkMeter`** | — | **fs-blake3 (pin)** | WK0 | 8–12 |
  ```
- **Exact anchor 2 (`forl-warrant`):**
  ```text
  | forl-warrant | K | Warrant | `DecisionClass` … `check()`, `NoAuthorityFlags`; grant conduct from S0 tenant/region registry rows; effect-content classifier | types, registry, claim | FD-21 (public verification only) | **M0 (invariants); M1 full** | 4–6 |
  ```
- **Replacement 2:**
  ```text
  | forl-warrant | K | Warrant | `DecisionClass`, `VerifiedEffect` (`EffectKind`, `TargetKind`) … `check()`, `NoAuthorityFlags`; grant conduct from S0 tenant/region registry rows; effect-content classifier | types, registry, claim | FD-21 (public verification only) | **M0 (invariants); M1 full** | 4–6 |
  ```

### FU-G2-04 (`R4-agy_1-05`, `12_partIX.md` §60.9 `FixKind` routing) — *also in R4-G3 scope*
- **Target file:** `planning/plan_parts/12_partIX.md` (§60.9, lines 807–808)
- **Exact anchor:**
  ```text
  Every `FixKind` variant maps in `verbs.toml` to at least one verb or `HumanAct` (`RegisterStudy` → `study_declare`;
  705 → `confirm_commit`; 713 → `entrant_register --training-cutoff`). INV-SG-7 fails on an unmapped variant (R3-cc_C-01).
  ```
- **Replacement:**
  ```text
  Every `FixKind` variant has an explicit route in `registries/fix_routes.toml` classifying it as (a) a registered verb
  in `verbs.toml` (e.g. `OpenReconCase` → `investigate_open`, `RegisterStudy` → `study_declare`, `ObtainGrant` →
  `grant sign`, `ReplanAfter` → `sitrep`/`state_query`, `AddMeasurement` → `effect_prepare --class DC-LAB`; row overrides
  705 → `confirm_commit`, 713 → `entrant_register --training-cutoff`), (b) a `HumanAct` in `human_acts.toml`, (c) a
  typed parameter-retry of the refusing verb (`SupplyInput`, `NarrowDomain`, `RaiseWorkBudget`, `Reanchor`,
  `NarrowClaim`, `ResolveEffectFirst`, `AttachAdmissibleClaimOrRemoveDecisiveness`, `ResolveOrAcknowledgeGap`), or (d)
  an explicit `Fix::None { why }` / `Admin` host-or-manifest remedy (`UseAttestedOsEntropy`, `UseAdmittedPin`,
  `RerunOnAdmittedCatalogue`, `DeclareIntegralPeriod`, `DeclarePrecedence`, `FixBasisMap`, `SourceBinaryInteraction`,
  `ObtainRights`). INV-SG-7 fails on any unrouted `FixKind`, any dangling verb/`HumanAct` target, or any agent-workflow
  refusal routed to `Fix::None` when a surface verb exists (R3-cc_C-01; R4-agy_1-05).
  ```

### FU-G2-05 (`R4-agy_1-09` + Lead Ruling 5, `15_appendices.md` Appendix C.5 row 26) — *harmonize wording in R4-G3 / final sweep*
- **Target file:** `planning/plan_parts/15_appendices.md` (Appendix C.5, line 403)
- **Exact anchor:**
  ```text
  | 26 | MED | Capital seat | Scored CapitalAllocator at M4, in batteries at M5 | §32 |
  ```
- **Replacement (aligned with Lead Ruling 5, superseding `R4-agy_1-09`'s `"unscored"` wording):**
  ```text
  | 26 | MED | Capital seat | CapitalAllocator seat at M4, scored on the dev lane in the qualification pilot only (`gate_eligible=false`, no leaderboard or promotion claim); scored in confirmation batteries at M5 | §32.1, §35.12 |
  ```

### FU-G2-06 (`R4-cc_J-01` + Lead Ruling 3, `12_partIX.md` §60.3 & `14_partXI.md` via `gen_partXI/beads_b.txt`) — *also in R4-G3 scope*
- **Target file 1:** `planning/plan_parts/12_partIX.md` (§60.3, lines 632, 637, 639; plus §60.5 lint table for the `xtask`/`cargo metadata` closure check proving no path from `forl-plannermodel` to `forl-truth`)
- **Exact anchors:**
  ```text
  | forl-gym-contract | K | Shakedown | `WorldRunner`/`ActorPort`/`SeatAgent` (single home §34.7; Part III §25.3 cites it); gym types; `StandingOrder(PolicyIr)` | types, qty, claim | — | M1 | 5–8 |
  | forl-observe | E | Shadow Refinery | instruments, lab delay, `KnowledgeState`, lookahead guard | truth, claim, clock | — | M1 | 6–10 |
  | forl-plannermodel | E | Shadow Refinery | `PlannerModel`, fitted only from observations | plan, observe, opt | — | M1 | 5–8 |
  ```
- **Replacements:**
  ```text
  | forl-gym-contract | K | Shakedown | `WorldRunner`/`ActorPort`/`SeatAgent` (single home §34.7; Part III §25.3 cites it); gym types; `StandingOrder(PolicyIr)`; the actor-visible `KnowledgeState` and `ChannelValue` (§24.4) | types, qty, claim | — | M1 | 5–8 |
  | forl-observe | E | Shadow Refinery | instruments, lab delay, generation of `ChannelValue`s, lookahead guard | truth, claim, clock, gym-contract | — | M1 | 6–10 |
  | forl-plannermodel | E | Shadow Refinery | `PlannerModel`, fitted only from observations; no path to `forl-truth` in its dependency closure (INV-OWN-03) | plan, gym-contract, opt | — | M1 | 5–8 |
  ```
- **Note on `forl-contract` (`07_partIV.md` §29.7):** `Obligation` in `forl-contract` (K1) carries `status: KnowledgeState` (alongside `owner_seat: SeatId` and `flags: NoAuthorityFlags`). See Lead Question 2 below on whether `forl-contract` should add a declared acyclic K1→K1 edge to `gym-contract` in §60.3 (or whether `KnowledgeState` moves down to K0 `forl-claim` in a future cleanup).
- **Target file 2:** `planning/plan_parts/gen_partXI/beads_b.txt` (`@ observe` `id=144` and `@ pmodel` `id=147`; observed R4-G3 has already switched `@ observe` deps to `truth clock gymc` and `@ pmodel` deps to `plan gymc opt oracreg` — verify `BD-144` title and `BD-147` acceptance carry the `cargo metadata` closure assertion).

### FU-G2-07 (`R4-cc_J-04` + Lead Ruling 5, `01_part0_partI.md`, `13_partX.md`, `14_partXI.md` via `gen_partXI/`) — *partially in R4-G1/R4-G3 scope*
- **Target file 1 (`01_part0_partI.md`, §3 line 605):**
  - Exact anchor:
    ```text
    | BET-14b | External-write classes (DC-LAB via the LIMS conduit; DC-SCHED as schedule of record; DC-WO via CMMS requests, §44.6) are adoptable | No role-holder signs a grant after ≥ 6 months of passing A2 shadow on the authorized post-M2 pilot write lane | ≤ M5, conditional on OPEN-OWN-01 and OT/cyber review | No A3/A4 outside FORL's ledger (fail-closed before M5 in any case) | FE-13; DR-X5-14 |
    ```
  - Replacement (adding `and DC-DQ's CMMS requests` per Lead Ruling 5):
    ```text
    | BET-14b | External-write classes (DC-LAB via the LIMS conduit; DC-SCHED as schedule of record; DC-WO and DC-DQ's CMMS requests via `cmms-req`, §44.6) are adoptable | No role-holder signs a grant after ≥ 6 months of passing A2 shadow on the authorized post-M2 pilot write lane | ≤ M5, conditional on OPEN-OWN-01 and OT/cyber review | No A3/A4 outside FORL's ledger (fail-closed before M5 in any case) | FE-13; DR-X5-14 |
    ```
- **Target file 2 (`13_partX.md`, §66.5 line 630) — *also in R4-G3 scope*:**
  - Exact anchor:
    ```text
    | G-WAR-05 | Pilot (conditional) | K | The G-WAR-04 live-salt predicate governs step 5; separate shadow-replay diagnostics never contribute. First grant for one FORL-ledger information class (DC-FCST or DC-DQ), meeting all six promotion steps (FE-15). Failure slips nothing | stay A2 + P; BET-14a falsified | forl-warrantd (created dormant) |
    ```
  - Replacement:
    ```text
    | G-WAR-05 | Pilot (conditional) | K | The G-WAR-04 live-salt predicate governs step 5; separate shadow-replay diagnostics never contribute. First grant for one FORL-ledger information class (DC-FCST or DC-DQ), meeting all six promotion steps (FE-15). Failure slips nothing | stay A2 + P. A failed promotion step is a G-WAR-05 Fail, not a BET-14a falsification: BET-14a is falsified only by §3's falsifier (a grant that passed all six steps stays unsigned for 6 months); under OPEN-OWN-01 (a) or (d) it stays `Untested` | forl-warrantd (created dormant) |
    ```
- **Target file 3 (`gen_partXI/tmpl.md` lines 135 & 179, and `gen_partXI/beads_c.txt` `bet14b` `id=272`) — *also in R4-G3 scope*:**
  - Exact anchor (`gen_partXI/tmpl.md` line 135, M2 row):
    ```text
    | Seats and classes | BET-14a covers FORL-ledger information classes only (FE-13). No A3/A4 outside FORL's ledger before M5. DC-LAB and DC-SCHED wait for BET-14b on a post-M2 write lane |
    ```
  - Replacement:
    ```text
    | Seats and classes | BET-14a covers FORL-ledger information classes only (FE-13). No A3/A4 outside FORL's ledger before M5. DC-LAB, DC-SCHED, DC-WO and DC-DQ's CMMS requests wait for BET-14b on a post-M2 write lane |
    ```
  - Exact anchor (`gen_partXI/tmpl.md` line 179, M5 row):
    ```text
    | Seats and classes | Company seats (§33, §39). BET-14b: DC-LAB via the LIMS conduit and DC-SCHED as schedule-of-record, conditional on OPEN-OWN-01 option (c) and OT/cyber review (FE-13; DR-X5-14). DC-NOM-AFFIDAVIT stays Band B, sworn by an officer or designee (C108) |
    ```
  - Replacement:
    ```text
    | Seats and classes | Company seats (§33, §39). BET-14b: DC-LAB via the LIMS conduit, DC-SCHED as schedule-of-record, and DC-WO (with DC-DQ's CMMS requests) via `cmms-req`, conditional on OPEN-OWN-01 option (c) and OT/cyber review (FE-13; DR-X5-14). DC-NOM-AFFIDAVIT stays Band B, sworn by an officer or designee (C108) |
    ```
  - Exact anchor (`gen_partXI/beads_c.txt` lines 397–400, `bet14b` / `BD-272`):
    ```text
    @ bet14b | 3 | disp p_war05 | authority study | cond=pilot-write-lane id=272
    T BET-14b on the post-M2 pilot write lane: DC-LAB via the LIMS conduit, DC-SCHED as schedule-of-record (FE-13)
    A Activates only on a recorded, affirmative signed pilot write-lane clearance under OPEN-OWN-01 option (c) and an OT/cyber review (DR-X5-14); absent clearance is recorded as a scoped inactive lane. DC-LAB and DC-SCHED are tested separately against the admitted authority and applicability evidence; no A3/A4 outside FORL's ledger before M5.
    ```
  - Replacement:
    ```text
    @ bet14b | 3 | disp p_war05 | authority study | cond=pilot-write-lane id=272
    T BET-14b on the post-M2 pilot write lane: DC-LAB via the LIMS conduit, DC-SCHED as schedule-of-record, DC-WO and DC-DQ's CMMS requests via `cmms-req` (FE-13)
    A Activates only on a recorded, affirmative signed pilot write-lane clearance under OPEN-OWN-01 option (c) and an OT/cyber review (DR-X5-14); absent clearance is recorded as a scoped inactive lane. DC-LAB, DC-SCHED and DC-WO (`cmms-req`, incl. DC-DQ CMMS requests) are tested separately against the admitted authority and applicability evidence; no A3/A4 outside FORL's ledger before M5.
    ```

### FU-G2-08 (`R4-cc_J-06` + Lead Ruling 1, `01_part0_partI.md` §1.7) — *also in R4-G1 scope; verify `§0.8` pointer*
- **Target file:** `planning/plan_parts/01_part0_partI.md` (§1.7, line 365)
- **Exact anchor:**
  ```text
  | Expand FrankenSim's materials database | Siblings are read-only to this program | ADR-022: consume, never fork; `forl-refining-v1-*` packs through FrankenSim's own pack path; `UA-FORL-nn` asks include domain-general cards for FS's `seed-v1` | G-SUB-PACK; GATE-M3-MATDB; PK-10 (§54.8) | OPEN-OWN-02 and -04 gate FORL pack emission. FS owns upstream card acceptance (UA-FORL-29) |
  ```
- **Replacement (using `§0.8` per Lead Ruling 1, instead of `R4-cc_J-06`'s `§0.3.1`):**
  ```text
  | Expand FrankenSim's materials database | Siblings are owned elsewhere and keep moving; a fork would expand a copy, not FrankenSim, and would break the one-revision FS pin (why: §0.8, ADR-022) | ADR-022: consume, never fork; `forl-refining-v1-*` packs through FrankenSim's own pack path; `UA-FORL-nn` asks include domain-general cards for FS's `seed-v1` | G-SUB-PACK; GATE-M3-MATDB; PK-10 (§54.8) | OPEN-OWN-02 and -04 gate FORL pack emission. FS owns upstream card acceptance (UA-FORL-29). OPEN-OWN-15 attributes the no-fork premise |
  ```

### FU-G2-09 (`R4-cc_J-07` + Lead Ruling 6, simulation-skip guard ID disposition)
- **Target files:** `planning/plan_parts/13_partX.md` (§66.9), `planning/plan_parts/14_partXI.md` (`gen_partXI/`), and back-fill into `planning/plan_parts/09_partVI.md` (§43.1, §43.3, §43.4) if a new guard ID is minted.
- **Details:** `R4-cc_J-07` proposed minting `GRD-SG-SIM` (verified 0 collisions in a plan-wide grep of `COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md`). Per Lead Ruling 6, R4-G2 named the guard by function (`Simulation-skip guard`) in `09_partVI.md` §43.1, §43.3, and §43.4. In the final sweep, either:
  - **(a) No new ID (recommended under Lead Ruling 6):** keep it enforced under existing card guard `G-HELM-7` (scenario-set / `LossMatrix` provenance) + `FORL-REF-405` (feasibility witness) and drop the "(ID unassigned ...)" parenthetical in `09_partVI.md` §43.4; or
  - **(b) Mint `GRD-SG-SIM`:** add a `GRD-SG-SIM` row in `13_partX.md` §66.9 (M1, kind I, owner `forl-surface`), attach `gate=GRD-SG-SIM` to `BD-196` (or `BD-202`) in `gen_partXI/beads_b.txt` + §71.3 index so `check_gates.py` stays at 0 errors, and back-fill `GRD-SG-SIM` into `09_partVI.md` §43.1, §43.3, §43.4.

---

## 4. Lead Questions

1. **Simulation-skip guard ID (`R4-cc_J-07` vs Lead Ruling 6; `FU-G2-09`):** Should §43.4's new `Simulation-skip guard` stay un-minted as a sub-check under `G-HELM-7` + `FORL-REF-405` (zero new IDs, strictly matching Lead Ruling 6), or should the final sweep mint and register `GRD-SG-SIM` in `13_partX.md` §66.9 + `gen_partXI/`?
2. **`forl-contract::Obligation` dependency on `KnowledgeState` (`07_partIV.md` §29.7 vs `R4-cc_J-01`):** Placing `KnowledgeState` and `ChannelValue` in `forl-gym-contract` (K1) cleanly satisfies Lead Ruling 3 (`ActorPort` depends only on K/S0; `forl-plannermodel` has zero path to `forl-truth`) and matches R4-G3's concurrent edit. Note that `07_partIV.md` §29.7's `forl-contract::Obligation` (K1) also has a field `status: KnowledgeState` (and `owner_seat: SeatId`, `flags: NoAuthorityFlags`). Should `forl-contract` take a declared acyclic K1→K1 dependency on `forl-gym-contract` (and `forl-warrant` or S0 `forl-types` for `NoAuthorityFlags`) in §60.3, or should `KnowledgeState` eventually live in K0 `forl-claim` alongside `ClaimState`?

---

## 5. Check Outputs

### `cd planning/plan_parts && python3 assemble.py --check-only`

```text
01_part0_partI.md: 817 lines, 1 notes block(s)
02_partII.md: 1190 lines, 1 notes block(s)
03_partIII_a.md: 1330 lines, 1 notes block(s)
04_partIII_b.md: 1167 lines, 1 notes block(s)
05_partIII_c.md: 1318 lines, 1 notes block(s)
06_partIII_d.md: 1230 lines, 1 notes block(s)
07_partIV.md: 1578 lines, 1 notes block(s)
08_partV.md: 1856 lines, 1 notes block(s)
09_partVI.md: 1642 lines, 1 notes block(s)
10_partVII_appI.md: 2089 lines, 1 notes block(s)
11_partVIII.md: 675 lines, 1 notes block(s)
12_partIX.md: 1432 lines, 1 notes block(s)
13_partX.md: 1150 lines, 1 notes block(s)
14_partXI.md: 1624 lines, 1 notes block(s)
15_appendices.md: 1237 lines, 1 notes block(s)
appendix I: moved (374 lines) before Appendix J
renames: Docket→Gazette on 0 lines (10 lines kept for review); RightsSet→RightsLabel ×0
sections found 72; missing []; duplicates []; out-of-order []
appendices ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L']; missing []
parts ['# PART 0', '# PART I', '# PART II', '# PART III', '# PART IV', '# PART V', '# PART VI', '# PART VII', '# PART VIII', '# PART IX', '# PART X', '# PART XI']
total lines 20349, bytes 2063869
```

### Diff scope & stale-anchor check (`03`–`10` vs `.bak_pre_dref/*.pre_R4`)

- Changed diff lines per file (`diff -u .bak_pre_dref/<f>.pre_R4 <f> | grep -c '^[+-][^+-]'`):
  - `03_partIII_a.md`: 26
  - `04_partIII_b.md`: 7
  - `05_partIII_c.md`: 8
  - `06_partIII_d.md`: 11
  - `07_partIV.md`: 21
  - `08_partV.md`: 28
  - `09_partVI.md`: 39
  - `10_partVII_appI.md`: 0
- Stale-string audit across `03`–`10` (`gap_to_edge_q05`, `site: SiteId`, `pinned libm`, `Reliability: 4–6 yr`, `scored CapitalAllocator seat`, `CapitalAllocator seat (unscored)`, `does not move`, `§0.3.1`, `GRD-SG-SIM`, `KnowledgeState is forl-observe`, `Deps: plan, observe, opt`): **0 hits in assembled body text** (only two historical remarks inside `DRAFTER NOTES` blocks stripped by `assemble.py`).

---

## 6. Agreement Lists

### Wholeheartedly agree
- **`R4-cc_J-01`** (ADR-010 seam — moving `KnowledgeState`/`ChannelValue` to K-layer `forl-gym-contract` and dropping `forl-plannermodel → forl-observe` so "no path to `forl-truth`" is a genuine CI-verified closure property, not just a `compile_fail` name check).
- **`R4-agy_1-03`** (explicit S0 `forl-types` homes for `WoCriticality`, `SceFlags`, `MocTriggerId`, `ValuationPolicyRef` and concrete K1 `VerifiedEffect` in `forl-warrant`, closing an actual M1→M4 / K1→K4 layering defect).
- **`R4-agy_1-05`** (classifying all 22 `FixKind` variants in `registries/fix_routes.toml` so `INV-SG-7` is actually passable without inventing fake verbs for host/manifest remedies).
- **`R4-agy_1-06`** (completing `effect_prepare`'s `verbs.toml` refusal list for `INV-OWN-07` and generalizing `@{site}` to `@{scope}` for company-scoped seats).
- **`R4-agy_1-08`** (replacing non-canonical `site: SiteId` in `SeatSpec` with `scope: SeatScope`).
- **`R4-agy_1-10`**, **`R4-agy_1-13`**, **`R4-agy_1-15`** (removing stale `pinned libm`, aligning Reliability default season length to `6–10 yr`, and disambiguating `801`/`803`/`804` exit `3` vs `802` exit `7`).
- **`R4-cc_J-03`** & **`R4-cc_J-04`** (cleanly harmonizing FE-26's two-step M4 dev-lane / M5 battery-scored schedule with a single-home rationale in §32.1, and aligning FE-13's `BET-14b` class list and `BET-14a` falsifier).
- **`R4-cc_J-08`**, **`R4-cc_J-09`**, **`R4-cc_J-11`**, **`R4-cc_J-14`**, **`R4-cc_J-16`** (fixing the M0 `G-WAR-02` presence-ceremony contradiction, documenting why offsites/utilities are M1 L1 truth, clarifying §15.5's M0-present contaminant accounts, moving `INV-SG-1` to M0, and making integer largest-remainder carbon apportionment explicit in §13.3).

### Somewhat agree (adopted with refinements)
- **`R4-agy_1-01`** (the summation-by-parts bug at `r > 0` for unmargined physical/RIN stocks is a major, genuine correctness catch and every worked number verified to `1e-15`; however, the proposed parenthetical *"remains zero-drift under a martingale price"* is inaccurate because the financing-carry sum has nonzero negative expectation `x_j·P_j(0)·(D(H) − 1)` — only its *deviation from price-flat financing carry* is mean-zero under a martingale price, which we corrected in §37.8).
- **`R4-agy_1-07`** (the diagnosis and `ImpactBranch` structure are completely right, but `MoneyPerBbl` and `ReceiptRef` are not established plan types — replaced with `UsdPerBbl` and `Digest32`).
- **`R4-cc_J-06`** (fixing the `OPEN-OWN-15` contradiction is right, but its cross-reference `§0.3.1` needed updating to `§0.8` to match Lead Ruling 1).
- **`R4-cc_J-07`** (turning `"when the card says why"` into a typed `SimulationRecord` and checkable no-execution-effect rule is strong, but minting a new guard ID `GRD-SG-SIM` directly in Part VI conflicts with Lead Ruling 6; we implemented the full mechanism named by function and filed `FU-G2-09`).

### Disagree (superseded by Lead Ruling)
- **`R4-agy_1-09`'s `"(unscored)"` phrasing for M4 CapitalAllocator** (we agreed with the diagnosis that `"scored CapitalAllocator seat"` at M4 was stale, but disagreed with calling M4 `"unscored"` — superseded by Lead Ruling 5 and `R4-cc_J-03`'s clearer distinction between M4 **dev-lane scored** (`gate_eligible=false`) and M5 **battery-scored**).
