log:study
# RC-33.81, judged

Rule stamped at 16:10:19 UTC on 26 December 2026, the forecast with nothing set at 16:13:14, the forecast for July at 16:28:42, all by DigiCert and FreeTSA. January's charts were opened from 16:13:26 on, July's from 16:28:50. The results below come from commit `84aeb96280b10615907010ef807dc2319dab29be`.

| Judgment | Found | Allowed | |
|---|---|---|---|
| 1. Steam with nothing set | 0.877 K in January, 1.468 in July; the design's coefficient 1.212 and 1.407 | 1.5 K, and FORL smaller in both | FAILS in July |
| 2. July's steam, set on January | 1.183 K | 0.8 | FAILS |
| 3. Better than January's coefficient | 1.183 against 0.837 K, better on 3 of 31 days | FORL smaller, 21 days | FAILS |
| 4. July's power, set on January | 4.49 in 100 | 3 | FAILS |
| 5. Better than January's line and efficiency | 4.49 against 10.32 and 5.88 in 100, better on 31 and 25 of 31 days | FORL smaller, 21 days | HOLDS |
| 6. The cost of warm water | 6.055 against 4.229 MW, 43.2 in 100 | 15 | FAILS |
| 7. Books | 8.2e-12 | 1e-9 | HOLDS |
| 8. Second calculation, 580 temperatures and 348 powers of the excerpt | 1.2e-03 K and 1.5e-05 | 0.01 K and 1e-3 | HOLDS |
| 9. Nothing else moves | 0 of 300,288 numbers | 0 | HOLDS |

**No level moves.** The steam condenser stays on 2 and the steam turbine on 1.

## What came as expected and what did not
- Expected, and written into the second forecast: 4 fails. Not expected: it also said that 5 would probably fail, and 5 holds.
- **The rule itself has a flaw.** It took the flow of water from the heat that the plant's meter gives the water, and the condenser's heat from the steam. The two meters are 9 in 100 apart in January and 3 the other way in July. With the steam's heat on both sides January gives a factor of 0.483 for the bundle, next to the 0.484 of the twelve American condensers, and July's steam is missed by 0.75 K. This was worked out after the judgment and changes nothing above.
- The plant's turbine gets better in summer than FORL's does, whose line knows no loss that shrinks when the steam leaves slower.

Next is the refinery's own condenser, behind its cooling tower, over a year of weather.
