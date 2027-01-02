# PART IX — SUBSTRATE, SUITE AND ENGINEERING (Piperack)

A refinery's pipe rack carries every utility and process line between units. No unit runs without it, and nobody
models a unit on it. Piperack is the same thing for FORL. It covers the crates `forl-types`, `forl-qty`,
`forl-registry`, `forl-runtime` and `forl-store`, plus the engineering rules every other crate obeys: how the suite
is consumed, the crate map and its layers, numerics and determinism, storage and replay, and security. Each of the
seven sections below opens with its verdict table. The refusal registry, the one table every crate raises codes
from, is §60.9.

| § | Question | Verdict | Label | Basis |
|---|---|---|---|---|
| 57 | How are quantities, money and time represented? | Physics in f64 SI through `forl-qty`, the sole importer of `fs-qty`. Ledgers are exact integers, with cumulative columns in `i128`. A volume's physical basis is a constructor-validated state that is never defaulted; the meter is measurement provenance, not a unit axis (EDR C07). Time is `SimTimeNs(i64)`; civil periods come from `calendars.toml`, and records on either axis are stored as `AxisStamp` | **DESIGN** | ADR-004, ADR-024, ADR-026; C033 (PART), C034 (VER); FE-01, FE-31 |
| 58 | Who owns the runtime? | `forl-runtime` owns the build's single `asupersync::Cx`. K kernels are Cx-free. `LabRuntime` tests protocols; `forl-clock` is the episode clock | **DESIGN** | C010 (PART); RR4 §2.6; FE-02 |
| 59 | How is the suite consumed? | Each row of the FD ledger gets a mode (pin, worker, oop or lift), a pin, a gate and a named fallback. H-B3-A KILL, H-B3-B DOWNGRADE, H-B3-C KILL (narrowed), H-B3-D SURVIVE (amended) | **DESIGN** | B3 §2.2; DR-X2-1..13; FE-08, FE-30 |
| 60 | What is the workspace? | 75 crates (R1's 69, ADR-023's two and ADR-029's four track crates). Milestone closure is repaired (FE-02, FE-03). Six version islands speak only `forl-wire` | **DESIGN** | R1 §1; ADR-013, ADR-023 |
| 61 | What can a number claim? | Never more than its independent certificate. `fsci-opt` and `fmine-lp` carry production LP until OPEN-OWN-17 is ruled. Determinism is C0–C4, with host scope recorded separately | **DESIGN** | B3 §5, §7; DR-X2-8; FE-08, FE-17 |
| 62 | Where is the truth stored? | An append-only, hash-chained log is the authority; fsqlite is a rebuildable projection. CAS is BLAKE3; receipts are `forl.receipt.v1` | **DESIGN** | B3 §2.2; RR4 §4.1 |
| 63 | What stops theft, forgery and leaks? | Asymmetric human roots; three verifiers with three trust roots; a server-held seal secret; no OT write path; rights carried as sets, not a lattice | **DESIGN** | DR-X5-1; INT-cc3-19; B2 §6; FE-09, FE-11 |

**What Piperack serves.**
- **Decision classes.** Piperack serves every `DecisionClassId` indirectly. It serves these directly:
  - DC-FIN-CLOSE (money, the FA bridge);
  - DC-ENV-REPORT (units, heating-value basis);
  - DC-RIN-TRADE and DC-RIN-RETIRE (RIN gallons);
  - DC-TANK, DC-NOM and DC-NOM-AFFIDAVIT (custody volume bases, FE-14);
  - DC-FCST (stamps);
  - DC-CRUDE (exact price arithmetic).
- **Seats.** Controller (money and the close), Logistics (custody volumes), Planner and Scheduler (solvers and
  certificates), and every seat for time, budgets and replay.

## 57. Quantities, money and time

### 57.1 Verdict table

| Item | Decision | Label | Basis |
|---|---|---|---|
| Engineering quantities | `forl-qty` wraps `fs_qty::Qty` (f64 SI, one dimension vector) at the thermo and FS boundary. It is the sole importer (INV-OWN-01) | **DESIGN** | ADR-004; DR-15; FE-30 |
| Conserved ledgers | Element amounts in µmol (nmol for traces; other/ash in µg) are the conserved columns (width 8, `i128` cumulative); defined-species amounts (µmol) are exact balance columns that change only through admitted integer reaction extents Δn = Nξ with A·N = 0 (§13.3, §14.13; EDR F-03). Mass is derived; there is no `mass_mg` column | **DESIGN** | ADR-026; FE-01; FE-31; FE-35; LC-1 |
| Volume | A physical basis (a legal `VolumeStage` with its temperature, plus `Ideality`), none of it defaulted; contradictory stage/temperature/water combinations cannot be constructed. The meter is a `MeasurementMethod` that feeds uncertainty and covariance, not a unit axis (EDR C07). `IdealVol60` is extensive and **not conserved** | **DESIGN** | C034 (VER); C033 (PART); FE-01; EDR C07 |
| Standard volume | Comes only from a `VcfRuleCard` plus a `ShrinkageCard`. Licensed API MPMS tables are user-supplied hooks | **DESIGN**; OPEN-OWN-04 | RR6 §8.4; C033 |
| Property arithmetic | Every property key has an additivity tag; `NonAdditive` needs a blend rule card | **DESIGN** | R1 §4.5; C033 |
| Money | Integer minor units plus rational prices. Rounding happens at declared points only and leaves a typed residual | **DESIGN** | B3 §7.2 |
| Time | `SimTimeNs(i64)`, ns since the world epoch, ±292.27 years; `Tick` is a retired alias | **DESIGN** | ADR-024; DR-14; LC-3 |
| Civil periods | `CivilDate` and `PeriodCode` map to `SimTimeNs` boundaries through `registries/calendars.toml`, never through floats | **DESIGN** | ADR-003 (§0.8); INT-cc2-4 |
| Clock declarations | A fixed period must be a whole number of ns, otherwise 109. Months and compliance years are civil clocks | **DESIGN** | DR-X3-11; X4 I-6 |
| Same-tick order | `(SimTimeNs, PriorityClass, StableId)`. An undeclared tie refuses (944) | **DESIGN**; OPEN-CLK-01 (alias OPEN-TIME-01) | B1 §6.9; FE-05 |

### 57.2 How a refiner recognises it

- **FACT.** A barrel is 42 US gallons. 42 × 3.785411784 L = 158.987 L.
- **FACT.** API gravity is 141.5/SG60 − 131.5, where SG60 is specific gravity at 60 °F. Water is 10 °API. Gravity
  is not additive (worked example W-QTY-1 below).
- **FACT.** Refining measures and trades liquid volume at a reference temperature: 60 °F in the US and 15 °C in
  Canada [U for the regulatory clause]. Custody volume passes through four stages, defined below [API MPMS Ch. 12
  terminology, U for clause numbers]:
  - TOV: total observed volume.
  - GOV: TOV less free water and bottoms.
  - GSV: GOV × CTL × CPL. CTL and CPL are the temperature and pressure correction factors, together the VCF.
  - NSV: GSV less sediment and water (S&W).
- **FACT (C034, VER).** Refining needs several orthogonal bases that a single SI dimension vector cannot carry:
  - observed vs standard temperature;
  - gross vs net of S&W;
  - the TOV/GOV/GSV/NSV stage;
  - mass in air vs in vacuum;
  - capacity per stream day vs per calendar day.
  EIA capacity tables report both b/sd and b/cd (RR5), and R1 §4.7 carries both in `DatedCapacityTuple`.
- **FACT (C033, PART).** Blending light hydrocarbons into heavier ones loses volume. Standard volume is additive only
  up to that shrinkage, which API MPMS 12.3 treats [U for the clause].
- **Grounding for energy.** Heating value is reported on a higher (HHV) or lower (LHV) basis. GHGRP Subpart C
  combustion uses HHV [U]. Fuel gas, purchased natural gas and SMR feed are therefore always tagged with their basis.
- **Grounding for RINs.** RINs are denominated in ethanol-equivalent gallons with D-codes and equivalence values
  (biodiesel 1.5, renewable diesel 1.7) [U for 40 CFR 80.1415]. A RIN-gallon is its own unit, never a volume of fuel.

### 57.3 What `fs-qty` supplies today (FACT, FS@f2cc89fb85)

| Item | Location | Consequence for FORL |
|---|---|---|
| `pub struct Qty<const M: i8, const KG: i8, const S: i8, const K: i8, const A: i8, const MOL: i8>(pub f64);` | `crates/fs-qty/src/lib.rs:245` | f64 SI with one dimension vector and no basis slot. It cannot tell GSV from NSV. |
| `#![feature(generic_const_exprs)]`, with a fallback note at `:14-18` | `crates/fs-qty/src/lib.rs:20` | Nightly-only. FE-30: 57 FS crates depend on `fs-qty`, so Cargo compiles it through `fs-evidence`, `fs-matdb`, `fs-thermochem` and `fs-vvreg` as well |
| `ElementalMatrix` (i128 entries), `StoichiometricMatrix`, `ConservationCertificate` | `crates/fs-qty/src/chemistry.rs:473, :605, :830` | Exact atom-closure certificates for reaction stoichiometry |
| `verify_conservation(elemental, stoichiometric, charge) -> Result<ConservationCertificate, ChemistryError>` | `chemistry.rs:885` | Checked i128 in canonical order; refuses on overflow. `forl-balance` uses it for reaction cards (FE-01) |
| `SpeciesId` | `chemistry.rs:90` | FS's grammar. FORL converts at Flange to `SpeciesToken` (ADR-016) |

**DESIGN.** `forl-qty` holds three things:
1. thin aliases over `fs_qty::Qty` for engineering math at the thermo boundary;
2. FORL-owned exact amounts and the basis axes;
3. the conversion law table (§57.5).

No upstream quantity type appears in a durable FORL schema (INV-OWN-08).

### 57.4 Data model (`forl-qty`, S0; `forl-types`, S0)

```rust
// forl-qty — engineering f64, boundary use only (thermo bridge, unit kernels); never money or inventory
pub type Si<const M: i8, const KG: i8, const S: i8, const K: i8, const A: i8, const MOL: i8> =
    fs_qty::Qty<M, KG, S, K, A, MOL>;
pub struct Quantity<D: Dim, B: BasisTag> { value: f64, unit: MeasureUnitId, basis: B, _d: PhantomData<D> } // R1 §1.2

// Physical basis of a volume (EDR C07). Only legal states are constructible; constructors take no defaults.
// The old temp × water × stage product admitted contradictions (an NSV at observed temperature, a net TOV).
pub enum VolumeStage {
    Tov { t_obs: ObservedTemp },  // total observed: observed temperature, gross of free water and S&W
    Gov { t_obs: ObservedTemp },  // TOV less free water: observed temperature, gross of S&W
    Gsv { std: StdTemp },         // GOV × CTL × CPL from a VcfRuleCard: standard temperature, gross of S&W
    Nsv { std: StdTemp },         // GSV less S&W: standard temperature, net
}
pub struct ObservedTemp { t_mk: i64 }  // temperature unit enters the digest (DR-X2-11)
pub enum StdTemp { Std60F, Std15C }
impl VolumeStage { pub fn water(&self) -> WaterBasis; pub fn temp(&self) -> TempBasis } // derived, never stored
pub struct VolumeBasis {
    stage: VolumeStage,   // carries temperature and water basis
    ideal: Ideality,      // IdealVol60 (component sum, non-conserved) | Measured
                          //  | ShrinkageCorrected { card: ShrinkageCardId }
}
// Measurement provenance, not a unit: same-basis volumes from different instruments combine
// through a declared uncertainty composition (INV-QTY-01), keeping meter-specific bias correlation.
pub struct MeasurementMethod { meter: MeterClass,   // Strapped | Atg | Coriolis | Turbine | Ultrasonic | Orifice | Inferred
                               calibration: Option<ClaimRef>, bias_group: Option<BiasGroupId> }
pub struct VolumeReading { amount: Amount<MicroBbl<VolumeBasis>>, method: MeasurementMethod,
                           uncertainty: UncertaintyRef }  // uncertainty provenance (§27 reads the covariance)
pub enum ReportingConvention { CustodyTicket { rounding: RoundingRule }, Regulatory { form: FormId }, Internal }
pub enum MassMedium { Vacuum, InAir { rho_air: Si<-3,1,0,0,0,0>, rho_weights: Si<-3,1,0,0,0,0> } }
// Capacity (EDR C07): denominator × status × reference window are independent, so a permitted b/sd capacity
// has exactly one encoding. `CapacityBasis` is kept as the name of the record.
pub struct CapacityBasis { per: CapacityDenominator, status: CapacityStatus, window: Option<(SimTimeNs, SimTimeNs)> }
pub enum CapacityDenominator { StreamDay, CalendarDay }
pub enum CapacityStatus { Nameplate, Permitted { permit: PermitRef }, Operable, Demonstrated }  // Demonstrated needs `window`
pub enum HeatingValueBasis { Hhv, Lhv }
// The one canonical additivity enum (§7's and §14.10's sketches cite this one; EDR C07).
pub enum Additivity { Extensive { by: ExtBy /* Mass|Moles|Energy */ }, StdVolume { shrinkage: ShrinkageCardId },
                      IntensiveWeighted { basis: WeightBasis }, NonAdditive { rule: BlendRuleCardId }, Refuse }

// Exact amounts — C0. The unit is part of the type; no implicit conversion exists.
pub struct Amount<U: ExactUnit>(pub i128);
// U ∈ {MicroMol, NanoMol, MicroBbl<VolumeBasis>, MilliKgVac, RinGal, MinorUnit<Ccy>}
pub struct ElementVec(pub [i128; 8]);          // cumulative element columns, width 8 incl. other/ash (FE-31)
pub struct StepDelta(pub [i64; 8]);            // per-step deltas; checked widening into ElementVec

pub struct VcfRuleCard { id: VcfRuleId, method: VcfMethod, domain: ValidityBox, rounding: RoundingRule,
                         source: StandardRef, rights: RightsLabel }
pub enum VcfMethod { PublicEquation { form: VcfForm }, LicensedTableHook { hook: UserTableHookId },
                     Calibrated { fit: ClaimRef } }
pub struct ShrinkageCard { id: ShrinkageCardId, light: StreamClass, heavy: StreamClass, method: ShrinkMethod,
                           domain: ValidityBox, source: StandardRef }

// Money — C0
pub struct Money { minor: i128, ccy: CurrencyId }                     // USD and CAD cents
pub struct UnitPrice { num: i128, den: NonZeroU64, ccy: CurrencyId, per: MeasureUnitId, basis: Option<VolumeBasis> }
pub struct FxRate { num: i128, den: NonZeroU64, from: CurrencyId, to: CurrencyId,
                    stamp: AxisStamp } // public FX on Utc, gym FX on Sim
pub struct RoundingRule { mode: RoundMode /* HalfEven | HalfUp | Down | Up */, granularity_minor: u32,
                          at: RoundingPoint /* FaSlot | Invoice | CustodyTicket | Report */ }
pub struct RoundingEvent { rule: RoundingRule, exact: Rational, rounded: Money, residual: Rational }

// forl-types — time (ADR-024)
pub struct SimTimeNs(pub i64);                                         // ns since the world epoch
pub struct SimDurationNs(pub i64);                                     // an epoch-free span in ns: the one duration type on either axis; only instants carry an axis
pub type DurationNs = SimDurationNs;                                    // alias (lead ruling at EDR close; EDR GA-17 item 2): instant + duration keeps the instant's axis
                                    // (`SimSpanNs`, `SimDuration` and a duration-typed `SimTimeNs` are non-canonical spellings)
pub struct UtcInstant(pub i64);                                        // signed ns since the UTC epoch
pub enum AccessClass { Actor, SeatRestricted(BTreeSet<SeatId>), CriticOnly, EvaluationOnly, Auditor }
pub enum TimeAxis { Sim(WorldId), Utc }                                // C030: never mixed
pub trait AxisInstant: Copy + Ord {}  // sealed in forl-types: SimTimeNs or UtcInstant (§9.1)
pub struct QuadTemporalStamp<T: AxisInstant> { axis: TimeAxis, valid: (T, T), collected: Option<T>,
                               available: T, recorded: T, vintage: Option<VintageId> }   // E024
// Check at construction and decode: Utc iff T = UtcInstant; Sim(WorldId) iff T = SimTimeNs.
pub enum AxisStamp { Sim(QuadTemporalStamp<SimTimeNs>), Utc(QuadTemporalStamp<UtcInstant>) }
// stored form for records on either axis (Claim.time §9.1, FxRate, LogRecord §62.3);
// an as-of filter on the other axis, or on two worlds' Sim axes, refuses at run time
pub struct ClockDecl { name: ClockName, period: ClockPeriod, phase: SimDurationNs }
pub enum ClockPeriod { FixedNs(NonZeroI64), Civil(CalendarRuleId) }    // months, quarters, compliance years
// A `FixedNs` period is strictly positive (> 0 ns) on construction and decode; the phase offset stays signed.
// A period <= 0 refuses 109 subcase `non_positive_period` (§60.9), so no wake precedes the current one (§25.4).
// A `FixedNs` period is strictly positive (> 0 ns) on construction and decode; the phase offset stays signed.
// A period <= 0 refuses 109 subcase `non_positive_period` (§60.9), so no wake precedes the current one (§25.4).
pub struct CivilDate { y: i16, m: u8, d: u8 }
pub struct PeriodCode(AsciiToken);  // "D:2027-03-14", "M:2027-03", "Q:2027Q1", "RFS-CY:2027", "GHGRP-RY:2027", "FA:<entity>/<period>"
pub struct EventKey { t: SimTimeNs, class: PriorityClass, id: StableId }   // total order (§25.4)
```

**DESIGN: `registries/calendars.toml`.** Each row names:
- a calendar (`site-local:<SiteUid>`, `utc`, `fa:<entity>`, `rfs`, `ghgrp`, `lcfs-ca`, `cfr-ca`);
- its period rule (month, quarter, compliance year, FA fiscal period);
- the world epoch's civil instant;
- a vendored, pinned time-zone transition table whose version enters the stack lock.

Daylight-saving changes are explicit table rows, never computed from host tzdata. `chrono` and `time` are banned as
direct dependencies (§60.5, L-5). `forl-registry` parses these bytes (S0, bytes in and typed out, FE-02); `forl-store`
and the CLI load the files.

### 57.5 Conversion laws (INV-QTY)

| ID | Law | Class | Refusal |
|---|---|---|---|
| INV-QTY-01 | No operation combines two volumes whose `VolumeBasis` (stage with its temperature, and ideality) differ. Conversion goes only through a named card, and a stage change only along TOV → GOV → GSV → NSV with its card. Two readings of the same physical basis from different instruments (a turbine and a Coriolis NSV) combine without any unit conversion, through a declared uncertainty composition that keeps meter-specific bias correlation (EDR C07) | C0 type and run-time check | 104 (nonconservative map), 105 |
| INV-QTY-02 | `IdealVol60` is summed only as an extensive account and is never reconciled as conserved. GSV/NSV come from `VcfRuleCard` and `ShrinkageCard` | C0 | 101 if treated as a closure |
| INV-QTY-03 | Properties combine only through their `Additivity` tag. A `NonAdditive` key with no card refuses | C0 | 113 (and 112, raised by `forl-assay`, when an operand is a bare grade name) |
| INV-QTY-04 | A custody-grade (standard-method) claim needs a `LicensedTableHook` that resolves to user-supplied bytes. Otherwise the result carries the label `non-custody` | C0 | 209 if custody grade is requested with no hook; 508 if licensed bytes would leave their scope |
| INV-QTY-05 | Money and inventory are never f64. Lint L-6 rejects a public K/E signature with a bare f64 for a monetary or inventory quantity (mining L-6 precedent) | lint | build failure |
| INV-QTY-06 | Cumulative element and species ledgers are `i128`. Step deltas may be `i64`, widened with checked arithmetic. Overflow refuses, never wraps | C0 | 102 |
| INV-QTY-07 | Rounding happens only at a declared `RoundingPoint`, and every rounding writes a `RoundingEvent` with its residual | C0 | 832 (waterfall residual) at the books |
| INV-QTY-08 | Mass in air and mass in vacuum never mix. Conversion is `m_vac = m_air · (1 − ρ_air/ρ_w)/(1 − ρ_air/ρ_liq)` with declared densities | C0 algebra over f64 inputs, rounded once | 105 |
| INV-TIME-01 | `SimTimeNs` arithmetic is checked. Overflow past ±2⁶³ ns refuses | C0 | 109 |
| INV-TIME-02 | A `ClockDecl` with `FixedNs` must have an integral period, and B2's `RationalSecs` is accepted only if it is a whole number of ns | C0 | 109 |
| INV-TIME-03 | A civil boundary is a registry lookup. Floats never appear on the path from `PeriodCode` to `SimTimeNs` | lint + C0 | 506 if the calendar row is missing |
| INV-TIME-04 | `TimeAxis::Sim` and `TimeAxis::Utc` never compare (C030) | type | compile error |
| INV-TIME-05 | Event order is the total order of `EventKey`. An undeclared same-tick precedence pair refuses | C0 | 944 |
| INV-TIME-06 | Runtime wall time (AS `Time`, `Cx::now`) never enters a C0 or C1 record or the episode clock | lint (`check-caps`) | build failure |

### 57.6 Worked examples

- **W-QTY-1: gravity is not additive (derived).**
  - 20 °API has SG = 141.5/151.5 = 0.93399; 40 °API has SG = 141.5/171.5 = 0.82507.
  - A 50/50 blend by ideal volume has SG 0.87953, so 141.5/0.87953 − 131.5 = **29.38 °API**, not 30.0.
  - Shrinkage then moves the real blend further. `prop:stream.api60` is therefore `NonAdditive`, derived from SG,
    which is `IntensiveWeighted{basis: StdVolume}` before shrinkage.
- **W-QTY-2: TOV to NSV (TOY factors; a real CTL comes from the licensed table hook).**
  - TOV = 100,000.00 bbl at 90 °F, less 200.00 bbl of free water: GOV = 99,800.00.
  - With CTL 0.9850 and CPL 1.0000, GSV = 98,303.00.
  - With S&W at 0.30%, NSV = 98,303.00 × 0.997 = **98,008.09 bbl**.
  - Each stage is a separate `VolumeStage`. The two factors are a `RoundingEvent` pair at `CustodyTicket`.
- **W-QTY-3: air vs vacuum (derived, standard buoyancy formula).**
  - Take ρ_air = 1.2 kg/m³, ρ_w = 8,000 kg/m³ and ρ_liq = 850 kg/m³.
  - The ratio is 0.99985/0.998588 = **1.00126**: a 0.13% difference.
  - That is larger than a Coriolis meter's ±0.1–0.25% class (RR6 §8.4), which is why `MassMedium` is an axis.
- **W-QTY-4: why the cumulative ledger is i128 (derived; FE-31 states ~7.24 years).**
  - Inputs: 200,000 bbl/d × 0.158987 m³ × 870 kg/m³ = 2.766 × 10⁷ kg/d of crude. At 12.8 wt% hydrogen that is
    3.541 × 10⁹ g/d, or 3.513 × 10¹⁵ µmol H/d.
  - i64 holds 9.223 × 10¹⁸, so a cumulative H column overflows after 2,625 days, about **7.19 years**.
  - That is inside a capital season (10–20 years, B2:391). In i128 the same column lasts more than 10²² days.
- **W-QTY-5: rounding order changes money (FACT, B3 §7.2).**
  - Take two effects of 0.5¢ each. Rounded separately half-even, they give 0¢ + 0¢ = 0¢. Summed first, they give
    1.0¢, which rounds to 1¢.
  - So FA slot splitting fixes `RoundingPoint::FaSlot` and its granularity before splitting (§62.6).
- **W-TIME-1: integrality and range.**
  - One hour is 3.6 × 10¹² ns, an 8-hour shift 2.88 × 10¹³ ns, a 16-hour coker drum cycle 5.76 × 10¹³ ns (X4).
  - A ⅓-second control period is 333,333,333.3 ns, so it refuses with 109.
  - 2⁶³ ns / (365.25 × 86,400 × 10⁹ ns) = **292.27 Julian years** each side of the epoch.
  - A month is never a `FixedNs` period: it is `Civil(CalendarRuleId)`, and its boundaries come from the table.

### 57.7 Failure modes and detection

| Failure | Detection | Response |
|---|---|---|
| A volume silently defaulted to 60 °F or to gross | Constructors take no defaults. Property test: a random basis pair, any arithmetic, must refuse | 105 |
| A contradictory volume state (NSV at observed temperature; net TOV) or NSV used as a gross operand | Only the four legal `VolumeStage` states are constructible; a decode of any other combination refuses; NSV and GSV never substitute without the S&W card (EDR C07) | 105 |
| Meter technology treated as a unit | `MeasurementMethod` is outside `VolumeBasis`; a turbine/Coriolis NSV reconciliation fixture must combine with uncertainty composition and must not invent a conversion (EDR C07) | n/a (by construction) |
| VCF applied twice (once by a vendor import, once by FORL) | `VolumeStage` monotone check: Gsv→Gsv conversion is an error | 105 |
| Shrinkage ignored when blending light into heavy | RG0 closure on mass with volume as a view; volume gain or loss shows as a residual on the card | residual reported; never plugged |
| A licensed table bundled by mistake | `xtask check-licence` plus the pack rights fields (FE-09, FE-23) | 508/512; INC0 if shipped |
| An i64 overflow in a long capital season | Checked arithmetic; the 10⁵-step property test (ADR-026) | 102 |
| DST hour double-counted in an hourly ops clock | Calendar transition rows carry both UTC instants; hourly clocks run on `SimTimeNs` only, and labels are views | n/a (by construction) |
| HHV mixed with LHV in a GHG total | `HeatingValueBasis` is required on every energy quantity tagged for DC-ENV-REPORT | 105 |

### 57.8 OPEN items

| ID | Question | Fail-closed default | Decides |
|---|---|---|---|
| OPEN-QTY-01 | Which public VCF equations ship (API MPMS 11.1 is licensed, OPEN-OWN-04) | Ship none as "standard". A user hook is required for custody grade; otherwise results are labelled `non-custody` | owner (OPEN-OWN-04) |
| OPEN-QTY-02 | Canadian reference temperature and rounding rules per product | 15 °C only for sites tagged `CA`; rounding rules are refused until the registry has a sourced row | Part IV Netback, Part VII |
| OPEN-QTY-03 | Do exact volumes use µbbl or 0.01 bbl granularity at custody? | µbbl internally; rounding only at `CustodyTicket` with a recorded event | G-QTY-01 |
| OPEN-TIME-01 | **Alias of OPEN-CLK-01** (single home §25.4; register row §69.6): same-tick precedence classes (lab return, expiry, approval, refusal, decision) | Part III's ten-class order (0 Close, 1 Expire, 2 Exogenous, 3 Commit, 4 Collect, 5 Release, 6 Authority, 7 Execute, 8 Wake, 9 ApplyMove) and the Class-9 role order (safety roles first: Hse, then Reliability, …; lead ruling, R1) populate `registries/priority.toml`; a Class-9 same-tick conflict refuses the later move with 702 `same_tick_conflict` naming the winner, and the role order is a declared gym parameter; any pair it does not declare refuses with 944 `event_order_ambiguous` | §25 trace test; G-CLK-ORDER (FE-05) |

### 57.9 Gates and phases

- **G-QTY-01 (M0).**
  - Property tests over every axis pair.
  - EDR C07 cases: turbine versus Coriolis NSV reconcile without a unit conversion and keep their bias correlation; a
    permitted b/sd capacity has one encoding across `CapacityBasis`, `MeasureUnitId` and `DatedCapacityTuple`; NSV
    used as a gross operand refuses 105; a contradictory stage/temperature decode refuses. Planted defect: a
    `VolumeBasis` that still carries the meter fails the turbine/Coriolis case; honest control: the canonical type
    passes it. The type examples and FORL's `registries/units.toml` (BD-043) are generated from the one §57.4
    definition (EDR C14).
  - W-QTY-1..5 as goldens.
  - Overflow tests at 10⁵ steps for a 200 kb/d world (ADR-026's HT/SRU/FCC test is the freeze arm).
  - Byte-identical golden digests on arm64 and x86-64.
- **G-TIME-01 (M0).**
  - Calendar round trips `PeriodCode → [start, end) → PeriodCode` over a 300-year span centred on the world epoch
    (±150 years; `SimTimeNs` covers ±292.27).
  - Refusal tests for a non-integral `ClockDecl` (109 `non_integral_period`), for a non-positive `FixedNs` period
    (109 `non_positive_period`) and for `SimTimeNs` overflow (109 `sim_time_overflow`).
  - Same-tick precedence is G-CLK-ORDER's (§25.9), not restated (FE-05).
- **Ships.**
  - WK0: `forl-types` time and `Digest32`.
  - M0: `forl-qty` with `HeatingValueBasis` and `RinGal` (the single §57.4 definition, BD-043), and `calendars.toml`
    for `utc`, `site-local` and `rfs`.
  - M1: the `ghgrp` calendar.
  - M3: `fa:<entity>` periods, with the bridge in production.

## 58. asupersync: runtime, `Cx` ownership, regions, budgets, cancellation, LabRuntime

### 58.1 Verdict table

| Item | Decision | Label | Basis |
|---|---|---|---|
| Version | Registry `asupersync =0.7.0`, tag `d6364ac476b5…`, checksum `dd9be531…7bf2`, one package id in the main workspace, proven in CI | **DESIGN** | B3 §2.1; INT-AS-001 |
| `Cx` ownership | One `asupersync::Cx` per build, owned by `forl-runtime`. Nothing else names asupersync (R1 §1.1) | **DESIGN** | C010 (PART); INV-OWN-01 |
| Kernels | K is Cx-free: no clock, RNG, IO or `Cx<cap::None>`. Mining allows the last; FORL does not (FE-02) | **DESIGN** | FE-02; INV-OWN-02 |
| One process for everything | **KILL** (H-B3-A, high). fastmcp pins `=0.6.2` and wraps that `Cx` in `McpContext`. Reversible at UA-FCHEM-19 | **FACT** + **DESIGN** | DR-X2-1 |
| Authority across processes | `Cx::attenuate` caveats stay inside one process. Only the Warrant/`forl-signer` token crosses, and the core re-verifies it | **DESIGN** | INT-cc3-7 |
| Episode time | `forl-clock` (integer `SimTimeNs`, Cx-free; consumes `forl-runtime`'s Philox seed tree) is the episode and leaderboard time authority | **DESIGN** | RR4 §11 rec. 3; B1 §6.9 |
| Lab | `LabRuntime` covers protocols and concurrency only: seeds 0..999 in CI with DPOR; only the 12 runtime-fed oracles count | **DESIGN** | RR4 §2.6 |
| Budgets | `cost_quota`, in simulation work units, is the fairness budget. Wall deadlines are the safety envelope only. Retries are charged cumulatively | **DESIGN** | spine §6 machine envelope |

### 58.2 What asupersync 0.7.0 provides (FACT, `asupersync@v0.7.0` = `d6364ac476b51b5dea9abeb10d7897d96ac8fba3`)

| Surface | Location | FORL use |
|---|---|---|
| `Budget { deadline: Option<Time>, poll_quota: u32, cost_quota: Option<u64>, priority: u8 }` | `src/types/budget.rs:177` | `JobBudget` maps onto it (§58.5) |
| `CapSet<SPAWN, TIME, RANDOM, IO, REMOTE>`, `All`, `None` | `src/cx/cap.rs:85, :99, :102` | region capability rows (§58.4) |
| `Cx::restrict<NewCaps>` (zero-cost, `NewCaps: cap::SubsetOf<Caps>`) | `src/cx/cx.rs:1573` | narrowing when entering a child region |
| `Cx::budget`, `checkpoint`, `now`, `random_u64` | `cx.rs:2686, :2949, :3287, :3856` | `checkpoint` backs `WorkMeter`; `now` only in S1 supervision; `random_u64` is never used for simulation |
| `CpuCx`, `scoped_cpu(worker_cap, f)` | `src/cx/scoped_cpu.rs:173, :339` | candidate vehicle for calling K kernels from E (semantics tested by BD-042 with INV-RT-03; G-SUB-RESOLVE records only the pin) |
| `drain_root_region`, `shutdown_drained` | `src/runtime/builder.rs:5242, :5266` | shutdown path; regression target (B3 §2.1) |
| `CancelKind { User, Timeout, Deadline, PollQuota, CostBudget, FailFast, RaceLost, ParentCancelled, ResourceUnavailable, Shutdown, LinkedExit }` | `src/types/cancel.rs:264-287` | mapped to `QualifiedOutcome` (§58.6) |
| `[ASUP-E009]` IO denial without IO capability | `src/cx/io_gate.rs:8, :20, :50` | IO confinement is enforced by the runtime, not only by lint |
| `EntropySource`; `OsEntropy` (`getrandom::fill`); `DetEntropy`; strict-entropy mode (`enable_strict_entropy`, `StrictEntropyGuard`: ambient OS entropy panics, "use Cx::random_* instead"); `getrandom = "0.4"` is a non-optional dependency (`Cargo.toml:505`) | `src/util/entropy.rs:17, :102–108, :135, :327–405`; runtime default `OsEntropy` at `src/runtime/state.rs:3299`; `RuntimeBuilder::with_entropy_source` at `src/runtime/builder.rs:4122`; lab `DetEntropy::new(config.entropy_seed)` at `src/lab/runtime.rs:2520` | the confirmation entropy path (§58.4; OPEN-SEC-02, DESIGN); strict mode in world-stepping processes |
| `Cx::random_bytes` (`Caps: HasRandom`; values never traced, `br-asupersync-lw9q66`) | `src/cx/cx.rs:3878` (`random_u64` at `:3856`) | mints `ArenaSecret` and confirmation seed blocks inside `ScenarioVaultRegion` only |
| `LabRuntime::with_seed`, `certificate`, `is_quiescent`, `run_until_quiescent`, `run_async_under_lab` | `src/lab/runtime.rs:2610, :2658, :3355, :3665, :6321` | lab matrix (§58.7) |
| `LabConfig` `seed`, `entropy_seed`, `worker_count`, `max_steps`, `chaos`, `auto_advance_time` | `src/lab/config.rs:125, :130, :135, :147, :152, :167` | lab matrix |
| Licence `LicenseRef-MIT-OpenAI-Anthropic-Rider` (the same rider heads `LICENSE` in every pinned suite repo: frankensqlite, fastmcp_rust, frankensim, franken_accounting, franken_mining, frankenscipy, franken_networkx, frankentui, frankensearch) | `Cargo.toml`; each repo's `LICENSE` | OPEN-OWN-05 (§69.2), which covers the whole suite and FORL's own licence |

**FACT.** The suite contains three unrelated `Cx` types: `asupersync::Cx<Caps>`, `franken_kernel::Cx<'a, C>` and
`fs_exec::Cx` (B3 §2.1: `AS@v0.7.0/franken_kernel/src/lib.rs:528`; `FS/crates/fs-exec/src/cx.rs:579`). A `Cx` from one
asupersync version is not a `Cx` of another (`fastmcp_rust@83e9186372/Cargo.toml:42-43`). FORL never converts
between them, and `fs-exec` never enters the main closure.

### 58.3 How a kernel is cancelled without a `Cx`

K kernels need two things a `Cx` would give them: a work budget and a cancellation probe. `forl-types` (S0) defines
both as an inert trait. `forl-runtime` implements it. K sees only the trait.

```rust
// forl-types (S0): the only runtime-shaped thing K ever sees
pub trait WorkMeter {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop>;   // sim ticks, flash iterations, pivots
    fn remaining(&self) -> WorkUnits;
}
pub enum Stop { Budget, Cancelled }                // K maps Stop to its own typed refusal (107, 923, 931 …)
pub struct WorkUnits(pub u64);

// forl-runtime (S1): the implementation over asupersync
struct CxMeter<'a> { cx: &'a Cx<CapSet<0,0,0,0,0>>, spent: u64, quota: u64, poll_every: u32 }
// charge(): spent += units; if spent > quota → Stop::Budget; every `poll_every` charges → cx.checkpoint()
// maps a pending cancel to Stop::Cancelled. Deterministic: the meter polls on charge counts, never on wall time.
```

**DESIGN.**
- A kernel's result never depends on when the meter is polled: polls happen at charge counts.
- A `Stop` makes the kernel return a typed refusal with its partial state discarded. "Best so far" is never
  returned as a result (B3 §5.2).
- This is the INT-cc3-11 rule generalised: fsci's ODE event and Jacobian callbacks are plain `fn` pointers, so a
  refusal inside the RHS travels through the RHS closure's captured status cell. The integrator's return is then
  overridden by that status.

### 58.4 Region tree and capability rows (DESIGN; adapted from RR4 §2.8)

```text
ForlProcessRegion (forl-runtime root)                      rest_for_one
├── StoreRegion            CapSet<0,1,0,1,0>   the one fsqlite writer, append log, CAS (§62); !Send Connection
├── ScenarioVaultRegion    CapSet<0,0,1,1,0>   forl-arena: seal secret, confirmation seed roots (§63.6); the only RANDOM row
├── ArenaRegion                                one_for_one
│   └── EpisodeRegion{SeasonId}*               one_for_one; OB-EPISODE
│       ├── PlantStepRegion    CapSet<1,0,0,0,0>   forl-world steps; K kernels via CxMeter (scoped_cpu candidate)
│       ├── AgentSessionRegion CapSet<0,0,0,1,0>   ActorPort over forl-wire only; OB-ACTION
│       └── ScoringRegion      CapSet<0,0,0,0,0>   marks, CRN pairing; pure
├── SolverRegion           CapSet<1,0,0,0,0>   forl-opt; one solver thread per solve (§61)
├── WorkerBridgeRegion     CapSet<0,1,0,1,0>   fsim-worker, search-worker, mcp island (forl-wire frames)
├── FinanceBridgeRegion    CapSet<0,1,0,1,0>   forl-fa-bridge outbox and lease → `fad` / `fa --json`; OB-POST
└── OperationsRegion       CapSet<1,1,0,1,0>   ingest, CLI service, sitrep; OB-NOMINATION for prepared effects
```

- **Supervision.** The root is `rest_for_one`, so a store failure restarts everything listed after it.
  `ArenaRegion` and `EpisodeRegion` are `one_for_one`: one bad season never restarts another.
- **RANDOM is 0 in every row but `ScenarioVaultRegion`.** Simulation randomness comes from the Philox seed tree keyed
  on `DesignId` (R1 §4.10; §61.5). `ArenaSecret` and confirmation seed blocks are minted with `Cx::random_bytes` in
  `ScenarioVaultRegion`. In the production runtime `forl-runtime` sets the source explicitly to asupersync's
  `OsEntropy` (`getrandom::fill`, the OS CSPRNG; §58.2) and records `entropy_source = "os"` in the stack-lock
  receipt. A confirmation mint refuses 719 unless the effective source is attested as OS entropy and agrees with the receipt. Under `LabRuntime` the same code
  draws from `DetEntropy`, so mint paths are reproducible in tests and never confirmatory. Processes that step sealed
  worlds enable asupersync's strict-entropy mode, so ambient OS entropy panics there; if vault and worlds share a
  process, RANDOM = 0 plus `check-caps` is the check [U: process layout]. No non-suite crate is admitted
  (OPEN-SEC-02 is DESIGN; OPEN-OWN-17 is unaffected).
- **TIME** appears only where wall deadlines are supervised (store fsync timeouts, bridges, operations).
  `PlantStepRegion` and `ScoringRegion` cannot read the wall clock, so INV-TIME-06 also holds at run time.

| Obligation | Opened when | Must end in | Leak detection |
|---|---|---|---|
| OB-ACTION | an agent move is accepted by `ActorPort` | a terminal receipt (applied, refused, cancelled) | lab task-leak and obligation-leak oracles |
| OB-EPISODE | a season starts | `closed`, or `invalid` and counted (INV-GYM-06) | `is_quiescent()` before the close record (bead `asupersync-wcc1f5`, RR4 §2.4) |
| OB-SEAL | a sealed-truth handle is lent to `PlantStepRegion` | dropped before the region closes; never serialized | compile-fail + lab finalizer oracle |
| OB-POST | an FA outbox slot is `Prepared` | `Committed`, `Refused` or `Indeterminate` (§62.6) | ledger foreign-key check |
| OB-NOMINATION | an `EffectIntent` is prepared | dispatched, expired or refused; `Indeterminate` resolved before retry (905) | warrant state-machine tests |

### 58.5 Budgets

```rust
pub struct JobBudget {                 // declared by every job; forl-runtime refuses a job without one (919)
    cores: u16, mem_bytes: u64, wall_ns: u64,          // safety envelope (spine §6)
    work: WorkUnits,                                    // fairness budget → AS Budget.cost_quota
    poll_quota: u32, priority: u8,                      // → AS Budget.poll_quota / .priority
    retries: RetryPolicy,                               // charged cumulatively against work and wall
    scratch: ScratchQuota,                              // per-root disk quotas for $BUILD_SSD and $BIG_SCRATCH, declared in the same budget
}
```

**DESIGN.**
- Gym agents and solvers are budgeted in **work units**: simulated ticks, solver iterations and flash iterations.
  A slower host then gives the same result, or the same typed refusal, as a faster one. A wall-clock budget would
  make a leaderboard measure the host.
- A wall deadline (`Budget.deadline`) is the safety envelope. When it fires, the outcome is
  `Cancelled{Timeout|Deadline}`. The season is counted `invalid` and kept (INV-GYM-06), never dropped.
- An agent's own latency is not a host failure. A remote seat's slow or lost wake resolves through §40.6's wake
  bridge (`Abstain` plus a `wake_timeout` count), use the independent host deadline only for season-level termination (R3-cc_C-08).
- Retries spend from the same budget, so a retry loop cannot launder a timeout.
- The fork budget for what-if is ⌊5 s × parallel slots / p95⌋ (INT-cc3-8). `forl-whatif` refuses a larger fork
  count with 903 and never truncates silently.
- Scratch on `$BUILD_SSD` and `$BIG_SCRATCH` is charged against `mem_bytes`-class disk quotas declared in the same
  budget. No path is hardcoded.
- **Fork entitlement is frozen (EDR C10; single home §24.9).** The fork count ⌊5 s × slots / p95⌋ is computed once
  from the measured receipt and frozen in the `StudyDecl` as a work-unit entitlement for the whole comparison. A
  faster host completes the same entitlement sooner and never receives more counterfactual experiments; the 5-second
  figure stays a separate latency objective for interactive deployment.
- **The evidence machinery is inside the budget (EDR C06).** **DESIGN.** Typed `Claim<T>` values are built at
  domain entry and exit, durable decision outputs and crate-public contracts. Inside a checked transformation, values
  travel as columnar batches with immutable `ClaimRef`/`EvidenceContextId` handles, and one receipt covers a
  documented transformation over a batch; repeated provenance, licence sets, support and model versions are
  interned. A requested number expands to the same evidence trace in either form. The registry names which calls are
  algebra inside a checked transformation and which mint a new claim (owner: `forl-claim`, §7.2).
  **TARGET.** G-SP-03a's ≥ 300 hourly refinery-years per core-hour (BET-02; §16) is measured on a production-like refinery-year with
  evidence capture, CAS, canonical encoding, checkpoints, what-if forks and claim expansion all on. The receipt
  publishes bytes per refinery-year, retained versus reconstructible state, allocator activity, hashing time and p95
  explanation latency, and compares the expanded evidence of the scalar and batched paths on identical fixtures
  (equal traces are the honest control; a batched path that drops one input's licence is the planted defect). The
  target's fate is a measured question, not a presumed miss [U: no measurement yet].

### 58.6 Cancellation and outcomes

| `CancelKind` | `QualifiedOutcome` (B3 §2.3) | Season / effect consequence |
|---|---|---|
| User, Shutdown, ParentCancelled, LinkedExit | `Cancelled { resumable_checkpoint }` | Season `invalid` (counted) unless resumed from a checkpoint whose digest matches |
| Timeout, Deadline | `Cancelled { resumable_checkpoint: None }` | `invalid`; the receipt records the budget |
| PollQuota, CostBudget | `Refused { code: 903 }` | A typed work-budget refusal, not a crash |
| RaceLost, FailFast | `Cancelled` | The loser drains (lab loser-drain oracle) |
| ResourceUnavailable | `Refused { code: 903 or 905 }` | 905 when an external effect may have happened |
| any, during commit | `Indeterminate { query }` | Store or FA state is resolved by query before any retry (905) |

**DESIGN, two-phase commit.**
1. K computes the result.
2. E asks `StoreRegion` to append under an open obligation.
3. A cancel that arrives during the append drains: the record is either fully appended with its digest, or absent.

Teardown writes the season-closed record only after `is_quiescent()` holds (RR4 §2.4).

### 58.7 LabRuntime: what it proves and what it does not

- **The lab matrix** (RR4 §11, line 302), run with asupersync's `DporExplorer` (`src/lab/explorer.rs:809`). Each
  scenario runs over a pinned regression set (seeds 0..999 plus every seed that ever failed, after
  `schedule_minimizer`) and a rotating window whose base seed derives from the commit digest. It gates on the
  `ExplorationReport`: zero violations; the count of unique trace classes reported for fixed and rotating lanes separately; on comparable fixed-regression
  runs it may fall only with an ADR. Print `top_unexplored` and pin the scenario, asupersync version and explorer
  configuration (C005). The scenarios are:
  - episode lifecycle;
  - agent disconnect and reconnect;
  - cancel during an LP solve;
  - a crash at every reserve, commit or publish boundary;
  - multi-agent non-interference.
- **Only the 12 runtime-fed oracles count as evidence** (RR4 §2.6, AS `README.md:351-366`):
  task leak, obligation leak, quiescence, loser drain, finalizer, region tree, deadline monotonicity, cancellation
  protocol, cancel correctness, DOWN order, supervision, reply linearity.
- **FACT (C005, PART; RR4 §2.6).** `trace_fingerprint` identifies a schedule class under one asupersync version.
  0.7.0 changed DPOR and causality tracking. It is therefore **never** part of episode or battery identity. Episode
  identity is the domain log root (§62.3).
- **What the lab does not prove.** Numerical determinism (§61), bitwise trajectories, or that FORL bridges drain
  (B3 §2.1). Those are G-SP-08 and G-SUB-REPLAY.

### 58.8 Invariants, gates and kills

| ID | Statement | Verification |
|---|---|---|
| INV-RT-01 | Exactly one `asupersync` package id in the main closure (no path or git duplicate, no equal semver from another source) | `cargo metadata` check in CI; INT-AS-001 |
| INV-RT-02 | Only `forl-runtime` names asupersync; only `forl-store` names fsqlite | `xtask lint deps` (INV-OWN-01) |
| INV-RT-03 | No K crate depends on asupersync or takes a `Cx` (stricter than mining L-3) | `check-caps` |
| INV-RT-04 | No C0/C1 record contains AS wall time or a trace fingerprint | schema lint + golden test |
| INV-RT-05 | Every job carries a `JobBudget`; retries are cumulative | 919; lab test |
| G-RT-01 (M0 arm) | Over the 12 runtime-fed oracles (§58.7): a crash at every reserve, commit or publish boundary of `StoreRegion` and the M0 bridges; drain with finalizers; lost-response and stale-generation tests (904); `is_quiescent()` teardown; DPOR coverage, §58.7 | CI |
| G-RT-01 (M1 arm) | The rest of the §58.7 matrix once its slices exist: episode lifecycle, agent disconnect and reconnect, cancel during an LP solve (`SolverRegion`), multi-agent non-interference; same oracles and coverage rule | CI |
| KILL-RT-01 | A drain or cancel-commit failure whose reproducer seed is still failing 14 days after it was filed, or at the next phase exit, whichever comes first | the affected path is serialized (B3 §2.2 fallback), with terminal task and lease counts and effect receipts required before it reopens |

**Failure modes.**
- A K crate gains a transitive `Cx` through a convenience crate. Detection: `check-caps` walks the full closure,
  not direct edges only.
- A parked cancel batch is unpublished at drain (`asupersync-wcc1f5`). Detection: wait on `is_quiescent()`.
- An SCI rayon pool ignores cancellation. Detection (INT-cc3-10, BD-311): inject cancellation at three deterministic
  lab barriers: after the solve request is accepted and before iteration one, during a solver iteration, and after
  the last iteration but before publication. Each schedule must drain its `SolverRegion` within the declared
  budget, leave zero orphan tasks or obligations and publish no result from the cancelled generation. A concurrent
  unaffected solve and an uncancelled run must complete. A pool that ignores a cancellation fails the test.
  Response: sequential entry points (INT-cc3-10).

**Phases.** WK0 creates `forl-runtime` with the lab harness. M0 delivers G-RT-01's M0 arm and INT-AS-001. M1 adds
G-RT-01's M1 arm and the episode regions with the gym. M3 adds `FinanceBridgeRegion` production. Upgrading asupersync reopens G-RT-01 and
G-SUB-RESOLVE (B3 §2.1).

## 59. Suite consumption and the foundation dependency ledger

### 59.1 Verdict table (Brenner B3 hypotheses after X2 and ADJ_cc3)

| Hypothesis | Verdict | Confidence | Ground | Reverses when |
|---|---|---|---|---|
| H-B3-A: one Cargo process for the whole suite | **KILL** | high | fastmcp `=0.6.2` wraps its `Cx` in `McpContext` (`fastmcp_rust@83e9186372/crates/fastmcp-core/src/context.rs:1713-1715`); no single AS pin links fastmcp and fsqlite HEAD (C010, PART) | UA-FCHEM-19 (fastmcp on AS 0.7) |
| H-B3-B: one worker per dependency | **DOWNGRADE** | medium | The 122.7 µs mean was a host-load artifact. CPU per round trip is ~18–24 µs (median ≈ 22 µs): ≈ 5.8% of the per-refinery-year core budget at 48 calls/h under B3's 1,000 refinery-years per machine-hour target on a 36-core host. The real ground: one round trip costs at least one PR evaluation (1.1–12 µs), so only whole PT, PH or solve requests go remote (X2 §2.1; DR-X2-2) | a measured per-item path cheaper than local |
| H-B3-C: own the kernels | **KILL, narrowed** | medium | The kill covers lifting upstream artifact semantics (matdb compile and verify, the FA ledger, the FS store seal). FORL domain kernels and the FORL catalogue manifest survive (DR-X2-3) | — |
| H-B3-D: qualify through independent receipts | **SURVIVE, amended** | medium | Amendments DR-X2-5..10: toolchain, catalogue seal, isomer IDs, LP equality classes, uncertified regimes, FA timing (DR-X2-4) | — |

### 59.2 Toolchain and the FrankenSim leaf closure (FE-08, FE-30)

- **FACT (each repository's HEAD, 2026-11-27).**
  - 10 of 12 suite repositories pin `nightly-2026-08-31`: asupersync, frankensqlite, frankentui, frankenscipy,
    franken_networkx, frankensearch, franken_accounting, frankengraphdb, franken_mining and robotics.
  - fastmcp pins 08-25.
  - FrankenSim pins `nightly-2026-07-06` (`frankensim@f2cc89fb85/rust-toolchain.toml:15`).
  - X2 ran `cargo check` (only) of `fs-qty` on 08-31; it type-checked with a next-solver warning (DR-X2-5; DR-19).
- **FACT, direct FS dependencies at f2cc89fb85, read from each `Cargo.toml`.** `fs-blake3`, `fs-math` and `fs-obs`
  have no FS dependencies.

  | FS crate | Direct FS dependencies |
  |---|---|
  | `fs-qty` | `fs-blake3` |
  | `fs-evidence` | `fs-blake3`, `fs-obs`, `fs-qty` |
  | `fs-ivl` | `fs-evidence`, `fs-math` |
  | `fs-matdb` | `fs-blake3`, `fs-evidence`, `fs-ivl`, `fs-qty` |
  | `fs-thermochem` | `fs-math`, `fs-matdb`, `fs-qty` |

  So `generic_const_exprs` reaches every consumer of `fs-evidence` and `fs-matdb`. The single-importer rule
  isolates *types*, not the compiler requirement (FE-30; qualifies DR-15 and LC-2).
- **DESIGN: direct dependencies (FE-08 asks for the list).**

  | FS leaf | Direct FORL importer | Why direct | Also transitive via |
  |---|---|---|---|
  | `fs-blake3` ("pure safe-Rust BLAKE3") | `forl-types` (`Digest32`) | One hash for CAS, receipts and `forl-verify` (§62, §63.5) | fs-qty, fs-evidence, fs-matdb |
  | `fs-math` | `forl-qty` (re-exports `det::{exp, ln, pow …}` at `crates/fs-math/src/det.rs:62, :98, :711` and `canonical_nan`) | C0 and C1 lanes call FS's strict-mode functions, "bit-identical on every conforming target by construction" (`fs-math/src/lib.rs:1-12`); platform libm is banned there | fs-ivl, fs-thermochem |
  | `fs-ivl` | `forl-opt` (M1) | outward-rounded intervals via `next_up`/`next_down` for the checker's dual bounds (`fs-ivl/src/lib.rs:1-7`) | fs-matdb |

- **DESIGN: admission (G-SUB-RESOLVE, M0).**
  - `nightly-2026-08-31` is admitted only when the **build and test** closure of every FS leaf FORL imports passes
    on it, on native arm64 and x86-64. BD-028 runs `cargo +nightly-2026-08-31 test -p <crate>` for each of
    `fs-qty`, `fs-evidence`, `fs-matdb`, `fs-blake3`, `fs-math`, `fs-ivl`, `fs-thermochem`, `fs-eproc` (FD-22),
    and FD-17's dev-only `fs-casebook`, `fs-detaudit`, `fs-mms`, `fs-vvreg` and `fs-voi` [U until run].
    Record test counts and exits by crate and ISA. Use a separate checkout with read-only sources and scratch build
    products.
  - The receipt binds the admitted FS revision by full 40-hex commit. Evaluate f2cc89fb85 or an explicitly chosen
    later revision. When FS HEAD at execution differs, test and record it as a separate candidate. The earlier pin
    predates thermochem fixes 17e9a9d6f8 and b21249bd88 (§53.1; INT-cc3-14). The comparison HEAD at drafting was
    819d36bd96.
  - The receipt records every path by which `fs-qty` is compiled (FE-30). A new path is a lockfile diff that
    re-opens the gate.
  - A monitor bead watches `generic_const_exprs` upstream. A breaking change there is a stack-lock event (901).
- **DESIGN: named fallback F-TOOL (FE-08).** If the leaf closure fails on 08-31, the FS leaves run on FrankenSim's
  own nightly behind `forl-fsim-worker`. The supported slices are:
  - (a) `forl-qty` uses a FORL-owned dimension algebra, parity-tested against `fs-qty` inside the worker workspace;
  - (b) pack reading is `from_bytes_verified` in the worker, returning verified bytes and typed rows over
    `forl-wire`;
  - (c) thermo calls go to the worker as whole PT, PH or flash requests (DR-X2-2 granularity);
  - (d) `forl-balance` keeps its own i128 closure, and reaction certificates come from the worker.

  F-TOOL costs a round trip per flash request, and C1 classes then also carry the worker's host scope (§61.6).
  FD-22 retains its registered uncalibrated fallback when the `fs-eproc` pin cannot be admitted.

### 59.3 The foundation dependency ledger (FD; R1 §1.4, updated)

Pins were read from each repository's working tree on 2026-11-27. Only one FS revision may be admitted for all
`fs-*` crates (INT-cc3-14).

| FD | Upstream @ pin | FORL consumer | Mode | Gate | Fallback |
|---|---|---|---|---|---|
| FD-01 | asupersync `=0.7.0` (registry; tag d6364ac476) | `forl-runtime` | pin | G-SUB-RESOLVE, G-RT-01, INT-AS-001 | serialize the path (KILL-RT-01) |
| FD-02 | frankensqlite @9433883bb3: its asupersync is `0.7.0`, `default-features = false` (`Cargo.toml:216`), locked from the registry with the same checksum (`Cargo.lock:158-161`) | `forl-store` | pin, minimal features (`native` first) | G-STORE-01 | append log plus rebuildable index; SQL absent |
| FD-03, FD-04 | `fs-qty`, `fs-evidence` @FS; UA-FORL-23 (unit aliases, optional) | `forl-qty`, `forl-claim` | pin | G-SUB-RESOLVE | F-TOOL |
| FD-05 | `fs-matdb` and `xtask matdb-pack` @FS; UA-FORL-21 (parameter uncertainty), -22 (`matdb-catalog --root`), -25 (path-independent output, only if PK-2 fails) | `forl-matdb`, `xtask` | pin; pack compiler offline | G-SUB-PACK (M0–M1, fixture packs, FE-07) | keep only valid, independently identified packs |
| FD-06 | `fs-thermochem` at the 40-hex FS revision in the admitted stack lock, no default features; capped at `one-host` (`xtask/src/kitchen_claims.rs:79`); UA-FORL-20 (PR card adapter, M1), -24 (electrolytes, M4), -27 (PR78/Twu α laws, M2) | `forl-thermo-bridge` | pin; record T-2/T-3/T-9 at candidate revision before promotion | G-SUB-THERMO (M1–M2) | previous admitted provider, validated tables, or refusal |
| FD-07 | `fsci-integrate`, `fsci-opt`, `fsci-sparse` @f2545c6b0f | flowsheet, opt, recon, calib-market | pin; sequential entry points; §56's dev probe uses the same admitted adapter | G-SUB-OPT | analytic fixtures |
| FD-08 | `fnx-classes`, `fnx-algorithms` @16d42659c9 | flowsheet, crosswalk | pin; `fnx-runtime`'s `asupersync-integration` feature **off** | — | local deterministic traversal |
| FD-09 | `clarabel` 0.11.1 (non-suite) | `forl-opt`, feature `clarabel` | **blocked**: no production `Cargo.toml` links it until OPEN-OWN-17 is ruled (FE-17) | G-SUB-OPT | `fsci-opt`, `fmine-lp` |
| FD-10 | fastmcp_rust @83e9186372 (AS `=0.6.2`, `Cargo.toml:44`) | `forl-mcp` island | island | competence gate, surface arm (FE-03) | CLI |
| FD-11 | frankentui @50f141494b (its asupersync executor is optional and stays off) | `forl-tui` | pin | G-SG-05 at M3 | CLI and JSON |
| FD-12 | frankensearch @b2793dd22b | `forl-search-worker` | worker | — | exact metadata lookup |
| FD-13 | franken_accounting @47a8b993e9: AS by git rev `78b64636…` at `=0.5.0`, default features off (`Cargo.toml:64`) | `forl-fa-bridge` | oop (`fad`, `fa --json`, `fa-verify`) | G-SUB-FA prequal (M1–M2), GATE-M3-FA | KILL-FA-01 → local C0 ledger labelled "no FA certification" |
| FD-14 | FrankenSim worker (store parity; `l3-physics` after RECONV) | `forl-fsim-worker` | worker | G-SUB-PACK (parity), G-SUB-REPLAY | explicit oracle unavailability |
| FD-15 | `fmine-recon@a99a6eccb5` (lead ruling; **supersedes R1 ADR-011's `7ccdef62`**; ADR-011's status: §0.8). FACT: `git ls-tree` shows `bias.rs`, `identifiability.rs` and `certificate.rs` at a99a6ecc and not at 7ccdef62; commit a99a6ecc is "hierarchical bias posteriors, identifiability VOI, ReconciliationCertificate" | `forl-recon` | lift with `PROVENANCE.md` (origin, rev, licence, changes, upstream golden vectors; ADR-022) and an upstream-diff test | G-M1-RECON | — |
| FD-16 | `fmine-lp` by git rev, never by path (INT-cc3-13) | `forl-conformance` (dev); `forl-opt` feature `pdlp` (FE-17 fallback) | dev; fallback backend | G-SUB-OPT | cold `fsci-opt` |
| FD-17 | `fs-casebook`, `fs-detaudit`, `fs-mms`, `fs-vvreg`, `fs-voi` @FS | `forl-vv` | dev | G-VV-RG5 | — |
| FD-18 | `fs-blake3` @FS | `forl-types` | pin, direct | G-SUB-RESOLVE; official test vectors | — |
| FD-19 | `fs-math` @FS | `forl-qty` | pin, direct | G-SUB-RESOLVE; G-NUM-01 | F-TOOL (a) |
| FD-20 | `fs-ivl` @FS | `forl-opt` | pin, direct (M1) | G-SUB-OPT | exact rational checks only |
| FD-21 | one signature crate (algorithm by ADR; Ed25519 a candidate; suite precedent `ed25519-dalek =3.0.0` in frankensearch) | `forl-signer`, `forl-verify`, `forl-warrantd`, `forl-warrant` (public-key verification only, consumed by `forl-cli` `warrant release` under INV-WAR-14) | pin; non-suite: provisional for non-durable M0–M1 keys; durable signing waits on OPEN-OWN-19 (§69.2) | G-WAR-02, G-SEC-01 | M0 dev keys only, non-durable (§63.3) |
| FD-22 | `fs-eproc` @ admitted FS rev | `forl-calib` | pinned runtime; §10.5 pairwise e-process and §38.6 e-BH | `forl-vv` tests through the wrapper | preserve uncalibrated fallback |

### 59.4 Every other suite and FrankenSim crate: posture

| Crate or repo | Posture | Reason |
|---|---|---|
| `fs-matdb-store` | worker, test-only parity oracle at G-SUB-PACK (M0–M1); divergence refuses 918 | `seal_corpus` and `require_sealed` live only there (`crates/fs-matdb-store/src/lib.rs:1198, :1215`); its closure has a sibling SQL path (B3 §2.1). FORL's seal is the catalogue manifest (§62.4) |
| `fs-material`, `fs-gas`, `fs-conduction`, `fs-airflow`, `fs-ports`, `fs-couple` | worker feature `l3-physics`, M6 | heavy closures, reaching `fs-exec` (B3 §2.1) |
| `fs-exec` | never in the main closure | its own `Cx` (B3 §2.1) |
| `fsci-conformance` | not consumed | depends on asupersync (`frankenscipy/crates/fsci-conformance/Cargo.toml:43`) |
| `fsci-sparse`, `fsci-linalg` rayon; `fnx-algorithms` rayon | consumed with sequential entry points or pinned pools | `rayon = "1.12.0"` (`fsci-sparse/Cargo.toml:31`), `rayon = "1"` (`fsci-linalg/Cargo.toml:26`) and rayon 1.10.0 in `fnx-algorithms` are outside AS cancellation (INT-cc3-10; UA-FORL-12) |
| frankengraphdb (AS 0.6.0) | never in FORL's closure | FA's own dependency, behind FA's process boundary |
| `fmine-verify`, `fmine-gen` seal, `fmine-authz` | precedent only | the `forl-verify` shape; `SealedTruth` type privacy reused, `SealKey` derivation **not** reused (§63.6); HMAC roots rejected (DR-X5-1) |
| `franken_kernel` | not consumed | a different `Cx` |
| franken_chemistry | property artifacts by content digest only, with use permission; no code edge | the local working copy has no git. The EDR inspected a GitHub snapshot at `e397f7ec45a36a66f9d960ab9896b151fa48e0d8`, whose README describes a **plan-only** repository: its protocol-specific observables and ordered histories are design coordination for `forl-lab` (§60.3), not reusable production crates (§59.6; OPEN-SUITE-01) |
| franken_robotics | patterns only (D-classes, ADR-ARENA-*) | no code edge |
| frankenpandas `fp-io`, arrow, parquet | not consumed | mining L-5 precedent (`fp-io` pulls arrow and parquet unconditionally) |

### 59.5 Upstream asks routed by Piperack (R1 §4.12)

- **UA-FORL-01** toolchain [FS], **UA-FORL-02** isomer IDs, **UA-FORL-03** matdb namespace.
- **UA-FORL-12, -13** SCI sequential entry points and the ODE refusal channel.
- **UA-FORL-14..16** FA units BBL60, MT, MMBtu and RIN [FA]. FA has 13 units and no BBL60
  (`franken_accounting@47a8b993e9/registries/units.toml:15-120`; C002, VER).
- **UA-FCHEM-19** fastmcp on AS 0.7, which would close the MCP island.
- **UA-FORL-20..30** (§56.1): UA-FORL-20..27 bind to FD-03, FD-05 and FD-06. UA-FORL-28..30 route the RECONV receipt, the FS seed-v1 contribution under PK-10 and the pair-parameter profile to the §59 owner for FD binding. UA-FORL-26 is a documentation refresh with no
  dependency edge.

Every ask is filed through the owner (ADR-022). None is a FORL dependency on a date.

**OPEN-SUITE-01.** How do we pin a franken_chemistry artifact without a commit? Fail-closed default: admit only by
content digest plus a recorded use permission, as evidence of class `Transferred`, never `Measured`. A GitHub commit
now exists (§59.6), but a plan-only snapshot has no artifact to admit, so the default stands.

### 59.6 Commit-pinned inspections and the dependency admission identity (EDR C11, C12; EDR summary §11)

**FACT (EDR source reads, 2026-11-28; links in the review's repository-evidence table).** These are commit-pinned
**inspections**: they identify the source a reviewer read. None is a FORL pin, an upgrade instruction or a
qualification, and no build was run. The FD ledger (§59.3) keeps its own pins until an admission receipt changes one.

| Repository @ inspected commit | What was read | What it establishes for FORL | What it does not establish |
|---|---|---|---|
| asupersync @`3b67788057ca9c5577d3885f727f2d4a74fac6a3` | Cargo manifest and source contract | supports the 0.7.0 runtime side of the island split (§58, §60.6) | that FD-01's registry `=0.7.0` and this source are the same build input |
| fastmcp_rust @`b560b529d6d323ed1ffee605c2ad1468636131cb` | manifest | still pins asupersync `=0.6.2`, so the `surfaces/mcp` island stays (H-B3-A KILL; UA-FCHEM-19 open) | — |
| frankensqlite @`b6586d7a50645dbda4e94afb06d4a3a2c789a2ab` | manifest | source uses asupersync 0.7.0 while its manifest warns that the published 0.5.1 package uses 0.6.2: a **version number is not a dependency identity** | which form FD-02 resolves to without the admission tuple below |
| frankenscipy @`620d9a77e501480ed9461d721a89bf34aefc43bc` | `crates/fsci-opt/src/linprog.rs` | LP is a **bounded primal** revised simplex plus a **predictor–corrector IPM**, with **no presolve** (§61.1, §61.3). The `HighsDs` method spelling is an API name, not evidence of a HiGHS dual-simplex implementation | LP latency or correctness on FORL's cases (G-SUB-OPT measures those) |
| frankensim @`986403454878a41ae315d4b88664c863264c00d8` | `fs-thermochem` Peng–Robinson `partial_caloric.rs`; `fs-ivl/CONTRACT.md` | source-bound partial-molar calorics are a reuse candidate for selective material and energy transfers (§53, §55) | ideal references and phase/domain admission, which the caller still owns |
| franken_chemistry @`e397f7ec45a36a66f9d960ab9896b151fa48e0d8` | README and root inventory | plan-only; design coordination for method observables (A03) | any implemented API |
| franken_accounting @`f32c64a610fc1a3ab19f950d4f98057927ee29f9` | `fa-journal/src/external_subledger.rs` lines 1–340; `registries/units.toml`; README | gross folding of submitted detail is checked canonically and the code expressly does **not** prove source completeness (§62.6). The unit registry still has the original 13 units and **no BBL60** (UA-FORL-14 stays open). The README still reports verified status **RED** at `46e48c36102d` (2026-11-23) | that the bridge can treat FA acceptance as completeness or valuation evidence |
| franken_mining @`d3f733413703b933b2717d66730f43caa3bedac4` | README | working CLI decision workflows (purchase/hold/defer, shared capacity, liquidity) are product **patterns**; full M0 assurance is still open there | that the described executions were rerun |
| agentic_coding_flywheel_setup @`f666028ed74b82cfc1fc492d00ac06ad6bc16db1` | `acfs/onboard/lessons/36_dsr.md` | DSR (Doodlestein Self-Releaser) is an existing local/remote build and release option (C12 below) | an owner mandate to adopt it |

**DESIGN: dependency admission identity (EDR C11).** An admitted dependency is bound to the tuple
`(repository commit or registry checksum, source identity, enabled features, target, toolchain, build profile)`, with
the downstream closure tests that consumed it. A same-version dependency from a different source, or with an altered
feature closure, reopens admission (901); an unchanged permitted closure stays green. A fresh HEAD, stale prose or a
passing `cargo check` is never qualification, and nothing upgrades automatically. Liveness: a fixture that swaps the
published frankensqlite 0.5.1 (asupersync 0.6.2) for the 0.7.0 source at the same version string must reopen
G-SUB-RESOLVE; the honest control (identical tuple) passes. The island design is kept as an asset.

**DESIGN: memory-safety boundary statement (EDR C11).** Four claims are kept distinct and none implies another:
(1) FORL's own crates forbid `unsafe` (§60.5); (2) admitted dependencies may expose safe APIs over `unsafe` or FFI
internals, and that surface is inventoried per FD row by `xtask check-deps` (crate, `unsafe` presence, FFI, native
libraries) rather than assumed absent; (3) process isolation (islands, workers, the FA subprocess, Z-SIGNER) bounds
the blast radius of a fault in (2); (4) numerical correctness is a separate claim that only the independent checker
(§61.4) and the oracles support. A transitive "pure safe Rust" claim is never made beyond what the inventory shows.

**DESIGN: verification and release orchestrator (EDR C12).** The required checks run through one named orchestrator,
recorded in `AGENTS.md` and the engineering contract. DSR is evaluated against the local/remote worker and
artifact-provenance contracts before any parallel release system is introduced [U: adoption is an owner choice]. Every
run emits the runner-neutral evidence receipt of §62.6, so switching runners cannot change claim semantics, and
build/test execution stays separate from permission to publish a release (§63.8).

## 60. Workspace, crate map, layering and budgets

### 60.1 Verdict table

| Item | Decision | Label | Basis |
|---|---|---|---|
| Layers | §60.2 is normative: S0 → S1 → K → E → V → U → T, with dependencies pointing down only | **DESIGN** | ADR-002 (§0.8); FE-02 |
| Crate count | 75 = R1's 69 + `forl-emissions` (K, M1) + `forl-workforce` (E, M4) + ADR-029's `forl-lab` (K, M1 slice), `forl-compile` (E, M3), `forl-voi` (E, M3; M4 `fidelity`) and `forl-synth` (E, M5) | **DESIGN** | ADR-023; ADR-029 |
| Milestone closure | Five edges repaired: the M0 matdb manifest drops `assay` (a feature at M1); `forl-warrantd`'s four M5 adapters become features enabled at M5 | **DESIGN** | FE-02 (F2) |
| Gate prerequisites | Minimal slices move forward so no gate precedes the code it tests: `forl-warrant` and `forl-signer` to M0, `forl-mcp` to M1 | **DESIGN** | FE-03 |
| Phase rule | No hard phase lock. 507 is retired. The WIP budget measures **active allocation** (agent-hours and compute on beads ≥ 2 phases ahead, over a rolling window, with declared research allocations and aged blockers visible), not close counts; phase is computed from crate ownership. Close counts stay a diagnostic (§70.2 rule 2; EDR C13) | **DESIGN** | FE-04; FE-41; DR-23; EDR C13 |
| Islands | Six separate workspaces or processes. They speak only `forl-wire` (INV-OWN-09) | **DESIGN** | ADR-013; U04 (FE-24) |
| Budgets | 441–736 kLOC of product crates by M6 under the 1.15× ceiling; vv + xtask ≤ 15% (G-VV-RGR-09) | **TARGET** | R1 §1.2; B7; ADR-029 |

### 60.2 Layers (R1 §1.1, normative; FE-02 refinements)

| Layer | May depend on | Rule |
|---|---|---|
| S0 substrate, formats | S0 | std plus pinned pure crates behind one importer. No `Cx`, no IO. Registry code is bytes in, typed values out; file loading lives in S1/V |
| S1 runtime, authority, store IO | S0, S1 | the only layer that names asupersync (`forl-runtime`) or fsqlite (`forl-store`) |
| K kernels | S0, K | Cx-free: no clock, RNG, IO or `Cx<cap::None>`. Determinism C0 or C1. Budgets arrive only through `WorkMeter` |
| E engines | S0, S1, K, E | may spawn through `forl-runtime`; seeded streams via the seed tree; IO only through S1 |
| V services, adapters | ≤ V | ingest, the FA subprocess, workers, dispatch, the arena server |
| U surfaces | ≤ U | CLI, MCP, TUI, renderers; no domain law |
| T verification, tools | any | dev-only, except shipped `forl-verify` (std plus named hashing, codec and signature dependencies, FE-11) |

Same-layer edges in K and E are declared in `registries/crates.toml` and must be acyclic. The intended K order is:

| Tier | Crates |
|---|---|
| K0 | claim, basis |
| K1 | stream, assay, contract, rulebook, warrant, gym-contract |
| K2 | balance, thermo-bridge, tankage, **lab** |
| K3 | unitops, recon, plan, ledger |
| K4 | flowsheet, emissions, integrity |

**`forl-lab` layering (ADR-029; EDR PH-07).** `forl-lab` is K2: it reads `stream`, `assay`, `basis`, `qty` and
`claim` and imports no E crate. The method identifier `TestMethodId` (the canonical spelling by lead ruling; `MethodId` is retired) and the
`MethodObservable` type live in `forl-claim` (K0; lead ruling at EDR close), with their rows in
`registries/test_methods.toml`. `forl-lab` produces `Claim<MethodObservable>` values; `forl-contract` (K1) names a
method-defined spec and consumes those values as data, with no `contract → lab` edge (an upward K1 → K2 edge would
break the tier order). E-layer consumers (`forl-compile`, `forl-voi`, `forl-synth`, `forl-observe`, `forl-world` and the gym) call `forl-lab`
directly, and §60.3 lists each edge (EDR F-06).
Track A11's owners are `forl-contract` and `forl-lab`; `forl-world` is a consumer only, running the sealed-world
customer response law (lead ruling).

### 60.3 The crate table (R1 §1.2, updated)

Changes from R1 are in **bold**. "First" is the phase of the first slice; later slices are features (§60.4). kLOC is
the M6 budget. Codenames are from spine §5.

| Crate | L | Codename | Responsibility | FORL deps | Upstream (mode) | First | kLOC |
|---|---|---|---|---|---|---|---|
| forl-types | S0 | Piperack | ID newtypes (including `RegionId`, `MocTriggerId`, `ValuationPolicyRef`, `TurnaroundId`, `GradeToken` (`grade:<slug>`, §15.3), and the physics ids `UnitId` (process unit, `<site_uid>/<KIND>-<n>`), `UnitCardId`, `Rung` and `PassportId`, whose registry rows and unit-contract use stay with forl-unitops, §16.2); `DeterminismClass` and `HostScope` (§61.5, FE-08) and the §61.5 claim parts `WorkerInvariance`, `DeterminismClaim`, `ComputationDeterminism`, `EncodingDeterminism`, `ReplayInputScope`, `RegenerationScope`, `DependencyRef` and `TransformRef`; `SeatScope` (§33.2), `WoCriticality`, `SceFlags` (§21.9), canonical codec, `Digest32`; **`SimTimeNs`**, `SimDurationNs`, `UtcInstant`, `AxisInstant`, `QuadTemporalStamp<T>`, `AxisStamp`, **`AccessClass`**, `ClockDecl`, `ClockPeriod`; the §57.4 M0 additions `CivilDate`, `PeriodCode`, `PriorityClass`, `StableId` and `EventKey`, and the calendar and priority row value types that `forl-registry` parses for `forl-clock` (§60.7); `WorldIndex` keys; **`RightsLabel`** (single home §28.10: tenant, wall, licence-obligation and source ids, catalogue-free `union`; lead ruling, R1); `RefusalCode`, with the §41.8 payload types `RefusalPayload` (carrying `subcase: Option<SubcaseKey>`), `Fix`, `ActionCall`, `NextAction` and `RegistryRef` (S0 plain data, no serde); **`WorkMeter`**; **`KeyClass { NonDurableDev, Durable }`** (read by `forl-store`'s append hook without a signer edge, §63.9); `LaneTag` and the `GuardCheck` trait (S0 arguments of forl-src's `RightsOps::publishable_public`, §49.3; forl-claim maps `EvidenceLane` to `LaneTag`, forl-public's `PublicationGuard` implements `GuardCheck`); **`NoAuthorityFlags`** (plain data: five hard-false fields, no bool constructor; `forl-warrant::check()` enforces it; lead ruling R4-9) | — | **fs-blake3 (pin)** | WK0 | 8–12 |
| forl-qty | S0 | Piperack | `Quantity<Dim,Basis>`; **`VolumeBasis` (legal `VolumeStage` states plus ideality), `MeasurementMethod`, `CapacityBasis` (denominator × status × window)** (EDR C07); `Amount<U>`, `ElementVec`; `FailureFrequency` (alias `HazardRate`) distinct from `Probability`, with no conversion without a horizon (§21.7; EDR PH-14); money; VCF and shrinkage cards; additivity; **`RecourseOption` (§32.2; first produced at M2′ by BD-237, imported unchanged by `forl-capital` at M4; P3R R2-35)** | types | fs-qty (sole importer), **fs-math** | M0 | 6–10 |
| forl-registry | S0 | Piperack | **parsers and lints (bytes in)** for `registries/*.toml`, including typed `(TenantId, RegionId)` rows | types | — | WK0 | 5–8 |
| forl-wire | S0 | Flange | `WorkRequest`, `CheckedReceipt`, `QualifiedOutcome` frames; `JobBudgetDecl` (S0 mirror of `forl-runtime`'s `JobBudget`, kept in field parity by an xtask check; no dependency on `forl-runtime`) | types | — | M0 | 2–4 |
| forl-runtime | S1 | Piperack | the one `Cx`; regions; `JobBudget`; cancellation; seed tree; lab harness | types | asupersync =0.7.0 | WK0 | 4–8 |
| forl-store | S1 | Piperack | append log, CAS, receipts, vintages, migration lock; fsqlite projection | types, registry, runtime | fsqlite@9433883bb3 | WK0 | 8–12 |
| forl-src | S1 | Fenceline | `SourceCatalogRow`, vintages, the full `LicenceObligation` records and licence catalogue, the obligation-aware rights derivation (`RightsOps`: `derive`, `publishable_public`; §49.3), WK0 archive | types, store | — | WK0 | 10–14 |
| forl-signer | S1 bin | Warrant | human root keys; token, grant and ratification signing (Z-SIGNER) | types, wire | signature crate (FD-21) | **M0 (custody proof); M2 ceremony** | 2–4 |
| forl-claim | K | Retain | `Claim<T>`, evidence classes, NL-1..8, stamps; **`InfoKey` and `InfoFiltrationId`** (the shared filtration of §32.3, reused by §26.2, §29.9 and §32.9; consumed on several layers, so K0 is the only home that does not invert layering; EDR PH-17, lead ruling); **`TestMethodId` and `MethodObservable`** (method-defined observables, produced by `forl-lab`, read by `forl-contract` as data; ADR-029, lead ruling); **`ClaimState` and `KnowledgeState`** (the epistemic statuses, beside the stamps; §9.6, §11.1; lead ruling R4-9); carries `RightsLabel` from forl-types (FE-09; no store edge) | types, qty | fs-evidence (converted) | M0 | 10–16 |
| forl-basis | K | Cutpoint | `tbp5c-v1` and other bases; conservative maps; attribute monoid; `ComponentKind`, `ComponentLayout`, and the pure `ExactApportioner` and `RealizabilityOracle` interfaces, implemented only by forl-balance (§14.13; FE-35) | types, qty | — | M0 | 6–10 |
| forl-stream | K | Cutpoint | `StreamState`, `OriginVec`, n-ary merge and split, `StepReceipt`; blend-rule `PropertyMethodCard`s (§14.10, §54.7; M1) | **types**, basis, qty, claim | — | M0 | 6–10 |
| forl-balance | K | Tieout | C0 closure audits (i128); RG0 guard; reaction atom closure; `StoichMatrix`, `ReactionExtent`, `RealizabilityCheck`, exact apportionment and `ApportionmentReceipt` (§14.13; FE-35); the sole implementation of forl-basis's `ExactApportioner` and `RealizabilityOracle` (a lint refuses any other), which forl-stream, forl-basis, forl-assay (cutting) and forl-thermo-bridge receive by injection | **types**, stream, claim, basis | fs-qty `verify_conservation` via qty | M0 | 4–6 |
| forl-assay | K | Cutpoint | `AssayRevision`, `CrudeGradeCard`, cutting, `PseudoBinding`; characterisation `PropertyMethodCard`s (§54.7) | types, qty, basis, claim | — | M1 | 8–12 |
| forl-thermo-bridge | K | Pipestill | sole importer of `fs_thermochem` | **types**, **qty**, stream, basis | fs-thermochem (pin) | M1 | 6–10 |
| forl-unitops | K | Pipestill | `UnitKernel`; 25 `UnitKind`s by rung (R1's 22 plus `Desalter`, `GasPlant`, `Poly`, DESIGN, lead ruling); `ConstraintPassport` (`SeatRole`, `KnowledgeRef`, `ModelRef`, `DualRange` from `gym-contract`) | **types**, **qty**, **registry (the rows of `unit_cards.toml`, §16.2.6)**, **basis (K3→K0 declared: conservative structural subaccounts, §14.11 and §18.2)**, stream, thermo-bridge, assay, claim, gym-contract; **balance (K3→K2 declared: `StoichMatrix`, `ReactionExtent` and the card-load A·N check, §16.2.6)** | — | M1; M2 test-only `oracle-only` (§56), gated on FD-06/07 admission. The dev harness composes the PR bridge and FD-07's admitted adapter without a backward workspace dependency or a runtime edge to the heavy worker | 25–40 |
| forl-flowsheet | K | Pipestill | graph, recycles, tear sets, utilities and offsites | unitops, balance | fsci (pin); fnx (pin) | M1 | 12–18 |
| **forl-emissions** | **K** | **Pipestill** | **combustion, SMR, FCC regenerator, flare, fugitive and sulfur emissions from flowsheet port states passed in by the composer (no flowsheet edge); emission factors and methods as cards; feeds Gazette and permits** | **types, stream, qty, claim, basis, unitops** | — | **M1 (CO₂, SO₂)** | **6–10** |
| forl-tankage | K | Gantry | tank farm, `MovementLedger`, `LedgerMovementEvent` (`CustodyMovementEvent` and `InternalMovementEvent`, §20.5), carrier messages | types, stream, qty, claim | — | M1 | 8–12 |
| forl-recon | K | Tieout | reconciliation, gross-error tests, gap attribution, RCN0 parity; typed observation operators y = h(x, nuisance) + ε and incidence-built covariance (§27.3, §27.11; EDR PH-11, PH-12) | stream, balance, claim; types, qty (E-M1-22) | fsci-sparse; lift fmine-recon | M1 | 12–16 |
| forl-plan | K | Slate | formulations, three-gap `PlanCertificate`, `Solve`, (29.1) netback columns (§29.3), `ConstraintPassport` bindings; `BoundFrame`, `StatisticalBound`, `NonanticipativityCertificate`, `ExecutionProjection`, `TerminalBridge` (§26.3; EDR PH-17, PH-18, PH-24) | basis, qty, claim, contract, rulebook, unitops (declared K3→K3), **tankage** (K3→K2, for `RightKind::Storage` slots; EDR A04) | — | M1 | 10–16 |
| forl-integrity | K | Pipestill | damage mechanisms, IOW, RBI; `MechanismState` per mechanism (§21.6; EDR PH-15) | unitops, claim | alloy packs (data) | M4 | 6–10 |
| forl-contract | K | Netback | `ContractId`, `PartyId`, `PricingFormula`, (29.1) netbacks, obligations with actor-safe status (`KnowledgeState`, through `claim`) and hard-false flags (`NoAuthorityFlags`, through `types`) (§29.7; lead ruling R4-9) | types, qty, claim, rulebook (declared K1→K1 edge) | — | M1 | 8–12 |
| forl-rulebook | K | Gazette | `RuleEdition`, programs, RVO and RIN arithmetic | types, qty, claim | — | M1 | 8–12 |
| forl-ledger | K | Treasury | C0 journal and hydrocarbon subledger fed by both `LedgerMovementEvent` arms (`Custody` and `Internal`, §31.2) | tankage, qty, claim | — | M1 (unscored) | 6–10 |
| forl-warrant | K | Warrant | `DecisionClass`, `VerifiedEffect` (§44.3), `check()` (enforces S0 `NoAuthorityFlags`; lead ruling R4-9); grant conduct from S0 tenant/region registry rows; effect-content classifier | types, registry, claim | FD-21 (public verification only) | **M0 (invariants); M1 full** | 4–6 |
| forl-gym-contract | K | Shakedown | `WorldRunner`/`ActorPort`/`SeatAgent` (single home §34.7; §25.3 cites it), gym types, `StandingOrder(PolicyIr)`, the actor-visible `ChannelValue` (§24.4; its `KnowledgeState` is K0 `forl-claim`'s, lead ruling R4-9); **`PrimaryUtility`, `SecondaryTask`, `MatchedUninformedBenchmark`, and the manifest fields `DecisionServiceModel` and `CoordinationProtocol`**, **`ComputeEntitlement`** (§24.9; EDR C10) (FE-34; EDR GA-07, GA-20, A08); `PositionMandate`, `PositionMandateRef` and `HedgeMandate` (the type of `PositionMandate`'s `hedge` field) (M1; fields defined in §31.5; declared in every manifest where FOIL-7 applies, else 715 `study_parameter_undeclared`; `forl-treasury` consumes them from M3); the declaration-only `AttributionDecl` (see `forl-arena`); the evaluator-only `OracleProblem` (built by `forl-world` from truth and consumed by `forl-baselines`, with no `forl-truth` import); **the `IdentCert` family (§24.7: `IdentCert`, `IdentVerdict`, `EquivalenceClassReport`, `EquivMethod`, `EquivalenceClass`, `ParamBox`, `DeterminedContrast`, `QualifyingDesign`, `IdentDesign`; values computed trusted-side) and the hazard-law record (`LawKind`, closed-form parameters or an intensity table on the season clock, repair semantics, at-risk rule; `LawRef` is its digest), which `forl-world` fills from `forl-events` and hands to `forl-scenario` as data (P3R R2-03, R2-05)** | types, qty, claim, **rulebook** (`LimitSpec` for `HedgeMandate` position limits; §30.2, §31.5; lead decision X1-L1) | — | M1 | 5–8 |
| **forl-lab** | **K** | **Gantry** | **method-faithful virtual laboratory (A03; ADR-029): `Claim<MethodObservable>` values keyed by `forl-claim`'s `TestMethodId` and edition (vapour pressure D5191 apart from equilibrium TVP; `CetaneIndexD4737`, `CetaneNumberD613` and `DerivedCetaneNumberD6890` apart; CCR/MCR model cards), with sample conditioning, protocol parameters, applicability domain, repeatability and reproducibility, and measured or estimated status; prediction receipts sealed before results arrive (EDR PH-07)** | **types, qty, basis, stream, assay, claim** | — | **M1 (one vapour-pressure and one ignition-quality protocol); M3 full; M4 `qualification` (A11)** | **6–10** |
| forl-clock | E | Shadow Refinery | integer DES, decision-clock registry binding each `ClockDecl` to its `ClockRole`, canonical event order | types, runtime | — | M0 | 3–6 |
| forl-calib | E | Retain | forecast scoring, e-process, CRPS and Brier | claim, runtime; src (M2 `data-fitness`, A09: the source catalogue and `UseGrant`s, read as data); gym-contract (M2 `data-fitness`, A09: `InformationOption` costs, §11.7, read as data) | fs-eproc (FD-22) | M1 (M0-FORECAST registrations live in claim + store) | 5–8 |
| forl-opt | E | Slate | **`fsci-opt` and `fmine-lp` backends; `clarabel` feature blocked by OPEN-OWN-17**; exact checker; dual simplex (M3) | plan, runtime | fsci-opt; fs-ivl; fmine-lp (rev); clarabel (FE-17) | M1 | 8–14 |
| forl-truth | E | Shadow Refinery | `SealedTruth<TruthParams>` and the generator | flowsheet, tankage, claim, runtime, **gym-contract** (`TruthParams.identifiability: Vec<IdentCert>`, §24.2; P3R R2-03) | — | M1 | 6–10 |
| forl-observe | E | Shadow Refinery | instruments, lab delay, generation of actor-visible `ChannelValue`s, lookahead guard | truth, claim, clock, gym-contract, lab | — | M1 | 6–10 |
| forl-events | E | Shadow Refinery | physical failures, trips, weather, turnarounds; `hse` module for HSE records (§22) | flowsheet, runtime | — | M1 | 5–8 |
| forl-plannermodel | E | Shadow Refinery | `PlannerModel` fitted from the Actor projection and actor-safe `PlannerDocument` (§24.5). The dependency closure excludes `forl-truth` (ADR-010, INV-OWN-03) | plan, gym-contract, opt | — | M1 | 5–8 |
| forl-archetype | E | Shadow Refinery | `CompiledArchetype` from public records | flowsheet, assay, opt, claim, **qty** (`RecourseOption`, M2′; P3R R2-35), unitops, thermo-bridge, balance, emissions (RC-57, erratum E-M1-02); rulebook (BD-118.1, erratum E-M1-19) | — | M1 | 14–18 |
| forl-market | E | Contango | price processes, factor model, regimes, jumps; the executable-cycle check (28.12) over the battery's declared storage and transport capacities at M2 (EDR CD-11; G-MKT-05) | types, qty, claim, runtime, **plan** (quote `RightEdge`s; EDR A04) | — | M1 | 12–18 |
| forl-calib-market | E | Contango | factor calibration; predictive ADF | market, calib | fsci-opt | M1 | 6–10 |
| forl-world | E | Shadow Refinery | `PlantWorld`, `WorldDraw` | truth, observe, events, plannermodel, clock, tankage, market, contract, rulebook, gym-contract, **emissions**, lab, **flowsheet** (`PlantWorld.graph: FlowsheetRef`, §24.2; P3R R2-01); treasury (M3 `books`), **workforce (M4 `workforce`)**, **integrity (M4 `workforce`; condition–hazard and studio composition)** | — | M1 | 8–14 |
| forl-whatif | E | Shadow Refinery | `WhatIfWorld` over Actor channels; actor-safe planner document (FE-02); the `sandbox_new`, `sandbox_step` and `sandbox_diff` engines (Gym-only private forks built through `from_actor`; `--world <seeded>` anchors on the seat's Actor projection) | gym-contract, flowsheet, plannermodel, market | — | M2 | 4–8 |
| forl-scenario | E | Shakedown | families NF, ST, MS, HC, FOIL; IS weights with **`SamplingLawReceipt` (home §38.6; §25.6 cites it) and `ArmWeightRelation`** (EDR GA-10, GA-11); seed tree | gym-contract, runtime | — | M1 | 6–10 |
| forl-gym | E | Shakedown | season runner, seats, wakes, CRN pairing | gym-contract, scenario, warrant, lab, runtime | — | M1 | 10–14 |
| forl-marks | E | Shakedown | `ClosingMarks`, mark-free cross-check | gym-contract, market, claim | — | M1 | 4–8 |
| forl-baselines | E | Shakedown | BL-* casts and FOIL-1..7 (ADR-025); native uncertainty-proportional information-purchase rule at M2 | gym-contract, plan, opt, plannermodel | — | M1; M2 (VOI, FD-17 dev parity in `forl-vv`) | 4–8 |
| forl-policy | E | Warrant | `PolicyArtifact`; exports | warrant, gym-contract; calib (M2 `assurance`, A10: the measured residual) | — | M2 | 4–8 |
| forl-treasury | E | Treasury | LIFO, RIN subledger, hedges, financing; LCM with supplied bounds (EDR CD-07); intraday liquidity (FX-EDR-15) | ledger, contract, rulebook, market, **plan** (funding `RightEdge`s, `OptionValueCard` cash requirement; EDR A04), **gym-contract** (`PositionMandate`, `PositionMandateRef`, `HedgeMandate`; §31.5) | — | M3 | 8–12 |
| forl-capital | E | Revamp | capital projects, turnaround economics | treasury, market, integrity, **qty** (`RecourseOption`; P3R R2-35), **plan, flowsheet** (tank-capital consumer, A12 frontier sweep; EDR A04, A12), **opt** (the (32.1)–(32.3) programme solve) and **runtime** (coalition run budgets and spawns; lead decision X1-L2) | — | M4 (dev-lane scored, `gate_eligible=false`); M5 (confirmation-battery scored) | 6–10 |
| **forl-workforce** | **E** | **Shadow Refinery** | **crews, shift patterns, fatigue rules after API RP 755 [U clause], contractors and turnaround surge, competence records, approver capacity** | **types, qty, claim, clock, registry, runtime, gym-contract** | — | **M4** | **5–8** |
| **forl-compile** | **E** | **Sightglass** | **decision compiler (A01; ADR-029): one problem digest generates the optimizer formulation, the schedule-feasibility check, the cash check, the authority check and the inspectable card; a change to one title point, measurement method or arrival time propagates to every affected output, and an optimizer result that fails scheduling, cash or authority never becomes executable** | **plan, opt, contract, tankage, ledger, warrant, claim, gym-contract, lab, calib, registry, runtime; treasury (M3)** | — | **M3** | **6–10** |
| **forl-voi** | **E** | **Retain** | **value of information (ADR-029): active experiment design with valid post-selection inference and true costs (A02, M3); decision-sensitive fidelity and continuation allocation at equal resources (A07, M4 feature `fidelity`). A proposed real trial keeps its normal authorization path** | **claim, calib, scenario, gym-contract, plan, opt, lab, runtime** | fs-voi stays dev parity in `forl-vv` (FD-17) | **M3; M4 `fidelity`** | **4–8** |
| **forl-synth** | **E** | **Revamp** | **process and capital synthesis (A05; ADR-029): constrained superstructure search returning candidates with a material/energy model, an executable implementation and outage schedule, domain-qualified evidence, an `OwnerValue` calculation with uncertainty, and the cheapest experiment that resolves the largest decision risk** | **flowsheet, unitops, plan, opt, integrity, capital, voi, lab, claim, runtime** | — | **M5** | **6–10** |
| forl-ingest | V | Fenceline | fetchers and parsers; strict-string IDs | src, store, claim, runtime | — | M0 | 16–22 |
| forl-crosswalk | V | Fenceline | `PhysicalSite`, `ExternalIdLink` | ingest, src | fnx | M0 | 8–12 |
| forl-public | V | Fenceline | site table and `ForecastQuestion` (M0; §52.4); archetype inputs and recon overlays (M1) | crosswalk, ingest, src; archetype, recon (M1); geo-sa (M2) | — | M0 | 12–18 |
| forl-geo-sa | V | Fenceline | flaring, storage and plume products | ingest | — | M2 | 3–5 |
| forl-matdb | V | Flange | catalogue manifest; `refining-v1` packs | types, store; **assay (feature, M1)** | fs-matdb; FS `xtask matdb-pack` | M0 manifest; M3 packs | 4–8 |
| forl-fa-bridge | V | Treasury | outbox, lease, verb matrix, `SlotPhase`, sampler | ledger, store, wire, runtime | FA (oop) | M1 prequal; M3 | 6–10 |
| forl-warrantd | V bin | Warrant | dispatch checker daemon (Z-WARRANT) | warrant, store, runtime, wire, dispatch-null; **dispatch-{etrm-file, nomination-file, lims-req, cmms-req} as M5 features** | signature verifier | M2 (dormant) | ≤ 6 |
| forl-dispatch-{null, etrm-file, nomination-file, lims-req, cmms-req} | V | Warrant | effect adapters | warrant, wire | — | M2 null / M5 files | 1–3 each |
| forl-arena | V | Shakedown | battery server, sealed key, confirmation seeds, leaderboards; **`ControlVariateSpec`/`ControlMean` and `AttributionColumns`** (FE-34; EDR GA-16): E crates compute E-local records against the declaration-only `AttributionDecl` in `forl-gym-contract`, and `forl-arena` assembles and byte-checks them (`ControlVariateSpec` and `ControlMean` follow the same split; `StudyDecl` holds only the K-level `SamplingLawReceiptRef` and `ControlMeanRef`, which `forl-arena` resolves and validates); the `forecast_ledger` scoring module for BD-132 (M1), composing the registrations admitted by `forl-ingest`'s `forecast_ledger` (§10.2; never re-decoded here), BD-312 vintages and `forl-calib` scoring | gym, world, marks, baselines, calib, store, runtime, wire; ingest (M1 `forecast_ledger`); archetype, flowsheet, unitops, balance, tankage, emissions, rulebook, ledger, gym-contract, observe, truth, clock, plan, opt, types (RC-64, erratum E-M1-03); claim, qty (BD-125, erratum E-M1-18) | — | M1 dev lane plus the sealed G-Q001 confirmation slice (BD-183); M2 confirmation lane (`confirmation`) | 8–12 |
| forl-surface | U | Sightglass | verb and question registry, envelopes, flags; `SurfaceBackend` (`WireBackend` and `ActorPortBackend` over `gym-contract::ActorPort`, preserving L-1 and INV-OWN-03) | warrant, gym-contract, claim, registry, wire; compile (M3 feature `compile`, A01: `card_draft --compile`) | — | M1 | 6–10 |
| forl-render | U | Sightglass | reports and receipts as files | surface | — | M1 | 3–6 |
| forl-cli | U | Sightglass | robot-mode CLI, §60.9 exit codes, `warrant release` in-process A2 verifier (INV-WAR-14, public keys only, zero edge to `forl-signer`) | registry, store, types, wire, warrant, ingest, public (M0 verbs `ingest_run`, `assure_public`, `state_query --domain atlas`, `forecast_register`); surface (M1); archetype (M1 `refinery`; RC-58, erratum E-M1-02); arena (M1 `month`; RC-64, erratum E-M1-03) | — | M0 | 4–8 |
| forl-tui | U | Sightglass | operator console | surface | ftui | M3 | 6–10 |
| forl-mcp | U island | Sightglass | MCP server (separate workspace) | wire | fastmcp (AS 0.6.2) | **M1 minimal projection** | 4–8 |
| forl-gymnasium | U annex | Shakedown | Gymnasium-style binding | wire | — | M3+ (OPEN-GYM-03) | 2–4 |
| forl-fsim-worker | V island | Flange | store parity (test, M0–M1); F-TOOL slices; L3 after RECONV | wire | FrankenSim (worker) | M0 test; M6 | 3–6 |
| forl-search-worker | V island | Flange | corpus search for `ask`, `explain`, Gazette texts | wire | frankensearch (worker) | M3 | 2–4 |
| forl-verify | T shipped | Crosscheck | offline verifier (§63.5) | types (`verify-core`, no fs-qty) | **fs-blake3; FORL codec; signature crate** | M1 | ≤ 12 |
| forl-conformance | T | Crosscheck | Warrant property tests; fmine-lp and BLAKE3 differential trials | warrant, opt | fmine-lp (rev, dev) | M1 | 3–6 |
| forl-vv | T | Crosscheck | gauntlet G-VV-RG0..RGO; `VvClaimRow` | **per-phase dev feature sets `vv-m0` … `vv-m6`** | FD-17 (dev) | M0 | cap |
| xtask | T | Crosscheck | lints, `archive` (WK0), matdb-pack driver, `loc` | dev | FS `xtask matdb-pack` | WK0 | cap |

**Totals (derived).** R1's rows sum to 408–680 kLOC, with `≤` budgets counted as zero at the low end. ADR-023 adds
11–18 kLOC and ADR-029's four crates add 22–38, giving **441–736 kLOC** of product crates by M6 (the 71 rows above,
summed with `dispatch-{…}` × 5; R1's "~420–680" is its pre-ADR-023 rounding; the pre-ADR-029 total was 419–698).

### 60.4 Creation schedule and dependency closure per phase

A crate may depend only on crates created in its own phase or earlier. A later dependency is a feature named after
what it enables. `xtask lint deps` checks this against `registries/crates.toml`.

| Phase | Crates created (count) | Features enabled on earlier crates | Late edges made features |
|---|---|---|---|
| WK0 | types, registry, runtime, store, src, xtask (6) | — | — |
| M0 | qty, wire, claim, basis, stream, balance, clock, ingest, crosswalk, public (site table, `ForecastQuestion`), matdb (manifest, **no assay**), cli, vv, fsim-worker (parity), **warrant (`invariants`), signer (`custody-proof`)** (16) | vv: `vv-m0` | matdb → assay (M1 `assay`) |
| M1 | assay, thermo-bridge, unitops, flowsheet, **emissions (`co2-so2`)**, tankage, recon, plan, opt, contract, rulebook, ledger, gym-contract, calib, truth, observe, events, plannermodel, archetype, market, calib-market, world, scenario, gym, marks, baselines, arena (dev lane plus the sealed G-Q001 slice, R2-cc_3-02), surface, render, verify, conformance, fa-bridge (prequal), **mcp (`minimal`)**, **lab (PH-07 observables slice; ADR-029)** (34) | warrant: `full`; matdb: `assay`; public: `archetype`, `recon`; cli: `surface`, `refinery`, `month`; vv: `vv-m1` | opt → clarabel (blocked by OPEN-OWN-17); surface → compile (M3 `compile`, A01) |
| M2 (both branches) | whatif, policy, warrantd (dormant), dispatch-null, geo-sa (5) | claim: `data-fitness` (A09 certificate); calib: `data-fitness` (A09; reads the `forl-src` catalogue and `UseGrant`s); policy: `assurance` (A10; built on the shared M2 branch with `warrantd` dormant, so the track never waits on a pilot signature (FE-04); G-XT-10's gym-lane arm is registered in M2 (BD-367), and its conditional real-lane deployment arm binds a real target package only on the M2-PILOT branch (EDR F-14)); arena: `confirmation` (the full lane); public: `geo-sa`; signer: `ceremony`; mcp: `full`; M2-PILOT: recon `rcn0-parity`; emissions: further species (§19); unitops: test-only `oracle-only` when FD-06/07 are admitted | warrantd → four M5 adapters |
| M3 | treasury, tui, search-worker, gymnasium (OPEN-GYM-03), **compile, voi (ADR-029)** (6) | lab: full protocol set; surface: `compile` (A01, `card_draft --compile`); plan: `rights-graph` (A04); vv and baselines: `challenge` (A06); world: `books`; opt: `dual-simplex` (only on a measured miss, §61.3); matdb: `packs`; fa-bridge: `production`; market: continuous MX2 | — |
| M4 | integrity, capital, **workforce** (3) | plan: `scheduling`; world: `workforce`; voi: `fidelity` (A07); gym and arena: `coordination` (A08); calib: `transfer-atlas` (A09); lab and contract: `qualification` (A11) | — |
| M5 | dispatch-{etrm-file, nomination-file, lims-req, cmms-req}, **synth (ADR-029)** (5) | **warrantd: `etrm-file`, `nomination-file`, `lims-req`, `cmms-req`**; world: `multi-site`, `regional-market`; **market: `regional-market`** (the M5 kernel slice: K companies, MX3L competitors, opponent pools; §28.3, §71.3); capital: `scored`; treasury, capital and flowsheet: `frontier` (A12) | — |
| M6 | — (0) | fsim-worker: `l3-physics`; unitops: L2/L3 rungs | — |

The total is 75 crates (71 before ADR-029). G-WAR-01 at M0 covers INV-WAR-1, -5 and -7 over the M0 workspace. Its INV-WAR-3 arm (no gym
type converts into `AuthorityProof`) re-runs at M1, when `forl-gym-contract` exists (FE-03).

### 60.5 Workspace lints (`xtask`; G-WS-01 from commit 1)

| Lint | Rule |
|---|---|
| L-1 direction | Down-only edges; same-layer edges declared and acyclic; feature-gated late edges match §60.4; every normal and build FORL edge is in its crate's §60.3 "FORL deps" cell (`edge_not_in_crate_table`); dev edges are listed separately and fail when an invariant forbids them (`dev_edge_forbidden`, e.g. INV-OWN-03) or when they close a cycle (`dev_edge_cycle`) (P3-L2) |
| L-2 formats | Durable formats live in S0. S0 performs no IO (FE-02) |
| L-3 capabilities | K has no asupersync in its closure. E reaches spawn and IO only through `forl-runtime` APIs. `check-caps` stays as defence in depth after AS 0.6.0 fixed `ChildRegion<Caps>` (RR4 §2.3) |
| L-4 confinement | INV-OWN-01: thermochem → thermo-bridge; fs-qty → qty; fsqlite → store; asupersync → runtime; FA → fa-bridge (subprocess only); packs → matdb. fastmcp only in the MCP island; ftui only in tui; frankensearch only in the search worker |
| L-5 bans | tokio, hyper, reqwest, axum; rusqlite, sqlx, **and asupersync's `sqlite` feature** (`sqlite = ["dep:rusqlite", "dep:sqlparser"]`, AS@v0.7.0 `Cargo.toml:336`); arrow, parquet, polars; petgraph; `chrono` and `time` as direct deps or in public APIs (transitive paths allow-listed per foundation); ort, fastembed; HiGHS or other C solvers; Clarabel `sdp*` features (BLAS); OT write clients (INV-WAR-5) |
| L-6 claims | No public K/E signature takes or returns a bare f64 for money or inventory (INV-QTY-05) |
| L-7 lifts | Provenance headers match `registries/lifts.toml` (fmine-recon@a99a6eccb5) |
| L-8 determinism | `check-libm`: no platform transcendentals in modules tagged C0 or C1; `HashMap` iteration never feeds an output |
| L-9 scope | `check-scope` maps module families to each crate's `CONTRACT.md` charter (mining §28.4 anti-smuggling) |
| L-10 one id | One package id each for `asupersync`, `fnx-classes` and each `fs-*` crate per closure |
| L-11 unsafe and admission identity | Every `forl-*` crate declares `#![forbid(unsafe_code)]`. `check-deps` inventories each admitted dependency's `unsafe`, FFI and native-library surface per FD row, and keys admission on §59.6's tuple (commit or checksum, source identity, features, target, toolchain, profile); a changed tuple at an unchanged version refuses 901 (EDR C11). **DESIGN** |

**ADR-010 graph assertion (INV-OWN-03, BD-147).** From M1, `xtask lint deps` resolves `cargo metadata` for
each admitted feature and target combination and traverses the normal and build edges from `forl-plannermodel`.
An edge path to `forl-truth` fails CI and prints the path. The honest manifest passes. A planted
`forl-plannermodel → forl-observe → forl-truth` edge fails. Keep the separate compile-fail seal check and
G-SR-TWIN Actor-history test. `ActorPort` uses K/S0 contract types throughout.

### 60.6 Version islands (ADR-013; U04 per FE-24)

| Island | asupersync | Toolchain | Contains | Talks to the core by | Closes when |
|---|---|---|---|---|---|
| main workspace | `=0.7.0` registry | 08-31 | every `forl-*` not below | — | — |
| `surfaces/mcp` | `=0.6.2` (fastmcp) | fastmcp's 08-25 | `forl-mcp` | `forl-wire` frames; Warrant tokens re-verified by the core (INT-cc3-7) | UA-FCHEM-19 |
| `workers/fsim-worker` | FS's root patch points at `../asupersync` (`frankensim/Cargo.toml` ~:201) | FS's 07-06 | parity oracle, F-TOOL, L3 | `forl-wire` | never by design. The worker's receipt records the sibling AS commit at build time |
| `workers/search-worker` | 0.6.2 (frankensearch 0.8.0) | its own | `forl-search-worker` | `forl-wire` | frankensearch on 0.7 |
| `annex/gymnasium` | none required | main | `forl-gymnasium` | `forl-wire` | OPEN-GYM-03 |
| FA subprocess | `=0.5.0` (git 78b64636) | FA's | `fad`, `fa`, `fa-verify` (and frankengraphdb inside FA) | JSON CLI, `.fab` bundles | never: oop is the design (C015, VER) |

### 60.7 Repository layout

```text
franken_oil_refining/
├── Cargo.toml              main workspace; one asupersync; [patch] only to an audited git rev (B3 §2.1)
├── rust-toolchain.toml     nightly-2026-08-31 (after G-SUB-RESOLVE; F-TOOL otherwise)
├── franken-stack.lock      exact sibling and island revisions (FA pattern; BD-039 writes candidate, BD-281 commits selected closure)
├── crates/forl-*/          each with CONTRACT.md (charter, API, invariants, budget)
├── surfaces/mcp/           island workspace
├── workers/{fsim-worker,search-worker}/   island workspaces
├── annex/gymnasium/        island workspace
├── registries/             owner_rulings (BD-001), human_budget (BD-018), crates (BD-023), milestones (BD-024),
│                           loc_budget (BD-027), refusals (BD-031), aliases (§60.9), lifts (§60.5), calendars (BD-060),
│                           priority (BD-060), units (BD-043), decision_classes (BD-079), human_acts (BD-079),
│                           tenants (BD-331), verbs (BD-101/BD-196), fix_routes (BD-196/BD-339), questions (BD-196), oracles (BD-093),
│                           unit_cards (BD-111), sources (schema BD-035, WK0; rows BD-375, BD-048), archive_snapshots (BD-002),
│                           gates (BD-086), factors (BD-133.2; §28.10),
│                           test_methods (BD-354, ADR-029), fixtures (BD-353, App. F.14), gate_runs (BD-086, §66.1),
│                           coverage (BD-101/BD-196), forl-gate-tolerances (§64.5, BD-088)
├── forl-claims.json        the claims registry (§65)
├── data/matdb/refining-v1/ pack sources (emitted only after OPEN-OWN-02)
├── evidence/               session scripts and receipts with sha256, small text only
├── xtask/                  lints, archive, matdb-pack driver, loc
└── planning/               this plan and its inputs
```

Bulk bytes (archives, CAS segments, build targets) live under `$BIG_SCRATCH` and `$BUILD_SSD`. The repository keeps
only locators (URL, UTC, BLAKE3). `CARGO_TARGET_DIR` is derived from `$BUILD_SSD` and never hardcoded.

### 60.8 LOC budgets and the overrun protocol (mining §28.4 adopted)

1. `registries/loc_budget.toml` has one row per crate: `{planned, ceiling = 1.15 × planned, charter}`, where `planned`
   is declared inside the crate's §60.3 range with a written justification until measured; a missing or
   out-of-range value fails `xtask loc`. `xtask loc` runs on every commit. Generated fixtures count against a separate fixture-bytes budget.
2. At 80% of planned, `forl doctor` warns.
3. At 100%, the next merge to the crate needs a `BUDGET-AMEND-nnn` record: new scope, the gate it serves, the new
   number, and owner approval.
4. At the ceiling, merges are blocked except deletions, test fixes and refactors with net LOC ≤ 0. A documented
   `BUDGET-AMEND-nnn` with a new number (step 3) is the other path through, so a critical defect can be fixed without
   weakening its tests; BD-027's lint implements both paths (EDR C13). LOC rows are review triggers, not a complexity
   measure: an amendment cites the gate the extra code serves.
5. If the program total passes its ceiling, new crates and frontier work freeze.
6. vv + xtask ≤ 15% of workspace LOC (G-VV-RGR-09). Mining reached 23%, and 14 of its 15 budgets drifted (B7).
7. KILL-VV-CEREMONY fires at < 50% green at M1 exit, or on two `CapHit` receipts (scheduled `xtask loc` measurements
   above the 15% cap) in one milestone, at the cadence declared in `registries/loc_budget.toml` (§67.2; FE-11).
8. Verification compute is 32 core-hours nightly, with RG0 and RGR on every PR (OPEN-OWN-16 default).
9. **WIP is measured by allocation, not closes (EDR C13; FE-41).** `xtask lint wip` (BD-037) reads active
   agent-hours and compute charged to beads, by derived phase, over a rolling 7-day window, together with manually
   declared research allocations (with a visible rationale) and aged blockers. Splitting a bead, reclassifying an
   archive task or deferring a close cannot change the share; a seven-day concentrated effort on one blocker is
   visible before it closes. Close counts remain a diagnostic column. The rule itself is §70.2 rule 2.

### 60.9 The refusal registry and exit codes (R1 §3.5, amended by FE-04 and FE-06)

**Exit codes** (mining §30.1):

| Exit | Meaning |
|---|---|
| 0 | OK |
| 1 | never emitted |
| 2 | usage |
| 3 | domain-law refusal |
| 4 | environment or degraded |
| 5 | foundation IO (missing or unreadable input, named) |
| 6 | conflict, stale anchor or frozen record |
| 7 | safety or authorization |
| 8 | verification or digest |
| 9 | indeterminate |

FA's own exits (0, 2–8, never 1) are relayed inside 501. They are never passed through as FORL exits.

```rust
pub struct RefusalRow {                      // registries/refusals.toml → generated catalogue (mining BD-328 pattern)
    code: RefusalCode,                       // "FORL-REF-nnn"
    key: SnakeKey, family: Family,           // 1xx … 9xx
    class: RefusalClass,                     // Law | Evidence | Authority | Safety | Integrity | Inputs | Rights
                                             //  | Verification | StudyLaw | Commercial | Substrate
    exit: ExitCode,                          // family default unless listed as an exception
    owner: CrateName,                        // the registry owner: the first crate in the Owner cell
    raised_by: OwnerSet,                     // the Owner cell: non-empty, ordered, owner first; every crate that
                                             //   constructs the code (a registered raise site), with its first phase
    status: RowStatus,                       // Active | Proposed | Alias { of: RefusalCode } | Reserved | Retired
    fix: FixKind,                            // typed remedy; never Clamp
    subcases: Vec<Subcase>,                  // typed detail, e.g. lookahead source; Subcase { key: SubcaseKey,
                                             //   raised_by: Option<OwnerSet>, exit: Option<ExitCode>,
                                             //   fix: Option<FixKind> } overrides the row
    plan_text: String, what: String,
}
pub enum FixKind { OpenReconCase, FixBasisMap, NarrowDomain, RaiseWorkBudget, SupplyInput { field: FieldPath },
    Reanchor, RerunOnAdmittedCatalogue, UseAdmittedPin, ObtainGrant, HumanAct(HumanActId), NarrowClaim(ClaimClass),
    AddMeasurement, DeclareIntegralPeriod, DeclarePrecedence, ResolveEffectFirst, RegisterStudy, ObtainRights,
    ReplanAfter { winner: MoveId, at: SimTimeNs }, // re-read state after the winning move
    AttachAdmissibleClaimOrRemoveDecisiveness,
    ResolveOrAcknowledgeGap, RunSimulation, SourceBinaryInteraction { pair: SpeciesPair }, UseAttestedOsEntropy,
    None { why: String } }   // written `Fix::None { why }`; only where INV-SG-7 finds no installed surface for the remedy
```

Lint: every code used in a crate exists here (INV-OWN-07); alias and retired codes are never reissued; a `fix`
never says clamp; row and subcase exit codes match the family rule or a listed exception (exceptions in **bold**).
Every `FixKind` variant has a route in `registries/fix_routes.toml`. A route is a registered verb, a registered
`HumanAct`, a retry of the refusing verb with typed parameter changes, or a host or manifest remedy with
`Fix::None { why }`. Registered routes include `OpenReconCase` → `investigate_open`, `RegisterStudy` →
`study_declare`, `ObtainGrant` → authorized admin `grant sign`, `ReplanAfter` → `sitrep` or `state_query`,
`RunSimulation` → the installed simulate verb (`plan_solve` from M1, `whatif` or gym `sandbox_step` where
installed), and `AddMeasurement` → `effect_prepare --class DC-LAB` where that verb is installed. Parameter retries cover
`SupplyInput`, `NarrowDomain`, `RaiseWorkBudget`, `Reanchor`, `NarrowClaim`, `ResolveEffectFirst`,
`AttachAdmissibleClaimOrRemoveDecisiveness` and `ResolveOrAcknowledgeGap`. `UseAttestedOsEntropy`,
`UseAdmittedPin`, `RerunOnAdmittedCatalogue`, `DeclareIntegralPeriod`, `DeclarePrecedence`, `FixBasisMap`,
`SourceBinaryInteraction` and `ObtainRights` are host or manifest remedies. Preserve 705 → `confirm_commit`
and 713 → `entrant_register --training-cutoff`. INV-SG-7 fails on an unrouted variant, a dangling verb or act,
an untyped retry, or a workflow refusal mapped to `Fix::None` when an installed surface can perform the remedy.

| Code | Key | Class | Exit | Owner | Source / alias |
|---|---|---|---|---|---|
| 101–103 | mass_closure, element_closure, energy_residual | Law | 3 | forl-balance; also raised by the models that detect the failure (E-WK0-03): forl-flowsheet and forl-world (101–103), forl-unitops and forl-thermo-bridge (102, 103), forl-stream and forl-tankage (102), forl-qty (101, 102; E-M0-01) | B1 |
| 104 | nonconservative_basis_map | Law | 3 | forl-basis; also forl-unitops (E-WK0-03) | B1 |
| 105 | attribute_inconsistency | Law | 3 | forl-basis; also forl-stream, forl-unitops and forl-assay (E-WK0-03), forl-qty (E-M0-01) | B1 (DR-I-C2) |
| 106 | outside_validity_box. Subcase `credit_price_outside_domain` (§30.4) rejects a nonfinite or negative price before the retirement LP. Fix `SupplyInput` with a finite nonnegative price from an admissible card | Law | 3 | thermo-bridge, unitops; `forl-rulebook` for the retirement-LP subcase; also forl-flowsheet and forl-stream (E-WK0-03), forl-qty (E-M0-01) and forl-assay (E-M1-07) | B1; B3 `PROPERTY_OUTSIDE_VALIDITY`; §30.4 |
| 107, 108 | nonconvergence_within_budget, unit_infeasible | Law | 3 | unitops, flowsheet; 107 also thermo-bridge (E-WK0-03) and forl-recon (E-M1-22) | B1 |
| 109 | clock_finer_than_physics (§13.11: a decision `ClockDecl` whose period is shorter than the physics clock it binds; fix `Fix::None { why: "declare a finer physics clock" }`); subcases `non_integral_period` (a non-integral `ClockDecl`), `non_positive_period` (a `FixedNs` period <= 0 ns), `sim_time_overflow`, `as_of_axis_mismatch` and `as_of_cross_world` (EDR keys table below) | Law | 3 | forl-clock; forl-types for the five subcases (WK0) | B1 `FORL-CLK-401` |
| 110, 111 | mv_outside_envelope_or_iow, offsite_capacity_exceeded | Law | 3 | unitops, flowsheet; 111 also forl-tankage (E-WK0-03) | B1 `FORL-ACT-201/-202` |
| 112 | bare_grade_name | Law | 3 | forl-assay | B4:900 |
| **113** | **support_or_additivity_mismatch** | Law | 3 | forl-claim, forl-qty | §8.5 GRD-RET-SUPPORT |
| **114** | **property_reconciled_directly** (reconcile extensive quantities only) | Law | 3 | forl-recon | §27 |
| **115** | **plug_factor_prohibited** (no plugs; true-ups are measurements) | Law | 3 | forl-recon | §27; mining §20 |
| **116** | **segregation_violation** | Law | 3 | forl-tankage | §20 |
| **201** | **unmeasured_inventory_change** (a balance across a tank with no measured inventory change has no redundancy); subcase `zero_testable_redundancy` when rank(V) = 0 (§27.4), with no finite MDB and a typed measurement fix | Evidence | 3 | forl-recon | §27 |
| 202 | not_observable_in_public_lane | Evidence | 3 | forl-public; forl-claim (GRD-RET-LANE, M0) | `FREF-REF-202` |
| 203, 204 | property_uncertainty_unknown, decision_rank_unresolved | Evidence | 3 | thermo-bridge; forl-arena; 203 also forl-assay (E-M1-11) | B3 |
| **205** | **reconciliation_unidentifiable** (rank(H) < k or \|corr\| > 0.80; publishes the determined contrast and a measurement VOI) | Evidence | 3 | forl-recon | FE-06 (not 104); B5 `REF-104`; mining `FMINE-REF-104`; §27.5 |
| 206 | promotion_underpowered | Evidence | 3 | forl-warrant | B4; FE-15 |
| **207** | **uu_term_inadmissible** (a decision-facing claim without exactly one admissible `UuTerm`) | Evidence | 3 | forl-claim | §8.5 GRD-RET-UU |
| **208** | **evidence_class_caller_set** (also an unreviewed `Assertion` used as a decisive input) | Evidence | 3 | forl-claim | §8.1, GRD-RET-IMPORT |
| **209** | **custody_grade_without_licensed_table** (the result is still delivered as `NonCustody`) | Evidence | 3 | forl-tankage, forl-qty | §20; OPEN-OWN-04 |
| **210** | **gross_error_unresolved** (commit gate; publishes the suspect list) | Evidence | 3 | forl-recon | §27.4 |
| **211** | **optimality_bound_unproved**; subcases `dual_unproved`, `mip_gap_open`, `canonical_feasible_witness_missing` (§26.6). Raised only when a consumer demands the bound; otherwise a certificate state | Evidence | 3 | forl-opt; also forl-plan (E-WK0-03) | §26; B3 `OPT_DUAL_UNPROVED`, `MIP_GAP_OPEN` |
| **212** | **no_claim_in_domain** (no admissible claim exists for the subject at that support); subcase `assay_missing` (a CVC or card on a grade with no `AssayRevision` known at `as_of`; fix `SupplyInput{field: assay}` via `effect_prepare --class DC-LAB` or gym `Purchase(Assay)`; a declared `Transferred{aoa}` analogue is admissible only within its area of applicability (§11.2, §15.10)) | Evidence | 3 | forl-claim; `assay_missing` also forl-assay (E-WK0-03) | §11.2, §15.10 |
| **213** | **calibration_required** (decision-grade use of an `Uncalibrated` claim where the use matrix, §8.3, requires calibration) | Evidence | 3 | forl-claim | Part II §8.3, §11.2 |
| **214** | **uncited_number_in_agent_text** (a decisive quantity lacks an admissible claim at the card anchor); fix `AttachAdmissibleClaimOrRemoveDecisiveness` | Evidence | 3 | forl-claim | §12.6 |
| **215** | **pack_unacknowledged_gap** (Band-B certification review requested for a certified term resting on Unknown, Stale or conflicted evidence without acknowledgment); fix `ResolveOrAcknowledgeGap` | Evidence | 3 | forl-warrant | §44.7 |
| 301–313 | R1 §3.5 keys in order: 301 info_wall, 302 scope_lacks_class, 303 human_token_invalid, 304 no_grant, 305 per_action_envelope, 306 cumulative_envelope, 307 grant_suspended, 308 sod_violation (raised at grant signing, §45.2 step 6; not a `check()` step), 309 gym_authority_on_real_dispatcher (INC0), 310 principal_digest_mismatch, 311 approver_budget_exhausted, 312 grant_exceeds_doa (§44.3 step 312: deployment cap, ceiling and DoA), 313 unadjudicated_imported_text; 302 (class in scope) includes `class_misdeclared` when the declared class differs from the effect-derived class (e.g. DC-WO on a safety-critical deferral, §21.9, §44.3). The typed fix names the derived class and its valid draft action or required human act | Authority | 7 | warrant, warrantd; forl-claim raises 301 (GRD-RET-WALL) and 313 (GRD-RET-IMPORT) at M0 | B4 |
| 314 | sealed_truth_access | Authority | 7 | forl-truth | B1 `FORL-OBS-302` |
| 401–408 | R1 §3.5 keys in order: 401 isa_l0_l2_or_sis_write, 402 moc_required, 403 release_without_coa, 404 stale_mi_evidence, 405 feasibility_witness_missing, 406 irreversible_without_dry_run, 407 whatif_outside_validity, 408 regulated_attestation; 403 `release_without_coa` includes `stale_quality_generation` and `coverage_exhausted` (§20.6); fix routes to the applicable retest or off-spec remedy. 405 is Warrant's feasibility-witness refusal. Its simulation-skip guard subcases (§43.4; lead ruling R4-8) are `simulate_skipped_with_effect` (`Skipped(NoExecutionEffect)` on a card that has an execution-effect alternative) and `loss_matrix_unsimulated` (a `Ran` card lacks a backing simulate-stage record or matching `LossMatrix`, or a `Skipped` card carries a matrix). Both use `RunSimulation` and are raised by the pure `forl-warrant` card guard called at `card_draft` and rechecked at `effect_prepare`. G-HELM-7 stays mining's scenario-set guard (§66.7) | Safety | 7 | forl-warrant | B4 |
| **409** | **hours_rule_breach** (API RP 755 limits without an `HA-HOURS-EXCEPTION`) | Safety | 7 | forl-workforce | §23 |
| **410** | **competency_missing_or_expired** | Safety | 7 | forl-workforce | §23 |
| **411** | **stop_work_active** (an effect whose target contradicts an active stop-work or shutdown; INV-WAR-13; checked third in `check()`, §44.3) | Safety | 7 | forl-warrant | Part VI §44.3, §44.7; minted in round 1 (G3), row added in the sweep |
| 501 | fa_refusal_relayed | Integrity | 8 | forl-fa-bridge | mining 501→8 |
| 502 | stale_anchor | Integrity | **6** | forl-store | mining 502→6 |
| 503 | *unassigned* (mining: sibling_unavailable) | — | — | — | — |
| 504 | *reserved* (aligns numbering with mining) | — | — | — | — |
| 505 | digest_mismatch (bytes do not hash to the expected digest) | Integrity | 8 | store, matdb; also forl-recon (E-M1-22) | mining 505→8; bundle case → 607 |
| 506 | input_missing_or_unreadable | Inputs | **5** | store, ingest; also forl-clock (E-WK0-03) and forl-lab (E-M1-17) and forl-recon (E-M1-22) | mining 506→5 |
| 507 | *retired* (phase_lock_violation); never reissued | — | — | — | FE-04, DR-23 |
| 508, 509 | licence_taint, derived_redistribution_prohibited | Rights | **7** | forl-src; 509 also forl-assay (E-M1-07) | `FREF-REF-305/-306` |
| 510 | lookahead_violation; subcases `observation`, `assay`, `rule_edition`, `gym_read`, `registration` (cutoff equality, late or already released under INV-RET-06; also a study field, such as a KILL-RET-LEDGER segment table or a §64.5 threshold, committed at or after the admitted time of the first registration or data it governs, P1 G12-I11) | Evidence | **3** | forl-observe; forl-claim (`registration`, M0, through forl-ingest's `forecast_ledger`); forl-calib (`registration` for a late segment table, at readout, M2); forl-ingest (`vintage_not_observed`, M0); forl-world (`observation`, M1; E-WK0-03); forl-rulebook (`rule_edition`, M1; E-M1-06) | `FREF-REF-108`, `FORL-OBS-301`; aliases 708, 811 |
| 511 | identifier_not_strict_string | Inputs | **5** | forl-ingest | `FREF-REF-506` |
| 512 | matdb_licence_refused | Rights | **7** | forl-matdb | B3 |
| 513 | publication_guard_refused (any public artifact failing the §52.5 guard) | Rights | **7** | forl-src (the guard is `RightsOps::publishable_public`, §49.3); raised at publish through forl-public | Part VII; lead-accepted; owner settled in round 1 |
| 514 | source_terms_changed (a source's terms-page digest changed since it was classified; use refused until re-classified) | Rights | **7** | forl-src | Part VII §49.4, §49.9 (not 915: one code, one cause, FE-06) |
| 601–603 | green_without_live_evidence, tolerance_loosened, live_dependency_failed | Verification | 8 | forl-vv | B7 |
| 604 | *alias of 715*; never reissued | — | (3) | — | B7 |
| 605 | determinism_class_unqualified (incl. a host scope wider than the weakest dependency) | Verification | 8 | forl-arena, forl-vv | B3; FE-08 |
| 606 | exploit_found (INC0) | Verification | 8 | forl-vv | B7 |
| 607 | bundle_mismatch, the **sole** offline-bundle code (incl. a trusted-scope gap) | Verification | 8 | forl-verify | B7; FE-06, FE-11 |
| 701–707, 709–714 | season_ended (**2**), move_precheck_failed (**2**; subcase `same_tick_conflict` exits **6** with `fix = ReplanAfter { winner, at }`: a Class-9 move that loses a same-tick claim on a tank, unit or budget, payload names the winning `MoveId`, §25.4; `model_update_receipt_missing` retains exit **2** and points to an Actor-visible `recon_run` receipt; `move_batch_over_cap` retains exit **2**, refuses the whole batch, §34.7), read_outside_access_class (**7**), hard_requirement_breach (**7**), confirmation_without_precommit, alpha_budget_exhausted, card_missing_required_fixed_slot (707; §10.4), battery_mutated (**6**), wake_budget_exhausted (**4**), standing_order_without_trigger_or_expiry, leaderboard_frozen_mark_audit (**8**), hindcast_without_cutoff, model_conditional_promotion | StudyLaw | 3 unless shown | forl-gym, forl-arena; also forl-world for 702, 703, 704 and 710 (E-WK0-03); also forl-rulebook for 704 (E-M1-10) | `REF-GYM-001..014` |
| 708 | *alias of 510*; never reissued | — | (3) | — | `REF-GYM-008` |
| 715 | unpaired_or_underpowered_comparison | StudyLaw | 3 | forl-arena; also forl-scenario (E-M1-14) | B7 `FORL-REF-604` re-homed |
| 716 | mark_dimension_unqualified | StudyLaw | 3 | forl-arena; also forl-plan (E-WK0-03) | §37; lead-accepted |
| 717 | confirmation_block_reused | StudyLaw | **6** | forl-arena | §40; lead-accepted |
| 718 | mark_free_check_missing_or_disagrees | Verification | **8** | forl-arena | §40; lead-accepted |
| **719** | **confirmation_entropy_not_os**; fix `UseAttestedOsEntropy` (attest the effective source at mint time) | StudyLaw | 3 | forl-arena | §58.4, §63.9 |
| 801–804 | price_taker_inadmissible, replay_on_leaderboard (**7**), factor_unregistered, path_outside_kernel_box | Commercial | 3 | forl-market (family owner); 802 emitted by forl-arena (§40.4); Market classifies MX0 as replay (typed replay/source identity) and never raises 802; the exit-7 payload is checked in `forl-arena` or its vv-m1 composition | `REF-MKT-001..004` |
| 811 | *alias of 510* (subcase `rule_edition`); never reissued | — | (3) | — | `REF-REG-001` |
| 812 | rule_parameter_missing | Commercial | 3 | forl-rulebook; also raised by forl-emissions (INV-EMS-04) | `REF-REG-002` |
| **813** | **sanctions_screen_failed** | Commercial | **7** | forl-rulebook | §30.7 |
| 821, 822, 831, 832, 841, 851 | contract_incomplete, credit_limit_exceeded, fa_lifo_law_on_refining_account, waterfall_residual, covenant_breach_without_cure, decomposition_residual | Commercial | 3 | contract, treasury, capital | `REF-CON/ACC/FIN/CAP` |
| **852** | **pre_closing_control** (an acquirer-side effect directs target operations between signing and HSR closing; INV-CAP-02) | Commercial | **7** | forl-capital | Part IV §32.6; C105, C106 |
| 901–905 | stack_lock_mismatch (8), input_schema_unsupported (5), work_budget_exhausted (4), worker_generation_stale (6), effect_indeterminate (9) | Substrate | per row | runtime, wire, warrantd; 902 also forl-ingest (INV-DATA-02, Part VII §49.4); 902 also forl-stream, forl-tankage, forl-unitops and forl-world, 903 also forl-flowsheet (E-WK0-03) and forl-thermo-bridge (E-M1-09) and forl-recon (E-M1-22) | B3 |
| 911–914 | matdb_id_collision (8; fix `Fix::None { why: "supply identical bytes or a FORL-qualified id (R-ST-6)" }`), matdb_schema_unsupported (5), model_schema_unsupported (5), pack_prefix_unratified (7; fix `Fix::None { why: "prefix awaits OPEN-OWN-02" }`) | Substrate | per row | forl-matdb; forl-basis (911 and 914: K0 isomer-id guard, M0) | B3; INT-cc3-1 |
| 915 | forl_catalogue_changed (the request names a matdb manifest or a source catalogue other than the admitted one) | Substrate | **6** | forl-matdb, forl-src | Part VIII; Part VII §49.4; B3 `CORPUS_CHANGED`; FE-06 |
| 916, 917 | species_crosswalk_unresolved (5), pseudo_bound_as_species (5) | Substrate | 5 | forl-matdb, thermo-bridge; forl-basis (917 only: layout bind guard, M0) | §54 |
| 918 | fs_store_parity_divergence | Substrate | 8 | forl-fsim-worker | §56 |
| **919** | **job_budget_undeclared** | Substrate | **2** | forl-runtime; also forl-recon (E-M1-22) | spine §6 machine envelope |
| 921–926 | phase_outside_model (3), flash_ambiguous (3), flash_not_bracketed (3), reference_state_mismatch (5), assay_reduction_unqualified (3), thermo_region_uncertified_on_qualified_path (3); `FLASH_WORK_CAP` → 903 | Substrate | per row | thermo-bridge, assay; 923 also forl-unitops; 924 also forl-balance, forl-flowsheet, forl-unitops and forl-world (E-WK0-03) | §55; B3 §4 |
| **927** | **binary_interaction_unsourced**; fix `SourceBinaryInteraction { pair }` with a domain-valid source | Substrate | **5** | forl-thermo-bridge | §55.1 |
| **931–934** | **opt_not_converged (3), opt_too_large (3), opt_primal_invalid (8), plan_stale (6)** | Substrate | per row | band owner forl-opt; each subcase emitted by the crate its row names | B3 `OPT_*`, `PLAN_STALE` |
| **935** | **opt_backend_not_admitted** (an inequality-active reconciliation or QP is requested while no QP backend is admitted, or any solve is routed to a backend without an admission receipt, OPEN-OWN-17; the payload names the backend and the owner ruling it waits on) | Substrate | **4** | forl-opt | lead ruling, R1 (replaces 931 in OPEN-NUM-01; 931 is non-convergence only) |
| **941–944** | **dae_index_unsupported (3), dae_inconsistent_initial (3), algebraic_singular (3), event_order_ambiguous (3)** | Substrate | 3 | flowsheet (941–943, from the K-layer DAE lane); forl-clock (944, raised by forl-clock's canonical-order push when the E-layer driver pushes the lane's `EventKey`; the K lane never calls forl-clock); also forl-world for 944 (E-WK0-03) | B3 §5.2 |
| **951–957** | **fa_unit_unsupported (4), fa_time_basis_unsupported (4), fa_slot_drift (6), fa_report_mismatch (8), fa_projection_pending (4), fa_outsider_proof_unverified (8), fa_evidence_not_admitted (3)** | Substrate | per row | forl-fa-bridge | B3 §6; B7 |

**How three similar failures stay distinct (FE-06).**
- 915: the wrong catalogue was named.
- 505: the right catalogue was named, but the bytes do not hash to it.
- 506: the input is missing.
- 502: a record's anchor moved after it was read.

Each has its own owner, `fix` and exit.

**Refusal-code collision and remapping index (settled).** Families follow the kind: 1xx is a law of conservation,
reconciliation or plant operation; 2xx is a claim that lacks the evidence it asserts.

| Source section | Draft code | Key | Canonical | Exit | Rationale |
|---|---|---|---|---|---|
| §12 | 113 | support_or_additivity_mismatch | **113** | 3 | first claimant; a law |
| §8 | 207 | (UU-term guard) | **207** `uu_term_inadmissible` | 3 | kept; key named here |
| §8 | 208 | evidence_class_caller_set | **208** | 3 | kept |
| §20 | 113 | segregation_violation | **116** | 3 | 113 taken |
| §20 | 114 (exit 7) | custody_grade_without_licensed_table | **209** | **3** | no licence is breached; the claim class is unsupported (a licensed-bytes leak is 508) |
| §23 | 409, 410 | hours_rule_breach, competency_missing_or_expired | **409, 410** | 7 | kept |
| §27.4 | 113 | gross_error_unresolved | **210** | 3 | evidence, not law; 113 taken |
| §27 | 114, 115 | property_reconciled_directly, plug_factor_prohibited | **114, 115** | 3 | kept |
| §26 | 116 | optimality_bound_unproved | **211** | 3 | evidence; absorbs B3 `OPT_DUAL_UNPROVED` and `MIP_GAP_OPEN` |
| §27 | 201, 205 | unmeasured_inventory_change, reconciliation_unidentifiable | **201, 205** | 3 | kept; 205 settles FE-06's identifiability code |
| §30.7 | 813 | sanctions_screen_failed | **813** | 7 | kept |
| §30 | 811 | edition after decision | alias of **510** | 3 | §60.9 settlement |
| §11.2 | 201, 205 | no_claim_in_domain, calibration_required | **212, 213** | 3 | 201 and 205 were already §27's and FE-06's; Part II adopts 212/213 |
| Part VI §44.3 | 411 | stop_work_active | **411** | 7 | free; INV-WAR-13 testable (round 1, G3) |
| §61.6 OPEN-NUM-01 | 931 | (inequality-active case, no QP admitted) | **935** `opt_backend_not_admitted` | **4** | the cause is an environment gap, not non-convergence (lead ruling, R1) |
| §25.4, §34.3 | 702 | (same-tick conflict) | **702** subcase `same_tick_conflict` | 6 | a typed subcase naming the winning move; no new code (sweep R1) |
| Part V §34.7 (R2) | 702 | (move batch over cap) | **702** subcase `move_batch_over_cap` | 2 | refuse the whole batch; re-plan before resubmission |
| Part VI §43.4 (R4) | — | (simulation-skip guard; R4-cc_J-07) | **405** subcases `simulate_skipped_with_effect`, `loss_matrix_unsimulated` | 7 | no new code or gate id; not G-HELM-7, which is mining's scenario-set guard (lead ruling R4-8) |
| §26.12 | 107, 405, 502, 903 | B3 `OPT_NOT_CONVERGED`, `OPT_PRIMAL_INVALID`, `PLAN_STALE`, `OPT_TOO_LARGE` | **931, 933, 934, 932** | per row | the OPT band; 107 stays unit nonconvergence, 405 Warrant's witness refusal, 502 a store anchor, 903 runtime work budget |
| §32.6 | 852 | pre_closing_control | **852** | **7** | kept; added in round 1 |
| §49.9 | 915 (terms change) | source_terms_changed | **514** | 7 | a terms change is a rights event, not a wrong catalogue |
| §10.4 | 707 | card_without_forecast | **707** `card_missing_required_fixed_slot` | 3 | key amended with the fixed-slot rule (FE-05, DR-X3-13) |
| Part VIII | 915–918, 921–926 | as proposed | **unchanged** | as proposed | kept (lead note) |
| Part IX draft | 113, 513, 915, 921–926, 931–934, 941–946 | identifiability, catalogue, job budget, OPT, DAE, flash | 205, 915, 919, 931–934, 941–944, Part VIII's 921–926 | — | yields to Part II, Part III, Part VIII |

**EDR refusal keys (EDR-7; FE-34..41; DESIGN).** Other Parts cite these by key ("§60.9 key `…`"); the numbers live
only here. Every key is a typed subcase of an existing code, because each falls inside an existing family and an
existing code's meaning: **no code is minted** in this round. A subcase keeps its row's owner unless one is named and
its row's exit unless one is shown in **bold**. Each subcase has a planted fixture in `registries/fixtures.toml`
(App. F.14) or in its home's gate.

| Key (subcase) | Code (row key) | Class | Exit | Raised by | Home | Fix |
|---|---|---|---|---|---|---|
| `use_grant_missing`, `use_action_not_granted` | 508 licence_taint | Rights | 7 | forl-src (`RightsOps`) | §49 (FE-37): every use needs an affirmative `UseGrant` for that `UseAction`; unknown terms permit quarantine capture only | `ObtainRights` |
| `vintage_not_observed` | 510 lookahead_violation | Evidence | 3 | forl-observe, forl-ingest | §49.6: a `ReconstructedLatest` value offered where only the `ObservedPayload` was knowable (FX-EDR-17) | `Reanchor` |
| `transfer_validation_missing`, `transfer_validation_expired`, `outside_validation_scope` | 212 no_claim_in_domain | Evidence | 3 | forl-claim | §7.5, §8.6 (FE-38): no admissible claim exists for that `SubjectWorld` and `ValidationScope` without a current `TransferValidation` | `NarrowClaim` or `RegisterStudy` |
| `attempt_budget_exhausted`, `reset_without_change_point`, `sampling_model_undeclared`, `calibration_not_positively_qualified` | 206 promotion_underpowered | Evidence | 3 | forl-warrant (forl-calib for the last) | §45.2, canonical §45.10 (FE-36): `AttemptLedger` (default K_max = 3, owner-adjustable), `ChangePointEvent`, `SamplingModel`; "no alarm" is monitoring, not qualification | `RegisterStudy` |
| `scoring_contract_missing`, `bias_link_inadmissible`, `predictive_representation_malformed` | 213 calibration_required | Evidence | 3 | forl-claim (admission check, M0); forl-public (question freeze, M0); forl-calib (M1) | §10 (FE-36): a predictive representation without its `ScoringContract`, or a bias correction outside its family's `BiasLink`; or a malformed representation (crossing quantiles, a pmf that does not sum to 1, a CDF outside [0, 1]; §10.5; EDR C03, lead ruling) | `SupplyInput { field: scoring_contract }` |
| `intervention_model_missing` | 205 reconciliation_unidentifiable | Evidence | 3 | forl-recon (`blame_gap`) | §42.5–§42.6 (FE-40; EDR GA-09): an attribution or Shapley player without a declared `InterventionModel` | `NarrowClaim` |
| `reservation_conflict` | 306 cumulative_envelope | Authority | **6** | forl-warrant (`AuthorizeAndReserve` on the CLI path, M0); forl-warrantd (M2) | §44.11 (FE-39): the loser of a concurrent reservation (FX-EDR-08) | `ReplanAfter { winner, at }` |
| `epoch_stale` | 304 no_grant | Authority | 7 | forl-warrant (CLI path, M0; package loader); forl-warrantd (M2) | §44.11: a commit against a grant, policy, deployment, registry, kill, stop-work or MOC epoch later than its `CheckReceipt` (the cumulative revision is not an epoch: a CAS failure on it re-evaluates, FX-EDR-08, and refuses 306 `reservation_conflict` only over the limit); at the package loader, a package epoch below the current one for its (site, executor), or at or below a `Superseded` or `Revoked` record's (§44.11, §45.11) | `Reanchor` (re-run `check()`) |
| `policy_not_deployed` | 312 grant_exceeds_doa (§44.3 step 312: deployment cap, ceiling and DoA) | Authority | 7 | forl-warrant, forl-policy | §45 (FE-39), §45.11: a ratified policy with no `Activated` `DeploymentRecord` valid for its site, equipment set, executor and configuration digest at the load instant (wrong target, expired or never activated; the loader checks the epoch first) | `HumanAct(activation)` |
| `diagnostic_visibility_denied` | 301 info_wall | Authority | 7 | forl-warrant | §44.3 (EDR GA-21): one fixed-length refusal before any protected check is rendered | `ObtainGrant` (inspection scope) |
| `probe_effect_to_live_sink` | 401 isa_l0_l2_or_sis_write | Safety | 7 | forl-warrant (M1, first live A2 queue); forl-warrantd (M2) | §44.11, §45 (FE-39): a `ProbeEffect`, with or without its metadata, routed anywhere but the inert sink (FX-EDR-19); INC0 | `Fix::None { why }`: never retried |
| `obligation_queue_overflow` | 411 stop_work_active | Safety | 7 | forl-warrant | §44.11, §42.8 (EDR GA-15): ordinary moves in the affected scope wait while the `ObligationQueue` exceeds its bound | `ResolveEffectFirst` |
| `avoidability_witness_missing` | 704 hard_requirement_breach | StudyLaw | **3** | forl-gym, forl-arena | §37.7 (FE-40): a violation presented as forced without an `Unavoidable` `AvoidabilityWitness` (FX-EDR-13) | `RunSimulation` |
| `control_mean_population_mismatch` | 715 unpaired_or_underpowered_comparison | StudyLaw | 3 | forl-arena | §38.3 (EDR GA-16): a control-variate mean from a different population, or centred on the same sample | `RegisterStudy` |
| `apportionment_domain_exceeded` | 102 element_closure | Law | 3 | forl-stream, forl-balance | §14.13 (FE-35): an apportionment input outside the declared integer domain (X·D overflows `i128`, negative or non-canonical weights, X > 0 with zero weights; FX-EDR-02) | `NarrowDomain` |
| `reaction_matrix_not_conserving` | 102 element_closure | Law | 3 | forl-balance | §13.3 (FE-35): a stoichiometric matrix with A·N ≠ 0 (FX-EDR-20) | `FixBasisMap` |
| `molecular_realizability_failed` | 105 attribute_inconsistency | Law | 3 | forl-stream | §14.13: defined-species columns with no nonnegative composition meeting the formula, element and sub-account constraints | `NarrowClaim` (keep an attributed lump) |
| `lump_bound_as_molecule` | 917 pseudo_bound_as_species | Substrate | 5 | forl-matdb, thermo-bridge; forl-basis (layout bind guard, M0) | §14.3, §54.2: an `AttributedLump` reaching a molecular or Gibbs adapter | `NarrowClaim` |
| `energy_reference_mismatch` | 924 reference_state_mismatch | Substrate | 5 | thermo-bridge; forl-stream and forl-unitops at `FlowEnthalpyPort` (E-WK0-03) | §55 (home), §19: an enthalpy on another `EnthalpyReference` without an admitted transform | `SupplyInput { field: transform }` |
| `method_observable_mismatch` | 113 support_or_additivity_mismatch | Law | 3 | forl-lab | §14.10, §20 (EDR PH-07): a protocol observable compared with a spec defined on another `TestMethodId` (forl-claim) or edition | `NarrowClaim` |
| `executable_arbitrage_in_world` | 606 exploit_found | Verification | 8 | forl-vv, forl-market | §28.5, (28.12) (FE-34; EDR CD-11): an executable riskless cycle over the battery's declared storage and transport capacities that the world fails to price (FX-EDR-11); checked in the M2 market kernel, generalized by A04's rights graph at M3; INC0 | `Fix::None { why }`: a world defect |
| `regime_law_not_embeddable` | 804 path_outside_kernel_box | Commercial | 3 | forl-market | §28.5: a declared regime law with no admissible continuous-time embedding | `SupplyInput { field: regime_law }` |
| `incidence_basis_conflict` | 803 factor_unregistered | Commercial | 3 | forl-market, forl-rulebook | §28, §30.4: a second RIN-incidence uplift on a price fitted gross | `FixBasisMap` |
| `intraday_liquidity_breach` | 841 covenant_breach_without_cure | Commercial | 3 | forl-treasury | §31.6, §31.12 (FE-34): a payment due before the receipt that funds it, with no intraday line (FX-EDR-15) | `SupplyInput { field: intraday_line }` |
| `sanctions_ownership_unresolved` | 813 sanctions_screen_failed | Commercial | 7 | forl-contract (`TransactionEligibility`); forl-rulebook (editions) | §29, §30.7: aggregate blocked ownership not resolved recursively under the OFAC 50% rule (FX-EDR-18) | `HumanAct(sanctions review)` |
| `contract_family_field_inapplicable`, `lcm_bounds_missing`, `customer_qualification_missing` | 821 contract_incomplete | Commercial | 3 | forl-contract; forl-treasury for `lcm_bounds_missing` | §29.2, §31.3, §29.10: a field outside its contract family; LCM without NRV and normal profit (FX-EDR-12); a sale into a market whose customer qualification is absent | `SupplyInput` |
| `execution_projection_missing` | 933 opt_primal_invalid | Substrate | 8 | forl-plan | §26.2–§26.3 (EDR PH-17, lead ruling): a plan with no executable projection to integer transfers, batches, tank levels and event times, or whose projection fails the feasibility recheck | `SupplyInput { field: execution_projection }` |
| `gate_run_scope_mismatch` | 601 green_without_live_evidence | Verification | 8 | forl-vv; forl-public (`release`, M0: a public release without a current covering G-DATA-GUARD-01 Pass, or with none) | §65.3, §66.1 (FE-41): a `GateRunRef` whose predicate digest, arm, scope, configuration, revision or window does not cover the claim | `RerunOnAdmittedCatalogue` (re-run the gate) |
| `extent_drives_species_negative` | 105 attribute_inconsistency | Law | 3 | forl-balance | §14.13: a `ReactionExtent` with n + Nξ < 0 for some species (P1 G03 Q7) | `NarrowDomain` |
| `non_integral_period` | 109 clock_finer_than_physics | Law | 3 | forl-types (WK0, before forl-clock exists) | §57.5 INV-TIME-02, §13.11: a `FixedNs` `ClockDecl` whose period is not integral (P1 G02-7) | `DeclareIntegralPeriod` |
| `non_positive_period` | 109 clock_finer_than_physics | Law | 3 | forl-types (WK0, before forl-clock exists) | §57.4, §25.4: a `FixedNs` `ClockDecl` whose period is <= 0 ns (X2 #32) | `DeclareIntegralPeriod` |
| `sim_time_overflow` | 109 clock_finer_than_physics | Law | 3 | forl-types (WK0) | §57.5 INV-TIME-01: checked `SimTimeNs` arithmetic past ±2⁶³ ns (G-TIME-01; P1 G02-7) | `NarrowDomain` |
| `as_of_axis_mismatch`, `as_of_cross_world` | 109 clock_finer_than_physics | Law | 3 | forl-types (WK0) | §57.4: an as-of filter on the other `TimeAxis`, or across two worlds' Sim axes, refused at run time; 510 is not used (P1 G02-8) | `SupplyInput { field: as_of }` |
| `grade_token_bare_name` | 112 bare_grade_name | Law | 3 | forl-types (WK0) | §15.3: a `GradeToken` constructed or decoded from a bare grade name or a malformed slug (not `grade:<slug>`); forl-claim, forl-basis, forl-tankage and forl-assay relay it, and forl-assay keeps its own 112 raise (P1 G02-42; P3R-R1 ruling 36) | `Fix::None { why: "name the grade as grade:<slug>" }` |
| `lane_set_empty` | 208 evidence_class_caller_set | Evidence | 3 | forl-claim | §7.5: a `LaneSet` or `EvidenceOriginSet` with no lane, refused at construction (P1 G03 I7) | `SupplyInput { field: lanes }` |
| `lifecycle_transition_unevidenced` | 212 no_claim_in_domain | Evidence | 3 | forl-claim | §12.5: a claim that assumes a `ProjectLifecycle` state without that transition's evidence (P1 G03 I7) | `SupplyInput { field: transition_evidence }` |
| `class_label_before_threshold_digest` | 212 no_claim_in_domain | Evidence | 3 | forl-archetype | §51.4: a primary class or derived tag emitted before the θ digest, or before the reviewed EIA-820 lube and asphalt label map has a digest (P1 G09-I10, G09-I13) | `SupplyInput { field: theta_digest }` |
| `holdout_not_independent` | 212 no_claim_in_domain | Evidence | 3 | forl-calib (`data-fitness`, at admission and on void); forl-claim (LN-2a, a claim citing a voided record) | §8.6 TV-2: a `TransferValidation` whose holdout contains a `ClaimRef` found in the model's training or tuning lineage by the anchored provenance walk; a record found later is voided (P2R R2-05) | `SupplyInput { field: independent_holdout }` |
| `hypothesis_coupling_outside_dev` | 213 calibration_required | Evidence | 3 | forl-workforce (M4) | §23.10, §23.12 OPEN-WF-01: a `DevHypothesis` error-hazard truth coupling on any scored, sealed, confirmation, pilot or published lane (P1 G13-I1) | `SupplyInput { field: truth_coupling }` |
| `competing_tenant_shared_digest` | 301 info_wall | Authority | 7 | forl-warrant (at grant issuance, M2-PILOT) | §47.5, §66.9 GRD-CONDUCT-01: a second competing tenant in one regional market of real competitors sharing a policy, grant-envelope or gym-trained model digest (P1 G11-I3) | `HumanAct(counsel review, OPEN-MKT-10)` |
| `board_not_public` | 301 info_wall | Authority | 7 | forl-arena (`board_show`, M1) | §41.5: `board_show` from a principal that is not a registered internal principal while the board is private (OPEN-OWN-12) and internal-only (OPEN-OWN-05); fixed length, it reveals neither the row count nor whether a board exists, and no empty board is returned in its place (P2R R2-36) | `HumanAct(owner ruling OPEN-OWN-05 / OPEN-OWN-12)` |
| `class_served_by_other_verifier` | 302 scope_lacks_class | Authority | 7 | forl-warrant (CLI path); forl-warrantd | §44.9: a release on a verifier that does not serve the action's class once another verifier serves it (one verifier per class); the payload names the serving verifier | `Fix::None { why }` (declared host remedy) |
| `no_delegation_act` | 302 scope_lacks_class | Authority | 7 | forl-workforce (statutory-role binding, M4) | §23.8: a designee attempts an act that "admit[s] no delegation at all (C085 VER; FE-14)"; a delegated scope can never hold that class. Software attempting the attestation itself stays 408 `regulated_attestation` (§44.7) (P3R-R3 rulings 13, 17) | `Fix::None { why: "the act admits no delegation; the appointed position holder performs it" }` |
| `presence_step_missing` | 303 human_token_invalid | Authority | 7 | forl-signer | §63.3, §66.3 G-WAR-02: a mint, sign or certificate request without the interactive presence step (P1 G03 I28) | `Fix::None { why: "perform the presence step on Z-SIGNER" }` |
| `freeze_without_ruling` (aliases `registry_lock_unratified`, `migration_lock_held`) | 304 no_grant | Authority | 7 | forl-store (the log, and BD-059's freeze-boundary guard) | §62.1 registry lock: a durable schema freeze (the `StreamState` freeze among them), a production conserved-column table, a production write or an admitted receipt carrying a C0 ledger before the rulings §62.1 lists (OPEN-OWN-18, OPEN-R1-04) are recorded; the payload names the pending ruling, and the fixture lane keeps running (P1 G02-Q6, G03 Q6, G06-I25) | `HumanAct(owner ruling)`, the ruling named in the payload; meanwhile `NarrowClaim` to the fixture lane |
| `key_class_not_durable` | 304 no_grant | Authority | 7 | forl-store (append hook, M0) | §63.9: a durable append of a record signed with a `KeyClass::NonDurableDev` key; INC0 (P1 G03 I28, Q10) | `Fix::None { why: "a dev-key record never becomes durable; durable keys await OPEN-OWN-19" }` |
| `custody_adr_missing` | 304 no_grant | Authority | 7 | forl-signer | §63.3, §69.2 OPEN-OWN-19: `create_production_key` (any production or durable key request), `run_production_ceremony` or `activate_signature_slot` before the custody ruling; the payload names the refused operation (P1 G10-I9, G03 I28) | `HumanAct(owner ruling OPEN-OWN-19)` |
| `authority_row_not_current` | 304 no_grant | Authority | 7 | forl-warrant (`check()`) | §44.7, §44.8 (DC-PRA: §44.6): an effect relying on an `HA-ATS-OPERATOR` (or other HA) row that is not current at the check instant; a DC-PRA submission, A0-barred, refuses plain 304 because no grant can name an A0 class (P2R R2-44) | `HumanAct(re-attest the HA row)` |
| `planned_card_rate_over_budget` | 311 approver_budget_exhausted | Authority | 7 | forl-cli (`forl doctor` planning subcase, M0) | §23.10, BD-101: a planned card rate above the applicable role budget; enforcement at enqueue stays INV-WAR-9 (M1) (P1 G05 Q4, G03 I22) | as row 311 |
| `planner_fitted_at_truth_theta` | 314 sealed_truth_access | Authority | 7 | forl-arena, the battery evaluator (INV-SP-12 receipt check; ADR-030) | §24.12: a planner receipt fitted at θ*; the battery is refused (P1 G07-I9) | `Fix::None { why: "the battery is refused; refit the planner from the Actor projection" }` |
| `gym_sis_move` | 401 isa_l0_l2_or_sis_write | Safety | 7 | forl-warrant (`check()`); the forl-gym precheck mirrors it and logs its refusals in `check()`'s gym-lane log (`raised_by = forl-gym precheck`; §41.11 G-SG-04) | §34.7, §44.3: a gym move of class DC-SIS; no agent path exists in either universe, and a bypass review is a DC-MOC A1 draft (P1 F1-I10) | `Fix::None { why }`: never retried |
| `schema_change_without_migration` | 502 stale_anchor | Integrity | 6 | forl-store | §62.1, BD-282: a schema change after the freeze without a migration record (P1 G06-I25) | `SupplyInput { field: migration_record }` |
| `render_anchor_mismatch` | 502 stale_anchor | Integrity | 6 | forl-render | §52, §62.1 (X2 #340): a single-anchor template whose contributing envelopes do not all carry the render's exact typed anchor | `NarrowDomain` or `SupplyInput { field: anchor }` |
| `mid_log_corruption` | 505 digest_mismatch | Integrity | 8 | forl-store | §62.3: a bad digest followed by valid records; the store refuses to open (P1 G02-34) | `Fix::None { why: "restore from a verified backup; never truncate" }` |
| `derived_id_mismatch` | 505 digest_mismatch | Integrity | 8 | forl-types (WK0) | §62.3: an asserted derived id that differs from the id recomputed from the canonical body (P3R-R1 ruling 9) | `Fix::None { why: "recompute the id from the canonical body; a carried id is never trusted" }` |
| `scratch_store_designated`, `store_designation_insufficient` | 506 input_missing_or_unreadable | Inputs | 5 | xtask (`archive` verifier, BD-038; WK0) | §49.7: a durable store located on scratch, or fewer than two independent, operator-owned stores on different media with one off-site (P1 G02-Q6) | `SupplyInput { field: store_locator }` |
| `check_licence_taint` | 508 licence_taint | Rights | 7 | xtask (`check-licence`, BD-092; M0) | §57.7, §63.2: a static build-time path from a Tier-C row, or a value derived from one, to a pack or public output, or a share-alike conflict that reaches a public output (P3R-R1 ruling 1) | as row 508 |
| `check_licence_no_fit` | 509 derived_redistribution_prohibited | Rights | 7 | xtask (`check-licence`, BD-092; M0) | §57.7, §64.5 G-VV-RGR-09: a static path from a `ReferenceOnlyNoDerivedFit` (`NoFit`) row to a `Fit` derivation (P3R-R1 ruling 1) | as row 509 |
| `prediction_receipt_late` | 510 lookahead_violation | Evidence | 3 | forl-lab | §20.13: a `PredictionReceipt` sealed at or after its result's availability (P1 G06-I6) | `Fix::None { why: "a late receipt never counts; seal the next prediction before its result" }` |
| `tree_conditioned_on_unavailable_info` | 510 lookahead_violation | Evidence | 3 | forl-plan | §26.3: a scenario tree whose node reads information unavailable at that node; the `NonanticipativityCertificate` is Red (P1 G07-I18) | `Reanchor` |
| `exercise_on_unrevealed_info` | 510 lookahead_violation | Evidence | 3 | forl-plan (`rights-graph`, M3) | §29.9 (track A04), §26.3: an option or right exercise, not drawn from a scenario tree, keyed on an `InfoKey` whose filtration instant is after the decision (P2R R2-10) | `Reanchor` |
| `threshold_changed_after_fit` | 510 lookahead_violation | Evidence | 3 | forl-archetype | §51.4: a θ change after any fit receipt cites the θ digest (P1 G09-I10) | `Reanchor` |
| `scored_output_as_input` | 510 lookahead_violation | Evidence | 3 | forl-archetype (HCW1 or HCW2 bundle digest) | §52.3: an HCW1 or HCW2 scored output offered as an input (P1 G09-I10) | `RegisterStudy` |
| `strict_string_parse` | 511 identifier_not_strict_string | Inputs | 5 | forl-types (WK0, before forl-ingest exists) | §60.3, §66.3 G-M0-INTEGRITY: an identifier that fails the strict-string parse of a `forl-types` ID newtype at construction or decode (P1 G02-7) | as row 511 |
| `check_licence_pack_refused` | 512 matdb_licence_refused | Rights | 7 | xtask (`check-licence`, BD-092; M0) | §57.7: a matdb pack manifest whose source rows are licence-refused, found before any build (P3R-R1 ruling 1) | as row 512 |
| `same_machine_rehash` | 601 green_without_live_evidence | Verification | 8 | xtask (`archive` verifier, BD-038; WK0) | §49.7: the second-machine re-hash run on the machine that wrote the copies (P1 G02-Q6) | `Fix::None { why: "re-run the re-hash on a second machine" }` |
| `close_reason_malformed` | 601 green_without_live_evidence | Verification | 8 | forl-vv | §64.5 G-VV-RGR-08: a close reason failing the typed rule (length, regex, evidence path, test, digest); the close is blocked (P1 G05 Q6) | `SupplyInput { field: close_reason }` |
| `auditor_not_independent` | 601 green_without_live_evidence | Verification | 8 | forl-vv | §64.5 G-VV-RGR-10: an audit whose principal is an author in the window, the producer of the mutant set or of consumed evidence, or a holder of write access, or is not `IndependentAuditor` (P1 G05 Q12) | `Fix::None { why: "re-run under an independent principal" }` |
| `receipt_transplanted` | 601 green_without_live_evidence | Verification | 8 | forl-vv | §62.7: a replay receipt bound to another run or catalogue (P1 G07-I18) | `RerunOnAdmittedCatalogue` |
| `critic_only_in_confirmation` | 703 read_outside_access_class | StudyLaw | 7 | forl-gymnasium (at grant); forl-arena (at lane admission) | §40.7, §24.4: a `CriticOnly` channel requested or present on a confirmation lane ("never available in confirmation") (P2R R2-47) | `NarrowDomain` (request it on a dev or discovery lane) |
| `credit_vintage_ineligible`, `deficit_carry_prohibited` | 704 hard_requirement_breach | StudyLaw | 7 | forl-rulebook (INV-REG-03) | §30.8: a credit lot outside its vintage window; a deficit carry that the edition or the account history forbids; the account state is recorded (P1 G10-I8) | `SupplyInput { field: credits }` |
| `position_limit_exceeded` | 704 hard_requirement_breach | StudyLaw | 7 | forl-contract | §29.6 INV-CON-03: an aggregation group's position after the effect above the limit loaded from Gazette (P1 G14-I7) | `NarrowDomain` |
| `admin_verb_not_in_projection` | 703 read_outside_access_class | StudyLaw | 7 | forl-surface (dispatch core) | §41.4, §41.6 (X2 #343): a verb dispatched through a projection that does not carry it, e.g. an Admin verb through MCP `verb_invoke` or a cluster tool, refused before any operation | `Fix::None { why: "run the verb through the CLI projection" }` |
| `studydecl_not_frozen` | 705 confirmation_without_precommit | StudyLaw | 3 | forl-arena | §40.3: `confirm_commit` against a `StudyDecl` that is not frozen (P1 G08-I30) | `RegisterStudy` |
| `lineage_mismatch` | 705 confirmation_without_precommit | StudyLaw | 3 | forl-arena (`confirm_commit`, M1) | §40.3: a `confirm_commit` whose declared `CandidateLineage` (or `None`) omits or contradicts the lineage the ledger derives (P2R R2-38) | `SupplyInput { field: lineage }` |
| `lever_rung_unqualified` | 714 model_conditional_promotion | StudyLaw | 3 | forl-world, forl-arena | §34.7: a G-SP-LEVER freeze with a lever rung that is not admitted (P1 G07-I11) | `SupplyInput { field: decision_only }` (declare the lever decision_only) |
| `operating_characteristic_undeclared` (alias `oc_undeclared`) | 715 unpaired_or_underpowered_comparison | StudyLaw | 3 | forl-vv (M0 statistical rows); forl-arena (`study_declare`, M1) | §66.1, §67.1: a statistical gate, kill or bet run whose `StudyDecl` lacks p_good, p_bad and P(pass) (or P(fire)) at both under the rule's declared thresholds and minimums, where the plan states no OC; never defaulted (P1 G03 I30, G04 I16, G09-I7, G10-I3) | `RegisterStudy` |
| `study_parameter_undeclared` (alias `study_value_undeclared`) | 715 unpaired_or_underpowered_comparison | StudyLaw | 3 | forl-arena (`study_declare`) | §66.1, §67.1: a preregistration value the plan leaves open (agent-family set, MDE, noise band, per-class margin, pooled test, MC multiplier z, band, fraction or period count, gross-error size, a source field) missing from the frozen `StudyDecl`; the payload names the field (P1 G09-I3, G10-I4, G10-Q4, G07-I14) | `RegisterStudy` |
| `two_family_tilt` | 715 unpaired_or_underpowered_comparison | StudyLaw | 3 | forl-scenario | §25.6: a weighted estimate with two tilted hazard families (P1 G07-I10) | `RegisterStudy` |
| `foil_out_of_lever_scope` | 715 unpaired_or_underpowered_comparison | StudyLaw | 3 | forl-baselines | §36.4, §64.9: FOIL-1 offered on a W1 manifest (P1 G08-I11) | `Fix::None { why: "drop FOIL-1 from the manifest until BD-261" }` |
| `lane_not_served` | 715 unpaired_or_underpowered_comparison | StudyLaw | 3 | forl-arena | §40.8, §41.5: `season_run --lane discovery` at M1, where only the dev lane is served (P1 G08-I27) | `NarrowDomain` (re-run with `--lane dev`) |
| `reference_casts_not_equivalent` | 715 unpaired_or_underpowered_comparison | StudyLaw | 3 | forl-arena (KILL-GYM-SEAT swap, M5) | §33.3, §67.2 KILL-GYM-SEAT: a co-player swap between two reference casts not shown equal in BL-LP-relative value within the declared band; the payload names `equivalence_evidence` (a missing band stays `study_parameter_undeclared`) (P2R R2-43) | `RegisterStudy` |
| `person_ranking_without_intervals` | 715 unpaired_or_underpowered_comparison | StudyLaw | 3 | forl-workforce (render, M4) | §23.12: people data rendered as a ranking of individuals without intervals and covariates (INV-WF-02/03; G-MUST-2 analogue) (P3R-R3 ruling 12) | `Fix::None { why: "individuals are never ranked without intervals and covariates" }` |
| `runtime_entropy_mismatch` | 719 confirmation_entropy_not_os | StudyLaw | 3 | forl-runtime (WK0, before forl-arena exists) | §58.4: a runtime whose effective entropy source is not the recorded `OsEntropy` (P1 G02-19) | `UseAttestedOsEntropy` |
| `interior_slope_invalid` | 804 path_outside_kernel_box | Commercial | 3 | forl-market | §28.8: an `MX2Band.interior_slope` that is absent, flat or non-monotone, or a fitted β ≤ 0; the payload names the defect (absent, flat, non_monotone or fitted_beta_nonpositive) | `SupplyInput { field: interior_slope }` |
| `trading_effect_tags_missing` | 821 contract_incomplete | Commercial | 3 | forl-contract | §29.6 INV-CON-03 precheck: a `HedgeInstrument` effect without `TradingEffectTags` or without a venue field its protocol requires (P1 G14-I7) | `SupplyInput { field: trading_effect_tags }` |
| `exchange_id_missing` | 821 contract_incomplete | Commercial | 3 | forl-treasury | §31.2: an exchange position posted without its `ExchangeId` (`exchange_position: Option<ExchangeId>` is `None` on an exchange row) (P3R-R3 rulings 12, 15) | `SupplyInput { field: exchange_position }` |
| `rin_lifecycle_cause_missing` | 821 contract_incomplete | Commercial | 3 | forl-treasury | §31.4: a RIN lifecycle event (`Generated`, `Separated`, `Purchased`, `Retired`) with no causing `LedgerMovementEventId` or contract (P3R-R3 rulings 12, 16) | `SupplyInput { field: lifecycle_cause }` |
| `rin_eligibility_not_derived` | 821 contract_incomplete | Commercial | 3 | forl-treasury (load) | §31.4, (30.5): a `RinLot.eligible_for` that differs from the set derived from `d_code` (a hand-set eligibility) (P3R-R3 rulings 12, 16) | `Fix::None { why: "eligible_for is derived from d_code by (30.5) and is never set by hand" }` |
| `title_drift_at_close` | 832 waterfall_residual | Commercial | 3 | forl-treasury (period close) | §31.2 INV-ACC-04: a period close with any tank whose title arms do not reconcile under (31.2) | `OpenReconCase` (route `investigate_open`) |
| `registry_load_rejected` | 902 input_schema_unsupported | Substrate | 5 | forl-registry (relayed by the loader) | §60.7 registries: a row failing its typed parse or a load-time invariant (unknown id, out-of-grammar selector, INV-WAR-12 ceiling, INV-VV-06, a missing grace interval or edition, a duplicate, part-unlisted or status-inconsistent `archive_snapshots.toml` row (§49.7)); the same check runs as a CI lint (P1 G03 I24, I28, G04 I9, G05 Q1) | `Fix::None { why: "correct the row; the payload names file, row and lint id" }` |
| `w2_site_count_out_of_range` | 902 input_schema_unsupported | Substrate | 5 | forl-world (`multi-site`, M5) | §33.3, §39.3: a W2 manifest whose site count is outside 2–5 (P1 G14-I7) | `NarrowDomain` |
| `canonical_decode_rejected` | 902 input_schema_unsupported | Substrate | 5 | forl-types (WK0) | §62.3: the canonical codec meets an unknown field, an unknown schema version for the domain tag, or trailing bytes after the last declared field; decoding callers (forl-store, forl-qty, forl-wire, forl-registry) relay it (P3R-R1 ruling 9) | `Fix::None { why: "re-encode with a supported schema version and only declared fields; the payload names tag, version, field and offset" }` |
| `isomer_class_kind_mismatch` | 917 pseudo_bound_as_species | Substrate | 5 | forl-basis (M0); forl-matdb (M1) | §54.2: a crosswalk row whose `IsomerClass` disagrees with the slot's `ComponentKind` (P1 G03 Q7) | `FixBasisMap` |

**P1 rows (bead polish, rounds P1, P2R and P3R).** The rows from `extent_drives_species_negative` on come from the P1,
P2R and P3R rulings and are in code order. They mint no code and change no code's meaning, and each takes its row's
exit. A row whose raiser is outside its code's Owner cell (for example forl-types or xtask) names that raiser; the
Owner cell stays as printed, and the code's own raisers keep their keys (P3R-R1 rulings 1, 9 and 36). Where two
slices proposed one trigger, one key governs:
- `freeze_without_ruling` (304) absorbs `registry_lock_unratified` (proposed under 506) and `migration_lock_held`
  (proposed under 502). A durable write before its owner ruling is an authorization failure, not a missing input
  (506) or a moved anchor (502).
- `operating_characteristic_undeclared` and `study_parameter_undeclared` absorb `oc_undeclared` and
  `study_value_undeclared`.
- A production-key request before OPEN-OWN-19 is `custody_adr_missing`; `key_class_not_durable` covers only the
  durable append of a dev-key record.

The absorbed spellings are exact aliases in `registries/aliases.toml`, never separate keys. A P1, P2R or P3R subcase
ships with the crate that raises it, at the phase its Raised-by cell or §60.3 gives. Its planted fixture is in the
test plan of the bead its ruling names.

The registry lint (INV-OWN-07) treats each subcase key as unique across the catalogue. Phases: the Law, Evidence,
Rights and Verification subcases ship with their codes' owners (M0–M1); `reservation_conflict` and `epoch_stale`
ship at M0 on the CLI `AuthorizeAndReserve` path (`forl-warrant` through `forl warrant release`) and at M2 on
`forl-warrantd`; `probe_effect_to_live_sink` and `obligation_queue_overflow` ship at M1 (`forl-warrant`, first live
A2 queue) and at M2 (`forl-warrantd`), as §44.10 phases INV-WAR-16, -17 and -19 (EDR F-13); `policy_not_deployed`
with `forl-policy` (M2); `intraday_liquidity_breach` and `lcm_bounds_missing` with `forl-treasury` (M3).

**ID grammar (FE-06, per-kind productions; single home — §66.1 gives examples only).**
- `G-<AREA>[-<SUB>]*[-<NN[a-z]?|NAME>]` parses `G-VV-RG2-01`, `G-SP-03a`, `G-SUB-RESOLVE`, `G-M4-CALIB-MECH`,
  `G-DISC` and `G-Q001` (GATE-Q001 is its alias; its narrowed exit is Part X's row).
- `KILL-<AREA>[-<SUB>]*[-<NN|NAME>]` parses `KILL-M3-SOLVER`, `KILL-GYM-W3`, `KILL-M0-1` and `KILL-CVC`.
- `GRD-<AREA>-<NN|NAME>` parses `GRD-PUB-03` and `GRD-RET-UU`; `INV-<AREA>-<N>` keeps the number as minted
  (`INV-WAR-1`, `INV-VV-06`): zero-padding is never normalised, so `INV-WAR-01` is not `INV-WAR-1`.
- `INT-<AREA>-<NNN>` parses admission records such as `INT-AS-001` (ADR-006, §0.8). A tracked `Cargo.lock`
  is required for PASS (Appendix G.2). Without an installed closure the record reads NOT_APPLICABLE, while a
  declared admission awaiting evidence reads PENDING (G-VV-RGR-07). `INT-cc<N>-<N>` is an adjudication provenance
  citation (Appendix H.1). Reject adjudication citations in registry id fields.
- `BET-<NN>[a-z]?` and `BET-<AREA>-<NN>[a-z]?` parse `BET-14a`, `BET-GYM-01b` and `BET-WAR-03`.
- `OPEN-<AREA>-<NN>`, `OPEN-OWN-<NN>` (alias `OPEN-OWN-U<NN>`) and `OPEN-<TOKEN>-<NN>` parse `OPEN-C0BASIS-01`.
- `FORL-REF-<ddd>` covers refusals.
- Other plan ID kinds use their forms in §0.3. Aliases are exact strings in `registries/aliases.toml`. The lint
  refuses an unparsable ID in a registry id field.

**Phases.**
- WK0: the subcases raised before their codes' owners exist: 511 `strict_string_parse`, the five 109 subcases, 902
  `canonical_decode_rejected`, 505 `derived_id_mismatch` and 112 `grade_token_bare_name` (forl-types); 719
  `runtime_entropy_mismatch` (forl-runtime); 505 `mid_log_corruption` and 304 `freeze_without_ruling` (forl-store);
  506 `scratch_store_designated` and `store_designation_insufficient`, and 601 `same_machine_rehash` (xtask).
- M0: rows 1xx–2xx, 5xx, 6xx and 9xx for M0 crates, plus 301–314, 401, 402, 405–408 and 411 for G-WAR-01; 917
  (`lump_bound_as_molecule`, `isomer_class_kind_mismatch`) raised by forl-basis; the 715 subcase
  `operating_characteristic_undeclared` raised by forl-vv; the 508, 509 and 512 subcases `check_licence_taint`,
  `check_licence_no_fit` and `check_licence_pack_refused` raised by xtask (`check-licence`, BD-092).
- M1: 206 and its forl-warrant subcases, 403 with its subcases, 404, and the two 405 simulation-skip subcases: their rows
  are registered at M0, but no M0 command raises them (ADR-030, ruling B); the 502 subcase `render_anchor_mismatch` (forl-render); 7xx (except the 715 M0 subcase above, the 715 M4 subcase below and 719 `runtime_entropy_mismatch`, WK0),
  801–813, 821 (formula contracts, §29.8), 851 (`decomposition_residual`, raised for a `blame_gap` residual, §27.7)
  and 915–957.
- M2: 822 on exposure fixtures (FE-10; §29.5).
- M3–M4: 831, 832 and 841 with `forl-treasury` (M3), with the 821 subcases `exchange_id_missing`,
  `rin_lifecycle_cause_missing` and `rin_eligibility_not_derived`; 852 with `forl-capital` (M4); the 302 subcase
  `no_delegation_act` and the 715 subcase `person_ranking_without_intervals` with `forl-workforce` (M4).

## 61. Numerics, solvers and determinism classes C0–C4

### 61.1 Verdict table

| Item | Decision | Label | Basis |
|---|---|---|---|
| Claim rule | A solve claims no more than its independent certificate: `Bound`, `Feasible`, `ProvenInfeasible` or `ProvenUnbounded` | **DESIGN** | B3 §5.1 |
| Production LP | `fsci-opt` `linprog` (dense **bounded primal** revised simplex and a **predictor–corrector** IPM, no presolve; FACT re-read at fsci `620d9a77`, §59.6) for small and medium LPs; `fmine-lp` PDLP for large relaxations with a checked bound. The `HighsDs` method spelling is an API name, not evidence of a HiGHS dual simplex; backend claims come from G-SUB-OPT's measured matrix, never from names (EDR C11) | **DESIGN** | FE-17; C041 (PART); EDR C11 |
| Clarabel | M0 spike in scratch or dev only. A production link waits for OPEN-OWN-17; when admitted: `=0.11.1`, QDLDL pinned and shown, single thread | **OPEN** (fail-closed) | FE-12, FE-17; C008 (VER) |
| Equality rows | C1 per-row tolerances. C0 is kept for outward-rounded dual bounds, rationally repaired plans and money | **DESIGN** | DR-X2-8 |
| Own simplex | Bounded dual simplex only on a measured miss. **Trigger** (build it): a measured miss: BET-06's falsifier fires (FE-18; BD-097, once BD-129 closes), the G-SUB-OPT:M1 latency readout misses (BD-130), or an observed M2 warm-start and SLP benchmark misses an M3 budget declared before its run (§26.5). B3's entry bar, a profiled ≥ 2× end-to-end season gain at matching proof quality, is the build target, not a trigger. **Acceptance** (keep it): G-M3-SIMPLEX's ≥ 5× measured warm-start per-solve speedup over the admitted cold backend; a miss fires KILL-M3-SOLVER, which keeps the M1 backend | **DESIGN** | DR-05; FE-18 |
| ODE and DAE | `fsci-integrate` with a refusal side channel; no DAE in the suite; an index-1 lane at M6 | **DESIGN** | B3 §5.2; INT-cc3-11 |
| Determinism | C0–C4 plus a separate `HostScope` and worker-invariance record; a result carries its weakest dependency's scope. Verifying a frozen ledger and regenerating it are separate claims (`ComputationDeterminism`, `EncodingDeterminism`, `ReplayInputScope`; EDR C08) | **DESIGN** | R1 §4.6; FE-08; FE-35; EDR C08 |
| Elementary functions | `fs-math` strict `det` functions in C0 and C1 lanes; platform libm banned there. Cross-ISA C0 replay needs strict functions identical on conforming targets (§59.2, §61.5, G-NUM-01). The runtime gives no platform-libm determinism (RR4 §2.6). A pinned libm crate was rejected (R4-agy_1-10) | **DESIGN** | `fs-math/src/lib.rs:1-12`, RR4 §2.6 |

### 61.2 How a refiner recognises it

- **Grounding.** Refinery planning tools solve delta-base and distributive-recursion LPs repeatedly, recursing
  through successive LP (RR6). FORL differs in one respect: every plan carries an independent certificate, and a
  number with no proof is labelled `Feasible`, never optimal.
- **Grounding.** Daily replanning in a refinery-year is about 365 solves. A mean of 100 ms is 36.5 s across that
  run. The median is tested independently under BET-06 (FE-18).
- **Grounding.** Haverly's pooling problem (1978) is the standard small nonconvex pooling test (B3 §5.1).

**DESIGN (M0 Spike B, BD-096).** Before timing, commit a seeded fixture generator under `spikes/` with one planning
LP per daily realization. Include flow and material balances spanning connected units, binding capacities, blend
quality coupling across products, and perturbations to prices and availability. Publish each row family's size,
the nonzero count, coefficient range, seed, fixture digest and backend revisions. Validate the matrix with an
independent spike-local feasibility checker and exact primal/dual reference witnesses frozen before timing. A
candidate status must match the reference. For a feasible optimum, check per-row relative residual at 1e−6 and
objective within 0.05% of the certified reference, using the §26.11 absolute tolerance when a relative comparison
is ill-conditioned. Record invalid or uncertified solves in the denominator and withhold a passing latency claim
for incomplete coverage. Record median and mean on each valid complete matrix under §66.3. The coefficient
generator and measurements remain [U] until BD-096 executes, with BD-097 recording the disposition and pin set.

### 61.3 Solver portfolio

| Problem | First backend | Certificate | Fallback | Refusals |
|---|---|---|---|---|
| Planning, flow and blend LP | `fsci-opt` `linprog` @f2545c6b0f ("there is no presolve", `crates/fsci-opt/src/linprog.rs:39`; bounded primal revised simplex and predictor–corrector IPM, still without presolve at `620d9a77`, §59.6) | §61.4 checker in original units | best verified feasible plan, with no optimality claim | 931–934, 211 |
| Large relaxations, screening | `fmine-lp` PDLP by git rev, with its outward-rounded dual bound (B3 §5.1) | bracket of checked bound and feasible incumbent | cold `linprog` on a reduced model | 933, 211 |
| Reconciliation (WLS) and MPC QP | equality-constrained WLS through `fsci-sparse` and the `fmine-recon` lift; Clarabel QP after OPEN-OWN-17 | residuals, stationarity, physical bounds | refuse inequality-active QP beyond SCI's small SLSQP (C021, PART) with 935 | 205, 210, 931, 935 |
| Recursion, SLP, ranging | bounded re-solves; checked fixed-plan and range queries | per re-solve | the dual simplex trial at M3 only on a measured miss | 931, 934 |
| Scheduling MILP | `fsci-opt` `milp`, best-bound B&B, default 2,048 nodes (`crates/fsci-opt/src/lib.rs:1798`) | node limit, bound, gap, exact post-rounding checks | enumerated small schedules; verified replan of held commitments | 211 |
| Nonconvex pooling | tiny global enumerations, segment relaxations, bounded SLP | best feasible lower witness and valid upper bound | feasible incumbent label, or refusal | 211 |
| ODE | `fsci-integrate` `solve_ivp` (BDF, Radau, LSODA); events and Jacobians are `fn` pointers | step refusal through the RHS closure (INT-cc3-11) | declared quasi-steady case | 107, 941–944 |
| DAE (index-1) | M6 lane: isolated algebraic root, well-conditioned Jacobian, reinitialization on events | consistent-initialization tests | quasi-steady case with an explicit "unsupported dynamics" claim | 941–944 |

SCI's rayon pools (`fsci-sparse`, `fsci-linalg`) and std threads sit outside asupersync cancellation and budgets.
FORL calls sequential entry points or pins worker counts (INT-cc3-10; UA-FORL-12). One solve gets one solver thread.

### 61.4 The independent checker

```rust
// `PlanningProblem`, `SolverClaim` and `SolveReceipt` have their single canonical home in `forl-plan` (§26.3).
// The checker consumes that `SolverClaim::Bound` with `Money` bounds, `ProvenInfeasible` with `FarkasRay`,
// and the receipt with `Digest32`, `BackendPin` and `WorkUsed`. `forl-opt` adds the per-row policy:
pub enum RowCheck { EqualityC1 { atol: f64, rtol: f64 },          // per-row class (DR-X2-8)
                    HardInequality { margin: Quantity<Dim, Basis> },  // capacity or safety at the admissible margin
                    SoftInequality { atol: f64 } }
```

**Algorithm (DESIGN; single home §26.6).** `§26.6` specifies the general-form checker (`Ax = b`, `Gx ≤ h`,
`l ≤ x ≤ u`: primal `RowCheck` in original units with sorted `ConstraintId` dot products, C0 `fs-ivl` outward-rounded
dual bound `U` with no dual-repair loop, exact Farkas/unboundedness witnesses, C0 rational money recomputation, and the
B3 §7.2 `max 4x + 3y` toy verification including primal/dual/gap refusal variants `(5,5; 2,1)`, `(4,6; 2,0)`,
`(0,10; 2,1)`). `forl-opt` claims `Bound` only when the certified interval gap `upper − cᵀx_w` is ≤ the declared
tolerance (TARGET 0.05%, or $0.01/bbl equivalent, whichever is tighter on designated fixtures).

**GB-NUM-1 · The objective and the decision are different witnesses (B3 §7.2, HYPOTHESIS).**
- Take `Δ = p·h − c` with p = 0.5, h = 30 and c = 14.75: Δ = +0.25. A phase/energy correction to h = 29 gives
  Δ = −0.25.
- Under a pre-committed ±0.50 margin, both are `undetermined` (204).
- A tight solver tolerance does not resolve a rank. Only a withheld, physically calibrated decision family does.

**TARGETs (B3 §5.1; G-SUB-OPT).**
- The M1 matrix is 25 small-oracle cases, 25 degenerate, ill-scaled or infeasible cases, and 50 synthetic variants.
- It adds equality-heavy fixtures: a 50-row decimal yield LP, an independently encoded Haverly, and the MO-book
  refinery case (objective 860,275.86, **[U]** until units and tolerance are locked).
- Required: 100/100 correct admissibility. p95 < 1 s on the declared medium monthly LP and ≤ 10 s on bounded
  schedules. Timeout and refusal rates are reported.

Only an exactly checked canonical feasible witness for the same model supplies the lower objective in the §26.6
gap. Check equalities, limits, integrality and linked quantities. A C1-toleranced primal reports residuals and an
open gap. An upper bound below the witness fails the checker. Apply the tighter of 0.05% or $0.01/bbl on the
designated fixtures (TARGET; R3-cod_1-20).

### 61.5 Determinism classes C0–C4 and host scope

| Class | Contract | Mapping | FORL surfaces |
|---|---|---|---|
| C0ExactCrossIsa | exact integer, rational or verified enclosure; canonical bytes; identical on arm64 and x86-64, debug and release, any worker count | mining Exact; robotics D0; FS Deterministic (exact subset) | money, ledgers, element and species columns, event order, Philox keys, `BatteryId`, dual bounds, verdicts |
| C1SameIsaWorkerInv | bit-identical on one ISA and toolchain across runs, workers {1, 2, 4, 8} and batchings | mining DeterministicPerIsa; FS DeterministicPerIsa | thermo-bridge flashes, L1/L2 trajectories, single-thread LP, cached casts, paired `ScoreRow`s |
| C2FixedSchedule | identical only at a fixed worker count, schedule, target and binary | no FS class | diagnostics; refused for confirmation leaderboards (605) |
| C3Statistical | reproducible distribution or decision-tolerance agreement with declared power and seeds | FS Fast with envelope; robotics D3 | cross-ISA comparison of C1 trajectories, IS aggregates, hindcasts |
| C4Uncontrolled | uncontrolled (LLM sampling, wall-clock races) | robotics D4 | agent generation. Re-scoring a frozen transcript is C1, and C0 for money |

```rust
// DeterminismClass, HostScope and the claim parts below (WorkerInvariance, DeterminismClaim, ComputationDeterminism,
// EncodingDeterminism, ReplayInputScope, RegenerationScope, DependencyRef, TransformRef) are S0 types in forl-types
// (§60.3): S0, K and S1 crates carry them (FE-08)
pub enum DeterminismClass { C0ExactCrossIsa, C1SameIsaWorkerInv, C2FixedSchedule, C3Statistical, C4Uncontrolled }
pub enum HostScope { OneHost, SameIsa, CrossIsa }               // FS order: one-host < same-isa < cross-isa
pub struct WorkerInvariance { tested: Vec<u16> /* {1,2,4,8} */, batch_shuffled: bool, resumed: bool,
                              stale_worker_lost: bool }
pub struct DeterminismClaim { class: DeterminismClass, host: HostScope, workers: WorkerInvariance,
                              weakest: DependencyRef, denominator: u32 }
```

**DESIGN, the weakest-link rule (FE-08).**
- A result's class and host scope are each the minimum over its dependencies. A one-host perturbation test never
  establishes cross-host replay.
- **FACT.** `fs-thermochem` is capped at `one-host` (`frankensim@f2cc89fb85/xtask/src/kitchen_claims.rs:79`;
  DR-X7-8).
- So every thermo-bearing trajectory is `C1 / OneHost` until FS publishes a stronger scope. Paired leaderboard seasons
  in thermo-bearing worlds run both arms on one qualified host. A frozen C0 ledger *verifies* cross-ISA; whether it
  can be *regenerated* cross-ISA is the separate claim below.
- A leaderboard needs C0 money, inventory and conservation, plus at least C1 trajectories on its comparison target.
  A miss refuses with 605 or 204.

**DESIGN: verification is not generation (FE-35; EDR C08).** Exact integer arithmetic makes the *check* of identical
transactions reproducible. It does not make the transactions identical when C1 or one-host floating calculations
choose the rounded quantities: two admissible evaluations can fall on opposite sides of a half-quantum threshold and
quantize to different integer transactions, each of which conserves elements exactly. So a determinism claim has
three separate parts:

```rust
pub enum ComputationDeterminism { ExactRational, CertifiedInterval, Float(DeterminismClass) } // how values were computed
pub enum EncodingDeterminism { CanonicalBytes, CanonicalUpToOrder, Unspecified }              // how records were encoded
pub struct ReplayInputScope { frozen_inputs: Vec<Digest32>, transforms: Vec<TransformRef>,   // what equality covers
                              regenerates_from: Option<RegenerationScope> }  // None: verification-only claim
pub enum RegenerationScope { CrossIsa { quantizer_proof: Digest32 }, SameIsa, OneHost }
```

- A frozen canonical C0 ledger **verifies** on both ISAs (`EncodingDeterminism::CanonicalBytes`; G-VV-RG5-02).
- **Regeneration** is qualified only at the weakest numerical scope of the computation that produced it, unless the
  quantizer proves that every admissible evaluation maps to the same integer transaction (`quantizer_proof`: the
  pre-quantization interval lies inside one quantum, or the quantization runs on canonical rational weights).
- Allocation runs on canonical rational weights and integer remainders, or an interval-certified equivalent, with
  checked wide arithmetic and declared overflow behaviour (§14.13; FX-EDR-02; §60.9 key `apportionment_domain_exceeded`).
- End-to-end equality is claimed only for the inputs and transforms that satisfy it. Tests: counts above 2⁵³, near
  `i64` bounds, near-tied quotas, sub-quantum flows, re-partitioned timesteps and one-ulp perturbations; the same
  frozen transaction verifies on both architectures (G-VV-RG5-01, G-NUM-01).

| Hazard | Rule |
|---|---|
| transcendentals | `fs-math` `det` in C0/C1 modules; `check-libm` (L-8). `sqrt` is IEEE-exact |
| FMA | no implicit contraction; explicit `mul_add` only (fs-math policy) |
| reductions | fixed-order pairwise sums over sorted stable IDs; exact sums in `Amount` where balances matter |
| hash order | `HashMap` never feeds an output; `BTreeMap` or an explicit sort |
| threads | SCI and fnx rayon pinned or sequential; one solver thread per solve |
| NaN, −0.0, subnormals | `canonical_nan` at interchange; −0.0 normalized to +0.0 in records; never flush subnormals |
| discrete ties | broken by key, never by float order (mining GB-37) |

**Randomness.** One generator family: keyed Philox streams from the seed tree in `forl-runtime`, keyed on `DesignId`,
the `SeedBlockId` (confirmation roots are server-held, §63.6) and the `WorldIndex` axes (FE-05; Part V `StreamKey`).
Exogenous keys are (battery, season, process, calendar bucket); endogenous keys
are (equipment, life index, purpose) and (instrument, sample index) (B2 §6). E crates draw; K kernels receive draws as
inputs and own no RNG (INV-OWN-02). Integer streams are C0. Distribution transforms use `det` functions.

### 61.6 Gates, kills and OPEN items

| ID | Statement | Phase |
|---|---|---|
| G-NUM-01 | `check-libm` clean; `det` goldens byte-identical on arm64 and x86-64; NaN and −0.0 canonicalization tests | M0 |
| G-SUB-OPT | §61.4 matrix; no falsely certified hard row; truthful infeasible and unbounded results; QDLDL pin shown in the receipt if Clarabel is admitted (FE-12) | **M1**, on `fsci-opt` and `fmine-lp`; it gates scored claims. Re-run when Clarabel is admitted and for M3 `dual-simplex` |
| G-SP-08 | §66.4 (single home); this Part supplies its §61.5 class and host-scope rules | M1 |
| G-SUB-REPLAY | All C0 records byte-identical across the target matrix; all C1-eligible cases pass perturbation and restore | M1+ |
| KILL-M3-SOLVER | The simplex trial misses its gate → keep the admitted cold backend permanently (B5; amended for FE-17) | M3 |
| OPEN-NUM-01 | Reconciliation QP while Clarabel is blocked | default: equality WLS only; inequality-active cases refuse with 935 `opt_backend_not_admitted` (exit 4; the payload names the OPEN-OWN-17 ruling) or reduce; any solve routed to a backend without an admission receipt refuses 935 likewise; RCN0 parity waits for the ruling |
| OPEN-NUM-02 | Does dense `linprog` meet p95 < 1 s on the medium monthly LP? | default: G-SUB-OPT measures; on a miss, PDLP screening with checked bounds and a size-restricted planning class, with no optimality claim |
| OPEN-NUM-03 | Raising fs-thermochem above `one-host` | default: thermo-bearing paired seasons are one-host (UA-FORL-10) |

**Ruling on G-SUB-OPT timing (Part III OPEN-PLAN-01).** G-SUB-OPT gates at **M1**, because `forl-opt` ships at M1 (meta
§4) and FE-17 leaves it on backends that need no owner ruling. The meta ladder's "G-OPT at M3" is the re-run for
the `dual-simplex` feature. A Clarabel admission after OPEN-OWN-17 is a backend change, so it re-opens the gate
(B3 §7). No scored claim uses a backend that has not passed the current run.

**Failure modes.**
- An IPM dual is slightly infeasible, so `bᵀy` overstates the bound. Detection: the §61.4 step-2 correction.
- Degenerate optima give different duals. Detection: rank queries use primal differences under a frozen
  perturbation policy, never one arbitrary dual (B3 §5.1).
- A rayon pool changes a sum. Detection: G-SP-08 worker matrix.
- A ulp turns into a different world through a discrete branch. Detection: key-broken ties; C1 trajectory goldens.

**Phases.** M0: G-NUM-01 and a scratch-only Clarabel spike. M1: `forl-opt` on `fsci-opt` and `fmine-lp`, plus the
checker. M3: the dual simplex trial only on a measured miss. M6: the DAE lane.

## 62. Storage, CAS, receipts and replay

### 62.1 Verdict table

| Item | Decision | Label | Basis |
|---|---|---|---|
| Authority | An append-only, hash-chained log in `forl-store` with FORL's own canonical encoding | **DESIGN** | B3 §2.2; RR4 §4.1 |
| SQL | fsqlite @9433883bb3 is a one-writer, rebuildable cache and projection. It is never the authority | **DESIGN** | B3 §2.2 |
| As-of | Replay of the log, never `FOR SYSTEM_TIME` | **FACT** + **DESIGN** | fsqlite `README.md:1779` |
| CAS | `Digest32` = BLAKE3-256 over domain tag and canonical bytes, rendered as 64 lowercase hex | **DESIGN** | R1 §4.1 |
| Catalogue | A FORL catalogue manifest of expected pack hashes; each pack opened with `from_bytes_verified` | **DESIGN** | DR-X2-6 |
| Receipts | `forl.receipt.v1`, carrying class, host scope, worker invariance, stack lock and catalogue | **DESIGN** | B7 §6.6; FE-08 |
| Episode identity | The domain log root. A runtime trace fingerprint is never part of it | **DESIGN** | C005 (PART) |
| Registry lock | No durable schema freezes before ADR-003, ADR-004, ADR-005, INT-cc2-1..6, OPEN-C0BASIS-01 (together OPEN-OWN-18) and OPEN-R1-04 (the refusal registry) are ruled. Single home; §69.4 cites it | **DESIGN** | ADR-017; FE-31 |

### 62.2 How a refiner recognises it

Hydrocarbon accounting systems treat the reconciled movement record as the accounting truth, with an audit trail
behind every adjustment (RR6 §8.3, the Sigmafine pattern). FORL applies the same discipline to every record: nothing
is updated in place, every correction is a new record, and every number can be traced to the bytes it came from.

### 62.3 The log

```rust
pub struct LogRecord { seq: u64, prev: Digest32, schema: SchemaId, kind: RecordKind, stamp: AxisStamp, // §57.4
                       rights: RightsLabel, body: Body, digest: Digest32 }      // digest = H(tag ‖ canon(record − digest))
pub enum Body { Inline(Bytes /* ≤ 4 KiB */), Cas(CasRef) }
pub struct CasRef { digest: Digest32, len: u64, media: MediaType }
pub struct SegmentHeader { segment: u32, first_seq: u64, prev_last: Digest32, codec: CodecVersion }
pub struct Checkpoint { seq: u64, head: Digest32, mmr_root: Digest32, projection: Option<Digest32>,
                        signature: Option<SignatureRef> }
```

**DESIGN.**
- One writer, in `StoreRegion`. A commit is acknowledged only after fsync.
- Recovery scans segments, verifies the chain and truncates only an incomplete final record. The truncation is
  itself recorded as a recovery event. Projections are then rebuilt.
- Corrections are new records that cite the corrected `seq`. A record is never rewritten.
- Large bodies go to CAS segments under `$BIG_SCRATCH`, addressed by digest.

**DESIGN: the physical durability order (FE-39; EDR C09).** Log durability alone does not make the bytes a record
refers to durable. One commit runs in this order, and the acknowledgement boundary is step 5:

| Step | Action | Durable after | Recovery if interrupted here |
|---|---|---|---|
| 1 | write the CAS blob to a temporary name | — | orphan temp file; swept, never referenced |
| 2 | fsync the blob | blob bytes | orphan blob; swept by the CAS reachability scan (recorded) |
| 3 | rename to the digest name or publish the segment, then fsync the directory | blob name | unreferenced named blob; kept for the GC scan |
| 4 | append the log record that cites the blob | — | incomplete tail: truncated, recorded as a recovery event |
| 5 | fsync the log, then **acknowledge** | the record and everything it cites | none: an acknowledged record is fully recoverable |
| 6 | publish projections and the checkpoint | projection | rebuilt from the log (INV-STORE-02) |

- The log never acknowledges a record that cites nondurable bytes: the writer refuses to append a `CasRef` whose
  blob and directory fsync have not returned (505 on a later mismatch; 506 if absent).
- Recovery distinguishes an **incomplete tail** (a partial final record after the last good digest: truncate and
  record) from **mid-log corruption** (a bad digest followed by valid records: refuse to open with 505
  `mid_log_corruption`, exit 8, restore from a verified backup; never truncate).
- An external effect whose completion is unknown stays explicitly `Indeterminate` (905) with no automatic duplicate
  dispatch (§44.11). That uncertainty never excuses loss of acknowledged log content.
- **Consistent cuts.** A receipt that anchors several logs (store, warrant, vault, FA outbox) carries a
  `ConsistentCutWitness { heads: Vec<(LogId, Seq, Digest32)>, closure: Digest32 }`: every effect inside the cut has
  its authorization, `Reservation` and token spend inside the cut too. A vector of high-water marks alone is not a
  snapshot. A split-ledger anchor that includes an effect but omits its reservation refuses (502, stale anchor).
- Tests extend the reserve/commit/publish crash matrix (§44.11, BD-294) to every boundary in the table, plus restore
  from backup on another machine; the torn-tail, reference-visibility and projection-rebuild tests stay.

**Canonical encoding (`forl-types`, S0).**
- Length-delimited fields in declared order; lengths as unsigned LEB128; integers as fixed-width little-endian.
- No floats in C0 records. f64 in C1 records is stored as IEEE bits, after NaN and −0.0 canonicalization.
- Units, including temperature units (DR-X2-11), and the `VolumeBasis` are encoded. Sets are sorted.
- Every schema has a domain tag (`forl.log.v1`, `forl.receipt.v1`, `forl.catalogue.v1` …).
- Identity is derived, never carried: `ClaimId = BLAKE3("forl.claim" ‖ schema_version ‖ canonical(ClaimBody))`, and
  the body holds no id of its own (§7.2; EDR C05). Untrusted bytes decode into a wire DTO, and only
  decode-and-validate yields the private-field envelope; an asserted id that does not match the recomputed one refuses
  (505).
- A decoder refuses unknown fields (902), and every decoder has a fuzz target.

### 62.4 The catalogue manifest (DR-X2-6, FE-07)

```rust
pub struct CatalogueManifest { id: Digest32, fs_rev: GitRev,
                               packs: Vec<(PackId, PackKind, ContentHash)>, // the (id, kind, hash) inventory that
                                   // PK-7/W-1 compare (§54.8); kind converted from FS at Flange (INV-OWN-08);
                                   // never compared with the FS seal
                               prefix_ruling: Option<RulingRef> /* OPEN-OWN-02 */ }
```

- **FACT.** `from_bytes_verified(expected: ContentHash, bytes: &[u8])` exists for packs, species packs and material
  packs (`frankensim@f2cc89fb85/crates/fs-matdb/src/pack.rs:718`, `species_pack.rs:410`, `material_pack.rs:195`).
  FS's corpus seal (`seal_corpus`, `require_sealed`) exists only in `fs-matdb-store` (`lib.rs:1198, :1215`).
- **DESIGN, the load path.** For each pack named in the admitted manifest, `forl-matdb` reads the bytes (S1/V IO)
  and calls `from_bytes_verified` with the manifest's hash. The failures map to:
  - wrong bytes → 505;
  - a request naming a manifest other than the admitted one → 915;
  - a missing pack → 506;
  - a duplicate ID across packs → 911 (global uniqueness is FORL policy, FE-07);
  - an unratified prefix → 914.
- **Isomer guard.** FS `C4H10` is n-butane
  (`data/matdb/kitchen-v1/gases/lpg-n-butane-species/manifest.tsv`). FORL mints FORL-qualified non-formula IDs for
  C4+ isomers only after OPEN-OWN-02, behind a byte-equality collision guard. `MaterialStateId` (chemistry, phase,
  process, revision) is never conflated with `SpeciesToken` (FE-07).
- The store worker runs `seal_corpus` as a test-only parity oracle at G-SUB-PACK (M0–M1).

### 62.5 fsqlite as a projection (FACT, frankensqlite working tree; DESIGN)

- **FACT.** `FOR SYSTEM_TIME AS OF` works "for `:memory:` databases only". File-backed temporal queries fail with an
  explicit error (`README.md:1779`).
- **FACT.** `Connection` is `!Send + !Sync` (`README.md:1526`).
- **FACT.** Page-level encryption (XChaCha20-Poly1305 with a DEK/KEK envelope) is wired through `PRAGMA key`
  (`README.md:3112`).
- **FACT.** fsqlite's asupersync is `0.7.0` with default features off (`Cargo.toml:216`).
- **DESIGN.**
  - Each projection is rebuilt from the log and records its digest at checkpoints.
  - As-of reads replay the log to a `seq` or a `recorded` stamp.
  - The `Connection` lives on `StoreRegion`'s own task and is never shared.
  - Tests: WAL recovery, read-after-commit, backup and restore, as-of, and opening on another target (B3 §2.2).
  - Projection encryption is optional. Its keys are secrets (§63.8), never stored in CAS.

### 62.6 Receipts and the FA bridge record

```rust
pub struct ReproducibilityReceipt {           // schema "forl.receipt.v1" (B7 §6.6, amended). SINGLE HOME; §64.8 cites it
    schema: SchemaTag,                        // "forl.receipt.v1"
    lane: LaneTag,                            // S0 wire DTO of `EvidenceLane`: PublicObserved | ArchetypeSimulated |
                                              //   SyntheticTruth | PilotObserved (§7.5); its owner validates it on decode
    gate_eligible: EligibilityScopeDto,       // S0 tags and digests of `EligibilityScope`: by claim kind, provenance
                                              //   and destination (G-VV-RGR-03); validated by its owner
    target_triple: String, rustc_version: String, profile: BuildProfile,
    stack_lock: Digest32,                     // Cargo.lock + franken-stack.lock + island locks
    catalogue: Digest32, calendars: Digest32, battery_or_case: Digest32, transcript_or_input_root: Digest32,
    determinism: DeterminismClaim,            // class (weakest dependency) + HostScope (§61.5) + WorkerInvariance (FE-08)
    scope: Option<ScopeManifestDigest>,       // first/last index, required events, initial state, close witnesses (§63.5)
    verified_by: VerificationOrigin,          // CiRun { id, sha } | LocalSelfVerified | IndependentAuditor
    output: Digest32, fa_bundle: Option<Digest32>,   // checked separately by `fa-verify`
    run: RunnerNeutralRun,                    // EDR C12: what ran, independent of the runner that ran it
    gate_runs: Vec<GateRunRefDto>,            // FE-41: S0 digests of the `GateRunRef`s this receipt evidences (§66.1);
                                              //   forl-vv validates them
}
pub struct RunnerNeutralRun {                 // DESIGN (EDR C12); identical semantics under CI, DSR or a local run
    source_commit: GitRev, job_manifest: Digest32 /* command or job spec */, dependency_closure: Digest32,
    toolchain: Digest32, host: HostScope, result: RunResult, artifacts: Vec<(ArtifactName, Digest32)>,
    job_budget: JobBudgetDecl,                // §58.5 `JobBudget` fields as S0 plain data (`forl-wire`); a receipt
                                              //   without it fails validation
}
pub enum SlotPhase { Planned, Prepared, Imported, Reviewed, PlannedAtFa, Committed, Refused, Replan,
                     Indeterminate, Drift }   // single home of the outbox state machine (B3 §6); FA exit 7 → Replan (§31.10)
```

- Receipts written before `forl-wire` exists (WK0) carry the same field set under the `forl.receipt.v1` tag. BD-045
  decodes them as regression fixtures and supersedes a failing one by an appended re-encoded receipt that cites the
  original digest.
- Every `WorkRequest` ends in a `CheckedReceipt` (B3 §2.3). A request whose `stack_lock` or `catalogue` differs from
  the admitted ones refuses with 901 or 915 before allocation.
- **The FA bridge record (B3 §6; INT-cc3-6; FE-10).**
  - An immutable outbox with leases and a verb matrix; one `PostingSlot` per external posting.
  - Idempotency key `forl1:` plus 52 base32 characters, 58 bytes in all, within FA's 64-byte limit. 52 base32
    characters carry 260 bits, enough for a 256-bit digest.
  - FACT, FA's caps: 128 rows, 32 legs and 8,192 B per external subledger feed
    (`franken_accounting@47a8b993e9/crates/fa-journal/src/external_subledger.rs:38-40`).
  - FACT, re-read at `franken_accounting@f32c64a610fc1a3ab19f950d4f98057927ee29f9` (§59.6; EDR CD-20): the same file
    checks 1–128 detail rows, 2–32 gross summary legs, the 8,192-byte bound, positive native amounts, unique
    increasing `source_digest` within a batch and exact gross folding by account, unit, dimensions and side. Its
    documentation does not claim that the source supplied every transaction.
  - **DESIGN, what the evidence proves (EDR CD-20).** "Increasing" digests mean canonical within-batch sorting, not
    chronological order. A slice's MMR root is an opaque commitment to FA; it proves neither valuation nor source
    completeness. So `forl-fa-bridge` keeps, beside every batch:
    - a FORL `SourceToSummaryCertificate` that recomputes each summary leg from the detail it folds;
    - an `ExpectedSliceManifest` covering every expected slice or partition, with totals, reversals and revisions;
    - domain-separated row digests `H("forl.fa.row" ‖ slice_root ‖ account ‖ unit ‖ side ‖ dimensions ‖ source)`,
      so rows sharing a slice root never collide on FA's uniqueness check;
    - gross debit and credit columns and the legal-entity dimension, never netted before FA checks them.
  - A valid FA batch built from deliberately incomplete source data is labelled `IncompleteSource`, never a certified
    full month. Acceptance (G-VV-RG0-06, BD-126, BD-245): a missing slice, a duplicated slice, a changed signed
    mapping, side-netting, a duplicate root, an omitted dimension and a stale retry are each caught at the right
    layer; canonical row reordering preserves meaning, while unsorted wire data refuses.
- **Sampling.** Detection of a defect with prevalence q at ≥ 95% needs `n = ⌈log 0.05 / log(1 − q)⌉`: 59, 299 and
  2,995 for q = 5%, 1% and 0.1% (B3 §7.3).
- G-SUB-FA is a non-blocking prequalification at M1–M2 with a 3,000-entry budget [U]. GATE-M3-FA is production.
  KILL-FA-01 exits to the local C0 ledger labelled "no FA certification". FA stays out of the inner loop (C015, VER).
- Session scripts and receipts are written to `evidence/` with their sha256.

### 62.7 Replay

1. Resolve the receipt's `stack_lock`, `catalogue` and `calendars` before replay. The stack digest binds the committed
   `Cargo.lock`, `franken-stack.lock` and island locks (§62.6). A mismatch refuses 901 (`stack_lock_mismatch`, exit 8)
   before allocation or replay. A catalogue mismatch refuses 915. Apply the same lock preflight to `WorkRequest`
   admission (BD-039 and BD-099); the pure `stack_lock_preflight` digest comparison lives in the S0 `forl-wire` boundary, is re-exported by `forl-runtime`, and is called by `forl-fsim-worker` through Wire only (§60.3 worker row lists only `wire`).
2. Rebuild the world from `BatteryId` and `SeasonId`. Seeds come from the seed tree. For confirmation, they come
   from the vault, under audit (§63.6).
3. Re-run the frozen transcript. An LLM is never called again: scoring a transcript is C1, and C0 for money (B7 §6.5).
4. Compare per class:
   - C0 records byte for byte on any target;
   - C1 trajectories byte for byte on a target of equal `HostScope`;
   - C3 by declared tolerance.
5. The episode log root must match. Inclusion proofs for single records use the MMR (B7 §6.5).
6. **Retain bytes, not only hashes (DESIGN; EDR C09).** Replay keeps, under the archive manifest: every schema decoder
   version still cited by a live record, the catalogue bytes, calendar data, the admitted binaries and toolchains a C1
   replay needs, and the public-key history that verifies old signatures. A receipt whose cited bytes are gone replays
   as `Unverifiable`, never as a pass. The test restores a backup on another machine and replays one sealed season.

| ID | Statement | Verification |
|---|---|---|
| INV-STORE-01 | The log is append-only; no API rewrites a record | type (no update path) + fuzzed recovery |
| INV-STORE-02 | Every projection is rebuildable from the log, and its digest matches at checkpoints | rebuild test in CI |
| INV-STORE-03 | No secret, key or seed root enters a log body or CAS | taint lint + golden scan |
| INV-STORE-04 | Episode identity never includes an AS trace fingerprint or wall time (INV-RT-04) | schema lint |
| G-STORE-01 (M0) | WAL recovery, torn-tail recovery, read-after-commit, backup and restore, as-of by replay, cross-target open, 10⁶-record chain verify | CI on arm64 and x86-64 |
| KILL-STORE-01 | fsqlite fails recovery or parity twice in one milestone | SQL stays absent. The log plus an in-memory index serve reads (B3 §2.2 fallback) |

**Failure modes.**
- A torn write. Detection: chain verification at open.
- A projection drifts from the log. Detection: digest at checkpoint.
- A pack is replaced on disk. Detection: 505 at open.
- The catalogue is swapped between request and run. Detection: 915.
- A secret is logged. Detection: INV-STORE-03 scan; treated as INC0.

**Phases.** WK0: log, CAS and the archive manifest (`registries/archive_snapshots.toml`: URL, UTC, BLAKE3; bulk bytes
outside git, G-DATA-SNAP-00). M0: G-STORE-01 and the catalogue manifest. M1: receipts, replay and the FA prequal
outbox. M3: FA production.

## 63. Security, secrets and seal custody

### 63.1 Verdict table

| Item | Decision | Label | Basis |
|---|---|---|---|
| Human roots | Asymmetric signatures held only in `forl-signer`. Verifiers hold public keys. HMAC or `Cx` macaroons may only attenuate a signed root | **DESIGN** | DR-X5-1; X5 F1–F3 |
| Algorithm and custody | By ADR. Ed25519 is a candidate; the default is an air-gapped signer | **OPEN** (OPEN-OWN-19, a durable-output blocker) | OPEN-R1-05; FE-17 |
| M0 slice | Key-custody proof with non-durable dev keys: no agent-facing binary links signer code | **DESIGN** | FE-03; G-WAR-02 |
| A2 tokens | Single use, bound to one effect digest, consumed atomically with the dispatch record. Gym approvals are a distinct type | **DESIGN** | FE-03; INV-WAR-3 |
| Verifiers | Three verifiers, three trust roots, never merged | **DESIGN** | DR-17; INT-cc3-19 |
| `forl-verify` | Digest chain plus recomputable C0 checks, bound to a trusted scope, with named hashing, codec and signature dependencies | **DESIGN** | FE-11 |
| Seals | Mining's `SealedTruth` type privacy kept; its derivable `SealKey::mint` **not** reused; the seal secret and confirmation seeds are server-held | **DESIGN** | B2 §6; GATE-SP-05 |
| OT | No FORL crate links an OT write client; P-channel files only, signed | **DESIGN**, invariant | INV-WAR-5; DR-X5-13 |
| Rights | Tenant and wall sets plus independent licence obligations, not a linear lattice | **DESIGN** | FE-09, FE-23; C051 (PART), C091 (VER) |

### 63.2 Threat model

| Actor | Goal or risk | Primary controls |
|---|---|---|
| Insider with a trading motive | learn outages, slates or positions early | wall sets, wall-scoped projections, no global index over walled data (mining §31.1 pattern) |
| Competitor tenant | see another company's data in a shared deployment | tenant sets; count and absence tests; antitrust information-exchange limits (Part VI §47) |
| Compromised or injected agent | mint authority, write to OT, leak walls | no mint verb on any surface; signer unreachable (INV-WAR-7); imported text is data (313) |
| Gym gamer | read sealed truth or confirmation seeds | type privacy, server-held secret, INV-OWN-03, twin-history tests |
| Attacker pivoting to OT | command equipment through FORL | no conduit into Z-OT; signed files only (conduit CD5) |
| Supply-chain attacker | a malicious crate or a sibling change | closed allow-list, pins, `check-deps`, one package id, reproducible builds |
| Licence breach | Tier-C or licensed tables leak into packs or exports | licence obligations, `check-licence`, 508/509/512 |
| Key thief | forge a human root | air-gapped signer, short-lived single-use tokens, offline verification |

### 63.3 Zones, conduits, keys and tokens

- **Zones** (B4 §6.7, IEC 62443 terms [U]): Z-OT (FORL absent), Z-DMZ (read-only relay), Z-FORL (engines, daemons,
  `forl-mcp`), Z-WARRANT (`forl-warrantd` and adapters on a separate host or VM), Z-SIGNER (`forl-signer`).
- **Conduits** (written CD so that C0–C4 always mean determinism classes, §61.5; A.3). CD1 Z-DMZ → Z-FORL, data in.
  CD2 Z-FORL → Z-WARRANT, `EffectIntent` only. CD3 Z-WARRANT → L4 business systems, from M5 and only by owner
  ruling. CD4 Z-SIGNER → Z-WARRANT, signed tokens and grants.
- **CD5** (DR-X5-13): Z-FORL → human → Z-OT, file only. The file carries the ratified `body_digest` and a Z-SIGNER
  signature, verified offline before load. A mismatch is INC0. The loader also requires an `Activated`
  `DeploymentRecord` with a current epoch and target binding (§44.11; `policy_not_deployed`, `epoch_stale`); the
  revocation manifest carries `Revoked` and `Superseded` deployment states (EDR GA-06).

| Zone | Holds | Reaches |
|---|---|---|
| Z-OT | ISA-95 L0–L2: DCS, SIS, APC hosts | nothing in FORL; inbound only by CD5 (human-carried file) |
| Z-DMZ | historian replica, relay or diode (L3.5) | CD1 to Z-FORL |
| Z-FORL | daemon, CLI, MCP island, TUI, gym | CD2 to Z-WARRANT (`EffectIntent` only) |
| Z-WARRANT | `forl-warrantd`: no model, no network beyond CD2 and CD3 (INV-WAR-4) | CD3 to L4 business systems (ETRM, LIMS, CMMS, carrier portal) |
| Z-SIGNER | `forl-signer`, air-gapped by default; private keys | CD4 to Z-WARRANT (signed tokens, grants, ratifications) |

The authority types (`HumanAuthorityToken`, `ApproverSessionCert`, `DelegationGrant`, `Ratification`,
`GymApproval`, `AuthorityProof`) have one home, Part VI §44.3 (R2-agy_1-22).

**DESIGN.**
- A token is consumed by one store append that writes both the use record and the dispatch record. A second use
  refuses with 303. A gym approval presented to a real dispatcher refuses with 309, which is INC0.
- At M0 the signer slice proves custody: `xtask check-deps` shows no agent-facing binary (CLI, MCP, TUI, workers)
  links signer code, and minting requires an interactive presence step. Its keys are dev keys, marked non-durable.
  No durable token exists until OPEN-OWN-19 is ruled.
- The M2 ceremony adds the presence ceremony (WebAuthn-class [U]) and an HSM or enclave if one is available
  (OPEN-WAR-03).

### 63.4 Three verifiers

| Verifier | Checks | Trust root | Never does |
|---|---|---|---|
| `forl-verify` (T, shipped) | receipts, claim rows, the log chain, MMR proofs, recomputable C0 balances and ledger closure, `ScoreRow` recomputation | the trusted scope manifest, the pinned `forl.receipt.v1` schema and the published log-checkpoint keys (single home; §64.8 cites it) | verify human authority or FA ledger law |
| signer verifier (at M1 `forl-warrant`'s FD-21 public verification, BD-081; hosted in `forl-warrantd` from M2, BD-223; one implementation; public keys only) | `HumanAuthorityToken`, `DelegationGrant`, `Ratification` chains | Z-SIGNER public keys | mint, or hold a secret |
| `fa-verify` (FA, pinned same-rev) | `.fab` bundles and FA reports | FA's anchored checkpoint keys | see FORL internals |

All three share frozen malformed and honest test vectors (INT-cc3-19).

### 63.5 `forl-verify`: scope and dependencies (FE-11)

```rust
pub struct TrustedScope {                      // supplied out of band; the bundle cannot widen it
    log: LogId, first_seq: u64, last_seq: u64, expected_events: Digest32,
    initial_state: Digest32, close_witnesses: Vec<CloseWitness>, checkpoint_keys: Vec<PublicKeyRef>,
}
```

- **Checks.**
  1. The chain from `first_seq` to `last_seq` is complete and in order.
  2. The event set digest matches.
  3. The initial state matches.
  4. Every period close recomputes in C0: element and species closure, double entry, and `ScoreRow` from logged
     closes.
  5. Checkpoint signatures verify.
  6. FA bundle digests are handed to `fa-verify`.
- A gap, an extra record or a mismatch refuses with 607.
- **Liveness before it claims completeness.** Each check is tested on an omitted record, a fake record and a
  harmless change. The first two must refuse and the harmless change must pass.
- **Dependencies, named.**
  - std;
  - `forl-types`' `verify-core` subset (canonical codec, `Digest32`);
  - `fs-blake3` for hashing, cross-checked against the official BLAKE3 test vectors and differentially against an
    independent implementation in `forl-conformance` (dev only) [U for vector provenance];
  - the FD-21 signature crate.

  There is no asupersync, no solver and no network. The budget is ≤ 12 kLOC.

### 63.6 Seal custody

- **DESIGN (single home for `block_key`, `ArenaSecret` and mining's `SealKey::mint` audit: §40.2).** `forl-truth`
  reuses mining's type privacy and compile-fail tests (`fmine-gen/src/seal.rs:9-20, 79-131`) and gives seed-bearing types
  no `Debug` impl at all (§24.2, §40.2; a `compile_fail` test checks it; RR4 §6's redacting `Debug` is not used) while
  replacing key derivation with §40.2's server-secret `block_key` inside `forl-arena`'s
  `ScenarioVaultRegion` (§58.4). No API returns a `seed_root`; `DesignId` hashes the manifest without seed commitments (the newtype lives in S0 `forl-types`, BD-029, because §25.7 `WorldIndex` carries it; BD-140 imports it and owns the hash),
  and fresh disjoint confirmation block commitments enter `BatteryId` (FE-05).
  - `forl-truth` reverse dependencies are only observe, world, arena and T (INV-OWN-03). Compile-fail tests cover
    whatif, surface and plannermodel.
  - FE-02 adds **hidden-state twin-history tests**: two worlds that differ only in sealed state must produce
    byte-identical actor-visible histories across the RPC projection until an observation legitimately reveals the
    difference.
- **Leak response** (GATE-SP-05). Every leaderboard result from the affected worlds is void. The battery is retired
  and a new one minted (INV-GYM-07).
- **Owner default** (OPEN-OWN-12): a private board, the confirmation seed root held server-side, a public dev lane only.

### 63.7 Rights are sets, not a lattice (FE-09, FE-23)

**One rights type (R1-agy_1-25).** Part IX declares no rights struct of its own. Security code uses `RightsLabel`
(`tenants`, `walls`, `licences`, plus the `sources` field Part VII adds), whose struct has one home in §28.10 (lead
ruling: canonical home Part IV; the type lives in `forl-types`, S0, and holds reference ids only), and
`LicenceObligation`, whose full records, catalogue and single home are in `forl-src` (§49.3). The obligation-aware
`derive` and `publishable_public` are `forl-src`'s extension trait `RightsOps` (§49.3); K-layer crates carry the label
and use only its catalogue-free `union`. The FE-23 classes `TierCInternalCalibrationOnly` and
`ReferenceOnlyNoDerivedFit` are `LicenceTier` values there; in a label they appear as obligations (`NoFit`,
`NoRawRedistribution`, `NoDerivedRedistribution`).

- **Derivation is a monotone union** of walls, tenants and obligations. A derived value carries every obligation of
  every input.
- Release to a reader requires the reader to be in every wall and tenant set, and every obligation to be
  dischargeable for that use. Otherwise the refusal is 301, 508 or 509.
- Tests follow mining PO-SEC-1: the same query with and without walled data must be indistinguishable to an outside
  principal, counts and absence included.
- EIA-derived factors stay internal (DR-08). F7r (EIA-878/888, `SRC:EIA-17`) stays Internal pending
  OPEN-OWN-04's own-survey metadata ruling (LQ-R2G-3). Tier-A-only promotion is scoped to EIA-derived market factors and M1
  market acceptance (FE-09 as ruled by the lead); other public promotion follows DR-X1-17 (§49.3).
- Audit visibility is a right: the full `AuditReceipt` is readable only with inspection scope; callers get the
  `CallerProjection` (§44.11; EDR GA-21).

### 63.8 Runtime mitigations, secrets and supply chain

| Item | Rule | Basis |
|---|---|---|
| Macaroon caveats | first-party or protected third-party caveats only (`add_protected_third_party_caveat`); legacy third-party caveats can be stripped | RR4 §2.3 (c) |
| Spawn-authorization keys | not a security boundary (checked only by `create_task_with_auth`) | RR4 §2.3 |
| `ChildRegion<Caps>` | fixed in 0.6.0; keep `check-caps` | RR4 §2.3 (a) |
| IO without capability | denied at run time (`[ASUP-E009]`, `src/cx/io_gate.rs`) | FACT |
| ATP between hosts | only if archives move between hosts; QUIC only, never plaintext TCP | RR4 §2.3 (d) |

**Secrets inventory.**
- signer private keys (Z-SIGNER only);
- `ArenaSecret` and confirmation seed roots (vault);
- log-checkpoint signing keys;
- optional fsqlite page keys;
- Tier-B fetch tokens (environment-injected at run time);
- MCP transport credentials.

Secrets never enter logs, CAS, receipts, `Debug` output or error text. They are zeroized on drop [U crate], and a
golden scan enforces INV-STORE-03.

**Supply chain.**
- A closed allow-list with a reason per crate. `deny.toml` plus `check-deps` inverts `cargo tree`.
- One package id per foundation crate.
- Reproducible release builds with an SBOM. The release-signing key is separate from every human-root key (mining
  §31.5 uses minisign; FORL's tool is chosen with OPEN-OWN-19).
- Pure-Rust fuzzed decoders.
- **Licence.** The verified suite repositories carry the MIT licence with the OpenAI/Anthropic rider (§58.2).
  OPEN-OWN-05 routes hosted `forl-mcp` access and FORL distribution terms to counsel. Internal evaluation is the default.

### 63.9 Gates, failure modes and phases

| ID | Statement | Phase |
|---|---|---|
| G-WAR-01 | INV-WAR-1, -5 and -7 tests over the M0 workspace; INV-WAR-3 re-run at M1 (§60.4) | M0 |
| G-WAR-02 | Key-custody proof (non-durable dev keys); mint needs the presence step | M0 |
| G-SEC-01 | Three-verifier vectors pass; `forl-verify` omitted, fake and harmless liveness; token single-use race test under the lab (1,000 seeds); entropy arm: a production-profile runtime fitted with a planted `DetEntropy` refuses to mint confirmation blocks with 719, an `OsEntropy` runtime mints, and no seed root appears in any trace or metadata | M1 |
| G-SP-05 | Seal compile-fail tests; server-held secret; twin-history tests | M1 |
| G-SEC-02 | An independent penetration test of the deployment before any production site data is ingested (mining GATE-SEC-01 precedent) | before M2-PILOT |
| INV-SEC-01 | No agent-facing binary links `forl-signer` (= INV-WAR-7) | `check-deps` |
| INV-SEC-02 | No verifier holds a secret | process manifest + `check-deps` |
| OPEN-SEC-01 | Release-signing tool | default: none shipped until OPEN-OWN-19 is ruled |
| OPEN-SEC-02 | Entropy for `ArenaSecret`, seed roots and nonces | **DESIGN (resolved by evidence, R2):** asupersync 0.7.0's `OsEntropy` through `Cx::random_bytes` in `ScenarioVaultRegion` (§58.2, §58.4); `getrandom` is already in the closure through the admitted pin, so no crate is admitted. Any proposal for an independent entropy crate requires its own ADR; the M1 slice uses the existing admitted pin |

**Failure modes.**
- A dev key reaches a durable record. Detection: key-class tag check at append in forl-store (304
  `key_class_not_durable`); INC0.
- A token is replayed. Detection: the atomic use record gives 303.
- A seed root is logged. Detection: INV-STORE-03.
- Wall inference through counts. Detection: the PO-SEC-1-style differential.
- A sibling crate changes under a pin. Detection: 901 (checksum).

**Phases.**
- M0: G-WAR-01/02 slices and the rights types.
- M1: `forl-verify`, G-SEC-01 and the seals.
- M2: the signer ceremony, the dormant `forl-warrantd`, confirmation seeds and G-SEC-02 before a pilot.
- M5: CD3 adapters, only by owner ruling (OPEN-OWN-01, OPEN-OWN-13).

```text
DRAFTER NOTES (D12, Part IX)

Contradictions and how they were settled
1. FE-17 vs meta/R1/B3 on Clarabel: meta OPEN-OWN-17 default admitted Clarabel at M0 Commit 1; B3 built LP and the
   reconciliation/MPC QP on it. FE-17 wins: no production link until ruled; fsci-opt and fmine-lp carry LP. Consequence
   (OPEN-NUM-01): no admitted suite QP (C021 PART), so inequality-active reconciliation waits; RCN0 parity and recon
   QP are exposed to the owner ruling. fmine-lp is "conformance only" in INT-cc3-13 but a fallback in FE-17: kept as
   a by-rev feature `pdlp` in forl-opt plus the conformance trial.
2. G-RESOLVE/FS: FS HEAD moved to 819d36bd96; candidate pin f2cc89fb85 kept; the admitted rev is bound at
   G-SUB-RESOLVE (FE-08). FE-30 count (57 FS crates on fs-qty) taken from the spine, not re-counted.
3. fs-thermochem is one-host (kitchen_claims.rs:79). With FE-08's weakest-link rule, G-SP-08's "identical C1
   trajectories on one ISA ... two machines" cannot hold for thermo-bearing worlds; §61.5 makes paired thermo
   seasons one-host. D6/D8/D13 should word G-SP-08 and leaderboard replay accordingly.
4. R1 §3.5 puts lookahead at 510 (5xx, exit 3), departing mining (1xx). Not renumbered (spine §10); kept as a listed
   exception.
5. G-WAR-01 at M0 lists INV-WAR-3 (gym types), but forl-gym-contract is M1: G-WAR-01 is staged, INV-WAR-3 arm at M1
   (FE-03 "no gate before its slice").
6. R1 §1.2 "forl-vv deps: all (dev)" replaced by phase feature sets vv-m0..vv-m6 (FE-02 finite dev edges).
7. K-tier order in §60.2 is mine (R1 gives none); it follows R1's edges (ledger→tankage puts ledger at K3).

Lead rulings applied
- fmine-recon lift pin moves to a99a6eccb5 (FD-15; supersedes R1 ADR-011 and ADJ 7ccdef62). Verified by git ls-tree:
  bias.rs, identifiability.rs, certificate.rs present at a99a6ecc, absent at 7ccdef62.
- D11's UA-FORL-20..27 bound to FD-03/05/06 (§59.3, §59.5). D5's `hse` module in forl-events noted in §60.3.
- G-SUB-OPT at M1 on fsci-opt/fmine-lp; re-run at Clarabel admission and at M3 dual-simplex (§61.6).

Settlements requested by FE-06
- 811 vs 510/708: 811 becomes an alias of 510 (subcase `rule_edition`), like 708 (subcase `gym_read`); one law,
  one code, one exit (3), typed subcases carry the different fix. Never reissued.
- 604→715: 715 canonical (study law, exit 3); 604 alias, never reissued. An unpaired comparison is a study-law
  refusal, not a verification failure (exit 8 would conflate it with tamper).
- 507 retired (FE-04). 503 left unassigned (mining: sibling_unavailable).
- FE-06 identifiability code: 205 (2xx evidence, D6's proposal), not 104 and not a 1xx law.
- `FORL_CATALOGUE_CHANGED`: 915 (D11), distinct from 502 stale_anchor, 505 digest and 506 missing.

New IDs minted (all proposals for the lead)
- Refusals: 919 job_budget_undeclared; 931–934 OPT; 935 opt_backend_not_admitted and 411 stop_work_active (rows added in
  the R1 sweep, lead rulings); 941–944 DAE/event order; 951–957 FA bridge; keys named for
  D2's 207 (uu_term_inadmissible). Other parts' proposals are folded in with the mapping table in §60.9:
  D2 113/207/208 kept; D5 113→116, 114→209 (exit 7→3), 409/410 kept; D6 113→210, 114/115 kept, 116→211,
  201/205 kept; D7 813 kept, 811→alias of 510; D11 915–918 and 921–926 kept. My draft's 113→205 and 513→915.
  The lead patches 05_partIII_c.md (113→116, 114→209) and 06_partIII_d.md (113→210, 116→211).
- INV-QTY-01..08, INV-TIME-01..06, INV-RT-01..05, INV-STORE-01..04, INV-SEC-01..02.
- G-QTY-01, G-TIME-01, G-RT-01, G-WS-01, G-NUM-01, G-STORE-01, G-SEC-01, G-SEC-02.
- KILL-RT-01, KILL-STORE-01. OPEN-QTY-01..03, OPEN-TIME-01, OPEN-SUITE-01, OPEN-NUM-01..03, OPEN-SEC-01..02.
- FD-18..FD-21. Fallback F-TOOL (named like F-SPD). GB-NUM-1. Worked examples W-QTY-1..5, W-TIME-1.
- Lints L-1..L-10 (FORL's own numbering, mining-style). FixKind and RefusalRow schema fields.
- Features: warrant `invariants`/`full`, signer `custody-proof`/`ceremony`, mcp `minimal`/`full`, emissions
  `co2-so2`, matdb `assay`, warrantd `etrm-file`/`nomination-file`/`lims-req`/`cmms-req`, world `emissions`
  (plain M1 edge) and `workforce` (M4), opt `clarabel`/`pdlp`, vv `vv-m0..m6`.
- Budgets: forl-emissions 6–10 kLOC and forl-workforce 5–8 kLOC are my proposals (ADR-023 gives none).

Departures and assumptions for other drafters
- forl-emissions deps (stream, qty, claim, basis, unitops) and no rulebook→emissions edge; world joins them (D4 §19,
  D7 §30). forl-workforce deps (types, qty, claim, clock, registry, runtime); world feature at M4 (D5 §23).
- M0-FORECAST registrations live in forl-claim + forl-store via forl-cli; forl-calib scores from M1 (D2 §10, D14).
- PriorityClass ordering is OPEN-TIME-01 (D6 §25 owns the trace test); 944 is the fail-closed refusal.
- §61.4 step 2 (bound correction with finite column bounds) is a standard rigorous-LP-bound construction; its
  literature attribution is [U] and omitted.
- Derived numbers: W-QTY-1..4 and the H-overflow figure (7.19 yr at 12.8 wt% H, 870 kg/m³; FE-31 gives ~7.24).
- Unverified: API MPMS clause numbers, RIN equivalence values, GHGRP HHV rule, WebAuthn-class ceremony, the zeroize
  crate, BLAKE3 vector provenance. (The entropy source is verified: §58.2.)

Verified sibling code (read-only, this session)
- asupersync v0.7.0 = d6364ac476 (budget.rs:177; cap.rs:85; cx.rs:1573/2686/2949/3287/3856; scoped_cpu.rs:173/339;
  builder.rs:5242/5266; cancel.rs:264-287; io_gate.rs; lab/runtime.rs; lab/config.rs; Cargo.toml:336 sqlite feature).
- frankensim f2cc89fb85 (fs-qty lib.rs:20, :245; chemistry.rs:90/473/605/830/885; kitchen_claims.rs:79;
  fs-matdb pack.rs:718; fs-matdb-store lib.rs:1198/1215; fs-math lib.rs, det.rs; fs-ivl lib.rs).
- fastmcp 83e9186372 (Cargo.toml:44; context.rs:1713-1715); frankensqlite 9433883bb3 (Cargo.toml:216; Cargo.lock;
  README 1526/1779/3112); FA 47a8b993e9 (Cargo.toml:64; units.toml; external_subledger.rs:38-40); frankenscipy
  f2545c6b0f (linprog.rs:39; lib.rs:1798; Cargo.toml deps); fnx 16d42659c9 (fnx-runtime Cargo.toml:11,19;
  network_simplex_int.rs:799); mining a99a6eccb5 (7ccdef62 exists; refusals.toml exits 501/502/505/506).

Cross-references assumed
- §14 (StreamState columns), §19 (emissions), §23 (workforce), §25 (clock), §26 (Slate, solvers), §31 (FA bridge),
  §40 (arena seals), §44–§45 (Warrant), §47 (walls), §49 (archive), §55 (thermo bridge), §64–§66 (gates), §70 (phases).
- Line count exceeds the 800 target; the crate and refusal tables account for most of the excess.
```
