# RC-33.11: an outsider repeats the twin's claims

No number was wrong. 24 places in the texts, tables or records said too much or left something out. The most serious: a plain copy beats the cracker's riser, and nobody had said so. The riser
goes from level 3 to level 2 for it.

Two checkers worked on it on 2026-12-23. Both are language models started for this purpose with no memory of the work. Neither wrote a unit model.

- **The first** read `docs/twin.md`, the papers and parts of the code at commit `559b1fa`. Its report is `report.md`, unchanged. It says itself that most of its recomputations were not blind, and that it did not
  confirm the column of the sour water stripper or of the two amine units.
- **The second** got only a sheet of equations, constants and printed inputs (`blind_spec.md`) and computed those three columns. It saw neither code nor results. Its answers are `blind_result.md`.

The author of the models wrote these notes, the sheet and the repairs.

| Criterion | State | Where it is shown |
|---|---|---|
| Ten random figures are found on their pages | Met | `report.md`, Task 1. All ten values stand there. One kind and one unit were arguable (findings 13 and 14) |
| One prediction per unit agrees with an independent computation | Met for 14 units, with the limits named below | `report.md`, Task 2, and the table below |
| Every finding is fixed or answered in writing | Met | The list below |

## The three columns, computed blind

The sheet's first wording counted the stripper's efficiency per kilogram of feed, where FORL counts it per mole of steam. The first answers were 2 to 11% off. The checker was then asked for the other two readings, without
being told FORL's numbers. Those agree:

| Case | FORL | Blind |
|---|---|---|
| Stripper 54A, ammonia and hydrogen sulfide left, ppm | 141.8, 54.0 | 141.7, 54.00 |
| Stripper 63 | 735.7, 232.2 | 735.7, 232.1 |
| Stripper 9 | 234.9, 46.3 | 235.1, 46.32 |
| Stripper 58 | 4.2, 0.1 | 4.160, 0.1155 |
| Stripper 47 | 0.4, 0.0 | 0.3646, 1e-9 |
| Stripper 14, with a condenser | 719.1, 193.6 | 719.3, 193.7 |
| DEA regenerator, St1 run 1: lean H2S, lean CO2, reflux, top °C, reboiler °C | 0.00093, 0.0127, 0.0458, 109.5, 125.7 | 0.0009364, 0.01268, 0.04581, 109.5, 125.7 |
| The same, run 2, with the factors of run 1 | 0.00045, 0.0163, 0.0432, 109.6, 126.8 | 0.0004553, 0.01631, 0.04316, 109.6, 126.8 |
| MDEA circuit, Signalta a: H2S ppm, CO2 mol%, gas °F, rich °F | 2.8, 2.05, 84, 80 | 2.812, 2.049, 84.37, 80.41 |
| The same, b, with the factors of a | 2.2, 1.92, 86, 84 | 2.206, 1.918, 86.20, 84.44 |
| The same, c | 5.5, 1.99, 89, 80 | 5.553, 1.994, 88.70, 79.63 |

FORL's side is in `test_plant_sour_water.txt` and `test_plant_amine.txt`. The sheet rounds the fitted factors, which explains the last digits.

The blind checker also doubted some of the method. Its doubts, and the answers:

- **Total pressure.** FORL lets a stage boil at the liquid's own pressures. The checker prefers the gases that are really in the vapor. Then St1's top stage is 4 K hotter and 9% more hydrogen sulfide stays. The plant's
  110.4 °C lies nearer FORL's 109.5 than the other's 113.5. The contract now names both choices of method and what they are worth.
- **Wilson's constant for NH3 + H+** gives a pK of 9.7, where 9.25 is usual. The printed constant is right: with it the law returns 269 of the report's own results (`report.md`). The contract now warns not to exchange
  one of his two laws alone.
- **A lean carbon dioxide loading of 1e-11** is no real number. The contract says so now.

## The findings of the first checker

| Finding | Answer |
|---|---|
| 1. A copy beats the riser | Right, checked at the paper's Table 5. The levels now ask at level 3 for a model that comes nearer than the simplest guess that knows as much. The riser goes to level 2. `plant_cracker` prints and asserts the copy. The rule was then held against every other unit at level 3: reformer, tubes, hydrotreater, both amine units and crude column keep it |
| 2. The stripper's hydrogen sulfide was left out | Right. It stands in the row and the contract, with the towers that cause it. `plant_sour_water` asserts it |
| 3. Another average than stated | Right. Both texts now say how the stripper's factor is formed and give the plain means too. The test asserts them |
| 4. "Within a factor of" was an average | Right. Both rows and the contract give the average and the worst miss. `plant_amine` asserts the worst |
| 5. The reformer's thesis contradicts itself | Right. The row names both tables |
| 6. 1,870 ppm is derived | Right. The row, the table and the contract say how |
| 7. The exchanger: area, outlet, "Parallel flow" | Right on all three. The row names the area and the outlet, the contract the other reading and its effect |
| 8. The crude column: top trays, steam, fourth stripper | Right. The row says so. The tested variant with a fourth stripper gives 8.6 and 14.1 K |
| 9. 42 and 50 °F are medians | Right. The means, 50 and 52 °F, stand beside them, and `slow_state` asserts them |
| 10. The furnace test is weak | Right. The row says that "as much as the wall" is only 0.5 K off. The 82 MW are called a balance |
| 11. Two inputs of the reformer came from a simulator | Right. The row says so |
| 12. The coker's fourth refinery and the chosen 40 psig | Right. The row says so |
| 13. Laboratory settings called measured | Changed to design, four figures |
| 14. Krane's unit is a reading | Right. The contract says how the unit is read |
| 15. The gas fills the whole riser | Right. `fcc/riser.rs` says so, with the effect |
| 16. The factor f1 of the film's law | Right. The table names f1 without saying what it is, on the pages that were searched. The contract gives the limit of the form without it |
| 17. A calculated duty called measured; 32 t of catalyst | Changed to derived by the authors. The contract names the 32 t |
| 18. The count of labels was old | Brought up to date, with the date |
| 19. Two tests without a record | Recorded here: `test_plant_coker.txt`, `test_plant_smr.txt` |
| 20, 21. The misses of the two removed cards | No output was kept, and the text says so now |
| 22. 18 times more methane | The text names the notes of RC-33.1 |
| 23. A heat "a fifth too small" | It is 22%, by the checker's arithmetic and ours. Corrected |
| 24. Two statements on the crude tower's first hours | Both hold in the state file of `test_plant_crude_state.txt`'s example: the hottest tray reaches 352.8 °C in the last hour, and the largest warming is 2.06 K. No text was changed |

A remark of the first checker on the DEA regenerator was worked out again and stands in the contract: a power law in the steam ratio alone, set on four runs, misses the fifth by less than the model that is set on one.

## What this does not show

- **The crude column was not repeated blind.** The first checker had read the code first, and took the temperatures from the record. It closed the cut and heat balances of all 61 stages with its own program: flows within
  0.7% for the liquid and 1.1% for the vapor.
- The furnace tubes, the riser, the reformer, fouling, ageing and the drum wall were computed after a look at the code. That finds a wrong constant or sum. It can miss an error of method.
- The checkers judged whether FORL computes what its sources say. Whether the sources are right about real plants is another question, and the rows of `docs/twin.md` say how far each unit is from its plant.
- Both checkers are models of the same family as the author. A human expert has not read this.
