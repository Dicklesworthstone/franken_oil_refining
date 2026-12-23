# RC-33.30: the flue gas law at a heater whose fuel was metered and analyzed

The forecast holds. It misses dry flow, water and carbon dioxide of three runs at a stack in Detroit by 2.5% (root mean square), where the rule allows 10%. EPA's factors for natural gas miss by 3.4% and methane of the same heat by 6.1%. By the rule the flue gas of a fired heater stands at level 3. It is one stack on one day, and only carbon dioxide makes the difference to EPA's factors.

Tested on 2026-12-23 on x86-64 Linux, on a clean clone of commit `9154132ede3996afad21003034600faf0a1e050d`. The whole workspace passed on commit `cb81ba220a79d762690adcabe02b78e247d19099` (2,867 tests, 0 failed), which has the same code. Only documents, evidence and forecast data were added after it. It was not run on aarch64.

| Criterion | State | Where it is shown |
|---|---|---|
| The forecast stands on the bead, with the time, before the answers were unmasked | Met | Comment of 13:12:40 UTC. The answers were unmasked at 13:12:44 |
| Every figure used stands in `figures.tsv` with its page and kind | Met | `check_figures.txt`: 2,365 figures, 0 failures. 250 of all figures in the table stand in pictures, and the script does not check those |
| All judged numbers are reported beside both rivals and every variant, misses first | Met | Comments on the bead, `docs/twin.md`, `e2e_rc_33_detroit_heaters.txt` |
| The atoms close, and a second calculation without FORL agrees | Met | `test_plant_detroit_heaters.txt`: within 4e-12, and within 6e-4 where the heat of the fuel enters. FORL takes that heat from the laboratory's sheet and the second calculation from NASA's data |
| `docs/twin.md` states the outcome, and the level follows from the rule alone | Met | The section "The flue gas of a heater in Detroit" |

## Numbers

| Root mean square miss, % | All nine | Dry flow | Water | Carbon dioxide |
|---|---|---|---|---|
| The law | 2.52 | 2.56 | 2.20 | 2.76 |
| EPA's factors, gross heat of the metered fuel | 3.39 | 1.26 | 2.01 | 5.37 |
| EPA's factors, heat input as printed (net) | 6.35 | 9.39 | 2.01 | 5.37 |
| Methane of the same heat | 6.09 | 2.33 | 7.39 | 7.17 |

| Variant of the law | All nine |
|---|---|
| Dry air | 6.52 |
| Fuel from the printed heat input instead of the meters | 2.30 |
| Heptane for the heaviest part of the fuel | 2.48 |
| The refinery's own oxygen analyzer | 2.87 |

## Looked at after the answers were known

- **The second stack.** The interheater was tested on 7 June 2022, too far from the fuel sample by the rule. The law would have failed there with 21.0%. The water of its first two runs is 3.5 and 4.5 points below what its own oxygen and carbon dioxide ask for.
- **A copy of the first run.** Scaled for fuel and oxygen it misses the other two runs by 1.9%, where the law misses them by 2.8%. A plain copy misses them by 3.2%.
- **Oxygen for each carbon dioxide.** All six runs took 1.8 to 3.3% less than the fuel on the sheet asks for.

## What this does not show

- **Other heaters, other days or other fuels.** One stack in three runs of one day, with a fuel close to natural gas. Nothing here burned oil.
- **The fuel of that day.** The sheet is dated 1 June 2021, a year before the test. That may be a typing error.
- **How much fuel a heater needs.** The fuel is an input here. At the one crude heater with complete records that forecast failed (RC-33.26), and fired heaters stay at level 0.
- **The heat of the second stack.** Four heaters share it. The public file ends at page 44 of 144, before the refinery's log, so whether the printed heat covers all four is not known.
- **What was wrong at Taranto.** A fault of 13 to 23% in the law is unlikely now, but those chimneys also burned fuel oil and off-gas.
