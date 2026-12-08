# Operational interval settlement

This crate implements a bounded physical integration slice of BD-149.2
(for plan §25.3), joining exact tank stocks to an admitted flowsheet sequence.
It is a reusable pure transaction over caller-supplied operating intervals.
Physical boundary transactions also admit replenishment, transfers and lifts at
the accepted process cursor, without rebuilding or mutably exposing the world.

## Save, restore and compare native continuations

`OperationalSimulation::snapshot` captures an accepted native simulation as
an opaque, owned `OperationalSnapshot`. The saved state includes exact tank and
process inventories, physical-period accounting, capacity/residual allowances,
the full driver, event payloads, consumed event ids, the same-tick execution
frontier, clocks and both physical and scheduling history. Drivers retain their
owned observation timelines, pending decisions, standing orders, carrier stock
and declared RNG cursors through the existing clone-isolation contract.

`restore` accepts only a snapshot with the same admitted genesis lineage and
validates the cloned composite commitment before changing the destination.
Different opening state, driver configuration, queued events or clock schedules
produce a different lineage. Two independently constructed simulations with
identical admitted inputs intentionally share that lineage. Accepted later mode
or envelope changes can be rolled back to an older snapshot in that lineage.
The original history head is restored, so replaying the same continuation can
reproduce the same receipts without inserting a fictitious reversal event.

Both the simulator and the saved snapshot can `fork` an independently
executable continuation. Forking from a saved snapshot does not require keeping
the original simulator alive; immutable model references still retain their
declared Rust lifetime. Branches preserve their physical accounting baselines,
remaining inventories and cumulative allowances. The caller-owned work meter
is outside the checkpoint, so restore and fork never refund already spent work.
A new external allowance is an explicit evaluator decision.

Snapshots have no `Debug` or serialization implementation and expose only
evaluator metadata/commitments, never their driver, queue or physical contents.
They must remain on the trusted side. Digest validation detects a clone whose
control state changes; it cannot make arbitrary shared mutable cells safe.
The existing driver/event clone-isolation and complete-digest contracts still
apply. This is an in-memory development capability, not durable recovery, a
sealed ActorPort, a scored CRN fork, or a closed BD-149.2/BD-283 gate.

`examples/checkpoint_dispatch.rs` compares two continuations from one
hour of actual native production. The supplied synthetic fixture expects
1028 g of product in the reference branch and 1026 g after changing operating
mode in the alternative, while the parent remains at hour 1. It then restores
and replays the reference, comparing state and receipt identities and showing
that the work meter remains charged. Regression sources also cover delayed
observation restoration, finite FIFO arrivals and period accounting, consumed
event identities/frontiers, foreign lineage rejection and invalid cloning.

Native compilation and execution have not been run for this change; the
following checks require the authorized RCH/DSR host:

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo check -j 1 --workspace --all-targets --locked
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --test checkpoint
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --doc
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example checkpoint_dispatch
```

## Finite linefill arrivals through native receiving

`OperationalState::settle_linefill_arrivals` connects a finite
`forl-tankage::linefill::LinefillPosition` to actual receiving tanks. Requests
name the expected world and carrier heads, one accepted process time, and an
ordered list of delivery identities, destination tanks, expected FIFO fronts
and exact draw fractions. The source supplies the actual grade, segregation,
material and origins; the request cannot substitute a newly constructed cargo.

The adapter stages both states. It withdraws each requested front in order,
independently audits opening carrier stock = closing carrier stock + actual
discharged parcels, then submits those same parcels to one native
`settle_boundary` transaction. Multiple parcels into a tank share its existing
n-ary receive law and one quality-generation change. Tank capacity, service,
availability, segregation, origin policy and stale-release semantics remain
owned by native tankage. A missing or ineligible front, source replay, failed
allocation, either material audit or any destination refusal publishes neither
state. An old carrier receipt cannot create a second plant import.

The composite receipt binds the ordered delivery request, concrete graph and
material basis, carrier state and receipt heads, actual parcel identities and
contents, complete material/origin allocation proof digests, carrier closure
and native plant boundary receipt. Carrier inventory is outside the plant's
period baseline, so arrivals are imports to that baseline. Independent carrier
closure does not turn the plant ledger into whole-company inventory accounting.

An operational driver owns the line as ordinary cloned state, binds its full
digest and receipt head, and retains the composite arrival evidence. It returns
the native result as `OperationalEffect::Logistics`. The existing scheduler
therefore also rolls back carrier depletion if any later event, event limit or
work limit rejects the same tentative boundary. Accepted earlier boundaries
and charged attempted work retain their ordinary semantics.

`examples/linefill_dispatch.rs` supplies two tracked feed batches once. Its
explicit synthetic material-interface card cuts one tenth of each adjoining
batch, yielding A / transmix / B. Three Class-3 arrivals deliver those finite
lots at hours 1, 2 and 3. The six-hour flow fixture combines them with the
four-hour opening feed supply and closes the actual plant import ledger. Other
modes attempt a fourth cargo from the empty line, place the receiving tank out
of service before delivery, or fail a later event after transmix delivery was
staged. Source tests compare full physical, source, queue, clock, accounting and
driver checkpoints at these refusals, as well as actual trace/origin closure,
partial fronts, replay, same-tank batches and event permutation.

These are source-reviewed development fixtures; native compilation and test
execution remain pending on an authorized RCH/DSR host:

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-tankage --test linefill
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --test scheduled_linefill
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example linefill_dispatch -- flow
```

The example reports `lane=synthetic gate_eligible=false`. Eligibility and
interface shares are explicit inputs; no hydraulic or calibrated transit law,
BBL60 conversion, nomination economics, compatibility approval, custody/title,
authority or durable carrier ingestion is inferred. BD-123.3 remains open.

## Native standing orders over released observations

`orders::NativeOrderRuntime` is an in-memory execution adapter for a bounded
subset of BD-161. It uses the canonical K-layer `StandingOrder`, `PolicyIr`,
`admit` and `OrderBook`; raw install/replace operations must pass admission before
entering the book. A frozen trusted catalog binds each scope to allowed seats,
visible channel domains, exact permitted actions, an envelope, a fallback,
a reference action and mandatory critical guards. Scope actuator sets are
disjoint. The host authenticates seats and supplies the action adapter and
explicit execution ticks; this adapter does not infer authority or a cadence.

Install, atomic replacement and revocation execute at Class 9 in the declared
role/seat/move order. A failed replacement preserves the current order. Each
accepted installation requires a fresh lifetime order id, including after
expiry or revocation, so canonical order-book replay cannot alias a new order.
Counters and unsupported author-trigger forms refuse explicitly. The supported
trigger subset is `MarketBand`, own-order `OrderExpiring` and own-order
`OrderFallbackFired`; canonical expiry and escalation admission remains required.

Expiry invalidates the order at Class 1 without reading an unsealed observation
boundary, then schedules a checked Class-7 fallback. The old rule cannot execute
at its expiry time. Renewal notices are scheduled at `expires - renew_lead_ns`,
or emitted at installation when that point has already arrived. Replacement
makes queued lifecycle events for the superseded order harmless. Explicit
Class-7 ticks and generated expiry fallback events coalesce to one automatic
action per scope and time. Revocation may apply its checked fallback at Class 9
after that time's automatic execution.

At execution, the observation cursor must equal the settled physical time.
Rules read an actual owner-filtered snapshot with both cutoffs fixed to that
time. `eval_guard_checked` distinguishes a normal false comparison from missing,
Pending, Unknown, Redacted, disallowed Stale and indeterminate arithmetic.
Normal false advances to the next rule; an evaluation failure selects fallback.
The first matching rule wins. Declared evaluation allowance exhaustion also
selects fallback, while the shared work meter remains charged and a global stop
propagates to the native scheduler. Mandatory critical guards are retained
alongside author escalation triggers.

Every rule, fallback and reference action passes the same trusted adapter's
current checks. An ordinary refusal discards that attempt's cloned native and
adapter state. A refused fallback is never applied: the runtime attempts the
declared checked reference action, blocks the scope and retains an owner notice.
Notice acknowledgement and later ordinary ticks do not clear that block;
blocked ticks hold only the checked reference action. A fresh admitted owner
replacement, or owner installation after the old order is inactive, resolves the
old block and binds the new policy. Its next action still requires current
physical checks. Owner revocation can explicitly retry the retained pending
fallback, including after expiry, and clears the block only when that check
succeeds. At most one accepted native effect is returned for an event, and the
existing receipt validator must confirm its actual state/history transition.
A fatal adapter error, invalid
effect, global work stop or full notice/receipt capacity discards the candidate.
No notice is silently dropped to make a candidate fit.

The runtime, native state and action adapter are staged as isolated owned clones
and commit together. The outer scheduler can still discard the whole boundary
after a later failure. Event replay returns an acknowledgement without applying
an action twice; a later explicit occurrence can execute again. Public outcomes
bind the owner's request without exposing physical, snapshot or other-seat
policy commitments. Owner notice ids contain logical occurrence metadata only.
Keep `evaluator_digest` in the trusted driver checkpoint, never in actor output.

Direct regression sources cover canonical admission, first-match evaluation,
stale and arithmetic failures, ownership, atomic replacement, recurring
occurrences, exact expiry, checked fallback/reference actions, retained notices,
clone isolation and private-policy isolation. Native compilation and execution
remain unrun pending an authorized RCH/DSR host:

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo check -j 1 --workspace --all-targets --locked
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-gym-contract --test checked_guards
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --test order_runtime
```

This does not complete BD-161, production gym authority, durable
`ObligationQueue`, mandatory-wake delivery/deadlines, wake budgets, policy
compilation or scored seasons. These in-memory notices are not durable delivery
receipts and do not establish a qualification gate. Full gym integration remains
separate from this native development adapter.

`ordered_dispatch` connects this runtime to the actual native product-tank
availability transaction. The initial Class-8 wake queues one Class-9
installation. Class-7 ticks then act before later wakes, using the same owned
observation timeline and cloneable native driver. At one hour the sample is
Pending and the checked fallback keeps receiving. The intended two-hour witness
is a released 514 g sample exceeding the synthetic 500 g rule threshold, while
live stock is 1028 g. The accepted native outage prevents the next receipt of
product. No new actor operation is submitted to make that automatic change.

The `late` and `hidden` modes use Pending and Unknown data respectively. `expires`
invalidates the rule at the exact two-hour release boundary and coalesces the
generated fallback with the explicit tick. `fallback-infeasible` declares a
1000 g receiving limit: the native adapter refuses continued receiving at the
current 1028 g stock, checks the reference outage instead, and retains an owner
notice and blocked scope. The policy never receives that live inventory value;
the trusted physical precheck enforces the envelope.

Ten integration regression sources cover automatic timing, renewal/expiry,
replacement/revocation, evaluation allowance, fallback/reference checks,
insertion-order invariance, and complete native/observation/order/output rollback
after fatal mutation, global work exhaustion or an event cap. Output is emitted
only after an accepted boundary, remains synthetic and `gate_eligible=false`,
and carries no evaluator hashes. These are source-reviewed expectations; native
execution remains unrun:

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example ordered_dispatch -- on-time
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example ordered_dispatch -- expires
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example ordered_dispatch -- fallback-infeasible
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --test scheduled_orders
```

## Decisions bound to delivered observations

`decisions::DecisionCoordinator` connects trusted issued wakes to queued
Class-9 native actions. Each wake pins the authenticated seat, world, original
query and owned actor snapshot. A submitted snapshot digest is not accepted as
proof: the coordinator retains the actual issued context. Evidence must name
an exact citation delivered in that wake and pass the observation timeline's
checks at the original cutoffs, even when application occurs later.

The seat roster declares each role and maximum batch size. Empty, oversized,
duplicate and mismatched submissions refuse before any move is queued. Each
accepted batch creates one scheduled event per move, preserving its batch index
and the declared priority table's `(Role, SeatId, MoveId)` order. The trusted
adapter derives resource claims from the action; callers cannot bypass conflict
checks by supplying empty claims.

A successful native action reserves its claimed resources for that apply tick.
A later contender gets 702 `same_tick_conflict`, exit 6, identifying the winning
move and tick. Ordinary per-move refusals become committed control outcomes;
earlier accepted moves and their receipts remain. Each action runs on isolated
candidate physical and adapter state, so an adapter that mutates and then
normally refuses cannot leak that mutation or reserve a resource.

The existing native receipt validator checks each successful effect. Invalid
effects, fatal adapter failures and work exhaustion remain errors to the outer
scheduler and discard the whole tentative boundary. Attempted work stays
charged. Public outcomes contain decision identity and acceptance/refusal only;
physical effect and private checkpoint digests remain trusted evaluator data.
Public wake identifiers bind only world, seat and wake time. The exact snapshot
commitment stays private, so reporting a conflict cannot expose a hash of the
winning seat's private channels. Outcome digests bind the submitting actor's
command and citations without incorporating uncited private observations.

Direct regression sources exercise frozen evidence, unavailable and forged
citations, subsequent corrections, whole-batch admission, canonical conflicts,
request binding and private-channel isolation. Native checks remain unrun pending
an authorized RCH/DSR host:

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo check -j 1 --workspace --all-targets --locked
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --test decision_admission
```

This is a bounded in-process native action adapter. It does not implement the
complete `AgentMove` vocabulary, an authenticated RPC ActorPort, authority and
obligation services, stochastic decision latency, or scored season orchestration.
BD-149.2 and BD-159.2 remain open.

`decided_dispatch` closes the supplied-observation loop with an actual native
tank availability transition. Its pure policy sees a released 514 g sample and
compares it with an explicit synthetic 500 g threshold; it cannot see the live
1028 g inventory. The accepted outage blocks subsequent product receipt. A
second same-tank recovery loses the claim and leaves the outage in force.
Pending and Unknown readings produce explicit abstentions. No callback emits
output before the scheduler accepts the boundary.

Eight native integration regression sources cover the physical stop and losing
conflict, later release requiring a new wake, batch preflight, an adapter that
mutates and then normally refuses, fatal and work rollback after mutation,
event-budget retry and insertion-order invariance. Their actor output remains
synthetic and `gate_eligible=false`. Execution remains unrun:

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example decided_dispatch -- on-time
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --test scheduled_decisions
```

## Actor observations at accepted native boundaries

`observations::ObservationDriver` joins an owned `forl-observe` timeline to
the trusted native driver. `OperationalSimulation::observe` returns only the
K-layer actor snapshot; `observe_as_of` fixes both availability and recording
cutoffs to the requested historical decision time. The caller authenticates
the seat. These methods never expose native inventory references or the hidden
timeline and do not grant authority to act.

The observation cursor must match the accepted native time. A stop between
publications refuses actor reads until a Class-5 event explicitly seals the
current boundary. Reads have no release side effects. Future decisions refuse.
Class-4 collection must finish before publication and the subsequent Class-8
wake. The driver retains a deep, owned clone of readings, notices and release
state so native rejection discards the entire candidate boundary.

Actor snapshots include visible values, original stamps, public query metadata
and exact citations. The evaluator-only timeline digest belongs in the trusted
driver checkpoint, never the actor projection. A hidden queued result and an
absent result produce identical actor bytes unless the runner separately
publishes a notice. Pending derives solely from that visible notice.

The `observed_dispatch` example samples actual product stock after one hour
and releases the reading at two hours. Its declared synthetic witness is 514 g
at collection versus 1028 g at release; the released reading preserves 514 g
and the original sample stamp. A one-nanosecond delay is Pending only when its
schedule was disclosed. Output occurs after accepted boundaries, not inside
tentative callbacks, and remains `gate_eligible=false`.

Seven integration regression sources cover collection/publication/wake order,
private-history noninterference, full rollback and charged budget retry,
failure after a staged wake, stops awaiting publication, wrong-class collection
and insertion-order invariance. Native compilation and tests remain unrun
pending an authorized RCH/DSR host:

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo check -j 1 --workspace --all-targets --locked
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-observe
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --test scheduled_observations
```

This is supplied-reading integration, not sensor noise, method-qualified
laboratory generation, move admission, sealed PlantWorld, durable replay or a
scored gym. BD-144 and BD-149.2 remain open.

## Deterministic operational scheduling

`scheduling::OperationalSimulation` composes the native transactions with the
`forl-clock` queue. The next boundary is the minimum of the requested stop,
pending event time and the next explicitly admitted clock boundary. Civil
coverage is finite and missing coverage refuses. A stop is inclusive for events:
all events at that instant are processed after physics on the half-open interval
ending there. An already-due event uses no zero-length process settlement.

The scheduler stages a clone of the complete native world, driver and queue.
It settles exactly one native interval, validates its before/after states,
history, time and process-step increment, then applies the queued events in
canonical order. Each event must return a native logistics, operating-transition,
modeled quality-release, envelope-transition, tank-availability, physical-period close or blend
receipt matching the actual mutation, or an observation that leaves
both physical state and native history unchanged. Returned receipts retain
event keys, full scheduled-event digests and native effect digests so the
accepted boundary digest can be reconstructed after queue consumption.

A failure discards the complete tentative boundary, including its interval and
all earlier events at that same boundary. Earlier accepted boundaries remain
committed and are returned with the halt cause. The decision adapter represents
ordinary move refusals as successful control-only outcomes, preserving earlier
accepted moves; fatal errors still discard the tentative native boundary.
Boundary/event caps apply cumulatively over the entire advance call. Failed
work stays charged to the supplied meter. Same-time generated events must
follow the full acknowledged order; consumed logical identities remain reserved.

The driver is trusted. Its clone must isolate all mutable state, and event
payloads must contain no shared mutable/interior state. Callbacks perform no IO,
wall-clock sampling or external effects. The driver digest binds every control
and model parameter; event payload digests bind actual immutable payloads.
The generic scheduler cannot authenticate arbitrary callback code or enforce
deep-copy semantics for user-defined types. Native states are exposed read-only.

Clocks subdivide physical integration and are named in receipts; recurring
actions/wakes require explicit scheduled events, which may generate subsequent
occurrences. No default physics, calendar, rates or quantities are invented.
Each driver integrates actual quantities for [start,end), including event-shortened
intervals. The scheduled example uses `forl-clock::IntegralRate` with a fixed
anchor: independently querying or subdividing an interval cannot discard its
fractional count. The domain still owns units, material allocation and physical
admission. Simultaneous cargo/lifts must be batched into one native logistics
action to preserve the existing n-ary tank-fill law.

The scheduled_dispatch example and regression sources cover real native tank
and process transactions, mode changes, boundary timing, stock limits, budgets,
retry and truthful receipt binding. Additional generated-event cases exercise a
future mode change, full-key ordering rejection, consumed-ID replay, a bounded
same-tick loop and rejected physical mutations disguised as observations. Each
refusal preserves native state/history, control state and queue while retaining
attempted work charges. Its synthetic product witness is 1540 g generated, 771 g lifted and 769 g retained; the hold
variant refuses the 1028 g receiving stock against an 800 g capacity. Feed
quantity integration is exact. Its graph now carries a fixed-anchor heating
rate of 10,000,000 J/hour: the 1 h, 0.5 h, 0.5 h and 1 h intervals receive
10M, 5M, 5M and 10M J. The native sequence evaluates the same pinned rate over
each actual interval and retains the evaluated allowances in its receipt.
Event subdivision cannot mint additional utility capacity.

The default scheduled plant collects gas in one chamber and holds the previously
sealed batch in a second chamber. A dedicated fixed clock registers every
sealing edge, including a supplied phase different from the hourly ops clock.
An edge discharges the previous sealed stock and seals the newly collected batch.
Observations and stops between edges only accumulate incoming stock. Both chamber
inventories and their stored internal energy are part of the process checkpoint.
The native accumulator rejects a caller interval that skips a sealing edge.
The regression compares the exact exported material and flow enthalpy of a
common sealed batch, with and without an intervening observation and stop.
The scheduled example's period and anchor are included in the driver identity.
The original fixed-interval plant example retains its one-step gas buffer.

Formatting and independent source/arithmetic reviews are checked. Native
Rust compilation and tests remain pending on an authorized RCH/DSR host:

    cargo test --locked -p forl-clock
    cargo test --locked -p forl-world --test scheduling --test scheduled_events --test scheduled_batch_accumulator

This slice neither closes BD-060/BD-149.2 nor adds sealed actors, durable replay,
control authority, custody/title, observation-channel admission or a scored gym.


## Whole-world physical period accounting

`begin_physical_accounting(PeriodContext, expected_head)` attaches an explicit
baseline to the current accepted native checkpoint. The opening stock includes
all tanks and physical process holdups; numerical recycle tear guesses are
excluded. An already advanced process starts from its current stock and energy
totals, so earlier throughput is not silently backfilled. Attachment chains a
native receipt and occurs before scheduling begins.

Each accepted interval and logistics transaction stages exact external imports,
exports and explicit process sinks alongside its existing material audit.
Internal tank charges, process rundowns, tank transfers and blends do not create
external throughput. Every staged accumulation checks the whole-period element
and ash equation and derived mass against the pinned layout and atomic weights.
Overflow or stock mismatch refuses before any physical/accounting publication.

`close_physical_period(PeriodContext, PhysicalCloseOperation)` requires the
accepted time, expected world head, a positive contiguous period and an unused
period identity. Its immutable receipt contains opening/closing stock, external
crossings, process energy deltas, interval/logistics counts, and history anchors.
Closing rolls the exact closing stock forward and resets period counters while
preserving lifetime process totals and all physical stock. Repeated closes cannot
count a settled interval twice. Failed closes preserve state and history.

A close covers the half-open period ending at the current time, before discrete
effects at that timestamp. A successful interval opens this close opportunity;
logistics, blends, modeled releases and operating/envelope/tank-availability decisions consume it.
A late close refuses. The scheduler additionally requires
`OperationalEffect::PeriodClose` to use `PriorityClass::Close`; returning a close
as an observation or under another class rolls back the complete boundary.
Thus cargo at a closing timestamp belongs to the next period.

`PeriodEnergyScope::ProcessOnly` is explicit: process inlet/outlet/sink enthalpy,
heat, shaft work, internal-energy holdups and residual spending telescope from
the attachment/previous-close baseline. Tank thermal stock and logistics energy
are not modeled, so the receipt makes no whole-world first-law claim. It also
grants no monetary, custody, journal or gym PeriodClose authority.

The period_dispatch example combines two closes, cargo/lifting, heating derating
and an operating-mode change. Regression sources exercise independent elemental
oracles, physical holdups and sinks, attachment after historical intervals,
excluded recycle guesses, one-versus-two closes, same-time cargo, rollback and
native scheduler effect validation. Native execution remains pending:

    cargo test --locked -p forl-world --test period_accounting --test scheduled_periods
    cargo run --locked -p forl-world --example period_dispatch

## Accepted state and time

An OperationalState owns a TankFarm and a FlowsheetSequence. The sequence is
admitted first against the graph, component layout, atomic weights, initial
process holdups/recycle guesses, and a lifetime cumulative absolute energy
residual budget. Construction requires the farm to use the same layout and
atomic-weight identities. No tank may have a last-change timestamp later than
the sequence cursor.

Every operation covers exactly [state.now(), operation.end), with end strictly
greater than start. The caller supplies complete integrated material amounts,
duties and operating-card data for that interval. Graph capacities may be
explicit interval limits or pinned exact rates; the latter are integrated by
the native sequence over those same endpoints. Native settlement
does not infer rates, sample wall time, interpolate continuous dynamics or
invent startup/shutdown behavior. The separate scheduling module selects these
intervals and applies explicit boundary events as described above.

## Modeled product sampling, release and lifting

`sample_modeled_product` captures actual Product/Blend stock at `state.now()`
with a caller-supplied element specification and availability time. The typed
pending sample exposes no result until completion at or after that availability.
Sampling changes neither material nor native history. The completed report is
an exact modeled composition check, not a laboratory method observation.

`release_modeled_product` requires the current process cursor and expected world
history head. Native tankage validates the completed sample, its original
generation/material history, effective specification, current stock quality and
covered quantity. The world stages a farm clone and publishes coverage with one
chained `ModeledReleaseReceipt`; process time, holdups, interval counts and
cumulative physical totals remain unchanged. Old samples cannot regain spent
coverage by being submitted under a fresh world head. Every covered lift checks
actual apportioned material against its retained modeled element specification.

The scheduler's `OperationalEffect::Release` validates this native mutation and
retains the complete receipt. A release reported as an observation refuses and
rolls back the boundary. Canonical Release events precede Execute events at the
same time; a premature lift or a stale sample after a top-up cannot use future
or obsolete coverage. All actions retain the scheduler's whole-boundary atomicity.

The `product_release` example produces from actual stored synthetic feed, waits
for results, releases and lifts Product inventory, then repeats after a top-up
invalidates the first generation. The supplied model checks sulfur mass fraction
only; it is not an industrial fuel specification. Every output states
`lane=synthetic gate_eligible=false product_release_authorized=false`. Full CoA
typestate, method-qualified tests, human/gym authority and sealed observations
remain separate plan work. BD-341.1 and BD-149.2 remain open.

Source regression cases cover production through release and lift, timing,
stale/spec-mismatched samples, replay, event order and complete rollback. Native
compilation and execution remain pending on an authorized RCH/DSR host:

    cargo test --locked -p forl-world --test boundary
    cargo run --locked -p forl-world --example product_release

The admitted process sequence retains strict graph, kernel/card, layout and
atomic-weight pins across intervals. Its existing cumulative material and energy
accounting, telescoping process holdups, exact recycle convergence and lifetime
residual budget are reused. An operating-mode/card change is never silently
repinned. The explicit boundary operation described below changes compatible
kernels while retaining the entire accepted physical and accounting history.

## Explicit capacity and availability decisions

`transition_envelopes(current_graph, replacement_graph,
OperatingEnvelopeTransition)` admits a changed physical envelope at the current
settled boundary. It binds the expected world head, expected current graph and
caller decision. The native sequence checks its exact current history and graph
and kernel pins, then requires unchanged site, closure card, reference, unit
roster, complete kernel specifications, connections and boundary ports.

Only feed maxima, stable-feed floors, shared utility capacities and their exact
rate declarations may differ. The receipt retains canonical before/after
declarations and both graph identities. No-op, stale, future, structural or
kernel changes refuse without publication. Model changes remain a separate
kernel transition. No event/repair/authority evidence is inferred.

Accepted transitions preserve tank stock and coverage, all physical holdups and
recycle guesses, the time cursor, interval counts, lifetime balances and residual
budgets. A rejected subsequent interval leaves the accepted capacity effective.
Recovery requires a new pinned decision. `OperationalEffect::EnvelopeTransition`
validates this receipt in a scheduled boundary; a failure later in that same
boundary still follows the scheduler's complete rollback policy.

Source regressions exercise utility outage/recovery, feed floors and maxima,
fixed-rate changes, preserved history, stale decisions and forbidden topology or
model changes. Native validation remains pending:

    cargo test --locked -p forl-flowsheet --test envelope_transition
    cargo test --locked -p forl-world --test envelope_transition

### Tank outages and recovery

`transition_tank_availability(OperatingTankAvailabilityTransition)` stages a
native tank availability decision at the accepted process cursor and expected
world head. Its receipt binds the original and new tank/farm identities and
explicit decision. Contents, origins, quality generation/history, modeled
specification and remaining coverage stay unchanged. The process sequence, time,
cumulative material/energy totals and period material projection also stay put.

Out-of-service tanks refuse positive actual receive/draw quantities through the
shared native primitives. This covers tank charges/rundowns, cargo, lifts,
transfers, native blends and characterized blends. A late destination refusal
publishes no earlier tentative withdrawals or process state. Zero actual flow is
permitted, including a positive requested fraction rounded to an empty child.

`OperationalEffect::TankAvailability` validates the native transition under the
existing whole-boundary rollback policy. Once accepted, an outage remains in
force after a subsequent failed interval; recovery needs another pinned decision.
A successful availability decision consumes the same-time Class-0 close
opportunity. This is explicit physical availability, not an outage calendar,
maintenance authority, inferred repair or tank thermal model.

Source regressions cover native state/quality preservation, replay and chronology,
all movement directions, actual-zero allocations, late rundown refusal, recovery,
and simultaneous-event or false-observation rollback. Native execution remains
pending on authorized RCH/DSR hosts:

    cargo test --locked -p forl-tankage --test availability
    cargo test --locked -p forl-world --test tank_availability --test scheduled_availability

## Explicit operating decisions

`transition_kernels(current_graph, replacement_graph, OperatingTransition)`
accepts a caller-admitted decision only at the current settled boundary. The
request identifies the expected world head, expected old kernel set and decision.
The sequence additionally checks its exact prior history identity, so replay
cannot succeed after a same-boundary mode change and explicit reversal.

The current graph must match the accepted sequence, and the replacement must
retain its topology, material/energy port rosters, utility and feed envelopes,
closure definition, energy reference, rungs and numerical tolerances. This
operation cannot relax a capacity limit or promote fidelity. Replacement cards
remain subject to caller admission; the operation itself is no qualification or
authority grant.

An accepted decision changes only the kernel pin and chained identities. It
preserves all tank stocks and release coverage, process holdups and recycle
guesses, time, accepted-interval count, cumulative material and energy totals,
and the original lifetime residual budget. Its receipt retains the native
kernel-change evidence and becomes the predecessor of the next interval
receipt. A failed subsequent interval preserves the accepted decision and all
prior physical totals; reverting the decision requires another explicit change.

This is a pure boundary operation. It does not implement the Class-9 role/seat
ordering, ActorPort, observation availability, control authorization, event
queue, model-admission registry or complete WorldRunner in the plan.

## Complete physical routing

Charges and external feeds together must cover every graph feed exactly once.
An unknown, duplicate, missing or multiply claimed feed refuses before physical
evaluation. Every graph product must have exactly one destination: a named tank
with a supplied segregation class, or an explicit export. An empty product also
needs a route; a caller cannot omit an inconvenient nonempty product.

A source tank can appear only once in an interval. Its DrawFraction is applied
to its complete opening inventory by the existing exact integer apportioner,
including signed sub-micromole carries, attributed element columns, traces and
ash. Actual achieved material and mass govern heel, minimum-stock and release
coverage checks. Use an admitted process splitter for several destinations from
one tank draw. Multiple sequential fractional draws are not interpreted as
simultaneous requests.

If required_spec is present, withdrawal uses native covered-withdrawal admission.
All native allocation, origin, coverage, segregation and capacity errors remain
available in the returned error; the wrapper relays established refusal codes
and invents no chronology code.

The caloric callback receives the actual withdrawn StreamInventory and its
TankCharge. It returns only TotalEnthalpy, so it cannot substitute a material
quantity. It must use the supplied enthalpy_model identity, the declared common
reference and a pure deterministic physical model. The actual result is bound
into the settlement receipt. A foreign reference refuses; the flowsheet rejects
nonzero enthalpy attached to empty material. The wrapper does not authenticate
a callback's physical characterization or certify an arbitrary supplied model.

Every destination tank receives all its products in one canonical native n-ary
receive operation at the closing boundary. Product-route vector order therefore
cannot cause extra tank generations or extra origin-retention passes. The
native segregation rules and final complete-stock mass envelope govern the
combined fill. A source tank can also be a destination; its end-of-interval
rundown does not fund its opening draw.

Withdrawals preserve their native TankContents, including any source crude/slop
origin witness, in ChargeReceipt. Process products enter tankage as plain
material. A Crude or Slop destination requiring origin attribution therefore
refuses natively. This slice does not manufacture an origin-transfer law,
reconstruct hidden residual history, or add product cohorts.

## Atomic publication and independent closure

The executor validates the complete maps, clones the farm and process sequence,
draws feed from the candidate farm, evaluates the actual draw enthalpies, and
advances the candidate flowsheet sequence. It then routes actual accepted
products and performs one independent whole-material-boundary audit using the
flowsheet layer's existing balance implementation.

The audit boundary contains:

- Opening: every tank inventory and every physical process holdup.
- Closing: every candidate tank inventory and closing physical process holdup.
- Inflows: explicit external process feeds only.
- Outflows: explicitly exported process products only.
- Sinks: every declared physical sink in the accepted kernel results.

Tank charges, products received into tanks and internal graph connections stay
inside this combined boundary. Numerical recycle tears are checkpoint state,
not physical inventory. Actual reacting molecular closure is independently
checked by the existing unit/flowsheet audits before the final material audit.

Only after all checks and receipt construction succeed does the executor publish
the complete farm, process sequence, cumulative totals, time cursor, composite
checkpoint identity and settlement-chain head. A later receiving-tank capacity
failure cannot publish earlier tank draws, partial rundowns, process holdups,
release consumption, cumulative residual spending or a new cursor.

Caller-owned work meters still charge failed/trial evaluations. Kernels and the
caloric callback must be pure: IO or mutation of external state cannot be
rolled back by this in-memory transaction. Cloning a checkpoint supports a
separately tracked branch; it does not provide global deduplication or durability.

## Physical arrivals, transfers and lifts at interval boundaries

`OperationalState::settle_boundary` accepts an actual `BoundaryOperation`
stamped exactly at `state.now()`. It therefore follows settlement of the previous
half-open physical interval; it cannot backdate a cargo or make a future arrival
available early. Its context must match the sequence's pinned graph, kernels,
component layout and atomic weights. The transaction changes no process time,
holdup, recycle checkpoint, cumulative physical totals or residual budget.

An operation carries an expected settlement-chain head and stable logical IDs
for every arrival and draw. A stale head refuses before any physical mutation,
so replaying the same request cannot receive cargo or consume stock twice.
The caller must explicitly bind the new head for a new intended transaction.
IDs are unique across the complete batch and vectors are sorted by those IDs;
there is no durable/global deduplication log or authenticated movement identity.

Arrivals supply real `TankContents`, destination and segregation class. A draw
names one source, exact native `DrawFraction`, optional required specification,
and either an internal tank destination or explicit physical export. Each source
may appear only once, preventing ambiguous sequential interpretation of several
fractions. Self-transfers refuse. Internal transfer segregation is inherited
from the actual source tank; an accompanying clean arrival cannot relabel it.
Native origin-bearing contents and all material/origin split receipts survive.

All draws use opening stocks. Only after every source withdrawal succeeds are
the actual transferred stocks combined with external arrivals, sorted by ID and
passed to one native n-ary receive per destination. This produces one destination
generation increment and one origin-retention pass for the complete simultaneous
fill. A cargo arriving at the same instant cannot fund that instant's draw;
cyclic transfers likewise exchange only stock actually held at the opening.
An outgoing draw can free capacity for a subsequent same-boundary receipt.

`settle_boundary_screened_crude` adds a caller-supplied whole-oil admission
rule to the same transaction. For every positive crude or slop fill, it checks
the destination stock remaining after all draws and the combined actual transfer
children and arrivals before publishing. The callback receives exact identified
grade-card masses in femtograms and returns the assessment and its digest.
Unidentified or truncated mass refuses. A later refusal rolls back earlier
draws, fills and accounting. Screened history binds each tank and its native
movement-bound evidence in destination order. Sequential cargo parcels require
separate boundary operations when their order changes the physical fill path.

Every export from a `Product`-service tank must supply `required_spec` and pass
native `withdraw_covered`. Covered draws from any service enforce the same exact
generation, specification and actual-mass allowance checks. Other tank services
may make explicitly uncovered physical exports. Internal Product relocations
remain native physical draws and reduce any existing coverage. An arrival
invalidates old release generation normally; a logistics operation does not
renew coverage or assert a quality result. The separate modeled quality-release
transaction above issues checked physical coverage without release authority.

The whole batch stages on a cloned farm and independently audits the complete
opening and closing tank stocks plus unchanged physical process holdups. Only
actual external arrivals enter inflows and only actual lifts enter outflows;
internal transfers are absent from both external columns. A later capacity,
segregation, coverage, origin or accounting failure discards every earlier draw,
fill, generation change and coverage debit. The returned export map contains
actual `TankContents`, including any origin witness, rather than requested mass.

The accepted boundary receipt binds the expected/previous head, before/after
checkpoint identities, canonical operation, native movement and allocation
proofs, actual exports and independent material closure. It advances the same
chain consumed by the next process interval. It neither advances the process
sequence nor manufactures interval production. This is a physical Class-3
boundary slice; clock/event scheduling, period close, cargo title, custody
tickets, product certification, release authority and money remain separate.

Twelve regression sources cover actual replenishment, transfer and covered
offtake, exact signed-carry/salt closure, one n-ary fill, permutation invariance,
opening-stock-only cyclic movements, late rollback including coverage, stale
retry, Product release enforcement, stale generation, inherited segregation,
tracked-origin mass and the following process interval's real consumption and
chain continuation. Rust syntax, source/API review and independent integer
witnesses are checked; native execution remains pending on an authorized worker:

    cargo test --locked -p forl-world --test boundary

## Energy scope

The actual flowsheet still audits common-reference inlet/outlet enthalpy,
process holdup internal energy U, heat and work at every interval and cumulatively.
A genuine process accumulator must supply U and any appropriate work; flow
enthalpy H is not relabeled as stored energy.

TankFarm in this slice stores material and coverage only. It has no admitted
tank geometry, pressure-volume relation, heat capacity, mixing/stratification
model, vapor losses or heat-loss model. Consequently the final independent
combined boundary is a material audit, and no whole tank-plus-process first-law
closure, storage temperature or heat-loss prediction is asserted. A thermal
tank feature needs those physical laws and an admitted state representation.

## Identities and evidence

The composite checkpoint digest binds the native farm state and the process
sequence's complete admitted history/checkpoint identity. The world settlement
head is separate, avoiding a circular receipt/after-state hash.

A receipt binds the previous settlement head; opening and closing checkpoint
digests; interval; process sequence step; canonical operation; graph/kernel and
numerical-budget inputs; actual caloric-model identity and inlet enthalpies;
native tank movements; material and origin apportionment proofs; actual exports;
the accepted flowsheet receipt; and the independent combined material closure.
Each successful receipt's after_state equals state.digest(), and its digest
equals state.head(). A rejected interval returns no accepted receipt.

The full FlowsheetResult remains evidence in SettlementResult. Its product
streams are execution outputs; streams routed to tanks are already in the
accepted stock and must not be counted again as external exports. The exports
map is the explicit outward material boundary. process_sequence() exposes the
native process cumulative totals and history without mutable access.

The new world receipt identity is provisional. This crate does not claim the
sealed PlantWorld, ActorPort projection, addressed event scheduler, custody/title
journal, money settlement, durable/checkpoint schema, authenticated provenance,
cross-ISA equivalence or qualified refinery operating data required by the
complete plan.

## Corrective blend settlement at the accepted boundary

`OperationalState::settle_blend` publishes an immutable `BlendProposal` through
the accepted world. Its time must equal the process cursor, its caller-supplied
expected head must still be current, and the physical context must match the
accepted graph/kernel, component layout and atomic-weight pins. This protects
against an intervening same-boundary decision even when tank stock is unchanged.

The existing proposal executor stages the farm, checks complete opening-stock
and quality/model identities, reruns the actual native blend, and verifies the
projected farm and native evidence. An independent whole-material audit includes
every opening/closing tank and every unchanged physical process holdup, with
no external inflows, outflows or sinks. Recycle guesses remain numerical state.

All fallible work precedes publication. Success changes only the farm, composite
state identity and settlement-chain head. The process sequence, time cursor,
accepted-interval count, cumulative material/energy totals and lifetime residual
budget remain unchanged. Failure preserves the complete accepted checkpoint.
The returned receipt binds the previous history head, before/after states,
proposal, native execution and material closure; the next physical transaction
continues that history. Characterized execution returns native updated profiles.

This is physical execution of a bounded operational recipe, without issuing
release coverage, custody/title, money settlement or planner qualification.
The native tankage coverage and exact quality rules remain authoritative. The
regression sources are checked statically; native validation remains pending:

    cargo test --locked -p forl-world --test blend_search --test blend_settlement

## Replenished operating-season composition

The `replenished_dispatch` example preserves one OperationalState across
production, a refused full-stock rundown, boundary logistics and renewed
production. It reuses the actual L0 cracking, native tankage and explicit
constant-TP gas accumulator in `plant_dispatch`. Its borrowed `with_plant`
composer is public for that composition; no duplicate physical graph is built.

The first one-hour interval produces 514 g into a 700 g intermediate tank.
A subsequent two-mol charge would make 1028 g and refuses atomically. At the
accepted boundary, an actual 514 g intermediate export and actual oil/H2
arrivals permit the next explicitly supplied two-hour interval. The default
next interval produces another 514 g. With the `hold` control, incoming cargo
is accepted but the full-stock production refusal remains, without advancing
the accepted cursor. Replaying the cargo/lift batch fails its expected-head
check and leaves the accepted checkpoint unchanged.

Whole-season accounting includes opening tanks and physical process holdup,
actual incoming cargo, all explicit exports, and closing stocks/holdup. The
independent default mass witness in grams is:

    2764.390002437 + 691.390002437 = 514 + 8.070003482 + 2933.710001392

The old gas-buffer contents are the next interval's actual export; its newly
produced gas remains in the closing holdup. Seven regressions independently
project every element, trace and ash account, verify process energy closure,
stock/cursor/coverage rollback, deterministic history and nonuniform interval
quantities. Missing oil cargo reduces the next product to 385.5 g rather than
inventing the absent charge.

All exported oil in this fixture is explicitly Intermediate service. The
replenished internal feed is also Intermediate and omits the original
fixture-only feed coverage requirement after its generation becomes stale.
No Product release requirement is bypassed, no coverage is minted, and no
custody, title or commercial sale is claimed. Source/API, Rust syntax and
independent integer calculations are checked; native execution remains pending:

    cargo test --locked -p forl-world --test replenished_dispatch
    cargo run --locked -p forl-world --example replenished_dispatch -- lift

## Executable fixture and regression sources

The `plant_dispatch` example reuses the declared synthetic L0 reaction and
caloric data in the existing flowsheet fixture. It draws stored oil and H2 over
three contiguous intervals, sends two actual liquid products to one tank,
stores residue separately, and carries off-gas through a physical accumulator.
The accumulator stores internal energy as H minus its explicit ideal-gas PV;
its expansion/compression work enters the process first law.
After two naphtha-mode intervals, the example explicitly switches to distillate
mode before its third interval. The declared synthetic stoichiometry predicts
514 g product in each naphtha interval and 512 g in the distillate interval,
for 1540 g stored product, without restarting the process checkpoint.

Fourteen native regression cases independently project atoms and ash from the
fixture formulas, check total material across stocks/exports, calculate the
process energy balance, and exercise late capacity, actual H2 shortage, utility,
work, mapping, chronology and pinned-context refusals. Full operational
checkpoints, including the accepted sequence and release coverage, are compared
before and after refusals. Smaller accepted retries demonstrate that failed
intervals neither consume stock nor advance history.
The added cases exercise actual product changes after an explicit decision,
unchanged cumulative accounting, rejected stale/time-mismatched decisions,
same-boundary mode-cycle replay, a forbidden utility-envelope change and a late
capacity failure after an accepted mode change. The smaller distillate retry
predicts 898 g total stored product against a 1000 g capacity.

On an authorized RCH worker or DSR build host:

    cargo test --locked -p forl-world --test settlement
    cargo run --locked -p forl-world --example plant_dispatch

Source/API review, WASM formatting, Rust syntax parsing and independent arithmetic
checks were completed. These native tests and the executable fixture require an
authorized Rust build worker; they have not been compiled or run in this session.

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "decisions", paths = ["src/decisions.rs"] },
  { name = "linefill", paths = ["src/linefill.rs", "src/linefill/**/*.rs"] },
  { name = "observations", paths = ["src/observations.rs"] },
  { name = "orders", paths = ["src/orders.rs", "src/orders/**/*.rs"] },
  { name = "blend_search", paths = ["src/blend_search.rs", "src/blend_search/**/*.rs"] },
  { name = "scheduling", paths = ["src/scheduling.rs", "src/scheduling/**/*.rs"] },
  { name = "settlement", paths = ["src/settlement.rs", "src/settlement/**/*.rs"] },
]
```
