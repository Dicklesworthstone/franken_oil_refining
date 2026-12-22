# RC-18.5: a stream remembers its own digest

Commit `106da2bae5bf9f463637d4631d64d0920ffc9fe3`, native aarch64 macOS (14 cores, shared with other work), on a clean clone. x86-64 was not run.
The first measurement ran at `9b8c68c`, an earlier build of the same change that is on no branch. Its code in `forl-stream`,
`forl-tankage` and `forl-world` is that of `832d755`, the commit that landed.

The bead asks for a script `rc_18_digest_cost.sh`. It was not written: `scripts/e2e/rc_12_speed_curve.sh OUT BEFORE` measures the same
hour, compares it with an earlier reading and stops if a digest or a final state differs.

| Criterion | Where it is shown |
|---|---|
| RC-12.1's digest list is identical at all three sizes | `test_rc_12_scaling.txt`: the 194 rows on record are produced again. `scripts/e2e/rc_12_speed_curve.sh` also compares the final states of all three plants with RC-12.1's and stops at a difference |
| Every exact output in the workspace is unchanged | `suite.txt`, the whole suite at this commit: 2,229 tests in the crates and 365 in `xtask`, none failed. No golden value was edited |
| At most 39 inventory digests an hour at the middle size | `second/table.md`, last column: 22 at every size. Before: 111 small, 727 middle and large |
| The time before and after, at three sizes | `first/table.md` and `second/table.md`, columns "Before" and "Gain" |
| 1,000 random runs find no difference | `test_rc_18_random_moves.txt`: 12,000 moves, of which 7,928 taken, 4,072 refused and 1,987 undone. A debug build computes every remembered digest again at each use and stops at a difference |
| No way to change a row after construction | `crates/forl-stream/src/inventory.rs`: the fields are private to that file and no method there takes `&mut self` |

Microseconds for one settled hour, median, before (RC-12.1) and after (two measurements on 2026-12-22):

| Plant | Month | Before | First | Second | Gain |
|---|---|---|---|---|---|
| small | 1 | 282 | 254 | 314 | none |
| small | 12 | 586 | 594 | 690 | none |
| middle | 1 | 18,774 | 1,294 | 1,519 | 12 to 15 times |
| middle | 12 | 18,860 | 1,697 | 1,896 | 10 to 11 times |
| large | 1 | 21,344 | 3,743 | 4,038 | 5.3 to 5.7 times |
| large | 12 | 21,493 | 4,214 | 4,702 | 4.6 to 5.1 times |

The full-size plant went from 19 to about 100 refinery-years per core-hour. The target is 300, and three of the six units are not in the
plant yet.

What this does not show:

- A calm host. The load average was 9.9 at the first measurement and 13.0 at the second, and the second is 8% to 24% slower. In the first,
  the two runs differ by up to 6.4%; in the second by at most 4.5%.
- A gain at the small plant. There is none: its time goes into other digests.
- What is left at the large size. Of 5,280 digests an hour 83% are still repeats, now of tanks and their contents. RC-18.3 is about those.
