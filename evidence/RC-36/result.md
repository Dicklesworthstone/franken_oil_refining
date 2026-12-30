# RC-36 · What came out

## First rule: the equation alone loses

`rule.md` was stamped at 04:19:31 (DigiCert) and 04:19:32 UTC (FreeTSA) on 26 December 2026, the forecasts in `forecast.md` at 04:20:08 and 04:20:09. After that the freezing column of the survey and the three freezing points of Clair were opened.

| | Judgment | Asked | Found | |
|---|---|---|---|---|
| 1 | Root mean square over 65 Jet A | at most 5 K | 6.05 K | lost |
| 2 | Smaller than with one flat number, −40 °C | below 6.96 K | 6.05 K | won |
| 3 | Correlation over the same fuels | at least 0.5 | 0.27 | lost |
| 4 | Root mean square over JP-4 | at most 5 K | 13.64 K over 19 fuels | lost |
| 5 | Root mean square over Clair's three cuts | at most 5 K | 10.09 K (+10.8, +9.8, +9.6) | lost |
| 6 | A second calculation gives the same | within 0.01 K | at most 0.0005 K over the 98 fuels | won |

So the equation alone is level 1.

Told as promised:
- **JP-5.** 11.10 K over five fuels. FORL is too warm for every one of them.
- **Mean misses.** Jet A +3.8 K, JP-4 −11.9 K, JP-5 +10.3 K.
- **Rank correlation over Jet A.** 0.28.
- **The hardest comparison was not among the judgments.** One number for all Jet A, their own mean of −45.1 °C, misses by 4.74 K. The equation is worse than that. Nobody can know this mean beforehand, but it shows that the equation knows next to nothing about how one Jet A differs from another.
- **The mean by volume,** which the first draft of the rule used, gives 6.92 K for Jet A, 9.77 for JP-4 and 12.37 for JP-5. It would have lost as well.
- **The way over slices,** as FORL's tower would go, for the fuels whose boiling curve FORL's `d86` module takes: 7.11 K for 62 Jet A, 14.44 for 16 JP-4 and 12.31 for 5 JP-5.
- **The first plan,** slices blended by the index of Al Mulla and Albahri, for the same fuels: 11.83 K, 10.85 K and 17.84 K.
- **FORL's own kerosene.** By the lost equation it would freeze at −54.9 °C in the usual hour and at −52.9 °C with 15% more of it. A miss of 6 to 50 K stands behind these numbers, so no one should use them.
- **The bounds.** Seven of the eight forecasts lie below their bound. Item 52 does not: printed is "< −48 °F" (−44.4 °C), foretold −41.2 °C.

About the table:
- Item 22 of JP-4 has a dash for its freezing point. The rule had counted it as a number, so 19 JP-4 were judged and not 20.
- Item 35 is printed as −87 °F, and so is the least value of the grade. It may be a misprint for −47: the printed average of −48 agrees with −47 there (−48.4) and not with −87 (−49.0). It stays in. Without it judgment 1 would be 5.22 K and still lost.

## Why it loses
The equation knows a fuel by its gravity and its mean boiling point. What freezes first in a kerosene are its long straight paraffins, and two crudes with the same gravity and boiling point can hold very different amounts of them. That is the usual explanation and was not tested here.

## Second rule: one measured cut does not mend it

`rule2.md`, forecasts included, was stamped at 04:31:35 UTC by both authorities. After that the freezing points of Agbami and Doba were opened.

| Crude | Step | Printed | Equation | Plain slope |
|---|---|---|---|---|
| Agbami | −45.2 to −23.1 °C | 22.1 K | 17.1 (−5.0) | 19.2 (−2.9) |
| Agbami | −23.1 to −0.7 °C | 22.4 K | 15.9 (−6.5) | 19.2 (−3.2) |
| Agbami | −0.7 to 16.4 °C | 17.1 K | 14.6 (−2.5) | 19.2 (+2.1) |
| Doba | −102 to −83 °C | 19 K | 26.7 (+7.7) | 25.3 (+6.3) |
| Doba | −83 to −45 °C | 38 K | 28.7 (−9.3) | 32.2 (−5.8) |

| | Judgment | Asked | Found | |
|---|---|---|---|---|
| 1 | Root mean square of the five steps | at most 3.9 K | 6.62 K | lost |
| 2 | Smaller than with a plain slope | below 4.39 K | 6.62 K | lost |
| 3 | Smaller than the equation alone | below 32.3 K | 6.62 K | won |
| 4 | A second calculation gives the same steps | within 0.01 K | the same | won |

Level 1. As the rule says, the month tells no freezing point, and FORL has none that it would act on.

Told as promised: Doba's two lighter cuts freeze at −122 (10 to 80 °C) and −118 °C (80 to 150 °C). Agbami's cut below the four has no number, because it had not frozen at −73 °C, where the test ended. Neither article names how the points were found. A note in Agbami's reads "Calculated value", and it is not clear which row it marks.

## What to take from it
- Kerosenes that boil alike can freeze very differently. Doba's cut of 200 to 260 °C freezes at −83 °C and Agbami's of 218 to 260 °C at −23. The equation sees their gravities, 0.871 and 0.810, and still foretells nearly the same for both, −30 and −31 °C. It misses Doba's by 53 K.
- One measured cut takes away most of that miss (32 K become 7), but not enough to say whether a kerosene meets a limit that others meet by one or two kelvins.
- What is left to try is a crude's own table with several measured cuts, read between its lines, or a law that knows how much long paraffin a cut holds. Any new attempt needs crudes that are not named in these files.

## Third rule: a plain slope from the crude's own measured cut loses by a little

`rule3.md` was stamped on 30 December 2026 at 05:57:27 (DigiCert) and 05:57:28 UTC (FreeTSA). After that `judge3.py` opened the freezing points of ten assays that a helper had copied into covered files. Nobody but the helper had read them.

| | Judgment | Asked | Found | |
|---|---|---|---|---|
| 1 | Root mean square over the lightest cut of nine crudes | at most 4.4 K | 4.59 K | lost |
| 2 | Smaller than a flat number that knows the answers | below 8.99 K | 4.59 K | won |
| 3 | The width, two steps of Kutubu | at most 4.4 K | 5.69 K (−3.9, −7.0) | lost |

Level 1. As the rule says, FORL tells no freezing point.

Printed less foretold, in K:

| Crude | Lightest cut from the middle one | Told only: middle one from the heaviest | Told only: with the crude's own slope |
|---|---|---|---|
| Liza | +4.1 | +0.8 | +3.3 |
| Grane | +4.0 | +2.0 | +2.0 |
| Medanito | 0.0 | −1.0 | +1.0 |
| Oseberg | +7.0 | 0.0 | +7.0 |
| Hebron | +5.0 | −2.0 | +7.0 |
| Mondo | +8.0 | +1.0 | +7.0 |
| Peregrino | −1.1 | −4.4 | +2.7 |
| Troll | +4.0 | +1.0 | +3.0 |
| Njord | 0.0 | −3.0 | +3.0 |
| Mariner (simulated, not judged) | +13.0 | +6.0 | +7.0 |

- **The misses lean one way.** Their mean is +3.5 K. From 225 down to 175 °C the freezing point falls less than the slope says. One cut higher the same slope misses by 2.1 K with no lean to speak of.
- **The largest miss to the warm side is 8.0 K.** The rule gives FORL's kerosene −47.8 °C in the usual hour. Jet A must stay liquid down to −40 °C. So the limit lies inside the error already at the usual setting, and nobody can say from this rule which setting keeps it.
- **No new slope is taken from these nine.** Most of them are Equinor's or ExxonMobil's, whose assays may be judged with but not fitted to or passed on. The freezing points stay out of the repository, and `sources.md` tells the pages.
- **A real refinery measures it.** FORL's crude has no measured cut below 200 °C. With one, a rule would have to bridge a few degrees and not fifty.

`python3 judge.py` beside this file gives every number of the first two rules again, except the misses over slices, with the index and of FORL's own kerosene, which were made with drafts that are not in the repository. `judge3.py` gives those of the third from the pages' numbers.
