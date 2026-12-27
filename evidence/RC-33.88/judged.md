log:study
# RC-33.88, judged

Rule stamped at 06:16:31 UTC on 27 December 2026, the forecast at 06:17:06, both by DigiCert and FreeTSA. The first strip of an axis was opened at 06:17:14. The results below come from commit `75d00defc5ebcadc6349877cb0f0d551f4c1ccd2`, judgment 6 from the draft `8554baa5`.

| Judgment | Found | Allowed | |
|---|---|---|---|
| 1. Fire, blind | 64.5 in 100 of the level's movement at low load, 106.2 at high load | 35 each | FAILS |
| 2. Size and time, blind | 1.44 and 1.46 times as large, moved by 0 and 50 s | 0.75 to 1.33, 30 s | FAILS |
| 3. Better than four guesses | the best one misses by 32.4 and 65.0 | nearer by 5 | FAILS |
| 4. The bend after more fire | 17 and 11 mm for each kg/s of oil, foretold 64 and 46 | half to double | FAILS |
| 5. The valve | 62.3 and 53.2 | 40, and nearer by 5 | FAILS |
| 6. The library, with the stamped law | 0.0136 mm on x86-64, 0.0136 mm on aarch64 | 0.1 mm | HOLDS |
| 7. The refinery's day and year, RC-33.86's pressures | the same | the same | HOLDS |

**"Steam boiler, water level over time" gets level 1.** The rule's letter gives 2 for judgment 6. But the law that was judged is not in FORL.

In its place stands the published law of Åström and Bell, equations 14 to 22 of their report of 1998. It was run after the judgment, on records that its authors knew. It misses by 25.8, 73.0, 48.7 and 26.1 in 100 and would fail judgments 1, 2, 3 and 5.

Two criteria are amended: the example can now follow a boiler without fire, and nothing passed, so no pass has to be explained.
