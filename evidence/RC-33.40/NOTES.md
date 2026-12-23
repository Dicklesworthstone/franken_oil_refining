# RC-33.40: the catalyst that a second refinery's cracker moves, foretold from its coke

The forecast fails on both counts, and no level changes. From the coke and the temperatures on the flow sheet of Trecate's cracker, FORL's regenerator says 28.6 t/min of catalyst, where the sheet prints 22, and 50.0 t/h of steam, where it prints 70. 10% was allowed for each.

Tested on 2026-12-23 on x86-64 Linux, on a clean clone of commit `775561f190a84a125defeac41f169f622cf6b983`. The whole workspace passed on the same commit (2,967 tests, 0 failed). It was not run on aarch64. The tests pass when the numbers are those that the documents state, so a green test here means that the forecast still fails by as much.

| Criterion | State | Where it is shown |
|---|---|---|
| The rule stands on the bead before any digit of page 34 is read, and the forecast with its SHA-256 before circulation and steam are read | Met: rule 21:54:29 UTC, inputs opened 21:55:48, forecast posted 21:59:16, answers opened 21:59:25, all on 2026-12-23. SHA-256 `66bb9d7a305d3a69385512b1dbda7be52b32d96d4e2366bee711d96864346e1f` | The bead and its comments. `digest.txt`: the file in the repository still has it |
| Every number taken from the page is a row in `figures.tsv` with its page, and the paper check finds each one again in the text | Met: 15 numbers of the sheet | `check_figures.txt` |
| The test calculates the posted forecast again with FORL's card and holds the score fast, with rivals and variants | Met | `test_plant_cracker_catalyst.txt` |
| A second calculation in Python, which shares no code with FORL, gives the same numbers, and the largest difference is stated | Met: the largest difference is 0.017%. The two have different gas records, NASA's and FrankenSim's, which was said when the forecast was posted | `test_plant_cracker_catalyst.txt`, `log.jsonl` |
| The end-to-end script passes from a clean clone and writes one JSON line per number | Met: 20 numbers and 10 verdicts | `e2e_rc_33_cracker_catalyst.txt`, `log.jsonl` |
| `docs/twin.md` states the result against the rule, whether it held or failed, and no level rises | Met | `docs/twin.md`, "The catalyst of a second refinery's cracker, foretold from its coke" |

## Numbers

| Who | Catalyst, t/min | Miss | Steam, t/h | Miss |
|---|---|---|---|---|
| Printed on the sheet | 22 | | 70 | |
| **The law** | 28.61 | **+30.0%** | 50.01 | **−28.6%** |
| Rival: 0.59 wt% of coke on the catalyst, Burgas's median | 35.31 | +60.5% | | |
| Rival: the same, scaled by 180 K over 151 K | 29.62 | +34.6% | | |
| 4.5 wt% hydrogen in the coke | 27.54 | +25.2% | 48.38 | −30.9% |
| 8.1 wt% hydrogen | 29.95 | +36.1% | 52.04 | −25.7% |
| As much monoxide as dioxide in the bed, the rest burned in the boiler | 20.16 | −8.4% | 99.36 | +41.9% |
| No heat loss | 29.04 | +32.0% | 50.01 | −28.6% |

Not judged: 146.0 thousand Nm³/h of wet flue gas behind the boiler, where the sheet prints 144 to the chimney.

## What was looked at after the answers were known

- 0.68 mol of monoxide for each mol of dioxide brings the catalyst to 22 t/min. The steam is then 88.8 t/h, 27% too high.
- Bed and boiler together leave 8.5% of the coke's heat without a place, 11 of 132 MW.
- By the printed numbers the spent catalyst carries 0.95 wt% more coke than the regenerated one. In Burgas it is 0.51 to 0.72.

## What this does not show

- **That the regenerator's heat balance is wrong.** The assumption that all carbon burns in the bed failed. Nothing on the sheet says how much monoxide leaves the bed.
- **That monoxide is the reason.** It would explain the direction of both misses. One share of it does not explain both amounts.
- **A plant's measurement.** The sheet does not say how its numbers were made. They are round, and one is called a mean.
- **The products.** The sheet prints them by volume and without densities, so the riser was not asked.
- **The furnace of the feed**, whose heat and fuel stand on the same sheet and were not opened.
