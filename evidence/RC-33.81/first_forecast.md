# RC-33.81, the first forecast: the steam in the condenser, with nothing set on this plant

Written after the rule's stamps of 16:10:19 and 16:10:20 UTC on 26 December 2026 and before any mark of figures 9 to 13 and 15 to 17 was read. FORL's numbers come from the test `turbine_seasons` of commit `1c2a2a30a307e7616d09bc162b1e707075848a44`, on aarch64.

## What was opened
- The unit has 200 MW. Its condenser was designed for 7,995 kg/s of water at 17 °C and 123 kg/s of steam, which then condenses at 29.56 °C and 0.0414 bar.
- The marks and axes of figure 8, the water's temperature, and of figure 14, the steam's flow.

## Which condenser
That of the 200 MW unit of RC-33.80. Its rated state is 8,000 kg/s at 17 °C with 129 kg/s of steam. The flows are 0.1 and 4.7 in 100 apart where 5 are allowed, and the temperatures are the same. So judgment 1 stands.

## The check of the reading fails at one end, and the reading is right
The rule wants the lowest and the highest mark of each month within 1 °C of the paper's own words, which give January 9 to 14 °C and July 20 to 26. Read were 6.99 and 14.13, and 19.42 and 26.84. January's lowest mark is 2 °C below those words. Seven of its 638 hours are below 9 °C: marks 25, 427, 428, 450, 451, 501 and 502. A second program drew the figure by itself and measured in pixels. It finds the lowest mark at the same place, number 428, and at the same 6.99 °C. So the paper's words leave a few hours out. The rule would have the reading mended, but there is nothing to mend, and no hour is left out.

## The forecast

| Month | Hours | Water, °C | Steam, kg/s | FORL's steam, °C | The design's coefficient, °C |
|---|---|---|---|---|---|
| January | 638 | 7.0 to 14.1, mean 11.76 | 70.4 to 125.9, mean 96.3 | 15.7 to 26.6, mean 22.11 | 15.1 to 26.0, mean 21.59 |
| July | 744 | 19.4 to 26.8, mean 22.93 | 78.5 to 130.1, mean 103.8 | 28.4 to 39.6, mean 33.43 | 28.4 to 39.7, mean 33.53 |

FORL and the design's coefficient are 0.39 K apart as a root mean square over all hours. The design's coefficient carries 36.17 MW for each kelvin of the mean logarithmic difference. All 1,382 books close to 1.2e-11, and no hour was refused.

The forecast is the table of all hours with the SHA-256 `1c8b5628ef3a73a4fa1002f52f1d04d3ed0eb350db50817e8349742ce1c09089`. It is not printed here in full, because the paper reserves all rights in its charts. Every 48th hour:

| Month | Hour | Water, °C | Steam, kg/s | FORL's steam, °C | The design's coefficient, °C |
|---|---|---|---|---|---|
| January | 1 | 11.03 | 87.5 | 20.42 | 19.96 |
| January | 49 | 11.56 | 74.7 | 19.46 | 19.18 |
| January | 97 | 11.70 | 77.7 | 19.94 | 19.64 |
| January | 145 | 11.50 | 116.4 | 24.17 | 23.38 |
| January | 193 | 12.26 | 121.6 | 25.46 | 24.67 |
| January | 241 | 12.77 | 115.9 | 25.28 | 24.60 |
| January | 289 | 12.10 | 79.4 | 20.50 | 20.20 |
| January | 337 | 11.77 | 81.1 | 20.38 | 20.05 |
| January | 385 | 11.56 | 77.5 | 19.78 | 19.47 |
| January | 433 | 11.19 | 85.8 | 20.38 | 19.95 |
| January | 481 | 11.45 | 84.6 | 20.47 | 20.08 |
| January | 529 | 11.82 | 84.7 | 20.83 | 20.46 |
| January | 577 | 11.89 | 120.1 | 24.96 | 24.15 |
| January | 625 | 11.68 | 103.3 | 22.83 | 22.23 |
| July | 1 | 19.95 | 99.4 | 30.13 | 30.10 |
| July | 49 | 22.12 | 88.2 | 30.98 | 31.13 |
| July | 97 | 21.92 | 95.9 | 31.61 | 31.71 |
| July | 145 | 22.84 | 122.4 | 35.36 | 35.34 |
| July | 193 | 24.14 | 97.5 | 33.89 | 34.09 |
| July | 241 | 24.92 | 112.1 | 36.20 | 36.38 |
| July | 289 | 24.39 | 111.6 | 35.65 | 35.79 |
| July | 337 | 25.11 | 90.4 | 34.06 | 34.34 |
| July | 385 | 25.89 | 100.3 | 35.86 | 36.14 |
| July | 433 | 23.05 | 89.2 | 31.97 | 32.17 |
| July | 481 | 21.55 | 93.4 | 30.98 | 31.08 |
| July | 529 | 21.27 | 82.4 | 29.54 | 29.69 |
| July | 577 | 20.97 | 84.6 | 29.49 | 29.61 |
| July | 625 | 20.76 | 85.5 | 29.39 | 29.49 |
| July | 673 | 22.84 | 84.4 | 31.25 | 31.46 |
| July | 721 | 24.25 | 91.0 | 33.31 | 33.55 |

## What is likely
RC-33.80 found FORL's steam 0.7 to 1.4 K too cold at five loads of what is probably this condenser. If that goes on, FORL keeps the 1.5 K of judgment 1. But the judgment also asks FORL to beat the design's coefficient in each month, and the two are only 0.39 K apart. In January FORL's steam is 0.52 K warmer than the coefficient's, in July 0.10 K colder. So if FORL is too cold again, it wins January and loses July, and judgment 1 fails. A July whose pumps bring another flow than the design's 7,995 kg/s would move the steam too, and this forecast doesn't know it.
