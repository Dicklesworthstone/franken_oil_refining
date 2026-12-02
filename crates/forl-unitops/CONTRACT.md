# forl-unitops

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

The fouling module binds the declared Ebert–Panchal, Panchal or Polley form and its exponents to
a card digest. Timestamp intervals advance resistance at held conditions with projection onto the
clean-reference floor. Cleaning and bundle replacement apply explicit state transitions.

The response module implements a first-order lag with dead time for scalar setpoints on the
simulation clock. The checkpoint includes the active response segment and pending commands.
Process-specific calibration and validation against operating data remain open.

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

The scarcity regressions cover multiple cuts, refractory bounds, signed-carry
boundaries, deterministic ties, zero hydrogen, strict compatibility, operation
identity and independent material/energy audits. Source review and Rust syntax
parsing succeeded; compilation and execution remain pending on an authorized
RCH worker or DSR build host. This is a provisional BD-114/BD-117.1 integration
slice, without qualified reaction heats, complete hydroprocessing chemistry or
closure of the full beads.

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
independent molecular and energy audits, and card identity. Native execution
remains pending on an authorized RCH worker or DSR build host:

    cargo test --locked -p forl-unitops --test psa --test network_psa

This is a provisional BD-117.1 implementation slice with supplied characterization;
it does not qualify a PSA model or close the hydrogen-chain bead.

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
