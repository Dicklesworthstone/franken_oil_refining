# RC-39: the month is closed, plan against actual by cause

The months were played by commit `84a6af407b4246a05a2804a29aa62419741fccf9`, a draft of the landed one, `ef4c6b0b2a02a80e93b99dc8b1f68901bcdd7256`, which ran the tests. What differs between the two stands in `evidence/RC-39/landed.txt`. x86-64 Linux, 128 threads shared with other work, release build. `lane=synthetic gate_eligible=false`: ships, tanks and prices are made up, and
the refinery is at level 1.

| Criterion | Where it is shown |
|---|---|
| Planned, earned, and what each cause did; the parts add up | `plain.jsonl`, `sealed.jsonl`: `split.py` says "20 closed months split again: every part and both ends agree, the worst to 0.99 dollars" of the first and "40 closed months split again: every part and both ends agree, the worst to 1.40 dollars" of the second |
| A planted cause is named alone | `test_refinery_month.txt`: `a_closed_month_names_the_cause_that_was_planted` |
| The plan reads only the first morning | `a_month_is_planned_with_what_the_first_morning_shows` |
| A second program finds the same parts | `split.py` shares no code with FORL: it walks through all 24 orders of the four causes and matches trades along the running total of their masses |
| 20 ordinary and 20 sealed months, and which cause weighs most | below, printed by `weigh.py` |
| Contract, NS-02, bridge plan, CHANGELOG | in the commit named above |

## Which cause weighs most

Twenty months of each kind, one planner in the ordinary ones and two in the sealed ones (`weighed.txt`). A hidden catalyst makes the difference that this account is for.

| Million dollars a month, mean (mean size) | Ordinary, `plans ahead` | Sealed, `plans ahead` | Sealed, `learns the catalyst` |
|---|---:|---:|---:|
| Planned | 18.37 | 18.11 | 18.11 |
| Earned | 19.79 | 16.90 | 20.70 |
| Price | +0.76 (4.48) | +2.45 (4.85) | +2.40 (4.80) |
| Yield | 0 (0) | **-3.04** (3.04) | -0.11 (0.11) |
| Volume | +0.23 (0.24) | -1.13 (1.46) | -0.18 (0.56) |
| Timing | +0.43 (0.51) | +0.50 (0.65) | +0.50 (0.60) |
| Wear | 0 (0) | -0.02 (0.02) | +0.01 (0.06) |
| Months in which price weighs most | 20 of 20 | 13 of 20 | 17 of 20 |

Prices weigh most in most months, some up and some down. The yields go one way only: a planner that trusts the book's catalyst makes diesel that nobody buys as diesel, and that costs it
three million dollars a month. The one that reads the lab loses a tenth of a million there.

How far a part depends on the order in which the causes are counted: for price 1.7 million dollars on the mean of the ordinary months and 4.0 at the widest, for volume in the sealed months of the first
planner 1.3 and 6.4. So a single month's volume and price should be read with their ranges.

## What such an account does not show

- It names the causes of an account and not of the world. A planner that sells later because a price fell shows up under days as well as under prices.
- What a cause did depends on what was changed before it, so each part has a range over all orders. Where the range is wide, the mean alone says little.
- The plan is this planner's. Somebody else's plan would leave another difference to explain.
- No plant's meters are in it, and nothing is reconciled (BD-177). Masses and yields are the simulator's own.
