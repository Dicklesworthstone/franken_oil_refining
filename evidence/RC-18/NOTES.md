# RC-18: digests are cheap now, and stay so

The steps have their own evidence in `evidence/RC-18.1/` to `evidence/RC-18.7/`. This page puts them side by side. The bead stays open: it waits for RC-03.2.

## Before and after each step

Microseconds for one settled hour at the three sizes of RC-12.1, median of rounds that alternate between the two builds. Month 12 is the same hour after 365 releases of product.

| Step | small, month 1 | small, month 12 | middle, month 1 | middle, month 12 | large, month 1 | large, month 12 | Host |
|---|---|---|---|---|---|---|---|
| RC-18.5, a stream remembers its digest | 282 to 254 | 586 to 594 | 18,774 to 1,294 | 18,860 to 1,697 | 21,344 to 3,743 | 21,493 to 4,214 | aarch64 |
| RC-18.1, constants once | 574 to 425 | 1,440 to 1,271 | 2,865 to 1,700 | 3,793 to 2,554 | 8,236 to 6,717 | 9,053 to 8,130 | x86-64 |
| RC-18.3, tanks, contents and farm | 429 to 362 | 1,292 to 756 | 1,712 to 828 | 2,547 to 1,215 | 6,752 to 5,817 | 7,618 to 6,429 | x86-64 |
| RC-18.3, names of columns and kernels | 363 to 344 | 359 to 344 | 822 to 811 | 828 to 822 | 5,906 to 4,957 | 5,876 to 4,944 | x86-64 |
| RC-18.2, no growing buffer | 362 to 360 | 756 to 755 | 838 to 830 | 1,229 to 1,221 | 5,796 to 5,948 | 6,203 to 6,383 | x86-64 |
| RC-18.4, history is not read again | 415 to 394 | 848 to 397 | 946 to 875 | 1,378 to 868 | 7,021 to 6,857 | 7,385 to 6,593 | x86-64 |

Only the two numbers of one cell compare with each other. The hosts carried other work, and a row's "before" is not the row above's "after". RC-18.2 brought no speed. RC-18.6 and RC-18.7
were measured on generated plants with 14 and 31 units, because these three plants do not split enough to show them.

All steps from RC-18.1 on together, on an idle Apple M4 (`evidence/RC-18.4/times-aarch64.csv`): 173 to 110 at the small size, 947 to 238 and 2,577 to 1,561. RC-18.5 came before that and
is not in it. From before RC-18.5 to `f179844d`, on x86-64 in turns (`evidence/RC-28/NOTES.md`): 2.6 times as fast at the small size, 71 and 28 times.

## The criteria

| Criterion | State |
|---|---|
| Speed at three sizes before and after each step | the table above |
| Exact outputs unchanged, no pair of the digest list missing after the first four steps | `digests.csv` of RC-18.1, .2 and .3 and `test_rc_12_scaling.txt` of RC-18.5; README's outputs in the notes of each step. RC-18.4 and RC-18.6 changed digests on purpose |
| Month 12 within 5% of month 1 | below: at most 1.9% more |
| The nightly run fails when digests or bytes rise without a reason, or an hour takes 10% longer than the best on that host | `an_hour_digests_as_much_as_is_on_record_and_the_record_says_why` in `forl-world/rc_12_scaling` with its table `hour_cost.txt`; part `speed` of `scripts/gate/nightly.py` |
| The digest share at each size in the final profile | below |

## Where it stands

`plant_scaling time`, five times in a row on each host at `5d7870ae`; the figures are the best of the five medians. x86-64 is a Threadripper PRO 5995WX beside other people's builds (load
101 of 128 threads), aarch64 an Apple M4 Pro with little other work. The share is the time that it takes to hash one hour's records once more, without building them: the least that
the digests cost.

| Host | Size | Month 1, µs | Month 12, µs | Month 12 against month 1 | Digest share, months 1 and 12 | Refinery-years per core-hour |
|---|---|---|---|---|---|---|
| x86_64 | small | 315 | 317 | +0.8% | 39% and 39% | 1,306 |
| x86_64 | middle | 716 | 721 | +0.7% | 22% and 22% | 574 |
| x86_64 | large | 2,178 | 2,073 | -4.9% | 33% and 35% | 189 |
| aarch64 | small | 105 | 104 | -1.1% | 43% and 43% | 3,928 |
| aarch64 | middle | 207 | 211 | +1.9% | 27% and 27% | 1,987 |
| aarch64 | large | 640 | 633 | -1.0% | 41% and 39% | 642 |

Of the time at the full size 33 to 41% goes into digests now, where the profile of 2026-12-22 found 97%.

The same five rounds at `178ec443`, whose hours are the same code, gave at most 2.1% more for month 12. Its shares are not in the table: they were taken before the timed hours, and
on aarch64 the first one of each run was twice too high and more.

What this does not show:

- **What a refinery costs.** These plants have three units. Generated plants with 14 and 31 units stand in `evidence/RC-28/NOTES.md`, and BD-094 takes the reading that counts for BET-02.
- **All that a digest costs.** Building the records before they are hashed is not in the share.
- **A night that failed.** The nightly's part `speed` ran twice in a row on each host and found nothing red. That it turns red is shown with made-up times, in
  `scripts/gate/test_nightly.py`. The best time is kept per host, in the folder of its nights, so the first night on a new host compares with nothing.
