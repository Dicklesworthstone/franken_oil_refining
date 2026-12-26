# RC-36, second rule · From one measured cut of a crude to its neighbour

Written on 25 December 2026 (EST), after the first rule was judged and before any freezing point of the two crudes below was opened. The forecasts are in this file.

## Why a second rule
The first rule (`rule.md`, sha256 c678f060856399e364f879088cc7fffa38f0b47aa4aaa655c565f7ddb99b5474) is judged, and the equation alone lost judgments 1, 3, 4 and 5. It misses 65 real Jet A by 6.1 K, where 5 were allowed, with a correlation of 0.27. It misses 19 JP-4 by 13.6 K and Clair's three cuts by 10.1 K. That result stands and is reported whatever happens here.

Clair showed something that was not foretold. Its three misses are +10.8, +9.8 and +9.6 K. So within that crude the steps from cut to cut are right to about 1 K, and what is wrong is one offset for the crude. A refinery has an assay of its crude. One measured freezing point could give that offset.

Because this was seen after the answers, Clair can't judge it. Nor can Leona, Hibernia and Cascade Chinook, whose numbers were seen before.

## What FORL would do
The freezing point of a product is the equation's value for the product, plus a constant of the crude. The constant is what the equation misses at the one cut of the crude's assay that lies nearest. For FORL's crude, Leona, that is the cut of 392 to 482 °F, which freezes at −22 °F, and the constant is +5.8 K. A cut boils at the middle of its range, as in the first rule. Nothing else is fitted.

**How far.** The largest step that is judged here has 70 K between the middles of two cuts (Doba, 230 to 300 °C). So FORL goes at most 70 K from the measured cut. Beyond that it tells no freezing point. FORL's kerosene stays inside. Leona's measured cut has its middle at 225 °C. By the tower's cut points the kerosene of the usual setting boils from 153 to 216 °C, which is 63 K wide with its middle 40 K away. At the settings that the month allows, 0.80 to 1.10 of the usual flow, it is about 51 to 70 K wide and 47 to 37 K away.

## The judges
- **Agbami** (Nigeria), Oil and Gas Journal, 12 July 2010, https://www.ogj.com/refining-processing/petrochemicals/article/17208224/guide-to-world-crudes-deepwater-agbami-field-produces-light-low-sulfur-crude. Four neighbouring cuts, 350 to 650 °F (printed in °C, 176.7 to 343.3).
- **Doba** (Chad), assayed by ChevronTexaco, Oil and Gas Journal, 5 April 2004, https://www.ogj.com/general-interest/companies/article/17231967/chevron-texaco-assays-doba-crude. Three neighbouring cuts, 150 to 340 °C.

An agent named the cuts and told their gravities. It was asked to tell no freezing point and has told none, only that each of the seven is a plain number and stands clearly under its own cut. Doba's two lighter cuts, below 150 °C, are lighter than any kerosene. They have a freezing point too and are only told. Two other crudes were found and are not used, because their makers' data may not be passed on (Azeri Light of BP, Saxi-Batuque of StatoilHydro). Merey stands beside Leona, and its lighter cut has only a bound, so it gives no step.

**All judges have one source, and that is the weak side of this test.** Doba was assayed by ChevronTexaco, Clair by Chevron. Agbami is a field that Chevron operates, and its article names no laboratory. Published assays often print cuts that a program has calculated from fewer measured ones, and nobody has checked whether these freezing points are measured. If they are calculated, the steps follow a smooth formula, perhaps one like this equation, and then they flatter it. Clair's nearly equal misses could come from that too. The only known step from another laboratory, Leona's by Corpoven, is the one that the equation misses most, by 3.2 K. A search for a second crude from another laboratory found none that is free to use.

## Forecasts
Steps in kelvins, from the lighter cut to the heavier.

| Crude | From | To | °API | Foretold step | Rival: 0.4606 K per K of boiling point |
|---|---|---|---|---|---|
| Agbami | 350 to 425 °F | 425 to 500 °F | 49.7, 43.3 | 17.07 | 19.19 |
| Agbami | 425 to 500 °F | 500 to 575 °F | 43.3, 41.3 | 15.88 | 19.19 |
| Agbami | 500 to 575 °F | 575 to 650 °F | 41.3, 37.7 | 14.64 | 19.19 |
| Doba | 150 to 200 °C | 200 to 260 °C | 38.7, 31.0 | 26.69 | 25.33 |
| Doba | 200 to 260 °C | 260 to 340 °C | 31.0, 25.1 | 28.71 | 32.24 |

The equation alone, without any constant, gives −47.96, −30.89, −15.01 and −0.37 °C for Agbami and −56.32, −29.64 and −0.92 °C for Doba.

The rival's 0.4606 is the printed rise of the three known steps together: Clair's two (20.0 and 19.4 K) and Leona's (23.9 K). The equation gives 19.0, 19.2 and 20.7 for them.

## Judgments
1. **The steps.** The root mean square of the five misses is at most 3.9 K, which is what the slide promises for the equation itself.
2. **Better than a plain slope.** It is smaller than the rival's over the same five steps. The rival has been fitted to all three known steps, and the equation to none.
3. **The constant helps.** Each of the five lighter cuts is foretold from its heavier neighbour, as FORL would do it for its kerosene. The root mean square is smaller than that of the equation alone for the same five cuts. This is not independent of judgment 1: the miss of the lighter cut is the miss of the step with the other sign, so its root mean square is the same number. The question is only whether that number is below the equation's own.
4. **A second calculation** in Python, without FORL's code, gives the same steps within 0.01 K.

**Level.** 3 if all four hold, 2 if 1, 3 and 4 hold, else 1.

**What hangs on it.** At level 2 or 3 the player of the month reads the freezing point of the kerosene for each setting, with the miss and the one source beside it. At level 1 the month tells none, and FORL has no freezing point that it would act on.

## What I expect
The equation has been too small for all three known steps, by 0.2 to 3.2 K, so it may be too small again. Then the plain slope wins judgment 2. Doba is heavy for its boiling range, and nothing like it is among the known crudes, so its steps are the hard part. Five steps from two crudes are few. If this holds, it holds for neighbours of a measured cut and for nothing further away.
