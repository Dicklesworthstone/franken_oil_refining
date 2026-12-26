# RC-33.78: what FORL says about fans in Almería, in NETL's power plants and in Taranto, written before their powers are read

Rule: `desc.md`, sha256 `17ef5a2be669f913802ec7ad1a0e4c2ef19e6406e2d0f2c77907157095acf0fb`, stamped at 02:48:51 UTC (DigiCert) and 02:48:52 UTC (FreeTSA) on 26 December 2026.
Script: `forecast79.py`, sha256 `b12a4e5ffd227fbd28ea3fb137bb25e7be18f37b53d06220176e724a149c1782`. Its table: `forecast79.tsv`, sha256 `1d58f0639d853ac47d1c83dcf6ad1256943bfaa5de354e54892cbf52a2789994`.
It uses, as they stand in the drafts of RC-33.76 and RC-33.77: `cooling_tower_reference.py` `8e68dbfd7497f61d…`, `air_cooler_reference.py` `9651988112a00fbb…`, `pumps_reference.py` `1e8f25658cae3f71…`, `figures.tsv` `a8653532c00e3e07…`.

## Rating points
- Tower with all of its fan's air: 1825 W at the shaft at full speed, motor 86.0%.
- Dry cooler: 14591 W at the shaft at full speed, motor 92.1%.

## Almería, 23 states, kW from the wires
| State | tower's fan, % of full speed | dry cooler's fan, % | tower's fan | both fans (`Ce_cc`) | rival |
|---|---|---|---|---|---|
| 1 | 22.5 | 32.0 | 0.024 | 0.542 | 10.83 |
| 2 | 23.8 | 30.6 | 0.029 | 0.484 | 12.82 |
| 3 | 39.8 | 0.0 | 0.133 | 0.133 | 2.22 |
| 4 | 50.8 | 0.0 | 0.279 | 0.279 | 2.75 |
| 5 | 66.4 | 100.0 | 0.623 | 16.468 | 10.11 |
| 6 | 81.7 | 100.0 | 1.158 | 17.004 | 10.09 |
| 7 | 39.8 | 0.0 | 0.134 | 0.134 | 2.13 |
| 8 | 86.9 | 100.0 | 1.393 | 17.239 | 6.44 |
| 9 | 0.0 | 30.0 | 0.000 | 0.428 | 17.30 |
| 10 | 24.7 | 59.5 | 0.032 | 3.371 | 17.23 |
| 11 | 22.4 | 11.0 | 0.024 | 0.045 | 6.14 |
| 12 | 30.1 | 34.7 | 0.058 | 0.720 | 11.75 |
| 13 | 30.0 | 100.0 | 0.057 | 15.903 | 8.26 |
| 14 | 43.1 | 78.7 | 0.170 | 7.904 | 10.85 |
| 16 | 28.6 | 20.0 | 0.050 | 0.177 | 8.00 |
| 17 | 43.4 | 0.0 | 0.173 | 0.173 | 2.44 |
| 18 | 21.0 | 14.6 | 0.020 | 0.069 | 8.46 |
| 19 | 37.5 | 21.0 | 0.112 | 0.259 | 8.51 |
| 20 | 38.3 | 25.0 | 0.119 | 0.366 | 8.77 |
| 21 | 21.0 | 11.0 | 0.020 | 0.041 | 4.72 |
| 22 | 21.0 | 26.4 | 0.020 | 0.313 | 11.12 |
| 23 | 21.0 | 0.0 | 0.020 | 0.020 | 2.40 |
| 24 | 21.0 | 11.0 | 0.020 | 0.041 | 6.65 |

- Judgment 2 looks at states 3, 4, 7, 17, 23, where the dry cooler stands still.
- States 5, 6, 8, 13, with the dry cooler at full speed, hold 94 in 100 of the sum of FORL's squared powers. Judgment 1 is therefore mostly a judgment of one number, the dry cooler's fan at full speed.
- A state counts once, and state 15 is left out because it repeats state 7.

## NETL, 21 plants, kW
| Plant | FORL | rival |
|---|---|---|
| B1A | 12169 | 7462 |
| B1B | 14188 | 8700 |
| B4A | 12458 | 7639 |
| B4B | 14566 | 8932 |
| B5A | 13635 | 8361 |
| B5B | 14818 | 9086 |
| B5B-Q | 16074 | 9856 |
| B11B.90 | 29546 | 18118 |
| B11B.95 | 30243 | 18545 |
| B12B.90 | 27558 | 16899 |
| B12B.95 | 28189 | 17285 |
| B31A | 8601 | 5274 |
| B31B.90 | 13245 | 8121 |
| B31B.95 | 13335 | 8177 |
| B32A | 10716 | 6571 |
| B32B.90 | 16891 | 10357 |
| B32B.95 | 17005 | 10427 |
| B11B.99 | 31030 | 19027 |
| B12B.99 | 28904 | 17724 |
| B31B.97 | 13407 | 8221 |
| B32B.97 | 17101 | 10486 |

Settings: the tower's load as printed for each plant, water from 80 to 60 °F, air of 59 °F with a wet bulb of 51.5 °F at sea level. Every fan runs at full speed.

## Taranto, "Acqua torre", kW
- Two pumps of 2,700 m³/h against 35 m: 313.1 each. Fan for 35 million kcal/h, water from 39 to 29 °C, wet bulb 25 °C: 519.7 (rival 539.7).
- **The number that is judged: 1146.**
- Told beside it: 833 with one pump.
- The document contradicts itself. Chapter 9.1 lays the circuit out for 5,400 m³/h, with two pumps running and a third in reserve, and the list of the main design numbers repeats 5,400. The chapter on the pumps lets one run and one wait. The tower's 35 million kcal/h need 3,500 m³/h at 10 °C, and the heat of the Urals case with its own temperature rises needs 2,465. I take the design's flow and the tower's design load, because the rule says "the document's flow".
- I know that "Acqua torre" has three digits. That speaks for one pump, and I do not use it to choose.

## What is decided before anything is opened
- **Judgment 4 fails.** NETL prints four digits, and FORL says five for 20 of 21 plants. If every plant stood at 9,999 kW, FORL's root mean square miss would still be 110 in 100, where 20 are allowed, and the rival's 43.
- **Judgment 5 most likely fails.** A number of three digits is within 15 in 100 of 1146 only from 997 to 999.
- So the law does not carry over to the great towers of designed power plants. FORL's own tower is as great, and its fans will most likely be too high by the same measure. The documents will say so beside the number.
- **Judgment 1 fails.** Before the rule was stamped I had printed rows of Almería's table with every digit covered. The rule says about ten of them, with one or two digits before the decimal point. Matched against the table by their masks alone they are twelve, states 5, 6, 7, 13, 14, 15, 16, 18, 21, 22, 23, 24, and `Ce_cc` has one digit in all of them. FORL says 16.5, 17.0 and 15.9 kW for states 5, 6 and 13. Whatever stands in the other cells, the root mean square miss is at least 41 in 100, where 20 are allowed. I had not noticed this when I wrote the rule.
- Judgments 2 and 3 are open. The rival, too, says ten or more where one digit was seen, in states 5, 6, 14, 22.
- So the new row will stand at level 1, whatever the open judgments say.

## Why the law is likely to be too high everywhere
- The code's number is the least that a new cooler must reach, and it counts the nameplates of the motors. A cooler may be better than the code asks, and a fan may take less than its motor could give. So the law is nearer to an upper limit than to a mean, and I should have seen that before I wrote the rule. It is a guess about the cause until the powers are read.

## Told beside it
- Evaporation by Poppe's equations and by each design's own rule of thumb, in 100 parts of the water: NETL 1.51 and 1.60, Taranto 1.69 and 1.80.
- The middle day of Detroit's 2019 by its mean wet bulb is 27 November: 6.69 °C, from 2.73 to 10.47 °C.
- Taranto's table of heat for the Urals case adds up to 22.91 million kcal/h, and its total says 21.85.
