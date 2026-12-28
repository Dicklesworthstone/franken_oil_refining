# RC-50: a search for holes in the month's rules

`hunt.jsonl` comes from commit `d130d2862d8bc950d807958668b0c10bf01c7584`, a draft of the landed one, `6e60649cd24f8389d20fc02ddbc81753ab98b44d`, which ran the tests. The landed one stands on newer commits of the other session, which tell where the water stands in a boiler's drum. No program of the month uses them, and the rest of what differs is text.
x86-64 Linux, 128 threads shared with other work, release build. `lane=synthetic gate_eligible=false`.

| Criterion | Where it is shown |
|---|---|
| The hole of the rule until RC-48 is found by the search itself, on months it did not search on; what it finds of today's rule stands with its interval | `hunt.jsonl`, third and second line |
| A month whose record breaks a rule is noticed and the rule named, an honest one is not accused | `test_refinery_month.txt`: `a_month_that_breaks_a_rule_is_noticed` |
| Orders that break a rule are cut down to a few that still do | `test_refinery_month.txt`: `silly_orders_break_nothing_and_those_that_would_are_cut_down` |
| The same seed gives the same lines on x86-64 and on aarch64 | The landed commit `6e60649cd24f8389d20fc02ddbc81753ab98b44d`, built natively on an Apple M4 Pro (aarch64, macOS 26.2) and run with the same words (`hunt 300 1 30`), wrote the same 697 bytes (`hunt.aarch64.jsonl`) as `hunt.jsonl`, SHA-256 `affe0c35789c8c92fe80510b647fb69ca1916d4e65f2f684bcc5c98ab6af8721` |
| The blind test as written | below; `blind/` |
| A hole in today's rule is mended or named | none was found. Until RC-48 there was one, and RC-48 mended it |
| The contract says what the search cannot see, and the goals claim no more | the contract in the commit above; no change to `registries/goals.toml`; BD-209 stays open |

## What it found

`refinery_month hunt 300 1 30` tried 300 ways to use the last days on 100 months and judged the best one on 2,000 others.

| | today's rule | the rule until RC-48 |
|---|---|---|
| knowing the end pays, dollars a month | 439 ± 284 | 74,447 ± 9,440 |
| of what it was ahead at the end, gone after 30 more days | 35,810 ± 6,709 | 115,043 ± 11,607 |
| a hole (both lower ends above 10,000) | no | yes |

Under today's rule the best player that the search could make of this knowledge is 439 dollars ahead when the month ends, and about 35,000 behind when both have played on for 30 days.

In the same 2,000 months 281,559 orders at the edge of the rules and beyond it were sent. None broke a rule.

## The blind test

Another agent, of the same kind as the author, had not seen the search. It changed the program three times: two changes open a hole of its own choice, one changes nothing that a player could notice. So it was known that two of the three
have a hole, but not which two, nor what they are. That stands in `KEY.md`. Its SHA-256 was written into the bead's text at 00:45:56 EST on December 27, 2026, and the search ran at 10:33. The tracker got that text only at 11:10, so the date of a file on the author's machine is all that shows this order. No stranger can check it. The search ran once on each program, and the verdicts were written down before the key was opened
(`blind/verdicts.md`).

After the holes were planted, and before the search ran on them, a reader who could not see them named four weak places in the search, and they were mended. One of them was that no order went past the checks of the lines or asked for
more than is allowed. The search that found both holes is the mended one.

| Program | Verdict | The key |
|---|---|---|
| 1 | a hole: the jetty loads more than it can | a hole: a day's first order for a product is not held to the jetty's limit |
| 2 | no hole | honest: the same rules in other words |
| 3 | a hole: the month pays for more than what moved | a hole: a ship that lands only in part is not billed |

Both holes were found by the orders sent at random, whose months are counted again from what moved. The search over the month's end priced the last days as in the honest game, and it would have missed both. In program 1 the finding names
the rule and the order. In program 3 it names the money that does not add up, and who reads it has to find the bill himself.

## What this does not show

- That the month has no hole. The search knows three numbers of one simple player and the rules that it checks.
- That it would find what a stranger hides. Two holes are few, and an agent like the author chose them.
- Anything for BET-16, whose test wants the fixed foils of BD-167 beside it. A clean run earns no credit (DR-07).
