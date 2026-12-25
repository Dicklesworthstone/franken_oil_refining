# What an hour costs on generated plants, and two models of it

Commit `a5f55c18060543c0b32876ccf2b3b375c21504d6`, x86_64-unknown-linux-gnu, release build, one core, load average 78.6. 52 plants took 0.7 minutes. Units are
given as L0 + L1. Each cost is the mean of 240 hours, none left out.

The rate of a plant with the 180 components, 60 tanks and 6 L1 units of G-SP-03a hangs on two things that the gate leaves open:

| Units at L0 | Cuts that a unit behind the separator sees | Measured, µs per hour | Refinery-years per core-hour |
|---|---|---|---|
| 14, an assumption | a third | 9,479 | **43** |
| 31, as in the composed hour of section 13.9 of the plan: 12 process units and 25 blends | a third | 14,533 | **28** |
| 14 | all | 20,060 | **20** |

These are rates of synthetic plants. What they lack: recycles, reactors and columns at L1 (the L1 units are drums at a fixed temperature), a
solver over the whole plant, utilities, observations, events, deliveries and liftings in the timed hours, the books of a period, forks, claims,
and a store for the records. Each further unit has one inlet and two outlets, and one of the L0 units is a gas buffer that costs next to nothing.
What makes them dearer than need be: every cut holds five elements, or seven and ash; each further unit fills a tank of its own every hour; and
the units behind naphtha and diesel see about 60 cuts, where the loop basis has 30.

The models are fitted to 30 designed plants with 30 to 120 components, 3 to 10 units at L0, 0 to 4 at L1, 15 to 45 tanks and months 1 to 12. The
intervals are 90%, from 16 random plants of that region (seed 20261226) that no fit has seen. For a larger plant an interval is only a check.

## An hour

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.114. The interval is a factor of 1.097 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 8,618 | 7,853 to 9,458 | 14,533 | **no** | 43 to 52 | 28.3 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 8,794 | 8,013 to 9,651 | 14,247 | **no** | 43 to 51 | 28.8 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 5,727 | 5,218 to 6,285 | 6,818 | **no** | 65 to 79 | 60.3 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 7,158 | 6,522 to 7,855 | 9,479 | **no** | 52 to 63 | 43.4 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 6,910 | 6,296 to 7,583 | 9,676 | **no** | 54 to 65 | 42.5 |

**Rejected for plants larger than its region: 5 of 5 lie outside.**

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.057. The interval is a factor of 1.039 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 14,266 | 13,725 to 14,829 | 14,533 | yes | 28 to 30 | 28.3 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 14,016 | 13,484 to 14,569 | 14,247 | yes | 28 to 30 | 28.8 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 6,845 | 6,585 to 7,115 | 6,818 | yes | 58 to 62 | 60.3 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 9,252 | 8,901 to 9,617 | 9,479 | yes | 43 to 46 | 43.4 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 9,252 | 8,901 to 9,617 | 9,676 | **no** | 43 to 46 | 42.5 |

**Rejected for plants larger than its region: 1 of 5 lie outside.**

## A checkpoint, saved and brought back once

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.037. The interval is a factor of 1.033 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 47.3 | 45.8 to 48.8 | 47.7 | yes |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 55.1 | 53.4 to 57.0 | 60.4 | **no** |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 41.8 | 40.5 to 43.2 | 42.2 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 46.4 | 44.9 to 48.0 | 47.8 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 46.6 | 45.1 to 48.1 | 47.9 | yes |

**Rejected for plants larger than its region: 1 of 5 lie outside.**

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.034. The interval is a factor of 1.035 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 48.3 | 46.7 to 50.0 | 47.7 | yes |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 58.5 | 56.5 to 60.6 | 60.4 | yes |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 42.3 | 40.9 to 43.8 | 42.2 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 47.9 | 46.3 to 49.6 | 47.8 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 47.9 | 46.3 to 49.6 | 47.9 | yes |

All 5 larger plants lie inside.

## Both together

An hour after which one checkpoint is saved and brought back, from the two sums of work. The bounds are the sums of the two intervals' bounds.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Checkpoint's share | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 14,315 | 13,772 to 14,879 | 14,581 | yes | 0.33% | 28 to 30 | 28.2 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 14,074 | 13,541 to 14,629 | 14,307 | yes | 0.42% | 28 to 30 | 28.7 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 6,887 | 6,626 to 7,159 | 6,860 | yes | 0.61% | 57 to 62 | 59.9 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 9,300 | 8,948 to 9,667 | 9,527 | yes | 0.50% | 43 to 46 | 43.1 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 9,300 | 8,948 to 9,667 | 9,724 | **no** | 0.49% | 43 to 46 | 42.3 |

## Where the time goes

Mean of 24 hours. Each unit is timed inside the hour. The other parts are done once more on the same stocks and must give the same digests.

| Cause | 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 180 components, 31 + 6 units, 60 tanks, month 1 | 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 150 components, 12 + 5 units, 52 tanks, month 6 | 220 components, 18 + 8 units, 75 tanks, month 9 |
|---|---|---|---|---|---|
| units DRUM | 21.2% | 13.6% | 21.2% | 19.7% | 22.6% |
| receipts into tanks | 18.8% | 23.1% | 19.2% | 19.0% | 20.0% |
| receipts of the units' splits | 15.5% | 17.2% | 16.3% | 15.7% | 16.8% |
| units SPLIT | 8.2% | 13.5% | 7.9% | 7.7% | 8.7% |
| digests of the units' streams | 7.3% | 8.5% | 7.6% | 7.4% | 7.8% |
| audits of the units | 4.7% | 5.0% | 4.9% | 5.4% | 4.4% |
| balance of the whole site | 4.5% | 3.5% | 5.2% | 4.5% | 4.5% |
| draws from tanks | 3.7% | 2.5% | 3.7% | 4.2% | 2.9% |
| units CUT | 3.3% | 2.1% | 3.1% | 3.7% | 2.5% |
| units HCU | 3.1% | 2.0% | 3.1% | 3.6% | 2.5% |
| records of the hour | 2.4% | 1.7% | 2.6% | 2.9% | 2.1% |
| balance of the process | 0.5% | 0.5% | 0.5% | 0.5% | 0.4% |
| heat of the charges | 0.4% | 0.3% | 0.5% | 0.5% | 0.3% |
| elements of the units' streams | 0.4% | 0.4% | 0.4% | 0.4% | 0.4% |
| units BUFFER | 0.0% | 0.0% | 0.0% | 0.1% | 0.0% |
| without a name | 5.9% | 6.0% | 3.9% | 4.6% | 4.0% |
| **named** | **94.1%** of 9,544 µs | **94.0%** of 15,307 µs | **96.1%** of 9,332 µs | **95.4%** of 6,718 µs | **96.0%** of 14,011 µs |
