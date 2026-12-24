# RC-33.47: the two product columns behind the drums of the example refinery, and all four counts fail

Naphtha now goes into the refinery of published units, and fuel gas, LPG, light and heavy reformate come out. The two columns of RC-33.44 stand behind the drums, tray by tray, calculated with FrankenSim's equation of state. From the naphtha alone the network gives 19.77 t/h of fuel gas and LPG for the plant's 25.0 (−20.9%, 10% allowed) and 145.84 t/h of reformate for 138.5 (+5.3%, 3% allowed). The LPG misses by 6.62 mol in 100 and the fuel gas by 12.64, where 5.0 were allowed in each. **All four counts of the rule fail.** The rival, which needs no column, misses by 17.68 and 33.96 and is beaten in both. This was no blind test: the plant's products were known before the rule was written.

Tested on 2026-12-24 (UTC) on x86-64 Linux, on a clean clone of commit `df64634768d75cf2a6a76b930aa4b6b0f3e55137`. The whole workspace passed on `3c1db06` (3,073 tests, 0 failed). It was not run on aarch64.

| Criterion | State | Where it is shown |
|---|---|---|
| The rule stands on the bead with a time before either column was calculated with the liquid of the network, and says that the answers were known | Met: rule 04:05:27 UTC, first calculation 04:25 | The bead's description and first comment |
| Fuel gas, LPG, light and heavy reformate leave the example refinery, and nothing still calls the unstabilized liquid its reformate | Met | `e2e_rc_33_published_refinery.txt`, `docs/twin.md` |
| Every element and every joule is accounted for over each new unit, and the three loops settle as before | Met: 209 passes, 0 J left over | `e2e_rc_33_published_refinery.txt`, `test_published_units.txt`: `every_element_and_every_joule_is_accounted_for`, `a_column_loses_nothing_and_refuses_what_it_cannot_do` |
| A second calculation that shares no code with FORL gives the same two columns from the liquid that enters them | Met for 312 numbers, which are the same in all 24 hours of the state file, because only the diesel changes there. Largest differences: 3.7e-11 of the feed's moles, 2.9e-8 K, 4.1e-10 of a flow between stages, 2.5e-10 of a heat. Both read the same constants | `network.txt` |
| The score follows the rule, and a failure is reported as a failure | Met: it fails | `test_published_units.txt`: `the_products_from_the_naphtha_alone_miss_the_plants` |
| The state file has every stage of both columns, its checker passes, and the rows that the website reads keep their names and units | Met: 475 rows are new, none is gone, 0 have another value | `changed_rows.tsv`, `e2e_rc_33_state.txt` |
| The documents say what changed, what is still assumed and what is invented | Met | `docs/twin.md`, "The products behind the drums"; `crates/forl-flowsheet/CONTRACT.md`; `docs/delivery/bridge_plan.md` |

## Numbers

| Share, mol% | Hydrogen and methane | Ethane | Propane | Butanes | Pentane and heavier | Mol in the wrong place among 100 |
|---|---|---|---|---|---|---|
| LPG, plant | 1.10 | 8.29 | 28.44 | 38.60 | 23.57 | |
| FORL | 1.29 | 7.94 | 31.35 | 32.33 | 27.09 | **6.620, fails** |
| Fuel gas, plant | 42.53 | 18.50 | 22.04 | 13.42 | 3.51 | |
| FORL | 55.17 | 17.30 | 19.06 | 6.80 | 1.67 | **12.638, fails** |
| Rival, both products | 16.54 | 10.53 | 27.63 | 24.86 | 20.44 | 17.684 and 33.956 |

What goes overhead in the first column, in t/h:

| | Hydrogen | Methane | Ethane | Propane | Butanes | Pentanes |
|---|---|---|---|---|---|---|
| Plant, fuel gas and LPG | 0.10 | 0.14 | 1.67 | 6.16 | 9.87 | 7.07 |
| FORL | 0.13 | 0.16 | 1.40 | 5.39 | 6.39 | 6.23 |

Reported beside it, as the rule asked:

- **Temperatures at the plant's marks,** FORL minus plant: −29.8, −28.9, −3.9 and +8.7 K in the first column, +6.1, +11.3 and −3.7 K in the second. Root mean square 21.3 and 7.7 K. The same columns fed with the plant's own products have 16.0 and 2.90 K (RC-33.44).
- **Heat:** the first condenser takes 7.83 MW out, its reboiler puts 11.59 in, and the feed is warmed with 16.38. The second condenser takes 15.08 out, its reboiler puts 5.35 in.
- **Light reformate** 65.26 t/h with 11.56% benzene and 38.50% toluene. **Heavy reformate** 80.58 t/h with 0.001% and 7.27%.
- **Hydrogen in the fuel gas:** 48.4 mol%, the plant has 36.9.
- **Seconds** for one run of the network: 75.8 (75.7 to 76.1), before it 21.1 (21.0 to 21.3), three runs each in turn on the x86-64 build host while other work ran there.

`changed_rows.tsv` lists the rows of the state file's first hour that have another value than before.

## Why it fails

The columns make the cuts that were asked of them, and a second calculation agrees. What enters them is wrong. Two thirds of the missing 5.2 t/h are butanes, and RC-33.46 had already found nearly a third too few of them in both gases behind the reformer. The reformer's factors were set on this unit's temperatures and reformate, without its LPG. I had expected only the fuel gas to fail.

It is no general lack of butanes. At the Iranian unit of Arani 2009, whose light gases are printed too, the same steps make 1.08, 1.39 and 1.73 times the measured butanes on three days, and 0.52 to 0.66 times the methane (`light.txt`, looked at after the score). No single split of the cracked paraffins fits both units.

## What this does not show

- **That the columns foretell a plant.** Stages, feed stages, pressures and reflux are what the author entered in a simulator. The share of pentane in the bottoms, the share of vapor in the overhead and the second cut are the plant's. The products were known.
- **How warm the first feed is.** The thesis prints no temperature. The rule of RC-33.44 warms it until it would boil without hydrogen, methane and ethane. 20 K more moves the middle of the column by 4 to 8 K.
- **An exchanger.** The first bottoms leave at 239 °C and could warm that feed. The network counts the whole 16.4 MW as heat from outside.
- **What becomes of the products.** They leave the refinery as they are.
- **The second calculation comes from `reformer_drum_reference.py --network`,** and not from `light_column_reference.py`, as the bead's list of outputs says. It uses that script's columns, and it needs the drums to know what enters them.
