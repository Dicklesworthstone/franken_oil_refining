# forl-plan

Layer K (tier K3), codename Slate (§26, §60.3). This crate turns a refinery
planning question into a sparse linear problem with exact rational
coefficients, and defines the certificate that a checked answer can carry. It
contains no solver. `forl-opt` solves these problems and checks the answers.

This is a development slice. It does not close a planning bead or qualify an
optimization gate, and no production schema is frozen.

## Charter

- State a maximization over named, bounded columns and signed rows.
- Compile blending, production, pooling, cargo landing and scenario inputs into
  such a problem, and replay a proposed answer against the same inputs.
- Reconcile the value of closing inventory with a separate evaluator's marks.
- Hold a plan's bound, gap, execution, information and closing evidence as
  separate fields, so that one can never stand in for another.

## API

- `Q`: an exact fraction, with a signed `i128` numerator and a positive `i128`
  denominator. `Arithmetic` reports overflow, a zero denominator and similar
  failures; nothing is rounded silently.
- `Variable`, `Row`, `Sense` and `Problem`: the model. Lower bounds are finite,
  upper bounds are optional, and equalities keep their signed coefficients.
- `Solve`: the trait a backend implements. A backend returns candidate vectors.
- `blend::Blend`, `production::Campaign`, `pool::Pool`, `landing::Supply` and
  `scenario::Tree`: the formulations. Each compiles to a `Problem`. Their
  replay methods are `summarize`, `account`, `throughput` and `replay`.
- `horizon::{Horizon, Window, Yields}`: some consecutive days of a small plant,
  as one problem. `Window::{moves, closing, values}` read an answer back.
  `Window::column` names the column of an activity on a day, or nothing if the
  window has none. `forl_opt::horizon::Among` needs it to choose from a list
  that is too long for one table. It adds nothing to what a plan proves. What
  such a list was worth, and what that does not show, stands in forl-world's
  contract.
- `gap::{Season, Prices, account}`: what a season earned at a frozen price table, and
  the difference to a plan by cause: price, yield, volume, timing and quality.
- `terminal::{Policy, TerminalBridge, RawTerminalBridge, LandingTerminalBridge}`:
  the comparison between a plan's terminal credits and `CloseMarkRef` marks.
- `certificate::{Basis, BoundFrame, CertifiedBound, StatisticalBound, GapState,
  PlanCertificate}`: the certificate and the frame in which its bound holds.
- `orc14`: the small refinery reference problem of §26.10, used by tests.

## Invariants

- A `Problem` has at least one column. Names are unique, non-empty and free of
  control characters. Bounds are ordered, and every row names known columns.
- Its digest covers the caller's context, every name, bound, coefficient and
  right-hand side. The context pins prices, units and scenario, so equal net
  coefficients alone never identify a model.
- Repeated terms of one column in one row are summed, and zero terms dropped,
  before the digest is taken.
- Decisions at the same time that have seen the same released observations are
  linked by rows, so they take the same value. `Tree::replay` recomputes this
  from the histories and does not trust the rows.
- Only a deterministic bound can fill the optimization field. Passing a
  `StatisticalBound` there does not compile.
- A bound applies only in its own `BoundFrame`. A changed state, clock, scenario
  law, unit, scale, objective sense or feasible set blocks its reuse.
- Tolerances for closing marks must be declared. An error on one stock cannot
  cancel an error on another, or an error of opposite sign.
- With `overnight` set, a day of a horizon draws only on what the day before left.
  A run may draw other stocks besides its feed, and its mass still has to close.
- A season's contribution is sales less purchases, plus its closing stock and less its
  opening stock. A stock without a price refuses, even if it is empty.
- The parts of a gap add up to it exactly, in the declared order and as the mean over
  all orders. A part whose sign depends on the order says so.
- A measured run without feed changes no stock, or it refuses. Its changes would
  otherwise vanish from the season.
- Sales are matched first in, first out. What one side lacks has no mass there and
  takes the other's day and grade, so a delivery that never left keeps its row.
- Only stocks cross from one horizon window to the next. An order belongs to the
  window in which it arrives, and is paid for there. Limits of a yield are
  rounded outward, so a ceiling never falls below the plant's own optimum.
- A cargo lands whole, in one visit, and its invoice is counted once. Raw stock
  must run empty by the end of the horizon unless a continuation is supplied.

## Refusals

| Code | Raised when | Where |
|---|---|---|
| 211 `optimality_bound_unproved` | a caller demands an optimum that the certificate does not prove | `CertificateError::OptimalityUnproved` |
| 510 `tree_conditioned_on_unavailable_info` | an action reads an observation before its release | `ScenarioError::Unavailable` |
| 716 `mark_dimension_unqualified` | a closing mark is missing or outside its declared tolerance | `CertificateError::MissingClose` and the terminal bridges |
| 933 `execution_projection_missing` | a caller demands an executable plan and there is none | `CertificateError::MissingProjection` |

The other errors are typed Rust errors without a refusal code: malformed input,
a witness that does not replay, a stock or a day without a price, and arithmetic
overflow. `GapError::TooLarge` stands where RC-10.2 asks for 903: this crate is not
registered as a raiser of it, and that question is with the owner. The raisers of 211 and
716 were added under erratum E-WK0-03 and await the owner's ratification.

## Budget

`registries/loc_budget.toml` holds the line budget. The crate reads no clock,
uses no random numbers, floating point, IO or runtime context, and does no
unmetered search. Compilation is one pass over the declared inputs.

## Non-claims

- A certificate is conditional on the exact problem supplied. It says nothing
  about whether prices, assays, yields or limits are right.
- It grants no authority to buy, sell or run anything.
- Blend properties are linear by mass. Nonlinear laboratory properties, receipt
  compatibility and release authority are outside the formulation.
- `pool` models one homogeneous pool in one period, without a mixed heel or
  carry between periods.
- The causes of a gap are the five that a plan can get wrong. Why one of them was
  wrong, or who knew, is not in the account (BD-181).
- Rulebook, contract, tankage and netback terms (§29.3), which the plan assigns
  to this crate, are not implemented, and those dependencies are not declared.
- Scenario probabilities are inputs. Calibration status is recorded as stated by
  the caller and is never inferred from an optimality proof.

## Tests

This crate has no `tests/` directory. Its behaviour is exercised from
`crates/forl-opt/tests/`, because a formulation is tested by solving it and
replaying the answer: `blend.rs`, `production.rs`, `pooling.rs`, `landing.rs`,
`scenario.rs`, `rc_32_horizon.rs`, `terminal.rs`, `landing_terminal.rs`, `landing_close.rs` and
`report.rs`. `gap` is tested from `crates/forl-world/tests/rc_10_gap.rs`, on seasons
that were played. A `compile_fail` doctest covers the statistical-bound rule.

```sh
cargo test --locked -p forl-opt
cargo test --locked -p forl-plan --doc
```

## Module Charter (L-9)

`exact` may not depend on any formulation or result.

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "exact", paths = ["src/rational.rs"], forbid_imports = ["formulation", "result"] },
  { name = "formulation", paths = ["src/blend.rs", "src/production.rs", "src/pool.rs", "src/landing.rs", "src/scenario.rs", "src/horizon.rs"] },
  { name = "result", paths = ["src/terminal.rs", "src/certificate.rs", "src/gap.rs"] },
]
```
