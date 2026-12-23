# RC-33.22: does the cracker follow its plant once a run has also set its heat and its gas?

No. Measured on 2026-12-23 on x86-64 Linux, on a clean clone of commit `2d5e0a97c532`. The whole workspace passed there (2,821 tests in 341 runs, none failed). This commit was not run on aarch64.

The data are the 35 runs of RC-33.21. Each run in turn sets four factors (activity, gas, extra coke, and one on all heats of cracking) and the other 34 are foretold. The rule was written on the bead at
08:40 UTC on 2026-12-23, before any pair had been foretold with a factor on heat or gas. The model knows how much hydrocracked oil is in the feed, so one rival knows it too.

| Root mean square miss over 1,190 pairs | Model | Copy | Copy that knows the feed | Setting runs that beat both, of 35 |
|---|---|---|---|---|
| Conversion, wt% | 4.85 | 2.71 | **2.25** | 0 |
| Gasoline, wt% | 2.67 | 1.86 | **1.77** | 0 |
| Gas, wt% | 2.61 | 1.60 | **1.29** | 0 |
| Coke, wt% | **0.18** | 0.29 | 0.39 | 33 |
| Temperature of the bed, K | 23.3 | **13.1** | **13.1** | 0 |

The rule asked for conversion, gasoline, coke and the bed, all four. **It gets coke only, so no level changes.**

| Criterion | State | Where it is shown |
|---|---|---|
| Parts 1 to 8 are reported with both rivals and all variants, misses first | Met | The table above and `score_cracker_follows.txt` |
| A second calculation without FORL gives the same factors, yields, circulation and bed for every run and every pair | Met | `test_plant_cracker_follows.txt`, `e2e_rc_33_cracker_follows.txt`. FORL's coupled card solves all 1,190 pairs, one of them only since RC-33.21 changed its search |
| `docs/twin.md` states the outcome in the rows of the riser and the regenerator, and the levels change only as the rule says | Met | Both rows and the section on the 35 runs |

## Variants, none of them judged

- Only earlier runs setting later ones, only the same catalyst, without the law for the feed, with the coke's hydrogen of the day, without the factor on gas: conversion, gasoline and the bed lose to both
  rivals in each of them.
- **Set by the run just before (34 pairs):** gas is 1.23 and beats the plain copy (1.29), but not the copy that knows the feed (0.89). Conversion (2.90), gasoline (1.90) and the bed (18.3 K) lose.
- **Without the factor on heat** 1,077 of 1,190 pairs have no answer: with the published heats, the catalyst that the plant circulates can't be reached.
- **September 2018, foretold from each run:** gas (1.29 against 3.44) and coke (0.56 against 0.91) beat both rivals, conversion (7.9), gasoline (7.0) and the bed (17 K) don't.
- **September 2022:** only coke does.

## Seen after the verdict

- **The model answers far too strongly to the riser's outlet.** Ten kelvin more give it 6.1 wt% more conversion, because its heat balance asks for 2.8 kg more catalyst per kilogram of oil. The authors' own
  regression gives 1.2 wt% at a fixed ratio. In the 35 runs the outlet moves by only 2.5 K (one standard deviation), so they can't settle its effect alone.
- **Its coke goes with the plant's:** correlation 0.79 over all pairs. For conversion it is 0.12, and the laboratory law alone gets 0.73.

## What this does not show

- Four factors set on four figures describe any run. That a run is met by its own factors is no result.
- One plant over 16 months says nothing about another plant.
- A factor on heat hides a missing sink as well as wrong chemistry. It explains neither.
