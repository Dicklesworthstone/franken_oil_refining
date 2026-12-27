log:study
# RC-33.86, judged

Rule stamped at 03:58:26 UTC on 27 December 2026, the forecast at 03:58:52, both by DigiCert and FreeTSA. The first strip of an axis was opened at 03:59:05. The results below come from commit `d4f8ca6fddc86f939ce9f08e4deb79f58accede9`.

| Judgment | Found | Allowed | |
|---|---|---|---|
| 1. Fire, blind | 9.4 in 100 of the pressure's movement at low load, 31.6 at high load | 25 each | FAILS |
| 2. Size and time, blind | 0.955 and 1.216 times as large, no shift | 0.8 to 1.25, 30 s | HOLDS |
| 3. Better than three guesses | they miss by 61.6 and more | 50, and nearer by 5 | HOLDS |
| 4. Feed water at high load, blind | 83.8 | 60 | FAILS |
| 5. The valve, not blind | 31.2 and 28.3, and 35.2 at the farthest places | 35 each | UNDECIDED |
| 6. Steam with the pressure | to the power 0.413 and 0.510 | 0.8 to 1.2 | FAILS |
| 7. The library | 1,800 samples, every one equal to the last decimal of the forecast; the balances miss by 2e-14 at most | 1 in 10⁶, 1 in 10¹² | HOLDS |
| 8. The refinery's day and year | the same bytes | the same bytes | HOLDS |

**"Steam boiler, pressure over time" gets level 3.** Level 4 needed judgments 1 and 5 too.

One number was set on the plant, on a run that was given up for it: feed water enters at 240.77 °C. With nothing set the fire runs miss by 26.3 and 24.7 in 100, so the number helped at low load and hurt at high load.
The answer to feed water is not covered. What the runs test is the heat stored for each bar, to about a fifth.
