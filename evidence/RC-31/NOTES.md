# RC-31: the most that any manager could have earned, and every season checked against it

Commit `7a8ca508ca6edc58b94a2626d1e52998781b60e9`, x86-64 Linux (128 threads, shared with other work), on a clean clone. The ceiling is in
`crates/forl-world/examples/provisional_ceiling.rs`. The month, the plant and the prices are made up.

| Criterion | Where it is shown |
|---|---|
| Every season of the four casts over 200 seeds satisfies every row and range, and its objective is exactly what was booked | `ceiling.csv`: 800 seasons, `first_violated_row` is `none` in all. `seasons_satisfy_rows`, `objective_equals_booked` |
| The exact checker accepts every ceiling, and no season exceeds its own | `ceiling.csv`: 200 months, each with a ceiling and the digest of its multipliers. No contribution is above its ceiling |
| On a two-day case the ceiling is the relaxed problem's best value worked out by hand | `hand_case_exact`: 21.6815 cents, equal to the last unit. The best two days that the plant can really play earn 21.5349, which is 0.1467 less |
| A season that books something sold twice is caught, although it stays far below the ceiling | `objective_equals_booked`: in the money if only the book has it twice, in the tank's balance if the delivery notes do. One femtogram's worth is enough |
| The output gives the ceiling, the shares and the gap to the best season, with the words `unscored, synthetic` | `e2e.txt`, the last lines before `problems: none`, as they stand on RC-11's card |

`test_rc_31_ceiling.txt` is the test record: 17 of 17 passed. On the same commit the whole workspace
passed, 2,801 tests, and so did the 7 lints.

What 200 months of 30 days gave, in cents of made-up money:

| | Lowest | Mean | Highest |
|---|---|---|---|
| Ceiling | 49.55 | 223.78 | 457.46 |
| Ceiling less the best of the four casts | 24.34 | 49.64 | 92.93 |

Of what the idle cast left to earn, summed over all months, the planner got 75.1%, the calendar 30.5% and the holder -10.9%
(`shares.csv`).

**The first version was wrong.** Another session read it and found that it took too little rounding into account. The unit rounds each time that
something is settled, by less than two milligrams. The clocks and the cargoes settle a day about 25 times, but standing orders can have it
settled far more often. The problem now counts how often a month can be settled at most. `orders_cannot_cut_a_day_more_often` plays a manager
that does nothing else, and gets to 270 times in three days, where 272 is the most. The first run of that test on another machine showed
something about the world, too: of two orders given at one instant the second always loses, so a wake brings one order for each scope.

**Planted faults.** `planted.txt` has 43, each caught. The fault that the acceptance text calls a violated row, a yield limit set too low, shows up as a
violated range: the milligrams that do not fit empty the stock that is held for rounding.

**Other readers.** The session that found the fault read the count again at `d23a6ce`, without running it, and has no objection. A second reader,
with no part in the work, tried to break the count at `226adae` from the code alone and found no way. Both named the same weak
spot, an assumption that a later change could break in silence. The final commit counts orders for each scope and cargoes one by one, and gives no
ceiling to a month with an outage between two hours.

**Two kinds of processor.** All 800 seasons end in the same digests on x86-64 Linux and on an ARM Mac, where they were played at `2c0359b`. The
ceilings of the final commit were computed on x86-64 only.

What this does not show:

- That the ceiling can be reached. It takes knowing every price, cargo and outage beforehand, and it is a bound: the true best lies somewhere
  between it and the best season found.
- Anything about a real plant. Nothing here was measured in one.
- A ceiling for another plant. The yield limits hold for the plant of the four casts. Another severity or more sulfur gets none.
- That a dishonest manager is caught. RC-27 tries that.
