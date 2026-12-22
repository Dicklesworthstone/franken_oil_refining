# RC-09.2: the native world behind `WorldRunner`

Commit `2f1bcd3b9523ad76dcaf061f5c42d61914217528`, native aarch64 macOS (14 cores, shared with other work), on a clean clone. x86-64 was not run.

| Criterion | Where it is shown |
|---|---|
| 30 scripted days through the trait alone, zero residual at each step | `month.csv`: 905 calls, one row each, and no residual in any element, in mass or in energy. `test_rc_09_runner.txt`, `thirty_day_closure`. Every element is added up again from the stocks and from the plant's own list of what crossed the fence, and mass follows from the elements. Energy is read from the world's own totals |
| Snapshot, restore and re-run give the uninterrupted digest from at least 20 random points | `restore.csv`: 24 points, one final digest. `restore_equals_uninterrupted`: 20 points inside hours, and one in each of four runs between the answers of the two seats |
| Any insertion order of same-instant events gives one digest | `same_time_order`: the opening's events, closes, seats and channels in eight orders, with two cargoes, a close, a gauge reading and both wakes at one instant |
| What the two sides cannot say to each other refuses 902 | The contract asks, the world lacks: `what_the_contract_or_the_world_lacks_refuses_902` and `refused_move_no_change` cover closing a period, purchases, handoffs and their replies, model updates, wakes on anything but a clock, unknown verbs and arguments, unknown seasons and a foreign snapshot. The world has it, the contract has no place for it: physical closes, all notices of standing orders, wakes that a seat missed and the parts of a card that the world does not act on stay readable on the host (`Host::closes`, `notices`, `missed_wakes`, `moves`), shown by `thirty_day_closure`, `an_order_runs_its_rule_at_every_tick`, `a_seat_without_wakes_is_told_while_it_can_be` and `every_admitted_move_is_kept_whole` |

`test_decision_admission.txt` covers the one change to the world: a round sent move by move gives the outcomes and the stock of the same
round sent whole (`a_round_sent_move_by_move_gives_the_outcomes_of_a_batch`).

What differs from the bead's text:

- "Splitting an interval changes no stock": it does, a little. Every interval rounds what it draws and makes to whole units. 40 extra stops
  in the month move at most 1 µmol of any element in the feed tanks and 88 in the products; the test allows 40 and 160. The balance stays
  exact.
- "A refused move leaves the state digest unchanged": true of the physical state, the plant's settings and the balances. The digest of the
  whole simulation also covers the seat's used moves and the refusal itself, so it moves once a move has been admitted. A move refused at
  the door changes nothing at all.
- "The type cannot be passed to a scored path": there is no scored path yet. The guards are the type's name and the constants `LANE` and
  `GATE_ELIGIBLE`; the return types of the contract have no field for a lane.

An independent reader checked this work twice, first at `ad0ff1b` and then at a fix that was never merged. What it found, all fixed and
each with a test that fails without the fix:

- An installed standing order never ran its rule, because the host never asked the world to run it. The first test missed this: the
  fallback at the order's end set the same rate as its rule. The two rates differ now, and the month itself holds an order for three days.
- The rollback of a move that is admitted and then cannot run was not tested.
- A seat's answer did not acknowledge its order notices, so the same one came back at every wake, and notices that are not worth a wake
  never reached the seat.
- A wake that could not come, because the seat had used up its wakes or the season was over, was accepted and forgotten.
- With no wakes left for any seat, `advance_to_next_wake` reported the end of the season on its first day.
- Only a hash of a card's unread parts was kept, and `snapshot` and `balances` answered from the old world after a failed restore.

A second reader, another session, then read `171d8060` and ran eleven tests of its own. It found three more, fixed in the commit above:

- An order whose rules cost more than 64 was accepted, and then its fallback ran at every tick in place of the rules. The order's own
  `cost_bound` is the only limit now (`an_order_of_any_length_runs_as_written`).
- The host kept at most 4,096 order receipts, so a month with a five-minute order clock stopped for good at hour 341. No count that the
  host keeps is limited now (`a_fast_scope_clock_reaches_the_end`: 15 days, 4,320 ticks). A full month of 8,640 ticks was also run once,
  before the test was shortened for time.
- `Host::missed_wakes` lists only the first missed wake of each clock, and its description promised all of them. The description is
  right now.

It then ran its eleven tests again at the commit above (11 passed, 0 failed, native aarch64), read the whole change, and agreed to the
close. Its tests are not in the repository. They also cover replacing and revoking an order, a fallback that cannot run, two scopes in
either order, and a budget that runs out at each of 189 points.

What this does not show:

- A real refinery. The plant has three process units, four tanks and round numbers.
- Anything about what an actor can see. The runner is trusted and its refusals name hidden stocks. That is RC-09.3.
- A restore in another process. A snapshot is a handle into the runner's own memory.
