# RC-48: what is left when the month is over

The months were played by commit `c240d2ff3b446d1d390fdd25fcb7f3c9f8990d1e`, a draft of the landed one, `36607ebfef6315ea2096af82e34018c23a349eb8`, and the tests ran at `6e60649cd24f8389d20fc02ddbc81753ab98b44d`, three commits later in the same push. The landed one stands on newer commits of the other session, which tell where the water stands in a boiler's drum. No program of the month uses them, and the rest of what differs is text.
x86-64 Linux, 128 threads shared with other work, release build. The Python runs on one thread. `lane=synthetic gate_eligible=false`.

| Criterion | Where it is shown |
|---|---|
| The last load brings the same money sold or kept, and by the older rule it does not | `test_refinery_month.txt`: `the_last_load_brings_the_same_sold_or_kept` |
| Planner, ceiling, books, close, luck and the Python program count the last morning's prices; the ceiling holds in 100 months | `test_refinery_month.txt`; `proofs.txt`: `scripts/verify/check_month.py` read the proofs of months 2001 to 2100, and all of them hold; `hundred.tsv`: no manager is above the ceiling |
| The Python program finds a month whose tanks were counted at the usual prices | `test_check_month.txt`: `test_every_lie_is_found` |
| What the tanks brought afterwards, what each rule had counted, and the mean of what each made up; the emptying by hand | `marks.jsonl`; `test_refinery_month.txt`: `what_is_left_runs_out_at_the_prices_of_the_mornings_after` |
| Months 3001 to 3400: the new rule makes up less than the lower end of the older rule's interval | `marks.jsonl`: −24,530 ± 29,868 dollars a month against 484,624 ± 49,280. The bar was 435,344 |
| The check that was given up, with its pilot | `given_up.jsonl`, and below |
| Contract, GOAL-04, bridge plan, CHANGELOG | in the commit named above. The bridge plan got the sentences on what the rule leaves over and on the older evidence later, with the commit that brought `month_ends.txt` |

## The check that was given up

It let a planner that knows of the end play beside one that does not, and both play on for 30 days. `given_up.jsonl` has its 40 months, played by draft `b4d6b21427bc27ded4c5ad645d2e7fcd2cbb1b9a`. By the older rule both
earned the same to the dollar in 37 of them, because FORL's planner keeps what is cheap whether it knows of the end or not. What both take, such a check cannot see. It gave 31,623 ± 37,086 dollars for the new rule
and 59,358 ± 104,035 for the older one, and its bar was 50,000 to each side.

The new check and its bar were written down after that pilot and before any of the months 3001 to 3400 had been played by either. Its own pilot was the months 1 to 12.

## A hundred months

`hundred.tsv` has the managers of RC-44's hundred months by the new rule. `plans ahead` gets 87.2% of the ceilings' sum, `waits for a price`, the best of the simple ones, 85.0%, and the one that sees every price ahead 99.1%.

`loose.txt` is what `loose.py` says of the same hundred ceilings. It shares no code with FORL and solves the problem behind each with SciPy's HiGHS. FORL's ceiling is never below what it finds, and 0.01 to 2.9 in 100 above.
In month 2029 (`loosest.jsonl`) even the manager that sees everything gets only 45% of the ceiling. There the problem itself allows what no real month does: without crude that waits on a ship, 7.08 million dollars are left of
10.58.

**How the proofs were made.** One run proved months 2001 to 2041. Then its lease on the build folder ended, and the run with it. The other 59 months were proved by the same program and from the same kept hours in four runs beside each other. No line
was cut short, and every one was checked from its own numbers alone.

## A search for a hole in the end

`search_end.py` holds no part of FORL. It looks for the best way to leave the tanks in the last ten days on 100 months, and 400 others judge what it finds (`search_end.txt`). By the usual prices that is paid 98,262 dollars a month,
[83,483, 113,041], and 93,322 of them are worth nothing 30 days later. By the last morning's prices the best that it finds is paid −16,140, [−42,629, 10,350], which is no gain. It was written after the rule had been chosen, its first form took better sales in the middle of a month
for a hole in the end, and it knows one small family of players. So it is no proof that there is no hole.

## Twenty months with a hidden catalyst

`sealed.jsonl` is what `refinery_month sealed 20 30` printed with the same program, months 1 to 20, and `learning.txt` is what `learning.py` makes of it. RC-37's numbers are of a refinery that refused to run a
strong catalyst at the usual inlet, and RC-33.84 took that wall away. These months were played once and there was no forecast for them, so they describe the new refinery and test nothing.

`month_ends.txt` is what `python3 month_ends.py ../RC-44/proof.jsonl` prints: how full the product tanks were at the end of twenty months under the older rule, and how far the made-up prices move in a month.

## What this does not show

- The last morning's price is what one more ton would have fetched. A full tank needs two mornings to be loaded, so it counts a little too much when prices are high and a little too little when they are low.
- Nothing here says that the made-up market is like a real one. BD-163 stays open: no curve for what a market takes beyond the first load, no credits, contracts, catalyst or wear of the plant.
- The evidence of RC-34 to RC-46 was played by the older rule, and its sums are not those that the program prints today.
