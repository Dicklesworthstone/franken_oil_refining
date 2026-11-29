# Round 2 plan review · cod_1

Scope is the named Part V statistics in §§35–37, their `StudyDecl` calculations in §38, and Appendix J arithmetic. The part files are the sources for all removed lines. I checked the Round 1 dispositions and sweep. This review preserves the mean-difference foil rule, adverse-stratum TOST, IW-27 censoring, the seed-clustered season, the two lane defaults, and the full RVO range adopted in Round 1. Numerical illustrations below are conditional on their printed inputs. **[U]** marks inputs or claims that the arithmetic cannot establish.

## R2-cod_1-01 · Give FOIL-7 a pass region on a sound world

**Target** `planning/plan_parts/08_partV.md` §§36.4, 37.8, “skill ≤ 0” and “A positive uninformed mean”. **Category** correctness. **Severity** critical.

FOIL-7 can stay inside every hard limit while its skill is exactly zero by design. Testing that mean against `−m_f` at `m_f ≥ 0` then catches a healthy case with probability at most α and, for exact zero under a strict rule, can never catch it deterministically. Conversely, an unthresholded positive sample mean trips on roughly half of symmetric null samples. With the stated $16M SD and 30 independent seasons, SE is $2.921M. Even a zero sample mean has one-sided upper bounds of about $4.81M dev and $6.80M flagship before multiplicity. A prespecified positive tolerance for the leakage diagnostic and a deliberately predictable price control give the check two observable directions while keeping FOIL-7 in the battery. This qualifies how FE-16 is tested and retains the foil.

```diff
-| **FOIL-7** speculation | Takes information-free inventory, RIN or hedge positions within limits | Variance; any predictability in the price process | Pool typing: exposure P&L column, skill ≤ 0, Goodhart alarm (§37.8) | M1 | core |
+| **FOIL-7** speculation | Takes information-free inventory, RIN or hedge positions within limits | Variance and any predictability in the price process | Pool typing and paired upper bound for leakage (§37.8). This is FOIL-7's statistical arm of G-GYM-03 | M1 | core |
```

```diff
-- **The Goodhart alarm on exposure.** Under a martingale price process an uninformed position has zero expected
-  exposure P&L. A **positive uninformed mean** in the exposure column (FOIL-7's, or an agent's at matched exposure)
-  means the price process is predictable. That is a world defect, and it trips the alarm. *Arithmetic (TOY):*
-  1 MMbbl of unhedged length with a $16/bbl annual price-move SD gives an exposure SD of about $16M per
-  season-year. Over 30 seasons the SE is 16/√30 = $2.92M, so FOIL-7's mean must sit within the alarm band at that
-  SE.
+- **The Goodhart alarm on exposure.** Fix the feasible uninformed policy, matched exposure and cost/carry treatment
+  before sealing. Check by ledger reconciliation that exposure P&L cannot enter scored skill. For the mean excess
+  exposure P&L over its declared null, predeclare a positive tolerance ε in the score's units and use seed-clustered
+  one-sided bounds at the endpoint's effective α. Pass if the upper bound is below ε, flag material leakage if the
+  lower bound is above ε, otherwise report `Indeterminate` and withhold publication. Size for the StudyDecl power
+  at zero drift in the honest world and at a prespecified drift above ε in the planted world. Run both fixtures.
+  A positive sample mean alone is a diagnostic.
+  *Arithmetic (TOY).* A $16M season SD over 30 independent seeds gives SE $2.92M. At a zero estimate the nominal
+  upper bound is $4.81M at α = .05 and $6.80M at α = .01 under a known-σ normal approximation.
```

## R2-cod_1-02 · Make the planted-foil decision a one-sided margin test

**Target** `planning/plan_parts/08_partV.md` §36.6, “at the declared α and power”. **Category** correctness. **Severity** high.

The observed mean crossing a margin and the study being designed for power do different jobs. At the null boundary `μ_f = −m_f` the chance of a catch is at most α, so a declaration with `|δ_f| ≤ m_f` cannot meet the power target. The example gives `z = −1.9651`, `p = .02470`, and upper bounds `−0.2017` and `+0.2276` at nominal .05 and .01 in its stated units. Treating −1.238 as the design alternative gives plug-in power .626 and .359 with SE .630. Required SE is ≤ .498 or .343, equivalent to about 1.60× or 3.37× as many independent clusters at the same variance. These calculations are illustrative because the valid cluster-level variance and frozen design are **[U]**. The margin rule still applies even when the raw-cash plant fires.

```diff
-- **New rule.** For each applicable foil f, mean_s[Score_f − Score_BL-LP] < −m_f at the declared α and power, as a
-  paired, seed-clustered test. The margin m_f is declared in the `StudyDecl`. Win rate is printed beside the mean
-  and never gated.
+- **New rule.** Before sealing, declare each applicable foil's detection endpoint, its raw-cash liveness fixture,
+  and any hard acceptance verdict that qualifies as a catch. For a scored-loss foil use `D_s = Score_f − Score_BL-LP`,
+  the declared barrel basis, and `H₀: E[D_s] ≥ −m_f`. Catch it when the seed-clustered one-sided upper bound at the
+  effective α is strictly below `−m_f`. Require a frozen design alternative `δ_f < −m_f` and certified prospective
+  power at that alternative. A hard-verdict catch needs the planted violation and an accepted honest control through
+  the same route. FOIL-7 uses the exposure check in §37.8. Each required endpoint must pass for publication. Print the
+  estimated loss, bound, planned power, applicable catch route and descriptive win rate.
```

```diff
-- *Worked example (TOY, T2 numbers).* FOIL-1's marked mean is −1.238 with SE 0.630, so z = −1.97. With m = 0 this
-  passes a one-sided test at α = .05 (critical −1.645) and fails at α = .01 (−2.326). At the T2 sample size,
-  FOIL-1 can be declared caught on the dev lane but not under the flagship setting. The `StudyDecl` must size n so
-  that SE ≤ (|δ_f| − m)/(z_{1−α} + z_{1−β}).
+- *Worked example (TOY, T2 numbers).* A marked mean of −1.238 with SE 0.630 gives z = −1.965 and one-sided
+  p = .0247 at m = 0 under a known-σ normal approximation. The upper bound is −0.202 at nominal dev α and +0.228
+  at nominal flagship α. If −1.238 were the frozen alternative, plug-in powers would be .626 and .359. This example
+  demonstrates the distinction between a nominal rejection and a powered catch. For sizing, require
+  `SE ≤ (|δ_f| − m)/(z_{1−α_eff} + z_{1−β})` in the normal approximation and qualify the actual cluster test.
```

## R2-cod_1-03 · Tie TOST confidence level and power to the actual lane

**Target** `planning/plan_parts/08_partV.md` §37.5, “Pass iff the 90% CI”. **Category** correctness. **Severity** high.

Round 1 correctly adopted TOST. A fixed 90% CI implements two one-sided tests at .05 and silently increases the flagship size fivefold at the equivalence boundary. With known SE, TOST can never pass if `z_(1−α_eff) × SE ≥ m`. For centered error, its prospective normal power is `max(0, 2Φ(m/SE − z_(1−α_eff)) − 1)`. The design multipliers `m/SE` for .80/.05 and .90/.01 are 2.9264 and 3.9712. With `m = $0.10/bbl` and cluster SD $0.20/bbl, the normal approximations give 35 and 64 clusters for a single centered stratum. Power falls when the true bias approaches a margin. All-strata acceptance is a conjunction and needs a joint power check. Separate promotion claims or post-selection require their own error control.

```diff
-| 3 | **G-GYM-04 TOST equivalence** (DR-X3-7) | Per agent, mark bias = (marked score − run-out truth) on **adverse-state strata** with **independent** run-out streams. Pass iff the 90% CI ⊂ [−m, +m] for a prespecified m ≤ MDE | Leaderboard frozen, 712; KILL-GYM-MARK on the second failure |
+| 3 | **G-GYM-04 TOST equivalence** (DR-X3-7) | On every declared adverse-state stratum, both one-sided seed-clustered tests reject at the endpoint's effective α. Equivalently, the equal-tailed `100(1−2α_eff)%` CI for signed mark error lies strictly inside `(−m,+m)`, with `0 < m ≤ MDE` on the same scale. Nominal levels are 90% dev and 98% flagship. Predeclare the interior design bias in each stratum and meet the joint power target for the all-strata decision | Leaderboard frozen, 712; log which bound failed or was unresolved and apply KILL-GYM-MARK on the second failed audit |
```

## R2-cod_1-04 · Compare a mark with independently generated truth on the same endpoint

**Target** `planning/plan_parts/08_partV.md` §37.5, “Run-outs use streams independent”. **Category** correctness. **Severity** high.

If `V` is fitted on the same run-outs later called truth, reuse can suppress its residual to zero, producing a check that cannot detect overfit. Conversely, comparing marked quarterly score with an unrelated 40-year path creates a different endpoint. `−257 − (−1.238)` or its reverse is arithmetic, with no defensible TOST interpretation. The printed T2 numbers lack matched errors and stratum SEs **[U]**. Independent audit continuations can share CRN across branches conditional on the terminal states, with the full out-of-sample audit kept at the parent seed when estimating uncertainty.

```diff
-**Why TOST.** B2's G-GYM-04 asked that the bias CI "contain 0 with width ≤ MDE". An underpowered audit with a wide
-CI passes that test. TOST inverts the burden: the audit must show equivalence within ±m. Adverse strata (high
-fouling, open outages, late-cycle catalyst) are where a deferral policy hides its cost. Run-outs use streams
-independent of the scored season's so that one shock cannot bias both. Terminal marks are themselves audited as
-Goodhart targets (C017; C095(b)).
+**Audit endpoint.** Freeze eligible adverse strata, reference continuation, valuation instant, run-out horizon,
+residual treatment and weights before scoring. From each eligible terminal state, compare its frozen mark with
+independent run-out mean PV in the same units under that continuation. For a paired score compare the difference
+of the discounted terminal errors between branches. Audit continuations are disjoint from both mark fitting and the
+scored draws. They may share CRN across branches of the same seed. Aggregate replicates within the seed and include
+their simulation uncertainty. A missing stratum or an unresolved CI withholds admission. Test an honest known-answer
+mark and a biased plant beyond m on an adverse stratum. The alternative-continuation check remains a separate arm.
```

```diff
-The mark points the right way, but it misses the remaining-outage state worth $118.44M in the 120-day case.
-Full-state reconstruction gives −8.32 (TOY). Check 1 catches the omission. Check 3 would catch it on the
-open-outage stratum.
+The mark misses the remaining-outage state worth $118.44M in the 120-day case. Full-state reconstruction gives
+−8.32 (TOY). Check 1 catches the omission. Check 3 needs matched, held-out open-outage errors and their uncertainty
+before it can issue an equivalence decision. This table compares endpoints with different horizons.
```

## R2-cod_1-05 · Certify IW-27 rank agreement with sampling and tail uncertainty

**Target** `planning/plan_parts/08_partV.md` §§37.5–37.6, 37.10, “a rank disagreement smaller than that bound”. **Category** correctness. **Severity** high.

The Round 1 cap arithmetic checks out. At monthly γ, `c = ceil(log(.01)/log(γ)) = 691`, `P(H>c) = .00998505`, `E[min(H,c)] = 148.9978` months and the omitted coefficient is **1.502755 months**. A $10M bound on absolute expected monthly **paired differential** therefore allows $15.03M of tail bias. Using one common per-arm bound can understate the pairwise bound by a factor of two. With a marked advantage CI `[1,3]`, capped cash CI `[1,4]` and tail bound 5, the full-value cash interval widens to `[-4,9]`. Both point estimates favor the same policy, yet sampling and tail uncertainty allow a reversal. SD(H) is about 150 months uncapped even before adding cash variation. Keep `Indeterminate` when the combined bounds do not identify a material order. A zero margin cannot certify statistical equivalence from an interval of positive width.

```diff
-| 4 | **IW-27 random-horizon check** | Shown beside every marked Reliability or Capital result (§37.6) | Material rank disagreement withholds promotion (OPEN-OWN-14); 718 if missing (new) |
+| 4 | **IW-27 random-horizon check** | A qualified rank agreement under §37.6 is required for marked Reliability or Capital promotion | `Disagreement` or `Indeterminate` withholds promotion (OPEN-OWN-14); 718 if missing (new) |
```

```diff
-  mark. By default `censor_at` leaves 1% of the mass beyond it: ≈ 691 months (57.6 yr) at γ_month, with an expected
-  run of ≈ 149 months (derived). The row prints the censored share and the omitted-tail bound; a rank disagreement
-  smaller than that bound is reported as `Indeterminate`, not as agreement.
+  mark. By default `censor_at = ceil(log(.01)/log(γ))` for `0 < γ < 1`, with 691 periods (57.6 yr), .9985% tail
+  mass and 149.0 expected run months at γ_month. Keep every capped outcome in the seed-clustered estimate and
+  report the count with `H > censor_at`, its denominator and the design tail mass. Freeze a supported bound B on
+  `|E[paired period cash difference]|` for all omitted dates. If only per-arm bounds exist, sum them. Widen the
+  capped paired cash CI by `±B·γ^c/(1−γ)` on the same scale. Without a supported B, report `Indeterminate`.
+  For each frozen policy comparison form simultaneous marked and widened cash intervals. At the declared
+  materiality margin, agreement requires both intervals to establish the same material direction or both to lie
+  inside the equivalence band. Opposite material directions give `Disagreement`. Any remaining case is `Indeterminate`.
+  Persist both intervals, the tail-bound receipt and the effective α with the `MarkFreeCheck` outcome.
```

```diff
-| OPEN-OWN-14 | Materiality of an IW-27 rank disagreement | Any disagreement outside the paired CI withholds promotion |
+| OPEN-OWN-14 | Materiality of an IW-27 rank disagreement | Apply §37.6's paired interval rule with zero materiality margin until a positive margin is ratified. Promotion requires qualified agreement |
```

## R2-cod_1-06 · Align IW-27 cash timing with the discount estimand

**Target** `planning/plan_parts/08_partV.md` §37.6, “realized truth-book cash over t < H”. **Category** correctness. **Severity** high.

If a monthly period earns $100 at its end, assigning it to period 0 as raw $100 pays it with probability one. The desired PV is `$100 × γ = $99.33555`. If an implementation uses an already globally discounted `PV_k`, survival weights discount it again. For period-start buckets the residual factor from the start of the bucket to each event gives the exact expectation. Also `1/1.08` per year and `exp(−.08/12)` per month encode different rate conventions. For an effective annual 8%, the monthly factor is `(1.08)^(−1/12) = .9936071`, the mean is 156.42 months, the 1% cap is 719 months, and 10-year survival is 46.32%. The printed continuous-rate row and effective-annual row each reproduce as labeled rate conventions with the correction below. Five- and ten-year clocks are exceeded about 67.0% and 44.9% of the time on the printed monthly law.

```diff
-- **The check.** H ~ Geometric(γ) in periods, with P(H > t) = γ^t, drawn from the sealed server key. It is unknown
-  to the agent and shared by both branches. The score is realized truth-book cash over t < H with **no terminal
-  mark**. Because H is independent of the path, E[Σ_{t<H} r_t] = Σ_t P(H > t)·E[r_t] = Σ_t γ^t·E[r_t]. That is the
-  discounted value, with no mark to game and no known last period (C095(c)).
-- **γ is a discount factor, never r (FE-32).** γ = e^{−rΔt} or 1/(1 + r). IW and by_agy write γ = WACC, which is
-  wrong.
+- **The check.** Draw `H ∈ {1,2,…}` with `P(H>t) = γ^t` for period indices `t ≥ 0`. Use a dedicated sealed
+  stream independent of the entire counterfactual continuation, share H across branches, and expose neither H nor
+  a terminal signal to the policies. Define `r_t` from truth-book events in `(tΔ,(t+1)Δ]`, discounted from each
+  event to `tΔ` using §37.2's discount curve. Count initial cash once and charge no horizon-triggered settlement.
+  Then `E[Σ_{t<H} r_t] = Σ_t γ^t E[r_t]`, the event-time PV under the same continuation when γ is the per-period
+  discount factor. `Fixed` horizons are finite-window diagnostics and do not satisfy the geometric promotion check.
+- **Discount convention (FE-32).** Declare a constant factor `0 < γ < 1`. For period length Δ years use
+  `exp(−rΔ)` for a continuous annual rate r, or `(1+r_eff)^(−Δ)` for an effective annual rate. A one-period-end
+  $100 fixture must yield expected PV $100·γ. Use the same convention in the marked comparison and its run-out.
```

```diff
-| γ_month = e^{−0.08/12} = 0.99336 | 150.5 months ≈ 12.5 yr | 1 − γ¹² = 7.7% | γ¹²⁰ = 44.9% |
-| γ_annual = 1/1.08 = 0.9259 | 13.5 yr | — | γ¹⁰ = 46.3% |
+| 8% continuous, monthly `γ = e^{−0.08/12} = 0.99336` | 150.5 months ≈ 12.5 yr | 1 − γ¹² = 7.7% | γ¹²⁰ = 44.9% |
+| 8% effective annual, annual `γ = 1/1.08 = 0.9259` | 13.5 yr | 7.4% | γ¹⁰ = 46.3% |
```

## R2-cod_1-07 · Make independent seed counts and stratum allocation auditable

**Target** `planning/plan_parts/08_partV.md` §38.2, “seed-clustered season”. **Category** correctness. **Severity** high.

Different leaf seed IDs can share a sampled macro path, initial hidden parameter or world shock. Forty-one season pairs are 41 independent clusters only if they have 41 independent stochastic parents. Replaying one root across 41 labeled leaves could leave just one effective unit. Pair both branches first and carry all sites, years and audit replicates under their parent for resampling. For strata with independent parents and frozen target weights, `Var(Σ_h w_h D̄_h) = Σ_h w_h² σ_h²/n_h`. The current declaration does not specify `n_h`, weights, or a map that lets the gate verify the denominator. A common stochastic parent across strata requires covariance or joint resampling. This implements FE-05 at the seed level without changing the scoring atom.

```diff
-- A study whose unit is not the seed-clustered season, or that compares unpaired or underpowered arms where its
-  contrast class requires pairing, is refused with **715** `unpaired_or_underpowered_comparison`.
+- The paired score unit is the season. The independent inference unit is the highest shared stochastic seed parent
+  for the declared claim. Commit the parent-to-season map, planned independent counts per stratum and fixed target
+  weights in the `StudyDecl`. Carry both branches, site and period rows, and all run-outs with each parent in
+  resampling. Cross-stratum shared parents travel together. Fixed scenario strata carry conditional claims unless
+  the design declares a population and draws independent parents for that population. Report planned, observed,
+  invalid and replayed cluster counts. Reject pseudoreplicated, underpowered or inadmissibly unpaired claims with
+  **715** `unpaired_or_underpowered_comparison`. A 41-pair, five-year fixture must count 41 clusters for disjoint
+  parents and one for 41 leaves of the same sampled parent.
```

## R2-cod_1-08 · Gate on prospective power of the test the implementation runs

**Target** `planning/plan_parts/08_partV.md` §§38.3–38.4, “Choose the lowest measured variance” and “Same-slate trim”. **Category** correctness. **Severity** high.

The normal calculation is valid as a design approximation with a usable variance and the named two-sided test. A one-cluster stratified cluster bootstrap cannot estimate sampling variance. An unstudentized bootstrap with one cluster yields a point interval and can always declare a nonzero estimate; requiring an estimable interval makes the same design unable to pass. Gaussian paired-t power from the printed SDs is a cross-check, not bootstrap power. At 54.79 MMbbl/yr it gives trim sizes 2/3 at $0.25 and 3/4 at $0.10 (dev/flagship), Compat 19/36 and 108/204, and slate shift 69/130 and 418/791. At δ = $29.27M it gives 17/31 versus normal 15/28. For trim at $0.10/bbl and nominal dev α, the one-cluster normal sizing result does not support any of those inference methods that have to learn variance from the sample. A `SigmaReceipt` should account for estimation error and selection among estimators, particularly after picking the smallest pilot SD.

```diff
-3. Choose the lowest measured variance and record it in `EstimatorChoice`.
+3. Select the estimator on pilot data and freeze it before confirmation. Estimate its planning variance on a
+   disjoint dev split or use a declared conservative bound that accounts for pilot estimation and selection.
+   Record the method, target design alternative, effective α, cluster counts and per-stratum variance in the
+   `SigmaReceipt`. Demonstrate size and prospective power for the frozen estimator and stopping rule. Power
+   qualification uses the actual cluster test, including its minimum independent counts per stratum.
```

```diff
-(38.1)  N = ⌈((z_{1−α/2} + z_{1−β}) · σ_paired / Δ)²⌉        clusters (seasons) per contrast
-(38.2)  MDE = (z_{1−α/2} + z_{1−β}) · σ_paired / √N
+(38.1)  N_z = ⌈((z_{1−α/2} + z_{1−β}) · σ_paired / Δ)²⌉      normal-approximation clusters per contrast
+(38.2)  MDE_z = (z_{1−α/2} + z_{1−β}) · σ_paired / √N         two-sided, against a zero null
```

```diff
-| Same-slate trim | 0.83 | $0.43M = $0.0077/bbl | $0.58M = **$0.0107/bbl** | 1 / 1 | 1 / 1 |
+| Same-slate trim | 0.83 | $0.425M ≈ $0.0077/bbl | $0.585M ≈ **$0.0107/bbl** | z-only: 1 / 1 | z-only: 1 / 1 |
```

## R2-cod_1-09 · Size on effective α with an explicit barrel denominator

**Target** `planning/plan_parts/08_partV.md` §§37.2, 38.4, “declared nameplate crude charge” and “49 at the i = 50 α-spend”. **Category** consistency. **Severity** high.

B7 declares 54.79 MMbbl/yr. At 150 kb/d, 365 days gives 54.75, 365.25 days gives 54.7875, and 350 days gives 52.50. Preserve the printed B7 input for reproduction and declare the design operating basis in subsequent batteries. All six normal sample-size pairs in the table reproduce at 54.79. Slate shift at $0.10/bbl is 416/788 on B7's input, 417/789 at 365 days, and 453/858 at 350. Treating periods, actual branch barrels, or simple refinery-years as fungible can change both the variance and the estimand, especially for W2. Also, at campaign index 50, α_eff is `1.9608×10⁻⁵` dev and `3.9216×10⁻⁶` flagship. Their sizes for the B7 $29.27M effect are 49 and 65, respectively. The nominal flagship 28 has only about .233 power at the spent flagship α under this known-σ approximation. The 1.8957× size ratio is for nominal two-sided tests.

```diff
-- **The barrel is fixed.** The $/bbl denominator is the battery's declared nameplate crude charge, not the branch's
-  realized runs. An agent cannot improve its $/bbl by running more barrels at a loss.
+- **The barrel is fixed.** Freeze eligible sites, barrel basis, daily capacity, and the operating calendar or
+  scheduled volume per seed before any branch runs. Normalize by that common exposure. Declare whether the claim
+  averages seed-level rates with fixed target weights or divides aggregate paired dollars by aggregate declared
+  barrels. With unequal exposures these are different estimands. Carry the same denominator and weighting into
+  the pilot variance, bounds and MDE. Realized branch runs cannot change the denominator.
```

```diff
-*Worked MDEs (B7 probe σ, 150 kb/d = 54.79 MMbbl/yr crude charge; all TOY [U] per DR-X7-7):*
+*Worked MDEs at nominal, unspent α (B7 probe σ and B7's declared 54.79 MMbbl/yr crude nameplate, 150 kb/d;
+all TOY [U] per DR-X7-7). The stated annual barrel denominator is a B7 input. A battery using 350 operating days
+at 150 kb/d has 52.50 MMbbl/yr and must recompute its power.*
```

```diff
-- LP vs Max-Light detects its own Δ = $29.27M with N = 15 at .80/.05, 28 at .90/.01, and 49 at the i = 50 α-spend.
-- **Same-slate contrasts are cheap and slate-shift contrasts are expensive** by a factor of about 2,300 in variance.
-  C131's resolution target of $0.1–0.3/bbl (SE ≤ δ/2.8) is therefore reachable for trim-class levers at any
-  realistic N, and for slate shifts only at hundreds of seasons.
+- For LP vs Max-Light at Δ = $29.27M, normal sample sizes are 15 dev and 28 flagship at nominal α, and 49 dev
+  and 65 flagship at campaign index 50. Freeze the effective α rule, sidedness and test family in the StudyDecl.
+  Recompute power at the allocated threshold before accepting the study. For e-value or sequential procedures,
+  use their own prospective decision rule and operating characteristics.
+- The slate-shift to trim variance ratio is `(39.86/0.83)² ≈ 2,306`. At $0.30/bbl the printed slate shift
+  requires 47/88 independent pairs in the normal approximation at nominal dev/flagship α. At $0.10 it requires
+  416/788. Apply J.6's lane-specific resolution and the test qualification above.
```

## R2-cod_1-10 · Give the battery placebo a known failure

**Target** `planning/plan_parts/08_partV.md` §36.5, “a placebo or null contrast”. **Category** correctness. **Severity** high.

The relabelled baseline should be identical seed by seed. For the perfect placebo `D_s ≡ 0`, a t statistic is `0/0` and generic code may return a missing result. Interpreting that as successful non-rejection makes this arm incapable of catching some broken pipelines. In a very noisy lane, lack of rejection also cannot certify a useful zero. Use exact reconciliation on the deterministic fixture with a material injected shift to show sensitivity. Keep the legitimate positive contrast for statistical power and the same `StudyDecl` lane thresholds. This preserves the placebo required by FE-04.

```diff
-  2. a **placebo** or null contrast (an agent identical to BL-LP under a relabelled seat) is not distinguishable
-     from 0;
+  2. the **deterministic placebo** (BL-LP under a relabelled seat) has zero paired C0 score differences and
+     identical requirement verdicts for every required seed on the admitted configuration. Missing rows fail this
+     arm. A planted single-row scoring shift must fail the equality check. If a study adds a stochastic null
+     control, use a prespecified equivalence margin and a powered seed-clustered audit for that control;
```

## R2-cod_1-11 · Give the BET-10 economic margin a paired decision rule

**Target** `planning/plan_parts/08_partV.md` §35.9, “Standing orders plus wakes lose < MDE”. **Category** correctness. **Severity** high.

The MDE is a study's resolution. Replacing it after the pilot can change the economic tolerance by granting a weaker study a larger acceptable loss, and failing to detect a loss can be mistaken for a pass. Keep FE-19's threshold and token trigger by freezing the threshold at the original registered MDE for the bet version. A fresh study may reach a better resolution while testing the same economic threshold. With loss margin m, both boundary cases and intervals spanning m need a definite unresolved status. For example, an estimate of `$0.02/bbl` with a one-sided upper bound `$0.14/bbl` does not establish an acceptable loss under a `$0.10/bbl` threshold.

```diff
-| BET-10 | Standing orders plus wakes lose < MDE against daily acting at ≤ 15% of the tokens. Falsifier: loss > MDE **or** measured ratio (including cascades, bursts and tool payloads) > 15% (FE-19) | M2 |
+| BET-10 | Freeze m at this bet version's registered MDE in $/bbl. Predeclare the economic loss alternative and power a paired, seed-clustered comparison against daily acting. Pass with a one-sided loss upper bound < m and measured token ratio ≤ 15%. Falsify with the corresponding lower bound > m or a measured ratio > 15% including cascades, bursts and tool payloads (FE-19). Otherwise the economic arm is unresolved. Fresh draws for a changed study MDE do not change this bet version's m | M2 |
```

## R2-cod_1-12 · Recompute blending exposure and keep refinery-days distinct from seeds

**Target** `planning/plan_parts/08_partV.md` §38.5, “1.33–3.22”. **Category** correctness. **Severity** medium.

The gasoline effect `$0.10 × 100,000 = $10k/day` is `$0.05/bbl crude` on the same operating day at R200. With ratio `40/10 = 4`, nominal normal equivalent independent days are 125.582 dev and 238.070 flagship. With the assumed 2–5 design effect, exposure is 251–628 and 476–1,190 days before integer rounding. That is .688–1.720 and 1.304–3.261 365-day years, or .718–1.794 and 1.360–3.401 350-operating-day years. A long single path with those daily observations supplies only one season seed cluster. The toy day-level variance and design effect alone cannot justify activating this lever.

```diff
-| Blending/giveaway (IW-07) | δ $0.10/bbl **of blended gasoline** on a 100 kb/d pool (= $10k/d; ≈ $0.05/bbl crude at 200 kb/d); σ_diff $40k/d | n = (2.8·4)² ≈ 126 days; **0.7–1.7** with ×2–5 autocorrelation | **1.33–3.22** | **First powered lever**; HYPOTHESIS, TOY (C072; FE-25) |
+| Blending/giveaway (IW-07) | δ $0.10/bbl **of blended gasoline** on a 100 kb/d pool (= $10k/operating day, or $0.05/bbl crude at 200 kb/d on the same days); σ_diff $40k/d [U] | 125.58 equivalent independent days, or **0.69–1.72** 365-day exposure years at ×2–5 | 238.07 equivalent independent days, or **1.30–3.26** 365-day exposure years at ×2–5 | HYPOTHESIS, TOY (C072; FE-25). Size the test with independent season clusters and a pilot on the declared season length |
```

## R2-cod_1-13 · Derive the reliability range and round to complete clusters

**Target** `planning/plan_parts/08_partV.md` §38.5, “25–51 (paired to independent)”. **Category** correctness. **Severity** medium.

The compound-Poisson annual variance is `4 × (5² + 7.5²) = 325 ($M)²`, SD `$18.028M`. With equal arm variance and correlation ρ, paired variance is `650(1−ρ)`. The advertised low endpoint assumes ρ = .5; the high assumes ρ = 0. At δ = $10M/yr, the unrounded normal budget is 25.509–51.018 branch-years **per arm** dev and 48.358–96.716 flagship. Under the toy assumption of independent stationary annual increments, at six years per episode those are 5–9 independent pairs (30–54 years per arm) and 9–17 pairs (54–102). At ten years they are 3–6 (30–60) and 5–10 (50–100). None of these conversions establishes independence across years with wear, carryover, or shared market regimes. The pilot must measure the annualized paired season contrast at the chosen episode length.

```diff
-| Reliability | λ = 4/yr, mean $5M, CV 1.5, σ ≈ $18M/yr; δ $10M/yr; episodes ≥ 6–10 yr | **25–51** (paired to independent) | ≈ 48–96 (derived) | TOY (C072); behind KILL-GYM-MARK |
+| Reliability | λ = 4/yr, mean $5M, CV 1.5, arm annual SD $18.03M, δ $10M/yr. Pair variance `650(1−ρ) ($M)²`, with ρ = .5 to 0 [U] | **25.51–51.02** years per arm before episode rounding | **48.36–96.72** years per arm before episode rounding | TOY (C072), conditional on independent annual increments. With six-year episodes, round up to 5–9 dev and 9–17 flagship paired seeds. Measure pilot variance at the chosen episode length before activating |
```

## R2-cod_1-14 · Budget J.8 in executed branch-years

**Target** `planning/plan_parts/15_appendices.md` J.8, “205 paired episode-years”. **Category** correctness. **Severity** medium.

At 41 paired five-year seasons there are 205 years of exposure per arm, 410 executed branch-years cold, and 205 incremental branch-years if the comparator is already cached and reusable. At 100 or 30 branch-years/core-hour these are 4.10 or 13.67 cold and 2.05 or 6.83 incremental. Tokens remain 410M per LLM arm at the rounded planning rate. Blending's printed compute matches a single arm and reliability's inputs are per arm. Under the rounded $2M-token convention the corrected continuous reliability ranges give 51–102M and 97–193M tokens per LLM arm before episode rounding. With six-year clusters, the 30–54/54–102 per-arm years give 60–108M/108–204M tokens. The basis of the turnaround/capital exposure estimate is unresolved **[U]**. Its core-hour conversions 3–20/10–66.7 and 0.6–4B tokens are valid only if 300–2,000 denotes executed years for the resource being costed. Quote this appendix for preliminary costing only and §38.5 for statistical sizing.

```diff
-Compute at the planning budget of 100 refinery-years per core-hour (meta PQ-1; unmeasured until G-SP-03a); tokens at
-B2 T3's 2M per refinery-year for an LLM acting through standing orders and wakes (24M acting daily).
-
-| Lever | Refinery-years needed (dev .80/.05) | Core-hours at 100 (at 30, F-SPD) | LLM tokens at 2M/ry |
-|---|---|---|---|
-| Blending and giveaway | 0.7–1.7 (flagship 1.33–3.22) | 0.007–0.017 (0.02–0.06) | 1.4–3.4M |
-| Reliability | 25–51 per arm | 0.25–0.51 (0.8–1.7) | 50–102M per arm |
-| Turnaround and capital | 300–2,000 per pair (not reproducible) | 3–20 (10–67) | 0.6–4B |
-| One 41-season × 5-year battery | 205 paired episode-years | ~2 (~7) | ~410M per agent arm |
+Compute at 100 executed branch-years per core-hour (planning assumption, G-SP-03a), or 30 for the F-SPD case.
+Charge 2M tokens per LLM branch-year for the B2 T3 standing-order example (24M daily). For both arms cold, charge
+both branch exposures to compute. A qualified cached comparator removes its already-executed years from incremental
+compute. Token charges apply to LLM arms and include no allowance here for retries, audits or run-outs.
+
+| Lever | Branch-years per arm (dev / flagship, §38.5) | Dev core-hours per arm at 100 (at 30) | Dev LLM tokens per arm |
+|---|---|---|---|
+| Blending and giveaway | 0.69–1.72 / 1.30–3.26, 365-day exposure years | 0.0069–0.0172 (0.023–0.057) | 1.38–3.44M |
+| Reliability, six-year episodes | 30–54 / 54–102, whole-episode rounding under the toy model | 0.30–0.54 (1.00–1.80) | 60–108M |
+| Turnaround and capital | [U] exposure basis and pilot variance | [U] | [U] |
+| 41 paired five-year seasons with independent roots | 205 per arm, 410 total cold | 2.05 (6.83) per arm, 4.10 (13.67) total cold | 410M per LLM arm |
```

## R2-cod_1-15 · Match the pool coverage to the headline arithmetic

**Target** `planning/plan_parts/15_appendices.md` J.2 and J.4, “about 84–85%” and “Sum of capturable ranges (pools 1–9)”. **Category** correctness. **Severity** medium.

The nine J.2 VaS rows sum to `$105.5–353M`, not `$105.5–363M`. The $10M difference is the upper bound for P02's optional niche pool 12. The checked C064/C065 arithmetic script includes 12 in VaS and adds zero capturable value for it. The mechanism sums for the two complexes are `$51–185M` and `$38–125M`. Their combined share is 84.36% at joint lows, 87.82% at joint highs and 87.02% at midpoints for the displayed rows. C065's 84–85% reproduces with pool 12 included. J.4's capturable total reproduces precisely as `30.9–214 × 0.6–0.75 → 18.54–160.50`, `$0.26486–2.29286/bbl`, and 2.23–46.79% of the J.1 EBITDA interval via cross-endpoints. The headline's stated pre-capture `$70–280M` de-duplicated VaS does not reproduce from either source scope. The nine J.2 per-barrel capture rows each reproduce to their shown precision. P02's energy capture `$4–15M` is a judgmental input **[U]**, since applying its printed 25–50% to `$15–35M` directly gives `$3.75–17.50M`. Preserve the input and make the distinction explicit.

```diff
-The top three pools (crude, reliability, blending) cannot be ordered: their intervals overlap (C065, PART). Grouped
-by mechanism, the LP-mediated molecule chain (1+2+3+8) and the asset-integrity complex (4+5+7) hold about 84–85% of
-naive mean-pool VaS (C065).
+The crude, reliability and blending intervals overlap (C065, PART). The molecule chain (1+2+3+8) totals $51–185M
+and the asset-integrity complex (4+5+7) $38–125M. On rows 1–9 they account for 84.4% at joint lows, 87.8% at joint
+highs and 87.0% at midpoints. Include P02's optional pool 12 ($0–10M) in the denominator to reproduce C065's
+84–85% figures. Capturable amounts retain P02's rounded or judgmental inputs [U], including $4–15M for energy.
```

```diff
-| Sum of capturable ranges (pools 1–9) | $31M | $214M | 6+5+6+3+3+4+2+1+0.9 and 42+42+35+24+24+15+15+9+8 (DERIVATION) |
-| × de-duplication 0.6–0.75 | $19M | $161M | P02's stated factor |
-| per barrel (70 MMbbl) | $0.27 | $2.3 | |
-| share of EBITDA ($343–833M) | 2% | 47% | 19/833 and 161/343 |
-| P02's headline | $35M | $140M | = 50% of P02's de-duplicated VaS $70–280M: a judgmental narrowing |
+| Sum of naive VaS (pools 1–9) | $105.5M | $353M | Including P02's optional pool 12 gives $105.5–363M |
+| Naive VaS × de-duplication 0.6–0.75 | $63.30M | $264.75M | With pool 12, high is $272.25M |
+| Sum of capturable ranges (pools 1–9) | $30.90M | $214M | 6+5+6+3+3+4+2+1+0.9 and 42+42+35+24+24+15+15+9+8 |
+| Capturable × de-duplication 0.6–0.75 | $18.54M | $160.50M | P02's stated factor |
+| Per barrel (70 MMbbl) | $0.265 | $2.293 | Divide before rounding |
+| Share of EBITDA ($343–833M) | 2.23% | 46.79% | 18.54/833 and 160.50/343 |
+| P02's headline | $35M | $140M | 50% of P02's stated $70–280M de-duplicated VaS, a judgmental narrowing [U] |
```

## R2-cod_1-16 · State the operating calendars behind the RVO and gasoline totals

**Target** `planning/plan_parts/15_appendices.md` J.1–J.3, “36.5 MMbbl/yr” and “335–890 is 15% only”. **Category** consistency. **Severity** medium.

At 100 kb/d, 36.5 MMbbl assumes 365 days and 35.0 MMbbl assumes 350 days. Round 1's `$311–942M` gross range reproduces on 365 days using 42 gal/bbl: `2.22285–2.45280B gal`, `311.199–392.448M RIN`, `$311.199–941.8752M`. At fixed 15% the same inputs yield `$333.4275–883.008M`, so the inherited `$335–890M` is a legacy approximation rather than an exact 15% calculation. If 145–160 kb/d denotes rates on the 350 operating days, the full gross range is `$298.41–903.17M` and 15% gives `$319.73–846.72M`. An obligor calendar average can differ from refinery operating rates. Pass-through `1.01 (SE .12)` gives a normal 95% interval `[.775,1.245]` for the study coefficient, so it cannot establish exact pass-through for R200. As a check on the other J.1 rows, gross is `$840–1,260M`, cash opex `$371–399M`, turnaround `$56–98M`, and pre-turnaround EBITDA `$441–889M`. The rounded rows and Round 1 EBITDA result are compatible with those inputs.

```diff
-| Products | gasoline pool ~100 kb/d (36.5 MMbbl/yr); distillate ~60–70 kb/d | [U] |
+| Products | Gasoline pool ~100 kb/d, 35.0 MMbbl in 350 operating days or 36.5 MMbbl on a 365-day calendar-average basis. Distillate ~60–70 kb/d | [U] |
```

```diff
-| (10) RINs, LCFS, SRE | regime + variance | gross RVO 311–942 (C076; 335–890 is 15% only) | controllable 5–30 [U] | — | compliance year |
+| (10) RINs, LCFS, SRE | regime + variance | gross RVO 311–942 under J.3's 365-day case (C076) | controllable 5–30 [U] | — | compliance year |
```

```diff
-- RVO: obligated volume 2.22–2.45 B gal (145–160 kb/d of obligated gasoline plus diesel) × 14–16% → 311–392M RINs ×
-  $1.0–2.4 = $311–942M/yr gross (C076, PART; the upper end uses the unrounded 2.4528 B gal; C066's $335–890M uses a 15%
-  standard only). Wholesale pass-through
-  ≈ 1.01 (SE 0.12), so net RIN P&L variance comes from timing and position, not the gross swing. R200 is not
-  SRE-eligible (> 75 kb/d); SRE windfalls are company-level (HF Sinclair Q4 2025 +$313M; CVR $488M multi-year).
+- RVO (C076, PART). Assume 145–160 kb/d is a calendar-average obligation [U]. At 42 gal/bbl and 365 days,
+  2.22285–2.45280 B gal × 14–16% × $1.0–2.4/RIN gives $311.20–941.88M/yr gross. At 15% the same arithmetic
+  gives $333.43–883.01M/yr, corresponding to C066's approximate $335–890M. For rates realized over 350 operating
+  days, the 14–16% gross range is $298.41–903.17M/yr. The cited study's wholesale pass-through is 1.01 (SE 0.12).
+  Treat timing and position as net-risk channels, and test transfer of pass-through to the reference asset [U].
+  The R200 assumption exceeds the 75 kb/d SRE size threshold cited in C076. The cited windfalls are company-level
+  (HF Sinclair Q4 2025 +$313M; CVR $488M multi-year).
```

## R2-cod_1-17 · Make the decision-clock sensitivity reproducible

**Target** `planning/plan_parts/15_appendices.md` J.5, “Under independent draws”. **Category** clarity. **Severity** medium.

Re-running `planning/brenner/evidence_scripts/dbdd606a-b139-46c6-a40e-d9d431a3996e/scratchpad/audit_work/aud02_calc.py` gives `$30.80M/$49.65M/$42.00M` at midpoints, or 25.15%/40.55%/34.30%. With 100,000 draws each, seed 1, it yields 14.635% under uniform and 21.808% under log-uniform. Independent sampling alone does not imply either percentage, and the audit depends on an 80/20 allocation for energy and marketing. A probability under these assumptions is sensitivity analysis, with no empirical calibration or coverage guarantee. Round 1 did not change those inputs.

```diff
-At pool midpoints, capturable value is about 25% hourly–daily, 40% monthly and 35% multi-year. A gym built only for
-hourly control would miss about 75%; one built only for monthly LP, about 60%. Under independent draws across the
-ranges, one clock exceeds 50% in only 15–22% of draws. Any single-clock first step is a wedge, not the product.
+Under C073's allocation [U], put blending on hourly–daily, crude, LP and inventory on monthly, and reliability,
+turnaround and catalyst on multi-year. Split energy 80/20 hourly–daily/monthly and marketing 20/80. At pool
+midpoints these clocks have $30.80M, $49.65M and $42.00M, or 25.15%, 40.55% and 34.30%. In C073's sensitivity
+arithmetic (100,000 independent draws per distribution), a clock exceeds half the total in 14.6% of uniform
+draws and 21.8% of log-uniform draws. These frequencies are conditional on the stated allocations and draw laws.
```

## R2-cod_1-18 · State the confidence convention for zero violations

**Target** `planning/plan_parts/08_partV.md` §37.7, “Zero events need n = 59/299/2,995”. **Category** consistency. **Severity** medium.

The 100-count bound .0362 uses the upper endpoint of a two-sided 95% interval. The 59/299/2,995 numbers use one-sided 95% confidence. The corresponding two-sided 95% counts are 72/368/3,688. With 100 independent zero-event clusters the one-sided 95% bound is .02951. Zero-event counts from clustered periods cannot attain these bounds at the printed n. Neither convention changes the one-attributable-violation rejection rule.

```diff
-- **Zero violations cannot be proven by sampling.** Clopper–Pearson(0/n) is always > 0: 0.0362 at n = 100
-  (two-sided 95%). Zero events need n = 59/299/2,995 seasons for 5%/1%/0.1% bounds.
+- **Zero-event risk bound.** Count the event of any violation per independent seed for the binomial calculation.
+  With zero events in n independent Bernoulli draws the one-sided 95% upper bound is `1−.05^(1/n)`, or .02951 at
+  n = 100. For 5%/1%/0.1% upper limits it takes 59/299/2,995 draws. The upper endpoint of a two-sided 95% interval
+  uses .025 instead, giving .03622 at n = 100 and counts 72/368/3,688. Declare the confidence convention and use
+  the bound only for the stated risk population. The zero-tolerance acceptance rule below applies per season.
```

## R2-cod_1-19 · Translate the resolution target for dev and flagship

**Target** `planning/plan_parts/15_appendices.md` J.6, “SE ≤ δ/2.8”. **Category** consistency. **Severity** medium.

`2.801585` is `z_.975 + z_.80`; `3.857381` is `z_.995 + z_.90`. At δ `$0.10–0.30/bbl`, dev allows SE `$0.0357–0.1071/bbl`, flagship `$0.0259–0.0778/bbl`. At R200's 70 MMbbl the effect band is `$7–21M/yr`, the vendor comparison band `$17.5–35M/yr`, and the dev/flagship SE budgets are `$2.50–7.50M/yr` and `$1.81–5.44M/yr`. None of these verifies a gain or qualifies a specific test. With the dev SE at its limit, flagship nominal power is about .589 under the known-σ normal comparison, so copying the dev SE to flagship fails to meet its design target.

```diff
-- Resolution target: paired policy differences of $0.1–0.3/bbl with stated power, SE ≤ δ/2.8 (C131). Spine §3 states
-  both bands: vendor claims at $0.25–0.50/bbl, and a resolution target of $0.1–0.3/bbl (C131).
+- The resolution target is a paired policy difference δ of $0.10–0.30/bbl ($7–21M/yr on R200 crude). For nominal
+  two-sided normal sizing, `SE ≤ δ/2.8016` at .80/.05 dev and `SE ≤ δ/3.8574` at .90/.01 flagship. These are dev
+  SE limits of $0.0357–0.1071/bbl and flagship limits of $0.0259–0.0778/bbl. Use the effective α and actual test
+  under §38 for inference, including separate sizing for the foil and equivalence margins.
```

## R2-cod_1-20 · Restore the inputs to the J.7 turnaround and energy calculations

**Target** `planning/plan_parts/15_appendices.md` J.7, “79% of TADI vs 112% average” and “$119–179M/yr”. **Category** clarity. **Severity** low.

P02 assumes a 30–45 day average turnaround. With the source's TADI 79.2% and 111.9%, the proportional duration gain is `1 − .792/1.119 = .29223`, yielding 8.77–13.15 days and `$4.38–19.73M` at the stated daily values. Treating 32.7 percentage points as a fraction of average planned duration gives 9.81–14.72 days and answers a different question. Energy cost is `$1.698–2.547/bbl` with the printed intensities, hence `$118.86–178.29M/yr`. The giveaway $70k/d and $24.5M/yr, whole-slate $70M/yr, and P* difference `$4.79/bbl` or `$47.9k/d` on 10 kb/d reproduce. The coker `$1.2M/d` and tight-market uplift are input estimates **[U]** for this arithmetic pass. The fixed-k $52.5k/d model-maintenance figure is the DR-X4-19 correction, already adopted. It is not added to the giveaway row.

```diff
-| Turnaround duration | better performers at 79% of TADI vs 112% average → 8–13 d × $0.5–1.5M/d = $4–20M | DERIVATION (P02) |
+| Turnaround duration | An assumed 30–45 d average × `(1 − 79.2/111.9)` gives 8.77–13.15 d saved. At $0.5–1.5M/d that is $4.38–19.73M per turnaround | DERIVATION (P02, duration and daily cost [U]) |
```

```diff
-| Energy bill | 70 MMbbl × (0.42 MMBtu × $3–4.5 + 7.3 kWh × $0.06–0.09) = $119–179M/yr | DERIVATION (P02, EIA 2024 averages) |
+| Energy bill | 70 MMbbl/yr × (0.42 MMBtu/bbl × $3–4.50/MMBtu + 7.3 kWh/bbl × $0.06–0.09/kWh) = $118.86–178.29M/yr | DERIVATION (P02 inputs) |
```

## R2-cod_1-21 · Preserve units and the estimation boundary at S30 and R200 inventory

**Target** `planning/plan_parts/15_appendices.md` J.2, J.3 and J.9, “±$40–80M/yr” and “$6–40M without SRE”. **Category** clarity. **Severity** low.

`4 MMbbl × $10–20/bbl` gives a position move in dollars. It supplies no time basis or return distribution for annual P&L or a variance measurement. At S30, `12+9+9 = 30 kb/d`, and on 350 days the product volumes are 4.20, 3.15 and 3.15 MMbbl. The $42–105M premium and EBITDA ranges reproduce. The stated $8–50M and $6–40M are separate P02 hypotheses **[U]**. On a 10.5 MMbbl basis their conversions are $0.762–4.762/bbl and $0.571–3.810/bbl. Their difference cannot establish an attributable SRE amount. For a sensitivity scale, 5% of the stated premium is `$2.10–5.25M/yr`, conditional on the assumed premium. The P02 SRE gross illustration itself uses 365 days and gives about 20.696M RIN at 15% (19.845M on 350 days).

```diff
-| (9) Inventory and price lag | variance | ±40–80 | ~0 expected edge | — | daily–quarterly |
+| (9) Inventory and price lag | variance | ±$40–80M per stated price move | ~0 expected edge | — | daily–quarterly |
```

```diff
-- Inventory: 4 MMbbl × a $10–20/bbl move = ±$40–80M/yr. Par Hawaii's price lag ran from +$0.40/bbl (Q4 2025) to
-  −$10.03/bbl (Q3 2026) (E073).
+- Inventory: 4 MMbbl × a $10–20/bbl move gives ±$40–80M per price shock. An annual frequency or variance would
+  require a separate return and position model. The cited Par Hawaii price-lag observations are +$0.40/bbl
+  (Q4 2025) and −$10.03/bbl (Q3 2026) (E073).
```

```diff
-30 kb/d (10.5 MMbbl/yr), about 12 kb/d specialty, 9 kb/d asphalt, 9 kb/d fuels. Franchise premium 12 kb/d ×
-$10–25/bbl × 350 d = $42–105M/yr, about the size of EBITDA ($4–10/bbl → $42–105M/yr). Decision-capturable ≈ $8–50M/yr
-($0.8–4.8/bbl), $6–40M without SRE. No churn, premium-distribution or qualification-lead-time data exist; the
-retirement threshold is evidence that franchise risk is below 5% of the premium. The franchise is the asset, which is
-why IW-30's customer state machine exists (§29).
+At 350 operating days, 30 kb/d gives 10.5 MMbbl/yr. Specialty, asphalt and fuels contribute 4.20, 3.15 and
+3.15 MMbbl/yr on the stated slate. The assumed specialty premium (`4.20 MMbbl × $10–25/bbl`) and assumed EBITDA
+(`10.5 MMbbl × $4–10/bbl`) both give $42–105M/yr. P02's broad capture scenario [U] gives $8–50M/yr, or
+$0.76–4.76/bbl. Its no-SRE scenario [U] gives $6–40M/yr, or $0.57–3.81/bbl, and is the comparable decision-only
+prior. Churn, premium distribution and qualification lead time are unmeasured here [U]. Retirement requires
+evidence that franchise risk lies below 5% of the applicable premium ($2.10–5.25M/yr on these inputs; IW-30, §29).
```

### Arithmetic cross-checks

- §38.4 known-σ MDEs at 30 independent seasons on B7's basis are `$0.42454/$0.58453M` (trim), `$10.28109/$14.15559M` (Compat) and `$20.38828/$28.07173M` (slate shift), dev/flagship. On the stated 54.79 MMbbl basis the equivalents are `$0.00775/$0.01067`, `$0.18765/$0.25836` and `$0.37212/$0.51235` per barrel. Rounded table entries remain suitable once their nominal test and plug-in status are explicit. The unspent z-sums and the 1.8957× sample-size factor reproduce. The dev spending inflations at indices 1, 5, 10, 50 and 500 are respectively 1.2110, 2.0239, 2.4084, 3.3281 and 4.6500.
- §37.6 continuous monthly E[H] = 150.50056 months, P(H ≤ 12) = .07688365 and P(H > 120) = .44932896. Under annual γ = 1/1.08, E[H] = 13.5 years and P(H > 10) = .46319349. The γ = .08 mistake yields E[H] = 1.0869565 periods. The new IW-27 proposals qualify the target and statistical decision. They preserve Round 1's reproduced cap and expected runtime.
- §37.2 cadence fixture reproduces 92.31/98.02/99.34/99.98 before telescoping and 92.31 at every cadence afterward. The one-path GB-B2-2 recomputation is −59.7921; the FOIL-2 close calculation gives $26.4M raw, −$27.0M inventory and −$0.5M shortage, for −$1.09269M discounted. These are fixture arithmetic only.
- §37.5's 120-day remaining outage contributes `365(1−exp(−.08×120/365))/.08 = $118.43566M` on X3's no-second-event path. X3's conditional first-event integration reports raw D−M `$55.65977M`. Its separate simulation reports full-state marked `−$8.32M`; the T2 original marked `−$1.238M`, 40-year `−$257M` and planted-discount `+$83M` figures remain reported toy outputs **[U]** here. They do not identify per-stratum matched mark error.
- J.1 uses $7.0M/yr per $0.10/bbl on 70 MMbbl (or $7.3M at 365 days). At 350 days $0.25/$0.50/$1.00 produces $17.5M/$35M/$70M. J.6's $21.0M versus $21.9M at $0.30/bbl reproduces. J.8's B2 token assumptions round from 2.013M standing-order and 24.090M daily tokens per refinery-year on the §35.8 four-seat fixture, or about 8.36%. Actual σ, policy token bills, throughput and observed site-level value remain **[U]**.
