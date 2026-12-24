# RC-33.45: the drum and the recontactor behind a reformer, and the pentanes break the rule

The hydrogen-rich gas behind the recontactor comes within 0.16 mol in 100 and 1.4% of its weight. The recycle gas misses by 1.19 mol in 100 where 1.0 was allowed, and in both gases only a third to six tenths of the pentanes come out. Three of the five counts fail, so the unit stands at level 1. This was no blind test: the plant's analyses were known before the rule was written.

Tested on 2026-12-24 (UTC) on x86-64 Linux, on a clean clone of commit `6411b20b5303d08529db0b6161aa9089f545f7ed`. The whole workspace passed on `070bb18` (3,051 tests, 0 failed), the same change on an earlier state of main. What main got in between is evidence, documents, rows of `close_policy.toml` and four test files of `forl-stream` and `forl-tankage`. A `cargo check` of the workspace, the lints, those tests, the tests of this change and the four tests of `xtask` that read such files passed on the commit itself. It was not run on aarch64. The tests pass when the numbers are those that the documents state, so a green test here means that the unit still fails its rule by as much.

| Criterion | State | Where it is shown |
|---|---|---|
| The rule stands on the bead with a time before the settings were read for it and before anything was calculated, and says that the answers were known | Met: rule 03:04:14 UTC, settings 03:05:04, first calculation 03:05:59. The picture on page 298 had been opened on 2026-12-22 for another number, and the rule says so | The bead's description and comments |
| The printed recycle gas enters no calculation, and a test changes it | Met: with all of it halved, or only its isopentane, every number stays the same to the last bit | `test_reformer_drum.txt`: `the_printed_recycle_gas_is_not_used` |
| FORL and a second calculation that shares no code with it agree on every number | Met for 102 numbers. The largest difference is 5.0e-7 of the printed unit, and the table is rounded at 5e-7. Both read the same constants | `test_reformer_drum.txt`, `second.txt`, `log.jsonl` |
| No substance and no heat is lost, and the loop is settled | Met: substances within 1e-11 of the flow | `test_reformer_drum.txt`: `nothing_is_lost`, `gas_and_liquid_are_in_balance` |
| The score follows the rule. A failure is reported as a failure, and the level follows | Met: failed, level 1 | `score.txt`, `docs/twin.md` |
| Every number of the plant and every setting of the author stands in `figures.tsv` with its page and kind | Met | `check_figures.txt` |
| The documents say what the unit can do, what it cannot, and that the test was not blind | Met | `docs/twin.md`, "The drum and the recontactor behind a reformer"; `crates/forl-flowsheet/CONTRACT.md`; `docs/delivery/bridge_plan.md` |

## Numbers

| Share, mol% | Hydrogen | Methane | Ethane | Propane | Isobutane | n-Butane | Isopentane | n-Pentane |
|---|---|---|---|---|---|---|---|---|
| Recycle gas, plant | 86.72 | 2.61 | 2.86 | 3.34 | 1.56 | 1.24 | 1.08 | 0.59 |
| calculated | 87.39 | 2.40 | 2.91 | 3.73 | 1.65 | 1.14 | 0.57 | 0.22 |
| Hydrogen-rich gas, plant | 94.06 | 2.40 | 1.78 | 1.10 | 0.31 | 0.19 | 0.11 | 0.05 |
| calculated | 94.02 | 2.35 | 1.81 | 1.20 | 0.33 | 0.19 | 0.07 | 0.02 |

The shares are of these eight gases, as in the plant's analyses. `log.jsonl` counts everything heavier too, so its numbers are up to 0.9% lower.

| Count | Allowed | Recycle gas | Hydrogen-rich gas |
|---|---|---|---|
| Moles in the wrong place among 100 | 1.0 | **1.1911, fails** | 0.1575 |
| Root mean square of ln(calculated/measured), propane to pentane | 0.20 | **0.5315, fails** | **0.4053, fails** |
| Weight, t/h | 12.4 ± 5% | | 12.579 |
| A perfect separator, moles in the wrong place | | 3.7123 | 9.3323 |
| The drum's gas without recontacting | | | 6.6730 |

## What was looked at after the answers were known

- **The analyses end at pentane and add up to 100.** The calculated gases also hold what is heavier. With all of it counted as pentane, the recycle gas has 1.662 mol% where the plant prints 1.67, and the hydrogen-rich gas 0.165 where it prints 0.16. Both gases would then hold both counts (0.45 and 0.16 mol in 100, 0.07 and 0.06). The thesis does not say what its analyzer does. The verdict stays.
- **The drum's state:** 5 K colder or warmer 1.39 or 1.01 mol in 100 in the recycle gas, 100 kPa lower or higher 1.04 or 1.32. No count changes its verdict.
- **The paraffins of the reformate in the rows where the thesis prints them:** 1.21 and 0.19 mol in 100.
- **Hydrogen in the liquid to the first column:** 17.9 mol/s, and 13.1 in the plant's vapor and LPG.
- **Heat and work together:** −0.29 MW in the first step and −3.28 MW in the second.

## What else changed

- The bridge gives boiling points, dew points and `holding` up to 26 bar instead of 20. At 26 bar 22 substances were compared with measured curves: all within 1.2% of the pressure but n-propylcyclopentane, 10.1%. `pure.txt` has them.
- Phases, splits and valves go up to 60 bar. No measured vapor pressure holds them above 26 bar, because every critical pressure of these substances lies below 50 bar.
- A light column now accepts trays up to 26 bar and a feed from up to 60 bar. The posted forecasts of RC-33.42 to RC-33.44 are the same as before.
- The products of the reformer's plant moved from one test into `tests/reformer_products/mod.rs`, which two tests now read.

## What this does not show

- **That the drum foretells a plant.** The analyses were known, and it failed.
- **How well the hydrogen-rich gas is foretold on its own.** Its printed amounts are part of what goes in. The test asks only whether the steps part the whole as the plant does.
- **The plant's temperatures and pressures.** All six, and the hydrogen that goes round, are what the author entered in a simulator.
- **Anything about pressure above 26 bar beyond this one gas.**
