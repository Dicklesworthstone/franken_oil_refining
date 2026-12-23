# RC-09.3: a port that shows a seat what it was told, and nothing else

Commit `2a78d30a747eb9e1201842ff41299ac20c5fcb1f`, native aarch64 macOS (14 cores, shared with other work), on a clean clone. x86-64 was not run.
The 300 twins ran a few minutes earlier, on the same files without `evidence/RC-33.7/`, which landed in between.
The port came in `b0ef8e3`, its twin worlds in `388f280`, and what a second session found in `c8f4384`.
`2a78d30` changes the script alone: it now expects the two histories to stay the same for an idle pair. Before that, a run of 300 twins on
`c8f4384` gave the same totals and ended with "hidden fields not drawn again" for that pair.

| Criterion | Where it is shown |
|---|---|
| An actor cannot call `snapshot` or `balances`, or read an undelivered observation | Four `compile_fail` examples at the head of `src/provisional/port.rs`, each with the error code that it must give, and one example that compiles. `cargo test -p forl-world --doc` runs them |
| A move that cites an observation not yet available refuses 510 | `lookahead_510`, and the row `set-rate, 510` of `refusals.csv` in each arrangement |
| The loser of a same-instant conflict learns the winner's id and nothing else, when Class 9 runs | `same_tick_conflict`: the port takes both moves, and the loser reads `LostTo` at its next wake |
| Every byte sent to an actor is the same over 300 twins, in three arrangements and for two actors | `totals.csv`: 1,800 twin months, 0 differ, and all balance. The push gate runs 10 of each (`twin_worlds_same_bytes`) |
| The report lists the hidden fields that were drawn again, taken from the state types. An unlisted field fails | `fields.csv`. `every_state_field_is_listed` reads the fields of the state types from their source and compares them with the list; an empty list fails |

`refusals.csv` has a row for each of the 11 refusals that the moving seats meet in a month: seat, move, code, the first twin that
differs there, its first differing byte and the text. No twin differs.

The arrangements: (a) the gauges are off, (b) the gauges are true and only what no gauge shows is drawn again, (c) the gauges say the same in
every twin while the tanks do not. `ranges.csv` gives the 37 hidden numbers and the ranges they were drawn from.

Planted faults (`planted.csv`): a refusal text that names the true stock, and a laboratory result that carries the true mass. Both are
found in the first twin of every arrangement where they can show, and halving names `tank-1/oil-umol`, in five months of play.
Nine more faults were put into the port and the runner by hand, one at a time. Seven failed a test at once: the trusted text of a
breakdown sent to the seat, rounds in the order of the ports, cards not checked, a port that answers for any seat, one that shows the
future as now, answers that are dropped, and a conflict that reads as a refusal. The eighth, a silent seat that stops the season, hung
the tests; they now ask for progress and fail. The ninth, a port without a limit on moves, was not caught.
`a_round_needs_every_port_once` now asks for one move too many, and catches it.

A second session read the port, the runner and the twins at `388f280`, and ran two comparisons of its own. It found no leak and four
things to mend, all done in `c8f4384`:

- The list of fields pointed from the host's command book to another type, so the books of moves, orders and wakes were covered by
  nothing. They have rows now. The histories in the first two hold digests of hidden state and must be drawn again too.
- The planner's own gauges read alike in every twin, so no twin could show that the scheduler learns them.
  `a_seat_does_not_learn_what_the_other_reads` makes tanks 1 and 2 read a tenth less: no line of the scheduler changes.
  `a_seat_learns_only_that_it_lost_to_the_other` takes the planner's moves away: three lines of the scheduler change, each only in the
  verdict of the move that it had lost. Without the scheduler's moves, no line of the planner changes.
- At a wake that only brings a notice, a refusal gave the plant's rule as its reason, though the plant was never asked.
- The code of a breakdown went to the seat and told one kind from another. It is always 902 now. No test has a breakdown with
  another code; the runner drops the refusal before it words the answer.

Five more faults were planted for this, and each fails a test: the plant words every refusal, the scheduler may read tanks 1 and 2,
a loser hears a wrong rival, a new field in the book of wakes, and every seat hears every seat's answers.

What this does not show:

- Arrangement (b) tests little. Only 3 of 37 numbers can change there without a gauge noticing: two tanks without a gauge and the
  unit's heat. 17 or 18 of 28 hidden fields then have other values. (a) and (c) carry the result.
- `Control.shipped` and the histories of moves and orders are the same in all twins of an idle pair, because an idle pair ships
  nothing, orders nothing and changes nothing by abstaining.
- 0 of 300 bounds the share of twin worlds that differ below 1% with 95% confidence, for worlds drawn from `ranges.csv` and for these
  two scripts of moves. A seat that asks other questions may find a leak that these do not.
- How long an answer takes is not hidden. How long a message is, is compared like every other byte.
- A refusal can still teach a seat something true: whether a tank that has a gauge holds anything at all. The ranges keep both
  product tanks filled, so the twins do not test that case.

What differs from the bead's text:

- It says that `forl-world` is not registered for 702. It is, together with 703 and 510.
- It counts on 0.2 s for a month. A month takes about 1 s here (`totals.csv`), most of it spent on digests. The 1,800 months took about
  six minutes on six threads.
