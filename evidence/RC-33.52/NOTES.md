# RC-33.52: what boils above the end of a crude's assay

`forl_assay::heavy_end::HeavyEnd` continues a measured boiling curve with Riazi's distribution. **It fails both limits that were set for 37 crudes. From 490 °C the average of the other crudes is the better guess, from 360 °C the two are equally bad.** Merey, foretold before its residue was read, holds on a single point. So FORL does not complete an assay with it on its own.

Recorded on 2026-12-24 (UTC) on an aarch64 Mac, on a clean clone of commit `84225359bc6dc6e62a6c6942434dfc5d05b73f96`. The whole workspace passed on x86-64 Linux on `8e178ab`, which has the same code of this bead (3,114 tests, 0 failed).

| Criterion | State | Where it is shown |
|---|---|---|
| The rule stands on the bead with a time before any curve was fitted, and the text says what had been seen | Met: 08:35:31 UTC, details at 08:36:20. First fit at 08:37:37 | The bead's description and first comment |
| The forecast for Merey stands on the bead with a time before its distillation points were read | Met: posted at 08:38:27 UTC, read after that | The bead's comments; `heavy_end_forecast.tsv` |
| Judgments 1 to 4 are carried out as written, with both rivals, and a failure is reported as a failure | Met. 1 and 2 fail, 3 fails against the average crude and holds against the straight line, 4 holds on one point | `test_heavy_end.txt`, `score.txt` |
| A second calculation that shares no code with FORL agrees within the limits | Met: 392 numbers, at most 0.0006 of what is allowed | `log.jsonl`, `second.txt` |
| Too few points, points that do not rise, and a temperature below T0 are refused or answered with a share of zero | Met | `test_heavy_end.txt` (`it_refuses_points_that_are_no_curve`, `a_curve_made_from_the_law_returns_it`) |
| `docs/twin.md`, `CONTRACT.md` and the bridge plan say how far the law may be trusted and what follows for Leona and for the vacuum tower | Met | `docs/twin.md`, "What boils above the end of an assay?"; `crates/forl-assay/CONTRACT.md`; `docs/delivery/bridge_plan.md` |

## The judgments

| Root mean square miss, in 100 of the crude | Law | Straight line | Average of the other crudes | Allowed |
|---|---|---|---|---|
| Weight below 550 °C, curve known to 360 °C | 5.73 | 7.22 | 5.67 | 3 |
| Weight below 550 °C, curve known to 490 °C | 3.02 | 4.02 | 2.15 | 1 |
| Merey, volume below 1,000 °F, one point | 0.78 too low | 1.90 too low | 1.60 too high (Leona only) | 4 |

## What was changed or found after the rule was written

- **Kazakh1.** It is the law's worst crude by far, 29 and 13 in 100 too low, and its assay is odd: 0.9 in 100 boil from 360 to 390 °C and 10.7 in the next 40 K. Without it the law misses by 4.40 and 2.55 and the average crude by 5.67 and 2.15 (`score.txt`). So both limits are missed either way, but from 360 °C this one crude decides which guess is better.
- **37 crudes, not 38.** The description had counted the table's header. Corrected on the bead before the first fit.
- **"D1160" is my reading.** The assay prints "ASTM distillation" and no method number. Corrected on the bead at 08:40 UTC.
- **Leona's curve.** The rule wanted it to pass through the last points of its three residues. They end at 1,029 to 1,031 °F with 77, 81 and 83 vol% of one crude below, which cannot all be true. The curve now follows the law from the end of the last narrow cut. Changed openly after those points had been seen. No judgment depends on it, except that the stand-in rival for Merey uses them.
- **B.** The paper keeps B at 1.5 for every oil. The rule let it run and did not say so. With 1.5 the misses are 7.56 and 5.87, and Merey would fail with 6.1. Calculated after the answers were known (`published.txt`).

## What this does not show

- **Anything above 550 °C for the 37 crudes.** Their last cut is one residue.
- **That Merey's success means much.** It is one point, 18 K beyond the last cut.
- **Where Leona boils above 1,006 °F.** FORL's curve there is the law and nothing else.
- **Whether an average crude is a good guess above 550 °C.** It was only compared up to there.
