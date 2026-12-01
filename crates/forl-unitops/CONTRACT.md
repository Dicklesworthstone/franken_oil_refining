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

Card fitting, evaluation of the exponential correlation to obtain those weights, CCR subaccounts,
FI fractionation, dynamic fouling and qualification of unit cards remain open.
