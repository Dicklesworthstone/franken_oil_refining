# RC-33.81: what warm water costs a turbine

**One of six forecasts held, and no level moves.** FORL's condenser and the last part of FORL's turbine ran together over 1,382 hours of a real 200 MW unit, a January and a July. With nothing set on the plant the steam's temperature is missed by 0.877 K in January and 1.468 in July where 1.5 were allowed, but the design's one coefficient does better in July. Set on January, FORL misses July's steam by 1.183 K where 0.8 were allowed, and says that the warm water costs 6.055 MW where it cost 4.229. Its power for July, missed by 4.49 in 100, does beat both copies of January.
**The refinery's day is untouched.** Its own condenser still has a fixed 0.05 bar.

Recorded on 2026-12-26 (UTC) on a clean clone of commit `84aeb96280b10615907010ef807dc2319dab29be` on x86-64 Linux. The day, the test and the replay from the paper's own file also ran on aarch64 macOS, on the same commit. The whole workspace passed on x86-64 on `9f58202c`, which holds the code of RC-33.80 to .82 together (3,704 tests, 0 failed).

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 9 are carried out as written, and a failure is reported as a failure | Met. 1, 2, 3, 4 and 6 fail | `judged.md`; `rule.md`, `first_forecast.md` and `second_forecast.md` with their stamps; `judge_output.txt`; `aarch64_replay_judged.txt`; `test_turbine_seasons.txt`; `seasons_log.jsonl`; `older_numbers_moved.txt` |
| Each of the two forecasts is stamped before any mark that it is judged by is read | Met | both forecasts with their stamps, and the times in `opened.txt` |
| Every number in the library has its source or is called invented or fitted, and the excerpt of the plant's hours names the paper, the figures and how they were read | Met. No number was added to the library | `labels.txt`, `check_figures.txt`; the first lines of `tests/fixtures/plant/turbine_seasons_hours.tsv`; `scripts/plant/turbine_seasons/` |
| The documents say what is still missing: the refinery's own condenser, dirt over a season, air, and the turbine before its last part | Met | `docs/twin.md`, "What warm water costs a turbine" |

## The judgments

| | Found | Allowed | |
|---|---|---|---|
| 1. Steam with nothing set, against the design's one coefficient | January 0.877 against 1.212 K, July 1.468 against 1.407 K | 1.5 K, and FORL smaller in both | fails in July |
| 2. July's steam, set on January | 1.183 K | 0.8 K | fails |
| 3. Against January's coefficient | 1.183 against 0.837 K, better on 3 of 31 days | FORL smaller, 21 days | fails |
| 4. July's power, set on January | 4.49 in 100 | 3 | fails |
| 5. Against January's line of power over steam, and January's efficiency | 4.49 against 10.32 and 5.88 in 100, better on 31 and 25 of 31 days | FORL smaller, 21 days | holds |
| 6. What the warm water costs, mean of July | 6.055 against 4.229 MW, 43.2 in 100 | 15 in 100 | fails |
| 7. Heat of steam, power, water and condensate, all 1,382 hours | 8.2e-12 | 1e-9 | holds |
| 8. Second calculation: 580 temperatures and 348 powers of the 116 hours in the repository | 1.2e-03 K and 1.5e-05 | 0.01 K and 1e-3 | holds |
| 9. Numbers of the refinery's day that moved, 300,288 in all | 0 | 0 | holds |

Judgment 9 also asks that older forecasts stay as posted. `test_condenser_service.txt` and `test_steam_turbine.txt` find theirs again.
The day keeps the digest `cc6596691c6e5a9b8cff8d09018e1adec4ec9fb42e44c6c7b472ec65d1283f40` on x86-64 and on aarch64. `judge_output.txt` is what the stamped judge printed on the stamped numbers. On aarch64 `replay.sh` read the paper's charts again, let the FORL of this commit foretell both months and called the same judge: `aarch64_replay_judged.txt` is the same, word for word.

## The order in which things happened

| UTC, 26 December 2026 | |
|---|---|
| 16:10:19 and 16:10:20 | The rule is stamped, with the digests of the three programs that read, join and judge |
| from 16:10:25 | The settings are opened: the design's numbers, the water's temperature and the steam's flow of each hour |
| 16:13:14 | The first forecast is stamped by both: the steam's temperature with nothing set |
| from 16:13:26 | January's charts are opened. Of July a program reads three charts and prints one number, the median flow of water, as the rule says |
| 16:28:42 and 16:28:43 | The second forecast is stamped: July, set on January |
| from 16:28:50 | July's charts are opened, and the stamped program judges |
| 16:29:16 | The paper's text on its results is opened |

## What this does not show

- **How FORL's condenser does with one meter on both sides.** The rule mixed two, see below. With the steam's meter alone July would be missed by 0.75 K, with the water's by 1.03 K, and in both cases January's constant coefficient does worse. That is hindsight.
- **That the turbine's law is wrong.** The authors say that the efficiency of the last part closes the balance of the whole turbine, so it carries the errors of every other meter.
- **Another plant.** It is one unit, probably the very one of RC-33.80. Its condenser had already been hit at five loads there.
- **Dirt over a season, air, a turbine's leaving loss and the turbine before its last part.**
- **The refinery's own condenser,** which still stands at 0.05 bar whatever the weather is.

## Said openly

- **The rule has a flaw.** It takes the flow of cooling water from the heat that the plant's meter gives the water, and the condenser's heat from the steam. In the middle hour of January the water takes 91.3 in 100 of the heat that the steam gives by its own meter, in that of July 103.5. So FORL was set on a January that does not close. I should have checked on the first open numbers that the two meters agree.
- **One check of the reading failed.** The rule holds the lowest and highest mark against the words of the paper. January's lowest is 6.99 °C where the paper says 9. A second program that measures pixels finds the same. Seven of 638 hours lie below 9. Nothing was mended and no hour was left out.
- **The search for the bundle's factor was mended after January was opened** and before the second stamp. It began where the law refuses and took that for a failure. An invented plant gives the same 1,397 rows before and after.
- **The forecast expected 4 and 5 to fail.** 5 held.
- **The paper's authors reserve all rights.** The repository keeps the first hour of every twelve and the programs, not the 1,382 hours.
