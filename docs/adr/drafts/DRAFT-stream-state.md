+++
schema = "forl.adr_draft.v1"
topic = "stream_state"
title = "`StreamState` conserved columns (ADR-026)"
status = "Draft"
number = "unassigned"
attribution = "lead_default"
wording = "verbatim (§0.8 ADR-026)"
ratifier = { role = "owner", ruling_id = "OPEN-OWN-18" }
unblocks = ["BD-054", "BD-282"]
unblocks_other = ["BD-054 stays non-durable until ratified"]
waits_on = ["OPEN-OWN-18", "BD-058", "ADR-017"]
sources = ["§0.8 ADR-026", "§14.4", "FE-01", "FE-31", "FE-35"]
decision = "element amounts (µmol; nmol for traces) are the conserved columns; defined-species amounts (µmol) are balanced state columns that change only through admitted reaction extents (Δn = Nξ with A·N = 0), so a reacting species is never \"conserved\" (CH₄ + 2 O₂ → CO₂ + 2 H₂O conserves atoms while every species has a nonzero source term; FX-EDR-20); mass is derived in `i128` with pinned weights; there is no `mass_mg` column; freeze waits for the Rust 10⁵-step HT/SRU/FCC property test."
why = "after 10⁵ HDS steps a split mass encoding leaves +128,232.46 µg (mg bins) or −15.5 µg (µg bins) while element amounts close to 0 (LC-1; DR-01; App. F.2)."
rejected = "B1's mg `AddAttr` mass column (OPEN-R1-03), and the earlier wording \"defined species are conserved\" (EDR PH-03)."
+++

# DRAFT: `StreamState` conserved columns (ADR-026)

**Status: Draft. Number unassigned (the lead assigns ADR numbers; §0.3). This draft freezes nothing: no durable
schema freezes before ADR-017's conditions hold (§62.1).**

- Ratifier: the **owner** role, through `OPEN-OWN-18`.
- Unblocks: BD-054, BD-282; also BD-054 stays non-durable until ratified.
- Waits on: OPEN-OWN-18, BD-058, ADR-017.
- Attribution: `lead_default`. This is a lead draft, not an owner statement.
- Wording: verbatim (§0.8 ADR-026).

## Decision

element amounts (µmol; nmol for traces) are the conserved columns; defined-species amounts (µmol) are balanced state columns that change only through admitted reaction extents (Δn = Nξ with A·N = 0), so a reacting species is never "conserved" (CH₄ + 2 O₂ → CO₂ + 2 H₂O conserves atoms while every species has a nonzero source term; FX-EDR-20); mass is derived in `i128` with pinned weights; there is no `mass_mg` column; freeze waits for the Rust 10⁵-step HT/SRU/FCC property test.

## Why

after 10⁵ HDS steps a split mass encoding leaves +128,232.46 µg (mg bins) or −15.5 µg (µg bins) while element amounts close to 0 (LC-1; DR-01; App. F.2).

## Rejected alternative

B1's mg `AddAttr` mass column (OPEN-R1-03), and the earlier wording "defined species are conserved" (EDR PH-03).

## Ratifier route and what it unblocks

The owner ratifies through OPEN-OWN-18 after BD-058's 10⁵-step HT/SRU/FCC property test; BD-059 carries the request. Conserved element columns, balanced species columns, `i128` cumulative ledgers, no `mass_mg` (FE-01, FE-31, FE-35).

## Registry lock (ADR-017, §62.1 single home)

> No durable schema freezes before ADR-003, ADR-004, ADR-005, INT-cc2-1..6, OPEN-C0BASIS-01 (together OPEN-OWN-18) and OPEN-R1-04 (the refusal registry) are ruled. Single home; §69.4 cites it

## Source text (verbatim from the plan)

> - **ADR-026 · `StreamState` conserved columns.** *Decision:* element amounts (µmol; nmol for traces) are the conserved
>   columns; defined-species amounts (µmol) are balanced state columns that change only through admitted reaction
>   extents (Δn = Nξ with A·N = 0), so a reacting species is never "conserved" (CH₄ + 2 O₂ → CO₂ + 2 H₂O conserves
>   atoms while every species has a nonzero source term; FX-EDR-20); mass is derived in `i128` with pinned weights;
>   there is no `mass_mg` column; freeze waits for the Rust 10⁵-step HT/SRU/FCC property test. *Why:* after 10⁵ HDS steps a split mass encoding leaves
>   +128,232.46 µg (mg bins) or −15.5 µg (µg bins) while element amounts close to 0 (LC-1; DR-01; App. F.2).
>   *Rejected:* B1's mg `AddAttr` mass column (OPEN-R1-03), and the earlier wording "defined species are conserved"
>   (EDR PH-03). *Status:* binding; FE-01 (a measured mass is a view or an explicit residual), FE-31 (`i128` cumulative
>   ledgers; DR-01 pending OPEN-OWN-18), FE-35 (one `ComponentLayout` typing `ComponentKind { DefinedSpecies,
>   AttributedLump, Pseudocomponent, Unresolved }`; molecular realizability is a separate `RealizabilityCheck`;
>   apportionment is exact over a declared integer domain, FX-EDR-02). *Applies:* §13.3, §14.4, §27.2.
>
> ```rust
> /// forl-stream (K, M0). Non-durable until OPEN-OWN-18 is ratified and the §14.5 property test passes (ADR-017).
> pub struct StreamState {
>     pub basis: BasisRev,                     // BasisId + revision digest; components interned per basis
>     pub elem: Box<[[i64; 8]]>,               // per pseudo-component: C H S N O Ni V (µmol) + other/ash (µg)   [C0]
>     pub lumps: Box<[[i64; 8]]>,              // per attributed lump (§14.13): its own C H S N O Ni V + other/ash   [C0]
>     pub species: Box<[i64]>,                 // per defined species, µmol; elements derived from the formula; changes only by Nξ [C0 balance]
>     pub traces: TraceBlock,                  // sparse nmol: Cl(org) HCl Hg As Si Na Fe … per component or whole-stream [C0]
>     pub salts: SaltBlock,                    // whole-stream nmol: NaCl MgCl₂ CaCl₂ NaOH NH₄Cl Mg(OH)₂ Ca(OH)₂ (DR-X4-5; FE-27) [C0]
>     pub trace_carry: TraceCarry,             // sparse signed nmol remainder per bulk species, |carry| < 1,000 (§14.8; OPEN-SP-12) [C0]
>     pub sub: Box<[SubRow]>,                  // structural sub-accounts per pseudo-component (table below)
>     pub acid: Box<[i64]>,                    // titratable acid per pseudo-component, µmol KOH-eq (TAN carrier; FE-27)
>     pub ideal_vol60: Box<[i64]>,             // per component, µL ideal at 60 °F; extensive, NOT conserved (DR-X4-4)
>     pub compat: Option<CompatAccount>,       // crude- and resid-bearing streams only (§15.6)
>     pub origin: Option<OriginVec>,           // crude and slop streams; see §14.7
>     pub newest_receipt: SimTimeNs,           // bookkeeping max, not physics
>     pub enthalpy_j: i64,                     // C1; TotalEnthalpy on the layout's §55.3 EnthalpyReference (EDR PH-04)
>     pub t_mk: i64, pub p_pa: i64,            // intensive, C1
>     pub phase: PhaseSplitHint,               // cached; never authoritative
> }
> pub struct SubRow {                          // each is a sub-account of a conserved column, with a bound
>     s_refractory_umol: i64,                  // ≤ S                (L2 two-lump HDS)
>     n_basic_umol: i64,                       // ≤ N                (FCC and HCU poisons)
>     arom_c_umol: i64, olef_c_umol: i64, naph_c_umol: i64,   // sum ≤ C   (n-d-M, D3343)
>     nparaffin_c_umol: i64,                   // ≤ C − arom − olef − naph   (wax, pour, cloud)
>     ccr_ug: i64, asph_c7_ug: i64,            // test-defined masses; each ≤ derived mass
> }
> ```

## What this draft does not do

- It does not rule: the ruling is the ratifier's act, recorded as an ADR with a number the lead assigns.
- It does not freeze a schema: BD-282 freezes after OPEN-OWN-18; BD-031, BD-054 and the other unblocked beads
  start from it as a proposal.
- It emits no refusal. The refusals it anticipates are raised later by their owner crates.
