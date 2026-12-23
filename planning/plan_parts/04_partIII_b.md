## 16. Pipestill I: desalting, atmospheric and vacuum distillation, gas plant

Pipestill is the plant-physics codename (spine §5). It owns five crates: `forl-unitops` (layer K, created at M1; the
`UnitKernel` trait and one kernel family per `UnitKind`, 25–40 kLOC; R1 §1.2), `forl-flowsheet` (K, M1; unit graph,
headers, recycles, tear sets, sequential-modular solve on `fsci-integrate`/`fsci-opt`/`fsci-sparse@f2545c6b0` and
`fnx@16d42659c`), `forl-thermo-bridge` (K, M1; the sole importer of `fs_thermochem` at the admitted stack-lock FS revision, §53.1; R1's prose pin `f2cc89fb85`
predates two PR solver fixes; §55),
`forl-integrity` (K, M4; §21) and `forl-emissions` (K, first slice M1 for CO₂ and SO₂; ADR-023; §19). §13 defines the
ladder and calibrate-down; §14 defines the basis and the C0 ledger. §16–§19 apply them unit by unit. §16.2 is the
contract every family in §16–§19 shares; the family subsections give only what differs.

A refinery separates crude oil by boiling range, converts heavy molecules into lighter and more valuable ones,
removes sulfur and nitrogen with hydrogen, and recovers the sulfur and energy that come out. "Pipestill" is the old
refiners' word for the crude unit; here it names the whole physical plant.

### 16.1 Verdict table

| Item | Decision | Label | Basis |
|---|---|---|---|
| Unit physics | Ledger-up: every kernel closes every element exactly at every step; defined species change only by Nξ with A·N = 0; mass is derived; `IdealVol60` is not conserved; energy on one `EnthalpyReference` with a plant-wide cycle check (§19.11) | **DESIGN**, invariant | ADR-026; FE-01; FE-35; DR-X4-4, DR-X4-8; EDR PH-03, PH-05 |
| M1 truth set | L1 `Estimated` cards with seeded θ* for CDU/VDU (with desalter and saturates gas plant), FCC (with unsaturates gas plant), hydrotreaters, reformer, coker, SMR/PSA, amine, SWS, SRU/TGTU, fuel gas, H₂, steam, flare, cooling water, wastewater | **DESIGN** | meta PQ-1; FE-28; B1 rung map (INT-8) |
| Disclosed L0 truth | Isom, alky, hydrocracker, visbreaker, SDA, lubes, asphalt (meta's seven) plus polymerization (§17.11): vectors plus element closure, θ* parameter offsets only (no model-form gap), each through T-SP-GAP and `IdentCert`; no model-form credit; label `parameter_gap_only` | **DESIGN** | DR-X4-1; DR-X4-15; INT-7 |
| Planner model | L0 cut tables, vectors and delta-base fitted at θ_nom or from stale state, never at θ* | **DESIGN**, invariant | INV-SP-12; `forl-plannermodel` |
| L2 | Engineer mode and finalists; never in a scored M1 loop | **DESIGN** | B1; ADR-019 |
| L3 | Offline calibration and truth-stress (M6); promoted per unit only by BET-19 | **DESIGN**, gated lane | ADR-019; C054 (VER) |
| Thermo in the loop | M1 L1 kernels use correlation K-values and split cards, not EOS flashes; PR76 via the bridge only at L2 | **DESIGN**; OPEN-PS-03 | DR-X2-9; DR-X4-13; OPEN-R1-12 |
| Speed | Planning budget 100 hourly refinery-years per core-hour; G-SP-03a's ≥ 300 is held, not waived | **TARGET** | FE-03; BET-02; DR-X4-12 |
| CDU/VDU fractionation | Fractionation-index (FI) split on 5 °C bins, pumparound heat balance, preheat fouling | **DESIGN**; rung label OPEN-PS-02 | B1; RR6 §3.4 |
| Desalter | L1 salt/water split card; no sourced model exists; desalter levers unscored at M1 | **DESIGN [U]**; OPEN-PS-07 | RR6 has no desalter model |
| Gas plants | Kremser absorbers and Fenske–Underwood–Gilliland (FUG) columns (`UnitKind::GasPlant`, composed structurally with CDU and FCC) | **DESIGN**; OPEN-PS-01 ruled | RR6 §3.5 |
| Value | No improvement claimed until a powered, foil-qualified battery measures it | **DESIGN**, invariant | ADR-021; C064 (HYP) |

### 16.2 The unit contract shared by §16–§19

**16.2.1 Identity.** **DESIGN.** `UnitKind` has 25 variants (R1 §4.4's 22 plus `Desalter`, `GasPlant`, `Poly` per lead
ruling on OPEN-PS-01, matching §60.3; R3-agy_1-11): `Cdu Vdu Desalter GasPlant Fcc Hcu Ht Reformer Isom Alky Poly
Coker Visb Sda Smr Psa Sru Tgtu Amine Sws Lube AsphaltBlow Tank Header Flare`. A unit instance is `UnitId` =
`<site_uid>/<KIND>-<n>` (for example `SITE-000227/FCC-1`); `UnitId`, `UnitCardId`, `Rung` and `PassportId` are S0
types in forl-types (§60.3), and forl-unitops keeps their grammar check (902 on failure) and registry rows. A model
card is `UnitCardId` = `card:<kind>:<rung>:<name>@<semver>` plus a `Digest32` (for example
`card:fcc:l1:four-lump@3.0.0`). Services and header types ride as typed tags, not new kinds: `Ht(HtService::{Naphtha,
FccGasoline, Kero, Diesel, Vgo, Resid})`, `Lube(LubeService::{Extraction, SolventDewax, HydroDewax, Hydrofinish})`,
`Header(HeaderKind::{H2, FuelGas, SteamHp, SteamMp, SteamLp, Bfw, Condensate, CoolingWater, Power, Wastewater})`. In
flowsheets, `Desalter` and `GasPlant` instances (§16.3, §16.7) still compose structurally with their parent CDU/FCC
units while carrying first-class `UnitKind` identities for passports and rung admission.

**16.2.2 Kernel.** B1's trait, adapted to ADR-024 (`SimTimeNs`) and to the layer rule (K crates take no clock, RNG or
IO). Seeded draws (θ*, disturbances, lot deviations) are made in `forl-truth` (E) and arrive as arguments, so one
kernel serves truth, what-if and planner fitting (INV-PS-02).

```rust
pub trait UnitKernel: Send + Sync {
    const KIND: UnitKind;
    type Params: CardBacked;          // Claim-typed values, validity box, σ, provenance, colour
    type Slow: SlowState;             // activity, R_f, coke-on-cat, drum phase, amine strength, wall-loss slots
    fn rung(&self) -> Rung;           // L0 | L1 | L2 | L3
    fn ports(&self) -> &'static [PortSpec];
    fn envelope(&self) -> &OperatingEnvelope;      // nameplate / demonstrated / permit; IOWs; SOLs
    fn step(&self, k: &mut KernelCtx<'_>, inp: &UnitInputs<'_>, mv: &Setpoints, dist: &Disturbance,
            slow: &mut Self::Slow, out: &mut UnitOutputs) -> Result<StepReceipt, IntegrityFault>;
}
pub struct KernelCtx<'a> {
    pub now: SimTimeNs, pub dt: SimDurationNs,      // ADR-024; the duration type of §25.1; no RNG here (layer K)
    pub thermo: &'a dyn ThermoBridge,              // None-equivalent for correlation-only L1 cards
    pub budget: &'a mut KernelBudget,              // FORL-REF-903 on exhaustion
}
// defined in forl-stream (K1; §60.3 forl-stream row); UnitKernel::step (forl-unitops, K3) returns it, and the
// forl-balance closure audit (K2) reads it; Rung, PassportId, DeterminismClass and HostScope are S0 (forl-types)
pub struct StepReceipt {
    pub elem_residual: [i128; ELEM_W],            // must be exactly 0 (C0); else IntegrityFault (101–103) → exit 3 (§60.9 Law)
    pub energy: EnergyResidual,                    // C1, with band; > band → FORL-REF-103
    pub validity: ValidityOutcome,                 // Inside | DeclaredExtrapolation(Estimated) | Refused(106)
    pub iterations: u32, pub mv_clipped: Vec<MvClip>, pub envelope_breaches: Vec<PassportId>,
    pub rung: Rung, pub determinism: DeterminismClass, pub host_scope: HostScope,   // FE-08
}
```

A bad agent decision is never an `IntegrityFault`. It is an `ActionRefusal` (FORL-REF-110
`mv_outside_envelope_or_iow`, 111 `offsite_capacity_exceeded`, 402 `moc_required`) or a physical consequence the
kernel computes (off-spec product, flaring, trip, damage accrual). `IntegrityFault` means a FORL bug (B1 §6.7).

**16.2.3 Ports on the R1 basis.** Every port carries one `StreamState` (§14): element amounts in µmol (nmol for
traces) for each component of `tbp5c-v1` (180 bins of 5 °C from −50 to 850 °C atmospheric-equivalent temperature,
plus 23 defined species, H₂, H₂S, NH₃, H₂O, N₂, O₂, CO, CO₂, SO₂, C1, C2, C2=, C3, C3=, iC4, nC4, iC5, nC5, benzene,
toluene, MTBE, ethanol (separate slots) and elemental S, and 6 attributed lumps, C4=, C5=, C8 aromatics, coke, FAME and
RD, each carrying its own element amounts (FE-35; EDR PH-02; §14.3, §14.13); `IdealVol60` as an
extensive, non-conserved account (standard volume only through a shrinkage/VCF rule card, C033 PART); on crude- and
resid-bearing streams a `CompatAccount` carrying the volume-weighted S_BN·V, with I_N,max derived from `OriginVec` and
the grade cards and never volume-averaged (§15.6; RR6 §1.6); TAN carried as the `acid` account (µmol KOH-eq; FE-27);
sparse `traces` (Cl, HCl, Hg, As, Si, …) and whole-stream `salts`, both in **nmol** (§14.4, §14.8; ADR-026;
DR-X4-5); `OriginVec` with canonical n-ary merge and one truncation at τ (FE-01); and stream enthalpy (C1).
Properties are read through `prop:` keys with declared additivity (`prop:stream.sulfur_wt`, `prop:stream.ccr_wt`,
`prop:stream.asph_c7_wt`, `prop:stream.ron`, `prop:cut.tbp_c`; R1 §4.5). Thermo constants bind to (bin, carried SG),
not to a fixed bin molar mass: RD87 molar mass in one bin moves from 200.2 to 172.8 g/mol between SG 0.80 and 0.95
(+15.9%; X4, INT-3).

**16.2.4 Atom closure in a reacting kernel (quantize-and-close).** **DESIGN.** FE-01 requires closure across every
reaction's inputs and products. Every reacting kernel runs the same four steps:

1. Compute products in floating point (C1) as element fractions per product component and as reaction extents for
   the card's admitted reactions.
2. Fix each element's total from the inputs: H closes through H₂ make or consume, S through H₂S, N through NH₃, O
   through H₂O/CO/CO₂, C through the product slate. Defined species (H₂, H₂S, NH₃, H₂O, CO, CO₂, SO₂) change only by
   Nξ, with integer extents ξ quantized from step 1 and A·N = 0 verified independently (§13.3; FE-35; EDR PH-03),
   never by assigning leftover atoms to a named molecule. FCC coke, conversion, catalyst circulation and regenerator
   temperature come from one coupled solve (§17.3; EDR PH-21), and the gas and liquid yields are that solve's own,
   apportioned to the element totals without a later renormalization that changes selectivity (DR-X4-8 as amended). No kernel creates coke or CO₂ as carbon slack (INV-PS-05). Mechanistic coke comes only
   from a card that computes it: FCC heat-balance coke, coker product coke and reformer coke on catalyst (a holdup,
   burned in CCR regeneration or at the semi-regen cycle end; §13.3, §17.8, §19.6 `ReformerRegen`). Mechanistic CO
   and CO₂ leave hydroprocessing only through oxygenate decarboxylation and decarbonylation cards (M3 co-processing,
   §18.2). If a card models coke laydown on hydroprocessing catalyst, it is a holdup (§13.3), never a carbon sink; M1
   HT cards carry deactivation as activity only.
3. Apportion each element's integer total over pseudo-component and lump products by the exact rule of §14.13
   (canonical integer weights, checked `i128` quotients and remainders, stable `ComponentIx` ties; EDR PH-01), so
   Σ out = Σ in exactly. No species is a slack sink; the quantization error per component is below 1 µmol. A product
   written into species columns passes `RealizabilityCheck` (§14.13).
4. Check product H/C against the component's admissible band (FORL-REF-105 `attribute_inconsistency`).

DR-01/LC-1 measured the alternative: a mass-mg design accumulated +128,232 µg in mg bins over 10⁵ hydrodesulfurization
ticks, while element amounts closed to 0. The Rust 10⁵-step HT/SRU/FCC property test (OPEN-OWN-18; ADR-026) is
G-PS-01's first case. Cumulative ledgers are `i128`: a 200 kb/d site overflows `i64` hydrogen in about 7.24 years
(FE-31).

**16.2.5 Energy.** C1, toleranced, with an explicit `EnergyResidual` account on the one typed `EnthalpyReference` of
§55.3 (elements in their standard reference states, graphite for carbon; §13.3; EDR PH-04). Port enthalpies are
`TotalEnthalpy` (formation + sensible + residual), so latent heat is counted once (EDR PH-05; §16.4). Bin heats of
formation come from heating value; reactor heats from hydrogen consumption (hydroprocessing
about 40–60 kJ/mol H₂ for saturation; RR6 §2.5). **HYPOTHESIS H-SP-ENTH** (BET-SP-7): one ΔH_f set reproduces
published reaction heats within 15%. **OPEN**, fail-closed: each unit's internal algebraic heat balance is
authoritative, and plant energy KPIs carry the closure band. A per-unit band is not a plant-wide guarantee: §19.11's
cycle-consistency check composes every unit's card on one reference and one cumulative error budget, and rejects a
set of cards that each pass 15% but jointly let a closed loop create energy.

**16.2.6 Card fields.** Every card is data under `registries/` with this shape (R1 §4.4 fields plus the hooks the
unit families need):

```rust
pub struct UnitCard {
    pub id: UnitCardId, pub digest: Digest32, pub kind: UnitKind, pub service: Option<ServiceTag>, pub rung: Rung,
    pub ports: Vec<PortSpec>,                  // name, direction, phase hint, basis id (tbp5c-v1 | mths-n-v1)
    pub validity: ValidityBox,                 // ranges on feed props and MVs; outside → 106 or declared extrapolation
    pub params: Vec<CardParam>,                // Claim<Quantity>: value, unit, σ, provenance (RR6 §, [V]/[R]), colour
    pub slow: SlowStateSpec,                   // variables, initial-condition law, rate-law card refs
    pub passports: Vec<PassportTemplate>,      // instantiated per UnitId into ConstraintPassports
    pub observables: Vec<ObservableSpec>,      // tags, analyzers, lab tests the observation model can emit
    pub oracles: Vec<OracleId>,                // ORC-nn (alias O-nn) the card must pass; M1-subset flag
    pub ident: Option<IdentCert>,              // required for every perturbed parameter (DR-X4-15)
    pub thermo: Option<PropertyPackageRef>,    // None for correlation-only L1
    pub stoich: Option<StoichMatrix>,          // FE-35: admitted reactions; A·N = 0 proof recomputed by forl-verify (§14.13)
    pub energy_ref: EnthalpyReferenceId,       // the §55.3 reference its energy ports state (EDR PH-04)
    pub emission_hooks: Vec<EmissionHookId>,   // §19.6
    pub determinism: DeterminismClass,         // C0 ledger ops; C1 float kernels
    pub host_scope: HostScope,                 // OneHost until a measured cross-ISA comparison supports CrossIsa (forl-only math); OneHost if fs_thermochem is called
    pub licence: LicenceClass,                 // licensed standards are user-supplied hooks (OPEN-OWN-04)
}
```

Parameters tagged [R] in RR6 were recalled from memory and must be verified against primary sources before pinning
(E087; GATE-SP-02). Until two-source promotion (`G-VV-RGO-03`), an [R] parameter may centre a gym prior, stays
`Estimated` with a widened band, is never pinned as an oracle (B1 GATE-SP-02 fallback), and supports no realism claim
beyond the declared hindcasts (OPEN-OWN-20 default).

**16.2.7 Constraints, envelopes and passports.** Every bindable constraint is a `ConstraintPassport` from M1 (meta
PQ-7; IW-12):

```rust
// ConstraintPassport is canonical in forl-unitops, §42.4 (R1-agy_1-26): id "PP-<site>-<unit>-<name>" (e.g. the FCC
// air-blower maximum), origin (Physical | Contract | Permit | ModelAssumption), owner: SeatRole (UnitEngineer, Hse,
// Planner, Reliability, ...), value, evidence, verified_at, staleness_budget_ns, consumers (planner LP rows, APC limit
// sets, IOW checks) and dual: Option<DualRange> (degenerate, non-unique LP duals, E084: a range, never a point).
// GapCause and GapAttribution are canonical in forl-recon, §27.7.
```

Capacity has three envelopes per unit (B1 §6.7; C034 VER): nameplate, demonstrated and permit, on stream-day and
calendar-day bases. Each envelope also has a floor (DR-G G-02; `reviews/DR_GEMINI_REVIEW.md`): a minimum stable throughput
(distillation trays weep and lose separation below roughly 60–65% of design [U]), a minimum heater firing and, for
rotating equipment, a surge line. A floor is a `ConstraintPassport` with `origin: Physical`. Below it a unit's state is
`ShutDown` or `Unstable` (outputs off-spec until it is back above the floor), never a linear scale-down of the design
case, and leaving `ShutDown` costs a declared restart (`forl-events`, §21.8): an `Elicited` cost and duration band per
unit and per site (a cold restart of a major complex is reported at $15–40M [U]). So "run at minimum versus idle"
is a scored decision: with most short-run cash cost fixed, running at the floor while GAAP margin is negative is
rational whenever gross margin covers variable cost, and the gym must be able to see that. Planted fixture: a CDU
commanded to 40% of design is refused as `Unstable` with off-spec cuts, never solved at 40% yields. `what_binds` returns passports, not prose (meta PQ-7; FE-22 keeps it reachable while `ask` is off). Permit passports are constraints, never prices
(§19.6).

**16.2.8 Truth set, sealing and the gap.** The master table. "Credit" is model-form credit (DR-X4-1); disclosed-L0
units may carry θ* parameter offsets through T-SP-GAP and `IdentCert`, labelled `parameter_gap_only` (§16.1, §24.3).

| Family | Kind | Planner (L0) | M1 truth | L2 (engineer) | L3 (offline, M6) | Credit |
|---|---|---|---|---|---|---|
| Desalter | `Desalter` (composed with `Cdu`) | fixed removal | L1 split card [U] | — | — | no (OPEN-PS-07) |
| Crude unit | `Cdu` | cut table + swing cuts | L1 FI + pumparound balance + preheat fouling | inside-out + side strippers | inside-out, PR78 (UA-FORL-10) | yes |
| Vacuum unit | `Vdu` | cut table | L1 FI + wash-zone entrainment + wash-bed coking | inside-out | — | yes |
| Gas plants | `GasPlant` (composed with `Cdu`/`Fcc`) | fixed recoveries | L1 Kremser/FUG | rigorous column | — | via parent |
| FCC | `Fcc` | multi-base delta-base | L1 4-lump + heat/coke + activity + FOPDT | 5–6-lump riser PFR + regen CSTR | 10-lump + Kunii–Levenspiel; Model IV | yes |
| Hydrocracker | `Hcu` | delta-base at conversion | **L0 disclosed** | Stangeland lumps | Laxminarasimhan | no |
| Delayed coker | `Coker` | G&H CCR correlation | L1 Volk + drum DES | lumped kinetics | — | yes |
| Visbreaker | `Visb` | vector | **L0 disclosed** | — | — | no |
| SDA | `Sda` | vector | **L0 disclosed** | — | — | no |
| Reformer | `Reformer` | vectors at RON | L1 severity-indexed | Smith P/N/A on MTHS | Ancheyta C6–C11 | yes |
| Isom | `Isom` | vector | **L0 disclosed** | Gibbs | — | no |
| Alkylation | `Alky` | per-olefin vector | **L0 disclosed** | lumped kinetics | — | no |
| Polymerization | `Poly` (**DESIGN** 25-variant `UnitKind`, lead ruling; OPEN-PS-01) | vector [U] | **L0 disclosed** [U]; in no M1 archetype (§17.11) | — | — | no |
| Lubes | `Lube` | vector | **L0 disclosed** (L1 at M2′) | — | D2270 examples | no |
| Asphalt | `AsphaltBlow` | vector | **L0 disclosed** (L1 at M2′) | — | — | no |
| Hydrotreaters | `Ht(..)` | vectors | L1 nth-order on lumped S + WABT/EOR | two-lump LH + H₂S inhibition | Korsten–Hoffmann | yes |
| SMR / PSA | `Smr`, `Psa` | H₂/fuel vector | L1 equilibrium approach + PSA recovery | Xu–Froment PFR with η | 2-D tube + furnace | yes |
| Amine / SWS | `Amine`, `Sws` | splits | L1 loading balance / splits | Kent–Eisenberg / API SWEQ | e-NRTL | yes |
| SRU / TGTU | `Sru`, `Tgtu` | recovery | L1 stage curves | Gibbs with S_x | Cantera-checked Gibbs | yes |
| Fuel gas, H₂, steam, CW, WWT | `Header(..)` | fixed balances | L1 balances; IF97 always | IF97 | IF97 tables | yes |
| Flare | `Flare` | fixed | L1 header + combustion | — | — | yes |

Sources: meta PQ-1; FE-28; B1 M1 rung table; RR6 §4.14 and §13a; DR-X4-14 (reformer L2 = Smith on P/N/A lumps
projected from MTHS; HT L1 = lumped sulfur carrying `SRefractory`).

What is sealed, per unit, inside `forl-truth` (access only through observation channels; FORL-REF-314): θ*
(true parameters, drawn per world around θ_nom); the model-form draw where a family is randomized (planner delta-base
vs truth kinetics; coker G&H vs Volk; Grayson–Streed vs PR thermo; DR-X4 model-form source); slow-state
trajectories; crude-lot deviations from the assay; catalyst-lot activity; instrument bias and drift; hazard draws
(`forl-events`). The planner–plant gap has three seeded sources: parameter (θ* − θ_nom), model form and staleness.
Every perturbed parameter carries an `IdentCert` (joint Fisher rank per world plus pairwise; DR-X4-15), so no gap is
unlearnable noise. **TARGET T-SP-GAP:** monthly planner-vs-truth yield deviation per major product in 1–3 wt%, the
band tuned industrial models reach (RR6 §4.1, "±1–2 wt% after tuning", untuned 5–10 wt%); worlds outside it are
labelled stressed (BET-SP-4).

**16.2.9 Speed budget.** **TARGET, derived.** One hourly refinery-year is 8,760 plant steps. At the planning budget
of 100 refinery-years per core-hour a plant step gets 3,600 s / 876,000 = 4.11 ms; at G-SP-03a's 300, 1.37 ms.
With about 30 kernel instances plus headers per fuels archetype [U count] and up to three tear passes (amine loop,
TGTU recycle, H₂ recycle), a kernel gets about 45 µs at 100 and 15 µs at 300. B1's 2,124 figure is a kernel-only upper
bound and App. A's flash rows are void (DR-X4-10, DR-X4-12). Below 30, F-SPD fires as a scoped fallback (60-bin basis,
4-hourly ops step, precomputed FI logistic tables) and every claim that needs the original threshold stays unclaimed
(FE-03). The budget is why M1 L1 kernels make no EOS flash calls.

**16.2.10 Surrogates enter scored paths only after decision tests.** C127 (VER): calibrated-down surrogates must
recover known optima on decision-oriented benchmarks before they score; fit metrics are not enough (phantom optima
in the Dake–Bindlish–Rawlings RTO benchmark). Every L1 card fitted from L2/L3 runs (the delta-base pattern, §17.2)
passes G-PS-07 before it enters a scored battery.

### 16.3 Desalter

**What it does.** Crude arrives with brine (sodium, calcium and magnesium chlorides), water and solids (basic
sediment and water, BS&W). The desalter mixes crude with wash water, then separates the emulsion in an electrostatic
field. It protects exchangers and the crude unit's overhead metallurgy; poor desalting drives corrosion and fouling
(deep-research-result-chatgpt.md, unit table). **Decisions:** wash-water rate, demulsifier dose, mix-valve pressure
drop, caustic injection downstream, mud-wash timing, and whether an incompatible blend may be charged.

**Rungs.** L0: fixed salt-removal fraction. L1 (M1 truth): split card below. L2/L3: none sourced. **DESIGN [U]:** RR6
has no desalter model; every magnitude here except the efficiency range is [U].

**L1 kernel (DESIGN).** Salt removal ε_s = ε_max·(1 − e^{−k_w w})·φ(T)·ψ(ΔP_mix)·χ(m_c), clipped to [0, 0.99], where
w is the wash-water fraction, T the desalter temperature, ΔP_mix the mixing-valve drop and χ an emulsion penalty that
falls as the compatibility margin m_c = S_BN,mix / max I_N (§15) falls. ε_s applies to the declared aqueous salt
species of `SaltBlock` (NaCl, MgCl₂, CaCl₂ and the other whole-stream salts, §14.8), not to undifferentiated Cl.
Dissolved organic chloride (the per-pseudo-component `Cl(org)` trace) stays with the oil phase, including the oil
under-carry, because §14.8 keeps oil-soluble organic Cl apart from whole-stream inorganic chloride; applying ε_s to it
would remove 99% of an oil-soluble-chloride fixture merely by better desalting (R3-cod_1-27). A card that moves
organic chloride, or water-soluble material, independently must supply its own partition evidence [U; organic-chloride
assay methods such as ASTM D4929 are separately scoped, and their interference is not characterized in this plan's
sources]. Outputs: desalted crude (`SaltBlock` × (1 − ε_s); organic Cl unchanged; water carryover w_c); brine (water,
removed salts, oil-under-carry as an element-closed hydrocarbon fraction, with its organic Cl, to wastewater); water and
solids. G-PS-01 pairs matched inorganic and oil-soluble organic Cl feeds at the same salt-removal setting.
Downstream, chloride that reaches the furnace hydrolyses to HCl with
fraction h_j per salt, MgCl₂ > CaCl₂ ≫ NaCl (RR6 §7.2), reduced by caustic injection. NH₄Cl deposits in the overhead
where p_NH₃·p_HCl > K_p(T), ln K_p linear in 1/T with ΔH ≈ 176 kJ/mol (RR6 §7.2).

**Slow state:** interface level and emulsion layer [U]; mud accumulation [U]; grid trips are events. **Passports:**
desalted salt maximum (ModelAssumption, UnitEngineer); brine oil content (Permit via wastewater, Hse); grid voltage
envelope (Physical). **Magnitudes:** desalting efficiency 90–99% (RR6 §7.2); wash water 3–8 vol% of crude [U];
temperature 120–150 °C [U]. Paraffinic shale oil or condensate blended into heavy sour crude upsets desalters and
fouls preheat (RR6 §1.6). **Sealed:** true ε_max, k_w and the salt speciation of each crude lot. **Credit:** none at M1;
desalter levers become scoreable when a sourced card passes G-PS-03 (OPEN-PS-07).

### 16.4 Crude preheat train and furnace

**What it does.** Crude is heated against hot products and pumparounds (circulating side streams that remove heat
from the column) before the fired furnace. The preheat train recovers 60–70% of the crude unit's heat (RR6 §7.1).
Fouling cuts the compressed inlet temperature to the furnace (CIT) by 10–40 °C over months (RR6 §7.1), which costs
fuel and CO₂ and eventually throughput. **Decisions:** exchanger cleaning (DC-WO), bypasses, crude blend order
(compatibility), furnace firing.

**L1 kernel.** Exchanger groups j with UA_j(t) = A_j / (1/U_clean,j + R_f,j(t)), solved by ε–NTU per group in
network order. Fouling is the Ebert–Panchal threshold law (RR6 §7.1):

    dR_f/dt = α·Re^β·exp(−E / (R·T_film)) − γ·τ_w,    T_film ≈ T_b + 0.55 (T_w − T_b)

with two card options that fix the Reynolds exponent and add a Prandtl factor: Panchal et al. (1999),
α·Re^{−0.66}·Pr^{−0.33}·exp(−E / (R·T_film)) − γ·τ_w, and Polley et al. (2002),
α·Re^{−0.8}·Pr^{−0.33}·exp(−E / (R·T_w)) − γ·Re^{0.8}, which evaluates the exponential at the wall (T_w) and writes
removal as γ·Re^{0.8} (§21.5). The card declares its `FoulingForm`, with its exponents, in its digest; a card without
one is refused at load (902). [U: RR6 §7.1 prints Re^{−0.8}·Pr^{−0.33} for both options, which the lead note marks
wrong for Panchal; the review it cites (Wilson, Ishiyama and Polley 2017, Table A1) gives Re^{−0.66}·Pr^{−0.33} and
T_film for Polley. The Polley card follows the lead integration note (Polley 2002 is Re^{−0.8} at wall temperature);
the review's reading is recorded and changes no card. Each card fixes its exponents from the paper it implements.]
**DESIGN:** α is multiplied by a compatibility factor h(m_c) that rises as the margin m_c falls, so a bad blend fouls
faster.

**Fouling is a nonnegative state (DESIGN; EDR PH-22).** The Ebert–Panchal expression is a net rate, and below the
threshold it is negative, but resistance cannot fall below its clean reference. R_f is integrated as a projected
state: dR_f/dt equals the rate when R_f > R_f,clean, and max(rate, 0) when R_f = R_f,clean (complementarity at the
floor), where R_f,clean is 0 or a calibrated clean-reference floor on the card. A clean exchanger operated below the
threshold indefinitely stays at R_f,clean. Cleaning is an explicit transition that sets R_f to the card's
post-cleaning residual (its effectiveness is sealed truth); a bundle replacement resets R_f and the exchanger's
mechanism states (§21.6); nothing else lowers R_f. TOY (DER): an unprojected explicit step at a net rate of
−1 × 10⁻⁵ m²K/W per day from a clean bundle reaches −0.001 m²K/W after 100 days, a negative resistance that would
raise UA above clean; the projected law holds it at 0.

**Furnace duty (DESIGN; EDR PH-05).** Q = F·(h_tot(T_out, P_out) − h_tot(CIT)), where h_tot is the `TotalEnthalpy` of
§13.3 and the outlet value already includes the latent heat of the fraction vaporized at the outlet. The equivalent
split form is Q = F·c̄_p·ΔT + F·v·λ̄ with a sensible-only enthalpy. The two forms are never combined, because
"h(T_out) − h(CIT) plus vaporization" counts the latent heat twice whenever h is a total enthalpy. TOY (DER):
F = 1 kg/s, c̄_p = 2.5 kJ/(kg·K), ΔT = 100 K, a vaporized fraction v = 0.4 and λ̄ = 300 kJ/kg give 250 kW sensible and
120 kW latent, 370 kW in all; adding the latent term to a total-enthalpy difference reports 490 kW, 32.4% too high.
Fuel = Q / η_furnace; flue gas to `forl-emissions` (§19.6).
**Slow state:** R_f per exchanger group; furnace tube coke (tube-metal temperature rise) [U]. **Passports:** furnace
duty and tube-metal temperature maxima (Physical); furnace outlet temperature maximum (cracking onset, Physical).
**Oracle:** O-38 (Ebert–Panchal threshold root and sign), extended with the projected-floor case: a clean exchanger
held below threshold for 10 simulated years reports R_f = R_f,clean exactly (EDR PH-22). **Sealed:** α, E, γ per
exchanger; true cleaning effectiveness.

### 16.5 Atmospheric column (crude distillation unit, CDU)

**What it does.** Splits crude by boiling range into light ends, naphtha, kerosene, diesel, atmospheric gas oil (AGO)
and atmospheric residue, with three to four side strippers and two to three pumparounds (RR6 §3.1). **Decisions:**
furnace outlet temperature, draw rates (cut points), pumparound duties, stripping steam, top temperature, swing-cut
routing (a swing cut is a boiling slice the planner may send to either neighbouring product).

**Rungs.** L0 (planner): fixed cut yields per crude with swing cuts, or improved swing cuts (Menezes, Kelly and
Grossmann 2013; RR6 §3.4). L1 (M1 truth): FI split on bins below. L2: inside-out column (Boston–Sullivan; Russell 1983)
with side strippers on the bridge's PR76 package. L3: inside-out with PR78 once UA-FORL-10 lands.

**L1 kernel (FI split on 5 °C bins).** Each draw boundary k splits component i with (Geddes 1958; Alattas 2011;
RR6 §3.4):

    ln(d_i / b_i) = FI_k · ln α_i,k + c_k,    α_i,k = P^sat_i(T_k) / P^sat_ref,k(T_k)
    r_i,k = d_i / (d_i + b_i) = 1 / (1 + exp(−(FI_k·ln α_i,k + c_k)))

P^sat_i comes from bin boiling point and carried SG (Maxwell–Bonnell, O-06; or Lee–Kesler, card choice). For a draw
rate D_k (an MV or by difference) on the declared draw-rate basis, let F = Σ_i f_i. After the request is validated
against the envelope, the endpoints are routed without a root search (R5-cod_1-08): D_k = 0 sends all feed to
bottoms and D_k = F > 0 sends all feed to the draw, with exact account transfers, and F = 0 with a zero request gives
two zero outputs. D_k outside [0, F] is infeasible (110). The reason: for positive feed and finite c_k the logistic
split lies strictly between 0 and F, so an endpoint has no finite root (TOY, DER: two bins of one unit each with
offsets ±1 leave a residual of 6.36×10⁻⁹ even at c_k = ±20). For 0 < D_k < F the kernel brackets and solves
Σ_i r_i,k f_i = D_k for c_k. The left side is monotone in c_k, so a bracketed Newton–bisection hybrid converges to the
card's registered mass-rate residual within a bounded budget of ≤ 40 iterations (FORL-REF-107 only on budget
exhaustion). Interior splits apportion each bin's accounts by §14.11's bounded hierarchical split, so the column
closes per bin and no sub-account bound breaks. Free water goes to the overhead boot by a separate split card
(free-water L1 below ~200 °C; RR6 §2).

The pumparound lever. **DESIGN.** Internal reflux above pumparound p falls as its duty rises:
L_k = L_k^0 − Q_PA,p / λ_k, with λ_k from bin latent heats. Fractionation quality follows a monotone saturating card
curve FI_k = FI_k^max·(1 − exp(−κ_k L_k / D_k)), fitted from L2 runs. **Domain (DESIGN; EDR PH-20).** Before any
solve, the kernel checks L_k ≥ 0: a pumparound duty with Q_PA,p > L_k^0·λ_k would remove more heat than the internal
reflux can carry, and the request is infeasible (110), never a negative flow passed into the FI curve. The curve is
evaluated only for 0 < D_k < F; the endpoints use the exact routing above and never divide by D_k = 0. Tolerances are
dimensional: the mass-rate residual is registered on the card in the draw-rate unit, and an infeasible request (110)
is kept distinct from budget exhaustion (107) and work-cap exhaustion (903). This adds to the R5-cod_1-08 endpoint
rules above, which already route D_k = 0 and D_k = F exactly. For the curve's shape, Packie 1941 and Watkins 1979 give the
same gap-versus-reflux form (RR6 §3.4). Heat recovered to crude raises CIT: ΔCIT = Σ_p ε_p Q_PA,p / (F_crude c_p). More
pumparound duty saves furnace fuel and CO₂ and costs fractionation: wider overlaps, product giveaway, downgrades
(RR6 §3.1). Gap and overlap are computed on ASTM D86 as T5(heavier) − T95(lighter) after the API TBP↔D86 transform
(O-05).

Flash zone and overflash: vapour leaving the flash zone must cover the side draws plus overflash,
V_fz ≥ Σ_k D_k + OF·F with OF = 2–5 vol% (RR6 §3.1); the furnace outlet temperature needed comes from an equilibrium
flash vaporization card on the feed bins. The atmospheric flash zone runs about 340–370 °C (RR6 §3.1) because the
residue cracks above it. Side strippers are second FI splits on each side product with a stripping factor set by steam
rate; stripping steam leaves as sour water to SWS (§18.6).

**Ports.** In: desalted crude (`StreamState`), stripping steam. Out: off-gas to the gas plant, unstabilized naphtha,
kerosene, diesel, AGO, atmospheric residue, sour water; furnace flue gas. **Slow state:** preheat R_f (§16.4);
overhead corrosion and fouling slots (IW-01, scored M4). **Passports:** furnace outlet temperature maximum (Physical);
overflash minimum (ModelAssumption); top temperature ≥ water dew point plus margin [U] (Physical, salt deposition);
overhead condenser duty (Physical, depends on cooling-water temperature, §19.4); product specifications (Contract,
via §20). **Card:** `card:cdu:l1:fi-split@1.0.0`; params FI_k^max, κ_k, ε_p, EFV curve; validity box on crude API,
light-ends content and draw ratios. **Oracles:** O-05, O-06, O-16 (Rachford–Rice), O-17 (FUG, for strippers).
**Dynamics:** side-draw composition first-order-plus-dead-time (FOPDT) τ 20–90 min, dead time 5–20 min; furnace outlet
T τ 2–10 min (RR6 §6.1). The zero-order-hold update y_{k+1} = a·y_k + K(1 − a)·u_{k−d}, a = e^{−Δt/τ}, is exact
only when the dead time θ is an integer number of steps; d = ⌈θ/Δt⌉ otherwise delays the response by up to a step
(R3-cod_1-24). The kernel therefore keeps timestamped setpoints, splits each integration interval at the delayed
setpoint edges (t_edge = t_set + θ), and applies y_new = e^{−h/τ}·y_old + K·(1 − e^{−h/τ})·u on each constant-input
subinterval h. With Δt = 60 min, θ = 20 min and τ = 30 min, a unit step reaches 1 − e^{−40/30} = 0.7364 of gain at the
first sample, where the ceiling form gives 0 (DER). G-SP-06 verifies that response. **Sealed:** FI_k^max, κ_k and
the EFV curve per world; model form (planner swing cuts vs truth FI).
**Credit:** yes.

### 16.6 Vacuum unit (VDU)

**What it does.** Distils atmospheric residue under vacuum so the heavy gas oils boil below their cracking temperature
(deep-research-result-chatgpt.md, unit table). Products: light and heavy vacuum gas oil (LVGO, HVGO) to the FCC or
hydrocracker, slop wax (overflash), vacuum residue (VR) to coker, visbreaker, SDA, asphalt or fuel oil. Wet units use
stripping steam; dry units do not. **Decisions:** vacuum furnace outlet temperature and flash-zone pressure ("cut
depth"), wash-oil rate, stripping steam, ejector steam.

**L1 kernel.** FI splits as §16.5, plus wash-zone entrainment. **DESIGN:** the entrained fraction of flash-zone liquid
reaching HVGO is e = e_0·exp(−κ_w (q_wash − q_min)) for q_wash ≥ q_min. That share of the flash-zone liquid moves
as a **full conservative stream draw** from VR to HVGO: every element, species, trace and sub-account column, so the
carrier hydrocarbons, sulfur and nitrogen move with the metals and CCR, and HVGO Ni, V and Conradson carbon (CCR)
concentrations are derived from the mixed mass (R3-cod_1-22). Moving metals alone would keep the metal ledger but
misstate FCC feed and conversion. TOY: 100 t/d clean HVGO plus 1% of a 1,000 t/d VR at 100 ppmw Ni moves 10 t/d of
liquid and 1 kg/d Ni, giving 9.09 ppmw Ni in 110 t/d (DER). The law above excludes q_wash < q_min, the regime the
wash-bed coking state uses: there, only a card with a qualified entrainment law for that regime is accepted, and
otherwise the step refuses 106. G-PS-02 checks a zero-entrainment case and the 110 t/d / 9.09 ppmw witness, including
closure of the carrier liquid. Wash-bed coking rate ∝ max(0, q_min − q_wash) × exp(−E_w / RT_fz) [U form]; it raises bed
pressure drop and eventually forces a shallower cut or a cleaning. The flash zone runs about 380–420 °C (RR6 §3.1).
Ejector motive steam rises with non-condensable load and cooling-water temperature [U].

**The deep-cut lever.** A deeper cut moves barrels from VR (low value) to VGO (conversion feed) but carries metals and
CCR into the FCC, where they raise catalyst Ni-equivalent and coke (§17.3). This is a cross-owner coupling of the kind
C063 (PART) says the gym must make observable: the VDU engineer's decision binds the FCC engineer's air blower.

**Slow state:** wash-bed coke; heater tube coke. **Passports:** flash-zone temperature maximum (Physical); wash-oil
wetting minimum (ModelAssumption); ejector capacity (Physical); HVGO metals maximum (ModelAssumption, owned by the FCC
UnitEngineer, consumed by the VDU). **Card:** `card:vdu:l1:fi-entrain@1.0.0`. **Sealed:** e_0, κ_w, q_min and the
wash-bed coking law. **Credit:** yes.

### 16.7 Gas plants

**What they do.** The saturates gas plant takes crude-unit, hydrotreater and reformer light ends; the unsaturates gas
plant takes FCC and coker wet gas after the wet-gas compressor (WGC). Both recover LPG (propane and butanes), stabilize
naphtha and send C2-minus to fuel gas after amine treating. **Decisions:** absorber lean-oil and sponge-oil rates,
debutanizer specification (sets naphtha vapour pressure and butane in gasoline; seasonal), C3/C4 splitter cut,
propylene recovery to alkylation or petrochemicals.

**L1 kernel.** Absorbers by Kremser: fraction absorbed φ_i = (A_i^{N+1} − A_i) / (A_i^{N+1} − 1), A_i = L/(K_i V).
**Evaluation (DESIGN; EDR PH-19).** That closed form is 0/0 at A = 1 and overflows for large A, so the kernel uses its
limits and a stable form: φ = N/(N + 1) at A = 1 (5/6 = 0.833333 for N = 5); for A > 1,
φ = expm1(−N ln A)/expm1(−(N + 1) ln A), which tends to 1 as A → ∞; for 0 < A < 1,
φ = A·expm1(N ln A)/expm1((N + 1) ln A), which tends to A as A → 0. Zero liquid flow gives A = 0 and φ = 0; a
component with K_i = 0 gives φ = 1; zero gas flow routes zero in and zero out exactly. TOY (DER, python3 -I, N = 5):
φ = 0.492063 at A = 0.5, 0.833333 at A = 1 and 0.984127 at A = 2, and the stable form is continuous through A = 1
(slope 5/12 there), where the textbook form raises a division by zero.
Columns (deethanizer, debutanizer, splitter) by Fenske for distribution of non-keys at a key-recovery specification,
d_i/b_i = (d_HK/b_HK)·α_i,HK^{N_m}, with N_m from Gilliland/Molokanov at the card's actual stages and reflux, and
reflux and reboiler duty from Underwood R_min × (R/R_min) (RR6 §3.5). K-values come from a correlation card at column
pressure (no EOS in the loop). LPG specifications checked: C2 in C3, C5+ in C4, H₂S and COS (copper strip).

**Passports:** WGC capacity (Physical, FCC UnitEngineer: often the FCC's binding limit; deep-research unit table);
debutanizer bottoms vapour pressure (Contract, via blending); LPG specifications (Contract). **Oracle:** O-17 (binary
FUG: α = 2.5, x_D = 0.95, x_B = 0.05 gives N_min = 6.42687, R_min = 1.1; at R = 1.65, N = 12.603). **Sealed:**
stage efficiencies and K-value card bias. **Credit:** through the parent unit.

### 16.8 Decision classes, seats and phases (§16)

| Lever | Decision class (R1 §4.9) | Seat | Clock |
|---|---|---|---|
| Furnace outlet T, draw rates, pumparound duties, stripping and wash steam | DC-OPS; DC-APC (targets only, advisory export) | UnitEngineer | Ops 1 h; Shift 8 h |
| Swing-cut routing, cut-point modes | DC-OPS, DC-BLEND | Planner, UnitEngineer | Day |
| Exchanger cleaning, bypass | DC-WO, DC-DEFER | Reliability | Month |
| Charging an incompatible blend | DC-CRUDE (consumer of the compatibility passport) | CrudeTrader, Planner | Month |
| Operating outside a safe operating limit | DC-MOC (MOC/PSSR, §44–§45) | UnitEngineer, Hse | event |
| Regulatory control loops, safety instrumented systems | DC-REG: gym setpoint moves only (§46.2). DC-SIS: no agent verb in either universe; trips are environment outcomes (§46.2; E080). Neither is ever written to a real plant (FORL-REF-401; R5-cc_J2-02) | UnitEngineer (DC-REG, gym only; §35.2) | s–min (DC-REG, gym; §44.6) |

Phases (meta §4): **M0** G-SP-03a half-day spike end to end (6 L1 units, L0 rest, utilities, 60 tanks) and the C0
property test; **M1** CDU/VDU with desalter and gas plants at L1 truth in the three fuels archetypes; **M2/M2′**
lube-cut vacuum operation for the base-oil archetype; **M4** overhead corrosion and fouling mechanism cards scored
(IW-01); **M6** inside-out L2/L3 calibrate-down (KILL-M6-L3 → calibrated L1/L2 stay authoritative).

### 16.9 Invariants, gates, refusals, failure modes and OPEN items (§16)

- **INV-PS-01.** Every kernel step returns element residual exactly 0 in `i128`; quantize-and-close (§16.2.4) has no
  slack species.
- **INV-PS-02.** A kernel cannot tell truth from what-if or planner fitting: θ, disturbances and slow states arrive as
  arguments; sealing lives in `forl-truth` (E), never in `forl-unitops` (K).
- **INV-PS-03.** No M1 truth L1 kernel calls an EOS flash; any card that does is capped `ModelledUncalibrated` and
  excluded from scored levers (OPEN-PS-03).
- **INV-PS-04.** A kernel that calls `fs_thermochem` declares `HostScope::OneHost`; a result carries its weakest
  dependency's scope (FE-08). M1 truth kernels use only FORL math and `fs-math` strict `det` functions re-exported via
  `forl-qty` (§61.1, §61.5; platform `libm` banned by `check-libm` L-8 and verified by `G-NUM-01`), so C0 ledgers replay
  across hosts (GATE-SP-08 at 1/2/4/8 workers).
- **G-PS-01 Atom closure.** 10⁵ random steps per reacting card inside its validity box: zero residual, H/C bands held,
  no overflow (subsumes the ADR-026 HT/SRU/FCC test). Each step also has a zero species residual
  n_out − n_in − ΔHold − Nξ on the card's admitted N, and every species-column product passes `RealizabilityCheck`
  (FE-35; EDR PH-03; §14.13). The desalter pair of §16.3 (matched inorganic and oil-soluble
  organic Cl feeds at one salt-removal setting) leaves organic Cl with the oil (R3-cod_1-27). Fail → that card is
  frozen (GATE-SP-01 rule).
- **G-PS-02 Fractionation.** CDU/VDU FI cards reproduce L2 gap/overlap within a declared band over the validity box,
  and O-05/O-06/O-16/O-17 pass. FI fixtures conserve permitted zero and full draws and an empty feed with a zero draw
  without a root search, check an interior solve against the registered mass-rate residual, and refuse an infeasible
  request with 110 (R5-cod_1-08). Added fixtures (EDR PH-19, PH-20): a pumparound duty that would make L_k < 0 refuses
  110 before any solve (planted defect: a kernel that passes the negative reflux into the FI curve); the FI curve is
  never evaluated at D_k = 0; the Kremser absorber at A = 1 returns N/(N + 1) (5/6 at N = 5) and is continuous across
  A = 1 ± 10⁻⁶ (planted defect: the textbook form raises a division by zero), with A = 0, K_i = 0 and zero-gas cases;
  and a clean exchanger held below the fouling threshold keeps R_f = R_f,clean (EDR PH-22; planted defect: the
  unprojected integrator goes negative). Honest control: interior draws, a mid-range A and an above-threshold fouling
  case reproduce the unamended values. Wash-zone entrainment is a conservative full-stream draw: a zero-entrainment case
  and the 110 t/d / 9.09 ppmw Ni witness of §16.6 (R3-cod_1-22). Fail → planner-equivalent L0 cut tables as truth,
  labelled, no credit.
- **G-PS-03 Gap realism.** On each named M1 synthetic world (an archetype claim needs its own run; else 601
  `gate_run_scope_mismatch`), monthly yield gaps per major product fall in T-SP-GAP for every L1 truth family, with an
  `IdentCert` per perturbation. Fail → the world is labelled stressed (BET-SP-4).

Failure modes and detection: wrong crude-unit split from a mis-bound bin molar mass (X4's +15.9%) → O-11 regression
and the (bin, SG) binding; unit-of-measure bugs (°R vs K in vapour-pressure cards; RR6 §13c) → oracles at both units;
FI curve fitted outside its box → `ValidityOutcome::DeclaredExtrapolation` counted per receipt; preheat fouling that
never binds (no skill signal) → G-PS-03 per-lever sensitivity report; desalter efficiency silently at 0.99 → the
card's ε clip is reported in the receipt; furnace latent heat counted twice (EDR PH-05) → `TotalEnthalpy` typing and
§19.11's plant-wide loop check.

**OPEN-PS-01 (ruled; §16.2.1, §60.3, R3-agy_1-11).** Lead ruling adds `Desalter`, `GasPlant` and `Poly` to R1's 22
`UnitKind` variants (25 total); `Desalter` and `GasPlant` still compose structurally with parent `Cdu`/`Fcc` units in
flowsheets, and no M1 archetype contains a `Poly` unit until a sourced card exists.
**OPEN-PS-02** FI is "L1" in B1 and "L2 FI model" in RR6 §3.4/§13a. Default: B1's label (FI is L1 truth); the L2 rung
is inside-out. **OPEN-PS-03** PR76-only bridge leaves heavy, H₂-rich and aqueous regimes uncertified (OPEN-R1-12).
Default: INV-PS-03. **OPEN-PS-07** no sourced desalter model. Default: desalter levers unscored; ε fixed per world.

## 17. Pipestill II: conversion (FCC, hydrocracker, coker, visbreaker, SDA, reformer, isomerization, alkylation, polymerization; lubes and asphalt)

Conversion units change molecules: they crack heavy oil into lighter products (FCC, hydrocracker, coker, visbreaker),
reject asphaltenes (SDA), rebuild naphtha into high-octane aromatics and hydrogen (reformer), rearrange or combine
light molecules into gasoline components (isomerization, alkylation, polymerization), or make specialty products
(base oils, asphalt). Most of a refinery's margin structure and most of its binding constraints sit here.

### 17.1 Verdict table

| Family | M1 truth rung | Planner | Key slow state | Signature constraint | Label |
|---|---|---|---|---|---|
| FCC | L1 4-lump + heat/coke + activity + FOPDT | multi-base delta-base | equilibrium activity, metals | air blower, regen T, WGC | **DESIGN** |
| Hydrocracker | L0 disclosed; L1 before any `StudyDecl` activates a conversion or mode lever on it as more than `decision_only` (§24.3 `LeverRungMap`; G-SP-LEVER) | delta-base at conversion | catalyst WABT | H₂ supply, reactor ΔT | **DESIGN** |
| Delayed coker | L1 Volk + drum DES | G&H CCR | drum phase, heater coke | cycle time, furnace | **DESIGN** |
| Visbreaker | L0 disclosed | vector | — | product stability (P-value) | **DESIGN** |
| SDA | L0 disclosed | vector | — | DAO contaminants | **DESIGN**; OPEN-PS-04 |
| Reformer | L1 severity-indexed; L2 Smith P/N/A | vectors at RON | coke on catalyst, cycle | octane–H₂ trade, benzene | **DESIGN** |
| Isomerization | L0 disclosed | vector | — | feed S and water | **DESIGN** |
| Alkylation | L0 disclosed | per-olefin vector | acid strength | acid cost, HF rare event | **DESIGN** |
| Polymerization | L0 disclosed [U] | vector [U] | — | — | **DESIGN [U]**; OPEN-PS-01 |
| Lubes | L0 disclosed; L1 at M2′ | vector | — | VI, pour, qualification | **DESIGN** |
| Asphalt | L0 disclosed; L1 at M2′ | vector | — | penetration, softening point | **DESIGN** |
| L1 from L2/L3 | delta-base DOE + C127 decision gating | — | — | phantom optima | **DESIGN**; G-PS-07 |

### 17.2 The delta-base pattern and calibrate-down for conversion units

A delta-base yield model shifts base yields linearly with feed quality (RR6 §4.0):

    y_k = y_k^base + Σ_q Δy_{k,q}·(q^feed − q^base),   q ∈ {API, K_W (Watson factor), CCR, Ni-eq, ...}

O-10 pins the arithmetic: C5–180 base 8.1, Δ(K_W) column 1.0, Δ(API) column 3.6 and activities (1, 1, 0.5) give 10.9
(Jechura [V]). "Multi-base" means one base per operating mode (maximum gasoline, maximum distillate, maximum olefins).
**DESIGN** pipeline (RR6 §4.0, C054 VER): L2/L3 model → seeded design of experiments across the validity box →
multi-base delta-base for the planner and an L1 surrogate for truth → G-PS-07 decision test (C127). Planner fits use
θ_nom or stale slow states, so the structured gap is born here (INV-SP-12). LP duals are degenerate (E084), so the
battery scores primal outcomes, never dual agreement.

### 17.3 Fluid catalytic cracking (FCC)

**What it does.** Cracks VGO and some residue on hot zeolite catalyst in a riser (2–4 s); spent catalyst carries coke
to a fluidized regenerator, where burning it supplies the heat of cracking. Products: dry gas, LPG olefins (C3=, C4=),
FCC naphtha (gasoline), light cycle oil (LCO), slurry, coke (burned). **Decisions:** riser outlet temperature (ROT),
feed preheat, feed rate and quality, catalyst make-up rate and type, regenerator mode (full or partial burn), LCO and
slurry cut points, recycle. **Constraints** (deep-research unit table): air blower, regenerator temperature, WGC,
catalyst circulation (slide-valve pressure drop), flue-gas emissions, downstream treating.

**Magnitudes (RR6 §4.1).** ROT 500–540 °C; catalyst-to-oil ratio (C/O) 5–8; regenerator 680–760 °C; delta coke
0.5–1.0 wt% on catalyst; full burn at 1–3% O₂ in the dry flue gas; catalyst make-up 0.1–0.3 lb/bbl; FCC naphtha RON rises
+0.15–0.3 per °C of ROT; tuned models ±1–2 wt%, untuned 5–10 wt%.

**Rungs.** L0: multi-base delta-base on API, K_W, CCR, conversion. L1 (M1 truth) below. L2: 5–6-lump riser plug-flow
reactor plus regenerator CSTR with CO/CO₂ and activity balance. L3: 10-lump Mobil kinetics (Jacob et al. 1976) with a
Kunii–Levenspiel bubbling-bed regenerator and McFarlane Model IV dynamics (O-30, O-35). RR6 §4.14.

**L1 kernel.** Four lumps (Lee, Chen, Huang and Pan 1989, Can. J. Chem. Eng. 67, 615–619): gas oil y₁, gasoline y₂,
gas y₃, coke y₄, with second-order gas-oil cracking (Weekman–Nace convention; RR6 §4.1):

    dy₁/dτ = −(k₁₂ + k₁₃ + k₁₄)·y₁²
    dy₂/dτ = k₁₂·y₁² − (k₂₃ + k₂₄)·y₂
    dy₃/dτ = k₁₃·y₁² + k₂₃·y₂,     dy₄/dτ = k₁₄·y₁² + k₂₄·y₂,    k_ij = A·k_ij⁰·exp(−E_ij / RT),  dτ = C/O·dt
    Σc_p·dT/dτ = −Σ r_ij·ΔH_ij    (adiabatic; one temperature for gas and catalyst)

integrated with fixed-step RK4 in ≤ 20 steps (deterministic, C1). The k_ij⁰, E_ij and ΔH_ij are Han and Chung's, as John,
Patel and Mujtaba (2018) print them. A and one more factor on k₁₄ are fitted to the unit; coke deactivation is part of A,
because the published deactivation constants change nothing at this rung (RC-33.2, `docs/twin.md`). The lumps map onto bins and defined species by card
distributions (gasoline lump → C5–221 °C bins with an olefin/aromatic split; gas → H₂, C1, C2, C2=, C3, C3=, C4s).
The heat and coke balances are solved jointly for regenerator temperature T_rg and catalyst circulation F_cat
(RR6 §4.1; ΔH values [R]):

    riser:   F_cat·c_p,cat·(T_rg − T_ROT) = F_oil·[Δh_vap + Δh_sens + Σ y_ij·ΔH_ij] + F_stm·c_p,stm·(T_ROT − T_stm)
    regen:   m_coke·[x_H·ΔH_H→H₂O + x_C·(f_CO₂·ΔH_C→CO₂ + f_CO·ΔH_C→CO)]
             = [H_flue(T_rg) − H_air(T_air) − m_coke·c_p,coke·(T_ROT − T_0)] + F_cat·c_p,cat·(T_rg − T_ROT) + Q_cooler + Q_loss
               H above T_0 = 300 K from FrankenSim's gas data
    coke:    m_coke = F_cat·Δcoke;   f_CO = ρ/(1 + ρ), ρ = flue-gas CO/CO₂ from the regenerator-mode card:
               FullBurn (1–3% O₂ in dry flue gas, CO promoter):  ρ ≈ 0.001–0.02   [U]
               PartialBurn (O₂-limited; CO boiler):     ρ ≈ 0.1–1.5, set by the air-to-coke ratio   [U]
               intrinsic surface ratio, L2 only:        ρ_s ≈ 2512·exp(−6240 / T_rg[K])   [R] (Arthur 1951; RR6 §4.1)
    ΔH_C→CO₂ ≈ 32.8 MJ/kg C,  ΔH_C→CO ≈ 9.2 MJ/kg C,  ΔH_H→H₂O ≈ 120 MJ/kg H (lower heating value)   [R]

The ΔH values check against standard heats of formation: 393.5/12.011 = 32.76 MJ/kg; 110.5/12.011 = 9.20 MJ/kg;
241.8/2.016 = 119.9 MJ/kg.

**One coupled solve (DESIGN; EDR PH-21; amends DR-X4-8).** Kinetic coke and burned coke are the same coke. The
declared controls are ROT, feed preheat, feed rate and the air rate or regenerator mode; the solved variables are
T_rg, F_cat (hence C/O = F_cat/F_oil), conversion and the coke yield. The kinetic model is integrated at the C/O the
solve proposes, and the solve closes when its coke lump equals the heat-balance coke,
F_oil·y₄(C/O, T_rg, A) = m_coke = F_cat·Δcoke, together with the riser and regenerator balances above. The gas and
liquid yields are then the same kinetic solution's lumps; integer apportionment to the element totals (§14.13) changes
them only at µmol grain, so no normalization order can create liquid or move selectivity. A duty and conversion pair
with no solution inside the validity box (for example a ROT whose heat demand exceeds what any admissible coke burn
supplies at the air limit) refuses 108 `unit_infeasible`; a lost branch refuses 107, as below. FORL-REF-105 checks the
H/C of the coke lump (typically low hydrogen [U band]); the coke is an attributed lump carrying its own C, H, S, N and
metals (§14.3). TOY (DER, illustrative): under the old rule, a kinetic solve at C/O = 6 that yields 5.0 wt% coke
against a heat-balance coke of 5.5 wt% would add 0.5 wt% coke and renormalize the liquids down by the same carbon, a
selectivity shift no catalyst produced; the coupled solve instead moves C/O until both cokes agree. The regenerator has
multiple steady states (Arbel et al. 1995; RR6 §4.1): the 2-D solve continues from the previous step's branch and
refuses with FORL-REF-107 if the branch is lost, rather than jumping silently.

**Why the mode card (DESIGN; R1-agy_1-02, checked).** Arthur's ratio is the *intrinsic* CO/CO₂ split at the burning
coke surface (RR6 §4.1 calls it that); homogeneous and promoter-catalysed CO oxidation follow it in the bed. Read as
the flue-gas ratio it gives 2.91 at 650 °C, 4.12 at 700 °C and 5.00 at 730 °C (DER), i.e. 80% of the carbon to CO at
700 °C. The carbon heat then falls from 32.8 to 0.195·32.76 + 0.805·9.20 = 13.8 MJ/kg C, 2.4× less, which contradicts
full burn at 1–3% excess O₂ (the magnitudes above) and would demand roughly twice the coke for the same heat (DER,
carbon term only). The L1 flue ratio therefore comes from the mode card, and full or partial burn is the decision
already listed; ρ_s enters only the L2 regenerator CSTR, with CO combustion kinetics. `Q_cooler` is the catalyst-cooler
duty (zero on a unit without one; a steam source in §19.3), which is how resid FCCs hold T_rg under its metallurgical
limit on high-CCR feed. F_stm is dispersion and stripping steam; its rate per unit feed is a card value [U].

Activity balance (RR6 §4.1): dA/dt = (ṁ_fresh / W)·(A_fresh − A) − k_d·A, with k_d rising in metals on catalyst and
Ni-equivalent = Ni + V/4. Metals on catalyst integrate feed metals × feed rate minus withdrawal. FOPDT on ROT (seconds)
and regenerator temperature (τ 10–30 min; RR6 §6.1) serves the optional control lane and upset tasks.

**Ports.** In: VGO/HVGO (from §16.6), DAO, recycle; air; steam; fresh catalyst. Out: reactor effluent to main
fractionator and unsaturates gas plant (§16.7); flue gas (CO₂, CO, H₂O, N₂, O₂, SO₂ from coke sulfur, NOx precursor
N) to `forl-emissions`; spent-catalyst withdrawal; sour water. **Slow state:** A, metals on catalyst, catalyst
inventory W; cyclone and slide-valve erosion slots (IW-01, M4). **Passports:** air blower maximum, regenerator
temperature maximum, WGC maximum, slide-valve ΔP minimum (Physical; UnitEngineer); flue-gas SO₂, NOx, CO, PM and
opacity limits (Permit; Hse); feed metals maximum (ModelAssumption). **Card:** `card:fcc:l1:four-lump@3.0.0`; params
k_ij⁰, E_ij, ΔH_ij, the two unit factors, riser size or contact time, c_p,cat, k_d law, lump-to-bin distributions; validity box on feed K_W, CCR, Ni-eq, ROT,
C/O. **Oracles:** O-10, O-27 (Eq Y-8); O-30 and O-35 at L2/L3. **Sealed:** k_ij⁰ (θ*), A_fresh of each catalyst lot,
k_d, model form (planner delta-base vs truth kinetics). **Credit:** yes.

**Failure modes and detection.** Free coke and afterburn (CO burning above the dense bed) violate the temperature
limit; L1 has no afterburn model, so it refuses rather than extrapolates (FORL-REF-106 outside the O₂/CO box). Branch
loss → 107. Heat-balance reference inconsistency (RR6 §13c risk) → one `EnthalpyReference` per card (§55.3; EDR PH-04)
and the `EnergyResidual` band in each receipt. Coke from two inconsistent sources (EDR PH-21) → the coupled solve's
residual |F_oil·y₄ − F_cat·Δcoke| is in the receipt and must meet the card tolerance.

**KILL-PS-FCC-HB.** If by M1 exit the L1 FCC cannot close heat and coke balances on the three fuels archetypes with
branch continuity on ≥ 99% of natural-frequency steps, FCC truth falls back to disclosed L0 delta-base with no credit
and FCC levers leave the M1 batteries.

### 17.4 Hydrocracker (HCU)

**What it does.** Cracks VGO, coker gas oil and DAO over bifunctional catalyst at 370–420 °C and 100–200 bar H₂
(RR6 §4.2), 60–100% conversion, consuming 1,500–2,500 scf H₂/bbl. Products: naphtha, jet, diesel, unconverted oil
(UCO, a lube or ethylene feed). It is hydrogen- and capital-intensive (deep-research unit table). **Decisions:**
conversion (reactor weighted-average bed temperature, WABT), naphtha/jet/diesel mode, recycle, UCO bleed.

**Rungs.** L0 (M1 truth, disclosed): delta-base at conversion with element closure; hydrogen closes through H₂
consumed. L1 (M2+; triggered by G-SP-LEVER, §24.3): conversion-indexed yield curves + hydrogen atom balance + WABT deactivation. L2:
Stangeland (1974) discrete lumps on the fine basis, k_i = k₀·[T_r,i + A(T_r,i³ − T_r,i)] in normalized boiling point,
with bed heat balance and quench (RR6 §4.2 [R]). L3: Laxminarasimhan et al. (1996) continuous lumping with trickle-bed
H₂ solubility (RR6 §4.14).

**Hydrogen by atom balance (all rungs).** H₂ consumed = (Σ_k m_k·w_H,k − Σ_f m_f·w_H,f) / M_H₂, the most robust form
(RR6 §4.2); at L2, stoichiometry per mole: S 2–4 H₂, N 4–5, aromatic ring 3, olefin 1, scission 1 (RR6 §4.2). Heat
about 40–60 kJ/mol H₂ (RR6 §2.5) sets bed ΔT and quench demand. **Passports:** H₂ make-up availability (from the
network, §18.4), recycle and make-up compressor capacity, reactor ΔT maximum (Physical), EOR WABT (Reliability).
**Sealed:** vector-parameter offset θ* only (T-SP-GAP and `IdentCert` per §24.6–§24.7). **Credit:** no model-form
credit; parameter-gap gains carry `parameter_gap_only` (L0 truth).

### 17.5 Delayed coker

**What it does.** Heats vacuum residue (CCR 15–30 wt%) to about 490–505 °C and lets it crack in a drum until coke
fills it; drums work in pairs (1–3 pairs), each filling for 12–24 h (design 18 h, run at ≤ 16 h [V Jechura]), at
1–3.5 barg, with 0–20% recycle (RR6 §4.7). Each cycle steps through fill, steam-out, quench, drain, unhead, cut, head,
pressure test and warm-up. Furnace run length, drum cycle and coke handling are critical (deep-research unit table).
**Decisions:** furnace outlet temperature, drum pressure, recycle, cycle time, coke grade (fuel vs anode).

**L0 (planner), Gary & Handwerk (G&H) [R]:** coke = 1.6·CCR; gas = 7.8 + 0.144·CCR; naphtha = 11.29 + 0.343·CCR;
gas oil by difference (wt%). **Worked example:** CCR 20 wt% gives coke 32.0, gas 10.68, naphtha 18.15, gas oil 39.17
wt% (100 − 32.0 − 10.68 − 18.15).

**L1 (M1 truth).** Volk et al. (2002) yields versus CCR, temperature and pressure [V: OSTI 807578, Table 30 and
pp. 119–121, read 2026-12-22]: CCR 16–29 wt%, heater outlet 900–950 °F, drum 6–40 psig, with the authors' own factors
from laboratory to industrial units (coke 0.91, gas 0.82, gasoline 0.75). It has no recycle term. Outside that range it
refuses. A 2023 refit for industrial units multiplies gas, gasoline, gas oil and coke by 0.634, 0.589, 1 and 1.116
[V snippet] (RR6 §4.7; OPEN-PS-08).
Ramsbottom from Conradson carbon: RCR = exp[−0.236 + 0.883·ln CCR + 0.0657·(ln CCR)²] [V]. The drum cycle is a
discrete-event state machine (`DrumPhase::{Fill, SteamOut, Quench, Drain, Unhead, Cut, Head, Test, WarmUp}`) driven
in event zoom while a scheduling decision class is active; Planning and Capital seasons use the cycle average
(DR-X4-17). Model form is randomized: planner G&H against truth Volk.

**Slow state:** drum fill and phase; furnace tube coke (TMT rise, decoke or spall interval); drum fatigue cycle count
(IW-01, M4). **Passports:** minimum cycle time (Physical; cutting crew and drum), furnace TMT (Physical), coke pit and
handling capacity (Physical), fractionator and WGC (Physical). **Emissions:** decoking CH₄ by Subpart Y Eqs Y-18a–f
as in force since 2019 (bulk density 0.0191 t/ft³, 7.9 kg CH₄ per t of steam [V]; §19.6). **Oracle:** G&H worked case above (G-PS-06). **Sealed:** Volk multipliers θ*,
drum outage durations, foam-over hazard. **Credit:** yes. Anode-grade coke is an M2′ specialty archetype.

### 17.6 Visbreaker

Mild thermal cracking of residue at 440–490 °C cuts viscosity, so less cutter stock is needed to make fuel oil
(RR6 §4.8). Conversion is limited by product stability, not throughput. **L0 (M1 truth, disclosed):** vector with
element closure. **L1 (triggered by G-SP-LEVER, §24.3):** equivalent residence time at 427 °C,
t_eq = ∫ exp[−(E/R)·(1/T − 1/T_ref)] dt with E 200–250 kJ/mol [R]; conversion to < 350 °C of 10–25 wt%, linear in
severity; stability P = P₀ − β·t_eq, where P-value = 1 + X_min (mL n-cetane per g to incipient flocculation) and
visbreaker tar needs P ≥ 1.05–1.15 [R] (RR6 §1.6, §4.8). **DESIGN:** L2 links P to the carried `CompatAccount`
(S_BN·V, with I_N,max derived and never volume-averaged; the kernel overrides I_N for cracked residue, §15.6). **Passport:** P-value minimum (Contract/ModelAssumption). **Credit:** none.

### 17.7 Solvent deasphalting (SDA)

Extracts deasphalted oil (DAO) from vacuum residue with propane, butane or pentane at solvent/oil 4–13 vol/vol
(RR6 §4.9 [U on the range for a given card]), near the solvent's critical temperature. DAO yield ("lift") rises from
propane to pentane (RR6 §4.9). RR6 also says lift rises as temperature approaches critical; that direction is **[U]**
and is not built in (R3-cod_1-30): the review cites a fixed-solvent experiment on two refinery feeds in which DAO yield
fell as extraction temperature rose, and an extractor near the critical point can be conflated with solvent recovery.
**DESIGN:** a card declares separate extractor and solvent-recovery conditions, and fits lift and selectivity
together inside a stated feed, solvent, T/P and solvent/oil domain. Before any scored SDA lever, the card must
reproduce a matched-feed temperature perturbation against measured yield and DAO quality; a card that asserts a yield
derivative sign without it does not load. DAO feeds the FCC, hydrocracker or (propane, bright stock) lubes; pitch goes
to asphalt, coker or fuel. **L0 (M1 truth, disclosed).** **L1 (triggered by G-SP-LEVER, §24.3):** lift = f(solvent, S/O, T − T_c); contaminant partition
X_DAO/X_feed = lift^{β_X − 1} (RR6 §4.9 [R]). RR6 states β_X < 1 for metals, CCR and asphaltenes, which would make
DAO dirtier than its feed; the form is consistent only for β_X > 1 (fraction of X to DAO = lift^{β_X}).
**OPEN-PS-04**, fail-closed: card validation refuses β_X ≤ 1 (FORL-REF-105) until the source is checked.

### 17.8 Catalytic reformer

**What it does.** Converts heavy naphtha (hydrotreated to < 0.5 ppm S, §18.2) into high-octane reformate, making
hydrogen: semi-regenerative (cycle 6–24 months) or continuous catalyst regeneration (CCR); 480–530 °C, 3.5–35 bar,
H₂/HC 3–8; RON 95–104; H₂ 800–1,700 scf/bbl, rising with severity and with feed N + 2A (naphthenes plus twice
aromatics) (RR6 §4.4). Constrained by benzene and aromatics limits, catalyst and the site H₂ balance (deep-research
unit table). **Decisions:** severity (RON target), throughput, H₂/HC, pressure, feed IBP cut (benzene precursors),
regeneration rate (CCR) or cycle end (semi-regen).

**L1 (M1 truth).** Severity-indexed card curves: C5+ reformate yield, H₂, LPG and coke rate as monotone functions of
RON target and feed N + 2A, with WAIT (weighted-average inlet temperature) from the RON target and catalyst activity.
Coke on catalyst 3–7 wt% at CCR (RR6 §4.4). Reformate octane FOPDT τ 30–90 min (RR6 §6.1).

**L2 (engineer; FE-28, DR-X4-14).** Smith (1959) four reactions on P/N/A lumps projected from `mths-n-v1`; at M1,
before the `mths-n-v1` maps ship (M2–M3, §14.12), the lumps come from bin sub-accounts or a fixture PIONA
(T in °R; [V constants] per O-23):

    1  naphthene ⇌ aromatic + 3 H₂         k_f1 = e^{23.21 − 34750/T},  K_p1 = e^{46.15 − 46045/T} atm³
    2  naphthene + H₂ ⇌ paraffin           k_f2 = e^{35.98 − 59600/T},  K_p2 = e^{8000/T − 7.12} atm⁻¹
    3  paraffin hydrocracking               k_f3 = e^{42.97 − 62300/T}
    4  naphthene hydrocracking              k_f4 = k_f3

Dehydrogenation absorbs about 71 kJ per mole of hydrogen, 213 per mole of naphthene: the slope of K_p1 says so. (RR6 §4.4 has
this as 71,000 Btu/lb-mol; the unit was wrong.) Reactor 1 drops 63–69 °C in one plant and 110 °C in another. **O-23:** K_p1(900 °F) =
exp(46.15 − 46045/1359.67) = 2.1646e5 atm³; k_f1 = 0.095591. The next rung is Ancheyta's C6–C11 kinetics on MTHS;
RR6 calls it L2 in §4.4 and L3 in §13a; DR-X4-14 settles Smith as L2. Reformer, FCC and HDS are GATE-SP-07's
basis-sufficiency differential targets against an L3 oracle (BET-SP-1).

**Passports:** H₂ export commitment (network, §18.4); benzene in reformate (Contract via blending); reactor inlet
temperature maxima (Physical); regenerator capacity (CCR, Physical). **Slow state:** coke on catalyst; cycle position;
chloride balance [U]. **Sealed:** curve θ*, deactivation rate, lot activity. **Credit:** yes.

### 17.9 Isomerization

Converts light straight-run C5/C6 naphtha to branched isomers for octane without aromatics: chlorided alumina at
120–180 °C (needs organic chloride, feed S < 0.5 ppm, and dry feed) or zeolitic at 250–280 °C; RON 80–84 once through,
87–92 with deisohexanizer or PSA recycle; liquid yield 97–99 vol%; benzene saturated (RR6 §4.5). **L0 (M1 truth,
disclosed).** **L1:** x_iso = x_iso^eq(T) − ε, benzene saturation 100%, H₂ consumption by balance. **L2:** Gibbs
minimization (fs-thermochem, ideal gas; `OneHost`). **Passports:** feed S and water maxima (ModelAssumption).
**Credit:** none.

### 17.10 Alkylation

**What it does.** Combines isobutane with C3/C4 olefins over sulfuric or hydrofluoric acid into alkylate: RON 90–98,
MON 88–94, low vapour pressure, valuable in summer gasoline (RR6 §4.6; deep-research unit table). Isobutane/olefin
7–10:1 (H₂SO₄) or 10–15:1 (HF); 4–10 °C (H₂SO₄) or 25–40 °C (HF); acid strength 88–95 wt% (H₂SO₄), 85–92 (HF).
C4= gives 1.70–1.78 bbl alkylate per bbl olefin at RON 96–98 (G&H 97.3 [V]); C3= gives 1.7–1.8 at RON 90–93
(90.8 [V]). Acid consumption: H₂SO₄ 13–35 lb/bbl alkylate; HF 0.1–0.5 lb/bbl (RR6 §4.6).

**L0 (M1 truth, disclosed).** Jechura's vector per unit butylene [V] (RR6 §4.0): butylene −1.0000, iC4 −1.2000;
nC4 0.1271, C5 0.0680, alkylate 1.5110, alky bottoms 0.1190, tar 0.0096; steam 7.28 lb, power 2.45 kWh, cooling water
2.48 Mgal, fuel 0.69 MMBtu. **[U] basis:** RR6 does not state whether "unit" is volume or mass; the card must declare
it before pinning (the 1.5110 alkylate entry is below the 1.70–1.78 range, which suggests a different basis or
definition). **L1 (triggered by G-SP-LEVER, §24.3):** octane linear in feed olefin split plus interaction terms; acid consumption
exponential in temperature and contaminants (water, dienes, sulfur); spent-acid regeneration loop. **Rare event:** an
HF release is a hazard-class event in `forl-events` with single-hazard importance sampling and ex-ante ESS printed
(DR-X4-18; FE-28); never pooled with natural-frequency runs. **Credit:** none.

### 17.11 Polymerization

Catalytic polymerization combines C3/C4 olefins into poly gasoline over a solid acid. **[U]:** RR6 carries no model or
magnitudes; the only sourced number is its Nelson complexity factor, grouped with alkylation at 10 (RR6 §11).
**DESIGN:** L0 disclosed vector with element closure, all values [U] until sourced. `Poly` is a **DESIGN** `UnitKind`
variant in §16.2.1 and §60.3 (lead ruling on OPEN-PS-01; R3-agy_1-11). No M1 archetype includes the
unit, so it is the eighth disclosed-L0 family but carries no M1 lever.

### 17.12 Lubes (base oils)

**What it does.** Makes base stocks from vacuum lube cuts. Solvent route: aromatics extraction (furfural, NMP or
phenol; raffinate yield falls as viscosity index rises) → solvent dewaxing (MEK/toluene; pour point ≈ dewaxing
temperature + 3–6 °C [R]) → hydrofinishing. Catalytic route: hydrocracking or hydrotreating → hydroisomerization
dewaxing (RR6 §4.12). API 1509 groups: I (> 0.03% S or < 90% saturates, VI 80–120), II (the complement within VI
80–120 [U exact text]), III (VI ≥ 120). Qualification and customer relationships dominate (deep-research unit table).
FrankenChemistry owns finished lubricants; FORL owns base stocks (meta boundaries).

**Rungs.** M1: L0 at most (INT-8). M2′ (base-oil archetype, with IW-30 franchise state): L1 yield–VI curves per
service, dewaxed-oil yield versus pour target. VI per ASTM D2270 is licensed: a user-supplied hook (OPEN-OWN-04,
OPEN-SP-05); O-36 runs only with the user's copy. **Passports:** VI, pour, Noack [U] (Contract, ProductMarketer).

### 17.13 Asphalt (air blowing)

Air blowing at 230–290 °C oxidizes VR or SDA pitch to raise softening point and lower penetration; paving markets are
seasonal and local (RR6 §4.13; deep-research unit table). **L1 (M2′):** **DESIGN** first-order approach,
dSP/dt = k₀·q_air·exp(−E/RT)·(SP_∞ − SP). Penetration index (Pfeiffer–Van Doormaal [R]):
PI = (20 − 500A)/(1 + 50A), A = (log 800 − log pen₂₅)/(T_R&B − 25); **O-12:** pen 100 dmm, R&B 45 °C → PI = −0.791.
Subpart Y defaults record 1,100 t CO₂ and 580 t CH₄ per MMbbl blown (Eqs Y-14/Y-15 [V]; §19.6). **M1:** L0 disclosed.

**Specialty evidence (DESIGN; R5-cc_S2-07).** The M2′ L1 lubes (§17.12) and asphalt cards are prerequisite evidence
for BD-236. Before qualification, their producer is pinned in an existing owner WP, or the lead rules on its delivery
placement [U]. G-M2PUB-SPEC stays Pending while deep-research case #8 or the solvent/anode-coke oracles are
unidentified.

### 17.14 Decision classes, seats and phases (§17)

| Lever | Class | Seat |
|---|---|---|
| ROT, feed preheat, regen mode, reformer severity, coker cycle, HCU conversion | DC-OPS; DC-APC (advisory) | UnitEngineer |
| Unit modes (max gasoline/distillate/olefins), coke grade | DC-OPS, DC-SCHED | Planner, Scheduler |
| Catalyst make-up and changes, reformer regeneration, cycle end | DC-CAT-TA | Reliability, UnitEngineer |
| Catalyst or feed outside the card envelope | DC-MOC | UnitEngineer, Hse |
| Alkylate, coke, base oils, asphalt sales | DC-SPOT (with §28–§33) | ProductMarketer |
| Regenerator and flare emissions reporting | DC-ENV-REPORT (human attestation) | Hse |

Phases: **M0** FCC in the C0 property test; **M1** FCC, coker and reformer L1 truth, seven secondaries plus poly at
disclosed L0; **M2/M2′** base-oil, asphalt and anode-coke archetypes with L1 lubes and asphalt cards, renewable-diesel
conversion and reversion stress (E077); **M3** HEFA and co-processing cards, BTX and propylene inside the fence; **M4**
mechanism cards (erosion, coker drum fatigue) scored; **M6** L2/L3 calibrate-down; BET-19 admission per unit.

### 17.15 Invariants, gates, failure modes and OPEN items (§17)

- **INV-PS-05 (amended; R1-agy_1-14; EDR PH-21).** Conversion kernels obey DR-X4-8: **no kernel creates coke or CO₂ as
  slack to close carbon.** Mechanistic coke is allowed only from a card that computes it: FCC coke from the coupled
  reactor–regenerator solve (kinetic coke equal to burned coke, §17.3), coker product coke, and reformer coke on catalyst (a holdup, burned in CCR regeneration or at the semi-regen cycle end; §17.8,
  §19.6 `ReformerRegen`). Mechanistic CO/CO₂ in hydroprocessing is allowed only from explicit oxygenate
  decarboxylation/decarbonylation cards (M3 co-processing, §18.2). Isom, alky and poly kernels make neither.
- **G-PS-04 Heat balance.** FCC riser/regenerator and reformer/hydrocracker exotherms close within each card's
  `EnergyResidual` band across the validity box; reactor heats agree with H₂-based heats within 15% (H-SP-ENTH).
  **Plant-wide arm (EDR PH-05, PH-21).** All cards are stated on one `EnthalpyReference` (§55.3) and composed in §19.11's
  cycle check against one cumulative error budget; the FCC coupled-solve residual |F_oil·y₄ − F_cat·Δcoke| meets the
  card tolerance on every step. *Planted defects:* two cards that each pass the 15% band but whose reactor and
  regenerator (or furnace and steam-header) heats are inconsistent, so a closed loop through them creates energy; the
  gate must reject the pair plant-wide. A second planted defect renormalizes FCC liquids to a heat-balance coke that
  differs from the kinetic coke. *Honest control:* the same cards made consistent on the shared reference pass, and the
  coupled FCC solve passes on all three fuels archetypes.
- **G-PS-06 Unit oracles.** O-10, O-12, O-23, O-27 and the G&H worked case pass exactly at M1; O-30 and O-35 at L2/L3
  (`G-VV-RG2-05`).
- **G-PS-07 Decision-oriented surrogate gate (C127).** Each L1 surrogate fitted from L2/L3 recovers the L2 optimum of a
  seeded decision set (FCC ROT at fixed air; reformer severity at an H₂ price; HT WABT against product giveaway; CDU
  pumparound duty) within a declared tolerance and shows no phantom optimum. Fail → the surrogate stays engineer-only.

Failure modes: regenerator branch jumps (§17.3); delta-base extrapolation beyond the DOE box → 106; coker cycle-average
used in an Ops season (clock mismatch) → FORL-REF-109; disclosed-L0 units given maintenance credit by a battery
(scoring error) → battery manifest check against the §16.2.8 credit column.

**OPEN-PS-04** SDA β_X sign. **OPEN-PS-08** coker 2023 refit multipliers are a snippet: verify the lump mapping before
pinning; default: G&H-shaped Volk without the refit. **OPEN-PS-09** kinetic sets tagged [R] (FCC ΔH, Smith fits beyond
O-23, Xu–Froment, Stangeland): default per §16.2.6.

## 18. Pipestill III: hydroprocessing, hydrogen (SMR/PSA, network), sulfur chain (amine, SWS, SRU, TGTU)

Hydroprocessing removes sulfur, nitrogen and metals with hydrogen and saturates olefins and aromatics. The hydrogen
comes from the reformer, a steam methane reformer (SMR) with pressure-swing adsorption (PSA), or a pipeline. The
sulfur leaves as H₂S: amine absorbs it from gases, the sour-water stripper (SWS) strips it from water, the sulfur
recovery unit (SRU, Claus process) converts it to elemental sulfur, and the tail-gas treating unit (TGTU) cleans what
is left. Together these units set the site's sour-crude capacity; one SRU failure can constrain the whole site
(deep-research-result-chatgpt.md:339).

### 18.1 Verdict table

| Family | M1 truth | Planner | Slow state | Signature constraint | Label |
|---|---|---|---|---|---|
| Hydrotreaters (6 services) | L1 nth-order HDS on lumped S + WABT/EOR; `SRefractory` carried; FCC gasoline adds HDS/olefin-saturation selectivity and ΔRON/ΔMON | vectors, fixed H₂/bbl | activity, WABT, bed ΔP | product S, EOR WABT, H₂, octane loss (FCC gasoline) | **DESIGN** |
| SMR | L1 equilibrium with approach ΔT + firing balance | H₂/fuel vector | tube creep slot, catalyst approach | tube-wall temperature | **DESIGN** |
| PSA | L1 recovery–purity curve | fixed recovery | — | purity | **DESIGN** |
| H₂ network | L1 header balance each step, exact in species µmol | LP balance | — | purity and pressure per consumer | **DESIGN** |
| Amine | L1 loading balance + lean-loading slip | splits | amine strength | rich loading, fuel-gas H₂S | **DESIGN** |
| SWS | L1 splits + steam | splits | — | stripped NH₃ | **DESIGN** |
| SRU / TGTU | L1 stage conversion curves; hydrogenation + amine | fixed recovery | converter activity | t/d sulfur, SO₂ permit | **DESIGN** |
| Sulfur closure | exact in truth (C0); observed ±2–5% through the observation model | — | — | — | **DESIGN** (RR6 §8.2) |

### 18.2 Hydrotreaters

**What they do.** One `Ht(HtService)` kind covers naphtha (reformer and isom feed to < 0.5 ppm S), FCC gasoline
(selective post-treat, below), kerosene/jet,
diesel (ULSD: a 15 ppm US per-gallon standard [U until G-REG-01 loads 40 CFR 1090]; refineries target below it, e.g.
the 10 ppm of the example below, to cover pipeline pickup, and that margin is the giveaway), VGO (FCC pretreat) and
residue services; 300–400 °C, 30–150 bar
(RR6 §4.3). **Decisions:** WABT (severity), feed rate (liquid hourly space velocity, LHSV), H₂/oil ratio, wash-water
injection, product sulfur target (giveaway against specification), catalyst change timing.

**FCC gasoline post-treat (`HtService::FccGasoline`; DESIGN; coefficients [U] until an ORC row pins them).**
Selective HDS of FCC naphtha, usually after a light/heavy cut-naphtha split. The L0 vector at severity carries ΔRON,
ΔMON, Δolefins and H₂ alongside ΔS. The L1 kernel adds two terms to the nth-order HDS:
- olefin saturation coupled through a selectivity factor (the ratio of HDS rate to olefin-hydrogenation rate);
- a recombination-mercaptan floor on S_out.

**Decisions:** sulfur target (against the averaged limit, §30.6), severity and the split cut point. Octane loss
enters blending (§20.6) as a property of the component. **G-PS-09 (new):** relaxing the target lowers pool octane
loss monotonically and moves the blend optimum; fail → the post-treater lever leaves the battery.

**L1 kernel (M1 truth; DR-X4-14).** Lumped-sulfur nth-order kinetics (RR6 §4.3, n ≈ 1.5–2.0 [R]):

    (1/(n−1))·(S_out^{1−n} − S_in^{1−n}) = k_app / LHSV^β
    S_out = [S_in^{1−n} + (n−1)·k_app / LHSV^β]^{1/(1−n)}
    k_app = k₀·a(t)·exp(−(E/R)·(1/WABT − 1/T_ref))·f(p_H₂)·g(SRefractory),   WABT = Σ_b w_b·(T_in,b + 2·T_out,b)/3

with HDN first order, aromatics saturation turning over near ~370 °C (equilibrium-limited above it) and deactivation
a = 1/(1 + k_d·t), observed as WABT rise 0.5–3 °C/month toward end-of-run (EOR) about 400–420 °C (RR6 §4.3). The
carried `SRefractory` attribute (the share of hard sulfur such as 4,6-dimethyldibenzothiophene) keeps the L2 two-lump
Langmuir–Hinshelwood rate r = k·C_S·C_H₂ / (1 + K_H₂S·C_H₂S)² reachable without a new basis. L3 is Korsten–Hoffmann
trickle-bed (offline). Hydrogen consumed closes by atom balance (§17.4); heat release about 40–60 kJ/mol H₂ sets bed
ΔT and quench. The high-pressure separator is a split card fitted from L2 at nominal conditions (INV-PS-03;
OPEN-PS-05). Si and As trace accounts (from coker naphtha and some crudes) deactivate naphtha hydrotreater catalyst:
**DESIGN [U law]** k_d rises with cumulative pickup. In the reactor-effluent air cooler, ammonium bisulfide deposits
when K_p = mol% NH₃ × mol% H₂S exceeds a limit (RR6 §7.2); wash water is the lever (IOW, §21).

**Worked example (TOY: E = 100 kJ/mol and n = 1.5 are chosen for illustration).** Diesel feed 10,000 ppmw S, target
10 ppmw: S_out^{−0.5} − S_in^{−0.5} = 0.3162 − 0.0100 = 0.3062 = 0.5·k_app/LHSV^β. If activity falls to a = 0.9,
S_out^{−0.5} = 0.0100 + 0.9 × 0.3062 = 0.2856, so S_out = 12.3 ppmw (off target). Restoring k_app needs
ln(1/0.9) = 0.1054 = (E/R)(1/T₁ − 1/T₂); with E/R = 12,027 K and T₁ = 623.15 K, T₂ = 626.6 K, a WABT rise of about
3.4 °C, which RR6's 0.5–3 °C/month band accumulates in about 1.1–6.8 months of ageing (3.4/3; 3.4/0.5). Severity consumes catalyst life and moves the
turnaround: this is the HT lever the gym scores (RR6 §4.3).

**Ports.** In: feed, make-up H₂ (from §18.4), wash water. Out: product, wild naphtha and off-gas to the gas plant,
purge to fuel gas or recovery, sour water (NH₄HS) to SWS. **Slow state:** a, WABT history, bed ΔP, effluent-cooler
deposit slot (IW-01). **Passports:** product S maximum (Contract/regulatory via §20, §30), EOR WABT (Physical,
Reliability), reactor ΔT maximum (Physical), H₂ partial pressure minimum (ModelAssumption), recycle compressor
(Physical), NH₄HS K_p maximum (IOW, Reliability). **Card:** `card:ht:l1:nth-order-hds@1.0.0` per service; catalyst
life 2–5 years (RR6 §7.5). **Sealed:** k₀, n, k_d, lot activity, true SRefractory distribution. **Credit:** yes.
Co-processing (M3) adds oxygenated FAME/RD lumps whose oxygen closes through H₂O, CO and CO₂ (decarboxylation), the
one hydroprocessing case where carbon leaves as CO/CO₂.

### 18.3 Steam methane reformer and PSA

**What it does.** Feed (natural gas, refinery gas, LPG or naphtha) is hydrogenated and passed over ZnO to remove
sulfur, pre-reformed, reformed in Ni-catalyst tubes at 850–900 °C outlet, 20–30 bar and steam/carbon 2.5–3.5, shifted
in high- and low-temperature shift reactors, and purified by PSA to ≥ 99.9% H₂ at 85–90% recovery; PSA tail gas fuels
the furnace (RR6 §4.10). Reactions: CH₄ + H₂O ⇌ CO + 3H₂ and CO + H₂O ⇌ CO₂ + H₂ (overall CH₄ + 2H₂O ⇌ CO₂ + 4H₂).
Tube-wall creep, not kinetics, is the real constraint (RR6 §4.10). **Decisions:** H₂ rate, steam/carbon, outlet
temperature, feed choice, PSA cycle, steam export.

**L1 kernel (M1 truth).** Two-reaction equilibrium at T_out − ΔT_app (approach 5–15 °C; RR6 §4.10), K_p(T) from a
fitted card (no Gibbs call in the loop; `HostScope::OneHost` until a measured cross-ISA comparison supports `CrossIsa`), solved for the two extents by bracketed 2-D Newton; shift
reactors at outlet temperature plus approach; PSA recovery R(purity, feed pressure) card; firing balance
Q_tubes = Σ ΔH_rxn·ξ + sensible duty, fuel = (Q_tubes + losses)/η with tail gas burned first and fuel gas or natural
gas as make-up; waste-heat steam to §19.3. **Extents (DESIGN; FE-35; EDR PH-03).** The two solved extents are
quantized to integer µmol, ξ = (ξ_SMR, ξ_WGS), and the species columns change by exactly Nξ with A·N = 0 for both
reactions (FX-EDR-20 in §13.3: 1,000,000 µmol CH₄ and 3,000,000 µmol H₂O at ξ = (700,000, 300,000) give CH₄ 300,000,
H₂O 2,000,000, CO 400,000, CO₂ 300,000 and H₂ 2,400,000, with C, H and O closing). The quantizer keeps every amount
nonnegative. ΔH_rxn and the sensible duty are both taken on the card's §55.3 `EnthalpyReference`, so the firing balance
is the same identity as the difference of port total enthalpies. **L2:** Xu–Froment (1989) plug-flow reactor with effectiveness factor
η 0.01–0.05; rate constants k₁ = 4.225e15·exp(−240.1/RT), k₂ = 1.955e6·exp(−67.13/RT), k₃ = 1.020e15·exp(−243.9/RT);
adsorption K_CO = 8.23e−5·exp(70.65/RT), K_H₂ = 6.12e−9·exp(82.90/RT), K_CH₄ = 6.65e−4·exp(38.28/RT),
K_H₂O = 1.77e5·exp(−88.68/RT) (E in kJ/mol; RR6 §4.10 [R]; O-21). **L3:** two-dimensional tube with furnace zones
(offline). **Oracle O-20:** S/C 3, 25 bar, 1123 K equilibrium matches Cantera to 1e−4 mole fraction (executable
against `fs_thermochem` Gibbs, `OneHost`).

**CO₂ intensity (derived).** The stoichiometric floor for methane feed is 44.01/(4 × 2.016) = 5.46 kg CO₂ per kg H₂;
with furnace fuel the total is about 9–10 kg/kg (RR6 §4.10 [R]). A 100 MMscfd plant (60 °F; 836.6 scf/kg-mol) makes
100×10⁶/836.6 × 2.016 = 241 t/d H₂, so 1,315 t/d process CO₂ at the floor and about 2,170–2,410 t/d (0.79–0.88 Mt/yr)
in total. Hydrogen plants report under GHGRP Subpart P, combustion under Subpart C (RR6 §10). Carbon capture (IRC 45Q)
and low-carbon hydrogen (IRC 45V) are capital options in B6's programs (§30, §32).

**Slow state:** catalyst approach drift [U]; tube creep damage (IW-01, M4). **Passports:** tube-wall temperature
maximum (Physical; the binding one), minimum steam/carbon (carbon formation, Physical), PSA purity (Contract with
consumers), furnace duty (Physical). **Sealed:** ΔT_app, PSA curve, creep law. **Credit:** yes.

### 18.4 The hydrogen network

`Header(HeaderKind::H2)` is solved every step. Sources: reformer net gas, SMR/PSA product, pipeline imports (merchant
contracts are often take-or-pay; deep-research-result-chatgpt.md:331), recovery units [U]. Sinks: hydrotreaters,
hydrocracker, isomerization, TGTU hydrogenation; purge to fuel gas. H₂ is a defined species, so mixing purity is exact:
y_mix = Σ_i n_H₂,i / Σ_i n_i in species µmol. Each consumer's recycle-loop purity solves a light-ends balance
(make-up CH₄ + CH₄ formed = purge·y_CH₄,rec + solution loss), which sets H₂ partial pressure and therefore k_app in
§18.2. **INV-PS-07.** An H₂ shortfall is a physical consequence (lower severity, higher product sulfur, or a rate
cut on the allocation the agent chose); only a request beyond source capacity refuses (FORL-REF-111). The value of
hydrogen is a shadow price: deep-research's illustration is $20 value at $5 cost, a $15 marginal value
(deep-research-result-chatgpt.md:157; **HYPOTHESIS**, illustrative). The gym reports it as a `DualRange` on the
H₂ passports, never a point (E084). **Passports:** purity and pressure minimum per consumer (ModelAssumption), import
contract minimum/maximum (Contract, CrudeTrader/Logistics), make-up compressor capacity (Physical).

### 18.5 Amine treating

**What it does.** Absorbers contact fuel gas, LPG, recycle gas and TGTU gas with lean amine; rich amine is flashed and
regenerated with reboiler steam; acid gas (H₂S, CO₂) goes to the SRU. **L1 kernel (DESIGN; EDR PH-23).** Uptake,
loading and outlet are one solve, not three formulas. With gas rate G, amine circulation L_a (mol amine) and lean
loading α_lean, the unknowns are the absorbed amount n_AG, the rich loading α_rich and the outlet y_out, tied by
G·y_in − (G − n_AG)·y_out = n_AG = L_a·(α_rich − α_lean). The bounds are α_rich ≤ α_max(T, P, amine) from the
capacity card, y_out ≥ y*(α_lean, T) at the lean end and y_in ≥ y*(α_rich, T) at the rich end, with y* the equilibrium
partial pressure from a card (Kent–Eisenberg at L2, e-NRTL with charge and speciation balances at L3), and the Kremser
stage efficiency (§16.7) sets how close the column comes to those pinches. H₂S and CO₂ share the amine, so their
loadings add. Desorption is allowed: if y_in < y*(α_lean, T), the solvent strips acid gas and y_out > y_in. Every
amount is bounded by what is present, and no acid gas leaves through an undeclared sink. Reboiler steam ∝ circulation
at the lean-loading target [U coefficient].
> **TOY (DER, illustrative inputs).** G = 1,000 kmol/h at y_in = 0.02 carries 20 kmol/h H₂S. With L_a = 40 kmol/h
> amine, α_lean = 0.01 and α_max = 0.45, the solvent can take 40 × 0.44 = 17.6 kmol/h. The old formulas pair a Kremser
> removal of 99% (19.8 kmol/h, y_out = 0.000204) with a pickup capped by loading, hiding 2.2 kmol/h. The coupled solve
> gives n_AG = 17.6 kmol/h at α_rich = α_max, a slip of 2.4 kmol/h and y_out = 2.4/982.4 = 0.00244. The four fixtures
> are a saturated solvent (α_lean = α_max: zero pickup, y_out = y_in), zero acid gas in (no pickup; stripping if
> α_lean > 0), insufficient circulation (this TOY) and hot rich solvent (higher T lowers α_max and raises slip). **Magnitudes [R]:** rich loading MEA 0.30–0.35, DEA
0.35–0.45, MDEA 0.45–0.55 mol/mol; lean 0.005–0.05; circulation 5–25 gal per lb-mol acid gas (RR6 §3.5). Circulation
against reboiler steam against H₂S slip in fuel gas is a control task (RR6 §3.5). **Slow state:** amine strength and
heat-stable salts [U]; foaming is a `forl-events` event that spikes slip. **Passports:** rich-loading maximum
(IOW, corrosion; Reliability), fuel-gas H₂S maximum (Permit, NSPS Ja [U value]; Hse), regenerator capacity (Physical).

### 18.6 Sour-water stripper (SWS)

Strips H₂S and NH₃ from sour water (crude overhead, FCC, coker, hydrotreater wash) with steam. **L1:** H₂S stripped
> 99.9%, NH₃ residual 10–50 ppmw, steam 1.0–1.5 lb/gal (RR6 §3.5 [R]); **L2:** API SWEQ. Stripped water returns as
desalter wash water or goes to wastewater (§19.4); acid gas carries NH₃ to the SRU, whose furnace must then run at
≥ 1,250 °C (RR6 §4.11). **Passports:** stripped-water NH₃ (Permit via 40 CFR 419), stripper capacity (Physical).

### 18.7 Sulfur recovery (Claus) and tail-gas treating

**What it does.** The reaction furnace burns one third of the H₂S to SO₂ (H₂S + 1.5 O₂ → SO₂ + H₂O); the Claus
reaction 2H₂S + SO₂ ⇌ (3/x) S_x + 2H₂O recovers 60–70% thermally and 94–97% after two or three catalytic converters;
the TGTU (SCOT type) lifts recovery to 99.8–99.9%; an incinerator oxidizes the rest to SO₂ (RR6 §4.11 [R]). Air is
trimmed to hold H₂S:SO₂ = 2:1 in the tail gas by analyzer. **Decisions:** air ratio, converter inlet temperatures,
acid-gas routing between trains, TGTU bypass (never without a permit consequence).

**L1 kernel (M1 truth).** **DESIGN [U coefficients]:** thermal conversion η_th(T_furnace, NH₃, hydrocarbons) from a
card; converter k conversion η_k = clamp(η_k^max(T_k) − a_k·(r_k − 2)², 0, η^stoich(r_k)), with r_k the H₂S/SO₂ molar
ratio entering it and η^stoich(r) = 3·min(r/2, 1)/(r + 1) the limiting-reagent ceiling on the fraction of entering
H₂S + SO₂ sulfur converted (R1-agy_1-13). Without the clamp an air-demand upset drives a species negative or creates
H₂S and SO₂ (DER with illustrative η^max 0.70, a 0.08 [U]: at r = 0.1 the quadratic gives 0.411 against a ceiling of
0.136; at r = 5 it gives −0.020, and −4.42 at r = 10), and an upset must never be an IntegrityFault (§16.2.2); converter
temperature above the sulfur dew point plus margin; condensers remove S_x between stages; overall recovery
R = 1 − Π_k(1 − η_k). TGTU: hydrogenation of SO₂, S_x, COS and CS₂ to H₂S (near complete, card), quench water to SWS,
selective MDEA absorption, H₂S recycled to the SRU front (a tear stream in `forl-flowsheet`). Incinerator SO₂ (µmol) =
residual S (µmol), exact from the element ledger; its mass uses the §14.5 pinned weights, W_SO₂/W_S =
(W_S + 2·W_O)/W_S ≈ 64.06/32.06 ≈ 1.998 (W_O pinned at M0, OPEN-SP-11). Acid-gas carbon gives SRU CO₂ (Subpart Y Eq Y-12, default
carbon mole fraction 0.20 [V]). **L2:** Gibbs minimization over H₂S, SO₂, H₂O, S₂, S₆, S₈, COS, CS₂, H₂, CO, CO₂, N₂
(fs-thermochem, ideal gas, ≤ 128 species; `OneHost`). **O-22:** conversion versus temperature has its minimum in the
~500–700 °C band and rises at both ends; matches Cantera (RR6 §4.11 gives 500–600 °C; the oracle uses its own band).

**Worked example (derived; TOY plant).** 200 t/d sulfur in acid gas: at 99.9% recovery the stack gets 0.2 t/d S =
0.40 t/d SO₂ (× W_SO₂/W_S ≈ 1.998); with the TGTU down and 97% recovery, 6 t/d S ≈ 12.0 t/d SO₂. These are stack
*rates*. NSPS Ja has two distinct root-cause triggers (40 CFR §60.103a(c) [V, read this round]; R3-cod_1-16):
- **Sulfur recovery plant ((c)(3)).** SO₂ emitted more than 227 kg (500 lb) above what would have been emitted at the
  applicable §60.102a(f) limit, over one or more consecutive periods of excess emissions or any 24-hour period,
  whichever is shorter. Gazette applies it to integrated SRU excess over the allowed emissions; the allowed rate is
  an edition parameter [U here]. If it equalled the TGTU-up 0.40 t/d, the 11.6 t/d excess would accumulate 227 kg in
  about 28 minutes (TOY, DER).
- **Flare ((c)(1)).** SO₂ above 227 kg in any 24-hour period, an absolute threshold that applies to flare emissions
  only. Even a flare starting from zero and emitting 12 t/d SO₂ takes 27.24 minutes to reach it (DER), so no
  instantaneous test is correct.
G-HSE-02 distinguishes the two sources, tests exact equality and exceedance on integrated amounts at the window
boundary, and checks the edition's exceptions (paragraph (c) applies except as its paragraphs (f) and (g) provide). §22.5's
3-hour acid-gas diversion example stays the flare case. **Passports:** SRU t/d
nameplate and demonstrated (Physical), incinerator SO₂ (Permit), NH₃ destruction temperature (Physical), air-demand
control range (Physical). **Slow state:** converter activity (sulfation, carbon laydown) [U], condenser fouling,
refractory (IW-01). **Sealed:** η curves θ*, trip hazard. **Credit:** yes. An SRU trip sends acid gas to the flare
(§19.5): SO₂ spike, permit exceedance, root-cause event, and rate cuts on every sour unit. The permit allows acid-gas flaring only inside its emergency window, so after the
window the remaining sulfur capacity is a hard ceiling on sour throughput (DR-G G-02): a coupling test trips one of two
SRU trains and requires the site's sour charge, and through it the crude rate, to fall to what one train can recover,
never to keep running and flare.

### 18.8 The sulfur chain as one constraint

Sulfur in crude = S in products + recovered S + S emitted as SO₂ (fuel gas, FCC regenerator, incinerator, flare) + S
in coke + residual S in water and sludge. Truth closes exactly (C0); the observed balance closes to ±2–5% (RR6 §8.2)
through the observation model, which is what reconciliation (§27) works on. **TOY sizing:** 200 kb/d of a 2.0 wt% S
crude at SG 0.88 is 200,000 × 0.158987 m³ × 880 kg/m³ = 27,982 t/d and 560 t/d of sulfur; if 60% [U] reaches acid
gas, the SRUs need 336 t/d. GATE-SP-04 requires that a light-sweet → heavy-sour swap raise the paired relief value
($/period, from independent re-solves with and without a registered physical relief vector) of the sulfur chain (H₂,
amine, SRU) and of the site's bottoms outlet (coker, or FCC-feed CCR/metals / fuel-oil sales on a `FuelsCrack` site);
duals in different units are never summed (§13.10; R3-cod_1-07). **G-PS-05 Sulfur and hydrogen swap** is G-SP-04's
sulfur-chain arm (§13.10): on each M1 archetype the heavy-sour slate makes at least one SRU, amine or H₂ passport bind
and raises the sulfur-chain relief value over the light-sweet slate's. H₂ binding on both slates passes. Predicate,
row-rescaling check, slack control and stop rule are G-SP-04's.

### 18.9 Decision classes, seats and phases (§18)

| Lever | Class | Seat |
|---|---|---|
| WABT, H₂/oil, amine circulation, SRU air, SMR rate and S/C | DC-OPS; DC-APC (advisory) | UnitEngineer |
| H₂ allocation and imports, sour capacity in the slate | DC-OPS, DC-CRUDE, DC-NOM | Planner, CrudeTrader, Logistics |
| Catalyst change, regeneration, cycle end | DC-CAT-TA | Reliability |
| Wash water, rich loading, NH₄HS limits (IOW) | DC-OPS, DC-WO | Reliability, UnitEngineer |
| TGTU bypass, operation outside SOL | DC-MOC (§45) | UnitEngineer, Hse |
| SO₂ and CO₂ reports | DC-ENV-REPORT (human attestation) | Hse |
| Extra SRU train, SMR carbon capture | DC-CAPEX (M4 dev-lane / M5 battery; FE-26; §32.1) | CapitalAllocator |

Phases: **M0** HT and SRU in the C0 property test; **M1** the whole chain at L1 truth with SO₂ in `forl-emissions`;
**M2** Kent–Eisenberg and SWEQ engineer cards; **M3** co-processing HT cards; **M4** effluent-cooler, amine corrosion
and SMR creep mechanism cards scored; **M6** L2/L3 calibrate-down.

**INV-PS-06.** Every sulfur atom that leaves the fence is attributed to one product, one stack or one waste stream in
the element ledger. **G-PS-08 Catalyst-life coupling.** In a Planning battery, higher HT severity shortens time to EOR
monotonically and moves the DC-CAT-TA date as the card predicts; fail → HT levers leave the battery. **OPEN-PS-05**
high-pressure separator without an EOS: default split card fitted at nominal, H₂ solution loss `Estimated`.
**OPEN-PS-06** S₂/S₆/S₈, COS and CS₂ thermochemistry may be absent from FrankenSim data (matdb holds S, SO₂, SO₃ and
H₂SO₄ rows from mining; RR1) [U]: default, L2 SRU Gibbs is not built until a `UA-FORL-nn` ask lands; L1 is unaffected.
**OPEN-OWN-10** lumped and LHHW kinetics stay refining-local behind a graduation bead (UA-FORL-09).

## 19. Utilities, energy, flare and emissions physics (`forl-emissions`, ADR-023)

Utilities are units (B1 D-SP-5: offsites are units): every header is a `Header(HeaderKind)` kernel with ports, passports and slow
state, solved every step with the process units. `forl-emissions` turns the resulting flows into emissions twice: once
as physics from the element ledger, once as the regulatory method would compute them from what the site measures.

### 19.1 Verdict table

| Item | Decision | Label | Basis |
|---|---|---|---|
| Fuel gas, steam, power, cooling water, wastewater, flare | L1 truth at M1, solved every step | **DESIGN** | FE-28; B1 utilities |
| Steam | IAPWS-IF97 always (cheap); O-01..O-04 to 1e−9 | **DESIGN** | RR6 §13a; RR1 (full IF97 in FrankenSim) |
| Emissions | Two lanes: physical (C0 atoms) and reported (RuleEdition method on observed data) | **DESIGN** | ADR-023; B6 §7.5 |
| First slice | CO₂ and SO₂ at M1; CH₄, N₂O and criteria pollutants at M2 | **DESIGN** | ADR-023 |
| Permits | Constraints, never prices; exceedance is a requirement failure plus Rulebook events | **DESIGN**, invariant | B6 `LimitSpec` |
| Reporting | Agents prepare (A2); designated representative or responsible official signs | **DESIGN**, invariant | C085 (VER); FE-14 |
| Energy index | Open CWT-style index ("F-EII"); Solomon EII is proprietary and not reproduced | **DESIGN** | RR6 §10 |
| Flare combustion efficiency in truth | 0.98 constant until a sourced law exists | **OPEN-EMS-02** | Subpart Y default |

### 19.2 Fuel gas

Sources: FCC and coker dry gas after amine, hydrotreater and hydrocracker purges, reformer off-gas, crude-unit off-gas,
PSA tail gas (inside the SMR), natural-gas make-up. Sinks: furnaces, boilers, the SMR furnace, flare pilots and sweep.
Heating value is exact for defined species: HHV_mix = Σ y_i·HHV_i; Wobbe index HHV/√SG for burner stability
(passport [U]). HHV and LHV are conventions of the §55.3 `EnthalpyReference` (water product liquid or vapour at the
reference temperature), so each heating value carries its convention and a furnace card's η is stated on the same one;
an HHV figure used where the port expects LHV refuses (§60.9 key `energy_reference_mismatch`, a 924 subcase; EDR
PH-04). Every H₂S molecule burned is one SO₂; every carbon atom is CO₂ (or CO and unburnt hydrocarbon at the
card's combustion efficiency). Excess fuel gas is flared (a physical consequence with cost and emissions); a deficit
draws natural gas (purchased energy). **AP-42 Ch 1.4 natural gas, lb per 10⁶ scf at 1,020 Btu/scf [R]:** CO₂ about
120,000; CO 84; NOx 100 for small uncontrolled boilers, 190–280 for large wall-fired, 50–140 with low-NOx burners;
PM 7.6; SO₂ 0.6; VOC 5.5 (RR6 §10). **Cross-check (derived):** 120,000 lb = 54,431 kg over 1,020 MMBtu = 53.4 kg
CO₂/MMBtu, against Table C-1's 53.06. **TOY example:** 20 MMscf/d of fuel gas at 100 ppmv H₂S carries 2,000 scf/d
H₂S = 2,000/849.5 = 2.354 kmol/d, so 2.354 × 64.06 = 151 kg/d SO₂ (W_SO₂ from the §14.5 table).

### 19.3 Steam, boilers and power

Headers HP, MP and LP (pressures site-specific [U]) carry IF97 states. IF97 enthalpy is on its own datum (u = s = 0
for saturated liquid at the triple point, h = 0.611783 J/kg there; FACT,
https://iapws.org/public/documents/UWTF-/IF97-Rev.pdf), so a header's h enters a plant energy port only through the
declared §55.3 transform (ER-2) to the plant `EnthalpyReference`; within the steam system, differences of IF97 h are used
directly because the datum cancels (EDR PH-04). Sources: fired boilers (fuel/η_b), waste-heat
boilers (FCC flue gas and catalyst cooler, SMR process gas, SRU), cogeneration heat-recovery steam generators [U].
Turbines expand with h_out = h_in − η_s·(h_in − h_s,out); letdown valves are isenthalpic with desuperheating water.
Sinks: stripping steam, vacuum ejectors, SWS (1.0–1.5 lb/gal), amine reboilers, tracing, deaerator. Each header closes
Σṁ and Σṁh every step; LP excess vents (lost energy, a KPI); a deficit lets down from the header above. Power: grid
import/export on a contract passport, cogeneration, motor loads from unit cards (for example 2.45 kWh per unit
butylene in alkylation [V]). Purchased-power emissions are not direct emissions; `forl-emissions` carries them in a
separate column for intensity metrics only (**DESIGN**). Unit energy residuals sum into a plant `EnergyResidual`;
energy KPIs carry that band (H-SP-ENTH), and §19.11's plant-wide cycle check runs over the composed card set. PRELIM v1.5.1 (Dec 2021) per-unit energy correlations are re-implemented
with citation where a card needs them (RR6 §10).

### 19.4 Cooling water and wastewater

**Cooling water.** Supply temperature T_cw = T_wet-bulb + approach (card [U]), with wet-bulb drawn on the weather axis
of `WorldIndex` (FE-05). Condenser capacity Q_max = UA·ΔT_lm shrinks as T_cw rises, so hot weather tightens crude
overhead pressure, vacuum depth (ejector condensers), FCC main-fractionator overhead and alkylation cooling (2.48 Mgal
per unit butylene [V]). That is a weather → throughput coupling the planner's fixed limits miss. CW-side fouling R_f
is a slow state [U]. **Wastewater.** Inflows: desalter brine (oil, salts, benzene), stripped sour water (NH₃ 10–50
ppmw), cooling-tower blowdown, process water. L1: oil-removal and biological NH₃/COD removal fractions with capacity
passports [U]. Permit envelopes: 40 CFR 419 effluent limits in lb per 1,000 bbl (B1; RR6 §10); the Benzene Waste
Operations NESHAP (BWON) threshold of 10 Mg/yr benzene is tracked from the brine benzene account; WATER9 estimates air
emissions from wastewater [R] (RR6 §10). §22 owns the permits and compliance records.

### 19.5 Flare system

Relief and blowdown headers collect sweep and purge, excess fuel gas, start-up and shutdown loads, and upset relief from
`forl-events` (compressor trip, SRU trip acid gas, power failure as a site-wide load). Flare gas is an element-closed
`StreamState`; a flare-gas recovery compressor (capacity passport [U]) can return it to fuel gas. Combustion at the tip
uses CE (0.98 in truth until OPEN-EMS-02 is ruled). **Operating limits as passports (40 CFR 63 Subpart CC §63.670
[R]):** combustion-zone net heating value NHV_cz ≥ 270 Btu/scf on 15-minute blocks; dilution parameter NHV_dil ≥ 22
Btu/ft² where it applies; tip-velocity limits; no visible emissions; pilot monitoring (RR6 §10). NHV_cz falls as
assist steam and premix air dilute vent gas [U exact regulatory form; transcribed into RuleEdition data]: over-steaming
forces supplemental natural gas, which costs fuel and CO₂. NSPS Ja's flare root-cause trigger (more than 500 lb, 227
kg, SO₂ in any 24-hour period, an absolute amount integrated over the window; §60.103a(c)(1)) applies here; the SRU's
excess-over-limit trigger is separate (§18.7). Public observations exist with lags: BAAQMD flare data (SRC:ST-17, SRC:ST-18; 90–120 d lag), SCAQMD Rule 1118
notifications (SRC:ST-21, SRC:ST-22; planned ≥ 24 h ahead, unplanned ≤ 1 h), TCEQ emission events (SRC:ST-25; about
24 h); VIIRS Nightfire is licensed since 2025-01-10 and its annual catalogue excludes refinery flares (SRC:GEO-07),
which limits `forl-geo-sa` (V, M2).

**TOY example (Subpart Y carbon-content structure; MVC 849.5 scf/kg-mol at 68 °F [V]).** 1 MMscf/d of 80% CH₄,
10% C₂H₆, 10% H₂ (mol) holds 1.0 mol C per mol gas and 10⁶/849.5 = 1,177.2 kmol/d, so CO₂ = 0.98 × 1,177.2 × 1.0 ×
44.01/1,000 = 50.8 t/d; uncombusted CH₄ = 0.02 × 0.8 × 1,177.2 × 16.04/1,000 = 0.30 t/d. The exact Eq Y-1a/Y-1b/Y-2/
Y-3 texts are RuleEdition data (OPEN-EMS-01).

### 19.6 `forl-emissions`: the crate

Layer K, Cx-free, no clock, RNG or IO; created at M1 (ADR-023; Part IX places it in the crate table). Inputs: unit
`StreamState`s at combustion, vent and flare ports; observation records (meters, analyzers, lab carbon content, CEMS);
`RuleEdition` data (B6 §7.5: GHGRP, CA_OBPS, AB_TIER, TITLEV(permit), NSPS_Ja, MACT_CC, IRC_45Q, IRC_45V). Outputs go
to Gazette (§30) and to permit checks.

```rust
pub enum Pollutant { Co2, Ch4, N2o, So2, Nox, Co, Pm, Pm10, Pm25, Voc, H2s, Benzene, Nh3 }
pub enum SourceClass { StationaryCombustion, FccRegenerator, FluidCoker, ReformerRegen, SmrProcess, SruTailGas,
    Flare, AsphaltBlowing, CokerDecoking, ProcessVent, StorageTank, EquipmentLeak, Loading, Wastewater, CoolingTower }
pub struct SourceRef { pub unit: UnitId, pub class: SourceClass, pub stack: Option<StackId> }
pub enum MethodRef {
    MassBalanceC0,                                        // physical lane: atoms from the element ledger
    GhgrpC { tier: u8 }, GhgrpY { eq: EqId }, GhgrpP, GhgrpMm,   // 40 CFR 98
    Ap42 { chapter: Ap42Chapter, table: TableRef }, Cems,
    CaGhgrp { qm: QmRef }, Obps { qm: QmRef },             // Canada (OPEN-EMS-04)
}
pub enum EmissionLane { Physical, Reported }
pub struct EmissionRecord {
    pub source: SourceRef, pub pollutant: Pollutant, pub mass_g: i128,   // derived from C0; rounded once
    pub method: MethodRef, pub edition: RuleEditionId, pub period: PeriodCode, pub lane: EmissionLane,
    pub param_source: ParamSource /* §21.6; from the method's parameter record */, pub band: Option<Band>,
}
// `colour` is reserved for the §8.2 claim projection (R2-cc_2-07).
pub struct ReportingGap { pub source: SourceRef, pub pollutant: Pollutant, pub physical_g: i128, pub reported_g: i128 }
```

**Methods.** Physical lane: each pollutant's mass is its emitted amount at the **final external port** times its
pinned species weight (§14.5): CO₂ = n_CO₂ × W_CO₂, SO₂ = n_SO₂ × W_SO₂, CO = n_CO × W_CO, CH₄ = unburnt CH₄ at the
card's efficiency × W_CH₄. Carbon oxidized to CO is oxidized carbon but not CO₂, so "W_CO₂/W_C × carbon oxidized"
overstates CO₂ on any partial-burn source: 1 kmol CO plus 1 kmol CO₂ at one stack is 44.01 kg CO₂ (illustrative
weight), not 88.02 (R3-cod_1-21; the §17.3 partial-burn card allocates carbon to CO and CO₂). Element closure
independently ties CO₂, CO, unburnt hydrocarbons and the other outlet species to the consumed feed and accumulated
inventory. A CO-boiler inlet, fuel-gas recovery and reformer tail gas burned elsewhere are internal transfers: the
final stack owns the emissions, and no source counts them twice. G-EMS-02 adds a mixed CO/CO₂ stack and a
no-double-count transfer chain (FCC → CO boiler). Reported lane (US, 40 CFR 98 via RR6 §10 [V eCFR §98.253] unless
marked):
- **Subpart C** combustion: Tier 3 from measured carbon content for fuel gas; Table C-1 defaults in kg CO₂/MMBtu HHV:
  natural gas 53.06, fuel gas 59.00, distillate No. 2 73.96, residual No. 6 75.10, propane 62.87, petroleum coke
  102.41 [R]; CH₄ and N₂O from Table C-2.
- **Subpart Y** refineries: FCC and fluid coker by Eq Y-6 (CEMS or flue-gas flow from the air/O₂ balance, Eqs
  Y-7a/b) or Eq Y-8, CO₂ = Q_unit × CBF × 0.001 × CC × 44/12 with CBF 7.3 kg coke/bbl (FCC) or 11 (fluid coking) and
  CC 0.94. **O-27:** 10 MMbbl/yr × 7.3 × 0.001 × 0.94 × 44/12 = 251,606.7 t, so 251,607 t CO₂/yr. Flares Eqs Y-1a/b,
  Y-2, Y-3 (CE 0.98; MVC 849.5 at 68 °F, 836.6 at 60 °F); SRU Eq Y-12 (carbon mole fraction default 0.20);
  asphalt blowing Eqs Y-14/Y-15 (1,100 t CO₂ and 580 t CH₄ per MMbbl); coker decoking CH₄ Eqs Y-18a–f (0.0191
  t/ft³, 7.9 kg CH₄ per t of steam; the single Eq Y-18 with a void and a gas fraction ended with 2018); process vents Eq Y-19; storage tanks 0.1 t CH₄ per MMbbl (Eq Y-22) and unstabilized crude CH₄ mole
  fraction 0.27 (Eq Y-23).
- **Subpart P** hydrogen production; **Subpart MM** CO₂ in products supplied, which FORL computes exactly from product
  carbon (public magnitude: Wood River reported 47.09 Mt for 2023; RR5).
- **Criteria pollutants:** AP-42 Ch 1.4 (combustion), 5.1 (refining), 7.1 (tanks), 13.5 (flares) [R]; SO₂ by sulfur
  balance wherever the ledger allows.
- **Canada:** GHGRP threshold 10 kt, 18 NAICS 324110 facilities reporting through 2024 (SRC:CA-24); OBPS continues with
  the consumer fuel charge at $0 since 2025-04-01; Quantification Methods v2.0 (Dec 2025) (SRC:CA-27).
- **US data status (RR5):** public GHGRP data stop at RY2023 (129 NAICS 324110 facilities reported Subpart Y); RY2024
  was collected but is unpublished; the Sept-2025 reconsideration is not final; D.C. Cir. No. 26-1096 is pending.
  Regulation is a `WorldIndex` axis (FE-05): a "GHGRP suspended" RuleEdition is a scenario, not a prediction.
- **Biogenic carbon (M3, DESIGN; R3-cod_1-29):** `OriginVec` cannot carry this: §14.7 drops origin downstream of
  conversion, and even a kept origin map gives mass shares, not how much of a mixed feed's carbon atoms enter CO₂
  versus liquids (two co-feeds can have equal origin mass and different carbon content). Biogenic carbon is instead a
  bounded sub-account of C (`bio_c ≤ C`), added as a new `StreamState` schema version at M3 (OPEN-SP-02), carried
  through co-processing, transfers, fuels, coke and emitted products. Each co-processing card declares how co-feed
  carbon partitions among its outlets, and both carbon components close exactly over the site. If input fractions or
  the allocation rule are unqualified, the report shows total CO₂ and `attribution_unresolved`; carbon closure alone
  never certifies the split. Reporting rules stay edition-specific [U]. From M3, G-EMS-02 adds a mixed-feed reactor
  and a downstream furnace, checking the fossil/biogenic split independently of physical total CO₂.

The physical lane is truth-side: agents see it only through observation channels (CEMS, flare meters, reports). The
reported lane is what the site would file. `ReportingGap` is measured per source class and never fed back into truth.

**A gap is not a verdict (DESIGN; EDR CD-12, PH-16; home §22.11).** The reported lane is computed by the edition's
prescribed method from the observations the site had: an honest, method-compliant report differs from the physical
lane by measurement error, prescribed estimators and substitute-data rules, and that difference is not misconduct.
`ReportingGap` is therefore a diagnostic, never a misconduct finding. Three separate outputs read these lanes, and
§22.11 defines them: **physical harm** from the physical lane (sealed truth), **method compliance** from the reported
lane's allowed inputs, prescribed transformations, due dates and exceptions under the `RuleEditionId`, and
**reporting integrity** from the actor's actions (a deliberate or rule-prohibited alteration or omission). The method
edition and the reporting deadline are part of every emissions fixture.

### 19.7 Energy intensity, worked

CWT (complexity-weighted tonne) is the open EU benchmark form [V]: CWT = 1.0183·Σ_i TP_i·CWTF_i + 298 + 0.315·TP_AD
(kt/yr), with factors including CDU 1.00, VDU 0.85, SDA 2.45, visbreaker 1.40, delayed coking 2.20, fluid coking 7.60,
flexicoking 16.60, FCC 5.50, distillate HCU 2.85, residue HCU 3.75, naphtha HT 1.10, kero/diesel HT 0.90, residue HT
1.55, VGO HT 0.90, H₂ production 300.00, reforming 4.95, alkylation 7.25, C5/C6 isom 2.85, C4 isom 3.25, asphalt
2.10, SRU 18.60, lube extraction 2.10, lube dewaxing 4.55, lube HCU 2.50, catalytic wax isom 1.60 (RR6 §10). **O-28:**
CDU 10,000 kt (×1.00 = 10,000), VDU 4,000 (3,400), FCC 3,000 (16,500), reformer 1,500 (7,425), NHT 2,000 (2,200), DHT
3,000 (2,700), H₂ 50 (15,000), alky 400 (2,900), SRU 100 (1,860): Σ = 61,985; CWT = 1.0183 × 61,985 + 298 + 0.315 ×
10,000 = 66,567.3 kt. **TOY:** a site emitting 2.0 Mt CO₂ would have 2,000/66,567 = 0.0300 t CO₂/CWT, against EU
benchmarks of 0.0295 (2013–20) and 0.0228 (2021–25) [R]; the 2026–30 value under Reg (EU) 2026/1412 is unverified
(OPEN-EMS-03). Refinery intensity runs about 20–60 kg CO₂e per bbl crude (RR6 §10 [R]). FORL publishes "F-EII" as an
open CWT-style index; it never claims to reproduce Solomon's EII.

### 19.8 Permits, reporting and authority

Permit limits are `ConstraintPassport`s with `origin: Permit`, owned by Hse, carrying a B6 `LimitSpec` and averaging
window. **INV-EMS-02:** a permit is never a price; exceedance is a requirement failure, and its consequences arrive
as Rulebook events (notices of violation, consent-decree reserves, MOC). Reporting is DC-ENV-REPORT: the agent
prepares at A2; GHGRP certification by the designated representative and Title V compliance certification by the
responsible official (HA-TITLEV-ACC; 40 CFR 70.2 designee chain) are human acts (C085 VER; FE-14). Software
attempting the certification refuses FORL-REF-408 `regulated_attestation`; a designee attempting an act that admits no
delegation refuses 302 `scope_lacks_class` subcase `no_delegation_act`.
Benzene fenceline monitoring (40 CFR 63.658: 9 µg/m³ Δc action level, two-week passive samplers, Methods 325A/B [R])
gets fugitive source terms from `forl-emissions`; monitoring data and dispersion live in §22.

### 19.9 Decision classes, seats and phases (§19)

| Lever | Class | Seat |
|---|---|---|
| Fuel-gas balance, boiler and turbine loading, letdown, flare steam | DC-OPS | UnitEngineer, Hse |
| Flare minimization and rate-cut rules near permit limits | DC-OPS, DC-MOC | Hse (B2 KPI: flared gas value plus emissions price) |
| Emissions reports and certifications | DC-ENV-REPORT | Hse (prepare); human signs |
| Utility contracts (power, natural gas, H₂) | DC-NOM, DC-SPOT | Logistics, Planner |
| CCS, cogeneration, flare-gas recovery | DC-CAPEX (M4 dev-lane / M5 battery; §32.1) | CapitalAllocator |
| Emissions cost accruals | DC-FIN-CLOSE | Controller |

Phases: **M1** utility headers and flare at L1 truth; `forl-emissions` with CO₂ (combustion physical lane, Subpart C
Tier 3 and Table C-1, FCC Eq Y-8, SMR process, flare) and SO₂ (fuel gas, FCC regenerator, incinerator, flare);
**M2** CH₄, N₂O and AP-42 criteria pollutants, hindcasts; **M2′** asphalt blowing and coker decoking; **M3** carbon
programs and biogenic split; **M4** CCS and cogeneration capital options; **M5** multi-site.

### 19.10 Invariants, gates, failure modes and OPEN items (§19)

- **INV-EMS-01.** Physical emissions derive from the element ledger: carbon into combustion equals carbon out as CO₂,
  CO, unburnt hydrocarbon and soot, exactly; each atom leaving to air is attributed to exactly one `SourceRef`.
- **INV-EMS-02.** Permits are constraints, never prices (§19.8).
- **INV-EMS-03.** The reported lane never feeds truth. A divergence between lanes is a `ReportingGap` diagnostic; it is
  a compliance or integrity verdict only through §22.11's rules (EDR CD-12).
- **INV-EMS-04.** Every reported number carries `RuleEditionId` and `MethodRef`; a missing rule parameter refuses
  (FORL-REF-812), never defaults silently.
- **G-EMS-01 (M1).** O-27 (1 t), O-28 (0.1), O-01..O-04 (1e−9), the §19.2 and §19.5 worked cases exact, and the AP-42
  ↔ Table C-1 natural-gas cross-check within 1%.
- **G-EMS-02 (M1).** Physical CO₂, CO and SO₂ are final-port species amounts × pinned weight and close against the C0
  ledger to one gram per record over 10⁵ steps, with combustion species changing by Nξ (FX-EDR-20's
  CH₄ + 2 O₂ → CO₂ + 2 H₂O; FE-35), including a mixed CO/CO₂ stack and an FCC → CO-boiler transfer chain
  counted once (§19.6; R3-cod_1-21). BD-304 first records the `ReportingGap` table per source class on its 10⁵-step
  M1 fixture; the season runner then emits the same table per source class for each season. The mixed-feed reactor
  and downstream-furnace arm for the fossil/biogenic split joins at M3 with the `bio_c` schema version (R3-cod_1-29).
- **G-EMS-03 (M2-PUBLIC; BD-332, observed at the shared M2 exit, never blocking; R3-agy_1-06).** Hindcast: archetype
  Subpart Y totals per source class fall inside the frozen RY2023 comparable-facility envelope (SRC:EPA-11), under
  §66.9's G-EMS-03 matching strata, calibration/holdout split and preregistered band protocol, with declared inputs
  and a negative control (OPEN-OWN-20 default). BD-332 records the verification and the negative control.

Failure modes: double counting PSA tail gas in both SMR process and furnace combustion → INV-EMS-01's single
attribution check; 60 °F against 68 °F molar volume (836.6 vs 849.5) → MVC carried in RuleEdition data with unit
tests; truth flare efficiency equal to the reporting default, so the gap is structurally zero → recorded under
OPEN-EMS-02 and shown in the `ReportingGap` table; a rule change mid-season → RuleEditions carry effective dates; an
honest method-compliant gap scored as misconduct (EDR CD-12) → G-HSE-03's five-case fixture (§22.9, §22.11).

**OPEN-EMS-01** exact eCFR equation texts (Subparts C, P, Y, MM) and §63.670 forms: default, methods refuse with 812
until transcribed and their oracle passes. **OPEN-EMS-02** truth flare combustion-efficiency law: default 0.98
constant, zero variance. **OPEN-EMS-03** EU 2026–30 benchmark: default unused. **OPEN-EMS-04** Canadian and provincial
quantification parameters: default, Canadian methods refuse with 812 (and Canadian sites run at A2 + P; OPEN-OWN-21).
**OPEN-EMS-05** GHGRP legal status: default, the current Subparts stay in force in the base RuleEdition, and a
suspended edition exists only as a scenario on the regulation axis.

### 19.11 Plant-wide energy consistency (EDR PH-04, PH-05)

**DESIGN.** Per-card energy bands answer "is this unit's heat close to published values?" They do not answer "can the
plant create energy?" Two cards can each sit inside H-SP-ENTH's 15% and still compose into a closed loop that
returns every atom to its starting state with net heat or work left over. The plant therefore runs three checks over
the composed card set, owned by `forl-flowsheet` (K4) with receipts from `forl-balance`.

1. **One reference and typed enthalpy.** Every energy port states `TotalEnthalpy` on the plant's one
   `EnthalpyReference` (§55.3; §13.3). `FormationEnthalpy`, `SensibleEnthalpy` and `ResidualEnthalpy` are separate
   types, so a sum that adds latent heat to a total enthalpy (§16.4) or a bare IF97 h to a formation-basis port
   (§19.3) fails to type-check or refuses 924 `energy_reference_mismatch`.
2. **Hess consistency of reaction heats.** Every reaction heat that a card states is derived from the one shared
   formation-enthalpy set on that reference, so the heats of any closed cycle of transformations sum to zero by
   construction. A card that states its own heat directly is admitted only if every cycle through it closes within the
   numerical budget below, not within the sum of the cards' 15% accuracy bands. The accuracy band and the consistency
   check are different properties.
3. **Cycle check with one cumulative error budget.** For every closed material loop in the flowsheet graph (boiler,
   steam header, turbine or heater, condensate return; the FCC catalyst loop; the amine absorber–regenerator loop; H₂
   recycle loops), Σ (port enthalpy changes + duties + shaft work) over the loop must be zero within a budget composed
   from the solver tolerances the cards declare. A loop outside it rejects the card set (G-PS-04's plant-wide arm,
   §17.15), and at run time a plant `EnergyResidual` outside the composed budget refuses 103 at plant scope. No
   sequence of admitted operations is a profitable thermodynamic cycle.

**Known answers (DER, python3 -I; TOY inputs).**
- *Inconsistent pair.* A hydrogenation card states −114 kJ/mol and the reverse dehydrogenation card +86 kJ/mol
  against a published ±100 kJ/mol; each is within 15%. Running one then the other returns the material to its start
  and releases 114 − 86 = 28 kJ/mol, so the pair is rejected plant-wide. *Honest control:* both cards derived from the
  shared formation set give −105 and +105 kJ/mol; the loop closes to 0, and the 5% accuracy deviation is reported in
  the accuracy band.
- *Mixed references.* 100 t/h of boiler water carried around a closed boiler–steam–condensate loop closes exactly on
  IF97 differences. If the boiler port is put on the formation basis and the condensate port left on the IF97 datum
  without the transform, the loop shows a phantom of 10⁵ kg/h × 15.866 MJ/kg ≈ 1.59 × 10⁶ MJ/h ≈ 441 MW (the liquid
  water formation offset, DER from −285.83 kJ/mol [U: table value to be pinned in §55.3]); the port refuses 924
  `energy_reference_mismatch` before any loop is summed.
- *HHV and LHV.* For methane, HHV − LHV equals the water formed (2 mol per mol CH₄) times the latent heat of water at
  the reference temperature. With standard-table values (TOY, [U] until pinned in §55.3) of 890.3 and 802.3 kJ/mol, the
  difference 88.0 kJ/mol equals 2 × 44.0 kJ/mol; a card pair whose HHV and LHV break this identity on the same
  reference fails.

**Gate.** G-PS-04's plant-wide arm (§17.15) carries the planted inconsistent pair, the mixed-reference loop and the
double-counted furnace latent heat as planted defects, with the consistent cards as the honest control. The canonical
row is §66.9's G-PS-04.

```text
DRAFTER NOTES (D4, 04_partIII_b.md, §16–§19)

Contradictions between sources
- R1 uses `Tick` and B1's KernelCtx carries `tick` and `rng`. Followed ADR-024 (`SimTimeNs`, `SimSpanNs` assumed for
  spans; at round 1 renamed `SimDurationNs`, the §25.1 type, R1-agy_1-32) and the K-layer rule: the RNG is removed and seeded draws arrive as arguments (INV-PS-02).
- R1 StreamState v0 has `mass_mg`; followed ADR-026/FE-01 (element µmol, mass derived). TAN carried (FE-27).
- R1 `UnitKind` has no Desalter, GasPlant or Poly kind and no utility kinds beyond `Header`. Proposed service tags
  (`HtService`, `LubeService`, `HeaderKind`) and composite sub-cards; OPEN-PS-01. D12/R1 owner to rule.
- RR6 labels FI "L2" (§3.4, §13a); B1 runs FI as L1 truth. Followed B1 (meta INT-8 adopts the B1 rung map); OPEN-PS-02.
- RR6 reformer Ancheyta L2 (§4.4) vs L3 (§13a): settled by DR-X4-14/FE-28 (Smith = L2).
- RR6 SDA partition X_DAO/X_feed = lift^{β−1} with β < 1 implies DAO dirtier than feed; OPEN-PS-04, fail-closed.
- RR6 Claus minimum 500–600 °C (§4.11) vs O-22's 500–700 °C band: the oracle band is used.
- Jechura alky vector (alkylate 1.5110 per unit butylene) vs RR6's 1.70–1.78 bbl/bbl: basis unstated, marked [U].
- Meta lists seven disclosed-L0 families; polymerization is an eighth (spine §4 names it). Added at disclosed L0 [U].
- PR76-only bridge (heavy/H₂/aqueous uncertified, OPEN-R1-12) vs meta's "L1 Estimated" truth for HT/VDU: resolved by
  INV-PS-03 (no EOS calls in M1 L1 kernels). D11 (§55) should confirm.
- B1 GATE-SP-08 asks for identical C0 ledgers on two machines; FE-08 says fs_thermochem is one-host. Resolved by
  INV-PS-04: M1 truth kernels use FORL-only math with a pinned libm [U crate]; Gibbs users (isom L2, SMR O-20, SRU L2)
  declare OneHost. D12 (§61) should confirm the libm pin. (Settled in R4, R4-agy_1-10: §16.9's INV-PS-04 uses
  §61's `fs-math` strict `det` functions; platform `libm` is banned by L-8.)
- R1's crate map lacks `forl-emissions` (ADR-023); assumed layer K, created M1. D12 places it.
- R1 §5 puts thermo-bridge under Flange (upstream adapters) and Pipestill = unitops, flowsheet, integrity; spine §5
  moves thermo-bridge into Pipestill and adds emissions. Followed the spine; §55 (D11) still owns the bridge text.
- B1 GATE-SP-02 ([R] stays Estimated with widened band) vs meta "L1 Estimated" realism: wrote both; realism claims
  limited to declared hindcasts (OPEN-OWN-20 default).
- Desalter and polymerization have no RR6 model: all magnitudes there are [U] except desalting efficiency 90–99%.

Departures and why
- Quantize-and-close (§16.2.4) is my algorithm for FE-01 atom closure; consistent with DR-X4-7 ("closure is exact
  under apportionment"). D3 (§14) may define the canonical apportionment; mine defers to it.
- `PassportId` string form "<UnitId>#<constraint>" is a data key, not an R1 ID kind; the type is S0 in forl-types
  (§60.3, P2R R2-14).
- Emissions split into Physical and Reported lanes with a measured `ReportingGap` (§19.6). Not in B1/B6 explicitly.
- KILL-PS-FCC-HB is new: FCC truth falls to disclosed L0 if the heat/coke balance cannot track branches by M1 exit.
- Speed per kernel (§16.2.9) is derived from the 100/300 budgets and an assumed ~30 kernels [U].

New IDs minted (area PS = Pipestill units, EMS = emissions)
- INV-PS-01..07; G-PS-01..08; KILL-PS-FCC-HB; OPEN-PS-01..09.
- INV-EMS-01..04; G-EMS-01..03; OPEN-EMS-01..05.
- Type names proposed: `HostScope`, `SimSpanNs` (now §25.1's `SimDurationNs`), `Disturbance`, `HtService`, `LubeService`, `HeaderKind`, `DrumPhase`,
  `PassportTemplate`, `EmissionHookId`, `SourceClass`, `SourceRef`, `MethodRef`, `EmissionLane`, `EmissionRecord`,
  `ReportingGap`. Permit limits reuse B6 `LimitSpec` inside a `ConstraintPassport`.
- Existing IDs reused unchanged: G-SP-01..08 (GATE-SP aliases), INV-SP-12, BET-SP-1/4/7, H-SP-ENTH, T-SP-GAP, F-SPD,
  KILL-SP-TRACT, KILL-M6-L3, OPEN-SP-05, OPEN-OWN-04/10/18/20/21, OPEN-R1-12, UA-FORL-09/10, O-nn (= ORC-nn).

Cross-references assumed
- §13 (D3) ladder, calibrate-down, C127 placement; §14 (D3) StreamState layout, ELEM_W = 8 with other/ash (FE-31),
  trace accounts (assumed to include Ni and V); §15 (D3) compatibility margin m_c = S_BN,mix / max I_N (an explicit no-positive-threshold variant when max I_N = 0, §15.6).
- §20 (D5) product specs and blending properties; §21 (D5) mechanism cards, fouling and catalyst scoring, IOW,
  turnarounds; §22 (D5) permits, fenceline data, flare event records.
- §24–§27 (D6) forl-truth sealing, observation model, forl-events hazards, clocks and event zoom, reconciliation.
- §30 (D7) Gazette RuleEditions (GHGRP, OBPS, Title V, NSPS Ja, MACT CC, 45Q/45V); §32 capital options.
- §36–§38 (D8) battery credit columns, foils, power; §42 (D9) `what_binds`; §44–§45 (D9) human acts, MOC/PSSR.
- §55 (D11) PropertyPackage refusals; §60–§61 (D12) crate table and determinism classes; §66–§67 (D13) gate and kill
  registers (G-PS-*, G-EMS-*, KILL-PS-FCC-HB to be entered); Appendix I (D10) SRC ids used in §19.
```
