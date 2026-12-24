# What an hour costs on generated plants, and two models of it

Commit `90e4d4466ee96440a05cbd194e88cde36647bc67`, aarch64-apple-darwin, release build, one core, load average 6.2. 52 plants took 0.2 minutes. Units are
given as L0 + L1. Each cost is the mean of 240 hours, none left out.

The rate of a plant with the 180 components, 60 tanks and 6 L1 units of G-SP-03a hangs on two things that the gate leaves open:

| Units at L0 | Cuts that a unit behind the separator sees | Measured, µs per hour | Refinery-years per core-hour |
|---|---|---|---|
| 14, an assumption | a third | 2,855 | **144** |
| 31, as in the composed hour of section 13.9 of the plan: 12 process units and 25 blends | a third | 4,593 | **90** |
| 14 | all | 6,134 | **67** |

These are rates of synthetic plants. What they lack: recycles, reactors and columns at L1 (the L1 units are drums at a fixed temperature), a
solver over the whole plant, utilities, observations, events, deliveries and liftings in the timed hours, the books of a period, forks, claims,
and a store for the records. Each further unit has one inlet and two outlets, and one of the L0 units is a gas buffer that costs next to nothing.
What makes them dearer than need be: every cut holds five elements, or seven and ash; each further unit fills a tank of its own every hour; and
the units behind naphtha and diesel see about 60 cuts, where the loop basis has 30.

The models are fitted to 30 designed plants with 30 to 120 components, 3 to 10 units at L0, 0 to 4 at L1, 15 to 45 tanks and months 1 to 12. The
intervals are 90%, from 16 random plants of that region (seed 20261226) that no fit has seen. For a larger plant an interval is only a check.

## An hour

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.119. The interval is a factor of 1.090 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 2,830 | 2,596 to 3,085 | 4,593 | **no** | 133 to 158 | 89.5 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 2,968 | 2,723 to 3,236 | 4,404 | **no** | 127 to 151 | 93.3 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 1,810 | 1,661 to 1,973 | 2,094 | **no** | 208 to 247 | 196.3 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 2,236 | 2,052 to 2,438 | 2,855 | **no** | 169 to 200 | 143.9 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 2,259 | 2,073 to 2,463 | 2,845 | **no** | 167 to 198 | 144.4 |

**Rejected for plants larger than its region: 5 of 5 lie outside.**

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.051. The interval is a factor of 1.026 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 4,515 | 4,400 to 4,634 | 4,593 | yes | 89 to 93 | 89.5 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 4,351 | 4,240 to 4,465 | 4,404 | yes | 92 to 97 | 93.3 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 2,093 | 2,040 to 2,148 | 2,094 | yes | 191 to 201 | 196.3 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 2,848 | 2,775 to 2,923 | 2,855 | yes | 141 to 148 | 143.9 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 2,848 | 2,775 to 2,923 | 2,845 | yes | 141 to 148 | 144.4 |

All 5 larger plants lie inside.

## A checkpoint, saved and brought back once

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.080. The interval is a factor of 1.058 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 15.2 | 14.3 to 16.0 | 15.6 | yes |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 18.6 | 17.6 to 19.7 | 19.3 | yes |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 14.6 | 13.8 to 15.4 | 14.2 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 15.2 | 14.3 to 16.1 | 15.6 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 16.2 | 15.3 to 17.2 | 15.7 | yes |

All 5 larger plants lie inside.

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.061. The interval is a factor of 1.048 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 16.8 | 16.1 to 17.6 | 15.6 | **no** |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 19.8 | 18.9 to 20.7 | 19.3 | yes |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 14.6 | 14.0 to 15.3 | 14.2 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 16.4 | 15.6 to 17.2 | 15.6 | **no** |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 16.4 | 15.6 to 17.2 | 15.7 | yes |

**Rejected for plants larger than its region: 2 of 5 lie outside.**

## Both together

An hour after which one checkpoint is saved and brought back, from the two sums of work. The bounds are the sums of the two intervals' bounds.
The checkpoint's sum is rejected above. At the checkpoint's share of the time that hardly matters.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Checkpoint's share | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 4,532 | 4,416 to 4,651 | 4,608 | yes | 0.34% | 88 to 93 | 89.2 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 4,371 | 4,259 to 4,486 | 4,424 | yes | 0.44% | 92 to 96 | 92.9 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 2,108 | 2,054 to 2,163 | 2,108 | yes | 0.68% | 190 to 200 | 195.0 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 2,864 | 2,791 to 2,940 | 2,871 | yes | 0.54% | 140 to 147 | 143.1 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 2,864 | 2,791 to 2,940 | 2,861 | yes | 0.55% | 140 to 147 | 143.6 |

## Where the time goes

Mean of 24 hours. Each unit is timed inside the hour. The other parts are done once more on the same stocks and must give the same digests.

| Cause | 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 180 components, 31 + 6 units, 60 tanks, month 1 | 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 150 components, 12 + 5 units, 52 tanks, month 6 | 220 components, 18 + 8 units, 75 tanks, month 9 |
|---|---|---|---|---|---|
| units DRUM | 20.7% | 13.0% | 20.8% | 19.2% | 22.1% |
| receipts into tanks | 20.6% | 24.6% | 20.6% | 20.3% | 21.2% |
| receipts of the units' splits | 18.3% | 20.5% | 18.3% | 17.7% | 19.2% |
| digests of the units' streams | 8.5% | 9.9% | 8.6% | 8.3% | 8.7% |
| units SPLIT | 7.5% | 12.4% | 7.5% | 7.2% | 8.3% |
| audits of the units | 4.5% | 5.0% | 4.5% | 4.8% | 4.2% |
| draws from tanks | 3.4% | 2.2% | 3.4% | 3.9% | 2.7% |
| balance of the whole site | 3.3% | 2.0% | 3.2% | 3.4% | 2.9% |
| records of the hour | 2.9% | 2.0% | 2.9% | 3.3% | 2.3% |
| units CUT | 2.7% | 1.7% | 2.7% | 3.2% | 2.2% |
| units HCU | 2.7% | 1.7% | 2.7% | 3.1% | 2.2% |
| balance of the process | 0.4% | 0.4% | 0.4% | 0.5% | 0.3% |
| elements of the units' streams | 0.3% | 0.3% | 0.3% | 0.3% | 0.3% |
| heat of the charges | 0.3% | 0.2% | 0.3% | 0.3% | 0.2% |
| units BUFFER | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% |
| without a name | 3.7% | 4.1% | 3.7% | 4.4% | 3.1% |
| **named** | **96.3%** of 2,761 µs | **95.9%** of 4,399 µs | **96.3%** of 2,754 µs | **95.6%** of 2,021 µs | **96.9%** of 4,257 µs |
