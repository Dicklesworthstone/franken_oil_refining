# RC-33.79: the water that two great towers at Opole lost, written before a measured loss or cooled water is read

Rule: `desc.md`, sha256 `fd172c381aeafc8724a087f5b9c234494899de60f19a47783dd57e311d10b5e6`, stamped at 05:36:06 UTC (DigiCert) and 05:36:06 UTC (FreeTSA) on 26 December 2026.
Opened after that stamp, and only these: the lines of the paper that the rule names, the air's temperature and the power of the twelve classes (`opened.log`). While checking the opened formulas in the page's picture I also saw the paper's formula (11), a coefficient with the exponent 0.33. The rule does not name it. It holds no measured value and is not used.
Script: `forecast80.py`, sha256 `40526180e11cc376a7c19ef938c44f67413c0045e84cc5f3727102bb54fca88c`, with `great80.py` `f32c559c3d1f90ec280a37aa1db3eb53d4adb83f85b101fe67755381cab0b725`.
Settings: `settings80.tsv`, sha256 `b453ca076466447edef83225a88f051b64bdc094ad4be3d7cf53f208161e9c21`; classes: `classes80.tsv`, sha256 `5ec5e656ec8a08a16bd3e7a0626d56e64ca5f2a297d43a8a5044adc0835d8485`. Its table: `forecast80.tsv`, sha256 `d2c5d3f8c07642b1504f478f2279a908e727e8b3fbe3b372ed86dc92f3cd5678`.
The program that will judge: `judge80.py`, sha256 `e6512100f993278b97259046a29511b97b8ab6a4180d6f897d97f0fb0f3ed687`.

## The tower, set on the designers' formula
- The formula as printed: never colder than the wet bulb True, warmer with the air in every step True; 14.81 to 39.34 C, least above the wet bulb +8.90 K.
- The formula as mended: never colder than the wet bulb True, warmer with the air in every step True; 12.81 to 33.52 C, least above the wet bulb +4.26 K.
- Set on it as printed: area 6233.7 m2, number 5.31150, misses the formula by 2.104 K, at most 3.663 K; one spread moves the area by 7.0 and the number by 83.1 in 100, linked -0.934.
- Set on it as mended: area 8652.6 m2, number 4.37971, misses the formula by 0.224 K, at most 0.435 K; one spread moves the area by 1.3 and the number by 7.7 in 100, linked -0.968.
- **Reading taken: mended.**
- With it: water 89000 t/h, pressure 99381 Pa, height 131.2 m, resistance 82.69.

## The solver was mended twice before this forecast
- Both mends came after the settings were opened and before any measured loss or cooled water was read. No law, no setting and no rule of the choice was changed for them, only how the equations are solved.
- 05:46 UTC: in one state of the designers' grid (30 °C, 70 in 100, cooling by 4 K) Newton's steps ran away, the program called the whole tower impossible, and the fit stopped beside such a point. That run had said for the formula as printed: 8,170.8 m2, number 1.78722, 2.197 K. Now only steps that make the misses smaller are taken, and a fit starts from its last solution.
- 05:51 UTC: from a start 12 K above the wet bulb two humid states at 30 °C got stuck. A stuck state now begins again three times nearer. The run between the two mends had found the same tower for the formula as mended as the one below.
- A test of 30 towers from 2,000 to 32,000 m2 with both readings: from 4,000 to 16,000 m2 most settle and all of 8,000 and 16,000 do. No tower of 2,000 m2 settles in every state, and neither do the towers of 4,000 m2 with a number up to 1.5 and one of 32,000 m2 with 7.4. The fit counts such a tower as a miss of 50 K. A better tower there could be overlooked. The one taken misses the formula by a few tenths of a kelvin.
- A dry run on an invented tower of 7,000 m2 and 1.45 found 6,976.7 m2 and 1.45909.

## The twelve classes
| Air, °C | Power, MW | Class of wind | **Lost water, t/h** | t/MWh | **Cooled water, °C** | Warmed water, °C | Authors' balance with FORL's water, t/h | Designers' formula, °C | Heat, MW | Cooling, K |
|---|---|---|---|---|---|---|---|---|---|---|
| 7.006 | 909.304 | 1 | **969.1** | 1.0658 | **15.23** | 19.95 | 941.4 | 15.22 | 976.6 | 4.72 |
| 7.072 | 1054.557 | 2 | **1105.1** | 1.0479 | **15.74** | 21.08 | 1067.2 | 15.60 | 1104.1 | 5.34 |
| 6.896 | 1090.670 | 3 | **1135.3** | 1.0409 | **15.73** | 21.22 | 1094.1 | 15.56 | 1135.4 | 5.49 |
| 7.035 | 1141.913 | 4 | **1185.5** | 1.0382 | **15.96** | 21.67 | 1141.0 | 15.76 | 1180.0 | 5.71 |
| 14.816 | 910.027 | 1 | **1097.8** | 1.2063 | **20.63** | 25.38 | 1092.0 | 20.61 | 981.8 | 4.75 |
| 15.015 | 1244.289 | 2 | **1435.1** | 1.1534 | **21.46** | 27.62 | 1416.0 | 21.34 | 1273.8 | 6.16 |
| 15.211 | 1235.232 | 3 | **1429.7** | 1.1575 | **21.58** | 27.70 | 1411.7 | 21.45 | 1266.2 | 6.12 |
| 14.928 | 1170.516 | 4 | **1360.0** | 1.1619 | **21.27** | 27.12 | 1344.0 | 21.16 | 1210.1 | 5.85 |
| 22.039 | 1076.775 | 1 | **1382.8** | 1.2842 | **25.92** | 31.40 | 1389.6 | 25.92 | 1133.2 | 5.48 |
| 21.931 | 1171.848 | 2 | **1481.6** | 1.2644 | **25.97** | 31.85 | 1486.2 | 25.97 | 1216.1 | 5.88 |
| 21.889 | 1282.604 | 3 | **1597.4** | 1.2455 | **26.07** | 32.41 | 1599.3 | 26.07 | 1311.9 | 6.34 |
| 21.800 | 1317.031 | 4 | **1632.0** | 1.2391 | **26.04** | 32.53 | 1632.6 | 26.05 | 1341.4 | 6.49 |

- Judged are the numbers of `forecast80.tsv`. Class of wind 1 is the calmest. FORL knows no wind, so classes differ only by air and power.
- Judgment 3: the loss for each unit of power in the warm calm class is 1.2049 times that of the cold calm class.
- Classes whose cooling lies outside of the designers' printed range of 4 to 11 K: 0.

## Told beside it
- Induced draft's drift: loss moves by +2.09 to +3.51 in 100, water by +0.00 to +0.00 K.
- The quoted drift: loss moves by +16.26 to +27.39 in 100, water by +0.00 to +0.00 K.
- No drift: loss moves by -0.16 to -0.10 in 100, water by +0.00 to +0.00 K.
- Air at the low end of its band: loss moves by -1.77 to -1.07 in 100, water by -0.69 to -0.66 K.
- Air at the high end: loss moves by +1.06 to +1.74 in 100, water by +0.66 to +0.69 K.
- Humidity low: loss moves by +0.40 to +0.77 in 100, water by -0.33 to -0.18 K.
- Humidity high: loss moves by -0.75 to -0.27 in 100, water by +0.18 to +0.33 K.
- 40 and 60 in 100 of the power: loss moves by -0.12 to +0.04 in 100.
- One end of what area and number can move together (8767 m2, 4.0543): loss -0.08 to +0.02 in 100, water -0.04 to -0.00 K.
- One end of what area and number can move together (8540 m2, 4.7312): loss -0.02 to +0.08 in 100, water +0.02 to +0.06 K.
- Kilograms a second in the resistance: loss -0.00 to +0.00 in 100, water -0.00 to -0.00 K.

## Known before
- Digits seen through the covers: the loss has three digits before the point in three cold classes and one mild one, and four in the others. The forecast was not changed after a look at them.
- Seen at 05:41 UTC, after the rule's stamp and before the forecast's: the covered abstract prints by how much wind raises the loss for each unit of power, in 100, and each of the three numbers has two digits before the point. So the windiest class loses at least 10 in 100 more than the calmest at every temperature. The rule only says that wind raises the loss. FORL has no wind. If it is right in calm air, it comes out too low by at least 9 in 100 in the windiest classes. Nothing in the forecast was changed for it.
- FORL's own losses have another number of digits than the covers show in 3 of the twelve classes: 7.072 °C at 1054.557 MW (1105.1), 6.896 °C at 1090.670 MW (1135.3), 14.816 °C at 910.027 MW (1097.8).
- **What those digits decide already.** FORL is too high by at least 10.5 in 100 at 7.072 °C and 1054.557 MW, 13.5 in 100 at 6.896 °C and 1090.670 MW, 9.8 in 100 at 14.816 °C and 910.027 MW. So FORL says too much there and not, as wind would have it, too little. The sentence above on the windiest classes starts from a FORL that is right in calm air, and these digits speak against that.
- For judgment 1 the class at 14.816 °C alone makes at least 5.6 of the 10 in 100. The windier cold class at 1090.670 MW loses less than 0.9169 t/MWh. If the calm cold class loses no more for each megawatt-hour than that one, FORL is at least 16.2 in 100 too high there too, and judgment 1 comes to at least 10.9. **So judgment 1 will probably fail, and FORL's tower would then stand at level 1.** Judgment 2 comes to at least 5.7 of its 15 and is open.
- The forecast stays as the rule makes it. A change after a look at digits would be a fit to the answer.
