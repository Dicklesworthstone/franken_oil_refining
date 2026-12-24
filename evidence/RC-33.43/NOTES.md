# RC-33.43: a debutanizer in its test run, foretold, and the forecast fails by 0.29 K

Three of the four counts of the rule hold, and both rivals are beaten twice. The three temperatures of the column miss by 2.29 K where 2.0 were allowed, so the forecast fails. The rule compared the lower thermometer with tray 2. A footnote of the paper puts it on tray 3, and there the same forecast misses by 0.93 K. I saw that after the score, so the verdict stays, and the column stands at level 2, not 3.

Tested on 2026-12-24 (UTC) on x86-64 Linux, on a clean clone of commit `f4f2a729dd7f4c402c15cc44eb69c9a309ab7485`. The whole workspace passed on commit `0b53044`, which differs in one file, `crates/forl-world/tests/rc_18_history.rs`; that test and a check of the whole workspace ran on the commit itself (3,011 tests, 0 failed). It was not run on aarch64. The tests pass when the numbers are those that the documents state, so a green test here means that the forecast still fails by as much.

| Criterion | State | Where it is shown |
|---|---|---|
| The rule stands on the bead before any digit of the paper is read, and the forecast before any answer is | Met: rule 22:48:30 UTC, forecast 22:51:17, answers read 22:51:38, all on 2026-12-23 | The bead and its comments |
| Every number taken from the paper is a row in `figures.tsv` with its page, and the paper check finds each one again in the text | Met | `check_figures.txt` |
| The test calculates the posted forecast again and holds the score fast, with both rivals | Met: 29 numbers for the column, 28 for each rival | `test_light_column_second.txt` |
| The column is the one of RC-33.42 without a changed line in its laws, and both columns run through the same code | Met: one kernel and one shared test module. After both forecasts the kernel's upper limit for a tray's efficiency was lowered from 1.2 to 1, which touches neither | `test_light_column_second.txt` |
| A second calculation in Python, which shares no code with FORL, gives the same numbers, and the largest difference is stated | Met: the largest difference is 5e-7 of the printed unit, the rounding of the posted file. Both read the same constants | `test_light_column_second.txt`, `log.jsonl` |
| The end-to-end script passes from a clean clone and writes one JSON line per number | Met: 85 numbers and 22 verdicts | `e2e_rc_33_light_column_second.txt`, `log.jsonl` |
| `docs/twin.md` states the result against the rule, whether it held or failed, and gives the unit its level | Met: failed, level 2 | `docs/twin.md`, "Two columns for light hydrocarbons" |

## Numbers

| | Measured | Forecast | Sharp cut | Fenske |
|---|---|---|---|---|
| Feed after its valve, °C (2.0 K allowed) | 69.3 | 70.26, holds | | |
| Overhead | 49.9 | 49.30 | 49.43 | 49.44 |
| Lower thermometer, by the rule on tray 2 | 96 | 99.80 | 106.74 | 106.74 |
| Return from the reboiler | 109 | 108.04 | 108.79 | 108.78 |
| Root mean square miss of these three, K (2.0 allowed) | | **2.289, fails** | 6.210 | 6.206 |
| Wrong substances in 100 mol of top product (1.0 allowed) | | 0.159, holds | 0.286 | 0.285 |
| The same in the bottoms (1.0 allowed) | | 0.398, holds | 0.654 | 0.652 |

## What was looked at after the answers were known

- On tray 3 the forecast has 97.13 °C, and the three temperatures miss by 0.928 K. Sharp cut 5.029, Fenske 5.026, the authors' own simulation 0.911.
- With the printed bottoms, the liquid of the lowest tray boils at 97.7 °C at the least, so a thermometer that shows 96 does not stand there. The first explanation on the bead looked for the miss in the liquid or the reboiler. It was withdrawn at 23:17:00 UTC.
- With an efficiency of 0.64 instead of O'Connell's 0.698 all four counts would hold.
- With the measured feed, 7% more than the products' sum, the bottoms would miss by 10.4 mol in 100.

## What this does not show

- **That the column predicts.** By the rule as it was posted the forecast failed. A third column, with each thermometer's place settled beforehand, can decide.
- **Which plant this is.** The paper does not name it.
- **The heat of reboiler and condenser.** The paper does not print it.
- **Independent rivals.** Sharp cut and Fenske use the same boiling points as the column.
