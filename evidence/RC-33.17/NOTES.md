# RC-33.17: do the cracker's factors, set on one plant, foretell another?

No. Measured on 2026-12-23 on native aarch64 macOS, on a clean clone of commit `87497259a5107a7073f29793107aaa8542c28b96`. The whole workspace passed there
(2,753 tests in 359 files, 0 failed) with eight `xtask` lints at exit 0. The tests ran with `CARGO_PROFILE_DEV_OPT_LEVEL=1`. Nothing was run on x86-64.

The second plant is a UOP unit in the Asia-Pacific region (Pashikanti, Virginia Tech 2011). It prints no riser size. So the activity was set to its conversion, 73.70 wt%,
and nothing else was set. The extra coke stayed the first plant's factor. The rule was written on the bead before anything was calculated: the bed has to be missed by less than half
of what a copy of the first plant misses by, and gasoline and coke by no more than the plant's own six other days differ from their average.

| Model minus plant | Bed, K | Gasoline, wt% | Gas, wt% | Coke, wt% |
|---|---|---|---|---|
| Allowed | 23.8 | 2.53 | - | 1.00 |
| A copy of the first plant | +47.6 | +0.79 | +3.09 | -0.23 |
| FORL, full burn with the plant's 2.8% oxygen | +455.4 | +9.45 | -7.28 | +1.47 |
| FORL, carbon monoxide as in the gas that the catalyst carried over, 2.8% oxygen | +230.7 | +9.34 | -7.29 | +1.60 |
| FORL, the same without free oxygen | +308.9 | +9.39 | -7.29 | +1.55 |

The factors fail on all three counts and for every way to burn the coke. The copy passes on both yields.

| Criterion | State | Where it is shown |
|---|---|---|
| Every figure of the second plant stands in `figures.tsv` with its page and kind, the script finds it, and the gap in the plant's weights is stated | Met | 84 rows. `check_figures.txt`: 65 of 65 sources and 1,322 figures, no failure. 146 of all figures stand in pictures and were read by eye, seven of them this plant's. The gap: the products leave 9.45 wt% of the feed, more than any coke this plant reported (4.8 to 6.3 on six other days) |
| The riser and the regenerator are judged by the rule, beside the rival, and all four foretold numbers are reported | Met | The table above. `test_plant_cracker_second.txt`, `rc_33_cracker_second/.../log.jsonl` |
| A second calculation without FORL gives the same riser, circulation and bed | Met where the card has an answer, see below | FORL's riser equals SciPy's at all six beds, within 0.02 wt% and 0.1 K. The coupled card gives bed and circulation within 0.1 K and 1 in 1,000 for the two cases that it can hold |
| `docs/twin.md` states the outcome, and the regenerator's level changes only if the rule is met | Met | Section 3. The regenerator stays at 0. The riser stays at 3 for its own plant, with the failure at the second beside it |

## What does not fit

- **The beds in the table are SciPy's.** The card searches up to 1,250 K. With full burn and without free oxygen the bed lies above that, so it refuses. It says "did not converge" (107) and not "too hot" (110),
  because the riser's 20 steps cannot follow so active a catalyst at the cool end of the search. The test checks this reason. A flue gas with carbon monoxide and
  free oxygen together cannot be written into the card at all. That row's bed exists only in the second calculation.
- **3.65 wt% of the converted oil were never weighed**: conversion 73.70, less 43.05 gasoline, 21.21 gas and 5.80 coke. The model and the copy both hand out the whole conversion, so in either the
  misses add up to +3.65. The copy's miss in gas is mostly this gap. The model's +9.4 and -7.3 are far beyond it. If the lost weight was gas, the model's gas is up to 3.65 further off.
- "No more than the six days differ from their average" was read as the day furthest from it, which is the generous reading. The model misses gasoline by more than three times that.
- The plant's coke is the average of six other days, because its own weights give none for the day that was calculated.

## Seen after the rule had failed

With the bed held at the plant's 953 K, the regenerator's heat asks for 5.06, 6.18 and 5.95 wt% coke in the three cases. The riser makes 7.64. Of gas and gasoline together the riser
turns 21% into gas and the plant 33%. So the fault seems to lie in the riser. This rests on the hydrogen in the coke (7%) and the heat loss (1.5 MW), which are assumed.

## Also changed

`excess_o2_frac` counted oxygen beyond what the coke needs. Plants print oxygen as a share of the dry flue gas, and now the card means the same: 2.8% there is 14.8% beyond the need. The card
is `four-lump@3.0.0`. The test `bd_113_fcc` holds a bed of 970.22 K that was worked out again outside FORL, before it was 975.98. Its case for "too hot" has 14 s of contact instead of 12, because 12 s now end
2 K below the limit. A second reader (another Claude session) worked out the air from the share again and found it right, and read the rule against the test.

## What this does not show

- That a cracker cannot be foretold. One set of published constants with two factors failed at one other plant.
- Anything about the riser's outlet or circulation there: the outlet was given, and the plant prints no circulation.
- A run on x86-64.

In the records, the build folder is written as `$CARGO_TARGET_DIR` and the output folder as `OUT`. Nothing else was changed.
