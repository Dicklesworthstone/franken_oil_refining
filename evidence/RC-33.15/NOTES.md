# RC-33.15: the crude tower, tray by tray, in a state file

Measured in the night from 2026-12-22 to 2026-12-23 on native aarch64 macOS, on a clean clone of commit `2c32f5042ec300c7006c8408bc69e6723dd7e1e2`. On the same clone the whole workspace passed
(2,732 tests in 356 files, 0 failed) and eight `xtask` lints exited 0. The tests ran with `CARGO_PROFILE_DEV_OPT_LEVEL=1`, the scripts in the
release profile. Nothing was run on x86-64.

| Criterion | State | Where it is shown |
|---|---|---|
| Every stage and stream for each of 24 hours, every number with unit, source and level, no row for a size that no source prints | Met | `crude_log.jsonl`: 45,360 rows, 1,890 an hour, for the condenser, 42 trays, 18 strippers' trays and 27 streams. `test_plant_crude_state.txt`: the list of quantities is complete, and no width, height or tray spacing is among them |
| The first hour is RC-33.14's tower exactly, and two runs give the same bytes | Met | `test_plant_crude_state.txt` compares temperatures, flows and every cut of every product to the last digit. `e2e_rc_33_crude_state.txt` runs the example twice. 4,442,772 bytes, BLAKE3 `68cfde8de121c95f5215c33ff4843f983440e2f16cb0fea9774d371396866ae1` |
| A checker that does not use FORL finds mass and heat balanced within 1 part in 10^9, over the tower and over every tray | Met | `crude_log.jsonl`, written by `scripts/plant/check_state.py`: 1,008 balances of a cut over the tower, 48 of heat, 648 streams whose cuts add up to their flow, 3,456 of a tray, condenser or cooler. The largest gap is 2 parts in 10^15 |
| One planted fault is found for each check, and the file of RC-33.7 still passes unchanged | Met | `crude_log.jsonl`: 14 faults, each found by its own check. `refinery_log.jsonl`: the refinery's file has the same digest as before, `9bca56080c55f42042b057fe7da81d59acdf6e8ba5c6f494895313e017582586`, and passes all its checks |

The two state files are not stored here. The commands in the records write them again, and the digests say whether they are the same.

## What else the records show

- All 22 printed figures of an hour stand in `figures.tsv` and are equal to it, 528 over the day.
- The density of the hot liquid follows a law for light oils. It stands 0.2, 0.7, 1.4, 2.3 and 3.4% above a table of the National Bureau of
  Standards of 1937 at 100, 200, 300, 400 and 499 °F.
- The tower has 24 to 28% more vapor than the authors' own simulation on the ten trays where their chart can be turned into tonnes. The chart
  gives shares of a largest flow that is not printed. Mass balances over the upper tower give that flow, and close within 3.5 t/h.
- `reference_score.txt`: with 30% more heat of vaporization the vapor on tray 16 falls from 678 to 599 t/h and the measured temperatures are missed
  by 9.3 K, as good as before (9.2 K). The plant's record cannot tell which flow is right.

## Two faults of our own, found on the way

- The checker's rewrite broke its path for the refinery's file at first. The run on that file, which is part of this bead's fourth criterion, showed it.
- The checker passed over the printed heat of the three pumparounds without a word, because it skipped everything in joules. The count of compared
  figures (19 of 22) gave it away. Now all 22 are compared. Neither fault reached `main`.

## What this does not show

- A day in a plant. The 24 hours are 24 steady states, and the change from one to the next is invented.
- That a scene can be drawn from the file. No scene reads it yet.
- The tower's width or height. RC-33.16 looks for the width in flooding figures that the paper prints.
- The tray on which the feed enters. The paper does not print it. Tray 39 is where the authors' computed temperatures jump.

In the records, the build folder is written as `$CARGO_TARGET_DIR` and the output folder as `OUT`. Nothing else was changed.
