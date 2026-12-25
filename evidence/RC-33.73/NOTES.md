# RC-33.73: FORL's steam turns a turbine before it heats

**The three judgments on real machines fail.** Of four machines whose power was foretold, two are hit within 1 and 8 in 100, and two come out about twice too strong. One share of the ideal power for all does better than the law. So the turbine stands at level 1.

Recorded on 2026-12-25 (UTC) on x86-64 Linux, on a clean clone of commit `b33b04382779b1c3a22a98622bcfc9d3c595d6e8`. The whole workspace passed on the same host on `c9861fb4`, which has the same code (3,592 tests, 0 failed). Nothing of this bead ran on aarch64: the build host for it had no space left.

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 7 are carried out as written, and a failure is reported as a failure | Met. 1, 2 and 3 fail | `judged.md`; `rule.md` and `forecast.md` with their stamps; `test_steam_turbine.txt`; `turbine_log.jsonl`; `older_numbers_moved.txt`; `time.txt` |
| FORL's four powers are stamped before any power or efficiency of these machines is read | Met | `opened.txt`, beside the time in `forecast.md.digicert.tsr` |
| Every number in the library has its source or is called invented, and every figure used stands in the figures' table with its page | Met | `labels.txt`, `check_figures.txt` |
| The documents no longer say that the steam is left without use, and say what still is missing: the machines that use the power | Met | `docs/twin.md`, the row "Steam turbine" and "FORL's steam turns a turbine before it heats" |

## The judgments

| | Found | Allowed | |
|---|---|---|---|
| 1. Taranto's two machines, root mean square | 71.46 in 100 | 10 | fails |
| 2. The mill's two generators | 62.88 in 100 | 10 | fails |
| 3. All four, beside 73.9% for each | 67.31 against 58.68 | FORL smaller | fails |
| 4. Books, 24 hours: heat before the turbine against power and heat behind | 8.2e-15 of it | 1e-9 | holds |
| 4. Steam made against steam fed, condensed and sent to the condenser | 1.7e-16 of it | every kilogram | holds |
| 5. Second calculation, the day: 22,968 numbers | 0.0039 K, 8.1e-05 | 0.01 K, 1e-4 | holds |
| 5. Second calculation, the machines: 37 numbers | 5.2e-6 | 1e-4 | holds |
| 6. Older numbers that moved, 289,224 in all | 178 in what the rule names, 0 elsewhere | 0 elsewhere | holds |
| 7. Time for the 24 hours | 0.95 times (0.92 and 0.98 in the two turns, processor time 0.98) | 1.10 times | holds |

`turbine_log.jsonl` shows that the checks find what is planted: a power of the second calculation's table that is wrong by a millionth, a part of the turbine that gives 1 in 10,000 more power than its steam loses, and a boiler that makes 1 in 1,000 more steam than its fire gives.

## The order in which things happened

| UTC, 25 December 2026 | |
|---|---|
| 20:15:53 and 20:15:54 | The rule is stamped |
| 20:16:11 to 20:16:32 | The settings that the rule names are opened: steam, flows, pressures, the mill's nominal power and its generators' efficiency |
| 20:18:10 | The forecast is stamped |
| 20:18:17 | The four powers are opened |
| 20:27:32 to 20:27:39 | The temperatures of Taranto's mains and the efficiency in the ReCAP report are opened, for the comparisons that are only told |

`opened.txt` lists what the program showed and when.

## What this does not show

- **Why the mill's first turbine is so weak.** Its power, its efficiency and the steam behind it agree with each other. The law would need a machine of more than 54 MW at a low load for it. Which of the printed numbers is the odd one is open.
- **That the law is right for Taranto's machine with a tap.** With other flows it would come within 7 in 100. That was found after its power was known.
- **That the machines ran as their files say.** Taranto's powers are nominal. The mill's flows were calculated by the paper's authors from their balances. Its pressures, temperatures and the generators' powers count as measured, since the paper says that its operating data were collected at the plant.
- **A refinery's own steam balance.** FORL's three mains were not held against a plant. The low one is about 70 °C colder than Taranto's, because FORL's boilers start 100 °C lower.
- **Steam beyond a part's greatest flow.** The rule left this open. In FORL a valve takes it around the part. A real turbine would close its own valves, or the boilers would make less.
- **The heat of the bearings.** It counts as if the steam had lost it, so the steam behind each part is a little too cold.
- **What the power is used for.** No pump, compressor or blower of FORL's refinery takes it yet, and no generator turns it into electricity.
