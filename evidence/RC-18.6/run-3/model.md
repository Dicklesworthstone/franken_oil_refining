# What an hour costs on generated plants, and two models of it

Commit `353bcf3439da28dc299f4fd6dca2a53845126cb8`, aarch64-apple-darwin, release build, one core, load average 2.7. 52 plants took 0.3 minutes. Units are
given as L0 + L1. Each cost is the mean of 240 hours, none left out.

The rate of a plant with the 180 components, 60 tanks and 6 L1 units of G-SP-03a hangs on two things that the gate leaves open:

| Units at L0 | Cuts that a unit behind the separator sees | Measured, µs per hour | Refinery-years per core-hour |
|---|---|---|---|
| 14, an assumption | a third | 4,000 | **103** |
| 31, as in the composed hour of section 13.9 of the plan: 12 process units and 25 blends | a third | 6,436 | **64** |
| 14 | all | 8,070 | **51** |

These are rates of synthetic plants. What they lack: recycles, reactors and columns at L1 (the L1 units are drums at a fixed temperature), a
solver over the whole plant, utilities, observations, events, deliveries and liftings in the timed hours, the books of a period, forks, claims,
and a store for the records. Each further unit has one inlet and two outlets, and one of the L0 units is a gas buffer that costs next to nothing.
What makes them dearer than need be: every cut holds five elements, or seven and ash; each further unit fills a tank of its own every hour; and
the units behind naphtha and diesel see about 60 cuts, where the loop basis has 30.

The models are fitted to 30 designed plants with 30 to 120 components, 3 to 10 units at L0, 0 to 4 at L1, 15 to 45 tanks and months 1 to 12. The
intervals are 90%, from 16 random plants of that region (seed 20261226) that no fit has seen. For a larger plant an interval is only a check.

## An hour

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.102. The interval is a factor of 1.078 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 3,884 | 3,604 to 4,186 | 6,436 | **no** | 98 to 114 | 63.9 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 3,966 | 3,680 to 4,275 | 6,062 | **no** | 96 to 112 | 67.8 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 2,443 | 2,267 to 2,633 | 2,894 | **no** | 156 to 181 | 142.0 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 3,079 | 2,856 to 3,318 | 4,000 | **no** | 124 to 144 | 102.7 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 3,033 | 2,814 to 3,269 | 3,939 | **no** | 126 to 146 | 104.3 |

**Rejected for plants larger than its region: 5 of 5 lie outside.**

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.012. The interval is a factor of 1.022 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 6,260 | 6,129 to 6,395 | 6,436 | **no** | 64 to 67 | 63.9 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 5,923 | 5,798 to 6,050 | 6,062 | **no** | 68 to 71 | 67.8 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 2,850 | 2,790 to 2,911 | 2,894 | yes | 141 to 147 | 142.0 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 3,885 | 3,803 to 3,968 | 4,000 | **no** | 104 to 108 | 102.7 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 3,885 | 3,803 to 3,968 | 3,939 | yes | 104 to 108 | 104.3 |

**Rejected for plants larger than its region: 3 of 5 lie outside.**

## A checkpoint, saved and brought back once

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.041. The interval is a factor of 1.040 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 15.1 | 14.5 to 15.7 | 15.5 | yes |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 16.8 | 16.2 to 17.5 | 18.4 | **no** |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 13.8 | 13.3 to 14.3 | 14.3 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 15.0 | 14.4 to 15.6 | 15.6 | **no** |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 14.9 | 14.3 to 15.5 | 15.6 | **no** |

**Rejected for plants larger than its region: 3 of 5 lie outside.**

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.023. The interval is a factor of 1.030 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 15.9 | 15.4 to 16.3 | 15.5 | yes |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 18.6 | 18.1 to 19.1 | 18.4 | yes |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 14.2 | 13.8 to 14.6 | 14.3 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 15.7 | 15.3 to 16.2 | 15.6 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 15.7 | 15.3 to 16.2 | 15.6 | yes |

All 5 larger plants lie inside.

## Both together

An hour after which one checkpoint is saved and brought back, from the two sums of work. The bounds are the sums of the two intervals' bounds.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Checkpoint's share | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 6,276 | 6,144 to 6,411 | 6,451 | **no** | 0.24% | 64 to 67 | 63.7 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 5,941 | 5,816 to 6,069 | 6,081 | **no** | 0.30% | 68 to 71 | 67.6 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 2,865 | 2,804 to 2,926 | 2,908 | yes | 0.49% | 140 to 147 | 141.3 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 3,900 | 3,818 to 3,984 | 4,016 | **no** | 0.39% | 103 to 108 | 102.3 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 3,900 | 3,818 to 3,984 | 3,955 | yes | 0.39% | 103 to 108 | 103.9 |

## Where the time goes

Mean of 24 hours. Each unit is timed inside the hour. The other parts are done once more on the same stocks and must give the same digests.

| Cause | 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 180 components, 31 + 6 units, 60 tanks, month 1 | 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 150 components, 12 + 5 units, 52 tanks, month 6 | 220 components, 18 + 8 units, 75 tanks, month 9 |
|---|---|---|---|---|---|
| receipts into tanks | 19.0% | 22.3% | 18.9% | 18.5% | 20.1% |
| units DRUM | 17.2% | 10.6% | 17.3% | 16.0% | 17.9% |
| units SPLIT | 13.8% | 21.9% | 13.7% | 13.1% | 15.4% |
| receipts of the units' splits | 13.2% | 14.4% | 13.2% | 12.7% | 13.8% |
| digests of the units' streams | 9.1% | 10.3% | 9.2% | 8.8% | 9.4% |
| audits of the units | 5.2% | 4.8% | 5.2% | 5.6% | 4.8% |
| draws from tanks | 4.8% | 3.0% | 4.8% | 5.5% | 3.8% |
| units HCU | 4.5% | 2.8% | 4.5% | 5.1% | 3.7% |
| units CUT | 4.1% | 2.5% | 4.1% | 4.6% | 3.3% |
| balance of the whole site | 3.1% | 1.9% | 3.2% | 3.3% | 2.9% |
| records of the hour | 2.1% | 1.4% | 2.1% | 2.4% | 1.7% |
| heat of the charges | 0.5% | 0.3% | 0.5% | 0.5% | 0.4% |
| balance of the process | 0.4% | 0.4% | 0.4% | 0.4% | 0.3% |
| elements of the units' streams | 0.3% | 0.4% | 0.3% | 0.3% | 0.3% |
| units BUFFER | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% |
| without a name | 2.5% | 3.0% | 2.7% | 3.2% | 2.2% |
| **named** | **97.5%** of 3,837 µs | **97.0%** of 6,233 µs | **97.3%** of 3,833 µs | **96.8%** of 2,820 µs | **97.8%** of 5,903 µs |
