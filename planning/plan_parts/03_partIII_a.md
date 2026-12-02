# PART III — THE REFINERY, END TO END

Part III builds the refinery from the ledger up. §13 states the rules every unit obeys: what is conserved exactly,
how a unit's physics earns authority, and how expensive physics informs cheap physics without entering the loop.
§14 defines what flows between units: the basis, component identity, `StreamState` and its algebra. §15 brings crude
and other feedstocks in: assays, identity, contaminants, compatibility, and the crude-valuation card (CVC; alias "D2").
§16–§27 build on these three sections and do not redefine them.

## 13. The spine: ledger-up conservation, the L0–L3 ladder, calibrate-down (Pipestill architecture)

### 13.1 Verdict

| Question | Verdict | Label | Basis |
|---|---|---|---|
| What does "bottom-up" mean? | **Ledger-up.** Every reported physical quantity (a flow, inventory or transfer) decomposes into exact integer element amounts plus integer species and lump amounts on a versioned, attributed 5 °C basis, typed by one `ComponentLayout` (§14.13); forecasts, prices, scores and other decision outputs carry typed evidence instead (spine §2; R4 lead ruling 11). Unit physics climbs a per-unit ladder and earns authority per unit and per decision | DESIGN | spine thesis 2; ADR-019; FE-35 |
| What is conserved exactly (C0)? | Element amounts (µmol; nmol for traces) and other/ash (µg). Defined-species amounts (µmol) are exact integer **balance** columns that change only through admitted reaction extents, Δn = Nξ with A·N = 0 (§13.3; EDR PH-03). Mass is derived in `i128` with pinned weights. Volume is never conserved | DESIGN; the LC-1 arithmetic is FACT | ADR-026 (amended by FE-35); DR-01; LC-1; FE-01 |
| Energy | C1: toleranced, with an explicit `EnergyResidual` account, on the single `EnthalpyReference` that §55.3 owns, plus a plant-wide cycle-consistency budget (§19.11; EDR PH-04, PH-05) | DESIGN | B1 §6.5; DR-X4-9 |
| Physics in the loop | L1 on `tbp5c-v1`, hourly or daily; disclosed L0 for the eight secondary families of §16.2.8 (meta's seven plus polymerization, which no M1 archetype includes) | DESIGN | INT-cc2-8; DR-X4-1 |
| Molecules in the loop (HYP-B1-B) | Killed **as the loop**. `mths-n-v1` at L2 and molecular/kinetic L3 offline are **gated lanes**, designed in full | DESIGN | ADR-019; B1 §2 |
| Whole-plant DAE (HYP-B1-E) | Killed **as the loop**. The index-1 DAE lane is designed and **gated** at M6 | DESIGN | ADR-019; OPEN-SP-08 |
| How a rung earns authority | Per unit **and** per decision class: oracle pass, then a decision-oriented benchmark with no phantom optima, then a ranking change > $0.25/bbl on a frozen pair | DESIGN | C127 (VER); BET-19 |
| Who sees truth | No agent. Sealed L1 truth drives the world; the agent-visible planner is fitted from observations, never at θ* | DESIGN | INV-SP-04; INV-SP-12 |
| Planning speed budget | 100 refinery-years per core-hour, hourly physics, until G-SP-03a reports. 2,124 is a kernel-only upper bound | TARGET; MEAS (kernel only) | DR-X4-12; FE-03 |
| Is decision value molecular? | Mostly not. Constraint, shadow-price and degradation-state fidelity dominate | HYPOTHESIS | C061 (PART) |

### 13.2 How a refiner recognises it

A refinery already works this way, informally. The planning LP runs on yield vectors with delta-base corrections
(L0). The unit engineer keeps a calibrated shortcut model per unit (L1). A rigorous flowsheet model serves revamps
and test runs (L2). The licensor's kinetic model runs a few times a year, and its results are folded back into the
LP vectors (L3 → L0). FORL's **calibrate-down** is that LP-vector update, made explicit, receipted and gated.

The monthly mass balance of a real site closes to a loss of 0.2–1% of mass because meters, samples and tank gauges
are imperfect (RR6). FORL's simulated truth closes *exactly*. Every unclosed kilogram an agent sees is therefore a
meter, a sample or a reconciliation choice, never a simulator bug. Processing gain (about 6% of crude input by volume,
RR6) is a volume effect. In FORL it appears in derived volume and never as created mass. A world that conserved volume
would mis-state about $1.1M/day at 200 kb/d (200,000 × $90 × 6% = $1.08M; illustrative, B1). *Fixture (DR-G F-01; recomputed, DER):* a
250 kb/d heavy-sour coking balance of 79.6572 M lb/d crude (24.0° API, 2.80 wt% S), 1.8110 M lb/d purchased butanes and
0.7437 M lb/d external SMR hydrogen (140 MMscfd) closes to 82.2119 M lb/d out within rounding (1 × 10⁻⁴ M lb/d), with
92.0% of the 2.2304 M lb/d of sulfur recovered and a 10.4% processing gain by volume. Honest as stated; a planted twin
that drops the butanes (−1.81 M lb/d) or books the volume gain as mass must fail the closure audit.

### 13.3 Ledger-up conservation

**Three classes of quantity (DESIGN; ADR-026).**

| Class | Members | Arithmetic | Check | Determinism |
|---|---|---|---|---|
| Conserved (C0) | element amounts n_{c,e} (µmol; traces nmol); other/ash (µg) | integer, exact; `i64` per stream-step, `i128` cumulative | INV-SP-01; refusals 101/102 | verification byte-identical on arm64 and x86-64 (G-SP-08); generation scoped below |
| Balanced exactly (C0, not conserved) | defined-species amounts n_k (µmol) and attributed-lump amounts, each typed by `ComponentKind` (§14.13) | integer, exact; change only through admitted integer reaction extents ξ (Δn = Nξ) and transfers | INV-SP-16 (extended); refusal 102 subcase `reaction_matrix_not_conserving` | as C0 |
| Derived exactly | mass m = Σ n·W (fg, `i128`; pg is a converted view, R3-cod_1-03); sub-account fractions; origin shares | integer, from C0 | INV-SP-13 (new) | as C0 |
| Toleranced (C1) | enthalpy, T, P, phase split | fixed-point with a residual account | 103; HYP-SP-ENTH | C1, one ISA |
| Extensive, non-conserved | `IdealVol60`; standard volume via shrinkage and VCF | set by kernels from density cards | INV-SP-02 (rewritten) | C1 |
| Views | measured mass, meter readings, lab results, LP yields | observation layer (§24, §27) | — | — |

**The closure law.** For a unit u over a step [t, t + Δ), and for every element e:

    Σ_{s ∈ in(u)} N_e(s)  −  Σ_{s ∈ out(u)} N_e(s)  −  ΔHold_e(u)  =  0      (exactly, in integers)
    N_e(s) = Σ_c n_{s,c,e}  +  Σ_k a_{k,e} · n_{s,k}

Here c runs over pseudo-components and attributed lumps (each carrying its own element amounts), k over defined
species with formula atom counts a_{k,e}, and `Hold(u)` is the unit's holdup ledger: catalyst metals, coke on
catalyst, drum coke, column and tank inventory. Holdups carry the same columns as streams, so the site closes over
streams plus holdups.

**Three balance contracts, stated separately (DESIGN; FE-35; EDR PH-03).** Element closure alone does not say how
molecules change, and a plausible atom total does not prove that a molecular mixture exists. The spine therefore
states three contracts, each with its own check:

1. **Element balance (conserved).** The law above: A·n_out − A·n_in − ΔHold_e − Σ declared element sinks = 0 in
   every element column, where A is the element–component matrix (formula atom counts for defined species, carried
   atom amounts for pseudo-components and lumps).
2. **Molecular reaction balance (balanced, not conserved).** For the defined species of a unit,
   n_out − n_in − ΔHold − N·ξ = 0 exactly, where N is the unit card's admitted stoichiometric matrix (`StoichMatrix`,
   species × reactions) and ξ (`ReactionExtent`) the vector of integer extents in µmol for the step. Every admitted N
   satisfies A·N = 0, verified independently by `forl-verify` at registration and again at replay, not only by the
   card author (INV-SP-16). A species is never "conserved": in CH₄ + 2 O₂ → CO₂ + 2 H₂O every reacting species has a
   nonzero source term while every element closes.
3. **Attributed-lump balance.** A lump (`ComponentKind::AttributedLump`, §14.13: coke, C4=, C5=, C8 aromatics,
   FAME/RD) changes by an element-conserving transformation declared on its card, inside its chemical-feasibility and
   property-domain constraints, with the unresolved composition carried as uncertainty. A lump keeps its atom amounts
   and never reaches a molecular or Gibbs adapter as though it were a molecule (§60.9 key `lump_bound_as_molecule`,
   a 917 subcase).

Defined species change only through quantized extents: the kernel solves its extents in floating point (C1), rounds
them to integer µmol ξ under the declared rounding rule, and emits Δn = Nξ, so a species column can never acquire a
fractional or formula-violating amount. Where several extents couple (SMR, combustion), the integer ξ comes from a
small exact constrained projection that keeps every amount nonnegative. Element columns of pseudo-components and lumps
are then apportioned exactly (§14.13). A card whose N fails A·N = 0 refuses at registration (§60.9 key
`reaction_matrix_not_conserving`, a 102 subcase).

> **Known answer FX-EDR-20 (DER, python3 -I).** *Combustion:* species (CH₄, O₂, CO₂, H₂O), N = (−1, −2, +1, +2)ᵀ,
> A·N = (C 0, H 0, O 0). Feed 1,000,000 µmol CH₄ and 2,100,000 µmol O₂ at ξ = 1,000,000 µmol give CH₄ 0, O₂ 100,000,
> CO₂ 1,000,000 and H₂O 2,000,000. C (1,000,000), H (4,000,000) and O (4,200,000) close exactly in and out, while
> every species changes by Nξ. *SMR plus shift:* CH₄ + H₂O → CO + 3 H₂ and CO + H₂O → CO₂ + H₂ both have A·N = 0. Feed
> 1,000,000 µmol CH₄ and 3,000,000 µmol H₂O at ξ = (700,000, 300,000) µmol give CH₄ 300,000, H₂O 2,000,000, CO
> 400,000, CO₂ 300,000 and H₂ 2,400,000; C 1,000,000, H 10,000,000 and O 3,000,000 close. A planted card
> CH₄ + H₂O → CO + 2 H₂ has A·N = (0, −2, 0) and must refuse `reaction_matrix_not_conserving`. *Realizability:* an
> atom target of C = 10 µmol, H = 20 µmol (H/C = 2, inside a plausible olefin band) over the admitted species
> {CH₄, C₂H₆} needs a·CH₄ + b·C₂H₆ with a + 2b = 10 and 4a + 6b = 20, so b = 10 and a = −10: atom-balanced, but with
> no nonnegative molecular reconstruction. It is refused (§60.9 key `molecular_realizability_failed`) or kept as an
> attributed lump with its atoms; it is never written into species columns.

**Derived mass, and why mass closure is a theorem.** With W_e in pg/µmol (= g/mol × 10⁶), which is the same
integer as fg/nmol:

    m_fg(s) = 10³·( Σ_c Σ_e n_{s,c,e}·W_e  +  Σ_k n_{s,k}·W_k )  +  10⁹·Σ_c other_µg(s,c)
              +  Σ_x t_{s,x}·W_x  +  Σ_k carry_k·W_k                                              [fg]
    W_k = Σ_e a_{k,e}·W_e

Here t_{s,x} are the nmol trace and salt accounts and carry_k the signed nmol `trace_carry` of bulk species k (§14.8).
The unit is the femtogram because a weight pinned to more than three decimals is not an integer in pg/nmol: W_H =
1.00794 g/mol is 1,007.94 pg/nmol. An earlier pg form divided the trace term by 10³ and truncated, so an honest split
broke closure. 2 nmol H weighs 2,015 pg whole, but split 1 + 1 and truncated per part it weighs 1,007 + 1,007 = 2,014
pg, a C0 fault (101) from a legal move (DER; R3-cod_1-03). In fg the trace term is exact (2 × 1,007,940 = 2,015,880
fg). Derived pg, as displayed in §14.5's bulk-only example, is a converted view and never enters closure or origin
accounting. Field widths are unchanged; the cumulative `i128` fg ledger has about 1.7 × 10¹⁰ years of headroom at
200 kb/d (DER).

Mass is an integer-weighted sum of conserved integers. If every element column closes exactly, mass closes exactly.
FORL-REF-101 therefore stays as a checked *consequence*. It fires only through a defective weight table or a broken
other/ash column, which is why it is kept (INV-SP-13). Measured or rounded mass is a view or an explicit residual,
never a second conserved column (FE-01).

**Closure rules by reaction family (DR-X4-8; FE-01 atom closure over every reaction's inputs and products).**

| Family | Elements leave as | Closing quantity | Carbon rule |
|---|---|---|---|
| Hydrotreating, hydrocracking | S → H₂S, N → NH₃, O → H₂O; Ni, V → catalyst holdup | H via H₂ consumed | transport-conservative; no coke or CO₂ slack (DR-X4-8) |
| FCC | S → H₂S and coke; N → NH₃ and coke; metals → e-cat holdup | coke, conversion, catalyst circulation and regenerator temperature from one coupled reactor–regenerator solve (§17.3; EDR PH-21); regenerator burns coke to CO, CO₂, H₂O, SO₂ | element totals apportioned over the coupled solution's own yields; no post-hoc renormalization that changes selectivity |
| Reformer | — | H₂ make; coke on catalyst (holdup) from the card | renormalize after H₂ and coke |
| Coker | S, N, metals partly to coke (an attributed lump carrying its own C, H, S, N, metals and ash; §14.13) | coke composition card (H/C, S, metals) | Volk yields renormalized |
| SMR/PSA | species to species: CH₄, H₂O → CO, CO₂, H₂ | Gibbs/equilibrium approach | species change by integer extents, Δn = Nξ (FX-EDR-20) |
| Amine, SWS | H₂S, NH₃, CO₂ move between phases | none (no reaction) | — |
| SRU/TGTU | H₂S + O₂ → S, H₂O, SO₂ | elemental S product | — |
| Desalter | salts, water, sediment (other/ash) → brine | salt removal efficiency | — |
| Combustion, flare (§19) | fuel species + O₂ → CO₂, H₂O, SO₂ | air ratio | species change by integer extents, Δn = Nξ (FX-EDR-20) |

FORL-REF-105 checks product H/C against the band allowed by `AromC/C` (B1 §6.3). The old rules "coke or CO/CO₂ closes
C" and "elements ≤ mass" are struck. With no conserved mass column, Σ elements + other/ash = mass by derivation, and
there is no dark matter to bound (DR-X4-8; FE-31).

**Kernel order for a reaction unit (DESIGN).**
1. The rung computes target yields, conversions and reaction extents in floating point (C1 inputs).
2. Heteroatom removals (S, N, O, metals) become integer µmol extents ξ of the card's admitted reactions; the bins'
   element columns lose them by exact apportionment over canonical weights (§14.13).
3. Closing species (H₂S, NH₃, H₂O) change by Nξ from those same integer extents, never by an independent atom
   assignment to a named molecule (EDR PH-03).
4. H₂ consumed (integer µmol H₂) is the H₂ column of Nξ for the hydrogen-consuming extents the rung's correlation
   sets. Pseudo-component and lump H is apportioned so that Σ H_out = H_in + 2·H₂ − H(closing species). Closure then
   holds by construction, not by test.
5. Carbon moves with mass. Coke comes from the card that computes it (the FCC coupled solve of §17.3, the coker
   card), then the liquid and gas lumps are renormalized to the carbon that remains, and that integer µmol C is
   apportioned across lumps and bins by the same exact rule, so carbon also closes by construction. On the FCC the
   renormalization is only the integer apportionment of the coupled solution's own yields (EDR PH-21).
6. Product H/C is checked (105). Any product written into defined-species columns passes the molecular realizability
   check (§14.13). `IdealVol60` is set from product density cards. The energy residual is recorded.

**Integer apportionment (B1 §6.3; mining `ExactQty`; FE-35; EDR PH-01, C08).** For an integer column X split over
recipients j, the weights are first canonicalized into an exact integer simplex: nonnegative integers w_j with
D = Σ w_j > 0 under the card's declared denominator and rounding policy, with a recorded bound on their deviation from
the model's floating fractions. Then x_j = ⌊X·w_j / D⌋ and r_j = (X·w_j) mod D in checked `i128`; the remainder
R = X − Σ x_j satisfies 0 ≤ R < (number of recipients) by construction, and the R extra units go one each to the
largest r_j, ties broken by stable `ComponentIx`. Then Σ x_j = X exactly, every x_j ≥ 0, and the result depends only
on (X, w, D). Quotas are never formed as f_j·X in f64. §14.13 is the canonical home of the algorithm, its declared
integer domain, overflow bounds and receipt.

> **Worked example (DER).** X = 1,000,001 µmol S, f = (0.4127, 0.3311, 0.2562), canonicalized exactly to
> w = (4127, 3311, 2562), D = 10,000. The floors are 412,700, 331,100 and 256,200 (sum 1,000,000) with remainders
> 4,127, 3,311 and 2,562. One unit remains, and the largest remainder takes it, giving **(412,701, 331,100,
> 256,200)**, which sums to 1,000,001.
>
> **Known answer FX-EDR-02 (DER, python3 -I).** X = 2⁵⁴ − 1 = 18,014,398,509,481,983 µmol, weights (½, ½). The old
> floating rule fails: f64 rounds X to 2⁵⁴, each floor of 0.5·X is 9,007,199,254,740,992, the floors total X + 1 and
> the "remaining" count is −1. The exact rule gives w = (1, 1), D = 2: floors X//2 = 9,007,199,254,740,991 each, R = 1,
> and the tie goes to the lower `ComponentIx`, so the recipients hold X − X//2 = 9,007,199,254,740,992 and
> X//2 = 9,007,199,254,740,991, totalling X.

**Verification is not generation (DESIGN; FE-35; EDR C08).** Exact integer checking makes a *supplied* ledger
verifiable byte for byte on every admitted ISA. It does not make the ledger's *generation* cross-ISA: the integer
transactions are chosen from C1 floating evaluations (rates, flashes, extents), and two admitted evaluations can fall
on opposite sides of a rounding threshold. Each ledger therefore records three separate scopes:
`ComputationDeterminism` (the weakest numerical dependency of the evaluation that chose the integers),
`EncodingDeterminism` (canonical bytes, always cross-ISA) and `ReplayInputScope` (whether replay recomputes or reads
the recorded transfers, as §55.2's `ThermoReplayMode::Recorded` does for flash-derived transfers). A frozen ledger
verifies cross-ISA; regeneration is claimed only at the computation scope, unless a quantizer proves that every
admissible evaluation maps to the same integer transaction. G-SP-08 compares digests on that basis.

```rust
/// forl-balance (K, M0). One receipt per unit-step. IntegrityFault and ActionRefusal never share a scorecard.
pub struct ClosureReceipt {
    pub unit: UnitId, pub step: SimTimeNs, pub rung: Rung, pub card: UnitCardId, pub basis: BasisRev,
    pub elem_residual: [i128; 8],          // C H S N O Ni V other/ash — must be [0; 8]; else IntegrityFault 102
    pub trace_residual: TraceResidual,     // nmol, per trace key — must be zero; else 102
    pub mass_residual_fg: i128,            // derived (§13.3 fg numerator); non-zero only through a weight-table defect → 101
    pub energy_residual_j: i64,            // C1; banded per card; outside band → 103
    pub h2_consumed_umol: i64, pub holdup_delta: HoldupDelta,
    // FE-35; EDR PH-03, C08 (DESIGN)
    pub stoich: StoichMatrixDigest,        // the card's admitted N; A·N = 0 verified independently by forl-verify (INV-SP-16)
    pub extents: Vec<(ReactionId, ReactionExtent)>, // integer µmol ξ for this step
    pub species_residual: SpeciesResidual, // n_out − n_in − ΔHold − Nξ per defined species — must be zero; else 102
    pub realizability: Option<RealizabilityCheck>, // present whenever a product is written into species columns (§14.13)
    pub apportionment: ApportionmentDigest, // per-column ApportionmentReceipts (§14.13)
    pub energy_reference: EnthalpyReferenceId, // the §55.3 reference the energy residual is stated on (EDR PH-04)
    pub scope: DeterminismScope,           // { computation, encoding, replay: ReplayInputScope } (C08)
    pub digest: Digest32,                  // over canonical bytes; replayed by forl-verify (FE-11)
}
```

**Energy (C1; DESIGN; EDR PH-04, PH-05).** Energy is stated on one typed `EnthalpyReference`, owned by §55.3 with
the property package: a reference temperature and pressure, the elemental reference phases (elements in their
standard reference states, for example graphite for carbon and H₂, O₂ and N₂ as gases, never "all elements as ideal
gas"), compound phase conventions, formation-enthalpy offsets and the HHV/LHV convention [U: the exact table
values are pinned in the §55 card, not here]. A stream's total enthalpy is typed as `TotalEnthalpy` =
`FormationEnthalpy` + `SensibleEnthalpy` + `ResidualEnthalpy` (latent and non-ideal departures live in the residual
term), and an adapter that adds latent heat to a quantity that already contains it fails at the type level (§16.4).
Every external datum enters through a transform bound to an energy port: IAPWS-IF97 sets u = s = 0 for saturated
liquid water at the triple point, so h = 0.611783 J/kg there (FACT; https://iapws.org/public/documents/UWTF-/IF97-Rev.pdf),
and that datum is not a formation basis (FACT on reference-state conventions:
https://wtt-pro.nist.gov/wtt-pro/help/properties/enthalpy_form.html). A bare IF97 number offered to a
formation-basis port refuses (§60.9 key `energy_reference_mismatch`, a 924 subcase); the admitted transform adds the
water formation offset at the declared reference. Per-bin ΔH_f comes from an HHV computed from element amounts
through a pinned correlation card [U: which correlation is not chosen in the sources]. HYP-SP-ENTH (BET-SP-07) says
that set closes reactor energy within 15% of published reaction heats. **OPEN**; the fail-closed fallback is the
unit's own algebraic heat balance with a visible closure band, recorded in `energy_residual_j`. A per-card 15% band
is not sufficient on its own: two cards that each pass can still compose into a loop that creates energy, so §19.11
adds plant-wide cycle-consistency checks with one cumulative error budget (EDR PH-05). `enthalpy_j: i64` does not
overflow per stream-step. Against the elemental reference, CH₂ is about −2.4 MJ/kg, an hourly 200 kb/d stream about
2.8 × 10¹² J and a 1 MMbbl tank about 3.4 × 10¹⁴ J, all far below 9.2 × 10¹⁸ (DR-X4-9). Under the standard-state
reference the largest common magnitude per kilogram is liquid water at about −15.9 MJ/kg (DER from −285.83 kJ/mol
[U: table value to be pinned]), so even a 1.2 × 10⁶ kg stream-step stays near 1.9 × 10¹³ J, still far below the
`i64` limit. Cumulative energy ledgers are `i128`.

### 13.4 The L0–L3 ladder

**Four independent axes (B1 §2).** *Representation* is what the state holds (the basis). *Fidelity* is which model
moves the state across a unit in a step (the rung). *Thermo basis* is the property package and lump set. *Clock* is
the step. Cost is set by fidelity, thermo and clock, not by representation: a 180-bin blend costs 0.88 µs (MEAS, B1
App. A). FORL can therefore keep a fine state and a cheap loop at once.

| Rung | What it is | Where it runs | Cost per plant step (B1; HYPOTHESIS bands unless MEAS) | Refinery-years per core-hour, hourly | Role |
|---|---|---|---|---|---|
| L0 | yield vectors with delta-base; a **disclosed truth rung** for secondary families | planner; M1 truth for 8 families (§16.2.8) | ~20 µs propagation; the LP solve (10–100 ms) dominates [HYPOTHESIS, solver unbuilt] | ≫ 10⁴ (no physics) | planner tool, baselines |
| L1 | calibrated shortcut kernels on `tbp5c-v1` | the loop, forks, RL | 193.5 µs MEAS kernel × 3–10 overhead | ~210–710 (planning budget 100) | default truth |
| L2 | rigorous lumped: riser/bed ODEs, Smith PFRs, Xu–Froment, inside-out columns with side strippers | finalist tier-up, engineer tasks | ~7–10 ms × 3–10 | ~4–20 | finalists; calibration targets |
| L3 | inside-out columns at 40 lumps × 8 columns, molecular/kinetic reactors, tear loops | offline, `fsim-worker` `l3-physics` (M6) | ~0.7–3.7 s per steady state | ~0.1–0.6 | oracles, truth-stress, surrogate source (C054, VER) |

The App. A PT-flash rows are **void**. They timed a trivial K = 1 root (DR-X4-10). Every L2/L3 core-hour figure is [U]
until measured.

**Rung map per unit (DESIGN; meta PQ-1; FE-28; DR-X4-14).**

| Unit | M1 truth | Planner | L2 (finalists) | L3 (offline) | Notes |
|---|---|---|---|---|---|
| CDU/VDU, desalter, gas plant | L1 fractionation-index split | L0 cut vectors | crude unit: inside-out + side strippers; vacuum unit: inside-out; gas plants: rigorous column; desalter: none (§16.2.8) | crude unit: inside-out, PR78 (UA-FORL-10); none for the others (§16.2.8) | §16; the crude unit's L1 truth is FI + pumparound balance + preheat fouling (§16.2.8) |
| FCC | L1 4-lump plus algebraic heat and coke balance | L0 + delta-base | riser and bed ODEs | molecular/kinetic | §17 |
| Hydrotreaters | L1 nth-order on lumped S, carrying `SRefractory` | L0 | two-lump Langmuir–Hinshelwood | kinetic | HT L1 = lumped sulfur (FE-28) |
| Reformer | L1 severity-indexed | L0 | Smith 4-reaction on P/N/A: at M1 from bin sub-accounts or a fixture PIONA, never MTHS-projected (§14.12); projected from `mths-n-v1` once the maps ship (M2–M3) (ORC-23) | Ancheyta-type C6–C11 on MTHS | L2 = Smith P/N/A (FE-28; DR-X4-14; corrects B1's "Smith on MTHS" erratum) |
| Coker | L1 Volk yields plus drum DES | L0 | — | kinetic | §17 |
| SMR/PSA | L1 equilibrium approach ΔT | L0 | Xu–Froment (ORC-21); Gibbs (ORC-20) | — | §18 |
| Amine, SWS, SRU/TGTU | L1 | capacity rows | Claus equilibrium (ORC-22) | — | §18 |
| Offsites and utilities: fuel gas, H₂ network, steam, flare, cooling water, wastewater | L1 balances | capacity rows | — | — | in M1 truth (FE-28) |
| Isom, alky, HCU, visbreaker, SDA, lubes, asphalt, polymerization (§17.11) | **disclosed L0 truth**, no model-form credit (`parameter_gap_only`) | L0 | per §17 | — | DR-X4-1; DR-X4-15 |
| Blending | L1 RT-70, Refutas, PPI, D4737 | L0 linear BON + RVP^1.25 | Morris/Twu–Coon pairwise | — | §14.10, §20 |

For L2/L3 admission at M6, the §16.2.8 master table governs (CDU L2 inside-out + side strippers; FCC L3 10-lump +
Kunii–Levenspiel, Model IV; SMR L3 2-D tube + furnace).

**Why offsites and utilities are L1 truth at M1 (FE-28; E068).** Offsites and utilities (H₂, SRU, amine, SWS, fuel
gas, flare, steam, cooling water, wastewater) often bind before crude nameplate (E068), and the value FORL targets sits
in couplings across owners (spine thesis sentence 3; H-000). The planner sees them as capacity rows, while truth runs
their L1 balances. So an agent that prices an amine, SWS, SRU or H₂ limit correctly has a real lever, and the CVC's
parcel-scale offsite screen (§15.8) has something true to screen against. They are cheap to run: steam is IF97
always (§19.1), and a header is one kernel solved every step within §16.2.9's per-step budget. A fresh agent adding a
unit or header to M1 truth checks two things: does it bind a decision that an active lever scores, and does it fit
the §16.2.9 budget? If both hold, it is L1 truth. If not, it is disclosed L0, and G-SP-LEVER requires `decision_only`
credit for any lever whose curvature-bearing unit is at disclosed L0 (§24.3).

Disclosed L0 truth means the planner and truth share that unit's model *form*; θ* may offset its vector's parameters
(§24.6). Such a unit earns no model-form credit. Decision value on it is still scored, and any parameter-gap claim
needs that unit's T-SP-GAP and `IdentCert` (DR-X4-1; DR-X4-15). The scorecard labels it `parameter_gap_only`.

### 13.5 Admission per unit and per decision

A rung is never admitted globally. It is admitted for a (unit kind, rung, decision class, validity box) tuple and
recorded as an admission record `INT-SP-nnn` (ADR-006, §0.8; grammar in §60.9). The reformer at L2 can be
authoritative for DC-BLEND octane-barrel decisions while L1 stays authoritative for DC-CRUDE ranking.

**The admission test, G-SP-ADMIT (new; DESIGN).** Rung r + 1 is admitted for unit u and decision class d when all
five hold:

1. **Oracles.** Every correlation in the rung passes its ORC-nn oracle at tolerance. [R]-tagged parameters are
   verified against primary sources first (G-SP-02; E087).
2. **Validity box.** The decision's operating region lies inside the card's box. Outside it, the rung refuses (106).
3. **Decision-oriented benchmark (C127, VER).** On a frozen benchmark set (E086 oracles; seeded LP-optimal versus naive
   plans; crude-pair and mode orderings), the rung recovers the known optimum. Fit metrics alone are insufficient.
   Dake, Bindlish and Rawlings (arXiv 2608.23885) show on a vinyl-acetate RTO benchmark that hybrid and neural-ODE
   models which "reproduce plant measurements accurately" return "many phantom optima" (C127).
4. **Decision change.** Rung r + 1 corrects at least one ranking that rung r gets wrong at a margin above
   δ = $0.25/bbl, against an L3 or molecular oracle, confirmed on a frozen pair, and introduces no new flips.
5. **Cost.** The decision's tool budget holds, e.g. 64 forks × 30 days in ≤ 5 s on 8 cores on the Day clock with event
   zoom (G-SP-03b).

**The flip statistic (DESIGN).** For a decision instance with option set A, true value V* (oracle) and rung value V_r:

    F_r = { (a, b) ∈ A² : sign(V_r(a) − V_r(b)) ≠ sign(V*(a) − V*(b))  and  |V*(a) − V*(b)| > δ }
    flip rate φ_r = |F_r| / |{ (a, b) : |V*(a) − V*(b)| > δ }|

Test 4 requires F_{r+1} ⊊ F_r on the frozen set. BET-01's falsifier (meta BET-1; alias BET-SP-01) is φ_{L1/L2} > 10%
for crude-pair or mode rankings. A rung that passes tests 1–3 but not 4 is *available*, not *admitted*: it serves
calibration and engineer tasks, and the cheaper rung stays authoritative.

```rust
/// forl-unitops (K). Durable once OPEN-OWN-18 and ADR-017 clear. A silent rung change is FORL-REF-106 (INV-SP-09).
pub struct RungAdmission {
    pub id: AdmissionId,                    // INT-SP-nnn
    pub unit_kind: UnitKind, pub rung: Rung, pub card: UnitCardId,
    pub decision_class: DecisionClassId,    // DC-CRUDE, DC-BLEND, …
    pub box_: ValidityBox,
    pub oracles: Vec<(OracleId, Verdict)>,  // test 1
    pub benchmark: BenchmarkReceipt,        // test 3: frozen set digest, optimum recovered, phantom optima found
    pub flips: FlipReceipt,                 // test 4: |F_r|, |F_{r+1}|, δ, the frozen pair ids
    pub cost: CostReceipt,                  // test 5
    pub status: Admitted | AvailableNotAdmitted | Refused(RefusalCode),
}
```

**What each decision class consumes at M1 (DESIGN; B2 seats).** DC-CRUDE needs CDU/VDU cut yields and the binding
rows for coker, HT, H₂ and SRU at L1. DC-BLEND needs L1 blending and the L1 reformer, with L2 for finalists. DC-CAT-TA
needs catalyst slow states. DC-APC and DC-OPS in the Control lane need dynamics, and the DAE lane is gated (§13.8).

### 13.6 Sealed truth, observation and the fitted planner

Sealed L1 truth (θ*) drives the world. Agents see observations: meters, delayed labs, tank gauges and their noise
(§24). The planner model they use is fitted from a truth design of experiments (DOE), at θ_nom or stale, never at θ*
(INV-SP-12).

`PlannerModel` (`forl-plannermodel`, M1, agent-visible; `vectors` with H₂ and iC₄ as negative co-feeds, `fitted_at`,
`receipt`) has its single canonical definition in §24.5.

**Gap sources (B1 §6.8).** There are three: parameter (θ* − θ_nom), model form (L0 vectors versus L1 kernels) and
staleness. `IdentCert` is joint per world: Fisher rank plus pairwise checks over all perturbations (DR-X4-15). Fisher
rank is local sensitivity on a declared neighbourhood, so a full-rank certificate is labelled
`LocalSensitivityIdentifiable`; global identification needs §24.7's observational-equivalence report (EDR PH-09). A gap
the certificate cannot identify is labelled `by_design_unidentifiable` and is never scored as agent skill. BET-05
(T-SP-GAP) says the fitted planner shows 1–3 wt% monthly yield gaps. Its falsifier (§3, §24.6) is a median absolute
monthly yield gap < 0.5 wt% or > 5 wt% at M1, with eligible cuts and `gap_free` treatment frozen in `StudyDecl` before
the DOE runs (RR6: ±1–2 wt% tuned, 5–10 wt% untuned).

**State a vector cannot carry.** WABT drift of 0.5–3 °C per month, R_f(t), drum fill and FCC delta-coke are slow
states (§21). They are why L1 truth and an L0 planner disagree in structured, learnable ways (BET-04).

**What the gap is worth (TOY).** The giveaway gap is priced once, in §20.6: bias learning recovers $52.5k/d, not
B1's $139k/d (DR-X4-19). Illustrative, not a claim (ADR-021).

**Simulated observations stay synthetic (DESIGN; FE-38; EDR PH-26).** Every observation the gym emits is a synthetic
observation of a `SubjectWorld::Synthetic` world, and a planner fitted to it is a synthetic artifact. Neither becomes
evidence about a real site by being realistic. A simulation-trained artifact reaches a real-site forecast only through
a versioned `TransferValidation` (FE-38; home §7.5 and §8.6), which creates a new modelled claim with its own
`ValidationScope`.

### 13.7 Calibrate-down

Calibrate-down moves information from expensive rungs into cheap ones without moving the expensive rung into the loop.
It is the M6 deliverable (G-M6-CALDOWN; meta), because at M1 it would be circular: there is no L2/L3 truth to fit to
(B1; INT-cc2-8). M1 L1 cards are `Estimated` literature cards with seeded perturbation.

**Algorithm (DESIGN).**
1. **DOE.** Sample feeds from the Layer-A named-synthetic crude library (§15.3) and operating variables inside the
   card's validity box. Stratify on the variables the decision classes move: severity, conversion, WABT, cut points.
2. **Targets.** Run L2 or L3 offline (`fsim-worker` `l3-physics`, M6). Record digests, solver receipts and
   determinism class (605 if unqualified).
3. **Fit.** Fit L1 θ by weighted least squares under structural constraints. Element closure is structural (§13.3),
   so a fit can never trade closure for accuracy.
4. **Decision-oriented acceptance (C127).** On the frozen benchmark, the calibrated L1 must recover the L3 optimum
   (argmax over operating modes and the crude-pair orderings) with no phantom optima. Fit RMSE never admits.
5. **Receipt.** A new `UnitCardId` semver with `CalibrationReceipt {doe, targets, fit, benchmark}`. The old card stays
   for replay (G-SP-08).
6. **Surrogates.** A learned or hybrid surrogate of L2/L3 obeys the same step 4 before it enters any scored path
   (FE-24; C127), including what-if forks (§24) and Slate solves (§26).

**Scope of a calibrated card (DESIGN; FE-38; EDR PH-26).** Calibrate-down is fully synthetic: L2/L3 targets, the DOE
and the fitted L1 card all live in `SubjectWorld::Synthetic`, so the card needs no real-site admission to serve gym
truth, and its `CalibrationReceipt` records `ClaimKind` and `ValidationScope` accordingly. The same card supports a
real-site forecast only after a `TransferValidation` against that site's observations (§7.5, §8.6); passing step 4
on the synthetic benchmark is never that validation.

**Kill.** KILL-M6-L3: if no L3-calibrated card passes step 4 on its benchmark, the calibrated L1/L2 cards are
authoritative and L3 remains an oracle source only (meta M6).

### 13.8 The gated lanes (ADR-019)

The owner asked for bottom-up physics. Molecules-in-the-loop and a whole-plant DAE were killed *as the simulation
loop*, because their cost breaks the gym (B1 cost table) and because decision value is mostly elsewhere (C061, PART).
Each part of the owner's scope survives as a lane that is designed in full, kept off the M0–M1 critical path, and
admitted per unit by evidence. None is dropped; each is **gated**.

| Lane | Designed as | Admission test | Promotes when (falsifier) | Default until then | Earliest gate |
|---|---|---|---|---|---|
| Molecular naphtha `mths-n-v1` at L2 | homologous series × carbon number C5–C12, with conservative maps to bins (§14.11), for reformer, isom and blending | G-SP-ADMIT for (Reformer \| Isom \| Blend, L2, DC-BLEND) | G-SP-07 shows a reformer or blend ranking flip versus L3 at > $0.25/bbl that the 5 °C attributes cannot fix (BET-01 falsifier) | L2 for finalists; L1 severity-indexed in truth | M2–M3 (BET-01) |
| L3 molecular and kinetic models, offline | truth-stress worlds and calibrate-down targets; SOL (3,000–20,000 molecules), stochastic reconstruction, REM assay completion | G-SP-ADMIT test 3 at L3; G-M6-CALDOWN | **BET-19**: at least one L3 or MTHS lane changes a crude-pair or mode ranking that L1/L2 gets wrong at > $0.25/bbl, confirmed on a frozen pair, by M4 | oracle source only | M4 (BET-19); M6 |
| Index-1 DAE lane | ẋ = f(t, x, z), 0 = g(t, x, z), with z eliminated only when the root is isolated and well conditioned; bounded BDF/Newton adapter | a mass-matrix integrator passes a reference trace; independent DAE oracles; consistent-initialization tests | a Control-lane or Ops decision ranking flips between quasi-steady and DAE trajectories at > $0.25/bbl | quasi-steady; refusals `DAE_INDEX_UNSUPPORTED`, `DAE_INCONSISTENT_INITIAL`, `ALGEBRAIC_SINGULAR`, `EVENT_ORDER_AMBIGUOUS` | M6 (OPEN-SP-08) |
| FrankenChemistry boundary | chemistry owns molecules, polymers and finished-lube formulation; FORL owns assays, pseudo-components, base stocks and fuels | `ComponentRef` grammar (§14.3); `OpaqueGrade` exchange | chemistry ratifies a molecular interface (OPEN-OWN-10) | interim lumped kinetics refining-local behind a graduation bead | chemistry's ratification |
| Finer basis `tbp1c-v1` in the loop | a new `BasisId`, never an edit of `tbp5c-v1` | G-SP-07 plus G-SP-03a | 5 °C bins fail G-SP-07 on a unit where attributes cannot fix it | assays, stress and L3 only (OPEN-SP-01) | M2+ |

**Why the lanes are off the critical path (MEAS + HYPOTHESIS).** Molecular-in-loop costs 8 reactors × 300–3,000 RHS
evaluations × 369 µs ≈ 0.9–9 s per step, plus VLE that cannot run on 20,000 species. That is 0.05–0.5 refinery-years
per core-hour (B1). The verdict rests on stiffness, proprietary reaction rules and the 64-component PR cap
(`MAX_PENG_ROBINSON_COMPONENTS_V1 = 64`, `fs-thermochem/src/eos/peng_robinson.rs:31`), not on the inflated 369 µs
figure (X4). FrankenSuite has no DAE integrator: `fsci-integrate` has BDF/Radau/LSODA with function-pointer events and
no mass matrix. OTS-class speed is about 0.001–0.01 refinery-years per core-hour (B1; [U]).

**Outcomes of BET-01 and BET-19.** §3 defines the BET-01 and BET-19 dispositions. Starting M2, the §56 in-process
oracle slice supplies admitted reformer, FCC and HDS cases for G-SP-07. Keep the frozen cases (preregistered by digest per §3
BET-01; R5-cc_S2-04) and margins, pin and input digests, and per-unit admission record. Missing prerequisites at readout produce the §3 `Untested`
disposition. M6 remains the heavy-oracle and truth-calibration path. The local consequences, in §3's terms:
- BET-01 holds (φ ≤ 10%): the attributed 5 °C basis with the MTHS segment is decision-sufficient, and the lanes
  remain calibration sources. BET-01 fails on a unit: G-SP-07's fallback applies (add attributes or extend the
  MTHS-style segment to that unit's feed range; never move molecules into the loop, B1 §6.15).
- BET-19 holds: the winning lane is admitted for that unit and decision class, with an `INT-SP-nnn` record. BET-19
  fails (no tested lane makes a qualifying correction, toward the admitted oracle at > $0.25/bbl on a frozen pair,
  by M5): L3 stays calibration-only, and the result is published as a null finding (spine BET-19; R4 lead ruling 10).

**What the owner can change (OPEN-OWN-15; U07).** The four premises are no real-time control, no private data at
start, no FrankenSim fork, and the loss ordering. If the owner relaxes "no real-time control", the Control lane becomes
a scored lane and the DAE lane's promotion test applies to it. The OT boundary stays an invariant (ADR-020). If
private data arrives through a pilot (OPEN-OWN-03), L3 calibration against plant data becomes identifiable and
calibrate-down gains a reconciliation check. "No FrankenSim fork" is ADR-022: binding on this plan and recorded
`attribution = lead_default` until the owner confirms or amends it under OPEN-OWN-15 (C023 VER: a sibling norm, not an
owner statement; why in §0.8). U07 is answered by
BET-01, BET-19 and ADR-019 (FE-24; §69).

### 13.9 Speed and the compute budget

**BET-02** (meta BET-2; alias BET-SP-02) is defined in §3. The interim planning budget is 100 hourly refinery-years
per core-hour. §66.4 reports rate and Day-clock fork latency against the two held predicates. Its falsifier is
G-SP-03a measuring < 30 after one optimization cycle, tested at the M0 spike (separately, G-SP-03b missed on the Day
clock). **G-SP-03a**
claims ≥ 300 hourly refinery-years per core-hour end to end (n = 180, 6 L1 units, L0 for the rest, utilities, 60 tanks,
observations). **G-SP-03b** claims 64 forks × 30 days in ≤ 5 s on 8 cores on the Day clock with event zoom (§25.5,
§66.4); hourly forks would need ≈ 473.4 (≥ 474 integral) refinery-years per core-hour (§24.9). Both gates are held, not waived (FE-03).
Planning uses 100. Below
30, the scoped fallback **F-SPD** applies: a 60-bin basis (about 4.7× cheaper per hour-step, MEAS), a 4-hourly ops step
and precomputed FI logistic tables.

| Composed L1 hour (B1 GB-B1-1, MEAS kernels on one remote Zen 3 core; overhead excluded) | µs | Refinery-years per core-hour |
|---|---|---|
| n = 180: 2 × 51.8 (FI) + 10 × 6.78 (conversion) + 25 × 0.88 (blend) | 193.5 | 2,124 (kernel-only upper bound) |
| n = 920: 2 × 298 + 10 × 1,158 + 25 × 4.09 | 12,277 | 33.5 |

**Requirement side (B1; DER).** An LLM agent making daily decisions spends 365 × 5–30 s ≈ 0.5–3 h wall per agent-year,
while L1 hourly costs 8.5 s per refinery-year at n = 180 (193.5 µs × 8,760 × 5 overhead), 36 s at the interim
100 refinery-years per core-hour (§25.8) and ≥ 107.5 s kernel-only at n = 920 (≈ 538 s with overhead). Physics never
binds against an LLM agent; against scripted policies it binds at n = 920. Forks of 64 × 30 days at
L1 daily take 0.24 s on 8 cores. L1 hourly takes 5.6 s, which is marginal, and L2 daily takes 9.6 s, which fails. Forks
default to daily physics. Daily blend and schedule LPs at 365 × (10–100 ms) = 3.65–36.5 s per episode-year match
physics at the interim budget and bind only at n = 180; BL-LP's monthly plan is 12 solves (Part V §36.3). Solver speed
(§26) and physics rate (G-SP-03a) are therefore both on the critical path. This paragraph is the single home for
these figures.

**Memory (X4; DER).** A real stream is n = 209 components (180 bins + 23 defined species, SO₂ included, + 6
attributed lumps; FE-35). X4 sizes it at ≈ 27.6 KB; the column count in §14.4 gives ≈ 26.7 KB (DER below; 26.4 KB
before the FE-35 split). A plant is ≈ 3.77 MB and 64 forks ≈ 241.6 MB. A CDU step performs
≈ 3,502 apportionments.

**Evidence capture is inside these budgets (DESIGN; EDR C06; home §58.5).** The spine types claims at domain
boundaries, not per arithmetic step: inside a checked kernel transformation the integer columns move as columnar
batches with `ClaimRef`/`EvidenceContextId` handles, and one `ClosureReceipt` covers the step's documented
transformation. The exact apportionment above is integer `i128` work with no per-quota claim. G-SP-03a is measured with
evidence capture, canonical encoding and receipts on, and its receipt publishes bytes per refinery-year, hashing time
and p95 explanation latency (§58.5); a speed figure measured with evidence off is not a G-SP-03a result.

### 13.10 Gates, invariants and kills

| ID | Pass condition (TARGET) | Fail → fallback |
|---|---|---|
| G-SP-01 Conservation | INV-SP-01/03/05/13 green on ≥ 10⁵ generated cases; 0 IntegrityFaults in 1,000 natural-frequency world-years; the ADR-026 Rust property test (§14.5) passes on both ISAs. Named fixtures (R3-cod_1-03, -08): a 1 nmol trace residual split and recombined, and opposite-signed carries, close in fg (§13.3, §14.8); S = 4 with refractory S = 3 over child weights (1,3,3,0,0)/7 prolongs with zero child-bound violations (§14.11). **FE-35 arm (EDR PH-01–PH-03, C08).** Exact apportionment over canonical integer weights passes FX-EDR-02 (X = 2⁵⁴ − 1 split (½, ½) totals X) and the §14.13 domain cases: X near 2⁵³, 2⁵⁴ and `i64::MAX`, one, two and many recipients, near-ties, all-zero weights, signed trace carries, nested sub-accounts and an `i128` overflow probe that refuses `apportionment_domain_exceeded`; FX-EDR-20's combustion and SMR ledgers close every element with species changing by Nξ. *Planted defects:* an f64-quota apportioner (fails FX-EDR-02), a card with A·N ≠ 0 (refuses `reaction_matrix_not_conserving`), an atom target with no nonnegative molecular reconstruction written into species columns (refuses `molecular_realizability_failed`) and a coke lump handed to a Gibbs adapter (refuses `lump_bound_as_molecule`). *Honest control:* the exact rule and the admitted cards on the same inputs pass with zero refusals | freeze new units until fixed |
| G-SP-02 Oracles | implemented correlations pass their ORC-nn; [R] parameters verified first (DR-X1-3) | stays `Estimated` with widened band |
| G-SP-03a Speed | as §13.9 | F-SPD |
| G-SP-03b Fork latency | as §13.9 (Day clock with event zoom) | fork budget cut; hourly forks unclaimed (§66.4) |
| G-SP-04 Swap-slate acceptance | on each M1 archetype, register two **relief vectors in physical units**: the sulfur chain (SRU t/d S, amine circulation, H₂ make) and the bottoms outlet present on that site (coker; on a `FuelsCrack` site, FCC-feed CCR/metals or fuel-oil sales). For each, independently re-solve the named binding fixture with and without the relief and compare the paired objective increment in $/period: light-sweet → heavy-sour must raise that relief value, with ≥ 1 passport in the group binding on heavy-sour (a binding on both slates passes). Duals are never summed across rows: an H₂ dual in $/kscf plus an SRU dual in $/(t/d) has no physical meaning and changes with row scaling, so re-expressing any row (scf for kscf) must leave the verdict unchanged (R3-cod_1-07; reopens only R2-cc_1-10's aggregation). G-VV-RG3-04's slack case gives zero relief value; one assay authority feeds every consumer. G-PS-05 (§18.8) is this row's sulfur-chain arm, not a second gate | stop gym release |
| G-SP-05 Seal | INV-SP-04 compile-fail tests; seed root held server-side | void affected leaderboards |
| G-SP-06 Clock invariance | INV-SP-11 within BET-SP-06's 0.5% of monthly gross margin, on worlds without consequential fast events. **EDR PH-08 arm:** on worlds with them (a drum switch near a tank heel or maximum, a cargo arrival, a steam-header trip, an emissions rolling-window limit), the coarse clock with §25.5's goal-oriented refinement reproduces the finest clock's hard-limit outcomes and decision ranking. *Planted defect:* a quiet-averaged tank that overflows inside an hour while the hourly average stays below the shell; the refinement must zoom or the gate fails. *Honest control:* the same world with the drum switch moved one day earlier passes at the coarse clock | finest clock only (cost ×24) |
| G-SP-07 Basis sufficiency | BET-01 differential on reformer, FCC and HDS using admitted §56 oracles, starting with the M2 dev slice. At M3 exit with no admitted case, record `Untested (oracle_unavailable)`, its missing prerequisite and the M4 readout (§3) | add attributes or extend MTHS; never molecules in the loop |
| G-SP-08 Replay | canonical predicate in §66.4; class and host scope in §61.5 (thermo-bearing worlds replay on one host, FD-06). A supplied frozen ledger *verifies* byte-identically on every admitted ISA; *regeneration* is claimed only at the ledger's recorded `ComputationDeterminism` scope (§13.3; EDR C08) | refuse paired comparisons |
| G-SP-ADMIT (new) | §13.5 tests 1–5 per (unit, rung, decision class, box) | rung stays `AvailableNotAdmitted` |
| G-M6-CALDOWN | §13.7 step 4 on every calibrated card | KILL-M6-L3 |
| KILL-SP-TRACT | after M1, > 2 units beyond L1 while G-SP-03a, G-SP-03b or G-SP-04 is unmet | freeze unit breadth until those gates pass |

**Invariants.** INV-SP-01..12 (B1 §6.13, zero-padded), with **INV-SP-02 rewritten** to "volume is never conserved"
(DR-X4-4). The old "no volume field" lint is replaced by a lint that bans `IdealVol60` in any closure check. New
invariants:
- **INV-SP-13.** Derived-mass identity: m(s) equals the §13.3 sum exactly, in fg. No stored conserved mass column
  exists.
- **INV-SP-14.** Origin retention: every origin whose share is ≥ τ_ret is retained, spilling to the heap if needed,
  or the state is refused. Truncation happens once per step, after the canonical n-ary merge (FE-01).
- **INV-SP-15.** TAN and inorganic-salt accounts exist on every crude-bearing and resid-bearing stream from M0, and
  stored stream state never omits them (FE-27; IW §8 item 1).
- **INV-SP-16.** Every reaction card is atom-balanced at registration: Σ_k ν_k·a_{k,e} = 0 for every element, checked
  statically (FE-01). Extended by FE-35 (EDR PH-03): for every admitted stoichiometric matrix N, A·N = 0 is verified
  independently by `forl-verify` from the card bytes and the pinned formula table, at registration and at replay;
  defined-species columns change only by Nξ with integer extents ξ, and the per-species residual in the
  `ClosureReceipt` is zero. A failure refuses `reaction_matrix_not_conserving` (§60.9, a 102 subcase).
- **INV-SP-17 (new; FE-35; EDR PH-02, PH-03).** A component of kind `AttributedLump`, `Pseudocomponent` or `Unresolved`
  (§14.13) never reaches a molecular, Gibbs or equation-of-state species adapter as a molecule, and nothing is written
  into a defined-species column without a passing `RealizabilityCheck`.
- **INV-SP-05 scope (EDR PH-06).** Order invariance holds for simultaneous conservative increments merged in the
  canonical n-ary order: the element ledger of a tank does not depend on transfer order. It does not assert that the
  physical state (solids, dissolved and deposited phases, fouling) is order-free; §20.3's ordered mixing operator
  carries that.

### 13.11 Refusals used by the spine

| Code | Key | Exit | What | Fix |
|---|---|---|---|---|
| 101 | mass_closure | 3 | derived mass does not close | inspect the weight table and the other/ash column; the cause is never "clamp" |
| 102 | element_closure | 3 | an element or trace residual ≠ 0; subcase `reaction_matrix_not_conserving` (FE-35): a card's N fails A·N = 0, or a species residual n_out − n_in − ΔHold − Nξ ≠ 0 | fix the kernel's apportionment or closing-species step; repair the card's stoichiometry |
| §60.9 key `apportionment_domain_exceeded` | (Law) | 3 | an apportionment input lies outside the declared integer domain: X·D would overflow `i128`, the weights are negative or not canonical, or X > 0 with all-zero weights (§14.13) | narrow the column or the denominator; supply canonical weights |
| §60.9 key `molecular_realizability_failed` | (Law) | 3 | a product written into defined-species columns has no nonnegative composition satisfying the formula, element and sub-account constraints (§14.13) | keep it as an attributed lump, or admit the missing species |
| 917 subcase `lump_bound_as_molecule` | pseudo_bound_as_species | 5 | an `AttributedLump` (coke, C4=, C5=, C8 aromatics, FAME/RD) reaches a molecular or Gibbs adapter as a molecule | carry it as a lump with its element amounts (§54.2 R-ST-5) |
| 924 subcase `energy_reference_mismatch` | reference_state_mismatch | 5 | an enthalpy reaches an energy port on a different `EnthalpyReference` without an admitted transform (for example a bare IF97 h into a formation-basis port) | apply the declared §55 transform |
| 103 | energy_residual | 3 | energy residual outside the card band | widen only through a new card version with evidence |
| 104 | nonconservative_basis_map | 3 | a basis map breaks column sums or R∘P = I | repair the map (§14.11) |
| 105 | attribute_inconsistency | 3 | product H/C, sub-account bounds or acid/O bound violated | fix the synthetic assay or the kernel |
| 106 | outside_validity_box | 3 | rung used outside its box, or a silent rung change | tier-up, or use an admitted rung |
| 107/108 | nonconvergence / unit_infeasible | 3 | solver budget exhausted / no feasible operating point | raise the budget or change the move |
| 109 | clock | 3 | decision clock finer than the physics | declare a finer physics clock |
| 111 | offsite_capacity_exceeded | 3 | an amine, SWS, SRU, H₂ or flare row binds hard | change the slate or the mode |
| 314 | sealed_truth_access | 7 | an agent-facing crate reaches truth | the build fails; there is no runtime fix |
| 605 | determinism_class_unqualified | 8 | L2/L3 result without a qualified determinism class | run in a qualified class |

### 13.12 OPEN items (each with a fail-closed default)

| ID | Question | Default | Deciding evidence |
|---|---|---|---|
| OPEN-SP-01 | Canonical bin width | 5 °C; finer only as a new `BasisId` | G-SP-07 plus G-SP-03a |
| OPEN-SP-03 | Physics resolution for the first gym (U03) | daily with event zoom; hourly for ops-role scenarios only | B2 role and clock priorities |
| OPEN-SP-08 | DAE lane | excluded until a mass-matrix integrator passes a reference trace | B3 solver decision |
| OPEN-OWN-18 | C0 basis ratification | element amounts (LC-1); freeze waits for the Rust property test | DR-01 (RESOLVED-pending-owner-ratification, FE-31) |
| HYP-SP-ENTH | ΔH_f set within 15% | unit algebraic heat balance with a visible closure band | BET-SP-07 published-reaction-heat test |
| OPEN-SP-11 (new) | Edition of the pinned atomic-weight table | W_S = 32.06 and W_H = 1.00794 as in LC-1; others pinned at M0 from a named IUPAC edition; a change is a new basis revision | G-SP-01 |

### 13.13 Failure modes

- **Ladder creep (anti-E030).** Units climb rungs because they can. KILL-SP-TRACT and G-SP-ADMIT test 4 stop it: a
  rung that changes no ranking is not admitted.
- **Phantom optima.** A calibrated surrogate fits well and optimizes wrongly (C127). Step 4 of §13.7 and test 3 of
  §13.5 apply to every surrogate, including those inside what-if forks.
- **Closure laundering.** A kernel "closes" by dumping into an unnamed slack. No such slack exists: coke, H₂ and
  closing species are named, and residual columns must be zero.
- **Atom bookkeeping posing as chemistry (EDR PH-03).** A kernel assigns atoms to a named molecule so that elements
  close while the molecule's own balance is wrong, or writes an atom total that no nonnegative mixture can realise.
  Species change only by Nξ (INV-SP-16), and realizability is checked separately from element closure (INV-SP-17).
- **Floating quotas (EDR PH-01).** An apportioner forms f_j·X in f64 and loses units above 2⁵³. The canonical rule is
  integer-only (§14.13), and FX-EDR-02 is a G-SP-01 fixture.
- **Double-counted latent heat (EDR PH-05).** Total enthalpy already contains latent heat; adding vaporization again
  creates energy. Enthalpy is typed by component (§13.3) and §19.11's plant-wide cycle check rejects the loop.
- **Truth leakage through the planner.** A planner fitted at θ* makes the gap vanish. INV-SP-12 and the fit receipt
  checked against the seal commitment prevent it.
- **Archetype-as-fact laundering (meta risk 1).** L1 `Estimated` cards are labelled as such on every output. A
  disclosed L0 unit earns no model-form credit (certified parameter offsets are labelled `parameter_gap_only`, §13.4).
- **Toy evidence (meta risk 3).** The MEAS rows are kernel-only, and the App. A flash rows are void. No speed claim
  is made before G-SP-03a.

### 13.14 Decision classes, seats and phases

**Seats** that touch the spine: UnitEngineer (rung requests, tier-up, test runs), Planner (consumes the fitted planner,
never truth), Reliability (slow states, §21) and Controller (closure, §27). The spine has no decision class of its
own. It serves all twelve (DC-CRUDE … DC-NOM) by supplying admitted rungs.

**Phase shipping (defined by gates).**
- **M0.** `forl-basis`, `forl-stream` and `forl-balance` (K). C0 property tests. Closure receipts. L0 vectors. The M1
  oracle subset. The G-SP-03a spike.
- **M1.** L1 `Estimated` truth for CDU/VDU, FCC, hydrotreaters, reformer, coker, SMR/PSA and the sulfur chain, plus
  the offsites and utilities of FE-28. Disclosed L0 for the eight secondary families (seven in M1 archetypes;
  polymerization in none). `forl-plannermodel` fitted from DOE.
  G-SP-01..08. Single-hazard importance sampling with an ex-ante ESS diagnostic: ESS/n = 0.236 at one tilt
  (E[w²] = 4.242) and 0.236^k for k independent tilts (DR-X4-18); the ESS is a diagnostic beside the
  `SamplingLawReceipt` (home §38.6), never an admission criterion on its own (§25.6; EDR GA-11).
- **M2–M3.** The in-process oracle-only units for BET-01 (G-SP-07, §56), using admitted pins. L2 finalist tier-up. MTHS lane admission tests.
- **M4.** The BET-19 deadline. `forl-integrity` mechanism cards (§21).
- **M5.** BET-19's falsifier check.
- **M6.** Calibrate-down (G-M6-CALDOWN), the DAE lane, the `l3-physics` worker, and the L2/L3 rungs in `forl-unitops`.

### 13.15 Six semantic boundaries (EDR C16)

**DESIGN.** Most of the defects the external review found sit where one kind of meaning becomes another: atoms
become molecules, a datum becomes an energy, a reading becomes a state, a number becomes a value, a computation becomes
a claim, a recommendation becomes an act. The spine therefore names six semantic boundaries. Each one has one canonical
set of types, one transition law, a receipt, a property suite, an independent known answer and a fault-injection
point. A crate that crosses a boundary uses its canonical types and passes its suite; it does not define a local
equivalent. The rows below point to the existing homes and add no new mechanism.

| Boundary | Canonical types (home) | Transition law | Receipt | Property suite | Independent known answer | Fault injected at the boundary |
|---|---|---|---|---|---|---|
| Composition | `ComponentLayout`, `ComponentKind`, `StreamState`, `StoichMatrix`, `ReactionExtent` (§14.13, §14.4; `forl-basis`, `forl-stream`, `forl-balance`) | element closure; Δn = Nξ with A·N = 0; exact integer apportionment | `ClosureReceipt`, `ApportionmentReceipt` | INV-SP-01, -13, -16, -17; G-SP-01 | FX-EDR-02, FX-EDR-20 | f64 quotas; A·N ≠ 0; a lump sent to a Gibbs adapter |
| Energy and dynamics | `EnthalpyReference` and typed enthalpies (§55.3, §13.3); `ClockDecl` and event order (§25) | C1 energy balance on one reference; event-ordered integration with goal-oriented refinement | `energy_residual_j`; `FlashReceipt`; step reports | INV-SP-11; §19.11 cycle check; G-SP-06 | the closed boiler–steam–condensate loop and the HHV − LHV identity (§19.11) | a bare IF97 h at a formation port; latent heat added twice; an averaged tank overflow |
| Observation | observation operators y = h(x, nuisance) + ε and their covariance (§24, §27.3); `ChannelValue` (`forl-observe`) | only conserved extensive states form balance rows; every reading enters through its operator | observation and reconciliation receipts | INV-TIE-01; INV-SP-04 seal; refusal 510 | §27.10(b)'s shared-reading quarter (σ = 21.72 t/d); FX-EDR-09 | a volume-weighted sulfur row (114); a lookahead read |
| Value | `PrimaryUtility::OwnerValue` and the attribution columns (§37.8; FE-34) | paired valuation on the declared primary utility; attribution columns are never subtracted from it | mark and battery receipts | §37.8's FOIL-7 rule | FX-EDR-07 (§37.8) | an exposure column subtracted from the score |
| Evidence | `Claim<T>`, `ClaimRef`, `EvidenceContextId`, FE-38 fields (§7; §58.5) | typed claims at domain boundaries, batches inside checked transformations | batch receipts | §7 rules; G-SP-03a measured with evidence on | identical expansion of the scalar and batched paths (§58.5) | a synthetic output promoted to an observation |
| Authority | `AuthorityProof`, `AuthorityUniverse` (§44–§45; `forl-warrant`) | no write path to L0–L2 or SIS; gym approvals never convert to real authority | warrant receipts | G-WAR-01, -02 | FX-EDR-19 (every defective probe lands in the inert sink) | a gym type converted into an `AuthorityProof` |

A boundary row is not a new gate. Each suite already belongs to the gate named in its row, and §66 holds those
rows. The value of the table is review discipline: a change that crosses a boundary without naming its row is
incomplete.

## 14. Cutpoint: basis, components, `StreamState`, the C0 element ledger, attribute algebra

### 14.1 Verdict

| Question | Verdict | Label | Basis |
|---|---|---|---|
| Loop basis | `tbp5c-v1`: 180 × 5 °C bins, −50 to 850 °C AET, plus 23 defined species and 6 attributed lumps (§14.3; FE-35) | DESIGN | B1 §6.3; R1 §4.2; EDR PH-02 |
| Why 5 °C | Information (assays give 10–20 cuts per crude) and memory (≈ 26–28 KB per stream versus ≈ 125 KB). The 1 °C speed argument applied only to dense kernels and is struck | DESIGN; MEAS | DR-X4-11 |
| Other bases | `tbp1c-v1` (assays, stress, L3); `mths-n-v1:<set>` (naphtha C5–C12, L2); `lumps-v1:<set>` (≤ 64, derived, thermo only) | DESIGN | R1 §4.2 |
| Component identity | `ComponentRef::{Defined, Pseudo, AttributedLump, OpaqueGrade}`, each slot typed by `ComponentKind` in one canonical `ComponentLayout` (§14.13); a pseudo-component or lump is never a `MoleculeId` | DESIGN | INT-3; B3 §3.1; FE-35 |
| Conserved columns | element amounts (µmol), traces (nmol), other/ash (µg). Defined-species amounts (µmol) are exact balance columns that change only by Nξ (§13.3). No `mass_mg` | DESIGN | ADR-026 (amended by FE-35); FE-01; FE-31 |
| R1 `StreamState` v0 | Amended: drop `mass_mg`; move salts to whole-stream traces; add the TAN carrier; add other/ash | DESIGN | FE-01; FE-27 |
| `OriginVec` | 8 is inline capacity only; every origin ≥ τ is retained; n-ary canonical merge; one truncation | DESIGN | FE-01; DR-X4-5 |
| Lattice joins (max/union) | **Deleted** as tank physics. Presence and I_N max come from `OriginVec` × `CrudeGradeCard` | DESIGN | DR-X4-5 |
| Volume | `IdealVol60` extensive, **non-conserved**; true standard volume from shrinkage/VCF cards | DESIGN | DR-X4-4; C033 (PART) |
| Linear averages | Only registered blend-rule cards; G-SUPPORT refuses unregistered linear averages | DESIGN | C033; RR6 §1.5 |

### 14.2 How a refiner recognises it

A refiner reads a stream as a TBP curve with gravity, sulfur, nitrogen, metals, CCR, asphaltenes, acidity and a few
light-end components. `StreamState` is exactly that curve, stored as 5 °C bins with element and structural accounts in
each bin, plus the light ends as named species. Cut points move by summing bins, not by re-characterizing.
Distillation, blending and tank mixing are additions. Reaction kernels change the accounts, with every sulfur atom
traceable to H₂S or product. Volume behaves as it does in the custody world: it is computed at 60 °F from density
and corrected for shrinkage, and it is never assumed to add up.

### 14.3 The basis family and component identity

**Basis ids (DESIGN; R1 §4.2).** Changing a `BasisId`'s definition mints a new id (accretion-only, R1 §1.8).

| Basis | Components | Role | Map to `tbp5c-v1` |
|---|---|---|---|
| `tbp5c-v1` | bin b ∈ 0..180 covers [−50 + 5b, −45 + 5b) °C AET; 23 defined species (SO₂ included) and 6 attributed lumps | loop, tanks, forks | identity |
| `tbp1c-v1` | 900 × 1 °C | assay cutting, stress, L3 | restriction R: sum 5 children (exact) |
| `mths-n-v1:<set>` | homologous series × carbon number, C5–C12 | reformer, isom, blending at L2 | 0/1 assignment by normal boiling point (exact) |
| `lumps-v1:<set>` | ≤ 64 lumps | thermo bridge only (PR cap 64) | projection preserving mass, elements and first moment |

Defined species of `tbp5c-v1` (B1 §6.3; split by FE-35 and EDR PH-02): H₂, H₂S, NH₃, H₂O, N₂, O₂, CO, CO₂, C1, C2,
C2=, C3, C3=, iC4, nC4, iC5, nC5, benzene, toluene, **MTBE** and **ethanol** in separate slots, elemental S, plus
**SO₂** (**DESIGN**, added before the ADR-026 freeze; R1-agy_1-03): 23 `ComponentKind::DefinedSpecies` slots, each with
a formula, a standard state and a `SpeciesToken`. MTBE (C₅H₁₂O) and ethanol (C₂H₆O) were one slot; they have
different formulas, vapour-pressure and octane behaviour, oxygen content and regulatory status, so one slot could not
hold both at a defined formula. The **attributed lumps** are C4= and C5= (olefin isomer mixtures), C8 aromatics
(xylenes plus ethylbenzene), coke (a solid carrying C, H, S, N, metals and ash in card-set proportions) and the
reserved FAME and RD slots (OPEN-SP-04; E077; FAME carries ester oxygen and RD does not, so they are two slots): 6
`ComponentKind::AttributedLump` slots. They are `IsomerClass::Lump` in §54.2 (R-ST-5), never a `SpeciesToken`, a
species pack entry or a Gibbs species; each carries its element amounts and heat as a pseudo-component does, with its
unresolved isomer composition declared on its card. Converting coke to elemental carbon, or handing C8 aromatics to
an equation-of-state adapter as a single molecule, refuses (§60.9 key `lump_bound_as_molecule`, a 917 subcase).

> **Acceptance stream (DER; EDR PH-02).** One stream holds 1,000 µmol propane, 400 µmol iC4 and 600 µmol nC4, 300 µmol
> of the C8-aromatics lump, a sulfur-bearing coke lump, 50 µmol ethanol and 80 µmol MTBE in their own slots, and a
> residual 5 °C bin. Its element totals close exactly; propane, iC4, nC4, ethanol and MTBE reach the species adapter
> at their formulas; the C8-aromatics and coke lumps reach it only as lumps; and a planted request to convert the
> coke lump to elemental C refuses `lump_bound_as_molecule`. The FCC
regenerator, the Claus furnace and converters, the incinerator, the flare and every combustion kernel emit SO₂ (§13.3,
§17.3, §18.7, §19.6); without the species those streams cannot carry S and O in C0. COS and CS₂, which the SRU L2
Gibbs set and the TGTU handle, are not defined species (OPEN-SP-13). Inorganic salts (NaCl, MgCl₂, CaCl₂) and the
trace acid and base species of §14.8 (HCl, NaOH, NH₄Cl, Mg(OH)₂, Ca(OH)₂) are not defined species either: they live in
`SaltBlock` and `TraceBlock` at nmol grain (§14.4, §14.8).

**Identifiers.**
- Bin ids are `SpeciesId`-legal (C020, VER: ASCII alphanumerics plus `_ + - . ( ) [ ]`, first byte alphanumeric,
  ≤ 128 bytes), for example `tbp5c.v1.b0071`, the bin [305, 310) °C (b = (305 + 50)/5 = 71).
- A pseudo-component is `PseudoComponentId = H(basis rev, cut, endpoints + pressure, method + version, fitted-param
  digest)`, with token `forl-pc-v1-b0450-b0451-<64hex>` (B3).
- C4+ isomers use FORL-qualified ids after OPEN-OWN-02, because FrankenSim's `C4H10` means n-butane. A byte-equality
  collision guard applies (911; FE-07).
- FrankenSim's `MaterialStateId` is (chemistry, phase, process, revision) and is never a species token (FE-07).

```rust
pub enum BasisId { Tbp5cV1, Tbp1cV1, Mths(MthsSetId), ThermoLumps(LumpSetId) }
pub struct CutId { basis: BasisId, lo: u16, hi: u16 }
pub enum ComponentRef {                                       // INT-cc2-3; B3 §3.1
    Defined   { species: SpeciesToken, standard_state: StdStateId },  // elements derived from the formula
    Pseudo    { cut: CutId, characterization: CharMethodId },          // never a MoleculeId
    AttributedLump { lump: LumpClassId, card: LumpCardId },           // FE-35: carries its own atoms; never a molecule (§14.13)
    OpaqueGrade { grade: GradeToken, specification: SpecId },          // e.g. a base oil handed to chemistry
}
```

### 14.4 `StreamState` v1 (ADR-026, FE-01, FE-27)

```rust
/// forl-stream (K, M0). Non-durable until OPEN-OWN-18 is ratified and the §14.5 property test passes (ADR-017).
pub struct StreamState {
    pub basis: BasisRev,                     // BasisId + revision digest; components interned per basis
    pub elem: Box<[[i64; 8]]>,               // per pseudo-component: C H S N O Ni V (µmol) + other/ash (µg)   [C0]
    pub lumps: Box<[[i64; 8]]>,              // per attributed lump (§14.13): its own C H S N O Ni V + other/ash   [C0]
    pub species: Box<[i64]>,                 // per defined species, µmol; elements derived from the formula; changes only by Nξ [C0 balance]
    pub traces: TraceBlock,                  // sparse nmol: Cl(org) HCl Hg As Si Na Fe … per component or whole-stream [C0]
    pub salts: SaltBlock,                    // whole-stream nmol: NaCl MgCl₂ CaCl₂ NaOH NH₄Cl Mg(OH)₂ Ca(OH)₂ (DR-X4-5; FE-27) [C0]
    pub trace_carry: TraceCarry,             // sparse signed nmol remainder per bulk species, |carry| < 1,000 (§14.8; OPEN-SP-12) [C0]
    pub sub: Box<[SubRow]>,                  // structural sub-accounts per pseudo-component (table below)
    pub acid: Box<[i64]>,                    // titratable acid per pseudo-component, µmol KOH-eq (TAN carrier; FE-27)
    pub ideal_vol60: Box<[i64]>,             // per component, µL ideal at 60 °F; extensive, NOT conserved (DR-X4-4)
    pub compat: Option<CompatAccount>,       // crude- and resid-bearing streams only (§15.6)
    pub origin: Option<OriginVec>,           // crude and slop streams; see §14.7
    pub newest_receipt: SimTimeNs,           // bookkeeping max, not physics
    pub enthalpy_j: i64,                     // C1; TotalEnthalpy on the layout's §55.3 EnthalpyReference (EDR PH-04)
    pub t_mk: i64, pub p_pa: i64,            // intensive, C1
    pub phase: PhaseSplitHint,               // cached; never authoritative
}
pub struct SubRow {                          // each is a sub-account of a conserved column, with a bound
    s_refractory_umol: i64,                  // ≤ S                (L2 two-lump HDS)
    n_basic_umol: i64,                       // ≤ N                (FCC and HCU poisons)
    arom_c_umol: i64, olef_c_umol: i64, naph_c_umol: i64,   // sum ≤ C   (n-d-M, D3343)
    nparaffin_c_umol: i64,                   // ≤ C − arom − olef − naph   (wax, pour, cloud)
    ccr_ug: i64, asph_c7_ug: i64,            // test-defined masses; each ≤ derived mass
}
```

**Changes from R1 v0 (DESIGN).**

| R1 v0 field | v1 | Why |
|---|---|---|
| `mass_mg` (conserved) | **dropped**; mass derived (INV-SP-13) | ADR-026; LC-1 |
| `elem_umol` incl. "Cl Hg As Si salts" | bulk width 8 (C H S N O Ni V + other/ash); traces in nmol; salts whole-stream | FE-31; FE-27; DR-X4-5; DR-X4-9 |
| `add: AttrBlock` masses | sub-accounts in the units of their parent element | bounded sub-accounts replace "≤ mass" checks |
| — | `acid` (TAN carrier) | FE-27: R1 v0 dropped TAN |
| `sbnv`, `i_n` | `compat: Option<CompatAccount>` with S_BN·V; I_N max derived (§15.6) | DR-X4-4; DR-X4-5 |
| `newest_receipt: Tick` | `SimTimeNs` | ADR-024 |

**Width and memory (DER).** Each pseudo-component carries 8 elem + 8 sub + 1 acid + 1 volume = 18 words, each
attributed lump 8 elem + 1 volume = 9, and each defined species amount + volume = 2. With the FE-35 layout of 23
species and 6 lumps (§14.3) that is (180 × 18 + 6 × 9 + 23 × 2) × 8 B = **26,720 B** for 209 components (python3 -I).
The pre-FE-35 layout of 27 species (SO₂ included, lumps stored as species) gave 26,352 B, and 26,336 B before SO₂. The
new width is 1.4% larger and still below X4's 27.6 KB, so §13.9's plant and fork figures, which are sized on X4's
figure, remain upper bounds; it compares with about 125 KB at 1 °C (DR-X4-11). Traces and `trace_carry` are
sparse.

**The TAN carrier (DESIGN; OPEN-SP-10).** No source fixes TAN's representation. The design uses an additive acid
account. 1 µmol KOH-equivalent = 56.1056 µg KOH, so

    TAN(cut) [mg KOH/g] = 0.0561056 · Σ_{c ∈ cut} acid_c  /  (m_cut [g])

Mixing adds acid accounts and masses, so TAN blends linearly by mass. Whether real TAN blends linearly is [U], and the
blend card says so. A carboxylic (naphthenic) acid equivalent carries two oxygen atoms, which gives the carboxylic
floor **O_c ≥ 2·acid_c**. D664 TAN titrates all titratable acidity, not only carboxylic acids: a phenolic equivalent
carries one O, and dissolved H₂S and other inorganic acids carry none [U on their share in a given crude]. The floor
is therefore applied by evidence (**DESIGN**; R1-agy_1-12):
- **O unmeasured** (the usual case; public assays rarely report elemental O per cut [U]): REM completion (§15.4)
  imposes O_c ≥ 2·acid_c as a lower bound and tags the filled O `Estimated`;
- **O measured** on a real assay: a violation is a consistency warning recorded on the `AssayRevision`, never a
  refusal, because non-carboxylic acidity can explain it;
- **synthetic assays and fixtures**, whose generator declares every acid equivalent carboxylic: a violation is
  refused (105).

> **Example (DER).** A 5,630.79 kg bin at TAN 2.0 mg KOH/g holds 2.0 mg/g × 5,630,789.6 g / 0.0561056 mg per µmol =
> 200,721,125 µmol KOH-eq (dividing by 56.1056 mg/mmol gives the same amount in mmol, 200,721.1). The carboxylic
> floor is O ≥ 401,442,250 µmol, i.e. ≥ 6.42 kg O (≥ 0.114 wt%). REM fills at least that much O when O is unmeasured;
> a synthetic assay that puts less oxygen in the bin is refused (105).

Kernels change `acid` explicitly: hydrotreating and FCC destroy acids; distillation moves them with their bins.

### 14.5 The C0 element ledger: exact arithmetic and the property test

**Units and pinned weights (DESIGN; LC-1).** Bulk elements are in µmol and traces in nmol. Weights are integers in
pg/µmol (= g/mol × 10⁶), which is the same integer as fg/nmol. They are not integers in pg/nmol (= g/mol × 10³) once a
weight carries more than three decimals: W_H is 1,007.94 pg/nmol. LC-1 pins W_S = 32.06 (3206/100) → 32,060,000
pg/µmol and W_H = 1.00794 (100794/100000) → 1,007,940 pg/µmol. The other weights are pinned at M0 from a named table
edition (OPEN-SP-11). Derived mass is `i128` fg (§13.3; R3-cod_1-03). The bulk-only example below has no trace or
carry term, so it displays exact integer pg.

> **Worked example: an HDS bin-to-H₂S transfer that closes exactly (TOY inputs; DER arithmetic, reproduced with
> python3 -I).**
>
> *Inputs (TOY).* A 40 kb/d diesel hydrotreater at SG 0.850 with an hourly step has feed = 40,000/24 × 0.158987 ×
> 850 = 225,231.6 kg/h. Bin `tbp5c.v1.b0071` holds 2.5 wt% of it: 5,630.79 kg, at C 86.0, H 12.6, S 1.30 and N 0.10 wt%.
>
> *Ledger.* n_C = 403,170,347,321; n_H = 703,890,596,166; n_S = 2,283,227,217; n_N = 401,998,257 µmol. The derived
> mass is 5,630,789,583,334,908,040 pg. That single bin-hour is already **61% of `i64::MAX`** in pg, which is why
> derived mass is `i128`.
>
> *Reaction.* A direct-desulfurization route removes 99.2% of the bin's S (TOY):
> R–S–R′ + 2 H₂ → R–H + R′–H + H₂S. With n = round(0.992 × n_S) = **2,264,961,399 µmol**:
>
> | Account | ΔS (µmol) | ΔH (µmol) | Δ derived mass (pg) |
> |---|---|---|---|
> | bin b0071 | −n | +2n | n·(2·1,007,940 − 32,060,000) = −68,048,772,066,923,880 |
> | H₂S (species, +n) | +n | +2n | n·34,075,880 = +77,180,552,836,956,120 |
> | H₂ (species, −2n) | 0 | −4n | −2n·2,015,880 = −9,131,780,770,032,240 |
> | **Residual** | **0** | **0** | **0** |
>
> In kg: the bin loses 68.0488, H₂S gains 77.1806 and H₂ supplies 9.1318. Closure is exact for any integer n. There is
> no rounding step to get wrong. In FE-35 terms the transfer is one integer extent ξ = n of the card's reaction: the
> defined species change by Nξ (H₂S +ξ, H₂ −2ξ), and the bin, a pseudo-component, loses the element-balanced
> complement (S −ξ, H +2ξ net of the H₂S it gives up), so the species and element contracts of §13.3 both hold.
>
> *The split design for contrast (R1 v0: bins in integer mg, species in µmol).* The bin's mass change is exactly
> −68,048,772.06692388 mg. Rounding it to an integer leaves a residual of **66.92 µg on this one transfer**. Exact
> transfer under that design needs n to be a multiple of 25,000,000 µmol for this reaction (DER; 50,000 µmol for
> LC-1's S-only reaction; 25,000 and 50 with µg bins), and n mod 25,000,000 = 14,961,399 here. LC-1 measured the
> accumulation: after 10⁵ HDS ticks the split design's residual is +128,232.460 µg with mg bins and −15.500 µg with µg
> bins. The element-amount design's residual is 0 µmol.

**What LC-1 settles and what it does not (FACT, LC-1; sha256 `c33a1dbc…d3272`).** It settles exactness and width:
element amounts need 7 columns (8 with other/ash), against 8 for the split design. Ingest rounding is ≤ 16.03 µg per bin
(half a µmol of S), which is 6.8 × 10⁻¹⁴ relative, against assay precision of about 10⁻⁴. It does not settle Rust
throughput, because it is Python and not FORL code.

**Headroom (DER; FE-31).**

| Quantity | Value | `i64` headroom |
|---|---|---|
| 1 MMbbl tank at 850 kg/m³, C 86 wt% | 9.68 × 10¹⁵ µmol C | 953× |
| same tank, H 13 wt% | 1.74 × 10¹⁶ µmol H | 529× |
| same tank, derived mass | 1.35 × 10²³ pg = 1.35 × 10²⁶ fg | overflows → `i128` (fg headroom ≈ 1.7 × 10¹⁰ years of 200 kb/d throughput) |
| cumulative H at 200 kb/d | 529 tank-equivalents ÷ (200,000 × 365.25 bbl/yr) | overflows in **7.24 years** → cumulative ledgers `i128` |

**Traces (DER; DR-X4-9).** At the Ops clock, 10 ppbw is about 31 mg per bin-hour. In nmol that is ≈ 154,544 nmol of Hg
or ≈ 413,764 nmol of As, which leaves at least five significant digits. One-second steps exist only in the Control
lane.

**The ADR-026 freeze test (DESIGN; ADR-026 under the ADR-017 registry lock, §0.8; spec for G-SP-01).** It runs in
Rust in `forl-balance`'s test crate.
- **Chain.** A seeded generator drives an HT → amine → SRU/TGTU chain and an FCC (heat-balance coke, regenerator flue
  gas), through tanks, for 10⁵ steps.
- **Random inputs.** Feeds on `tbp5c-v1` with random element vectors inside admissible H/C bands; random reaction
  extents; random splits; n-ary merges with random arrival orders.
- **Per-step checks.** Per-element totals over streams + holdups are constant (exactly). Every defined-species
  residual n_out − n_in − ΔHold − Nξ is zero and every card's A·N = 0 (FE-35; INV-SP-16). The derived-mass identity
  holds in fg. No amount is negative. Products written into species columns pass `RealizabilityCheck`. Sub-account
  and acid/O bounds hold on every child of every split, including the coupled-apportionment fixture of §14.11. No
  cumulative `i128` overflows.
- **Grain fixtures (R3-cod_1-03).** A 1 nmol trace residual is split and recombined, and carries of opposite sign
  meet in one merge; derived mass closes in fg in both.
- **Cross-ISA.** Ledger digests are compared byte-for-byte between arm64 and x86-64. The generator draws integer
  extents and canonical integer weights, so here generation and verification are both integer-only and both
  cross-ISA; ledgers produced from C1 kernel evaluations are compared at their recorded `ComputationDeterminism`
  scope (§13.3; EDR C08).
- **Two-directional liveness** (spine verification rule). A planted kernel that stores mass in integer mg must fail
  the test, as must a planted f64-quota apportioner (FX-EDR-02) and a card with A·N ≠ 0 (FX-EDR-20), and the honest
  kernel must pass.

DR-01 is RESOLVED-pending-owner-ratification (OPEN-OWN-18). The schema freezes when this test passes and the owner
ratifies.

### 14.6 Monoids and the attribute algebra

| Quantity | Algebra under mixing | Under splitting | Under reaction |
|---|---|---|---|
| element, trace, other/ash, acid; lump element rows | (ℤ, +) exact | exact apportionment over canonical integer weights (§14.13) | kernel-specified, closed (element contract, §13.3) |
| defined species | (ℤ, +) exact | exact apportionment over canonical integer weights (§14.13) | Δn = Nξ with integer extents and A·N = 0 (molecular contract, §13.3) |
| structural sub-accounts | (ℤ, +) | apportioned as disjoint categories, parent derived as their sum (§14.11; R3-cod_1-08) | kernel-specified, bounded |
| `IdealVol60` | (ℤ, +) (ideal, so additive by definition) | apportioned | reset from density cards |
| origin masses | (ℤ, +) with one truncation per step | apportioned | carried or dropped (§14.9) |
| S_BN·V | (ℤ, +) (Wiehe's volume-weighted mixing) | apportioned | kernel-set (e.g. visbreaker) |
| `newest_receipt` | max (bookkeeping, not physics) | copied | copied |
| I_N max over oils present; contaminant presence | **derived**, never stored as a join | — | — |

**Why the lattice joins are deleted (DR-X4-5).** A max/union join never decreases, so a tank that once held a bad oil is
poisoned for ever. A 5% heel is a fraction 0.05^k of the original oil after k turnovers: 3.1 × 10⁻⁷ at k = 5,
9.8 × 10⁻¹⁴ at k = 10 and 8.9 × 10⁻⁶⁶ at k = 50. A join still reports the oil as present. With the τ rule at τ = 0.01,
the origin is retained at k = 1 (0.05) and released at k = 2 (0.0025). Wiehe's rule is max over oils *in the mixture*
(RR6 §1.6), which only the derived form implements.

### 14.7 `OriginVec`

```rust
pub struct OriginVec {
    entries: SmallVec<[(OriginId, i128); 8]>, // fg; 8 = inline capacity only; spills to the heap (FE-01)
    residual_fg: i128,                        // mass of origins truncated below τ_ret (fg, §13.3)
    residual_cards: BTreeSet<CrudeGradeCardId>, // cards folded into the residual; the bound below decides when they bind
}
// Invariant: Σ entries + residual_fg == m_fg(stream) exactly (derived mass, INV-SP-13).
```

**Merge rule (DESIGN; DR-X4-5; FE-01).** All inflows to a vessel in one step merge n-ary, in canonical `OriginId`
order. Truncation happens once, at the end. Every origin with share ≥ τ_ret is retained. If the heap budget would be
exceeded, the state is refused with 105 (§60.9); a separate residual-origin code requires a registry ruling. INV-SP-05 (same-step
order invariance) then holds exactly.

> **Counterexample to the B1 design (top-8 plus residual, pairwise merges).** A = {o0..o7: 100 each}, B = {X: 50},
> C = {X: 200}. (A ⊕ B) ⊕ C: X is evicted at 50, then re-enters at 200, giving X = 200 and residual = 150.
> A ⊕ (B ⊕ C): X = 250, residual = 100. The two groupings disagree.
> Under the n-ary rule with τ_ret = 0.01, the total is 1,050 and every origin's share is ≥ 9.5%, so all nine are
> retained: **X = 250, residual = 0** in any grouping. FE-cod1's case is nine equal shares of 11.1% at τ = 0.10. A hard
> cap of 8 would evict a live origin above τ, which is why 8 is inline capacity only.

**τ (DESIGN; OPEN-SP-09).** Each `CrudeGradeCard` carries presence thresholds τ_c (R1 §4.3). The retention threshold is
τ_ret = min(0.01, min_c τ_c over cards in the world). Retention therefore never drops an origin a card still considers
present.

**Residual policy (fail-closed; R3-cod_1-09).** Truncating an origin below τ_ret is not the end of it. The origin can
re-enter the same tank, and a later split or cut attribution can concentrate it. At τ_ret = 1%, 0.9% of grade X is
truncated on one tick; 0.3% more X arrives on a later tick. True X is then 1.2%, but the state shows 0.3% explicit
(itself below τ_ret) and an anonymous residual, which breaks FE-01's "every origin with share ≥ τ_ret is retained".
The policy is therefore:
- **Certified bound.** Every truncated origin's mass is at most the residual, so bound_o = e_o + residual_fg (e_o its
  explicit entry, 0 if absent) is a certified upper bound on origin o. A cut attribution scales the bound by the
  origin's card cut-yield ratio, so a concentrating split raises it.
- **Rehydrate before a crossing.** When bound_o can reach τ_ret·m, the kernel either keeps o's exact contribution or
  rehydrates it exactly from the `MovementLedger` history before the threshold test. If neither fits the heap budget,
  the existing origin refusal applies (105, §60.9).
- **Worst case only when it matters.** A compatibility or contaminant screen applies the worst applicable card of
  `residual_cards`, and a DC-CRUDE or commingling ranking returns 204 `decision_rank_unresolved`, only when the bound
  can change that verdict.
- **No permanent ratchet.** The bound decays with the residual under turnover, so a decayed origin stops binding.

The accepted n-ary merge rule still fixes order within a step, and 8 stays inline capacity. G-TANK-01 (§20.10) adds
two fixtures: 0.9% of X followed by 0.3% of X on a later tick, and a split that concentrates a sub-threshold origin
above τ_ret.

**Scope (DR-X4-6; DR-02).** `OriginVec` is authoritative on crude and slop tanks, transfers and the CDU feed. On CDU/VDU
products it is `Estimated`, attributed by each origin's card cut yield (share_{o,cut} ∝ m_o·y_{o,cut}, apportioned
exactly). Downstream of conversion units it is dropped. Whether product tanks need cohorts is **OPEN (DR-02)**, and the
default is none; CoA batches are events plus a certificate (§20).

### 14.8 Contaminant accounts: traces and salts

| Account | Grain | Unit | Mixing | Removal or transformation |
|---|---|---|---|---|
| Ni, V | per pseudo-component (bulk) | µmol | + | to catalyst holdup (HDM, FCC e-cat); to coke |
| organic Cl | per pseudo-component (trace) | nmol | + | to HCl in hydrotreaters (§18) [U on the partition] |
| HCl | trace, per stream | nmol | + | from salt hydrolysis in the preheat train and furnace and from organic Cl in hydrotreaters; neutralized by caustic or NH₃; leaves in overhead and sour water |
| Hg, As, Si, Na, Fe | per component or whole-stream (trace) | nmol | + | per unit card; Si mainly from coker antifoam [U] |
| NaCl, MgCl₂, CaCl₂ | **whole-stream** (DR-X4-5; FE-27) | nmol | + | desalter 90–99% plus caustic; hydrolysis to HCl MgCl₂ > CaCl₂ ≫ NaCl (RR6 §7.2) |
| NaOH (caustic), Mg(OH)₂, Ca(OH)₂, NH₄Cl | **whole-stream** salts | nmol | + | caustic injected after the desalter (MgCl₂ + 2 NaOH → Mg(OH)₂ + 2 NaCl); NH₄Cl from NH₃ + HCl at the §15.5 K_p condition |
| H₂O, sediment | species; other/ash | µmol; µg | + | desalter, tank water draws (§20) |
| acid (TAN) | per pseudo-component | µmol KOH-eq | + | destroyed by HT and FCC; NAC at 220–400 °C (§15.5) |

Salts are not additive *attributes* of bins. They live in the water and sediment and follow the whole stream into the
desalter. Salt content in PTB (lb per thousand bbl) is a derived view. IW §8 item 1 requires these accounts before any
stored stream state (INV-SP-15).

**Trace-scale reactions close in C0 (DESIGN; OPEN-SP-12; R1-agy_1-03).** Salt hydrolysis (MgCl₂ + 2 H₂O → Mg(OH)₂ +
2 HCl), organic Cl + H₂ → HCl, caustic neutralization (HCl + NaOH → NaCl + H₂O) and NH₄Cl formation move Cl, Na, Mg
and Ca only inside the nmol trace and salt accounts, where each trace key closes exactly (`trace_residual`, §13.3).
Their H, O and N come from, or go to, µmol bulk species (H₂O, H₂, NH₃). A bulk species column changes only in whole
µmol, so the sub-µmol part goes to that species' entry in `trace_carry` (signed nmol, |carry| < 1,000), which settles
in whole µmol against the column when it reaches ±1,000 nmol. Elements are counted in nmol as 1,000·n_k + carry_k
for each bulk species k plus the trace accounts, so the closure law of §13.3 holds exactly at nmol grain and neither
grain is rounded. Derived mass adds Σ_k carry_k·W_k fg, like a trace (§13.3). Closure and origin accounting use that
exact fg numerator; derived pg is only a converted view, because truncating per split would make an honest split fail
closure (R3-cod_1-03). G-SP-01 splits and recombines a 1 nmol residual and tests opposite-signed carries.

> **Example (DER).** Hydrolysing 300 nmol MgCl₂ makes 600 nmol HCl and 300 nmol Mg(OH)₂ and consumes 600 nmol H₂O.
> The H₂O column is unchanged and its carry becomes −600 nmol. H balances as 1,200 = 600 (HCl) + 600 (Mg(OH)₂) and O
> as 600 = 600 (Mg(OH)₂). A second such step takes the carry to −1,200 nmol, so 1 µmol leaves the H₂O column and the
> carry is −200 nmol.

### 14.9 `IdealVol60`, density and standard volume

`IdealVol60` is per component and extensive. It is additive under mixing because it is ideal, and it is **not
conserved**. Kernels reset it for products from product density cards. True standard volume is derived through a
registered shrinkage card (API MPMS 12.3) and VCF (MPMS 11.1, licensed tables user-supplied, OPEN-SP-05). It is never
summed as if conserved (FE-01). Each component's SG is its derived mass over its ideal volume, so every bin carries its
own density, and K_W, API and NSV are computable (DR-X4-4).

> **Shrinkage (ORC-07; Jechura [V]).** S = 4.86 × 10⁻⁸ · C · (100 − C)^0.819 · (G_L − G_H)^2.28 vol%, with C the light
> component's vol%. For 5,000 bbl of 86.5 °API blended into 95,000 bbl of 30.7 °API: S = 0.0972% and V_mix =
> 99,903 bbl, not 100,000 (API_mix = 32.6). An ideal-volume sum overstates the blend by 97 bbl.

**Pseudo thermo constants bind to (bin, carried SG) (INT-3; DR-X4-4).** RD87 molecular weight depends strongly on SG
inside one bin. At bin [250, 255) °C (T_b = 525.65 K), SG 0.80 gives M = 200.2 and SG 0.95 gives M = 172.8, a spread of
+15.9%. At 400 °C, SG 0.85 versus 0.98 gives 354.6 versus 314.3, +12.8%. A fixed M(bin) would mis-state molar flow into
the `fs_ports` mol/s adapter by up to about 16%.

### 14.10 Property keys and blend-rule cards

Each key `prop:<scope>.<name>` registers a `forl-qty` unit and an additivity tag (R1 §4.5; C033, PART):
`Extensive{by: Mass|Moles|Energy}`, `StdVolume{shrinkage: ShrinkageCardId}` (the one canonical `Additivity` enum, §57.4; EDR C07), `IntensiveWeighted{basis}`,
`NonAdditive{rule: BlendRuleCardId}` or `Refuse`. Bases are TOV/GSV/NSV and the capacity bases b/cd and b/sd (C034,
VER).

| Property | Rule (RR6 §1.5) | Tag | Rung |
|---|---|---|---|
| S, N, metals | linear by mass (exact from the element ledger) | `IntensiveWeighted{Mass}` | all |
| CCR, MCR | test-defined residue responses (EDR PH-07): carried as the `ccr_ug` sub-account under a model card that names the method and edition; mass-linear blending is a registered approximation with a validity box, not an identity | `MethodObservable` (§20.13) + `IntensiveWeighted{Mass}` card | all |
| SG, aromatics, olefins, benzene | linear by volume | `IntensiveWeighted{StdVolume}` + shrinkage card | all |
| TAN | linear by mass from the acid account [U on real blends] | `IntensiveWeighted{Mass}` | all |
| RVP | hydrocarbon blend: RVP_mix^1.25 = Σ v_i·RVP_i^1.25; an oxygenate blend adds a registered ethanol-boost card ΔRVP_EtOH(v_EtOH, RVP_base), about +1 psi at E10 [U]; neat ethanol's own ~2.3 psi [U] never enters the index. The spec quantity is a protocol output, not an equilibrium property: D5191 measures the total vapour pressure of an air-containing sample at 37.8 °C and V/L = 4:1 and converts it to DVPE by its own correlation (FACT; https://store.astm.org/standards/d5191), so the index predicts `MethodObservable{D5191 DVPE}` and the equilibrium TVP of §20.6's L2 rung is a different key (EDR PH-07) | `NonAdditive` | L0+ |
| Viscosity | Refutas: VBN = 14.534·ln ln(ν + 0.8) + 10.975, mass-weighted; D341/D7152 log-log | `NonAdditive` | L1 |
| Pour, cloud | PI = (T_R/1000)^{1/x} with T_R absolute in °R (Hu & Burns 1970; RR6 §1.5), x ≈ 0.08 pour, 0.05 cloud. Any absolute scale gives the same blend (the scale factor cancels); °C or °F does not | `NonAdditive` | L1 |
| Flash | log10 BI = −6.1188 + 2414/(T − 42.6), taken together with its unit from one cited source: RR6 §1.5's form, T in °F (Wickey–Chittenden 1963, [R] in RR6). The unit stays **[U]** (lead ruling, R1): the formula and its temperature unit are never chosen separately, and a golden test must reproduce that source's published worked example before any blending gate relies on the index; until it passes, the card does not load. The doubt is recorded, not resolved by relabelling: read in °F the pole sits at 42.6 °F, inside the flash range of light products, and the constants would fit kelvin (≡ 4345.2/(T_°F + 383.0)); if the golden test fails in the cited unit, a corrected source is cited (App. C) | `NonAdditive` | L1 |
| RON/MON | L0 linear BON; L1 Ethyl RT-70; L2 Morris R = Σ v_i·R_i + Σ I_ij·v_i·v_j | `NonAdditive` | L0–L2 |
| Cetane | `CetaneIndexD4737` (ORC-09: CCI = 45.200 at D = 0.85, T₁₀/T₅₀/T₉₀ = 215/260/310 °C and 51.727 at D = 0.84, T₁₀/T₅₀/T₉₀ = 220/270/330 °C, tolerance 1e−3 (R6 O-09)), a calculated index from the fuel's own density and distillation. It is distinct from `CetaneNumberD613` (engine) and `DerivedCetaneNumberD6890` (ignition delay): D4737 is "not an optional method for expressing ASTM cetane number", applies only "if cetane improver is not used", and excludes biodiesel blends (FACT; https://store.astm.org/standards/d4737). The method does not establish that component indices blend linearly, so a blend's index is computed from the blend's estimated density and distillation, and a cetane-improver dose moves only the D613/D6890 keys (EDR PH-07) | `NonAdditive`; three separate `MethodObservable` keys (§20.13) | L1 |

RT-70 (Healy et al. 1959): R = R̄ + a1(RJ̄ − R̄·J̄) + a2(O²̄ − Ō²) + a3(A²̄ − Ā²)², and the same form for M with b1..b3.
RR6 gives two coefficient sets, 75-blend (a1 0.03224, a2 0.00101; b1 0.04450, b2 0.00081, b3 −0.00645) and 135-blend
(a1 0.03324, a2 0.00085; b1 0.04285, b2 0.00066, b3 −0.00632), with a3 = 0. The card pins one by id. Linear-volume
octane is wrong by 1–3 numbers on olefinic or aromatic blends (RR6).

> **Examples (DER; ORC-37).** Refutas: 50/50 wt of 10 cSt and 380 cSt gives VBN 23.575 and 36.876, mean 30.226, so
> **42.16 cSt** (a linear mean would give 195 cSt). RVP: 70 vol% at 8.0 psi with 30 vol% at 13.5 psi gives
> (0.7·13.454 + 0.3·25.877)^0.8 = **9.73 psi**, against 9.65 psi linear (13.5^1.25 = 25.8772; R5-cod_1-11).

**Composition, intrinsic properties and protocol outputs are different keys (DESIGN; EDR PH-07).** A property key
says which of three things it is: a conserved or balanced composition column (sulfur from the element ledger), an
intrinsic thermodynamic property of a defined state (equilibrium TVP at a stated T, density at 15 °C), or a protocol
output whose value depends on the method (D5191 DVPE, a D4737 index, a D613 cetane number, a carbon-residue test). A
protocol output is a `MethodObservable` keyed by `TestMethodId` (method and edition; the canonical method id type by lead ruling), with
sample preparation, protocol parameters, applicability domain, repeatability and reproducibility and
measured-versus-estimated status (§20.13; the value types live in K0 `forl-claim` by lead ruling, and `forl-lab`
produces them). A spec names its key; a value under one method never satisfies a spec written
on another (§60.9 key `method_observable_mismatch`).

**The registered-approximation rule.** The deliberately approximate L0 rules (linear BON, RVP^1.25, Refutas) are
registered cards with validity boxes. They are the planner's view, and truth runs a higher rung, so giveaway is
learnable (RR6 §13c risk 3). G-SUPPORT refuses *unregistered* linear averages, such as volume-weighted sulfur or
linear RON (C033).

**Ethanol and RVP (DESIGN; R1-agy_1-11).** Ethanol raises the vapour pressure of a hydrocarbon blend at low
concentration (non-ideal mixing), so treating it as a ~2.3 psi component gets the sign wrong: by the index, 10 vol%
ethanol in an 8.0 psi base gives (0.9·13.454 + 0.1·2.832)^0.8 = 7.49 psi (DER), while real E10 sits about 1 psi
*above* its base [U on the size; it is why the Clean Air Act carries a 1-psi allowance for E10, [U] on its current
scope, §30.6]. US refineries therefore make a BOB (RBOB, CBOB) that terminals splash-blend to E10, and §20.6 keeps BOB
and finished-E10 specs apart. The boost card's validity box is E0–E15; its coefficients are [U] until an ORC row pins
them, and a blend outside the box refuses 106.

### 14.11 Conservative basis maps

Every map between bases is a registered `BasisMap` with a digest and must preserve every C0 column exactly. 104
refuses any map that does not.

- **Restriction R: `tbp1c-v1` → `tbp5c-v1`.** Sum each set of five children's integer columns. Exact.
- **Prolongation P: `tbp5c-v1` → `tbp1c-v1`.** Distribute each parent's amounts over its five children by shape
  weights from the cumulative TBP curve (monotone interpolation), with **hierarchical** largest-remainder
  apportionment (R3-cod_1-08). The shape weights are canonicalized once to integer weights over the map's declared
  denominator, and every split then calls forl-balance's §14.13 apportioner through forl-basis's `ExactApportioner`
  interface, with checked quotients and stable `ComponentIx` ties, never f64 quotas (FE-35; EDR PH-01). Apportioning a sub-account and its parent column independently can break the child
  bound even with identical weights: S = 4 and refractory S = 3 over weights (1,3,3,0,0)/7 give S = (0,2,2,0,0) and
  refractory S = (1,1,1,0,0), so child 1 holds refractory sulfur it does not have (DER). The rule is therefore:
  - Apportion disjoint conserved categories first, then derive each parent as their sum: refractory and
    non-refractory S; basic and non-basic N; aromatic, olefinic, naphthenic, n-paraffinic and remaining C. In the
    example, refractory (1,1,1,0,0) plus non-refractory (0,1,0,0,0) gives S = (1,2,1,0,0), and every bound holds.
  - Enforce the remaining coupled child bounds while allocating, in the stable largest-remainder order: the declared
    synthetic acid/O floor (O ≥ 2·acid, §14.4) and the test-defined masses (CCR, C7 asphaltenes ≤ derived mass).
  - If no integer allocation satisfies every bound, the map refuses 104.
  - The same bounded split serves physical draws, stream splits and tests (§13.3 integer apportionment, §14.6).
  Then R∘P = I exactly (INV-SP-03). P∘R ≠ I, because restriction discards information, and nothing claims otherwise.
  G-SP-01 includes the S = 4 / refractory S = 3 fixture with zero child-bound violations.
- **MTHS.** `mths-n-v1` → bins assigns each (series, carbon number) lump to the bin of its normal boiling point, a 0/1
  matrix that is exact. Bins → `mths-n-v1` needs a composition model: a PIONA assay, or the bin's `arom_c`, `naph_c`
  and `nparaffin_c` sub-accounts. It apportions each element column across the lumps whose boiling points fall in the
  bin, so element totals match exactly and aromatic lumps' carbon equals `arom_c`. If no non-negative assignment
  satisfies the sub-accounts, the map refuses (104), for example when `arom_c` exceeds what the aromatic series in
  that boiling range can hold. The map records the search as a `RealizabilityCheck` (§14.13; FE-35): element closure
  of the assignment and its molecular realizability are reported separately, and an MTHS lump that is a single
  molecule enters species columns only through a passing check.
- **Thermo projection Π: bins → `lumps-v1` (≤ 64).** It preserves mass, elements and first moment, and passes the
  `CutReductionRef` invariance check (re-projection is idempotent). Otherwise the refusal is
  `ASSAY_REDUCTION_UNQUALIFIED`. Thermo results return as *intensive* properties only, such as K-values, a phase
  fraction per lump or an enthalpy. Amounts return by applying each lump's split fraction to its member bins with
  largest-remainder apportionment, which is exact once the f64 split fraction is canonicalized to an integer weight
  and apportioned by §14.13's rule (FE-35; EDR PH-01).
- **Thermo certification.** PR76 κ only; there is no PR78, SRK, GS or VLLE. Heavy, H₂ and aqueous regimes are
  `uncertified` and capped at `ModelledUncalibrated` (DR-X2-9; OPEN-R1-12; UA-FORL-05..08). RR1's negative finding
  stands: FrankenSim has no TBP, Riazi, Twu or pseudo-component code. Everything that turns an assay into PR components
  is written downstream (§55).

### 14.12 Gates, refusals, OPEN items, failure modes, phases

**Gates.** G-SP-01 (with the §14.5 test and its FE-35 arm), G-SP-07, G-SUPPORT, and the ADR-026 freeze. **Refusals.**
102 (subcase `reaction_matrix_not_conserving`), 104, 105, 106, 203 `property_uncertainty_unknown`, 511
`identifier_not_strict_string`, 911 `matdb_id_collision`, 914 `pack_prefix_unratified` (no pack before OPEN-OWN-02),
917 (subcase `lump_bound_as_molecule`), and the §60.9 keys `apportionment_domain_exceeded`,
`molecular_realizability_failed` and `method_observable_mismatch` (§14.13, §14.10).

| ID | Question | Default (fail-closed) | Deciding evidence |
|---|---|---|---|
| OPEN-SP-02 | Attribute schema v1 | the `SubRow` list above; additions are new schema versions | BET-01 differential tests |
| OPEN-SP-09 (new) | τ_ret and the residual policy | τ_ret = min(0.01, min τ_c); certified per-origin bound e_o + residual; exact keep or rehydration from movement history before a crossing; worst-case cards and 204 only when the bound can change the verdict (§14.7; R3-cod_1-09) | BET-SP-05 design review (M1); the two G-TANK-01 re-entry and concentration fixtures |
| OPEN-SP-10 (new) | TAN encoding | additive acid account, µmol KOH-eq; carboxylic floor O ≥ 2·acid as a REM bound when O is unmeasured, a warning on measured assays, a 105 refusal only on synthetic fixtures (§14.4) | Tier-C TAN blending checks (internal) |
| OPEN-SP-12 (new; R1-agy_1-03) | Coupling trace-scale reactions (salt hydrolysis, organic Cl → HCl, caustic, NH₄Cl) to µmol bulk H, O, N | `trace_carry` per bulk species, settled in whole µmol; closure checked at nmol grain (§14.8); a kernel that rounds either grain fails G-SP-01 | §14.5 property test extended to desalter, CDU-overhead and HT-effluent fixtures |
| OPEN-SP-13 (new; R1-agy_1-03) | COS and CS₂ at SRU/TGTU ports | not defined species: the L1 SRU/TGTU emits none at its ports (the TGTU hydrogenates them to H₂S, §18.7); an L2 result that leaves COS or CS₂ at a port is refused (106) until reserved slots exist in a new basis revision | SRU L2 (Gibbs) admission |
| OPEN-SP-06 | Offer `forl-basis` as a shared suite crate | refining-local; propose upstream after M2 | chemistry's ratification |
| DR-02 | product-tank cohorts | none; CoA as event plus certificate | BET-SP-05 |

**Failure modes.**
- Somebody reintroduces a stored mass column "for speed": INV-SP-13 and the freeze test catch it.
- A kernel sums `IdealVol60` as if conserved: the closure-check lint catches it.
- A map silently loses heavy-end mass: 104 and the 10⁻⁹ aggregation check (RR6 pitfall list) catch it.
- A sub-account and its parent are rounded independently, so a child breaks its bound: hierarchical apportionment
  (§14.11) and the G-SP-01 S = 4 / refractory S = 3 fixture catch it.
- A trace or carry term is converted to pg and truncated per split: the fg identity (§13.3) and the G-SP-01
  split–recombine fixture catch it.
- An unregistered average sneaks into a planner row: G-SUPPORT catches it.
- A variable lump is called a fixed-formula species (EDR PH-02): the `ComponentKind` of every slot is in the layout
  digest, and 917 `lump_bound_as_molecule` refuses the adapter call.
- A protocol output is compared with an equilibrium property, or one method's value is used against another
  method's spec (EDR PH-07): `method_observable_mismatch` refuses it.

**Phases.** `forl-basis`, `forl-stream` and `forl-balance` ship at M0 (K, Cx-free), including the FE-35
`ComponentLayout`, exact apportionment, `StoichMatrix` with independent A·N = 0 verification and `RealizabilityCheck`
(§14.13). `lumps-v1` and the thermo bridge ship at M1. `mths-n-v1` maps ship at M2–M3; the M1 L2 Smith card runs on P/N/A lumps from bin
sub-accounts or a fixture PIONA, never MTHS-projected.
Pseudo-component packs ship at M3 under UA-FORL-04 after OPEN-OWN-02.

### 14.13 Exact material semantics: layout, extents, realizability and apportionment (FE-35; EDR PH-01–PH-03, C08)

**Canonical home (DESIGN; FE-35).** This subsection is the single definition of the component kinds, the layout,
reaction extents, the realizability check and exact apportionment; §13.3 states the laws that use them, and every
other section cites them. It replaces three wrong propositions: that defined species are conserved (they are balanced
through reaction extents), that variable lumps such as coke or C8 aromatics are fixed-formula species, and that a
largest-remainder split over f64 quotas is exact.

```rust
/// forl-basis (K0, M0). One canonical layout per BasisRev; part of the ADR-026 freeze; a change mints a new BasisRev.
pub enum ComponentKind {
    DefinedSpecies  { species: SpeciesToken, formula: FormulaId, standard_state: StdStateId }, // fixed formula
    AttributedLump  { lump: LumpClassId, card: LumpCardId },         // carries its own atoms; unresolved composition
    Pseudocomponent { cut: CutId, characterization: CharMethodId },  // a boiling-range bin; never a MoleculeId
    Unresolved      { reason: UnresolvedReason },                    // atom-carrying residual awaiting characterization
}
pub struct ComponentLayout {
    pub basis: BasisRev, pub digest: Digest32,
    pub slots: Box<[(ComponentIx, ComponentKind)]>, // stable ComponentIx order is the apportionment tie order
    pub formula_table: FormulaTableDigest,          // A's columns for DefinedSpecies; lumps and bins carry atoms as state
}
/// forl-balance (K2, M0).
pub struct StoichMatrix {                           // N: species × reactions, admitted on a unit card
    pub card: UnitCardId, pub species: Box<[ComponentIx]>, pub reactions: Box<[ReactionId]>,
    pub nu: Box<[i32]>,                             // integer stoichiometric coefficients
    pub proof: ConservationProof,                   // A·N = 0, recomputed by forl-verify from card bytes + formula table
}
pub struct ReactionExtent(pub i64);                 // µmol per step; Δn_species = N·ξ exactly
pub struct RealizabilityCheck {                     // separate from element closure
    pub target: ElementVector, pub candidates: Box<[ComponentIx]>, pub bounds: SubAccountBounds,
    pub outcome: Realizability,
}
pub enum Realizability { Realizable { composition: Box<[i64]> },          // n ≥ 0 with A_s·n = target, bounds hold
                         NotRealizable { farkas: Box<[Ratio]> } }         // (y, z ≥ 0): yᵀA_s + zᵀB ≥ 0, yᵀtarget + zᵀb < 0 over B·n ≤ b; or an integrality witness
pub struct ApportionmentReceipt {
    pub column: ColumnKey, pub total: i128, pub weights: Box<[u64]>, pub denominator: u64,
    pub weight_deviation: Ratio,                    // exact max_j |w_j/D − f_j/Σf| against the model's floating weights
    pub remainder_units: u32, pub tie_order: TieOrder /* StableComponentIx */, pub domain: ApportionmentDomain,
    pub digest: Digest32,
}
```

**One implementation, no upward edge (DESIGN; P1 S2 G03 I8).** forl-basis (K0) declares the pure `ExactApportioner`
and `RealizabilityOracle` interfaces (§60.3). forl-balance (K2) alone implements them, and a lint bans any other impl;
K0 and K1 callers (forl-basis, forl-stream, forl-assay cutting) and forl-thermo-bridge receive them by injection. Only
forl-stream and forl-balance construct the §60.9 subcases (the owner cell of `apportionment_domain_exceeded`); every
other injected caller returns the implementation's refusal unchanged, `raised_by` forl-balance. The differential test
is kept.

**Exact apportionment (DESIGN; EDR PH-01, C08).**
1. *Weights.* Card weights are declared as exact rationals. Weights a model computes in floating point are
   canonicalized once, as w_j = round-half-even(f_j/Σf · D_card) for the card's declared D_card, after validating
   that every f_j is finite and nonnegative and Σf > 0. That is the only floating step. It belongs to generation, so
   its scope is `ComputationDeterminism`, and the receipt stores the integer weights and the exact deviation bound, so
   verification never repeats it. Then D = Σ w_j.
2. *Domain.* The declared `ApportionmentDomain` bounds X and D so that every product X·w_j fits checked `i128`
   (per-step `i64` columns with D < 2⁶³ always do, since X·w_j < 2¹²⁶). X = 0 gives all zeros; X ≠ 0 with no
   recipient or all-zero weights, a negative or non-canonical weight, or a product outside the domain refuses (§60.9
   key `apportionment_domain_exceeded`).
3. *Quotients.* x_j = ⌊X·w_j / D⌋, r_j = X·w_j mod D, R = X − Σ x_j, with 0 ≤ R < (number of recipients) checked.
4. *Remainder.* The R units go one each to the largest r_j; equal r_j go to the lower `ComponentIx`. Σ x_j = X and every
   x_j ≥ 0 by construction.
5. *Signed columns.* A signed column (trace carries, §14.8) apportions |X| and restores the sign, so
   apportion(−X) = −apportion(X).
6. *Nesting.* Hierarchical sub-accounts (§14.11) apply the same rule to each disjoint category, then derive parents
   as sums.

> **Known answers (DER, python3 -I).** FX-EDR-02 (§13.3): X = 2⁵⁴ − 1 over (½, ½) gives (9,007,199,254,740,992,
> 9,007,199,254,740,991), totalling X, where the f64 rule totals X + 1. `i64::MAX` = 9,223,372,036,854,775,807 over
> (1, 1, 1) gives (3,074,457,345,618,258,603, 3,074,457,345,618,258,602, 3,074,457,345,618,258,602). X = 6 over
> (1, 1, 1, 1) gives (2, 2, 1, 1): R = 2 and the four remainders tie, so the two lowest `ComponentIx` take the units.
> X = 1,000,001 over (4127, 3311, 2562)/10⁴ gives (412,701, 331,100, 256,200).

**Domain test set (G-SP-01 FE-35 arm; EDR PH-01, C08).** X near 2⁵³, 2⁵⁴ and `i64::MAX`; one, two and many
recipients; near-tied quotas; all-zero weights; an `i128` overflow probe; signed trace carries; nested sub-accounts;
sub-quantum flows (X smaller than the number of recipients); the same flow partitioned into different timesteps; and
one-ulp perturbations of the floating weights. A one-ulp perturbation may legitimately change the generated integers.
Each frozen ledger still verifies byte-identically on both ISAs and still conserves, and that is the only cross-ISA
claim.

**Reaction extents and realizability (DESIGN; EDR PH-03).** A unit card admits N only with a `ConservationProof` that
`forl-verify` recomputes independently; A·N ≠ 0 refuses `reaction_matrix_not_conserving` (a 102 subcase). A kernel
emits integer extents ξ; species change by Nξ, and pseudo-component and lump atoms are apportioned to close the
element contract (§13.3). A product written into defined-species columns needs `Realizability::Realizable`: a
nonnegative composition over the admitted candidate species that matches the element target and the sub-account
bounds. The check is a small exact rational feasibility problem, and its negative answer carries a Farkas witness that
`forl-verify` checks without re-solving.

> **Known answer (DER, python3 -I; FX-EDR-20 realizability arm).** Target C = 10, H = 20 µmol over {CH₄, C₂H₆}: the
> unique solution of a + 2b = 10, 4a + 6b = 20 is a = −10, b = 10, so the target is not realizable. The witness
> y = (−3, 1) gives yᵀA = (1, 0) ≥ 0 and yᵀtarget = −10 < 0. Over these two species a 10 µmol C target is realizable
> in rational composition only for 30 ≤ H ≤ 40 µmol (3 ≤ H/C ≤ 4), and in integral µmol composition only for even H in that range (b = (40 − H)/2). A target excluded only by a sub-account bound is refused with a bound-aware Farkas pair (y, z), and a rationally feasible target with no integral composition with an integrality witness (a lattice certificate, or the bounded enumeration record); the checker verifies either without re-solving. The unrealizable product refuses `molecular_realizability_failed` or stays
> an attributed lump carrying its atoms.

**Lumps (DESIGN; EDR PH-02).** An `AttributedLump` is element-conserving, with feasibility constraints from its card
(H/C band, heteroatom bounds, property domain) and its unresolved composition carried as uncertainty. Its thermo goes
through the lump route of §54.2 (R-ST-5; INV-FLG-04). A request that binds it as a molecule refuses 917
`lump_bound_as_molecule`; a request that converts it to a defined species (coke to elemental C) needs an admitted
reaction with A·N = 0 and a passing `RealizabilityCheck`, so the plain conversion refuses.

**Consumers.** §13.3 (laws and kernel order), §14.4 (`StreamState` rows), §14.6, §14.11 (maps), §16.2.4 (quantize and
close), §17.3 (FCC), §18.3 (SMR), §19.6 (combustion), §20.3 (tank transfers) and §27.2 (tieout columns), and §54.2
and §55 for the adapter side.

## 15. Crude and feedstocks: assays, identity, contaminants (TAN, salts, metals, Cl), compatibility, the crude-valuation card (CVC)

### 15.1 Verdict

| Question | Verdict | Label | Basis |
|---|---|---|---|
| What is a crude grade? | A **distribution** (`CrudeGradeCard`). Each lot draws a seeded deviation the agent never sees | DESIGN; FACT that named grades vary | E066; DR |
| What is an assay? | A bitemporal `AssayRevision` with method, basis, custody and rights; transformations are derived records | DESIGN | B3 §3.2; R1 §4.3 |
| Assay → basis | D86/D2887/D1160 → TBP → 1 °C curve → 5 °C bins → per-bin SG and attributes → REM completion → `CrudeBasisCard` | DESIGN; equations FACT with oracles | RR6 §1.2–§1.4 |
| Contaminants | TAN, salts, Cl, Ni/V, Na, Hg, As, Si carried in C0 accounts from M0; damage slots at M1 (`forl-truth`, §15.5); mechanism cards scored at M4 | DESIGN | FE-27; IW-01; DR-04 |
| Compatibility | Wiehe S_BN/I_N, max over oils present, order-of-addition transients, margin | DESIGN; equations FACT | RR6 §1.6 |
| Crude valuation | The CVC computes finite-parcel P* under compatibility, tank reachability and binding offsites; it ships at A2 | DESIGN | E067; X1; DR-X1-13 |
| Validation | G-M1-REVEALED-SLATE on withheld EIA-814 with capacity, transport and ownership/licence/OFAC controls; KILL-CVC | DESIGN | X1; FE-33; BET-09 |
| Rights | Layer A redistributable; Tier-C `TierCInternalCalibrationOnly`; ASY-04 `ReferenceOnlyNoDerivedFit` | DESIGN; licence wording per RR5 | FE-23; FE-09 |

### 15.2 How a refiner recognises it

The crude trader buys a grade, gets a cargo, and lives with the difference. The lab's assay is months old. The cargo's
resid yield is 2 vol% higher than the assay said. The desalter upsets because two crudes are incompatible when blended
in the wrong order. A high-TAN opportunity crude looks cheap until the vacuum transfer line corrodes. The planning LP
values the cargo by its shadow prices and gets a number that is degenerate within a range. FORL models each of these:
lot deviation, assay staleness, compatibility margins, contaminant accounts, and P* reported as a range with its
binding constraints. As DR puts it, "the AI does **not** replace the LP; it improves inputs" (DR:577). Crude
valuation and compatibility is DR's #1 AI lever (E079).

### 15.3 Crude identity, assays and rights

**Identity (R1 §4.3).** `GradeToken` = `grade:<slug>` (e.g. `grade:wcs-hardisty`); a bare grade name is refused (112,
exit 3). `CrudeGradeCardId` = `card:crude:<grade>@<rev>`. `CrudeLotId` = `lot:<site_uid>:<yyyymmdd>:<seq>`, which holds
`OriginId`s. Public assays are `SRC:ASY-nn`.

**Named grade versus cargo (E066; DR quotes, not independently verified [U]).** WTI Midland is nominally 40–44 °API at
S < 0.20 wt% (S&P, July 2026). WCS samples ran 19.8–20.7 °API and 3.68–3.85 wt% S (Aug–Oct 2026). Maya is about 21–22
°API and 3.4 wt% S. "Named grades are not invariant assays." DR's crude variables are API, TBP, S by fraction,
viscosity, pour and wax, TAN, N, Ni/V, Na and salts, BS&W, CCR, asphaltenes, chlorides and Hg.

```rust
pub struct CrudeGradeCard {                         // forl-assay (K, M1); kept out of the M0 manifest slice (FE-02)
    pub id: CrudeGradeCardId, pub grade: GradeToken,
    pub kind: FeedKind,           // Crude | Condensate | Intermediate | Blendstock | Renewable(reserved)
    pub nominal: CrudeBasisCardRef,                 // cut assay on tbp5c-v1 with per-bin SG and SubRow, acid, traces
    pub variability: AssayVariabilityModel,         // lot-to-lot distribution (fitted internally; §15.3 rights)
    pub compat: WieheCard,                          // S_BN, I_N bands; method (heptane dilution | D7157 | D7060)
    pub contaminants: ContaminantProfile,           // TAN, salts, Cl(org), Ni, V, Na, Hg, As, Si, BS&W (§15.5)
    pub thresholds: PresenceThresholds,             // τ_c per contaminant and property (R1 §4.3)
    pub sources: Vec<AssayRevisionId>, pub licence: LicenceClass, pub lane: EvidenceLane,
}
pub struct AssayRevision {                          // id = Digest32 of all fields (R1 §4.3)
    pub grade: GradeToken, pub batch_or_composite: BatchRef, pub method: AssayMethod, pub sampling: SamplingRef,
    pub observed_at: SimTimeNs, pub available_at: SimTimeNs,     // lookahead → 510
    pub units: UnitsDecl, pub curves: Vec<Curve>, pub custody: CustodyRef, pub data_use: LicenceClass,
    pub source: SourceDigest,
}
// Truth side only: TruthParams.lot_deviation: BTreeMap<OriginId, AssayDelta> — sealed (314 on access).
```

An `AssayRevision` preserves method identity, pressure convention, mass/volume/mole basis, density reference
temperature, BS&W and conversion direction. Every transformation is an evidence-linked derived record. Compatibility
evidence is a separate claim. Lanes stay separate through packs and caches (B3 §3.2).

**Sources and rights (RR5; FE-09; FE-23).**

| Source | Size | Class | Use |
|---|---|---|---|
| DOE SPR (`SRC:ASY-12`) | 16 XLS, 2021–2026 vintages | Layer A; public domain (licence wording [U]) | named-synthetic fit, shipped, once BD-375 records its statutory basis or `UseGrant` (OPEN-DATA-02; §49.3) |
| NOAA ADIOS (`SRC:ASY-13`) | 1,460 records, 1,079 crude | Layer A; strip ExxonMobil-sourced records by provenance | shipped |
| COA (`SRC:ASY-15`) | 9,076 analyses, 1920–1983 | CC BY 4.0, attribution-only (Tier B, DR-X1-17) | shipped with attribution |
| ANP Brazil (`SRC:ASY-09`) | ~79 streams: API, S, TAN, N | Layer A | shipped |
| ECCC (`SRC:ASY-14`) | 124 records, OGL-Canada, frozen 2021 | Layer A | shipped |
| ExxonMobil, bp, Equinor (`SRC:ASY-01..03`) | 42 / 36 / 46 | `TierCInternalCalibrationOnly` | internal fits only under a `UseGrant` with `Fit` (§49.3; FE-37); never packed |
| crudemonitor (`SRC:CA-45`) | 70 streams; ~2–3 samples per month; density, S, TAN, MCR, metals, SimDist | `TierCInternalCalibrationOnly`; non-commercial | lot-variability fits, internal, only under a `UseGrant` with `Fit` for a non-commercial purpose (§49.3; FE-37) |
| TotalEnergies (`SRC:ASY-04`) | 58 | **`ReferenceOnlyNoDerivedFit`**: "prohibits copying/redistribution, direct or derived" | never fitted (509) |

Layer A ships named-synthetic crudes such as "USGC medium sour A". Layer B is internal: it stores URLs, dates and
hashes only, and publishes error metrics only. **BET-B5-6** (alias BET-WDG-06) says the Layer-A synthetics reach < 5%
cut-yield RMSE on held-out Tier-C assays. Its falsifier is > 10% cut-yield RMSE or > 0.5 wt% S RMSE. R1 §4.3 lists
`SRC:ASY-01..04` together as Tier C; FE-23 overrides it for ASY-04.

### 15.4 Cutting an assay onto the basis

**Pipeline (B1 §6.4; RR6 §1.2–§1.4; DESIGN with FACT equations).**
1. **Ingest.** Ingest the assay document (D2892/D5236 TBP, gravity curve, cut properties). Bases are typed: D2887 is
   on a wt% basis, and a volume/mass mix-up cannot compile.
2. **To TBP.** Convert D86, D2887 and D1160 to TBP, using API 1994 by default. Monotonicity is a post-condition (105).
3. **Vacuum to atmospheric.** Use Maxwell–Bonnell with typed units, so the °R/K bug cannot compile.
4. **Bin.** Build the 1 °C cumulative curve on `tbp1c-v1`, then restrict to 5 °C bins (exact).
5. **Per-bin SG and attributes.** SG comes from the gravity curve or a constant-K_W back-solve. Element and structural
   accounts come from mid-volume interpolation of cut properties, n-d-M for carbon types, D3343 for H and the acid
   account from cut TAN.
6. **REM completion.** Run offline: Newton on the dual by default; a convex problem on Clarabel's exponential cone only
   once OPEN-OWN-17 admits Clarabel (FE-17; scratch or dev until then). It fills unmeasured accounts at maximum entropy subject to the measured cuts and the §14.4 bounds.
7. **Emit.** Emit a `CrudeBasisCard` with a widened band (a θ* axis) above 850 K (576.85 °C) AET; the basis itself
   runs to 850 °C (1,123.15 K), so the two thresholds differ (R3-cod_1-19). Heavy-end uncertainty is RR6's risk 1.
   A **measured residue** beyond the assay endpoint, or outside the basis, whose potstill reports no internal curve is
   carried as an explicit endpoint-tagged component (cut [endpoint, open), element and sub-accounts from the measured
   residue properties), never spread over the last narrow bins, which would bias VDU depth and coker feed. It stays in
   inventory and remains eligible for bottoms routing (VDU bottoms, coker, SDA, asphalt, fuel oil); a cut that would
   subdivide it without a qualified tail model refuses 106. The account layout and its aggregation test are frozen at
   basis admission (a new basis revision, §14.3). G-CRUDE-01 includes a 75 wt% evaluated distillate plus 25 wt%
   undifferentiated measured residue: 100% of the mass and elements is retained, and a deeper cut past the observed
   endpoint refuses.

**API 1994 D86 → TBP (°F).** T_TBP,50 = 0.87180 · T_D86,50^1.0258; ΔT_TBP,i = A_i·ΔT_D86,i^B_i, with (A, B) for the
segments 100–90 (0.11798, 1.6606), 90–70 (3.0419, 0.75497), 70–50 (2.5282, 0.82002), 50–30 (3.0305, 0.80076), 30–10
(4.9004, 0.71644) and 10–0 (7.4012, 0.60244).

> **ORC-05 (reproduced here, python3 -I).** D86 {91, 128, 174, 218, 267, 330, 415} °F at {0, 10, 30, 50, 70, 90, 100}%
> gives TBP **{14.3, 79.5, 155.6, 218.4, 279.9, 349.3, 538.0} °F**, within ±0.1 °F.

**Maxwell–Bonnell.** log10 P = (2663.129X − 5.994296)/(95.76X − 0.972546); T′_b = 748.1X/(1/T + 0.3861X − 0.00051606)
(K form). The Watson correction is T_b = T′_b − 2.5·f·(K_W − 12)·log10(P/760). **ORC-06:** 437 °F at 40 mmHg with
K_W = 12 gives 1,094.94 °R (635.27 °F, shown as 635 °F; R5-cod_1-11). Using the K-form constants with °R gives 572 °F, which is the bug that typed units
prevent.

**Characterization.** K_W = MeABP[°R]^{1/3}/SG; API = 141.5/SG − 131.5. The constant-K_W back-solve is
K_W = SG_crude⁻¹·Σ v_i·T_b,i^{1/3}/Σ v_i. RD87 gives M from (T_b, SG) (ORC-11: n-C8 M = 114.9, T_c = 571.6 K,
P_c = 24.33 bar). Accuracy is T_c ~1%, P_c 3–5% and M 3–5%, and error grows above 850 K AET and for K_W < 10.5 (RR6).
Commercial cut defaults are 25 °F wide to 800 °F, 50 °F to 1,200 °F and 100 °F above, giving 30–60 cuts.

**Pitfalls turned into refusals (RR6).**
- Mixing bases → typed units (compile error).
- Non-monotonic curves → 105.
- Extrapolating beyond the potstill end point, or creating residue the assay does not contain → 106 (B3 §3.2: no
  extrapolation that creates missing residue). Residue the assay *does* measure is retained as step 7's
  endpoint-tagged component, not refused.
- Volume-basis sulfur → G-SUPPORT.
- Losing light ends → species ledger.
- Mass loss on aggregation → the 10⁻⁹ check, then exact integers.
- K_W from VABP → a typed MeABP.

**Pseudo-component binding.** `PseudoBinding {pseudo_id, model_id, surrogate_elements: Option<ElementalAssayRef>,
fit, reference}` (canonical in §54.3, which drops B3's generated `SpeciesId`) ties a cut to its matdb pseudo-component (UA-FORL-04). `MaterialRequirement {use_case, state:
MaterialStateId, properties, regime: ValidityBox, evidence_floor}` declares what a consumer needs (B3; §54).

### 15.5 Contaminants

| Contaminant | Carried as (§14) | Threshold or mechanism (RR6 §7.2; IW-01) | Consumers | First consumer (every account exists from M0, §14.4; INV-SP-15) |
|---|---|---|---|---|
| TAN (naphthenic acids) | acid account per bin | NAC when TAN > ~0.5 mg KOH/g at 220–400 °C with velocity and shear; API 581 rates are licensed (OPEN-OWN-04); S–NAC interaction | CDU/VDU circuits, `forl-integrity`, CVC integrity column | accounts M0; slots M1 (`forl-truth`); cards M4 |
| Sulfur, refractory S | S, `s_refractory_umol` | McConomy sulfidation 230–400 °C; low-Si carbon steel (Richmond 2012); Couper–Gorman for H₂/H₂S | HT severity, H₂, SRU load, integrity | M1 |
| Basic N | `n_basic_umol` | FCC and HCU catalyst poison; NH₄HS: K_p = mol% NH₃ × mol% H₂S | FCC, HT/HCU, REAC | M1 |
| Inorganic salts | whole-stream NaCl, MgCl₂, CaCl₂ | desalter 90–99% plus caustic; hydrolysis MgCl₂ > CaCl₂ ≫ NaCl; HCl dew point | desalter, CDU overhead | M1 |
| Chloride → NH₄Cl | Cl (salts + organic) | deposits when p_NH₃·p_HCl > K_p(T), ln K_p = A − B/T, ΔH ≈ 176 kJ/mol | CDU overhead, HT effluent | M1; M4 cards |
| Ni, V | bulk per bin | concentrate in resid; to catalyst holdup and coke [U on the rates] | FCC e-cat, resid HT, coke quality | M1 |
| Na | trace | FCC catalyst poison [U] | FCC | M1 |
| Hg | trace | partitions to light ends [U on the partition model] | gas plant, wastewater, product specs | M1 |
| As, Si | trace | naphtha HT catalyst poisons; Si from coker antifoam [U] | NHT, reformer, isom | M1 |
| S into isom | S in isom feed | chlorided-alumina isom needs feed S < 0.5 ppm | NHT → isom | M1 |

**Damage at M0 and M4 (DR-04 OPEN).** At M0 `StreamState` carries the damage accounts. At M1 the slots for TAN,
salts, wall loss and mechanism-card ids live in `forl-truth` (BD-142), with `mechanical_integrity_signoff = false` by
type; `forl-integrity` ships at M4 (§60.3), where mechanism cards are scored (§21). The default is fail-closed: the CVC's integrity term is an `Elicited` diagnostic column that does
not enter the ranking until G-M1-REVEALED-SLATE, run with and without it, shows lift. IW-01's kill test: on seeded
slates varying S and TAN, the integrity term must change the CVC ranking in a pre-declared fraction of slates. If it
does not, the ledger is kept for reliability seasons only and the column is dropped. When the term is computed, its
probability-of-failure change is a probability over a stated exposure horizon under a stated baseline inspection and
operating policy, P = 1 − exp(−∫h dt) from §21.7's typed hazard, never a frequency used as a probability (EDR PH-14;
FX-EDR-10).

### 15.6 Compatibility (Wiehe)

**Equations (RR6 §1.6).** With δ the solubility parameters of heptane (H), toluene (T), the oil, and the flocculation
point (f):

    I_N  = 100·(δ_f − δ_H)/(δ_T − δ_H)          S_BN = 100·(δ_oil − δ_H)/(δ_T − δ_H)
    heptane dilution and toluene equivalence:  I_N ≈ TE,  S_BN = I_N·(1 + V_H/V_O)
    S_BN,mix = Σ V_i·S_BN,i / Σ V_i            compatible  ⇔  S_BN,mix > max_{i present} I_N,i

The max runs over oils present in the mixture, including every intermediate state during the order of addition.
Patents apply a margin, for example S_BN,mix > 1.4 × I_N,max. A non-asphaltenic oil (I_N = 0), such as a paraffinic
shale crude or a condensate, can still precipitate another oil's asphaltenes. *Fixture (DR-G F-02; arithmetic DER):* a 50/50 blend
of a condensate (S_BN 24, I_N 0) and an asphaltenic heavy sour (S_BN 62, I_N 46) has S_BN,mix = 43.0 < 46 →
`Incompatible`, while a single medium sour with the same 31.50° API and 1.95 wt% sulfur (S_BN 58, I_N 28) is
`Compatible`. The pair is a planted defect for any screen that decides compatibility from bulk API or sulfur. Other indices are recorded as evidence:
the P-value (visbreaker tar P ≥ 1.05–1.15 [R]), ASTM D7157 and D7060.

**Representation (DESIGN; DR-X4-4; DR-X4-5).** S_BN and I_N are whole-oil properties, so a per-bin value means nothing
after distillation.

```rust
pub struct CompatAccount {                  // crude- and resid-bearing streams only
    sbn_v: i128,                            // Σ S_BN(milli) × IdealVol60(µL); additive under mixing
    in_override: Option<(i32, KernelReceipt)>, // set by a kernel for a cracked resid (e.g. visbreaker tar)
}
// S_BN,mix = sbn_v / ΣIdealVol60.  I_N,max = max over origins with share ≥ τ_c of card.I_N  (or in_override;
// or the worst residual card). It is never averaged and never stored as a join.
pub enum CompatVerdict { Compatible { margin: CompatMargin }, Marginal { margin: CompatMargin }, Incompatible, Unresolved }
pub enum CompatMargin { Ratio(Ratio), NoPositiveInsolubilityThreshold }  // the second when S_BN,mix > 0 and max I_N = 0 (no division)
```

> **Zero insolubility threshold (DESIGN; X2 #168).** When a nonzero-volume stream has S_BN,mix > 0 and max I_N = 0
> (all-non-asphaltenic origins), m_c = S_BN,mix / max I_N would divide by zero, which `Ratio` cannot carry. The verdict then
> carries `CompatMargin::NoPositiveInsolubilityThreshold`, handled explicitly by the fouling and desalter consumers.
>
> **Worked example (TOY inputs; DER).** Heavy sour H has S_BN = 60 and I_N = 40. Check: heptane onset at
> V_H/V_O = 0.5 gives S_BN = 40 × 1.5 = 60. Paraffinic light P has S_BN = 20 and I_N = 0. With P's volume fraction v:
> S_BN,mix = 60 − 40v and I_N,max = 40.
> - **Compatible** iff 60 − 40v > 40, i.e. v < 0.5. With the 1.4 margin (> 56), v < 0.10.
> - At v = 0.25: S_BN,mix = 50 > 40 (margin 1.25). That is compatible by Wiehe and `Marginal` by the patent margin.
> - **Order of addition.** Adding H into a tank already holding P makes the first barrels of H see v → 1 and
>   S_BN,mix → 20 < 40, so asphaltenes precipitate, even though the final 25/75 blend is compatible. Adding P into H
>   keeps v small throughout. The screen therefore evaluates the *path* of a transfer, not only its end state.

**Consumers.** The gym makes fouling rate and desalter performance functions of the compatibility margin. Fouling
follows Ebert–Panchal: dR_f/dt = α·Re^β·exp(−E/RT_film) − γ·τ_w, with T_film ≈ T_b + 0.55(T_w − T_b) (ORC-38).
Preheat recovers 60–70% of CDU heat, and fouling cuts CIT by 10–40 °C over months (RR6). DR notes that Blend A (50/50 X
+ Y) and Blend B (the same average API and S) can differ materially. Averages hide compatibility, so the CVC and the
Scheduler's segregation decisions (DC-TANK, §20) both call `CompatScreen`. A Wiehe mixing oracle (single oil returns
itself; the example above) is a candidate for the ORC registry (§64.7).

### 15.7 Opportunity crudes and other feedstocks

An opportunity crude is one whose discount exists because of a property that costs the refinery something: heavy sour,
high TAN, high metals, high salts, poor compatibility, or a light paraffinic crude that destabilizes heavy blends. The
DR test is that the discount must cover H₂, fuel, catalyst, sulfur, coke and maintenance. The marginal cost depends on
the site. "A +2 vol% resid surprise is almost irrelevant at a lightly utilized coker but expensive at a coker-limited
plant" (DR). That is why the CVC values a parcel against *this* site's binding constraints (E068: offsites bind; E069:
short-run flexibility is a few percentage points).

Other feedstocks use the same card with a `FeedKind`:
- purchased intermediates (VGO, atmospheric resid, naphtha) as assayed streams on `tbp5c-v1`;
- blendstocks (ethanol, MTBE, butane) as defined species;
- co-processing and renewable lumps in the reserved FAME/RD slots, out of the M1 basis (OPEN-SP-04; E077).

Sanctions screening is OFAC data in Gazette (§30). The choice between term and spot supply lives in Netback (§29), where
`CrudeOffer` carries an assay *distribution* and `TermSupply` its volume optionality. Desalter upsets driven by crude
intake and compatibility are modelled in §16.

### 15.8 The crude-valuation card (CVC; alias "D2")

**Hypothesis halves (FE-06).** H-B5-D1 is LP parity and stays downgraded. H-B5-D2 is crude valuation, which X1
resurrected and DR-X1-13 adopted, with DR-25 RESOLVED. The product is the CVC.

**P\* (E067; DR).**

    P*_i = Σ_j Y_ij·N_j + Σ_k B_ik − Σ_m C_im − Σ_n λ_n·A_in − C_freight − C_quality-risk

The terms are product yields Y valued at Netback's **(29.1) netback (§29.3)** N_{j,c,d} for the channel and destination each
marginal barrel is sold into — carrying RVO cost, own-terminal D6 capture (`RINsep`), LCFS/CFR and the non-RFS program
costs exactly as (29.1) in §29.3 defines them (no second netback formula: §29.3 is the single home; spot product value is kept
only as a sensitivity column, never as the valuation basis; INV-CVC-04, R3-cc_A-01) — plus by-product credits B,
variable costs C, shadow prices λ of binding constraints n with crude i's coefficients A, freight, and quality risk.
Buy only while the price D_i is below P* relative to the best feasible alternative:

    buy i  ⇔  (P*_i − D_i) > max(0, max_{a ≠ i} (P*_a − D_a))       (strict, on unrounded values)

**Price basis (DESIGN; R3-cod_1-06).** P* and D are measured at one declared delivery point and price basis, and
freight is charged once, by its declared payer. If D_i is an FOB (origin) price, P* carries −C_freight; if D_i is a
delivered quote that already includes freight, C_freight = 0 in P*. Subtracting freight from P* and comparing it to a
delivered quote that includes the same freight understates headroom by exactly that freight.

**Finite parcels and degenerate duals (DESIGN; RR6 risk 6; by_cod).** A cargo is not marginal, and LP duals are
non-unique under degeneracy. The CVC therefore computes P* by **incremental runs**: multiperiod Slate solves over the
parcel's `window`, with and without the parcel. Each solve uses the arrival-month plan state, including planned
turnarounds and seasonal spec editions, at (29.1) netbacks (§29.3) built from the season's forward curve and the RFS, LCFS/CFR
and non-RFS program editions in force in the window (Gazette, §30); spot product value is reported beside it as a
sensitivity column. The base already holds
`committed`. Price movement between the purchase's pricing window and processing is not part of P*, which is the
parcel's break-even processing value at the declared delivery point. That movement is reported in the attribution
columns (`AttributionColumns`, alias `PoolColumns`; FE-34; §37.8), which explain a realized result and are never
subtracted from the primary utility; a procurement decision that correctly anticipates the window's drift is scored
through `OwnerValue` like any other decision. Both objectives are measured at the same delivery point, with the candidate's invoice set to zero, so the
difference is the parcel's break-even value.
- **Solver bounds (C0).** For Q delivered barrels, each paired case gives P* ∈ [(L_with − U_base)/Q,
  (U_with − L_base)/Q], where [L, U] are each solve's certified objective bounds from the §26.6 checker (a feasible
  lower witness and a dual upper bound for the same model). A degenerate optimal dual can vary while the primal
  objective is unique, and a finite parcel can cross several basis changes, so dual ranges never bound P* (R3-cod_1-06).
  TOY: a candidate objective in [120, 121] and a base in [100, 102] give [18, 21] per unit, whatever the backend.
- **Declared range.** The assay-lot and scenario range (lot draws, forward-price scenarios) and its coverage method
  are recorded separately from the solver bounds. This is the range the calibration column below checks against
  P*_truth.
- **Dual ranges** (IPM analytic-centre and extreme duals, §26.7) are used only for marginal explanation of the
  `terms`.
- **Resolving prices.** A `PriceTo` is computed against the strict, unrounded headroom test and every feasible
  alternative, at the actual price tick: an executing offer sits one tick inside the displayed boundary.

It applies three screens:
- compatibility along the receiving tanks' path (§15.6);
- tank reachability: can the parcel be landed and segregated within the window (§20);
- offsites that bind only at parcel scale (amine, SWS, SRU, H₂; 111).

It compares against no-purchase and capacity-only controls (by_cod PQ-5). DR's H₂ example: a $20 incremental product
value at $5 supply cost is worth $15 at the margin.

```rust
pub struct CrudeValuationCard {                        // DC-CRUDE; seat CrudeTrader; authority A2; single home (§52.2 projects it)
    pub parcel: CrudeOfferRef, pub card: CrudeGradeCardId, pub site: SiteUid, pub as_of: SimTimeNs,
    pub window: ProcessingWindow,                      // arrival → tank exit: plan periods and forward curves used
    pub committed: Vec<CrudeOfferRef>,                 // parcels already bought for that window (held in the base run)
    pub p_star: Range<UsdPerBbl>,                      // declared assay/scenario range at (29.1) netbacks (§29.3; lot draws, scenarios)
    pub p_star_bounds: Range<UsdPerBbl>,               // certified solver bounds per paired case (§26.6 witnesses)
    pub p_star_spot_sensitivity: Range<UsdPerBbl>,     // spot-priced sensitivity column; never the ranking basis (R3-cc_A-01)
    pub coverage: CoverageMethod,                      // how `p_star` was formed and its declared coverage level
    pub price_basis: PriceBasis,                       // delivery point, freight payer; freight charged once
    pub terms: PStarTerms,                             // Y·N ((29.1) netbacks; spot as sensitivity), B, C, λ·A by constraint id,
                                                       // freight, quality risk; each term a ClaimRef with EvidenceClass and LaneSet (§8.6)
    pub binding: Vec<ConstraintPassportId>,            // which rows bind, from what_binds (§42)
    pub compat: CompatVerdict, pub reachability: Reachability,
    pub integrity: Option<Elicited<UsdPerBbl>>,        // DR-04: diagnostic column, NOT in the ranking by default
    pub fouling: Option<Elicited<UsdPerBbl>>,          // Ebert–Panchal from the I_N margin
    pub controls: ControlValues,                       // no-purchase, capacity-only
    pub rank: RankVerdict,                             // Resolved | Unresolved (204) within δ = $0.25/bbl
    pub resolve: Vec<ResolvingAction>,                 // when Unresolved: PriceTo{d_resolve} | Purchase(InfoPurchase)
                                                       // | Resize{kbbl} | DeferTo{window}, each with EVSI or Δheadroom
    pub claim: ClaimRef,                               // card-level ClaimView: floor EvidenceClass, LaneSet and limiting inputs (§7.4, §8.6)
    pub robustness: RobustnessVerdict,                 // §51.3: ArchetypeRobust | ModelConditional
    pub lane: EvidenceLane,                            // permanent: ArchetypeSimulated on public archetypes (LN-1/LN-2; FE-23)
    pub validation: CvcValidation,                     // Unvalidated | RevealedSlatePassed { test } (G-M1-REVEALED-SLATE)
    pub rights: RightsLabel, pub no_authority: NoAuthorityFlags, // R3-agy_1-12, R3-cc_A-10
}
```

> **Worked decomposition (TOY: every input illustrative; arithmetic DER).** A 600 kbbl parcel of named-synthetic "USGC
> heavy sour A" at a coker-limited archetype:
>
> | Term | $/bbl |
> |---|---|
> | Σ Y·N (product slate at (29.1) netbacks, §29.3; RVO-only fixture audit line: spot value $95.41357 less RVO on 0.70 bbl/bbl obligated domestic yield × §30.4's exact nested RVOcost $9.3051/bbl (displayed $9.31) = $6.51357, giving $88.90; DER, yields TOY; R5-cod_1-09) | 88.90 |
> | Σ B (sulfur and petcoke credits) | +0.35 |
> | Σ C: H₂ 1.30, fuel 0.90, catalyst and chemicals 0.40, desalter and caustic 0.20, sulfur handling 0.30 | −3.10 |
> | Σ λ·A: coker 0.95, SRU 0.35, H₂ plant 0.15 (capacity rent, separate from variable cost) | −1.45 |
> | freight | −1.80 |
> | quality risk (lot-variability draws on the card × coker λ) | −0.40 |
> | **P\* ((29.1) netback basis)** | **82.50** |
>
> Prices are FOB on one declared basis, so freight is charged once, inside P* (R3-cod_1-06). Comparing heavy sour A
> against the best alternative — a light sweet crude with assumed 0.85 obligated domestic yield [U] — at (29.1) netbacks (§29.3)
> versus the spot sensitivity column (decomposing the RVO-only difference in this fixture without creating a second
> netback formula; 0.70 × $9.3051 = $6.51357 and 0.85 × $9.3051 = $7.909335; TOY, DER; R3-cc_A-01; R5-cod_1-09):
>
> | Grade | FOB price | P* at (29.1) netback | Netback headroom | Spot P* sensitivity | Spot headroom |
> |---|---:|---:|---:|---:|---:|
> | USGC heavy sour A (0.70 obligated yield, TOY) | $81.90 | $82.50 | $0.60 | $89.01 | $7.11 |
> | Light sweet alternative (0.85 obligated yield, TOY) | $85.70 | $86.10 | $0.40 | $94.01 | $8.31 |
>
> On (29.1) netbacks (§29.3), heavy sour A leads by **$0.20/bbl, which is inside δ = $0.25**, so the card reports
> `Unresolved` and lists the binding rows instead of a recommendation. Valuing products at spot flips the ranking to
> light sweet by **$1.195765/bbl** before rounding (≈ $1.20/bbl, **4.783 δ** ≈ 4.8 δ), a falsely `Resolved` call for
> the wrong crude, and overstates heavy sour P* by $6.51357/bbl (≈ 26.1 δ; $4.13–11.27/bbl across C070's
> $5.9–16.1/bbl RVO range at 0.70 yield). The coker λ is degenerate over
> $0.60–1.30/bbl. Every λ-dependent term moves with it, and quality risk is draws × coker λ (0.253–0.547), so the
> **dual-sensitivity boundaries** are [82.00, 83.00] (82.50 ∓ 0.35 ∓ 0.147; exactly 82.0026–82.9974; DER). They explain
> the terms; they are not the solver bounds, which come from the paired certified objectives above, and not the
> declared lot/scenario range. The `Elicited` integrity column from §21's example (−$0.085/bbl) is shown separately
> and does not change the ranking.
> `resolve` lists `PriceTo{81.85}` on point estimates ($0.05/bbl, $30k on 600 kbbl) and `PriceTo{81.35}` on the
> sensitivity's lower boundary ($0.55/bbl, $330k on 600 kbbl; 82.00 − 0.65; unrounded 81.3526), then
> `Purchase(Assay)` with its EVSI, then `Resize`. Both prices are displayed **boundaries**: at 81.85 the lead is
> exactly δ, which the strict test does not resolve, so the executing offer is one price tick below (e.g. $81.84 at a
> $0.01 tick), checked against every feasible alternative. **G-CVC-01 (new):** every CVC 204 carries at least one
> resolving action with a computed value (§15.10).

**Surface and authority (B4).** `ask` with question kind `value_crude` returns the LP marginal, the integrity column and
the fouling column separately. The CVC is an A2 card per cargo: the valuation rule and the compatibility screen compile,
and the purchase stays A2 (a named human approves). In the gym, the CrudeTrader seat buys assays (an information
purchase), runs a compatibility check before commingling, and is scored on the paired truth value of its purchases
against BL-LP (§34). Its priced KPIs are delivered cost versus **P*_truth**, assay-surprise cost and demurrage.
P*_truth is recomputed by `forl-arena` on θ* at the realised (29.1) netbacks (§29.3) of the parcel's processing window, never
taken from the seat's own card. A calibration column records, per parcel, whether the card's `p_star` range covered
P*_truth, and the signed error. A seat whose coverage falls below the range's declared level is flagged
`cvc_miscalibrated`; the flag never enters reward. Its range coverage is G-CVC-02's release predicate (§15.10, §66.9;
BD-191; R3-cc_A-02, ruling 2), so a miscalibrated card engine cannot ship.
The Scheduler owns segregation. Public CVC products are §52's.

### 15.9 G-M1-REVEALED-SLATE, BET-09 and KILL-CVC

The CVC can be falsified without private data, by revealed preference (X1). EIA-814 (`SRC:EIA-08`) gives, per import
line: processing company and site (`PCOMP_SITEID`), port, origin, kbbl, API and sulfur. It is monthly from 1986, with
about a two-month lag. It covers imports only, not domestic slates (RR5 gap 3).

**Pre-registration (DESIGN; X1; by_cod; FE-33).** The spec is frozen and digested before any withheld month is opened.

| Element | Specification |
|---|---|
| Unit | site-month (`PCOMP_SITEID` × month), crosswalked to the refinery atlas (§50); placeholder processors (e.g. 2378 "UNKNOWN PROCESSOR-IL") and ambiguous identities abstain |
| Response | change in each site's import heavy share across a declared shock window (kbbl-weighted share below a pre-registered API cut; also a sulfur variant), on **crude** lines only (EIA-814 product code [U on field]). A separate **intermediates arm** (unfinished oils, residual fuel oil, VGO) is scored against `FeedKind` cards (§15.7). A **domestic arm** tests PADD-month Δ API and Δ sulfur of total crude input (PSM `crq`, `SRC:EIA-04`) against the archetype-weighted P* ranking |
| Predictor | the CVC's P* headroom ranking of heavy-sour versus light-sweet parcels at each site's archetype (EIA-820 capacities, IMP-1-admitted), at the shock's prices |
| Shocks | HC-13: Venezuelan imports 505 kb/d in 2018 → ~0 by May 2019; ~200 kb/d Jan 2026 → 701 kb/d Jul → 655 kb/d Aug. HC-24: Russian imports ~672 kb/d in 2021 (derived) → the 2022 ban; this is total petroleum (20% of products, 3% of crude, >half unfinished oils, RR5 HC-24; crude about 200 kb/d [U]). HC-24 is therefore chiefly an intermediates-arm shock and enters the crude arm only at its crude volume |
| Baselines | (1) capacity-only (coking and desulfurization capacity per crude capacity); (2) ownership and licence holder, including OFAC licence holders [U] (DR-X1-13); (3) transport: pipeline and Jones Act availability, port access (FE-33); (4) all three together |
| Statistic | Spearman ρ between predicted and observed Δ heavy share on the withheld months; **lift** = ρ_CVC − ρ_best baseline, and the partial ρ of the CVC controlling for all baselines; an owner × corridor, region and event block bootstrap CI (§52.2; site-level CI as sensitivity only). A pass shows predictive information, not causal `P*` accuracy (EDR CD-13) |
| Split | the calibration shock and the withheld shock are declared before opening, e.g. calibrate on 2018–2019, withhold 2022 and 2026 |
| Pass | lift > 0 with its CI excluding 0 at the pre-registered α, **and** the CVC beats capacity-only |

**BET-09 (meta BET-9; FE-33).** The CVC's P* predicts held-out EIA-814 import-slate responses better than capacity-only,
ownership/licence/OFAC and transport baselines. **Falsifier:** Spearman lift ≤ 0 on the withheld set → **KILL-CVC**
(alias KILL-D2) at M1. Crude valuation then moves to M2-PILOT, and the public CVC is restricted to research
(by_cod PQ-5).

**Power (OPEN-CVC-01, new).** The number of sites with heavy imports in each shock window is unknown until the
crosswalk runs. A one-sided Spearman test at α = 0.05 needs ρ ≳ 1.645/√(n − 1): 0.31 at n = 30 and 0.21 at n = 60
(DER, large-sample approximation). A lift test needs more. **Default:** if n falls below the pre-registered minimum, the
gate reports `underpowered` (715), and the CVC ships as an `ArchetypeSimulated` decision card with no validation claim
(OPEN-SLATE-01, the R1 alias of ADJ OPEN-2). OFAC licence confounding of HC-24 is [U].

### 15.10 Gates, invariants, refusals, OPEN items, failure modes and phases

**Gates and kills.** G-M1-REVEALED-SLATE (predictive rank on public data); KILL-CVC; G-SP-04 (one assay authority feeds every consumer); BET-B5-6
(Layer-A fidelity); G-CRUDE-01 (new): every Layer-A synthetic reproduces ORC-05/06/07/11 through the full §15.4
pipeline and carries its basis-card digest; **G-CVC-01 (new):** every CVC 204 carries at least one resolving action
with a computed value, and on seeded `Unresolved` fixtures an agent acting only on the surface's top action resolves
at least the `StudyDecl`'s declared share. R3-cod_1-06 adds two arms: on a degenerate fixture, changing the optimal
basis or the admitted backend (`fsci-opt`, `fmine-lp`; no production Clarabel while OPEN-OWN-17 is open) leaves the
exactly solved primal value unchanged; and executing the top-ranked `PriceTo` offer at its price tick actually
resolves the 204. **G-CVC-02, P\* correctness (§66.9; BD-191; R3-cc_A-02, ruling 2):** independent known-answer check on
sealed fixture worlds via brute-force re-solve on true parameters θ* bound to the same (29.1) netbacks (§29.3) and program
editions: (a) on ≥ 200 sealed parcels `p_star` covers `P*_truth` at its declared level within ±5 percentage points
(binomial SE 2.12 pp at 90% nominal); (b) planted defects are caught (spot pricing instead of (29.1) netbacks, dropped
λ·A, omitted `committed`, missing turnaround); (c) INV-CVC-03 holds; (d) §15.8's worked decomposition reproduces to the
cent. G-CRUDE-01 also carries §15.4 step 7's measured-residue fixture (R3-cod_1-19).

**New invariants.**
- **INV-CRUDE-01.** No agent-facing crate can read `lot_deviation` (314; compile-fail test with INV-SP-04).
- **INV-CRUDE-02.** Every stored `CrudeBasisCard` passes the §14.4 bounds (sub-accounts, 2·acid ≤ O) and the
  monotone-curve check.
- **INV-CRUDE-03.** A `ReferenceOnlyNoDerivedFit` source never appears in any fit receipt's input digest set (509).
- **INV-CVC-01.** A CVC ranking marked `Resolved` has non-overlapping P* headroom ranges at δ = $0.25/bbl.
  Otherwise it is `Unresolved` (204).
- **INV-CVC-02.** The integrity and fouling columns never enter the ranking while DR-04 is OPEN, unless
  G-M1-REVEALED-SLATE's with/without comparison shows lift.
- **INV-CVC-03 (new).** The `terms` sum to the incremental run's Δobjective per bbl within a declared tolerance.
  Any remainder is printed as a `nonadditive` term, never folded into another term, so an agent can audit the card.
- **INV-CVC-04 (new, R3-cc_A-01).** Every product term and every Slate sale column a CVC solve reads is a (29.1) netback
  `N_{j,c,d}` (§29.3) with its channel and destination (RVO cost, own-terminal D6 capture, LCFS/CFR and non-RFS program costs,
  §29.3 single home); spot product value is kept only as a sensitivity column, and a bare product price is admissible
  only for a product with no obligated channel or program cost. A spot-priced card for an obligated product overstates
  P* by the full RVOcost (C070; §30.4) and is refused at construction.

| Refusal | Exit | When |
|---|---|---|
| 112 bare_grade_name | 3 | a card or move names a grade without `grade:` |
| 212 no_claim_in_domain (subcase `assay_missing`; §60.9, R3-cc_A-13) | 3 | the parcel's grade has no `AssayRevision` known at `as_of`; fix `SupplyInput{field: assay}` via `effect_prepare --class DC-LAB` (gym: `Purchase(Assay)`), or a declared `Transferred{aoa}` analogue with its AOA status |
| 105 attribute_inconsistency | 3 | non-monotone curve; bound violated; residual-origin overflow (until a code is assigned) |
| 106 outside_validity_box | 3 | extrapolation past the potstill end point, or created residue; a cut that subdivides a measured endpoint residue without a qualified tail model (§15.4 step 7) |
| 204 decision_rank_unresolved | 3 | headroom within δ; a residual-origin bound that can change the verdict (§14.7) |
| 314 sealed_truth_access | 7 | an agent reads a lot draw |
| 508 / 509 | 7 | licence taint / derived redistribution prohibited (`SRC:ASY-04`) |
| 510 lookahead | 3 | an assay used before its `available_at` |
| 512 matdb_licence_refused | 7 | a Tier-C-derived pack attempted |
| 715 unpaired_or_underpowered_comparison | 3 | REVEALED-SLATE below its pre-registered n |

| ID | Question | Default (fail-closed) | Deciding evidence |
|---|---|---|---|
| OPEN-SLATE-01 (ADJ OPEN-2) | Is the CVC validated? | ships as `ArchetypeSimulated`, no validation claim | G-M1-REVEALED-SLATE |
| OPEN-CVC-01 (new) | REVEALED-SLATE power | `underpowered` → 715; the default above | crosswalk site count per shock |
| DR-04 | Integrity term in the CVC at M1 | `Elicited` diagnostic only; cards at M4 | REVEALED-SLATE with/without; IW-01 kill test |
| OPEN-CRUDE-01 (new) | Which contaminants the M1 card must carry | all §15.5 rows as accounts; values `Estimated`; unknown → 203 | Layer-A coverage per contaminant |
| OPEN-OWN-04 | API 581, MPMS 11.1, D4737 licensed tables | open equations plus user-table hooks; derived parameters internal | counsel |
| OPEN-SP-04 | Co-processing lumps | reserved slots only | E077 coverage |

**Failure modes.**
- *Assay laundering:* a Tier-C-fitted parameter leaks into a pack. The guards are 508/509/512 and INV-CRUDE-03.
- *Point-assay thinking:* the CVC values the nominal assay and ignores lot variability. Quality risk is a required term.
- *Average-property compatibility:* the screen uses the max over oils present and the path of addition.
- *Archetype-as-fact (meta risk 1):* the CVC's `lane` (and `LaneSet`) stays `ArchetypeSimulated` permanently (LN-1/LN-2; FE-23); passing `G-M1-REVEALED-SLATE` updates only `validation: CvcValidation` (`Unvalidated → RevealedSlatePassed`) and never relabels the card's lane or any term's (R3-agy_1-12, R3-cc_A-10).
- *Confounded revealed preference:* the transport and OFAC controls are required (FE-33). A pass without them is void.
- *Overbroad "no public site data" (E070/E114):* the audit note stands. Par Pacific publishes per-refinery data, so the
  crosswalk should use such disclosures where they exist.

**Phases.**
- **WK0.** Archive EIA-814/820 vintages and the Layer-A assay sets (G-DATA-SNAP-00).
- **M0.** The `StreamState` accounts for every §15.5 contaminant (INV-SP-15) and the damage slots.
- **M1.** `forl-assay`: `AssayRevision`, `CrudeGradeCard`, cutting and `PseudoBinding`. Layer-A named-synthetics, the
  Wiehe screen, the CVC with G-M1-REVEALED-SLATE and KILL-CVC (meta P-10, beside IW-07), and the DC-CRUDE seat.
- **M2-PILOT or M2-PUBLIC.** The CVC on a pilot site's own assays, or as a public §52 product.
- **M3.** Pseudo-component packs (after OPEN-OWN-02).
- **M4.** Mechanism cards scored (§21).

```
DRAFTER NOTES (D3, 03_partIII_a.md, §13–§15)

Contradictions between sources, and how this draft settles them
1. R1 §4.2 StreamState v0 keeps `mass_mg` as a C0 column; ADR-026/FE-01 drop it. Spine wins; v0→v1 diff table in §14.4.
2. R1 §4.3 lists SRC:ASY-01..04 together as Tier C; FE-23 makes ASY-04 ReferenceOnlyNoDerivedFit. Spine wins (§15.3).
3. R1 v0 `newest_receipt: Tick` vs ADR-024 `SimTimeNs`. Spine wins.
4. B1 §6.3 `JoinAttrs` (max/union) and capped OriginVec: deleted per DR-X4-5/FE-01 (§14.6–14.7).
5. Reformer L2 rung: B1 calls it "Smith on MTHS"; FE-28/DR-X4-14 say Smith P/N/A (projected from MTHS). R6 is internally
   inconsistent (§4.4 vs §13a) on whether the next rung (Ancheyta C6–C11) is L2 or L3. Draft: L2 = Smith P/N/A,
   Ancheyta-type on MTHS listed as the L3/next rung. ERRATUM to log against R6 and B1.
6. B1 "planner never the world state" vs disclosed L0 truth for 7 families (DR-X4-1): draft states that disclosed L0
   units share planner and truth vectors and earn no skill credit.
7. B1's 1 °C speed kill is struck (DR-X4-11); B1 App. A PT-flash rows void (DR-X4-10). Stated as such.
8. Spine §4 heading for §15 contains "the crude-valuation card (CVC)"; FE-06 bans bare D2. Heading kept verbatim as the spine
   requires; body uses CVC (alias "D2") and KILL-CVC (alias KILL-D2) throughout. Lead may want to amend the heading.
9. R1 §3.2 still mentions G-PHASE-LOCK/507, retired by FE-04. Not used here.
10. B1 calls BET-SP-2 ">= 300" while meta BET-2 (=BET-02) plans on >= 100 with 300 stretch; draft uses spine/meta.
11. R1 v0 `i_n: i128` "whole-stream account": DR-X4-4/-5 say "I_N inputs" and max over oils present. Draft replaces the
    field with a derived max (OriginVec × card, kernel override for cracked resid) and keeps `sbn_v` (§15.6).
    Departure flagged.

Departures / new designs not fixed by any source (all labelled DESIGN in text)
- TAN carrier as an additive acid account in µmol KOH-eq with the 2·acid <= O bound (OPEN-SP-10). Linear-by-mass TAN
  blending marked [U].
- Structural attributes re-expressed as bounded sub-accounts in their parent element's units (µmol S/N/C); CCR and
  C7 asphaltenes kept as test-defined µg masses.
- other/ash in µg; IdealVol60 in µL; derived mass in i128 fg (R3-cod_1-03; was pg, which truncated nmol traces);
  weights as integers in pg/µmol (= fg/nmol).
- Residual-origin policy (R3-cod_1-09: certified bound e_o + residual, exact keep or rehydration before a crossing,
  worst-case `residual_cards` and 204 only when the bound can change a verdict; no permanent ratchet) and
  τ_ret = min(0.01, min τ_c) (OPEN-SP-09). OriginVec Estimated on CDU/VDU products, dropped after conversion units.
- Unit holdup ledgers (catalyst metals, coke on catalyst, drum coke) as closure participants.
- Admission statistic (flip set F_r) and G-SP-ADMIT tests 1–5; per-decision admission records INT-SP-nnn.
- REVEALED-SLATE statistic details (lift, partial ρ, bootstrap) and the power arithmetic are mine; X1 fixes only
  "Spearman ... threshold pre-registered" and the capacity-only kill.
- ΔH_f-from-HHV correlation not chosen by any source: marked [U].
- Standard atomic weights other than LC-1's S and H left to OPEN-SP-11 (no values asserted).

New IDs minted (R1 grammar; areas SP, CRUDE, CVC)
- G-SP-ADMIT; G-CRUDE-01
- INV-SP-13 (derived-mass identity), INV-SP-14 (origin retention), INV-SP-15 (TAN and salt accounts present),
  INV-SP-16 (reaction cards atom-balanced at registration)
- INV-CRUDE-01..03; INV-CVC-01..02
- OPEN-SP-09 (τ_ret, residual policy), OPEN-SP-10 (TAN encoding), OPEN-SP-11 (atomic-weight table edition)
- OPEN-CVC-01 (REVEALED-SLATE power); OPEN-CRUDE-01 (M1 contaminant coverage)
- Admission records use the existing INT-<AREA>-nnn grammar (INT-SP-nnn); none minted individually.
- PROPOSALS only (numbers for D12/D13): a dedicated refusal for OriginVec heap-budget overflow (default 105 until
  assigned); a Wiehe-mixing ORC row (number for the ORC registry owner).

Cross-references assumed
- §16 desalter and CDU/VDU kernels (salt removal, FI split); §17 FCC heat-balance coke, coker Volk; §18 HT H₂, amine,
  SWS, SRU; §19 combustion species; §20 tanks, segregation, CoA events, G-SUPPORT owner; §21 forl-integrity cards
  and the −$0.085/bbl TOY integrity example (from 05_partIII_c.md); §24 SealedTruth/what-if; §26 Slate solves and
  IPM duals; §27 reconciliation of measured mass; §29 CrudeOffer/TermSupply; §30 OFAC;
  §42 what_binds/ConstraintPassport;
  §50 crosswalk/atlas; §52 public CVC products; §54–§55 packs and thermo bridge; §69 U07 disposition;
  §70 phases. RR1..RR6 = research reports R1..R6.
- Spearman power numbers are a large-sample approximation (DER), not a pre-registration.
```
