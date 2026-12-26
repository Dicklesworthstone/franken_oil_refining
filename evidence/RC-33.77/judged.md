log:study
# RC-33.77, judged

Rule stamped at 01:51:10 UTC on 26 December 2026, pairs of streams and forecast at 02:01:09, both by DigiCert and FreeTSA. The list of powers was opened at 02:01:26. The results below come from commit `2f10b7412cc667bfab7d2f1f25cbe95024b13d82`.

| Judgment | Found | Allowed | |
|---|---|---|---|
| 1. Pump by pump, 15 pumps | 31.10 in 100 | 15 | FAILS |
| 2. Better than DOE's 70% | FORL 31.10, the rival 32.65 | FORL smaller | HOLDS |
| 3. The sum | −17.37 in 100, the rival −6.15 | 10 | FAILS |
| 4. Enough of them | 15 of 16 | 12 | HOLDS |
| 5. Books in 24 hours | 5.9e-16 | 1e-9 | HOLDS |
| 6. Second calculation, 5,952 numbers of the day and 30 of the judge's pumps | 4.6e-05 and 2.8e-12 | 1e-4 | HOLDS |
| 7. Nothing else moves | 48 of 297,288 older numbers, all in the two rows that the rule names | none beside these | HOLDS |
| 8. Time | 1.05 times | 1.10 | HOLDS |

**The pumps stay at level 1.** Level 2 asked for judgments 1 to 6 together.

## Each pump, kW

| | Listed | FORL | Miss in 100 | The rival's miss | The liquid alone |
|---|---|---|---|---|---|
| Crude to the desalter | 600 | 482.7 | −19.6 | −6.7 | 65.3 |
| Crude behind the desalter | 721 | 596.6 | −17.2 | −4.4 | 66.9 |
| Top pumparound | 135 | 188.6 | +39.7 | +63.0 | 114.1 |
| Middle pumparound | 330 | 321.1 | −2.7 | +13.6 | 79.5 |
| Bottom pumparound | 173 | 174.4 | +0.8 | +17.4 | 82.2 |
| Kerosene | 64 | 32.6 | −49.1 | −50.3 | 34.8 |
| Gas oil | 133 | 105.4 | −20.7 | −13.3 | 60.7 |
| Atmospheric residue | 211 | 119.9 | −43.2 | −35.0 | 45.5 |
| Unstabilized naphtha | 120 | 65.1 | −45.7 | −41.9 | 40.7 |
| Stabilizer's reflux | 122 | 58.4 | −52.1 | −60.7 | 27.5 |
| Light naphtha | 81 | 52.6 | −35.0 | −34.2 | 46.0 |
| Heavy naphtha | 96 | 65.4 | −31.9 | −30.1 | 48.9 |
| Light vacuum gas oil with its pumparound | 201 | 181.9 | −9.5 | +0.1 | 70.1 |
| Heavy vacuum gas oil with its pumparound | 654 | 558.1 | −14.7 | −1.2 | 69.1 |
| Vacuum residue | 147 | 127.1 | −13.5 | −5.5 | 66.1 |

## What came as expected and what did not
- Expected, and written into the forecast: FORL too low in the sum, and the stabilizer's reflux and the unstabilized naphtha missed by more than a third.
- Not expected: the top pumparound, where the list gives the motor less than the liquid takes by the same document's streams. Without it FORL misses by 30.40 and the rival by 29.30, so judgment 2 hangs on this pump.

## What the pumps need now
With the eight new ones at FORL's towers all twenty-two need 2.54 to 3.22 MW over the day, and 1.7 to 12.6 MW of the turbine's power are left after them. The day has the digest 615859f6b20347a3585c40e52419616c33f6bf42bb62233c9496d5060235fb83 on x86-64 and on aarch64.
