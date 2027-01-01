# RC-68 · The tail gas unit against units that EPA had tested

`forecast.md` was written on 30 December 2026 and its hash noted at 05:37:42 UTC in `forecast_fixed.txt`, by this machine's own clock. No outside authority stamped it. After that `covered.md` was opened, which a helper had copied from two reports of the Environmental Protection Agency. Its hash agreed with the one in the forecast.

| | Condition | FORL | Measured | Allowed | |
|---|---|---|---|---|---|
| 1 | Sulfur in COS and CS2 at plant C, before the incinerator | 1.4 ppm | not printed | 0.5 to 4.2 | not judged |
| 2 | The same, median of plants B, E and F | 1.4 ppm | 15.4 ppm | 0.5 to 4.2 | **fails, 11 times too low** |
| 3 | H2S at plant C, before the incinerator | 270 ppm | 197 ppm | 90 to 810 | holds |
| 4 | SO2 of plants E to J, median | 235 ppm | 175.5 ppm | 78 to 705 | holds |

**Level 1**, as the forecast had said for every outcome.

- **Conditions 3 and 4 prove little.** Over usual amounts of solvent and steam FORL gives 32 to 4,600 ppm of SO2. The legal limit of 250 ppm is as good a guess. For condition 4 the report does not say whether its numbers are counted back to no oxygen.
- **Plant C's test contradicts itself.** Its printed flow, H2S and SO2 do not fit together (`covered.md`, section 1). Condition 3 uses the H2S alone.
- **Condition 2 is a miss.** `after.py` puts the carbon dioxide and hydrogen that plant B printed into the same equilibrium, which then gives 4.4 to 40 ppm. That was done with the answer known. It explains the miss and does not make it a hit. FORL's tail gas has almost no carbon dioxide.
- **Two of the eight side cases had no solution at first,** and they were the worst ones. `blind.log` shows them, and the ranges in it leave them out. With milder starting guesses one of them now gives 4,592 ppm of SO2. The forecast's table had already warned of "100 to 4,600" from the cases seen until then.

`blind.py` and `after.py` take the repository's folder as their argument: `python3 -B evidence/RC-68/blind.py .` (about four minutes).
