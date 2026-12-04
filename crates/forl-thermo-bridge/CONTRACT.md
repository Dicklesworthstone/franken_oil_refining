# `forl-thermo-bridge` contract

Layer K (tier K1, pure kernel), codename Piperack / Gantry (§60.3, §55.3). Sole importer of `fs-thermochem` under L-4 confinement (`INV-OWN-01`).

## Charter

Typed extensive enthalpy terms (`FormationEnthalpy`, `SensibleEnthalpy`, `ResidualEnthalpy`) anchored to a declared §55.3 formation reference (`EnthalpyReferenceId`), guarding against mixed-reference arithmetic (`EnergyReferenceMismatch`) and integer overflow (`EnthalpyError`).

## Current status

Provisional K1 bridge implementing declared-reference extensive enthalpy terms and synthetic property helpers over `forl-qty`, `forl-stream`, and `forl-types`. Upstream `fs-thermochem` integration waits on FrankenSim two-ISA leaf closure (`BD-028` / `BD-039`).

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
  { name = "thermo", paths = ["src/caloric.rs", "src/flash.rs", "src/solid.rs", "src/vapor_pressure.rs"] },
]
```
