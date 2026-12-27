# RC-33.83: the cold that cooling water cannot give, a loop of propane

**Six of nine judgments held, and both new rows stand at level 1.** The law of the compressor foretold the electricity of two measured heat pumps within 5.38 and 12.97 in 100 where 15 were allowed, and in Aachen it knows more than one fixed efficiency. Thirteen machines of a maker's list are missed by 23.80 in 100 where 10 were allowed, and three simpler guesses do better there. The propane's heat misses the water's by 7.43 in 100 where 5 were allowed.
**The refinery's two places that are colder than its cooling water have a taker now.** In the usual hour a loop of propane takes 1.94 MW there with 447 kW of electricity. Nobody has measured such a loop beside FORL's.

Recorded on 2026-12-27 (UTC) on a clean clone of commit `d7b41e11165a9e933f4de39119ee6140cfa6aaa3` on x86-64 Linux. The tests, the day, the year and the end-to-end script also ran on aarch64 macOS, on the same commit. The whole workspace passed on aarch64 on `d4f8ca6f`, which is this stack with RC-33.86 on top (3,799 tests, 0 failed). On x86-64 the push gate ran the tests of the changed crates and of all that depend on them, on this very commit.

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 9 are carried out as written, and a failure is reported as a failure | Met. 1, 3 and 5 fail | `judged.md`; `rule.md` and `forecast.md` with their stamps; `judge_output.txt`; `test_cold.txt`; `cold_log.jsonl`; `older_numbers_moved.txt`; `aarch64_time_pairs.txt` |
| The forecast for all three sets is stamped before any power, efficiency, heat or enthalpy in them is read | Met | `forecast.md` with its stamps, and the times in `opened.txt` |
| No heat of the refinery that needs something colder than water is left without a machine, and no document says any more that refrigeration is missing | Met | `cold_state.txt`; `test_cooling.txt`; `examples/cooling/mod.rs`; `docs/twin.md`, "Cold that water cannot give: a loop of propane" |
| The documents say what is still missing: more stages, cold given back, a machine of the right size, and that the 5 K are invented | Met | the last lines of the same section, and its table of what-ifs |

## The judgments

| | Found | Allowed | |
|---|---|---|---|
| 1. The propane's heat against the water's, 170 of Aachen's 195 states | 7.43 in 100 | 5 | fails |
| 2. FrankenSim's propane against REFPROP, 195 states: heat, work, both boiling temperatures | 1.43 and 0.68 in 100, 0.195 and 0.050 K | 2 in 100, 0.5 K | holds |
| 3. Thirteen machines of a maker's list | 23.80 in 100 | 10 | fails |
| 4. The two measured machines: Aachen, Barcelona; the scatter in Aachen against that of one number | 5.38 and 12.97 in 100; 2.61 against 3.60 | 15; smaller | holds |
| 5. Against three guesses, on the maker's list | 23.80 against 10.23, 21.22 and 10.10 in 100 | FORL smaller than all | fails |
| 6. Books of the loop in 24 hours and in 8,644 hours of the year; the machine beside Carnot's | 2.6e-12 and 6.5e-13; at least 1.955 times | 1e-9; 1 | holds |
| 7. Second calculation: 720 numbers of the day, 120 hours of the year; tower, condenser and loop together in 119 hours | within the limits; the fans at most 1.4e-03 apart | 2e-3, 0.05 K; fans 3e-3 | holds |
| 8. Rows of the day that moved | 527 of 300,624, all of the cooling water, its tower and pump, or sums with them; 744 new ones | only those | holds |
| 9. Time for 24 hours, three pairs on one host | 0.965 | 1.1 | holds |

The day's digest is `51bf8c58824b99aa7f6271c45ac86eed594bbddfa76f355f5445c1e2f12a81a2` on x86-64 and on aarch64. The year's output is byte for byte the same on both.
`judge_output.txt` is what the stamped judge printed on the stamped forecast. FORL's library gives the same efficiencies, works and heats as that forecast (`test_cold.txt`).

## The order in which things happened

| UTC, 26 December 2026 | |
|---|---|
| 19:08:35 to 19:49:26 | The law is opened, and of the three sets only settings: pressures, temperatures before the machines, flows, speeds, and how uncertain the meters are |
| 19:37:18 | FORL's law runs on the real settings once, for the range of the law and to see how well a test of its shape can tell a true machine from a flat one. No answer is read |
| 19:50:38 | The rule is stamped, with the digests of the three programs that part, foretell and judge |
| 19:51:43 | The forecast is stamped, 10,319 states |
| 19:51:56 | The answers of all three sets are taken out, and the stamped program judges |

## What this does not show

- **The refinery's loop against a real one.** Nothing measured stands beside it. Its machine takes in 43 times the vapor of the largest one that judged the law, and a refinery would use another kind of compressor.
- **That the law holds at high ratios of the pressures.** On the maker's list it goes wrong above 8, by 65 in 100 above 12. The refinery's ratio is 2.4.
- **How cold the propane has to be.** That it boils 5 K below the coldest place is invented. With 3 or 10 K the electricity is 413 or 539 kW.
- **That the drum needs no more cold.** The refinery's books of a drum count heat and work together. With the heat that a cooler has taken already and the work of a pump, the propane would have to take 3.7 in 100 more.
- **Stages with a drum between them, cold given back to a feed, oil, leaks and frost.** They are not built.

## Said openly

- **The forecast expected judgment 1 to hold,** and it fails. The authors' own heats from REFPROP miss their water's by 7.9 in 100, so most of that miss belongs to the meters. That does not mend the judgment.
- **A first timing gave 1.264.** During it another calculation of mine ran on the same host. Three new pairs were decided on before any of their numbers was seen, and all pairs are told (`aarch64_time_pairs.txt`, `time_first.txt`). They ran on a draft of this commit whose program writes the same day.
- **Before the stamp another session read the rule** and showed that judgment 4 could be passed by a machine that knows nothing. The test of the shape was added then.
- **Thirteen names of the maker's list are nine sizes,** and two more were left out, because the law was set on machines of their measures.
- **One end-to-end script was broken since RC-33.76.** `rc_33_preheat_train.sh` started its Python program with `-I`, and that program had got a module beside it, which `-I` hides. Nobody ran the script between that bead and this one. It is mended here, its output is in `older_scripts.txt`, and the new test `plant_tables` finds every script that starts a program this way.
- **The older second calculation of the year still fails in the fans' power,** by the limits of RC-33.82 (1.4e-03 where 1e-3 was allowed). The rule of this bead allowed 3e-3 there and said why.
- **The push gate refused this commit twice, both times by its clock.** It stops a test program after 1,200 seconds. On the first host (07:45 UTC on 27 December) that hit `forl-store`'s `bd_034_2_projection`, which puts 10,000 records
  on disk one by one, where a safe write took about 129 ms at that hour. On the second (09:27 UTC) it hit `xtask`'s `bd_024`, which builds while it tests, and builds share eight idle threads there. Neither program had a failed test, and this
  commit touches neither. The gate judged the whole commit again on the second host and passed it at 14:06 UTC (tests: 0 findings in 1,423.8 s).
