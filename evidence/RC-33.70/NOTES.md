# RC-33.70: FORL's refinery burns its own gas

**All six judgments of the stamped rule hold.** They ask whether the calculation is right in itself, not whether a refinery looks like this. No plant judged anything, so the row "Fired heaters, coolers" rises to level 1 and no further.

Recorded on 2026-12-25 (UTC) on x86-64 Linux, on a clean clone of commit `dd79f4195c06afa5c6ac16ca91aecfd0ee881aa8`. The whole workspace passed on the same host on `d55dd824`, which has the same code of this bead (3,528 tests, 0 failed). Nothing of this bead ran on aarch64: the build host for it had no space left.

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 6 are carried out as written, and a failure is reported as a failure | Met. All six hold | `judged.md`, `rule.md` with its stamps, `test_own_gas.txt`, `own_log.jsonl`, `day_log.jsonl`, `time.txt` |
| Every number in the library has its source or is called invented, and every figure used stands in the figures' table with its page | Met | `labels.txt`, `check_figures.txt` |
| No document still says that these fires burn Detroit's gas, or that dry gas, stabilizer vapor and tail gas are sold | Met | `docs/twin.md`, "The refinery burns its own gas" and the sections that it overtakes |
| `examples/fuel_utilities.rs` is named as superseded, or says what it is still for | Met, both | Its first lines; `crates/forl-flowsheet/CONTRACT.md` |

## The judgments

| | Found | Allowed | Shown in |
|---|---|---|---|
| 1. Books, 24 hours | 7,728 balances of elements and 1,104 of heat close to the last unit | the last unit | `day_log.jsonl`, `own_state.txt` |
| 2. Second calculation, 19,032 numbers | 0.0039 K, 5.9e-05 | 0.01 K, 1e-4 | `own_day.txt` |
| 3. Hydrogen sulfide, worst hour and day | 3.9 and 3.8 ppm | 162 and 60 | `own_state.txt` |
| 4. Hours in which the own gas covers nine fires | 24 of 24 | told if short | `own_state.txt` (a share of a fire is never below nothing) |
| 5. Older numbers that moved, without the six older fires | 0 of 207,960 | 0 | `day_before_and_after.txt` |
| 5. The same with them | 1,152, of which 144 are the fires' air | only the fires' fuel, flue gas and losses; the rule forgot to name the air | `older_fires_moved.txt` |
| 6. Time | 1.14 | 1.25 | `time.txt` |

`own_log.jsonl` shows that the checks find what is planted: 0.001 K in the second calculation's table, a wrong share of a fire, fifty times the hydrogen sulfide, wrong steam, and 0.02 K in the day file.

The two programs of judgment 6 ran one after the other, twice in turns, while other people's work ran on the same host. The two turns are 1.15 and 1.13 times, and the processor time of both together is 1.17 times.

## What this does not show

- **That a refinery has this much gas or steam to spare.** Nobody prints gas, fires and steam of one refinery together, as far as was found when this was recorded. SINTEF's ReCAP report has such tables. All that has been read of them are five cells with the fuel of five units, for RC-33.71, after the rule and the code of this bead stood.
- **Where the steam that is left goes.** FORL has no turbine, and no heat is won back from condensate or from cooling the cracker's products.
- **That the chimneys are right for this gas.** They were measured on other heaters.
- **How warm steam has to be above a reboiler.** 15 K is invented.
- **The heat of the coker's vapors.** The law for oils ends 42 K below the drum's temperature and is used beyond it.
- **What the gasoline vapor in the dry gas really is.** It is an oil without molecules here. It passes by the wash and brings most of the sulfur that still burns.
- **Tubes, burners, nitrogen oxides, a flare and bought gas.**
