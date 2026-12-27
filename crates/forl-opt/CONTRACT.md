# forl-opt

Layer E, codename Slate (§26.6, §60.3). This crate checks planning answers in
the units of the problem as submitted, and solves small problems exactly so that
the checks and the plant formulations of `forl-plan` can be tested.

This is a development slice. The solver is a reference for small fixed cases,
not a production backend, and no optimization gate is qualified here.

## Charter

- Recompute a plan's feasibility, bound and gap from the original rows and the
  proposed vectors only.
- Search whole batches and parcels with continuous recourse, and keep the open
  gap when the search is stopped early.
- Value one optional purchase by solving with and without it.
- Turn a scenario plan into a table of actions that uses released observations
  only, and bind each branch to the physical schedule it runs.

## API

- `check::{inspect, check, farkas, unbounded}` and `check::Certificate`: the
  independent checks of a feasible point, a dual bound, an infeasibility proof
  and an improving ray.
- `Reference`, `Outcome` and `SolveError`: the exact two-phase primal simplex.
- `lattice::{project, project_bounded, project_bounded_seeded}` with
  `Projection`, `FeasibleProjection` and `BatchOutcome`: the batch search.
- `displacement::{evaluate, evaluate_bounded}` with `Offer`, `Valuation`,
  `BoundedValuation` and `PurchaseVerdict`: the value of an optional purchase.
- `policy::{Policy, BoundedPolicy, Dispatch}` and `policy::LandingReplay`.
- `horizon::{plan, ceiling, cut_prices}`: the next days of a small plant, and a
  ceiling for its season from separate blocks.
- `horizon::Among`: the same `plan`, `ceiling` and `cut_prices` when many
  activities stand in for one another, such as the settings of one tower. It
  solves with a few of their columns and brings in the others where they pay.
- `pooling::optimize` and `pooling::Study`: bounds on one mixing pool.
- `report::{lp, batch, batch_bounded, attach_policy, read}`: the only
  constructors of the `Checked` proof inside a `forl-plan` certificate.
- `Budget`: a deterministic work meter that several solves can share.

## Invariants

- The checker uses the submitted rows and the proposed vectors. It does not use
  the solver's rows, basis, objective or status. The module charter below stops
  `check` from importing any solver or search module.
- All arithmetic is exact. A tolerated balance error never yields a feasible
  lower witness, and rounding to money happens once, after summing.
- `Reference` lets the first column enter whose price is below what it brings
  (Bland's rule). It keeps the prices from step to step and moves them by the row
  of the pivot. In exact fractions these are the prices that the whole basis adds
  up to, so it takes the same steps as if it summed each one again. It does that
  only for a price that is asked for the first time, or whose move did not fit.
- An optimum is reported only when the recomputed gap is exactly zero, or when
  complete branch coverage proves it for the declared batch sizes.
- A search stopped by its node cap returns a checked plan with an open bound. A
  search stopped by its work budget or by cancellation returns an error, never a
  partial result.
- A season's ceiling adds up the checker's bounds of its blocks, each rounded up.
  It holds for any prices at the cuts. Without a bound for some single day there
  is no ceiling, and the day is named.
- `Among` returns a certificate for the whole window, never for the columns that
  it happened to use. A window that is infeasible with a few columns is solved
  with all of them before it is called infeasible. All its tables share one
  budget of pivots. In the refinery's month a list of 172 settings was worth
  1.19 million made-up dollars a month more than a menu of eight, and all of it
  came from one setting that the menu lacked. That does not show that choosing
  often pays. forl-world's contract tells the rest.
- A seed is checked and repriced against the current problem. An invalid seed is
  an error; it is never ignored, and it never proves a bound.
- A purchase is `Profitable` or `NotProfitable` only when every value inside the
  bounds agrees. Otherwise it is `Unresolved`.
- An actor reads `Dispatch::at` with a time and its released history. There is no
  branch selector, and an unknown history is an error.
- Landing replay needs one exact schedule for every scenario, on the same batch
  grid and clocks as the plan.

## Refusals

| Code | Raised when | Where |
|---|---|---|
| 211 `optimality_bound_unproved` | a caller requires a gap that the dual or the search does not prove | `CheckError::DualUnproved`, `CheckError::GapExceeded` |
| 933 `opt_primal_invalid` | a proposed plan is outside its bounds or breaks a row | `CheckError::OutsideBox`, `CheckError::RowViolation` |
| 934 `plan_stale` | a report is read in a different frame from its own | `ReportError::Certificate(StaleAnchor)` |

Refusals raised by `forl-plan` pass through `report` unchanged. The other errors
are typed Rust errors without a refusal code: malformed input, exhausted work,
a size limit and arithmetic overflow.

## Budget

`registries/loc_budget.toml` holds the line budget. Every pivot and node is
charged to the caller's `WorkMeter`. `Reference` refuses a dense tableau of more
than 2,000,000 cells before it allocates one. The crate reads no clock and uses
no random numbers, floating point or IO.

## Non-claims

- `Reference` is not a performance claim. The backends that the plan names
  (`fsci-opt`, `fmine-lp`, `clarabel`) are neither linked nor tested here, and
  `clarabel` stays blocked by `OPEN-OWN-17`.
- A proof concerns the problem supplied. Market, assay and calibration
  uncertainty are outside every bound and interval reported.
- `pooling` bounds a continuous plant with one pool. Whole parcels and event
  times need their own execution check.
- A valuation covers one finite parcel under stated terms. It is not a quote, a
  trade recommendation or an authority to buy.

## Tests

`tests/check.rs` and `tests/reference.rs` cover the checker and the solver,
including an independent vertex enumeration and a classic cycling tableau.
`lattice.rs`, `bounded.rs` and `seeded_lattice.rs` cover the batch search;
`displacement.rs`, `bounded_displacement.rs` and `seeded_displacement.rs` the
purchase values; `scenario.rs`, `bounded_policy.rs`, `seeded_policy.rs` and
`policy_landing.rs` the policies; `pooling.rs` the known Haverly optima; and
`report.rs` the certificates. The remaining files test `forl-plan`'s
formulations by solving them.

```sh
cargo test --locked -p forl-opt
```

## Module Charter (L-9)

`check` may not import a solver, a search or a study.

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "check", paths = ["src/check.rs"], forbid_imports = ["solver", "study", "report"] },
  { name = "solver", paths = ["src/reference.rs", "src/lattice.rs"], forbid_imports = ["study", "report"] },
  { name = "study", paths = ["src/displacement.rs", "src/horizon.rs", "src/pooling.rs", "src/policy.rs", "src/policy/landing.rs"] },
  { name = "report", paths = ["src/report.rs"], forbid_imports = ["study"] },
]
```
