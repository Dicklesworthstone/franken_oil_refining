# RC-09: the first `WorldRunner` and `ActorPort` over the native world

Commit `4f0dc0d9e5890267133d1403c932b0437dc8f331`. The parts are RC-09.1 (the map of the contract), RC-09.2 (the runner) and RC-09.3 (the port), all closed. This bead checks them
together at the commit above, on native aarch64 macOS and on native x86-64 Linux.

| Criterion | Where it is shown |
|---|---|
| 30 days with scripted seats, through the two traits only, without a residual in mass, elements or energy at any step | `thirty_day_closure` in `test_rc_09_runner.txt`: every call of the month is one of `WorldRunner`. `a_month_through_both_traits_closes_at_every_step` in `test_rc_09_port.txt` lets the seats act through `&mut dyn ActorPort`: 61 rounds, 123 moves asked for, 120 of them told as applied before the end. It ends in the same physical state |
| Snapshot, restore and a second run give the digest of an uninterrupted one | `restore_equals_uninterrupted` in `test_rc_09_runner.txt`. `a_snapshot_keeps_the_answers` shows that a seat's message and the answers in it come back too |
| A move that cites what is not available yet is refused 510. Who loses at one instant learns the winner's id and nothing else | `lookahead_510`, `same_tick_conflict` and `a_seat_learns_only_that_it_lost_to_the_other` |
| An actor cannot reach `snapshot` or a state that it has not observed | four examples that must not compile, in `crates/forl-world/src/provisional/port.rs`: `test_doc.txt` |
| The list of mismatches stands on BD-140 and BD-149.2, each with a proposed change or a reason for none | P1 to P8 as a comment on both beads, from `docs/delivery/gym_contract_map.md` |

- The whole suite without xtask ran at this commit on the aarch64 machine: 386 test targets, 2,748 tests, none failed. On the x86-64 machine
  `cargo check --workspace --all-targets --locked`, xtask's own 387 tests and its lints passed at this commit.
- `scripts/e2e/rc_09_contract_map.sh` finds a row for each of the 69 public items: 19 exact, 32 convertible, 9 unavailable, 9 in conflict.

What this does not show:

- In the joint month the ports are handed out and taken back with `ports` and `answer`. Both are methods of the provisional runner and stand in
  neither trait.
- The residual in mass is worked out from the elements. The energy total is the world's own, as in RC-09.2.
- The seats of the joint month follow a script and cite nothing. Seats that read and plan are RC-10 and RC-11.
- **A leak that these tests did not see.** RC-27 found that a refused shipment told a seat that a tank is empty. A seat without gauges could learn
  from it what tanks 3 and 4 had held. The twin worlds of RC-09.3 keep those tanks filled, so no refusal differed there, and
  RC-09.3's notes had said so. RC-27.1 mends it and is still open at the commit above.
- At its port the loser of a conflict reads `LostTo` with the winner's id, and no code. The world's own refusal has 702 `same_tick_conflict`.
- This runner is for one made-up season. It is not sealed, scores nothing, and BD-149.2 replaces it.
