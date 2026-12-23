# RC-33.33: does the flue gas law hold at four more heaters, whose fuel nobody analyzed?

It does not. The forecast, posted on the bead before the answers were read, misses the fifteen means of five stack tests by 12.34% (root mean square), where the rule allows 10%. FORL's own sum gives 12.36%. EPA's method 19, the rival, misses them by 13.04%. So the flue gas of a fired heater falls from level 3 to level 2. This record shows a forecast that failed, and what the failure looks like.

Tested on 2026-12-23 on x86-64 Linux, on a clean clone of commit `2fdaeec357c88e94d2e6e3a970e0d12b6a106785`. The whole workspace passed on commit `49cabdea8d1770c955fdff75299ca0c0af73eb7a` (2,890 tests, 0 failed), which differs from it only in documents, evidence and beads. It was not run on aarch64. The tests pass when the numbers are those that the documents state, so a green test here means that the law still fails by as much.

| Criterion | State | Where it is shown |
|---|---|---|
| The forecast stands on the bead, with its time, before the answers were unmasked | Met: posted at 18:09:26 UTC, unmasked at 18:09:36 UTC on 2026-12-23 | The bead's comments |
| Every figure that is used stands in `figures.tsv` with its page and kind | Met | `check_figures.txt`, `test_plant_figures.txt` |
| All fifteen judged numbers stand beside the rival, the copy and every variant, misses first, and the single runs too | Met | `test_plant_detroit_five.txt`, `score.txt`, and the section "Five more heater stacks in Detroit, and the forecast fails" in `docs/twin.md` |
| A second calculation without FORL gives the same numbers | Met: within 0.5%, because the two take the fuel's heat from the laboratory and from NASA | `e2e_rc_33_detroit_five.txt`, `log.jsonl` |
| `docs/twin.md` states the outcome, and the level follows only from the rule | Met: 3 to 2 | `docs/twin.md` |

## Numbers

| Miss, % | Dry flow | Water | Carbon dioxide | All fifteen |
|---|---|---|---|---|
| The law | 17.7 | 11.2 | 4.2 | 12.34 |
| EPA's method 19 | 16.0 | 12.7 | 9.7 | 13.04 |
| A copy of June 2022's test, which knows more | | | | 14.96 |

Variants: heat input read as net heat 8.8, hydrogen from the printed fuel factor 11.3, dry air 12.0, June 2022's gas as analyzed 13.3, methane 13.5. The 57 single runs: the law 12.5, method 19 13.2.

## Two slips of ours

- **One firing rate for three runs.** The report of November 2022 prints a rate for each run in a table without a text layer. The forecast used the first run's for all three. With each run's own the flow there would be missed by about 4% instead of 5%. The judged number stays the posted one.
- **A check that came late.** That the printed flows come from the gas speed, and not from the heat input, was looked up after the score. They do. Had they come from the heat, the comparison would have been circular.

## What this does not show

- **Whether the pitot tubes read high or the printed heat inputs are low.** Every measured flow is higher than its heat input allows, by the law and by EPA's method alike. These reports cannot decide it. The two reformer heaters' reports contradict themselves about the fuel, which was noted before the answers were read.
- **That the law is wrong.** With metered and analyzed fuel it missed three runs by 2.5% (RC-33.30). Where the fuel is guessed from heat and volume, it is not good enough for level 3.
- **Whether the heat inputs are net.** Read that way the miss would be 8.8%. The gas oil heater's own factor fits a gross heat, and the rule had said gross.
