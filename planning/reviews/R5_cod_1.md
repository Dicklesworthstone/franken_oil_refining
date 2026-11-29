# Round 5 confirmation review · cod_1 · Parts III–VII

**Verdict.** The main design is converging. This scope has **9 STRUCTURAL** and **3 MARGINAL** proposals. Two
counterexamples change what a blind hindcast can see or which policy wins a season. The others specify boundaries,
gate decisions or shared numerical fixtures. No new crate, phase, gate ID or refusal ID is needed.

**Basis.** Post-R4 sections 13–52 and Appendix I, using files `03_partIII_a.md` through `10_partVII_appI.md` as
the patch bases. Cross-checks use the current Parts II, IX–XI and Appendix F where they own a shared contract. I
checked the three R4 dispositions, the closing sweep and lead rulings 1–15 against the proposed changes. In
particular, the §0.8 ADR register, the two 405 subcases, the K0/S0 homes for `KnowledgeState` and
`NoAuthorityFlags`, `SeatScope`, the two capital scoring stages, the forecast calibration unit and the
§37.8 financing carry settlement stand. The workspace has no Git metadata. Proposed hunks use the actual source
lines and are checked in memory. The named follow-ups in Parts II and X–XI identify mirrors for integration.

## R5-cod_1-01 · High · STRUCTURAL · Correctness

**Bind reconstructed availability to the exact release.** `10_partVII_appI.md` §49.6, “valid period plus the catalogue's upper-bound publication lag”.

A publication lag bounds the date of the release it describes. It cannot date bytes taken from a later correction of the same observation period. In a TOY with a January 31 period end and a 60-day lag, the fallback stamps the cell April 1. At the May 11 cutoff, it then admits a value first revised June 30. The caller can pass the local timestamp test and still violate §9.4–§9.5. EIA publishes preliminary monthly petroleum data and replaces it with final monthly data in the annual publication. Tie the timestamp to the release containing the value and use §49.8's existing integrity check. [EIA Petroleum Supply Monthly and publication schedule](https://www.eia.gov/petroleum/supply/monthly/)

The passing fixture reads the April release on May 11. The planted fixture substitutes the June bytes under the April label and must fail with existing 510 when the future input is requested. A fetch containing only the June value cannot resolve the April vintage. Mirror the fixture in §66.3 G-M0-INTEGRITY and BD-103, with the implementation fixture in BD-062.

~~~diff
diff --git a/planning/plan_parts/10_partVII_appI.md b/planning/plan_parts/10_partVII_appI.md
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -716,9 +716,11 @@
 ```
 
-**Availability basis (DESIGN).** `available` is the publisher's timestamp when it is provable, for example the WPSR
-release at Wednesday 10:30 ET or a file `Last-Modified` captured at fetch. Otherwise it is the release calendar.
-Historical vintages FORL did not capture live get `Reconstructed{lag_upper}`: `available` is set to the end of the
-valid period plus the catalogue's upper-bound publication lag. This fails closed, because a value can only become
-visible later than it truly was, never earlier.
+**Availability basis (DESIGN).** Assign `available` to the exact payload vintage. Use a proven publisher release
+timestamp or a conservative upper bound for the identified archived release that contains those bytes. Use
+`Reconstructed{lag_upper}` only with that release-to-payload evidence and a lag bound for that release. Record the
+release identity and evidence in the vintage receipt. When the release of the exact payload cannot be established,
+use its first verified fetch. A latest-value download cannot substitute for a missing first or intermediate vintage.
+Add a G-M0-INTEGRITY witness with an earlier preliminary value and a later revision for the same valid period. A
+cutoff between the releases reads the preliminary value when archived and refuses a read of the revised bytes (510).
 
 **Worked example (DESIGN, using RR5 facts).** A Harvey hindcast decision on 2017-09-01 (HC-10) may read PADD 3
~~~

## R5-cod_1-02 · High · STRUCTURAL · Correctness

**Count opening decision cash once in both season estimators.** `08_partV.md` §37.2 “PV_[0,H](cash)” and §37.6 “initial cash counts once”.

The half-open close buckets exclude every event at t = 0. Their sum therefore differs from the closed-interval PV on the next line. IW-27 includes initial cash and §32.3's capital PV uses beginning-of-period costs. With identical opening and closing marks, a $100 outflow at the branch epoch and $100 receipt one month later at 8% continuous earns +$99.33555 under the literal bucket sum and −$0.66445 under the stated PV. This reverses the decision against a zero-cost alternative and can make an honest IW-27 audit disagree with the marked score. Use the common state immediately before either branch acts. Exercise the boundary in BD-159, the cadence probe in G-VV-RG1-02 and BD-165's existing same-estimand fixture.

~~~diff
diff --git a/planning/plan_parts/08_partV.md b/planning/plan_parts/08_partV.md
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ -821,14 +821,16 @@
 
 ```
-(37.1)  Score(π) = Σ_{k=1..K} [ PV_k(cash) + D(t_k)·V(s_k) − D(t_{k−1})·V(s_{k−1}) ]
-                 = PV_[0,H](cash) + D(H)·V(s_H) − V(s_0)
-        PV_k(cash) = Σ_{cash events e in (t_{k−1}, t_k]} D(t_e)·cash_e        (discounted at the event time)
-(37.2)  Δ_season = Score(agent) − Score(BL-LP)                               (V(s_0) is common and cancels)
-(37.3)  Δ per refinery-year = Δ_season / H;   $/bbl = Δ_season / (declared nameplate crude charge × H)
+(37.1)  Score(π) = C_init(π) + Σ_{k=1..K} [ PV_k(cash) + D(t_k)·V(s_k) − D(t_{k−1})·V(s_{k−1}) ]
+                 = PV_[0,H](cash) + D(H)·V(s_H) − V(s_0)
+        C_init(π) = Σ_{cash events e at t₀ after the opening snapshot} cash_e
+        PV_k(cash) = Σ_{cash events e in (t_{k−1}, t_k]} D(t_e)·cash_e        (discounted at the event time)
+(37.2)  Δ_season = Score(agent) − Score(BL-LP)                               (the pre-action V(s_0) is common and cancels)
+(37.3)  Δ per refinery-year = Δ_season / H;   $/bbl = Δ_season / (declared nameplate crude charge × H)
 ```
 
-- **Cadence invariance.** The intermediate terms cancel, so the score does not depend on how many closes there are.
-  Closes exist for audit, for wakes and for the shadow ledger. The gate fixture runs daily- and monthly-closed
-  no-trade paths and requires identical scores, which also catches mark-integration bugs.
+- **Cadence invariance.** Intermediate marks cancel. Closes are audit records, and the opening cash entry is
+  booked once outside their half-open intervals. The cadence fixture also puts a $100 decision cost at t₀ and a
+  $100 receipt one month later at r = 0.08 with zero marks. Daily and monthly closes both score −$0.664449
+  before money rounding. A mutant that drops the opening cost fails.
 - **The barrel is fixed (amended, R2-cod_1-09).** Before any branch runs, the battery freezes the eligible sites, the
   barrel basis, the daily capacity and the operating calendar or scheduled volume per seed, and normalizes by that
@@ -994,8 +996,8 @@
 - **The check (timing made exact in R2-cod_1-06).** For the drawn-horizon derivation, take H ∈ {1, 2, …} with P(H > t) = γ^t for period indices
   t ≥ 0, from a dedicated sealed stream independent of the entire counterfactual continuation. H is shared by both
-  branches, and neither H nor any terminal signal is exposed to the policies. Define r_t from the truth-book events
-  in (tΔ, (t+1)Δ], each discounted from its event time to tΔ with §37.2's discount curve; initial cash counts once,
-  and no settlement is triggered by the horizon. The score is Σ_{t<H} r_t with **no terminal mark**. Because H is
-  independent of the path, E[Σ_{t<H} r_t] = Σ_t P(H > t)·E[r_t] = Σ_t γ^t·E[r_t], the event-time PV under the same
+  branches, and neither H nor any terminal signal is exposed to the policies. Define r_t from the truth-book events
+  in (tΔ, (t+1)Δ], each discounted from its event time to tΔ with §37.2's discount curve. Add (37.1)'s C_init to
+  r₀, which always survives. The horizon triggers no settlement. The score is Σ_{t<H} r_t with **no terminal
+  mark**. Because H is independent of the path, E[Σ_{t<H} r_t] = Σ_t P(H > t)·E[r_t] = Σ_t γ^t·E[r_t], the event-time PV under the same
   continuation when γ is the per-period discount factor: no mark to game and no known last period (C095(c)).
   Discounting each bucket to its own start is what makes this exact: a $100 earned at the end of the first month,
~~~

## R5-cod_1-03 · High · STRUCTURAL · Consistency

**Give G-GYM-05 one empirical pass rule.** `08_partV.md` §38.6 “upper bound on the false-promotion rate is ≤ 2α” and §38.8 G-GYM-05.

§38.6 and the adopted R1-cc_1-15 design specify a one-sided 95% exact upper bound ≤ 2α. §66.5 and BD-215 still say “false promotion ≤ α across campaigns.” If read as an observed fraction, 24 false promotions in 400 dev campaigns give 6% and fail those rows, while the upper bound is 8.3346% and passes §38.6. At true 5%, the two readings accept 55.91% and 98.10% of repeated audits, respectively. Keep α as the campaign's error-control target and use the R1-adopted tolerance as the empirical decision rule. The 400-campaign operating characteristic is specific to α = .05. At α = .01 the same design would pass only 43.25% of audits at the target, so any audit at that threshold needs its own sized sample. Mirror the distinction in §66.5 and BD-215, keeping both campaign denominators, the planted effect and the existing seed-reuse refusal.

~~~diff
diff --git a/planning/plan_parts/08_partV.md b/planning/plan_parts/08_partV.md
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ -1403,12 +1403,12 @@
 - An exhausted budget is refused with 706, and the campaign closes. Family-level claims use `forl-calib`'s e-BH
   wrapper over the pinned `fs-eproc` implementation (§10.5, §59.3).
-- G-GYM-05 tests the lane on **replicated** campaigns (as §66 states it). One campaign is one Bernoulli outcome, so
-  it cannot estimate a rate: a lane whose true family-wise rate is 0.30 still passes one campaign 70% of the time.
-  The gate runs R = 400 independent no-signal campaigns of 500 adaptive submissions each on a **null-score stub**
-  (scores drawn from the declared null; no world simulation). It passes iff the one-sided 95% Clopper–Pearson upper
-  bound on the false-promotion rate is ≤ 2α, i.e. at most 29 of 400 at α = .05. A lane exactly at α passes with
-  probability ≈ 0.98 and a lane at 2α with ≈ 0.04 (derived). A planted defect (α-spending disabled) must fail, and
-  one end-to-end campaign on a real no-signal battery checks the wiring. Power ≥ 0.8 on a planted +MDE agent is
-  measured on the same stub (M2).
+- **G-GYM-05 campaign audit.** The campaign controls false promotions at target α through its frozen spending rule.
+  The independent-campaign audit passes its null-rate arm when the one-sided 95% Clopper–Pearson upper bound is
+  ≤ 2α. Each campaign contributes one outcome, whether any false promotion occurred over its 500 adaptive submissions.
+  The reference α = .05 audit uses 400 independent null-score campaigns, at most 29 with a false promotion, and
+  accepts with probability 0.981 at α or 0.036 at 2α. At other α values, preregister the campaign sample size and
+  report its operating characteristic at α and 2α before running the audit. The planted no-spending defect must fail.
+  One end-to-end no-signal battery checks wiring. Separately measure power ≥ 0.80 on independent planted +MDE
+  campaigns using the same stub. §66.5 and BD-215 use this empirical pass rule.
 
 **Ranking (DR-X3-16).** Agents are ordered by the lower confidence bound of the primary metric among accepted
@@ -1444,5 +1444,5 @@
 | ID | Statement | Phase |
 |---|---|---|
-| G-GYM-05 | Lane false-promotion over R = 400 replicated no-signal stub campaigns of 500 submissions: Clopper–Pearson upper bound ≤ 2α; a planted α-spending defect fails; power ≥ 0.8 at +MDE | M2 |
+| G-GYM-05 | §38.6 independent-campaign audit, including its exact upper-bound rule, planted no-spending defect and +MDE power arm | M2 |
 | GATE-Q001 | M1 exit (above) | M1 |
 | KILL-GYM-PAIR | §34.8 | M1 |
~~~

## R5-cod_1-04 · High · STRUCTURAL · Correctness

**Keep invalid credit-price draws out of the retirement LP.** `07_partIV.md` §28.5 “Credit price C_t for program k” and §30.4 “q ≥ 0”.

The additive normal innovation in (28.6) can produce a negative value for a RIN price. In (30.7), total, advanced, BBD and cellulosic requirements are lower bounds. For a negative-priced D6, adding any quantity to a feasible solution remains feasible and decreases the objective without limit. HiGHS reproduces “unbounded” at −$0.01 for D6 and $9.3051/bbl on the existing positive-price control. M1's flat discounted fallback can stay within the valid domain. A dynamic RIN price card must define admissible behavior at zero before its results feed (29.1), CVC or scores. Put the check in the existing G-REG-05 costing fixtures and rerun market qualification for the admitted boundary law. D7 eligibility and the assignment witnesses stay as specified in R3-cod_1-04.

~~~diff
diff --git a/planning/plan_parts/07_partIV.md b/planning/plan_parts/07_partIV.md
--- a/planning/plan_parts/07_partIV.md
+++ b/planning/plan_parts/07_partIV.md
@@ -156,7 +156,8 @@
                calibrated on SRC:CA-12 apportionment where it exists, else Elicited.
 
-(28.6) Credit price C_t for program k: dC = a_k (B*_k − B_k,t) dt + σ_k dW + policy jumps
-       B = bank of carried credits, B* = target; policy jumps are announcements emitted by Gazette's
-       RegulatoryProcess at their announced_at (§30.2).
+(28.6) Credit price C_t for program k: interior law dC = a_k (B*_k − B_k,t) dt + σ_k dW + policy jumps.
+       B = bank of carried credits, B* = target. Gazette emits policy jumps at announced_at (§30.2).
+       A dynamic RIN card declares and qualifies its nonnegative boundary law for innovations and jumps
+       before it feeds (30.7). Pending qualification, keep §30.4's flat discounted default.
 
 (28.7) Carry bound (INV-MKT-04):  F(t,T) − S_t ≤ carry(t,T; u_t) = storage(T−t; u_t) + financing(T−t) + losses(T−t);
@@ -823,6 +824,9 @@
 ```
 (30.7) x_{p,t} = θ_r(m) + π_p · RVOcost_t / S_t + ε_t,   with the nested compliance cost per obligated gallon
-         RVOcost_t = 42 · min_q Σ_j P_{j,t}·q_j   s.t.  Σ_j A_{k,j}·q_j ≥ σ_{k,y} for each k,  q ≥ 0   ($/bbl)
-       Columns j are allowed uses, not D-codes: A_{k,j} = 1 when use j counts toward category k. D3, D4, D5 and D6
+         RVOcost_t = 42 · min_q Σ_j P_{j,t}·q_j   s.t.  Σ_j A_{k,j}·q_j ≥ σ_{k,y} for each k,  q ≥ 0   ($/bbl)
+       Admit only finite nonnegative price inputs to this costing LP. A negative input makes that cost
+       unqualified and withholds its dependent netback, CVC or scored result. G-REG-05 exercises a negative-D6
+       input before the solve and retains the positive-price nested-cost control.
+       Columns j are allowed uses, not D-codes: A_{k,j} = 1 when use j counts toward category k. D3, D4, D5 and D6
        each have one column (A from (30.5)'s eligibility sets E(k)). D7 has three: D7→cellulosic (counts toward
        cellulosic, advanced, total), D7→BBD (BBD, advanced, total) and D7→upper only (advanced, total), whose sum
~~~

## R5-cod_1-05 · Medium · STRUCTURAL · Correctness

**Count unexpected cells in blind parser fidelity.** `10_partVII_appI.md` §49.8 step 4, “cells R produced”.

The blind denominator ignores output that exists only in P. Returning all 100 expected cells plus 20 spurious cells scores 100/100 under the printed formula. This can pass the blind arm even with a distinct fixture-parity failure mode already covered by R4-cc_S-04/-12. Score missing, mismatched and extra cells against the adjudicated release and retain the R4 rules for genuine schema-change refusals and gaps. The negative example scores 100/120 = 83.33%, which falls in the existing repair/scoped-transition band. Mirror at §66.3 and BD-078.

~~~diff
diff --git a/planning/plan_parts/10_partVII_appI.md b/planning/plan_parts/10_partVII_appI.md
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -854,7 +854,9 @@
      unusable (for example too few records) is reported as a stratum-3b gap, and G-M0-FIDELITY does not pass while
      any M0-core family lacks a 3b score.
-4. Fidelity = the mean over all M0-core families, 3a and 3b, of (cells where *P* = *R*) / (cells *R* produced), with
-   the 3a sub-score reported separately so that neither stratum hides misses in the other. Each family has equal
-   weight, so one large table cannot carry the score.
+4. Align cells by the frozen release, record key and column key. For each family, score the correctly matched cells
+   over the adjudicated expected cells after step 5's exclusions, plus extra output cells from P. A duplicate copy
+   contributes an extra occurrence. A missing expected cell is a miss. Report expected, matched, missing,
+   mismatched, excluded and extra counts. Average family scores with equal weights and report the 3a sub-score
+   separately. On a blind control with 100 correct expected cells, 20 planted extra cells give 83.33%.
 5. Each cell is adjudicated against the published file. A 902 or 511 refusal where the publisher's schema or
    identifier format really changed is a **correct refusal** (INV-DATA-02): it is excluded from the denominator and
~~~

## R5-cod_1-06 · Medium · STRUCTURAL · Correctness

**Compare turnaround hazard effects on the declared monetary scale.** `05_partIII_c.md` §21.11 “hazard change stays below the lever's δ”; §21.12 and G-TA-01; `08_partV.md` §38.5; `09_partVI.md` §44.6.

§38 declares δ in money per barrel. A hazard increment is a rate or integrated probability, so the present edge condition depends on chosen units and cannot decide the G-TA-01 fixture. With β = 4, η = 5.5 yr and age 4 to 4.1, the conditional added-window failure probability is 2.8625%. With a declared $100M consequence paid undiscounted and no other risk changes in this TOY, that window contributes $2.8625M. The same physical probability written 0.028625 or 2.8625 must give the same eligibility decision. Use a supported bound on the change in expected PV of failure cost, on the StudyDecl's common barrel basis, while retaining all hard requirements and the fixed-scope distinction. For a contiguous symmetric band, each earlier/later step up to the bound must qualify. Keep the two G-TA gates and mirror the explicit scale and both signs in §66.6 and BD-347.

~~~diff
diff --git a/planning/plan_parts/05_partIII_c.md b/planning/plan_parts/05_partIII_c.md
--- a/planning/plan_parts/05_partIII_c.md
+++ b/planning/plan_parts/05_partIII_c.md
@@ -757,8 +757,12 @@
   price-driven, so CRN pairs it like planning levers (777×, B2 TOY; subject to C072's price-exposure caveat), and
   §38.5's activation rule can admit it as soon as turnaround mechanics exist (M4; FE-16 and DR-I-M3 unchanged), without
-  waiting on KILL-GYM-MARK's long seasons. Δ_max is the largest shift whose `forl-integrity` hazard change stays below
-  the lever's δ (computed, not assumed). A larger shift is a deferral, which needs FE-21's four checks. TOY: a 70 kb/d
-  FCC down 40 days with a $3–5/bbl window difference [U] is worth $8.4–14M per event. Public hindcast: WPSR PADD
-  utilization troughs (`SRC:EIA-03`) [U on shape].
+  waiting on KILL-GYM-MARK's long seasons. To compute Δ_max on the registered clock, compare each earlier and
+  later shift with the reference date under the same admitted failure model and continuation. Bound the absolute
+  change in expected discounted failure costs (outage, repair and other declared consequences), then normalize
+  by the StudyDecl's frozen barrels before comparing to its δ. Δ_max is the largest contiguous symmetric band
+  with every date inside that bound and all hard requirements satisfied. A shift with unresolved risk or outside
+  this band is ineligible for timing-only credit. A deferral still needs FE-21's four checks. TOY: a 70 kb/d FCC down
+  40 days with a $3–5/bbl window difference [U] is worth $8.4–14M per event. Public hindcast: WPSR PADD utilization
+  troughs (`SRC:EIA-03`) [U on shape].
 
 ### 21.12 Decision classes, seats and phases
@@ -768,5 +772,5 @@
 | Work-order priority (non-safety) | DC-WO | Reliability | A2 (B4 ceiling A4 needs OPEN-OWN-01 option (c): CMMS is an external write) | — |
 | Safety-critical deferral | DC-DEFER | Reliability | A1 | HA-DEFER-APPROVE |
-| Turnaround timing shift: ±Δ ≤ Δ_max inside a fixed cycle, scope and interval fixed (market-observable value; hazard Δ computed below δ) | DC-CAT-TA-TIME | Planner, Reliability | A1–A2 | HA-MOC-APPROVE |
+| Turnaround timing shift within the §21.11 Δ_max band, with scope and interval fixed | DC-CAT-TA-TIME | Planner, Reliability | A1–A2 | HA-MOC-APPROVE |
 | Catalyst change-out; turnaround interval and scope | DC-CAT-TA | Reliability, Planner, UnitEngineer | A1–A2 | HA-MOC-APPROVE, HA-PSSR |
 | Unit severity inside the window | DC-OPS | UnitEngineer | A2 or P | MOC if outside window |
@@ -798,5 +802,5 @@
 | G-INTEG-05 | Mark–IW-27 agreement on every policy whose marked Reliability score is published, ranked or attached as `gym_evidence` (a leaderboard promotion, never an authority promotion, §45; R3-cc_B-15) | M4 |
 | G-INTEG-06 | Upset and outage plausibility (R2; R3-agy_1-08): simulated unit-class unplanned-event rates fall inside preregistered public-record bands built from IW-23 priors (TCEQ ST-25, SCAQMD ST-21, BAAQMD ST-17/-18, NRC FED-26; Tier C internal) with unit-exposure denominators, pinned holdouts and a ×10-rate negative control; precondition for marked Reliability/turnaround claims and dependent Capital claims (§66.9) | M4 |
-| G-TA-01 (§66.6; BD-347; R3-cc_B-04) | Turnaround studio known answers: deterministic RCPSP optima on a PSPLIB J30 subset [U], two-branch stochastic duration E[max(X, Y)], §21.11 window value ($8.4–14M), Δ_max hazard-change edge check, and RP 755 surge refusal 409 | M4 |
+| G-TA-01 (§66.6; BD-347; R3-cc_B-04) | Turnaround studio known answers: deterministic RCPSP optima on a PSPLIB J30 subset [U], two-branch stochastic duration E[max(X, Y)], §21.11 window value ($8.4–14M), a Δ_max edge in $/bbl for both shift directions that is invariant to the hazard time unit, and RP 755 surge refusal 409 | M4 |
 | G-TA-02 (§66.6; BD-347; R3-cc_B-04) | Planned-outage timing realism: archetype turnaround timing reproduces spring/autumn `SRC:EIA-03` PADD utilization troughs [U on shape] on a held-out span with uniform-timing negative control | M4 |
 | KILL-INTEG-PSTAR | On seeded slates varying S and TAN, the integrity term changes the CVC ranking in less than the pre-declared fraction → keep the ledger for Reliability seasons only and drop the P* column (IW-01 TARGET 4) | M4 |
diff --git a/planning/plan_parts/08_partV.md b/planning/plan_parts/08_partV.md
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ -1367,5 +1367,5 @@
 | Blending/giveaway (IW-07) | δ $0.10/bbl **of blended gasoline** on a 100 kb/d pool (= $10k per operating day, or $0.05/bbl crude at 200 kb/d on the same days); σ_diff $40k/d [U] | (2.8016·4)² = **125.58** equivalent independent days, or **0.69–1.72** 365-day exposure years at a ×2–5 design effect (0.72–1.79 on 350 operating days) | (3.8574·4)² = **238.07** equivalent independent days, or **1.30–3.26** 365-day exposure years at ×2–5 (1.36–3.40 on 350 days) | **First powered lever**; HYPOTHESIS, TOY (C072; FE-25 as corrected in R2: 1.30–3.26 is the unrounded dev range × 1.8957). G-GYM-12 (§66.9; BD-340) measures σ_diff and runs the planted-bias control, zero-bias placebo and FOIL-4. One long path supplies only one seed cluster: size the test with independent season clusters and a pilot on the declared season length (R2-cod_1-12) |
 | Reliability | λ = 4/yr, mean $5M, CV 1.5: arm annual variance 4·(5² + 7.5²) = 325 ($M)², SD $18.03M; δ $10M/yr. Paired variance 650(1 − ρ) ($M)², ρ = .5 to 0 [U] | **25.51–51.02** years per arm before episode rounding | **48.36–96.72** years per arm before episode rounding | TOY (C072), conditional on independent annual increments; behind KILL-GYM-MARK. Rounded to whole episodes: six-year episodes need **5–9** dev and **9–17** flagship paired seeds (30–54 and 54–102 years per arm); ten-year episodes 3–6 and 5–10. Wear, carry-over and shared market regimes break the independence; the pilot measures the annualized paired season contrast at the chosen episode length before activation (R2-cod_1-13) |
-| Turnaround timing shift (`DC-CAT-TA-TIME`, §21.11, §44.6; ±Δ ≤ Δ_max, scope and interval fixed) | TOY `$8.4–14M/event` [U]; price-driven window margin | Battery-dependent (CRN-paired like planning levers, subject to C072's price-exposure caveat) | Battery-dependent | TOY [U]; price-driven; activation per the rule below from M4 (hazard Δ computed below δ; FE-16 unchanged) |
+| Turnaround timing shift (`DC-CAT-TA-TIME`, §21.11, §44.6; scope and interval fixed) | TOY `$8.4–14M/event` [U]; price-driven window margin | Battery-dependent (CRN-paired like planning levers, subject to C072's price-exposure caveat) | Battery-dependent | TOY [U]; M4 activation per the rule below and §21.11's failure-cost bound on the declared barrel basis (FE-16 unchanged) |
 | Turnaround interval/scope (`DC-CAT-TA`) | δ and σ [U] | Battery-dependent | Battery-dependent | Gate on the chosen Reliability contrast and FE-21; no claim before a measured pilot |
 | Capital (`DC-CAPEX`) | TOY: $50M mean annual paired Δ, $300M annual paired SD [U], 15 years, γ = 1/1.08 (period-start cash) | Realized paths need 20.87–92.08 paired seasons, 313–1,381 season-years per arm before rounding | 39.57–174.56 paired seasons before rounding | Capital-season verbs at A1; the scored contrast uses sealed regime strata (§37.8). Use the pilot's between-seed SD for scored activation |
diff --git a/planning/plan_parts/09_partVI.md b/planning/plan_parts/09_partVI.md
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -1057,5 +1057,5 @@
 | DC-DEFER | deferral of PSM/MI/safety-critical items (`WoCriticality` PsmMi or SafetyCritical; class derived from the payload, §21.9); independent-layer deferrals are DC-MOC drafts | 1–0 | 3 | B | A1 | — | never | HA-DEFER-APPROVE; HA-MI-SIGNOFF | none |
 | DC-CRUDE | crude cargo, slate selection | 1 | 3 | C | A2 permanent | — | never | DoA; HA-CUSTODY-TICKET | none |
-| DC-CAT-TA-TIME (§21.11–§21.12; ratified, R3-agy_1-28) | turnaround timing shift (±Δ ≤ Δ_max inside a fixed cycle, scope and interval fixed; hazard Δ computed below δ) | 1 | 2–3 | C | A1–A2 | — | never | HA-MOC-APPROVE | none |
+| DC-CAT-TA-TIME (§21.11–§21.12; ratified, R3-agy_1-28) | turnaround timing shift within §21.11's Δ_max band, scope and interval fixed | 1 | 2–3 | C | A1–A2 | — | never | HA-MOC-APPROVE | none |
 | DC-CAT-TA | catalyst change-out; turnaround interval and scope | 0–1 | 3 | C | A1–A2 | — | never | HA-MOC-APPROVE; HA-PSSR; HA-PTW-ISSUE | none |
 | DC-MOC | MOC packages, procedures, PSSR | 0 | 3 | B | A1 | — | never | HA-MOC-APPROVE; HA-PSSR | none |
~~~

## R5-cod_1-07 · Medium · STRUCTURAL · Correctness

**Freeze the G-WAR-04 operating-characteristic denominator.** `09_partVI.md` §45.1–§45.4 and §45.9, “≥ 300 live salts”.

The fixed cap of 21 misses is sized for exactly 300 trials. With c = .95, pass probability is .9514 at 300, .6459 at 400 and .05013 at 600. The currently legal larger sample can therefore make the calibrated good-approver control fail almost all the time. The smallest repair is the terminal 300-salt panel whose OC is already tabulated, within FE-15's range. Freeze eligibility and inclusion order before outcome inspection and publish diagnostics beyond the panel. This leaves R4's G-WAR-05 and BET-14a distinction intact. Mirror the terminal denominator in §66.5 and the generated BD-233 acceptance reference.

~~~diff
diff --git a/planning/plan_parts/09_partVI.md b/planning/plan_parts/09_partVI.md
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -1213,5 +1213,5 @@
 | Earnable years | Lower bounds under a declared restart rule | **DERIVED** | DR-X5-6 |
 | Calibration step | e-process alarm at 1/α, or n ≈ 300 resolved fixed-slot forecasts; "0.8 from mining" deleted | **DESIGN** | DR-X5-4 (premise wrong; X5 L10) |
-| Approver step | OC curve over ≥ 300 live salts per approver-class, with ≤ 21 misses | **DESIGN** | DR-X5-5 |
+| Approver step | Terminal 300-live-salt OC panel per approver-class, with ≤ 21 misses (§45.4) | **DESIGN** | DR-X5-5 |
 | Version churn | SEV2 delegation needs a pinned principal with lifetime ≥ 2× the live requirement; otherwise E is SEV1-only | **DESIGN** | DR-X5-7; pinning feasibility [U] |
 | Demotion | Automatic, one event, no human; promotion only by the six steps | **DESIGN**, invariant (INV-WAR-6) | B4 §6.4 |
@@ -1227,5 +1227,5 @@
 | 3 Calibration | e-process calibration alarm never fires at 1/α **over ≥ n_min resolved forecasts** (n_min declared per class with the e-process's power against a declared miscalibration, e.g. a 10-point coverage shortfall), or ≈ 300 resolved fixed-slot forecasts pass NL-8 with ≥ 0.9 probability for a calibrated forecaster. Liveness: a planted forecaster with the declared miscalibration must trip the alarm within n_min on replay | α = 0.05 → threshold e = 20 | 206 |
 | 4 Gym precondition | sealed natural and stressed sets passed; zero anti-Goodhart flags; G-WAR-03 escalation scored | §36–§38 | gate record |
-| 5 Approver | salted-effect OC curve for the approver-class at budgeted volume | ≥ 300 live salts, ≤ 21 misses (§45.4) | G-WAR-04 fallback |
+| 5 Approver | salted-effect OC curve for the approver-class at budgeted volume | terminal 300 live salts with ≤ 21 misses (§45.4) | G-WAR-04 fallback |
 | 6 DoA signature | `HA-GRANT-SIGN` by a DoA holder with an SoD witness; worst case ≤ signer DoA; expiry ≤ 90 days (TARGET); SEV2 needs a pinned principal | live requirement 1.23 y for SEV2 daily → lifetime ≥ 2.46 y | 312, 308 |
 
@@ -1272,6 +1272,7 @@
 With 29 salts a good approver fails most of the time, so the fallback (halve the budget, cap A2 volume) would fire by
 default. FORL publishes the curve with the bound for each approver-class. **Acceptance rule
-(G-WAR-04):** predeclare the trial count (≥ 300) and require ≤ 21 misses. At a true catch rate c of
-0.95 / 0.93 / 0.90, 300/21 passes with probability 0.951 / 0.558 / 0.046. The 200/12 diagnostic gives
+(G-WAR-04):** predeclare the eligible live queue and its inclusion order. Assess one terminal panel of 300 live
+salts with ≤ 21 misses. An incomplete panel stays Pending. Later salts are reported separately. At a true catch rate
+c of 0.95 / 0.93 / 0.90, 300/21 passes with probability 0.951 / 0.558 / 0.046. The 200/12 diagnostic gives
 0.796 / 0.351 / 0.032 at the same catch rates. Simulated approver trials use §39.5's restricted view. The approver budget
 (GB-B4-2) is 2 h/day at 6 min per card → N_max = 20 cards/day per approver (`FORL-REF-311` above it); overflow is
@@ -1366,5 +1367,5 @@
 | ID | Statement | Phase |
 |---|---|---|
-| G-WAR-04 | Approver OC curve per class at budgeted volume: ≥ 300 live salts and ≤ 21 misses, with the curve and bound published (§45.4, FE-15) | M2-Pilot |
+| G-WAR-04 | Terminal 300-live-salt panel per class at budgeted volume: ≤ 21 misses, with the curve and bound published (§45.4, FE-15) | M2-Pilot |
 | G-WAR-05 | First grant: all six steps for one FORL-ledger class (DC-FCST, or DC-DQ flags) (BET-14a); under OPEN-OWN-01 (a) it is evaluated in shadow and no grant is signed | M2-Pilot (conditional; FE-13) |
 | G-WAR-06 | Version carry-over validated (BET-WAR-03); fallback: full re-earn per version, E limited to sub-weekly classes | M3 |
diff --git a/planning/plan_parts/08_partV.md b/planning/plan_parts/08_partV.md
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ -1586,5 +1586,5 @@
   private forecast are outside that view. `forl-arena` measures errors and catch rate after the act against sealed
   answers. G-SP-05 twin histories must produce identical decisions and delays on the same visible inputs and
-  noise key. §45.4 retains the approver gate at ≥300 trials and ≤21 errors. Handoffs use
+  noise key. §45.4 owns the live-salt approver gate and its denominator. Handoffs use
   `HandoffTarget::Principal(SimPrincipalId)`. A gym approval carries typed gym authority only. INV-WAR-3 prevents
   conversion to a real proof, and 309 refuses an attempted crossing.
~~~

## R5-cod_1-08 · Medium · STRUCTURAL · Correctness

**Route zero and full FI draws without a root search.** `04_partIII_b.md` §16.5 “bracketed Newton–bisection hybrid” and §16.9 G-PS-02.

For positive feed and finite c_k, the logistic split produces a sum strictly between zero and total feed. The two endpoints have no finite root. For two bins with one feed unit each and offsets ±1, even c_k = ±20 yields an endpoint residual of 6.36×10⁻⁹. A draw that is valid under the card, including zero when a draw is inactive, should conserve each bin without a false budget refusal. Validate an interior bracket and defined mass-rate residual scale, and keep §14.11's coupled ledger split. Point existing G-PS-02 and BD-300 at the endpoints and one infeasible negative control.

~~~diff
diff --git a/planning/plan_parts/04_partIII_b.md b/planning/plan_parts/04_partIII_b.md
--- a/planning/plan_parts/04_partIII_b.md
+++ b/planning/plan_parts/04_partIII_b.md
@@ -285,9 +285,10 @@
     r_i,k = d_i / (d_i + b_i) = 1 / (1 + exp(−(FI_k·ln α_i,k + c_k)))
 
-P^sat_i comes from bin boiling point and carried SG (Maxwell–Bonnell, O-06; or Lee–Kesler, card choice). For a draw
-rate D_k (an MV or by difference) the kernel solves Σ_i r_i,k f_i = D_k for c_k. The left side is monotone in c_k,
-so a bracketed Newton–bisection hybrid converges in ≤ 40 iterations to 1e-12 (FORL-REF-107 only on budget
-exhaustion). Each bin's element vector is apportioned between the two sides by the largest-remainder rule, so the
-column closes per bin. Free water goes to the overhead boot by a split card (free-water L1 below ~200 °C; RR6 §2).
+P^sat_i comes from bin boiling point and carried SG (Maxwell–Bonnell, O-06; or Lee–Kesler, card choice). Let
+F = Σ_i f_i on the declared draw-rate basis. After validating the request against the envelope, route all feed to
+bottoms for D_k = 0 and all feed to the draw for D_k = F > 0, with exact account transfers. With F = 0, a feasible
+zero request yields two zero outputs. D_k outside [0, F] is infeasible (110). For 0 < D_k < F, bracket and solve
+Σ_i r_i,k f_i = D_k using the card's registered mass-rate residual and a bounded Newton–bisection budget (107 on
+exhaustion). Apportion interior splits by §14.11. Free water follows the separate overhead-boot card (RR6 §2).
 
 The pumparound lever. **DESIGN.** Internal reflux above pumparound p falls as its duty rises:
@@ -403,8 +404,9 @@
   organic Cl feeds at one salt-removal setting) leaves organic Cl with the oil (R3-cod_1-27). Fail → that card is
   frozen (GATE-SP-01 rule).
-- **G-PS-02 Fractionation.** CDU/VDU FI cards reproduce L2 gap/overlap within a declared band over the validity box,
-  and O-05/O-06/O-16/O-17 pass. Wash-zone entrainment is a conservative full-stream draw: a zero-entrainment case and
-  the 110 t/d / 9.09 ppmw Ni witness of §16.6 (R3-cod_1-22). Fail → planner-equivalent L0 cut tables as truth,
-  labelled, no credit.
+- **G-PS-02 Fractionation.** CDU/VDU FI cards reproduce L2 gap/overlap within a declared band over the validity box,
+  and O-05/O-06/O-16/O-17 pass. FI fixtures exercise permitted zero and full draws, empty feed with zero draw,
+  a checked interior residual and an infeasible request. Wash-zone entrainment stays a conservative full-stream
+  draw with the existing zero-entrainment and 110 t/d / 9.09 ppmw Ni witnesses (§16.6). Fail → labelled L0 cut
+  tables as truth, no credit.
 - **G-PS-03 Gap realism.** On each M1 archetype, monthly yield gaps per major product fall in T-SP-GAP for every L1
   truth family, with an `IdentCert` per perturbation. Fail → the world is labelled stressed (BET-SP-4).
~~~

## R5-cod_1-09 · Medium · STRUCTURAL · Correctness

**Use the exact nested cost in the cross-part CVC example.** `03_partIII_a.md` §15.8 “$9.3051 exact” and “$1.1965/bbl”.

Multiplying the exact nested $9.3051/bbl input by 0.70 and 0.85 gives $6.51357 and $7.909335. The existing example labels 0.70 × $9.31 as exact, changing the displayed heavy-sour adjustment by one cent. Anchor the example to its declared $82.50/$86.10 netback P* and compute spot sensitivity from that basis. This preserves the $0.20 unresolved gap and the roughly $1.20 wrong-spot ranking. §8.6 currently repeats the unrounded spot P* and ranking gap, so the example is cross-part under the Round 5 definition. Point that mirror to the §15.8 fixture. The change leaves §29.3 as the only netback formula and keeps the finite-parcel bounds separate from dual sensitivity.

~~~diff
diff --git a/planning/plan_parts/03_partIII_a.md b/planning/plan_parts/03_partIII_a.md
--- a/planning/plan_parts/03_partIII_a.md
+++ b/planning/plan_parts/03_partIII_a.md
@@ -1181,5 +1181,5 @@
 > | Term | $/bbl |
 > |---|---|
-> | Σ Y·N (product slate at (29.1) netbacks, §29.3; RVO-only fixture audit line: spot value $95.42 less RVO on 0.70 bbl/bbl obligated domestic yield × $9.31 displayed nested RVOcost from §30.4 [$9.3051 exact] = $6.52 [$6.5170]; DER, yields TOY) | 88.90 |
+> | Σ Y·N (product slate at (29.1) netbacks, §29.3; RVO-only fixture: spot value $95.41357 less 0.70 × §30.4's exact $9.3051/bbl = $88.90; DER, yields TOY) | 88.90 |
 > | Σ B (sulfur and petcoke credits) | +0.35 |
 > | Σ C: H₂ 1.30, fuel 0.90, catalyst and chemicals 0.40, desalter and caustic 0.20, sulfur handling 0.30 | −3.10 |
@@ -1192,16 +1192,16 @@
 > against the best alternative — a light sweet crude with assumed 0.85 obligated domestic yield [U] — at (29.1) netbacks (§29.3)
 > versus the spot sensitivity column (decomposing the RVO-only difference in this fixture without creating a second
-> netback formula; 0.70 × $9.31 = $6.5170 and 0.85 × $9.31 = $7.9135; TOY, DER; R3-cc_A-01):
+> netback formula; 0.70 × $9.3051 = $6.51357 and 0.85 × $9.3051 = $7.909335; TOY, DER; R3-cc_A-01):
 >
 > | Grade | FOB price | P* at (29.1) netback | Netback headroom | Spot P* sensitivity | Spot headroom |
 > |---|---:|---:|---:|---:|---:|
-> | USGC heavy sour A (0.70 obligated yield, TOY) | $81.90 | $82.50 | $0.60 | $89.02 | $7.12 |
+> | USGC heavy sour A (0.70 obligated yield, TOY) | $81.90 | $82.50 | $0.60 | $89.01 | $7.11 |
 > | Light sweet alternative (0.85 obligated yield, TOY) | $85.70 | $86.10 | $0.40 | $94.01 | $8.31 |
 >
 > On (29.1) netbacks (§29.3), heavy sour A leads by **$0.20/bbl, which is inside δ = $0.25**, so the card reports
 > `Unresolved` and lists the binding rows instead of a recommendation. Valuing products at spot flips the ranking to
-> light sweet by **$1.1965/bbl** before rounding (≈ $1.20/bbl, **4.79 δ** ≈ 4.8 δ), a falsely `Resolved` call for the
-> wrong crude, and overstates heavy sour P* by $6.52/bbl (26.1 δ; $4.13–11.27/bbl across C070's $5.9–16.1/bbl RVO range
-> at 0.70 yield). The coker λ is degenerate over
+> light sweet by **$1.195765/bbl** before rounding (≈ $1.20/bbl, ≈ 4.8 δ), a falsely `Resolved` call for the wrong
+> crude, and overstates heavy sour P* by $6.51357/bbl (≈ 26.1 δ; $4.13–11.27/bbl across C070's $5.9–16.1/bbl
+> RVO range at 0.70 yield). The coker λ is degenerate over
 > $0.60–1.30/bbl. Every λ-dependent term moves with it, and quality risk is draws × coker λ (0.253–0.547), so the
 > **dual-sensitivity boundaries** are [82.00, 83.00] (82.50 ∓ 0.35 ∓ 0.147; exactly 82.0026–82.9974; DER). They explain
~~~

## R5-cod_1-10 · Low · MARGINAL · Clarity

**Use the archived dates in the Harvey example.** `10_partVII_appI.md` §49.6, “released about 2017-09-06”.

EIA's archived releases date the August 25 and September 1 observations to August 30 and September 7. The September 1 cutoff verdict is the same. This example can use an actual vintage instead of the five-day approximation. [EIA August 30 release](https://www.eia.gov/petroleum/supply/weekly/archive/2017/2017_08_30/wpsr_2017_08_30.php) · [EIA September 7 release](https://www.eia.gov/petroleum/supply/weekly/archive/2017/2017_09_07/wpsr_2017_09_07.php) · [EIA PADD 3 utilization series](https://www.eia.gov/dnav/pet/hist/LeafHandler.ashx?f=w&n=pet&s=w_na_yup_r30_per)

~~~diff
diff --git a/planning/plan_parts/10_partVII_appI.md b/planning/plan_parts/10_partVII_appI.md
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -722,9 +722,8 @@
 visible later than it truly was, never earlier.
 
-**Worked example (DESIGN, using RR5 facts).** A Harvey hindcast decision on 2017-09-01 (HC-10) may read PADD 3
-utilization for the week ending 2017-08-25 (96.0%), released about 2017-08-30. It may not read the week ending
-2017-09-01 (63.4%), released about 2017-09-06: that read refuses with 510. (Release dates are derived from the ~5-day
-WPSR lag; holiday shifts apply.) It may not read the PSM monthly revision for
-August either. A hindcast without a declared cutoff refuses with 713 (`hindcast_without_cutoff`). A rule edition
+**Worked example (DESIGN, EIA archived release dates).** A Harvey hindcast decision on 2017-09-01 (HC-10) may read
+PADD 3 utilization for the week ending 2017-08-25 (96.0%), released 2017-08-30. The week ending 2017-09-01 (63.4%)
+was released on 2017-09-07 after Labor Day. A read of that vintage at the cutoff refuses with 510. The August PSM
+monthly revision is later as well. A hindcast without a declared cutoff refuses with 713 (`hindcast_without_cutoff`). A rule edition
 announced after the decision refuses with 510 (subcase `rule_edition`; 811 is its alias and is never reissued).
 
~~~

## R5-cod_1-11 · Low · MARGINAL · Correctness

**Correct two intermediate property-card displays.** `03_partIII_a.md` §14.10 “25.841” and §15.4 “1,094.98 °R”.

The printed power is 13.5^1.25 = 25.8771957. The printed Maxwell–Bonnell coefficients at 40 mmHg and 437 °F give 1,094.94438 °R = 635.27438 °F. Both final rounded figures already used by the worked examples, 9.73 psi and 635 °F, reproduce. The intentionally wrong 572 °F still reproduces.

~~~diff
diff --git a/planning/plan_parts/03_partIII_a.md b/planning/plan_parts/03_partIII_a.md
--- a/planning/plan_parts/03_partIII_a.md
+++ b/planning/plan_parts/03_partIII_a.md
@@ -797,5 +797,5 @@
 > **Examples (DER; ORC-37).** Refutas: 50/50 wt of 10 cSt and 380 cSt gives VBN 23.575 and 36.876, mean 30.226, so
 > **42.16 cSt** (a linear mean would give 195 cSt). RVP: 70 vol% at 8.0 psi with 30 vol% at 13.5 psi gives
-> (0.7·13.454 + 0.3·25.841)^0.8 = **9.73 psi**, against 9.65 psi linear.
+> (0.7·13.454 + 0.3·25.877)^0.8 = **9.73 psi**, against 9.65 psi linear.
 
 **The registered-approximation rule.** The deliberately approximate L0 rules (linear BON, RVP^1.25, Refutas) are
@@ -989,5 +989,5 @@
 **Maxwell–Bonnell.** log10 P = (2663.129X − 5.994296)/(95.76X − 0.972546); T′_b = 748.1X/(1/T + 0.3861X − 0.00051606)
 (K form). The Watson correction is T_b = T′_b − 2.5·f·(K_W − 12)·log10(P/760). **ORC-06:** 437 °F at 40 mmHg with
-K_W = 12 gives 1,094.98 °R (635 °F). Using the K-form constants with °R gives 572 °F, which is the bug that typed units
+K_W = 12 gives 1,094.94 °R (635 °F). Using the K-form constants with °R gives 572 °F, which is the bug that typed units
 prevent.
 
~~~

## R5-cod_1-12 · Low · MARGINAL · Clarity

**Use the carry-cap argument at the right scale.** `07_partIV.md` §28.5, “a deep negative χ_t (a glut) drives F_SS − S_t above any linear carry”.

The ratio diverges as χ_t falls. At a fixed long-run level, the dollar spread tends to zero because both exponentials go to zero. With A = 0, ξ = 0 and e^{−κ(T−t)} = .5, the spread is .006693 at χ = −10 and .0000454 at χ = −20. (28.7) is still the right execution guard: test the dollar gap against the declared feasible carry at every curve mark. This corrects the R1-agy_1-04 explanation and keeps the cap and its existing G-MKT-05 liveness case.

~~~diff
diff --git a/planning/plan_parts/07_partIV.md b/planning/plan_parts/07_partIV.md
--- a/planning/plan_parts/07_partIV.md
+++ b/planning/plan_parts/07_partIV.md
@@ -167,8 +167,9 @@
 ```
 
-**Why the cap (DER; R1-agy_1-04).** Under (28.1), F_SS/S_t = exp((e^{−κ(T−t)} − 1)·χ_t + A(T−t)). The coefficient on
-χ_t is negative for T > t and χ_t is an unbounded Gaussian, so a deep negative χ_t (a glut) drives F_SS − S_t above
-any linear carry with positive probability. Uncapped, the kernel would hand any agent with tankage a riskless
-cash-and-carry profit, the exploit G-MKT-05 exists to catch, or refuse its own paths.
+**Why the cap (DER; R1-agy_1-04).** Under (28.1), F_SS/S_t = exp((e^{−κ(T−t)} − 1)·χ_t + A(T−t)).
+For T > t, deeply negative χ_t can give a large relative forward premium. The dollar spread is
+e^ξ_t·[exp(e^{−κ(T−t)}χ_t + A(T−t)) − exp(χ_t)]. Test that spread against the declared feasible dollar carry on
+every curve mark. An uncapped quote above it gives a cash-and-carry candidate when the requisite trades and storage
+are available. G-MKT-05 includes the planted case.
 
 **Basis is a logistics state.** WTI and inland grades are not products of the anchor; they are Brent less the cost
~~~

## Appendix A · Arithmetic and contract checks

I used Python 3.15.0 with SciPy 1.18.1, exact integers or rational arithmetic where a ledger depends on exactness,
and explicit binary64 calculations for the printed approximations. Values below inherit the plan's TOY,
HYPOTHESIS or TARGET status where applicable. The Python sizing numbers assume the stated independence and
denominators. Unverified empirical inputs, missing raw simulation outputs, unqualified method cards and licensed
editions retain **[U]**. No numerical check here establishes refinery, live-approver, production gate or market
performance.

| Source | Recomputed result |
|---|---|
| §13.2–§13.9 | Gross-volume sizing $1.08M/day. At 850 kg/m³, 1.12616M kg/h and 135.139M kg/tank, corresponding to 2.703×10¹² J/h and 3.243×10¹⁴ J at 2.4 MJ/kg. L1 212.38–707.94, L2 4.11–19.57 and L3 0.111–0.587 hourly refinery-years/core-hour from the printed rates. At 180/920 bins the printed terms sum to 193.40/12,278.25 µs against 193.5/12,277 from rounded timings. The hourly-fork requirement is 473.425 years/core-hour, and the 64×30 Day-clock step-only budget is 0.9863 s at the interim rate before event zoom. |
| §14.3–§14.8 | 180 five-degree bins and 900 one-degree bins. Dense payloads 26,352 B and 130,032 B. i128 fg headroom 1.7235×10¹⁰ years, i64 bulk H headroom 7.244 years. HDS extent 2,264,961,399 µmol with exact zero atom and mass residual. Integer-mg rounding loses 66.92388 µg in the HDS bin. Two 1 nmol H contributions sum to 2,015,880 fg. The sub-account split gives S=(1,2,1,0,0) with refractory S=(1,1,1,0,0). The TAN example gives 200,721,125 µmol acid equivalent and 6.42267 kg O. The 10-ppbw probe gives 31.48 mg/bin-hour on X4's separate equal-bin basis. |
| §14.9–§15.8 | Shrinkage 0.09720484%, standard blend volume 99,902.795 bbl and 32.643 °API; Refutas 42.16165 cSt; hydrocarbon RVP 9.72843 psi and the no-boost ethanol counterexample 7.49061 psi. ORC-05 TBP cuts 14.349/79.519/155.639/218.376/279.867/349.304/538.017 °F. ORC-06 is 635.274 °F. CVC P* bounds example [18,21], point P* $82.50 and dual sensitivity [$82.002632,$82.997368]. The light-sweet headroom is $0.40, so heavy sour leads by $0.20 before the spot sensitivity. Exact correction in R5-cod_1-09. |
| §16–§18 | The delayed 60-minute sample reaches 0.7364029 of gain. VDU entrainment 9.0909 ppmw. Binary Fenske minimum 6.42687 stages. G&H delayed-coker mass yields 32.00/10.68/18.15/39.17%. FCC intrinsic CO/CO₂ ratios 2.91354/4.12336/4.99496, heats 32.76164/9.19990 MJ/kg C and 119.94048 MJ/kg H. O-23 gives 216,460.887 atm³ and 0.09559143 in rate units, O-12 gives −0.791119. Aged HDS 12.2594 ppmw and +3.42045 °C on restoration. SMR 240.975 t H₂/d, stoichiometric 5.45759 kg CO₂/kg H₂ and 1,315.145 t process CO₂/d. |
| §18.7–§19.7 | Claus ceilings at r = .1, 2, 5, 10 are .13636, 1, .5 and .27273. SRU load 335.781 t S/d. Stack SO₂ 0.399626 or 11.98877 t/d; excess-trigger time 28.2057 min on the stated baseline and flare-only 27.24 min at 12 t/d. Fuel-gas fixture 150.818 kg SO₂/d and AP-42 cross-check 53.3638 kg CO₂/MMBtu. Flare 50.7708 t CO₂/d and 0.302107 t CH₄/d. Y-8 251,606.667 t/yr. CWT 66,567.3255 kt and 0.030045 t CO₂/CWT. |
| §20–§21 | Tank heel 30 kbbl, usable 440 kbbl; heel 6.383% of final volume. S_BN 59.894 with heel and 60.909 without; 7.5/82.5 kbbl transient boundaries. C_TL 0.99053169 with the fixture's zero offset, GSV 98,855.063 bbl, NSV 98,360.788 bbl, 13,292.373 t. Giveaway $70k/d and $52.5k/d recovery; predictive margin 0.184476 rather than 0.0825 ON under nonzero batch variation. Catalyst temperature rises 7.055/16.395/30.045 °C. Extra firing ~1,206–1,507 MMBtu/d, $1.320–2.475M/yr and 63.97–79.96 t CO₂/d. Cargo integrity −$0.08516/bbl on the illustrative inputs. UT model posterior 0.237113 ± 0.050767 mm/yr, the two displayed plug-in lives 10.543/7.797 yr. Conditional Weibull failure probability .904067 and turnaround window $8.4–14M. |
| §22–§23 | Flare event 0.25 t S and 0.49953 t SO₂. Seven 12-hour shifts = 84 h, thirteen 14-hour shifts = 182 h; 8–12% absence implies 4.348–4.545 FTE before further allowances. 61,300/130 = 471.54 workers/site on the printed aggregate basis; 60−20 = 40 cards/day over capacity. |
| §24–§27 | Confounded problem starts at rank one and correlation −.98875; k = 16 gives −.83416, k = 20 gives −.80564, k = 21 first clears −.80 at −.79895, k = 32 gives −.73494. Unit-variance equicorrelation case has 100/90.1 = 1.10988 Fisher information. i64 ns gives 292.271 years per side; Weibull MTTF 886.22693 h. First-failure weight .22944 vs .82109 fixed-exposure shortcut, Poisson second moment 4.24185 and ESS fractions .23575/.05558. ORC-14 optimum 860,275.862, terminal rounded feasible/dual bounds 860,271.84/860,275.902. ORC-24 WLS (96.6667,60.8333,35.8333), χ²=4.16667 and equal \|z\|=2.04124. Site case χ²=.642764, p=.422712; loss thresholds 698.889 t/d and 73.669 t/d for independent 90-day errors. 365×100 ms=36.5 s. |
| §28–§30 | −ln(.769)=.262664/month and 2.63891 months half-life. Daily-to-monthly volatility gap (0.132−0.095)/0.132 = 28.030%. IMP-1 signed-slack examples +.05 and −.05. RIN separation 4.2/finished E10 bbl, 4.66667/BOB bbl, $5.60/$8.35333 per BOB bbl and $204.4/$304.897M for 365 d at 100 kb/d BOB. Price lag $9.58667/$4.23333/−$6.94333 per bbl. Tariff multiplier 1.01429045. Nested/additive TOY $9.3051/$16.506 per obligated barrel. Effective-edition arithmetic from the plan's rates 1,106,700 RIN/day, $100,986,375/yr at a $0.25 move and $12.432714/bbl. Legacy $13.42572/$13.92191 and additive $18.84347/bbl. |
| §31–§33 | Title 500 kbbl, financing-policy recognition 420 kbbl. LIFO increment $34M, reserve $60M, remaining basis $266M, LCM $38M, liquidation charge $12M and illustrative tax deferral $12.6M. $80M inventory move and $270M covenant illustration reperform with its stated COGS assumption. Repurchase amounts $240/$270M. FA key 58 B and 48–288 company-years/machine-day ceiling before verification/availability costs. Capital causal vs clairvoyant $0/$20, exact three-factor Shapley (−25,+37.5,+47.5) and 512 subsets for nine factors. Actual eligible balances, fills, market behavior and FA verified-close throughput **[U]**. |
| §34–§37 | Printed planning SDs imply 776.846× on the designated contrast, and B7 rounded trim SDs imply 30,079.26×. 41 paired five-year seeds cost 410 branch-years cold. Daily/standing-order token arithmetic 24.090M/2.013M, company estimate 6.4515M/site-year and 2.36412B for the stated W2 shape including the desk. Terminal mark fixture 92.31163 across cadences, FOIL-2 −$1.092691M. Remaining 120-day outage $118.43566M under the named path. Nominal FOIL-1 upper bounds −0.20174/+0.22760 with plug-in powers .62560/.35895. TOST sizing 35/64 independent clusters. IW-27 continuous monthly E[H]=150.50056, P(H≤12)=.076884, P(H>120)=.449329, cap 691, expected capped 148.99780, tail coefficient 1.502755 months. Effective annual rate coded monthly gives 156.42358 months and cap 719. Zero-event bounds at n=100 .029513/.036217 with the one-/two-sided conventions. |
| §37.8 R4 carry | On the R4 one-year, 365-step, 1 MMbbl, $64→$80 day-one case, Δ=$9.84930771M, E=$15.99649353M, carry=−$6.14718582M. Recomputed the one-/eight-/365-step accounting identities within 10⁻¹² in $M. The price-flat carry is −$4.92055383M. This confirms R4-G2/G3's settlement. |
| §38–§40 | z-sums 2.8016/3.8574 and ratio 1.8957. N=30 MDEs in $M dev/flagship 0.42454/0.58453, 10.28109/14.15559 and 20.38828/28.07173. Giveaway needs 125.582/238.070 equivalent independent days. At design effect 2–5 and 365 d, exposure-year ranges .6881–1.7203 and 1.3045–3.2613. Reliability needs 25.509–51.018 and 48.358–96.716 years per arm before episode rounding. Capital PV $462.21185M and SD $753.77163/$1,583.12643M; dev 20.874–92.078 and flagship 39.571–174.556 whole-season equivalents before ceiling. Spending factors reproduce at 1/5/10/50/500. Five-candidate one-inversion Kendall τ=.8 with strict ranks. Importance-sampling quiet probability .9039208 vs capped .4746094. |
| §41–§47 | G-SG-01 pass probabilities reproduce at all three printed competence rates. G-SG-03 26/40 has type-I .040345 and power .945563 at p=.75, and 57/60 escalation at p=.95 passes .647281. G-SG-04 0/60 bound .048703. §43.6 expected buy $0.275M, EVSI $0.475M before the $0.01M cost, flip at .344828 and $45.5M notional. §42.6 32 monthly forks at 100 yearly/core-hour cost .026667 core-h. §45 one-sided upper bounds .049508/.009969 at n=59/299. 299×4.5=1,345.5 yr. Clean-run probability .407242 and expected 485.18 decisions from unrounded inputs. At observed class volume 4 cards/day, 300 salts at 10% need 750 days per approver. |
| §48–§52 and Appendix I | CSV and rendered table have the same 242 unique IDs, 36 P0 and 214 rows without Appendix I's ·U mark. D10-v2 tiers 142 A / 5 B-at / 1 B-sa / 88 C / 1 REF / 5 no data, 72 with `tu`. Per-family sizes 30/42/35/45/47/15/10/18. These are document inventory counts. The 10 archive order positions and 11-day EP-724 target lead reproduce. 98% of 124 means at least 122. Subpart MM TOY proxy gives 43.8 Mt at the midpoint example and 0.09132 t/bbl for a 10 Mt entry, below the declared review band. Compared the Harvey cutoff with EIA's release dates in R5-cod_1-10. Bulk source health, vintage availability outside that fixture, archive delivery, terms and unpublished data **[U]** where not separately verified. |

### Historical TOY replays

- The saved LC-1 script reproduces +128,232.460 µg, −15.500 µg and 0 µmol under its three encodings over 100,000
  ticks. The S-only exact transfer quanta are 50,000 µmol for mg and 50 µmol for µg bins. The replay is evidence for
  the printed Python fixture. The Rust freeze receipt remains **[U]**. `planning/brenner/evidence_scripts/3e92e239-fd61-461f-b904-b605017a447e/scratchpad/lc/lc1_c0_encoding.py`.
- B6's archived script reproduces −$38.20M/5 yr at 74.9×. X6's independent script reproduced +$87.6M/+58.4M/$0 per
  yr for the +15 kb/d dispatch alternatives and +$229.3M/5 yr at 404.8× for the tested continuous slope. Two printed
  tie-case rows differ from the rerun. Import-tie rerun +$1,160.3M/40.7/125.6× versus the plan's +$1,162.4M/41.5/122.8×.
  Export-tie rerun −$52.1M/21.7/443.7× versus −$51.7M/21.4/468.2×. The differences leave the documented sign
  sensitivity intact. The exact provenance of those two printed rows is **[U]**. Source scripts
  `planning/brenner/evidence_scripts/251cc9f6-d553-4e7b-a255-36877b22e207/scratchpad/scripts/t2_band_scale.py` and
  `planning/brenner/evidence_scripts/054720b1-6e2a-4f0d-90f0-00eb3d5c3769/scratchpad/scripts/x6_t2_recheck.py`.
- B2 T2c rerun with the specified 120-day/$150M failure reproduced raw quarter +$55.2M, marked quarter −$1.2M,
  40-year −$257M and paired SD $113M. Its quarter win fractions are .924 on both endpoints. The separate T2b model
  has different inputs and gives −$51.1M marked at a quarter. Neither replay supplies a held-out mark audit.
  Source directory `planning/brenner/evidence_scripts/95d1d6f9-f00c-446f-99ff-71c8294b4570/scratchpad/b2/`.

- B2 T1b rerun on 300 five-year episodes reproduced the contrast specificity. For the near-identical model pair,
  the printed rerun SDs 1.61/45.14 imply 786.1× and the script estimates 34 paired vs 25,984 unpaired episodes.
  The naive contrast gives 9.24× from SDs 14.88/45.22. The historical 41/31,578 and exact raw seed receipts
  remain **[U]** in this run. Source `planning/brenner/evidence_scripts/95d1d6f9-f00c-446f-99ff-71c8294b4570/scratchpad/b2/t1b_power.py`.

### Read-only validation

- `python3 -B assemble.py --check-only` — 72 sections in order, appendices A–L, 20,760 assembled lines.
- `python3 -B check_beads.py` — 347 beads, 1,051 edges, zero duplicates, unknown dependencies, cycles or later-phase dependencies.
- `python3 -B check_gates.py` — 228 registered gates, 284 checked gate keys, zero findings and zero gate-name warnings.
- These checks establish source structure and naming. The numerical fixtures above check predicate behavior on the
  stated inputs. M0–M6 implementation and empirical acceptance remain **[U]**.

### Python reproducer

Run from the project root with Python 3, NumPy and SciPy. The script reads the Appendix I table and source CSV and
prints its calculations to stdout.

~~~python
from collections import Counter
from datetime import date, datetime, timedelta, timezone
from fractions import Fraction as F
from itertools import permutations
from math import ceil, exp, gamma, log, log10, sqrt
from pathlib import Path
import csv

import numpy as np
from scipy.optimize import linprog
from scipy.stats import beta, binom, chi2, nct, norm, t

def report(label, *xs):
    print(label, *(f"{x:.9g}" if isinstance(x, (float, np.floating)) else x for x in xs))

def hamilton(n, weights):
    q = [n*F(w, sum(weights)) for w in weights]
    out = [int(x) for x in q]
    order = sorted(range(len(q)), key=lambda j: (-(q[j]-out[j]), j))
    for j in order[:n-sum(out)]:
        out[j] += 1
    return out

bbl = .158987
tank = 10**6*bbl*850
hour = tank*.2/24
fy = lambda dt: 3600/(8760*dt)
report("§13 scale/speed", .06*200000*90, hour, tank, hour*2.4e6, tank*2.4e6,
       fy(193.5e-6*10), fy(193.5e-6*3), fy(.01*10), fy(.007*3), fy(3.7), fy(.7))
report("§13 compositions", 2*51.8+10*6.78+25*.88, 2*298+10*1158+25*4.09,
       fy(193.5e-6), fy(.012277), 193.5e-6*8760*5,
       64*720*3600/(8*5*8760), 64*30*36/(8*8760))
report("§14 payload/headroom", *(8*(n*18+27*2) for n in [180,900]), (2**127-1)/(tank*.2*365.25*1e18),
       (2**63-1)/(tank*.13*1e9/1.00794)*5/365.25)
S, H = 32060000, 1007940
n = round(F(992,1000)*2283227217)
terms = [n*(2*H-S), n*(2*H+S), -4*n*H]
assert sum(terms) == 0
report("§14 HDS/grains", n, terms, (abs(terms[0])%10**9)/1e6, 2*H, hamilton(1000001,[4127,3311,2562]),
       hamilton(4,[1,3,3,0,0]), hamilton(3,[1,3,3,0,0]), hamilton(1,[1,3,3,0,0]))
bin_kg = 40000/24*bbl*850*.025
acid = 2*bin_kg*1000/.0561056
report("§14 TAN/trace", bin_kg, acid, 2*acid*15.999e-9,
       100000*136/24/180*1e-8*1e6, 31e6/200.59, 31e6/74.9216)
shr = 4.86e-8*5*95**.819*(86.5-30.7)**2.28
sg = lambda api: 141.5/(api+131.5)
api_blend = 141.5/((5*sg(86.5)+95*sg(30.7))/(100-shr))-131.5
vbn = lambda v: 14.534*log(log(v+.8))+10.975
report("§14 shrink/blends", shr, 1e5*(1-shr/100),api_blend,
       vbn(10),vbn(380), exp(exp(((vbn(10)+vbn(380))/2-10.975)/14.534))-.8,
       8**1.25,13.5**1.25, (.7*8**1.25+.3*13.5**1.25)**.8, (.9*8**1.25+.1*2.3**1.25)**.8)
d86 = [91,128,174,218,267,330,415]
cuts = [None]*7
cuts[3] = .87180*218**1.0258
for j,(a,b) in enumerate([(7.4012,.60244),(4.9004,.71644),(3.0305,.80076),(2.5282,.82002),(3.0419,.75497),(.11798,1.6606)]):
    change=a*(d86[j+1]-d86[j])**b
    if j<3:
        continue
    cuts[j+1]=cuts[j]+change
for j,(a,b) in reversed(list(enumerate([(7.4012,.60244),(4.9004,.71644),(3.0305,.80076)]))):
    cuts[j]=cuts[j+1]-a*(d86[j+1]-d86[j])**b
lp=log10(40)
mbx=(lp*.972546-5.994296)/(lp*95.76-2663.129)
mb=lambda temp: 748.1*mbx/(1/temp+.3861*mbx-.00051606)
report("§15 ORC-05/06", [round(x,3) for x in cuts], mb((437+459.67)/1.8)*1.8,
       mb((437+459.67)/1.8)*1.8-459.67, mb(437+459.67)-459.67)
pstar = sum([88.90,.35,-3.10,-1.45,-1.80,-.40])
rvo = 42*(.006*3+.045*2+.009*1.95+.080*1.20)
report("§15 CVC", pstar, .7*rvo, .85*rvo, .15*rvo-.2,
       pstar-.35*(1+.4/.95),pstar+.35*(1+.4/.95),pstar-.35*(1+.4/.95)-.65)
report("§16/17 delay/cut/coke/FUG",1-exp(-40/30),10/110*100,2*log(19)/log(2.5),
       *[2512*exp(-6240/(x+273.15)) for x in [650,700,730]], 393.5/12.011,110.5/12.011,241.8/2.016)
report("§16 FI no endpoint bracket", sum(1/(1+exp(-(k+v))) for v in [-1,1] for k in [-20]),
       sum(1/(1+exp(-(k+v))) for v in [-1,1] for k in [20]))
smr=100e6/836.6*2.016/1000
so2=64.06/32.06
report("§18/19 SRU & SMR", smr,44.01/(4*2.016),100e6/836.6*44.01/4000,200000*bbl*880/1000*.02*.6,
       .2*so2, 6*so2, .227/((6-.2)*so2)*1440, .227/12*1440, 2_000/849.5*64.06)
report("§19 emissions/CWT", 120000*.45359237/1020,1e6/849.5*.98*44.01/1000,
       1e6/849.5*.02*.8*16.04/1000, 10e6*7.3*.001*.94*44/12, 1.0183*61985+298+.315*10000)
ctl=exp(-341.0957/850**2*20*(1+.8*341.0957/850**2*20))
report("§20 custody/heel",ctl,99800*ctl,99800*ctl*.995,99800*ctl*.995*bbl*.850,
       30/470,(330*45+140*95)/470,(300*45+140*95)/440,30*.2/.8,330*.2/.8)
report("§20 giveaway", .2*3.5*1e5, .15*3.5*1e5, 1.65*sqrt(.05**2+.1**2))
ut_sd=sqrt(2)*.25/6
ut_var=1/(1/.1**2+1/ut_sd**2)
ut_mean=ut_var*(.2/.1**2+.25/ut_sd**2)
report("§21 condition", *(1/(1/613.15+8.314462618/1e5*log(a))-613.15 for a in [.8,.6,.4]),
       (.25*30/365*2e6+.0002*50e6)/600000, ut_mean,sqrt(ut_var),2.5/ut_mean,2.5/(ut_mean+norm.ppf(.95)*sqrt(ut_var)),
       1-exp(-(7/5.5)**4+(4/5.5)**4), 70000*40*3,70000*40*5)
report("§22/23 flare/crew",2*3/24*so2,7*12,13*14,4/.92,4/.88,61300/130,60-20)
for k in [0,16,20,21,32]:
    J=np.array([[1,1],[0,1]])
    Q=np.diag([.032**-2,k/.2**2])
    C=np.linalg.inv(np.eye(2)/.3**2+J.T@Q@J)
    M=C@J.T@Q@np.array([.4,.3])
    report("§24 posterior",k,M.tolist(),np.sqrt(C.diagonal()).tolist(), C[0,1]/sqrt(C[0,0]*C[1,1]))
report("§25 time/IS",(2**63-1)/1e9/(365.25*86400),1000*gamma(1.5),
       .15*exp(1.7*.25), .15*exp(1.7), exp(1.445),exp(-1.445),exp(-2*1.445))
for v,s in [([100,60,35],[2,1,1]),([14000,13500,300],[35,202.5,100*sqrt(2)])]:
    y=np.array(v); A=np.array([1,-1,-1]); C=np.diag(np.square(s))
    var=A@C@A; residue=A@y
    report("§27 WLS", (y-C@A*(residue/var)).tolist(),var,residue**2/var,chi2.sf(residue**2/var,1),
           (norm.ppf(.975)+norm.ppf(.8))*sqrt(var), (norm.ppf(.975)+norm.ppf(.8))*sqrt(var/90))
lpopt=linprog([-24.3,-32.4],A_ub=[[.8,.44],[.05,.10],[.10,.36],[.05,.10]],b_ub=[24000,2000,6000,2500],
              bounds=[(0,28000),(0,15000)],method='highs')
report("§26 ORC-14",lpopt.x.tolist(),-lpopt.fun)
report("§28 carry/log/impact", exp(-10*.5)-exp(-10),exp(-20*.5)-exp(-20),log(2)/(-log(.769)),
       (.132-.095)/.132, (10-5)/100,(10-15)/100)
ts = [117.29,107.14,85.40,83.76,91.08,114.16]
report("§29 price lag",*[sum(ts[i]-ts[i-L] for i in [3,4,5])/3 for L in [1,2,3]])
report("§29 RIN separation/tariff", 4.2/.9, 4.2/.9*1.2,4.2/.9*1.79,4.2/.9*1.79*1e5*365,
       262.8/257.7-.0055)
report("§30 RVO", rvo,42*(.006*3+.045*2+.06*1.95+.14*1.2), 170000*42*.155,
       170000*42*.155*.25*365,42*(.0079*3+.0524*1.95+.0039*1.95+.0908*1.79),
       25.82/150,26.81/150,26.81/.155*.0524)
A = [[1,0,0,0],[0,1,0,0],[1,1,1,0],[1,1,1,1]]
floors = [.006,.045,.060,.140]
def rvo_lp(d6):
    return linprog([3,2,1.95,d6],A_ub=-np.array(A),b_ub=-np.array(floors),bounds=(0,None),method='highs')
assert rvo_lp(-.01).status == 3
report("§30 LP cases",42*rvo_lp(1.20).fun, rvo_lp(-.01).message)
base=4*70; new=4.4*85; layer=(4.4*70-base)*85/70; rem=3.8*70
report("§31 book",220+200+50+30,220+200,layer,new-base-layer,rem,rem-3.8*60,
       layer+14-.6*60,(new-base-layer)*.21,20*4,350-20*4)
V={0:0,1:-20,2:30,4:40,3:5,5:15,6:90,7:60}
shares=Counter()
for path in permutations([1,2,4]):
    before=0
    for k in path:
        shares[k]+=(V[before|k]-V[before])/6
        before|=k
report("§32 Shapley",dict(shares),2**9)
g0=exp(-.08/12); ge=1.08**(-1/12); cap=ceil(log(.01)/log(g0))
report("§37 cadence/FOIL2",*[100*exp(-.08/n) for n in [1,4,12,365]],-61*exp(-.02), -1.1*g0)
report("§37 positive PV / t0",100*g0, -100+100*g0, 1e6*64*(1-exp(-.08)))
report("§37 horizons",1/(1-g0),1-g0**12,g0**60,g0**120,1/(1-ge),
       ceil(log(.01)/log(ge)),cap,g0**cap,(1-g0**cap)/(1-g0),g0**cap/(1-g0))
for p in [.05,.025]:
    report("§37 zero-violation",1-p**.01, [ceil(log(p)/log(1-f)) for f in [.05,.01,.001]])
report("§37 TOST",*(ceil((2*(norm.ppf(1-a)+norm.ppf(1-(1-p)/2)))**2) for a,p in [(.05,.8),(.01,.9)]))
ww=np.array([1.08**-i for i in range(15)])
delta=50*sum(ww)
pair=[(.05,.80),(.01,.90)]
zs=[norm.isf(a/2)+norm.ppf(p) for a,p in pair]
for rho in [0,.7]:
    sd=300*sqrt(ww @ np.array([[rho**abs(i-j) for i in range(15)] for j in range(15)]) @ ww)
    report("§38 capital",rho,delta,sd,*[(z*sd/delta)**2 for z in zs])
for sd in [.83,20.1,39.86]:
    for z,(a,p) in zip(zs,pair):
        ns=[]
        nts=[]
        for x in [.25,.1]:
            d=x*54.79
            ns.append(ceil((z*sd/d)**2))
            for n0 in range(2,1000):
                cv=t.isf(a/2,n0-1)
                nc=d*sqrt(n0)/sd
                if nct.sf(cv,n0-1,nc)+nct.cdf(-cv,n0-1,nc) >= p:
                    nts.append(n0)
                    break
        report("§38 MDE/N",sd,a,z*sd/sqrt(30),z*sd/sqrt(30)/54.79,ns,nts)
report("§38 lever examples",*[16*z*z for z in zs],*[6.5*z*z for z in zs],*[3.25*z*z for z in zs])
for a,p in pair:
    largest = max(k for k in range(400) if beta.ppf(.95,k+1,400-k) <= 2*a)
    report("§38 G-GYM-05",a,largest,beta.ppf(.95,largest+1,400-largest),
           binom.cdf(largest,400,a),binom.cdf(largest,400,2*a),
           binom.cdf(int(400*a),400,a))
report("§38 witnesses", beta.ppf(.95,25,376),24/400, .98**5, (1-.02)/(1-.25), ((1-.02)/(1-.25))**5,2*.75**5)
report("§39/43 card",.75-.25*1.90,.75-(.75-.25*1.90),1/2.9,650000*(73.2-3.2),int(5*8/.6),
       datetime.fromtimestamp(1741932000,timezone.utc).isoformat(),32/12/100)
for n,k in [(29,0),(46,1),(100,4),(200,12),(300,21),(400,21),(600,21)]:
    report("§45 OC",n,k, *[binom.cdf(k,n,1-c) for c in [.95,.97,.93,.90]])
report("§45 duration/thresholds",120/6,300/(20*.1),300/(20*.05),300/(4*.1),299*4.5,
       .997**299,(1-.997**299)/(.003*.997**299))
root=Path("planning")
with (root/"research/R5_public_data_catalog.csv").open(newline="") as source:
    catalog=list(csv.DictReader(source))
report("§49/50 cells/clock",300000*365*.4,10e6/(300000*365),ceil(.98*124),
       (date(2026,12,31)-date(2026,12,20)).days,
       (date(2017,9,1)+timedelta(days=5)).isoformat(),
       (date(2017,9,1)+timedelta(days=6)).isoformat(),100/(100+20))
report("Appendix I CSV",len(catalog),Counter(x["priority"] for x in catalog),Counter(x["verification_method"] for x in catalog))
report("§49 reconstructed revision", *[(date(2025,1,31)+timedelta(days=d)).isoformat() for d in [60,100,150]])

import math
import re
from collections import defaultdict
catalog={row['id']:row for row in catalog}
files = sorted(p for p in (root/"plan_parts").glob("[0-9][0-9]_*.md") if 3 <= int(p.name[:2]) <= 10)
source={p.name:p.read_text() for p in files}
for name,text in source.items():
    body=text.splitlines()
    print(name,len(body),sum(bool(re.search(r"\d",line)) for line in body),
          sum(line.startswith('### ') for line in body))
app=source["10_partVII_appI.md"].split("## Appendix I ·",1)[1]
bodies=defaultdict(list)
for line in app.splitlines():
    m=re.match(r"^\| `SRC:([A-Z]+-\d+)` \| ",line)
    if not m:
        continue
    x=line.split(' | ')
    if len(x)==11:
        bodies[m[1].split('-')[0]].append((m[1], x[-3], x[-2],x[-1]))
flat = {row[0] for rows in bodies.values() for row in rows}
print("ID symmetric difference",sorted(flat ^ catalog.keys()))
for f, rows in bodies.items():
    p0=sum(catalog[uid]['priority']=='P0' for uid,_,_,_ in rows)
    verified=sum('·U' not in proof for _,proof,_,_ in rows)
    pt=Counter(terms.split('/')[0].split()[0] for _,_,terms,_ in rows)
    tu=sum(bool(re.search(r'\btu\b',terms)) for _,_,terms,_ in rows)
    print(f,len(rows),p0,verified,dict(pt),tu)
print("3a/3b §49 example unchanged clean & 20 extras",100/(100+20))
print("CVC exact",float(F('88.90')+F('.70')*F('9.3051')),
      float(F('82.50')+F('.70')*F('9.3051')),
      float(F('86.10')+F('.85')*F('9.3051')),
      float(F('.15')*F('9.3051')-F('.20')))
print("§28 moments", -math.log(.769),math.log(2)/(-math.log(.769)),.136,.915*118,.593*118)
print("R4 carry/price-flat fixture")
for days in (1,8,365):
    r, P, N = .08, 64, days
    d=[math.exp(-r*i/N) for i in range(N+1)]
    prices=[P+16*(i>0) for i in range(N+1)]
    e=sum(d[i]*(prices[i]-prices[i-1]) for i in range(1,N+1))
    s=d[-1]*prices[-1]-prices[0]
    k=sum(prices[i-1]*(d[i]-d[i-1]) for i in range(1,N+1))
    assert abs(s-e-k)<1e-12
    print(days,s,e,k)
print("FOIL1",norm.cdf(-1.238/.630),
      *[(-1.238+norm.isf(a)*.630,norm.cdf(1.238/.630-norm.isf(a))) for a in [.05,.01]])
for i in [1,5,10,50,500]:
    a=.05/(i*(i+1))
    print("spending",i,a,((norm.isf(a/2)+norm.ppf(.8))/(norm.isf(.025)+norm.ppf(.8)))**2)
print("G-GYM-05 dev observed boundary",beta.ppf(.95,21,380),beta.ppf(.95,30,371))
print("R4 G-SG-03 two-side stated percentile numbers", binom.sf(25,40,.50),binom.sf(25,40,.75))
def h(a,b,eta,beta): return 1-math.exp(-((b/eta)**beta-(a/eta)**beta))
print("TA expected loss toy check 100M",h(4,4.1,5.5,4),h(4,4.1,5.5,4)*100e6)
print("Bayes UT full state approx",2.5/.2371134)
print("RIN mix",42*(.072133333333*1.95+.10*1.79),
      42*(.072133333333*1.95+(26.81-10.82)/150*1.79), 42*(.0721*1.95+.1721*1.79))
print("HDS age / pressure local percent", (200.2/172.8-1)*100,(172.8/200.2-1)*100)
for a in [.05,.01]:
    lam=29.27/39.86
    print("LP sample counts", [math.ceil(((norm.isf(a/(2*i*(i+1)))+norm.ppf(.8 if a==.05 else .9))/lam)**2) for i in [5,50]])

print("§17 G&H",1.6*20,7.8+.144*20,11.29+.343*20,100-(1.6*20+7.8+.144*20+11.29+.343*20))
print("§17 O-23",exp(46.15-46045/1359.67),exp(23.21-34750/1359.67))
A=(log10(800)-log10(100))/(45-25)
print("§17 O-12",(20-500*A)/(1+50*A))
sa=.01+.9*(10**-.5-.01)
print("§18 HDS age",sa**-2,1/(1/623.15-log(1/.9)/12027)-623.15)
print("§18 stoich ceilings",[3*min(x/2,1)/(x+1) for x in [.1,2,5,10]])
fired = [200000*.158987*850*20*cp/1_055_055.85262/.85 for cp in [2,2.5]]
print("§21 fouling",fired,[p*53.06/1000 for p in fired],[p*u*365 for p,u in zip(fired,[3,4.5])])
print("§26 budgets",365*.1,365*.01,12*.1,12*.01)
print("§31 FA", ceil(256/5)+6, 1440/30,1440/5)
print("§34 CRN summary",(45.71/1.64)**2,(143.95/.83)**2,41*5,2*41*5)
print("§35 tokens", 4*8760*16500,4*365*16500,122*16500,391*16500,360*391*16500+120*21*16500)
print("§37 outage",365*(1-exp(-.08*120/365))/.08)
print("§39 Kendall tau",(9-1)/10)
print("§41 OC 20/18",[binom.sf(17,20,p) for p in [.95,.90,.80]])
print("§41 OC 40/36",[binom.sf(35,40,p) for p in [.95,.90,.80]])
print("§41 OC 60/57",binom.sf(56,60,.95),1-.05**(1/60))
print("§45 one-sided upper",1-.05**(1/59),1-.05**(1/299))
~~~
