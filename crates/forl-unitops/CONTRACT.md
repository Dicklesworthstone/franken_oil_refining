# forl-unitops

## Native FCC feed, finite air and combustion (BD-113)

`FccL1Card::solve(input, weights)` derives its oil mass flow from the supplied
exact CHSN feed and accounting duration. There is no independent oil-rate input.
The caller supplies the same versioned `AtomicWeights` model used to interpret
material elsewhere; checked conversion to nanomoles and integer femtogram mass
rejects missing weights and overflow before solving. The output retains the
exact feed mass, derived kg/s, and the digest of the actual weight values and
edition. `ElementInventoryUmol::mass_fg` exposes the same checked mass
derivation to callers. A nonpositive or nonfinite duration or derived rate
refuses.

The riser (`fcc::riser`) cracks four lumps in an adiabatic plug flow. Its rate constants and heats of reaction are Han and
Chung's, as John, Patel and Mujtaba (2018) print them. The oil enters as a liquid below its boiling point and vaporizes at the
foot, where gas and catalyst take one temperature. Contact is either given in seconds or follows from a pipe's size, the gas
law and a published slip factor. Two factors belong to the unit: the catalyst's activity and its extra coke. The card's
defaults are fitted to all four published operating points of one plant. `FccL1Card::riser` runs the riser alone, at a given
circulation and catalyst temperature.

The riser's outlet temperature is held. For each trial temperature of the regenerator, the solve finds the circulation that
gives this outlet, then the coke, then the heat that burning it leaves. Heat to warm air into flue gas comes from FrankenSim's
gas data (`fs-thermochem`, through `forl-thermo-bridge`), for the actual mixture. The data hold no sulfur, so the little SO2 is
warmed as CO2. The coke brings its own warmth from the riser.

The solve refuses 108 if the coke cannot heat the oil even with the regenerator 50 K above the riser, 110 if the regenerator
would pass 1250 K, 107 if the oil cracks too fast for the riser's 20 steps and no warmer bed gives an answer, and 106 if the air is below 300 K, where the data
begin.

Each temperature trial projects the kinetic total coke mass onto actual CHSN
material before calculating heat or air demand. The target is the exact floor
of integer feed mass times the supplied binary64 kinetic fraction, without an
inventory-to-float-to-integer round trip. Hydrogen is a fraction of total coke
mass; deposited sulfur and nitrogen occupy that same mass budget. Carbon and
hydrogen stock shortages refuse instead of being clamped. Nitrogen is selected
in pairs and hydrogen in groups of four so the modeled molecular species and
oxygen demand close exactly. Every unused feed atom remains in the aggregate
hydrocarbon product.

The result reports exact coke and oxygen masses, the floored kinetic target,
and its nonnegative shortfall from actual coke. That shortfall is strictly less
than the mass of one carbon micromole plus four hydrogen micromoles; flooring
the original target contributes less than one additional femtogram.
The outer temperature solve checks
the final heat residual even when its temperature bracket becomes narrow.
Material infeasibility refuses 108, nonconvergence refuses 107, and upstream
integer-arithmetic refusals retain their code and origin.

An infeasible endpoint triggers a bounded scan of 64 temperature intervals for
adjacent feasible trials bracketing a heat root. So does an endpoint at which
the riser cannot be solved, because a cool bed asks for more catalyst than its
20 steps can follow (RC-33.21: before, 401 of 2,415 foretold runs in Burgas were
refused although their bed lies below 1250 K). Such samples break the
adjacency chain, and all other errors propagate. This preserves interior
roots without clamping an inadmissible trial into a fake bracket. The scan is
not a global existence or branch-continuation proof.

Combustion heat uses the actual carbon sent to CO2 and CO and hydrogen sent to
water with the card's existing C/H heating values. The actual required oxygen
mass, including excess O2, determines thermal air demand using the supplied
`air_oxygen_mass_frac` (default 0.232). Excess O2 is given as an analyzer reads
it, as a share of the dry flue gas. In card 2.0.0 it was a share of the oxygen
needed, and the same number then meant about a fifth of the spare air. These
quantities drive the heat balance and the blower check. Invalid kinetics and
invalid kinetic fractions refuse; no normalization manufactures a feasible yield.

Scaling material and duration together preserves throughput, with intensive
results agreeing within the solve tolerance despite material-grain rounding.
Changing only duration changes throughput and thermal rates. The C0
chain supplies 2.6--2.9 seconds of contact and requires every
generated case to succeed; it does not skip rejected cases.

`network::fcc::FccKernel` wraps this reduced solve in a native interval kernel.
Its three inlets supply an attributed CHSN oil pool, finite dry O2/N2 air and
molecular H2O dispersion steam. Air composition and steam rate come from the
actual supplied stock and interval. Insufficient oxygen or excess blower
demand refuses. Selected air is debited with native apportionment receipts;
unused air and its allocated inlet enthalpy leave through a separate outlet.
The other outlets are a distinct aggregate hydrocarbon pool with dispersion
steam, and actual CO2/CO/H2O/SO2/O2/N2 flue gas. Admitted attributed reactions
expose exact extents for independent material and molecular closure audits.
Inert N2, excess O2 and signed inert/steam carries remain accounted.

The supported boundary is explicit: feed and product must be distinct
attributed lumps or pseudocomponents; feed may contain only C/H/S/N, with no
ash, oxygen, Ni/V or trace accounts. Air contains only the bound O2/N2 species,
steam only the bound H2O species, and supplied O2 must be whole micromoles.
Unsupported accounts refuse rather than disappearing or acquiring an
invented disposition.

Caller-supplied caloric cards on one reference determine outlet enthalpies and
the complete external heat duty. Actual oil, air and steam inlet enthalpies must
agree with the declared temperatures within the source card's energy band.
The discrepancy from the reduced model's cooler and ambient heat loss is
reported and bounded by a supplied correction power times the interval;
zero allowance requires agreement without additional correction service.
Gross heating and cooling remain separate, including mandatory cooling when
supplemental heating is needed. Mandatory cooling rounds upward to whole
joules, retaining its signed roundoff: subdivision can conservatively add less
than one joule per interval but cannot erase a positive cooling service.
The derived card binds the model, material bindings, weights, calorics,
operation and limits.

The four kinetic yields remain a reduced-model report, not native gasoline
and gas compositions or qualified product assays. Supplied calorics and an
explicit correction do not qualify the reduced C/H heating-value law, missing
sulfur-oxidation heat in that law, steam phase equilibrium or a complete plant
physical model. The coke's hydrogen (7 wt%) and the regenerator's heat loss (1,500 kW) are assumptions. Catalyst activity
dynamics and continuation from a previous steady-state branch remain open. BD-113 remains open.

Regression sources in `tests/bd_113_fcc.rs` cover exact mass and element closure,
duration covariance, thermal-rate scaling, independently reconstructed heat and
oxygen demand, atom-grain loss, weight provenance, missing weights, overflow,
invalid kinetics, infeasible coke composition, the feasible-interior-root
case, and 1,125 operating points from 500 to 540 °C at the riser outlet, of which two rightly refuse.
Internal material tests retain an independent atom/energy witness and
known exact rational products at the binary64 and i128 boundaries.
`tests/network_fcc.rs` adds finite-air refusal, distinct product/flue routing,
independent material/energy audits and planted ledger violations, actual
inlet temperatures and carries, correction limits, simultaneous utilities and
mandatory-cooling subdivision regressions. `tests/plant_cracker.rs` compares the riser with SciPy and with a plant, and closes
the first law over the regenerator with absolute enthalpies. `tests/refusal_codes.rs` holds that a regenerator outside its
box refuses with 106, and that a flash and all that run one pass on the code of what refused below them.

    cargo test --locked -p forl-unitops fcc::
    cargo test --locked -p forl-unitops --test bd_113_fcc --test bd_058_c0_chain --test plant_cracker
    cargo test --locked -p forl-unitops --test network_fcc

## Clocked delayed-coker drum custody (BD-116, native L0 slice)

`coker::cycle` supplies the nine-phase Fill, SteamOut, Quench, Drain, Unhead,
Cut, Head, Test and WarmUp timing law. Every duration is a positive supplied
integer number of nanoseconds. One to three drum pairs share that timing;
each drum has an explicit offset relative to an epoch. Negative offsets
normalize into the period. Fill windows cannot overlap within a pair, but a
declared receiving gap is permitted. Positions are analytical and half-open:
an observation or requested stop does not restart residence time. A physical
interval that crosses a phase edge refuses instead of assigning integrated
feed to the wrong phase. Widened arithmetic covers signed-clock extremes.

`network::coker::CokerDrumBank` gives that timing physical consequences.
There is one inlet and continuous-product outlet per pair, a final common
cut-coke outlet, and one actual `ProcessHoldup` per drum. Inlets are already
converted material from an upstream conserving reaction kernel. A declared
component/free-trace partition selects retained coke; bound organic chlorine
always follows its owning component. All other material leaves continuously.
No reaction, empirical yield, omitted co-reactant or waste sink is invented.

Only a filling drum accepts its pair's feed. Coke remains in its original
material accounts throughout steam-out, quenching, draining, unheading and
cutting. It leaves at the **end of Cut**, when the drum enters Head. The law
extends before the epoch, so a cold start supplies empty drums explicitly;
an offset drum does not generate a fictitious prior-cycle batch. Opening
stock after cutting, or at an exact new Fill start, refuses. A checkpoint
inside Fill may retain its actual stock. Unknown partitions, wrong layouts,
non-coke opening stock, invalid opening energy and unhandled phase edges
also refuse. Inclusive mass capacities apply both to opening stock and to
newly accumulated coke before any candidate output is accepted.

The supplied source card binds a pure fixed-state caloric evaluator returning
total H and PV for actual material. Stored U is H-PV. The kernel evaluates
Q = change in stored H + outlet H - inlet H and W = change in stored PV.
Empty inventory cannot carry H or PV. Full discharge exports full H; its
associated PV work is explicit. Heating/cooling are retained separately for
independent pairs, with common-cut mixing treated separately. Directed work
is retained per drum. Opposite demands cannot cancel before shared utility
limits see them. `evaluate_interval_with_utilities` and the ordinary interval
method evaluate the same physical result. The source card additionally binds
layout, atomic weights, timing, normalized offsets, partition and envelopes.

The kernel exposes its next phase edge through
`UnitKernel::next_interval_boundary`. `MapError` preserves that hook, as it
does the existing batch accumulator's physical cycle. Native graph discovery
checks the complete kernel roster and pins before a host integrates feed.

This is an L0 custody/timing composition, not qualification of the aggregate
Volk/Gary-Handwerk correlations. Actual steam, quench water, transient drum
temperatures, decoking methane, cutting hydraulics, reliability and calibrated
coke composition require their own physical models. BD-116 remains open.
Regression sources cover phase counts over 30 days, exact material/energy
closure, trace ownership, refinement, availability, capacities, impossible
opening stocks, model pins and zero-net/nonzero-gross utilities. They run in the
whole suite (`scripts/e2e/rc_01_main_builds.sh`).

    cargo test --locked -p forl-unitops --test coker_cycle
    cargo test --locked -p forl-flowsheet --test coker_drum_bank
    cargo test --locked -p forl-world --test coker_campaign

## Gas-plant fractionation with actual reboiler and condenser service (BD-112.3)

`network::gas_plant::FractionatorKernel` composes native Fenske–Underwood–Gilliland
separation with exact material apportionment and caloric liquid distillate and
bottoms ports. The total condenser evaluates the actual distillate inventory in
both phases at the declared top temperature and pressure. Its gross cooling is
`(R + 1) * (H_vapor(D) - H_liquid(D))`, rounded once to integer joules with the
rounding residual retained. Reboiler demand equals that cooling plus the exact
integer external enthalpy increase. Both gross loads have independent limits
and remain visible to shared flowsheet services even when net heat is zero.

The derived card binds all component/molar characterizations, trace routes,
atomic weights, caloric data, native solver settings, key recoveries, reflux,
installed stages, product states and utility limits. Every original material
account and native apportionment receipt survives. Empty feed gives empty
products and zero services; phantom inlet energy, inactive nonempty designs,
noncondensing distillate and a required cooling reboiler refuse. Uncharacterized
component or free-trace overhead bypasses are excluded from this total condenser;
bound chlorine remains with its characterized component.

Relative volatilities, Underwood feed quality and boiling product states are
explicit supplied characterization. This shortcut model does not infer phase
equilibrium, a partial condenser or a subcooler. L1 identifies the model form.
Twelve native regressions cover the known binary FUG result, actual material and
caloric states, reflux-dependent gross services, utility limits, carries/traces,
large unsigned service totals, rejected domains, identity and detailed adapters.

## Kremser gas recovery with actual lean oil and interval capacity (BD-112.3)

`network::gas_plant::absorber::AbsorberKernel` accepts actual wet gas and
solute-free lean liquid, derives the native molar L/V from those inventories,
and emits residue vapor plus complete rich liquid at the declared contact T/P.
Its bounded signed heat is `sum(Hout) - sum(Hin)` on one common reference.
Carrier elements, ash, bound chlorine, free-trace routes and integer
apportionment receipts remain in their original accounts. Zero stages or a
missing phase preserve the native bypass routing; loaded solvent refuses.

An optional mol/s capacity applies to the native characterized gas-component
moles. Free trace accounts retain exact material and caloric treatment but
have no separate gas-molar characterization in this shortcut. A supplied rate
requires explicit start/end endpoints on every evaluation path, including
error-mapped and detailed utility calls. Untimed calls refuse; timed calls
widen endpoint subtraction to i128 nanoseconds before the native C1 rate
check. Gas still counts toward handling capacity when contact is inactive.

Derived cards bind every molar characterization, K value, trace route, contact
state, stage and rounding setting, duty bound and rate cap. The report retains
actual gas/lean amounts, component recoveries, product caloric evaluations,
exact elapsed nanoseconds and the evaluated rate. This is a declared
constant-flow, solute-free-solvent shortcut; solvent evaporation, loaded-lean
desorption and heats of mixing require other characterized models. Ten native
regressions exercise independent material/energy answers, actual lean-flow
response, signed duties, capacity and interval boundaries, identity and
no-contact/loaded-lean cases.

## Gross utility service at the physical boundary (BD-111 / BD-120)

`UnitKernel::evaluate_with_utilities` and
`evaluate_interval_with_utilities` return one `KernelEvaluation` containing
the physical `KernelOutput` and `UnitUtilityDemand`. The latter carries separate
nonnegative heating, cooling, shaft-work input and shaft-work output totals in
joules for the same complete accounting interval. These are external services;
internal heat recovery must not be counted again as an external utility.

`UnitUtilityDemand::check` widens the four u64 amounts to i128 and requires
heating minus cooling to equal `heat_into_unit_j`, and shaft-work output minus
input to equal `shaft_work_by_unit_j`, exactly. A mismatch is an energy-account
failure (103). The flowsheet performs this check independently before accepting
a unit and applies shared capacities to the gross directions after convergence.

Existing kernels default to one service direction per signed Q/W term,
including i64::MIN without negation overflow. The interval default calls the
existing interval evaluator, preserving clocked behavior. A unit that models
simultaneous services overrides both detailed methods; `MapError` forwards
them unchanged. Its complete service model and operating parameters belong in
the derived card identity. Net-only convenience calls remain available for
consumers that only need physical products and first-law terms.

## The model behind a unit (BD-111, partial)

`cards::UnitCards::load` takes the bytes of `registries/unit_cards.toml` (§16.2.6), one row for each model of a unit that is one of the 25 kinds:
what the model is, the zero from which its heats count, the published cases that it rests on, and what it assumes. A `UnitCard` gives a kernel
its `EnergyCard` and, if the model has fixed reactions, the `StoichMatrix` that forl-balance admitted.

- One bad row refuses the whole table. forl-registry raises 902 `registry_load_rejected` for what breaks a rule of the table, forl-balance 102
  `reaction_matrix_not_conserving` for reactions that make or lose atoms. Both come out as they were raised.
- A row with reactions holds the digest of their balance, `StoichMatrix::proof`. Loading works it out again and believes no row.
- A network that counts its heats from another zero gets 924 `energy_reference_mismatch` (`UnitCard::energy`).
- `ReactorKernel` takes the reactions of its card. So the shift beds book `CO + H2O -> CO2 + H2`, and a model that does something else than its
  card says is refused 102. The reformer's card has none: its lumps are made from methane and hydrogen on the ledger.

A digest of a card in a receipt is that of its row, bound to the unit's own parameters by the kernel. Mixers, drums, heaters and the site's
boundary are none of the 25 kinds and have no row.

## What can stop a unit, and how near it came (BD-111, partial)

`KernelOutput::limits` holds one `limits::LimitUse` for each limit that the evaluation met: its name, the value in words,
its origin (`Physical`, `Contract`, `Permit` or `ModelAssumption`, §42.4), the value and the range. Where a kernel checks a
value itself, it checks and reports with the same `LimitUse`, so a run is refused exactly where an accepted run says that
the limit is. Where a model below it checks, the report takes the model's own constant.

`room()` is 1 in the middle of a range, 0 at an end and less than 0 beyond it. With one end it is the distance from that
end as a share of it, at most 1. A low end of zero says only that a quantity cannot be negative, and counts as none.
Of many trays, beds or stations, the one with the least room is told.

- `passport(unit)` gives the id `PP-<site>-<unit>-<name>`, or the id that the site gave the limit. A plant without a site
  number has none, and none is made up for it.
- No digest binds the limits. They follow from the inlets and the card, which are bound.
- What a unit finds only by solving, such as a tray that runs dry, is no range of a value. It refuses and is not told of.
- Every kernel here tells of what it checks between two ends: a heat duty, a blower, a drum's coke, a source's capacity, a
  law's range. Mixers, splitters, the dispatch of fuel gas, the Claus furnace's air and the batch store check no such value
  and tell of none. A heat duty whose two ends are one is prescribed and is no limit, and neither is
  one between the smallest and the largest `i64`, which mean that there is no end.

`passport::ConstraintPassport` is what a plan, a card or a handoff cites of a limit (§42.4): its id, origin, owner, value,
schedule, evidence, age and dual range. It has canonical bytes, and no schema is frozen.

- Its value is a `Quantity` with its basis, or a `Capacity` that says which day is meant. Whoever reads it names the
  dimension, and another one is refused.
- `is_stale` holds once the confirmation is older than the passport allows, and for one that lies ahead. Who is then woken
  is not decided here (BD-180).
- `at` takes the value of the schedule's segment that holds the instant. An end belongs to what follows.
- Nothing makes passports of the limits yet. That takes an owner and evidence, which a card has to name
  (`registries/unit_cards.toml`, not written).

`kind::UnitKind` has the 25 kinds of §16.2.1. What a hydrotreater, a lube plant or a header works on is a `ServiceTag`.
`of_card` and `of_unit` read the kind from an id. Cards of splitters, sites and the like name no kind, and nothing refuses
them yet.

## Reacting L0 conversion vectors (BD-119, partial)

`l0::L0ConversionCard` evaluates supplied, named operating modes with bounded
delta-base conversion fractions. Each reaction channel names an actual
reactant coordinate from an admitted `AttributedReactionCard`; the negative
stoichiometric coefficient and actual available inventory determine the maximum
whole-micromole extent. Molecular drivers include their signed nanomole carries.
Fractions use the shared quantizer and exact apportioner, with ties retaining
reactant. No floating-point material quotas or second allocator are introduced.

All channel extents are evaluated from the same inlet, then applied together by
the balance owner's reaction engine. A shortage of a co-reactant or a shared
feed refuses the complete result with the native refusal intact. The card does
not silently scale competing channels, borrow products from a future step, or
create hydrogen. Defined species change only by the admitted reaction columns;
unchanged material, trace and ash accounts pass through. Every attributed
component whose carbon or hydrogen is changed requires a declared H/C band,
checked on the actual integer product. Inputs outside their declared DOE box
or evaluated fractions outside [0,1] refuse instead of extrapolating.

The declared basis is `ReactantConversionFraction`: these are stoichiometric
conversion vectors, not calibrated mass- or volume-yield tables. Reports carry
L0 and decision-only credit. The card identity binds its admitted reactions,
variables and domains, modes and slopes, drivers, H/C bands, basis and
quantization denominator. No fitted refinery coefficients are supplied by this
API, and it does not confer truth-rung or model-form admission.

`network::l0::L0VectorKernel` mixes actual feed and co-reactant streams and emits
the complete reacting effluent. A declared fixed phase roster determines the
caloric evaluation; bound chlorine follows its pseudocomponent, and free trace
phases are explicit. This partition is not a flash or separator. The required
signed utility duty is total outlet enthalpy minus all actual inlet enthalpies
on one reference, checked against the operation's allowed range. Reaction heat
is not added again. A downstream separator consumes this actual effluent.
The adapter binds every operating and caloric parameter, re-admits the reaction
card under that identity, and supplies the executed extents for independent
molecular and energy audits.

This first BD-119 slice supports physically declared conversion scenarios. The
full family card roster, calibrated mass/volume yield vectors, density and
`IdealVol60`, heteroatom-specific families, catalyst holdups, economic planner
fitting and qualification remain open. Native Rust execution is required on an
authorized RCH worker or DSR build host.

## Weather-sensitive cooling with actual water (BD-118.2, partial)

`CoolingWaterCard` supplies a bounded sensible-cooling characterization using
the existing countercurrent `ExchangerCard`. Weather arrives as an explicit
wet-bulb temperature; supplied approach determines water supply temperature.
Area, clean U, actual interval heat capacities, fouling, return-temperature
ceiling, process-temperature floor and rated duty determine capacity. It
performs no IO, clock sampling or random draw.

`network::cooling_water::CoolingWaterKernel` takes real process and pure H2O
streams, preserves both inventories exactly and transfers equal/opposite
integer joules. External heat and shaft work are zero. Process temperature
comes from the actual inlet enthalpy, and the actual water enthalpy must match
its declared supply state; a recycled warm stream cannot become a free cold
source. Absent process or water yields zero cooling with the actual unmet
request. Mixed references, unsupported water constituents, out-of-domain
states and unresolved caloric inversions refuse.

After continuous heat-capacity limits, actual integer-joule endpoint limits
bound the transfer again. Both resulting totals must have an exact caloric
inverse within the specified temperature ranges and iteration budget. The
report separates thermal limits from integer-grain limits, and records actual
delivered/unserved heat and both temperatures. Identity binds layout, actual
weights, caloric coefficients, geometry, weather, fouling, interval, demand and
inversion budget. Card parameters are supplied characterization, not evidence
of L1 qualification.

The 17 regressions include independent unit material/energy audits, nominal and
hot weather answers, fouling, scarce/zero water, empty process, return and duty
caps, signed carries, foreign references, identity changes and a ties-to-even
case where the continuous allowance is 1 J but actual endpoint totals allow 0.
The native capacity prediction validates both real references before using
private zero-offset thermal trial states; uncapped hypothetical transfer cannot
overflow a real inlet offset before the smaller admitted transfer is selected.
Zero and reverse temperature head bypass without an unused reverse transfer. The
runnable `cooling_service` example audits its result before reporting it. Rust
parsing/formatting, source review and independent arithmetic checks passed. They
run in the whole suite (`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-unitops --test cooling_water --test network_cooling_water
    cargo run --locked -p forl-unitops --example cooling_service -- 295 100 0 300000

This slice excludes IF97, phase equilibrium and condenser latent duty, cooling
tower evaporation, hydraulics and pump power. It does not close BD-118.2.

## Wastewater recovery with explicit destinations (BD-118.2, partial)

`WastewaterCard` mixes actual inlet inventories and uses the existing `CutCard`
and balance apportioner to produce effluent, recovered oil and treatment
residue. Every active component/free trace needs a supplied recovery row;
organic chlorine follows its bound component, including trace-only carriers.
Signed molecular carries, attributed elements, ash and salts remain accounted
for. Removed ammonia and COD-bearing material are transfers to residue, not
invented biological reactions or destruction efficiencies.

The card binds supplied characterization provenance, layout, actual atomic
weights, the characterized temperature/pressure, canonical recovery ratios and
exact feed/removal capacities. Missing characterization, missing water in a
nonempty feed, unknown recovery routes and exceeded capacity refuse; untreated
mixing is not returned as successful treatment. Reports retain every inlet and
outlet identity and actual per-account feed/product masses.

`network::wastewater::WastewaterKernel` accepts a declared number of real source
ports and returns all three inventories on a supplied caloric package. Actual
outlet-minus-inlet enthalpy determines signed utility duty. Missing caloric
accounts, inconsistent reference states, an operating point outside the native
characterization, phantom input energy and duty outside its allowance refuse.
Native refusal ownership is preserved across the adapter.

Ten native and eight adapter regressions cover exact known product masses, 42
signed-carry/grain combinations, trace-only carriers, dry feeds, both exact
capacity boundaries, identity, missing data, overflow, caloric duty and
independent rejection of forged material/energy. Source/API review, Rust
parsing/formatting and independent arithmetic checks passed. They run in the
whole suite (`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-unitops --test wastewater --test network_wastewater

The `water_treatment` example composes actual `DesalterCard` brine and actual
`SwsCard` stripped water as the two treatment inlets. Four external feeds and
five complete external products pass independent molecular/material audits.
Stage receipts bind characterization, material closure, actual input/output
digests and apportionment digests; treatment also binds both upstream receipts.
Six additional regression sources check independent full-boundary atoms and
mass, actual inlet ancestry, salt-transfer controls, loss of stripping steam,
downstream capacity overload and repeatable control-bound receipts. This
composition is material-only; energy is covered separately by the network
adapter and is not claimed by the example.

    cargo test --locked -p forl-unitops --test water_treatment_train
    cargo run --locked -p forl-unitops --example water_treatment -- 90 5000000 500000
    cargo run --locked -p forl-unitops --example water_treatment -- 90 0 331000

Biological chemistry, COD assays, treatment-power costs and permit compliance
remain separate work. This supplied physical recovery model closes no bead.

## Material and thermal kernels

The first material kernel implements the VDU wash-zone carryover step in §16.6 (BD-112.2).
A caller supplies exact rational entrainment weights for characterized wash rates in kg/h.
The card requires entrainment to decrease or stay constant with increasing wash.
Each execution selects an exact card point and transfers every represented material account
from flash-zone residue into heavy vacuum gas oil, using the balance apportioner and stream mixer.
The result includes both inventories, the selected point and the apportionment receipts.
An uncharacterized rate, including operation below the minimum wash, returns `OutsideCard` (106).

The desalter mixes crude and admitted pure-water wash before an exact oil/brine split.
Its wash response uses the measured wash-water-to-whole-crude mass ratio and explicit evaluated
temperature, mixing and compatibility factors within the card domain. Inorganic chloride salts
follow the salt-removal law. Organic chlorine follows its oil component, including oil undercarry.
Water carryover has its own recovery fraction. Additional aqueous salts and every other free trace
require declared routes. The evaluated removal efficiency is capped at 0.99, and the returned
integer weights enforce that cap even at coarse recovery denominators.

The atmospheric-column cut kernel (§16.5) accepts component-specific integer recovery vectors
at a characterized operating point and returns off-gas, naphtha, kerosene, diesel,
atmospheric gas oil, atmospheric residue and sour water. Carrier-bound organic chlorine
uses its component's recovery, including when it is the only stock. Unbound salts and traces
require their own recovery. Missing rows and mismatched layout editions refuse the draw.

For a single atmospheric draw boundary, `draw::fit_draw` accepts card-evaluated
relative volatility odds (α raised to FI) and a feed rate for each component.
All rates and the tolerance use one declared integer basis. It fits the common
multiplier on a Q32 grid, checks the achieved rate at the same rounding grain as
the recovery card, and returns rows usable by `CutCard::new`. Dry, zero-draw and
full-draw cases route directly. The fitter distinguishes infeasible targets,
iteration-budget exhaustion and a target between adjacent representable settings.

The serial runner uses each boundary temperature and Lee–Kesler property cards to derive
the relative saturation pressures. Pumparound duty reduces the available reflux and changes
the fractionation index. Each draw uses the remaining inventory from the previous boundary,
and the runner checks the achieved mass against the declared rate tolerance and interval.

The ideal PT flash accepts explicit mole amounts or admitted subcritical saturation-pressure cards.
Defined species use their actual molecular counts. Attributed cuts need a characterized mean molar
mass. Bypass stock and free traces have explicit destinations. The flash reports the equilibrium vapor
mole fraction separately from its integer material split. Wash carryover adds liquid droplets to the
overhead only when carrier vapor and source liquid are present. The exponential wash law accepts
continuous rates on its admitted wet branch.

The caloric package supplies a liquid reference enthalpy, liquid and vapor heat capacities, and
latent heat at a common anchor. It evaluates the exact phase inventories, including bypass and
free-trace stock. `thermal_flash` returns each phase's total enthalpy and audits a signed heat duty.
The bounded PH inverse fits total output energy in integer joules, with an explicit saturation
temperature bracket and exact phase weights for a single participating component.

The heater module recovers a declared source duty and runs countercurrent exchanger groups in
network order. Fouling changes UA through the plan's thermal-resistance relation. Both hot returns
and cold outlets participate in the energy audit. The furnace charges the total outlet-minus-inlet
enthalpy once and accounts for fuel and rejected heat using an exact rational efficiency.

`heater::flue` gives the share of a fuel's higher heating value that goes up the stack, from the atoms of
the fuel, the oxygen in the dry flue gas and the temperatures of stack and air. The fuel burns completely
and its water leaves as vapor. The gases' heats are FrankenSim's. It refuses oxygen at or above the air's
share, a stack colder than the air and air below -50 °C (106), and a fuel without carbon and hydrogen
(902). Walls and tubes are not in it, and the stack's temperature is an input. The air is dry: whoever needs the water in
the stack adds the air's own, as `tests/plant_detroit_heaters.rs` does.

    cargo test --locked -p forl-unitops --test plant_crude_heater --test plant_detroit_heaters --test plant_detroit_five --test plant_hydrogen_stack

The fouling module binds the declared Ebert–Panchal, Panchal or Polley form and its exponents to
a card digest. `ebert_panchal_1995` and `panchal_1999` hold the published constants with their temperature
range, outside which `rates` refuses 106; `within` binds a range to any other card. Timestamp intervals advance resistance at held conditions with projection onto the
clean-reference floor. Cleaning and bundle replacement apply explicit state transitions.

The response module implements a first-order lag with dead time for scalar setpoints on the
simulation clock. The checkpoint includes the active response segment and pending commands.
Process-specific calibration and validation against operating data remain open.

## Fuel-gas dispatch and actual-fuel process heating

FuelGasCard routes actual primary gas and actual makeup stock against a supplied
heating-value request. Each admitted defined species has an integer J/mol value
on an explicit HHV/LHV convention and EnthalpyReferenceId. The exact interval
energy is the checked i128 sum of physical nanomoles times J/mol, expressed in
nanojoules. Heating value guides dispatch; it is not a stream enthalpy or an
extra heat credit. Reference/convention mismatches refuse 924.

Primary supply is used before makeup. Partial draws use a declared rational
fraction grid and the shared exact apportioner. A bounded lower-bound search
selects the first fraction whose actual apportioned heating value meets the
remaining request. Coarse grid/material grains can oversupply; the report
returns that actual excess and the preceding grid point's energy. Insufficient
stock leaves an explicit unmet request. No natural gas is created by a demand.
Unknown/nonmolecular species and traces refuse; actual carriers and signed
carries count against capacity. Inert-only stock supplies no heating value.

network::utilities::FuelGasKernel has two inlets and three outlets: served
fuel, primary surplus for a flare, and unused makeup. The native draw fractions
partition each source's actual signed total enthalpy through the shared
apportioner. Empty physical legs receive zero energy, and complete inlet
enthalpies are preserved exactly before mixing the served portions.
All fractions, heating data, capacities and demand enter its card identity.

network::utilities::CombustionKernel accepts separate real fuel and oxidant
inlets. It evaluates the complete actual exhaust at the characterized vapor
state and derives its signed duty from outlet minus inlet total enthalpy.
The derived card binds both native reaction parameters and caloric data, and
independent molecular replay uses the actual rebound matrix and extents.
A flare fixture can require heat_into_unit_j <= 0 to prohibit an external
heat source; a declared state needing more heat then refuses.

network::fired_heater::FiredHeaterKernel has process, fuel and air inlets, and
heated-process and flue outlets. The actual fuel/air inlet enthalpy minus the
actual flue enthalpy is the available release. An exact rational recovery
fraction bounds useful heat from that release; it is not an HHV/LHV efficiency.
Useful heat is also limited by the actual request, absorbed-duty capacity,
process inventory and maximum characterized process temperature. Fuel or oxygen
shortage lowers delivered heat and the returned process temperature.
Unmet heat and the active limiting conditions are reported explicitly.

The process outlet is obtained through the existing bounded PH inversion with
prescribed single-phase routing and zero integer-joule residual tolerance.
Its actual material is unchanged; it is not a steam/IF97 or phase-equilibrium
model. All unused release is explicit rejected heat, so the combined unit
satisfies H_process,out + H_flue = H_process,in + H_fuel + H_air - Q_rejected.
There is no added LHV term, implicit oxygen, unlimited heater duty or hidden
heat sink. A flue state requiring external heat, excess rejected heat, foreign
reference or unresolved PH target refuses. Empty process material receives
zero energy while actual combustion products and rejected heat remain.

Fifteen native dispatch, ten utility-adapter and eight fired-heater regressions
cover independent energy/material answers, supply and oxygen shortages, signed
carries, fraction-grid resolution, overflow, exact duty limits, identities,
empty inventories, actual process temperature, and rejection of forged products
or heat. Source/API and independent arithmetic review and Rust parsing/format
checks are complete. They run in the whole suite
(`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-unitops --test fuel_gas --test network_utilities --test network_fired_heater

These are supplied-characterization development models. Burner stability,
Wobbe/permit passports, flare observation windows, ignition, radiative transfer,
IF97 steam generation and plant utility qualification remain separate work.

## Fuel-gas combustion with explicit oxygen and residual fuel

The provisional BD-118.1 combustion model accepts actual fuel and oxygen
inventories. CombustionCard binds H2, CO, H2S and caller-declared defined
hydrocarbons by exact token and elemental formula. Primitive integer reaction
columns support methane, ethane, propane, butane and olefins; their independent
conservation proof is admitted by forl-balance. Reaction indices follow the
bound fuel component identities and remain stable when the roster or priority
changes.

Each fuel has an exact rational conversion target. Declared priority allocates
the real oxygen inventory, and whole-micromole extents retain signed nanomole
carries. Products are actual CO2, water and SO2 plus excess oxygen, admitted
nitrogen/noble-gas spectators and all unburned fuel. Unknown species, unknown
sulfur compounds and trace accounts refuse instead of disappearing.
The report separates target grain, oxygen shortage, actual fuel consumption
and residual carbon/sulfur. Zero oxygen has an explicit no-reaction result.

The supplied 98/100 flare conversion leaves residual hydrocarbons and H2S.
The 80% CH4 / 10% C2H6 / 10% H2 regression independently gives 0.98 mol CO2,
1.96 mol water and 0.016 mol unburned CH4 from one mole of gas, with actual
oxygen consumption 1.96 mol. These are stoichiometric fixture expectations,
not a measured combustion-efficiency law. Per-fuel targets, capacity and
temperature domain are supplied characterization; no adiabatic flame,
partial-oxidation CO generation, NOx or heat is inferred by the native model.

Thirteen native regressions cover those answers, C3/C4/olefin reactions, sulfur
slip, oxygen priorities, a signed-carry/resource grid, wide integers, overflow,
capacity, roster rejection, stable identities and independent rejection of
atom-balanced but molecularly incorrect products. Source review and Rust
parsing/format checks are complete. They run in the whole suite
(`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-unitops --test combustion

The combustion model provides no compliance verdict. What a flare has to keep is
the next section.

## What a flare has to keep

`flare` counts as 40 CFR 63.670 does, a quarter of an hour at a time from midnight on: the heat in a cubic foot of
the gas once its steam and premixed air are mixed in, the heat for the tip's width where air is blown around the
flame, the velocity at the tip against a limit that rises with the heat of the gas, minutes without a pilot flame, and
minutes of smoke in any two hours. Each comes out as a `LimitUse` of origin `Permit` with a passport of its own
(`nhv-cz`, `nhv-dil`, `tip-velocity`, `pilot-out`, `visible-emissions`).

- **The limits are data.** The caller brings them along; `forl-rulebook`'s `flares` has them with their dates and with the
  heating values that the rule prescribes. Hydrogen counts there with 1,212 Btu/scf, where it really gives 274.
- **What is missing is unknown.** Without a limit, without the flare's smokeless capacity, or with a pilot or a flame that
  nobody watched, the verdict is `Unknown` and never `Kept`. A loss of the pilot that was seen stays one.
- **Held against a real flare.** Marathon measured its flare in Detroit in 2010. Its own gas burned to 96.7% or more in
  each of the nine runs that kept the limit of 270 Btu/scf, and to 95.2% or less in each of the four that did not. So the 98%
  that FORL's flares burn is what a flare does well within the rule, and too much for one that is drowned in steam.
- **The limit is no promise.** Gas with 60% propylene kept it in all ten runs, and in four of them only 91.5 to 93.7% burned.
- Of the six runs for which the report prints the heat of the mixed gas, five come out within 12 Btu/scf. The sixth was
  printed 47 higher than the steam allows that the report names for it.

It does not say how much burns, and it does not know flares that open stage by stage under pressure, nor the rule's way of
counting that looks one quarter back (63.670(m)(2)). A compressor that brings flare gas back into the fuel gas is not built.

    cargo test --locked -p forl-unitops --test bd_118_1

## Hydrogen-limited hydrodesulfurization

The hydrotreater reacts the actual attributed oil sulfur and defined H2 stock
through admitted, exactly balanced reaction columns. Refractory sulfur remains
a bounded subaccount of the oil sulfur and is re-bound to the returned material
digest. The fitted kinetic request and the executed integer extents are separate.

HydrotreaterCard::run retains strict requested-conversion behavior. The explicit
run_with_hydrogen_policy method also supports HydrogenPolicy::LimitToAvailable:
it floors the available physical nanomoles to complete stoichiometric reaction
quanta, apportions those quanta over the requested oil-cut extents, then allocates
each executed extent over its requested ordinary and refractory sulfur. Both
allocations use forl-balance's deterministic apportioner and return its receipts.
Unused hydrogen, all retained sulfur and every pre-existing molecular carry
remain in the effluent. A shortage raises actual product sulfur (INV-PS-07).

The hydrogen supply report distinguishes sufficient supply, limited supply and
exactly absent hydrogen. It exposes actual stock, requested demand when evaluated,
and actual consumption. Quantization residual and supply shortfall are separate
diagnostics, and achieved removal uses the executed extents. At exactly zero H2,
the limiting policy accepts zero partial pressure and returns a no-reaction
result after checking temperature, LHSV, activity and feed domains. It does not
evaluate the positive-pressure kinetic law or invent a requested demand. Positive
pressure outside the fitted domain continues to refuse 106.

The network adapter uses LimitToAvailable by default. Its explicit
new_with_hydrogen_policy constructor can retain strict behavior, and the selected
policy is bound into the operation-card digest. Inlet molecular amounts determine
H2 partial pressure. The output carries actual reaction extents for independent
molecular replay, and actual caloric outlet energies determine the bounded signed
utility duty. Empty material cannot carry nonzero inlet energy.

The card's `recovery_denominator` says in how many parts the removed share is counted. In a network whose hydrogen returns, one part
should be less than a micromole of the sulfur. The network accepts only streams that repeat themselves exactly, and with coarser parts
the hydrogen used moves in steps: a little less hydrogen comes in, one part less sulfur leaves, more hydrogen returns, and the search
goes round in a circle. The same happens when the bed searches its outlet with a feed heat that is rounded to whole joules, so
`HydrotreaterBedKernel` searches with the heat before it is rounded. Only the ledger holds whole joules. Hours of RC-33.62 went round for
either reason, and the network refused them with 107.

`HdsKinetics::pilot_gas_oil` is the one published set: order 1.4 and 92.66 kJ/mol from Shokri et al. (2010), with one rate
fitted to their 18 pilot runs. It holds for a gas oil of 1.1 wt% sulfur at 608 to 640 K, 46.8 to 53.2 bar and 1.22 to
2.25 volumes per hour, and refuses 106 elsewhere. Every other set is the caller's.

`hydrotreater::bed::AdiabaticBed` sends the oil down a bed that keeps its heat. The temperature rises in proportion to the
sulfur removed, by `warming_k` if all of it goes, and the rate law runs at the temperature of each place. The caller measures
`warming_k` on the plant: it holds the heat of everything that goes with the sulfur. The bed refuses a law's card or range as the
law does, and also when its bottom gets hotter than the law's range. It has no quench, no hydrogen sulfide and no uneven flow, and
it is not part of the network's hydrotreater, which keeps one temperature.

The scarcity regressions cover multiple cuts, refractory bounds, signed-carry
boundaries, deterministic ties, zero hydrogen, strict compatibility, operation
identity and independent material/energy audits. They run with the crate's tests.
This is a provisional BD-114/BD-117.1 integration slice, without qualified
reaction heats, complete hydroprocessing chemistry or closure of the full beads.

## Hydrogen purification by PSA

The PSA material card supplies one pressure/purity grid with a hydrogen-recovery
row and an explicit impurity-recovery row for each admitted gas. Hydrogen recovery
cannot increase as requested purity rises; impurity slip cannot increase with
purity or pressure. Bilinear interpolation stays within the characterized box
and preserves exact grid knots. The requested purity chooses an operating point;
the actual product composition comes from those component recoveries.

The existing exact apportioner routes every molecule to hydrogen product or tail
gas, preserving signed nanomole carries. Hydrogen recovery is projected downward
at the inventory's native grain so rounding cannot exceed its characterized
maximum. The actual product must satisfy the requested rational purity after
the split; an unattainable purity returns 110. Unsupported gas or traces refuse
106, an interval feed-capacity excess returns 111, and a nonempty feed producing
no hydrogen returns 108. A dry feed has empty outlets and undefined product
purity. The bounded apportionment domain is explicit; oversized routing weights
refuse instead of falling back to floating ledger arithmetic.

network::psa::PsaKernel exposes product and tail-gas outlets, in that order.
It binds the actual recovery grid, layout, operating point, caloric package,
atomic weights and utility limits into its derived card. Both outlets are
evaluated as characterized gases at explicit temperatures and pressures; the
signed isothermal duty is their total enthalpy minus actual inlet enthalpy.
Declared outlet pressure may not exceed feed pressure. This adapter models no
compression work, adsorption heat cycle or equipment pressure dynamics.

The regression sources cover exact purity boundaries, recovery/severity and
pressure response, nanomole carries, coarse-grain refusal, empty feed, capacity,
independent molecular and energy audits, and card identity. They run in the
whole suite (`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-unitops --test psa --test network_psa

This is a provisional BD-117.1 implementation slice with supplied characterization;
it does not qualify a PSA model or close the hydrogen-chain bead.

## Steam methane reforming and water-gas shift

The SMR card binds CH4, H2O, CO, CO2 and H2 to their actual layout formulas.
Its two reactions are admitted through the existing StoichMatrix: methane plus
water produces CO plus three H2; CO plus water produces CO2 plus H2. Other gas
species require an explicit inert declaration and remain in both the material
inventory and the equilibrium dilution term. Traces and uncharacterized feeds
refuse instead of disappearing.

The ideal-gas equilibrium constants are dimensionless, temperature-dependent
log(Kp) laws with an explicit reference pressure. The physical outlet temperature
and its approach-adjusted equilibrium temperature must both lie in the card
domain. Inlet steam/carbon, pressure and approach have explicit validity bounds.
The nested shift/reforming solve retains physical brackets, uses safeguarded
Newton steps and shares one residual-evaluation budget. It does not call Gibbs
minimization or assume a converged state when the budget runs out.

The two signed extents are projected together to integer micromoles, preserving
each species' signed nanomole carry and representable range. All changes pass
through the admitted reaction matrix. The actual executed product inventory
must satisfy the card's logarithmic equilibrium-residual allowance; a continuous
solution cannot hide coarse material grain. Chemically frozen or empty feeds
retain their inventory and report undefined equilibrium residuals. Reports bind
the continuous and actual residuals, extents, evaluation count and OneHost scope.

network::smr::SmrKernel exposes one gas/steam inlet and one vapor effluent. It
rebinds its reaction matrix to the complete operation-card identity for independent
molecular replay. Signed absorbed heat is actual outlet total enthalpy minus
actual inlet total enthalpy on the common reference, with explicit duty limits.
Reaction heat is already included in that difference and is not charged again.
Furnace firing, PSA tail-gas combustion, compression, steam generation, staged
shift reactors, carbon deposition and nonideal fugacity remain separate models.

Seventeen regression sources cover the plan's exact FX-EDR-20 material case,
an independently constructed equilibrium, reverse reactions, throughput scaling,
pressure, inert dilution, approach temperature, pressure-reference changes,
fractional carries, bounded work, grain failures, card identity, energy and
independent molecular audits:

    cargo test --locked -p forl-unitops --test smr --test network_smr

`LogEquilibriumConstant::from_gas_data` takes both constants from published gas
data through `forl-thermo-bridge::gas`. `tests/plant_smr.rs` compares the card
with FrankenSim's Gibbs solver and with a working plant. Those regressions use
invented constants on purpose; new cards should use the gas data.

This provisional BD-117.1 slice accepts supplied characterization. No calibrated
SMR performance, furnace efficiency, cross-ISA qualification or bead closure is
claimed by the implementation.

### Reforming tubes from published kinetics

`smr::tube::run_tubes` sends the gas down through heated, catalyst-filled tubes and says how much heat it takes up and what it
becomes. The temperature of the tube wall is an input. Flames, flue gas and the sharing of heat among tubes are not modeled.

- **Gas.** `forl-thermo-bridge::reforming` supplies heats, equilibrium, viscosity, conductivity and diffusion from FrankenSim.
- **Rates.** `smr::kinetics::RateLaw`, Xu and Froment (1989), for a nickel catalyst.
- **Inside the catalyst.** `smr::pellet::PelletSolver` solves diffusion against reaction in a slab as deep as the ring's
  volume over its surface. Below the first decimeter 2 to 5% of the catalyst is at work.
- **Wall.** Leva and Grummer's film, then the metal. **Pressure.** Ergun.
- **Closure.** Atoms close to 1e-12 and heat to 1e-7 at every depth, because temperature is solved from the enthalpy.
- **Refusal 106.** Reynolds numbers outside 100 to 10,000, rings wider than 0.35 of the tube, gas outside 500 to 1400 K or 1 to
  50 bar, and a feed without methane or hydrogen.
- **Refusal 110.** `smr::limits` says what a tube bears. Its wall may be as hot as its steel lasts 100,000 hours under the hoop stress
  of the gas, and the gas may not hold so much carbon that graphite settles out of it once reforming and shift are at rest. Both stand
  among the limits of the kernel's output, as `tube-wall` and `carbon-activity`. What bends a tube, its weight and its starts and stops are not
  counted, nor is a catalyst that lays down carbon earlier than equilibrium asks for.
- **Independent solution.** `scripts/plant/furnace_reference.py` solves the same tube with SciPy and NASA's heats and writes
  `furnace_reference.tsv`; `--check` compares. Temperature, heat and flows agree within 0.3%, single pellets within 0.6%.

A run of 100 steps takes about 16 ms on one core, too long for a plant's time step. `SmrCard` stays the network's model.

    cargo test --locked -p forl-unitops --test plant_furnace --test bd_117_1

## Loaded-solvent amine contact

amine::AmineCard provides a provisional BD-117.2 molecular H2S/CO2 absorber.
It takes actual gas and lean-solvent inventories and returns actual sweet gas
and rich solvent. The active amine and each nonabsorbing gas/nonvolatile liquid
carrier have explicit component roles. Unsupported components refuse; admitted
free traces stay in their inlet phase.

The characterized equilibrium is Y_i = m_i * alpha_i, where Y is acid moles
per mole of non-acid carrier gas and alpha is acid moles per mole of active
amine. Y is not a gas mole fraction. The finite-stage loaded-solvent Kremser
law determines a signed transfer, with both end pinches and available-stock
bounds. A loaded solvent can desorb into clean carrier gas. The exact shared
H2S + CO2 capacity is an acid/amine rational ratio: actual desorption frees
capacity before positive uptake is apportioned over the competing requests.

Transfers settle in complete micromoles through the existing material splitter;
pre-existing signed nanomole carries remain in the source phase. Final gas mole
fractions and solvent loadings come from the returned inventories. A cap cannot
silently reduce pickup while retaining an incompatible low gas-slip result.
The report distinguishes finite-stage, pinch, stock, shared-capacity and
no-contact limits and includes the actual split receipts.

The model binds one exact characterized temperature and pressure to its
equilibrium slopes and capacity. network::amine::AmineKernel requires matching
operating settings; reuse at another point refuses 106 until a new card is
supplied. Its ports are [gas, lean solvent] -> [sweet gas, rich solvent]. Actual
outlet calorics on one reference determine signed duty, which must fit explicit
utility limits. Both material outputs remain available for independent transfer
and plant-energy auditing. No chemical absorption heat is inferred.

The plan's synthetic capacity witness is encoded directly: 1,000 kmol gas with
20 kmol H2S, 40 kmol amine, 0.4 kmol lean acid and a maximum loading of 0.45
produces 17.6 kmol uptake and 2.4 kmol slip; the outlet mole fraction is
2.4 / 982.4. Other regressions cover independent one-stage absorption and
stripping, competing acids, capacity released by desorption, saturated/hot
cards, signed carries, utility bounds, stale thermodynamic data and planted
hidden-material/energy defects. Native and graph-level suites are source-reviewed
and syntax-parsed, but have not been compiled or run on an authorized worker.

This is a fixed-state, nonvolatile-solvent model. Electrolyte speciation, solvent
degradation, regenerator steam, the SWS/SRU/TGTU chain and qualified chemical
absorption heats remain outside this slice. Full BD-117.2 remains open.

## Amine absorber and regenerator from published equilibrium

`amine::equilibrium` gives the pressures of hydrogen sulfide and carbon dioxide over loaded DEA or MDEA, and the heat they give
off, from one set of constants. `amine::stripper` solves a regenerator with a reboiler and equilibrium stages; the water comes
from `forl-thermo-bridge::water`. `amine::contactor` solves an absorber, in which hydrogen sulfide reaches equilibrium on every
stage and carbon dioxide reacts at a finite rate, and closes the circuit with the regenerator.

- **Constants.** Six for DEA and five for MDEA. `scripts/plant/amine_reference.py` fits them on the points marked `fit` in
  `tests/fixtures/plant/amine_solubility.tsv` (450 points from an IUPAC compilation and eight papers in NIST's
  ThermoML archive; 112 of them are MEA's). Four
  calorimeter readings join the DEA fit. The dissociation constants are those of USGS PHREEQC, Henry's constants those of
  Sander (2015).
- **Independent solution.** The same script solves two regenerators, an absorber and seven states with SciPy and writes
  `amine_reference.tsv`; `--check` compares. The Rust agrees within 1e-6.
- **Misses.** Set beside other laboratories, the law is off by a factor of 1.5 for hydrogen sulfide over DEA, 1.7 for carbon
  dioxide over DEA, 1.15 and 1.4 over MDEA (the exponential of the mean |ln|). Below a hydrogen sulfide loading of 0.02 it
  gives about six tenths of the measured pressure over DEA.
- **Range.** 298 to 409 K, 5 to 52 wt% DEA or 10 to 51 wt% MDEA, and up to 0.8 moles of gas per mole of amine. Outside it
  refuses 106; a solution that does not close refuses 107; an impossible size refuses 902. The absorber checks this on every
  stage and not for the lean solvent that enters. The Signalta plant's came in at 296.5 K, and only the heat of the little acid
  left in it is read there.
- **Fitted to a unit.** An absorber has one carbon dioxide rate. A regenerator has one carbon dioxide efficiency and, if its
  reflux was measured, the share of the steam's heat that never reaches the solvent. Both have one amount of acid that the
  regenerator cannot drive off.

`Contactor::absorb_by_stage` and `Stripper::regenerate_by_stage` give the same answers with the temperature, the loading and the
hydrogen sulfide in the gas on every stage. Each stage closes its own balance of gas and heat within 1e-7. No plant has measured
these places.

The absorber's stages are solved by an elimination that adds and never subtracts, so a gas with 4.5% of hydrogen sulfide
washed down to one part in a million keeps its last digits. In a tall column that gas ends in equilibrium with the lean solvent, and
the solver meets that limit within 1e-9.

- **Monoethanolamine** (RC-33.90). `Amine::Monoethanolamine` has four constants, fitted by `scripts/plant/amine_moves_reference.py --fit` on pressures
  and on calorimeters' heats of carbon dioxide. It covers 14 to 45 wt% and refuses hydrogen sulfide (106), for which nothing was fitted. Over other
  strengths of the same laboratory it is off by a factor of 1.19. Near 120 °C it gives a fifth too little pressure.

### A plant that moves (RC-33.90)

`amine::moving::Plant` is an absorber, a stripper with its reboiler, an exchanger, two sumps and the pipes between them, filled with monoethanolamine.
`at_rest` lets it run until nothing changes, `step` moves it on by some seconds with new gas, solvent and heat, and `holds` says how much carbon dioxide
and heat are in it.

- **What moves.** The solvent in each cell of the packing, in the sumps (stirred) and in the pipes (nothing mixes). Gas and steam pass at once.
- **How fast.** Carbon dioxide crosses at the rate measured on a wetted wall, over all of the packing's surface. `uptake_mol_s_pa_m2` is that rate.
- **The exchanger** passes more heat when more solvent flows, to the power 0.64 as measured between plates.
- **Kept.** Carbon dioxide and heat close within 1e-9 of what flows through in every step, also while everything jumps.
- **Not in it.** The gas between the packing, the steel, water that comes or goes, the loss of heat to the air, and hydrogen sulfide.
- **Refusals.** 902 for sizes or flows that cannot be, and for a step in which the solvent would run through a whole pipe. 106 outside the law's range.
  107 where no solution is found.
- **Second calculation.** `scripts/plant/amine_moves_reference.py` has the same equations, typed again, and FORL agrees within 1e-5 in ten steady
  settings and 99 moments. That tests the program. What the plant did is the judge of the physics (`docs/twin.md`).

    cargo test --locked -p forl-unitops --test plant_amine_moves -- --nocapture

These modules work in SI numbers; `network::published::amine` puts the steady ones in a network. `AmineCard` and
`AmineRegeneratorCard` are the older ones. They take their equilibrium line and steam demand from the caller.

    cargo test --locked -p forl-unitops --test plant_amine -- --nocapture

## Published units in a network (RC-33.12)

`network::published` holds the kernels of the units that were tested against a working plant. A model keeps its own numbers,
range and refusals; its kernel adds the exact ledger and the heat. When a model refuses, no other one takes over.

| Kernel | Model | Ports |
|---|---|---|
| `reactors::ReactorKernel<ReformerTrain>` | `reformer::train` | feed with recycle gas -> outlet of the last bed |
| `reactors::ReactorKernel<ReformingTubes>` | `smr::tube` | feed gas and steam -> hot gas |
| `hydrotreater::HydrotreaterBedKernel` | `hydrotreater::bed` | oil, gas -> outlet |
| `amine::AbsorberKernel` | `amine::contactor` | sour gas, lean solvent -> treated gas, rich solvent |
| `amine::RegeneratorKernel` | `amine::stripper` | rich solvent -> lean solvent, acid gas |

- **Length of the interval.** Streams carry amounts. Each kernel is built for one length of the accounting interval, turns
  amounts into flows with it, and refuses another length with 106.
- **Grain.** A reactor rounds each species to the micromole and lets methane, hydrogen and water follow from the atoms. A model
  whose own flows of these three differ from that by more than a millionth of its feed is refused (102).
- **What passes the hydrotreater.** The oil may bring components of the gas side that do not react, such as the last of a naphtha. They count in the oil's volume, pass the bed as gases and are not oil when
  the sulfur is counted by weight. A component without a role in the bed is refused (106).
- **Heat.** Every enthalpy comes from `forl-thermo-bridge::records`. The hydrotreater's bed warms by what its reactions give
  off on that ledger. The rich solvent takes what the treated gas leaves, and the report states how far its temperature lies
  from the column's own (0.1 K in the refinery of `forl-flowsheet`).
- **Range.** 300 to 409 K for the amine units, since the record of hydrogen sulfide starts at 300 K.

`forl-flowsheet/tests/published_units.rs` compares each kernel with its model solved alone.

## Oxygen-limited molecular oxidation

oxidation::OxidationCard supplies a provisional BD-117.3 furnace/incinerator
material model. The real mixed inlet contains both fuel and oxygen. Six admitted
reaction columns cover H2S, elemental S, H2, CO, CH4 and optional NH3 oxidation;
their products are SO2, water, CO2 and N2. Every chemical role is checked against
the layout's species token and formula. Additional inerts are explicitly bound
noble gases; unsupported sulfur compounds, hydrocarbons and traces refuse.

The card gives each fuel an exact rational conversion target and declares the
order in which fuels receive oxygen. Actual oxygen availability bounds every
extent. Oxygen shortage leaves real unconverted fuel in the outlet. Below the
card's ammonia-destruction temperature, NH3 remains and the report names that
consequence separately from oxygen shortage. The temperature and total physical
feed inventory must remain inside the characterized domain and capacity.

The shared StoichMatrix executes whole-micromole reaction extents and preserves
signed nanomole carries. Consequently arbitrary odd H2S amounts or carries can
leave residual sulfur even with excess oxygen. The report distinguishes that
reaction-grain residual from oxygen limitation and always satisfies the exact
identity: inlet sulfur = outlet SO2 sulfur + remaining H2S/elemental sulfur.
The model never manufactures complete combustion by dropping residual material.

This is a supplied-characterization conversion model, not flame equilibrium,
residence-time kinetics, an inferred air supply or a qualified destruction
efficiency. No heat or external emissions inventory is inferred from a material
card alone. Thirteen native regressions cover independently known products,
furnace air trim, priorities, NH3 temperature, carries, exact rational targets,
capacity, overflow and independent molecular audits. They run in the whole suite
(`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-unitops --test oxidation

## Staged Claus conversion and sulfur recovery

sru::ClausTrainCard supplies a provisional BD-117.3 train of one to 32 evaluated
Claus stages. Each stage executes the admitted column 2 H2S + SO2 -> 3 S + 2 H2O.
Its conversion target is the characterized maximum minus a quadratic penalty
for deviation of the actual H2S/SO2 ratio from 2, clamped to zero and to the
limiting-reactant ceiling. Missing reactants bypass ratio formation; an air
upset therefore gives real slip or lower recovery, not negative species.

The shared conversion quantizer settles the stage extent inside the exact
integer stock limit, including signed molecular carries. Reports distinguish
target and actual conversion, expose the grain discrepancy, and name the
active bound. Actual stage conversions give the recovery product rule up to
floating evaluation of that report; the material boundary itself closes in
exact integer amounts. The same admitted reaction matrix replays the summed
stage extents against the combined tail-gas and sulfur products.

An existing CutCard with exclusive exact routing draws elemental sulfur before
the first stage and between subsequent stages. Incoming elemental sulfur is
reported separately and is never counted as newly generated recovery. No other
material disappears in the condensers. The capacity limit counts every actual
inlet sulfur atom, including carries and incoming elemental sulfur. All other
admitted components must be explicitly declared sulfur-free defined species;
COS, CS2 and sulfur allotropes are outside this model.

Each evaluated stage temperature must be at or above its supplied sulfur dew point plus
the declared margin. Those card points and complete sulfur draws are supplied
characterization, not inferred equilibrium, kinetics or calibrated condenser
performance. Native regressions cover the plan's ratio-upset witnesses, absent
reactants, staged recovery, carries, sulfur capacity, representation limits and
independent molecular replay. They run in the whole suite
(`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-unitops --test sru

## Sulfur conversion network adapters

network::sulfur::OxidationKernel accepts one actual mixed fuel/air stream and
returns one gas outlet. ClausKernel accepts one reacting gas stream and returns
tail gas at outlet 0 and recovered liquid sulfur at outlet 1. Callers can compose
ordinary Mixer kernels to supply separate real acid-gas and air feeds. Both
adapters expose the admitted molecular model and actual executed extents for
independent reaction replay; ClausKernel also forwards its exact split receipts.

Each operation declares outlet temperature(s), pressure and inclusive signed
utility limits. The derived operation card binds every native material-model
parameter, atomic weights, caloric coefficients, outlet state and utility bound.
It rebinds the admitted reaction matrix to that same identity. Actual outlet
TotalEnthalpy minus actual inlet TotalEnthalpy is the required duty; reaction
heat is never added separately. Claus duty covers the entire declared stage/
condenser boundary, with sulfur evaluated in its declared liquid product phase.

Standalone calls reject wrong inlet energy references, nonzero enthalpy on empty
material, and incompatible port/holdup shapes. A required duty outside the
utility limit refuses; the model never changes heat to erase a residual. These
are fixed-outlet-state adapters, not adiabatic flame or sulfur-dew-point
solvers. Six network regressions check separately calculated synthetic duties,
physical inlet references, inclusive limits, derived identities and independent
audits with planted sulfur loss, incorrect extents and forged heat. The
forl-flowsheet sulfur_recovery example composes them into a complete external
sulfur and energy boundary. They run in the whole suite
(`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-unitops --test network_sulfur

## Run a draw calculation

The example reads component indices, feed rates and evaluated odds from standard
input. Rates and tolerance share the unit chosen for the input table. The output
CSV gives relative weights in the seven-port order consumed by the cut card.

```sh
cargo run --locked -p forl-unitops --example fit_draw -- diesel 100 0 <<'CSV'
component,rate,odds_numerator,odds_denominator
0,100,4,1
1,100,1,4
CSV
```

The two-bin case draws 80 rate units from the first bin and 20 from the second.
Its diesel-to-residue weights are 4:1 and 1:4. The program writes the achieved
rate and iteration count to standard error so the CSV can be redirected.


## Tail-gas hydrogenation and hydrolysis

tgtu::TgtuCard adds the reacting part of the provisional BD-117.3 tail-gas
treatment chain. Explicit admitted columns convert SO2 and elemental sulfur to
H2S using actual hydrogen; optional COS and CS2 columns hydrolyze those species
using actual water. The conversion targets and their resource-priority order
are supplied characterization and are bound into the card identity.

Each requested extent is limited by the real current reactant stocks, including
signed nanomole carries. Water generated by an earlier hydrogenation can supply
a later hydrolysis; reversing the order can therefore change the result and
the digest. Whole-micromole extent settlement preserves unreacted grain.
Reports distinguish hydrogen shortage, water shortage and grain, and account
for all sulfur as outlet H2S or explicitly retained sulfur species. Unsupported
sulfur compounds and undeclared constituents refuse instead of disappearing.

network::sulfur::TgtuKernel exposes one mixed tail-gas/reductant inlet and one
vapor outlet. Callers provide real reducing gas through upstream mixers. The
actual admitted reaction matrix and executed extents are available to the
independent molecular audit. Outlet calorics determine signed heat on the
common reference; no additional reaction-heat term is charged.

The native and adapter regression sources cover independently expected
stoichiometry, competing reagent demands, reaction ordering, carries, material
and energy audits, forged extents/heat, utility bounds and card identity.
They run in the whole suite (`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-unitops --test tgtu --test network_sulfur

This supplies the hydrogenation/hydrolysis material step, not a calibrated
SCOT process, a quench model, a qualified selective solvent or sulfur-chain
qualification. BD-117.3 remains open.

## A crude tower, tray by tray (RC-33.14)

`crude::cuts` turns a measured boiling curve into cuts with a gravity, a molar mass, a vapor pressure and a heat content. `crude::tower` separates
them: a condenser, trays, side products with their strippers, pumparounds and stripping steam. The caller gives the feed, the pressures, the steam,
the products' flows and the heat of each pumparound. Temperatures and compositions follow. `cdu` above is the older kernel. It splits a crude by
recoveries that the caller supplies, books salts and traces in whole numbers, and knows no trays.

- **Laws.** All published, each read in a print (the table under "Where the named models come from"). Nothing was fitted to a tower. The densities of the
  cuts follow 37 other crudes (next section). Steam's enthalpy and the water's
  vapor pressure come from `forl-thermo-bridge`.
- **Balances.** Every cut, and all heat, on every tray of the tower and of each stripper. The test adds them up from what leaves each stage: at most 1
  part in 10^15 of the crude and 1 in 10^13 of its heat is left.
- **Independent solution.** `scripts/plant/crude_tower_reference.py` solves two towers in another way, with every flow as an unknown, in SciPy. Temperatures agree
  within 0.000001 K and flows within 2 parts in 100 million.
- **Range.** 0 to 399 °C, and cuts with a gravity of 0.62 to 1.076 and at most 700 kg/kmol. `Cuts::up_to` makes heavier ones. Outside it refuses 106. A tower that cannot be built
  refuses 902, one that does not settle 107.
- **Water.** Steam stays steam on every tray, and leaves as water at the condenser. A tower with a tray on which it would condense is refused (106).
- **Steam with the feed.** `crude::steam::Steam` says what it holds by the same law as the tower does, for whoever heats that feed.
- **Left out.** Heat lost through the wall, entrained liquid, and cracking in the furnace. The condenser always leaves some gas: one so cold that
  everything turns liquid is not covered, and refuses 107.

What it does at two real towers stands under "Checks against operating plants".

    cargo test --locked -p forl-unitops --test plant_crude_tower -- --nocapture
    cargo test --locked -p forl-unitops --test plant_crude_second -- --nocapture

### The densities of the cuts (RC-33.20)

`Cuts::new` and `Cuts::up_to` know a crude's boiling curve and its density. Each cut's Watson factor is the crude's own times `WATSON_SHAPE`, the mean ratio of that
cut in 37 crudes measured in one laboratory (Stratiev et al. 2022), and the volumes add up to the crude's. `Cuts::measured` takes measured densities instead: the
upper end of each measured cut and its gravity, the last end beyond the end of the slices, which the caller gives. Inside a measured cut one factor holds.

- **How good.** Foretold from the other crudes, the cuts of a crude miss by 0.011 g/cm³ (root mean square, 28 crudes). One factor for all, as before, misses by
  0.014. The rule for taking the shape over was written on the bead first.
- **Its step.** The residue was measured as one cut, so the ratio falls from 1.023 to 0.967 at 550 °C. At the crude tower the molar mass stands still there, at 581
  kg/kmol on both sides.
- **Heat beyond the oils that were measured.** The law for heat was compared with gravities of 0.64 to 1.00. A cut outside gets the heat of the nearer end. The Bureau
  measured that at 1.044 and gives its equation for asphalts in general, 0 to 15 °API, to about 5%. So the limit is 1.076, which is 0 °API. Down to 0.62 nobody
  supports it; it changes the liquid's heat by 2% and that of its vaporization by 3%.
- **Refused.** A gravity outside 0.62 to 1.076 or a molar mass above 700 (106), and a list of measured cuts that does not rise, ends too early or holds no number (902).

    cargo test --locked -p forl-unitops --test plant_crude_cuts -- --nocapture
    scripts/e2e/rc_33_crude_cuts.sh OUT

### A vacuum tower (RC-33.19)

`crude::tower` solves a vacuum tower too. Its feed enters on the lowest tray, the furnace's steam comes in with the feed (`feed_steam_kg_h`), and all liquid
of stage 0 falls back (`distillate_kg_h` of 0), so stage 0 is the bed above the light gas oil's draw. `crude::tower::flash` is the flash zone alone. The
crate's `vacuum` module is the older kernel: it moves declared shares of residue into the gas oil, in whole numbers, and knows no temperature.

- **The heaviest oil needs cuts of its own.** `Cuts::up_to` goes on to 738 °C, where Goossens' law for the molar mass ends. `Cuts::new` still has one cut for all oil above
  600 °C. That does no harm in a crude tower and spoils a vacuum flash.
- **Something has to leave at the top.** Without steam and without a distillate no steady state exists, and the tower is refused (902). Too much gas oil, or more heat in the
  pumparounds than leaves vapor for the stages above, refuses 106 or 107.
- **Balances.** At most 1 part in 10^15 of the feed and 1 in 10^14 of its heat is left on a stage, also with the residue of RC-33.14's crude tower as feed.
- **Independent solution.** `scripts/plant/vacuum_tower_reference.py` solves the flash and two towers with the logarithm of every cut's flow as an unknown, in SciPy.
  Temperatures agree within 0.000001 K, flows within 3 parts in a million.
- **Left out.** Droplets that the vapor carries up, cracking, the furnace and the ejectors.

    cargo test --locked -p forl-unitops --test plant_vacuum_tower -- --nocapture
    scripts/e2e/rc_33_vacuum_tower.sh OUT

### The tower's state, for a 3D scene (RC-33.15)

`examples/crude_tower_state.rs` prints that tower hour by hour over a day, in the format of `forl-flowsheet`'s `plant_state`, version 1. Its head
describes the four header keys that are new: the cuts, the trays' order, where a stream enters and leaves inside the unit, and what the plant measured.

- **The first hour is the tower that the tests judge**, to the last digit. Later hours draw more diesel. That is invented, and each hour is a
  steady state of its own.
- **`Fractionated::feed_j_h`** is the heat that the feed brings, so that a reader can close the tower's balance without this crate.
- **`cuts::hot_density`** is the density of a hot liquid oil. The tower does not use it. Its range is not printed, so it refuses nothing: the caller
  has to say how far it is used.
- **No width.** The paper prints how much capacity ten trays have left before they flood. `tests/plant_crude_width.rs` asks with a published flooding law whether
  they give the tower's width, and they do not (RC-33.16). The law stands in that test, because nothing here uses it.

    cargo test --locked -p forl-unitops --test plant_crude_state --test plant_crude_width
    scripts/e2e/rc_33_crude_state.sh OUT

## A sour water stripper from published equilibrium (RC-33.13)

`sws::equilibrium` gives the pressures of ammonia, carbon dioxide, hydrogen sulfide and water over sour water, its pH and the heat that
each gas takes to leave. `sws::column` solves a stripper stage by stage, with live steam or a reboiler, with or without a condenser that
returns its water. `SwsCard` below is the older one, for callers who bring their own removal curve.

- **Source.** G. M. Wilson's report for the EPA (EPA-600/2-80-067, 1980), a work of the US government: Tables 1 to 4 for the constants, and
  its own program's results and the measured pressures for the tests. Nothing was fitted here.
- **Reproduced.** The report's printed results come back within 1%, or within the rounding of the print, on 247 of 255 pressures. The eight others are
  carbon dioxide: seven miss by 1.1 to 2.8%, one is 0.85 mm Hg where 0.9 is printed. The test names each of them.
- **Against measured pressures.** Typical factors of the misses: ammonia 1.60 (76 points), carbon dioxide 2.33 (49), hydrogen sulfide 1.34 (74) (the
  exponential of the root mean square of ln(model / measured)). The report's authors used some of these points to set the law, so this is a
  description and not a test.
- **Heats** follow from the slopes of the pressures with temperature, so the heat and the equilibrium cannot contradict each other. Steam and
  boiling water come from `forl-thermo-bridge::water`.
- **Independent solution.** `scripts/plant/sour_water_reference.py` solves four columns with SciPy; `--check` compares them. The Rust
  agrees within 1 part in a million. The e2e script has it solve every tower as well: they agree within 1 part in a billion.
- **Range.** 20 to 140 °C, up to 30 wt% dissolved and 50 psia, as the report states it. The equilibrium looks at the first two, the column also at the
  pressure under its lowest tray. Outside it refuses 106. Too little steam to boil refuses 106, a column that does not settle 107, an impossible
  size 902.

What it does at real towers stands under "Checks against operating plants". In short: it is a correct solution of a published law, and it is **not**
a prediction of what a given tower leaves.

    cargo test --locked -p forl-unitops --test plant_sour_water -- --nocapture

## Sour-water stripping with an actual steam feed

sws::SwsCard supplies a provisional BD-117.2 separation of H2S and NH3 from
sour water. Its monotone recovery grid binds the actual steam/water molar ratio
to two recovery fractions at one characterized temperature and pressure. Zero
steam has zero stripping; uncharacterized ratios refuse rather than extrapolate.
The domain check compares exact physical inventories against the binary64 grid
boundary, including one-nanomole excesses beyond floating display resolution.

The returned stripped water and wet acid gas are actual inventories. Sour-feed
water and explicit nonvolatile carriers stay liquid; all injected steam goes to
the overhead. This is a supplied routing assumption, not an equilibrium flash.
Signed carries participate in the ratio, capacities and native-grain split.
Unsupported species and traces refuse. Reported acid removal and residuals come
from the same returned products, with the common apportionment receipts.

## Steam-limited amine regeneration

amine_regenerator::AmineRegeneratorCard accepts actual rich solvent and actual
stripping steam. The caller supplies exact H2S/CO2 lean-loading targets and a
steam requirement per circulating mole of active amine. Steam shortage reduces
removal above each target; absent steam cannot regenerate solvent. Surplus
steam cannot strip beyond the supplied target. Whole-micromole transfers keep
the original signed nanomole carries in the lean solvent, and all admitted
free traces remain liquid. Reports expose achieved loading, target attainment,
steam shortfall and grain independently of the requested response.

The direct-steam topology returns lean solvent and wet acid gas: injected water
is part of the acid-gas inventory, while incoming solvent water remains lean.
This does not represent an indirect utility reboiler, reflux or condensate
return. Desorption heats, electrolyte equilibrium and calibrated steam demand
are not inferred. The same supplied operating-point restriction applies.

network::stripping::{SwsKernel, AmineRegeneratorKernel} exposes two inlets
[liquid, steam] and two outlets [treated liquid, wet acid gas]. Both outlet
caloric states and both inlet enthalpies determine signed heat duty, bounded
by the operation card. Reference mismatches, empty feeds with nonzero energy,
and uncharacterized temperature/pressure settings refuse. Both complete
material products and split receipts reach the independent unit/plant audit.

Native regression sources cover independently calculated removal, real steam
sensitivity, zero steam, exact inventories and domains, signed carries, capacity
limits, invalid feeds, replay and absorber/regenerator feedback. Adapter tests
cover independently derived duties, boundary refusals, phantom energy and
planted material/heat defects. Rustfmt parsing and source review have run. They
run in the whole suite (`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-unitops --test bd_117_sws --test amine_regenerator --test network_stripping

These are supplied-characterization BD-117.2 slices. The full bead, process
qualification and regulatory product specifications remain open.

## Hydrogen header dispatch (BD-117.1 partial)

hydrogen_header::HydrogenHeaderCard mixes explicitly admitted molecular gas
supplies at one declared header pressure and serves consumer hydrogen requests
in a bound priority order. Capacities and requests are H2 nanomoles per
accounting interval, including signed carries. Source and request nameplate
violations refuse 111. Actual shortages within nameplate, inadequate purity and
inadequate pressure instead return real deliveries, unmet H2 amounts and named
binding passports. Sources below header pressure remain unchanged on their own
unused outlets; remaining mixed gas leaves as surplus. No source, compressor or
purification operation is inferred.

A requested draw uses the smallest fraction on the supplied grid whose actual
apportioned H2 meets demand, or all remaining stock when supply is insufficient.
The actual finite-grain product must meet the consumer's rational purity
minimum; a failed candidate leaves the gas for the next consumer. This policy
does not optimize alternative blends or fractions. Duplicate H2 coordinates,
undeclared species and trace pools refuse. Source and consumer identities,
pressures, capacities, purity limits, priority order, grid and passports bind
the configuration digest.

network::hydrogen::HydrogenHeaderKernel exposes consumer outlets in priority
order, then surplus, then one unused-source outlet for each source. Admitted
inlet enthalpies mix adiabatically; draws partition signed enthalpy using the
common exact apportioner. Empty material carries zero energy, and low-pressure
sources retain their own inlet enthalpy. Actual requests also bind the operation
card. This is a pressure-aware routing model with declared pressure metadata,
not a compressor, equilibrium flash or pressure-dependent caloric model.

Seventeen synthetic regression sources cover actual mixing, shortage and priority,
pressure, exact purity, nanomole and coarse-grid decisions, signed carries, source
and request capacities, duplicate hydrogen coordinates, card identity, and
independent material and energy accounting. A hand-calculated fixture mixes 170
micromoles H2 in 200 micromoles gas, delivers 85 and 34 micromoles H2, and retains
51; its -100 J total enthalpy partitions as -50, -20 and -30 J. Rust syntax parsing
and source/API review have run. They run in the whole suite
(`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-unitops --test hydrogen_header

Registry admission, calibrated pressure/flow envelopes, compression work,
optimized allocation and consumer recycle-light-ends behavior remain separate
work. This provisional common-header slice does not close BD-117.1.

## Steam pressure headers and quality-qualified delivery (BD-118.2 partial)

`network::steam::SteamHeaderKernel` mixes actual pure-H2O supplies on one declared
plant enthalpy reference and serves interval demands in a bound priority order.
Source and consumer pressures, source nameplates, request amounts, quality
envelopes and constraint passports are explicit operating data. Sources below
header pressure remain unchanged on separate unused outlets. Higher-pressure
admitted sources undergo isenthalpic letdown: no work, heat, water or pressure
boost is inferred. The fixed outlet roster is consumers, surplus/vent, then one
unused outlet per source. A composer can connect the surplus or a declared draw
to a lower-pressure header and conserve the actual water and enthalpy.

A consumer requires a supplied inclusive specific-enthalpy band in J/kg on the
same plant datum, characterized at the header pressure. Comparisons use actual
signed extensive joules, exact H2O mass from the pinned atomic-weight table and
checked integer cross-products. A missing band returns `QualityUnspecified`
with no delivery. Cold or overheated water outside a supplied band returns
`QualityLimited`; pressure deficits and actual supply shortages similarly
report unmet demand and the named binding passport. Negative plant-datum
enthalpies are valid. The band is caller-supplied characterization, not a phase
certificate; this slice does not evaluate IF97 or convert an IF97 datum.

Requests beyond summed nameplate or source amounts above nameplate refuse 111.
Actual scarcity within nameplate returns only the existing stock. Native exact
stream splitting chooses the minimum grid fraction meeting a request, or all
remaining material on shortage; native exact apportionment partitions its
signed enthalpy. The actual finite-grain child must satisfy its quality band.
A failed child is rejected without consuming stock; this policy does not search
for a larger acceptable draw. Empty material carries zero extensive energy,
and unused supplies preserve their inlet enthalpy. Additional species or trace
pools refuse instead of being silently treated as water.

Seventeen synthetic regression cases cover independent water and energy
witnesses, source pressure screening, consumer pressure requirements, high/low
pressure cascades, shortage and priority, exact quality boundaries, missing
quality, finite grains, signed carries, reference mismatches, source capacities,
and configuration identity. The nominal witness mixes two 1 mol H2O supplies at
54,000 J each, delivers 1 and 0.5 mol at 54,000 and 27,000 J, and retains 0.5
mol at 27,000 J. Unit-step audits independently check material, molecular and
energy closure. They run in the whole suite
(`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-unitops --test steam_header

Boiler generation, turbine work, active desuperheating, pressure hydraulics,
IF97 state evaluation/admission and an independently qualified datum transform
remain separate work. This physical header slice does not close BD-118.2.

## Actual-fuel steam generation (BD-118.2 partial)

`network::fired_boiler::FiredBoilerKernel` consumes real pure-H2O feedwater,
fuel and oxidant. Its three outlets are generated steam, unused feedwater and
actual combustion flue gas. The combustion card consumes only actual oxygen;
unburned fuel remains in the flue. Fuel/air inlet enthalpy minus the evaluated
flue enthalpy supplies the available release. The declared recovery fraction
bounds useful heat and supplies no separate HHV/LHV energy credit.

The caloric package supplies a liquid feedwater state and a delivered vapor
state at the declared steam pressure on one plant datum. Feedwater must carry
the declared liquid-state enthalpy. Each selected material draw comes from the
native exact splitter, and its share of original feedwater enthalpy follows
actual apportioned water. Generated vapor pays its actual enthalpy increase.
All remaining release is explicit rejected heat subject to its own capacity.
The independent material/reaction audit includes boiler water, combustion
water, residual fuel and every flue species. The independent first law is
H_steam + H_unused_water + H_flue = H_water + H_fuel + H_air - Q_rejected.

Requests, steam nameplate, feedwater admission capacity and absorbed-duty
limits are interval quantities. Actual water allocation must satisfy each
material bound even on coarse fraction grids; no rounding oversupply is
accepted. A bounded binary search finds the largest allowed material draw.
That complete draw is tried against its actual duty first. On a heat shortage,
a second bounded search uses a monotone integer reservation instead of
assuming the difference of independently rounded caloric ports is monotone:
ceil((full-draw duty + 2 J) × actual draw / available water) + 2 J. Zero draw
reserves zero. The accepted candidate is re-evaluated and must fit the
reservation. This can conservatively retain a few joules plus one grid step;
it never spends additional heat to conceal a rounding gap. The report exposes
the reserve, generated and unserved steam, unused water, actual duty/rejection
and the independent fuel, water, nameplate, heat-capacity and grid limits.

With the synthetic regression data, one mol CH4 releases 779,200 J at the
declared flue state; 75% recovery makes 584,400 J available. Eight mol liquid
water gains 432,000 J to reach the supplied 400 K vapor state. Half the fuel
produces 5.408 mol steam at a 1/1000 fraction grid, leaving 2.592 mol unused
water. Zero fuel or zero oxygen at the supplied cold inlet/flue states produces
no steam. Empty feedwater and zero steam demand preserve combustion products
and reject all actual release. Negative formation-reference enthalpies and
signed material carries remain supported.

Seventeen regressions cover these independent witnesses, heat and material
limits, requests on coarse grids, incomplete combustion, supplied-state and
reference rejection, complete receipt identity and planted audit defects.
Source/API review, Rust syntax parsing and independent integer arithmetic are
complete. They run in the whole suite (`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-unitops --test network_fired_boiler

This is a provided-state physical service. The phase and pressure states are
inputs, not an IF97 or saturation-equilibrium prediction. Boiler drums,
blowdown/dissolved salts, pump work, burner dynamics and steam-property
qualification remain separate work. No bead or operational qualification is
closed by this slice.

## L1 catalytic reformer material model (BD-115 partial)

`reformer::ReformerCard` supplies a bounded L1 response over requested RON and
the actual carbon-basis feed index `(C_N + 2 C_A) / (C_P + C_N + C_A)`. Every
naphtha row must be an explicitly classified attributed paraffin, naphthene or
aromatic account; defined gases use a separate recycle inlet. Unclassified
hydrocarbon cannot disappear from the index. The native exact quality owner
checks the naphtha before recycle mixing and enforces sulfur strictly below
0.5 ppm, along with any tighter supplied limits.

The admitted RON/feed grids and bilinear surfaces specify conversion fractions,
not independently rounded product yields. Each channel names actual driver
carbon and one admitted dehydrogenation, dehydrocyclization, hydrocracking or
coke-laydown reaction. All channels request extents against the same opening
naphtha. Shared exact apportionment chooses whole-micromole extents, retaining
reactant on an exact tie, and the native reaction owner applies the combined
`Nξ` once. Insufficient hydrogen or competing channels that overdraw a driver
refuse the complete evaluation. Actual H2 and light products follow those
extents; requested yield never creates missing material. Rational H/C bands
check actual P/N/A and coke accounts with integer cross-products.

Coke has a real C/H inventory and accumulates between intervals. The supplied
law `a = a_fresh exp(-beta m_coke / m_clean)` reduces catalyst activity, and
`WAIT = WAIT_base(RON, feed_index) - k ln(a)` supplies constant-severity
temperature compensation. Both opening and closing states must satisfy coke
capacity, minimum activity and maximum WAIT. Crossing an end-of-run limit
refuses without changing any supplied inventory. Clean catalyst mass is a
fixed normalization; it is not introduced into the reactive material ledger.
Feed heteroatoms, ash and trace pools remain in the actual fluid effluent.

The report retains opening/closing activity, WAIT and coke mass, actual feed
and aromatic carbon, native extents and allocation receipts, net hydrogen and
the exact quality result. Request identity binds source reactions, all supplied
configuration, actual opening inventories and requested severity. Requested RON
is the card's severity coordinate; it is not a measured product-octane result.
Per-channel monotonicity alone does not assert universal monotonic net H2 yield.

Synthetic regression sources independently project atoms, mass and reaction
extents; exercise feed/severity response, sulfur and H/C limits, real coke
accumulation, shortages, shared-driver overdraw, signed carries and large exact
ties; and reject invalid surface, role, layout and weight admission. They run in
the whole suite (`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-unitops --test reformer

This is `SuppliedUnqualified` L1 development functionality. It does not close
BD-115 or provide octane FOPDT state, regeneration, refinery calibration, or
independently verified truth-rung admission. The kinetics are in the next section.

### Reformer beds from published kinetics

`reformer::train::run_train` solves adiabatic beds in series between heaters, for hydrogen and 20 lumps: paraffins of one to
ten carbon atoms, naphthenes and aromatics of six to ten. Every step conserves carbon and hydrogen, and the temperature is the
one at which the gas holds the enthalpy it came in with. The heats come from `forl-thermo-bridge::naphtha`.

- **`RateLaw::Krane`**: 50 first-order steps of Krane et al. (1959), with the activation energies and pressure exponents that
  Processes 2019, 7, 192 prints. `KraneFactors` scales three groups of steps to a catalyst. This is the working model. The
  paper prints the unit of its rates as (kg/h·kg)^-1, read here as kilograms of oil per hour and kilogram of catalyst.
- **`RateLaw::Smith`**: the four reactions of Smith (1959), the rung that plan §17.8 names, for each carbon number. A thesis of
  1971 prints its constants. Two later papers print others under the same author's name.
- **Range.** Inlets of 750 to 800 K and 1,000 to 3,600 kPa; a bed hotter than 815 K is refused. Refusal 110.
- **Not included.** Isomers, five-membered rings, coke, ageing, heat losses and octane. Krane's steps run one way, so nothing
  stops them at equilibrium.
- **Independent solution.** `scripts/plant/reformer_reference.py` solves the same beds with SciPy and NASA's heats and writes
  `reformer_reference.tsv`; `--check` compares. The Rust differs by at most 0.25 K and 0.011 mol% of the outlet. It
  takes hydrogen and C1 to C3 from FrankenSim, whose heats are within 1.1 kJ/mol of NASA's.

`reformer::severity` is the older L1 card, a set of curves over octane. Nothing published stands behind its coefficients.

    cargo test --locked -p forl-unitops --test plant_reformer --test bd_115_reformer

### Reformer flowsheet ports and stored energy

`network::reformer::ReformerKernel` binds the native admitted reaction matrix,
response configuration, weights, both caloric laws, all routes and operating
settings into one derived kernel identity. Its two inputs are naphtha and
declared recycle gas; its three outputs are reformate, hydrogen-rich gas and
LPG. Gas/LPG rosters must be disjoint defined species, H2 must enter the gas
outlet, and every produced light species needs an explicit destination.
P/N/A accounts and bound organic chlorine remain in reformate. This is a
supplied whole-component separation rather than a phase-equilibrium prediction.

One real coke holdup carries its native material inventory and stored internal
energy across intervals. Fluid outlets and closing coke use the closing WAIT.
The adapter preserves the actual opening U and derives
`Q = H_out - H_in + U_close - U_open` on the common reference, with zero shaft
work at its fixed external boundary. The separate `SolidCaloricCard` accounts
for the coke's sensible heat and pressure-volume relation. Re-evaluating opening
coke at the new WAIT would erase its warming duty; this adapter never does that.
No independent reaction-heat credit is added to the formation-reference balance.

Heat-duty, caloric-domain, catalyst and inventory refusals return no proposed
state. The independent unit/plant audit receives the exact rebound reaction
matrix, executed extents, all fluid products and actual closing coke. Supplied
calorics, fixed routing and constant-severity compensation do not qualify
reaction heat, wall/support thermal inertia or industrial circulation dynamics.

Focused native adapter regressions check independent closure, retained opening
U, reference and empty-stock energy guards, complete product routing, reaction
matrix identity and atomic refusals:

    cargo test --locked -p forl-unitops --test network_reformer

## Feeding measured assays to the CDU

`cdu::assay::AssayedCharge` takes the selected crude revision's 5 °C TBP
inventory and any separately measured light ends, salts or free traces on the
same component layout. The charge retains its revision and projection digests.
Aligned operating cutpoints generate a native `CutCard` for all seven ports.
Bound chlorine follows its cut, the measured endpoint residue goes to bottoms,
and the deepest requested cut must lie within the measured endpoint. Named
light ends and free traces require explicit draw recoveries. A card can also
distill a tank withdrawal on the same layout.

The synthetic example admits a 75/25 measured atmospheric assay, runs the
column and checks that mixing its draws reconstructs every original account.

    cargo run --locked -p forl-unitops --example assay_distillation
    cargo test --locked -p forl-unitops --test assay_distillation

`AssayedCharge::from_crude` makes a whole crude of the cut and its contaminants (BD-107): salts, metals, water, sediment and the
acid of every cut. It refuses one of which a contaminant is not known (203). A slate, a lot and every product of the crude unit keep the acid.

    cargo test --locked -p forl-unitops --test bd_107_crude

`AssayedCharge::scale_to_cargo` uses a declared lot identity, atomic weights,
requested mass in femtograms and an explicit mass tolerance. It scales whole
sample equivalents and apportions the remainder at native inventory grains.
It reweighs the resulting inventory before it becomes available for receipt or
distillation. The resulting projection binds the source sample, reached mass
and apportionment evidence.

    cargo test --locked -p forl-unitops --test assay_cargo

`AssaySlate::new` admits multiple lots onto one tank layout at a declared
decision cutoff. Only lots on the same characterized basis, component roster,
simulation world and evidence lane are admissible. A lot projected with later
availability or ledger information refuses. The slate supplies both the native
per-lot receipt inventories and their exact mixture. Distinct measured residue
endpoints occupy separate slots, including bound chlorine, while equal
endpoints share a slot. The shallowest measured endpoint limits the column's
cut depth. Cargo origin attribution is supplied during tank receipt.

    cargo test --locked -p forl-unitops --test assay_slate

## Caloric CDU ports and an actual-fuel assay train (BD-112.1 / BD-120, partial)

`network::cdu::CduKernel` connects the existing native `CutCard` to the process
network. It consumes one or more actual flowing streams on the cut's layout,
mixes them conservatively, and produces all seven native draws. Component rows,
signed molecular carries, ash, bound chlorine, and free traces remain in their
native material accounts; an active account without a supplied recovery refuses.

The caller supplies a `CutOutletState` for every draw and a common
`CaloricPackage`. Each outlet's enthalpy is evaluated on its actual apportioned
inventory at that temperature, pressure, and phase. Required utility heat is
`sum(Hout) - sum(Hin)`, accumulated in checked `i128` and narrowed only for the
final signed `i64` duty. The operation admits an inclusive duty interval; negative
heat denotes external cooling. No inlet-energy mass allocation, second latent
heat term, hidden sink, or manufactured heating supply is introduced. The thermal
report retains each product's property evaluation and rounding residual.

The adapter validates the layout, energy reference, inlet roster and empty-stream
energy, and accepts only a CDU card at L0. Its derived identity binds the full
canonical `CutCard` configuration, atomic weights, complete caloric package,
inlet count, seven product states and duty limits. Input ordering of recovery rows
does not alter cut identity. Supplied fixed recoveries do not qualify as an L1
fractionation response. The caller must independently audit the returned ports.

`examples/assay_fired_distillation.rs` uses the measured synthetic assay fixture,
scales it to 14 kg, fires actual methane and air through `FiredHeaterKernel`, and
feeds its heated process outlet directly into this adapter. Independent unit-step
audits cover the furnace, CDU and whole boundary, with the latter replaying the
actual combustion extents and including the real flue outlet. The boundary
identity includes assay/cargo evidence and the stage receipts. Inadequate firing
refuses either the cooling-only column's required duty or the declared 600 K
furnace outlet. All outputs identify the synthetic, non-qualified lane.

`tests/network_cdu.rs` exercises exact material and energy closure, phase energy,
heating/cooling boundaries, carriers and carries, large aggregate port totals,
identity, domain refusals, and independent rejection of forged results.
`tests/assay_fired_distillation.rs` exercises the complete fuel-to-products case,
both insufficient-firing modes, fuel-dependent flue composition, and repeatability.
These are development capabilities; the larger bead qualification gates remain
open and no owner ruling or durable schema is changed.

## Clocked batch accumulation

`network::batch_accumulator::BatchAccumulator` models two physical chambers
under a supplied fixed-state enthalpy and pressure-volume law. The first
chamber collects the actual inlet throughout an anchored time cycle. At each
edge, the previously sealed chamber discharges, and the newly collected batch
seals for the next complete period. Both chambers remain in native material
and stored-energy accounting. Events inside a cycle only subdivide collection.

The card pins the period, anchor and supplied thermal model. The kernel rejects
a missing interval, a skipped internal edge, and an opening chamber whose
stored internal energy conflicts with the model. A graph caller schedules
physical edges explicitly; an integrated feed spanning an unobserved edge
cannot determine the quantities on its two sides. At fixed pressure and
temperature, the two chambers account for piston work via the total change in
PV, for stored energy via U = H − PV, and for heat via the first law. Material
quantities use the existing exact stream mixing law.

    cargo test --locked -p forl-flowsheet --test bd_120_graph batch_accumulator

## A drum at the end of a recycle (BD-120)

`network::recycle_drum::RecycleDrum` holds a stock and hands on what comes. Its card pins the stock, its energy and the allowance: how far each
account of the contents and their energy may stand from the stock. An opening further away than that is refused (106).

- **By itself** it goes back to its stock. What it has too much goes along with the stream, and what it lacks stays, as far as enough of it comes.
- **Asked to send a given outlet** (`evaluate_sending`) it makes up the difference from its contents, and says `None` if that would take an account
  below zero or beyond the allowance. This is how a recycle settles whose whole counts never repeat themselves.
- **Energy:** the contents keep the energy that came with them. The drum has no temperature, pressure or volume of its own, and no heat crosses its
  wall.
- **A cut's known structure** does not pass a drum that stands off its stock: the outlet is then known by its elements alone.

    cargo test --locked -p forl-flowsheet --test bd_120_graph recycle_drum

## Slow states: fouling, the wall of a coke drum, an ageing catalyst (RC-33.6)

Three states carry over from one step to the next, and a caller may cut the time into steps as it likes.

- **Fouling.** `fouling::preheat` warms crude in the tubes with residue in the shell and returns the conditions that make a deposit grow.
  `FoulingCard::advance` grows it over an interval at these conditions, and the next exchange feels it. The oil's heat and conductivity are equations
  5 and 4 of NBS Miscellaneous Publication 97 (1929), the crude's film is Gnielinski's law, the deposit Panchal's of 1999. What the residue
  loses the crude gains, within a billionth.
- **The wall.** `coker::wall` holds a drum's steel, and the coke that settles behind it, as a row of cells. Steps are implicit, so none is too long to be
  stable, and each returns its account: heat in from both faces, heat stored, and what rounding leaves over. Coke brings its heat when it
  settles and takes it along when it is cut.
- **The catalyst.** `hydrotreater::catalyst` lowers the activity with time and finds the temperature that keeps the sulfur where it was.

**Refusals.** Temperatures, gravities or flows outside what the laws cover: 106. Impossible sizes: 902. No solution: 107. The published card
of Panchal refuses the cooler of the two exchangers below, because its film is under 492 K; the tests bind a range of their own to the
constant that they set.

**Checked by other means.** `scripts/plant/slow_reference.py` solves the three with SciPy: an adaptive integrator for the deposit, eigenvectors
for the wall, a closed form for the catalyst. Daily steps give the deposit within 0.1%, and half steps halve the difference. The wall in steps of ten
minutes is within 1.3 K of the exact one over sixteen hours, and half steps halve that too. `tests/fixtures/plant/wall_reference.tsv` was
written by FrankenSim: its conduction chain (`fs-thermal`), on the same cells and steps, gives the same temperatures within
0.0000001 K. FORL cannot link that crate, because `fs-exec` below it looks for `asupersync` in a folder beside FrankenSim's own.
The program is in `evidence/RC-33.6/wall_referee`.

**Ninety days.** `crates/forl-flowsheet/examples/plant_ninety_days.rs` lets the catalyst age inside the refinery of RC-33.12, two exchangers foul and
a pair of drums fill, quench and empty every 34 hours. `scripts/e2e/rc_33_slow_state.sh` runs it twice, the second time in half steps, and
fails if a state moves by more than its bound: 0.003 m² K/kW of deposit, 0.02 K at the crude's outlet, 1 K at the wall's coldest.

What the three do at real plants stands under "Checks against operating plants". None of them foretells a plant better than
"it does again what it did", so none is more than a correct solution of a law.

    cargo test --locked -p forl-unitops --test slow_state -- --nocapture

## Where the named models come from

A model that carries an author's or an agency's name was compared with a publication that prints it (RC-33.1, 2026-12-22).
`matches` means that every constant was read there. `not confirmed` says what could not be read. "Mines" is J. Jechura's
course CBEN 409 at the Colorado School of Mines (2019), with the printed slide numbers. "API draft" is the public ballot draft
of chapter 3 of the API Technical Data Book, with PDF pages. "Fahim" is Fahim, Alsahhaf and Elkilani, *Fundamentals of
Petroleum Refining* (2010).

| Model | Code | Read in | Range printed, and what the code does | Verdict |
|---|---|---|---|---|
| D86 to TBP, API 3A1.1 | `forl-assay` `d86` | API draft pp. 11-15; Mines pp. 95, 101; Fahim p. 61 | Gaps up to 100, 250, 250, 150 and 100 °F; median 480 °F, extrapolates to 600. Refused beyond these since this audit | Matches. Fahim's Table 3.3 misprints one exponent as 0.7750; its own example uses 0.755 |
| D2887 to TBP, API 3A3.1 | `forl-assay` `simdist` | API draft pp. 18-22; Mines p. 100 | Median 250 to 700 °F and a widest gap per interval. Refused | Matches. The API retired the procedure in 2025 in favour of 3A3.4 |
| Maxwell-Bonnell | `forl-assay` `vacuum`: the boiling point of oil from a temperature under vacuum. `crude::cuts`: the vapor pressure of oil, with all three equations | Mines pp. 93, 94 | `vacuum`: 1.7 to 1817 mmHg for its equation, and the card takes 2 to 760. `crude::cuts` leaves out the correction for Watson factors other than 12: 0.6 K for the crude it was tested on, at a thousandth of an atmosphere, and less above | Matches. The two agree with each other |
| Wiehe's compatibility rule | `forl-assay` `compat` | US 5,871,634, columns 5 to 7; US 5,997,723 for the factor 1.4 | None | Matches, and gives the refinery's result for both loading orders of example 1 |
| Lee-Kesler vapour pressure | `forl-thermo-bridge` `vapor_pressure` | Wikipedia, with a worked value for benzene | None there. The card takes its range from the caller | Matches that print. The 1975 paper was not read |
| Refutas viscosity blending | `forl-stream` `blend` | Mines p. 138 | None. The card takes its range from the caller | Matches |
| Shrinkage, API MPMS 12.3 | `forl-qty` `cards` | Mines p. 90, with an example that `bd_044` repeats | None there. The card takes its range from the caller | Matches |
| Volume correction, API form | `forl-qty` `cards` | Mines p. 89 | None there. The card takes its constants and its range from the caller | Matches |
| Fenske, Underwood, Gilliland in Molokanov's fit | `fug` | NPTEL, Mass Transfer Operation 1, module 5, lecture 8 | None | Matches, with its worked column |
| Kremser | `kremser` | An identity of equal stages | None | Agrees with a column solved tray by tray |
| Ebert-Panchal 1995 | `fouling` | Chambon et al. 2015, p. 75; Wilson, Ishiyama and Polley 2017, Fig. 2 and Table A1 | Film at 360 to 420 °C. `ebert_panchal_1995` refuses outside | Matches, with the film at 0.55 of the way to the wall |
| Panchal 1999 | `fouling` | The same two, p. 75 and Table 1 | Rigs at 477 to 636 K in the bulk and 505 to 740 K at the wall (Processes 2023, 11, 1036). `panchal_1999` refuses outside | Matches |
| Panchal 1999 with a rate of our own | `tests/slow_state.rs`, `plant_ninety_days.rs` | As above. The activation energy and the removal are the published ones | 465 to 530 K in the film, those of the two exchangers | The published rate, 0.014, predicts no fouling there. Set on one period it is 0.189, 13.5 times as much |
| Heat and conductivity of oils, NBS 1929 | `fouling::preheat` | NBS Miscellaneous Publication 97, equations 5 and 4, PDF pages 36 and 34 | 32 to 750 °F, gravities 0.75 to 0.96. Refused beyond | Matches |
| Gnielinski 1976, turbulent flow in a tube | `fouling::preheat` | FrankenSim's `fs-convection`, card `convection.gnielinski`. The paper itself was not read | Reynolds 3,000 to 5,000,000. Refused beyond | Matches that print |
| Polley 2002 | `fouling` | Processes 2023, 11, 1036, Table 2; Energies 2023, 16, 2812, Table 2 | The constants come from the caller | **Not confirmed.** These two print Re^-0.8, the wall temperature and Re^0.8 for removal, as in the code. Wilson, Ishiyama and Polley print Re^-0.66, the film and the velocity. The paper of 2002 could not be opened |
| Gary and Handwerk's coking rule | `coker` | Fahim p. 141, with an example | None | Matches. It misses three real refineries by 10.0, 7.8 and 2.2 wt% (below) |
| Ramsbottom from Conradson carbon | `coker` | Mines p. 142 | None | Matches |
| Volk 2002 coking correlation | `coker` | The report itself | Refused outside | The formula used before 2026-12-22 was not the report's. Replaced |
| Hydrogen, sulfur and nitrogen in the coke | `coker`, `CokeCompositionCard` | Volk and Wisecarver 2005, charts on pp. 250 to 256 and 278; US 5,286,371, tables 3 to 5 | None | Averages, not laws. Eight residues for hydrogen and sulfur, six runs for nitrogen, which run from 0.01 to 0.60. The three numbers before 2026-12-24 had no source. Replaced (RC-33.56) |
| 40 CFR 98 subpart Y, Y-8 | `fcc` | 40 CFR 98.253(c) | None | Matches |
| 40 CFR 98 subpart Y, Y-18 | `coker::decoking` | 81 FR 89261, 89 FR 31930 | Pressure tables end at 40.1 psig. Refused beyond | **Was wrong, replaced.** The code held the equation that the EPA withdrew at the end of 2018, under the numbers of the present ones. With its default values it gave an eighteenth of today's methane for a 26 by 90 ft drum |
| Delta-base yields | `fcc`, `l0` | Mines, "Product Blending & Optimization", p. 16 | None | Matches |
| Four-lump cracking, slip in the riser | `fcc::riser` | `tests/fixtures/plant/figures.tsv` lists each constant with its page | Refused outside | The older card named the wrong authors. Replaced (RC-33.2) |
| Krane 1959 | `reformer` | Processes 2019, 7, 192, Tables 2 and 3; the same file | Refused outside | Matches |
| Smith 1959 | `reformer` | Varela Villegas, thesis ER 1404, Colorado School of Mines 1971, pp. 17, 18 and its program on p. 66; the same file | Refused outside | Matches. This table first said so without a print behind it: the constants had come from the plan. The thesis was read on 2026-12-22, after the label check asked for the source. The older use of Smith's heats was wrong (RC-33.4) |
| Xu and Froment 1989 | `smr::kinetics` | Maqbool et al. 2021, Tables 3 and 4. Two other prints agree, but for a shift constant a hundred times off in one | Measured at 773 to 848 K and 3 to 15 bar (Liu 2006, Fig. 9). **Used beyond that**, up to 1,100 K and 30 bar; the tests show what that can change | Matches |
| Leva and Grummer, gases heated in packed tubes | `smr::tube` | UCRL-15521 vol. 2, Table 2.1-2 | Reynolds 100 to 10,000, particle under 0.35 of the tube. Refused outside | Matches |
| Ergun | `smr::tube` | Aguirre 2017, equation 3.8, p. 74 | None printed | Matches |
| Watson and Nelson, heat content of oil | `tests/plant_hydrotreater.rs` only | Rodgers et al. 1986, equations 1 and 2, p. 8 | Within 0.3 and 1.3% of measured gas oil and No. 2 fuel oil, p. 24 there | Matches |
| Amine equilibrium, hydrotreating rate | `amine`, `hydrotreater` | The files in `tests/fixtures/plant/` | Refused outside the points they were fitted to | Fitted to published points (RC-33.3) |
| NBS Miscellaneous Publication 97 (1929), heat of oil and of its vaporization | `crude::cuts` | The print, equations 5 and 6, pp. 26 and 32 | Liquid: 32 to 750 °F, good to 5%. Vaporization: measured from 100 to 600 °F and tabulated to 800, good to 10%. Refused below 32 and above 750 °F. Compared with gravities of 0.64 to 1.00; beyond them the nearer end's heat | Matches |
| Watson's factor along a crude | `crude::cuts::WATSON_SHAPE` | Stratiev et al. 2022, supplement, Tables S2 and S3 | Cuts from the first boiling point to 550 °C, and the residue as one | Fitted to 37 crudes, not published as a law |
| Riazi and Daubert, molar mass of oil | `crude::cuts` | Stratiev et al. 2023, equation 9 | 300 to 900 K, up to 700 kg/kmol. `Cuts::new` refuses heavier ones, `Cuts::up_to` takes Goossens' law above 600 °C. **Used below 300 K** for the two lightest cuts, which boil at 281 and 296 K | Matches |
| Goossens (1996), molar mass of heavy oil | `crude::cuts::heavy_molar_mass` | Stratiev et al. 2023, equation 7 | 306 to 1,012 K, 75 to 1,700 kg/kmol. Used above 600 °C, where it begins 4 to 5% below the other law | Matches |
| Standing and Katz, density of hot oil | `crude::cuts::hot_density` | Gheni et al. 2020, equations 39 to 41. The print lacks one bracket, and without it the numbers make no sense | None printed. **Used up to 353 °C** in the tower's state file. 0.2 to 3.4% above the Bureau of Standards' table of 1937 for oils of 15 to 34.9 °API, from 38 to 259 °C, where that table ends | Matches |
| API 1987, test D86 from true boiling points | `crude::cuts` | Jechura, the same slides, p. 97, the row for 95% | None printed | Matches |
| Wilson 1980, sour water (the report's SWEQ) | `sws::equilibrium` | EPA-600/2-80-067, Tables 1 to 4, pp. 6 to 17 | 20 to 140 °C, 50 psia, 30 wt%. Refused beyond | Matches, with the report's own results (above) |

Places tried for Polley's paper: the conference archive (refuses automated readers), the Cambridge, Leeds and Brunel
repositories, and five articles that cite it.

Units without a named model (desalter, Claus reactors, tail gas unit, pressure-swing unit, fired heaters,
cooling tower) take their curves from the caller. The refinery from crude has a sulfur plant that needs none (`forl_thermo_bridge::sulfur`, RC-60). No publication stands behind the numbers in their examples.

    cargo test --locked -p forl-unitops --test citations -- --nocapture

## Checks against operating plants

`tests/fixtures/plant/` holds figures printed in public papers about real units. `sources.tsv` names each paper with its
address, licence, size and SHA-256. One archive prints the time of the download into the document, so its size and digest read
`varies`. `figures.tsv` gives each number as printed, its unit, its kind and its page. A
`measured` figure comes from the plant, a `design` figure from its data sheet, and a `simulated` or `predicted` figure
from the authors' own model. Only measured figures can score a model here.

`python3 scripts/plant/check_figures.py --papers DIR --fetch` downloads the papers, compares their bytes and finds each
number on its page. `amine_solubility.tsv` holds laboratory points in the same way, one per line, and `tank_losses.tsv` the losses
measured at 42 tanks. `sour_water_strippers.tsv` is a survey of 60 strippers, read by eye from a scan: `tests/plant_figures.rs` checks it
against itself. `tests/plant_tables.rs` finds a NaN or an infinity in any table there. `sour_water_equilibrium.tsv` holds the 1980 report's measured pressures and its own results, read by eye too. The papers are not stored in this repository. `sources_rejected.tsv` says which ones were read or tried and not used.

| Unit | Plant | Model | Result |
|---|---|---|---|
| Delayed coker | Three refineries of the University of Tulsa project (2002) | `volk_2002_yields` | Mean error 1.1 wt% liquid, 1.2 coke, 1.4 gas. The older rule, `gary_handwerk_yields`, misses by 10.0, 7.8 and 2.2 |
| Steam methane reformer | Petrokemija ammonia plant (2020) | FrankenSim's Gibbs solver on GRI-Mech 3.0 gas data | The plant's methane slip is that of a gas 20 K short of equilibrium. `SmrCard` with constants from the same data agrees with the Gibbs solver within 0.02 mol% |
| Steam reformer tubes | The same plant: 520 tubes of 10 m, walls at 840 °C | `smr::tube`, nothing fitted | The tubes take up 94 MW and the plant's 82. The gas leaves at 824 °C instead of 800, with 6.6% methane instead of 10.3. When the plant ran its walls 20 K cooler its outlet fell by 19.5 K, the model's by 19.6. Pressure falls by 1.33 bar, the plant's by 1.58 |
| Catalytic cracker | Four operating points of one unit (Ali and Rohani 1997, printed by Heydari et al. 2010) | `FccL1Card::riser` with two factors fitted on some points | Fitted on any one point, the mean miss at the other three is 3.0 to 4.3 wt% gasoline and 0.2 to 0.5 wt% coke. The worst single miss is 6.2 gasoline, 0.6 coke and 33 K at the outlet. The paper's own model misses all four by 4.0 gasoline, 0.3 coke and 27 K on average. **"Like the point it was fitted on" comes nearer than FORL's**: over the four choices 2.74 wt% gasoline against 3.43, 6.7 K against 13, and 0.29 wt% coke against 0.30 |
| Catalytic cracker over time | 35 dated runs of the unit in Burgas (Stratiev et al., Processes 2023, 11, 3174, supplement) | `FccL1Card` with two factors set on one run | The other 34 runs: conversion missed by 5.5 wt%, gasoline 9.7, gas 9.6, coke 0.16, bed 271 K. A copy of the run that set it: 2.7, 1.9, 1.6, 0.29, 13 K. The regenerator alone, given the plant's coke, hydrogen, air and catalyst to oil: 2.7 K |
| Catalytic reformer | Three beds of an Iranian refinery at 27 bar on three days (Arani et al. 2009); four beds of a petrochemical complex in the Asia Pacific at 11 bar (Pashikanti 2011) | `reformer::train` with Krane's law | The temperature falls in the four beds, 110, 64, 36 and 23 K, come out as 82, 69, 52 and 36 with the law as published, and as 100, 74, 45 and 16 with three factors set on one day of the Iranian unit. Paraffins in the reformate, 14 wt%: 24 and 17. The root mean square of all misses halves, from 2.6 to 1.3, where one miss is 5 K or 2 wt%. Factors set on the four beds help the three Iranian days as well |
| Amine regenerator, DEA | Five runs of the St1 refinery (Wikström, Chalmers 2025) | `amine::Stripper` with three factors set on one run | The other four runs' lean loadings, 20 predictions: H2S wrong by a factor of 1.6, CO2 by 1.2, reflux by 1.2. "As in the run it was set on" gives 2.0, 1.4 and 1.7 |
| Amine circuit, MDEA | Three tests of the Signalta plant (MacKenzie et al. 1987) | `amine::AmineCircuit` with two factors set on one test | The other two tests' treated gas: H2S of 1 to 4 ppm wrong by a factor of 1.6, CO2 of 2 mol% by 0.09. "As in the test it was set on" gives 2.2 and 0.12. Acid gas taken up per mole of amine: H2S within 2%, CO2 8% on average. Treated gas within 3 °F, rich solvent within 7 °F |
| Hydrotreater | 18 pilot runs (Shokri et al. 2010); a diesel unit at Bandar Abbas (Daneshvar and Fatemi 2011); eight days of Petromidia's diesel unit (2025) | `HdsKinetics`, and `AdiabaticBed` for Bandar Abbas | A pilot run left out is missed by a factor of 1.4, against 1.7 for the mean of the others. At Bandar Abbas the catalyst has a sixth of the pilot's activity. With the rate set on one run, 6 K less heat leaves 1.35 times as much sulfur (plant 1.28 to 1.41) and a tenth less flow 0.81 times (plant 0.67 to 0.82). The Petromidia days cannot test a rate law |
| Preheat exchangers | Two at the hot end of a refinery's crude preheat, three periods that began clean (Diaz-Bejarano et al. 2017, read off charts) | `fouling::preheat`, one constant set on the first period | Deposits of up to 8 m² K/kW, typical miss in the other two periods 0.90 and 0.58. "It grows as in the first period" gives 1.10 and 0.62. The crude's outlet: 3.1 and 1.1 K, and with the deposits of that copy 1.8 and 1.2 |
| Coke drum, wall | Six fills of one drum in eight days (Orino and Bedoya 2016, read off a chart) | `coker::wall`, three constants set on one fill | The other fills' outer face from hour 2 to 16: typical miss 42 °F, and 50 if the fill it was set on is copied. Better in 21 of 30 pairs. On its own fill 4 to 15 °F |
| Hydrotreater, ageing | A diesel unit over a run (Refinery Operations, 18 May 2011) | `hydrotreater::catalyst`, the ageing set on the first 216 days | **Misses.** When the unit went from about 10 ppm to far cleaner diesel, its ageing rose from 1.1 to 5.6 °F a month. The model stays at 1.0. Going back lowered the bed by about 14 °F, in the model by 10.6 |
| Crude tower | 15,300 t/day on 42 valve trays (Radu, Bumbac and Lavric 2022) | `crude::tower`, nothing fitted | Eight trays and four side products: 9.3 K (root mean square), and 35.2 for a guess without a tower. The 95% points of five products: 14.1 K, and 37.3. Residue 326 t/h, the plant's 332 |
| Vacuum tower | Luján de Cuyo before and after its rebuild (Hanson and Martin 2002) | `crude::tower::flash`, nothing fitted | **Fails.** After the rebuild 42.4 vol% of the crude goes up as gas oil, where the plant got 31, "as before" is 25 and a boiling point without a mixture 29.8. With cuts up to 680 °C, chosen afterwards, 35.5. Before the rebuild the plant's yield needs 691 °F, inside the 690 to 750 that its furnace allows |
| Crude heater | 11H13 at Bakersfield on 18 and 19 June 1981, 71 t/h of crude (DeRosier and DaRos 1984) | `heater::flue` and `crude::tower::flash`, nothing fitted, 2% lost through the walls | **Fails.** Heat fired 12.41 and 11.36 MW, foretold 10.77 and 10.85. An efficiency of 80% gives 10.17 and 10.33, the nameplate 11.55 on both days |
| Flue gas of a heater | The stack of two reformer heaters in Detroit, three runs on 1 June 2022 (Erthwrks for Marathon, public record of Michigan) | `heater::flue` with the air's water added, nothing fitted | Dry flow, water and carbon dioxide, nine numbers: 2.5% (root mean square). EPA's factors for natural gas 3.4%, methane of the same heat 6.1%. Only carbon dioxide makes the difference |
| Flue gas of a heater whose fuel nobody analyzed | Five tests of four heaters in Detroit, 2020 and 2022 (CleanAir and Erthwrks for Marathon, public record of Michigan) | The same law. The hydrogen in the fuel follows from the printed heat input and the fuel's volume, nothing fitted | Dry flow, water and carbon dioxide, fifteen means: 12.4% where 10% was allowed, so it **fails**. EPA's method 19 13.0%. Flow 17.8%, carbon dioxide 4.2% |
| Stack of a hydrogen plant | Ten tests in Detroit from 2014 to 2023 (public record of Michigan) | FrankenSim's gas data, both reactions of `smr` at rest 20 K below the outlet, and `heater::flue`; feed, furnace and purifier of other plants, nothing fitted | Dry flow, water and carbon dioxide, thirty numbers: 7.0% (root mean square). NETL's design study scaled 19.5%, EPA's factors 32.6%. The laboratory's own two tests of a report differ by 6.1% |
| Sour water stripper | 11 towers without and 9 with a condenser from the American Petroleum Institute's survey of 1972; the stripper of Al-Dhafiri and Reddy (1987) | `sws::column` with one tray efficiency, the median of the open towers (0.37) | Seven of the open towers come out within a factor of 2.5 in ammonia. At tower 47 it leaves almost nothing, where the plant left 115 ppm. Typical factors without it: ammonia 2.1, hydrogen sulfide 4.9, where "every tower lets the same share through" gives 5.4 and 16. With it: 6.5, where the same share gives 5.0. With a condenser: 9.2, worse than the same share (4.9). At the 1987 plant the column leaves 1.3 to 14 ppm of ammonia, where the plant left 22 |

The limits:

- Factors of misses are the exponential of the mean |ln(model / plant)|. Only the sour water strippers' weigh the large misses, as the exponential of the root
  mean square of the same logarithm. By the plain mean their ammonia is off by 2.99 at the open towers (the same share for all: 3.02), 1.88 without tower 47 (3.33)
  and 5.14 with a condenser (4.09).
- The means hide larger single misses. St1's worst are a factor of 2.7 in H2S, 1.5 in CO2 and 1.4 in reflux, Signalta's 2.1 in H2S and 0.14 mol% of CO2.
- St1's paper prints the drum's pressure but no pressure drop, and Signalta's prints no tray count for its regenerator. The
  tests state what they assume. In St1's runs 5 to 15% of the steam's heat is missing from the plant's own readings; the model
  takes that share from the run it is set on.
- The regenerator's stages boil at the liquid's own pressures. With the gases that are really in the vapor, St1's top stage in run 1 would be 113.5 °C instead of 109.5
  (the plant read 110.4), and 9% more hydrogen sulfide would stay in the solvent.
- A power law in the steam ratio alone, set on four of St1's runs, misses the fifth by factors of 1.35 in H2S and 1.09 in CO2. It has seen four runs, the model one.
- The carbon dioxide that slips past an MDEA absorber is predicted only a little better than by repeating the last test. The lean solvent's loading of 1e-11 follows from
  equilibrium on every stage and is no figure to quote.
- The vacuum tower:
  - The rule stood on the bead before the first calculation. It asked for one cut above 600 °C, and that made more than half of the miss. The finer cuts came after the result was seen, and miss as well.
  - Its paper prints four points of the crude's curve, whole per cents, and nothing below 788 °F. With a steeper curve there the yield before the rebuild needs 688 °F, just outside the range.
  - It is not clear whether the 70,000 barrels a day are crude or the tower's feed. The tests take crude. No yield depends on it.
  - The stages, the top's temperature and the heavy pumparound are assumed. The draw temperatures and the liquid that falls into the flash zone, 11% of the feed, follow from them and were not judged.
- The crude tower:
  - The rules of the comparison were written on the bead before the tower was scored, but after a first trial with other settings. That trial's score stands there too.
  - The guess reads each draw's temperature and each product's 95% point off the crude's boiling curve, as if the products did not overlap. It is poorest at the
    three top trays. Without them it misses by 21.7 K and the tower by 10.5.
  - The largest misses: tray 42 is 20 K too hot, the light diesel 15 K too hot, the kerosene 12 K too cold, and the gas oil's 95% point is 27 K too low.
  - The paper prints no measured heat for the pumparounds and no steam for the strippers. Both come from the authors' simulation, the steam from a blurred
    picture of its flowsheet. A tenth more or less heat changes the misses by 0.1 K. The picture shows no steam at the light diesel, so it leaves as it is drawn.
  - The flows and the tray temperatures were read off charts. Three dots at the foot of the boiling curve run into each other and were left out. With them, as well as
    they can be read, the misses are 9.4 and 16.6 K. The pressures are taken as above the atmosphere's. As absolute ones they give 7.9 and 19.3 K.
  - Every tray is taken to reach equilibrium. The plant cannot tell the efficiency: from 1 down to 0.5 one miss grows from 9.3 to 10.4 K and the other falls from 14.1 to 9.5.
  - The authors' own simulation comes within 2 K of the products' temperatures. It was given the 95% points, so it does not predict them.
  - `crude::tower` has 24 to 28% more vapor between the trays than that simulation (`plant_crude_state.rs`). Nobody measured these flows. More heat of
    vaporization closes part of the gap and leaves the misses as they are, so the plant's record cannot decide between the two.
- The crude tower at the second refinery (RC-33.25), Salahaldin 1 at Baiji, with nothing changed for it:
  - It misses four measured trays by 12.0 K, root mean square. A guess without a tower misses by 30.7, a copy of the first refinery's tower by 22.1, the authors' own
    simulation by 12.2. The rule on the bead allowed 15 and asked for less than both rivals.
  - The top tray is 14 K too cold, tray 22 18 K too cold, tray 3 8 K too hot, and the bottom 0.1 K off.
  - The blend is the authors' trial and not a measurement. With 40% Basrah crude instead of 50% the miss is 14.7 K, with 60% 10.4. Ajeel's laboratory stopped at 300 °C;
    its rest boils like Kirkuk's here.
  - A tray efficiency of 0.7 gives 15.03 K, a hair beyond the rule.
  - The condenser stands at the top tray's 120 kPa. The plant prints 110 for it, and with that the miss is 10.9 K (computed by the second solver only).
  - Products and pumparounds are printed by volume. `tests/crude_second/mod.rs` repeats the tower until each has its printed volume at 60 °F and each pumparound its
    printed temperature of return.
- The crude heater (RC-33.26), 11H13 at Bakersfield on two days of 1981, **fails its rule**, and fired heaters stay at level 0:
  - The heat fired must come within 10% on both days. The law falls 13.2 and 4.5% short. An efficiency of 80% falls 18.0 and 9.0% short, and the nameplate in
    proportion to the crude misses by 7.0 and 1.7%.
  - The flue gas held 15.9 and 16.5% water, the law gives 11.6 and 12.4. Its carbon dioxide fits within 0.4 points.
  - The crude's boiling curve was not measured. Crudes of nearly the same density stand in, and from one to another the first day's miss runs from 8.4 to 19.1%.
  - One of them, Helm, has cuts with gravities of 1.045 and 1.051, and `Cuts` refused it until RC-33.54. Without Helm the first day would miss by 12.5%.
  - The oil had no meter. Its flow follows from the carbon in the stack.
- The flue gas in Detroit (RC-33.30) is one stack on one day, and the sheet with its fuel is dated a year earlier:
  - The interheater's stack, six days later, was not judged and would have failed by 21%. Its first two waters contradict its own oxygen and carbon dioxide by 3.5 and 4.5 points.
  - Without the water in the air the miss is 6.5%, more than that of EPA's factors.
  - The first run, scaled for fuel and oxygen, foretells the other two within 1.9%, where the law misses them by 2.8%.
- The five heater tests in Detroit without a fuel analysis (RC-33.33) **fail their rule**, and the flue gas of a heater went back to level 2:
  - Every measured flow is higher than the printed heat input allows, by 5 to 35%. Whether the pitot tubes or the heat inputs are wrong is not known.
  - Whoever needs a stack's flow from a heat input alone should expect this error. Carbon dioxide and water are better.
- The hydrogen plant's stack in Detroit (RC-33.31) is one plant, and its reports name neither feed nor fuel:
  - The whole chain stands in `tests/plant_hydrogen_stack.rs`. No unit of this crate runs it yet.
  - The furnace's share decides. With 68% of the heat in the tubes, as in NETL's study, instead of 48%, as at Kutina, it would have missed by 20.3%.
  - Water comes out 4 to 11% too high in nine tests and 20% too low in the tenth. The cause is not known.
  - The first test, scaled for hydrogen and oxygen, foretells the nine later ones as well as the chain does (7.2% both).
- The sour water strippers:
  - Hydrogen sulfide is missed by typical factors of 970 at the open towers and 2,396 at those with a condenser, where the same share for all gives 16. Towers 47 and 22B make
    most of that: the column leaves practically none and the plant left 5 and 0.1 ppm. At towers 13B, 14, 22A and 22C it leaves 27 to 130 times too much.
  - Each open tower was judged with the median efficiency of the others, and each tower with a condenser with that of all open ones. The rule was
    fixed before the results were known. What is left falls exponentially with the efficiency, so small errors in it become large ones here.
  - Two choices of method, computed both ways in `evidence/RC-33.11`. The efficiency counts moles of gas per mole of steam. Counted per kilogram of feed,
    2 to 11% less of either gas stays in the water at five of six towers, and at tower 47 it makes no difference that matters. The boiling point is that of the
    liquid. With the gases that are really in the vapor the top tray of tower 63 is 3 K hotter, and what stays moves by less than half a percent.
  - Wilson's constant for NH3 + H+ gives a pK of 9.7 at 25 °C, the Geological Survey's 9.25. His law for the volatility returns his printed pressures
    with his own constant, so neither of the two may be exchanged alone.
  - Tower 47 leaves 115 ppm of ammonia. The column leaves half a ppm at the median efficiency and would need 0.06 to agree. Nothing in the print
    explains it.
  - The survey prints no temperature for its pH, no carbon dioxide and no other acid. If its samples were cold, an acid that it does not print
    holds back part of the ammonia in all 35 waters with a pH; if they were at 60 °C, in 22 of them. The model uses no pH.
  - The survey's authors worked out the stripping steam. The tests assume 700 Pa for each tray, a feed on the top tray, and the steam's heat.
  - Tower 21A/1 is left out because its column does not settle, 53/1 because its printed steam does not boil the feed at its printed pressure, and 37B
    because its condenser is printed as hot as the top of the tower. The test prints the reason for every tower that is left out.
  - The print of the 1987 stripper gives no temperature, no pressure and no heat source. Twelve of the sixteen corners of the usual ranges can be solved and leave 1.3 to 14 ppm
    of ammonia and 0 to 0.5 ppm of hydrogen sulfide, where the plant left 22 and 7. The other four hold more
    gas in the condenser's water than the law covers.
- The slow states:
  - The exchangers' authors worked the deposit out from four temperatures and two flows. Nobody weighed it. They print no tube length: the area,
    610 m², is the one that returns the outlets of the first period.
  - They print "Parallel flow" for two shells. FORL takes that for shells side by side and lets residue and crude run against each other. If both run the same way,
    the area becomes 716 m² and the misses 1.01 and 0.54, by the calculation of the outside check (`evidence/RC-33.11`). The verdict stays.
  - The hot crude's viscosity is not printed either. From 0.4 to 1.2 mm²/s, instead of the 0.7 assumed, the two judged periods miss by 0.79 to 1.00 and 0.57 to
    0.61, still a little less than the copy. A first trial with other values for the crude's heat and conductivity missed the first of them
    by 1.56 and lost. So the model and the copy are about equal, and which one wins hangs on details.
  - The drum's 42 and 50 °F are the middle ones of 30 pairs of fills. The means are 50 for the wall and 52 for the copy, so on average they are about equal.
  - The slide with the drum's six fills contradicts itself: its heading and its legend name different inlets. The steel's 1.25 in is that of the thickest
    course and its properties are assumed. Fills 1 and 4 say nothing about the coke's conduction: the fit ends at its lower limit.
  - Two fills of the same drum differ by up to 170 °F at the same hour, for reasons that the slide does not give. No law of one wall can know them.
  - A law of temperature alone cannot explain the diesel unit: 14 °F more would have to make the catalyst age five times as fast.
- Petromidia's operators held the product near 10 ppm. Such days make the rate look proportional to the flow, whatever the
  catalyst does: over a fivefold range of flow the logarithm of sulfur in over sulfur out changes by an eighth. Set on days 1
  to 4, no law predicts days 47 to 50 as well as "the same as before", and the first four days show no ageing.
- The diesel hydrotreater at Bandar Abbas:
  - Its measured points stand only as marks in line drawings. `scripts/plant/read_drawing.py` takes them from the drawing's
    coordinates. The paper's Table 3 prints six distances between curves and marks, and the drawing shows the same six.
  - Every second mark is a triangle, whose value may be up to 0.05 lower on the axis than its middle. The ranges above are that.
  - The axis of sulfur is ten times smaller than the feed table allows. Only ratios are taken from it. The 1,868 ppm that the unit left are the ratio of
    its last mark to its first times the feed's 1.34 wt%. Read off the axis they would be 203 ppm, and the catalyst's activity half of the pilot's instead of a sixth.
  - The paper gives no inlet temperature for the pair of flows. The test takes that of the base run. 20 K less moves the result by
    0.002.
  - Without the bed's own heat the two ratios are 1.30 and 0.84 instead of 1.35 and 0.81, and the second is outside the plant's
    range. At the pilot's activity it leaves four times as much sulfur.
  - Order 1, order 2 and Petromidia's 47.75 kJ/mol each miss at least one of the two ranges.
  - The law has no term for the gas. A seventh less of it left 27 to 44% more sulfur. The paper puts that down to hydrogen sulfide.
  - It has none for the pressure either, since the pilot's 18 runs showed no effect. 18% more left 7 to 13% less sulfur, as an order
    of 0.28 to 0.55 in pressure would. The three laws that the paper tries have 0.45 to 0.6.
  - The bed made 206 kJ of heat per mole of sulfur removed. Taking the sulfur out of dibenzothiophene gives 50, out of
    benzothiophene 157 and out of thiophene 262, by the Burcat tables at 25 °C. So the sulfur alone does not fix a bed's warming.
- The South Pars absorber's figures contradict each other. Its solvent takes up half a mole of carbon dioxide per mole of
  hydrogen sulfide, its gas loses nearly a whole one. A test shows this, and nothing is scored on it.
- The refinery regenerator of 2021 prints design and simulated figures. They close within their digits and score nothing.
- The coker's authors set their three industrial factors on these refineries, so the first row shows that FORL carries the
  correlation, not that it predicts an unseen plant. A fourth refinery at 50 to 55 psig is outside the correlation's range
  and is refused. Refinery 3's drum pressure is printed as 35 to 50 psig; 40 reproduces the authors' own prediction, so the
  test uses 40.
- The reformer paper's own outlet percentages add up to 102.35, so no comparison with them can be closer than about two
  points.
  The atoms point to hydrogen: they allow 69.5%, the paper prints 72.23, and with 69.5 the analysis adds up to 100. The heat
  that the plant's tubes take up is therefore counted from the three carbon gases.
- FORL's steam reformer card takes the approach to equilibrium as an input. One plant does not calibrate it.
- The reformer tubes:
  - The table that prints the film's law has a factor f1 in it and does not say what it is. FORL leaves it out. Without it the law is the same table's older one, which ends at a Reynolds
    number of 4,000, and the tubes run at about 5,400.
  - The paper's 32.0 t of catalyst do not fit its tubes: 520 of them filled at its 800 kg/m³ hold 23.6 t. FORL uses the density.
  - They come out 22 to 24 K too hot at all three of the plant's states. The rate law cannot explain that much. At a tenth of
    its rate the outlet falls by 7 K. At a thousand times its rate it drops out, everything left is in range, and the tubes
    take up 96 MW.
  - Two things that the paper does not print could. Metal of 12 W/(m K) instead of 29.58 takes 19 K off, and a wall 40 K hotter
    at the top than at the bottom, with the same mean, 10 K. Both stand in the tests as what-ifs. Neither is used.
  - The plant's thermometer sits downstream, and the paper itself speaks of heat lost on the way there.
  - The paper changed its steam ratio together with the wall temperature and does not say by how much. In the model that moves
    the outlet by 0.01 K.
  - The outlet before and after was read off a picture, the paper's Figure 14, which carries lines at known temperatures.
  - The paper prints one porosity. It is used both for the pellets and for the space between them.
  - It prints the catalyst's characteristic length as 0.001948 cm, which is read as meters. Its rings, 19 by 12 and 19 by 16 mm
    with 12 holes of a size it does not print, would have a volume over surface of 2.9 mm without the holes; holes lower it, but
    not to a fiftieth of a millimeter. Anything from 1.2 to 2.9 mm moves the outlet by 2 K at most. The pressure drop does hang
    on it: 0.9 to 2.2 bar. So the 1.33 bar above is no strong test.
  - Its Table 3 gives the pressure as 30.5 bar at the inlet and 30.0 at the outlet, and its text a measured drop of 1.58 bar.
  - FrankenSim's kinetic theory makes steam 12 to 17% too viscous and 22 to 35% too conductive. With NASA's fits of measured
    values the outlet is 1 K hotter.
- The catalytic reformers:
  - The Iranian feed table carries the labels of four rows one step off: read as printed, its carbon and hydrogen give outlet
    flows 3 to 4% apart, and one step up within 1%. The tests read it one step up.
  - No paper prints how that feed's C8 and heavier splits. The tests draw each conclusion for four splits. Halving the miss at
    the four beds holds for all of them. Which published law is better at 27 bar does not: that turns on the split.
  - Factors from the four beds make one of twelve cases worse, day 317 with a feed heavier than this oil can be.
  - Within one unit the model is no use as a forecast. The new feed plus what the beds made on day 77 misses days 160 and 317
    by 0.4 and 0.6, the model by 1.0 and 1.5.
  - Benzene in the reformate stays a third too low, 5.3 wt% instead of 7.9, whichever unit sets the factors.
  - The Iranian unit's analyses pay for 85 to 93% of the cooling that its thermometers show. No model can meet both.
  - Smith's law leaves 0.4 wt% paraffins at the four beds, where the plant has 14.
  - The four beds' pressures and hydrogen ratio stand only in pictures of a simulator's screens. They were read by eye and are
    marked `image` in `figures.tsv`.
- The cracker's two factors belong to one unit. At a second one, a UOP unit in the Asia-Pacific region (`plant_cracker_second`, RC-33.17), they
  fail the rule that was written before the calculation. With the activity set to its conversion the card makes 52.5 wt% gasoline where the plant
  made 43.1, 13.9 gas where it made 21.2, and 7.3 to 7.4 coke where it made 4.8 to 6.3 on other days. The bed is 231 K too hot with the plant's own
  flue gas and 455 K with full burn. A copy of the first plant is 0.8, 3.1 and 0.2 wt% and 48 K off. That plant's weights leave 9.4 wt% unexplained, more
  than its coke, so its coke comes from six other days. With that coke 3.6 wt% of the converted oil are still missing. The card and the copy fill
  the whole conversion, so the sum of their misses is that much too high in any case.
- A third factor, on gas oil to gas, was tried on three plants and is not in the card (`plant_cracker_gas`, RC-33.18). The rule was written first.
  - Set on the plant itself, activity, gas and coke give the products of each of them: gas x 2.29 and coke x 2.03 at the unit in the Asia-Pacific region, 1.78 and 2.20
    at Khartoum, which cracks residue.
  - Set on one of these two they foretell the other's gasoline, gas and coke with misses that add up to 6.70 and 6.35 wt%. The first one's shares of the converted oil miss by 6.16 and 5.93.
  - On six other days of the first of them they miss gasoline by 2.74 wt% on average, its shares by 2.59.
  - The outlet at Khartoum comes out 32.9 K too cold, and the rule allowed 32.7. The paper's tables have the catalyst at 905 K. Its text also has 933 K, where
    the miss would be 13.5 K and the rule met. Neither its steam nor its pressure is printed.
  - At the first plant the factor does no harm: gasoline at points that were not fitted is missed by 2.54 instead of 3.43 wt%.
  - Port Harcourt's figures are shown beside them and do not count. The paper calls them measured, but they come from a training manual that is two years older than the refinery, and
    products and feed agree within 9 kg/h in 244,090. That is a design balance. Its shares are nearly those of the unit in the Asia-Pacific region.
- The cracker does not follow one plant over 35 dated runs either (`plant_cracker_runs`, RC-33.21). The rule was written first.
  - It beats a copy of the run that set it only in coke. Scaling the activity by the authors' laboratory law for the feed gives 4.9 wt% instead of 5.5 in conversion, against the copy's 2.7.
  - Seen afterwards: Han and Chung's heats take 246 kJ per kg of oil at these runs, the plant's own balance 531. A riser that agrees with the plant's catalyst to oil takes up 1.8 to
    2.4 times as much. That does not touch the gasoline, which stays 9.6 wt% too high, with gas 9.5 too low. In 2018, before its rebuild, the plant printed 309, so
    this may be a sink of heat that the papers do not name.
  - The coupled card finds the bed of 21 of the 35 runs that set it. The other 14 lie above 1250 K, and it refuses them with 107.
  - The regenerator by itself is right within 5 K at every run. Coke and catalyst to oil are the plant's calculations, not readings.
  - Setting the gas and one factor on all heats as well (`plant_cracker_follows`, RC-33.22) brings the bed's miss from 271 K to 23 and gasoline's from 9.7 wt% to 2.7. A copy
    whose products are scaled by the authors' laboratory law for the feed misses conversion by 2.2 wt% where the card misses by 4.9, gasoline by 1.8 against 2.7, and the bed
    by 13 K against 23. Coke is the card's: 0.18 against 0.29 for the best copy. A kelvin more at the riser's outlet gives the card about 0.6 wt% more conversion. The plant's authors find 0.12.
- The card solves that plant when a cooler holds the bed near 953 K, within 0.03 K of SciPy. Without the cooler SciPy finds beds of 1262 and 1409 K. The card's
  search ends at 1250 K, and it refuses with 107 and not with 110, because its riser fails at the cool end of the search first.
- The outlet of the cracker's point 1 is about 32 K too hot in the model, whichever points are fitted. The paper's temperatures
  leave 537 kJ per kg of oil for cracking at that point and 152 to 308 at the others, although the yields differ little.
- The paper does not say how the coke burned or what cooled the regenerator. With full burn and no cooler the card's
  regenerator is 0, 29, 43 and 114 K hotter than the plant's. Given the plant's temperature, the card's catalyst-to-oil
  ratio misses by 0.65 on average.

`scripts/plant/riser_reference.py` solves the riser with SciPy and writes `tests/fixtures/plant/riser_reference.tsv`; `--check`
compares. The card's 20 steps differ from it by at most 7e-6 of the feed and 0.0002 K at the card's own factors. The limit
for refusing 107 keeps the difference below 4e-4 of the feed. `scripts/plant/cracker_second_reference.py` does riser and regenerator together for the second
plant, and `--score` prints them beside the plant and the copy. `scripts/plant/cracker_gas_reference.py` does the same for the gas factor at all plants,
and `scripts/plant/cracker_runs_reference.py` and `cracker_follows_reference.py` for the 35 runs and all their pairs.

    cargo test --locked -p forl-unitops --test plant_figures --test plant_coker --test plant_smr --test plant_cracker --test plant_cracker_second \
      --test plant_cracker_runs --test plant_cracker_follows --test plant_hydrocracker_runs --test plant_crude_blend \
      --test plant_refinery_year --test plant_refinery_fires \
      --test plant_amine --test plant_hydrotreater --test plant_reformer --test plant_furnace -- --nocapture

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "identity", paths = ["src/cards.rs", "src/kind.rs", "src/passport.rs"] },
  { name = "network", paths = ["src/network.rs", "src/network/**/*.rs"] },
  { name = "units", paths = ["src/amine.rs", "src/amine/**/*.rs", "src/amine_regenerator.rs", "src/cdu.rs", "src/cdu/**/*.rs", "src/coker.rs", "src/coker/**/*.rs", "src/column.rs", "src/column/**/*.rs", "src/combustion.rs", "src/cooling_water.rs", "src/crude.rs", "src/crude/**/*.rs", "src/desalter.rs", "src/draw.rs", "src/fcc.rs", "src/fcc/**/*.rs", "src/flare.rs", "src/fouling.rs", "src/fouling/**/*.rs", "src/fuel_gas.rs", "src/fug.rs", "src/fug/**/*.rs", "src/gas_plant.rs", "src/gas_plant/**/*.rs", "src/heater.rs", "src/heater/**/*.rs", "src/hydrodenitrogenation.rs", "src/hydrogen_header.rs", "src/hydrotreater.rs", "src/hydrotreater/**/*.rs", "src/kremser.rs", "src/l0.rs", "src/l0/**/*.rs", "src/oxidation.rs", "src/psa.rs", "src/pumparound.rs", "src/recovery.rs", "src/reformer.rs", "src/reformer/**/*.rs", "src/response.rs", "src/separation.rs", "src/slate.rs", "src/smr.rs", "src/smr/**/*.rs", "src/sru.rs", "src/sws.rs", "src/sws/**/*.rs", "src/tgtu.rs", "src/thermal_flash.rs", "src/thermal_flash/**/*.rs", "src/vacuum.rs", "src/wash.rs", "src/wastewater.rs"] },
]
```
