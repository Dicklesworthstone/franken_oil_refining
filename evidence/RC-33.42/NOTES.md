# RC-33.42: a refinery's dehexanizer foretold tray by tray, and the forecast fails

The column misses five measured temperatures of the dehexanizer in Porvoo by 5.70 K where 2.0 were allowed, and puts 7.89 kg of 100 kg of distillate with the wrong substance where 3.0 were allowed. Both rivals come nearer. The rule had the feed measured on its tray. Read as measured before a valve, the same column misses by 0.96 K and 1.44 kg. That was found after the answers were known and is no forecast.

Tested on 2026-12-24 (UTC) on x86-64 Linux, on a clean clone of commit `f4f2a729dd7f4c402c15cc44eb69c9a309ab7485`. The whole workspace passed on commit `0b53044`, which differs in one file, `crates/forl-world/tests/rc_18_history.rs`; that test and a check of the whole workspace ran on the commit itself (3,011 tests, 0 failed). It was not run on aarch64. The tests pass when the numbers are those that the documents state, so a green test here means that the forecast still fails by as much.

| Criterion | State | Where it is shown |
|---|---|---|
| The rule stands on the bead before any digit of the paper is read, and the forecast before any temperature or product composition is | Met: rule 22:37:59 UTC, forecast 22:42:46, answers read 22:43:22, all on 2026-12-23 | The bead and its comments |
| Every number taken from the paper is a row in `figures.tsv` with its page, and the paper check finds each one again in the text | Met | `check_figures.txt` |
| The test calculates the posted forecast again and holds the score fast, with both rivals | Met: 56 numbers for each of three ways | `test_light_column.txt` |
| Every substance and all heat that go into the column come out again, and every state outside the law's range is refused | Met | `test_light_column.txt`: `nothing_is_lost`, `what_a_column_cannot_do_is_refused`; `test_hydrocarbons.txt`: `what_lies_outside_is_refused` |
| A second calculation in Python, which shares no code with FORL, gives the same numbers, and the largest difference is stated | Met: the largest difference is 5e-7 of the printed unit, the rounding of the posted file. Both read the same constants | `test_light_column.txt`, `log.jsonl` |
| Peng-Robinson with the constants used gives measured vapor pressures of the 27 substances of the table, and the misses stand in `docs/twin.md` | Met for 28 substances, one more than planned. Not every substance has a measured curve at each of the four pressures | `pure.txt`, `test_hydrocarbons.txt` |
| The end-to-end script passes from a clean clone and writes one JSON line per number | Met: 168 numbers and 21 verdicts | `e2e_rc_33_light_column.txt`, `log.jsonl` |
| `docs/twin.md` states the result against the rule, whether it held or failed, and gives the unit its level | Met: level 2 for the column, together with RC-33.43. This plant alone would give it level 1 | `docs/twin.md`, "Two columns for light hydrocarbons" |

## Numbers

| | Measured | Forecast | Sharp cut | Fenske |
|---|---|---|---|---|
| Overhead, °C | 74.9 | 74.91 | 73.57 | 73.66 |
| Tray 34 | 85.6 | 93.60 | 83.62 | 83.69 |
| Tray 31 | 87.4 | 96.89 | 88.65 | 88.71 |
| Tray 4 | 125.3 | 127.51 | 133.90 | 133.84 |
| Bottoms | 139.8 | 137.88 | 140.60 | 140.53 |
| Root mean square miss, K (2.0 allowed) | | **5.703** | 4.044 | 4.010 |
| Wrong substances in 100 kg of distillate, kg (3.0 allowed) | | **7.887** | 7.397 | 6.350 |

## What was looked at after the answers were known

- With the feed at 120.4 °C before a valve at 400 kPa: 0.956 K and 1.436 kg. At 1 MPa: 0.957 K and 1.445 kg. The reboiler then gives 17.8 MW instead of 9.1 (`after.txt`).
- No efficiency from 0.5 to 1.0 mends the forecast: the temperatures miss by 5.2 to 6.3 K.
- With an ideal solution instead of the equation of state, and the feed before its valve: 1.01 K and 2.21 kg. With the critical data of the PSRK table: 0.98 K and 1.11 kg.

## What this does not show

- **Where the feed's thermometer stands.** The paper does not say. That it stands before a valve is a guess that fits.
- **That the column predicts.** The good numbers came after the answers. RC-33.43 tests the second reading on another plant.
- **Raw measurements.** The authors reconciled the compositions so that the balances close.
- **The heat of reboiler and condenser.** The paper does not print it.
- **Flooding, side draws, a second feed or water.** The model has none of them.
