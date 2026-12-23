# RC-11.1: four casts live through the same month

Commit `5a96a8c3beb0184c7ba03c4bcd3a864abccba07a`, native aarch64 macOS (14 cores, shared with other work), on a clean clone. x86-64 was not
run: no `rch` worker had enough free disk. The casts are in `crates/forl-world/examples/provisional_casts.rs`. The month, the plant and the
prices are made up.

| Criterion | Where it is shown |
|---|---|
| The four casts of a seed meet byte-identical events from outside, whatever they do | `common_draws`, and `casts.csv`: 10 months, one `exogenous_digest` for the four casts of each. With one stream of random numbers for all casts, planted, the test fails |
| Two identical casts differ by exactly zero in every seed | `identical_casts_zero`, as fractions and by the digest of the whole season |
| The expected price change is exactly zero, from the step table | `prices_have_no_drift`: the steps are +1 and -1 and equally likely, and all 1,024 ways that ten days can go average to the first price in whole numbers, on grade and off |
| The idle and the scripted cast finish 30 days without special handling | `idle_finishes`, and `casts.csv`: 30 days in all 40 seasons |
| A season gives the same digest on 1 and on 8 workers | `worker_count`, and `rc_11_demo_season.sh --part casts`, which compares the two outputs byte for byte |

`outside.csv` lists every price, outage and cargo of the ten months. `test_rc_11_casts.txt` is the test record: 12 of 12 passed. On the same
commit the whole workspace passed, 2,774 tests, and so did the 7 lints.

What one month earned in cents of made-up money (`casts.csv`, seeds 1 to 10):

| Cast | Lowest | Mean | Highest |
|---|---|---|---|
| planner | 84.34 | 206.65 | 280.42 |
| scripted | 12.30 | 110.61 | 176.50 |
| idle | 3.92 | 27.27 | 50.95 |
| holder | -31.56 | -0.63 | 34.73 |

**Planted faults.** `planted.txt` has 24, each caught. In the last round one was not: a book that told the planner other prices to come. The
casts had just been given first prices of their own, and the test no longer looked at the book. It does now.

**Second reader.** Another session read the change at `9be7466`, with the event loop around it, and ran three probes of its own. It found one
fault and two gaps. The off-grade price was rounded, which gave the scripted cast a drift of 0.03 to 0.05 cents a month. Outages were tested at
a few start hours only. No test showed that the planner is told nothing about later days. `b7e1108` mends all three. The same session then read
the repairs, without running them, and found nothing against closing.

What this does not show:

- That a good planner wins in a real plant. Nothing here was measured in one.
- That ten months are enough to rank the casts. That is RC-11.2's question.
- Prices that follow each other, as real ones do. Here each stock's price moves by itself.
- That a cast without a seat's limits could not do better. The ceiling is RC-31.
