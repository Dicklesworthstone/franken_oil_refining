# RC-33.2: the cracker against a working unit

Commit `bfa6eae`, native aarch64 macOS, on a clean clone with `CARGO_PROFILE_DEV_OPT_LEVEL=1`. On the same clone the whole
workspace passed (2,508 tests) and eight `xtask` lints exited 0. x86-64 was not run.

| Criterion | Where it is shown |
|---|---|
| The constants and the slip correlation are on a page of a source | `test_plant_figures.txt` checks the figures' form, and `test_plant_cracker.txt` that the card carries them as printed. `scripts/plant/check_figures.py` found all 224 figures in the 11 papers on 2026-12-22 |
| Fitted on any one point, at most 5 wt% gasoline and 0.7 wt% coke on average at the other three | `test_plant_cracker.txt`, the lines "fitted on 1", "2", "3" and "4": 3.0 to 4.3 and 0.19 to 0.53. The worst single miss is 6.2 gasoline, 0.62 coke and 33 K at the outlet |
| Elements close exactly, and the solve converges over the operating box | `test_bd_113_fcc.txt`. Of 1,125 operating points, 1,123 converge. The other two refuse with code 108, because their coke cannot heat the oil |
| README follows the examples | `examples.txt` holds the four runs that README describes |

In the records, the build folder is written as `$CARGO_TARGET_DIR` and the clone as `.`. Nothing else was changed.

What this does not show: that the two factors carry over to another unit, or how the plant burned its coke. With full burn and no
cooler, the regenerator runs 12 to 128 K hotter than the plant's. `docs/twin.md` says both.
