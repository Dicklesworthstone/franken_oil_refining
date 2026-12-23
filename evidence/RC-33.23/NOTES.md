# RC-33.23: do the runs of 2022 of a residue hydrocracker foretell those of 2023?

Only in part. Measured on 2026-12-23 on x86-64 Linux, on a clean clone of commit `2d5e0a97c532`. The whole workspace passed there (2,821 tests in 341 runs, none failed). This commit was not run on aarch64.

The data are 39 dated runs of 2022 and 28 of 2023 of the residue hydrocracker in Burgas, from the supplements of two papers under CC BY 4.0. A rate law for two stirred tanks and a straight line each got
three constants from 2022 alone. The rule was written on the bead at 08:55 UTC on 2026-12-23, before anything was calculated, but after the tables had been read, so with the outcomes in view.

| Conversion of the residue in 2023, wt% | Law | Straight line | Copy of the last run of 2022 | Rule |
|---|---|---|---|---|
| Typical miss over 28 runs | 4.66 | **3.81** | 12.97 | The law must beat both. **It doesn't** |
| Mean of the five runs at 405 °C, where the plant had 53.72 | **52.02** | 56.19 | 82.70 | Within 3 and nearer than both. It is |

**The rule asked for both, so no unit is built from this law.** FORL still has no residue hydrocracker.

| Criterion | State | Where it is shown |
|---|---|---|
| The runs stand in a table as printed, a script finds every number in the documents, and what is left out is named with the reason | Met | `check_figures.txt`: 1,322 numbers of the hydrocracker, no failure. Left out of the verdict: two runs of January 2023 that only the first paper prints, a third that both print, and three without a date |
| Parts 1 to 9 are reported with both rivals and all variants, whatever they are, misses first | Met | `score_hydrocracker_runs.txt` |
| A second calculation gives the same constants and the same foretold conversions | Met | `test_plant_hydrocracker_runs.txt`, `e2e_rc_33_hydrocracker_runs.txt`. The test fits in Rust, the script in Python, each by its own method, and 70 runs agree within 0.001 wt% |
| `docs/twin.md` states the outcome as the rule says | Met | The section on the residue hydrocracker, and its row among the units without a model |

## What else was found

- **The constants are hardly known.** The sum of squares over 2022 grows by a tenth only at an activation energy of 207 or of 1,005 kJ/mol (best 353), and at an order of 1.2 or 6.8 (best 2.3).
- **2023 lies outside of 2022 in two ways.** Five runs are cooler. In 17 of the 28 the oil stays longer than in any run of 2022, and 12 of those are warm. From March to June the plant converts 3 to 8 wt%
  more than the law says. The feed's recycle rose at the same time (correlation with the miss 0.60). These runs can't tell the two reasons apart.
- **Variants, none of them judged:** first order misses by 3.15 and beats the line, but gives 57.5 at 405 °C. Plug flow 4.83, one tank 4.72. The authors' own constants 2.63, but they were fitted to these runs.
- **Products:** diesel is foretold within 4.0 wt% (copy 8.3), vacuum bottoms within 4.4 (copy 13.3), vacuum gas oil only within 7.0 and worse than the copy (5.9).
- **Metals removal is not foretold.** The law misses by 19.5%, the line by 9.9.
- **The papers disagree** about the metals removal of two runs: 39.4 or 50.0% on 11 April 2022, 97.9 or 90.0% on 28 November 2022. With the second paper's values the misses are 15.2 and 8.2.

## Corrected after the first calculation

The rule was not touched. The bead's text said 79 dated runs (there are 69), named the wrong first author for the first paper, and gave the wrong set of runs for the authors' own fit. The first printout cut the
range of the rate constant off at the limit of the search. One line was added that is no part of the verdict: the first paper's own straight line, sent to the journal on 23 February 2023, misses the 23
later runs by 3.82, our line by 4.04 and the law by 4.95.

## What this does not show

- Nothing about another plant, and nothing about sediment, catalyst activity or hydrogen, which the papers don't print run by run.
- Conversion is the plant's own calculation from balances. Two tables of the second paper differ by up to 9 wt% for one run.
- The check of the numbers catches a wrong digit. The columns were compared with the printed headers by eye.
