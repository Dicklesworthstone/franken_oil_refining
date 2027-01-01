# `forl-gym-contract` contract

Layer K (tier K1, pure kernel), codename Shakedown. First slice scheduled at M1 (§34.5, §34.7, §24.4, §35.3–§35.7,
§10.4, §37.6, §60.3; BD-140, FE-05).

## Charter

The single home of the actor contract between the trusted world and untrusted agents: the `WorldRunner`, `ActorPort`
and `SeatAgent` traits; the actor-visible `ChannelValue`; the bounded standing-order language `StandingOrder(PolicyIr)`
and its admission; the `BatteryManifest` and its identity keys (`DesignId` without seed commitments, `BatteryId =
H(DesignId ‖ commitments)`); and the gym types (seats, moves, cards, authority, wakes, handoffs, fixed slots, the
decision-service model and the reserved coordination slot). `PolicyIr` is defined only here (INV-OWN-05).

## Inputs

Canonical values only: manifests, seat specs, orders and the seat's declared channel domains. No clock, RNG or IO.

## Outputs

- `DesignId` (forl-types' token, written `b3:<hex>` of the design digest) and `BatteryId`, both C0.
- `admit`: an `AdmittedOrder` with the registry's critical triggers attached, or an `AdmissionError`.
- `MoveBatch::new`: a batch of 1..=`max_moves_per_wake` moves, or a `BatchError`.
- `OrderBook`: idempotent receipt application and the book's digest. Since `forl.gym.order_book.v2` the digest also binds the
  order in which the receipts were applied, and neither it nor a copy of the book costs more with every receipt.
- Canonical bytes (`canon::Canon`) for every type; each record writes its type name and field names, so a reordered
  field changes every digest over it.

- `KnowledgeRef`, `ModelRef` and `DualRange`, which forl-unitops' `ConstraintPassport` holds (§42.4). A degenerate dual range
  with two equal ends cannot be made.

## Refusals

This crate raises none; the registered raisers map its typed errors:

- `AdmissionError::NoExpiry` and `NoEscalationTrigger`: 711 `standing_order_without_trigger_or_expiry` (forl-gym; the
  payload names each absent trigger and its reason `unsatisfiable`, `range_undeclared` or `undecidable`).
- The other `AdmissionError`s, `OpError` (Replace or Revoke of an order the seat does not own, unknown or duplicate
  ids) and `BatchError::Empty`: 702 `move_precheck_failed`.
- `BatchError::OverCap`: 702 subcase `move_batch_over_cap` (exit 2).
- The traits document 510 (lookahead), 703 (read outside the access class) and 709 (battery mutated); the runner
  raises them.

## Invariants

- `#![forbid(unsafe_code)]`; Cx-free: no clock, RNG, IO or `asupersync`.
- FORL dependencies are exactly `forl-types`, `forl-qty`, `forl-claim` (§60.3); `forl-registry` is a dev-dependency
  for the test fixtures only. No `forl-truth` or E-layer edge.
- `KnowledgeState`, `ActionCondition` and `ForecastRegistrationId` are forl-claim's; `SeatId`, `SeatScope`, `AccessClass`, `ClockDecl`, `SimTimeNs` and `DesignId` are
  forl-types'. None is re-declared here.
- `DesignId` never depends on a commitment; `BatteryId` changes with each commitment; a change to prices, mark
  policy, casts, emulator pin, scenario or the study declaration changes both (INV-GYM-07). An empty coordination slot
  is not written, so it never moves `DesignId`.
- `StreamKey` is a `WorldIndex` of forl-types, a seed block and a season; its canonical bytes are what forl-runtime's seed tree
  makes a stream of (§34.5, BD-141).
- Block keys and stream keys derive from a `DesignId` only (DR-I-K2); the identity order is fixed by the constructors' signatures.
- Admission: ≤ 64 rules, ≤ 8 comparisons per guard, cost within `cost_bound`, guards read only declared inputs,
  mandatory expiry and author escalation trigger; the registry's critical triggers are attached whatever the author
  wrote and never stand in for the author's trigger. Satisfiability is decided exactly (rational Fourier–Motzkin over
  declared ranges) and fails closed.
- Guard evaluation: `Pending`, `Unknown` and `Redacted` inputs make a guard false; `Stale` is read only within the
  channel's declared age.
- `eval_guard_checked` distinguishes an ordinary false comparison from unavailable inputs, expired/undeclared
  stale evidence and arithmetic failure. A standing-order interpreter uses those errors to choose checked fallback,
  preventing an undecidable rule from silently falling through to a later action. The existing boolean `eval_guard`
  preserves its false-on-error behavior. Six regression sources exercise exact comparisons, missing evidence,
  inclusive freshness, overflow and declared short-circuit order.
- The M1 manifest writes `L ≡ 0` explicitly; an omitted or non-zero latency fails `validate_m1`.
- `observation_types` reexports the existing K/S0 time, value and access definitions through the declared
  observation dependency edge. It contains no generation logic, hidden samples or mutable release state.
- `ActorSnapshot` is an owned projection of visible channels and exact immutable `ObservationCitation`s.
  Its provisional encoding and digest bind the visible values, seat, world and both query cutoffs. They confer
  no authenticity, read authority or evidence qualification; the trusted producer enforces those checks.
  It never changes: copies share its rows, and its bytes and digest are made once and remembered. Builds with
  debug assertions make them again at each call and stop on a difference.
- `FrozenObservationPages` partitions one already projected snapshot into complete channel/value/citation rows.
  Every provisional page envelope, including its supplied logical wake binding and continuation metadata,
  fits the immutable declared payload cap (at most 4096 bytes). Construction bounds channel and page counts;
  an oversized row fails explicitly. Continuations copy only a precomputed page and never consult a live
  timeline. The trusted host must authenticate the seat and current issued wake before every cursor lookup.
  These are pages of a full frozen projection, not a claim to compute changes since a preceding wake.

## A hazard law as data, and what can be identified

- `HazardLawDecl` (§25.6) says how a failure process draws: its kind, its numbers and the time that they are for, what a repair does to the clock, and which time
  counts as exposure. Only `new` makes one, and it refuses numbers that are no rate, no table or no chance, and a kind that they do not fit. `LawRef` is its digest.
  How a path is weighed stands in §25.6 and belongs to whoever weighs it.
- `IdentCert` (§24.7) says for one world which differences from the planner the agent's channels show, and when. The trusted side computes it. `check` refuses one
  that contradicts itself: local identification without full rank or with a pair that moves together more than 0.80, global identification while two values still
  look the same, a test that was not delivered whole.
- `IdentCert::teaches` says whether an agent may claim to have learned a parameter: its difference shows within the horizon, and every run of one design is done.
  `recovers` says whether anybody may claim the value itself. Full local rank is not enough for that (FX-EDR-09).

## Determinism

C0: canonical bytes and BLAKE3 digests, exact rationals, sorted maps and sets. A hazard law and a certificate hold floats that others computed (C1). Their bytes
are the floats' own, with one zero and one NaN.

## Budget

`registries/loc_budget.toml`: 6.5 kLOC planned (inside §60.3's 5–8 kLOC range), ceiling 7.475 kLOC; by phase M1 5.2,
M2 1.3.

## What a digest binds (RC-28)

The digest of an order book binds every standing order with its rule, its counters, its limits and its times, the order in which they came, and what was
withdrawn. `tests/rc_28_binding.rs` changes one fact at a time in forty random plans and asks for another digest each time. The functions that write a digest take their
record apart completely, so a new field does not compile until somebody has decided about it.

The records that the macro `record!` declares need no such list: the macro writes the fields and the digest from the same lines.

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "encoding", paths = ["src/canon.rs"] },
  { name = "contract", paths = ["src/contract.rs", "src/gym.rs", "src/observation_types.rs", "src/observations.rs", "src/observations/**/*.rs"] },
  { name = "identity", paths = ["src/battery.rs"] },
  { name = "admission", paths = ["src/policy.rs", "src/feasible.rs"] },
  { name = "world_facts", paths = ["src/hazard.rs", "src/ident.rs"] },
]
```
