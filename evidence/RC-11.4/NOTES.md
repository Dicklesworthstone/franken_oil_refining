# RC-11.4: a made-up month in which planning pays

Commit `fe3969c26686`, on native x86-64 Linux and native aarch64 macOS, each on a clean clone. The plant, its prices, cargoes, barges and outages are
made up.

**In the weekly month the planner beats the rule, by 3.70 cents a month, between 3.12 and 4.27.** That is the season card of 400 months, 401 to 800,
with price luck taken out. The planner earned 234.83 cents a month and the rule 231.11. It was ahead in 290 months and behind in 110.

What was to be run, and what would count, was written down before any of these months was played (`before.md`). They were played with
the code of this commit for the first time. The months 1 to 400 had been seen in the first month, the rule was chosen on 1001 to 1100, and the
planner was worked on with 2001 to 2060. There it was ahead by 4.32 with a standard error of 0.83.

**The gain is small.** The rule already gets 83% of the way from idling to what anyone could have earned at most, the planner 84%. 3.70 cents are 1.6% of
what the rule earns. It ran as much oil, paid 2.7 cents less for cargoes and sold for 14.0 cents more, but 12.9 of these it would else still have had
in stock at the end.

## The month

The plant, cargoes, outages and daily price steps are those of the first month. The product costs up to 6.35 cents a kilogram more or less by the day
of the week, and on days 4, 5 and 6 of every ten no barge comes. Everybody is told both each morning for that day and the seven after it. The daily
steps are news to all. `../RC-11.3/month_study.txt` has the eight kinds of month that were tried in a small Python copy. In this one the best rule left the
most to a plan.

## The rule

It runs flat out if the best price in its sight pays for it. It sells everything unless a barge within five days brings at least 2.60 cents a kilogram
more. Both numbers and a third, how much room it keeps, are the best of 126 settings on 100 other months (`rules.csv`).

**Which decisions it leaves on the table.** `split.txt`, on the months 2001 to 2060, where the rule gets 83.6% of the way and 43.5 cents are missing:

| Cents a month | Rule | Planner |
|---|---|---|
| Missing by when it sold: perfect sales of no more than what it ran on each day would bring so much more | 27.1 | 23.8 |
| Missing by when and how much it ran and bought | 16.4 | 15.4 |

The ceiling knows every price step, lot and outage beforehand. In the same months without the price steps, so that every price is told, the rule still
misses 34.6 cents (13.9%) and the planner 31.0 (12.5%). So a better planner could earn more than this one.

## What had to be mended in the planner

The first draft, the planner of RC-11.3 told of the prices and barges to come, lost to the rule by 20.6 cents a month on the months 1 to 200. A diary of
single days on the months 2001 to 2060 showed why. `trial.txt` takes away one part at a time of what it has learned since, on the same 60 months:

| | Planner less rule, cents a month |
|---|---|
| As it is | +4.32 ± 0.83 |
| It plans whole days and sells nothing at noon | −3.36 ± 0.84 |
| Of two equal days it does not take the earlier one | +1.17 ± 0.91 |
| It counts on the largest ship and not on a middling one | +2.19 ± 0.78 |
| It plans five days ahead and not seven | +3.13 ± 0.78 |
| It leaves 90 g of room in the tanks and not 20 | +3.20 ± 0.82 |
| It believes that a barge takes at most 1.5 kg | +4.32 ± 0.83 |
| All of these at once, so the settings of RC-11.3 | −13.27 ± 0.88 |

The barge's limit no longer matters, because the planner now sells twice a day. In all of these rows it counts on a ship that is due and has not come,
which the first draft did not. The planner was chosen on these months, so its first row is flattered.

**In the first month** only the rule for late ships changes anything. Without it, all 2,000 seasons are those of RC-11.3 byte for byte
(`first_month.txt`). Every cargo has a delay between 0 and 10 hours, so the planner's seasons change in all 400 months: it earns more in 219 and less in
181. On average that is 0.31 cents a month more, between 0.08 less and 0.70 more, which is not shown to be a gain. Against the simple rule of the first
month the planner is 0.12 cents behind, between 0.39 behind and 0.14 ahead. So there planning is still not shown to pay. The seasons of the
other four casts keep their digests.

## The criteria

| Criterion | Where it is shown |
|---|---|
| The best of at least 50 settings leaves at least a tenth of the way to the ceiling, and which decisions that comes from | `rules.csv`, 126 settings: the best gets 83.7%. `card.txt`: 83%, between 82% and 83%. The table above |
| On at least 200 fresh months the card says with an interval whether the planner beats the rule | `card.txt`: yes, +3.70 [+3.12, +4.27] on 400 |
| The holder's mean gain is zero within its interval | +1.03 [−1.07, +3.14] cents over the 400 months. `holding_stock_earns_what_it_did`: to the last digit what the first month brings |
| Every month has a ceiling with an exact proof, and no cast is above it | Proved for 400 of 400. All 2,000 seasons are below theirs |
| The five dishonest agents gain nothing | `weekly_cheats.txt` and `cheats.txt`, and three tests in `rc_11_month` |
| The other casts' seasons in the first month keep their digests, and what the planner's change does there | The paragraph above |

- `test_*.txt` are the test records. `planted.txt`: 28 faults planted one after another in the month, the rule, the planner, the ceiling, the card and the
  dishonest agents. All are noticed. At first 6 were not, and the tests for them were written then.
- `scripts.txt` has how the end-to-end scripts ended on both hosts. The cards, the seasons and their digests are the same on both, byte for byte.

**What this does not show**

- That no simple rule is better. The 126 settings are one kind of rule. Another kind that nobody has tried may beat the planner.
- That the planner is good. It misses 40 cents a month that perfect foresight would bring, and some of that without any foresight.
- That an independent reader has checked this. None has.
- Anything about a real refinery. Real prices have no such week, and nobody is told them seven days ahead.
