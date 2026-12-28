# RC-55: what it costs to look less often

The months of `months.jsonl` and `managers_8101.jsonl` come from commit `3b7a5fb8f3042b3757f1b177b4bb6f50b8d16058`, a draft that also holds RC-56. The landed commit is `89543e2adf51465f547555d655a8703fc013a371`. The tests ran at `035e892f142bdb55f85ff1d723c11ecc6c37d95e`, the last commit of the same push. Release build, aarch64 macOS (Mac mini, M4 Pro).
Those of `first.jsonl` and `managers_8001.jsonl` come from an earlier draft, `b581c1f87cc96012d2876f71e8a63bb08c6016fa`, compiled to wasm. `lane=synthetic gate_eligible=false`.

| Criterion | Where it is shown |
|---|---|
| It looks up when its habit says so, and looking every morning is the planner as it was | `test_refinery_month.txt`: `a_planner_looks_up_when_its_habit_says_so_and_not_before`; `same.txt`: twenty commands of the program before RC-54 and of the landed one print the same bytes, two of them the same refusal |
| It wakes for a ship that its plan did not expect, and for no other | the same file: `a_planner_wakes_for_a_ship_that_the_plan_did_not_expect_and_for_no_other` |
| Whoever knows the days ahead loses next to nothing by sleeping | the same file: `whoever_knows_the_days_ahead_loses_next_to_nothing_by_sleeping` |
| Months 8101 to 8200 with every habit, and months 8001 to 8100 beside them with the expectation | `months.jsonl`, `first.jsonl`, their count in `count.txt`, and `rule.md` |
| Planted faults are noticed | `planted.txt`: every one is, since one test was added and one rule was written once instead of twice (below) |
| Contract, CHANGELOG, no goal's or bet's row claims more | in the commit named above |

## What came out

A plan every morning earns 17,735,489 ± 1,230,952 made-up dollars a month. Three plans a month give up 374,327 ± 103,065 of it, ten give up 83,515 ± 65,139, and fifteen cannot be told from thirty (12,103 ± 45,964).

**The first hundred counts for nothing.** `rule.md` was written before months 8001 to 8100 were played, and it says that they do not count if a Rust test finds a fault that changes a month. One did.
`whoever_knows_the_days_ahead_loses_next_to_nothing_by_sleeping` has a planner that knows all prices and ships and sleeps ten days. It lost up to 74,830 dollars, and I had allowed it 10,000 (the output of that run was not kept). Its refinery stood for an hour or two in five of six months, each time
because the coker naphtha's tank was full. The plan counts yields to the nearest thousandth of the crude, and that makes this small stream about 1% too little. After four days asleep the tank is an hour fuller than planned. A planner that looks every morning
measures the tank again, so nothing changes for it. The sleeper now leaves room for what its plan can round. Then the knowing planner loses at most 5,706 dollars in those six months, and no hour.

**The expectation written before the first hundred was half wrong.** It said that a plan every ten days gives up a few percent of what planning is worth over the usual manager. It gave up 16.1% there and gives up 14.8% in the hundred that counts. The usual
manager's months of the first hundred were played after its result was known, only to have this measure. Those of the second hundred belong to its rule. `count.py` stops if the two commands do not agree on what the planner earned in each month. They agree in all 200.

**To be woken by a price shows no gain here over looking by the calendar.** The rows for prices stand beside those for days with about as many plans: 13.0 plans give up 45,402 and 15.0 give up 12,103; 5.9 give up 235,524 and 6.0 give up 161,597. These pairs
were not compared with an interval of their own.

This is a program that plans, not an AI agent. It is no test of bet BET-10.

**Three planted faults went by all tests at first.** Two of them were holes: a planner that sleeps through a refusal, and one that wakes only when every price is off. `a_planner_looks_up_when_something_was_refused_or_one_price_is_off` now notices
both. The third, a planner that sleeps a day too long, changed nothing, because the length of a sleep stood in the code twice. It stands there once now, and the same fault planted there is noticed. No month changed by it: the first three of the
hundred that counts, played again with the landed program, are the same.

`rule.md` carries no independent time stamp. That it came before the months rests on its own words and on the clock of one machine.

## Files

- `python3 count.py` prints `count.txt`.
- Months tried before the rule was written are named in `rule.md`. They are quoted nowhere and not kept.
