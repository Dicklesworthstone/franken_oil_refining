# RC-33.38: a second refinery's carbon dioxide, heat and chimneys, foretold from its fuels

One of three judged numbers holds, so the level stays at 1. From the tonnes of five fuels FORL foretold the carbon dioxide of the refinery of San Martino di Trecate for 2009 to 2011 within 1.25% (root mean square), where 5% was allowed and official factors miss by 2.73%. The heat at full capacity misses by 15.0% where 5% was allowed, the gas in 13 groups of chimneys by 60.5% where 10% was allowed. Both forecasts were posted on the bead before their answers were opened. In several places the study contradicts itself.

Tested on 2026-12-23 on x86-64 Linux, on a clean clone of commit `a4a7d69772bcebeaab98c514837e19713039940a`. The whole workspace passed on commit `477efa1`, whose files are the same except for the bead export (2,945 tests, 0 failed). It was not run on aarch64. The tests pass when the numbers are those that the documents state, so a green test here means that heat and chimneys still fail by as much.

| Criterion | State | Where it is shown |
|---|---|---|
| The rule stands on the bead before any number of the three documents is opened, and each forecast before its answers | Met: rule 20:39:03 UTC, first inputs opened 20:41:06, first forecast 20:49:45, how the heat is compared 20:51:02, further inputs 20:51:25, second forecast 20:54:25, answers 20:54:58, all on 2026-12-23. SHA-256 `efda897736909376913de3f2dc189089f9cbdc924e0feb5c8538d2d7660edb1d` and `0de50a9226243a62c2e7cf79efd025feac420dc793f0022515f80f666565fb5b` | The bead and its comments. `digest.txt`: the files in the repository still have them |
| Every number taken from the documents is a row in `figures.tsv` with its page, and the check finds each one again in the text | Met | `check_figures.txt` |
| The test calculates both posted forecasts again and holds the score fast, with the rivals and the variants | Met | `test_plant_second_fires.txt` |
| A second calculation in Python, which shares no code with FORL, gives the same numbers | Met: 120 numbers, largest difference 3.4e-6 | `test_plant_second_fires.txt`, `e2e_rc_33_second_fires.txt` |
| The end-to-end script passes from a clean clone and writes one JSON line per number | Met: 17 judged numbers and 20 results | `e2e_rc_33_second_fires.txt`, `log.jsonl` |
| `docs/twin.md` states the result against the rule, and the level follows the rule | Met: level 1 as before | `docs/twin.md`, "The same question at a second refinery" |

## Numbers

| | The study | Forecast | Miss, % | Official factors, % |
|---|---|---|---|---|
| Carbon dioxide 2009, t | 1,157,246 | 1,149,389 | -0.7 | -2.5 |
| 2010 | 1,142,254 | 1,118,906 | -2.0 | -3.7 |
| 2011 | 1,114,734 | 1,117,168 | +0.2 | -1.6 |
| Heat at full capacity without the coke, MWh | 6,411,518 | 5,452,239 | -15.0 | -8.0 |
| Gas of chimney 1, third crude unit, m3/s | 71.2 | 71.5 | +0.4 | +0.8 |
| 2, second crude unit | 46.3 | 47.0 | +1.5 | +2.9 |
| 3 and 4, reformer | 45.2 | 44.2 | -2.4 | -1.0 |
| 5 and 13, cyclic reformer | 23.2 | 31.9 | +37.3 | +39.1 |
| 7, vacuum unit | 11.6 | 11.4 | -1.5 | -0.1 |
| 8, bitumen | 12.2 | 1.0 | -91.5 | -91.4 |
| 9, gas oil hydrotreater | 3.9 | 6.5 | +67.7 | +70.0 |
| 10, 11 and 12, boilers | 30.9, 26.1, 25.8 | 34.9, 29.7, 29.3 | +12.9, +13.7, +13.5 | +14.4, +15.2, +15.0 |
| 21, diesel hydrotreater | 3.9 | 4.9 | +26.4 | +28.1 |
| 22, gasoline hydrotreater | 1.7 | 1.7 | -0.4 | +0.9 |
| 24, naphtha hydrotreater | 2.5 | 7.0 | +178.9 | +182.7 |

Variants, root mean square. Carbon dioxide: Tosco's gas unchanged 1.61, coke with 6 and 9% of hydrogen 1.07 and 1.75, sulfur taken off the coke 1.53, Detroit's gas 3.17, and thinned to the refinery's heating value 6.06. Chimneys: 2 and 6% of oxygen 56.5 and 78.3, every heater by its heat of the year 29.6, the second crude heater at its design power 63.7.

## What was looked at after the answers were known

- The printed total of the heats against the forecast with the coke's heat from its atoms: 6.7% too little. It would fail too.
- The speed in the bitumen heater's chimney asks for 17.7 MW, and the study gives that heater 1.5.
- The boilers and the gas turbine stand at full power for all 8,760 hours of the year. Three heaters give more heat than their power allows in a year.

## Corrected on the way

- The outcome comment on the bead had the wrong base for the boilers' misses. A second comment corrects it.

## What this does not show

- **That FORL beats a measurement.** The refinery's carbon dioxide is its own calculation from tonnes and laboratory shares, by the rules of the European emissions trading.
- **Which of the study's numbers are wrong.** Speeds, powers and heats cannot all be right. The study names no origin for the speeds.
- **The heat of a refinery.** The tonnes and the gas's heating value are the refinery's own. FORL adds only the heats of fuel oil and butane.
- **At which oxygen the study's flue gas stands.** Its volume for a year is twice what the fuels give at 3%.
- **Sulfur.** The fuels' printed sulfur gives 25 to 39% less sulfur dioxide than the study. The gas of the sulfur plants is not in the forecast.
- **Trecate's real gas.** Its composition is not printed. The one that a laboratory took apart at Tosco's refinery stands in for it.
