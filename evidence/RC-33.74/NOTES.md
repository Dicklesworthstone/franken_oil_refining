# RC-33.74: machines move FORL's gas

**The judgments on real machines fail, but for the one against the rival.** FORL asks for 16 in 100 more power than the maker of two hydrogen compressors calculated, where 10 were allowed. The same machines with the efficiency of the other kind would be 42 in 100 off. So pistons stand at level 1. Nothing blind judges the turbo machines, so they stand there too.

Recorded on 2026-12-25 (UTC) on x86-64 Linux, on a clean clone of commit `021cf23956c62dc8d89648893c626922fc8757de`. The whole workspace passed on the same host on `24d1e374`, which has the same code (3,605 tests, 0 failed). Nothing of this bead ran on aarch64: the build host for it had no space left.

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 8 are carried out as written, and a failure is reported as a failure | Met. 1, 2 and 4 fail | `judged.md`; `rule.md` and `forecast.md` with their stamps; `test_gas_machines.txt`; `machines_log.jsonl`; `older_numbers_moved.txt`; `time.txt` |
| FORL's powers for the judge's machines are stamped before any power of the article is read | Met | `opened.txt`, beside the time in `forecast.md.digicert.tsr` |
| Every number in the library has its source or is called invented, and every figure used stands in the figures' table with its page | Met. Articles on the web have no pages; there the table names the picture | `labels.txt`, `check_figures.txt` |
| The documents no longer say that no compressor is counted, and say what still is missing: pumps, fans, motors | Met | `docs/twin.md`, the row "Machines that move gas" and "Machines move FORL's gas" |

## The judgments

| | Found | Allowed | |
|---|---|---|---|
| 1. Eleven powers of the maker, root mean square | 15.95 in 100 | 10 | fails |
| 2. Three suction pressures | 13.97 in 100, in the right direction | 10 | fails |
| 3. Beside the efficiency of a turbo machine, over the rows of 1 | 15.95 against 42.04 | FORL smaller | holds |
| 4. The turbine's law of RC-33.73 on a fifth machine, two times | +62.9 and +66.1 in 100 | 10 | fails |
| 5. Books, 24 hours: power against the heat that the gas gains, steps in order, the sum | 1.1e-15 of it | 1e-9 | holds |
| 6. Second calculation, the day: 1,920 numbers | 3.6e-06 K, 2.2e-08 | 0.01 K, 1e-4 | holds |
| 6. Second calculation, the judges' machines: 40 numbers | 9.2e-06 K, 1.4e-06 | 0.01 K, 1e-4 | holds |
| 7. Older numbers that moved, 290,280 in all | 0 | 0 | holds |
| 8. Time for the 24 hours | 1.04 times (1.09 and 0.98 in the two turns, processor time 1.04) | 1.10 times | holds |

`machines_log.jsonl` shows that the checks find what is planted: a power of the second calculation's table that is wrong by a millionth, a machine that takes 1 in 10,000 more power than its gas gains, and a step that takes 1 in 1,000 more.

## The order in which things happened

| UTC, 25 December 2026 | |
|---|---|
| 21:42:15 and 21:42:16 | The rule is stamped |
| 21:42:51 to 21:45:06 | The settings that the rule names are opened: pressures, flows, the maker's assumptions, the state before the Oklahoma machine and its gas, the gas plant's rich gas and the steam of its turbine |
| 21:47:26 and 21:47:27 | The forecast is stamped |
| 21:47:40 to 21:48:07 | The powers and the temperatures behind the machines are opened |

`opened.txt` lists what the program showed and when. The article's table, both charts and the table from Oklahoma are pictures. Their covered parts were cut away or painted over before anybody looked, and the times stand in the same file.

## What this does not show

- **Why the maker's powers are lower.** His table shows no trace of the assumptions that the article names for it: all its rows need 104 to 106 hp for a million cubic feet a day, the machine as it stood included. The article does not print his efficiency.
- **That any of these powers was measured.** The maker calculated them. The forecast says so, and level 3 was out of reach from the start.
- **How good the turbo machines are.** Their 0.74 is a patent's word for what is widely available. The efficiency of the machine in Oklahoma had leaked before the rule, so it judges nothing here.
- **What a gas loses on its way.** Pressures before and behind the machines are copied from the plants on which FORL's units are set, and they do not all fit together.
- **Electricity.** The machines' power is set against that of the turbine, shaft against shaft. Motors and generators are not here, nor pumps and fans.
- **Water and argon.** The rule says how to count them. None of the eight gases holds any, so that part was never needed.
- **The heat of the drums.** The books of the network keep the compressors between the reformer's drums and in the gas plant in one number with their coolers, as before. The machines stand beside the network, and nothing is counted twice, because no stream takes their power.

## Said openly

- Before the rule, summaries of web searches had leaked the efficiencies of three other compressors, that of the machine in Oklahoma among them. After it, the name of an option leaked that its motors have 5,500 hp. The forecast names both.
- Of the gas plant's paper the settings of its turbine were opened too, which the rule does not list.
- The forecast says that the turbine's law would fail in Oklahoma.
