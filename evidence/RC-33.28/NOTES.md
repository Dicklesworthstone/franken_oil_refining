# RC-33.28: what does a whole refinery burn in a year, and what goes up its chimneys?

The forecast for Taranto in 2005 misses eight numbers by 17.6%, root mean square, where 10% was allowed. So it stands at level 1. It is nearer than both rivals. Tested on 2026-12-23 on x86-64 Linux, on a clean clone of commit `fefc78cf170fa766c246cf3f873b9a86acf265e6`. The whole workspace passed there (2,842 tests, 0 failed). It was not run on aarch64.

The refinery's permit files print the tonnes of fuel oil, fuel gas and off-gas that each unit burned in 2005 (document 251737, page 8). A script had replaced every digit by a mark in the files that hold the answers: the heating values (251733), the year's heat (251741) and the chimneys (251742). The bead with its rule was created at 12:27:17 UTC. The forecast was calculated at 12:30:01 and posted at 12:30:12. The answers were unmasked at 12:30:18. The outcome was posted at 12:33:28.

| | The refinery prints | Forecast | Miss | Accountant | Without the off-gas |
|---|---|---|---|---|---|
| Net heat of the fuel oil, kJ/kg | 41,303 | 41,244 | -0.1% | -2.2% | -2.2% |
| Net heat of the fuel gas, kJ/kg | 48,025 | 46,645 | -2.9% | +3.1% | +3.1% |
| Net heat of the off-gas, kJ/kg | 5,443 | 7,660 | +40.7% | +809.4% | |
| Heat from fuel in 2005, MWh | 3,851,290 | 3,898,286 | +1.2% | +60.9% | -5.2% |
| Carbon dioxide of E1, t | 369,429 | 353,003 | -4.4% | -6.7% | -6.7% |
| Carbon dioxide of E2, t | 657,538 | 586,478 | -10.8% | +33.6% | -47.1% |
| Dry flue gas of E1, Nm3/h | 131,795 | 161,590 | +22.6% | +24.7% | +24.7% |
| Dry flue gas of E2, Nm3/h | 199,710 | 225,805 | +13.1% | +139.4% | -6.4% |
| **Root mean square miss of the eight** | | | **17.6%** | 291.6% | |
| Of the seven without the off-gas's heat | | | 10.9% | 59.7% | 20.5% |

Before the answer I had expected 5 to 8%. That was wrong.

| Criterion | State | Where it is shown |
|---|---|---|
| The forecast stands on the bead, with its time, before the answers were unmasked | Met | The bead's first comment. The test holds the posted values as constants and calculates them again |
| Every figure that is used stands in `figures.tsv` with its page and kind | Met | 72 new figures from eight documents. `check_figures.txt`: the script finds each on its page |
| All eight numbers are reported with both rivals, and every variant of part 5, misses first | Met | `score_refinery_fires.txt`, `test_plant_refinery_fires.txt`, and below |
| Atoms close in every fuel, in the off-gas and in the flue gas, and a second calculation without FORL gives the same numbers | Met | `test_plant_refinery_fires.txt`. The second calculation agrees within 0.05% where the heat of the fuel gas enters, since that has two different origins, and within 0.005% elsewhere |
| `docs/twin.md` states the outcome, and the level follows only from the rule | Met | The row "A refinery's fuel and chimneys" and the section on what a whole refinery burns |

## Variants, all named in the rule

| | Miss of the eight |
|---|---|
| 11.0% of the hydrogen lost to the off-gas instead of 13.0% | 16.4% |
| 8.5% lost | 15.1% |
| Tosco's first day alone | 17.6% |
| Tosco's second day alone | 17.7% |
| Hexane for the naphtha | 17.6% |
| All carbon monoxide shifted | 16.5% |

The plan at full capacity burns 1.1 times the tonnes of 2005, for all three fuels. So it is the same year scaled up and no second test.

Sulfur dioxide, reported and not judged: on E1 1,129 t with Tosco's sulfur, where 1,044 t were measured. On E2 the fuel's share comes to 185 t, where the refinery calculates 214.

## The refinery's numbers do not fit together

This was found after the score, and nothing was adjusted for it.

- **The off-gas.** The diagram prints the feed, steam, hydrogen and off-gas of both hydrogen units. If the feeds are pentane and methane, and the off-gas holds nothing but methane, carbon monoxide, carbon dioxide, hydrogen and water vapor, then atoms allow no less than 6,405 kJ/kg. The form prints 5,443.
- **Chimney E1.** It burned fuel oil and fuel gas only. The printed carbon dioxide and the printed flow make 16.3% by volume in dry gas at 3% oxygen. Tosco's fuel oil alone gives 13.9% and its fuel gas 11.5%.
- **The year's heat** is the printed tonnes times the printed heating values, within 0.4%. It tests nothing by itself.

## What this does not show

- Which of the refinery's numbers is wrong. Its fuels were never printed with their elements.
- That the numbers were measured. Annex E.4 (document 251747) calls the flue flows measured, by the monitoring system. It says that carbon dioxide is calculated by a procedure. For the heating values the form names no origin, and it is the form for full capacity.
- The fuel of Taranto. Oil and gas are those of Tosco's refinery in 1981.
- What a unit needs. The tonnes of fuel are the refinery's own. Whether FORL can foretell a unit's fuel is another question, and at the one heater tried it could not (RC-33.26).
