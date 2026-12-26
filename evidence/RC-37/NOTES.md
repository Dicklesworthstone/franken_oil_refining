# RC-37: the refinery's month hides how active a catalyst is

The code is commit `78b32e37e2c1259c72585ca67c3fb79eca746acf`. x86-64 Linux, 128 threads shared with other work; release build for the months, the development profile with optimisation 1 for the
tests of `forl-truth`. The same hundred sealed months (30 days, numbers 4001 to 4100) were played three times:

- `first/months.jsonl`, by a draft, commit `0e81228c4f28671040f50b86e6cb30aada763c56`, which is not on `main`. The forecast speaks about this run.
- `months.jsonl`, by commit `7cde8743b5ef9511a7e6f69c9007abeb6f21cffa`, after an independent reader had found the rival without a model too weak.
- `strongest.jsonl`, by commit `5c2494edb4661eab628ec872318fa3336fe01e57`, a trial that is not on `main`: the month as it landed, with other steps for that rival.

The month that landed differs from the one of the second run in two things: a ceiling is rounded up to whole dollars, and a proof whose problem counts a month for less than it
earned is refused. The third run was made with both, and the five managers whose rules did not change earned the same to the dollar in all hundred months.

| Criterion | Where it is shown |
|---|---|
| The truth is sealed, every other read is refused with 314, and a player hears the same bytes until the first diesel | `test_bd_142.txt`: `a_refused_reader_never_runs`, and the programs in the crate's own documentation that must not compile. `test_refinery_month.txt`: `a_player_of_a_sealed_month_hears_the_book_until_the_lab_speaks` holds the weakest and the strongest catalyst side by side. In the month itself nobody asks for the truth, so 314 is only ever raised in the tests |
| Nine catalysts from the printed runs; limit, price and wear with their sources | `the_nine_catalysts_are_those_of_the_printed_runs`, `heat_wears_the_catalyst_and_cold_spares_it`. `bandar.py` works out the nine without FORL's code. What each kelvin adds to the wear is this month's own reading of two printed rates, and the prices are made up |
| The month without a hidden catalyst stays as it was | `plain.txt`: a hundred months of 30 days, six managers, beside RC-35's. Every dollar earned is the same. The ceiling is one dollar higher in 594 of 600 rows, because it is rounded up now |
| Forecast first, result whatever its sign | `forecast.md` with two stamps, `first/run.txt` with the time at which the months began, `judged.md` |
| The strongest rival without a model that an independent reader could name | below, `months.jsonl` and `strongest.jsonl` |
| Nothing missing, and a proved ceiling over every month | `missing_nmol` and `missing_j` are 0 in all 600 rows of each run, and `earned_usd` is below `most_usd` in each |
| A player over two pipes, with the commitment first and the truth at the end | `play.jsonl`: a Python program that knows only the help, 9 checks |
| Contracts, GOAL-03, bridge plan, CHANGELOG | in the commit named above |

## What was foretold, and what came out

**All three lines of the forecast held.** One hundred sealed months of 30 days (4001 to 4100), million made-up dollars a month, paired by month, 95% intervals:

| What | Foretold | Measured | Kept if between |
|---|---|---|---|
| the planner that learns less the one that believes the book | 4.46 | 4.38 [2.98, 5.78] | 3.79 and 5.12 |
| the planner that learns less the one that feels its way | 0.32 | 0.32 [0.22, 0.42] | 0.16 and 0.48 |
| the planner that is told less the one that learns | 0.16 | 0.16 [0.11, 0.21] | 0.08 and 0.24 |

- Most of what learning is worth against the book comes from 17 months with a weak catalyst (0.75 and 0.79): 20 million a month there, and 1.1 to 1.6 million with a strong one. With the
  book's own catalyst (15 months) all four earn the same.
- Most of it needs no model. `feels its way` moves the inlet 3 K at a time and gets 83.3% of the ceiling, the planner that learns 84.8%, the one that is told 85.5%, the one
  that believes the book 65.4%. Beside `feels its way`, learning pays with weak catalysts (1.3 to 1.4 million) and with 1.19 (0.7), and next to nothing with those above 1.3.
- The planner that learns was never behind either of the two rivals in any month.

## Beside a stronger rival

**Against a stronger rival nothing is left of the forecast's second line, what learning is worth beside a rule without a model.** The second run differs from the first in two
rules of one manager, `feels its way`: it goes 9 K hotter after a bad diesel, where it went 3 K, and after a refusal it stays where it is if the lab likes that diesel, where it always went
3 K colder. As before it goes 3 K colder after a diesel below 1,700 ppm and stays between 1,700 and 2,000. The other five earned the same to the dollar in all hundred months. The power
left over and the digests of the months differ, because RC-33.78 changed the pump of the cooling water between the two runs. Million made-up dollars a month:

| What | First hundred | Second hundred |
|---|---|---|
| the planner that learns less the one that feels its way | +0.320 [+0.216, +0.424] | +0.001 [-0.005, +0.007] |
| the one that feels its way less the planner that believes the book | +4.064 [+2.758, +5.370] | +4.383 [+2.982, +5.784] |
| share of the ceiling that `feels its way` earned | 83.3% | 84.8%, as much as the planner that learns |

- **What pays is reading the lab and moving the inlet. A model of the catalyst adds nothing that a hundred months can show.** Learning is still worth 4.38 million a month against
  the planner that never looks, and so is feeling the way.
- By catalyst the learner is 72,000 dollars a month behind with the weakest (0.75, ten months) and about 6,000 behind with 1.19 (twelve months). It is 57,000 ahead with 0.79 and 49,000 with
  1.46. With the rest the two are within 4,000 of each other.
- 29 months changed: all those with the catalysts 0.75, 0.79 and 1.19, and no other.
- An independent reader played both changes one by one in the forecast's own model: staying after a refusal is what moved the twelve months with 1.19, a quarter of all that the rival gained, and
  the longer step is worth something only together with it.
- **Both changes were chosen with the answer in sight:** after the first hundred, by somebody who knew the nine catalysts. So this is no picture of what a newcomer would have picked. The
  planner that learns was not touched after the first hundred, but whoever wrote it knew the nine too.
- **It is not the strongest such rule either.** The reader tried every pair of steps, 3 to 11 K up and 1 to 5 K down, in the forecast's model. 8 K up and 4 K down came out best, about 13,000 dollars a month ahead of
  9 and 3. Played in the same hundred months (`strongest.jsonl`), it earned 19.186 million a
  month. **That is 15,000 dollars [7,000, 23,000] a month more than the planner that learns**, which was behind in 59 months, level in 41 and ahead in none. Most of it comes from the ten
  months with the weakest catalyst, 131,000 dollars in each. The forecast's model had given 17,000 for this pair of steps.
- The stamped forecast said 0.32 for the rival that it knew, and that is what the first hundred gave. It said nothing about a stronger one.
- Being told the catalyst is worth 0.16 million a month more than learning it, in all three runs. Almost four fifths of that come from the 17 months
  with a weak catalyst, 0.73 to 0.74 million each.

`python3 -I second.py first/months.jsonl months.jsonl` prints these numbers again, and `python3 -I second.py months.jsonl strongest.jsonl` those of the third run.

## What changed on the way

**Before the forecast.** Twenty-five months of five days (3001 to 3025) were played first, to see whether the program runs. They showed two faults. The coldest
inlet that could be asked for, 12 K, lies below the law of the hydrotreater's bed and was always refused; it is 11 K now. And a planner asked every morning again
for a setting that had been refused. The first way of mending that brought a third fault: after a refusal a planner could hold the setting that ran twice, the
solver took no such problem, and until the end of the month the planner only sold. Now `unplanned` counts such mornings in every line of the results.
The changes hold for all planners alike.

**The forecast's own model** was changed twice and not once, as `forecast.md` says. After the first trial it learned that a planner asks no second time for what was
refused, which moved the first line from 4.49 to 4.46. After the second trial it read the sulfur from a table and not from a straight line, which moved the second line from 0.27
to 0.32. Both came before the stamp. `forecast.md` cannot be corrected without losing its stamp, so the correction stands here.

**After the first hundred.** An independent reader read the code, the forecast and the result before this commit and named three things, all mended here:

- `feels its way` moved 3 K at a time both ways. 9 K hotter after a bad diesel, as far as the window is wide, is far better.
- The program settled the real refinery's first hour after the first line, so the pause between two lines said how strong the catalyst is. It settles it before now.
- Several sentences promised more than the seal does.

## What this does not show

- That a lab reading settles the matter at a real refinery. Here the lab makes no error, the catalyst does not change, and one number is hidden. So one
  reading is nearly enough, and whoever is told the catalyst gains little.
- That the catalyst alone made the nine runs differ. The paper does not say what did.
- That a program in the same process cannot reach the truth. The seal keeps FORL's own crates out by types and by a feature that no lint watches; a player is kept
  out by the pipes. How long the program takes before its first line is not sealed.
- What a planner that is told the catalyst could earn at most. `is told the catalyst` is this one planner with the right number.
- What the money means. Prices, ships and tanks are made up, and so is each kelvin's part in the wear. The results grow with the distance between the prices of
  diesel and heavy oil, 280 dollars a ton here: at 70 dollars the forecast's model gives 1.42, 0.08 and 0.05 for its three lines. The price of heat hardly matters: at
  none 4.50, 0.33 and 0.16, at ten times as much 4.07, 0.24 and 0.18.
- What a limit on the tank would do. Here every hour's diesel is judged by itself. A tank in which a bad hour can be blended away would take most of what the
  second and the third line show.
- Whether hot running would be stopped elsewhere. The refusals of strong catalysts come from the lowest gas over oil among the plant's own runs, 156 Nm3/m3. That is where FORL's
  knowledge ends, and not a limit of the plant.
