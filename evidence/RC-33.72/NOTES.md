# RC-33.72: FORL treats its naphtha before the reformer

**Three of the seven judgments fail, one of them by the letter only.** The charge heater was foretold well for Kaduna and Detroit, the stripper's heater for neither. So the unit stands at level 1.

Recorded on 2026-12-25 (UTC) on x86-64 Linux, on a clean clone of commit `ae894238`. Only `scripts/e2e/rc_33_naphtha_treater.sh` ran again on `bc295e4390aa077e432fd874bedd7eceb476f673`, which changes one line of that script and nothing else. The whole workspace passed on the same host on `a504973d`, which has the same crates (3,545 tests, 0 failed). Nothing of this bead ran on aarch64: the build host for it had no space left.

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 7 are carried out as written, and a failure is reported as a failure | Met. 1, 2 and 6 fail | `judged.md`; `rule.md` and `forecast.md` with their stamps; `test_naphtha_treater.txt`; `treater_log.jsonl`; `older_numbers_moved.txt`; `time.txt` |
| FORL's heats for Kaduna are stamped before its printed heats are read, and the forecast for Detroit before any number of its reports but the four chimney numbers | Met | `opened.txt`, beside the time in `forecast.md.digicert.tsr` |
| Every number in the library has its source or is called invented, and every figure used stands in the figures' table with its page | Met | `labels.txt`, `check_figures.txt` |
| The documents no longer say that a hydrotreater for the naphtha is missing, and say that its sulfur and the coker's naphtha still are | Met | `docs/twin.md`, the row "Naphtha hydrotreater" and "FORL treats its naphtha before the reformer" |

## The judgments

| | Found | Allowed | |
|---|---|---|---|
| 1. Kaduna's charge heater and reboiler heater | +1.0 and -28.2 in 100 | 15 each | fails |
| 2. Detroit's four tests, root mean square | 117.0 in 100 | 25 | fails |
| 3. A copy of Kaduna's heats | 189.4 in 100 | more than FORL's 117.0 | holds |
| 3. Both heaters together, May 2017 | FORL +36.7, Taranto -38.7 in 100 | FORL nearer | holds |
| 4. Books, 24 hours | every element to the last count, heat to 0 J | the same | holds |
| 5. Second calculation, 3,312 numbers | 0.0025 K, 3.0e-06 | 0.01 K, 1e-4 | holds |
| 6. Older numbers that moved, 270,576 in all | 1,548 in what the rule names, 1,667 in the nine older fires | 0 elsewhere | fails by the letter |
| 7. Time for the 24 hours | 1.00 times (0.93 and 1.08 in the two turns, processor time 1.00) | 1.25 times | holds |

**Judgment 6.** The rule named the header's gas, the boilers, the steam and the hydrogen that is sold. It forgot that eleven fires share one gas where nine did, and that each share is a whole number of atoms. The older fires moved by at most 12 J and 0.00003 mol in an hour. `older_numbers_moved.txt` lists every place.

`treater_log.jsonl` shows that the checks find what is planted: 0.001 K in the second calculation's table, a naphtha that is no copy, a tray from which more falls than comes, and a stripper that stands under 1 in 1,000 more pressure.

**One check of the script was wrong when the code was pushed.** Its last check plants 1 in 1,000 more pressure and looked for a line about the reboiler. The second calculation noticed the fault in 79 numbers, but it prints only 30, and the trays come first. So the script ended with exit 7 on `ae894238` (`e2e_rc_33_naphtha_treater_first.txt`). The full trial had shown this before the push, and it was overlooked. The check now looks for tray 9.

## The order in which things happened

| UTC, 25 December 2026 | |
|---|---|
| 18:07:56 and 18:07:58 | The rule is stamped |
| 18:08:08 to 18:08:34 | The settings that the rule names are opened: Kaduna's temperatures, pressure and flow, and four chimney numbers from Detroit |
| 18:38:48 | The trays' efficiency is taken from the paper on Balikpapan. The rule had not named one |
| 19:32:08 | The forecast is stamped |
| 19:32:19 to 19:32:49 | The printed heats of Kaduna and Detroit are opened |
| 19:36:11 | FORL's number for Kaduna's condensers is stamped (`condenser_foretold.txt`) |
| 19:36:20 | Kaduna's condensers are opened |

`opened.txt` lists what the program showed and when.

## What this does not show

- **That the bed removes sulfur.** FORL's naphtha holds none, so nothing is removed. The unit shows the heat of the treatment only.
- **Why the stripper's heater misses in Detroit.** A feed of about 200 °C would explain most of it, by FORL's own column. What Detroit's exchanger does is not printed.
- **All of the miss at Kaduna.** More reflux gives five eighths, a naphtha that takes more heat for each kelvin perhaps a fifth, and the rest is open. Both were found after the judgment.
- **A real unit in Kaduna.** The study takes its heats from the unit's flow diagram and a simulation, not from meters.
- **That Detroit's numbers fit together.** The fuel factor of 2022 is that of 2017, because the later report prints none. The two charge rates of the stripper's heater may not count the same stream.
- **The reformer's gain.** The unit works on a copy, and the reformer still gets the untreated naphtha.
- **The hydrogen's compressor, a loss of pressure, sour gas and water, a splitter, tubes and burners.**
