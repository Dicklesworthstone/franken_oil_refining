log:study
# RC-33.72, judged

Rule stamped at 18:07:56 UTC on 25 December 2026, forecast at 19:32:08, both by DigiCert and FreeTSA. The printed heats were opened from 19:32:19 on. The results below come from commit `ae894238`. The end-to-end script ran again on `bc295e4390aa077e432fd874bedd7eceb476f673`, which mends one line of it.

| Judgment | Found | Allowed | |
|---|---|---|---|
| 1. Kaduna's two heaters | +1.0 and -28.2 in 100 | 15 each | FAILS, by the second |
| 2. Detroit, four tests | 117.0 in 100 | 25 | FAILS |
| 3. Two copies | Kaduna's heats 189.4; the sum of May 2017 FORL +36.7, Taranto -38.7 | worse than FORL | HOLDS |
| 4. Books in 24 hours | equal to the last count, 0 J | the same | HOLDS |
| 5. Second calculation, 3,312 numbers | 0.0025 K, 3.0e-06 | 0.01 K, 1e-4 | HOLDS |
| 6. Nothing else moves | 1,667 numbers of the nine older fires, by at most 12 J | 0 | FAILS, by the letter |
| 7. Time | 1.00 times | 1.25 | HOLDS |

**The unit stands at level 1.** Level 2 asked for judgments 1 and 5.

## Each test in Detroit, thousand Btu for a barrel

| Test | FORL | Found there | Miss |
|---|---|---|---|
| Charge heater, 24 May 2017 | 38.4 | 41.7 | -7.9 in 100 |
| Charge heater, 13 May 2022 | 38.4 | 47.6 | -19.4 in 100 |
| Stripper's heater, 15 May 2017 | 55.9 | 27.3 | +104.9 in 100 |
| Stripper's heater, 24 April 2018 | 55.9 | 18.1 | +208.2 in 100 |

## What came as expected and what did not
- Expected: judgment 2 fails, and Detroit's charge heater burns more than its stripper's heater, where FORL says the opposite.
- Not expected: the charge heater comes out too low in Detroit. A coker's naphtha warms the bed and should have made FORL's number too high.
- Forgotten in the rule: eleven fires share one gas where nine did, so each older share moves in its last count.

## Looked at after the judgment
- At Kaduna more reflux explains five eighths of the miss. If it were all of it, Kaduna's two condensers would take 6.51 million kcal/h. That was stamped before they were opened. They take 4.95.
- In Detroit no reflux explains it. A feed of about 200 °C instead of 133 °C would.
- US 9,593,888 draws a usual unit whose stripper's heater gives 1.73 times the heat of its charge heater. FORL's gives 1.64, Kaduna's 2.30.

## What the rule had wrong or left open
- It says that FORL refuses the equation of state beyond 26 bar. It refuses only its columns and boiling points there. The rule was followed.
- It names no efficiency for the trays. The 90 in 100 come from the paper on Balikpapan and were read after the rule's stamp and before the forecast's.
- 40 °C in Kaduna's small table was opened with the pressure and the flow, though the rule names only those. It is not used.

## One check was wrong
The script's last check looked for a line that the second calculation does not print, so it ended with exit 7 on `ae894238`. The planted fault itself was found, in 79 numbers. The trial before the push had shown the exit code, and it was overlooked. `bc295e4390aa077e432fd874bedd7eceb476f673` mends it.

## What stays covered
ReCAP's rows for a naphtha hydrotreater, the other streams of Kaduna's study, and the second paper on Kaduna.
