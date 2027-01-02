# Deterministic integer scheduling

This is a bounded BD-060 foundation for the physical world loop in plan
§25.3–§25.4. It provides real clock selection and an acknowledged event queue.
It performs no IO, reads no wall clock and executes no physical or agent effect.

## Inputs and outputs

The canonical PriorityClass, StableId and EventKey live in forl-types.
PriorityClass and EventKey deliberately do not implement Ord. A PriorityOrder
supplies a complete explicit permutation of all ten classes and a unique
ordered role table. Incomplete or duplicate declarations refuse.

PriorityOrder::canonical uses the plan's class order. When included, Hse must
precede Reliability and both must precede the other roles. An explicit
PriorityOrder::new may represent a declared alternate ordering for a sensitivity
experiment; its different content digest remains visible. Role strings refer
to the caller's admitted registry rows. This crate does not create a second
role catalogue or confer authority on a role name.

Each ScheduledEvent contains an exact simulation instant, class, logical
StableId, WithinClass order, payload digest and immutable caller payload.
StableId::logical hashes length-delimited identity fields. Recurrences must
identify their actual occurrence, not reuse one identifier indefinitely.

For classes other than Wake and ApplyMove, the fine order is StableId. Wakes
order by declared role rank and actual SeatId. Moves order by role rank,
SeatId and the exact unsigned index in the seat's returned move batch. Neither
seat class uses an event hash to break a tied semantic key; such a tie refuses.
Unregistered roles and missing or inapplicable fine-order fields also refuse.

## Queue transaction and replay semantics

EventQueue::push validates without consuming an event. Peek and next_time are
non-destructive. Acknowledge verifies the exact head EventKey and payload
digest before removing it or advancing the cursor. All typed failures preserve
the complete queue. The queue itself does not apply the payload or settle time.

A world should clone its queue along with its physical transaction, settle
[now, next) first, advance the staged cursor to next, apply the boundary
effects in order, and acknowledge them on that staged queue. It publishes the
clone only after all necessary physical and scheduling checks pass.

Advance_to refuses time regression and cannot skip an unhandled event strictly
before the destination; an event exactly at the destination remains pending.
After an acknowledgement, a same-tick watermark prevents insertion of an event
that would precede or equal the order already executed. Advancing to a later
instant clears the rank watermark but does not erase logical history.

Every admitted StableId remains reserved for the queue's lifetime, including
after acknowledgement. Reuse at a later instant refuses too. These retained
records bind the original event and payload identity; they grow with the number
of admitted occurrences, not just the current pending count. The calling runner
owns event/work admission budgets. Clones share the records that they have in
common, so a clone costs as much as the pending events. A cloned queue is a separate
branch and does not provide global or durable deduplication across independently held
copies.

The state digest binds the cursor, admitted priority order, execution watermark,
every pending event in canonical order, and all admitted event identities.
Acknowledged events, payload digests included, enter through a chain that each
acknowledgement extends, so the digest costs as much as the pending events and
not as the queue's whole past. Insertion permutations produce the same state.
Changing a payload remains visible after the queue becomes empty.

Payload identity is supplied by the composition root. A generic queue cannot
authenticate the meaning of an arbitrary T, and an internally mutable payload
could invalidate that caller contract. Payloads and effect drivers must use
immutable, canonically identified input and pure staged behavior.

## Fixed and explicit civil clocks

A ClockSchedule consumes the existing validated ClockDecl. Fixed clocks compute
the first phase + k * period strictly greater than now with checked i128
Euclidean arithmetic, then require a representable SimTimeNs. This handles
negative epochs and extreme phase differences without overflowing an i64
intermediate or rounding through floating point.

Civil schedules accept a caller-pinned source digest, coverage start and every
effective absolute boundary through the last supplied boundary. The table must
be nonempty and strictly increasing, with its first boundary after coverage
start. All table bytes, the declared civil rule and the source identity enter
the digest. Nonzero civil phase refuses because the supplied instants are
already effective. `Calendars` makes such a table from the registry's rows.

Civil queries before coverage or after its final boundary refuse. Asking for
another boundary at the final instant also refuses, unless the requested run
stops at that very instant. Exhaustion is never treated as no more events.

ClockSet merges uniquely named clocks. It returns the earliest next instant
and every coincident ClockName in canonical name order. An empty set returns
None. at(t) lists clocks that actually fire at t. The set's digest is invariant
to declaration insertion order.

next_through(now, stop) returns the first boundary in (now, stop], with None
when the known next boundary lies beyond stop. A fixed recurrence beyond the
i64 range cannot prevent stopping at an earlier representable time. Reversed
windows refuse. Reaching the final supplied civil boundary is permitted;
attempting to advance beyond exhausted civil coverage refuses.

## Calendars, and which physics a clock decides over

`Calendars` holds the rows of `registries/calendars.toml`, which the caller has loaded; forl-registry parses them
into forl-types' `CalendarRow`, and this crate never imports the parser. `period` gives the half-open interval of a
`PeriodCode` on the simulated clock, `period_at` the period that an instant lies in, and `schedule` every boundary
of a clock over a window. The days are counted in integers from the row's own midnight. A calendar, a division or a
period that no row covers refuses 506, so a month is never thirty days because nobody said otherwise.

A civil day has 86,400 s at one offset the whole year (OPEN-CLK-02). `wall_at` reads an instant as the clocks on the
wall show it, daylight seasons included, from both instants of each season's row. It is a label: the hour that comes
twice in autumn has two instants and one reading, so nothing is scheduled by it. A row with seasons knows the wall in
the years from its first season to its last. An instant in another year refuses 506, while its day and its periods stand.

`ClockBinding` is a role's clock bound to the physics that it decides over. A clock whose shortest period is shorter
than the longest step of that physics refuses 109 `clock_finer_than_physics`, raised here; the remedy is a finer
physics clock. `ClockSet::bound` takes the bindings of a run to its next boundary.

`PriorityOrder::try_from` takes the row of `registries/priority.toml`, or the other order that a study declares.

## Exact integer rate integration

IntegralRate declares a nonnegative u64 count per positive SimDurationNs period
and a fixed SimTimeNs anchor. The domain owner determines the count's units and
performs all material allocation, capacity checks and physical admission. The
helper supplies no default production rate or authorization to withdraw stock.

For amount A, period P and anchor T, integration over [start,end) is exactly:

    floor(A * (end - T) / P) - floor(A * (start - T) / P)

The implementation reduces the starting phase and uses a u128 span product.
It therefore handles the complete i64 time axis and extreme anchors without
requiring either absolute cumulative quantity to fit i128. A result exceeding
u64 returns CountOverflow; reversed intervals return ReversedInterval; an empty
interval returns zero. A nonpositive declared period relays native time refusal
109. Domain count overflow and reversed windows have no invented refusal code.

The fixed anchor makes counts telescope across arbitrary subdivisions, including
negative times: seven counts per hour divide into three then four counts across
the two half-hours. No mutable remainder or query-order dependence exists.
Drivers must preserve their anchor across retries and interval splits. Changing
the anchor to each interval's start would discard fractional counts. The digest
binds every declaration field, even a whole-period anchor shift that leaves all
integrated counts numerically unchanged.

The scheduled refinery example uses IntegralRate for its actual feed and
hydrogen quantities. This exact count property does not qualify arbitrary
physical kernels or utility/holdup models under changes in timestep.

## Invariants and determinism (BD-060)

Determinism class C0: the same rows and the same events give the same order, the same boundaries and the same digests on every kind of processor.
`insertion_order_invariance` holds the order of 960 events to one written digest, so the test is the same claim on each host that runs it.

| Invariant | Held by |
|---|---|
| INV-CLK-01, INV-TIME-02: a fixed period is a whole number of nanoseconds | `forl-types` refuses 109 before a clock exists |
| INV-CLK-02, INV-TIME-05: the order within an instant is total and depends on no insertion and no worker | `PriorityOrder`, `EventQueue`; an undeclared tie refuses 944 |
| INV-TIME-01: arithmetic on simulated time is checked | `ClockSchedule` and `Calendars` refuse 109 |
| INV-TIME-03: a civil boundary is looked up, in integers | `Calendars`; a row that is not there refuses 506 |
| INV-TIME-06: no wall time | `xtask check-caps` and `no_float_in_calendar_path` |

The Shift clock has 8 h and the Day clock 24 h (section 25.2), so these two stand a factor of 3 apart. The plan's rule asks for 4 between neighbours, and its
own list of ratios leaves Shift out as a clock that observes. The loader does the same.

## The gate of simulated time (BD-291, G-TIME-01)

`tests/bd_291.rs` takes every period of every calendar within 150 years of the world's epoch to its two ends and back, and holds the ends against
`tests/fixtures/bd_291/expected.txt`. Those instants come from `boundaries.py` beside it, which asks nothing of this workspace: a shift that the calendars
make on both ways alike passes every round trip and fails there. A calendar that is added needs its lines in that file.
`scripts/e2e/bd_291_time_gate.sh` makes the gate's record.

## Refusals and scope

Undeclared or ambiguous ordering returns the established 944
event_order_ambiguous family. Native time overflow relays 109 and missing civil
coverage returns 506. Queue chronology, duplicate-identity, acknowledgement and
local constructor errors remain explicit typed variants without invented
refusal assignments. In particular, this crate does not raise the registry
loader's schema-owned 902 for its local constructor validation.

This slice does not implement registry parsing, local time as a rule for
boundaries, the complete Gym WorldRunner/ActorPort, authority checks, observation delivery, score eligibility, durable snapshots
or the 702 same-tick resource-conflict decision. It supplies ordering on which
those owners can build without relying on insertion order.

## Regression coverage and validation status

`tests/bd_060.rs` reads the two shipped registries through forl-registry, a
test-only dependency, and holds the calendars against an independent count of
days, the premise-7 trace of §25.4 and its twin one nanosecond later, the
binding refusal and the planted rows that the loader must refuse. The older
scheduling regression sources exercise canonical event codecs and
identity framing; insertion permutations; all ten declared class ranks; safety
role, seat and move-index ordering with opposing event hashes; semantic tie
refusal; invalid priority declarations; head/payload acknowledgement checks;
lifetime replay rejection; cursor and same-tick watermark checks; payload/history
binding after consumption; the release-at-wake and release-plus-one-nanosecond
trace; independent enumeration of fixed clock times on both sides of epoch
zero; full-axis arithmetic and bounded stopping; finite civil coverage; tied
clocks and empty sets; and malformed calendar input.

Seven rate regression sources cover split and negative-time quantization, zero
and reversed intervals, invalid periods, full-axis/extreme-anchor arithmetic,
u64 overflow, query-order independence and declaration identity. Independent
arbitrary-precision checks matched 20,000 full-axis samples and six extreme
known answers. These are arithmetic checks beside the Rust tests, which run in
the workspace suite. On an authorized build host:

    cargo test --locked -p forl-clock

The complete BD-060 bead remains open: these checks do not substitute
for its runtime, cross-ISA, calendar-registry or qualification requirements.

## What a digest binds (RC-28)

A queue's digest binds the time, the order of the classes and roles, every pending event with its key, its rank and its payload's digest, and what was
acknowledged. `tests/rc_28_binding.rs` changes one fact at a time in forty random plans and asks for another digest each time. The functions that write a digest take their
record apart completely, so a new field does not compile until somebody has decided about it.

Left out on purpose: the payload of an event. Its digest stands for it, and the caller makes that digest. The queue cannot check it, so whoever fills a
queue has to write everything into it that the event brings.

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "des_clock", paths = ["src/calendars.rs", "src/order.rs", "src/queue.rs", "src/rate.rs", "src/schedule.rs"] },
]
```
