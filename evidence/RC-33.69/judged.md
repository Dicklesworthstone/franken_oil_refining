log:study
# RC-33.69, judged

Rule stamped at 06:50:52 UTC on 25 December 2026, forecast at 07:04:28, both by DigiCert and FreeTSA. The answers were opened from 07:04:56 on. The results below come from commit `d9e9330bb33adb5294e1ed453bd5362082d3a32f`.

| Judgment | FORL | Allowed | Rivals | |
|---|---|---|---|---|
| 1. Design, seven temperatures | 2.2 K | 5 K | Without columns 10.5 K | HOLDS |
| 2. Design, eight parts of the two recycles | 8.1 in 100 | 10 | One stage for each column 178 | HOLDS |
| 3. The day's fuel gas, flow | **+15.5 in 100** (340.5 for 294.9 kmol/h) | 5 | Copy of the design 361.1 kmol/h | **FAILS** |
| 3. Propylene, propane, C4 and heavier in it | **1.70 mol%** | 1.0 | Copy of the design 2.77, sharp cut 4.05 | **FAILS**, both rivals beaten |
| 4. The day, four temperatures | 4.0 K | 5 K | Copy of the design 8.7 K | HOLDS |
| 5. Second calculation, 890 numbers | 0 K, 2.0e-11 | 0.01 K, 1e-4 | | HOLDS |
| 6. Books: substances, heat of each column | 2.1e-12, 3.1e-15 | 1e-8, 1e-9 | | HOLDS |

**The row "Gas plant" stays at level 1.** Level 2 needed judgments 3 and 4 both.

Told, not judged: the author's own simulation in HYSYS is nearer than FORL everywhere. It misses by 1.9 K on the design, by 1.3 K on the day and by 0.34 mol% in the fuel gas.

## What I had expected
The forecast said that judgment 1 would probably fail, because the printed heats of the side coolers are less than half of FORL's. It held, so that expectation was wrong. It said the same of judgment 3, and that was right.

## What was found when the answers were open
- **The day's measurements lose gas.** Of the nitrogen that is fed, the design finds 0.996 again and the day 0.830 (50.1 of 60.4 kmol/h). With every feed made smaller until the nitrogen closes, the flow misses by -6.47 in 100, the temperatures by 3.81 K and the contents by 1.71 mol%. So a loss of this size changes the flow's miss a great deal and the contents' hardly at all. This was calculated after the answers and is no forecast.
- **No choice that the thesis leaves open saves judgment 3.** Over the 9 that were calculated the flow is 10.1 to 19.6 in 100 too large, and the contents miss by 1.44 to 1.97 mol%.
- **Judgment 2 hangs on two settings.** With a reboiler 5 K cooler the recycles miss by 29.2 in 100, with one 5 K warmer by 70.8, and with a tenth less wash by 15.0. The temperatures of design and day hold with every one of these choices.
- By the tray calculation in the thesis, trays of the first absorber and of the stripper weep on that day. FORL's stages are ideal. Whether that explains the missing propylene and C4 has not been tested.

## Mended on the way
A column of which a row runs dry while it is being solved was refused without a code, because the negative share reached FrankenSim's equation. It is refused with 106 now. A told temperature outside the equation's range is refused with 106 before anything is calculated.
