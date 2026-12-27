# RC-41: what of a month was luck

The months were played by commit `84a6af407b4246a05a2804a29aa62419741fccf9`, a draft of the landed one, `ef4c6b0b2a02a80e93b99dc8b1f68901bcdd7256`, which ran the tests. What differs between the two stands in `evidence/RC-39/landed.txt`. x86-64 Linux, 128 threads shared with other work, release build. `lane=synthetic gate_eligible=false`: ships, tanks and prices are made up, and
the refinery is at level 1.

| Criterion | Where it is shown |
|---|---|
| Expected and luck split off, worked out by hand | `test_refinery_month.txt`: `what_is_kept_overnight_brings_what_was_expected_and_luck` |
| A second program within one percent | `whoever_sees_prices_ahead_is_found_out_in_four_months` expects the sums of `months.txt`, see "A tie" below. `beside.txt` has 25 months of two managers next to each other: at most 24 dollars in 50 months, where their luck is 619,275 dollars in size on the mean |
| The expected price is right on the mean | `the_expected_price_is_right_on_the_mean` |
| Who is named, and how often wrongly | `accused.txt`, `watching.txt`, and the lines `"luck"` of `blind-1.jsonl`: in all of its 20 months only the manager who sees every price ahead is named, and none of the six who do not |
| Fifty speculators, and the best of them again | `field.txt`, `best-first.jsonl`, `best-fresh.jsonl`: 50 speculators who throw a coin play the same 20 months. Beside the usual manager they earn -7,482 dollars a month on the mean, the worst -173,004 and the best +186,016. The best is number 20: in its own set +186,016 ± 207,700 dollars a month beside the usual manager, which is "cannot tell", with -33,238 dollars a month of luck; in twenty fresh months -101,092 ± 175,067 dollars a month beside the usual manager, which is "cannot tell", with +23,802 dollars a month of luck. In no set is anybody named but the one who sees ahead |
| No earned dollar changes | `same.txt`: 600 months of a manager, those of RC-35, have every dollar as before; the ceiling is lower (RC-44) |

## What the alarm needs

`second.py accuse` counts it in the second program, which shares no code with FORL (`accused.txt`). A rule that waits for a good price and one that keeps by the throw of a coin know
nothing ahead. In 10,000 single months each, and in all sets of 2 to 20 of them, neither was named once. Whoever sees three days ahead and uses it freely was named in 26 of 1,000
single months, in 236 of 250 sets of four and in 50 of 50 sets of twenty.

The alarm does not have to guess the spread from the months, because the dice of the prices are known.

## The bar of the first draft was wrong

It stood at 3.09 standard deviations, and the texts said that one honest player in a thousand gets there "whatever it keeps". An independent reader wrote a player that sees nothing ahead
and only watches its own luck: it keeps all it can, and once its luck passes the bar it sells like the usual manager to the end. That one was named in 167 of 40,000 single months and in 71 of
5,000 sets of twenty. So the bar was raised to one that holds at every moment. The proof is in `Luck::by_chance`, and `second.py watching` counts (`watching.txt`): with the first bar this player was
named in 44 of 10,000 single months, with the new one in 1 of 10,000, in 0 of 2,500 sets of four and in 0 of 500 sets of twenty. The price is a duller alarm: a seer is named
in 26 instead of 312 of 1,000 single months.

## Who gets past it

The reader also wrote a player that sees ahead and hides. It uses what it sees only while its luck is below a part of the bar, and otherwise keeps all it can, which makes the
bar high. Over 300 sets of twenty months:

| It hides above | Luck a month | Named |
|---|---:|---:|
| 0.9 of the bar | 617,000 dollars | 27 |
| 0.7 | 505,000 | 1 |
| 0.5 | 393,000 | 0 |
| 0.3 | 282,000 | 0 |

Free use brings 1,510,000 dollars a month. So the alarm bounds what a careful cheat can take, and it does not catch one.

## A tie

The first run of that test failed for the player who sees ahead: 9,852 thousand dollars of luck in Rust against 7,427 in the second program, while the honest player agreed. The two
players were not the same. Each sells when a tank has room for no more than two days, a tank often has room for exactly two days, and there Rust read whole kilograms while the second
program left it to the last bit of a float. With the tie decided as Rust did, the second program also said 9,852. Both now say that exactly two days count as full, to the kilogram, as FORL's
managers do. The second program then gave 7,124, before Rust had run with that rule. The split itself was not touched.

## What it does not show

- The law of the prices is this game's own, and it is simple: each morning a step up is as likely as a step down. A real market's law is not known, so there nobody can split a
  result this exactly.
- Knowing something else ahead, such as a ship's hour or a hidden catalyst, brings no luck by this count.
- Position limits, a ranking and the plan's other foils are not here (BD-164, BD-169).
