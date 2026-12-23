# RC-33.35: the same cooling tower in a later campaign

The forecast fails. The two numbers that RC-33.34 had fitted to a pilot tower in Almería were tried, unchanged, on 22 points of a later campaign of the same tower. The forecast was posted on the bead before the answers were read. It misses the cold water by 1.33 K (root mean square), where the rule allows 1.0 K. So the cooling tower falls from level 3 to level 2. The best of the four simpler rules misses by 1.96 K. The consumed water is 1.1% too little in sum and passes by its own rule.

Tested on 2026-12-23 on x86-64 Linux, on a clean clone of commit `2fdaeec357c88e94d2e6e3a970e0d12b6a106785`. The whole workspace passed on commit `49cabdea8d1770c955fdff75299ca0c0af73eb7a` (2,890 tests, 0 failed), which differs from it only in documents, evidence and beads. It was not run on aarch64. The tests pass when the numbers are those that the documents state, so a green test here means that the law still fails by as much, and that the kernel refuses where it failed.

| Criterion | State | Where it is shown |
|---|---|---|
| The forecast stands on the bead, with its time, before the answers were read | Met: posted at 19:04:50 UTC, read at 19:05:01 UTC on 2026-12-23. SHA-256 `9dd12c0b86f04e56ee311225039797c9952d1f92d526869d95a6520fb142de15` | The bead's comments. `e2e_rc_33_cooling_tower.txt`: the file in the repository still has it |
| Every value of the table is found in the source's own file, and the source, its licence and its attribution are recorded | Met: 24 rows, 14 columns, the same characters | `check_figures.txt`, `tests/fixtures/plant/sources.tsv` |
| The judged number is reported beside all four rivals and every variant, misses first, and the consumed water too | Met | `test_cooling_tower.txt`, the section "The cold water of a cooling tower" in `docs/twin.md` |
| A second calculation without FORL gives the same numbers | Met: 23 points agree within 0.005 K and 0.1 l/h | `e2e_rc_33_cooling_tower.txt`, `log.jsonl` |
| `docs/twin.md` states the outcome, and the level follows only from the rule | Met: 3 to 2 | `docs/twin.md` |

The rule got one more line after the inputs were read and before the first calculation: rows 7 and 15 are the same point and count once.

## Numbers

| Miss at the 22 points | Cold water, K | Mean, K |
|---|---|---|
| The tower | 1.334 | -0.54 |
| Power of the flow ratio | 1.963 | -1.71 |
| Straight line | 4.803 | -4.30 |
| Constant share of the distance to the wet bulb | 6.417 | -5.28 |
| Constant approach | 9.676 | -7.55 |
| Variants: two exponents, Merkel, Lewis factor one, sea level, fan in percent | 1.187, 1.325, 1.348, 1.367, 3.376 | |

| Consumed water | Sum | Root mean square |
|---|---|---|
| The tower | -1.1% | 11.0% |
| All heat evaporates water | +11.1% | 16.8% |

## What was looked at after the answers were known

- **Little water does it.** Three points have less water than the fit ever had (5.9, 6.0 and 7.8 m³/h, where the fit begins at 7.9). They are 5.0, 2.3 and 1.8 K too cold. The other 19 are missed by 0.52 K.
- **RC-33.34 had shown it too.** 14 of its 114 points had less water than the fit and were missed by 1.3 K, the other 100 by 0.51 K. FORL let the law run on below its fit all the same.
- **What changed in the kernel.** The fill of this tower carries the range of flows for which it was held against measurements: 2.16 to 6.55 kg/s of water and 0.94 to 4.49 kg/s of dry air. The tower refuses others with code 106. The outcome on the bead had said "the range that it was fitted on". The upper end is now the most water that was measured, and the air's range is all that was measured, because the law held there.
- **New numbers would not help enough.** Fitted to these 22 points themselves, the law misses by 1.00 K, and with an exponent each for water and air by 0.67 K.

## What this does not show

- **Whether little water or hot water is the cause.** All three bad points bring water of 40 to 54 °C.
- **That the law holds inside its range.** 0.51 and 0.52 K are no forecast. The limit was chosen when the answers were known.
- **Any other tower.** It is the same pilot as in RC-33.34.
- **The air cooler and the condenser of the same plant.** Their columns stand in the same source file, and this bead's fixture leaves them out. The condenser's were read for RC-33.36, after its own forecast was posted. The air cooler's have not been read, so that they can still judge a model.
