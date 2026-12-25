# RC-33.69: FORL's gas plant against a second real one, Bío Bío in Chile

**On the design the stamped forecast holds. On the measured day it holds for the temperatures and fails for the fuel gas.** So the row "Gas plant" stays at level 1.

The judge is a thesis: Fariña Peña, Universidad de Concepción, 2025 (`farina-udec` in `sources.tsv`). Its author reserves all rights. The repository holds single numbers with their page, sums that FORL calculated, and the two washes as flows that FORL calculated. The log of what was opened quotes the thesis, so `opened.txt` has only its times and line numbers.

Recorded on 2026-12-25 (UTC) on x86-64 Linux, on a clean clone of commit `d9e9330bb33adb5294e1ed453bd5362082d3a32f`. The whole workspace passed on the same host on `285cac5f`, which has the same code of this bead (10 tests, 0 failed). Nothing of this bead ran on aarch64: the build host for it had no space left.

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 6 are carried out as written, in the order of design 8, and a failure is reported as a failure | Met. 1, 2, 4, 5 and 6 hold, 3 fails | `judged.md`, `opened.txt`, `rule.md` and `forecast.md` with their stamps, `test_gas_plant_bio_bio.txt` |
| Every document says what was seen before the rule was stamped, which rows were opened before the forecast, and which of the day's settings are the design's | Met | `docs/twin.md`, "A second gas plant, in Chile, as designed and on a day of operation"; the head of `tests/gas_plant_bio_bio.rs`; `rule.md`; `forecast.md` |
| The repository holds no table and no figure of the thesis, only single numbers with their page and sums that FORL calculated, and says so | Met as amended: the two washes are flows that FORL calculated, not sums | `amend.md`; `sources.tsv`; `e2e_rc_33_bio_bio.txt`, steps 5 and 7 |
| Every number in the library has its source or is called invented | Met. The library got no new number | `labels.txt`, `check_figures.txt` |

## The judgments

| | FORL | Allowed | Rivals |
|---|---|---|---|
| 1. Design, seven temperatures | 2.2 K | 5 | 10.5 |
| 2. Design, two recycles | 8.1 in 100 | 10 | 178 |
| 3. The day's fuel gas, flow | **+15.5 in 100** | 5 | |
| 3. Its contents | **1.70 mol%** | 1.0 | 2.77, 4.05 |
| 4. The day, four temperatures | 4.0 K | 5 | 8.7 |
| 5. Second calculation | 0 K, 2.0e-11 | 0.01 K, 1e-4 | |
| 6. Books | 2.1e-12, 3.1e-15 | 1e-8, 1e-9 | |

`log.jsonl` shows that the checks find one temperature that is wrong by 0.02 K in what the test prints, one that is wrong by 0.01 K in the second calculation's table, one wrong figure, and one flow that is wrong by 1 part in 100,000.

`day_before_and_after.txt` shows that FORL's own refinery has not moved: its day has the same 209,400 numbers, digit for digit.

`older_second_calculation.txt` is not about this plant. `refinery_year_reference.py --check` stopped with an error on main, because it could not read the numbers with a minus sign that Taranto's steam figures had brought in. Nobody had run it since. It was found while every check of `scripts/plant` was being timed.

## What this does not show

- **Why the day's fuel gas is missed.** The plant's measurements of that day lose 17 in 100 of the nitrogen, trays weep by the thesis's own calculation, and FORL's stages are ideal. None of these was tested as the cause.
- **That FORL's own gas plant is right.** It keeps the settings of the plant in China.
- **Where the miss of 24 K at the plant in China comes from.** The same columns stay within 5 K here.
- **The debutanizers and depropanizers of this plant,** water, the compressor, the amine wash, and trays that weep or flood.
- **Why FORL's side coolers and preheater need 2.1 to 2.3 times the printed heat.**
- **What the plant's instruments are worth.** The thesis names no error.
