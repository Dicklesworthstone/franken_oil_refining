# RC-09.2: the native world behind `WorldRunner`

Commit `ad0ff1bb86826f8a91ac9bc6d1bec1982be1e74b`, native aarch64 macOS (14 cores, shared with other work), on a clean clone. x86-64 was not run.

| Criterion | Where it is shown |
|---|---|
| 30 scripted days through the trait alone, zero residual at each step | `month.csv`: 904 calls, one row each, and no residual in any element, in mass or in energy. `test_rc_09_runner.txt`, `thirty_day_closure`. The balance is added up again from the stocks and from the plant's own list of what crossed the fence |
| Snapshot, restore and re-run give the uninterrupted digest from at least 20 random points | `restore.csv`: 24 points, one final digest. `restore_equals_uninterrupted`: 20 points inside hours, and one in each of four runs between the answers of the two seats |
| Any insertion order of same-instant events gives one digest | `same_time_order`: the opening's events, closes, seats and channels in eight orders, with two cargoes, a close, a gauge reading and both wakes at one instant |
| What the contract asks and the world lacks refuses 902 | `what_the_contract_or_the_world_lacks_refuses_902` and `refused_move_no_change`: closing a period, purchases, handoffs and their replies, model updates, wakes on anything but a clock, unknown verbs and arguments, unknown seasons, a foreign snapshot |

`test_decision_admission.txt` covers the one change to the world: a round sent move by move gives the outcomes and the stock of the same
round sent whole (`a_round_sent_move_by_move_gives_the_outcomes_of_a_batch`).

What differs from the bead's text:

- "Splitting an interval changes no stock": it does, a little. The unit rounds its products in every interval it settles, so 40 extra stops
  in the month move up to 160 µmol between the products. The feed drawn stays the same and the balance stays exact.
- "A refused move leaves the state digest unchanged": true of the physical state, the plant's settings and the balances. The digest of the
  whole simulation also covers the seat's used moves and the refusal itself, so it moves once a move has been admitted. A move refused at
  the door changes nothing at all.
- "The type cannot be passed to a scored path": there is no scored path yet. The guards are the type's name and the constants `LANE` and
  `GATE_ELIGIBLE`; the return types of the contract have no field for a lane.

What this does not show:

- A real refinery. The plant has three process units, four tanks and round numbers.
- Anything about what an actor can see. The runner is trusted and its refusals name hidden stocks. That is RC-09.3.
- A restore in another process. A snapshot is a handle into the runner's own memory.
