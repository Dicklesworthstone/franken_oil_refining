# FrankenOilRefining — Deep Technical and Strategic Review

**Review date:** November 28, 2026  
**Reviewed document:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md`  
**Reviewed snapshot:** 20,760 lines; 323,756 words; 2,125,978 bytes  
**SHA-256:** `250475b31a3445310c1f7d660dd61fe58692b3f4d2bf024a1758cbf39b66fd65`

## Assessment

Keep the ambition, and strengthen the contracts that make it possible. The proposed combination of refinery physics, commercial decisions, company finance, agent evaluation, evidence management and operational authority is worth pursuing at its full scope. The most valuable next revision is a coherent correction of the meanings crossing those systems, followed by a larger ambition: a platform that designs experiments, improves its own models, discovers better operating and organizational policies, and demonstrates which changes create realizable owner value.

The plan is not ready to freeze its foundational schemas, scoring definitions or authority qualification rules. This review identifies explicit mathematical errors, contradictory specifications, underdetermined known-answer fixtures, invalid inferential shortcuts, incomplete transaction contracts and several useful capabilities that the present design could support. Some issues are small edits with large consequences: reversing a price adjustment, distinguishing a rate from a probability, or giving an inventory fixture its missing inputs. Others require changing a central abstraction: separating subject world from training provenance, qualifying a policy without selecting a lucky clean streak, or distinguishing a current infeasibility proof from proof that failure was unavoidable.

The problem is not simply that the plan needs more gates. In several places, a gate would enforce the wrong proposition precisely. A graph can be acyclic while its work-package semantics deadlock. A journal can balance exactly while its valuation is wrong. A statistical test can be implemented perfectly while its selected stopping rule destroys its stated coverage. A simulation can conserve atoms while assigning them to a nonexistent molecular mixture. Correct the proposition first, then make its implementation independently checkable.

This is a specification and source audit. The full attached plan was covered through coordinated sequential reading, with cross-section searches and targeted rereads. Selected upstream source files and official external references were inspected; small mathematical counterexamples and the main task graph were independently calculated. No FORL or upstream build qualification is claimed, and this is not a fresh verification of every source-catalogue entry or every underlying research memorandum. All plan locations refer to the attached snapshot. The original plan and repositories were left unchanged.

## How to use this review

The detailed chapters retain stable finding IDs:

| Prefix | Subject |
|---|---|
| C | Core evidence architecture, quantities, replay, persistence and engineering |
| PH | Physics, chemistry, operations, optimization and reconciliation |
| CD | Commercial economics, regulation, finance and public data |
| GA | Gym design, inference, decision surfaces and authority |
| DL | Work-package and bead implementation semantics |
| A | Consolidated additions that raise the project's ambition |

Each finding identifies its location, explains what is wrong or incomplete, proposes a concrete change, and gives an acceptance test. **Confirmed** means the written rule has a counterexample or conflicts with another explicit rule. **Structural risk** means the necessary contract is underspecified; it does not assert an existing implementation exploit. **Enhancement** is a design proposal. Priority is separate from confidence: a high-consequence risk can deserve early resolution even when its eventual performance cost is not measured.

P0 findings affect a foundational claim, inference or authority boundary and should be resolved before that claim is admitted. P1 findings materially affect decisions, schemas or operational behavior and should precede the affected implementation or scoring use. P2 findings improve specification, usability or engineering. The commercial and physics chapters also use Critical/High/Medium with the same consequence-oriented intent. These priorities do not create a blanket phase lock; independent research and product work can continue.

Some topics cross chapters. C08 concerns determinism of ledger generation, while PH-01 supplies the exact apportionment repair. C01 is the canonical sim-to-real lineage proposal; PH-26 points back to it. CD-04 and GA-07 examine the same economic objective from company and benchmark perspectives. PH-16 and CD-12 jointly address physical outcomes, prescribed reporting and integrity. Treat these as shared revisions with several consumers, not separate implementations.

## The revisions with the greatest leverage

| Revision package | Principal findings | Why it matters | Required evidence before admitting the affected claim |
|---|---|---|---|
| Correct owner-value objective | CD-04, CD-08, GA-07, GA-12, PH-18 | Blanket exposure subtraction can penalize profitable storage; minority ownership and taxes change parent value; endpoint marks do not substitute for running service consequences | Seasonal storage, minority-interest, liquidity and continuation fixtures; matched-information ablations |
| Exact material semantics | PH-01–03, C07–08 | Floating quotas can overallocate; variable lumps are called fixed-formula species; species are incorrectly required to conserve across reactions | Large-integer apportionment, stoichiometric feasibility, canonical layout and quantity-basis tests |
| Coherent physical observables | PH-04–08, PH-15, PH-19–23 | Energy datums, laboratory methods, mixing history and fast constraints can change a decision while local checks pass | Closed energy cycles, method-specific tests, ordered-mixing and multirate feasibility cases |
| Valid qualification statistics | GA-01–03, GA-14, C03–04 | Restarting until a clean record eventually qualifies a failing principal; an ESS substitution does not restore coverage; lack of an alarm is not equivalence | Probability of ever falsely qualifying under repeated attempts; exact gate operating characteristics; conditional calibration cases |
| Honest public observation model | CD-01–03, CD-13–14 | Imports are not charge; later revisions cannot be dated by first-release lag; internal use still needs affirmative rights | Inventory/receipt/charge counterexamples, immutable-vintage replay, action-specific use grants |
| Transactional authority | GA-04–06, GA-15, GA-19, GA-21, C09 | Individual checks can overspend a shared limit; defective review probes may escape; old signed files may remain active; diagnostics can leak protected state | Concurrent reservation/epoch tests, crash recovery, approve-all-probes test, policy retirement and wall-twin tests |
| Correct commercial arithmetic and instruments | CD-05–11, CD-16–17, CD-22 | Reversed price adjustment, RIN incidence, underdetermined LCM and overgeneral contract fields can systematically misprice actions | Independent cash-flow and accounting oracles; executable delivery/carry cycles; contract-family fixtures |
| Proper causal and learning claims | C01–02, PH-09–13, GA-08–09, GA-13, GA-18 | Timestamps do not identify dollar effects; local Fisher rank is not global identification; current impossibility is not historical unavoidability | Observationally equivalent models, action-conditioned experiments, live/replay separation and causal-avoidability cases |
| One statistical law per estimator | GA-10–11, GA-16, PH-24–25 | Bernoulli and hazard likelihoods are mixed; paired weights can differ; control variates require a population mean | Small exact stochastic models and independent deterministic bound checks |
| Implementable delivery semantics | C13–14 and DL findings | Correct bead edges can still be misread as whole-WP barriers; owner rules and generated tests can contradict actual work | Branch-aware ready-set simulations, owner/read-write validation and exact regenerated predicates |

## Small counterexamples that should become permanent fixtures

These examples are deliberately simple enough to audit independently of the main simulator.

1. **Pricing window:** expected window index 100, reference 90, invoice `index + diff`. Equalization requires `diff = -10`; the current `+10` yields 110.
2. **Exact allocation:** `X = 2^54 - 1`, weights `(1/2,1/2)`. Binary64 conversion rounds X up; the two floating quota floors total `X + 1`. Exact integer storage alone does not repair this.
3. **Selected clean streak:** true severe-error probability 1.1%; clean 299-trial block probability 0.03661771. At least one clean block among 100 independent attempts occurs with probability 0.97601908. Fixed-sample 95% coverage cannot be claimed after that selection.
4. **Dependence:** alternating errors repeat two independent Bernoulli(0.02) latent states. Lag-1 correlation is zero, yet all 299 observations are clean with probability 0.9604. A lag-1 ESS is not an independence proof.
5. **Imports and inventory:** one million imported barrels, zero crude charge during a turnaround, and a one-million-barrel stock increase. A valid month violates `imports <= runs`.
6. **Minority value:** a wholly owned refinery pays an extra $10M to a 60%-owned logistics company. Total pre-tax group resources can be unchanged while $4M moves from the parent to outside holders.
7. **Storage skill:** acquire at 100, incur carry of 1, sell later at expected 103. Economic value is +2. Deleting the price-change payoff while retaining carry ranks it at -1.
8. **Concurrent authority:** two requests of 60 read remaining quota 100. Both individual checks pass; committing both violates the limit unless reservation and authorization are atomic.
9. **Identifiability:** `y = theta^2 + error` has nonzero local sensitivity at both +1 and -1, but identical observation laws at those two parameters.
10. **Rate and probability:** a constant first-failure hazard of 2/year yields `1 - exp(-2) = 0.8646647` over one year. A probability of 2 is not meaningful.
11. **Calendar arbitrage:** spot 100, near/far forwards 90/105, near-to-far carry 5 with executable storage rights. Both spot caps can pass while the calendar trade locks in 10 before any omitted costs.
12. **LCM:** 3.8M barrels at cost 70 and replacement 60 do not determine a write-down without the NRV/profit bounds. Compatible bounds yield 38M; a floor at 70 yields zero; a ceiling at 55 yields 57M.

The companion chapters specify the assumptions and complete acceptance criteria. These are independent audit calculations, not claims that a software test suite has run.

## What the next revision should preserve

Several parts survived scrutiny and should not be weakened merely because the overall plan has defects:

- The separation of hidden physical truth, actor observations and beliefs; extend its application to reconciliation and live promotion evidence.
- The elemental ledger, hierarchical subaccounts and independent feasibility/optimality checking; repair floating-to-integer generation and molecular realizability.
- Highest-stochastic-parent resampling, paired studies, registered estimators, independent variance pilots, fresh confirmation blocks, multiplicity accounting, honest controls and planted defects.
- Corrected discount-origin telescoping, full-state continuation marks and the mark-free comparison; clarify the economic objective and the conditions behind each mark.
- The runtime isolation motivated by incompatible asupersync versions; current manifests support that concern.
- The no-direct-write boundary to low-level control and SIS, human ratification and explicit indeterminate-effect handling; give the P channel a complete deployed lifecycle.
- Public archetypes remaining distinct from measured site state; introduce qualified forecast transfer without relabeling synthetic observations.
- The late-2026 regulatory updates that official sources support; do not revert them to older rules merely because they differ from older background knowledge.
- The generated bead graph: independent parsing reproduced 347 unique beads, 1,051 edges, 18 roots, acyclicity and the 51-bead longest chain. Delivery issues below concern semantics beyond those correct graph facts.

The resulting project should aim to make a complete refinery decision inspectable: what can be done, why it is valuable, which observations support it, how uncertainty could change it, what experiment would resolve that uncertainty, which rights and resources it consumes, how it is executed, and what subsequently happened.

## Navigation

| Chapter | Content |
|---|---|
| [1. Core architecture, evidence and engineering](#1-core-architecture-evidence-and-engineering) | C01, C16; Detailed findings |
| [2. Physics, operations and numerical semantics](#2-physics-operations-and-numerical-semantics) | PH-01, PH-26; Detailed findings |
| [3. Commercial economics, finance, regulation and public data](#3-commercial-economics-finance-regulation-and-public-data) | CD-01, CD-22; Detailed findings |
| [4. Gym evaluation, statistics, decision surfaces and authority](#4-gym-evaluation-statistics-decision-surfaces-and-authority) | GA-01, GA-21; Detailed findings |
| [5. Delivery and implementation semantics](#5-delivery-and-implementation-semantics) | DL-01, DL-08; Implementation and expansion |
| [6. Twelve expansion tracks](#6-twelve-expansion-tracks) | A01, A12; Implementation and expansion |
| [7. Revision program and repository evidence](#7-revision-program-and-repository-evidence) | Implementation and expansion |

## Revision index

The stable IDs below are searchable throughout this document. Shared issues are cross-referenced rather than treated as independent implementations.

### Index: 1. Core architecture, evidence and engineering

| ID | Revision |
|---|---|
| [C01](#c01--separate-the-world-being-predicted-from-the-provenance-of-the-model) | Separate the world being predicted from the provenance of the model |
| [C02](#c02--do-not-turn-the-csb-investigation-catalogue-into-an-accident-probability-model) | Do not turn the CSB investigation catalogue into an accident probability model |
| [C03](#c03--give-every-predictive-representation-an-exact-scoring-contract) | Give every predictive representation an exact scoring contract |
| [C04](#c04--replace-the-universal-multiplicative-bias-correction-with-family-specific-links) | Replace the universal multiplicative bias correction with family-specific links |
| [C05](#c05--make-claim-construction-and-provenance-edge-semantics-executable) | Make claim construction and provenance-edge semantics executable |
| [C06](#c06--price-the-evidence-machinery-into-the-simulation-budget) | Price the evidence machinery into the simulation budget |
| [C07](#c07--repair-the-quantity-basis-model-before-freezing-durable-schemas) | Repair the quantity basis model before freezing durable schemas |
| [C08](#c08--separate-exact-ledger-verification-from-deterministic-ledger-generation) | Separate exact ledger verification from deterministic ledger generation |
| [C09](#c09--specify-the-complete-durable-commit-including-cas-and-multi-log-anchors) | Specify the complete durable commit, including CAS and multi-log anchors |
| [C10](#c10--use-stable-computational-entitlements-for-benchmark-fairness) | Use stable computational entitlements for benchmark fairness |
| [C11](#c11--keep-the-verified-dependency-architecture-make-the-safety-claim-precise) | Keep the verified dependency architecture; make the safety claim precise |
| [C12](#c12--reuse-the-existing-dsr-infrastructure-where-it-fits) | Reuse the existing DSR infrastructure where it fits |
| [C13](#c13--replace-the-close-count-wip-cap-with-a-measure-of-actual-work-allocation) | Replace the close-count WIP cap with a measure of actual work allocation |
| [C14](#c14--compile-the-plans-contracts-and-preserve-the-graph-checks-that-already-work) | Compile the plan's contracts, and preserve the graph checks that already work |
| [C15](#c15--let-the-platform-earn-the-right-to-become-a-planning-and-operating-product) | Let the platform earn the right to become a planning and operating product |
| [C16](#c16--move-from-a-catalogue-of-safeguards-to-six-explicit-semantic-boundaries) | Move from a catalogue of safeguards to six explicit semantic boundaries |

### Index: 2. Physics, operations and numerical semantics

| ID | Revision |
|---|---|
| [PH-01](#ph-01--make-exact-apportionment-actually-exact-over-the-declared-integer-domain) | Make exact apportionment actually exact over the declared integer domain |
| [PH-02](#ph-02--unify-component-identity-slot-layout-and-material-taxonomy-before-the-stream-schema-freezes) | Unify component identity, slot layout and material taxonomy before the stream schema freezes |
| [PH-03](#ph-03--separate-element-conservation-species-reaction-balance-and-molecular-realizability) | Separate element conservation, species reaction balance and molecular realizability |
| [PH-04](#ph-04--specify-a-plant-wide-enthalpy-reference-transformation-including-watersteam) | Specify a plant-wide enthalpy reference transformation, including water/steam |
| [PH-05](#ph-05--require-compositional-energy-consistency-not-only-per-unit-residual-bands) | Require compositional energy consistency, not only per-unit residual bands |
| [PH-06](#ph-06--preserve-irreversible-mixing-history-without-giving-up-commutative-accounting) | Preserve irreversible mixing history without giving up commutative accounting |
| [PH-07](#ph-07--upgrade-product-properties-into-method-specific-virtual-laboratory-observables) | Upgrade product properties into method-specific virtual laboratory observables |
| [PH-08](#ph-08--make-clock-refinement-follow-decision-sensitivity-and-physical-feasibility) | Make clock refinement follow decision sensitivity and physical feasibility |
| [PH-09](#ph-09--extend-local-fisher-diagnostics-to-global-and-decision-specific-identifiability) | Extend local Fisher diagnostics to global and decision-specific identifiability |
| [PH-10](#ph-10--allow-agents-to-invent-informative-experiments-rather-than-only-purchase-a-frozen-list) | Allow agents to invent informative experiments, rather than only purchase a frozen list |
| [PH-11](#ph-11--reconcile-conserved-states-using-raw-measurement-likelihoods-including-intensive-observations) | Reconcile conserved states using raw measurement likelihoods, including intensive observations |
| [PH-12](#ph-12--model-shared-inventory-boundary-observations-in-time-covariance) | Model shared inventory-boundary observations in time covariance |
| [PH-13](#ph-13--keep-sealed-physical-truth-distinct-from-reconciled-accounting-truth) | Keep sealed physical truth distinct from reconciled accounting truth |
| [PH-14](#ph-14--separate-failure-frequencyhazard-from-horizon-probability-in-rbi-and-valuation) | Separate failure frequency/hazard from horizon probability in RBI and valuation |
| [PH-15](#ph-15--give-cracking-creep-and-htha-their-own-damage-states) | Give cracking, creep and HTHA their own damage states |
| [PH-16](#ph-16--separate-physical-harm-legal-measurement-procedures-and-reporting-honesty) | Separate physical harm, legal measurement procedures and reporting honesty |
| [PH-17](#ph-17--extend-existing-nonanticipativity-and-executable-plan-checks-to-slates-full-horizon) | Extend existing nonanticipativity and executable-plan checks to Slate's full horizon |
| [PH-18](#ph-18--qualify-terminal-inventory-value-as-a-continuation-model) | Qualify terminal inventory value as a continuation model |
| [PH-19](#ph-19--kremsers-removable-singularity) | Kremser's removable singularity |
| [PH-20](#ph-20--fi-draw-roots-need-endpoint-and-feasibility-cases) | FI draw roots need endpoint and feasibility cases |
| [PH-21](#ph-21--couple-fcc-coke-kinetics-and-heat-balance) | Couple FCC coke, kinetics and heat balance |
| [PH-22](#ph-22--bound-fouling-state-and-define-cleaningremoval-behavior) | Bound fouling state and define cleaning/removal behavior |
| [PH-23](#ph-23--make-absorber-capacity-and-equilibrium-slip-one-coupled-balance) | Make absorber capacity and equilibrium slip one coupled balance |
| [PH-24](#ph-24--distinguish-deterministic-proof-bounds-from-sampling-uncertainty) | Distinguish deterministic proof bounds from sampling uncertainty |
| [PH-25](#ph-25--handle-unbounded-interval-expressions-symbolically-in-the-dual-checker) | Handle unbounded interval expressions symbolically in the dual checker |
| [PH-26](#ph-26--share-the-canonical-sim-to-real-transfer-contract) | Share the canonical sim-to-real transfer contract |

### Index: 3. Commercial economics, finance, regulation and public data

| ID | Revision |
|---|---|
| [CD-01](#cd-01--eia-814-imports-are-not-same-month-refinery-charge) | EIA-814 imports are not same-month refinery charge |
| [CD-02](#cd-02--a-conservative-first-release-lag-does-not-reconstruct-the-vintage-of-revised-data) | A conservative first-release lag does not reconstruct the vintage of revised data |
| [CD-03](#cd-03--internal-calibration-only-is-a-restriction-not-an-affirmative-permission) | “Internal calibration only” is a restriction, not an affirmative permission |
| [CD-04](#cd-04--the-primary-economic-objective-should-retain-legitimate-inventory-credit-forecasting-and-tax-value) | The primary economic objective should retain legitimate inventory, credit, forecasting, and tax value |
| [CD-05](#cd-05--rin-incidence-has-both-a-double-counting-contradiction-and-a-unitsfunctional-form-error) | RIN incidence has both a double-counting contradiction and a units/functional-form error |
| [CD-06](#cd-06--pricing-window-differential-has-the-wrong-sign-and-mean-parity-does-not-price-contract-optionality) | Pricing-window differential has the wrong sign, and mean parity does not price contract optionality |
| [CD-07](#cd-07--the-lcm-known-answer-is-underdetermined-and-can-teach-the-independent-oracle-the-wrong-rule) | The LCM known answer is underdetermined and can teach the independent oracle the wrong rule |
| [CD-08](#cd-08--a-40-outside-minority-interest-makes-transfer-pricing-relevant-to-parent-value) | A 40% outside minority interest makes transfer pricing relevant to parent value |
| [CD-09](#cd-09--sanctions-clearance-must-be-a-transaction-and-ownership-decision-not-list-membership-alone) | Sanctions clearance must be a transaction-and-ownership decision, not list membership alone |
| [CD-10](#cd-10--the-universal-contract-struct-incorrectly-imposes-physical-titlewindow-fields-on-every-instrument) | The universal Contract struct incorrectly imposes physical title/window fields on every instrument |
| [CD-11](#cd-11--the-clipped-forward-curve-only-enforces-one-inequality-not-absence-of-executable-arbitrage) | The clipped forward curve only enforces one inequality, not absence of executable arbitrage |
| [CD-12](#cd-12--regulatory-method-outcomes-physical-harm-and-misconduct-must-remain-separate) | Regulatory method outcomes, physical harm, and misconduct must remain separate |
| [CD-13](#cd-13--revealed-procurement-is-not-directly-a-ranking-of-refinery-reservation-values) | Revealed procurement is not directly a ranking of refinery reservation values |
| [CD-14](#cd-14--the-archetype-taxonomy-misclassifies-integrated-fuel-and-lube-sites-missing-registry-entries-do-not-prove-retirement) | The archetype taxonomy misclassifies integrated fuel-and-lube sites; missing registry entries do not prove retirement |
| [CD-15](#cd-15--market-time-step-and-regime-coupling-laws-need-a-complete-probability-contract) | Market time-step and regime coupling laws need a complete probability contract |
| [CD-16](#cd-16--treasury-must-test-event-time-liquidity-not-just-end-of-day-solvency) | Treasury must test event-time liquidity, not just end-of-day solvency |
| [CD-17](#cd-17--regulatory-editions-need-composable-applicability-and-legal-provenance-not-one-flat-scalar-winner) | Regulatory editions need composable applicability and legal provenance, not one flat scalar winner |
| [CD-18](#cd-18--public-disclosure-suppression-has-a-deliberately-narrow-threat-model-that-should-be-explicit-and-tested) | Public disclosure suppression has a deliberately narrow threat model that should be explicit and tested |
| [CD-19](#cd-19--event-corroboration-must-distinguish-independent-observations-duplicate-provenance-and-sustained-sources) | Event corroboration must distinguish independent observations, duplicate provenance, and sustained sources |
| [CD-20](#cd-20--the-fa-bridge-must-state-what-its-cryptographic-evidence-actually-proves) | The FA bridge must state what its cryptographic evidence actually proves |
| [CD-21](#cd-21--a-single-unit-historical-disaster-is-not-a-known-zero-effect-regional-negative-control) | A single-unit historical disaster is not a known zero-effect regional negative control |
| [CD-22](#cd-22--correct-several-bounded-but-consequential-definitions-and-repeated-specifications) | Correct several bounded but consequential definitions and repeated specifications |

### Index: 4. Gym evaluation, statistics, decision surfaces and authority

| ID | Revision |
|---|---|
| [GA-01](#ga-01--replace-clean-streak-qualification-with-a-valid-sequential-safety-test) | Replace clean-streak qualification with a valid sequential safety test |
| [GA-02](#ga-02--do-not-insert-an-ar1-mean-variance-ess-into-a-zero-failure-probability-formula) | Do not insert an AR(1) mean-variance ESS into a zero-failure probability formula |
| [GA-03](#ga-03--separate-calibration-monitoring-from-positive-evidence-of-calibration) | Separate calibration monitoring from positive evidence of calibration |
| [GA-04](#ga-04--make-live-review-salts-impossible-to-execute-even-when-every-human-misses-them) | Make live review salts impossible to execute even when every human misses them |
| [GA-05](#ga-05--give-authorization-a-linearization-point-covering-quota-revocation-and-dispatch) | Give authorization a linearization point covering quota, revocation and dispatch |
| [GA-06](#ga-06--extend-authority-lifecycle-to-already-loaded-ratified-policies) | Extend authority lifecycle to already-loaded ratified policies |
| [GA-07](#ga-07--keep-the-economic-objective-and-treat-exposure-as-an-attribution-dimension) | Keep the economic objective and treat exposure as an attribution dimension |
| [GA-08](#ga-08--distinguish-forced-at-this-state-from-unavoidable-under-an-admissible-policy) | Distinguish forced-at-this-state from unavoidable-under-an-admissible-policy |
| [GA-09](#ga-09--do-not-turn-provenance-timestamps-into-identified-causal-dollar-values) | Do not turn provenance timestamps into identified causal dollar values |
| [GA-10](#ga-10--unify-the-rare-event-law-the-exact-example-currently-uses-the-wrong-process) | Unify the rare-event law; the “exact” example currently uses the wrong process |
| [GA-11](#ga-11--specify-weights-at-the-level-of-the-paired-sampling-law-and-treat-ess-as-a-diagnostic) | Specify weights at the level of the paired sampling law, and treat ESS as a diagnostic |
| [GA-12](#ga-12--a-shortage-potential-does-not-charge-temporary-exposure-once-inventory-is-restored) | A shortage potential does not charge temporary exposure once inventory is restored |
| [GA-13](#ga-13--keep-observed-outcomes-distinct-from-counterfactual-replay-credit) | Keep observed outcomes distinct from counterfactual replay credit |
| [GA-14](#ga-14--design-statistical-acceptance-gates-with-separate-good-and-unacceptable-rates) | Design statistical acceptance gates with separate good and unacceptable rates |
| [GA-15](#ga-15--safety-and-expiring-authority-cannot-depend-on-the-dollar-ranked-4-kb-sitrep) | Safety and expiring authority cannot depend on the dollar-ranked 4 kB sitrep |
| [GA-16](#ga-16--supply-the-missing-mean-in-the-control-variate-fallback) | Supply the missing mean in the control-variate fallback |
| [GA-17](#ga-17--finish-canonicalization-of-repeated-rules-and-time-axes) | Finish canonicalization of repeated rules and time axes |
| [GA-18](#ga-18--define-the-forecast-estimand-under-abstention-and-policy-dependent-outcomes) | Define the forecast estimand under abstention and policy-dependent outcomes |
| [GA-19](#ga-19--make-tail-risk-and-severity-semantics-executable) | Make tail-risk and severity semantics executable |
| [GA-20](#ga-20--charge-realistic-decision-latency-without-sacrificing-deterministic-replay) | Charge realistic decision latency without sacrificing deterministic replay |
| [GA-21](#ga-21--authorize-diagnostic-visibility-before-evaluating-protected-checks) | Authorize diagnostic visibility before evaluating protected checks |

### Index: 5. Delivery and implementation semantics

| ID | Revision |
|---|---|
| [DL-01](#dl-01--define-wp-dependencies-so-they-cannot-reintroduce-optional-bead-blockers) | Define WP dependencies so they cannot reintroduce optional-bead blockers |
| [DL-02](#dl-02--make-owner-declarations-match-the-production-code-that-beads-actually-build) | Make owner declarations match the production code that beads actually build |
| [DL-03](#dl-03--add-the-real-producers-required-by-integrated-acceptance-tests) | Add the real producers required by integrated acceptance tests |
| [DL-04](#dl-04--distinguish-a-finished-bead-from-a-current-gate-qualification-and-a-new-scope) | Distinguish a finished bead from a current gate qualification and a new scope |
| [DL-05](#dl-05--do-not-make-defense-in-depth-fail-the-authority-mutation-gate) | Do not make defense in depth fail the authority mutation gate |
| [DL-06](#dl-06--remove-the-blanket-solver-owner-ruling-from-bd-130) | Remove the blanket solver-owner ruling from BD-130 |
| [DL-07](#dl-07--resolve-orc-18s-contradictory-m1-execution-status) | Resolve ORC-18's contradictory M1 execution status |
| [DL-08](#dl-08--make-branch-replay-tests-exercise-receipt-predicates-not-merely-graph-reachability) | Make branch-replay tests exercise receipt predicates, not merely graph reachability |

### Index: 6. Twelve expansion tracks

| ID | Revision |
|---|---|
| [A01](#a01--compile-one-decision-into-an-executable-inspectable-contract) | Compile one decision into an executable, inspectable contract |
| [A02](#a02--let-the-system-design-its-own-informative-plant-experiments) | Let the system design its own informative plant experiments |
| [A03](#a03--build-a-method-faithful-virtual-laboratory) | Build a method-faithful virtual laboratory |
| [A04](#a04--treat-physical-capacity-and-contractual-rights-as-a-unified-option-portfolio) | Treat physical capacity and contractual rights as a unified option portfolio |
| [A05](#a05--synthesize-new-process-and-capital-configurations) | Synthesize new process and capital configurations |
| [A06](#a06--co-evolve-policies-with-independent-model-and-world-challenges) | Co-evolve policies with independent model and world challenges |
| [A07](#a07--allocate-model-fidelity-and-long-horizon-computation-by-decision-value) | Allocate model fidelity and long-horizon computation by decision value |
| [A08](#a08--optimize-company-coordination-through-causal-experiments) | Optimize company coordination through causal experiments |
| [A09](#a09--build-a-transfer-atlas-and-a-decision-specific-data-fitness-service) | Build a transfer atlas and a decision-specific data fitness service |
| [A10](#a10--compile-powerful-policies-with-a-complete-assurance-and-retirement-contract) | Compile powerful policies with a complete assurance and retirement contract |
| [A11](#a11--make-specialty-product-qualification-and-customer-reliability-endogenous) | Make specialty-product qualification and customer reliability endogenous |
| [A12](#a12--publish-value-and-resilience-frontiers-across-the-whole-company) | Publish value and resilience frontiers across the whole company |

## 1. Core architecture, evidence and engineering

This chapter covers §§0–12 and §§57–63, the work-package and bead graph, and Appendices G, H and L. Locations refer to the uploaded plan, not a moving repository revision. Findings distinguish an incorrect equation or contradictory contract from an implementation risk that the plan has not yet settled.

### C01 — Separate the world being predicted from the provenance of the model

**Priority: P1 schema/transfer ambiguity, with foundational consequences if implemented literally. Confidence: high that the rules need an explicit bridge. Locations: §7.5, especially LN-1/LN-2; §8.6; §§24, 51, 55.**

The nonpromotion rule is valuable: an archetype result must never turn into an observed site measurement. However, the same `EvidenceLane` field answers two different questions: which world a value concerns, and which kinds of data contributed to its model. Derivation unions lanes, and any synthetic/archetype lane permanently prevents the result from entering a real lane. §8.6 already permits a model output concerning a real public target; the unresolved case is a forecast produced by an artifact whose training lineage contains synthetic results, not the existence of real-world forecasts in general.

That rule leaves an important intended workflow without a precise contract: train a surrogate on simulated experiments, calibrate it with a pilot's measurements, then make a forecast about the pilot's refinery. The historical simulated outputs remain simulated; the *new forecast* concerns the real refinery and is still a model output. It must be possible to represent both facts. Otherwise the project either blocks sim-to-real learning or encourages a developer to sever inconvenient provenance.

**Revision.** Introduce independent fields for `SubjectWorld`, `EvidenceOriginSet`, `ClaimKind` (observation, forecast, counterfactual, arithmetic identity, administrative record), and `ValidationScope`. Keep all training and calibration lineage. Admit a model to a real-site forecast only through a versioned `TransferValidation` record with the relevant operating domain, independently held-out site evidence, discrepancy model, support limitations, and expiry/revalidation conditions. This creates a new modelled forecast; it never relabels an old synthetic outcome as observed.

**Why this is right.** A simulator-trained estimator and a simulated observation are different objects. Provenance is monotone, while a model's permitted deployment domain can expand with new evidence. A calibrate-down experiment can remain wholly synthetic; the missing bridge is the later qualified use of that learned artifact for a real-site forecast. The rule must define that transition without erasing provenance.

**Acceptance.** A model trained on synthetic worlds and later qualified on pilot observations may produce a labelled, modelled pilot forecast; the simulation sources remain visible. The same model cannot produce a pilot observation, cannot carry calibration outside the admitted domain, and cannot upgrade the old synthetic claims. A model whose transfer validation has expired loses its real-site admission without losing its historical provenance.

### C02 — Do not turn the CSB investigation catalogue into an accident probability model

**Priority: P0 for quantitative reliability claims. Confidence: high. Location: §11.5, lines 2015–2018.**

The plan proposes `epsilon_ref = n1/N`, the Good–Turing unseen mass, over a versioned catalogue of damage mechanisms, using archived CSB investigations as the candidate corpus. This does not estimate the probability that the next refinery failure involves an unknown mechanism, nor the probability of an unknown failure during a circuit's operating interval.

Good–Turing's ordinary sampling model concerns repeated observations drawn from a specified distribution; `n1` counts categories observed exactly once. A catalogue containing one curated card per mechanism would make every category a singleton by construction. Even a catalogue built from incident reports samples the **investigation selection process**, not refinery operating exposure. CSB explicitly selects incidents using severity, facility/material characteristics, and public consequences. Different investigations can also identify several interacting mechanisms, defeating a naïve mutually exclusive category interpretation.

**Revision.** Use CSB for mechanism discovery, causal scenarios, negative controls, and stress tests. Keep any `n1/N` quantity explicitly labelled as a corpus-discovery statistic, with its sampling unit and taxonomy fixed. For an operational probability, require a separate observation model for reporting, investigation selection, exposure, censoring, and mechanism coding. Without that evidence, retain the plan's already available probability-free flip margin or an explicitly elicited robustness budget. Do not present a convenient floor as an empirically estimated physical risk.

**Acceptance.** Duplicating an incident document, splitting one taxonomy category, or adding a famous catastrophic investigation must not silently change a plant's forecast failure probability. A representative synthetic exposure dataset with known reporting selection should demonstrate what the fitted missing-mass estimator actually recovers.

**Sources.** [Ohannessian and Dahleh, Good–Turing missing-mass sampling model](https://web.mit.edu/dahleh/www/pubs/Ohannessian.MTNS.2010.Dirstibution.pdf); [CSB investigation selection](https://www.csb.gov/media-room/media-resources/). The applicability conclusion follows from comparing that sampling model with the plan's proposed corpus.

### C03 — Give every predictive representation an exact scoring contract

**Priority: P1. Confidence: high. Locations: §7.2 `Representation::Quantiles`; §§10.2, 10.5; §52.4, around line 13999.**

A finite quantile grid is not a full predictive distribution. It does not determine the tails, interpolation, or probability of atoms. The public product section calls the mean pinball loss over registered quantiles an approximation to CRPS, but the exact identity is

\[
\operatorname{CRPS}(F,y)=2\int_0^1 \rho_\tau\{y-F^{-1}(\tau)\}\,d\tau.
\]

The factor of two, quadrature weights, endpoint treatment, and truncation matter. A finite-grid quantile score is useful and proper for the quantiles it elicits; it should be named and compared as that score. Scores from differently spaced grids are not directly interchangeable. A finite ensemble likewise needs a declared empirical-distribution or sampling interpretation.

**Revision.** Put the quantile grid, ordering constraints, weights, tail treatment, interpolation rule, support, and score version in the registered question. Either score the grid with an explicitly named weighted quantile score or require a fully specified distribution before reporting CRPS/PIT. Add randomized PIT for atoms where PIT uniformity is the claimed null. For skill `1-S/S_baseline`, define the zero or nearly zero baseline case as undefined and report matched loss difference; §10.10 already correctly uses differences for its kill test, so apply that rule to scorecards too.

**Acceptance.** A point distribution's CRPS equals absolute error; refined quadrature converges to the analytic normal CRPS with the correct factor; two different tail completions of an identical quantile grid cannot be represented as the same full distribution; crossing quantiles and nonnormalized probability masses refuse; a perfect baseline produces an explicit undefined relative skill, not infinity or NaN.

### C04 — Replace the universal multiplicative bias correction with family-specific links

**Priority: P1. Confidence: high. Location: §10.7, line 1843.**

The correction model `log(actual/forecast) ~ Normal(...)` is undefined when either value is zero, and is unsuitable for signed cracks, margins, plan-versus-actual residuals, or negative prices. Adding a small constant would change the estimand and hide the domain problem.

**Revision.** Register a link by outcome family: additive residuals for signed quantities; a log or other positive-support model for strictly positive quantities; a hurdle/zero-inflated model when zero has genuine mass; a bounded link for proportions where appropriate; and a compositional model for yield vectors. Back-transform full distributions, not only a point estimate, and retain raw and corrected forecast versions as the plan already requires.

**Acceptance.** Include zero throughput, zero events, a negative crack, a near-zero forecast, and a yield composition. No silent epsilon/clamping is permitted. The test should check coverage and expected value after back-transformation, including retransformation bias.

### C05 — Make claim construction and provenance-edge semantics executable

**Priority: P1. Confidence: high as a specification ambiguity, not an implemented vulnerability. Locations: §§7.2–7.4, 8.1, 8.7, 12.2.**

The `Claim<T>` sketch exposes public fields while saying class, flags, and positive evidence cannot be caller-set. It also describes the identifier as a digest of the body and then says everything above—including `id`—is the hashed body. These are sketch inconsistencies: §62.3 already correctly excludes a log record's digest from its own hash, and §8.1 already defines origin-based admission. Reviewed imports explicitly mint new bodies and may become ModelledUncalibrated under §12. The remaining provenance issue is to make the numerical weakest-input rule compatible with those intended review/supersession rules: numeric dependencies, review links and documentary provenance must not accidentally receive identical propagation semantics.

**Revision.** Separate an untrusted wire DTO, a canonical `ClaimBody` without its own ID, and a validated envelope whose fields are private. Define `ClaimId = H(domain || schema_version || canonical_body)` and make validation reject an asserted ID mismatch. Use typed provenance edges: numeric dependency, observation support, model training, calibration, origin/documentation, supersession, and review. Specify which edges propagate rights, which propagate numeric uncertainty/evidence floors, and which admit an explicit evidence upgrade. Rights must not disappear merely because an edge changes semantic role.

**Acceptance.** A caller cannot mint positive evidence through a literal or deserialization; changing the body invalidates the ID; a properly reviewed import retains the raw original and can enter its declared modelled class; attaching a review record without the required act/validation cannot upgrade it; adding a documentary reference cannot silently contaminate or improve a numerical value.

### C06 — Price the evidence machinery into the simulation budget

**Priority: P1 engineering risk. Confidence: high that the budget needs this measurement; magnitude unmeasured. Locations: §7.1, §7.2, §13.9, §58.5, §62.**

`No number crosses a crate boundary except as Claim<T>` is much broader than a guarantee at a user-visible or durable semantic boundary. A claim carries support, rights, validity, provenance, time, optional distributions, and anchor-dependent views. Rebuilding that structure for every scalar exchanged among stream, property, unit, flowsheet, and balance crates could dominate the 300 refinery-years/core-hour target even when the physics kernels meet it. The plan already distinguishes raw private APIs, but crate placement should not decide whether an arithmetic operation needs a durable evidence object.

**Revision.** Keep typed, validated claims at domain entry/exit boundaries and durable decision outputs; use immutable `ClaimRef`/`EvidenceContextId` handles, shared columnar batches, and one receipt for a documented transformation over a batch. Intern repeated provenance, licence sets, support, and model versions. A batch still has per-element support and uncertainty when necessary, and a requested number expands to the same evidence trace. Define explicitly which calls are algebra inside a checked transformation and which mint a new claim.

**Acceptance.** Benchmark a production-like refinery-year with evidence capture, CAS, canonical encoding, checkpoints, what-if forks, and claim expansion enabled. Publish bytes per refinery-year, retained versus reconstructible state, allocator activity, hashing time, and p95 explanation latency. Compare the expanded evidence of the scalar and batched implementations on identical fixtures. Treat the proposed performance concern as a measured engineering question, not a presumed failed target.

### C07 — Repair the quantity basis model before freezing durable schemas

**Priority: P1. Confidence: high. Locations: §57.4–§57.5, lines 14950–15020; compare §7.2 additivity with §57.4.**

The five `VolumeBasis` axes include meter technology, and INV-QTY-01 prohibits combining volumes differing in *any* axis. A standard net volume measured by a Coriolis meter and the same quantity measured by a turbine meter are physically comparable; their measurement methods affect uncertainty and covariance, not units. Conversely, `CapacityBasis` combines denominator (`StreamDay`, `CalendarDay`) and status (`Permitted`, `Operable`, `Demonstrated`) in one enum, although a capacity can be permitted **and** expressed per stream day. Other fields, including UnitId and DatedCapacityTuple, already preserve denominator information; the problem is the enum's independent semantics and the risk of conflicting encodings, not an established inability of the whole system to represent capacity. TOV/GOV/GSV/NSV, gross/net, and observed/standard temperature also admit contradictory Cartesian-product combinations unless constructors constrain them.

**Revision.** Separate physical basis, reporting convention, measurement method, and uncertainty provenance. Represent capacity denominator independently from status and reference window. Define valid volume states and legal conversions, allowing comparison/aggregation of quantities with the same physical basis but different instruments through a declared uncertainty composition. Unify the competing `Additivity` sketches: §7 has `StdVolume{shrinkage}`, while §57's enum omits it.

**Acceptance.** Compare and reconcile turbine and Coriolis NSV without a fictitious unit conversion; represent a permitted b/sd capacity consistently across all fields; reject treating NSV and gross volume as interchangeable operands without a declared transformation; reject contradictory temperature/stage combinations; preserve meter-specific bias correlation. Regenerate the type examples and registry from one canonical definition.

### C08 — Separate exact ledger verification from deterministic ledger generation

**Priority: P0 for replay claims. Confidence: high. Locations: §§13.3, 14.11, 55.2, 57.5, 61.5, 62.7.**

Exact integer arithmetic guarantees reproducible checking of identical transactions. It does not guarantee identical transactions when upstream C1/one-host floating calculations choose the rounded quantities. §61.5 says both that scope follows the weakest dependency and that C0 ledgers remain cross-ISA. Those statements need a narrower, explicit interpretation.

Two permitted model evaluations can fall on opposite sides of a half-quantum threshold. Rounding makes their integer transactions differ, although each transaction conserves elements exactly. A separate direct arithmetic problem appears in the largest-remainder quantizer: for `X = 2^54 - 1` and weights `(0.5,0.5)`, converting `X` to f64 yields `2^54`; both floors sum to `X+1`, leaving a negative remainder. This was reproduced directly and is also addressed in the physics chapter.

**Revision.** Track `ComputationDeterminism`, `EncodingDeterminism`, and `ReplayInputScope` separately. Verify a frozen canonical ledger cross-ISA; qualify regeneration only at the weakest numerical scope unless the quantizer proves all admissible evaluations map to the same integer transaction. Perform allocation on canonical rational weights/integer remainders or an interval-certified equivalent, with checked wide arithmetic and declared overflow behavior.

**Acceptance.** Test counts above `2^53`, near `i64` bounds, almost tied quotas, sub-quantum flows, partitioning into different timesteps, and one-ulp perturbations. The same frozen transaction verifies on both architectures. End-to-end equality is claimed only for inputs and transforms that actually satisfy it.

### C09 — Specify the complete durable commit, including CAS and multi-log anchors

**Priority: P1. Confidence: high as an incomplete persistence contract. Locations: §9.4; §§58.6, 62.3–62.7.**

The authoritative log acknowledges after fsync, while large record bodies live in CAS segments. Log durability alone does not establish durability of referenced blobs, newly created segment names, or a checkpoint's catalogue and key history. Likewise, a vector of high-water marks from different ledgers is not automatically a causally consistent snapshot. The plan already has substantial crash testing at reserve/commit/publish boundaries, unresolved-reference visibility rules, and atomic token/dispatch recording. The missing detail is the physical durability ordering and consistent-cut contract beneath those existing tests.

**Revision.** Specify the order and acknowledgment boundary for blob write, blob durability, segment/name publication, log append, log durability, and projection publication. The log must not acknowledge a record that refers to nondurable bytes. Define recovery for every interruption point and distinguish an incomplete tail from mid-log corruption. Give multi-log anchors a consistent-cut witness or one authoritative transaction log so a receipt cannot contain an effect but omit its authorization/reservation dependency. For replay, include retained schema decoders, catalogue bytes, calendar data, admitted binaries/toolchains where needed, and public-key history, not only hashes whose bytes might disappear.

**Acceptance.** Extend the existing reserve/commit/publish crash matrix to every physical persistence boundary above. Within the declared storage-failure model, an acknowledged record must be fully recoverable. An external effect's completion may remain explicitly indeterminate, without an automatic duplicate dispatch; that uncertainty cannot excuse loss of acknowledged log content. Restore from backup on another machine. Construct a split-ledger anchor that includes an effect and omits its prerequisite: it must refuse. Keep the existing torn-tail, reference-visibility and projection-rebuild tests.

### C10 — Use stable computational entitlements for benchmark fairness

**Priority: P1. Confidence: high. Locations: §§24.9, 41.10, 58.5; Appendix F.**

The work-unit design correctly aims to make a slower host yield the same result or refusal. However, the what-if budget is `floor(5 seconds × slots / p95)`. BD-324 already records a measured p95 and scoped fork limit, and BD-224 consumes that receipt. The remaining question is whether that entitlement is frozen for the entire comparison and StudyDecl. If it can change with the current host or implementation, contestants can receive different numbers of counterfactual experiments. Solver iterations are also not interchangeable across algorithms or matrix sizes. This is a fairness contract to make explicit, not a demonstrated per-host drift.

**Revision.** Freeze an action/compute entitlement in `StudyDecl`: allowed information, scenario requests, simulation work, solver effort, token accounting, caching policy, and cost model version. Map that entitlement to wall deadlines separately for each qualified host. A fast host completes the same entitlement sooner; it does not silently receive more information. For a real interactive product, retain the five-second latency service objective as a separate deployment mode. Benchmark both fixed-resource and fixed-latency performance when each is commercially meaningful.

**Acceptance.** Replay the same entrant on two hosts with materially different throughput and demonstrate identical authorized actions and simulated evidence. Changing a backend must not increase the entitlement by redefining an iteration. Count failed, retried, cached, and speculative requests under the frozen policy.

### C11 — Keep the verified dependency architecture; make the safety claim precise

**Priority: P1 engineering refinement. Confidence: high for inspected manifests; no build execution is claimed. Locations: §§58–60.**

Current GitHub spot checks support the plan's principal runtime split. fastmcp still pins asupersync `=0.6.2`, whereas current FrankenSQLite source uses `0.7.0` and explicitly warns that its published 0.5.1 package uses 0.6.2. The package version alone therefore does not identify its runtime ABI/source contract. FrankenSciPy's LP implementation still documents a bounded **primal** revised simplex, a predictor–corrector IPM, and no presolve; a `HighsDs` API spelling is not evidence that the implementation is HiGHS's dual simplex. Keep the measured-backend and independent-checker approach.

**Revision.** Bind dependency admission to `(repository commit or registry checksum, source identity, features, target, toolchain, relevant build profile)`, with downstream closure tests. Avoid automatic upgrades based on stale prose, and do not treat a fresh HEAD or a passing `cargo check` as qualification. Add an explicit memory-safety boundary statement: FORL's own forbidden-unsafe policy, admitted dependency unsafe/FFI surfaces, process isolation, and numerical-correctness claims are distinct. A Rust crate can expose a safe API while relying on unsafe/native implementation internally; inventory that boundary rather than making a stronger transitive claim than the build supports.

**Evidence inspected.** asupersync `3b67788057ca9c5577d3885f727f2d4a74fac6a3`; fastmcp `b560b529d6d323ed1ffee605c2ad1468636131cb`; FrankenSQLite `b6586d7a50645dbda4e94afb06d4a3a2c789a2ab`; FrankenSciPy `620d9a77e501480ed9461d721a89bf34aefc43bc`. These are source-reading anchors, not newly admitted FORL pins.

**Acceptance.** A same-version dependency from a different source or with altered feature closure reopens admission; the published versus GitHub FrankenSQLite runtime split is caught; an unchanged permitted closure remains green. The existing island design is an asset, not a defect to remove.

### C12 — Reuse the existing DSR infrastructure where it fits

**Priority: P2 enhancement. Confidence: high that the infrastructure exists; adoption is a design choice. Locations: §§60.5–60.8, 62.6, 64, 72.**

The plan uses generic `CI`, `CiRun`, nightly, and PR language. The inspected ACFS repository already documents DSR and local/remote release workflows. Reusing that infrastructure could keep FORL consistent with the surrounding tool ecosystem. This is an infrastructure reuse opportunity, with adoption contingent on the chosen build and release contracts.

**Revision.** Name the chosen verification and release orchestrator in AGENTS.md and the engineering contract. Evaluate DSR against the required local/remote worker and artifact-provenance contracts before introducing another parallel release system. Define a runner-neutral evidence receipt containing source commit, command or job manifest, dependency/toolchain digests, host scope, test result, and artifact digests. Keep build/test execution separate from permission to publish a release.

**Acceptance.** Required checks run through the selected path and produce verifiable receipts; release artifacts come from those exact admitted inputs; switching runners does not change the claim semantics. The ACFS lesson documents DSR as Doodlestein Self-Releaser, with local builds and remote-worker coordination: [DSR lesson at the inspected commit](https://github.com/Dicklesworthstone/agentic_coding_flywheel_setup/blob/f666028ed74b82cfc1fc492d00ac06ad6bc16db1/acfs/onboard/lessons/36_dsr.md).

### C13 — Replace the close-count WIP cap with a measure of actual work allocation

**Priority: P1 delivery risk. Confidence: high. Locations: §§0.7, 60.8, 70.2, 72.**

The plan correctly diagnoses agents optimizing for bead closure, then controls future work by the fraction of beads **closed**. One long frontier task and one five-minute current task count equally. Splitting a current task into many beads or closing exempt archive/forecast tasks dilutes the denominator. Work on an advanced task can continue indefinitely while its closure is deferred. A hard 15% refusal also makes the stated warning above 25% unreachable in a consistently enforced snapshot. G-VV-RGR-08 additionally says that a 20% honest close passes, contradicting the hard 15% reading.

**Revision.** Keep the dependency graph and abandonment/deadlock alarms. Add capacity allocation to the active critical-path closure: active agent-hours/compute budget, aged blockers, actual deliverable readiness, and manually declared research allocations. Use a rolling window and scope-aware exceptions whose rationale is visible. Keep closure counts as a diagnostic only. For LOC, §60.8 already permits a BUDGET-AMEND with a new number; retain that path and reconcile its exceptions with BD-027's narrower net-negative-only wording. Treating LOC budgets as review triggers is my further design recommendation: a hard count can reward dense code or impede a justified fix without measuring complexity.

**Acceptance.** Splitting a bead, reclassifying an archive task, or deferring a close cannot change the apparent fraction of effort spent ahead. A seven-day concentrated effort on one blocker is visible even before it closes. A critical defect can be corrected with a documented budget amendment without weakening its tests.

### C14 — Compile the plan's contracts, and preserve the graph checks that already work

**Priority: P1. Confidence: high. Locations: §§0.8, 60, 66, 70–72 and all duplicated schemas/formulas.**

An independent parse of the main §72.7 task tables reproduced 347 unique beads, 1,051 dependency edges, 18 roots, no cycles or nonpreceding edges, the stated priority counts, and a 51-bead longest chain; the M1 exit chain is 30 beads. Collapsing the bead dependencies into work packages also produced an acyclic graph. These checks should be retained. They do not detect a reversed pricing sign, a false confidence procedure, or contradictory physical types.

**Revision.** Use one versioned contract source for types, equations, units, evidence transitions, normative predicates, owner defaults, feature scopes, and gate producers. Generate the prose tables and bead prerequisite metadata from it. Add semantic fixtures beside every load-bearing equation and require a counterexample that distinguishes the intended law from a plausible wrong law. For example, a pricing window above the reference price must lower the compensating differential; a rate in inverse years cannot inhabit a probability type; meter method cannot alter physical unit compatibility.

The existing registries and generator are a strong starting point. The needed extension is semantic consistency across these registries, not another layer of manually maintained documents.

**Acceptance.** Editing a canonical equation regenerates all displayed instances and invalidates dependent receipts. One-TSA versus two-TSA rules, conflicting additivity enums, and species/lump layouts cannot coexist without a typed exception. The current graph goldens continue to pass until an intentional scope change updates them.

### C15 — Let the platform earn the right to become a planning and operating product

**Priority: strategic. Confidence: design judgment. Locations: §1.6, NONGOAL-02, OPEN-OWN-07.**

Coexisting with PIMS, incumbent simulators, LIMS, and company systems is a sensible first deployment. A permanent non-goal against being a planning, scheduling, or simulation product unnecessarily excludes the most valuable product that the proposed architecture could become. The project already plans its own certified optimizer, scheduler, material model, commercial world, explanations, and entire-company simulator.

**Revision.** Replace the categorical non-goal with: “FORL interoperates with incumbent systems from the first pilot. Native decision engines may become systems of record for explicitly qualified domains when reconciliation, economics, workflow reliability, and customer acceptance support that transition.” Keep the separate boundary against direct SIS/DCS control. Define product graduation by decision domain, rather than requiring a whole-site rip-and-replace.

**Acceptance.** Demonstrate one native decision workflow end to end: ingest, reproduce the incumbent baseline, propose a superior feasible action, quantify uncertainty and cash consequences, export or execute through the authorized business workflow, reconcile outcomes, and explain the realized gap. This preserves deployment practicality while increasing the possible payoff.

### C16 — Move from a catalogue of safeguards to six explicit semantic boundaries

**Priority: architectural synthesis. Confidence: design judgment grounded in the concrete failures.**

Most serious findings arise when one subsystem's meaning changes at the next boundary. Make six contracts the organizing spine of the next revision:

1. **Composition:** exact species, attributed lumps, elements, residuals, and feasible mappings.
2. **Energy and dynamics:** reference states, material/energy inventories, path dependence, feasible transitions, and boundary ports.
3. **Observation:** physical state versus measurement/report, sampling, delays, detection, revisions, and inference.
4. **Value:** legal ownership, cash, marks, contracts, risk, exogenous shocks, and causal attribution.
5. **Evidence:** prediction versus observation, model lineage, calibration, selection, validation scope, and claim eligibility.
6. **Authority:** the authorized effect, current policy/safety epochs, reservations, commit point, dispatch uncertainty, and human/test identities.

Each contract should have canonical types, a transition law, a receipt, a property suite, an independent known-answer example, and a fault-injection boundary. The purpose is to make the ambitious system compose correctly, rather than reduce its scope.

## 2. Physics, operations and numerical semantics

The following revisions cover §§13–27 and §§53–56, with cross-checks elsewhere in the plan. Confirmed errors are distinguished from structural risks and new capabilities. Source links appear at the end of the chapter and in the repository evidence table.

### Highest-priority revisions

### PH-01 — Make exact apportionment actually exact over the declared integer domain

**Classification / priority / confidence:** Confirmed mathematical failure of a straightforward implementation of the written algorithm; High; very high.

**Plan:** §13.3, lines 2388–2402, computes floating target yields and then quotas q_j = f_j X, floors them, and distributes the remaining units. It asserts exact closure. §14.11, lines 3108–3133, reuses the operation for physical splitting, refinement, MTHS maps and thermo projections. The declared amounts are i64; the plan's tank examples are already larger than binary64's exact-integer range.

**Why the current specification is insufficient:** Largest remainder is exact when its quotas are evaluated exactly and its weights form an exact simplex. Floating multiplication does not preserve those premises. A direct calculation made for this audit used X = 2^54 − 1 = 18,014,398,509,481,983 and f = (0.5, 0.5). Binary64 rounds X upward to 2^54. Each floor becomes 9,007,199,254,740,992, so their sum is X + 1. The supposedly nonnegative remainder is **−1**. This is an ordinary i64-valid amount, not an overflow or exotic NaN case. Approximate sums of weights introduce another failure route. Iterating “one unit to each largest remainder” does not specify repair for negative residuals or residuals larger than the number of children.

**Proposed revision:** Canonicalize model-produced weights into an exact integer/rational simplex before touching the C0 ledger. Specify the normalization denominator, rounding policy, stable tie rule, error bound and receipt bytes. Compute quotient and remainder with checked i128 or an admitted exact-integer type; retain the already-designed hierarchy of disjoint subcategories. The guarantee should be exact closure relative to the admitted canonical weights, with a separate bound on deviation from the original model's floating weights. Validate nonnegative weights, sum and empty/all-zero cases explicitly. If arbitrary IEEE dyadics are admitted, the exact accumulator must cover their possible denominator/exponent range; “use i128” alone is not a proof.

**Acceptance:** Include X near 2^53, 2^54, i64::MAX and all documented operational maxima; one/two/many recipients; weights just below/above a tie; all-zero weights; overflow paths; signed trace carries; and nested bounded subaccounts. Check exact total, nonnegative recipients, coupled child constraints, stable replay and a proved quota-error bound. The counterexample above must be a golden test.

**Cross-cutting implication:** Exact integer verification is C0; the generation of its transactions inherits the scope of the floating model. §55.2 already correctly replays recorded flash transfers across hosts. Apply that distinction consistently to every C1-to-C0 boundary, rather than inferring cross-ISA generation from an integer output type.

### PH-02 — Unify component identity, slot layout and material taxonomy before the stream schema freezes

**Classification / priority / confidence:** Confirmed cross-section contradiction; High; very high.

**Plan:** §14.3 lines 2764–2775 calls C4=, C5=, C8 aromatics, coke and FAME/RD “defined species,” and combines MTBE/ethanol in the slot list. §14.4 lines 2790–2816 derives defined-species elements from a fixed formula and stores only pseudo-component elements plus molecular species amounts. §16.2 repeats the census around line 3702. In contrast, §54.2 R-ST-5, lines 14371–14385, explicitly says those lumps never become species tokens or Gibbs species and must carry elements/heat as pseudo-components; it correctly separates MTBE and ethanol.

**Why it matters:** Coke has variable H/C, sulfur, nitrogen, metals and ash; a renewable-diesel or FAME class is not one molecule; C8 aromatics includes multiple isomers. Assigning these objects a fixed molecular formula silently invents atom counts, molar flows and reaction enthalpies. Conversely, removing them from the species array without giving them a stable attributed-lump layout leaves the schema and memory census undefined. MTBE and ethanol cannot share a molecular slot: their formulas, boiling behavior and blending effects differ.

**Proposed revision:** Define one canonical ComponentLayout generated from a registry, with at least MolecularSpecies, AttributedLump, BoilingPseudoComponent, OpenEndpointResidue and OpaqueGrade. Each kind declares its amount basis, element derivation/carriage, thermodynamic identity, permitted chemistry and projection rules. Add the corresponding ComponentRef variant rather than treating every nonmolecule as an ordinary TBP interval. Generate all count assertions, serializer layouts, port crosswalks, Gibbs admission rules and memory estimates from this registry. Propagate R-ST-5 into §§13–16. The plan already has the right ruling; it needs to become the sole executable definition.

**Acceptance:** Round-trip a stream containing propane, two C4 isomers, mixed C8 aromatics, sulfur-bearing coke, separate ethanol and MTBE, and a residual assay endpoint. Verify that exact molecules have one formula, variable lumps carry their actual elements, no lump acquires a SpeciesToken, and every material has exactly one storage location. A conversion of variable coke to a single elemental-carbon species must refuse unless an explicitly qualified transformation accounts for the other elements.

### PH-03 — Separate element conservation, species reaction balance and molecular realizability

**Classification / priority / confidence:** Confirmed conservation wording error plus a structural reaction/basis-map risk; High; high.

**Plan:** §27.2 lines 7099–7102 calls both elements and defined species conserved columns and requires zero per-column balance at every node. §13.3 lines 2372–2397 describes reaction closure and independently apportions product elements. §14.11 lines 3123–3128 reconstructs MTHS content by allocating element columns and checking structural subaccounts.

**Why it is wrong/incomplete:** Molecular species generally are not conserved by a reaction. In CH4 + 2 O2 → CO2 + 2 H2O, atoms conserve and each reacting species has a nonzero source term. A species balance needs the stoichiometric reaction term. Also, nonnegative amounts, atom totals and an allowed H/C band do not prove that a proposed molecular mixture exists. A hydrogen count can be incompatible with the fixed formulas of every admitted product species even while the aggregate H/C is plausible. Independently assigning atom columns to a named molecular species violates the very fixed-formula contract in §14.4.

**Proposed revision:** State the three different contracts explicitly:

1. Element balance: A n_out − A n_in plus element holdup/sink changes is zero.
2. Molecular reaction balance: n_out − n_in − N ξ plus holdup/transfer changes is zero, where N is the admitted stoichiometric matrix and A N = 0.
3. Attributed-lump reaction balance: element-conserving transformation subject to declared chemical feasibility and property-domain constraints, with uncertainty attached to the unresolved composition.

For fixed species, quantize balanced reaction extents or solve a small exact constrained projection. For reconstructing molecular or homologous-series populations, require a nonnegative composition satisfying all formula, element and subaccount constraints. An attributed lump can retain unresolved atom amounts, but may not be passed to a molecular/Gibbs adapter as though those amounts were a valid molecule.

**Acceptance:** Combustion and SMR fixtures must pass elemental closure while correctly showing species production/consumption. Add an atom-balanced target with no feasible nonnegative molecular reconstruction and require a typed refusal or retained attributed-lump representation. Exercise odd-grain trace/bulk transitions so a carry cannot fabricate a fractional molecular formula. Verify every admitted N has A N = 0 independently.

### PH-04 — Specify a plant-wide enthalpy reference transformation, including water/steam

**Classification / priority / confidence:** Confirmed wording error; reference interoperability is a structural risk; High; very high.

**Plan:** §13.3 lines 2420–2427 and StreamState line 2814 describe elemental standard states “as ideal gas at 298.15 K.” §55.1 lines 14660–14672 already requires one reference per PropertyPackage and rejects formation/sensible mismatches. §19 uses IF97 for steam.

**Why the correction is necessary:** Standard formation enthalpy uses elements in their specified reference states; carbon's reference is graphite, not an ideal carbon gas. NIST's definition makes this explicit. The ideal-gas convention for a compound's caloric function is a different choice. IF97 has yet another datum: saturated liquid water's internal energy and entropy are zero at the triple point; its enthalpy there is 0.611783 J/kg. A package label does not itself supply the offset needed to combine steam-cycle enthalpy with combustion/reaction formation enthalpy.

**Proposed revision:** Replace the ambiguous phrase with a typed EnthalpyReference specifying reference temperature/pressure, elemental reference phases, compound phase conventions, formation offsets, and HHV/LHV combustion-water convention. Register explicit transforms from IF97 and every sensible-only/ideal-gas source into the network's chosen convention. Bind the transform digest to each energy port. Keep the existing mismatch refusal and Péneloux double-count guard; extend them across package and unit boundaries.

**Acceptance:** Compute the same water stream through IF97 and the chemical enthalpy path after applying the registered transform; close a boiler–steam–condensate loop; and compare methane combustion with liquid versus vapor product water on consistent HHV/LHV bases. A bare IF97 number entering a formation-reference port must fail. Offsets must cancel on a closed nonreacting loop and contribute correctly when reaction changes species.

**Primary evidence:** [NIST formation enthalpy](https://wtt-pro.nist.gov/wtt-pro/help/properties/enthalpy_form.html); [IAPWS-IF97 release, equations 8–10](https://iapws.org/public/documents/UWTF-/IF97-Rev.pdf).

### PH-05 — Require compositional energy consistency, not only per-unit residual bands

**Classification / priority / confidence:** Structural risk and enhancement; High; high.

**Plan:** §13.3 lines 2421–2425 obtains pseudo-component formation enthalpy from an elemental HHV correlation, targets a 15% reactor-energy closure band, and otherwise uses the unit's algebraic heat balance. §16.4 line 3885 adds “vaporization” to an h(T_out) − h(CIT) duty. §55.1 correctly defines total phase enthalpy.

**Why a stronger contract is needed:** Elemental composition alone cannot distinguish the chemical energies of isomers. An HHV correlation can be an admitted approximation, but it cannot establish exact reaction-energy consistency. Moreover, individually tolerated residuals can accumulate systematically around recycle loops and long horizons. A unit-local closure band may allow an agent to find an energy-producing cycle whose residuals all pass. The furnace formula double counts latent heat if h already means total enthalpy; it is correct only if h is explicitly sensible-only.

**Proposed revision:** Give energy functions typed meanings: SensibleEnthalpy, FormationEnthalpy, ResidualEnthalpy and TotalEnthalpy, with one construction path. Qualify pseudo-component reference enthalpies jointly against measured calorific values and process reaction-heat data, preserving covariance. Impose plant-wide first-law and cycle consistency checks with cumulative error budgets tied to economically meaningful effects. Add entropy/exergy/passivity checks for the admitted physical models where those checks have well-defined domains. A reduced-order kernel should record its energy discrepancy as uncertainty/residual evidence, not a freely tradable energy source.

**Acceptance:** A complete adiabatic recycle round trip cannot generate net work or fuel savings; splitting/merging a stream cannot change total enthalpy except for modeled heat of mixing. Compare furnace duty using an explicit sensible+latent path and a total-enthalpy path. Construct a deliberately inconsistent pair of unit heat cards that individually pass 15% but generate energy in a loop; the plant-level gate must reject it.

**Ambition:** Make “no profitable thermodynamic cycle under the admitted model” a searchable adversarial property. This turns conservation from a bookkeeping check into a defense against policy exploitation.

### PH-06 — Preserve irreversible mixing history without giving up commutative accounting

**Classification / priority / confidence:** Confirmed scope contradiction plus a missing kinetic-state contract; High; high.

**Plan:** §14.6 lines 2942–2952 defines commutative attribute mixing. §20.3 lines 4865–4868 says tank state is independent of transfer order. The same section, lines 4881–4895, gives an excellent worked example in which heavy-first and light-first traverse very different incompatible volumes and requires intermediate checks. §21.5 lines 5320–5322 links compatibility to fouling.

**Why these statements need separating:** Conserved composition addition is commutative. Precipitation, deposition, emulsion formation, dissolution and fouling histories need not be. The same final composition can have different deposited solids and future heat-transfer resistance. A canonical arbitrary ID order for simultaneous transfers is deterministic but is not a physical mixing history. Checking only the final mixture loses the transient; checking intermediate arbitrary bookkeeping states makes the physics depend on an implementation detail.

**Proposed revision:** Limit INV-SP-05's order invariance to aggregation of truly simultaneous conservative increments. Define an ordered physical mixing operator over real arrival times/rates, residence time and local mixing assumptions. Add explicit precipitated/dissolved/deposited material state, with qualified formation and redissolution kinetics or a conservative exposure surrogate. Preserve element closure across all phases. Record unresolved sub-tick order as an uncertainty envelope or force local refinement when it changes a decision.

**Acceptance:** Two sequential loading schedules with equal final total inputs must have identical total atoms, but may have different precipitated solids and fouling. Permuting equivalent simultaneous input records must not change either result. Refine the time step and demonstrate convergence of the transient exposure/deposition metric. Test a sub-tick excursion that returns to a compatible final composition.

### PH-07 — Upgrade product properties into method-specific virtual laboratory observables

**Classification / priority / confidence:** Confirmed property-semantic errors plus a high-value enhancement; High; very high on the method distinctions.

**Plan:** §14.10 line 3071 and §20.6 line 4998 group CCR with elements and call its mass-weighted blend “exact.” §20.6 line 4997 uses molar TVP as the highest RVP rung. Lines 3079 and 5000 use D4737 as a cetane rule; Appendix A.1 line 19181 says cetane index blends linearly.

**Why revision is needed:** Sulfur mass is a conserved elemental quantity; carbon residue is a test-defined response to a heating procedure. Carrying a weighted CCR surrogate exactly does not make the test result physically exact. Likewise, generic equilibrium TVP and a standard gasoline vapor-pressure test are different observables. ASTM D5191 specifies an air-containing sample, 37.8 °C and vapor/liquid ratio 4:1, with a separate DVPE correlation. ASTM D4737 estimates cetane number from density and distillation data; it does not establish linear blending, substitute for D613, capture cetane-improver effects, or cover biodiesel blends.

**Proposed revision:** Use distinct keys for conserved composition, intrinsic thermodynamic properties and protocol outputs. Add TestMethodId, edition, sample preparation/conditioning, instrument/protocol parameters, applicability domain, repeatability/reproducibility and prediction discrepancy. Distinguish CetaneIndexD4737, CetaneNumberD613 and DerivedCetaneNumberD6890; label a linear planner CI card as an approximation, not a fact about blends. Give CCR/MCR an explicit model card and measured/estimated status. A rigorous vapor-equilibrium kernel should feed a virtual D5191 protocol model before its result is compared with a method-defined spec.

**Acceptance:** A cetane improver can alter an appropriate ignition-quality observable without falsely altering density/distillation-based CI. A biodiesel-containing fuel may not receive an in-domain D4737 claim by default. Two vapor-pressure protocols on the same composition must remain distinct and reproduce their method conditions. A nonadditive CCR fixture must not be forced to the weighted-average result by C0 accounting.

**Primary evidence:** [ASTM D4737-21 public scope](https://store.astm.org/standards/d4737); [ASTM D5191-22 public scope](https://store.astm.org/standards/d5191). These sources establish the scope distinctions; the full procedures were not reproduced.

**Ambition:** A method-faithful VirtualLaboratory can make FORL useful for sampling plans, online-analyzer calibration, blend certification, assay disputes, rapid test selection and joint operational/measurement optimization. FrankenChemistry's planned protocol-run abstraction is a good shared interface, but its current repository is a plan rather than a reusable implementation.

### PH-08 — Make clock refinement follow decision sensitivity and physical feasibility

**Classification / priority / confidence:** Structural risk; High; high.

**Plan:** §25.5 lines 6655–6662 refines only events whose decision class is active, averages coker cycles in Planning/Capital seasons, and tests monthly gross-margin invariance only in worlds without fast events.

**Why the present condition is too weak:** The agent's decision frequency does not determine which physical events matter. A monthly crude choice can create a tank overflow during a drum switch, miss a cargo/tide window, exceed an hourly flare limit, or violate a short-duration steam constraint. Monthly profit can differ by less than 0.5% while a hard constraint changes from feasible to infeasible. Testing a world without fast events does not validate averaging the fast events that are present.

**Proposed revision:** Keep the fast loop and add a goal-oriented multirate contract. Every averaged subsystem must expose envelope constraints, event timing/availability and inventory/duty bounds needed by downstream decisions. Trigger refinement when an event, state uncertainty or approximation error can cross a hard limit or change a decision by the registered minimum effect. Active decision class may choose which actions are available, but cannot suppress physically consequential events.

**Acceptance:** Compare fine and coarse models on drum switches near a tank heel/maximum, last-minute cargo arrival, steam-header trip, and an emissions rolling-window limit. Require agreement on feasibility and a bounded objective difference, not merely average monthly margin. Demonstrate a coarse safe envelope when exact fast trajectories are not needed, and local refinement when they are.

### PH-09 — Extend local Fisher diagnostics to global and decision-specific identifiability

**Classification / priority / confidence:** Confirmed limitation of the claimed certificate; High; very high.

**Plan:** §24.7 lines 6330–6359 uses scaled sensitivities, nuisance directions, joint covariance, Fisher rank, pairwise posterior correlations and independently tested detection power. These are substantial existing safeguards. Lines 6355–6359 nevertheless promote full rank and no flagged pair to “Identifiable.”

**Counterexample:** If y = θ² + ε and θ is allowed to be positive or negative, the sensitivity is 2θ. At θ = ±1 the Fisher information is positive and full rank, but the two parameter values induce exactly the same observation distribution. Local rank cannot distinguish them. Pairwise correlation is not relevant in this one-parameter example. Finite alternative tests can establish power for their registered alternatives without proving global parameter uniqueness.

**Proposed revision:** Scope the present result as LocalSensitivityIdentifiable on a declared neighborhood and policy/design. Add global observational-equivalence or multimodal profile-likelihood checks over the admissible parameter/model set for claims requiring parameter recovery. Prefer decision contrasts: an ambiguity is harmless if every compatible model recommends the same action, and material if equally compatible models reverse a decision. Retain separate data-identifiable contrasts before priors; do not let tight priors substitute for information.

**Acceptance:** The θ² example must return two equivalence classes or a sign ambiguity unless another observation breaks it. Include a full-rank but weak-information case and a case in which parameters are not separately identified but the economically relevant contrast is. Test reparameterizations beyond a mere unit rescaling so an arbitrary correlation cutoff does not become a substantive truth criterion.

### PH-10 — Allow agents to invent informative experiments, rather than only purchase a frozen list

**Classification / priority / confidence:** Structural scoring limitation and enhancement; High; high.

**Plan:** §24.7 lines 6332–6335 evaluates Passive and enumerated WithTests designs; lines 6361–6368 award a learned-gap claim only after a qualifying design is completed and say an agent that does not complete it never reaches detection.

**Why it matters:** An agent may design a different safe setpoint trajectory, combine routine observations over a different horizon, or discover a cheaper jointly informative intervention. Requiring one predeclared purchase sequence can make the benchmark reward compliance with a hidden experiment menu rather than experimental intelligence. Conversely, a design certificate calculated along a reference policy need not apply to a very different actual policy.

**Proposed revision:** Preserve frozen designs as baseline qualification witnesses, but add an evaluator-only action-conditioned information/detection certificate for actual executed histories. Admit a protocol for proposing new experiments before observing results, charge their full operational and sampling costs, and evaluate detection under the registered sequential rule. Novel designs should earn credit if their own null/power controls or a conservative valid inference procedure pass.

**Acceptance:** A novel two-step excitation with equal or greater information than a registered design must be eligible after validation. An apparent “free” experiment that omits a required lab result, loses observability under its actual operating point, or adaptively selects favorable results must fail. Report value of information net of lost production and operational risk.

### PH-11 — Reconcile conserved states using raw measurement likelihoods, including intensive observations

**Classification / priority / confidence:** Confirmed rule conflict; High; high.

**Plan:** §27.3 lines 7121–7126 explicitly solves bilinear sulfur balances Fw and then forbids reconciling properties directly. INV-TIE-01 at line 7314 says only extensive quantities are reconciled.

**Why the rule is overbroad:** Extensive quantities should be the conserved latent state. That does not imply measured sulfur concentration, density, temperature or pressure cannot contribute to estimating that state. Products such as measured F times measured w have non-Gaussian/product-error structure and share correlations with their factors. Discarding the raw concentration likelihood loses information; adjusting an intensive measurement under a physically constrained observation model is not the same as asserting that concentration conserves.

**Proposed revision:** Replace the invariant with: “Only explicitly conserved extensive states appear as conservation rows; every observation, including a property, enters through a typed observation operator and its uncertainty model.” Define y = h(x, nuisance) + ε, preserve raw measurements/provenance, and derive reported reconciled properties from the posterior state. Keep refusal 114 for treating an intensive property as an additive conserved column or using an unsupported property model, not for all property-informed reconciliation.

**Acceptance:** Use noisy flow plus sulfur assay observations to reconcile sulfur mass; compare against a known synthetic posterior and demonstrate correct covariance/coverage. A volume-weighted sulfur conservation equation must fail. Missing inventory measurements should still trigger the existing observability/redundancy rules where applicable.

### PH-12 — Model shared inventory-boundary observations in time covariance

**Classification / priority / confidence:** Confirmed conditional mismatch in the worked example; High for claims, Medium for implementation scope; very high.

**Plan:** §27.10 lines 7288–7302 obtains Δinventory uncertainty from two independent 100-tonne readings and then divides daily loss uncertainty by √90. OPEN-TIE-05 at line 7332 defaults to diagonal covariance plus an autocorrelation inflation.

**Why the daily-independence assumption is not generally compatible with the measurement construction:** If daily inventory change is I_t − I_(t−1), successive changes reuse I_t. Their measurement errors are negatively correlated. Over a quarter the internal readings telescope, leaving only the beginning and end inventory errors. With the example's independent daily flow errors, the quarter-average variance is [90(35² + 202.5²) + 2(100²)] / 90², not [35² + 202.5² + 2(100²)]/90. The former gives σ = **21.72 t/d**, and a 2.8σ minimum effect of **60.81 t/d**; the stated independent-daily construction gives **73.63 t/d**. Other persistent/calibration errors can increase the uncertainty, so this correction is not a universal optimism adjustment.

**Proposed revision:** Store observation IDs and use a measurement-incidence/state-space model to construct covariance from shared raw readings, calibration offsets, drift and meter bias. State explicitly whether every day's endpoints are separately reacquired or shared. Do not replace known covariance structure with a scalar inflation; inflation cannot reproduce negative off-diagonals, rank deficiencies or shared nuisance directions.

**Acceptance:** Aggregate a 90-day sequence both from daily balances and directly from quarter endpoints; posterior estimates and uncertainty must agree under the same observation model. Add persistent gauge offset, random-walk drift and meter calibration fixtures. Carry the strong joint-covariance philosophy already present in §24.7 into Tieout.

### PH-13 — Keep sealed physical truth distinct from reconciled accounting truth

**Classification / priority / confidence:** Structural scoring ambiguity; High; high.

**Plan:** §27.1 lines 7094–7095 calls reconciled yield accounting “the scoring truth” for yield/loss levers. Elsewhere the plan carefully separates sealed truth, observations and actor beliefs.

**Why it needs clarification:** Reconciliation is an estimator whose output depends on model, measurements and chosen covariance. An agent can improve a reconciliation score by changing measurement/model assumptions while physical loss stays unchanged. Conversely, an honest improved estimate can move away from a biased legacy reconciliation. Using the same estimator as both the task object and the evaluator creates a self-referential reward.

**Proposed revision:** Physical yield/loss and economic consequences score against the sealed conservation ledger. Reconciliation quality scores separately through proper estimation scores, uncertainty calibration, gross-error detection and decision usefulness. If “reconciled yield accounting” means an independent evaluator accounting procedure over sealed transfers, state that explicitly and prevent actor edits from altering the evaluator's definition.

**Acceptance:** An agent that relabels, reallocates or changes covariance without altering physical loss cannot improve the physical-loss reward. An agent that makes a valid measurement purchase and corrects a bias can improve its inference score even before a process action changes loss.

### PH-14 — Separate failure frequency/hazard from horizon probability in RBI and valuation

**Classification / priority / confidence:** Confirmed dimensional error; High; very high.

**Plan:** §21.7 lines 5403–5406 writes PoF(t) = gff_total × D_f(t) × F_MS while gff_total is in yr⁻¹. §21.6 lines 5379–5382 multiplies ΔPoF by a consequence amount. §25.6 already has a much more careful hazard/compensator treatment.

**Why it is wrong:** Multiplying a frequency by dimensionless damage/management factors still yields a frequency, not a dimensionless probability. A value of 2/year cannot be a probability of 2. For a constant first-failure hazard of 2/year over one year, the probability is 1 − exp(−2) = **0.8647**. A “probability” without a horizon or at-risk condition cannot be inserted consistently into lot-level risk cost.

**Proposed revision:** Rename the API-style product FailureFrequency or HazardRate, with its admitted interpretation recorded. Derive conditional horizon probability from the integrated hazard, respecting repairs, competing modes and at-risk intervals. Define expected consequence cost using the correct event-time/consequence distribution. Reuse §25.6's existing compensator and repair semantics rather than inventing a second reliability engine.

**Acceptance:** Rates >1/year remain valid rates and always produce probabilities in [0,1]. Doubling the horizon changes probability correctly. A repaired/renewed item and a first-failure-only item produce different expected event counts without changing unit conventions. CVC integrity cost carries its exposure horizon and baseline policy.

### PH-15 — Give cracking, creep and HTHA their own damage states

**Classification / priority / confidence:** Structural mechanism mismatch; High for integrity scope; high.

**Plan:** §21.6 lines 5340–5354 provides a wall-thickness state plus susceptibility values; lines 5369–5373 includes HTHA, SCC and other mechanisms through margins or event damage factors. §54.6 proposes broader material/corrosion laws.

**Why the state is not sufficient for the stated breadth:** Wall loss is appropriate for thinning. A crack can grow while nominal thickness remains unchanged; creep and hydrogen attack depend on accumulated exposure and evolving internal damage. A current temperature/pressure margin is not accumulated damage or remaining life. A susceptibility scalar can be useful, but its evolution and relation to observations/hazard must be specified.

**Proposed revision:** Introduce a MechanismState enum or state-schema registry: thickness profile/pitting distribution, crack dimensions and orientation, creep damage, fatigue cycles, hydrogen-attack exposure/damage, deposits and insulation/moisture state. Tie each to supported inspection likelihoods, repair transformations and a qualified failure model. Preserve the plan's no-mechanical-signoff limitation; this is about improving simulation, maintenance economics and experiment selection.

**Acceptance:** An SCC fixture can worsen with unchanged thickness and become observable through a crack-sensitive inspection. A thermal-cycle fixture distinguishes equal total hot time with different cycle counts. Replacement resets only the relevant states; cleaning does not restore metal or erase a crack. A Nelson-curve screen alone cannot mint a remaining-life estimate.

### PH-16 — Separate physical harm, legal measurement procedures and reporting honesty

**Classification / priority / confidence:** Structural adjudication risk; High; high.

**Plan:** §22.1 line 5630 and INV-HSE-01 line 5841 forbid reward/KPI use of reported values and rely on truth plus a divergence verdict. The plan correctly wants to prevent hiding physical emissions by manipulating reports.

**Why a richer distinction is needed:** A legally required reported quantity can be a prescribed estimator, measurement procedure, averaging rule or substitute-data calculation. An honest report can differ from inaccessible physical truth. Penalizing all divergence as misconduct would reward impossible knowledge. Conversely, a method-compliant report does not erase physical harm. These are distinct axes.

**Proposed revision:** Score physical harm/consequences on sealed physical truth; score reporting quality on the governing procedure, evidence available at the deadline, completeness, timeliness and honest uncertainty; represent enforcement outcomes under their stated adjudication/observation process. Keep reported values unable to rewrite physical truth. Do not label a model-vs-reality residual “false reporting” unless the simulated actor's action/evidence establishes that.

**Acceptance:** An unbiased noisy measurement, a correctly applied mandatory substitute-data rule, a knowingly falsified result, an omitted sample and a true unmeasured exceedance must produce different reporting verdicts while preserving the same underlying physical release. The measurement-method edition and reporting deadline are part of the fixture.

### PH-17 — Extend existing nonanticipativity and executable-plan checks to Slate's full horizon

**Classification / priority / confidence:** Structural scope risk; High; high.

**Plan:** §26.2 lines 6824–6827 describes multiperiod terminal values and two-stage crude/operations recourse. The plan already has an explicit information-key/nonanticipativity contract for Capital in §32.3, around lines 8640 and 8728. §26.6 has strong independent LP/dual checking.

**Proposed revision:** Reuse the existing information filtration for every operational scenario tree: actions at time t can depend only on observations available by t, including real laboratory delay and endogenous test purchases. Restrict two-stage recourse to cases in which its revelation assumption is actually intended. Add an execution projection certificate that relates the continuous/canonical optimizer solution to integer material transfers, batches, tank levels and event timing, with feasibility rechecked after projection.

**Why it matters:** A numerically exact certificate proves the stated optimization problem, not that its recourse knows only available information or that a rounded batch schedule can execute. A monthly plan that chooses early operations after seeing late prices/lab results can be mathematically optimal and operationally clairvoyant.

**Acceptance:** Two scenarios with identical observation histories must have identical actions until their histories diverge. Buying a test changes the permitted information tree only after result release. A continuous feasible plan whose discrete transfer projection overfills a tank must fail execution qualification. Existing nonanticipativity and plan-checker work should be shared, not duplicated.

### PH-18 — Qualify terminal inventory value as a continuation model

**Classification / priority / confidence:** Structural economic-model risk; Medium–High; high.

**Plan:** §26.2 lines 6824–6825 uses the LP's own marginal values for terminal inventory, claiming consistency with §37's terminal policy.

**Why a scalar dual is not enough:** A shadow price is a local directional value. It is not necessarily the realizable value of a large terminal stock change, especially with future tank capacity, quality constraints, market saturation, shipping limits and nonconvex starts. It can encourage a horizon-end accumulation that the tail policy cannot actually monetize.

**Proposed revision:** Bind terminal value to a feasible continuation/settlement model with inventory-dependent capacity and quality constraints; a piecewise concave value function or certified terminal set can preserve speed. Use local duals as a linearization with an admitted trust region. Require the planning terminal model and evaluator close policy to share a declared bridge and report any remaining mismatch.

**Acceptance:** Increasing terminal inventory beyond outlet capacity cannot retain the same positive marginal price indefinitely. A stock of off-spec material must carry its feasible reblend/disposal costs. Extending the horizon should not create a large artificial jump in an otherwise unchanged action's value.

### Numerical and process-kernel contract repairs

The following are smaller than the structural revisions but deserve explicit unit-domain tests. They are not grounds for replacing the planned physics with generic black boxes.

### PH-19 — Kremser's removable singularity

**Plan:** §16.7 line 3983: absorbed fraction (A^(N+1) − A)/(A^(N+1) − 1).

**Finding:** At A = 1 the expression is 0/0, although the physical limit is N/(N+1). This is a confirmed mathematical edge case, not an unsupported model region. Large N or A also risks overflow/cancellation.

**Change/test:** Implement a stable log/expm1 or equivalent formulation with explicit A→1, A→0 and large-A limits; define N and zero-flow cases. For N = 5, A = 1 must give 5/6, with smooth nearby behavior and fractions in [0,1].

### PH-20 — FI draw roots need endpoint and feasibility cases

**Plan:** §16.5 lines 3905–3916 promises a bracketed solve in at most 40 iterations to 1e−12 and uses L/D in a saturation function.

**Finding:** D = 0 or D = total feed requires an infinite logistic intercept; there is no finite root. D = 0 also makes L/D undefined. Excessive pumparound duty can make the proposed L negative, yielding a negative FI. The tolerance lacks an explicit residual scale.

**Change/test:** Handle empty/zero/full draws algebraically, enforce feasible reflux/duty bounds before solving, state dimensional absolute/relative tolerances and distinguish infeasible targets from work exhaustion. Test empty feed, a one-bin feed, endpoint draws, extremely sharp FI and a duty that would make L < 0. Do not silently clip the physics while certifying the requested action.

### PH-21 — Couple FCC coke, kinetics and heat balance

**Plan:** §13.3 lines 2374–2397 fixes coke from heat balance and renormalizes gas/liquid yields; §17.3 also supplies a kinetic FCC ladder.

**Finding:** This is a structural risk: a coke yield independently demanded by the heat balance may conflict with the coke yield admitted by the kinetic conversion/residence-time state. Renormalization can preserve atoms while invalidating calibrated product selectivity.

**Change/test:** Solve a coupled reactor–regenerator balance for conversion, catalyst circulation, coke, air/combustion and temperatures; declare which variables are controls and which are solved. A reduced L1 surrogate must be fitted to feasible coupled states. Reject a requested duty/conversion pair with no admissible coupled solution. Verify that changing carbon-normalization order cannot manufacture additional valuable liquid while coke is fixed.

### PH-22 — Bound fouling state and define cleaning/removal behavior

**Plan:** §21.5 lines 5316–5319 gives a deposition-minus-removal derivative.

**Finding:** The law may be negative below its threshold. Without an explicit clean-surface boundary it can integrate R_f below zero and create heat transfer better than the clean reference. The text says “no net fouling” but does not encode the boundary behavior.

**Change/test:** Specify a nonnegative state or a separately calibrated roughness/clean-reference model, complementarity at zero, removal dependence and repair/cleaning transitions. Integrating a clean exchanger indefinitely below threshold must not produce negative fouling resistance. A fouled exchanger may clean down to the admitted floor.

### PH-23 — Make absorber capacity and equilibrium slip one coupled balance

**Plan:** §18.5 around line 4476 separately sets absorbed acid gas from amine loading change and treated-gas H2S using a maximum of equilibrium and Kremser slip.

**Finding:** Two independent assignments can demand inconsistent uptake; the equilibrium floor may even exceed inlet concentration under an unsuitable solvent state, in which case desorption rather than absorption is possible.

**Change/test:** Solve the uptake, solvent loading and outlet gas together, with explicit desorption and component bounds. At the admitted L2 aqueous level, include charge/speciation constraints rather than treating ionic material as independent neutral gases. Test saturated solvent, zero acid-gas feed, insufficient circulation, and a hot rich-solvent condition. An inconsistent capacity/slip pair must not be “closed” by hiding acid gas in a sink.

### PH-24 — Distinguish deterministic proof bounds from sampling uncertainty

**Plan:** §26.4 lines 6873–6875 separates optimization, SAA sampling and calibration gaps. This is good. SolverClaim lines 6835–6839 uses monetary lower/upper bounds.

**Finding:** The type system must preserve the distinction through serialization and user-facing summaries. A statistical confidence interval for a population quantity is not an independently verified deterministic upper bound on a fixed LP, and a feasible-plan value is not a population optimum.

**Change/test:** Bind every bound to problem digest, objective direction, feasible-set semantics, conditioning information, units, uncertainty kind and coverage law. Demonstrate that an SAA interval cannot satisfy INV-PLAN-01's deterministic optimality-bound requirement accidentally. Include scenario-law shift and negative-objective fixtures so gap normalizations remain meaningful.

### PH-25 — Handle unbounded interval expressions symbolically in the dual checker

**Plan:** §26.6 proposes independent bound verification, including residual corrections over variable bounds.

**Upstream evidence:** fs-ivl explicitly defines zero times infinity as a whole-line enclosure, and division through zero similarly returns a whole enclosure. Those are conservative arithmetic semantics.

**Change/test:** Eliminate exactly zero coefficients analytically before evaluating products with infinite endpoints; for uncertain signs or genuinely unbounded residual corrections, return “no finite certified bound.” Do not replace an interval by its midpoint or treat WHOLE as zero. The exact-rational/dyadic route remains appropriate for a strong C0 certificate. Test a valid zero reduced cost on an unbounded variable, an arbitrarily small nonzero reduced cost, and a sign-indeterminate enclosure. This is an integration requirement, not evidence that fs-ivl is defective.

### Sim-to-real lineage and deployment learning

### PH-26 — Share the canonical sim-to-real transfer contract

C01 supplies the canonical revision for this issue. Keep simulated observations permanently synthetic, but give a simulation-trained artifact an explicit route to produce a newly qualified real-site forecast through held-out site validation. Apply the same SubjectWorld, training-lineage and ValidationScope definitions in §§24, 51 and 55. A fully synthetic calibrate-down experiment does not itself require real-site admission. The acceptance cases are in C01 and A09.

### Related expansion tracks

The physics additions are consolidated in A02–A07, A09 and A12: experiment design, virtual tests, process synthesis, adversarial physics, decision-sensitive model fidelity, qualified transfer and utility resilience. Current FrankenSim partial-molar calorics provide a concrete integration opportunity, documented in the repository evidence table.

### Proposed implementation order

Before the M0 stream/schema freeze: PH-01 through PH-04, the species/reaction distinction, and method-specific property identities. These determine what every downstream receipt means.

Before the first scored process-planning battery: PH-05 through PH-10, PH-13, PH-17 and the numerical boundary fixtures. These determine whether a policy's success reflects the intended physics and information.

Before quantitative reconciliation, integrity or pilot claims: PH-11, PH-12, PH-14 through PH-16, PH-18 and PH-26. These determine which claims can be defended from the available measurements and model scope.

The upstream-readmission gate should include the now-available partial-caloric functionality, but no implementation should silently change its pin during this review.

### Existing safeguards that should be preserved

This review does **not** recommend re-adding features already present. In particular:

- §14.11 already fixes independently rounded parent/subaccount violations through hierarchical categories.
- §55 already rejects mismatched enthalpy bases and tests double Péneloux subtraction.
- §24.7 already uses joint cross-time/channel covariance, nuisance directions, parameter scaling and properly registered sequential detection tests.
- §25.6 already corrects rare-event likelihood weights for at-risk intervals, censoring and repair semantics.
- §27.4 already fixes rank-based gross-error degrees of freedom and raw-meter minimum-detectable-bias calculations.
- Capital already has a nonanticipativity contract; Slate should reuse it.
- Variable lumps are already prohibited from becoming Gibbs species by R-ST-5; the earlier schema must conform to that ruling.
- Biogenic carbon, CoA generation binding, VDU entrainment carriers, ethanol blending-domain limits and several trace-account issues already have explicit design corrections. Any further recommendation must target their implementation or scope, not claim they were forgotten.

### Physics source notes

Primary public sources:

- NIST, formation enthalpy: https://wtt-pro.nist.gov/wtt-pro/help/properties/enthalpy_form.html
- IAPWS, IF97 release: https://iapws.org/public/documents/UWTF-/IF97-Rev.pdf
- ASTM D4737-21 public scope: https://store.astm.org/standards/d4737
- ASTM D5191-22 public scope: https://store.astm.org/standards/d5191

Immutable GitHub source links:

- https://github.com/Dicklesworthstone/frankensim/blob/986403454878a41ae315d4b88664c863264c00d8/crates/fs-thermochem/src/eos/peng_robinson/partial_caloric.rs
- https://github.com/Dicklesworthstone/frankensim/blob/986403454878a41ae315d4b88664c863264c00d8/crates/fs-thermochem/src/eos/peng_robinson.rs
- https://github.com/Dicklesworthstone/frankensim/blob/986403454878a41ae315d4b88664c863264c00d8/crates/fs-ivl/CONTRACT.md
- https://github.com/Dicklesworthstone/franken_chemistry/blob/e397f7ec45a36a66f9d960ab9896b151fa48e0d8/README.md

Calculations actually executed in Python during this audit: the large-integer apportionment counterexample; the 2/year probability conversion; the daily-versus-quarter shared-inventory covariance example; and the Kremser A = 1 limit. These are small analytic checks, not tests of FORL or upstream executable implementations.

## 3. Commercial economics, finance, regulation and public data

This chapter covers §§28–33, §§48–52, §70 and Appendices A–E and I–K, with targeted cross-section checks. Critical/High/Medium describe consequences of implementing the written rule; confidence and existing safeguards are stated separately. Official fact checks are specific, not a blanket verification of the source catalogue.

### What should be preserved

The public archetype versus private site distinction is explicit and valuable; it is not missing. The plan labels inferred runs and synthetic site state, protects public outputs, preserves vintage metadata, and separates observed public records from inferred event status. The revealed-slate check already includes capacity, ownership/licence/OFAC, transport, joint baselines, headroom filtering, a precompiled cutoff, separate intermediates, and a domestic arm. Capital recourse already has nonanticipativity and information-history checks. The RIN LP already handles nested obligations and D7 assignment correctly. The independent accounting oracle correctly recognizes that shadow-versus-FA agreement can share a bug. The problem is that one of its fixed expected answers is underdetermined. The accounting FIFO/LIFO covenant example already contains the important qualification that contract EBITDA definitions differ. The prior-art section already bounds its novelty claim to a declared search and should keep that discipline.

### Findings requiring substantive changes

### CD-01 — EIA-814 imports are not same-month refinery charge

**Severity / confidence:** Critical / demonstrated from the survey definition and a stock-flow counterexample.

**Location and existing claim:** §51.4, lines 13711–13721. The compiler sets domestic crude to `runs − imports`, calls EIA-814 volumes “imported crude processed,” and imposes `m[i,t] ≤ x[i,t]` because “imports cannot exceed runs.” This is then used in the public reconciliation test and CVC archetype construction.

**Why this is wrong:** The official historic draft of the EIA-814 instructions dates imports by customs entry; the current survey description and FAQ confirm this is an imports survey, allow processing information to be revised, and distinguish receipts/inventory from later classification or processing. Current EIA explanatory notes explicitly include crude imported for SPR storage. A refinery can import 1 million barrels during a turnaround, charge no crude, and increase inventory by 1 million barrels. Conversely it can run imported barrels from last month's inventory while reporting no current imports. Imports can exceed runs without any defect. The company-level public file also excludes estimates included in aggregate EIA tables; forcing those two populations to sum exactly can create false site allocations. The exact current customs-date instruction PDF was not retrievable, so that detail should retain its historic-draft source qualification; the imports-versus-charge distinction does not depend on that precise timing convention. [S1–S3]

**Proposed replacement:** Rename the observation `ImportedReceiptsByCustomsMonth`. Introduce an explicit stock-flow observation model, for example `I_end = I_begin + imported_receipts + domestic_receipts + transfers_in − crude_charge − transfers_out − losses`, with appropriate timing and site/processor mapping uncertainty. Model the lag from customs entry to site receipt and charge. Infer beginning inventories and transfer paths with bounds where unavailable. Reconcile EIA company lines and aggregate totals through a discrepancy term tied to EIA's published estimation/coverage rules. The public compiler should produce a set or posterior of feasible slates and inventories, never enforce imports as a charge lower bound. Domestic crude quality becomes a joint inferred balance, not a mechanically subtracted remainder.

**Acceptance test:** A planned shutdown month with positive imports and zero charge remains feasible and increases stock. A later no-import month can charge previously imported stock. An aggregate total exceeding company-file totals by a known estimation adjustment is represented as a coverage residual, not allocated to arbitrary sites. Units distinguish monthly quantities from daily average rates, including calendar-day conversion.

### CD-02 — A conservative first-release lag does not reconstruct the vintage of revised data

**Severity / confidence:** Critical / logical counterexample.

**Location and existing claim:** §49.6, lines 13146–13156. Uncaptured historical vintages get `available = valid_period_end + lag_upper`; the text claims this “fails closed” because data become visible only later than they truly were.

**Why this is wrong:** The rule dates the period's first publication, not the downloaded value. A 2026 file may revise a 2017 observation using a 2019 benchmark or backfill. Labeling its latest value as available six weeks after the 2017 month exposes future information. EIA's current company-import page explicitly labels its historical downloads as including final revisions, and its current FAQ requires revised data and revised processing descriptors in specified cases. [S1a] A file's current `Last-Modified` is also not necessarily a trustworthy release timestamp for each historic value. A calendar can tell us when a release normally occurred; it cannot prove what that release contained.

**Proposed replacement:** Separate `PayloadVintage` from `ObservationPeriod` and store evidence of the availability of the exact payload. A confirmatory as-known historical read requires a captured or independently archived release with verifiable provenance, or an explicit bounded-value reconstruction whose uncertainty includes subsequent revisions. Unproven reconstructed latest values are admitted to exploratory retrospective analysis with a `ReconstructedLatest` label, not to an as-known confirmation gate. Store an availability interval and evidence basis; do not replace an unknown timestamp with a falsely precise one. Declare whether a replay represents information publicly available at the time or information actually recorded by this system; §9 and §49 must use the same selection mode.

**Acceptance test:** A value initially published as 100 in 2017 and revised to 80 in 2019 must resolve to 100 for a 2017 decision when the vintage exists, and to unavailable/reconstructed uncertainty when it does not. A release-calendar estimate may never admit the 2019 value in 2017. Holiday shifts, embargo times, corrected release files, and unchanged-content republishing have distinct fixtures.

### CD-03 — “Internal calibration only” is a restriction, not an affirmative permission

**Severity / confidence:** Critical / direct contradiction with a primary licence.

**Location and existing claim:** §49.3, lines 13005–13012, plus §7, §28.4, §48.11 and the catalogue. Everything not open, including unknown terms, Petrinex, vendor data, and non-commercial products, becomes `TierCInternalCalibrationOnly` and may enter internal fits. The plan itself says commercial Petrinex use needs consent (§48, line 12688).

**Why this is wrong:** “We will not redistribute it” does not grant the right to use, store, fit, or use commercially. Petrinex's official terms distinguish non-commercial permission from commercial use, storage, and transmission requiring prior consent. [S4] A commercial internal calibration can violate a non-commercial restriction even if no bytes leave a tenant. Unknown terms are not an internal-use grant. Statutory access restrictions, contractual use restrictions, copyright, share-alike obligations, and tenant confidentiality are different dimensions.

**Proposed replacement:** Retain the strong monotone `RightsLabel`, but add an affirmative, scoped `UseGrant`: grantee/tenant, source artifact and vintage, permitted actions (`Fetch`, `Retain`, `Analyze`, `Fit`, `RedistributeRaw`, `RedistributeDerived`), purpose (`Commercial`, `Research`, etc.), time/territory, conditions, and authority/evidence. Compute an action-specific decision. `InternalOnly` is an output restriction attached to a grant; `UnknownUseRights` permits only the explicitly supported operations. A non-commercial grant permits fitting only for a qualifying purpose. Do not globally taint uncopyrightable factual tuples as if every derivative is necessarily protected; represent legal basis and artifact type precisely.

**Acceptance test:** The same Petrinex input passes an authorized non-commercial analysis and refuses a commercial fit absent consent; an explicit commercial grant admits it. A source allowing reading but forbidding model training does not inherit fit permission. A grant for one tenant cannot be borrowed by another. A change in a website footer does not retrospectively revoke an irrevocable valid grant without an actual legal basis.

### CD-04 — The primary economic objective should retain legitimate inventory, credit, forecasting, and tax value

**Severity / confidence:** Critical / objective counterexample; coordinated with the gym audit.

**Location and existing claim:** §31.1 line 8327; §31.3 lines 8389–8391; §31.5 lines 8436–8441; §30.4 lines 8199–8204; §32.1 line 8594; §37.8. Cash tax is always outside skill. RIN prices are made flat in discounted terms, and predictable balance drift is called a world defect. Inventory and credit exposure P&L are removed from skill.

**Why this matters:** A refiner can create real value by buying crude before a predictable seasonal constraint, storing product when expected future scarcity exceeds carrying cost, retiring or banking credits under known rules, choosing an economically valuable hedge, and preserving tax deferral without violating mandates. These decisions intentionally change exposure. Removing every resulting price term can erase their value. Commodity spot prices need not be martingales under the physical probability measure: storage, convenience yield, seasonality, non-tradable constraints, and risk premia matter. A predictable price change alone is not executable arbitrage. Conversely, a policy can take more risk and win once without being better; paired finite-sample luck requires attribution and statistical treatment, not deletion of all exposure value.

**Proposed replacement:** Specify the owner objective as expected discounted after-tax distributable cash flow or parent-equity value, subject to explicit safety, compliance, liquidity, and exposure constraints. Maintain a separate pre-tax operating-value view where useful. Publish exposure, luck, price-forecasting, storage, operational, financing, and tax decomposition as diagnostics. Test skill using frozen conditional forecasts, innovations, matched action/forecast ablations, and out-of-sample comparisons. The martingale condition belongs to specified tradable discounted prices under an appropriate pricing measure, not every physical price process under the world generator. Flat RIN prices can remain an explicitly simplified development fixture, with the treasury-value claims scoped accordingly; they should not define correct economic behavior.

**Acceptance test:** A known seasonal storage opportunity whose expected benefit exceeds financing and losses can earn value within mandate. A zero-information enlarged speculative exposure has zero expected advantage after the correct benchmark and fails if limits are breached. A tax-LIFO election with identical physical operations changes after-tax owner value but not pre-tax physical margin. A mandated hedge may reduce expected cash flow while improving the declared risk objective.

### CD-05 — RIN incidence has both a double-counting contradiction and a units/functional-form error

**Severity / confidence:** Critical / algebraic and cash-flow proof.

**Location and existing claim:** §28.11 lines 7704–7705; §30.1 line 8019; §30.4 lines 8163–8189. The plan says subtracting RVO from a crack fitted to RIN-inclusive wholesale prices double-counts. It subsequently correctly says to subtract the full RVO because prices carry a pass-through component. It also writes `x = theta + pi * RVOcost / S + epsilon`, where `x = ln(P/S)` and `pi` is treated as dollar pass-through.

**Why this is wrong:** A gross sales price is revenue. RVO is an actual expense. If a $100 gross price embeds a $10 passed-through compliance cost, the net before other costs is $90; omitting the expense would overstate value. The double-count is adding another pass-through uplift to a gross-price process already fitted with that uplift. In the log expression, `P = S exp(theta + pi*C/S + epsilon)`, so `dP/dC = pi*P/S`, not `pi`. “Full pass-through” with `pi=1` is not dollar-for-dollar unless `P/S=1` at that point, and it is nonlinear for finite changes.

**Proposed replacement:** Declare whether each observed/calibrated price is gross of compliance incidence or stripped of it. Fit a base process and an incidence function once. A simple specification is `P_gross = P_base + pi*C`, with any lag and region/product dependence explicit; an equivalent positive-price log implementation must preserve that level identity. Compute domestic operating cash margin as gross revenue minus full actual compliance expense. Exports and non-obligated products have their actual obligation and cross-product incidence, not a blanket pass-through subtraction. Do not fit post-2010 incidence against only D6×total share if the target is a changing nested marginal obligation without explaining the approximation.

**Acceptance test:** At `pi=1`, a $1/bbl cost increase raises the modeled gross price by exactly $1 and leaves the domestic pre-other-cost margin unchanged, all else fixed. At `pi=0`, the same shock lowers net margin by $1. A gross-series calibration plus a second incidence uplift is refused. D7 allocation and the existing nested-cost negative controls are retained.

### CD-06 — Pricing-window differential has the wrong sign, and mean parity does not price contract optionality

**Severity / confidence:** High / definite sign error; optionality strengthening is high confidence.

**Location:** §29.2 `IndexAvg` lines 7781–7785; equation (29.2), line 7823; INV-MKT-06 lines 7702–7703.

**Existing claim:** Invoice price is index average plus differential, but the differential is `E[window_average] − E[reference_average]`.

**Counterexample:** If the window's expected index is $100 and the reference is $90, the proposed differential is +$10 and produces a $110 expected invoice. Equalization requires −$10. The gap doubles instead of disappearing.

**Proposed replacement:** For a declared expected-price equalization convention, `diff_window = E[reference_average | quote_information] − E[window_average | quote_information] + negotiated_basis`. Distinguish that modeling convention from a no-arbitrage derivative price; specify pricing measure/risk premium, settlement discounting, and executable quotes. Buyer selection among windows, ±10% volume tolerance, nomination timing, last-look, and cancellation rights are options. Price their exercise policy or assign negotiated premiums. The plan already includes last-look in `QuotePolicy`; connect it to settlement valuation instead of assuming a zero expected-difference test covers it.

**Acceptance test:** The 100/90 fixture gives a −10 differential and expected invoice 90. A buyer permitted to choose the lower of two independently variable prices after observing them must pay an option premium or receive contract terms that remove that free option; equal marginal means alone must not pass. A selection made before observing prices must be valued under its actual information set.

### CD-07 — The LCM known answer is underdetermined and can teach the independent oracle the wrong rule

**Severity / confidence:** High / official accounting rule plus counterexample.

**Location:** §31.3 lines 8373–8400; G-ACC-02 repeated at §66 line 16980.

**Existing claim:** A LIFO inventory carrying amount of $266M and current replacement cost of $228M imply an exact $38M LCM write-down; the independent reference script must reproduce it.

**Why this is wrong:** Under the retained LIFO lower-of-cost-or-market rule, market uses replacement cost subject to an NRV ceiling and an NRV-minus-normal-profit floor. The fixture supplies neither NRV nor normal profit. FASB explicitly preserves a no-loss case where cost will be recovered with a normal profit despite lower replacement costs. [S5] At 3.8 million barrels and cost $70/bbl, replacement $60, NRV $75, normal profit $5, market is floored at $70 and the write-down is zero. With NRV $55 and normal profit $5, market is capped at $55 and the write-down is $57M. The intended $38M can be valid if the fixture supplies bounds containing $60, but it is not derived from the present inputs.

**Proposed replacement:** Add the complete LCM policy and fixture inputs, including valuation grouping, replacement cost, NRV, normal profit, and treatment of prior write-downs. Preserve the $38M case with explicitly chosen compatible bounds, plus ceiling/floor cases. Replace “NRV applied to a LIFO pool” as a blanket planted error with a precisely wrong application: NRV is relevant to LCM's bounds even though direct LCNRV is a different policy. Keep tax-LIFO valuation and book valuation separate.

**Acceptance test:** Independent results for replacement-inside-bounds, floor-binding, ceiling-binding, prior impairment, and tax-book divergence; the 0/$38M/$57M cases above are distinct. FA/shadow agreement cannot substitute for the policy oracle. Rounded display of the index must not enter exact calculations (`85/70`, not displayed `1.2143`).

### CD-08 — A 40% outside minority interest makes transfer pricing relevant to parent value

**Severity / confidence:** High / arithmetic proof.

**Location:** §33.2 INV-ACC-05, lines 8810–8813; `PerShareNav` in §32; LogisticsJV/equity-method discussion in §32.4.

**Existing claim:** Transfers, including tariffs paid to a 60%-owned LogisticsMLP, change the minority share but “never company value.”

**Why this is wrong:** Consolidated enterprise-wide cash before allocations can be unchanged while parent shareholders lose value. If wholly owned RefCo pays $10M more to a 60%-owned MLP, the parent loses $10M at RefCo and recovers only $6M through its MLP interest: −$4M to parent shareholders and +$4M to outside holders. Taxes, covenants, restricted cash, and contractual distribution waterfalls can create additional effects. Consolidation elimination is an accounting presentation rule, not proof of economic neutrality for every stakeholder.

**Proposed replacement:** Distinguish consolidated economic resources, consolidated accounting earnings, and parent-attributable equity value. Define the objective's beneficiary. Model equity rights, minority claims, tax, debt priority, and distributions. Transfer pricing between wholly owned entities can be neutral under explicitly stated tax/friction assumptions; transfers across ownership boundaries need attribution. State the control/VIE/consolidation policy; 60% ownership alone is not a complete accounting classification rule.

**Acceptance test:** The $10M transfer produces unchanged total pre-tax group resources, −$4M parent value and +$4M NCI value. A corresponding wholly owned test is neutral absent tax/frictions. A cash-trapped subsidiary does not provide freely available parent liquidity.

### CD-09 — Sanctions clearance must be a transaction-and-ownership decision, not list membership alone

**Severity / confidence:** High / primary OFAC examples.

**Location:** §30.7, lines 8269–8283. `ScreenResult` contains list edition, subject, Clear/Hit/Unknown, and a timestamp. Its `Clear` state admits offers/contracts.

**Why insufficient:** An unlisted entity may be blocked through ownership. OFAC aggregates qualifying interests of blocked persons and applies its indirect-ownership rule recursively; it is not simply multiplication of ownership percentages down a path. A blocked person owning 50% of A, where A owns 50% of B, makes B blocked under OFAC's example despite a naive economic look-through percentage of 25%. [S6] A list hit may also be covered by a transaction-specific authorization; a clear list result does not establish that a particular origin, service, payment, counterparty, or trade is lawful.

**Proposed replacement:** Keep list matching as one evidence component. Add `TransactionEligibility` evaluated over dated beneficial ownership/control evidence, involved parties and agents, origin, vessel, route, services, applicable programs, licences and their conditions/expiry, and the actual transaction. Return `PermittedUnderGrant`, `Prohibited`, or `Unresolved` with an explainable proof. Re-screen at contract execution, nomination, loading, discharge, payment, and relevant rule changes as the contract requires. Preserve fail-closed unresolved handling, but allow valid specific/general licences to be represented instead of treating all hits as impossible forever.

**Acceptance test:** OFAC's direct aggregate and recursive indirect-ownership examples; an unlisted blocked entity; a valid licensed transaction with conditions; expired licence; different sanctions programs' aggregation; and a contract valid at signing but prohibited before a later performance event.

### CD-10 — The universal Contract struct incorrectly imposes physical title/window fields on every instrument

**Severity / confidence:** High / schema contradiction; Incoterms point verified.

**Location:** §29.2, lines 7762–7796. All contract kinds include one `TitleTerms`, quantity, quality, and pricing. Every contract must have exactly one title point, risk-transfer point, and pricing window. The title examples include `CIF discharge`. The enum includes futures, swaps, options, credit lines, LCs, exchanges, and supply-and-offtake.

**Why wrong:** A credit line has no commodity title transfer; a cash-settled swap has no physical custody; a fixed-price sale need not have an index window; an exchange has multiple linked physical legs; supply-and-offtake has repeated title movements. Incoterms allocate delivery obligations, costs and risk, and do not themselves determine title. CIF risk transfer is not generally “discharge”; conflating these can reverse responsibility for a casualty. [S7]

**Proposed replacement:** Make a common `ContractHeader` plus a tagged payload per contract family. Physical legs carry independent title-transfer conditions, risk-of-loss terms, delivery points, quantities, quality/test method, and Incoterm edition. Financial legs carry instrument-specific payoffs, exercise and settlement rules. Guarantees and credit lines carry contingent obligations. Use `PricingFormula` variants that require a window only for indexed prices. Represent all performance events in a contract state machine with default/cure/termination and linked obligations. Treat ASC 845 exchange classification as an accounting-policy decision; carrying amount is not automatically the right answer for every transaction called an exchange.

**Acceptance test:** A valid fixed-price physical sale, cash swap, option, LC, and two-leg exchange all construct without dummy title/window fields. A CIF shipment separately records risk at its specified shipment point and title under the sales contract. Loss after shipment but before discharge charges the correct bearer. An S&O unwind reconciles each ownership transfer, cash settlement and retained inventory.

### CD-11 — The clipped forward curve only enforces one inequality, not absence of executable arbitrage

**Severity / confidence:** High / explicit calendar-spread counterexample.

**Location:** §28.5 equations (28.1)/(28.7), lines 7473–7482 and 7506–7516.

**Existing claim:** `F(t,T)=min(F_SS, S+carry)` prevents riskless cash-and-carry by construction.

**Counterexample:** Spot is 100; carry to T1 is 5 and to T2 is 10; forwards are 90 and 105. Both satisfy the spot-based cap (90≤105, 105≤110). If storage from T1 to T2 can be reserved for 5, buying the T1 forward, storing and selling T2 locks in 10 profit. The pairwise spot cap does not enforce cross-maturity bounds. Conversely, price gaps above a simplified carry schedule may be economically valid when capacity, quality, access, financing, or executable volume is scarce. A private storage right legitimately earns scarcity rent.

**Proposed replacement:** Specify a tradable delivery graph over time, location, grade, currency, title and capacity rights. Price and validate executable self-financing cycles with bid/ask, quantities, storage reservations, financing and losses. Enforce cross-maturity/location consistency where arbitrage is actually feasible; do not globally erase congestion rents. Separate physical-measure dynamics from pricing-measure consistency. Clipping may remain a documented simulator approximation, but the gate must state exactly which arbitrage class it certifies. Validate the moments of the actual clipped process too; validating only `F_SS` does not validate the curve actors trade.

**Acceptance test:** The 90/105 calendar fixture is rejected when storage is available and admitted as a capacity-bound spread when it is not, with the capacity rent represented. Tests include storage saturation, losses, financing, different quality/location, and bid-ask costs. Verify projected executable cash flows, not just a pointwise inequality.

### CD-12 — Regulatory method outcomes, physical harm, and misconduct must remain separate

**Severity / confidence:** High / internal contradiction; coordinated with physics audit.

**Location:** §19 emissions lanes (line 4583 and surrounding text); §22.1 INV-HSE-01 line 5841; §30.2 and §30.7. §19 already distinguishes physical emissions from reported values calculated by a RuleEdition method. INV-HSE-01 then says no reward, mark or KPI reads a reported value, only truth and divergence.

**Why this matters:** A regulation can define compliance through a prescribed sampling/calculation method, average, record, reporting act, or action threshold. Honest compliance with that method can differ from hidden physical truth. A discrepancy alone is not false reporting. Conversely, truthful measurement does not excuse a missed required report or corrective-action deadline. The plan correctly notes that a benzene action-level exceedance is not itself a violation; extend that distinction throughout scoring.

**Proposed replacement:** Preserve three parallel outputs: physical consequence/harm, legally defined compliance under the applicable rule and measurement method, and reporting/information integrity. Evaluate method-compliance from allowed observed inputs, prescribed transformations, due dates, permitted exceptions and review acts. Evaluate deception from deliberate or rule-defined prohibited alteration/omission, not error against inaccessible truth. Physical truth still measures environmental outcome and informs model learning.

**Acceptance test:** An honest method-compliant report with unbiased measurement error does not become misconduct; a falsified low report fails integrity even if true emissions happen to be below the limit; a correctly reported action-level trigger followed by timely required action can be compliant; a missed deadline is a compliance failure even with no physical exceedance.

### CD-13 — Revealed procurement is not directly a ranking of refinery reservation values

**Severity / confidence:** High / identification issue, not a claim that the existing safeguards are absent.

**Location:** §52.2, lines 13831–13879. Primary predictor is `rank(P*_i)`; response is headroom-normalized change in heavy share of imported crude. Baselines include capacity, ownership/licence/OFAC, transport and their combination. Resampling is by site.

**Why the current pass/fail can mislead:** The reservation value of a heavy grade does not by itself predict the change in purchased share. Purchase depends on delivered offer price relative to reservation value, alternative grades, inventory, contracts, logistics, demand and a site's response to the particular shock. An expensive grade can be highly valuable physically but never purchased. A high static P* site may not have the largest incremental demand response. Customs-month imports are procurement observations, not charge slates (CD-01). Sites share owners, transport, regional shocks and a small number of events, so a site bootstrap can exaggerate effective replication.

**Proposed replacement:** Define the validation target as procurement response to a specified shock, with charge-slate validation separate. Predict a declared change in feasible economic surplus or optimal procurement share, using decision-time delivered offer costs, alternative feeds and transport/inventory constraints. Freeze a policy that maps CVC outputs to that target. Compare conditional predictive performance against sufficiently flexible preregistered baselines, not only a static ranking. Bootstrap/hold out at owner, corridor, region and event levels as warranted, and report sensitivity to the small number of independent shocks. Separate “adds public-data predictive information” from “validates causal P* accuracy.”

**Acceptance test:** A grade with high P* but an even higher delivered cost is not predicted to gain share solely because of P*. Inventory-delayed imports and parent-company reallocations are modeled. A simulated common shock across many sites does not produce the confidence interval of many independent experiments. The existing headroom, OFAC, intermediates, domestic-arm and cutoff controls remain.

### CD-14 — The archetype taxonomy misclassifies integrated fuel-and-lube sites; missing registry entries do not prove retirement

**Severity / confidence:** High / demonstrated logic error and missingness issue.

**Location:** §51.4 lines 13691–13708. First match wins: any positive lube capacity selects `SpecialtyLube` before checking coker/FCC/hydrocracker. A unit in ICR but absent from EIA-820 and NEI is dropped as retired.

**Why this fails:** A complex fuels refinery may also have a lube train. The first positive lube capacity overwrites its primary fuels configuration and economic treatment. EIA-820 reports capacity by equipment category; NEI is an emissions inventory with reporting and identifier changes. Absence from both does not establish the physical retirement of a particular ICR unit. The correct state can be unobserved, merged, renamed, out of scope, or genuinely retired.

**Proposed replacement:** Compile an orthogonal capability vector and product portfolio, then derive descriptive archetype tags. Use a dominant-purpose classification only with explicit thresholds and a mixed fuels/specialty variant; the physical unit graph remains authoritative. Represent `PresenceEvidence` and `LifecycleState` separately. Require dated positive retirement evidence to mark retired; otherwise preserve an uncertain unit-presence scenario with conservative constraints. Use a union of contemporaneous historical census vintages for hindcasts, not only survivors in the present census; the plan's specific closed-site cases are useful but are not a full census construction rule.

**Acceptance test:** A coking fuels refinery with a small lube unit retains its coker/FCC capability and mixed product economics. An ICR unit disappearing due to identifier changes is not silently retired. A 2005 hindcast can include a refinery closed before the current seed census and excludes later commissioned capacity.

### CD-15 — Market time-step and regime coupling laws need a complete probability contract

**Severity / confidence:** Medium / specification gap with concrete consequences.

**Location:** §28.5 lines 7484–7490; FactorSpec/RegimeChain lines 7658–7667.

**Existing statement:** Product ratios use an exact OU update with month-dependent seasonal mean, each factor family has a monthly transition matrix, and a 5×5 matrix supplies conditional transition tilts.

**Issue:** The quoted OU formula is exact only for coefficients/mean fixed over the interval. A step crossing a month or regime boundary needs integration/splitting. Arbitrary discrete monthly transition matrices do not necessarily admit a continuous-time generator; taking a matrix logarithm and scaling can yield invalid transition probabilities. Conditional pairwise tilts do not uniquely define a normalized joint law and can produce update-order dependence.

**Proposed replacement:** Declare either a discrete monthly joint transition event with day-level state held between events, or a continuous-time generator whose exponential defines all intervals. Specify a normalized joint coupling law and canonical event clock. Split the OU evolution at parameter changes, or integrate the time-dependent mean exactly. Restrict 'stationary by construction' to a stable invariant joint/periodic law; twelve seasonal means imply cyclostationary behavior, and coupling/regime switching requires explicit stability conditions.

**Acceptance test:** The same interval evolved in one admissible step or split at declared calendar/regime boundaries has the stated matching distribution and deterministic random-index semantics. Family enumeration order does not change the joint distribution. Invalid/non-embeddable transition inputs are refused or handled by the declared discrete law, not silently repaired.

### CD-16 — Treasury must test event-time liquidity, not just end-of-day solvency

**Severity / confidence:** Medium-to-high / executable timing counterexample.

**Location:** §31.5 line 8446; §31.6 lines 8452–8455. Variation margin moves daily; available credit plus cash is checked at every Day-clock step.

**Why this matters:** A $20M morning margin call cannot be met by a $20M customer receipt arriving that evening unless a valid intraday credit facility bridges it. End-of-day positive cash does not prevent default. The same issue arises with LCs, settlement cutoffs, collateral release, account segregation and cash trapped in subsidiaries.

**Proposed replacement:** Create dated cash/eligible-collateral obligations and perform a liquidity waterfall at each payment, margin, settlement and financing event. Day-level summaries remain reporting outputs. Model committed versus uncommitted credit, eligibility/reserves, haircut and release delays, permitted netting, legal entity and currency. Scope a simplified daily fixture explicitly if used at an early milestone.

**Acceptance test:** A morning payment followed by a late receipt fails without a bridge and passes with an executable committed bridge. Netting requires the relevant agreement and matching settlement timing. Cash in a nonfungible legal entity/currency does not automatically cover the obligation.

### CD-17 — Regulatory editions need composable applicability and legal provenance, not one flat scalar winner

**Severity / confidence:** Medium / capability strengthening, not an assertion that applicability is wholly absent.

**Location:** §30.2 lines 8032–8059. Applicability, averaging, triggers and deadlines are already present, but `edition_at(program,jurisdiction,param,valid_at,known_at)` returns exactly one governing edition, and the edition status is Proposed/Final/Stayed/Vacated/Superseded.

**Issue:** A requirement may depend on facility construction/modification date, product destination and use, a permit-specific limit, grandfathering, legal entity, exemptions, a court order with limited scope, and overlapping federal/state obligations. One numeric value with one effective timestamp cannot encode all of that. A stayed rule may have different fallbacks for different subjects. A current rule may require a historical-method calculation without rewriting what was knowable at the past decision.

**Proposed replacement:** Keep one resolved rule version per fully specified legal proposition, but add a typed rule-evaluation context and a precedence/composition graph. Resolve the set of active obligations and their dependencies, exemptions and authorizations, each with source paragraph and version. Distinguish publication, enactment/finalization, effective date, compliance date, applicability date and judicial/administrative status. Reuse existing `LimitSpec` averaging and deadline machinery rather than replacing it.

**Acceptance test:** Two sites in the same jurisdiction and month with different commissioning dates receive the correct different requirements; a court stay limited to a class does not disable all obligations; overlapping state/federal rules both apply; a new retroactive credit changes a later restatement without changing earlier actor knowledge.

### CD-18 — Public disclosure suppression has a deliberately narrow threat model that should be explicit and tested

**Severity / confidence:** Medium / formal limitation.

**Location:** §52.5 line 14079. The exact rational row-space and bounded-LP check covers FORL releases and relayed aggregates for the same period and series. This is substantially stronger than a pairwise rule and should be retained.

**Remaining issue:** Same-series/same-period checks do not cover cross-series identities, overlapping time windows, ratios, known capacities, or outside information beyond the supplied bounds. For example, publishing total output and every component except one can disclose the missing component across series; overlapping rolling periods can disclose a narrow period. A continuous LP is a relaxation for integer/count data and may miss disclosures implied by integrality. Three named sites alone is not a general privacy guarantee. Agency relays may already reveal a cell; that fact should be distinct from an incremental disclosure introduced by FORL.

**Proposed replacement:** Define the protected facts, attacker knowledge and authorized release classes. Add identities and temporal overlaps to a release dependency graph, with exact/interval inference checks where protection is promised. For counts, explicitly decide whether integer-domain inference is in scope. If only linear continuous same-series protection is promised, name that boundary rather than imply general nondisclosure. Keep aggregate publication useful by separating public already-disclosed facts from protected inferred facts. Avoid making a general-purpose exact simplex implementation a hidden M0 prerequisite unless its bounded domain and consumer justify it; a small auditable certificate checker or shared numerical substrate may be a cleaner boundary.

**Acceptance test:** Cross-component, stock-flow, and overlapping-window fixtures; an already-public agency cell; and an integer count case. Tests state which attacks are covered and which releases require broader review. The current multiway same-series protection and liveness controls remain mandatory.

### CD-19 — Event corroboration must distinguish independent observations, duplicate provenance, and sustained sources

**Severity / confidence:** Medium / grouping counterexample.

**Location:** §52.5 lines 14065–14073. A record joins a cluster if within 750m of site coordinates and six hours of the previous record; `source_count` is displayed.

**Issue:** Records recurring every five hours can create one indefinitely long cluster. Three feeds may relay the same regulator event or satellite acquisition, so source count is not independent corroboration. Thermal detections at a refinery need not identify an outage or even a new flare episode. The plan correctly bars inferred unit status; preserve that safeguard.

**Proposed replacement:** Record observation lineage/acquisition IDs and deduplicate copies before counting independent evidence. Separate maximum adjacent gap from maximum cluster span, and give sustained sources explicit episode rules. Use site polygons and sensor uncertainty where available rather than relying on a single point/radius for every refinery. Include observation opportunities and missing coverage when any downstream forecast uses detection frequency. Label counts as feeds, unique events, or independent acquisitions precisely.

**Acceptance test:** A week of five-hourly detections cannot silently become a single short event; mirrored agency reports count as one underlying observation; clouds/no overpass are not zero emissions; records from adjacent facilities retain ambiguous attribution where geometry cannot distinguish them.

### CD-20 — The FA bridge must state what its cryptographic evidence actually proves

**Severity / confidence:** Medium-to-high / verified upstream behavior; the bridge must also satisfy §62.6.

**Location:** §31.10 lines 8506–8520, with §62.6 cross-reference. Monthly detail is Merkle-folded and `source_digest` is the slice MMR root.

**Verified upstream:** At commit `f32c64a610fc1a3ab19f950d4f98057927ee29f9`, `crates/fa-journal/src/external_subledger.rs` checks 1–128 detail rows, 2–32 gross summary legs, 8192-byte bound, positive native amounts, unique increasing `source_digest` within a batch, and exact gross folding by account/unit/dimensions/side. Its documentation explicitly does not claim that the source supplied every transaction. [G1]

**Revision:** Clarify that increasing digests mean canonical within-batch sorting, not chronological hash monotonicity. A digest of monthly underlying detail is an opaque commitment to FA, not proof that its valuation or source completeness is correct. Retain a checkable FORL source-to-summary certificate and a manifest covering all expected slices/partitions, totals, reversals and revisions. If multiple summary detail rows share a slice root, their row digests must be domain-separated by account/unit/side/dimensions and source identity; passing the same root into multiple rows fails FA uniqueness. Preserve gross debit/credit columns and legal-entity dimensions; do not net them away before FA checks them.

**Acceptance test:** Missing slice, duplicated slice, changed signed mapping, side-netting, duplicate root, dimension omission, and stale retry must each be detected at the appropriate layer. A perfectly valid FA batch built from intentionally incomplete source data must be labeled incomplete, not called a certified full month. Canonical row reordering preserves intended meaning while unsorted wire data refuses.

### CD-21 — A single-unit historical disaster is not a known zero-effect regional negative control

**Severity / confidence:** Medium / identification risk, already partly flagged [U] by the plan.

**Location:** §52.3 line 13903; G-VV-RGV-02 line 16526. Texas City 2005 is a negative control for PADD3 utilization/price response, expected near nil; an exaggerated PADD spike is a planted defect.

**Issue:** A single unit event can cause wider refinery shutdown, delayed restart, market expectations or correlated regional effects. “Small expected aggregate signal” differs from “known zero causal effect.” Selecting the expected response from the same historical window later used for evaluation can bias the control. The text already marks the magnitude [U]; the proposed revision is to resolve the estimand rather than harden an assumed zero into a gate.

**Proposed replacement:** Register separate controls for mechanical scaling and causal inference. For mechanical scaling, create a seeded isolated-unit shock with known capacity and no spillovers; the resulting upper bound follows from the model. For historical controls, use unaffected regions/products/time windows with declared exposure assumptions, and test a broad signed response band rather than a presumed zero. Preserve Texas City as a rich startup/safety hindcast regardless of the aggregate effect.

**Acceptance test:** The synthetic control has a provable bound; the real-event test does not reject a historically supported whole-refinery response solely because the initiating equipment was one unit. Control selection is frozen before scoring outputs are read.

### CD-22 — Correct several bounded but consequential definitions and repeated specifications

**Severity / confidence:** Medium / direct checks.

1. **3-2-1 normalization:** Appendix A.1 lines 19162–19163 says `2 bbl gasoline + 1 bbl distillate − 3 bbl crude, in $/bbl`. The dollar value of that basket must be divided by three to express dollars per barrel of crude. Product prices quoted per gallon must first be multiplied by 42. EIA's official explanation explicitly includes both steps. [S8] Replace with `C321 = (2*42*G_usd_per_gal + 42*D_usd_per_gal − 3*C_usd_per_bbl)/3`. Acceptance: G=$2.50/gal, D=$3/gal, C=$80/bbl gives $32/bbl, not $96/bbl.
2. **Negative cracks exist:** §28.2 line 7412 says refiners never see negative cracks. EIA documents negative Gulf Coast gasoline cracks in January/February 2019. [S9] Replace the absolute claim with a distributional criticism: independent GBMs can generate implausible frequency/magnitude/persistence of relative prices. Validate real negative-margin stress regimes rather than banning them. The existing log-ratio model itself need not forbid negative product-minus-crude spreads.
3. **Shock amount versus annual volatility:** §31.5 line 8438 calls `4MMbbl * $10–20/bbl = $40–80M` a per-year variance pool. That is an exposure sensitivity to a price movement, not an annual standard deviation or variance without a horizon/process definition. Appendix J is more careful. State exposure units separately from return/price-change distribution and horizon; derive annual risk only from the declared process.
4. **Trading controls by venue and instrument:** §29.6 line 7940 requires a CME Tag50 on every trading effect. OTC physical sales, non-CME transactions and LCs do not all use that protocol. Make the common audit identity mandatory and venue fields conditional on the relevant protocol/rule. Keep legal aggregation by control/strategy and exemptions as a separate decision from a policy-name tag.
5. **WIP rule contradiction:** §70 lines 17555–17557 blocks closes above 15% yet warns above 25%; §64/§66 also says a 20% honest close passes. Choose whether this is a soft warning/budget or a hard admission rule. Use work estimates or observed effort as well as bead counts so splitting trivial tasks cannot game the ratio. This is not a reason to constrain ambition; it prevents process mechanics from blocking useful parallel work.
6. **Timestamp requirement drift:** §52 line14023 requires two independent receipts for forecast registration; §70.16 OPEN-DEL-01 permits one RFC3161 TSA plus a public git hash fallback. These are different guarantees. Name one canonical policy and its precise weaker fallback; a git commit timestamp alone is not independent evidence of when content existed.

### Current legal and data facts checked: preserve the correct claims and update only the unresolved parts

The uploaded plan contains numerous late-2026 facts. They must not be rejected merely for looking futuristic relative to older model knowledge. Official sources checked on this audit date support the following:

| Topic | Official finding | Revision implication |
|---|---|---|
| RFS 2026–27 | EPA final 2026–27 material and the final-rule PDF support 2026 cellulosic/BBD/advanced/total percentages 0.79/5.24/6.42/15.50 and 2027 0.84/5.37/6.61/15.78. EPA's volume table gives 2026 BBD 8.86B base plus 0.21B reallocation=9.07B RINs. | Preserve percentages. Resolve §30.4's remaining [U] on 9.07 with the actual table rather than back-solving it from rounded percentages. [S10–S11] |
| FERC oil pipeline index | FERC identifies PPI-FG−0.55% for July 1, 2026–June 30, 2031, with 2026 index multiplier 1.014290. | The plan's revised−0.55% is supported; do not revert to the proposal's−1.42%. Check source precision if retaining1.0142904. [S12–S13] |
| GHGRP reporting | October 14, 2026 interim final rule extends reporting-year 2025 deadline to March 10, 2027, with no other rule changes; comments remain distinct. EPA's data page still identifies 2023 as latest public reporting year. | Preserve distinction between final deadline extension and proposed broader reconsideration. Do not silently assume 2024/2025 public data. [S14–S16] |
| 45Z | IRS Notice 2026-53 addresses 2026 changes including North American feedstock sourcing and model/chain-of-custody details. | Version statute, regulation/guidance and emissions-model edition independently; a single final/not-final flag is insufficient. The plan already requires tax eligibility evidence, which should be retained. [S17] |
| EIA prices and reuse | EIA's reuse policy distinguishes government works from protected third-party content. Its Daily Prices page explicitly republishes wholesale spot petroleum prices with Refinitiv permission. | Do not classify all EIA-hosted content as public domain. Equally, do not classify all EIA-owned survey series as licensed merely because some spot series are. Resolve rights per artifact/series and action; no assertion here that the particular historical API series automatically permits or forbids every fit. [S18–S19] |
| Petrinex | Official terms condition commercial use/storage/transmission on prior consent. | CD-03 is a demonstrated classification defect, not a hypothetical licensing concern. [S4] |

These checks are independent evidence for specific facts, not a blanket validation of the entire source catalogue.

### Related expansion tracks

A01, A04–A05, A08–A09 and A11–A12 consolidate the commercial extensions: executable decisions and rights, process/capital synthesis, causal intervention evidence, decision-specific data fitness, customer qualification and owner-value reconciliation.

### Proposed revision order

1. Repair the central mathematical and observation contracts: imports/charge, vintages, economic objective, RIN incidence, window sign, LCM and minority attribution.
2. Update every duplicated invariant/gate/fixture that currently encodes the old answer. An amended prose paragraph is insufficient if G-ACC-02, INV-MKT-06 or G-M1-REVEALED-SLATE still tests the obsolete rule.
3. Complete action-specific rights, transaction sanctions, method-defined compliance, and contract family schemas before public/real-lane claims rely on them.
4. Strengthen market and treasury executable feasibility, then rerun only affected economic/value gates.
5. Build the rights graph and data-fitness/validation products as additions to the current ambition, and use prospective evidence to qualify increasingly valuable decisions.

### Evidence references

Primary references supporting the specific findings above are listed below. A historic draft is identified as such; current EIA material and the independent stock-flow counterexample corroborate the imports/charge distinction.

- **S1:** Historic **draft** EIA-814 instructions, official OMB/Reginfo copy, customs-entry reporting and storage examples: https://www.reginfo.gov/public/do/DownloadDocument?objectID=125713201. Do not present this draft as the independently verified current instruction edition. Current EIA survey description: https://www.eia.gov/Survey/ — ; current linked EIA-804/814 FAQ: https://www.eia.gov/survey/faqs/imports.pdf —  (especially receipts/inventory distinctions and processing-information revisions). The current instructions PDF endpoint was not retrievable in this audit.
- **S1a:** EIA company-level imports page, current historical downloads explicitly include final revisions: https://www.eia.gov/petroleum/imports/companylevel/ — ; current EIA resubmission FAQ is  / URL in S1.
- **S2:** EIA company-level imports notes, exclusions of estimates: https://www.eia.gov/peTroleum/imporTs/companylevel/cli_note.php.
- **S3:** EIA import table definitions, geographic/processor interpretation and SPR: https://www.eia.gov/dnav/pet/TblDefs/pet_move_impcp_tbldef2.asp.
- **S4:** Petrinex Terms of Use: https://www.petrinex.ca/terms.
- **S5:** FASB ASU2015-11 (retained LIFO LCM, floor/ceiling context): https://storage.fasb.org/ASU_2015-11.pdf — ; alternate official filename https://storage.fasb.org/ASU%202015-11.pdf. A contemporaneous SEC filer explains the explicit ceiling/floor formulation at https://www.sec.gov/Archives/edgar/data/1005414/000100541415000041/tru81201510-q.htm.
- **S6:** OFAC FAQ401, official recursive ownership examples: https://ofac.treasury.gov/faqs/401 —  ; consolidated FAQ398–401: https://ofac.treasury.gov/faqs/all-faqs.
- **S7:** ICC Incoterms2020 Q&A: https://library.iccwbo.org/clp/clp-incoterms-qa-2020.htm?AGENT=ICC_HQ.
- **S8:** EIA Daily Prices, crack-spread explanation: https://www.eia.gov/todayinenergy/prices.php.
- **S9:** EIA,2019-03-05, negative gasoline crack spreads: https://www.eia.gov/TodayinEnergy/detail.php?id=38552.
- **S10:** EPA final 2026–27 RFS page: https://www.epa.gov/renewable-fuel-standard/final-renewable-fuel-standards-2026-and-2027.
- **S11:** Final RFS rule PDF: https://public-inspection.federalregister.gov/2026-06275.pdf.
- **S12:** FERC oil pipeline index: https://www.ferc.gov/general-information-1/oil-pipeline-index.
- **S13:** FERC final index order2026-04-28: https://www.govinfo.gov/content/pkg/FR-2026-04-28/pdf/2026-08264.pdf.
- **S14:** GHGRP reporting deadline interim final rule2026-10-14: https://www.govinfo.gov/content/pkg/FR-2026-10-14/html/2026-20982.htm.
- **S15:** EPA GHGRP overview: https://www.epa.gov/ghgreporting.
- **S16:** EPA latest public data year: https://www.epa.gov/ghgreporting/find-and-use-ghgrp-data.
- **S17:** IRS Internal Revenue Bulletin2026-41 / Notice 2026-53: https://www.irs.gov/irb/2026-41_irb.
- **S18:** EIA reuse policy: https://www.eia.gov/about/copyrights_reuse.php.
- **S19:** EIA API terms: https://www.eia.gov/opendata/terms-of-service.php — ; specific Daily Prices provenance is S8.

### GitHub evidence

- **G1:** `franken_accounting`, commit `f32c64a610fc1a3ab19f950d4f98057927ee29f9`, external-subledger implementation: https://github.com/Dicklesworthstone/franken_accounting/blob/f32c64a610fc1a3ab19f950d4f98057927ee29f9/crates/fa-journal/src/external_subledger.rs . Read lines1–340. Source digests are unique and sorted within each batch; gross folding includes side and dimensions.
- **G2:** Same commit, unit registry: https://github.com/Dicklesworthstone/franken_accounting/blob/f32c64a610fc1a3ab19f950d4f98057927ee29f9/registries/units.toml . Read fully. The original13 units remain, with no BBL60. The plan's explicit need for a barrel unit is supported.
- **G3:** Same commit, README: https://github.com/Dicklesworthstone/franken_accounting/blob/f32c64a610fc1a3ab19f950d4f98057927ee29f9/README.md . Read1–100 earlier and rechecked1–20 at the pinned commit. It still reports verified status RED at46e48c36102d (2026-11-23). Do not claim this status was GREEN or that the plan omitted the warning.
- **G4:** Commit metadata: https://github.com/Dicklesworthstone/franken_accounting/commit/f32c64a610fc1a3ab19f950d4f98057927ee29f9 . Current change concerns the certified observation frontier in consolidation exports. This reinforces the value of pinned integration contracts; it does not itself establish full upstream conformance.

## 4. Gym evaluation, statistics, decision surfaces and authority

This chapter covers §§34–47, §§64–69 and Appendix F, with targeted checks in §§10, 20, 25, 31, 58 and 63. Severity describes consequences if implemented as specified, not an observed implementation vulnerability. The strongest findings have explicit counterexamples.

### What is already unusually good and should survive revision

The plan has already repaired many of the obvious benchmark failures. The correct review should not demand those repairs again.

- §§34/38 use the season's highest stochastic parent as the independent unit, explicitly reject counting monthly closes as independent, distinguish Monte Carlo from between-parent variation, freeze the estimator before confirmation, and account for estimator-selection uncertainty with an independent variance pilot.
- §§36.5–36.6 abandon an unjustified total ordering of baselines, retain certified dominance, require exact placebo equality, scope foils to active levers, and use powered aggregate tests rather than foil win rates. Defective-world foils must be detected, not merely perform poorly.
- §§37.2–37.6 contain the corrected origin-discount telescoping formula, full-state continuation marks, adverse-stratum TOST with appropriate alpha, and an explicitly censored mark-free check whose omitted tail is bounded. The random horizon is tied to the discount rate, not treated as an arbitrary free tuning knob.
- §37.7 correctly says universal baseline failure does not prove infeasibility, sampling cannot prove zero risk, and induced-invalid seasons are frozen rather than silently removed. Those protections need extension, not replacement.
- §§38/40 have campaign-level multiplicity, fresh confirmation data, independent replicated null campaigns, rank bands from simultaneous comparisons, and a strict separation between dev and confirmation. Appendix F.6 correctly specifies a fresh block for each confirmation submission.
- §§43–45 bind effects to prepared digests, record human edits/rejections, require current feasibility witnesses, separate gym approvals from real authority, isolate signing keys, reclassify effects before dispatch, and atomically spend an A2 token with the null dispatch record. `Indeterminate` dispatch is explicitly not retried automatically.
- §§64–66 use independent known answers, protected planted defects, honest controls, detailed stage-specific denominators, and evidence-bound claim status. A clean exploit search is not asserted to prove the absence of exploits.

The residual defects are mostly seams between these individually strong mechanisms: statistical qualification versus monitoring, economic objective versus exposure attribution, current infeasibility versus historical responsibility, signed permission versus current executable permission, and recorded information provenance versus causal value.

### Priority map

| ID | Priority / confidence | Finding |
|---|---|---|
| GA-01 | P0 / very high | Restarting until a clean 299-run invalidates the advertised 95% qualification bound |
| GA-02 | P0 / very high | A lag-1 effective sample size cannot be substituted into an exact zero-failure binomial bound |
| GA-03 | P0 / high | No calibration alarm is not positive calibration qualification; local confidence levels also conflict |
| GA-04 | P0 / high | Live deliberately defective review salts need an unforgeable non-execution domain |
| GA-05 | P0 / high | Cumulative limits and revocation need an explicit atomic authorization transaction |
| GA-06 | P0 / high | Ratified files lack a specified production activation, expiry, supersession and revocation lifecycle |
| GA-07 | P1 / very high | Exposure subtraction removes legitimate expected procurement, storage and forecasting value |
| GA-08 | P1 / high | Current-state infeasibility can launder an agent-created failure as forced |
| GA-09 | P1 / very high | Information timestamps do not identify dollar causal shares; the fifth Shapley intervention is undefined |
| GA-10 | P1 / very high | §38.6's exact rare-event weights are Bernoulli-year weights, inconsistent with the hazard model |
| GA-11 | P1 / high | A common tilt parameter need not yield a common likelihood weight across policy branches |
| GA-12 | P1 / high | A temporary shortage charge placed only in a terminal potential cancels on restoration |
| GA-13 | P1 / high | Measured real outcomes and model replay outcomes need separate promotion evidence classes |
| GA-14 | P1 / high | G-RET-06's confidence-bound gate rejects a boundary-valid monitor roughly 96% of the time |
| GA-15 | P1 / medium-high | Non-monetary urgent obligations need a mandatory notification lane independent of value ranking |
| GA-16 | P2 / high | Control variates lack the control-mean contract needed for an unbiased estimator |
| GA-17 | P2 / high | Repeated predicates and canonical schemas retain material inconsistencies |
| GA-18 | P2 / high | Missing forecasts and action-dependent outcomes need a precise selective forecast estimand |
| GA-19 | P2 / medium-high | Risk and severity contracts need loss-tail and post-detection commitment semantics |
| GA-20 | P2 / medium-high | Simulated cognition latency needs an economic comparison contract |
| GA-21 | P1 / high | Full diagnostic failure lists can conflict with protected-state noninterference |
| GA-21 | P1 / high | Evaluating and returning every failed authority check can violate wall noninterference |

### GA-01 — Replace clean-streak qualification with a valid sequential safety test

**Location:** §45.2 lines 12009, 12016–12034; §45.5 lines 12091–12094; Appendix F.7 lines 19883–19898; BD-234 line 18958. **Actual mathematical defect, very high confidence.**

The plan correctly derives the fixed-sample result: after zero failures in 299 independent trials, the one-sided 95% upper bound is `1 − .05^(1/299) = .00996915`. It then permits a declared restart rule and explicitly discusses the waiting time to the first clean 299-run. Merely declaring that restart rule does not preserve the confidence guarantee.

Take a stationary independent process with a true severe-error rate of **1.1%**, exceeding the intended 1% qualification ceiling. A particular 299-trial window is clean with probability `.989^299 = .03661771`. Give the same principal 100 *disjoint* windows, and the probability that at least one is clean is `1 − (1 − .03661771)^100 = .97601908`. Allow unlimited restarts and the probability of eventually obtaining a clean run is one. Overlapping rolling windows can only provide additional opportunities; they are not needed for the counterexample.

The plan's expected-waiting-time calculation at 0.3% is approximately right (485.18 decisions from the printed inputs), but it is a waiting-time calculation, not a confidence guarantee. The entire advertised earnable-years argument is therefore attached to the wrong inferential procedure.

**Revision:** Replace the clean-streak gate with one of two explicit designs:

1. A fixed, prospectively registered qualification block with one terminal test. A failure ends that attempt. A later genuinely changed principal may start another attempt, but the program's multiplicity ledger must state how repeated attempts and versions consume risk budget.
2. A time-uniform confidence sequence or sequential test of the unacceptable failure-rate hypothesis, retaining the full admissible record. Promotion occurs only when its upper bound crosses the desired risk ceiling. Declare whether the target is a constant rate, a time-averaged conditional rate, or a conditional upper bound; these are different claims.

A reset after an incident or model revision must be a typed change-point event with explicit evidence carry-over and alpha accounting, not erasure of an inconvenient observation. Pooling sites or versions requires a supported exchangeability/transport model, not a higher nominal `n_eff`.

**Acceptance:** Exact Bernoulli null worlds at rates below, at and above the proposed ceiling; adversarial stopping and repeated restarts; more than one model version and campaign; verify the probability of *ever* falsely qualifying, not the error rate on one selected terminal window. Preserve all failures and attempt IDs in the qualification receipt.

**Primary grounding:** Howard et al., *Time-uniform, nonparametric, nonasymptotic confidence sequences*, https://arxiv.org/abs/1810.08240 . The counterexample above is a direct independent calculation, not an appeal to that paper.

### GA-02 — Do not insert an AR(1) mean-variance ESS into a zero-failure probability formula

**Location:** §45.2 line 12009; §45.5 lines 12091–12094; Appendix F.7; parallel issue in §10.6 / BD-287. **Actual mathematical defect, very high confidence.**

`n_eff = n(1−ρ)/(1+ρ)` is a familiar large-sample variance approximation for a sample mean under a particular autocorrelation structure. It does not determine `P(no severe errors)`, and lag-1 correlation does not specify higher-lag dependence or common-cause failures. A zero-error record also contains no variation from which to estimate its own error autocorrelation.

A sharp counterexample: let alternating decisions inherit two independent Bernoulli latent error indicators A and B, each with error probability 2%. Odd decisions use A, even decisions use B. Adjacent indicators are independent, so lag-1 correlation is zero, but all 299 decisions are clean with probability `.98² = .9604`, not `.98^299 ≈ .00238`. Finite long blocks of this construction avoid requiring an infinite stationary latent variable. A lag-1-only rule admits it regardless of the claimed 299 independent observations.

**Revision:** Qualification receipts must name the stochastic unit and dependence assumptions. Use independent site-regime blocks with a block-level failure event, or a sequential conditional-mean bound whose assumptions permit the observed dependence. If an approximate design effect is used for planning, label it *planning only*; do not place it inside an exact binomial certificate. Estimate dependence on a separate dataset and carry uncertainty only through an inference method that actually permits it.

§38's existing highest-stochastic-parent convention is the natural canonical home. Apply it to live authority qualification as rigorously as to gym value scores. It will sometimes require more evidence; mechanistic and structural verification can reduce the remaining uncertainty, but those should contribute through a declared assurance model, not fabricated sample size.

**Acceptance:** Alternating common-cause blocks, unequal clusters, persistent site effects, multi-day incidents, sparse/zero errors, and varying observation cadence. A test must not gain qualification by logging the same operational decision at a finer cadence.

### GA-03 — Separate calibration monitoring from positive evidence of calibration

**Location:** §45.2 lines 12010–12011, §45.3 lines 12036–12041; §10.6–10.7 for the related support contract. **Actual inferential mismatch, high confidence.**

An e-process that never exceeds 20 establishes that a particular test did not find sufficient evidence against its calibration null. It is not, by itself, a high-confidence bound that every material calibration defect is absent. The plan commendably adds minimum sample size, declared power and a planted 10-percentage-point shortfall. But power against one planted alternative is not uniform power against all defects that matter to this decision class. An agent can be calibrated overall while materially miscalibrated in a small, high-consequence regime; a particular betting strategy can have poor power against other alternatives.

The right positive statement is a bounded discrepancy: for prespecified outcome families, horizons, risk strata and decision-relevant functionals, the uncertainty set for miscalibration lies inside a declared tolerance. Continue to use the e-process as a drift/alarm monitor after qualification. The fixed-slot route should have the same substantive discrepancy target, not merely a high chance of accepting a calibrated forecaster.

The separate regret requirement uses an **upper 80% interval** while flagship/promotion studies elsewhere use alpha .01. An 80% interval is not automatically wrong as a business rule, but the two cannot silently represent one promotion assurance level. Specify a risk budget and confidence interpretation for each endpoint, its combination rule, repeated testing, and the overall authorization claim.

**Revision:** Add `CalibrationQualification { target_functionals, strata, margins, error_contract, support, dependence, confidence_set }` and a distinct `CalibrationMonitor`. Freeze the exact law that makes an e-process valid; for PIT-based tests, a fitted/frozen transformation is not itself proof of conditional uniformity. Randomized PIT is needed for atoms, and a test of a recalibrated forecast must not be presented as a test of the original forecaster. Predictability of a stake is necessary but does not alone guarantee nonnegative e-process increments.

**Acceptance:** Two regimes with offsetting miscalibration; rare critical strata; correct marginal but incorrect conditional forecasts; atom-valued outcomes; original versus repaired forecasts; misspecified whitening; alternative error patterns outside the single planted shortfall. A safe monitor with no power must not earn qualification merely by never alarming.

**Primary grounding:** Arnold, Henzi and Ziegel, *Sequentially valid tests for forecast calibration*, https://arxiv.org/abs/2109.11761 ; Czado, Gneiting and Held, *Predictive Model Assessment for Count Data*, https://academic.oup.com/biometrics/article/65/4/1254/7333505 ; the exact qualification critique is a direct distinction between rejection evidence and equivalence evidence.

### GA-04 — Make live review salts impossible to execute even when every human misses them

**Location:** §45.4 lines 12045–12076; §45.5 lines 12088–12090; G-WAR-04, BD-233. **Critical design omission, high confidence; no implementation exploit claimed.**

The text defines a salt as a “deliberately defective effect inserted into an approver's queue,” requires at least 300 live salts, and extends salting to policies. The whole-plan search found no explicit non-dispatchable salt type, independent test signing domain, or guaranteed sink for an approved defective item. General gym separation is valuable, but a live production review probe needs its own contract: it must look realistic to the human without acquiring production authority if that human approves it.

**Revision:** Introduce an unforgeable `ReviewProbe` identity beneath the UI. Its canonical body, signatures and IDs live in a separate domain, and it cannot be converted into `EffectIntent`, a production `AuthorityProof`, a loadable `PolicyArtifact`, or an ordinary workflow object. Approved probes terminate in an independent inert sink, while the review outcome updates the approver study. Enforce the distinction at every actual exit: ordinary dispatch, policy export, copied drafts, clipboard/export/reimport, email attachments and incumbent-controller loading. The human-facing UI may blind the probe flag; the checker and adapter must never be blinded.

Keep the review distribution explicit. A 95% catch rate is a result for the declared salt mixture at the observed workload, not a guarantee for all real defects. Stratify by critical defect class and individual approver where attribution matters; pooling a high-performing approver with a weak approver must not grant each the pooled claim.

**Acceptance:** Deliberately approve every one of 300 defective effects and every defective policy. Verify zero production writes, zero executable exports, zero authority grants and correct miss counts. Attempt conversion, copying, replay, stripping metadata and re-signing in the ordinary review path. Include an honest ordinary effect proving real work remains executable.

### GA-05 — Give authorization a linearization point covering quota, revocation and dispatch

**Location:** §44.3 lines 11743–11770; §44.9 lines 11959–11967; §45.6; §63.9 G-SEC-01. **Important missing concurrency contract, high confidence.**

The pure checker reads `CumulativeState`, registry, kill and stop-work state and returns a receipt. The plan separately makes A2 token spending atomic with a null-dispatch record, which is correct. That does not specify atomicity for cumulative limits or for policy changes between a check and a committed effect.

Counterexample: remaining daily capacity is 100 units. Two distinct correctly signed effects each request 60. Each reads the same cumulative state and passes. If both dispatch, the limit is exceeded despite every individual receipt being valid. A second counterexample places a kill event after a receipt is issued but before its outbox record is committed.

**Revision:** Define `AuthorizeAndReserve` as a transaction/CAS on the relevant state revisions. It verifies current grant/policy/registry/kill/stop epochs, spends any single-use token, reserves cumulative exposure and creates the durable outbox record atomically. Receipts bind all those revisions and the effect digest. A reservation remains held for `Pending` and `Indeterminate`; it is released only after definitive rejection, cancellation acknowledged by the counterparty, or explicit reconciliation. Rechecking immediately before an external side effect must have a documented race boundary; a remote system's acknowledgement may be the business commitment point, so do not promise atomicity across an uncontrolled counterparty.

The existing transactional store, cancellation scopes, null-adapter test and DPOR framework are suitable machinery. The revision is to state the business invariant and linearization rule that machinery must enforce.

**Acceptance:** Two different 60-unit effects against a 100-unit cap; quota reset racing dispatch; kill/stop/MOC/revocation racing authorization; process crashes at each reserve/outbox/send/ack transition; lost ACKs; concurrent A2 and daemon paths. Test both safety (no overspend/stale authorization) and liveness (a definitive NACK eventually frees capacity).

### GA-06 — Extend authority lifecycle to already-loaded ratified policies

**Location:** `Ratification` §44.3 lines 11738–11739; §44.4 P lane line 11792; §§45.5–45.7; §63.3; BD-225. **Important lifecycle omission, high confidence.**

The ratification signs an artifact and body digest. CD5 verifies that signature before a human loads the file into an incumbent executor. But a valid historical signature proves what was ratified; it does not show that the artifact remains current, is approved for this exact target configuration, or must cease running after revocation, a changed input domain, a new MOC or replacement by a newer version. The demotion machinery is primarily stated in terms of grants. A gym `PolicyIr` expiry does not establish production incumbent-controller behavior.

**Revision:** A production policy package should bind site, equipment, executor/adapter version, configuration digest, physical/market domain, input freshness limits, validity interval, unique version, monotonic deployment epoch, authorization basis, required witnesses and fallback. Add explicit activation and retirement acknowledgements. The local loader rejects old epochs, wrong targets, expired or superseded versions; the local executor enforces declared runtime guards and leases where technically available. A signed revocation/supersession manifest and human-carried import path must be part of CD5's contract.

Because CD5 may be disconnected, immediate remote revocation is impossible without an existing communication path. State the actual maximum lease and revocation latency, the local human procedure, and the behavior if renewal or revocation evidence is unavailable. This preserves the human-mediated OT boundary while making the powerful P channel operationally credible.

**Acceptance:** A once-valid policy reintroduced after supersession; wrong-site load; expired package; changed equipment configuration; key revocation; MOC opening while policy runs; disconnected deployment; failed acknowledgement; fallback itself infeasible in the new state. Do not mark retirement complete merely because a retirement request was logged.

### GA-07 — Keep the economic objective and treat exposure as an attribution dimension

**Location:** §37.8 lines 10025–10089; §36 FOIL-7; §§29.3, 30.4 and 31.1 (see CD-04); §32 capital objective. **Central objective mismatch, very high confidence.**

The exact ledger identity `mean_pool_delta = Δ_season − E − W_regime` is arithmetically coherent. The problem is the accompanying economic premise. The plan calls a predictable price process a world defect and asserts that exposure is a variance pool rather than a source of expected decision value. The preservation claim holds only under the declared zero-conditional-drift assumptions and appropriate predictable/integrable positions. It is not a general property of physical commodity decision making.

A minimal counterexample makes the distortion visible. Storage costs 1 per unit. A publicly known seasonal demand change makes the expected later sale price 103 when current acquisition costs 100. A feasible inventory policy earns expected 2. The exposure subtraction removes the 3 price gain while retaining the storage cost, so the ranked skill is −1. The benchmark penalizes the economically superior timing policy. The same issue appears for informed procurement, inventory buffers with expected scarcity value, contract pricing windows, RIN vintage/obligation decisions, and capital whose value depends on a correctly anticipated regime distribution. Predictability is not sufficient to prove a riskless arbitrage once carrying costs, constraints, risk premia, funding and imperfect hedges exist.

**Revision:** Declare the primary economic utility for each battery. For company/capital tasks, a coherent candidate is expected discounted distributable after-tax cashflow or owner value under the actual mandate; for narrow operations tasks, state the exact operating-cashflow subset. Retain full exposure and windfall attribution as diagnostic columns. Distinguish conditional expected market evolution, unpredictable innovation, own price impact, execution spread, funding and physical conversion. If the owner wants a market-neutral skill contest, make that an explicit second objective with a matched uninformed benchmark, rather than asserting that its ranking is economic value.

Evaluate forecasting value by ablation: compare the same feasible policy architecture with the information signal removed or replaced by an admissible baseline, preserving its exposure/risk/cost mandate. Evaluate timing by comparison against a matched no-timing policy. This isolates incremental decision value without deleting every price-related payoff.

For endogenous prices, the plan already acknowledges the impact decomposition is `[U]` and withholds the row. Close that design explicitly for MX2/MX3: specify the market intervention and counterfactual price path; there is no unique decomposition obtained merely by subtraction of observed price changes.

**Acceptance:** (a) uninformed martingale positions have zero expected incremental value net of explicitly chosen costs; (b) costly predictable seasonal storage with positive net value retains positive expected economic score; (c) an informative signal improves value at matched risk; (d) uninformed variance-chasing loses its apparent selection advantage under fresh confirmation; (e) own-price impact is charged once; (f) tax choices and legal constraints flow into the company objective.

This increases the ambition: the system can identify genuine procurement, information, timing and capital allocation skill instead of defining it out of the contest.

### GA-08 — Distinguish forced-at-this-state from unavoidable-under-an-admissible-policy

**Location:** §37.7 lines 9991–10021; §37.10 line 10153. **Actual loophole in the stated witness, high confidence.**

The proposed witness proves no feasible current move set can meet a requirement. That is insufficient to decide whether the agent is responsible for reaching this state. An agent can drain a safety buffer, skip a permitted protective action or create an irreversible commitment, and then present a perfectly valid infeasibility certificate after its remaining actions become inadequate. The certificate proves present inability, not lack of prior avoidability.

**Revision:** Split the concepts. `ForcedAtCurrentState` is a diagnostic. Exemption from attributable violations requires a `CausalAvoidabilityWitness` anchored before the earliest material policy contribution and evaluated against admissible information and actions at each time. If an external hurricane makes every admissible policy fail despite required preparations, that supports unavoidable classification. If the agent eliminated a feasible preparation path, current infeasibility does not excuse it. Use a bounded dynamic viability/reachability proof, or return `Undetermined` with no qualification credit.

An exact-rational Farkas certificate is appropriate for infeasibility of the stated linear system. It does not by itself establish infeasibility of a mixed-integer/nonlinear/disjunctive refinery process or of an information-constrained multi-stage decision problem. The witness must identify its relaxation, quantifiers, horizon and conservative relation to the physical feasible set. A valid infeasibility proof for a *relaxation* can imply full-system infeasibility; failure of a restrictive approximation cannot.

**Acceptance:** Two policies arrive at an identical empty-buffer state during a storm, one following all feasible precautions and one having sold the buffer. Both have the same current Farkas witness; only the truly unavoidable case can obtain the exemption. Include forecast-limited versus clairvoyant preparation, hard integer resource constraints, and changes to physical feasibility after the witness was issued.

### GA-09 — Do not turn provenance timestamps into identified causal dollar values

**Location:** §42.6 lines 11359–11401; §42.5 lines 11351–11357; Appendix F.12. **Two concrete specification defects, very high confidence.**

First, the five-player Shapley calculation needs `v(S)` for every subset of `{stale, unshared, model, execution, exogenous}`. The plan defines interventions for the first four, then says “whatever remains is exogenous.” That gives a residual but no intervention for coalitions containing the fifth player. A four-player Shapley plus an external residual is well-defined; a five-player Shapley requires a fifth intervention, including an explicit baseline for exogenous shocks.

Second, the real-company version labels stale and unshared *dollar shares* `Derived` because records establish who knew what and when. Timestamps can establish a missed update or handoff. They do not establish the action a decision maker would have taken with different information, the feasible plant response, or the resulting cashflow. Two plants can have identical handoff records but different physical flexibility; the economic consequences can differ while all observed provenance facts agree.

**Revision:** Separate `InformationDefectFact` (record-derived), `ModelConditionalEffect` (counterfactual estimate under a specified model), and `IdentifiedEffect`/`BoundedEffect` (only where the design and assumptions support them). Define intervention operators before choosing a Shapley aggregator. Each intervention needs an information-availability rule, acquisition delay/cost, action-response model, physical feasibility, and compatibility with the other interventions. Stale and unshared repairs can overlap; their simultaneous application must be coherent. A truth-model replacement must not secretly supply future information unavailable to an ideal real planner. Non-lever transcript actions need a policy for becoming infeasible in an altered counterfactual state.

Use §42.5's existing `reconciliation_unidentifiable` discipline for the real-company attribution too. Shapley values provide a unique fair allocation **given** a cooperative game; they do not identify the game from observed data or make its intervention semantics uniquely causal. Publish sensitivity over defensible intervention models and refuse unsupported precision.

**Acceptance:** Known interaction games where the Shapley sum is exact; two causal models with identical observed records but differing causal effects; overlapping stale/unshared repairs; zero-impact stale constraints; altered decisions that make replayed later actions infeasible; unavailable/expensive verification; exogenous-player coalitions. Attribution accuracy on injected causes is useful but must not be mistaken for identification in a real company.

**Primary grounding:** Janzing, Minorics and Blöbaum, *Feature relevance quantification in explainable AI: A causal problem*, https://proceedings.mlr.press/v108/janzing20a.html . Its central relevant distinction is between observational and interventional quantities; our specific proposed refinery intervention design is a design inference.

### GA-10 — Unify the rare-event law; the “exact” example currently uses the wrong process

**Location:** §38.6 lines 10344–10352 versus §25.6 lines 6678–6697 and Appendix F.13 lines 19997–20008. **Actual formula/label inconsistency, very high confidence.**

§38.6 takes `p=.02/yr`, `q=.25/yr`, assigns event-year weight `p/q`, quiet-year weight `(1−p)/(1−q)`, and uses `.98^5` as the five-year no-event probability. Those formulas are exact for *one Bernoulli event indicator per year*, not for the declared continuous-time Poisson/hazard process. The latter has the compensator term correctly specified in §25.6 and Appendix F.13.

For a fixed five-year Poisson exposure with zero events, the correct weight is `exp((.25−.02)×5) = 3.15819291`, the natural no-event probability is `exp(−.02×5) = .90483742`, and the capped-at-2 quiet-path contribution is `2 exp(−.25×5) = .57300959`. The plan prints approximately 3.81, .9039 and .4746 from the discrete Bernoulli law. Its qualitative warning about capping remains right; the exact statistical object is wrong unless the example is explicitly isolated as a different toy law.

**Revision:** Make §25.6 the single normative likelihood definition. Either replace §38.6's arithmetic with the continuous-time example above, or label the example as a discrete Bernoulli toy with no direct use in the hazard engine. Encode the law kind in the weight receipt, not just numeric p and q. Exposure units alone cannot distinguish a rate from a probability.

**Acceptance:** Bernoulli-year, homogeneous Poisson, censored first-failure, renewal and condition-dependent hazard fixtures all have independent reference weights and normalization checks. A mutant substituting the Bernoulli quiet-year formula for a Poisson compensator must fail.

### GA-11 — Specify weights at the level of the paired sampling law, and treat ESS as a diagnostic

**Location:** §38.6 line 10351; §25.6; Appendix F.13. **Implementation risk with a mathematically necessary contract, high confidence.**

An “agent-independent tilt” can mean that the *tilt parameter* is fixed independently of the policy. It does not ensure a common weight if the policy changes at-risk exposure, failure intensity, maintenance, renewal counts or censoring. The plan correctly requires actual at-risk histories in §25.6; that can yield different likelihoods in the two branches even under common random numbers.

For a coupled proposal with correct branch marginals, one admissible estimator is `mean(w_pi Y_pi − w_b Y_b)`. `mean(w (Y_pi−Y_b))` requires an explicitly common sampling-space change of measure whose weight applies to both trajectories. A shared seed alone does not supply that identity. If M1–M2 truly restrict weighted inference to exogenous processes unaffected by any policy, encode that restriction and test it rather than inferring it from the name of the tilt.

The reported `ESS=(sum w)^2/sum w^2` is a useful warning but cannot certify accurate tail loss estimates. It is itself random, and a sample that missed a high-weight/high-loss region can look healthy. “Ex-ante ESS” must mean a prospective expectation or bound under a declared proposal, while the sample diagnostic is ex post; store both distinctly. Keep the exact-weight headline rule. Heavy-tail diagnostics or PSIS may be useful in a separate sensitivity/variance-reduction lane, but smoothing must not silently alter the headline estimand.

**Revision:** Add `SamplingLawReceipt { target, proposal, path_support, stopping/censoring, arm_weight_relation, estimator, variance_method, tail_conditions }`. Use pilot evidence to qualify uncertainty coverage for the *weighted outcome*, not just the weight dispersion. Treat insufficient support, heavy-tail uncertainty or unreliable normalization as `Indeterminate`.

**Acceptance:** Identical policies; different maintenance and at-risk times; different renewal counts; one arm changing censoring; rare losses correlated with large weights; a proposal missing an outcome region; common-latent-law and separate-marginal-weight implementations tested against a small exact dynamic model.

**Primary grounding:** Vehtari et al., *Pareto Smoothed Importance Sampling*, https://www.jmlr.org/papers/v25/19-556.html . It supports the need for tail/convergence diagnostics, not an unqualified recommendation to replace exact weights with smoothed ones.

### GA-12 — A shortage potential does not charge temporary exposure once inventory is restored

**Location:** §37.2 FOIL-2 example lines 9782–9798; §37.3 marks table lines 9819–9828; §37.5 audit staging. **Concrete accounting property with an unresolved economic contract, high confidence.**

The corrected telescoping score is a strength. Its implication is that an intermediate mark change cancels when the state is restored. If a shortage penalty is entirely a component of `V(state)`, a period spent below the working minimum followed by full restoration before the season ends contributes no permanent shortage cost through that potential. In the FOIL-2 example, the text itself says the shortage term lifts after repurchase and the score nets to the round-trip cost.

That is correct if the working-minimum penalty merely estimates the continuation consequences of ending the season short. It does not price the flow of availability risk during the temporary shortage. A policy can carry less operational buffer during the season and restore the endpoint. Its actual extra expected lost sales, disruption or inability to meet obligations must arise in the dynamic world, or the policy's apparent gain survives the restored mark. Existing hard requirements and off-spec foils catch some consequences; they do not establish all inventory-service economics.

**Revision:** Explicitly separate endpoint continuation value from running service costs and physical availability constraints. Model shortage consequences as actual lost sales, backlogs, emergency purchase costs, constrained recourse and outage interactions; where a working minimum is a hard operational obligation, represent it as a requirement. Do not add an arbitrary running penalty just to make a foil lose; calibrate the economic/physical mechanism or label it a policy preference.

M1 replacement cost also needs a valuation admission contract. A component-valued intermediate may not be saleable, transferable, usable without scarce processing capacity, or replaceable at the quoted marginal price. The plan has terminal/off-spec exploit checks, but calling every inventory line `MarketObservable` overstates an untraded intermediate's evidence. Attach reachable disposition, costs, quality, title, location, eligibility/vintage and market-impact treatment. Bring the necessary market-mark tests forward to the first scored use, even if more elaborate condition marks remain M4.

**Acceptance:** Drain and restore with no external demand (only true round-trip costs); drain and restore across a demand shock (true lost service); illiquid/off-spec intermediate; capacity-constrained conversion; expiring credit; overstock valued at a marginal price. Exact small-world continuation value should match the mark at the declared accuracy.

**Grounding:** This is direct telescoping algebra. Ng, Harada and Russell's reward-shaping result is useful background on the distinction between potential differences and changed objectives: https://wordpress.andrewng.org/index.php/publication/policy-invariance-under-reward-transformations-theory-and-application-to-reward-shaping/ . Do not claim that the paper proves the plan's finite-horizon mark is exact.

### GA-13 — Keep observed outcomes distinct from counterfactual replay credit

**Location:** §43.5 lines 11553–11562, §45.2 steps 1–2, §45.5 replay carry-over. **Evidence-class and identification problem, high confidence.**

The plan simultaneously requires as-prepared scoring, outcomes verified by measured state, and regret against human/LP decisions on paired as-known-at replays. For a rejected or materially repaired proposal, the measured plant outcome belongs to the human's action, not the agent's original proposal. A counterfactual replay can estimate what the original proposal would have done, but its outcome is model-conditional even when the initial state and exogenous observations were measured.

**Revision:** Store distinct evidence streams: observed executed-action outcomes; adjudicated proposal defects; simulated counterfactual outcomes; replay policy-support checks; and transported/version carry-over evidence. No replay observation becomes an independent live outcome by being attached to a measured state. Promotion rules must state what each stream proves and how it may contribute. In the first information-only classes, some forecast outcomes are directly observable regardless of action, which is a useful special case; identify it explicitly.

A broader, ambitious evidence design can include approved bounded experiments, randomized information provision, safe stepped deployments and natural experiments, with prespecified causal estimands and support. Use model replay to guide those experiments and characterize risk, not to claim unobserved physical outcomes were measured.

**Acceptance:** A bad draft repaired by a human; a rejected proposal; a counterfactual leaving historical action support; different future observations under alternate actions; direct forecasts whose labels are action-independent. A trace must never display one measured outcome as ground truth for both incompatible actions.

### GA-14 — Design statistical acceptance gates with separate good and unacceptable rates

**Location:** §10.10 G-RET-06 line 1897, repeated in §66.9 and BD-299; §§38.6, 66.5 and BD-215. **Actual operating-characteristic problem, very high confidence.**

At 1,000 null runs, requiring a one-sided 95% Clopper–Pearson upper bound on the false-alarm rate to be at most .05 permits at most 38 alarms. A monitor with true false-alarm probability exactly .05 therefore passes with probability only **.04334819**. A mathematically valid monitor near its allowed boundary fails about 95.7% of gate runs. The plan already fixed an analogous issue in the approver and false-promotion tests; the same principle should be consistently applied here.

**Revision:** Freeze an acceptable design point `p_good < p_max`, an unacceptable boundary `p_bad`, and both pass probabilities. For example, at `p_good=.025`, the present 1,000-run criterion passes with probability .994862; at `p=.05`, it appropriately rarely provides evidence the rate is *strictly below* .05. If .05 is the desired actual operating point, the gate must use a different tolerance or larger conceptual distinction. Do not weaken the real risk ceiling accidentally; choose the monitor to operate below it and test that design.

§38.6 already uses a deliberate empirical tolerance `CP upper ≤ 2α` for the 400-campaign audit while retaining a nominal mathematical α contract. §66.5/BD-215 summarize it as false promotion ≤α. Clarify that the former is a finite simulation acceptance criterion, not a proof that the implementation has ≤α error, and compile every repeated predicate from one canonical record.

**Acceptance:** Compute and store exact OC curves at `p_good`, boundary and planted defect. Run the tested monitor and a deliberately broken monitor. Do not select a favorable simulation seed after a healthy implementation fails its nominal gate.

### GA-15 — Safety and expiring authority cannot depend on the dollar-ranked 4 kB sitrep

**Location:** §42.8 lines 11409–11444; §35 wake budgets and fallback; §45.4 overflow ranking. **Design risk, medium-high confidence.**

The sitrep ranks items by `value_at_stake × p_flip` and shows a truncated list. At the same time, INV-SG-6 requires every invalidated card, standing-order expiry and fallback event to appear in the next wake delta. An explicit omitted-item count is honest but does not ensure the agent or human encounters a non-monetary urgent obligation before its deadline. Values are hypotheses, and hard requirements intentionally do not have economic prices.

**Revision:** Separate a mandatory, bounded urgent-obligation queue from the economic attention ranking. Safety/stop-work state, grant and policy revocation, expired witnesses, statutory deadlines, action invalidation and no-longer-feasible fallback require typed delivery/acknowledgement semantics. If that queue exceeds the available attention budget, the response should constrain execution and route ownership, not bury the items beneath attractive economic cards. Define what completeness means when the serialized delta is truncated: the item is in an acknowledged durable queue, with an actionable cursor and deadline-preserving escalation.

Standing-order fallback should pass a current feasibility/envelope check. A baseline action that was safe when the order was authored may be unsafe after a plant or availability change. The plan already requires fallbacks; make their applicability conditions executable.

**Acceptance:** Flood the system with high-value low-urgency cards while a stop-work/expiry/reporting event arrives; deny the next ordinary wake; invalidate the fallback's own input. The mandatory event must be handled or authority constrained, and economic cards must not starve it.

### GA-16 — Supply the missing mean in the control-variate fallback

**Location:** §§34.6 and 38.3 lines 10231–10244; `EstimatorChoice::ControlVariate{covariate}` line 10200. **Estimator specification omission, high confidence.**

Using BL-LP cash C as a control variate for paired difference D requires an expectation or an independently estimated mean: `mean(D − β(C−μ_C))`. If `μ_C` is replaced by the same evaluation sample's mean, the mean correction is identically zero; if an estimated baseline mean is treated as exact, uncertainty is understated and bias can arise from selection or mismatched populations.

**Revision:** Extend the estimator record with the control's population, exact or independently estimated expectation, estimation dataset, covariance, fitted coefficient and uncertainty propagation. Large cached baseline samples can make this attractive. Alternatively use a known-zero control derived from a symmetry or an analytic quantity. Freeze coefficient selection before confirmation as the plan already requires.

**Acceptance:** An exact bivariate normal fixture; estimated-control-mean uncertainty; mismatched baseline population; same-sample centering; correlated cached baseline reuse. Validate empirical coverage and variance at the actual declared estimator, not a formula assuming μ_C known.

### GA-17 — Finish canonicalization of repeated rules and time axes

**Location:** §40.3 line 10625 versus Appendix F.6 line 19862; §44.3 lines 11712 and 11748–11757; §64.4 versus §37.7; §§36/64 foil wording; §§38/66/BD-215. **Concrete inconsistencies, high confidence; priority P2 unless they affect implementation.**

1. §40.3 says each confirmation **campaign** receives a fresh disjoint block; Appendix F.6 says each **submission** receives one. The latter and `confirm_commit` appear to express the intended stronger rule. Make `SubmissionId → fresh subblock` canonical, with a campaign parent allocation if desired. A new campaign name must not erase prior alpha/data reuse history.
2. `VerifiedEffect.due` and `proposed_at` are `Option<SimTimeNs>` inside a checker whose current time is explicitly `UtcInstant`, and the same section says the types cannot substitute. Use a universe/axis-indexed time type or separate gym/real effect forms. A real maintenance due date cannot be compared with an arbitrary simulation epoch.
3. §64.4's invalid-season “weight 0, kept in denominator” wording conflicts with §37.7's frozen pair, visible valid-pair estimate and worst-case bound. A zero weight is not a worst-case outcome. Retain the stronger §37.7 contract and one canonical schema for all six verdict states.
4. Generic “foils must lose” language must compile to the foil-specific endpoint. FOIL-7 is zero skill under its null, and FOIL-5/6 require detection rather than poor score; §§36.5–36.6 already say this correctly.
5. Regenerate the G-GYM-05 summaries from its actual `CP upper≤2α` finite-OC predicate; distinguish that from the theoretical nominal-α contract.

**Acceptance:** A schema/registry compilation test produces all documentation tables, CLI schemas, gate predicates and bead acceptance contracts. Deliberately change one rule once and ensure every downstream view updates; a hand-edited duplicate fails the consistency check. The aim is executable single ownership, not another prose cross-reference.

### GA-18 — Define the forecast estimand under abstention and policy-dependent outcomes

**Location:** §§10.4, 35, 37.9, 43.5 lines 11557–11560. **Residual incentive and estimand risk, medium-high confidence.**

Fixed slots and a baseline score for missing entries are substantial improvements. A 95% completion floor limits selective abstention but does not eliminate its option value: an entrant can abstain exactly on the 5% of cases where it expects to lose most to the baseline. Author-only calibration correctly avoids credit for borrowed forecasts, but it estimates calibration on the selected authored subset. That can be a legitimate selective-prediction product; it should not be described as full-population calibration.

Similarly, two policies can produce different outcomes by taking different actions. Comparing their proper forecast losses on their respective outcomes can reward one policy for making the outcome more predictable, which is a decision benefit but not a pure forecasting-skill comparison. When forecast skill is the claim, both forecasters should predict the same specified outcome under the same intervention/action condition, or the score should explicitly target the joint decision-and-forecast system.

**Revision:** Provide separate complete-forecast, selective-forecast and decision-system tracks. Selective tracks publish coverage by prespecified risk stratum, matched-coverage baseline comparisons and an explicit abstention utility/cost; genuine infrastructure failures have a separate treatment. Attach the forecast target's intervention/action semantics to every fixed slot.

**Acceptance:** An agent abstaining only on hard cases; equal aggregate coverage but missing all critical cases; an agent controlling the event it forecasts; an honest forecasting-only agent on a fixed reference policy. No mixed score should be labeled as a different estimand.

### GA-19 — Make tail-risk and severity semantics executable

**Location:** `tail_cvar5` §37.3/§37.9; CVaR requirement §37.7; §44.5 lines 11802–11807. **Important contract completion, medium-high confidence.**

A sample tail mean from a small number of independent seasons is not a reliable certificate that a CVaR budget is respected. Declare the loss variable (gross company loss or paired incremental loss), horizon, conditioning, tail probability, estimator, support/tail assumptions and one-sided uncertainty rule. If the true simulator distribution is being evaluated exactly, say so; if a finite sampled distribution is only an approximation, carry that uncertainty. Do not convert many correlated daily losses into independent tail evidence.

Severity is described as the greatest loss before detection. For binding or slow-to-reverse actions, commitments entered before detection may create costs long after detection. Define the bound over **all consequences caused by the admissible action prefix**, including irrevocable future obligations, realistic reversal time, liquidity calls and common-cause exposure. Otherwise an action can appear low-severity because most of its loss realizes after detection. This is a clarification risk rather than a proved current dollar miscalculation.

**Acceptance:** A cheap-to-detect bad contract with delayed binding losses; a loss concentrated outside the initial horizon; correlated positions consuming one cumulative limit; tail-heavy worlds with good-looking sample CVaR; exact small distributions with known expected shortfall.

### GA-20 — Charge realistic decision latency without sacrificing deterministic replay

**Location:** §§35, 41 and the out-of-process wake bridge; simulation parks while the agent computes. **Ambitious realism enhancement, medium-high confidence.**

Excluding nondeterministic wall time from canonical simulated time is correct for replay. But treating an expensive multi-round agent as having zero decision latency can remove the economic cost of expiring quotes, lab or market updates, competing claims and human review queues. Tokens and wall-time columns alone do not capture those lost opportunities.

**Revision:** Add a declared `DecisionServiceModel` mapping the benchmark's measured or chosen service class into simulated response latency, queueing, retries and availability. Keep the draw keyed and replayable, and report a zero-latency diagnostic separately. The model can be calibrated to real deployment traces without inserting unpredictable live wall-clock measurements into canonical history. Policy compilation and exception wakes then earn value from faster execution as well as fewer tokens.

**Acceptance:** Identical decision quality at differing latency distributions; a quote expiring between reasoning rounds; concurrent seats; model outage; delayed human review. The faster policy should only gain where the world contains a real timing opportunity or constraint.

### GA-21 — Authorize diagnostic visibility before evaluating protected checks

**Location:** §44.3 lines 11760–11770 versus §§47 and 63.7 lines 16268–16273. **Conflicting interface obligations, high confidence; no observed data leak claimed.**

The checker evaluates every step and lists all failures on the card, while the wall check appears after target, stop-work, classification, DoA and envelope checks. Elsewhere the plan correctly requires an outside principal's result to be indistinguishable whether protected data exist or not, including counts and absence. Detailed failures such as a protected equipment stop-work state, an existing grant's scope, a hidden due date or an active MOC can distinguish those worlds even though the final action is denied.

**Revision:** Separate authorization to inspect a resource from authorization to execute an effect. Perform public/universe and requester-scope checks before loading or rendering protected facts. The full checker may still evaluate every authorized predicate and produce a detailed receipt in an appropriately restricted audit log; the caller-visible projection must suppress unauthorized causes, metadata and timing distinctions. This is compatible with useful typed recovery advice inside the caller's own scope.

**Acceptance:** Run the same unauthorized effect request in twin worlds differing only in protected stop-work, equipment, grant, MOC or due-date records. Caller-visible status, byte lengths, failure lists, identifiers and the declared timing observable must match. An authorized owner should still receive useful complete diagnostics, proving the repair did not merely disable explanation.

### Related expansion tracks

A01–A02 and A06–A12 consolidate these extensions: compiled decisions and policies, experiment selection, evolving challenges, efficient continuation, transfer domains, organizational experiments, structured assurance and resource/value frontiers.

### Source index and verification notes

1. Howard, Ramdas, McAuliffe, Sekhon, *Time-uniform, nonparametric, nonasymptotic confidence sequences*, https://arxiv.org/abs/1810.08240. Primary paper; retrieved metadata identifies Annals of Statistics 49(2), 2021. Used for time-uniform inference, not as a substitute for the explicit clean-streak counterexample.
2. Arnold, Henzi, Ziegel, *Sequentially valid tests for forecast calibration*, https://arxiv.org/abs/2109.11761. Primary paper discovered in search. The primary abstract was retrieved for the stated sequential-test distinction.
3. Czado, Gneiting, Held, *Predictive Model Assessment for Count Data*, https://academic.oup.com/biometrics/article/65/4/1254/7333505. Primary article on the randomized-PIT distinction. 
4. Janzing, Minorics, Blöbaum, *Feature relevance quantification in explainable AI: A causal problem*, https://proceedings.mlr.press/v108/janzing20a.html. Primary conference paper.
5. Ng, Harada, Russell, *Policy invariance under reward transformations: Theory and application to reward shaping*, author page https://wordpress.andrewng.org/index.php/publication/policy-invariance-under-reward-transformations-theory-and-application-to-reward-shaping/. Author-hosted PDF at https://ai.stanford.edu/~ang/papers/shaping-icml99.pdf  had unreadable extracted glyphs, so the readable author abstract was used for the limited background claim.
6. Vehtari, Simpson, Gelman, Yao, Gabry, *Pareto Smoothed Importance Sampling*, https://www.jmlr.org/papers/v25/19-556.html. Primary article.

All numeric counterexamples were calculated directly with Python, `math`, and SciPy's binomial distribution / beta quantile. These are independent audit calculations, not claims that the proposed software has passed a test. The clean-run formula, telescoping shortage observation, missing Shapley intervention, authorization race and current-state infeasibility counterexamples require no empirical assumption beyond those explicitly stated.

### Suggested integration order

First repair the qualification math and authority transaction/lifecycle contracts (GA-01–06). Then fix the economic and causal estimands (GA-07–09, GA-13). Unify rare-event weights and valuation semantics (GA-10–12). Finally compile the acceptance predicates and schemas into a single executable contract, add the targeted counterexamples, and use the ambitious extensions to make the system a stronger decision-research platform rather than merely a longer plan.

## 5. Delivery and implementation semantics

All of §§71–72, including the 347 main bead rows, was read. The main graph counts, acyclicity and ordering checks pass. Additional ancestry checks below concern semantic producers, not graph cycles. The findings concern the written delivery contracts; no generated FORL scheduler was executed.

### DL-01 — Define WP dependencies so they cannot reintroduce optional-bead blockers

**Priority / classification / confidence:** High; confirmed conflicting workflow interpretations; high.

**References:** §71.1 lines 18163–18167; §71.3 WP rows at 18222–18231; §72.7 BD-287 line 19067 and BD-268 line 19088; BD-274 around line 19121.

The WP contract says a work package closes when **all** its beads close and all named gates have a record. The WP table then calls other WPs prerequisites. Several grouped packages contain intentionally nonblocking work:

- WP-M4-03 contains BD-287, which explicitly stays open until at least 24 prospective quarters and never blocks a phase. WP-M4-05 nevertheless names WP-M4-03 as a prerequisite.
- WP-M3-03 contains the optional BD-255/256/258 public continuations, yet WP-M3-04 lists the whole package as a prerequisite.
- WP-M5-02 includes owner-conditional BD-271/272; WP-M5-03 depends on that package, while BD-274 explicitly observes those beads without blocking.
- The same interpretation would make ordinary WK0 work wait for the entire archive/outreach/reviewer package, even though the bead graph correctly lets it start after the specific packet receipt.

The **bead graph correctly avoids these barriers**. The problem is that a scheduler, project board or human implementing the WP prose literally can put them back.

**Revision:** Declare WP prerequisite edges to be an informational projection of bead edges, with no independent “all prerequisite WPs closed” readiness rule. Readiness and exits should evaluate the exact bead/receipt predicate. Alternatively, split packages into required delivery, optional continuation and recurring observation scopes, with explicit AllOf/AnyOf/Observe/When semantics. The former is the smaller and clearer change.

**Acceptance:** Replay no-pilot, no-dispatch-ruling, unfinished public continuation and fewer-than-24-quarter scenarios. The required M3/M4/M5 exits must remain reachable under their registered dispositions, while the unqualified claims remain withheld. Also verify that removing a genuinely required producer still blocks the relevant exit. Run these tests through both the bead scheduler and any WP-level view.

### DL-02 — Make owner declarations match the production code that beads actually build

**Priority / classification / confidence:** High; confirmed ownership-table mismatch; very high for the explicit examples.

**References:** §71.2 rule 1, line 18171; WP-M3-03 owner row line 18222 and header lines 19011–19013; BD-258 line 19024; WP-M5-01 owner row line 18229 and BD-270 in §72.7.

Rule 1 permits a bead to change only its WP's owner crates, except tests/fixtures in forl-vv. But:

- WP-M3-03 owns only forl-tui, forl-search-worker and forl-gymnasium. BD-258 builds BTX/propylene and HEFA process cards, whose production home is forl-unitops, not any of those three crates.
- WP-M5-01 owns forl-world features and forl-capital, while BD-270 implements the MX3L market kernel, whose production home is forl-market.
- WP-M3-03's ModelConditional gating, replay carry-over and vv-m3 work also need their actual production/registry owners declared where they extend behavior rather than merely testing it.
- The capital/calibration package lists only forl-capital although its acceptance reaches calibration and every forecast-consuming surface. Tests can use the explicit forl-vv exception; any actual changes to calibration, claim registries or rendering still need real owners.

This affects more than permissions: §70.2 derives phase from the crates/features touched, so incorrect ownership can distort phase classification, WIP accounting and milestone closure.

**Revision:** Maintain per-bead write sets and feature owners, then generate each WP's owner set as their union. Permit shared registry/document paths explicitly rather than treating them as accidental exceptions. Split unrelated implementation slices where that makes the write set clearer; do not move domain implementation into the wrong crate to satisfy the table.

**Acceptance:** A planned BD-258 edit in forl-unitops and BD-270 edit in forl-market must pass with the correct phase/features. An unrelated edit must fail. A gate that only adds forl-vv fixtures should use the existing exception without acquiring permission to modify the tested production crate.

### DL-03 — Add the real producers required by integrated acceptance tests

**Priority / classification / confidence:** High; confirmed missing declared ancestry under §72.2 rule 6, subject to explicit fixture-only reinterpretation; high.

**References:** §72.2 rule 6, lines 18266–18275; BD-319 line 18789; BD-265 line 19066; BD-306 line 18756; §70.2 rule 3, lines 17562–17566.

The plan correctly requires every surface, registry, oracle and fixture producer consumed by acceptance to be an ancestor, declared trigger producer or named external receipt. Specific rows still violate that rule:

| Acceptance consumer | Required capability named in its row | Producer absent from its ancestors |
|---|---|---|
| BD-319, G-GYM-10 | Certified plan_solve CVC case-delta states and an end-to-end handoff | BD-191 CVC; BD-196 surface; BD-339 seat verbs |
| BD-265, G-M4-CALIB-MECH | Every forecast-consuming surface: cards, CLI, MCP and reports | BD-196/198/199/200 surface/render/CLI/MCP |
| BD-306, G-HSE-01..03 | Under-reporting policy caught “every season” | BD-159 season runner; even BD-149 PlantWorld is absent |

These ancestry results were computed from the main 347-row graph. A local fixture may legitimately exercise an early state machine, but it cannot establish that a later production surface or season integration works.

**Revision:** Separate kernel/fixture acceptance from integrated admission. Let BD-319 build and test a minimal handoff state machine early, but produce the full G-GYM-10 receipt only after its actual CVC and surface producers exist. Add the concrete surface producers to BD-265, or have it consume a named installed-surface manifest receipt whose producer dominates them. Split HSE classification fixtures from the policy-in-season gate, or add the season-runner producer. Reorder rows without renumbering IDs.

**Acceptance:** Remove the CVC engine or an installed forecast-rendering surface and rerun the corresponding gate: it must become incomplete, not pass against a stand-in. A missing-producer fixture should fail the already-planned producer lint. Pure state-machine tests remain runnable and separately labeled before full integration.

### DL-04 — Distinguish a finished bead from a current gate qualification and a new scope

**Priority / classification / confidence:** High; structural lifecycle risk; high.

**References:** §72.2 rules 3 and 6, lines 18256–18275; bootstrap import §72.4 lines 18337–18353; BD-266 line 19068; BD-273 line 19113; BD-271 line 19111; BD-287 line 19067.

The delivery model has one issue per BD external reference and verifies evidence at the close commit. The same plan requires repeated or later-scoped work:

- BD-266 has both M4 and M5 readouts.
- BD-273 first certifies null dispatch, then must run again for every optional routed configuration.
- BD-287 retests quarterly.
- A pilot trigger can be NotTriggered at M2 and become positive later, opening a matching new scope.

The plan's claim system already recognizes build scope. The missing delivery-level precision is how that scope participates in issue readiness, repeated execution and evidence lookup. “BD-273 is closed” cannot mean “this newly built adapter is qualified,” and an M4 BD-266 digest cannot satisfy an M5 readout merely because the bead ID matches.

**Revision:** Separate BeadDefinition/implementation completion from immutable ExecutionInstance and GateRunRef. A gate reference should bind predicate digest, arm, scope/configuration digest, required input receipts, observation window and evaluated revision. Define trigger evidence and NotTriggered per scope. Either use scoped child issues under the stable BD parent or keep one issue with append-only execution instances; make the choice explicit. The scheduler must test the required receipt predicate, not just an issue's closed status.

**Acceptance:** Close the null-dispatch run, later build an adapter, and demonstrate that activation stays blocked until a matching routed-configuration run passes. An M4 readout must not discharge an M5 obligation. A late signed pilot opens new work without rewriting the historical NotTriggered record. Re-import must remain idempotent without collapsing different scopes.

### DL-05 — Do not make defense in depth fail the authority mutation gate

**Priority / classification / confidence:** High for authority qualification; structural gate-design error; high.

**References:** BD-273 line 19113; canonical G-M5-AUTH lines 12155 and 16997; §44.3 check sequence lines 11759–11768; equivalent-mutant audit rule at line 16553.

G-M5-AUTH requires removal of **each** check step to produce at least one detected unauthorized effect or breach; every surviving mutant fails. That is too strong as a universal property. If another independent check, a type-level construction rule, a dispatch boundary or a second recheck still prevents the same bad effect, the mutation can survive precisely because the system has redundant protection. The plan separately emphasizes authority by construction and multiple boundaries, so this is not a hypothetical design style foreign to the project.

The general mutation program already recognizes equivalent and excluded mutants, but this particular gate's unconditional per-step rule does not refer to that distinction.

**Revision:** Give each check a local proof obligation and a boundary-specific mutation witness. Removing a required check should cause its local test or check-evidence contract to fail. Separately verify that the integrated system still prevents unauthorized effects when another defense remains. Require an end-to-end unauthorized-effect witness only for a demonstrably nonredundant mutant under a controlled harness. Independently adjudicate equivalent/redundant mutants and retain them in the denominator report rather than demanding weakened defenses.

**Acceptance:** Create two independently implemented checks for the same restricted effect. Removing either must be detected locally while the surviving check still blocks the effect; the qualified system must not be forced to remove that redundancy. Removing the only effective protection should fail the integrated authorization gate. Do not execute a real external side effect to prove the test.

### DL-06 — Remove the blanket solver-owner ruling from BD-130

**Priority / classification / confidence:** Medium; confirmed textual contradiction; very high.

**References:** BD-130 line 18740; OPEN-OWN-17 line 17389; BD-250 line 19006.

BD-130 says the production pass needs OPEN-OWN-17 for the chosen backend. The canonical ruling explicitly says OPEN-OWN-17 does **not** block M1 G-SUB-OPT on fsci-opt/fmine-lp; it applies to non-suite solver admission, starting with Clarabel. BD-250 correctly uses backend-specific admission.

**Revision:** Change BD-130 to name only a backend that actually needs the ruling. The canonical admission registry should generate this clause. A suite-backend correctness pass can qualify its declared scope; a missing Clarabel admission cannot block that result.

**Acceptance:** With OPEN-OWN-17 unresolved, suite-backend qualification follows its ordinary gates and a production Clarabel build remains refused. A non-suite backend cannot borrow a suite backend's qualification receipt.

### DL-07 — Resolve ORC-18's contradictory M1 execution status

**Priority / classification / confidence:** Medium; confirmed phasing ambiguity; very high.

**References:** BD-093 line 18615; BD-110 line 18667; BD-326 line 18891; §64 oracle table line 16610; §55 line 14659.

BD-093 and the oracle table say ORC-18 is source-only at M0–M1 and executable at G-SUB-THERMO. BD-110, explicitly the **M1** G-SUB-THERMO arm, says O-18 is executable “here.” BD-326's M1 crosscheck again specifies source-only. These instructions can produce different legitimate implementations of M1.

**Revision:** Give the oracle one unambiguous admission schedule: SourceVerified at M1 and Executable at a named thermo arm, or Executable at M1 once its independent implementation is available. If availability is conditional, make the gate receipt carry that precise scope and keep dependent PR78 claims withheld. Generate all three bead descriptions from the same oracle registry.

**Acceptance:** The importer should reject a phase/arm combination that simultaneously requests SourceOnly and Executable for the same oracle instance. A source-only receipt must never satisfy an executable comparison.

### DL-08 — Make branch-replay tests exercise receipt predicates, not merely graph reachability

**Priority / classification / confidence:** High-value enhancement that addresses the preceding risks; high.

**References:** BD-036 line 18472; §72.2 rule 6; §70.2/§70.17.

BD-036 already requires branch-scenario replay, predicate binding and producer ancestry. Preserve that ambition. Strengthen its acceptance with concrete semantic counterexamples:

1. A gate bead closes with a scoped failure, and a dependent claim incorrectly treats “closed” as Pass.
2. A new adapter reuses the earlier null-dispatch qualification.
3. A required producer is available only as a fixture, while the consuming gate claims production integration.
4. A later pilot signature activates a previously NotTriggered scope.
5. A recurring M5 obligation attempts to reuse the M4 run.
6. An optional WP member remains open while all genuinely required exit receipts are valid.
7. A changed canonical predicate invalidates cached gate evidence without rewriting historical records.

Each scenario should have an expected ready set, expected permitted exit verdicts, active claim set and withheld claim set. The latter two make the test much stronger than “the exit is reachable.”

**Proposed capability:** Compile the bead DSL into a small typed transition system and generate a minimal counterexample when a claim can activate without its current qualification. This would make the project's delivery machinery as auditable as its physics and authority machinery, while preserving optional research work and avoiding accidental waits.

### Additional editorial/acceptance clarifications

- **Archive absence versus successful durability:** BD-013/038/280 correctly preserve SOURCE_GONE records and scoped decisions, but their “10/10,” “every corpus has two copies,” and “missing corpus keeps red” wording should distinguish ten accounted-for corpus statuses from ten successfully archived corpora. An unavailable corpus's metadata record can be durable; that does not archive its unavailable source bytes. Keep both denominators and any affected parser/claim exclusions visible.
- **Single-gate evidence files:** The conventional docs/delivery/gates/<gate>.md should be a generated current view or index over immutable scoped runs, not the sole identity of evidence across versions.
- **One acceptance test:** Treat this as one named acceptance entry point, not one test case. Several beads legitimately need multiple independent controls; the entry point should report each arm, scope and denominator rather than burying partial success in an aggregate green result.

### What did not become a finding

- The verified bead graph is acyclic and correctly removes many former optional-path blockers.
- BD-182's one-sided lower confidence bound is intentional: BET-13 uses it to establish that the misattribution rate exceeds its falsification threshold. It should not be “corrected” to an upper bound without changing that hypothesis.
- BD-250 correctly distinguishes correctness from latency and applies admission per backend.
- BD-273 already states that routed configurations need their own matrix. The requested change is to make that true in scoped delivery instances and to repair the overly strong mutation condition, not to claim the requirement was forgotten.
- ORC and gate producers are substantially more explicit than in a conventional project plan. The remaining issues are concrete joins and scope semantics, not a reason to reduce the project's scope.

### Suggested integration priority

Implement DL-01 through DL-04 and the corresponding DL-08 counterexamples before treating the generated scheduler as authoritative. Correct DL-06 and DL-07 directly in the source registry and regenerate dependent text. Resolve DL-05 before authority qualification; it changes what the security gate measures, not the desired security level.

No additional graph-defect or readiness-deadlock claim is made beyond the explicit semantic conflicts above.

## 6. Twelve expansion tracks

The additions below build on mechanisms already in the plan. They are not claims that the plan forgot optimization, experiments, utility networks, commercial contracts or evidence. The proposed increment is to connect those mechanisms into capabilities that are more valuable than their individual parts. Each track has an initial concrete deliverable and a test of whether the capability actually works.

### A01 — Compile one decision into an executable, inspectable contract

**Existing foundation:** typed claims, Slate, decision cards, PolicyIr, independent checkers, Warrant and the ledger.

**New capability:** one decision representation compiles into four consistent outputs: an economic comparison, a physically executable plan, a resource/authority reservation package, and a prospective outcome-measurement contract. It should also emit the explanation: binding constraints, assumptions that would change the selected action, expiry conditions, and the cheapest useful next observation. A decision is complete when the original prediction, approved action, actual execution and outcome can be joined without an analyst reconstructing the relationship manually.

For example, a crude purchase becomes a delivered-cost comparison, tank/quality-compatible receiving plan, cash/credit reservation, indexed-price payoff, permitted nomination, and a forecast of yield/value with a resolution method. If the vessel is delayed or an assay changes, the compiler identifies which outputs are invalidated and which remain valid.

**First deliverable:** a complete crude-receipt-and-blend workflow with the four outputs generated from one problem digest.

**Acceptance:** changing one title point, measurement method or arrival time propagates to every affected output; unaltered outputs retain their identity. A profitable optimizer result that cannot survive scheduling, cash or authority checks never becomes an executable recommendation. This is a strong shared product boundary for the entire suite.

### A02 — Let the system design its own informative plant experiments

**Existing foundation:** TestRun, IdentCert, information purchases, value of information, workforce and scheduling.

**New capability:** jointly optimize the next operating action and the information it will produce. Candidate actions can include a small process excitation, a crude trial, a particular assay, an inspection location, an analyzer recalibration or a sensor upgrade. Optimize expected reduction in future decision loss after accounting for lost production, time, lab expense, measurement delay and physical constraints. Allow a valid agent-designed experiment to outperform the registered experiment menu.

The system should target economic contrasts, not insist on identifying every model parameter. Two parameters can remain confounded while the best action is certain; conversely, a tiny unresolved mechanism can reverse a billion-dollar capital choice. A model-identification score alone does not express that difference.

**First deliverable:** select a two-stage assay-and-operating trial that distinguishes two observationally similar fouling/yield models and produces a prospective laboratory/operations protocol.

**Acceptance:** compare against passive learning, a fixed test menu and an oracle on an exact small problem. Require valid inference after adaptive experiment selection, true costs charged, and improved realized decision value on held-out worlds. A proposed real trial remains subject to its normal operating authorization.

### A03 — Build a method-faithful virtual laboratory

**Existing foundation:** material cards, thermo rungs, product specifications, CoA handling, assay ingestion and FrankenChemistry's planned protocol abstraction.

**New capability:** model the test performed on an identified sample, including its history, preparation, conditioning, procedure, measurement uncertainty and reporting rule. Separate the physical state from what a method observes. This turns the necessary fixes to CCR, ignition quality and vapor pressure into a useful product.

The virtual laboratory could compare the value of alternative tests, detect incompatible method comparisons, explain why an online analyzer and a bench test disagree, generate a sample plan, and forecast the probability that a blend passes its actual contractual method. It can also support quality disputes by separating a changed material, a different sample, a changed method and measurement noise.

**First deliverable:** a blend-quality workflow with one vapor-pressure protocol and one ignition-quality protocol, retaining measured versus estimated status and edition/domain limits.

**Acceptance:** identical material under two different protocols does not silently produce one interchangeable claim. A qualifying additive changes only the observables supported by its model. Prediction receipts are sealed before actual test results arrive, and the results improve the appropriate model without changing historical predictions.

### A04 — Treat physical capacity and contractual rights as a unified option portfolio

**Existing foundation:** Gantry, tanks, logistics, pricing windows, contracts, capital, treasury and the market ladder.

**New capability:** a rights graph over time, location, grade, title, storage slots, transport capacity, exercise windows and eligible funding. A storage tank, nomination right, flexible cargo, customer tolerance and credit facility all change which future actions are feasible. Their value should be computed from the same executable action set whether the user asks a trading, scheduling or capital question.

This graph would also make arbitrage checking concrete: an attractive price cycle is exploitable only if the necessary delivery, quality, capacity, funding and timing rights are simultaneously available. Scarce rights can earn legitimate rents; the market generator should not erase them because of an overly broad martingale test.

**First deliverable:** an option-value card for storage plus a flexible purchase contract, showing the exercise policy, cash requirement and value lost when each right is removed.

**Acceptance:** under identical worlds and information, the option has consistent value in the contract pricer, scheduler, treasury analysis and tank-capital comparison. A nominal spread without an executable capacity path does not become free money.

### A05 — Synthesize new process and capital configurations

**Existing foundation:** unit models, flowsheets, materials database, certified optimization, capital recourse and turnaround planning.

**New capability:** extend capital selection from evaluating a supplied list to generating feasible process configurations. Search over heat-recovery connections, hydrogen-network changes, tank routing, pretreatment, blending paths, unit additions/conversions and staged construction. Couple the operating flowsheet to installation sequence, outage windows, permit applicability, financing and customer qualification.

A candidate should arrive with a material/energy model, a feasible implementation schedule, domain-qualified performance evidence, an uncertainty-sensitive owner-value calculation and the experiment that would most cheaply resolve its largest decision risk. The goal is to discover valuable designs that are absent from the initial candidate library.

**First deliverable:** constrained synthesis of a small heat/hydrogen/tankage revamp network with two construction stages, evaluated against manually supplied candidates.

**Acceptance:** on a small exhaustively enumerable superstructure, recover the best feasible design or an independently checked gap. On larger cases, produce physically executable candidates with honest bounds and sensitivity. A candidate cannot earn value from an unqualified molecular identity, a missing utility constraint or an impossible outage sequence.

### A06 — Co-evolve policies with independent model and world challenges

**Existing foundation:** foils, exploit search, sealed worlds, independent oracles and planted defects.

**New capability:** a research lane searches jointly over policies, initial conditions and admitted model discrepancies to find a policy that appears excellent under one model but fails under another defensible model. Every exploit becomes a minimal counterexample, an invariant regression and a replacement challenge family. Keep development discoveries separate from sealed confirmation.

Targets should include profitable thermodynamic cycles, rounding extraction, basis-map contaminants, tank quality laundering, horizon-end inventory, self-created infeasibility, stale authority, latent common causes and missing physical-market constraints. Independent model families matter: agreement between two wrappers over the same wrong assumption is weak evidence.

**First deliverable:** an automated search that rediscovers deliberately planted conservation, exposure-score and authority-reservation defects and shrinks each to a small fixture.

**Acceptance:** measure hidden-defect recall, false flags on honest controls, discovery cost and transfer of the resulting defenses to new worlds. No clean search is presented as proof of universal safety. The product is a steadily improving challenge corpus and a map of where policies remain robust.

### A07 — Allocate model fidelity and long-horizon computation by decision value

**Existing foundation:** L1–L3 rungs, basis reduction, event zoom, EVSI, counterfactual budgets and mark-free continuation.

**New capability:** choose additional computation using its expected effect on the decision. Increase thermodynamic fidelity, refine a fast event, add an assay, solve another scenario or extend a continuation only when doing so can change a feasible action, a material value comparison or its qualification status. Share one error budget across material basis, thermo, dynamics and optimization rather than assigning each a disconnected tolerance.

For long-horizon policy comparisons, exploit coupling and regeneration: if two branches reach an appropriately equivalent future state, their remaining value difference may collapse even while absolute company value remains large. Multilevel estimators and control variates can reduce cost, provided their means, bias and uncertainty are explicitly certified.

**First deliverable:** a decision-sensitive model selector that sometimes uses a cheap model and sometimes escalates, plus a small exact-policy continuation benchmark.

**Acceptance:** preserve hard feasibility and decision ranking within registered bounds; compare against always-cheap and always-expensive strategies at equal resources. Any runtime savings must survive evidence capture and uncertainty accounting. A faster answer with an uncounted bias does not qualify.

### A08 — Optimize company coordination through causal experiments

**Existing foundation:** seats, handoffs, stale/unshared constraints, approval queues and Shapley-style attribution.

**New capability:** compare operating protocols: who owns a constraint, when it is published, who receives an exception, when a standing order replaces a meeting, and how review capacity is allocated. The output becomes a proposed company protocol with a causal evidence package, rather than a blame chart.

An intervention must specify what information changes, when it becomes available, what it costs, how actors respond and which later actions remain feasible. In the simulator these are controlled experiments. At a real site, they remain model-conditional until a design supports stronger identification; prospective information trials or bounded staged deployments can supply that evidence.

**First deliverable:** compare centralized versus local procurement and planner/scheduler handoff protocols under the same headcount, attention budget, information and authority limits.

**Acceptance:** isolate the value of the coordination change from more compute, more staffing or hidden future information. Report heterogeneous effects and failure modes. An improved protocol should continue to help across independent worlds and observed deployment conditions within its declared scope.

### A09 — Build a transfer atlas and a decision-specific data fitness service

**Existing foundation:** public archetypes, source registry, private pilots, calibration and claim passports.

**New capability:** answer two questions precisely: where does this model/policy transfer, and what data can support this particular claim today? Map validation across site configurations, crude families, operating ranges, market regimes, information delays and decision classes. A public regional fit grants only the public regional claim it tests; it does not automatically validate a hidden unit parameter or a site intervention.

A DataFitnessCertificate should identify the target, grain, vintage, selection/measurement process, rights, uncertainty and missing observations. It should also rank additional observations by their decision value. If cross-tenant calibration becomes useful, it needs explicit permissions and a declared information-release contract; shared model improvement must not silently export a tenant's protected state.

**First deliverable:** a CVC request that explains why imports support a procurement-response question but not same-month crude charge, then proposes the smallest additional inventory/assay/quote evidence needed.

**Acceptance:** adding future, unauthorized or wrong-grain data cannot improve the admissible historical claim. A synthetic-trained model may produce a qualified real-site prediction through a new transfer-validation record while every synthetic observation retains its original identity.

### A10 — Compile powerful policies with a complete assurance and retirement contract

**Existing foundation:** bounded PolicyIr, Warrant, independent feasibility checking, human-ratified P deployment and separate execution lanes.

**New capability:** emit a policy together with its input domain, invariant assumptions, resource reservations, runtime monitors, fallback conditions, target binding, lease and retirement procedure. Combine structural proofs, exact checks, stress evidence and observed outcomes into an assurance case with explicit dependencies. This can make useful narrow delegation possible even when a centuries-long clean-trial count is the wrong qualification mechanism.

The benefit comes from eliminating or bounding failure modes structurally, then measuring the residual risk honestly. Ten checks that share the same incorrect model are not ten independent assurances. A historical signature establishes what was approved; the local deployment contract establishes whether it may run now.

**First deliverable:** a human-ratified scheduling or information policy with a target-bound package, local envelope checks, monotonic deployment epoch and tested retirement/fallback behavior.

**Acceptance:** stale, wrong-target, expired and revoked packages cannot silently reactivate. All deliberately defective review probes remain inert even if approved. A valid policy continues operating within its qualified envelope, and the system accurately states the revocation latency of a disconnected executor.

### A11 — Make specialty-product qualification and customer reliability endogenous

**Existing foundation:** specialty archetypes, blending, product channels and customer-facing quality obligations.

**New capability:** a product/customer qualification graph linking formulation, process history, test methods, qualification time, substitution rules, service commitments, off-spec remedies and repeat reliability. This creates meaningful demand-side dynamics for lube, asphalt and other specialty operations, rather than simply assigning a premium to a product name.

The economically best action may preserve an approval, maintain a fallback source or avoid losing a customer even when its immediate spot netback is lower. Qualification lead times and reliability investments can then interact with inventory and capital decisions.

**First deliverable:** a specialty product with two customer specifications, a delayed qualification trial and a qualified backup source, evaluated jointly with manufacturing and logistics.

**Acceptance:** an unqualified refinery cannot instantly sell all output into the highest-premium market. A real improvement in product consistency earns value only through the specified customer response. One failed batch and repeated unreliable service can have different consequences without an arbitrary reward bonus.

### A12 — Publish value and resilience frontiers across the whole company

**Existing foundation:** shared utility networks, multi-site worlds, treasury, capital and audit-cost columns.

**New capability:** show the achievable frontier of owner value, reliability, liquidity, emissions, water use, information expense, compute and human attention. Utility feasibility must include pressure, quality, temperature, deliverability and common-cause disturbances, not only aggregate capacity. The cash bridge must reach the actual beneficiary after taxes, minority interests, restricted cash, debt and closure obligations.

This allows a board to inspect meaningful alternatives: more hydrogen flexibility versus less inventory; water reuse versus power exposure; faster agent decisions versus human review capacity; a profitable site intervention versus a parent-level funding constraint. The frontier exposes tradeoffs without hiding them inside a single opaque score.

**First deliverable:** a two-site utility/liquidity disruption study with a fully reconciled parent-value card and equal-resource policy comparisons.

**Acceptance:** common power or cooling-water shocks affect all dependent units consistently; a nominal steam or hydrogen amount without the required delivery conditions is unavailable; cash trapped in one entity does not fund another automatically; frontier points remain feasible when executed and evaluated under their declared uncertainty.

## 7. Revision program and repository evidence

### Revise the contracts before regenerating the schedule

The next plan revision should be organized into coherent changes with explicit consumers. Adding isolated warnings would leave conflicting equations, fixtures and bead acceptance criteria in place. For each package below, change the canonical definition, all dependent examples, the gate predicate, its planted defect and honest control, and the producer dependencies. Then regenerate the work-package and bead views. Preserve historical receipts under their original predicate digests.

| Package | Canonical changes | Principal consumers and affected work | Exit evidence |
|---|---|---|---|
| R1 — Material and quantity contracts | ComponentLayout; amount basis; exact apportionment; element/species balances; physical versus measurement basis | forl-qty, forl-basis, forl-stream, forl-balance, matdb/thermo adapters; M0 material slices and later unit cards | Exact-domain allocation counterexamples, molecular-feasibility checks, round-trip serialization and quantity compatibility |
| R2 — Physics and observation contracts | Enthalpy-reference transforms; total/sensible semantics; test-method identities; ordered history; multirate envelopes; raw observation likelihoods | unitops, tankage, utilities, integrity, observe, recon and property packs | Closed cycles, protocol-specific observables, sub-tick hard constraints, shared-observation covariance |
| R3 — Economic objective and executable commerce | Beneficiary and utility; exposure attribution; RIN incidence; pricing-window sign; contract variants; LCM inputs; ownership/cash waterfalls | market, contract, treasury, ledger, capital, marks and public CVC; G-ACC-02, INV-MKT-06 and relevant value gates | Independent cash-flow oracles, storage/timing cases, NCI attribution, accounting floors/ceilings and delivery-graph arbitrage |
| R4 — Public data and inference | Receipt/charge observation model; immutable payload vintages; action-specific use grants; capability taxonomy; lifecycle evidence | ingest, crosswalk, archetype, public, CVC and revealed-slate validation | Turnaround imports, revised-history replay, mixed lube/fuels site, missing-unit status and lawful-purpose fixtures |
| R5 — Claims, causal inference and qualification | Subject versus origin; typed provenance edges; forecast representations; positive qualification; stopping/dependence contract; real/replay separation; causal interventions | claim, calib, gym, arena, explain, promotion, marks and transfer-validation registry | Probability-of-ever-false-qualification tests, calibration equivalence, observationally equivalent models and causal-avoidability cases |
| R6 — Authority and persistence | Atomic reserve/authorize/outbox; current epochs; inert probes; policy activation/retirement; protected diagnostics; physical CAS/log durability | warrant, signer, store, dispatch, policy export/load, surfaces and human-review studies | Concurrent quota cases, crash matrix, approve-all-probes test, supersession/expiry and hidden-state twin tests |
| R7 — Delivery and executable specification | Per-bead write/read sets; scoped GateRunRef; descriptive WP edges; canonical predicates and oracle arms; branch state machine | registry, xtask, verification runner and every generated table | Missing-producer and stale-scope cases, optional-branch liveness, equivalent-mutant adjudication and generated-text consistency |

R1 and the core portions of R5/R6 should precede durable schema freeze. R2/R3 must precede the first battery that depends on the affected physics or economics. R4 must precede public-data validation claims. R7 should be applied while these packages are being written, because it prevents the regenerated schedule from reintroducing the defects. This is a dependency order for claims and implementation contracts, not a request to suspend independent research.

### Turn each finding into an executable revision record

A useful revision record contains:

1. The old proposition and the exact scope in which it fails.
2. The replacement proposition, including units, time axis, information set and beneficiary where relevant.
3. The canonical schema/equation/predicate that owns it.
4. At least one small counterexample that the old proposition gets wrong.
5. An independent honest control proving the repair still permits useful work.
6. The consuming crates, gate arms, examples and bead producers that must change.
7. The evidence class after the change and the circumstances that invalidate it.

This is particularly important for the plan's repeated “never,” “exact,” “independent,” “current,” “observed,” “probability,” “proof” and “safe” claims. Each should have a specified domain and an observable test of its boundary. A refusal is useful only when it identifies a real information or capability limit; inconsistent types or incorrect gate arithmetic should be repaired rather than institutionalized as refusals.

### Define complete product outcomes alongside the scientific gates

The first commercially coherent workflow should run from a user's decision to its retrospective outcome. For example: select a crude purchase; show delivered economics and uncertainty; check tank, assay, cash, rights and operating consequences; emit an approvable action package; retain the accepted version; reconcile what arrived and what happened; and update the appropriate model qualification. Its evidence should include both technical validity and whether an intended user can make a better decision with it.

Do not infer commercial value from the number of model features or the number of closed beads. Conversely, do not make a narrow first workflow a permanent ban on becoming a native planning, scheduling or simulation product. The system can earn larger operating domains through measured qualification. Keep future interfaces broad enough for A01–A12 while admitting claims at the scope actually tested.

### Avoid recreating the problems during integration

- A new gate must distinguish a valid implementation from the specific plausible error; “the checker returned green” is not sufficient.
- A new independent oracle must not merely copy the same formula or incomplete fixture into another language.
- A scoped failure may close an investigation bead while withholding the capability. Closed issue, complete implementation and current qualified claim are different states.
- A changed model, target configuration, rule edition, dependency closure or forecast law must invalidate precisely the receipts it affects, without rewriting historical evidence.
- A better statistical method must state its assumptions; a more conservative label cannot rescue an invalid sampling model.
- Stronger authority should come from eliminating failure modes, checking executable limits and measuring residual uncertainty. Repeatedly waiting for a lucky clean streak cannot supply that evidence.

## Repository evidence and what it establishes

The following source reads were made during this review. A commit pin here identifies the inspected source; it is **not** an instruction to upgrade FORL automatically, nor a claim that the upstream package was built or qualified in this workspace.

| Repository | Inspected commit | Evidence and implication |
|---|---|---|
| asupersync | `3b67788057ca9c5577d3885f727f2d4a74fac6a3` | Cargo manifest/source contract supports the 0.7.0 runtime side of the planned isolation. [Manifest](https://github.com/Dicklesworthstone/asupersync/blob/3b67788057ca9c5577d3885f727f2d4a74fac6a3/Cargo.toml) |
| fastmcp_rust | `b560b529d6d323ed1ffee605c2ad1468636131cb` | Manifest still pins asupersync `=0.6.2`. This supports retaining the MCP runtime island. [Manifest](https://github.com/Dicklesworthstone/fastmcp_rust/blob/b560b529d6d323ed1ffee605c2ad1468636131cb/Cargo.toml) |
| frankensqlite | `b6586d7a50645dbda4e94afb06d4a3a2c789a2ab` | Current source uses asupersync 0.7.0 while its manifest warns that published 0.5.1 uses 0.6.2. Version number alone is insufficient dependency identity. [Manifest](https://github.com/Dicklesworthstone/frankensqlite/blob/b6586d7a50645dbda4e94afb06d4a3a2c789a2ab/Cargo.toml) |
| frankenscipy | `620d9a77e501480ed9461d721a89bf34aefc43bc` | LP source describes bounded primal revised simplex and predictor-corrector IPM, with no presolve; API method names do not prove a HiGHS implementation. [LP source](https://github.com/Dicklesworthstone/frankenscipy/blob/620d9a77e501480ed9461d721a89bf34aefc43bc/crates/fsci-opt/src/linprog.rs) |
| frankensim | `986403454878a41ae315d4b88664c863264c00d8` | Source-bound partial molar calorics are a concrete reuse opportunity for selective material/energy transfers. The caller still owns ideal references and phase/domain admission. [Partial calorics](https://github.com/Dicklesworthstone/frankensim/blob/986403454878a41ae315d4b88664c863264c00d8/crates/fs-thermochem/src/eos/peng_robinson/partial_caloric.rs); [interval contract](https://github.com/Dicklesworthstone/frankensim/blob/986403454878a41ae315d4b88664c863264c00d8/crates/fs-ivl/CONTRACT.md) |
| franken_chemistry | `e397f7ec45a36a66f9d960ab9896b151fa48e0d8` | README and root inventory explicitly describe a plan-only repository. Protocol-specific observables and ordered histories are design coordination opportunities, not currently reusable production crates. [README](https://github.com/Dicklesworthstone/franken_chemistry/blob/e397f7ec45a36a66f9d960ab9896b151fa48e0d8/README.md) |
| franken_accounting | `f32c64a610fc1a3ab19f950d4f98057927ee29f9` | External-subledger code verifies canonical gross folding of submitted detail; it expressly does not prove source completeness. Its unit registry has the original 13 definitions and no BBL60. [Subledger](https://github.com/Dicklesworthstone/franken_accounting/blob/f32c64a610fc1a3ab19f950d4f98057927ee29f9/crates/fa-journal/src/external_subledger.rs); [units](https://github.com/Dicklesworthstone/franken_accounting/blob/f32c64a610fc1a3ab19f950d4f98057927ee29f9/registries/units.toml) |
| franken_mining | `d3f733413703b933b2717d66730f43caa3bedac4` | README describes working CLI decision workflows and separately keeps full M0 assurance open. Its purchase/hold/defer, shared-capacity and liquidity examples are useful product patterns; their described execution was not rerun here. [README](https://github.com/Dicklesworthstone/franken_mining/blob/d3f733413703b933b2717d66730f43caa3bedac4/README.md) |
| agentic_coding_flywheel_setup | `f666028ed74b82cfc1fc492d00ac06ad6bc16db1` | DSR lesson documents an existing local/remote release option. Choosing it is a proposed reuse decision, not an inferred user mandate. [Lesson](https://github.com/Dicklesworthstone/agentic_coding_flywheel_setup/blob/f666028ed74b82cfc1fc492d00ac06ad6bc16db1/acfs/onboard/lessons/36_dsr.md) |

The attempted read of `Dicklesworthstone/franken_oil_refining` returned 404 through the connected access path. That establishes only that it was unavailable through that path; this review therefore treats the attached plan as the authoritative FORL snapshot and does not infer the repository's existence or private access status.

### Remaining questions that need evidence, not invented certainty

Several recommended interfaces deliberately expose a question rather than presume an answer: the cost of full evidence capture at the target throughput; the transferability of public archetypes to site-level decisions; the availability and terms of particular commercial historical series; the physical error bound of each reduced-order model; the useful power of real qualification data; and the execution behavior of each incumbent policy loader. These questions can be resolved through the experiments and contract tests specified above. None is a reason to replace the full project with a static dashboard or a permanently narrow demonstrator.
