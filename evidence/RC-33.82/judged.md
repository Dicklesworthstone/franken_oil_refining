log:study
# RC-33.82, judged

Rule stamped at 17:51:12 UTC on 26 December 2026, the forecast for Qinshan and unit 8 at 17:57:54, both by DigiCert and FreeTSA. The tests' results were opened from 17:58:07 on. The results below come from commit `8439a6dc98261dec1abe205ba559fbf15557c7ca`.

| Judgment | Found | Allowed | |
|---|---|---|---|
| 1. Coefficient at Qinshan | 11.62 in 100 | 15 | HOLDS |
| 2. Pressure at Qinshan | 0.2053 kPa | 0.2 | FAILS |
| 3. Better than two guesses that know the design | 0.2053 against 0.1995 and 0.1360 kPa | FORL smaller than both | FAILS |
| 4. Books, 24 hours of the day and 8,644 of the year | 4.1e-12; 4.5e-12, tower 4.4e-16 | 1e-9 | HOLDS |
| 5. Every hour of 2019 counted once | 5,316, 3,328, none, 106 and 10 hours in the five kinds | 8,760 | HOLDS |
| 6. The year behaves | water at least 1.815 K above the wet bulb, pressure and power in order | 0 K, 1e-9 | HOLDS |
| 7. Second calculation of the day and of 119 hours of the year | the fans' power up to 1.4e-03 apart in the year, 8 of 71 hours beyond the limit; all others within | 1e-3 for a power | FAILS |
| 8. Only what hangs on the condenser moves | 945 of 300,288 rows, none without leave; 336 new | 0 without leave | HOLDS |
| 9. Time | 0.958 | 1.1 | HOLDS |

**The steam condenser stays on level 2.** Judgment 1 holds, 2 and 3 fail. The steam turbine and the refinery from crude keep level 1.

## What the refinery's year says
- Warm water costs 1.40 GWh over the answered hours of 2019, and 0.51 of them would be lost with water as cold as the wet bulb allows. The warmest water has 29.0 °C.
- In none of 5,316 hours the refinery is short of electricity. At least 7.6 MW are left after pumps and fans.
- All fans always at full speed would lose 0.66 GWh.

## What came as expected and what did not
- The forecast called judgments 2 and 3 lost, and they are. It called 1 open and expected it to fail, and 1 holds. Its bound for the second test's coefficient, read from the number of covered digits, was wrong.
- Judgment 7 fails for a reason that was known since RC-33.78: two published sets of gas records differ. The rule left no room for it.

Next to be built are the coolers that need something colder than this water, and the six services that a real refinery cools with air.
