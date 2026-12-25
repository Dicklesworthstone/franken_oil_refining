log:study
# RC-33.66, judged

Rule stamped at 00:38:57 UTC on 25 December 2026, the forecast at 00:41:47, each by DigiCert and by FreeTSA. The heat inputs were opened at 00:42:29. All of it ran on commit `fdae08155f1a691c2e55ef47aaa4ad0715c86387`.

| Judgment | FORL | Allowed | |
|---|---|---|---|
| 1. Crude and vacuum heater, six tests of 2017 to 2019, root mean square | 94.0 in 100 | 15 | **FAILS**, every test foretold too high |
| 2. Reformer, pairs of July 2015 and June 2018, root mean square | 30.1 in 100 | 15 | **FAILS**, both foretold too low |
| 3. Rivals for the crude unit | 94.0 | Tosco 1981 93.6, Trecate 150.9 | Tosco's copy is nearer by a hair |
| 3. Rivals for the reformer | 30.1 | Trecate's semi-regenerative one 13.3, its cyclic one 7.1 | both copies are nearer |
| 4. Second calculation, 57 numbers | 0.0668 in 100 at the most | 0.1 | HOLDS |
| 5. Books, 24 hours | 2.2e−16 at the most, the exchanger to the joule | 1 in 10^9 | HOLDS |

**Level 1**, as the rule says for this case. FORL's heaters get their fuel all the same, with the misses beside it.

| Test | Foretold, million Btu an hour | Printed | Miss in 100 |
|---|---|---|---|
| Crude unit, August 2017 | 525.2 | 196 | +168.0 |
| Crude unit, June 2018 | 505.5 | 297 | +70.2 |
| Crude unit, January 2019 | 451.5 | 280 | +61.3 |
| Crude unit, June 2019 | 522.9 | 305 | +71.5 |
| Crude unit, August 2019 | 522.3 | 297 | +75.9 |
| Crude unit, October 2019 | 507.0 | 294 | +72.5 |
| Reformer, July 2015 | 145.9 | 222.0 | −34.3 |
| Reformer, June 2018 | 167.2 | 223.6 | −25.2 |

## Known before
The heat of the reformer's stacks in August 2020 (RC-33.33), so that pair is told and judges nothing. The forecast itself said that the reformer's judgment would probably fail, because of that pair.

## Told, not judged
- **The reformer's pair of August 2020:** foretold 153.6, printed 209.5 million Btu an hour, −26.7 in 100.
- **By what the crude unit's stack itself carried** (its flow, its oxygen and the fuel factor) the forecast misses by 62.8 in 100. Read as net heat, the printed heat is missed by 76.9.
- What the open choices would change, root mean square in 100:

| Choice | Crude unit | Reformer |
|---|---|---|
| as the rule says | 94.0 | 30.1 |
| an approach of 48 K, as Litvínov's plate exchanger was designed for | 94.0 | 38.7 |
| walls that lose nothing | 89.6 | 31.8 |
| walls that lose 4 in 100 | 98.6 | 28.3 |
| air of 273.15 K | 96.1 | 29.4 |
| the crude heater without the vacuum heater | 55.5 | 30.1 |
| FORL's first crude tower with its plant's own 221 °C before the heater | 114.8 | 30.1 |
- **Into the tubes, thousand Btu for each barrel:** crude heater 54.3, vacuum heater 14.4, reformer's charge heater 48.7, interheaters 92.4. By the printed heat Detroit's charge heater gives 129.0, 111.8 and 109.0 (2015, 2018, 2020).
- **Heat follows the charge at the interheaters:** from the first run of July 2015 to the third the charge rose by 16.2 in 100 and the heat by 17.6.
- **The coker's and the hydrotreater's heat beside FORL's** (their feeds come cold in FORL, so they were never to be judged):

| Heater | FORL's tubes, thousand Btu a barrel | FORL would burn | Detroit |
|---|---|---|---|
| Coker, 2020 | 10.2 | 12.8 | 129.7 |
| Hydrotreater for gas oil, 2020 | 115.6 | 139.4 | 28.5 |

## Seen after the answers; changes no verdict
1. **August 2017 contradicts itself.** The report prints 196 million Btu an hour, and its own flow and fuel factor ask for 324. At the other five tests the flow asks for between −1.9 and +16.5 in 100 of the printed heat. Without that test the miss is 70.4.
2. **The second vacuum heater does not explain the crude unit's miss.** The forecast expected it to. Its report of June 2017 prints a dry flow of four digits, where the shared stack has five. Only the number of digits was looked at.
3. **The three heaters between the beds, taken alone,** come within −0.8, +15.1, +6.3 in 100 (2015, 2018, 2020). That is the heat of the reactions. No judgment was set on them alone, and 2020 was known, so this proves nothing by the rule.
4. **Where the crude unit's miss comes from is open.** FORL's crude reaches its heater at 240 °C. The three real trains of RC-33.63 print 191, 224 and 253 °C, so FORL's preheat train is no odd one out and does not explain the miss alone. Detroit's crude and its temperature before the heater are not printed.

## Corrections
1. **The forecast left open whether hot and cold cross in the reformer's exchanger.** They do not: the nearest is 51.4 K in the first hour.
2. **Two of the stamped heats were calculated with NASA's records for the light gases,** where FORL and the second calculation use GRI-Mech's: the charge heater of June 2018 is 54.84 and not 54.85, that of August 2020 50.02 and not 50.03. The table above has what the test calculates.
3. **The library has two stacks for the reformer and one for the crude unit.** Their oxygen and temperature are means of the tests, so in the day file they are fitted to Detroit. The forecast took each test's own.
4. **The rule promised a refusal for a stack colder than the air.** The flue gas law has it, with code 106.
