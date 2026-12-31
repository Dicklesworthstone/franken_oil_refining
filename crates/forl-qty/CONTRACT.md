# `forl-qty` contract

Layer S0 (substrate and formats), codename Piperack. First slice scheduled at M0 (§57, §60.3, §60.4; BD-043.1..3, BD-044).

## Charter

Typed physical quantities (`Quantity<D, B>`, `MeasureUnitId`, `Additivity`), legal volume stages (`TOV`/`GOV`/`GSV`/`NSV`), `VolumeBasis`/`Ideality`, `MassMedium` buoyancy conversion, `CapacityBasis`, `HeatingValueBasis`, C0 exact inventory/element/money/rounding types (`Amount<U>`, `ElementVec`, `StepDelta`, `Money`, `UnitPrice`, `FxRate`, `RoundingEvent`, `RinGal`), distinct `FailureFrequency`/`Probability` (`1 - exp(-H)`), `VcfRuleCard`/`ShrinkageCard`, and deterministic elementary math (`fs-math::det`). Sole importer of `fs-qty` under L-4 confinement (`INV-OWN-01`).

## API

- `det`: deterministic elementary math re-exported from `fs-math`.
- `units`: the one table of dimensions (`Dim`, `DIMENSIONS`) and units (`UNITS`, `UnitRow`), with `registry_toml` and `contract_table`, which render it.
- `unit`: `QtyLaw` (`INV-QTY-01..08`, `refusals`), `QtyError`, `MeasureUnitId`, `BasisTag`, `Quantity<D, B>`, `Additivity`, `BlendRuleCardId`, `ShrinkageCardId`, `BlendRule`, `combine`, `combine_by_additivity`, `sg_from_api`, `api_from_sg`, `blend_api_by_ideal_volume` (W-QTY-1).
- `fs_boundary`: `Si` (FrankenSim's `Qty`), `to_fs` and `from_fs` for temperature, pressure, density and molar mass.
- `volume`: `ObservedTemp`, `StdTemp`, `WaterBasis`, `TempBasis`, `VolumeStage`, `Ideality`, `VolumeBasis`, `MeterClass`, `MeasurementMethod`, `ReportingConvention`, `MassMedium`, `mass_in_air_to_vacuum` (W-QTY-3), `CapacityBasis`, `HeatingValueBasis`, `VcfCardGrade`, `VcfRuleCard` (W-QTY-2), `ShrinkageCard`.
- `exact`: `ExactUnit`, `MicroMol`, `NanoMol`, `MilliKgVac`, `RinGal`, `MicroBblUnit`, `Amount<U>`, `BasisVolumeAmount`, `ElementVec`, `StepDelta` (W-QTY-4), `CurrencyId`, `Rational`, `Money`, `UnitPrice`, `FxRate`, `RoundingMode`, `RoundingPoint`, `RoundingRule`, `RoundingEvent`, `round_money` (W-QTY-5), `FailureFrequency` (`HazardRate`), `IntegratedHazard`, `Probability` (FX-EDR-10).

## Invariants

- `#![forbid(unsafe_code)]` at crate root (L-11).
- S0 no-IO rule (L-2): pure types and deterministic arithmetic only; no filesystem, network, clock, or RNG access.
- Sole importer of `fs-qty` (`xtask lint deps` L-4), linked at the FrankenSim revision whose closure passed on both architectures (`evidence/BD-028`). `fs_boundary` re-exports `Density` and the five types `forl-thermo-bridge` hands to `fs-thermochem` (`Amount`, `Length`, `MolarMass`, `Pressure`, `Temperature`). The same lint finds a path that names `fs_qty` in any other crate, through a re-export too.
- A quantity whose basis FrankenSim's type has no place for does not cross: `to_fs` gives `BasisMismatch`. A basis is never dropped (`INV-QTY-01`), so `Quantity::new` refuses one that encodes to no bytes: it would read back as `NoBasis`.
- A unit measures one dimension, and `Quantity::new` and `decode_no_basis` (902) refuse it for another. A unit that `Amount<U>` counts is refused in a float (`INV-QTY-05`).
- No basis type implements `Default`: whoever makes a quantity says its basis.
- FORL dependencies: `forl-types` only (§60.3). The tests also read `registries/units.toml` through `forl-registry`.

## Units

`src/units.rs` defines them. `cargo run -q --locked -p xtask --example units` writes `registries/units.toml` and this table from it, and with `--check` it exits 8 when either was edited by hand (EDR C14). A value in a unit is `value * scale + offset` in the base unit, and both are exact ratios there.

<!-- units: begin -->
| Unit | Dimension | Held as | Example |
|---|---|---|---|
| `kg` | mass | `Quantity<MassDim, _>` | 1 kg = 1 kg |
| `t` | mass | `Quantity<MassDim, _>` | 1 t = 1000 kg |
| `lb` | mass | `Quantity<MassDim, _>` | 1 lb = 0.45359237 kg |
| `mkg_vac` | mass | `Amount<MilliKgVac>` | 1 mkg_vac = 0.001 kg |
| `m3` | volume | `Quantity<VolumeDim, _>` | 1 m3 = 1 m3 |
| `bbl` | volume | `Quantity<VolumeDim, _>` | 1 bbl = 0.158987294928 m3 |
| `gal` | volume | `Quantity<VolumeDim, _>` | 1 gal = 0.003785411784 m3 |
| `ubbl` | volume | `Amount<MicroBblUnit>` | 1 ubbl = 0.000000158987294928 m3 |
| `mol` | amount_of_substance | `Quantity<MolesDim, _>` | 1 mol = 1 mol |
| `kmol` | amount_of_substance | `Quantity<MolesDim, _>` | 1 kmol = 1000 mol |
| `umol` | amount_of_substance | `Amount<MicroMol>` | 1 umol = 0.000001 mol |
| `nmol` | amount_of_substance | `Amount<NanoMol>` | 1 nmol = 0.000000001 mol |
| `K` | temperature | `Quantity<TemperatureDim, _>` | 1 K = 1 K |
| `degC` | temperature | `Quantity<TemperatureDim, _>` | 15 degC = 288.15 K |
| `degF` | temperature | `Quantity<TemperatureDim, _>` | 59 degF = 288.15 K |
| `Pa` | pressure | `Quantity<PressureDim, _>` | 1 Pa = 1 Pa |
| `kPa` | pressure | `Quantity<PressureDim, _>` | 1 kPa = 1000 Pa |
| `bar` | pressure | `Quantity<PressureDim, _>` | 1 bar = 100000 Pa |
| `psia` | pressure | `Quantity<PressureDim, _>` | 1 psia = 8896443230521/1290320000 Pa |
| `kg/m3` | density | `Quantity<DensityDim, _>` | 1 kg/m3 = 1 kg/m3 |
| `g/cm3` | density | `Quantity<DensityDim, _>` | 1 g/cm3 = 1000 kg/m3 |
| `kg/mol` | molar_mass | `Quantity<MolarMassDim, _>` | 1 kg/mol = 1 kg/mol |
| `g/mol` | molar_mass | `Quantity<MolarMassDim, _>` | 1 g/mol = 0.001 kg/mol |
| `J` | energy | `Quantity<EnergyDim, _>` | 1 J = 1 J |
| `MJ` | energy | `Quantity<EnergyDim, _>` | 1 MJ = 1000000 J |
| `GJ` | energy | `Quantity<EnergyDim, _>` | 1 GJ = 1000000000 J |
| `MMBtu` | energy | `Quantity<EnergyDim, _>` | 1 MMBtu = 1055055852.62 J |
| `J/kg` | heating_value | `Quantity<HeatingValueDim, _>` | 1 J/kg = 1 J/kg |
| `MJ/kg` | heating_value | `Quantity<HeatingValueDim, _>` | 1 MJ/kg = 1000000 J/kg |
| `Btu/lb` | heating_value | `Quantity<HeatingValueDim, _>` | 1 Btu/lb = 2326 J/kg |
| `sg60` | specific_gravity | `Quantity<SpecificGravityDim, _>` | 1 sg60 = 1 sg60 |
| `api60` | api_gravity | `Quantity<ApiGravityDim, _>` | 1 api60 = 1 api60 |
| `frac` | dimensionless | `Quantity<DimensionlessDim, _>` | 1 frac = 1 frac |
| `pct` | dimensionless | `Quantity<DimensionlessDim, _>` | 1 pct = 0.01 frac |
| `rin_gal` | rin | `Amount<RinGal>` | 1 rin_gal = 1 rin_gal |
<!-- units: end -->

## Blending

`combine` goes by the property's `Additivity` (`INV-QTY-03`), and refuses a tag that the dimension does not admit (113): only masses, amounts of substance and energies sum, each by its own axis, and neither they nor volumes nor °API have a weighted mean. `checked_add` refuses two temperatures, pressures, densities or gravities likewise. For `NonAdditive` the caller hands over the resolved rule as a `BlendRule`, and its card must be the one that the tag names. This crate looks up no card. Without the rule, or with another card's, the blend is refused (113). `Refuse` is refused whatever is handed over, and `StdVolume` belongs to `ShrinkageCard::blend`.

## Refusals

| Law | Codes (§57.5) | Raised by this crate |
|---|---|---|
| `INV-QTY-01` | 104, 105 | no |
| `INV-QTY-02` | 101 | no |
| `INV-QTY-03` | 113, 112 | 113 |
| `INV-QTY-04` | 209, 508 | 209 |
| `INV-QTY-05` | none: lint L-6 fails the build | no |
| `INV-QTY-06` | 102 | no |
| `INV-QTY-07` | 832 | no |
| `INV-QTY-08` | 105 | no |

`registries/refusals.toml` names `forl-qty` for 113 and 209 only. For the other laws it gives a typed `QtyError`, and the crate that meets it raises the code. A malformed key (511) and undecodable bytes (902) are relayed from `forl-types`.

## Budget

M6 target: 6–10 kLOC (§60.3).

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "unit_core", paths = ["src/unit.rs", "src/units.rs"], forbid_imports = ["volume", "exact"] },
  { name = "volume", paths = ["src/volume.rs"] },
  { name = "exact", paths = ["src/exact.rs"] },
  { name = "fs_boundary", paths = ["src/fs_boundary.rs"] },
]
```
