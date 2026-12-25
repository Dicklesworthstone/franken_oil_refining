# What the second round's 46 tests assert, and where the runner asserts it

`WakeRound` (`commands/rounds.rs`, `commands/rounds/recovery.rs`) and `DecisionCoordinator::queue_round` (`decisions/rounds.rs`) can go once the
owner has agreed to delete them. This list says what would go with them. "Port" is `tests/rc_09_port.rs`, "runner" is `tests/rc_09_runner.rs`,
"rounds" is `tests/rc_13_rounds.rs`. The tests of the second round are in `tests/concurrent_dispatch.rs` (C, 9 tests),
`tests/recovered_dispatch.rs` (R, 10), `src/commands/tests/rounds.rs` (U, 6), `src/commands/tests/rounds/recovery.rs` (V, 15) and
`src/decisions/rounds/tests.rs` (D, 6).

## Asserted for the runner too

| Behaviour | Second round | Runner |
|---|---|---|
| The order in which answers arrive changes nothing | C `all_reply_permutations…`, U `roster_and_reply_permutations…`, D `every_response_permutation…` | port `same_tick_conflict`, runner `same_time_order` |
| Role and seat decide who gets a tank; the other hears who won | C `declared_role_then_seat_order…` | port `same_tick_conflict` |
| Time waits until every seat has answered | C `partial_collection_cannot_advance_time…`, D `rounds_cannot_skip_unanswered_wakes…` | runner `time_waits_for_every_answer`; rounds `a_silent_seat_abstains…` (`close` refuses) |
| Missing, doubled, foreign and old answers are refused and change nothing | C `invalid_batches…`, U `invalid_identity_duplicates…`, D `missing_duplicate_unwoken…`, D `already_submitted_members…`, V `identity_checks…` | port `a_round_needs_every_port_once`; rounds `the_first_answer_stands…` |
| A seat's cap of moves | U `invalid_identity_duplicates…` | port `a_round_needs_every_port_once` |
| A reading that was not delivered cannot be cited, and such a move claims nothing | C `invalid_earlier_citation…` | port `lookahead_510`: the port turns the move away before the round |
| A seat reads only its own page, and what it was given does not change later | C `each_actor_reads_only_its_own_frozen_page…` | port `a_port_borrows_nothing`, `a_seat_does_not_learn_what_the_other_reads` |
| Branches and snapshots | C `independent_forks…`, U `citation_order…` (the forks) | runner `restore_equals_uninterrupted` (also between two answers), `a_branch_leaves_the_season_alone`; port `a_snapshot_keeps_the_answers` |
| All seats may stay silent, and the plant runs on | R `every_actor_can_time_out…` | rounds `a_player_who_leaves_does_not_stop_the_plant` |
| A silent seat claims nothing | R `a_timed_out_safety_seat…` | rounds `a_silent_seat_abstains…` |
| Repeats and arrival times leave no trace in the world | R `harmless_transport_retries…`, V `equivalent_replies…`, V `independent_host_event_interleavings…` | rounds `an_answer_to_the_second_delivery_is_an_answer` |
| Silence is not the seat's own abstention: same plant, different record | R `timeout_and_voluntary_abstention…`, V `timeout_is_final…` | rounds `silence_and_abstention_differ_only_in_the_record` |
| The same port comes again, twice at most, and buys no time | R `immutable_redelivery…`, V `retry_budget…`, V `reconnecting_near_the_deadline…`, V `recovery_policy_is_explicit…` | rounds `an_answer_to_the_second_delivery…`, `repeats_run_out_and_buy_no_time`, `the_first_answer_stands…` (limits of `Patience`) |
| The limit itself is too late | V `exact_cap_is_late…` | rounds `repeats_run_out_and_buy_no_time`, `a_silent_seat_abstains…` |
| The first answer stands against later ones and against the clock | R `accepted_batches_are_final…`, V `first_accepted_batch…` | rounds `the_first_answer_stands…` |
| A season with silent seats plays again without a clock | V `recorded_replay…`, R `immutable_redelivery…` | rounds `a_season_with_silent_seats_plays_again…`, `late_and_broken_lines…` |
| A failure of the host is nobody's silence | R `a_host_deadline_never_becomes…`, V `host_deadline_invalidates…` | rounds `a_round_that_the_host_drops…`: the host drops the round and asks for the ports again |

## Not asserted for the runner, and why

| Behaviour | Second round | Why not |
|---|---|---|
| A round is admitted whole or not at all, at every point where the work runs out or the queue fails | C `work_stops_during_complete_round…`, C `callback_and_queue_failures…`, R `every_admission_work_stop…`, R `callback_and_queue_failures…`, D `a_malformed_last_batch…` | **A real difference.** `ProvisionalRunner::answer` runs one move after the other. A single move is taken out again if it breaks down (runner `a_move_that_breaks_down…`), but if `answer` itself fails halfway, the seats before that point have moved, and the host has to go back to a snapshot. CONTRACT.md says so |
| Collecting answers costs metered work and can stop | U `incomplete_and_stopped_finish…`, V `every_recovery_transition_is_atomic…`, V `replay_log_copy…` | The round holds at most one port for each seat and does no work that grows |
| A half-collected round can be written down and taken up again | V `replay_of_partial_collection…`, R `immutable_redelivery…` | After a crash the host asks for the ports again. The answers that it had not handed over are lost |
| Two causes of silence, a count for each seat, and time that never runs backwards for a seat | V `elapsed_time_is_monotone…`, R `accepted_batches_are_final…` | The world records the reason `no-answer-in-time` with each move, which can be counted. Why a line was dead is the host's business, and so is its clock |
| A policy that was issued with the round cannot be replaced | R `the_issued_recovery_policy…` | The host makes the round, and the policy is its own. The world hears of neither |
| Latency, queues and outages of the service are refused | U `constructor_rejects…` | The runner has no input for them: a move acts at the instant of its wake |
| At most 64 seats | D `participant_bounds…`, U `constructor_rejects…` | The seats are those of the season's opening. No limit is asserted |
| The identity of a round binds pages, priority and limits; the order of citations does not count | U `round_identity_binds…`, U `citation_order…` | The runner's receipts bind the move and the wake, and the world's digest binds what was done |

Besides these tests, `examples/concurrent_dispatch.rs`, a section of README, and the website's engine use the second round.
