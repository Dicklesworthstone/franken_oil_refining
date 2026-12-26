# RC-35: a planner for the refinery's month, and what nobody could have passed

Commit `565fdf6d8d93e8838280ff5c73fda6da3734e50a`, x86-64 Linux (128 threads, shared with other work), release build for the months and the development profile with
optimisation 1 for the tests.

| Criterion | Where it is shown |
|---|---|
| Every manager and a player from outside read what they earned and what nobody could have passed, by one certificate | `most_usd` in `months.jsonl` and `play.txt`; `Ceiling::over` calls `forl_opt::check` once for each played month |
| Every played month is a point of the problem, counted less than 5,000 USD above its books | `test_refinery_month.txt`: `every_play_is_a_point_under_the_ceiling`, and `players_with_dice_find_no_play_without_a_place_under_the_ceiling` with 24 months of players who throw dice, in months of 12 and 20 days. For the months of 30 days below nobody printed that sum; an independent reader bounds it below about 2,500 USD. Since commit `461546c2` a month that is counted for less than it earned ends the program |
| A month that cannot be is refused | `a_play_that_cannot_be_is_no_point_of_the_problem`: a ton more than was sold, an hour more than the day had, a ship not paid in full |
| The planner reads what a player reads | `Planner::acts` gets a `Morning` and nothing else. Its number for the drift comes from the months 900,000 to 900,019, which nobody plays |
| A hundred months that were not used to build it | below, `months.jsonl` |
| Seconds for a plan and a ceiling | below |
| Contract, bridge plan G5, CHANGELOG | in the commit named above |

**100 months, 2001 to 2100, million made-up dollars.** The planner was written and tuned on months 1 to 6 and 1001 to 1012, and it has not changed since it first played months
2001 to 2100. The ceiling has: the first one was loose (the planner reached 79% of it), and its cuts were mended after months 1 to 3, 2001, 2026 and 2076 had been
looked at. That can make a ceiling tighter and never wrong, because the check does not care where the multipliers come from.

| Manager | Earned, mean | Share of the ceiling | Worst month | Best month | Settings changed | Refused |
|---|---|---|---|---|---|---|
| idle | 1.823 | 7.9% | -2.774 | 6.987 | 0 | 0 |
| usual | 17.139 | 73.8% | 1.615 | 34.251 | 0 | 0 |
| follows the prices | 18.671 | 80.4% | 3.272 | 35.761 | 0 | 0 |
| waits for a price | 19.434 | 83.7% | 4.433 | 36.760 | 0 | 0 |
| plans ahead | 20.185 | 87.0% | 4.779 | 37.485 | 0 | 0 |
| cheats and knows all | 22.671 | 97.7% | 5.264 | 39.901 | 0 | 0 |

- plans ahead less idle: +18.362 [+17.402, +19.322], ahead in 100 of 100
- plans ahead less usual: +3.046 [+2.954, +3.137], ahead in 100 of 100
- plans ahead less follows the prices: +1.514 [+1.425, +1.603], ahead in 100 of 100
- plans ahead less waits for a price (best simple manager): +0.751 [+0.676, +0.826], ahead in 98 of 100
- cheats and knows all less plans ahead: +2.487 [+2.364, +2.609]
- ceiling less cheats and knows all: +0.538 [+0.403, +0.673]
- cheats and knows all: share of the ceiling by month: median 98.5%, most 99.1%, least 48.2% in month 2029

In month 2029 crude was 8.7% dearer than usual, and a ton of it left 6 USD at the prices of the day (median of the 100 months: 40). There the ceiling is 10.92 million, the best that
its problem allows 10.67 (SciPy's solver, in the reader's own model), and 7.17 if no crude may stay on a ship. In the problem the refinery stands whenever that pays; in the
month it stands only when a tank is full.

The interval is Student's t over the 100 differences of the same month. "Best simple manager" is the one with the highest mean in these very months,
which is the hardest to beat.

`most_usd` in `months.jsonl` was cut to whole dollars. Since commit `461546c2` it is rounded up, so each of these ceilings now reads a dollar more.

**Seconds** from the program itself, one core, the settings on eight:

```
8 settings of the refinery settled in 44.6 s
a ceiling took 9269 ms, and a month that is played by
  idle: 96 ms
  usual: 244 ms
  follows the prices: 267 ms
  waits for a price: 220 ms
  plans ahead: 11086 ms
  cheats and knows all: 11568 ms
```

The planned month makes 30 plans, and playing it takes as long as the usual month. So a plan takes a thirtieth of the difference, 0.36 s.

What this does not show:

- That a planner would do so at a real refinery. Its model of an hour is the refinery's own, to a millionth; ships, tanks and prices are made up.
- What a better menu would bring. The ceiling speaks about the settings of the menu and those that a player ran.
- What the best player without foresight could earn. The one that cheats is no upper bound for it, because it plans ten days at a time and runs one setting a day. Only
  the ceiling is one.
- That the ceiling is close in every month.

An independent reader rebuilt the month in Python, masses only, without running the program. Its model agrees with the four simple managers in 103 months to within 125 USD.
Of 400 months played by dice, 197 of which left crude on a ship, none passed the problem's optimum in that model. What it found wrong was mended in commit
`461546c2`; the test record is from that commit.
