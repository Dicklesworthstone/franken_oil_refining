# RC-54: what another tank is worth

The months of `first.jsonl` and `second.jsonl` come from commit `c35b9928e9cabf11fd1bd3b74c23b9327a9b4f8c`, a draft of the landed one, `3c6970603941097bbe5806fef22725b9e994c97b`. The tests ran at `035e892f142bdb55f85ff1d723c11ecc6c37d95e`, the last commit of the same push. The program was compiled to wasm (`wasm32-wasip1`, release) and played on a Mac
mini (M4 Pro), one start for each month, because wasm has one thread. `lane=synthetic gate_eligible=false`.

| Criterion | Where it is shown |
|---|---|
| A larger tank, a ship and the planner, worked out by hand | `test_refinery_month.txt`: `a_larger_tank_fills_up_later_and_only_the_first_full_one_counts`, `a_ship_leaves_with_what_the_tank_has_no_room_for`, `the_planner_uses_the_tanks_and_the_jetty_that_it_has` |
| Sizes are read from their words, and others refused | the same file: `a_size_is_read_from_its_words_and_from_no_others` |
| With the usual sizes every line is what it was | `same.txt`: twenty commands of the program before RC-54 and of the landed one print the same bytes, two of them the same refusal |
| The independent checker accepts a month at other sizes, and notices the usual ones | `other_sizes.txt`, by `other_sizes.py`: the checker `scripts/verify/check_month.py` accepts `proof_tanks.jsonl`, a month with 168 hours of gasoline tank and 90 hours of jetty, and refuses it when the usual gasoline tank or the usual jetty is written into it |
| Months 7001 to 7100 for every thing built, the best again in 7101 to 7200, none above its ceiling | `first.jsonl`, `second.jsonl`, and their count in `count.txt`, which stops if a month passes its ceiling |
| Planted faults are noticed | `planted.txt`: every one is, since two tests were added or changed for it (below) |
| Contract, CHANGELOG, no goal's row claims more | in the commit named above |

## What came out

`rule.md` was written before the first of these months was played, and its addition before any declared month was. Gasoline was the best of the eight tanks in the first hundred (100,753 ± 36,328 made-up dollars a month). The number to quote for it is
the second hundred's: **154,338 ± 39,587**. It was the best there too.

- The second hundred was played with everything built, not only with the gasoline tank, so `count.txt` shows all of it twice. The other tanks were not chosen by their first result, so both of their numbers count.
- A larger crude tank and a faster jetty earn nothing that can be told from nothing in either hundred. The faster jetty raises the month's ceiling by 373,445 ± 16,829 and 358,273 ± 14,775. That is worth something to a manager who knows the prices of
  the days ahead, and this planner does not.
- The eight tanks one by one add up to about what all eight earn together (349,710 against 350,295, and 399,616 against 398,750).

## What the planted faults found

One planted fault went by all tests at first: a planner and a ceiling that count on the usual room for crude, whatever room there is. The test written against it, `a_small_crude_tank_lowers_the_ceiling`, then found a real fault. A crude tank
of 120 hours was allowed, and its month ended in an error instead of a ceiling. The ceiling lets crude stay on a ship only for hours in which the refinery stood. With 168 hours of room or more that is always so. With less, a ship can find the
tank full although the refinery never stood. The certificate check refused such a month, so no wrong ceiling was ever printed, and `scripts/verify/check_month.py` refuses it too, for the same reason. The least crude tank is now 168 hours, and a
smaller one is refused by its words. The months counted here have 264 and 312 hours of room for crude, so none of them is touched: the first three of the second hundred, played again with the landed program, are the same (`again.txt`).

`rule.md` carries no independent time stamp. That it came before the months rests on its own words and on the clock of one machine.

## Files

- `python3 count.py` prints `count.txt`. Student's factor for 99 degrees of freedom stands in it as a number, so that it needs nothing but Python.
- Months 1 to 3 were played before the rule was written, to see that the program runs. They are quoted nowhere and not kept.
