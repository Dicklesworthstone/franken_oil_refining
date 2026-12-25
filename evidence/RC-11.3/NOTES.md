# RC-11.3: the planner against one simple rule

Commit `65c6ffc8a423`, on native x86-64 Linux and native aarch64 macOS, each on a clean clone. The plant, its prices, cargoes and outages are made up.

**The card had flattered the planner.** It beat a cast that never moves, one that follows a calendar and one that sells nothing. A rule of one line
beat the planner: run flat out on days on which that pays at the prices of the morning, stop on the others, and sell everything at every wake.

| Months, in cents a month | Planner | Rule | Planner less rule |
|---|---|---|---|
| 1 to 200, the planner as it was | 173.54 | 176.08 | −2.53 [−3.96, −1.11] |
| 1 to 200, the planner now | 175.64 | 176.08 | −0.44 [−1.27, +0.40] |
| 201 to 400, the planner now, used for nothing before | 171.18 | 171.58 | −0.40 [−1.23, +0.43] |
| All 400, the planner now, on the card, price luck taken out | 173.41 | 173.83 | −0.42 [−0.98, +0.15] |

The first row takes the planner from `../RC-11/seasons.csv` and the rule from `seasons.csv` here. The intervals of the first three rows are the
mean and 1.96 standard errors. The last one is the card's own, from resampled months.

**What was wrong.** The planner's problem had to take every cargo whole. In the season, oil for which there is no room stays on the ship and is not
paid for. So on days on which running lost money the planner ran all the same, to make room. Now a plan may leave oil on the ship. In 168 of the
first 200 months that changes no amount, in 29 it brings more, and in 3 less.

**What is left.** The planner is not shown to beat the rule, and the numbers do not show that it is as good either: it may be up to a cent behind. In
this month there is little to plan. No price can be foreseen, both cuts of the product have one price, a barge comes every day, and the unit
can run twice what the ships bring. RC-11.4 is to make a month in which planning can pay. `month_study.py` is a small copy of the month in Python that
tried eight kinds, and `month_study.txt` is what it printed.

**One more fault is known and not mended here.** A ship can be up to ten hours late. If the gauge shows no cargo at the midnight at which it is due, the
planner writes that cargo off until the next midnight. This was found after the runs above. On 60 other months, 2001 to 2060, the planner of
this commit is behind the rule by 1.85 cents a month, with a standard error of 0.80. With the fault mended it is still behind, by 0.62 with one of 0.35. So the
answer on the card would not change. RC-11.4 mends it.

| Criterion | Where it is shown |
|---|---|
| The card names the rule as the bar and says with an interval whether the planner beats it. The same number for at least 200 months that were used for nothing | `card.txt`, 400 months: NOT SHOWN, −0.42 [−0.98, +0.15]. The third row above |
| The planner runs the unit on no day merely to make room, and a test on a month where it used to do so shows it | `nobody_runs_at_a_loss_to_make_room` plays month 91. On its days that do not pay, the unit runs less than 70 g of oil a day. That is the hour before the morning's order |
| A plan with a full tank is checked by hand | `what_does_not_fit_is_not_bought`: a tank that fills, one with room, a price that falls, and a day that pays. `what_stays_on_the_ship_is_not_missed`: ten days in the world. `the_plan_does_not_pay_for_what_does_not_fit`: the money account |
| The seasons of idle, scripted and holder keep their digests, and every month has a ceiling with an exact proof | All 600 of `../RC-11/seasons.csv` are here again with the same digest. `card.txt`: proved for 400 of 400 months |
| No sentence says that planning pays in this month | README, CHANGELOG, `crates/forl-world/CONTRACT.md`, `docs/delivery/bridge_plan.md` and `registries/goals.toml` (GOAL-04) |

- `test_*.txt` are the test records. `planted.txt`: 11 faults planted one at a time in the planner, the money account, the rule and the card. All were
  noticed. In a first run two were not: a plan that counts the highest price of oil in place of the lowest, and one that expects more oil than the
  tank holds. The last two tests above are there because of them.
- `scripts.txt` has how the end-to-end scripts ended on both hosts. The cards, the 2,000 seasons and their digests are the same on both, byte for byte. The test records are the ones from x86-64; those from
  aarch64 passed the same tests.

**What this does not show**

- That no simple rule is better. Three others were tried on months 1 to 200: running whatever the prices are brought 172.84, and stopping already
  when a kilogram of oil brings less than 1.5 or 3 cents brought 176.23 and 175.54.
- That an independent reader has checked this. None has.
- Anything about a real refinery, or about managers who learn.
