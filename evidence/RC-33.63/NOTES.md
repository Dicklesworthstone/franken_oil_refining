# RC-33.63: the crude is warmed by what leaves the towers, and one number for all exchangers does not foretell how much

**Both forecasts fail.** A train in which every exchanger has the same number of transfer units, set on a refinery in Gothenburg, puts the crude before Suez's heater at 165 °C, where the plant prints 253 and 15 K were allowed. Set on Suez, it puts a South African design at 243 °C, where its table prints 224. It beats all four rivals there and still misses by 19 K. So the train is level 1. FORL's refinery uses it all the same, with both misses beside it: its crude now comes to the heater at 239.6 °C instead of 30, and both heaters together give 89 MW instead of 259.

Recorded on 2026-12-25 (UTC) on x86-64 Linux, on a clean clone of commit `d41e135f8128b52195460a7d0051cf5e8be6da13`. The whole workspace passed on the same host on `abc7774a`, which has the same code of this bead (3,354 tests, 0 failed). Nothing of this bead ran on aarch64: the build host for it had no space left.

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 5 are carried out as written, and a failure is reported as a failure | Met. 1, 2 and 3 fail, 4 holds for Suez and fails for South Africa, 5 holds. The second law of amendment 1 fails too | `test_preheat_train.txt`, `judged.md`, `log.jsonl` |
| Every number in the library has its source or is called a fit, and every figure used stands in the figures' table with its page | Met: one number is a fit, the transfer units. 220 figures of the three refineries are new | `labels.txt`, `check_figures.txt` |
| FORL's refinery from crude and its day for a scene have the train, and no older number is left standing in the documents beside a new one | Met | `refinery.txt`, `e2e_rc_33_crude_day.txt`, `docs/twin.md` sections 3 and 6 |
| `docs/twin.md` says which arrangement is the plant's, which is FORL's own, and what the train leaves out | Met | `docs/twin.md`, "What warms the crude before its heater, foretold for two refineries" |

## The judgments

| | Found | Allowed | |
|---|---|---|---|
| 1. Suez, heater's inlet, first law | 87.6 K too low; rivals 62.0, 55.5, 87.3, all closer | 15, and better than all | fails |
| 2. Suez with a stabilizer | 87.4 K too low; the same test as 1 | 15 | fails |
| 3. South Africa, first law | 19.3 K too low; rivals 32.9, 21.6, 31.8 | 15 | fails |
| 4. Heat of each exchanger, first law | Suez 38.3 in 100 (equal heats 44.7), South Africa 49.2 (62.4) | 40, and better than equal heats | holds, fails |
| Amendment 1. South Africa, second law | 18.9 K too high; rivals 29.1, 77.1, 22.8, 19.3 | 15, and better than all four | fails |
| Amendment 1. Heat of each exchanger | 44.1 in 100 (63.2) | 40 | fails |
| 5. FORL's refinery | 0 J left over, 528 comparisons without a crossing, second calculation within 0.0034 K at 528 temperatures | 0 J, none, 0.01 K | holds |

`day_fault` and the other faults in `log.jsonl` show that the checks find a temperature that is wrong by 0.02 K.

## What was changed or found after the rule was written

- **The bead is younger than its judgment.** The bead tool was lent to another session of this project. The rule, the forecast and the amendment were stamped by DigiCert and FreeTSA instead, each before the answers that it speaks of were opened, and posted unchanged later. Each `.tsr` file here is the answer of one authority to the SHA-256 of the file before it.
- **There are two laws because the first one failed.** Amendment 1 set the number on Suez before anything of South Africa was opened. It also takes the crude's heat in each part of the train from what the hot streams lose there.
- **Seven corrections stand in `judged.md`:** a wrong explanation in amendment 1, a wrong "most of them", a rival that can be counted in two ways, another that also beat the first law, a pumparound that is left out, whose number FORL uses, and what the state file's limit for heats is counted on.
- **The South African thesis prints two temperatures** for the judged place, 223.9 °C in the table that the rule names and 244 °C in its text.
- **The residue goes hot to the vacuum tower's heater.** The first form of this charged that heater with the vacuum tower's own cuts, in which the lightest traces are joined. The day's checker found the gap, 2 parts in 10^8 of the residue's heat.

## What this does not show

- **How warm a real crude gets.** The number missed the only plant that it was tried on by 19 K. That plant is a design.
- **Whether Suez's temperatures were measured.** The authors simulated that plant before they printed its streams, and do not say how much of the table is calculated.
- **An arrangement that a plant has.** In FORL's refinery all the crude meets each hot stream once, the coldest first. Real trains split the crude and pass a hot stream twice.
- **The size, the shells, the dirt or the pressure drop of an exchanger,** nor crude that begins to boil in the last ones.
- **Fuel.** The 12.3 t/h of methane are the least that would give the spared heat. How much a heater burns depends on its stack, which is not here.
