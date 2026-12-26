log:study
# RC-33.75, judged

Rule stamped at 22:54:21 UTC on 25 December 2026, forecast at 22:57:08 and 22:57:09, both by DigiCert and FreeTSA. Efficiencies, currents and loads were opened from 23:02:24 on. The results below come from commit `6e059258b070861058d01a3f168835bd515e5d7b`.

| Judgment | Found | Allowed | |
|---|---|---|---|
| 1. Best efficiency of 17 pumps | 6.57 points | 5 | FAILS |
| 2. Better than DOE's number | FORL 6.57, the rival 7.54 | FORL smaller | HOLDS |
| 3. Power at the wires, six groups | 37.91 in 100, the rival 30.07 | 15 | FAILS |
| 4. 76 loads of designed plants, B11A's rows put right | 18.43 in 100, the rival 13.36 | 10, and smaller than the rival | FAILS |
| 4. As printed | 593.4 in 100, the rival 679.4 | the same | FAILS |
| 5. CIRA's pump | 60.32 in 100, there 63.5 | 5 points | HOLDS |
| 6. Books in 24 hours | 5.9e-16 | 1e-9 | HOLDS |
| 7. Second calculation, 3,840 numbers of the day and 200 of the judges' pumps | 4.6e-05 and 4.6e-12 | 1e-4 | HOLDS |
| 8. Nothing else moves | 0 of 293,448 older numbers | 0 | HOLDS |
| 9. Time | 1.02 times | 1.10 | HOLDS |

**The pumps stand at level 1.** Level 2 asked for judgments 1, 2, 6 and 7 together.

## Each pump and each group

| | FORL | There | Miss | The rival's miss |
|---|---|---|---|---|
| raw-water-1, best efficiency | 85.03 | 70 | +15.03 points | +4.14 |
| raw-water-2, best efficiency | 85.03 | 70 | +15.03 points | +4.14 |
| high-lift-1, best efficiency | 84.39 | 79 | +5.39 points | −6.08 |
| high-lift-2, best efficiency | 84.39 | 79 | +5.39 points | −6.08 |
| high-lift-3, best efficiency | 84.39 | 79 | +5.39 points | −6.08 |
| high-lift-4, best efficiency | 84.39 | 79 | +5.39 points | −6.08 |
| high-lift-5, best efficiency | 85.20 | 77 | +8.20 points | −4.08 |
| kabundi-main-1, best efficiency | 84.50 | 84 | +0.50 points | −9.88 |
| kabundi-main-2, best efficiency | 84.50 | 84 | +0.50 points | −9.88 |
| kabundi-main-3, best efficiency | 85.01 | 86 | −0.99 points | −13.00 |
| kabundi-main-4, best efficiency | 85.01 | 86 | −0.99 points | −13.00 |
| kabundi-main-5, best efficiency | 85.01 | 86 | −0.99 points | −13.00 |
| kabundi-booster-1, best efficiency | 84.63 | 78 | +6.63 points | −4.74 |
| kabundi-booster-2, best efficiency | 83.91 | 77 | +6.91 points | −3.61 |
| kasompe-1, best efficiency | 77.19 | 76 | +1.19 points | +3.18 |
| kasompe-2, best efficiency | 77.19 | 76 | +1.19 points | +3.18 |
| kasompe-3, best efficiency | 77.19 | 76 | +1.19 points | +3.18 |
| raw-water, pumps 1 + 2 | 59.28 kW | 120.20 kW | −50.7 in 100 | −44.0 |
| high-lift, pumps 1 + 2 + 5 | 415.69 kW | 678.21 kW | −38.7 in 100 | −30.0 |
| high-lift, pumps 3 + 5 | 346.82 kW | 501.49 kW | −30.8 in 100 | −20.4 |
| high-lift, pumps 5 | 275.26 kW | 320.00 kW | −14.0 in 100 | +0.1 |
| kcm, pumps 4 + 5 | 192.88 kW | 274.45 kW | −29.7 in 100 | −19.1 |
| kcm, pumps 6 + 7 | 231.66 kW | 465.93 kW | −50.3 in 100 | −42.5 |

## What came as expected and what did not
- Expected, and written into the forecast: the law gives nearly every pump 84 to 85%, so it cannot follow makers whose pumps differ at the same flow. The feed pumps of the gas plants come out too poor, because seven stages are few for 2,430 m.
- Not expected: how far the meters are above the forecast. All six groups draw more than FORL says, two of them twice as much.

## Looked at after the judgment
- **NETL's plant B11A.** Its cooling water pumps move most of the plant's water and draw 100 kW as printed. The listed loads add up to the plant's own total of 37,520 kW only if each belongs to the row above it.
- **More stages.** With fourteen stages the law would give the greatest feed pumps 69.5% instead of 54.5. That was calculated with the answers open and moves no level.

## What the rule had wrong or left open
- It promises FORL's pumps beside two of the gas plant's paper. The paper prints no pressure before them.
- Its nine open points were settled in the forecast, before any answer was read.

## What the pumps need
In the usual hour 1.96 MW. With the machines for gas they leave 13.2 MW of what the steam's turbine gives. Over the day they need 1.70 to 2.38 MW, and 2.5 to 13.4 are left.

## What stays covered
The electricity of ten Italian refineries in the audits of Herce and others (2022), of each process in the refinery guide of the Lawrence Berkeley laboratory and in SINTEF's ReCAP report, for a bead on a whole refinery's power.
