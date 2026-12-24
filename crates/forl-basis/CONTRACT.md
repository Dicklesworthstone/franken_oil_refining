# `forl-basis` contract

Layer K (tier K0, pure kernel), codename Assay / Piperack (§60.3, BD-376.1). Subject to OPEN-OWN-09 local-first policy until ruled.

## Charter

Versioned refinery component layouts (`ComponentLayout`, `ComponentKind`, `ComponentIx`, `FormulaColumn`), TBP grids/curves/bindings, structural projections, realizability checks, and the `ExactApportioner` trait boundary that keeps material-balance apportionment one-way from lower-layer consumers.

## API

- `ComponentLayout`, `ComponentKind`, `FormulaColumn`, `ComponentIx`, `LayoutError`
- `TbpGrid`, `TbpBasisPair`, `TbpCurveError`, `TbpKnot`, `TbpShape`, `TbpLump`, `TbpSpecies`, `TbpSpeciesBinding`
- `StructuralInventory`, `StructuralProjection`, `realizability`
- `isomer`: `FsSpeciesIdText`, `IsomerClass`, `PrefixScope`, `SpeciesOrigin`, `SpeciesCrosswalkRow`, `FsIdInventory`, `ForlCatalogue`, `CatalogueEntry`, `qualify`, `qualify_mint_token`, `guard_bind`, `IsomerError` (BD-053 / FE-07)
- `ExactApportioner`, `RecipientWeight`, `ColumnSplit`
- `SplitColumns`: the names of the columns that a split shares out. A layout makes them once and every material on it shares them (RC-18.3)

## Invariants

- `#![forbid(unsafe_code)]` (L-11).
- K0 Cx-free kernel: no clock, no RNG, no IO, no `asupersync` (INV-RT-03).
- Depends only on `forl-types` (S0).

## Determinism

C0 exact integer / canonical ordering for layouts and apportionments; TBP projections are pure functions of declared knots.

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "basis_core", paths = ["src/isomer.rs", "src/layout.rs", "src/realizability.rs", "src/structural.rs", "src/tbp.rs", "src/tbp_curve.rs", "src/tbp_named.rs"] },
]
```
