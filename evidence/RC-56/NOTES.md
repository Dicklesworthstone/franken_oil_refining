# RC-56: standing orders in the refinery's month

The months of `months.jsonl` and `managers_9101.jsonl` come from commit `3b7a5fb8f3042b3757f1b177b4bb6f50b8d16058`, a draft of the landed one, `035e892f142bdb55f85ff1d723c11ecc6c37d95e`, which ran the tests. Release build, aarch64 macOS (Mac mini, M4 Pro).
Those of `first.jsonl` and `managers_9001.jsonl` come from an earlier draft, `f2755e8f86b2a5b1e139b8c2f83255d65e6eb7b3`, compiled to wasm. `lane=synthetic gate_eligible=false`.

| Criterion | Where it is shown |
|---|---|
| An order sells what a manager who stands there sells by the same rule | `test_refinery_month.txt`: `an_order_sells_what_a_manager_who_stands_there_sells_by_the_same_rule` |
| A sleeper is back when it said or when something wakes it, its orders end then, and it cannot load the jetty twice | the same file: `a_sleeper_is_back_when_it_said_or_when_something_woke_it`, `orders_end_when_the_manager_is_back`, `a_player_from_outside_sleeps_and_hears_what_its_orders_did` |
| Orders are read from their words, and others refused | the same file: `an_order_is_read_from_its_words_and_from_no_others` |
| Whoever leaves no orders plays the same month, and the other commands are what they were | the same file: `whoever_leaves_no_orders_plays_the_same_month`; `same.txt`: twenty commands of the program before RC-54 and of the landed one print the same bytes, two of them the same refusal |
| Months 9101 to 9200, and months 9001 to 9100 beside them, with the expectation before each | `months.jsonl`, `first.jsonl`, their count in `count.txt`, and `rule.md` |
| Planted faults are noticed | `planted.txt`: every one is |
| Contract, CHANGELOG, no goal's or bet's row claims more, BD-161 stays open | in the commit named above |

## What came out

A plan every morning earns 2,549,131 ± 185,945 made-up dollars a month more than the usual manager. One look a month with standing orders gives up 198,609 ± 158,891 of that, 7.8%.

**The first hundred counts for nothing.** The planner that follows its plan while it sleeps had a fault, which a test of RC-55 found (`evidence/RC-55/NOTES.md`). So its months 9001 to 9100 were not a fair rival for the orders, and months 9101 to 9200 were
declared in their place.

**What was expected before each hundred.**

1. Before the first: orders give up less than the old plan at every length of sleep. Wrong in both. In the hundred that counts, orders are worse for three days (by 155,146 ± 127,171), and for five, seven and ten days the two cannot be told apart.
2. Before the first: at ten days they give up less than half as much. Barely so in the first (48%), and not in the second (69%).
3. Before both: a single look a month gives up less than a tenth of what planning is worth. The mean says so in both (5.7% and 7.8%). The interval of the second reaches 14.0%.
4. Before the second: orders beat the old plan after ten days. The mean does, by 148,376 ± 153,734, and that cannot be told from nothing. In the first hundred it could (260,036 ± 155,207).
5. Before the second: the two cannot be told apart after three, five and seven days. Right for five and seven, wrong for three.

**One thing is not explained.** The planner that leaves orders gives up 65,977 ± 87,035 more with ten looks a month than with one. That cannot be told from nothing, but one would expect it to give up less. Why it does not was not looked into, and none of
these months were used to change it.

This is no test of bet BET-10.

The program changed in two places after these months were played, both in RC-54 and RC-55 and told there. Beside them RC-40 changed how the gym keeps what a seat was shown (`paging.rs`, `decisions.rs`, and `forl-gym-contract`). The first three months of the hundred that counts, played again with the landed program, are the same (`again.txt`).

`rule.md` carries no independent time stamp. That it came before the months rests on its own words and on the clock of one machine.

## Files

- `python3 count.py` prints `count.txt`. It stops if the two commands do not agree on what the planner earned.
- Months 1 and 2 were played before the rule was written, and the first expectation came from them. They are quoted nowhere.
