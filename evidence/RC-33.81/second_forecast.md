# RC-33.81, the second forecast: July's steam and July's power, set on January

Written after the first forecast's stamps of 16:13:14 UTC on 26 December 2026. FORL's numbers come from the test `turbine_seasons` of commit `cb37e4130326c84a7213f95449c095d22d3feeaf`, on aarch64.

## What was opened
- January's 638 marks of figures 9 to 13, 15 and 16, at 16:13:35 UTC.
- July's marks of figures 9, 13 and 15, by a program alone. It printed one number of them: July's flow of water. The table that FORL reads holds no other number of July but the water's temperature and the steam's flow, which the first forecast had too.
- Figure 17, July's figures 10, 11, 12 and 16, and the paper's section 4 are covered still.

## What January gives

| Number | Value |
|---|---|
| Water through the condenser, January | 6757.6 kg/s |
| Water through the condenser, July | 6904.6 kg/s |
| Steam before the part, pressure for each kg/s of steam | 941.68 Pa |
| Steam before the part, temperature | 167.69 °C |
| Factor for the condenser's bundle | 0.58969 |
| Factor on the turbine's power | 1.10028 |

- Figure 10's drop is the real one: steam × drop gives January's power.
- The design's flow of water is 7,995 kg/s. January's hours give a median 15.5 in 100 below it, and nine of ten hours lie from -4.7 to +7.9 in 100 around that median.
- `IN_SERVICE`, the factor from twelve American condensers, is 0.48385.
- The copies: January's coefficient carries 35.459 MW for each kelvin of the mean logarithmic difference. January's line gives -3.377 MW at no steam and 479.87 kJ for each kilogram. January's efficiency is 0.84580.

## One change of the program after January was opened
The search for the two factors stopped at its first try with real numbers. It begins with a bundle factor of 0.05, and so weak a condenser can't take January's steam even at 100 °C. The law refuses that, and the search took the refusal for a failure. Now it takes it for what it says: the factor is too small. No law, no limit and no setting changed, and the invented plant of the rule's trial gives the same numbers as before.

## How January itself comes out
All misses are root mean squares over January's 638 hours. The first row was foretold with nothing set. The others are set on January's means, so they show scatter and are no forecast.

| | FORL | Copy |
|---|---|---|
| Steam, nothing set | 0.88 K | 1.21 K (the design's coefficient) |
| Steam, set on January | 0.70 K | 0.70 K (January's coefficient) |
| Power, set on January | 4.52 in 100 | 1.74 (line), 1.49 (efficiency) |

## The forecast

| Month, means | Water, °C | Steam, kg/s | FORL's steam, °C | January's coefficient, °C | Water that leaves, °C | FORL's power, MW | January's line, MW | January's efficiency, MW |
|---|---|---|---|---|---|---|---|---|
| January | 11.76 | 96.3 | 22.58 | 22.58 | 19.49 | 42.85 | 42.85 | 42.85 |
| July | 22.93 | 103.8 | 33.82 | 34.48 | 31.10 | 41.24 | 46.45 | 39.88 |

FORL's July runs over 28.9 to 39.9 °C and 28.4 to 56.4 MW. All 1,382 books close to 8.2e-12, and no hour was refused. In July 16 hours have more steam than any of January's, and none has less.

**What the warm water costs, by FORL:** 6.055 MW as July's mean, or 12.8 in 100 of the power that the same steam would give with January's water. January's efficiency says 7.419 MW and January's line says nothing.

FORL and January's coefficient are 0.66 K apart over July, FORL's steam colder by 0.66 K on average. FORL's power is 12.1 in 100 from the line and 4.1 from the efficiency.

The forecast is the table of all hours with the SHA-256 `658419057735a4248f06bafefaa69f890aec3ae697921fd91c93b9daa28ec10c`. It is not printed here in full, because the paper reserves all rights in its charts. Every 48th hour of July:

| Hour | Water, °C | Steam, kg/s | FORL's steam, °C | January's coefficient, °C | FORL's power, MW | January's line, MW | January's efficiency, MW |
|---|---|---|---|---|---|---|---|
| 1 | 19.95 | 99.4 | 30.52 | 31.03 | 40.58 | 44.32 | 39.72 |
| 49 | 22.12 | 88.2 | 31.47 | 32.06 | 33.57 | 38.96 | 33.51 |
| 97 | 21.92 | 95.9 | 32.05 | 32.65 | 37.73 | 42.66 | 37.03 |
| 145 | 22.84 | 122.4 | 35.62 | 36.30 | 50.93 | 55.36 | 48.09 |
| 193 | 24.14 | 97.5 | 34.34 | 35.04 | 37.45 | 43.40 | 36.44 |
| 241 | 24.92 | 112.1 | 36.57 | 37.35 | 44.38 | 50.43 | 42.25 |
| 289 | 24.39 | 111.6 | 36.01 | 36.76 | 44.45 | 50.18 | 42.37 |
| 337 | 25.11 | 90.4 | 34.56 | 35.28 | 33.42 | 40.00 | 32.87 |
| 385 | 25.89 | 100.3 | 36.32 | 37.10 | 37.98 | 44.75 | 36.62 |
| 433 | 23.05 | 89.2 | 32.47 | 33.10 | 33.72 | 39.45 | 33.47 |
| 481 | 21.55 | 93.4 | 31.44 | 32.01 | 36.55 | 41.42 | 36.10 |
| 529 | 21.27 | 82.4 | 30.06 | 30.61 | 30.85 | 36.18 | 31.38 |
| 577 | 20.97 | 84.6 | 30.00 | 30.53 | 32.13 | 37.23 | 32.51 |
| 625 | 20.76 | 85.5 | 29.89 | 30.41 | 32.70 | 37.66 | 33.01 |
| 673 | 22.84 | 84.4 | 31.77 | 32.38 | 31.26 | 37.11 | 31.44 |
| 721 | 24.25 | 91.0 | 33.80 | 34.49 | 34.12 | 40.31 | 33.60 |

## What is likely
- **Judgment 1** is known for January and holds there: 0.88 K where 1.5 were allowed, and the design's coefficient misses by 1.21 K. The first forecast says how July may still lose it.
- **Judgments 2 and 3.** Around January's own hours FORL and January's coefficient scatter alike. In July they are 0.66 K apart, so one of the two will win clearly. July may miss by 0.8 K, and January's scatter alone is 0.70 K.
- **Judgments 4 and 5 will probably fail.** FORL's power bends too much with the steam. In the third of January's hours with the least steam it is 5.0 in 100 too low, in the third with the most 4.6 in 100 too high. That makes 4.52 in 100 over January, where July may miss by 3, and January's efficiency scatters by only 1.49.
- **Judgment 6** asks for a mean over the month, in which that bend mostly cancels. It is open.
