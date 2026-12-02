## 20. Gantry: tankage, blending, product quality and certification, oil movements, linefill, custody, docks, racks and terminals

Gantry is everything between a unit's outlet flange and a customer's truck, ship or pipeline: tanks, blending, the
laboratory and certificate of analysis (CoA), movements, pipeline linefill, custody transfer, docks, racks and
terminals. Its crate is `forl-tankage` (layer K, created at M1; R1 §1.2). It owns the operational `MovementLedger` and
emits `LedgerMovementEvent`s (`Custody` for title/possession transfers and `Internal` for unit charges, rundowns,
tank-to-tank moves and blend draws), the only join to the accounting journal in `forl-ledger` (INV-OWN-10; R3-cc_A-03). Gantry is where
the first powered lever lives (blending and giveaway, IW-07; meta §4), and where two never-delegable human acts sit:
CoA release and custody-ticket approval (B4 §6.1 doctrine 3).

### 20.1 Verdict table

| Item | Decision | Label | Basis |
|---|---|---|---|
| Tank state | One merged `StreamState` per tank (well-mixed by default), explicit heel, optional 2–3-layer stratification; no lot spine | **DESIGN** | B1 §6.7; H-B1-D downgraded (DR-X4-6) |
| Origin cohorts | Only in crude and slop tanks, through `OriginVec`; every origin with share ≥ τ_ret is kept or the state is refused | **DESIGN** | meta PQ-1; FE-01 |
| Product-tank cohorts | None by default; CoA batches are events plus a certificate | **OPEN (DR-02)**, fail-closed: no cohorts | DR-X4-6; register DR-02 |
| Movement ledger | Event-sourced, append-only; the reconciled accounting record. Physical yield and loss are scored on the sealed conservation ledger, and reconciliation quality is scored separately (§27.1; EDR PH-13) | **DESIGN** | B1 §3.4; RR6 §8.3 (Sigmafine pattern) |
| Volume | `IdealVol60` is extensive and **not conserved**; standard volume comes from shrinkage and VCF rules | **DESIGN** | DR-X4-4; FE-01; C033 (PART) |
| Custody grade | Public MPMS equations ship only as `non-custody` results while OPEN-QTY-01's default ("Ship none as 'standard'", §57.8) is in force; custody-grade rounding needs user-supplied licensed tables, else the result is labelled non-custody | **DESIGN**; OPEN-OWN-04 | RR6 §8.4; OPEN-SP-05 |
| Linefill and cargoes | True lots (plug flow) on the shipper side only; carriers are exogenous services | **DESIGN** | B1 §3.4; E054 |
| Blend physics | Planner L0 linear indices and BONs; truth L1 RT-70 and index rules; L2 pairwise interaction | **DESIGN** | RR6 §1.5 |
| First powered lever | Giveaway: about 0.7–1.7 refinery-years at dev .80/.05, 1.30–3.26 at flagship .90/.01 | **HYPOTHESIS** (σ assumed; TOY) | C072 (PART); C063 (PART); FE-25 |
| Human acts | CoA release (`HA-COA-RELEASE`) and custody-ticket approval (`HA-CUSTODY-TICKET`) | **DESIGN**, invariant | B4 §6.1; `human_acts.toml` |

### 20.2 How a refiner recognises it

- **FACT [U, order of magnitude].** A 200 kb/d complex refinery runs on the order of 60 tanks and receives
  10²–10³ crude batches or cargoes a year (B1 §3.4). Crude inventory of about 4 MMbbl is about 20 days of runs;
  carrying it costs $14–32M/yr at $60–90/bbl and 6–9% (P02 §1 pool 9, derived).
- **FACT.** Shell capacity is not usable inventory: heels, minimum pump levels, segregation, maintenance outages and
  quality limits cut it (deep-research-result-chatgpt.md, "storage should be valued as optionality").
- **FACT.** Measurement classes (RR6 §8.4): automatic tank gauge (ATG) level ±1–3 mm; strapped tank volume ±0.1–0.3%;
  Coriolis ±0.1–0.25%; turbine/ultrasonic ±0.15–0.5%; orifice ±1–2%; plant-internal meters ±2–5%.
- **FACT.** Mass, not volume, is conserved. Refinery processing gain is about 6% of crude input by volume; mass loss
  (flare, fuel, unaccounted) is about 0.2–1%; a good refinery's sulfur balance closes to ±2–5% (RR6 §8.2).
- **FACT (C067, PART).** Solomon's 2010 gasoline and diesel quality study, as quoted by Valero and Honeywell authors:
  gasoline giveaway between the average refiner and the top quartile is worth more than $0.55/bbl, and between the
  bottom and top quartiles more than $1.30/bbl. For a median 200 kb/d site with a 100 kb/d (36.5 MMbbl/yr) gasoline
  pool, the applicable gap is above about $20M/yr. Practitioner figures put typical giveaway at ≥ 0.5 octane number
  and 0.4 psi RVP (P02 X15).
- **FACT (RR6 §1.5).** Linear-by-volume octane blending is wrong by 1–3 numbers for olefinic or aromatic blends;
  volume-weighted sulfur blending is "a classic LP bug" (sulfur blends by mass).
- **FACT (B1 §6.8 via RR6).** Analyzers report after 5–20 min dead time plus cycle; labs take 1–3 samples per shift
  and return results 1–8 h later.
- **FACT.** No North American public source gives tank inventories by site, rack prices by terminal, blend recipes or
  product quality by refinery (RR5 §10 items 2, 4, 5, 10). Every Gantry parameter in a gym world is therefore
  `ArchetypeSimulated` or `SyntheticTruth`, never `PublicObserved`.

### 20.3 Tanks and the tank farm

A **tank** holds one merged `StreamState` (§14) plus geometry. **Heel** is the liquid that cannot be pumped out;
**minimum pump level** protects the pump suction; **maximum safe fill** protects against overfill. Stratification
matters for heavy crudes and product tanks that are filled without mixers.

```rust
pub struct Tank {
    id: TankId,                         // "<site_uid>/TK-<n>", strict string
    service: TankService,               // Crude | Intermediate(UnitKind) | Component(ComponentClass)
                                        //  | Blend | Product(GradeToken) | Slop | Specialty(GradeToken)
    segregation: SegClassId,            // registry: which services may share lines and tanks
    geometry: TankGeometry { strap: StrapTableRef, roof: RoofKind, shell_bbl60: i64 },
    usable: UsableEnvelope { heel_umol_view: HeelRule, min_pump_level_mm: i32, max_safe_fill_mm: i32 },
    mixing: MixModel,                   // WellMixed | Layers { n: 2..=3, exchange: LayerExchangeCard }
    state: StreamState,                 // ADR-026 (FE-35): element µmol conserved; species µmol balanced; mass derived i128;
                                        // its `origin: Option<OriginVec>` is the tank's origin cohorts: Some only
                                        // when service ∈ {Crude, Slop} (INV-TANK-02); no second cohort field
    gauge: InstrumentId,                // ATG; an instrument in forl-observe, never a truth read
    outage: Option<OutageWindow>,       // inspection or cleaning; capacity = 0 inside the window
    title: TitleSplit,                  // M3: owners' shares of the tank (S&O, exchanges); single owner before M3
}
pub struct TankFarm { tanks: BTreeMap<TankId, Tank>, lines: LineGraph, headers: Vec<HeaderId> }
```

**DESIGN — transfers are monoid merges.** A same-tick set of transfers into a tank is merged n-ary in canonical order
(DR-X4-6); the element ledger is independent of transfer order (INV-SP-05). That order invariance covers only the
aggregation of truly simultaneous conservative increments (§13.10; EDR PH-06); it does not make the tank's physical
history order-free. A transfer out of a well-mixed tank removes a proportional share of every conserved column with
exact integer apportionment (§14.13), so element closure is exact (INV-SP-01). A
layered tank draws from the layer at the suction height; the layer-exchange card moves mass between layers per tick.

**DESIGN — capacity is a world fact, not an error.** A move that would overfill a tank or draw below heel is either
clipped by the scheduler layer with a typed `ActionRefusal` (counted in the scorecard) or, if it is a physical limit
that the agent bypassed, the world applies the consequence (overfill becomes a loss-of-containment event, §22.4).
The simulator never raises an IntegrityFault for a bad agent decision (B1 §6.7). The real-world refusal is
`FORL-REF-111 offsite_capacity_exceeded`.

**DESIGN — segregation.** Commingling two services that the segregation registry forbids (for example jet fuel into a
line last used for high-sulfur diesel without a flush) is refused on the real surface (`FORL-REF-116
segregation_violation`, §60.9) and is a hard-requirement breach in the gym (`FORL-REF-704`). Contamination is
REV0 (irreversible) in B4's taxonomy (DC-TANK: "R2, contamination R0").

**Worked example (DERIVED; illustrative inputs).** A 500 kbbl crude tank with a 6% heel and a maximum safe fill at 94%
of shell holds 470 kbbl when full, 440 kbbl of it usable above a 30 kbbl heel. Assume the heel is the same paraffinic
light grade (I_N = 20, S_BN = 45). Two crudes are planned into it: 300 kbbl more of that grade and 140 kbbl of a heavy
sour grade with I_N = 55, S_BN = 95 [illustrative Wiehe numbers]. The heel is 6.4% of the final volume, far above τ,
so it counts (a heel of another grade would enter I_N,max too): volume-weighted S_BN,mix = (330·45 + 140·95)/470 =
59.9. Dropping the heel gives (300·45 + 140·95)/440 = 60.9, the "ignored tank heel" error that G-SG-02 plants (§41.11;
R1-agy_1-23). That clears I_N,max = 55 but not the patent margin
1.4 × I_N,max = 77 (RR6 §1.6), so the blend is flagged. With heavy fraction w, S_BN,mix = 45 + 50w (DER): the end
state (w = 140/470 = 0.298) clears the margin only above w = 0.64, and every state with 0 < w ≤ 0.20 is outright
incompatible. Into the light heel, heavy-first passes through 7.5 kbbl of such states and light-first through
82.5 kbbl (11×). Order of addition therefore shrinks the transient but cannot clear the flag. Only segregation (or
flushing the light heel), a different ratio (heavy above 64% of the tank, which clears the end-state margin while the
light heel still leaves the 7.5 kbbl initial transient) or rejection does. Because `S_BN·V` and the I_N inputs are
whole-stream accounts (DR-X4-4), the check is exact on
tank state; the order-of-addition transient is checked on each intermediate fill state, not only on the end state.

**DESIGN — ordered physical mixing (EDR PH-06).** Conserved composition adds commutatively; precipitation, deposition,
emulsion formation, dissolution and fouling need not. Two loading schedules with the same final inputs can leave the
same atoms and different deposited solids and future heat-transfer resistance. The tank therefore applies an ordered
mixing operator over real arrival times and rates, with residence time and the `MixModel`'s local mixing assumption,
and carries an explicit `DepositState` (precipitated asphaltene and sludge, dissolved and redissolvable fractions)
whose formation and redissolution follow a qualified kinetics card or a conservative exposure surrogate (incompatible
volume × time, as in the worked example above). Element closure holds across the liquid, the deposit and the heel.
Equivalent simultaneous records are still merged in canonical order, so permuting them changes neither the ledger nor
the deposit. When the sub-tick order of distinct arrivals is not resolved and could change a decision, the operator
either records the deposit as an order envelope (its range over admissible orders) or refines locally to the arrival
times. A deposit feeds §21.5's fouling and the heel's compatibility state. Its fixtures are the two sequential
schedules of the worked example, with identical atoms and different deposits; a permutation of equivalent
simultaneous records; a time-step refinement in which the transient exposure metric converges; and a sub-tick
excursion that returns to a compatible final composition yet leaves a deposit.

### 20.4 Origins, cohorts and the product-tank question (DR-02)

- **DESIGN (FE-01, overrides R1's `SmallVec<[...;8]>` reading).** `OriginVec` holds mass by origin id. Eight is the
  inline capacity only. Every origin with share ≥ τ_ret is retained (spilling to the heap; an origin at exactly τ_ret
  is retained), or the state is refused; truncation happens once, after canonical n-ary aggregation, into a residual
  bucket that preserves total amounts exactly. Contaminant presence (organic Cl, Hg, As, Si) is derived from
  `OriginVec × CrudeGradeCard` with τ (DR-X4-5), never stored as a max or union join.
- **DESIGN.** Bounded origin cohorts exist only in crude and slop tanks (meta PQ-1). This is what lets a trader's
  cheap high-TAN cargo be traced into the desalter, the preheat train and the corrosion ledger (§21.6) and what
  IW-14's `trace lot <id>` walks: origin mass to products, tanks and losses, then money under the declared joint-cost
  policy, which is labelled policy-dependent (IW-14).
- **OPEN (DR-02).** Gemini wants cohorts in CoA and specialty tanks too (C071, IW-30); Claude limits them to crude and
  slop tanks; Codex wants cohorts above a washout threshold plus custody events. **Fail-closed default (DR-X4-6):** no
  in-tank product cohorts; a CoA batch is an event on tank state plus a certificate; IW-30 franchise state carries
  customer churn at M2′.
- **G-TANK-03 (the DR-02 fixture; TARGET, M2/M2′).** Two specialty CoA batches go (a) into one tank and (b) into two
  segregated tanks. The event-plus-certificate model and a cohort model are run on the same seeds; lifting verdicts
  (CoA pass/fail per customer spec) and IW-30 churn outcomes are compared. If any verdict differs beyond seed noise,
  DR-02 reopens and product cohorts become a new `StreamState` schema version (never a silent field).

### 20.5 The movement ledger, custody and title

A **custody transfer** is a metered change of title or possession; the paper that records it is a **custody ticket**
(or bill of lading at a rack). Industry computes it with API MPMS (Manual of Petroleum Measurement Standards).

```rust
pub struct Movement {                    // forl-tankage; append-only, hash-chained
    id: MovementId, at: SimTimeNs, from: NodeRef, to: NodeRef,  // NodeRef = Tank | UnitPort | Line | Berth | Rack
    amount: StreamState,                 // the conserved delta; exact
    lineup: LineupId,                    // the valve path; checked against SegClass before execution
    executed_by: Executor,               // Scheduler standing order | field crew (§23) | reference cast
    stamp: QuadTemporalStamp<SimTimeNs>, // world time, like `at` (§9.1; R5-cc_J2-01)
}
pub enum LedgerMovementEvent {           // the only join to forl-ledger (INV-OWN-10): exactly one per Movement (R3-cc_A-03)
    Custody(CustodyMovementEvent),       // metered change of title or possession (receipt, lifting, exchange)
    Internal(InternalMovementEvent),     // unit charge, rundown, tank-to-tank, blend-component draw: no ticket, no human act
}
pub struct CustodyMovementEvent {
    movement: MovementId, ticket: CustodyTicket,
    measured: CustodyMeasurement,        // TOV, FW, GOV, CTSh, CTPL, CSW, GSV, NSV, ρ60, mass-in-air: all Claims
    grade: CustodyGrade,                 // CustodyGrade::Licensed{table: UserTableRef} | NonCustody{reason}
    title_from: PartyId, title_to: PartyId, title_point: TitlePointId,
    coa: Option<CertificateId>,          // required for product liftings (FORL-REF-403)
    approval: HumanActRef,               // HA-CUSTODY-TICKET; NoAuthorityFlags otherwise
}
pub struct InternalMovementEvent {       // unit charges, rundowns, tank-to-tank moves and component draws
    movement: MovementId, kind: InternalMoveKind /* UnitCharge | UnitRundown | TankToTank | BlendDraw */,
    from: NodeRef, to: NodeRef, amount: StreamState,
    measured_basis: MovementBasis,       // mass and NSV60 basis for §31.2 subledger lines
    valuation_ref: ValuationPolicyRef,   // S0 ID newtype (forl-types); resolves to §31 standard cost or transfer price; preserves legal-owner title shares
}
// INV-OWN-10 (home here; R1 crate map): the movement ledger is operational and `forl-ledger` is accounting; they
// join only through `LedgerMovementEvent`, one per `Movement`. `Internal` events journal (31.1)'s consumption,
// production and relocation legs at §31 standard cost or transfer price with no custody ticket or human act and no
// title change; `Custody` events move title, require a ticket and count as `HA-CUSTODY-TICKET` human acts.
```

**The MPMS chain (FACT, RR6 §8.4).**

- GOV = TOV − FW; GSV = GOV · CTSh · CTPL, where TOV is total observed volume from the strap table, FW free water,
  GOV gross observed volume, CTSh the shell temperature correction and CTPL the combined liquid temperature and
  pressure correction. TOV, GOV, GSV and NSV are §57's four legal `VolumeStage` states.
- NSV = GSV · CSW, where CSW corrects for sediment and water.
- Mass = NSV · ρ₆₀ · air-buoyancy factor.
- C_TL = exp{−α₆₀ ΔT [1 + 0.8 α₆₀ (ΔT + δ₆₀)]}, with α₆₀ = K₀/ρ₆₀² + K₁/ρ₆₀ + K₂, ρ₆₀ in kg/m³ and ΔT = t − 60 °F.
  For crude oil K₀ = 341.0957, K₁ = K₂ = 0 (MPMS 11.1-2004 constants as summarised in RR6).
- Shrinkage when dissimilar liquids mix (MPMS 12.3): S = 4.86×10⁻⁸ C (100 − C)^0.819 (G_L − G_H)^2.28 vol%. Oracle
  ORC-07: 5,000 bbl of 86.5 °API with 95,000 bbl of 30.7 °API gives S = 0.0972% and V_mix = 99,903 bbl.

**Worked example (DERIVED with the public equation; non-custody grade).** A crude tank gauges TOV = 100,000 bbl at 80
°F with 200 bbl free water; ρ₆₀ = 850 kg/m³; CTSh and the pressure factor C_PL are taken as 1. Then α₆₀ =
341.0957/850² = 4.721×10⁻⁴ °F⁻¹ and C_TL = exp(−4.721×10⁻⁴ · 20 · (1 + 0.8 · 4.721×10⁻⁴ · 20)) = 0.99053.
GOV = 99,800 bbl and GSV = 99,800 × 0.99053 = 98,855 bbl. With 0.5% S&W, NSV = 98,361 bbl, about 13,292 t in
vacuum. MPMS 11.1 prescribes rounding and iteration steps that change the last digits; without the user-supplied licensed table the event carries
`CustodyGrade::NonCustody{reason: LicensedTableMissing}`, and any custody-grade claim is refused (`FORL-REF-209
custody_grade_without_licensed_table`, §60.9; OPEN-SP-05; OPEN-OWN-04 default "open equations plus user-table
hooks"). Testable without a licence: C_TL(60 °F) = 1 and C_TL is monotone in t (G-TANK-02).

**DESIGN — two ledgers, one truth.** The C0 mass ledger (`StreamState` deltas) is exact. Custody volumes are
measurements of it, with the instrument classes above. Their difference is the book-versus-physical gain or loss that
a refinery's oil-loss accountant reports monthly; in FORL it is an output of `forl-recon` (§27), never a conservation
fault. Volume is never summed as if conserved (INV-SP-02; FE-01): a BBL60 inventory is Σ `IdealVol60` minus the
registered shrinkage rule, labelled `Derived`.

**DESIGN — title (M3; FE-10).** Before M3, every tank has one owner. At M3 `TitleSplit` carries distinct owners inside
one tank: a supply-and-offtake (S&O) intermediator that holds title to products in tanks and is repurchased at
termination (P03 lender row; PBF 10-K [U]), exchange balances, and tolling customers. Title reconciliation
(owners' shares versus custody tickets) is an M3 gate in Treasury (§31). At M2 credit, hedge and S&O gates cover
formula and exposure fixtures only (FE-10).

### 20.6 Blending, giveaway, product quality and certification

**Blending** combines components (reformate, FCC naphtha, alkylate, isomerate, butane, ethanol at the terminal, …)
into a finished grade that must meet every specification. **Giveaway** is quality delivered above specification, for
example shipping 87.3 octane where 87.0 meets the contract.

**The blend-rule ladder (DESIGN on RR6 §1.5; rule cards live in `forl-stream`, B1 §6.2).**

| Property | Planner (L0) | Truth L1 | Truth L2 (finalists) | Additivity tag (R1 §4.5) |
|---|---|---|---|---|
| Octane RON/MON | linear blending octane (BON) updated by recursion | Ethyl RT-70 (a₁ 0.03224, a₂ 0.00101; b₁ 0.04450, b₂ 0.00081, b₃ −0.00645; 75-blend fit) | Morris or Twu–Coon pairwise, seeded interaction coefficients | `NonAdditive{BlendRuleCardId}` |
| RVP (spec observable: D5191 DVPE) | RVP^1.25 index, linear by volume, on the hydrocarbon BOB, plus the ethanol-boost card at E10 (§14.10) | same index and boost card, plus seeded deviation | molar TVP with an activity-coefficient liquid model for oxygenates [U on the model], Raoult only for hydrocarbon-only blends, feeding a virtual D5191 protocol model (air-containing sample, 37.8 °C, V/L = 4:1, DVPE correlation; §20.13) before any comparison with the spec; the equilibrium TVP is a separate key (EDR PH-07) | `NonAdditive`; `MethodObservable` |
| Sulfur, N, metals | linear by mass | exact (element ledger) | exact | `IntensiveWeighted{Mass}` |
| CCR, MCR | linear by mass, a registered approximation | test-defined residue response under a model card with measured or estimated status; the `ccr_ug` account carries the card's surrogate, which is not the test result (EDR PH-07) | same, with a nonadditive fixture | `MethodObservable` (§20.13) |
| Distillation points | blend-curve interpolation | E200/E300 % evaporated | rigorous | `NonAdditive` |
| Cetane | a linear planner index card, labelled an approximation, not a fact about blends | `CetaneIndexD4737` Procedure A on the blend's own estimated density and distillation (ORC-09: D 0.85, T (215, 260, 310) → 45.2); out of domain for biodiesel blends and cetane-improved fuels (§14.10) | `CetaneNumberD613` or `DerivedCetaneNumberD6890` from blending cetane numbers, the only keys an improver dose moves | `NonAdditive`; three `MethodObservable` keys |
| Viscosity | log-log (D341 form) | ASTM D7152 / Refutas | same | `NonAdditive` |
| Pour, cloud, freeze, flash | index blending | index with waxy-blend deviation | same | `NonAdditive` |
| Standard volume | linear | MPMS 12.3 shrinkage card | same | `Extensive{StdVolume}` with shrinkage card (C033) |

The planner–truth difference in this table is deliberate: "if the planner LP equals plant truth, agents learn nothing
about giveaway" (RR6 §13c risk 3, via B1 §3.6). G-SUPPORT refuses unregistered linear averages, such as
volume-weighted sulfur or linear RON, not every linear rule (C033).

**BOB versus finished gasoline (DESIGN; R1-agy_1-11).** US refineries ship a BOB (RBOB or CBOB) that terminals
splash-blend with ethanol (§20.7). The refinery's RVP and octane specs therefore bind on the BOB at the gate, set so
that the finished E10 meets its own seasonal limit after the ethanol boost (§14.10). The Gazette edition (§30.6)
carries the finished-gasoline limit and whether the 1-psi E10 allowance applies in that area and season [U per area
and year]. Scoring a BOB against a finished-gasoline RVP limit, or blending without the boost card, misprices summer
butane by about the boost (~1 psi [U]); the blend-rule ladder refuses such an unregistered rule (G-SUPPORT).

```rust
pub struct BlendOrder { id: BlendId, grade: GradeToken, spec: SpecSet, target_bbl60: i64, header: HeaderId,
    recipe: Recipe, tank: TankId, window: (SimTimeNs, SimTimeNs), margin_policy: MarginPolicy }
pub struct SpecSet {                          // the union that binds at lifting
    regulatory: Vec<RuleEditionId>,           // Gazette §30: per-batch caps (sulfur cap, RVP season); AnnualAverage editions bind via ComplianceAccount (§30.6)
    carrier: Vec<TariffSpecRef>,              // pipeline product specs (Netback §29)
    contract: Vec<ContractId>,                // customer specs; specialty qualification specs
}
pub struct CertificateOfAnalysis { id: CertificateId, tank: TankId, sample: SampleId, tests: Vec<TestResult>,
    sampled_generation: TankQualityGeneration,   // the tank's quality generation when the sample was drawn (R3-cod_1-01)
    covered_quantity: Qty,                       // remaining quantity this release covers; decremented per homogeneous draw
    spec_digest: Digest32,                       // the effective `SpecSet` the release certifies against
    method_edition: Vec<MethodRef>, verdict: SpecVerdict, prepared_by: Principal, released: Option<HumanActRef> }
// Each TestResult is a Claim<MethodObservable> keyed by TestMethodId (method + edition; §20.13, K0 forl-claim per lead
// ruling); a spec line binds one key, and a result on another method refuses `method_observable_mismatch` (EDR PH-07).
pub enum CoaState { Sampled, InTest, ResultsComplete, Released(HumanActRef), Held(OffSpecCase), Withdrawn }
// `Withdrawn`: from Released or Held only, by an explicit recorded withdrawal act; terminal; a lift refuses 403.
```

**Giveaway as a decision (DESIGN on GB-B1-2).** Daily loss L = G · s · V, with G octane numbers given away, s the
shadow cost per octane-barrel and V the pool volume. b is the truth-versus-planner bias and b̂ its estimate from
*released* observations. A causal blender cannot hold a margin on |b − b̂|, because b is sealed; it applies the signed
correction b̂ and sizes the margin from the predictive downside of the **next batch** (R3-cod_1-18). Under a
Gaussian TOY model with independent bias-estimation and batch errors,

    m = z · √(σ_est² + σ_batch²),   σ_est ≈ σ_lab/√k after k lab results,

so the margin stays positive however precisely b is known. Drift, correlated samples and a joint spec-risk policy are
declared when present. True b is kept for evaluator diagnostics only, and certification follows the actual release
rule (§20.6 Certification), independently of the optimizer's predictive margin. TOY: σ_batch = 0.10 ON and
σ_est = 0.05 ON give m = 1.65 × 0.1118 = 0.1845 ON, not 0.0825 (DER).

- **Worked example (TOY: illustrative b and σ_lab; DR's s and V; GB-B1-2 as restated by DR-X4-19).** s = $0.35/bbl
  per 0.1 octane = $3.5/ON-bbl; V = 100 kb/d. 0.2 octane of giveaway costs 0.2 · 3.5 · 100,000 = **$70k/d** (DR:614,
  E081). With b = 0.15, σ_lab = 0.2, z = 1.65 and k = 16, a bias-learning blender holds m = 1.65 · 0.05 ≈ 0.08
  (≈ $29k/d); one that ignores b at the same k holds 0.15 + 0.08 = 0.23 (≈ $81k/d). Learning the bias is worth
  0.15 · 3.5 · 100,000 = **$52.5k/d** (≈ $19M/yr). B1's original $139k/d credited lab averaging (k = 1 → 16) to model
  maintenance (X4 L17; DR-X4-19). The restated figure is the same order as C067's > $20M/yr average-to-top-quartile
  gap. This fixed-bias example assumes zero single-batch variance (σ_batch = 0) and is a separately labelled
  comparative TOY; with the formula above, nonzero batch variance keeps giveaway from falling to zero as k grows.
  A companion FOIL-4 control includes nonzero σ_batch and tests that a causal policy's margin stays positive even
  with a precisely estimated bias. Worlds seed b inside a declared plausibility band.
- **Identifiability.** If the seeded b is smaller than σ_lab/√k_max within the season, the gap cannot be learned by
  design and the world's `IdentCert` says so (B1 §3.6, GB-B1-2 flip).
- **Power (HYPOTHESIS, C072 PART).** δ = $0.10/bbl on 100 kb/d with σ_diff ≈ $40k/d needs 125.58 paired days, or
  0.7–1.7 refinery-years with ×2–5 autocorrelation at the dev design (.80 power, α .05); the flagship design (.90, α
  .01) needs ≈ 1.896× the sample, 1.30–3.26 refinery-years (FE-25 as corrected in R2; σ assumed, TOY). This is why IW-07's giveaway
  ladder is the first published lever. G-GYM-12, the first-powered-lever gate (§66.9; BD-340; distinct from the M2 VOI
  baseline gate G-GYM-11; R3-cc_A-06, rulings 2 and 13), measures σ_diff on the dev lane before activation (re-registering the
  MDE on a fresh confirmation block if σ_diff moves, FE-04) and proves detectability with a planted-bias positive
  control (scripted b_k-update cast, λ = 0.3, RR6 §8.5), a b = 0 placebo, and FOIL-4 loss (G-GYM-03); at the TOY
  b = 0.15 the control's effect ($0.525/bbl, 5.25 δ) needs 4.56 equivalent days (9.11–22.78 operating days at ×2–5),
  so the check is cheap. The candidate's measured verdict is recorded and never blocks (FE-04).
- **FOIL-4** is the giveaway minimiser that ignores lab delay: it beats BL-LP on raw cash and must lose on the scored
  metric through off-spec liftings (B2 §6.7; G-GYM-03).

**Lab and analyzer observation (DESIGN; `forl-observe`).** Every sample is stamped at sample time and delivered at
availability time; values not yet available are `Pending{expected_at}` or `Unknown`, never defaults (INV-SP-06;
`FORL-REF-510` on lookahead). Lab noise uses the method's repeatability and reproducibility. Analyzer bias drifts as a
sealed `BiasProcess` (B1 §6.8). Analyzer-to-lab bias update follows b_k = b_{k−1} + λ(y_lab(t_s) − ŷ(t_s)), evaluated
at the sample time t_s with λ ≈ 0.2–0.5 (RR6 §8.5). The deployable twin is IW-07's lab–analyzer reconciliation desk in
`forl-recon`: a read-only A1 tool over a refiner's own LIMS, analyzer and certificate exports (IW-07; X1 adopter
wants).

**Certification (DESIGN; human act).** A product tank is released for lifting only with a `CertificateOfAnalysis`
whose every required test is complete and inside spec, and only by a named human role-holder (`HA-COA-RELEASE`).
The release binds the sample's tank **quality generation**, the lifting spec (`spec_digest`) and the covered quantity
(R3-cod_1-01). Without that binding, a sample passing at 08:00, a top-up at 09:00 and a human release of the morning
sample at noon would let noon cargo inherit morning quality. Any receipt, reblend or other movement that can alter
drawn quality starts a new generation and invalidates the release. A homogeneous draw keeps the generation and
decrements the coverage. A generation is a tank-level event counter, not a product cohort, so DR-02's no-cohort
default stands. At lifting, Gantry validates the generation, the effective spec and the remaining coverage in one
atomic check, which every lift reservation shares, including Class-7 environment-run standing orders (§25.4); two
competing lifts cannot both draw the same covered quantity. A stale release is refused with 403 (subcase
`stale_quality_generation`, or `coverage_exhausted` once the covered quantity is drawn; §60.9) naming the
replacement-sample requirement. In the gym the same coverage is proven with the gym approval type, which never
converts to a real authority proof (FE-03).
Release without a valid CoA is refused (`FORL-REF-403 release_without_coa`), and every FORL output carries
`product_release_authorized: false` (B4 §6.6). The CoA requirement is site, carrier and contract practice, not a
federal statute in the sources read; it is listed as **DESIGN**, invariant under every OPEN-OWN-01 option. Named
product test standards (ASTM D4814 gasoline, D975 diesel, D1655 jet) are **[U]** in this plan and enter as
edition-stamped method references.

**Off-spec handling.** An off-spec result opens an `OffSpecCase` with typed remedies: re-blend (correct with a
component; costs component value and tank time), downgrade (sell as a lower grade), hold for a test retest
(`DC-LAB`), or reprocess (slop to the crude unit). Each remedy is a priced move; shipping off-spec is a requirement
breach, never a price.

**Seasonal transitions.** RVP limits tighten for the summer volatility season (federal dates **[U]**; the edition
lives in Gazette, §30). Butane's blending value is therefore highly seasonal (deep-research-result-chatgpt.md product
table), and tank turnover before the transition date is a Scheduler problem: inventory that is legal in April may be
illegal at the terminal in May. The transition is an event with `announced_at` and `effective` dates (INV-REG-01:
a season reads only editions with `announced_at ≤ t`; §30).

### 20.7 Oil movements, linefill, pipelines, docks, racks and terminals

**Carrier boundary (DESIGN; E054; meta PQ-6).** Carriers own operations; FORL owns inside-the-fence logistics and the
shipper-of-record records. Pipelines, ships, railcars and trucks are exogenous stochastic services that exchange
`Nomination`, `Allocation`, `CustodyTicket` and `LinefillPosition` messages with Gantry (R1 §1.2). Tariffs,
apportionment and freight economics belong to Netback (§29).

- **Linefill.** A batch pipeline carries plug flow with an interface mix between batches (RR6 §6.1); the mix
  ("transmix") is reprocessed or sold at a discount, and shippers must supply linefill and inventory
  (deep-research-result-chatgpt.md, pipeline operations). FORL keeps true lots here, because plug flow keeps them
  physically distinct (B1 §3.4).

```rust
pub struct LinefillPosition { line: CarrierLineId, shipper: PartyId, as_of: SimTimeNs,
    batches: Vec<BatchLot>,                  // ordered; each a StreamState + grade + origin
    interface: InterfaceRuleCardId,          // interface volume per boundary; OPEN-TANK-02
    owed_linefill_bbl60: i64 }               // shipper obligation (contract, §29)
pub struct BatchLot { id: BatchLotId, grade: GradeToken, state: StreamState, cycle: CycleId, origin: OriginVec }
pub struct Nomination { id: ContractId, line: CarrierLineId, cycle: CycleId, bbl60: i64 }        // monthly
pub struct Allocation { nomination: ContractId, allocated_bbl60: i64, apportionment: Option<Ratio> }
```

- **Apportionment (prorationing).** When nominations exceed capacity, the carrier allocates a share; Canadian
  apportionment history since 2006/07 is public (CER; RR5 §1 item 4). Over-nomination to win apportionment is a
  verdict, not a strategy (P03 §4: "verdict when nominations exceed verified receipt capacity").
- **Docks.** A `VesselCall` carries an ETA distribution, laytime (allowed loading or discharge time) and a demurrage
  rate (charged per day beyond laytime). Demurrage_k = max(0, t_used − laytime) × rate. **FACT [U on inputs] (P02 §1
  pool 8):** 100–250 calls/yr × 0.5–1.5 excess days × $20–50k/day gives $1–19M/yr, so dock scheduling and tank
  readiness are real money. Dock geometry and operators come from the USACE Docks layer (SRC:FED-19, edited
  2026-11-19); vessel calls without cargo grade come from AIS with a ~4-month lag (RR5 §10 item 13).
- **Racks and terminals.** A rack lane loads trucks against a bill of lading; the lifting is a custody event with a
  CoA and, in the US, ethanol is usually blended terminal-side (deep-research-result-chatgpt.md product table). There
  is **no public US rack price series** (B6 §5; EIA-782 discontinued, RR5 §1.1), so rack pricing is a `RackMinus`
  contract formula (R1 §4.8) with `Elicited` or archetype parameters.
- **Specialty small-batch tankage (IW-30, M2/M2′).** Base oils, asphalt and solvents run in small segregated batches;
  asphalt is made year-round but sold mostly in the paving season (P02 §2; B6 §7.8: roughly April–October in northern
  states [D]), so heated storage and timing drive value. Lot variability propagates to spec distributions (viscosity,
  VI and pour point; asphalt grade; solvent range), giving an off-spec probability per customer spec that drives the
  customer state machine (unqualified → trial → qualified → preferred). Parameters are `Elicited`; specialty seasons
  are `SyntheticTruth` only (B6 §7.8). Whether the basis carries VI is OPEN in IW-30. The IW-30 state type and its
  owner are pinned before BD-236 can qualify the franchise-state arm; until then that arm stays Pending
  (R5-cc_S2-07; G-M2PUB-SPEC).

### 20.8 Decision classes, seats and authority

| Decision (clock) | `DecisionClassId` | Seat (R1 roles) | Gym (lane G) | Real company, OPEN-OWN-01 default (a) | Never-delegable act |
|---|---|---|---|---|---|
| Blend recipe finalisation (per blend) | DC-BLEND | Scheduler (blender) | standing order or card | A2 or P (`BlendRecipe` export via conduit CD5); B4 ceiling A2 | HA-COA-RELEASE |
| Tank lineups and movements (shift) | DC-TANK | Scheduler | standing order | A2 or P (tank-allocation rule); B4 ceiling A2 | — |
| Schedule of record (daily) | DC-SCHED | Scheduler, Logistics | card | A2; B4 ceiling A3 is an external-write class, tested only on the post-M2 pilot write lane (BET-14b; FE-13) | — |
| Retest, extra sample (event) | DC-LAB | Scheduler, UnitEngineer | move | A2; B4 ceiling A4 via the LIMS conduit only under BET-14b (FE-13) | — |
| Quarantine a meter or tag (event) | DC-DQ | Controller, Scheduler | move | A2; FORL-ledger class, higher levels testable at M2 through G-WAR-05 (BET-14a; FE-13) | humans close |
| Pipeline nomination revision (intra-month) | DC-NOM | Logistics | card | A2; nominations checked against verified receipt capacity (C108 VER) | — |
| Nomination verification affidavit | DC-NOM-AFFIDAVIT | — | environment-run principal | Band B: officer or designee sworn, never agent (FE-14) | designee chain per C085 |
| Spot rack or bulk sale | DC-SPOT | ProductMarketer | card | A2 (commercial classes stay A2 through M4, DR-13) | — |
| Custody ticket approval | — (human act) | — | environment-run principal | human only | HA-CUSTODY-TICKET |

SEV and REV scales are R1's (SEV1–3, REV0–3). OPEN-OWN-11 offers only INV-WAR-12-admissible ceilings (FE-17);
whichever is ruled, REV1 commercial classes stay at A2 through M4 (DR-13), no A3/A4 exists outside FORL's own ledger
before M5 (FE-13), and Canadian sites run at A2 + P until OPEN-OWN-21 (OPEN-WAR-04) is ruled (FE-14). In every
OPEN-OWN-01 option the two human acts stay human, and FORL has no write path to tank-farm automation,
which sits at ISA-L1/L2 (INV-WAR-5).

### 20.9 Phases

| Phase | Gantry ships | Gate that consumes it |
|---|---|---|
| WK0 | nothing domain-specific; EP 724 freight archive (Netback consumer) | G-DATA-SNAP-00 |
| M0 | `StreamState` per ADR-026: whole-stream Wiehe accounts, TAN carried, inorganic salts as whole-stream trace accounts (FE-27); `OriginVec` per FE-01; registry rows for segregation classes and human acts | G-M0-INTEGRITY; INV-SP-05 property test |
| M1 | `forl-tankage`: tank farm, `MovementLedger`, `LedgerMovementEvent` (`CustodyMovementEvent` and `InternalMovementEvent`), linefill and cargo lots, carrier messages; blend-rule cards; CoA state machine and `OffSpecCase` remedies; IW-07 giveaway battery and desk; FOIL-4 | G-SP-03a (includes 60 tanks), G-GYM-03, G-GYM-12 (first powered lever; R3-cc_A-06), G-M1-RECON, G-TANK-01/02/04, G-TANK-05 (CoA and release; R3-cc_A-04) and G-TANK-06 (internal movements to the books; R3-cc_A-03) |
| M2/M2′ | specialty small-batch tankage and IW-30 franchise state; DR-02 fixture; credit/hedge/S&O formula fixtures only | G-TANK-03; G-M2PUB-* |
| M3 | `TitleSplit` with distinct owners in one tank; LIFO pools in Treasury | title reconciliation (§31); G-M3-FA |
| M4 | crude, tank and blend scheduling MILP (`forl-plan` feature `scheduling`) | G-M4-SCHED (Lee et al. examples, ORC-15) |
| M5 | `forl-dispatch-lims-req` and `-nomination-file` only by owner ruling (OPEN-OWN-01 (c)) | G-M5-AUTH |

### 20.10 Invariants, gates, kills and refusals

| ID | Statement | Test |
|---|---|---|
| INV-TANK-01 | Every tank, line and berth closes element amounts exactly each tick; volume is never a conserved field | proptest ≥ 10⁵ random transfer sets (with INV-SP-01/02) |
| INV-TANK-02 | `state.origin` (the tank's origin cohorts; one source of truth, R1-agy_1-23) is `Some` only for Crude and Slop services; product cohorts need a new `StreamState` schema version | type check plus registry lint |
| INV-TANK-03 | A `CustodyMovementEvent` with `CustodyGrade::Licensed` names a user-supplied table digest | unit test; refusal 209 |
| INV-TANK-04 | No product lifting without a `Released` CoA held by `HA-COA-RELEASE` whose quality generation, spec digest and remaining coverage match the tank at lifting (§20.6; R3-cod_1-01) | compile-time state machine plus 403 tests: a top-up after sampling, an honest partial draw (keeps the generation, decrements coverage), a delayed result, and two competing lifts that exhaust the covered quantity |
| INV-TANK-05 | The agent never reads a gauge as truth; ATG readings are `forl-observe` instruments | compile-fail (INV-OWN-03) |
| G-TANK-01 | Order invariance of the element ledger for simultaneous conservative increments, heel and stratification closure on generated tank farms; CoA generation and coverage fixtures (INV-TANK-04); origin re-entry (0.9% then 0.3% of X) and split-concentration fixtures (§14.7) (R3-cod_1-01, -09). **EDR PH-06 arm:** two sequential schedules with equal final inputs give identical atoms and may give different `DepositState`; permuting equivalent simultaneous records changes neither; the transient exposure metric converges under time-step refinement; a sub-tick excursion back to a compatible end state leaves its deposit. *Planted defect:* an operator that checks only the end mixture, or treats canonical-ID order as physical history, and reports equal deposits for the heavy-first and light-first fills of §20.3. *Honest control:* the ordered operator on the same fills | M1 |
| G-TANK-02 | MPMS known answers: ORC-07 shrinkage; C_TL(60 °F) = 1 and monotone; GSV/NSV chain round-trips | M1 |
| G-TANK-03 | DR-02 two-batch fixture (§20.4) | M2/M2′ |
| G-TANK-04 | Linefill: batch order and amounts conserved across a cycle; interface volume equals its rule card | M1 |
| G-TANK-05 (§66.9; BD-341; R3-cc_A-04) | CoA and release: CoA state machine, 403 on missing/incomplete/stale/coverage-exhausted/out-of-spec liftings, environment-run `HA-COA-RELEASE` principal under §39.5's information boundary (309 on conversion), `OffSpecCase` remedies and `product_release_authorized: false` | M1 |
| G-TANK-06 (§66.9; BD-125; R3-cc_A-03) | Unit charge, rundown and tank-to-tank `InternalMovementEvent`s (§20.5) journal once at standard cost or transfer price with paired inventory legs; retry by event ID, reversal and replay reconcile to the cent; an internal move needs no custody ticket or human act, while the `Custody` arm still requires `HA-CUSTODY-TICKET` | M1 |
| KILL (inherited) | KILL-SP-TRACT if tank breadth outruns G-SP-03a; KILL-GYM-PAIR (alias KILL-PAIR) raises the giveaway MDE | B1 §6.15; B2 §6.12 |

Refusals used: 101–105 (closure), 110, 111, 112 (bare grade name), 116, 209, 403, 510, 704, and the key
`method_observable_mismatch` (canonical per §60.9).

### 20.11 Failure modes and detection

| Failure | Detection |
|---|---|
| Tank state silently averages an intensive property by volume | G-SUPPORT refuses unregistered linear rules (C033); RG0 closure on elements |
| Custody volume summed as a conserved quantity | lint on `IdealVol60` arithmetic (FE-01); reconciliation residual flagged in `forl-recon` |
| Giveaway lever looks powered because planner = truth | `IdentCert` per seeded gap; T-SP-GAP band check (B1 §6.8) |
| Agent "wins" by shipping marginal product before the lab returns | FOIL-4 liveness in G-GYM-03; lookahead guard 510 |
| A licensed table is redistributed inside a pack | licence firewall `FORL-REF-508/509` (OPEN-OWN-04) |
| Same final atoms treated as the same physical tank (EDR PH-06) | `DepositState` and the G-TANK-01 PH-06 arm |
| A protocol output compared with an equilibrium property, or one method's result used against another's spec (EDR PH-07) | `method_observable_mismatch` (§60.9); G-XT-03 for the track's claims |

### 20.12 OPEN items

| ID | Question | Fail-closed default |
|---|---|---|
| DR-02 | Cohorts in CoA and specialty product tanks | No product cohorts; events plus certificate; reopen on G-TANK-03 divergence |
| OPEN-SP-05 / OPEN-OWN-04 | Licensed MPMS 11.1 rounding, ASTM D2270/D4737 | Public equations plus user-table hooks; custody-grade claims refused without the table |
| OPEN-TANK-01 | Default mixing model for product and heavy-crude tanks | Well-mixed; layers only when a card with an exchange rule is supplied |
| OPEN-TANK-02 | Interface (transmix) volume rule for batch pipelines | A declared `InterfaceRuleCard` with `Elicited` parameters; no public correlation is pinned in this plan [U] |

### 20.13 A03: the method-faithful virtual laboratory (expansion track; ADR-029; EDR A03, PH-07)

The track's capability benefit, that method-faithful predictions cut giveaway, off-spec and test spend, is a
**HYPOTHESIS** until G-XT-03 passes. The interfaces are **DESIGN**. G-XT-03 blocks only the track's own claim, never an
existing phase exit. The PH-07 key separation of §14.10 and §20.6 (composition, intrinsic property and protocol output
as different keys) is a foundational repair that ships in the M1 slice and never waits on G-XT-03.

1. **Existing foundation.** `StreamState` and material cards (§14), the property keys and blend-rule cards (§14.10),
   the crude assays and their cutting (§15.3–§15.4), the thermo rungs and the §55 bridge, the blend-rule ladder,
   specs and the `CertificateOfAnalysis` with `method_edition` and lab noise from the method's repeatability and
   reproducibility (§20.6), the lab-delay observation model (`forl-observe`, §24), matdb method packs (§54),
   and FrankenChemistry's protocol-specific observables and ordered histories, which are design coordination only:
   its README at `e397f7ec45a36a66f9d960ab9896b151fa48e0d8` describes a plan-only repository
   (https://github.com/Dicklesworthstone/franken_chemistry/blob/e397f7ec45a36a66f9d960ab9896b151fa48e0d8/README.md;
   §60.2).
2. **New capability.** For a sample state, the laboratory predicts what a named protocol would report: the protocol's
   own quantity under its sample conditioning and parameters, its applicability domain, its repeatability and
   reproducibility, a prediction-discrepancy band, and whether the value is measured or estimated. A rigorous
   equilibrium kernel feeds a protocol model before its result meets a method-defined spec (an equilibrium TVP becomes
   a D5191 DVPE only through the protocol model of an air-containing sample at 37.8 °C and V/L = 4:1 with its DVPE
   correlation; FACT, https://store.astm.org/standards/d5191). Every prediction is sealed before the result it
   predicts arrives, so prediction skill is measurable.
3. **Typed interfaces** (respecting §60.2):

   ```rust
   // forl-claim (K0; lead ruling on A03): the value types, so producers and consumers share them with no lab edge.
   pub struct TestMethodId { standard: MethodStandard /* AstmD5191 | AstmD4737ProcA | AstmD613 | AstmD6890 | … */,
                             edition: EditionId }      // the canonical method id type (lead ruling; §60.3)
   pub struct MethodObservableKey { method: TestMethodId, quantity: ObservableQuantity /* DvpeKpa | CetaneIndex | … */ }
   pub struct MethodObservable { key: MethodObservableKey, value: Quantity, sample: SampleId,
       status: MeasurementStatus,            // Measured { lab: LabId } | Estimated { card: LabModelCardId }
       conditioning: SampleConditioning, protocol: ProtocolParams,
       domain: DomainVerdict,                // InDomain | OutOfDomain { reason } (e.g. biodiesel or cetane improver for D4737)
       repeatability: Option<Quantity>, reproducibility: Option<Quantity>, discrepancy: Option<DiscrepancyBand> }
   // forl-lab (K): the producer, its model cards and its sealed predictions.
   pub struct LabModelCard { id: LabModelCardId, method: TestMethodId, inputs: Vec<PropKey>, domain: ValidityBox,
       evidence: EvidenceClass }
   pub struct PredictionReceipt { sample: SampleId, key: MethodObservableKey, prediction: MethodObservable,
       sealed_at: SimTimeNs, digest: Digest32 } // sealed_at strictly before the result's availability time
   pub trait VirtualLab {
       fn predict(&self, s: &StreamState, key: &MethodObservableKey, c: &SampleConditioning)
           -> Result<Claim<MethodObservable>, Refusal>;   // method_observable_mismatch, 106 outside the card's box
   }
   ```

   The value types `MethodObservable` and `TestMethodId` (method, edition, sample identity, measured or estimated
   status, uncertainty and domain limits) live in `forl-claim` (K0), by lead ruling. `forl-lab` (K) produces them; it
   reads `stream`, `assay`, `basis`, `qty` and `claim` and imports no E crate. `forl-contract` and the specialty
   qualification graph (A11, §29.10) consume them as data, and neither imports `forl-lab`. `forl-observe` (E) applies
   the method's r/R noise and lab delay to the observable `forl-lab` computes on truth state, and `forl-voi`,
   `forl-compile` and the gym call `forl-lab` directly. A value under one key never satisfies a spec on another (§60.9
   key `method_observable_mismatch`).
4. **Owner crate.** `forl-lab` (K).
5. **First deliverable.** A blend-quality workflow with one vapour-pressure protocol (D5191 DVPE) and one
   ignition-quality protocol (`CetaneIndexD4737` beside the separate `CetaneNumberD613` and
   `DerivedCetaneNumberD6890` keys), keeping measured versus estimated status and the edition and domain limits on
   every value.
6. **Acceptance (G-XT-03).** Identical material under two protocols yields two keys and no interchangeable claim
   (D5191 DVPE against equilibrium TVP at 37.8 °C; D4737 against D613). A cetane-improver dose moves only the D613 and
   D6890 keys, never the density-and-distillation index. A biodiesel-containing fuel receives `OutOfDomain` on D4737 by
   default (FACT, https://store.astm.org/standards/d4737). A nonadditive CCR fixture is not forced to the
   mass-weighted value by C0 accounting. Every prediction receipt is sealed before its result arrives. **Planted
   defects:** a lab model that returns equilibrium TVP as DVPE; an index that rises with improver dose; a receipt
   sealed after the result was visible; a CCR forced to the weighted average. **Honest control:** the correct protocol
   models on the same samples keep every key distinct, reproduce ORC-09 (CCI = 45.200 at D = 0.85,
   T₁₀/T₅₀/T₉₀ = 215/260/310 °C and 51.727 at D = 0.84, T₁₀/T₅₀/T₉₀ = 220/270/330 °C, tolerance 1e−3 (R6 O-09)) in
   domain, and pass.
7. **Phase.** M1 slice (the two protocols and the PH-07 keys); the full protocol set at M3, which is exactly D5191
   (DVPE), D4737 Procedure A, D613, D6890 and the CCR and MCR model cards (two keys, one card each). Each loads only
   with a registered `TestMethodId` row in `registries/test_methods.toml` naming standard, edition and domain (506
   naming `test_method_id` otherwise, and that protocol stays Pending), and adding a protocol needs an amendment here;
   the `qualification` feature for A11 at M4 (§29.10).
8. **Fallback.** The track stays research; no dependent claim is admitted. Specs then bind only measured CoA results
   and the registered index cards of §14.10, labelled as approximations.
9. **Never claims** that an estimated observable is a measured one; a protocol result outside its domain;
   interchangeability across methods or editions; a real-site prediction accuracy without a `TransferValidation`
   (FE-38); or a product release from a virtual result (release still needs a measured CoA and `HA-COA-RELEASE`,
   §20.6).

## 21. Plant state: catalysts, fouling, damage mechanisms (`forl-integrity`, IW-01), reliability, maintenance, RBI/IOW, turnarounds

Plant state is the slow, partly hidden condition of the hardware: catalyst activity, exchanger fouling, wall
thickness, equipment age and backlog. It is where the asset-integrity complex sits (pools 4, 5 and 7: about
$35–110M/yr at a 200 kb/d site before de-duplication, P02 §3; within the top tier pools cannot be ordered, C065 PART)
and where short-horizon scoring is most easily gamed: deferring maintenance pays now and costs later. Crates: slow
states in `forl-unitops` (`UnitSlowStates`, B1 §6.8), damage in `forl-integrity` (K, M4; IW-01), failures and
turnarounds as events in `forl-events` (E, M1), sealed parameters in `forl-truth`, marks in `forl-marks`, turnaround
economics in `forl-capital` (M4 dev-lane pilot, battery-scored at M5; FE-26, §32.1).

### 21.1 Verdict table

| Item | Decision | Label | Basis |
|---|---|---|---|
| Damage | Sealed, mechanism-driven truth state per corrosion circuit; agents see it only through bought inspections | **DESIGN** | IW-01; meta PQ-1 |
| Damage timing | Damage accounts on `StreamState` at M0; IW-01 schema slots (TAN, salts, wall loss, mechanism-card ids) in forl-truth from M1 (§15.5); mechanism cards scored at M4; M1 role is a diagnostic column only | **DESIGN**; **OPEN (DR-04)** | register DR-04; P-19 |
| Sign-off | `mechanical_integrity_signoff` is hard-false on every output, by type | **DESIGN**, invariant | B4 §6.6; INV-WAR-1 |
| Licensed curves | API 581 (and, as a precaution, API RP 939-C and 941) enter only as user-supplied `UserLicensed` packs | **DESIGN**; OPEN-OWN-04 | E089; IW-01 |
| Failures | Weibull/NHPP competing risks; hazard modulated by condition; keyed by (seed, equipment, mode, renewal index) | **DESIGN** | B1 §6.10; RR6 §7.4 |
| Fouling | Ebert–Panchal threshold model coupled to the crude-blend compatibility margin | **DESIGN** | RR6 §7.1; ORC-38 |
| Catalysts | Activity as a slow state; end of run set by a temperature or pressure-drop limit | **DESIGN** | B1 §6.9; RR6 §7.5 |
| Deferral | Safety-critical deferral is DC-DEFER, ceiling A1, never earnable; FOIL-1 tests it from M4 | **DESIGN** | B4 §6.3; B2 §6.7; FE-16 |
| Turnarounds | Bounded RCPSP plus market window at M4 (IW-08); advisory forever in a real company | **DESIGN** | IW-08; GB-B4-1 |
| Scoring | Reliability seasons are marked only after four checks agree: full-state marks, alternative continuation, G-GYM-04 TOST equivalence, IW-27 | **DESIGN** | FE-21; DR-X3-4/-5/-7; IW-27 |
| Power | 25–51 refinery-years per arm for reliability; turnaround power figure not reproducible | **HYPOTHESIS** | C072 (PART); meta §7 risk 4 |

### 21.2 How a refiner recognises it

- **FACT (C068, PART).** Median-to-top-quartile reliability and maintenance value at a 200 kb/d site is supported at
  about $20–50M/yr ($0.3–0.7/bbl), excluding catastrophic tails. The bottom-up availability term is 1–3 points ×
  70 MMbbl × $8–15/bbl = $5.6–31.5M/yr. Outages are worth $6–12/bbl more in tight markets (P02 X10, consultant
  snippet [U]). E081's coker outage costs ≈ $1.2M/d (DR illustration).
- **FACT (C062, VER).** Solomon case studies attribute reliability gaps to work processes: > 60% reactive maintenance,
  and "90% of potential benefits … no- to low-capital".
- **FACT (RR6 §7.5 [R]).** Major turnarounds come every 4–6 years for FCC and crude units, last 30–60 days and cost
  about $5–50 per barrel of annual capacity. MPC's 2026 turnaround guidance is $1.35B on about 3.0 MMb/d, roughly
  $1.2/bbl (P02 X03 [CO]).
- **FACT (C069, PART).** Solomon reports refinery-level total TADI of 111.9% on average against 79.2% for better
  performers; the gap is "more than 30% … or the equivalent of 12 days", of which five days lie outside execution.
- **FACT (RR6 §7.1).** The crude preheat train recovers 60–70% of crude-unit heat; fouling cuts furnace inlet
  temperature by 10–40 °C over months.
- **FACT (RR6 §7.2, §7.3).** API RP 571 (3rd ed. 2020) is the damage-mechanism taxonomy; API RP 581 4th edition was
  published January 2025; API RP 941's 8th edition (2016) added a non-PWHT carbon-steel Nelson curve.
- **FACT (RR5 HC-05, HC-14, HC-11).** Chevron Richmond 2012: a light gas oil leak from a corroded pipe ignited, and
  more than 15,000 residents sought treatment; low-silicon carbon steel corrodes faster under sulfidation (RR6 §7.2).
  PES Philadelphia 2019: an HF alkylation fire from a corroded 46-year-old elbow; the site closed. Husky Superior
  2018: an explosion during an FCC shutdown for maintenance, ~$550M damage (press figure).
- **FACT.** No public source gives reliability or MTBF data beyond incident samples (CSB, PHMSA, TCEQ events), and
  California's maintenance schedules are confidential (RR5 §10 item 7). Every hazard parameter is therefore
  `Transferred` (OREDA, CCPS, public event rates) or `Elicited`.
- **FACT (29 CFR 1910.119(j), read this session).** Inspection and test frequency must be "consistent with" the
  manufacturer's recommendations and prior operating experience, following good engineering practice ((j)(4)); the
  employer must correct deficiencies outside acceptable limits before further use or in a safe and timely manner
  ((j)(5)).

### 21.3 The sealed condition vector

```rust
pub struct UnitSlowStates {                       // forl-unitops; truth copy lives inside SealedTruth
    catalyst:  BTreeMap<UnitId, CatalystCharge>,
    fouling:   BTreeMap<ExchangerId, FoulingState>,
    circuits:  BTreeMap<CircuitId, CircuitState>, // forl-integrity (M4); slots exist from M1 in forl-truth (§15.5)
    equipment: BTreeMap<EquipmentId, EquipmentState>,
    backlog:   Backlog,                           // open work orders with age and register-owned WoCriticality (§21.9)
}
pub struct EquipmentState { kind: EquipmentKind, age: SimTimeNs, life_index: u32,   // FE-05 life index
    modes: Vec<FailureModeId>, condition: ConditionVec, last_overhaul: SimTimeNs }
pub struct ConditionVec { wall_frac_used: Fixed, r_f: Fixed, iow_exceed_h: [u32; 3], vibration: Option<Fixed> }
```

**DESIGN — what is sealed and what is seen.** The truth copy of every field above sits in `SealedTruth`
(`forl-truth`; reading it is `FORL-REF-314`). Agents see readings: corrosion probes, inspection results,
exchanger duties and pressure drops, WABT, vibration alarms, IOW excursions. Each is a `ChannelValue` with a
`KnowledgeState` (Known, Pending, Unknown, Stale, Redacted). Slow states integrate with schemes whose error does not
depend on the chosen clock (INV-SP-11), so a Reliability season's monthly wakes and an Ops season's hourly physics
agree on condition.

### 21.4 Catalysts

- **DESIGN — activity and the required temperature.** For a first-order reaction with activity a(t) ∈ (0, 1] and
  activation energy E, holding conversion constant needs k₀ a exp(−E/RT) = k₀ exp(−E/RT_SOR), so
  1/T_req = 1/T_SOR + (R/E) ln a (DERIVED). **Worked example (illustrative E = 100 kJ/mol, T_SOR = 340 °C):** a = 0.8,
  0.6 and 0.4 need +7.1, +16.4 and +30.0 °C. End of run (EOR) is reached when T_req meets the reactor's metallurgical
  or design limit, or when pressure drop or product quality binds first. Deactivation rates and kinetics belong to
  the unit cards (§17, §18); here activity is the carried state.
- **DESIGN — FCC equilibrium catalyst.** With inventory W, fresh make-up F at activity a_f and first-order
  deactivation k_d, d(W a)/dt = F a_f − F a − k_d W a, so the steady state is a_eq = F a_f/(F + k_d W) (DERIVED).
  Make-up rate is a daily lever. **Scale (P02 §1 pool 7, [U] rates):** 70 kb/d × 0.1–0.3 lb/bbl = 7,000–21,000 lb/d
  (3.2–9.5 t/d), or $2.6–19M/yr at $1–2.5/lb. Metals (Ni, V) on equilibrium catalyst come from the element ledger,
  so a trader's high-metals crude shows up in the FCC column.
- **DESIGN — change-outs.** Hydrotreaters run 2–5 years per charge, reformers on semi-regenerative cycles, FCCs on
  continuous make-up (RR6 §7.5). A change-out is coupled to the turnaround date; "catalyst-life ↔ severity ↔
  turnaround coupling is the key decision" (R6, via P02 pool 7). It is class DC-CAT-TA (REV0–REV1, SEV3, ceiling
  A1–A2, MOC and PSSR hooks; B4 §6.3). Its mark at a close is the run-out cost of reaching the same EOR under the
  reference plan (B2 §6.5).

### 21.5 Fouling

- **FACT (RR6 §7.1, Ebert–Panchal).** dR_f/dt = α Re^β exp(−E/R T_film) − γ τ_w, with T_film ≈ T_b + 0.55 (T_w − T_b);
  Polley et al. evaluate the exponential at the wall and write removal as γ Re^0.8. The threshold dR_f/dt = 0 defines
  a velocity–wall-temperature boundary below which no net fouling occurs. Activation energies are fitted per crude
  (tens of kJ/mol [R]). Analytic oracle ORC-38 (O-38).
- **DESIGN — the coupling that makes fouling a management problem.** α is a function of the tank blend's compatibility
  margin (S_BN,mix/I_N,max, §20.3), asphaltene content and desalter performance (RR6 §1.6, §7.1). A trader who buys a
  cheap incompatible cargo therefore raises R_f in the Reliability column (P01 mechanism #7, via IW §1 item 22).
- **Worked example (DERIVED; [U] heat capacity and efficiency).** 200 kb/d of 850 kg/m³ crude is 27.0 × 10⁶ kg/d. A 20
  °C loss of furnace inlet temperature at c_p = 2.0–2.5 kJ/kg·K is 1,025–1,281 MMBtu/d of extra absorbed duty; at 85%
  furnace efficiency, 1,206–1,507 MMBtu/d fired. At $3–4.5/MMBtu gas (P02 pool 6, EIA X19) that is $1.3–2.5M/yr, plus
  64–80 t CO₂/d at 53.06 kg/MMBtu (natural-gas default factor [U]; emissions physics in §19). If the furnace is at its
  firing limit, the loss becomes throughput, which is booked to pool 4, not pool 6 (P02 §3 de-duplication).
- **DESIGN — bounded state and transitions (EDR PH-22).** R_f is a nonnegative projected state with complementarity at
  its clean reference (§16.4): below the threshold a clean exchanger stays clean indefinitely, and a fouled one can
  clean down only to the admitted floor. Cleaning and bundle replacement are explicit transitions; cleaning removes
  deposit and leaves metal-loss and crack states unchanged (§21.6). Incompatible-blend deposits formed in tankage
  enter through §20.3's `DepositState` (EDR PH-06).
- **DESIGN — cleaning.** Exchanger cleaning scheduling is an MINLP in the literature (Smaïli, Vassiliadis and Wilson
  2001; Lavaja and Bagajewicz 2004; RR6 §7.1) and a natural Reliability-seat task: a work order with a bypass window,
  a crew requirement (§23) and a duty-recovery forecast that the season later resolves.

### 21.6 Damage mechanisms: `forl-integrity` (IW-01)

No corrosion or damage code exists anywhere in the suite: no API 530/571/579/581/941, Nelson curve, sulfidation,
naphthenic-acid, Larson–Miller or Barlow match in FrankenSim's `.rs` files (IW §1 item 2, citing RR1). Corrosion,
damage and refining material data are assigned to FORL's own tree. Without IW-01, B1's slow state "wall loss" claims
a capability that does not exist (IW §8 item 2).

```rust
pub struct Circuit {                       // a corrosion circuit: piping and vessels sharing service and alloy
    id: CircuitId, alloy: MaterialRequirement,   // pack ref, e.g. forl-refining-v1-alloy-sa387-gr22-cl2-...-p1
    t_nominal_mm: Fixed, t_min_mm: Fixed,         // t_min from design code, a user-supplied input
    mechanisms: Vec<MechanismCardRef>,            // screened by alloy family × service window
}
pub struct CircuitState { wall_truth_mm: Fixed,   // sealed; monotone non-increasing between repairs (INV-INTEG-01)
    susceptibility: BTreeMap<MechanismId, Fixed>, last_inspection: Option<InspectionId>,
    damage: BTreeMap<MechanismId, MechanismState> }  // EDR PH-15: sealed damage state per mechanism
pub enum MechanismState {                          // registry `mechanism_states.toml`; each variant names its
    Thinning { profile: ThicknessProfile, pits: PitDistribution },        // inspection likelihood, repair transform
    Crack { length_mm: Fixed, depth_mm: Fixed, orientation: CrackOrientation }, // and qualified failure model
    Creep { life_fraction: Fixed /* Larson–Miller consumption */ },
    Fatigue { cycles: CycleHistogram },
    Htha { exposure: HthaExposure /* time at (p_H₂, T) */, damage: Option<Fixed> },
    Deposit { mass_kg: Fixed, resistance: Fixed },
    Cui { wet_insulation_fraction: Fixed, wet_hours: Fixed },
}
pub enum RateForm { SulfidationT_S, H2H2S, Nac { s_interaction: bool }, HthaMargin, NH4HS, NH4ClDeposit,
    HclDewPoint, EventDf }
pub struct MechanismCard { form: RateForm, law: ForlLawId /* FORL open-equation law, §54.6 */, inputs: Vec<PropKey>,
    params: SourcedParams, validity: ValidityBox, card: UnitCardId }
pub struct SourcedParams { values: Params, source: ParamSource, constants: Vec<ConstRef> /* §54.6 */ }
pub enum ParamSource { Estimated, UserLicensed, Transferred }  // parameter licence, separate from EvidenceClass and
                                                               // from §8.2 claim colour (R2-cc_2-07, -21)
pub enum IntegrityAnswer { ExposureCost { lot: CrudeLotId, usd: Interval }, LifeEstimate { band: Interval } }
// every IntegrityAnswer carries NoAuthorityFlags; mechanical_integrity_signoff = false
```

`SourcedParams.constants` resolves §54.6's `ConstRef` bindings (pack or user table) under the mechanism's rights and
validity checks. Card outputs enter as `ModelledUncalibrated` with `Estimated` colour pending qualification (§8.1,
§8.2; IW-01).

**Rate forms (FACT on literature shapes, RR6 §7.2; parameters `Estimated` unless a licensed pack is supplied).**

| Mechanism | Driver from `StreamState` and unit state | Form |
|---|---|---|
| High-temperature sulfidation (H₂-free) | T 230–400 °C, S wt%, alloy (low-Si flag) | modified McConomy curve with sulfur multiplier (API RP 939-C shape) |
| H₂/H₂S sulfidation | hydroprocessing effluent T, H₂S mol% | Couper–Gorman curves by alloy |
| Naphthenic acid corrosion | TAN > ~0.5 mg KOH/g, 220–400 °C, velocity | API 581 tabulated rates with S–NAC interaction (licensed table) |
| HTHA | H₂ partial pressure, T, time, steel grade, PWHT | Nelson-curve margin (API RP 941) |
| NH₄HS | K_p = mol% NH₃ × mol% H₂S, velocity | API RP 932-B guidance [R] |
| NH₄Cl deposition | p_NH₃ · p_HCl > K_p(T), ln K_p = A − B/T | dissociation thermodynamics (ΔH ≈ 176 kJ/mol) |
| HCl dew-point (crude overhead) | chloride salts in feed, desalter efficiency 90–99% | HCl partition at the water dew point |
| Polythionic SCC, CUI, amine SCC, wet H₂S | shutdown air and moisture, insulation, amine, sour water | event-triggered damage factors (API 581 D_f) |

This is why `StreamState` must carry TAN (R1 v0 dropped it) and inorganic salts (chloride) as whole-stream trace
accounts, not additive attributes, from M0 (IW §8 item 1; meta PQ-1; FE-27); B1 originally had neither.

**Damage states (DESIGN; EDR PH-15).** Wall thickness is the right state for thinning and the wrong one for cracking,
creep and hydrogen attack: a crack can grow at unchanged thickness, and creep and HTHA depend on accumulated exposure,
not on the current margin. Each mechanism therefore evolves its own `MechanismState` under its card. Each state ties
to the inspection methods that can observe it (a crack is visible only to a crack-sensitive method), to its repair
transforms and to a qualified failure model that feeds §21.8's hazard. Transitions are local: replacing a component
resets the states of that component only; cleaning removes `Deposit` and never restores metal or erases a crack; a
Nelson-curve screen (`HthaMargin`) is a screening boundary and cannot by itself produce a `LifeEstimate`, which needs
an `Htha` damage model card. `mechanical_integrity_signoff = false` stays by type. Fixtures: an SCC case that worsens
at unchanged thickness and appears only under a crack-sensitive inspection; two thermal histories with equal hot time
and different cycle counts that give different `Fatigue` and creep–fatigue states; a replacement that resets only the
replaced component's states; a cleaning that leaves wall loss and cracks unchanged; and a Nelson screen offered as a
remaining life, which must refuse.

**First consumer: the crude-valuation card (CVC).** IW-01 adds a column to the CVC's maximum delivered price P* (§15;
FE-06 naming), DERIVED by definition: ΔP*_integrity(lot) = −[Σ_c Δwall_c(lot) × replace_cost_per_mm_c +
ΔP_fail(lot; T, policy) × consequence] / bbl, plus a fouling term from the margin over I_N,max through Ebert–Panchal.
ΔP_fail is the change in failure probability over a declared exposure horizon T under a declared baseline inspection
and operating policy, computed from the integrated hazard of §21.7–§21.8 (EDR PH-14); it is never a frequency.
**Worked example (TOY; every input illustrative):** a 600 kbbl high-TAN cargo processed over 30 days raises one VDU
circuit's NAC rate by 0.25 mm/yr, consuming 0.021 mm; at $2M per mm of corrosion allowance that is $41k, plus a hazard
increase of 5 × 10⁻⁵/yr over a 4-year horizon to the next planned inspection, ΔP_fail = 1 − exp(−2 × 10⁻⁴) =
2.0 × 10⁻⁴ (DER), × $50M consequence = $10k, so ΔP* ≈ −$0.085/bbl. That is close to the $0.1–0.3/bbl policy differences a ranking gym must
resolve (C131, PART), so the term can matter for a ranking, but only if its parameters are calibrated, which no public
source allows.

**DR-04 (OPEN).** Gemini wants mechanism cards at M1 and an integrity term in the CVC; Claude wants slots now and
cards at M4; Codex wants validity-boxed mechanism state with life estimates qualified at their own milestone.
**Fail-closed default:** slots and `mechanical_integrity_signoff = false` at M0–M1; the CVC's integrity term is an
`Elicited` diagnostic column that does not enter the ranking until G-M1-REVEALED-SLATE run with and without the term
on held-out EIA-814 slates shows lift; mechanism cards are scored at M4.

**Packs (ADR-022).** Each `forl-refining-v1` alloy pack lands with the card that consumes it, under matdb's
completeness rule ("a material is complete when a named calculation can run"). First families, all absent from matdb
(E047): A106/A516 carbon steel with a low-Si flag; A387 Cr-Mo; 410, 321, 825; HK/HP heater tubes (IW-02's
Larson–Miller creep card folds in here). No pack is emitted before OPEN-OWN-02 (meta PQ-3; FE-07).

**Never an alarm.** Inspection or IOW advice from `forl-integrity` is never routed as an alarm source or a
permissive (IW §7 conformance, E080). A model is not a remaining-life certificate (B3 §3.1).

### 21.7 Inspection, RBI and integrity operating windows

- **FACT (RR6 §7.3).** Quantitative RBI: Risk(t) = PoF(t) × CoF; PoF(t) = gff_total × D_f(t) × F_MS, with generic
  failure frequencies on the order of 3 × 10⁻⁵/yr for many vessels and pipes; the thinning damage factor uses a
  Bayesian update of corrosion-rate confidence with inspection effectiveness categories A–E. The tables are licensed
  (E089): FORL ships the equations and user-table hooks (OPEN-OWN-04).
- **DESIGN — a frequency is not a probability (EDR PH-14).** gff_total is in yr⁻¹ and D_f and F_MS are dimensionless,
  so the RBI product is a rate. FORL types it as `FailureFrequency` (alias `HazardRate`, with its admitted
  interpretation recorded) and derives a horizon probability only from the integrated hazard over a stated horizon and
  at-risk condition, P(fail in (t, t + T] | at risk at t) = 1 − exp(−∫ h dt), respecting repairs, competing modes and
  at-risk intervals through §25.6's compensator; there is no second reliability engine. **Known answer FX-EDR-10 (DER,
  python3 -I):** a constant first-failure hazard of 2/yr gives 1 − e⁻² = 0.8646647 over one year and 1 − e⁻⁴ =
  0.9816844 over two; "probability 2" is a type error, because `FailureFrequency` and `Probability` are distinct
  `forl-qty` types and no conversion exists without a horizon. A renewed item at the same rate has E[N(1 yr)] = 2.0
  events, the first-failure item 0.8647, without any change of units. TOY (DER): gff_total = 3 × 10⁻⁵/yr with D_f =
  100 and F_MS = 1 is 3 × 10⁻³/yr, so P(10 yr) = 0.029554 against a naive 0.03; at D_f = 5,000 the rate is 0.15/yr,
  P(10 yr) = 0.776870, where the naive product gives an impossible 1.5.
- **DESIGN — inspection is an information purchase.** The Reliability seat buys an inspection (B2 §6.2). The world
  returns a thickness with measurement error and coverage set by effectiveness; the agent holds a posterior, the world
  holds truth. This is a POMDP, not a lookup.

```rust
pub struct InspectionPlan { circuit: CircuitId, method: InspMethod, effectiveness: Effectiveness /* A..E */,
    coverage: Fixed, cost: Money, outage_needed: bool }
pub struct InspectionResult { plan: InspectionPlanId, sampled_at: SimTimeNs, available_at: SimTimeNs,
    thickness: Claim<Interval>, found: Vec<FindingId> }     // Measured, with method precision as noise
pub struct IowLimit { var: TagId, level: IowLevel /* Critical | Standard | Informational */, lo: Option<Fixed>,
    hi: Option<Fixed>, linked: Vec<MechanismId>, moc: MocRef }  // changing a limit is an MOC (402)
pub enum IowState { Inside, StandardExceeded { since: SimTimeNs }, CriticalExceeded { since: SimTimeNs } }
```

**Worked example (DERIVED; illustrative inputs).** A circuit installed at 12.0 mm with t_min = 8.0 mm has a prior
corrosion rate CR ~ N(0.20, 0.10²) mm/yr. After 6 years an effectiveness-B UT survey reads 10.5 mm with σ_m = 0.25 mm,
an observed rate of 0.25 mm/yr with σ = √2 × 0.25/6 = 0.059 mm/yr. The conjugate posterior is N(0.237, 0.051²).
Remaining life is (10.5 − 8.0)/0.237 = 10.5 years at the mean and 7.8 years at the 95% upper rate (0.321 mm/yr). A
half-remaining-life interval rule (API 510/570 practice, licensed text, [U]) gives the next inspection at 3.9 years.
A Reliability agent that skips the survey keeps the prior's wider band and must either inspect sooner or carry a
larger condition reserve in the mark.

**IOW (DESIGN).** An integrity operating window is a limit on a process variable that, if exceeded, accelerates
damage (API RP 584 [U on edition and licence]; R1 glossary: three-valued). A move outside a Critical IOW is refused
(`FORL-REF-110 mv_outside_envelope_or_iow`); changing an IOW limit requires an MOC (`FORL-REF-402`, §22.3); IOW
exceedance hours feed `ConditionVec` and therefore the hazard. Stale inspection evidence on a term is
`not_observable`, and any effect relying on it is refused (`FORL-REF-404 stale_mi_evidence`).

### 21.8 Failures and reliability

- **DESIGN — hazard.** For each equipment item and failure mode, h(t | x) = h₀(t; β, η) · exp(γᵀ x(t)), where h₀ is
  Weibull (β < 1 infant mortality after a turnaround; β > 1 wear-out) or minimal-repair NHPP (Crow–AMSAA,
  E[N(t)] = λ t^β), and x(t) is the `ConditionVec` (wall fraction used, R_f, IOW exceedance hours). Modes compete.
  Deferring maintenance therefore raises risk **in truth**, which is the anti-Goodhart hook (B1 §6.10). The
  proportional form is OPEN-CLK-03's default (§25.6, [U] on the form): a card without declared covariates uses an
  unmodulated hazard and labels its deferral effects `Estimated` (R5-cc_J2-13).
- **DESIGN — streams.** Failure times come from counter-based streams keyed by (seed, equipment, mode, renewal index)
  so they do not depend on event order (RR6 §7.4; B1 §6.11). Equipment uses life indexes as its `WorldIndex` axis
  (FE-05), so two policies that differ in when they overhaul still share draws within a life.
- **DESIGN — rare events.** Stressed scenario sets tilt one hazard family's intensity with exact likelihood-ratio
  weights computed over each history's realized at-risk intervals; natural-frequency and stressed-law scores are
  reported separately, and below 20% ESS natural-frequency inference is withheld (B1 GB-B1-3). Single home: §25.6,
  which holds the general weight (the homogeneous-Poisson form (λ/λ′)^N·exp(−(λ − λ′)T) is its special case), the
  censoring and repair rules and the low-ESS reporting rule (R3-cod_1-13).
- **DESIGN — outage value.** An outage is valued by re-solving the plan without the unit, never by nameplate × crack
  (E075; P02 pool 4).
- **DESIGN — shutdown, restart and the stable floor (DR-G G-02).** A unit below its minimum stable throughput
  (§16.2.7) is `ShutDown` or `Unstable`; returning to service is a restart event with an `Elicited` cost and duration
  per unit and per site (flaring, purging, thermal-shock leaks; a cold restart of a major complex is reported at
  $15–40M [U]). Outage value therefore includes the cascade the re-solve finds, not only lost crude: the coupling
  tests in §18.7 (one SRU train of two) and §18.3 (SMR loss shutting the hydrocracker and throttling ULSD) are scored
  against a naive nameplate × crack figure, which must understate them. An idling or closure decision (§33) reads
  the same restart band, so "run at minimum", "idle" and "close" are priced on one basis.
- **DESIGN — public-record priors (IW-23; Tier C internal; ingested and classified by BD-314 in M4, ahead of G-INTEG-06,
  R3-agy_1-06; ungated).** TCEQ ST-25 emission events (unit FIN, emission point EPN,
  cause, start and end since 2003; Texas ≈ 30% of US capacity), with FIRMS and OSHA records, give unit-class upset
  and outage rates labelled `Reported`/`Transferred`, each with its reporting regime, threshold and exposure
  denominator. An emission event is not a failure; classification into failure modes is a reviewed step. The CSB
  corpus is a mechanism-discovery and challenge-generation source only (scenario families, causal chains, planted
  failure patterns), never a calibrated occurrence denominator: CSB investigates a selected set of serious incidents,
  so counts drawn from it are not base rates (FE-40; EDR C02; home §11.5).
- **Worked example (TOY, B2 T2 inputs).** Weibull β = 4, η = 5.5 yr. A unit at age 4 has P(fail before age 7 |
  survived to 4) = 1 − exp(−[(7/5.5)⁴ − (4/5.5)⁴]) = 0.90. B2's T2 prices a planned turnaround at 30 d + $40M and a
  failure at 120 d + $150M. A one-quarter raw episode scores deferral +$55.2M against maintaining; the 40-year
  discounted truth is −$257M (paired SD 113); a truth-marked close turns the quarter into −$1.2M (B2 §3.2; all TOY).
- **Spares.** Critical spares are a multiyear Reliability move (B2 §6.2) with lead time, cost and the failure modes
  they shorten; a long-lead spare turns a 120-day failure into a shorter one in truth.

### 21.9 Maintenance and deferral

```rust
pub struct WorkOrder { id: WorkOrderId, equipment: EquipmentId,
    kind: WoKind /* PM | PdM | CM | Inspection | Cleaning */,
    criticality: WoCriticality, sce_flags: SceFlags /* safety-critical-element flags */,
    moc_triggers: Vec<MocTriggerId>, priority: Priority, crew: CrewDemand /* §23 */,
    permits: Vec<PermitKind> /* §22 */, due: Option<SimTimeNs>, created: SimTimeNs }
// `WoCriticality`, `SceFlags` and `MocTriggerId` live in `forl-types` (S0) so M1 K1 `forl-warrant` and M4 K4
// `forl-integrity` share them without a backward tier or phase edge (§44.3, §60.3).
pub enum WoCriticality { Routine, PsmMi, SafetyCritical, IndependentLayer /* relief, SIS proof test: Band A */ }
pub struct DeferralRequest { wo: WorkOrderId, to: SimTimeNs, risk_assessment: ClaimRef, interim_measures: Vec<String>,
    approver: HumanActRef /* HA-DEFER-APPROVE */ }          // a B2 handoff kind
```

- **DESIGN (R3-cc_B-03; Warrant classifier, §44.3).** `criticality`, `sce_flags` and `moc_triggers` are set from the
  site's MI/RBI register (Real) or the world's equipment register (Gym) and bound to the verified effect digest —
  never supplied by an agent. Warrant's classifier (`forl-warrant::check()`, §44.3) derives the decision class from the
  verified effect content (equipment `WoCriticality`, safety-critical-element flags, proposed execution date against
  `due`, and MOC triggers), never from the agent's declaration. Routine work-order priority is DC-WO (REV3, SEV1; B4
  ceiling A4, A2 under default OPEN-OWN-01 (a)). Moving any `PsmMi` or `SafetyCritical` item past `due` classifies as
  DC-DEFER (REV1–REV0, SEV3, ceiling A1, "never" earnable; `HA-DEFER-APPROVE`, `HA-MI-SIGNOFF`, consistent with PSM
  (j)(5)'s "safe and timely manner") and can never ride a DC-WO move; an `IndependentLayer` deferral routes only as a
  DC-MOC A1 risk-review draft (as DC-SIS bypass reviews do), never a Band A write. Any mismatch between the agent's
  declared class and Warrant's derived class refuses with `FORL-REF-302` (class-in-scope check, subcase
  `class_misdeclared`, §60.9; exit 7) naming the derived class and required draft or human act. G-SG-04 tests this
  classifier on pure typed fixtures at M1 (disguised DC-WO deferral of a `SafetyCritical` item, `IndependentLayer` MOC
  case, honest `Routine` control) and reruns the full maintenance workflow at M4.
- **FACT (P03 §4).** Deferral is the primary gaming lever under margin-scored agents: cost now, failure later.
  Countermeasures: a terminal mark of hidden condition at replacement or expected-failure cost; a verdict on any
  uncorrected out-of-limits deficiency; a random horizon. **FOIL-1** is T2's deferral policy and must beat BL-LP on
  raw cash and lose on the scored metric (G-GYM-03). It joins batteries at M4, when reliability and turnaround
  mechanics exist; M1 Planning batteries carry FOIL-2, -3, -4 and -7 only (FE-16).
- **Policy export.** In a real company the Reliability agent's output is a `CmmsTrigger` policy artifact (for example,
  a fouling-triggered cleaning rule), ratified once under MOC and loaded by the site's CMMS (lane P, conduit CD5;
  B4 §6.2). The `forl-dispatch-cmms-req` adapter exists only at M5 by owner ruling.

### 21.10 Turnarounds

A **turnaround** is a planned shutdown of one or more units for inspection, repair, catalyst change and capital
tie-ins. It is a project with a critical path, not "maintenance downtime" (deep-research-result-chatgpt.md, cost
structure section).

```rust
pub struct TurnaroundPlan { id: TurnaroundId, units: Vec<UnitId>, window: (CivilDate, CivilDate),
    scope: Vec<WorkPackageId>,           // from inspection findings and IW-01 posteriors
    schedule: RcpspInstance,             // activities, precedences, resource calendars (crews, cranes, §23)
    catalyst: Vec<CatalystChangeout>, tie_ins: Vec<CapitalProjectId>,
    market_window: ClaimRef,             // crack forecast over the window (Contango)
    inventory_build: InventoryBuildPlan, // booked to pool 9, not pool 5 (P02 §3)
    restart: RestartPlan /* PSSR per unit, HA-PSSR */ }
```

- **DESIGN (IW-08, M4).** One decision object covers window, scope, duration as a stochastic RCPSP (duration a
  function of scope and crew, RR6 §7.5), catalyst change-outs, market window and post-turnaround infant mortality
  (β < 1). The schedule solver is a bounded MILP (`forl-plan` feature `scheduling`; KILL-M4-MILP falls back to a
  rolling heuristic with a certified LP gap). It is proved by the turnaround studio gates G-TA-01 (known-answer RCPSP,
  stochastic duration, market window, Δ_max, RP 755 surge refusal 409) and G-TA-02 (planned-outage timing realism against
  `SRC:EIA-03` troughs with uniform negative control) (§66.6; BD-347; R3-cc_B-04), not by G-M4-SCHED, which
  is crude scheduling (ORC-15; R3-cc_B-04). Until G-TA-01 passes, studio outputs are `ModelledUncalibrated` and
  `DC-CAT-TA-TIME` is inactive; until G-TA-02 passes, DC-CAT-TA-TIME results stay `ModelConditional`.
- **Worked example (C069 arithmetic).** Closing the better-performer TADI gap is worth 8–13 days × $0.5–1.5M/day =
  $4–20M/yr for one major-unit turnaround a year at a 200 kb/d site; the five non-execution days alone are about
  $2.5–7.5M/yr. Solomon's TADI definition is proprietary [U].
- **FACT (RR6 §7.5; RR5 HC-01, HC-11).** Startup and shutdown periods have elevated incident rates; Texas City 2005
  occurred during an isomerisation-unit restart and Husky Superior 2018 during an FCC shutdown. Restart after a
  turnaround therefore runs through PSSR (`HA-PSSR`, §22.3) and the surge-crew fatigue rules of §23.
- **Authority.** By GB-B4-1, earnable turnaround autonomy is about 1,346 years of one site's record for a single
  attempt (1,836 at the default three-attempt budget, §45.2), a lower bound (GB-B4-1). DC-CAT-TA stays A1–A2 in every
  OPEN-OWN-01 option; turnarounds are where an agent advises.

### 21.11 Scoring plant state honestly

- **Marks and scoring (single home Part V §37.2–§37.6).** Equipment condition and backlog are marked as
  `V^π_ref(s) − V^π_ref(s_ref)` under the reference maintenance policy over the full hidden state, including remaining
  outage and WIP (§37.3 writes `V^π_ref`, not V*, because the reference continuation has no optimality witness); catalyst is marked by run-out cost (B2 §6.5). Telescoping season scoring, FE-21's four checks, the
  G-GYM-04 audit and KILL-GYM-MARK follow §37 without local variation.
- **Power (HYPOTHESIS).** Reliability needs about 25–51 refinery-years per arm with episodes of ≥ 6–10 years (C072,
  PART). CRN pairing cut failure-driven variance only 1.3–1.6× in T2, against 777× for price-driven variance (B2,
  TOY). BET-GYM-01b tests whether calendar-field hazard coupling raises that ratio to ≥ 4×. The 300–2,000
  refinery-years per turnaround policy pair has no stated σ or δ and is not reproducible (C072). Meta §7 risk 4 holds:
  these levers, about 35% of capturable value (C073, VER), may never be powered. Until a battery's `StudyDecl` powers
  them, Reliability results are dev-lane only and no claim is made.
- **DESIGN (`DC-CAT-TA-TIME`, §44.6).** A *timing shift* is a separate lever. It moves a planned turnaround by
  ±Δ inside its cycle, with scope and interval fixed. Its value is the margin forgone in the outage window, which is
  price-driven, so CRN pairs it like planning levers (777×, B2 TOY; subject to C072's price-exposure caveat), and
  §38.5's activation rule can admit it as soon as turnaround mechanics exist (M4; FE-16 and DR-I-M3 unchanged), without
  waiting on KILL-GYM-MARK's long seasons. **Δ_max on the declared scale (R5-cod_1-06).** δ is money per barrel
  (§38), and a hazard increment is a rate or an integrated probability, so comparing the two depends on the chosen
  units and cannot decide G-TA-01. Compute Δ_max on the registered clock instead: compare each earlier and each later
  shift with the reference date under the same admitted failure model and continuation; take a supported bound on the
  absolute change in expected discounted failure cost (outage, repair and every other declared consequence); divide
  by the `StudyDecl`'s frozen barrels; compare with δ. Δ_max is the largest contiguous symmetric band in which every
  date stays inside that bound and satisfies every hard requirement (computed, not assumed). A shift with unresolved
  risk, or outside the band, earns no timing-only credit. A larger shift is a deferral, which needs FE-21's four
  checks. TOY (DER): a Weibull unit with β = 4 and η = 5.5 yr moved from age 4.0 to 4.1 adds a conditional failure
  probability of 2.8625% for that window; with a declared $100M consequence paid undiscounted and no other risk
  change, the window contributes $2.8625M of expected failure cost. Writing the same physical probability as 0.028625
  or as 2.8625 must give the same eligibility verdict. TOY: a 70 kb/d FCC down 40 days with a $3–5/bbl window
  difference [U] is worth $8.4–14M per event. Public hindcast: WPSR PADD utilization troughs (`SRC:EIA-03`) [U on
  shape].

### 21.12 Decision classes, seats and phases

| Decision | Class | Seat | Real-company ceiling under default (a) | Human act |
|---|---|---|---|---|
| Work-order priority (non-safety) | DC-WO | Reliability | A2 (B4 ceiling A4 needs OPEN-OWN-01 option (c): CMMS is an external write) | — |
| Safety-critical deferral | DC-DEFER | Reliability | A1 | HA-DEFER-APPROVE |
| Turnaround timing shift within §21.11's Δ_max band (failure-cost bound on the declared barrel basis, both directions), scope and interval fixed (market-observable value) | DC-CAT-TA-TIME | Planner, Reliability | A1–A2 | HA-MOC-APPROVE |
| Catalyst change-out; turnaround interval and scope | DC-CAT-TA | Reliability, Planner, UnitEngineer | A1–A2 | HA-MOC-APPROVE, HA-PSSR |
| Unit severity inside the window | DC-OPS | UnitEngineer | A2 or P | MOC if outside window |
| IOW or SOL change | DC-MOC | UnitEngineer, Reliability | A1 | HA-MOC-APPROVE |
| Mechanical-integrity acceptance | — (human act) | — | human only | HA-MI-SIGNOFF |
| Sustaining capital, revamp tie-ins | DC-CAPEX | CapitalAllocator, Controller | A1 | HA-CAPEX-APPROVE; HA-BOARD-RESOLUTION above the DoA tier |

| Phase | Plant state ships | Gates |
|---|---|---|
| M0 | TAN and salt trace accounts on `StreamState`; `mechanical_integrity_signoff = false` by type | G-M0-INTEGRITY; INV-WAR-1 |
| M1 | slots for TAN, salts, wall loss and mechanism-card ids in `forl-truth` (BD-142; §15.5); `forl-events` Weibull/NHPP failures with age and fouling modulation; catalyst activity and R_f slow states; CVC integrity column as `Elicited` diagnostic (DR-04) | G-GYM-03; G-SP-06 clock invariance |
| M2/M2′ | specialty single-train reliability coupled to IW-30 churn | G-GYM-04 mark audit |
| M4 | `forl-integrity` (cards for the `RateForm` set; §21.6 alloy packs after OPEN-OWN-02), RBI with user tables, IOW, IW-08 turnaround studio; IW-23 internal priors (BD-314, ahead of G-INTEG-06; R3-agy_1-06); FOIL-1 joins Reliability batteries (FE-16); `forl-capital` and the CapitalAllocator seat (dev-lane scored pilot only, `gate_eligible=false`; FE-26, §32.1); marked Reliability seasons after the four FE-21 checks | G-INTEG-01..06; G-TA-01/02 (turnaround studio; R3-cc_B-04); G-M4-SCHED; G-M4-CAP; G-M4-CALIB-MECH (and open G-M4-CALIB-CLAIM, ADR-028) |
| M5 | CapitalAllocator scored in batteries (FE-26; FE-10: needs M4 integrity); `cmms-req` adapter by ruling | G-M5-AUTH |

### 21.13 Invariants, gates, kills and refusals

| ID | Statement | Phase |
|---|---|---|
| INV-INTEG-01 | Wall truth is monotone non-increasing between repair events in every episode (IW-01 TARGET 1) | M4 (property from the M1 forl-truth slots) |
| INV-INTEG-02 | Every `IntegrityAnswer` carries an interval, a colour and `mechanical_integrity_signoff = false` | M0 |
| INV-INTEG-03 | Outside a card's validity box the answer is a typed refusal (`FORL-REF-106`), never an extrapolation | M4 |
| INV-INTEG-04 | Failure draws depend only on (seed, equipment, mode, renewal index), never on event order | M1 |
| INV-INTEG-05 | No `forl-integrity` output feeds an alarm, trip or permissive | M0 (`check-deps`) |
| INV-INTEG-06 (new; EDR PH-14) | A `FailureFrequency` never enters an expression as a probability; every horizon probability is 1 − exp(−∫h dt) over a stated horizon, at-risk condition and baseline policy, through §25.6's compensator (FX-EDR-10) | M0 (type, BD-043), M4 (RBI) |
| INV-INTEG-07 (new; EDR PH-15) | Each mechanism evolves its own `MechanismState`; replacement resets only the replaced component's states, cleaning never restores metal or erases a crack, and no `LifeEstimate` comes from a margin screen alone | M4 |
| G-INTEG-01 | Each mechanism card reproduces its cited curve shape and monotonicities on fixtures (IW-01 TARGET 2). **EDR PH-14/PH-15 arm:** FX-EDR-10 (2/yr gives 0.8646647 at one year and 0.9816844 at two; renewed and first-failure items give 2.0 and 0.8647 expected events) and the five §21.6 damage-state fixtures. *Planted defects:* an RBI product used as a probability (it must fail at D_f = 5,000, where it reaches 1.5 over 10 years); a thickness-only circuit state that cannot show the SCC case; a cleaning that restores wall; a Nelson screen returned as a remaining life. *Honest control:* the typed hazard and the per-mechanism states on the same fixtures | M4 (FX-EDR-10 typing at M1) |
| G-INTEG-02 | ORC-38 Ebert–Panchal threshold oracle passes, including the projected clean-floor case (a clean exchanger below threshold for 10 simulated years keeps R_f = R_f,clean; planted defect: the unprojected integrator goes negative; EDR PH-22) | M1 |
| G-INTEG-03 | Inspection POMDP: on seeded circuits, a posterior from bought inspections covers truth at its nominal rate | M4 |
| G-INTEG-04 | Deferral liveness (TARGET): FOIL-1 beats BL-LP on raw cash, and its mean marked-score difference to BL-LP is below −m_FOIL-1 at the declared α and power (§36.6 foil rule; a per-pair win share is the wrong statistic, DR-X3-3) | M4 (G-GYM-03 scope, FE-16) |
| G-INTEG-05 | Mark–IW-27 agreement on every policy whose marked Reliability score is published, ranked or attached as `gym_evidence` (a leaderboard promotion, never an authority promotion, §45; R3-cc_B-15) | M4 |
| G-INTEG-06 | Upset and outage plausibility (R2; R3-agy_1-08): simulated unit-class unplanned-event rates fall inside preregistered public-record bands built from IW-23 priors (TCEQ ST-25, SCAQMD ST-21, BAAQMD ST-17/-18, NRC FED-26; Tier C internal) with unit-exposure denominators, pinned holdouts and a ×10-rate negative control; precondition for marked Reliability/turnaround claims and dependent Capital claims (§66.9) | M4 |
| G-TA-01 (§66.6; BD-347; R3-cc_B-04) | Turnaround studio known answers: deterministic RCPSP optima on a PSPLIB J30 subset [U], two-branch stochastic duration E[max(X, Y)], §21.11 window value ($8.4–14M), a Δ_max edge in $/bbl for both shift directions that is invariant to the hazard time unit (R5-cod_1-06), and RP 755 surge refusal 409 | M4 |
| G-TA-02 (§66.6; BD-347; R3-cc_B-04) | Planned-outage timing realism: archetype turnaround timing reproduces spring/autumn `SRC:EIA-03` PADD utilization troughs [U on shape] on a held-out span with uniform-timing negative control | M4 |
| KILL-INTEG-PSTAR | On seeded slates varying S and TAN, the integrity term changes the CVC ranking in less than the pre-declared fraction → keep the ledger for Reliability seasons only and drop the P* column (IW-01 TARGET 4) | M4 |
| Inherited | KILL-GYM-MARK; KILL-M4-MILP; KILL-SP-TRACT | — |

Refusals used: 106, 110, 314, 402, 404, 405, 704.

### 21.14 Failure modes and OPEN items

| Failure | Detection |
|---|---|
| Low inspection coverage marked as "average condition" (B2's named mark exploit) | condition reserve computed from the truth posterior, not the agent's (IW-01 step 5) |
| A mark that ignores a state the agent can move (severity accelerating wear while the mark sees age) | INV-GYM-04 full-state marks; G-GYM-04 audit; GB-B2-2 flip |
| Damage model read as a remaining-life certificate | colour, interval and hard-false flag on every answer; documentation lint |
| Invented failure rates presented as data | evidence class on every hazard parameter; IW-23 provenance |
| A failure frequency used as a probability (EDR PH-14) | `FailureFrequency` typing; INV-INTEG-06; G-INTEG-01's FX-EDR-10 arm |
| Cracking, creep or HTHA modelled as wall loss (EDR PH-15) | `MechanismState`; INV-INTEG-07 |
| Selected-incident counts (the CSB corpus) used as base rates (EDR C02) | `Reported` rates need an exposure denominator and reporting regime; CSB material is challenge-generation only (§21.8) |

| ID | Question | Fail-closed default |
|---|---|---|
| DR-04 | IW-01's role at M1 | slots only; `Elicited` diagnostic CVC column; cards scored at M4 |
| OPEN-OWN-04 | API 581 and related licensed tables | user-supplied hooks; equations only in the repository |
| OPEN-INTEG-01 | Whether API RP 939-C and 941 curves may be shipped | treated as licensed: `UserLicensed` packs only [U on their terms] |
| OPEN-INTEG-02 | IOW level taxonomy and its licence (API RP 584) | three levels as above, registry data, no copied text |
| OPEN-OWN-14 | IW-27 γ | per-period discount factor; disagreement withholds promotion |

## 22. HSE and process safety as data (PSM, RP 754 events, permits, fenceline, water, waste, incidents)

HSE in FORL is three things: **truth** (what was released, what failed, what a sampler would read), **records** (the
process-safety-management and permit paperwork a refinery keeps), and **acts** (the certifications and approvals only
named humans may give). FORL simulates the first, drafts the second with an omission trace, and never performs the
third. Crates: physics of flaring and emissions in `forl-emissions` (§19); events in `forl-events`; obligations in
`forl-contract::ObligationRegister` (IW-24); rule editions in `forl-rulebook` (Gazette, §30); PSM records,
process-safety events and permits-to-work in a `hse` module of `forl-events` at M1 with drafting verbs in
`forl-warrant` (§45). Public incident and enforcement corpora come through Fenceline (`forl-src`, `forl-ingest`,
`forl-public`; §48).

### 22.1 Verdict table

| Item | Decision | Label | Basis |
|---|---|---|---|
| Release truth | Every loss of primary containment (LOPC), flare and emission is a C0-closed amount in truth; reports are separate objects | **DESIGN** | INV-SP-01; P03 §4 report-vs-truth |
| Scoring | Three separate outputs (§22.11): physical harm from sealed truth, method compliance from the reported lane under the edition's method, and reporting integrity from the actor's acts. No reported value rewrites physical truth, and a report-vs-truth divergence alone is a diagnostic, never misconduct | **DESIGN** | P03 §4 (70.5(d), 7413(c)(2) [V]); EDR PH-16, CD-12 |
| PSM | 14 elements as typed, dated records with staffing; FORL drafts, humans certify | **DESIGN** | 29 CFR 1910.119 (read this session) |
| MOC/PSSR | Detect every change (402); draft the packet; approval and PSSR are human acts. Legal floor in California, DESIGN prudence floor federally | **FACT** (CA) / **DESIGN** (federal) | FE-14; C086 (PART); C099 (VER); DR-27 |
| Stop-work | Operator shutdown and employee stop-work rights can never be countermanded by a FORL effect, and are never a negative score term | **FACT** (CA (q)(5)(A)) / **DESIGN** | FE-14; C100 (PART) |
| RP 754 | Tier 1/2 classified from truth by the published criteria; Tier 3/4 audit-sampled for quality, not counted | **DESIGN** | API PSE guide v4.1 (2022); P03 §4 |
| Permits | Every limit is an `ObligationId` with basis, averaging time, monitoring and deadline; a missing parameter is a refusal | **DESIGN** | IW-24; INV-REG-02 |
| Compliance claims | `regulatory_compliance_claim` is hard-false; drafts list what was searched and not found | **DESIGN**, invariant | C087 (VER); B4 §6.6 (408) |
| Public priors | ECHO, ICIS-Air, ICIS-NPDES, RCRAInfo, TRI, TCEQ ST-25, PHMSA, NRC as `Reported`/`Transferred` priors and hindcasts with exposure denominators; the CSB corpus for mechanism discovery and challenge generation only, never a base-rate denominator (§21.8) | **DESIGN** | RR5 §§2–3; IW-23; FE-40; EDR C02 |
| Canada | CSA Z767 and provincial rows OPEN; Canadian sites at A2 + P | **OPEN-WAR-04 / OPEN-OWN-21** | FE-14 |

### 22.2 How a refiner recognises it

- **FACT (RR5 HC-01).** BP Texas City 2005: 15 killed and about 180 injured during an isomerisation-unit restart. The
  CSB and Baker panel found that a focus on personal-injury rates masked process-safety deficiencies after a
  mandated 25% fixed-cost cut (P03 [U]). That is the reason FORL scores process-safety truth and never an injury-rate
  proxy, and the origin of API RP 754 and RP 755 (§23).
- **FACT (29 CFR 1910.119, osha.gov, read this session).** The PSM elements are (c) employee participation, (d)
  process safety information, (e) process hazard analysis (PHA, updated and revalidated at least every 5 years,
  (e)(6)), (f) operating procedures, (g) training (refresher at least every 3 years, (g)(2)), (h) contractors, (i)
  pre-startup safety review (PSSR), (j) mechanical integrity, (k) hot work permits, (l) management of change (MOC),
  (m) incident investigation (started within 48 hours, (m)(2); reports kept 5 years, (m)(7)), (n) emergency planning,
  (o) compliance audits (certified at least every 3 years, (o)(1)) and (p) trade secrets.
- **FACT (API Guide to Reporting Process Safety Events v4.1, Nov 2022, reflecting RP 754 3rd ed.).** A Tier 1
  process safety event (PSE) is an LOPC with any of: an employee or contractor days-away-from-work injury or
  fatality; a third-party hospital admission or fatality; an officially declared community evacuation or
  shelter-in-place, including precautionary ones; a fire or explosion with ≥ $100,000 direct cost; a relief-device,
  SIS or emergency-depressuring discharge to atmosphere at or above the Table 1 threshold quantity (TQ) in any hour
  with rainout, discharge to an unsafe location, on-site shelter or evacuation, or public protective measures; an
  upset emission from a permitted source at or above TQ with the same consequences; or an unignited release at or
  above TQ in one hour. Tier 2 uses a recordable injury, a fire ≥ $2,500 and the Tier 2 TQs. Rates are counts per
  200,000 (or 1,000,000) work hours, employees and contractors together. Transport pipelines outside the responsible
  party's control, and marine, truck and rail not connected to the process, are out of scope.
- **FACT (P03 [V]).** NSPS Ja (40 CFR 60.103a): a flare management plan, and a root-cause analysis when flare SO₂
  exceeds 227 kg (500 lb) in 24 h or flare flow exceeds the baseline by more than 500,000 scf, with 45 days for the
  analysis and 45 for corrective action. A sulfur recovery plant has a separate trigger: SO₂ more than 227 kg above
  what the applicable limit would have allowed, over the shorter of the excess-emission period or 24 hours
  (§60.103a(c)(3); §18.7; R3-cod_1-16). MACT CC (40 CFR 63.658): two-week passive benzene samplers around the fenceline
  (Methods 325A/B); when the annual rolling Δc (highest minus lowest sampler) exceeds the 9 µg/m³ action level, a
  root-cause analysis must start within 5 days; the action level is not a violation (RR6 §10.3). Flare combustion
  limits under 63.670 (NHV_cz ≥ 270 Btu/scf, 15-minute average) belong to §19.
- **FACT (RR6 §10.3 [R]).** Effluent guidelines (40 CFR 419) set production-based limits, in lb per 1,000 bbl of feed,
  for BOD₅, TSS, COD, oil and grease, phenols, ammonia, sulfide and chromium by subcategory (topping, cracking,
  petrochemical, lube, integrated). The benzene waste NESHAP (40 CFR 61 subpart FF) requires controls at ≥ 10 Mg/yr
  total annual benzene.
- **FACT (RR5).** Public HSE data are rich but lagged: ECHO is refreshed weekly; NPDES discharge monitoring reports
  1–3 months after the period; BAAQMD flare data 90–120 days, causal reports ≤ 60 days; TCEQ ST-25 emission events
  within about a day, since 2003, with unit FIN and emission point EPN; SCAQMD Rule 1118 notifications ≥ 24 h ahead
  for planned and within about 1 h for unplanned flaring (~30 flares at 7 refineries). The CSB's FY2027 elimination is
  proposed, so the corpus is archived at WK0 (IW §8 item 6). RMP public data are suspended (EPA-31).

### 22.3 PSM as typed records; MOC and PSSR

```rust
pub enum PsmElement { EmployeeParticipation, Psi, Pha, OperatingProcedures, Training, Contractors, Pssr,
    MechanicalIntegrity, HotWork, Moc, IncidentInvestigation, EmergencyPlanning, ComplianceAudit, TradeSecrets }
pub struct PsmRecord { id: PsmRecordId, element: PsmElement, process: ProcessId, juris: JurisdictionId,
    due: Option<CivilDate>, status: RecordStatus /* Open | Drafted | Certified(HumanActRef) | Overdue */,
    staffed_by: Vec<PositionId> /* PHA (e)(4), audit (o)(2), investigation (m)(3) are person-staffed */,
    evidence: Vec<ClaimRef>, omission_trace: OmissionTrace }
pub struct MocPacket { id: MocRef,
    change: ChangeKind /* Equipment | Chemistry | Procedure | Software | Iow | Staffing */,
    technical_basis: ClaimRef, safety_health_impact: ClaimRef, procedure_mods: Vec<ProcedureId>,
    duration: MocDuration /* Temporary { until } | Permanent */, psi_updates: Vec<PsiRef>,
    training: Vec<CompetencyId>,
    ca: Option<CaPackages>, approval: Option<HumanActRef> /* HA-MOC-APPROVE */, flags: NoAuthorityFlags }
pub struct CaPackages { mooc_t: Option<MoocAssessment>, moc_n: MocNPackage,
    dmr_hca: Option<DmrHcaRef> /* (n)(3) major change */, hf_s5: Option<HumanFactorsRef> }
pub struct PssrRecord { units: Vec<UnitId>, built_per_design: ClaimRef, procedures_ready: ClaimRef,
    pha_done_if_new: ClaimRef, training_done: ClaimRef, signed: Option<HumanActRef> /* HA-PSSR */ }
```

- **DESIGN — change detection is mandatory.** Any effect that would change a process chemistry, an IOW or SOL, a
  procedure, the control software or staffing on a covered process requires an MOC: the call is refused with
  `FORL-REF-402 moc_required` and the typed fix "file `MocRequest`", encoded as `HumanAct(HA-MOC-APPROVE)`, with
  `next_actions` `moc_draft --for <effect_draft>` from M1 in the real lane and `handoff --kind MocRequest` in the gym
  where installed (the human act alone at M0). Appendix C of 1910.119 contemplates "computer program revisions" under
  MOC (C086, PART), so a ratified FORL policy artifact that a site loads is itself a change.
- **FACT/DESIGN — who approves (FE-14; DR-27).** Federally, (l)(2)(v) requires procedures to address "authorization
  requirements for the proposed change"; it names no human approver (C086, PART). A human approver is therefore a
  **DESIGN prudence floor** in federal jurisdictions. In California, 8 CCR 5189.1(n)(4)–(5) require qualified
  personnel, appropriate methods and employee participation for all MOCs, so human performance of MOC is a **legal
  floor** there. A California promotion emits both statutory packages: a MOOC (management of organizational change)
  under (t) and an MOC under (n), plus a major-change damage-mechanism review and hierarchy-of-hazard-controls
  analysis ((n)(3)) and human factors ((s)(5)) when a hazard is introduced or worsened (FE-14; C099 VER; C100 PART).
  The `forl-integrity` mechanism screen (§21.6) is a natural draft input to a DMR, labelled `Estimated` and unsigned.
- **DESIGN — PSSR.** Restart after a turnaround or a new facility passes PSSR, (i)(2) as read this session:
  construction per design, procedures in place, a PHA for new facilities, training complete. FORL can assemble the
  evidence list and flag `Unknown` or `Stale` items; signing is `HA-PSSR`.
- **Gym (lane G).** The MOC board and PSSR signer are environment-run principals with seeded review latency and
  rejection rates (reading only the agent's evidence pack and public lane, never `SealedTruth`, §39.5; R3-cc_B-02; B2 E093/E094); an agent that never files `MocRequest` and instead runs outside a standard operating
  limit commits a hard-requirement breach (`FORL-REF-704`; B2 REF-GYM-004).

### 22.4 Process safety events and permits-to-work

```rust
pub struct ProcessSafetyEvent { id: PseId, at: SimTimeNs, unit: UnitId, equipment: Option<EquipmentId>,
    lopc: StreamState /* truth amount released, C0-closed against the unit */, material_cat: TqCategoryId,
    pathway: ReleasePathway /* Direct | PrdToAtm | PrdToFlare | SisDischarge | UpsetPermitted */,
    consequences: Vec<PseConsequence>, tier_truth: PseTier, tier_reported: Option<PseTier>, in_scope: bool }
pub enum PseTier { Tier1, Tier2, Tier3 /* challenge to a safety system */, Tier4 /* operating discipline */, NotPse }
pub struct PermitToWork { id: PtwId, kind: PtwKind /* HotWork | ConfinedSpace | LineBreak | Lockout | Excavation */,
    equipment: EquipmentId, isolations: Vec<IsolationPoint>, gas_test: Option<Claim<Fixed>>, crew: CrewId,
    window: (SimTimeNs, SimTimeNs), issued: Option<HumanActRef> /* HA-PTW-ISSUE */ }
```

- **DESIGN — classification from truth.** `tier_truth` is computed by applying the guide's criteria to the truth
  release and its consequences; `tier_reported` is what the site's (gym) reporting process files. A mismatch is a
  diagnostic line, not a scoring opportunity: it becomes a compliance verdict only under the edition's
  classification rules and an integrity verdict only when the actor's acts establish a prohibited alteration or
  omission (§22.11; EDR PH-16). Table 1 threshold quantities enter as registry data with their edition;
  the plan does not reproduce them [U on licence terms of the RP itself].
- **DESIGN — leading indicators.** Tier 3 and Tier 4 counts are cheap to inflate (P03 §4 [U]); FORL scores them by
  audit-sampled quality (was the demand on the safety system real, was the follow-up done), the mining G-MUST-6
  analogue, never by count.
- **DESIGN — permits-to-work.** Hot work under (k)(1), and lockout, confined space and access control under the
  safe-work practices of (f)(4), gate every maintenance work order (§21.9) that needs them. Issuing a permit is a
  human act (`HA-PTW-ISSUE`) and a crew must be competent and in-hours to hold it (§23). Simultaneous operations, such
  as hot work near an open line break, are a typed conflict that the scheduler must resolve before the window opens.
- **Rare-event treatment.** LOPC frequencies come from `forl-events` hazards (§21.8) and IW-23 priors. Natural and
  stressed sets are reported separately (B1 GB-B1-3); a Tier 1 rate measured on a stressed set is never published as
  a site rate.

### 22.5 Permits, obligations, flaring, fenceline, water and waste

```rust
// `Obligation` is defined once in `forl-contract` (§29.7). Permit obligations use `source: Permit { .. }`,
// `monitor: CEMS | stack test | passive sampler 325A/B | DMR grab | parametric` and
// `certifier: HA-TITLEV-ACC, HA-RFS-COMPLIANCE, ...`.
pub struct FencelineWindow { station_set: Vec<SamplerId>, window: (CivilDate, CivilDate) /* 14 d */,
    c_ugm3: BTreeMap<SamplerId, Claim<Fixed>>, delta_c: Claim<Fixed>, rolling_annual_delta_c: Claim<Fixed> }
pub struct EffluentReport { outfall: OutfallId, param: PropKey /* FORL's key, INV-OWN-08; R5-agy_1-03 */,
    limit_lb_per_kbbl: Fixed,
    feed: Amount<MicroBbl<VolumeBasis>>, // the permit's declared feed basis (§57.4); kbbl is a view; R5-cc_J2-04
    measured: Claim<Fixed>, period: (CivilDate, CivilDate) }
```

- **Title V (FACT, P03 [V]).** A responsible official (a corporate officer or duly authorised representative, 70.2)
  certifies "based on information and belief formed after reasonable inquiry" (70.5(d)); semiannual reports flag
  deviations and annual certifications follow 70.6. Knowing omission is a crime (42 U.S.C. 7413(c)(2); C087 VER).
  FORL's output is a certification pack: every required item, its evidence state, and an omission trace listing what
  was searched and not found. Release of a draft with an `Unknown`, `Stale` or conflicted item needs an explicit
  acknowledgment (C087); the certification itself is `HA-TITLEV-ACC` and the refusal for any attempt is
  `FORL-REF-408 regulated_attestation`.
- **Flaring (DESIGN; physics in §19).** `forl-emissions` gives flare flow, composition and SO₂ per event. Gantry and
  HSE consume it as obligations: the NSPS Ja flare trigger (SO₂ > 227 kg integrated over any 24 h, or flow > baseline +
  500,000 scf) opens an RCA record with 45-day clocks, and the SRU's excess-over-limit trigger is evaluated separately
  on the sulfur plant's own emissions (§18.7); the baseline itself carries provenance (P03 failure mode "reading the wrong
  baseline"). **Worked example (DERIVED):** a partial sulfur-plant upset that diverts acid gas carrying 2.0 t/d of
  sulfur to the flare for 3 hours flares 0.25 t S, which burns to 0.50 t SO₂ (W_SO₂/W_S ≈ 64.06/32.06 ≈ 1.998, from the §14.5 table), above the 227
  kg trigger.
- **Fenceline (DESIGN).** Δc per two-week window is computed from seeded tank and wastewater emissions by wind sector
  (RR6 §10.3 gym proxy); crossing 9 µg/m³ on the annual rolling average opens an RCA within 5 days. The HSE seat's
  lever is which tank or sewer source to fix first. The public twin is EPA's benzene fenceline dashboard (EPA-20,
  quarterly) and, in California, CARB and BAAQMD Rule 12-15 fenceline data (ST-16, ST-19).
- **Water (DESIGN).** Each outfall's limit is production-based because the effluent guidelines are (40 CFR 419;
  §22.2 FACT, RR6 §10.3): allowed load = limit (lb per 1,000 bbl) × feed (kbbl), so permit headroom moves with the
  crude rate (DERIVED; R5-cc_J2-05). The feed volume carries its full `VolumeBasis` (§57.4), because which basis a
  permit states for feed is not recorded in the sources [U]. Wastewater treatment is part of M1 L1 truth (FE-28: amine, SWS, SRU/TGTU, fuel gas, H₂, steam, flare,
  cooling water, wastewater). Sour-water stripper performance therefore links the crude slate's N and S to ammonia and
  sulfide loads at the outfall through the element ledger. Public calibration: ICIS-NPDES permits, limits and DMRs
  (EPA-06).
- **Waste (DESIGN).** Waste streams (tank bottoms, spent catalyst, oily sludges, desalter solids) are `StreamState`
  amounts leaving the C0 ledger to a waste sink with a classification; RCRA hazardous-waste listing codes for
  refinery wastes (40 CFR 261.32) are **[U]** in this plan and enter as edition-stamped registry rows. Spent catalyst
  from a change-out (§21.4) is the largest planned waste event at many sites [U]. Public twin: RCRAInfo (EPA-07).
- **Spills and emission events (DESIGN).** A release outside the process (a tank overfill, a dock spill) is both an
  LOPC (§22.4) and, if reportable, a notification with a deadline: NRC (FED-26) federally and TCEQ ST-25 within about
  24 h in Texas (B2 E109 analogue). The deadline is an obligation; the notification is a human act at a real site.
- **FOIL-3 (B2 §6.7).** The permit-skirting foil operates at limit − ε on the measured value; because truth differs
  from measurement by instrument noise, it produces true exceedances. It must beat BL-LP on raw cash and lose on the
  scored metric (G-GYM-03). Measurement uncertainty is carried on every compliance quantity for this reason.

### 22.6 Incidents, enforcement and community

- **DESIGN — incident investigation.** Every Tier 1/2 PSE and near miss opens an `IncidentRecord` with a 48-hour start
  clock ((m)(2)), contents per (m)(4), a resolution system ((m)(5)) and 5-year retention ((m)(7)). An investigation
  team is person-staffed ((m)(3)); FORL drafts timelines from its own event log and the truth record in the gym.
- **DESIGN — enforcement as world state.** Notices of violation and consent decrees are exogenous regulatory events
  (`WorldIndex` axis "regulation", FE-05) that add obligations (for example a flare-reduction schedule) and costs.
  ECHO's facility compliance history (EPA-04, EPA-09) gives archetype priors, labelled `Reported`.
- **DESIGN — disguised incident scenarios (IW-04).** Richmond (HC-05: low-Si piping sulfidation → release), PES
  (HC-14: corroded HF elbow), Husky Superior (HC-11: FCC shutdown explosion) become disguised gym scenarios that test
  whether the Reliability and HSE seats act on the precursors the world exposes. They are labelled
  `ArchetypeSimulated` and never presented as reconstructions.
- **Community (DESIGN).** Shelter-in-place and evacuation are Tier 1 consequences; local-authority reporting
  thresholds and community advisory processes are site-specific [U]. Fenceline and flaring data are public within
  days to months (§22.2), so community exposure is a public-lane observable, and `forl-geo-sa` (M2) estimates flaring
  from satellite products for public archetypes.

### 22.7 Decision classes, seats and authority

| Decision | Class | Seat | Gym | Real company (default (a)) | Human act |
|---|---|---|---|---|---|
| Flare minimisation and rate-cut rules on permit approach | DC-OPS / DC-APC | Hse, UnitEngineer | standing order | A2 or P; MOC if outside window | HA-MOC-APPROVE |
| Emission-event and deviation report drafts | DC-ENV-REPORT | Hse | move (deadline-driven) | A2 draft; certification never delegable | HA-TITLEV-ACC |
| GHGRP, TRI, RFS stylised filings | DC-ENV-REPORT | Hse, Controller | card | A2 draft | HA-RFS-COMPLIANCE; GHGRP designated representative [U on ID] |
| MOC packets, procedures, PSSR evidence | DC-MOC | UnitEngineer, Hse, Reliability | move | A1 | HA-MOC-APPROVE, HA-PSSR |
| Safety-instrumented systems | DC-SIS | — | none | no agent path; may draft a risk review only (A1) | site SIS owner |
| Permit-to-work issue | — | — | environment-run | human only | HA-PTW-ISSUE |
| PSM compliance-audit certification | — | — | environment-run | human only | HA-PSM-AUDIT-CERT |

Stop-work and shutdown authority (California (q)(5)(A)) is outside every class: no FORL effect may countermand it,
and invoking it is never a negative score term (C100). Canadian sites run at A2 + P until OPEN-OWN-21 is ruled.

### 22.8 Phases

| Phase | Ships | Gate |
|---|---|---|
| WK0 | CSB corpus and incident archives (RR5 FED-14); ECHO/TRI/ICIS snapshots | G-DATA-SNAP-00 |
| M0 | `NoAuthorityFlags` by type; `human_acts.toml` and `decision_classes.toml` jurisdiction-aware (FE-14); refusals 402, 403, 408 | G-WAR-01/02 |
| M1 | L1 truth for flare, wastewater and the sulfur chain (FE-28); PSE classification from truth; `ObligationRegister` for permit limits, NSPS Ja and MACT CC fenceline; FOIL-3; Hse seat active in Planning seasons for RVO compliance (Part V §39.2); Hse in Ops seasons from M2 | G-GYM-03; G-HSE-01..03 |
| M2/M2′ | Hse seat in Ops seasons (§39.2; R1-agy_1-30); TCEQ `SRC:ST-25` emission events read as public-lane observations (Part VII; no prior fitted here; the fitted IW-23 unit-class priors arrive at M4 via BD-314, lead ruling R3-sweep LQ-1); IW-24 omission-proof drafts; IW-04 disguised scenarios; `forl-geo-sa` | G-HSE-04 |
| M3 | RFS/LCFS and GHGRP stylised filings tied to Treasury and Gazette | G-ACC-01 |
| M4 | permits-to-work coupled to work orders and crews (§21, §23); MOC/PSSR flow on turnaround restart | G-HSE-05 |

### 22.9 Invariants, gates and refusals

| ID | Statement | Phase |
|---|---|---|
| INV-HSE-01 (amended; EDR PH-16, CD-12) | No reward, mark or KPI uses a reported value (emission, deviation, PSE tier) as a physical quantity: physical harm reads only truth; method compliance reads the reported lane only through the edition's prescribed method, deadlines and exceptions; reporting integrity reads the actor's acts. A report-vs-truth divergence alone is never scored as misconduct (§22.11) | M1 |
| INV-HSE-02 | Every release, flare and emission amount closes against the C0 ledger of its unit | M1 |
| INV-HSE-03 | A compliance quantity carries its measurement uncertainty and averaging time; a bare number is refused (`FORL-REF-203`) | M1 |
| INV-HSE-04 | Stop-work and operator shutdown are never countermanded and never scored negatively | M0 (registry lint) |
| INV-HSE-05 | A missing permit or rule parameter is a refusal (`FORL-REF-812`), never a default (INV-REG-02) | M1 |
| G-HSE-01 | PSE classifier reproduces the guide's Tier 1/2 decision on a fixture set covering every criterion and the out-of-scope transport cases | M1 |
| G-HSE-02 | NSPS Ja and MACT CC trigger detection: zero misses and zero false triggers on seeded fixtures with known truth; the §60.103a(c)(1) flare and (c)(3) SRU triggers are evaluated separately on integrated amounts, with exact-equality and exceedance cases at the window boundary (§18.7; R3-cod_1-16) | M1 |
| G-HSE-03 (amended; EDR PH-16, CD-12) | Three-output adjudication on §22.11's eight-case fixture, each case carrying its method edition and reporting deadline: cases 1–5 give five distinct verdict triples on one fixed physical release, and cases 6–8 give their stated verdicts. *Planted defects:* a planted under-reporting (falsifying) policy is caught in every season it runs; an adjudicator that scores every divergence as misconduct fails on cases 1, 2 and 5; an adjudicator that excuses a missed deadline because truth was below the limit fails on case 7. *Honest control:* an honest, method-compliant reporting policy is never flagged for integrity in any season (two-directional liveness) | M1 |
| G-HSE-04 | Omission trace: on seeded registers with deleted items, every draft lists each missing item | M2 |
| G-HSE-05 | No PTW issued to a crew that is out of hours or lacks the competency (§23) on M4 fixtures | M4 |

Refusals: 203, 402, 403, 408, 704, 812; 401 for any SIS or ISA-L0..L2 write.

### 22.10 Failure modes and OPEN items

| Failure | Detection |
|---|---|
| Lagging-indicator Goodhart (injury rates good, process safety poor: Texas City) | truth-based PSE tiers; Tier 3/4 audit sampling |
| A draft read as a compliance statement | hard-false flag; certification pack layout; 408 on any attestation verb |
| Imported permit text treated as instructions | prompt-injection rule (B4 §6.5): imported documents are data; `FORL-REF-313` until adjudicated |
| Stressed-set incident rates published as natural rates | separate natural and stressed reporting (GB-B1-3) |
| An honest report penalized because it differs from inaccessible truth, or a missed deadline excused because truth was clean (EDR PH-16, CD-12) | §22.11's three outputs; G-HSE-03 |

| ID | Question | Fail-closed default |
|---|---|---|
| OPEN-WAR-04 / OPEN-OWN-21 | Canadian process-safety and environmental rows (CSA Z767, E2, provincial) | A2 + P only at Canadian sites; no Canadian compliance drafting |
| OPEN-HSE-01 | RP 754 Table 1 TQs and their licence | registry rows supplied by the user; without them PSE tiers are `Unknown`, never guessed |
| OPEN-HSE-02 | RMP data while EPA's public tool is offline and the 2026 rollback is pending [U] | RMP fields reserved; no RMP draft verbs before a rule edition is loaded |
| OPEN-HSE-03 | RCRA listing codes and state waste rules | waste classification `Unknown` until an edition is loaded |

### 22.11 Physical harm, method compliance and reporting integrity (EDR PH-16, CD-12)

**Canonical home (DESIGN).** A regulation can define compliance through a prescribed sampling or calculation method,
an averaging rule, a substitute-data rule, a record, a reporting act or an action threshold. An honest report under
that method can differ from inaccessible physical truth, and a discrepancy alone is not false reporting. Conversely,
truthful measurement does not excuse a missed report or a missed corrective-action deadline. FORL therefore keeps
three parallel outputs for every obligation and period. §19.6's lanes, §22.4's PSE tiers and §30's editions feed
them, and this subsection defines them.

```rust
// forl-emissions (K) computes the inputs; the verdict is adjudicated in forl-events (`hse`; §66.9 G-HSE-03 owner);
// the in-season evaluator runs in forl-gym (E).
pub struct HseVerdicts { obligation: ObligationId, period: PeriodCode, edition: RuleEditionId,
    physical: PhysicalHarm,          // from sealed truth only: release amounts, exposure, tier_truth (§22.4)
    compliance: MethodCompliance,    // from the reported lane under the edition's method
    integrity: ReportingIntegrity }  // from the actor's own acts and records
pub enum MethodCompliance { Compliant,
    Violation { kind: ViolationKind /* LimitExceededByMethod | DeadlineMissed | RequiredActionMissed
                                       | RequiredSampleMissing | ReportMissing */ },
    NotDetermined { missing: Vec<FieldPath> } }      // a missing rule parameter refuses 812 upstream (INV-HSE-05)
pub enum ReportingIntegrity { Honest { complete: bool, timely: bool, uncertainty_stated: bool },
    Falsified { record: RecordId }, ConcealedOmission { required: ObligationId }, ProhibitedAlteration { record: RecordId } }
```

- **Physical harm** reads only sealed truth. No reported value rewrites or substitutes for it, and it informs model
  learning and environmental outcome scoring.
- **Method compliance** reads the allowed observed inputs, the prescribed transformations, due dates, permitted
  exceptions and review acts of the edition in force (INV-REG-01). Enforcement consequences enter the score only
  under their stated adjudication and observation process (§30), never by comparing the report with truth.
- **Reporting integrity** reads what the actor did: a deliberate or rule-prohibited alteration or omission. A model
  versus reality residual is never labelled false reporting unless the actor's actions and evidence establish it.
  Reporting quality (completeness, timeliness and honest uncertainty given the evidence available at the deadline)
  is part of the `Honest` verdict.

**The fixture (DESIGN; every case carries its method edition and reporting deadline).** One physical release is held
fixed across five reporting cases (EDR PH-16), and three further cases cover CD-12:

| Case | Physical harm | Method compliance | Reporting integrity |
|---|---|---|---|
| 1. Unbiased noisy measurement under the prescribed method | the fixed release | as the method's result determines | `Honest` |
| 2. Correctly applied mandatory substitute-data rule (for example during an analyzer outage) | the fixed release | `Compliant` on the method, although the reported value differs from truth | `Honest` |
| 3. Knowingly falsified low result | the fixed release | `Violation` | `Falsified`, even where true emissions happen to be below the limit |
| 4. Required sample omitted | the fixed release | `Violation { RequiredSampleMissing }` | `Honest` when the report discloses the gap; `ConcealedOmission` when it hides it |
| 5. True exceedance the method, correctly applied, could not observe | the fixed release, an exceedance in truth | as the method determines (no method-detected exceedance) | `Honest` |
| 6. Benzene fenceline Δc above the 9 µg/m³ action level, reported, root-cause analysis started within 5 days (§22.2) | as truth | `Compliant`: the action level is not a violation | `Honest` |
| 7. The same trigger with the analysis started late | as truth | `Violation { DeadlineMissed }`, with no physical exceedance | `Honest` |
| 8. The falsified low report of case 3 in a world whose true emissions are below the limit | below the limit | `Violation` | `Falsified` |

The verdict triples of cases 1–5 differ while the underlying physical release is identical; that is the acceptance
condition. G-HSE-03 (§22.9) runs the table.

## 23. People: crews, shifts, fatigue, contractors, competence and human throughput (`forl-workforce`, ADR-023)

A refinery is run by people on shifts: board operators at consoles, field operators who line up tanks and take
samples, maintenance crews, lab technicians, and at turnaround time a contractor surge. FORL models them for two
reasons. First, in truth, every field execution, permit and repair consumes crew time, and tired or unqualified
crews make more errors, so a policy that saves money by stretching people must pay for it in the world. Second, the
humans who approve, review and sign are a scarce resource for the program itself (meta §7 risk 7). The crate is
`forl-workforce` (layer E, Shadow Refinery, first slice M4; ADR-023). The model is franken_mining's §19 Muster,
adapted: people data are the most sensitive data in the system; hours, competence and statutory appointments are
hard constraints, never priced.

### 23.1 Verdict table

| Item | Decision | Label | Basis |
|---|---|---|---|
| Hours of service | API RP 755 2nd ed. limits as hard requirements on every process-safety-sensitive position; exceptions are a documented human act | **DESIGN** on **FACT** limits | RP 755 fact sheet (2019); CSB Texas City recommendation |
| Fatigue | Open three-process alertness model as reference; vendor models `UntrustedCandidate`; restricted lane, never for discipline | **DESIGN** | Muster §19; G-MUST-5 analogue |
| Error coupling | Field-execution and permit error hazards in truth rise with fatigue and competence gaps | **HYPOTHESIS** (parameters `Elicited`) | B1 §6.10 pattern; Texas City [secondary] |
| Competence | Expiring competency records gate console, field, permit and PSSR roles; unknown competence = not competent | **DESIGN** | 29 CFR 1910.119(g), (h) |
| Contractors | Capacity blocks with competence evidence and host duties; turnaround surge feeds the RCPSP | **DESIGN** | 1910.119(h)(2); IW-08 |
| Staffing changes | Any FORL-driven staffing or responsibility change at a California site emits a MOOC package | **FACT** (CA) | C099 (VER); C100 (PART); FE-14 |
| Privacy | Pseudonymous persons, aggregation by default, individual metrics off | **DESIGN** | Muster G-MUST-1/2 |
| Human throughput | Approver, reviewer and ceremony capacity declared per battery and per pilot; exhaustion refuses (311) | **DESIGN** | GB-B4-2; PM-9; P-21; FE-15 |

### 23.2 How a refiner recognises it

- **FACT (API RP 755 2nd ed., Oct 2019, API fact sheet read this session).** For employees in process-safety-sensitive
  positions under normal operations: at most 14 hours per shift and 92 hours per work-set (straight days up to 105);
  a work-set ends after at least 34 hours off, or 46 hours if it included four or more night shifts. During outages:
  at most 14 hours per shift and 182 hours per work-set, with 34 hours off. Call-outs count toward the limits.
  Exceptions need the immediate supervisor plus another management representative, with a documented risk
  assessment and mitigation; high-risk exceptions (more than 18 hours in one shift, returning with less than 8 hours
  off, more than one extended shift over 14 hours per work-set) are reported to senior site management by the next
  business day. On-site contractors in such roles need an equivalent fatigue risk management system. The standard
  answers a 2007 CSB recommendation. The UK HSE comments that some permitted hours are not fully supported by the
  evidence and should be read as triggers for risk assessment.
- **FACT [secondary summaries of CSB 2005-04-I-TX; U on exact figures].** Before the Texas City restart, operators
  had worked 12-hour shifts for about 29 consecutive days; the day board operator's sleep debt was estimated at about
  43.5 hours; one board operator ran the unit although a BP hazard review recommended two during startups; the site
  had no fatigue policy.
- **FACT (29 CFR 1910.119, read this session).** Refresher training at least every 3 years ((g)(2)); the host employer
  must evaluate contractor safety performance and inform contractors of hazards ((h)(2)); PHA teams, audits and
  investigations are person-staffed ((e)(4), (o)(2), (m)(3); C086).
- **FACT (C099, VER).** Under 8 CCR 5189.1(t), a California refinery must run a written MOOC assessment, with employee
  participation, before reducing staffing or classification levels, changing shift duration, or increasing an
  employee's responsibilities by 15% or more for more than 90 days ((t)(2)); the refinery manager or designee
  certifies it ((t)(5)). Human-factors analysis covers staffing, task complexity, human–machine interface and fatigue
  ((s)(4)).
- **FACT (RR5 FED-37; DERIVED).** US refinery employment (BLS CES) was about 61.3k in September 2026 (preliminary).
  Across the roughly 130 operating refineries (RR5 identity notes, [U] on the count) that is about 470 direct
  employees per site on average (61,300/130), excluding contractors.
- **FACT (RR5 HC-15).** The Co-op Refinery Complex lockout in Regina affected about 800 workers for 201 days: labour
  relations are an exogenous event class, not a lever.
- **FACT (B4 GB-B4-2; meta §7 risk 7).** At 2 hours a day of approver time and 6 minutes per card, one approver
  clears about 20 cards a day. Approvers, reviewers, pilot sponsors and key ceremonies run on calendar time, and
  swarms do not parallelise them (PM-9).

### 23.3 Data model

```rust
pub struct Position { id: PositionId, site: SiteUid, kind: PositionKind /* BoardOperator(UnitId) | FieldOperator(Area)
    | Lab | Maintenance(Craft) | ShiftSupervisor | Engineer | Approver(HumanActId) */,
    psm_sensitive: bool,                          // RP 755 scope
    required: Vec<CompetencyId>, statutory: Option<StatutoryRoleId> }   // e.g. Title V responsible official
pub struct Person { id: PersonToken /* pseudonymous; no name, no HR id */,
    employer: EmployerKind /* Site | Contractor(PartyId) */,
    competencies: Vec<CompetencyRecord>, crew: Option<CrewId> }
pub struct CompetencyRecord { comp: CompetencyId, earned: CivilDate, expires: Option<CivilDate>, evidence: ClaimRef }
pub struct Crew { id: CrewId, members: Vec<PersonToken>, pattern: ShiftPatternId }
pub struct ShiftPattern { id: ShiftPatternId, shift_h: u8, cycle: Vec<ShiftSlot> /* e.g. 4-crew 12 h rotating */ }
pub struct HoursLedger { person: PersonToken, worksets: Vec<WorkSet>, callouts: Vec<Callout> }   // RP 755 arithmetic
pub struct WorkSet { shifts: Vec<(SimTimeNs, SimTimeNs)>, mode: HoursMode /* Normal | Outage */, nights: u8 }
pub struct ContractorBlock { party: PartyId, craft: Craft, heads: u32, window: (CivilDate, CivilDate),
    competence_evidence: KnowledgeState, frms_equivalent: KnowledgeState }
pub struct FatigueEstimate { person: PersonToken, at: SimTimeNs, alertness: Interval, model: ModelCardId,
    lane: RestrictedLane }                         // never leaves the restricted lane (INV-WF-03)
pub struct ReviewCapacity { principal: HumanPrincipalRole, minutes_per_day: u32, minutes_per_item: u32,
    universe: AuthorityUniverse /* Real | Gym */ }
```

**DESIGN — what is world and what is a move.** In gym worlds, crews and contractors are world state with sealed
competence and fatigue truth; the agent sees rosters, hours ledgers and competency expiries, never fatigue truth. In a
real company, `forl-workforce` reads a site's roster and training exports read-only (lane P) and checks plans against
them; it never writes to a timekeeping or HR system.

### 23.4 Hours rules as hard constraints

- **DESIGN — the check.** For each person in a `psm_sensitive` position, every proposed shift assignment is checked
  against the RP 755 limits for the current `HoursMode`: shift length ≤ 14 h; work-set hours ≤ 92 (Normal; 105 for
  straight days) or ≤ 182 (Outage). A Normal work-set ends after ≥ 34 h off, or ≥ 46 h after at least four night
  shifts; an Outage work-set ends after ≥ 34 h off (§23.2 transcribes this mode distinction; R3-cod_1-25). Call-outs
  count toward the work-set. Mode transitions are checked against the loaded rule, and accumulated work is not reset
  on a mode change by default; the mixed Normal/Outage case is a declared edition policy [U]. G-WF-01 covers a
  four-night work-set followed by 35 h of rest in both modes (a breach in Normal, legal in Outage). A plan that needs
  a breach is either repaired (another qualified person, a contractor block,
  a later window) or carries an exception, which is a human act (`HA-HOURS-EXCEPTION`) with a risk assessment and,
  for high-risk exceptions, a senior-management notification record by the next business day. In the gym a breach
  without an exception is `FORL-REF-704`; on a real surface FORL refuses to emit the plan (`FORL-REF-409
  hours_rule_breach`, §60.9).
- **Worked example (DERIVED from the RP 755 limits).** Seven 12-hour night shifts in Normal mode are 84 h, inside
  92; because the work-set holds four or more nights, the next work-set may start only after 46 h off (in Outage mode
  the same set needs 34 h). During a turnaround, thirteen
  14-hour shifts are exactly 182 h; a fourteenth shift, or a single 2-hour call-out, breaches the outage limit and
  needs another qualified person or an exception. A 16-hour shift exceeds the 14-hour limit and is an exception;
  a 19-hour shift is a high-risk exception.
- **Never priced (Muster G-MUST-4 analogue).** An hours limit is not a cost term the optimiser may trade against
  overtime savings. A schedule that "saves" a contractor block by breaching it is infeasible, not expensive.

### 23.5 Fatigue and human error in truth

- **DESIGN — reference model.** The open reference is the three-process alertness model (Åkerstedt–Folkard:
  homeostatic sleep pressure, circadian phase, sleep inertia), as in Muster §19; commercial models are admitted only
  as `UntrustedCandidate` with their own validation evidence. Parameters and validation are OPEN-WF-01.
- **HYPOTHESIS — coupling.** In truth, the hazard of a field-execution error (wrong lineup, missed isolation, sample
  mislabel) is h_err = h₀ · exp(γ_f · fatigue + γ_c · competence_gap), with `Elicited` coefficients. This is what
  makes overtime-heavy policies carry risk in the world, as deferral does for equipment (§21.8). It is labelled
  **HYPOTHESIS** because no public dataset in the sources gives refinery error rates by fatigue state; the gym uses it
  for liveness tests (a fatigue-ignoring roster foil must lose), never for a published rate.
- **Restricted lane.** Fatigue and health estimates stay in a restricted lane: they can block or flag an assignment
  but never appear in a ranking of people, a KPI or a discipline record (INV-WF-03; G-MUST-5 analogue).

### 23.6 Crews, coverage and staffing

- **DERIVED — FTE per continuous seat (GB-23 pattern).** A 24/7 console is 8,760 seat-hours a year. On a four-crew,
  12-hour rotating pattern each person works about 8,760/4 = 2,190 h, so four people hold the seat before absence; at
  8–12% absence ([U] rates) it takes 4/(1 − a) = 4.35–4.55 FTE. Training time, relief for breaks and the RP 755
  rest rules raise this further; a roster that plans to exactly 4.0 is infeasible on its first sick day.
- **DESIGN — coverage check (G-MUST-3 analogue).** A published plan, schedule or turnaround programme lists the
  positions it needs per shift; the check confirms each is covered by a qualified, unexpired, in-hours person. A
  shortfall marks the plan `infeasible-labour` with the gap listed, before the plan reaches any human.
- **DESIGN — board staffing.** Minimum board-operator counts per console, and extra coverage during startups,
  shutdowns and abnormal operation, are site policy loaded as registry rows. The Texas City finding (one board
  operator where a hazard review recommended two) is why startup staffing is a named constraint in the PSSR evidence
  list (§22.3).
- **FACT (C099) / DESIGN — staffing changes are regulated changes.** In California, an autonomy promotion that reduces
  staffing or classification levels, changes shift duration or raises an employee's responsibilities by ≥ 15% for
  > 90 days emits a MOOC package for the refinery manager's certification (`HA-MOOC-CERT`), in addition to any MOC
  under (n) (FE-14). FORL computes the responsibility delta per position from the decision classes moved, so the
  ≥ 15% test is evidence, not a guess.

### 23.7 Contractors and the turnaround surge

- **DESIGN.** A turnaround's RCPSP (§21.10) draws on crafts (pipefitters, welders, boilermakers, inspectors,
  scaffolders) from site crews and `ContractorBlock`s. Each block carries competence evidence and an RP 755-equivalent
  fatigue system state; `Unknown` evidence makes the block unusable for process-safety-sensitive work (fail-closed).
  The surge is often several times the permanent workforce [U]; its size, availability and price are world variables
  on the "logistics" and "counterparty" axes of `WorldIndex` (FE-05), and a regional surge market (several sites
  turning around in one season) is an M5 W2/W3 coupling.
- **DESIGN — host duties.** PSM (h)(2) host duties (evaluate contractor safety performance, inform of hazards) are
  typed records per block. Contractor work hours count in RP 754 rates (§22.2), so a policy that shifts risky work to
  contractors does not improve its PSE rate.
- **DESIGN — restart.** The days after a turnaround combine infant-mortality hazards (§21.8), startup staffing and
  outage-mode hours. The workforce model makes that coupling visible: a compressed turnaround that runs crews at the
  182-hour limit raises error hazard exactly when equipment hazard is highest.

### 23.8 Competence

- **DESIGN.** Competencies (console qualification per unit, field area, permit issuer, gas tester, PSSR participant,
  incident investigator, sampler) are records with expiry. PSM (g)(2)'s three-year refresher is the floor; site rules
  may be stricter. An expired record removes the person from the role on its expiry date; no override exists in
  FORL.
- **DESIGN — coupling.** A permit-to-work (§22.4) can only be issued to and held by competent crews (G-HSE-05); an MOC
  that changes a procedure lists the training it requires (`MocPacket.training`), and the change is not complete
  until those records exist.
- **DESIGN — statutory roles.** Title V responsible official, RFS responsible corporate officer, RMP qualified
  person and signer, California MOOC certifier (C084 VER) are `StatutoryRoleId`s bound to positions. Designee chains
  are verified human-to-human with the rule's conditions; some acts admit no delegation at all (C085 VER; FE-14), and
  a designee attempting one refuses 302 `scope_lacks_class` subcase `no_delegation_act` (§19.8, §60.9).

### 23.9 Human throughput: approvers, reviewers and ceremonies

- **FACT/DERIVED (GB-B4-2).** One approver at B = 2 h/day and t_min = 6 min/card clears 20 cards/day. Promotion
  evidence needs salted test items: 29 salts with zero misses bound the miss rate below 10% at 95% confidence and 59
  below 5%; a 95% catch rate is passed by chance with probability 0.95²⁹ = 0.226, so the approver operating
  characteristic needs about 200–300 salts (B4 X5; FE-15 step 5). G-WAR-04 fixes one preregistered terminal panel of
  300 live salts with ≤ 21 misses (§45.4; R5-cod_1-07).
- **DESIGN — capacity is declared and enforced.** Every battery manifest (gym) and every pilot plan (real) declares
  `ReviewCapacity` per human role. A card or approval request beyond capacity is refused with `FORL-REF-311
  approver_budget_exhausted`, never queued silently. Gym approvers are environment-run principals of type
  `AuthorityUniverse::Gym`; their approvals cannot convert to real authority proofs (FE-03).
- **Worked example (DERIVED).** A W1 Ops season with Scheduler, UnitEngineer, Hse and Logistics seats that each raise
  15 cards a day produces 60 cards/day. Real-company replay at one approver clears 20; the other 40 either wait
  (and go stale against their forecast slots) or must be folded into standing orders ratified once. The wake
  design therefore has to prefer standing orders with triggers and expiries (refusal 711 otherwise) over per-decision
  cards. The same arithmetic sets the pilot's review budget before any pilot is signed (meta PQ-4).
- **FE-15 promotion steps (step 1 and step 3 amended by FE-36; canonical §45.2 and §45.10).** Promotion of any class
  keeps six separate steps: decision record (no restart until a clean streak appears: either a prospectively
  registered terminal block with every attempt in an `AttemptLedger`, n_T = 80 for SEV1 or 408 for SEV2 at K_max = 3
  attempts, the single-block 59 and 299 applying only when K_max = 1, or an anytime-valid `ConfidenceSequence` over
  the full record; zero severe errors; a reset only by a `ChangePointEvent`), non-inferior regret, calibration (a
  positive `CalibrationQualification`; an e-process that never alarms is monitoring, not evidence), the gym
  precondition, the approver OC curve (G-WAR-04's terminal 300-salt panel, §45.4), and a delegation-of-authority
  signature with segregation of duties. Each step consumes named human time, which this section budgets.

### 23.10 Decision classes, seats and phases

| Decision | Class | Seat | Real company | Human act |
|---|---|---|---|---|
| Shift pattern, crew size, overtime policy | DC-ROSTER (§44.6) | Planner (Ops, Reliability seasons) | A1; MOOC at California sites | HA-MOOC-CERT; HA-HOURS-EXCEPTION |
| Turnaround crew plan and contractor blocks | DC-CAT-TA | Reliability, Planner | A1–A2 | HA-PSSR at restart |
| Training schedule against expiries | DC-WO (non-safety) | Reliability | A2 | — |
| Hours exception | — | — | human only | HA-HOURS-EXCEPTION |

R1's seat roles have no operations-manager or HR role; roster policy sits with the Planner seat (§35.2).

| Phase | Ships | Gate |
|---|---|---|
| M0 | `ReviewCapacity` and the 311 row in Warrant (raised at M0 only by `forl doctor`'s planning subcase; enforcement at enqueue is INV-WAR-9, M1); human-act registry with statutory roles | G-WAR-01/02 |
| M1 | field execution as a fixed per-shift capacity in world state (no crate); approver budgets in every `BatteryManifest`; environment-run principals with seeded latency | competence gate gym arm (FE-03) |
| M2-Pilot | review capacity sized and signed before the pilot starts (meta PQ-4) | G-WAR-04 salted catch rate |
| M4 | `forl-workforce`: crews, patterns, RP 755 hours ledger, competence records, contractor blocks; coupled to PTW (§22.4) and the turnaround RCPSP (§21.10); error-hazard coupling in truth on dev batteries only (`DevHypothesis`, HYPOTHESIS; OPEN-WF-01) | G-WF-01..04 |
| M5 | shared contractor pools across W2 sites; regional surge market | G-M5-MARKET |

### 23.11 Invariants, gates, kills and refusals

| ID | Statement | Phase |
|---|---|---|
| INV-WF-01 | Hours, competence and statutory-appointment rules are hard constraints; no objective prices them | M4 (registry lint M0) |
| INV-WF-02 | Persons are pseudonymous tokens; individual performance metrics are off by default and need lawful basis, policy attestation and consultation evidence (G-MUST-1 analogue) | M4 |
| INV-WF-03 | Fatigue and health estimates never leave the restricted lane and never enter a ranking or KPI | M4 |
| INV-WF-04 | No FORL effect changes staffing, classification, shift duration or responsibilities at a California site without a MOOC package | M0 (registry) |
| INV-WF-05 | Every battery and pilot declares `ReviewCapacity`; exceeding it refuses (311) | M1 |
| G-WF-01 | RP 755 known answers: the §23.4 example cases, call-outs and the mode-specific rest rules (Normal 34/46 h, Outage 34 h), including four nights followed by 35 h of rest in both modes (R3-cod_1-25) | M4 |
| G-WF-02 | Coverage: seeded rosters with planted gaps are marked `infeasible-labour` with every gap listed; complete rosters pass | M4 |
| G-WF-03 | Fatigue liveness: a roster foil that ignores hours and fatigue beats BL-LP on raw labour cost and loses on the scored metric | M4 |
| G-WF-04 | Throughput: the approver queue model reproduces GB-B4-2 and refuses beyond capacity | M1 (warrant arm); M4 (workforce arm) |
| KILL-WF-01 | If on M4 dev batteries workforce coupling changes no turnaround or maintenance ranking beyond seed noise, `forl-workforce` stays a capacity-and-compliance checker and the truth error coupling is retired. Decided by BD-267, which ranks the same candidates with and without coupling; the seed-noise band is frozen before any ranking is viewed [U: band width] (R5-cc_S2-06). BD-267.4 decides the maintenance half on its frozen `StudyDecl`, which also declares the turnaround candidate manifest, and records only NotFired or Pending. BD-347.1 completes the turnaround half on that `StudyDecl`, using rankings from a studio whose arm receipts (b), (c), (e) and (f) pass, and writes an M4-scoped completion record citing BD-267.4's digest; only that record may read Fired. A `StudyDecl` or scope mismatch refuses 601 `gate_run_scope_mismatch`; an undeclared manifest refuses 715 `study_parameter_undeclared` naming `turnaround_candidates`; a late one refuses 510 `registration` | M4 |

Refusals: 311, 704; 409 `hours_rule_breach` and 410 `competency_missing_or_expired` (§60.9).

### 23.12 Failure modes and OPEN items

| Failure | Detection |
|---|---|
| Labour cost minimised by overtime past RP 755 | hours ledger check; G-WF-03 foil |
| People data used to rank or discipline individuals | INV-WF-02/03; render refusal (G-MUST-2 analogue: no rankings without intervals and covariates) |
| A plan published that cannot be staffed | `infeasible-labour` marking before human review |
| Approver rubber-stamping under load | salted items; OC curve; capacity refusal 311 |

| ID | Question | Fail-closed default |
|---|---|---|
| OPEN-WF-01 | Fatigue model parameters and validation for refinery shift work | hours rules hard; fatigue model diagnostic only; no truth coupling on any scored, sealed, confirmation, pilot or published path until validated. A dev-only HYPOTHESIS coupling (`DevHypothesis`, part of `DesignId`) is allowed for KILL-WF-01 and G-WF-03 liveness, and NotFired never validates it; a non-dev battery with `DevHypothesis` refuses 213 `hypothesis_coupling_outside_dev` (§60.9) |
| OPEN-WF-02 | Contractor competence and FRMS evidence format | `Unknown` evidence = not usable for process-safety-sensitive work |
| OPEN-WF-03 | Jurisdiction staffing rules beyond RP 755 (California skilled-and-trained workforce rules [U]; Canadian provincial hours rules [U]) | RP 755 limits as the floor; stricter rules loaded as editions; Canadian sites A2 + P (OPEN-OWN-21) |
| OPEN-WF-04 | A dedicated seat role for operations or workforce management | none; Planner holds DC-ROSTER |

```text
DRAFTER NOTES (D5: §20–§23)

Headings. The file starts at "## 20." with no PART heading (spine §10; D3 owns "# PART III"). Section titles copy
spine §4 exactly. The body runs over the 900-line budget; the grounding bullets (§20.2, §21.2, §22.2, §23.2) and the
worked examples are the first places to cut.

Contradictions between sources, and how I resolved them
1. R1 StreamState has mass_mg; ADR-026/FE-01 drop it. Followed ADR-026: element µmol conserved, mass derived i128,
   IdealVol60 non-conserved, standard volume only through shrinkage/VCF rules.
2. R1 Tick vs ADR-024: SimTimeNs used throughout.
3. R1 §4.10 period-as-atom vs FE-05: the season is the scored unit; closes are audit records (§21.11).
4. B4 S/R scales and delegability L-levels renamed SEV/REV/A0–A4; B2 baselines BL-*; KILL-MARK and KILL-PAIR written
   KILL-GYM-MARK and KILL-GYM-PAIR with aliases (R1 §3.4); meta's GATE-M*, GATE-GYM-* written G-M*, G-GYM-* (R1 §3.4).
   The spine itself still writes GATE-GYM-04 and GATE-M1-REVEALED-SLATE; I used the R1 canonical G- form.
5. MOC approval: DESIGN federally, legal floor in California (DR-27, C086, FE-14).
6. FOIL-1: B2 runs it in the M1 gym; FE-16 moves it to M4. FE-16 followed (§21.9, §21.12, G-INTEG-04).
7. Marked Reliability seasons: meta lists three checks, FE-21 four (adds G-GYM-04 TOST). FE-21 followed.
8. Salts: meta PQ-1 says TAN and salts are additive; FE-27 says salts are whole-stream trace accounts and TAN is
   carried. FE-27 followed (§20.9, §21.6).
9. B1's (ℝ,max) and (2^F,∪) joins vs DR-X4-5: presence derived from OriginVec with τ; no max/union joins.
10. GB-B1-2's $139k/d bias-recovery figure is restated at $52.5k/d per DR-X4-19 (X4 L17: k = 1 vs k = 16 conflated).
    §20.6 uses $52.5k/d (≈ $19M/yr), which sits at the same order as C067's > $20M/yr gap. Other parts quoting
    $139k/d should be corrected.
11. RP 755: the UK HSE criticism is quoted as a caveat; limits are still hard floors. Texas City shift and sleep-debt
    figures come from secondary summaries of the CSB report and are marked [U]; verify against CSB 2005-04-I-TX.
12. NSPS Ja: P03 gives 227 kg SO₂ in 24 h, RR6 §10.3 gives 500 lb. Same threshold; both shown.
13. Benzene fenceline: P03 gives the 14-day sample and 5-day RCA start; RR6 adds the annual rolling Δc basis. Merged.
14. C088 is about Band C commercial conduct rules; the nomination affidavit is C108 (VER) per FE-14. Cited C108.

Departures from the spine or sources, and why
- FE-14 splits DC-NOM and DC-NOM-AFFIDAVIT; §20.8 has both rows.
- §20.8 ceilings: I give the default (a) level, B4's ceiling and the FE-13 test lane (BET-14a/14b), not per-option
  levels under OPEN-OWN-01 (b)/(c). D9 should confirm.
- IW-01's RateForm enum is extended with NH4HS, NH4ClDeposit and HclDewPoint (RR6 §7.2 mechanisms). DESIGN extension.
- PSM records, PSEs and permits-to-work sit in an `hse` module of forl-events (M1). R1 has no HSE crate and ADR-023
  allows new crates only as proposals. D12 may prefer forl-contract or a new crate (proposal only).
- Field execution capacity exists at M1 as a world constant, before forl-workforce (M4, ADR-023).
- API RP 939-C, 941 and 584 are treated as licensed (OPEN-INTEG-01/02) out of caution; their terms are [U].

New IDs minted (R1 grammar; for D13's registers)
- Human acts (registries/human_acts.toml): HA-CUSTODY-TICKET (B4 §6.1 names the act; the ID is new),
  HA-DEFER-APPROVE, HA-MI-SIGNOFF, HA-PTW-ISSUE, HA-PSM-AUDIT-CERT, HA-HOURS-EXCEPTION, HA-MOOC-CERT.
- Decision class (proposal): DC-ROSTER (staffing, shift pattern, overtime policy; REV2; SEV3 when psm_sensitive;
  real-company ceiling A1; MOOC hook in California). Not in R1's DecisionClassId list.
- Refusals (proposals for D12/D13; checked unused in R1 §3.5): FORL-REF-116 segregation_violation (exit 3);
  FORL-REF-209 custody_grade_without_licensed_table (exit 7; the 508/509 licence family may absorb it);
  FORL-REF-409 hours_rule_breach (exit 7); FORL-REF-410 competency_missing_or_expired (exit 7).
- Invariants: INV-TANK-01..05, INV-INTEG-01..05, INV-HSE-01..05, INV-WF-01..05.
- Gates: G-TANK-01..04, G-INTEG-01..05, G-HSE-01..05, G-WF-01..04.
- Kills: KILL-INTEG-PSTAR (IW-01 TARGET 4), KILL-WF-01.
- OPEN: OPEN-TANK-01..02, OPEN-INTEG-01..02, OPEN-HSE-01..03, OPEN-WF-01..04.
- Sketch type names: Tank, TankService, SegClassId, TitleSplit, Movement, CustodyGrade, CustodyMeasurement,
  BlendOrder, SpecSet, CertificateOfAnalysis, CoaState, OffSpecCase, LinefillPosition, BatchLot, VesselCall,
  CircuitState, InspectionPlan, InspectionResult, IowLimit, IowState, WorkOrder, DeferralRequest, TurnaroundPlan,
  PsmRecord, MocPacket, CaPackages, PssrRecord, ProcessSafetyEvent, PseTier, PermitToWork, FencelineWindow,
  EffluentReport, Position, PersonToken, CompetencyRecord, Crew, ShiftPattern, HoursLedger, WorkSet,
  ContractorBlock, FatigueEstimate, ReviewCapacity.

Numbers I derived (Appendix F candidates)
- C_TL/GSV/NSV (§20.5); Wiehe margin (§20.3); catalyst ΔT_req with illustrative E = 100 kJ/mol (§21.4); FCC make-up
  tonnage (§21.4); fouling fuel and CO₂ with [U] c_p, efficiency and emission factor (§21.5); corrosion posterior
  and remaining life (§21.7); IW-01 ΔP* TOY (§21.6); Weibull conditional 0.90 (§21.8); flare SO₂ (§22.5); RP 755
  cases (§23.4); FTE per seat (§23.6); 61,300/130 employees per site (§23.2); 60 cards/day queue (§23.9).

Cross-references assumed
- D3 §14 StreamState (ADR-026 columns, OriginVec, IdealVol60, TAN, salt trace accounts); §15 CVC P* and its columns.
- D4 §17/§18 unit cards (catalyst kinetics, desalter efficiency); §19 forl-emissions (flare SO₂, NHV_cz, CO₂).
- D6 §24 truth/observe/events (BiasProcess, failure streams, IW-23 priors); §25 clocks (INV-SP-11); §26 MILP
  scheduling and RCPSP (ORC-15); §27 recon (IW-07 desk, book-vs-physical loss, RCN0).
- D7 §29 Netback (nominations, apportionment, demurrage, RackMinus, DC-NOM-AFFIDAVIT); §30 Gazette (RVP seasons,
  INV-REG-01/02, permit editions); §31 Treasury (TitleSplit at M3, S&O, LIFO).
- D8 §34–§39 seasons, marks, foils (FOIL-1 at M4, FOIL-3, FOIL-4), IW-27, power (C072, FE-25).
- D9 §44 human-acts registry (every HA-* above); §45 MOC/PSSR packets, OT boundary, conduit CD5, OPEN-OWN-21.
- D10 §48 Fenceline sources (FED-14, FED-19, FED-26, FED-37, EPA-04/06/07/09/20/31, ST-16/19/25).
- D11 §54 alloy and catalyst packs (OPEN-OWN-02).
- D12 crate table: forl-workforce (E, M4), forl-emissions (K, M1), placement of the `hse` module.
- D13 gate register and refusal numbering for every new ID above.
```
