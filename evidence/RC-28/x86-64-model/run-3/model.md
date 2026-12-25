# What an hour costs on generated plants, and two models of it

Commit `a5f55c18060543c0b32876ccf2b3b375c21504d6`, x86_64-unknown-linux-gnu, release build, one core, load average 62.2. 52 plants took 0.7 minutes. Units are
given as L0 + L1. Each cost is the mean of 240 hours, none left out.

The rate of a plant with the 180 components, 60 tanks and 6 L1 units of G-SP-03a hangs on two things that the gate leaves open:

| Units at L0 | Cuts that a unit behind the separator sees | Measured, µs per hour | Refinery-years per core-hour |
|---|---|---|---|
| 14, an assumption | a third | 9,545 | **43** |
| 31, as in the composed hour of section 13.9 of the plan: 12 process units and 25 blends | a third | 15,002 | **27** |
| 14 | all | 20,464 | **20** |

These are rates of synthetic plants. What they lack: recycles, reactors and columns at L1 (the L1 units are drums at a fixed temperature), a
solver over the whole plant, utilities, observations, events, deliveries and liftings in the timed hours, the books of a period, forks, claims,
and a store for the records. Each further unit has one inlet and two outlets, and one of the L0 units is a gas buffer that costs next to nothing.
What makes them dearer than need be: every cut holds five elements, or seven and ash; each further unit fills a tank of its own every hour; and
the units behind naphtha and diesel see about 60 cuts, where the loop basis has 30.

The models are fitted to 30 designed plants with 30 to 120 components, 3 to 10 units at L0, 0 to 4 at L1, 15 to 45 tanks and months 1 to 12. The
intervals are 90%, from 16 random plants of that region (seed 20261226) that no fit has seen. For a larger plant an interval is only a check.

## An hour

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.119. The interval is a factor of 1.092 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 9,469 | 8,672 to 10,340 | 15,002 | **no** | 40 to 47 | 27.4 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 9,904 | 9,070 to 10,815 | 14,404 | **no** | 38 to 45 | 28.5 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 6,124 | 5,608 to 6,687 | 7,008 | **no** | 61 to 73 | 58.6 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 7,677 | 7,030 to 8,383 | 9,545 | **no** | 49 to 58 | 43.1 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 7,577 | 6,938 to 8,273 | 9,526 | **no** | 50 to 59 | 43.1 |

**Rejected for plants larger than its region: 5 of 5 lie outside.**

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.044. The interval is a factor of 1.059 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 15,262 | 14,416 to 16,157 | 15,002 | yes | 25 to 29 | 27.4 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 15,022 | 14,190 to 15,903 | 14,404 | yes | 26 to 29 | 28.5 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 7,196 | 6,797 to 7,618 | 7,008 | yes | 54 to 60 | 58.6 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 9,812 | 9,269 to 10,387 | 9,545 | yes | 40 to 44 | 43.1 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 9,812 | 9,269 to 10,387 | 9,526 | yes | 40 to 44 | 43.1 |

All 5 larger plants lie inside.

## A checkpoint, saved and brought back once

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.264. The interval is a factor of 1.206 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 49.5 | 41.0 to 59.7 | 51.1 | yes |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 57.9 | 48.0 to 69.8 | 60.5 | yes |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 43.7 | 36.2 to 52.7 | 43.1 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 48.5 | 40.2 to 58.5 | 50.4 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 48.8 | 40.5 to 58.9 | 49.9 | yes |

All 5 larger plants lie inside.

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.259. The interval is a factor of 1.220 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 48.9 | 40.1 to 59.6 | 51.1 | yes |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 59.1 | 48.5 to 72.2 | 60.5 | yes |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 43.6 | 35.7 to 53.2 | 43.1 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 49.0 | 40.2 to 59.8 | 50.4 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 49.0 | 40.2 to 59.8 | 49.9 | yes |

All 5 larger plants lie inside.

## Both together

An hour after which one checkpoint is saved and brought back, from the two sums of work. The bounds are the sums of the two intervals' bounds.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Checkpoint's share | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 15,311 | 14,456 to 16,216 | 15,054 | yes | 0.34% | 25 to 28 | 27.3 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 15,081 | 14,239 to 15,975 | 14,464 | yes | 0.42% | 26 to 29 | 28.4 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 7,239 | 6,833 to 7,671 | 7,051 | yes | 0.61% | 54 to 60 | 58.3 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 9,861 | 9,309 to 10,447 | 9,595 | yes | 0.52% | 39 to 44 | 42.8 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 9,861 | 9,309 to 10,447 | 9,576 | yes | 0.52% | 39 to 44 | 42.9 |

## Where the time goes

Mean of 24 hours. Each unit is timed inside the hour. The other parts are done once more on the same stocks and must give the same digests.

| Cause | 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 180 components, 31 + 6 units, 60 tanks, month 1 | 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 150 components, 12 + 5 units, 52 tanks, month 6 | 220 components, 18 + 8 units, 75 tanks, month 9 |
|---|---|---|---|---|---|
| units DRUM | 21.2% | 13.6% | 21.4% | 19.8% | 22.9% |
| receipts into tanks | 19.4% | 23.7% | 18.8% | 18.5% | 19.8% |
| receipts of the units' splits | 15.9% | 17.9% | 15.8% | 15.3% | 16.9% |
| units SPLIT | 7.8% | 12.4% | 8.0% | 7.5% | 8.7% |
| digests of the units' streams | 7.6% | 9.0% | 7.5% | 7.3% | 8.0% |
| balance of the whole site | 5.3% | 4.0% | 4.5% | 4.4% | 4.0% |
| audits of the units | 4.7% | 5.2% | 4.6% | 5.0% | 4.4% |
| draws from tanks | 3.8% | 2.4% | 3.7% | 4.2% | 2.9% |
| units CUT | 3.2% | 2.1% | 3.2% | 3.7% | 2.5% |
| units HCU | 3.1% | 2.0% | 3.1% | 3.6% | 2.5% |
| records of the hour | 2.5% | 1.8% | 2.5% | 2.8% | 2.1% |
| heat of the charges | 0.5% | 0.3% | 0.5% | 0.5% | 0.4% |
| balance of the process | 0.5% | 0.5% | 0.5% | 0.5% | 0.4% |
| elements of the units' streams | 0.4% | 0.6% | 0.4% | 0.4% | 0.4% |
| units BUFFER | 0.0% | 0.0% | 0.0% | 0.1% | 0.0% |
| without a name | 4.3% | 4.3% | 5.5% | 6.4% | 4.2% |
| **named** | **95.7%** of 9,533 µs | **95.7%** of 14,808 µs | **94.5%** of 9,227 µs | **93.6%** of 6,694 µs | **95.8%** of 13,751 µs |
