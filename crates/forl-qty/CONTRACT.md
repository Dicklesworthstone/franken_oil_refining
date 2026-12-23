# `forl-qty` contract

Layer S0 (substrate and formats), codename Piperack. First slice scheduled at M0 (§57, §60.3, §60.4; BD-043.1..3, BD-044).

## Charter

Typed physical quantities (`Quantity<D, B>`, `MeasureUnitId`, `Additivity`), legal volume stages (`TOV`/`GOV`/`GSV`/`NSV`), `VolumeBasis`/`Ideality`, `MassMedium` buoyancy conversion, `CapacityBasis`, `HeatingValueBasis`, C0 exact inventory/element/money/rounding types (`Amount<U>`, `ElementVec`, `StepDelta`, `Money`, `UnitPrice`, `FxRate`, `RoundingEvent`, `RinGal`), distinct `FailureFrequency`/`Probability` (`1 - exp(-H)`), `VcfRuleCard`/`ShrinkageCard`, and deterministic elementary math (`fs-math::det`). Sole importer of `fs-qty` under L-4 confinement (`INV-OWN-01`).

## API

- `det`: deterministic elementary math re-exported from `fs-math`.
- `unit`: `QtyLaw` (`INV-QTY-01..08`), `QtyError`, `MeasureUnitId`, `Dim` markers, `BasisTag`, `Quantity<D, B>`, `Additivity`, `combine_by_additivity`, `sg_from_api`, `api_from_sg`, `blend_api_by_ideal_volume` (W-QTY-1).
- `volume`: `ObservedTemp`, `StdTemp`, `WaterBasis`, `TempBasis`, `VolumeStage`, `Ideality`, `VolumeBasis`, `MeterClass`, `MeasurementMethod`, `ReportingConvention`, `MassMedium`, `mass_in_air_to_vacuum` (W-QTY-3), `CapacityBasis`, `HeatingValueBasis`, `VcfCardGrade`, `VcfRuleCard` (W-QTY-2), `ShrinkageCard`.
- `exact`: `ExactUnit`, `MicroMol`, `NanoMol`, `MilliKgVac`, `RinGal`, `MicroBblUnit`, `Amount<U>`, `BasisVolumeAmount`, `ElementVec`, `StepDelta` (W-QTY-4), `CurrencyId`, `Rational`, `Money`, `UnitPrice`, `FxRate`, `RoundingMode`, `RoundingPoint`, `RoundingRule`, `RoundingEvent`, `round_money` (W-QTY-5), `FailureFrequency` (`HazardRate`), `IntegratedHazard`, `Probability` (FX-EDR-10).

## Invariants

- `#![forbid(unsafe_code)]` at crate root (L-11).
- S0 no-IO rule (L-2): pure types and deterministic arithmetic only; no filesystem, network, clock, or RNG access.
- Sole importer of `fs-qty` (`xtask lint deps` L-4), linked at the FrankenSim revision whose closure passed on both architectures (`evidence/BD-028`). `fs_boundary` re-exports the five types `forl-thermo-bridge` hands to `fs-thermochem` (`Amount`, `Length`, `MolarMass`, `Pressure`, `Temperature`), and nothing else.
- FORL dependencies: `forl-types` only (§60.3).

## Budget

M6 target: 6–10 kLOC (§60.3).

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "unit_core", paths = ["src/unit.rs"], forbid_imports = ["volume", "exact"] },
  { name = "volume", paths = ["src/volume.rs"] },
  { name = "exact", paths = ["src/exact.rs"] },
  { name = "fs_boundary", paths = ["src/fs_boundary.rs"] },
]
```
