# RC-36 · Third rule: a plain slope from the crude's own measured cut

Written before any freezing point of the ten judging crudes was opened. A helper copied them into two files that this session has not read (`covered.tsv`, sha256 b80b22ff540668bb686fbb0749014bf8b8a403a984d9db2c07b100c5b4ba96c6, and `covered_width.tsv`, sha256 89f3a93c30ecc475a6e652a17a202ff02178d491d099a227e46ea7038222e7f0). Known are the names, the cuts, their gravities and the pages.

## The rule
T(a, b) = T(cut) + 0.4606 × (0.65 × (b − b_cut) + 0.35 × (a − a_cut)), in °C. The product boils from a to b, the crude's nearest measured cut from a_cut to b_cut.

- **0.4606 K per degree** is the printed rise of three known steps together: two of Clair and one of Leona. It was the rival in `rule2.md` and did better there than the rule on trial: 4.39 K over five steps of Agbami and Doba.
- **0.65 and 0.35** divide it between the two ends of the cut. They come from a trial calculation: straight paraffins spread evenly over the boiling points, each freezing out where its share just dissolves, set on Leona's and on Clair's cut. The upper end got 0.56 to 0.68 of the whole. For cuts of the same width the two shares make no difference.
- **For FORL's kerosene:** Leona's cut of 200 to 250 °C freezes at −30 °C. The kerosene of the usual hour boils from 153 to 216 °C, so the rule says −47.8 °C. With a fifth more of it (up to about 227 °C) it says −44.5 °C.
- Only for the crude alone. FORL's second crude, Merey, prints a bound for its lighter cut, so a mixture gets no number.

## The judges
Nine assays of whole crudes that the Oil & Gas Journal printed between 2014 and 2023: Liza, Grane, Medanito, Oseberg, Hebron, Mondo, Peregrino, Troll and Njord. Each has cuts of 150 to 200, 200 to 250 and 250 to 300 °C, or nearly so. A tenth, Mariner, is a simulated assay by its own words. It is told and not judged. Kutubu (1993) has three cuts that overlap: 140 to 190, 140 to 230 and 190 to 230 °C.

The lightest cut is foretold from the middle one, as FORL would do it for its kerosene.

## Judgments
1. **The step.** The root mean square of the nine misses is at most 4.4 K.
2. **Better than one number.** It is smaller than that of a flat number which knows the answers: for each crude the mean of the other eight printed freezing points of that cut.
3. **The width.** For Kutubu the cut of 140 to 230 is foretold from that of 190 to 230 °C, and 140 to 190 from 140 to 230. The root mean square of the two misses is at most 4.4 K and smaller than with a rule that looks only at the middle of a cut (0.5 and 0.5) and than with one that looks only at its upper end (1 and 0).

## What follows
- **M is the largest miss to the warm side among the nine** (printed less foretold), and 0 if there is none. If FORL's crude is one more like them, its kerosene freezes no warmer than the rule's number plus M in nine cases of ten.
- **1 and 2 hold:** FORL tells the freezing point of its kerosene with M beside it, and says of a setting that it keeps a limit only if the number plus M does. If 3 fails, the upper end counts alone, which gives the warmest number for a kerosene that is wider and lighter than the measured cut.
- **1 or 2 fails:** FORL tells none, as today.
- Level 3 if all three hold, 2 if only 1 and 2 hold, else 1.

## Weak sides, known before
- **One house.** Seven of the nine were issued by Statoil or Equinor, Oseberg probably too, and only Liza by another company (ExxonMobil).
- **Perhaps calculated.** No page says how the freezing points were found. An assay program may have smoothed them. Then a smooth rule wins too easily, and the judgment says less about real kerosene.
- **Leona is no North Sea crude.** It is a heavier crude from Venezuela.
- **Two misses for the width** are few, and Kutubu's page has a note "calculated" that no line refers to.
- **The numbers stay out of the repository.** Equinor's and ExxonMobil's assays may not be passed on. Whoever wants to repeat the judgment copies the cuts from the pages (`sources.md`) and runs `judge3.py` on them. The misses are printed in `result.md`.

## What I expect
The known steps rise by 0.38 to 0.55 K per degree, apart from Doba's. So most misses should stay below 4 K. The flat number is the harder rival if the nine crudes freeze alike. The width is a coin toss.

The judge is `judge3.py`, sha256 6337aada70ec2be9f42a0559d58effd9fd0b332e6407d4d5c45525019bbd36dd.
