# forl-tankage

## Well-mixed physical storage (BD-123.1, partial)

`TankFarm` holds actual `StreamInventory` stocks across accounting intervals.
Each tank has a typed `TankId`, immutable service and segregation class, a
declared mass envelope, a quality generation and optional release coverage.
Every occupied element, defined species, signed nanomole carry, ash account,
free salt and bound organic-chlorine account remains in the physical stock.
Mass is derived from complete inventories using pinned atomic-weight contents.

This is a pure in-memory development model. It performs no IO, samples no
clock or random number, and creates no durable conserved-column table or
admitted regulatory certificate. It does not close BD-123 or BD-123.1.

## Physical limits and segregation

`MassEnvelope` declares heel, minimum retained stock and maximum stock in
femtograms. The withdrawal floor is the greater of heel and minimum stock.
Initial empty tanks and receipts below the floor are admitted; a nonzero
physical withdrawal must leave at least the floor. Exact equality is admitted.
Both withdrawal and destination capacity checks use actual allocated material
mass, rather than multiplying opening mass by an unrounded requested fraction.
An indivisible ash or elemental grain can therefore change which limit binds.

These are explicitly mass limits. No strapping table, geometric fill level,
density conversion, conserved volume, pump hydraulics or tank thermal model is
inferred. The maximum may be zero to declare a tank with no admitted stock.

`SegregationRegistry` contains explicit classes and directed admission pairs.
Unknown classes refuse, and even a same-class transfer requires its declared
pair. Empty destination tanks do not waive their service restrictions. The
registry is supplied characterization, not a chemical compatibility prediction.
Capacity/floor refusals use 111 and forbidden commingling uses 116; these are
rejected physical actions rather than accounting faults. A gym consumer owns
the conversion of a rejected forbidden action into its requirement verdict.

## Exact movements and atomic publication

`receive` accepts a simultaneous batch with explicit input identities and
segregation classes. Duplicate identities within the batch refuse. Sorting by
identity precedes one n-ary material merge and one origin-retention pass, so
permuting a simultaneous batch changes neither its stock nor its witness.
Distinct calls are distinct declared events, even at an equal timestamp.
Material-changing events cannot precede an affected tank's last recorded event.
The API is not an idempotency ledger for external carrier messages; that is
separate movement-ledger work.

`withdraw` and `transfer` call `StreamInventory::split` or
`OriginInflow::split_stream` with the caller's `ExactApportioner`. There is no
apportionment implementation or production `forl-balance`/`forl-basis` edge in
this crate. `forl-stream` reexports the interface. Composition and tests inject
`forl-balance::IntegerApportioner` through a dev dependency.

`DrawFraction` expresses a scalar ratio and reduces it by GCD. It rejects the
undefined `(0, 0)` ratio; the injected allocator retains ownership of checked
denominator and product-domain errors. Retained stock is recipient zero and
withdrawn stock recipient one, so retained stock wins exact ties. The result
reports the actual withdrawn inventory and mass, not an asserted nominal mass.

Every operation prepares its complete new state before publishing it. A farm
transfer stages source withdrawal, actual destination receipt, source coverage
reduction and destination generation together. Unknown tanks, self-transfers,
bad dates, missing attribution, segregation, capacity, heel, allocator or origin
failures change neither endpoint. `TankFarm` is cloneable so a composition can
stage a larger receive/process/product-storage interval and publish the clone
only when the entire interval succeeds.

## Origins and product state

Crude and slop stocks require `OriginVec`; intermediate, blend and product
stocks forbid it. A product release is associated with tank state and never
creates product cohorts. Both initial stock and every receipt must have origin
mass exactly equal to their complete physical mass. Initial retention budgets
are enforced, and all inflows in a batch reach retention together.

Attributed draws use the stream layer's physical-child-mass allocation. A
separate nominal fraction of parent origin mass is not substituted. Full
material and origin apportionment receipts accompany every draw. Opaque origin
residuals that require unprovided movement history propagate
`ResidualHistoryRequired`; this slice does not reconstruct missing origins.
Moving a tracked stock directly into an untracked tank refuses. A process
composition must explicitly cross its material boundary before admitting
untracked product inventories.

## Quality generation and released quantity

A nonzero top-up increments the destination generation once per batch, even
when its composition matches the opening stock. A homogeneous draw keeps the
generation. Physically zero changes neither alter generation nor consume
coverage. Existing coverage survives a top-up as an explicitly stale release;
it is not silently renewed or converted to a missing-release diagnosis.

`release` binds a supplied quantity to the tank, current generation, effective
specification digest and present physical stock. It cannot exceed that stock.
It does not assert a laboratory result or confer authority to lift material.
`withdraw_covered` checks and consumes coverage for the actual integer draw as
part of the same staged physical operation. Missing coverage, stale generation,
wrong specification and exhausted quantity leave stock and coverage untouched.
Ordinary homogeneous draws also reduce remaining coverage by actual withdrawn
mass, floored at zero. A covered draw debits exactly once. No 403 refusal is
minted here; the CoA/authority consumer owns that refusal.

## Delayed modeled quality and product coverage (BD-341.1, partial)

`sample_modeled_quality` captures the actual Product/Blend stock, its quality
generation and material history, the complete supplied `ElementQualitySpec`,
and explicit sample/availability times. `PendingQualitySample` has no public
result accessor; its private report becomes available through `complete(at)`
only at or after availability. The original report remains bound to sample-time
stock even after a later fill. Empty stocks and availability before sampling
refuse. This is non-destructive modeled sampling; it does not consume an aliquot
or introduce instrument noise, a test method, or a sealed observation channel.
Standalone callers own the chronological sampling frontier. The world wrapper
always supplies its accepted process cursor.

`release_modeled_quality` accepts only that private-construction completed
witness. It checks completion time, configuration, material history, generation,
the complete effective specification, passing sample results and current stock.
The quality-history identity binds initial material and each subsequent n-ary
fill, so unrelated stocks with equal generation counters cannot share a sample.
Homogeneous draws preserve that identity, while limiting any later release to
the remaining mass. The current stock is independently evaluated again: exact
integer apportionment can alter a small remainder's elemental mass fractions.

The accepted modeled specification remains attached to coverage. Every covered
draw checks its actual apportioned child against those limits before publication;
a passing parent cannot make a failing child export valid. An off-spec child
leaves both stock and coverage unchanged. Zero draws retain their existing
semantics and require no evaluation of an empty material. The legacy trusted
`release` primitive clears this modeled specification because it asserts only
caller-supplied coverage, not a model result.

Applied sample IDs remain in farm state permanently. Replaying a sample after a
partial lift, a new decision, a later completion time, another release or a
quality-generation change cannot refill its allowance. A genuinely new sample
may replace coverage; quantities are never added. Release stamps the tank's
state-change time, preventing later consumption backdated before release.
The receipt binds both quality reports, quantity, decision, time and before/after
farm identities. Every refusal is atomic. `no_authority()` says false to every
flag; this is neither a method-qualified CoA nor `HA-COA-RELEASE`, and
does not close BD-341.1 or G-TANK-05.

`tests/quality_release.rs` includes independent integer water and sulfur
witnesses for delay, top-ups, two competing draws, replay, unrelated initial
stocks, exact-grain failures, chronology and specification changes:

    cargo test --locked -p forl-tankage --test quality_release --test exact_movements --test blending
    cargo test --locked -p forl-tankage --doc

## Identities and evidence

Farm configuration identity binds layout, actual atomic-weight contents, the
full supplied segregation registry, origin policy and every tank specification.
State identity additionally binds complete stocks, origin maps, generation,
quality history, release coverage, optional modeled specification, consumed
sample identities and last state-change time. The provisional digest domains are v3
for a tank and for the farm; no durable schema is frozen. The order in which tanks
and incoming batches are listed does not matter.

The consumed sample identities are a `forl_types::History`
(`forl.tankage.quality-releases.provisional.v1`): the farm's digest binds each sample,
its release and, since v3, the order in which the samples were released. A copy of the
farm and its digest cost the same after any number of releases.

`MovementReceipt` binds the request, timestamp, endpoints, before/after farm
identities, actual moved inventory and actual input inventory identities. The
request binds receipt identities and origin contents for a batch, or the exact
canonical ratio and any required specification for a draw.
For withdrawals and transfers, `moved_contents_digest` additionally binds the
exact returned origin attribution together with the material. It is absent on
receipts, whose request already binds each incoming contents value separately.

The generic allocator's receipt type cannot be encoded by this crate.
`Withdrawal`/`Transfer` preserve its complete material and origin receipt
vectors separately. A composition with the concrete allocator binds their
digests into its independently audited evidence. The native movement digest
does **not** claim to include arbitrary allocator proof identities or to be an
independent material-closure proof.

## Atomic blends with exact final-stock quality

`TankFarm::blend` takes distinct source tanks and exact `DrawFraction` requests,
one destination, one event time and an `ElementQualitySpec`. It sorts sources
canonically, stages every actual withdrawal, and performs one simultaneous
destination receipt. The final complete stock, including its opening heel,
must satisfy every supplied element mass-fraction limit before any state is
published. Quality is computed from physical atoms and actual weights through
`forl-stream`; nominal recipe percentages and rounded ppm values are not used.

All existing movement constraints still apply: source heel, destination mass
capacity, segregation, origin-service policy, chronology and exact allocator
errors. Any failure, including a final quality violation or overflow, leaves
every source, destination, generation and release-coverage quantity unchanged.
An `OffSpecification` error retains the prospective complete-stock report and
its failing named checks. It is not a successful movement receipt.

A successful nonzero blend advances destination quality generation once for
the batch and preserves source-draw coverage semantics. An earlier destination
release becomes stale; passing composition does not grant a new release. This
operator does not issue a CoA or manufacture the authority layer's 403 refusal.

`BlendOutcome` preserves each actual withdrawal, movement receipt and the
injected allocator's full material/origin evidence in canonical source order.
Its `BlendReceipt` binds event time, destination, each exact fraction, the
complete before/after farm, native withdrawal/receipt identities, specification
and final quality report. Generic allocator proof identities remain separate,
as they do for existing movements. The returned withdrawal contents are already
in the destination and are evidence, not extra external product.

Ten regression sources cover independently calculated blends, a contaminated
heel and corrective stock, finite-grain quality changes, late capacity,
segregation and source-heel rollback, canonical source order, malformed recipes,
empty stock, coverage invalidation and complete identity. The nominal synthetic
mixture contains 24 µmol carbon and 1 µmol sulfur: with the supplied integer
weights it is 320,000,000,000 fg, including 32,000,000,000 fg sulfur, and passes
an exact 1/10 maximum. Adding the contaminated heel makes the actual fraction
64/448 and refuses; extra clean stock restores 64/640 at the boundary.

    cargo test --locked -p forl-tankage --test blending

This is the exact physical prerequisite of §20.6, not a complete BD-341
certification implementation or a nonlinear blending optimizer.

## Validation and remaining work

Independent regression sources cover heterogeneous integer material, FX-EDR-02,
more than eight retained origins, actual-grain limits, failure rollback after
late injected allocator errors, canonical simultaneous receipts, chronology,
quality/coverage, unknown routes and complete stock identity. They run in the
workspace suite. On an authorized RCH/DSR host:

    cargo test --locked -p forl-tankage

The separate unitops composition feeds the existing physical cut kernel from
real withdrawals across multiple intervals and accumulates its actual products
in tanks. It adds its own external-boundary conservation checks and allocation
receipt identities; the native tank layer itself makes no energy claim.

Layered withdrawal, geometry, ordered incompatible mixing and deposit kinetics,
thermal storage, legal title, durable external-message replay protection,
carrier operations, CoA authority and durable qualification remain separate work.

## Finite FIFO linefill and material interfaces (BD-123.3, partial)

`linefill::LinefillPosition` holds a finite shipper-side material position as
ordered lots. Each batch has a distinct identity, cycle reference, versioned
`GradeToken`, exact `TankContents` and explicit exogenous eligibility time.
Equal grades do not merge batches. A partial discharge keeps the front lot's
identity; a later eligible lot cannot pass an ineligible front. Capacity is
checked against complete actual mass in femtograms, including traces and ash.

Every occupied old-tail/new-head grade pair requires a supplied
`MaterialInterfaceCard`, including an explicit card for zero intermixing.
Nonzero cards split each neighbor through the injected `ExactApportioner` and
place retained-old / transmix / retained-new in that order. The transmix grade
must admit both source classes under the declared segregation registry. Its
eligibility is the later contributing eligibility time. Exact rounding may
produce no transmix mass; no empty deliverable lot is created, and the supplied
interface identity remains consumed. No other boundary is mixed by that event.

The cut weights apply to physical material accounts, not nominal mass or
volume. Tracked positions use `OriginInflow::split_stream`, which apportions
origins to the actual physical child masses. Material checks compare complete
normalized inventories, including species carries, attributed elements, ash,
free salts and bound organic chlorine. Interface mixing applies the declared
origin retention policy. Missing residual history continues to refuse rather
than reconstructing unknown cohorts.

Receive and discharge publish a complete candidate only after all checks pass.
Invalid timing, capacity, FIFO identity, segregation, origin, exact-grain or
allocator failures preserve stocks, time, replay history and receipt head.
Positive requested cuts that move no physical grain refuse. Position limits
bound active lots, retained operation records and lifetime lot identities;
discharged identities cannot be reused after the position empties.

An exact operation replay returns the original immutable receipt without
calling the allocator, rewinding state or producing another parcel. Conflicting
reuse of an operation identity refuses. This replay protection belongs to the
in-memory position; restart persistence and external carrier-message ingestion
are separate work. A destination consumer must stage the carrier position and
its receiving tank together, then accept only a newly produced parcel.

Receipt identity binds before/after physical and replay state, request, time,
prior head, exact moved contents, actual mass and any interface lot. The trusted
allocator adapter supplies `proof_digest`; it must hash the complete concrete
receipt. Separate count- and domain-bound material and origin proof vectors
are included in result and receipt identities. The physical position digest
excludes replay state, while the full state digest includes it. Since v2 of the
state digest the retained operations and lot identities are histories too, so it also
binds the order in which they came and costs the same after any number of them. The
receipt head remains a separate chained identity to avoid hashing an after-state into
itself.

The source regressions cover true FIFO order, both-neighbor cuts, heterogeneous
material, actual-child origins, single-grain rounding, integers beyond floating
point precision, replay, identity exhaustion, late allocator failures and
atomic rollback:

    cargo test --locked -p forl-tankage --test linefill

This is an in-memory physical slice using provisional native references and
digest domains. It supplies no hydraulics, residence-time prediction, density
or BBL60 law, nomination/allocation economics, custody ticket, title transfer,
authority decision or frozen durable schema. The full BD-123.3 remains open.

## Nonlinear characterized blends

`TankFarm::blend_characterized` composes the existing exact physical blend
with the `forl-stream::blend` Refutas model. The request supplies one
`TankBlendProfile` per distinct source, a destination profile when its opening
stock is nonempty, exact `ElementQualitySpec` limits, a `RefutasCard`, and a
temperature-qualified `BlendGrade`.

A tank profile binds tank ID, quality generation and complete characterized
inventory. Both generation and inventory must match: a homogeneous withdrawal
changes inventory without changing generation; emptying and later refilling a
tank with identical material changes generation even if its inventory digest
matches the original snapshot. Neither case silently reactivates an old
profile. Supplied profile admission remains explicit model evidence.

The operation stages the native `TankFarm::blend` on a candidate farm. Thus
actual draws, heel floors, segregation, destination capacity, origin handling,
exact element constraints and release coverage retain their existing owner and
behavior. It then propagates source profiles through native exact homogeneous
splits, checking each moved profile against the actual withdrawal and every
remaining profile against the staged source inventory. A custom allocator
cannot silently substitute different material on its second invocation.

The Refutas inputs are these actual moved stocks plus the complete opening
destination stock. Zero draws carry zero weight. The destination's final
inventory is independently checked against the derived profile, and viscosity
bounds must pass at the requested temperature. Only then is the candidate farm
published. Missing/stale profiles, exact composition failures, nonlinear model
errors and final viscosity failures all leave source stocks, destination stock,
coverage and generations unchanged.

The result retains the native physical blend outcome, final estimated quality,
grade assessment, updated destination profile, remaining source profiles and
native profile-allocation evidence. Its digest binds physical movements, the
model and grade, opening/derived profiles and final assessment. A successful
receipt still invalidates prior destination release coverage; no new release
is inferred from a passing physical constraint.

Eleven native regression cases cover an actual equal-mass 10/380 cSt blend,
heel-induced refusal, missing heel characterization, integer child-mass
weighting, successive real blends using derived profiles, identical-stock
generation reuse, exact sulfur refusal, temperature mismatch, canonical
source ordering, release invalidation and wrong/extra profile inputs.
Independent Refutas witnesses and source/API review were completed. The
execution workspace was unavailable; native testing requires an authorized
RCH/DSR worker:

    cargo test --locked -p forl-tankage --test characterized_blending

This is an estimated homogeneous Newtonian-oil model at a supplied temperature.
No assay, method qualification, laboratory observation, temperature conversion,
volume shrinkage or product-release authority is manufactured.

## Explicit tank availability

Existing tank seeds enter `TankAvailability::InService`. The explicit
`transition_availability(TankAvailabilityTransition)` operation requires the
current farm digest, tank identity, a monotone timestamp, a changed availability
state and caller decision evidence. No `TankSpec` or `TankSeed` field is added.
The world wrapper additionally enforces its accepted process boundary.

The transition changes only availability, its chained history and the last
accepted tank timestamp. Contents, origins, quality generation/history, modeled
specification and remaining release coverage survive unchanged. Its receipt
retains before/after tank and farm identities. Availability history prevents a
same-time outage/recovery cycle from recreating the original farm identity;
stale requests cannot overwrite an intervening decision. The provisional tank
state digest advances to v3 to bind this new state.

Shared receive/draw primitives refuse `TankError::OutOfService` for positive
actual movement. Transfers and both blend paths inherit these guards, as do
world charges/rundowns, cargo and lifts. Exact zero flow is allowed even when a
positive requested ratio apportions to zero; no phantom movement is assumed.
All checks precede publication, so refused draws spend no coverage and a late
receiving refusal cannot consume source stock. No numeric refusal is invented.

Outages retain existing physical stock rather than deleting it or rewriting the
declared geometric/mass envelope. Recovery is explicit; advancing time does not
restore service. Outage calendars, maintenance authority and thermal consequences
remain separate plan work. The source regressions cover preserved material and
quality, all movement directions, chronology/replay, exact-zero draws and atomic
blend refusal:

    cargo test --locked -p forl-tankage --test availability

## Screening whole-oil receivers

`TankFarm::assess_crude_receipt` stages an ordinary native receipt and passes
the complete opening stock and simultaneous inflow to a caller-supplied
whole-oil screen. The two inputs are `GradeMasses`: canonical grade-revision masses in fg, and
the oil whose grade the origin ledger no longer keeps, with the grades that it can be of (§14.7).
The opening stock includes its heel. The screen decides whether that rest matters. A missing
origin ledger returns a typed error before publication.

`receive_screened_crude` stages the same native operation and publishes when
the supplied admission screen passes. `transfer_screened_crude` stages the
native two-tank movement first, then screens the actual apportioned child
against the destination stock. Either failure leaves both endpoints intact.
A successful receipt binds the native physical movement to the external
screen's evidence digest. Ordinary physical receipts retain their original
semantics. The composition root selects the screening policy for transactions
that require compatibility admission.

The `screened_crude` example in `forl-unitops` composes these operations
with the assay crate's Wiehe rule. On authorized RCH/DSR hosts:

    cargo test --locked -p forl-tankage --test screened_crude
    cargo run --locked -p forl-unitops --example screened_crude

## What a digest binds (RC-28)

A farm's digest binds every tank with its passport and limits, every lot with its material, its origins and its samples, what is out of service, and the
history of receipts, draws and transfers. `tests/rc_28_binding.rs` changes one fact at a time in forty random plans and asks for another digest each time. The functions that write a digest take their
record apart completely, so a new field does not compile until somebody has decided about it. `tests/rc_28_linefill.rs` does the
same for a line with four batches, a cut between each two of them and two deliveries.

Left out on purpose:

- In a linefill, the layout, the weights, the segregation, the specification, the grades, the interfaces, the time constant and the origin budget: the
  configuration holds their digests, and the position holds the configuration.
- The receipts of a linefill and their head: they are made of this digest. Each applied operation is bound with the result of its receipt.
- A receipt's name that the farm keeps beside its lot: the history binds it.
- The order in which a line's catalogue lists its grades and its cards. It is sorted first.

## The movement ledger (BD-123.2)

`MovementLedger` keeps every physical move of oil once (plan section 20.5). It moves the oil itself: `fill`, `draw`, `transfer` and `blend` work on a copy of the farm
and publish it only when the move is written down, so the amount in the ledger is the one that left and arrived. A refusal changes neither the farm nor the ledger.

- **One event for each movement.** `LedgerMovementEvent` has two arms. `Custody` is for oil that crosses the border of the site, over a line, a berth or a rack: a ticket, a
  measurement, two parties, a title point and the reference to the act `HA-CUSTODY-TICKET`, without which it is refused. `Internal` is for charges, rundowns, transfers and the draws
  of a blend. It has no field for a ticket, an act or an owner. `matched` pairs events with movements by their numbers, not by their count, and holds each event against the places,
  the amount and the kind of its movement. Whoever keeps the accounts calls it too.
- **Before anything moves** the lineup has to be known and to lead from and to the right places, and the segregation classes of the oil, the pipe and the tank have to agree (116). Out of a
  product or blend tank oil crosses the border only with a certificate. Without one the ledger refuses and gives no code, because 403 is `forl-warrant`'s.
- **Ten numbers.** `CustodyMeasurement::of` works out a cargo from five readings: total observed volume, free water, density, CTSh, and sediment and water as CSW. Gross observed volume, CTPL, gross
  and net standard volume and the mass in air follow from them by `forl-qty`'s cards, and each is a claim that names its inputs. Whether the volumes have custody grade, and why not,
  says the card and not the caller; with a ticket asked for and no table of the operator's, 209 comes beside the volumes. The mass of the movement is the farm's own and exact. Where the
  measurement differs, somebody has to ask why, and nothing here does yet.
- **A chain.** `Entry::record` binds every fact of an entry, and the head binds all records in their order. `chain` makes the head again from stored records.

Nothing here is a durable format (ADR-017). The ledger lives in memory, and so does the approval: the reference names a record that somebody else has to keep.

    cargo test --locked -p forl-tankage --test bd_123_2
    scripts/e2e/bd_123_2_movements.sh

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "linefill", paths = ["src/linefill.rs", "src/linefill/**/*.rs"] },
  { name = "tankage", paths = ["src/availability.rs", "src/blend.rs", "src/characterized.rs", "src/compatibility.rs", "src/coverage.rs", "src/error.rs", "src/farm.rs", "src/model.rs", "src/quality_release.rs", "src/segregation.rs"] },
  { name = "movements", paths = ["src/measurement.rs", "src/movements.rs"] },
]
```
