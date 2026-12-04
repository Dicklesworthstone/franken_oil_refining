# forl-emissions

This is the physical-accounting development slice of BD-121 and §19.6. It
projects converged, already-integrated final-outlet inventories into exact
per-source emissions. It does not close BD-121 or qualify a regulatory method,
an emissions gate, a permit decision or a production C0 schema.

## Inputs and ownership

`AttributionPlan::new` takes the validated network's structural digest and a
complete declared routing list. Each `OutletId` has exactly one disposition:
`Air(SourceRef)`, `Internal(next_outlet)` or `NonAir`. Internal ownership paths
must terminate. Missing destinations, cycles, duplicated outlet keys, a source
whose unit differs from its final outlet, and conflicting owners of one stack
key fail with typed errors. Multiple upstream outlets may converge on the same
stack; they do not acquire additional physical records. Explicit split outlets
must have distinct keys. A route's final owner is available through `source_for`.

A terminal-boundary plan may declare every external product as either `Air` or
`NonAir` without naming internal streams. This is appropriate when an upstream
stream branches to more than one final stack: never assign that unsplit stream
arbitrarily to one owner. `Internal` paths are optional and apply only where
there is a genuinely unique final destination. The source of the final outlet
owns its emissions; upstream atom lineage is a separate, unimplemented concern.

The composer is responsible for supplying these routes from its actual validated
graph. A caller-supplied digest does not authenticate that relationship.
This crate neither imports `forl-flowsheet` nor executes chemistry on a route.
Its dependencies are `forl-stream` and S0 `forl-types`; the unimplemented
claim and regulatory-method paths do not introduce unused dependencies.

`PhysicalEmissions::evaluate` takes the plan, component layout, atomic weights,
an integer accounting timestamp and a map of final air inventories. The map
must contain exactly all declared final air outlets. An internal transfer,
non-air product or undeclared outlet supplied as an emission fails. A missing
final outlet also fails, even if the caller expects it to be empty: zero flow
is an explicit empty inventory, not an absent observation.

## Exact molecular and element accounting

The physical projection recognizes CO2, CO, CH4, SO2 and H2S only in defined
species with those exact molecular formulas. These five small formulas uniquely
identify their molecules. Tokens do not override the formula, and an attributed
lump is never treated as a molecule. Multiple component slots with the same
formula are summed. Signed sub-micromole carries enter the exact nanomole amount.

Each molecular mass is obtained through `forl-stream`'s element projection and
the caller's `AtomicWeights::mass_fg`, in `i128` femtograms. No atomic weight,
regulatory factor, combustion efficiency or carbon-to-CO2 shortcut is embedded
here. In particular, 1 kmol CO plus 1 kmol CO2 gives 44.01 kg CO2 with the
illustrative fixture weights, not 88.02 kg. Unburned H2S and attributed sulfur
remain sulfur without becoming SO2. Separate trace accounts are excluded from
the mass of each molecule.

`SourceEmissions::elements` includes every emitted atom and ash account. The
explicit `unreported_elements` and `unreported_mass_fg` contain everything not
covered by the five molecular records: water, inert gas, traces, uncharacterized
hydrocarbons, solids and other chemical forms. These accounts remain in source
and site totals. The complete element boundary can therefore be checked
independently against the site's to-air ledger without claiming every emitted
carbon or sulfur atom is CO2 or SO2. An unreported account is not zero emissions
and not a permit-compliance result.

The composition caller must compare these complete element totals independently
with its audited site boundary. A physical emission projection alone cannot
prove upstream reactor conservation or the truth of supplied card data.

## Time windows and rounding

Each `PhysicalEmissions` contains amounts already integrated by its producer,
assigned to one `SimTimeNs` accounting timestamp. These are not rates.
`EmissionWindow::integrate(start, end, observations)` sums selected amounts over
the half-open timestamp window `[start, end)`. A step at `end` belongs to the
next window. It does not interpolate rates or allocate a physical interval
straddling a boundary; the producer must align accounting entries to the desired
windows.

Selected observations are canonicalized by timestamp. Duplicate selected
timestamps fail rather than double count a step. A changed graph, routing,
layout or actual atomic-weight table also fails; partition such queries at the
context change. Flare and SRU totals remain distinct sources. Sums use checked
`i128` arithmetic. Whole-gram rounding is optional, nearest with ties to even,
and occurs once from the requested aggregate. Exact threshold comparison uses
`mass_fg`; no per-step gram rounding enters a sum.

## Complete physical periods

`EmissionInterval::new(start, end, physical, execution)` binds a physical
projection to its actual half-open accounting interval and the composer's
converged execution receipt. Bounds must be increasing, and the physical
projection's accounting timestamp must equal the interval's opening boundary.
The amount is already integrated over that interval; its duration is never
multiplied into the amount. The supplied execution digest and interval are
provenance declarations, not authentication of the producing simulation.

`EmissionPeriod::integrate(start, end, intervals)` requires complete contiguous
coverage of the requested period. Missing time returns `PeriodError::Gap`,
including an empty input. An explicitly empty physical inventory over a
declared interval is valid zero flow. Duplicate or overlapping intervals fail.
A step straddling either requested boundary returns `PartialInterval`; its
within-step distribution is unknown, so the caller must refine the physical
step instead of proportionally allocating its mass.

Intervals ending at the requested start or starting at its end are excluded.
An interval ending exactly at period close belongs to that closing period;
immediate termination at the boundary needs no next-period entry. Nonuniform
step durations are valid. The integration orders intervals canonically, checks
the same graph/routes/layout/weight identities as `EmissionWindow`, and reuses
its checked element and femtogram sums. Source attribution, unreported atoms,
and ties-even rounding are preserved. The period digest also binds each
interval and execution receipt, exposed in chronological order by
`interval_digests`.

`EmissionWindow` remains the accounting-timestamp query described above and
does not assert temporal completeness. Callers needing a complete physical
period use `EmissionPeriod`; neither type is a regulatory compliance verdict.
The ten added regressions in `tests/bd_121/periods.rs` cover missing time, explicit
zero flow, overlap, partial steps, adjacent closes, nonuniform durations,
provenance, context changes and arithmetic overflow. Run them on an authorized
RCH worker or DSR build host:

```sh
cargo test --locked -p forl-emissions --test bd_121 periods
```

## Identity and validation scope

Private result fields prevent mutation of a receipt's inputs or sums. Digests
bind the physical graph, complete canonical routes, actual layout, actual
atomic-weight values and their edition, timestamp and every final air inventory.
Window digests bind their boundaries and every selected physical receipt in
canonical order. No clock, RNG, IO, runtime context, floating-point arithmetic
or new third-party dependency is used.

The integer computation targets C0 determinism; cross-ISA execution is not
qualified by this implementation. Stack identities use the existing validated
`ReferenceKind` token pending dedicated S0 `StackId`. The reported lane,
`RuleEdition` methods, `ReportingGap`, production writes and freeze checks remain
outside this physical-only API. No durable-output permission is granted.

`tests/bd_121.rs` contains independent mixed-CO/CO2 and partial-sulfur answers,
signed carries and trace separation, distinct same-formula slots, internal
transfer attribution, planted duplicate/cyclic/missing routes, input coverage,
exact window thresholds, subgram accumulation, ties-even rounding, context
changes, receipt identities and checked-overflow cases. Run on an authorized
RCH worker or DSR build host:

```sh
cargo test --locked -p forl-emissions --test bd_121
```

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "emissions", paths = ["src/period.rs", "src/physical.rs", "src/routes.rs", "src/window.rs"] },
]
```
