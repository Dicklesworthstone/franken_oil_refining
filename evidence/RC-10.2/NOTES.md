# RC-10.2: what the month earned, and which of five causes separates it from the plan

Commit `1eea377a5b31dc08ad538a068073fe2ebd3d2793`, native aarch64 macOS (14 cores, shared with other work), on a clean clone. x86-64 was not
run: no `rch` worker had enough free disk. The account is `crates/forl-plan/src/gap.rs`, and the settlement is
`crates/forl-world/examples/provisional_money.rs`. The month, the plant and the prices are made up.

| Criterion | Where it is shown |
|---|---|
| The five parts sum to the gap exactly, in the canonical order and as Shapley shares | `parts_sum`: seven worlds at every midnight, and 300 made-up pairs of seasons. `gap.csv` has 30 days of the seven worlds, 1,085 rows. The program stops unless the parts add up as fractions |
| With the corrected yield table, the yield part is exactly zero in every order | `corrected_table_zero`, in the three worlds where the table is wrong |
| The declared table error is recovered exactly when no other cause is active | `single_cause_recovered`: 200 of 10,000 parts booked as product. It does the same for each of the other four causes |
| One constant on every sales price raises the contribution by that constant times the mass sold | `price_shift`, in all seven worlds |
| Selling on the last day at the stock's value, or keeping it, gives the same contribution | `draining_tanks_gains_nothing`, for all five stocks, on grade and off. Oil is the crude, residue the intermediate |

`two_causes_by_hand` has an interaction worked out on paper, and `order_range` compares every share with a second calculation that goes
through all 120 orders.

30 days, in cents of made-up money, as Shapley shares (`rc_10_money_loop.sh --part gap`):

| World | Planned | Earned | Price | Yield | Volume | Timing | Quality |
|---|---|---|---|---|---|---|---|
| as told | 235.70 | 235.28 | 0.00 | +0.05 | -0.16 | -0.31 | 0.00 |
| wrong table | 245.44 | 238.22 | 0.00 | -6.55 | -1.55 | +0.88 | 0.00 |
| another unit | 235.70 | 62.46 | 0.00 | +42.52 | -12.82 * | +17.95 | -220.89 |
| another market | 235.70 | 280.15 | +44.56 | +0.05 | -0.19 | +0.03 * | 0.00 |
| late cargo | 235.70 | 237.36 | 0.00 | +0.05 | +0.66 | +0.95 | 0.00 |
| no barge on day 7 | 235.70 | 236.08 | 0.00 | +0.05 | +0.66 | -0.33 | 0.00 |
| all at once | 245.44 | 133.48 | +59.61 * | +92.54 | -24.30 * | +2.06 * | -241.85 |

`*` marks a share whose sign depends on the order in which the causes are changed. `gap.csv` gives its lowest and highest value.

- **Stock.** `stocks.csv` has a price for each of the five stocks at the start and at the close. A stock without one refuses the season
  (`a_stock_without_a_value_refuses`).
- **A delivery that never left** keeps its planned row with the day, the mass and the code of the refusal (`deliveries.csv`, code 702).
- **Notes and tanks** agree to 1 mg over the 30 days.
- **Fractions.** The largest denominator is 2,458,045,560,000, and the declared limit is 2^80.
- **Leaks.** `twins.csv`: 300 twin worlds with other hidden numbers behind the same gauges, once with the right table and once with the wrong
  one. No byte that a seat was sent, and no move, differs. All 31 hidden fields had other values.

**Planted faults.** `planted.txt` has 26, each caught. In the first round of 24, two were not: a yield of zero for a mode that never ran, and
a delivery booked a day late. `1eea377` adds the tests for them.

**Second reader.** Another session read the change at `eaee0cf`. Two of its three findings were in this part: a run without feed lost its
changes, which is now refused, and a refused delivery did not stand with the planned one. `f1b94e7` mends both. The same session then
read the repairs and the two tests of `1eea377`, and worked them out by hand. It ran nothing itself, and found nothing against closing.

What this does not show:

- Nothing about BET-05. The yield error of 200 parts in 10,000 was chosen by us, so the size of the gap is ours as well.
- The settlement knows the true prices, and nobody disputes a delivery. The ledger (BD-125) and the five-way blame (BD-181) are still to come.
- Handling costs, demurrage and the price of steam or power are not in the contribution.
- 0 of 300 bounds the share of twin worlds that differ below 1% with 95% confidence, for worlds drawn like these and for this planner.

What differs from the bead's text: a fraction past the declared size refuses with a typed error, `GapError::TooLarge`, and not with code 903.
`forl-plan` is not registered as a raiser of 903, and that question is with the owner.
