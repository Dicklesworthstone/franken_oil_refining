# RC-33.37: an air cooler, foretold in two later campaigns

The forecast holds, with a thin lead. Two numbers for the fins of a pilot cooler in Almería were fitted to the 27 points of one campaign. The forecast for two other campaigns was posted on the bead before their answers were read. It misses the water's outlet by 0.34 K at 22 points and by 0.29 K at 14 (root mean square), where the rule allows 1.0 K in each. The best rival, a rule of thumb with three fitted numbers, misses by 0.34 and 0.37 K. By the rule the air cooler stands at level 3.

Tested on 2026-12-23 on x86-64 Linux, on a clean clone of commit `4cd4ab421de549279538293b2c7fb698d49936d5`. The whole workspace passed on the same commit, which stands on main as `3a7654c3e4dfcdafb0b08bb75744a1dabcfafb67` with the same code and other evidence and beads (2,899 tests, 0 failed). The seven tests of `forl-store/bd_034_2_projection` are counted from a second run of the same program with its scratch files in memory (1.2 s). Its run inside the suite waited for the build host's busy disk and had not ended after 25 minutes when these notes were written. It was not run on aarch64.

| Criterion | State | Where it is shown |
|---|---|---|
| The forecast stands on the bead, with its time, before the answers were read | Met: posted at 20:10:20 UTC, read at 20:10:41 UTC on 2026-12-23. SHA-256 `6b25f2b580e2eb38d23af3a65ec60995c70571831961dbd8613b5a0761aec8c7` | The bead's comments. `e2e_rc_33_air_cooler.txt`: the file in the repository still has it |
| Every value of the table is found in the source's own files, and the sources, their licences and their attribution are recorded | Met: 78 rows, the same characters | `check_figures.txt`, `tests/fixtures/plant/sources.tsv` |
| The judged number of each campaign is reported beside all five rivals and every variant, misses first, and the refused points are listed | Met | `test_air_cooler.txt`, the column `refused` in `tests/fixtures/plant/air_cooler_forecast.tsv`, the section "The water of an air cooler" in `docs/twin.md` |
| Water's and air's heat balance at every point, every refusal has a test, and a second calculation without FORL gives the same numbers | Met: 450 posted numbers calculated again, 0 differ | `test_air_cooler.txt`, `e2e_rc_33_air_cooler.txt`, `log.jsonl` |
| `docs/twin.md` states the outcome, and the level follows only from the rule | Met: level 3 | `docs/twin.md` |

## Numbers

| Miss of the water's outlet, K | DC-val, 22 points | CC-val, 14 points | Refused points, 5 and 4 |
|---|---|---|---|
| **The law, two fitted numbers** | **0.335** | **0.287** | 0.453, 0.667 |
| A share that follows both flows, three fitted numbers | 0.344 | 0.370 | 0.883, 0.675 |
| Straight line, five fitted numbers | 0.985 | 1.557 | 2.987, 4.328 |
| Handbook, 675 W/(m²·K), nothing fitted | 1.798 | 1.854 | 0.247, 0.594 |
| Constant share | 2.075 | 2.815 | 2.521, 2.623 |
| Constant approach | 4.724 | 6.019 | 6.920, 10.275 |

Variants: water running with the air 0.409 and 0.375, 20 tubes a pass 0.336 and 0.285, air by volume 0.362 and 0.265, a third number for the water's flow 0.340 and 0.351. At DC-cal the law misses by 0.297.

## What was looked at after the answers were known

- When the judged points are drawn again at random, the law is nearer than the best rival in 59% of the draws for DC-val and in 90% for CC-val.
- At row 8 of CC-val, a refused point, the plant's water leaves 0.7 K colder than the air that is printed for it. No dry cooler can do that.

## Found by the tests

- The first search for the outlet began at the air's temperature. There the water is so thick that the law inside the tubes ends, though the outlet itself was well inside it, so good points were refused. The search now begins at the coldest water that flows turbulent, and an outlet beyond it is refused by name.

## What this does not show

- **That physics beats a rule of thumb.** A rule that knows both flows and has three fitted numbers does almost as well where it was fitted. The law needs one number less and can be asked about other tubes, other water and other air. None of that was tested.
- **Another cooler.** The two numbers belong to this one. Another needs its own.
- **A full fan.** The fit had no point above 75% of the fan's speed. The kernel refuses more than 82.9%.
- **Full blindness at the combined plant.** Its answers could have been worked out from columns that had been read for the tower and the condenser. Nobody did. DC-val was fully blind and holds by itself.
- **Wind, hot air that is drawn in again, dirt, humid air and the fan's electricity.** None is in the law.
- **Any refinery cooler.** Refineries cool hydrocarbons in far larger coolers. No measured points of one were found.
