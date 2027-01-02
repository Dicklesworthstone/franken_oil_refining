# `forl-recon` contract

Layer K (kernel), codename Tieout (§60.3, §27.3). The reconciliation engine, lifted from `fmine-recon` (BD-176.1, ADR-022). Reconciling a refinery's own streams and testing them for
gross errors (BD-176) comes on top of it.

## Charter

Meters that stand around one balance never agree. `forl-recon` makes the smallest corrections, in units of each meter's own error, that close every balance. It says how sure the corrected
numbers are, tests whether a correction is larger than the error allows, and refuses to blame one of two meters when the measurements fit both stories.

## API

- `linear::reconcile_named_system` and `reconcile_flow_graph`: weighted least squares over linear balances, with the covariance of the result, χ² and the degrees of freedom.
- `bilinear::reconcile_bilinear_flow_graph`: the same for masses and grades together, where their product has to balance.
- `gross_error::evaluate_gross_errors`, and `enforce_commit_gate`, which refuses a result whose χ² or whose single correction is too large.
- `linear::analyze_bias_identifiability` and `require_identifiable_attribution`: what the measurements say of each suspect, and the refusal when two of them cannot be told apart.
- `identifiability`, `certificate`, `bias`, `stats` and `graph`: as they came from mining.
- `Budget` and `SolveRecord`: what a solution may cost, and what it came to.
- `codes::Refusal`, which every error becomes by `ReconError::to_refusal`.

`cargo run -p forl-recon --example reconcile -- tests/fixtures/bd_176_1/mill_month.json` reconciles a file of meters and balances.

## Refusals

| Mining's | FORL's | When |
|---|---|---|
| 101 | 210 | a balance does not close, or a correction is a gross error |
| 102, 201 | 201 | something is asked that the inputs do not cover |
| 103 | 114 | an average of things that do not add up |
| 104 | 205 | two causes that the measurements cannot tell apart |
| 107 | 506 | a unit, a basis or a clock that nobody declared |
| 109 | 115 | a correction factor used as a plug, or a number outside of what is physical |
| 207 | 107 | no convergence, or a certificate that does not hold |
| 505 | 505 | a digest that is not the one of the bytes |
| | 903 | the problem needs more work than was declared |
| | 919 | no work was declared |

The table is the one of §27.9. No mining code leaves the crate.

## Invariants

- `#![forbid(unsafe_code)]` (L-11). No files, clock, threads or random numbers but the seeded ones that come with the lift.
- Mining's code stops at 128 observations and 64 balances. Here nothing has a fixed size: a problem is refused before it is solved if it needs more multiplications than the caller declared.
- A covariance that is not positive definite is refused by the pivots of its factorization. Nothing is pushed up to make it work.
- Each lifted file is its original but for the changes that `registries/lifts.toml` lists. The test `upstream_diff` takes them back and compares digests. What a file says of itself in its
  first line is lint L-7's business (`xtask lint lifts`).

## Determinism

The same bits on the same kind of processor. The elementary functions are FrankenSim's, the same everywhere. Additions are in a fixed order.

## No-claim boundaries

- The matrices are dense. 150 meters in a row take 0.03 billion multiplications, and the work grows with the third power. FrankenScipy's sparse factorization does not tell its pivots
  yet, and without them a bad covariance could pass.
- The graph of flows is mining's. Streams of `forl-stream` and their assays are not connected yet, and neither are meters with a history.
- The numbers of `tests/bd_176_1_upstream.rs` are mining's own expectations. That FORL meets them shows that the lift is faithful, and not that a refinery's meters behave so.

## Tests

`cargo test -p forl-recon`, and `scripts/e2e/bd_176_1_lift.sh`.

```charter
families = [
  { name = "base", paths = ["src/base.rs", "src/base/**/*.rs", "src/stats.rs"] },
  { name = "graph", paths = ["src/graph.rs", "src/flow_error.rs"] },
  { name = "identifiability", paths = ["src/bias.rs", "src/identifiability.rs", "src/certificate.rs", "src/gross_error.rs"] },
  { name = "refusals", paths = ["src/lib.rs", "src/codes.rs", "src/error.rs"] },
  { name = "solvers", paths = ["src/linear.rs", "src/bilinear.rs", "src/reconciliation.rs", "src/reconciliation/**/*.rs", "src/ldlt.rs", "src/budget.rs"] },
]
```
