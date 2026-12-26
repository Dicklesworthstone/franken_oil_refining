# RC-34: an agent runs the refinery from crude for a month

Commit `f30b4a560c9703844935f84f950842f4d1a93a48`, x86-64 Linux (128 threads, shared with other work, load average 80 to 115), release build for the runs and the
development profile with optimisation 1 for the tests.

| Criterion | Where it is shown |
|---|---|
| One command plays three months of 30 days with four managers; no atom and no joule is missing | `months.jsonl`: 12 months, `missing_nmol` and `missing_j` are 0 in all |
| The usual hour is the example's own, to the last quantum | `test_refinery_month.txt`: `the_whole_refinery_is_one_unit_for_as_many_hours_as_its_crude_makes` compares ten hours with ten times each stream of the month's usual hour. That this hour is the one that `crude_refinery` settles by itself, stream by stream, is the test `the_usual_hour_is_the_example_s_own`, which an independent reader found missing (`461546c2`) |
| A setting outside a unit's model is refused with unit, variable and range, and the old one stays | `less_diesel_makes_more_heavy_oil_and_too_little_or_too_much_is_refused`, `too_little_catalyst_for_the_oil_is_refused_by_name` in forl-flowsheet's `crude_refinery`, `a_manager_is_told_why_the_refinery_or_the_jetty_refuses`; `settings.jsonl` has 6 refusals |
| Same seed and moves, same digest; also after a restore halfway | `a_month_closes_to_the_last_atom_and_joule_and_plays_the_same_twice`, `a_month_that_is_restored_halfway_ends_the_same`; `play.txt`, the repeated month |
| A player over two pipes asks, sets, sells and reads refusals | `play.txt`: a Python program over real pipes, 8 checks |
| Somebody who did not write it plays a month from the printed help alone | `reader.md`: two agents did, one after the other. Each earned more than the best simple manager in its best of three attempts at the same month. So from the second attempt on they knew its prices, and the first attempt earned less than the manager that changes nothing (17.2 million; the message of commit `f30b4a56` leaves that out). They found nineteen faults, one of them a lost sale. What was done about each stands there |
| Seconds for a setting and a month, the range of each setting, the power left over | below |
| Contracts, README and CHANGELOG | in the commit named above |

**Seconds.** Starting the program and settling one new setting takes 34 s on one core (median of three, `seconds.txt`). With its settings known, a month
is quick, and too quick to be seen beside the settling on a busy host: three months with four managers each took 6.0 s more than none, then 2.6 s more, then 4.1 s
less. RC-35's program times each month by itself: 244 ms as usual and 220 ms for the manager that waits for a price
(means over 100 months, `evidence/RC-35`).

**The three settings**, each alone, the other two as usual (`settings.jsonl`):

| | Ran at | Refused at |
|---|---|---|
| Kerosene | 0.80, 0.85, 0.90, 1.10 | 1.12 |
| Diesel | 0.90, 0.92, 1.03 | 0.85, 1.06 |
| Gas oil | 0.80, 0.85, 0.90 | 1.10 |

Every refusal is the hydrotreater's, and each names its limit: gas over oil (Nm3/m3) falls below 156 at 1120/1000/1000, 1150/980/1000, 1200/960/1000; gas over oil (Nm3/m3) rises above 184 at 1000/850/1000; oil over catalyst (1/h) rises above 2.34 at 1000/1060/1000, 1000/1000/1100. Together the settings go further: 1200/950/1000 runs. The steam turbine keeps 11.5 to 12.4 MW after the eight
machines for the gas and the 22 pumps.

**What three months earned**, millions of made-up dollars:

| Month | Idle | As usual | Follows the prices | Waits for a price |
|---|---|---|---|---|
| 1 | 2.859 | 12.512 | 13.867 | 14.729 |
| 2 | 0.730 | 17.390 | 19.153 | 19.917 |
| 3 | 3.315 | 16.266 | 17.811 | 18.507 |

What this does not show:

- That a real refinery earns or runs so. No plant has checked the whole (level 1), and ships, tanks, prices and the jetty are invented.
- That the products would sell. Nobody looks at their quality. So more kerosene always pays, and no manager here changes its setting once.
- How the help reads to a third person, after the mends that the second one asked for.

An independent reader checked these notes, the code and the documents, without running the program. What it found wrong was mended in commit `461546c2`; the test
record is from that commit, everything else from the one named at the top.
