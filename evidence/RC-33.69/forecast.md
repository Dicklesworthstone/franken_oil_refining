# Forecast for the gas plant of Bío Bío (RC-33.69)

Written after the rows that design 8 of the stamped rule names were opened (from 06:51:56 UTC on 25 December 2026; what was shown stands in the log of `uncover.py`), and before any other digit of the results was seen.

## 1. Design, temperatures, °C

| Place | FORL | Rival without a column |
| --- | ---: | ---: |
| first absorber, gas | 46.21 | 37.8 |
| first absorber, bottoms | 46.75 | 37.9 |
| into the first side cooler | 46.21 | 37.8 |
| into the second side cooler | 43.84 | 37.8 |
| second absorber, gas | 43.55 | 32.2 |
| second absorber, oil | 54.12 | 37.8 |
| stripper, gas | 59.80 | 55.7 |

## 2. Design, the recycles as parts of what the fresh feeds bring

| Stream | Group | FORL | Rival with one stage for each column | FORL, kmol/h |
| --- | --- | ---: | ---: | ---: |
| first absorber's bottoms | C2 | 0.5323 | 0.3218 | 79.63 |
| first absorber's bottoms | C3 | 0.7099 | 0.4495 | 207.10 |
| first absorber's bottoms | C4 | 0.3042 | 0.3024 | 102.78 |
| first absorber's bottoms | H2S | 1.0084 | 0.4388 | 42.04 |
| stripper's gas | C2 | 1.1423 | 2.0811 | 170.86 |
| stripper's gas | C3 | 0.7722 | 4.1603 | 225.28 |
| stripper's gas | C4 | 0.2455 | 3.4434 | 82.95 |
| stripper's gas | H2S | 1.8420 | 3.0154 | 76.79 |

## 3. The day, fuel gas (dry)

| Quantity | FORL | Sharp cut |
| --- | ---: | ---: |
| flow, kmol/h | 340.49 | |
| propylene, mol% | 1.942 | 0 |
| propane, mol% | 0.636 | 0 |
| C4, mol% | 2.098 | 0 |

The other rival, a copy of the design, needs the design's fuel gas, which is still covered.

## 4. The day, temperatures, °C

| Place | FORL |
| --- | ---: |
| gas between the absorbers | 42.19 |
| fuel gas | 51.69 |
| oil that leaves the second absorber | 47.47 |
| stripper, gas | 59.72 |

The rival, a copy of the design's four, is still covered.

## Told

| Quantity | Design | Printed | Day |
| --- | ---: | ---: | ---: |
| drum's gas, kmol/h | 893.09 | 895.4 | 680.16 |
| gas between the absorbers, kmol/h | 497.51 | 521.8 | 348.48 |
| fuel gas, kmol/h | 443.40 | 459.8 | 340.49 |
| drum's liquid, kmol/h | 2041.06 |  | 1897.30 |
| first absorber's bottoms, kmol/h | 1025.99 |  | 977.15 |
| stripper's gas, kmol/h | 628.91 |  | 430.35 |
| stripper's bottoms, kmol/h | 1412.14 |  | 1466.95 |
| wash of the first absorber, kmol/h | 630.42 | 630.9 | 645.47 |
| oil of the second, kmol/h | 132.54 | 132.8 | 8.71 |
| first side cooler, kJ/h | 1,895,050 | 879,228 | 1,328,824 |
| second side cooler, kJ/h | 1,709,762 | 753,624 | 1,230,063 |
| stripper's preheater, kJ/h | 6,746,402 | 3,220,151 | 5,890,493 |
| stripper's reboiler, kJ/h | 19,902,103 | 19,329,390 | 15,509,256 |
| C5 and heavier in the fuel gas, mol% | 0.25 |  | 1.46 |

Printed flows hold the water that FORL leaves out.

| Variant, design | seven temperatures as in 1 | recycles as in 2 |
| --- | --- | --- |
| first wash 10% smaller | 47.5, 46.8, 47.5, 45.0, 45.1, 55.7, 60.5 | 0.463, 0.728, 0.301, 0.956, 1.056, 0.908, 0.277, 2.019 |
| first wash 10% larger | 45.1, 46.7, 45.1, 42.4, 42.3, 52.8, 59.3 | 0.610, 0.682, 0.308, 0.996, 1.233, 0.670, 0.221, 1.511 |
| second wash 10% smaller | 46.2, 46.8, 46.2, 43.8, 44.5, 54.7, 59.8 | 0.532, 0.710, 0.304, 1.008, 1.142, 0.772, 0.246, 1.842 |
| second wash 10% larger | 46.2, 46.8, 46.2, 43.8, 42.8, 53.5, 59.8 | 0.532, 0.710, 0.304, 1.008, 1.142, 0.772, 0.246, 1.842 |
| reboiler 5 K cooler | 44.8, 46.6, 44.8, 42.4, 41.8, 52.3, 58.8 | 0.533, 0.617, 0.291, 0.732, 1.035, 0.520, 0.183, 0.928 |
| reboiler 5 K warmer | 49.8, 48.0, 49.8, 48.1, 47.3, 58.1, 61.8 | 0.473, 1.180, 0.324, 1.029, 1.183, 2.409, 0.481, 2.467 |
| efficiencies at their low ends | 46.5, 46.1, 46.5, 43.7, 43.8, 54.4, 59.8 | 0.547, 0.688, 0.304, 1.016, 1.145, 0.754, 0.243, 1.791 |
| efficiencies at their high ends | 46.1, 46.6, 46.1, 44.4, 43.5, 54.0, 59.7 | 0.534, 0.718, 0.305, 1.020, 1.144, 0.775, 0.246, 1.871 |
| all printed interaction coefficients | 46.3, 46.7, 46.3, 43.9, 43.6, 54.2, 59.8 | 0.528, 0.716, 0.303, 1.011, 1.136, 0.781, 0.245, 1.850 |
| one stage for each column | 55.5, 55.5, -, -, 58.1, 58.1, - | 0.322, 0.450, 0.302, 0.439, 2.081, 4.160, 3.443, 3.015 |

| Variant, day | fuel gas, kmol/h | propylene, propane, C4, mol% | four temperatures as in 4 |
| --- | ---: | --- | --- |
| first wash 10% smaller | 351.5 | 2.66, 0.76, 2.13 | 43.0, 52.5, 48.3, 60.2 |
| first wash 10% larger | 330.8 | 1.62, 0.59, 2.08 | 41.7, 51.2, 47.0, 59.5 |
| second wash 10% smaller | 340.9 | 1.94, 0.64, 2.11 | 42.2, 51.5, 47.2, 59.7 |
| second wash 10% larger | 340.1 | 1.94, 0.64, 2.09 | 42.2, 51.8, 47.8, 59.7 |
| second wash of the day by the text's 0,05 | 337.4 | 1.92, 0.63, 1.99 | 42.2, 51.7, 50.0, 59.7 |
| reboiler 5 K cooler | 324.6 | 1.94, 0.63, 2.07 | 41.6, 51.2, 46.9, 59.1 |
| reboiler 5 K warmer | 352.8 | 1.96, 0.64, 2.13 | 42.9, 52.3, 48.1, 61.2 |
| efficiencies at their low ends | 341.8 | 2.43, 0.75, 2.12 | 42.6, 52.1, 47.9, 59.7 |
| efficiencies at their high ends | 339.7 | 1.76, 0.60, 2.09 | 42.0, 51.5, 47.3, 59.7 |
| all printed interaction coefficients | 340.5 | 1.95, 0.64, 2.10 | 42.2, 51.7, 47.5, 59.8 |
| one stage for each column | 435.4 | 15.86, 5.92, 5.40 | 54.8, 60.2, 60.2, - |

## Choices that the rule left open, made before the answers were opened

- **Stages.** First absorber 20 and 14 in both places, stripper 36 in both: real trays. 34 × 0.25 = 8.5, taken as 9. 36 × 0.45 = 16.2, taken as 16, and the reboiler. Second absorber: 4 in the design, 12 in the annex, so 4 ideal stages.
- **Side coolers.** Behind trays 2 and 20 of 34. That is 0.5 and 5.3 of 9 stages: they stand behind the first and the fifth.
- **Pressures** are read as absolute. The design's gas at the compressor (1,078.68 kmol/h, 13,989 m³/h, 37.64 °C, 1.99 kg/cm²) fits the gas law only that way.
- **The feeds of the design** are the streams in the thesis's list of what enters the drum. One more table column, "LPG de RCP" (176.37 kmol/h, at 24.23 kg/cm²), is not in that list and not among the day's feeds, so it is left out. The list and the annex give the two off gases each other's flow (51.82 and 53.63 kmol/h); the annex's are used with the annex's compositions.
- **"C6+" of the two washes** keeps its printed moles. FORL's cuts make the gasoline 93.4 kg/kmol where 85.99 is printed, and the oil 178.9 where its printed flows give 199.6. The table prints 28,11 for the oil's molar mass, which its own flows contradict.
- **The oil's boiling curve** begins at 178.5 °C, so all of it is cut on both occasions, and its lighter shares are the design's.
- **The ratio of liquid to vapor.** To settle the author's meaning three more printed flows were opened: drum's gas 895.4, gas between the absorbers 521.8, fuel gas 459.8 kmol/h. 630.9 / 895.4 = 0.705 and 132.85 / 521.8 = 0.255 fit the printed 0.7 and 0.25: the wash for each mole of gas that enters. None of these flows is judged.
- **The day's ratios** are read off the figure, as the rule asks when it has more digits: 0.949 and 0.025. Only the place across was measured, not the height. The text says "around 1" and 0.05. For the second absorber text and figure contradict each other by a factor of two. The other one is a variant.
- **Gasoline that goes past the first absorber (design 9 applies).** The two debutanizers' gasolines without their C4 are 608.9 kmol/h. Wash and feeds already bring 85.1 more than that. So the setting cannot be met, and the nearest value takes its place: nothing goes past. The day's numbers do not close, or the ratio of 0.949 is too high for them.
- **The rival with one stage** has a flash at 107 °C for a stripper and no side coolers.

## What I expect

- **Judgment 1 will probably fail.** The printed heats of the side coolers are 0.46 and 0.44 of FORL's. With them the liquid would come to the coolers at about 38.7 and 37.3 °C, and FORL has 46.2 and 43.8.
- **Judgment 3 will probably fail too.** The text says that the day's fuel gas holds more C3 and more C4 than designed. FORL foretells less C3 for the day than for the design (2.58 against 4.45 mol%), because the wash is larger for each mole of gas, and more C4 (2.10 against 1.13).
- For judgments 2 and 4 I have no expectation. The words of the text do not touch them.
