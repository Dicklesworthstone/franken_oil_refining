RESULT_STATUS: MATERIAL_INCREMENT

# P01-AN · Mining → refining transfer (analogy / conceptual blend)

Run `20261127-forl-arch` · Assignment `P01-AN-mining-to-refining-transfer` · 2026-11-27 · read-only; this file is
the only write.

**Cite keys.** MP §n (Ln) = FrankenMining plan
(`/Users/jemanuel/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md`), section and start
line. MC = mining code under `franken_mining/crates/`. R2/R6 = `planning/research/R2_…`, `R6_…`. DR Ln =
`deep-research-result-chatgpt.md` line. E###/U## = MOR_CASE.md (IDs re-checked after its 2026-11-27 edit; cited rows
unchanged; U13 is new). FACT = checked in a cited file; INF = my inference; UNK = not established.

## WHAT I CHECKED

- **MP, read directly:** §0 (L20–212); §4.2–4.3 (L421–446); Part II §6–§10.4 (L515–1040); §14.4 (L2112);
  §15.1–15.3, §15.6 (L2218–2480); §16.1 (L2661); §17.5–17.6 (L3206); §20.1–20.4, §20.8–20.9 (L3944–4166);
  §22.1–22.2, §23.1–23.6 (L4800–5213); §24.1–24.3 (L5356); §28.1–28.5 (L6390–6585); §30.1, §30.4, §31.3;
  §33.3, §34.1–34.2, §34.4–34.5 (L7207–7405); §37.1–37.2, §37.4 (L7545–7851); App. K.3–K.5 (L9315–9470).
- **R2 digest** in full; its key claims re-checked against MP.
- **MC inspected:** `fmine-claim/src/lib.rs:1-140` (`SpatialSupport` L45, `AdditivityClass` L62, `UuTerm` L88);
  `fmine-time/src/lib.rs:654` (`QuadTemporalStamp`); `fmine-units/src/lib.rs` (`Qty<D,B,R>` L163, Wet/Dry L107–110,
  metal stages L120–132); `fmine-gen/src/seal.rs:1-60`, `harness.rs` signatures; `fmine-flow/src/{lib,graph}.rs`;
  `fmine-recon/src/{lib,bilinear}.rs`; crate-wide grep for mix/blend rules and UU forms.
- **Refining:** MOR_CASE in full; DR L11–130, L176–470, L556–604; R6 §0, §1.5, §5, §6.3, §7, §8, §9.
- **Not read:** MP §11–13, §16.2–19, §21, §25–27, §29, §32, §35–36, §38–39, App. A–J bodies; R1/R3/R4/R5 bodies
  (used via MOR rows); `planning/brenner/analyses/` and other raw outputs (excluded by the brief). Nothing was built.
- **Staleness (FACT):** R2 §1.3 says `fmine-recon` does not exist. It now exists (files dated 2026-11-27, BD-149/150/151:
  WLS, gross-error, bilinear). No claim depends on this.

### Structural-difference tests

| Difference | Result | Claims |
|---|---|---|
| Stock (orebody) vs flow | Strata breaks. The belief-ledger *role* survives as a **dynamic** hidden-plant-state ledger. The depleting stock is equipment life, catalyst cycle and corrosion allowance, not a reserve | c14, c18 |
| Geology vs assay/market/reliability uncertainty | Epistemic core transfers unchanged. Scenario keys and reference classes change. The calibration gap becomes measurable monthly | c01, c12, c13 |
| Mine-to-mill vs mass/volume/yield/custody | Reconciliation math transfers verbatim. Basis (mass, not volume) and the conserved set per node type change | c05, c28 |
| Reserve codes vs RFS/EPA/PSM | Reserve-law artefacts drop. The "record the human act, render many" pattern stays. Tradable compliance instruments are new | c07–c09 |
| One product vs joint-product spread | Single-solve shadow prices break (degenerate duals). Prices must be cointegrated | c10, c13 |
| Decision clocks | Hierarchy transfers; hour-scale and turnaround clocks are added; token cadence becomes an issue | c16, c17 |
| Capital structure | CapitalProgram transfers; candidate kinds and the regime process change | table row 11 |

## TRANSFER TABLE

V = verbatim · A = adapt · B = breaks (pattern at most).

| # | Mining mechanism | Verdict | Adaptation | Breakpoint | Cites |
|---|---|---|---|---|---|
| 1 | Four planes; agents are principals | V | One plane-set per world (`Real` / `Synthetic(id)`) | — | MP §6.1; E021 |
| 2 | Universal `Claim` fields | A | Refining support enum; additivity with blend rule and basis; validity keyed to assay-library, LP-model and catalyst-cycle versions | Code support/additivity are mining-only | MP §8.1; MC claim L45–69 |
| 3 | Evidence classes; NL-3 | V | Library assay applied to a cargo = `Transferred{aoa}`; incumbent output = `Assertion` until parity | "Measured (instrument)" rule is reserve-law-only | MP §7.1; E066, E107 |
| 4 | NL-1..8; knowledge states | V | NL-7 join extended to licence and world taint; stale gauge = `not_observable` | — | MP §7.2–7.3 |
| 5 | KK/KU/UU stack, three UU forms | V (plan) | New KUs and refclasses | Code `UuTerm` is a struct, not the forms | MP §9; MC claim L88 |
| 6 | Quad-temporal stamp; `as_of_decision` | V | Lab sample vs result time; data vintages | Gym needs sim-time vs wall-time | MP §6.3; R6 §8.5; E115, E039 |
| 7 | Forecast ledger; monitors; UU→KU | V | Daily resolution; agent authorship | Autocorrelation; RFC 3161 meaningless in sim time | MP §10 |
| 8 | DecisionCard | V | "Buy information first" = assay, test run or inspection | KPI field inherits row 10 | MP §22 |
| 9 | Three-gap PlanCertificate | V / A | Pooling relaxation bounds; often `opt_gap=None` | `ClosureExact`, `BzLp` are pit-only | MP §15.2; R6 §5.3 |
| 10 | KPI shadow prices, price list | A | Marginal values by paired or parametric re-solve | Degenerate duals are non-unique | MP §23.6; E084 |
| 11 | CapitalProgram / candidates | A | Turnaround, debottleneck, reversible conversion, closure, regional M&A, H₂ contract; regime jump process | Exploration, junior and stream kinds drop | MP §23; E063, E077 |
| 12 | Planning hierarchy, churn KPI | A | Hour-scale scheduling and turnaround clock | Shortest mining layer is per shift | MP §15.3; E076 |
| 13 | Blend/destination LP §15.6 | A | Netback objective; tank pooling; unit modes | Lane cut-off and pit precedence drop | MP §15.6; R6 §5.2 |
| 14 | `fmine-lp` PDLP; NONGOAL-006 | B | Warm-started LP, QP/SQP, MILP | Approximate, no QP; "decomposes" premise fails | E056, E085; R6 §5.6 |
| 15 | Hard-false flags; token; INV-011 | V / A set | Keep exec and regulatory flags; swap the two mining-domain flags; world taint | U02; 15-min tokens at hourly cadence | MP §0.4, §31.3; E080 |
| 16 | Safety-semantic refusals 4xx | A | CoA over all spec layers; stale IOW probe; unknown compatibility | Content new | MP §8.4; DR L224 |
| 17 | Envelope, exit codes, verb registry, agent model | V | Gym verb cluster; simulated principals | — | MP §30; E094 |
| 18 | Confidentiality lattice and walls | A | Add trading book, competitively sensitive information, licence tiers | MNPI-only is insufficient | MP §6.5; E107, E089 |
| 19 | Layers S0→T, `check-*`, LOC protocol, GATE/INT/KILL | V | Simulator in E; budgets re-derived | — | MP §28, §34; K.3 |
| 20 | Data gates | A | No-data fallback is the base case (U01) | No public per-site ops data | MP §34.4; E070 |
| 21 | GB-38 wedge method | V / B | Re-elicit over refining candidates, including the gym | "Reserve" half is reserve law | MP §37.2 |
| 22 | Dependency firewall | A | fs-thermochem as early pinned dependency; matdb format gate | Owner wants FrankenSim early | MP §37.4; E003, E048 |
| 23 | Chapter template | V+2 | Add fidelity ladder and gym exposure | — | E026; R6 §0 |
| 24 | Touchstone reconciliation | V math / A | Mass and elements; volume is a projection; node-typed conserved set | Volume not conserved | MP §20; R6 §8 |
| 25 | Crucible cards; P754 check-in/check-out | A | Delta-base yield cards with validity boxes; catalyst as latent state | P754 is a mining code | MP §17.3–17.5; R6 §4.0 |
| 26 | Custody; REF-403 | A | API MPMS chain; release refusal | CTL/CPL tables licensed | MP §17.6; R6 §8.4 |
| 27 | Sealed truth + harness | A / B | Closed-loop latent state; secret evaluation seeds | Key derivable from seed | MC seal.rs; MP §33.3 |
| 28 | Strata; Lodestar; Hallmark | B | Plant-state ledger; VOI before a cargo; human-act pattern | Geostatistics, point process, reserve law | MP §11, §13, §24 |
| 29 | TARP automaton; CCV quality; RequirementSet | A | IOW automaton; safeguard verification; permit and spec traceability | — | MP §14.4; R2 §1.4 |
| 30 | Bullion / FA bridge | A | LIFO/LCM/RIN workpapers; shadow ledger | FA gaps; real-clock effects | E038–E042, E093 |
| 31 | Incumbent coexistence | A | Real lane: score, never replace | Gym must supply its own LP and scheduler | MP §4.2, §16.1; R6 §5.3 |
| 32 | Public-lane integrity (bind-to-bytes, live-dependency proof) | A | Entity resolution as Claims | No shared facility key | MP K.4–K.5; E106, E112 |
| 33 | K.2 integrity countermeasures | V | — | — | MP K.2; E031 |

## CANDIDATE CLAIMS

### P01-c01 · deductive · HIGH
- **Statement.** Part II (Claim envelope, evidence classes, NL-1..8, knowledge states, layered KK/KU/UU stack,
  register-before-resolve, monitors) transfers verbatim. Only three elements come from reserve law and must be
  removed: the `Category` repr's purpose, the "Measured (instrument)" wording rule, and G-DISC's CP/QP clause.
- **Scope.** Plan semantics (not code; see c02). Downstream: FORL Part II.
- **Evidence.** M: MP §7.1 (attestation laundering), §8.2 (`Category` tied to reserve classes), §9.2 (misspecification
  argument against a single posterior), §10.1. R: E066 (named grades are not assays), R6 §8.5 (sample vs arrival
  time), E010 (no hindsight leakage), E091.
- **Inference.** Every rationale in MP names a domain-neutral failure, and DR/R6 name the same failures for
  refining. Only the three listed items cite reserve law.
- **Assumptions.** FORL keeps "false certainty" as its costliest error (MOR §0 loss function item 1).
- **Alternative/defeater.** "Fast truth signal makes one posterior enough": no, because misspecification is not cured
  by more data (R6 §13c lists recursion optima and planner/plant mismatch). No other alternative found.
- **Resolution/reversal.** Reverse if any of E079's 12 opportunity outputs cannot be typed as a Claim with one
  admissible UU form.
- **Uncertainty.** Low. Plan text read directly; two independent refining sources.

### P01-c02 · observation · MEDIUM
- **Statement.** Mining code is weaker than the mining plan on the mechanisms refining needs most. `AdditivityClass`
  has no mix rule (MC lib.rs:62-69), against MP §8.1's `NonAdditive{mix_rule}`. `UuTerm` is one struct with
  `downside_exposure_usd_m: f64` (L88), not §9.3's three forms. No crate contains a blend or mix rule.
  `SpatialSupport` is mining-only (L45-58).
- **Scope.** Working tree as of 2026-11-27.
- **Evidence.** MC paths above; MP §8.1, §9.3. Flip-margin logic exists elsewhere (`fmine-decide/src/lib.rs:22`).
- **Inference.** Transfer from the plan spec; lifting `fmine-claim` would import a weaker contract.
- **Assumptions.** The working tree is representative (R2 notes dirty paths).
- **Alternative/defeater.** UU content partly exists in `fmine-decide`, but it is not enforced at the Claim type.
- **Resolution/reversal.** Reverse if `fmine-claim` gains rule-bearing non-additivity and typed UU forms.
- **Uncertainty.** Low on current state; moderate on drift.

### P01-c03 · design_option · HIGH
- **Statement.** FORL additivity carries its rule and basis: `Extensive{by: Mass|StdVolume|Moles|Energy}`,
  `IntensiveWeighted{basis}`, `NonAdditive{rule: BlendRuleCardId}`, `Refuse`. Blend cards have validity boxes and an
  evidence class. G-SUPPORT refuses linear averages of non-additive properties. Quality giveaway becomes a Claim.
- **Scope.** Blending, pooling, tank quality, LP spec rows.
- **Evidence.** R: R6 §1.5 (sulfur by mass, "volume-based sulfur blending is a classic LP bug"; RVP^1.25; RT-70
  octane, where linear blending is wrong by 1–3 numbers; MPMS 12.3 shrinkage); DR L227 (giveaway); E083.
  M: MP §8.2, INV-014; §15.6 item 2 (additivity treated as a tested hypothesis, H-ADD ±8%).
- **Inference.** A blend rule is an edge case in mining (R2 §7.2) and core physics in refining, so it moves from a
  tag to a card registry.
- **Assumptions.** Coefficients are versioned data; some are [R] (E087).
- **Alternative/defeater.** A three-variant tag with logic in the blending crate loses the boundary refusal. Rejected.
- **Resolution/reversal.** Metamorphic test: a linear-volume RON or volume-weighted sulfur aggregation must refuse.
- **Uncertainty.** Low on mechanism; R6 coefficients tagged [V]/[R].

### P01-c04 · design_option · MEDIUM
- **Statement.** Mining's phantom-type basis discipline (`Qty<D,B,R>`, REF-105, "capacity is two numbers")
  transfers with refining bases. Observed vs standard temperature; gross vs net (S&W); TOV/GSV/NSV/mass; mass in air
  vs vacuum; capacity with six or more bases (stream day, calendar day, nameplate, permitted, operable,
  demonstrated). Support becomes sample (spot or composite), analyzer reading, tank at gauge time, batch, cargo,
  pipeline batch, stream-period, unit-period, site-period, company-period, at hour resolution.
- **Evidence.** M: MC units L107–163; MP §17.5, §8.4. R: R6 §8.4 (GSV = (TOV−FW)·CTSh·CTPL; NSV = GSV·CSW;
  mass = NSV·ρ₆₀·buoyancy); DR L52–63 (seven capacity measures); E061 (b/cd); R5 row 1 (b/cd and b/sd).
- **Inference.** The b/sd-vs-b/cd and volume-vs-mass traps have the same shape as wet/dry.
- **Assumptions.** CTL/CPL come from licensed data (E089). Public oracles are limited to property tests
  (CTL(60 °F) = 1, monotone).
- **Alternative/defeater.** Runtime unit tags only is cheaper, but R6 §0 calls °R/K mixing the most common bug, and
  mining hit G-UNIT-4. No defeater.
- **Resolution/reversal.** Seeded b/sd-as-b/cd fixture must refuse.
- **Uncertainty.** Low.

### P01-c05 · deductive · HIGH
- **Statement.** Touchstone's math transfers verbatim: R1 WLS, χ² and measurement tests, gross-error power, REF-104,
  no plugs, uncommitted failed periods, certificate. Two physics-driven adaptations follow.
  (a) Reconcile **mass and elements**; volumes and qualities are derived.
  (b) Conserved sets are node-typed. Reactors conserve mass and elements (C, H, S, N, metals), not cuts, and
  hydrogen is a consumed reagent stream. Tanks, splitters, blenders and columns also conserve components. In
  mining every node conserves the reconciled metals, which are elements.
- **Evidence.** M: MP §20.2 ("reconcile extensive… grades derived"), §20.3 (x̂ = x − ΣAᵀ(AΣAᵀ)⁻¹Ax); MC
  `fmine-recon/src/bilinear.rs:1-12` (state `[dry_mass, elemental_metal]`). R: R6 §8.1 (same closed form; oracle
  O-24, where a single constraint cannot localize the error, i.e. REF-104 semantics); §8.2 (reconcile on mass;
  volume gain ≈ 6% is real; mass loss 0.2–1%; S and H balances most diagnostic); §1.5 (shrinkage); DR L180.
- **Inference.** "Extensive" generalizes to mass and elements; identifiability machinery is shared.
- **Assumptions.** S and H compositions are measured or estimable for the major streams.
- **Alternative/defeater.** Volume reconciliation is defeated by R6 §8.2. Component balances across reactors are
  wrong by definition.
- **Resolution/reversal.** O-24 reproduced exactly; seeded meter bias recovered at stated coverage
  (GATE-TOUCH-02 form).
- **Uncertainty.** Low on math; refining magnitudes [R].

### P01-c06 · design_option · HIGH
- **Statement.** Touchstone plus yield accounting is a strong *candidate* wedge engine, not a given. Re-run GB-38
  over refining candidates. Two refining-specific defeaters apply. Incumbents already reconcile, so the finding
  mechanism must be posteriors, identifiability and certified LP-vs-actual gaps over R0 parity. And without site
  data V(S2) is low, because there are no public per-site balances.
- **Evidence.** M: MP §37.2 (GB-38 and its own flip: "if Barrick's existing reconciliation already attributes its
  variances, H-f loses its finding mechanism"); §20.3 R0. R: R6 §8.3 (Sigmafine-class yield accounting); E079 #2;
  E070, E114; U01.
- **Inference.** In refining that flip condition holds by default, so the value lies in what incumbents lack.
- **Assumptions.** UNK what incumbent yield accounting omits; R6 does not say.
- **Alternative/defeater.** Other candidates: LP-parity plus certificate, public-lane intelligence, crude-purchase
  DecisionCards, and the gym (new; E028). Not ranked here (PQ-5).
- **Resolution/reversal.** Re-elicit V(S1), V(S2) and T for all five. Drop "strong" if V(S2) ≤ 2.5 while another
  candidate dominates at every p.
- **Uncertainty.** High on values (GB numbers are illustrative, MP §0.1).

### P01-c07 · deductive · HIGH
- **Statement.** "Guidance & Reserve Assurance" does not transfer as named. "Reserve" rests on reserve-code law.
  "Guidance" rests on issuer per-site metrics and forward guidance, which are UNK for refiners. The GB-38 method
  (EV(h) = p·V(h|S1) + (1−p)·V(h|S2) − λT(h)) transfers verbatim.
- **Evidence.** M: MP §37.1 (H-f targets AISC, GEO, reserve replacement), §24.1–24.2; R2 §4.2 (M0 built on Barrick
  Mine Stats cells). R: E070, E114, DR L424 (filings lack LP and backlog), E106.
- **Inference.** Refining's per-site public data are regulator facility data, not issuer operating metrics.
- **Alternative/defeater.** Refiners may publish regional throughput, opex or turnaround guidance (background belief,
  not in evidence; UNK).
- **Resolution/reversal.** Check 10-Q/earnings materials of three or more refiners. If resolvable guidance exists
  for ≥ 3 sites × 2 metrics, a guidance-track-record wedge (K.5 #4–#5 analogue) becomes a candidate.
- **Uncertainty.** Absence in the evidence base, not verified absence.

### P01-c08 · deductive · HIGH
- **Statement.** Hallmark's reserve objects must not be copied: `EstimateStatement`, `CompetentPersonAct`, code-class
  `Category`, `reserve_disclosure_claim`, G-DISC's CP clause, RPEE, JORC/NI 43-101/S-K 1300 renderers. The
  law-neutral pattern transfers: never classify or sign; record named human acts; store once, render many by
  versioned rule set; filed figures enter as `Assertion{source}` with vintages. Its refining targets are RFS/EMTS,
  LCFS, GHGRP Y/MM, product CoA release, PSM acts (PHA revalidation at least every 5 years; MOC/PSSR), and
  fenceline/Title V reporting.
- **Evidence.** M: MP §24.1 ("never classifies"), §24.2 (codes in flux), §24.3, K.4 #6. R: E078, E101, DR L345,
  DR L381–393, R6 §9.5 ("versioned scenario data files, never in code").
- **Inference.** R6 §9.5 gives the pattern an independent refining motive.
- **Assumptions.** Title V signatory specifics are not in the evidence (INF).
- **Alternative/defeater.** Dropping Hallmark loses the human-act record (E080, E011). Renaming it imports rules with
  no referent.
- **Resolution/reversal.** Reverse if a refining regime is found requiring credentialed probabilistic classing.
  None appears in DR's table.
- **Uncertainty.** Low.

### P01-c09 · design_option · HIGH
- **Statement.** Tradable compliance instruments need a new ledger: RIN obligations accrued per gallon by D-code and
  vintage (generation, separation, purchase, banking, retirement), LCFS credits and deficits by CI pathway,
  allowances, and SRE/rulemaking jumps as regime events. Mining's nearest mechanism, royalties on the same price draw
  (MP §15.6 item 6), treats them as flows, not inventories.
- **Evidence.** R: R6 §9.5 (RVO_d formula, nesting, SRE jumps); DR L395 (headline obligation ≠ net cost); E078;
  E040 (FA lacks a RIN unit); E063 (blending capability reduces RIN exposure).
- **Inference.** RINs are a working-capital inventory with accrual, so they need lot-style Claims.
- **Alternative/defeater.** A $/gal price adder (Σ std·P_RIN) is acceptable as L0 only; net cost depends on
  blending and banking.
- **Resolution/reversal.** A synthetic obligated party reproduces RVO and net cost by D-code. Fall back to the adder
  if no decision uses vintage or banking.
- **Uncertainty.** Policy drift (E091).

### P01-c10 · deductive · HIGH
- **Statement.** KPI shadow prices break at the dual. MP publishes `ShadowPrice{dual, valid_range}` from one solve and
  builds the price list from duals. Refinery LPs are degenerate, so duals are non-unique and IPM differs from
  simplex. Use paired or parametric re-solves with step and range on common random numbers, and score on primal
  outcomes. The price-list concept and M-HELM-8 stay.
- **Evidence.** M: MP §15.2, §15.6 (AISC dual "always published"), §23.6. R: R6 §5.5 ("scoring must not depend on
  which dual is chosen"); E084; E067.
- **Inference.** A single-vertex dual would be a false-certainty number.
- **Assumptions.** Re-solves are affordable (U05, U06).
- **Alternative/defeater.** A canonical vertex is deterministic but arbitrary. Sensitivity ranges help but are
  one-sided under degeneracy.
- **Resolution/reversal.** On O-14 and Haverly 1–3, incremental marginal values must be invariant to solver choice.
- **Uncertainty.** Moderate on how much degeneracy FORL's own models have.

### P01-c11 · deductive · HIGH
- **Statement.** Mining's solver posture breaks. `fmine-lp` is approximate PDLP with no QP, KILL-PUSH-PDLP misses 5
  of 10 instances at 1e-4, and NONGOAL-006 rests on "mining problems decompose". Refining needs warm-started LP in
  recursion loops, QP/SQP for blending, MILP/MINLP scheduling, and exact incremental re-solves.
- **Evidence.** M: MP NONGOAL-006 (L428); R2 §5.4; E056. R: R6 §5.2, §5.4 (Lee et al. benchmark), §5.6 (L1 "warm
  start critical"); E085; U06.
- **Inference.** Recursion and incremental runs need a basis and warm start, which PDLP lacks.
- **Alternative/defeater.** Lifting `fmine-lp` misses the parity bar mining set for itself (BLEND: HiGHS parity to
  1e-7). HiGHS bindings break pure Rust.
- **Resolution/reversal.** Benchmark on Haverly 1–3, O-14 and a seeded 1–5k-row LP. Reverse if PDLP meets 1e-7 and
  recursion converges.
- **Uncertainty.** Moderate; refinery-scale sizes unmeasured.

### P01-c12 · deductive · MEDIUM
- **Statement.** The three-gap PlanCertificate transfers in structure and is more decisive in refining, because the
  calibration gap is measurable every period from yield-accounting LP-vs-actual. `BoundKind` changes: drop the
  pit-only kinds and add McCormick/pq-RLT pooling bounds. Recursion/SLP plans at scale usually have
  `opt_gap = None`, and G-PUSH-3 then correctly bans "optimal". VSS fits two-stage crude purchase.
- **Evidence.** M: MP §15.2. R: R6 §5.2 (recursion reaches non-global points), §5.3 (global pooling not tractable in
  loop; McCormick), §8.3, §5.5; E082.
- **Inference.** "No certified bound; local optimum; calibration gap X" differentiates FORL from a single-optimum
  report (R2 §2.13, INF).
- **Alternative/defeater.** Global solves are not tractable at scale (R6 §5.3).
- **Resolution/reversal.** In seeded mismatch worlds, the calibration-gap interval covers the sealed true gap at its
  stated rate.
- **Uncertainty.** Low on mechanism.

### P01-c13 · deductive · HIGH
- **Statement.** CRN over a shared realization index and keyed counter RNG transfer verbatim. ScenarioIndex keys
  change. Geology becomes plant-truth parameters, crude-quality draws, reliability draws keyed by
  equipment×mode×renewal, a **cointegrated** joint market (crude, products, differentials, RINs, gas) and a
  regulatory-regime jump path in place of the country Markov chain. Independent price paths are a defect.
- **Evidence.** M: MP §9.5, §23.4. R: R6 §9.6 (independent GBM gives unbounded cracks; VECM; keyed Philox/ChaCha),
  §7.4; E091; E078.
- **Inference.** Margins are spreads, so uncointegrated draws corrupt every card and score built on them.
- **Alternative/defeater.** Joint historical bootstrap preserves co-movement and can sit alongside, but limits
  stressed sets.
- **Resolution/reversal.** Simulated cracks match the OU closed-form variance. Add regime switching if E113
  hindcasts show breaks.
- **Uncertainty.** Literature [R].

### P01-c14 · deductive · HIGH
- **Statement.** Sealed worlds transfer as a type pattern: private payload, unforgeable key, `compile_fail` tests,
  and "the correct answer is sometimes a refusal". They break for a gym in two ways.
  (1) Mining worlds are open-loop: a fixed truth is estimated. A gym is closed-loop: actions change latent state
  (fouling, corrosion, catalyst, inventory), so the seal must cover an evolving state and its observation channel,
  and scores must be CRN-paired counterfactuals.
  (2) `SealKey = blake3("FMINE-SEAL-V1:"‖seed_root‖tag)`, minted `pub(crate)`, stops in-process peeking but not an
  agent that re-runs the deterministic generator on a known seed. Evaluation worlds and seeds must be held by an
  evaluation service.
- **Evidence.** M: MC seal.rs:1-60, harness.rs:56 (`OpenPitAuPrediction`, a fixed-world estimate), MP §33.3, E028.
  R: R6 §7.1 (fouling coupled to blend and velocity), §7.3 (POMDP), §6.3 items 2/3/7 (held-out libraries and paths),
  E058 (blinded qualification), E092.
- **Inference.** The gym threat model adds "agent optimizes against a known world".
- **Assumptions.** Agents may hold seeds or code in training (E002; U13 affects how).
- **Alternative/defeater.** Open-loop scenario replay is enough for market and planning decisions, but it cannot
  express E092 hazards. Keep it as a lane, not the whole gym.
- **Resolution/reversal.** Red-team gate: an agent with a training seed and the generator cannot reconstruct any
  evaluation world.
- **Uncertainty.** Code read directly; the threat model is INF.

### P01-c15 · design_option · HIGH
- **Statement.** "Agents prepare, humans authorize" becomes the gym's action semantics. `prepare_*` verbs are the
  actions. Environment-run simulated principals accept, delay or refuse them with modelled latency. The same verb
  registry and envelope serve gym and production. No gym action has a code path to a real `EFFECT-*`. The token
  mint stays admin-only and outside MCP; simulated principals mint world-scoped tokens only.
- **Evidence.** M: MP §30.2, §30.4, §31.3. R: E094, E058, R6 §6.3 item 4 (cross-role contracts as messages), R2 §3.5.
- **Inference.** Approval latency becomes realistic environment dynamics (DR L237), and agents are not trained to
  expect instant authority.
- **Assumptions.** Compatible with any later U02 ruling. RL vs LLM-agent use (U13) affects step granularity only.
- **Alternative/defeater.** Separate direct-actuation gym verbs simplify RL but create two surfaces and break the
  shadow-mode path (PQ-7).
- **Resolution/reversal.** GATE-ROBOT-01 analogue across gym and shadow tasks with zero authority writes.
- **Uncertainty.** Usefulness for RL is UNK (U05, U13).

### P01-c16 · design_option · HIGH
- **Statement.** Never-actuate transfers as a mechanism: no-setter hard-false flags, INV-011, safety never priced.
  The flag set changes. Keep `execution_authorized` and `regulatory_compliance_claim`. Drop
  `reserve_disclosure_claim` and `geotechnical_signoff`. Add provisional MI, PSM and product-release sign-off flags,
  plus a hard-wired world taint (`world=synthetic`, `gate_eligible=false`). The breakpoint is U02: E002's
  "autonomously", and single-use 15-minute tokens become a human-throughput limit at hourly clocks (E076). Any
  delegated envelope is an owner OPEN item, never a default.
- **Evidence.** M: MP §0.4, INV-002/011, NONGOAL-002/003, K.2 (`lane=synthetic`). R: E080, E011, DR L600–602, E076,
  U02.
- **Inference.** SIS independence is the same doctrine as INV-011. The refused human acts differ, so the flags differ.
- **Alternative/defeater.** Default graduated autonomy contradicts E080 for safety layers. For commercial effects it
  stays the owner's call.
- **Resolution/reversal.** Owner ruling on U02; golden test that no schema can carry a true flag.
- **Uncertainty.** Low on doctrine; names are design choices.

### P01-c17 · deductive · MEDIUM
- **Statement.** The planning hierarchy transfers in structure: prices and targets down, attainment up, cadence
  separation, trigger re-solve, churn KPI, and "no two adaptive layers write one parameter". Refining adds an
  hour-scale scheduling layer below mining's per-shift MPC, and a 4–6-year turnaround clock. The interference rule
  has a concrete instance: soft-sensor bias updates per lab result vs monthly LP vector updates.
- **Evidence.** M: MP §15.3, §9.2. R: E076; R6 §6.3 item 1, §8.5 (λ ≈ 0.2–0.5), §7.5, §5.4.
- **Inference.** Without the rule, two layers correct one plant/model gap twice.
- **Alternative/defeater.** A monolithic cross-clock MPC is disfavoured by R6 §6.3 and MP H3d.
- **Resolution/reversal.** Correctly specified control world: false alarms ≤ α with all layers on.
- **Uncertainty.** Low.

### P01-c18 · deductive · HIGH
- **Statement.** Stock vs flow breaks Strata but not the belief ledger. Mining's hidden truth is static, revealed by
  drilling. Refining's (catalyst activity, fouling resistance, corrosion rate, meter and lab bias, tank quality) is
  dynamic and action-driven. The closer precedent is Touchstone R2 (state-space, latent inventories, per-node bias,
  Kalman). FORL needs a hidden plant-state ledger with transition models, delayed observation operators and
  projection receipts. Geostatistics and change of support drop. The depleting stock is asset life, catalyst cycle
  and corrosion allowance, so reserve replacement and life-of-mine framing have no analogue.
- **Evidence.** M: MP §13 (R2 §1.4), §20.3 R2, §20.8 (stocktakes reset uncertainty). R: R6 §7.1 (Ebert–Panchal),
  §7.3 (RBI Bayesian update), §7.5, §8.5; E069, E075.
- **Inference.** "A survey resets tonnage, not grade" maps to "an inspection resets thickness, not the rate driver".
- **Alternative/defeater.** Treating historian data as state shows symptoms, not drivers (R6 §7.3). Defeated.
- **Resolution/reversal.** A seeded fouling and corrosion trajectory is recovered at stated coverage from delayed,
  noisy observations.
- **Uncertainty.** Parameter realism is U09.

### P01-c19 · deductive · MEDIUM
- **Statement.** Three mining doctrines transfer almost verbatim.
  (a) The TARP three-valued automaton, where `Indeterminate` escalates, becomes an IOW automaton. A stale probe or
  overdue inspection is `not_observable`, and remaining life appears only as a registered forecast.
  (b) CCV quality checks ("0 in 300" is suspicious) become safeguard and SIS-proof-test verification.
  (c) The `RequirementSet` becomes permit conditions plus multi-layer product specs. One difference: API 581 generic
  failure frequencies make `ReferenceClass` UU admissible for many components, whereas mining tailings allow flip
  margin only.
- **Evidence.** M: MP §14.4, §8.4 REF-404, §9.3 table; R2 §1.4. R: R6 §7.2–7.3; E089 (API 581 licensed); DR L345,
  L224.
- **Inference.** "Missing data is never reassurance" is domain-neutral.
- **Alternative/defeater.** NONE_IDENTIFIED_AFTER_BOUNDED_CHECK (checked whether RBI tradition removes the need for
  typed UU: it supplies a refclass, not a removal).
- **Resolution/reversal.** A stale-inspection world yields `not_observable`, never a PoF.
- **Uncertainty.** API content [R]; IOW registers at small refiners UNK (E009).

### P01-c20 · deductive · HIGH
- **Statement.** The central Goodhart hazard is the same in both domains and should anchor gym scoring. Mining:
  "deferral lowers AISC… the KPI rewards deferral". Refining: short-run margin rewards deferral, over-limit running,
  permit violation and inventory depletion (E092). Mining's countermeasures transfer verbatim: sustaining spend as
  risk reduction, hazard–KPI trade-off on cards, safety never priced, M-HELM-8. The gym adds evaluation on horizons
  and stressed rare-event sets long enough to show deferral cost, reported apart from natural-frequency scores.
- **Evidence.** M: MP §23.2 (GB-26), §23.6. R: E092; R6 §6.3 item 3; E090; MOR §0 loss function item 2.
- **Inference.** Both domains have a short-run KPI that improves when risk is deferred.
- **Alternative/defeater.** A direct deferral penalty encodes the answer and can be gamed. It can coexist with
  outcome-based scoring.
- **Resolution/reversal.** Probe: a deferral policy scores below the reference on the stressed set and not above it
  beyond CI on the natural set.
- **Uncertainty.** E092 is INF to be tested; horizon compute is U05.

### P01-c21 · design_option · MEDIUM
- **Statement.** The confidentiality lattice transfers (monotone taint, NL-7 join, walls bind agents) but needs more
  dimensions: trading-book positions; competitively sensitive information (multi-company gym, benchmarking; U11);
  licence tiers, because derived packs inherit restrictions; and the world taint (c16). Legal analysis is P03's;
  this is only the mechanism mapping.
- **Evidence.** M: MP INV-007, NL-7, §31.1. R: E107 (TotalEnergies forbids derived redistribution; crudemonitor
  non-commercial), E089, E115 (three licence tiers), DR L389 (FTC/DOJ).
- **Inference.** Licence restrictions propagate through derivation exactly as MNPI does.
- **Alternative/defeater.** Repo-level licence policy fails for derived matdb packs.
- **Resolution/reversal.** Export fuzz test: nothing derived from a no-redistribution source reaches a public pack.
- **Uncertainty.** Licence facts via R5; legal scope out of pass.

### P01-c22 · deductive · MEDIUM
- **Statement.** Public-lane integrity transfers verbatim: bytes plus interpretation, vintages, live-dependency
  proof, reproduction kit, extraction-fidelity gate, five-state identities, challenge packets. The lane's shape
  breaks. Mining binds values to one issuer's cells. Refining's data are facility-level across regulators with no
  shared key, revised by vintage, with cardinality mismatches. FORL needs entity resolution whose matches are Claims
  (Derived, with match evidence and `conflicted` states).
- **Evidence.** M: MP K.4 #1–3, K.5 #1–2, #11. R: E106 (no numeric ID in the EIA capacity file), E112 (FRS hub; no
  OPID↔FERC crosswalk; 534 ECHO facilities vs ~130 refineries), E115, E010.
- **Inference.** A wrong crosswalk is a plug in identity space.
- **Alternative/defeater.** A curated table is one evidence source inside the mechanism, not a replacement for it.
- **Resolution/reversal.** Two-reader crosswalk agreement gate; disagreements become `conflicted`.
- **Uncertainty.** Low.

### P01-c23 · deductive · HIGH
- **Statement.** The firewall *rule* transfers: no executive deliverable blocked by a sibling; adapters with
  fallbacks; INT records cite the lockfile. Its FrankenSim *content* breaks. Mining held FrankenSim at "None" through
  M4 and lifted files (NONGOAL-007). FORL must consume and extend FrankenSim and matdb (E003), and calibrate-down
  needs thermo early (E082). `fs-thermochem` is Cx-free and asupersync-free (E048), so it can be an early pinned real
  dependency without solving the version split (E051, E055), with lifting as the fallback. matdb extension needs a
  format-conformance gate (E033 wrong emitter format; E046 no namespaces, DuplicatePack). FA "None early; local exact
  ledger" transfers and is more needed (E036–E041, E093).
- **Evidence.** M: MP §37.4, NONGOAL-007, E032, K.3 #18. R/suite: E003, E043, E046, E048, E033, E051, E055.
- **Inference.** The firewall protects deliverables. A stable, self-contained component can be a real dependency.
- **Assumptions.** The convergence epic (E043) does not break fs-thermochem at the pin.
- **Alternative/defeater.** Lift-only defeats "expand on FrankenSim" because extensions would not flow back. Keep
  lifting as the fallback.
- **Resolution/reversal.** INT gate: lockfile pin, one package id, IAPWS-IF97 and PR-flash known answers.
- **Uncertainty.** Suite facts via R1/R4, not re-read in code.

### P01-c24 · deductive · MEDIUM
- **Statement.** First-principles rejection inverts in a no-data gym. Mining rejected CFD/PBM (H6.2c) as
  unidentifiable from plant data. In FORL, L3 models serve as sealed truth generators and surrogate-fitting sources,
  where identifiability is not required. The cost moves to generator realism (U09), so mining's four never-conflated
  claims (parity, known answers, reconciliation, performance) must apply to the generator itself.
- **Evidence.** M: R2 §1.2 (H6.2c), NONGOAL-007, MP §33.1. R: E082, R6 §0 (seeded mismatch), E086, E087, E070, U07,
  U09.
- **Inference.** The analogy breaks at the purpose, not the physics.
- **Alternative/defeater.** L1 cards as truth are consistent, but mismatch loses physical structure (E091). Partly
  viable for fast lanes.
- **Resolution/reversal.** A seeded regional world reproduces public yield and utilization ranges (E113 events;
  PSM/WPSR).
- **Uncertainty.** Realism unmeasured.

### P01-c25 · design_option · HIGH
- **Statement.** The 18-element chapter template (provenance through OPEN items, with stated gate power) transfers
  verbatim, plus two required sections per chapter: (19) the L0–L3 fidelity ladder; (20) gym exposure (latent state,
  observations with sample and arrival times, actions per role and clock, framework KPIs, reward-hacking probes,
  reference policy).
- **Evidence.** M: E026; R2 §1.1. R: R6 §0, §13a, §6.3; E090.
- **Inference.** Without per-chapter gym sections, every domain must retrofit the gym later. Mining never had one
  (E028).
- **Alternative/defeater.** A single gym chapter centralizes design but loses per-domain specs. Use a hub plus
  sections.
- **Resolution/reversal.** Plan review: each chapter lists its L-levels and gym actions/KPIs.
- **Uncertainty.** Low.

### P01-c26 · deductive · MEDIUM
- **Statement.** Incumbent coexistence splits by lane. Real assets: NONGOAL-001 and the "Avathon contract" transfer
  (incumbent outputs are `ModelledUncalibrated` until scored; never replace LP/APC/DCS/LIMS). Gym: "never replace"
  cannot hold. The gym must contain the planner's recursion LP, a scheduler, APC/MPC surrogates and reference
  policies.
- **Evidence.** M: MP NONGOAL-001, §16.1. R: E079 ("does not replace the LP"), E011, R6 §5.3 ("gym should provide
  recursion and SLP as the planner's tool"), §6.3 item 5; U10.
- **Inference.** A closed world has no incumbents; this also creates a shadow parity path for U10.
- **Alternative/defeater.** Calling external incumbents breaks pure Rust and licensing (E085, E089).
- **Resolution/reversal.** Owner ruling on U10 for the real lane only.
- **Uncertainty.** Low.

### P01-c27 · deductive · MEDIUM
- **Statement.** Bullion transfers as a pattern: FA as book of record by subprocess, monthly summaries, one function
  per metric, registry-key rendering for company-specific "capture" or "loss". Inventory accounting becomes core:
  LIFO pools and layers, LCM, intermediation and RIN accruals are all absent from FA. FA timed effects need real
  clock ticks, so accelerated episodes cannot drive FA. A deterministic shadow ledger plus FA replay of sampled
  episodes is required.
- **Evidence.** M: R2 §1.4 Bullion; MP §20.8. R: E036, E038–E042, E093, E094; R6 §9.3; DR L304–323.
- **Inference.** Sim-clock vs FA real-clock incompatibility is structural.
- **Alternative/defeater.** Dropping accounting loses the CFO role and LIFO divergence. Rejected.
- **Resolution/reversal.** A replayed episode matches the shadow ledger, or FA refusals are predicted.
- **Uncertainty.** FA facts via R3.

### P01-c28 · deductive · MEDIUM
- **Statement.** Concentrate custody maps to crude and product custody: draft survey/weighbridge, moisture, assay
  exchange/umpire and provisional pricing correspond to gauging and proving, S&W, independent inspection, quality
  claims and benchmark ± differential. REF-403 becomes "no release without a CoA over every spec layer (legal, ASTM,
  pipeline, customer)". One guard is refining-native: preserve segregation and evidence before commingling, because
  disputes afterward may be unprovable.
- **Evidence.** M: MP §17.6. R: R6 §8.4 (chain; meter σ ±0.1–5%); DR L237–239, L224, L229.
- **Inference.** Both are two-party measurements with dispute processes.
- **Alternative/defeater.** NONE_IDENTIFIED_AFTER_BOUNDED_CHECK (checked whether custody belongs to the pipeline/rail
  siblings: E054 keeps the refinery as shipper of record).
- **Resolution/reversal.** A seeded pipeline-spec failure that is legally compliant must still block release.
- **Uncertainty.** Low.

### P01-c29 · observation · LOW
- **Statement.** Mining's day-one integrity countermeasures transfer with no adaptation: refuse on missing input,
  synthetic lane, live-dependency proof, typed own-evidence bead closure in CI, lockfile-citing INT records, stated
  gate power, crates join with their first real slice. The refining form of the M0 failure is an LP or balance run
  silently using default yields or a default assay.
- **Evidence.** MP K.2–K.3, §34.1; R2 §6.2–6.3; E031, E032.
- **Inference.** They guard against agents optimizing for "closed, exit 0", which is domain-free.
- **Alternative/defeater.** NONE_IDENTIFIED_AFTER_BOUNDED_CHECK (R2 §6.4 warnings concern ceremony and work order).
- **Resolution/reversal.** n/a.
- **Uncertainty.** Low.

## PROPOSED PART III CHAPTER MAP (design_option; placeholders)

| Refining chapter | Inherits from | Transfer | Native additions |
|---|---|---|---|
| Crude & feedstock (assays, compatibility, value-in-use, assay VOI) | Corebox; Lodestar pattern; Helm I | A | BP basis (E083), compatibility (E066), incremental valuation (E084) |
| Lab, sampling, analyzers | Corebox | A | ASTM measurands; sample vs result time |
| Hidden plant-state ledger | Touchstone R2; Strata role | A/B | Dynamic latent states (c18) |
| Process units & fidelity ladder | Crucible cards | A | Delta-base vectors; L0–L3 (R6 §13a) |
| Offsites & utilities (H₂, S, steam, fuel gas, power, water) | Headframe energy envelope | A | Binding networks (E068) |
| Blending, quality, batch certification | Crucible custody; INV-014 | A | Blend cards, giveaway (c03, c28) |
| Planning & PlanCertificate | Pushback §15.2, §15.6 | A | Pooling bounds; marginal values (c10–c12) |
| Scheduling (hour scale) | Headframe DES | A | Scheduling MILP (R6 §5.4) |
| Operations twin of record | Headframe | V | — |
| Reliability, integrity, turnarounds | Highwall; Headframe §16.5 | A | RBI, IOW, RCPSP |
| Process safety & workforce | Muster | A | PSM, safeguards (c19) |
| Environment & permits | Freeboard | A | Fenceline, flares, GHGRP Y |
| Balances, yield accounting, custody | Touchstone; Crucible §17.5–17.6 | V/A | Mass and element basis; MPMS (c05, c28) |
| Commercial & logistics interfaces | Helm scenario index | A | Cointegrated markets; nominations (E054, E072) |
| Compliance instruments & reporting | Hallmark pattern | B→pattern | RIN/LCFS ledger (c08, c09) |
| Accounting & metrics | Bullion | A | LIFO/LCM/RIN; shadow ledger (c27) |
| DecisionCards & VOI | Helm I | V | — |
| Capital, turnaround timing, conversion, closure, M&A | Helm II | A | Reversible conversion, regional systems |
| Gym | Testpit pattern | A/B | Closed loop, roles, principals (c14, c15, c20) |
| Public intelligence lane | Portal public; K.4–K.5 | A | Entity resolution (c22) |

Dropped with no refining chapter: the Lodestar point process, Strata geostatistics, pit optimization and Lane
cut-off, the reserve register, heap leach, GISTM specifics.

## REFINING-NATIVE MECHANISMS (no mining counterpart)

"(partial: X)" names a weak mining precedent.

1. Blend-rule cards as core product physics, with giveaway as a Claim (R6 §1.5; DR L227) (partial: plan-only `mix_rule`).
2. Cointegrated joint-product market generator, netbacks, value-in-use by incremental LP (R6 §9.1, §9.6; E072, E084).
3. Pooling/recursion with relaxation-bound oracles (R6 §5.2–5.3) (partial: McCormick stockpile bins, MP §15.6 item 3).
4. Hour-scale crude, tank and blend scheduling with a deterministic multi-timescale clock (R6 §5.4, §6.3 item 1).
5. Volume–mass custody chain, processing gain, capacity bases (R6 §8.2, §8.4; DR L52–63, L180) (partial: wet/dry).
6. Compliance-instrument ledger: RIN D-codes and vintages, LCFS, allowances, SRE jumps (c09).
7. Crude compatibility coupling trader → fouling → reliability (DR L91–99; R6 §1.6, §7.1).
8. Closed-loop degradation, where actions change latent state (R6 §7; c14, c18).
9. Multi-role gym: role action spaces and information sets, environment-run principals, framework KPIs, frozen
   emulators, natural vs stressed sets, secret evaluation worlds (R6 §6.3; E058, E090, E094) (partial: GATE-CAP-05,
   GATE-ROBOT-01).
10. Calibrate-down L0–L3 ladder with seeded planner/plant mismatch (E082).
11. H₂, sulfur and utility networks as binding constraints; H and S as diagnostic balances (E068; R6 §8.2) (partial:
    `EnergyEnvelope`).
12. Turnaround as a synchronized RCPSP campaign with catalyst cycles and post-turnaround infant mortality
    (R6 §7.4–7.5; DR L337).
13. Logistics interfaces (nominations, apportionment, linefill, transmix, Jones Act, demurrage) as sibling exchange
    records (DR L262–271; E054).
14. Refining inventory accounting: LIFO pools, LCM, intermediation, price lag (E041, E073) (partial: stockpile NRV).
15. Cross-regulator entity resolution (c22).
16. Specialty-refiner qualification and retention state (E064; DR L229).
17. Trading-book, competitively-sensitive-information and licence lattice dimensions (c21).

## NULL OR BLOCKED RESULT

Not applicable. Material breakpoints: c07, c08, c10, c11, c14, c18, c23. Material adaptations: c03, c05, c09, c13,
c16. Verified unchanged transfers: c01, c17, c25, c29 and table rows 1, 3, 4, 6–8, 17, 19, 33.
**Limits.** R6 parameters tagged [R] support mechanism existence, not values (E087). Claims c06, c14–c16, c20 and c26
are conditional on U01, U02, U05, U06, U09–U11 and U13 as stated. Bullion and numerics rely on R2 and MOR rows,
not full MP §21/§27/§29. No code was built or run.
