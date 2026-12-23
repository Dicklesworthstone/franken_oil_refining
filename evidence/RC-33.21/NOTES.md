# RC-33.21: the cracker over 35 dated runs of one plant

The regenerator holds. The riser does not follow the plant. Measured on 2026-12-23 on x86-64 Linux, on a clean clone of commit `2d5e0a97c532`. The whole workspace passed there (2,821 tests in 341 runs, none failed).
This commit was not run on aarch64.

The plant is the cracker in Burgas: 35 runs from April 2022 to August 2023 (Stratiev et al., Processes 2023, 11, 3174, supplement) and one each of September 2018 and September 2022 (Applied Sciences 2023,
13, 2017). Both CC BY 4.0. The rule was written on the bead at 08:20 UTC on 2026-12-23, before anything was calculated.

**Riser, foretold from another run.** Each run sets activity and extra coke, then foretells the other 34. Root mean square miss over 1,190 pairs:

| | Model | Copy of the run that set it |
|---|---|---|
| Conversion, wt% | 5.5 | **2.7** |
| Gasoline, wt% | 9.7 | **1.9** |
| Gas, wt% | 9.6 | **1.6** |
| Coke, wt% | **0.16** | 0.29 |
| Temperature of the bed, K | 271 | **13** |

The rule asked for conversion, gasoline and coke. Only coke is better, so the riser is said to fail here. It keeps level 3, as the rule has it, because it did not lose all three.

**Regenerator alone.** Given the run's coke, its hydrogen, air and catalyst to oil, it finds the bed within 2.7 K (12 K were allowed), always too cold, by 5.0 K at most. With no heat loss the miss is 1.1 K, with
5 MW 8.2 K. That is level 2.

| Criterion | State | Where it is shown |
|---|---|---|
| The runs stand in a table as printed, a script finds every number in the documents, and what the plant worked out is told apart from what it read | Met | `check_figures.txt`: 875 numbers of the runs and 1,423 figures, no failure. `docs/twin.md` and the contract name what is calculated |
| Parts 1 to 8 are reported with the copy and all variants, whatever they are | Met | The tables above, `score_cracker_runs.txt`, `test_plant_cracker_runs.txt` |
| A second calculation without FORL gives the same factors, yields, circulation and bed for every run and every pair | Met up to 1,250 K | `test_plant_cracker_runs.txt`, `e2e_rc_33_cracker_runs.txt`. The yields agree for all 1,225 foretold runs, bed and circulation for the 728 whose bed lies below 1,250 K. FORL's card looks no higher and refuses the other 497, and there only the second calculation has a bed |
| `docs/twin.md` states the outcome, and the levels change only as the rule says | Met | The rows of the riser and the regenerator, and the section on the 35 runs |

## Seen after the verdict

- **The plant's riser takes up about twice the published heat of cracking,** 1.80 to 2.37 times. Whether that is chemistry is open. In 2018, before a rebuild, the plant's own balance gave 309 kJ/kg, and the
  published heats fit that. In September 2022 it gave 412. The papers name a new separator, nozzles and linings, and no cooler, quench or recycle.
- **The feed's quality doesn't rescue it.** With the authors' laboratory law, conversion still misses by 4.9 wt% against 2.7.

## Things to know

- **Coke, catalyst to oil and the heat of reaction are the plant's calculations, not readings.** The regenerator is therefore tested against the plant's own heat balance as well as against its thermometer.
- **The heat loss of 1.5 MW is assumed.** No measured one was found.
- **Temperatures of steam and air** are those of the second cracker, because this plant prints none.
- **The card's search was changed for this,** although the bead had planned no change in `src`. The card used to give up on 400 of the 1,225 runs with an ordinary bed, because its search starts where the riser can't be solved. It now looks
  on at warmer beds. The verdicts were calculated without FORL before the change and don't depend on it.
- The bead first named the wrong first author. It was corrected before the calculation.

## What this does not show

- Nothing about another plant, another catalyst family or partial burn. All 35 runs burn fully, with 1.6 to 4.9% oxygen left.
- The runs follow one another in time, so 1,190 pairs are far fewer independent tests than the number suggests.
