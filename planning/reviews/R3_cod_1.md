# Round 3 review · cod_1 · Parts III and IV

Reviewed `03_partIII_a.md` through `07_partIV.md` against the spine, both dispositions and the R2 sweep. Diffs target the part sources under `planning/plan_parts/`. Gate and bead owners named below should mirror any adopted predicate. [U] marks unresolved inputs. The appendix records representative independent recomputations.

## R3-cod_1-01 · Critical · Correctness

**Target** — `05_partIII_c.md` §20.6, “whose every required test is complete and inside spec”.

**Rationale** — At 08:00 the lab collects a passing sample, at 09:00 the tank is topped up, and at noon the human releases the morning sample. The written predicate lets noon cargo inherit morning quality. A quality generation and release coverage fit DR-02's existing no-product-cohort default. Lift reservations must share the same atomic check, including Class-7 standing orders. Extend G-TANK-01 and the 403 arm in INV-TANK-04 with an honest partial draw, the delayed result and two competing lifts that exhaust the covered quantity.

```diff
@@ §20.6 CertificateOfAnalysis @@
-pub struct CertificateOfAnalysis { id: CertificateId, tank: TankId, sample: SampleId, tests: Vec<TestResult>,
-    method_edition: Vec<MethodRef>, verdict: SpecVerdict, prepared_by: Principal, released: Option<HumanActRef> }
+pub struct CertificateOfAnalysis { id: CertificateId, tank: TankId, sample: SampleId, tests: Vec<TestResult>,
+    sampled_generation: TankQualityGeneration, covered_quantity: Qty, spec_digest: Digest32,
+    method_edition: Vec<MethodRef>, verdict: SpecVerdict, prepared_by: Principal, released: Option<HumanActRef> }
@@ §20.6 lifting @@
-whose every required test is complete and inside spec, and only by a named human role-holder (`HA-COA-RELEASE`).
+whose every required test is complete and inside spec, and only by a named human role-holder (`HA-COA-RELEASE`).
+The release binds the sample's quality generation, lifting spec and covered quantity. Receipts, reblends and changes
+that can alter drawn quality invalidate that generation. A homogeneous draw may retain it and decrement the coverage.
+Validate the generation, effective spec and remaining coverage atomically at lifting. A stale release returns 403
+with the replacement sample requirement. Gym authority proves the same coverage using the gym approval type.
```

## R3-cod_1-02 · Critical · Correctness

**Target** — `07_partIV.md` §32.3, “recourse y(ω) chosen after each StageGate reveals its InfoKeys”.

**Rationale** — A whole-path decision vector allows different actions on scenarios with identical evidence at an early stage. A TOY tree with a 50% success reveal next year and an irreversible $60 payment today for a potential $100 gives causal value $0 and clairvoyant value $20. A reduced tree must carry node probabilities into CVaR and expected value. Loss is currently in company dollars while expected gain is per share. Add the $0/$20 witness and independent policy replay to G-M4-CAP.

```diff
@@ §32.3 capital optimisation @@
-(32.1) max_{x ∈ {0,1}^n, y(ω)}  E_ω[ ΔNAV/share(x, y(ω), ω) ] − λ · CVaR_α[ −ΔNAV(x, y, ω) ]
-       s.t.  Σ_i c_i x_i ≤ budget;   for every ω and t: availability_t + cash_t ≥ liquidity floor   (INV-FIN-01)
-             stage-gate recourse y(ω) chosen after each StageGate reveals its InfoKeys; permit gates are requirements
-(32.2) CVaR (Rockafellar–Uryasev): CVaR_α = min_η { η + (1/((1−α)|Ω|)) Σ_ω max(0, L_ω − η) }   (an LP)
+(32.1) max_{x ∈ {0,1}^n, y(node)}  Σ_ω p_ω·ΔNAV_per_share(x, y, ω) − λ·CVaR_α[L]
+       L_ω = −ΔNAV_per_share(x, y, ω); declare the per-share convention for issues and buybacks.
+       s.t. Σ_i c_i x_i ≤ budget; for every ω and t: availability_t + cash_t ≥ liquidity floor (INV-FIN-01);
+            permit gates are requirements. At each StageGate, paths with the same available InfoKey history
+            share one recourse decision. Recompute this partition from availability stamps in independent replay.
+(32.2) CVaR_α = min_η { η + Σ_ω p_ω·max(0, L_ω − η)/(1−α) }, with normalized scenario weights.
+       Scenario reduction preserves node masses and the information partition. Replay the policy on the fresh
+       evaluation set and report every liquidity or permit breach alongside the risk statistic.
```

## R3-cod_1-03 · Critical · Correctness

**Target** — `03_partIII_a.md` §13.3 and §14.8, “Σ_x t_{s,x}·W_x / 10³” and “derived mass adds”.

**Rationale** — The R1 trace-carry fix closes atoms at nmol grain. The conversion back to integer picograms still truncates. With W_H = 1,007,940 pg/µmol, 1 nmol H weighs 1,007.940 pg and a 1+1 nmol split gives 2,014 pg after separate truncations versus 2,015 pg before splitting. The same issue applies to a signed water carry. This can create a C0 fault from an honest split. Preserve the field widths and refine the derived mass unit. This is a consequence of FE-01 and the accepted grain decision.

```diff
@@ §13.3 mass identity @@
-    m(s) = Σ_c Σ_e n_{s,c,e}·W_e  +  Σ_k n_{s,k}·W_k  +  10⁶·Σ_c other_µg(s,c)  +  Σ_x t_{s,x}·W_x / 10³   [pg]
+    m_fg(s) = 10³·(Σ_c Σ_e n_{s,c,e}·W_e + Σ_k n_{s,k}·W_k) + 10⁹·Σ_c other_µg(s,c)
+              + Σ_x t_{s,x}·W_x + Σ_k carry_k·W_k                                      [fg]
@@ §14.8 trace accounting @@
-grain is rounded; derived mass adds Σ_k carry_k·W_k/10³ pg, like a trace.
+grain is rounded. Use §13.3's exact femtogram numerator throughout closure and origin accounting. Derived pg is
+a converted view. Split and recombine a one-nmol residual and test opposite-signed carries in G-SP-01.
```

The schema integrator should rename derived-mass, receipt and origin-account unit annotations together and check lifetime bounds at the new scale. The bulk-only §14.5 illustration can still display integer pg.

## R3-cod_1-04 · Critical · Correctness

**Target** — `07_partIV.md` §30.4, “A retired RIN counts toward every category” and “D7 and waiver credits enter as extra columns”.

**Rationale** — The nested treatment adopted in R1 is sound for the four-code TOY fixture. The general LP double-allocates D7 across cellulosic and BBD. The explicit exception in §80.1427(a)(3)(ii) resolves the [U]. With unit floors for both lower categories and two units of advanced and total, one D7 plus one D5 clears the written LP and fails the rule. The retirement ledger needs the same assignment as the costing model. [40 CFR §80.1427(a)(2)–(3)](https://www.ecfr.gov/current/title-40/chapter-I/subchapter-C/part-80/subpart-M/section-80.1427)

```diff
@@ §30.4 retirement @@
-       A retired RIN counts toward every category its D-code is eligible for (nesting).
+       A valid retired RIN can serve nested categories. A D7 unit can serve cellulosic or BBD, or neither
+       sub-obligation, plus its eligible advanced and total obligations. Record the use in the retirement witness.
@@ §30.4 compliance cost @@
-         RVOcost_t = 42 · min_q Σ_d P_{d,t}·q_d   s.t.  Σ_{d ∈ E(k)} q_d ≥ σ_{k,y} for each k,  q ≥ 0   ($/bbl)
+         RVOcost_t = 42 · min_q Σ_j P_{j,t}·q_j   s.t.  Σ_j A_{k,j}·q_j ≥ σ_{k,y} for each k,  q ≥ 0   ($/bbl)
+         A has edition-specific allowed-use columns, including the alternative D7 assignments below.
@@ §30.4 D7 assignments @@
-       D7 and waiver credits enter as extra columns of the LP; whether one D7 RIN may count toward both the
-       cellulosic and the BBD obligation is [U] against 80.1427(a)(2) and is a declared rule of the edition.
+       Split D7 use into cellulosic-assigned, BBD-assigned and upper-category-only quantities. Their sum is
+       the D7 quantity paid for and, for a holdings check, is bounded by available eligible vintage lots.
+       Apply separate edition-specific waiver use and category caps. Test that one D7 plus one D5 cannot
+       meet unit cellulosic and BBD floors, and that two correctly assigned D7 units can.
```

## R3-cod_1-05 · Critical · Correctness

**Target** — `06_partIII_d.md` §25.3–§25.4, “physics step results; tank and ledger commits”.

**Rationale** — The integration interval ends at t, but Class 0 closes before Class 3 commits that interval. On the pre-commit ledger, yield and inventory from [23:00, 00:00) land in the next month or vanish at season end. Separate interval settlement from effects effective at t. Preserve the R1 same-tick role order and the lead's ten classes. Test a 100 t last-interval charge, a trip at midnight and immediate termination at midnight. One-period and two-period closes must carry the 100 t once and produce identical total money.

```diff
@@ §25.3 integration and close @@
-3. Set t_now = t_next. Gather every item stamped t_now and sort it by (class, stable id) (§25.4).
+3. Settle the completed interval [t_now, t_next) atomically, with ledger entries attributed to that interval.
+   Its closing state is visible to Class 0. Then set t_now = t_next and sort boundary events by (class, stable id).
@@ §25.4 boundary priority @@
-| 0 Close | closes of periods ending at t | [s, e) closes before anything stamped e happens |
+| 0 Close | closes of periods ending at t, after completed-interval settlement | [s, e) includes its final interval before effects effective at e |
@@ §25.4 boundary commits @@
-| 3 Commit | physics step results; tank and ledger commits | state at t is settled |
+| 3 Commit | commits for discrete effects effective at t | Class 4 samples see these effects and the previously settled interval |
```

## R3-cod_1-06 · High · Correctness

**Target** — `03_partIII_a.md` §15.8, “a **range** from IPM analytic-center duals and the extreme duals”.

**Rationale** — R2's $82.00–83.00 arithmetic correctly propagates the stated coker multiplier. That local sensitivity cannot bound a finite-parcel solve. A degenerate optimal dual can vary while the primal objective is unique. A parcel can also cross several basis changes. If the candidate objective is in [120, 121] and the base is in [100, 102], certified bounds give [18, 21] regardless of backend. Subtracting freight from P* and comparing to a quote that includes identical freight also understates headroom. The two TOY PriceTo amounts are displayed boundaries. An executing offer needs the strict comparison on unrounded data and the actual price tick.

```diff
@@ §15.8 primary valuation and explanation @@
-`committed`. Exposure between the purchase's pricing window and processing goes to IW-06's variance pool, never into
-P*. It reports a **range** from IPM analytic-center duals and the extreme duals, and it applies three screens:
+`committed`. Exposure between the purchase's pricing window and processing goes to IW-06's variance pool. Measure
+both objectives at the same delivery point with the candidate invoice set to zero. Charge freight once, using a
+declared payer and price basis. For Q delivered barrels, each paired case gives [(L_with−U_base)/Q, (U_with−L_base)/Q]
+from certified bounds. Record the declared assay/scenario range and its coverage method separately from solver bounds.
+Use dual ranges for marginal explanations. Compute resolving price ticks against the strict unrounded headroom test
+and all feasible alternatives. Keep the two TOY prices as sensitivity boundaries. Apply three screens:
```

G-CVC-01 should change backend/basis on a degenerate fixture, require the same primal value when solved exactly, and verify that a top-ranked `PriceTo` offer actually resolves 204.

## R3-cod_1-07 · High · Correctness

**Target** — `03_partIII_a.md` §13.10, “raises the summed shadow price”.

**Rationale** — Reopen only the aggregation in R2-cc_1-10. Adding a hydrogen dual in $/kscf to an SRU dual in $/(t/day) has no physical interpretation. Re-expressing one row in scf changes the sum by an arbitrary factor. A fixed physical relief vector and the paired objective increment work even when a serial bottleneck masks a single row's value. Mirror §18.8, §24.11, §66 and BD-122.

```diff
@@ §13.10 G-SP-04 @@
-| G-SP-04 Swap-slate acceptance | on each M1 archetype, light-sweet → heavy-sour raises the summed shadow price of the sulfur chain (SRU, amine, H₂) and of the bottoms outlet present on that site (coker; on a `FuelsCrack` site, FCC-feed CCR/metals or fuel-oil sales), with ≥ 1 of them binding on heavy-sour (a binding on both slates passes); G-VV-RG3-04's slack case leaves them unchanged; one assay authority feeds every consumer. G-PS-05 (§18.8) is this row's sulfur-chain arm, not a second gate | stop gym release |
+| G-SP-04 Swap-slate acceptance | For each archetype register sulfur-chain and applicable bottoms-outlet relief vectors in physical units. Independently re-solve each named binding fixture with and without relief, comparing paired increments in $/period under light-sweet and heavy-sour. The engineered heavy-sour cases show increased relief value in the targeted group, with ≥ 1 binding passport there. Binding on both slates passes. A slack fixture gives zero relief value. Row rescaling leaves verdicts unchanged. One assay authority feeds every consumer. §18.8 points here for G-PS-05. | stop gym release |
```

## R3-cod_1-08 · High · Correctness

**Target** — `03_partIII_a.md` §14.11, “largest-remainder apportionment per column”.

**Rationale** — Independently rounding a sub-account and its parent fails even with the same weights. With S = 4, refractory S = 3 and child weights (1,3,3,0,0)/7, largest remainder yields S = (0,2,2,0,0) and refractory S = (1,1,1,0,0). R∘P holds for each field while the first child is impossible. The multiple carbon sub-accounts, well-mixed draws and synthetic acid/O floor need the same coupled treatment.

```diff
@@ §14.11 prolongation @@
-- **Prolongation P: `tbp5c-v1` → `tbp1c-v1`.** Distribute each parent's columns over its five children by shape
-  weights from the cumulative TBP curve (monotone interpolation), with largest-remainder apportionment per column.
+- **Prolongation P: `tbp5c-v1` → `tbp1c-v1`.** Distribute parent amounts using monotone cumulative-TBP weights.
+  Apportion disjoint conserved categories before deriving parent totals, for example refractory and nonrefractory S.
+  Enforce all coupled child bounds while allocating, including the declared synthetic acid/O constraint.
+  A map without a realizable integer allocation refuses 104. Reuse the bounded split for physical draws and tests.
+  G-SP-01 includes S = 4 and refractory S = 3 over (1,3,3,0,0)/7, with zero child bound violations.
```

## R3-cod_1-09 · High · Correctness

**Target** — `03_partIII_a.md` §14.7, “The set clears when the residual falls below τ_ret”.

**Rationale** — FE-01 requires retention whenever an origin reaches τ. At τ = 1%, 0.9% of grade X is discarded in one tick. Adding 0.3% of X next tick leaves 0.3% explicit and 0.9% residual while actual X exceeds 1%. A cut can also concentrate a previously undetectable share. The accepted n-ary rule fixes order within a step. Keep that rule and inline capacity.

```diff
@@ §14.7 residual policy @@
-**Residual policy (fail-closed).** If the residual share is ≥ τ_ret, two things happen. Any compatibility or
-contaminant screen treats the residual as the worst case of `residual_cards`. Any DC-CRUDE or commingling decision
-whose ranking depends on it returns 204 `decision_rank_unresolved`. The set clears when the residual falls below τ_ret,
-so there is no permanent ratchet.
+**Residual policy (fail-closed).** Keep exact per-origin contributions while an origin can re-enter that tank or a
+later split can concentrate it, or keep certified per-origin upper bounds and rehydrate from movement history before
+a threshold crossing. Apply the worst applicable card and 204 when the bound can change a compatibility or ranking
+verdict. A budget breach follows the existing origin refusal. G-TANK-01 covers 0.9% of X followed by another 0.3%
+of X on a later tick and a split that concentrates a previously sub-threshold origin.
```

## R3-cod_1-10 · High · Correctness

**Target** — `06_partIII_d.md` §24.7, “Accumulate I = Σ_t”.

**Rationale** — Instrument drift, analyzer corrections against a shared lab, and common calibration offsets induce cross-time and cross-channel dependence. With 100 measurements of one scalar, unit marginal variance and 0.9 equicorrelation, independent information is 100 while actual information is 100/(1+99×0.9) = 1.110. A physical unit change can also move a column across the relative rank cutoff. Preserve the DR-X4-15 joint and pairwise diagnostics and make them scale-aware. G-SR-IDENT should include the common-offset witness and equivalent ppm/fraction parameterizations.

```diff
@@ §24.7 joint information @@
-2. Accumulate I = Σ_t J_tᵀ R_t⁻¹ J_t. Find its rank with mining's relative tolerance of 1e-10 (`RANK_REL_TOL`,
-   `fmine-recon/src/identifiability.rs:22`).
+2. Stack sensitivities in frozen dimensionless parameter scales. Include nuisance directions such as meter
+   and analyzer bias. Whiten the stacked matrix with the validated joint observation covariance (or equivalent
+   state-space innovations), retaining cross-channel and cross-time errors. Form I = JᵀR⁻¹J in that scale and
+   declare the numerical rank tolerance and sensitivity check. Reduce to a sum of block terms when the
+   blocks are independent. Derive estimable contrasts from the data nullspace before applying priors.
```

## R3-cod_1-11 · High · Correctness

**Target** — `06_partIII_d.md` §24.7–§24.10, “earliest horizon at which” and “certified detection time for b_m is 11 days”.

**Rationale** — The 2.8016 multiplier is a design approximation for a specified alternative and normal test. Applied to an observed posterior mean it neither proves power nor distinguishes a tight prior from new evidence. The current test list also permits credit for one purchase when a pair is needed. Recomputed TOY correlations are −0.8342 at k = 16 and −0.7349 at k = 32. The 0.80 posterior-correlation screen first clears at 21. The 32-sample case establishes collection capacity. Preserve R2's passive and paid-test design, with null, delayed-result and missing-purchase controls in G-SR-IDENT-TEST.

```diff
@@ §24.7 detection and paid evidence @@
-4. Set the detection time τ_j as the earliest horizon at which |θ_j|/sd(θ_j) ≥ z_{0.975} + z_{0.80} = 2.80.
+4. Declare the gap contrast, minimum nonzero alternative, test, multiplicity or sequential looks, α and power.
+   Define τ as the first observation-availability horizon that passes the declared size and power checks on
+   independent null and seeded-alternative trajectories. A normal 2.8016 ratio is a fixed-look sizing probe.
@@ §24.7 paid design eligibility @@
-   `WithTests` is `IdentifiableWithTest`, listing the tests that identify it and their detection times.
+   `WithTests` is `IdentifiableWithTest`, carrying each qualifying design's full purchases, completed executions,
+   actor-visible observations and detection time. A joint design qualifies only after every required test is delivered.
@@ §24.7 paid claim @@
-  season. A claim on an `IdentifiableWithTest` parameter counts only for an agent that bought one of the listed tests,
+  season. An `IdentifiableWithTest` claim counts only after an agent completes one qualifying design,
@@ §24.10 TOY interpretation @@
-| 16 | 0.104 ± 0.058 | 0.295 ± 0.049 | −0.837 | refuse (> 0.80) |
-| 32 | 0.102 ± 0.047 | 0.297 ± 0.035 | −0.739 | identifiable |
+| 16 | 0.104 ± 0.058 | 0.295 ± 0.049 | −0.834 | correlation screen fails |
+| 32 | 0.102 ± 0.047 | 0.297 ± 0.035 | −0.735 | correlation screen passes |
@@ §24.10 detection interpretation @@
-At k = 32, b_m is detectable (0.297/0.035 = 8.5 ≥ 2.80), but b_a is not yet (0.102/0.047 = 2.2 < 2.80). At one sample
-per shift (three per day), k = 32 takes about 10.7 days, so the certified detection time for b_m is 11 days. Here an
-`InfoPurchase` of extra samples has value: the agent can buy its way out of the refusal.
+At k = 32 the posterior mean/SD diagnostics are 8.52 for b_m and 2.16 for b_a. The experiment uses about 10.7 days
+of collection capacity at three samples/day, plus release lag. A detection claim follows the prospectively tested
+contrast and its availability horizon.
```

## R3-cod_1-12 · High · Correctness

**Target** — `06_partIII_d.md` §27.4, “χ²_m” and “MDB_j”.

**Rationale** — Duplicate closure rows and unmeasured variables make m different from the number of independent testable restrictions. A duplicate copy of ORC-24's balance keeps γ = 25/6 and one degree of freedom, so it still detects at 5%. With independent meter errors, the normalized measurement statistic shifts by √W_jj/Σ_jj per unit raw meter bias. Using the residual SD directly can reward poor redundancy. With zero sensitivity the bias is undetectable even if the inferred quantity is observable. Šidák also requires a dependence justification here.

```diff
@@ §27.4 global test @@
-- **DESIGN.** Global test: γ = rᵀV⁻¹r ~ χ²_m, with V = AΣAᵀ.
+- **DESIGN.** Project out unmeasured variables as in RCN1, then whiten independent testable balance restrictions.
+  Use γ = rᵀV⁺r and χ² with df = rank(V) for the projected linear Gaussian model. Diagnose inconsistent exact rows
+  separately. Zero testable rank refuses the gross-error certificate with 201.
@@ §27.4 minimum detectable bias @@
-- **DESIGN.** Minimum detectable bias (`analyze_bias_power`): MDB_j = (z_{1−α/2} + z_{1−β})·σ_r,j.
+- **DESIGN.** Minimum detectable raw-meter bias equals the declared test's required noncentrality divided by
+  the whitened sensitivity of the injected bias, with no finite MDB at zero sensitivity. Use Bonferroni or a
+  validated joint-null cutoff when dependence is present. Record a separate bias-detection calculation for an
+  independently inferred scalar loss. G-M1-RECON adds duplicate and zero-redundancy controls.
```

## R3-cod_1-13 · High · Correctness

**Target** — `06_partIII_d.md` §25.6, “exact weights w” and “below 20% ESS”.

**Rationale** — The printed formula is exact for homogeneous Poisson intensity per unit time. For power-law NHPP the compensator uses T^β. For first-failure censoring, repairs, hazard covariates and competing risks it uses the realized at-risk intervals and intensities. At λ = 0.3 and λ′ = 2 on a one-year first-failure experiment, the no-failure likelihood ratio uses one year, but a path failing at 0.25 years uses one quarter. Preserve the FE-28 single tilt and point §21.8 here. A stress set cannot be relabelled a natural conditional sample merely because ESS is low.

```diff
@@ §25.6 event likelihood @@
-  - stressed sets tilt λ → λ′ with exact weights w = (λ/λ′)^N·exp(−(λ − λ′)T);
+  - stressed sets tilt one hazard family's predictable intensity h → h′. For the realized history use
+    log w = Σ_{tilted events i} log(h_i/h′_i) + ∫_{at risk}(h′−h) dt, conditional on the declared start.
+    Stop or reset each at-risk clock according to the mode's repair semantics and include censored intervals.
+    Keep common support, declare any other changed draw laws, and compute weights before aggregating episodes.
@@ §25.6 low-ESS behaviour @@
-  - below 20% ESS, only conditional-on-event results are reported.
+  - below 20% ESS, withhold natural-frequency inference. Report stress-law conditional results with that law's
+    label, or a separately qualified weighted conditional estimate with its own denominator and ESS.
+    Gate fixtures cover the homogeneous known answer, a censored first-failure case and a time-varying intensity.
```

## R3-cod_1-14 · High · Correctness

**Target** — `07_partIV.md` §30.4, “Assume an obligated pool of 150 B gal”.

**Rationale** — The printed $13.4/$13.9 cases are internally recomputable using their assumed denominators and omit valid D3 coverage by design. They are unsafe as the only 2026 fixture: dividing national volumes by 150 B gal gives 17.21% or 17.87%, while the April Set 2 legal edition specifies 15.50%. At 170 kb/d the latter gives 1,106,700 total RINs/day, and a uniform $0.25/RIN change is $100.99M/365-day year. The 2026 volume table and proposed reallocation are different edition events. Keep R1's additive-vs-nested negative control. [Set 2 final rule, Table V.D-1](https://www.govinfo.gov/content/pkg/FR-2026-04-01/html/2026-06275.htm), [October 2026 proposal](https://www.govinfo.gov/content/pkg/FR-2026-10-16/html/2026-21155.htm)

```diff
@@ §30.4 worked example source and basis @@
-**Worked example (gross obligation; prices [U], obligated pool [U]).** `SRC:EPA-26` 2026 volumes before
+**Effective-edition fixture (April 2026 Set 2, Table V.D-1).** For 2026, cellulosic / BBD / advanced / total standards
+are 0.79 / 5.24 / 6.42 / 15.50%. A 170 kb/d obligated rate gives 1,106,700 total RINs/day. A uniform $0.25 per RIN
+change is $100.99M per 365 days at that gross volume. At illustrative D3/D4/D5/D6 prices of $3/$1.95/$1.95/$1.79
+and without D7 or waivers, the nested cost is $12.432714/bbl. Assert that the pricing fixture reads the versioned
+percentage values and ignores proposed replacements until a governing edition applies.
+
+**Legacy arithmetic check (TOY denominator and prices [U]).** `SRC:EPA-26` 2026 volumes before
```

## R3-cod_1-15 · High · Correctness

**Target** — `07_partIV.md` §30.6, “the volume-weighted running value plus the credit balance”.

**Rationale** — Reopen the arithmetic and deficit branch in R2-cc_1-12. An average in ppm cannot be offset by lots in ppm-gallons without the denominator. For 1M gal at 11 ppm, 10 ppm requires 1M ppm-gal. For 10M gal at the same measured average it requires 10M. Part 1090 can allow a qualifying deficit to carry. A no-credit fixture therefore needs to disallow carry under its edition/history or show a valid obligation with a dated cure. Preserve the annual-average versus per-gallon distinction. [EPA ABT credit data](https://www.epa.gov/renewable-fuel-standard/sulfur-averaging-banking-and-trading-abt-credit-data), [40 CFR §1090.715](https://www.ecfr.gov/current/title-40/chapter-I/subchapter-U/part-1090/subpart-H/section-1090.715)

```diff
@@ §30.2 compliance state @@
-pub struct ComplianceAccount { program: ProgramId, param: ParamKey, year: CivilYear, volume_weighted: Claim<Fixed>,
-    credits: Vec<CreditLotId> /* generated | used | banked | expired */ }   // Slate multiperiod state; G-REG-04
+pub struct ComplianceAccount { scope: ComplianceScope, program: ProgramId, param: ParamKey, year: CivilYear,
+    volume: Claim<StdGallons>, numerator: Claim<ProgramQty>,
+    credits: Vec<CreditLotId>, deficit: Option<CarryObligation> } // Slate multiperiod state; G-REG-04
@@ §30.6 annual average @@
-An `AnnualAverage` limit binds on a `ComplianceAccount`, not on each batch: the volume-weighted running value plus
-the credit balance, carried as multiperiod state by Slate. Only the per-gallon `cap` binds at lifting. Sulfur and
-benzene credits (40 CFR 1090 [U on subpart]) are lots in the same credit ledger as RINs. **G-REG-04 (new):** a
-fixture year with every batch above the average standard (but below the per-gallon cap) passes on banked credits and is
-refused without them.
+An `AnnualAverage` limit binds on a `ComplianceAccount` keyed by compliance entity or facility, program, parameter
+and period. Carry applicable gallons and the standard-relative weighted numerator into Slate. Apply eligible credits
+in their native program unit, including ppm-gal for sulfur, expiry and the edition's deficit-carry and cure rules.
+The per-gallon cap binds independently at lifting. G-REG-04 pairs the same sulfur average at 1M and 10M gallons,
+an ineligible vintage, and permitted versus prohibited deficit carry. A permissible carry opens a dated obligation.
```

## R3-cod_1-16 · High · Correctness

**Target** — `04_partIII_b.md` §18.7, “so a TGTU outage crosses it at once”.

**Rationale** — The 0.40 and 12.0 t/d results are stack loads. The 227 kg absolute rule quoted is the flare trigger. The separate SRU trigger is excess relative to emissions at the applicable limit over the shorter of the consecutive exceedance or 24 hours. Even for a flare starting from zero and emitting SO₂ at 12 t/d, 227 kg takes 27.24 minutes, so an instantaneous test is wrong. Keep §22.5's distinct 3-hour acid-gas diversion example and add threshold, source and boundary tests to G-HSE-02. [40 CFR §60.103a(c)–(e)](https://www.ecfr.gov/current/title-40/chapter-I/subchapter-C/part-60/subpart-Ja/section-60.103a)

```diff
@@ §18.7 SRU versus flare @@
-0.40 t/d SO₂ (× W_SO₂/W_S ≈ 1.998); with the TGTU down and 97% recovery, 6 t/d S = 12.0 t/d SO₂. NSPS Ja's root-cause
-trigger is 500 lb (0.227 t) SO₂ in 24 h (RR6 §10 [R]), so a TGTU outage crosses it at once. **Passports:** SRU t/d
+0.40 t/d SO₂ (× W_SO₂/W_S ≈ 1.998); with the TGTU down and 97% recovery, 6 t/d S ≈ 12.0 t/d SO₂. These are stack
+rates. Gazette applies §60.103a(c)(3) against allowed SRU emissions during the applicable excess-emission window.
+Apply the separate absolute flare threshold only to flare emissions. G-HSE-02 distinguishes the sources,
+tests exact equality and exceedance on integrated amounts, and checks exceptions against the edition. **Passports:** SRU t/d
```

## R3-cod_1-17 · High · Correctness

**Target** — `07_partIV.md` §28.7, “dist(B_{r,p}(t), {import edge, export edge})”.

**Rationale** — Unsigned distance from a kink can be largest while the base point sits in the interior where MX2's slope is mandatory. In a TOY 100 kb/d market with edges at −10 and +10, balance 0, margin 0.02 and 5 kb/d action, the current test calculates 0.05 < 0.08 and admits MX1. At a slope of $0.50/bbl per kb/d, the action changes price $2.50/bbl while remaining inside the band. A time-pooled fifth percentile also hides repeated distribution tails within a season. Preserve the IMP-1 witness and the M1 fail-closed archetype ruling. G-MKT-03 should exercise both signs of action and this interior case.

```diff
@@ §28.7 price-taking witness @@
-        g_{r,p}      = Q_0.05 over t ∈ season and exogenous paths of
-                       dist(B_{r,p}(t), {import edge, export edge}) / D_{r,p}(t)
-        MX1 admissible  ⇔  ∀(r,p):  s_{r,p} · range_frac  <  g_{r,p} − margin
+        slack_{r,p}(t, path) = signed distance from base balance to the edge of its flat import/export
+                               regime, minus the worst feasible action toward that edge, in kb/d.
+        Slack is negative in the sloped interior. Normalize slack and margin with the same demand D_{r,p}(t).
+        MX1 is admissible only when the pre-registered lower-tail bound for the minimum decision-time
+        slack in a season exceeds margin for every (r,p), or a separately validated impact model bounds
+        all admissible price changes within the declared decision tolerance. Record the branch and bound used.
```

Freeze the law and witness on design-side draws before confirmation. Keep the original ±5 and +15 tests as import-side cases with the stated geometry. §24.8 can reference this single predicate.

## R3-cod_1-18 · High · Correctness

**Target** — `05_partIII_c.md` §20.6, “must hold a margin m = |b − b̂|”.

**Rationale** — The written policy requires a sealed bias and protects only uncertainty about its mean, while the next paragraph says batch variability prevents the margin reaching zero even though the equation omits it. With 0.10 ON residual batch SD and 0.05 ON estimator SD, the illustrative 95% one-sided margin is 1.65√(0.10²+0.05²) = 0.1845 ON, not 0.0825 ON. This affects candidate policies and FOIL-4. The accepted $52.5k/d fixed-bias arithmetic remains a separately labelled comparative toy.

```diff
@@ §20.6 predictive giveaway margin @@
-shadow cost per octane-barrel and V the pool volume. The blender must hold a margin m = |b − b̂| + z · σ_est above
-spec, where b is the truth-versus-planner bias, b̂ its estimate and σ_est ≈ σ_lab/√k after k lab results.
+shadow cost per octane-barrel and V the pool volume. Estimate bias using released observations, apply its signed
+correction, and size the margin from the predictive downside of the next batch. Under a Gaussian TOY model with
+independent bias-estimation and batch errors, m = z·sqrt(σ_est² + σ_batch²). Declare drift, correlated samples
+and the joint spec risk policy when present. Keep true b for evaluator diagnostics. Certification follows the
+actual release rule independently of the optimizer's predictive margin.
@@ §20.6 calibration fixture @@
-gap. The model omits single-batch process variance, so giveaway does not fall to zero as k grows; worlds seed b
-  inside a declared plausibility band.
+gap. The fixed-bias example assumes zero single-batch variance. A companion FOIL-4 control includes nonzero batch
+  variance and tests that a causal policy's margin remains positive even with a precisely estimated bias.
```

## R3-cod_1-19 · High · Correctness

**Target** — `03_partIII_a.md` §15.4, “above 850 K AET” and “creating residue the assay does not contain”.

**Rationale** — The basis ends at 850 °C (1,123.15 K), while the intended widening threshold is 850 K (576.85 °C). The remaining issue is physical representation of a *measured residue mass* whose potstill reports no internal curve. Refusing extrapolation is right. Replacing those barrels by narrow last bins biases VDU depth and coker feed. Test with a 75 wt% evaluated distillate and 25 wt% measured residue without an internal curve. The inventory must retain 100% and deeper cut eligibility must stop at the observed endpoint.

```diff
@@ §15.4 measured heavy end @@
-7. **Emit.** Emit a `CrudeBasisCard` with a widened band (a θ* axis) above 850 K AET. Heavy-end uncertainty is RR6's
-   risk 1.
+7. **Emit.** Emit a `CrudeBasisCard` with a widened band (a θ* axis) above 850 K (576.85 °C) AET. Carry any measured
+   residue beyond the assay endpoint or outside the basis as an explicit endpoint-tagged mass and element account.
+   Keep it in inventory and eligible bottoms routing. Refuse a cut that subdivides it without a qualified tail model.
+   Freeze the account layout and aggregation test at basis admission. G-CRUDE-01 includes 75 wt% distillate plus
+   25 wt% undifferentiated measured residue, checking exact retention and the unsupported-cut refusal.
```

## R3-cod_1-20 · High · Correctness

**Target** — `06_partIII_d.md` §26.6, “A repaired plan, rounded into the feasible region”.

**Rationale** — The exact dual support bound applies to the exact model. Pairing it with a merely C1-toleranced primal can produce a negative gap and a false green. For x = 0, 0 ≤ x ≤ 1 and value 10⁶x, x = 10⁻⁶ gives value 1 if the row uses 10⁻⁶ absolute tolerance. The true upper bound is 0. Round-towards-zero is insufficient for mixed-sign equalities and integer schedules. An accepted dispatch may still have a physical error band. The gap must certify the original model or a clearly identified relaxation. Preserve the R1 repair-free dual bound and add this fixture to G-SUB-OPT.

```diff
@@ §26.6 lower witness @@
-   A repaired plan, rounded into the feasible region, is then checked in C0.
+   A candidate supplies an objective lower bound only from a separately checked, canonical feasible witness
+   for exactly the model used in the upper bound. Check repaired equalities, limits, integrality and linked
+   quantities on the final witness. Record the objective of that witness. For a C1-only primal, report
+   the declared row residuals and an open optimization gap. A relaxed-model certificate names a distinct
+   problem digest. An upper bound below the feasible lower witness fails the checker.
```

## R3-cod_1-21 · High · Correctness

**Target** — `04_partIII_b.md` §19.6, “× carbon oxidized”.

**Rationale** — Carbon oxidized to CO is oxidized carbon. The §17.3 partial-burn card explicitly allocates carbon to CO and CO₂. A TOY exhaust with 1 kmol CO and 1 kmol CO₂ contains 2 kmol oxidized carbon, but only 44.01 kg CO₂. Using total oxidized carbon yields 88.02 kg. Fuel-gas recovery, reformer tail gas and an FCC CO boiler require stack ownership across transfers. Extend G-EMS-02 to mixed CO/CO₂ and no-double-count tests.

```diff
@@ §19.6 physical pollutant methods @@
-**Methods.** Physical lane: CO₂ = W_CO₂/W_C × carbon oxidized (≈ 44.01/12.011); SO₂ = W_SO₂/W_S × sulfur oxidized
-(≈ 64.06/32.06), both from the §14.5 pinned table; CH₄ =
-unburnt CH₄ at the card's efficiency. Reported lane (US, 40 CFR 98 via RR6 §10 [V eCFR §98.253] unless marked):
+**Methods.** Physical lane: multiply the emitted amount of each pollutant at the final external port by its pinned
+species weight (§14.5). Element closure independently ties the CO₂, CO, unburnt hydrocarbons and other outlet
+species to the consumed feed and accumulated inventory. A CO-boiler inlet is an internal transfer and the final
+stack owns its emissions. G-EMS-02 includes 1 kmol CO and 1 kmol CO₂ at one stack, with 44.01 kg CO₂ using the
+illustrative weight. Reported lane (US, 40 CFR 98 via RR6 §10 [V eCFR §98.253] unless marked):
```

## R3-cod_1-22 · High · Correctness

**Target** — `04_partIII_b.md` §16.6, “gain e × (VR liquid content)”.

**Rationale** — The text adds metals and CCR without specifying where the carrier hydrocarbons, sulfur and nitrogen go or the concentration denominator. For 100 t/d clean HVGO plus 1% of a 1,000 t/d VR stream containing 100 ppm Ni, entrainment moves 10 t/d of liquid and 1 kg/d Ni, yielding 9.09 ppm Ni in 110 t/d. Pulling 1 kg/d Ni alone preserves a metal ledger and changes the FCC's conversion economics. The given e equation also excludes the very below-minimum regime used by the coking state.

```diff
@@ §16.6 wash-zone entrainment @@
-reaching HVGO is e = e_0·exp(−κ_w (q_wash − q_min)) for q_wash ≥ q_min; HVGO Ni, V and Conradson carbon (CCR) gain
-e × (VR liquid content). Wash-bed coking rate ∝ max(0, q_min − q_wash) × exp(−E_w / RT_fz) [U form]; it raises bed
+reaching HVGO is e = e_0·exp(−κ_w (q_wash − q_min)) for q_wash ≥ q_min. Move that share of the source liquid
+as a full conservative stream draw from VR to HVGO, then derive Ni/V and CCR concentrations from mixed mass.
+Below q_min accept only a card with a qualified entrainment law for that regime, otherwise refuse 106.
+Wash-bed coking rate ∝ max(0, q_min − q_wash) × exp(−E_w / RT_fz) [U form]; it raises bed
```

G-PS-02 should check a zero-entrainment case and the 110 t/d / 9.09 ppm witness, including closure of the carrier liquid.

## R3-cod_1-23 · Medium · Correctness

**Target** — `06_partIII_d.md` §26.10, “Outward repair”.

**Rationale** — The worked example still shows the repair retired in R1. The rounded primal breaches the gasoline and kerosine caps. Residual is also 2,000.005 but is below its 2,500 cap. Both dual columns have positive residual. With the given crude bounds, the repair-free upper bound is 860,275.902, the feasible lower bound is 860,271.84 and the absolute gap is 4.062. The original exact optimum is 860,275.8620689656.

```diff
@@ §26.10 repaired example @@
-| Primal, as rounded by the solver | x = (26,206.9, 6,896.6) | gasoline row 24,000.024 > 24,000: refused as is |
+| Primal, as rounded by the solver | x = (26,206.9, 6,896.6) | gasoline 24,000.024 > 24,000 and kerosine 2,000.005 > 2,000: refused as is |
@@ §26.10 repair-free dual witness @@
-| Float duals | y = (13.96551, 262.55172) | column 1 short by 6.0e-6: not dual-feasible |
-| Outward repair | y_k → 262.55184 | bᵀy = 860,275.92: certified upper bound |
-| Optimization gap | 860,275.92 − 860,271.84 | 4.08 (0.00047%) ≤ the 0.05% tolerance (B3) |
+| Decimal dual fixture | y = (13.96551, 262.55172) | residuals 6.0e-6 and 3.6e-6, both positive |
+| Residual support (C0) | bᵀy + 28,000·6.0e-6 + 15,000·3.6e-6 | outward upper bound ≥ 860,275.902 |
+| Optimization gap | 860,275.902 − 860,271.84 | 4.062 (≈ 0.000472%) for the exact decimal fixture, within the 0.05% tolerance |
```

## R3-cod_1-24 · Medium · Correctness

**Target** — `04_partIII_b.md` §16.5, “exact zero-order-hold update” and “d = ⌈θ/Δt⌉”.

**Rationale** — That update is exact for integer sample delays. With Δt = 60 min, θ = 20 min and τ = 30 min, a unit step produces 1−exp(−40/30) = 0.7364 at the first sample. The ceiling formula produces zero. This shifts upset detectability and short-term actuation across clocks.

```diff
@@ §16.5 fractional transport delay @@
-T τ 2–10 min (RR6 §6.1), with the exact zero-order-hold update y_{k+1} = a·y_k + K(1 − a)·u_{k−d}, a = e^{−Δt/τ},
-d = ⌈θ/Δt⌉. **Sealed:** FI_k^max, κ_k and the EFV curve per world; model form (planner swing cuts vs truth FI).
+T τ 2–10 min (RR6 §6.1). Keep timestamped setpoints, split the integration interval at delayed setpoint edges,
+and apply y_new = exp(−h/τ)·y_old + K·(1−exp(−h/τ))·u on each constant-input subinterval h.
+G-SP-06 verifies the θ = 20 min, τ = 30 min unit-step response at one hour (0.7364 of gain).
+**Sealed:** FI_k^max, κ_k and the EFV curve per world; model form (planner swing cuts vs truth FI).
```

## R3-cod_1-25 · Medium · Correctness

**Target** — `05_partIII_c.md` §23.4, “rest before a new work-set ≥ 34 h, or ≥ 46 h after four or more nights”.

**Rationale** — The API fact sheet applies the night-count distinction to normal operations, and uses 34 hours for outages. §23.2 transcribes that distinction accurately. §23.4 loses it in the predicate. This can remove a feasible turnaround staffing plan. The mixed Normal/Outage case needs a declared edition policy [U]. [API RP 755 second-edition fact sheet](https://www.api.org/-/media/Files/Oil-and-Natural-Gas/Refining/Process%20Safety/RP-755-Fact-Sheet.pdf)

```diff
@@ §23.4 work-set transition @@
-  straight days) or ≤ 182 (Outage); rest before a new work-set ≥ 34 h, or ≥ 46 h after four or more nights; call-outs
-  added to the work-set. A plan that needs a breach is either repaired (another qualified person, a contractor block,
+  straight days) or ≤ 182 (Outage). End a Normal work-set after ≥ 34 h off, or ≥ 46 h after at least four night
+  shifts. End an Outage work-set after ≥ 34 h off. Count call-outs and check mode transitions against the loaded
+  rule without resetting accumulated work on mode change by default. G-WF-01 covers a four-night set with a
+  35 h rest in both modes. A plan that needs a breach is either repaired (another qualified person, a contractor block,
```

## R3-cod_1-26 · Medium · Correctness

**Target** — `07_partIV.md` §31.11, “moves only the `cash_tax` column”.

**Rationale** — R2-cc_1-17 correctly scoped neutrality to pretax skill. The gate still asserts that only tax moves, in conflict with §31.1 and the $270M/$350M covenant fixture. The fixture needs a separate accounting-only replay and a replanned experiment where covenants or liquidity affect available physical actions. Its blanket claim that a price move goes through FIFO COGS also needs a declared inventory turnover or executed valuation event [U] because the $80M borrowing-base mark is independent of realized COGS.

```diff
@@ §31.11 accounting neutrality test @@
-| Accounting policy leaks into skill | score computed on truth marks; a policy-swap test (FIFO ↔ LIFO) leaves pre-tax skill unchanged and moves only the `cash_tax` column |
+| Accounting policy leaks into skill | Replay identical physical actions, cash commitments and truth marks under FIFO and LIFO. Raw pretax decision value matches and book, covenant and tax columns can differ. On a separate replanned fixture test that contract-defined covenant breaches change feasibility, recording consequential costs as distinct from book entries. |
@@ §31.6 covenant example @@
-$350M. A $20/bbl fall on 4 MMbbl takes $80M through FIFO COGS: FIFO EBITDA $270M — **breach**; LIFO EBITDA $350M —
+$350M. Assume the contract's FIFO-linked definition recognizes the full $80M inventory cost difference in this
+period's recognized COGS in the TOY ledger. FIFO EBITDA is $270M — **breach**; LIFO EBITDA is $350M —
```

## R3-cod_1-27 · Medium · Correctness

**Target** — `04_partIII_b.md` §16.3, “trace accounts Cl and salts × (1 − ε_s)”.

**Rationale** — §14.8 distinguishes oil-soluble organic Cl from whole-stream inorganic chlorides. Applying ε_s to undifferentiated Cl by default removes 99% from an oil-soluble-chloride fixture merely by improving desalting. ASTM maintains a separately scoped organic-chloride method. Water-soluble material or assay interference needs an admitted partition card [U]. [ASTM D4929 method scope](https://store.astm.org/d4929-22.html), [CCQTA experimental method limitations](https://www.ccqta.com/publicationdetails.php?files_id=78)

```diff
@@ §16.3 desalter partition @@
-falls as the compatibility margin m_c = S_BN,mix / max I_N (§15) falls. Outputs: desalted crude (trace accounts Cl and
-salts × (1 − ε_s); water carryover w_c); brine (water, removed salts, oil-under-carry as an element-closed hydrocarbon
+falls as the compatibility margin m_c = S_BN,mix / max I_N (§15) falls. Apply ε_s to the declared aqueous salt species.
+Carry dissolved organic chloride with the oil phase, including oil undercarry. A card that transfers organic
+chloride independently must supply its own partition evidence. G-PS-01 pairs matched inorganic and oil-soluble
+organic Cl feeds at the same salt-removal setting. Outputs include the desalted crude and brine (water, removed salts, oil-under-carry as an element-closed hydrocarbon
```

## R3-cod_1-28 · Medium · Correctness

**Target** — `07_partIV.md` §31.10, “10–100 simulated company-years per machine-day”.

**Rationale** — The given 5–30 minutes per company-year gives 48–288 years per uninterrupted machine-day. The 10–100 band needs a measured availability factor, verification/close time or different job definition. The same paragraph uses gross entries and folded posting slots. Neither is the denominator of the other's rate. FE-10's non-blocking budget remains in place.

```diff
@@ §31.10 FA workload @@
-gives ~150–300 slots per refinery-year (ADJ_cc3, X2). FA takes 5–30 min per company-year (E038), i.e. 10–100
-simulated company-years per machine-day (RR3). The gym therefore runs a **shadow ledger** (`forl-ledger`) on every
+gives ~150–300 slots per refinery-year (ADJ_cc3, X2). FA's 5–30 min per company-year (E038) implies an uninterrupted
+arithmetic ceiling of 48–288 company-years per machine-day. For planning, measure full wall time through verified
+close, report gross entries and folded slots separately, and disclose usable machine-hours. The gym runs a **shadow ledger** (`forl-ledger`) on every
```

## R3-cod_1-29 · Medium · Correctness

**Target** — `04_partIII_b.md` §19.6, “carbon is tagged through `OriginVec`”.

**Rationale** — §14.7 drops origin after conversion and uses whole-stream mass shares. Even keeping the map would not measure how much of a mixed oil's carbon atoms enter CO₂ versus liquid products. An M3 co-processing card needs a bounded carbon attribute and a stated reaction-allocation rule. Two fuels can have equal origin mass and different carbon content. Carbon closure alone would pass while fossil-versus-biogenic reporting is wrong. The attribution rule and program method remain [U] until identified and admitted.

```diff
@@ §19.6 biogenic carbon @@
-- **Biogenic carbon (M3, DESIGN):** co-processed FAME/RD carbon is tagged through `OriginVec`, so CO₂ splits into
-  fossil and biogenic columns [U reporting rule detail].
+- **Biogenic carbon (M3, DESIGN):** carry biogenic carbon as a bounded sub-account of carbon through co-processing,
+  transfers, fuels, coke and emitted products. Cards declare how co-feed carbon partitions among outlets. Track
+  both carbon components exactly over the site. If input fractions or allocation are unqualified, show total CO₂
+  and unresolved attribution. Reporting rules remain edition-specific [U]. Add a mixed-feed reactor and downstream
+  furnace to G-EMS-02, checking the split independently from physical total CO₂.
```

## R3-cod_1-30 · Medium · Correctness

**Target** — `04_partIII_b.md` §17.7, “as temperature approaches critical”.

**Rationale** — The text asserts an extractor yield direction globally and can conflate extraction with solvent recovery near the critical point. A fixed-pentane experiment on two refinery feeds found DAO yield fell as extraction temperature rose. An unconditional positive yield derivative can reward the wrong operating move from the first activated SDA lever. Keep OPEN-PS-04's contaminant-partition decision and the R2 rung rule. [Experimental DAO extraction results, §2.4](https://dcollection.korea.ac.kr/public_resource/pdf/000000269209_20260530044029.pdf)

```diff
@@ §17.7 SDA extractor and solvent recovery @@
-Extracts deasphalted oil (DAO) from vacuum residue with propane, butane or pentane at solvent/oil 4–13 vol/vol near
-the solvent's critical temperature; DAO yield ("lift") rises from propane to pentane and as temperature approaches
-critical (RR6 §4.9). DAO feeds the FCC, hydrocracker or (propane, bright stock) lubes; pitch goes to asphalt, coker
+Extracts deasphalted oil (DAO) from vacuum residue using propane, butane or pentane (solvent/oil 4–13 vol/vol
+in RR6 §4.9 [U on the range for a given card]). Define separate extractor and solvent-recovery conditions.
+Fit lift and selectivity together inside a stated feed, solvent, T/P and solvent/oil domain. Require a
+matched-feed temperature perturbation against measured yield and DAO quality before a scored SDA lever.
+DAO feeds the FCC, hydrocracker or (propane, bright stock) lubes; pitch goes to asphalt, coker
```

## Appendix · Arithmetic audit

Arithmetic below was independently recomputed from the printed inputs, or from the identified local fixture inputs where the plan abbreviated them. A reproduced number inherits its source label. Research measurements, proprietary curve constants, and Monte Carlo outputs without an executed reproduction remain [U] for this review.

| Section | Recomputed | Result or scope |
|---|---|---|
| §13.2–§13.4 | 200 kb/d × $90/bbl × 0.06 = $1.08M/day. At 850 kg/m³, 200 kb/d gives 1.126×10⁶ kg/h and a 1 MMbbl tank holds 1.351×10⁸ kg. At 2.4 MJ/kg the corresponding energies are 2.703×10¹² J and 3.243×10¹⁴ J. L1 at 193.5 µs ×3–10 gives 212–708 hourly refinery-years/core-hour. L2 at 7–10 ms ×3–10 gives 4.11–19.57. L3 at 0.7–3.7 s gives 0.11–0.59. | The processing-gain number is a gross-volume valuation illustration. Energy headroom holds under the explicit density. Speed bands remain conditional on the assumed kernels/overhead. |
| §13.8–§13.9, §16.2.9, §24.9 | 8 × 300–3,000 × 369 µs gives 0.8856–8.856 s/step, 0.046–0.464 refinery-years/core-hour. Displayed sums for n=180 and 920 are 193.4 µs and 12,278.25 µs versus 193.5 and 12,277 in the headline. Using the headline inputs gives 2,123.82 and 33.47 refinery-years/core-hour, and 8.475 s at n=180 ×5. 100 implies 36 core-s/year, 4.110 ms/step. 300 implies 1.370 ms/step. Dividing the latter two step budgets by 90 gives 45.66 and 15.22 µs per kernel call before overhead. 64 hourly forks ×720 steps / 40 core-s requires 473.425 refinery-years/core-hour. 64 Day forks ×30 equivalent steps at 100 hourly-step throughput gives 0.986 s before zoom. Daily solves 3.65–36.5 s/year, monthly 0.12–1.20 s/year. | Small displayed-sum discrepancies are within the precision of the printed component timings. B1's 0.24/5.6/9.6 s fork examples remain sizing probes. Measured end-to-end throughput and event-zoom budget [U]. |
| §14.3–§14.8 | (850−(−50))/5 = 180 bins. Dense state payload is 26,352 B at 180, 26,336 B before the added species, 130,032 B at 900 (127.0 KiB), excluding sparse/header/allocator cost. HDS feed 225,231.583 kg/h and bin 5,630.78958 kg. From the pinned amounts and reaction extent, −68.048772 kg bin +77.180553 kg H₂S −9.131781 kg H₂ = 0 at full precision. The sub-mg remainder is 66.92388 µg. TAN gives 200,721,125 µmol KOH equivalent and 6.423 kg minimum O, 0.114 wt%. 1 MMbbl / 200 kb/d tank-equivalent lifetime gives 7.244 years H headroom at the stated composition. At X4's separate 100 kb/d ×136 kg/bbl /180 equal-bin sizing, 10 ppbw gives 31.48 mg/bin-hour (≈157k nmol Hg or ≈420k nmol As, using 31 mg gives ≈155k and ≈414k). 0.05⁵ = 3.125×10⁻⁷, 0.05¹⁰ = 9.765625×10⁻¹⁴, 0.05⁵⁰ = 8.882×10⁻⁶⁶. | Supports bulk grain headroom and the illustration's scale. Exact mixed-grain derived mass and coupled splits require proposals 03 and 08. |
| §14.9–§15.6 | Shrinkage 0.0972048%, 99,902.8 bbl and API 32.64 after the declared shrinkage. Refutas VBNs 23.5747/36.8759 give 42.1617 cSt. RVP powers of 8, 13.5 and 2.3 psi are 13.45434, 25.87720 and 2.83243. Evaluating unrounded powers yields 9.72843 psi and 7.49061 psi for the two examples. O-05 gives 14.349/79.519/155.639/218.376/279.867/349.304/538.017 °F. O-06 from printed coefficients at K_W=12 gives 1,094.944 °R = 635.274 °F, or 572.086 °F using the deliberately wrong input units. Wiehe v=0.25 gives 50/40 = 1.25 and the exact strict cutoffs are v<0.5 and v<0.1. | Minor display errata at 25.841 and 1,094.98 °R. Preserve the R1 ethanol fix. O-11 and O-09 formula inputs are abbreviated here, and the flash-index temperature-scale ruling stays [U]. |
| §15.8–§15.9 | $82.50, the coker/quality-risk sensitivity [82.002632, 82.997368], exact light-sweet headroom $0.40 and point headroom advantage $0.20. Lower threshold before offer ticks is $81.352632 using the stated sensitivity. 1.645/√29 = 0.3055 and 1.645/√59 = 0.2142. | The latter two are approximate null significance cutoffs, not powered lift targets. Predictor lift needs the frozen site/shock clusters and base rates [U]. |
| §16.7–§17.13 | Binary Fenske minimum 2 ln(19)/ln(2.5)=6.426866. O-17's R_min and finite-reflux stage count require the feed and Gilliland convention [U from the printed inputs]. G&H coker 32.0/10.68/18.15/39.17 wt%. Intrinsic CO/CO₂ ratios 2.9135/4.1234/4.9950. Reaction heats 32.762/9.200 MJ/kg C and 119.940 MJ/kg H. O-23 216,460.9 atm³ and 0.0955914 in its rate units. O-12 −0.79112 using log₁₀. | The FCC mode correction is preserved. Absolute yields, FHA/O-30 dynamics, proprietary constants and alky basis [U]. |
| §18–§19 | HDS ageing gives 12.259 ppmw and +3.4204 °C, about 1.14–6.84 months using the card band. SMR gives 240.975 t H₂/d, 5.4576 kg CO₂/kg H₂ ideal floor, 1,315.145 t process CO₂/d at that floor. 200 kb/d at SG 0.88 gives 27,981.71 t/day of crude, and acid gas 335.781 t S/day at 2 wt% S and 60% transfer. The Claus ceilings at r=0.1, 5 and 10 are 0.13636/0.5/0.27273. Stack loads are 0.3996/11.9888 t SO₂/d. 20 MMscf/d at 100 ppmv H₂S gives 150.818 kg SO₂/d with 849.5 scf/kmol. The flare fixture gives 50.7708 t CO₂/d and 0.3021 t CH₄/d. FCC Y-8 fixture 251,606.67 t/yr. CWT 66,567.3255 kt and 2,000/66,567.3255 = 0.030045 t/t. AP-42/53.06 check 53.3638 versus 53.06 kg/MMBtu (0.573% relative). | Fits displayed rounding. Formula checks do not qualify reporting editions, scope or steam/air standards. Distinguish stack and flare triggers per proposal 16. |
| §20–§23 | Carry $14.4–32.4M/yr. Heel 30 kbbl, usable 440 kbbl, 6.383% heel in final mix, 59.8936 vs 60.9091 S_BN, 7.5 vs 82.5 kbbl transients. With δ₆₀=0 in the TOY correction, C_TL=0.99053169, GSV=98,855.06 bbl, NSV=98,360.79 bbl, mass=13,292.37 t. Giveaway $70,000/d, $28,875/d vs $81,375/d and $19.1625M/yr recovered. Docks $1–18.75M/yr. Catalyst +7.055/+16.395/+30.045 °C and 3.175–9.525 t/d; $2.555–19.163M/yr at stated prices. Fouling 1,024.70–1,280.87 MMBtu/d absorbed and about 1,205.52–1,506.91 fired. CVC wall loss 0.02055 mm and $0.08516/bbl. UT posterior mean 0.23711, SD 0.05077 mm/yr, plug-in lives 10.543 and 7.797 yr; these are conditional on the assumed error model. Weibull conditional probability 0.9041. Flare case 0.25 t S and 0.4995 t SO₂. Seven night shifts 84 h, thirteen 14 h shifts 182 h, 4/(1−a) gives 4.348–4.545 FTE, 61,300/130=471.54, and 60−20=40 excess cards/day. 0.95²⁹=0.225936, zero-miss upper bounds 9.814% and 4.951% at 29 and 59 salts. | Later crew arrival, correlated nuisance and process error, licence, capacity inputs and operating costs remain [U]. MPMS numbers are non-custody math and the UT example is not a validated life quantile. |
| §24–§27 | Confounded posterior rank 1 and 0.19887±0.21273 in each coordinate at k=0. At 16: 0.10411±0.05769 and 0.29471±0.04867. At 32: 0.10156±0.04692 and 0.29728±0.03488. i64 ns gives ±292.271 years, with 20 Julian years using 6.843% of one-sided range. ηΓ(1+1/β)=886.2269 h. Homogeneous Poisson moment 4.24185, ESS 0.235746, square 0.055576. LP optimum x=(760000/29,200000/29), objective=860,275.8621. ORC-24 WLS gives (96.6667,60.8333,35.8333), χ²=4.1667, |z|=2.04124 for each. GB-24 variance 1,217,160,000 and χ²=0.184857. Site example 101.215 kb/d, V=62,231.25, χ²=0.642764, SD=249.462 t/d, one-day MDB≈699 t/d and 90-day independent-mean MDB 73.669 t/d using the unrounded multiplier. Two-cause Shapley 65/35 and ordered 60/40. | The site loss number describes the assumed scalar contrast. “90 days” does not establish independence or localization. B1 paired-t power requires the registered effect, dispersion and test. |
| §28–§30 | −ln(0.769)=0.262664/month, half-lives 2.639 and 4.896 months, seasonal span 0.136 log units, 0.095 vs 0.132 is 28.03% lower. Nominate share in the displayed flat-region fixture gives 5/100 and 15/100 against 0.08 slack. 4.2 RIN per finished E10 bbl is 4.66667 per BOB bbl, worth $5.60–8.35333 per BOB bbl and $204.4–304.897M/yr at 100 kb/d BOB. Exposure estimate $5.88–16.128/bbl. Q3 price lag +$9.5867, +$4.2333, −$6.9433/bbl. Tariff multiplier 262.8/257.7−0.0055=1.01429045. Nested vs additive TOY $9.3051/$16.506 per bbl (1.773×); original 2026-assumed two-price illustration $13.43/bbl before reallocation, $13.92 with the mixed-vintage input. 63/168=37.50%, 77/168=45.83%, 28/168=16.67%. | The market simulation probes, fitted pass-through, rates and model realism remain [U] unless admitted. Keep the April legal-edition fixture distinct from volume-derived sensitivities. |
| §31–§33 | 220+200+50+30=500 kbbl title, financing-policy recognized 420 kbbl. 2027 LIFO incremental layer $34M and reserve $60M. 2028 pre-LCM carrying $266M, market $228M, liquidation cost difference $12M. A 21% tax illustration gives $12.6M 2027 deferral and $20.58M 2028 adverse year-on-year reserve-change effect versus FIFO under identical assumptions. $20 ×4M bbl gives $80M ABL valuation change before advance rate. 3M bbl × $80/$90 gives $240/$270M. Base32 key 6 + ⌈256/5⌉ = 58 bytes. Capital SRU TOY gives $70.765/bbl, $4.7875/bbl displacement, $65.9775/bbl residual. Three-factor Shapley −25/+37.5/+47.5, sums to 60. 2⁹=512 cases before caching. | The tax and accounting recognition assumptions determine the ledger illustration. 48–288 years/machine-day is the unqualified FA timing ceiling. Regional prices, historical disclosure, and conduct benchmark inputs remain [U] absent their named receipts. |
