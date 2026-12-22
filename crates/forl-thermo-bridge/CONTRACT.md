# `forl-thermo-bridge` contract

Layer K (tier K1, pure kernel), codename Piperack / Gantry (§60.3, §55.3). Sole importer of `fs-thermochem` under L-4 confinement (`INV-OWN-01`).

## Charter

Typed extensive enthalpy terms (`FormationEnthalpy`, `SensibleEnthalpy`, `ResidualEnthalpy`) anchored to a declared §55.3 formation reference (`EnthalpyReferenceId`), guarding against mixed-reference arithmetic (`EnergyReferenceMismatch`) and integer overflow (`EnthalpyError`).

## Current status

Provisional K1 bridge: declared-reference extensive enthalpy terms, and property helpers that take their constants from the caller.

`gas` is the first link to FrankenSim's `fs-thermochem`, at the revision whose closure passed on both architectures (`evidence/BD-028`). `GasData::gri30` holds the 53 species of GRI-Mech 3.0 with their published NASA polynomials. It gives the gas of least Gibbs energy at a temperature and pressure, enthalpies with heats of formation, and ln Kp of any balanced reaction. It is an ideal gas: no solid carbon, liquid water or sulfur species. Outside 300 to 3000 K it refuses 106; an equilibrium that does not close refuses 107. Results are one-host (§55.2).

`water` gives boiling water and the steam above it: pressure or temperature, liquid density, and both enthalpies, from FrankenSim's IAPWS SR1-86(1992) equations. Its enthalpies are zero for the liquid at the triple point, so they must not be added to the formation enthalpies of `gas`. Outside the triple and critical points it refuses 106. `tests/water.rs` compares it with the values that IAPWS prints.

`naphtha` gives the enthalpies of hydrogen and 20 hydrocarbon lumps up to C10 for the catalytic reformer, from 300 to 1000 K; outside it refuses 106. Hydrogen and C1 to C3 are FrankenSim's. The heavier ones are nine records of NASA's CEA data file, which FrankenSim's gas data lack. C9 and C10 continue the step from C7 to C8, and a naphthene is its aromatic plus the step from benzene to cyclohexane. For methylcyclohexane to toluene that is 2% more than NIST's data give (`tests/naphtha.rs`).

BD-109 stays open: the Peng-Robinson flash, the PH flash, one enthalpy reference across a network, `ThermoScope` and recorded replay are not here.

    cargo test --locked -p forl-thermo-bridge --test gas --test water --test naphtha

## Invariants

- `#![forbid(unsafe_code)]` (L-11).
- K1 Cx-free kernel: no IO, clock, RNG, or `asupersync`.
- Sole importer of `fs-thermochem` (`xtask lint deps` L-4).

## Determinism

C0 exact integer Joules for extensive enthalpy accounting on declared references.

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "thermo", paths = ["src/caloric.rs", "src/flash.rs", "src/gas.rs", "src/naphtha.rs", "src/solid.rs", "src/vapor_pressure.rs", "src/water.rs"] },
]
```
