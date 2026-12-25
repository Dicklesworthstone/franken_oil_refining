# Causal observation timelines

`forl-observe` implements the deterministic release and actor-projection slice
of BD-144 (plan §§9.6 and 24.4). The trusted runner supplies readings; the engine
does not invent sensor values, noise, truth access or qualified laboratory results.

## Inputs and dependencies

A timeline has one world, a start time and fixed channel definitions. Each
channel has the canonical access class and either unlimited freshness or an
inclusive maximum age in nanoseconds. Readings carry an exact rational value,
an estimated flag, a logical sample/revision key and the original quad-temporal
stamp. Keys are caller-supplied identities, never hashes of unreleased values.

Separately admitted schedule notices identify an audience, publication and
recording time, and an optional expected release. Pending state requires such
a visible notice. It is never inferred from a private observation buffer.

Dependencies are the implemented subset of the existing registry declaration:
`forl-claim`, `forl-clock` and `forl-gym-contract`. Canonical K/S0 definitions
cross the gym contract's reexports; no alternative time or value type is created.

## Release and immutable history

The initial boundary is unsealed. Queue initial inputs and explicitly call
`advance_to` before reading. Advancing is monotonic and seals that instant;
subsequent inputs must have a recording time strictly after the sealed cursor.
Previously accepted actor transcripts therefore cannot change on later ingestion.

The runner collects at Class 4, publishes and seals at Class 5, then reads for
Class-8 wakes. Reading never advances the timeline or releases buffered data.
A query must belong to this world and fall between the start and sealed cursor.
An observation must satisfy both its availability and recording cutoffs.

Selection filters eligibility before choosing the freshest collected/valid
sample and its highest eligible revision. A late correction to an older sample
does not supersede a newer sample. Revisions keep the physical sample identity;
availability and recording times cannot decrease with revision, regardless of
ingestion order. Duplicate keys and invalid revision chains refuse admission.

## Actor boundary

`observe` returns an owned K-layer `ActorSnapshot`. Only actor-accessible and
matching seat-restricted channels appear. Critic, evaluation and auditor
channels remain absent. Direct absent and forbidden channel reads share refusal
703. The trusted caller authenticates the seat; a `SeatId` string is not proof.

Unknown output contains only public world/query metadata. Pending output uses
only the independently visible notice's publication, recording and optional
expected time. Hidden sample timing, keys, values, queue length and private
checkpoint identity never enter an actor projection. Twin private histories
with the same public information must produce identical actor bytes.

A still-eligible older reading remains Known or Stale while a newer reading is
pending. Freshness uses exact age since collection (or valid start when collection
is absent), with the maximum-age boundary inclusive. Full signed simulation-time
differences are checked without overflow before conversion to unsigned age.

Each visible reading includes a citation to its exact immutable key and digest.
`check_citation` applies the same access and temporal law. Missing, future and
tampered records share an unavailable-observation result; a citation never grants
access. Cross-world queries retain canonical refusal 109 `as_of_cross_world`.

## Determinism and isolation

Exact integers/rationals and ordered maps give C0 behavior: what a seat reads does
not depend on the order in which records arrived. The evaluator-only digest does
since v2 of the channel state, because each channel digests a record once, on top of
all before it. Snapshot encodings are provisional content bindings, not frozen
durable schemas, signatures or qualified evidence. The evaluator-only digest
binds all hidden state for trusted rollback/checkpoint identity and must never
be exposed as an actor transcript. Timeline, record and notice deliberately
implement neither Debug nor serialization. Cloning isolates their state: what one
clone receives never shows in another, though they share the records they have in
common. Each channel keeps its own part of the evaluator digest and renews it on
every arrival, at a cost that does not grow with the number of its records.

## Scope and verification

Regression sources cover both cutoffs, the exact release instant and +1 ns,
private-history noninterference, notices, access, correction order, immutable
history, citations, freshness, clone isolation and refusal identity. Compile-fail
doctests guard against adding Debug to the private buffer types.

The native tests run in the workspace suite. Commands for an authorized
RCH/DSR runner are:

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo check -j 1 --workspace --all-targets --locked
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-observe
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --test scheduled_observations
```

BD-144 and BD-149.2 remain open. This slice does not implement instrument noise,
laboratory method qualification, truth capabilities, a sealed PlantWorld,
move-bearing ActorPort, durable logs or capability-gate receipts.

## What a digest binds (RC-28)

A timeline's digest binds every channel with its readers and its freshness, every record with its source, its times, its value and its quality, what was
released to whom, and the time. `tests/rc_28_binding.rs` changes one fact at a time in forty random plans and asks for another digest each time. The functions that write a digest take their
record apart completely, so a new field does not compile until somebody has decided about it.

Left out on purpose: the index by freshness. It holds the same records in another order.

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "admission", paths = ["src/error.rs", "src/record.rs"] },
  { name = "timeline", paths = ["src/timeline.rs"] },
]
```
