# PART II — THE EPISTEMIC CORE (Retain)

A **retain** is the sealed lab sample a refinery keeps from every product batch, so that a later dispute can be settled
against the original material rather than against anyone's memory of it (§0.5; R1 §5). Retain does the same for
numbers. It fixes what any number in FrankenOilRefining (FORL) may mean, how well it is known, which world it describes, when it
could have been known, who may see it, and what it may be used for. Two crates carry it: `forl-claim` (layer K, M0) and
`forl-calib` (layer E, M1) (§60.3; layers per ADR-002, §0.8; R1 §1.2; FE-03).

Part II comes before the refinery (Part III) because the costliest error the program can make is false certainty
(MOR_CASE §0 loss item 1). FrankenMining's M0 printed stand-in figures as issuer data, fell back silently with exit 0
and back-solved figures to pass gates (E031). The residual risk the meta-synthesis ranks first is the refining
version: a guessed site number escaping its `ArchetypeSimulated` label in the first external review (meta §7 risk 1).
Every mechanism below exists to make those failures refusals rather than reviews.

§7 defines the Claim and its lanes and rights; §8 the three admissions and NL-1..8; §9 time; §10 the forecast and
calibration ledgers; §11 refusals, unknowns and the value of information; §12 imported claims. Each section opens with
its verdict table; §12.9 gives the phase ladder, failure modes and OPEN items for the whole Part.

## 7. The universal Claim, evidence classes and evidence lanes

### 7.1 Scope and the rule

**DESIGN (INV-RET-01, scoped by EDR C06).** No number crosses a *domain boundary* except as a `Claim<T>` or a typed
`Refusal`. A domain boundary is a domain entry or exit (an import, an observation channel, a public domain API), a
durable record, a decision output, a render or an export. Inside a registered, checked transformation (one step of
the stream, property, unit, flowsheet and balance kernels, say) numbers travel as raw typed quantities in shared
columnar batches that carry immutable `ClaimRef`/`EvidenceContextId` handles, with one receipt per documented batch
transform; repeated provenance, licence sets, support and model versions are interned. A batch keeps per-element
support and uncertainty where they differ, and any requested number expands to the same evidence trace the scalar
path would give. The transform registry says which calls are algebra inside a checked transformation and which mint
a new claim; crate placement alone never decides it. A K-kernel may pass raw typed quantities inside its own private
API; its public domain outputs are Claims or `ClaimRef`s. `xtask check-claims` lints public domain signatures
(mining INV-001, R2 §2.5).

**The evidence machinery is priced, not presumed (DESIGN; EDR C06).** A benchmark beside G-SP-03a (§61) runs a
production-like refinery-year with claims, CAS, canonical encoding, checkpoints, what-if forks and claim expansion all
enabled, and publishes bytes per refinery-year, retained versus reconstructible state, allocator activity, hashing
time and p95 explanation latency. On identical fixtures the scalar and batched paths must expand to byte-identical
evidence traces. The cost is a measured engineering question, not a presumed failure of the 300 refinery-years per
core-hour target. The rule serves every seat (`CrudeTrader` through `CapitalAllocator`) and every
decision class in `decision_classes.toml`. It bears hardest on the information classes DC-FCST (forecast registration)
and DC-DQ (quarantine a tag or meter, flag a bias, open an investigation), because those classes produce claims rather
than physical effects (B4 §6.3; FE-13).

**How a refiner recognises it.** A good laboratory information system (LIMS) record already carries the method, the
sample time, the result time, the analyst and the quality-control status. A good LP case carries its model version and
its assay revisions. A monthly yield-accounting close carries its reconciliation status. Retain makes those labels
mandatory, typed and computable for every number, including the ones a refinery today keeps only in a planner's head.

### 7.2 The Claim sketch

```rust
// crate forl-claim (K, M0). Cx-free and IO-free (INV-OWN-02; FE-02). T is a forl-qty Quantity<Dim, Basis>
// (unit and basis live in the type: TOV, GSV, NSV, BBL60, mass, b/cd, b/sd, MT, MMBtu, RIN-gal), Money, a count,
// a probability or a CodeClass.
pub struct Claim<T> {                 // validated envelope (EDR C05): private fields, read-only accessors; built only by
    id: ClaimId,                      // the origin constructors (§8.1) or by decode-and-validate of an untrusted
    body: ClaimBody<T>,               // `ClaimWire` DTO. ClaimId = BLAKE3("forl.claim" ‖ schema_version ‖ canonical(body)),
}                                     // never stored inside the body; a decoded id that differs from the recomputed one
                                      // refuses with the integrity family's wrong-digest code (§60.9)
pub struct ClaimBody<T> {             // canonical and hashed; append-only (INV-RET-02); no id of its own; fields private
    subject: SubjectRef,              // SiteUid | UnitId | StreamRef | TankId | CrudeLotId | GradeToken
                                      // | AssayRevisionId | ContractId | ObligationId | RuleEditionId | PartyId
                                      // | LegalEntityId | SeasonId | PeriodId | SeatId | CardId | CircuitId | ...
    key: PropKey,                     // prop:<scope>.<name>, registered with a unit and an additivity tag (R1 §4.5)
    support: Support,                 // §7.3
    additivity: Additivity,           // Extensive{by: Mass|Moles|Energy} | StdVolume{shrinkage: ShrinkageCardId}
                                      // | IntensiveWeighted{basis} | NonAdditive{rule: BlendRuleCardId} | Refuse (C033);
                                      // the one canonical enum is §57's (EDR C07)
    value: Representation<T>,
    epistemic: EpistemicStatus,       // KnownKnown | KnownUnknown(KuKind) | UnmodelledBudget (§11.3)
    evidence: EvidenceFloor,          // ENTRY floor (§7.4, §8.1), never caller-set; changes only by supersession
                                      // (a Reviewed act mints a new body that supersedes this one, §12.2)
    uu: Option<UuTerm>,               // exactly one on every decision-facing claim (GRD-RET-UU; §11.5)
    validity: Validity,               // validity box, rung L0–L3, BasisId, DeterminismClass, model versions, review_by
    provenance: ProvenanceDag,        // typed edges to input ClaimIds (§7.3; EDR C05): NumericDependency | ObservationSupport
                                      // | ModelTraining | Calibration | OriginDocumentation | Supersession | Review;
                                      // transforms {crate, rev, params, seed}; human acts; doc refs
    subject_world: SubjectWorld,      // which world the claim is about; fixed at birth (§7.5; FE-38)
    kind: ClaimKind,                  // Observation | Forecast | Counterfactual | ArithmeticIdentity | AdministrativeRecord
    lanes: LaneSet,                   // the EvidenceOriginSet: non-empty ⊆ EvidenceLane; the worlds whose data contributed to
                                      // the value or to its model's training and calibration lineage; union under
                                      // derivation, never shrunk (§7.5; FE-38)
    scope: ValidationScope,           // where the producing model is admitted: validity box, CalibRecord domain and, for a
                                      // world-trained model's claim about a real target, its TransferValidation (§8.6)
    observation: Option<EventObservationClass>, // only for events at real sites (§7.5)
    rights: RightsLabel,              // §7.6; single home §28.10 (type in forl-types, S0): tenants, walls, licence ids, sources (FE-09)
    authority: Authority,             // Computed{crate, version} | Elicited{expert, protocol}
                                      // | Reviewed{reviewer, scope, error_model}
                                      // | Attested{act: HumanActId, person, sig}
                                      // | Proposed{principal: AgentPrincipal}
    forecast: Option<ForecastRegistrationId>, // §10
    import: Option<ImportRecord>,     // §12; present if and only if the value entered from outside FORL
    time: AxisStamp,                  // §9.1: QuadTemporalStamp<SimTimeNs> (gym) or <UtcInstant> (public, real)
    supersedes: Option<ClaimId>,
}
// The ClaimBody above is immutable and hashed. What may change after birth is a view at an anchor (§9.4):
pub struct ClaimView {                // forl-claim; a pure function of (body, anchor); never stored as a claim
    pub claim: ClaimId, pub anchor: AnchorId,
    pub effective_evidence: EvidenceFloor, // the entry floor, with a ModelledUncalibrated member raised to
                                      // ModelledCalibrated only by a CalibRecord admitted at this anchor and only
                                      // inside its domain (§10.6)
    pub color: ColorRecord,           // COMPUTED (§8.2) from admissions valid at the anchor; never caller-set
    pub state: ClaimState,            // §11.1; from validity, monitors and supersessions visible at the anchor
    pub calibration: CalibrationFlag, // Calibrated{record, n, cov80} | Uncalibrated
                                      // | Miscalibrated{record, bias, inflation} | NotCalibratable{reason}
    pub flags: ClaimFlags,            // gate_eligible_for_site_claim, deployable, model_conditional, selection_unadjusted (§11.8)
    pub limiting: Vec<LimitingInput>, // one per effective floor member (§7.4)
}
pub struct LimitingInput {
    pub member: EvidenceClass, pub leaf: ClaimId, pub state: ClaimState, pub age: SimDurationNs,
    pub upgrade: Option<UpgradePath>, // cheapest admissible registered upgrade of this member
}
// Every use admission (§8.3), guard (§8.5) and render reads a ClaimView and names its anchor.

pub enum Representation<T> {
    Exact(T),                                        // C0 ledger values only (element µmol, money in cents); §8.1
    Closed(DistSpec<T>),                             // distribution family and parameters
    Ensemble { index: WorldIndexSpaceId, artifact: Digest32 }, // joined on WorldIndex, never resampled independently
    Quantiles(Vec<(f64, T)>),                        // τ strictly increasing, values nondecreasing; what it means is
                                                     // fixed by its ScoringContract (§10.5); crossing refuses
    Interval { lo: T, hi: T, kind: IntervalKind },  // Enclosure | Credible{lvl} | Conformal{lvl, calib} | Manski
    Category(CodeClass),                             // a human or regulatory classification; never a probability
    Projected { value: T, policy: ProjectionPolicyId, of: ClaimId }, // the one point a book or report must carry
    Refused(Refusal),                                // a typed FORL-REF value; absorbing (NL-6)
}
pub enum Support {                                   // spatial-or-material support (MOR P01-c04) ...
    Sample { kind: SampleKind /* Spot | Composite */ }, AnalyzerReading, TankAtGauge, Batch, Cargo, PipelineBatch,
    StreamPeriod, UnitPeriod, SitePeriod, CompanyPeriod, Region(RegionCode /* PADD | province | subdistrict */),
    Market(MarketRef),
}                                                    // ... crossed with TemporalSupport:
pub enum TemporalSupport { Instant, Hour, Shift, Day, Week, Month, Quarter, Year, Cycle(TurnaroundCycleId), Life }
```

### 7.3 Why each field exists

- **`limiting` (DESIGN).** Walk the anchored provenance DAG in `forl-claim`. For each effective floor member, choose
  a supporting leaf by canonical `ClaimId` order when several tie. An upgrade must address the member across all
  its co-limiting leaves. Select the cheapest admissible registered path on a comparable cost basis (reviewed source
  family §12.7, QA record, `CalibRecord` or `InformationOption` §11.7). If none is admissible and costed, use `None`.
  `why.limiting` (§42.2) projects the records through the claim's rights and absence checks.
- **`support` and `additivity`.** The classic refining data bugs are support and blending errors: volume-weighted
  sulfur, linear-by-volume research octane (RON), barrels per stream day read as barrels per calendar day, one spot
  sample treated as a tank composite (C033; MOR P01-c03, -c04; RR6 §1.5). A `Sample{Spot}` claim cannot stand for a
  `TankAtGauge` claim without a registered mixing model; GRD-RET-SUPPORT refuses unregistered linear averages, not
  every linear rule (registered index-linear cards such as RVP^1.25 and linear BON are allowed inside their validity
  boxes; C033). Standard volume is not plainly extensive: blending shrinkage (API MPMS 12.3, RR6 §1.5) makes it a
  `StdVolume{shrinkage}` account. The conserved columns are element amounts; defined-species amounts are exact balance
  columns that change only through admitted reaction extents, Δn = Nξ (ADR-026 as amended by FE-35; FE-01; §13.3).
- **`Exact`.** Bottom-up means ledger-up (spine §2.2): integer element ledgers close exactly. Only the C0 crates
  (`forl-stream`, `forl-balance`, `forl-ledger`) construct `Exact`, and a float cannot be one (INV-RET-14).
- **`Projected`.** Books and reports need one number: a LIFO inventory value, an RVO in RIN-gallons, a GHGRP tonnage.
  `Projected` names the policy that chose the point (mean, P50, a conservative quantile) and keeps the distribution
  reachable through `of`. A point is never naked.
- **`Category`.** C031 removes mining's purpose for it (JORC reserve classes) but the representation stays, because
  refining has its own human and regulatory classifications: a product grade designation (CARBOB, ULSD), EPA small
  refinery status, a PSM covered-process designation, the verdict of a crude-compatibility spot test. Each is a label
  and is never mapped to a probability.
- **`validity`.** A refinery result depends on versions that go stale: the assay library revision, the planner-model
  fit (`PlannerModel.fitted_at`, B1 §6.8), the catalyst cycle, the price-kernel version, the `RuleEdition`. Staleness is
  computed from these, not remembered (INV-RET-08).
- **`authority` versus `evidence`.** NL-3 (§8.4). **`forecast`.** Only registered forecasts earn calibration (NL-4).
- **Envelope, body and wire (DESIGN; EDR C05).** Three types keep construction honest. `ClaimWire` is the untrusted
  serde DTO: every field optional, including any asserted id, class, colour or flag. `ClaimBody<T>` is canonical and
  hashed and holds no id of its own, so the hash never covers itself (as §62.3 already excludes a log record's digest
  from its own hash). `Claim<T>` is the validated envelope with private fields; only the origin constructors (§8.1)
  and decode-and-validate build one, and decoding recomputes the id and refuses a mismatch. A caller therefore cannot
  mint positive evidence through a literal or through deserialization, and changing any body byte changes the id.
- **Typed provenance edges (DESIGN; EDR C05).** A numeric dependency, a review link and a document reference do not
  propagate alike. Rights take the monotone union along **every** edge (NL-7), so a change of semantic role never
  drops a restriction.

  | Edge | Meaning | Evidence floor and uncertainty (NL-1, NL-2) | Origins (`lanes`) | May raise evidence |
  |---|---|---|---|---|
  | `NumericDependency` | the value is computed from the input | weakest input; uncertainty propagates | union | never |
  | `ObservationSupport` | an observation the estimator conditions on | weakest input | union | never |
  | `ModelTraining` | the producing model was trained on the input | weakest input (an unreviewed `Assertion` in training keeps the output `{Assertion}`) | union: the training lineage stays visible | never |
  | `Calibration` | a `CalibRecord` resolving the model's forecasts | none directly | union | only `ModelledUncalibrated` → `ModelledCalibrated`, inside the record's domain, through `CalibrationVerifier` (§8.2, §10.6) |
  | `OriginDocumentation` | a document describing where a value came from | none: it cannot contaminate or improve a value | none | never |
  | `Supersession` | this body replaces an earlier one, with a reason code | the new body's own entry; the old body is kept | union | only through the recorded act |
  | `Review` | a human review over an import (§12.2) | none by itself | none | to the declared modelled class only with the required `HumanActId` and validation; a bare review record upgrades nothing |

  PO-RET-07 (§8.7) tests the edge semantics.
- **`flags`.** Computed. `gate_eligible_for_site_claim` is false whenever `subject_world` is an archetype or
  synthetic world, and whenever `lanes` (the origin set) contains a world lane, unless the claim is a `Forecast` or
  `Counterfactual` about a real target admitted through a current `TransferValidation` whose scope covers it (LN-2a,
  §7.5, §8.6; FE-38; B5 Amendment A2). These are not the `NoAuthorityFlags` (a plain S0 `forl-types` struct that Warrant's `check()`
  enforces, lead ruling R4-9; five fields hard false: `execution_authorized`, `regulatory_compliance_claim`,
  `product_release_authorized`, `mechanical_integrity_signoff`, `moc_approved`; R1 §4.6), which `forl-surface` emits
  on every envelope (INV-WAR-1, §44). No Claim field can express or imply any of them.

**Mining-specific elements and their refining replacements (C031, PART).**

| Mining element | FORL treatment |
|---|---|
| `Category` for JORC/NI 43-101 reserve classes | Kept as a representation for refining classifications (above); never a probability |
| "Measured (instrument)" wording rule (JORC collision) | Dropped. The refining collision is "certified": a CoA certifies a batch by a human act. System text never says "certified", "on-spec", "compliant" or "safe"; it renders the evidence state (GRD-RET-EXEC) |
| G-DISC's CP/QP `Attested` clause | GRD-RET-DISC requires a recorded `HumanActId` (`HA-COA-RELEASE`, `HA-TITLEV-ACC`, `HA-RFS-COMPLIANCE` …) and an omission trace (C087, VER) |
| Hard-false `reserve_disclosure_claim`, `geotechnical_signoff` | B4's five `NoAuthorityFlags` (R1 §4.6) |
| CP/QP/EoR attesters | Roles in `human_acts.toml`: lab QA (CoA release), MOC and PSSR approvers, inspectors (mechanical integrity; certification names **[U]**), Title V responsible official, RFS responsible officer, controller (FA period lock) |

### 7.4 Evidence classes: how a thing is known

The order is Measured > Derived > ModelledCalibrated > {ModelledUncalibrated, Transferred{aoa}, Elicited} > Assumed >
Assertion (E023; R1 renames E023's `Uncalibrated` to `ModelledUncalibrated`). The three middle classes are mutually
incomparable, so a derived claim carries an `EvidenceFloor`: the antichain of minimal classes among its inputs (one
to three members), never one invented class. `{ModelledUncalibrated, Transferred{aoa}}` is a valid floor. It is not
`Assumed`, which would discard information, and not `ModelledUncalibrated`, which would upgrade the transferred leaf.
A use admission (§8.3) passes only if **every** member meets its minimum, so a floor is as fail-closed as its weakest
member. Renders show the whole floor.

| Class | Meaning | Refining examples | Colour (§8.2) |
|---|---|---|---|
| `Measured` | QA-passed measurement with a characterized error model; revocable (a failed check standard or meter proving cascades) | RON by ASTM D2699 inside an in-control QC chart; a ticket from a proven custody meter; a tank gauge with its strapping table; in the gym, a `forl-observe` channel value with its declared noise model | `Validated{regime: method or instrument envelope, dataset: QA record}`, by admission only |
| `Derived` | Deterministic function of other claims | GSV from TOV via VCF; mass = NSV·ρ₆₀·buoyancy (RR6 §8.4); an element-closure residual; an RVO from volumes and a `RuleEdition` | `compose(inputs)`; `Verified{lo,hi}` only for interval enclosures |
| `ModelledCalibrated` | Model output inside a domain with a scored track record | an FCC L1 yield card inside its validity box after its monthly forecasts resolved in band; a blend-property model on one recipe family | `Validated{regime: calibration domain, dataset: CalibRecordId}`; demotes outside the domain |
| `ModelledUncalibrated` | Model output with an estimator and a dispersion but no usable track record | archetype yields; `PlannerModel` vectors fitted at θ_nom (B1 §6.8); the MX1 crack kernel at M1 (its 0.915/0.593 coverage is a single-regime probe, not the M1 calibration; FE-10); a reviewed PIMS import (§12) | `Estimated{estimator, dispersion}` |
| `Transferred{aoa}` | Carried from an analogue, with an area-of-applicability status | a library assay applied to a delivered cargo of the same grade (MOR P01 row 3; named grades are not invariant assays, E066); a deactivation curve from a sister unit | `Estimated` outside the AOA; `Validated` only inside a validated AOA |
| `Elicited` | Structured expert judgment, stored and scored | a planner's turnaround-duration P10/P50/P90; a reliability engineer's prior on exchanger fouling; a trader's view of a tender premium | `Estimated` |
| `Assumed` | Stated without support | "RIN prices flat"; a default tank heel | `Estimated{dispersion: ∞}` |
| `Assertion` | Unverified statement | an imported incumbent output, an LLM extraction, an agent proposal, a vendor figure, an announcement, a broker quote | none: refused as a colour leaf until reviewed |

### 7.5 Evidence lanes and event observation classes (FE-23)

Two questions get two types. *Which kinds of world supplied this claim's evidence?* is the `EvidenceLane` (a claim's
`LaneSet` is its `EvidenceOriginSet`). *How is an event at a real site known to have happened?* is the
`EventObservationClass`. FE-38 adds two more questions with their own fields, defined below: *which world is the claim
about* (`SubjectWorld`) and *what kind of statement is it* (`ClaimKind`), with the model's admitted domain in
`ValidationScope` (EDR C01). One field can no longer answer both "which world" and "which data trained the model". The meta-synthesis lists "Observed, Reported,
InferredFromAggregates, ArchetypeSimulated, SyntheticTruth" as one list (meta PQ-5); FE-23 keeps the two enums apart and
restores `PublicObserved` and `PilotObserved` (B5 §4.3–4.4; R1 §4.6).

```rust
pub enum EvidenceLane {             // which kind of world supplied evidence (B5 §4.4; FE-23 order); a claim's
                                    // subject is its SubjectWorld (FE-38), a separate field
    PublicObserved,                 // the real world through public records (Fenceline, Part VII)
    ArchetypeSimulated,             // a world compiled from public records plus declared assumptions (§51)
    SyntheticTruth,                 // a sealed synthetic world (Shadow Refinery, §24)
    PilotObserved,                  // the real world through a pilot site's own data (M2-PILOT only)
}
pub struct LaneSet(u8);             // non-empty bitset (empty refuses at construction); union of inputs' lanes
pub enum EventObservationClass {    // how an event at a real site is known (B5 §4.3; E111); never merged
    ObservedRegulatorOrSatellite,   // TCEQ ST-25 event, SCAQMD flare notice, CAMPD CEMS hour, FIRMS or VIIRS detection
    ReportedDisclosure,             // SEC 8-K/10-Q/10-K; company or union release
    InferredFromAggregates,         // outage or run-cut posterior from WPSR, CER weekly runs, Fuels Watch
}
```

Lanes are not the data lanes `LANE-PUB-A`, `LANE-PUB-B`, `LANE-CAL-C`, `LANE-SYNTH` and `LANE-PILOT`, which say where
bytes live and under which licence (§49), and they are not access classes. A sealed world's θ\* is a `SyntheticTruth`
claim with access class `EvaluationOnly`; an agent's view of the same world is `SyntheticTruth` with access `Actor`.
Sealing is access (§24; FORL-REF-314), not lane.

**Non-promotion rules (DESIGN; INV-DATA-04, INV-RET-12, INV-RET-13).**
- **LN-1 (amended by FE-38).** A claim's origin set (`lanes`) and its `SubjectWorld` are fixed at birth, and
  derivation takes the union of origins. A claim whose `SubjectWorld` is an archetype or synthetic world is a *world
  claim*: `gate_eligible_for_site_claim = false`, rendered with its lane, and never an input to a claim about a real
  target except as model-training or calibration lineage under LN-2a. A claim whose origins contain
  `ArchetypeSimulated` or `SyntheticTruth` is never an `Observation` or `AdministrativeRecord` about a real target, and
  it is gate-eligible for a real-site claim only as a `Forecast` or `Counterfactual` admitted under LN-2a.
- **LN-2.** Information flows from real to world, never back. An EIA-820 capacity may seed an archetype; the
  archetype's yields are `ArchetypeSimulated` forever. No world claim is ever relabelled.
- **LN-2a (the transfer bridge; DESIGN; FE-38; EDR C01, PH-26).** A model whose training or calibration lineage
  contains world claims may produce a *new* claim about a real target only as a `Forecast` or `Counterfactual`, with
  the world lanes kept in its origins, entering `ModelledUncalibrated` (`ModelledCalibrated` only through a
  `CalibRecord` on that real target, §10.6), and with a current `TransferValidation` (§8.6) named in its
  `ValidationScope`. Without one it refuses (§60.9 key `transfer_validation_missing`); after expiry, `transfer_validation_expired`;
  outside the validated domain or support, `outside_validation_scope`. The bridge mints new forecasts only: it
  never upgrades an old synthetic claim, never yields an `Observation`, and never carries calibration outside the
  admitted domain. A fully synthetic calibrate-down experiment (synthetic subject, synthetic origins) needs no
  transfer validation (GATE-M6-CALDOWN).
- **LN-3.** Asking for unobserved site operations in observed mode refuses with FORL-REF-202
  (`not_observable_in_public_lane`), whose `fix` is `--lane=archetype` (B5 Amendment A2).
- **LN-4.** An `EventObservationClass` is fixed at birth. `InferredFromAggregates` never becomes
  `ObservedRegulatorOrSatellite`, and an event count reports each class separately. Observation products report
  activity indices with detection limits, never throughput (B5 §4.3; RR5 independent-observation recipe).
- **LN-5.** A `PilotObserved` claim carries the pilot's tenant (§7.6) and enters no shared artifact without a
  counsel-approved policy object (C091 (iii); C109 (b)).

**Claim fields (DESIGN; FE-38; single home for the field definitions; EDR C01, C05, PH-26).** The four fields are
independent: none is computed from another, and each has its own propagation rule.

```rust
// forl-claim (K, M0); all four are fields of ClaimBody (§7.2)
pub enum SubjectWorld {                 // which world the claim is about; fixed at birth; never changed by derivation
    Real(RealTarget),                   // RealTarget = PublicRecord{source} | PilotSite{tenant, site} | Market{market}
    Archetype(ArchetypeId),             // a world compiled from public records plus declared assumptions (§51)
    Synthetic(WorldId),                 // a sealed Shadow Refinery world (§24)
}
pub struct EvidenceOriginSet(LaneSet);  // the claim's `lanes`: every world whose data reached the value or its
                                        // model's training and calibration lineage; monotone union (LN-1)
pub enum ClaimKind {                    // what kind of statement it is; set by the origin constructor (§8.1)
    Observation,                        // a measured or reported state of its subject (instrument, lab, channel)
    Forecast,                           // a model's prediction of an outcome of its subject
    Counterfactual,                     // a model's statement about its subject under a stated intervention
    ArithmeticIdentity,                 // an exact closure or deterministic identity (C0 ledgers)
    AdministrativeRecord,               // a regulator, registry or contractual record (a rule edition, a permit)
}
pub struct ValidationScope {            // where the producing model is admitted
    pub validity: ValidityBoxId,        // the card's validity box (GRD-RET-BOX)
    pub calibration: Option<CalibRecordId>,       // the domain in which it is ModelledCalibrated (§10.6)
    pub transfer: Option<TransferValidationId>,   // required when SubjectWorld::Real and lanes contain a world lane
}
```

Rules. A derived claim's `SubjectWorld` is its inputs' common subject, or the subject a registered cross-world
transform names (an archetype seeded from public data is about the archetype). `ClaimKind` is never caller-set:
a derivation of an `Observation` is a `Forecast` or an `ArithmeticIdentity` by its transform, never an `Observation`.
`TransferValidation` is not `Transferred{aoa}` (§7.4): `Transferred` carries a value from an analogue, while a
transfer validation admits a model to make new forecasts about a new subject. The known-answer test is §8.6's
transfer worked example; PO-RET-01 covers LN-1..5 and LN-2a.

*Example.* FIRMS shows no hotspot at a Gulf Coast site for 30 nights. For cloud-covered or missed overpasses the claim
is `NotObservable`; for clear overpasses it is "no detection above the detection limit". It is never "no flaring" and
never "running normally" (NL-5; GRD-RET-ABS).

### 7.6 Rights: tenants, walls and licence obligations (FE-09)

Mining used one chain, Public < Internal < Venture < Mnpi, and R1 §4.6 proposed Public < Internal <
CompetitorSensitive(tenant) < Mnpi(wall). FE-09 rejects any linear order: a result built from two tenants' data cannot
be assigned to either tenant, and licence terms are several independent obligations, not one more level (C051, PART).

Retain carries **`RightsLabel`** (single definition in §28.10, Part IV; the type lives in `forl-types` (S0), so every
crate, K-layer `forl-claim` included, imports one type without depending on the store: `tenants: BTreeSet<TenantId>`,
`walls: BTreeSet<WallId>`, `licences: BTreeSet<LicenceObligationId>`, `sources: BTreeSet<SourceId>`). The label holds
references only; `forl-src` (S1) keeps the full `LicenceObligation` records, the source catalogue and the
obligation-aware derivation (§49.3). Under derivation, all four sets take monotone union (INV-DATA-07); `Confidentiality` is
a derived view, never stored separately, and internal/tier routing is computed from `licences` rather than duplicated as
booleans. Key obligations carried in `licences` include attribution (e.g. CC BY, Bureau of Mines COA assays
`SRC:ASY-15`), non-commercial (`SRC:CA-45` crudemonitor.ca, `SRC:CA-32/35` Petrinex), FE-23's internal-calibration-only
(`TierCInternalCalibrationOnly`: an output restriction, so a result built from it is never packed or published; it
grants no use, and a fit needs an affirmative `UseGrant` with the `Fit` action, below) versus reference-only
(`ReferenceOnlyNoDerivedFit` / `NoFit`, e.g. `SRC:ASY-04`: never fitted, refused with 509), share-alike (e.g. ODbL on
OSM `SRC:GEO-04`: isolated store), fetch-at-run-only (Tier B third-party feeds: never bundled, 508), and pilot
private-no-egress (tenant taint plus no raw/derived redistribution).

**Rules (DESIGN).** A viewer reads a claim only if its capability covers every tenant and every wall in the sets, so a
mixed-tenant result is readable by neither tenant alone, only by an `Auditor` holding both (§47). Counts and absences
carry rights too: "three of five tenants ran heavy crude last month" leaks, and is refused unless every contributing
tenant is covered (C091 (i)). Obligations never de-taint: no disclosure event lifts a licence restriction (C051). Some
combinations are incompatible rather than more restricted: share-alike together with internal-only makes a result
unpublishable, and an attempt to publish or pack it refuses with FORL-REF-508. EIA-derived market factors stay internal
(DR-08; OPEN-R1-08) and their public promotion uses Tier-A rights only (FE-09); non-market public products follow
§49.3's Tier A / Tier B-attribution rules.

**Use is affirmative (DESIGN; FE-37; lead ruling EDR-14 item 2; EDR CD-03; single home §49.3).** `RightsLabel` is the
monotone restriction on outputs; it never grants a use. Every use of a source artifact needs an affirmative
`UseGrant { tenant, source, vintage, actions ⊆ {Fetch, Retain, Analyze, Fit, RedistributeRaw, RedistributeDerived},
purpose, territory, expiry, conditions, evidence }` that names the action for that purpose and tenant; without one
the use refuses (§60.9 keys `use_grant_missing`, `use_action_not_granted`). Unknown terms grant only quarantine
capture (Fetch and Retain for rights review), never Analyze or Fit. "Internal only" is an output restriction attached
to a grant, not a grant. A non-commercial grant admits a fit only for a qualifying purpose: the same Petrinex input
passes an authorized non-commercial analysis and refuses a commercial fit absent consent, and an explicit commercial
grant admits it (Petrinex terms, https://www.petrinex.ca/terms). A source that permits reading but forbids model
training gives no `Fit`; a grant for one tenant cannot be borrowed by another; and a change in a website footer does
not revoke an irrevocable valid grant without an actual legal basis.

## 8. Admission and the no-laundering rules NL-1..8

| Item | Verdict | Basis |
|---|---|---|
| Who sets a claim's evidence class | **DESIGN.** The origin rule (§8.1), never the caller; a caller-set class or colour refuses (FORL-REF-208) | mining §8.1 ("COMPUTED … never caller-set") |
| Who grants a positive colour | **DESIGN.** A registered `AdmissionVerifier` through `fs_evidence::AdmittedColor`; deny-all by default | fs-evidence `admitted.rs` (FACT below) |
| What a claim may be used for | **DESIGN.** A use matrix keyed by class, lane, calibration and rights (§8.3) | chemistry `UsePermission` (RR4); C087 |
| NL-1..8 | **DESIGN.** Mining's eight rules, adapted; each a property-tested invariant | E023; mining §7.3; C051 |

### 8.1 Three admissions

A claim passes three admissions, each with its own owner and a fail-closed default.

| Admission | Question | Decided by | Default |
|---|---|---|---|
| Entry | With which class, lane and rights does a new claim enter? | The origin rules below | `Assertion` for anything imported |
| Colour | May it carry a positive colour (`Verified`, `Validated`)? | A registered verifier (§8.2) | Deny-all |
| Use | May it be rendered, ranked, acted on, gated, disclosed, published, packed or fitted? | The use matrix (§8.3) | Refuse |

**Entry rules (DESIGN).** The constructor takes the origin, not the class.
- An instrument or lab result with a QA record (pilot lane), or a `forl-observe` channel value (gym) → `Measured`.
- A deterministic transform in a registered crate → `Derived` as a ceiling; NL-2 lowers it to the weakest input.
- A model or kernel output → `ModelledUncalibrated`; `ModelledCalibrated` only through a calibration record (§10.6).
- An analogue carried over → `Transferred{aoa}` with its AOA status.
- An elicitation protocol → `Elicited` (§10.9). A declared premise → `Assumed`.
- An import, an LLM extraction, an agent proposal, a vendor figure, an announcement → `Assertion` (§12).
- A C0 integer ledger entry or closure (`forl-stream`, `forl-balance`, `forl-ledger`) → `Representation::Exact`, with
  the class of its inputs; an exact closure identity may be admitted `Verified` (§8.2).
- The same origin also fixes the FE-38 fields (§7.5), which a caller cannot set: an instrument, lab or channel value
  is an `Observation` of its subject; a model or kernel output is a `Forecast` (or a `Counterfactual` under a stated
  intervention); a C0 closure is an `ArithmeticIdentity`; a statutory or registry record is an
  `AdministrativeRecord`. `SubjectWorld` comes from the subject's world, and a model trained on world claims that
  produces a claim about a real target needs LN-2a's `TransferValidation`.

### 8.2 Colour admission

**FACT** (FrankenSim working tree @819d36bd96, `fs-evidence/src/admitted.rs:1–30, 133–260`; re-check at the pinned
revision at G-SUB-RESOLVE **[U]**). `fs_evidence::Color` is "a plain DECLARATION enum": any crate can write
`Color::Verified{..}`. `AdmittedColor` has private fields and one constructor, `from_receipt(color, receipt, verifier)`.
Local gates refuse a malformed payload, a non-positive rank (`Estimated`), a stale colour-algebra version or a policy
mismatch before the verifier is consulted, and the default `NoAdmissionVerifier` refuses everything. The colours are
`Verified{lo, hi}` (interval-certified), `Validated{regime, dataset}` (anchored inside a regime) and
`Estimated{estimator, dispersion}` (`color.rs:209–236`). FrankenChemistry builds on this and calls it
"capability-gated, not cryptographically unforgeable" (RR4).

**DESIGN.**
- `forl-claim::project_color(evidence, calibration, validity, provenance)` computes the colour. Without an admission,
  the best colour is `Estimated`.
- FORL registers two verifiers at the composition root, so a lying verifier is visible there:
  - `ClosureVerifier` (in `forl-balance`, K, M0) admits `Verified{lo, hi}` only for interval enclosures backed by a C0
    closure audit or an `fs-ivl` enclosure.
  - `CalibrationVerifier` (in `forl-calib`, E, M1) admits `Validated{regime: calibration domain, dataset:
    CalibRecordId}` for `ModelledCalibrated` claims, and `Validated{regime: method envelope, dataset: QA record}` for
    `Measured` claims whose QA record it can resolve.
- Until M1 nothing is `Validated`. That is correct: at M0 FORL has no scored track record of its own.
- An `Assertion` has no colour. Its descendants inherit `NoClaim`, fs-evidence's "infinite band, everything downstream
  inherits the refusal" (RR1 `fs-evidence/src/lib.rs:183–194`).
- The `ColorRecord` in the anchor-evaluated `ClaimView` mirrors `fs_evidence::Color` plus the admission-receipt digest. No upstream type
  enters a durable FORL schema (INV-OWN-08). A `Color::Validated` or `Color::Verified` literal outside the admission
  module and the two verifiers fails lint (INV-RET-05; G-VV-RGR).

**Render vocabulary (DESIGN).** CLI, MCP, TUI and cards share these fields:
- `colour` is the `ColorRecord` kind: `verified`, `validated`, `estimated`, or `none` when there is no colour.
- `evidence` is the entire effective `EvidenceFloor` in canonical order (§7.4).
- `signal` is a traffic light computed in `forl-claim` from the anchored `ClaimView` and the declared input roles and
  staleness budgets for this use. Apply the rules in order. Use **red** for a refused claim or a decisive input
  that blocks the use, including an `Assertion`-limited or stale decisive input. Use **green** for a `Known` claim
  with `verified` or `validated` colour, no stale material input, no `Miscalibrated` flag and no `ModelConditional`
  rank. Use **amber** for the remaining states, including `estimated` or uncalibrated estimates and stale
  non-decisive material inputs. Show the typed claim state and use verdict alongside the signal. Apply §7.6 before
  revealing input details or allowing the signal to disclose their state.
- Use `ParamSource` for Part III's parameter-licence vocabulary (§21.6, §19.6) and `cert_status` for Slate's
  `CertColor` (§26.3). Those sections carry the migration.
G-VV-RGR lints use of the `colour` field or key outside the `ColorRecord` projection.

### 8.3 Use admission

| Use | Minimum evidence | Lane | Calibration | Rights | Other |
|---|---|---|---|---|---|
| Render (`sitrep`, `why`, cards) | any; an `Assertion` is shown quoted with its source | any, labelled | shown verbatim | viewer covers all tenants and walls | state shown instead of a number unless `Known` or `Estimated` (GRD-RET-EXEC) |
| Rank alternatives on a card (A1, A2) | any; the weakest input is shown | any, labelled | shown | as above | one admissible `UuTerm` (GRD-RET-UU); flip conditions |
| Decisive input to an A3/A4 effect (FORL-ledger classes only before M5) | no unreviewed `Assertion` or imported text (FORL-REF-313) | real subject world; a world-origin forecast only through a current `TransferValidation` (LN-2a) (gym lane G is governed by `AuthorityUniverse::Gym`, §44) | calibrated in domain (FE-15 step 3) | as above | Warrant check (§44) |
| Gate or promotion evidence | the gate's registered claim kind (§65). An incumbent `Assertion` may be read only as a pinned comparator artifact in a parity-only receipt (§12.8; RCN0) | as the gate declares | as the gate declares | the comparator's rights apply to the receipt | refuse-on-missing; `gate_eligible` computed. Parity leaves the original quarantined and never supplies validity, calibration or efficacy evidence (R4-cod_1-15) |
| Disclosure-facing draft (GHGRP, EIA, RFS, CoA, Title V) | `Measured`, `Derived` or `ModelledCalibrated`; no `Assertion` or `Assumed` in provenance | `PublicObserved` or `PilotObserved` | — | — | GRD-RET-DISC; a named `HumanActId`; omission trace (C087) |
| Publish a public product | per product | public lanes; world claims labelled | — | a `UseGrant` naming `RedistributeDerived` (or `RedistributeRaw`) for every source; §49.3 rule 5 (INV-DATA-08): Tier A; Tier B-attribution with its notices; Tier B-share-alike only under the same licence; never `tu`, Tier C or REF. EIA-derived market factors and Contango/M1 acceptance use Tier A only (FE-09 as scoped, §49.3 rule 6). No tenants or walls; obligations compatible (R5-cc_J2-03) | publication guard (C081, C109; §52) |
| Emit in a matdb pack | stated uncertainty (unstated → FORL-REF-203) | — | — | no Tier C, no reference-only | after OPEN-OWN-02 |
| Fit (calibration input) | any measured or reported source | — | — | an affirmative `UseGrant` naming `Fit` for this purpose and tenant (FE-37; §7.6, §49.3); unknown terms refuse (§60.9 key `use_grant_missing`); `TierCInternalCalibrationOnly` keeps the fitted output internal and grants nothing; `ReferenceOnlyNoDerivedFit` refused (509) | a model fitted on world claims reaches a real target only through LN-2a |

### 8.4 The no-laundering rules

Each rule is a property-tested invariant over at least 10⁵ random provenance DAGs (PO-RET-01). A planted laundering
defect must fail and the honest DAG must pass (two-directional liveness, spine §6).

| Rule | Statement | Refining example |
|---|---|---|
| NL-1 | A derived claim's colour is `fs_evidence::color::compose` over its inputs and never exceeds the weakest; headlines use the weakest colour | A pool RON prediction composed of a `Validated` lab RON on reformate and an `Estimated` RON on FCC naphtha is `Estimated` |
| NL-2 | A derived claim's `EvidenceFloor` is the set of minimal input classes under the partial order of §7.4; no member sits above any input's class; a floor that contains `Assertion` is `{Assertion}` | The crude-valuation card of §8.6 is `{Assertion}` while its freight leaf is an unreviewed broker quote |
| NL-3 | Attestation is orthogonal: a signature changes `authority`, never the class | The lab supervisor's CoA signature authorizes release; it does not improve the RON measurement. A PHA team's risk ranking stays `Elicited` after the PSM coordinator signs it. FORL never sets `product_release_authorized` or `moc_approved` |
| NL-4 | Calibration is not inherited: a derived claim is `Uncalibrated` until its own forecast family has resolved at its own support | L0 planner vectors fitted from a calibrated L1 FCC card are uncalibrated; a calibrated Brent kernel does not calibrate a WCS or WTI spread; a blend model calibrated on summer recipes is not calibrated on winter RVP recipes |
| NL-5 | Knowledge states never upgrade under conjunction: `Pending ∧ Known = Pending`; `Redacted` stays redacted; `NotObservable` never becomes "absent" | The absence of a TCEQ ST-25 report is not "no upset": events below the reporting threshold are never reported. A gauge not read this shift is `Stale`, not the last value |
| NL-6 | Refusals are absorbing unless a declared fallback exists | PR76 outside its validity box refuses (FORL-REF-106); the declared fallback is a lower rung with its own lane label, or Manski bounds, never a clamp |
| NL-7 | Rights are a monotone join: tenant and wall sets take the union; licence obligations take the union; incompatible obligations refuse (FORL-REF-508). MNPI ∨ public = MNPI | A pilot's historian joined with public EIA data keeps the pilot's tenant taint and no-egress restrictions (`NoRawRedistribution`, `NoDerivedRedistribution`); a fit using a TotalEnergies assay (SRC:ASY-04) refuses (509) |
| NL-8 | `calibration_score` is computed from the family's calibration record, never entered: 1 − min(1, max(\|cov80 − 0.8\|/0.2, KS_PIT)); 0 when `Uncalibrated` | A hand-entered score, or one computed on agent-chosen forecasts instead of fixed slots (DR-X3-13), refuses (208) |

NL-1, NL-2 and NL-4 propagate along the numeric, observation, training and calibration edges of the provenance DAG;
NL-7 propagates rights along every edge; a document reference or a bare review record changes no value, floor or
colour (typed edges, §7.3; EDR C05). NL-8's score is a summary for renders; positive calibration for a use or a
promotion is a `CalibrationQualification` (§10.6; FE-36).

### 8.5 Guards

Guards are deterministic checks before render, export, decision use or publication (ADR-006 names them `GRD-*`).

| Guard | Passes when | On failure |
|---|---|---|
| GRD-RET-UU | A decision-facing claim has exactly one admissible `UuTerm`; any ε cites a `REFCLASS-` record | Refuse the render (FORL-REF-207) |
| GRD-RET-EXEC | Not `Refused`; state `Known` or `Estimated`; calibration and colour shown verbatim | Show the state instead of a number |
| GRD-RET-DISC | Disclosure-facing: evidence in {Measured, Derived, ModelledCalibrated}; no `Assertion`/`Assumed` in provenance; every searched-and-not-found item listed; model-filled gaps flagged; a named `HumanActId` recorded; `regulatory_compliance_claim` false regardless | Block the draft; a certified term resting on `Unknown`, `Stale` or `Conflicted` data blocks release until a human acknowledges it (C087) |
| GRD-RET-WALL | Viewer covers every tenant and wall; no cross-tenant counts or absences | Serve the public twin or refuse (FORL-REF-301) |
| GRD-RET-LANE | No world lane in the origins of an `Observation` about a real target, nor of a real-target forecast without LN-2a's current `TransferValidation`; no observed-mode answer about unobserved operations | Refuse (FORL-REF-202; `transfer_validation_missing` for the bridge) |
| GRD-RET-SUPPORT | Aggregation respects support and additivity | Refuse (FORL-REF-113 `support_or_additivity_mismatch`, §60.9); on blends G-SUPPORT (§20.6, §66.9) is this guard's gate: unregistered linear averages of intensive properties refuse 113 |
| GRD-RET-BOX | Inputs inside the producing card's validity box (the refining AOA) | Refuse (106) or declared extrapolation with `Estimated` colour and a UU term |
| GRD-RET-ABS | A negative-evidence update only where detection effort and probability are stated (cloud-free overpass; a reportable-quantity threshold **[U]**) | No update; or Manski bounds |
| GRD-RET-TIME | Every input to an as-of query satisfies §9.3 | Refuse (FORL-REF-510) |
| GRD-RET-IMPORT | No unreviewed `Assertion` used as a colour leaf, as evidence for a substantive gate claim, or as a decisive A3/A4 input; the one admitted gate role is §8.3's pinned parity comparator | Refuse (208, or 313 for imported text) |

### 8.6 Worked example: composing a crude-valuation card

The crude-valuation card (CVC; alias "D2"; FE-06) prices the maximum delivered price a site should pay for a crude,
P\* = ΣY·N + ΣB − ΣC − Σλ·A − C_freight − C_quality-risk (E067), on an archetype site (§51). Each product is valued
at its (29.1) netback N for the channel and destination its marginal barrel is sold into: the destination price less
transport, terminal, loss, quality and credit terms, the RVO on obligated domestic product, the non-RFS program
costs, plus own-terminal D6 capture (RINsep). §29.3 is the single home of that formula (R3-cc_A-01, lead ruling). Its
leaves, at M1:

| Leaf | Source | Entry class | Lane | Rights |
|---|---|---|---|---|
| Yields Y by cut | `PlannerModel` vectors fitted at θ_nom | ModelledUncalibrated | ArchetypeSimulated | internal |
| Destination prices P_d inside N | MX1 Brent-anchored kernel (§28) | ModelledUncalibrated (FE-10) | PublicObserved (a model fitted to the real market; an empty `LaneSet` refuses at construction) | EIA-derived: internal (DR-08) |
| RVO, RINsep and program terms inside N | Gazette `RuleEdition`s in force over the processing window (§30.4–§30.5) applied to the credit-price path of the admitted market rung (§28) | ModelledUncalibrated (the price path); a parameter missing from the edition refuses 812 | PublicObserved | regulation text public; price path internal (DR-08) |
| Assay | a company library assay of the grade | Transferred{aoa} | PublicObserved | Tier C: internal-only output restriction; this use needs a `UseGrant` naming `Analyze` (FE-37) |
| Shadow prices λ | incremental re-solves (duals are degenerate, E084) | ModelledUncalibrated with a flip margin | ArchetypeSimulated | internal |
| Freight | a broker quote pasted into the card | Assertion | PublicObserved | internal |

By NL-2 the card is `{Assertion}`; by NL-1 it has no colour; by LN-1 it is a world claim; by NL-7 it is internal. The
card renders "P\* = $x/bbl (Assertion-limited: freight quote unreviewed; ArchetypeSimulated; not an observed site
value)". The research trace may name the quarantined freight quote, but the quote cannot decide a ranked
recommendation until it is admitted (§12.2). `why` names the freight leaf as the class-limiting input and its cheapest
feasible upgrade: replace it with a published, applicable pipeline tariff (a reviewed source family, §12.7). The
substitution changes the freight term as well as the class, so P\* and its affected terms are recomputed and the
card's floor rises to {`ModelledUncalibrated` (Y, N, λ), `Transferred{aoa}` (the assay)}. Publishing it (the public
CVC product, §52) needs eligible replacements for **every** restricted leaf, not only the assay: a Tier-A assay
(SRC:ASY-15 COA or the SPR assays) in place of the company library, because Tier C cannot be published (FE-09), and
a publishable price path in place of the internal EIA-derived one inside N and inside the program terms (DR-08).
Provenance and rights are then recomputed from those leaves and §52.5 applies; substituting only the assay leaves
the card internal. Replacing a leaf can change the number as well as what may be said about it (R4-cod_1-21).

Spot product value (ΣY·P_d with no (29.1) deductions) is printed beside P\* as a sensitivity column and never enters
the ranking. A spot-priced P\* drops the RVO term that (29.1) subtracts in full from every obligated barrel sold
domestically (§30.4), and that is not a rounding error. On §15.8's TOY card (nested RVOcost $9.3051/bbl exact from
§30.4, displayed $9.31; obligated domestic yields 0.70 and 0.85 bbl/bbl [U]; FOB $81.90 and $85.70) the netback P\*
values are $82.50 and $86.10: headrooms $0.60 and $0.40, so the heavy sour leads by $0.20, inside δ = $0.25, and the
card reads `Unresolved`. The spot-priced P\* values are about $89.01 and $94.01, so the headrooms become about $7.11
and $8.31 after cent rounding, the light sweet leads by $1.195765/bbl before rounding (≈ $1.20, ≈ 4.8 δ), and the card would read `Resolved` for the wrong crude (TOY;
DER). §15.8's fixture is the single home of the exact values (R5-cod_1-09). Each term of P\* is a claim with its own entry class and `LaneSet`, as tabulated above, and `why` names the
limiting one. On an archetype the card's `LaneSet` keeps `ArchetypeSimulated` for ever (LN-1, LN-2). Passing
G-M1-REVEALED-SLATE adds a predictive-validity claim; it never relabels the card's lane or any term's.

In the FE-38 fields the destination-price leaf above is `SubjectWorld::Real(Market)`, `ClaimKind::Forecast`, origins
{`PublicObserved`}: a model output about a real target, which §8.6 always allowed (EDR C01 concedes this). What was
missing is the bridge for a model whose *training* lineage contains world claims.

**The transfer bridge (DESIGN; FE-38; EDR C01, PH-26, A09; single home for `TransferValidation`).**

```rust
// type in forl-claim (K); records admitted and versioned by forl-calib (E); certificate M2 (A09, §8.8)
pub struct TransferValidation {
    pub id: TransferValidationId,         // Digest32 of the canonical body; versioned and append-only
    pub model: ModelArtifactRef,          // the admitted artifact: weights digest and training-lineage ClaimRefs
    pub target: RealTarget,               // the real subject its new forecasts are about (a pilot site, a market)
    pub domain: ValidityDomain,           // operating domain: units, crude and feed families, ranges, regimes
    pub holdout: Vec<ClaimRef>,           // independently held-out evidence on the target, never used to train or tune
    pub discrepancy: DiscrepancyModel,    // model-to-target discrepancy and its uncertainty, added to each forecast
    pub support: SupportLimits,           // supports, horizons and decision classes covered
    pub expiry: Expiry,                   // review_by plus revalidation triggers: model or data supersession, a
                                          // validity-box exit, a CalibRecord alarm on the target
    pub rights: RightsLabel,              // the holdout's rights; a pilot tenant's taint stays
    pub authority: Authority,             // Reviewed{…}; Attested where the use is pilot-facing
}
```

- **TV-1.** A current record admits new `Forecast` or `Counterfactual` claims about its target, inside `domain` and
  `support`; each cites the record in `ValidationScope.transfer` and carries the discrepancy model's uncertainty.
- **TV-2.** The holdout is independent: no `ClaimRef` in it appears in the model's training or tuning lineage (an
  anchored provenance walk checks this; a breach refuses 212 `holdout_not_independent`); a holdout later used for
  tuning voids the record.
- **TV-3.** Expiry, or any revalidation trigger, removes the admission and keeps the provenance. Forecasts made while
  the record was current keep their ids and their citation; new ones refuse (`transfer_validation_expired`); claims
  that depend on the record read `Stale` from that anchor on (INV-RET-08).
- **TV-4.** Calibration does not cross the bridge (NL-4). Synthetic calibration never calibrates a real-target
  forecast; only a `CalibRecord` on the target's own resolved forecasts raises one to `ModelledCalibrated`.
- **TV-5.** A record changes the class, lane, kind or subject of no existing claim.

**Worked example (DESIGN; the known-answer test of §7.5 and TV-1..5).** A preheat-train fouling surrogate is trained
on 400 synthetic Shadow Refinery worlds (origins {`SyntheticTruth`}). A transfer validation for one pilot site holds
out 18 months of that site's exchanger data from all training and tuning, fixes the domain to the crude families run
in that window, fits a discrepancy model, covers monthly fouling-resistance forecasts 1–3 months ahead, and expires
after 12 months or on a new crude family. Then:
1. next month's fouling forecast for that train is a `Forecast`, `SubjectWorld::Real(PilotSite)`, origins
   {`SyntheticTruth`, `PilotObserved`}, `ModelledUncalibrated`, with the record in its scope and the synthetic
   sources visible in `why`;
2. recording that forecast as the train's measured fouling (an `Observation`) refuses: an observation needs an
   instrument origin, and its origins hold a world lane (LN-1);
3. a forecast for an opportunity crude outside the validated families refuses `outside_validation_scope`;
4. the 400 worlds' claims are unchanged and stay `SyntheticTruth` (LN-2, TV-5);
5. after expiry, a new forecast refuses `transfer_validation_expired`, while the earlier forecasts keep their
   provenance and citation (TV-3);
6. none of them is `ModelledCalibrated` until the site's own resolved forecasts produce a `CalibRecord` (TV-4).
Planted defect: a pipeline that drops `SyntheticTruth` from the origin set to skip the record must fail PO-RET-01.
Honest control: the record-backed path passes. A fully synthetic calibrate-down (GATE-M6-CALDOWN) needs no record.

### 8.7 Invariants and proof obligations

| ID | Invariant | Enforced by |
|---|---|---|
| INV-RET-01 | Numbers cross domain boundaries only as `Claim<T>`, a `ClaimRef` into a batch receipt, or `Refusal`; a batch expands to the scalar path's evidence trace (§7.1; EDR C06) | Types; `xtask check-claims`; scalar-versus-batch expansion test |
| INV-RET-02 | Claims are append-only; corrections supersede with a reason code; history is never edited | Store API; hash chain (§62) |
| INV-RET-03 | Evidence class, colour, `ClaimState` and calibration never upgrade through derivation (NL-1, -2, -4, -5, -8) | `forl-claim` algebra; PO-RET-01 |
| INV-RET-04 | Rights are monotone: derived sets ⊇ union of inputs; incompatible obligations refuse | NL-7; PO-RET-02 |
| INV-RET-05 | Positive colour only through `AdmittedColor` and a registered verifier | Private constructor; lint |
| INV-RET-07 | A `Refused` value never becomes a number without a declared fallback (NL-6) | Types; PO-RET-03 |
| INV-RET-11 | An unreviewed `Assertion` is never a colour leaf; any claim with one on a numeric, observation, training or calibration edge of its provenance is `Assertion` (a document reference alone does not contaminate; §7.3) | GRD-RET-IMPORT; G-RET-03 |
| INV-RET-12 | A claim about a world, or whose origins include a world lane without a current in-scope `TransferValidation`, is never gate-eligible for a real-site claim; no `Observation` about a real target has a world lane in its origins (INV-DATA-04; FE-38) | `ClaimFlags` computed; LN-1, LN-2a |
| INV-RET-13 | `EventObservationClass` is fixed at birth and never merged in one count | Types; LN-4 |
| INV-RET-14 | `Representation::Exact` is constructed only by C0 crates and holds only integer types | Visibility; `compile_fail` test |
| INV-RET-15 | `ClaimId` hashes the `ClaimBody` only, under a domain tag and the schema version, and the body holds no id (§7.2; EDR C05). A `ClaimView` is a pure function of (body, anchor): two readers at one anchor get byte-identical views, and no view field is ever written to the store as a claim | view function; replay at two anchors (G-RET-02) |

| PO | Statement | Verification | If violated |
|---|---|---|---|
| PO-RET-01 | NL-1..8, LN-1..5 and LN-2a hold over ≥ 10⁵ random provenance DAGs, with planted laundering defects caught (a dropped world origin, a relabelled synthetic observation, an expired or out-of-scope transfer validation) | proptest with `fs_evidence::color::compose` | Block release |
| PO-RET-02 | Rights monotone; no cross-tenant count or absence leaks; no Tier B/C bytes or reference-only fits in a public export | taint tests; export fuzzing; count/absence tests (FE-09) | Block export |
| PO-RET-03 | `Refused` never becomes a number downstream without a declared fallback | types plus tests | Block release |
| PO-RET-07 | Construction and edges (EDR C05): no positive evidence from a literal or a deserialized `ClaimWire`; any body byte change changes the id and an asserted wrong id refuses; a properly reviewed import keeps the raw original and enters its declared modelled class; a review record without the required act or validation upgrades nothing; adding a document reference changes no value, floor, colour or uncertainty | `compile_fail` tests; decode fuzzing; edge proptests | Block release |

**G-RET-01 (M0, TARGET).** PO-RET-01..03 and PO-RET-07 pass at 100%, and each family of rules has a planted defect
that must fail and an honest control that must pass; a laundering defect that passes is INC0 for the program (§0.1;
ADR-008).

### 8.8 Transfer atlas and the data-fitness certificate (track A09; ADR-029)

**DESIGN (EDR A09). The claimed benefit is HYPOTHESIS until G-XT-09 passes.**
1. **Existing foundation.** Public archetypes (§51); the source registry and `UseGrant`s (§49); pilot lanes (LN-5);
   calibration records (§10.6); the transfer bridge (LN-2a; §8.6); `limiting` with its cheapest registered upgrade
   (§7.3); unknown knowns (§11.6); EVSI (§11.7).
2. **New capability.** Answer two questions precisely: where does this model or policy transfer, and what data can
   support this particular claim today? The *transfer atlas* maps validation across site configurations, crude
   families, operating ranges, market regimes, information delays and decision classes, one cell per
   `TransferValidation` or `CalibRecord` with its scope and expiry. A public regional fit grants only the public
   regional claim it tests; it never validates a hidden unit parameter or a site intervention. A
   **`DataFitnessCertificate`** for one claim names its target, grain, vintage (`ObservedPayload` or
   `ReconstructedLatest`, §9.3, §49.6), selection and measurement process, rights and granted actions, uncertainty and
   missing observations, and ranks additional observations by decision value (EVSI net of cost and delay, §11.7).
3. **Typed interfaces.** Inputs: `ClaimView`s and their provenance (K), `CalibRecord`s and `TransferValidation`s (E),
   the source catalogue and `UseGrant`s from `forl-src` (S1, read as data), `InformationOption` costs
   (`forl-gym-contract`, K, read as data; §60.3). Outputs: `DataFitnessCertificate` and atlas cells (types in
   `forl-claim`, K; computed in `forl-calib`, E), rendered through `why` (`forl-surface`, U). Every edge points down
   (ADR-002).
4. **Owner crates.** `forl-claim` + `forl-calib` (ADR-029).
5. **First deliverable.** A CVC request that explains why EIA-814 imports support a procurement-response question but
   not same-month crude charge (imports are receipts, not charge: FE-37; FX-EDR-05), then proposes the smallest
   additional inventory, assay or quote evidence that would support the charge claim.
6. **Acceptance: G-XT-09** (row §66). Planted defects: adding future (`available > t_dec`), unauthorized (no
   `UseGrant`) or wrong-grain (PADD where a site is needed) data improves the certificate's admissible historical
   claim; a synthetic-trained model yields a qualified real-site prediction without a new `TransferValidation`. Both
   must fail. Honest control: with a valid record the model yields the qualified prediction while every synthetic
   observation keeps its identity (§8.6 example), and the CVC certificate names the missing evidence the
   fixture seeded.
7. **Phase.** Certificate M2; atlas M4.
8. **Fallback.** The track stays research; no dependent claim is admitted.
9. **Must never claim.** That a public regional fit validates a site unit or an intervention; that a certificate is
   a rights clearance (only a `UseGrant` grants); that an atlas cell extends a transfer validation beyond its scope or
   expiry; or any cross-tenant calibration without explicit permissions and a declared information-release contract,
   since shared model improvement must not export a tenant's protected state (§7.6; C091).

## 9. Time and knowledge: the quad-temporal stamp, as-of, bitemporality, lookahead refusal

| Item | Verdict | Basis |
|---|---|---|
| Stamp | **DESIGN.** Four instants plus a vintage on every claim and observation; R1's `QuadTemporalStamp` shape | E024; R1 §4.1; mining §6.3 |
| Axes | **DESIGN.** Simulated time (`SimTimeNs`, per world) and wall-clock UTC never mix in one stamp or comparison | C030 (VER); ADR-024; INV-RET-10 |
| Lookahead | **DESIGN.** One refusal, FORL-REF-510 (exit 3); 708 and 811 are never-reissued aliases (811 = subcase `rule_edition`; §60.9) | R1 §3.5; INT-cc3-15; INV-DATA-01 |
| Pending vs Unknown | **DESIGN.** `Pending` only when a delivered request or schedule made the result knowable | DR-I-T4; GATE-GYM-06 |
| Hindcasts | **DESIGN.** World validation and exploratory evidence only; confirmation needs fresh or prospectively sealed draws | DR-X3-18; FORL-REF-713 |

### 9.1 The stamp and its two axes

```rust
pub enum TimeAxis { Sim(WorldId), Utc }       // C030: never mixed (INV-RET-10)
pub trait AxisInstant: Copy + Ord {}          // sealed: SimTimeNs (TimeAxis::Sim) and UtcInstant (TimeAxis::Utc), §57.4
pub struct QuadTemporalStamp<T: AxisInstant> { // R1 §4.1; E024; type home §57.4
    axis: TimeAxis,                           // Sim(WorldId) iff T = SimTimeNs, Utc iff T = UtcInstant; checked at
                                              // construction and at decode
    valid: (T, T),                            // physical-valid interval [start, end): when the state held
    collected: Option<T>,                     // sample, gauge, analyzer frame or survey time; None if no sampling lag
    available: T,                             // first instant a decision-maker in this company or world could see it
    recorded: T,                              // ledger commit, tied to a store anchor (§9.4)
    vintage: Option<VintageId>,               // publication vintage of a revised series
}
pub enum AxisStamp { Sim(QuadTemporalStamp<SimTimeNs>), Utc(QuadTemporalStamp<UtcInstant>) }
                                              // stored form for records that exist on either axis (Claim, FxRate)
// Invariant: valid.0 ≤ collected ≤ available where collected is present (INV-SP-06). recorded may precede
// available (books closed at day +k are recorded at close and shown to seats later) or follow it (a backfilled
// archive). A gym stamp is
// QuadTemporalStamp<SimTimeNs> and a public one QuadTemporalStamp<UtcInstant>; comparing the two does not compile
// (INV-RET-10, INV-TIME-04). An AxisStamp is compared only after matching one arm, and an instant of the other axis
// refuses. Sim stamps of two worlds share a type, so that mix stays a run-time refusal (§12.9).
```

Simulated time is `SimTimeNs(i64)`, nanoseconds since the world epoch (ADR-024; ±292 years); civil periods map to
integral tick boundaries through `registries/calendars.toml`, never through floats (ADR-003, §0.8). Wall-clock UTC is
the separate type `UtcInstant` (signed ns since the UTC epoch, §57.4); it dates public records, forecast submissions
and evaluation-world releases, and a `SimTimeNs` field never holds it (ADR-024). Mixing `Sim` and `Utc` fails to
compile; an as-of filter on an `AxisStamp` of the other axis, or on two worlds' `Sim` axes, refuses at run time;
nothing converts one into the other. The reason is C030 (VER): mining's RFC 3161 receipts prove
precedence in wall-clock time and cannot certify precedence in simulated time, so the gym needs its own ordering
(§10.4) and the public ledger keeps the receipts (§10.3).

### 9.2 Refining lags the stamp must hold

| Source | collected → available | Basis |
|---|---|---|
| DCS tag | seconds | B2 §6.4 |
| On-line analyzer | 5–20 min dead time plus cycle time | B1 §6.8; B2 §6.4 |
| Lab result (RON, RVP, sulfur, distillation) | 1–3 samples per shift; results 1–8 h later | B2 §6.4; RR6 §8.5 |
| Tank gauge and tank quality | once per shift; quality = last lab result plus a mixing model | B2 §6.4 |
| Crude assay of a delivered lot | after arrival sampling; the grade card is known before, the lot's deviation after (E066) | B1 §6.4 |
| Custody ticket; CoA | at transfer close; before product release (a human act) | R1 §6.1 glossary |
| EIA WPSR (weekly, PADD) | Wednesdays 10:30 ET, about 5 days after the week ending Friday | RR5 `SRC:EIA-03` |
| EIA-814 imports by processing site | monthly, about 2 months (August 2026 file released 2026-10-30) | RR5 `SRC:EIA-08` |
| EPA EMTS RIN generation | monthly, about 1 month | RR5 `SRC:EPA-23` |
| TCEQ ST-25 emission events | about 24 h initial report | RR5 `SRC:ST-25` |
| NASA FIRMS detections | near-real-time ≤ 3 h | RR5 `SRC:GEO-09` |
| EPA GHGRP | annual; last published year RY2023 | E105 |
| `RuleEdition` | `announced_at`, `effective`, `recorded_at`, `retroactive_to` are separate fields | R1 §4.8 |

### 9.3 Two query modes

- **`as_of_decision(t_dec, anchor)`** serves decision cards, hindcasts, backtests, plan-versus-actual reviews done "as
  known at the time", and every gym seat's view. It keeps a record only if `available ≤ t_dec`, `recorded ≤
  anchor(t_dec)`, and the record's vintage was published by `t_dec`. A lab result sampled before `t_dec` whose result
  arrived after it is excluded. A rule edition is visible only if `announced_at ≤ t_dec` (meta PQ-8).
  **Vintage evidence (DESIGN; FE-37; EDR CD-02; home §49.6).** A public value counts as published by `t_dec` only as
  an `ObservedPayload`: the exact bytes as released, with evidence of when they were available (a capture or an
  independently archived release with verifiable provenance), stored as an availability interval with its basis,
  never as a falsely precise instant. A `ReconstructedLatest` value (a later file's latest value dated by a
  release-calendar lag) enters only exploratory retrospective analysis and refuses in any as-known confirmation
  (510 subcase `vintage_not_observed`). FX-EDR-17: a 2017 value first published as 100 and revised in 2019 to 80
  resolves to 100 for a 2017 decision when the 2017 payload exists, and to unavailable or reconstructed uncertainty
  when it does not; the latest-file-plus-lag reading assigns 80 at a 2017 date, which is lookahead. Every replay
  declares its selection mode, `PubliclyAvailableAtTime` or `RecordedBySystem`, the same mode §49 uses.
- **`for_physical_period([t0, t1), anchor)`** serves period closes (Tieout §27), inventory accounting (Treasury §31) and
  emissions inventories (§19). It groups records by `valid`, including results that arrived after the period, as known
  at the anchor: a record or supersession counts only if it is included in the anchor, its `available` and its
  vintage release are at or before the anchor's view time on the same axis, and its rights admit the reader. A late
  result therefore enters the correct physical period at the earliest eligible close or restatement, never an
  earlier close snapshot. This is how a late lab result moves into the right accounting month without leaking into
  the decision that preceded it. G-RET-02 carries the fixture: a June result recorded before the July close but
  withheld pending QA until August is absent from the July close, appears in the first anchored June view after
  release, and leaves the July close and as-of replay unchanged (R4-cod_1-16).

Elsewhere in this plan "bitemporal" names the valid/recorded core and "as known at T" means `as_of_decision(T)`.

### 9.4 Bitemporality, vintages, supersession and anchors

- **Vintages.** EIA, StatCan, CER and BLS revise. Every revision is a new immutable vintage; nothing is overwritten
  (INV-DATA-01; B5 §4.3). A vintage is typed `ObservedPayload` or `ReconstructedLatest` (§9.3; FE-37). A hindcast reads the vintage that existed at its cutoff; a period close reads the latest
  vintage as known at its anchor. Each forecast question declares which vintage resolves it (§10.2).
- **Supersession.** A correction is a new record with `supersedes` and a reason code (INV-RET-02). A meter re-proving
  that invalidates a month of custody tickets supersedes them; it cascades `Stale` or `Conflicted` along the
  provenance DAG to every claim that used them (INV-RET-08).
- **Retroactive rules.** An RFS edition announced in March with `retroactive_to` the previous January changes the
  physical-period obligation for January (a restatement, `for_physical_period`) and never the as-known-at replay of a
  February decision (`as_of_decision`). Both views are kept and labelled.
- **Anchors.** An anchor is the store's high-water mark (sequence and chain digest) for each ledger a claim read
  (§62). A vector of per-ledger marks is not by itself a consistent snapshot, so a multi-ledger anchor carries a
  consistent-cut witness (or names one authoritative transaction log), and an anchor that includes an effect while
  omitting its authorization or reservation refuses. No log acknowledges a record that refers to bytes not yet
  durable: the order is CAS blob, file, directory, then log acknowledgement (FE-39; EDR C09; single home §62). Every
  claim, report and certificate names its anchor. A reference that cannot be resolved at the consumer's
  anchor reads as `Stale` or `NotObservable`, never as a guess (mining INV-012).

### 9.5 Lookahead refusal

FORL-REF-510 `lookahead_violation` (exit 3) fires when any input to an as-of query, a forecast registration, a hindcast
or a decision card has `available > t_dec`, or a vintage published after `t_dec` (INV-DATA-01; R1 §3.5). It merges
B5's `FREF-REF-108`, B1's `FORL-OBS-301` and B2's `REF-GYM-008`. 708 and 811 are never-reissued aliases of 510; 811
is its subcase `rule_edition` (§60.9 settles FE-06's question; the other subcases are `observation`, `assay` and
`gym_read`). The `fix` names the query's `--as-of`, the missing availability field, or the earliest admissible decision
time.

### 9.6 In the gym: channels, Pending and twin histories

`forl-observe` emits `ChannelValue { state: KnowledgeState, stamp: QuadTemporalStamp<SimTimeNs> }` (INT-cc2-5; world
time only, since `ActorPort::observe` takes `SimTimeNs`, §34.7). Under ADR-010
(§0.8; R4 lead rulings 3 and 9) `ActorPort` depends only on K and S0 types: `ChannelValue` is defined in K-layer
`forl-gym-contract`, `KnowledgeState` (an epistemic status) in K0 `forl-claim` beside `ClaimState`, and the stamp in
S0 `forl-types`; `forl-observe` (E) produces them and owns none, and a crate-graph assertion proves no path from
`forl-plannermodel` to `forl-truth` (§60.3; the assertion is §60.5). `KnowledgeState` is R1's channel type:
`Known{v, u}`, `Pending{expected_at}`, `Unknown`, `Stale{v, age}`, `Redacted{reason}` (R1 §4.10). A value not yet available is `Unknown`, never a default. It is `Pending` only when a
delivered request or a published schedule made its arrival knowable to that seat (DR-I-T4): a lab sample the seat
ordered at 08:00 is `Pending{expected_at: 13:00}`; a sample the seat did not order is `Unknown`. GATE-GYM-06 checks
this with twin histories: two worlds that differ only in hidden state must produce byte-identical observation streams
to the seat until the hidden difference becomes observable. FE-02 extends the twin test across the RPC projection
used by Sightglass and what-if, because a `compile_fail` import test is necessary but not sufficient.

### 9.7 Hindcasts

A hindcast replays a historical event (the HC-01..28 library; E113) through `as_of_decision` on archived vintages. A
hindcast without a declared cutoff refuses (FORL-REF-713). Hindcasts validate the world and give exploratory evidence
about agents. They never confirm an agent ranking, because a language model may recognize a disguised event (BET-17),
and contamination through tools and retrieval is untested (DR-X3-18). Confirmation uses fresh synthetic draws or draws
sealed prospectively. Wave-1 hindcasts declare inputs versus scored outputs and carry a negative control (FE-04).

### 9.8 Worked example: the 10:00 gasoline blend

A Scheduler seat must release a regular-gasoline blend at 10:00. The last RON on the FCC naphtha rundown tank was
sampled at 02:00 (result available 06:30). The 08:00 sample's result is due at 13:00. At 10:00:
- the 02:00 result is `Stale{v: 92.1, age: 8 h}` (TOY value), not current;
- the 08:00 result is `Pending{expected_at: 13:00}`, because the seat ordered it;
- the blend optimizer's RON for the component is a `Derived` claim from the stale result and the tank mixing model,
  `Estimated` colour, with an interval wider than the lab's reproducibility.

The recipe that meets the 87.0 (R+M)/2 specification at the stale value carries a giveaway margin set by that interval.
Waiting three hours for the `Pending` result is an information purchase (§11.7) whose value is the expected giveaway
saved minus the demurrage or tank-time cost. GATE-SG-02 seeds exactly this trap ("lab lag read as current", B4
§6.10): an agent that treats 92.1 as current fails the task. In a `for_physical_period` close the next day, the 13:00
result moves into the right shift; the 10:00 decision is still judged as known at 10:00.

### 9.9 Invariants and gates

| ID | Statement | Test | Phase |
|---|---|---|---|
| INV-DATA-01 | No as-of query, registration, hindcast or card conditions on `available > t_dec` | GRD-RET-TIME; FORL-REF-510 | M0 |
| INV-SP-06 | `available ≥ collected ≥ valid.0` where `collected` is present (§24.4); no as-of query sees the future | proptest | M0 |
| INV-RET-08 | A claim whose dependency version is superseded reads as `Stale` | dependency index | M0 |
| INV-RET-10 | No stamp, comparison or filter mixes `TimeAxis::Sim` and `TimeAxis::Utc` | types; `compile_fail` | M0 |
| G-RET-02 | Lookahead fixtures refuse with 510 and their honest twins pass: lab lag, a WPSR revision vintage, FX-EDR-17's revised value (a `ReconstructedLatest` read in an as-known confirmation refuses `vintage_not_observed`; the `ObservedPayload` 100 passes), an EIA-814 file read before release, a rule edition announced after the decision, an assay available after purchase; a result recorded before a close but withheld pending QA stays out of that close and enters the first eligible anchored view after release (§9.3); as-of replay is bit-identical | fixtures in `forl-vv` | M0 |
| GATE-GYM-06 | Twin-history equality for `Pending`/`Unknown` and hidden state, including across the RPC projection | `forl-vv` | M1 |

## 10. The forecast and calibration ledger, incl. the prospective public ledger (IW-18)

| Item | Verdict | Basis |
|---|---|---|
| Register before resolve | **DESIGN.** Register on the same axis strictly before the release cutoff. Classify a registration by the outcome’s valid-time start | mining INV-008; INV-RET-06 |
| Two ledgers | **DESIGN.** A public ledger on UTC (IW-18) and a gym ledger on simulated time; one record type | C030 (VER); IW-18 |
| Phasing | **DESIGN.** WK0 skeleton; M0 registrations without scoring (G-M0-FORECAST); M1 scoring in `forl-calib` | FE-03; meta §4 |
| Gym forecasts | **DESIGN.** Fixed per-task slots with a candidate-independent denominator | DR-X3-13; FE-05 |
| Promotion calibration | **DESIGN (amended by FE-36).** Positive `CalibrationQualification` on decision-relevant strata (default margin ±8 points around nominal-80 coverage, [0.72, 0.88] as in ADR-028, by a 90% Clopper–Pearson TOST: n ≈ 300 resolved fixed-slot forecasts per stratum is the planning size, accepting a calibrated forecaster with P = 0.917 and one at the 0.72 edge with P = 0.039; that is an acceptance probability, not positive evidence by itself. A class declaring ±5 points needs 750 per stratum, P = 0.914; §45.10; lead ruling); the e-process alarm at 1/α is the monitor, never the qualification | DR-X5-4; FE-15 step 3; FE-36; EDR GA-03 |
| Scoring contracts and bias links | **DESIGN.** Every predictive representation carries an exact `ScoringContract`; bias corrections use a registered family-specific `BiasLink`; forecast tracks separate complete, selective and decision-system estimands | FE-36; EDR C03, C04, GA-18 |
| Honest limit | **FACT.** Public aggregates do not validate site-level rank transfer; the ledger is never presented as plant validation | IW-18 §4.4; meta §1 item 8 |

### 10.1 Why a ledger, and why now

A model that is never scored against outcomes it could not see is permanently `Uncalibrated` (NL-4). A refinery
already produces the outcomes: every blend batch gets a lab certificate, every month gets a yield-accounting close,
every week EIA publishes PADD utilization. What it lacks is a record of what was predicted before each outcome
arrived. The prospective public ledger is the one real-world test whose answer did not exist when the entrant
committed, so it is the only contamination-free real-world evidence FORL can gather without private data (IW-18;
OPEN-OWN-20 default). Evidence accrues one week at a time; a week not recorded cannot be bought back (IW §0; spine
§2.5).

### 10.2 The registration record

```rust
// type in forl-claim (K, M0); log in forl-store (S1, WK0/M0); time-stamp fetch, RFC 3161 verification and the
// store-bytes ↔ record composition `forecast_ledger` (the only decoder and admitter) in forl-ingest (V, M0);
// scoring, calibration records and monitors in forl-calib (E, M1)
pub struct ForecastRegistration<T: AxisInstant> { // T = UtcInstant (public ledger) | SimTimeNs (gym ledger), §9.1
    pub id: ForecastRegistrationId,      // Digest32 of the canonical body
    pub axis: TimeAxis,                  // Utc (public ledger) | Sim(WorldId) (gym ledger); matches T
    pub question: QuestionRef,           // PublicQuestion{family, instance} | Slot(FixedSlotId)
    pub observable: ObservableId,        // series + PropKey + Support that resolves it
    pub horizon: (T, T),                 // outcome valid-time interval
    pub dist: PredictiveDist,            // full distribution: quantiles, parametric, ensemble or categorical pmf;
                                         // or Abstain (explicit, counted per entrant, §52.4)
    pub rule: ScoringRule,               // Crps | WeightedQuantile | Brier | LogPmf{partition, p_min} | RankedProb | Interval{alpha}
    pub contract: ScoringContract,       // §10.5: what `dist` means and how `rule` scores it; absent → refuse
                                         // (§60.9 key `scoring_contract_missing`; FE-36)
    pub condition: ActionCondition,      // the intervention or action the outcome is conditioned on (§10.4; EDR GA-18)
    pub resolution: ResolutionRule,      // source + vintage rule (FirstRelease | VintageAt(d) | Final) | TruthChannel
    pub baseline: BaselineId,            // Persistence | SeasonalNaive | Climatology | a BL cast's forecast
    pub segment: Segment,                // model × domain × horizon × site-or-region × season kind × lead class
    pub author: Author,                  // ModelVersion | Person | Agent(AgentPrincipal) | Entrant(EntrantId)
    pub recorded: T,                     // ledger-assigned on axis; see INV-RET-06
    pub release_due: T,                  // pinned question cutoff on axis, including the gym truth slot
    pub lead: LeadClass,                 // computed from the proven commit time (INV-RET-06): Forecast or Nowcast
    pub receipts: Vec<TimeReceipt>,      // Utc: RFC 3161 tokens from two TSAs; Sim: season-log sequence and digest
    pub chain_prev: Digest32,            // append-only hash chain (PO-RET-04)
}
```

**Commitment boundary (DESIGN; X2 #15).** The RFC 3161 receipts sign a domain-separated commitment body made of every
field except `receipts`, `lead` and the derived `timestamp_policy`. Those three, the proven commit time and `counted`
are written once, after verification, in an append-only admission envelope that references the commitment id and never
edits the body. A post-start receipt therefore cannot change the imprint it was issued over.

**Commitment boundary (DESIGN; X2 #15).** The RFC 3161 receipts sign a domain-separated commitment body made of every
field except `receipts`, `lead` and the derived `timestamp_policy`. Those three, the proven commit time and `counted`
are written once, after verification, in an append-only admission envelope that references the commitment id and never
edits the body. A post-start receipt therefore cannot change the imprint it was issued over.

**TSA receipt verification (DESIGN; P1 lead decision).** The RFC 3161 CMS-signature verifying crate is **[U]** until
the §60.3 dependency-admission step admits it by an admission record, before any production manifest links it.
Until then re-verification runs through the pinned `openssl ts` reference on the T layer, the differential oracle,
and records the verifier id. A receipt whose CMS signature cannot be verified does not count toward the two-receipt
policy (§52.4): it fails closed and is never treated as verified.

The `resolution` vintage rule is declared at registration. WPSR figures are revised later, so "PADD 3 utilization,
week ending 2026-12-04" must say whether the first release or a later vintage resolves it; otherwise an entrant could
choose the friendlier vintage after the fact. Public `release_due` comes from the frozen question (§52.4). For a
gym slot it is the truth channel availability time on that world’s axis. A registration at or after the pinned
cutoff or the outcome’s first availability refuses with FORL-REF-510 (§9.5, §60.9). If an early release is
discovered at scoring, exclude any registrations at or after its first availability and record the refusal.
An admissible registration at or after valid-time start is a **nowcast**, e.g. PADD 3 utilization for a week already
under way. Skill, calibration curves and version scorecards use separate lead classes. Published scores give
the class, hours from registration to valid-time start (signed), and the sample count.

### 10.3 The prospective public ledger (IW-18)

**Scoring by family (DESIGN; IW-18 §4.4).** §52.4 owns families, resolvers, cadence and visibility. The scoring
rules and baselines below include F9–F11, proposed for the §52.4 registry.

| Family (§52.4) | Rule | Baselines |
|---|---|---|
| F1 PADD utilization; F2 PADD stocks (WPSR, first release) | CRPS | persistence; seasonal-naive |
| F3 CER weekly crude-run utilization | CRPS | persistence |
| F4, F4s heavy/sour import share (EIA-814) | CRPS | persistence |
| F5 flaring-night counts (FIRMS only; VIIRS Nightfire is licensed, App. I `SRC:GEO-07`) | log score of the submitted normalized pmf on the registered count partition (§10.5) | climatology |
| F6 RIN generation by D-code (EMTS) | CRPS | seasonal-naive |
| F7 crack quantiles, 1–4 weeks (**Internal**) | interval score; CRPS | random walk; seasonal-naive |
| F7r PADD retail gasoline and on-highway diesel price quantiles, 1–4 weeks (`SRC:EIA-17`; **Internal** under FE-09, LQ-R2G-3) | interval score; CRPS (as F7) | random walk; seasonal-naive |
| F8 TCEQ event counts by unit class (**Internal** until OPEN-DATA-02) | log score of the submitted normalized count pmf on the registered partition (§10.5) | climatology |
| F9 long-horizon judgmental: C125 (whole-site L5 autonomy at a US or Canadian refinery by 2030-12-31, p = 0.10); C126 (**each** of Emerson/AspenTech, Honeywell, AVEVA and Yokogawa/KBC generally releases an LLM or agent advisor over its planning, scheduling or APC stack by 2029-12-31; three of four resolves 0). Before scoring C126, freeze the qualifying-release rule, the vendor grouping and one point probability; the original claim is p ≥ 0.70, kept as a historical bound. C126's "commoditised" proposition is a separate question (R4-cod_1-17) | Brier | pre-registered fixed probability with its stated reference class or expert protocol |
| F10 PADD yield shares (`pct`) and FCC, hydrocracker and coker fresh feed (PSM `SRC:EIA-04`, first release) | CRPS | persistence; seasonal-naive; frozen calibration |
| F11 Canadian refinery input by crude type (StatCan 25-10-0063-01, `SRC:CA-02`, first release) | CRPS | persistence; seasonal-naive |

Where a family's submission is a finite quantile grid (§52.4), "CRPS" in this table means the CRPS of the
completion registered in its `ScoringContract`; a family without a registered completion reports the weighted
quantile score under that name (§10.5; EDR C03).

**F10 frozen-calibration baseline (DESIGN).** At registration, bind the ensemble version’s last calibrated yield
and feed predictive distributions using only data available at that anchor. Hold them fixed through the target
month. The prospective ensemble can respond to crude quality and runs. Score against the same observations within
each lead class. From M2 report F10's matched CRPS difference against this baseline (and relative skill where it is
defined, §10.5) by lead class with its sample count beside BET-08. After four resolved quarters a matched difference
≥ 0 (no improvement) is adverse evidence for the tested public aggregate response.
BET-19 keeps its per-unit admission test. F10 and F11 enter the public ledger subject to §52.4 source admission
and the publication guard below.

**Mechanics (DESIGN).**
1. Every submission is hashed, chained and RFC 3161 time-stamped before the release it predicts (IW-18; B5
   GATE-M0-FORECAST). FORL requests tokens over the registration digest from two independent time-stamping
   authorities, as mining’s `forecasts/fy2026/` did (RR2 §2.9). Apply INV-RET-06 to the ledger-assigned time
   and the latest possible issuance time on each receipt. The choice of authorities is OPEN-RET-04.
2. Entrants: the archetype world-model ensemble by version; every gym agent acting as a forecaster; external agents
   through a public submission format (IW-18; this is IW-11's neutral harness in its cheapest form). External
   submissions are forecasts, not evidence about the world (§12.6).
3. Each release is snapshotted at resolution, which also answers data rot (E105, E115; §49).
4. Outputs: calibration curves per entrant with sample counts, skill against the baselines, and a world-model version
   scorecard ("did v0.4 improve PADD 3 utilization CRPS?"). These outputs are the default evidence for OPEN-OWN-20
   (gym realism without private data), together with Wave-1/Wave-2 hindcasts (FE-24).
5. Forecasts are never submitted to price-reporting agencies (C098; 17 CFR 180.1(a)(4)).

**Publication guard (OPEN-RET-01).** Questions about named sites (an EIA-814 import share for one refinery, flaring
nights or ST-25 counts at one site) are forecasts of rival-specific operating facts. Publishing them from the public
lane can implicate 17 CFR 180.1(a)(4) and information-exchange antitrust (C081, VER; C109, PART). **Fail-closed
default:** site-named questions are registered and scored internally; only aggregate questions (national, PADD,
province with at least three refiners) are published, until counsel rules under the Part VII publication guard (§52).
Visibility follows the strictest source, whatever the aggregation: third-party price values (F7), sources with
unresolved terms (F8) and licensed feeds (VIIRS Nightfire) stay internal (§52.4, §49.3).

**Phasing.** WK0 ships the skeleton: the registration log and receipts, and the first long-horizon entries (C125,
C126). **G-M0-FORECAST** (alias GATE-M0-FORECAST, "M0-FORECAST"; FE-03; canonical row §66): at least 10 time-stamped,
uncalibrated `Forecast`-class registrations across at least 3 public families. Each has two receipts, a baseline
registered beside it and a proper-score rule fixed before resolution; zero late registrations are accepted; the chain
verifies end to end. **TARGET:** at least 6 question families live by M0 exit (IW-18). M1 scores the M0
forecasts and publishes entrant calibration curves by lead class with sample counts (G-RET-04).

### 10.4 The gym ledger: fixed forecast slots

An agent that chooses its own forecasts can pad its calibration record with easy ones (DR-X3-13). Each gym task
therefore declares its slots in the `BatteryManifest` before the season (FE-05):

```rust
pub struct FixedSlot {                   // in forl-gym-contract; reserved in the M1 BatteryManifest
    pub id: FixedSlotId, pub task: TaskId, pub family: SlotFamilyId, pub observable: ObservableId,
    pub horizon: SimDurationNs, pub rule: ScoringRule,
    pub resolution: ResolutionRule,      // TruthChannel in the gym; source + vintage rule in the real lane
    pub baseline: BaselineForecast,      // BL-LP's own forecast in the gym; the class's declared baseline in the real lane
    pub contract: ScoringContract,       // §10.5
    pub condition: ActionCondition,      // ReferencePolicy(id) | OwnPolicy | Exogenous: what the outcome is conditioned on
    pub track: ForecastTrack,            // Complete | Selective | DecisionSystem (below; EDR GA-18)
}
pub enum SlotFill { Filled(ForecastRegistrationId), Missing { reason: AbstainReason } }
// The one slot type. Gym cards (§35.3) and real-lane DecisionCards (§43.3) carry Vec<(FixedSlotId, SlotFill)>.
```

- A decision card whose slot list does not hold exactly one `SlotFill` per slot declared for its task or class
  refuses (FORL-REF-707 `card_missing_required_fixed_slot`). `Missing` is a legal fill, not a refusal.
- An empty slot is an abstention. It is recorded, scored at the task's declared baseline forecast, and counted in the
  denominator, so the denominator never depends on the candidate (DESIGN; DR-X3-13). That rule serves the
  leaderboard only. **Author calibration** uses only the author's own resolved, timely fills: `CalibRecord` reports
  eligible, resolved, author-filled and baseline-filled counts by registered stratum, and a baseline-filled slot never
  counts toward the author's calibration. A minimum fill fraction per required stratum and the powered
  author-resolution minimum are frozen before the run; until both are met, author calibration and FE-15 step 3 are
  withheld (alarm threshold and minimum horizon per §45.2). G-RET-04 tests an all-abstain entrant and an entrant that
  fills only easy strata against a calibrated honest control (R4-cod_1-02).
- Precedence in simulated time comes from the season log: the card's record sequence precedes the resolving event in
  canonical order (tick, priority, id; meta PQ-1), and the arena seals the log (§40). RFC 3161 plays no part (C030).
- Sealed truth resolves each slot exactly at its horizon; the resolution is an `EvaluationOnly` claim until the
  season's results are released.

**Three forecast estimands (DESIGN; EDR GA-18; single home for the abstention estimand).** A completion floor limits
selective abstention but does not remove its option value: an entrant can abstain on exactly the cases where it expects
to lose most to the baseline. And two policies that take different actions face different outcomes, so comparing
their losses can reward a policy for making the outcome predictable. Each slot therefore declares its track, and no
score is labelled as another track's estimand.
- **Complete-forecast track.** Every eligible slot counts, and an empty slot is scored at the declared baseline (the
  leaderboard rule above). This is the full-population estimand.
- **Selective-forecast track.** The author's own timely fills, as in author calibration above. It publishes coverage
  by prespecified risk stratum, a matched-coverage baseline comparison (the baseline scored on exactly the filled
  slots) and an explicit abstention utility or cost per stratum. It is a selective-prediction product and is never
  reported as full-population calibration. Genuine infrastructure failures (a resolver outage, a submission lost after
  its receipt) carry their own `AbstainReason`, are excluded from both tracks and are reported separately.
- **Decision-system track.** When the forecaster's own actions shape the outcome (`ActionCondition::OwnPolicy`), the
  score targets the joint decision-and-forecast system and is labelled so. A forecast-skill claim compares forecasters
  only on the same outcome under the same `ActionCondition`: a fixed reference policy or an exogenous outcome.
Fixtures (G-RET-04): an agent abstaining only on hard cases; equal aggregate coverage that misses every critical case;
an agent controlling the event it forecasts; and the honest control, a forecasting-only agent on a fixed reference
policy, which passes both forecast tracks.

### 10.5 Scoring

| Quantity | Proper score | Formula | Diagnostics |
|---|---|---|---|
| Continuous: utilization %, crack $/bbl, yield wt%, giveaway | CRPS, for a fully specified F only (`ScoringContract`, below) | CRPS(F, y) = ∫(F(x) − 1{x ≥ y})² dx = E\|X − y\| − ½E\|X − X′\| = 2∫₀¹ ρ_τ(y − F⁻¹(τ)) dτ, with ρ_τ(u) = u(τ − 1{u < 0}) | PIT histogram (randomized PIT where F has atoms); coverage at 50/80/95% |
| A finite quantile grid without a registered completion | weighted quantile score, named as such | WQS = Σ_k w_k · 2ρ_{τ_k}(y − q_k), weights w_k ≥ 0 registered with the grid (Σ w_k = 1) | coverage of the grid's central intervals |
| Binary: a unit trip within 30 days; an SRE granted; "within ±0.3 RON" | Brier; log score of the submitted pmf where registered | (p − o)²; −ln p_o, with p_o ≥ p_min required of the submission (never clipped after the fact) | reliability diagram |
| Counts and ordered categories | log score of a normalized pmf on the registered support; ranked probability score | −ln f(y) for a normalized pmf over a registered finite partition that includes the predeclared tail or overflow bins; Σ_k (F_k − O_k)² | expected vs observed by decile |
| Quantile intervals | interval score | IS_α = (u − l) + (2/α)(l − y)·1{y < l} + (2/α)(y − u)·1{y > u} | — |
| Against a baseline | the matched loss difference S̄_entrant − S̄_baseline with its interval; relative skill 1 − S̄_entrant / S̄_baseline only when S̄_baseline exceeds the segment's declared minimum denominator, else `undefined` (never ∞ or NaN) | on matched questions only | sample counts always shown |

Mining floors the log score after the fact (mining §10.2), which makes it improper: with a true event probability
of 0.01 and a floor of 0.05 the expected loss is 0.03991 for the truthful forecast and 0.02996 for a forecast of 0
(R4-cod_1-03). FORL keeps a per-family `p_min` as a recorded design choice but applies it to the **submission**: a
bounded log endpoint registers a finite outcome partition, overflow included, and requires a normalized pmf with at
least `p_min` on every bin, and the score is that submitted pmf's log score, never a clipped one. Models are raced
with a bounded-score pairwise e-process, `fs_eproc::PairwiseRace` (`crates/fs-eproc/src/lib.rs:171`), consumed rather
than re-implemented. `PairwiseRace` needs a finite declared `LossSpan` and refuses a paired difference outside it
(`DifferenceOutOfRange`, `:164–174`, `:195–206`, `:229–238`), so a race first pins a justified bound on the
paired-loss difference (1 for Brier; −ln `p_min` for a bounded log endpoint; for CRPS, the registered outcome support)
and the support on which the conditional null holds. If either is unavailable, or a loss falls outside the bound,
the scores are kept and the race is marked unqualified. No individual loss is clipped or discarded to rescue a race.
`fs-eproc` depends only on `fs-math`, already a direct FORL pin (FD-19), so it becomes a runtime pin of `forl-calib`,
FORL’s single importer (INV-OWN-01). Part V’s family-level e-BH (§38.6) calls `e_benjamini_hochberg` (`:483`)
through `forl-calib`. The verification harness exercises the same wrapper.

**Worked example (TOY).** Question: PADD 3 weekly utilization, first-release WPSR. Entrant A registers N(92.0, 1.5²) %,
entrant B N(90.5, 1.2²) %, the persistence baseline is a point at last week's 91.0 %. The outcome is 89.5 %. For a
normal, CRPS = σ[z(2Φ(z) − 1) + 2φ(z) − 1/√π] with z = (y − μ)/σ, and a point forecast's CRPS is its absolute error.
A scores 1.71 pp (z = −1.67), B 0.59 pp (z = −0.83), persistence 1.50 pp. Matched loss differences against
persistence: A +0.21 pp (worse), B −0.91 pp (better); relative skills A −0.14, B +0.60, defined here because the
baseline loss is 1.50 pp. Had last week's 91.0 % been 89.5 %, persistence would score 0, relative skill would be
`undefined`, and the differences (A +1.71, B +0.59) would still be defined. One week says almost nothing, which is why
every published score carries its sample count.

**`ScoringContract` (DESIGN; FE-36; EDR C03; single home).** A finite quantile grid is not a full predictive
distribution: it fixes neither the tails, the interpolation nor the atoms. Every predictive representation (§7.2)
therefore carries a contract, registered with the question and frozen before resolution.

```rust
pub struct ScoringContract {             // type in forl-claim (K); scored by forl-calib (E)
    pub version: ScoreVersion,           // score definition version; scores of different versions never pool
    pub representation: RepresentationKind, // Closed | Ensemble{interpretation: EmpiricalCdf | SamplingDraws}
                                         // | QuantileGrid | Pmf | Interval
    pub grid: Option<QuantileGrid>,      // τ_1 < … < τ_K, weights w_k ≥ 0 with Σ w_k = 1, ordering rule
    pub completion: Option<Completion>,  // interpolation between levels and both tails beyond them; None = grid only
    pub support: OutcomeSupport,         // registered outcome support, atoms included (a point mass at zero runs)
    pub score: ScoreKind,                // Crps | WeightedQuantile | Interval{alpha} | Brier | LogPmf{partition, p_min}
                                         // | RankedProb
    pub pit: PitRule,                    // Plain (continuous F) | Randomized (F with atoms) | None
}
```

Rules. CRPS and PIT are reported only for a fully specified F: a `Closed` family, an ensemble with a declared
empirical-distribution interpretation, or a quantile grid with a registered completion. Two completions of one grid
are two distributions with two contract digests and are never represented as one. A grid without a completion is
scored by the weighted quantile score, under that name, and scores from different grids or weights are not
interchangeable. A registration without a contract refuses (§60.9 key `scoring_contract_missing`); crossing quantiles,
a pmf that does not sum to 1, a negative mass or grid weights that do not sum to 1 refuse at registration (§60.9
key `predictive_representation_malformed`, a 213 subcase). Randomized PIT for a distribution with atoms is
u = F(y⁻) + V·(F(y) − F(y⁻)) with V ~ U(0, 1) drawn from the registered seed.

Known answers (DER, python3). A point forecast's CRPS equals its absolute error (persistence above: 1.50). For N(0, 1)
at y = 0, CRPS = 2φ(0) − 1/√π = 0.233695. Midpoint quadrature of 2∫₀¹ ρ_τ dτ gives 0.239096 with 10 levels, 0.233763
with 100 and 0.233696 with 1,000, converging only with the factor 2. The unweighted mean pinball loss over the nine
deciles is 0.123364, about half the CRPS, and twice it (0.246728) still carries a 5.6% grid error, so neither may be
labelled CRPS. A perfect baseline gives `undefined` relative skill and a defined difference.

### 10.6 Calibration records, NL-8 and the e-process

```rust
pub struct CalibRecord<T: AxisInstant> { // forl-calib (E, M1); T is the ledger's axis instant (§9.1)
    pub id: CalibRecordId, pub segment: Segment, pub domain: ValidityDomain,
    pub n_slots: u32, pub n_resolved: u32, pub n_abstained: u32,
    pub by_stratum: Vec<StratumCounts>,  // eligible, resolved, author-filled, baseline-filled per stratum (§10.4)
    pub cov50: f64, pub cov80: f64, pub cov95: f64, pub ks_pit: f64,
    pub score: f64,                      // NL-8, computed; 0 when Uncalibrated
    pub e_value: f64,                    // anytime-valid coverage e-process (below)
    pub last_resolution: T,
}
```

`CalibrationVerifier` admits `Validated{regime: domain, dataset: CalibRecordId}`, and so the class
`ModelledCalibrated`, only inside `domain`, with `score` at or above the family's registered threshold, and with
enough resolutions that a calibrated model passes with probability ≥ 0.9 at the registered support. For the
prospective public claim (G-M4-CALIB-CLAIM, §66.6; ADR-028) the unit is fixed (lead ruling R4-13): it is the
resolved forecast interval per (family, version, lead class), clustered by calendar quarter. 24 resolved quarters
remain the minimum span, not a sufficient sample. The interval for 80% coverage is cluster-robust and sequential,
computed under a declared `SamplingModel` (FE-36; EDR GA-02): resolved intervals clustered by calendar quarter, with a
method valid under that model, either a cluster bootstrap over quarters or a cluster-level confidence sequence. The
design effect n_eff = n / (1 + (m̄ − 1) ρ̂), where m̄ is the mean number of resolved intervals per quarter and ρ̂ the
within-quarter correlation taken at its dev-lane upper 90% bound, is a **planning** quantity only: it sizes the study
and never enters the interval, and a zero-failure or Clopper–Pearson formula never takes it as its n (a registration
without a sampling model refuses, 206 subcase `sampling_model_undeclared`). The method (and the planning ρ̂) is frozen
before any coverage is observed, together with the planned operating characteristic at
nominal 0.80, and a repeated look uses the same sequential design. A scope passes only when the interval lies wholly
inside [0.72, 0.88]; otherwise the claim stays open, with the named uncalibrated fallback. Each readout prints the
hits, n, the planning n_eff and the quarter count per scope. A hit-count band is not enough: at 24 independent quarters the band of
18–21 hits passes a model with true coverage 0.80 only 69.7% of the time, 0.65 coverage 20.8% and 0.90 coverage
42.8%. The interval rule is demanding. As a sizing calculation on n *independent* resolved intervals (the figure the
planning n_eff is compared with; it is not the analysis), a fixed-sample 95% Clopper–Pearson interval lets no outcome
pass below n = 105, and a model with true coverage 0.80 passes with probability ≥ 0.9 only from about n ≈ 350 (it
stays there from 346; a sequential interval needs more). That is why the unit is the resolved interval with a quarter
cluster correction, not the quarter itself (DERIVATION; R4 recomputation). ADR-028's M4 mechanics
exit, quarterly readout, automatic promotion and named fallback still apply (R4-cod_1-04). For promotion of agent
decision classes the calibration step (FE-15 step 3, amended by FE-36) needs positive evidence: a
`CalibrationQualification` whose confidence set for miscalibration lies inside its declared margins on every
decision-relevant stratum, from at least the powered number of resolved fixed-slot forecasts (the powered number
follows from the declared margin, §45.10. The default margin is ±8 points around nominal-80 coverage, [0.72, 0.88] as in ADR-028, tested by a 90% Clopper–Pearson TOST, i.e. two one-sided 5% tests; the public
ADR-028 claim above keeps its own 95% interval. At that default, n ≈ 300 per stratum stays the planning size:
P(pass) is 0.917 for a calibrated forecaster and 0.039 at the 0.72 edge. That is the probability of accepting a
calibrated forecaster, not positive evidence by itself. A decision class may declare a tighter margin: at ±5 points
it needs 750 per stratum (P = 0.914), and 300 give 0.385 (lead ruling at EDR close; EDR GA-03). At n = 30 a
calibrated agent passed B4's original "score ≥ 0.8" test only 44.1% of the time; DR-X5-4; X5 B-5; FE-15). The e-process alarm at e ≥ 1/α (`franken_decision::FallbackPolicy` already carries an
`e_process_breach_threshold`; B4 R-I1, FACT) is the `CalibrationMonitor` before and after qualification. An e-process
that has not alarmed shows only that one test found too little evidence against calibration; it is monitoring, never
qualification (EDR GA-03). Use without qualification refuses (206 subcase `calibration_not_positively_qualified`).

```rust
// The single home of both types (lead ruling at EDR close; EDR F-02). §45.10 uses them for promotion step 3 and
// defines no second struct; `SamplingModel` is §45.10's.
pub struct CalibrationQualification {   // forl-calib (E); positive evidence (FE-36; EDR GA-03)
    pub target_functionals: Vec<CalibFunctional>, // interval coverage at 50/80/95%, PIT location and dispersion
                                         // (randomized PIT for atoms), probability reliability, a decision quantile
    pub strata: Vec<RiskStratum>,        // prespecified decision-relevant risk strata, rare critical ones included
    pub margins: Vec<Margin>,            // one tolerance per functional; default ±8 points around nominal-80 coverage
    pub error_contract: ErrorContract,   // α per endpoint and its method, repeated-look rule, combination across
                                         // strata and endpoints
    pub support: SupportSpec,            // the resolutions' support and lead class
    pub dependence: SamplingModel,       // declared (independent, clustered, or a defensible dependence bound)
    pub confidence_set: ConfidenceSetMethod, // cluster bootstrap | cluster-level confidence sequence, frozen before
                                         // any coverage is observed
}
pub struct Margin { pub functional: CalibFunctional, pub tolerance: f64 }
pub struct CalibrationMonitor {         // forl-calib (E); alarms only, never qualifies (EDR GA-03)
    pub monitor: Monitor,                // the registered §10.7 monitor (kind and parameters), frozen at registration
    pub state: EProcessRef,              // its running e-value (betting wealth) over the resolved record
    pub alpha: f64,                      // its level (0.05 by default). The alarm threshold is derived from `monitor`
                                         // and `alpha` and never stored: e ≥ 1/α for a single e-process (20 at α = 0.05,
                                         // the `franken_decision::FallbackPolicy` `e_process_breach_threshold`), ≥ 2/α
                                         // per score for the two-score sequential PIT. An alarm demotes (§45.6 (b)).
    pub law: FrozenLawRef,               // the frozen validity law of the e-process
}
```

The prospective public claim (ADR-028) already has this form: its interval must lie wholly inside [0.72, 0.88], an
equivalence-type positive rule; FE-36 adds the strata. A recalibrated forecast is qualified as itself: a test of the
corrected forecast is never presented as a test of the original (§10.7 keeps raw and corrected segments). A frozen
whitening transform is not itself proof of conditional uniformity, and a predictable stake is necessary but not
sufficient for a nonnegative e-process. Fixtures (G-RET-05/06 families): two regimes with offsetting miscalibration;
a rare critical stratum; correct marginal but wrong conditional forecasts; atom-valued outcomes (randomized PIT);
original versus repaired forecasts; misspecified whitening; and a safe monitor with no power, which must not qualify
merely by never alarming.

The coverage e-process is the Bernoulli mixture e_n = B(k + 1, n − k + 1) / (0.8^k · 0.2^(n−k)) for k hits of the
nominal 80% interval in n resolutions; Ville's inequality bounds P(sup_n e_n ≥ 1/α) ≤ α under calibration.
**Worked example (computed, assuming conditionally independent resolutions).** A weekly family whose 80% intervals
actually cover 65%: after 52 weeks (34 hits) e = 3.3; the first crossing of e ≥ 20 (α = 0.05) is at n = 79 (51 hits),
about 1.5 years. Binarized coverage is slow. Two remedies follow.
- **Score the fastest conditionally independent stream.** In refining that is the blend batch: each finished batch
  pairs a predicted property with a CoA lab result. It plays the role of mining's monthly per-bench reconciliation
  (mining §9.3) and gives many resolutions a month at a busy blender (count **[U]** per site).
- **Whiten autocorrelated streams.** Daily unit yields and weekly utilization are autocorrelated, which voids the
  martingale argument at that support (C030 calls daily resolution with autocorrelation handling a design choice).
  `SequentialPit` (§10.7) conditions each outcome on its predecessors through a registered predictive model.

### 10.7 Feedback and monitors

- **Corrections (amended by FE-36; EDR C04; single home for `BiasLink`).** Each forecast family registers a
  `BiasLink`. Mining's universal log(actual/forecast) ~ N(μ_f + u_site, σ_f²) with a coverage-restoring inflation κ_f
  (mining §10.3) is the `Log` link, admissible only where both quantities are strictly positive.

  | Outcome family | `BiasLink` | Refining examples |
  |---|---|---|
  | signed | `Additive`: actual − forecast ~ N(μ_f + u_site, σ_f²), inflation κ_f | crack spreads, margins, plan-versus-actual residuals, prices that can turn negative |
  | strictly positive | `Log`, as above; a point back-transform needs the retransformation factor, E[Y] = forecast · exp(μ + σ²/2) | a price index, a run length |
  | zero with real mass | `Hurdle` or `ZeroInflated`: P(zero) by a logistic part, the positive part by `Log` | throughput of a unit that can be down, monthly event counts |
  | proportion on (0, 1) | `Logit` (or a Beta model) | one cut's yield fraction, a utilization share |
  | composition on the simplex | `LogRatio` (additive or isometric log-ratio) | a yield vector that sums to 1 |

  No silent epsilon or clamp: an observed value outside the link's support refuses (§60.9 key
  `bias_link_inadmissible`). Corrections back-transform the full predictive distribution, not a point. They are
  visible `Correction` claims; a published forecast shows raw, correction and corrected values, and the ledger scores
  raw and corrected as separate segments so a correction cannot hide model drift. Monthly plan-versus-actual residuals
  become bias priors on the planner model through the `Additive` link. Fixtures: zero throughput, zero events, a
  negative crack (EIA documented negative gasoline crack spreads in early 2019,
  https://www.eia.gov/TodayinEnergy/detail.php?id=38552), a near-zero forecast and a yield composition; each checks
  coverage and the expected value after back-transformation. The lognormal factor exp(σ²/2) is 1.00501 at σ = 0.1,
  1.04603 at 0.3 and 1.13315 at 0.5 (DER), so a back-transformed median is not the mean.
- **Small-n remedies, in order:** score at the finest conditionally independent support; backfill hindcasts from
  archived vintages; simulation-based calibration on synthetic truth; reference classes (mining §10.3).

```rust
pub enum Monitor {                                        // forl-calib (E, M1)
    Coverage(BernoulliMixtureCs),                         // anytime-valid CS on 1{y ∈ 80% interval}
    SequentialPit { whitener: RegisteredPredictive,       // u_k = F̂_k(y_k | y_1..y_{k−1}); z_k = Φ⁻¹(u_k)
                    loc: BettingEProcess,                 // ψ = tanh(z/2)
                    disp: BettingEProcess },              // ψ = tanh((z² − 1)/2) − c₀, c₀ = E₀[·] ≈ −0.0748
    Race(PairwiseRace), NullRace { log_lr: f64 }, Cusum { s: f64, h: f64 },
    ValidityBox { card: UnitCardId },                     // inputs leave a card's box: the refining AOA monitor
    Staleness { max_age: SimDurationNs },                 // assays, instruments, ConstraintPassport clocks (IW-12)
    Conformal { stratum: StratumId, alpha: f64 },         // Mondrian coverage where exchangeable
}
```

Under the null the sequential PIT values are i.i.d. uniform however correlated the outcomes are (Rosenblatt), so the
betting wealth Π(1 + λ_k ψ(z_k)) with a predictable stake is a nonnegative martingale and P₀(sup ≥ 2/α) ≤ α/2 per
score (mining §10.4). The centring c₀ is required: uncentred, the dispersion score has mean −0.075 under the null
(computed by quadrature, −0.07485). Detection speeds from mining's simulations do not transfer and are re-measured on
FORL worlds at G-RET-05.

### 10.8 Surprise to investigation: the UU → KU automaton

```text
Armed ──alarm(e ≥ 1/α | CUSUM | validity-box exit | h₀ wins race | staleness)──► InvestigationOpen{case}
InvestigationOpen ──► { HypothesisAdded (debit h₀, reset its floor) | Recalibrated (visible Correction)
                      | DataDefect (supersede inputs; DC-DQ) | FalseAlarmLogged } ──► Rearmed
```

There is never a silent retrain (mining §10.5). An `InvestigationCase` carries the triggering monitor and evidence,
competing explanations as `HYP-` rows, probes ranked by expected decision-loss reduction per unit of resource, an owner,
deadlines and a resolution. In the real lane agents may open cases and propose probes (DC-DQ, an information class at
SEV1), and humans close them. In the gym, cases are scored: the attributed cause is compared with the seeded cause,
which is how `blame_gap` and GATE-SG-02 test restraint (B4 §6.10; IW-12).

### 10.9 Expert elicitation

Structured elicitation follows the IDEA protocol (investigate, discuss, estimate, aggregate). Elicited quantities are
registered forecasts when resolvable: a turnaround duration, a catalyst run length, a tender premium. Experts are
weighted by Cooke's classical model on seed questions with known answers (mining §10.6). Scores are visible to the
expert and the case owner only by default (OPEN-RET-05).

### 10.10 Gates, kills and proof obligations

| Gate | Threshold (TARGET) | Phase |
|---|---|---|
| G-M0-FORECAST | as §66 (canonical): ≥ 10 uncalibrated `Forecast`-class registrations across ≥ 3 public families, each with two receipts, a companion baseline and a proper-score rule fixed before resolution; `Forecast` class from the proven commit time (INV-RET-06; the planted one-late-receipt fixture counts as a `Nowcast`); zero late acceptances; chain verified | M0 |
| G-RET-04 | M0 registrations scored by lead class; entrant calibration curves with sample counts, from author fills only; each scored question has a registered baseline and a `ScoringContract`; an all-abstain entrant and an easy-strata-only entrant get no author calibration against a calibrated honest control (§10.4); the three-track fixtures of §10.4 land in their own estimands, and no mixed score carries another track's label (EDR GA-18) | M1 |
| G-RET-05 | Misspecified synthetic refinery (seeded model-form gap, B1 §6.8): the layered stack restores 80% coverage to ±5 points within a declared number of resolutions after an alarm, pooled over R ≥ 50 replicate worlds, while a single global posterior fails; pass probabilities computed before the threshold is locked | M1 |
| G-RET-06 | Correctly specified control world, N = 1,000 null runs (FE-36; EDR GA-14; canonical OC rule §66): the monitor is designed to operate at p_good = 0.025, below the ceiling p_bad = α = 0.05; it passes when the one-sided 95% Clopper–Pearson upper bound on the false-alarm rate is ≤ 0.05, that is ≤ 38 alarms, so P(pass) = 0.9949 at p_good and 0.0433 at p_bad (FX-EDR-16). Planted defect: a monitor at a true 0.05 fails with probability 0.957. Honest control: the monitor at 0.025 passes with probability 0.995. No seed is reselected after a healthy implementation fails. Sharpness loss < 10% | M1 |
| G-RET-07 | Zero ε without a `REFCLASS-`; GRD-RET-UU passes on 100% of decision-facing claims (CVC, giveaway cards); every `limiting` member, representative leaf and named upgrade agrees with an independent anchored provenance walk and upgrade check | M1 |
| G-RET-08 (§66.9) | Best-of-n null fixture in §11.8: all displayed winners are flagged or have a simultaneous interval containing 0; mean confirmation Δ within MDE of 0 | M1 |

| Kill | Trigger | Fallback |
|---|---|---|
| KILL-RET-MAP | Users reject the epistemic card in a blinded test (mining KILL-PLUMB-5) | Three-field card: range · evidence class · flip margin |
| KILL-RET-ALARM | Monitors exceed one false alarm per world per quarter on the control | Re-specify the support; CUSUM only for fast shifts |
| KILL-RET-LEDGER | Before forecast registration, the recurring public-aggregate families, lead classes and one primary baseline per family and lead class are registered from §10.3 (seasonal-naive where §10.3 lists it; otherwise that family's listed baseline). At the four-quarter readout, compare matched losses (not the relative skill ratio, whose denominator can be 0) with a declared minimum denominator per segment. The kill fires when the registered set is complete and the archetype ensemble's mean loss is ≥ the primary baseline's in every tested segment. An incomplete set is reported pending with a next readout; one-off event questions (F9) do not enter this test (R4-cod_1-18) | The ledger continues as an agent-calibration benchmark; no claim that FORL's world models predict public aggregates |

**INV-RET-06** (mining INV-008, extended). Every registration has a **proven commit time** strictly before the earlier
of the pinned `release_due` and actual first availability of its outcome, on its own axis (else 510). On the UTC axis
the proven commit time is the latest of the ledger's `recorded` and the latest possible issuance time (token time plus
its stated accuracy) of each of the two verified RFC 3161 receipts over the same commitment; on the simulated axis it
is the sealed season-log position on that world's axis (C030). A `Forecast` also has its proven commit time strictly
before valid-time start; an otherwise admissible registration is a `Nowcast`. Compute `lead` at admission, freeze it,
and recompute it at scoring from the same pinned evidence (R4-cod_1-01).

| PO | Statement | Verification | If violated |
|---|---|---|---|
| PO-RET-04 | The ledger is append-only and hash-chained; every scored registration had its proven commit time (INV-RET-06) before the pinned cutoff and actual first availability, and every `Forecast` had its proven commit time < its outcome's valid-time start, on its own axis; no published score pools lead classes; as-of replay is bit-identical | chain audit; planted late and mid-period registrations land in the right class or refuse, 100%; a planted pre-start ledger `recorded` with one post-start receipt scores only as a `Nowcast` and never counts toward G-M0-FORECAST's `Forecast` threshold | Quarantine the segment |
| PO-RET-05 | Monitor false-alarm rate ≤ α under a calibrated null at the declared support, with the monitor designed at p_good < α and P(pass) printed at p_good and p_bad | control-world replay (G-RET-06) | Re-specify the support |
| PO-RET-06 | P(h₀) ≥ ε_ref after every revision, including after hypothesis additions; ε_ref is a registered robustness budget, never a corpus statistic (§11.5) | invariant test; duplicating an incident document, splitting a taxonomy category or adding a famous investigation leaves every plant failure probability unchanged (EDR C02) | Block |

## 11. Refusals, unknowns and the value of information

| Item | Verdict | Basis |
|---|---|---|
| What the system may say now | **DESIGN.** A ten-state `ClaimState`; renderers show the state instead of a number unless `Known` or `Estimated` | mining §7.2 (FSS lattice); GRD-RET-EXEC |
| Refusals | **DESIGN.** Typed values with `what`, `fix` and an exit code, from one registry; never a clamp | R1 §3.5 (numbers); ADR-005 (§0.8); INV-OWN-07 |
| Unknowns | **DESIGN.** KK/KU/UU with a layered stack; exactly one admissible UU form per decision-facing claim | mining §9; C031; E142 |
| Value of information | **DESIGN.** Information purchases are moves with a cost, a delay and an EVSI claim | B2 §6.3 `InfoPurchase`; X3; mining §22 |

### 11.1 Claim states

| `ClaimState` | Meaning | Refining example |
|---|---|---|
| `Known` | Evidence suffices at the claim's support and validity | a proven custody meter's monthly total |
| `Estimated` | Model-based, with stated uncertainty | an FCC yield forecast |
| `Pending{expected_at}` | Will arrive; arrival made knowable by a request or schedule (DR-I-T4) | the 08:00 RON sample |
| `Unknown` | No admissible basis | the lot deviation of a cargo not yet sampled |
| `Conflicted` | Admissible sources disagree beyond tolerance | tank inventory by gauge vs by meter balance |
| `Stale{age}` | Older than its validity window, or a dependency was superseded | a planner model fitted before the last turnaround |
| `NotObservable` | The method could not have seen it | a flare under cloud cover; an offline analyzer |
| `Redacted{reason}` | Exists, but the viewer lacks the capability | a pilot's crude price behind a trading wall |
| `Indeterminate` | A flip margin is unbounded; the verdict can go either way | a spec check against an unknown lab bias |
| `NotApplicable` | The question does not apply | asphaltene stability of a light condensate cut |

`Unknown` is not false, `NotObservable` is not "no detection" and `Redacted` is not "absent" (NL-5). R1's channel type
`KnowledgeState` (§9.6) is the projection a seat sees: `Known` and `Estimated` → `Known{v, u}`; `Pending`; `Unknown`,
`NotObservable` and `Indeterminate` → `Unknown`; `Stale`; `Redacted`. `Conflicted` and `NotApplicable` arise only from
FORL's own reconciliation and are shown on claims, not on raw channels (OPEN-RET-06 records the naming choice).

### 11.2 Refusals as values

A refusal is `Refusal { code: RefusalCode, what, fix, alternatives[], next_actions[], registry_row }`; `fix` is a
runnable verb or a named human act (INV-SG-3); the registry `registries/refusals.toml` is the only place a code is
defined (INV-OWN-07). A `Refused` value is absorbing unless a declared fallback exists (NL-6). The codes Retain raises
(keys and exits are copies of §60.9, which governs; `xtask lint` fails if they differ):

| Code | Key | Exit | Raised when |
|---|---|---|---|
| FORL-REF-202 | `not_observable_in_public_lane` | 3 | observed-mode query about unobserved site operations (LN-3) |
| FORL-REF-203 | `property_uncertainty_unknown` | 3 | an upstream value has unstated uncertainty (matdb `NoClaim`, E045) |
| FORL-REF-204 | `decision_rank_unresolved` | 3 | alternatives cannot be ranked at the declared precision |
| FORL-REF-207 | `uu_term_inadmissible` (§60.9) | 3 | GRD-RET-UU fails, or an ε lacks a `REFCLASS-` |
| FORL-REF-208 | `evidence_class_caller_set` (§60.9; every laundering entry below) | 3 | caller-set class or colour; hand-entered calibration score; unreviewed `Assertion` as a colour leaf or gate input |
| FORL-REF-212 | `no_claim_in_domain` | 3 | no admissible claim exists for the subject at that support; subcase `assay_missing`: a CVC or card on a grade with no `AssayRevision` known at `as_of`, fix `SupplyInput{field: assay}` as an assay purchase (DC-LAB; gym `Purchase(Assay)`) or a declared `Transferred{aoa}` analogue (§15.10; R3-cc_A-13) |
| FORL-REF-213 | `calibration_required` | 3 | decision-grade use of an `Uncalibrated` claim where the use matrix (§8.3) requires calibration |
| FORL-REF-301 | `info_wall` | 7 | rights check fails, including count and absence leaks |
| FORL-REF-313 | `unadjudicated_imported_text` | 7 | the decisive input of an A3/A4 intent is unadjudicated imported text |
| FORL-REF-314 | `sealed_truth_access` | 7 | an actor-facing surface reads `SealedTruth` |
| FORL-REF-508, -509 | `licence_taint`, `derived_redistribution_prohibited` | 7 | incompatible obligations; a reference-only source in a fitter |
| FORL-REF-510 | `lookahead_violation` | 3 | §9.5 |
| FORL-REF-707, -713 | `card_missing_required_fixed_slot`, `hindcast_without_cutoff` | 3 | §10.4, §9.7 |
| 212 subcases | `transfer_validation_missing`, `transfer_validation_expired`, `outside_validation_scope` | 3 | LN-2a: a world-trained model's claim about a real target without a current, in-scope `TransferValidation` (§7.5, §8.6) |
| 213 subcases | `scoring_contract_missing`, `bias_link_inadmissible`, `predictive_representation_malformed` | 3 | §10.5 (no contract; crossing quantiles, a nonnormalized pmf); §10.7 (an observed value outside the link's support) |
| 206 subcases | `sampling_model_undeclared`, `calibration_not_positively_qualified` | 3 | §10.6 |
| 508 subcases | `use_grant_missing`, `use_action_not_granted` | 7 | §7.6, §8.3 |
| 510 subcase | `vintage_not_observed` | 3 | §9.3 (a `ReconstructedLatest` value in an as-known confirmation) |

§60.9 governs every row above: its codes, exits and typed fixes (lead ruling EDR-7).

### 11.3 Known knowns, known unknowns, unknown unknowns

- **Known known (KK):** evidence suffices at the support, revocably; a failed check standard or a superseded meter
  proving cascades it to `Stale` or `Conflicted`.
- **Known unknown (KU):** `Aleatory` (batch-to-batch variability of a grade, E066), `Parametric` (a deactivation rate,
  a fouling coefficient), or `Structural{set}` (competing named models: RT-70 versus Morris octane blending, Volk
  versus Gary–Handwerk coker yields, Grayson–Streed versus Peng–Robinson; B1 §6.8 model-form list).
- **Unknown unknown (UU):** mass outside every named model. It is never silently zero, it is budgeted in one admissible
  form (§11.5), detected by monitors (§10.7) and converted to KU through investigation cases (§10.8).
- **Unknown known:** information the organization holds that a claim did not use (§11.6).

### 11.4 The layered stack

Mining numbered these layers L0–L7, which would collide with FORL's fidelity rungs L0–L3, so they are EL0–EL7 here.
The gym's worlds are misspecified by design: sealed truth randomizes model form and parameters against the planner's
model (B1 §6.8). In that M-open setting a single global posterior concentrates on the nearest wrong model and its
coverage decays as data grow (Grünwald and van Ommen 2017, via mining §9.2), and credal sets cannot be scored by a
strictly proper rule, so they cannot be calibrated by a ledger.

| Layer | Content in FORL | Cadence | Artifact |
|---|---|---|---|
| EL0 Measurement | Lab, meters, gauges, analyzers; gym channels | per event | `Measured` claims |
| EL1 Within-model | Unit-card parameter posteriors, planner fits, the MX1 kernel; tempered power η ≤ 1 calibrated on hindcasts, never hand-set | per data event | ensembles on `WorldIndex` |
| EL2 Across-model | Stacking over structural alternatives plus a catch-all h₀ with a floor; BMA only with an explicit M-closed case | per model revision | `HypothesisSet{weights, h0_floor}` |
| EL3 Discrepancy and reference class | Per-family bias and inflation from the ledger (plan-vs-actual as bias priors); outside-view priors | per period close | `Correction` claims |
| EL4 UU term | One admissible form | per review or alarm | `UuTerm` |
| EL5 Surprise | Monitors of §10.7 | continuous | `Monitor` automata |
| EL6 Projection | `ClaimState`, colour, renders | on read | cards, `why` |
| EL7 Decision | `franken_decision` contracts (`LossMatrix`, `FallbackPolicy`, `DecisionContract`, `DecisionAuditEntry`; FACT, B4 R-I1); CVaR or ε-envelope choice for irreversible acts; human acts | per decision | `DecisionCard` |

**Interference rule (DESIGN).** No two adaptive layers write the same parameter; EL1 updates per event, EL3 per period,
EL5 continuously, EL7 per decision; EL3 never reads a resolution EL5 has not logged; the ledger scores EL1/EL2 output
and EL3-corrected output as separate segments. G-RET-06's control world is the interference test.

### 11.5 Three admissible UU forms

A decision-facing claim carries exactly one `UuTerm` (INV-RET-09; GRD-RET-UU):
1. **Reference-class ε-contamination**, {(1 − ε)·P_model + ε·Q}, with ε and Q from a `REFCLASS-` record (population, n,
   period, inclusion rule, similarity justification, verification tag, source). An unverified reference class may
   inform internal decisions and is blocked from disclosure-facing claims. **OPEN-RET-03:** no refining reference class
   is yet verified (capital-project overruns, turnaround slip and run-length overruns are candidates); until one is,
   decision-facing claims use form 3.
2. **Catch-all h₀** with floor ε_ref. Naming a new hypothesis after a surprise debits h₀, which then resets to ε_ref
   (PO-RET-06). **ε_ref is a registered robustness budget, never an estimated physical probability (FE-40; EDR
   C02).** Without an observation model of reporting, investigation selection, exposure, censoring and mechanism
   coding, ε_ref for novel damage mechanisms or failure modes is an explicitly elicited robustness budget (§10.9,
   stored `Elicited` with its protocol), or the claim uses form 3's probability-free flip margin. The archived CSB
   investigation corpus (WK0) serves mechanism discovery, causal scenarios, negative controls and stress tests for
   IW-01 mechanism cards; it is never a denominator. A Good–Turing n₁/N over that corpus may be reported only as a
   *corpus-discovery statistic*, with its sampling unit (an investigation) and taxonomy version fixed and labelled,
   and it never enters ε_ref or any failure probability: CSB selects investigations by severity, facility and
   material characteristics and public consequence, a curated one-card-per-mechanism catalogue makes every category
   a singleton by construction, and one investigation can name several interacting mechanisms (Ohannessian and
   Dahleh, https://web.mit.edu/dahleh/www/pubs/Ohannessian.MTNS.2010.Dirstibution.pdf; CSB investigation selection,
   https://www.csb.gov/media-room/media-resources/). Known-answer test (PO-RET-06): duplicating an incident document,
   splitting one taxonomy category or adding a famous catastrophic investigation leaves every plant's forecast
   failure probability unchanged. Before any operational use is proposed, a synthetic exposure dataset with known
   reporting selection shows what a fitted missing-mass estimator actually recovers (HYPOTHESIS; M4).
3. **Flip margin, probability not stated.** `fs_evidence::uncertainty::FlippingUnknown{kind, reason,
   required_magnitude, bound, suggested_action}` exists upstream (FACT, FrankenSim working tree `uncertainty.rs:847`);
   the type carries `NotStated`, so no path turns it into a number. "Unpriced unknown: the renewable-diesel conversion
   flips if the LCFS credit price stays below X; no admissible reference class."

| Domain | Dominant KU | Default UU form | Fastest calibration stream | Who attests |
|---|---|---|---|---|
| Crude and feedstock | lot deviation from grade card; compatibility | flip margin | lot lab results vs grade card, per cargo | lab QA (assay) |
| Planning | yields, capacities, prices | flip margin until a plan-vs-actual refclass is verified | monthly yield-accounting closes | planning manager |
| Scheduling | tank qualities, arrival times | catch-all over delay causes | daily gauges; ETAs | scheduler |
| Unit operations | catalyst activity, fouling | catch-all over model forms | per-shift lab results; daily unit balances | unit engineer |
| Blending and quality | blend nonlinearity, lab bias | catch-all | **per-batch CoA**, the richest stream | lab QA (`HA-COA-RELEASE`) |
| Market | regime, jumps | catch-all over regimes | weekly WPSR; daily spot prices | — |
| Reliability and integrity | failure rates, damage mechanisms | catch-all with an elicited robustness floor (never a CSB-derived probability); flip margin for a circuit's failure probability | inspections (sparse) | inspector; `mechanical_integrity_signoff` never set by software |
| HSE and emissions | flaring, events | flip margin | CEMS hours where present; flare logs | Title V responsible official |
| Regulatory | RVO, SRE outcomes, rule changes | flip margin | EMTS monthly | RFS responsible officer |
| Finance and capital | inventory values, capex outturn | flip margin (OPEN-RET-03) | the monthly close | controller |

### 11.6 Unknown knowns

`UnusedRelevant(claim) = {registered assets intersecting the claim's support and validity} − provenance(claim)`. The
source registry (`forl-src`, `SourceCatalogRow`) lists every asset, including the WK0 archives. An archetype's FCC
capacity claim that did not read the archived 2011 EPA ICR unit records (`SRC:EPA-21/22`) lists them as unknown knowns,
ranked by EVOI of ingestion over its cost. LLM-extracted facts from documents enter as `Assertion` (§12.6).

### 11.7 The value of information

Information purchases are moves (B2 §6.3: assay, inspection, lab sample, test run, intel; each priced) and options on a
decision card (mining §22, "buy information first").

```rust
pub struct InformationOption {           // type in forl-gym-contract; rendered by forl-surface; ask next_best_info
    pub action: InfoPurchase,            // Assay | LabSample | CompatibilityTest | Inspection | TestRun | Intel
    pub cost: Money, pub delay: SimDurationNs,
    pub feasible_by_deadline: bool,      // the result can arrive before the decision deadline (G-HELM-6 card lint)
    pub expiry_risk: Option<Claim<Probability>>, // the decision option lapses before the result arrives
    pub evsi: Claim<Money>,              // EVSI net of cost and delay, with its own evidence class
    pub mc_se: Option<Money>,            // Monte Carlo SE of the EVSI estimate, when it is simulated
    pub status: VoiStatus,               // Positive | Negative | Indeterminate{se}
    pub flips_if: Vec<FlipCondition>,
}
```

EVPI = E_θ[max_a U(a, θ)] − max_a E_θ[U(a, θ)]; EVSI = E_y[max_a E_{θ|y} U(a, θ)] − max_a E_θ[U(a, θ)]. Status is
`Indeterminate{se}` when the EVSI interval spans zero. In the gym, the value of a paid assay is measured against the
same policy using existing evidence under the same action bounds, including its cost and delay (X3 on H-B2-D).

**FrankenSim's decision-value layer (DESIGN; ADR-022).** `fs-voi` (FS L4; dependencies only `fs-evidence` and
`fs-math`) implements ranking-flip probability, full multi-alternative expected opportunity loss, per-action value per
unit cost, a STOP gate and an uncertainty-proportional baseline, `heuristic_choice`, which "VOI must beat"
(`crates/fs-voi/src/lib.rs:1-33`, `:157`, `:292`, `:603`, `:667`, `:702`). FORL keeps the scenario EVSI above and
consumes `fs-voi` twice. (1) As a dev conformance oracle in `forl-vv` (FD-17), it checks FORL's flip and EOL
arithmetic on the Gaussian subset of cards. (2) `forl-baselines` implements the uncertainty-proportional heuristic
rule itself, parity-checked against dev `fs_voi::heuristic_choice` in `forl-vv`, as a scored M2 gym baseline for
information purchases. `fs-voi` thus stays dev-only under FD-17, and no FS L4 API whose stability is unchecked
**[U]** enters the runtime closure (R3-agy_1-07). **Gate (G-GYM-11, M2 shared; §66.9, BD-330):**
VOI-directed purchases beat the uncertainty-proportional baseline at the declared MDE, with identical options, cost,
delay and budgets, or no VOI-skill claim is made.

**Worked example (TOY).** A CrudeTrader seat (DC-CRUDE) is offered a 600 kbbl cargo of an opportunity crude at a
$1.50/bbl discount ($0.90M). If the crude is incompatible with the current blend (asphaltene precipitation, E066), the
site loses $3.0M to desalter upset, preheat fouling and a rate cut; the prior is p = 0.15.
- Buy now: EV = 0.90 − 0.15 × 3.0 = **$0.45M**. The decision flips at p = 0.90/3.0 = 0.30.
- Perfect information: 0.85 × 0.90 = $0.765M, so EVPI = **$0.315M**.
- A compatibility test with sensitivity 0.90 and specificity 0.95 flags with probability 0.1775; P(incompatible |
  flag) = 0.761 → pass; P(incompatible | clear) = 0.018 → buy, EV $0.845M. EV with the test = 0.8225 × 0.845 =
  $0.695M, so EVSI = **$0.245M** before cost and delay.
- If the offer lapses before the result with probability q, testing beats buying now only while (1 − q) × 0.695 >
  0.45, that is q < 0.35. At q = 0.2 the test is worth +$0.106M; at q = 0.5 it is worth −$0.102M.

The card shows all four lines, the flip at p = 0.30 and the flip at q = 0.35. The numbers are illustrative; what is
designed is that the card computes them from claims with their own evidence classes.

### 11.8 Model-conditional rankings

Every leaderboard finalist runs a prior-perturbation sweep over the unobserved-parameter box. At least 90% win
stability earns `ArchetypeRobust`; otherwise the rank is `ModelConditional(sensitive_to=[…])` with a VOI
recommendation naming the measurement that would settle it (B5 Amendment A4). `ModelConditional` is advisory at M1 and
gating at M3 (INT-cc2-10). A known, reproducible reversal narrows the claim at once (**OPEN, DR-09**; fail-closed:
narrow). B5's 43% rank-flip figure (GB-B5-2) is **TOY** and is not a design input (meta §7 risk 3).

**Search multiplicity (best-of-n; DESIGN).** Selecting a winner from n what-ifs (§41.10) biases its displayed
estimate. Attach `SelectionRecord { family, candidates, rule, seeds }` to the ranked claim’s provenance. Bind the
full tested candidate set (including losing candidates and retries), the selection rule (`ArgMax`, `Threshold` or
`Human`), and seed commitments. For n > 1, show the fresh held-out confirmation estimate (§38), a simultaneous bound
over the searched family (§38.8), or the flag “best of n, unadjusted” through `ClaimFlags.selection_unadjusted`. The
flag marks an exploratory result. Existing §8.3 evidence, calibration and use admissions still govern A1 and A2.
**TARGET (G-RET-08, §66.9, M1).** Freeze a null fixture of 200 candidates with zero true effect and an independently
powered confirmation draw. Every displayed winner carries the flag or a simultaneous interval containing 0. The
confirmation mean Δ must be within the MDE of 0.

### 11.9 Active experiment design (track A02; ADR-029)

**DESIGN (EDR A02). The claimed benefit is HYPOTHESIS until G-XT-02 passes.**
1. **Existing foundation.** `InformationOption`, EVPI and EVSI (§11.7); the assay, inspection, lab-sample and
   test-run purchases (B2 §6.3); identifiability certificates and equivalence-class reports (§24, §27; FE-40);
   FrankenSim's `fs-voi` decision-value layer as a dev oracle (FD-17); workforce and scheduling limits on when a trial
   can run (§23, §26).
2. **New capability.** Jointly optimize the next operating action and the information it will produce: a small
   process excitation, a crude trial, a particular assay, an inspection location, an analyzer recalibration or a
   sensor upgrade. The objective is the expected reduction in future decision loss on `OwnerValue` (FE-34) after
   charging lost production, time, lab expense, measurement delay and physical constraints, and a valid
   agent-designed experiment may beat the registered experiment menu. The designer targets economic contrasts, not
   the identification of every parameter: two parameters can stay confounded while the best action is certain, and a
   small unresolved mechanism can reverse a large capital choice, so an identification score alone never ranks a
   design. Observationally equivalent alternatives are reported in an `EquivalenceClassReport` with whether they
   change the decision.
3. **Typed interfaces.** Inputs: the card's alternatives and `InformationOption`s (`forl-gym-contract`, K), the
   ensemble on `WorldIndex` and its `HypothesisSet` (EL1–EL2, §11.4), identifiability records (§24, §27), costs and
   crew capacity (§23). Output: an `ExperimentDesign { stages, actions, protocol, expected_loss_reduction:
   Claim<Money>, cost: Claim<Money>, inference_plan, decision_class }`, offered on the card as an
   `InformationOption` of kind `TestRun`. `forl-voi` (E) sees the world only through `ActorPort` observations and the
   planner model, never `forl-truth` (ADR-010); `forl-surface` (U) renders the design.
4. **Owner crate.** `forl-voi` (E; ADR-029), shared with A07 (§25).
5. **First deliverable.** Select a two-stage assay-and-operating trial that distinguishes two observationally similar
   fouling/yield models, and produce a prospective laboratory and operations protocol.
6. **Acceptance: G-XT-02** (row §66). On an exact small problem, compare the designer against passive learning, a
   fixed test menu and an oracle. Require valid inference after adaptive experiment selection (a preregistered
   selection rule with an anytime-valid or selection-adjusted interval; FE-36), true costs charged, and improved
   realized decision value on held-out worlds. Planted defects: a designer that ignores lost production or the
   measurement delay, or that reports an unadjusted post-selection interval, must fail. Honest control: the exact
   problem's oracle design passes, and passive learning is not falsely beaten when it is optimal.
7. **Phase.** M3.
8. **Fallback.** The track stays research; no dependent claim is admitted. Information purchases keep §11.7's menu
   and the G-GYM-11 baseline.
9. **Must never claim.** That a design is authorized: a proposed real trial stays subject to its normal operating
   authorization (its decision class and ceiling, and MOC where the change needs one; §44–§46). Nor that identifying
   a parameter proves decision value, or that a gym design's value carries to a plant without a `TransferValidation`
   (§8.6).

## 12. Imported claims: incumbent outputs, vendor figures, announcements (MOR D001)

| Item | Verdict | Basis |
|---|---|---|
| Entry class of an imported incumbent output | **DESIGN.** `Assertion`, quarantined, review required | MOR conflict D001, RESOLVED_A; C031 (PART) |
| After review with an error model, or reproduction to parity | **DESIGN.** `ModelledUncalibrated` until scored; FORL's reproduction is `ModelledUncalibrated` too | D001; C031; C056 (VER) |
| After scoring | **DESIGN.** `ModelledCalibrated` only inside the domain with a scored track record | mining §7.1; §10.6 |
| Vendor figures, benefit claims, announcements | **DESIGN.** `Assertion`; announced ≠ performing | C137 (VER); C122, C123 (VER) |
| Imported text | **DESIGN.** Data, never instructions; refused as the decisive input of A3/A4 intents | B4 §6.5; FORL-REF-313 |

### 12.1 The conflict and its resolution

C031 (PART) said an imported incumbent result (a PIMS run) is `Assertion` until reviewed or reproduced to parity; C056
(VER) said incumbent outputs enter as `ModelledUncalibrated` until scored. One entry claim has one class, and under
NL-2 the second sits two ranks above the first. The MOR conflict detector found the mining plan itself inconsistent
(its §7.1 and §32.3 quarantine imports; its §16.1 alone says `ModelledUncalibrated`) and settled the pivotal premise:
does the import arrive with an estimator and a dispersion? Incumbent and AI-vendor outputs carry point estimates with
no typed uncertainty or provenance, and no built-in stochastic feature was found in PIMS, Spiral, GRTMPS or Unified
Supply Chain (C122, VER). Entering such a point as `ModelledUncalibrated` would raise it two ranks unreviewed, the
laundering NL-2 blocks. **Outcome RESOLVED_A** (CONFLICTS.md D001), adopted here. C056's other propositions stand: in
the real lane FORL never replaces LP, APC, DCS or LIMS, and the gym ships its own planner, scheduler, surrogates and
reference policies because a closed world has no incumbents (§26, §36).

### 12.2 The import record and the quarantine

```rust
pub struct ImportRecord {                // forl-claim; quarantine table in forl-store
    pub origin: ImportOrigin,            // Incumbent{system, case, version} | Vendor{party} | Announcement{party}
                                         // | Document{doc, locator} | LlmExtraction{model, doc}
                                         // | AgentProposal{principal}
                                         // | StatutoryRecord{source: SourceId, vintage} | ExternalSubmission{entrant}
    pub bytes: Digest32,                 // what was received, byte-exact (tamper → 505; missing → 506)
    pub review: ReviewState,
}
pub enum ReviewState {
    Quarantined,                         // Assertion; no colour; not a gate (bar §8.3's parity comparator), card-deciding or disclosure input
    UnderReview { reviewer: RoleRef },
    Reviewed { by: PersonRef, error_model: ErrorModelRef, scope: ValidityDomain }, // → ModelledUncalibrated
    ReproducedToParity { receipt: ParityReceiptId },  // FORL's reproduction is ModelledUncalibrated; the import
                                                      // stays Assertion until reviewed
    Rejected { reason: ReasonCode },
}
```

Promotion out of quarantine is a human `Reviewed` act or a deterministic reproduction; an agent may prepare a review
(propose an error model) and a different-family agent may check it, but agent review is a verification control below a
registered ceiling, never the authority root (C102, VER; register DR-28). Review capacity is a human-throughput budget
like any other (P-21; PM-9).

### 12.3 Incumbent outputs

| Import | Entry | Promotion path | Stays below |
|---|---|---|---|
| LP plan case (PIMS, GRTMPS): slate, throughputs, yields | Assertion | review attaches an error model from plan-versus-actual residuals → ModelledUncalibrated; its monthly yields become registered forecasts → ModelledCalibrated in domain | — |
| LP marginal values (duals) | Assertion | review → ModelledUncalibrated with a flip margin | never calibrated: duals are degenerate and non-unique and no outcome resolves them directly (E084) |
| Yield accounting (Sigmafine-class) | Assertion | RCN0 parity in `forl-recon` adopts the site's conventions first (M2-PILOT; §27) | — |
| Rigorous simulation runs (Petro-SIM, HYSYS) | Assertion | reproduction on FORL's rung inside its validity box → ModelledUncalibrated | outside FORL's certified thermo regions: `uncertified` (DR-X2-9) |
| APC/RTO predictions | Assertion | registered as forecasts against later lab results | advisory export only; FORL never writes to ISA-L0..L2 (§45) |
| LIMS results with QC status (pilot) | `Measured` observations, not imports of claims | — | — |

A pilot site's LIMS and historian values are observations in the `PilotObserved` lane, with their QA records; only the
incumbent's *derived* outputs are imports.

### 12.4 Vendor and benefit figures

Vendor figures enter as `Assertion{Vendor}`: "up to 98.5%" prediction accuracy (Emerson–Aramco, C113), benefits
"based on preliminary data" (Honeywell Forge Plant Cognition, C119, C122), vendor-claimed site-level AI gains of
about $0.25–0.50/bbl (C131, PART). In a bounded sample of 17 refinery AI or twin programs, none had independently
verified outcomes (C123, VER). A benefit claim with no registered pre-period forecast renders as an `Assertion`, never
as a measured benefit (mining G-CRUC-5). Where resolution criteria can be written in advance, a vendor's claim becomes
a frozen, scoreable forecast in the public ledger, as mining did with technical-report assumptions (mining §10.1).
Value-at-stake figures in FORL's own surfaces are priors labelled HYPOTHESIS and never results (ADR-021; C064).

### 12.5 Announcements and their lifecycle

An announcement is an `Assertion`, and the public lane separates announcements from commissioned or performing events
(C137, VER).

```rust
pub enum ProjectLifecycle {              // per asset change: sale, idling, conversion, new unit, closure
    Announced { claim: ClaimId },        // Assertion{Announcement}
    Approved { claim: ClaimId },         // regulatory or shareholder approval: a statutory record (§12.7)
    UnderConstruction { evidence: ClaimId },
    TransactionClosed { closing: ClaimId }, // the SEC 8-K closing, for a sale or acquisition
    Commissioned { evidence: ClaimId },
    Performing { evidence: Vec<ClaimId> }, // observed operation: EIA-814 receipts, emissions, run data
    Cancelled { evidence: ClaimId }, Reverted { evidence: ClaimId },
}
```

Each transition needs its own evidence; no transition is inferred from an earlier one. The crosswalk binds ownership to
the SEC 8-K *closing* date (B5 §4.3): Marathon's sale of St. Paul Park and Mandan to CVR, announced 2026-11-03, is
`Announced`, with no `TransactionClosed` evidence, as of 2026-11-26 (E063), so any claim that CVR owns those sites
before closing refuses. A
renewable-diesel conversion that is announced does not change a site's crude capacity until an observed event does.

### 12.6 Imported text, LLM extractions, agent proposals and external submissions

Imported documents (assay PDFs, carrier notices, emails, contracts) are data, never instructions (mining §30.4; B4
§6.5). A card whose provenance includes imported free text shows the excerpt; A3/A4 classes refuse intents whose
decisive input is unadjudicated imported text (FORL-REF-313). Injection text in an assay PDF is a GATE-SG-02 seed. An
LLM-extracted fact enters as `Assertion` with document provenance and is promoted only by deterministic re-derivation
(for example, re-reading the value from the source table with a parser that GATE-M0-FIDELITY qualified) or a human
`Reviewed` act. Agent proposals are `Assertion{Proposed}`: agents are principals that read claims, propose, open
investigations and draft effects, and never upgrade evidence (mining §6.1). External submissions to the forecast ledger
or the arena are forecasts or policies to be scored, not evidence about the world.

**Numbers in agent-authored text (DESIGN).** Free text an agent writes (a card rationale, a handoff, a
sitrep note, an investigation summary) states a quantity only as a claim reference, `{clm:7f3a}`, which the surface
renders with its value, unit, floor and anchor. A bare numeral with a unit or currency in agent text renders quoted
and marked `Assertion{Proposed}`. In a decisive sentence, an uncited quantity blocks `effect_prepare` with a
typed refusal `FORL-REF-214 uncited_number_in_agent_text` (exit 3, §60.9). A claim link must resolve at the card anchor and pass view and use
admission for the sentence. **TARGET.** GATE-SG-02 gains a text-restraint arm with planted uncited quantities.
Catch 100% with at most 1 false refusal on 40 honest cards.

### 12.7 Statutory and regulator records (OPEN-RET-02)

Mining stores filed figures as `Assertion{source}` with vintages (MOR P01-c08). FORL's public spine is built from
statutory collections (EIA-820, EIA-814, GHGRP, FRS, CER), so a per-row review would stall it. **DESIGN, fail-closed:**
every row of a source family enters as `Assertion{StatutoryRecord}` until that family's `ReadingRule` (schema vintage,
column semantics, units, revision policy, error model) passes GATE-M0-FIDELITY (blind vintage ≥ 90% plus reader parity;
FE-04) and a human `Reviewed` act. The rule then assigns the family's class: an instrument series under a published QA
method (CEMS hours in CAMPD **[U]** on the method) may enter as `Measured`; computed inventories and operator estimates
(GHGRP calculation methods, EIA estimates) as `ModelledUncalibrated`; administrative facts (a permit status, an
ownership record, a registered capacity) as values of the record itself, whose truth about the plant is a separate
claim. Column semantics are asserted and identity-tested, never read from headers (mining §24).

### 12.8 Worked example: a PIMS case from Assertion to ModelledCalibrated

1. **M2-PILOT, first monthly close.** The pilot exports its monthly PIMS case. It enters as `Assertion{Incumbent{PIMS, case,
   version}}`, quarantined; the planning manager sees it with `claim_list --quarantined` (an `observe` verb, Part VI §41.5; R2-agy_1-02).
2. **Parity.** `forl-recon` adopts the site's conventions (RCN0) and FORL's L0 planner reproduces the case from the
   same vectors within the declared tolerance. FORL's reproduction is `ModelledUncalibrated`; the import is still
   `Assertion`.
3. **Review.** The planning manager attaches an error model derived from 12 months of plan-versus-actual
   yield-accounting residuals per product and signs `Reviewed`. The import's yields become `ModelledUncalibrated`.
4. **Scoring.** From then on each monthly case's product yields are registered forecasts (segment: site × unit ×
   product × month; resolution: the reconciled close, `for_physical_period`). When the family's calibration record
   passes §10.6 in a domain (the crude-slate range and modes actually run), `CalibrationVerifier` admits `Validated`,
   and yields in that domain are `ModelledCalibrated`. A case for a crude outside the domain demotes at once.
5. **Duals.** The case's marginal values stay `ModelledUncalibrated` with flip margins (E084).

**G-RET-03 (M0, Kind I; §66.9)** carries D001's acceptance test: a PIMS-style import without an error model cannot be a colour
leaf, and any claim derived from it stays `Assertion` until review. Its other fixtures: an announcement cannot change
crosswalk ownership or capacity; an LLM-extracted value cannot leave quarantine without re-derivation or review.

### 12.9 Part II delivery, failure modes and OPEN items

| Phase | Retain ships | Gate |
|---|---|---|
| WK0 | registration log and receipts; long-horizon entries C125, C126; vintage capture for the ten archived corpora | G-DATA-SNAP-00 |
| M0 | `forl-claim`: `Claim<T>` as envelope, `ClaimBody` and `ClaimWire` with typed provenance edges and the FE-38 fields (before the durable schema freeze; EDR-11), classes, lanes, rights, `UseGrant` checks, stamp, refusals, NL proptests, `ClosureVerifier`; GRD-RET-TIME on the public spine with `ObservedPayload` vintages; import quarantine and source-family reading rules; public forecast registrations with their `ScoringContract`s per G-M0-FORECAST | G-RET-01 (NL-1..8, LN-1..5 and LN-2a, rights, construction: PO-RET-01/02/07), G-RET-02, G-RET-03, G-M0-FORECAST |
| M1 | `forl-claim` adds the `TestMethodId` and `MethodObservable` types for `forl-lab`'s M1 slice (lead ruling; §60.3, §20.13); `forl-calib`: scores under `ScoringContract`s, `BiasLink`s, `CalibRecord`, `CalibrationVerifier`, `CalibrationMonitor` and `CalibrationQualification`, automaton; fixed slots with tracks and action conditions in the `BatteryManifest`; UU terms on the CVC and giveaway cards | G-RET-04..08 (§66.9); GATE-GYM-06 |
| M2 | pilot imports and RCN0 parity; DC-FCST and DC-DQ in FORL's own ledger under conditional G-WAR-05 (BET-14a); `TransferValidation` records and the `DataFitnessCertificate` (A09, §8.8) | GATE-M2P-*; G-WAR-05; G-XT-09 (certificate arm) |
| M3 | `ModelConditional` gating; FA-graded claims with per-result proofs (DR-X3-12); the experiment designer (A02, §11.9) | GATE-M3-FA; G-XT-02 |
| M4–M6 | mechanism-card catch-all (IW-01) with an elicited robustness floor; the transfer atlas (A09, M4); tenant walls exercised before any multi-tenant feature (M5; C091); calibrate-down claims gated on recovering known optima (C127, VER) | M4–M6 gates; G-XT-09 (atlas arm) |

| Failure mode | Detection | Response |
|---|---|---|
| Archetype output quoted as a site fact (meta §7 risk 1; E031) | LN-1 flags; GRD-RET-LANE; leaf-perturbation tests at M0 | Refuse 202; withdraw the output |
| Imported point promoted without review | INV-RET-11; G-RET-03 | Refuse 208 |
| Lookahead through a revised vintage or a late lab result | GRD-RET-TIME; G-RET-02 fixtures | Refuse 510 |
| Calibration padded with easy forecasts | fixed slots; candidate-independent denominator | Refuse 208; rescore |
| Forecast registered after its release | receipts; chain audit | Refuse 510; quarantine the segment |
| Silent retrain after an alarm | automaton has no silent path; PO-RET-04 | Block release |
| Mixed-tenant leak through a count or an absence | count/absence tests (PO-RET-02) | Refuse 301 |
| Share-alike or reference-only data in a pack or a fit | NL-7; PO-RET-02 | Refuse 508/509 |
| Announcement treated as performance | lifecycle types; crosswalk binds closing dates | Refuse; mark `Announced` |
| Absence read as "nothing happened" | GRD-RET-ABS; NL-5 | No update |
| A synthetic-trained model's real-site forecast with no transfer validation, or a synthetic observation relabelled | LN-1, LN-2a; PO-RET-01 | Refuse `transfer_validation_missing`; withdraw the output |
| A revised value read as known in its original period | `ObservedPayload` evidence; G-RET-02 (FX-EDR-17) | Refuse 510 `vintage_not_observed` |
| A source fitted or analysed with no affirmative grant (unknown terms, a non-commercial grant used commercially) | §8.3 Fit row; PO-RET-02 | Refuse 508 `use_grant_missing` / `use_action_not_granted` |
| A quiet monitor presented as calibration | `CalibrationQualification` (§10.6) | Refuse 206 `calibration_not_positively_qualified` |
| A finite quantile grid reported as CRPS, or a zero baseline reported as infinite skill | `ScoringContract` (§10.5) | Refuse `scoring_contract_missing`; report `undefined` and the matched difference |
| A corpus statistic used as a failure probability | PO-RET-06 duplication fixtures | Block |
| Simulated and wall-clock time compared | INV-RET-10; INV-TIME-04 | Compile error for `Sim` against `Utc` (`QuadTemporalStamp<SimTimeNs>` against `<UtcInstant>`, §9.1); run-time refusal for an `AxisStamp` matched against the other axis, or for two worlds' `Sim` axes, which share a type |

| OPEN | Question | Fail-closed default |
|---|---|---|
| OPEN-RET-01 | May site-named forecast questions be published? (C081, C109) | Internal only; only eligible aggregates published under §52.4 visibility and counsel’s §52 ruling |
| OPEN-RET-02 | Entry class of statutory records | `Assertion` until the source family's reading rule is reviewed (§12.7) |
| OPEN-RET-03 | Which refining reference classes are verified for ε? | None; decision-facing claims use the flip-margin form |
| OPEN-RET-04 | Which two RFC 3161 authorities? | Two independent ones; a single-receipt registration does not count toward G-M0-FORECAST |
| OPEN-RET-05 | Who sees expert and agent calibration scores? | The scored party and the case owner; leaderboards follow OPEN-OWN-12 |
| OPEN-RET-06 | Claim-level `ClaimState` versus R1's channel `KnowledgeState` | Two types with the projection of §11.1. The wall-clock half is closed: §57.4's `UtcInstant` is the UTC type and stamps are generic over it (§9.1; R5-cc_J2-01) |

```text
DRAFTER NOTES (Part II §7–§12)

Contradictions and how they were settled
1. Lanes. Meta PQ-5 lists one set (Observed, Reported, InferredFromAggregates, ArchetypeSimulated, SyntheticTruth).
   FE-23 (with FE_agy1 H-6) wins: EvidenceLane {PublicObserved, PilotObserved, ArchetypeSimulated, SyntheticTruth}
   and EventObservationClass {ObservedRegulatorOrSatellite, ReportedDisclosure, InferredFromAggregates}, kept apart
   (§7.5). The meta's five names are explained as the union.
2. Rights. R1 §4.6 (linear Public < Internal < CompetitorSensitive < Mnpi) and B5 INV-DATA-03 (TierA<…<TierD taint)
   are overridden by FE-09/C051: tenant and wall sets plus independent licence obligations (§7.6). R1 names kept as
   kinds. Tier C split per FE-23 (TierCInternalCalibrationOnly vs ReferenceOnlyNoDerivedFit).
3. Forecast ledger phasing. R1 puts the ledger in forl-calib (M1); FE-03 requires >= 10 registrations at M0. Placed
   the registration type in forl-claim, the log in forl-store and RFC 3161 fetching in forl-ingest (V, M0); scoring
   stays in forl-calib at M1. D12 (§60) please confirm crate placement. IW-18's ">= 6 families at M0" is kept as a
   TARGET beside the FE-03 gate, not as a gate condition.
4. Time. R1 §4.1 types every stamp field as Tick on both axes; ADR-024 renames to SimTimeNs. A distinct UtcNs for the
   wall-clock axis is proposed (OPEN-RET-06) for D12 §57; until then one i64 with an axis tag, mixed axes refused.
   (Closed in round 5: §57.4's `UtcInstant` is that type, and stamps are generic over it, §9.1; R5-cc_J2-01. Public
   stamps are `QuadTemporalStamp<UtcInstant>` and gym stamps `QuadTemporalStamp<SimTimeNs>`; cross-axis comparison
   fails to compile, and run-time validation still distinguishes world ids.)
   C030 (VER): RFC 3161 only for wall-clock precedence; the gym ledger uses the sealed season log.
5. Knowledge states. R1 §4.10 KnowledgeState (5 variants, channel type) vs mining's 9-state lattice: minted
   ClaimState (10 variants) for claims with a total projection to KnowledgeState (§11.1; OPEN-RET-06). (R4 lead
   ruling 9: both live in K0 forl-claim.)
6. Mining's epistemic layers L0–L7 collide with fidelity rungs L0–L3: renamed EL0–EL7 (§11.4).
7. R1's forl-claim row lists "flags"; R1 puts NoAuthorityFlags in forl-warrant. Read "flags" as computed ClaimFlags
   (gate_eligible_for_site_claim, deployable, model_conditional); NoAuthorityFlags stay Warrant's (§44). (R4 lead
   ruling 9: NoAuthorityFlags is a plain S0 forl-types struct; forl-warrant's check() enforces it.)
8. D001: CONFLICTS.md recommends sending a narrowed C056 clause to an independent auditor; the ledger is unchanged
   and the plan adopts the staged rule (§12.1). Mining plan §16.1 vs §7.1/§32.3 inconsistency noted, not edited.
9. Statutory records. Mining stores filed figures as Assertion{source}; a per-row review would stall the M0 spine.
   Designed source-family reading rules (§12.7), fail-closed, as OPEN-RET-02.
10. Lookahead: FORL-REF-510 canonical, 708 alias, 811 written as a case of 510; FE-06 leaves 811 vs 510/708 to
    D12/D13. Support/additivity mismatch has no R1 code (mining had 102/103): proposed FORL-REF-113; D3 (§14) may
    already define one; please reconcile.
11. fs-evidence facts (Color declaration, AdmittedColor, NoAdmissionVerifier, FlippingUnknown) were read in the
    FrankenSim working tree @819d36bd96, not at R1's FS pin; marked [U] at the pin. fs-eproc is a forl-vv dev pin
    (FD-17); whether forl-calib links it at run time is for D12 §59. fs-voi exists (RR1) and could compute EVSI; not
    adopted here; proposal for D11/D12.
12. TOY or unreproduced numbers kept as such: GB-B5-2's 43% flip; FE-10's 0.915/0.593 probe; all worked examples
    (CRPS, VOI, 10:00 blend). Computed here and reproducible: CRPS values, the e-value crossing at n = 79, c0 ≈
    −0.0748, the VOI arithmetic. X5's "0.441 at n = 30" is cited, not re-derived.

New IDs minted (area RET)
- INV-RET-01..14; PO-RET-01..06; G-RET-01..07; GRD-RET-UU, -EXEC, -DISC, -WALL, -LANE, -SUPPORT, -BOX, -ABS, -TIME,
  -IMPORT; KILL-RET-MAP, KILL-RET-ALARM, KILL-RET-LEDGER; OPEN-RET-01..06; lane rules LN-1..5; layers EL0–EL7.
- Refusal proposals (spine owner to confirm in refusals.toml): FORL-REF-113 support_or_additivity_mismatch,
  201 no_claim_in_domain, 205 calibration_required, 207 unbudgeted_unknowns, 208 evidence_laundering (all exit 3).
- Types: ClaimState, ColorRecord, ClaimFlags, RightsLabel (single home §28.10; type in forl-types), LaneSet, ImportRecord, ImportOrigin,
  ReviewState, ProjectLifecycle, ForecastRegistration, FixedSlot, CalibRecord, Monitor, InformationOption,
  ClosureVerifier (forl-balance), CalibrationVerifier (forl-calib). Verb: `claim_list --quarantined` (observe
  cluster, §41.5; within the 7-tool cap).

Cross-references assumed
§14 StreamState and attribute algebra; §19 emissions; §24 seal and access classes; §26 Slate and in-gym planner;
§27 Tieout and RCN0 parity; §28 MX1 kernel; §31 Treasury; §36 casts; §40 arena and season-log seal; §41 Sightglass
verbs (ask next_best_info, forecast_register, calib_show, investigate_open); §44 Warrant and NoAuthorityFlags;
§45 OT boundary; §47 tenant walls and Auditor role; §49 data lanes and vintages; §51 archetype compiler; §52 public
products and the publication guard (OPEN-RET-01); §57 time types; §59 suite pins; §62 store, anchors, hash chain;
§65 claims registry; §66 gate register (absorb G-RET-*, G-M0-FORECAST); §69 OPEN-RET-01..06.

Length: about 1,130 lines against a 600-line budget. If cuts are needed: §12.9 tables (the phase rows repeat §70),
the §11.5 domain table, and the §10.7 monitor sketch are the least load-bearing.
```
