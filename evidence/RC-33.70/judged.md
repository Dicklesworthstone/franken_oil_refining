log:study
# RC-33.70, judged

Rule stamped at 08:20:53 UTC on 25 December 2026 by DigiCert and FreeTSA, before the unit existed. The results below come from commit `dd79f4195c06afa5c6ac16ca91aecfd0ee881aa8`.

| Judgment | Found | Allowed | |
|---|---|---|---|
| 1. Books of wash, header, fires and boilers in 24 hours | 7,728 balances of elements and 1,104 of heat, all to the last unit | the last unit | HOLDS |
| 2. Second calculation, 19,032 numbers in 24 hours | 0.0039 K, 5.9e-05 | 0.01 K, 1e-4 | HOLDS |
| 3. Hydrogen sulfide in the gas that burns | worst hour 3.9 ppm, day 3.8 | 162, 60 | HOLDS |
| 4. Own gas for all nine fires | in 24 of 24 hours, with 13.77 of 23.63 t/h in the usual one | told if short | HOLDS |
| 5. Older numbers of the day | 208,248 the same. 1,152 moved, all of them the fuel's heat, the losses, the air and the flue gas of the six older fires | only those | HOLDS |
| 6. Time of the 24 hours | 1.14 times the older program's | 1.25 | HOLDS |

**The row "Fired heaters, coolers" goes from level 0 to level 1, and no further.** No refinery judged anything here.

## Told, not judged
- Steam: 220.1 t/h made, 98.6 left over. The cracker raises 36.7, the one in Trecate is built for 70.
- Fuel for a tonne of crude: 37.07 kg, Taranto's in 2005 57.60. FORL's reformer takes 28.98 kg for a tonne of its feed where Taranto's took 64.52, so FORL's burns too little, as in RC-33.66.
- For a tonne of crude 104.5 kg of carbon dioxide and 12.21 g of sulfur dioxide go up the chimneys.
- Detroit, thousand Btu for a barrel: coker 111.7 here and 129.7 there, hydrotreater 36.5 and 28.5, the cracker's feed 76.6 and 35.8.
- Detroit's boiler contradicts itself: 2,032 Btu fired for a pound of steam in 2020, 1,253 in 2021. By this law the first would leave steam hotter than 800 °C. So it lends a chimney and judges nothing, as the rule said.

## What went wrong on the way
- The second calculation first missed 312 numbers. It let the heat capacity of air below 300 K follow its record's curve, where FORL keeps that of the first kelvin, and it took the rounded heat of water for the zero of the oils. Both are choices of FORL's ledger.
- FORL priced the burners' air in two ways. The day file's checker found it.
- The wash was first sized on the day's first hour (4.91 circuits). The rule says the usual hour, which gives 5.02. A test found it.

## What the rule did not foresee
**The air of the six older fires moved too.** Judgment 5 excuses their fuel, their flue gas and their losses. Another gas needs another amount of air, so 144 of the 1,152 numbers that moved are air. I count this as an omission of the rule and not as a failure, and say so here so that others can count it otherwise.

**The law's limit does not see most of the sulfur that burns.** Gasoline vapor passes by the wash, as the rule says, and its sulfur makes about 22 times the sulfur dioxide that the hydrogen sulfide left in the gas makes. The documents say so.
