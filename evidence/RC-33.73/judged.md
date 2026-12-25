log:study
# RC-33.73, judged

Rule stamped at 20:15:53 and 20:15:54 UTC on 25 December 2026, forecast at 20:18:10, both by DigiCert and FreeTSA. The powers were opened at 20:18:17. The results below come from commit `b33b04382779b1c3a22a98622bcfc9d3c595d6e8`.

| Judgment | Found | Allowed | |
|---|---|---|---|
| 1. Taranto's two machines | 71.46 in 100 | 10 | FAILS |
| 2. The mill's two generators | 62.88 in 100 | 10 | FAILS |
| 3. Better than 73.9% for all four | FORL 67.31, that one number 58.68 | FORL smaller | FAILS |
| 4. Books in 24 hours | heat 8.2e-15, steam 1.7e-16 | 1e-9, every kilogram | HOLDS |
| 5. Second calculation, 22,968 numbers of the day and 37 of the machines | 0.0039 K, 8.1e-05 | 0.01 K, 1e-4 | HOLDS |
| 6. Nothing else moves | 0 of 289,224 older numbers | 0 | HOLDS |
| 7. Time | 0.95 times | 1.10 | HOLDS |

**The turbine stands at level 1.** Level 2 asked for one of the first two judgments.

## Each machine, MW

| Machine | FORL | Printed | Miss | 73.9% for all |
|---|---|---|---|---|
| Taranto, no condenser | 8.0724 | 8.000 | +0.90 in 100 | 7.8105 |
| Taranto, a tap and a condenser | 20.1054 | 10.000 | +101.05 in 100 | 19.2469 |
| Mill, no condenser | 15.2644 | 8.094 | +88.59 in 100 | 13.9273 |
| Mill, with a condenser | 26.6673 | 24.761 | +7.70 in 100 | 23.5983 |

## What came as expected and what did not
- Expected, and written into the forecast: judgment 2 fails by the count of digits alone, and judgment 3 very likely with it.
- Not expected: Taranto's machine with a tap gives half of what its three greatest flows would allow.

## Looked at after the judgment
- Taranto's three greatest flows seem to be limits one by one. With the tap at its own greatest flow the law finds 10.72 MW where 10 are printed. The rule had let 65 t/h go to the condenser.
- The mill's first turbine is consistent in itself: from its steam behind, 259.2 °C, follow the 43 in 100 of the ideal power that the paper prints. So its power is not misread. Part load does not explain it by this law.

## What the rule had wrong or left open
- It does not say where steam goes that a part cannot swallow. It passes through a valve beside the part, does no work and keeps its heat. None of the four machines is touched by that.
- It names 206.1 t/h of steam at the boilers. That has not changed.

## What stays covered
The metered turbine of a beverage plant (Vescovi and others 2021), a year's record of a park of turbines (Energies 19(3) 589), and Taranto's newer combined cycle.
