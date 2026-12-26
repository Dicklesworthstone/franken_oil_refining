# RC-33.78: one cooling tower for the refinery, and what its fans take

**The law for the fans fails in all three places where it was judged.** Beside 23 measured states of a pilot plant in Almería it misses by 123.36 in 100 where 20 were allowed, beside 21 designed power plants by 490.68 where 20, and beside a cooling water unit designed for Taranto by +76.29 where 15. So the fans stand at level 1, and FORL's refinery does not use that law. `amendment.md` says what it uses instead.
**The refinery's heat has a taker now.** One tower cools 343 to 402 MW over a measured winter day. In two hours of it the refinery has to buy electricity.

Recorded on 2026-12-26 (UTC) on a clean clone of commit `5d7737a52094bb895a3ef283c134a4b89224142c` on x86-64 Linux. The day, the test of the tower and the guard on the examples' mathematics also ran on aarch64 macOS, on the same commit. The whole workspace passed on x86-64 on `1526d06e`, which differs only in the script `scripts/plant/pumps_reference.py` and in the tracker (3,656 tests, 0 failed).

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 9 are carried out as written, and a failure is reported as a failure | Met. 1, 2, 4 and 5 fail | `judged.md`; `rule.md` and `forecast.md` with their stamps; `test_cooling.txt`; `cooling_log.jsonl`; `older_numbers_moved.txt`; `time.txt` |
| FORL's powers for all three judges are stamped before any of their powers is read | Met | `forecast.md` with its stamps, and the times in `opened.txt` |
| Every place of the day file that gives heat away has a taker or is named as one that has none | Met. Fourteen places give theirs to the tower. The condenser of the stabilizer and the second recontactor are too cold for this water and have no taker. The pressure-swing unit's gas takes its own heat along | `test_cooling.txt`, `docs/twin.md` |
| Every number in the library has its source or is called invented, and every figure used stands in the figures' table with its page | Met | `labels.txt`, `check_figures.txt` |
| The documents say what is still missing: air coolers, warm days, the fans of heaters and boilers | Met | `docs/twin.md`, "One cooling tower for the refinery, and what its fans take" |

## The judgments

| | Found | Allowed | |
|---|---|---|---|
| 1. Both fans in Almería, 23 states | 123.36 in 100 | 20 | fails |
| 2. The tower's fan alone, five states | 61.84 in 100, the rival 452.10 | 20 | fails |
| 3. Better than the rival, 23 states | 123.36 against 247.06 | FORL smaller | holds |
| 4. 21 plants of NETL | 490.68 in 100, the rival 262.20 | 20 | fails |
| 5. Taranto, 650 kW | +76.29 in 100, the rival +79.37, with one pump +28.13 | 15 | fails |
| 6. Books, 24 hours, 600 balances | 6.4e-13 | 1e-9 | holds |
| 6. Two records of water's heat at the tower | 0.06 in 100 | 0.5 | holds |
| 7. Second calculation, the judges: 120 numbers | none off | 1e-3 | holds |
| 7. Second calculation, the day: 528 numbers | 8.9e-04, 1.4e-03 K | 1e-3 | holds |
| 8. Older numbers that moved, 299,400 in all | 174, only the cooling water's pump, the sum of the pumps and what the turbine has left | none beside these | holds |
| 9. Time for the 24 hours | 1.06 times (1.04, 1.16, 1.01 and 1.02 in the four turns, processor time 1.05) | 1.10 times | holds |

The day has 300,288 numbers and the digest `cc6596691c6e5a9b8cff8d09018e1adec4ec9fb42e44c6c7b472ec65d1283f40` on x86-64 and on aarch64.

## The order in which things happened

| UTC, 26 December 2026 | |
|---|---|
| 02:36:05 and 02:39:35 | The energy code is found and read. It is the law and no judge |
| 02:48:51 and 02:48:52 | The rule is stamped by both authorities |
| 02:49:18 to 02:49:53 | The settings are opened: Taranto's circuit, NETL's air, water and tower loads |
| 03:01:10 and 03:01:11 | FORL's powers are stamped |
| 03:01:21 to 03:01:34 | The judges' powers are opened |

**About the time.** The first two turns ended at 1.098. While the new program was in its second turn, another project started about 140 processes on the same host. Before that turn had ended, two more were decided on, and all four count.

## What this does not show

- **How much the fans of a real great tower take.** The refinery's fans go by the designers' share of 21 power plants and by the shape of a pilot tower's meter. Nothing has judged either in FORL.
- **A warm day.** 4 February 2019 is a cold one, with a wet bulb of 3.7 to 9.7 °C. In a summer hour of 29 °C no fan brings the water to 16 °C, and FORL has no answer for a refinery with warmer water yet.
- **A real cooling system.** 3,235 copies of a pilot tower stand side by side here. No refinery cools like that, and Taranto's design cools six services with air.
- **Who takes 4.7 MW** from the two places that are colder than the water, and who warms three streams that nobody heats, 5.8 MW.
- **Why the law fails.** That measured power falls more slowly than the cube, and that the designers' fans take a sixth of what the code allows, was found after the powers were read. What part motors, gears and other loads on the same meter have in that was not found out.

## Said openly

- **Judgment 1 was lost before the rule was stamped.** Twelve rows of Almería's table had been seen with every digit covered, and one digit stood where FORL's trial gave 16 to 17 kW. The rule speaks of "about ten rows" and draws no conclusion. The forecast says it, before its stamp.
- **The code's number is the least that a new tower must reach.** It is a limit and no mean, and it was taken as a law.
- **The forecast left the pilot tower's range** in the power plants' air, with 1.89 kg/s of water where the fit starts at 2.16, and does not say so.
- **The middle day of the year could not be used,** because the tower would need so many cells that each gets less water than the fill's law covers. The next colder day was taken.
- **The heat had been counted too low before,** at "more than 200 MW" in the rule. Coolers hidden in the net heat of their units had been missed.
- **A first check of the tower's heat was out by 1.8 in 100,** because the water that replaces what evaporates brings heat too. The checks count it now.
- **The new figures broke an older check, and only this bead's own full trial saw it.** `scripts/plant/pumps_reference.py --check` took the tower loads of NETL's plants for loads of pumps and refused its own true table. The script was mended after the whole suite had started. No Rust test runs it, so the suite was not repeated. Every script that uses it ran again: 60 true tables accepted, 128 planted NaNs refused.
- **The two calculations part by up to 5 in 10,000 of the air.** FORL takes GRI-Mech's heats of gases and the script NASA's. With GRI-Mech's, read as FORL reads them, the script agrees to 3 in a million.
