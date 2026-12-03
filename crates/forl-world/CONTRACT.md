# Operational interval settlement

This crate implements a bounded physical integration slice of BD-149.2
(for plan §25.3), joining exact tank stocks to an admitted flowsheet sequence.
It is a reusable pure transaction over caller-supplied operating intervals.

## Accepted state and time

An OperationalState owns a TankFarm and a FlowsheetSequence. The sequence is
admitted first against the graph, component layout, atomic weights, initial
process holdups/recycle guesses, and a lifetime cumulative absolute energy
residual budget. Construction requires the farm to use the same layout and
atomic-weight identities. No tank may have a last-change timestamp later than
the sequence cursor.

Every operation covers exactly [state.now(), operation.end), with end strictly
greater than start. The caller supplies complete integrated material amounts,
duties, capacities and operating-card data for that interval. This crate does
not turn rates into quantities, sample wall time, interpolate continuous
dynamics, invent startup/shutdown behavior, or schedule boundary events.

The admitted process sequence retains strict graph, kernel/card, layout and
atomic-weight pins across intervals. Its existing cumulative material and energy
accounting, telescoping process holdups, exact recycle convergence and lifetime
residual budget are reused. An operating-mode/card change is not silently
repinned. Explicit control/event ownership and qualified checkpoint transitions
remain outside this slice.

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

## Executable fixture and regression sources

The `plant_dispatch` example reuses the declared synthetic L0 reaction and
caloric data in the existing flowsheet fixture. It draws stored oil and H2 over
three contiguous intervals, sends two actual liquid products to one tank,
stores residue separately, and carries off-gas through a physical accumulator.
The accumulator stores internal energy as H minus its explicit ideal-gas PV;
its expansion/compression work enters the process first law.

Ten native regression cases independently project atoms and ash from the
fixture formulas, check total material across stocks/exports, calculate the
process energy balance, and exercise late capacity, actual H2 shortage, utility,
work, mapping, chronology and pinned-context refusals. Full operational
checkpoints, including the accepted sequence and release coverage, are compared
before and after refusals. Smaller accepted retries demonstrate that failed
intervals neither consume stock nor advance history.

On an authorized RCH worker or DSR build host:

    cargo test --locked -p forl-world --test settlement
    cargo run --locked -p forl-world --example plant_dispatch

Source/API review and independent arithmetic checks were completed. The
execution workspace was unavailable; these native tests and the executable
fixture have not been compiled or run in this session.
