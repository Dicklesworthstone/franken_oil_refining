log:study
# RC-33.71, judged

Rule stamped at 09:46:20 UTC on 25 December 2026, forecast at 09:53:00, both by DigiCert and FreeTSA. The five cells were opened at 09:53:09. The results below come from commit `0b51b95ecd89f27440e018554ae842872c572706`.

| Judgment | Found | Allowed | |
|---|---|---|---|
| 1. FORL's units, root mean square of the misses | 30.5 in 100 over four units | 25 | FAILS |
| 2. Smaller than a copy of Detroit and one of Taranto | 30.5 against 48.8 and 31.3 | smaller than both | HOLDS |
| 3. Who stands alone, crude and vacuum units for a tonne of crude | the report 0.1665 Gcal, FORL 0.1318, Detroit 0.0703 | the farther one by ratio | DETROIT |
| 4. Second calculation, five numbers | at most 6.1e-8 of a number apart | 1e-4 | HOLDS |

**The coker was left out.** Its cell prints 0.000, and the rule says that a unit with an empty or zero cell is left out and not replaced. So the rule's five units became four.

**No level moves.** The judge is a design house's database and no measurement. "Heaters, heat for each barrel" stays at level 1, as the rule said for every case.

## Each unit, against the report

| Unit | Report, Gcal for a tonne of feed | FORL | Copy of Detroit | Copy of Taranto |
|---|---|---|---|---|
| Crude unit | 0.128 | -18.5 in 100 | -56.5 | -35.1 |
| Vacuum unit | 0.059 | -28.7 in 100 | -61.9 | -43.2 |
| Reformer | 0.561 | -37.6 in 100 | -11.1 | +22.3 |
| Gas oil hydrotreater | 0.093 | -34.0 in 100 | -48.6 | -18.1 |

## What came as expected and what did not
- Expected: judgment 1 fails, and the crude unit comes nearer to FORL than to Detroit.
- The reason that I gave for the failure is only part of it. The reformer is the worst of the four, but without it the other three still miss by 27.8 in 100.
- Not testable: that the coker would be the best of the five.

## A slip in the rule
The rule says that Taranto's reformer took three times FORL's fuel. By the naphtha alone it took about twice as much. I had divided FORL's fuel by the naphtha and the returning gas together. The rule stays as it was stamped, and the forecast told the slip before the cells were opened. No judgment hangs on it.

## What stays covered
Steam, power, cooling water, base loads, yields, balances and emissions of the report. None of these digits has been read, so they can still judge blindly.
