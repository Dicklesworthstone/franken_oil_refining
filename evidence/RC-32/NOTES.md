# RC-32: a few days solved exactly, a month bounded by blocks

Commit `106da2bae5bf9f463637d4631d64d0920ffc9fe3`, native aarch64 macOS (14 cores, load average 16 at the start), release build, one core, on
a clean clone. x86-64 was not run.

| Criterion | Where it is shown |
|---|---|
| All 200 five-day problems solve in both variants and pass the checker; medians under 20 and 50 ms | `windows.txt`: 5.4 ms for the planner, 19.2 ms for the ceiling |
| Overflows at 5, 7 and 10 days | `windows.txt`: none in 1,200 solves |
| Two 5-day blocks are never below the single optimum of 10 days, over 200 months with good, random and zero prices | `test_rc_32_horizon.txt`, `blocks_never_below_optimum`: 200 of 200 compared |
| A 30-day ceiling takes under 2 s, and its distance from the best plan found is printed | `season.txt`: 0.18 s median, 0.31 s at most. The ceiling lies above the season that was played by 14.5% of what that season gained, 24.8% at most. Measured against the final value instead of the gain it is 8.5%, 12.4% at most |
| The two-day case worked out by hand | `test_rc_32_horizon.txt`, `hand_case` |
| The same inputs give the same digest and row order | `test_rc_32_horizon.txt`, `same_inputs_same_problem` |

Where the 14.5% comes from: with yields that are known to 1/1000 the same ceiling is 3.4% of the gain above the played season. The rest is the price of
a yield range that the ceiling must cover and the planner cannot use. Tighter yield ranges help more than longer blocks.

What this does not show:

- A real plant. The plant, its yields and its prices are generated.
- That the played season is close to the best possible one. "Above the played season" is a bound on what better play could still earn.
- The block test for the ceiling's wide yields. The single 10-day optimum is compared with blocks that use the planner's yields;
  `outward_never_below_exact_yields` covers the step from those to the wide ones.
