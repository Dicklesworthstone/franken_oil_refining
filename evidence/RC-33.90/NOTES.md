# RC-33.90: an amine plant that moves, foretold for the CO₂ plant beside the refinery at Mongstad

**The forecast failed five of its six judgments against the plant.** When the gas changes, FORL's answer comes at the wrong time, with more gas also too strongly, and one stirred tank is a better guess. When the solvent falls, FORL is right and beats every guess. At rest it is within 3.2 in 100, but "the same heat for each kilogram" is nearer.
"Amine plant with MEA, over time" gets level 2, as the rule says: a second calculation returns it, a real plant does not.

Recorded on 2026-12-28 (UTC) on a clean clone of commit `e014a381e3bbab925bbb29e417d6a3b8cf152426` on x86-64 Linux, and on aarch64 macOS on the same commit. The whole workspace passed on aarch64 on commit 9547e4fe06cedece1a7f368b401ddf0448ab49fa, a trial that differs from this one only in papers: 502 test programs, 3,854 tests passed, 0 failed, 3 ignored. On x86-64 the push gate ran the tests of the changed crates and of all that depend on them, on this commit.

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 8 are carried out as written, and a failure is reported as a failure | Met. 1, 2, 3, 4 and 6 fail, 5, 7 and 8 hold | `judged.txt`; `rule.md`, `forecast.md` and `forecast.tsv` with their stamps; `moves_log.jsonl`; `day.txt` |
| Rule and forecast are stamped before the product of cases 2 to 10 or any curve of the plant's product or uptake is read | Met. Stamped at 20:27:09, 20:27:36 and 20:27:39, the answers read from 20:27:49 | `opened.txt`; the six stamps |
| The example says after how many minutes the product has made half and nine tenths of its way when gas, heat or solvent falls by a fifth | Met: 103.5 and 200.75, 0.25 and 6.25, 6 and 10 | `falls.txt` |
| The documents say what was set on the plant, which settings were not blind, how far the law of MEA misses, what a pass proves and what it does not cover | Met | `docs/twin.md`, "An amine plant, while it moves"; `crates/forl-unitops/CONTRACT.md` |

## The judgments

A miss is the root mean square of forecast less record, each about its own mean, in 100 parts of the record's own movement.

| | Found | Allowed | |
|---|---|---|---|
| 1. The product follows the gas, blind | 81.2 with less gas, 61.9 with more | 40 each | **fails** |
| 2. By as much and when, blind | it would have to be multiplied by 0.68 and 0.66; 34 minutes early, 6 late | 0.8 to 1.25, 6 minutes | **fails** |
| 3. Nearer than five guesses | one stirred tank misses by 47.0 and 39.8 | nearer by 5 than each | **fails** |
| 4. Nearer than solvent that only travels | 72.2 over both tests, the guess 64.0 | nearer by 5 | **fails** |
| 5. Less solvent, blind | 26.1, the best guess 34.6 | 40, and nearer by 5 than each | holds |
| 6. At rest, nine settings | 3.19, in the four blind ones 3.36; the same heat for each kilogram 2.09 | 8, and nearer by 1 than each of three guesses | **fails** |
| 7. The library | 4,009 rows, at most 1.0e-05 kg/s apart, on both processors | 2 units of the last digit | holds |
| 8. The refinery's day | the same bytes, `f1780db7…`, year `12d891b5…`, on both processors | the same | holds |

The plant's meter wavers by 0.0025 kg/s from one five minutes to the next. That is below the 0.0045 of the rule, so level 4 would have needed judgment 5 too.

## Told, as the rule promised

| | Less gas | More gas | Less solvent |
|---|---|---|---|
| The uptake: FORL's miss, and the best guess | 103.0; the gas 101.5 | 52.1; the gas 57.0 | 78.4; one tank 76.1 |
| FORL's mean of the product less the record's, kg/s | −0.0106 | +0.0129 | −0.0040 |
| The product, with an exchanger that ignores the flow | 81.4 | 57.3 | 28.7 |

In the four blind settings the guesses miss by 1.47 (the same heat for each kilogram), 23.43 (the same share taken) and 25.02 (as in case 1).

## Seen afterwards, and changing no verdict

- **How far and when.** The product: with less gas FORL moves as far as the plant (0.97 times) and 34 minutes too early, with more gas 1.37 times as far and 6 minutes late. Moved by its 34 minutes the forecast with less gas would be 1.39 times as strong.
- **The eleven invented plants against the real one** (`nearest.txt`). None follows it through both gas tests. With half as much solvent again FORL would miss by 64.9 and 93.5, with half of it by 97.2 and 31.8. The other nine miss by 68.5 or more with less gas and by 43.4 or more with more gas.
- **The plant was not at rest when the records began.** In the first five minutes it drove out 0.025 kg/s more than it took up in the test with less gas and 0.035 less in the one with more. FORL begins at rest.
- **The example's 103.5 minutes are no forecast for the test.** It starts from case 1, where the gas brings more CO₂ than the reboiler's heat can drive out. In the test FORL has half of the way behind it after 27 minutes and the plant after 69.

## The order in which things happened

| UTC, 27 December 2026 | |
|---|---|
| 17:01 | What may be opened is written down: sizes, what the plant sets, and case 1 alone |
| 17:32 | Case 1's results are opened, to set the exchanger |
| 17:40 | The exchanger's conductance is made to grow with the flow, by a measured law of plate exchangers |
| 17:42 | The forecasts for cases 2 to 10 are written down. Then a program prints a sentence with the capture in cases 6 to 10. The model is frozen |
| 17:49 | An error of reading in the third test's settings is found and mended. Its figure stands twice on the page |
| 18:17 | The review of another session: a stronger guess, a condition for the third test, four blind settings judged on their own |
| 20:27:09 | The rule is stamped, with the digests of its programs |
| 20:27:36 | The forecast is stamped |
| 20:27:49 | The plant's product and uptake are read |
| 20:28:09 | Judged |

## What this does not show

- **Why the plant answers more slowly than FORL.** No single change that was tried explains both gas tests.
- **That FORL is right about a plant with less solvent.** The product moves by 0.012 kg/s there, nearly all of it with the reboiler's heat.
- **Anything about the refinery's own amine units.** They use another amine, take out hydrogen sulfide, and stand still.
- **The temperatures along the columns.** The paper has them. They were not compared.
- **One plant is one plant,** and these three tests are now spent as blind judges.

## Said openly

- **The expectation** in the forecast was level 2. Judgments 1, 2, 4 and 6 were expected to fail or to stand on the edge, as they did. Judgment 5 was expected to fail and the meter to be too restless for it. Both were wrong.
- **Not blind:** the capture in cases 6 to 10, that the product answers after a two-digit number of minutes, and that it settles after some hours.
- **The law of MEA** gives about a fifth less pressure than was measured near 120 °C. Laws with five and six constants failed conditions written down before.
- **The plant contradicts itself.** In case 1 the solvent carries about 0.73 kg/s between the two printed loadings, and the meter reads 0.95.
- **`figures.tsv` is not the stamped file any more.** The nine products of cases 2 to 10 were entered after the judgment, and rows of RC-33.89 stand in it too. The settings that the judge reads are the same, and it gives the same verdicts.
- **A sentence in the draft of the documents was wrong.** It said that the plant contradicts the example's 103.5 minutes. The two start from different settings. It was mended before the commit.
