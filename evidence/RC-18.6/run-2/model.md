# What an hour costs on generated plants, and two models of it

Commit `353bcf3439da28dc299f4fd6dca2a53845126cb8`, aarch64-apple-darwin, release build, one core, load average 2.9. 52 plants took 0.3 minutes. Units are
given as L0 + L1. Each cost is the mean of 240 hours, none left out.

The rate of a plant with the 180 components, 60 tanks and 6 L1 units of G-SP-03a hangs on two things that the gate leaves open:

| Units at L0 | Cuts that a unit behind the separator sees | Measured, µs per hour | Refinery-years per core-hour |
|---|---|---|---|
| 14, an assumption | a third | 3,944 | **104** |
| 31, as in the composed hour of section 13.9 of the plan: 12 process units and 25 blends | a third | 6,511 | **63** |
| 14 | all | 8,067 | **51** |

These are rates of synthetic plants. What they lack: recycles, reactors and columns at L1 (the L1 units are drums at a fixed temperature), a
solver over the whole plant, utilities, observations, events, deliveries and liftings in the timed hours, the books of a period, forks, claims,
and a store for the records. Each further unit has one inlet and two outlets, and one of the L0 units is a gas buffer that costs next to nothing.
What makes them dearer than need be: every cut holds five elements, or seven and ash; each further unit fills a tank of its own every hour; and
the units behind naphtha and diesel see about 60 cuts, where the loop basis has 30.

The models are fitted to 30 designed plants with 30 to 120 components, 3 to 10 units at L0, 0 to 4 at L1, 15 to 45 tanks and months 1 to 12. The
intervals are 90%, from 16 random plants of that region (seed 20261226) that no fit has seen. For a larger plant an interval is only a check.

## An hour

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.116. The interval is a factor of 1.088 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 3,893 | 3,578 to 4,235 | 6,511 | **no** | 97 to 115 | 63.1 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 3,896 | 3,581 to 4,239 | 6,226 | **no** | 97 to 115 | 66.0 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 2,437 | 2,240 to 2,651 | 2,957 | **no** | 155 to 183 | 139.0 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 3,057 | 2,810 to 3,326 | 3,944 | **no** | 124 to 146 | 104.2 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 3,006 | 2,763 to 3,270 | 3,939 | **no** | 126 to 149 | 104.3 |

**Rejected for plants larger than its region: 5 of 5 lie outside.**

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.025. The interval is a factor of 1.024 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 6,273 | 6,124 to 6,424 | 6,511 | **no** | 64 to 67 | 63.1 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 5,869 | 5,730 to 6,011 | 6,226 | **no** | 68 to 72 | 66.0 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 2,844 | 2,777 to 2,913 | 2,957 | **no** | 141 to 148 | 139.0 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 3,864 | 3,773 to 3,958 | 3,944 | yes | 104 to 109 | 104.2 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 3,864 | 3,773 to 3,958 | 3,939 | yes | 104 to 109 | 104.3 |

**Rejected for plants larger than its region: 3 of 5 lie outside.**

## A checkpoint, saved and brought back once

**Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms.** The fit misses its own plants by a factor of up to 1.048. The interval is a factor of 1.046 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 14.1 | 13.5 to 14.7 | 15.5 | **no** |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 16.0 | 15.3 to 16.7 | 19.7 | **no** |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 13.6 | 13.0 to 14.2 | 14.3 | **no** |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 14.3 | 13.7 to 15.0 | 15.7 | **no** |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 14.5 | 13.9 to 15.2 | 16.1 | **no** |

**Rejected for plants larger than its region: 5 of 5 lie outside.**

**Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms.** The fit misses its own plants by a factor of up to 1.029. The interval is a factor of 1.036 either way.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |
|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 15.0 | 14.5 to 15.6 | 15.5 | yes |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 17.6 | 16.9 to 18.2 | 19.7 | **no** |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 14.1 | 13.6 to 14.6 | 14.3 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 15.3 | 14.8 to 15.9 | 15.7 | yes |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 15.3 | 14.8 to 15.9 | 16.1 | **no** |

**Rejected for plants larger than its region: 2 of 5 lie outside.**

## Both together

An hour after which one checkpoint is saved and brought back, from the two sums of work. The bounds are the sums of the two intervals' bounds.
The checkpoint's sum is rejected above. At the checkpoint's share of the time that hardly matters.

| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Checkpoint's share | Refinery-years per core-hour, predicted | Measured |
|---|---|---|---|---|---|---|---|
| 180 components, 31 + 6 units, 60 tanks, month 1 | 6,288 | 6,139 to 6,440 | 6,527 | **no** | 0.24% | 64 to 67 | 63.0 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 5,886 | 5,747 to 6,029 | 6,246 | **no** | 0.32% | 68 to 72 | 65.8 |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 2,858 | 2,791 to 2,927 | 2,971 | **no** | 0.48% | 140 to 147 | 138.3 |
| 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 3,880 | 3,788 to 3,974 | 3,960 | yes | 0.40% | 103 to 108 | 103.8 |
| 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 3,880 | 3,788 to 3,974 | 3,955 | yes | 0.41% | 103 to 108 | 103.9 |

## Where the time goes

Mean of 24 hours. Each unit is timed inside the hour. The other parts are done once more on the same stocks and must give the same digests.

| Cause | 180 components, 14 + 6 units, 60 tanks, month 1 (the gate's size) | 180 components, 31 + 6 units, 60 tanks, month 1 | 180 components, 14 + 6 units, 60 tanks, month 12 (the gate's size) | 150 components, 12 + 5 units, 52 tanks, month 6 | 220 components, 18 + 8 units, 75 tanks, month 9 |
|---|---|---|---|---|---|
| receipts into tanks | 19.0% | 22.2% | 19.1% | 18.5% | 19.8% |
| units DRUM | 17.2% | 10.6% | 17.3% | 16.0% | 18.0% |
| units SPLIT | 13.9% | 22.0% | 13.8% | 13.2% | 15.5% |
| receipts of the units' splits | 13.2% | 14.5% | 13.2% | 12.7% | 13.8% |
| digests of the units' streams | 9.0% | 10.2% | 9.1% | 8.8% | 9.3% |
| audits of the units | 5.2% | 4.8% | 5.2% | 5.6% | 4.8% |
| draws from tanks | 4.8% | 3.0% | 4.8% | 5.5% | 3.9% |
| units HCU | 4.5% | 2.8% | 4.5% | 5.0% | 3.7% |
| units CUT | 4.1% | 2.5% | 4.1% | 4.7% | 3.3% |
| balance of the whole site | 3.1% | 1.9% | 3.1% | 3.2% | 3.0% |
| records of the hour | 2.1% | 1.4% | 2.1% | 2.4% | 1.7% |
| heat of the charges | 0.5% | 0.3% | 0.5% | 0.5% | 0.4% |
| balance of the process | 0.4% | 0.4% | 0.4% | 0.4% | 0.3% |
| elements of the units' streams | 0.3% | 0.4% | 0.3% | 0.3% | 0.3% |
| units BUFFER | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% |
| without a name | 2.7% | 3.0% | 2.6% | 3.2% | 2.3% |
| **named** | **97.3%** of 3,838 µs | **97.0%** of 6,205 µs | **97.4%** of 3,831 µs | **96.8%** of 2,826 µs | **97.7%** of 5,928 µs |
