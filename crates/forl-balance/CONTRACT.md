# `forl-balance` contract

Layer K (tier K1, pure kernel), codename Gantry (§60.3, §14.13, BD-376.2–BD-376.3).

## Charter

Checked physical-accounting arithmetic: exact integer apportionment (`IntegerApportioner`, `ApportionmentReceipt`), stoichiometric matrices with exact `A · N = 0` verification at card load (`StoichMatrix`, `ReactionColumn`, `ReactionExtent`), attributed and molecular balances, trace/salt closures, plant energy closures, realizability, and unit-step closure guards.

## API

- `IntegerApportioner`, `ApportionmentError` (`FORL-REF-102`), `ApportionmentReceipt` (`verify` replays it from its integers)
- `ModelWeights`: the shares that a model computed in floating point, rounded once to integer weights. No kernel rounds shares for itself.
- `StoichMatrix`, `FormulaColumn`, `ReactionColumn`, `ReactionExtent`, `ReactionError`
- Modules: `attributed_reaction`, `closure`, `energy`, `guard`, `integrity`, `molecular_balance`, `plant_energy`, `realizability`, `trace`, `unit_step`

## Invariants

- `#![forbid(unsafe_code)]` (L-11).
- K1 Cx-free kernel: no IO, clock, RNG, or `asupersync`.
- Exact integer arithmetic only for conservation and apportionment; no silent float clamping.
- `ExactApportioner` and `RealizabilityOracle` are implemented here and nowhere else in production code (FE-35, `xtask lint deps`). Other crates get them handed in.
- Molecular audits conserve each attributed component's bulk elements and ash across inflows, outflows, holdups, and declared sinks unless an `AttributedReactionCard` explicitly accounts for the transformation. Defined-species and trace reaction models cannot reassign attributed rows.

- An audit that fails with 101, 102 or 103 is an `IntegrityFault`: a defect of FORL or of a card (§16.2). It is no refusal of a decision and nobody's score. The run guard stops at the first one, and an audit that could not be made is no pass either.
- A weight table without an element that a stream holds refuses 101.

## Determinism

C0 exact cross-ISA integer conservation and stoichiometry checks. `ModelWeights::new` is the one floating step, and a receipt stores its integer result.

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs", "src/shares.rs"] },
  { name = "closure_and_audit", paths = ["src/attributed_reaction.rs", "src/attributed_reaction/**/*.rs", "src/closure.rs", "src/energy.rs", "src/guard.rs", "src/integrity.rs", "src/molecular_balance.rs", "src/plant_energy.rs", "src/reaction.rs", "src/realizability.rs", "src/realizability/**/*.rs", "src/trace.rs", "src/unit_step.rs"] },
]
```
