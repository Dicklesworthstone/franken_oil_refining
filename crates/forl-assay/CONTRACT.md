# Measured atmospheric-equivalent assays

`AssayRevision` admits absolute cumulative C, H, S, N, O, Ni and V in µmol,
ash in µg and organic chlorine in nmol at integral atmospheric-equivalent
TBP temperatures. The first reading is zero and all nine accounts are
nondecreasing. The measured endpoint may precede the end of the basis. An
optional independently measured open-ended residue carries additional accounts.
Summed sample totals must fit the physical stream's nonnegative i64 domain.
Each revision identifies its grade, batch or composite, method revision,
sampling, custody, source, rights declaration, evidence lane and temporal stamp.
Its digest covers all these fields and the sorted readings. The underlying
S0 stamp codec retains the actual collection, availability and recording times.

`AssayBook::select` resolves a named grade and batch with a valid instant and
both availability and ledger cutoffs. The latest visible release wins, with
recording time breaking release-time ties. Equally ranked conflicting revisions
refuse. Missing evidence returns the 212 assay remedy. Bare grades fail the
existing grade-token parser. Physical cutting checks both cutoffs and the half-open validity window again.
`cut_as_of` uses decision time as the physical instant. For retrospective work,
`cut_at` accepts a distinct physical instant and records it in the projection
identity. Reference-only material refuses transformation. The upstream source owner verifies the scope
of a supplied use grant. Synthetic inputs carry the synthetic-truth lane.

`cut_as_of` linearly interpolates each measured cumulative account within each
source interval. It passes equal integer weights for the 1 °C children to the
injected `ExactApportioner`. Every accepted allocation has the requested number
of nonnegative grains and exactly reconstructs its source total. Exact summation
restricts these children onto the 5 °C layout. A separate endpoint-tagged
pseudocomponent after the original roster carries the whole measured residue.
The digest includes the selected revision, layouts, cutoffs, fine allocations
and emitted rows. Inputs and output rows use strict integer C0 semantics.
No evaporation fit, inferred tail, REM completion, lot variability model or
durable schema is part of this measured-input path. BD-105 remains open.

## Whole-oil compatibility

`compat::WieheScreen` takes declared, evidence-identified whole-oil point
values in milli-SBN and milli-IN, plus the density in fg per ideal µL at 60°F.
For each grade revision it converts actual fg to a reduced rational ideal
volume in µL. Heel and ingress share an exact arithmetic scale derived from
their reduced denominators. Even sub-µL parcels remain present. Missing cards
and overflow of the checked u128 scale or weighted totals return typed errors.
Same-grade mass is summed before conversion. Reported amounts and margins
expose their reduced numerator and denominator.

A receipt compares `Σ(SBN × ideal volume)` to `max(IN) × total ideal volume`
using integer arithmetic. The screen includes every positive identified grade
throughout ingress. Its conservative presence rule requires fully resolved
origins. The caller specifies a safety factor in thousandths and can distinguish
a marginal path from an incompatible one. An all-zero IN roster with positive
SBN has an explicit threshold-free margin.

Under uniform mixing at fixed relative ingress rates, the difference between
the weighted SBN sum and the IN threshold is affine in the fraction of the
cargo admitted. Its zero gives the exact entry or exit fraction of an
incompatible region. `assess_fill` returns this span, the opening and closing
mixtures and the worst verdict. It treats equality at a real fill point as
incompatible, and distinguishes an approached limiting value from a crossed
threshold. `admit_fill` accepts only paths clearing the declared margin and
retains the assessment on refusal. Separate chronological receipts use separate
paths. Simultaneous parcel order does not affect the result.

In the §20.3 synthetic example, loading the same heavy cargo into a light
heel first exposes 7.5 volume units, or 82.5 after the light cargo arrives.
This screen measures incompatible ingress. Deposited mass, residence-time
kinetics, calibrated real-crude predictions, cracked-residue overrides and
residual-card threshold reasoning require separate models. Native validation
requires the authorized RCH/DSR hosts:

    cargo test --locked -p forl-assay --test compat
    cargo run --locked -p forl-unitops --example screened_crude

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "compatibility", paths = ["src/compat.rs"] },
  { name = "measured_assay", paths = ["src/revision.rs", "src/cut.rs"] },
]
```
