# forl-flowsheet

## Native FCC with finite air and stack emissions (BD-113 integration)

The `fcc_regenerator` example executes `network::fcc::FccKernel` through the
same native graph, interval audit, shared utility accounting and atomic
`FlowsheetSequence` used by the other plant units. Three supplied material
inlets carry attributed CHSN oil, dry O2/N2 air and water steam. The outputs
are a distinct unresolved hydrocarbon pool with dispersion steam, actual
regenerator flue gas and unused air. Only the flue outlet is attributed to
`SourceClass::FccRegenerator`; CO2, CO and SO2 amounts and masses are projected
from its actual species and bound to the accepted interval's execution receipt.

The reduced FCC solve derives oil and steam rates from the interval and actual
inventory. Air composition comes from the supplied oxygen and nitrogen.
Oxygen must be available, the selected air must fit the blower, and supplied
caloric cards determine outlet enthalpies at the solved temperatures. Any
extra heating or cooling needed beyond the reduced model's cooler/loss term
is explicit and limited by a declared correction power. Native gross heating
and cooling must each fit the graph's finite shared service capacities;
opposite services cannot cancel to evade either bound. Mandatory cooler/loss
service rounds upward by less than one joule per interval.

The one-second synthetic fixture uses 39.9996 kg of CHSN feed, about 2 kg of
steam and finite air. It provides full-burn and partial-burn modes plus
explicit air-shortage and strict-heat refusals. A rejected interval leaves the
accepted sequence checkpoint unchanged, and replenishing the supplied air
allows the next interval to run. Offering more unused air does not change the
hydrocarbon output or emitted pollutant amounts.

    cargo test --locked -p forl-unitops --test network_fcc
    cargo test --locked -p forl-flowsheet --test network_fcc
    cargo run --locked -p forl-flowsheet --example fcc_regenerator -- full
    cargo run --locked -p forl-flowsheet --example fcc_regenerator -- partial
    cargo run --locked -p forl-flowsheet --example fcc_regenerator -- air-shortage
    cargo run --locked -p forl-flowsheet --example fcc_regenerator -- strict-heat

The last two commands are deliberate refusals. The regression independently
reconstructs elemental amounts, exact derived mass, net heat, gross services
and emitted molecular masses. Caloric values and operating parameters are
supplied synthetic inputs. Separate gasoline/gas yield identities, catalyst
activity dynamics, steady-state branch continuation and physical calibration
remain open; these examples do not qualify BD-113 or a production plant.

## Connected CDU and gas fractionation under shared utilities

`examples/cdu_gas_plant.rs` connects the real seven-cut `CduKernel` naphtha
outlet directly to `FractionatorKernel`. The other six CDU draws and both gas
plant products remain site boundary outputs. Native unit and site audits
check exact material and energy closure; the graph separately enforces gross
heating and cooling across both units through the detailed interval interface.

The fixture supplies 50 mol each of butane and pentane plus 1.4 kg attributed
heavy oil. Its synthetic caloric law and declared product states give 706,000 J
of CDU cooling. At reflux 1.65, the actual 2.935 kg distillate requires
3,111,100 J of condenser cooling and the same reboiler heating; zero net column
heat does not remove either service. A 3,000,000 J shared heating cap refuses
111. Reflux 1.3 meets the same key recoveries with 30 installed stages and
2,700,200 J per column service, so that operating point passes the heat limit.

The declared 330 K saturated-liquid naphtha matches the supplied Underwood
q=1 characterization. Relative volatility, saturation, recoveries and caloric
data are fixture inputs, not inferred equilibrium or qualified refinery data.
Six integration tests independently project boundary atoms and product energy,
exercise heating and cooling limits, vary actual upstream feed, and cover empty
light feed and inadequate stages. The example prints synthetic-lane labels,
the accepted receipt, gross services and actual molecular products.

    cargo test --locked -p forl-flowsheet --test network_cdu_gas_plant
    cargo run --locked -p forl-flowsheet --example cdu_gas_plant -- 1.3 3000000

## Duration-aware feed and utility allowances (BD-120 / BD-154 partial)

`with_rate_envelopes` adds explicit physical rates to the graph: maximum gross
inlet mass per unit, minimum stable feed on selected process inlets, and named
shared heating, cooling or directed shaft-work services. Feed quantities are
femtograms and utility quantities are joules. Each `CapacityRate` declares a
nonnegative i128 amount, a positive integral nanosecond period and a fixed
simulation-time anchor. No time unit, service availability or rate is inferred.

For amount A, period P and anchor T, the exact allowance over `[s,e)` is
`floor(A*(e-T)/P) - floor(A*(s-T)/P)`. Allowances telescope under arbitrary
interval subdivision, including odd nanosecond boundaries and negative times.
Evaluation uses integer quotient/remainder arithmetic; it supports the complete
i64 simulation-time axis and does not need either absolute cumulative product
to fit i128. Only the final interval allowance must fit; overflow refuses 102.
The anchor remains pinned across queries and retries. Unused interval allowance
does not accumulate into a later interval.

`run_interval(end, StepContext { step: start, ... }, ...)` requires `end > start`.
`FlowsheetSequence::advance` supplies its actual validated `[start,end)` to this
entry point. A start-only `run` refuses `MissingInterval` when rate constraints
exist, preventing an omitted endpoint from disabling limits. Existing absolute
`UnitNode`, `FeedFloor` and `UtilityCapacity` declarations retain their meanings
and APIs: all still bind alongside rates. Maximum feed uses the tighter bound;
both floor sets and every shared service must pass. No amount supplied to a
kernel is multiplied by elapsed time, and no kernel parameter is silently
repinned to make an interval fit.

Rate-based maximum feed checks use actual inlet element mass on every pass;
rate floors and utility services use the converged operating point. A positive
declared minimum rate can integrate to zero on a sufficiently short interval.
These exact discrete allowances do not assert continuous-time feasibility,
shutdown behavior, or clock invariance of an independently supplied holdup or
kinetic model. The full G-SP-06 clock qualification remains open.

Rates, anchors, passports and memberships are canonical graph pins. Unknown or
duplicate units, invalid/duplicate selected inlets, nonpositive minimum-rate
amounts, empty groups and repeated passports across either rate or absolute
constraints refuse configuration. Builder order is immaterial; replacing one
constraint set preserves the others. A changed rate or anchor cannot enter an
existing sequence or compatible kernel transition as an unannounced change.

Successful receipts retain `interval` endpoints and `rate_envelopes`, including
every evaluated allowance even for zero demand or a zero allowance. Directed
rate-service usage is also retained in the canonical `utilities` rows. The
receipt digest binds the endpoint, declarations and all evaluated amounts; a
changed but nonbinding constraint or interval changes evidence identity even
when the physical output is unchanged. A refusal publishes no physical state
or successful receipt, and attempted kernel work remains charged.

The regression source covers exact subdivisions, extreme/negative times, shared
overload, rate feed bounds, missing/invalid intervals, zero-demand evidence,
builder composition and sequence pinning. They run in the whole suite
(`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-flowsheet --test bd_120_graph rates
    cargo test --locked -p forl-flowsheet --test bd_120_sequence

## What a pass over a recycle works out again

What a kernel answers may depend on its inlets, its opening holdup and its
interval alone. The solver relies on that. In a later pass a unit whose inlets
equal those of the pass before, in every field, is not asked again: its output,
its audit and its service demand stand. A number that is not a number equals
nothing, so such a unit is asked. The meter still counts every unit in every
pass, and a budget therefore ends a run where it always did.

When the recycles have settled, each unit that was spared is asked once more.
If it answers otherwise, or refuses, the run ends with `KernelPinMismatch`
(106) and publishes nothing: a kernel with a memory of its own is no kernel
that a graph can pin. `tests/bd_120_graph/unchanged_inlets.rs` holds all of it.

## Minimum stable feed passports (BD-111 / BD-120)

`with_feed_floors` validates and canonically orders a complete replacement set
of `FeedFloor` rows. A row names a unit, a typed `PassportId`, distinct inlet
indices and a strictly positive minimum mass in femtograms for the complete
accounting interval. Unknown units, duplicate passports or inlet indices,
missing or out-of-range inlets, nonpositive floors and floors above the unit's
existing gross capacity refuse configuration. These legacy rows are absolute
interval amounts. Declared rates use the separate rate envelopes above.

The runtime derives each selected inlet's mass from the actual element ledger
and pinned atomic weights, including signed molecular carries, salts and ash.
It uses checked i128 sums. A below-floor converged point returns
`UnstableFeed { unit, passport, mass_fg, minimum_fg }`, refusal 108. It never
publishes state, products or a successful receipt for that point. Inlets absent
from a floor, such as wash water or air, cannot satisfy it.

Floors apply after exact tear convergence and before the final site audit and
publication. Numerical cold-start guesses are therefore not falsely treated
as operating points. Existing maximum-capacity and per-unit material/energy
audits still apply on every pass. No automatic shutdown, off-spec behavior,
minimum firing or compressor surge model is supplied by this slice.

Every floor parameter is bound into the graph digest, which the complete
receipt carries. Set order and inlet order are immaterial; replacement is
idempotent, and an empty set removes only the floors from identity; any shared
utility capacities remain bound.
Underlying kernel and reaction-card identities are not rebound.

Seven regression cases are source-reviewed and Rust syntax-checked. They run in
the whole suite (`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-flowsheet --test bd_120_graph envelopes

## Shared utility capacities (BD-120)

`with_utility_capacities` attaches named `UtilityCapacity` passports to selected
units. Each row declares an available amount in joules for the complete
accounting interval and one direction: `Heating`, `Cooling`, `ShaftWorkInput`
or `ShaftWorkOutput`. Zero availability represents an outage. The caller
supplies the service grade and membership and integrates rate limits over the
same interval as the material streams. No service availability is inferred.

The graph sums actual audited unit duties in checked i128 after exact recycle
convergence. Heating and cooling are summed separately, as are shaft-work
input and output. Thus a cooling duty cannot conceal an overloaded steam
service, and generation cannot erase gross drive demand. Heat recovery requires
an explicit physical unit or service model; shaft work is electrical demand
only if a supplying card models that conversion. The present kernel interface
retains signed net heat and work for first-law closure. Detailed kernel
evaluations additionally supply nonnegative heating, cooling, shaft-work input
and shaft-work output amounts. A reboiler and condenser inside one unit therefore
consume their separate shared services even when the unit's net heat is zero.

Every evaluation's gross differences must exactly reproduce its signed Q/W;
an inconsistent declaration refuses 103 even when no capacity passport exists.
Each direction uses u64 joules, signed differences use i128, and site service
totals use checked i128 sums. Legacy evaluators default to the existing
one-direction-per-signed-term interpretation. Clocked detailed evaluation keeps
the actual interval endpoints, and error adapters preserve the complete service
witness. Recycle trial demands remain numerical trials; only the accepted
converged demand is tested against absolute and rate-based capacities.

The complete per-unit demands are retained in `FlowsheetReceipt::unit_utilities`.
Every simultaneous pair is bound into the receipt even for an unconstrained
unit. Existing net-only receipt bytes remain unchanged: their signed Q/W is
already bound by the independent energy audit. A refused service balance or
capacity publishes no products, holdups, sequence totals or accepted history.

A shared demand above its capacity returns `RunError::UtilityCapacity`, refusal
111, with its passport, direction, actual usage and maximum. No products,
closing holdups or successful receipt are published. Numerical recycle warmup
passes do not count as physical service demand. Equality passes, and every
successful receipt includes canonical `utilities` usage rows.

Empty groups, unknown or repeated units, negative capacities and duplicate
passport identities (including conflicts with feed-floor passports) refuse
configuration. Groups may overlap to enforce a branch and its parent service
simultaneously. Input order and builder order do not affect graph identity;
replacing or clearing one constraint set preserves the other. Capacity, kind,
passport and complete membership are bound into the graph and receipt digests;
underlying kernel and reaction-card identities are unchanged.

Ten regression cases cover shared overload, exact boundaries, separate heat/work
directions, i64 extrema and i128 totals, outages, numerical recycle warmup,
invalid configurations, canonical identities, receipt binding and validated
external-port projections. Independent integer arithmetic and source/API review
are complete. They run in the whole suite (`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-flowsheet --test bd_120_graph utilities

Read-only `links`, `feed_ports` and `product_ports` expose the validated graph
boundary for independent composers, including the physical-emissions consumer.
Declared unit sinks remain additional external ports in the unit specification.

## Fuel-funded steam generation drives treatment (BD-118.2 partial)

The `boiler_stripping` composition feeds actual liquid water, methane and
oxidant to `FiredBoilerKernel`, routes generated steam through HP/LP headers,
and uses the LP delivery as the real SWS steam inlet. It preserves every
external outlet, including unused BFW and combustion water in the separate
flue stream. The generated-steam connection is internal, never a new feed or
an independent supplied heating-value amount.

The supplied synthetic states give nominal boiler release 610,400 J, recovered
allowance 488,320 J, steam enthalpy increase 475,200 J and rejected heat 135,200 J.
Eight mol generated steam at 550 K serves 2 mol HP demand and 6 mol SWS demand.
SWS requires 202,050 J independent heat; the complete plant has zero inlet
enthalpy, 66,850 J external outlet enthalpy and 66,850 J net heat. Fuel shortage
reduces generated water to 4.110384 mol, while the oxygen-shortage case gives
4.088832 mol and retains real unburned methane in the flue.

Eight regressions independently project all H/C/N/O/S atoms at the external
boundary and test actual fuel, oxygen, water and nameplate limits, priority
competition, independent SWS heating capacity and deterministic receipts. Cold
standby at absent fuel or oxygen is an explicitly supplied fixture state, not an
inferred flame or transient shutdown model. Source/API, syntax and
integer/caloric witnesses are checked. They run in the whole suite
(`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-flowsheet --test network_boiler_stripping
    cargo run --locked -p forl-flowsheet --example boiler_stripping

## Pressure-cascaded steam drives sour-water treatment (BD-118.2 partial)

The `steam_stripping` example connects a declared 2.5 MPa HP header's actual
surplus outlet to a 0.5 MPa LP header, whose actual delivery feeds `SwsKernel`.
A separate HP service has priority over the LP surplus. Every HP delivery,
unused source, LP surplus/vent, stripped-water product and wet acid-gas product
is an explicit external outlet. Only the real boiler-supply inventory and sour
water enter the plant; internal transfers are not additional supplies.

The default synthetic supply is 8,000,000 µmol H2O at 3,000,000 J/kg on a
declared caloric datum, yielding 432,000 J. The HP service takes 2,000,000 µmol
and 108,000 J; the SWS receives the remaining 6,000,000 µmol and 324,000 J.
Its supplied steam/water recovery curve removes 900,000 µmol H2S and 300,000
µmol NH3 from a feed containing 30,000,000 µmol H2O, 1,000,000 µmol H2S and
400,000 µmol NH3. Independently calculated stripping heat is 234,450 J, counted
against a named shared-service capacity. Steam's inlet enthalpy is included
once; header letdown creates no work or heat.

Reducing actual supply to 5,000,000 µmol while retaining the HP demand leaves
3,000,000 µmol for SWS and 500,000 µmol H2S / 300,000 µmol NH3 in the stripped
water. Increasing HP demand has the same competition effect. A source below
HP pressure remains unused. Cold water or absent quality characterization
cannot satisfy steam delivery; all feed contaminants remain in the water.
Excess LP supply remains an explicit vent product with its enthalpy.

Nine integration regressions cover those operating consequences, independent
external H2O/H2S/NH3 closure, exact heat and energy witnesses, shared-heat limits,
outages, finite-grain feed amounts and repeatability. All source, temperature,
phase-routing and recovery data are synthetic. No IF97 evaluation, water phase
qualification, boiler fuel generation, turbine model or hydraulic pressure solve
is supplied. Source/API and numerical witness checks are complete. They run in the
whole suite (`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-flowsheet --test network_steam_stripping
    cargo run --locked -p forl-flowsheet --example steam_stripping

## Catalytic reformer hydrogen and retained coke

`reformer_hydrogen` connects the L1 reformer, an actual supply-constrained H2
header and an HDS reactor in a three-unit graph. Explicit P/N/A naphtha and sour
oil are external feeds; the synthetic reformer recycle inlet is empty. Gas
produced by the reformer is the header's only hydrogen source. Reformate, LPG,
surplus/unused header gas and HDS effluent are separate physical products.
No nameplate or demand manufactures hydrogen, and no coke escapes through a
numerical sink. The single retained holdup contains actual catalyst coke and U.

The example runs a contiguous `FlowsheetSequence` with one fixed kernel set and
shared reactor-heating capacity. A separate pure diagnostic evaluation uses
the same naphtha/recycle and exact opening coke to obtain the native report;
the ordinary three-unit work meter covers the physical graph evaluation. The
report is returned only after the actual graph audit succeeds, with an output
comparison in debug builds. It does not change physical state or grant capacity.

In the supplied C7 witness, a RON-100 request makes 2,235,000 micromoles H2.
The header's smallest admitted grid fraction for its 2 mol request delivers
2,000,001 micromoles; the remaining 234,999 micromoles stay on the surplus
outlet. Actual HDS removal is 864,665 micromoles sulfur. RON 95 produces only
1,660,000 micromoles H2 and physically limits removal to 830,000 micromoles.
Both cases independently conserve every external C/H/S/N atom and total mass.

Successive accepted intervals retain 4.3 and 8.6 g coke. The supplied activity
law raises closing WAIT from 767.2 to 784.4 K. Actual coke U rises from 2,009 to
4,165 J; this difference, including warming accumulated coke, enters the next
interval's first law. Independent caloric arithmetic predicts reformer duties
376,218 and 385,621 J, and HDS duties 800,932 and 799,968 J. Warmer delivered
hydrogen lowers the HDS duty while the summed heating demand rises.

The third interval's required 801.6 K exceeds the fixed 790 K cap. A shared
heat capacity of 1,177,150 J accepts interval one but rejects interval two's
1,185,589 J demand after the tentative units have evaluated. Both refusals
preserve the complete accepted sequence: products/checkpoint, coke/U, time,
interval count, cumulative material/energy totals and history. The five native
integration regressions check these independent witnesses and retained state.
Source/API review, WASM formatting, Rust syntax parsing and independent
arithmetic are complete; native execution requires an authorized worker:

    cargo test --locked -p forl-flowsheet --test network_reformer_hydrogen
    cargo run --locked -p forl-flowsheet --example reformer_hydrogen -- 100 2000000 2

This is a supplied L1 development composition, with explicit caloric and phase
routing approximations. It does not qualify reaction heat, predict measured
product RON, impose industrial H2/HC circulation, or use the kinetics of
`forl_unitops::reformer::train`. It has no FOPDT octane state, catalyst regeneration or complete BD-115 admission.

## A refinery on published models (RC-33.12)

`examples/published_refinery.rs` connects a catalytic reformer, a steam reformer, a diesel hydrotreater, an amine absorber
and its regenerator through `forl_unitops::network::published`, and since RC-33.32 the shift beds, furnace and stack of the
steam reformer's hydrogen plant (next section). Each of the first five has the size and settings of a working plant,
read from `tests/fixtures/plant/figures.tsv`. Since RC-33.46 the reformer's own drum and two recontacting steps stand behind it (`drum::kernel`), and since RC-33.47 its two columns (`light_column::kernel`). None takes a rate, a conversion or an equilibrium line from the caller. The
amine columns get a gas ten times richer in hydrogen sulfide than their plant's; `docs/twin.md` says what is compared with a
plant and what is not. The
units that join them are invented and listed in the example's module `joints`. Three recycles settle in 209 passes.

`tests/published_units.rs` solves each unit once more by calling its model directly, and compares: the reactors' species
agree to the micromole, except methane and hydrogen, which take up the rounding of the others, the hydrotreater to a
hundred-millionth of its sulfur, the treated gas of the amine columns to less than a micromole of sulfide. It also
checks that every element and every joule is accounted for, that five feeds outside a model's range are refused by that
unit, and that the amine units treat no carbon dioxide as the limit of little. The older examples, whose units take
their constants from the caller, test the network's bookkeeping and describe no plant.

    cargo test --locked -p forl-flowsheet --test published_units -- --nocapture
    scripts/e2e/rc_33_published_refinery.sh OUT

## The hydrogen plant of that refinery (RC-33.32)

`src/hydrogen_plant.rs` has what stands behind a steam reformer's tubes.

- **`ShiftBeds`** is a `ReactorModel` for the kernel of `forl_unitops::network::published::reactors`: adiabatic beds in a row, each fed at a stated
  temperature. In each, CO + H2O and CO2 + H2 come to rest by FrankenSim's gas data. Methane and nitrogen pass. The heat of the unit is that
  of the coolers before the beds. It refuses a gas with less steam than carbon monoxide (106).
- **`FurnaceKernel`** burns its inlets completely with `forl_unitops::combustion`, whose reactions balance every atom in integers. A fuel that burns
  several molecules at a time can leave a micromole or a few unburned. Its inlets are the gases
  that must burn, then natural gas, then air; its outlet is the flue gas at the stack's temperature. The report splits the released joules into the tubes'
  and the rest, "steam and walls". Nothing says which part of that rest makes steam.
- **`FurnaceKernel::fill`** gives the natural gas and the air for a stated heat of the tubes, share of the net heat, oxygen in the dry flue gas and damp of the air.
  Net heat is counted at 300 K, where the gas data begin.

| Refusal | Code | When |
|---|---|---|
| `TooMuchGas` | 106 | The gases that must burn bring more net heat than the tubes ask for. Something else must take them |
| `TooLittleAir` | 106 | Oxygen runs out |
| `TooLittleHeat` | 111 | The fire leaves the tubes less than they took up |
| `MissingSpecies` | 106 | The layout lacks a gas of the fire, or the natural gas does not burn |
| `InvalidOperation` | 110 | A setting makes no sense, such as a share above 1 |

The tubes' heat depends on their feed and their wall and not on the fuel. So the example settles its recycles first and runs the furnace after them, as a
graph of one unit on the same ledger, and no recycle is added. Not covered: heat transfer inside the furnace, nitrogen oxides, unburned gas, a pressure
drop in the beds, and a catalyst that stops short of rest.

`tests/hydrogen_plant.rs` holds the beds against NETL's design study and FrankenSim's Gibbs solver, and the stack against 18 tests at a plant in Detroit.
`docs/twin.md` has the results. `scripts/plant/hydrogen_plant_reference.py` does the sums without FORL.

    cargo test --locked -p forl-flowsheet --test hydrogen_plant -- --nocapture
    scripts/e2e/rc_33_hydrogen_plant.sh OUT

## A cooling tower (RC-33.34, RC-33.35)

`src/cooling_tower.rs` gives the cold water, the evaporated water and the air that leaves, from the warm water, the weather, both flows and two numbers of the fill. The equations are
Poppe's, over the water's temperature, with `forl_thermo_bridge::moist_air` for the properties. At every height the air has what the water lost, so water and heat balance to rounding.

- **`ALMERIA`** is the fill of one pilot tower, fitted to sixteen of its points. It holds for no other tower. It covers 2.16 to 6.55 kg/s of water and 0.94 to 4.49 kg/s of dry air. With less water than that a forecast for a later campaign gave
  cold water up to 5 K too cold, so the fill refuses there.
- **`run`** takes the air's flow from the caller. **`cool_to`** finds the flow with which the water leaves at a wanted temperature, up to the most that the caller's fan can move (RC-33.78).
- **Not covered:** drift, blowdown, ice, rain below the fill, wind, and the fan's own work.

| Refusal | Code | When |
|---|---|---|
| `InvalidOperation` | 110 | A flow or the fill's number is not positive, or its exponent is not finite. For `cool_to` also a wanted temperature below 0.01 °C or no colder than the water that comes |
| `NothingToCool` | 106 | The water comes no warmer than the air's wet bulb |
| `NoSuchAir` | 106 | No flow of air between the fill's least and the fan's most gives the wanted cold water |
| `Gas(OutsideDomain)` | 106 | Below 0.01 °C, above 100 °C or near the boiling point at that pressure, a relative humidity outside 0 to 1, air so cold and dry that its wet bulb is ice, or a flow outside the fill's range |
| `Gas(NoConvergence)` | 107 | The search does not end |

`tests/cooling_tower.rs` holds it against 114 measured points that were foretold before they were read, where it passes, and against 22 of a later campaign, where it fails. `docs/twin.md` has the results. `scripts/plant/cooling_tower_reference.py` does the sums without FORL.

    cargo test --locked -p forl-flowsheet --test cooling_tower -- --nocapture
    scripts/e2e/rc_33_cooling_tower.sh OUT

## A cooling tower that draws its own air (RC-33.79)

`src/draught.rs` gives the flow of air, both temperatures of the water and what evaporates, from the weather, the water, the heat that every kilogram of it brings back, and the tower's shell. Nobody states the flow of the air: it is the
one at which the pull of the warm damp air above the fill equals the shell's resistance. Heat and vapor pass as in `cooling_tower`, whose `in_circuit` finds the water's temperatures for a given heat instead of a given warm water.

- **`Shell`** is the caller's: an area, the height of the column of light air and a resistance. FORL has no tower of its own that draws its air. The refinery's tower keeps its fans.
- **Mist** that leaves with the air counts with its weight. It makes the air heavier and takes no room.
- **Not covered:** wind, flue gas in the tower, ice, rain below the fill, and drops that the air carries off.

| Refusal | Code | When |
|---|---|---|
| `InvalidOperation` | 110 | An area, a height, a resistance, a flow of water or a heat is not positive |
| `NoSuchWater` | 106 | With this heat the water would have to be cooled below 0.01 °C, or would come back warmer than 70 °C |
| `NoDraught` | 106 | Between the least and the greatest flow of air in the fill's range the pull never equals the resistance |
| `Gas(OutsideDomain)` | 106 | Air or water outside of what `moist_air` and the fill cover |

`tests/draught.rs` sets such a tower on the formula that the designers of two great towers at Opole give for the cooled water, and holds what was foretold against twelve classes of two measured years. The cooled water is hit within 0.62 K. The lost water comes out too high in every class, by 29 in 100 in calm air and 20 over all, so the row in `docs/twin.md` stands at level 1. `scripts/plant/draught_reference.py` does the sums without FORL.

    cargo test --locked -p forl-flowsheet --test draught -- --nocapture
    scripts/e2e/rc_33_draught.sh OUT

## The fans of a cooling tower (RC-33.78)

`src/fans.rs` gives the power of fans that all turn at one speed, from their power at full speed and an exponent on the speed. A fan that stands still takes nothing.

- **`ALMERIA`**, 1.6905, is how the power of one pilot tower's fan followed its speed, up to 87% of the full one. It was fitted after a forecast with the cube of the speed had failed, and nothing has judged it.
- **Not covered:** the power at full speed, which the caller gives, the pressure that the fan works against, and the motor and its drive.

| Refusal | Code | When |
|---|---|---|
| `TowerError::InvalidOperation` | 110 | A speed below zero or above the full one, or a full power or an exponent that is not positive |

`tests/cooling.rs` holds the law that was foretold against 23 measured states, 21 designed power plants and a unit designed for Taranto. It fails each time. The same test closes the books of the tower that cools FORL's refinery.
`scripts/plant/cooling_reference.py` does the sums without FORL.

    cargo test --locked -p forl-flowsheet --test cooling -- --nocapture
    scripts/e2e/rc_33_cooling.sh OUT

## A steam condenser (RC-33.36, RC-33.80)

`src/condenser.rs` gives the outlet temperature of the cooling water, the heat and the condensed steam, from the steam's temperature, the water that comes and the tubes. `Condenser::under` turns it round: it is told how much heat the steam brings, and finds how warm the steam gets. Nothing is fitted. `forl_thermo_bridge::tube` has the laws for film, bundle and tube, with
FrankenSim's water. The water is followed in ten steps along each pass, each with its own wall temperature. The heat is the water's gain in enthalpy, and the condensed steam is that heat over the steam's latent heat.

- **The caller names the bundle's factor.** `network::tube::bundle` is a laboratory's, for tubes that stand above one another: a limit, which a clean condenser with pure steam would reach. `IN_SERVICE` is the mean of `DESIGNS`, what four designs of real condensers kept shortly after cleaning. It holds their air and their steam's way already.
- **Not covered:** air in the steam, condensate that cools below the steam's temperature or stands between the tubes, dirt beyond what the caller gives, the shell's pressure drop, and vapors other than steam.

| Refusal | Code | When |
|---|---|---|
| `InvalidOperation` | 110 | A size, a flow or a conductivity is not positive, the fouling is negative, there are no tubes, or the bundle's factor is not positive |
| `NothingCondenses` | 106 | The water comes as warm as the steam or warmer |
| `NoSteam` | 106 | The steam is said to bring no heat |
| `TooMuchSteam` | 106 | Even steam of 100 °C would not get rid of all its heat |
| `Gas(OutsideDomain)` | 106 | Water below 0.01 °C or above 350 °C, water that would boil at its pressure, steam above the critical point, or a Reynolds number below 3,000 or above 5,000,000 |
| `Gas(NoConvergence)` | 107 | A temperature does not settle |

`tests/condenser.rs` holds it against 54 measured points that were foretold before they were read, where it fails, and against FrankenSim's own laws, with which it agrees. `docs/twin.md` has the results. `scripts/plant/condenser_reference.py` does the sums without FORL.
`tests/condenser_service.rs` holds the laboratory's factor against new tubes at Humboldt Bay, where it fails, and `IN_SERVICE` against five loads of a Polish unit, where it holds narrowly. Both were foretold and stamped. `scripts/plant/condenser_service_reference.py` does those sums without FORL.
`tests/turbine_seasons.rs` puts it behind a part of the turbine (RC-33.73) and holds both against a January and a July of a real unit. Five of six forecasts fail there. `scripts/plant/turbine_seasons_reference.py` does those sums without FORL.
`tests/condenser_qinshan.rs` holds `IN_SERVICE` against two tests of a nuclear plant's condenser with sea water and titanium tubes, foretold and stamped (RC-33.82). The coefficient holds, the pressure misses its limit by a hair, and a guess that knows the design is better. `scripts/plant/condenser_qinshan_reference.py` does those sums without FORL.

    cargo test --locked -p forl-flowsheet --test condenser --test condenser_service --test turbine_seasons --test condenser_qinshan -- --nocapture
    scripts/e2e/rc_33_condenser.sh OUT
    scripts/e2e/rc_33_condenser_service.sh OUT
    scripts/e2e/rc_33_turbine_seasons.sh OUT

### Behind the refinery's own turbine, and through a year of weather (RC-33.82)

`crates/forl-archetype/src/site/condensing.rs` puts such a condenser behind the last part of the refinery's turbine, and `crates/forl-archetype/src/site/own_gas.rs` hands out its steam with it. No reader of that steam meets a fixed pressure any more.

- **What it promises.** `run` finds the pressure at which the turbine's last part and the condenser agree: what the steam brings is power, heat for the water, and what the condensate keeps. `TUBES`, 889 in a pass, is the fewest that keep 5,000 Pa when the last part is full, and a test finds that number again.
  Each kilogram of water takes the heat that warms it from 16 to 27 °C, so the flow follows the heat.
- **`examples/weather_year.rs`** runs the usual hour through the reports of an airport for every hour of 2019 (`tests/fixtures/plant/refinery_year_weather.tsv`). Tower, condenser and turbine are found together. An hour is answered, answered without the fans' power (frost, or less air than the pilot tower had), refused by name, or has no complete report. `Usual::hour` gives one, and the program prints all in about two minutes.
- **What it does not promise.** Nothing measured stands beside the refinery's condenser. Products do not get warmer with the water, no other load is asked for over the year, and air and dirt are missing.
- **What it refuses.** What tower, condenser and turbine refuse. With about a tenth more cells than its 3,278 every hour has too little water for the fill's law (106); `tests/weather_year.rs` prints the most it answers for.

`tests/condensing.rs` holds the books, the size and the refusals, `tests/weather_year.rs` every 97th hour of the year. `scripts/plant/condensing_reference.py` calculates the day without FORL and `scripts/plant/weather_year_reference.py` judges the year and calculates 119 of its hours. By the letter of the rule the fans' power fails there, by up to 1.4 in 1,000 where 1 was allowed, because the two take the heat of air from different published records.

    cargo test --locked -p forl-flowsheet --test condensing --test weather_year -- --nocapture
    cargo run --release --locked -p forl-flowsheet --example weather_year [CELLS]
    scripts/e2e/rc_33_condensing.sh OUT [DAY [YEAR]]

## An air cooler (RC-33.37)

`src/air_cooler.rs` gives the outlet temperature of the water, the air that leaves and the heat, from the warm water, the weather, both flows and two fitted numbers. Water runs through rows of finned tubes against the air. Each pass is cut into ten pieces. Gnielinski's law
with FrankenSim's water stands inside the tubes, and one conductance for copper, fins and air outside them (`forl_thermo_bridge::tube::Fins`). What the water loses the air gains.

- **`ALMERIA` belongs to one pilot cooler** and to flows between 1.23 and 7.54 kg/s of water and 1.97 and 24.0 kg/s of air. Another cooler needs its own two numbers. Other flows are refused.
- **Not covered:** wind, hot air that is drawn in again, dirt, streams other than water, and the fan's electricity. The air counts as dry.

| Refusal | Code | When |
|---|---|---|
| `InvalidOperation` | 110 | A size, a flow or a fitted number is not positive, or there are no tubes or rows |
| `NothingToCool` | 106 | The water comes no warmer than the air |
| `Freezes` | 106 | The water would leave below 0.01 °C |
| `TurnsLaminar` | 106 | The water would cool so far that its Reynolds number falls below 3,000 |
| `Gas(OutsideDomain)` | 106 | A flow outside the range of the fit, water that would boil at its pressure, or water that comes with a Reynolds number below 3,000 |
| `Gas(NoConvergence)` | 107 | A temperature does not settle |

`tests/air_cooler.rs` holds it against 36 measured points of two later campaigns that were foretold before they were read. The forecast holds. `docs/twin.md` has the results. `scripts/plant/air_cooler_reference.py` does the sums without FORL.

    cargo test --locked -p forl-flowsheet --test air_cooler -- --nocapture
    scripts/e2e/rc_33_air_cooler.sh OUT

## A gas turbine (RC-33.39)

`src/gas_turbine.rs` gives the electricity, the exhaust with its temperature and composition, the air and the fuel, from the weather, the pressures and the temperature before the turbine. `forl_thermo_bridge::expansion` has the laws: no change of entropy in an ideal machine, a burner without heat loss, and a choked first nozzle, with
FrankenSim's gas data. The two efficiencies turn the ideal work into the real one.

- **`TURKEY` belongs to one machine.** Its turbine and nozzle are fitted to three years, its compressor's efficiency is a published assumption. Another machine needs its own numbers. Settings outside the record are refused.
- **It failed its forecast.** The exhaust of the first later year is missed by 5.001 K, where 5 K was allowed. The machine or its instruments changed after the years of the fit. The forecast was calculated with NASA's gas records. This kernel has FrankenSim's and says up to 0.13 K and 0.07 MWh more, so that its own miss is 4.905 K.
- **Not covered:** guide vanes, starts and stops, cooling air by itself, carbon monoxide and nitrogen oxides, fuels other than methane, and the burner's loss of pressure, which hides in the fitted numbers.

| Refusal | Code | When |
|---|---|---|
| `InvalidOperation` | 110 | A pressure, a temperature or a number of the machine is not positive, an efficiency is above 1, the air's water is negative, or the discharge pressure is not above both others |
| `NoPower` | 106 | The compressor would take all that the turbine gives |
| `Gas(OutsideDomain)` | 106 | A temperature before the turbine or a pressure ratio outside the machine's record, a temperature outside 200 to 2,000 K, or air that leaves the compressor hotter than the gas before the turbine should be |
| `Gas(NoConvergence)` | 107 | A temperature does not settle |

`tests/gas_turbine.rs` holds it against 1,455 measured hours that were foretold before they were read. `docs/twin.md` has the results. `scripts/plant/gas_turbine_reference.py` does the sums without FORL.

    cargo test --locked -p forl-flowsheet --test gas_turbine -- --nocapture
    scripts/e2e/rc_33_gas_turbine.sh OUT

## A boiler behind a gas turbine (RC-33.41)

`src/exhaust_boiler.rs` gives the steam and the temperature in the chimney from the exhaust gas, the feed water, the steam's state and one number, the pinch: how much hotter the gas is than the boiling water where the boiling begins. `from_chimney` gives the steam from the chimney's temperature instead, by the first law alone.
`exhaust` gives the exhaust of a turbine from its fuel, air, steam for the burner and power. Gases and steam are FrankenSim's.

- **No pinch comes with it.** Each boiler needs its own, between 3 and 60 K. These limits are chosen.
- **It failed its forecasts.** Against two flow sheets of the refinery of Trecate the first law gives 17.8 and 25.4% too much steam, and the pinch that would fit is refused. The sheets leave 5.8 and 7.7% of the fuel's heat without a place.
- **Not covered:** steam at a second pressure, a burner in the duct, water that condenses in the chimney, and the loss of pressure of gas and water.

| Refusal | Code | When |
|---|---|---|
| `InvalidOperation` | 110 | A flow, heat or temperature is negative or no number, the feed water is hotter than the boiling water, the steam's pressure is above the drum's, the fuel is lighter than methane with the same heat, or the air is too little to burn it |
| `NoSteam` | 106 | The gas is no hotter than the steam should be, or the losses take all its heat |
| `ChimneyTooCold` | 106 | The feed water would have to cool the gas below its own temperature |
| `Gas(OutsideDomain)` | 106 | A pinch outside 3 to 60 K, a gas outside 200 to 2,000 K, or water and steam outside FrankenSim's range |
| `Gas(NoConvergence)` | 107 | A temperature does not settle |

`tests/exhaust_boiler.rs` calculates the posted forecasts again and holds their failure fast. `docs/twin.md` has the results. `scripts/plant/exhaust_boiler_reference.py` does the sums without FORL. `examples/turbine_with_boiler.rs` puts an invented boiler behind the turbine `TURKEY`.

    cargo test --locked -p forl-flowsheet --test exhaust_boiler -- --nocapture
    scripts/e2e/rc_33_exhaust_boiler.sh OUT

## A column for light hydrocarbons (RC-33.42 to RC-33.44, RC-33.47)

`src/light_column.rs` parts a mixture of light hydrocarbons, tray by tray. Every tray closes the balance of each substance and of heat. The vapor comes part of the way to equilibrium with the liquid of its tray, by O'Connell's number or by one that the caller gives. The overhead condenses completely, or the condenser leaves vapor and is one more stage in equilibrium. So is the reboiler. Equilibrium, heats and the feed's phases are FrankenSim's, through
`forl_unitops::network::hydrocarbons`. Nothing is fitted.

- **Give the pressure where the feed's temperature was measured** (`Load::feed_pa`). Mostly it stands before a valve. With `None` the feed has that temperature on its tray and may carry far more heat.
- **The condenser** (`Load::condenser`) is either `At` a temperature, and then everything must condense there, or it `Leaves` a given flow of vapor and is as cold as that needs. `Leaves(0.0)` gives a liquid that just boils. The distillate counts vapor and liquid together. A feed that holds hydrogen needs `Leaves` with some vapor.
- **How it comes to its end.** `src/staged.rs` solves it (its own section stands below). With O'Connell's number the efficiency follows from the column's liquid, so the column is solved again until that number moves by less than 1 part in 10^12. `tests/fixtures/plant/light_column_rows.tsv` keeps what the first solver found for the four judged columns, and each test compares with it. `scripts/plant/compare_runs.py OLD NEW` lays the outputs of two versions side by side.
- **All four posted forecasts missed by more than the 2.0 K of their rules.** The dehexanizer of Porvoo was missed by 5.7 K, because its feed was read as measured on the tray. A debutanizer was missed by 2.29 K where 2.0 were allowed, because the rule put a thermometer one tray too low. With both readings put right after the answers were known, the misses are 0.96 and 0.93 K. That is no forecast. Two columns behind a reformer were missed by 16.0 and 2.90 K. Their stages, pressures and reflux are the author's simulator inputs, not plant readings. The first one's marks do not fit its printed products, and the author's own simulation misses it by about 17 K.
- **Not covered:** side draws, a second feed, trays that flood or weep, liquid that the vapor takes along, heat lost through the shell, and water.

| Refusal | Code | When |
|---|---|---|
| `InvalidOperation` | 110 | A tray that does not exist, fewer than two trays, a pressure that falls towards the bottom, lists of different length, more vapor from the condenser than distillate, or a flow or share that is not positive |
| `NothingLeft` | 106 | As much distillate as feed, a condenser `At` a temperature at which some of the overhead stays vapor, or a column that parts nothing |
| `DryStage` | 106 | A stage without liquid or vapor, or on which the equation of state knows one phase only |
| `NotSettled` | 107 | The column still changes after 100 turns, its balances do not close within 1 part in 10^9, or its efficiency still moves after 50 rounds |
| `Gas(OutsideDomain)` | 106 | An efficiency outside 0.1 to 1, a temperature outside 230 to 620 K, a tray or condenser outside 1 to 26 bar, or a feed from above 60 bar |
| `Gas(NoConvergence)` | 107 | A boiling point, the condenser's temperature or a split of the feed is not found |

`tests/light_column.rs`, `tests/light_column_second.rs` and `tests/light_column_reformer.rs` calculate the posted forecasts again and hold their failure fast. `docs/twin.md` has the results. `scripts/plant/light_column_reference.py` does the sums without FORL. `examples/light_column.rs` shows an invented debutanizer with more and more reflux.

    cargo test --locked -p forl-flowsheet --test light_column --test light_column_second --test light_column_reformer -- --nocapture
    scripts/e2e/rc_33_light_column.sh OUT
    scripts/e2e/rc_33_light_column_second.sh OUT
    scripts/e2e/rc_33_light_column_reformer.sh OUT

`src/light_column/kernel.rs` makes such a column a unit of a network (RC-33.47). A network asks for products, not for weights, so `Duty` says:

- **the cut:** `Leaves` a stated part of the bottoms' weight as the named components, or sends a stated part of the feed's weight `Overhead`;
- **the reflux,** as moles for each mole of vapor and distillate together, and the part of the overhead's weight that leaves as vapor;
- **the feed:** `AsItComes`, with the heat that it brings, or `Boiling`: warmed until it would boil without the named components, which is what a feed with dissolved hydrogen needs. That heat counts as the column's.

The kernel runs the column until its products are the ones that were asked for within 1 part in 100 million, each run from where the last one settled. It gives bottoms, distillate and, if asked, vapor as whole micromoles, and what rounding leaves goes to the largest of them.

| Refusal (`ModelError`) | Code | When |
|---|---|---|
| `InvalidOperation` | 902 | A duty with a feed tray that does not exist, a share outside 0 to 1, no reflux, or a component that `Oils` does not name |
| `OutsideRange` | 106 | Nothing flows, or fewer than two substances |
| `UncharacterizedComponent` | 106 | The feed holds a component that `Oils` does not name |
| `NoConvergence` | 107 | No overhead leaves that much below, a stage runs dry, or the column does not settle |

## Any column, and a gas plant of four (RC-33.67)

`src/staged.rs` solves a column row by row: `Column` has feeds on any rows, a condenser and a reboiler or neither, side coolers, and for each row how far its vapor comes towards equilibrium. Every row closes the balance of each substance and of heat. `crate::light_column` runs on it, and so does everything built from that.

- **What is asked for.** A column with a reboiler is told what its products shall be (`Limit`): what the condenser lets run down, by weight, how much of some substances the bottoms, the vapor or the drawn liquid may hold, or how warm the last row is. The reboiler's heat follows. A feed's amount or the reflux may be left open too (`Open`), each with a limit of its own.
- **How it is solved.** Unknown are each row's temperature and vapor. Near a state the equation of state is as good as straight lines (`Hydrocarbons::stage`). With them Newton's method finds all rows at once, and then the equation is asked again, until nothing moves. So the end is the equation's own.
- **A solution whose flows run backwards is refused.** The balances close with negative flows as well.

`src/gas_plant.rs` joins a drum, an absorber, a desorber and a stabilizer into `Plant`, and `reabsorb` is a second absorber behind them. The caller gives feeds, pressures, stages and what each product may still hold. The plant finds the gasoline that goes round, the reflux and the heat of both reboilers. It repeats itself until no flow of a substance moves by more than 1 part in 10^10 of what comes in of that substance, with Anderson's mixing (`src/mixing.rs`; Journal of the ACM 12, 547, 1965) near the end.

- **It failed at its plant.** Told the feeds and limits of a refinery in China, it missed eight temperatures by 24.0 K where 5 were allowed, and a rival without a column missed them by 14.2. The four products came within 1.50 t/h of 153.7 (3.07 allowed). `docs/twin.md` has the table, and what the paper prints twice and differently.
- **A second plant (RC-33.69).** At ENAP's refinery at Bío Bío the same columns hold on the design (seven temperatures 2.2 K off, 5 allowed; two recycles 8.1 in 100, 10 allowed) and on four temperatures of a measured day (4.0 K). They fail on that day's fuel gas: 15.5 in 100 too much, 5 allowed, and 1.70 mol% off in its C3 and C4, 1.0 allowed. Its loop has no debutanizer and other recycles than `Plant`, so it stands in `tests/gas_plant_bio_bio.rs` and not in the library. The test uses `Mixing`, which is public for that.
- **Not covered:** water, the compressor, amine units, side draws, trays that flood or weep, stages short of equilibrium in the gas plant, and heat lost through the shell.

| Refusal | Code | When |
|---|---|---|
| `InvalidOperation` | 110 | A row that does not exist, lists of different length, a flow, share or pressure that is not positive, a limit that is not between 0 and 1, a product larger than the feeds, or a reflux without a condenser |
| `NothingLeft` | 106 | A drum that leaves no gas or no liquid, or a condenser of a given temperature that leaves vapor |
| `DryStage` | 106 | A row without liquid or vapor, one where the equation of state knows one phase only, or one through which something would have to run backwards |
| `NotSettled` | 107 | A column or the plant still changes at the end of its turns. A limit that no amount of gasoline can meet ends here |
| `Gas(OutsideDomain)` | 106 | A temperature, pressure or efficiency outside its range, or more than 64 substances. A reboiler, side cooler or condenser outside 230 to 620 K is refused before anything is calculated |

`tests/gas_plant.rs` calculates the stamped forecast again, holds its failure fast, and compares every variant with `scripts/plant/gas_plant_reference.py`, which shares no code with FORL (`scripts/plant/staged_reference.py` is its column).

    cargo test --locked -p forl-flowsheet --test gas_plant -- --nocapture
    scripts/e2e/rc_33_gas_plant.sh OUT
    cargo test --locked -p forl-flowsheet --test gas_plant_bio_bio -- --nocapture
    scripts/e2e/rc_33_bio_bio.sh OUT

## The gas plant as a unit of a network (RC-33.68)

`src/gas_plant/kernel.rs` puts that plant and the second absorber behind it into a network. `GasPlantKernel` takes any number of gases, then the raw gasoline, then the oil that washes the gas, and gives dry gas, LPG, gasoline and wash oil. The refinery from crude runs it behind its cracker and its coker (`examples/crude_refinery.rs`).

- **Oils without molecules.** The network knows of a cracker's liquids only elements and weight. `Oils::with_oils` lets the cuts of a boiling curve stand for such an oil inside the unit, by weight. What leaves in any product carries the oil's own elements in the oil's own proportions, so a light cut and a heavy one of the same oil look alike outside.
- **The wash oil comes back clean.** What it has taken up is handed back whole and joins the gas in front of the drum. The main fractionator that would do this is not calculated. The unit's heat holds what it would need.
- **The books.** Every component leaves in whole micromoles as it came, and heat in whole joules. Each component is divided in the proportions that the towers found. Where these leave a component more than 1 part in 10^8 of all molecules short or over, the unit refuses.
- **Heat and work come as one number**, as in the drum: both reboilers, the condenser, the side coolers, and the compressor in front of the drum with its coolers.

| Refusal (`ModelError`) | Code | When |
|---|---|---|
| `InvalidOperation` | 902 | An oil on another inlet than its own, or a duty that no plant can have, such as a second absorber of one stage |
| `UncharacterizedComponent` | 106 | A gas or an oil that the unit was not told about |
| `OutsideRange` | 106 | The gas asks for more wash oil than comes |
| `NoConvergence` | 107 | The proportions of a component do not add up to what came |
| the plant's own | 106, 107 | As above |

`tests/gas_plant_unit.rs` holds the limits of the products, every molecule and joule, and three hours in one, and compares every stage with `scripts/plant/gas_plant_unit_reference.py`, which starts from the unit's four feeds and shares no code with FORL.

    cargo test --locked -p forl-flowsheet --test gas_plant_unit -- --nocapture
    scripts/e2e/rc_33_gas_plant_unit.sh OUT

## A drum, and the gas that goes round (RC-33.45)

`src/drum.rs` lets streams meet at one temperature and one pressure, come to rest and part into gas and liquid (`Drum::part`). `Drum::with_recycle` is the drum behind a reactor: part of its gas goes back, as much as carries a given flow of one substance, and arrives again with what the reactor makes. It goes round until the gas that comes out is the one that went in. Equilibrium and heats are FrankenSim's, through `forl_unitops::network::hydrocarbons`. Nothing is fitted.

- **Heat and work come as one number** (`Parted::heat_and_work_w`). How much of it a compressor puts in is not calculated.
- **It failed its rule at the one plant it was held against.** The hydrogen-rich gas behind the recontactor is right within 0.16 mol in 100 and 1.4% of its weight, but the recycle gas misses by 1.19 where 1.0 was allowed, and only a third to six tenths of the pentanes come out. The analyses were known before the rule was written, and they may count everything heavier as pentane. `docs/twin.md` has the numbers.
- **Not covered:** liquid that the gas takes along, a drum too small to come to rest, water, and the reactor itself: the caller says what it makes.

| Refusal (`ColumnError`) | Code | When |
|---|---|---|
| `InvalidOperation` | 110 | Lists of different length, a flow below zero, nothing that flows, or a carrier that is not made or not in the list |
| `NothingLeft` | 106 | More gas is asked back than the drum gives |
| `NotSettled` | 107 | The loop still changes after 1,000 turns |
| `Gas(OutsideDomain)` | 106 | A state outside 230 to 620 K and 1 to 60 bar |
| `Gas(NoConvergence)` | 107 | The split is not found |

`src/oils.rs` stands between a network and the equation of state, for drums and columns alike. `Oils` says which substances stand for which component, and in what shares. `Books` turn a stream into moles and heat of those substances and back. `src/drum/kernel.rs` makes a drum a unit of a network (RC-33.46). `DrumKernel` mixes its inlets, parts them, and gives liquid and gas back as whole micromoles, so nothing
gets lost. At a stated temperature the heat records of the network hand over to the equation of state: a stream's heat is the one its ideal gas has there, and what the equation adds. A component that `Oils` does not name is refused (106).
`examples/published_refinery.rs` has three of them behind its reformer.

`tests/reformer_drum.rs` holds the score fast, and `tests/published_units.rs` the drums in the network. `scripts/plant/reformer_drum_reference.py` does the sums without FORL, for the network with `--network`.

    cargo test --locked -p forl-flowsheet --test reformer_drum -- --nocapture
    scripts/e2e/rc_33_reformer_drum.sh OUT

## No law from a density to a naphtha's composition (RC-33.48)

This crate has no function that turns a naphtha's density and boiling range into paraffins, naphthenes and aromatics, and none may be added on the strength of what was tried.
The better of two laws foretold six Kurdish cuts with 15.8 volume points of error (root mean square) where 6.0 were allowed. It beats the nearest known cuts, which miss by 18.0, and that is not
enough: an error of 0.01 in density moves the paraffins by about ten points. The law has no level. It stands in `tests/naphtha.rs` alone, where it refuses a density that no mixture of
the three families can have at that boiling point, and a cut above 200 °C.

- **A network that feeds a reformer needs a measured composition.** The caller says it, cut by cut. Leona and Merey have one in `tests/fixtures/plant/figures.tsv`.
- **The judging paper contradicts itself** in three of its nine cuts, whose shares add up to 28, 66 and 63%. They were not scored.

    cargo test --locked -p forl-flowsheet --test naphtha -- --nocapture
    scripts/e2e/rc_33_naphtha.sh OUT

## Three totals of a naphtha over carbon numbers (RC-33.49)

`carbon_numbers::spread` takes a naphtha's **true** boiling curve (share of the weight, K) and its measured paraffins, naphthenes and aromatics, and returns the weight
of each family with 5 to 12 carbon atoms and with 13 or more. It works out where each group boils and nothing else.

- **What it promises.** The three totals come back within rounding. Every slice of the curve is shared out completely. No naphthene lies below 36.1 °C and no aromatic below 68.7.
- **What it does not promise.** At a naphtha that did not choose the rule 17.3 in 100 of the weight stand at the wrong carbon number, and at 24 solvents 23.4, where 10 was allowed.
  The forecast failed and beat its rival, so the level is 2. Single groups are worse, the light ones most: at three naphthas benzene comes out at 60 to 85% of the measured weight,
  paraffins with six carbon atoms at 52 to 91%, and cyclopentane at three to five times it.
- **What it needs.** A D86 curve must be converted first (`forl_assay::d86`). The totals must be measured. This crate has no way to find them (RC-33.48, above).
- **What it refuses.** 110: fewer than two points, shares that do not rise from 0 to 1, a falling or infinite temperature, a total below zero, or nothing at all.
  106: a cut that ends above 240 °C, more aromatics than boil above hexane, and more naphthenes than are left above pentane.

It has no loop, no fitted number and no platform mathematics. `scripts/plant/carbon_numbers_reference.py` finds the same shares by iteration.

    cargo test --locked -p forl-flowsheet --test carbon_numbers -- --nocapture
    scripts/e2e/rc_33_carbon_numbers.sh OUT

`carbon_numbers::spread_between` gives the part of such a spread that boils between two temperatures. Parts that cover the curve add up to the whole. It refuses an interval that ends
before it begins (110).

## A crude tower as a unit of the network (RC-33.50)

`crude_tower::CrudeTowerKernel` runs `forl_unitops::crude::tower` on a stream of the network. `Crude` says in which slices of the boiling curve each component lies, as fixed shares.
The tower gets the weight of every slice from what flows in, and each component leaves with the products in the proportion in which its slices do.

- **Ports.** Inlets: the crude, all steam in one stream, and, if `CrudeOperation::feed_water` says so, the water that comes with the crude and boils in its heater. Outlets: gas, naphtha, the side products from the top, the residue, and water.
- **What it promises.** Every element leaves to the last count: the product that takes most of a component also takes what rounding leaves over. The products are those of the library's
  tower. The unit's heat is what its outlets carry less what its inlets brought, on the caller's reference.
- **What it does not promise.** It adds no knowledge about crude. The tower has been held against one plant (level 3) with that plant's crude; with another crude nothing was found to
  hold it against, so the unit stands at level 1. Parts of one component in different slices have one formula, so a change in how it boils is lost behind the tower.
- **Phases.** A component that the caller's records know only as a gas leaves with the gas, and one known only as a liquid never does: its part goes with the naphtha.
  One that no unit behind the naphtha takes (`Known::AsHeavy`) goes with the product after the naphtha. `CrudeRun::moved_kg` says how much each of the three is, and `handed_kg` what each product gets from the others and gives them. All steam leaves as liquid water,
  and the gas is dry.
- **A second tower behind it.** `residue` gives the residue of a run as the `Crude` of the next tower: how much of each component is still in each slice. From the light end, slices are joined until together they weigh a
  millionth of the residue, and what is joined boils like the heaviest of them. The kernel does not notice when another run brings a residue that boils otherwise: whoever changes the first tower builds the second anew.
- **What it refuses.** 106: a component that `Crude` does not name, a trace, anything but water in the steam or in the crude's water, steam or water that differs from what the tower is set for, and a crude with
  nothing in one of the slices. 902, by `ModelError`: shares that are negative or do not add up to one, a component named twice, water among the crude's components, and a tower that
  cannot exist. 107: a tower that does not converge.

It has no fitted number and no platform mathematics. `scripts/plant/leona_reference.py` solves the same case again, and `scripts/plant/crude_vacuum_reference.py` the vacuum tower behind it.

    cargo test --locked -p forl-flowsheet --test crude_network -- --nocapture
    scripts/e2e/rc_33_crude_network.sh OUT
    cargo test --locked -p forl-flowsheet --test crude_vacuum -- --nocapture
    scripts/e2e/rc_33_crude_vacuum.sh OUT

## A vector of yields that closes (BD-119)

`yields::YieldKernel` runs a unit that is known only by what a plant made of its oil: kilograms of each product from 100 kg of oil, as straight lines in what was
measured with them, and one set of lines for each way in which the unit is run. Level 0.

- **What it promises.** Every element and every joule leaves, on any oil. Gases come by their yields, hydrogen sulfide and ammonia by the part of the sulfur and the
  nitrogen that is taken out, and the oils share the rest. A stream of hydrogen gives what they miss or takes what is over. Where air is blown in instead, all oxygen
  of the molecules comes from it, and the oils keep what the feed held. Each split has its receipt
  (`forl-balance::ModelWeights`), and the network replays the whole as reactions.
- **What it tells beside the products.** `YieldRun::made` says for each product how far it came out from the vector, and `YieldRun::hydrogen` and `YieldRun::oxygen` how much
  of each was used. All are limits of the unit too: `off-balance`, `hydrogen-uptake` and `oxygen-uptake`.
  A vector is the unit itself, or it is what a planner has of a unit that runs by a deeper model. The card's row says which (`UnitCardRow::truth`).
- **What it refuses (106).** An oil outside what was measured, one with which a product would miss its yield by more than the card bears, and a hydrogen uptake
  outside the card's bounds, an element in the feed of which the vector does not say where it goes, or less hydrogen or oxygen than the unit takes up.
- **What it does not know.** Why a yield is what it is. Another temperature or another catalyst is another vector. Ash is refused.

`forl_unitops::l0::delta_base` is the law of the lines, the one that `L0ConversionCard` had for itself. 8.1 with the columns 1.0 and 3.6 at the activities 1 and 0.5
gives 10.9 (O-10 of the plan).

    cargo test --locked -p forl-flowsheet --test bd_119_yields -- --nocapture

## The sulfur of a delayed coker (RC-33.56)

`coker::SULFUR` says where the sulfur of a coker's feed goes, in coke, liquid and gas: the average of eight residues in the pilot plant of the University of Tulsa. `coker::SCATTER` says how far the eight lie from it, and
`coker::MISS` by how much an average of seven misses the eighth.

- **What it promises.** The three shares add up to 100. They are the averages of the marks in the report's charts, which `scripts/plant/read_coker_charts.py` reads from the drawing.
- **What it does not promise.** One residue's shares. The eight cokes hold between 15 and 49 in 100 of the sulfur, and the feed's carbon residue does not order them. Whoever uses the average shows the scatter with it.
- **What is gone.** The lines that the same university fitted to two residues in its micro-coker in 2002. They miss six new residues by 12.2 in 100 of the sulfur where 5 were allowed. `tests/coker_law` keeps them for the tests of RC-33.55
  and RC-33.56, and no unit may use them.

It has no fitted number. `scripts/plant/coker_runs_reference.py` and `scripts/plant/coker_residues_reference.py` calculate the same again.

    cargo test --locked -p forl-flowsheet --test coker_runs -- --nocapture
    scripts/e2e/rc_33_coker_runs.sh OUT
    cargo test --locked -p forl-flowsheet --test coker_residues -- --nocapture
    scripts/e2e/rc_33_coker_residues.sh OUT

## A delayed coker in the network (RC-33.57)

`coker::divide` divides a residue, element by element, into coke, gas, naphtha and gas oil. `coker::kernel::CokerKernel` is the same as a unit of the network: one inlet, four outlets, whole micromoles.

- **What it promises.** Carbon, hydrogen, sulfur, nitrogen, nickel and vanadium leave to the count, and the network can replay every step: each reaction makes one unit of an account out of the gas oil's atoms. The yields are
  `forl_unitops::coker::volk_2002_yields`, coke and gas are the averages of eight residues, and the liquids get the rest.
- **What it does not promise.** The hydrogen in the liquids. Foretold for a new residue it was 0.85 wt% too low where 0.5 was allowed. How the sulfur divides scatters as `coker::SCATTER` says. The heat is one number for furnace,
  drums and coolers together, and nothing has held it against a plant.
- **What it refuses (106).** Carbon residue, temperature or pressure outside the runs that the yields' law was set on, a feed with oxygen, ash or traces, and a feed that has too little of an element for its coke and gas. A layout other than the one
  the kernel was built for, and gases with other formulas than the unit counts with, are 902.
- **What it replaces.** `forl_unitops::coker::DelayedCokerL1Card::solve` for what becomes of each element. That card stays for the parcel ledger and the slates.

Published numbers only: the averages from the charts of Volk and Wisecarver (2005), densities and the naphtha's sulfur from US 6,673,234, and the hydrogen of oils from the National Bureau of Standards (1929). `scripts/plant/coker_unit_reference.py`
calculates everything again without FORL's code.

    cargo test --locked -p forl-flowsheet --test coker_unit -- --nocapture
    scripts/e2e/rc_33_coker_unit.sh OUT

## What a cracker leaves in its products (RC-33.58)

`cracker::divide` divides a raw gas oil, element by element, among gas, hydrogen sulfide, liquids and coke, for yields and shares of the sulfur that the caller gives. `cracker::SULFUR` holds the four shares of its sulfur.

- **What it promises.** Every element of the feed is in one of the four, to the last digit of the arithmetic. The metals go with the coke.
- **What holds against other laboratories.** The shares of the sulfur, within 2.6 in 100 for one gas oil where 8 were allowed. The coke's share was the laboratory's 3.25 then. It is the plants' 4.34 since RC-33.59. The hydrogen of all liquids together, within 0.33 wt% for three feeds where 0.4 was allowed.
- **What it does not promise.** How much is converted, how sulfur divides between light and heavy cycle oil, and anything behind a hydrotreater. Forecasts of the first two failed. The laws behind them are in the test and not in the library.
  The nitrogen's share is one plant's and was held against nothing. Oxygen is refused.
- **What it refuses.** Yields or feeds below nothing, and yields for which an element would run out: `ModelError::OutsideRange` (106).

Published numbers only: Pashikanti (2011) for the plant's liquids and gas, NIPER-658 (1993) for the sulfur in the coke, and Stratiev and others (2023) for the coke's hydrogen. `scripts/plant/cracker_products_reference.py` calculates the same again.

    cargo test --locked -p forl-flowsheet --test cracker_products -- --nocapture
    scripts/e2e/rc_33_cracker_products.sh OUT

## What a cracker sends up its chimney (RC-33.59)

`cracker::regenerator::burn` turns a coke and an amount of dry air into flue gas. `Regenerator::bed` finds the temperature at which gas, catalyst, coke, air and lost heat close the first law.

- **What it promises.** Every atom of coke and air is in the gas, to the last digit of the arithmetic, but for the metals, which stay on the catalyst. The heat closes to a joule in some gigajoules.
- **What it does not promise.** The bed of a real plant. Six runs of commercial crackers were foretold and missed by 35 K where 12 were allowed. All heat of the flue gas is counted for the bed, also that of carbon monoxide which burns above it.
  The share of monoxide is an input. `cracker::SULFUR` misses the sulfur dioxide of a single plant by a factor of 1.5, typically.
- **What it refuses.** Less than nothing, more monoxide than carbon, air without enough oxygen, and temperatures outside the gas records: `GasError::OutsideDomain` (106). A bed outside 300 to 2000 K: `GasError::NoConvergence` (107).

Published numbers only: the gases of GRI-Mech 3.0 through FrankenSim, and NASA's record of sulfur dioxide. `scripts/plant/cracker_chimney_reference.py` calculates everything again without FORL's code.

    cargo test --locked -p forl-flowsheet --test cracker_chimney -- --nocapture
    scripts/e2e/rc_33_cracker_chimney.sh OUT

## A cracker whose coke follows from its own heat (RC-33.60)

`cracker::heat::Balance` finds the coke that closes the first law around a cracker's riser and regenerator, for given yields, temperatures, air and steam. `cracker::kernel::CrackerKernel` makes a unit of the network of it, with oil, air and steam in and gas, gasoline, cycle oils, flue gas,
condensed steam and the metals out.

- **What it promises.** Every element leaves to the last count, and every reaction is declared to the network's audit. A hotter feed needs less coke, a hotter riser more. The unit answers as `Balance` does.
- **What it rests on.** `heat::MORE_J_KG`, 440 kJ for each kilogram of cracked oil beyond the law of Channiwala and Parikh. It is fitted to 35 runs of one plant, and its cause is not shown. With it the coke of those runs follows from one another within 2.5 in 100, and a second plant's within 6.3.
  Without it the coke is 15.6 in 100 off.
- **What it does not promise.** How much is converted: gas and the gasoline's part of the liquids are inputs, and change with neither riser nor feed. The heat of cracking itself: with the fitted number it lies 24 in 100 above what the plant prints. Level 2.
- **What it refuses.** Trace components (`TraceInventory`) and ash (`UncharacterizedComponent`). Oxygen in the oil, air that is not air, a feed so hot or a gas so rich in hydrogen that no answer is left: `ModelError::OutsideRange` (106). Too little air: `GasError::OutsideDomain` (106).

Published numbers but for that one: gases from GRI-Mech 3.0 through FrankenSim and from NASA's CEA file, the oils' warming from NBS Miscellaneous Publication 97. `scripts/plant/cracker_unit_reference.py` calculates everything again without FORL's code.

    cargo test --locked -p forl-flowsheet --test cracker_unit -- --nocapture
    scripts/e2e/rc_33_cracker_unit.sh OUT

## A preheat train (RC-33.63)

`train` warms crude with hot streams before its heater. `warm(crude_k, parts, units)` takes the parts of the crude's way in order: branches side by side, each a list of exchangers, or a vessel in which the
crude's temperature changes by a given number of kelvin. A hot stream comes in at a temperature, or as it leaves another exchanger, before or behind.

- `Carrier::water` and `Carrier::with_water` give a stream liquid water, which holds 4,200 J for each kilogram and kelvin. None of it boils here.
- **What it promises.** Each exchanger is in counterflow and has `units` transfer units, counted on the side whose temperature changes more. The heat is a whole number of joules, taken from one stream and given to
  the other. No stream passes the other's inlet. An exchanger passes at most `most_j_h`, which a pumparound's tower sets.
- **What it does not promise.** `UNITS` is one number for all exchangers, set on one refinery. It missed the heater's inlet of another by 19 K, where 15 were allowed. Level 1. Nothing boils in an exchanger, and nothing
  is known of its size, its dirt or its pressure drop.
- **What it refuses:** a train without parts, a part without an exchanger, a hot stream that comes from nowhere or goes to two places, a stream that carries nothing, and a number of transfer units that is not
  above zero (110). An oil outside the range of its heat law (106). A train that does not settle (107).

`crates/forl-archetype/src/site/preheat.rs` builds FORL's own train between its two towers. `scripts/plant/preheat_train_reference.py` calculates the three refineries and that train again.

    cargo test --locked -p forl-flowsheet --test preheat_train -- --nocapture
    scripts/e2e/rc_33_preheat_train.sh OUT [DAY]

## The size of a crude tower (RC-33.64)

`width::size(crude_t_h, trays)` gives a crude tower its inside diameter, the distance between its trays and its height.

- **What it promises.** The diameter carries as much crude on a square metre as three towers that stand do on average: Rijeka, Pengerang and Whitegate, 21.7 to 24.4 t/h. The distance between trays is that of a
  printed design table for two and more passes. The height is Rijeka's, with this tower's own number of trays.
- **What it does not promise.** It is a copy and no physics, level 1. Another crude, other pumparounds or packings change nothing in it. A flooding law was held against the same towers and failed
  as its rule was written, so it is not in the library: `forl-unitops/tests/flooding/mod.rs` has it for the tests and for the surface tension in the day file. Its answer hangs on which tower lends its load.
- **What it refuses:** no trays, or a throughput that is not a positive number (110). Less crude than Whitegate's tower or more than Pengerang's (106).

`scripts/plant/tower_width_reference.py` calculates every width again.

    cargo test --locked -p forl-flowsheet --test tower_width -- --nocapture
    scripts/e2e/rc_33_tower_width.sh OUT [DAY]

## What heaters burn, and the exchanger before the reformer (RC-33.66)

`heaters::fire(gas, fuel, stack, walls, air_k, given_j)` burns fuel until a heater's tubes have `given_j` joules. `heaters::exchange(feed, feed_j, outlet, outlet_k, approach_k)` warms a reactor's feed with
what leaves the last reactor.

- **What it promises.** The gross heat of the fuel is the tubes' heat, the stack's and the walls', to the last digits of a float. The stack's comes from the fuel's atoms, dry air, the oxygen left over and the stack's
  temperature (`heater::flue`). The exchanger passes a whole number of joules from one stream to the other. The feed leaves it `approach_k` colder than the outlet comes in, and nowhere along the way may it be
  as warm as the outlet: the way is looked at every 5 K, not only at both ends.
- **What it does not promise.** Heat for a barrel of FORL's refinery was held against 10 stack tests in Detroit and failed: 94 in 100 off for the crude unit and 30 for the reformer, where 15 were allowed. Level 1. `WALLS`
  (2 in 100) and `AIR_K` (20 °C) are assumed. `CRUDE_STACK`, `CHARGE_STACK` and `INTERHEATERS_STACK` are means of the tests in Detroit, `FUEL` is its laboratory's analysis of June 2022, and `APPROACH_K` is the best that
  a refinery in Reichstett got from tubular exchangers. Nothing is known of a heater's size or an exchanger's.
- **What it refuses:** heat below nothing, walls that lose less than nothing or leave nothing for the tubes, an approach that is not above zero, a feed that has nothing to take, or heats that fall as a stream gets warmer
  (110), and streams that cross (110). What the flue gas or a stream refuses keeps its own code.

`scripts/plant/heaters_reference.py` calculates every fire and the exchanger again from the day file.

    cargo test --locked -p forl-flowsheet --test heaters_per_barrel -- --nocapture
    scripts/e2e/rc_33_heaters.sh OUT [DAY]

## A refinery that burns its own gas (RC-33.70)

`src/own_gas.rs` weighs a gas, divides it among fires, burns every portion on the network's ledger, and turns heat into steam. `crates/forl-archetype/src/site/own_gas.rs` puts it behind the refinery from crude, with FORL's amine circuit once more in front of it.

- **One gas, many fires.** `burning` gives the atoms of a gas for each joule of its gross heat, by the network's own records. `portions` lets every heater burn what its tubes, its chimney and its walls take (`heaters::fire`), and gives the boilers the rest. All portions together are the gas.
- **The books.** `FireKernel` takes gas and air and leaves flue gas. Every element leaves to the last count and heat in whole joules. Hydrogen, nitrogen and oxygen that make no whole micromole of a gas, a few micromoles of atoms, leave as `Smoke::rest`. Parts of a micromole pass unburned.
- **Oils without molecules burn too**, by their elements. They have a heat record as liquids only, so their vapor counts as a liquid, and what it took to boil them is left out of the gas's heat. `SetAside` takes them out of a gas in front of an amine wash, which knows molecules only, with all heat beyond that of the gas's molecules.
- **Steam** is FrankenSim's water. `steam_takes` is what a boiler gives for a kilogram, with the water that is let out, and `steam_gives` what a kilogram gives to a reboiler. Which main it comes from is the next section's.
- **What it does not promise.** Nothing held it against a refinery: level 1. The chimneys are those of the heaters and a boiler in Detroit, steam and feed water those of Trecate, and that steam condenses 15 K above a reboiler is invented. Flares, tubes, burners and nitrogen oxides are not here.

| Refusal | Code | When |
|---|---|---|
| `HeaterError::Stream(OutsideRange)` | 106 | The heaters ask for more than the gas holds |
| `HeaterError::InvalidHeater` | 110 | Heat for the tubes that is no number or below nothing |
| `ModelError::OutsideRange` | 106 | Too little air for a gas, or a gas that needs no oxygen |
| `ModelError::UncharacterizedComponent` | 106 | Metals or ash in the gas: they leave no gas |
| `ModelError::InvalidOperation` | 902 | A gas that gives no heat, or an oil vapor's temperature that is none |
| `ModelError::TraceInventory` | 106 | Traces in the gas |
| `GasError::OutsideDomain` | 106 | No steam is warm enough for a reboiler |

`tests/own_gas.rs` holds the books, the refusals and the law's limit for hydrogen sulfide, and compares the day's first hour with `scripts/plant/own_gas_reference.py`, which starts from the day file's gases and heats and shares no code with FORL.

    cargo test --locked -p forl-flowsheet --test own_gas -- --nocapture
    scripts/e2e/rc_33_own_gas.sh OUT [DAY]

## Machines that move gas (RC-33.74)

`src/gas_machines.rs` has the power of machines with pistons and of turbo machines. `crates/forl-archetype/src/site/gas_machines.rs` puts eight of them beside the refinery from crude.

- **The law.** Pistons need the work of a machine without losses over `PISTONS`. A turbo machine loses the same part of its work in every small step of the pressure, `dh = v dp / TURBO`. Entropy, enthalpy and volume are those of FrankenSim's Peng-Robinson, through `forl_thermo_bridge::hydrocarbons::Vapor`. Both numbers are published, neither is fitted.
- **Steps.** All steps of a machine raise the pressure by the same ratio. `steps` gives as many as keep each at or below the ratio of a real machine for hydrogen, `THREE_STEPS_PA`. Behind each step a cooler brings the gas back to the temperature with which it came. With `drum_k` it is cooled to a drum, out of which only vapor goes on.
- **Dampers.** With a loss `d` each step draws at `p (1 - d)` and pushes at `p' / (1 - d)`. FORL's own machines have none. The powers of the judge's maker rise with `d` only a third as fast.
- **What it promises.** The power is the heat that the gas gains. It is never below the least that the pressures ask for. No stream of the refinery changes by a machine.
- **What it does not promise.** Inside a machine the gas counts as vapor all the way. For two real machines that push hydrogen it gives 16 in 100 more power than their maker calculated: level 1. The turbo machines have no blind judge. Motors, gears, bearings, part load, surge, size and speed are not here.

| Refusal | Code | When |
|---|---|---|
| `ColumnError::InvalidOperation` | 110 | No gas, a flow below zero, no step, a pressure behind that is not above the one before, an efficiency outside 0 to 1, or dampers that take half of the pressure |
| `ColumnError::Gas(OutsideDomain)` | 106 | Below 1 or above 200 bar, or a gas colder or hotter than its records reach |

`tests/gas_machines.rs` holds the stamped forecast, the law, the books and the refusals. `scripts/plant/gas_machines_reference.py` calculates the judge's machines and those of every hour again, with the equation of state written anew.

    cargo test --locked -p forl-flowsheet --test gas_machines -- --nocapture
    scripts/e2e/rc_33_gas_machines.sh OUT [DAY]

## A machine that makes cold (RC-33.83)

`src/chiller.rs` gives the share of a small piston compressor's electricity that becomes work, for a hydrocarbon that boils and condenses. `crates/forl-archetype/src/site/cold.rs` runs a loop of propane with it, for the two places of the refinery from crude that are colder than its cooling water.

- **The law** is that of Doughty and others, as Müller and others print it, over the ratio of both pressures, the pressure before the machine and the superheat. The motor is in it. Its source names no unit for the pressure. With kPa it returns the sixty points on which it was set, and a test holds that.
- **The loop** boils `APPROACH_K`, an invented 5 K, below the colder place and condenses at the 311 K of every other cooler. `run` gives its four corners, flow, electricity and the heat for the water. `with` takes another distance. Water takes the stabilizer's head as far down as it can, propane the rest.
- **What it promises.** Cold and electricity are the heat that the water gets, to one part in 10⁹. The machine never needs less than Carnot's.
- **What it does not promise.** Two measured heat pumps are hit within 5 and 13 in 100, thirteen machines of a maker's list missed by 24: level 1. The refinery's machine is 45 times larger than any of them. Stages with a drum between them, cold given back to a feed, oil and leaks are not here. The books of `RECONTACT2` count heat and work together. The loop takes what they leave once the work of the machine and the pump before the drum is counted apart (RC-33.89).

| Refusal | Code | When |
|---|---|---|
| `GasError::OutsideDomain`, `ratio_of_pressures` | 106 | Below 2 or above 18 |
| `GasError::OutsideDomain`, `suction_pa` | 106 | Below 50 or above 750 kPa |
| `GasError::OutsideDomain`, `superheat_k` | 106 | Below zero, or no number |

`tests/cold.rs` holds the judgment as it was stamped, the loop's books and the refusals. `scripts/plant/cold_reference.py` calculates machines and loop without FORL.

    cargo test --locked -p forl-flowsheet --test cold -- --nocapture
    scripts/e2e/rc_33_cold.sh OUT [DAY [YEAR]]

## Pumps and their motors (RC-33.75)

`src/pumps.rs` has the power that a pump and its motor take from the wires. `crates/forl-archetype/src/site/pumps.rs` puts twenty-two of them beside the refinery from crude, eight at its two towers (RC-33.77).

- **The law.** The shaft's power is volume times rise in pressure over the pump's efficiency. That is the least efficiency at the best point that Regulation (EU) No 547/2012 allows a water pump, over flow, head and speed. The motor has the least that Regulation (EU) 2019/1781 asks of class IE3 with four poles. Neither is fitted.
- **Speed and stages.** `Pump::new` takes them as given. `Pump::choose` takes those with the best efficiency, from seven speeds and up to seven stages, among the pumps that the regulation covers. If none of them does it, the pump has seven stages, or the slowest speed and one stage, and `within` is false.
- **The summit.** The formula would fall again for the greatest flows. A pump beyond the summit keeps the summit's efficiency.
- **What it promises.** A greater pump of the same shape is never worse. The wires never give less than the liquid takes up. No stream of the refinery changes by a pump.
- **What it does not promise.** For 17 real pumps it misses the best efficiency by 6.6 points, the power on the meters of six groups by 37.9 in 100, and the listed power of 15 pumps designed for a refinery by 31.1: level 1. The five of those that move less than 140 m³/h come out 32 to 52 in 100 too low. It knows neither part load nor wear, thick oil, or the height of a unit.

| Refusal | Code | When |
|---|---|---|
| `PumpError::InvalidOperation` | 110 | A flow, density or pressure that is no number or not above zero, a pressure behind that is not above the one before, or no stage |
| `PumpError::TooLittleFlow` | 106 | So little flow for so much head that even the fastest pump with seven stages has a specific speed below 6 |
| `PumpError::NoEfficiency` | 106 | The formula leaves nothing |
| `PumpError::TooLittlePower` | 106 | Less than 0.12 kW at the shaft, where the regulation has no motor |

A pump without flow stands still, which is no refusal: `Lift::lifted` gives `None`.

`tests/pumps.rs` holds the stamped forecast, the law, the books and the refusals, `tests/unit_pumps.rs` the forecast for the refinery's design. `scripts/plant/pumps_reference.py` calculates the judges' pumps and those of every hour again, with the equations of IAPWS-IF97 written anew.

    cargo test --locked -p forl-flowsheet --test pumps -- --nocapture
    scripts/e2e/rc_33_pumps.sh OUT [DAY]
    cargo test --locked -p forl-flowsheet --test unit_pumps -- --nocapture
    scripts/e2e/rc_33_unit_pumps.sh OUT [DAY]

## A steam turbine between three mains (RC-33.73)

`src/steam_turbine.rs` has the law of a turbine's part and the hour of three steam mains. `crates/forl-archetype/src/site/own_gas.rs` puts one turbine with two taps and a condenser behind the refinery's boilers.

- **The law.** `Part::turns` is the line of Sun and Smith (2014) with the table's coefficients, in bar. The most that steam can give is its fall at constant entropy, `forl_thermo_bridge::water::Steam::falls_to`. A part that ends in a main takes the coefficients for back-pressure turbines, one that ends in a condenser those for condensing ones.
- **Beyond a part's greatest flow** the paper's line goes on, and so does `Part::turns`. In a refinery `turns_beside_a_valve` lets that steam pass around the part. It does no work and keeps its heat. The rule of the bead did not say this.
- **The mains.** `mains` takes the steam that is made, what units take in from each main, and each reboiler's heat and temperature. A reboiler gets the lowest main in which steam condenses `warmer_k` above it. All other steam goes on through the turbine. The hour is solved in turns until no flow moves by more than one part in 10^12.
- **What it promises.** Power and the heat of what leaves are the heat of what comes. Every kilogram is fed, condensed in a reboiler or sent to the condenser. A part gives no more than its ideal fall.
- **What it does not promise.** The law was held against four real machines and hit two. The other two gave half of what it says, and one share of the ideal power for all machines does better: level 1. The friction of the bearings counts as if it had cooled the steam. Pipes, start, stop and wear are not here. The condenser's size has its own section (RC-33.82).
- **Beside `forl_unitops::network::steam`.** That one routes water between headers in whole counts, for heats that the caller supplies, and has no steam table and no power. It serves the small examples of a boiler and a stripper. The refinery from crude does not use it.

| Refusal | Code | When |
|---|---|---|
| `GasError::OutsideDomain` | 106 | Wet steam before a turbine, no steam left for a part, a pressure behind it above the one before, a reboiler too hot for the boilers' steam, or a state outside FrankenSim's range |
| `GasError::NoConvergence` | 107 | An hour that does not settle in 100 turns |

`tests/steam_turbine.rs` holds the stamped forecast, the law, the books and the refusals. `scripts/plant/steam_turbine_reference.py` calculates the machines again and `own_gas_reference.py` the mains of every hour, with IAPWS-IF97 typed in again.

    cargo test --locked -p forl-flowsheet --test steam_turbine -- --nocapture
    scripts/e2e/rc_33_steam_turbine.sh OUT [DAY]

## The hydrotreater before the reformer (RC-33.72)

`src/naphtha_treater.rs` warms a naphtha with hydrogen, passes it through a bed, parts it in a drum and strips it. `crates/forl-archetype/src/site/naphtha_treater.rs` puts it behind the refinery from crude, on a copy of the dehexanizer's naphtha, and `crates/forl-archetype/src/site/own_gas.rs` gives both of its heaters a fire.

- **What it promises.** `Duty` holds every setting, none has a default. Elements leave to the last count and heat closes to 0 J. The stripper's trays are those of `light_column`, with the reflux by the feed's weight and a top product that may leave as vapor.
- **Its exchangers** are followed with `heaters::exchange_boiling`, whose steps are halved until a straight line fits within 0.002 K. A point for which FrankenSim's search finds no phase gives way to a neighbor. If no point inside 1.25 K has an answer, the heat runs straight between the two ends.
- **What it does not promise.** The bed removes nothing and warms by what it is told. No sulfur, no olefins, no compressor, no loss of pressure. Its charge heater held against two plants and its stripper's heater failed against both: level 1.

| Refusal | Code | When |
|---|---|---|
| `ModelError::InvalidOperation` | 902 | A bed or a heater that cools, no hydrogen, anything that is no positive number |
| `ModelError::OutsideRange` | 106 | An exchanger as warm as what warms it, bottoms colder than the feed they warm, a stripper's feed that has boiled more than rises, a drum in which the naphtha boils, a header with too little hydrogen |

`tests/naphtha_treater.rs` holds the books and the refusals, judges the stamped forecast, and compares the day's first hour with `scripts/plant/naphtha_treater_reference.py`, which starts from the day file's naphtha and shares no code with FORL.

    cargo test --locked -p forl-flowsheet --test naphtha_treater -- --nocapture
    scripts/e2e/rc_33_naphtha_treater.sh OUT [DAY]

## A refinery that starts from crude (RC-33.51)

`examples/crude_refinery.rs` puts the crude tower with a vacuum tower (RC-33.54), a coker (RC-33.57) and a cracker (RC-33.60) behind it, a drum, a dehexanizer and a mixer in front of the units of `examples/published_refinery.rs`. The units behind are the same code: `Site` says what a site
changes about them (the reformer's feed and share of catalyst, the hydrotreater's bed, what passes it, its range of sulfur and its hydrogen, and the amine trains), and `Site::published()` is the older refinery, whose
output has not changed by a byte. `Basis::with_oils` gives the network its heavy cuts, `Basis::with_more` further products that no loop meets, and `run_on` settles the loops for any feeds.

- **What it promises.** Every element of the whole site leaves to the last count, and the heat of all units adds up to what the products carry less what the feeds brought, to the joule. Sizes follow the
  plants' own space velocities.
- **The preheat train** (`crates/forl-archetype/src/site/preheat.rs`) works inside the heat of both towers. The network's books take in every product at 38 °C and know nothing of it. They know of the desalter in it only the water that stays in the crude. Diesel and kerosene warm other feeds behind it (RC-33.89, below).
- **What it does not promise.** Nothing has held the whole against a plant: level 1. The hydrotreater runs on an oil with less sulfur than its law was set on. `docs/twin.md` says what else is assumed.
- **What an hour can change.** `Hour` has a factor on the flow of the kerosene, of the diesel and of the tower's gas oil, and a run of the cracker. The default is the usual hour. What is not drawn of a side
  product goes to the vacuum tower with the residue, so less of it means more for the coker and the cracker. Reactors and circuits keep the sizes of the usual hour. One factor at a time, the refinery ran with
  kerosene from 0.80 to 1.10, diesel from 0.90 to 1.03 and gas oil from 0.80 to 1.00. `evidence/RC-34/settings.jsonl` has what each hour makes and the power that the turbine has left. At the next step
  outside, 1.12 for the kerosene, 0.85 and 1.06 for the diesel and 1.10 for the gas oil, the hydrotreater refuses. Together they go further: with the diesel at 0.95 the kerosene runs at 1.20. FORL has no price for that power.
- **What it refuses.** What its units refuse. With its plant's own range of sulfur the hydrotreater refuses this crude's diesel (106).

`tests/crude_refinery.rs` holds the books, the sizes and the refusals, and compares 581 numbers with `scripts/plant/crude_refinery_reference.py`, which solves the case again from the assay to the reformer's products.
Both take the heats of hydrogen, methane, ethane and propane from GRI-Mech 3.0. With NASA's records two of the limits are missed.

    cargo run --locked -p forl-flowsheet --example crude_refinery
    cargo test --locked -p forl-flowsheet --test crude_refinery -- --nocapture
    scripts/e2e/rc_33_crude_refinery.sh OUT

### On another crude (RC-33.84)

`crudes::blend(thousandths)` in `crates/forl-archetype/src/site/crudes.rs` is a mixture of Leona and Merey by weight, `site::basis_of(crude)` a basis that feeds it, and `site::suited(&basis, &built, aromatics)` sets the refinery that stands
for it. `run_in` then solves any hour.

- **What stands:** the reformer's and the hydrotreater's catalyst, the solvent's trains, every cut point, temperature and pressure of the plants but one.
- **What is set, once for a mixture:** all four inlets of the reformer go down by the same number of kelvin until its liquid holds the aromatics that are asked for, to 0.01 in 100. The month's settings do not
  change the naphtha, so the usual hour finds it for all.
- **`beside`:** the recycles are settled in whole micromoles and must repeat themselves exactly. Where they go round in a circle for ever, the reformer's splitter is moved by a millionth, up to three times,
  before the hour is refused (107). Of the 24 hours of Leona's day six need it, one of them twice.
- **It ends** where a law of a unit ends, and says which: the hydrotreater's oil over its catalyst first, then the density of the vacuum residue. Both are ends of
  what was measured for a law and say nothing of what a plant could do.

    cargo run --release --locked -p forl-flowsheet --example crude_choice -- 50
    cargo test --locked -p forl-flowsheet --test crude_choice -- --nocapture
    scripts/e2e/rc_33_crude_choice.sh OUT

### How thick its oils run (RC-33.85)

`site::runs(&basis, stream)` gives the viscosity of an oil from the two crude towers or their mixers at 60 and at 98.9 °C, each as `Between{least, most, middle}` in mm²/s, or nothing.

- **The parts:** the cuts carry what the crudes' page prints, and the residue is divided into three pieces whose index of viscosity follows the last two cuts, as sulfur does (`forl_assay::residue::divide`).
- **What nobody measured** counts twice, as thin as the measured cut below and as thick as the one above. Above everything measured that is 10^12 mm²/s, a chosen number. Molecules with nine carbon atoms and more count as thin as decane if it were as dense as water, those with up to eight as 0.3 mm²/s. A test holds that no liquid with a record is thinner, but for those with up to five carbon atoms, and up to six at 98.9 °C.
- **It says nothing** if an end lies more than 5 in 100 from the middle, or if more than 1 in 1,000 of the oil is of those thinnest molecules. Both numbers are chosen.
- Oils after a reaction (treated, cracked, coked) have none, because nobody measured one here.
- With any Merey in the crude the gas oils and the residue of the vacuum tower have none either, because her page measures nothing above 968 °F. The diesel keeps its number.

    cargo test --locked -p forl-flowsheet --test oil_viscosity --test crude_state
    scripts/e2e/rc_33_viscosity.sh OUT [DAY]

### Its boilers lose their fire (RC-33.86)

`examples/boiler_trip.rs` tells how the pressure of the 40 bar main falls, second by second, when the fire of the boilers goes out in the usual hour, while the cracker and the hydrogen plant's furnace go on making steam and every valve stays as it is.

- **The sizes are borrowed.** `borrowed(kg/s, size)` gives a boiler the water, volume and steel that a power station's has for each kilogram of steam at full load. Nobody printed them for this refinery. `SIZES`, half, one and double of it, are invented.
- **Feed water** follows the steam, so that the weight in the boilers stays.
- **The water in the drum** (RC-33.88). Then one of its boilers stands alone, and all of its fire goes out, or half. `borrowed_drum(kg/s)` gives it the power station's drum and tubes for each kilogram of steam. `sinks` tells the level every
  quarter of a second. Feed water follows the steam here too, so what sinks is the steam under the water.
- No byte of the refinery's day or year comes from it.

`examples/drum_runs.rs` runs a boiler with a drum through a record, as `boiler_runs` does without one, and tells the level. `scripts/plant/drum_level_reference.py --settings` prints what it reads.

`examples/boiler_runs.rs` runs a boiler through any record of fire, feed water and valve, and says how well both balances close. The records of the power station that judged the law may not be passed on, so the tests use 255 levels of them.

    cargo run --locked --release -p forl-flowsheet --example boiler_trip
    cargo test --locked -p forl-flowsheet --test boiler_moves
    scripts/e2e/rc_33_drum.sh OUT [RECORDS]

### Where its heat comes from, and where it ends (RC-33.89)

`crates/forl-archetype/src/site/border.rs` adds up everything that comes into the refinery from crude and everything that leaves it. Three modules beside it give the heat that used to be free.

- **`deaerator`** warms the boilers' water. The condensate of the turbine and of the reboilers and `MAKE_UP_K` fresh water meet steam from the low main until all of it boils. The steam follows from the first law, and the pump behind it warms the water by the last degree.
- **`warmth`** has four exchangers, `EXCHANGERS`, that stand alike in every hour. Heavy reformate, diesel and kerosene warm the feeds of two columns and the gas before the pressure-swing unit. A stream gives no more than its own cooler would take. Steam gives the rest, from the lowest main that is hot enough.
- **`coils`** superheats steam in the crude heater, and steam and natural gas in the hydrogen furnace. The crude heater burns more for it, the furnace raises less steam.
- **`APPROACH_K`**, 15 K, is the least between the two sides of each of them. It is invented.
- **What `border` promises.** Each line comes from its own streams or its own law and none from what the others leave over. In 24 hours both sides differ by at most 3.2 × 10⁻⁸ of what burns, 1 × 10⁻⁷ is allowed. Where heat still comes from nowhere or is lost, a line `named` says so and how much: two records of steam, warmer air for two units, and the warmth of the fuel.
- **What it does not promise.** A closed balance proves that every heat has a giver and a taker, and not that the amount is right. With both ends wrong alike it stays closed. `docs/twin.md` lists what holds each duty.
- **Two coolers are units of the network now,** `LIGHTCOOLER` and `HEAVYCOOLER`, behind the splitter. The products `light reformate` and `heavy reformate` are their outlets, at 38 °C. `SPLITTER`'s own streams are as hot as they were.

| Refusal | Code | When |
|---|---|---|
| `GasError::OutsideDomain`, the steam of the deaerator | 106 | The condensate brings so much heat that no steam is needed |
| `GasError::OutsideDomain`, a coil's distance | 106 | The gas is less than 15 K hotter than what it warms, at one end of a coil or of the crude's last tubes |

`tests/site_balance.rs` holds the balance of the usual hour, a kilowatt planted in each group of its lines, both ends of each transfer, the deaerator over random waters and the exchangers. `scripts/plant/site_balance_reference.py` works out every line, the exchangers, six reboilers and four condensers from a day file without FORL.

    cargo test --locked -p forl-flowsheet --test site_balance -- --nocapture
    scripts/e2e/rc_33_site_balance.sh OUT [DAY]
### An amine plant that moves (RC-33.90)

`examples/amine_moves.rs` runs `forl_unitops::amine::moving::Plant` with the sizes of the CO2 plant beside the refinery at Mongstad. It is not a unit of this refinery, and no byte of the refinery's day or year comes from it.

- Without an argument it tells what the plant does when its gas, its reboiler's heat, its solvent or all three fall by a fifth.
- With `tests` it runs the ten settings at rest and the three tests of the plant's record, in the format of `tests/fixtures/plant/amine_moves_forecast.tsv`.
- **Level 2.** The forecast failed five of the six judgments that the plant could decide (docs/twin.md, section 6). A scene must not show the plant's timing as realistic.

    cargo run --locked --release -p forl-flowsheet --example amine_moves
    scripts/e2e/rc_33_amine_moves.sh OUT

### Its state over a day, for a 3D scene (RC-33.62)

`examples/crude_state.rs` prints 24 hours of that refinery in the format of `plant_state`, version 1. `crates/forl-archetype/src/state/rows.rs` writes the rows of both files, and
`crates/forl-archetype/src/state/tower.rs` the trays of this one and of `crude_tower_state`. The head of the example describes the three new header keys, `run`, `oil` and `unknown`.

- **What changes from hour to hour:** a fifth of a percent less diesel from the crude tower each hour, which is invented, and the cracker, which follows one of 24 dated runs of a real plant in each hour. The runs lie 7 to
  56 days apart, so their pace is invented too. `run_in` solves an hour with reactors that stand already, and `usual_size` says how large they are.
  Both gas recycles and the hydrotreater's make-up follow the hour's oil at the plants' ratios (RC-33.84).
- **The train and both heaters** stand in the inner layer. `heat_passed` is what an exchanger takes from its hot stream and gives to the crude. `heat_kept` of `TOWER/residue` is the heat above 38 °C that the residue
  takes along to the vacuum tower's heater, while the refinery's books charge it to the crude tower.
- **Fires.** The eleven heaters, the boilers and the burner under the sulfur plant's tail gas have `gross_heat`, `stack_loss`, `wall_loss`, `stack_temperature`, `air` and `flue_gas.*` beside their `heat`, and the share of the
  refinery's own gas that they burn. They are units of the refinery's layer too (`TOWERFIRE` and the others), in whole counts and joules. `SULFUR` is the burner together with the plant before it (RC-60): its `heat` is what steam gives before the beds, less what goes into steam and through the burner's walls. `REFORMER/exchanger` takes heat from the reformer's
  outlet and gives it to the feed, so `REFORMER/heater.1` gives only the rest, and `REFSEP/cooler` finds that much less to take. The refinery's books, `REFORMER` and `REFSEP` with their `heat`, do not know the exchanger.
- **Givers of heat (RC-33.89).** `DEAERATOR`, `WARMTH/GIVER-to-TAKER`, `TOWER/steam-coil`, `TOWER/last-tubes` and `FURNACE/feed-coil` have the heat that they pass and the temperatures of both sides. `TOWER/heater`'s `heat` is the crude's
  part alone, the steam's comes on top. `BORDER/in.…`, `BORDER/out.…` and `BORDER/named.…` are the lines of the site's balance, counted from the elements, so most of them are below zero.
- **Two layers.** The refinery's streams have an `enthalpy` in whole joules, in which its books close. The streams inside the two towers have a `heat_content` in J above the liquids at 0 °C. Never add one to the other.
- **`table:FILE/COLUMN`** is a source like `figure:`. The header names the row for each hour.
- **It refuses** what an hour of the refinery refuses, with the hour's number, and prints nothing then.

    cargo test --locked -p forl-flowsheet --test crude_state
    scripts/e2e/rc_33_crude_day.sh OUT

## Ninety days of that refinery (RC-33.6)

`examples/plant_ninety_days.rs` lets three things change slowly. The hydrotreater's catalyst ages in the refinery itself: each day the example finds
the inlet temperature that keeps the diesel's sulfur, with the bed alone, and every seventh day it solves the whole refinery with that bed. Two
exchangers of a real crude unit foul beside it, at the inlets that their plant recorded, and a pair of coke drums fills and cools. It prints one line
for each day, unit and state, and stops at the first balance that does not close. The argument `2` halves every step.

    scripts/e2e/rc_33_slow_state.sh OUT

## The state of that refinery, for a 3D scene (RC-33.7)

`examples/plant_state.rs` runs the same refinery for 24 hours, with a fifth of a percent less diesel in each, and prints every
stream, unit and place inside a unit as one row of text. The head of the example describes the format, version 1. A change that
breaks a reader needs a new version.

- **Amounts and joules are the ledger's own**, printed without rounding, so a reader can add them up exactly.
- **Every row names its source**: a model, a row of `figures.tsv`, or `invented`. A model's row has its level from
  `docs/twin.md`.
- **An empty value was not computed.** Nothing is filled in.
- **Every hour is a steady state of its own**, solved from nothing. The hours can run in any order.

A place inside the reformer comes from the whole train up to that place. A bed cannot be run by itself, since its rates go by
the oil that entered the first one.

    cargo test --locked -p forl-flowsheet --test plant_state
    scripts/e2e/rc_33_state.sh OUT

## A whole refinery's year as one network (RC-33.29)

`examples/whole_site.rs` closes the block diagram that Taranto's refinery drew for 2005 and writes it in the same format, with one step that
lasts a year. The head of the example describes the keys that are new. `examples/whole_site/network.rs` holds the search.

- **Whole numbers.** Flows count half tonnes, so every balance is exact. A line without a printed number carries at least nothing.
- **The search is not trusted.** It hands a price for every box to `forl_opt::check`, which proves the smallest misfit and each end of each
  range in exact fractions. The example stops if a proof fails.
- **Misfits are lines too**, open at one end. No line is added to hide one.
- **`mass_flow` is a mean of balanced networks**, so it balances itself. Where a line is marked `range` it is one flow of many that fit.
- **No composition**, and therefore no balance of elements or heat.

    cargo test --locked -p forl-flowsheet --test whole_site -- --nocapture
    scripts/e2e/rc_33_whole_site.sh OUT

## Physical hydrogen-to-product campaigns

The `hydrogen_product_campaign` example composes actual hydrogen dispatch,
two hydrotreater kernels, two explicit oil/gas separators, `FlowsheetSequence`
and `TankFarm::blend`. The existing `hydrogen_dispatch` example exposes a
borrowed `with_prepared_case` composer callback; its original three-unit
single-step path remains available. The campaign selects the five-unit path.
Supplied phase routes retain H2/H2S/N2 on gas outlets while cooling oil to its
common 300 K zero-enthalpy datum before material-only tank admission.

For each interval, a staged sequence advances the physical graph and a staged
farm receives both actual oil products. Both receipts must succeed before those
stages become the accepted physical history. The subsequent optional blend is
a separate physical transaction: an off-specification result retains the
already produced oil in intermediate tanks while preserving all pre-blend tank
stocks and generations. No past production is rolled back to erase a quality
failure. The full destination stock participates in the exact sulfur check.

The four-interval outage schedule changes only actual supply feeds, preserving
the pinned graph and kernel context. Its intervals are one, one, two and one
hour; amounts are supplied interval totals and are never multiplied by duration.
The declared 15,000 ppm synthetic sulfur limit yields pass/pass/refuse/pass.
The third proposed blend contains 144 g sulfur in 8.547 kg and is refused.
Recovery plus a real 1.4 kg draw from existing clean stock gives 176 g sulfur in
12.781 kg and passes. No clean material is generated by the quality checker.

Seven composed regressions independently check these stock/quality outcomes,
the full external C/H/S/N boundary including opening clean stock and separated
gas, retained production after a refused blend, physical corrective draws,
nonuniform intervals, repeatable receipts and context/chronology refusal.
The cumulative physical energy witness is 7,560 J inlet, -84,860 J outlet,
-92,420 J net heat including separator cooling, zero work and zero residual.
Gross reactor heating remains separately reported as 6,769,300 J. The campaign
receipt binds the sequence history, both oil-receipt identities, blend request,
accepted or prospective quality result, and complete tank state.

This is a pure synthetic physical composer. It does not implement the world
event queue, infer rates, solve general tank thermal dynamics, issue a product
certificate or grant release authority. Source/API, Rust syntax and independent
integer witnesses are checked. They run in the whole suite
(`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-flowsheet --test network_hydrogen_product_campaign
    cargo run --locked -p forl-flowsheet --example hydrogen_product_campaign -- 15000

## Hydrogen allocation coupled to two reactors (BD-117.1 partial)

The `hydrogen_dispatch` example routes two real, supplied gas inventories through
`HydrogenHeaderKernel` to two `HydrotreaterKernel` instances. The common header
mixes admitted sources before serving the configured priority; source pressure,
delivered gas purity and actual H2 scarcity determine the gas that each reactor
receives. Low-pressure source material exits unchanged, and surplus gas remains
an explicit plant product. A failed delivery leaves oil sulfur in the affected
reactor rather than fabricating conversion or hydrogen.

The two actual reactor heat duties share a `UtilityCapacity` passport. The graph
publishes no result above that limit even when either duty separately fits.
Default synthetic inputs independently give 1,000,000 µmol H2 and 50,000 µmol N2
to each reactor, 500,000 µmol sulfur removed per reactor, 838,270 J heat per unit,
and 1,676,540 J total heating. These quantities are integrated over the same
accounting interval; the capacities are not rates. Both oil feeds, the two gas
feeds, two reactor effluents, surplus and unused-source outlets participate in
the actual plant balance.

Eight integration regressions cover the default physical calculation, supply
loss and priority reversal, pressure rejection, purity rejection, a hydrogen
outage, exact shared-heat boundaries, arbitrary finite-grain supply, independent
external C/H/S/N accounting and receipt repeatability. The diagnostic header
evaluation uses the same inputs/card as the graph and is returned only after
the graph's own evaluation and audits succeed. The synthetic fixture is not a
calibrated refinery; pressure propagation, compression and optimized header
allocation remain outside its scope. Header allocation policy is documented in
the unitops contract.

Source/API review, independent physical calculations and Rust syntax checks are
complete. They run in the whole suite (`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-flowsheet --test network_hydrogen_dispatch
    cargo run --locked -p forl-flowsheet --example hydrogen_dispatch

## Final-stack physical emissions composition (BD-121)

The `emissions` example first runs the existing fuel-utility network and its
independent material and energy audits. It then declares the exact five-product
boundary: heater flue and flare exhaust to air, hydrogen product, heated oil
and unused makeup to non-air destinations. A changed product roster refuses.
Only the two actual final-air inventories enter `PhysicalEmissions`; no
internal fuel, tail gas, intermediate products or nominal carbon factor enters
the sum. The PSA tail gas branches physically, so no single final owner is
fabricated for that unsplit upstream stream.

The emissions crate is a dev dependency used by this composition and its
regressions. The two K4 library crates have no production dependency on one
another. The projection is bound to the actual graph, timestamp, material
layout, weight contents, route disposition and final inventory digests.
Each source has exact records for CO2, CO, CH4, SO2 and H2S and an explicit
inventory of all other atoms, including unburned ethane in this fixture.

The fixture declares its supplied amounts over one complete synthetic hour.
`Case::interval` binds the physical projection to that hour and the actual
converged flowsheet receipt. `Case::period` requires complete interval coverage;
the CSV retains its existing fields and quantities, now read from the complete
period. Stderr includes the interval bounds and both interval and period
receipts. Missing time, a boundary cutting through the physical step, or a
repeated step refuses instead of publishing a complete-period total.

Eight integration regressions cover independent nominal amounts and masses,
non-air/internal exclusion, two separate oxygen shortages, exact C/S identities,
half-open windows, complete interval coverage, actual execution-receipt binding
and repeatability. Nominal derived expectations are
91.17064 g CO2 at the two exhausts together and 0.06272 g SO2 at the flare.
These synthetic expectations do not qualify emission factors, legal methods,
biogenic splits, CEMS observations or compliance.

Rust formatting/parsing and source/API review are complete. They run in the
whole suite (`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-emissions --test bd_121
    cargo test --locked -p forl-flowsheet --test network_emissions
    cargo run --locked -p forl-flowsheet --example emissions -- 3000000 1000000


This is a provisional development slice of BD-120, using the BD-111/BD-119
kernel interface in forl-unitops. It composes existing material models into a
refinery network and verifies each accepted accounting interval. It does not
close these beads or advance a phase gate.

## Graph and physical ownership

A GraphSpec declares a site identity, its closure-card reference, one enthalpy
reference, pinned unit specifications, links, feed ports and product ports.
Every inlet and outlet has exactly one owner. A fan-out needs an explicit
splitter; a fan-in needs separate mixer/header inlets. Declared sinks are also
material boundary ports. Missing, repeated, invalid and unaccounted ports refuse
graph construction or execution.

Unit specifications pin card identity, rung and counts of inlets, outlets,
holdups and sinks. The executor checks the complete specification before and
after evaluation. An unannounced change refuses 106. An explicit
replace_kernel operation can repin a compatible card without changing the
structural graph digest. This operation is not rung admission; the caller must
provide that authority separately.

A node may carry a hard maximum for gross inlet mass, in femtograms over the
same accounting interval as the input inventories. Exceeding it returns 111.
A caller may supply that absolute interval limit or add an explicit
`FeedCapacityRate` evaluated at the actual interval endpoints. These limits do
not substitute for service-specific sulfur, hydrogen, pressure or heat-duty
constraints inside the unit cards.

## Atomic physical interval sequences (BD-120 partial; §25.3)

`FlowsheetSequence` advances one pinned graph through a contiguous physical
history. Its constructor takes an explicit initial time, physical checkpoint
and nonnegative lifetime cumulative energy-residual budget. It validates the
initial holdup roster, declared tear guesses, material and energy references,
and refuses extensive energy on empty material. Graph, rung, component-layout
and complete atomic-weight identities are fixed for the sequence. Kernel/card
identities remain pinned unless an explicit compatible boundary transition is
accepted; actual feed inventories and enthalpies may vary at every interval.

`advance(graph, end, StepContext { step: start, ... }, kernels)` requires
`start == previous_end` and `end > start`. Gaps, overlaps, duplicate settlement,
backwards time and changed context refuse before any kernel work. Inputs,
outputs and heat/work are supplied amounts already integrated over `[start,
end)`; elapsed time never multiplies them. Only separately declared graph
capacity rates are integrated over these bounds. The API is a pure
deterministic executor, not an event queue, continuous-dynamics model or trusted
`WorldRunner`.

Each interval calls the existing exactly audited flowsheet execution against
the accepted opening checkpoint. Only its converged physical output is added
to the history. Checked i128 totals include all external input/product/sink
element inventories, ash and boundary energy, plus actual heat and work.
Physical holdups telescope from the initial stock to the latest closing stock;
numerical tear guesses and rejected recycle passes add no inventory or physical
consumption. Independent cumulative element, ash and first-law equations are
checked before publication. An interval ending at a period close is settled
once, including when no later interval is executed.

The lifetime numerical budget sums each accepted interval's absolute unit
energy residuals. Opposite signs across units or intervals cannot cancel that
budget, and giving a fresh per-step `PlantEnergyBudget` cannot reset it.
Exceeding the cumulative allowance refuses 103. Failed kernel execution,
convergence, utility limits, arithmetic or cumulative audits preserve the entire
prior sequence: time, state, totals and history digest. Work already consumed
remains charged to the caller's meter.

The immutable history chain binds interval bounds, prior history, the exact
native step receipt, opening/closing checkpoints and cumulative quantities.
The initial receipt also binds the lifetime budget. `SequenceStep` returns the
actual `FlowsheetResult` and cumulative totals. Cloning the sequence is an exact
checkpoint/fork, not durable storage, external transaction authorization or a
global deduplication service.

`transition_kernels(current_graph, replacement_graph, KernelTransition)` accepts
an explicit caller-admitted operating change at the current settled boundary.
The request must match the exact sequence history and old kernel digest; the
current graph must match the accepted graph and kernel pins. The replacement
must retain the graph's physical topology and envelopes, closure definition,
energy reference, port counts, rung and numerical tolerances. Only changed
kernel specifications are recorded, in canonical unit order, and the transition
chains its decision identity into the existing history.

A transition changes no physical state, time, accepted-interval count,
cumulative material/energy total or lifetime budget. Recycle guesses remain
numerical checkpoints and are reconverged by the next interval as usual.
Ordinary advance continues to refuse an unannounced kernel change; a stale
transition also refuses after a same-boundary operating-mode cycle. This API
does not authorize a model, perform a rung promotion, or provide an event/seat
scheduler. A different topology, capacity policy or reference remains outside
this operation.

Fourteen focused regression cases cover unequal intervals and holdup telescoping,
chronology, atomic failures, cumulative error cancellation, real recycle trials,
explicit sinks, totals beyond i64 and genuine i128 overflow, repeatable receipt
chains, context changes, invalid initial checkpoints, preserved holdup through an
explicit change, lifetime-budget spending across changes, same-boundary replay,
and incompatible control changes. Source/API, Rust syntax and independent integer
witnesses are checked. They run in the whole suite
(`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-flowsheet --test bd_120_sequence

## Recycles, holdups and work

Links may be declared as tears. Removing the tears must leave a DAG; canonical
UnitId order breaks scheduling ties. FlowsheetGraph::new requires callers to
declare a sufficient tear set. FlowsheetGraph::with_automatic_tears preserves
those explicit cuts and selects any additional cuts by an iterative depth-first
walk in canonical unit/port order. It cuts back edges, including self-loops,
across every connected component, then performs the full graph validation.
This is a deterministic valid tear set, not a minimum-cut or convergence-speed
claim. The returned TearSelection distinguishes explicit and automatic links;
both enter the normal graph identity. tear_outlets exposes the complete set
of outlet keys for the caller's initial guesses.

Each pass evaluates this DAG from the previous pass's tear guesses. The solver
is a bounded sequential-modular fixed point, with no extrapolation or hidden
relaxation. Automatic graph construction does not relax exact convergence,
independent physical audits, work budgets or the immutable-checkpoint contract.

Every tear must reach exact ProcessStream equality, including all material
accounts, molecular carries, traces and signed integer-joule enthalpy. A float
norm alone is insufficient. Failure to converge in the declared pass allowance
returns 107. Initial guesses are numerical warm starts and are not additional
physical inventory. At convergence the actual outlet equals the inlet used for
that same pass.

A kernel whose model refuses what lies outside its range can refuse a guess on the way although it accepts the
answer. `run_interval_stepping_back` then takes the middle between the refused guess and the last one that every unit
accepted, at most as many times in the run as the caller allows; `run_interval` allows none. The kernel's own refusal is
returned when it refuses the opening guess, when the allowance is used up, or when nothing lies between the two guesses.
The answer must still repeat itself exactly, and the receipt counts the steps back.

Close to the answer the guesses are whole numbers, and they can go round in a circle of a few micromoles without ever repeating the
last one. The same function notices a guess that comes back, with two remembered guesses. It then goes on from beyond the circle, as far
as an earlier guess lay before it, so that the loop comes in from the other side. If that circles too, it goes halfway back, then four
times as far beyond, and so on by turns. Each such step uses up one of the allowed ones. Two answers a few micromoles apart can both
repeat themselves exactly; which one a run finds depends on where it began, and the same run always finds the same. A circle that no step
leaves ends in 107. Two hours of the day in RC-33.62 needed this.

`FlowsheetSequence::advance` runs every interval that way, so the world that settles one interval after the other has the same way out.
Each step back uses up a pass, and `max_passes` bounds both. Its first guess is what came back in the interval before. A recycle is an amount
over an interval, so if the lengths differ the guess is what would have come back at the same rate. Two intervals of the same length hand it on
as it is.

There are intervals without an answer. A reactor makes whole molecules, so a few micromoles of hydrogen more can give as many less, and no
amount repeats itself. Such an interval refuses (107), unless the recycle ends in a unit that holds material and may hold a trace more or
less, `network::recycle_drum::RecycleDrum`. After each pass the loop asks the units behind the recycles that did not repeat themselves
whether they can send the guess that the pass began with (`UnitKernel::evaluate_sending`). If all of them can, the pass is the answer. What
was left between the guess and what came back is then in the closing holdups, where the unit's own audit and the site's closure count it.
`FlowsheetReceipt::held` names these units, and the digest binds them: whoever replays the interval has to ask them the same question. A loop
with such a unit ends as soon as the difference is within the unit's allowance, so it can end some passes earlier.

Opening holdups stay fixed throughout all trial passes. Closing holdups are
published only after convergence and all audits succeed. The input checkpoint
is immutable, including on budget, capacity, kernel or audit failure. There is
no product/slack column into which a recycle mismatch can disappear.

Every kernel evaluation charges one WorkUnit before execution; every trial
counts. WorkMeter budget/cancellation failures return immediately. Kernels must
independently bound their internal work and be pure functions of their pinned
data, inputs and opening holdups. The interface's shared receiver alone cannot
prove purity or stop an unbounded custom callback.

## What can stop the plant (BD-111, partial)

`FlowsheetResult::limits` lists every limit of an accepted step with the least room first: what each unit told of itself,
the least and the most feed that the graph allows a unit, and the capacities of shared services, each with its passport.
`limits::nearest_first` orders the lists of several flowsheets. The receipt's digest does not bind the list a second time,
because it binds the graph's limits and every unit's material.

## Independent accounting

Each evaluation is checked by forl-balance's audit_unit_step. The supplied
molecular model must explain species and trace changes through its admitted
reaction evidence; the default model permits transfers only. Material and
energy legs have matching positional cardinality.

The accepted plant is checked again using:

- the complete external material boundary, declared sinks and holdup changes;
- all unit molecular/energy receipts and exact internal material links;
- audit_plant_energy with an independently supplied numerical budget, exact
  internal enthalpy agreement, and explicit boundary ownership;
- signed plant residual and cumulative absolute unit residual, so opposite
  errors cannot cancel;
- one enthalpy reference (924 on mismatch), with stored internal energy kept
  distinct from flow enthalpy;
- zero extensive energy on physically empty streams and holdups.

No physics constants, state equation, formation table or model accuracy band
are inferred by the graph. Internally consistent but physically false card
data still need independent qualification. Nonselective L0 splitters partition
complete enthalpy; selective or phase-changing models must supply characterized
outlet enthalpies and their signed heat/work terms.

The receipt binds graph structure, card/rung pins, simulation time, pass count
and allowance, unit audits, split receipts, site material closure, plant energy
closure and initial/accepted tear guesses. Generation is conservatively labelled
OneHost; no cross-ISA execution qualification or plant-throughput benchmark is
claimed. Input ordering does not change canonical graph scheduling or receipts.

Native kernel errors remain in RunError::Kernel.source.
refusal_code_with forwards their code without changing the native error type.

## Characterized thermal unit adapters

forl-unitops::network::thermal exposes reusable PT and PH flash kernels.
Both return liquid then vapor ports using the existing exact material flash
and the actual outlet inventories' characterized caloric evaluations.

The PT mode imposes temperature and pressure, computes the required signed
utility duty from those physical outlet energies and the actual inlet, and
refuses duty outside explicit interval limits. The PH mode imposes pressure
and signed heat duty, forms its target from the actual inlet plus that duty,
and runs the existing bounded pressure-enthalpy inversion. Its prescribed duty
never changes to absorb a solver residual; the unit card and independent plant
budget must both admit that residual. Zero duty is an adiabatic PH flash.

Each derived kernel card binds the actual property coefficients and domains,
atomic-weight table, phase and trace routing, operating settings, solver
allowances and utility limits. The material layout and energy reference are
checked on use. The models retain their existing validity domains; explicit
bypass routing is not an equilibrium model for a supercritical gas.

MapError adapts different kernels' native errors to one flowsheet error enum
while forwarding their physical specification and molecular model unchanged.
This allows reacting kernels to keep independent reaction replay when composed
with nonreactive headers or separators.

## Reacting hydrogen recycle adapter

network::hydrotreater::HydrotreaterKernel connects the existing HDS material
reactor to this graph. Inlet 0 must match its characterized oil inventory and
refractory-sulfur subaccounts. Inlet 1 may vary across recycle passes but accepts
only its explicit defined-gas roster, with no oil or traces. It re-admits the
unchanged oil subaccounts after mixing; it never invents refractory data.

The adapter derives inlet hydrogen partial pressure from actual molecular
amounts, including signed nanomole carries, and declared total gas pressure
under an ideal-gas assumption. The executed reaction extents accompany its
complete effluent. The independent molecular audit replays the same admitted
reaction columns under the derived energy/card identity. evaluate_with_report
also exposes the remaining refractory subaccounts for explicit downstream use.

The caloric package evaluates declared gases as vapor and the remaining
effluent as liquid at the prescribed reactor temperature. The adapter computes
and bounds signed isothermal duty using those outlet energies and the actual
inlet energies. This fixed-composition caloric approximation does not establish
composition-sensitive formation data or qualified reaction heats. Gas
dissolution and compression remain outside this adapter.

The default operation explicitly limits conversion to the actual available
hydrogen stock. Requested and executed cut extents, supply status and sulfur
shortfall remain distinct in the report; the independent molecular audit uses
the executed extents. Exactly absent H2 has a domain-checked no-reaction branch
at zero partial pressure, without extrapolating the fitted kinetics. Positive
partial pressures outside the fitted domain still refuse 106. Callers needing
the original strict native reaction refusal can select RequireKineticConversion
through new_with_hydrogen_policy. The policy enters the operation-card identity.
Source-capacity limits and heat-duty limits still bind independently.

## Characterized amine contact adapter

network::amine::AmineKernel accepts gas and an actual loaded lean-solvent feed,
then returns sweet gas and rich solvent as separate physical ports. Its
finite-stage transfer model permits both absorption and desorption. H2S and
CO2 compete for one exact rational loading ceiling, and actual output species
determine both loadings and outlet mole fractions. The model's evaluated
temperature/pressure, equilibrium law, capacity, stages, rosters, atomic weights
and caloric data are bound into the derived kernel identity. A thermal operating
point different from the characterized equilibrium point refuses 106.

The adapter's independent molecular model is Transfer: acid moves between real
inventories without a fictitious reaction, disappearance or extra stock. Actual
gas/liquid caloric outputs determine bounded signed duty; direct calls reject
wrong enthalpy references and energy on empty material. The whole-micromole
transfer grain preserves existing signed nanomole carries.

Native and graph fixtures encode independent absorption/desorption balances, the
shared capacity and its relief, operation identity, exact references and planted
missing-rich-solvent acid. Their synthetic latent-energy witness is 50 mol H2S
transferring between phases at a 100 kJ/kg offset, yielding opposite 170 kJ
duties for absorption and stripping. This is characterized accounting, not an
inferred heat of chemical absorption or a regenerator model. They run in the
whole suite (`scripts/e2e/rc_01_main_builds.sh`).

## Reacting hydrogen integration fixture

hydrogen_recycle connects the actual header, HDS, PT separator and exact splitter
adapters, optionally adding amine contact between separator vapor and purge.
Oil enters the reactor separately from makeup and recycled gas. Purge, actual
makeup H2 and active amine circulation are configurable. Both graph variants
use automatic tear selection and zero initial streams at the returned tear
outlets. H2S and inert N2 affect the actual H2 mole fraction and HDS kinetics;
the physical supply policy bounds execution when the available hydrogen is
insufficient. The separator is explicitly routed (oil liquid; gases vapor),
with all phase enthalpies evaluated at its characterized temperature.

The optional amine feed contains actual MEA and 0.01 mol H2S per mol amine.
Its rich solvent is an external product, and a zero-gas startup pass preserves
that lean inventory under the no-contact branch. The fixed 350 K, 5 MPa card
has three theoretical stages, linear equilibrium slope 0.001 and maximum total
acid loading 0.45. All of those values are synthetic fixture inputs. No solvent
regeneration, steam, reagent speciation or chemical absorption heat is inferred.

For the fixture's two-H2-per-S reaction and exact accepted recycle, the external
purge must carry fresh H2 minus twice the executed sulfur-removal extent and
all fresh N2. Purged H2S plus rich-solvent H2S, less the actual lean-solvent H2S
input, equals that extent. MEA leaves entirely in rich solvent. Oil retains its
original carbon, gains two H atoms per sulfur atom removed, and loses exactly
that sulfur. At zero H2, conversion is zero while loaded solvent can still
desorb acid into the gas. The scarcity witness with 100% purge and 100,000 umol
fresh H2 has exactly 50,000 umol supported sulfur removal. Integration
regressions encode these identities, solvent/purge effects, missing-convergence
and invalid-feed refusals, and repeatable complete receipts.

A separate real two-PH-unit integration regression leaves 1 J of numerical
residual in each unit while preserving each prescribed 1 J heat duty. Unit
bands of 3 J do not permit a zero plant allowance: the independent signed and
cumulative budgets must both admit the resulting 2 J.

Both integration cases use synthetic characterization. Their expected arithmetic
and sources were reviewed; no native execution or physical qualification is
claimed. On an authorized worker:

    cargo test --locked -p forl-unitops --test bd_114 --test network_hydrotreater --test bd_117_amine --test network_amine
    cargo test --locked -p forl-flowsheet
    cargo run --locked -p forl-flowsheet --example hydrogen_recycle -- 50 512 4000000 8000000

## Hydrogen production and treatment integration fixture

hydrogen_production connects SmrKernel, a water knockout, PsaKernel,
HydrotreaterKernel and an oil/gas separator in one five-unit, once-through graph.
The external inputs are methane plus steam and a fixed characterized oil charge.
The four external products are condensed water, PSA tailgas, treated oil and HDS
offgas. There is no off-ledger hydrogen source, implicit compressor or recycle.
All process adapters share one explicit caloric reference; the independent plant
audit admits zero signed or cumulative integer-joule residual.

The mixed methane/steam feed is vapor at 700 K. The reformer operates at its
requested temperature and 2.5 MPa; the knockout cools to 350 K with prescribed
water-liquid/gas-vapor routing. PSA returns product at 2.5 MPa and tailgas at
0.1 MPa, both at 350 K. HDS operates at 600 K and 2.5 MPa; its final separator
cools to 350 K with prescribed oil-liquid/gas-vapor routing. These pressure
settings never imply compression work. Each unit evaluates the actual outlet
inventories and bounds its signed duty against the actual inlet enthalpies.

The fixture's nominal reformer constants are derived backwards from FX-EDR-20:
one mole CH4 plus three moles water gives extents 0.7 mole SMR and 0.3 mole WGS.
The resulting inventory is 0.3 mole CH4, 2 moles water, 0.4 mole CO, 0.3 mole CO2
and 2.4 moles H2, within the declared integer-projection residual tolerance.
These are expected fixture values, not measured or executed results.

Controls expose methane quantity, requested PSA purity and reformer temperature.
Lower methane supply can make actual recovered hydrogen limit the HDS extent.
Tighter requested purity reduces impurity slip but also reduces hydrogen recovery;
the regression fixture verifies the resulting sulfur-removal tradeoff. Changing
temperature changes the coupled equilibrium, hydrogen supply and absorbed duty.
Zero methane produces zero hydrogen and leaves the oil sulfur unchanged without
evaluating HDS kinetics at an invalid zero partial pressure.

Six integration regressions replay the molecular identities and independently sum
external C/H/O/S boundaries, check zero plant energy residual, exercise those
controls and zero feed, and compare complete repeated receipts. The data remain
synthetic: the fixture does not qualify equilibrium constants, PSA recovery,
reaction heats, nonideal phase behavior, furnace efficiency, steam-generation
costs or emissions. Source review is complete. They run in the whole suite
(`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-unitops --test smr --test network_smr --test psa --test network_psa
    cargo test --locked -p forl-flowsheet --test network_hydrogen_production
    cargo run --locked -p forl-flowsheet --example hydrogen_production -- 250000 99 1100

## Sulfur recovery and incineration integration fixture

sulfur_recovery connects two real air mixers, an oxygen-limited furnace,
ClausKernel and an incinerator. ClausKernel contains three characterized stages
and exact sulfur condensation. The external inputs are an actual H2S/CO2/NH3/
water acid-gas inventory and two separately declared O2/N2 air inventories.
Recovered liquid sulfur and the final stack are the two external products.
The furnace has no implicit air or fuel source; every unit's required signed
heat is computed from actual total-enthalpy ports on one bound reference.

The nominal synthetic feed contains 6,000,000 umol H2S, 600,000 umol CO2,
120,000 umol NH3 and 300,000 umol water. At 1600 K, real furnace oxygen first
destroys ammonia and then oxidizes 2,000,000 umol H2S, leaving H2S/SO2 = 2.
The supplied 0.65/0.70/0.70 stage coefficients give extents 1,300,000/490,000/
147,000 umol and 5,811,000 umol recovered S. With enough incinerator oxygen,
the remaining 189,000 umol sulfur leaves as SO2. These are analytically derived
fixture expectations; their native numerical execution has not been measured.

Furnace air trim changes the actual H2S/SO2 ratio and the converter limits.
Lower converter activity reduces recovery. Incinerator oxygen shortage leaves
real unoxidized sulfur in the stack, and the current integer reaction grain
also leaves explicit residual material for arbitrary carried or odd H2S stocks.
The external sulfur identity always includes both SO2 and unoxidized species.
Below the declared ammonia-destruction threshold, the furnace retains NH3;
the downstream incinerator acts on that actual remaining inventory.

The caloric fixture independently expects inlet enthalpy -504,398 J, recovered
sulfur enthalpy 19,525 J, stack enthalpy 768,965 J and net required heat
1,292,888 J. Both the signed and cumulative plant residual allowances are zero.
Seven integration regressions check those independent energy and C/H/O/N/S
identities, operating responses, grain, zero feed, capacity and repeated full
receipts. Synthetic coefficients, complete sulfur draws and prescribed outlet
temperatures do not establish flame temperature, residence-time destruction,
sulfur phase equilibrium, NOx, TGTU recycle or permit compliance.

On an authorized RCH worker or DSR build host:

    cargo test --locked -p forl-unitops --test oxidation --test sru --test network_sulfur
    cargo test --locked -p forl-flowsheet --test network_sulfur_recovery
    cargo run --locked -p forl-flowsheet --example sulfur_recovery -- 3090000 9000000 1 1600

## Integrated PSA, fuel dispatch, process heating and flare fixture

As a picture of a refinery's fuel this fixture is superseded since RC-33.70: the refinery from crude burns the gas that its own units make. It stays for the
books of what that refinery does not have: a flare, relief gas and bought gas.

fuel_utilities connects five real units: PsaKernel, FuelGasKernel,
FiredHeaterKernel, an L0 relief Mixer and CombustionKernel. The four
characterized adapters use L1 card identities. The graph has no tears and
evaluates once within a five-unit work budget. Its six external feeds are
PSA feed gas, available methane makeup, process liquid, burner air, relief
gas and separately supplied flare air. Every outlet has one explicit use:

| Unit outlet | Destination |
|---|---|
| PSA 0 | External hydrogen product |
| PSA 1 | Fuel header primary inlet |
| Header 0 | Heater fuel inlet |
| Header 1 | Relief mixer primary inlet |
| Header 2 | External unused makeup |
| Relief mixer 0 | Flare fuel inlet |
| Heater 0 | External heated process liquid |
| Heater 1 | External cooled burner exhaust |
| Flare 0 | External cooled flare exhaust |

The nominal PSA receives 4 mol H2, 1 mol CH4, 0.5 mol CO, 0.5 mol CO2 and
0.1 mol N2 at 2.5 MPa. The supplied 99% purity target recovers 3 mol H2 and
one percent of each impurity into product. Its actual tail gas contains
1,189,800 J of synthetic lower heating value. A 951,840 J header request draws
80% of that actual inventory and no makeup. The remainder mixes with real
relief stock containing CH4, C2H6, H2 and H2S before entering the flare.

Heating values use the same reference as the caloric formation set but guide
dispatch only. The heater derives release from actual fuel and air enthalpy
minus actual cooled flue enthalpy, then limits process heat by the request,
75% recovery, absorption capacity and the process temperature domain. It
leaves the process material unchanged and rejects unused heat explicitly.
The nominal 5 mol C10H22 process stream has heat capacity 1420 J/K and
receives 284,000 J, giving 500 K. Removing PSA feed and supplying only
100,000 umol methane limits process heat to 60,000 J. With nominal fuel but
only 500,000 umol burner oxygen, actual ordered combustion supplies 174,000 J.

The flare's supplied 98% conversion target is bounded by actual oxygen.
Nominal sulfur outputs are 980 umol SO2 and 20 umol unburned H2S. Zero flare
oxygen retains the full actual relief H2S and unburned fuel. Hydrogen product,
unused makeup, heated process liquid and both exhausts constitute all five
external products; internal fuel transfers are not additional boundary inputs.

Independently derived nominal external enthalpies are -220,000 J inlet and
-1,199,931 J outlet, with -979,931 J net heat into the plant. Signed and
cumulative energy residual allowances are zero. The PSA permits only +/-1 J
of explicitly reported duty for independent port rounding. The flare permits
no positive duty. At fine grain, an exactly apportioned fuel enthalpy can
differ from its separately rounded fixed-state exhaust enthalpy: a regression
with 1% PSA feed, no makeup or burner oxygen and a 640 J fuel request requires
one unavailable joule and refuses. No heat is silently supplied to force a
declared exhaust state.

Eight integration regressions cover independent external C/H/O/N/S and
energy identities, PSA purity/recovery, supply and oxygen scarcity, actual
makeup use, temperature limits, relief routing, signed carries, that refusal,
invalid controls and complete receipt repeatability. All known answers are
arithmetic expectations, not executed results. The fixture remains synthetic:
cooled vapor exhausts are prescribed at 300 K; compressor work, ignition,
flame temperature, burner stability, steam/IF97, boiler performance and
emissions-compliance passports are outside its scope.

Source/API review and Rust formatting/parsing are complete. On an authorized
RCH worker or DSR build host, compile and execute:

    cargo test --locked -p forl-unitops --test combustion --test fuel_gas --test network_utilities --test network_fired_heater
    cargo test --locked -p forl-flowsheet --test network_fuel_utilities
    cargo run --locked -p forl-flowsheet --example fuel_utilities -- 99 100 1000000 3000000 284000 951840 1000000 100

## Integrated sour-water and tail-gas treatment fixture

sulfur_treatment defaults to 13 actual graph units: SwsKernel, furnace air Mixer,
OxidationKernel, ClausKernel, hydrogen Mixer, TgtuKernel, a prescribed water
knockout, solvent makeup Mixer, AmineKernel, AmineRegeneratorKernel,
ExactSplitter, incinerator air Mixer and the final OxidationKernel.
All four mixers and the nonselective splitter use L0 card identities;
the characterized process adapters use L1 identities.
Selecting a positive acid-return percentage adds an L0 wet-acid ExactSplitter
and L0 furnace-feed Mixer, making 15 units and two explicit tears. At zero
return, the original graph, operating defaults and product ports are retained.

Seven real external feeds supply sour water, SWS steam, furnace air, hydrogen,
fresh MEA/water, regeneration steam and incinerator air. There are six complete
product boundaries:

| Unit outlet | External product |
|---|---|
| SWS 0 | Stripped wastewater, including residual H2S and NH3 |
| Claus 1 | Recovered elemental sulfur |
| Water knockout 0 | Quench water |
| Regenerator 1, or acid splitter 1 when enabled | Exported fraction of recovered wet acid gas |
| Solvent splitter 1 | Solvent purge, including its residual acid |
| Incinerator 0 | Actual stack inventory |

The lean-solvent splitter returns outlet 0 to the solvent makeup mixer's inlet
1 through one explicit tear. Its exact half split gives the recycle side the
tie-breaking grain. The initial tear is physically empty, and the solver must
reach exact material, carry and integer-joule equality within the declared
pass budget. Initial guesses add no external inventory. Half purge plus
200,000 umol fresh MEA independently gives 400,000 umol MEA circulation at the
nominal fixed point.

With acid return enabled, regenerator outlet 1 feeds the new splitter. Its
outlet 0 returns through the second tear to acid-mixer inlet 1; SWS acid gas
feeds inlet 0. The mixed actual acid/water inventory then enters the existing
furnace-air mixer. Splitter outlet 1 remains the external wet-acid export.
Both tears start physically empty and must equal the actual returned material,
carries and integer-joule enthalpy at the accepted fixed point. The wet return
includes regeneration steam; that water exits through the downstream quench.
A 100% return leaves an exactly empty external export with zero enthalpy.
Neither the recovered acid before its split nor the returned leg is counted
again as an external product or additional feed.

Controls expose actual H2, regeneration steam, fresh MEA and SWS steam amounts,
the bounded pass allowance, acid return from 0 through 100%, and independently
supplied furnace O2 with its associated actual N2 air inventory. Scarcity changes
material inventories: zero SWS steam retains contaminants in wastewater;
insufficient H2 retains sulfur
species at the TGTU outlet; insufficient solvent or regeneration steam increases
acid slip. No target setting creates extra hydrogen, stripping steam, solvent
or furnace air. Acid return can reach the SRU capacity or fail to converge
within the pass budget; those cases refuse without publishing a trial.

The nominal synthetic 6,000,000 umol H2S feed yields independently expected
external sulfur amounts of 5,811,000 umol elemental S, 176,000 umol recovered
wet-acid H2S, 2,000 umol purge H2S and 11,000 umol stack SO2. The TGTU consumes
189,000 umol hydrogen. These are the default export-only case. The optional
return changes the actual furnace feed and converter ratios; at unchanged air
it raises elemental recovery while also increasing stack sulfur. Independent
integer-grain expectations at otherwise nominal controls are:

| Acid returned | Actual furnace O2 (umol) | Elemental S (umol) | Exported acid H2S (umol) | Total stack S (umol) |
|---|---:|---:|---:|---:|
| 0% | 3,090,000 | 5,811,000 | 176,000 | 11,000 |
| 50% | 3,090,000 | 5,883,636 | 88,000 | 26,364 |
| 100% | 3,090,000 | 5,914,914 | 0 | 83,086 |
| 100% | 3,178,000 | 5,981,457 | 0 | 16,543 |

Each case also exports 2,000 umol H2S in solvent purge, accounting for exactly
6,000,000 umol feed sulfur. The last case supplies 88,000 umol additional real
O2 for the 176,000 umol returned H2S. Primitive oxidation grain leaves 1 umol
O2 in the furnace output. Its stack contains 16,542 umol SO2 and 1 umol residual
H2S because the incinerator's admitted reaction consumes H2S in pairs. Nothing
silently trims the air or rounds away that inventory. These are arithmetic
expectations, not executed model results.

In the default export-only case, the supplied caloric fixture independently
gives external inlet enthalpy -11,006,901 J, outlet enthalpy -10,743,587 J and
net required heat 263,314 J.
The graph admits zero signed and cumulative plant energy residual. Thirteen
regressions independently sum external C/H/O/N/S and solvent inventories and
actual boundary energy, then exercise reagent scarcity/absence, signed carries,
invalid controls, bounded nonconvergence and deterministic complete receipts.
The added cases verify partial/full wet return, exact equality of both tears,
actual furnace-air response, water drainage with zero stripped acid, and an
SRU capacity refusal caused by the returned load.

All conversion, equilibrium and caloric coefficients are supplied synthetic
fixture inputs. The water knockout explicitly routes water to liquid and
other components to vapor; it does not calculate nonideal phase equilibrium.
The absorber treats H2S only. Regeneration uses actual direct stripping steam
that exits in the wet-acid product, not an inferred indirect reboiler or
condensate loop. The fixture does not qualify reaction heats, amine degradation,
steam-generation costs, NOx chemistry or permit compliance. Its stderr reports
lane=synthetic and gate_eligible=false.

Source/API review, independent arithmetic and Rust formatting/parsing are
complete. They run in the whole suite (`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-unitops --test tgtu --test network_sulfur --test bd_117_sws --test amine_regenerator --test network_stripping
    cargo test --locked -p forl-flowsheet --test network_sulfur_treatment
    cargo run --locked -p forl-flowsheet --example sulfur_treatment -- 300000 1000000 200000 6000000 256
    cargo run --locked -p forl-flowsheet --example sulfur_treatment -- 300000 1000000 200000 6000000 256 100 3178000

## Existing CDU integration fixture

The recycle_cdu example wraps the existing forl-unitops CutCard in FnKernel,
links it to a Mixer, and returns its residue through one declared tear. Every
other CDU outlet is an explicit product boundary, including zero-flow draws.
The example's two invented species use one fixed-state synthetic caloric law:
2 and 3 J per whole micromole. The numeric coefficients and material layout
are bound into the same enthalpy-reference digest used for every stream.

Starting from zero recycle, the independently calculated exact fixed point
takes 45 passes. Recycle contains 2,500 and 39,998 micromoles of the two species;
external products contain exactly the original 10,000 micromoles of each.
The external boundary carries 50,000 J in and out. This demonstrates component
selectivity and coupled material/energy recycle accounting; it does not
establish real formation enthalpies, phase changes or caloric accuracy.

Three integration tests use that same runnable fixture: its independently known
fixed point, refusal 107 for an insufficient pass allowance, and complete
receipt repeatability. They run in the whole suite
(`scripts/e2e/rc_01_main_builds.sh`).

On an authorized RCH worker or DSR build host:

    cargo run --locked -p forl-flowsheet --example recycle_cdu -- 128

## Explicit envelope transitions on a running sequence

`FlowsheetSequence::transition_envelopes` changes physical feed maxima,
stable-feed floors, shared-service capacities and exact rate declarations at the
accepted time. Requests pin the expected sequence, current graph and an explicit
decision. The current graph/kernel pins must match; replacement site, reference,
closure card, unit roster, complete kernel specs, connections and external port
rosters must be identical. No-op or unannounced structural/model changes refuse.

The native receipt retains both graph identities and canonical before/after
`EnvelopeSnapshot` declarations. It chains the unchanged process state, accepted
interval count, time, cumulative material/energy totals and lifetime residual
budget. Only the graph pin and decision history advance. Normal intervals remain
strict about the new graph; a later failed interval does not restore old limits.
An explicit zero capacity models a hard stop, and restoring capacity requires
another pinned transition. The API itself grants no repair or limit-relaxation
authority and changes no kernel physics.

Source regressions exercise utility outage/recovery, changed static feed maxima
and floors, fixed-anchor rates, stale decisions and context/structure refusal.
They run in the whole suite (`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-flowsheet --test envelope_transition

## Development coverage and remaining scope

The graph regression fixtures cover exact recycles with species carries and
contaminants, repeatable warm starts, fixed holdups, insertion-order independence,
missing/duplicate ports and inputs, unbroken cycles, native refusal relay,
capacity limits, card pinning, and planted material or energy defects.

The automatic-tear regressions cover overlapping cycles, disconnected
self-loops, explicit cuts, acyclic parallel paths, insertion-order independence,
invalid ports, a 4,096-unit loop and an actual audited recycle with the same
complete receipt as its manually cut graph. These regressions have been
source-reviewed; execution still requires an authorized worker.

The unit-family L0 yield/delta-base catalogue, accelerated nonlinear solvers,
calibrated offsite service constraints, complete
ConstraintPassports, card registry admission and a full refinery-year reference
case remain separate work. Existing pure kernels can be wrapped through
FnKernel; reacting adapters implement UnitKernel::molecular_model with their
actual extents.

Run the focused Rust suites only on a configured RCH worker or DSR build host,
consistent with repository policy:

    cargo test --locked -p forl-balance --test bd_120_energy
    cargo test --locked -p forl-unitops --test bd_119_network
    cargo test --locked -p forl-flowsheet

The implementation session performed source reviews and Rust parsing where the
workspace remained available. Native compilation and test execution were not
available because no authorized remote worker was configured; these tests are
regression coverage to run, not claimed passing evidence.

## Mandatory physical interval edges

`FlowsheetGraph::next_interval_boundary` asks each pinned native kernel for its
first mandatory physical edge after the supplied simulation instant. It checks
the complete kernel roster and exact `KernelSpec` pins before querying any unit,
charges one work unit per queried kernel, and returns the earliest edge only
after every query succeeds. Missing, extra or replaced kernels refuse. An edge
at or before the cursor gives `RunError::NonFutureBoundary`; it cannot stall a
runner or silently disappear from the requested interval. A work stop preserves
the charges already made and returns no partial minimum.

`UnitKernel` supplies a default of no declared physical edge. Clocked kernels
must expose their actual transition law, retain their own crossed-edge checks,
and bind that law and its parameters into their existing card. `MapError`
forwards the query. The native batch accumulator exposes its cycle edges with
widened signed-clock arithmetic, including negative anchors and the final
representable edge. It returns `None` when no future edge fits the clock domain.

This query does not evaluate material, divide an integrated feed, change a
holdup or certify an approximation between transitions. The caller chooses the
minimum of the returned edge, its clocks, queued events and requested horizon,
then integrates the actual shorter interval. It is the exact event-timing
substrate of plan §25.5, not full goal-oriented error estimation or scored
event-zoom qualification.

Regression sources cover multiple units, complete pin validation, rejected
partial minima, exhaustion, `MapError`, shifted cycles and the full signed time
domain. They run in the whole suite (`scripts/e2e/rc_01_main_builds.sh`):

    cargo test --locked -p forl-flowsheet --test interval_boundaries

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "flowsheet", paths = ["src/audit.rs", "src/boundary.rs", "src/envelope.rs", "src/limits.rs", "src/rate.rs", "src/rate_envelopes.rs", "src/run.rs", "src/sequence.rs", "src/sequence/**/*.rs", "src/settlement.rs", "src/tears.rs", "src/utilities.rs"], forbid_imports = ["campaign", "slate"] },
  { name = "air-cooler", paths = ["src/air_cooler.rs"], forbid_imports = ["flowsheet", "hydrogen-plant", "campaign", "slate"] },
  { name = "carbon-numbers", paths = ["src/carbon_numbers.rs"], forbid_imports = ["flowsheet", "hydrogen-plant", "campaign", "slate"] },
  { name = "chiller", paths = ["src/chiller.rs"], forbid_imports = ["flowsheet", "hydrogen-plant", "campaign", "slate"] },
  { name = "coker", paths = ["src/coker.rs", "src/coker/**/*.rs"], forbid_imports = ["flowsheet", "hydrogen-plant", "campaign", "slate"] },
  { name = "cracker", paths = ["src/cracker.rs", "src/cracker/**/*.rs"], forbid_imports = ["flowsheet", "hydrogen-plant", "campaign", "slate"] },
  { name = "crude-tower", paths = ["src/crude_tower.rs"], forbid_imports = ["flowsheet", "hydrogen-plant", "campaign", "slate"] },
  { name = "condenser", paths = ["src/condenser.rs"], forbid_imports = ["flowsheet", "hydrogen-plant", "campaign", "slate"] },
  { name = "exhaust-boiler", paths = ["src/exhaust_boiler.rs"], forbid_imports = ["flowsheet", "hydrogen-plant", "campaign", "slate"] },
  { name = "light-column", paths = ["src/light_column.rs", "src/light_column/**/*.rs"], forbid_imports = ["flowsheet", "hydrogen-plant", "campaign", "slate"] },
  { name = "staged", paths = ["src/staged.rs", "src/mixing.rs"], forbid_imports = ["flowsheet", "hydrogen-plant", "campaign", "slate"] },
  { name = "gas-plant", paths = ["src/gas_plant.rs", "src/gas_plant/**/*.rs"], forbid_imports = ["flowsheet", "hydrogen-plant", "campaign", "slate"] },
  { name = "oils", paths = ["src/oils.rs"], forbid_imports = ["flowsheet", "hydrogen-plant", "campaign", "slate"] },
  { name = "drum", paths = ["src/drum.rs", "src/drum/**/*.rs"], forbid_imports = ["flowsheet", "hydrogen-plant", "campaign", "slate"] },
  { name = "gas-turbine", paths = ["src/gas_turbine.rs"], forbid_imports = ["flowsheet", "hydrogen-plant", "campaign", "slate"] },
  { name = "cooling-tower", paths = ["src/cooling_tower.rs"], forbid_imports = ["flowsheet", "hydrogen-plant", "campaign", "slate"] },
  { name = "train", paths = ["src/train.rs"], forbid_imports = ["flowsheet", "hydrogen-plant", "campaign", "slate"] },
  { name = "width", paths = ["src/width.rs"], forbid_imports = ["flowsheet", "hydrogen-plant", "campaign", "slate"] },
  { name = "yields", paths = ["src/yields.rs"], forbid_imports = ["flowsheet", "hydrogen-plant", "campaign", "slate"] },
  { name = "heaters", paths = ["src/heaters.rs"], forbid_imports = ["flowsheet", "hydrogen-plant", "campaign", "slate"] },
  { name = "hydrogen-plant", paths = ["src/hydrogen_plant.rs"], forbid_imports = ["flowsheet", "campaign", "slate"] },
  { name = "own-gas", paths = ["src/own_gas.rs"], forbid_imports = ["flowsheet", "campaign", "slate"] },
  { name = "naphtha-treater", paths = ["src/naphtha_treater.rs"], forbid_imports = ["flowsheet", "campaign", "slate"] },
  { name = "steam-turbine", paths = ["src/steam_turbine.rs"], forbid_imports = ["flowsheet", "campaign", "slate"] },
  { name = "gas-machines", paths = ["src/gas_machines.rs"], forbid_imports = ["flowsheet", "hydrogen-plant", "campaign", "slate"] },
  { name = "pumps", paths = ["src/pumps.rs"], forbid_imports = ["flowsheet", "hydrogen-plant", "campaign", "slate"] },
  { name = "fans", paths = ["src/fans.rs"], forbid_imports = ["flowsheet", "hydrogen-plant", "campaign", "slate"] },
  { name = "draught", paths = ["src/draught.rs"], forbid_imports = ["flowsheet", "hydrogen-plant", "campaign", "slate"] },
  { name = "campaign", paths = ["src/hydroprocessing.rs", "src/hydroprocessing/**/*.rs"], forbid_imports = ["slate"] },
  { name = "slate", paths = ["src/slate.rs", "src/slate/**/*.rs"] },
]
```
