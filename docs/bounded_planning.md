# Executable plans when batch search reaches its node limit

The batch optimizer offers three entry points:

- `forl_opt::lattice::project` requires a complete proof of the batch optimum.
- `forl_opt::lattice::project_bounded` also returns a checked feasible dispatch when the declared node cap stops the search after an incumbent has been found.
- `forl_opt::lattice::project_bounded_seeded` can start from a supplied dispatch, recheck it under the current model, and retain the better incumbent with a freshly checked bound.

All operate on the same original physical rows and declared batch steps. For the unseeded APIs, a node cap before any feasible incumbent still returns `ProjectionError::NodeLimit`. Work-budget exhaustion or cancellation remains an error for every API, including during verification.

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

## Executable scenario policies and information value

`policy::BoundedPolicy::solve` applies the same bounded search to a finite scenario
tree. Batch indices remain branch-local and are expanded consistently across all
scenarios. Every returned incumbent is independently replayed for nonanticipativity
before its actions enter the history-only dispatcher.

```rust
let policy = forl_opt::policy::BoundedPolicy::solve(
    &tree, &steps, node_limit, &mut meter,
)?;
let [feasible_expected, optimal_expected_upper] = policy.expected_bounds();
let actions = policy.dispatch().at(now, &observed_history)?;
policy.verify(&mut meter)?;
```

The incumbent's conditional expected value is known exactly; the interval bounds
the optimum still being searched. An unknown released history returns an error.
A future assay result cannot select a present action. Work exhaustion, including
during history replay, remains an error rather than a partial policy.

`fine.advantage_bounds(&baseline, fee)` requires the same scenario law, physical
economics, decision clocks and batch grid, with a compatible finer filtration.
For optimum intervals `[Lf, Uf]` and `[Lb, Ub]`, it returns
`[Lf - Ub - fee, Uf - Lb - fee]`. The unconditional, nonnegative information
fee is charged once. A strictly positive lower endpoint supports a purchase under
this model; a nonpositive upper endpoint rules out a strictly profitable purchase.
Otherwise search has not resolved that decision. Subtracting the two current
policy values does not replace this interval.

The lower endpoint is deliberately left negative when the crossed bounds are
inconclusive. Completed searches collapse both endpoints to the exact information
advantage. These bounds concern finite-model optimization; they do not certify the
calibration of assay probabilities or a measured value-of-information skill.

## Replay the refinery landing and production accounts

A bounded valuation for a `forl_plan::landing::Schedule` can also return the
physical and financial ledgers for its two executable dispatches:

```rust
let valuation = forl_opt::displacement::evaluate_bounded(
    schedule.problem(), schedule.steps(), offer, node_limit, &mut meter,
)?;
let [without_cargo, with_cargo] = valuation.replay_landing(&schedule, &mut meter)?;
```

The offer must name an actual cargo invoice column from `schedule.purchases()`.
A process-throughput column cannot substitute for a cargo purchase. The adapter
first reverifies the numerical proof against the exact schedule and batch grid,
then independently replays both landing and production ledgers. Each physical
replay consumes additional work budget.

The returned ledgers check actual unloading, berth and tide eligibility, raw-tank
peaks before withdrawals, whole feed and mode quantities, blend qualities, closing
stocks and operating cash flows. They retain original cargo invoices and slot
charges. The reconciliation adds back only the optional cargo invoice when
comparing with the invoice-free optimization arm, then subtracts external freight
and risk once when checking the paired witness gain.

A changed schedule, price or fee invalidates the old proof. An unavailable tide
is a physical infeasibility error; a feasible landing with excessive costs can
instead have a certified not-profitable verdict. Physical replay proves what the
returned dispatch does under this model; it does not close its search gap.

## Execute a policy across uncertain landing conditions

`Supply::compile` retains a common unloading column for every cargo and
calendar slot. A closed berth, low tide or unavailable arrival window fixes
that column to zero. A scenario tree can therefore compare these conditions
without changing the action vocabulary between its branches.

Use `Schedule::decisions(&purchase_times)` to assign the tree's decision
clocks. There must be one booking time per cargo, no later than the first
calendar slot in its contractual arrival window. Tide and berth availability
do not move that deadline. If no calendar slot is in the window, its latest
arrival time is the deadline. Processing, blending, sales and inventory are
dated at their actual events; raw and product terminal dispositions use the
horizon close.

Both `Policy` and `BoundedPolicy` expose the same physical replay interface:

```rust
let clocks = schedules[0].decisions(&purchase_times)?;
let tree = forl_plan::scenario::Tree::new(scenarios, clocks)?;
let policy = forl_opt::policy::BoundedPolicy::solve(
    &tree, schedules[0].steps(), node_limit, &mut meter,
)?;
let mapping: Vec<_> = tree.scenarios().iter().zip(&schedules)
    .map(|(scenario, schedule)| (scenario.id, schedule)).collect();
let execution = policy.replay_landing(&mapping, &mut meter)?;
```

The mapping must contain each scenario exactly once. Its order is immaterial.
Replay binds each branch to its original schedule digest, exact batch grid and
physical clocks, then verifies the numerical proof and public-history action
table. Moving an unloading decision after its physical event is refused even
if the numerical witness is feasible. Each physical branch consumes additional
work; stopping on any branch returns an error without a partial result.

`execution.branches()` contains the landing and production ledgers in scenario
order. `execution.expected()` is their exact probability-weighted contribution,
including invoices, slot fees and any declared terminal credits, and must equal
the policy's checked incumbent value. Terminal credits remain model values,
not cash receipts or independent evaluator marks. These evaluation ledgers
contain scenario outcomes; actor dispatch still uses only
`policy.dispatch().at(time, &observed_history)`.

On an authorized build host:

```sh
cargo run --locked -p forl-opt --example landing_policy -- 1
cargo run --locked -p forl-opt --example landing_policy -- 2
```

The synthetic example buys one whole cargo at time zero. It has a 50-unit
invoice, a day-one product price of 120, a day-two price of 70, and a 5-unit
fee for landing on day two. High and low first-day tides have equal weight.
The analytically derived cases are:

| Tide report released | High-tide contribution | Low-tide contribution | Expected contribution |
|---|---:|---:|---:|
| Day one, before the landing decision | 70 | 15 | 85/2 |
| Day two | 15 | 15 | 15 |

The delayed report cannot select an earlier unloading action. The example
prints the booking, actual tank peaks, withdrawals, closing stocks, invoices
and fees. Its quantities, prices and probabilities are synthetic fixture
inputs, not calibrated market forecasts or refinery measurements.

## Reconcile the complete landing inventory at horizon close

Numerical optimization and independent closing marks answer different questions.
Use `terminal::Policy::landing` or `PlanCertificate::close_landing` to reconcile
both finished-product stocks and retained raw crude on the exact executed
landing witness:

```rust
let certificate = forl_opt::report::batch_bounded(
    schedule.problem(), &outcome, schedule.steps(), basis, &mut meter,
)?;
let certificate = certificate.close_landing(
    &schedule, close_policy, Some(&product_mark), Some(&raw_mark),
)?;
let close = certificate.require_landing_close()?;
```

Each mark binds the full landing problem digest and includes every stock in its
own dimension, including empty stocks. Product names and raw names such as
`raw.0` belong to separate maps, so even an identical name cannot combine
product-mass and raw-feed quantities. Wrong quantities, stale schedules and
fractional physical dispatches are rejected. The bridge checks finite
continuation tiers; operating sales, cargo invoices and slot fees are not
counted again as terminal stock value.

`close.products` and `close.raw` retain their own marks and signed discrepancies.
Only money is added into `close.planning` and `close.mismatch`. Every stock,
each dimension's total and the combined discrepancy must lie within the
declared absolute tolerance. Missing raw evidence withholds a close even when
all raw quantities are zero. Opposite raw and product errors cannot cancel an
outlying dimension; individually acceptable errors cannot accumulate beyond
the whole-plan tolerance.

`terminal()` keeps the product report view for existing consumers.
`require_close()` checks the complete attached landing close before returning
that product view; `landing_terminal()` and `require_landing_close()` expose
both dimensions. Missing or discrepant marks refuse close qualification with
code 716 while leaving the numerical proof and its optimization gap unchanged.
A valid close does not turn a capped search into a proved optimum.

Product and raw bridges also retain their separate continuation checks:
`products().extension(...)` liquidates remaining products, and
`raw().extension(...)` builds the follow-on campaign from retained crude.
Neither extension may import fresh stock or use another residual credit to
subsidize the horizon comparison.

## Reuse a feasible plan while a new search is bounded

`lattice::project_bounded_seeded` accepts a candidate dispatch in the current
problem's original column order and physical units:

```rust
let outcome = forl_opt::lattice::project_bounded_seeded(
    problem, steps, incumbent, node_limit, &mut meter,
)?;
```

The candidate brings no trusted objective, feasibility claim or old bound.
The solver rechecks its vector length, variable bounds, physical rows and batch
steps, then values it using the current prices. A changed capacity or batch size
that invalidates the candidate returns an error; the seed is not silently
ignored. Further search may improve it, but cannot replace it with a worse
feasible dispatch.

A seed does not replace numerical evidence. The solver still solves and
independently checks the original LP relaxation before returning any result.
For this seeded API, node caps zero and one both request only the root and
report one visited node. Larger caps include the root. Existing unseeded APIs
retain their previous cap behavior.

For a synthetic model with a root bound of `7/3`, a supplied feasible value
of `1` can therefore be returned with the certified interval `[1, 7/3]` at
cap zero. A stronger candidate worth `2` narrows it to `[2, 7/3]`. A complete
branch proof can establish that the batch optimum is `2`. Matching a checked
root upper bound also proves optimality without expansion; merely supplying
a good candidate does not.

`BoundedPolicy::solve_seeded` applies the same operation to a scenario policy:

```rust
let policy = forl_opt::policy::BoundedPolicy::solve_seeded(
    &current_tree, &steps, incumbent, node_limit, &mut meter,
)?;
policy.verify(&mut meter)?;
let execution = policy.replay_landing(&mapping, &mut meter)?;
```

The candidate uses the current tree's branch-major column order. It must obey
the current observation release times and nonanticipativity constraints; a
policy that used an earlier disclosure cannot retain those choices when the
report is now delayed. Callers must align candidates with the current model;
the API does not remap changed scenarios or decision columns. Current
probabilities and prices determine the new expected value. Only the newly
checked result enters the history-only dispatcher and physical replay.

Seed validation, root certification, branch work and independent result checks
all share the work meter. Budget exhaustion or cancellation at any of those
stages returns an error, including when a feasible candidate was supplied.
These APIs provide a fallback for a branch-node cap, not permission to return
unchecked work after cancellation.

## Reuse both cargo counterfactuals when repricing an offer

`displacement::evaluate_bounded_seeded` accepts one candidate for each arm,
in `[without purchase, with the full purchase]` order. Both vectors use the
current original model's columns and physical units:

```rust
let candidates = [
    previous.base().executed().primal(),
    previous.with().executed().primal(),
];
let valuation = forl_opt::displacement::evaluate_bounded_seeded(
    current_problem, steps, offer, candidates, node_limit, &mut meter,
)?;
let [without_cargo, with_cargo] = valuation.replay_landing(&current_schedule, &mut meter)?;
```

Each arm is rebuilt with its purchase fixed to zero or the full parcel and
the optional invoice removed from the objective. The candidates are checked
and repriced in these current conditional models. The previous valuation's
objective, proof and quote do not establish the new bounds. Swapped arms,
an incomplete vector or a newly infeasible candidate refuse the valuation.

Root-only caps certify both conditional LP bounds. The resulting
`incremental_bounds()` still crosses opposite endpoints:
`[L_with - U_base, U_with - L_base]`. Freight and risk are deducted once to
form break-even prices; the current invoice is then deducted for headroom
and net gain. Comparing the two seeded dispatch profits alone cannot replace
this optimal-value interval.

The result uses the existing `BoundedValuation` verification and landing
replay. Replayed ledgers retain the current invoice, actual slot fees and any
declared raw continuation value. Only the optional invoice is added back when
matching the invoice-free conditional objective. The shared work meter covers
both arms; failure or cancellation in either arm returns no paired valuation.

As with seeded policies, callers align old candidates with the current model.
A retained dispatch is a candidate to recheck, not authority to reuse a stale
schedule, physical curve or objective.
