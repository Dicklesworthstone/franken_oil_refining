# RC-33.4: the catalytic reformer against two plants

Commit `8e47fe8`, native aarch64 macOS, on a clean clone with `CARGO_PROFILE_DEV_OPT_LEVEL=1`. On the same clone the whole
workspace passed (2,557 tests) and eight `xtask` lints exited 0. x86-64 was not run.

| Criterion | Where it is shown |
|---|---|
| The unfitted comparison is printed | `test_plant_reformer.txt`, "the_laws_as_published": two published rate laws, Smith 1959 and Krane 1959, with their printed constants, beside four sets of measurements from two plants |
| Any fitted factor is scored on a quantity or reactor that did not set it | The same file, "factors_set_on_one_unit_help_the_other". Three factors set on one day of an Iranian unit at 27 bar are scored on a unit in the Asia Pacific at 11 bar, and the other way round |

One miss is counted as 5 K, 0.3 mol% or 2 wt%, and the table gives the root mean square.

| Plant | Smith as published | Krane as published | Krane, set on the other plant | Krane, set on itself |
|---|---|---|---|---|
| Asia Pacific, 11 bar | 3.48 | 2.60 | 1.31 | 1.15 |
| Iran, day 77 | 1.47 | 1.92 | 0.98 | 0.75 |
| Iran, day 160 | 1.51 | 2.05 | 1.17 | 1.03 (set on day 77) |
| Iran, day 317 | 1.37 | 1.66 | 1.14 | 1.45 (set on day 77) |

Also shown: atoms and heat close, the train refuses feeds and conditions that its data do not cover, and SciPy's solution of the same
beds differs by at most 0.25 K and 0.011 mol%. The plants' own analyses pay for 85 to 93% of the cooling at the Iranian unit and
102% at the other. `scripts/plant/check_figures.py` found all printed figures in the 35 sources on 2026-12-22 (817 figures, five of
them in pictures and not checked), and `scripts/plant/reformer_reference.py --check` reproduced its file.

In the records, the build folder is written as `$CARGO_TARGET_DIR`. Nothing else was changed.

What this does not show:

- That the model beats a simple guess within one unit. On days 160 and 317, "day 77's make added to the new feed" misses by 0.41 and
  0.61, and the model set on day 77 by 1.03 and 1.45. The model helps where there is no earlier day to copy.
- Benzene. With factors from the other plant it still comes out a third too low (5.3 against 7.9 wt%).
- The last bed late in a run. Set on day 77, the model has the third bed warm by 3 K on day 317. The plant's cooled by 11 K.
- Which published law is better at 27 bar. That depends on how the Iranian paper's C8 and heavier is split, which it does not print.
  Four splits were tried. The help from day 77 to the other plant holds for all four. The reverse fails in one of twelve cases
  (day 317, 1.06 to 1.33).
- The Iranian feed as printed. Four of its rows are labelled one step off. The test shows this from the oil's hydrogen and carbon.
- The plant networks. They still use the older card in `reformer::severity`, whose coefficients come from no publication.
