# RC-45: what a month sends up its chimneys

The months were played by commit `84a6af407b4246a05a2804a29aa62419741fccf9`, a draft of the landed one, `ef4c6b0b2a02a80e93b99dc8b1f68901bcdd7256`, which ran the tests. What differs between the two stands in `evidence/RC-39/landed.txt`. x86-64 Linux, 128 threads shared with other work, release build. `lane=synthetic gate_eligible=false`.

| Criterion | Where it is shown |
|---|---|
| Each chimney and their sum, with and without a sealed catalyst | `air.jsonl`, `sealed_air.jsonl` |
| An interval that is missing is refused, standing hours count as nothing | `test_refinery_month.txt`: `a_month_tells_every_chimney_and_every_hour` |
| No chimney is forgotten | `what_nobody_burned_and_what_burned_leave_by_the_chimneys_alone`, and the last line of `second.txt` for all eight settings |
| Every atom of carbon | `a_month_tells_every_chimney_and_every_hour`: equal to the last nanomole |
| A second program | `second.py`, `second.txt`: 20 months, all 14 chimneys and the sum, farthest apart 0.0 parts in a million beyond what printing rounds |
| Contract, bridge plan, CHANGELOG | in the commit named above |

## The numbers

Per hour that the refinery ran, over 20 planned months without a sealed catalyst (14306 hours):

| Chimney | Kind of source | CO2, t/h | SO2, kg/h |
|---|---|---|---|
| `refinery/CRACKER-1` | fcc-regenerator | 38.54 | 308.996 |
| `refinery/BOILERS-1` | stationary-combustion | 25.82 | 3.052 |
| `refinery/TOWERFIRE-1` | stationary-combustion | 15.44 | 1.826 |
| `refinery/FURNACE-1` | smr-process | 7.14 | 0.005 |
| `refinery/COKERFIRE-1` | stationary-combustion | 6.82 | 0.807 |
| `refinery/CRACKERFIRE-1` | stationary-combustion | 6.08 | 0.718 |
| `refinery/VACUUMFIRE-1` | stationary-combustion | 3.92 | 0.463 |
| `refinery/REFORMERFIRE2-1` | stationary-combustion | 1.53 | 0.181 |
| `refinery/TREATERFIRE-1` | stationary-combustion | 1.50 | 0.177 |
| `refinery/REFORMERFIRE1-1` | stationary-combustion | 1.46 | 0.172 |
| `refinery/STRIPPERFIRE-1` | stationary-combustion | 1.35 | 0.160 |
| `refinery/NAPHTHAFIRE-1` | stationary-combustion | 0.93 | 0.109 |
| `refinery/REFORMERFIRE3-1` | stationary-combustion | 0.86 | 0.102 |
| `refinery/REFORMERFIRE4-1` | stationary-combustion | 0.57 | 0.067 |
| all | | 111.95 | 316.8 |

A month gives off 72,544 to 80,604 t of carbon dioxide, 175.61 kg for a ton of crude, and 205 to 228 t of sulfur dioxide.

`second.py` shares no code with FORL and does not know the chimneys' names. It reads the molecules of each settled hour, calls a stream that leaves with free oxygen or sulfur dioxide a chimney, and adds up the hours
that a month ran. Its atomic weights are typed in again from the published table.

An independent reader found no chimney missing and none counted twice. The reader did find that the test looked for free oxygen and sulfur dioxide only and in the usual hour only, so that a vent of carbon dioxide alone
would have passed it, and that two streams do carry some: the hydrogen for sale and the acid gas. That is about 3.5 t in a month, less than one part in ten thousand. The test looks for it now, the contract
names it, and the last line of `second.txt` tells it for the setting with the most of it.

## What the tons do not say

- **They are no measurement.** They follow from the model's fires, coke and balances, at level 1. No plant has checked the total.
- **They are not all that a refinery gives off.** This one has no sulfur plant: about 2 t of sulfur an hour leave as hydrogen sulfide in the acid gas, which nobody burns here. Flares, leaks, tanks and nitrogen oxides are
  not in it either, nor the power that comes from outside, nor what the products give off when somebody burns them.
- **They are no report under any rule.** No reporting method was followed, and BD-121 stays open.
