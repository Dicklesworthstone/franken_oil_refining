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

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "measured_assay", paths = ["src/revision.rs", "src/cut.rs"] },
]
```
