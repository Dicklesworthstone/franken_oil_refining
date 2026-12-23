# RC-19: hundreds of plant-years against an operator who tries anything

**Not final: the bead is open.** A reader with no part in the work compared these notes with the code and found that they claimed more than
the tool checks. The text below is corrected. The gaps will be closed and the years played again:

- In the 176 random years whose seats answer in rounds, refused moves were not compared with the state before. In the other 144 they were.
- The refusal that failed the first run of these years is not stored as a case.
- The verdict on refused standing orders covers about twenty reasons with one sentence, because the tool sees only the code 702.
- `LessThanOneReaction` looks at the carbon that is left after the reaction, not at the charge. On this plant that is the same. For another
  card it can be wrong.

Commit `844f46d49a59d1850a35656ace0cb5c97fff713e`, x86-64 Linux (128 threads, shared with other work), on a clean clone.
The plant, its prices, cargoes and outages are made up.

| Criterion | Where it is shown |
|---|---|
| 300 plant-years of the random operator with every invariant checked; every stop has a cause and a verdict | `seasons.csv`: 320 years of the whole season and 320 of the bare plant, and ten each of four casts. No season stopped. The stops found on the way are in the table of cases below |
| The stop at step 4,337 is explained | A rightful refusal with the wrong words. The charge held 9 umol of carbon, and one reaction takes 24. It said that the oil had the wrong ratio. It now says `LessThanOneReaction`, still with code 105, and the plant idles |
| Step cost in month 12 against month 1, for each part of the step | `cost.csv`, and the last two sections below |
| Every failure found is a stored, minimal, replayable case | `tests/fixtures/endurance/`, replayed by `the_stored_cases_do_not_stop` |
| Runs, causes met, causes met once and their ratio, for the first 30 days | 320 runs met 0 causes of a stop, 0 of them in one run only: 0/320. They met 33 reasons for a refusal, 0 in one run only: 0/320 |
| A planted low cap is a stop at that cap, by name | `a_low_cap_is_a_stop_at_that_cap_by_name`, for all six books. Five of them stop the season. A full book of orders refuses the next order |

`test_rc_19_fuzz.txt` is the test record: 6 of 6 passed, among them 1,000 short random seasons and 1,000 short random runs of the bare
plant. On the same commit the whole workspace passed, 2,857 tests, and so did the 7 lints. `e2e.txt` is the printout of the years.

**What was checked.** After each of the 5,956,800 hours: the balance of every element and of the energy to the last unit, no stock below
zero, and no wake missed. In 144 of the random seasons each refused move was compared with the state before it. Every sixth hour the digests of
the stocks, the state and the world were made again, but not those of the unit's hours, the releases and the books, which are chains: 1,159,095 times in all. 22 seasons were
played a second time from the list of their moves and ended in the same digest.

| Who | Years | Moves that ran | Refused | Stops | ms an hour in month 1 | in month 12 |
|---|---|---|---|---|---|---|
| random | 320 | 316,591 | 293,023 | 0 | 3.17 | 42.32 |
| bare | 320 | 950,988 | 2,853,355 | 0 | | |
| scripted | 10 | 12,124 | 514 | 0 | 1.88 | 3.63 |
| idle | 10 | 0 | 0 | 0 | 1.66 | 2.98 |
| planner | 10 | 14,161 | 0 | 0 | 2.97 | 15.99 |
| holder | 10 | 10 | 0 | 0 | 2.20 | 3.49 |

"Bare" is the plant without prices, seats and clocks, stepped by an operator who does not know how to run one. Most of
its hours were refused, and the plant then idled for that hour. The time includes answering the
moves, on a machine that did other work at the same time, so only the ratio counts.

**What it found.**

| Case | What | SHA-256 |
|---|---|---|
| `same_mode.case` | A mode that the unit already runs in stopped the season. Defect, fixed | `212f2b4661b7ad54` |
| `full_tanks.case` | A ship of which nothing fits into the full tanks stopped the season. Defect, fixed | `77222b7c2c95204d` |
| `less_than_one_reaction.case` | The stop at step 4,337. A rightful refusal with wrong words, reworded | `3873e0feea45b4b4` |

The random seasons met 34 reasons for a refusal and the bare plant 18. Each has a verdict in
the table `JUDGED` of the tool, and a reason that is not in the table fails the run. The first run of these 680 years failed so:
one hour of one bare plant was refused because its product missed the band of hydrogen to carbon. The charge held oil for 4.6
reactions and 3 of them ran. Whole reactions miss the band when there are so few of them, and the refusal is right. Only charges of
less than ten reactions get that verdict, so that a larger one would still fail the run.

**How full the books were.** The sizes are set from the length of the season. In 320 random years the fullest were:
wakes ahead 18.8%, order receipts 16.6%, wake receipts 13.2%.
With the runtimes' own default sizes, 4,096 order receipts and 8,192 wake receipts, the fullest years would have stopped.

**Why an hour in month 12 takes so much longer.** Every settled instant works on copies, so that a refusal changes nothing, and digests the host with
all its books. Both grow with every order, wake and reading. For random season 1, in microseconds:

| Part | After month 1 | After month 12 |
|---|---|---|
| Copy the tanks and units | 4.4 | 25.2 |
| Copy the events | 77.4 | 266.4 |
| Copy the host with all its books | 28.3 | 1,569.5 |
| Of that the season's plant | 0.4 | 2.8 |
| Of that the season's controls | 0.1 | 1.0 |
| Make the host's digest | 113.6 | 4,882.6 |

An hour digests 172,535 bytes in month 1 and 2,081,756 in month 12, in 395 and 454 pieces. What grows most:

| Digest | Bytes an hour, month 1 | Month 12 | What piles up in it |
|---|---|---|---|
| `forl.native-wake.runtime.provisional.v1` | 6,164 | 1,377,396 | receipts of the wakes |
| `forl.native-order.runtime.provisional.v2` | 667 | 374,969 | used order numbers, notices given so far |
| `forl.observe.channel-state.provisional.v1` | 5,667 | 128,052 | readings of every gauge |
| `forl.provisional-season.control.v1` | 7,769 | 70,271 | loads and day closes that the controls remember |
| `forl.provisional-host.driver.v1` | 1,549 | 18,593 | the host's list of daily closes |
| `forl.provisional-season.plant.v1` | 9,150 | 15,857 | runs, landed cargoes and prices so far |
| `forl.provisional-season.exogenous.v1` | 259 | 5,904 | cargoes, outages and prices so far |

RC-18.4 is to end this growth. The last four of its histories are not on that bead's list.

**Planted faults.** `planted.txt` has 25, each caught, among them the theft of one grain from a load. An earlier version had one that no test
caught, and rightly: a move works on a copy, so setting a refused rate on that copy does no harm. It was replaced by one that also publishes the copy.

What this does not show:

- How often a real plant would stop. The operator is no refiner, and nothing here was measured in a refinery.
- That rarer stops do not exist. 320 years without one bound the rate below about 1 in 107 years at 95% confidence, for this plant and this
  operator. RC-30 looks for rarer ones.
- Late causes. The ratio above looks at the first 30 days only, and the known stop came in month 6.
- An ARM machine. The years ran on x86-64 only.
