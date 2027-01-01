# `forl-basis` contract

Layer K (tier K0, pure kernel), codename Assay / Piperack (§60.3, BD-376.1). Subject to OPEN-OWN-09 local-first policy until ruled.

## Charter

Versioned refinery component layouts (`ComponentLayout`, `ComponentKind`, `ComponentIx`, `FormulaColumn`), TBP grids/curves/bindings, maps between those grids, the accounts of a cut with their bounds, structural projections, realizability checks, and the `ExactApportioner` trait boundary that keeps material-balance apportionment one-way from lower-layer consumers.

## API

- `ComponentLayout`, `ComponentKind`, `FormulaColumn`, `ComponentIx`, `LayoutError`. `census` counts the slots of each kind and gives the dense width of a material, `bind_species` gives the molecule of a slot, and `bind_row` that of a crosswalk row (BD-376.1)
- `TbpGrid`, `TbpBasisPair`, `TbpCurveError`, `TbpKnot`, `TbpShape`, `TbpLump`, `TbpSpecies`, `TbpSpeciesBinding`
- `cut`: `CutAmounts` holds the 18 accounts of a cut (`CutAccount`) in whole units. `mixed` adds, `check` finds accounts that contradict each other, and `split` shares a cut out so that every bound of the cut holds in each child (BD-052)
- `map`: `BasisMap` is one registered map (`identity`, `restriction`, `prolongation`) or several one after the other (`after`). `apply` takes a `CutTable` to the target grid (BD-052)
- `StructuralInventory`, `StructuralProjection`, `realizability`
- `isomer`: `FsSpeciesIdText`, `IsomerClass`, `PrefixScope`, `SpeciesOrigin`, `SpeciesCrosswalkRow`, `FsIdInventory`, `ForlCatalogue`, `CatalogueEntry`, `qualify`, `qualify_mint_token`, `guard_bind`, `IsomerError` (BD-053 / FE-07)
- `ExactApportioner`, `RecipientWeight`, `ColumnSplit`
- `SplitColumns`: the names of the columns that a split shares out. A layout makes them once and every material on it shares them (RC-18.3)

## Invariants

- `#![forbid(unsafe_code)]` (L-11).
- K0 Cx-free kernel: no clock, no RNG, no IO, no `asupersync` (INV-RT-03).
- Depends only on `forl-types` (S0).

- A map keeps every unit of every account, and a restriction gives back what a prolongation was given (INV-SP-03). Children get the parts of an amount first, and the amount is their sum with what no part claims (§14.11). What a test weighs is shared out last, and no child gets more of it than it weighs. Nothing is ever changed to fit a bound.
- The digest of a `BasisMap` covers the flat sequence of its registered maps, the first applied first, and never the digest of a pair. So brackets do not change it.
- What a cut is mixed from does not depend on the order. An amount that leaves `i64` is no result.

## Refusals

- 104 `nonconservative_basis_map` (exit 3): a kernel gives away another amount than it had, no children in whole units keep every bound, the table is in another basis, or a sum leaves its range. `map::not_conservative` makes it for a crate that applies the same maps to a wider record; `forl-stream` does.
- 917 `pseudo_bound_as_species` (exit 5): a lump (`lump_bound_as_molecule`), a cut or unresolved material is asked for its molecule, or a crosswalk row is of another kind than its slot (`isomer_class_kind_mismatch`). Coke handed on as elemental carbon is such a lump.
- 105 `attribute_inconsistency` (exit 3): an account is negative, the parts of an amount are more than it, a test weighs more than the cut, or acids that are declared carboxylic have less than two atoms of oxygen each. On a real assay too little oxygen is reported (`OxygenShort`) and not refused.
- The kernel's own refusal (102 `apportionment_domain_exceeded`) comes back as it is, with its raise site (P2R ruling R2-16).

## Not yet

- A stream of `forl-stream` splits a cut like a `CutTable` does where the structure of the cut is known, and each element by itself where it is not.
- No record of a map or a table is durable (OPEN-OWN-18): their digests have `provisional` tags.

## Determinism

C0 exact integer / canonical ordering for layouts and apportionments; TBP projections are pure functions of declared knots.

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "basis_core", paths = ["src/cut.rs", "src/isomer.rs", "src/layout.rs", "src/map.rs", "src/realizability.rs", "src/structural.rs", "src/tbp.rs", "src/tbp_curve.rs", "src/tbp_named.rs"] },
]
```
