# RC-33.75: pumps lift FORL's liquids

**Three of the four judgments on real pumps and designed plants fail, and one holds.** FORL misses the best efficiency of 17 pumps in Zambia's waterworks by 6.57 points where 5 were allowed. The power on the meters there is missed by 37.91 in 100 where 15 were allowed, and the loads of 23 designed power plants by 18.43 where 10 were allowed. One pump with seven stages in Italy holds. So the pumps stand at level 1.

Recorded on 2026-12-26 (UTC) on x86-64 Linux, on a clean clone of commit `6e059258b070861058d01a3f168835bd515e5d7b`. The whole workspace passed on the same host on the same commit (3,617 tests, 0 failed). On aarch64 (macOS) a part of it ran on the same commit: the tests of the pumps, the gas machines, the turbine and the day, the figures, and both end-to-end scripts. All passed.

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 9 are carried out as written, and a failure is reported as a failure | Met. 1, 3 and 4 fail | `judged.md`; `rule.md` and `forecast.md` with their stamps; `test_pumps.txt`; `pumps_log.jsonl`; `older_numbers_moved.txt`; `time.txt` |
| FORL's numbers for the judges' pumps are stamped before any efficiency, current or load is read | Met | `opened.txt`, beside the time in `forecast.md.digicert.tsr` |
| Every number in the library has its source or is called invented, and every figure used stands in the figures' table with its page | Met. One number is called invented where it stands: how slow a pump may turn. It is a whole number, and `labels.txt` counts only those with a decimal point | `crates/forl-flowsheet/src/pumps.rs`, `labels.txt`, `check_figures.txt` |
| The documents no longer list pumps among what is missing, and say what still is: fans, reflux pumps, thick oils, part load | Met | `docs/twin.md`, the row "Pumps and their motors" and "Pumps lift FORL's liquids" |

## The judgments

| | Found | Allowed | |
|---|---|---|---|
| 1. Best efficiency of 17 pumps, root mean square | 6.57 points | 5 | fails |
| 2. Beside DOE's number, over the same pumps | 6.57 against 7.54 | FORL smaller | holds |
| 3. Power at the wires, six groups | 37.91 in 100, the rival 30.07 | 15 | fails |
| 4. 76 loads of 23 designed plants, one table read with its rows put right | 18.43 in 100, the rival 13.36 | 10, and smaller than the rival | fails |
| 4. The same, as printed | 593.4 in 100, the rival 679.4 | the same | fails |
| 5. CIRA's pump | 60.32 in 100, there 63.5 | 5 points | holds |
| 6. Books, 24 hours, 2,088 balances | 5.9e-16 | 1e-9 | holds |
| 7. Second calculation, the day: 3,840 numbers | 4.6e-05, 0.0e+00 K | 1e-4 | holds |
| 7. Second calculation, the judges' pumps: 200 numbers | 4.6e-12 | 1e-4 | holds |
| 8. Older numbers that moved, 293,448 in all | 0 | 0 | holds |
| 9. Time for the 24 hours | 1.02 times (0.98 and 1.06 in the two turns, processor time 1.01) | 1.10 times | holds |

`pumps_log.jsonl` shows that the checks find what is planted: an efficiency of the second calculation's table that is wrong by a millionth, a pump whose shaft gives a little more than its liquid needs, and a pump that takes 1 in 1,000 more power.

## The order in which things happened

| UTC, 25 December 2026 | |
|---|---|
| 22:54:21 | The rule is stamped by both authorities |
| 22:54:53 to 22:56:17 | The settings that the rule names are opened: rated flows and heads, motors, gauge pressures, total flows, power factors, NETL's equipment lists, CIRA's flow, head and speed, DOE's number |
| 22:57:08 and 22:57:09 | The forecast is stamped |
| 23:02:24 to 23:03:27 | Best efficiencies, currents, loads, and CIRA's efficiency and power are opened |

`opened.txt` lists what the programs showed and when.

## What this does not show

- **How good a refinery's pumps are.** The efficiencies are the least that the European Union lets a new water pump have. No pump of a refinery judged them.
- **How much of the meters' surplus has which cause.** The thesis tells of pumps that run away from their best point, of worn parts and of valves kept half shut. None of these is in FORL, and nobody has split the miss among them.
- **Pressures.** Those behind FORL's pumps are copied from the plants on which its units are set. What heaters and exchangers take on the way is copied from one crude unit in Iraq.
- **Speed and stages.** The law picks what it likes best, and nothing charges it for a stage or for a slow motor.
- **Hot and thick oils.** An oil counts with its density at 60 °F, and its thickness costs nothing.
- **The same bytes on both kinds of processor.** On aarch64 the day file has the digest `647a7beb…` where x86-64 gives `73db8160…`. 27 of its 297,288 numbers differ, each in the last digit, by at most 2.5 parts in 10^15. The cause was found after this commit: files that the tests share with the examples called powers, logarithms and cube roots of the platform's own library, and those of Linux and macOS differ in the last digit. With FrankenSim's functions in all those places both processors gave the same file, digest `4d25b37c…` (trials t76b on x86-64 and t76p on aarch64). That is not in this commit. It comes with RC-33.76.
- **Pumps for reflux and for what is pumped around, spare pumps, part load, fans, and the height of a unit.** None of them is here.

## Said openly

- **The rule's water was not the water that FORL used at first.** The rule asks for FrankenSim's IF97, and the first version took SR1-86. The second calculation used the same equations, so for water it had checked nothing: it agreed to 2 parts in 10^15, and that was the hint. FORL now has IF97's density and heats. A script with the heats of SR1-86 then came out 1.6 in 10,000 away for the cooling water, more than the rule allows, because the two standards differ that much there. So the script has IF97 written anew from the standard's own table. One of FORL's own tests held the cooling water against SR1-86 too and failed for the same reason, with a limit of 1 in 10,000 that I had set myself. It now closes the books with FORL's water to 1 in 10^9 and holds the other standard within 2 in 10,000. No number of the forecast depends on any of this.
- **A NaN used to pass for a small gap,** because every comparison with one is false. The day's checker and eight of the twin's scripts would have let one through when they compare a day. They count it as a gap without end now, and none of them found one when it ran again. No day file of this bead or of the three before it holds a NaN. A script's check of its own table is another comparison. With `nan` planted in the first and the last number of each table, 48 scripts accepted at least one of the two. This bead's script was one of them and is mended. The other 47 still compare the old way, among them some of the eight. None of the 109 tables that they read or write holds one either.
- NETL's table for plant B11A has slipped by one row. Its own total proves it. Both ways of reading it are judged above.
- The rule promises to tell FORL's pumps beside two of the gas plant's paper. The paper prints no pressure before them, so that cannot be done.
- The coolers behind the amine regenerator are not counted as exchangers on the way of a pump.
- While NETL's loads were read for the judgment, the rest of plant B11A's table and part of B12A's were seen. They cannot judge anything blind later.
