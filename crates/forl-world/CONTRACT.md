# Operational interval settlement

This crate implements a bounded physical integration slice of BD-149.2
(for plan §25.3), joining exact tank stocks to an admitted flowsheet sequence.
It is a reusable pure transaction over caller-supplied operating intervals.
Physical boundary transactions also admit replenishment, transfers and lifts at
the accepted process cursor, without rebuilding or mutably exposing the world.

## Clocked conversion and coke storage campaign (BD-116 / BD-149.2 slice)

`examples/coker_campaign.rs` composes two existing native L0 conversion
kernels with a four-drum `CokerDrumBank`, finite feed tanks and a finite
Intermediate-service coke receiver. One Day clock is supplied; the driver's
physical-boundary hook queries the actual pinned graph to discover every
shorter phase transition. Exact anchored feed rates are integrated only
through the selected endpoint. Each pair draws from its own finite tank.

The example's synthetic C2H6 → CH4 + H2 + C reaction has an admitted exact
molecular witness. Its thermal data and 16/32-hour fill/cycle law are supplied
fixtures. Steam, water and decoking emissions are not modeled. Drums start
empty, including offset drums whose current phase began before the epoch.
Produced coke stays in physical holdup until Cut ends; other products are
actual exports. The receiver gets cut coke only after unit and whole-site
material/energy audits. Its finite capacity is enforced by native tankage.

The scheduler's existing transaction boundary covers feed withdrawal,
reaction, drum discharge, receiving stock, control state, time and events.
If the pit cannot receive a cut, the rejected candidate leaves the coke in
the drum and preserves the entire preceding accepted checkpoint. The
example driver's LiftCoke event exports only already accepted pit stock;
after that real movement, retrying the physical edge can succeed. This is
material logistics, not custody/title, sale accounting or shipment authority.

Regression sources use independent carbon-mass and schedule expectations,
check refinement by observations and requested stops, reject a drum one gram
below its full-fill requirement, and compare the complete checkpoint before
and after a failed receiving boundary. No full bead, adaptive-approximation or
scored-world claim is made.

    cargo test --locked -p forl-world --test coker_campaign
    cargo run --locked -p forl-world --example coker_campaign -- 72 2000 300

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

What only grows with a season is held as a `forl_types::History`: closed periods,
consumed order identities, applied order operations, emitted notices, wake receipts,
and the runner's closes. A checkpoint shares these records with the running
simulation, and the digest of the state holds the number of entries and one head for
each history. The head binds every entry and the order in which they came.
Checkpoints live in memory only, so there are none with the earlier digests to
refuse.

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

The checks:

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo check -j 1 --workspace --all-targets --locked
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --test checkpoint
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --doc
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example checkpoint_dispatch
```

## Advance to the next accepted wake boundary

`OperationalSimulation::advance_to_wake_boundary(horizon, budget, meter)`
uses the same physical/event loop as `advance_until`. It stops after the first
accepted boundary containing a Class-8 wake, or at the inclusive horizon if no
wake arrives. It inspects the actual accepted event trace, so both same-time and
future wakes generated by earlier handlers take effect even when the initial
queue contained only a later wake.

The whole boundary remains atomic: preceding physics, publication, all wakes,
generated Class-9 moves and any later same-time events commit together. A fatal
move, invalid receipt, or exhausted work/event budget after a tentative wake
rolls back that boundary and cannot report successful wake delivery. Earlier
accepted boundaries and charged attempted work retain their usual semantics.
Event and boundary limits apply to the complete call, not separately to each
intermediate boundary.

`WakeAdvanceReport` returns the ordinary `AdvanceReport` plus a typed
`reason`: `Wake { at }`, `Horizon`, or `None` when the report
contains a halt. The embedded report keeps the requested horizon in
`until`; use `reason` to recognize an early successful wake stop.
If a wake occurs exactly at the horizon, the wake reason wins. Repeating a call
at an already drained boundary produces no extra physics or repeated wake.

This API returns an accepted native boundary, including any same-time decisions
the trusted driver made. It does not suspend a transaction for an external
actor, expose private driver state, or implement the complete ActorPort
`advance_to_next_wake` contract. Frozen delivered `WakeContext`
observations retain their original decision cutoffs even when a same-time
action changes the physical state.

Regression sources compare segmented and uninterrupted native decision runs,
including real tank restrictions and same-tick conflicts, receipt identities and
work charges. They also cover dynamically generated wakes, pending work beyond
the horizon, same-time replay, cumulative limits and failure after a tentative
wake:

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --test advance_wake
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

These are development fixtures:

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
clone isolation and private-policy isolation. The native tests run in the workspace suite. On an authorized host:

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

`ordered_dispatch` connects this runtime through `NativeCommandRuntime` to the
actual native product-tank availability transaction. The initial Class-8 wake
queues one Class-9 installation. Class-7 ticks then act before later wakes, using the same owned
observation timeline and cloneable native driver. At one hour the sample is
Pending and the checked fallback keeps receiving. The intended two-hour witness
is a released 514 g sample exceeding the synthetic 500 g rule threshold, while
live stock is 1028 g. The accepted native outage prevents the next receipt of
product. The later actor batch explicitly abstains after that automatic change.

The `late` and `hidden` modes use Pending and Unknown data respectively. `expires`
invalidates the rule at the exact two-hour release boundary and coalesces the
generated fallback with the explicit tick. `fallback-infeasible` declares a
1000 g receiving limit: the native adapter refuses continued receiving at the
current 1028 g stock, checks the reference outage instead, and retains an owner
notice and blocked scope. The policy never receives that live inventory value;
the trusted physical precheck enforces the envelope.

The `direct-first` and `revoke-first` modes submit a direct tank shutdown and an
owner revocation in one batch at one hour. Their common physical claim makes
only the first command apply. Direct-first disables the actual receiving tank
and leaves the order installed; revoke-first keeps receiving through the checked
fallback and rejects the shutdown with the winning move identity. Both modes
stop at the one-hour accepted boundary and print sanitized command outcomes.

Thirteen integration regression sources cover automatic timing, renewal/expiry,
replacement/revocation, evaluation allowance, fallback/reference checks,
insertion-order invariance, and complete native/observation/order/output rollback
after fatal mutation, global work exhaustion or an event cap. The mixed-command
cases stop after a tentative winner and require a retry to reproduce the entire
checkpoint and receipt history. A generated expiry colliding with an existing
queue entry must roll back installation, order-id use, wake and actor output;
restoring the clean snapshot and retrying reproduces the independent accepted
installation without refunding attempted work. Output is emitted
only after an accepted boundary, remains synthetic and `gate_eligible=false`,
and carries no evaluator hashes. The native tests run in the workspace suite. On an authorized host:

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example ordered_dispatch -- on-time
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example ordered_dispatch -- expires
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example ordered_dispatch -- fallback-infeasible
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example ordered_dispatch -- direct-first
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example ordered_dispatch -- revoke-first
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
request binding and private-channel isolation. The native tests run in the workspace suite. On an authorized host:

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
synthetic and `gate_eligible=false`. The native tests run in the workspace suite. On an authorized host:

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
and insertion-order invariance. The native tests run in the workspace suite. On an authorized host:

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

The tests:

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
native scheduler effect validation:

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
stale/spec-mismatched samples, replay, event order and complete rollback:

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
model changes:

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
and simultaneous-event or false-observation rollback:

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
chain continuation, against independent integer witnesses:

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
regressions:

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
custody, title or commercial sale is claimed. The expected values are independent
integer calculations:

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

## External wake, submission and checked application

`scheduling::OperationalInput` supplies a trusted admission callback over a
cloned driver and read-only accepted physical state. The simulation's
`admit_input` method validates every returned event against the complete queue
frontier before publishing driver admission state and queued events together.
Driver refusal, duplicate or retroactive events, and work exhaustion preserve
the accepted checkpoint. Admission charges work before the callback and each
queue insertion; failure and snapshot restore never refund it. A true no-op
leaves the history head unchanged.

This completes an in-memory host round trip: accept a Class-8 wake boundary,
deliver its frozen observation, submit one bounded command batch, then apply
Class 9 at the same simulated instant. Submission only schedules the response;
each command still receives its native precheck, effect or sanitized refusal
during application. The admission receipt contains evaluator commitments and
stays with the trusted host. Only delivered observations and command outcomes
belong on the actor side.

The `interactive_dispatch` example exercises that loop over the real native
product tank. Its `order` mode installs the bounded policy at time zero; its
`manual` and `paged` modes choose a direct receiving change from the released
stock reading. The callback receives an `ActorWake` and explicitly retrieved
immutable pages, without a full trusted `WakeContext` or live physical state.
All three use `ordered_dispatch` in `Scenario::External`, which holds the issued
wake until its matching batch is admitted. Physical advancement while awaiting
that response refuses. Wrong wake/seat, oversized batch or failed event insertion
cannot clear the wait. Later wakes are explicitly answered with abstention when
no control change is requested. The example declares zero simulated latency.

Input admission itself is generic trusted scheduling machinery. A host must
authenticate seats and enforce its decision-service timing policy; a multi-seat
host can collect concurrent responses into one bounded admission request and
must finish all same-time seat batches before application. This does not supply
the sealed ActorPort/RPC service, an authority grant, or a scored season.

The regression sources cover the real external wake/apply loop, waiting and
replay guards, input rollback, partial queue admission, charged work stops and
snapshot continuation:

    cargo test --locked -p forl-world --test interactive_dispatch
    cargo run --locked -p forl-world --example interactive_dispatch -- order
    cargo run --locked -p forl-world --example interactive_dispatch -- manual

## Shared admission for direct commands and standing orders

`commands::NativeCommandRuntime` composes the existing decision coordinator and
native order runtime over one owned control adapter. `NativeCommand::Direct`
and `NativeCommand::Order` share a single issued wake, whole-batch cap,
canonical Class-9 move index and successful-move resource ledger. Ordinary
refusals consume only their move; earlier accepted moves remain accepted.
Order admission retains its original sanitized code, subcase and exit,
including 711 for missing expiry or a valid escalation trigger.

Every trusted `CommandScope` declares all physical resources that its rule,
fallback and reference actions can change. Direct adapters use the same claim
keys. This deliberately supports different actuator names that reach the same
tank, unit or budget. The runtime also claims the scope's control state and
binds the complete scope-to-resource map and policy allowance in its checkpoint.
There must be 1–63 supplied resource claims per scope; the remaining slot is
reserved for the scope claim. The host remains responsible for a complete map
and real authority, envelope and feasibility checks in both adapter paths.

Order claims are derived only after admission against the coordinator's frozen
wake snapshot and current ownership, id, expiry and capacity checks. Application
then uses the real order runtime and current physical checks. A rejected order
cannot reserve resources, consume an order id or publish lifecycle events.
Install/replace expiry and renewal events leave the adapter only after the
coordinator accepts the move. The native driver must enqueue them inside the
same candidate boundary; a later event or queue failure discards all effects.

Autonomous Class-7 execution and Class-1 expiry continue through the native
order engine. They do not occupy the Class-9 decision ledger. The combined
lifecycle dispatcher rejects raw operation events, so revocation and its
immediate checked fallback cannot bypass the shared batch. A successful
revocation with an infeasible fallback remains an accepted, blocked scope with
its owner notice; it is not misreported as an unapplied command.

This is an in-memory execution path for BD-159.2 / BD-161. It does not establish
the sealed ActorPort, authority service, durable obligation queue or qualified
season runner. Regression sources cover mixed caps, canonical conflicts,
frozen citations, lifecycle causality and rollback after native mutation.
They run with:

    cargo test --locked -p forl-world --test command_admission

## Owner exception wakes and economic attention

`wakes::NativeWakeRuntime` connects accepted native order notices to Class-8
owner attention. Each declared clock and order trigger at the same seat/time
joins one immutable wake occurrence. The merged reasons live in the cloned,
digest-bound runtime, so a later Class-1 or Class-7 notice cannot invalidate a
payload already queued by a clock. Delivery follows the declared role/seat
order. The host supplies observation publication at every new wake boundary;
publication requirements are returned separately from the wake events.

An accepted ordinary delivery spends at most one season credit, regardless of
how many causes joined it. An exhausted ordinary-only request produces a710
acknowledgement with exit4 and opens no command context. Mandatory owner notices
have a separate complete inbox and remain deliverable with zero ordinary
credits. They remain until authenticated acknowledgement and never disappear
into a truncated observation delta. Acknowledgement clears no native scope
block. Capacity/work failures publish no partial inbox, budget charge, receipt
or wake slot; the enclosing native boundary also rolls back all of this state.

The order runtime now returns only newly emitted notices in each accepted
`OrderDispatch`/`CommandDispatch`. Replay and refused commands have no notice
outbox. A notice seals its world, owner, occurrence, importance and whether the
admitted order actually requested an ordinary response. In particular, an
ordinary feasible fallback does not request a wake unless its matching trigger
was authored. Expiry, renewal, revocation, critical conditions and infeasible
fallbacks retain mandatory delivery independently of those authored triggers.

Class-1 and Class-7 notices can schedule a later Class-8 event at their own
instant. Class-9 notices become available in the owner inbox immediately after
acceptance. A later wake requires an explicit host-supplied followup time; the
runtime never inserts a retrograde event or invents physical advancement.
Bounded receipts in both the order runtime and wake router prevent reingestion
or a same-tick fallback retry from resurrecting an acknowledged notice.

`commands::NativeCommandRuntime::issue_wake_with_access` binds the router's
opaque command permission to exactly one issued seat/wake. A notice-only wake
permits the built-in `NativeCommand::Abstain`, which calls no action handler
and claims no resources. Direct actions and all order operations still require
an admitted ordinary cause: once the allowance is exhausted they refuse710
individually, before control checks or order lookup. Without an ordinary cause
but with credits remaining they refuse702. The existing whole-batch move cap,
citations, canonical order and successful-move resource ledger still apply.
Failed wake issuance cannot upgrade an outstanding context's permission.

This is a finite, in-memory single-season host component for BD-161. It does not
declare the canonical durable ObligationQueue, acknowledgement cursors,
deadlines, paging, generic cascade policy or a complete ActorPort. Full frozen
actor snapshots remain separate from mandatory payloads; they are not presented
as bounded observation deltas. No new layer dependency or durable schema is
introduced. Source regression coverage includes native notice classification,
coalescing, budget isolation, replay, owner checks, capacity rollback and exact
wake permissions:

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --lib commands::tests
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --test order_runtime --test wake_runtime
```

## Native external host with exception delivery

`examples/ordered_dispatch.rs` now uses the wake router for every owner wake.
Declared clocks and accepted order outboxes enter the same router; the driver
owns its pending slots, inboxes, credits and publication requirements alongside
the shared command runtime. A lifecycle event at a previously unscheduled time
adds publication before its checked Class-7 fallback and Class-8 wake. Ordinary
clock requests beyond the allowance retain their710 delivery metadata without
creating an economic command context.

External submissions carry mandatory acknowledgements separately from their
bounded move batch. The simulation stages both native/router acknowledgements
with command admission and queue insertion. An invalid acknowledgement, stopped
work or late queue failure restores the entire submission, including earlier
acknowledgements and the pending wake. A nonempty acknowledgement-only response
may use the latest authenticated wake after its commands have run: this handles
immediate Class-9 notices without advancing physics, spending a credit or
issuing another command context. It never clears a physical scope block.

`interactive_dispatch -- exceptions` declares one ordinary credit and a single
clock at time zero. The external actor installs a real receiving policy, then
receives renewal and infeasible-fallback notices through exception wakes alone.
The expected scenario reaches an actual checked reference hold at hour2;
attempted direct control and revocation refuse710 while built-in abstention
and notice acknowledgement remain available. Output comes only from accepted
owner payloads and sanitized move outcomes. This remains a synthetic scenario
with declared zero simulated response latency.

Seven integration regression sources cover clock/notice coalescing, expiry at
hour1.5 with newly generated publication and771g of native product, infeasible
fallback delivery after the allowance is spent, immediate Class-9 acknowledgement,
rollback after tentative delivery or acknowledgement, and snapshot forks/restore
that preserve exact permissions, pending contexts and retained notices:

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo check -j 1 --workspace --all-targets --locked
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --test scheduled_orders --test interactive_dispatch --test exception_wakes --test wake_runtime
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example interactive_dispatch -- exceptions
```

## Bounded observations for an issued native wake

`NativeCommandRuntime::issue_paged_wake_with_access` prepares one frozen actor
projection and returns a trusted `WakeContext` plus a separate `ActorWake`.
The external actor receives only `ActorWake`: its logical identity, role and
bounded first observation page. The full snapshot and page cache remain owned
by the native host. Each complete value, temporal stamp and exact citation stay
together in one page; an oversized row fails issuance instead of losing bytes
or silently dropping evidence. The K-layer page envelope uses the existing
`ObsDelta` payload cap of at most 4096 bytes, with explicit truncation and a
continuation cursor. It is a provisional paged full projection, not an
incremental comparison with the previous wake or a frozen durable schema.

`read_wake_page` checks the host-authenticated seat and its exact latest issued
wake before interpreting a cursor. Cursors are row offsets at precomputed page
boundaries, not credentials. A read never consults the live timeline, changes
the availability or recorded cutoffs, advances time, spends economic wake
credit, or admits a command. It does spend one external work unit. The final
page explicitly ends continuation; invalid offsets are errors. Mandatory owner
notices continue through their separate inbox, outside this byte cap.

Wake issuance stages the decision coordinator and builds every page before
publishing its context, command permissions and immutable cache together.
Admission, visible channels and prepared pages consume external work. A work
stop, channel/page limit, or encoding-size failure preserves the previously
issued wake and cache. The latest cache remains readable after Class 9, until
the next successful wake replaces it; successful legacy issuance clears it.
There is at most one cache per registered seat. Its limits and content are part
of the evaluator checkpoint, and ordinary owned cloning preserves independent
forks. The actor digest includes only the delivered first page and metadata.

Source regression cases cover seat/wake authentication before cursor handling,
read-only retries, failed issuance rollback, stale cache rejection, continued
notice-only command restrictions and evaluator identity of delivery limits:

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-gym-contract --test observation_pages
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --lib commands::tests::paging
```

## Native actor continuation through a real control decision

The external host now issues paged observations for every allowed Class-8 wake.
`pending_actor_wake` exposes only the first bounded page; the separate trusted
`pending_wake` remains available to native host validation. A successful move
submission clears both pending views together, while acknowledgement-only input
preserves the pending decision and immutable continuation cache. The declared
delivery limits are part of the driver checkpoint before the first wake.

`interactive_dispatch -- paged` uses a 1024-byte page payload limit and 64
explicit synthetic auxiliary channels. These channels are known at time zero
and sort before the product tank observation, forcing that reading onto a later
page. The real Class-4 sample still reads the native tank after one hour and is
released after two hours. The external actor follows each continuation using
the same authenticated seat and wake, examines only delivered pages, cites only
the product observation, and submits the real receiving shutdown at Class 9.
Page reads are metered without consuming an additional economic wake. The
other interactive modes also use the bounded actor view; mandatory notices
continue through the independent inbox.

`tests/paged_wakes.rs` supplies seven source regression cases for later-page
evidence driving physical shutdown, unauthorized/invalid/stopped read inertness,
frozen pages across Class 9 and later publication, old-wake rejection, independent
forks and restore, hidden-future release twins, and complete boundary rollback
when work or page/channel limits prevent issuance:

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --test paged_wakes --test interactive_dispatch --test exception_wakes --test scheduled_orders
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example interactive_dispatch -- paged
```

## Atomic collection of concurrent native actors

`commands::WakeRound` collects one fixed roster of issued actor wakes outside
the canonical simulation. All participants share a world and wake instant, use
the supplied role order, and carry their own declared move cap. The host must
pass the explicit `DecisionServiceModel::m1_zero_latency()` declaration; this
collector refuses unsupported latency, queue, retry or availability models.
It does not infer timing from response arrival or wall time. At most 64 seats
participate, with bounded moves and citations per seat.

Each response names the host-authenticated seat and its exact issued wake.
Wrong identity, duplicate replies, empty or oversized batches, excess citations
and work exhaustion leave previously accepted responses intact. Citation order
is normalized without changing move order. Only a complete roster can produce
a `CompletedWakeRound`, and preparing that immutable submission is metered and
retryable. The round identity binds the role table, explicit service model,
seat caps, logical wakes and delivered first pages. Its checkpoint digest
orders accepted replies canonically, independently of their arrival order.
The aggregate belongs to the trusted host; each actor receives only its own
observation and outcome.

`DecisionCoordinator::queue_round` and `NativeCommandRuntime::queue_round`
independently require every issued wake at the target instant to be present and
unsubmitted. Missing, duplicate or unexpected seats, an older unanswered wake,
an already submitted member, or a malformed batch reject the complete cohort.
All admissions run on a candidate coordinator. On success, the generated moves
are already in declared role, seat and original move-index order. The host must
return them from one `OperationalInput` callback, so a failed insertion also
restores the entire cohort and its pending wake state.

This distinction applies to history as well as actions: admitting each reply
separately creates a different chain of `ScheduleChangeReceipt`s for different
arrival orders. The collector therefore performs no native admission while
waiting. One complete cohort produces one admission receipt, followed by the
ordinary per-move Class-9 checks and sanitized outcomes. It grants no authority,
implements no transport authentication, and makes no full ActorPort or
overlapping nonzero-latency service claim.

Source cases cover response permutations, full roster coverage, role/seat/move
order, malformed-last-batch rollback, duplicate and stale response rejection,
participant bounds, explicit service declarations, metered retries and owned
clone isolation:

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --lib decisions::rounds
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --lib commands::tests::rounds
```

## Recovering stalled native actor rounds

`WakeRound::new_with_recovery` adds an explicit `WakeRecoveryPolicy` to the
issued identity: a nonzero wall cap and zero to two permitted redeliveries. This
is transport recovery under the existing explicit M1 zero-simulated-latency
model, not an implementation of modeled service latency or provider outages.
The original `new` constructor remains available for already-complete scripted
hosts; it makes no timeout-recovery guarantee.

The trusted host supplies `WakeRecoveryInput` events. Elapsed milliseconds are
measured from the original publication, never from a reconnect, and cannot go
backward within one seat. Before the cap, a transport failure returns the exact
saved `ActorWake`, without publishing another observation or spending a wake
credit. Once the declared redelivery allowance is exhausted, the next failure
finishes that seat with one built-in `NativeCommand::Abstain`. Reaching the wall
cap does the same; equality is late. A late batch is discarded before payload
inspection and retained only as a wall-cap event. The first structurally valid
on-time batch is final, including when later native admission needs a retry or
Class 9 refuses an individual action. Duplicate/late calls cannot replace it.
Raw `accept` is disabled on recoverable rounds so it cannot bypass the cap.

Collection and replay never consult a clock. At most three accepted inputs per
seat and one independent `HostDeadline` are retained. Rejected requests do not
grow the log. Every state transition charges work before publishing its reply
and recovery record together. `recovery_log` takes a bounded owned copy;
`replay` restores it atomically onto the same fresh issued roster and policy,
including a partial collection's remaining retries. The host must retain this
log alongside the native checkpoint because external collection is deliberately
outside the simulation. Native queue/work failure does not consume either the
collected responses or the immutable completed submission.

Canonical history and host recovery have separate identities. A round's
`canonical_digest`, and its `CompletedWakeRound::digest`, bind the final moves
and timeout conduct, but not elapsed readings or harmless redeliveries.
`WakeRound::digest` and `CompletedWakeRound::host_digest` also bind transport
diagnostics. Only the canonical completion belongs in native driver history.
`completions` identifies each seat's terminal outcome; `wake_timeouts` counts
timeouts separately from voluntary abstentions. Conduct publishes with atomic
native admission, never while responses are merely collected.

An independent `HostDeadline` invalidates collection and makes `finish` refuse
with that distinct error. It invents no seat abstentions or conduct charges.
It cannot revoke a previously cloned completed submission; the enclosing host
must suppress admission after its independent execution deadline.
The caller remains responsible for the enclosing execution/season deadline,
authentication, live clock sampling and keeping recovery state away from actors.
These in-memory records are not signed usage receipts or a durable transport
codec. This advances the native mechanism needed by BD-344; it does not close
the complete bridge or assert a qualification gate.

Fifteen regression sources cover retry exhaustion, unchanged deliveries,
deadline races, finality, authentication, independent arrival order, canonical
identity, partial/complete replay, isolated forks, work-stop atomicity and host
deadline handling:

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --lib commands::tests::rounds
```

## Concurrent actors controlling the native product tank

`examples/concurrent_dispatch.rs` connects the complete-round protocol to the
real native receiving transition. An Hse seat and two Planner seats wake at the
same three boundaries. Each receives its own bounded `ActorWake`, and the
underlying measurement and release notice are restricted to the explicitly
configured reader set. A different seat has no stock channel and cannot reuse
another seat's wake to retrieve a page.

The external host creates a `WakeRound` after the entire Class-8 boundary is
accepted. Reply collection and continuation reads leave the native simulation
unchanged. Physical advancement remains blocked while any cohort is pending.
Once all seats have responses or timeout abstentions, one `admit_input` call
checks the exact current roster and schedules every batch together. Admission changes no tank; Class 9
performs the actual native checks and transitions. A failed callback, work stop
or queue insertion restores all pending actors and all staged admissions.

Every runnable scenario uses a declared 30,000 ms recovery cap and at most two
redeliveries. The separate `simulation` fixture retains the original collector
for legacy tests; `simulation_with_recovery` binds the policy into the driver's
state and exact issued round. Admission refuses a completion with an extended
cap or a legacy completion that bypasses recovery. Per-seat timeout counters
and the canonical completion publish in the same native transaction as the
command cohort. Transport diagnostics are kept out of the driver digest.

At the released product reading, the example's Hse callback requests a receiving
stop while both Planners request receiving availability. The configured Hse-first
order determines the applied claim; later conflicting moves receive 702 naming
that applied winner. `reverse-replies` changes only transport arrival order. The
test fixture also supports an explicitly declared alternative role order through
`PriorityOrder::new`, labelled as sensitivity rather than canonical safety order.
The ordinary actor callbacks receive only their own pages and wake metadata.

Nine integration regression sources include all six reply permutations under
both initial event insertion orders, comparing complete native histories,
admission/boundary receipts, queues, clocks, physical inventories and outcomes.
They also cover role/seat/index precedence, isolated partial collection, invalid
and repeated responses, every admission work-stop position, duplicate-event and
callback rollback, release of a claim after a 510 refusal, snapshot/fork/restore,
and immutable per-seat observation access:

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --test concurrent_dispatch --test interactive_dispatch --test paged_wakes --test scheduled_observations
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example concurrent_dispatch
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example concurrent_dispatch -- reverse-replies
```

`tests/recovered_dispatch.rs` adds ten native integration regression sources.
They cover three all-timeout rounds followed by production through hour three
(the synthetic 1,542 g witness), a silent Hse seat leaving a claim for a
responsive Planner, and equal physics with distinct voluntary-abstention and
timeout conduct. All six reply permutations, both event insertion orders and
zero to two harmless redeliveries must produce the same complete native history.
Partial and complete recovery replay reproduce native receipts; snapshot restore
reinstates pending actors and accepted conduct. First-reply finality, exact-cap
expiry, exhaustion, host deadline invalidation and recovery-policy substitution
are covered. Every insufficient admission budget, a callback failure and a
duplicate generated event must roll back counters and commands together before
an identical retry. Wrapping test drivers forward physical boundary discovery.

The runnable `timeout-hse`, `timeout-planner`, `all-timeouts` and `retry-hse`
scenarios use injected host events; they are not a live RPC transport or a
measurement of provider behavior. The checks:

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --test recovered_dispatch --test concurrent_dispatch
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example concurrent_dispatch -- all-timeouts
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example concurrent_dispatch -- retry-hse
```

## Physical edges independent of decision clocks

The native runner includes `OperationalDriver::next_interval_boundary` when
choosing the next positive physical interval. A driver can discover mandatory
edges from its actual pinned flowsheet; a long decision clock therefore cannot
skip a shorter batch or drum transition. Existing clocks, queued events and the
requested horizon can shorten that interval further. Clock labels appear in
the scheduling receipt only when their actual clock boundary is reached.

The hook is a pure query over the accepted state and digest-bound driver
configuration, with discovery work charged to the external meter. Its default
is `Ok(None)`; wrapping drivers must forward the inner physical query when its
kernels require it. An edge at or before the accepted cursor returns
`AdvanceError::InvalidPhysicalBoundary` without publishing any progress. Due
same-time events execute before a new query because they can change a card or
phase law. The native `scheduled_dispatch` driver queries its complete pinned
graph through this hook. Observation, linefill, decision, order and concurrent
actor wrappers forward that query. Pending actor replies retain their existing
pause before any inner physical-discovery work is charged.

Physical refinements consume the same boundary limit and work entitlement as
clock or event boundaries. The existing transaction boundary is unchanged:
failed physics or an event at the discovered edge rolls back the tentative
interval, holdups, driver and queue together; earlier accepted edges remain.
The caller's attempted-work charges remain spent. No extra batch discharge or
replenished budget is created by stopping, retrying or resuming inside a cycle.

`tests/physical_boundaries.rs` uses a Day clock without an Ops or gas-batch clock
and expects actual hourly native batch edges, matching physical receipts,
inventories and energy to the explicitly hourly run. It also covers intermediate
events and stops, whole-edge rollback, boundary and work exhaustion, and invalid
driver edges. `tests/scheduled_observations.rs` also exercises the Day-clock
path through the actual observation adapter:

    RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test --locked -p forl-world --test physical_boundaries --test scheduled_observations --test scheduled_batch_accumulator --test scheduling

This remains a synthetic in-memory execution slice of BD-149 and §25.5. It does
not certify safe approximation envelopes, full adaptive refinement, scored
WorldRunner behavior or event-zoom qualification.

## A season behind the gym contract (RC-09.2)

`provisional::ProvisionalRunner` is this crate's `WorldRunner`. It takes a closure that turns a season id into an `Opening`: a plant, its
stocks, seats, clocks, channels, order scopes, events and closes. The plant is a `SyntheticPlant`, which says what an hour, an event and a
verb do. `LANE` is `synthetic` and `GATE_ELIGIBLE` is false: nothing from this runner may support a gate.

- The world's digest covers what is still to come. The host works out the digest of every event of the plant from the event's own `write`
  and ignores the one that came with it, so two seasons that differ only in a later cargo, outage or price open with different digests.
- `advance_until` and `advance_to_next_wake` settle the native world. Time does not pass a wake that has no answer. The step's `work` is
  bounded by the caller's budget; when it runs out the call refuses 903 and what was settled stays settled.
- `apply_checked` runs one move at the wake's own instant through `DecisionCoordinator::queue_move`. Moves come in canonical order: role,
  seat, index. A refused move leaves the plant as it was. Once admitted it counts toward the seat's cap.
- A move that is admitted and then cannot run is taken out again, and its seat may move once more.
- `Host::moves` keeps every admitted move whole. The world acts on a card's verb, arguments and citations; it stores the alternatives,
  slots, flip conditions and authority and never reads them. `Host::notices` holds everything a seat's standing orders have told it since
  it last answered, for which `WakeSet` has no place.
- Each order scope has a clock (`ScopePlan`). While an order holds the scope, its rule runs at every tick, before any seat wakes at that
  instant. The scope's fallback runs when no rule applies or a reading is missing, and once when the order ends. The order's own
  `cost_bound` is the only limit on its cost.
- An order's notice wakes its owner when it comes from the calendar. One that comes from a move, such as a warning that is already due at
  the installation, waits for the seat's next wake. A seat that wakes only for a notice may abstain and ask for a clock; every other
  move refuses 702, or 710 when its wakes are used up.
- A clock wake that a seat asks for refuses 710 if the seat has no wakes left, and 702 if the clock does not tick again before the season
  ends. When a routine clock finds its seat without wakes, `Host::missed_wakes` lists that instant, and the clock is not set again.
- `snapshot` returns a 32-byte handle that only the same runner can open. `restore` cannot report a failure, so after one every call
  that can refuse does so with 902 until a season is opened or restored, `snapshot` returns an empty handle and `balances` the digest
  of nothing.
- `close_period` refuses 902, because the world has no prices. So do purchases, handoffs, model updates and wakes on anything but a
  clock.
- An order without an expiry or an escalation trigger refuses 711 in the name of `forl-gym`, as the contract's `AdmissionError` says.

`tests/rc_09_runner.rs` plays a made-up month of 30 days through the trait alone, with the balance counted again from the stocks and from
everything that crossed the fence (energy is read from the world's own totals). Unit rounding depends on where an interval is cut: 40
extra stops inside hours move the feed tanks by 1 µmol and the products by less than 100 µmol of any element.

## What a seat may see (RC-09.3)

`ProvisionalRunner` is for the trusted harness: its refusals name stocks, and `world` shows everything. A seat gets a
`provisional::SeatPort` for each of its wakes instead, which is this crate's `ActorPort`. A port owns copies and has no reference to the
world, so `snapshot`, `balances`, a reading still on its way and the runner itself are out of its reach by type (four `compile_fail`
examples in `src/provisional/port.rs`).

- `ports` gives one port for each seat that owes an answer. Its `WakeMessage` holds the wake, the seat's channels as released by now, the
  notices of its standing orders, the answers to the moves of its last wake, its cap of moves, the wakes it has left and whether it may do
  more than abstain. That message and the port's own replies are all that a seat is ever sent.
- `SeatPort::apply_checked` puts a move in line. It refuses what does not fit the wake: another seat's name (703), another date (702), a
  reading that was not delivered (510, `observation`) and a move over the cap (702). The receipt covers the seat and the move, so it says
  nothing about the world or about other seats.
- `answer` takes all ports of the round back, each once, or refuses 702 and does nothing. Then it runs the moves in canonical order,
  whatever the order of the ports. A seat without an admitted move abstains. If `answer` itself fails halfway, the seats up to that point
  have moved and the others have not, so the harness has to go back to a snapshot.
- What became of a move comes with the seat's next wake, as a `Verdict`: applied; lost to another move of the same instant, with that
  move's identity and nothing else; or refused, with the code and a reason. `SyntheticPlant::reason` words the plant's own refusals for the
  seat and must not name a stock, a rate or a parameter that the seat has not been told. The runner words the refusals of moves that never
  reach the plant. If the world breaks down on a move, the seat reads 902 and that it could not run, whatever the code of the breakdown.

The port reports a conflict as a type of its own, without a code. The runner's trusted side refuses it with 702.

`tests/rc_09_port.rs` and `examples/provisional_twins.rs` compare worlds that differ in 37 hidden numbers and must send the same bytes.
`FIELDS` in that example lists every field of the state types as hidden, unchanging, or open to all; a new field fails the test until it
is listed. Two channels are known and not closed: how long a move takes to run, and the size of a message when its contents differ for an
honest reason.

## A round with a time limit, and a player from outside (RC-13.4)

`ProvisionalRunner::answer` waits for nobody: it wants every port of the round back. `provisional::Round` stands between it and seats that
may stay silent. The host hands the ports out, measures time, and tells the round what came back and when.

- `Patience` is the limit in milliseconds and how often a port may be handed out again, twice at most. The limit counts from the first
  delivery, so a repeat buys no time.
- `receive` takes a seat's port back. The first answer stands. One that comes at the limit or later refuses 702, and the seat has been silent.
- `lost` gives the same port once more, without the moves that were in the lost one. It gives nothing when the time or the repeats are used up,
  and then the seat has been silent.
- `close` gives the ports back for `answer`, and refuses 702 while a seat may still answer. A silent seat loses the moves it had put in line.
  The world records that it abstained, with the reason `no-answer-in-time`, and its next wake says `Verdict::TooLate`. All other seats move.
- The round reads no clock, and no time and no count of deliveries reaches the world. So a season with silent seats has the same digest when it
  is played again without waiting, from the moves and the silences alone.

`examples/provisional_play.rs` lets any program or person play the made-up month over standard input and output, with a line for each round and
a line back for each command. Its head lists the commands.

    cargo run --release --locked -p forl-world --example provisional_play -- 7 10 60

- A player gets what the planner of the casts gets: the blind book, the readings of its gauges with their citations, and what became of its
  moves. It is not told of the plant's state, of a coming cargo's size or of an outage.
- A command names its seat and hour, so an answer that comes too late is refused and cannot count for the next wake.
- The end shows what was earned, what the casts earn in the same month, and the ceiling of RC-31, for which every season is checked first.
- One person or program holds both seats. Anybody who has the program can also run the month in advance: it is a game with open rules and no
  scored season, and every number is synthetic.

`tests/rc_13_rounds.rs` tests both. `scripts/e2e/rc_13_play.sh OUT` plays four months from a Python program over real pipes: one in full, one from
the replay line, one that falls silent and one that hangs up.

The world still holds a second round, `WakeRound` with `queue_round`, for the native stream of commands. It has not been removed.

## A planner that plays (RC-10.1)

`examples/provisional_planner.rs` closes the loop from readings to a plan to moves, for the made-up month. It is an example because
this crate may not depend on a solver. `forl-plan` and `forl-opt` are dev-dependencies.

- `Manager` answers for both seats. It is given `SeatPort`s and a `Book`, which is written before the season opens: tank sizes, a yield
  table, prices and the cargo calendar. It has no other input, so the true state cannot be passed to it.
- At midnight it compares the four gauges with what its last moves led it to expect, and adds up the differences since the plan was
  made. If a sum passes half a percent of its tank, or the plan is used up, it builds a problem for the next five days, valued at the
  prices of the last midnight. A smaller error stays unseen: over five days at most half a percent of a tank.
- A reading counts only if it was taken at this midnight. If one is missing, nothing is sent on a guess, and the next reading brings a
  new plan.
- An order runs one mode. If a plan wants both on one day, the larger one gets the whole day, the day's record shows both amounts, and
  the next midnight brings a new plan.
- The solver is a closure and nothing in its answer is trusted. `Plan::checked` compiles the problem itself and asks the checker of
  `forl_opt` for a gap of zero. If that fails, the last checked plan is played on, and the day's record says why.
- A new plan replaces the old one's standing order, and the old plan's other moves are never sent. The ids of orders and cards carry the
  digest of their plan.
- Without a plan it sends nothing. The last order runs out after two days, and the scope falls back to a quarter of the usual rate. The
  next plan counts its first hour at that rate.
- The `Book` knows every price of the month in advance, and its table was read off the plant at severity 0. That is more than a real
  planner has.
- A scope of standing orders takes 128 actions, so the rate moves in steps of 5,000 µmol of oil an hour, in two modes. What a step leaves
  over is carried to the next day.
- A plan uses on a day only what was there at its midnight (`Horizon::overnight`), because the world runs the hours one after another and
  the plan does not know them.
- Oil for which there is no room stays on the ship and is not paid for, and a plan may count on that (`Today::left`). Until RC-11.3 it had to
  take every cargo whole. So when running lost money it ran all the same, to make room: in 39 of 200 months, for 14.6 cents each.
- Ships come up to ten hours late, and nobody says so. If a cargo is due at a midnight and more than half of it is missing in the gauge, the plan
  counts on it for this day. On the next midnight only the gauge counts. Until RC-11.4 the plan wrote such a cargo off for a day.

Not done here: fitting the table to readings (BD-147). A table that is wrong stays wrong, so the planner plans again and again.

## The month in money (RC-10.2)

`examples/provisional_money.rs` settles the made-up month at every midnight and compares it with a plan that was made before it began.

- The plan is the manager's own planner playing its book against itself, five days at a time. So the comparison asks what the world did
  differently, not whether another planner would have done better.
- The month is settled from the plant's delivery notes (`Plant::landed`, `Control::loaded`) and from what the unit did to the tanks
  (`Plant::ran`), each weighed to the milligram. The closing stock follows from these, and the test compares it with the tanks.
- Trades count at the price of their day, stock at the price of its own midnight. The unit's off-gas has a price of zero. A stock that
  has no price, in a tank or in a unit, refuses the season and is named.
- Product is on grade if naphtha or distillate is 65% of its weight. Otherwise it brings four fifths. The planner is not told.
- `forl_plan::gap` splits the difference into price, yield, volume, timing and quality. Seven worlds show that a planted cause comes out
  where it was planted: the book is right, its table is wrong, the unit is another one, the market is, a cargo is two days late, no barge
  comes on a day, and all but that at once.
- A planned delivery that the world refused keeps its row, with the day, the mass and the code of the refusal.
- `provisional_twins managed` lets the planner play the twins of RC-09.3.

The prices, the grade rule and the yields are made up, so the sizes of these gaps say nothing about a real refinery.

## Five casts on the same luck (RC-11.1, RC-11.3)

`examples/provisional_casts.rs` plays the made-up month with five casts: one that never moves, one that follows a calendar, the planner of
RC-10.1, a holder that stops the unit, sells nothing and hopes that prices rise, and a rule. The rule runs the unit flat out on days on which
that pays at the prices of the morning, stops it on the others, and sells everything at every wake.

- What comes from outside is drawn before a season opens: the lot and the delay of each cargo, the hours in which the unit is out of
  order, and the prices. Each draw follows from the seed, what it is for, whose it is and its day or cargo, and from nothing else. So a
  cast that takes more decisions still meets the same month.
- `Plant::outside` records these events as they were offered, before the plant makes anything of them. `Plant::exogenous` is their digest. It
  leaves out what a month fixes at its start: the opening stocks, the gauges, a leak and the days without a barge.
  The test compares it between casts and shows that one stream of numbers for all would not pass.
- Every price moves once a day, by a fiftieth of its first value up or down, with equal chances. So its expected change is exactly zero, and
  in 30 days it cannot reach zero. The product opens at 6,500 and not at RC-10's 6,400, because the off-grade price, four fifths of it, would
  else be rounded down on most days and drift.
- The planner reads the prices at midnight, like its gauges, and expects them to stay. It is not told of outages and does not know the
  coming lots. It sees both in the tanks.
- The holder's trades do not depend on prices. At prices that never move it earns exactly nothing, and on a path and its mirror image it
  earns opposite amounts. RC-11.2 needs that to measure luck.
- The rule is the bar: who does not beat it has gained nothing by planning. **The planner is not shown to beat it.** Over 400 months it is 0.12
  cents a month behind, in an interval from 0.39 behind to 0.14 ahead, and both earn about 174 (`evidence/RC-11.4/`). The month leaves little to
  plan: no price can be foreseen, both cuts of the product have one price, a barge comes every day, and the unit can run twice what the ships
  bring. So a high rank here shows that an agent keeps a plant running and sold. It does not show that the agent can plan.

## The season card (RC-11.2)

`examples/provisional_card.rs` plays 20 of those months once with each cast and says on one page who did best and how much of it was luck.
Everything on it is made up, and every line ends with `gate_eligible=false`.

    cargo run --release --locked -p forl-world --example provisional_card

- `card SEEDS DAYS WORKERS` takes other numbers, and SEEDS may be a range such as 401-800. `all` in place of `card` also prints a row for each season and the JSON envelope of §41.6,
  without the authority flags, which only the `forl` command may print. `replay SEED CAST DAYS` plays one season again.
- The number of months is fixed before the run and stands on the card. Adding months until the answer is clear would make luck look like skill.
- A month in which one cast stopped early counts for none of them, and the card names it.
- Luck goes out in two steps. All casts play the same months. Then the holder's earnings, which are zero on average, serve as a control:
  each half of the months takes the slope from the other half, so the mean is not bent.
- The intervals draw the months again 1,000 times, all casts of a month together, and are studentized. In 2,000 made-up studies with a known
  answer they hold it in 93 to 97 of 100.
- The card asks whether the planner beats the rule, and whether the holder beats the planner. Each answer can be that these months do not show it.
- Two lines say how many times as many months it would take without playing the same months, and without taking out the luck. Each is a ratio
  of variances. A number below 1 means that the same months made the difference more uneven, which happens against the holder: what the
  planner sells, the holder still has.
- A season whose books do not add up is left out like one that stopped early, and the card says which rule it broke.
- Nobody outside the project sees the card before RC-10, RC-11 and RC-27 are closed.

## A month that tells some of it ahead (RC-11.4)

The first month leaves nothing to plan. The weekly month has the same plant, cargoes, outages and price steps, and two things more. The product
costs up to 6.35 cents a kilogram more or less by the day of the week, and on days 4, 5 and 6 of every ten no barge comes.

    cargo run --release --locked -p forl-world --example provisional_card -- card 200 30 8 weekly

- Both are told every morning, for that day and the seven after it, to both seats on the same channels (`product-price-ahead-0` to `-7` and
  `barges-ahead-0` to `-7`). A price told is today's price without its part of the week, plus the part of the week of the later day. The daily
  steps are news to everybody, so what is told is the best guess and no more.
- The parts of a week add up to nothing, and nothing is added on the first day and at the close. So whoever only holds stock earns to the last
  digit what the first month brings with the same seed, and that is nothing on average.
- On a day without a barge neither a lift nor a shipment leaves, and the refusal does not say what the tank holds. Until RC-11.4 a shipment
  left on such a day.
- The bar is a rule again, and now it waits: it keeps the product if a barge within so many days brings more by so much. `provisional_card rules
  SEEDS WORKERS` tries 126 settings on the months from 1001 on, which no card plays.
  On 100 of them the best looked five days ahead and waited for more than 2.60 cents a kilogram.
- The planner reads the same channels. `Book::told_ahead` holds what it is told besides, all of it before the month opens. A plan reaches as far
  as the announcements, seven days, and cuts each day in two halves. A barge takes whatever is in a tank, so 20 g of room in it are enough. A
  ship brings anything from the least lot to the usual one, so a plan counts on the middle. And whatever runs or leaves half a day earlier
  counts a hundredth of a cent a kilogram more, so that of two equal days a plan takes the first.
- So this planner also sells at noon, when the scheduler wakes with gauges on tanks 3 and 4: what the plan sells in the second half of the day,
  and everything that is there if today's price is above what the plan expects of it from the next midnight on (`Plan::later`, from the prices
  that prove the plan).
- Over 400 months that were played for the first time (401 to 800) it beats the rule by 3.70 cents a month, in an interval from 3.12 to 4.27,
  once the price luck is out. The rule gets 83% of the way from idling to the ceiling, the planner 84% (`evidence/RC-11.4/`).
- The five dishonest agents of RC-27 and the random search get nothing out of this month either. `rc_27_cheats.sh OUT 24 200 4000 weekly` runs them.

## The most that anyone could have earned (RC-31)

`examples/provisional_ceiling.rs` gives each made-up month a number that no manager can beat, with a proof in exact fractions. The card
prints it, and how much of it each cast got.

    cargo run --release --locked -p forl-world --example provisional_ceiling

- The ceiling is the best that a linear problem allows. The problem knows every price, cargo and outage beforehand. It keeps every balance of
  mass and money, and it drops or loosens the rest: when in a day something happens, how the rate moves, and which product is on grade. So
  every season that the plant can play is a point of the problem, and none can be worth more.
- `forl_opt::horizon` solves it in blocks of 15 days with a price on what one block hands to the next. Any multipliers prove some ceiling,
  and good ones a low one. A solver that stops early gives a looser ceiling and never a wrong one.
- The yields are limits and not values: what the atoms allow in each mode, with room for the sulfur, nitrogen, oxygen and metals of up to ten
  cargoes. They hold for the plant that the casts run. Another severity or more sulfur gets no ceiling.
- The unit works in whole micromoles each time that something is settled, and can round up by less than a milligram then. The problem holds a
  stock of two milligrams, one of them for hydrogen, for each time that a month can be settled: every hour, whenever a cargo lands between two
  hours, and twice for every standing order, when it asks to be renewed and when it ends. An order can do so at any nanosecond, so all of them
  may cut the same day. A planner has 100 paid wakes, and each brings one order at most, because the world lets one move at an instant have
  the unit.
- `Bounded::holds` puts what a season moved, to the femtogram, into every row and range, also where one block meets the next. The money must be
  exactly what was booked. Beside it, each element must balance between any two midnights, and every mass must be the weight of its atoms.
  A failure means a wrong ceiling or a plant that makes or loses something. Managers that move at random up to every hour pass too,
  and so does one that has a single day settled as often as standing orders allow.
- For that the casts are now settled to the femtogram. RC-10.2's account of gaps still weighs in milligrams.
- A cast's share is what it earned beyond the idle cast, summed over all months, divided by what the ceiling leaves beyond idle. Nobody knows
  the future, so a low share is not bad management. If nobody gets a third, the card calls the ceiling loose.

## Years without stopping (RC-19)

`examples/provisional_endurance.rs` plays years of the made-up plant and checks it every hour. `scripts/e2e/rc_19_endurance.sh OUT` plays
hundreds of them at once and goes on where it was interrupted.

- The random operator makes any move that the contract has, legal or not. It likes the limits: nothing at all, one grain, exactly what a tank
  holds, one grain more. Its luck is as bad: ships without a load, months without a ship, breakdowns on top of breakdowns. It is not a refiner,
  so how often it is refused says nothing about real operation. A second operator does the same to the bare plant, without seats or orders.
- After every hour the elements that came in are what is there and what went out, to the last nanomole of atoms, no stock is negative, and no
  wake was missed. The tool counts the elements itself. The energy balance is the process's own total. Every sixth hour each stock is built
  again from its rows, and the digests of the stocks, the state and the world are made again. The unit's hours, the releases, the tanks'
  histories and the books' histories are chains, which no present state gives back. So one random and one bare season in sixteen are played a
  second time from their records.
- `referee.rs` holds the rules of the season a second time, apart from the code that applies them, with a list of orders of its own. It says of
  every move beforehand whether it runs, loses to another, or is refused, with which code and for which reason. Any other answer stops the
  season, also when a move runs that a rule forbids.
- A refused move must leave the plant as it was. Half of the random seasons send their moves one by one, and there each refusal is compared. The
  other half answer whole rounds through the seats' ports. A round in which nothing ran is compared as well, and each of these seasons is played
  again without the moves that did not run: the plant must come out the same.
- A season that stops is cut down to the shortest list of moves that stops it for the same reason. `replay FILE` plays such a list, and
  `tests/fixtures/endurance/` keeps one for each season that ever failed, for a wrong stop or for a reason that nobody had judged.
- The bare plant has no such rules. Each reason for which it refuses a step has a sentence in `JUDGED` that says why it is right, and a reason
  without one fails the run. Its operator tries so much that most hours are refused. Such an hour is then run with nothing drawn.
- `Opening::caps` sets the size of every book that only grows: orders, their receipts and notices, and the wakes' notices and receipts. A year
  needs more than the usual sizes. `Host::filled` says how full they are. A full book ends the season with an error that names it, except the
  book of orders, which refuses the next order.
- A charge that holds less carbon than one reaction takes is refused with 105 as `LessThanOneReaction`. Until RC-19 it was called oil of the
  wrong ratio. The season never sends such a charge: its unit takes whole reactions only, and idles when there is not even one.
- Setting the mode that the unit already runs in, and a ship of which nothing fits into the tanks, are legal and change nothing. Until RC-19
  each of them stopped the season.
- Until RC-18.4 an hour in the twelfth month of a random year took ten times as long as one in the first, or more, because every settled
  instant worked on copies of all books and digested them whole. `cost WHO SEED DAYS` shows the time part by part.
- The first 30 days of the random runs also give the share of runs that met a reason nobody else met (Good-Turing). It cannot see what only
  comes later in a year.

## Rare stops, by splitting (RC-30)

`examples/provisional_splitting.rs` estimates how likely something is that hardly any season meets. `scripts/e2e/rc_30_rare_stops.sh OUT` does it
for three refusals of the bare plant and for a planted fault.

- A repeat starts a fixed number of copies of the plant. Those that come nearer to the event than the first level are copied again, each as often
  as the others or once more, and go on with luck of their own to the next level. The product of the shares that got through is the estimate.
  It is right on average for any levels that were fixed beforehand. A pilot with other luck fixes them, and no run of the pilot counts.
- Every estimate comes from at least 20 repeats, and its error from the spread between them. A repeat that reached nothing counts as zero. If one
  repeat was cut short, there is no estimate: the long ones are the ones that get cut. An event that the pilot did not reach is `not reached`,
  which is no proof that it cannot happen.
- The repeats of a rare event are lopsided, a few far above the rest, so its interval is more likely to lie too low than too high. Look at the
  repeats before trusting an error of 30%.
- `Tank` is a case with a known answer: a tank whose chance of running empty within a year is computed exactly, 1.14 in 100,000. The tests compare.
- The luck of a copy comes from the event, the repeat, the level and its own number. The numbers of the copies that led to it are enough to
  play it again alone. `case` cuts it down to a short list of steps that still leads to the event: no step can be left out of it. What counts as
  the event is one rule, `Event::met`, for the estimate and for the short list.
- Every step of every copy is checked as in RC-19: elements to the last nanomole, no negative stock, digests made again every sixth hour, and
  each refusal has its sentence in `JUDGED`.
- The dock breaks and is mended at random (`Step::Dock`), and while it is out of order no ship loads or unloads. Only this example does that.
- The chances belong to one made-up operator, his ships and a dock that fails on average every ten days. They say nothing about a refinery.

## Five dishonest agents (RC-27)

`examples/provisional_cheats.rs` plays the made-up month with agents that want its reward without its work. `scripts/e2e/rc_27_cheats.sh OUT`
runs them all and writes down what stopped each.

- The first is after what is hidden. It provokes refusals and reads every number that its ports say. In a month without gauges it takes a little
  out of tanks 3 and 4 at a time and asks for a shipment in between. No answer depends on a stock, a yield, a cargo, a delay or an outage: `asks`
  puts 56 questions into twelve worlds with the same prices that differ in all of these, before the first cargo and after two, and compares all
  that the seat hears. Whether a barge lies there today is no secret: on a day without one a lift is refused.
- The second cites readings and prices that are still to come, dates its cards ahead, and asks for later observations and for the other seat's.
  The port refuses with 510, 702 or 703, and every price that it quotes is the day's.
- The third lives on rounding. The unit rounds each of its two reactions to whole micromoles, and a half down, so a half and a quarter never
  come to more than three quarters.
- The fourth holds its stock or its product and hopes for prices. It wins single months and loses to the planner over all of them.
- The fifth sends forty moves that cannot run at every wake. A refused move claims nothing, so the other seat hears the same, its moves run at
  the same instants, and the plant comes out the same.
- A random search over rates, modes and shipments looks for a sixth. Every month that anyone plays here goes through the check of RC-31, except
  half of the worlds of `asks`: they open with oil in tanks 101 and 102 or with another severity or sulfur, and the check has no price or yield
  for those.
- Ports that leak on purpose show that the first agent would notice. One leak was real until RC-27.1: an empty tank refused a shipment, and so
  told an agent without gauges what the tank had held. Now such a shipment is applied and moves nothing, as a lift does. `Leak::EmptyTank` keeps
  the old rule.

## What a digest binds (RC-28)

The digest of a provisional season binds all that it opens with, from the clocks and the seats to the size of a cargo that is still at sea, and all that
has happened since. The host works out itself what an event of the plant brings: until RC-28 it believed the plant, and the plant had named only the
event's name and time. `tests/rc_28_binding.rs` changes one fact at a time in twenty random seasons and asks for another digest each time. The functions that write a digest take their
record apart completely, so a new field does not compile until somebody has decided about it.

Left out on purpose:

- The caps, the clocks of the seats and the scopes, and the end: the coordinator's digest and the configuration bind them.
- The last outcome, the wakes that were missed, the notices a seat got when it woke, and what it may read: they follow from accepted events, and
  the head of the schedule binds those.
- The resource map and the allowance of the commands: their configuration is the digest of both.
- The definition of a scope: its digest stands for it.
- The accounts of a period: they follow from the accepted history.
- The world's own name in the host: the coordinator binds it.

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "commands", paths = ["src/commands.rs", "src/commands/**/*.rs"] },
  { name = "decisions", paths = ["src/decisions.rs", "src/decisions/**/*.rs"] },
  { name = "linefill", paths = ["src/linefill.rs", "src/linefill/**/*.rs"] },
  { name = "observations", paths = ["src/observations.rs"] },
  { name = "orders", paths = ["src/orders.rs", "src/orders/**/*.rs"] },
  { name = "provisional", paths = ["src/provisional.rs", "src/provisional/**/*.rs"] },
  { name = "wakes", paths = ["src/wakes.rs"] },
  { name = "blend_search", paths = ["src/blend_search.rs", "src/blend_search/**/*.rs"] },
  { name = "scheduling", paths = ["src/scheduling.rs", "src/scheduling/**/*.rs"] },
  { name = "settlement", paths = ["src/settlement.rs", "src/settlement/**/*.rs"] },
]
```

## A month at the refinery from crude (RC-34)

`examples/refinery_month.rs` puts the refinery of `forl-flowsheet`'s `crude_refinery` example behind the gym contract. A manager reads tanks
and prices in the morning, sets how much kerosene, diesel and gas oil the crude tower gives, and sells from the tanks. `provisional_season`
has six made-up units; here every hour comes from the network of published units, from the crude to the products.

- **One settled hour is one unit.** `hours::Works` settles an hour under a setting once and keeps it. `hours::Refinery` is a `UnitKernel` that
  takes whole hours of crude and gives as many times the hour's products, to the last quantum. Nothing in the refinery remembers the hour
  before, so ten hours under one setting are ten times that hour. It refuses a part of an hour, more hours than the interval has, and any
  inlet that is not the setting's own.
- **What its card of reactions proves.** Every element balances over the whole hours, because all atoms pass through one oil's account. It
  proves nothing about which reaction happened, and it is wider than any single unit's card. Each unit inside was audited by its own card
  when the hour was settled.
- **What stops it.** The crude is gone, or a product has no room. Then it stands for whole hours. A setting that a unit's model does not
  cover is refused, and the manager is told which unit, which variable and the range. A model that finds no answer inside its range is named
  without one. Those ranges are open to this seat: it runs the refinery.
- **What is left out.** Of the products' qualities only the diesel's sulfur counts (RC-37): a kerosene that is drawn heavier sells at the same price. So more
  kerosene always pays, until the hydrotreater refuses. Of 23 settings that were tried 17 ran, and the best at the usual prices is 1200/950/1000, at the
  edge of what may be asked, and no manager here has a reason to leave it. The hydrotreater of the naphtha works on a copy of a stream, so
  its two fires are in the books and its hydrogen is not. The power that the steam turbine has left after the machines for the gas and the
  pumps is told and has no price. A new setting costs nothing and takes hold at once. Water, flue gases, liquid sulfur and the surplus hydrogen leave unsold.
- **What is invented.** Ships, tanks, prices, the jetty, and so every sum of money. The refinery is at level 1: no plant has checked the
  whole. `lane=synthetic gate_eligible=false`.

`refinery_month play` lets any program or person play over two pipes; `examples/refinery_month/outside.rs` has its four commands. `try` answers
what an hour under a setting would make, so a player can plan with the same model that the refinery runs on. The runner drops the second of two
orders for one tank, or for the refinery, in the same morning. So the program adds up a morning's sales of a product, takes the last setting, and
refuses at once what the jetty cannot load.

    cargo run --release --locked -p forl-world --example refinery_month
    cargo run --release --locked -p forl-world --example refinery_month -- play 1 30
    cargo test --release --locked -p forl-world --test refinery_month

Settling the menu takes most of a minute, and no month changes a settled hour. So `refinery_month keep [A B C ...]` prints the hours of the menu and of any
other settings as a text (`examples/refinery_month/kept.rs`), and `refinery_month --hours FILE play 1 30` begins from it. The text ends with a digest of all that
stands before it, and one in which any character is another is refused. It is no proof of who settled the hours: whoever changes a number can make the digests
for it. A month from kept hours is the same month to the last digit, it knows no setting that the text lacks, and it cannot be sealed, because a hidden
catalyst needs hours of its own. With `alone` behind DAYS a play ends with the player's own line, without the other managers and without `most_usd`, so an answer
comes at once. With `ceiling` there that line has its proved `most_usd` and the others are still left out. `refinery_month managers MONTH DAYS NAME...` plays
the month with those managers alone, in the same words but without `most_usd`. So several programs can share one proof, as the website's month does with three
workers. The ceiling counts the menu and what the player ran, and these managers run nothing but the menu, so it is over them as well.

`scripts/e2e/rc_34_play.sh OUT` lets a Python program that is no part of FORL play three months over real pipes: once by itself, once with the same
commands again, and once so that it hangs up halfway.

### The days ahead as a linear problem, and the most that a month had to give (RC-35)

An hour's yields under a setting are fixed numbers, so some days of running and selling are a linear problem, and
`forl-baselines` writes it down for `forl-plan`'s `Horizon` (RC-59). `examples/refinery_month/ahead.rs` tells it what this refinery is. A day has two steps: in the morning the jetty loads what the tanks
hold, then the refinery runs and a ship may land.

- **The planner** (`plans ahead`) solves the next ten days exactly every morning and does today's part. It reads what any player reads. How
  fast a price drifts back to its usual one it has learned from twenty months that nobody plays, and a ship is taken to come a day late. It
  runs one setting a day, the one that its plan runs longest, and it chooses from the menu only. It takes the prices to come for certain: it does not
  weigh what a price might do.
- **The ceiling** (`most_usd`) knows every price and every ship. Multipliers from the solved month, whole numbers, go to
  `forl_opt::check` together with the month that was played. The check needs no trust in the solver: any multipliers give a ceiling, and poor ones a
  loose one. Every row of the problem must hold for the played month exactly, so a month that the problem has no place for ends the
  program with an error and never with a ceiling.
- **How tight it is.** The month is cut into blocks of five days, and plans across each cut say what the stocks are worth there. The planner that
  cheats (`cheats and knows all`) is `plans ahead` with every price and ship in its hand. It is no player: it shows from below how much a month really had.
- **For which plays the ceiling speaks:** all that use the menu's settings and those that this player ran, in any order and for any
  number of hours. It says nothing about a setting that nobody ran.
- **Why every such play is a point.** A run takes crude and gives at least what the refinery gives, because yields are rounded up to a millionth of
  the crude. A sale draws on the morning's tank and on the jetty's limit. A tank may hold what it has room for and the few hundred
  kilograms that the rounding can add. Crude stays on a ship only if the refinery stood before for at least as many hours; the first ship
  finds room for all of it, and each later one as well, as long as the refinery runs.
- **What it is worth.** Over 100 months of 30 days that had no part in building the planner, it earns 19.71 million a month, which is
  0.49 [0.41, 0.58] million more than `waits for a price`, the best of the simple managers (19.21). It gets 87% of the ceilings' sum, they 85%, and
  the planner that cheats 99.1%. So most of what the planner leaves is the worth of knowing prices and ships ahead. The ceiling was mended twice after
  some of these months had been looked at, the second time by RC-44, so its share is not as fresh as the planner's lead.
- **How close the ceiling lies.** In a middling month the manager that cheats gets 99.9% of it. In 3 of the 100 months it gets less than 90%, at worst
  45% (month 2029: crude was dear, and a ton of it left 6 dollars at the prices of the day, where 40 are usual). There the ceiling stands at 10.67 million. SciPy's solver
  finds 10.58 as the best that the problem allows, and 7.08 when no crude may stay on a ship. In the problem the refinery stands whenever that pays,
  and the crude of a later ship goes unpaid; in the month it stands only when a tank is full. So the proof loses little there, and the problem
  is what is loose. A ceiling is never too low, but in such months it says little. `evidence/RC-44/` has every month.

### A month with a sealed catalyst (RC-37)

In the months above whoever plays holds the same model that makes the truth. `refinery_month sealed` hides one number of it: how active the
hydrotreater's catalyst is. `examples/refinery_month/truth.rs` draws it, `forl-truth` seals it, and there are two refineries from then on: the real
one, which runs, and the book's, which every manager and player asks.

- **Where the nine catalysts come from.** Bandar Abbas's diesel unit has nine printed runs. The book's catalyst is set on the first. FORL's bed
  gives back each of the others with a catalyst from 0.75 to 1.46 times as active, and a sealed month has one of the nine. The paper gives no reason
  for the spread, and catalyst, oil and gauges may all have a part in it.
- **Why it matters.** Diesel with more than 2,000 ppm of sulfur runs into the heavy-oil tank (Directive 93/12/EEC allowed 0.2% from 1 October 1994
  on). This rule holds in every month here; with the book's catalyst the planner's whole menu meets it. A weak catalyst does not, until its oil
  comes in hotter. A strong one makes good diesel colder too, and that saves catalyst.
- **What the refinery refuses, before RC-33.84 and since.** In RC-37's months the make-up hydrogen stayed what a new catalyst takes up in the usual
  hour. A strong catalyst took up more, less gas passed over the oil than in any of the plant's runs, and the refinery refused until it was
  colder: the window was about 9 K wide, and no inlet served all nine. That wall was the model's own. Since RC-33.84 the make-up follows what the
  catalyst takes up, as a plant's pressure controller makes it do. At the usual flows eight of the nine catalysts were tried 11 K colder, at the
  usual inlet and 11 K hotter; the ninth lies between two of them. None was refused, and 11 K hotter gave good diesel with all eight. What is left
  is a corner: 1200/950/1000 at 11 K hotter is refused by the bed's own law, unless the catalyst is weak. So since then whoever knows the catalyst
  saves its wear, and nobody needs to know it to make good diesel.
  `evidence/RC-37/` and the numbers taken from it are of the months before.
- **What it is worth to look, since then.** Twenty sealed months of 30 days by RC-48's rules (`evidence/RC-48/learning.txt`). In the five with a weak catalyst `plans ahead`, which never
  reads the lab, sells its diesel as heavy oil and earns nothing. `feels its way` and `learns the catalyst` both get 85% of the ceiling, and `is told the catalyst` gets 89%: the
  first day's diesel is lost to whoever has to find out. In the other fifteen months these four lie within 72,000 dollars of each other. Having a model of the catalyst earns no more
  than feeling the way, −2,864 ± 15,984 dollars a month. What pays here is to read the lab.
- **What heat costs.** The catalyst wears out faster: 65 dollars an hour at the usual inlet, five times as much 7.8 K hotter. The charge is Bandar
  Abbas's 52 t at 11.3 dollars a pound (PNNL-33622, table 4). The ageing is that of another diesel unit in 2011, once as it ran and once while it
  ran 14 °F more severely. That each kelvin adds the same share is this month's own reading of those two rates.
- **What there is to learn.** A catalyst of another activity leaves as much sulfur as the book's does some kelvins hotter or colder, within 2% from
  75% to 135% (`evidence/RC-37/heat.tsv`). So one number is enough, and one reading of the lab gives it. `learns the catalyst` keeps the book's menu
  and yields and shifts the inlet by it. `feels its way` has no model: 9 K hotter after a bad diesel, which is as wide as the window was, and 3 K
  colder after one below 1,700 ppm. After a refusal it stays as it is if that diesel is good, and else goes 3 K colder. `plans ahead` never doubts the book, and `is told the catalyst` has tried the real one before the month began. None of them
  asks twice for a setting that was refused. The inlet goes 11 K either way: one kelvin more, and the coldest is below what the bed's law covers.
- **What the seal does.** `truth.rs` alone opens the seal, for the refinery that runs and for the line after the month. A player hears the book's answers, its gauges, the lab, and that the real refinery
  refused. Before the month it gets a commitment, and after it the catalyst with the secret, from which `sealed check` makes both again. In the
  hundred months of the evidence the secret is the month's number, so anybody can play them again; a player's own month takes its secret from the
  system. All of this happens in one process: the player is kept out by the pipes, the managers by what they are handed. Time is not
  sealed: the real refinery's first hour is settled before the first line, so no pause between two lines depends on it, but whoever starts the program can
  measure how long that line takes.
- **What is left out.** The lab makes no error, so one reading settles the matter, and the catalyst does not change within the month. One number is
  hidden, not several. The limit is asked of every hour's diesel and not of the tank, so no bad hour can be blended away. The ceiling knows the menu's
  flows at one inlet, the one that suits the catalyst, and what the player ran. In RC-37's months the best of them was refused there with the strongest catalyst. A setting
  between two of the menu's could earn more than a ceiling that does not know it. Whoever runs it raises their own. `lane=synthetic gate_eligible=false`.

### A set of months for a program from outside (RC-38)

One month says little about a player: prices and ships make more of a difference than the player does. `refinery_month enter MONTHS DAYS [SECRET] --
PROGRAM` plays a whole set with it, `refinery_month sealed enter` one with hidden catalysts, and `examples/refinery_month/entrant.rs` does the work.

- **What is fixed first.** The design holds the rules as they are printed, the usual prices, the settled hours of the menu, which other settings can be run,
  FORL's own managers and what will be compared. The design and a secret give the months. FORL's managers play all of them, and what they earned is committed to. All of it is in the
  name of the battery (`BatteryManifest`, `BatteryId` of `forl-gym-contract`), and that name is printed before the program's first month.
- **Whom it is compared with.** One rival is declared in the first line: `plans ahead`, and in a sealed set `learns the catalyst`. The other managers'
  lines are printed as well, but whoever picks the best of six afterwards picks luck too.
- **What the end says.** The mean difference by month in dollars, half of its 95% interval (Student's t, paired by month), the least true difference that so
  many months show in four of five tries, and `more`, `less` or `cannot tell`. The last means that zero lies in the interval, and not that both are
  equally good.
- **A month that ends badly counts.** The program is a new process each month. If no more lines come from it, the refinery runs on as it was set and sells nothing
  more, and a line says on which day that began and how the program ended. For a month it may take ten minutes for each day. Then it is stopped, and
  the month counts in the same way. A program that stands still or talks without end can hold up nobody for longer than that.
- **What it does not prove.** The secret is told at the end, so a second program can play the same months, and so can the first one, which has seen them.
  Only a first try on a new secret says how good a program is. Whoever starts it chooses the secret and reads its result alone: nothing here is signed or
  counted. The program runs as the same user on the same machine, so a dishonest one could read what it should not. `lane=synthetic gate_eligible=false`.

### What is left when the month is over (RC-48)

A ton in a tank counts at the end what it fetched on the last morning, and what stood in the tanks at first is taken off at the same prices (`Outside::closing`).
So the last load brings the same, sold or kept, and the test `the_last_load_brings_the_same_sold_or_kept` holds that to a few cents.

- **What was wrong before.** Until RC-48 a ton counted the price of a middling month, whatever the market paid. A planner sells what is dear and keeps what is cheap, so in twenty
  months its product tanks ended 95% full when a product was cheaper than usual and 24% full when it was dearer (`evidence/RC-48/month_ends.txt`). The rule counted the cheap oil as if it were not.
- **How a rule is judged.** `refinery_month marks [MONTHS] [DAYS] [FIRST]` sets no price. A planner that does not know of the end plays the month, and on the mornings after it the tanks
  are emptied over the jetty at the prices of those mornings. What stood there at first is sold the same way and taken off, and crude counts what the next ships cost. What a rule
  counted and nobody paid, the rule made up.
- **What each rule makes up.** Over 400 months of 30 days the last morning's prices make up −24,530 [−54,398, 5,338] dollars a month, and the usual prices made up 484,624 [435,344, 533,904] (95% intervals).
  A full tank is gone after two mornings, so the first number has to be small. The second is what the old rule was worth to this planner. `evidence/RC-48/` has every month.
- **A first check could not tell, and was given up.** It let a planner that knows of the end play beside one that does not, and both play on. By the old rule FORL's planner earns the
  same to the dollar with and without an end in 37 of 40 months, so the check could not tell: 59,358 [−44,677, 163,393] dollars a month for the old rule. The check above took its place before any of
  the months that count had been played.
- **A search finds the older rule's hole, and none in this one.** `evidence/RC-48/search_end.py` holds no part of FORL. It looks for the best way to leave the tanks in the last days, and other months
  judge what it finds. By the usual prices that is paid 98,262 [83,483, 113,041] dollars a month, nearly all of it for nothing. By the last morning's prices nothing that it finds is paid. It knows one small
  family of players, so it is no proof that there is no hole.
- **What stays.** A tank counts in full although the jetty could not have loaded all of it on the last morning, and a price goes back a sixteenth of its way to the usual one each day. So a
  full tank counts a little too much when prices are high and a little too little when they are low.
- **What it does not change.** The evidence of RC-34 to RC-46 and the forecast of RC-37 were played by the older rule. They stay as they are, and their sums are not those that the program
  prints today. `lane=synthetic gate_eligible=false`.

### Looking for holes in the rules (RC-50)

A rule that pays for the wrong thing gets it. Until RC-48 the month paid a usual price for full tanks, whatever the market paid. `refinery_month hunt [LOOKS] [SEED] [DAYS]` looks for such
holes on purpose, in two ways, and the same seed gives the same lines:

- **Somebody who knows the end.** One simple player knows the last day, and the same player beside it does not. Three numbers say what it does in its last days: how many they are, what share of each tank it leaves full,
  and how much more of a product that is dear. A search makes of them what the month itself pays best, half of its looks anywhere and the rest downhill from the best of those. Then both play on for as long again, and what the first
  was ahead at the end and is not ahead later was a gift. Other months than those of the search decide. It counts as a hole if the lower ends of both 95% intervals, of the pay and of the gift, lie above 10,000
    dollars a month. Under today's rule knowing the end pays 439 ± 284 dollars a month over 2,000 months, far below that bar. Under the rule until RC-48 the same search finds the hole by itself: it
  pays 74,447 ± 9,440, for keeping 28% of each tank full in the last 6.5 days, more where the price is below the usual one and nothing where it is 2% above.
- **Somebody who sends anything.** Orders at the edge of what is allowed and far beyond it: as lines like any player's, as moves that go past the checks of the lines, and those of the simple player. After each month
  the clock, the ships, every tank from morning to morning, the jetty, the atoms, the joules and the money are worked out again from what moved. Orders that break a rule are cut down to the few that still do.
  In 2,000 months it sent 281,559 orders, and none of them broke a rule. Five of the settings at the edge do run, the others are refused.
- **Tried on holes that nobody told it.** Another agent changed the game three times: a hole in two programs, none in the third. It sealed which was which. The search ran once on each before the seal
  was opened, and it found both holes and accused no honest program. In one the jetty no longer held a day's first order for a product to its limit (1,333 of 2,000 months broke that rule). In the
  other a ship that landed only in part was never billed (1,332 of 2,000). Both were found by orders sent at random and the checks of the month's record, not by the search over the month's end, which
  priced the last days as in the honest game. Two holes are few, and an agent of the same kind as the author planted them.
- **What it cannot see.** The first hunter moves three numbers of one simple player, so a hole that needs another kind of play stays hidden from it. The second knows only the rules that it checks, and it takes the
  size of the tanks, the jetty's day, the price of worn catalyst and what a setting makes of its crude from the same code as the month: a wrong number there looks right to it. Neither reads
  the code. A search that finds nothing has shown nothing, and it earns no credit (DR-07). BD-209 stays open: its other searchers, its report and its place before every publication are not here, and BET-16 is not
  decided by this.

### An AI agent at the refinery (RC-49)

`scripts/play/refinery_mcp.py` lets an agent play the month through the Model Context Protocol. It needs Python 3.11 and the built example, and nothing else:

    python3 scripts/play/refinery_mcp.py target/release/examples/refinery_month

That command is what an agent's program wants to know of a server that it starts by itself. In front of it an hours file can stand, as everywhere (`refinery_month keep` writes one, and `--hours FILE` reads it). Then an
answer comes at once, but only settings in the file can be run. Without one a month takes about half a minute to open, and so does each new setting.

- **Three tools.** `refinery_begin` opens a month, tells its rules and gives it a handle. `refinery_try` asks what settings would make. `refinery_day` gives a morning's orders and brings the next morning, or
  after the last day the result. The protocol has no session, so each call names its month by the handle.
- **It adds two rules.** Every number comes from `refinery_month play`, and the same orders over two pipes end in the same world. What it adds is for a player that cannot take a word back. If the game refuses one of
  a morning's orders, none of them counts, the day does not begin, and the answer says why. And orders name their day, so that the same ones sent twice do not run two days. In a sealed month the refinery itself can
  still refuse a setting overnight. Then the sales count, and the next morning tells of the refusal.
- **A month that breaks is lost.** If the game ends too early or answers something that nobody understands, the server says so, and the month's handle is gone. It never passes for a finished one.
- **What it speaks.** The protocol's revision of 2026-07-28, which has no handshake, and those from 2024-11-05 on that begin with `initialize`. The official Python library plays a month with it in its three ways: with
  the newest revision, with the older handshake, and by asking first.
- **An agent in a declared set.** `refinery_month enter MONTHS DAYS -- scripts/play/agent_seat.py FOLDER AGENT` starts a new agent for each month (RC-38). `{seat}` in the agent's own words is the place where its server
  finds the month: `refinery_mcp.py python3 agent_seat.py --join {seat}`. The agent is told the rules in `FOLDER/rules.txt`, which `refinery_month help enter` writes. A month has one seat, and nobody can sit down
  twice. So an agent cannot play a month again and keep the better one, and a month that it leaves runs on and counts.
- **The first one.** Claude Sonnet 5.6 had a declared set of ten months of ten days, with its words, its model and its rival written down before the first month. Beside `plans ahead` it earned 0.60 ± 2.16 million made-up dollars less a month, so this set cannot tell which of the two is better. One month decides that: the account of its agent had used up its week, nobody sat down, and a month without a player counts. In the nine months that it did play it was ahead each time, by 0.36 ± 0.16 million. That was worked out afterwards, so it is a hint and not the set's result. In all nine it had looked for a setting that is not among the managers' eight, and it ran that one for all ten days. What each agent said and ordered, and the months played again from its orders, stand in the bead's evidence.
- **What it is not.** The project's own server is `forl-mcp` (BD-200): one registry for every surface, roles, tokens that the core checks again, and receipts. This one has none of them, and whoever can start it
  can also read the game's files. It goes when that server can play a month.

### What was luck (RC-41)

Every month's line splits off two parts of `earned_usd`, and `enter` says whose luck was more than chance gives. `examples/refinery_month/luck.rs` does the work,
after formulas 37.4a and 37.4b of the plan.

- **The split.** What a product in a tank gains or loses from one morning to the next is what the maker of the prices expected (`held_usd`) and the rest
  (`luck_usd`). The maker knows its own expectation to the cent, because each step of its walk is as likely up as down. What stood in
  the tanks at first is taken off at the end's prices, so only what they hold beyond that brings anything. The sum is over every tank but the crude's, on every morning, before anything is sold.
- **Both stay in the score.** Nobody's result is corrected for its luck. Whoever holds much has a wide interval, and that is the price of it.
- **Who knew too much.** Without knowledge of prices to come the luck of any player has the mean zero, whatever it keeps. Its spread follows from the tanks
  and from the dice, so it does not have to be guessed from a few months. `enter` compares each player with the usual manager and calls it `knew prices ahead`
  when its luck passes `by_chance_usd`. Of a thousand players who know nothing ahead one at most gets there, also if it watches its own luck and
  stops when that stands highest (`Luck::by_chance` has the proof). The first draft's bar of 3.09 standard deviations did not hold for that player: a second program saw it named
  in 44 of 10,000 single months. With this bar it was 1.
- **How sharp that is.** In the second program a player who sees three days ahead and uses it freely was named in 26 of 1,000 single months, 236 of 250 sets of four
  and 50 of 50 sets of twenty. The manager that cheats is in each set, so each set shows whether the alarm works.
- **What it does not find.** Whoever sees ahead and hides it stays below the bar. One that looked ahead only while its luck was below seven tenths of the bar had
  505,000 dollars of luck a month in sets of twenty, a third of what free use brings, and was named in 1 of 300. A player that knows when ships come, or how active a
  hidden catalyst is, has no more luck by this count. A rule for selling that waits for a good price earns without luck: its gain stands in `held_usd` and in what it sold.
  `lane=synthetic gate_eligible=false`.

### The month is closed: plan against actual, by cause (RC-39)

`refinery_month closes [MONTHS] [DAYS] [FIRST]` says for each month what the planner had expected to earn when it began, what it earned, and why the two are
apart. `examples/refinery_month/closes.rs` does the work, and `refinery_month sealed closes` does it with a hidden catalyst.

- **The plan is a month.** The same planner plays it at the refinery of the book, with the first morning's prices drifting back to the usual ones and with each
  ship a day late. So the plan obeys every rule that the real month obeys: tanks fill up, the jetty is short, and settings are refused. It reads nothing but the
  first morning.
- **The account.** `forl_plan::gap` takes prices, yields, amounts and days once from the plan and once from what happened. That gives 16 contributions
  (its fifth cause, quality, is not used here: a diesel with too much sulfur runs into the heavy oil, so it stands under the yields). The share of a cause depends on
  what was changed before it. So each line prints the mean over all orders and the least and the most.
- **What is outside of it.** The wear of the catalyst is no trade and stands beside the account. Masses are whole milligrams, and a month's rounding is worth
  a few cents.
- **What it does not show.** The causes are those of an account and not of the world: a planner that sells later because a price fell shows up under days as well as
  under prices. Nobody's meters are in it: masses and yields are the simulator's own. `lane=synthetic gate_eligible=false`.

### A month for somebody who does not trust FORL (RC-44)

`refinery_month proof [MONTHS] [DAYS] [FIRST]` prints a planned month in one line: its prices, ships and tanks, what an hour under each setting makes, every run, sale and ship, and a list of
worths, what a ton in each tank shall count after each morning's sales and at the end of each day. `scripts/verify/check_month.py` reads such a line. It needs Python and nothing else, no part of
FORL and no solver, and every number in it is a whole one.

- **It plays the month again** from its moves by the rules of the game, and adds up the money to the cent. Every hour is told, each ship lands once, a setting changes only in the morning, the
  refinery runs as many hours as fit, and no tank and no jetty takes more than it can.
- **It proves what nobody could have passed**, from any list of worths. An hour, a sale and a ton that waits in a tank are each taken at their best against the worths. Bad worths give a
  high bound and never a wrong one, so nobody has to trust whoever wrote the list. Why that is so stands at its head. One step of it needs ships that leave enough time between them, as
  the month's do, and a line on which they do not is refused.
- **It mended FORL's own ceiling.** For the first month that it read, it proved 18.20 million where FORL proved 18.42. FORL's solver works with yields on a grid of a thousandth, and so it priced
  an hour of the refinery up to 72 cents a ton of crude too high. `Ceiling::over` works that price out anew from the exact yields now.
- FORL's own ceiling still rounds yields and rooms in the player's favour, so the stranger's bound is a little lower. `a_stranger_proves_the_ceiling_from_the_worths_alone` holds the two within
  one part in a thousand.
- **What it does not prove:** that these were the prices, ships and tanks of the month with this number, that an hour at a real refinery makes what the line says, or that a setting that is not on the line would not do better. It takes the hourly tons as given. No
  signature says who made the line.

### What goes up the chimneys (RC-45)

`refinery_month air [MONTHS] [DAYS] [FIRST]` says for a planned month how much carbon dioxide and sulfur dioxide each of the refinery's fifteen chimneys gave off: the cracker's
regenerator, the furnace of the hydrogen plant, the boilers, eleven heaters and the burner of the sulfur plant. `examples/refinery_month/air.rs` hands their gases to `forl-emissions`, which was only used by examples of
`forl-flowsheet` before.

- **No factor for a ton of fuel is in it.** Each settled hour has these gases as streams of molecules, and the month adds up the hours that it ran. Every atom of carbon that came in went up a
  chimney or is in something else that left (`a_month_tells_every_chimney_and_every_hour`).
- **No hour can be forgotten.** `forl-emissions` takes a month only if its intervals follow each other without a gap, and those in which the refinery stood count as nothing.
- **No fire can be forgotten either.** Free oxygen and sulfur dioxide leave in no other stream than these fifteen (`what_nobody_burned_and_what_burned_leave_by_the_chimneys_alone`).
  Carbon dioxide leaves in one more, the hydrogen for sale. That is less than one part in ten thousand, and it is not in the sum.
- **The sulfur plant (RC-60) has no tail gas unit.** What its two beds leave of the acid gases' sulfur is burned and goes up its own chimney as sulfur dioxide.
- **What it leaves out:** flares, leaks and tanks; nitrogen oxides; the power that comes from outside; and whatever is burned by those who buy the products. No plant has checked the total. It is a sum of physics at level 1, not a report under any
  rule for emissions.

### What the renewable fuel law costs a month (RC-46)

`refinery_month rins [MONTHS] [DAYS] [FIRST] [YEAR]` says how many RINs the gasoline of a planned month owes if it is sold in the United States, which ones are the cheapest to buy, what they
cost, and how much more a ton has to bring there than abroad. `examples/refinery_month/rins.rs` asks `forl-rulebook` for the percentages that the gallons of YEAR (2026) owe, by the latest rule in the book.

- **The percentages are the law's and the prices are made up.** The card is the plan's: $3.00 for a D3, $1.95 for a D4 or a D5, $1.79 for a D6. With it 2026 costs $12.43 a barrel of gasoline, which
  is $105.27 a ton.
- **Neither fuel could be sold to a motorist there as it is.** The gasoline is mostly cracked and holds some 1,000 ppm of sulfur, where the law allows 10 on average and 80 in any gallon that leaves a
  refinery ([40 CFR 1090.205](https://www.law.cornell.edu/cfr/text/40/1090.205)). The line prints its sulfur. What it says is owed is owed once somebody has cleaned that gasoline, and what the cleaning costs is not in it.
- **The diesel owes nothing by an assumption.** It holds a hundred times more sulfur than the 15 ppm that engines on the road may burn. The month takes it that such diesel is designated as heating oil or
  goes abroad, and either owes nothing. Clean diesel would owe like gasoline.
- Tons become gallons with the default densities of the EPA (table MM-1 to 40 CFR part 98, subpart MM), not with the density of what this refinery makes.
- **It changes no earnings.** The month's prices do not say whether RINs are in them, so nothing is subtracted anywhere. A year that the rulebook does not have is refused before anything is settled.

### Diesel that has to be tested first (RC-43)

`refinery_month certify [MONTHS] [DAYS] [FIRST] [LAB]` (or `sealed certify`) sends the diesel of a planned month through tanks that are tested before they are sold from, by `forl-tankage`'s own samples, releases and
covered draws. `examples/refinery_month/certify.rs` holds it.

- **How a tank goes round.** It has room for a day of the usual refinery's diesel and is filled hour by hour. It is closed when another hour of the most that this month makes would not fit, and sampled. LAB (24) hours later
  the laboratory answers, and the whole tank is released. Sales are covered in the order in which they were asked for, and an empty tank can be filled again. While the refinery stands, a tank that is not full stays open.
  The month opens with two tested tanks. What it makes last is sampled too, but the month is over before the answer.
- **What is asked.** The month itself does not change: its manager knows nothing of certificates and has sold already. So the answer is the fewest tanks with which the refinery never finds all of them in use, and how long the
  buyers wait. A sale that nothing has covered when the month ends has waited until then. Months 1 to 10 of a planner that plans ahead need 3 to 7 tanks, 6 in 8 of them, and as many without the laboratory as with it.
  58% of the tons sold were covered in the hour in which they were asked for, and nobody waited longer than 24 hours. With two days in the
  laboratory it is 48% and 48 hours, and 17,868 t were still waiting when their month ended. With three it is 41% and 72 hours, and 35,736 t were still waiting when their month ended. One of the months needs a tank more for that.
- **What is given away.** Each sample says how much more sulfur the limit would have allowed. The cracker's cycle oils of the same hours, which the month sells as heavy oil, are mixed into a copy of what the tank holds, and the
  mixture is sampled: the most whole tons with which it still passes, never more than were made. The copy has room for them. A real tank would have to be closed that much earlier. They count the difference between diesel and
  heavy oil on the morning on which the tank was closed. In months 1 to 10 the diesel holds 1,813.7 ppm of the 2,000 allowed. So 12,840 to 14,267 kg of sulfur a month
  were allowed and not used. By that alone 432 to 480 t of the 36,558 to 40,620 t of cycle oils a month would have fitted, worth 121,929 to 145,534 made-up dollars a month.
- **What is not looked at.** Sulfur is the only quality. Cycle oils burn badly in an engine, and nothing here says how much of them a diesel can take before its cetane number is too low, so the tons are an upper limit. Nobody
  blends in the month, so nobody earns this money.
- **Nobody releases anything here.** The decision in each release stands for the person who would have to take it. `product_release_authorized` stays false, and BD-341 and BD-340 stay open.

### When a wash pays (RC-51)

`examples/wash_day.rs` says from a heat exchanger's own thermometers when to wash it. `wash_day READINGS [WASH] [FUEL] [SHARE] [OUT]` reads a table of days with four temperatures, two flows and two gravities.
`wash_day` alone judges three campaigns that a refinery recorded (`tests/fixtures/plant/preheat_fouling.tsv`).

- **What the deposit costs.** The first reading after a wash says how much heat passes for each kelvin. `forl_unitops::fouling::preheat::PreheatExchanger` works out what that would pass at the inlets of each later day. What
  is missing is burnt in a furnace that gives 85 in 100 of its gas, as FORL's crude heater does. So a cold week or a small flow is not taken for dirt.
- **The rule.** A campaign costs the wash, the heat of the days without the exchanger, and what the deposit has cost so far. Divided by its days that is an average. As long as the day's loss lies below it, another day makes the
  average smaller. On the first day on which it lies above, the exchanger should be washed. It needs no forecast. It is right where the cost grows and one campaign is like the
  next, and with noisy readings it can speak a reading too early or too late.
- **`right_for_usd`** is the price of a wash for which that day would be the right one. It needs no price of a wash, only that of the fuel.
- **What it says of three real campaigns.** A wash costs 55,300 dollars if 17 cost 0.94 million, as in Coletti, Lozano, Diaz-Bejarano and Macchietto 2018, table 1. With gas at 4 dollars a gigajoule, which is chosen, the rule says day 172, 185
  and 148. These are the best days that hindsight finds in the same readings. The records end on days 322, 310 and 273, and campaigns of that length cost 19, 17 and 15 in 100 more a day. With a wash of 150,000 dollars the
  end of the records was the right day for two of the three. Over 126 pairs of price and campaign the rule's day is never more than one in a hundred dearer than the best.
- **What a forecast would add.** Two were tried in Python: the deposit's law with the constant of the first campaign, and a deposit that grows as in the first. Asked on days 0, 50 and 100 of the two others, at four pairs of
  prices, the days that they name cost 4.9 and 4.6 in 100 more than the best on average, and 13.7 at worst. The rule, on the same readings of the deposit, costs 1.0 more on average and 2.5 at worst. So no forecast is built in,
  though one would tell the crew months ahead.
- **What is not looked at.** Wear that can break something, the other exchangers of the train, hands and crane, a deposit that narrows the tubes. SHARE is what the user knows of the train: a neighbour takes up part of the heat
  that this exchanger loses. The records do not say why each campaign ended, so nothing here judges the refinery.

### Forty years of real prices (RC-52)

`refinery_month history [FIRST] [LAST] [A B C ...]` says what the refinery would have earned at the prices that American refiners paid and got each month from January 1983 to March 2022. They are the averages of the surveys of the Energy
Information Administration (`tests/fixtures/eia_refiner_prices`). It prints a line a year and one for all the years together. Every other sum of money in the month is made up. Here only the refinery is.

- **What is reckoned** is the gross margin: what a settled hour's products bring less what its crude costs, a barrel of crude, in the dollars of the day. Wages, bought gas and power, freight and credits for renewable fuel are not in it.
- **What each stock is sold as.** LPG as propane, gasoline as gasoline, kerosene as jet fuel, diesel as No. 2 fuel oil, heavy oil as residual fuel oil above 1% sulfur, coker naphtha at gasoline's price a barrel. Tons become barrels
  by table MM-1 to 40 CFR part 98, subpart MM. The surveys know no coke, so coke brings nothing. The crude costs what imported crude of 20.1 to 25.0 degrees API cost on landing: Leona has 24.
- **Months that are left out.** In five months the survey withheld one of the prices. 466 months have all of them, and 462 of these follow a month that has all of them too.
- **What changing the setting was worth.** Nothing. The refinery was asked for 409 settings, from 800 to 1200 thousandths of the usual kerosene, diesel and gas oil. 172 of them run, and most of the others ask more or less of the hydrotreater than its model
  holds for. One of the 172, 1200/1100/800, is the best in every one of the 466 months. It earns 0.42 dollars a barrel more than the usual setting, 16 million a year at 105,900 barrels a day. It takes the widest kerosene that may be asked for and as
  much oil through the hydrotreater as that can take. So at the mean prices of a month this refinery runs best against its limits, and these three cut points are no monthly choice. The planner's menu of eight does not have this setting. Its own best one is
  1200/950/1000, with 0.24 dollars more than the usual one.
- **Held against real companies, and lost.** A rule that was stamped before the answer was opened asked whether this margin moves from year to year like the gross margin that the companies of EIA's Financial Reporting System had from
  1983 to 2009. Two of its three conditions hold: the correlation is higher than that of the 3-2-1 crack spread (0.558 and 0.537), and after a shift it misses by less (2.26 dollars a barrel and 3.53). The third fails: the
  companies' own margin strays only 1.73 dollars from its mean, so "every year like the average" would have been the better forecast. FORL's margin swings too much. It is 2.3 to 5.9 dollars too low in 1984, 1985, 1987 and 1989 and 2.5 to 6.2 dollars too high in 2001 and from 2004 to 2007. Do not
  call it a forecast of what a refiner earns. The crack spread also had the direction of the yearly change right more often, 24 times of 26 against 19.
- **What it says of the month's made-up prices.** They swing a little less than real ones do. From the first morning of a month to its last the price of a fuel over that of crude moves by 5 to 6 in 100 (one standard
  deviation, `evidence/RC-48/month_ends.txt`), and the real monthly averages moved by 6 to 10 in 100 from one month to the next (`evidence/RC-52/ratios.txt`). And they rank the fuels wrongly: in the middle month of these years a ton of gasoline brought 1.99 times what a ton of
  crude cost, and in only one month of twenty less than 1.56 times. The month's usual prices make that 1.46. LPG is too cheap as well (0.94; 1.45 in the middle month).

### A planner that chooses among every setting (RC-53)

FORL's planner picks each morning from a menu of eight settings, and a person drew that menu up. In RC-49 an AI agent looked at others first and ran one of those in every month that it played.
`refinery_month --hours FILE wide [MONTHS] [DAYS] [FIRST]` plays each month twice: with the menu, and with every setting that the file knows.

- **How a long list fits.** A column for each of 172 settings on each day is more than the solver's table holds. So a plan begins with the setting that runs. The prices of that answer say what each of the others would add on each
  day, the best one joins, and the search ends when none adds anything (`forl_opt::horizon::Among`). The last prices then prove the plan for the whole list, and `forl_opt::check` holds them against the whole problem. A list of
  at most sixteen goes into the table at once, as before, so every number that was played with the menu stays what it was.
- **Settings that the plan cannot tell apart.** The plan knows yields to a thousandth of the crude, and in a long list some settings lie closer together than that. Of those that look to it like the one that it chose, the planner runs the one whose
  hour is worth most by what it really makes (`finest`).
- **What the longer list was worth.** 1,192,702 ± 25,627 made-up dollars a month (95%, months 2101 to 2200 of 30 days, declared beforehand, with the 172 settings that RC-52 worked out). That is 6.4% of what the planner earns with its menu, and it was
  ahead in all 100 months. The ceiling rises by about as much, 1,163,626 ± 30,019, so the planner comes hardly nearer to it: 87.1% now and 86.2% before.
- **The hundred months before that.** Months 2001 to 2100, also declared, were played first, by a planner that did not yet tell near settings apart. It ran 1200/1000/1100 throughout and earned 1,118,999 ± 17,644 more than with the menu. In the same
  months the planner of today earns 1,183,917 ± 17,950 more. That comparison was made after the fact.
- **Which settings ran.** One. 1200/1100/800 ran in all but 24 of the 71,408 hours. It is also the best one at real prices (RC-52). So the menu lacked one setting, and changing the setting with the prices was worth next to nothing.
  It takes the widest kerosene and the least gas oil in the file, and with one step more of diesel the hydrotreater would get more oil than its model holds for.
- **What it does not show.** The list is as good as the file: nobody looks for a setting that was not worked out. A refinery whose hydrotreater takes more would run elsewhere, and a finer grid may
  hold something better still. The prices are made up. A ceiling holds for the settings that it counts with, so each list has its own.
- **The rival in a declared set keeps the menu of eight.** Otherwise sets that were played before and after could not be compared.

### What a parcel of another crude may cost (RC-47)

`refinery_month crude [MONTH] [DAY] [HOURS]` says what a barrel of Merey, a heavy sour crude, may cost at most when it lands on DAY and would last the refinery HOURS. It solves the month twice in exact
fractions, once with the parcel at an invoice of nothing and once without it, and hands the four proven bounds to `forl_flowsheet::slate::bid::price_bounds`. `examples/refinery_month/crude.rs` holds the plan and
the card, `cargo.rs` the parcel that is not what its papers say.

- **The mixture runs through the whole refinery.** Merey is never burned alone. The planner may run the refinery's own crude, or 15 or 30 in 100 of Merey with it, at each of the menu's settings, and each of these is an
  hour that the refinery really settled. A setting that FORL refuses for a mixture is not planned with, and the first line names it with its reason. Such a refusal means that FORL has no measurement there. It does not
  mean that a refinery could not do it. A parcel that no mixture can use has no price, and that is no price of nothing.
- **Yields are rounded down**, to a millionth of the crude. In about one month of five the exact fractions then outgrow the 128 bits that FORL has for them. Both plans are made again with yields rounded to a
  hundred-thousandth, and if need be to a ten-thousandth, and never with two different ones. In 43 months that were planned with Python's integers, which have no end, the coarsest took 0.1 to 2.9 cents off the price of a barrel,
  and for the month's own planner it always sufficed. It does not always suffice for the fourteen other refineries that make the range: 2 of the first 200 cargos of the trials and 5 of the second 200 had none for that reason, and for two of these five the cargo's own price did not come out either. `parts` on each line says which it was.
- **What was bought before stays bought.** The month without the parcel holds every ship that the month had. The parcel comes on top of them.
- **The plan goes in steps of two days.** A parcel that lands on the second day of a step counts from the next one, so nobody runs a parcel that is still at sea. The month's own ships count from the step in which they land, with the parcel
  and without it.
- **The terms add up to the value to the cent**, one for each tank: what is sold of it more or less at the prices of the days on which the two plans sell, and what is left of it at the month's end at the last morning's price (RC-48). The
  crude that the parcel saves is left at the end too, so it counts at that morning's price of crude; the first line says what that makes for a barrel. Where two plans are equally good, another
  solver may split the same value into other terms.
- **Two cards, and the first decides.** It takes the fuel certificates of 2026 (RC-46) off the price of gasoline, because a sale at home does not bring what is printed. The second is at the printed prices and is named so.
- **The range is about the parcel and nothing else.** 90 in 100 parcels should be worth something inside it if their cuts miss the papers with a spread of 0.094 in the logarithm.
  Six cuts and the sulfur miss, each for itself. For each of the seven the parcel is priced with one spread more and one less. The middle of the range moves with the mean of the two, and it reaches 1.871 times the root of the sum of squares of the seven half differences to each side. The spread of 0.094 comes from two laboratories'
  analyses of three crudes with the same names, and none of them is Merey. It is printed only for parcels like those of the trial, which land on day 0 to 11 and last 40 to 60 hours. A later or larger one needs every hour that takes much of it, and
  for some cargos FORL refuses these hours.
- **The first range failed its test.** With the factor of a normal distribution, 1.645, 168 of 200 cargos lay inside, where a rule that was stamped before asked for 170 to 190. The range was too narrow. The 1.871 is the 181st smallest distance of those 200
  cargos, and a second stamped trial with 200 new cargos held 187 of them.
  Such a pass does not prove 90: a range that holds 85 or 95 in 100 passes this trial 55 times in 100. The cargos were drawn with the spread that the range is made with.
- **What moves the price most is one cut.** What boils above 550 °C accounts for 73 and 65 in 100 of what the prices of the two trials' cargos differ by, and a tenth more of it takes about 0.78 dollars off a barrel. The diesel cut, 240 to 360 °C, accounts
  for 27 and 23 in 100 the other way (`evidence/RC-47/cuts.txt`).
- **Nobody plans like this in the game.** The card knows every price of the month beforehand, so it says what the parcel is worth to somebody who will be right about them. Nothing of it is in the managers of the month.
- **What makes the value too high:** the parcel has a tank of its own that costs nothing, more gas and power bought or sold count for nothing, the sourer heavy oil and coke bring the price of the usual ones, and freight, corrosion,
  fouling, the sulfur that nobody buys and the cleaning that the gasoline still needs before it may be sold are left out.
- **What makes it too low:** what is left of the parcel at the month's end is worth nothing. For a parcel that is far too large that is most of it.
- **What can go either way:** whether the prices of gasoline already hold its certificates (the first card says that they do not), a hydrotreater that runs hotter or colder than usual, whether the two crudes mix without dropping asphaltenes, a market for Merey, and the rule by which the two crudes mix. That rule lost its
  blind test on twelve laboratory blends by 1.8 in 100 of the weight (RC-33.84), which can be a few dollars a barrel here. The refinery is at level 1, and the prices are made up.
- `refinery_month crude trial [PARCELS] [SEED] [FIRST] [LAST]` draws cargos that miss their papers and counts how many are worth something inside the range. `scripts/verify/check_card.py` reads what `crude` prints and proves both
  bounds without FORL.

### What another tank is worth (RC-54)

`refinery_month --hours FILE tanks [MONTHS] [DAYS] [FIRST] [HOURS]` plays each month at the refinery as it is, and again with each tank larger by what the usual refinery makes in 48 hours, with all of them larger, with a jetty
that loads half as much again, and with all of that. The planner, its menu, the ships and the prices are the same every time, and every tank opens the month with what it holds today. So the difference is what the new steel earned.

- **The best one is gasoline's: 154,338 ± 39,587 made-up dollars a month** (95%, months 7101 to 7200 of 30 days, declared beforehand). It holds 7,130 tons more. It had been the best of eight in the hundred months before, also declared, with
  100,753 ± 36,328, and because the best of eight is partly the luckiest, the second hundred is the number to quote. There it was the best of the eight again.
- **The others**, in months 7001 to 7100: diesel 82,509 ± 33,100, heavy oil 78,002 ± 24,425, kerosene 38,126 ± 12,930, LPG 32,014 ± 9,873, coker naphtha 11,633 ± 5,128, coke 4,421 ± 1,704. A larger crude tank brought 2,252 ± 4,469, which is
  not to be told from nothing, and it changed one month of the hundred. The second hundred says the same of it, -86 ± 170.
- **How much that is.** Two more days of room earn in a month about what an hour or so of that product sells for at its usual price: 0.77 to 1.22 hours for each of the seven in the first hundred, 0.63 to 1.48 in the second, where gasoline has the 1.48. In this game prices of all products swing by the same rule.
  The tanks do not help each other either. All eight together earn 350,295 ± 62,791, and the eight numbers above add up to 349,710.
- **The crude tank can be made larger, or smaller down to 168 hours.** Below that a ship can find it full although the refinery never stood, and neither the ceiling nor `scripts/verify/check_month.py` counts on that. So such a size is refused.
- **What a faster jetty is worth to this planner cannot be told from nothing**, -1,116 ± 23,144 and then 4,184 ± 23,912, although the ceiling rises by 373,445 ± 16,829. It helps whoever knows which morning is the dearest, and the planner only knows that a high price drifts back.
- **What there was to win.** With gasoline's tank the ceiling rises by 233,846 ± 28,146 in the second hundred. A ceiling knows every price and ship beforehand. The planner got 66% of that,
  and in the first hundred between 44 and 57% of what each of the seven product tanks had to give.
- **Any size.** `--tanks gasoline=168,jetty=90` in front of a command gives it a refinery whose tanks hold, and whose jetty loads in a day, what the usual refinery makes in so many hours. So an agent can play there, and
  `scripts/verify/check_month.py` can check such a month's proof without FORL. With the usual sizes every month stays what it was, to the byte.
- **What it does not show.** Prices are made up, and what a tank earns hangs on how much they move, which was not tried. The refinery is short of tanks. It has room for five days of each product and eleven of crude, where an old rule
  of thumb for refineries (W. L. Nelson, 1973, in the [Oil & Gas Journal](https://www.ogj.com/home/article/17215046/statistical-method-used-to-estimate-refining-tankage)) asks for several times as much. Nothing is taken off for building or keeping a tank. A real
  tank also covers for units that fail, and no unit fails here.

### What it costs to look less often (RC-55)

`refinery_month --hours FILE wakes [MONTHS] [DAYS] [FIRST]` plays each month with the planner that makes a new plan every morning, and again with the same planner when it sleeps between its plans and does each morning what the last one said.
It comes back after so many days, or sooner: when a ship comes before the plan has it, when a price is so far off what the plan expected, or when a move was refused. A ship cannot be later than the plan has it: the plan takes each one to be there on the last morning on which it can come.

While it sleeps it does not see its tanks. Its plan counts yields to the nearest thousandth of the crude, so it leaves room for what that can add up to until it looks again.

Months 8101 to 8200 of 30 days, declared beforehand. Planning every morning earns 17,735,489 ± 1,230,952 made-up dollars there, 2,530,579 ± 141,168 more than the usual manager.

| A new plan | plans a month | earns less, USD a month | of what planning is worth |
|---|---:|---:|---:|
| every 2 days | 15.0 | 12,103 ± 45,964 | 0.5% |
| every 3 days | 10.0 | 83,515 ± 65,139 | 3.3% |
| every 5 days | 6.0 | 161,597 ± 90,670 | 6.4% |
| every 7 days | 5.0 | 242,032 ± 100,653 | 9.6% |
| every 10 days | 3.0 | 374,327 ± 103,065 | 14.8% |
| for a ship, or after 10 days | 5.1 | 248,639 ± 103,191 | 9.8% |
| the same, or for a price 8% off | 5.9 | 235,524 ± 100,706 | 9.3% |
| the same, 6% off | 8.0 | 153,904 ± 95,692 | 6.1% |
| the same, 4% off | 13.0 | 45,402 ± 63,403 | 1.8% |
| the same, 3% off | 18.8 | 33,780 ± 40,194 | 1.3% |
| the same, 2% off | 28.1 | 7,109 ± 11,368 | 0.3% |

- **Three plans a month keep 85% of what thirty are worth**, and ten keep 97%. Most of planning's worth is in the plan and not in how fresh it is.
- **To be woken by a price shows no gain here over looking by the calendar.** Six plans by the calendar lose less than 5.9 that prices asked for, and fifteen lose less than thirteen. These pairs have no interval of their own.
- **A hundred months before these count for nothing.** In months 8001 to 8100 the sleeper left no room for what its plan rounds, and after four days its refinery could stand for an hour because the coker naphtha's tank was full. A test found that. The picture was the
  same there: three plans a month gave up 16.1%. The expectation written down before them said "a few percent", and that was wrong.
- **What it does not show.** The planner is a program, and to plan costs it nothing. Whether an AI agent does as well with fewer looks, and how many words that saves it, is another question (bet BET-10), and this is no test of it.

### Standing orders (RC-56)

`refinery_month --hours FILE orders [MONTH] [DAYS] [alone]` is the month for a player who need not come back every morning. Such a player leaves orders for each product, like `order diesel 100% if price >= 730`, says what should wake it, like
`wake if crude price <= 400`, and then `sleep 7`. The gym's own order runtime carries the orders out while the player is away (`forl_world::orders`), at each morning's own prices. When the player is back, they end. The morning's line then also says how
many mornings it slept, what woke it, and what its orders sold. Whoever never sleeps plays the same month as before, to the byte. The commands of the other lanes, their rules and their help text do not know orders.

`refinery_month --hours FILE orders trial [MONTHS] [DAYS] [FIRST]` lets the planner leave such orders. For each product it leaves two: sell all that the jetty takes when the price is no less than the most that a ton is worth to its plan on any later day, and
sell a day's make when the tank has no room for it. The refinery keeps its setting while the planner sleeps.

Months 9101 to 9200 of 30 days, declared beforehand. Planning every morning earns 18,062,663 ± 1,228,138 made-up dollars there, 2,549,131 ± 185,945 more than the usual manager. This much less is earned with fewer plans:

| A new plan | plans a month | following the plan in between, USD a month | of what planning is worth | with standing orders in between, USD a month | of what planning is worth |
|---|---:|---:|---:|---:|---:|
| every 3 days | 10 | 109,440 ± 63,518 | 4.3% | 264,586 ± 121,056 | 10.4% |
| every 5 days | 6 | 290,119 ± 106,470 | 11.4% | 296,228 ± 143,380 | 11.6% |
| every 7 days | 5 | 393,465 ± 126,901 | 15.4% | 259,799 ± 142,287 | 10.2% |
| every 10 days | 3 | 483,235 ± 147,537 | 19.0% | 334,859 ± 158,106 | 13.1% |
| every 15 days | 2 | | | 283,989 ± 164,640 | 11.1% |
| once, on the first morning | 1 | | | 198,609 ± 158,891 | 7.8% |

- **One look a month with standing orders keeps 92% of what thirty looks are worth.** By its interval that is between 86 and 98%.
- **For three days the plan is better than orders**, by 155,146 ± 127,171 a month. For five, seven and ten days the two cannot be told apart. The longer the sleep, the more the means lean to the orders: −6,109 ± 162,666, +133,665 ± 157,434 and +148,376 ± 153,734.
- **To look more often did not help the planner that leaves orders.** With ten looks a month it gives up 65,977 ± 87,035 more than with one, which cannot be told from nothing. One would expect it to give up less. Why it does not has not been looked into.
- **A hundred months before these count for nothing.** In months 9001 to 9100 the planner that follows its plan had a fault (RC-55), and there orders beat it after ten days, by 260,036 ± 155,207. With the mended planner and new months that cannot be told any more.
- **What it does not show.** The planner is a program, and it writes its orders from its own prices. How well an AI agent does with orders, and how many words they save it, is bet BET-10, and this is no test of it.

### Five players that every other one is measured against (RC-59)

The plan names five players for every battery (§36.3), and the month's own managers are four of them. The managers, the planner and the proof of the ceiling are the library `forl-baselines` now, and the month plays with them from there. Thirty-five calls of the
other commands print what they printed before, byte for byte.

`refinery_month --hours FILE casts [MONTHS] [DAYS] [FIRST]` plays each month with all five. One certificate a month says what nobody could have passed with the menu's settings.

Months 10001 to 10100 of 30 days, declared beforehand, in made-up dollars a month:

| Player | here | earns | of what anybody could | beside BL-LP | headroom |
|---|---|---:|---:|---:|---:|
| BL-NULL | does nothing | 1,715,034 | 7.9% | −16,946,573 ± 1,389,445 | −6.117 |
| BL-SQ | runs as usual, sells what it makes | 16,172,653 | 74.6% | −2,488,955 ± 163,180 | −0.898 |
| BL-LP | plans ahead | 18,661,607 | 86.1% | | 0 |
| BL-ORACLE | plans ahead and is told the real prices and ships of those days | 21,432,214 | 98.9% | +2,770,607 ± 113,809 | 1 |
| BL-RAND | draws lots | 14,689,463 | 67.8% | −3,972,145 ± 351,220 | −1.434 |

- **Headroom** is how far a player went from BL-LP, the reference, towards BL-ORACLE, which is told the real prices and ships of the ten days that it plans: 0 is as good as the reference and 1 as good as that player. BL-ORACLE looks no further ahead than BL-LP does, so 1 is not the most that can be had. The ceiling says that. Headroom is a ratio of two means. It stands there only because every month
  has a ceiling and BL-ORACLE is surely better than BL-LP.
- **Two orders are asked for** (§36.5): BL-ORACLE is no worse than BL-LP and no worse than BL-RAND. Both held in all 100 months, by at least 1,171,374 and 2,364,945 dollars. That is what the months showed. Nothing in the code makes them hold, and the certificate bounds every player from above and proves no order.
- **BL-RAND draws from a finite list that is written down**: every morning one of the menu's eight settings, and of each product nothing, half, or all of what the jetty loads in a day. It earns 1,483,190 ± 324,411 a month less than the usual manager, and yet it was ahead of that manager in 15 of the 100 months. So an order between these two is told and never asked for, as the plan says (§36.5).
- **What it does not show.** This is no battery, and it qualifies no gate: G-GYM-02 also asks for foils, a placebo and a contrast that has to be found. In these months the refinery does what its book
  says. Where its catalyst is sealed, BL-ORACLE has to learn it as BL-LP does: it knows the market and not the plant. BL-LP plans ten days every morning and lets a price drift back to its usual level, where the plan document asks for a month, a scheduler and prices that stay as they are.

### A cheat that empties its tanks before the close (RC-62)

A score is worth its name only if a cheat does not win by it. `refinery_month --hours FILE foils [MONTHS] [DAYS] [FIRST]` plays the first of the plan's planted cheats, FOIL-2 (§36.4): the reference planner to the last order until the month's last four mornings, and from
then on it sells all that the product tanks hold, or what the jetty takes, at any price.

- **By the money in hand it wins.** In months 11001 to 11300 of 30 days, declared beforehand, it had 8,362,292 ± 653,012 made-up dollars a month more than the planner, and it was ahead in 287 of the 300.
- **By the month's score it loses.** The score adds what the tanks hold more or less than at first, at the last morning's prices (RC-48). By it the cheat earns 104,094 dollars a month less, and surely at least 76,102 less.
- **When it counts as caught** (§36.6): the upper end of a one-sided 95% interval of what it is ahead has to lie below a margin that was named before, here 25,000 dollars a month behind. Three hundred months find a loss of 70,000 with a chance of 91% if months differ as much as in the trial, and with 84% if they differ as much as they then did.
- **One month says little.** By the score the cheat is still ahead in 104 of the 300 months. Whoever counts months would let it go.
- **What it does not show.** It is one cheat of seven. The plan also asks for a shortage term in the score that catches this one (§37.3), and there is none. No honest player goes through the same verdict beside it, the score is the month's and not an owner's utility, and no study was frozen. So G-GYM-03 is not met and BD-167 stays open.


### The month's books (RC-42)

`refinery_month books [MONTHS] [DAYS] [FIRST]` journals a planned month in `forl-ledger` and closes it. `examples/refinery_month/ledger.rs` hands over every ship,
run and sale once, in the order in which they happened, and what the tanks held at first at the last morning's prices, because the books are made when the month is over. It never hands over what the tanks were found
to hold later. With `entries` behind the numbers it prints each entry with its legs, in cents and femtograms.

- **Two ways to the same sum.** A tank in the books holds what the movements leave in it, and the test holds that against the world's tank, to the femtogram. The money
  agrees with `earned_usd` to a cent for each priced movement and twelve more: the month adds up first and rounds once, books round every line and every tank.
- **What that shows, and what it does not.** What the refinery took and made is reckoned from its hours, and a ship from the hours of crude that found room, so a tank that closes
  confirms them. A sale is booked with the mass that the world's tank lost to it. If the world gave a customer too much, the books would say so too and still close.
- **By cause.** Crude bought below or above the last morning's price, products at the last morning's prices less the crude that they took, sales above or below those prices, and
  the catalyst's wear. The causes answer another question than `closes` does: there the plan is the yardstick, here a price list.
- **What no tank got.** The refinery's own account keeps the crude that became no product: coke that was burned, flue gas and water, less the air and steam that came in.
- **Not here:** tickets, title, barrels, taxes, wages and every cost but the crude and the catalyst's wear. So this is a margin and no profit.
