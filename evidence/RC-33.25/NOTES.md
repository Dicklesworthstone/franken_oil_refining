# RC-33.25: does the crude tower hold at a second refinery?

Yes, by the rule. Measured on 2026-12-23 on x86-64 Linux, on a clean clone of commit `cf915b43a108`. The whole workspace passed there (2,832 tests in 343 runs, none failed). On main it is `a42799d160df`, with the same content outside `evidence/` and `.beads/`. It was not run on aarch64.

Salahaldin 1 at Baiji in Iraq separates 333 m³/h of three crudes on 31 trays. Mohammed, Abdulla and Hussein (Journal of Petroleum Research and Studies 2024, 14(1), 131, CC BY 4.0) print two months of averages
from its control room. The rule was written on the bead at 10:55 UTC on 2026-12-23. Three choices that it had left open were added at 10:57. The first calculation ran at 11:01. Nothing in `src` was changed.

| Root mean square miss over the four trays with a thermometer | K | Rule |
|---|---|---|
| **The tower** | **12.03** | At most 15 and below both rivals. **It is** |
| A guess without a tower | 30.70 | |
| A copy of the first refinery's tower, tray by task | 22.09 | |
| The authors' own simulation | 12.16 | Reported only |

| Tray | Plant, °C | Tower | Guess | Copy | Authors |
|---|---|---|---|---|---|
| Top | 121.55 | 107.3 (-14.2) | 70.1 | 130 | 122.3 |
| 3, kerosene | 139.92 | 148.0 (+8.1) | 130.0 | 155 | 163.8 |
| 22, heavy gas oil | 269.44 | 251.8 (-17.6) | 248.9 | 307 | 266.4 |
| 31, bottom | 313.45 | 313.3 (-0.1) | 338.0 | 329 | 316.8 |

**So the crude column stays at level 3, now with two refineries behind it.**

| Criterion | State | Where it is shown |
|---|---|---|
| Every figure that is used stands in `figures.tsv` with its page and kind, and the script finds it in the paper | Met | `check_figures.txt`: 62 new figures, no failure |
| Parts 1 to 6 are reported with both rivals and all variants, whatever they are, misses first | Met | `score_crude_second.txt`, `test_plant_crude_second.txt` |
| Balances of every cut and of heat close on every tray, and a second solver without FORL finds the same tower | Met | `test_plant_crude_second.txt`: at most 3 parts in 10^16 of the crude and 2 in 10^11 of its heat are left. SciPy's tower agrees within 0.0000005 K and 6 parts in 10^9 of a flow; all nine variants agree too |
| `docs/twin.md` states the outcome, and the level changes only as the rule says | Met | The row of the crude column and the section on the second refinery |

## What moves the miss

| One change at a time | K |
|---|---|
| 60% Basrah crude instead of 50% | 10.42 |
| Feed 10 K hotter | 11.67 |
| Gas oil's 10 m³/h of reflux to tray 21 | 12.04 |
| One Watson factor for each crude | 12.05 |
| Volumes of the pumparounds measured hot | 12.36 |
| Feed 10 K cooler | 12.90 |
| Steam to the kerosene | 12.91 |
| 40% Basrah crude | 14.72 |
| Trays that reach 0.7 of equilibrium | 15.03, outside the rule |

Without tray 3, whose thermometer the authors suspect: tower 13.1, guess 35.0, copy 24.0, authors 2.7. Without the top tray, where the guess is poorest: tower 11.2, guess 19.3, copy 25.0, authors 14.0.

## A false solution, found and removed

The first run of the second solver gave 13.1 K. It had a condenser without any gas, although its liquid would boil at 38.3 °C and stands at 40.15. The solver multiplies the condenser's equilibrium by the
amount of gas, so "none" always fits. FORL's own solver cannot reach that solution. The script now flashes the condenser's liquid by hand when this happens and solves again. That leaves 1.0 t/h of gas and gives
12.03 K. The verdict is the same with both. The first tower's table never had this fault: its condenser leaves 42 t/h.

The second solver was made general for this tower: `crude_tower_reference.py` now takes any arrangement of trays, draws and pumparounds. Its old table came out again without a difference in any of 435 rows.

## Looked at after the verdict

The paper prints 110 kPa for the condenser, and the model gives it the top tray's 120. With 110 the second solver misses by 10.85 K. FORL's tower cannot be set that way, so this number stands in no test.

## What this does not show

- Nothing about the quality of a product. No boiling range was measured at Baiji.
- The blend is the authors' trial, chosen so that their simulation makes the plant's light product. A tenth of Basrah crude is worth 2 to 3 K.
- The curves of Basrah and Kirkuk are a simulator's. Ajeel's laboratory stopped at 300 °C, and its rest boils like Kirkuk's here.
- Basrah's heaviest cut has a gravity of 1.0444, just beyond the 1.044 that the model takes. Only the blend enters the tower, and its heaviest cut lies inside.
- Four thermometers and one average of two months are few. The rule's 15 K was a choice, and one variant lies 0.03 K beyond it.
