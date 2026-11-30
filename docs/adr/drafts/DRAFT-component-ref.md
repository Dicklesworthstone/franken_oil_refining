+++
schema = "forl.adr_draft.v1"
topic = "component_ref"
title = "`ComponentRef`: component identity in `forl-types`"
status = "Draft"
number = "unassigned"
attribution = "lead_default"
wording = "lead (summarising §14.3 and ADR-004; INT-cc2-3)"
ratifier = { role = "owner", ruling_id = "OPEN-OWN-18" }
unblocks = ["BD-029", "BD-054"]
unblocks_other = []
waits_on = ["OPEN-OWN-18", "ADR-017"]
sources = ["§14.3", "§0.8 ADR-004", "INT-cc2-3", "FE-35"]
decision = "`ComponentRef` is the four-variant enum of §14.3, defined in `forl-types` (ADR-004): `Defined { species, standard_state }`, `Pseudo { cut, characterization }`, `AttributedLump { lump, card }` and `OpaqueGrade { grade, specification }`. A pseudo-component or lump is never a `MoleculeId` (FE-35)."
why = "INT-cc2-1 puts ids such as `BasisId` and `ComponentRef` in `forl-types` while INT-cc3-3 keeps physics out of it (ADR-004); FE-35 types every column by `ComponentKind` so a lump or a pseudo-component cannot be read as a molecule."
rejected = "B3's single `forl-core` (ADR-004); a `MoleculeId` for pseudo-components or lumps (FE-35)."
+++

# DRAFT: `ComponentRef`: component identity in `forl-types`

**Status: Draft. Number unassigned (the lead assigns ADR numbers; §0.3). This draft freezes nothing: no durable
schema freezes before ADR-017's conditions hold (§62.1).**

- Ratifier: the **owner** role, through `OPEN-OWN-18`.
- Unblocks: BD-029, BD-054.
- Waits on: OPEN-OWN-18, ADR-017.
- Attribution: `lead_default`. This is a lead draft, not an owner statement.
- Wording: lead (summarising §14.3 and ADR-004; INT-cc2-3).

## Decision

`ComponentRef` is the four-variant enum of §14.3, defined in `forl-types` (ADR-004): `Defined { species, standard_state }`, `Pseudo { cut, characterization }`, `AttributedLump { lump, card }` and `OpaqueGrade { grade, specification }`. A pseudo-component or lump is never a `MoleculeId` (FE-35).

## Why

INT-cc2-1 puts ids such as `BasisId` and `ComponentRef` in `forl-types` while INT-cc3-3 keeps physics out of it (ADR-004); FE-35 types every column by `ComponentKind` so a lump or a pseudo-component cannot be read as a molecule.

## Rejected alternative

B3's single `forl-core` (ADR-004); a `MoleculeId` for pseudo-components or lumps (FE-35).

## Ratifier route and what it unblocks

Within INT-cc2-1..6, which OPEN-OWN-18 rules together with ADR-003, ADR-004, ADR-005 and OPEN-C0BASIS-01.

## Registry lock (ADR-017, §62.1 single home)

> No durable schema freezes before ADR-003, ADR-004, ADR-005, INT-cc2-1..6, OPEN-C0BASIS-01 (together OPEN-OWN-18) and OPEN-R1-04 (the refusal registry) are ruled. Single home; §69.4 cites it

## Source text (verbatim from the plan)

> ```rust
> pub enum BasisId { Tbp5cV1, Tbp1cV1, Mths(MthsSetId), ThermoLumps(LumpSetId) }
> pub struct CutId { basis: BasisId, lo: u16, hi: u16 }
> pub enum ComponentRef {                                       // INT-cc2-3; B3 §3.1
>     Defined   { species: SpeciesToken, standard_state: StdStateId },  // elements derived from the formula
>     Pseudo    { cut: CutId, characterization: CharMethodId },          // never a MoleculeId
>     AttributedLump { lump: LumpClassId, card: LumpCardId },           // FE-35: carries its own atoms; never a molecule (§14.13)
>     OpaqueGrade { grade: GradeToken, specification: SpecId },          // e.g. a base oil handed to chemistry
> }
> ```
>
> - **ADR-004 · Identity split from physics.** *Decision:* `forl-types` (S0: ids, codecs, time, `WorldIndex` keys,
>   evidence refs, `RefusalCode`), `forl-qty` (S0: quantities and bases; the sole importer of `fs-qty`) and
>   `forl-basis` (K: basis definitions, maps, attribute algebra). *Why:* it meets INT-cc2-1 (ids such as `BasisId` and
>   `ComponentRef` live in `forl-types`) and INT-cc3-3 (no physics there) together (DR-15), and one `fs-qty` importer
>   keeps `forl-types` feature-free (FE-30; LC-2). *Rejected:* B3's single `forl-core` (R1 §2).
>   *Status:* qualified by FE-30: Cargo still compiles `fs-qty` through `fs-evidence`, `fs-matdb`, `fs-thermochem` and
>   `fs-vvreg`, so the rule isolates types, not the compiler requirement. *Applies:* §57, §59, §60.3.

## What this draft does not do

- It does not rule: the ruling is the ratifier's act, recorded as an ADR with a number the lead assigns.
- It does not freeze a schema: BD-282 freezes after OPEN-OWN-18; BD-031, BD-054 and the other unblocked beads
  start from it as a proposal.
- It emits no refusal. The refusals it anticipates are raised later by their owner crates.
