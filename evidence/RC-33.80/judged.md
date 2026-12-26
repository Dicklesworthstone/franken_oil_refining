log:study
# RC-33.80, judged

Rule stamped at 06:47:22 UTC on 26 December 2026, FORL's numbers at 07:08:07, both by DigiCert and FreeTSA. The measured temperatures and pressures were opened at 07:08:12. The results below come from commit `84aeb96280b10615907010ef807dc2319dab29be`.

| Judgment | Found | Allowed | |
|---|---|---|---|
| 1. New tubes, distilled water | 11.40 in 100 | 10 | FAILS |
| 2. New tubes, sea water | 110.73 in 100 as printed, 27.70 mended | 10 | FAILS |
| 3. Better than two rivals | 9.78 against 12.18, and 78.71 against 58.30 as printed (21.18 against 23.52 mended) | FORL smaller twice | FAILS as printed |
| 4. The whole condenser of the Polish unit | 14.61 in 100 | 15 | HOLDS |
| 5. Its steam's pressure | 0.163 kPa | 0.2 | HOLDS |
| 6. The law for service against the laboratory's | 14.61 against 49.13 in 100 | FORL smaller | HOLDS |
| 7. Against the authors' formula | 0.163 against 0.049 kPa | FORL smaller | FAILS |
| 8. Books | 7.6e-12 | 1e-9 | HOLDS |
| 9. Second calculation, 340 numbers | 2.6e-03 K, 2.3e-04 and 5.0e-05 | 0.01 K and 2e-3 | HOLDS |
| 10. Nothing else moves | 0 of 300,288 numbers | 0 | HOLDS |

**The steam condenser rises from level 0 to level 2.** The rule asks for 4, 5 and 6 for that, and for 1 and 7 as well for level 3.

## What came as expected and what did not
- Expected, and written into the forecast: the order of the places at Humboldt Bay goes against FORL's law of rows, because the report's words already said so.
- Not expected: a paper with two cells in the wrong rows. As printed one old tube leaves colder than it turned.
- Judgment 4 holds by 0.4 in 100. The pressures have one decimal, and the last digit could turn it either way.
- 4 to 7 are one plant's one miss, always on the same side: FORL's condenser is a little too good.

Next is the refinery's own condenser, behind its cooling tower, over a year of weather.
