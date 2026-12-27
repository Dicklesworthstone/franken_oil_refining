# RC-33.84 · Forecast of the twelve blends
Written after the rule was stamped (sha256 `db2d870bb469796a4613ac118ce4d75343e8653a08d3ae10217de2e06c0424c3`) and the settings were opened, and before any measured, estimated or subtracted number of a blend was read. What was opened when stands in the log.

## What was foretold
The full table, with both guesses and the same rule on the columns as printed, is `forecast.tsv`, sha256 `394f2d482b8a628497d5b46160be442bed6786666c4a7a59ccb16fef4745b823`. The program is the one that the rule names, sha256 `b3fd230742956bc373c898a967e26f38ca8fa88b3e7f6fffd54bc6de739880e7`. FORL's own library gives the same numbers (test `crude_blends` of forl-assay).

| Blend, share of the first in 100 | Density, g/cm³ | IBP–100 °C | 100–180 | 180–240 | 240–360 | 360–540 | > 540 °C |
|---|---|---|---|---|---|---|---|
| sirtica-iranian-1-33 | 0.8573 | 10.35 | 13.86 | 9.74 | 19.84 | 24.20 | 22.02 |
| sirtica-iranian-1-50 | 0.8472 | 11.45 | 14.71 | 9.95 | 20.26 | 23.56 | 20.06 |
| sirtica-iranian-1-67 | 0.8374 | 12.56 | 15.55 | 10.17 | 20.68 | 22.93 | 18.10 |
| urals-arab-medium-33 | 0.8740 | 8.80 | 11.00 | 8.60 | 19.89 | 27.70 | 24.01 |
| urals-arab-medium-50 | 0.8739 | 8.65 | 11.00 | 8.40 | 20.50 | 27.85 | 23.60 |
| urals-arab-medium-67 | 0.8738 | 8.50 | 11.00 | 8.20 | 21.11 | 28.00 | 23.19 |
| urals-iranian-2-33 | 0.8653 | 9.74 | 11.27 | 8.34 | 20.09 | 25.29 | 25.28 |
| urals-iranian-2-50 | 0.8665 | 9.35 | 11.20 | 8.20 | 20.65 | 26.05 | 24.55 |
| urals-iranian-2-67 | 0.8677 | 8.96 | 11.13 | 8.06 | 21.21 | 26.82 | 23.82 |
| siberian-light-basrah-heavy-50 | 0.8768 | 8.64 | 9.96 | 8.84 | 20.72 | 25.97 | 25.87 |
| mixture-residue-50 | 0.9090 | 4.33 | 5.54 | 3.98 | 16.92 | 35.60 | 33.63 |
| mixture-residue-75 | 0.8883 | 6.50 | 8.31 | 5.97 | 19.28 | 31.50 | 28.45 |

Yields in wt% of the blend, six cuts scaled to 100. Densities at the temperature of the blend's own table, 15 °C for the first six blends and 20 °C for the others. In the two blends with residue the number behind the name is the share of the mixed crude.

## What the settings say
- All five tables are cut at the same temperatures as the first one. No blend drops out, no component lacks a density, so 72 yields and 12 densities are foretold.
- The printed cuts of the components add up to 99.9 (iranian-1), 100.0 (iranian-2), 100.0 (sirtica), 100.0 (urals), 100.0 (arab-medium), 98.9 (siberian-light), 99.0 (basrah-heavy), 100.0 (residue). Those that miss 100 were scaled.
- Four of the ten blends of two crudes are half and half.
- How far the two guesses lie from this forecast:
  - apart larger part, density: 0.019865, needed 0.001500: can be told from the rule
  - apart larger part, yield: 2.753140, needed 0.675000: can be told from the rule
  - apart equal parts, density: 0.006229, needed 0.001500: can be told from the rule
  - apart equal parts, yield: 0.894831, needed 0.675000: can be told from the rule

## What I expect
The signs of the misses and the words "much bigger than the repeatability" were seen, so this is no blind bet. I expect judgment 1 to fail or to hold by little, judgments 2 and 4 to hold, and equal parts to be the harder of the two guesses in judgment 3, because the yields of Urals, Arab Medium and Iranian-2 are close to each other.
