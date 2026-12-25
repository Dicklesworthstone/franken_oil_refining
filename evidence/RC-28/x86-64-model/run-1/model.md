# What an hour costs on generated plants, and two models of it

Commit `a5f55c18060543c0b32876ccf2b3b375c21504d6`, x86_64-unknown-linux-gnu, release build, one core, load average 81.7. 52 plants took 0.7 minutes. Units are
given as L0 + L1. Each cost is the mean of 240 hours, none left out.

The rate of a plant with the 180 components, 60 tanks and 6 L1 units of G-SP-03a hangs on two things that the gate leaves open:

| Units at L0 | Cuts that a unit behind the separator sees | Measured, µs per hour | Refinery-years per core-hour |
|---|---|---|---|
| 14, an assumption | a third | 9,722 | **42** |
| 31, as in the composed hour of section 13.9 of the plan: 12 process units and 25 blends | a third | 14,741 | **28** |
| 14 | all | 19,610 | **21** |

These are rates of synthetic plants. What they lack: recycles, reactors and columns at L1 (the L1 units are drums at a fixed temperature), a
solver over the whole plant, utilities, observations, events, deliveries and liftings in the timed hours, the books of a period, forks, claims,
and a store for the records. Each further unit has one inlet and two outlets, and one of the L0 units is a gas buffer that costs next to nothing.
What makes them dearer than need be: every cut holds five elements, or seven and ash; each further unit fills a tank of its own every hour; and
the units behind naphtha and diesel see about 60 cuts, where the loop basis has 30.

The models are fitted to 30 designed plants with 30 to 120 components, 3 to 10 units at L0, 0 to 4 at L1, 15 to 45 tanks and months 1 to 12. The
intervals are 90%, from 16 random plants of that region (seed 20261226) that no fit has seen. For a larger plant an interval is only a check.

## An hour

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.117. The interval is a factor of 1.115 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 8,780 | 7,872 to 9,792 | 14,741 | **no** | 42 to 52 | 27.9 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 9,230 | 8,276 to 10,295 | 14,213 | **no** | 40 to 50 | 28.9 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 5,900 | 5,290 to 6,581 | 7,095 | **no** | 62 to 78 | 57.9 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 7,221 | 6,474 to 8,054 | 9,722 | **no** | 51 to 63 | 42.3 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 7,215 | 6,469 to 8,047 | 10,109 | **no** | 51 to 64 | 40.7 |

**Rejected for plants larger than its region: 5 of 5 lie outside.**

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.087. The interval is a factor of 1.132 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 14,700 | 12,981 to 16,647 | 14,741 | yes | 25 to 32 | 27.9 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 14,326 | 12,650 to 16,223 | 14,213 | yes | 25 to 32 | 28.9 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 6,963 | 6,149 to 7,885 | 7,095 | yes | 52 to 67 | 57.9 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 9,431 | 8,328 to 10,680 | 9,722 | yes | 38 to 49 | 42.3 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 9,431 | 8,328 to 10,680 | 10,109 | yes | 38 to 49 | 40.7 |

All 5 larger plants lie inside.

## A checkpoint, saved and brought back once

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.052. The interval is a factor of 1.303 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 50.4 | 38.6 to 65.6 | 48.1 | yes |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 67.2 | 51.5 to 87.6 | 60.4 | yes |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 45.6 | 35.0 to 59.4 | 43.9 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 47.4 | 36.3 to 61.7 | 48.9 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 54.2 | 41.6 to 70.7 | 50.3 | yes |

All 5 larger plants lie inside.

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.101. The interval is a factor of 1.301 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 50.8 | 39.1 to 66.2 | 48.1 | yes |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 60.0 | 46.1 to 78.1 | 60.4 | yes |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 42.8 | 32.9 to 55.6 | 43.9 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 48.6 | 37.4 to 63.2 | 48.9 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 48.6 | 37.4 to 63.2 | 50.3 | yes |

All 5 larger plants lie inside.

## Both together

An hour after which one checkpoint is saved and brought back, from the two sums of work. The bounds are the sums of the two intervals' bounds.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Checkpoint's share | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 14,751 | 13,020 to 16,713 | 14,789 | yes | 0.33% | 25 to 32 | 27.8 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 14,386 | 12,696 to 16,301 | 14,273 | yes | 0.42% | 25 to 32 | 28.8 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 7,006 | 6,182 to 7,941 | 7,139 | yes | 0.61% | 52 to 66 | 57.6 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 9,479 | 8,365 to 10,743 | 9,771 | yes | 0.50% | 38 to 49 | 42.1 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 9,479 | 8,365 to 10,743 | 10,159 | yes | 0.50% | 38 to 49 | 40.5 |

## Where the time goes

Mean of 24 hours. Each unit is timed inside the hour. The other parts are done once more on the same stocks and must give the same digests.

| Cause | 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 180 components, 31 + 6 units, 60 tanks, month 1 | 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 150 components, 12 + 5 units, 52 tanks, month 6 | 220 components, 18 + 8 units, 75 tanks, month 9 |
|---|---|---|---|---|---|
| units DRUM | 21.2% | 13.7% | 21.5% | 19.5% | 22.7% |
| receipts into tanks | 19.8% | 24.4% | 19.5% | 19.5% | 20.1% |
| receipts of the units' splits | 15.7% | 18.1% | 15.8% | 15.1% | 16.0% |
| units SPLIT | 8.2% | 12.8% | 8.3% | 7.8% | 9.0% |
| digests of the units' streams | 7.3% | 9.0% | 7.4% | 7.1% | 7.4% |
| balance of the whole site | 5.4% | 3.8% | 5.0% | 5.2% | 5.7% |
| audits of the units | 4.7% | 5.2% | 4.6% | 5.0% | 4.3% |
| draws from tanks | 3.7% | 2.4% | 3.7% | 4.3% | 3.0% |
| units CUT | 3.3% | 2.1% | 3.3% | 3.6% | 2.6% |
| units HCU | 3.2% | 2.0% | 3.2% | 3.6% | 2.5% |
| records of the hour | 2.6% | 1.8% | 2.5% | 3.2% | 2.1% |
| balance of the process | 0.5% | 0.5% | 0.4% | 0.5% | 0.4% |
| heat of the charges | 0.4% | 0.3% | 0.4% | 0.5% | 0.4% |
| elements of the units' streams | 0.4% | 0.5% | 0.4% | 0.4% | 0.4% |
| units BUFFER | 0.0% | 0.0% | 0.0% | 0.1% | 0.0% |
| without a name | 3.6% | 3.3% | 3.8% | 4.4% | 3.4% |
| **named** | **96.4%** of 9,499 µs | **96.7%** of 14,907 µs | **96.2%** of 9,487 µs | **95.6%** of 6,934 µs | **96.6%** of 15,212 µs |
