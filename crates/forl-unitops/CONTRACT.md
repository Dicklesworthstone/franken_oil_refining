# forl-unitops

The first material kernel implements the VDU wash-zone carryover step in §16.6 (BD-112.2).
A caller supplies exact rational entrainment weights for characterized wash rates in kg/h.
The card requires entrainment to decrease or stay constant with increasing wash.
Each execution selects an exact card point and transfers every represented material account
from flash-zone residue into heavy vacuum gas oil, using the balance apportioner and stream mixer.
The result includes both inventories, the selected point and the apportionment receipts.
An uncharacterized rate, including operation below the minimum wash, returns `OutsideCard` (106).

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

Determining volatility and FI from temperatures and pumparound duties, fitting the
wash-law correlation, CCR subaccounts, thermal dynamics and qualification of the
unit cards remain open.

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
