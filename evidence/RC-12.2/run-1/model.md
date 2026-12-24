# What an hour costs on generated plants, and two models of it

Commit `dc70492f34a70ac0f967e51ed4db5ba5471ba51a`, aarch64-apple-darwin, release build, one core, load average 5.0. 52 plants took 0.5 minutes. Units are
given as L0 + L1. Each cost is the mean of 240 hours, none left out.

The rate of a plant with the 180 components, 60 tanks and 6 L1 units of G-SP-03a hangs on two things that the gate leaves open:

| Units at L0 | Cuts that a unit behind the separator sees | Measured, µs per hour | Refinery-years per core-hour |
|---|---|---|---|
| 14, an assumption | a third | 7,030 | **58** |
| 31, as in the composed hour of section 13.9 of the plan: 12 process units and 25 blends | a third | 11,661 | **35** |
| 14 | all | 15,941 | **26** |

These are rates of synthetic plants. What they lack: recycles, reactors and columns at L1 (the L1 units are drums at a fixed temperature), a
solver over the whole plant, utilities, observations, events, deliveries and liftings in the timed hours, the books of a period, forks, claims,
and a store for the records. Each further unit has one inlet and two outlets, and one of the L0 units is a gas buffer that costs next to nothing.
What makes them dearer than need be: every cut holds five elements, or seven and ash; each further unit fills a tank of its own every hour; and
the units behind naphtha and diesel see about 60 cuts, where the loop basis has 30.

The models are fitted to 30 designed plants with 30 to 120 components, 3 to 10 units at L0, 0 to 4 at L1, 15 to 45 tanks and months 1 to 12. The
intervals are 90%, from 16 random plants of that region (seed 20261226) that no fit has seen. For a larger plant an interval is only a check.

## An hour

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.090. The interval is a factor of 1.068 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 7,566 | 7,085 to 8,080 | 11,661 | **no** | 51 to 58 | 35.2 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 7,754 | 7,261 to 8,280 | 10,895 | **no** | 50 to 57 | 37.7 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 4,487 | 4,202 to 4,792 | 5,071 | **no** | 86 to 98 | 81.0 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 5,803 | 5,434 to 6,197 | 7,030 | **no** | 66 to 76 | 58.5 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 5,727 | 5,363 to 6,116 | 7,007 | **no** | 67 to 77 | 58.7 |

**Rejected for plants larger than its region: 5 of 5 lie outside.**

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.015. The interval is a factor of 1.023 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 11,488 | 11,234 to 11,749 | 11,661 | yes | 35 to 37 | 35.2 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 10,730 | 10,492 to 10,973 | 10,895 | yes | 37 to 39 | 37.7 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 5,070 | 4,957 to 5,185 | 5,071 | yes | 79 to 83 | 81.0 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 6,975 | 6,820 to 7,133 | 7,030 | yes | 58 to 60 | 58.5 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 6,975 | 6,820 to 7,133 | 7,007 | yes | 58 to 60 | 58.7 |

All 5 larger plants lie inside.

## A checkpoint, saved and brought back once

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.046. The interval is a factor of 1.106 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 14.5 | 13.1 to 16.1 | 15.8 | yes |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 17.2 | 15.6 to 19.0 | 19.5 | **no** |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 14.1 | 12.8 to 15.6 | 14.6 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 14.6 | 13.2 to 16.1 | 15.6 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 15.4 | 14.0 to 17.1 | 15.6 | yes |

**Rejected for plants larger than its region: 1 of 5 lie outside.**

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.066. The interval is a factor of 1.107 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 16.7 | 15.1 to 18.5 | 15.8 | yes |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 19.9 | 18.0 to 22.0 | 19.5 | yes |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 14.9 | 13.4 to 16.4 | 14.6 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 16.6 | 15.0 to 18.4 | 15.6 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 16.6 | 15.0 to 18.4 | 15.6 | yes |

All 5 larger plants lie inside.

## Both together

An hour after which one checkpoint is saved and brought back, from the two sums of work. The bounds are the sums of the two intervals' bounds.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Checkpoint's share | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 11,505 | 11,249 to 11,767 | 11,677 | yes | 0.14% | 35 to 37 | 35.2 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 10,750 | 10,510 to 10,995 | 10,914 | yes | 0.18% | 37 to 39 | 37.7 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 5,085 | 4,971 to 5,201 | 5,086 | yes | 0.29% | 79 to 83 | 80.8 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 6,991 | 6,835 to 7,151 | 7,046 | yes | 0.22% | 57 to 60 | 58.3 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 6,991 | 6,835 to 7,151 | 7,022 | yes | 0.22% | 57 to 60 | 58.5 |

## Where the time goes

Mean of 24 hours. Each unit is timed inside the hour. The other parts are done once more on the same stocks and must give the same digests.

| Cause | 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 180 components, 31 + 6 units, 60 tanks, month 1 | 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 150 components, 12 + 5 units, 52 tanks, month 6 | 220 components, 18 + 8 units, 75 tanks, month 9 |
|---|---|---|---|---|---|
| receipts of the units' splits | 35.2% | 36.9% | 35.3% | 34.1% | 36.1% |
| receipts into tanks | 13.5% | 15.5% | 13.4% | 13.2% | 13.9% |
| units DRUM | 9.6% | 5.8% | 9.6% | 9.0% | 10.0% |
| audits of the units | 7.9% | 8.2% | 7.8% | 7.8% | 8.0% |
| units SPLIT | 7.8% | 12.1% | 7.7% | 7.5% | 8.7% |
| digests of the units' streams | 5.1% | 5.7% | 5.1% | 5.0% | 5.2% |
| records of the hour | 4.7% | 2.9% | 4.7% | 5.3% | 3.7% |
| draws from tanks | 2.7% | 1.6% | 2.7% | 3.1% | 2.2% |
| units HCU | 2.5% | 1.6% | 2.5% | 2.9% | 2.1% |
| units CUT | 2.4% | 1.4% | 2.4% | 2.8% | 1.9% |
| balance of the whole site | 1.8% | 1.1% | 1.8% | 1.9% | 1.7% |
| heat of the charges | 0.3% | 0.2% | 0.3% | 0.3% | 0.2% |
| balance of the process | 0.2% | 0.2% | 0.2% | 0.2% | 0.2% |
| elements of the units' streams | 0.2% | 0.2% | 0.2% | 0.2% | 0.2% |
| units BUFFER | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% |
| without a name | 6.2% | 6.7% | 6.3% | 6.5% | 6.0% |
| **named** | **93.8%** of 6,891 µs | **93.3%** of 11,425 µs | **93.7%** of 6,900 µs | **93.5%** of 4,987 µs | **94.0%** of 10,656 µs |
