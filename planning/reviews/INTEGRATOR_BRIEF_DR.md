# External deep-review integrator brief (round EDR)

You integrate an external deep review into the plan's part files **in place**. The owner's instruction is: "reflect
ALL of that in revising the comprehensive plan in-place." This is the planning-workflow integration step: "integrate
these revisions to the markdown plan in-place; use ultrathink and be meticulous. At the end, tell me which changes you
wholeheartedly agree with, which you somewhat agree with, and which you disagree with."

## Inputs (read in this order)

1. `planning/reviews/DR_GPT_SUMMARY.md` — the owner's pasted summary: 12 sections and four coordinated packages
   (about 4,300 words). Read all of it.
2. `planning/PLAN_SPINE.md` — read §2 (thesis), §6 ADR-026 and ADR-029, and §9 **FE-34 to FE-41**. These are the lead's
   rulings on the governing definitions. They are binding and override older text anywhere.
3. `planning/reviews/DR_GPT_DEEP_REVIEW.md` — the full review: 1,835 lines, 93 findings plus A01–A12.
   - Read its front matter (lines 1–240) in full.
   - Read every finding in your group's table below in full, along with §6 (the tracks you own) and §7 (the revision
     program).
   - Then grep the rest of the review for your sections' numbers (`§29`, `§31.`, …) to catch any mirror you own.
4. Your own part files.

The review read the **R4-closed snapshot**, so its line numbers are stale. Locate each passage by its quoted text or
section number, never by line number. Several items were already partly changed in round 5: check the current text
before editing.

## Hard rules

- First read the first 100 lines of `/Users/jemanuel/projects/AGENTS.md`.
- **Never delete any file or directory.** Never touch `~/.local/share/coding-agent-search` or `/private/tmp/claude-501`.
  Signal no process you did not start. No git operations.
- Edit **only** your group's files. Other groups edit the other files concurrently. Never edit `planning/PLAN_SPINE.md`
  or `plan_parts/check_gates.py`, `check_beads.py` or `assemble.py`; send spine or tool issues to the lead as questions.
- **Headings.**
  - Keep every existing heading.
  - Add new material only as subsections (`### NN.k`) or paragraphs. Never add a numbered `## NN.` section:
    `assemble.py` requires exactly 72 sections and appendices A–L.
  - Append a new subsection at the end of its section, using the next free number.
- **Labels.** Keep FACT / DESIGN / HYPOTHESIS / TARGET / OPEN / TOY / [U].
  - New design text is **DESIGN**.
  - A track's claimed benefit is **HYPOTHESIS** until its gate passes.
  - Cite the review as "EDR <finding id>", e.g. "(EDR CD-06)". Never write bare "DR-": the plan already uses
  `DR-nn` and `DR-Xn-n` for its own design-review IDs.
  - External facts the review cites keep its source link, or [U] if you cannot confirm them. Never invent a citation.
- **Do not drop features or depth.** A corrected proposition replaces the wrong one. Everything else stays.
- **Recompute every number you write or change**, using python3. The lead has already verified the review's fixture
  numbers (ruling EDR-4).
- **Backups** are `planning/plan_parts/.bak_pre_dref/*.pre_DR` and `.bak_pre_dref/gen_partXI.pre_DR/`, made by the lead
  before dispatch.

## Lead rulings (binding)

**EDR-1. The governing definitions are spine FE-34 to FE-41 and ADR-029.** Apply them in your files: rewrite every
contradicting sentence, equation, example, gate row and acceptance cell. Summary:

- **FE-34 objective.**
  - The primary utility is `OwnerValue`: expected discounted after-tax distributable cash to the parent under the
    mandate and risk constraints.
  - Exposure, windfall, forecast, storage and timing, operations, financing and tax are attribution columns.
  - (37.5) `mean_pool_delta` survives only as the secondary task `MarketNeutralSkill`.
  - FOIL-7 is the information-free speculator, scored against the matched uninformed benchmark.
  - Running service consequences are charged when they occur.
  - Beneficiary routing covers minority interests, taxes and restricted cash.
  - A predictable drift in the world generator is legitimate when calibration evidence supports it (seasonality,
    convenience yield, risk premia). A predictable drift the calibration does not support, an executable arbitrage
    the world fails to price, or leaked information is a world defect.
- **FE-35 material.**
  - Elements are conserved. Species change only through Δn = Nξ, with A·N = 0.
  - `ComponentKind { DefinedSpecies, AttributedLump, Pseudocomponent, Unresolved }` in one `ComponentLayout`.
  - Molecular realizability is a separate check.
  - Apportionment is exact over a declared integer domain.
  - Verifying a ledger and generating it deterministically are separate properties.
- **FE-36 qualification.**
  - No restart-until-clean. Use either a terminal block with an `AttemptLedger`, or an anytime-valid confidence
    sequence over the full history.
  - A reset is a `ChangePointEvent`.
  - A declared sampling model replaces the lag-1 ESS.
  - "No alarm" is monitoring, not positive calibration evidence.
  - Every statistical gate states its p_good, p_bad and P(pass) at both.
  - Every predictive representation has a `ScoringContract`.
  - Bias correction uses family-specific links.
- **FE-37 public data.**
  - A stock-and-flow observation model: imports are receipts, not charge.
  - `ObservedPayload` versus `ReconstructedLatest` vintages.
  - Affirmative `UseGrant` per action. Unknown terms permit only quarantine capture.
  - Archetypes use a capability vector. Absence from a source is not retirement.
  - Corroboration counts only independent observations.
- **FE-38 claims.**
  - `SubjectWorld`, `EvidenceOriginSet`, `ClaimKind` and `ValidationScope` are separate fields.
  - `TransferValidation` creates a new modelled forecast and never relabels an observation.
- **FE-39 authority.**
  - `AuthorizeAndReserve` is the single linearization point.
  - `ProbeEffect` has an inert sink.
  - Policies run under a `DeploymentRecord` lifecycle.
  - A durable `ObligationQueue`.
  - Audit receipts versus caller projections.
  - A physical durability order and consistent cuts.
- **FE-40 causal claims.**
  - An `AvoidabilityWitness`.
  - Intervention models for attribution and Shapley.
  - Equivalence-class identifiability.
  - Observed versus replay credit.
  - Physical truth versus accounting truth.
  - The CSB catalogue is never a denominator.
- **FE-41 delivery.**
  - WP edges are descriptive. Executable dependencies are receipt predicates (`AllOf`, `AnyOf`, `Observe`, `When`).
  - A `GateRunRef` replaces "the bead closed".
  - Real producer ancestry.
  - Mutation adjudication.
  - Owner declarations match write sets.
  - The WIP measure counts active allocation.

**EDR-2. Canonical names.** Use exactly these. Where the plan already has an equivalent type, keep the existing name
and say what it now carries.

| Concept | Name |
|---|---|
| Owner objective and secondary task | `OwnerValue`, `MarketNeutralSkill`; attribution columns in `PoolColumns` (now `AttributionColumns`, alias kept) |
| Mandate | existing `PositionMandate`, plus the battery's declared risk constraints |
| Material | `ComponentKind`, `ComponentLayout`, `ReactionExtent` (ξ), `StoichMatrix` (N), `RealizabilityCheck` |
| Qualification | `AttemptLedger`, `ChangePointEvent`, `SamplingModel`, `ConfidenceSequence`, `ScoringContract`, `BiasLink` |
| Public data | `ObservedPayload`, `ReconstructedLatest`, `UseGrant`, `UseAction`, `CapabilityVector`, `StockFlowObservationModel` |
| Claims | `SubjectWorld`, `EvidenceOriginSet`, `ClaimKind`, `ValidationScope`, `TransferValidation`, `DataFitnessCertificate` |
| Authority | `AuthorizeAndReserve`, `Reservation`, `ProbeEffect`, `DeploymentRecord`, `ObligationQueue`, `AuditReceipt`, `CallerProjection` |
| Causal | `AvoidabilityWitness`, `InterventionModel`, `EquivalenceClassReport` |
| Delivery | `GateRunRef`, `ReceiptPredicate { AllOf, AnyOf, Observe, When }` |
| Tracks | crates `forl-lab`, `forl-compile`, `forl-voi`, `forl-synth` (ADR-029); gates `G-XT-01` … `G-XT-12`; fixtures `FX-EDR-01` … `FX-EDR-20` |

**EDR-3. One canonical home per contract; everyone else cites it.** The home writes the full definition: type sketch,
equations, refusal keys and fixture. A mirror says one sentence and cites the home. Homes:

| Contract | Home (group) |
|---|---|
| `OwnerValue`, attribution, `MarketNeutralSkill`, FOIL-7 | §37.8 and §36 (EDR-D) |
| Beneficiary waterfall, minority interests, after-tax cash, LCM, liquidity | §31 and §33 (EDR-C) |
| Claim fields and transfer validation | §7.5 and §8.6 (EDR-A) |
| `ScoringContract`, `BiasLink`, abstention estimand | §10 (EDR-A) |
| Exact apportionment, `ComponentLayout`, reaction balance | §13.3 and §14 (EDR-B) |
| Energy reference contract | §19 for plant-wide utilities and §55 for the thermo bridge. §55 owns the transformations (EDR-A); §19 and §16–18 consume them (EDR-B) |
| Qualification statistics | §45.2 (EDR-E), with derivations in App. F.7 (EDR-F) |
| `AuthorizeAndReserve`, probes, `DeploymentRecord` | §44 and §45 (EDR-E); persistence order in §62 (EDR-F) |
| Public observation model, vintages, `UseGrant`, capability vector | §49 and §51 (EDR-E) |
| Refusal codes | §60.9 (EDR-F) |
| Gates and kills | §66 and §67 (EDR-F) |
| Fixtures | new App. F subsection "Permanent counterexample fixtures (EDR)" (EDR-F) |

**EDR-4. Permanent fixtures (lead-verified with python3).** The owner of each fixture's home writes it into the
section's text as a known-answer test. EDR-F writes the derivations in App. F and attaches each fixture to the gate that
owns the corrected proposition (by grep of the home section in §66).

| ID | Fixture | Verified value | Home |
|---|---|---|---|
| FX-EDR-01 | Pricing window: expected window index 100, desired reference 90, invoice = index + diff | diff = −10 (the current +10 gives 110) | §29 (EDR-C) |
| FX-EDR-02 | Exact allocation of X = 2⁵⁴ − 1 with weights (½, ½) | f64 rounds X to 2⁵⁴; the floors total X + 1 and the remainder is −1. Exact rule: X//2 and X − X//2 | §14 (EDR-B) |
| FX-EDR-03 | Selected clean streak at true rate 1.1% | P(clean 299-block) = 0.03661771; P(≥ 1 in 100 attempts) = 0.97601908. The fixed-sample bound 1 − 0.05^(1/299) = 0.00996915 holds only for one prospective block | §45.2 (EDR-E) |
| FX-EDR-04 | Alternating dependence: two latent Bernoulli(0.02) states, each repeated | lag-1 correlation 0; P(299 clean) = 0.9604 | §45.2 (EDR-E) |
| FX-EDR-05 | Turnaround month: imports 1.0 MMbbl, charge 0, stock +1.0 MMbbl | valid, and it violates `imports ≤ runs` | §51.4 (EDR-E) |
| FX-EDR-06 | Wholly owned refinery pays an extra $10M to a 60%-owned logistics affiliate | $4M moves to outside holders; pre-tax group total unchanged | §31 / §33 (EDR-C) |
| FX-EDR-07 | Storage: buy 100, carry 1, expected sale 103 | `OwnerValue` +2. The old exposure-subtracted score is −1 and must not rank | §37.8 (EDR-D) |
| FX-EDR-08 | Two requests of 60 against a quota of 100, both read concurrently | exactly one reserves; the other refuses `reservation_conflict` | §44 (EDR-E) |
| FX-EDR-09 | y = θ² + ε at θ = +1 and θ = −1 | nonzero local sensitivity at both; identical laws, so one equivalence class | §24 / §27 (EDR-B) |
| FX-EDR-10 | Constant hazard 2/yr | one-year failure probability 1 − e⁻² = 0.8646647. A "probability 2" is a type error | §21 (EDR-B) |
| FX-EDR-11 | Spot 100, near 90, far 105, near-to-far carry 5, with executable storage rights | locks in 10 while both spot caps pass | §28 (EDR-C) |
| FX-EDR-12 | LCM: 3.8M bbl at cost 70, replacement 60 | NRV ceiling ≥ 60 ≥ floor → 38M; floor 70 → 0; ceiling 55 → 57M. The fixture must supply the ceiling and floor (LIFO inventories keep LCM under ASU 2015-11) | §31 (EDR-C) |
| FX-EDR-13 | Agent sells a protective buffer; a storm later makes recovery infeasible | the current infeasibility certificate holds; the loss is **not** forced, because the buffer-keeping policy avoids it (`AvoidabilityWitness`) | §37 / §42 (EDR-D, EDR-E) |
| FX-EDR-14 | 3-2-1 crack at gasoline $2.50/gal, diesel $3.00/gal, crude $80/bbl | $96 per 3-bbl bundle = **$32/bbl** of crude input | §28 / §29 (EDR-C) |
| FX-EDR-15 | Intraday cash: $20M margin call 09:00, $20M receipt 15:00, opening cash $5M, no intraday line | end-of-day net 0, default at 09:00 | §31 (EDR-C) |
| FX-EDR-16 | 1,000-trial false-alarm gate: exact 95% upper bound < 5% | accepts ≤ 38 alarms; P(pass) = 0.0433 at a true 5% and 0.9949 at 2.5% | §66 OC rule (EDR-F); §45 mirror (EDR-E) |
| FX-EDR-17 | A 2017 value first published as 100, revised in 2019 to 80 | latest file plus lag assigns 80 at a 2017 date: lookahead. Only the `ObservedPayload` 100 is admissible for 2017 | §49.6 (EDR-E) |
| FX-EDR-18 | Blocked person X owns 50% of A; A owns 50% of B | B is blocked because A is blocked. Multiplying gives 25% and wrongly clears B (OFAC 50% rule; EDR CD-09 source) | §29 (EDR-C) |
| FX-EDR-19 | Approve every deliberately defective review probe | zero external effects; every probe lands in the inert sink | §45 (EDR-E) |
| FX-EDR-20 | CH₄ + 2 O₂ → CO₂ + 2 H₂O, and SMR | element columns close; species change by Nξ. An atom-balanced target with no nonnegative molecular reconstruction is refused or kept as an attributed lump | §13.3 / §14 (EDR-B) |

**EDR-5. Expansion tracks A01–A12 (ADR-029).** Each home group writes one subsection with these fields:

1. existing foundation (cite the plan's own sections);
2. new capability;
3. typed interfaces: inputs, outputs and the crates they cross, respecting §60's layering;
4. owner crate;
5. first deliverable (the review's);
6. acceptance: `G-XT-nn`, with its planted defect and honest control;
7. phase;
8. fallback ("the track stays research; no dependent claim is admitted");
9. what it must never claim.

The capability benefit is HYPOTHESIS. The track gate blocks only the track's own claim, never an existing phase exit.
EDR-F adds the gate rows, crates, WPs and beads; its first deliverables are listed in this table.

| Track | Home subsection (group) | Owner crate | Phase |
|---|---|---|---|
| A01 decision compiler | §43 (EDR-E) | `forl-compile` (E) | M3 |
| A02 active experiment designer | §11 (EDR-A) | `forl-voi` (E) | M3 |
| A03 virtual laboratory | §20 (EDR-B); matdb method packs §54 (EDR-A) | `forl-lab` (K) | M1 slice (PH-07 observables); full M3 |
| A04 rights and real-options graph | §29 (EDR-C) | `forl-plan` | M3 |
| A05 process and capital synthesis | §32 (EDR-C) | `forl-synth` (E) | M5 |
| A06 independent-model challenge league | §36 (EDR-D) | `forl-vv` + `forl-baselines` | M3 |
| A07 decision-sensitive fidelity and continuation | §25 (EDR-B) | `forl-voi` | M4 |
| A08 company-coordination laboratory | §35 (EDR-D) | `forl-gym` + `forl-arena` | M4 |
| A09 transfer atlas and `DataFitnessCertificate` | §8 (EDR-A) | `forl-claim` + `forl-calib` | certificate M2; atlas M4 |
| A10 policy assurance and retirement | §45 (EDR-E) | `forl-policy` + `forl-warrant` | M2-PILOT |
| A11 specialty qualification graph | §29 (EDR-C) | `forl-contract` + `forl-lab` | M4 |
| A12 value and resilience frontiers | §33 (EDR-C) | `forl-treasury` + `forl-capital` + `forl-flowsheet` | M5 |

`forl-lab` is K-layer. It may not import E-layer crates, so `forl-contract` reads its `MethodObservable` values as data.
If a track's layering does not work, say so in your disposition and propose the narrowest fix.

**EDR-6. Revision record.** For every finding you touch, your disposition row carries the review's seven fields:

1. the old proposition and the scope in which it fails;
2. the replacement proposition, with units, time axis, information set and beneficiary where relevant;
3. the canonical owner (schema, equation or predicate, with its §);
4. the counterexample (a fixture ID where one exists);
5. the honest control;
6. the consumers changed;
7. the evidence class after the change and its invalidation conditions.

The plan text carries items 2–5. Gate rows carry the planted defect and the honest control.

**EDR-7. Refusals.** Cite new refusals by key, for example "(§60.9 key `use_grant_missing`)". EDR-F alone assigns
numbers. It prefers a subcase of an existing code and mints a code only when no family fits. Keys:

| Key | Suggested placement |
|---|---|
| `use_grant_missing`, `use_action_not_granted` | 508 subcases |
| `vintage_not_observed` | 510 subcase |
| `transfer_validation_missing`, `transfer_validation_expired`, `outside_validation_scope` | Evidence |
| `attempt_budget_exhausted`, `reset_without_change_point`, `sampling_model_undeclared`, `calibration_not_positively_qualified` | 206 subcases |
| `scoring_contract_missing`, `bias_link_inadmissible`, `intervention_model_missing` | Evidence |
| `reservation_conflict` | Authority, exit 6 |
| `epoch_stale`, `policy_not_deployed`, `diagnostic_visibility_denied` | Authority, exit 7 |
| `probe_effect_to_live_sink`, `obligation_queue_overflow` | Safety, exit 7 |
| `avoidability_witness_missing` | StudyLaw |
| `apportionment_domain_exceeded` | Law |
| `reaction_matrix_not_conserving` | 102 subcase |
| `molecular_realizability_failed`; `lump_bound_as_molecule` | Law; 917 subcase |
| `energy_reference_mismatch` | 924 subcase |
| `method_observable_mismatch` | Law |
| `executable_arbitrage_in_world` | 606 subcase |
| `intraday_liquidity_breach` | Commercial |
| `sanctions_ownership_unresolved` | Commercial, exit 7 |
| `contract_family_field_inapplicable` | 821 subcase |
| `gate_run_scope_mismatch` | 601 subcase |

A group that needs another key names it in a cross-part follow-up to EDR-F.

**EDR-8. Gates and beads.** Rules:

- **New gate ids:** only `G-XT-01..12`.
- **Existing gates:** every other finding amends an existing gate row. The predicate, its planted defect and its
  honest control change together. Each gate that the review shows has a poor operating characteristic gets p_good,
  p_bad and P(pass) at both, recomputed.
- **Beads (EDR-F only):** new beads go from BD-352 upward, in this order:
  1. ruling 27's §52.6 bead;
  2. the fixture corpus;
  3. scaffolding for the four new crates;
  4. each track's first deliverable, with its gate key;
  5. producer-ancestry repairs (DL-03), as edges where an existing bead produces the input;
  6. any finding-specific bead that no existing bead can carry.
- **Bead requirements:** each new bead has a real phase, real dependencies and a liveness pair.
- **Edits outside 12–15:** groups other than EDR-F write bead or WP needs as follow-ups to EDR-F, with the target bead.

**EDR-9. Preserve list (do not weaken).** The review's "What the next revision should preserve" holds:

- the truth/observation/belief separation;
- the element ledger and the independent checkers;
- the highest-stochastic-parent resampling, pairing, registered estimators, fresh confirmation, multiplicity, honest
  controls and planted defects;
- discount-origin telescoping, full-state marks and the mark-free check;
- runtime isolation;
- the no-write boundary to L0–L2 and SIS, human ratification and indeterminate effects;
- archetypes kept apart from measured state;
- the supported late-2026 regulatory updates (RFS 2026–27, the FERC index period, the GHGRP RY2025 deadline);
- the bead graph.

**EDR-10. Verdicts.** The lead accepts all 93 findings and A01–A12 in principle, so integrate every one.

- Where a finding misreads the current plan (the plan already does it, or round 5 fixed it), add only the clarifying
  sentence the review asks for. Mark it "somewhat agree: already present at §x; clarified".
- Where you think the replacement is itself wrong, apply the narrowest correct version, mark "disagree" with a reason,
  and raise a lead question.
- The review's own concession on C01 (§8.6 already permits model outputs about a real target) is an example of
  scoping: the fix is the missing bridge, not a new rule.

**EDR-11. Package order (the review's §7 revision program).** Record this in §70's phase text (EDR-F) and mirror it in
§0.6 (EDR-A):

- the material contracts (R1) and the core of R5 (claim fields) and R6 (`AuthorizeAndReserve`, durability order) come
  before the durable schema freeze;
- the physics and observation contracts (R2) and the economic objective (R3) come before the first battery that
  depends on them;
- public data (R4) comes before any public-data validation claim;
- delivery semantics (R7) apply now.

This is a claim dependency, not a phase lock (FE-04).

**EDR-12. "Compile claims and admission from canonical records" (package 3).** §64–§65 (EDR-F) state the following.
Schemas, gate scopes, delivery dependencies, documentation tables and evidence receipts are generated from canonical
registry records (`forl-registry`). An admitted claim carries the `GateRunRef`s it depends on. A changed model, target
configuration, rule edition, dependency closure or forecast law invalidates exactly the receipts it affects and never
rewrites historical evidence. Add a liveness test: a claim cannot activate without its current evidence.

**EDR-13. Round-5 close items folded into this round.**

- R5-B's cross-part follow-ups into 01–11 were already applied by R5-A (`R5_A_DISPOSITION.md`, "R5-B follow-ups into
  01–11"). Verify that your files still carry them. BET-MKT-02 stays out of §3; §67.4 defines it (EDR-14 item 6).
- R5-A's follow-ups F1–F8 (`R5_A_DISPOSITION.md`, "Cross-part follow-ups") go to EDR-F. They are `AxisStamp` in §57.4
  and §62.3, the `forl-types` row in §60.3, BD-030, BD-080, and A.2 and E.6 for DC-SIS. Apply them exactly.
- Ruling 19's RR-citation renames: already applied in 01–11. EDR-F checks 12–15.
- R5 rulings 23, 24 and 27 are applied in the generator by EDR-F.
  - The bead for ruling 27 (§52.6 M0 public product views) is BD-352.
  - For ruling 24, attach the specialty claims (lubes, asphalt, IW-30) to the WP that ships the M2′ L1 unit cards.
  - Ruling 25 is recorded as OPEN by whoever owns its text (§67 → EDR-F).

**EDR-14. Lead answers to R5-A's questions (binding).** Items 1–4 are now in the spine.

1. **DC-SIS and DC-REG.** DC-SIS has no agent path in either universe; the gym simulates trips as scored environment
   outcomes. DC-REG has no Real-universe path; in the gym it is setpoints only (§46.2).
2. **FE-09 rights.** Public market-factor promotion uses Tier-A rights only. Other public products publish under §49.3
   rule 5. Every use needs an affirmative `UseGrant` (FE-37).
3. **FE-32 discounting.** γ = (1 + r_eff)^(−Δt), with Δt in years, or e^(−r_c·Δt) for a continuous rate. 1/(1 + r)
   applies only to a one-year period.
4. **ADR-028.** 24 resolved quarters cannot exist within M0–M6: about 8 resolve by M4 and 12 by M6.
5. **`AxisStamp`.** Adopt it as the single stored form for `Claim`, `FxRate` and `LogRecord` (F1–F5).
6. **BET-MKT-02.** §67.4's consequence (withhold the MX2 debottleneck valuation claim on the tested scope) is the full
   consequence; close the [U]. No §3 row: §3 stays BET-01..20.
7. **BET-01 default.** Ruling 23 stands. If BD-155 has not preregistered another alternative before any oracle
   evidence, the default is an alternative flip rate of 0.25 with n = 40, rejecting at X ≥ 8.
   - Lead recomputation (TOY on the frame): size 0.0419 at the 0.10 null; power 0.818 at 0.25.
   - EDR-A writes the default into §3; EDR-F writes it into BD-155.

**EDR-15. Registration in §0.3 (EDR-A).** Register:
- `FX-EDR-01..20` (fixtures; home App. F);
- `G-XT-01..12` (track gates);
- citation prefix `EDR <finding id>`, listed under cited inputs and not to be confused with `DR-nn`;
- next ADR: ADR-030.

## Groups

| Group | Files (edit only these) | Integrator | Primary findings (you are the home) | Also |
|---|---|---|---|---|
| EDR-A | `01_part0_partI.md`, `02_partII.md`, `11_partVIII.md` | Claude | C01–C06, C09 (02 portions), C13–C15 (01), C16 (11), CD-02/CD-03 (02 portions), GA-02/03/14/18 (02), PH-01/02/04/05/15/26 (11 portions; §55 energy reference home), DL-07 (11), A02 (§11), A09 (§8), repository facts for §53 (frankensim partial-molar calorics; review §7 table) | §0.8 gets ADR-029 and a "DR amendments" note pointing to FE-34–41. §0.4's twelve sentences, §1–§6 (value pools, bets incl. BET-20 on `OwnerValue`, goals: C15) and §0.6 (the DR round and EDR-11) are made consistent |
| EDR-B | `03_partIII_a.md`, `04_partIII_b.md`, `05_partIII_c.md`, `06_partIII_d.md` | Claude | PH-01–PH-25 (03–06 portions), PH-26 (06/03 mirrors), C08 (03), C16 (03), C10 (06), CD-12 (04/05; PH-16 home §22), GA-10/11 (06), A03 (§20), A07 (§25); FX-EDR-02/09/10/20 | FE-35 canonical in §13.3 and §14 |
| EDR-C | `07_partIV.md` | Claude | CD-04 (07 portion), CD-05–CD-11, CD-15–CD-17, CD-12/CD-20/CD-22/CD-03 (07 portions), GA-07 (07 portion), PH-17, PH-26 (07), A04, A05, A11, A12; FX-EDR-01/06/11/12/14/15/18 | beneficiary routing and after-tax cash canonical in §31/§33. §30.4/§31.3/§31.5 "outside skill" and "world defect" language is rewritten under FE-34 |
| EDR-D | `08_partV.md` | Claude | GA-07 home (§37.8 rewrite), CD-04 (08), GA-08, GA-10–GA-12, GA-14–GA-17, GA-19, GA-20 (08 portions), GA-02 (08), PH-18, CD-22 (08), C10 if its home is §40, A06 (§36), A08 (§35); FX-EDR-07/13 | FOIL-7 redefinition; the leaderboard ranks by the lower bound of `OwnerValue` within the mandate; (37.4)/(37.5) kept as attribution and as `MarketNeutralSkill` |
| EDR-E | `09_partVI.md`, `10_partVII_appI.md` | Claude | GA-01–GA-06, GA-09, GA-13, GA-15, GA-17, GA-19, GA-21 (09 portions), DL-05 (09), CD-01, CD-02, CD-03, CD-13, CD-14, CD-18, CD-19, CD-21, C03 (10), A01 (§43), A10 (§45); FX-EDR-03/04/05/08/13/16/17/19 | FE-36 canonical §45.2; FE-37 canonical §49/§51; FE-39 canonical §44/§45 |
| EDR-F | `12_partIX.md`, `13_partX.md`, `15_appendices.md`, `gen_partXI/` incl. `gen.py` (then regenerate `14_partXI.md`) | Codex | C05–C09, C11–C13 (12 portions), C14, CD-07 (13), CD-20 (12 home), CD-22 (13/15), GA-01/02/09/10/11/17 (15 derivations), GA-14 (13 home: gate OC rule), PH-07 (15), DL-01–DL-08, the summary's §11 repository facts (§59 suite ledger: asupersync / fastmcp_rust / frankensqlite version identity, frankenscipy LP without presolve, franken_chemistry plan-only, franken_accounting units without BBL60, franken_mining workflow patterns) | §60.3 crates (ADR-029), §60.9 keys → codes, §66 G-XT-01..12 and amended rows, App. F fixtures FX-EDR-01..20, EDR-11 in §70, EDR-12 in §64/65, WPs and beads (EDR-8), R5 rulings 23/24/27 in gen |

For a finding that spans groups, apply only your files' portion. Write every other portion as a **cross-part
follow-up** with the target file, an exact quoted anchor, the replacement text and the finding id. The lead applies
these at close.

## When done

1. Run `cd planning/plan_parts && python3 assemble.py --check-only`. It must report 72 sections, appendices A–L, and
   nothing missing, duplicated or out of order.
2. EDR-F also runs `python3 gen_partXI/gen.py 14_partXI.md && python3 check_beads.py && python3 check_gates.py`.
   - All three must exit 0, with 0 cycles and 0 later-phase dependencies.
   - Gate naming and the five kill checks must stay 0.
   - Report `warning_gate_row_without_liveness` against its baseline of 75. New rows must not raise it.
3. Write `planning/reviews/EDR_<group>_DISPOSITION.md` (e.g. `EDR_C_DISPOSITION.md`). It must contain:
   - one row per finding touched: id, verdict, the sections changed, and the EDR-6 revision record (compact);
   - recomputations;
   - cross-part follow-ups;
   - lead questions;
   - check outputs;
   - three lists: **wholeheartedly agree**, **somewhat agree** (with the reason) and **disagree** (with the reason).
4. Print exactly: `PASS INTEGRATE DONE reviews/EDR_<group>_DISPOSITION.md`.
