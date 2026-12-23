# RC-19: hundreds of plant-years against an operator who tries anything

Commit `90c2260cc235bf664833f3d5a3251572c2f81659`, x86-64 Linux (128 threads, shared with other work), on a clean clone.
The years were played at `cf551c0`, a draft of this commit. At this commit 80 of the 680 seasons were played again, and each came out the
same to the last digest (`replayed.txt`).
The plant, its prices, cargoes and outages are made up.

| Criterion | Where it is shown |
|---|---|
| 300 plant-years of the random operator with every invariant checked; every stop has a cause and a verdict | `seasons.csv`: 320 years of the whole season and 320 of the bare plant, and ten each of four casts. No season stopped. The stops found on the way are in the table of cases below |
| The stop at step 4,337 is explained | A rightful refusal with the wrong words. The charge held 9 umol of carbon, and one reaction takes 24. It said that the oil had the wrong ratio. It now says `LessThanOneReaction`, still with code 105 |
| Step cost in month 12 against month 1, for each part of the step | `shares.csv` and `cost.csv`, and the last sections below |
| Every failure found is a stored, minimal, replayable case | `tests/fixtures/endurance/`, replayed by `the_stored_cases_do_not_stop` |
| Runs, causes met, causes met once and their ratio, for the first 30 days | 320 runs met 0 causes of a stop, 0 of them in one run only: 0/320. The referee gave 25 reasons for their refusals, 0 in one run only: 0/320 |
| A planted low cap is a stop at that cap, by name | `a_low_cap_is_a_stop_at_that_cap_by_name`, for all six books. Five of them stop the season. A full book of orders refuses the next order |

`test_rc_19_fuzz.txt` is the test record: 7 of 7 passed, among them 1,000 short random seasons and 1,000 short random runs of the bare
plant. The whole workspace passed at `3d4f7f3`, 2,877 tests. That is the same code, but for 2 lines of comment in `crates/forl-stream/tests/rc_18_stream.rs`. The 7 lints passed at this commit. `suite.txt` has both logs. `e2e.txt` is the printout of the years.

**What was checked**

- After each of the 5,956,800 hours: every element balances to the last unit, no stock is below zero, and no wake was missed. In the bare
  plant the tool counts what comes in and goes out. In a season the season's own plant and controls count it. The energy balance is the process's own total.
- Every move of the random and the scripted seasons, 622,729 of them. `referee.rs` holds the rules a second time and says, without
  a look at the world's answer, whether the move runs, loses to another or is refused, and with which code. The world's answer was always the same.
  Why a move was refused is told in the referee's words. Many reasons share code 702, and the world's own words are not compared with them.
- That a refused move leaves the tanks, the unit, the controls and the season's plant as they were, by their digests. The books of orders and
  wakes and the gauges' readings are not compared. In 144 random seasons each one was compared with the state before it. In the other 176 the seats answer
  whole rounds. There a round in which nothing ran was compared, and the season was played again without the moves that did not run. All 176
  ended with the same plant.
- Every sixth hour the digests of the stocks, the state and the world were made again, 1,159,095 times in all. The unit's hours, the releases,
  the tanks' histories and the books' histories are chains, which only a second run can make again. 20 random, 2 scripted and 20 bare seasons
  were played again from the list of their moves, and all ended in the same digest.

| Who | Years | Moves that ran | Refused | Stops | ms an hour in month 1 | in month 12 |
|---|---|---|---|---|---|---|
| random | 320 | 316,870 | 293,209 | 0 | 2.49 | 29.15 |
| bare | 320 | 950,988 | 2,853,355 | 0 | | |
| scripted | 10 | 12,136 | 514 | 0 | 2.52 | 5.03 |
| idle | 10 | 0 | 0 | 0 | 2.21 | 4.12 |
| planner | 10 | 14,181 | 0 | 0 | 4.58 | 24.16 |
| holder | 10 | 10 | 0 | 0 | 2.79 | 4.25 |

"Bare" is the plant without prices, seats and clocks, stepped by an operator who does not know how to run one. Of its hours
78% were refused, and the tool then ran the hour with nothing drawn. So these years say more about refusals than about running.
The time includes answering the moves, on a machine that did other work at the same time, so only the ratio counts.

**What it found**

| Case | What | SHA-256 |
|---|---|---|
| `same_mode.case` | A mode that the unit already runs in stopped the season. Defect, fixed | `212f2b4661b7ad54` |
| `full_tanks.case` | A ship of which nothing fits into the full tanks stopped the season. Defect, fixed | `77222b7c2c95204d` |
| `less_than_one_reaction.case` | The stop at step 4,337. A rightful refusal with wrong words, reworded | `3873e0feea45b4b4` |
| `less_than_ten_reactions.case` | A refusal of the bare plant that nobody had judged. It failed the first run of the years. Rightful | `e0e7bd17d86b6d09` |

The random seasons met 26 reasons for a refusal, in the referee's words. The bare plant has no referee. It met 18 reasons, and each has a
sentence in the table `JUDGED` of the tool that says why it is right. A reason without one fails the run. The last case above did so: the
charge held oil for 4.2 reactions, 3 of them ran, and what was left missed the band of hydrogen to carbon. Whole reactions miss the band when
there are so few of them. Only charges of less than ten reactions get that verdict, so that a larger one would still fail the run.

**How full the books were.** The sizes are set from the length of the season. In 320 random years the fullest were:
wakes ahead 18.8%, order receipts 16.6%, wake receipts 13.2%.
The runtimes' own default sizes are 4,096 order receipts and 8,192 wake receipts. The fullest years wrote 8,761 and 18,505.

**Why an hour in month 12 takes so much longer.** Every settled instant works on copies, so that a refusal changes nothing, and digests the host with
all its books. The books grow with every order, wake and reading. A debugger stopped random season 1 250 times in month 1 and 218 times
in month 12, 0.07 s after it had let it go, without the checks. The script that does so is not in the repository. Each stop counts for the outermost part it was in. So the shares add up to the hour. `shares.csv` has the same for season 2. The hour took 1.73 ms
in month 1 and 22.47 ms in month 12. A share is good to about 6 points.

| Part | Month 1 | ms | Month 12 | ms |
|---|---|---|---|---|
| Run the unit, move stock, read the gauges | 47% | 0.81 | 9% | 1.96 |
| Copy the list of events and make its digest | 32% | 0.55 | 6% | 1.24 |
| Digest the wakes' books | 2% | 0.04 | 29% | 6.49 |
| Digest the orders' books | 0% | 0.00 | 5% | 1.03 |
| Digest the rest of the host, and each gauge's readings so far | 8% | 0.15 | 4% | 0.82 |
| Copy the host with its books | 2% | 0.04 | 14% | 3.09 |
| The orders' and the wakes' runtime copy themselves again for each of their events | 0% | 0.00 | 14% | 3.09 |
| Throw old copies away | 3% | 0.06 | 15% | 3.40 |
| Carry out orders | 1% | 0.02 | 2% | 0.41 |
| Everything else | 4% | 0.06 | 4% | 0.93 |

One copy and one digest at a time, in microseconds, after month 1 and at the end of the year (a copy's time includes throwing it away):

| Part | After month 1 | At the end |
|---|---|---|
| Copy the tanks and units | 5.6 | 32.3 |
| Copy the events | 99.4 | 453.9 |
| Copy the host with all its books | 36.7 | 2,186.2 |
| Of that the season's plant | 0.5 | 3.6 |
| Of that the season's controls | 0.2 | 1.3 |
| Make the host's digest | 113.9 | 4,865.9 |

An hour digests 172,548 bytes in month 1 and 2,081,758 in month 12, in 395 and 454 pieces. What grows most:

| Digest | Bytes an hour, month 1 | Month 12 | What piles up in it |
|---|---|---|---|
| `forl.native-wake.runtime.provisional.v1` | 6,164 | 1,377,396 | receipts of the wakes |
| `forl.native-order.runtime.provisional.v2` | 667 | 374,969 | used order numbers, notices given so far |
| `forl.observe.channel-state.provisional.v1` | 5,667 | 128,052 | readings of every gauge |
| `forl.provisional-season.control.v1` | 7,775 | 70,272 | loads that the controls remember |
| `forl.provisional-host.driver.v1` | 1,549 | 18,593 | the host's list of daily closes |
| `forl.provisional-season.plant.v1` | 9,158 | 15,858 | landed cargoes so far |
| `forl.provisional-season.exogenous.v1` | 260 | 5,904 | cargoes, outages and prices so far |

RC-18.4 is to end this growth. The last four of its histories are not on that bead's list.

**Planted faults.** `planted.txt` has 35, each caught, on a draft with the same files of `forl-world`. Among them are the theft of one grain from a load, rules of the world made looser and
tighter, and a refused move in a round that keeps what it did.

**What this does not show**

- How often a real plant would stop. The operator is no refiner, and nothing here was measured in a refinery.
- That rarer stops do not exist. 320 years without one bound the rate below about 1 in 107 years at 95% confidence, for this plant and this
  operator. RC-30 looks for rarer ones.
- Late causes. The ratio above looks at the first 30 days only, and the known stop came in month 6.
- That the rules are the right ones. The referee and the world were written by the same hand. They agree on what the rules are.
- An ARM machine. The years ran on x86-64 only.

An earlier version of these notes claimed more than the tool had checked. An independent reader found that by comparing them with the code.
What had not been checked was then built into the tool, and the years were played again. The same reader compared these notes with the code once
more and found sentences that still said too much. They are narrower now.
