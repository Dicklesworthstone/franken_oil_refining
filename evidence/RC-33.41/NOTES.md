# RC-33.41: the steam boiler behind a refinery's gas turbine, foretold in three steps

None of the three steps holds, and the unit enters at level 1. The first law gives 71.6 t/h of steam for the winter and 78.1 for the frost, where the flow sheets of Trecate's turbine boiler print 60.8 and 62.3 and 5% was allowed. The boiler law finds no pinch within its range. The sheets leave 8.1 of 141 and 11.8 of 153 MW of the fuel's heat without a place.

Tested on 2026-12-23 on x86-64 Linux, on a clean clone of commit `775561f190a84a125defeac41f169f622cf6b983`. The whole workspace passed on the same commit (2,967 tests, 0 failed). It was not run on aarch64. The tests pass when the numbers are those that the documents state, so a green test here means that the forecasts still fail by as much.

| Criterion | State | Where it is shown |
|---|---|---|
| The rule stands on the bead before any further digit of page 85 is read, and each of the three forecasts before its answer is read | Met: rule 22:15:57 UTC, inputs opened from 22:16:50. Step 1 posted 22:17:59, read 22:18:04. Step 2 posted 22:19:12, the frost's chimney read 22:19:20. Step 3 posted 22:22:19, read 22:22:31, all on 2026-12-23 | The bead and its comments |
| Every number taken from the page is a row in `figures.tsv` with its page, and the paper check finds each one again in the text | Met: 24 numbers for each state | `check_figures.txt` |
| The test calculates the three posted forecasts again and holds the score fast, with the rival | Met | `test_exhaust_boiler.txt` |
| Heat and mass that go into the boiler come out again, and every state outside the law's range is refused | Met | `test_exhaust_boiler.txt`: `heat_and_mass_come_out_again`, `it_refuses` |
| A second calculation in Python, which shares no code with FORL, gives the same numbers, and the largest difference is stated | Met: the largest difference is 0.0001%. Both read FrankenSim's gas records | `test_exhaust_boiler.txt`, `log.jsonl` |
| The end-to-end script passes from a clean clone and writes one JSON line per number | Met: 9 numbers and 12 verdicts | `e2e_rc_33_exhaust_boiler.txt`, `log.jsonl` |
| `docs/twin.md` states the result against the rule, whether it held or failed, and the unit stands at level 1 | Met | `docs/twin.md`, "The steam boiler behind a refinery's gas turbine" |

## Numbers

| Step | Foretold | Printed | Miss | Allowed |
|---|---|---|---|---|
| 1. Winter's net steam, first law | 71.64 t/h | 60.8 | **+17.8%** | 5% |
| 2. Boiler law with the winter's pinch | refused: 71.7 K, the rule ends at 60 | 62.3 t/h, 200.0 °C | **fails** | 3%, 5 K |
| 2. Rival: a copy of the winter | 66.33 t/h, 200.0 °C | 62.3 t/h, 200.0 °C | +6.5%, 0 K | |
| 3. Frost's net steam, first law | 78.13 t/h | 62.3 | **+25.4%** | 5% |

## What was looked at after the answers were known

- Water adds up within 0.03 t/h, gas within 0.02%, and the fuel's heat is the printed total. 5.75% and 7.70% of it have no place (`after.txt`).
- The refinery's study of the air prints the same chimney. Its diameter, speed and temperature give 526.2 t/h at 204.9 °C, and the sheets have 528.1 to 538.9 t/h at 200.0 °C. That row had been opened for RC-33.38 and was not looked at before the score.
- The frost has 9% more fuel, 9% more electricity and 2% more gas, but the same chimney and only 2.5% more steam.

## What this does not show

- **That a boiler behind a turbine follows this law.** No boiler with measured gas and steam was found.
- **Where the missing heat goes.** The report names no other user of the exhaust.
- **A plant's measurement.** The report does not say how the sheets were made, and the chimney is exactly 200.0 °C in both states.
- **A pinch for any boiler.** `examples/turbine_with_boiler.rs` uses 15 K, which is invented (`example.txt`).
