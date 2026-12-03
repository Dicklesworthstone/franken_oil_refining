# Bounded corrective blend search

`forl-world::blend_search` selects executable recipes from an explicitly supplied
finite grid over actual tank stock. It fills the gap between having physical
blend validators and being able to ask which available corrective draw meets a
target. The operational search composes `TankFarm::blend` and
`TankFarm::blend_characterized`; it changes no tank while exploring.

## Inputs and execution

`BlendSearchRequest` declares a destination, action time, inclusive final-stock
mass bounds, a nonzero candidate budget and one fraction grid for each distinct
source tank. Fractions apply to the complete opening inventory, including native
integer grains. The destination cannot also be a source. Equivalent fractions
are canonical; duplicate options refuse. Tank IDs and fractions are sorted, and
the Cartesian grid is traversed without recursion or materializing all points.

`BlendRequirements` carries the exact elemental limits. Its optional
`CharacterizedBlendRequirements` adds the actual source profiles, destination
heel profile, Refutas model card and viscosity grade. These are supplied model
inputs, not observations inferred by the search. A missing or stale profile, a
model-domain failure, an allocator error or arithmetic overflow returns a typed
error rather than an infeasible-candidate count.

Every point runs a new transaction against a clone of the same opening farm.
Native tankage checks actual withdrawals, source heels, destination capacity,
segregation, time, final-stock composition and any nonlinear grade. The complete
destination stock participates, including the opening heel. Expected physical
and quality refusals are counted by kind; the report retains the first canonical
rejected recipe and its full reason. Final-stock mass bounds are also checked on
the actual resulting material.

Ranking minimizes the checked integer sum of actual withdrawn femtograms times
the source's declared dimensionless penalty. Exact ties minimize actual moved
mass, then use the canonical fraction vector. Penalties express preferences for
preserving scarce components; they are not prices or money. Zero penalty is
permitted, as is a zero draw. A nonempty, already acceptable destination can
therefore retain its current stock without consuming a corrective component.
An empty product is rejected.

`BlendSearchReport` records total grid cardinality, examined and feasible points,
refusal counts, completeness and an optional incumbent. Each attempted native
transaction spends one candidate unit, including refusals. `Exhaustive` means
every point of the declared finite grid was checked. `BudgetExhausted` leaves
unvisited points; an absent incumbent then proves no infeasibility. There is no
continuous or whole-refinery optimality claim.

The selected `BlendProposal` has private fields and binds the complete opening
farm, request, limits, models and characterizations, exact fraction vector,
actual quality, native transaction witness and projected farm state. Getters
expose these values for operational settlement. `execute_blend_proposal` requires
the same farm and requirements, reruns the native transaction on a staged clone,
compares its resulting farm, quality and witness identities, and publishes only
after every check passes. A stale proposal, changed limit or changed model leaves
the farm unchanged. Characterized execution returns updated source and
destination profiles for subsequent actions. Existing generation and release
coverage semantics remain native tankage's responsibility; the search creates
no product release.

## Settlement into an accepted operating world

`OperationalState::settle_blend(context, expected_head, proposal, requirements)`
executes the selected proposal without exposing mutable access to the accepted
farm. The proposal time must equal the world cursor, the expected history head
must still be current, and the context must retain the accepted graph, kernel,
layout and atomic-weight identities. The native proposal executor rechecks the
complete farm and all quality/model evidence on staged stock.

An independent material-boundary audit then includes every opening and closing
tank and every unchanged physical process holdup, with no external inflows,
outflows or sinks. Numerical recycle guesses are not physical inventory. Only
after all checks pass does the world publish its new farm, state digest and
history head. The process sequence, time, interval count, cumulative totals and
residual budget remain unchanged. A failed check preserves the full checkpoint.

`BlendSettlementResult` returns the native execution, material closure and a
receipt binding the previous head, before/after states, proposal, execution and
audit. Characterized execution retains updated source/destination profiles.
Subsequent process, logistics or operating-mode actions chain from that receipt.
The operation issues no release coverage, custody or commercial authorization.

## Runnable corrective-stock example

Only on an authorized RCH worker or DSR build host:

```sh
cargo run --locked -p forl-world --example blend_recipe -- 40 7
cargo run --locked -p forl-world --example blend_recipe -- 32 7
cargo run --locked -p forl-world --example blend_recipe -- 40 5
cargo test --locked -p forl-world --test blend_search --test blend_settlement
```

Arguments are maximum estimated viscosity in cSt and candidate budget. The
synthetic initial destination is 400 g containing 40 g sulfur, characterized at
380 cSt. An actual 600 g sulfur-free source is characterized at 10 cSt. The
supplied sulfur limit is 5% by mass, and the source grid is 0/6 through 6/6.

Independent integer and Refutas calculations give these expectations:

| Conditions | Selected actual clean draw | Final stock | Estimated viscosity |
|---|---:|---:|---:|
| 40 cSt ceiling, 7 candidates | 500.000004 g | 900.000004 g | 34.8553735141 cSt |
| 32 cSt ceiling, 7 candidates | 600 g | 1000 g | 30.1214171889 cSt |
| 40 cSt ceiling, budget 5 | No feasible point examined; search incomplete | Unchanged | Unchanged |

The seemingly sufficient 2/3 draw carries 33,333,333 integer carbon micromoles,
or 399.999996 g. Its 40 g sulfur in 799.999996 g is above 5%, so the native exact
quality check refuses it. The next fraction draws 41,666,667 carbon micromoles,
or 500.000004 g. A 100 g source heel or a 900 g destination capacity also refuses
that point: the same four-microgram grain matters at those physical limits.

## Scope and validation

The module is an E-layer operational development explorer. It is not the Slate
LP/NLP backend, a `PlanCertificate`, a global pooling bound, an actor-visible
planner model, a monetary valuation, a laboratory method or a release decision.
It makes no new data-availability or information-firewall claim. The exact
quality and nonlinear-property owners remain in `forl-stream`/`forl-tankage`.

Thirteen regressions cover actual-grain selection, physical limits, nonlinear
grade changes, atom and coverage behavior, canonical ties, penalties, budget
status, zero stock and zero draws, stale execution, evidence/model changes and
checked cardinality/score failures. Source/API review, Rust syntax parsing and
independent arithmetic checks were performed. Seven accepted-world regressions
also cover independent atom closure with nonzero process holdup, exact coverage
changes, unchanged sequence/energy state, stale head after an operating-mode
change, intervening cargo, changed specifications and model grades, pinned
physical contexts, retained profiles and subsequent logistics/process history.
Native compilation and execution
remain pending on the repository's authorized RCH/DSR build route.
