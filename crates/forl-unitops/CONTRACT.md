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
