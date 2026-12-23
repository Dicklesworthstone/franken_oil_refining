# RC-33.27: does the twin know what a whole refinery's crude becomes in a year?

No. The forecast for Taranto in 2005 misses six shares of the crude by 13.6 points, root mean square, where 5 were allowed for level 2. Both simple rivals do better. Tested on 2026-12-23 on x86-64 Linux, on a clean clone of commit `ac4dc69`. The whole workspace passed there (2,837 tests, 0 failed). It was not run on aarch64.

Italy's environment ministry publishes the permit files of the country's refineries. Annex A25 of Taranto's draws the flow into and out of every unit in 2005 (document 251737, page 8). A script had replaced every digit in that
file by a mark before I read it. The bead with its rule was created at 11:54:23 UTC, the forecast was calculated at 11:54:48 and posted at 11:56:41. Then the digits were unmasked. The outcome was posted at 11:58:33.

| wt% of the crude | Plant | Forecast | All 37 crudes alike | A third each |
|---|---|---|---|---|
| Gas and naphtha | 23.47 | 25.58 | 18.30 | 33.33 |
| Kerosene | 8.10 | 15.67 | 13.24 | 11.11 |
| Gas oil | 20.07 | 20.39 | 19.89 | 22.22 |
| Residue of the crude tower | 48.36 | 38.35 | 48.56 | 33.33 |
| Vacuum gas oil | 8.71 | 24.94 | 28.47 | 16.67 |
| Residue of the vacuum tower | 39.64 | 13.41 | 20.09 | 16.67 |
| **Root mean square miss, points** | | **13.62** | 11.73 | 12.44 |

**So the step from a crude to a refinery's streams is at level 1.** Before the answer I had expected 2 to 4 points. That was wrong.

| Criterion | State | Where it is shown |
|---|---|---|
| The forecast stands on the bead, with its time, before the streams were unmasked | Met | The bead's first comment. The test holds the posted values as constants and calculates them again |
| Every figure that is used stands in `figures.tsv` with its page and kind | Met | 93 figures from seven documents. `check_figures.txt`: the script finds each on its page |
| Parts 2 to 7 are reported with both rivals and all variants, whatever they are, misses first | Met | `score_refinery_year.txt`, `test_plant_refinery_year.txt`, and below |
| Mass closes in the forecast, the diagram's own balance is checked, and a second calculation without FORL gives the same numbers | Met | `test_plant_refinery_year.txt`. The diagram's two towers take in 4,838.4 kt and give out 4,838.4. The second calculation agrees within 1 part in 10^8 |
| `docs/twin.md` states the outcome, and the level follows only from the rule | Met | The row "From a year's crude to its cuts" and the section on a whole refinery |

## Variants, all named in the rule

| | Miss, points |
|---|---|
| Cuts 10 °C lower | 13.12 |
| Cuts 10 °C higher | 14.13 |
| Twelve crudes of the former Soviet Union instead of Urals | 13.76 |
| The refinery's own plan at full capacity against the year | 0.24. It is the same year scaled up, no second plant |

## The other refineries

| Residue of the crude tower, wt% of the crude | Plant | Calculated |
|---|---|---|
| Falconara 2004, by the electricity of its vacuum tower | 44.3 | 48.6, all crudes alike |
| Rome 2004 | Between 40.9 and 52.6 | 48.6. The range is too wide to test anything |
| Sarroch 2003, seen before the rule was written | 47.9 | 44.4, by the crude's density |

Two prints of Falconara contradict each other: the vacuum tower's heat is 259,587 MWh in the table of fuels and 295,587 in the table of energy. Only the first fits its electricity.

## A designer's cuts

Taranto planned a second crude unit, and its designer prints cut temperatures and yields (document 3946, table 5.3). This is a design, not a measurement.

| Miss over seven cuts, points | The crude's own laboratory data | All 37 crudes alike |
|---|---|---|
| CPC blend, two samples | 1.24 and 1.26 | 7.86 |
| Urals | 2.74 | 1.84 |

So where cuts are printed the method comes close, but for Urals the crude's own data do worse than the mean. The designer's Urals is lighter, 0.8682 against 0.877.

## Corrected on the bead

The outcome's first text said that the file lets two other units take residue straight from the crude tower. No file of this refinery that I have says so. The sentence was withdrawn on the bead at 12:11 UTC. Why the plant got so
little vacuum gas oil is not known.

## What this does not show

- Which part is wrong. Taranto prints no cut temperatures, and the test cannot tell wrong cuts from a wrong crude.
- The crude. The printed origins give Italy 7% of the crude, and the refinery's own account 70%. So the origins describe other purchases, and one published assay stands for all Italian crude.
- How the flows were measured. The diagram is a yearly account that closes to its last digit, so somebody had already balanced it.
- A sulfur balance. The crude's cuts hold 82.8 kt of sulfur, and the refinery recovered 79.9. But the residue that it bought brought more, and no file prints how much.
