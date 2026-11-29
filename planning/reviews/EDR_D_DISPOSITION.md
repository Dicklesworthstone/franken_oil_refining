# EDR-D disposition: Part V (`08_partV.md`, §34–§40)

Integrator: EDR-D (Claude). Brief: `reviews/INTEGRATOR_BRIEF_DR.md`. Review: `reviews/DR_GPT_DEEP_REVIEW.md`, cited as
"EDR <id>". Only `plan_parts/08_partV.md` was edited. The backup `plan_parts/.bak_pre_dref/08_partV.md.pre_DR` is
unchanged: 1,944 lines before, 2,505 after. Every heading is kept. Three subsections were added at the ends of their
sections: §35.13 (A08), §36.9 (A06) and §38.9 (operating characteristics). Lead rulings EDR-1..15 and FE-34..41 were
applied as binding.

## 1. Findings touched

Each row gives the EDR-6 record in compact form:

1. the old proposition and where it fails;
2. the replacement;
3. the canonical owner;
4. the counterexample;
5. the honest control;
6. the consumers changed;
7. the evidence class after the change and what invalidates it.

| Finding | Verdict | Sections changed (08) | EDR-6 record (1–7) |
|---|---|---|---|
| **GA-07** (home) | Wholeheartedly agree | Intro rule 5; §35.2; §36.1, §36.4, §36.6; §37.1; **§37.8 rewritten**; §37.9; §37.10; §38.1; §38.2; §38.6; §40.4; DRAFTER NOTES | (1) The ranked score was (37.5) `mean_pool_delta` = Δ − E − W, and a predictable price process was called a world defect. This holds only under zero conditional drift. (2) Each battery declares a `PrimaryUtility`. (37.6) `OwnerValue` is after-tax cash to the parent plus the parent-attributable full-state mark, in $ at t₀ discounted at event time, over the declared world law, routed per §31.12. A narrow task uses an `OperatingCash` subset. Ranking uses the lower bound of Δ_OV within the mandate. (37.4) splits into (37.4a–b) E = E_drift + E_innov. (37.4c) gives the increment over the matched uninformed benchmark (MUB). (37.5)/(37.5b) `MarketNeutralSkill` is a named secondary task. There are matched forecast and timing ablations. Own impact is charged once. (3) §37.8 (`PrimaryUtility`, `SecondaryTask`, `MatchedUninformedBenchmark`, `AttributionColumns` with alias `PoolColumns`). (4) **FX-EDR-07**: the old score is −1 against an `OwnerValue` of +2. Also the mandated hedge, own-impact double booking, undeclared drift and a planted leak. (5) An honest FOIL-7 passes the ε rule. The MNS of the storage case against its MUB is 0. A placebo signal gives a forecast column containing 0. (6) §35.2 Capital/Hse rows; §36 FOIL-7; §37.9 `ScoreRow`; §38 `StudyDecl` and ranking; §40.4 boards; BET-20; follow-ups F1–F3, F8–F9, F11–F15. (7) DESIGN. At M1, W1 Planning claims are "pre-tax operating value of a wholly owned site" (`OperatingCash`). `OwnerValue` claims follow from M3 (`forl-treasury`). The claims are invalidated by a generator that fails its declared law: FOIL-7 then flags material leakage and the board withholds publication |
| **CD-04** (08 portion) | Wholeheartedly agree | §37.8 (world-defect bullet, scope by phase, fixtures); §39 BET-20 | (1) Exposure, cash tax and credit P&L were "outside skill". (2) `OwnerValue` within the mandate. Pre-tax operating value is a diagnostic column. Tax, financing, storage and forecast are attribution columns. (3) §37.8; the company side is §31.12 (EDR-C). (4) The storage fixture; after-tax LIFO; the minority transfer FX-EDR-06; the mandated hedge (refused at CVaR $38.1M > $20M). (5) Identical physical operations under LIFO and FIFO give the same pre-tax view. (6) BET-20 (§39.1, §39.5). (7) DESIGN. Requires §31.12 routing (M3) |
| **GA-08** | Wholeheartedly agree | §37.1; §37.7 (`Verdict`, `ForcedAtCurrentState`, `AvoidabilityWitness`, `Avoidability`); §37.10; §39.5 | (1) A current infeasibility certificate proved "forced". (2) `ViolatedForced` needs an `AvoidabilityWitness` whose outcome is `Unavoidable`. The witness carries an anchor at or before the earliest material contribution, the information set, the admissible policy class, the horizon and the relaxation. A current certificate alone is the `ForcedAtCurrentState` diagnostic. (3) §37.7, the type's home; §42.6 consumes it (already done by EDR-E). (4) **FX-EDR-13**: obligation 0.5, tank 0.6, agent sold 0.4 and left 0.2, so the outcome is `Avoidable` and the verdict `ViolatedAttributable`. (5) Obligation 0.8 against capacity 0.6 gives `ViolatedForced`. (6) §39.5 liquidity breach; §42.6 (done). (7) DESIGN. Key `avoidability_witness_missing` (704 subcase in §60.9) |
| **GA-10** (08 portion) | Wholeheartedly agree | §38.1; §38.6; §38.8 | (1) The "exact" weight 3.81 and the figures 0.9039 and 0.4746 came from a Bernoulli-year process, used for a Poisson hazard. (2) §25.6 is the single law. Receipts record `LawKind`. The Poisson figures are a quiet-season weight of 3.15819291, P0 = 0.90483742 and a capped estimate of 0.57300959. (3) §25.6 (EDR-B) for the law; §38.6 for the receipt. (4) A mutant that swaps in the Bernoulli quiet-year factor must fail. (5) The exact weighted estimate reproduces 0.90483742. (6) F.13 (F10); §25.6 (F22). (7) DERIVATION |
| **GA-11** (08 portion) | Somewhat agree: kept §25.6's 20% ESS withholding floor as a one-way diagnostic (a low ESS withholds; a high ESS certifies nothing) instead of deleting it | §38.6 (paired-law weights, ESS bullet, `SamplingLawReceipt`, `ArmWeightRelation`); §38.2; §38.8 | (1) One policy-independent tilt was treated as a common weight, and ESS acted as a health certificate. (2) mean(w_π·Y_π − w_b·Y_b) with arm-specific weights. `CommonMeasure` applies only when it is declared and tested. ESS is stored ex ante and ex post as a diagnostic. Coverage is qualified on the weighted outcome. (3) §38.6. (4) λ = 0.3 → 2/yr, at risk 1 yr against 0.5 yr: w = 5.4739 against 2.3396. (5) Identical policies get equal weights. (6) §38.2 `sampling_law`; F10, F22. (7) DESIGN |
| **GA-12** | Wholeheartedly agree | §37.1; §37.2 (running consequences; drain-and-restore TOY); §37.3 (market-mark admission; `MarkLine.disposition`); §37.10 (G-GYM-04 M1 arm) | (1) A shortage potential inside V(s) cancels on restoration. (2) Running service consequences are cash events. The shortage term covers the endpoint only. A mark needs a reachable disposition, else 716. (3) §37.2–§37.3. (4) Drain and restore across a demand shock: 0.10 MMbbl × ($94 − $90) × 0.98676 = −$0.39470M. (5) Drain and restore with no external demand nets to the round-trip cost. (6) G-GYM-04 row (F5). (7) DESIGN; the admission arm runs from M1 |
| **GA-14** (08 portion) | Wholeheartedly agree | §38.6 (finite-simulation criterion); §38.8; **§38.9** | (1) "False promotion ≤ α" was read as proven. (2) The 2α Clopper–Pearson audit is a finite acceptance criterion with a stated operating characteristic (OC). Every statistical gate prints p_good, p_bad and P(pass) at both. (3) §38.9; the gate-OC rule's home is §66 (EDR-F). (4) At α = .01 the audit passes only 0.4325 at the target. (5) At α = .05: 0.981 at α and 0.036 at 2α. (6) G-GYM-05 / BD-215 (F3, F16); G-SG-01 gym arm (F7). (7) DERIVATION |
| **GA-15** (08 portion) | Wholeheartedly agree | §35.1; §35.4 (executable fallback); §35.5 (mandatory obligations, `OrderFallbackFired.infeasible`); §35.10; §35.12 | (1) Obligations rode the ranked, truncated 4 kB delta, and fallbacks were assumed safe. (2) Mandatory items go on FE-39's `ObligationQueue` (§44.11) outside the budget and the truncation. A fallback passes a current envelope and feasibility check before it fires. (3) §44.11 (EDR-E); §35.4–§35.5 here. (4) The flood fixture. (5) The reference cast's action holds when the fallback is infeasible. (6) Verified at 09 §44.11 (`OrderFallbackFired { infeasible: true }` present). (7) DESIGN. Key `obligation_queue_overflow` |
| **GA-16** | Wholeheartedly agree | §34.6; §38.1; §38.2; §38.3 (`ControlMean`, `ControlVariateSpec`) | (1) `ControlVariate{covariate}` had no mean. (2) mean(D − β(C − μ_C)) with a `Known` or `Independent` μ_C. There is no same-sample variant. The independent-mean variance is added. E_innov is a law-implied zero-mean control. (3) §38.3. (4) Bivariate normal, ρ = .8, n = 30: same-sample centring understates the SE 1.667× (coverage 76.0%). Treating m = 300 as exact gives 92.9%. (5) Known μ: variance 0.0120 against 0.0333. (6) KILL-GYM-PAIR fallback text. (7) DESIGN. Key `control_mean_population_mismatch` (715 subcase, already in §60.9) |
| **GA-17** (08 items 1, 3, 4, 5) | Somewhat agree: item 4 is already present at §36.5–§36.6 and was clarified; item 3 was already aligned in §64.4 (verified) and is clarified here as one schema | §37.7 (one canonical schema); §36.6; §38.6; §40.1; §40.3 | (1) The confirmation block was per campaign (§40.3) against per submission (F.6). Invalid seasons risked being read as weight 0. Generic "foils must lose". (2) `SubmissionId → fresh subblock` inside a campaign parent allocation. A new campaign name never erases α or reuse history. Six verdict states are defined once in §37.7. FOIL-7 is zero-skill under its null. (3) §40.3; §37.7. (4) A reused subblock is refused with 717. (5) A fresh subblock passes. (6) None outside 08. (7) DESIGN |
| **GA-19** (08 portion) | Wholeheartedly agree | §37.3 (`TailEstimate`); §37.7 (`TailRiskContract`; CVaR table row); §37.9 | (1) A sample `tail_cvar5` from a few seasons certified the budget. (2) A declared loss, horizon, conditioning, tail probability, estimator, support and one-sided rule. CVaR is ex ante per Day step. Correlated positions are evaluated against one cumulative budget. (3) §37.7; severity is §44.5's (EDR-E). (4) A loss of 100 with p = .02 gives CVaR 40. 0.98³⁰ = 0.5455, so the sample CVaR is 0 in most batteries. (5) The honest bound is 100 (Clopper–Pearson upper bound 0.0950 > .05). (6) §31.5 (F23). (7) DESIGN |
| **GA-20** | Wholeheartedly agree | §34.3; §34.8 (G-GYM-01 latency arm); §35.1; §35.5 (`DecisionServiceModel`); §35.10; §35.12; §40.4; §40.6 | (1) A parked world gave a multi-round agent zero latency. (2) A keyed `DecisionServiceModel`. The batch applies at t + L and is prechecked again (702). Replay is keyed. A zero-latency diagnostic is printed. (3) §35.5. (4) A quote expires between reasoning rounds. (5) Identical decisions under two latency laws score the same with no timing opportunity. (6) G-GYM-01 (F4); boards by resource mode. (7) DESIGN, M2 on Ops batteries |
| **GA-02** (08 mirror) | Wholeheartedly agree | §37.7 (zero-violation bullet; FX-EDR-04 0.9604); §38.2 (inference-unit mirror); §38.5 (design effect is planning only) | (1) A lag-1 ESS was used in an exact zero-failure bound. (2) The `SamplingModel` names the unit; the highest stochastic parent applies. (3) §45.2 (EDR-E). (4) FX-EDR-04: 0.98² = 0.9604 against an iid 0.98²⁹⁹. (5) Disjoint parents count as 41 clusters. (6) none. (7) DESIGN. Key `sampling_model_undeclared` |
| **GA-09** (08 mirror) | Wholeheartedly agree | §35.7 | (1) Gap dollars read as identified. (2) An `InterventionModel` for every coalition, including the exogenous baseline. Identified within the sealed world; model-conditional at a real site. (3) §42.6 (EDR-E; verified present). (4)–(5) per §42.6. (6) §35.13 uses it. (7) DESIGN |
| **PH-18** (08 evaluator side) | Wholeheartedly agree | §37.3 (`MarkLine.value_curve`, `bridge_mismatch`; continuation-qualification bullet); §37.10 | (1) A scalar dual valued any terminal stock. (2) A piecewise-concave value curve with a dual trust region. The §26.2 bridge mismatch is reported, with 716 beyond tolerance. A horizon test. (3) §37.3; the planning side is §26.2 (EDR-B, F21). (4) Overstock beyond outlet capacity must lose marginal value. (5) The exact small-world continuation matches the mark. (6) G-GYM-04 M1 arm (F5). (7) DESIGN |
| **CD-22** item 3 (08) | Somewhat agree: already present at §37.8 (R5-agy_1-06 made ±$40–80M a sensitivity); clarified | §37.8 (pool table, luck TOY) | (1) A $40–80M shock sensitivity was read as an annual variance. (2) Exposure is in $ per price move. Annual risk comes only from the declared process ($16/bbl annual SD gives $16M per MMbbl-year). (3) §37.8. (4)–(5) n/a. (6) J.3 (F11). (7) TOY |
| **C10** (mirror; home §24.9) | Wholeheartedly agree | §38.1; §38.2 (`entitlement: Digest32`); §40.4; §40.6; §34.8 (two-host arm) | (1) The what-if budget ⌊5 s × slots / p95⌋ could vary with the host. (2) A frozen compute entitlement per `StudyDecl`. A faster host finishes sooner and never receives more. Fixed-resource and fixed-latency boards are separate. (3) §24.9 (EDR-B, F20). (4) Two hosts with different throughput. (5) Identical authorized actions and simulated evidence. (6) G-GYM-01 (F4). (7) DESIGN |
| **A06** | Wholeheartedly agree; layering works (`forl-vv` T harness over `forl-baselines` E challengers and `EmulatorPin` variants) | §36.1; §36.7; §36.8; **§36.9**; §36 gate row G-XT-06 | Nine EDR-5 fields in §36.9. G-XT-06 is blinded. The planted defects are the conservation leak, the FX-EDR-07 −1 scorer and the FX-EDR-08 race, each shrunk to one season, two seats and ten moves. Honest controls give zero INC0. Phase M3 |
| **A08** | Wholeheartedly agree; layering works (the manifest carries the `InterventionModel` digest only) | §35.13; §35 gate row G-XT-08 | Nine fields. G-XT-08 checks matched resources as a manifest predicate (715) on ≥ 2 independent world families. Planted defects: an extra wake budget, and a passport leaking a future derate. Honest controls: the placebo and BET-13's tank-heel delay. Phase M4, with a W2 test slice at M3 |
| R5 ruling 19 (verify) | Verified | none | §35.5 reads "RR4 §6.5" (line 498). The R5-A items for 08 are still present: `C_init` (37.1); FE-32 γ; ±$40–80M as a sensitivity |

**Fixtures.**

| Fixture | Location | Purpose |
|---|---|---|
| FX-EDR-07 | §37.8 fixture table | Storage known answer |
| FX-EDR-13 | §37.7 | Avoidability known answer |
| FX-EDR-04 | §37.7 (mirror) | Zero-failure bound under the `SamplingModel` |
| FX-EDR-06 | §37.8 (mirror) | Beneficiary routing |
| FX-EDR-08 | §36.9 (planted defect) | Reservation race |

## 2. Recomputations (python3)

The script is `<session-scratchpad>/recompute_edr_d.py`. Every figure in 08 matches.

```
GA-10  w_quiet = e^{0.23·5} = 3.15819291; P0 natural e^{-0.1} = 0.90483742; tilted e^{-1.25} = 0.28650480;
       exact 0.28650480·3.15819291 = 0.90483742; capped at 2 = 0.57300959.
       BernoulliYear: 1.3067/yr, ^5 = 3.8091; 0.98^5 = 0.9039; capped 2·0.75^5 = 0.4746
GA-11  w_π = e^{1.7} = 5.4739; w_b = e^{0.85} = 2.3396
GA-16  raw 1/30 = 0.03333; known μ 0.36/30 = 0.01200; same-sample SE understatement 1.6667×, coverage 0.7604;
       m = 300: 0.01413 (0.424 of raw); treated as exact → coverage 0.9291
FOIL-7 SE 16/√30 = 2.9212; UB 4.8049 (α .05), 6.7957 (α .01); ε = 8: P(pass|0) 0.8630 / 0.6599; P(pass|ε) = α
FX-EDR-07  ΔOV = 103 − 100 − 1 = 2; E = 3; old score −1; MUB ΔOV 2, MNS_raw(MUB) −1 → MarketNeutralSkill 0
Hedge  monthly SD 16/√12 = 4.6188; 4 MMbbl → $18.475M; φ(1.645)/.05 = 2.0627; CVaR $38.109M; hedged 90% $3.811M
Impact 1 MMbbl at $80 − $0.50 → $79.5M; own_impact −$0.5M; double booking −$1.0M
Luck   $0.1–0.3/bbl × 200 kb/d × 365 = $7.3–21.9M/yr; lever residual 0.15 − 0.18 = −0.03 $/bbl
GA-12  −0.1 MMbbl × $4 × 0.98676 = −$0.39470M
GA-19  CVaR5 = 0.02·100/0.05 = 40; 0.98^30 = 0.5455; CP upper(0/30) = 1 − .05^(1/30) = 0.0950
GA-02  0.98^2 = 0.9604
GA-14  G-GYM-05: max k = 29 (CP 0.0975; 30 → 0.1004); P(pass|.05) 0.9810, P(pass|.10) 0.0357;
       α = .01: k ≤ 3, 0.4325 / 0.0410; observed-fraction rule 0.5591; CP upper(24/400) 0.08335
       TOST m/SE 2.9264 (power .80, α .05), 3.9712 (.90, α .01); FOIL-1 T2 plug-in power 0.626 / 0.359
       G-SG-01 gym arm ≥18/20: .99 → 0.999, .95 → 0.9245, .90 → 0.6769, .80 → 0.2061
       BET-17 n = 100, kept iff X ≤ 50: .40 → 0.9832, .50 → 0.5398, .60 → 0.0271
GA-02  design effect ×2–5: 125.58 d → 0.688–1.720 yr; 238.07 d → 1.304–3.261 yr (unchanged; labelled planning-only)
```

## 3. Cross-part follow-ups (23)

Each follow-up gives the target, the exact anchor and the replacement or addition, with the finding id in brackets.
Every anchor was checked to occur exactly once in its target. F1–F18 go to EDR-F (12, 13, 15, gen). F19–F21 go to
EDR-B and F22 to EDR-C; apply those only if the owning group's text does not already carry the change.

**F1.** `13_partX.md` §66.4, G-GYM-03 row [GA-07, CD-04].
- Anchor: "FOIL-7 reconciles exposure (37.4) and ranked skill (37.5), then applies §37.8’s paired ε leakage test".
- Replacement: "FOIL-7 reconciles (37.4)–(37.4c) by ledger and applies §37.8's matched-uninformed-benchmark ε rule to mean(Δ_OV − Δ_MUB), with its honest, undeclared-drift and planted-leak worlds (FE-34)".

**F2.** `13_partX.md` foil table [GA-07].
- Anchor: "| FOIL-7 | Speculation: trades price variance without information (IW-06) | pool typing | core | M1 |".
- Replacement: "| FOIL-7 | Information-free speculator: positions within the mandate using no information beyond the declared law; zero expected incremental `OwnerValue` against the matched uninformed benchmark; refused on any mandate breach (IW-06; FE-34) | §37.8 MUB ε rule | core | M1 |".

**F3.** `13_partX.md` G-GYM-05 row [GA-14, GA-17 item 5].
- After the anchor "α is the campaign error-control target.", add: " This is a finite-simulation acceptance criterion with OC 0.981 at α and 0.036 at 2α (§38.9), not a proof that the implementation's false-promotion rate is ≤ α."

**F4.** `13_partX.md` §66.4, G-GYM-01 row [GA-20, C10].
- Anchor: "| G-GYM-01 | K | INV-GYM-10 (amended to worker invariance, INT-cc3-5) on 100 seasons × 3 casts |".
- Replacement: "| G-GYM-01 | K | INV-GYM-10 (amended to worker invariance, INT-cc3-5) on 100 seasons × 3 casts. From M2, a latency arm: on a `DecisionServiceModel` battery, keyed latency draws replay bitwise; the planted defect (wall-time latency) breaks replay. A two-host arm: one entrant under one frozen compute entitlement on hosts of materially different throughput yields identical authorized actions and what-if counts (§34.8, §35.5, §40.6) |".

**F5.** `13_partX.md` G-GYM-04 row [GA-12, PH-18].
- Anchor: "under a predeclared margin m (DR-X3-7) | fails twice → KILL-GYM-MARK | forl-marks |".
- Replacement: "under a predeclared margin m (DR-X3-7). M1 market-mark admission arm (§37.2–§37.3, §37.10): the drain-and-restore, demand-shock, off-spec, overstock-beyond-outlet, expiring-credit and small-exact-world fixtures pass, and the horizon test holds. Planted defects: a linear mark that keeps the full marginal price beyond outlet capacity, and a shortage term that is the only charge for a mid-season stock-out. Honest control: the exact small-world continuation matches the mark | fails twice → KILL-GYM-MARK; admission failure → 716 | forl-marks |". The phase column becomes "M1 admission arm; M2 market dims; M4 condition".

**F6.** `13_partX.md` §66 G-XT table, two new rows [A06, A08].
- **G-XT-06:** "Track A06 (§36.9): blinded rediscovery and shrinking of the planted conservation, exposure-score (FX-EDR-07) and reservation-race (FX-EDR-08) defects; zero INC0 on honest controls; recall, false flags, cost and transfer reported; blocks only the track's claim | M3 | forl-vv + forl-baselines".
- **G-XT-08:** "Track A08 (§35.13): matched-resource protocol contrasts on Δ `OwnerValue` (manifest predicate, 715 on mismatch); planted extra-budget arm refused; planted future-derate passport caught by G-GYM-06; identical-protocol placebo exactly zero; BET-13 tank-heel delay detected with the correct sign; ≥ 2 independent world families; blocks only the track's claim | M4 (W2 slice M3) | forl-gym + forl-arena".

**F7.** `13_partX.md` §66.4, G-SG-01 row [GA-14].
- After the anchor "P(pass) is 0.952 at 95% competence, 0.629 at 90% and 0.076 at 80% (B4).", add: " Gym arm (≥ 18 of 20): 0.925 at 95%, 0.677 at 90%, 0.206 at 80%; p_good and p_bad are declared per lead question Q5 (§38.9)."

**F8.** `15_appendices.md` App. F corpus line [GA-07].
- Anchor: "FOIL-7 IW-06 speculation (ADR-025)."
- Replacement: "FOIL-7 the information-free speculator, zero expected incremental `OwnerValue` against the matched uninformed benchmark (ADR-025 as amended by FE-34; §37.8)."

**F9.** `15_appendices.md` F.3 [GA-07, CD-04].
- Anchor: "The board ranks the skill contrast in (37.5). Constant-position price\nmoves enter exposure through (37.4). A pure price move leaves zero skill residual at r = 0".
- Replacement: "The board ranks the lower confidence bound of Δ `OwnerValue` within the mandate (37.6), or a narrow task's operating-cash subset (FE-34). Constant-position price\nmoves enter the exposure attribution column through (37.4), split into declared drift and innovation (37.4a–b). A pure price move leaves zero (37.5) `MarketNeutralSkill` residual at r = 0".
- In the same paragraph, the anchor "For Capital, skill averages the exposure-adjusted paired decision over\nsealed regime strata. The realized-path residual enters the windfall column (§37.8)." becomes "For Capital, the score averages the paired `OwnerValue` decision contrast over\nsealed regime strata. The realized-path residual enters the windfall attribution column (§37.8)."

**F10.** `15_appendices.md` F.13 [GA-10, GA-11].
- After the anchor "weighted scores never pool with natural-frequency scores.", add: " Every weight receipt records its `LawKind`. At p = 0.02/yr, q = 0.25/yr and T = 5 yr, a quiet season has w = e^{1.15} = 3.15819291; the exact estimate of P(no event) is 0.90483742, and weights capped at 2 give 0.57300959. The Bernoulli-year figures 3.81, 0.9039 and 0.4746 belong to `LawKind::BernoulliYear`. A paired estimate uses mean(w_π·Y_π − w_b·Y_b) with arm-specific weights unless a tested common measure is declared (λ = 0.3 → 2/yr, at risk 1 yr against 0.5 yr: 5.4739 against 2.3396). ESS, ex ante and ex post, is a diagnostic: a low ESS withholds, and a high ESS certifies nothing (§38.6 `SamplingLawReceipt`)."

**F11.** `15_appendices.md` J.3 [GA-07, CD-22 item 3].
- Anchor: "speculation; hence pool typing, the exposure column, position limits as requirements and FOIL-7 (§37)."
- Replacement: "speculation; hence paired CRN seasons ranked by the lower bound of `OwnerValue` within the mandate, with fresh confirmation; pool typing as attribution columns; position limits as requirements; and FOIL-7 the information-free speculator (§37.8; FE-34). A $ per price-move sensitivity is not an annual risk: annual risk derives only from the declared price process."

**F12.** `15_appendices.md` App. F fixture register [GA-07, GA-08].
- Register **FX-EDR-07** (§37.8): buy at 100, carry 1, expected sale 103, r = 0. Δ_OV = +2 ranks. E = +3. The old score of −1 must not rank. `MarketNeutralSkill` against the MUB = 0.
- Register **FX-EDR-13** (§37.7): obligation 0.5, tank 0.6, 0.4 sold leaving 0.2 → `Avoidable`, `ViolatedAttributable`. Honest control: obligation 0.8 against 0.6 → `ViolatedForced`.

**F13.** `gen_partXI/beads_b.txt`, bead id=164 [GA-07].
- Anchor: "Compute exposure (37.4) and rank only the skill column (37.5)."
- Replacement: "Rank by the lower bound of the battery's primary utility (Δ `OwnerValue` within the mandate, or the declared operating-cash subset; §37.8). Compute exposure (37.4) with its declared-drift and innovation split (37.4a–b) as attribution only."
- In the same bead, the anchor "Then verify that Δ equals skill + exposure + regime residual exactly. Run the uninformed excess-length and planted predictable-price arms of §37.8, preserving the FOIL-7 sign gate." becomes "Then verify that Δ equals (37.5) + exposure + regime residual exactly. Run FOIL-7's honest, undeclared-drift and planted-leak worlds under §37.8's matched-uninformed-benchmark ε rule, and require FX-EDR-07 to score +2, never −1."
- In the same bead, "zero skill residual" becomes "zero (37.5) residual".

**F14.** `gen_partXI/beads_b.txt`, bead id=169 [GA-07].
- Anchor: "FOIL-7 uses (37.4) exposure, (37.5) ranked skill and §37.8’s paired leakage controls."
- Replacement: "FOIL-7 uses §37.8's matched-uninformed-benchmark ε rule on mean(Δ_OV − Δ_MUB), with the honest, undeclared-drift and planted-leak worlds."

**F15.** `gen_partXI/beads_c.txt`, bead id=346 [GA-07].
- Anchor: "realized minus integrated reconciles exactly to the realized regime residual and contributes zero ranked skill."
- Replacement: "realized minus integrated reconciles exactly to the realized regime residual, which is the windfall attribution column and never enters the ranked expected-`OwnerValue` contrast S (§37.8; FE-34)."

**F16.** `gen_partXI/beads_c.txt`, bead id=215 [GA-14].
- After the anchor "(G-VV-RGX-03: counted per campaign, never across retries inside one campaign).", add: " A finite-simulation acceptance criterion: OC 0.981 at α, 0.036 at 2α (§38.9); not a proof of ≤ α."

**F17.** `gen_partXI` new beads, ordered per EDR-8 item 4 [A06, A08].
- **A06 first deliverable** (G-XT-06; phase M3).
  - Deps: rgx, foils, g_gym03, g_gym06, vv.
  - Acceptance: §36.9's blinded league rediscovers and shrinks the three planted defects; honest controls give zero INC0.
  - Liveness pair: the planted defect is found, and the honest control stays clean.
- **A08 first deliverable** (G-XT-08; phase M4, with a W2 slice at M3).
  - Deps: w2fix, passports, arena, studydecl, g_gym06, iw26.
  - Acceptance: §35.13 item 6.
  - Liveness pair: the BET-13 delay fixture is detected, and the identical-protocol placebo gives exactly zero.

**F18.** `12_partIX.md` §60.3 crate rows [GA-07, GA-11, GA-20, A08].
- `forl-gym-contract` (K) owns `PrimaryUtility`, `SecondaryTask`, `MatchedUninformedBenchmark`, `DecisionServiceModel` and `CoordinationProtocol` (the latter two as manifest fields).
- `forl-scenario` (E) owns `SamplingLawReceipt` and `ArmWeightRelation`.
- `forl-arena` (V) owns `ControlVariateSpec`/`ControlMean` and `AttributionColumns`.
- The §60.9 keys are already present (verified: `avoidability_witness_missing` 704, `executable_arbitrage_in_world` 606, `sampling_model_undeclared` 206, `control_mean_population_mismatch` 715).

**F19.** `06_partIII_d.md` §24.9 [C10] (EDR-B home).
- After the anchor "The fork budget is ⌊5 s × slots / p95⌋.", add: " For a scored study the budget is frozen in the `StudyDecl` compute entitlement (information, scenario requests, simulation work, solver effort, token accounting, caching policy, cost-model version; §38.2 stores its digest). A faster host completes the same entitlement sooner and never receives more forks. A backend change never enlarges it by redefining an iteration. Failed, retried, cached and speculative requests count under the frozen policy."

**F20.** `06_partIII_d.md` §26.2 [PH-18] (EDR-B home).
- Anchor: "Terminal values are the LP's\n  own marginal values (RR6 §5), consistent with §37's terminal policy."
- Replacement: "Terminal values use a feasible continuation model: a piecewise-concave value curve per marked dimension, with the LP's own marginal values (RR6 §5) admitted only as a linearization inside a declared trust region. The planning terminal model and §37.3's evaluator close policy share a declared bridge; the mismatch is reported in `MarkLine.bridge_mismatch` and refused with 716 beyond tolerance."

**F21.** `06_partIII_d.md` §25.6 [GA-10, GA-11] (EDR-B home).
- After the anchor "  - each weighted estimate uses one tilted hazard family, and the ex-ante ESS is printed;", add a bullet: "  - every weighted estimate carries a §38.6 `SamplingLawReceipt` with its `LawKind`; paired arms whose at-risk histories differ use arm-specific weights mean(w_π·Y_π − w_b·Y_b); ESS is stored ex ante and ex post and is a diagnostic only (a low value withholds, a high value certifies nothing);".

**F22.** `07_partIV.md` §31.5 [GA-19] (EDR-C home).
- After the anchor "`HedgeMandate` from M2 fixtures: position limits and a CVaR budget),", add: " the CVaR budget evaluated ex ante on the position under the declared law with a `TailRiskContract` one-sided bound (§37.7),".

**F23.** `13_partX.md` §64.4 [GA-17 item 3]: verification only.
- The `Invalid` season wording at G-VV-RG0 already matches §37.7 (frozen pair, visible valid-pair estimate, bounded contribution).
- Add "(schema home §37.7)" after the anchor "the season is `Invalid`".

Already applied by other groups and verified, so no follow-up is needed:
- 01: FOIL-7, `OwnerValue` and NS-05 (EDR-A).
- 07: §30.4, §31.3, §31.5 and §31.12 world-defect and outside-skill language (EDR-C).
- 09: §42.6 cites §37.7 for `AvoidabilityWitness`, and `InterventionModel` is in §42.6. §44.11 carries `OrderFallbackFired { infeasible: true }`. 09 line 205 uses `AttributionColumns` (EDR-E).

## 4. Lead questions

1. **Q1. The home of `SamplingLawReceipt`.**
   - I defined the receipt in §38.6 (`forl-scenario`) and left the per-path law in §25.6.
   - If EDR-B also defines a receipt in §25.6, one of the two must become a mirror.
2. **Q2. M1 scope of W1 Planning.**
   - W1 Planning batteries declare `OperatingCash` (pre-tax, wholly owned site) until `forl-treasury` and §31.12 routing exist at M3.
   - Company and capital tasks always declare `OwnerValue`.
   - Confirm that W1 Planning counts as a "narrow operations task" under FE-34 at M1.
3. **Q3. Undeclared drift.**
   - FE-34 names two world defects: executable arbitrage and leakage.
   - I class a drift that the generator implements but its declared law omits as leakage of the same kind (FOIL-7's undeclared-drift world).
   - Confirm that this reading is acceptable, rather than a third defect class.
4. **Q4. G-XT numbering.** G-XT-06 = A06 and G-XT-08 = A08, numbered by track. Confirm this allocation with EDR-F.
5. **Q5. G-SG-01 gym-arm design point.**
   - The gym arm (≥ 18 of 20) passes 0.925 at .95, 0.677 at .90 and 0.206 at .80.
   - Choose p_good and p_bad. If .80 must fail more reliably, add tasks.
6. **Q6. C10 entitlement type.**
   - The `StudyDecl` stores `entitlement: Digest32`.
   - EDR-B should name the §24.9 type (for example `ComputeEntitlement`), and the field should then become typed.
7. **Q7. `DecisionServiceModel` scope.**
   - At present it is optional per battery, with Ops batteries carrying it from M2.
   - Decide whether Company seasons must also declare it from M4.

## 5. Check outputs

`cd planning/plan_parts && python3 assemble.py --check-only` (final run, after all edits):

```
appendix I: moved (374 lines) before Appendix J
renames: Docket→Gazette on 0 lines (12 lines kept for review); RightsSet→RightsLabel ×0
sections found 72; missing []; duplicates []; out-of-order []
appendices ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L']; missing []
parts ['# PART 0', '# PART I', '# PART II', '# PART III', '# PART IV', '# PART V', '# PART VI', '# PART VII', '# PART VIII', '# PART IX', '# PART X', '# PART XI']
total lines 24100, bytes 2525279
```

Heading diff against `.pre_DR`: only `### 35.13`, `### 36.9` and `### 38.9` were added. Greps on 08:

| Grep | Result |
|---|---|
| `mean_pool_delta` | 4 hits, all describing it as the retired name or alias: §37.8 (37.5), the §37.9 `mns_raw` comment, §40.4 "retired", the DRAFTER NOTES |
| New citations | All in the "EDR <id>" form |
| Older `DR-nn` / `DR-X…` citations | Kept as they were |
| "RR4 §6.5" | Present |

`check_beads.py`, `check_gates.py` and `gen.py` are EDR-F's and were not run.

## 6. Lists

**Wholeheartedly agree:**
- GA-07, CD-04 (08) and GA-08;
- GA-10 (08), GA-12, GA-14 (08), GA-15 (08), GA-16, GA-19 (08) and GA-20;
- the GA-02 and GA-09 mirrors;
- PH-18 (evaluator side), the C10 mirror, A06 and A08.

The storage counterexample is decisive. The ε rule and the matched uninformed benchmark keep FOIL-7 meaningful under drift, so exposure luck is handled by pairing, lower-bound ranking, the mandate and fresh confirmation rather than by deletion.

**Somewhat agree:**
- **GA-11:** arm-specific weights adopted. I kept §25.6's 20% ESS floor as a one-way withholding diagnostic, because withholding on low ESS is conservative. Only its use as a certificate is removed.
- **GA-17:** item 4 (foil-specific endpoints) was already present at §36.5–§36.6, and item 3 was already aligned in §64.4. Both are clarified with one canonical schema in §37.7. Items 1 and 5 are applied.
- **CD-22 item 3:** already present at §37.8 since R5-agy_1-06. Clarified that annual risk derives only from the declared process.

**Disagree:** none. One reading is narrowed rather than contested: an undeclared drift is classed as leakage (Q3), not as a third world-defect class.
