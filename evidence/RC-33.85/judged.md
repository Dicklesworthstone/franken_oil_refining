log:study
# RC-33.85, judged

Rule stamped at 01:49:26 UTC on 27 December 2026, the forecast at 01:53:52, both by DigiCert and FreeTSA. The answers were read from 01:54:02 on. The results below come from commit `ea9d0daef9abe032c8544dfe9f37338ccd813162`.

| Judgment | Found | Allowed | |
|---|---|---|---|
| 1. Diesel with kerosene, 19 measured viscosities | 13.8 in 100 | 3 | FAILS |
| 2. Residue with cutter stock, 48 viscosities | 0.25 in 100 | 20 | HOLDS by its letter. The numbers are the authors' own calculation with the same rule, so it says nothing about oils |
| 3. Against guesses that know as much | for Tema a plain average is nearer, 7.5 against 13.8 | 0.8 times each | FAILS |
| 4. Densities | 2.03 kg/m³ over 19, 4.61 over 40 | 1.0 and 2.0 | FAILS |
| 5. The authors' own density without shrinking | 27 of 40 within 0.3 kg/m³ | 36 | FAILS |
| 6. The crudes' page, not blind | five residues 12.0 in 100, three middle temperatures 2.2 | 15 and 5, at least four and five | UNDECIDED, too few temperatures |
| 7. In the refinery | 792 viscosities, largest difference 7.8 in 10⁸; 2,304 new rows in the day, 1,512 of them empty, and no other line differs; the year is byte for byte the same | 1 in 10⁶, nothing else moves | holds |

**"Viscosity of oils and of their mixtures" gets level 1.** "Mixture of two crudes" stays at level 1.

## Criterion 2 is amended openly
It asks for a stamped forecast before any density or viscosity of a mixture is read. **One mixture was read before:** the one with 5 in 100 diesel from Tema (818.00 kg/m³, 1.60 mm²/s), because the lines of the table were counted one off when the pure oils were opened. The program was fixed by its digest in the stamped rule, so the number could not change the forecast. Before anything else was opened it was decided to judge with that mixture and without it. All verdicts are the same: without it judgment 1 finds 14.1 in 100 and judgment 4 finds 2.08 kg/m³.
The criterion now reads: the forecast for all mixtures is stamped before any density or viscosity of a mixture is read, except for the one from Tema that was opened by mistake, and every verdict is told with it and without it.

## The rule was wrong about a figure
It calls the 48 marks of the Burgas paper's Figure 4 measured, and the title of the stamped text counts 126 measured numbers. 78 are: 38 from Tema and 40 densities from Burgas. Hence this bead's title.

What is missing is a measured set of residues thinned with cutter stock.
