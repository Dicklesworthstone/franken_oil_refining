# Round 4 Plan Review — `agy_1` (Convergence & Round-3 Consistency Audit)

**Reviewer:** `agy_1` (Gemini)  
**Scope:** Whole assembled plan (`COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md`, 20,278 lines; all 15 source part files `planning/plan_parts/01_part0_partI.md`–`15_appendices.md`, 347 beads, 228 gates), reviewed fresh against `planning/PLAN_SPINE.md`, `planning/reviews/REVIEW_BRIEF.md`, and Round-3 dispositions (`R3_*_DISPOSITION.md`, `R3_SWEEP_01_11.md`).  
**Date:** 2026-11-28

---

## Convergence Assessment

**Verdict: Structurally converged — no architectural redesign or new feature tier is needed.**

Across all 15 parts (72 sections, Appendices A–L), the Round-3 additions integrate cleanly into the spine architecture and do not require reopening any binding decision, layer rule, or Round-3 disposition:

- **Programmatic checks pass with zero errors:** `assemble.py --check-only` (72 sections, Appendices A–L, 20,278 lines), `check_beads.py` (347 beads, 1,024 edges, 0 duplicates, 0 cycles, 0 unknown dependencies, 0 backward-phase edges), and `check_gates.py` (228 registered gates, 30 aliases, 224 index entries, 284 `gate=` keys, 0 errors/warnings).
- **All Round-3 arithmetic recomputes cleanly:** Capital power (`γ = 1/1.08`, `t = 0..14`: `δ = $462.21M`, `σ(ρ=0) = $753.77M`, `σ(ρ=0.7) = $1,583.13M`; `N_dev = 20.87 / 92.08`, `N_flag = 39.57 / 174.56`), 2026 RFS Set 2 nested cost (`1,106,700 RINs/day`, `$100.99M/365d` per `$0.25/RIN`, `$12.432714/bbl`), LIFO/LCM known answers (`$60.0M` reserve, `$38.0M` LCM, `$12.0M` liquidation charge, `$12.6M` tax deferral, `$272.0M` oldest-first plant, `$66.0M` base-cost increment plant), `G-TA-01` (`70 kb/d × 40 d × $3–5/bbl = $8.4–14M`), and IW-07 giveaway power (`0.69–1.72` / `1.30–3.26` refinery-years).
- **All major Round-3 capabilities are architecturally sound:** the entrant `arena` cluster and out-of-process wake bridge, `LedgerMovementEvent` (`Custody` vs `Internal`), `SeatScope::Company` shared crude/product desks and `plan_solve --scope company`, `forl-warrant` effect-content classification, regime-stratified Capital contrasts, and all 13 new gates (`G-GYM-11/12`, `G-CVC-02`, `G-TANK-05/06`, `G-SG-09/10`, `G-REG-05/06`, `G-ACC-02`, `G-TA-01/02`, `G-M5-W2`).

**Remaining work to reach steady state:** Zero `critical` defects; **15 targeted, bounded integration fixes** (5 `high`, 7 `medium`, 3 `low`). Every `high` item is a concrete Round-3 reconciliation, CI-lint, crate-closure, or exit-inventory omission that would otherwise block an implementing agent on day one. Once these 15 patches are applied, the plan is at steady state and ready for execution.

---

## Summary Table

| ID | Severity | Category | Target | Summary |
|---|---|---|---|---|
| `R4-agy_1-01` | high | correctness | `08_partV.md` §37.8; `14_partXI.md` `BD-164`; `15_appendices.md` App. F.3 | `(37.4)/(37.5)` constant-position zero-skill claim fails at `r > 0` for unmargined physical/RIN inventory (exact summation-by-parts residual is discounted MTM financing carry `−$6.15M`, not `$0`) |
| `R4-agy_1-02` | high | consistency | `14_partXI.md` §70.17 & `BD-213` (`gen_partXI/beads_b.txt`, `gen.py`) | Three new R3 M1 gates (`G-TANK-05`, `G-SG-09`, `G-SG-10`) are omitted from `BD-213`'s direct deps and therefore absent from §70.17's generated M1 exit inventory |
| `R4-agy_1-03` | high | architecture | `05_partIII_c.md` §20.5, §21.9; `09_partVI.md` §44.3; `12_partIX.md` §60.3 | `forl-warrant` (K1, M1) effect-content classifier depends on types declared in M4 `forl-integrity` (K4); `forl-tankage` (K2) uses `ValuationPolicyRef` with no S0 home |
| `R4-agy_1-04` | high | architecture | `12_partIX.md` §60.3; `14_partXI.md` `BD-127` (`gen_partXI/beads_b.txt`) | `forl-plan` (K3) crate deps and `BD-127` omit `forl-contract`, `forl-rulebook` (needed for mandatory `(29.1)` netbacks and Gazette window editions) and `forl-unitops` (`ConstraintPassport`); `forl-contract` row omits `rulebook` |
| `R4-agy_1-05` | high | correctness | `09_partVI.md` §41.11 (`INV-SG-7`); `12_partIX.md` §60.9 (`FixKind`) | `INV-SG-7` fails on any `FixKind` not mapped to a verb or `HumanAct`, which is unpassable as written for non-verb host/manifest/admin remedies (`UseAttestedOsEntropy`, `UseAdmittedPin`, `DeclareIntegralPeriod`, etc.) |
| `R4-agy_1-06` | medium | consistency | `09_partVI.md` §41.3 (`effect_prepare` row) | `effect_prepare` `verbs.toml` row violates `INV-OWN-07` by omitting R3's `302` (`class_misdeclared`), `214`, `215`, `411`, and other `check()` codes (`301, 309, 310, 312, 813, 852`), and hard-codes `@{site}` scope |
| `R4-agy_1-07` | medium | correctness | `07_partIV.md` §28.10 (`ImpactTest` struct) | `ImpactTest` still carries the retired unsigned `gap_to_edge_q05` field that `R3-cod_1-17` replaced in §28.7 (`IMP-1`) with signed per-season slack / bounded-impact branch witness |
| `R4-agy_1-08` | medium | consistency | `08_partV.md` §35.3 (`SeatSpec`); `12_partIX.md` §60.3 | `SeatSpec` uses non-optional, non-canonical `site: SiteId`, incompatible with `SeatScope::Company` (`R3-cc_C-05`) and canonical `SiteUid` |
| `R4-agy_1-09` | medium | consistency | `07_partIV.md` §32.8; `15_appendices.md` App. C.5 (FE-26) | Stale `"scored CapitalAllocator"` at M4 contradicts R3's settled M4-unscored / M5-scored schedule (`08_partV.md` §35.12, `14_partXI.md` §70.1/§70.9/`BD-264`/`BD-346`) |
| `R4-agy_1-10` | medium | consistency | `04_partIII_b.md` §16.7 (`INV-PS-04`) | `INV-PS-04` still specifies `"a pinned libm [U crate]"`, contradicting `12_partIX.md` §60.5 (`check-libm`), §61.1, and §61.5 (`fs-math` strict `det`; platform `libm` banned in C0/C1) |
| `R4-agy_1-11` | medium | consistency | `14_partXI.md` §70.1, §70.8, §71.3, `WP-M1-12`/`WP-M3-01`/`WP-M5-01` (`gen_partXI/`) | R3 sync typos/omissions in Part XI tables: literal duplicate `"G-ACC-01/02 and G-ACC-02"`, `G-ACC-02` omitted from §70.8 & `WP-M3-01`, `G-SG-09/10` omitted from `WP-M1-12`, `G-M5-W2` omitted from `WP-M5-01` |
| `R4-agy_1-12` | medium | consistency | `14_partXI.md` `BD-343` (`gen_partXI/beads_b.txt`) | `BD-343` (`G-SG-10` entrant dev lane) omits `BD-344` (out-of-process wake bridge) as a prerequisite even though `season_run` delivers entrant wakes via §40.6's wake bridge |
| `R4-agy_1-13` | low | consistency | `06_partIII_d.md` §25.1 | Reliability season default stated as `4–6 yr`, contradicting `6–10 yr` default (`4–6 yr` only after FE-21's four checks) in `01_part0_partI.md` and `08_partV.md` §39.2 |
| `R4-agy_1-14` | low | consistency | `15_appendices.md` App. D.1 (`IW-23`), App. K.4 (`L11`) | `IW-23` still listed as `M1–M2` after R3 moved `BD-314` to `M4`; `L11` cites `DR-08 (App. E)` instead of `App. C` |
| `R4-agy_1-15` | low | clarity | `07_partIV.md` §28.11 | `FORL-REF-801 price_taker_inadmissible, -802 replay_on_leaderboard (exit 7)` ambiguously attaches exit 7 to `801` (which exits 3 per §60.9) |

---

## Proposals

### `R4-agy_1-01` — Reconcile `(37.4)/(37.5)` `exposure_pnl` exact summation-by-parts residual at `r > 0` for unmargined physical and RIN inventory

- **Target:**
  - `planning/plan_parts/08_partV.md`, §37.8 ("The Goodhart alarm on exposure", anchor: `A constant excess position with only a price move contributes`)
  - `planning/plan_parts/14_partXI.md`, §72.7 `BD-164` (generated from `gen_partXI/beads_b.txt`, anchor: `On a constant-position seeded case, reconcile the physical and RIN mark-to-market`)
  - `planning/plan_parts/15_appendices.md`, Appendix F.3 (anchor: `Constant-position price moves enter exposure through (37.4).`)
- **Category:** `correctness`
- **Severity:** `high`
- **Rationale:**
  Under `(37.1)` (telescoping score) and `(37.4)` (`E = Σ_j Σ_{d=1..N} D(t_d)·x_j(t_{d−1})·(P_j(t_d) − P_j(t_{d−1}))`), exact summation by parts on any position path `x_j(t)` with mark-to-market trades gives two different identities depending on whether the instrument settles variation margin daily:
  1. **Daily-variation-margined hedges (M2+):** Daily cash flow is `c_d = x_{d−1}·(P_d − P_{d−1})` with `V(s_0) = V(s_H) = 0`, so `Δ_season = Σ_d D(t_d)·x_{d−1}·(P_d − P_{d−1}) = E`, leaving `Δ_season − E = 0` identically for any `r ≥ 0`.
  2. **Unmargined physical stocks and RIN lots (M1+):** No variation-margin cash moves on day `d`; terminal value is discounted at `D(H)`. Summation by parts gives the exact algebraic identity (net of spreads, storage, and shortage):
     `Δ_season = E + Σ_j Σ_{d=1..N} x_j(t_{d−1})·P_j(t_{d−1})·(D(t_d) − D(t_{d−1}))`.
     The second term is the exact discounted mark-to-market financing carry on the held excess inventory. It equals **zero if and only if `r = 0` (`D ≡ 1`)**.

  At `r = 0.08`, `H = 1 yr`, `x = 1.0 MMbbl` constant physical length with a day-1 price jump `$64 → $80` and zero trades:
  - `Δ_season = D(1)·$80M − $64M = +$9.8493M`,
  - `E = D(1/365)·$16M = +$15.9965M`,
  - `Δ_season − E = −$6.1472M` (not `$0`, and `−$1.2266M` below the price-flat financing carry `−$4.9206M` because `(37.4)` discounts an unrealized day-1 gain at `D(t_1) ≈ 0.9998` while `(37.1)` discounts terminal value at `D(H) ≈ 0.9231`).
  - Conversely, on a day-1 crash `$80 → $64`, `Δ_season − E = −$4.9241M` vs price-flat carry `−$6.1507M` (`+$1.2266M` relative to price-flat carry).

  Keeping `(37.4)` is still the right design choice: it is 100% independent of lot-accounting methods (preserving §31.1 accounting-policy neutrality), has zero conditional expectation under a martingale price process, and reduces pathwise variance on 1 MMbbl (`σ_P = $16/bbl`, `r = 0.08`, `H = 1 yr`) by ~20× (carry-leak SD `≈ $0.74M/yr` vs `$16M/yr` unhedged). However, as literally written, §37.8 item 1 (*"A constant excess position with only a price move contributes its full mark-to-market to E and zero to skill"*) **cannot pass at `r > 0`** on M1 physical/RIN inventory. An implementing agent building `BD-164` at `r = 0.08` will fail ledger reconciliation by `$6.15M` unless the exact identity is stated and the zero-skill fixture is pinned to `r = 0` (or daily-margined hedges at `r > 0`) while the `r > 0` unmargined fixture reconciles `Δ − E` to the closed-form financing-carry term.

- **Proposed change (`planning/plan_parts/08_partV.md`):**
```diff
   first-tick spread on a purchase or sale stays in the score, so a
   discount captured on a cargo counts. Only later price moves on the excess position go to E. Storage, financing
-  carry and shortage terms stay in the score. E has mean zero if the common exogenous marked price has zero
+  carry and shortage terms stay in the score. By exact summation by parts on zero-spread paths, daily-variation-margined
+  hedges satisfy Δ_season − E = 0 at any r, whereas unmargined physical and RIN stocks satisfy
+  Δ_season − E = Σ_j Σ_{d=1..N} x_j(t_{d−1})·P_j(t_{d−1})·(D(t_d) − D(t_{d−1})) (discounted mark-to-market financing
+  carry, which is zero iff r = 0 and remains zero-drift under a martingale price). E has mean zero if the common exogenous marked price has zero
   conditional drift and the starting positions are predictable. This subtraction preserves expected Δ when the
```
```diff
   1. Before sealing, fix the feasible uninformed policy, the matched exposure and the cost and carry treatment, and
      check (37.4)–(37.5) by ledger reconciliation. A constant excess position with only a price move contributes
-     its full mark-to-market to E and zero to skill. A separate price-flat fixture checks that execution spread and
+     its full mark-to-market to E and zero to skill at r = 0 (and at any r for daily-variation-margined hedges); at
+     r > 0 an unmargined physical or RIN position reconciles Δ − E to the exact discounted mark-to-market financing
+     carry Σ_d x_{d−1}·P_{d−1}·(D(t_d) − D(t_{d−1})) above. A separate price-flat fixture checks that execution spread and
      carry still enter skill. Run both on FOIL-7's M1 physical levers and add the later RIN and hedge fixtures as
      their classes enter (§36.8).
```

- **Proposed change (`planning/plan_parts/14_partXI.md`, regenerated via `gen_partXI/beads_b.txt` `iw06`):**
```diff
-| BD-164 | 1 | IW-06 pool typing in scoring; value-at-stake shown as a HYPOTHESIS prior only (ADR-021) | BD-163, BD-159 | Compute exposure (37.4) and rank only the skill column (37.5). On a constant-position seeded case, reconcile the physical and RIN mark-to-market by dimension; Δ equals skill + exposure + regime residual exactly. Run the uninformed excess-length and planted predictable-price arms of §37.8, preserving the FOIL-7 sign gate. Value-at-stake remains a HYPOTHESIS prior. | e2e |
+| BD-164 | 1 | IW-06 pool typing in scoring; value-at-stake shown as a HYPOTHESIS prior only (ADR-021) | BD-163, BD-159 | Compute exposure (37.4) and rank only the skill column (37.5). On a constant-position seeded case, reconcile physical and RIN mark-to-market by dimension: zero skill residual at r = 0 (and at any r on daily-margined hedges when M2 hedges enter) and exact reconciliation of Δ − E to the §37.8 discounted mark-to-market financing-carry sum at r > 0; Δ equals skill + exposure + regime residual exactly. Run the uninformed excess-length and planted predictable-price arms of §37.8, preserving the FOIL-7 sign gate. Value-at-stake remains a HYPOTHESIS prior. | e2e |
```

- **Proposed change (`planning/plan_parts/15_appendices.md`):**
```diff
 read, and §37.7 determines admissibility. The board ranks the skill contrast in (37.5). Constant-position price
-moves enter exposure through (37.4). For Capital, skill averages the exposure-adjusted paired decision over sealed
+moves enter exposure through (37.4), leaving zero skill residual at r = 0 (and at any r for daily-margined hedges) and the exact §37.8 discounted financing-carry sum for unmargined physical/RIN stocks at r > 0. For Capital, skill averages the exposure-adjusted paired decision over sealed
 regime strata; the realized-path residual enters the windfall column (§37.8).
```

---

### `R4-agy_1-02` — Wire `BD-341` (`G-TANK-05`), `BD-339` (`G-SG-09`), and `BD-343` (`G-SG-10`) into `BD-213` so §70.17's generated M1 exit inventory includes all M1 exit gates

- **Target:** `planning/plan_parts/14_partXI.md`, §70.17 ("Exit inventories (generated)") and §72.7 `BD-213` (generated from `gen_partXI/beads_b.txt` `m1exit` and `gen_partXI/gen.py`)
- **Category:** `consistency`
- **Severity:** `high`
- **Rationale:**
  `14_partXI.md` §70.5 explicitly lists `G-CVC-02, G-GYM-12, G-TANK-05/06, G-REG-05/06 and G-SG-09/10` as M1 exit gates. In Round 3, `R3_G_D_DISPOSITION.md` (item 14.7) assumed that adding `gate=` keys to `BD-341`, `BD-339`, and `BD-343` automatically populated §70.17. In fact, `gen_partXI/gen.py` populates §71.3's Gate Index from `gate=` keys, but populates **§70.17's Exit inventories strictly from each exit bead's direct dependencies**.
  
  Audit of every phase exit (`WK0` through `M6`) shows that `BD-341` (`G-TANK-05`), `BD-339` (`G-SG-09`), and `BD-343` (`G-SG-10`) are the **only three** gate-producing beads in the entire 347-bead graph absent from their phase exit's direct dependencies (they are only transitively reachable via `BD-169`, `BD-202`, and `BD-201`). Adding `coa`, `seatverbs`, and `entrant` directly to `m1exit` (`BD-213`) adds zero cycles, brings §70.17 into exact agreement with §70.5, and adding an invariant check in `gen_partXI/gen.py` (every `gate=` bead in phase `P` must be a direct dep or `obs` of phase `P`'s exit bead) prevents recurrence.

- **Proposed change (`planning/plan_parts/14_partXI.md`, regenerated by adding `coa entrant seatverbs` to `m1exit` in `gen_partXI/beads_b.txt` and adding the direct-dep check in `gen_partXI/gen.py`):**
```diff
 | BD-125 | `forl-ledger`: C0 journal and hydrocarbon subledger (unscored at M1) | Pass, with its §66 record or acceptance evidence |
 | BD-139 | `forl-rulebook`: `RuleEdition`, programs, RVO and RIN arithmetic | Pass, with its §66 record or acceptance evidence |
+| BD-341 | G-TANK-05 CoA state machine, 403, OffSpecCase and HA-COA-RELEASE | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
+| BD-343 | Researcher/Entrant verbs and G-SG-10 dev fixture | Pass, with its §66 record or acceptance evidence |
+| BD-339 | R2 seat verbs, company crude allocation scope and INV-SG-7 | Pass, with its §66 record or acceptance evidence |
```
```diff
-| BD-213 | 0 | M1 exit review | BD-104, BD-187, BD-202, BD-177, BD-193, BD-192, BD-170, BD-169, BD-171, BD-172, BD-152, BD-153, BD-122, BD-154, BD-155, BD-156, BD-130, BD-206, BD-212, BD-136, BD-175, BD-157, BD-173, BD-137, BD-145, BD-203, BD-204, BD-205, BD-110, BD-194, BD-178, BD-182, BD-132, BD-195, BD-207, BD-208, BD-126, BD-151, BD-327, BD-298, BD-326, BD-299, BD-300, BD-301, BD-302, BD-303, BD-304, BD-305, BD-306, BD-307, BD-308, BD-309, BD-310, BD-311, BD-318, BD-319, BD-320, BD-321, BD-322, BD-324, BD-158, BD-174, BD-168, BD-201, BD-185, BD-340, BD-191, BD-125, BD-139 | Gate, BET and KILL records for every M1 row of §70.5; WIP and watch-list re-check; DR-10 cost carried into the M2′ scope; owner-packet status. Missing records keep M1 open. Each admitted gate arm publishes a registry-bound verdict. Readout or scoped dispositions carry the exact withheld claims and follow-up; exact core predicates such as clock order keep the affected battery ineligible. | gate human wip |
+| BD-213 | 0 | M1 exit review | BD-104, BD-187, BD-202, BD-177, BD-193, BD-192, BD-170, BD-169, BD-171, BD-172, BD-152, BD-153, BD-122, BD-154, BD-155, BD-156, BD-130, BD-206, BD-212, BD-136, BD-175, BD-157, BD-173, BD-137, BD-145, BD-203, BD-204, BD-205, BD-110, BD-194, BD-178, BD-182, BD-132, BD-195, BD-207, BD-208, BD-126, BD-151, BD-327, BD-298, BD-326, BD-299, BD-300, BD-301, BD-302, BD-303, BD-304, BD-305, BD-306, BD-307, BD-308, BD-309, BD-310, BD-311, BD-318, BD-319, BD-320, BD-321, BD-322, BD-324, BD-158, BD-174, BD-168, BD-201, BD-185, BD-340, BD-191, BD-125, BD-139, BD-341, BD-343, BD-339 | Gate, BET and KILL records for every M1 row of §70.5; WIP and watch-list re-check; DR-10 cost carried into the M2′ scope; owner-packet status. Missing records keep M1 open. Each admitted gate arm publishes a registry-bound verdict. Readout or scoped dispositions carry the exact withheld claims and follow-up; exact core predicates such as clock order keep the affected battery ineligible. | gate human wip |
```

---

### `R4-agy_1-03` — Give `WoCriticality`, `SceFlags`, `MocTriggerId`, `ValuationPolicyRef`, and `VerifiedEffect` explicit S0/K1 crate homes so M1 `forl-warrant` and `forl-tankage` preserve L-1 and phase closure

- **Target:**
  - `planning/plan_parts/05_partIII_c.md`, §20.5 (anchor: `valuation_ref: ValuationPolicyRef`) and §21.9 (anchor: `pub enum WoCriticality`)
  - `planning/plan_parts/09_partVI.md`, §44.3 (anchor: `// VerifiedEffect is the K-layer typed payload`)
  - `planning/plan_parts/12_partIX.md`, §60.3 (anchor: `| forl-types | S0 |` and `| forl-warrant | K |`)
- **Category:** `architecture`
- **Severity:** `high`
- **Rationale:**
  Two Round-3 additions introduce cross-tier / cross-phase type dependencies without declaring an S0/K1 home:
  1. `R3-cc_B-03` requires `forl-warrant::check()` (tier K1, M1; deps `types, registry, claim`) to classify maintenance/deferral effects at M1 using `VerifiedEffect`, `WoCriticality`, `SceFlags`, and `MocTriggerId`. Yet `WoCriticality`, `SceFlags`, and `MocTriggerId` appear only in §21.9 (`forl-integrity`, tier K4, **M4**), and `VerifiedEffect` is described only in a one-line comment in §44.3 with no struct fields. Under `L-1` (§60.5) and §60.4 phase closure, M1 K1 `forl-warrant` cannot depend on M4 K4 `forl-integrity`.
  2. `R3-cc_A-03` added `valuation_ref: ValuationPolicyRef` to `InternalMovementEvent` in `forl-tankage` (tier K2), while `forl-ledger` (tier K3) depends on `forl-tankage` (not vice versa). `ValuationPolicyRef` has no declared home crate anywhere in the plan.

  Homing the pure ID/enum descriptors (`WoCriticality`, `SceFlags`, `MocTriggerId`, `ValuationPolicyRef`) in `forl-types` (S0, WK0) and defining `VerifiedEffect` concretely in `forl-warrant` (K1, M0/M1) satisfies `L-1`, `L-2`, and §60.4 cleanly across all phases.

- **Proposed change (`planning/plan_parts/12_partIX.md`):**
```diff
-| forl-types | S0 | Piperack | ID newtypes (including `RegionId`), canonical codec, `Digest32`; **`SimTimeNs`**, `SimDurationNs`, `UtcInstant`, `QuadTemporalStamp`, **`AccessClass`**, `ClockDecl`, `ClockPeriod`; `WorldIndex` keys; **`RightsLabel`** (single home §28.10: tenant, wall, licence-obligation and source ids, catalogue-free `union`; lead ruling, R1); `RefusalCode`; **`WorkMeter`** | — | **fs-blake3 (pin)** | WK0 | 8–12 |
+| forl-types | S0 | Piperack | ID newtypes (including `RegionId`, `MocTriggerId`, `ValuationPolicyRef`), `SeatScope`, `WoCriticality`, `SceFlags`, canonical codec, `Digest32`; **`SimTimeNs`**, `SimDurationNs`, `UtcInstant`, `QuadTemporalStamp`, **`AccessClass`**, `ClockDecl`, `ClockPeriod`; `WorldIndex` keys; **`RightsLabel`** (single home §28.10: tenant, wall, licence-obligation and source ids, catalogue-free `union`; lead ruling, R1); `RefusalCode`; **`WorkMeter`** | — | **fs-blake3 (pin)** | WK0 | 8–12 |
```
```diff
-| forl-warrant | K | Warrant | `DecisionClass` … `check()`, `NoAuthorityFlags`; grant conduct from S0 tenant/region registry rows; effect-content classifier | types, registry, claim | FD-21 (public verification only) | **M0 (invariants); M1 full** | 4–6 |
+| forl-warrant | K | Warrant | `DecisionClass`, `VerifiedEffect` … `check()`, `NoAuthorityFlags`; grant conduct from S0 tenant/region registry rows; effect-content classifier | types, registry, claim | FD-21 (public verification only) | **M0 (invariants); M1 full** | 4–6 |
```

- **Proposed change (`planning/plan_parts/05_partIII_c.md`):**
```diff
-    valuation_ref: ValuationPolicyRef,   // §31 standard cost or transfer price; preserves legal-owner title shares
+    valuation_ref: ValuationPolicyRef,   // S0 ID newtype (forl-types); resolves to §31 standard cost or transfer price; preserves legal-owner title shares
```
```diff
-pub enum WoCriticality { Routine, PsmMi, SafetyCritical, IndependentLayer /* relief, SIS proof test: Band A */ }
+// `WoCriticality`, `SceFlags` and `MocTriggerId` live in `forl-types` (S0) so M1 K1 `forl-warrant` and M4 K4
+// `forl-integrity` share them without a backward tier or phase edge (§44.3, §60.3).
+pub enum WoCriticality { Routine, PsmMi, SafetyCritical, IndependentLayer /* relief, SIS proof test: Band A */ }
```

- **Proposed change (`planning/plan_parts/09_partVI.md`):**
```diff
-// VerifiedEffect is the K-layer typed payload plus register facts, bound to payload_digest and register revision.
+// VerifiedEffect lives in forl-warrant (K1); register descriptors (WoCriticality, SceFlags, MocTriggerId) live in forl-types (S0).
+pub struct VerifiedEffect { pub payload_digest: Digest32, pub register_rev: Digest32, pub kind: EffectKind,
+    pub criticality: Option<WoCriticality>, pub sce_flags: SceFlags, pub due: Option<SimTimeNs>,
+    pub proposed_at: Option<SimTimeNs>, pub moc_triggers: Vec<MocTriggerId>, pub target_kind: TargetKind }
```

---

### `R4-agy_1-04` — Update `forl-plan` and `forl-contract` crate dependencies in §60.3 and `BD-127` for mandatory `(29.1)` netbacks, Gazette window editions, and `ConstraintPassport`s

- **Target:**
  - `planning/plan_parts/12_partIX.md`, §60.2 & §60.3 (anchor: `| forl-plan | K | Slate |` and `| forl-contract | K | Netback |`)
  - `planning/plan_parts/14_partXI.md`, §72.7 `BD-127` (generated from `gen_partXI/beads_b.txt` `plan`, anchor: `| BD-127 | 0 |`)
- **Category:** `architecture`
- **Severity:** `high`
- **Rationale:**
  Three cross-part mismatches remain between Parts III/IV/XI and §60.3's crate table:
  1. `R3-cc_A-01` mandated that `forl-plan` prices every product sale column at Netback's `(29.1)` netbacks (`forl-contract`, K1, M1) with Gazette window-valid program editions (`forl-rulebook`, K1, M1), and §26.3 binds every constraint to a `ConstraintPassport` (`forl-unitops`, K3, M1). Yet §60.3 lists `forl-plan`'s FORL deps as `basis, qty, claim` only, and `BD-127` (`WP-M1-04`) depends only on `BD-052, BD-043, BD-046` (missing `BD-138` `contract`, `BD-139` `rulebook`, and `BD-111` `unitops`).
  2. `BD-138` (`forl-contract`) already depends on `BD-139` (`forl-rulebook`), yet §60.3 lists `forl-contract` deps as `types, qty, claim` without `rulebook` (needed for `(29.1)` RVO/LCFS/CFR terms).
  3. All three edges are cycle-free (`forl-unitops` does not depend on `forl-plan`; `forl-rulebook` does not depend on `forl-contract`), stay inside M1, and satisfy `L-1` (declared acyclic same-tier edges K1→K1 `contract → rulebook` and K3→K3 `plan → unitops`, plus down-tier K3→K1 `plan → contract, rulebook`). Verified zero cycles in the bead graph when adding `contract rulebook unitops` to `plan` (`BD-127`).

- **Proposed change (`planning/plan_parts/12_partIX.md`):**
```diff
-| forl-plan | K | Slate | formulations; three-gap `PlanCertificate`; `Solve` | basis, qty, claim | — | M1 | 10–16 |
+| forl-plan | K | Slate | formulations; three-gap `PlanCertificate`; `Solve`; `(29.1)` netback product columns and `ConstraintPassport` bindings | basis, qty, claim, contract, rulebook, unitops (declared acyclic K3→K3) | — | M1 | 10–16 |
```
```diff
-| forl-contract | K | Netback | `ContractId`, `PartyId`, `PricingFormula`, obligations | types, qty, claim | — | M1 | 8–12 |
+| forl-contract | K | Netback | `ContractId`, `PartyId`, `PricingFormula`, `(29.1)` netbacks, obligations | types, qty, claim, rulebook (declared acyclic K1→K1) | — | M1 | 8–12 |
```

- **Proposed change (`planning/plan_parts/14_partXI.md`, regenerated by changing `plan`'s deps in `gen_partXI/beads_b.txt` to `basis qty claim contract rulebook unitops`):**
```diff
-| BD-127 | 0 | `forl-plan`: formulations, three-gap `PlanCertificate`, `Solve` | BD-052, BD-043, BD-046 | A certificate states primal, dual and model gaps; a plan read after its inputs changed refuses 934 (exit 6). | e2e refusal |
+| BD-127 | 0 | `forl-plan`: formulations, three-gap `PlanCertificate`, `Solve` | BD-052, BD-043, BD-046, BD-138, BD-139, BD-111 | A certificate states primal, dual and model gaps; product sale columns price at `(29.1)` netbacks with window-valid program editions and bind `ConstraintPassport`s; a plan read after its inputs changed refuses 934 (exit 6). | e2e refusal |
```

---

### `R4-agy_1-05` — Make `INV-SG-7`'s `FixKind` completeness lint passable by separating executable verb/`HumanAct` routes from caller-arg retries and host/manifest remedies

- **Target:**
  - `planning/plan_parts/12_partIX.md`, §60.9 (anchor: `Every FixKind variant maps in verbs.toml to at least one verb or HumanAct`)
  - `planning/plan_parts/09_partVI.md`, §41.11 (`INV-SG-7`, anchor: `every FixKind variant and every refusal row's fix resolves to a registered verb or a HumanAct`)
- **Category:** `correctness`
- **Severity:** `high`
- **Rationale:**
  `R3-cc_C-01` added a strict lint requirement in `12_partIX.md` §60.9 and `09_partVI.md` §41.11 (`INV-SG-7`): *"Every `FixKind` variant maps in `verbs.toml` to at least one verb or `HumanAct` ... INV-SG-7 fails on an unmapped variant."*
  
  However, `FixKind` (§60.9) has 22 variants, and at least 8 of them are host-environment, lockfile, manifest, or card-authoring remedies that have **no** corresponding verb in `verbs.toml` and **no** `HumanAct` in `human_acts.toml`:
  - `UseAttestedOsEntropy` (719: host OS RNG / confirmation environment config),
  - `UseAdmittedPin` (901: stack lockfile pin),
  - `RerunOnAdmittedCatalogue` (915: matdb/source manifest pin),
  - `DeclareIntegralPeriod` (109: `ClockDecl` manifest edit),
  - `DeclarePrecedence` (944: event-ordering rule declaration),
  - `FixBasisMap` (104: basis-map card fix),
  - `SourceBinaryInteraction` (927: BIP source row in `matdb` manifest),
  - `ObtainRights` (508/509/512: licensing / rights-catalogue clearance).
  
  Meanwhile, `09_partVI.md` §41.8 explicitly models `RefusalPayload::fix` as `Fix = Verb(ActionCall) | HumanAct{act, role} | None{why}` — explicitly allowing `None{why}` for non-verb remedies — yet §60.9 and `INV-SG-7` never connect `FixKind` to `Fix` and forbid `None{why}` at lint time. As literally written, `INV-SG-7` (`BD-339`, `G-SG-09`) **cannot pass** unless either eight bogus verbs are invented or the lint explicitly classifies every `FixKind` route in a registry table (`Verb | HumanAct | RetryRefusingVerb | HostOrManifestRemediation(Fix::None)`), verifying that every `Verb`/`HumanAct` route resolves in `verbs.toml`/`human_acts.toml` and every agent-actionable workflow refusal maps to an executable verb or `HumanAct`.

- **Proposed change (`planning/plan_parts/12_partIX.md`):**
```diff
-Every `FixKind` variant maps in `verbs.toml` to at least one verb or `HumanAct` (`RegisterStudy` → `study_declare`;
-705 → `confirm_commit`; 713 → `entrant_register --training-cutoff`). INV-SG-7 fails on an unmapped variant (R3-cc_C-01).
+Every `FixKind` variant has an explicit route in `registries/fix_routes.toml` classifying it as (a) a registered verb
+in `verbs.toml` (e.g. `OpenReconCase` → `investigate_open`, `RegisterStudy` → `study_declare`, `ObtainGrant` →
+`grant sign`, `ReplanAfter` → `sitrep`/`state_query`, `AddMeasurement` → `effect_prepare --class DC-LAB`; row overrides
+705 → `confirm_commit`, 713 → `entrant_register --training-cutoff`), (b) a `HumanAct` in `human_acts.toml`, (c) a
+typed parameter-retry of the refusing verb (`SupplyInput`, `NarrowDomain`, `RaiseWorkBudget`, `Reanchor`,
+`NarrowClaim`, `ResolveEffectFirst`, `AttachAdmissibleClaimOrRemoveDecisiveness`, `ResolveOrAcknowledgeGap`), or (d)
+an explicit `Fix::None { why }` / `Admin` host-or-manifest remedy (`UseAttestedOsEntropy`, `UseAdmittedPin`,
+`RerunOnAdmittedCatalogue`, `DeclareIntegralPeriod`, `DeclarePrecedence`, `FixBasisMap`, `SourceBinaryInteraction`,
+`ObtainRights`). INV-SG-7 fails on any unrouted `FixKind`, any dangling verb/`HumanAct` target, or any agent-workflow
+refusal routed to `Fix::None` when a surface verb exists (R3-cc_C-01).
```

- **Proposed change (`planning/plan_parts/09_partVI.md`):**
```diff
-| INV-SG-7 (new, R2-agy_1-02; extended R3-cc_C-01) | **Surface completeness.** A CI lint over `verbs.toml`, `decision_classes.toml` and §35.2's seat registry: every Part I §1.8 domain and every seat active in phase M has ≥ 1 reachable `observe` facet (`state_query --domain …` or a dedicated read verb, inside its walls) and ≥ 1 reachable `prepare` verb; every quarantined import is inspectable (`claim_list --quarantined`); every non-seat role active in phase M (`analyst` from M0, `entrant` from M1) has its §41.7 bundle and a reachable verb for each step of its workflow; every `FixKind` variant and every refusal row's `fix` resolves to a registered verb or a `HumanAct`. G-SG-09 (§66.9; BD-339) runs the R2 seat verbs through their typed engines and fails an active seat without an observe or prepare route | M1 |
+| INV-SG-7 (new, R2-agy_1-02; extended R3-cc_C-01) | **Surface completeness.** A CI lint over `verbs.toml`, `decision_classes.toml`, `fix_routes.toml` and §35.2's seat registry: every Part I §1.8 domain and every seat active in phase M has ≥ 1 reachable `observe` facet (`state_query --domain …` or a dedicated read verb, inside its walls) and ≥ 1 reachable `prepare` verb; every quarantined import is inspectable (`claim_list --quarantined`); every non-seat role active in phase M (`analyst` from M0, `entrant` from M1) has its §41.7 bundle and a reachable verb for each step of its workflow; every `FixKind` variant is routed in `fix_routes.toml` (§60.9) and every verb or `HumanAct` route resolves in `verbs.toml` or `human_acts.toml` (only declared host/manifest remedies may emit `Fix::None { why }`). G-SG-09 (§66.9; BD-339) runs the R2 seat verbs through their typed engines and fails an active seat without an observe or prepare route | M1 |
```

---

### `R4-agy_1-06` — Complete `effect_prepare`'s `verbs.toml` refusal set (including R3's `302`, `214`, `215`, `411`) and allow company-scoped seats

- **Target:** `planning/plan_parts/09_partVI.md`, §41.3 (`effect_prepare` TOML row, anchor: `scopes = ["prepare:{class}@{site}"]`)
- **Category:** `consistency`
- **Severity:** `medium`
- **Rationale:**
  Two `INV-OWN-07` / scope discrepancies sit directly in the canonical `effect_prepare` TOML row:
  1. §41.3 line 96 states `pub refusals: Vec<RefusalCode>, // every code the verb may return; lint rejects others (INV-OWN-07)`. Yet line 121 lists `[112, 303, 304, 305, 306, 307, 311, 313, 401, 402, 403, 405, 406, 408, 510, 702]`, omitting:
     - `302` (newly required at prepare by `R3-cc_B-03` for `class_misdeclared`, §44.3),
     - `214` (`uncited_number_in_agent_text`, explicitly blocks effect preparation in §41.11 `G-SG-02`),
     - `215` (`pack_unacknowledged_gap`, blocks Band-B draft release in §44.7),
     - `411` (`stop_work_active`, checked third in `check()`, §44.3 & §44.7),
     - `301`, `309`, `310`, `312` (all checked inside `forl-warrant::check()` in §44.3),
     - `813` (`sanctions_screen_failed`, §30.7) and `852` (`pre_closing_control`, §32.6) on commercial/M&A effects.
  2. Line 119 hard-codes `scopes = ["prepare:{class}@{site}"]`, which cannot authorize a `SeatScope::Company` seat (`CrudeTrader`, `ProductMarketer`, `Controller`, `CapitalAllocator` at company scope, `R3-cc_C-05`). Using `prepare:{class}@{scope}` (where `scope` is `site:<SiteUid>` or `company`) keeps site-scoped tokens isolated from company-scoped actions while supporting both.

- **Proposed change (`planning/plan_parts/09_partVI.md`):**
```diff
-scopes = ["prepare:{class}@{site}"]
+scopes = ["prepare:{class}@{scope}"]                  # scope = site:<SiteUid> | company (§33.2)
 input_schema = "forl.effect_prepare.in.v1" ; output_schema = "forl.effect_intent.v1"
-refusals = [112, 303, 304, 305, 306, 307, 311, 313, 401, 402, 403, 405, 406, 408, 510, 702]
+refusals = [112, 214, 215, 301, 302, 303, 304, 305, 306, 307, 309, 310, 311, 312, 313, 401, 402, 403, 405, 406, 408, 411, 510, 702, 813, 852]
```

---

### `R4-agy_1-07` — Update `ImpactTest` struct in §28.10 to match Round-3's amended `IMP-1` predicate in §28.7

- **Target:** `planning/plan_parts/07_partIV.md`, §28.10 ("Rust interface", anchor: `pub struct ImpactTest`)
- **Category:** `correctness`
- **Severity:** `medium`
- **Rationale:**
  `R3-cod_1-17` replaced §28.7's broken unsigned time-pooled `gap_to_edge_q05` predicate with the signed per-season minimum slack lower-tail bound (`σ_{r,p}`) **or** a separately validated bounded-impact model, and explicitly required that *"the witness records the branch and bound used"*. However, §28.10 just 100 lines later still defines `ImpactTest` with the retired `gap_to_edge_q05: f64` field and no branch or impact-model witness fields. Updating `ImpactTest` removes a direct contradiction between the math spec and the Rust contract.

- **Proposed change (`planning/plan_parts/07_partIV.md`):**
```diff
-pub struct ImpactTest { region: RegionId, product: ProductId, own_share_max: f64, range_frac: f64,
-    gap_to_edge_q05: f64, margin: f64, graph_evidence: EvidenceClass, verdict: ImpactVerdict }
+pub enum ImpactBranch {
+    SignedSlackTail { sigma_lower_bound: f64, tail_level: f64, margin: f64 },
+    BoundedImpactModel { max_price_change: MoneyPerBbl, decision_tol: MoneyPerBbl, validation: ReceiptRef },
+}
+pub struct ImpactTest { region: RegionId, product: ProductId, own_share_max: f64, range_frac: f64,
+    branch: ImpactBranch, graph_evidence: EvidenceClass, verdict: ImpactVerdict }
```

---

### `R4-agy_1-08` — Replace non-canonical `site: SiteId` in `SeatSpec` with `scope: SeatScope` (`Site(SiteUid) | Company`)

- **Target:** `planning/plan_parts/08_partV.md`, §35.3 ("The move data model", anchor: `pub struct SeatSpec`)
- **Category:** `consistency`
- **Severity:** `medium`
- **Rationale:**
  `08_partV.md` §35.3 declares `pub struct SeatSpec { id: SeatId, role: Role, site: SiteId, ... }`. That contradicts two established plan rules:
  1. `07_partIV.md` §33.2 defines `SeatBinding` with `scope: SeatScope /* Site(SiteUid) | Company */`, and `R3-cc_C-05` bound shared `CrudeTrader` and `ProductMarketer` desks (alongside `Controller` and `CapitalAllocator`) to `SeatScope::Company`. A non-optional `site` field cannot represent a `Company`-scoped seat.
  2. `SiteId` is not a canonical identifier anywhere else in the plan — canonical site identity is `SiteUid` (`forl-types`, §33.2, §44.3). Replacing `site: SiteId` with `scope: SeatScope` (homed in `forl-types`, paired with `R4-agy_1-03`) unifies Parts IV, V, and VI.

- **Proposed change (`planning/plan_parts/08_partV.md`):**
```diff
-pub struct SeatSpec { id: SeatId, role: Role, site: SiteId, clocks: Vec<ClockDecl>, verbs: VerbSetRef,
+pub struct SeatSpec { id: SeatId, role: Role, scope: SeatScope /* Site(SiteUid) | Company, §33.2 */, clocks: Vec<ClockDecl>, verbs: VerbSetRef,
```

---

### `R4-agy_1-09` — Align stale "scored CapitalAllocator at M4" lines in `07_partIV.md` and `15_appendices.md` with Round-3's M4-unscored / M5-scored schedule

- **Target:**
  - `planning/plan_parts/07_partIV.md`, §32.8 (anchor: `scored CapitalAllocator seat`)
  - `planning/plan_parts/15_appendices.md`, Appendix C.5 row 26 (anchor: `| 26 | MED | Capital seat |`)
- **Category:** `consistency`
- **Severity:** `medium`
- **Rationale:**
  Round 3 (`R3-cc_B-01`, `BD-264`, `BD-346`) resolved the ambiguity in spine FE-26 cleanly: at M4, `forl-capital` ships the A1 `CapitalAllocator` decision workflow and runs `BD-346`'s sealed regime-stratified paired-σ qualification pilot **unscored**, while scored Capital seasons in batteries ship at **M5** (`08_partV.md` §35.12: `"CapitalAllocator seat (unscored)"` at M4, `"CapitalAllocator scored in batteries (FE-26)"` at M5; `14_partXI.md` §70.1, §70.9, `BD-264`, `BD-346`). Two stale pre-R3 phrases survived in `07_partIV.md` §32.8 (`"scored CapitalAllocator seat"` at M4) and `15_appendices.md` App. C.5 (`"Scored CapitalAllocator at M4, in batteries at M5"`). Updating both aligns every part to the settled R3 rule without reopening FE-26.

- **Proposed change (`planning/plan_parts/07_partIV.md`):**
```diff
-| `forl-capital`, (32.1)–(32.3), turnarounds with `forl-integrity`, FOIL-1, decomposition, G-CAP-01, G-M4-CAP, KILL-GYM-MARK, scored CapitalAllocator seat | M4 |
+| `forl-capital`, (32.1)–(32.3), turnarounds with `forl-integrity`, FOIL-1, decomposition, G-CAP-01, G-M4-CAP, KILL-GYM-MARK, A1 CapitalAllocator workflow and qualification pilot (unscored; BD-346) | M4 |
```

- **Proposed change (`planning/plan_parts/15_appendices.md`):**
```diff
-| 26 | MED | Capital seat | Scored CapitalAllocator at M4, in batteries at M5 | §32 |
+| 26 | MED | Capital seat | A1 CapitalAllocator workflow and qualification pilot at M4 (unscored), scored in batteries at M5 | §32, §35.12 |
```

---

### `R4-agy_1-10` — Replace stale `"pinned libm [U crate]"` in `INV-PS-04` with §61's settled `fs-math` strict `det` policy

- **Target:** `planning/plan_parts/04_partIII_b.md`, §16.7 (`INV-PS-04`, anchor: `M1 truth kernels use only FORL math with a pinned libm [U crate]`)
- **Category:** `consistency`
- **Severity:** `medium`
- **Rationale:**
  `04_partIII_b.md` §16.7 (`INV-PS-04`) still reads *"M1 truth kernels use only FORL math with a pinned libm [U crate]"*. That was an early draft placeholder resolved in `12_partIX.md` §60.5 (L-8 `check-libm`), §61.1, and §61.5: C0 and C1 lanes call `fs-math` strict `det` functions re-exported through `forl-qty` (FD-19, verified cross-ISA by `G-NUM-01`), and platform `libm` is **explicitly banned** in C0/C1 modules. Leaving `"pinned libm [U crate]"` in a normative invariant risks an implementing agent adding a banned dependency to `forl-unitops`.

- **Proposed change (`planning/plan_parts/04_partIII_b.md`):**
```diff
-- **INV-PS-04.** A kernel that calls `fs_thermochem` declares `HostScope::OneHost`; a result carries its weakest
-  dependency's scope (FE-08). M1 truth kernels use only FORL math with a pinned libm [U crate], so C0 ledgers replay
-  across hosts (GATE-SP-08 at 1/2/4/8 workers).
+- **INV-PS-04.** A kernel that calls `fs_thermochem` declares `HostScope::OneHost`; a result carries its weakest
+  dependency's scope (FE-08). M1 truth kernels use only FORL math and `fs-math` strict `det` functions re-exported via
+  `forl-qty` (§61.1, §61.5; platform `libm` banned by `check-libm` L-8 and verified by `G-NUM-01`), so C0 ledgers replay
+  across hosts (GATE-SP-08 at 1/2/4/8 workers).
```

---

### `R4-agy_1-11` — Clean up Round-3 gate-table sync typos and omissions in `14_partXI.md` (`gen_partXI/`)

- **Target:** `planning/plan_parts/14_partXI.md`, §70.1 (L29), §70.8 (L158), §71.3 (L703, L711, L720), and WP headers `WP-M1-12` (L1325), `WP-M3-01` (L1453), `WP-M5-01` (L1557) (generated from `gen_partXI/tmpl.md`, `beads_b.txt`, `beads_c.txt`)
- **Category:** `consistency`
- **Severity:** `medium`
- **Rationale:**
  Four small Round-3 sync oversights remain in Part XI's milestone and work-package summary tables:
  1. §70.1 M3 row contains the literal duplicate `"G-ACC-01/02 and G-ACC-02"`.
  2. §70.8 M3 exit gates and `WP-M3-01` (both in §71.3 and the WP header) still list only `G-ACC-01`, omitting `G-ACC-02` (which `BD-246` inside `WP-M3-01` produces).
  3. `WP-M1-12` (both in §71.3 and the WP header) lists `G-SG-01..05 (staged), G-WAR-03` without `G-SG-09, G-SG-10` (produced by `BD-339` and `BD-343` inside `WP-M1-12`).
  4. `WP-M5-01` (both in §71.3 and the WP header) lists `BET-20` without the new Round-3 gate ID `G-M5-W2` (which §70.1 already renders as `G-M5-W2 (BET-20)` and `BD-269` produces).

- **Proposed change (`planning/plan_parts/14_partXI.md`, regenerated via `gen_partXI/tmpl.md`, `beads_b.txt` `# WP-M1-12`, and `beads_c.txt` `# WP-M3-01` / `# WP-M5-01`):**
```diff
-| M3 | ≈ 12–18 | FA production bridge; treasury and the CFO/Controller seat; title reconciliation; continuous MX2/MX3s; `refining-v1` packs once OPEN-OWN-02 and OPEN-OWN-04 are ruled; simplex only on a measured miss; two-site W2 fixture (unscored); `ModelConditional` gating; TUI | G-M3-FA; G-M3-MATDB; G-SUB-OPT re-run; G-MKT-04; G-ACC-01/02 and G-ACC-02; G-GYM-08; G-WAR-06 | KILL-M3-SOLVER → keep the M1 backend; KILL-FA-01 → local C0 ledger labelled "no FA certification" | BD-243–BD-259, BD-333 |
+| M3 | ≈ 12–18 | FA production bridge; treasury and the CFO/Controller seat; title reconciliation; continuous MX2/MX3s; `refining-v1` packs once OPEN-OWN-02 and OPEN-OWN-04 are ruled; simplex only on a measured miss; two-site W2 fixture (unscored); `ModelConditional` gating; TUI | G-M3-FA; G-M3-MATDB; G-SUB-OPT re-run; G-MKT-04; G-ACC-01/02; G-GYM-08; G-WAR-06 | KILL-M3-SOLVER → keep the M1 backend; KILL-FA-01 → local C0 ledger labelled "no FA certification" | BD-243–BD-259, BD-333 |
```
```diff
-| Exit gates | G-M3-FA (a sampled company-year certifies to the cent; on KILL-FA-01, the local C0 ledger evidence and a blocker list); G-M3-MATDB (after OPEN-OWN-02 and OPEN-OWN-04: 100% of redistribution-permitted manifests compile with the pinned `xtask matdb-pack`, 2/2 byte-identical); G-SUB-OPT re-run per backend; G-MKT-04 (≤ $0.10/bbl); G-ACC-01; G-GYM-08 (cost ≤ 10% of the campaign); G-WAR-06 |
+| Exit gates | G-M3-FA (a sampled company-year certifies to the cent; on KILL-FA-01, the local C0 ledger evidence and a blocker list); G-M3-MATDB (after OPEN-OWN-02 and OPEN-OWN-04: 100% of redistribution-permitted manifests compile with the pinned `xtask matdb-pack`, 2/2 byte-identical); G-SUB-OPT re-run per backend; G-MKT-04 (≤ $0.10/bbl); G-ACC-01/02; G-GYM-08 (cost ≤ 10% of the campaign); G-WAR-06 |
```
```diff
-| WP-M1-12 | Sightglass M1: surface, CLI and minimal MCP | Sightglass | M1 | forl-surface, forl-render, forl-cli `surface`, forl-mcp (`minimal`) | M1-11 | G-SG-01..05 (staged), G-WAR-03; registered arms in §70.17 | BD-196–BD-205, BD-320–BD-321, BD-339, BD-343–BD-344 (15) |
+| WP-M1-12 | Sightglass M1: surface, CLI and minimal MCP | Sightglass | M1 | forl-surface, forl-render, forl-cli `surface`, forl-mcp (`minimal`) | M1-11 | G-SG-01..05 (staged), G-SG-09, G-SG-10, G-WAR-03; registered arms in §70.17 | BD-196–BD-205, BD-320–BD-321, BD-339, BD-343–BD-344 (15) |
```
```diff
-| WP-M3-01 | Treasury: books, title, FA production (epic beads) | Treasury | M3 | forl-treasury; forl-world `books`; forl-fa-bridge `production` | M2-05 | G-ACC-01, G-M3-FA, KILL-FA-01; registered arms in §70.17 | BD-243–BD-247 (5) |
+| WP-M3-01 | Treasury: books, title, FA production (epic beads) | Treasury | M3 | forl-treasury; forl-world `books`; forl-fa-bridge `production` | M2-05 | G-ACC-01, G-ACC-02, G-M3-FA, KILL-FA-01; registered arms in §70.17 | BD-243–BD-247 (5) |
```
```diff
-| WP-M5-01 | Whole company and regional market (epic beads) | Shakedown, Revamp, Contango | M5 | forl-world `multi-site`, `regional-market`; forl-capital `scored` | M4-05 | BET-20, KILL-GYM-SEAT, G-M5-MARKET, KILL-GYM-W3; registered arms in §70.17 | BD-269–BD-270, BD-335–BD-336 (4) |
+| WP-M5-01 | Whole company and regional market (epic beads) | Shakedown, Revamp, Contango | M5 | forl-world `multi-site`, `regional-market`; forl-capital `scored` | M4-05 | G-M5-W2 (BET-20), KILL-GYM-SEAT, G-M5-MARKET, KILL-GYM-W3; registered arms in §70.17 | BD-269–BD-270, BD-335–BD-336 (4) |
```
```diff
-Owner crates: forl-surface, forl-render, forl-cli `surface`, forl-mcp (`minimal`). Gates: G-SG-01..05 (staged),
-G-WAR-03; registered arms in §70.17. Prerequisite WPs: WP-M1-11.
+Owner crates: forl-surface, forl-render, forl-cli `surface`, forl-mcp (`minimal`). Gates: G-SG-01..05 (staged),
+G-SG-09, G-SG-10, G-WAR-03; registered arms in §70.17. Prerequisite WPs: WP-M1-11.
```
```diff
-Owner crates: forl-treasury; forl-world `books`; forl-fa-bridge `production`. Gates: G-ACC-01, G-M3-FA, KILL-FA-01;
+Owner crates: forl-treasury; forl-world `books`; forl-fa-bridge `production`. Gates: G-ACC-01, G-ACC-02, G-M3-FA, KILL-FA-01;
```
```diff
-Owner crates: forl-world `multi-site`, `regional-market`; forl-capital `scored`. Gates: BET-20, KILL-GYM-SEAT,
+Owner crates: forl-world `multi-site`, `regional-market`; forl-capital `scored`. Gates: G-M5-W2 (BET-20), KILL-GYM-SEAT,
```

---

### `R4-agy_1-12` — Add `BD-344` (out-of-process wake bridge) as a prerequisite of `BD-343` (`G-SG-10` entrant dev lane)

- **Target:** `planning/plan_parts/14_partXI.md`, §72.7 `BD-343` (generated from `gen_partXI/beads_b.txt` `entrant`, anchor: `| BD-343 | 0 | Researcher/Entrant verbs`)
- **Category:** `consistency`
- **Severity:** `medium`
- **Rationale:**
  `09_partVI.md` §41.5 explicitly specifies that the entrant `arena` verb `season_run` routes wakes to the entrant's out-of-process seat agents through §40.6's wake bridge (`BD-344`). Yet `BD-343` (`G-SG-10`, which implements `season_run` and runs a scripted client end-to-end through a dev study) depends on `BD-183, BD-184, BD-196, BD-200, BD-199` without `BD-344`. Adding `BD-344` (`wakebridge`, which depends only on `BD-200, BD-159`) creates zero cycles and ensures an agent executing `BD-343` can wire `season_run` directly to the real wake bridge rather than mocking it.

- **Proposed change (`planning/plan_parts/14_partXI.md`, regenerated by adding `wakebridge` to `entrant` in `gen_partXI/beads_b.txt`):**
```diff
-| BD-343 | 0 | Researcher/Entrant verbs and G-SG-10 dev fixture | BD-183, BD-184, BD-196, BD-200, BD-199 | Register `battery_list`, `entrant_register`, `study_declare`, `season_run`, `confirm_commit`, `score_show` and `board_show` on the separate entrant tool set outside seat caps. CLI and MCP schemas agree; a seat token refuses 703. From `robot_docs --role entrant`, a scripted client completes a dev study, reads ranked skill and requirement outcomes, and receives executable 713 and 715 fixes. Confirm-commit action 705 is typed at M1 and the general M2 confirmation workflow is exercised at M2 through BD-330. | e2e refusal gate |
+| BD-343 | 0 | Researcher/Entrant verbs and G-SG-10 dev fixture | BD-183, BD-184, BD-196, BD-200, BD-199, BD-344 | Register `battery_list`, `entrant_register`, `study_declare`, `season_run`, `confirm_commit`, `score_show` and `board_show` on the separate entrant tool set outside seat caps. CLI and MCP schemas agree; a seat token refuses 703. From `robot_docs --role entrant`, a scripted client completes a dev study (delivering wakes through the BD-344 wake bridge), reads ranked skill and requirement outcomes, and receives executable 713 and 715 fixes. Confirm-commit action 705 is typed at M1 and the general M2 confirmation workflow is exercised at M2 through BD-330. | e2e refusal gate |
```

---

### `R4-agy_1-13` — Align Reliability season default length in `06_partIII_d.md` §25.1 with `6–10 yr` (`4–6 yr` only after FE-21 checks)

- **Target:** `planning/plan_parts/06_partIII_d.md`, §25.1 (anchor: `- Reliability: 4–6 yr, quarterly close;`)
- **Category:** `consistency`
- **Severity:** `low`
- **Rationale:**
  `01_part0_partI.md` (§2.5, §4.4, §5.1) and `08_partV.md` §39.2 establish `6–10 yr` as the default Reliability season length (per C072, deferral needs ≥ 6–10 yr episodes to manifest), admitting `4–6 yr` only after the condition-reserve mark passes FE-21's four checks (§37.5). `06_partIII_d.md` §25.1 still states `- Reliability: 4–6 yr, quarterly close;` unconditionally.

- **Proposed change (`planning/plan_parts/06_partIII_d.md`):**
```diff
-  - Reliability: 4–6 yr, quarterly close;
+  - Reliability: 6–10 yr by default (4–6 yr only after FE-21's four mark checks, §39.2), quarterly close;
```

---

### `R4-agy_1-14` — Fix stale `IW-23` phase (`M1–M2` → `M4`) and `DR-08 (App. E)` reference (`App. C`) in `15_appendices.md`

- **Target:** `planning/plan_parts/15_appendices.md`, Appendix D.1 row 14 (anchor: `| 14 | 23 | Public reliability priors`) and Appendix K.4 row L11 (anchor: `DR-08 (App. E)`)
- **Category:** `consistency`
- **Severity:** `low`
- **Rationale:**
  1. Round 3 moved `IW-23` (`BD-314`, public reliability priors) to **M4** (`05_partIII_c.md` §21.12, `14_partXI.md` `WP-M4-01`), but Appendix D.1 still lists its phase as `M1–M2`.
  2. Appendix K.4 row L11 cites `DR-08 (App. E)`, but `DR-08` lives in **Appendix C** (§C.3, "Deep-research dispositions"), whereas Appendix E is the evidence/claim-register ledger.

- **Proposed change (`planning/plan_parts/15_appendices.md`):**
```diff
-| 14 | 23 | Public reliability priors from event data | 3/3/3, 3.00 | §21 (hazard base rates), §48 (TCEQ, FIRMS, OSHA, CSB) | M1–M2 |
+| 14 | 23 | Public reliability priors from event data | 3/3/3, 3.00 | §21 (hazard base rates), §48 (TCEQ, FIRMS, OSHA, CSB) | M4 (BD-314; M0 raw ingest in BD-069) |
```
```diff
-| L11 | "Open" often is not | Licence audit before pinning any oracle or dataset (C117; §49). DR-08 (App. E) routes LQ-R2G-3 to OPEN-OWN-04: F7r remains Internal until the EIA-878/888 own-survey metadata and ruling are recorded |
+| L11 | "Open" often is not | Licence audit before pinning any oracle or dataset (C117; §49). DR-08 (App. C) routes LQ-R2G-3 to OPEN-OWN-04: F7r remains Internal until the EIA-878/888 own-survey metadata and ruling are recorded |
```

---

### `R4-agy_1-15` — Disambiguate `FORL-REF-801` (exit 3) vs `FORL-REF-802` (exit 7) in `07_partIV.md` §28.11

- **Target:** `planning/plan_parts/07_partIV.md`, §28.11 (anchor: `Refusals: FORL-REF-801 price_taker_inadmissible`)
- **Category:** `clarity`
- **Severity:** `low`
- **Rationale:**
  `07_partIV.md` §28.11 writes `FORL-REF-801 price_taker_inadmissible, -802 replay_on_leaderboard (exit 7)`, which reads as if both `801` and `802` return exit 7. Per `12_partIX.md` §60.9, `801`, `803`, and `804` all use the Commercial family default exit **3**, and **only** `802` (`replay_on_leaderboard`) overrides to exit **7**. Explicitly stating `(exit 3)` alongside `801`/`803`/`804` prevents exit-code drift when implementing `forl-market`.

- **Proposed change (`planning/plan_parts/07_partIV.md`):**
```diff
-- Refusals: `FORL-REF-801` price_taker_inadmissible, `-802` replay_on_leaderboard (exit 7), `-803`
-  factor_unregistered, `-804` path_outside_kernel_box (REF-MKT-001..004).
+- Refusals: `FORL-REF-801` price_taker_inadmissible (exit 3), `-802` replay_on_leaderboard (exit 7), `-803`
+  factor_unregistered (exit 3), `-804` path_outside_kernel_box (exit 3; REF-MKT-001..004; §60.9).
```
