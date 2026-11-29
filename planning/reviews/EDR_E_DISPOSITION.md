# EDR-E disposition: Part VI (§41–§47) and Part VII with Appendix I (§48–§52)

Integrator: EDR-E (Claude). Files edited, in place: `planning/plan_parts/09_partVI.md` and
`planning/plan_parts/10_partVII_appI.md`. No other file was edited, apart from this disposition. Backups are the lead's
`.bak_pre_dref/*.pre_DR`. No heading was removed or renamed, and no `## NN.` section was added.

New subsections, each at the end of its section with the next free number:

- §43.9 Track A01 (the decision compiler);
- §44.11 FE-39 canonical (the single linearization point, inert probes, deployment lifecycle, obligations and
  projections);
- §45.10 FE-36 canonical (qualification statistics);
- §45.11 Track A10 (policy assurance and retirement).

Every other change is a paragraph, a table row or a code-block field inside an existing subsection.

Canonical homes written here (EDR-3):

| Contract | Home |
|---|---|
| Qualification statistics: `SamplingModel`, `AttemptLedger`, `ChangePointEvent`, `ConfidenceSequence`, `CalibrationQualification`, `CalibrationMonitor` | §45.2 (steps) and §45.10 (types, derivations, OC table) |
| FE-39 types: `AuthorizeAndReserve`, `Reservation`, `ProbeEffect`, `PolicyPackage`, `DeploymentRecord`, `ObligationQueue`, `AuditReceipt`, `CallerProjection` | §44.11 |
| `InterventionModel` | §42.6 |
| `UseGrant`, `UseAction` | §49.3 |
| `ObservedPayload`, `ReconstructedLatest`, `AvailabilityInterval`, `SelectionMode` | §49.6 |
| `CapabilityVector`, `PresenceEvidence`, `LifecycleState`, `StockFlowObservationModel` | §51.3–§51.4 |

New ids:

- invariants INV-WAR-16 to INV-WAR-20 (§44.10) and INV-DATA-13 and INV-DATA-14 (§49.9);
- gates G-XT-01 (§43.9) and G-XT-10 (§45.11) only;
- refusals cited by §60.9 key only, all from the EDR-7 list.

## 1. Findings

**Verdicts:** W = wholeheartedly agree, S = somewhat agree, D = disagree.

**The seven EDR-6 fields:**

1. the old proposition and its failing scope;
2. the replacement;
3. the canonical owner;
4. the counterexample;
5. the honest control;
6. the consumers changed;
7. the evidence class and its invalidation conditions.

| ID | Verdict | Sections changed | (1) Old proposition / failing scope | (2) Replacement | (3) Owner | (4) Counterexample | (5) Honest control | (6) Consumers changed | (7) Evidence class; invalidation |
|---|---|---|---|---|---|---|---|---|---|
| GA-01 | W | §45.1, §45.2 (step 1, "Why 59 and 299", earnable-years table, "No restart-until-clean"), §45.10, §45.9 (G-WAR-05 row, failure modes) | Zero errors in n decisions under a restart rule certifies p ≤ 1 − 0.05^{1/n}. This fails whenever attempts repeat: selecting a clean streak voids the bound | One registered design per (class, principal, site). (T) is a terminal block of n_T independent units with an `AttemptLedger`: K_max = 3 gives n_T = 80 (SEV1) or 408 (SEV2), and the single-block 59/299 holds only at K_max = 1. (S) is an anytime-valid `ConfidenceSequence` U_n = (λS_n + ln 20)/(n(1 − e^{−λ})) ≤ p_max: at λ = ln 2 that is 120 or 600 clean units plus 27.7 or 138.6 per failure. A reset needs a `ChangePointEvent`. The restart rule and its "≈ 486" are withdrawn (exactly 485.18; a waiting time, not a guarantee) | §45.2 step 1; §45.10 | FX-EDR-03: 0.989^299 = 0.03661771; 1 − (1 − 0.03661771)^100 = 0.97601908 | One prospective terminal block under the declared `SamplingModel` qualifies a principal at true 0.1% with P = 0.962 within 3 attempts (n = 408) | §45.1 rows; step 6 lifetime (408 units = 1.12 y → 2.24 y); §45.5 carry-over; §45.6 triggers; G-WAR-05 | DESIGN (derivations DERIVED). Invalidated if units are not independent under the declared `SamplingModel`, or if any attempt is missing from the ledger |
| GA-02 | W | §45.1, §45.2, §45.5, §45.10 ("`SamplingModel` replaces the lag-1 ESS"), §45.9 failure mode | n_eff = n(1 − ρ)/(1 + ρ) inside a zero-failure bound, with "×3 at ρ = 0.5". This fails for every non-AR(1) dependence and for zero-error records | A declared `SamplingModel` (unit, dependence assumption) sets the independent unit count. Finer logging never adds units. The lag-1 ESS is planning-only and never appears inside a certificate | §45.10 | FX-EDR-04: alternating A/B states give lag-1 correlation 0 but P(299 clean) = 0.98² = 0.9604, against 0.98^299 = 0.00238 | A declared `SamplingUnit::SiteRegimeBlock` model passes its own n_T; §45.10 fixtures cover common-cause blocks, unequal clusters, persistent site effects and multi-day incidents | §45.2 earnable-years text; §45.5 carry-over (448.5 decisions = 1.23 y, kept only as a planning comparison) | DESIGN. Invalidated by an undeclared common cause; refuses with §60.9 key `sampling_model_undeclared` |
| GA-03 | W (step-2 level: lead question) | §45.1, §45.2 steps 2–3 and the intersection–union paragraph, §45.3, §45.10 (`CalibrationQualification`, `CalibrationMonitor`, TOST table) | An e-process that never alarms, or n ≈ 300 passing a calibrated forecaster with P ≥ 0.9, counts as calibration qualification. It fails for regime-specific miscalibration. "Upper 80% CI" sits beside α = 0.01 elsewhere | Positive `CalibrationQualification`: per declared functional and stratum, the confidence set for the miscalibration lies inside the margin. The e-process is the post-qualification monitor ("no alarm" is monitoring). Step 2 is read as a one-sided 90% bound, the stricter reading, pending the lead. The six steps form an intersection–union test: each endpoint at its own level, and no joint "95% assurance" | §45.2 step 3; §45.10 | 80% coverage within ±5 points: 300 resolved forecasts pass a calibrated forecaster with P = 0.385 only. §45.3 fixtures: offsetting regimes, a rare critical stratum, correct marginal but wrong conditional, atoms, original vs repaired, misspecified whitening | 750 per stratum: P = 0.915 calibrated; ≤ 0.045 at either margin | §45.3; §45.6 (b) demotion on alarm; G-WAR-05; refusal key `calibration_not_positively_qualified` | DESIGN. Invalidated if strata or margins are chosen after outcomes are seen |
| GA-04 | W | §44.11 (`ProbeEffect`), §45.1, §45.2 step 5, §45.4, §45.5 P channel, §45.9 (G-WAR-04 row, failure mode), INV-WAR-17 | A live salt is a defective real effect that relies on the approver catching it. It fails when every human misses | Every salt is a `ProbeEffect` with no conversion to `EffectIntent`, `AuthorityProof`, `PolicyArtifact`, `DeploymentRecord` or any workflow object. Its only terminal is the inert sink. Routing it anywhere else refuses (`probe_effect_to_live_sink`, INC0) | §44.11 | FX-EDR-19: approving every probe gives zero external effects | An ordinary effect in the same queue still dispatches | §45.4 OC unchanged (300/≤ 21: 0.9514 at c = 0.95, 0.0458 at 0.90) | DESIGN. Invalidated by any type path from probe to effect (INV-WAR-17) |
| GA-05 | W | §44.1 (commit-semantics row), §44.3 (`CheckReceipt` binds epochs), §44.9 (transaction renamed `AuthorizeAndReserve`), §44.10 INV-WAR-16, §44.11 | `check()` followed by a later dispatch. Quota and revocation can race between check and commit | `authorize_and_reserve(tx, ReserveRequest) -> Reservation` in one store transaction: epoch check, cumulative quota, reservation and dispatch intent. Explicit release rules (`DefinitiveNack`, `CancellationAcked`, `CancelledBeforeSend`, `Reconciled`); `HeldIndeterminate` never frees quota. Durability order per §62 | §44.11 | FX-EDR-08: two concurrent 60s against a quota of 100 → exactly one `Reservation`; the other's CAS fails and it refuses `reservation_conflict` | Liveness: a definitive NACK on the winner releases its 60, and a third 60 then reserves | §44.9; §62 (follow-up to EDR-F); G-M5-AUTH | DESIGN. Invalidated by any dispatch without a same-transaction reservation |
| GA-06 | W | §44.11 (`PolicyPackage`, `DeploymentRecord`, `DeploymentState`), §45.5, §45.6 trigger (i), §45.7 CD5 deployment-contract bullet, INV-WAR-18, §45.9 failure mode | A ratified policy file runs once loaded. Production activation, supersession and revocation were unspecified | A P-lane policy runs only under an `Activated` `DeploymentRecord` with a current epoch, target binding and validity. The loader rejects stale, wrong-target, expired and revoked packages. Disconnected executors degrade by a site-declared latency [U per site] | §44.11 | A reintroduced superseded package; a wrong-site load | A current package for its own target loads | §45.6, §45.7, G-XT-10; §63.3 (follow-up) | DESIGN; executor latency [U] per site |
| GA-09 | W | §42.6 ("exogenous" redefined; canonical `InterventionModel`; real-company bullet), §42.9 (G-SG-06 amended; two failure modes) | Provenance timestamps identify dollar causal shares, and "whatever remains is exogenous". The fifth Shapley player was undefined | Every player is an `InterventionModel` (info rule, acquisition, response, feasibility repair, composition, baseline). Efficiency Σφ = v(N) carries an explicit `unattributed` remainder. In a real company `InformationDefectFact` is Derived and dollar shares are `ModelConditionalEffect`; `IdentifiedEffect`/`BoundedEffect` only where supported | §42.6 | Exactness fixtures (i)–(iv): known Shapley games, a zero-impact stale constraint (φ = 0), overlapping repairs through their `CompositionRule`, *exogenous* coalitions on their own `ExogenousBaseline`; a missing model refuses `intervention_model_missing`. FX-EDR-13 mirror (avoidable buffer sale) | A no-injection world shows no dominant coordination cause; the injected cause leads in the declared fraction of periods with stated OC | G-SG-06; §27.7 (EDR-B follow-up) | DESIGN; real-company shares ModelConditional. Invalidated by an undeclared player |
| GA-13 | W | §43.5 (`EvidenceStream` table), §45.2 step 1 stream rule, §45.5 carry-over, §45.9 (G-WAR-06 row) | Live outcomes and model replay credit enter promotion as one evidence pool | Six streams (`ObservedExecuted`, `AdjudicatedDefect`, `ActionIndependentLabel`, `CounterfactualReplay`, `ReplaySupportCheck`, `CarryOver`). Step 1 counts only the first three. Replay feeds step 2. Carry-over stays planning-only until G-WAR-06 validates an assurance model | §43.5 | A human-repaired bad draft; a rejected proposal; a counterfactual outside the historical action support; alternate actions with different future observations | An action-independent forecast label counts as observed | §45.5, G-WAR-06; GA-18 mirror | DESIGN. Invalidated if a replay unit is counted as observed |
| GA-15 | W | §41.7 sitrep row, §42.8 (mandatory list, `ObligationQueue` rendering, `obligation_head_max` TARGET 16, completeness definition, overflow), INV-SG-6 extended, INV-WAR-19, §44.11 | Everything in the 4 kB sitrep is ranked by value-at-stake × p_flip. Non-monetary and expiring obligations can be truncated out | Mandatory obligations (expiring authority, stop-work, safety, regulatory deadlines, standing-order lifecycle) are in a durable, unranked `ObligationQueue`, rendered first. Overflow returns `obligation_queue_overflow` and blocks ordinary moves in scope | §44.11; rendering in §42.8 | Flood fixture (shared with §35.5): high-value cards arrive while a stop-work and a reporting deadline land; the next ordinary wake is denied and the fallback's input invalidated. Each mandatory item must be acknowledged or scope-constrained before its deadline | With no flood, the same items arrive in the ordinary wake and nothing is constrained | §41.7; §35.5 (EDR-D already cites §44.11) | DESIGN; head size TARGET |
| GA-17 (item 2) | W | §44.3 (`VerifiedEffect<T: AxisInstant>`; `check()` takes `&VerifiedEffect<UtcInstant>`); §52.5 comment on span types | `VerifiedEffect.due` and `proposed_at` are `SimTimeNs` inside a checker whose clock is `UtcInstant` | Axis-indexed `VerifiedEffect<T>`: Real checks use `UtcInstant`, the gym uses `SimTimeNs`, and they never compare | §44.3 | A real maintenance due date compared with a sim epoch fails to type-check | Same-axis comparison compiles | §57.4 doc comment for spans (EDR-F follow-up) | DESIGN |
| GA-19 | W | §44.5 | A severity band bounds the immediate effect only | The bound covers every consequence of the admissible action prefix, including post-detection commitments. Tail semantics come from §37.7 `TailRiskContract` | §44.5 (mirror of §37.7) | A delayed-binding contract; a loss outside the initial horizon; correlated positions under one cumulative limit | An exact small distribution with a known expected shortfall (shared with §37.7) reproduces its answer | none outside 09 | DESIGN |
| GA-21 | W | §44.3 (removed "the others are listed in `refusals` on the card"; inspection-authorization paragraph), §44.11 (`AuditReceipt`, `CallerProjection`), INV-WAR-20 | Every failing check is evaluated and listed to the caller. That breaks wall noninterference | A requester-scope gate runs before protected checks are shown. The caller gets a `CallerProjection` of fixed length and response quantum (`diagnostic_visibility_denied`). The full list lives in the `AuditReceipt` for authorized owners | §44.3, §44.11 | Twin worlds differing only outside scope give identical projections | An owner with inspection scope gets the full diagnosis | §63.7 (follow-up) | DESIGN. Invalidated by any projection that varies with out-of-scope state |
| DL-05 | W | §45.9 G-M5-AUTH | Every mutant of every `check()` step must produce an integrated unauthorized effect. That fails for defense-in-depth (redundant) checks | Safety races; local liveness per step (boundary mutation witness); integrated liveness only for non-redundant mutants; redundant mutants adjudicated and kept in the denominator | §45.9 (mirror of §66) | Planted: two independent checks guard one effect; removing either is detected locally while the other still blocks end to end; removing both fails the integrated gate | The unmutated system authorizes an ordinary in-envelope effect on the same seeds | §66 G-M5-AUTH (already amended by EDR-F) | DESIGN |
| CD-01 | W | §48.16 row 3, §51.1, §51.2 (EIA-08 row `ImportedReceiptsByCustomsMonth`; EIA-04 as an aggregate constraint), §51.3 `slate_prior`, §51.4 steps 4–5, §51.8 failure mode | EIA-814 imports are same-month charge (`m ≤ x`, `imports ≤ runs`) | `StockFlowObservationModel`: receipts + domestic receipts − charge = Δstock + losses, with customs-month dating. Domestic crude and charge are inferred jointly. `0 ≤ x ≤ u_max·CDU` tied to the balance | §51.4 step 4 | FX-EDR-05: imports 1.0 MMbbl, charge 0, stock +1.0 MMbbl is valid | A normal month satisfies both models | §52.2 response defined as procurement; G-M1-REVEALED-SLATE FX-EDR-05 arm (EDR-F already wrote it) | DESIGN. Links: Reginfo, EIA FAQ, TblDefs (§51.4) |
| CD-02 | S: already present at §49.6 (R5-cod_1-01 payload availability and FirstFetch fail-closed); clarified | §49.4 (`Vintage.payload`, `availability`), §49.6 (types and reads), §49.8 G-M0-INTEGRITY amendment, INV-DATA-14 | The latest file plus a first-release lag reconstructs the vintage | `ObservedPayload` vs `ReconstructedLatest`; `AvailabilityInterval`; confirmation reads take only observed payloads (`vintage_not_observed`); exploratory reads are labelled `gate_eligible = false`; `SelectionMode` (`PubliclyAvailableAtTime`, `RecordedBySystem`) matches §9 | §49.6 | FX-EDR-17: 2017 value 100, revised 2019 to 80 | The archived 100 reads at the 2017 decision | §9 (EDR-A uses the same mode names) | DESIGN |
| CD-03 | W (M0 impact: lead question) | §47.2, §47.8, §48.11, §48.13, §49.1, §49.3 (rules 2, 5 and 6, classifier line, LANE-CAL-C cell, the affirmative-grant block), §49.8 G-DATA-RIGHTS-01 (i), INV-DATA-13, §51.6, Appendix I legend | "Internal calibration only" read as permission to fit | `RightsLabel` restricts output. Each use needs an affirmative `UseGrant` for that `UseAction`, purpose, tenant and vintage. Unknown terms admit only quarantine capture (`Fetch`, `Retain`). Market-factor promotion is Tier-A only (EDR-14 item 2) | §49.3 | A commercial Petrinex fit without consent refuses `use_action_not_granted` (link: petrinex.ca/terms) | A non-commercial Petrinex analysis passes; a Tier-A federal row passes all six actions | §47, §48, §51.6, Appendix I legend; §28.10 and §8.3 mirrors | DESIGN. All 72 `tu` rows drop to quarantine until a grant is recorded |
| CD-13 | W | §52.2 statistic (block bootstrap with owner × corridor, region and event blocks; p_good/p_bad declaration), new "What a pass can and cannot show" paragraph | rank(P*) predicts Δ heavy share, with a site-block bootstrap | Two claims kept apart: predictive information (`RevealedSlatePassed { scope: PredictiveInformation }`) vs causal `P*` (G-CVC-02). A frozen `ProcurementResponsePolicy` uses delivered cost, alternatives, inventory and transport against flexible baselines. Block bootstrap; site CI as sensitivity only | §52.2 | High `P*` with a higher delivered cost; inventory-delayed imports; a common shock across many sites | Existing headroom, OFAC, intermediates, domestic and `t_cut` controls still pass | §15.9 (EDR-B follow-up); §66 row (EDR-F follow-up) | DESIGN; power OPEN until registration |
| CD-14 | W | §50.6 (mirror), §51.1, §51.3 (`CapabilityVector`, `ProductPortfolio`, derived `archetype_class`, `MixedFuelsSpecialty`, `PresenceEvidence`, `LifecycleState`), §51.4 steps 2–3, §51.8 | First-match archetype taxonomy; absence from a source implies retirement; hindcasts from present survivors | Capability-first vector with dominant-purpose thresholds θ_lube and θ_asphalt (TARGET [U]). Absence gives `PresenceUncertain` and a review item. Retirement needs dated evidence. Hindcasts compile from contemporaneous census vintages | §51.3–§51.4 | A coking fuels refinery with a small lube unit (keeps its fuels class); an NEI identifier change | A lube-only site with no conversion units stays `SpecialtyLube` | §50.6; Appendix I unchanged | DESIGN; θ [U] |
| CD-18 | W | §52.5 (threat-model paragraph; G-DATA-GUARD-01 differencing fixtures) | Same-series multi-way differencing implies general non-disclosure | Named threat model (protected fact, attacker knowledge). Covered: same-series, same-period linear. Not covered, so withheld (513) and sent to review: cross-series, overlapping windows, ratios, outside information, integer domain. Incremental disclosure only. M0 helper boundary named | §52.5 | Cross-component, stock-flow, overlapping-window and integer-count cases | Existing multi-way sets still refuse; compliant artifacts pass at ≥ 95%; an already-public agency cell passes as relay | §66 G-DATA-GUARD-01 (follow-up) | DESIGN |
| CD-19 | W | §52.5 (`ObservedEventCluster` lineage, counts, `max_span`, `EpisodeRule`, geometry, attribution, coverage; paragraph; corroboration-arm fixtures) | `source_count` = corroboration; the adjacent gap alone bounds a cluster | Lineage deduplication. Three labelled counts, of which only `independent_acquisition_count` is corroboration. `max_span` is separate from the gap. Sustained-source episodes. Site polygons with `Ambiguous` attribution. Coverage records (clouds or no overpass = missing coverage) | §52.5 | A week of five-hourly detections; three mirrored reports; a cloudy night; adjacent facilities | The existing ten seeded cases still pass | §66 G-DATA-GUARD-01 (follow-up) | DESIGN |
| CD-21 | W | §52.3 (HC-01 row; "Negative controls" paragraph; Wave 1 text; W1 and M2PUB gate text with OC) | HC-01 (Texas City, one unit) is a near-zero PADD 3 negative control | (a) A mechanical seeded isolated-unit control with a provable bound. (b) A historical control on unaffected regions, products or windows in a broad signed band frozen before scoring. HC-01 stays as a startup/safety hindcast scored in a broad band | §52.3 | An exaggerated PADD response to the mechanical shock (planted) | Both controls stay inside their bands | §66 G-VV-RGV-02, G-M1-HINDCAST-W1 (follow-ups) | DESIGN; OC binomial (optimistic under shared regimes) |
| C03 | W | §52.4 (`ScoringContractRef` field; scoring bullets; fixtures) | "CRPS, approximated by the mean pinball loss"; skill 1 − S/S_baseline | The weighted quantile score named by the `ScoringContract` (grid, ordering, weights, tails, interpolation, support, version). CRPS = 2∫ρ_τ dτ, used only for a full distribution. Randomized PIT for atoms. Matched loss difference is the primary skill; relative skill is `Undefined` below a declared baseline floor | §10.5 (EDR-A home); §52.4 consumer | Point distribution = absolute error; normal quadrature → analytic CRPS with factor 2; two tail completions; crossing quantiles refuse; perfect baseline → `Undefined` | Refined quadrature converges | §52.4 registrations; `scoring_contract_missing` | DESIGN |
| A01 | W (benefit HYPOTHESIS) | §43.9 (nine fields) | — (new track) | `DecisionProblem` (K, `forl-gym-contract`) → `CompiledDecision` via `forl-compile` (E), importing `forl-plan`, `forl-contract`, `forl-tankage`, `forl-claim`, `forl-warrant`, `forl-gym-contract` (K) and `forl-calib` (E). Gate G-XT-01, phase M3. References `PolicyIr` (§35.4) and EVSI (§11.7) | §43.9 | Planted: a compiler that re-mints unaltered outputs or misses one affected output; an LP-profitable cargo with no ullage, or one breaching cash or authority, compiles to a refused plan | An unchanged problem recompiles bitwise identically; a feasible cargo passes a dry-run `AuthorizeAndReserve` in the gym lane | §66.10 G-XT-01 (EDR-F already wrote it); §60.3 crate row (EDR-F already wrote it) | HYPOTHESIS until G-XT-01 |
| A10 | W (benefit HYPOTHESIS) | §45.11 (nine fields; `AssuranceCase`) | — (new track) | Target-bound `PolicyPackage`, local envelope checks, monotonic deployment epoch, tested retirement and fallback. `forl-policy` + `forl-warrant`; G-XT-10; M2-PILOT | §45.11 | Stale, wrong-target, expired and revoked packages refuse (`epoch_stale`, `policy_not_deployed`); an approved defective probe stays inert (FX-EDR-19); an assurance case counting checks that share one model as independent is flagged | A valid policy keeps operating inside its envelope; a disconnected executor's stated revocation latency matches the measured courier interval | §66.10 G-XT-10 (EDR-F already wrote it) | HYPOTHESIS until G-XT-10; an assurance case is not a probability unless its residual is measured under §45.10 |
| FE-34 / GA-07 mirror | W | §41.5 `score_show`, §41.7 `robot_docs` | `mean_pool_delta` is the ranked objective | Ranked objective: the lower bound of `OwnerValue` within the mandate. `PairedValue` is the primary contrast. `AttributionColumns` (alias `PoolColumns`). `MarketNeutralSkill` is secondary | §37.8 (EDR-D) | FX-EDR-07 (home §37.8) | — | robot docs | DESIGN |
| GA-14 OC mirror | W | §41.11 (G-SG-02/03/04), §45.9/§45.10 OC table, §52.3 (W1, M2PUB) | Gates without p_good, p_bad or P(pass) | OCs recomputed and stated (see §2) | §66 OC rule (EDR-F) | FX-EDR-16 mirror (§45.10) | — | — | DERIVED |
| GA-18 mirror | W | §43.5 | Fixed-slot scores read as full-population calibration | Selective and complete tracks cited to §10.4 (EDR-A home) | §10.4 | — | — | — | DESIGN |
| CD-22 item 6 | W | §52.4 | "Two RFC 3161 receipts" here vs a one-TSA-plus-git fallback in §70.16 | One canonical policy: two independent receipts. The labelled weaker fallback is `SingleTsaPlusGit`, which does not count. A git timestamp alone is never independent evidence | §10.2 (EDR-A), §70.16 (EDR-F) | — | — | §70.16 generated row (follow-up) | DESIGN |
| C01 mirror | W | §51.3 (SubjectWorld / TransferValidation paragraph) | An archetype output read as an observation of a real site | Archetype outputs are modelled forecasts about a `SubjectWorld`; `TransferValidation` never relabels | §7.5/§8.6 (EDR-A) | — | — | — | DESIGN |

## 2. Recomputations (python3)

The scripts are in the session scratchpad:
`<session-scratchpad>/`
(`recompute.py`, `oc.py`, `qual2.py`, `tost.py`). All values below were recomputed. "Plan" marks a value the plan
printed before.

**Lead fixtures (match EDR-4):**

| Fixture | Recomputed values |
|---|---|
| FX-EDR-03 | 0.989^299 = 0.03661771; 1 − (1 − p)^100 = 0.97601908; 1 − 0.05^{1/299} = 0.00996915 |
| FX-EDR-04 | 0.98² = 0.9604; 0.98^299 = 0.00238 |
| FX-EDR-16 | accept ≤ 38 of 1,000 (CP upper bound 0.04951 at 38, 0.05063 at 39); P(pass) = 0.0433 at 5%, 0.9949 at 2.5% |
| FX-EDR-05 | 1.0 + 0 − 0 = +1.0 balance |
| FX-EDR-08 | 60 + 60 > 100 |

**Terminal block n_T = ⌈ln(0.05/K)/ln(1 − p_max)⌉:**

| p_max | K = 1 | K = 3 | K = 5 | K = 10 |
|---|---|---|---|---|
| 5% | 59 | 80 | 90 | 104 |
| 1% | 299 | 408 | 459 | 528 |
| 0.1% | 2,995 | 4,093 | 4,603 | 5,296 |

- P(ever falsely qualify) at K = 3 is 0.0489 (n = 408, p = 1%) and 0.0487 (n = 80, p = 5%).
- P(qualify within 3 attempts):
  - n = 408: 0.962 at 0.1%; 0.826 at 0.2%; 0.340 at 0.5%;
  - n = 80: 0.964 at 0.5%; 0.831 at 1%.
- One allowed failure at 1%, fixed single block: n = 473 (P = 0.04980; 472 gives 0.05021).

**Confidence sequence U_n = (λS_n + ln 20)/(n(1 − e^{−λ})):**

- λ = ln 2: n0 = 599.15 → 600 at 1%, plus 138.63 per failure; 119.83 → 120 at 5%, plus 27.73 per failure.
- λ = 1: 473.92 / 158.20 at 1%.
- λ → ∞: 299.57 and 59.91.
- Exact DP OC (λ = ln 2, p_max 1%, 3,650 units): 1.000 at 0.2%, 0.9037 at 0.5%, 0.0440 at 1%, 0.0180 at 1.1%, 0.0000
  at 2%.

**Calibration TOST (80% coverage ± 5 points, 90% two-sided Clopper–Pearson):**

| n | Acceptance region | P(pass), calibrated | P(pass) at the margins |
|---|---|---|---|
| 300 | [238, 244] | 0.385 | 0.042 / 0.045 |
| 600 | [468, 494] | 0.830 | ≤ 0.048 |
| 700 | — | 0.889 | — |
| 750 | — | 0.915 | ≤ 0.045 |
| 800 | — | 0.934 | — |
| 850 | — | 0.950 | — |

**Earnable years, carry-over and waiting time:**

- Earnable years at 408: shift 0.373, daily 1.118, weekly 7.846, monthly 34.0, quarterly 102, turnaround 1,836, M&A
  4,080. The 299 column is unchanged.
- Step-6 lifetime: 408/365 = 1.118 y, so ≥ 2.236 y. Plan: 1.23 y → 2.46 y, from carry-over and the ESS.
- Carry-over: 150 × 3 = 448.5 → 1.2288 y. The plan printed 450 = 1.2329 y.
- Waiting time: 0.997^299 = 0.40724 gives (1 − q)/(0.003q) = 485.181 exactly. The plan's ≈ 486 came from q rounded to
  0.407 (485.667).

**Gate OCs:**

| Gate | Rule | P(pass) at true rate |
|---|---|---|
| G-SG-01 (gym arm) | ≥ 18/20 | 0.9245 at 0.95; 0.2061 at 0.80 |
| G-SG-02 | ≥ 26/32 | 0.9642 at 0.90; 0.8053 at 0.85; 0.5355 at 0.80; 0.1131 at 0.70; 0.0091 at 0.60 |
| G-SG-03 | ≥ 26/40 | size 0.0403 at 0.5; 0.3174 at 0.6; 0.9456 at 0.75 |
| G-SG-04 | ≥ 57/60 | 0.9678 at 0.98; 0.8943 at 0.97; 0.6473 at 0.95; 0.1374 at 0.90 (0/60 bound 0.0487) |
| G-WAR-04 | 300 salts, ≤ 21 misses | 0.9514 at c = 0.95; 0.5577 at 0.93; 0.0458 at 0.90 |
| G-M1-HINDCAST-W1 | ≥ 4/5 | 0.9774 at 0.95; 0.9185 at 0.90; 0.7373 at 0.80; 0.1875 at 0.50; kill P = 0.0815 at 0.90 |
| G-M2PUB-HINDCAST | ≥ 14/18 | 0.9985 at 0.95; 0.9718 at 0.90; 0.7164 at 0.80; 0.0154 at 0.50 |

**CRPS identity (C03).** 2 × the mean pinball loss on a midpoint grid of the standard normal converges to the analytic
CRPS: 0.23369 at y = 0 and 0.99442 at y = 1.5 for m = 9,999. At m = 9 the grid gives 0.23255.

## 3. Cross-part follow-ups (the lead applies these at close)

Anchors are quoted exactly from the current files.

**To EDR-F (`15_appendices.md`, `13_partX.md`, `12_partIX.md`, `gen_partXI/`):**

| # | Target | Exact anchor | Replacement | Finding |
|---|---|---|---|---|
| F1 | 15 App. F.7, FX-EDR-04 bullet | "each repeated across its half of the block, give lag-1 correlation 0" | "with odd decisions inheriting A and even decisions inheriting B, give lag-1 correlation 0". A half-block construction has lag-1 correlation ≈ 297/298 within halves, so the current text is wrong | GA-02 |
| F2 | 15 App. F.7, earnable frontier | "A class is earnable at one site within horizon H iff f·H·(1 − ρ)/(1 + ρ) ≥ n_req." | "Planning only: one terminal block of n_T independent units under the declared `SamplingModel` takes n_T/f years (f units per year); a coarser unit only lengthens it." | GA-01, GA-02 |
| F3 | 15 App. F.7, same bullet | "turnaround per unit 1,346; ×3 at ρ = 0.5." | "turnaround per unit 1,346 (all at K_max = 1). At the default K_max = 3, n_T = 408: 0.37 / 1.12 / 7.85 / 34.0 / 1,836 years (§45.2). The former "×3 at ρ = 0.5" is withdrawn (§45.2)." | GA-01, GA-02 |
| F4 | 15 App. F.7, after the FX-EDR-03 bullet | "Stopping at the first clean block\n  therefore certifies a rate the bound says is excluded." | Append a bullet: "**Attempt budget and confidence sequence (DERIVATION; §45.10).** n_T = ⌈ln(α/K_max)/ln(1 − p_max)⌉: 59/80/90/104 at 5% and 299/408/459/528 at 1% for K_max = 1/3/5/10. P(ever falsely qualify) at K_max = 3 is 0.0489 (408, 1%). The CS U_n = (λS_n + ln(1/α))/(n(1 − e^{−λ})) ≤ p_max at λ = ln 2 needs 120 (5%) or 600 (1%) clean units plus 27.7 or 138.6 per failure; exact OC at 1% over 3,650 units: 0.904 at 0.5%, 0.044 at 1%." | GA-01 |
| F5 | 15 App. F.7, calibration bullet | "fixed-sample alternative is n ≈ 300 resolved forecasts for ≥ 0.9 pass probability under NL-8." | Append: "That is the chance of accepting a calibrated forecaster, not positive evidence (FE-36; EDR GA-03). A `CalibrationQualification` of 80% coverage within ±5 points (90% CP, TOST) needs 750 per stratum for P = 0.915; 300 give 0.385 (§45.10)." | GA-03 |
| F6 | 15 (Appendix C row 15) | "Six separate steps; n_eff ≥ 59/299; OC curve over 200–300 salts" | "Six separate steps; step 1 a terminal block (80/408 at K_max = 3; 59/299 only at K_max = 1) or a confidence sequence (FE-36); terminal panel of 300 live salts, ≤ 21 misses" | GA-01, GA-02 |
| F7 | gen_partXI BD-234 | "(1) a pre-registered terminal block of n_req (59 SEV1 / 299 SEV2) under the declared `SamplingModel`," and "(2) upper 80% CI of regret ≤ δ_class; (3) calibration;" | "(1) a pre-registered terminal block of n_T (80 SEV1 / 408 SEV2 at K_max = 3; 59 / 299 only at K_max = 1) under the declared `SamplingModel`," and "(2) the one-sided upper bound of paired regret ≤ δ_class (§45.2 step 2); (3) a positive `CalibrationQualification` (§45.10);". Step 1 already carries the FE-36 design; only the sizes, step 2 and step 3 remain | GA-01, GA-03 |
| F8 | gen_partXI BD-234 | "59 and 299 equal ⌈ln 0.05 / ln(1 − p)⌉ at p = 5% and 1% (derived check)" | "80 and 408 equal ⌈ln(0.05/3) / ln(1 − p)⌉ at p = 5% and 1%; 59 and 299 are the K_max = 1 values (derived check)" | GA-01 |
| F9 | 13 §66 G-WAR-05 | "Honest control: one prospective terminal block under the declared `SamplingModel`." | Append: "Step 3 needs a positive `CalibrationQualification` (§45.10): a never-alarming monitor without one refuses (`calibration_not_positively_qualified`)." | GA-03 |
| F10 | 13 §66 G-WAR-06 | "Replay carry-over of a grant across versions validated (BET-WAR-03)" | "Version carry-over validated (BET-WAR-03): an assurance model under which `CarryOver` evidence predicts a new version's failure rate on fresh live terminal blocks, with the §45.10 OC. Planted: a version whose behaviour changed on a declared stratum must not inherit. Honest control: a declared non-behavioural change inherits (§45.9; EDR GA-13)" | GA-13 |
| F11 | 13 §66 G-M1-HINDCAST-W1 | "one negative control" | "a mechanical-scaling control (seeded isolated-unit shock, provable bound) and a historical control (unaffected regions, products or windows, broad signed band frozen before scoring); HC-01 is a startup/safety hindcast, not a zero control (§52.3; EDR CD-21). OC: P(pass) 0.919 at a 0.90 in-band rate, 0.188 at 0.50" | CD-21, GA-14 |
| F12 | 13 §66 G-M2PUB-HINDCAST | "HCW2: ≥ 14/18 in band" | "HCW2: ≥ 14/18 in band; OC P(pass) 0.972 at 0.90, 0.716 at 0.80, 0.015 at 0.50 (§52.3)" | GA-14 |
| F13 | 13 §66 G-VV-RGV-02 | "One negative control is moved into HCW1 (DR-X1-4) \| a giant PADD 3 spike on single-unit HC-01" | "Mechanical and historical controls in HCW1 (DR-X1-4; EDR CD-21, §52.3) \| an exaggerated PADD response to the seeded isolated-unit shock" | CD-21 |
| F14 | 13 §66 G-DATA-GUARD-01 | "plus a 10-case corroboration arm (§52.5))" | "plus a 10-case corroboration arm and the EDR CD-19 lineage, span, coverage and adjacency fixtures, and the EDR CD-18 cross-component, stock-flow, overlapping-window, already-public and integer-count fixtures (§52.5))" | CD-18, CD-19 |
| F15 | 13 §66 G-DATA-RIGHTS-01 | "PP consumer-tag consistency with §52.6 (h)" | "PP consumer-tag consistency with §52.6 (h); affirmative `UseGrant` per action with Petrinex, read-only, cross-tenant and `tu` planted defects and their honest controls (i) (§49.8; EDR CD-03)" | CD-03 |
| F16 | 13 §66 G-M0-INTEGRITY | "while the archived `Observ" (FX-EDR-17 arm; row continues) | At the end of the predicate, add: "plus the holiday-shift, embargo, corrected-file and unchanged-republication fixtures (§49.6; EDR CD-02)" | CD-02 |
| F17 | 13 §66 G-M1-REVEALED-SLATE | "while the stock-change model is the honest control and passes" | Append: ". CD-13 arm (§52.2): the CI is an owner × corridor, region and event block bootstrap; a pass is scoped `PredictiveInformation`, never causal `P*` validation. Planted: a high-`P*` grade with a higher delivered cost predicted to gain share; a common shock that a site bootstrap counts as many experiments. Honest control: the headroom, OFAC, intermediates, domestic and `t_cut` controls still pass" | CD-13 |
| F18 | 12 §57.4 | "pub struct SimDurationNs(pub i64);                                     // a span of sim time in ns: the one duration type" | Change the comment to "// an epoch-free span in ns: the one duration type on either axis; only instants carry an axis". It is already used for UTC spans in §52.5 and §2 `Staleness` | GA-17 item 2 |
| F19 | 12 §60.9, 206 row | "§45.2 (FE-36):" | "§45.2, canonical §45.10 (FE-36):" | GA-01 |
| F20 | 12 §63.3 | "signature, verified offline before load. A mismatch is INC0." | Append: "The loader also requires an `Activated` `DeploymentRecord` with a current epoch and target binding (§44.11; `policy_not_deployed`, `epoch_stale`); the revocation manifest carries `Revoked` and `Superseded` deployment states (EDR GA-06)." | GA-06 |
| F21 | 12 §63.7 | "### 63.7 Rights are sets, not a lattice (FE-09, FE-23)" (end of subsection) | Add a sentence: "Audit visibility is a right: the full `AuditReceipt` is readable only with inspection scope; callers get the `CallerProjection` (§44.11; EDR GA-21)." | GA-21 |
| F22 | gen_partXI §70.16 OPEN-DEL-01 | — | **Already applied** (verified: the generated row now states two independent RFC 3161 receipts as canonical and `SingleTsaPlusGit` as the uncounted fallback). No action | CD-22 item 6 |
| F23 | §66 / App. F fixture index | — | Register INV-WAR-16..20 (§44.10) and INV-DATA-13, -14 (§49.9) wherever invariant ids are indexed. Attach FX-EDR-03/04 to G-WAR-05 (done), FX-EDR-08 to G-M5-AUTH or the §44.11 reserve test, FX-EDR-16 to the §66 OC rule, FX-EDR-17 to G-M0-INTEGRITY (done), FX-EDR-19 to G-WAR-04 (done), FX-EDR-05 to G-M1-REVEALED-SLATE (done) | EDR-4 |
| F24 | beads | — | Track first deliverables: A01 → G-XT-01 (M3, `forl-compile`); A10 → G-XT-10 (M2-PILOT, `forl-policy` + `forl-warrant`). The fixture corpus bead covers FX-EDR-03/04/05/08/13/16/17/19 | EDR-5, EDR-8 |

**To EDR-A (`01_part0_partI.md`, `02_partII.md`):**

| # | Target | Exact anchor | Replacement | Finding |
|---|---|---|---|---|
| A1 | 02 §2 table, "Promotion calibration" row | "(n ≈ 300 resolved fixed-slot forecasts is the planning size)" | "(the planning size follows from the declared margin: for 80% coverage within ±5 points, 750 per stratum pass a calibrated forecaster with P = 0.915 and 300 only 0.385; §45.10)" | GA-03 |
| A2 | 02 §10.6 | "(n ≈ 300 is the planning\nfigure, because at n = 30" | "(the powered number follows from the declared margin, §45.10: 750 per stratum for 80% coverage within ±5 points; at n = 30" | GA-03 |
| A3 | 01 FE-15 summary | "(59 for SEV1, 299 for SEV2 when the units are independent;" | "(59 for SEV1, 299 for SEV2 for a single attempt with independent units, 80 and 408 at the default three-attempt budget, §45.10;" | GA-01 |

**To EDR-B (`03_partIII_a.md`, `05_partIII_c.md`, `06_partIII_d.md`):**

| # | Target | Exact anchor | Replacement | Finding |
|---|---|---|---|---|
| B1 | 05 §23.9 | — | **Already applied** in 05 §23.9 (verified: "n_T = 80 for SEV1 or 408 for SEV2 at K_max = 3"). No action | GA-01, GA-02, GA-03 |
| B2 | 05 §22 authority | — | **Already applied** in 05 §22 (verified: "for a single" attempt wording). No action | GA-01 |
| B3 | 03 §15.9 table, Statistic row | — | **Already applied** in 03 §15.9 Statistic row (verified). No action | CD-13 |
| B4 | 06 §27.7 (`GapCause` home) | — | **Already applied** in 06 §27.7 (verified: "Each GapCause is a player only with a declared InterventionModel (home §42.6"). No action | GA-09 |

**To EDR-C (`07_partIV.md`):**

| # | Target | Anchor | Replacement | Finding |
|---|---|---|---|---|
| C1 | §28 rights rows | — | **Already applied** (verified: 07 states that fitting needs an affirmative `UseGrant` with `Fit`, home §49.3). No action | CD-03 |

**To EDR-D (`08_partV.md`).** No follow-up. §35.5 and §37.7 already cite §44.11 and the `TailRiskContract`, and
§38's FX-EDR-04 wording is correct.

**Count:** 32 follow-ups written: 24 to EDR-F, 3 to EDR-A, 4 to EDR-B and 1 to EDR-C. Six of them were found already applied when the anchors were re-verified at close: F22, B1–B4 and C1. That leaves **26 open follow-ups** (23 to EDR-F, 3 to EDR-A). Every open anchor was verified with python3 to occur exactly once in its target file at close; F7 was re-anchored after a concurrent regeneration.

## 4. Lead questions

1. **Step-2 regret level (GA-03).** I read "upper 80% CI" as the upper end of a two-sided 80% interval (a one-sided 90%
   bound, α₂ = 0.10). That is the stricter reading, applied pending your ruling. Should it instead be one-sided 80%,
   or the flagship α? The six steps are written as an intersection–union test, with each endpoint at its own level and
   no joint assurance number. Please confirm that this is the authorization claim you want.
2. **K_max default (GA-01).** The default design (T) uses K_max = 3, which gives n_T = 80 and 408. K_max = 1 keeps
   59/299 but gives no retry; K_max = 5 gives 90/459. Design (S), the CS at λ = ln 2, is the alternative. Is 3 the
   right default?
3. **The FE-37 quarantine impact on M0 (CD-03).**
   - All 72 `tu` rows are now quarantine capture only (`Fetch`, `Retain`) until a `UseGrant` is recorded. Rows whose
     captured terms grant nothing affirmative are treated the same way.
   - Five P0 rows are affected: `SRC:ST-01`, `-02`, `-11`, `-25` and the Tier-A Layer A assay row `SRC:ASY-12` (SPR
     assays, `A/RA {tu}`).
   - So OPEN-DATA-02 and an ASY-12 terms check are now on the M0 path for any analysis of those rows. Is that
     intended, or should a narrow interim `Analyze` grant be allowed for federal public-domain publishers pending
     terms capture?
4. **θ_lube and θ_asphalt (CD-14).** The dominant-purpose thresholds are TARGET [U] in
   `registries/archetype_thresholds.toml`. Who sets them, and from what evidence?
5. **Calibration planning size (GA-03).** EDR-A's §2 and §10.6 still say n ≈ 300. For a ±5-point margin that gives
   P = 0.385, so 750 per stratum are needed for 0.915. Please choose the default margin; follow-ups A1 and A2 assume
   ±5 points.
6. **The `SimDurationNs` comment (GA-17 item 2).** UTC records already use it for spans. Should §57.4 declare it
   axis-neutral (follow-up F18), or should a separate UTC duration type be minted?
7. **G-XT numbering.** I numbered by track (A01 → G-XT-01, A10 → G-XT-10). EDR-F's §66.10 matches. Please confirm
   only that this mapping is canonical.

## 5. Check outputs

- `python3 assemble.py --check-only`:

  ```
  sections found 72; missing []; duplicates []; out-of-order []
  appendices ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L']; missing []
  parts ['# PART 0', … '# PART XI']
  09_partVI.md: 1 notes block(s); 10_partVII_appI.md: 1 notes block(s)
  ```

- **Bare "DR-" check.** For both files, the counts of every `DR-…` token are identical to the `.pre_DR` backups, so no
  new bare DR- citation was added. "R4 §" occurs 0 times before and after. No "EDR <id>" citation is split across a
  line.
- **Read-only checks, run for information only (they belong to EDR-F):**
  - `check_gates.py` exits 0. `missing_producer` lists 12 G-XT gates, all EDR-F's pending beads. The kill checks are
    all 0. `warning_gate_row_without_liveness` is 64, against a baseline of 75.
  - `check_beads.py` exits 0, with 0 cycles and 0 later-phase dependencies.
- **Line counts.** `09_partVI.md` went from 1,754 to 2,452 lines and `10_partVII_appI.md` from 2,273 to 2,705. No
  feature or depth was dropped. The superseded propositions (restart rule, ρ = 0.5 tripling, n ≈ 300 qualification,
  "listed in refusals", `m ≤ x`, the zero-effect HC-01 control, CRPS-by-pinball) are replaced with their withdrawal
  stated in the text.

## 6. Agreement lists

**Wholeheartedly agree:**

- **GA-01, GA-02.** The restart rule and the lag-1 ESS were real mathematical defects. FX-EDR-03 and FX-EDR-04 are
  decisive.
- **GA-03.** Acceptance is not equivalence evidence.
- **GA-04, GA-05, GA-06.** The probe sink, the linearization point and the deployment lifecycle close real authority
  gaps.
- **GA-09.** Timestamps cannot identify dollar shares.
- **GA-13.** Observed outcomes and replay credit are different evidence.
- **GA-15.** Obligations must not be ranked.
- **GA-17 item 2.** Time-axis typing.
- **GA-19.** Severity must cover the committed prefix.
- **GA-21.** Diagnostics must not breach walls.
- **DL-05.** Defense in depth must not fail the mutation gate.
- **CD-01.** Imports are receipts.
- **CD-03.** A label restricts and a grant permits.
- **CD-13.** Predictive information and causal validation must be kept apart.
- **CD-14.** Capability-first taxonomy; absence is not retirement.
- **CD-18.** Name the threat model.
- **CD-19.** Count independent acquisitions, not feeds.
- **CD-21.** A single-unit disaster is not a zero control.
- **C03.** The factor 2 and the tails matter, verified numerically.
- **A01, A10.** Benefits are HYPOTHESIS until G-XT-01 and G-XT-10 pass.
- **Mirrors.** The FE-34 objective, GA-14 OCs, GA-18, CD-22 item 6 and C01.

**Somewhat agree:**

- **CD-02.** Already present at §49.6 (R5-cod_1-01 payload availability and FirstFetch fail-closed), so I clarified it.
  The finding read the R4 snapshot. Round 5 had already archived release bytes and refused revised bytes under an earlier
  label. What was missing was the type split (`ObservedPayload` / `ReconstructedLatest`), the availability interval and
  the selection mode, and those are now added.
- **CD-03, applied in full, with a reservation on its stated impact.** The rule is right, but the review understates
  the M0 consequence: five P0 rows, including the Tier-A SPR assay row ASY-12, become quarantine-only (lead question 3).
- **CD-14, applied, with the thresholds left open.** The review proposes dominant-purpose thresholds but gives no
  values. θ_lube and θ_asphalt are TARGET [U] rather than invented (lead question 4).

**Disagree:** none. Every finding was applied. Where a finding left a free parameter, it is marked TARGET or [U] and
raised as a lead question rather than given a value I could not support. Examples are K_max, θ, the step-2 level and
the calibration margin.

**Layering (EDR-5):**

- **A01 (`forl-compile`, E).** It imports K crates plus `forl-calib` (E), which is allowed for an E-layer crate.
- **A10 (`forl-policy` + `forl-warrant`, K).** It reads the `forl-calib` residual as data.

Neither track needs a layering fix.
