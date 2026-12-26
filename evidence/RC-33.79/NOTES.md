# RC-33.79: a tower that draws its own air, and the water that two of them lose

**The temperature of the cooled water is foretold, the lost water is not.** Beside twelve classes of two measured years in Opole, FORL's tower hits the cooled water within 0.618 K where 2.0 were allowed. The lost water comes out 28.98 in 100 off in calm air where 10 were allowed and 19.86 over all classes where 15 were, always too high. So the tower stands at level 1.
**The refinery's day is untouched.** Its own tower keeps its fans.

Recorded on 2026-12-26 (UTC) on a clean clone of commit `3c0c45d0f25c83c44731a5657aa7ef7772c3527a` on x86-64 Linux. The day and the test of the tower also ran on aarch64 macOS, on the same commit. The whole workspace passed on x86-64 on `1ba91418`, whose code differs only in the place of one line that names a module (3,663 tests, 0 failed).

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 8 are carried out as written, and a failure is reported as a failure | Met. 1, 2, 3 and 5 fail | `judged.md`; `rule.md` and `forecast.md` with their stamps; `judge_output.txt`; `test_draught.txt`; `draught_log.jsonl`; `older_numbers_moved.txt` |
| FORL's losses and temperatures for the twelve classes are stamped before any of the covered columns is read | Met | `forecast.md` with its stamps, and the times in `opened.txt` |
| Every number in the library has its source or is called invented or fitted, and every figure used stands in the figures' table with its page | Met | `labels.txt`, `check_figures.txt` |
| The documents say what is still missing: wind, flue gas in the tower, and the refinery's own weather over a year | Met | `docs/twin.md`, "A tower that draws its own air, and the water that two of them lose" |

## The judgments

| | Found | Allowed | |
|---|---|---|---|
| 1. Lost water in calm air, three classes | 28.98 in 100 | 10 | fails |
| 2. Lost water in twelve classes | 19.86 in 100 | 15 | fails |
| 3. Warm calm air over cold calm air | 1.2049, measured 1.3741, −12.31 in 100 apart | 10 | fails |
| 4. Cooled water | 0.618 K | 2.0 | holds |
| 5. Better than the authors' balance, without the mean misses | 9.96 against 9.35 and 9.20 in 100 | FORL smaller than both | fails |
| 6. Books, 24 balances of water and heat | 4.8e-12 | 1e-9 | holds |
| 6. Draught against resistance | 1.0e-9 | 1e-6 | holds |
| 7. Second calculation, 74 numbers | 1.0e-04, 4.8e-04 K | 1e-3, 0.01 K | holds |
| 8. Numbers of the refinery's day that moved, 300,288 in all | 0 | 0 | holds |

The day keeps the digest `cc6596691c6e5a9b8cff8d09018e1adec4ec9fb42e44c6c7b472ec65d1283f40` on x86-64 and on aarch64. `judge_output.txt` is what the stamped judge printed, on the stamped numbers. The test judges the same numbers again with FORL's own code beside it. The two part only in the last digit of the balance with the measured water, 9.19 and 9.20.

## The order in which things happened

| UTC, 26 December 2026 | |
|---|---|
| 05:36:06 | The rule is stamped by both authorities |
| 05:36:19 to 05:36:24 | The settings are opened: the designers' formula, the condenser's formulas, the air's temperature and the power of each class |
| 05:46 and 05:51 | The search for the tower is mended, before anything measured is opened |
| 06:05:02 and 06:05:03 | FORL's numbers are stamped |
| 06:05:25 | The columns of the lost and the cooled water are opened |
| 06:05:30 | The stamped program judges |
| from 06:06 | The rest of the paper is read, to look for the cause |

## Looked into after the judgment

None of this changes a judgment.

- **The authors' own formula for what evaporates lies above their measured loss** in 12 of the twelve classes, by 0.6 to 36.4 in 100.
- **Heat and vapor alone ask for more.** With the heat of the paper's formulas, and air that leaves full of vapor as the authors assume, the measured loss is 0.735 to 0.977 of the least that must evaporate. That needs no tower and no draught. Even if the air came in full of vapor, 2 classes would stay below it.
- **Less heat alone does not explain it.** One unit that carried the whole power of a class would give at least 0.890 of the heat. In 9 of twelve classes FORL's loss would have to fall further.
- **Two papers of the same group part.** The earlier one prints 1.41 t for each megawatt-hour over a year of one unit at 576.6 MW on average. The twelve classes, 666 hours at 578.5 MW for each unit, come to 1.038, and FORL's numbers for them to 1.179.

## What this does not show

- **How much water a great tower loses.** FORL failed here, and the record that judged it contradicts itself. Neither is right for that reason.
- **Why the lost water is too high.** Heat that went elsewhere, air that leaves less than full, and a gap in the towers' water balance would each do it. The papers don't tell them apart.
- **That FORL can tell a tower's water temperature by itself.** It was set on the designers' formula, which misses by 0.633 K alone.
- **Wind.** The lost water rises with it, FORL has none, and its misses fall from +27 to +13 in 100 from calm to windy air.
- **The refinery's own weather over a year,** flue gas in the tower, ice, and rain below the fill.

## Said openly

- **Most of the failure was known before the stamp.** The covers let the number of digits be seen, and that was enough to show FORL at least 10 to 14 in 100 too high in three classes. The rule does not say so. The forecast does, and says that judgment 1 will probably fail.
- **Two leaks after the rule's stamp and before the forecast's.** A formula was seen in a page's picture that the rule does not name, and the digits' number of three results in the covered abstract. The forecast tells of both. Neither changed anything.
- **The search for the tower was mended twice** after the settings were opened, because its steps ran away in humid air at 30 °C. No law and no setting changed.
- **The designers' formula prints the square of the humidity twice.** The rule said beforehand how to choose between the two readings. The one taken reads the second as the square of the air's temperature.
- **The miss is not one common factor.** Judgment 3 was made so that a common error of the heat falls out of it, and it failed too.
