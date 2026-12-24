# RC-10: plan, act, settle, compare

Commit `4f0dc0d9e5890267133d1403c932b0437dc8f331`. The parts are RC-10.1 (from readings to a plan and to moves) and RC-10.2 (the account), both closed. This bead runs them together
once more at the commit above, the tests and the whole script, on native aarch64 macOS and on native x86-64 Linux. RC-10.1 and RC-10.2 had run on
aarch64 only. All tables are the same bytes on both.

| Criterion | Where it is shown |
|---|---|
| One command runs ten days: observe, plan, act, settle, compare. Every planned action is applied or refused with a code | `scripts/e2e/rc_10_money_loop.sh`, one script and two calls: `--part plan` plays ten days (`evidence/RC-10.1/moves-*.csv`), `--part gap OUT 10` settles and compares ten days (`ten-days/` here) |
| Planned less realised contribution is the sum of the five causes, exactly | `parts_sum` in `test_rc_10_gap.txt`, in exact fractions. The amounts in `gap.csv` are rounded and may miss their total by 1 in the last place |
| Over 300 twin worlds that redraw every hidden parameter, no digest of a plan changes | `twins.csv` here: 300 twins with the right table and 300 with a wrong one. Each of the 36 hidden fields (31 at RC-10.2) had another value in at least one twin, and no byte sent to a seat and no move differs |
| With the planner's table corrected, the yield part is exactly zero | `corrected_table_zero`, for the yields that the unit really had, put into the plan that was made |
| The independent checker accepts every plan that is applied | the verdicts in `evidence/RC-10.1/days-*.csv`, and `rejected_certificate_not_applied` |

- The seven other tables of the script are byte for byte those committed on 23 December (`days-*`, `moves-*`, `gap`, `stocks` and `deliveries`). RC-18 has changed digests since then, but no amount.
- The bead names a test `rc_10_loop`. It became `rc_10_plan` and `rc_10_gap`.

What this does not show:

- **The twins are drawn alike.** 0 of 300 bounds the share of leaking worlds below 1% with 95% confidence for worlds drawn like these and for this
  planner. It only ever lifts. RC-27 found a leak that takes a shipment: a refused one told that a tank is empty. RC-27.1 mends it and is
  still open at the commit above. The twins' month has no outage, so none was drawn again.
- **A planner with the right table still has a yield part**, 0.05 of 235 cents in `evidence/RC-10.2/`. Its table is in parts of 10,000, and the
  unit rounds to whole reactions.
- Prices, plant and the error in the planner's table are made up, so the size of the gap says nothing about BET-05.
