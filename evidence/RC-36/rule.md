# RC-36 · When does FORL's kerosene freeze? A published equation, tried on 90 real jet fuels before their freezing points are read

Written on 25 December 2026, before any freezing point of the judges was opened.

## Why
In the refinery's month (RC-34) more kerosene always pays, because nothing looks at its quality. A real refinery stops drawing heavier kerosene when it would freeze too early for an aeroplane. FORL cannot say when that is. This bead gives a product of the crude tower its freezing point and tries the equation on fuels that FORL has never seen.

## What FORL does
1. **The equation.** The freezing point of a petroleum fraction in °R is −2390.42 + 1826 SG + 122.49 K − 0.135 T. SG is the specific gravity at 60/60 °F, T the mean average boiling point in °R and K = T^(1/3)/SG the Watson factor. Source: J. Jechura, CBEN 409, Colorado School of Mines, 1 July 2019, slide 141, which gives it from the API Technical Data Book and says "Good to about 7 °F". I read it there and not in the data book. The slide prints no range of validity, and a search found none. So FORL states the range on which it was tried and refuses nothing.
2. **A product of FORL's tower** counts as one fraction. Its gravity is its mass over its volume. Its mean average boiling point follows the definition on slide 118: half the sum of the molar mean and the cubic mean of its slices, with the molar masses that the tower has already.
3. **A real fuel of the survey** has gravity and test D86. Slide 119 prints the API's procedure 2B1.1, which leads from the 10, 30, 50, 70 and 90% points of D86 to the mean average boiling point. The survey prints 10, 20, 50 and 90%, so 30% and 70% are taken on the straight lines between 20 and 50 and between 50 and 90. Start and end of the distillation are not needed.
4. The two ways to the boiling point differ. For the 63 Jet A that have both, the way over slices (D86 turned into true boiling points by `forl_assay::d86`) gives a freezing point 1.3 K higher on average than the API's procedure. The judgments use the procedure. The difference is told.
5. Nothing is fitted, whatever comes out.

## The judges
**A. Aviation turbine fuels, 1980.** E. M. Shelton, US Department of Energy, DOE/BETC/PPS-81/2, March 1981, https://www.osti.gov/servlets/purl/6539922, sha256 6e340446ef6c8a5d03b323c4e2c212bff41ca1e752e09a90523e08176cbda2c6. Table 4 prints 98 finished fuels of US refineries: 26 of grade JP-4, 5 of JP-5 and 67 of Jet A. It is no crude assay, so FORL's seal on the Bureau of Mines' analyses (SRC:ASY-15) is read as not covering it. That is the reading of two agents and not the owner's ruling.

**B. Clair crude**, assayed by Chevron, Oil and Gas Journal, 19 June 2006, https://www.ogj.com/general-interest/companies/article/17224411/special-report-chevron-assays-clair-crude. Its cuts of 302 to 374, 374 to 455 and 455 to 536 °F have a gravity and a freezing point. The mean average boiling point of a cut is the middle of its range.

## What was seen before this rule
- Of A: title, introduction, column heads, and gravity and distillation of all 98 fuels. They were read from the text layer and mended by the page image, of which only the left 45 parts in 100 were shown. All seven columns agree with the printed average, least and greatest value of each grade.
- Of A's freezing column only how the cells are written: eight are a bound with a "<" (items 8, 9, 11, 24, 25 and 26 of JP-4, 52 and 82 of Jet A), the others are plain negative numbers. In the first six rows of JP-4 one has three digits and five have two, and in the first six of Jet A all have two.
- The summary tables of A (PDF pages 10 to 12) and the report NASA TP-2056 on the same surveys stay shut. Of its table of contents and legends some words were seen with every digit masked.
- Of B: the names of its rows and the ranges of its cuts, told by an agent that was asked to tell no value.
- Known, so no judge: Leona (Oil and Gas Journal, 9 June 1997). Its cut of 392 to 482 °F freezes at −22 °F and that of 482 to 572 °F at 21 °F. The equation gives −32 and 5 °F, which is 5.8 and 8.9 K too cold. Cascade Chinook and Hibernia were seen too and are not used.
- Known as a limit: Jet A may freeze at −40 °C at most (slides 62 and 63 of the same course). It is also general knowledge that most Jet A freezes some kelvins below that.

## What was tried on the open columns, and dropped
- **Slices and an index.** The first plan was to cut each fuel into slices, give each slice its own freezing point by the equation and blend them by the index of Al Mulla and Albahri (2017, as printed in Chemical Engineering Transactions 97 (2022), 541 to 546, https://aidic.it/cet/22/97/091.pdf). That gives Jet A −34 °C on average, and no Jet A may freeze above −40 °C. So it was lost before it was judged. The index is made for blends of whole streams, and the equation for whole fractions.
- **The mean by volume.** The first draft of this rule used it for T. It gave Jet A −39.0 °C on average. Another agent that read the draft found that the equation asks for the mean average boiling point.

## Rows that do not count
- The eight cells with a "<" are no numbers. For them it is told whether the forecast lies below the bound. They are the coldest fuels, so leaving them out flatters the flat number of judgment 2.
- No fuel is printed twice. If the page image does not show a cell clearly, it does not count and is named.

That leaves 90 fuels: 65 of Jet A, 20 of JP-4 and 5 of JP-5.

## Judgments
Misses are forecast less printed value, in kelvins. The printed °F are converted in the test.

1. **Jet A, blind.** The root mean square of the misses is at most 5 K. The slide promises 3.9 K.
2. **Better than one flat number.** For the same fuels it is smaller than with −40 °C for each of them, the grade's own limit. Refiners blend towards it, so it is a hard rival. FORL puts 20 of the 65 fuels above −40 °C. By the grade's limit none should lie there, so for each of these 20 the flat number is closer unless the survey prints a fuel off its specification. As a rule only the other 45 can win this judgment. A copy of the known case, Leona's −30 °C (−22 °F) for its cut of 392 to 482 °F, is an easier rival than −40 °C for every fuel within the limit, so it is not judged beside it.
3. **It follows.** The correlation between forecast and printed value over the same fuels is at least 0.5.
4. **JP-4, blind.** The root mean square is at most 5 K. This is a much lighter and wider fuel.
5. **Clair, blind.** The root mean square over its three cuts is at most 5 K.
6. **A second calculation** in Python, written without FORL's code and with its own reading of both slides, gives the same freezing point for all fuels and cuts within 0.01 K. The way from D86 to the mean average boiling point stands in FORL's test and not in its library. So the library is judged for the equation alone, and its way over slices is told. Every place that names the level says so.

Told and not judged: JP-5 (five fuels), the mean miss of each grade, the rank correlation over Jet A, the same misses with the boiling point from slices, both dropped plans on all grades, and FORL's own kerosene.

**Level.** 3 if all six hold, 2 if 1, 2 and 6 hold, else 1. At level 2 with judgment 4 or 5 lost, every place that names the level says "for Jet A only".

## What I expect
The forecasts for the 65 Jet A have a mean of −41.3 °C and reach from −48.2 to −36.9. If every fuel keeps the limit, their root mean square cannot be below 0.9 K, so nothing is lost yet. JP-4 is foretold at −75.2 °C on average and JP-5 at −39.9. Judgment 4 starts with a burden: of the first six JP-4 the five with two digits lie at −72.8 °C or above, and FORL foretells −82.8, −78.0, −78.2 and −73.5 for four of them. So its root mean square cannot be below 2.8 K. The equation was too cold for both cuts of Leona. If most Jet A freeze several kelvins below their limit, it is too warm for them, and then judgment 1 and 2 are in danger. A correlation of 0.5 is not much, but all fuels of one grade sit in a narrow band below their limit. A failure is reported as a failure.

## What follows in FORL
- `Cuts::freezing_k` beside `Cuts::d86_95_c` in `crates/forl-unitops/src/crude/cuts.rs`, with the misses in its comment.
- The refinery's hour tells the freezing point of its kerosene, and the player of the month reads it for every setting that it asks for.
- Not here: a price or a refusal at the jetty for kerosene that freezes too early, blends in the tank, smoke point, cloud and pour point of diesel.
