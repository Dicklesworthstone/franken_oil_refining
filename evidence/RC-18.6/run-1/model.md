# What an hour costs on generated plants, and two models of it

Commit `353bcf3439da28dc299f4fd6dca2a53845126cb8`, aarch64-apple-darwin, release build, one core, load average 3.5. 52 plants took 0.3 minutes. Units are
given as L0 + L1. Each cost is the mean of 240 hours, none left out.

The rate of a plant with the 180 components, 60 tanks and 6 L1 units of G-SP-03a hangs on two things that the gate leaves open:

| Units at L0 | Cuts that a unit behind the separator sees | Measured, µs per hour | Refinery-years per core-hour |
|---|---|---|---|
| 14, an assumption | a third | 3,958 | **104** |
| 31, as in the composed hour of section 13.9 of the plan: 12 process units and 25 blends | a third | 6,442 | **64** |
| 14 | all | 8,074 | **51** |

These are rates of synthetic plants. What they lack: recycles, reactors and columns at L1 (the L1 units are drums at a fixed temperature), a
solver over the whole plant, utilities, observations, events, deliveries and liftings in the timed hours, the books of a period, forks, claims,
and a store for the records. Each further unit has one inlet and two outlets, and one of the L0 units is a gas buffer that costs next to nothing.
What makes them dearer than need be: every cut holds five elements, or seven and ash; each further unit fills a tank of its own every hour; and
the units behind naphtha and diesel see about 60 cuts, where the loop basis has 30.

The models are fitted to 30 designed plants with 30 to 120 components, 3 to 10 units at L0, 0 to 4 at L1, 15 to 45 tanks and months 1 to 12. The
intervals are 90%, from 16 random plants of that region (seed 20261226) that no fit has seen. For a larger plant an interval is only a check.

## An hour

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.109. The interval is a factor of 1.074 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 3,895 | 3,627 to 4,182 | 6,442 | **no** | 98 to 113 | 63.8 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 4,082 | 3,802 to 4,383 | 6,081 | **no** | 94 to 108 | 67.6 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 2,483 | 2,312 to 2,666 | 2,909 | **no** | 154 to 178 | 141.3 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 3,108 | 2,894 to 3,337 | 3,957 | **no** | 123 to 142 | 103.8 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 3,107 | 2,893 to 3,336 | 3,954 | **no** | 123 to 142 | 103.9 |

**Rejected for plants larger than its region: 5 of 5 lie outside.**

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.035. The interval is a factor of 1.018 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 6,256 | 6,147 to 6,367 | 6,442 | **no** | 65 to 67 | 63.8 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 5,938 | 5,834 to 6,044 | 6,081 | **no** | 68 to 70 | 67.6 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 2,858 | 2,808 to 2,909 | 2,909 | **no** | 141 to 146 | 141.3 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 3,895 | 3,827 to 3,964 | 3,957 | yes | 104 to 107 | 103.8 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 3,895 | 3,827 to 3,964 | 3,954 | yes | 104 to 107 | 103.9 |

**Rejected for plants larger than its region: 3 of 5 lie outside.**

## A checkpoint, saved and brought back once

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.037. The interval is a factor of 1.030 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 15.0 | 14.6 to 15.4 | 15.5 | **no** |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 16.9 | 16.4 to 17.4 | 19.0 | **no** |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 13.8 | 13.4 to 14.2 | 14.0 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 15.0 | 14.6 to 15.4 | 15.8 | **no** |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 14.9 | 14.5 to 15.3 | 16.1 | **no** |

**Rejected for plants larger than its region: 4 of 5 lie outside.**

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.024. The interval is a factor of 1.023 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 15.4 | 15.0 to 15.7 | 15.5 | yes |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 18.5 | 18.1 to 18.9 | 19.0 | **no** |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 14.2 | 13.8 to 14.5 | 14.0 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 15.7 | 15.3 to 16.0 | 15.8 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 15.7 | 15.3 to 16.0 | 16.1 | **no** |

**Rejected for plants larger than its region: 2 of 5 lie outside.**

## Both together

An hour after which one checkpoint is saved and brought back, from the two sums of work. The bounds are the sums of the two intervals' bounds.
The checkpoint's sum is rejected above. At the checkpoint's share of the time that hardly matters.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Checkpoint's share | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 6,271 | 6,162 to 6,383 | 6,458 | **no** | 0.24% | 64 to 67 | 63.6 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 5,956 | 5,852 to 6,062 | 6,100 | **no** | 0.31% | 68 to 70 | 67.4 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 2,872 | 2,822 to 2,923 | 2,923 | yes | 0.48% | 141 to 146 | 140.6 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 3,911 | 3,842 to 3,980 | 3,973 | yes | 0.40% | 103 to 107 | 103.4 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 3,911 | 3,842 to 3,980 | 3,970 | yes | 0.40% | 103 to 107 | 103.5 |

## Where the time goes

Mean of 24 hours. Each unit is timed inside the hour. The other parts are done once more on the same stocks and must give the same digests.

| Cause | 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 180 components, 31 + 6 units, 60 tanks, month 1 | 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 150 components, 12 + 5 units, 52 tanks, month 6 | 220 components, 18 + 8 units, 75 tanks, month 9 |
|---|---|---|---|---|---|
| receipts into tanks | 18.8% | 22.3% | 19.0% | 18.5% | 19.8% |
| units DRUM | 17.3% | 10.7% | 17.4% | 16.0% | 18.1% |
| units SPLIT | 13.8% | 21.9% | 13.8% | 13.2% | 15.4% |
| receipts of the units' splits | 13.2% | 14.4% | 13.2% | 12.7% | 13.8% |
| digests of the units' streams | 9.0% | 10.3% | 9.0% | 8.8% | 9.4% |
| audits of the units | 5.3% | 4.9% | 5.3% | 5.6% | 4.8% |
| draws from tanks | 4.8% | 3.0% | 4.8% | 5.5% | 3.9% |
| units HCU | 4.5% | 2.8% | 4.5% | 5.1% | 3.7% |
| units CUT | 4.1% | 2.5% | 4.1% | 4.6% | 3.2% |
| balance of the whole site | 3.1% | 1.9% | 3.1% | 3.3% | 2.9% |
| records of the hour | 2.1% | 1.4% | 2.1% | 2.4% | 1.7% |
| heat of the charges | 0.5% | 0.3% | 0.5% | 0.5% | 0.4% |
| balance of the process | 0.4% | 0.4% | 0.4% | 0.4% | 0.3% |
| elements of the units' streams | 0.3% | 0.4% | 0.3% | 0.3% | 0.3% |
| units BUFFER | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% |
| without a name | 2.7% | 2.9% | 2.5% | 3.1% | 2.3% |
| **named** | **97.3%** of 3,848 µs | **97.1%** of 6,233 µs | **97.5%** of 3,826 µs | **96.9%** of 2,819 µs | **97.7%** of 5,922 µs |
