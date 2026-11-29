# EDR-B disposition: Part III (03–06), §13–§27

Integrator EDR-B. Files edited: `plan_parts/03_partIII_a.md`, `04_partIII_b.md`, `05_partIII_c.md` and
`06_partIII_d.md`, and no others. Brief: `reviews/INTEGRATOR_BRIEF_DR.md`. The review is cited as "EDR <id>"
throughout, and no bare "DR-" was written for a review id (grep count 0 in all four files). Every pre-DR heading is
kept (verified against `.bak_pre_dref/*.pre_DR`). Six subsections are new: §13.15, §14.13, §19.11, §20.13, §22.11
and §25.10. The four DRAFTER NOTES fences are byte-identical to the backups. No new gate id was minted outside
G-XT-03 and G-XT-07; every other finding amends an existing gate row, changing its predicate, planted defect and
honest control together.

The lead ruling on A03 is applied. The value types `MethodObservable` and the method id (method, edition, sample
identity, measured or estimated status, uncertainty and domain limits) live in K0 `forl-claim`. `forl-lab` (K)
produces them. `forl-contract` and the A11 graph consume them as data, and neither imports `forl-lab`. The
coordinator's instruction is also applied: §26.2 now defines the operational filtration (reusing §32.3's) and the
execution-projection certificate that EDR-C's §32.3 cites.

## 1. Finding rows (EDR-6 seven-field record, compact)

Key: (1) the old proposition and where it fails; (2) the replacement; (3) the canonical owner; (4) the
counterexample or fixture; (5) the honest control; (6) the consumers changed; (7) the evidence class and what
invalidates it.

| ID | Verdict | Sections changed | Record |
|---|---|---|---|
| PH-01 | Wholeheartedly agree | §13.3 (apportionment paragraph, worked example, FX-EDR-02 block), §13.10, §13.11, §13.13, §14.5, §14.11 (prolongation and thermo return), §14.13, §16.2.4 step 3 | (1) "Largest remainder over f64 quotas is exact." This fails for X ≥ 2⁵³ and near `i64::MAX`. (2) Canonical integer weights w_j = round-half-even(f_j/Σf·D_card); checked `i128` quotient and remainder with 0 ≤ R < recipients asserted; ties broken by stable `ComponentIx`; signed columns apportion \|X\|; nested sub-accounts handled; an `ApportionmentReceipt` is recorded. (3) §14.13 (six-step rule; `forl-balance` K2). (4) FX-EDR-02, `i64::MAX` over (1,1,1), X = 6 over (1,1,1,1) and the domain test set; outside the domain the §60.9 key `apportionment_domain_exceeded` applies. (5) 1,000,001 over (4127, 3311, 2562)/10⁴ gives (412,701, 331,100, 256,200). (6) §13.3 kernel steps, §14.5 property tests, §14.11 maps, §16.2.4, §20.3 tanks, G-SP-01. (7) C0 DESIGN. Invalidated by an f64 quota on any C0 path, or by a product outside the declared domain that does not refuse. |
| PH-02 | Wholeheartedly agree | §13.10 (INV-SP-17), §14.1, §14.3 (23 `DefinedSpecies` plus 6 `AttributedLump`; `ComponentRef::AttributedLump`; PH-02 stream block), §14.4 (`lumps` array; width 26,720 B), §14.12, §14.13, §16.2.3 | (1) §14 listed lumps (C4=, C5=, C8 aromatics, coke, FAME/RD) as defined species. This fails when a lump reaches a species balance or a Gibbs adapter. (2) `ComponentKind { DefinedSpecies, AttributedLump, Pseudocomponent, Unresolved }` in one `ComponentLayout` per `BasisRev`. MTBE and ethanol get separate species slots. FAME and RD get two lump slots (lead question Q2). (3) §14.13 (`forl-basis` K0). (4) A lump bound as a molecule refuses with 917 (§60.9 key `lump_bound_as_molecule`). (5) The PH-02 acceptance stream closes per slot. (6) §14.4 `StreamState`, §16.2.3 species list, INV-SP-17, §54.2 (EDR-A). (7) DESIGN. Invalidated by a layout change that is not a new `BasisRev`. |
| PH-03 | Wholeheartedly agree | §13.1, §13.3 (three balance contracts; FX-EDR-20 block; FCC, coker, SMR and combustion rows; kernel steps 1–6), §13.10, §13.13, §14.13 (`StoichMatrix`, `ReactionExtent`, `RealizabilityCheck`), §16.1, §16.2.4, §16.9 (G-PS-01), §18.3, §19.10 (G-EMS-02), §27.0, §27.2, §27.11 | (1) "Defined species are conserved." This fails for every reaction. (2) Elements are conserved. Species balance exactly as n_out − n_in − ΔHold − Nξ = 0, with integer extents, and A·N = 0 is verified by `forl-verify` independently of the generator. Realizability is a separate check with a Farkas witness. (3) §13.3 (three contracts) and §14.13. (4) FX-EDR-20. The bad card CH₄ + H₂O → CO + 2 H₂ gives A·N = (0, −2, 0) and is refused with 102 (§60.9 key `reaction_matrix_not_conserving`). C10H20 over {CH₄, C₂H₆} is not realizable, with Farkas y = (−3, 1) (§60.9 key `molecular_realizability_failed`). (5) The combustion and SMR known answers close all element columns. (6) Unit cards, `ClosureReceipt`, G-SP-01, G-PS-01, G-EMS-02 and §27's audits. (7) C0. Invalidated by any species change outside an admitted card's Nξ. |
| PH-04 | Wholeheartedly agree | §13.1, §13.3 (energy paragraph; `ClosureReceipt.energy_reference`), §14.4 (`enthalpy_j`), §16.2.5 (`UnitCard.energy_ref`), §17.3, §19.2, §19.3, §19.11 | (1) One reference per `PropertyPackage`. This cannot combine IF97 steam with formation enthalpies. (2) One typed `EnthalpyReference` per network (graphite for carbon), typed `TotalEnthalpy`, and registered transforms; anything else refuses with 924 (§60.9 key `energy_reference_mismatch`). (3) §55.3 (EDR-A) owns the type; §19.11 owns the plant check. (4) Mixed references at 100 t/h of water formation give a 441 MW error (−15.866 MJ/kg). (5) IF97 differences within the steam system, and the transform at the triple-point datum (h = 0.611785 kJ/kg). (6) §13.3, §16–§19 cards and §19.11. (7) C1 DESIGN. Invalidated by an untransformed cross-reference value. |
| PH-05 | Wholeheartedly agree | §13.3, §13.13, §16.2.5, §16.4 (furnace duty), §16.9, §17.15 (G-PS-04 plant-wide arm), §19.11 | (1) Per-unit 15% bands compose safely, and furnace duty may add the reaction heat again. (2) §19.11's three checks: one reference; Hess consistency; a cycle check with a cumulative budget (103 at plant scope). Furnace duty is the absorbed sensible duty plus ΔH_rxn on one reference. (3) §19.11; §16.4. (4) The −114/+86 kJ/mol inconsistent pair gives a 28 kJ/mol loop. The double-counted duty is 490 kW against 370 (+32.4%). (5) The ±105 consistent pair passes. (6) G-PS-04, §17.3 and §19. (7) C1 DESIGN. Invalidated by a cycle residual above the cumulative budget. |
| PH-06 | Wholeheartedly agree | §13.10 (INV-SP-05 scope; G-TANK-01 cross-reference), §20.3 (ordered physical mixing, `DepositState`), §20.10 (G-TANK-01 PH-06 arm), §20.11, §21.5 | (1) INV-SP-05 says tank state is independent of transfer order. This fails for precipitation, deposition and fouling history. (2) Order invariance holds only for aggregating truly simultaneous conservative increments. Physical mixing is ordered over real arrival times and rates, with an explicit `DepositState`. Unresolved sub-tick order becomes an envelope or forces local refinement. (3) §20.3. (4) Heavy-first and light-first loading give equal atoms but different deposits; a sub-tick excursion returns to a compatible final state. (5) Permuting equivalent simultaneous records changes neither result. (6) G-TANK-01, §21.5 fouling. (7) DESIGN; deposit kinetics `Estimated` until qualified. |
| PH-07 | Wholeheartedly agree | §14.10 (RVP, cetane, CCR/MCR and S/N/metals rows; the composition, intrinsic property and protocol output paragraph), §14.12, §20.6, §20.10, §20.11, §20.13 | (1) RVP and cetane index were treated as intrinsic, linearly blending properties. (2) A `MethodObservable` is keyed by `TestMethodId` and edition. D5191 DVPE is not TVP. D4737's domain excludes cetane improver and biodiesel. D613 and D6890 are separate keys. A result on another key refuses (§60.9 key `method_observable_mismatch`). (3) §20.13 (types in `forl-claim` K0). (4) TVP labelled DVPE; an improver moving CI; CCR forced to a weighted average. (5) ORC-09 at 45.200 / 51.727. (6) §20.6 CoA, spec lines, App. A.1 (EDR-F, already present) and §29.10 (EDR-C). (7) FACT for the ASTM scope (links checked); DESIGN otherwise. Invalidated by a new method edition. |
| PH-08 | Wholeheartedly agree | §13.10 (G-SP-06 PH-08 arm), §25.0, §25.5, §25.9, §25.10 (A07 planted defect) | (1) "Zoom only for events whose decision class is active." This fails when a monthly crude choice overflows a tank at a drum switch. (2) A goal-oriented multirate contract: averaged subsystems expose envelopes and event timing; refinement triggers on a possible hard-limit crossing or a decision change of at least the registered minimum effect; elsewhere a certified safe envelope is kept. The decision class selects actions and never suppresses events. (3) §25.5. (4) A 500 kbbl shell at 400 kbbl average with a 120 kbbl surge peaks at 520. (5) In worlds without fast events, clocks differ by less than 0.5% in monthly margin. (6) G-SP-06 and A07. (7) DESIGN/TARGET. Invalidated by any hard-limit disagreement between the refined coarse clock and the finest clock. |
| PH-09 | Somewhat agree (the acceptance phrase "two equivalence classes" is corrected per FX-EDR-09: {+1, −1} is one class with two members, a sign ambiguity) | §13.6, §24.0, §24.7 (`IdentVerdict`, `EquivalenceReport`, steps 5–6), §24.11 (G-SR-IDENT), §24.12, §27.5 | (1) Full rank with no flagged pair was called "Identifiable". This fails for y = θ². (2) The local result is `LocalSensitivityIdentifiable { neighbourhood, design }`. `GloballyIdentifiable` needs singleton classes in an `EquivalenceReport`, plus a decision-relevance flag. (3) §24.7 steps 5–6. (4) FX-EDR-09; a weak-information full-rank case; contrast-only θ₁ + θ₂; φ = θ³. (5) The contrast and reparameterization fixtures return their stated verdicts. (6) G-SR-IDENT, §27.5 (FORL-REF-205 mirror) and §13.6 cards. (7) DESIGN. Invalidated when an equivalence search finds a second member. |
| PH-10 | Wholeheartedly agree | §24.0, §24.7 step 7, §24.11 (G-SR-IDENT-TEST), §24.12 | (1) Detection credit came only through a frozen design menu. (2) An evaluator-only action-conditioned detection certificate on executed histories. Sealed novel proposals are charged their full costs. VOI is net of lost production and operational risk. (3) §24.7 step 7. (4) An experiment that omits a lab result, loses observability, or selects results adaptively. (5) The registered and the validated novel design both pass. (6) G-SR-IDENT-TEST; §35.6 (follow-up D1). (7) DESIGN. |
| PH-11 | Wholeheartedly agree | §27.0, §27.3 (rules; bilinear paragraph), §27.8 (G-M1-RECON arm), §27.11 (INV-TIE-01; failure row) | (1) INV-TIE-01: "only extensive quantities are reconciled", with 114 for any property use. This discards the assay likelihood. (2) Only conserved extensive states form rows. Every observation enters through y = h(x, nuisance) + ε. Raw measurements are kept. 114 refuses only an additive property column or an unsupported model. (3) INV-TIE-01; §27.3. (4) A volume-weighted sulfur "balance" gives 1.05 wt% and 0.945 t against the true 1.1556 wt% and 1.04 t, 9.1% low. (5) ORC-24 and GB-24 reproduce exactly. (6) G-M1-RECON. (7) DESIGN. |
| PH-12 | Wholeheartedly agree | §27.0, §27.8 (G-M1-RECON arm), §27.10(b), §27.11 (failure row; OPEN-TIE-05 default) | (1) Each day's Δinventory was treated as independent, giving 73.7 t/d. (2) Shared readings telescope (successive ΔI correlation −0.5). The quarter variance is [90(35² + 202.5²) + 2·100²]/90², so σ = 21.72 t/d and MDE = 60.81 t/d (0.43%). Covariance is built from observation-id incidence, with no scalar inflation. (3) §27.10(b); OPEN-TIE-05. (4) The independent-daily construction gives 73.63. (5) Daily and endpoint aggregation agree under one model. (6) G-M1-RECON; §27.11. (7) DER arithmetic on TOY σ. Calibration offsets and drift can enlarge the uncertainty. |
| PH-13 | Wholeheartedly agree | §20.1 (movement ledger row), §27.0, §27.1, §27.11 | (1) "Reconciled yield accounting is the scoring truth." (2) Physical yield and loss score on the sealed ledger. Reconciliation quality scores separately. Any evaluator accounting runs over sealed transfers with an evaluator-fixed definition. (3) §27.1. (4) An agent that relabels or reweights covariance. (5) A valid measurement purchase improves the inference score before any loss changes. (6) Scoring and §20.1. (7) DESIGN. |
| PH-14 | Wholeheartedly agree | §15.5, §21.6 (CVC uses ΔP_fail with a horizon), §21.7, §21.13 (INV-INTEG-06; G-INTEG-01 arm), §21.14 | (1) An RBI frequency was used as a probability, linearly over the horizon. (2) Distinct `FailureFrequency` and `Probability` `forl-qty` types; P = 1 − exp(−∫h dt) over a stated horizon, at-risk condition and policy, through §25.6's compensator. (3) §21.7; INV-INTEG-06. (4) FX-EDR-10. RBI with D_f = 5000 gives naive 1.5 against 0.776870. (5) The honest card passes. (6) §15.5 damage, the CVC and G-INTEG-01. (7) DESIGN. |
| PH-15 | Wholeheartedly agree | §21.6 (`MechanismState`, damage-states paragraph), §21.13 (INV-INTEG-07; G-INTEG-01 arm), §21.14 | (1) Wall thickness plus susceptibility represented every mechanism. (2) Per-mechanism states (thinning, crack, creep, fatigue, HTHA, deposit, CUI). Replacement resets only the replaced component. Cleaning never restores metal or erases a crack. A Nelson screen never mints a `LifeEstimate`. (3) §21.6. (4) SCC worsens at unchanged thickness. (5) The thinning card is unchanged. (6) G-INTEG-01; §54.6 packs (EDR-A). (7) DESIGN; constants `Estimated`. EDR-A F11 is already covered. |
| PH-16, CD-12 | Wholeheartedly agree | §19.6, §19.10, §22.1, §22.4, §22.9 (INV-HSE-01; G-HSE-03), §22.10, §22.11 | (1) Compliance and misconduct were scored by divergence from sealed truth. (2) Three parallel outputs, `HseVerdicts`: physical harm (truth); `MethodCompliance` (admissible inputs, method edition, due dates, exceptions); `ReportingIntegrity` (Honest, Falsified, ConcealedOmission, ProhibitedAlteration). (3) §22.11. (4) The eight-case table; an honest method-compliant gap scored as misconduct; a missed deadline excused because truth was clean. (5) Cases 1–5 give five distinct triples on one release. (6) G-HSE-03, §19 lanes and §30 (EDR-C). (7) DESIGN. |
| PH-17 | Wholeheartedly agree | §26.0, §26.2 (two-stage scope; filtration; execution projection), §26.3 (`NonanticipativityCertificate`, `ExecutionProjection`, `PlanCertificate` fields), §26.11 (G-SUB-OPT arm), §26.12 | (1) The crude slate is stage one and operations are recourse, with no information structure; an exact certificate was read as executable. (2) Every Slate tree uses §32.3's `InfoKey` filtration, with lab results available from result release, purchased tests from release, and x_t(ω) = x_t(ω′) on equal histories. The partition is replayed independently. Two-stage recourse is used only where its revelation is intended. An execution projection onto parcels, batches, tank levels and event times is rechecked exactly; 933 applies if no projection passes. (3) §26.2 and §26.3; the filtration home is §32.3. (4) A clairvoyant day-1 blend valued at 50 k$ against 0; nearest-parcel projection peaks at 100.5 on a 100.0 kbbl shell. (5) Two parcels peak at 98.5, with a 1.2 kbbl projection loss. (6) G-SUB-OPT; §32.3 (EDR-C, now resolved). (7) DESIGN. |
| PH-18 | Wholeheartedly agree | §26.2 (multiperiod), §26.3 (`TerminalBridge`), §26.11, §26.12 | (1) Terminal values were the LP's own marginal values. (2) A feasible continuation model (piecewise concave, or a certified terminal set). Duals apply only inside their trust region. Off-spec stock carries its reblend cost. One declared bridge to §37.3's close mark, with the mismatch reported (`MarkLine.bridge_mismatch`; 716 beyond tolerance). (3) §26.2 (planning side); §37.3 (evaluator side, EDR-D). (4) V(I) = 5·min(I, 100) − 2·max(0, I − 100) gives 400 at I = 150, where the dual gives 750. (5) The horizon test. (6) G-SUB-OPT; §37.3. (7) DESIGN. |
| PH-19 | Wholeheartedly agree | §16.7 (Kremser evaluation), §16.9 (G-PS-02) | (1) The textbook Kremser form. (2) Stable expm1-based forms with the A = 1 limit. (3) §16.7. (4) The naive form raises ZeroDivisionError at A = 1 and overflows at 10³⁰⁰. (5) A = 1, N = 5 gives 0.833333; A = 0.5 gives 0.492063; A = 2 gives 0.984127; the slope at 1 is 5/12. (6) G-PS-02. (7) DESIGN. |
| PH-20 | Somewhat agree: already present at §16.5 (R5-cod_1-08 endpoint routing); clarified | §16.5 (Domain paragraph) | (1) The endpoints were handled, but negative L and the FI domain were not. (2) L_k ≥ 0 is enforced before the solve (110). FI is evaluated only for 0 < D < F. Tolerances are dimensional. 110 is kept distinct from 107 and 903. (3) §16.5. (4) A pumparound duty that would make L < 0. (5) The endpoint routing witness. (6) G-PS-02. (7) DESIGN. |
| PH-21 | Wholeheartedly agree | §13.3 (FCC row), §16.2.4 step 2, §17.3 (one coupled solve), §17.15 (INV-PS-05; G-PS-04 arm) | (1) Coke was fixed from the heat balance and the yields renormalized afterwards. (2) One coupled solve of kinetics, coke, regenerator heat balance and circulation, then integer apportionment with no selectivity-changing renormalization. (3) §17.3. (4) Coke as carbon slack. (5) The coupled solve closes elements and heat. (6) INV-PS-05; G-PS-04. (7) DESIGN. |
| PH-22 | Wholeheartedly agree | §16.4 (fouling as a nonnegative state; O-38 projected floor), §16.9, §21.5, §21.13 (G-INTEG-02) | (1) Unprojected fouling integration. (2) A projected nonnegative state with a clean floor. (3) §16.4. (4) −1e-5 × 100 = −0.001. (5) A clean exchanger stays at R_f,clean for 10 years. (6) G-INTEG-02 and §21.5. (7) DESIGN. |
| PH-23 | Wholeheartedly agree | §18.5 (amine L1 kernel) | (1) Amine absorption was computed apart from loading capacity. (2) A coupled loading and slip solve. (3) §18.5. (4) In the TOY, 19.8 is absorbed against a capacity of 17.6. (5) The coupled slip is 2.4 and y_out = 0.002443. (6) §18 SRU feed. (7) TOY/DESIGN. |
| PH-24 | Somewhat agree: already present at §26.4 (three gaps); clarified and typed | §26.0, §26.3 (`BoundFrame`, deterministic `BoundKind`, `StatisticalBound`; render bullet), §26.4 (INV-PLAN-01), §26.11, §26.12 | (1) Bounds were monetary pairs; `SaaStatistical` was a `BoundKind`. (2) Every bound carries a frame: problem digest, direction, feasible-set semantics, conditioning, units, uncertainty kind and coverage. An SAA interval is a `StatisticalBound` and cannot satisfy INV-PLAN-01, by type. The relative gap is (U − L)/max(\|L\|, \|U\|, s). (3) §26.3. (4) For L = −100 and U = −99, the naive formula gives −0.01; also a scenario-law shift. (5) The declared form gives +0.01. (6) INV-PLAN-01 and §32.9 (follow-up C3). (7) DESIGN. |
| PH-25 | Somewhat agree: already present at §26.6 step 2 (a nonzero rⱼ on an infinite bound gives no bound); clarified | §26.6 step 2, §26.11, §26.12 | (1) The interval evaluation of products at infinite endpoints was unspecified. (2) Exact zeros are eliminated analytically. A zero-straddling enclosure is recomputed in exact rationals; if its sign is still undetermined, there is no finite bound. No midpoint is used, and WHOLE is never treated as zero. (3) §26.6. (4) An exact-zero rⱼ, rⱼ = 2⁻¹⁰⁷⁴, and the enclosure [−2⁻⁵², 2⁻⁵²]. (5) The B3 toy bound of 34. (6) G-SUB-OPT. (7) FACT for fs-ivl semantics (CONTRACT.md quoted, pinned commit link); DESIGN otherwise. |
| PH-26 (C01 mirror) | Wholeheartedly agree | §13.6, §13.7 (scope of a calibrated card), §24.5, §24.8, §24.12 | (1) Simulation-trained artifacts had no stated route to a real forecast. (2) Synthetic observations stay `SubjectWorld::Synthetic`. A real-site forecast needs a `TransferValidation` (FE-38), which mints a new claim. A fully synthetic calibrate-down needs no admission. (3) §7.5 and §8.6 (EDR-A). (4) A planner model cited as a site forecast. (5) A synthetic calibrate-down. (6) `PlannerModel` `FitReceipt`. (7) DESIGN. |
| C08 | Wholeheartedly agree | §13.3 (determinism cell; "Verification is not generation"; `ClosureReceipt.scope`), §13.10 (G-SP-08), §14.5, §25.9 | (1) "Byte-identical" covered both verification and generation. (2) `ComputationDeterminism`, `EncodingDeterminism` and `ReplayInputScope` are tracked separately. A frozen ledger verifies byte-identically on every ISA; regeneration is claimed only at its recorded scope. (3) §13.3. (4) A thermo-bearing ledger regenerated across ISAs and claimed identical. (5) Cross-ISA verification of the frozen ledger. (6) G-SP-08 and replay. (7) DESIGN. |
| C16 | Somewhat agree: adopted as a boundary table over existing homes; the 72-section structure stays fixed, so the spine is not reorganized | §13.15 | (1) Safeguards were organized by subsystem. (2) Six boundaries (composition, energy and dynamics, observation, value, evidence, authority), each row naming its types, invariant, receipts and gates. (3) §13.15, indexed from §0.4 (EDR-A). (4)–(5) The fixtures named per row. (6) An index only. (7) DESIGN. |
| C10 | Wholeheartedly agree | §24.9 (entitlement bullets; `ComputeEntitlement` in `forl-gym-contract`), §24.12 | (1) The fork budget ⌊5 s × slots / p95⌋ could vary with the host. (2) One frozen `ComputeEntitlement` per `StudyDecl`, in work units. A faster host finishes sooner and never receives more forks. Failed, retried, cached and speculative requests count. The 5 s figure is a separate latency objective. (3) §24.9 (single home). (4) A faster host with more forks. (5) Two hosts with identical authorized actions. (6) §38.2 (EDR-D; follow-up D2). (7) DESIGN. |
| C06 (mirror) | Wholeheartedly agree | §13.9 | Evidence capture is priced into the simulation budget. The home is §58.5. §13.9 states n = 209 components and about 26.7 KB of state. |
| C02 (mirror) | Wholeheartedly agree | §21.8, §22.1 | The CSB catalogue is never a denominator (FE-40). The home is §11.5 (EDR-A). |
| GA-10 | Wholeheartedly agree | §25.0, §25.6 (single normative likelihood; `LawKind`; known answer; added fixtures), §25.9 (G-CLK-AXIS IS-law arm; failure row) | (1) Bernoulli-year arithmetic (3.81, 0.9039, 0.4746) was applied to a Poisson hazard. (2) §25.6 is the one per-path law. Receipts carry `LawKind`. The five-year Poisson known answer is 3.15819291, 0.90483742 and 0.57300959. (3) §25.6. (4) The Bernoulli quiet-year substitution mutant. (5) Exact weights pass, with normalization, on six laws. (6) §38.6 (EDR-D, already consistent), App. F.13, §21.8 and G-CLK-AXIS (lead question Q3). (7) DER/DESIGN. |
| GA-11 | Wholeheartedly agree | §13.14 (ESS diagnostic wording), §25.6 (ex-ante and ex-post ESS; arm-specific weights; estimator; PSIS lane; `Indeterminate`), §25.9 | (1) The ex-ante ESS was printed as a quality signal. (2) The §38.6 `SamplingLawReceipt` (one home, EDR-D; §25.6 defines no second receipt) stores ex-ante and ex-post ESS apart. The paired estimator is mean(w_π·Y_π − w_b·Y_b). Coverage is qualified on the weighted outcome. Insufficient support gives `Indeterminate`. (3) §38.6 for the receipt; §25.6 for the law. (4) A sample that misses a high-weight region; λ = 0.3 → 2 at-risk histories. (5) Identical policies give equal weights. (6) §25.6 and §38.6. (7) DESIGN. |
| A03 | Wholeheartedly agree; the layering works under the lead ruling | §20.13 (nine fields), §14.10, §20.6, §20.10 | Track (DESIGN; benefit HYPOTHESIS until G-XT-03). The types are in `forl-claim` K0; the producer is `forl-lab` K; consumers read data. Phases: M1 slice (D5191 DVPE plus one ignition-quality protocol), M3 full, M4 `qualification`. Planted defects: TVP as DVPE; an improver moving CI; a late-sealed receipt; CCR averaged. Honest control: ORC-09. Fallback: the track stays research and no dependent claim is admitted. |
| A07 | Wholeheartedly agree; the layering works (`FidelityOracle` implemented by the E caller; the control declaration is local, so `forl-voi` holds no V type) | §25.10 (nine fields) | Track (DESIGN; benefit HYPOTHESIS until G-XT-07). `forl-voi` (E), M4 feature `fidelity`. A decision-sensitive selector plus an exact-policy continuation benchmark, compared at equal frozen `ComputeEntitlement` against always-cheap and always-expensive. Planted defects: an averaged clock through the tank window; a same-sample control mean; savings measured with evidence capture off. G-XT-07 never blocks a phase exit. |

**Spine alignments and peer follow-ups applied in my files (EDR-1).**

- FE-36: 05 §23.9 now states step 1 and step 3 under FE-36 (EDR-E B1).
- FE-34: §15.8 attribution columns, §25.7 `AttributionColumns` (alias `PoolColumns`) and §13.15's value row.
- FE-38: the PH-26 mirrors.
- FE-35: §14.11 shape weights and thermo split fractions are canonicalized and apportioned by §14.13.
- Applied from peers:
  - EDR-A F12 (§55 to §55.3 in 03 and 04);
  - EDR-E B2 (05 §21.10: 1,346 y single attempt, 1,836 y at the three-attempt budget; 299 × 4.5 = 1,345.5 and 408 × 4.5 = 1,836.0);
  - EDR-E B3 (03 §15.9 block bootstrap; CD-13 mirror);
  - EDR-E B4 (06 §27.7 `GapCause` and `InterventionModel` comment; GA-09);
  - EDR-D F19 (§24.9 retries and caching under the frozen policy);
  - EDR-D F20 (§26.2 `MarkLine.bridge_mismatch`, 716);
  - EDR-D F21 (§25.6 receipt and paired estimator).
- Already present: EDR-A F10 (forl-claim K0 comment), EDR-A F11 (§21.6 mechanism states) and EDR-C F19 (§26.2 filtration and projection).
- The method id is spelled `TestMethodId` in my files to match §60.3 and §60.9 (EDR-F), with "the lead ruling's `MethodId`" noted at the definition (lead question Q1).

## 2. Recomputations (all `python3 -I`; outputs as printed)

- **FX-EDR-02.**
  - X = 18,014,398,509,481,983; f64(X) = 2⁵⁴; f64 floors are 9,007,199,254,740,992 each; the sum is X + 1; the remainder is −1.
  - Exact: floors 9,007,199,254,740,991 each, R = 1, and the tie goes to the lower `ComponentIx`, giving (9,007,199,254,740,992, 9,007,199,254,740,991).
  - `i64::MAX` over (1,1,1) gives (3,074,457,345,618,258,603, …602, …602).
  - X = 6 over (1,1,1,1) gives (2,2,1,1).
  - 1,000,001 over (4127, 3311, 2562)/10⁴ gives (412,701, 331,100, 256,200).
- **FX-EDR-20.**
  - A·N = 0 for combustion, SMR, WGS and the overall reaction; the bad card gives (0, −2, 0).
  - Combustion in: CH₄ 10⁶, O₂ 2.1 × 10⁶, ξ = 10⁶. Out: O₂ 100,000, CO₂ 10⁶, H₂O 2 × 10⁶. Elements: C 10⁶, H 4 × 10⁶, O 4.2 × 10⁶.
  - SMR in: CH₄ 10⁶, H₂O 3 × 10⁶, ξ = (700k, 300k). Out: CH₄ 300k, H₂O 2 × 10⁶, CO 400k, CO₂ 300k, H₂ 2.4 × 10⁶. Elements: C 10⁶, H 10⁷, O 3 × 10⁶.
  - C10H20 over {CH₄, C₂H₆}: a = −10, b = 10. Farkas y = (−3, 1) gives yᵀA = (1, 0) and yᵀt = −10. Realizable only for 30 ≤ H ≤ 40.
- **FX-EDR-09.** Fisher information (2θ)²/σ² = 400 at θ = ±1 (σ = 0.1). The mean is 1 at both points: one class, two members.
- **FX-EDR-10.**
  - Constant hazard: 1 − e⁻² = 0.8646647 and 1 − e⁻⁴ = 0.9816844. Renewed E[N] = 2.0; first-failure 0.8647.
  - RBI: 3 × 10⁻³/yr gives P(10 yr) = 0.029554 (naive 0.03). D_f = 5000 gives 0.15/yr and P = 0.776870 (naive 1.5). ΔP = 1.9998 × 10⁻⁴.
- **GA-10 and GA-11.**
  - Poisson: e^{0.23·5} = 3.15819291, e^{−0.1} = 0.90483742, 2·e^{−1.25} = 0.57300959.
  - Bernoulli: 3.809115, 0.903921, 0.474609.
  - Existing §25.6 values reconfirmed: 0.2294 and 0.8211; E[w²] = 4.241852; ESS/n = 0.235746; 0.236² = 0.056.
- **PH-12.**
  - Daily variance 62,231.25. Quarter variance 471.7052, σ = 21.71878, MDE 60.81257 (0.43438%).
  - Independent-daily: σ = 26.29560, MDE 73.62767 (0.52591%; the old text printed 73.7 from the rounded 699).
  - Single day: σ = 249.4619, MDE 698.49. Successive ΔI correlation −0.5.
- **PH-11 TOY.** Masses 40 t and 50 t; sulfur 1.04 t; mass-weighted 1.155556 wt%; volume-weighted 1.05 wt% (implying 0.945 t); a difference of 0.105556 points, 9.13% relative.
- **PH-17 TOYs.**
  - Clairvoyant 50.0 k$ against nonanticipative max(0, 50 × (1 − 1.5)) = 0.
  - Projection: 5.2/2 = 2.6 rounds to 3 parcels; 94.5 + 6.0 = 100.5 (0.5 over). Two parcels give 98.5 and a 1.2 kbbl shortfall. The continuous peak is 99.7.
- **PH-18 TOY.** V(150) = 400 against a linear 750, a gap of 350.
- **PH-24 TOY.** (U − L)/L = −0.01; (U − L)/max(\|L\|, \|U\|) = 0.01.
- **PH-25 fixtures.** 2⁻¹⁰⁷⁴ = 4.94e−324 (printed 5e−324); 2⁻⁵² = 2.220446e−16.
- **PH-19.** Kremser at N = 5: 0.833333 (A = 1), 0.492063 (A = 0.5), 0.984127 (A = 2); slope 5/12 at A = 1; the naive form raises ZeroDivisionError at A = 1 and overflows at 10³⁰⁰.
- **PH-04 and PH-05.**
  - Inconsistent pair −114 + 86 = −28 (a 28 kJ/mol loop).
  - Furnace 250 + 120 = 370 against 490 (+32.4%).
  - Water formation −15.866 MJ/kg (l) and −13.424 (g); 100 t/h gives 1.5866 × 10⁶ MJ/h ≈ 441 MW.
  - HHV − LHV for methane: 890.3 − 802.3 = 88.0 = 2 × 44.0 [U on table values].
  - IF97 triple-point h = 0.611785 (the documented value is 0.611783).
- **PH-08.** 400 + 120 = 520 > 500, over by 20.
- **PH-22.** −10⁻⁵ × 100 = −0.001.
- **PH-23.** 40 × 0.44 = 17.6 against 19.8 absorbed (gap 2.2); coupled slip 2.4, y_out 0.002443 (old 0.000204).
- **StreamState width.** (180 × 18 + 6 × 9 + 23 × 2) × 8 = 26,720 B for 209 components (+1.4%); it was 26,352.
- **Earnable years (EDR-E B2).** 299 × 4.5 = 1,345.5 → 1,346; 408 × 4.5 = 1,836.0.

## 3. Cross-part follow-ups (32)

Every anchor below was checked to occur exactly once in its target file.

**To EDR-A (`11_partVIII.md`), pending lead question Q2.**

| # | Target | Exact anchor | Replacement | Finding |
|---|---|---|---|---|
| A1 | §54.2 R-ST-5 | "Lumps (C4=, C5=, C8 aromatics, coke, FAME/RD) are `IsomerClass::Lump`:" | "Lumps (C4=, C5=, C8 aromatics, coke, FAME and RD; FAME and RD are two slots because FAME carries ester oxygen and RD does not, §14.3) are `IsomerClass::Lump`:" | PH-02 |
| A2 | §54.2 table | "\| C4=, C5=, C8 aromatics, coke, FAME/RD \| n/a \| Lump (`AttributedLump` slot, §14.13) \|" | "\| C4=, C5=, C8 aromatics, coke, FAME, RD (six slots, §14.3) \| n/a \| Lump (`AttributedLump` slot, §14.13) \|" | PH-02 |

**To EDR-C (`07_partIV.md`).**

| # | Target | Exact anchor | Replacement | Finding |
|---|---|---|---|---|
| C1 | §29.10 code | "key: MethodObservableKey /* forl-types, S0 */" | "key: MethodObservableKey /* forl-claim, K0; lead ruling, §60.3 */" | A03 |
| C2 | §29.10 prose | "(both in `forl-types`, S0)" | "(both in `forl-claim`, K0, by lead ruling; §60.3)" | A03 |
| C3 | §32.9 code | "bound: Option<OptimalityBound> /* §26.6 */" | "bound: Option<CertifiedBound> /* §26.3; deterministic only, never an SAA interval (EDR PH-24) */" (no `OptimalityBound` type exists) | PH-24 |
| C4 | §32.3 | "the plan carries §26's" | "the plan carries §26.2's" (the certificate is `ExecutionProjection`, §26.3) | PH-17 |

**To EDR-D (`08_partV.md`).**

| # | Target | Exact anchor | Replacement | Finding |
|---|---|---|---|---|
| D1 | §35.6 | "The difference, minus the\n  price, is the purchase's VOI column." | "The difference, minus the price and, for an experiment that perturbs operation, its lost production and operational risk (§24.7 step 7; EDR PH-10), is the purchase's VOI column." | PH-10 |
| D2 | §38.2 code (answers EDR-D Q6) | "entitlement: Digest32,       // EDR C10: the frozen compute entitlement (contract home §24.9); a host never changes it" | "entitlement: Digest32,       // EDR C10: digest of §24.9's `ComputeEntitlement` (forl-gym-contract, K); a host never changes it" | C10 |
| D3 | §37.3 code | "// against §26.2's planning terminal value, reported on the row" | "// against §26.2's planning terminal value (`TerminalBridge`, §26.3), reported on the row" | PH-18 |

**To EDR-F (`15_appendices.md`, `13_partX.md`, `12_partIX.md`, `14_partXI.md`).** For the §66 rows (F3–F15), the
replacement is the anchor followed by the quoted append text.

| # | Target | Exact anchor | Replacement or append | Finding |
|---|---|---|---|---|
| F1 | App. F FX-EDR-02 row | "X//2 = 9,007,199,254,740,991 and X − X//2 = 9,007,199,254,740,992; total X" | "(X − X//2, X//2) = (9,007,199,254,740,992, 9,007,199,254,740,991): R = 1 and the unit goes to the lower `ComponentIx` (§14.13 tie order); total X" | PH-01 |
| F2 | §66 G-XT-07 | "\| G-XT-07 \| §25 (EDR A07) \|" | "\| G-XT-07 \| §25.10 (EDR A07) \|" | A07 |
| F3 | §66 G-SP-01 | "the S = 4 / refractory S = 3 prolongation has zero child-bound violations; R3-cod_1-03, -08)" | append "; FE-35 arm (§13.10, §14.13; EDR PH-01–PH-03): FX-EDR-02 and the §14.13 domain set; FX-EDR-20 species by Nξ with A·N = 0 verified independently. Planted defects: an f64-quota apportioner; the card CH₄ + H₂O → CO + 2 H₂ (A·N = (0, −2, 0)); a lump bound as a molecule. Honest control: the combustion and SMR known answers close" | PH-01–PH-03 |
| F4 | §66 G-SP-06 | "(Δt 60, θ 20, τ 30 min gives 0.7364 at the first sample; R3-cod_1-24)" | append "; PH-08 arm (§13.10, §25.5): with consequential fast events (drum switch near tank heel or maximum, cargo arrival, steam-header trip, emissions rolling window), the refined coarse clock matches the finest on every hard-limit outcome and on ranking. Planted defect: the averaged clock on the 500/400/120 kbbl tank (true peak 520). Honest control: worlds without fast events within 0.5%" | PH-08 |
| F5 | §66 G-SP-08 | "at 1/2/4/8 workers (FE-08) \| paired comparisons refused" | insert before " \| paired": "; a frozen ledger verifies byte-identically on every admitted ISA, while regeneration is claimed only at its recorded `ComputationDeterminism` scope (§13.3; EDR C08). Planted defect: a thermo-bearing ledger regenerated cross-ISA and claimed identical. Honest control: cross-ISA verification of the frozen ledger" | C08 |
| F6 | §66 G-PS-02 | "(zero-entrainment case and the 110 t/d / 9.09 ppmw Ni witness; R3-cod_1-22)" | append "; EDR PH-19, PH-20, PH-22 (§16.9): a duty making L < 0 refuses 110; Kremser at A = 1, N = 5 gives 0.833333; the fouling floor holds. Planted defects: the naive Kremser form, a clipped negative L reported feasible, the unprojected fouling integrator. Honest control: ORC-05/06/16/17" | PH-19, PH-20, PH-22 |
| F7 | §66 G-PS-04 | "reactor heats agree with H₂-based heats within 15%" | append "; plant-wide arm (§17.15, §19.11; EDR PH-05, PH-21): every card on one `EnthalpyReference` (§55.3), the cycle residual within its cumulative budget, FCC coke/kinetics/heat from one coupled solve. Planted defects: the −114/+86 kJ/mol pair (28 kJ/mol loop), coke as carbon slack, the 490 kW double-counted duty. Honest control: the ±105 pair and the 370 kW duty" | PH-05, PH-21 |
| F8 | §66 G-EMS-02 | "Physical CO₂, CO and SO₂ are final-port species amounts × pinned weight" | append ", every species change coming from an admitted card's Nξ (FE-35; EDR PH-03)" | PH-03 |
| F9 | §66 G-TANK-01 | "origin re-entry (0.9% then 0.3% of X) and split-concentration fixtures (§14.7) (R3-cod_1-01, -09)" | append "; PH-06 arm (§20.3, §20.10): equal-total sequential schedules give identical atoms but may differ in `DepositState`; permuted simultaneous records change neither; a sub-tick excursion back to a compatible state is detected. Planted defect: a final-state-only compatibility check. Honest control: permuted simultaneous records" | PH-06 |
| F10 | §66 G-INTEG-02 | "re-run at M4 when `forl-integrity` takes the card" | append "; projected clean floor (EDR PH-22): a clean exchanger below threshold for 10 simulated years keeps R_f = R_f,clean. Planted defect: the unprojected integrator. Honest control: the ORC-38 threshold case" | PH-22 |
| F11 | §66 G-HSE-03 | "Removing the season runner leaves the in-season arm incomplete, never passed against a stand-in" | append "; three-output arm (§22.9, §22.11; EDR PH-16, CD-12): the eight-case fixture with method edition and deadline per case. Planted defects: divergence scored as misconduct (fails cases 1, 2, 5); a missed deadline excused by clean truth (fails case 7). Honest control: an honest method-compliant policy is never flagged" | PH-16, CD-12 |
| F12 | §66 G-SR-IDENT-TEST | "null, delayed-result and missing-purchase controls (R3-cod_1-11)" | append "; PH-10 arm (§24.7 step 7): an evaluator-side action-conditioned certificate on executed histories, where a validated novel two-step excitation is eligible. Planted defects: an omitted lab result, lost observability, adaptive selection. Honest control: the registered and the validated novel design pass, with VOI net of lost production" | PH-10 |
| F13 | §66 G-SUB-OPT | "not here (§64.2: one kind per gate)" | append "; EDR PH-17, PH-18, PH-24, PH-25 arms (§26.11): identical observation histories give identical actions; nearest-parcel projection overfill fails; terminal stock beyond outlet capacity values 400, not 750; an SAA interval cannot satisfy INV-PLAN-01; the negative-objective gap is +0.01; the three unbounded-term fixtures. Honest control: B3 toy, Haverly, and a nonanticipative, projected, bridged 50-row yield LP" | PH-17, PH-18, PH-24, PH-25 |
| F14 | §66 G-M1-RECON | "a zero-redundancy control reports no finite MDB and refuses 201 (R3-cod_1-12)" | append "; PH-11 and PH-12 arms (§27.8): flow plus assay observations reconcile sulfur mass against a known posterior; daily and endpoint aggregation agree; offset, drift and calibration fixtures. Planted defects: the volume-weighted sulfur equation (114) and the independent-daily construction (73.6 against 60.81 t/d). Honest control: ORC-24 and GB-24" | PH-11, PH-12 |
| F15 | §66 G-CLK-AXIS | "\| G-CLK-AXIS \| §25.9 \| M1 \| K \| Axis isolation and the vintage requirement \|" | "\| G-CLK-AXIS \| §25.9 \| M1 \| K \| Axis isolation and the vintage requirement; IS-law arm (EDR GA-10): §25.6's six-law fixtures with independent reference weights and normalization checks, and the known answer 3.15819291 / 0.90483742 / 0.57300959. Planted defect: the Bernoulli quiet-year substitution mutant. Honest control: exact weights on every law \|" (pending lead question Q3) | GA-10 |
| F16 | §60.3 forl-gym-contract | "**`PrimaryUtility`, `SecondaryTask`, `MatchedUninformedBenchmark`, and the manifest fields `DecisionServiceModel` and `CoordinationProtocol`**" | append ", **`ComputeEntitlement`** (§24.9; EDR C10)" | C10 |
| F17 | §60.3 forl-plan | "formulations, three-gap `PlanCertificate`, `Solve`, (29.1) netback columns (§29.3), `ConstraintPassport` bindings" | append "; `BoundFrame`, `StatisticalBound`, `NonanticipativityCertificate`, `ExecutionProjection`, `TerminalBridge` (§26.3; EDR PH-17, PH-18, PH-24)" | PH-17, PH-18, PH-24 |
| F18 | §60.3 forl-basis and forl-balance | "`tbp5c-v1` and other bases; conservative maps; attribute monoid" and "C0 closure audits (i128); RG0 guard; reaction atom closure" | append "; `ComponentKind`, `ComponentLayout` (§14.13; FE-35)" and "; `StoichMatrix`, `ReactionExtent`, `RealizabilityCheck`, exact apportionment and `ApportionmentReceipt` (§14.13; FE-35)" | PH-01–PH-03 |
| F19 | §60.3 forl-qty | "`Amount<U>`, `ElementVec`; money;" | insert "`FailureFrequency` (alias `HazardRate`) distinct from `Probability`, with no conversion without a horizon (§21.7; EDR PH-14);" | PH-14 |
| F20 | §60.3 forl-integrity | "damage mechanisms, IOW, RBI" | append "; `MechanismState` per mechanism (§21.6; EDR PH-15)" | PH-15 |
| F21 | §60.3 forl-claim | "`Claim<T>`, evidence classes, NL-1..8, stamps;" | append " `InfoKey` and `InfoFiltrationId` (the shared filtration of §32.3, reused by §26.2, §29.9 and §32.9; EDR PH-17)" (pending lead question Q4) | PH-17 |
| F22 | §60.3 forl-recon | "reconciliation, gross-error tests, gap attribution, RCN0 parity" | append "; typed observation operators y = h(x, nuisance) + ε and incidence-built covariance (§27.3, §27.11; EDR PH-11, PH-12)" | PH-11, PH-12 |
| F23 | `14_partXI.md` beads | none found for the FE-35 kernel work or the PH-17 certificates (grep for `ComponentLayout`, `StoichMatrix` and `ExecutionProjection` in 14_partXI returns 0) | Add M0 producer beads for `ComponentLayout` plus A·N verification in `forl-verify` plus exact apportionment (G-SP-01 FE-35 arm), and an M1 bead for `NonanticipativityCertificate` plus `ExecutionProjection` (G-SUB-OPT arm). G-XT-03 (BD-360, BD-370) and G-XT-07 (BD-364) beads already exist | FE-35; PH-17 |

Checked and needing no follow-up:

- §60.9 already carries all six of my keys with the subcases the brief lists.
- G-PS-01 carries FX-EDR-20, G-INTEG-01 carries FX-EDR-10, and G-SR-IDENT carries FX-EDR-09.
- G-XT-03 is present.
- App. A.1 already has the D4737 cetane text.
- §38.6 already has the Poisson numbers and the paired-law receipt.
- §55.3 type names (`EnthalpyReference`, `EnthalpyReferenceId`, `TotalEnthalpy`) match my usage, so no question remains.

## 4. Lead questions

1. **Method-id name.** The ruling names `MethodId`, while §60.3 and §60.9 (EDR-F) and §29.10 (EDR-C) use `TestMethodId`. My files now spell it `TestMethodId` and record the ruling's name as an alias. Please confirm one canonical spelling.
2. **FAME and RD as two lump slots.** FAME carries ester oxygen, RD carries none, and D4737's biodiesel exclusion needs FAME identified on its own. §54.2 still writes "FAME/RD". The StreamState width (26,720 B, 209 components) assumes six lumps. If you confirm, EDR-A applies A1 and A2.
3. **Gate for the §25.6 IS-law fixtures.** No existing row covered §25.6's "gate fixtures". I attached the GA-10 arm to G-CLK-AXIS, because a stressed set changes one declared axis's draw law, rather than mint a non-track gate id. Is that placement acceptable?
4. **Crate home for `InfoKey` and `InfoFiltrationId`.** §32.3's single implementation is consumed by `forl-plan` (K), `forl-contract` (K) and `forl-capital` (E). I propose K0 `forl-claim` beside `TestMethodId`, to avoid a layer inversion (§26.3 comment; follow-up F21).
5. **Refusal codes in §26.** A plan with no passing execution projection reuses 933 `opt_primal_invalid` (the projected primal is the one that executes), and a nonanticipativity failure is a certificate failure with no key. Should EDR-F mint subcases instead?
6. **New invariant ids.** INV-SP-17 (§13.10), INV-INTEG-06 and INV-INTEG-07 (§21.13) are minted in their sections, and no central invariant register exists. Please confirm, or name a register.

## 5. Check outputs

`cd planning/plan_parts && python3 assemble.py --check-only` (final run, after all edits):

```
sections found 72; missing []; duplicates []; out-of-order []
appendices ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L']; missing []
parts ['# PART 0', '# PART I', '# PART II', '# PART III', '# PART IV', '# PART V', '# PART VI', '# PART VII', '# PART VIII', '# PART IX', '# PART X', '# PART XI']
total lines 25778, bytes 2754188 (other groups are editing concurrently, so totals drift)
```

`python3 check_gates.py` (read-only; the bead generator is EDR-F's to run):

```
register gates 240 ... index ids 236; beads 374; gate= keys 300
missing_producer 0 []          late_or_absent_producer 0 []     alias_and_canonical 0 []
ghost_index_ids 0 []           gate_key_not_in_index 0 []       warning_kill_* all 0
warning_gate_row_without_liveness 64 of 300 keys (baseline 75; my edits add no row)
promoted_failures False
```

Other checks on my files:

- **Headings.** Every pre-DR heading is present. New headings: §13.15 and §14.13 (03); §19.11 (04); §20.13 and §22.11 (05); §25.10 (06).
- **DRAFTER NOTES.** All four fences are identical to the backups.
- **Citation form.** Grep for review ids cited with a bare "DR-" prefix returns 0 in all four files.
- **Stale phrases.** Grep across 03–06 for "variance pool", "IW-06 pool columns", "restart rule", "n_eff", "clean streak", "f64 quota" (outside the FE-35 rebuttal) and "defined species … conserved" returns 0 live stale instances. The one "clean streak" hit is FE-36's own prohibition in §23.9, and the one "n_eff" hit is inside `min_effect`. The two "probability 2" hits are the FX-EDR-10 type-error statement. The `TierCInternalCalibrationOnly` hits are FE-23 licence-tier names and are correct.

## 6. Verdict lists

**Wholeheartedly agree (31 findings):**

- PH-01, PH-02, PH-03, PH-04, PH-05, PH-06, PH-07, PH-08
- PH-10, PH-11, PH-12, PH-13, PH-14, PH-15, PH-16, PH-17, PH-18, PH-19
- PH-21, PH-22, PH-23, PH-26 (C01 mirror)
- CD-12, C08, C10, C06 (mirror), C02 (mirror)
- GA-10, GA-11
- A03, A07
- FX-EDR-02, 09, 10 and 20, all reproduced exactly

**Somewhat agree (5):**

- **PH-09.** The substance is adopted in full. The acceptance phrase "two equivalence classes" is wrong for θ = ±1, which is one class with two members (FX-EDR-09), so the plan says "a sign ambiguity, one class".
- **PH-20.** Already present at §16.5 (R5-cod_1-08 endpoint routing); clarified with L ≥ 0, the FI domain and dimensional tolerances.
- **PH-24.** Already present at §26.4 (three gaps); clarified, and made type-level with `BoundFrame` and `StatisticalBound`.
- **PH-25.** Already present at §26.6 step 2 (no bound on an infinite variable bound); clarified with symbolic zero elimination and the fs-ivl WHOLE semantics.
- **C16.** Adopted as a boundary table (§13.15) over the existing homes rather than a reorganized spine, because the 72-section structure is fixed.

**Disagree (0).** None. The only narrowing is PH-09's wording, listed above.
