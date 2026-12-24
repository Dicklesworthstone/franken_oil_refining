# What an hour costs on generated plants, and two models of it

Commit `dc70492f34a70ac0f967e51ed4db5ba5471ba51a`, aarch64-apple-darwin, release build, one core, load average 5.2. 52 plants took 0.5 minutes. Units are
given as L0 + L1. Each cost is the mean of 240 hours, none left out.

The rate of a plant with the 180 components, 60 tanks and 6 L1 units of G-SP-03a hangs on two things that the gate leaves open:

| Units at L0 | Cuts that a unit behind the separator sees | Measured, µs per hour | Refinery-years per core-hour |
|---|---|---|---|
| 14, an assumption | a third | 7,040 | **58** |
| 31, as in the composed hour of section 13.9 of the plan: 12 process units and 25 blends | a third | 11,666 | **35** |
| 14 | all | 15,976 | **26** |

These are rates of synthetic plants. What they lack: recycles, reactors and columns at L1 (the L1 units are drums at a fixed temperature), a
solver over the whole plant, utilities, observations, events, deliveries and liftings in the timed hours, the books of a period, forks, claims,
and a store for the records. Each further unit has one inlet and two outlets, and one of the L0 units is a gas buffer that costs next to nothing.
What makes them dearer than need be: every cut holds five elements, or seven and ash; each further unit fills a tank of its own every hour; and
the units behind naphtha and diesel see about 60 cuts, where the loop basis has 30.

The models are fitted to 30 designed plants with 30 to 120 components, 3 to 10 units at L0, 0 to 4 at L1, 15 to 45 tanks and months 1 to 12. The
intervals are 90%, from 16 random plants of that region (seed 20261226) that no fit has seen. For a larger plant an interval is only a check.

## An hour

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.097. The interval is a factor of 1.080 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 7,287 | 6,748 to 7,869 | 11,667 | **no** | 52 to 61 | 35.2 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 7,222 | 6,688 to 7,799 | 11,204 | **no** | 53 to 61 | 36.7 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 4,341 | 4,020 to 4,688 | 5,065 | **no** | 88 to 102 | 81.1 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 5,689 | 5,268 to 6,143 | 7,040 | **no** | 67 to 78 | 58.4 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 5,425 | 5,024 to 5,858 | 7,007 | **no** | 70 to 82 | 58.7 |

**Rejected for plants larger than its region: 5 of 5 lie outside.**

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.017. The interval is a factor of 1.036 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 11,213 | 10,822 to 11,617 | 11,667 | **no** | 35 to 38 | 35.2 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 10,460 | 10,096 to 10,837 | 11,204 | **no** | 38 to 41 | 36.7 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 4,987 | 4,813 to 5,166 | 5,065 | yes | 80 to 85 | 81.1 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 6,833 | 6,596 to 7,080 | 7,040 | yes | 58 to 62 | 58.4 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 6,833 | 6,596 to 7,080 | 7,007 | yes | 58 to 62 | 58.7 |

**Rejected for plants larger than its region: 2 of 5 lie outside.**

## A checkpoint, saved and brought back once

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.038. The interval is a factor of 1.053 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 14.7 | 13.9 to 15.5 | 16.1 | **no** |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 15.9 | 15.1 to 16.8 | 19.4 | **no** |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 13.6 | 12.9 to 14.3 | 14.2 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 14.8 | 14.1 to 15.6 | 15.7 | **no** |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 14.3 | 13.6 to 15.1 | 16.0 | **no** |

**Rejected for plants larger than its region: 4 of 5 lie outside.**

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.044. The interval is a factor of 1.029 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 15.7 | 15.2 to 16.1 | 16.1 | yes |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 18.4 | 17.9 to 19.0 | 19.4 | **no** |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 14.3 | 13.9 to 14.7 | 14.2 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 15.7 | 15.3 to 16.2 | 15.7 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 15.7 | 15.3 to 16.2 | 16.0 | yes |

**Rejected for plants larger than its region: 1 of 5 lie outside.**

## Both together

An hour after which one checkpoint is saved and brought back, from the two sums of work. The bounds are the sums of the two intervals' bounds.
The checkpoint's sum is rejected above. At the checkpoint's share of the time that hardly matters.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Checkpoint's share | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 11,228 | 10,838 to 11,633 | 11,683 | **no** | 0.14% | 35 to 38 | 35.2 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 10,478 | 10,114 to 10,856 | 11,224 | **no** | 0.17% | 38 to 41 | 36.6 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 5,001 | 4,827 to 5,181 | 5,079 | yes | 0.28% | 79 to 85 | 80.9 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 6,849 | 6,611 to 7,096 | 7,056 | yes | 0.22% | 58 to 62 | 58.2 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 6,849 | 6,611 to 7,096 | 7,023 | yes | 0.23% | 58 to 62 | 58.5 |

## Where the time goes

Mean of 24 hours. Each unit is timed inside the hour. The other parts are done once more on the same stocks and must give the same digests.

| Cause | 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 180 components, 31 + 6 units, 60 tanks, month 1 | 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 150 components, 12 + 5 units, 52 tanks, month 6 | 220 components, 18 + 8 units, 75 tanks, month 9 |
|---|---|---|---|---|---|
| receipts of the units' splits | 35.3% | 36.9% | 35.4% | 34.3% | 35.8% |
| receipts into tanks | 13.4% | 15.5% | 13.3% | 12.9% | 13.9% |
| units DRUM | 9.6% | 5.8% | 9.6% | 9.0% | 10.0% |
| audits of the units | 7.9% | 8.3% | 8.0% | 7.9% | 8.1% |
| units SPLIT | 7.8% | 12.1% | 7.7% | 7.5% | 8.6% |
| digests of the units' streams | 5.1% | 5.6% | 5.0% | 4.9% | 5.2% |
| records of the hour | 4.6% | 2.9% | 4.6% | 5.3% | 3.7% |
| draws from tanks | 2.7% | 1.6% | 2.7% | 3.1% | 2.2% |
| units HCU | 2.6% | 1.6% | 2.6% | 2.9% | 2.2% |
| units CUT | 2.4% | 1.4% | 2.4% | 2.8% | 1.9% |
| balance of the whole site | 1.8% | 1.1% | 1.8% | 1.9% | 1.8% |
| heat of the charges | 0.3% | 0.2% | 0.3% | 0.3% | 0.2% |
| balance of the process | 0.2% | 0.2% | 0.2% | 0.2% | 0.2% |
| elements of the units' streams | 0.2% | 0.2% | 0.2% | 0.2% | 0.2% |
| units BUFFER | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% |
| without a name | 6.2% | 6.5% | 6.3% | 6.5% | 6.1% |
| **named** | **93.8%** of 6,927 µs | **93.5%** of 11,491 µs | **93.7%** of 6,900 µs | **93.5%** of 5,000 µs | **93.9%** of 10,700 µs |
