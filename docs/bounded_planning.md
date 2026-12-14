# Executable plans when batch search reaches its node limit

The batch optimizer offers two entry points:

- `forl_opt::lattice::project` requires a complete proof of the batch optimum.
- `forl_opt::lattice::project_bounded` also returns a checked feasible dispatch when the declared node cap stops the search after an incumbent has been found.

Both operate on the same original physical rows and declared batch steps. A node cap before any feasible incumbent still returns `ProjectionError::NodeLimit`. Work-budget exhaustion or cancellation remains an error, including during verification.

## Read the result without overstating it

`BatchOutcome::Optimal` retains the full independently replayable branch proof. Its batch upper bound equals its executable objective.

`BatchOutcome::Feasible` retains a feasible integer dispatch and the independently checked original LP optimum as a conservative upper bound. It does not retain or trust an incomplete search tree. Its `shortfall()` is the difference between the continuous optimum and this dispatch; some of that shortfall may disappear with more search.

Use `report::batch_bounded` to build a planning certificate. Execution feasibility and optimality evidence remain separate:

| Result | Bound kind | Batch upper bound | Unavoidable batch-loss bounds |
|---|---|---|---|
| Completed branch proof | `BatchCoverage` | Executable objective | Exact continuous-to-batch loss |
| Capped search with incumbent | `BatchRelaxation` | Original LP optimum | Zero through the continuous-to-incumbent shortfall |

The certificate's `require_projection()` can succeed while `require_optimal()` refuses 211. `proof().batch_loss_bounds()` reports the loss interval. `execution().loss` reports the achieved continuous-to-incumbent shortfall, not necessarily the minimum achievable batch penalty.

A finite optimization interval uses the existing `GapState::Closed { absolute, relative }` representation. “Closed” here means both interval endpoints are known; it does not mean that its width is zero. Use `require_optimal()` or an explicit tolerance when making an optimality claim.

## Bound a cargo's value with two incomplete solves

`displacement::evaluate_bounded` compares the best possible plan without the purchase to the best possible plan with the entire purchase. Each arm shares the work meter and receives the declared node cap.

Let the base arm's objective lie in `[L_base, U_base]`, and the with-cargo objective in `[L_with, U_with]`, before the cargo invoice. The incremental optimum lies in:

```text
[L_with - U_base, U_with - L_base]
```

The API deducts additional freight and quality-risk costs once, then divides by the delivered pricing quantity to produce `p_star_bounds()`. Invoice subtraction produces `headroom_bounds()` and `net_gain_bounds()`.

`verdict()` returns:

- `Profitable` when the entire headroom interval is strictly positive.
- `NotProfitable` when its upper endpoint is zero or negative.
- `Unresolved` when the proof bounds do not settle the decision.

`witness_gain()` reconciles the two returned executable dispatches, but it is not the difference between their unknown optima. `price_to()` uses the lower break-even endpoint and places the bid one tick strictly inside the guaranteed boundary. A supplied rival headroom must itself be exact or a certified upper bound.

These intervals describe unresolved optimization on the submitted model. They do not estimate market, assay, sampling or calibration uncertainty.

## Synthetic example

On an authorized RCH worker or DSR build host:

```sh
cargo run --locked -p forl-opt --example bounded_cargo -- 2
cargo run --locked -p forl-opt --example bounded_cargo -- 3
```

The deliberately small example has the following analytically derived expectations, also encoded in the regression tests:

| Node limit per arm | Current dispatch gain | Break-even interval | Purchase verdict |
|---|---:|---:|---|
| 2 | 1/2 | [-1/3, 5/3] | Unresolved |
| 3 | -1/2 | [0, 0] | NotProfitable |

The two-node dispatch comparison appears profitable. The correct proof interval stays unresolved because a better no-purchase plan has not yet been found. At three nodes, both exact integer optima are 2, so the cargo adds no operating value and its 1/2 invoice makes the purchase uneconomic.

The values are synthetic known-answer cases, not measured refinery economics or test-run receipts.
