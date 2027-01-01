# `forl-qty` contract

Layer S0 (substrate and formats), codename Piperack. First slice scheduled at M0 (§57, §60.3, §60.4; BD-043.1..3, BD-044).

## Charter

Typed physical quantities (`Quantity<D, B>`, `MeasureUnitId`, `Additivity`), legal volume stages (`TOV`/`GOV`/`GSV`/`NSV`), `VolumeBasis`/`Ideality`, `MassMedium` buoyancy conversion, `CapacityBasis`, `HeatingValueBasis`, C0 exact inventory/element/money/rounding types (`Amount<U>`, `ElementVec`, `StepDelta`, `Money`, `UnitPrice`, `FxRate`, `RoundingEvent`, `RinGal`), distinct `FailureFrequency`/`Probability` (`1 - exp(-H)`), `VcfRuleCard`/`ShrinkageCard`, and deterministic elementary math (`fs-math::det`). Sole importer of `fs-qty` under L-4 confinement (`INV-OWN-01`).

## API

- `det`: deterministic elementary math re-exported from `fs-math`.
- `units`: the one table of dimensions (`Dim`, `DIMENSIONS`) and units (`UNITS`, `UnitRow`), with `registry_toml` and `contract_table`, which render it.
- `unit`: `QtyLaw` (`INV-QTY-01..08`, `refusals`), `QtyError`, `MeasureUnitId`, `BasisTag`, `Quantity<D, B>`, `Additivity`, `BlendRuleCardId`, `ShrinkageCardId`, `VcfRuleId`, `UserTableHookId`, `StreamClass`, `BiasGroupId`, `ClaimRef`, `UncertaintyRef`, `PermitRef`, `FormId`, `BlendRule`, `combine`, `combine_by_additivity`, `sg_from_api`, `api_from_sg`, `blend_api_by_ideal_volume` (W-QTY-1).
- `fs_boundary`: `Si` (FrankenSim's `Qty`), `to_fs` and `from_fs` for temperature, pressure, density and molar mass.
- `volume`: `ObservedTemp`, `StdTemp`, `WaterBasis`, `TempBasis`, `VolumeStage`, `Ideality`, `VolumeBasis`, `ReportingConvention`, `MassMedium`, `mass_in_air_to_vacuum`, `Quantity::in_vacuum` and the way back `Quantity::in_air` (W-QTY-3), `HeatingValueBasis`.
- `cards`: from an observed volume to a net standard one: `to_gov`, `VcfRuleCard` with its `VcfMethod` and `VcfForm`, `to_gsv`, `to_nsv`, `StandardVolume`, `CustodyTicket` (W-QTY-2). The operator's table: `Licensed`, `TableReceipt`, `TableScope`, `CustodyStatus`, `NonCustodyReason`. What every card says and reads: `READ_TO`, `ValidRange`, `ValidityBox`, `StandardRef`. What a blend loses: `ShrinkageCard`, `ShrinkMethod`, `BlendPart`, `Blended`. `IdealVol60Account` (FE-01).
- `reading`: `MeterClass`, `MeasurementMethod`, `MeterError`, `VolumeReading`, `reconcile`, `metered_total`.
- `capacity`: `CapacityDenominator`, `CapacityStatus`, `CapacityBasis`, `Capacity`, `DatedCapacityTuple`.
- `exact`: `ExactUnit`, `WholeUnit`, `ConservedUnit`, `imbalance`, `MicroMol`, `NanoMol`, `MilliKgVac`, `RinGal`, `MicroBblUnit`, `MicroBblPerDay`, `Amount<U>`, `BasisVolumeAmount`, `ELEMENT_COLUMNS`, `ElementVec`, `StepDelta` (W-QTY-4), `Rational`.
- `money`: `CurrencyId`, `Currency` (`Usd`, `Cad`) and `MinorUnit<C>`, `Money`, `ExactMoney`, `UnitPrice`, `FxRate`, `RoundingMode`, `RoundingPoint`, `RoundingRule`, `RoundingEvent`, `round_money` (W-QTY-5), `round_volume`.
- `hazard`: `FailureFrequency` (`HazardRate`), `IntegratedHazard`, `Probability` (FX-EDR-10).

## Invariants

- `#![forbid(unsafe_code)]` at crate root (L-11).
- S0 no-IO rule (L-2): pure types and deterministic arithmetic only; no filesystem, network, clock, or RNG access.
- Sole importer of `fs-qty` (`xtask lint deps` L-4), linked at the FrankenSim revision whose closure passed on both architectures (`evidence/BD-028`). `fs_boundary` re-exports `Density` and the five types `forl-thermo-bridge` hands to `fs-thermochem` (`Amount`, `Length`, `MolarMass`, `Pressure`, `Temperature`). The same lint finds a path that names `fs_qty` in any other crate, through a re-export too.
- A quantity whose basis FrankenSim's type has no place for does not cross: `to_fs` refuses it (105). A basis is never dropped (`INV-QTY-01`), so `Quantity::new` refuses one that encodes to no bytes: it would read back as `NoBasis`.
- A unit measures one dimension, and `Quantity::new` and `decode` (902) refuse it for another. A unit that `Amount<U>` counts is refused in a float (`INV-QTY-05`).
- No basis type implements `Default`: whoever makes a quantity says its basis.
- Only four volume stages exist, each with one kind of temperature. Bytes that say otherwise, such as a net volume at the tank's temperature, are refused by `VolumeBasis::decode_basis` (105, EDR C07). Other bytes that are no basis give 902.
- A meter is a method and never a part of the basis. `reconcile` settles two readings of one volume by the weights with the least variance, neither of them negative, and `metered_total` adds readings of several. Neither converts anything. The biases of one `BiasGroupId` are fully correlated, and all others are independent; that is the declared composition of `INV-QTY-01`. The result shows how far the readings lie apart.
- A capacity has one encoding. Its unit is always `ubbl/d`, and `CapacityDenominator` alone says which day is meant. `DatedCapacityTuple` has a column for each day, and an empty one is refused (105) and never filled from the other.
- Two masses add up only if they were weighed in the same medium (`INV-QTY-08`).
- `UnitPrice::cost` and `FxRate::convert` give an `ExactMoney`, a fraction of minor units with its currency, and `round_money` is the only function that makes `Money` of it. It needs a rule with a `RoundingPoint`, and its `RoundingEvent` keeps exactly what the rounding left out (`INV-QTY-07`). Every mode rounds a debt as it rounds a claim, so `Down` goes towards zero and `Up` away from it.
- A standard volume comes only by a card. `to_gsv` alone makes a `StandardVolume`, which names its card, both factors, its rights and its `CustodyStatus`. A `CustodyTicket` holds the gross one whole, so none of that is lost on the way to the ticket. Volumes are whole micro-barrels, the card's factor is taken exactly as the `f64` holds it, and each step rounds by the card's rule and leaves a `RoundingEvent`. The net volume follows from the gross one that the ticket shows.
- A public equation never gives custody grade (`INV-QTY-04`). If a ticket is asked for and no licensed table counts, the volume by the equation is given all the same, labelled `NonCustody` with the reason, and the 209 comes with it. `StandardVolume::ticket` refuses to write that ticket.
- The operator's table is a file `forl.vcf_table.v1`: a line for each temperature in °F, density at 60 °F in kg/m³ and gauge pressure in psi, with the factor for both corrections as a decimal number. It counts only if its BLAKE3 is the one of its receipt, and the receipt is for this card, this hook and this scope, so that a made-up table never counts for a real ticket. A line is found by its exact inputs, and nothing is worked out between two lines. This crate opens no file, holds no table and keeps none.
- That the table is the licensed one is the word of whoever issued the receipt. This crate cannot tell.
- A card reads whole hundredths of a °F and whole thousandths of a kg/m³ and of a psi (`READ_TO`). Its box, its equation and its table all go by that one reading. A table that writes an input finer than that is no `forl.vcf_table.v1`.
- The factor for the tank's shell comes from the caller. One that is more than a hundredth away from 1 is refused, because no steel tank moves so far.
- The public equation has a term for the step between the temperature scales at 60 °F (`shift_f`). `VcfForm::crude` leaves it out, as the plan's worked example does, because the plan gives no number for it.
- A card says for which inputs it holds. An input outside is refused (106), and nothing is extrapolated. A card whose equation fails somewhere in its own box is refused when it is made: one by which a liquid would shrink when it is warmed, and one that leaves pressure out while its box has some.
- `IdealVol60` adds up and is not conserved (`INV-QTY-02`). A balance (`imbalance`) takes only a `ConservedUnit`, which no volume is, so that one does not compile. Settling an ideal volume, or asking a ticket of it, is refused (101). Two ideal volumes become a real one only by a `ShrinkageCard`, rounded by the caller's rule with a `RoundingEvent`, and the ideal volume is exactly what is left and what was lost.
- A price by volume says on which `VolumeBasis`, and a volume on another one has no cost (105). A price by the barrel a day is refused (105), because it could not say which day it means. The amount may be counted in another unit of the price's dimension, and the ratio is exact.
- An exchange rate applies only to money of its own time axis and world (109, by `TimeAxis::check_as_of` of forl-types).
- `ElementVec` refuses an overflow (102) and names the column. It has no encoding yet: the basis of the element ledgers waits for the owner (`OPEN-OWN-18`).
- `Amount` of a `WholeUnit`, `BasisVolumeAmount`, `Money`, `UnitPrice`, `FxRate` and `RoundingEvent` have one encoding each. A fraction that is not in lowest terms, and a rounding that says something else than its rule gives, are refused (902).
- A `Probability` comes only from an `IntegratedHazard`, which states its horizon and what is at risk.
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
| `m3/d` | volume_flow | `Quantity<VolumeFlowDim, _>` | 1 m3/d = 1 m3/d |
| `bbl/d` | volume_flow | `Quantity<VolumeFlowDim, _>` | 1 bbl/d = 0.158987294928 m3/d |
| `ubbl/d` | volume_flow | `Amount<MicroBblPerDay>` | 1 ubbl/d = 0.000000158987294928 m3/d |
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
| `INV-QTY-01` | 104, 105 | 105 |
| `INV-QTY-02` | 101 | 101 |
| `INV-QTY-03` | 113, 112 | 113 |
| `INV-QTY-04` | 209, 508 | 209, and 106 outside a card's box |
| `INV-QTY-05` | none: lint L-6 fails the build | no |
| `INV-QTY-06` | 102 | 102 |
| `INV-QTY-07` | 832 | no |
| `INV-QTY-08` | 105 | 105 |

`registries/refusals.toml` names `forl-qty` for these six codes (101, 102, 105 and 106 by erratum E-M0-01 of §60.9, whose ratification by the owner is open). 104 belongs to the crates that have a basis map, 112 to forl-assay, 508 and 832 to those that hold licensed bytes and books. An error behind which no law stands, such as an undeclared unit, has no code. A malformed key (511), mixed time axes (109) and undecodable bytes (902) are relayed from `forl-types`.

## Budget

M6 target: 6–10 kLOC (§60.3).

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "unit_core", paths = ["src/unit.rs", "src/units.rs"], forbid_imports = ["volume", "cards", "exact", "money", "hazard", "reading", "capacity"] },
  { name = "reading", paths = ["src/reading.rs"] },
  { name = "capacity", paths = ["src/capacity.rs"] },
  { name = "volume", paths = ["src/volume.rs"], forbid_imports = ["cards"] },
  { name = "cards", paths = ["src/cards.rs"] },
  { name = "exact", paths = ["src/exact.rs"] },
  { name = "money", paths = ["src/money.rs"] },
  { name = "hazard", paths = ["src/hazard.rs"] },
  { name = "fs_boundary", paths = ["src/fs_boundary.rs"] },
]
```
