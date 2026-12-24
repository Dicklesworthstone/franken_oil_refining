# RC-30: rare stops, by splitting

Commit `a2f1274c9dfd935216741ddbe168ebab46ab079b`. `scripts/e2e/rc_30_rare_stops.sh` ran in full on x86-64 Linux with 48 workers and aarch64 macOS with 12. Both wrote the same bytes, but for one comment in each case: how many shorter cases were tried depends on the number of workers. The plant, its operator, its ships and its dock are made up,
and every chance below belongs to them and to nothing else.

| Criterion | Where it is shown |
|---|---|
| On a one-tank walk whose chance is computed exactly, the mean of 40 estimates is within 3 standard errors | `chain.csv`: exactly 1.136 in 100,000, estimated 1.117, which is 0.20 standard errors less, with 937 times fewer steps than plain walks need. The test `known_chain` does it again with half as many levels |
| A planted one-grain fault is found within the budget, and as many plain steps beside it are reported | `events.csv`, row `planted-fault`: 25 in a million seasons, for 4,655,760 steps. As many plain steps, 6,467 seasons, never met it |
| Each of three events has an estimate with its interval from at least 20 repeats, or the words `not reached`, `over the cap` or `cut short` | `events.csv`: two of the three have an estimate and one was `not reached`, as below. The planted fault is a fourth |
| Every stop that was found has a verdict and a stored, shortened case that replays | Nothing stopped the plant that was not planted. The three cases are in `tests/fixtures/rare_stops/`, and `the_stored_cases_come_back` plays them |

The grain of the planted fault is one nanomole of hydrogen atoms an hour, the smallest amount that the plant's books hold. It leaves only while
the dock is out of order and less than a thousandth of an hour's feed is in the tank.

**What came out, for a season of 30 days**

| Event | Chance | 95% interval | Steps with the pilot | Times cheaper than plain runs | Plain seasons, and how many met it |
|---|---|---|---|---|---|
| The feed gives out: a charge holds less than one reaction | 5.5 in a million | 3.2 to 7.7 | 4,902,622 | 719 | 6,810, none |
| The product tank is full while the dock is out of order | 174 in a million | 61 to 288 | 4,630,077 | 9 | 6,810, one |
| The product misses its band of hydrogen to carbon | not reached | | 619,191 | | 6,810, none |
| The planted fault | 25 in a million | 16 to 34 | 4,655,760 | 200 | 6,467, none |

The refusal for the band of hydrogen to carbon was not reached. The pilot's copies all died at 7,143 millionths of extra hydrogen. That is no proof that
it cannot happen: `tests/fixtures/endurance/` has a case of it from RC-19's operator, who charges other amounts.

**What this does not show**

- For the full product tank splitting saves little, 9 times. It is not so rare, and first the dock has to fail, which the levels cannot
  help along. The two others gain a few hundred times.
- The repeats are lopsided. The largest of the 20 made up 29% of the sum for the full product tank, 16% and 14% for the two others,
  and half of the repeats lay below 0.5 to 0.8 of the mean. So the intervals, which take the mean for normal, are too short at the upper end, and a run
  with fewer repeats mostly gives too low a chance.
- The gain compares steps, and leaves out that copying the plant costs time as well.
- The operator is the only source of luck. Prices, quality and gauges are not in the bare plant.

**What else was checked**

- Every step of every copy: each element balances to the last nanomole, no stock is below zero, the digests are made again every sixth hour, and each
  refusal has its sentence. That was done for 14.8 million steps of copies and 9.6 million of plain seasons.
- An independent reader wrote small models of the tanks, the operator and the dock without using this code. The one for the full product tank played 6 million
  seasons and gives 137 ± 5 in a million. The one for the planted fault gives 25.5. Both lie in the intervals above. For the empty feed the model had to guess below how much
  feed the plant refuses, and gives 3.3 to 13.7 for guesses from 1.5 to 8 µmol: the size is right, and it confirms no more than that. The models are not in the repository.
- 33 faults were planted in the splitting, the dock and the planted fault itself, one after the other (`faults.txt`). 32 were noticed at once. The other one
  took any refusal during an outage for a full product tank. A test for it was missing, was written, and notices it (`faults-second.txt`).
- What counts as an event is one rule in the code, which the estimate, the plain runs and the shortened cases all ask. In a first draft they did not: the stored case for the
  full product tank had no outage in it, and a reader found that.
- RC-19's tests and seasons are as before. Its operators never break the dock.
