log:study
# RC-33.83, judged

Rule stamped at 19:50:38 UTC on 26 December 2026, the forecast at 19:51:43, both by DigiCert and FreeTSA. The answers of all three sets were taken out at 19:51:56. The results below come from commit `d7b41e11165a9e933f4de39119ee6140cfa6aaa3`.

| Judgment | Found | Allowed | |
|---|---|---|---|
| 1. The propane's heat against the water's, 170 of 195 states | 7.43 in 100 | 5 | FAILS |
| 2. FrankenSim's propane against REFPROP | heat 1.43, work 0.68 in 100; 0.195 and 0.050 K | 2; 0.5 K | HOLDS |
| 3. Thirteen machines of a maker's list | 23.80 in 100 | 10 | FAILS |
| 4. Two measured machines, and the shape in Aachen | 5.38 and 12.97 in 100; 2.61 against 3.60 | 15; smaller | HOLDS |
| 5. Better than three guesses on that list | 23.80 against 10.23, 21.22 and 10.10 | FORL smaller than all | FAILS |
| 6. Books of the loop, 24 hours of the day and 8,644 of the year | 2.6e-12 and 6.5e-13; 1.955 times Carnot's least | 1e-9; 1 | HOLDS |
| 7. Second calculation of the day and of the year | all within; the fans at most 1.4e-03 apart | 2e-3, 0.05 K; fans 3e-3 | HOLDS |
| 8. Only what hangs on the loop moves | 527 of 300,624 rows, none without leave; 744 new | 0 without leave | HOLDS |
| 9. Time, three pairs | 0.965 | 1.1 | HOLDS |

**"Propane machine, as large as a heat pump's" gets level 1,** since judgments 1, 3 and 5 fail. "Refrigeration of the refinery" gets level 1 as the rule says. "Refinery from crude" keeps its level.

## What the loop says about the refinery
- In the usual hour it takes 1.94 MW of cold with 447 kW. In the hour with the warmest water of 2019 it needs 982 kW.
- Over the 8,644 answered hours of 2019 it needs 4.51 GWh, 0.64 of them because of warm water.
- The other settings of the month that an agent plays change it by at most 1.2 in 10,000.

## What came as expected and what did not
- The forecast expected judgment 1 to hold, and it fails. It expected 2 to hold, and it does. It called 3 open and rather lost, 4 and 5 open.
- A finding for a bead of its own: the refinery's books of a drum count heat and work together, 72 kW at the second recontactor.

Next come the work of machines and pumps in the refinery's own books, and the crude as a choice between two measured ones.
