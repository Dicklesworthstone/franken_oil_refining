# Forecast for RC-33.66, calculated before any heat input of a judged test was opened
Rule: `desc.md`, SHA-256 `923cd85b6792af3646f9dd3512ad5f1a3a02b3ea1e901fabf150de693ba08594`, stamped 00:38:57 UTC on 25 December 2026. Program: `forecast.py`, from the day file alone and without FORL's code. Opened so far: charge rate, oxygen and stack temperature (`opened.log`, 00:39 to 00:40 UTC).

## Heat fired, million Btu an hour, gross
| Test | Charge, barrels a day | Oxygen, % | Stack, °F | Foretold |
|---|---|---|---|---|
| Crude and vacuum heater, August 2017 | 150,091 | 7.4 | 311 | **525.2** |
| June 2018 | 145,300 | 7.6 | 292 | **505.5** |
| January 2019 | 129,857 | 7.7 | 289 | **451.5** |
| June 2019 | 150,227 | 6.7 | 306 | **522.9** |
| August 2019 | 150,000 | 7.2 | 300 | **522.3** |
| October 2019 | 145,000 | 8.2 | 297 | **507.0** |
| Reformer, July 2015: charge heater 45.65, interheaters 100.20 | 17,999 and 19,929 | 7.8 and 5.57 | 368 and 538.3 | **145.9** |
| Reformer, June 2018: charge heater 54.85, interheaters 112.32 | 22,001 and 22,000 | 4.9 and 5.5 | 366.5 and 583.2 | **167.2** |

Told only: reformer, August 2020: 50.03 and 103.59, together 153.6. With an approach of 48 K the three sums are 128.1, 145.8 and 134.1.

## What stands behind it
Into the tubes, in thousand Btu for each barrel: crude tower's heater 54.3, vacuum heater 14.4, reformer's charge heater 48.7, interheaters 92.4. FORL's crude: 105,856 barrels a day. FORL's naphtha: 10,902 barrels a day of 0.7491.

## Choices that the rule left open, made before the answers
- June 2019's first table prints no stack temperature. The next table of the same test does, 306 °F, and that counts.
- July 2015's interheater has three runs and no average, so their mean counts. Its first run took 18,067 barrels a day, the others 20,720 and 21,001.
- August 2017's printed average of the charge, 150,091, is not the mean of its four runs, 150,602. The printed one counts.
- A lump's density is the mean of all pure substances of its family and carbon number in `naphtha_hydrocarbons.tsv`.
- Whether hot and cold cross inside the reformer's exchanger is not checked yet. If they do, design 2 refuses it and judgment 2 is void.

## What I expect
The reformer's judgment will probably fail. August 2020's known first runs, 112 and 97.9, together 210, stand against 153.6 foretold. The interheaters come within 6 in 100 there. The charge heater comes out at less than half. So either Detroit's exchanger is much worse than 80 K, or it has more recycle gas, or one of its interheaters hangs on the charge heater's stack. For the crude unit I expect too high a forecast, because of the second vacuum heater and because Leona is heavy.
