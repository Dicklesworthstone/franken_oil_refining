# RC-10.1: from what the gauges said to a checked plan, and from the plan to moves

Commit `1eea377a5b31dc08ad538a068073fe2ebd3d2793`, native aarch64 macOS (14 cores, shared with other work), on a clean clone. x86-64 was not
run: no `rch` worker had enough free disk. The planner is `crates/forl-world/examples/provisional_planner.rs`. The month, the plant, the
prices and the yield table are made up.

| Criterion | Where it is shown |
|---|---|
| Ten days run end to end, and every planned action is applied or refused with a code | `days-*.csv` and `moves-*.csv`, from `rc_10_money_loop.sh --part plan`: two plants, ten days, 21 moves in each, all applied. Refusals with their codes are in `a_refused_move_keeps_its_refusal` and `a_refused_order_is_not_replaced`, and in the world without a barge under `evidence/RC-10.2/` |
| The checker accepts every applied plan | The column `certificate`: 10 plans, each accepted with a gap of 0. `rejected_certificate_not_applied` spoils the solver's answer in four ways. The checker finds each, and the old plan is played on until it is used up |
| A contradicting observation triggers a replan and withdraws the old plan's remaining moves | In the plant that makes more product than the table says, seven of ten midnights contradict the plan. Each brings a new one and withdraws three or four days of the old. `replan_on_contradiction` reads the moves that the world was sent: from that midnight on none belongs to the old plan |
| A known two-cargo, two-product case gives the plan worked out by hand | `known_two_by_two`: three days, two cargoes, two products, worth 5,316 |

In the plant that the table describes, no reading contradicts a plan in ten days (`days-as-told.csv`), nor in the whole month
(`ten_days_and_the_month`).

**What the planner may see.** Its input is the port's message (RC-09.3), and it has no reference to the world. `inputs_are_observations_only`
checks what it reads, and 300 twin worlds with other hidden numbers bring the same moves (`evidence/RC-10.2/twins.csv`).

**Planted faults.** 26 mistakes were put into the planner, the season and the account, one at a time. All are caught
(`evidence/RC-10.2/planted.txt`).

**Second reader.** Another session read the change at `eaee0cf` and found three things to mend. One was in the planner: a move that its port had
refused was later booked as applied, because the next move of that seat got its number. `f1b94e7` mends it. The same session then read
the repairs and the new tests up to `1eea377`, and worked three cases out by hand. It ran nothing itself, and found nothing against closing. It
pointed out that an order which its own port refuses has no test: that is tested for lifts, and for orders that the world refuses. All three
go through the same line of the planner.

**How it reached `main`.** An automatic commit put these files on `main` on 2026-12-22 at 20:47, before the whole suite had run on them.
`a_day_in_two_modes_is_not_played_on` was red there until `f1b94e7` at 22:29. The test's scenario was wrong, not the planner: HiGHS gives
the planner's answer for the same five days. The scenario was changed and the assertion was not.

What this does not show:

- The planner knows every price of the month and both cargoes from the start. Nothing here tests planning under uncertain prices.
- Its yield table is given, not fitted from observations (BD-147), and the solver sees yields rounded to thousandths. In the second plant the
  table stays wrong, so the planner is contradicted again and again and learns nothing from it.
- A reading contradicts a plan when a tank is off by more than half a percent of what it can hold. Smaller errors are added up from day to day.
- The rate moves in steps of 5,000 µmol/h, because a scope of standing orders takes 128 actions. The rest is made up on later days.
- An order runs one mode. If a plan wants both on one day, the one with more to run is played and a new plan is made at the
  next midnight.
