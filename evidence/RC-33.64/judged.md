log:study
# RC-33.64, judged

Rule stamped at 23:29:20 UTC on 24 December 2026, the forecast for Whitegate at 23:30:42, each by DigiCert and by FreeTSA. All of it ran on commit `656c178808a33ba256c2d48c4e4a0e6674d639ec`. **This was no blind forecast:** search summaries had shown the answers for Rijeka, Pengerang and Nigeria before the rule was written. Only Whitegate's throughput was covered.

| Judgment | Law | Printed | Allowed | |
|---|---|---|---|---|
| 1. Rijeka, 600 t/h | 6.920 m | 5.6 m | 15 in 100 | **FAILS**, 23.6 in 100 too wide |
| 1. Pengerang, 300,000 barrels a day | 11.650 m | 10 m | 15 in 100 | **FAILS**, 16.5 in 100 too wide |
| 2. Nigeria, 650,000 barrels a day | 17.15 m | 13.752 m over all | 11.00 to 13.752 m | **FAILS** |
| 3. Whitegate's tower of 4.0 m floods | at 5,660 t a day | carried 7,080 | not more than 15 in 100 below | **FAILS**, 20.1 in 100 below |
| 4. Against the copy, root mean square over three towers | 20.7 in 100 | the copy: 3.7 | less than the copy | goes to the copy |
| 5. Second calculation | 0.0000022 m at the most in 94 widths | | 0.001 m | HOLDS |

**Level 1**, as the rule says for this case, and the day file gets the copy: 5.92 m wide, 40.3 m high, 0.6096 m between trays.

## Told, not judged
- **The law depends most on the tower that lends its load.** The rule named FORL's first tower. With the load of the tower on Leona crude the law misses Rijeka, Pengerang and Whitegate by +8.4, −5.2 and −1.3 in 100, and Nigeria would be 1.5 in 100 off all that was shipped. With the load of the second tower the three misses are +40.9, +32.8 and +38.3. Leona's result was seen after the answers, so it changes nothing here. A rule that chose its load by the crude of each tower would need sources that print how much of the crude boils off.
- What else moves the three misses, with the load of the first tower:

| Choice | Rijeka | Pengerang | Whitegate |
|---|---|---|---|
| as the rule says | +23.6 | +16.5 | +21.3 |
| 80 in 100 of flood | +27.4 | +20.1 | +25.0 |
| at flood, with nothing in reserve | +13.9 | +7.4 | +11.8 |
| 0.85 for foaming | +34.0 | +26.4 | +31.6 |
| 20 mN/m on every tray | +17.3 | +10.6 | +15.1 |
| 0.80 of the circle for the vapor | +29.6 | +22.2 | +27.3 |
| 0.90 of the circle for the vapor | +22.2 | +15.2 | +20.0 |
- With trays 18 inches apart the law asks for more still. 36 inches lie outside the chart, and the law refuses them.
- With 24 inches in Whitegate the law floods at 4,869 t a day. The article prints no distance. It says that the later trays flooded above 5,130.
- For FORL's own tower the law with its own load gives 5.81 m, the copy 5.92.
- Heights: Rijeka's 44 m hold 48 trays, Pengerang's 66 m and Nigeria's 112.5 m of length an unknown number. Weights stand in the figures' table: 265, 1,300 and 2,250 t, the last without 536 t of trays.
- No vacuum tower's load could be told: no source was found that prints a width together with what the tower takes in.

## Corrections
1. **The rule says that a refinery's capacity is not always its tower's.** For Pengerang and Nigeria that doubt is smaller than it sounds: both sources speak of what the column itself can take.
2. **The stamped forecast says that Whitegate would have carried "about 1.5 times" what the law allows if the law were as far off as at the other towers.** It carried 1.25 times. A miss in width counts twice in throughput, and I had taken the largest one.
3. **The library has no flooding law.** Outputs of the rule name a module `width` for law and copy. Nothing uses the law, so it stays with the tests, in `forl-unitops/tests/flooding/mod.rs`, from where the day file takes the surface tension of each tray's liquid.
4. **The second calculation does not start from the day file alone.** The day holds only the tower on Leona crude. The tower that the rule named is solved again with SciPy, and Leona's trays are taken from the day.
5. **The script plants no fault for the figures' check.** Its form is tested by `plant_figures`, and that each number stands on its page by `check_figures.py`, which needs the papers.
