# RC-33.64: the crude tower gets a width and a height, copied from three towers that stand, because the flooding law failed its judgment

**The law fails and the copy is used: level 1.** Fair's flooding law, with the vapor and the liquid on the trays of FORL's first crude tower, makes the towers in Rijeka and Pengerang 23.6 and 16.5 in 100 too wide, where 15 were allowed. The tower that was shipped to Nigeria should be 17.15 m wide, and all that was shipped measures 13.752. The one in Whitegate should flood at 5,660 t a day and carried 7,080. A copy of the three towers' load on a square metre misses each of them by at most 4.8 in 100. FORL's crude tower therefore gets 5.92 m by the copy, 40.3 m of height, and 24 inches between its trays.

**This was no blind forecast.** Summaries of four web searches had shown nearly every answer before the rule was written. Only Whitegate's throughput was still covered. The rule says so itself.

Recorded on 2026-12-25 (UTC) on x86-64 Linux, on a clean clone of commit `656c178808a33ba256c2d48c4e4a0e6674d639ec`. The whole workspace passed on the same host on the same commit (3,378 tests, 0 failed). Nothing of this bead ran on aarch64: the build host for it had no space left.

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 5 are carried out as written, and a failure is reported as a failure | Met. 1, 2 and 3 fail, 4 goes to the copy, 5 holds | `test_tower_width.txt`, `judged.md`, `log.jsonl` |
| No document calls this a blind forecast, and each says what was known before | Met | `rule.md`, `judged.md`, `docs/twin.md`, "How wide a crude tower is, held against four that stand" |
| Every number in the library has its source or is called a fit, and every figure used stands in the figures' table with its source | Met | `labels.txt`, `check_figures.txt` |
| The day file has the crude tower's width, height and distance between trays with their level and origin, and no older statement is left standing that there is none | Met | `sizes.txt`, `e2e_rc_33_crude_day.txt`, `docs/twin.md` sections 3 and 6 |

## The judgments

| | Law | Printed | Allowed | |
|---|---|---|---|---|
| 1. Rijeka, 600 t/h | 6.920 m | 5.6 m | 15 in 100 | fails, 23.6 in 100 too wide |
| 1. Pengerang, 300,000 barrels a day | 11.650 m | 10 m | 15 in 100 | fails, 16.5 in 100 too wide |
| 2. Nigeria, 650,000 barrels a day | 17.15 m | 13.752 m over all | 11.00 to 13.752 m | fails |
| 3. Whitegate, 4.0 m: floods at | 5,660 t a day | carried 7,080 t a day | not more than 15 in 100 below | fails, 20.1 in 100 below |
| 4. Misses over three towers, root mean square | 20.7 in 100 | the copy: 3.7 | less than the copy | goes to the copy |
| 5. Second calculation | 0.0000022 m at the most in 94 widths | | 0.001 m | holds |

The faults that are planted in `log.jsonl` show that the checks find a width that is wrong by 2 mm.

## What was found after the judgment

**The answer of the law hangs on the tower that lends its load.** The rule named FORL's first tower (RC-33.5), because its temperatures are a plant's. With the load of the tower on Leona crude, the one in the day file, the same law misses Rijeka, Pengerang and Whitegate by +8.4, −5.2 and −1.3 in 100. Judgments 1 and 3 would have held, and judgment 2 would have failed by little: Nigeria's tower would be 1.5 in 100 wider than all that was shipped. With the load of the second tower (RC-33.25) it misses them by +40.9, +32.8 and +38.3. That was seen after the answers, so it changes no verdict and no level. For FORL's own tower the law with its own load gives 5.81 m, where the copy gives 5.92.

## What this does not show

- **How wide a tower for FORL's crude would be built.** The copy knows a throughput and nothing else. Another crude, another pressure or other pumparounds change nothing in it.
- **That the flooding law is wrong.** It was used with another plant's load. No source here prints a tower's width together with how much of its crude boils off.
- **Four towers are few,** and the same rules of thumb built them.
- **Pengerang's and Nigeria's figures are those of a press release and a newspaper.** Both give the crude that the column can take, not what it takes. How many trays either has is not printed, so no height but Rijeka's is held against anything.
- **A vacuum tower's size.** No source was found that prints one together with what the tower takes in. Tyler prints the width of the top beside the refinery's crude, and Ponca City the width beside the steam for each barrel of residue.
- **The height is one tower's:** Rijeka's, less its trays, plus FORL's.
