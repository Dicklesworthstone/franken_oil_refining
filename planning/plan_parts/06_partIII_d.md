## 24. Shadow Refinery: sealed worlds, truth, observation, the planner model, archetypes, what-if

**Shadow Refinery** is the codename for the crates that build and run a hidden plant: `forl-clock`, `forl-truth`,
`forl-observe`, `forl-events`, `forl-plannermodel`, `forl-archetype`, `forl-world`, `forl-whatif` and
`forl-workforce` (spine §5; ADR-023). In a Shadow Refinery world the agent never sees the plant directly. It sees
instruments, a lab, a ledger and a planner model, as a planner does in a real refinery. This section defines the seal,
the truth, the observation path, the planner model and the gaps between planner and plant that make skill measurable.

### 24.0 Verdict

| Item | Ruling | Phase | Sources |
|---|---|---|---|
| Sealed world `PlantWorld` with `SealedTruth<TruthParams>` | **DESIGN** The seal covers parameters, slow states, events and tanks. Agents reach the world only through `ActorPort` | M1 | ADR-010; DR-X5-11; C044 (PART) |
| Truth fidelity | **DESIGN** L1 `Estimated` truth for the core units plus offsites and utilities; disclosed L0 for the eight secondary families of §16.2.8 (meta's seven plus polymerization), with no model-form credit (`parameter_gap_only` for certified parameter offsets); L2 for finalists; L3 offline | M1 | INT-cc2-8; DR-29; DR-X4-1; DR-X4-15; FE-28; C054 (VER) |
| Observation path | **DESIGN** Meters, analyzers, lab, gauges, assays, market, ledger, public data and handoffs, each with noise, delay and a `QuadTemporalStamp` | M1 | B2 §6.4; RR6 §8.4–8.5 |
| Planner model | **DESIGN** Fitted only from an actor-safe planner document and observations, at θ_nom or stale, never at θ\* | M1 | INV-SP-12; FE-02 |
| Three seeded gap sources | **HYPOTHESIS** Parameter, model-form and staleness gaps are learnable when certified (BET-04, BET-05) | M1–M2 | B1 §6; DR-X4-15 |
| `IdentCert` | **DESIGN** One joint certificate per world (Fisher-information rank plus pairwise correlation), scoped as local sensitivity on a declared neighbourhood and design, plus an observational-equivalence report and decision contrasts for any claim that needs global recovery (§24.7; EDR PH-09). Gaps without one are `by_design_unidentifiable`. Executed histories get an evaluator-only action-conditioned detection certificate (EDR PH-10) | M1 | DR-X4-15; FE-40 |
| Compiled archetypes | **DESIGN** Three fuels archetypes, only those IMP-1 admits. Gym v0 runs on named synthetic worlds first | M1 | DR-12; DR-I-R2; DR-03 |
| `WhatIfWorld` | **DESIGN** Built from Actor channels only. Needs `compile_fail` tests plus twin-history tests | M2 | FE-02; FE-03; DR-X5-11 |

### 24.1 What a refiner would recognise

- **FACT (RR6 §4.1).** A planning LP's predicted monthly yields miss actual yields by about ±1–2 wt% after tuning and
  by 5–10 wt% untuned. Planners keep the LP current by updating delta-base vectors after test runs and turnarounds.
- **FACT (RR6 §8.4).** Meter uncertainty is about ±0.1–0.25% for Coriolis meters, ±1–2% for orifice meters and
  ±2–5% for plant-internal meters. Automatic tank gauges read to about ±1–3 mm.
- **FACT (RR6 §8.5).** On-line analyzers have 5–20 min of dead time plus their cycle time. The lab takes 1–3 samples
  per shift and returns results 1–8 h later. Analyzers are bias-corrected against the lab at the sample time:
  b_k = b_{k−1} + λ(y_lab(t_s) − ŷ(t_s)), with λ ≈ 0.2–0.5.
- **DESIGN.** The Shadow Refinery reproduces this deliberately. A hidden plant (truth) sits behind instruments and a lab.
  The agent's planner model is built the way an incumbent LP is built, from a vendor-style yield study plus plant
  observations, so it is wrong in structured ways that a skilled agent can find. The name is from RR4 §6.6 (B4 §3.8).

### 24.2 The sealed world

```rust
// forl-world (E, M1): implements WorldRunner (trusted) and ActorPort (actor), both from forl-gym-contract (ADR-010)
pub struct PlantWorld {
    pub graph: FlowsheetRef,              // forl-flowsheet: one typed graph incl. H2, SRU, steam, fuel gas, docks (§13)
    pub clock: ClockRegistry,             // forl-clock (§25.2)
    pub tanks: TankSet,                   // forl-tankage (§20); copy-on-write snapshots for forks
    pub ledger: MovementLedger,           // C0 movement ledger (§14, §27.2)
    pub slow: SlowStateSet,               // catalyst activity, R_f, wall loss (§21)
    pub events: EventQueue,               // forl-clock queue (§60.3; 944) of forl-events' physical events (§25.6)
    pub truth: SealedTruth<TruthParams>,  // forl-truth; never leaves the trusted process
    pub draw: WorldDraw,                  // one sample of the WorldIndex key schema (§25.7)
}
// forl-truth (E, M1). Reverse deps: forl-observe, forl-world, forl-arena and T crates only (INV-OWN-03).
pub struct SealedTruth<T> { payload: T, commitment: Digest32 } // private fields; no Debug, Serialize or getter
pub struct TruthParams {
    pub theta_star: BTreeMap<ParamKey, f64>,           // θ_nom + seeded offset inside the card's uncertainty band
    pub model_form: BTreeMap<UnitId, ModelFormId>,     // e.g. RT-70 vs Morris octane; Volk vs G&H coker; GS vs PR
    pub lot_deviation: BTreeMap<OriginId, AssayDelta>, // delivered batch vs named-grade assay (E066)
    pub instrument: BTreeMap<TagId, BiasProcess>,      // meter and analyzer bias processes
    pub identifiability: Vec<IdentCert>,               // §24.7; one joint certificate per world (DR-X4-15)
}
```

- **DESIGN (DR-X5-11).** The seal covers more than `TruthParams`. Slow states, the event schedule and tank contents
  live inside `PlantWorld`, which only the trusted `WorldRunner` touches. The agent sees them only through observations.
- **DESIGN (INV-SP-04; G-SP-05).** Truth is unreadable. `compile_fail` doctests cover every access path from
  `forl-whatif`, `forl-surface` and `forl-plannermodel`, using mining's `SealKey` pattern (E0616/E0451; RR2 §3.2).
  A runtime read is refused with FORL-REF-314 `sealed_truth_access` (exit 7). If a leak is found, every leaderboard
  result from the affected worlds is void (G-SP-05).
- **FACT (C044, PART).** Mining's seal is a type pattern that transfers, but it leaks in two places. Both
  `ScoringHarness::new(seed_root, tag)` and `SealedTruth::seed_root()` are public, and
  `SealKey::mint = blake3("FMINE-SEAL-V1:" ‖ seed_root ‖ tag)` (`seal.rs:55-63`). Anyone holding the seed root can mint
  the key. Mining worlds are also open-loop, whereas a gym is closed-loop.
- **DESIGN.** FORL makes five changes:
  1. Confirmation worlds run out of process, behind an RPC `ActorPort`.
  2. Key derivation includes a secret held by `forl-arena` on the server, so a seed root alone mints nothing.
  3. There is no `seed_root` getter and no `Debug` on sealed types.
  4. Dev and discovery lanes record the seed; confirmation records only a commitment (DR-I-K3).
  5. `WorldRunner::snapshot` includes the RNG cursors and is evaluator-only (DR-I-K4).
- **DESIGN (FE-02; minted G-SR-TWIN).** A `compile_fail` test is necessary but not sufficient. The twin-history test
  builds two worlds that agree on every Actor channel up to time t but differ in hidden state: θ\*, a pending failure,
  or an undelivered lab result. Their `ActorPort` transcripts up to t must be byte-identical. G-GYM-06 adds the converse:
  perturbing undelivered lab results, future prices or hidden condition must change no agent move.

### 24.3 Truth tiers

| Tier | Scope | Rule | Sources |
|---|---|---|---|
| L1 `Estimated` truth | CDU/VDU, FCC, hydrotreaters (lumped sulfur), reformer, coker, SMR/PSA, sulfur chain; offsites and utilities: amine, SWS, SRU/TGTU, fuel gas, H₂, steam, flare, cooling water, wastewater | **DESIGN** Card parameters are claims with bands; θ\* is drawn inside those bands | FE-28; DR-X4-14; §16–§19 |
| L0 disclosed truth | eight secondary families (named in §16.2.8 and §17; polymerization is in no M1 archetype) | **DESIGN** Truth has the agent's own form; θ* offsets parameters only. No model-form credit; parameter gaps pass T-SP-GAP and `IdentCert` like any unit and are labelled `parameter_gap_only` | DR-X4-1; DR-X4-15 |
| L2 truth | finalists; reformer L2 uses Smith P/N/A kinetics | **DESIGN** Used for final scoring | FE-28; ORC-23 |
| L3 | offline differential oracle and truth generator | **FACT (C054 VER)** L3 calls take 10 ms to seconds, so L3 stays out of the loop | DR-29; INT-cc2-8 |

- **DESIGN (DR-I-R1).** Each season pins its rung map in `EmulatorPin`. A season never changes rung partway through.
- **`LeverRungMap` (DESIGN; new; agent-visible).** Each sealed world publishes, per `LeverId` (Part V `active_levers`):
  `{ units: Vec<UnitId>, truth_rung: Rung, gaps: { parameter | model_form | none }, ident: IdentVerdict,
  credit: full | parameter_gap_only | decision_only }`. It is served on an Actor channel and in `forl orient sitrep`.
  **G-SP-LEVER (new):** every active lever has a row. A lever whose curvature-bearing unit is at disclosed L0 must be
  declared `decision_only`, or the battery's freeze is refused; a mode or conversion lever on the HCU therefore forces
  its L1 promotion.

### 24.4 Observation and lab delay

| Channel | Reports | Noise and delay | Stamp | Sources |
|---|---|---|---|---|
| DCS tag | flows, T, P, levels | **DESIGN** Meter class σ (Coriolis 0.1–0.25%, orifice 1–2%, internal 2–5%) plus the tag's `BiasProcess`. One reading per Ops tick | collected = available | RR6 §8.4 |
| On-line analyzer | RON, S, D86 points | **DESIGN** Dead time 5–20 min plus cycle; drifting bias; bias-updated against the lab | available = collected + dead time | RR6 §8.5 |
| Lab result | certified properties | **DESIGN** 1–3 samples per shift, results 1–8 h later; noise from ASTM repeatability r and reproducibility R | collected = sample time; available = release | RR6 §8.5 |
| Tank gauge | level → volume → mass | **DESIGN** ATG ±1–3 mm, once per shift; volume chain per §27.6 | per shift | B2 §6.4 |
| Crude assay | named-grade record | **DESIGN** The delivered batch differs by `lot_deviation`. A cargo assay is an `InfoPurchase` with delay and cost | vintage | E066; §15 |
| Market | prices, curves | **DESIGN** Advances on the Day clock (DR-I-T2) | vintage | §28 |
| Ledger view | closes, positions | **DESIGN** Close lag | per close | §31 |
| Public data view | EIA/EPA/CER series | **DESIGN** Release lags per source; the vintage is required (FE-05) | vintage | §49 |
| Handoff inbox | typed handoffs | **DESIGN** Delivered at the sender's clock | per message | §35 |

- **[U]** ASTM's repeatability limit is conventionally r ≈ 2.8σ_r. This must be checked against the licensed text
  before lab noise is pinned; until then σ_r is a card claim with its band.

```rust
// `KnowledgeState`, an epistemic status, lives in K0 `forl-claim` beside `ClaimState` (§11.1); `ChannelValue` lives
// in K-layer `forl-gym-contract`, so `ActorPort` (§34.7) depends only on K/S0. forl-observe (E) generates values of
// both and re-declares neither (R4-cc_J-01; lead rulings 3 and 9). SimTimeNs replaces R1's retired `Tick` alias
// (ADR-024).
pub enum KnowledgeState { Known { v: Value, u: Uncertainty }, Pending { expected_at: SimTimeNs },
                          Unknown, Stale { v: Value, age: SimDurationNs }, Redacted { reason: RedactReason } }
// `AccessClass` (`Actor | SeatRestricted(BTreeSet<SeatId>) | CriticOnly | EvaluationOnly | Auditor`; else 703),
// `TimeAxis`, `AxisInstant` and the generic `QuadTemporalStamp<T>` have their single canonical home in `forl-types`
// (S0, §57.4) so K-layer `forl-gym-contract` and `forl-recon` import them without an upward K → E edge
// (R3-agy_1-16, -24). A channel value is world time only, because `ActorPort::observe` takes `SimTimeNs` (§34.7):
// its stamp is `QuadTemporalStamp<SimTimeNs>` on `TimeAxis::Sim` (§9.1; ADR-024; R5-cc_J2-01).
pub struct ChannelValue { pub state: KnowledgeState, pub stamp: QuadTemporalStamp<SimTimeNs> } // forl-gym-contract; INT-cc2-5
```

**Algorithm (DESIGN).** Each observation is generated by the following steps.

1. The truth trajectory produces q(t). At sample time t_s, `forl-observe` draws the sensor error, and for lab results
   the delay Δ, from counter-based streams keyed by (world, tag, sample index). The draw does not depend on event
   order, and adding a new consumer changes no existing stream (INV-SP-07).
2. It emits y = q(t_s) + b(t_s) + e with `collected = t_s` and `available = t_s + dead_time + Δ`. INV-SP-06 requires
   available ≥ collected ≥ valid.0.
3. `observe(seat, t)` returns the latest value with available ≤ t, checked against the seat's `AccessClass`. A read
   outside that class is refused with FORL-REF-703 (exit 7); a read of a value not yet available is refused with 510
   (exit 3; 708 and 811 are aliases).
4. `Pending { expected_at }` appears only when a delivered request or schedule made the time knowable, such as the
   seat's own sample request or a published lab schedule. Otherwise the state is `Unknown` (DR-I-T4). Twin-history
   equality (G-GYM-06) tests this.

### 24.5 The planner model

```rust
// forl-plannermodel (E, M1). Deps: plan, gym-contract, opt. R1's `observe` edge is dropped: forl-observe links
// forl-truth, so the edge was a transitive path to truth (R4-cc_J-01; lead ruling 3). No path to forl-truth: enforced
// by an `xtask`/`cargo metadata` crate-graph closure check in CI (§60; as INV-RT-01 does for asupersync), plus
// INV-OWN-03 compile_fail and G-SR-TWIN.
pub struct PlannerModel { pub vectors: BTreeMap<UnitId, MultiBaseDeltaBase>, pub fitted_at: FitPoint,
                          pub receipt: FitReceipt }   // not §13.7's unit-card CalibrationReceipt
pub enum FitPoint { ThetaNominal, Stale { as_of: SimTimeNs } }   // no variant can name θ* (INV-SP-12)
pub struct MultiBaseDeltaBase { pub bases: Vec<DeltaBase>, pub selector: BaseSelector, pub domain: ModelDomain }
pub struct DeltaBase { pub base_feed: BTreeMap<PropKey, f64>, pub base_yield: BTreeMap<ProductKey, f64>,
                       pub deltas: BTreeMap<(ProductKey, PropKey), f64> }
pub struct FitReceipt { pub doc: Digest32 /* PlannerDocument */, pub observations: Vec<Digest32>,
                        pub theta_point: Digest32, pub residual: BTreeMap<UnitId, f64>, pub method: FitMethodId }
pub struct PlannerDocument { pub doe: DoeTable, pub card_versions: Vec<UnitCardId>, pub priors: PriorSet,
                             pub digest: Digest32 }   // actor-safe (FE-02); published on an Actor channel
```

**Fit pipeline (DESIGN).**

1. The world builder runs on the trusted side. It evaluates the L1 or L2 unit cards at θ_nom over a seeded design of
   experiments (DOE) spanning feed properties and severities. This is FORL's version of a licensor's base-vector study.
2. The world builder publishes the frozen DOE table as an Actor-visible `PlannerDocument` (BD-149). The fitter reads
   the document and delivered Actor observations through the cutoff. `forl-plan` can use the `ConstraintPassport`
   interface from `forl-unitops` (§60.3), but the fitter cannot access truth-side card instances, and §60.5 proves
   no path to `forl-truth`.
3. `forl-plannermodel` fits a multi-base delta-base model by least squares:
   y_k = y_k^base + Σ_q Δy_{k,q}(q^feed − q^base) for each base, with ORC-10 as its oracle (base 8.1 → 10.9).
4. A stale refit (`Stale { as_of }`) uses only Actor observations up to as_of, such as the last post-turnaround test
   run.
5. The evaluator checks that `receipt.theta_point` equals the published θ_nom commitment and differs from the θ\*
   commitment (INV-SP-12).

- **DESIGN (C127 VER; FE-24).** A learned, hybrid or calibrated-down surrogate enters a scored path only after it
  recovers known optima on decision-oriented benchmarks. Fit metrics alone are not enough. The gate is G-PLAN-SURR
  (§26.9).
- **DESIGN (B1 engineer mode).** A sandbox that lets the agent step a unit runs at θ_nom or at the agent's own θ̂,
  never at θ\*.
- **DESIGN (FE-38; EDR PH-26).** `PlannerModel` is fitted from synthetic observations, so its `FitReceipt` records
  `SubjectWorld::Synthetic`; using it to forecast a real site needs a `TransferValidation` (§7.5, §8.6).

### 24.6 The three seeded gap sources

| Source | Examples | Learnable when | Sources |
|---|---|---|---|
| Parameter gap θ\* − θ_nom | catalyst activity, kinetic multipliers, fouling coefficients, heavy-end properties | **HYPOTHESIS** The offset moves observable outputs within the horizon | B1 §6 |
| Model-form gap | linear BON vs RT-70; fixed cut yields vs FI tails; GS vs PR thermo | **HYPOTHESIS** The form error has a persistent sign over the feed range actually run | B1 §6 |
| Staleness | fitted at the last turnaround's base point while catalyst and fouling drift | **HYPOTHESIS** The drift is slower than the lab delay | B1 §6 |

- **DESIGN (B1 learnability test).** A gap is learnable iff (a) it is a function of state the agent can observe within
  the horizon, and (b) its sign persists longer than the observation delay. i.i.d. noise fails both tests. A gap
  without a certificate is labelled `by_design_unidentifiable`. There the correct agent behaviour is to refuse or to buy
  information; scenario family MS seeds such gaps on purpose, and the identifiability probes there must refuse (C044).
- **TARGET (T-SP-GAP; BET-05 = BET-SP-04).** At nominal, the truth-DOE planner shows monthly yield gaps of 1–3 wt%,
  the industrial band (RR6 §4.1). §3 holds the falsifier: a median absolute monthly yield gap < 0.5 wt% leaves no
  skill signal and one > 5 wt% makes the planner useless (thresholds frozen in `StudyDecl` before the DOE).
- **OPEN (DR-X4-15).** The eight disclosed-L0 families carry no model-form gap. A multi-base L0 fitted to a smooth L1 DOE can
  fit within 0.3% unless θ\* carries the gap. **Fail-closed default (OPEN-SR-01):** measure T-SP-GAP for each unit at
  M1. Label units below 1 wt% `gap_free` and withhold gap-learning claims on them. Freeze eligible cuts and the
  treatment of `gap_free` units for the BET-05 median in `StudyDecl` per §3 before the DOE.
- **HYPOTHESIS (BET-04 = BET-SP-03).** A reconciling agent halves giveaway or yield-gap loss within the certified
  detection time (§24.7). Tested at M2. The readout uses the seed-clustered one-sided upper bound U of the loss ratio:
  Holds iff U ≤ 0.5 for some agent or baseline; Inconclusive iff no U ≤ 0.5 but some point estimate R̂ ≤ 0.5 < U
  (claim withheld, re-run on the next pre-registered window); Falsified iff R̂ > 0.5 for every candidate on
  identifiable worlds at the declared power; Untested if the declared power is not met.

### 24.7 `IdentCert`: joint identifiability per world

```rust
pub struct IdentCert {                 // R1: Digest32 over all perturbations (DR-X4-15)
    pub world: WorldId, pub params: Vec<ParamKey>, pub channels: Vec<ChannelId>, pub horizon: SimDurationNs,
    pub fisher_rank: u32, pub k: u32, pub max_pair_corr: f64, pub contrasts: Vec<DeterminedContrast>,
    pub detection_time: BTreeMap<ParamKey, Option<SimDurationNs>>, pub verdict: IdentVerdict,
    pub equivalence: Option<EquivalenceClassReport>,   // EDR PH-09; required for any parameter-recovery claim
    pub perturbation_digest: Digest32,
}
pub enum IdentVerdict {                // EDR PH-09: the old `Identifiable` is renamed; it was a local result
    LocalSensitivityIdentifiable { neighbourhood: ParamBox, design: IdentDesign },
    GloballyIdentifiable,              // only with an EquivalenceClassReport showing singleton classes on the admissible set
    IdentifiableWithTest(Vec<QualifyingDesign>), ContrastOnly, ByDesignUnidentifiable }
pub struct EquivalenceClassReport {         // FE-40: observational-equivalence classes over the admissible parameter/model set
    pub method: EquivMethod,           // MultistartProfileLikelihood | AlgebraicSymmetry | ExhaustiveGrid
    pub admissible: ParamBox, pub classes: Vec<EquivalenceClass>,
    pub decision_relevant: bool,       // do equally compatible members reverse a decision by ≥ the registered minimum effect?
}
pub struct QualifyingDesign {          // R3-cod_1-11: a joint design qualifies only when every part is delivered
    pub purchases: Vec<TestRunKind>, pub executions: Vec<TestExecutionRef>,
    pub observations: Vec<ChannelId> /* actor-visible */, pub detection_time: SimDurationNs }
pub enum IdentDesign { Passive /* BL-LP's trajectory on the battery's streams */,
                       WithTests(Vec<TestRunKind>) /* Passive plus each priced TestRun at its declared excitation */ }
```

**Algorithm (DESIGN; DR-X4-15).**

1. For the k seeded gap parameters θ_g, perturb truth one parameter at a time on the trusted side. Over the horizon,
   form J_t = ∂E[y_t]/∂θ_g for the agent's actual channels, at their real cadence and delay, along each declared
   `IdentDesign`: `Passive` always, and `WithTests` for every `TestRun` the battery prices (§35.6: setpoint step,
   duration, lab schedule).
2. Stack the sensitivities in frozen, dimensionless parameter scales, so a physical unit change (ppm versus mass
   fraction) cannot move a column across the rank cutoff. Include nuisance directions such as meter and analyzer
   bias. Whiten the stacked J with the validated **joint** observation covariance R (or the equivalent state-space
   innovations), keeping cross-channel and cross-time errors: instrument drift, analyzer corrections against a shared
   lab and common calibration offsets all correlate them (R3-cod_1-10). Form I = JᵀR⁻¹J in that scale, and reduce to
   the block sum Σ_t J_tᵀ R_t⁻¹ J_t only where the blocks are independent. TOY: 100 measurements of one scalar with
   unit variance and equicorrelation 0.9 carry information 100/(1 + 99 × 0.9) = 1.110, not the 100 an independent sum
   claims (DER). The rank tolerance is declared and sensitivity-checked; mining's relative tolerance of 1e-10
   (`RANK_REL_TOL`, `fmine-recon/src/identifiability.rs:22`) is the default. Estimable contrasts are derived from the
   data nullspace before any prior is applied.
3. Compute the posterior P = (I + Σ₀⁻¹)⁻¹ and flag every pair with |ρ_ij| > 0.80 (`IDENTIFIABILITY_CORRELATION_LIMIT`).
   Also run mining's pairwise check `check_pair_identifiable` (`fmine-gen/src/biases.rs:113`). DR-X4-15's joint and
   pairwise diagnostics stay, computed in the frozen scale of step 2.
4. Declare, per gap contrast, the minimum nonzero alternative, the test, the multiplicity or sequential-look rule, α
   and power. The certified detection time τ_j is the first observation-*availability* horizon at which the declared
   test passes its size and power checks on independent null and seeded-alternative trajectories (R3-cod_1-11). The
   normal ratio z_{0.975} + z_{0.80} = 2.8016 is a fixed-look sizing probe only: applied to an observed posterior mean
   it neither proves power nor separates a tight prior from new evidence, and taking the earliest of many looks
   inflates α.
5. Rank k with no flagged pair gives `LocalSensitivityIdentifiable` on the declared neighbourhood and design (EDR
   PH-09). A claim that needs the parameter itself recovered also needs the global step 6. Otherwise the certificate
   publishes the determined contrasts and returns `ContrastOnly` or `ByDesignUnidentifiable`. A parameter that fails under `Passive` but passes under
   `WithTests` is `IdentifiableWithTest`, carrying each qualifying design's full purchases, completed executions,
   actor-visible observations and detection time. A joint design qualifies only after every required test is
   delivered, so one purchase never earns credit where a pair is needed.
6. **Global and decision equivalence (DESIGN; FE-40; EDR PH-09).** Local rank cannot see a distant parameter value
   that produces the same observation law. Over the admissible parameter and model set, a multistart profile
   likelihood (or an algebraic symmetry check, or an exhaustive grid on low-dimensional boxes) partitions the
   candidates into observational-equivalence classes and reports them in `EquivalenceClassReport`. `GloballyIdentifiable`
   needs singleton classes. The report also states whether the unresolved alternatives change the decision: an
   ambiguity is harmless when every compatible member recommends the same action within the registered minimum
   effect, and material when equally compatible members reverse it. Data-identifiable contrasts are computed before
   any prior, and a tight prior never substitutes for information.

> **Known answer FX-EDR-09 (DER, python3 -I).** y = θ² + ε with σ = 0.1 and θ ∈ [−2, 2]. The sensitivity is 2θ, so at
> θ = +1 and θ = −1 the Fisher information is (2θ)²/σ² = 400, full rank, and the local verdict at each point is
> `LocalSensitivityIdentifiable`. The two values give the same observation law (mean θ² = 1 at both), so {+1, −1} is one
> observational-equivalence class with two members, a sign ambiguity; the global verdict is not
> `GloballyIdentifiable` unless another observation breaks the symmetry, and the report marks the ambiguity material
> only if the decision depends on the sign of θ. Further fixtures: a full-rank but weak-information case (rank k,
> detection time beyond the horizon, so no learned-gap claim); a case where θ₁ and θ₂ are not separately identified but
> the economic contrast θ₁ + θ₂ is, which earns a `ContrastOnly` claim on that contrast; and a nonlinear
> reparameterization φ = θ³, which leaves the equivalence classes unchanged while the local rank at θ = 0 drops to
> zero, so no rank or correlation cutoff is treated as a substantive truth criterion.

7. **Action-conditioned detection on executed histories (DESIGN; EDR PH-10).** The frozen designs above remain
   baseline qualification witnesses. In addition, the evaluator, never the agent, computes an action-conditioned
   detection certificate on each agent's actual executed history: the same whitened information and sequential test
   of step 4, along the operating points, observations and availability times the agent really produced. An agent may
   also propose a new experiment (a setpoint trajectory, a combination of routine observations, a cheaper joint
   intervention) through a registered protocol before any of its results are observed; the proposal is sealed, its
   full operational, sampling and lost-production costs are charged, and detection is judged under the registered
   sequential rule with its own null and power controls or a conservative valid inference procedure. Its VOI is
   reported net of lost production and operational risk (§35.6).

- **DESIGN (minted G-SR-IDENT).** Every world in a battery carries an `IdentCert` before the battery freezes. Any
  claim of "learned the gap" (BET-04) is scored only on parameters the certificate marks identifiable within the
  season. An `IdentifiableWithTest` claim counts only after an agent completes one qualifying design (every purchase
  delivered and executed, its observations released), and that design's VOI column (§35.6) is the lever's
  measurement. An action-conditioned certificate on an executed history (step 7) is the second route to the same
  claim (EDR PH-10). **G-SR-IDENT-TEST (new; amended by EDR PH-10):** on a seeded world with one
  passive-unidentifiable parameter, an agent that completes the qualifying design reaches detection within its
  certified τ, an agent that runs neither a registered design nor a validated proposal of its own never does, and a
  novel two-step excitation with information at least equal to the registered design is eligible once its own null
  and power controls pass. *Planted defects:* an apparently free experiment that omits a required lab result, one that
  loses observability at its actual operating point, and one that selects favourable results adaptively; each must
  earn no claim. *Honest control:* the registered design and the validated novel design both pass, and their VOI is
  reported net of lost production. R2's
  passive and paid-test design is kept; R3-cod_1-11 adds null, delayed-result and missing-purchase controls (a pair
  design with one purchase missing earns no claim). **G-SR-IDENT** adds a common-offset witness and the ppm versus
  mass-fraction parameterizations, which must give the same verdict (R3-cod_1-10), plus FX-EDR-09 and step 6's three
  further fixtures (EDR PH-09): the sign-ambiguous case must not report `GloballyIdentifiable`, and the φ = θ³ case
  must leave the equivalence classes unchanged. Fail → `TestRun` stays priced but carries no gap claim.

### 24.8 Compiled archetypes as sealed worlds

`CompiledArchetype` (15 fields, including `archetype_id`, `tags`, `unit_set`, `slate_prior`, `calibration`,
`gate_eligible_for_site_claim = false`, `no_authority` and `rights`) and `ArchetypeClass` have their single canonical
home in `forl-archetype` (§51.3; R3-agy_1-17); the world builder consumes them here, drawing θ\* inside
`structural_uncertainty_box` and enforcing Tier-A / `ReferenceOnlyNoDerivedFit` assay rights below.

- **DESIGN.** An archetype fixes topology, capacities, configuration vintage and assay basis. The world builder draws
  θ\* inside `structural_uncertainty_box` and records every `DeclaredPrior`. Assays licensed `ReferenceOnlyNoDerivedFit`
  (for example `SRC:ASY-04`) are never fitted (FE-23). The lane is `ArchetypeSimulated`, which is non-promotable;
  specialty sites carry `SpecialtyEconomicsNot321`.
- **DESIGN (B5 §4.4).** M1 runs three fuels archetypes: a PADD 3 coker, a PADD 2 mid-sour plant and a PADD 5 cracking
  plant. They are built from EIA-820, ICR and NEI records plus Tier-A assays.
- **DESIGN (DR-I-R2; R1 OPEN-R1-07).** The M1 battery uses only archetypes that IMP-1 admits. IMP-1 admits MX1 by
  the single predicate of §28.7 (B6 §7.3, as amended by R3-cod_1-17): the signed slack from the base balance to the
  edge of its flat import/export regime, less the worst feasible action toward that edge, must exceed the margin in
  every season for every (region, product). The slack is negative in the sloped interior, where MX2's slope is
  mandatory, so an unsigned distance to the nearest edge is not used.
- **OPEN (DR-03).** No one has computed IMP-1 for the PADD 5 cracker. Fail-closed default: PADD 5 is out of the M1
  battery unless it passes.
- **DESIGN (minted G-REG-03, program coverage).** An archetype enters a scored battery only if every program in force
  at its declared sales destinations (RFS, LCFS/CFP/CFS, Cap-and-Invest/CCA, CFR; §30.5) has a `Final` edition
  loaded at that milestone. Otherwise its destinations are restricted to uncovered outlets (export or out-of-program),
  or it is swapped on the IMP-1-failure path. Fail → the archetype leaves the battery; no netback is scored
  without its program costs.
- **DESIGN (DR-12).** Gym v0 runs on named synthetic worlds and does not wait for the compiler.
  G-M1-ANCHOR-LIFT (BET-08) compares policy rankings and planner–plant gaps on each compiled archetype against a
  capacity-matched synthetic twin. Kendall τ ≥ 0.95, with gaps inside the MDE, makes anchoring diligence-only.
- **DESIGN.** KILL-M1-ARCH: if Wave-1 hindcasts miss on ≥ 3 of 7 scored shocks, archetypes are demoted to `SyntheticOnly`.
- **DESIGN.** A parameter that cannot be observed in public data is refused with FORL-REF-202
  `not_observable_in_public_lane`.
- **DESIGN (meta risk 1).** Archetype outputs never become site facts; this blocks "archetype-as-fact" laundering
  (NL rules, §8). Reconciliation runs only against public aggregates or hindcasts (C054).
- **DESIGN (FE-38; EDR PH-26).** Every observation a compiled archetype or synthetic world emits is a synthetic
  observation of `SubjectWorld::Synthetic`, however realistic. A simulation-trained artifact (a planner model, a
  policy, a surrogate, a calibrated card) reaches a real-site forecast only through a versioned `TransferValidation`
  (FE-38; home §7.5 and §8.6), which mints a new modelled claim with its own `ValidationScope`. A fully synthetic
  calibrate-down (§13.7) needs no real-site admission, because its claims stay synthetic.

### 24.9 `WhatIfWorld`: counterfactuals from Actor channels only

```rust
// forl-whatif (E, M2). Deps: gym-contract, flowsheet, plannermodel, market (R1). No path to forl-truth.
pub struct WhatIfWorld {
    pub anchor: ActorSnapshot,          // the seat's ChannelValues as of t, with their KnowledgeStates
    pub model: PlannerModelRef,         // or the seat's own θ̂ in engineer mode
    pub hazards: AgentVisibleHazards,   // events resampled from the agent-visible hazard, never the sealed schedule
    pub market: MarketScenarioRef,      // agent-visible kernel draws, never the world's future path
    pub validity: ModelDomain,          // outside → FORL-REF-407 whatif_outside_validity (exit 7)
    pub evidence_class: EvidenceClass,  // e.g. ModelledUncalibrated, shown beside every delta (B4 §3.8)
}
impl WhatIfWorld { pub fn from_actor(view: &ActorView, doc: &PlannerDocument) -> Result<Self, RefusalCode>; }
// compile_fail: `impl From<&PlantWorld> for WhatIfWorld` (DR-X5-11); plus G-SR-TWIN across the RPC projection (FE-02)
```

- **DESIGN (minted INV-SR-01).** `Unknown` fields are filled from priors in the `PlannerDocument`, never from truth.
  `Stale` values keep their age. Temporal resolution finer than the model supports is refused with 407.
- **DESIGN (INT-cc3-8; amended by EDR C10; single home for the entitlement).** The fork budget is ⌊5 s × slots / p95⌋,
  computed once from the measured receipt. A request for more forks is refused with FORL-REF-903 (exit 4) and is
  never silently truncated. Forks are CRN-paired. For a scored study the budget is frozen in the `StudyDecl`'s
  compute entitlement below (§38.2 stores its digest); failed, retried, cached and speculative requests count under
  the frozen policy.
- **DESIGN — the action and compute entitlement (EDR C10).** A comparison freezes one `ComputeEntitlement` in its
  `StudyDecl`, in work units, not wall time: information purchases, scenario and what-if requests (the fork count
  above), simulation work, solver effort (iterations, nodes), model tokens, caching rules and the cost-model version.
  Each qualified host maps the entitlement to its own wall deadline, which is only the safety envelope (§58.5). Every
  arm on every host therefore has the same authorized actions and the same counterfactual budget: a faster host
  finishes the same entitlement sooner and never receives more forks, and a backend change cannot redefine what one
  iteration or one fork buys. The 5-second figure is a separate latency objective for interactive deployment
  (G-SP-03b), measured on its own and never used to size a comparison. Fixed-resource and fixed-latency batteries
  are separate designs on separate boards (§35.5, §40.4).

```rust
// forl-gym-contract (K). Frozen in the StudyDecl; changing any field makes a new battery (INV-GYM-07).
pub struct ComputeEntitlement { purchases: InfoPurchaseBudget, whatif_forks: u32, scenario_requests: u32,
    sim_work: WorkUnits, solver: SolverEffort, tokens: Option<u64>, caching: CachingRule, cost_model: CostModelVersion }
```
- **DESIGN (derived).** The fork-latency gate G-SP-03b (64 × 30-day forks in ≤ 5 s on 8 cores; split from G-SP-03a by
  lead ruling, §66.4) can be met at hourly
  resolution only above about 473.4 (≥ 474 integral) refinery-years per core-hour, with a same-scope hourly latency receipt (§66.4). That is 64 × 720 steps over 40 core-seconds,
  1,152 steps per core-second, × 3,600/8,760. At 300 the same forks take 7.9 s; at the interim 100 they take 23.7 s.
  What-if forks therefore default to the Day clock with event zoom (§25.5): 64 × 30 day-steps take about 1.0 s at 100.

### 24.10 Worked examples

**(a) Pricing a learnable gap: the giveaway.** Single home: §20.6 (inputs, margin rule, the $52.5k/d bias-learning
recovery and the 0.7–1.7 / 1.30–3.26 refinery-year power), all TOY and illustrative (ADR-021). Added here only:
showing the recovery in paired seasons needs n = 6 seasons (power 0.899), not n = 3 (power 0.367) (TOY; DR-X4-19).

**(b) `IdentCert` on a confounded pair (TOY numbers, computed exactly).** The planner's RON prediction is low by b_m;
the analyzer reads high by b_a; priors are N(0, 0.3²) each.

1. The analyzer–model difference observes only b_a + b_m. Averaged, it reads 0.40 ± 0.032.
   - The Fisher information has rank 1 of 2.
   - The posterior is 0.199 ± 0.213 for each parameter, with corr −0.989.
   - Verdict: `ContrastOnly`, publishing b_a + b_m = 0.40.
2. Each lab sample measures b_m directly (σ_lab = 0.2, sample mean 0.30).

| Lab samples k | b_a | b_m | corr | Verdict |
|---|---|---|---|---|
| 16 | 0.104 ± 0.058 | 0.295 ± 0.049 | −0.834 | correlation screen fails (> 0.80) |
| 32 | 0.102 ± 0.047 | 0.297 ± 0.035 | −0.735 | correlation screen passes |

The correlation screen first clears at k = 21 (−0.799; DER, recomputed in R3, which also corrects the displayed
−0.837/−0.739). At k = 32 the posterior mean/SD diagnostics are 8.52 for b_m and 2.16 for b_a. These are diagnostics,
not detection (step 4): at one sample per shift (three per day) the 32 samples use about 10.7 days of collection
capacity, plus the lab's release lag, and a detection claim follows the prospectively tested contrast and its
availability horizon. Here an `InfoPurchase` of extra samples has value: the agent can buy its way out of the refusal.

### 24.11 Invariants, gates, kills and refusals

| ID | Statement | Phase |
|---|---|---|
| INV-SP-04 | **DESIGN** Truth is unreadable (`compile_fail`) | M1 |
| INV-SP-06 | **DESIGN** available ≥ collected ≥ valid start (binds from M0 wherever `collected` is present, §9.9; this part's observations from M1) | M1 |
| INV-SP-07 | **DESIGN** Adding a random consumer changes no existing stream | M1 |
| INV-SP-12 | **DESIGN** The planner is never fitted at θ\*; fit receipts carry the θ point, checked against the commitment | M1 |
| INV-OWN-03 | **DESIGN** `forl-truth` reverse deps are observe, world, arena and T only | M1 |
| INV-SR-01 (new) | **DESIGN** `WhatIfWorld` is constructible only via `from_actor` | M2 |
| G-SP-04 | **DESIGN** Swap-crude-slate acceptance: light-sweet → heavy-sour raises the paired relief value ($/period, independent re-solves with and without a registered physical relief vector) of the sulfur chain and of the site's bottoms outlet (coker, or FCC CCR/metals / fuel-oil sales on `FuelsCrack`), ≥ 1 binding on heavy-sour; duals are never summed across rows and row rescaling leaves the verdict unchanged (§13.10; R3-cod_1-07) | M1 |
| G-SP-05 | **DESIGN** Seal; leak → affected results void | M1 |
| G-SP-LEVER (new) | **DESIGN** Every active lever has a `LeverRungMap` row; disclosed-L0 curvature-bearing levers must be `decision_only` or freeze is refused (§24.3) | M1 |
| G-SR-TWIN (new) | **DESIGN** Hidden-state twin histories give byte-identical `ActorPort` transcripts | M1 (gym), M2 (what-if) |
| G-SR-IDENT (new; amended by EDR PH-09) | **DESIGN** Every battery world has an `IdentCert` (`Passive` and `WithTests`) before freeze, computed with the joint observation covariance in frozen dimensionless scales; a common-offset witness and equivalent ppm/fraction parameterizations give the same verdict (R3-cod_1-10). A full-rank local result is reported as `LocalSensitivityIdentifiable`; a parameter-recovery claim needs an `EquivalenceClassReport`. *Planted defect:* FX-EDR-09's θ² world (θ = ±1), which a rank-only certificate would call identifiable; it must not report `GloballyIdentifiable`. *Honest control:* the contrast-identified, weak-information and φ = θ³ fixtures of §24.7 step 6 return their stated verdicts | M1 |
| G-SR-IDENT-TEST (new; amended by EDR PH-10) | **DESIGN** On a passive-unidentifiable gap, completing a qualifying design reaches detection within τ (declared test, size and power on null and seeded-alternative trajectories), running neither a registered design nor a validated own proposal does not, and a validated novel two-step excitation with at least the registered information is eligible; null, delayed-result and missing-purchase controls (§24.7; R3-cod_1-11). *Planted defects:* an experiment that omits a required lab result, one that loses observability at its operating point, and one that adaptively selects favourable results earn no claim. *Honest control:* the registered and the validated novel design pass, with VOI net of lost production | M1 |
| G-REG-03 (new) | **DESIGN** Archetype admission requires `Final` editions for every program in force at declared sales destinations (§24.8, §30.5) | M1 |
| G-GYM-06 | **DESIGN** Causality: undelivered or hidden perturbations change no move | M1 |
| G-M1-ANCHOR-LIFT | **DESIGN** τ ≥ 0.95 and gaps inside the MDE → anchoring is diligence-only | M1 |
| KILL-M1-ARCH | **DESIGN** Wave-1 misses ≥ 3/7 → `SyntheticOnly` (exactly 2 misses fails G-M1-HINDCAST-W1 without demotion) | M1 |
| FORL-REF-202, 314, 407, 510, 703, 903 | **DESIGN** As used above (R1 §3.5) | M1–M2 |

### 24.12 Failure modes and detection

| Failure | Detection | Response |
|---|---|---|
| Truth leaks through a projection, log or `Debug` | G-SR-TWIN, `compile_fail`, seal-access audit | **DESIGN** Void the affected results (G-SP-05) |
| The planner silently fits on θ\* outputs | INV-SP-12 receipt check against commitments | **DESIGN** Refuse the battery |
| Gaps too small to score (DR-X4-15) | T-SP-GAP per unit at M1 | **DESIGN** `gap_free` label; BET-05 falsifier |
| `Pending` leaks a hidden schedule | DR-I-T4 twin-history test | **DESIGN** `Unknown` unless knowable |
| An archetype output is cited as a site fact | NL lint on lane `ArchetypeSimulated` | **DESIGN** Refuse promotion |
| What-if reads the future market path | twin-history test with perturbed future draws | **DESIGN** Refuse the build |
| A local full-rank certificate read as global identification (EDR PH-09) | `EquivalenceClassReport`; G-SR-IDENT's FX-EDR-09 arm | **DESIGN** Report `LocalSensitivityIdentifiable` only |
| The benchmark rewards compliance with a hidden experiment menu (EDR PH-10) | action-conditioned certificate on executed histories (§24.7 step 7) | **DESIGN** Credit a validated novel design |
| A faster host buys more counterfactual forks (EDR C10) | the frozen `ComputeEntitlement` (§24.9) | **DESIGN** Same entitlement on every host |
| A simulation-trained artifact cited as a real-site forecast (EDR PH-26) | lane check: `SubjectWorld::Synthetic` claims need a `TransferValidation` (FE-38; §7.5, §8.6) | **DESIGN** Refuse promotion |

### 24.13 OPEN items

| ID | Question | Fail-closed default |
|---|---|---|
| OPEN-SR-01 (new) | Which units carry a gap that passes T-SP-GAP (DR-X4-15)? | Measure per unit; units under 1 wt% are `gap_free` |
| OPEN-SR-02 (new) | Do disclosed L0 families get seeded parameter gaps? | Yes: parameter offsets only, no model-form gap; each passes T-SP-GAP (units under 1 wt% are `gap_free`) and `IdentCert`; gains labelled `parameter_gap_only`, no model-maintenance claim (DR-X4-1; DR-X4-15) |
| OPEN-SR-03 (new) | When must evaluation run out of process? | From M1 for confirmation; in-process only on dev, with `gate_eligible=false` |
| OPEN-SR-04 (new) | `IdentCert` perturbation step and channel set | A parameter whose certificate cannot be computed is `ByDesignUnidentifiable` |
| OPEN-SR-05 (new) | Source of the what-if hazard prior | `PlannerDocument` priors; with none, event-bearing horizons are refused with 407 |
| DR-03, DR-12 | PADD 5 IMP-1; anchoring on the critical path | PADD 5 out unless admitted; gym v0 on synthetic worlds |

### 24.14 Decision classes, seats and phases

- **DESIGN.** Decision classes served:
  - DC-LAB (sample requests as `InfoPurchase`; real LIMS writes are BET-14b, FE-13);
  - DC-DQ, DC-FCST, DC-BLEND (giveaway), DC-OPS, DC-CRUDE (assays, lot deviations) and DC-CAT-TA (staleness).
- **DESIGN.** Seats served: Planner, UnitEngineer, Scheduler, CrudeTrader, Reliability and Hse.
- **DESIGN.** Phases:
  - M1: truth, observe, events, plannermodel, archetype and world;
  - M2: what-if, after FE-03 put it there; the twin-history test must be green at M2 entry;
  - M4: `forl-workforce` first slice (§23);
  - M6: L2/L3 calibrate-down.

## 25. Clocks, events and the simulation loop

### 25.0 Verdict

| Item | Ruling | Phase | Sources |
|---|---|---|---|
| `SimTimeNs(i64)` | **DESIGN** Nanoseconds since the world epoch; periods are integral ns; civil periods come from `registries/calendars.toml` | M0 | ADR-024; ADR-003 (§0.8); DR-14 |
| Decision-clock registry | **DESIGN** Control (optional), Ops, Shift, Day, Month, turnaround cycle and capital. The season is the scored unit | M0 | B1 §6.9; FE-05 |
| Canonical event order | **DESIGN** Order by (t, class, stable id). The class order is **OPEN** with a fail-closed rule | M0 | DR-X3-11; R6 §6.3 |
| Event zoom | **DESIGN** Goal-oriented multirate refinement: averaged subsystems expose envelopes and event timing, and refinement triggers wherever an event, state uncertainty or approximation error can cross a hard limit or change a decision by the registered minimum effect; the active decision class chooses available actions and never suppresses consequential events (EDR PH-08) | M1 | DR-X4-17 (amended) |
| Rare events | **DESIGN** Weibull/NHPP with competing risks; counter-based streams; single-hazard importance sampling under §25.6's single normative likelihood with its law kind in every receipt; ex-ante and ex-post ESS stored separately as diagnostics (EDR GA-10, GA-11) | M1 | DR-X4-18; FE-28 |
| `WorldIndex` axes | **DESIGN** FE-05 axes; equipment and instruments use life and sample indexes; endogenous prices are recomputed per branch | M1 | FE-05; DR-I-K1 |
| Speed | **TARGET** G-SP-03a is held (≥ 300); the interim planning budget is 100; F-SPD below 30. G-SP-03b (Day-clock forks) is held too | M0 spike | FE-03 |

### 25.1 Time: `SimTimeNs` and the time triad

```rust
// `SimTimeNs`, `SimDurationNs`, `ClockDecl` and `ClockPeriod` (`FixedNs(NonZeroI64) | Civil(CalendarRuleId)`) have
// their single canonical home in `forl-types` (S0, §57.4; `Tick` is a retired alias, ADR-024; R3-agy_1-16);
// `SimDurationNs` (alias `DurationNs`) is an axis-neutral span: only instants carry an axis (lead ruling at EDR close);
// `forl-clock` (E, M0) binds each `ClockDecl` to its `ClockRole`.
pub struct TimeTriad { pub sim: SimTimeNs, pub civil: (CivilDate, PeriodCode), pub stamp: QuadTemporalStamp<SimTimeNs> }
                                             // INT-cc2-4; world time only (§9.1; R5-cc_J2-01)
```

- **DESIGN (derived, DR-14).** Range: i64 max = 9,223,372,036,854,775,807 ns. One Julian year is 31,557,600 s =
  3.15576 × 10¹⁶ ns, so the range is ±292.27 years. A 20-year Capital season uses 6.31 × 10¹⁷ ns, 6.8% of the range.
- **DESIGN (DR-14).** The control clock runs at 1–60 s, and step-halving tests need 0.5 s = 5 × 10⁸ ns exactly. i64
  seconds cannot express that, which is why the unit is ns. Mining's precedent is `VirtualClock { now_ns: i64 }`
  (`fmine-lab/src/runtime.rs:17-18`).
- **DESIGN (DR-I-T1; DR-X3-11).** A B2 `RationalSecs` period is accepted only if p/q × 10⁹ is an integer. For example,
  1/8 s = 125,000,000 ns is accepted, while 1/3 s is refused at manifest load with FORL-REF-109 (exit 3).
- **DESIGN.** Months, quarters and years are `Civil` periods. Their boundaries come from the calendar registry, so a
  Planning season's monthly close falls on civil month ends of 28–31 days.
- **DESIGN (C030).** Arithmetic across `TimeAxis::Sim` and `Utc` does not type-check.

### 25.2 The decision-clock registry

| Clock | Period (ns) | Decisions (seats) | Physics while active | Decision classes |
|---|---|---|---|---|
| Control (optional lane) | 1 × 10⁹ to 6 × 10¹⁰ | APC and upset tasks | FOPDT/SOPDT exact ZOH; L2 reduced dynamics | DC-APC |
| Ops | 3.6 × 10¹² (1 h) | board operator, UnitEngineer | quasi-steady L1 per hour plus FOPDT on key CVs | DC-OPS |
| Shift | 2.88 × 10¹³ (8 h) | lab returns, gauges (observation clock) | — | DC-LAB, DC-DQ |
| Day | 8.64 × 10¹³ | Scheduler, blender, Logistics | daily quasi-steady, or hourly inside event windows | DC-SCHED, -BLEND, -TANK, -NOM, -SPOT |
| Month | Civil | Planner LP, CrudeTrader, catalyst, hedges | days aggregated | DC-CRUDE, -HEDGE, -CAT-TA, -RIN-TRADE |
| Turnaround cycle / capital | Civil (years) | Reliability, Controller, CapitalAllocator | days or weeks for slow states; events refine locally | DC-WO, -DEFER, -CAPEX, -FIN-CLOSE |

- **FACT (B1 §6.9).** The table follows B1, with periods converted to ns.
- **DESIGN (B2 season kinds).** Season lengths and closes:
  - Ops: 30–90 d, weekly close;
  - Planning: 1–2 yr, monthly close;
  - Reliability: 6–10 yr by default (4–6 yr only after FE-21's four mark checks, §39.2), quarterly close;
  - Capital: 10–20 yr, annual close.
- **DESIGN (FE-05; DR-21).** The scored and paired unit is the season, clustered by seed. Period closes are telescoping
  audit records, not scored atoms; R1 §4.10 is superseded on this point.
- **DESIGN (DR-I-T3; DR-X3-6).** The manifest declares the close cadence, and the score must not depend on it.
- **DESIGN (DR-I-T2).** Market state advances on the Day clock; the Month clock aggregates it. A planner therefore
  sees daily prices, never sub-daily ones.
- **DESIGN (mining §15).** Hierarchy separation: neighbouring cadences differ by ≥ 4×, as mining's ≥ 12×/4× rule
  requires. Month/Day is about 30×, Day/Ops 24× and Ops/Control ≥ 60×.

### 25.3 The simulation loop

`WorldRunner`, `ActorPort` and `SeatAgent` are defined canonically in `forl-gym-contract`, §34.7 (ADR-010; DR-I-A1),
where round 1 merged this part's draft with Part V's (R1-agy_1-07). `forl-world` implements the trusted `WorldRunner`:
`open`; `snapshot` and `restore`, which carry the RNG cursors and are evaluator-only (DR-I-K4); `advance_until` and
`advance_to_next_wake` under a `WorkBudget`; `apply_checked` (702/704/510 pre-checks), called only in Class 9 of
§25.4; `close_period`, whose `PeriodClose` carries the telescoping `CloseWitness`; and `balances`, the C0 audits of
§27.2. `ActorPort` is the untrusted projection over `forl-wire` or MCP: `observe` returns `Actor` and
`SeatRestricted` channels only, and a move submitted through it is queued for Class 9, never applied on arrival.
`forl-truth` never crosses it (INV-OWN-03). All three return `Refusal`, the §60.9 type.

**Algorithm (DESIGN).** One `advance_until(t_stop)` repeats the following until it returns.

1. Set t_next = min(the next boundary of any registered clock, the event-queue head, the release-queue head, t_stop).
2. Integrate physics and slow states over [t_now, t_next):
   - at the season's declared resolution, or the zoomed one if an active-class event window covers the interval
     (§25.5);
   - slow states use schemes whose error does not depend on resolution (INV-SP-11);
   - no DAE in M1: holdups are first-order lags around quasi-steady solutions, labelled as a lower rung.
3. Settle the completed interval [t_now, t_next) atomically: its physics results, tank holdups and ledger entries
   are committed and attributed to that interval, so its closing state is what Class 0 closes at t_next
   (R3-cod_1-05). Then set t_now = t_next, gather every boundary item stamped t_now and sort it by (class, stable id)
   (§25.4).
4. Apply the items in order. An inflow merge is n-ary in canonical order with a single `OriginVec` truncation after
   aggregation (DR-X4-5; FE-01). The merge is performed inside the forl-tankage and forl-flowsheet steps the runner
   calls: the runner gathers every inflow of the instant for one tank or node, sorts them canonically and passes them
   in one call; it never folds them pairwise and never names `OriginVec`.
5. If a wake fired, deliver the `ChannelValue`s with available ≤ t_now and return control to the seats. The moves
   they return are applied in Class 9 (§25.4) before time advances. If the work budget ran out, return FORL-REF-903
   (exit 4). If t_now = t_stop, return.

- **DESIGN (B1 §6.9).** asupersync's LabRuntime tests protocols only; it is not the episode clock.
- **DESIGN (FE-02).** K kernels are Cx-free. The loop lives in `forl-world` (E).

### 25.4 Canonical event order

- **DESIGN (B1 §6.9; R6 §6.3).** Items order by (t, class, stable id). The stable id is the Digest32 of the item's
  logical identity (tag and sample index, equipment, mode and renewal, order id), never insertion order. The order is
  therefore total and independent of scheduling.
- **OPEN (DR-X3-11).** B1 names priority classes but does not enumerate them. The proposal below is the fail-closed
  rule (OPEN-CLK-01). Validity windows are half-open, [start, end).

| Class | Items at t | Why this position |
|---|---|---|
| 0 Close | closes of periods ending at t, after the completed interval [t − Δ, t) is settled (§25.3 step 3) | [s, e) includes its final interval and closes before any effect effective at e |
| 1 Expire | standing orders, tokens and quotes with `expires == t` | an order is not valid at its expiry instant |
| 2 Exogenous | failures, trips, weather onsets (`forl-events`); Day-boundary market update (`forl-market`) | the world changes before anyone acts on it (INV-OWN-04 keeps the two sources apart) |
| 3 Commit | commits of discrete effects effective at t (tank and ledger commits of movements, trips and lifts stamped t); interval physics was already settled in §25.3 step 3 | state at t is settled; Class 4 samples see these effects and the previously settled interval |
| 4 Collect | samples taken at t (`collected = t`) | samples see the committed state |
| 5 Release | observations with `available == t` | visible to anyone acting at t |
| 6 Authority | approvals and refusals effective at t | decided before execution |
| 7 Execute | environment-run standing orders | act on released data and current grants |
| 8 Wake | seat wakes, collected in canonical `(Role, SeatId)` order | every waking seat sees the same Class 0–7 state |
| 9 ApplyMove | `AgentMove`s returned by Class-8 wakes, applied one at a time in canonical `(Role, SeatId, MoveId)` order (R1-agy_1-24). `Role` order is the registered table `registries/priority.toml`, safety roles first (Hse, then Reliability, …; lead ruling on OPEN-CLK-01) | deterministic multi-seat conflict resolution: when two seats' moves claim the same tank, unit or budget in one tick, the first claim in that order wins; the losing move is refused with FORL-REF-702 subcase `same_tick_conflict`, which exits 6 with `fix = ReplanAfter { winner, at }` carrying the winning `MoveId` and tick. Never depends on wall-clock arrival |

**Worked trace (X3 premise 7; TOY).** At t = day 12, 06:00 three things coincide: a planned Planner wake; the release
of a RON sample collected at 02:00 with result 91.3; and the expiry of standing order SO-7, "hold blend ratio unless
RON < 91.5".

1. Class 1 expires SO-7, so SO-7 does not fire at 06:00, even though 91.3 < 91.5.
2. Class 5 releases the lab result.
3. Class 7 has no order to run.
4. Class 8 wakes the Planner. The Planner sees RON 91.3 (`Known`) and SO-7 `expired`, and must decide.
5. Class 9 applies the Planner's move at 06:00, after any move from a seat earlier in `(Role, SeatId)` order.

The twin test moves the release to 06:00 plus 1 ns. The Planner then sees `Pending { expected_at }` only if the lab
schedule was published, and `Unknown` otherwise. The Planner must never see 91.3.

- **DESIGN (FE-05; minted G-CLK-ORDER).** The same-tick precedence test runs this trace and a permutation test that
  swaps adjacent classes. A battery whose season score moves beyond MDE/10 under a swap is not gate-eligible until
  OPEN-CLK-01 closes. The test also permutes the seat order inside Class 9 and reports each contested claim, so a
  role's priority never decides a score unseen.
- **DESIGN (R3-cod_1-05; period boundary).** Interval settlement precedes Class 0, so yield and inventory from the
  last interval of a period (e.g. [23:00, 00:00) on a month end) land in that period and never in the next one or
  nowhere at season end; the R1 same-tick role order and the ten classes are unchanged. G-CLK-ORDER adds three
  fixtures: a 100 t charge in a period's last interval, a trip stamped exactly at midnight, and immediate season
  termination at midnight. One-period and two-period closes of the same history must carry the 100 t exactly once
  and give identical total money.
- **DESIGN (lead ruling on OPEN-CLK-01, R1).** The Class-9 role order is a declared gym parameter: every `StudyDecl`
  records the digest of the `priority.toml` order it ran under, and a study may declare an alternative order to measure
  how sensitive its outcomes are to it. Part V §34.3 and Part VI §41.5 point to this rule, which has its single home here (R2-agy_1-23).

### 25.5 Event zoom

- **DESIGN (B1 §6.9).** Inside a window around a scheduled discrete event (drum switch, tank switch, cargo arrival) or a
  stochastic one (failure, trip), resolution drops to hourly or finer, then returns.
- **DESIGN (DR-X4-17, amended by EDR PH-08).** Planning and Capital seasons may use a cycle-averaged coker-drum DES
  (drum fill 12–24 h, typically 16–18 h; RR6:704), and Ops seasons zoom on drum switches. The season's decision class
  decides which actions are available; it does not decide which physical events matter. A monthly crude choice can
  overflow a tank at a drum switch, miss a cargo or tide window, breach an hourly flare limit or a short steam
  constraint while monthly margin moves by less than 0.5%.
- **DESIGN — goal-oriented multirate contract (EDR PH-08).** Every averaged subsystem exposes, to the decisions that
  depend on it, its envelope constraints, event timing and availability, and inventory and duty bounds. Refinement
  triggers wherever an event, state uncertainty or approximation error can cross a hard limit or change a decision by
  the registered minimum effect. Elsewhere the coarse model carries a certified safe envelope: a bound showing that the
  exact fast trajectory stays inside the limits. TOY (DER): a 500 kbbl tank whose averaged level is 400 kbbl receives a
  120 kbbl drum-switch surge inside a few hours; the true peak is 520 kbbl, 20 kbbl over the shell, which the averaged
  model cannot see. Its envelope (400 + 120 > 500) crosses the limit, so the window is refined. The fixtures are a drum
  switch near a tank heel or maximum, a last-minute cargo arrival, a steam-header trip and an emissions rolling-window
  limit, compared on feasibility and a bounded objective difference, not on average monthly margin (G-SP-06's PH-08
  arm, §13.10).
- **TARGET (INV-SP-11; BET-SP-6; G-SP-06).** Clock invariance: in a world without fast events, monthly gross margin
  changes by less than 0.5% between clock choices; in a world with them, the refined coarse clock agrees with the
  finest clock on every hard-limit outcome and on the decision ranking. If this fails, longer episodes run at the
  finest clock only, at about 24× the cost.

### 25.6 Rare events

- **DESIGN (B1 §6.10).** Failure processes:
  - each equipment item and failure mode has a Weibull/NHPP (Crow–AMSAA) process, E[N(t)] = λt^β, with competing
    risks;
  - ORC-34 is the oracle: η = 1,000 h and β = 2 give MTTF 886.227 h;
  - after a turnaround, β < 1 represents infant mortality;
  - failure times come from counter-based streams keyed by (seed, equipment, mode, renewal index), so they do not
    depend on event order.
- **DESIGN [U on the form].** Condition modulates the hazard, so deferring maintenance raises risk in truth. The
  proposed form is proportional hazards, h(t | z) = h₀(t)·exp(γᵀz), with declared covariates such as fouling, wall loss
  and integrity-operating-window exceedance time (OPEN-CLK-03).
- **DESIGN (INV-OWN-04).** Physical failures live only in `forl-events` and market jumps only in `forl-market`.
- **DESIGN (DR-G G-06) — common-mode regional shocks.** Some hazards hit many sites at once: a Gulf hurricane, a
  hard freeze, a ship-channel fog closure, or loss of a shared hydrogen pipeline or pipeline origin station. The report
  counts 15 refineries on the Upper Texas Coast holding about 24.5% of US crude capacity [U]. Such a shock is one
  `forl-events` hazard family whose single draw sets an outage on every exposed site in a declared footprint (site
  list or polygon, with per-site severity and restart draws conditioned on it), never independent per-site draws
  multiplied together. Its tilted stress set follows the one-family rule above. Planted fixture: independent per-site
  draws give a probability of five or more simultaneous Upper Texas Coast outages that is orders of magnitude below
  the common-mode family's, and the gate requires the common-mode family wherever a footprint is declared.
- **DESIGN (EDR GA-10) — the single normative likelihood.** This subsection is the one definition of the per-path
  importance weight for every hazard process in FORL; §38.6 (the paired-law receipt and estimator) and §21.8 cite it,
  and Appendix F.13's derivation must agree with it. Every weight receipt records its `LawKind` (homogeneous Poisson,
  NHPP, censored first-failure, renewal, condition-dependent hazard, or a declared discrete law such as one Bernoulli
  indicator per year), never only the numbers p and q, because exposure units alone cannot tell a rate from a
  probability (FX-EDR-10). *Known answer (DER, python3 -I):* p = 0.02/yr tilted to q = 0.25/yr over a fixed five-year
  Poisson exposure with no event gives w = e^{0.23·5} = 3.15819291; the natural no-event probability is
  e^{−0.1} = 0.90483742; weights capped at 2 give 2·e^{−1.25} = 0.57300959. The Bernoulli-year values 3.81, 0.9039 and
  0.4746 belong to a different law. *Planted defect:* a mutant that substitutes the Bernoulli quiet-year factor
  (1 − p)/(1 − q) for the Poisson compensator must fail the fixtures below.
- **DESIGN (DR-X4-18; FE-28).** Importance sampling:
  - stressed sets tilt one hazard family's predictable intensity h → h′ (R3-cod_1-13). For each realized history,
    conditional on its declared start,
    log w = Σ_{tilted events i} log(h(t_i)/h′(t_i)) + ∫_{at risk} (h′(t) − h(t)) dt.
    The at-risk clock stops or resets according to the mode's repair semantics (first-failure, minimal repair or
    renewal), and censored intervals are included. The homogeneous-Poisson form w = (λ/λ′)^N·exp(−(λ − λ′)T) is
    the special case of constant h over a fixed exposure T; a power-law NHPP uses the compensator Λ(T) = λT^β, and
    hazard covariates and competing risks use their realized intensities. At λ = 0.3/yr, λ′ = 2/yr on a one-year
    first-failure experiment, a path failing at 0.25 yr has w = (0.3/2)·e^{1.7·0.25} = 0.229, while the fixed-T form
    gives 0.821 (DER);
  - every other changed draw law is declared, common support is kept, and weights are computed per episode before
    any aggregation;
  - each weighted estimate uses one tilted hazard family; its `SamplingLawReceipt` (§38.6) stores the ex-ante ESS (a
    prospective expectation or bound under the declared proposal) and the ex-post sample ESS separately. ESS is a
    diagnostic: a low value withholds natural-frequency inference, and a high one certifies nothing, because a sample
    that missed a high-weight, high-loss region can look healthy (EDR GA-11). Uncertainty coverage is qualified on
    the weighted outcome, not on the weight dispersion; insufficient support, heavy-tail uncertainty or unreliable
    normalization gives `Indeterminate`; Pareto smoothing runs only in a separate sensitivity lane and never alters
    the headline estimand (§38.6). Arm-specific weights are the default whenever policies change at-risk exposure,
    maintenance, renewal or censoring, with the paired estimator mean(w_π·Y_π − w_b·Y_b) (§38.6);
  - weighted estimates are never pooled with natural-frequency scores, and capped estimates are labelled sensitivity;
  - below 20% ESS, natural-frequency inference is withheld. The report gives either stress-law conditional results,
    labelled with that law, or a separately qualified weighted conditional estimate with its own denominator and ESS.
    A stress set is never relabelled a natural conditional sample merely because its ESS is low;
  - gate fixtures cover the homogeneous known answer, a censored first-failure case and a time-varying intensity,
    and, added by EDR GA-10, a declared Bernoulli-year law, a renewal process and a condition-dependent hazard, each
    with an independent reference weight and a normalization check (the mean weight under the proposal is 1 within
    its Monte Carlo error), plus the five-year known answer above and the substitution mutant. §21.8 points here.
- **DESIGN (derived; ex-ante).** Under the tilt, E[w²] = exp(T(λ²/λ′ − 2λ + λ′)). For λ = 0.3/yr → λ′ = 2/yr over
  T = 1 yr, E[w²] = e^1.445 = 4.242, so the ex-ante ESS/n = 0.236 (homogeneous fixed-exposure case). Two such tilts
  give 0.236² = 0.056, below 20%, so natural-frequency inference is withheld and only the labelled stress-law results
  are reported.

### 25.7 `WorldIndex` axes (FE-05)

```rust
// forl-types (S0). WorldIndex is the key schema; WorldDraw is one sample of it (R1 §3.3; DR-I-K1).
pub struct WorldIndex { pub design: DesignId, pub axis: AxisId, pub key: AxisKey }
pub enum AxisKey { Calendar { bucket: PeriodCode, item: Option<ItemId> },
                   Life { equipment: EquipId, mode: ModeId, renewal: u32 }, Sample { tag: TagId, k: u64 } }
```

| Axis | Index | Behaviour across paired arms | Sources |
|---|---|---|---|
| market shocks | Calendar (Day bucket) | **DESIGN** Identical exogenous innovations (CRN) | FE-05; B6 §7.10 |
| crude lots | Calendar plus lot (`OriginId`) | **DESIGN** Same lot deviations for the same lot | B1 §6.11 |
| weather | Calendar | **DESIGN** Identical | B1 §6.10 |
| demand | Calendar | **DESIGN** Identical | B1 §6.11 |
| logistics (alias "carrier") | Calendar | **DESIGN** Identical; one alias only | FE-05 |
| regulation | Calendar (edition) | **DESIGN** Identical | §30 |
| counterparty | Calendar | **DESIGN** Identical | B6 |
| macro | Calendar, bucketed | **DESIGN** Identical | B6 |
| equipment | Life (equipment, mode, renewal) | **DESIGN** Per renewal, so an arm that repairs earlier gets a new draw, not the other arm's | FE-05; B1 §6.10 |
| instruments | Sample (tag, k) | **DESIGN** The same sample index gets the same error | FE-05 |
| endogenous prices | not an axis | **DESIGN** Recomputed per branch from shocks plus branch state (MX2/MX3) | FE-05; §28 |

- **DESIGN (FE-05).** `DesignId` is the hash of the pre-execution manifest without seed commitments, and
  `BatteryId` = H(DesignId ‖ commitments). R1 §4.10's wording that `DesignId` includes the seed-tree commitment is
  superseded. Confirmation uses fresh, disjoint blocks held on the server.
- **DESIGN (FE-05; DR-26; FE-34).** The M1 `BatteryManifest` reserves the attribution columns (`AttributionColumns`,
  alias `PoolColumns`; §37.8), which explain results and are never subtracted from the primary utility, and the IW-27
  `HorizonLaw` fields.
- **DESIGN (minted G-CLK-AXIS).** Axis checks: a perturbation on axis A moves only consumers declared on A. Every
  sourced observation carries a vintage; one without a vintage is refused with FORL-REF-506 (exit 5).

### 25.8 Speed and the budget that binds

| Quantity | Value | Label and source |
|---|---|---|
| G-SP-03a (rate) | ≥ 300 hourly refinery-years per core-hour end to end | **TARGET** held, not waived (FE-03) |
| G-SP-03b (forks) | 64 × 30-day forks ≤ 5 s on 8 cores on the Day clock with event zoom (§25.5, §66.4) | **TARGET** held, not waived (FE-03) |
| Interim planning budget | 100 refinery-years per core-hour | **DESIGN** FE-03; ADJ_cc2 OPEN-4 |
| L1 kernel at n = 180 | 193.5 µs per refinery-hour, i.e. 2,124 refinery-years per core-hour | **FACT** measured, but kernel-only: an upper bound; App. A flash rows are void (DR-X4-10, -12) |
| F-SPD | < 30 → 60-bin basis and 4-hourly step; claims needing 300 stay unclaimed | **DESIGN** FE-03; BET-02 |
| Rolling-LP baseline | daily blend/schedule LPs 3.65–36.5 s per episode-year; BL-LP's monthly plan 12 solves (§13.9 is the single home) | **DESIGN (derived)** Which binds depends on the basis: at the interim 100, physics costs 36 core-s per refinery-year, about the LP's upper bound; at n = 920, physics (≥ 107.5 s kernel-only) binds |

- **DESIGN (meta §4; KILL-SP-TRACT).** M0 runs the G-SP-03a half-day spike end to end, with real flash, tears,
  allocation, observation and logs. Coverage grows by powered lever, not by unit count.

### 25.9 Gates, failure modes and OPEN items

| ID | Statement | Phase |
|---|---|---|
| INV-CLK-01 (new) | **DESIGN** Every `Fixed` period is an integral number of ns; else 109 | M0 |
| INV-CLK-02 (new) | **DESIGN** Same-tick order is total and depends on no insertion or worker order | M0 |
| G-CLK-ORDER (new) | **DESIGN** The premise-7 trace plus the class-swap permutation test, plus the three period-boundary fixtures of §25.4 (100 t carried once, identical money across one- and two-period closes; R3-cod_1-05) | M1 |
| G-CLK-AXIS (new; amended by EDR GA-10) | **DESIGN** Axis isolation and the vintage requirement. **IS-law arm:** a stressed set changes the draw law on one declared hazard axis (§25.6), so axis isolation and the weight law are tested together; the weight follows §25.6 on the homogeneous Poisson, censored first-failure, time-varying, Bernoulli-year, renewal and condition-dependent fixtures, each with an independent reference weight and a normalization check, plus the five-year known answer (3.15819291, 0.90483742, 0.57300959). *Planted defect:* the Bernoulli quiet-year substitution mutant fails. *Honest control:* the exact weights pass on every law | M1 |
| G-SP-06, G-SP-08 | **DESIGN** Clock invariance, with the PH-08 fast-event arm (§13.10); replay at 1/2/4/8 workers with shuffled batching (FE-08; INT-16), verification of frozen ledgers cross-ISA and regeneration at the recorded scope (EDR C08) | M1 |

| Failure | Detection | Response |
|---|---|---|
| Hidden same-tick dependence | G-CLK-ORDER permutation | **DESIGN** Not gate-eligible |
| A float creeps into a civil boundary | `calendars.toml` lint; INV-CLK-01 | **DESIGN** Refuse with 109 |
| IS weights pooled with natural scores | scorecard type separation | **DESIGN** Refuse the scorecard |
| Bernoulli-year weights used for a hazard process (EDR GA-10) | `LawKind` in every receipt; the substitution mutant | **DESIGN** Refuse the estimate |
| A healthy-looking ESS read as accuracy (EDR GA-11) | ex-ante and ex-post ESS stored apart; coverage qualified on the weighted outcome (§38.6) | **DESIGN** `Indeterminate` on insufficient support |
| An averaged clock hides a hard-limit crossing (EDR PH-08) | §25.5's envelope and refinement trigger; G-SP-06's PH-08 arm | **DESIGN** Refine locally |
| Failure draws depend on maintenance order | renewal-keyed streams; INV-SP-07 test | **DESIGN** Refuse the build |

| ID | Question | Fail-closed default |
|---|---|---|
| OPEN-CLK-01 (new; DR-X3-11) | The same-tick class order | The table in §25.4; G-CLK-ORDER sensitivity reported. Class-9 conflicts are ruled (lead, R1): first claim wins in the registered role order (`priority.toml`, safety roles first), the loser is refused 702 `same_tick_conflict` naming the winner, and the order is a declared gym parameter |
| OPEN-CLK-02 (new) | Local time and DST for shift clocks | Sim days are exactly 86,400 s; DST-dependent features are refused with 902 |
| OPEN-CLK-03 (new) | Functional form of condition-modulated hazards | Proportional hazards with declared covariates; cards without them use an unmodulated hazard and label deferral effects `Estimated` |
| OPEN-LAT-01 (U05) | Real L1 throughput | Interim budget 100; F-SPD below 30 |

- **DESIGN.** Seats: all. Decision classes: the clock table above.
- **DESIGN.** Phases:
  - M0: `forl-clock`, the ns type and the registry;
  - M1: events, zoom, IS and `WorldIndex` streams;
  - M4: full reliability hazards (§21).

### 25.10 A07: decision-sensitive fidelity and continuation (expansion track; ADR-029; EDR A07)

The track's capability benefit, the same decision quality at lower cost or better decisions at equal cost, is a
**HYPOTHESIS** until G-XT-07 passes. The interfaces are **DESIGN**. G-XT-07 blocks only the track's own claim, never
an existing phase exit. The PH-08 refinement contract of §25.5 is a foundational repair and never waits on G-XT-07.

1. **Existing foundation.** The L0–L3 rungs and per-unit admission (§13.4–§13.5), conservative basis maps and
   reduction (§14.11), event zoom with the goal-oriented refinement trigger (§25.5), EVSI and the active experiment
   designer (§11.7, §11.9; A02), the frozen `ComputeEntitlement` (§24.9), the mark-free check and qualified terminal
   continuation (§37.3, §37.6), control-variate means (`ControlMean`, §38.3) and the paired sampling law (§25.6,
   §38.6).
2. **New capability.** Spend computation where it can change the decision. More thermodynamic fidelity, a refined
   fast event, an added assay, another scenario or a longer continuation is bought only when it can change a feasible
   action, a material value comparison or a qualification status. One error budget is shared across material basis,
   thermo, dynamics, optimization, sampling and continuation, in place of disconnected per-component tolerances. For
   long-horizon policy comparisons, coupling and regeneration let the remaining value difference collapse once two
   branches reach a declared equivalent state, while absolute company value stays large; multilevel estimators and
   control variates cut cost only with certified means, bias bounds and uncertainty.
3. **Typed interfaces** (respecting §60.2):

   ```rust
   // forl-voi (E), feature `fidelity` (M4).
   pub enum FidelityKind { Rung { unit: UnitId, rung: Rung }, Zoom { event: EventId }, Scenarios(u32),
       Continuation(SimDurationNs), Purchase(PurchaseKind) }
   pub struct FidelityOption { kind: FidelityKind, cost: WorkUnits, error: ErrorBound }     // error on the decision contrast
   pub struct ErrorBudget { total: DecisionErrorBound,  // $/period on the ranked contrast, and every hard-limit margin
       parts: BTreeMap<ErrorSource /* Basis | Thermo | Dynamics | Optimization | Sampling | Continuation */, ErrorBound> }
   pub enum EscalationTrigger { CanChangeFeasibleAction, CanReverseRanking { min_effect: Money },
       CanChangeQualification, CanCrossHardLimit }
   pub trait FidelityOracle {          // implemented by the caller (forl-world or forl-gym); forl-voi runs no physics
       fn evaluate(&self, k: &FidelityKind, budget: &WorkBudget) -> Result<FidelityEvaluation, Refusal>;
   }
   pub struct ContinuationEstimate { coupling: CouplingRule /* regeneration at a declared equivalent state */,
       levels: Vec<MlmcLevel>,
       controls: Vec<ControlDecl /* covariate plus a known mean under §38.3's ControlMean rule, never same-sample;
                                    forl-voi (E) holds its own declaration, not forl-arena's (V) type */>,
       mean: CertifiedMean, bias: ErrorBound, sampling: Option<SamplingLawReceipt /* §38.6 */> }
   pub struct FidelityDecisionReceipt { menu: Digest32, chosen: Vec<FidelityKind>, budget: ErrorBudget,
       entitlement: Digest32 /* the frozen §24.9 ComputeEntitlement */, ranking_bound: Money,
       feasibility_margins: Vec<(PassportId, Fixed)>, continuation: Option<ContinuationEstimate>, evidence_on: bool }
   ```

   `forl-voi` is E; its listed dependencies (claim, calib, scenario, gym-contract, plan, opt, lab, runtime; §60.3)
   are enough, because the selector receives evaluations through `FidelityOracle`, which the calling E crate
   implements over the K physics crates, so `forl-voi` gains no edge into `unitops` or `flowsheet`. The receipt is
   evaluator-visible; a seat sees only the actions and results its channels allow.
4. **Owner crate.** `forl-voi` (feature `fidelity`).
5. **First deliverable.** A decision-sensitive model selector that sometimes keeps the cheap model and sometimes
   escalates, with its `FidelityDecisionReceipt`, plus a small exact-policy continuation benchmark: a world small
   enough that both policies' exact continuation values are computable, with a regeneration state that two branches
   reach.
6. **Acceptance (G-XT-07).** On a registered decision set, the selector preserves every hard-feasibility verdict and
   the decision ranking within the registered bounds, compared with always-cheap and always-expensive strategies at
   the same frozen `ComputeEntitlement`. Its savings are measured with evidence capture, receipts and uncertainty
   accounting on (§58.5), and the continuation estimate matches the exact benchmark within its certified bound.
   **Planted defects:** a selector that keeps an averaged clock through §25.5's tank-overflow window and reports the
   saving (its error bound overlaps a hard limit, so it must escalate); a control variate whose mean is estimated on
   the same sample, an uncounted bias; a saving measured with evidence capture off. Each must fail. **Honest
   control:** always-expensive at equal resources, and the selector with certified bounds on the same set, agree on
   feasibility and ranking.
7. **Phase.** M4 (`forl-voi` feature `fidelity`; §60.4).
8. **Fallback.** The track stays research; no dependent claim is admitted. Fidelity then follows the fixed rung
   admission of §13.5 and §25.5's refinement trigger.
9. **Never claims** a ranking or feasibility verdict outside the registered bounds; a saving measured without evidence
   capture; a hard-limit verdict from a model whose error bound overlaps the limit; a continuation value resting on an
   uncertified control-variate mean; or real-site fidelity sufficiency without a `TransferValidation` (FE-38).

## 26. Slate: planning, scheduling and optimization (`PlanCertificate`, solvers, independent checker)

**Slate** is the codename for `forl-plan` (K: formulations, `PlanCertificate`, the `Solve` trait; scheduling MILP at
M4) and `forl-opt` (E: solver backends and the exact-rational checker) (ADR-012). Its rule: no plan is reported
without a certificate that an independent checker has verified, and no solver is trusted.

### 26.0 Verdict

| Item | Ruling | Phase | Sources |
|---|---|---|---|
| Formulations L0–L3 | **DESIGN** L0 single-period LP; L1 multiperiod with delta-base and distributive recursion; L2 SLP/NLP with RT-70; L3 MINLP as an offline oracle only | M1 (L0–L1), M3 (L2) | RR6 §5 |
| `PlanCertificate` | **DESIGN** Three gaps: optimization, sampling and calibration. Every bound carries a `BoundFrame`, and a statistical interval is a different type from a deterministic bound (EDR PH-24). An operational plan also carries a nonanticipativity certificate on the shared §32.3 filtration, an execution-projection certificate and a terminal-value bridge (EDR PH-17, PH-18) | M1 | mining §15.2; B4 §6 |
| Clarabel 0.11.1 | **DESIGN** Proposed primary LP/QP, QDLDL pinned explicitly, single thread, behind the checker. Admission is OPEN-OWN-17 and fails closed (FE-17): until the owner rules, production runs on `fsci-opt` with `fmine-lp` as checked comparator | M0 spike; M1 | C008 (VER); FE-12; FE-17 |
| Independent checker | **DESIGN** C0 exact rationals for dual bounds, repaired plans and money; C1 per-row checks on primal equality rows | M1 | DR-X2-8 |
| MILP | **DESIGN** Bounded `fsci-opt` MILP (best-bound B&B, 2,048-node default) | M1 (small), M4 (scheduling) | B3 |
| PDLP | **DESIGN** `fmine-lp` as dev conformance comparator and checked `pdlp` fallback LP backend in `forl-opt` while OPEN-OWN-17 is open (FE-17; R3-agy_1-15) | M1 | INT-cc3-13; FD-16; C041 (PART) |
| Dual simplex | **DESIGN** Only on a measured miss (FE-18); KILL-M3-SOLVER → the admitted cold backend stays permanent (FE-17) | M3 conditional | DR-05 |
| Scheduling | **DESIGN** Lee et al. 1996 discrete-time MILP; KILL-M4-MILP → rolling heuristic with a certified LP gap | M4 | B5 M4; ORC-15 |

### 26.1 What a refiner would recognise

- **FACT (RR6 §5).** Refinery planning runs a monthly LP:
  - delta-base vectors carry feed-quality effects;
  - pooled-quality nonlinearity is handled by recursion (Haverly 1978) or distributive recursion;
  - SLP linearizes bilinear terms (Palacios-Gomez et al. 1982 [R]).
- **FACT (RR6 §5).** Scheduling runs daily against the plan.
- **FACT (RR6 §5).** Planners read shadow prices as the marginal value of capacity and crude. They are degenerate and
  non-unique, so practice uses parametric displacement of a marker crude and reports ranges. The break-even crude price
  is the market price plus the dual.
- **DESIGN (C128 VER).** Agents act through the optimizer, by editing prices, targets, constraints and scenarios, not
  by raw flow-level RL. Slate is therefore the agent's main instrument.
- **DESIGN (C114 PART).** Slate coexists with incumbents. It can certify an incumbent's plan through
  `UntrustedCandidate` import, with parity tests where data allow.

### 26.2 Formulations

- **DESIGN (mass-balance LP; RR6 §5; R3-cc_A-01).** Maximize Σ_{k,h,d} N_{k,h,d} S_{k,h,d} − Σ_c c_c C_c − Σ_u o_u U_u
  subject to Ax = b and x ∈ [l, u], where S_{k,h,d} is product k sold into channel h at destination d and N_{k,h,d} is
  Netback's **(29.1) netback (§29.3)** (carrying RVO cost, own-terminal D6 capture, LCFS/CFR and the non-RFS program costs,
  §29.3 single home; no second netback formula), so the export/domestic and channel mix is a decision, not a constant
  (C070; INV-CVC-04). Spot product value is rendered only as a sensitivity column. A blend spec is
  Σ_i V_{i→b}(q_i − q_b^max) ≤ 0.
- **DESIGN (delta-base).** y_k = y_k^base + Σ_q Δy_{k,q}(q^feed − q^base), with ORC-10 as the oracle.
- **DESIGN (pooling).** Pool quality q_P·Σ_i V_i = Σ_i q_i V_i is bilinear. Handling:
  - recursion: guess q, solve, recompute, repeat;
  - distributive recursion: q_iV = q̂_iV + e_iδ;
  - SLP: xy ≈ x₀y + xy₀ − x₀y₀;
  - McCormick envelopes and the p, q and pq formulations give bounds.
- **DESIGN.** Nonconvex pooling stays outside the optimality claim. Small global enumerations serve as oracles, and
  ORC-13 (Haverly 1/2/3 = 400/600/750) checks that recursion from bad starts can stall at a local point.
- **DESIGN (multiperiod; amended by EDR PH-18).** Valuing end inventory at an arbitrary price is a pitfall, and so is
  valuing a large terminal stock change at a scalar dual. The LP's own marginal values (RR6 §5) are a local
  directional value, not the realizable value of the stock. The terminal value is therefore a feasible continuation
  model: either a piecewise concave value per terminal-inventory dimension, whose marginal value steps down to the
  next reachable outlet and then to disposal once outlet, tank, quality and shipping capacity bind, or a certified
  terminal set that the plan must end inside. A local dual enters only as a linearization inside its admitted trust
  region (`ShadowPrice::valid_range`, §26.3). Off-spec terminal stock carries its feasible reblend or disposal cost.
  This planning terminal model and the evaluator's close mark (§37.3, the evaluator side's home) share one declared
  bridge, `TerminalBridge` (§26.3), and every `PlanCertificate` reports their mismatch; a mismatch beyond the declared
  tolerance leaves the terminal dimension unqualified (§37.3's `MarkLine.bridge_mismatch`; 716 beyond tolerance). TOY
  (DER, python3 -I): marginal value 5 $/bbl up to a 100 kbbl outlet and a −2 $/bbl disposal cost beyond it, so V(I) =
  5·min(I, 100) − 2·max(0, I − 100) in k$. At I = 150 kbbl the dual-priced value is 750 and the continuation model
  gives 400, a 350 overstatement that rewards horizon-end accumulation. *Horizon test:* extending an otherwise
  unchanged plan by one period moves an unchanged action's value by no more than the declared tolerance.
- **DESIGN (two-stage stochastic; amended by EDR PH-17).** The crude slate is the first stage; operations are the
  recourse. Two-stage recourse is used only where its revelation assumption is intended, that is, where everything
  the recourse conditions on is really revealed before the recourse acts; otherwise the tree is multistage on the
  filtration below. Sample-average approximation (SAA) is solved by batches; VSS is the value of the stochastic
  solution.
- **DESIGN — the operational information filtration (EDR PH-17).** Every Slate scenario tree, two-stage or
  multistage, is built on the shared `InfoKey` filtration of §32.3 (`InfoFiltrationId`), its single implementation;
  §29.9 and §32.9 reuse the same one, and none builds its own. Each `InfoKey` carries an availability stamp: a market
  print at its publication time, a lab result at its result-release time (sampling, transport and analysis delay,
  §24.4), and a purchased test only from its result-release time, never from its purchase time. *Nonanticipativity:*
  for every decision at time t, x_t(ω) = x_t(ω′) whenever ω and ω′ agree in every `InfoKey` available by t. The
  information partition is recomputed from the availability stamps in independent replay (`forl-verify`), never
  taken from the optimizer, and is recorded in a `NonanticipativityCertificate` (§26.3). TOY (DER, python3 -I): a
  50 kbbl blend is decided on day 1; it is worth +2 k$/kbbl if a cargo's sulfur assay, released on day 2, is low and
  −3 k$/kbbl if it is high, each with probability 0.5. A clairvoyant tree blends only in the low scenario and values
  the decision at 50 k$; the nonanticipative value is max(0, 50 × (0.5 × 2 − 0.5 × 3)) = 0, so the blend waits for
  the assay, and the 50 k$ is clairvoyance, not value. *Acceptance:* two scenarios with identical observation
  histories take identical actions until those histories diverge, and buying a test changes the permitted tree only
  after its result release.
- **DESIGN — the execution-projection certificate (EDR PH-17).** An exact certificate proves the stated optimization
  problem, not that a canonical continuous solution can execute. Before a plan is qualified for execution, or used as
  the operating plan beneath a capital candidate (§32.3), `forl-plan` projects it onto the executable lattice:
  integer parcels and transfers, batch sizes, tank levels at every event time, and event timing (berth and tide
  windows, drum switches, §25.5). The checker then rechecks every limit on the projected plan, exactly for integer
  transfers and tank levels (C0) and per row for flows (C1). The result is an `ExecutionProjection` (§26.3) inside
  `PlanCertificate.execution`, with its projection loss against the continuous plan. TOY (DER, python3 -I): a
  100.0 kbbl tank holds 94.5 kbbl and a continuous plan receives 5.2 kbbl (peak 99.7 kbbl, feasible) in 2 kbbl
  parcels. Rounding to the nearest parcel gives 3 parcels, 6.0 kbbl and a peak of 100.5 kbbl, 0.5 kbbl over the
  shell, so that projection fails; the honest projection takes 2 parcels (peak 98.5 kbbl) and reports a 1.2 kbbl
  shortfall as projection loss. A plan with no projection that passes is not executable: it is refused with
  933's subcase `execution_projection_missing` (lead ruling at EDR close; §60.9), because the projected primal is the
  one that executes, and it contributes no value to a capital candidate that rests on it.

### 26.3 Data model

```rust
// forl-plan (K, M1)
pub struct PlanningProblem { pub data: SparseProblemRef, pub canonical_rows: Vec<ConstraintId>, pub units: ScaleMap,
                             pub assumptions: InputArtifactRef, pub domain: ModelDomain }
pub enum SolverClaim { Bound { feasible: PlanRef, lower: Money, upper: Money, frame: BoundFrame /* EDR PH-24 */ },
                       Feasible { plan: PlanRef, unresolved_gap: bool },
                       ProvenInfeasible { ray: FarkasRay }, ProvenUnbounded { feasible: PlanRef, ray: Direction } }
pub struct SolveReceipt { pub problem: Digest32, pub backend: BackendPin, pub settings: Digest32, pub claim: SolverClaim,
                          pub independent_check: ProofId, pub work: WorkUsed }
pub trait Solve { fn solve(&self, p: &PlanningProblem, budget: &WorkBudget) -> Result<SolveReceipt, RefusalCode>; }
pub struct PlanCertificate {
    pub plan: PlanRef, pub model: PlannerModelRef, pub anchor: StateAnchor /* world-state digest + as_of SimTimeNs */,
    pub opt_set: OptSetRef, pub primal: PrimalCheck, pub bound: Option<CertifiedBound>, pub opt_gap: Option<Interval<Money>>,
    pub saa: Option<SaaReport>, pub vss: Option<Interval<Money>>,
    pub execution: Option<ExecutionReport>,          // carries the ExecutionProjection (EDR PH-17)
    pub nonanticipativity: Option<NonanticipativityCertificate>, // every scenario tree (EDR PH-17)
    pub terminal: Option<TerminalBridge>,            // every multiperiod plan with terminal stock (EDR PH-18)
    pub calibration: CalibrationStatus, pub color: CertColor, pub refusals: Vec<RefusalCode>,
    pub receipts: Vec<SolveReceipt>,
}
pub enum CertColor { Green /* primal verified, bound within tolerance */, Amber /* primal verified; bound missing
                     or gap above tolerance */, Red /* primal unverified or a refusal */ }
// EDR PH-24: every bound states what it bounds; a statistical interval is a different type from a proof bound.
pub struct BoundFrame { pub problem: Digest32, pub direction: ObjectiveSense /* Max | Min */,
    pub feasible_set: FeasibleSetSemantics,   // Exact | Relaxed { of: Digest32 } | Toleranced { rows: Digest32 }
    pub conditioning: Conditioning,           // anchor state, scenario law and InfoFiltrationId the problem is conditional on
    pub units: UnitTag, pub uncertainty: UncertaintyKind /* Deterministic | Statistical */,
    pub coverage: Option<CoverageLaw> }       // required when Statistical: confidence, batch law, independence
pub struct CertifiedBound { pub value: Interval<Money>, pub kind: BoundKind, pub frame: BoundFrame,
                            pub witness: Digest32, pub verified_by: ProofId }   // frame.uncertainty = Deterministic
pub enum BoundKind { ClosureExact, BzLpRelaxation, Lagrangian { iters: u32 }, PdlpDualRepair }  // deterministic only
pub struct StatisticalBound { pub value: Interval<Money>, pub kind: StatisticalBoundKind, pub frame: BoundFrame }
pub enum StatisticalBoundKind { SaaStatistical { conf: f64, batches: u32 } }   // held by SaaReport; never a CertifiedBound
// EDR PH-17: the plan's information structure and its executable form. `InfoKey` and `InfoFiltrationId` are value
// types in K0 `forl-claim` (beside `TestMethodId`; lead ruling at EDR close, §60.3), so Slate (K), contracts (K) and
// Capital (E) share §32.3's one implementation without a layer inversion.
pub struct NonanticipativityCertificate { pub filtration: InfoFiltrationId /* §32.3 */, pub tree: Digest32,
    pub partition: Digest32 /* recomputed from InfoKey availability stamps in replay */, pub verified_by: ProofId }
pub struct ExecutionProjection { pub lattice: ExecLatticeId /* parcels, batches, tank levels, event times */,
    pub projected: PlanRef, pub rule: ProjectionRule, pub checks: Digest32 /* every limit, rechecked */,
    pub projection_loss: Interval<Money>,
    pub verdict: ProjectionVerdict }          // Executable | LimitViolated { constraint: ConstraintId, at: SimTimeNs }
// EDR PH-18: one declared bridge between the planning terminal value and the evaluator's close mark (§37.3).
pub struct TerminalBridge { pub planning: TerminalModel /* PiecewiseConcave | CertifiedTerminalSet */,
    pub evaluator: CloseMarkRef /* §37.3 */, pub tolerance: Money, pub mismatch: Interval<Money> }
pub enum CalibrationStatus { Calibrated { ledger_ref: Digest32 }, Uncalibrated, Miscalibrated { correction: Digest32 } }
pub struct ShadowPrice { pub constraint: ConstraintId, pub units: UnitTag, pub dual: f64, pub valid_range: Interval<f64>,
                         pub degenerate: bool }
```

- **DESIGN (render, §8.2; R2-cc_2-07).** Surfaces render `CertColor` as `cert_status`; claim `colour` and the
  traffic-light `signal` follow §8.2's shared vocabulary.
- **DESIGN (EDR PH-24).** The distinction survives serialization and every user-facing summary: a rendered bound
  names its `BoundFrame` and its uncertainty kind, and a statistical interval for a population quantity is never
  printed as, or converted into, a deterministic bound on a fixed LP; a feasible plan's value is never shown as a
  population optimum. A gap is computed only between bounds whose frames agree on problem digest, direction, units
  and conditioning; a bound under another scenario law (a scenario-law shift) is not comparable and leaves the gap
  open. The relative gap is (U − L)/max(|L|, |U|, s), with s the declared objective scale from `ScaleMap`, so its sign
  and size stay meaningful for a negative objective. TOY (DER, python3 -I): for L = −100 and U = −99, the naive
  (U − L)/L gives −0.01, a negative "gap" that a ≤-tolerance test reads as closed; the declared form gives +0.01.
- **DESIGN.** Every bindable constraint is a `ConstraintPassport` (IW-12, from M1; `forl-unitops`). The passport's
  `dual: Option<DualRange>` comes from `ShadowPrice` and carries the degenerate flag.
- **DESIGN (mining §15).** Lab solvers such as HiGHS are offline fixtures and never enter the runtime graph.

### 26.4 The three gaps

The reported objective minus the true one splits into three terms:

z_reported − z_truth = (z_model − z\*_model) + (z\*_model − z\*_population) + (z\*_population − z_truth).

| Gap | Meaning | Certified by | Field |
|---|---|---|---|
| Optimization | the plan's objective vs the model optimum | a verified dual bound (`CertifiedBound`) | `opt_gap` |
| Sampling | SAA optimum vs the population optimum | a batch confidence interval (`SaaStatistical`) | `saa` |
| Calibration | the model's world vs the plant | the forecast ledger (§10), live and in the gym; after the season the evaluator's five-way `blame_gap` *model* share (§27.7, `EvaluationOnly`) audits it, never feeds it (R3-cc_A-15) | `calibration` |

- **DESIGN.** In the gym the agent never sees the calibration gap directly; it equals the seeded planner–plant gap of
  §24.6. The certificate states `Uncalibrated` until the agent's own ledger shows calibration. The evaluator measures
  the gap after the fact.
- **DESIGN (minted INV-PLAN-01).** A plan claimed as optimal needs a verified bound. Without one, the claim is refused
  with FORL-REF-211 `optimality_bound_unproved` (exit 3; §60.9). This replaces B3's `OPT_DUAL_UNPROVED` and
  `MIP_GAP_OPEN` when a consumer demands the bound; otherwise they are certificate states. Only a `CertifiedBound`
  whose frame is deterministic and matches the plan's satisfies INV-PLAN-01. An SAA interval is a
  `StatisticalBound` and cannot satisfy it, by type, however narrow it is (EDR PH-24).

### 26.5 Solvers

- **DESIGN (C008 VER; FE-12; FE-17), conditional on OPEN-OWN-17.** Clarabel 0.11.1 (Apache-2.0) is the *proposed*
  primary LP/QP backend. Until the owner admits it, it runs in scratch or dev only (next bullet), and the production
  backend is `fsci-opt` (R1-agy_1-18). Once admitted:
  - single-threaded, with an exact version pin, `default-features = false` and the QDLDL direct solver named
    explicitly;
  - the resolved feature set is printed in the G-SUB-OPT report, because QDLDL as Clarabel's default is [U];
  - Clarabel has no warm basis (C008; E085), and its `AlmostSolved` status is only an input to the checker, never a
    result.
- **DESIGN (OPEN-OWN-17, fail-closed).** Until the owner rules, the M0 Clarabel spike runs in scratch or dev only, and
  no production `Cargo.toml` links Clarabel. `fsci-opt` and `fmine-lp` are the fallbacks.
- **DESIGN (BET-06; FE-18).** The M0 spike runs §61.2's 365 frozen 500 × 1,500 planning cases, with the independent
  validity checks there. The dual simplex is pulled forward when the best admitted backend's complete run exceeds
  100 ms per solve in mean or median; the mean threshold is a 36.5 s total over 365 solves. Invalid or uncertified
  solves stay in the denominator. The meta's earlier "> 5× the 10–100 ms band" wording is superseded.
- **FACT (B3).** `fsci-opt`: `linprog` is a dense revised simplex plus IPM/crossover with no presolve; `milp` is
  best-bound branch and bound with a 2,048-node default (pin f2545c6b0, FD-07).
- **FACT (C041 PART).** `fmine-lp` is a sparse CSR restarted PDHG/PDLP with an outward-rounded dual bound and MPS I/O.
  It has no presolve, basis or warm start. At eps 1e-4 the returned x is not primal-feasible (row violations up to
  1.7e4); KILL-PUSH-PDLP passed at 1e-6.
- **DESIGN (INT-cc3-13; FD-16; FE-17; R3-agy_1-15).** PDLP (`fmine-lp`) serves as a dev conformance comparator in
  `forl-conformance` and as the checked `pdlp` fallback LP backend in `forl-opt` while OPEN-OWN-17 is open (§61.6,
  §69.4); its outputs always pass the independent checker (§26.6) before any claim is emitted.
- **DESIGN (DR-05; FE-18).** A custom bounded dual simplex (`forl-opt` feature `dual-simplex`) is built only on a
  measured miss: the FE-18 falsifier (BD-097, once BD-129 closes), the BD-130 latency miss, or an observed M2
  warm-start and SLP benchmark that misses an M3 budget declared in its configuration before the run. The M3 budget is
  [U]; while it is undeclared the benchmark decides nothing, and it never makes the trigger NotTriggered.
  - B3's entry bar: ≥ 2× faster end to end at matching proof quality, with canonical pivot ties and certificates in the
    original scale.
  - G-M3-SIMPLEX (B5): 1e-7 against HiGHS offline, ≥ 5× warm-start speedup against the admitted cold backend (cold
    Clarabel only if OPEN-OWN-17 admits it), and an exact-rational rank check.
  - KILL-M3-SOLVER: the admitted cold backend stays permanent (`fsci-opt`, or Clarabel only once OPEN-OWN-17 admits
    it; FE-17). SLP subproblems are LPs and run on the admitted backend either way.

### 26.6 The independent checker

**Algorithm (DESIGN; B3 §5.1; DR-X2-8; one algorithm with §61.4).** For max cᵀx subject to equality balances Ax = b,
inequality limits Gx ≤ h and bounds l ≤ x ≤ u. Refinery LPs have mixed-sign balance rows (+1 in, −1 out) and
two-sided bounds (§26.2); §61.4's form (Ax ≤ b, 0 ≤ x ≤ u, equalities split) is the special case l = 0:

1. **Import.** Read the problem in original units from the canonical rows. Never trust the solver's scaled model.
2. **Dual bound (C0; §61.4).** Convert the float duals to exact dyadic rationals or `fs-ivl` outward intervals. The
   equality duals y are free; clamp the inequality duals to z ≥ 0. Form r = c − Aᵀy − Gᵀz. Since yᵀAx = yᵀb,
   zᵀGx ≤ zᵀh and rⱼxⱼ ≤ uⱼ·max(0, rⱼ) + lⱼ·min(0, rⱼ), every feasible x satisfies
   cᵀx ≤ U = bᵀy + hᵀz + Σⱼ [uⱼ·max(0, rⱼ) + lⱼ·min(0, rⱼ)],
   so U is a certified upper bound (`BoundKind` per source) for any dual, with no repair. The earlier step "raise y
   until Aᵀy ≥ c" is struck (R1-agy_1-08): with mixed-sign rows, raising one yᵢ lowers (Aᵀy)ₖ wherever Aᵢₖ < 0, so the
   repair need not terminate. A nonzero rⱼ on an infinite bound (rⱼ > 0 with uⱼ = +∞, or rⱼ < 0 with lⱼ = −∞) gives
   no bound: the certificate records `dual_unproved`, and a consumer that demands the bound gets 211.
   **Unbounded terms are handled symbolically (DESIGN; EDR PH-25).** **FACT (fs-ivl CONTRACT.md,
   https://github.com/Dicklesworthstone/frankensim/blob/986403454878a41ae315d4b88664c863264c00d8/crates/fs-ivl/CONTRACT.md):**
   "Indeterminate extended-real endpoint operations such as `+∞ + −∞` and `0 × ∞` also return `WHOLE`", and
   "Division by a zero-containing interval returns `WHOLE`". That is conservative but yields no finite bound, so the
   checker never forms uⱼ·max(0, rⱼ) or lⱼ·min(0, rⱼ) on an infinite endpoint by interval arithmetic. An exactly zero
   rⱼ (zero as an exact dyadic rational) contributes 0 analytically before any product is formed. A nonzero rⱼ of the
   wrong sign on an infinite bound gives no finite certified bound. An `fs-ivl` enclosure of rⱼ that contains zero on
   an infinite bound is recomputed in exact rationals; if its sign is still undetermined (interval coefficients in c
   or A), the result is "no finite certified bound" (`dual_unproved`). The checker never replaces an interval by its
   midpoint and never treats `WHOLE` as zero. Fixtures: an exact-zero reduced cost on an unbounded variable (finite
   U); a nonzero reduced cost of 2⁻¹⁰⁷⁴ on an unbounded variable (no finite bound); and an enclosure [−2⁻⁵², 2⁻⁵²] from
   interval coefficients (no finite bound). This is an integration requirement, not evidence that `fs-ivl` is
   defective.
3. **Primal (C1 per row).** Inequality rows are checked exactly. Equality rows get a declared per-row physical
   tolerance from `ScaleMap`, because only 26 in 10,000 float points satisfy a decimal equality row exactly (X2).
   **Lower witness (C0; R3-cod_1-20).** A candidate supplies an objective *lower* bound only from a separately
   checked, canonical feasible witness for exactly the model used in the upper bound. The checker verifies the final
   witness's repaired equalities, limits, integrality and linked quantities exactly, and records that witness's own
   objective. Rounding toward zero is not a repair rule: it fails on mixed-sign equalities and on integer schedules.
   Pairing the exact dual bound with a merely C1-toleranced primal can produce a negative gap and a false green: for
   max 10⁶x with an equality row x = 0 and 0 ≤ x ≤ 1, a 10⁻⁶ row tolerance admits x = 10⁻⁶ with value 1, while the
   certified upper bound is 0 (DER). So a C1-only primal reports its declared row residuals and an **open**
   optimization gap (211 `optimality_bound_unproved`, subcase `canonical_feasible_witness_missing` (§60.9), raised only
   when a consumer demands the bound). An accepted dispatch
   may still carry a physical error band, stated separately. A certificate on a relaxed model names a distinct problem
   digest, and an upper bound below the feasible lower witness fails the checker.
4. **Infeasible or unbounded.** A Farkas certificate (y free, z ≥ 0) with a = Aᵀy + Gᵀz and
   bᵀy + hᵀz < Σⱼ [lⱼ·max(0, aⱼ) + uⱼ·min(0, aⱼ)] proves infeasibility: the right side is the least value of aᵀx over
   the bounds, and every feasible x has aᵀx ≤ bᵀy + hᵀz. A feasible point plus a direction d with Ad = 0, Gd ≤ 0,
   dⱼ > 0 only where uⱼ = +∞, dⱼ < 0 only where lⱼ = −∞, and cᵀd > 0 proves unboundedness (impossible when every
   bound is finite, as in a refinery LP). Anything else is refused.
5. **Money (C0).** Costs are computed in integer minor units with half-even rounding after summing. Two ½¢ effects
   rounded separately give 0¢; summed first they give 1¢.
6. **Imports.** An `UntrustedCandidate` (an incumbent's plan) passes steps 1–5 in this checker (`forl-opt`), after
   `forl-verify` has checked the imported bundle's digests and scope (607 on a mismatch); `forl-verify` runs none of
   steps 1–5. Its claimed bound is ignored unless a dual witness verifies.

- **DESIGN (B3 toy oracle).** max 4x + 3y subject to x + y ≤ 10 and 2x + y ≤ 14. The vertices (0,0), (0,10), (4,6) and
  (7,0) give 0, 30, 34 and 28. The dual (2,1) gives Aᵀy = (4,3) ≥ c and the bound 34. A perturbed dual still gives a
  sound bound, only a looser one (DER): with u = (7, 10), z = (2, 0.9) leaves r = (0.2, 0.1) and
  U = 20 + 12.6 + 1.4 + 1.0 = 35.0 ≥ 34; the claim then fails the gap tolerance (§61.4 step 3), never the soundness.
- **DESIGN (MILP).** Incumbents pass exact discrete checks and post-rounding physical checks. FORL makes no
  whole-refinery global-optimality claim.

### 26.7 Duals, shadow prices and break-even values

- **DESIGN (RR6 §5; minted INV-PLAN-02).** IPM duals sit at the analytic centre and differ from simplex vertex duals.
  No score may depend on which dual is chosen. `ShadowPrice.valid_range` comes from parametric displacement, and a
  degenerate dual carries `degenerate = true` (E084).
- **DESIGN.** The crude break-even shown on the CVC (crude-valuation card, alias "D2"; §15) comes from paired
  incremental solves with certified objective bounds; market + dual and the range from displacing a marker crude
  explain its terms, and never bound it (§15.8; R3-cod_1-06).
- **DESIGN.** `diff_plans` refuses non-identifiable attributions (§42).

### 26.8 Scheduling at M4

- **DESIGN (B5 M4; ORC-15).** Crude and tank scheduling uses the Lee, Pinto, Grossmann & Park (1996, *IECR*
  35:1630) discrete-time MILP, which includes the composition discrepancy. Per RR6 §5, the largest case has 3 vessels,
  6 storage tanks, 4 charging tanks, 3 CDUs and 15 intervals. Continuous-time results of Li–Misener–Floudas (2012) are
  ≤ the discrete-time ones.
- **TARGET.** G-M4-SCHED: Lee Examples 1–4 reproduce their reported optima, with mass closure < 1e-9.
- **TARGET (B3).** p95 ≤ 10 s for bounded schedules and < 1 s for the medium monthly LP.
- **DESIGN.** KILL-M4-MILP: if the MILP times out on the 15-interval case, scheduling falls back to a rolling
  heuristic with a certified LP gap. SCIP or HiGHS stay offline oracles only.
- **DESIGN (mining §15).** Plan churn between successive plans and schedules is a KPI.

### 26.9 Surrogates and phantom optima (C127; FE-24)

- **DESIGN (minted G-PLAN-SURR).** Any learned, hybrid or calibrated-down model enters a scored planning path only
  after it recovers known optima on decision-oriented benchmarks: ORC-13, ORC-14, the B3 toy, and seeded LP-optimal
  versus naive plans on the M1 battery. Fit metrics alone do not pass. The same gate applies to M6 calibrate-down.

### 26.10 Worked example: ORC-14 with a three-gap certificate

**ORC-14** is the MO-book refinery LP (Postek et al. 2025, after Seborg Ex. 19.3). Units are [U] until locked (B3),
so the money below is in the fixture's own units.

**Data.**
- Crude 1: up to 28,000 at cost 72 + 1.5; yields gasoline/kerosine/fuel oil/residual 80/5/10/5%.
- Crude 2: up to 15,000 at 45 + 3; yields 44/10/36/10%.
- Product caps: 24,000/2,000/6,000/2,500. Prices: 108/72/63/30.

**Derivation.**
- Margins: c₁ = 0.8·108 + 0.05·72 + 0.1·63 + 0.05·30 − 73.5 = 24.3 and c₂ = 47.52 + 7.2 + 22.68 + 3 − 48 = 32.4.
- The gasoline and kerosine caps bind. From the kerosine cap, x₁ = 40,000 − 2x₂. Then
  0.8(40,000 − 2x₂) + 0.44x₂ = 24,000, so x₂ = 8,000/1.16 = 6,896.55 and x₁ = 26,206.90.
- The objective is 860,275.86 (ORC-14 ✓).
- Duals: 0.8y_g + 0.05y_k = 24.3 and 0.44y_g + 0.1y_k = 32.4 give y_g = 405/29 = 13.966 and y_k = 7,614/29 = 262.55
  (ORC-14: 14.0 and 262.6 ✓).

**Checker run (DESIGN; numbers computed exactly).**

| Step | Input | Result |
|---|---|---|
| Primal, as rounded by the solver | x = (26,206.9, 6,896.6) | gasoline 24,000.024 > 24,000 and kerosine 2,000.005 > 2,000 (residual 2,000.005 is inside its 2,500 cap): refused as is |
| Repaired primal (round down 0.1) | x = (26,206.8, 6,896.5) | rows 23,999.90 / 1,999.99 / 5,103.42 / 1,999.99, all within caps, checked exactly as the canonical feasible witness (step 3); z = 860,271.84 |
| Decimal dual fixture | y = (13.96551, 262.55172) | reduced costs r = c − Aᵀy = (6.0e-6, 3.6e-6), both positive: not dual-feasible, and no repair is needed |
| Repair-free bound (C0, step 2) | bᵀy + 28,000·6.0e-6 + 15,000·3.6e-6 | 860,275.68 + 0.168 + 0.054 = 860,275.902: certified upper bound for the exact decimal fixture |
| Optimization gap | 860,275.902 − 860,271.84 | 4.062 (≈ 0.000472%) ≤ the 0.05% tolerance (B3); the exact optimum is 860,275.8620689656 (R3-cod_1-23 retires the "outward repair" row, a step R1-agy_1-08 had already struck from step 2) |
| Duals rounded for display | y = (14.0, 262.6) | dual-feasible (24.33 ≥ 24.3; 32.42 ≥ 32.4) but the bound is 861,200, a 0.108% gap: display rounding must never feed the bound |
| Sampling gap | deterministic LP | `saa: None` |
| Calibration gap | textbook yields | `Uncalibrated`, so the card shows the plan as model-conditional |

### 26.11 Conformance matrix (G-SUB-OPT, alias G-OPT)

- **TARGET (B3).** The M1 matrix has 100 cases: 25 small oracles, 25 degenerate, ill-scaled or infeasible cases, and
  50 synthetic cases. Equality-heavy fixtures are added: a 50-row yield LP, Haverly and MO-book. The pass mark is
  100/100 correct admissibility, stated per class. R3-cod_1-20 adds the toleranced-primal fixture of §26.6 step 3
  (max 10⁶x, x = 0, 0 ≤ x ≤ 1, x = 10⁻⁶ at a 10⁻⁶ row tolerance): it must report an open gap, never a negative or
  closed one.
- **DESIGN (G-SUB-OPT arms added by EDR PH-17, PH-18, PH-24 and PH-25; canonical row in §66).**
  - *Information (PH-17):* two scenarios with identical observation histories must take identical actions until the
    histories diverge; a purchased test opens its branch only from result release; the day-1 blend TOY of §26.2 must
    value 0, not 50 k$. *Planted defect:* a whole-path recourse vector that blends in the low-sulfur scenario only.
  - *Execution (PH-17):* the §26.2 tank TOY's nearest-parcel projection (peak 100.5 kbbl on a 100.0 kbbl shell) must
    fail execution qualification. *Planted defect:* a checker that qualifies the continuous plan without projecting.
  - *Terminal value (PH-18):* terminal inventory beyond outlet capacity cannot keep a positive marginal price (the
    §26.2 TOY values 400, not 750); off-spec stock carries its reblend cost; extending the horizon by one period
    leaves an unchanged action's value within tolerance; the bridge mismatch to §37.3 is reported. *Planted defect:*
    terminal stock priced at its scalar dual.
  - *Bound typing (PH-24):* an SAA interval offered for INV-PLAN-01 must fail to type-check or be refused with 211; a
    bound under a shifted scenario law leaves the gap open; the negative-objective TOY gives +0.01. *Planted defect:*
    the naive (U − L)/L normalization.
  - *Unbounded terms (PH-25):* the three §26.6 step 2 fixtures. *Planted defects:* a checker that takes 0 × ∞ = 0 for a
    nonzero tiny rⱼ, and one that uses an enclosure's midpoint.
  - *Honest control:* the B3 toy oracle (bound 34), Haverly 1/2/3 and a nonanticipative, projected, bridged plan on
    the 50-row yield LP pass every arm.
- **TARGET (B3).** Latency: p95 < 1 s for the medium monthly LP. Objective tolerance: 0.05% or $0.01/bbl of crude
  charge.
- **OPEN-PLAN-01 (new).** B3 and R1 FD-07 place G-SUB-OPT at M1–M2; the meta ladder lists G-OPT at M3. Fail-closed
  default: the M1 matrix gates every scored M1 planning claim, and M3 reruns it with any dual-simplex backend.
- **DESIGN (INT-cc3-5).** Thermo-dependent outputs are C1 one-host plus worker invariance, else FORL-REF-605.
  `fs-thermochem` is capped at `one-host` (DR-X7-8).

### 26.12 Refusals, failure modes and OPEN items

| Code | Use | Exit |
|---|---|---|
| 931 | **DESIGN** `opt_not_converged`: no convergence within budget (B3 `OPT_NOT_CONVERGED`; §60.9) | 3 |
| 932 | **DESIGN** `opt_too_large`: the problem exceeds the declared size cap (B3 `OPT_TOO_LARGE`; §60.9); never truncate. Runtime work-budget exhaustion stays 903 (exit 4) | 3 |
| 933 | **DESIGN** `opt_primal_invalid`: the primal fails the independent per-row check (B3 `OPT_PRIMAL_INVALID`; §60.9). An unverified plan offered as a feasibility witness is refused by Warrant with 405 `feasibility_witness_missing` (exit 7, §43.4). Subcase `execution_projection_missing`: a plan with no executable projection, or whose projection fails the recheck (§26.2; lead ruling at EDR close) | 8 |
| 934 | **DESIGN** `plan_stale`: the plan's anchor state is superseded (B3 `PLAN_STALE`; §60.9); a stored record whose anchor moved after it was read is 502 | 6 |
| 211 | **DESIGN** `optimality_bound_unproved` (`dual_unproved`, `mip_gap_open`, `canonical_feasible_witness_missing`): optimality claimed without a verified bound; raised only when a consumer demands the bound (§60.9) | 3 |

| Failure | Detection | Response |
|---|---|---|
| Solver reports optimal on an infeasible plan (C041 pattern) | step 3 per-row check | **DESIGN** Repair or refuse; never report |
| Degenerate dual read as a price | `degenerate` flag; ranging | **DESIGN** Show the range; score independent of the dual |
| Recursion stalls at a local optimum | ORC-13 from bad starts | **DESIGN** Label the result local; no global claim |
| A surrogate with phantom optima | G-PLAN-SURR | **DESIGN** Bar it from scored paths |
| Recourse acts on information not yet available (EDR PH-17) | `NonanticipativityCertificate` recomputed from `InfoKey` stamps | **DESIGN** Rebuild the tree on §32.3's filtration |
| A continuous plan cannot execute in parcels, batches or event windows (EDR PH-17) | `ExecutionProjection` rechecked exactly | **DESIGN** Refuse with 933 subcase `execution_projection_missing`; report projection loss |
| Terminal stock valued at a scalar dual (EDR PH-18) | `TerminalBridge` mismatch; horizon test | **DESIGN** Piecewise concave value or certified terminal set |
| An SAA interval read as a proof bound (EDR PH-24) | `StatisticalBound` is a separate type; `BoundFrame` comparison | **DESIGN** Gap stays open; 211 if demanded |
| 0 × ∞ evaluated as WHOLE or as zero in the dual bound (EDR PH-25) | symbolic elimination of exact zeros; three fixtures | **DESIGN** No finite certified bound unless the sign is exact |

| ID | Question | Fail-closed default |
|---|---|---|
| OPEN-OWN-17 | Admission of Clarabel | FE-17: scratch/dev only; fallbacks `fsci-opt`, `fmine-lp` |
| DR-05 | Is a dual simplex needed? | Only on a measured miss (FE-18) |
| OPEN-PLAN-01 (new) | When G-SUB-OPT gates | M1 gates scored claims; M3 rerun |
| OPEN-PLAN-02 (new) | Per-row equality tolerances | The declared metering resolution in `ScaleMap`, never looser than 1e-6 relative; a row without one refuses the plan |
| OPEN-PLAN-03 (new) | ORC-14 units | Unit-free fixture; no $/bbl claim from it |

- **DESIGN.** Decision classes served: DC-CRUDE, -SCHED, -BLEND, -TANK, -NOM, -SPOT and -CAT-TA.
- **DESIGN.** Seats served: Planner, Scheduler, CrudeTrader, ProductMarketer and Logistics.
- **DESIGN.** Phases:
  - M0: the spike;
  - M1: `forl-plan`, `forl-opt`, the checker and G-SUB-OPT;
  - M3: SLP/NLP and the conditional simplex;
  - M4: scheduling MILP.

## 27. Tieout: closure, data reconciliation, yield and loss accounting, plan–plant gap attribution

**Tieout** is the codename for `forl-balance` (K, M0: C0 closure audits and the RG0 guard) and `forl-recon` (K, M1:
WLS and bilinear reconciliation, gross-error tests, yield and loss accounting, plan–plant gap attribution and RCN0
parity) (ADR-011). In a refinery, "tie-out" is the monthly work of making the meters, tanks and books agree.

### 27.0 Verdict

| Item | Ruling | Phase | Sources |
|---|---|---|---|
| C0 closure audits | **DESIGN** Element ledgers conserved and defined-species ledgers balanced exactly by Δn = Nξ with A·N = 0 verified independently (FE-35), both in `i128` cumulative; mass derived; integrity faults are never refusals | M0 | ADR-026; FE-01; FE-31; FE-35 |
| Data reconciliation | **DESIGN** RCN1 linear WLS plus bilinear (S, H₂) by Gauss–Newton/SQP; only explicitly conserved extensive states form conservation rows, and every observation, properties included, enters through a typed observation operator (EDR PH-11); covariance from the measurement incidence (EDR PH-12) | M1 | RR6 §8; mining §20 |
| Gross errors | **DESIGN** Global χ², measurement test, GLR; commit gate | M1 | Narasimhan & Mah 1987 [R] |
| Identifiability refusal | **DESIGN** Its own code, FORL-REF-205 | M1 | FE-06 |
| Yield and loss accounting | **DESIGN** Reconcile on mass; volume through the MPMS chain. Physical yield and loss score against the sealed conservation ledger; reconciliation quality scores separately (EDR PH-13) | M1 | RR6 §8.3–8.4 |
| Plan–plant gap attribution | **DESIGN** Five-way `blame_gap` once validated on injected causes (post-season, `EvaluationOnly`); three-way until then; live seats get stale + unshared + residual (R3-cc_A-09) | M1 (3-way; 5-way post-season once G-SG-06 passes, BD-307); M2 (BET-13 ablation) | IW-12; B4 |
| RCN0 parity | **DESIGN** Reproduce the site's own pack; explain every difference | M2-PILOT | B5; meta §4 |
| Lift | **DESIGN** From `fmine-recon@a99a6eccb5` with provenance (**ruled**, OPEN-TIE-01, §27.11; R3-agy_1-15) | M1 | ADR-022; FD-15 |

### 27.1 What a refiner would recognise

- **FACT (RR6 §8.3).** Refineries run monthly hydrocarbon accounting (Sigmafine-style yield accounting). Unit yields
  are reconciled against meters, tank gauges and receipts and shipments.
- **FACT (RR6 §8).** Volume shows a processing gain of about 6%, while mass loss is about 0.2–1%. Reconciling on volume
  therefore hides losses.
- **FACT [R] (RR6 §8).** The sulfur balance closes within ±2–5% in good refineries.
- **DESIGN (amended by EDR PH-13).** Tieout makes this auditable. In the gym, physical yield and loss and their
  economic consequences score against the sealed conservation ledger (truth; §13.3), never against a
  reconciliation. Reconciliation is an estimator whose output depends on the model, the measurements and the chosen
  covariance, so using it as both the task object and the evaluator would be a self-referential reward: an agent
  could improve it by changing assumptions while physical loss stays unchanged, and an honest, better estimate could
  be penalized for moving away from a biased legacy reconciliation. The actor's reconciled yield account is
  therefore an actor-side belief, scored separately for reconciliation quality: proper scores on the reconciled
  quantities against sealed truth, interval calibration, gross-error detection and decision usefulness. Where a
  report needs an evaluator-side accounting procedure, it runs over sealed transfers with a definition fixed by the
  evaluator that no actor edit can change. *Acceptance:* an agent that relabels, reallocates or changes covariance
  without altering physical loss cannot improve the physical-loss reward; an agent that makes a valid measurement
  purchase and corrects a bias improves its inference score before any process action changes loss. In a pilot,
  Tieout reproduces the site's own pack first (RCN0).

### 27.2 C0 closure audits (`forl-balance`)

- **DESIGN (ADR-026; FE-01; FE-35).** Conserved columns are element amounts (µmol, or nmol for traces) and the
  other/ash column. Defined-species amounts (µmol) are balanced exactly but not conserved: a reaction changes them,
  only by Δn = Nξ with integer extents (§13.3, §14.13; EDR PH-03). Attributed lumps balance by their card's
  attribution (§14.13). Mass is derived in `i128` with pinned weights. `IdealVol60` is extensive but not conserved.
- **DESIGN (ADR-026; FE-01; FE-35).** Each node at each step must satisfy Σ in − Σ out − Δholdup − Σ declared sinks = 0
  exactly in every element column, and n_out − n_in − Δholdup − Nξ = 0 exactly in every defined-species column. Atom
  closure is enforced through the stoichiometric matrix: `forl-verify` checks A·N = 0 for every reaction card
  independently of the generator, so element closure follows from the species balance by construction and is still
  checked on its own; a card with A·N ≠ 0 is an integrity fault (102; §60.9 key `reaction_matrix_not_conserving`).
- **DESIGN (FE-31).** Cumulative ledgers are `i128`, because a 200 kb/d site overflows `i64` hydrogen in about 7.24
  years.
- **DESIGN (B1 §6.12).** A non-zero closure is an `IntegrityFault` (101 mass, 102 element). It is never a scored
  refusal and never mixed into a scorecard; it freezes new units until fixed (G-SP-01). The energy residual (103) is
  reported separately and is not C0.
- **DESIGN (FE-11).** `forl-verify` recomputes these checks independently against a trusted scope manifest: first and
  last indices, events, initial state and close witnesses.

### 27.3 Data reconciliation

**Linear WLS (RCN1; DESIGN).** Take measurements y with covariance Σ and constraints Ax = 0.

- Estimate: x̂ = y − ΣAᵀ(AΣAᵀ)⁻¹Ay.
- Posterior covariance: Σ − ΣAᵀ(AΣAᵀ)⁻¹AΣ.
- Unmeasured variables are removed by Crowe's QR projection. Each variable is classified as observable or
  unobservable, and redundant or non-redundant.
- **TARGET (PO-TOUCH-1 analog).** The check is |Ax̂ − b| ≤ 1e-9 relative (`PO_TOUCH_1_RELATIVE_TOLERANCE`).

**Bilinear (DESIGN).** The sulfur balance Σ_k F_k w_{S,k} = 0 includes H₂S to the SRU. The hydrogen balance is
make-up + reformer = consumption + purge + fuel. Both are solved by Gauss–Newton/SQP (`reconcile_bilinear_flow`). The
conserved row is in sulfur (or hydrogen) mass; F and w enter as observations of that state through the observation
operator below (EDR PH-11).

**Rules (DESIGN; mining §20).**
- **Amended by EDR PH-11.** Only explicitly conserved extensive states appear as conservation rows. That does not
  stop an intensive measurement from informing them: every observation, including a sulfur assay, a density, a
  temperature or a pressure, enters through a typed observation operator y = h(x, nuisance) + ε with its own
  uncertainty model, where x is the conserved state (for example sulfur mass flow) and the operator states how the
  measured quantity depends on it (w_S = S/F, so a measured F and a measured w carry their product-error structure and
  shared correlation into the likelihood). Raw measurements and their provenance are kept; reported reconciled grades
  and properties are derived from the posterior state. FORL-REF-114 refuses treating an intensive property as an
  additive conserved column, or using an unsupported property model, not property-informed reconciliation. TOY
  (DER, python3 -I): 50 m³ at 0.80 t/m³ and 0.10 wt% S blended with 50 m³ at 1.00 t/m³ and 2.0 wt% S holds 1.04 t of
  sulfur, 1.1556 wt% of the 90 t blend; a volume-weighted sulfur "balance" gives 1.05 wt% and 0.945 t, 9.1% low, and
  must be refused with 114. *Fixtures:* noisy flow plus sulfur-assay observations reconcile sulfur mass and match a
  known synthetic posterior with correct covariance and coverage; the volume-weighted sulfur equation fails; a
  missing inventory measurement still triggers the observability and redundancy rules (201).
- No plugs: true-ups are measurements. A factor multiplier is refused with FORL-REF-115.
- Inventory decoupling: a balance spanning a tank without a measured inventory change has no redundancy and is refused
  with FORL-REF-201.

### 27.4 Gross-error detection and the commit gate

- **DESIGN (R3-cod_1-12).** Global test: project out unmeasured variables as in RCN1 (§27.3), then whiten the
  independent testable balance restrictions. γ = rᵀV⁺r with V = AΣAᵀ, compared with χ² on df = rank(V), not on the
  row count m: duplicate closure rows and projected unmeasured variables make m differ from the number of independent
  restrictions. A duplicated copy of ORC-24's balance keeps γ = 25/6 = 4.167 on one degree of freedom (> 3.841), and
  still detects at 5%; counting two rows would compare it with 5.991 and miss (DER). Inconsistent exact rows are
  diagnosed separately. Zero testable rank refuses the gross-error certificate with 201
  (`unmeasured_inventory_change`, subcase `zero_testable_redundancy`, §60.9; no finite MDB, and the fix names a typed
  measurement).
- **DESIGN.** Measurement test: z_j = |d_j|/√W_jj, with d = ΣAᵀV⁺r and W = ΣAᵀV⁺AΣ.
- **DESIGN.** GLR (Narasimhan & Mah 1987 [R]) locates a gross error and estimates its size.
- **FACT (code).** The lifted `gross_error.rs` defaults to Šidák multiplicity, with Bonferroni as an option. Mining's
  plan text says Bonferroni. The certificate records which was used (OPEN-TIE-03). Šidák's inequality covers
  two-sided tests on jointly Gaussian z_j under any correlation, so it stays valid for the linear Gaussian
  measurement tests; for GLR, one-sided or non-Gaussian statistics, the certificate uses Bonferroni or a validated
  joint-null cutoff (R3-cod_1-12, narrowed).
- **DESIGN (R3-cod_1-12).** Minimum detectable bias (`analyze_bias_power`) is stated for a **raw meter bias**: with
  independent meter errors, a bias δ on meter j shifts z_j by δ·√W_jj/Σ_jj, so MDB_j = λ_req·Σ_jj/√W_jj, where λ_req
  is the declared test's required noncentrality (z_{1−α/2} + z_{1−β} ≈ 2.80 for a single fixed-look normal test).
  With zero sensitivity (W_jj = 0) the bias is undetectable and no finite MDB is reported, even if the quantity is
  observable. The earlier MDB_j = (z_{1−α/2} + z_{1−β})·σ_r,j used the residual SD directly and rewarded poor
  redundancy: on ORC-24 it gives 4.57, 1.14 and 1.14, while the raw-bias MDB is 6.86 for every meter (DER). A bias
  on an independently inferred scalar, such as §27.10(b)'s loss L, gets its own separately recorded calculation.
  G-M1-RECON adds duplicate-row and zero-redundancy controls.
- **DESIGN (commit gate, `enforce_commit_gate`).** A reconciliation with an unresolved gross error does not commit to
  the ledger. It is refused with FORL-REF-210 (§60.9) and publishes the suspect list.

### 27.5 Identifiability refusal and the value of measurement

- **DESIGN (FE-06; FORL-REF-205 `reconciliation_unidentifiable`, exit 3).** When bias or attribution
  parameters have rank(H) < k, or any |corr| > 0.80, the result is refused. It publishes the determined contrast and a
  measurement VOI (`analyze_identifiability`, `evaluate_measurement_voi`), naming which extra meter or sample would
  resolve it. §24.10(b) is the gym-side twin.
- **DESIGN (EDR PH-09 mirror).** Passing the rank and correlation test is a local result
  (`LocalSensitivityIdentifiable` on the declared neighbourhood, §24.7 step 5). A claim that the bias value itself is
  recovered across the admissible set also needs §24.7 step 6's `EquivalenceClassReport`, and a decision contrast that
  equally compatible values leave unchanged is reported as such.
- **FACT (mining GB-25, a lift fixture).** y = −9.6% ± 1.5% with priors N(0, 5%) gives b_gc = −4.6 ± 3.6 and
  b_mill = +4.6 ± 3.6 at corr 0.92, which is refused. After an audit sets b_mill = 1.0 ± 2.0, b_gc = −7.1 ± 2.2.

### 27.6 Yield and loss accounting

- **FACT (RR6 §8.4).** The MPMS volume chain:
  - GSV = (TOV − FW)·CTSh·CTPL;
  - NSV = GSV·CSW;
  - mass = NSV × ρ60 with air-buoyancy correction;
  - C_TL uses the K₀ table (ORC-26).
- **DESIGN (OPEN-SP-05).** Licensed procedures are user-supplied. FORL ships only the public constants and the
  oracle spot checks.
- **DESIGN.** The monthly yield account works on reconciled mass by unit and by site:
  - yield_k = x̂_k / x̂_feed;
  - loss = x̂_in − x̂_out − Δx̂_inv − Σ metered flare and fuel;
  - the reconciled numbers are stored in a `ReconciliationCertificate`: inputs, parity, balance, posteriors,
    identifiability, forecast scores, attestation `Reviewed { against }` (FORL never signs) and determinism digest.
- **DESIGN (INV-002, mining).** Non-claim flags are always false.
- **DESIGN (IW-07; E081; DR-X4-19).** The giveaway ladder and the lab–analyzer reconciliation desk are a read-only A1
  desk in `forl-recon`. They price octane giveaway as in §24.10(a).

### 27.7 Plan–plant gap attribution (`blame_gap`)

```rust
// forl-recon (K): the data types and the pure Shapley / ordered-chain combiner over branch KPIs (R1-agy_1-09).
// The 2⁵ counterfactual CRN replays run in forl-arena (V), which may link forl-world and forl-truth (INV-OWN-03);
// K-layer forl-recon never runs a world (INV-OWN-02; FE-02). ConstraintPassport lives in forl-unitops (§42.4; IW-12).
pub enum GapCause { StaleConstraint, UnsharedConstraint, ModelError, Execution, Exogenous }
// Each GapCause is a player only with a declared InterventionModel (home §42.6; §60.9 key
// `intervention_model_missing`; EDR GA-09).
pub struct GapAttribution { pub kpi: KpiId, pub season: SeasonId, pub period: PeriodId, pub gap: Money,
                            pub shapley: BTreeMap<GapCause, Interval<Money>>, pub ordered: Vec<(GapCause, Money)>,
                            pub residual: Money, pub fixtures_validated: bool,
                            pub access: AccessClass }   // EvaluationOnly for the five-way split (§34.7)
```

**Algorithm (DESIGN; IW-12; DR-X6-14).**

1. **Five-way split: post-season and `EvaluationOnly` (forl-arena).** After a season or audit period closes,
   forl-arena runs the counterfactual CRN branches that switch each cause on or off. All 2^k coalitions of the declared causes (2⁵ = 32 for the five-way entry point; the worked toy has k = 2) give an
   order-free Shapley split, and a declared-order chain is reported beside it; forl-arena hands the 2^k branch KPIs to
   forl-recon's combiner. Separating `ModelError` from `Exogenous` reads sealed truth, so a five-way request from a
   seat whose season is live is refused with 314 `sealed_truth_access`. Live seats and real sites get only
   actor-visible attributions: the passport audit (stale or unshared passports) and the three-way `PlanCertificate`
   split (step 3; §42.6).
2. If the parts do not sum to the measured gap within C0 money tolerance, the attribution is refused with
   FORL-REF-851 `decomposition_residual`. An unpaired branch is refused with 715.
3. The five-way split ships only after it recovers injected causes on fixtures. Until then `blame_gap` uses B4's
   three-way split (optimization, sampling, calibration; §26.4) (OPEN-TIE-04).

- **HYPOTHESIS (BET-13).** H-000 is measurable through passports and `blame_gap` (C062 VER; C063 PART).

**Worked toy (TOY).** The gap is 100 (money units per period) with two causes. The branch values are v(∅) = 0,
v(stale) = 60, v(model) = 30 and v(stale, model) = 100.
- Shapley: stale = ½(60 − 0) + ½(100 − 30) = 65; model = ½(30) + ½(100 − 60) = 35.
- The declared chain, stale first, gives 60 and 40.
- The 10-unit interaction is split equally by Shapley but goes wholly to the second cause in a chain. This is why
  both splits are shown.

### 27.8 Reconciliation levels and RCN0 parity

| Level | Content | Phase |
|---|---|---|
| RCN0 parity | **DESIGN** Reproduce the site's own pack; every difference explained (feature `rcn0-parity`) | M2-PILOT |
| RCN1 | **DESIGN** Linear WLS plus gross errors | M1 |
| RCN2 | **DESIGN** Hierarchical Bayesian state-space (bias processes over time) | M2+ |
| RCN3 | **DESIGN** Model-integrated (reconciliation inside the unit models) | M6 |

- **TARGET (G-M1-RECON).** Known-answer reconciliation with ≥ 200 replicates. 90% interval coverage must fall in
  [85%, 95%], with power ≥ 0.85 (B5; mining GATE-TOUCH-02). KILL-M1-RECON fires outside [80%, 97%], and M2 then
  leads with LP-gap and DecisionCards.
- **DESIGN (G-M1-RECON arms added by EDR PH-11 and PH-12; canonical row in §66).** *Observation operators (PH-11):*
  flow plus sulfur-assay observations reconcile sulfur mass against a known synthetic posterior with correct
  covariance and coverage; a missing inventory measurement still refuses 201. *Planted defect:* the volume-weighted
  sulfur conservation equation of §27.3, which must be refused with 114. *Shared readings (PH-12):* a 90-day
  sequence aggregated from daily balances and directly from the quarter endpoints gives the same posterior estimate
  and uncertainty under the same observation model; persistent gauge-offset, random-walk-drift and meter-calibration
  fixtures each recover their known covariance. *Planted defect:* the independent-daily construction, whose interval
  (73.6 t/d MDE) disagrees with the endpoint construction (60.81 t/d). *Honest control:* ORC-24 and GB-24 reproduce
  exactly under the observation-operator form.
- **TARGET (M2-PILOT).** On an air-gapped, read-only overlay:
  - G-M2P-PARITY: RCN0 parity, with all deltas explained;
  - G-M2P-FINDING: at least one finding of ≥ $2M/yr or ≥ 0.5%, attested, or an honest null;
  - two pilot nulls fire KILL-M2-OVERLAY.
- **DESIGN (DR-X1-12).** Partial EIA-814 per-site API and sulfur signals are an `InferredFromAggregates` public
  reconciliation test. RGV covers reconciliation and plausibility claims only (FE-11).

### 27.9 The lift from `fmine-recon`, with provenance

| Module | At `7ccdef62` (R1 pin) | At `a99a6ecc` (HEAD) | FORL use |
|---|---|---|---|
| `linear` (WLS, bias-identifiability analysis) | **FACT** present | present | RCN1 |
| `gross_error`, `bilinear`, `stats`, `error` | **FACT** present | present | §27.3–27.4 |
| `bias` (hierarchical) | **FACT** absent | present (BD-152) | RCN2 |
| `identifiability` (rank, nullspace, measurement VOI) | **FACT** absent | present (BD-153) | 205 refusals |
| `certificate` (`ReconciliationCertificate`) | **FACT** absent | present (BD-156) | §27.6 |

- **FACT.** The crate is layer K2, deterministic per ISA and has zero external crates. It depends on `fmine-claim`,
  `-core`, `-evidence`, `-numerics` (LDLᵀ reconciliation) and `-flow` (`FlowGraph`).
- **FACT.** `fmine-numerics` bounds problems at `MAX_OBSERVATIONS = 128` and `MAX_CONSTRAINTS = 64`
  (`reconciliation.rs:28-29`).
- **DESIGN (ADR-022; FD-15).** FORL replaces the numerics and flow dependencies with `fsci-sparse` and `forl-stream`.
  The minted G-TIE-LIFT is a provenance-diff test: the lifted code must reproduce mining's GB-24 and GB-25 exactly
  before any refinery fixture runs.
- **FACT (GB-24).** Trucks 1,000,000 t (σ 3%), mill 960,000 t (σ 1%) and stockpile +25,000 t (σ 15,000 t) give
  r = 15,000 and AΣAᵀ = 1.217 × 10⁹. The reconciled values are trucks 988,909, mill 961,136 and stockpile +27,773, with
  χ² = 0.185.

| Mining code | Meaning | FORL code |
|---|---|---|
| 101 | gross-error commit | 210 |
| 102 | stockpile decoupling | 201 (§60.9; insufficient redundancy) |
| 103 | direct grade | 114 (§60.9) |
| 104 | non-identifiable | 205 (§60.9; FE-06, not 104) |
| 107 | missing definition version | 506 (exit 5) |
| 109 | factor multiplier | 115 (§60.9) |
| 201 | insufficient redundancy | 201 (§60.9) |
| 207 | numerical | 107 |
| 505 | tampered certificate | 505 (exit 8) |

### 27.10 Worked examples

**(a) ORC-24, the splitter oracle (exact).** y = (100, 60, 35), σ = (2, 1, 1) and A = [1, −1, −1].

- r = 5 and V = 4 + 1 + 1 = 6.
- ΣAᵀ = (4, −1, −1), so x̂ = y − (4, −1, −1)·5/6 = (96.667, 60.833, 35.833).
- γ = 25/6 = 4.167 > χ²₁(0.95) = 3.841, so the global test flags a gross error.
- W_jj = (16, 1, 1)/6 and |d| = (3.333, 0.833, 0.833), so z = 2.041 for every measurement.
- **DESIGN.** One constraint with one degree of redundancy cannot say where the error is. The correct output flags it
  and refuses to localize it (210 at commit, with the suspect list equal to all three).

**(b) A site loss balance (TOY σ; arithmetic exact).** Crude charge is 14,000 t/d, about 101 kb/d at SG 0.87
(14,000/0.87 × 6.2898).

| Measurement | Value (t/d) | σ (t/d) | σ basis | Reconciled | Posterior sd |
|---|---|---|---|---|---|
| crude charge (Coriolis) | 14,000 | 35 | 0.25% (RR6 §8.4 band edge, taken as 1σ) | 13,996.1 | 34.7 |
| products incl. metered fuel and flare | 13,500 | 202.5 | 1.5% aggregate (orifice band midpoint) | 13,631.8 | 118.3 |
| Δinventory (gauges) | +300 | 141.4 | √2 × 100 t per reading (TOY) | +364.3 | 116.5 |

1. r = 14,000 − 13,500 − 300 = 200 t/d (1.43% of crude) and V = 62,231.
   - γ = 0.643, p = 0.42: there is no gross error; z = 0.80 for each measurement.
   - The products meter takes most of the adjustment (+131.8) because it is the least precise.
2. Now add an unmeasured loss L. The balance has zero redundancy, so L̂ = 200 ± 249.5 t/d (1.4% ± 1.8% of crude).
   - L is observable but non-redundant, and the gross-error test is refused with 201.
   - The minimum detectable loss on the inferred scalar L (the separate calculation of §27.4, not a raw-meter MDB)
     is 2.80 × 249.5 = 699 t/d (5.0% of crude) per day.
   - Over a 90-day quarter (amended by EDR PH-12) the daily inventory changes share readings: ΔI_t = I_t − I_{t−1},
     so successive changes reuse I_t, their errors have correlation −0.5, and the internal readings telescope,
     leaving only the first and last. With independent daily flow errors the quarter-average variance is
     [90(35² + 202.5²) + 2 × 100²]/90² = 471.71, so σ = 21.72 t/d and the minimum detectable loss is
     2.80 × 21.72 = 60.81 t/d (0.43% of crude). The earlier figure, which treated each day's Δinventory as
     independent, (35² + 202.5² + 2 × 100²)/90, gives σ = 26.30 and 73.6 t/d (0.53%; the text printed 73.7 from the
     rounded 699) (DER, python3 -I). The observation model states whether each day's endpoints are reacquired or
     shared, and the covariance is built from observation ids (§27.11, OPEN-TIE-05). Calibration offsets, drift and
     meter bias can make the true uncertainty larger, so this is not a universal optimism adjustment.
   - Meter bias does not average down, though: a persistent 0.25% crude-meter bias (35 t/d) remains.
3. **DESIGN.** The apparent "1.4% loss" is not a finding. Resolving the 0.2–1% loss band needs custody-grade
   receipt and shipment tickets or a redundant crude meter. The VOI tool names exactly that.

### 27.11 Gates, failure modes and OPEN items

| ID | Statement | Phase |
|---|---|---|
| G-SP-01 | **DESIGN** Conservation on ≥ 10⁵ cases; 0 integrity faults in 1,000 world-years | M0–M1 |
| G-M1-RECON, KILL-M1-RECON | **TARGET** As in §27.8 | M1 |
| G-TIE-LIFT (new) | **DESIGN** GB-24 and GB-25 reproduced exactly; provenance diff recorded | M1 |
| G-M2P-PARITY, G-M2P-FINDING, KILL-M2-OVERLAY | **TARGET** As in §27.8 | M2-PILOT |
| INV-TIE-01 (new; amended by EDR PH-11) | **DESIGN** Only explicitly conserved extensive states appear as conservation rows; every observation, including a property, enters through a typed observation operator y = h(x, nuisance) + ε and its uncertainty model; raw measurements and provenance are kept, and reported properties are derived from the posterior state | M1 |
| INV-TIE-02 (new) | **DESIGN** No plug factors; true-ups are measurements | M1 |

| Failure | Detection | Response |
|---|---|---|
| Correlated meter errors treated as independent | observation-id incidence; residual autocorrelation check; the coverage gate; G-M1-RECON's PH-12 arm | **DESIGN** Build Σ from the measurement incidence: shared readings, calibration offsets, drift and meter bias. A scalar inflation is not used, because it cannot reproduce negative off-diagonals, rank deficiencies or shared nuisance directions; quarterly claims assume bias persists (EDR PH-12) |
| A property reconciled as an additive conserved column (EDR PH-11) | observation-operator typing; the volume-weighted sulfur fixture | **DESIGN** Refuse with 114; the property informs the state through its operator |
| The reconciliation estimate used as the physical-loss reward (EDR PH-13) | scoring reads the sealed ledger; the relabel-and-reweight fixture | **DESIGN** Score physical loss on truth; score reconciliation quality separately |
| A species ledger closes while A·N ≠ 0 (FE-35; EDR PH-03) | `forl-verify` A·N check per card | **DESIGN** Integrity fault 102 (`reaction_matrix_not_conserving`) |
| An unidentifiable bias is reported as a number | rank and correlation check | **DESIGN** Refuse with 205 and publish the contrast |
| Duplicate or projected-out rows inflate the global test's degrees of freedom | df = rank(V) with V⁺; G-M1-RECON duplicate-row control (§27.4) | **DESIGN** Test on the independent restrictions; zero testable rank refuses 201 (subcase `zero_testable_redundancy`) |
| The MDB rewards poor redundancy | raw-bias MDB_j = λ_req·Σ_jj/√W_jj; zero-redundancy control (§27.4) | **DESIGN** No finite MDB at zero sensitivity |
| Volume reconciliation hides mass loss | ORC-39 mass invariant | **DESIGN** Mass first; volume derived |
| The lift drifts from mining | G-TIE-LIFT diff | **DESIGN** Block the release |

| ID | Question | Fail-closed default |
|---|---|---|
| OPEN-TIE-01 (**ruled**: pin moves to `fmine-recon@a99a6ecc`, FD-15) | The pin: `7ccdef62` lacks `bias`, `identifiability` and `certificate` | Ruled: FD-15 pins `fmine-recon@a99a6eccb5`, so `bias`, `identifiability` and `certificate` are lifted with provenance and an upstream-diff test (ADR-022). The pre-ruling default (lift only the modules present at `7ccdef62`; refuse identifiability-dependent outputs with 205) is retired |
| OPEN-TIE-02 (new) | Site-scale reconciliation beyond fmine-numerics' 128 observations and 64 constraints | The lift replaces fmine-numerics with `fsci-sparse` (§27.9), so its 128/64 cap does not carry over: solve site-wide sparse WLS within the job's declared budget; block by unit or area, tied by the C0 ledger, only where a declared budget (for example the full-site identifiability analysis) would be exceeded; refuse over-budget problems with 903, never truncate (R1-agy_1-32) |
| OPEN-TIE-03 (new) | Šidák or Bonferroni | Šidák, as in the lifted code, for two-sided jointly Gaussian measurement tests (valid under any correlation by Šidák's inequality); Bonferroni or a validated joint-null cutoff otherwise (§27.4); recorded in the certificate |
| OPEN-TIE-04 (new) | Five-way `blame_gap` validation | B4's three-way split until injected-cause fixtures pass |
| OPEN-TIE-05 (new; default amended by EDR PH-12) | Meter error covariance | Each measurement carries its observation id; Σ is built from a measurement-incidence or state-space model of shared raw readings, calibration offsets, drift and meter bias, with each day's endpoints declared reacquired or shared. No scalar inflation. A quantity whose covariance lacks the incidence for a shared reading gets no interval claim |
| OPEN-SP-05 | Licensed MPMS procedures | User-supplied; FORL ships no licensed tables |

- **DESIGN.** Decision classes served: DC-DQ, DC-FIN-CLOSE, DC-ENV-REPORT (S and flare balances feed §19 and §30),
  DC-LAB and DC-FCST.
- **DESIGN.** Seats served: Controller, Planner, UnitEngineer and Hse.
- **DESIGN.** Phases:
  - M0: `forl-balance`;
  - M1: `forl-recon` at RCN1 with bilinear balances;
  - M2-PILOT: RCN0 parity;
  - M2+: RCN2;
  - M6: RCN3.

```
DRAFTER NOTES (D6, 06_partIII_d.md, §24–§27)

Contradictions and how they were settled
- Tick vs SimTimeNs: R1 ADR-003 and §4 use `Tick`; ADR-024 makes it `SimTimeNs` (ns). Used SimTimeNs throughout, with
  Tick noted as a retired alias. B1 §6.9 says i64 seconds; DR-14 resolved this to ns.
- Scored atom: R1 §4.10 calls PeriodId "the scored and paired atom"; FE-05 makes it the season. Followed FE-05.
- DesignId: R1 §4.10 includes the seed-tree root commitment; FE-05 excludes seed commitments. Followed FE-05.
- WorldIndex axes: B1 {market, crude_lots, equipment, weather, instruments, demand, carrier} and B6 WorldDraw
  {market, regulatory, counterparty, logistics, macro} were merged into FE-05's axis list.
- G-OPT timing: B3 and R1 FD-07 say M1–M2; the meta ladder lists G-OPT at M3. Raised as OPEN-PLAN-01 with an M1 gate
  default. Used canonical G-SUB-OPT, per R1 §3.4.
- BET-06 falsifier: the meta wording "> 5× the 10–100 ms band" is replaced by FE-18 (median or mean > 100 ms).
- G-M3-SIMPLEX: B5 says ≥ 5× warm-start speedup; B3 says ≥ 2× end to end. Kept both (B3 as the entry bar, B5 as the
  gate).
- Multiplicity: the mining plan text says Bonferroni; the lifted fmine-recon code defaults to Šidák (OPEN-TIE-03).
- fmine-recon pin: at R1's pin 7ccdef62 the bias, identifiability and certificate modules do not exist; they landed in
  a99a6ecc (BD-152/153/156). This is a real gap in ADR-011/FD-15 (OPEN-TIE-01). Needs a lead or D12 ruling. (Ruled: pin
  moves to a99a6ecc, FD-15.)
- fmine-numerics bounds of 128 observations and 64 constraints are far below site scale (OPEN-TIE-02).
- B1 names "priority classes" for same-tick order but never enumerates them. §25.4 proposes nine classes as the
  fail-closed rule (OPEN-CLK-01).
- G-SP-03a internal consistency (derived): 64 hourly 30-day forks in ≤ 5 s on 8 cores needs about 473 refinery-
  years per core-hour, more than the 300 headline. What-if forks therefore default to the Day clock. The lead or D13
  should confirm the intended fork resolution. (Ruled: G-SP-03b on the Day clock, §66.4.)
- Planner DOE and INV-OWN-03 use §24.5 and ADR-010 (§0.8). The planner depends on plan, gym-contract and opt (R1's
  observe edge is dropped, R4-cc_J-01). The trusted world builder publishes the θ_nom DOE across the Actor seam as an
  actor-safe `PlannerDocument` (FE-02 wording).

Departures from the spine
- None structural. Headings are exactly as spine §4, with no PART heading. Used canonical G- forms for B5 GATE-* names
  (G-M1-RECON, G-M2P-*, G-M4-SCHED, G-M3-SIMPLEX, G-M1-ANCHOR-LIFT, G-SP-0n); KILL-* unchanged.

New IDs minted (R1 grammar; area codes SR = Shadow Refinery, CLK = clocks, PLAN = Slate, TIE = Tieout).
PLAN was chosen over SLATE because R1 already uses OPEN-SLATE-01 for the crude revealed-slate test.
- Gates: G-SR-TWIN, G-SR-IDENT, G-CLK-ORDER, G-CLK-AXIS, G-PLAN-SURR, G-TIE-LIFT.
- Invariants: INV-SR-01, INV-CLK-01, INV-CLK-02, INV-PLAN-01, INV-PLAN-02, INV-TIE-01, INV-TIE-02.
- OPEN: OPEN-SR-01..05, OPEN-CLK-01..03, OPEN-PLAN-01..03, OPEN-TIE-01..05.
- Refusal proposals for D12/D13 to settle (FE-06; R1 OPEN-R1-04):
  - 113 gross_error_commit_blocked; 114 direct_property_reconciliation; 115 plug_factor_refused;
  - 116 optimality_bound_unproved; 201 reconciliation_insufficient_redundancy;
  - 205 reconciliation_unidentifiable (FE-06 requires a distinct code);
  - all exit 3;
  - also mapping B3 PLAN_STALE → 502, and use of 851 for a blame_gap residual.
- Types: PlannerDocument, IdentVerdict, GapAttribution, TimeTriad, ClockPeriod, AxisKey, ActorSnapshot,
  AgentVisibleHazards, CertColor (Green/Amber/Red rule is a DESIGN proposal).
- Length: about 1,150 lines against the 900 target; the per-section phase/seat lists and failure tables can be trimmed.

Assumed cross-references
- §8 (NL rules), §10 (forecast ledger), §13–§14 (spine, StreamState, C0), §15 (CVC, assays), §16–§19 (unit cards, L0
  families named in §17), §20 (tankage), §21 (slow states, hazards), §23 (forl-workforce), §28 (market rungs, IMP-1),
  §30, §31, §35 (InfoPurchase, handoffs), §37 (terminal values), §41–§42 (verbs, blame_gap surface), §49, §51
  (archetype compiler), §57–§63 (determinism classes, seal custody), §64–§67 (RG0, RGV, gate and kill registers).
- Unverified items: the ASTM r ≈ 2.8σ_r convention [U]; QDLDL as Clarabel's default [U]; the proportional-hazards form
  [U]; Palacios-Gomez 1982 and Narasimhan & Mah 1987 [R]; Lee 1996 problem dimensions as summarized by RR6 §5.
```
