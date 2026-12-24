# What an hour costs on generated plants, and two models of it

Commit `dc70492f34a70ac0f967e51ed4db5ba5471ba51a`, aarch64-apple-darwin, release build, one core, load average 3.9. 52 plants took 0.5 minutes. Units are
given as L0 + L1. Each cost is the mean of 240 hours, none left out.

The rate of a plant with the 180 components, 60 tanks and 6 L1 units of G-SP-03a hangs on two things that the gate leaves open:

| Units at L0 | Cuts that a unit behind the separator sees | Measured, µs per hour | Refinery-years per core-hour |
|---|---|---|---|
| 14, an assumption | a third | 7,033 | **58** |
| 31, as in the composed hour of section 13.9 of the plan: 12 process units and 25 blends | a third | 11,655 | **35** |
| 14 | all | 15,956 | **26** |

These are rates of synthetic plants. What they lack: recycles, reactors and columns at L1 (the L1 units are drums at a fixed temperature), a
solver over the whole plant, utilities, observations, events, deliveries and liftings in the timed hours, the books of a period, forks, claims,
and a store for the records. Each further unit has one inlet and two outlets, and one of the L0 units is a gas buffer that costs next to nothing.
What makes them dearer than need be: every cut holds five elements, or seven and ash; each further unit fills a tank of its own every hour; and
the units behind naphtha and diesel see about 60 cuts, where the loop basis has 30.

The models are fitted to 30 designed plants with 30 to 120 components, 3 to 10 units at L0, 0 to 4 at L1, 15 to 45 tanks and months 1 to 12. The
intervals are 90%, from 16 random plants of that region (seed 20261226) that no fit has seen. For a larger plant an interval is only a check.

## An hour

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.090. The interval is a factor of 1.069 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 7,347 | 6,873 to 7,854 | 11,655 | **no** | 52 to 60 | 35.3 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 7,627 | 7,134 to 8,153 | 10,822 | **no** | 50 to 58 | 38.0 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 4,440 | 4,153 to 4,746 | 5,082 | **no** | 87 to 99 | 80.9 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 5,666 | 5,300 to 6,057 | 7,033 | **no** | 68 to 78 | 58.4 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 5,666 | 5,300 to 6,057 | 7,023 | **no** | 68 to 78 | 58.5 |

**Rejected for plants larger than its region: 5 of 5 lie outside.**

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.028. The interval is a factor of 1.020 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 11,287 | 11,063 to 11,516 | 11,655 | **no** | 36 to 37 | 35.3 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 10,532 | 10,323 to 10,745 | 10,822 | **no** | 38 to 40 | 38.0 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 5,001 | 4,902 to 5,102 | 5,082 | yes | 81 to 84 | 80.9 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 6,865 | 6,728 to 7,004 | 7,033 | **no** | 59 to 61 | 58.4 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 6,865 | 6,728 to 7,004 | 7,023 | **no** | 59 to 61 | 58.5 |

**Rejected for plants larger than its region: 4 of 5 lie outside.**

## A checkpoint, saved and brought back once

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.038. The interval is a factor of 1.037 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 15.6 | 15.1 to 16.2 | 16.8 | **no** |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 17.9 | 17.3 to 18.6 | 21.2 | **no** |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 14.8 | 14.3 to 15.4 | 15.6 | **no** |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 15.7 | 15.2 to 16.3 | 17.3 | **no** |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 16.0 | 15.5 to 16.6 | 17.4 | **no** |

**Rejected for plants larger than its region: 5 of 5 lie outside.**

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.031. The interval is a factor of 1.040 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 16.9 | 16.3 to 17.6 | 16.8 | yes |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 19.9 | 19.1 to 20.7 | 21.2 | **no** |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 15.4 | 14.8 to 16.0 | 15.6 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 17.0 | 16.3 to 17.6 | 17.3 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 17.0 | 16.3 to 17.6 | 17.4 | yes |

**Rejected for plants larger than its region: 1 of 5 lie outside.**

## Both together

An hour after which one checkpoint is saved and brought back, from the two sums of work. The bounds are the sums of the two intervals' bounds.
The checkpoint's sum is rejected above. At the checkpoint's share of the time that hardly matters.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Checkpoint's share | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 11,304 | 11,079 to 11,534 | 11,672 | **no** | 0.14% | 36 to 37 | 35.2 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 10,552 | 10,342 to 10,766 | 10,843 | **no** | 0.20% | 38 to 40 | 37.9 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 5,016 | 4,916 to 5,118 | 5,098 | yes | 0.31% | 80 to 84 | 80.6 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 6,882 | 6,745 to 7,021 | 7,051 | **no** | 0.25% | 59 to 61 | 58.3 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 6,882 | 6,745 to 7,021 | 7,040 | **no** | 0.25% | 59 to 61 | 58.4 |

## Where the time goes

Mean of 24 hours. Each unit is timed inside the hour. The other parts are done once more on the same stocks and must give the same digests.

| Cause | 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 180 components, 31 + 6 units, 60 tanks, month 1 | 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 150 components, 12 + 5 units, 52 tanks, month 6 | 220 components, 18 + 8 units, 75 tanks, month 9 |
|---|---|---|---|---|---|
| receipts of the units' splits | 35.2% | 36.7% | 35.1% | 34.1% | 35.8% |
| receipts into tanks | 13.3% | 15.4% | 13.4% | 13.0% | 14.0% |
| units DRUM | 9.7% | 5.8% | 9.6% | 9.0% | 10.0% |
| audits of the units | 7.9% | 8.2% | 7.9% | 7.8% | 8.0% |
| units SPLIT | 7.9% | 12.2% | 7.9% | 7.6% | 8.8% |
| digests of the units' streams | 5.0% | 5.6% | 5.1% | 5.0% | 5.2% |
| records of the hour | 4.6% | 2.9% | 4.6% | 5.3% | 3.7% |
| draws from tanks | 2.7% | 1.7% | 2.7% | 3.2% | 2.2% |
| units HCU | 2.6% | 1.6% | 2.6% | 2.9% | 2.1% |
| units CUT | 2.4% | 1.4% | 2.4% | 2.7% | 1.9% |
| balance of the whole site | 1.8% | 1.1% | 1.8% | 1.9% | 1.7% |
| heat of the charges | 0.3% | 0.2% | 0.3% | 0.3% | 0.2% |
| balance of the process | 0.2% | 0.2% | 0.2% | 0.2% | 0.2% |
| elements of the units' streams | 0.2% | 0.2% | 0.2% | 0.2% | 0.2% |
| units BUFFER | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% |
| without a name | 6.4% | 6.7% | 6.3% | 6.7% | 6.0% |
| **named** | **93.6%** of 6,878 µs | **93.3%** of 11,430 µs | **93.7%** of 6,913 µs | **93.3%** of 5,002 µs | **94.0%** of 10,683 µs |
