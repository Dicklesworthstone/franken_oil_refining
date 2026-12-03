# `forl-balance` contract

Layer K (tier K1, pure kernel), codename Gantry (§60.3, §14.13, BD-376.2–BD-376.3).

## Charter

Checked physical-accounting arithmetic: exact integer apportionment (`IntegerApportioner`, `ApportionmentReceipt`), stoichiometric matrices with exact `A · N = 0` verification at card load (`StoichMatrix`, `ReactionColumn`, `ReactionExtent`), attributed and molecular balances, trace/salt closures, plant energy closures, realizability, and unit-step closure guards.

## API

- `IntegerApportioner`, `ApportionmentError` (`FORL-REF-102`), `ApportionmentReceipt`
- `StoichMatrix`, `FormulaColumn`, `ReactionColumn`, `ReactionExtent`, `ReactionError`
- Modules: `attributed_reaction`, `closure`, `energy`, `guard`, `molecular_balance`, `plant_energy`, `realizability`, `trace`, `unit_step`

## Invariants

- `#![forbid(unsafe_code)]` (L-11).
- K1 Cx-free kernel: no IO, clock, RNG, or `asupersync`.
- Exact integer arithmetic only for conservation and apportionment; no silent float clamping.

## Determinism

C0 exact cross-ISA integer conservation and stoichiometry checks.
