# What an hour costs on generated plants, and two models of it

Commit `90e4d4466ee96440a05cbd194e88cde36647bc67`, aarch64-apple-darwin, release build, one core, load average 7.2. 52 plants took 0.2 minutes. Units are
given as L0 + L1. Each cost is the mean of 240 hours, none left out.

The rate of a plant with the 180 components, 60 tanks and 6 L1 units of G-SP-03a hangs on two things that the gate leaves open:

| Units at L0 | Cuts that a unit behind the separator sees | Measured, µs per hour | Refinery-years per core-hour |
|---|---|---|---|
| 14, an assumption | a third | 2,860 | **144** |
| 31, as in the composed hour of section 13.9 of the plan: 12 process units and 25 blends | a third | 4,684 | **88** |
| 14 | all | 6,373 | **64** |

These are rates of synthetic plants. What they lack: recycles, reactors and columns at L1 (the L1 units are drums at a fixed temperature), a
solver over the whole plant, utilities, observations, events, deliveries and liftings in the timed hours, the books of a period, forks, claims,
and a store for the records. Each further unit has one inlet and two outlets, and one of the L0 units is a gas buffer that costs next to nothing.
What makes them dearer than need be: every cut holds five elements, or seven and ash; each further unit fills a tank of its own every hour; and
the units behind naphtha and diesel see about 60 cuts, where the loop basis has 30.

The models are fitted to 30 designed plants with 30 to 120 components, 3 to 10 units at L0, 0 to 4 at L1, 15 to 45 tanks and months 1 to 12. The
intervals are 90%, from 16 random plants of that region (seed 20261226) that no fit has seen. For a larger plant an interval is only a check.

## An hour

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.124. The interval is a factor of 1.222 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 2,204 | 1,804 to 2,694 | 4,684 | **no** | 153 to 228 | 87.7 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 2,380 | 1,948 to 2,909 | 4,583 | **no** | 141 to 211 | 89.7 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 1,661 | 1,359 to 2,030 | 2,155 | **no** | 202 to 302 | 190.7 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 2,041 | 1,670 to 2,494 | 2,860 | **no** | 165 to 246 | 143.7 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 1,955 | 1,599 to 2,389 | 2,856 | **no** | 172 to 257 | 143.9 |

**Rejected for plants larger than its region: 5 of 5 lie outside.**

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.149. The interval is a factor of 1.106 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 4,266 | 3,856 to 4,720 | 4,684 | yes | 87 to 107 | 87.7 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 4,375 | 3,954 to 4,840 | 4,583 | yes | 85 to 104 | 89.7 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 2,123 | 1,919 to 2,349 | 2,155 | yes | 175 to 214 | 190.7 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 2,880 | 2,603 to 3,187 | 2,860 | yes | 129 to 158 | 143.7 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 2,880 | 2,603 to 3,187 | 2,856 | yes | 129 to 158 | 143.9 |

All 5 larger plants lie inside.

## A checkpoint, saved and brought back once

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.081. The interval is a factor of 1.205 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 13.5 | 11.2 to 16.3 | 16.0 | yes |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 13.8 | 11.5 to 16.7 | 18.9 | **no** |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 12.9 | 10.7 to 15.5 | 14.0 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 13.9 | 11.5 to 16.7 | 16.0 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 13.2 | 10.9 to 15.8 | 15.9 | **no** |

**Rejected for plants larger than its region: 2 of 5 lie outside.**

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.162. The interval is a factor of 1.100 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 13.7 | 12.5 to 15.1 | 16.0 | **no** |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 16.4 | 14.9 to 18.0 | 18.9 | **no** |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 14.1 | 12.8 to 15.5 | 14.0 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 15.0 | 13.6 to 16.5 | 16.0 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 15.0 | 13.6 to 16.5 | 15.9 | yes |

**Rejected for plants larger than its region: 2 of 5 lie outside.**

## Both together

An hour after which one checkpoint is saved and brought back, from the two sums of work. The bounds are the sums of the two intervals' bounds.
The checkpoint's sum is rejected above. At the checkpoint's share of the time that hardly matters.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Checkpoint's share | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 4,280 | 3,868 to 4,735 | 4,700 | yes | 0.34% | 87 to 106 | 87.4 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 4,391 | 3,969 to 4,858 | 4,602 | yes | 0.41% | 85 to 104 | 89.3 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 2,137 | 1,932 to 2,365 | 2,169 | yes | 0.65% | 174 to 213 | 189.4 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 2,895 | 2,617 to 3,203 | 2,876 | yes | 0.56% | 128 to 157 | 142.9 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 2,895 | 2,617 to 3,203 | 2,872 | yes | 0.55% | 128 to 157 | 143.1 |

## Where the time goes

Mean of 24 hours. Each unit is timed inside the hour. The other parts are done once more on the same stocks and must give the same digests.

| Cause | 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 180 components, 31 + 6 units, 60 tanks, month 1 | 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 150 components, 12 + 5 units, 52 tanks, month 6 | 220 components, 18 + 8 units, 75 tanks, month 9 |
|---|---|---|---|---|---|
| receipts into tanks | 20.7% | 24.6% | 20.6% | 20.2% | 21.2% |
| units DRUM | 20.7% | 12.9% | 20.7% | 19.1% | 22.1% |
| receipts of the units' splits | 18.3% | 20.5% | 18.3% | 17.6% | 19.2% |
| digests of the units' streams | 8.5% | 9.9% | 8.5% | 8.2% | 8.7% |
| units SPLIT | 7.5% | 12.3% | 7.7% | 7.3% | 8.4% |
| audits of the units | 4.5% | 5.0% | 4.5% | 4.9% | 4.2% |
| draws from tanks | 3.4% | 2.2% | 3.5% | 4.0% | 2.7% |
| balance of the whole site | 3.2% | 2.0% | 3.3% | 3.5% | 2.9% |
| records of the hour | 2.9% | 2.0% | 2.9% | 3.3% | 2.3% |
| units CUT | 2.7% | 1.7% | 2.7% | 3.1% | 2.1% |
| units HCU | 2.7% | 1.7% | 2.7% | 3.1% | 2.2% |
| balance of the process | 0.4% | 0.4% | 0.4% | 0.5% | 0.4% |
| heat of the charges | 0.3% | 0.2% | 0.3% | 0.3% | 0.2% |
| elements of the units' streams | 0.3% | 0.3% | 0.3% | 0.3% | 0.3% |
| units BUFFER | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% |
| without a name | 3.8% | 4.2% | 3.7% | 4.4% | 3.1% |
| **named** | **96.2%** of 2,759 µs | **95.8%** of 4,384 µs | **96.3%** of 2,766 µs | **95.6%** of 2,028 µs | **96.9%** of 4,262 µs |
