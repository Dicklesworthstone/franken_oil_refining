# RC-33.82: the refinery's own condenser, and a year of weather

**Six of nine judgments held, and the condenser stays on level 2.** At Qinshan's third plant, foretold before its tests were read, FORL's coefficient is missed by 11.62 in 100 where 15 were allowed. The steam's pressure is missed by 0.2053 kPa where 0.2 were allowed, and two guesses that know the design come nearer. The second calculation of the year fails in one quantity, the fans' power, by the letter of the rule.
**The fixed 0.05 bar is gone.** The refinery's condenser has tubes and cooling water, and its pressure follows the steam and the weather. Warm water costs the usual refinery 1.40 GWh over 2019. Nobody has measured that.

Recorded on 2026-12-26 (UTC) on a clean clone of commit `8439a6dc98261dec1abe205ba559fbf15557c7ca` on x86-64 Linux. The tests, the day, the year and the end-to-end script also ran on aarch64 macOS, on the same commit. The whole workspace passed on x86-64 on `9f58202c`, which has the same code (3,704 tests, 0 failed).

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 9 are carried out as written, and a failure is reported as a failure | Met. 2, 3 and 7 fail | `judged.md`; `rule.md` and `forecast.md` with their stamps; `judge_output.txt`; `test_condenser_qinshan.txt`; `test_condensing.txt`; `condensing_log.jsonl`; `condensing_year.txt`; `older_numbers_moved.txt`; `aarch64_time.txt` |
| The forecast for Qinshan and unit 8 is stamped before any number that it is judged by, or told beside, is read | Met | `forecast.md` with its stamps, and the times in `opened.txt` |
| No reader of the refinery's steam can still get the fixed 0.05 bar, and no document says that it is fixed | Met | `condensing_state.txt`; `examples/own_gas/mod.rs`; `docs/twin.md`, "The refinery's own condenser, and a year of weather" |
| The documents say what is still missing: products that get warmer with the water, refrigeration, air, dirt that grows, and the turbine's leaving loss | Met | the last lines of the same section |

## The judgments

| | Found | Allowed | |
|---|---|---|---|
| 1. Coefficient over the two tests at Qinshan | 11.62 in 100 | 15 | holds |
| 2. Pressure over the same tests | 0.2053 kPa | 0.2 kPa | fails |
| 3. Against two guesses that know the design | 0.2053 against 0.1995 and 0.1360 kPa | FORL smaller than both | fails |
| 4. Books of the condenser in the 24 hours, of condenser and tower in 8,644 hours of the year | 4.1e-12; 4.5e-12 and 4.4e-16 | 1e-9 | holds |
| 5. Each of the 8,760 hours of 2019 counted once | 5,316 answered, 3,328 without the fans' power, none refused, 106 incomplete, 10 without a report | all | holds |
| 6. Water above the wet bulb; pressure and power in the order of the water | at least 1.815 K; never against it | 0 K; 1e-9 | holds |
| 7. Second calculation | the day: 552 numbers of the condenser within the limits, and the fans within 9.0e-04; the year, 119 hours: the fans up to 1.4e-03 apart, 8 of 71 beyond the limit, all others within | pressures 2e-3, powers 1e-3, 0.01 K | fails |
| 8. Rows of the day that moved | 945 of 300,288, all of them of the condenser, its turbine part, its pumps and the tower; 336 new ones | only those | holds |
| 9. Time for 24 hours, two pairs on one host | 0.958 | 1.1 | holds |

The day's digest is `0ac49e1b4be6d3aae81b9838ad16c2e40aaa4332209472c9127251fe122ca3fa` on x86-64 and on aarch64. The year's output is byte for byte the same on both.
`judge_output.txt` is what the stamped judge printed on the stamped forecast. FORL's library gives the same coefficients and pressures as that forecast to better than 3 in 10,000 (`test_condenser_qinshan.txt`).

## The order in which things happened

| UTC, 26 December 2026 | |
|---|---|
| 17:50:24 and 17:50:25 | The rule is stamped a first time. Before anything was opened I found a false sentence of mine about the Indonesian table in it |
| 17:51:12 and 17:51:13 | The mended rule is stamped, with the digests of the two programs that foretell and judge |
| from 17:51:53 | The settings are opened |
| 17:55:50 | The foretelling program gets a wider limit for the tube of unit 8, 33 mm for 32. Without it the program had stopped |
| 17:57:54 and 17:57:55 | The forecast is stamped by both |
| from 17:58:07 | The tests' results and unit 8's steam are opened, and the stamped program judges |

## What this does not show

- **The refinery's condenser against a real one.** Nothing measured stands beside it. Tubes, length and metal are a Polish power plant's, the number is the refinery's own.
- **What warm water does to the products.** Drums, columns and coolers of the refinery keep their temperatures while the water gets warmer.
- **That the loss of the year is a real plant's.** The tower is copies of a small pilot and was sized on a day in February. At a real unit FORL overstated the cost of warm water by 43 in 100 (RC-33.81).
- **Fans in frost.** In 3,328 hours FORL cannot give their power, since its moist air ends at the melting point.
- **Dirt, air and the turbine's leaving loss.** At Qinshan what the authors charge to fouling is more than half as large as FORL's miss. At an Indonesian coal unit the steam stands 6.9 K above FORL's on average.

## Said openly

- **The forecast drew a wrong bound from covered digits.** It said that the second test's coefficient is at most 2,460, and the paper prints 2,483: two percentages of one table are shares of different numbers. It also called judgment 1 open and expected it to fail, and it held.
- **Judgment 7 was first checked against a limit of my own.** The script allowed the fans 2 in 1,000 where the rule allows 1. With the rule's number the year fails there. FORL takes the heat of the gases in air from GRI-Mech's records and the script from NASA's. With the same records in both the fans agree within 6 in a million.
- **The rule asked for a year with twice the cells.** FORL refuses it: 3,609 cells is the most, because no pilot tower ran with less water in a cell. `other_cells.txt` has the refusals and the year with 3,609. For twice as many the documents tell what the second calculation says, 0.70 GWh lost, as a guess beyond what was measured (`weather_year_reference.py --year YEAR --cells 6468`, 19 minutes).
- **The rule's test list names one test program.** There are three now, one for Qinshan, one for the condenser and one for the year.
- **The authors of the Indonesian paper reserve all rights.** The repository keeps every fourth of its 28 days.
