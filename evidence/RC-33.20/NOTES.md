# RC-33.20: does one Watson factor give every cut its density?

No. A typical shape of the factor over the boiling range does better, and the twin takes it over, as the rule asked. Measured on 2026-12-23 on x86-64 Linux, on a clean clone of commit `2d5e0a97c532`.
The whole workspace passed there (2,821 tests in 341 runs, none failed). This commit was not run on aarch64.

The data are 37 crudes that the laboratory in Burgas distilled and measured cut by cut (Stratiev et al., Energies 2022, 15, 7765, supplement, CC BY 4.0). The rule was written on the bead before anything was
calculated. 28 crudes, 584 cuts, lie inside the older limits of gravity and are judged. The typical miss is the root mean square in g/cm³.

| Part | Result | Asked | Holds |
|---|---|---|---|
| 1. One Watson factor for the whole crude | 0.01396. It beats the typical crude (0.01307) in only 7 of 28 | At most 0.010, and better than the typical crude in two thirds of the crudes | **No** |
| 2. The same factor times a typical shape, taken from the other crudes | 0.01080, which is 23% smaller. It beats the single factor in 25 of 28 (and the typical crude in 16) | At least a fifth smaller than part 1, and better in two thirds of the crudes | Yes: the twin takes it over |
| 3. Sulfur, as a factor either way | Naphtha 2.95, middle distillate 1.62, gas oil 1.40 | At most 1.5 | Gas oil only |
| 4. The cuts added up against the whole crude | Density 0.985 to 1.019. Sulfur 0.86 to 1.16, but Kazakh1 0.47, Kazakh2 1.36 and El Sharara 1.62 | Reported | - |

With all 37 crudes and 765 cuts, the three misses are 0.01625, 0.01488 and 0.01268.

| Criterion | State | Where it is shown |
|---|---|---|
| Every number of the three tables stands in `crude_cuts.tsv` as printed, a script finds each on its page, and the source stands in `sources.tsv` | Met | `check_figures.txt`: 2,530 numbers of crudes compared with the paper's own files, no failure |
| Parts 1 to 4 are reported with rivals, variants and left-out items | Met | The table above, `test_plant_crude_cuts.txt`, `score_crude_cuts.txt` |
| The twin's cuts follow part 2, and a crude with measured densities can use them | Met | `src/crude/cuts.rs`, `test_plant_crude_cuts.txt`, `test_plant_crude_tower.txt` |
| A second calculation without FORL agrees within 1 in 10,000 | Met | `e2e_rc_33_crude_cuts.txt` |
| `docs/twin.md` states the outcome and what it means for the two towers | Met | Section 5 and the rows of both towers |

## What it does to the towers

- **Crude tower:** temperatures miss by 9.3 K instead of 9.2, the 95% points by 14.1 K instead of 14.3. So the shape neither helps nor hurts there.
- **Vacuum tower of RC-33.19:** its feed keeps one factor, because its cuts were never measured. With the shape as a variant it yields 41.4 vol% instead of 42.4. The plant got 31. The verdict stands.

## Things to know

- **A first run averaged differently.** It counted several crudes from one field one by one instead of as one. That was not the rule and was corrected at once. The typical crude read 0.01289 and the shape
  0.01091 in that run. The verdict was the same.
- **The bead says 20 cuts.** Between 70 and 550 °C the table has 21, because six crudes have one cell for 70 to 110 °C. The yields are 20 cuts and a residue.
- **The paper's rows of Caspian H are shifted.** Its densities and sulfur are read one column further right. This was written on the bead before the calculation, with the other odd cells.
- **Two cuts of Prinos** (240 to 280 °C) are left out as slips by the rule. One is printed as 0.738.
- **The limits of gravity are wider now,** 0.62 to 1.044. The upper one follows from a heat table of the National Bureau of Standards. The lower one is invented and labelled so.
- **The shape has a step at 550 °C,** where the distillate ends and the residue begins. In the crude tower the gravity jumps there from 0.942 to 1.003.

## What this does not show

- Nothing about crudes that Burgas did not run. The shape is an average over these 37.
- Nothing about the residue's inside. It is one number per crude.
- Naphtha's sulfur can't be foretold this way: it misses by a factor of three.
