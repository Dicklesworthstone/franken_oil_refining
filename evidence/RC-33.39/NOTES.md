# RC-33.39: a gas turbine, foretold two years ahead

The forecast fails, by a thousandth of a kelvin, and the gas turbine stands at level 1. Two numbers of one machine in Turkey were fitted to its hours of 2011 to 2013. The forecast for 2014 and 2015 was posted on the bead before their answers were read. It misses the electricity by 1.42 and 1.85% of the year's mean (root mean square), where 3% was allowed, and the exhaust by 5.001 and 4.661 K, where 5 K was allowed in each year.

Tested on 2026-12-23 on x86-64 Linux, on a clean clone of commit `a4a7d69772bcebeaab98c514837e19713039940a`. The whole workspace passed on commit `477efa1`, whose files are the same except for the bead export (2,945 tests, 0 failed). It was not run on aarch64. The tests pass when the numbers are those that the documents state, so a green test here means that the forecast still fails by as much.

| Criterion | State | Where it is shown |
|---|---|---|
| The rule stands on the bead before any hour is read, and the forecast with its SHA-256 before the answers of 2014 and 2015 | Met: rule 21:15:09 UTC, amendment 21:30:12, inputs of 2014 and 2015 read 21:30:40, forecast posted 21:32:04, answers read 21:33:16, all on 2026-12-23. SHA-256 `f2e04a71635c655cbe85818dad5ce93c1198daaaa485cdc58f12a209c888de06` | The bead and its comments. `digest.txt`: the file in the repository still has it |
| Every constant of the kernel is labelled with its source, none is missing | Met | `labels.txt` |
| The test calculates the posted forecast again, holds the score of both years with every rival, and shows that the heat of fuel and air equals power plus exhaust | Met | `test_gas_turbine.txt` |
| A second calculation in Python, which shares no code with FORL, gives the same numbers, and the largest difference is stated | Met, with one thing to know: the posted forecast was calculated by the script with NASA's gas records, and FORL has FrankenSim's. The script finds all 1,455 posted hours again, 0 differ. With FrankenSim's records it gives FORL's numbers within 0.0001 K and 0.0001 MWh at the 59 hours of the log. FORL is apart from the posted forecast by at most 0.127 K and 0.068 MWh | `test_gas_turbine.txt`, `e2e_rc_33_gas_turbine.txt`, `log.jsonl` |
| The end-to-end script passes from a clean clone and writes one JSON line per number | Met for every 25th of the foretold hours, 118 numbers, and 24 verdicts. All 2,910 numbers are compared in the test | `e2e_rc_33_gas_turbine.txt`, `log.jsonl` |
| `docs/twin.md` states the result against the rule, and the level follows the rule | Met: level 1 | `docs/twin.md`, "A gas turbine, foretold two years ahead" |

## Numbers

Root mean square misses on every tenth hour, 716 of 2014 and 739 of 2015.

| Who | Electricity 2014, MWh | Exhaust 2014, K | Electricity 2015, MWh | Exhaust 2015, K |
|---|---|---|---|---|
| **The law, two fitted numbers** | 1.891 | **5.001** | 2.480 | 4.661 |
| The law of the first rule, three fitted numbers | 1.515 | 5.005 | 1.793 | 4.666 |
| Straight line in seven inputs, eight fitted numbers | 1.152 | 5.386 | 2.049 | 6.180 |
| Copy of the most alike hour | 2.606 | 3.864 | 3.598 | 4.184 |
| Straight line in the best single input | 2.408 | 4.679 | 2.060 | 5.651 |
| Mean | 13.536 | 5.096 | 16.095 | 5.617 |

## The miss is thinner than the choice of gas tables

| Calculation | Exhaust 2014, K | Exhaust 2015, K |
|---|---|---|
| **Posted forecast, NASA's records. This one is judged** | **5.001** | 4.661 |
| FORL's kernel, FrankenSim's records, the same two numbers | 4.905 | 4.565 |
| FrankenSim's records, two numbers fitted with them | 4.997 | 4.657 |
| NASA's records, every hour instead of every tenth | 5.020 | 4.681 |

The last three were calculated after the answers were known. The level is 1 in each of them, because the copy and the line in one input come nearer to the exhaust of 2014.

## Other numbers

On the years of the fit the law misses by 1.718 MWh and 1.921 K. With the other reading of the pressure it would miss 2014 and 2015 by 2.699 and 3.493 MWh, with polytropic efficiencies by 1.839 and 2.415 MWh and by 4.924 and 4.563 K.

On all 36,733 hours, fitted and judged anew: 1.843 and 2.447 MWh, 5.020 and 4.681 K.

## The rule was amended once

The first rule fitted three numbers. On the years of the fit the compressor's efficiency ran to 1.0, a compressor without losses. Before any input or answer of 2014 or 2015 was read, the rule was changed on the bead: the compressor's efficiency comes from a published chart, 0.89, and two numbers are fitted. That made the law worse on the years of the fit. The law of the first rule was posted and judged beside it, and it fails too.

## What was looked at after the answers were known

- From the first hours of 2014 to the end of 2015 the plant's exhaust is 4.58 and 4.27 K hotter than the law says. In each of the three years before, the mean miss is within 0.3 K.
- A gas 6.5 K hotter before the turbine than the record says would bring both answers back to 1.9 K and 2.0 MWh. A turbine that has lost 0.7 points of efficiency would explain the exhaust but miss the electricity by 3.6 MWh.
- The record does not say what changed.

## What this does not show

- **Anything about fuel.** The record has none. The law's fuel, air and exhaust flow follow from the fitted numbers and were compared with nothing.
- **Another machine, or a refinery's.** The numbers belong to this one.
- **That physics beats a straight line.** For the electricity a line with eight numbers is nearer in both years. The law needs two numbers and gives more than the two answers.
- **The compressor's true efficiency.** The record cannot tell it from the machine's size.
- **Guide vanes, starts, stops, cooling air, and the carbon monoxide and nitrogen oxides** of the same record.
