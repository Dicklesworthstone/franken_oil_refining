# RC-33.44: the two product columns behind a reformer, foretold, and the forecast fails in both

The rule allowed 2.0 K (root mean square) in each column. The first column misses the plant's marks by 15.96 K and the second by 2.90 K. Both are closer than a straight line (19.39 and 4.58 K), but the rule wanted both. The column for light hydrocarbons stays at level 2.

Tested on 2026-12-24 (UTC) on x86-64 Linux, on a clean clone of commit `e928cef59a0343a85a725520fc5f48d43c37776d`. The whole workspace passed on `a0fdf46` (3,044 tests, 0 failed), the same change on an earlier state of main. What main got in between is evidence, documents, rows of `close_policy.toml` and four test files of `forl-stream` and `forl-tankage`. A `cargo check` of the workspace, the lints, those tests and the four tests of `xtask` that read such files passed on the commit itself. A first run of these tests does not count: it shared its build folder with a later, unfinished change, Cargo took that change's library for this commit's, and one test of `light_column` failed. The run that counts, and this evidence, have a build folder that nothing else writes to. Nothing was run on aarch64. The tests pass when the numbers are those that the documents state, so a green test here means that the forecast still fails by as much.

| Criterion | State | Where it is shown |
|---|---|---|
| The forecast of both columns, and the rival's, stand on the bead before page 172 was opened, and the file holds the same numbers | Met: rule 23:53:20 UTC on 2026-12-23, two changes stated at 00:05:57 on 2026-12-24 before any column was calculated, forecast 00:33:10, page opened 00:33:42. The file's SHA-256 stands in the forecast's comment | The bead's comments, `light_column_reformer_forecast.tsv` |
| FORL and a second calculation that shares no code with it agree on every number | Met: the largest difference is 5e-7 of the printed unit, the rounding of the posted file. Both read the same constants | `test_light_column_reformer.txt`, `log.jsonl` |
| The columns of RC-33.42 and RC-33.43 give the same numbers as before | Met: both tests hold the posted numbers of then | `test_light_column.txt`, `test_light_column_second.txt` |
| The condenser's phases are in equilibrium, and no substance and no heat is lost | Met | `test_light_column_reformer.txt`: `the_condenser_leaves_the_plants_vapor`, `nothing_is_lost` |
| The nine new substances are held against measurements, and the largest misses are stated | Met for seven. Vapor pressures within 1.4%, but 1,2,4-trimethylbenzene misses by 2.5% at 20 bar. Heats within 2.0%. **Hydrogen and methane have no vapor pressure in this range, so nothing measured holds them here** | `test_hydrocarbons.txt`, `pure.txt` |
| The score follows the rule. A failure is reported as a failure, and the level follows | Met: failed in both columns, level 2 | `score.txt`, `docs/twin.md` |
| Every number of the plant stands in `figures.tsv` with its page, and is found again or marked as read from a picture | Met | `check_figures.txt` |
| The documents say what the columns can do, what they cannot, and which inputs are the author's | Met | `docs/twin.md`, "Four columns for light hydrocarbons"; `crates/forl-flowsheet/CONTRACT.md`; `docs/delivery/bridge_plan.md` |

## Numbers

| Mark of the plant, in stages from the condenser | Plant, °C | Forecast | Straight line | The author's simulation |
|---|---|---|---|---|
| First column, 0 (the condenser) | 42.71 | 25.83 | 25.83 | about 18 |
| 0.742 | 92.78 | 67.39 | 62.59 | 68.6 |
| 6.060 | 119.85 | 111.45 | 105.35 | 120.2 |
| 27.273 | 221.13 | 225.40 | 231.00 | 224.2 |
| Root mean square miss, K (2.0 allowed) | | **15.96, fails** | 19.39 | about 17 |
| Second column, 0.730 | 106.25 | 104.31 | 104.25 | 105.5 |
| 3.046 | 118.38 | 113.94 | 111.71 | 117.6 |
| 36.228 | 176.09 | 177.39 | 179.88 | 174.1 |
| Root mean square miss, K (2.0 allowed) | | **2.90, fails** | 4.58 | 1.31 |

## What was looked at after the answers were known

- **The condenser's mark does not fit the printed products.** At 42.71 °C the printed overhead leaves 6.72 t/h of vapor. The thesis prints 3.3.
- **The mark at 0.742** stands where there is no stage. If it is the vapor above the highest tray, the forecast has 81.84 °C there and misses by 10.94 K.
- **How warm the feed of the first column is** is not printed. 20 K warmer gives 119.94 °C at the third mark and still 15.27 K over all four.
- **The second column** would hold with a feed 10 K warmer (1.29 K) or with 0.7 or 0.8 of the printed reflux (1.12 and 1.40 K). The thesis supports none of these.
- **Reported beside the score, as the rule asked:** with an ideal solution the second column misses by 1.82 K, less than with the equation of state. The first column has no such rival, because hydrogen has no vapor pressure. With the paraffins in the rows where the thesis prints them, the columns miss by 17.88 and 4.23 K. With feeds 20 K colder 16.05 and 2.93 K, 20 K warmer 15.27 and 3.38 K.
- **One number was corrected on the bead at 00:43:49 UTC:** propane and the butanes stand in the printed vapor and LPG as they would at 22 to 33 °C, not at 25 to 35.

## What this does not show

- **That the column predicts a real one.** Four forecasts, four failures by the rule of 2.0 K.
- **Where the first column's miss comes from.** The products may belong to another month than the marks, a second cooler may follow the thermometer, or the column is wrong. The thesis does not decide it.
- **The plant's stages, pressures and reflux.** They are what the author entered in a simulator.
- **Hydrogen in the liquid.** The equation of state was not made for it, and nothing measured is compared.
- **The plant's LPG as a test.** Its six monthly analyses lie within about 1 mol in 100 of the forecast, but the feed was put together from the plant's own vapor and LPG.
