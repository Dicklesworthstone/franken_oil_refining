# EDR-A disposition: external deep review (DR_GPT) into Parts 0–I, II and VIII

- **Integrator.** EDR-A (Claude).
- **Brief.** `reviews/INTEGRATOR_BRIEF_DR.md`, with lead rulings EDR-1..EDR-15 and spine FE-34..FE-41 / ADR-029.
- **Files edited.** `plan_parts/01_part0_partI.md`, `plan_parts/02_partII.md`, `plan_parts/11_partVIII.md`. No other
  file was edited apart from this disposition.
- **Inputs read.**
  - `DR_GPT_DEEP_REVIEW.md`: front matter, every finding in this group, §6 tracks A02/A03/A09 and the §7 revision
    program.
  - The repository evidence table of `DR_GPT_DEEP_REVIEW.md`.
  - `DR_GPT_SUMMARY.md`.
  - The spine's FE-11 and FE-34..FE-41.
  - The current text of the other groups' homes I cite: §13.15, §14.13, §19.11, §20.13, §21.6, §29.10, §37.8, §49.3,
    §49.6, §52.4, §60.3, §60.9 and §66. I only read these.
- **Labels.** New text is DESIGN. Track benefits are HYPOTHESIS. The review is cited as "EDR <id>". New refusals are
  cited by key.
- **Headings.** No `## NN.` section was added. The new subsections are §8.8, §11.9, §53.8, §54.9 and §55.3, each the
  next free number at the end of its section.

## 1. Findings touched (one row each; EDR-6 record, compact)

Key to the record: ① old proposition and the scope where it fails; ② replacement (units, time axis, information set,
beneficiary where relevant); ③ canonical owner (§); ④ counterexample or fixture; ⑤ honest control; ⑥ consumers
changed; ⑦ evidence class after the change and its invalidation conditions.

### 1a. Part II (02_partII.md)

| Id | Verdict | Sections changed | EDR-6 record |
|---|---|---|---|
| C01 | wholeheartedly agree (bridge only, scoped per EDR-10) | §7.2, §7.5 (LN-1 amended, LN-2, new LN-2a, claim-field sketch), §8.5 GRD-RET-LANE, §8.6 (`TransferValidation`, TV-1..TV-5, worked example), §8.7 (INV-RET-12, PO-RET-01), §11.2, §12.9 | ① "World-lane data can never support a real-site claim" mixes what is predicted with where the model learned; it fails for a simulation-trained model that is honestly validated at a site. ② `SubjectWorld` {Real, Archetype, Synthetic}, `EvidenceOriginSet`, `ClaimKind`, `ValidationScope` fixed at birth. A world-trained model's *forecast* about a real target is admissible only with a current, in-scope `TransferValidation` (held-out real data, discrepancy, support, expiry, rights, authority). No observation is ever relabelled. ③ §7.5 (fields), §8.6 (`TransferValidation`). ④ §8.6 example: a fouling surrogate trained on 400 synthetic worlds, an 18-month holdout and a 12-month expiry; the planted defect is a relabelled synthetic observation, or a forecast with no record (`transfer_validation_missing`). ⑤ A valid record yields the qualified forecast while every synthetic observation keeps its identity. ⑥ GRD-RET-LANE, INV-RET-12, PO-RET-01, G-XT-09, §55.2, §56 W-4. ⑦ DESIGN. The forecast becomes `ModelledCalibrated` only inside `ValidationScope`. It is invalidated on expiry, on a domain exit, or when the holdout discrepancy exceeds its bound. |
| C02 | wholeheartedly agree | §11.5 (form 2 rewritten; table row), §10.10 PO-RET-06, §12.9 | ① "ε_ref = Good–Turing n₁/N over the CSB corpus" treats an investigation-selection catalogue as an exposure sample; this fails for any plant failure probability. ② ε_ref is a registered robustness budget (elicited, §10.9) or form 3's flip margin. n₁/N may be reported only as a labelled corpus-discovery statistic and never enters a probability. ③ §11.5. ④ Duplicating a document, splitting a category or adding a famous investigation must leave every plant's failure probability unchanged (PO-RET-06). ⑤ An elicited budget with its protocol passes. ⑥ §10.10, §12.9; IW-01 mechanism cards. ⑦ DESIGN. A synthetic exposure study with known reporting selection is HYPOTHESIS (M4), invalidated if the estimator fails to recover the planted mass. |
| C03 | wholeheartedly agree | §10 verdict table, §10.2, §10.3 (quantile-grid note; F10 matched difference), §10.5 (CRPS identity, WQS row, matched difference and relative skill, `ScoringContract`), §10.10 G-RET-04, §11.2, §12.9 | ① "CRPS" was applied to finite quantile grids, and skill was 1 − S/S_ref even when S_ref = 0. Both fail for grids and for perfect baselines. ② Each representation registers a `ScoringContract` (version, representation, grid, completion, support, score, PIT). A grid without a completion is scored by WQS under that name. Comparison uses the matched difference with an interval; relative skill is reported only above a minimum denominator, otherwise `undefined`. Units are the observable's. ③ §10.5. ④ N(0,1) at y = 0: CRPS 0.233695; twice the 9-decile pinball is 0.246728 (5.6% high). Worked example: persistence 0 gives `undefined` skill and defined differences. ⑤ The exact normal CRPS reproduces its closed form, and midpoint quadrature converges (M = 10 000 gives 0.233695). ⑥ F10, G-RET-04, §52.4 (already applied by EDR-E), refusal keys. ⑦ DESIGN. It is invalidated if a contract lacks a completion yet reports CRPS. |
| C04 | wholeheartedly agree | §10.7 (Corrections bullet replaced by the `BiasLink` table), §11.2 | ① One multiplicative bias correction for every family fails for signed and zero-inflated quantities (a negative crack spread) and for back-transformed medians. ② Each family registers a `BiasLink` (Additive, Log, Hurdle or ZeroInflated, Logit, LogRatio) with its support. ③ §10.7. ④ EIA negative-crack link; the lognormal mean factor exp(σ²/2) = 1.00501, 1.04603 and 1.13315 at σ = 0.1, 0.3 and 0.5. ⑤ The additive link on a signed series passes. ⑥ The automaton's correction step; 213 subcase `bias_link_inadmissible`. ⑦ DESIGN. It is invalidated when an observed value falls outside the link's support. |
| C05 | wholeheartedly agree | §7.2 (`Claim<T>` envelope, `ClaimBody<T>`, digest ClaimId), §7.3 (envelope, body and wire; seven typed provenance edges), §8.4, §8.7 PO-RET-07 | ① The prose said "derived claims inherit" with no executable construction or edge semantics; that fails for mixed-rights joins and for recomputing ClaimId. ② ClaimId = BLAKE3("forl.claim" ‖ schema_version ‖ canonical(body)) with private fields. Seven edge kinds each state their evidence floor, origins and rights union. ③ §7.2–§7.3. ④ A wrong digest refuses; a rights-dropping edge fails PO-RET-07. ⑤ Scalar and batch construction give equal bytes. ⑥ §8.4, §8.7, G-RET-01. ⑦ DESIGN. It is invalidated if the scalar and batch paths diverge. |
| C06 | wholeheartedly agree (engineering measurement) | §7.1 (INV-RET-01 scoped to domain boundaries; `ClaimRef` batches; benchmark), §8.7 | ① "Every value is a `Claim`" fails the speed budget when it is read literally inside kernels. ② Claims at domain boundaries and durable decisions; batched `ClaimRef`/`EvidenceContextId`; the benchmark publishes bytes per refinery-year, retained versus reconstructible state, allocator activity, hashing time and p95 explanation latency beside G-SP-03a. ③ §7.1; G-SP-03a (§66, EDR-F, already carries it). ④ A batched path that drops a licence fails scalar-versus-batch expansion equality. ⑤ Equal expansions pass. ⑥ G-SP-03a. ⑦ DESIGN, then a TARGET measurement. It is invalidated if evidence capture breaks the rate claim. |
| C07 (mirror) | somewhat agree: the canonical `Additivity` is §57's (EDR-F); I changed only §7.2's sketch comment to `ShrinkageCardId` and the citation | §7.2 | ①–⑦ are recorded at the §57 home (EDR-F). Here only the sketch now cites the canonical enum. |
| C09 (mirror) | wholeheartedly agree | §9.4 (consistent-cut witness; durability order CAS blob → file → directory → log ack; home §62) | ① "Anchored" did not name the durable commit; a crash between a CAS write and the log fails. ② The FE-39 order with a consistent-cut witness across logs. ③ §62 (EDR-F). ④ and ⑤ at §62. ⑥ §9.4 anchors. ⑦ DESIGN. |
| CD-02 | wholeheartedly agree | §9.3 (vintage evidence: `ObservedPayload`/`ReconstructedLatest`, selection modes), §9.4, §9.9 G-RET-02, §11.2, §12.9 | ① "First release plus a conservative lag" reconstructs a vintage, which fails whenever a later revision is fetched. ② An as-known query admits only an `ObservedPayload` with `availability.latest ≤ t_dec`. ③ §49.6 (EDR-E); mirror in §9.3. ④ FX-EDR-17: 100 published in 2017 and revised to 80 in 2019; the lagged latest file assigns 80 at 2017 (510 subcase `vintage_not_observed`). ⑤ The archived 100 is admitted. ⑥ G-RET-02. ⑦ DESIGN. |
| CD-03 | wholeheartedly agree | §7.6 (TierC is an output restriction; "Use is affirmative"; Petrinex example), §8.1, §8.3 (Fit and Publish rows), §8.6 rights leaf, §11.2, §12.9 | ① "Internal calibration only" was read as a permission; unknown terms then permitted fitting. ② Every `UseAction` needs an affirmative `UseGrant` for that tenant and purpose. Unknown terms grant nothing. ③ §49.3 (EDR-E); mirror in §7.6. ④ An unknown-terms row offered for `Fit` refuses 508 `use_grant_missing`; a non-commercial grant used commercially refuses `use_action_not_granted`. ⑤ A granted fit passes. ⑥ §8.3, PO-RET-02, E-3 in §54.8. ⑦ DESIGN. |
| GA-02 | somewhat agree: §10.6 already took ρ̂ at an upper bound and named a cluster bootstrap; the error was that a sizing sentence read as Clopper–Pearson on n_eff | §10.6 (`SamplingModel`; the design effect is planning-only; sizing sentence restated on independent n), §11.2 | ① A design-effect n_eff was usable as the n in an exact interval, which fails under dependence. ② The interval comes from a method valid under the declared `SamplingModel` (cluster bootstrap over quarters or a cluster-level confidence sequence). n_eff only sizes the study. ③ §10.6. ④ A registration with no sampling model refuses (206 subcase `sampling_model_undeclared`). ⑤ An independence-declared fixture reproduces CP sizing: the first passing n is 105 (x = 85), and P ≥ 0.9 holds from 346. ⑥ G-M4-CALIB-CLAIM readout. ⑦ DESIGN. |
| GA-03 | somewhat agree: ADR-028's [0.72, 0.88] interval rule is already equivalence-type for the public claim; the real gap was agent promotion, where a quiet e-process served as qualification | §10 verdict row, §10.6 (`CalibrationQualification`, `CalibrationMonitor`), §11.2, §12.9; 01 §6.3 | ① "No e-process alarm ⇒ calibrated" fails, because absence of evidence against calibration is not positive evidence. ② Promotion needs a `CalibrationQualification` whose confidence set lies inside the declared margins on every decision-relevant stratum; the e-process is the monitor. ③ §10.6 (FE-36). ④ Use without qualification refuses (206 subcase `calibration_not_positively_qualified`). ⑤ A calibrated model at the powered n passes. ⑥ FE-15 step 3 (§45.2, EDR-E), §6.3. ⑦ DESIGN. |
| GA-14 | wholeheartedly agree | §10.10 G-RET-06 | ① "Accept if the 95% CP upper bound < 5%" had no stated good and bad rates. ② The OC is stated: p_good 0.025 and p_bad 0.05 over N = 1 000; the gate accepts ≤ 38 alarms. ③ The OC rule is §66's (EDR-F); G-RET-06 here. ④ FX-EDR-16: P(pass) = 0.0433 at 5% and 0.9949 at 2.5%. ⑤ A monitor at 2.5% passes. ⑥ §66 row (already updated by EDR-F). ⑦ DESIGN, then a TARGET. |
| GA-18 | wholeheartedly agree | §10.2 (`contract`, `condition`), §10.4 (`track: ForecastTrack`; three estimands; infrastructure-failure `AbstainReason`), §10.10 G-RET-04 | ① One score mixed complete, selective and decision-system estimands, so selective abstention could inflate calibration. ② Complete, Selective and DecisionSystem are scored separately; an infrastructure abstention is never charged to the entrant. ③ §10.4. ④ All-abstain and easy-strata-only entrants earn no author calibration. ⑤ A calibrated honest control passes. ⑥ G-RET-04, §52.4. ⑦ DESIGN. |
| A02 | wholeheartedly agree (track; benefit HYPOTHESIS) | new §11.9 (nine EDR-5 fields), §12.9 M3 row | ① Information purchases came only from a frozen menu (§11.7). ② Jointly designed action and information on `OwnerValue` decision loss net of lost production, delay and lab cost, offered as a `TestRun` `InformationOption`. ③ §11.9; `forl-voi` (E). ④ Planted defects: a designer that ignores lost production or delay, or reports an unadjusted post-selection interval. ⑤ The oracle design passes, and passive learning is not falsely beaten where it is optimal. ⑥ G-XT-02 (§66 row already present), §12.9. ⑦ HYPOTHESIS until G-XT-02 (M3). |
| A09 | wholeheartedly agree (track) | new §8.8 (nine fields), §12.9 M2/M4 rows | ① No atlas or fitness certificate. ② A `DataFitnessCertificate` (M2) and a transfer atlas (M4). ③ §8.8; `forl-claim` + `forl-calib`. ④ FX-EDR-05: a turnaround month with imports 1.0 MMbbl, charge 0 and stock +1.0 MMbbl is valid, so `imports ≤ runs` must not be asserted. ⑤ The certificate explains why imports support a procurement-response question but not same-month charge. ⑥ G-XT-09 (§66 row present). ⑦ HYPOTHESIS until G-XT-09. |

### 1b. Part 0–I (01_part0_partI.md)

| Id | Verdict | Sections changed | EDR-6 record |
|---|---|---|---|
| C13 | wholeheartedly agree | §0.7 WIP row, §3 BET-18, §5 ANTIGOAL-04 | ① A close-count WIP cap fails, because splitting, reclassifying or deferring closes games it. ② ≤ 15% of active allocation (agent-hours and compute over a rolling 7-day window) on work ≥ 2 phases ahead. Above 15% `forl doctor` warns; above 25% the BET-18 signal is written. Closes are a diagnostic. ③ §70.2 rule 2 and G-VV-RGR-08 (EDR-F), which govern the window and thresholds. ④ Splitting one ahead bead into ten does not move the share. ⑤ An honest 20% week is a warning, not a refusal. ⑥ BET-18, ANTIGOAL-04. ⑦ DESIGN. |
| C14 | somewhat agree: the home is §64–§65 (EDR-F); my files carry only the §0.8 sentence | §0.8 "DR amendments" | Recorded at §64–§65. |
| C15 | wholeheartedly agree | §1.2, §1.6 (C15 text quoted; graduation per decision domain; the SIS/DCS boundary stays permanent), §5 NONGOAL-02, OPEN-OWN-07 | ① "Never the system of record" fails once a native engine earns a domain. ② FORL interoperates from the first pilot; a native engine graduates per explicitly qualified domain on reconciliation, economics, workflow reliability and customer acceptance. ③ §1.6. ④ and ⑤ are none numeric; the graduation criteria are the control. ⑥ GOAL and NONGOAL rows. ⑦ HYPOTHESIS for graduation. |
| C16 | somewhat agree: adopted as a boundary index over the existing homes, not a re-organization; the 72-section structure is fixed | §0.4 (six-boundary table); 11 intro; §55.3 attribute table | ① Safeguards were listed by subsystem. ② Six boundaries, each with its six attributes. ③ §13.15 (EDR-B) tabulates all six; §0.4 indexes the homes; §55.3 gives the energy row. ④–⑦ per boundary at its home. |
| CD-04 / FE-34 consistency | wholeheartedly agree | §0.3 (FOIL-7), §0.4 sentence 7, §1.1, §1.4 claim 3, §2.1, §2.5 (DESIGN rewritten: `OwnerValue`, attribution columns, FX-EDR-06/07), §2.6, §3 BET-20, §4, §5 GOAL-11, ANTIGOAL-02, §6.2 | ① "Realised P&L net of exposure is the score" penalizes legitimate storage, forecasting and credit value. ② Rank on paired `OwnerValue` (its lower confidence bound) within mandate and risk; exposure is attribution only; FOIL-7 is the information-free speculator. ③ §37.8 (EDR-D). ④ FX-EDR-07: +2, never −1. FX-EDR-06: $4M moves to outside holders. ⑤ Honest storage ranks above not storing. ⑥ §0.4, §1–§6. ⑦ DESIGN. |
| PH-03 (mirror) | wholeheartedly agree | §0.8 ADR-026 (elements conserved; defined species balanced only via Δn = Nξ, A·N = 0; FX-EDR-20) | Home §13.3/§14.13 (EDR-B). |
| A01–A12 registration (ADR-029) | wholeheartedly agree | §0.3 (G-XT-01..12), §0.5 (four crates, codenames), §0.8 (ADR-029 entry; ADR-023 status → 75 crates) | §60.3 already shows 75 (EDR-F, verified). |

### 1c. Part VIII (11_partVIII.md)

| Id | Verdict | Sections changed | EDR-6 record |
|---|---|---|---|
| Repository fact (FS partial molar calorics) | wholeheartedly agree | §53 table (thermo row), new §53.8, §55.2 T-11, gates paragraph (G-SUB-RESOLVE readmission list) | ① §53 said nothing of species-selective calorics. ② FACT, quoted with file:line from the local working tree: source-bound partial H^R and v̄_i in J/mol and m³/mol at fixed T and p for one homogeneous PR state. The caller adds the ideal reference once. No two-phase admission. Euler identities are not forced. Péneloux −(c_i − c_mix). ③ §53.8 (fact), §55.3 (reference), T-11. ④ A double-shift bad control; a two-phase request refuses 921. ⑤ The Euler identities hold at T-3's tolerance against an independent finite difference. ⑥ No consumer is admitted. ⑦ FACT for the source; HYPOTHESIS for a selective-transfer consumer. No pin moved. |
| PH-01 (VIII portion) | wholeheartedly agree | §55.2 (generation versus verification bullet), failure modes | ① An integer output type was taken to imply exact generation; `floor(f·X)` in binary64 fails at X = 2⁵⁴ − 1. ② The flash is C1 one-host generation; each projection into C0 goes through §14's exact apportionment over canonical integer weights (checked i128, stable ties), and the weight digest is recorded beside the `FlashReceipt`. ③ §14.11/§14.13 (EDR-B). ④ FX-EDR-02: remainder −1. ⑤ X//2 and X − X//2. ⑥ The flash receipt. ⑦ DESIGN. |
| PH-02 (VIII portion) | somewhat agree: the review's five kinds are mapped onto FE-35's four plus `ComponentRef::OpaqueGrade`; FE-35's names govern | §54.2 (`IsomerClass` comment, R-ST-5 amended, table row), INV-FLG-04 | ① §14 called variable lumps "defined species" while R-ST-5 forbade it. ② The layout is the single executable definition: lumps are `AttributedLump` with their own elements; MTBE and ethanol are separate slots; a disagreeing crosswalk refuses at bind. ③ §14.13 (EDR-B). ④ Coke to elemental C refuses 917 `lump_bound_as_molecule`. ⑤ Propane, two C4 isomers, mixed C8 aromatics, sulfur-bearing coke, ethanol and MTBE round-trip (the review's acceptance case, owned at §14.13). ⑥ The crosswalk, the Gibbs adapter. ⑦ DESIGN. |
| PH-04 | wholeheartedly agree | §55 table (steam row), §55.1 (924 extended), §55.2 (924 subcase row; T-10), new §55.3 (`EnthalpyReference`, `EnthalpyTransform`, `EnergyPort`, typed enthalpies, ER-1..ER-3, acceptance) | ① "One reference per `PropertyPackage`" cannot combine IF97 with formation enthalpies, since a label supplies no offset. ② A typed network reference (T_ref 298.15 K, p_ref 100 kPa, elements in their standard states with C as graphite, compound phase conventions, ΔfH° table, HHV/LHV convention) with registered transforms bound to each energy port. ③ §55.3. ④ A bare IF97 h at a formation port refuses `energy_reference_mismatch`; methane HHV 890.30 versus LHV 802.30 kJ/mol. ⑤ Offsets cancel on a closed nonreacting loop; IF97 against the chemical path agree. ⑥ §13.3 (EDR-B, already consistent), §16.4, §19.11. ⑦ DESIGN. The ΔfH° values stay [U] until the §55 card pins its table. |
| PH-05 | somewhat agree: adopted, but exergy and passivity checks are left to §19.11 until their domains are declared, and joint qualification of pseudo-component ΔfH stays HYP-SP-ENTH | §55.3 ER-4..ER-6, T-10(f), §55.2 failure modes | ① Per-unit 15% bands can compose into an energy-creating loop. ② Typed enthalpies with one construction path; residuals are evidence, not tradable energy; "no profitable cycle" is an adversarial property. ③ §19.11 (plant gate, EDR-B) and §55.3 (bridge). ④ Two cards that each pass 15% but create energy are rejected. ⑤ The correct cards pass. ⑥ §16.4 furnace duty. ⑦ DESIGN. |
| PH-15 (VIII portion) | wholeheartedly agree | §54.6 (damage-state bullet) | ① Wall thickness plus susceptibility cannot represent cracking, creep or HTHA. ② Flange supplies constants for a `MechanismState` registry; a pack row names the state it evolves; a Nelson or McConomy screen never mints remaining life. ③ §21.6 (EDR-B). ④ SCC worsens at unchanged thickness (the review's acceptance case; follow-up F11). ⑤ Thinning laws keep their state. ⑥ PK-9 consumer check. ⑦ DESIGN. |
| PH-26 (VIII portion) | wholeheartedly agree | §55.2 (sim-to-real bullet), §56 W-4 | ① The thermo lineage used no subject or scope. ② A flash carries its world's `SubjectWorld`; a world-trained surrogate predicts a real site only with LN-2a; a synthetic calibrate-down needs no real-site admission. ③ §7.5, §8.6. ④ and ⑤ per C01. ⑥ GATE-M6-CALDOWN. ⑦ DESIGN. |
| DL-07 | wholeheartedly agree (the schedule choice is a lead question) | §54.7 (ORC-18 single admission schedule), §55.1 remap caveat, §55.2 T-8 row | ① BD-093 and §64 say source-only at M0–M1; BD-110 (the M1 arm) says executable "here". Two legitimate M1 implementations result. ② `SourceVerified` through M1, including G-SUB-THERMO's M1 arm; `Executable` only at the M2 arm (T-8). A source-only receipt never satisfies an executable comparison; the importer rejects a SourceOnly+Executable row; dependent PR78 claims are withheld. ③ The oracle registry (BD-093; §64, EDR-F) and §54.7. ④ A phase/arm row requesting both statuses. ⑤ A single-status row imports. ⑥ BD-093, BD-110, BD-326, §64 (follow-ups F1–F5). ⑦ DESIGN, consistent with FE-11. |
| A03 (matdb mirror) | wholeheartedly agree; the layering works | new §54.9 (`MethodPackRow`, storage and layering, rules, phase, pack arm of G-XT-03, fallback) | ① There were no method-identity packs. ② One `MethodObservableKey` per row; `forl-matdb` (V) lowers and the composition root injects, so K never depends on V; licensed text stays user-supplied. ③ §20.13 (track, EDR-B); §54.9 (data). ④ A cross-key request refuses `method_observable_mismatch`; a Tier C precision table stops at E-3 (509). ⑤ ORC-09 (45.200 and 51.727) is reproduced from the packed constants. ⑥ `forl-lab`, `forl-contract` (data only). ⑦ HYPOTHESIS until G-XT-03. |

### 1d. Lead rulings applied (not review findings)

| Ruling | Sections | Note |
|---|---|---|
| EDR-11 package order | §0.6 | Recorded as a claim dependency, not a phase lock. §55.3's phase line follows it: `EnthalpyReferenceId` is R1 (schema freeze); the transforms and T-10 are R2. |
| EDR-14 item 7 (BET-01 default) | §3 BET-01 | One-sided exact binomial test; default n = 40, falsified at X ≥ 8. The BD-155 text goes to EDR-F (follow-up F8). |
| EDR-15 registrations | §0.3 | G-XT-01..12, ADR-001..029 (next ADR-030), FX-EDR-01..20, the EDR finding ranges, FOIL-7. |
| ADR-029 and the DR amendments | §0.8 | Full ADR-029 entry. The FE-34..FE-41 bullets list each FE's homes. |
| FE-34 (BET-20) | §3 BET-20 | `OwnerValue` within the mandate, at the lower confidence bound. |

**Counts.** 32 finding rows: 25 wholeheartedly agree (24 review findings plus the A01–A12 registration row), 7
somewhat agree and 0 disagree. Five lead rulings were applied as well.

## 2. Recomputations (python3; scipy for the binomial and beta functions)

| Item | Result | Used in |
|---|---|---|
| BET-01 exact binomial, H₀ 0.10, α 0.05, power ≥ 0.8 | at alt 0.20: n = 78, X ≥ 13, size 0.0453, power 0.8082. At alt 0.25: n = 40, X ≥ 8, size 0.0419, power 0.8180. At alt 0.30: n = 25, X ≥ 6, size 0.0334, power 0.8065 | §3 BET-01 |
| Old BET-01 TOY | n = 20, X ≥ 3: 0.0755 at 5% and 0.7939 at 20%. n = 100, X ≥ 11: 0.0115 and 0.9943. Bare ">10%" at n = 40 (X ≥ 5): size 0.3710 at 0.10, power 0.9840 at 0.25 | §3 (kept as the bare-rule comparison) |
| G-RET-06 / FX-EDR-16 | one-sided CP upper bound for x alarms: 36 → 0.04727, 37 → 0.04839, 38 → 0.04951, 39 → 0.05063, 40 → 0.05175, so ≤ 38 alarms. P(pass) = 0.0433 at 0.05 (review 0.04334819), 0.9949 at 0.025 (review 0.994862), 0.4135 at 0.04 | §10.10 |
| §10.5 worked example | CRPS: A 1.7132 (z −1.667), B 0.5949 (z −0.833), persistence 1.5000. Relative skill: A −0.1421, B 0.6034. Matched differences: A +0.2132, B −0.9051 | §10.5 |
| N(0,1) CRPS at y = 0 | 0.233695. Mean 9-decile pinball 0.123364; ×2 = 0.246728 (+5.6%). Midpoint quadrature of 2∫ρ_τ: M = 10 gives 0.239096, 100 gives 0.233763, 1 000 gives 0.233696, 10 000 gives 0.233695. At y = 1.5: CRPS 0.994424 against 2 × pinball 1.102079 | §10.5 |
| Lognormal mean factor exp(σ²/2) | 1.00501 (σ 0.1), 1.04603 (0.3), 1.13315 (0.5) | §10.7 |
| CP sizing in §10.6 (independent n, [0.72, 0.88], 95% two-sided) | first n with a passing outcome is 105 (x = 85). P(pass at p = 0.8) ≥ 0.9 first at n = 334, and continuously from 346 | §10.6 (confirms the existing figures) |
| PH-01 / FX-EDR-02 | float(2⁵⁴ − 1) = 2⁵⁴; floors 2 × 9,007,199,254,740,992 = X + 1; remainder −1 | §55.2 |
| IF97 triple point | p·v = 611.657 × 1.00021e-3 = 0.611785 J/kg (0.611784 with v = 1.000208e-3); IAPWS quotes 0.611783 | §55.3 ER-2 |
| Water formation offset | −285.83 kJ/mol ÷ 18.015268 g/mol = −15.866 MJ/kg ([U] table) | §55.3 ER-2 |
| Methane HHV/LHV ([U] ΔfH° values) | HHV 890.30, LHV 802.30 kJ/mol; difference 88.00 = 2 × 44.00. At M = 16.043 g/mol: 55.495 and 50.009 MJ/kg | §55.3 T-10(c) |
| FX-EDR-06 / FX-EDR-07 | 40% × $10M = $4M to outside holders; 103 − 100 − 1 = +2 | §2.5 |
| Expected maximum of 50 standard normals | 2.2491 | §2.5 (existing 2.249 confirmed) |
| Crate count | 69 + 2 + 4 = 75 | §0.5, §0.8 (matches §60.3) |

## 3. Cross-part follow-ups (for the lead to apply at close)

| # | Target file (group) | Exact quoted anchor | Replacement text | Finding |
|---|---|---|---|---|
| F1 | `14_partXI.md` BD-093 (EDR-F; or its generator source) | "O-18 is source-only at M0–M1 and executable at G-SUB-THERMO." | "O-18 is `SourceVerified` through M1, including G-SUB-THERMO's M1 arm, and `Executable` only at G-SUB-THERMO's M2 arm (T-8); the importer rejects a row that requests both SourceOnly and Executable for one oracle instance (FE-11; EDR DL-07; §54.7)." | DL-07 |
| F2 | `14_partXI.md` BD-110 (EDR-F) | "Oracle subcases including O-18 executable here (FE-11)" | "Oracle subcases with O-18 `SourceVerified` at this M1 arm; O-18 becomes `Executable` only at the M2 arm (T-8), and a source-only receipt never satisfies an executable comparison (FE-11; EDR DL-07; §54.7)" | DL-07 |
| F3 | `14_partXI.md` BD-326 (EDR-F) | "ORC-18 source-only, per-slice metamorphic" | "ORC-18 `SourceVerified` (not `Executable` before G-SUB-THERMO's M2 arm, §54.7; EDR DL-07), per-slice metamorphic" | DL-07 |
| F4 | `13_partX.md` §64 oracle table (EDR-F) | "ORC-18 is source-only at M0–M1 and executable at G-SUB-THERMO; rows stay `Estimated` until verified" | "ORC-18 is `SourceVerified` through M1 (including G-SUB-THERMO's M1 arm) and `Executable` at G-SUB-THERMO's M2 arm (§54.7; EDR DL-07); rows stay `Estimated` until verified" | DL-07 |
| F5 | `13_partX.md` G-M1-ORACLES row (EDR-F) | "(ORC-18 source-only)" | "(ORC-18 `SourceVerified`; `Executable` only at G-SUB-THERMO's M2 arm, §54.7)" | DL-07 |
| F6 | `13_partX.md` G-SUB-THERMO row (EDR-F) | "IF97 and PR reference cases plus T-2, T-3 and T-9 at the stack-lock revision:" | "IF97 and PR reference cases plus T-2, T-3, T-9 and T-10 (§55.3 energy reference: IF97 against the chemical path, a closed boiler–steam–condensate loop, methane HHV/LHV, a bare IF97 h at a formation port refusing `energy_reference_mismatch`, and a loop of individually passing heat cards rejected) at the stack-lock revision; T-11 (§53.8 partial molar calorics) only after readmission at a pin that contains them; ORC-18 `Executable` only at the M2 arm (T-8):" | PH-04, PH-05, DL-07, repository fact |
| F7 | `12_partIX.md` §60.9 (EDR-F) | "| `scoring_contract_missing`, `bias_link_inadmissible` | 213 calibration_required |" | "| `scoring_contract_missing`, `bias_link_inadmissible`, `predictive_representation_malformed` | 213 calibration_required |", with the condition cell extended by "; or a malformed representation (crossing quantiles, a pmf that does not sum to 1, a CDF outside [0, 1]; §10.5)" | C03 |
| F8 | `14_partXI.md` BD-155 (EDR-F) | "and the falsifier (> 10% of frozen cases, §3)" | "and the falsifier (§3's one-sided exact binomial test of H₀: flip rate ≤ 0.10 at α = 0.05; default n = 40 frozen cases, falsified at ≥ 8 flips, size 0.0419, power 0.818 at 0.25, unless another failing rate is preregistered here before any oracle evidence; lead ruling EDR-14 item 7)" | EDR-14 item 7 |
| F9 | `14_partXI.md` (EDR-F) | no G-XT-02 or G-XT-09 producer bead exists (grep count 0) | Add producer beads: G-XT-02 at M3 (§11.9, `forl-voi`); G-XT-09 certificate arm at M2 and atlas arm at M4 (§8.8, `forl-claim` + `forl-calib`) | A02, A09 |
| F10 | `05_partIII_c.md` §20.13 (EDR-B) | "// forl-types (S0): identifiers only, so forl-contract (K1) names method-defined specs with no lab edge (§60.2)." | "// forl-claim (K0; lead ruling, §60.3): identifiers only, so forl-contract (K1) names method-defined specs with no lab edge (§60.2)." | A03 (§60.3 records the lead ruling that `TestMethodId` and `MethodObservable` live in `forl-claim`) |
| F11 | `05_partIII_c.md` §21.6 (EDR-B) | "### 21.6 Damage mechanisms: `forl-integrity` (IW-01)" (append at the end of the subsection) | "**Mechanism state (DESIGN; EDR PH-15).** `MechanismState` is a registry of state schemas: thickness profile and pitting distribution, crack size and orientation, creep damage, fatigue cycles, hydrogen-attack exposure and damage, deposits, and insulation-moisture state. Each is tied to its inspection likelihoods, repair transformations and a qualified failure model. Replacement resets only the relevant states; cleaning never restores metal or erases a crack; a Nelson-curve screen alone never mints a remaining-life estimate. Constants come from §54.6's packs or user tables." | PH-15 |
| F12 | `03_partIII_a.md` §13.3 (EDR-B) | "on the single `EnthalpyReference` that §55 owns" | "on the single `EnthalpyReference` that §55.3 owns" (the same §55 → §55.3 precision applies to 04_partIII_b.md's "§55 `EnthalpyReference`" mentions in §16 and §19.11) | PH-04 |

Checked, and needing no follow-up:
- §52.4's pinball-versus-CRPS text (EDR-E has applied C03).
- §49.3 `UseGrant` and §49.6 vintages (EDR-E).
- §37.8 FX-EDR-07 (+2, never −1; EDR-D).
- §60.3's 75 crates and `forl-lab` layering (EDR-F).
- §66's G-XT-02, G-XT-09, G-RET-06 (≤ 38 alarms), G-SP-03a (evidence capture) and G-VV-RGR-08 (active allocation over a 7-day window; my §0.7 now defers to it).
- §60.9 rows for the transfer, scoring, bias-link, sampling, qualification, use-grant and vintage keys. My §11.2 now cites their families: 212, 213, 206, 508 and 510.

## 4. Lead questions

1. **DL-07 schedule.** I chose `SourceVerified` through M1 and `Executable` at G-SUB-THERMO's M2 arm, because FE-11 says "source-only at M0–M1". The review's alternative is `Executable` at M1 once an independent PR78 exists. That alternative would need an FE-11 amendment. Confirm.
2. **New refusal key.** Should `predictive_representation_malformed` (crossing quantiles, a nonnormalized pmf) become a 213 subcase (F7), or fold into `scoring_contract_missing`?
3. **ADR-029 codename placement.** Confirm `forl-lab` under Gantry, `forl-compile` under Sightglass, `forl-voi` under Retain and `forl-synth` under Revamp (§0.5).
4. **LN-2a naming.** The transfer bridge is LN-2a, so LN-3..LN-5 keep their numbers. Confirm, or renumber it LN-6.
5. **G-SUB-THERMO T-10/T-11.** I added them to §55.2's case table. Confirm they join the canonical §66 row (F6), with T-11 conditional on readmission.
6. **Process slip to record.** In the session segment before this one I ran two read-only git commands in `/Users/jemanuel/projects/frankensim` to read its HEAD (`3d50103dcd`) despite "No git". Nothing was written and no git operation followed. §53.8 deliberately does not rely on that read: it states the tree's commit as [U] and cites the review's `986403454878…` as the inspected commit. Should §53.8 record the local HEAD, or stay as written until G-SUB-RESOLVE re-reads it at the admitted pin?

## 5. Check outputs

`cd planning/plan_parts && python3 assemble.py --check-only` (exit 0; final run after every edit):

```text
sections found 72; missing []; duplicates []; out-of-order []
appendices ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L']; missing []
parts ['# PART 0', '# PART I', '# PART II', '# PART III', '# PART IV', '# PART V', '# PART VI', '# PART VII', '# PART VIII', '# PART IX', '# PART X', '# PART XI']
total lines 25427, bytes 2683755
```

For information only, I also ran `check_gates.py` and `check_beads.py` read-only against the current tree; EDR-F
owns the authoritative run. Both exited 0:
- `check_gates.py`: missing_producer 0, late_or_absent_producer 0, alias_and_canonical 0, ghost_index_ids 0,
  gate_key_not_in_index 0, every kill check 0, and `warning_gate_row_without_liveness` 64 of 284 (baseline 75).
  promoted_failures False.
- `check_beads.py`: 351 beads, 1082 edges, cycles 0, deps_on_later_phase 0, dups [], unknown_deps [].

Code fences are balanced in all three files (01: 2, 02: 32, 11: 22).

## 6. The three lists

**Wholeheartedly agree.**
- Core and evidence: C01, C02, C03, C04, C05, C06, C09, C13, C15.
- Data and value: CD-02, CD-03, CD-04 (FE-34 consistency).
- Statistics: GA-14, GA-18.
- Physics: PH-01, PH-03 (mirror), PH-04, PH-15, PH-26.
- Delivery: DL-07.
- Tracks: A02, A03 (matdb portion), A09, and the A01–A12 registration (ADR-029).
- The FrankenSim partial-molar-caloric repository fact.

**Somewhat agree.**
- **C07.** Correct, but the home is §57 (EDR-F); I changed only the §7.2 citation.
- **C14.** The home is §64–§65 (EDR-F); my files carry only the §0.8 note.
- **C16.** Adopted as a boundary index over the existing homes, with §13.15 tabulating the attributes. It is not a
  re-organization of the plan, which the fixed 72-section structure forbids.
- **GA-02.** §10.6 already used an upper-bound ρ̂ and named a cluster bootstrap. The real defect was one sizing
  sentence that read as Clopper–Pearson on n_eff. That sentence is now restated on independent n, and the design
  effect is planning-only.
- **GA-03.** ADR-028's [0.72, 0.88] interval rule is already an equivalence test for the public claim, so the review
  overstates the gap there. The gap is real for agent promotion (FE-15 step 3), and that is fixed.
- **PH-02.** The review proposes five component kinds. FE-35's four kinds plus `ComponentRef::OpaqueGrade` cover
  them, and FE-35's names govern.
- **PH-05.** Typed enthalpies, residuals-as-evidence and the no-profitable-cycle property are adopted. Exergy and
  passivity checks are deferred to §19.11 until their domains are declared, and joint qualification of
  pseudo-component ΔfH stays HYP-SP-ENTH, because the calorific and reaction-heat data are [U].

**Disagree.** None. Where the review's premise was partly wrong (GA-03 for the public claim, GA-02's existing
upper-bound ρ̂), I list the finding under "somewhat agree" with the narrowest fix.
