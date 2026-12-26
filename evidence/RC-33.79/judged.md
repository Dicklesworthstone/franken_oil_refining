log:study
# RC-33.79, judged

Rule stamped at 05:36:06 UTC on 26 December 2026, FORL's numbers at 06:05:02, both by DigiCert and FreeTSA. The columns of the lost and the cooled water were opened at 06:05:25. The results below come from commit `3c0c45d0f25c83c44731a5657aa7ef7772c3527a`.

| Judgment | Found | Allowed | |
|---|---|---|---|
| 1. Lost water in calm air | 28.98 in 100 | 10 | FAILS |
| 2. Lost water in twelve classes | 19.86 in 100 | 15 | FAILS |
| 3. Warm calm air over cold calm air | −12.31 in 100 | 10 | FAILS |
| 4. Cooled water | 0.618 K | 2.0 | HOLDS |
| 5. Better than the authors' balance | FORL 9.96, the balance 9.35 and 9.20 | FORL smaller | FAILS |
| 6. Books, and draught against resistance | 4.8e-12 and 1.0e-9 | 1e-9 and 1e-6 | HOLDS |
| 7. Second calculation, 74 numbers | 1.0e-04 and 4.8e-04 K | 1e-3 and 0.01 K | HOLDS |
| 8. Nothing else moves | 0 of 300,288 numbers | 0 | HOLDS |

**The tower stands at level 1.** The rule puts it there if judgment 1, 2 or 3 fails. All three do.

## What came as expected and what did not
- Expected, and written into the forecast: judgment 1 fails, and FORL is too high in the cold and in calm mild air.
- Not expected: FORL and the authors' own balance are too high by nearly the same, 17 and 16 in 100 on average. How the air leaves the tower hardly matters for that.
- The paper contradicts itself. Its own formula for what evaporates lies above its measured loss in 12 of twelve classes. An earlier paper of the same group prints 1.41 t for each megawatt-hour where the classes come to 1.038.

FORL's lost water still needs a judge whose water, heat and weather were measured together and fit together.
