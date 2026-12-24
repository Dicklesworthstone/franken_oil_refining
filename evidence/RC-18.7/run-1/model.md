# What an hour costs on generated plants, and two models of it

Commit `90e4d4466ee96440a05cbd194e88cde36647bc67`, aarch64-apple-darwin, release build, one core, load average 8.9. 52 plants took 0.2 minutes. Units are
given as L0 + L1. Each cost is the mean of 240 hours, none left out.

The rate of a plant with the 180 components, 60 tanks and 6 L1 units of G-SP-03a hangs on two things that the gate leaves open:

| Units at L0 | Cuts that a unit behind the separator sees | Measured, µs per hour | Refinery-years per core-hour |
|---|---|---|---|
| 14, an assumption | a third | 2,860 | **144** |
| 31, as in the composed hour of section 13.9 of the plan: 12 process units and 25 blends | a third | 4,569 | **90** |
| 14 | all | 6,162 | **67** |

These are rates of synthetic plants. What they lack: recycles, reactors and columns at L1 (the L1 units are drums at a fixed temperature), a
solver over the whole plant, utilities, observations, events, deliveries and liftings in the timed hours, the books of a period, forks, claims,
and a store for the records. Each further unit has one inlet and two outlets, and one of the L0 units is a gas buffer that costs next to nothing.
What makes them dearer than need be: every cut holds five elements, or seven and ash; each further unit fills a tank of its own every hour; and
the units behind naphtha and diesel see about 60 cuts, where the loop basis has 30.

The models are fitted to 30 designed plants with 30 to 120 components, 3 to 10 units at L0, 0 to 4 at L1, 15 to 45 tanks and months 1 to 12. The
intervals are 90%, from 16 random plants of that region (seed 20261226) that no fit has seen. For a larger plant an interval is only a check.

## An hour

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.121. The interval is a factor of 1.080 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 2,784 | 2,578 to 3,007 | 4,569 | **no** | 137 to 159 | 89.9 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 2,893 | 2,678 to 3,124 | 4,479 | **no** | 132 to 153 | 91.8 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 1,783 | 1,651 to 1,925 | 2,106 | **no** | 213 to 249 | 195.1 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 2,214 | 2,050 to 2,391 | 2,860 | **no** | 172 to 200 | 143.7 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 2,211 | 2,047 to 2,388 | 2,853 | **no** | 172 to 201 | 144.1 |

**Rejected for plants larger than its region: 5 of 5 lie outside.**

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.019. The interval is a factor of 1.016 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 4,472 | 4,400 to 4,545 | 4,569 | **no** | 90 to 93 | 89.9 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 4,302 | 4,233 to 4,372 | 4,479 | **no** | 94 to 97 | 91.8 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 2,073 | 2,040 to 2,107 | 2,106 | yes | 195 to 201 | 195.1 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 2,819 | 2,773 to 2,865 | 2,860 | yes | 143 to 148 | 143.7 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 2,819 | 2,773 to 2,865 | 2,853 | yes | 143 to 148 | 144.1 |

**Rejected for plants larger than its region: 2 of 5 lie outside.**

## A checkpoint, saved and brought back once

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.041. The interval is a factor of 1.041 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 14.1 | 13.6 to 14.7 | 15.7 | **no** |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 16.4 | 15.7 to 17.1 | 19.0 | **no** |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 13.6 | 13.0 to 14.1 | 14.2 | **no** |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 14.4 | 13.8 to 15.0 | 15.5 | **no** |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 14.6 | 14.1 to 15.2 | 15.6 | **no** |

**Rejected for plants larger than its region: 5 of 5 lie outside.**

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.028. The interval is a factor of 1.034 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 15.2 | 14.7 to 15.7 | 15.7 | yes |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 17.8 | 17.2 to 18.4 | 19.0 | **no** |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 13.9 | 13.5 to 14.4 | 14.2 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 15.3 | 14.8 to 15.8 | 15.5 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 15.3 | 14.8 to 15.8 | 15.6 | yes |

**Rejected for plants larger than its region: 1 of 5 lie outside.**

## Both together

An hour after which one checkpoint is saved and brought back, from the two sums of work. The bounds are the sums of the two intervals' bounds.
The checkpoint's sum is rejected above. At the checkpoint's share of the time that hardly matters.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Checkpoint's share | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 4,487 | 4,415 to 4,560 | 4,585 | **no** | 0.34% | 90 to 93 | 89.6 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 4,320 | 4,250 to 4,391 | 4,498 | **no** | 0.42% | 94 to 97 | 91.4 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 2,087 | 2,054 to 2,122 | 2,121 | yes | 0.67% | 194 to 200 | 193.8 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 2,834 | 2,788 to 2,880 | 2,875 | yes | 0.54% | 143 to 147 | 142.9 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 2,834 | 2,788 to 2,880 | 2,868 | yes | 0.54% | 143 to 147 | 143.3 |

## Where the time goes

Mean of 24 hours. Each unit is timed inside the hour. The other parts are done once more on the same stocks and must give the same digests.

| Cause | 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 180 components, 31 + 6 units, 60 tanks, month 1 | 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 150 components, 12 + 5 units, 52 tanks, month 6 | 220 components, 18 + 8 units, 75 tanks, month 9 |
|---|---|---|---|---|---|
| units DRUM | 20.8% | 13.0% | 20.6% | 19.1% | 22.1% |
| receipts into tanks | 20.6% | 24.6% | 20.6% | 20.3% | 21.2% |
| receipts of the units' splits | 18.3% | 20.5% | 18.3% | 17.7% | 19.2% |
| digests of the units' streams | 8.5% | 9.9% | 8.6% | 8.3% | 8.7% |
| units SPLIT | 7.6% | 12.2% | 7.6% | 7.2% | 8.4% |
| audits of the units | 4.5% | 5.0% | 4.5% | 4.8% | 4.2% |
| draws from tanks | 3.4% | 2.2% | 3.4% | 4.0% | 2.7% |
| balance of the whole site | 3.2% | 2.0% | 3.3% | 3.5% | 2.9% |
| records of the hour | 2.9% | 2.0% | 2.9% | 3.3% | 2.3% |
| units CUT | 2.8% | 1.7% | 2.8% | 3.2% | 2.2% |
| units HCU | 2.7% | 1.7% | 2.7% | 3.1% | 2.2% |
| balance of the process | 0.4% | 0.4% | 0.4% | 0.5% | 0.3% |
| heat of the charges | 0.3% | 0.2% | 0.3% | 0.3% | 0.2% |
| elements of the units' streams | 0.3% | 0.3% | 0.3% | 0.3% | 0.3% |
| units BUFFER | 0.0% | 0.0% | 0.0% | 0.1% | 0.0% |
| without a name | 3.7% | 4.3% | 3.7% | 4.4% | 3.1% |
| **named** | **96.3%** of 2,754 µs | **95.7%** of 4,395 µs | **96.3%** of 2,756 µs | **95.6%** of 2,017 µs | **96.9%** of 4,246 µs |
