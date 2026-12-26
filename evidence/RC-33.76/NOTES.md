# RC-33.76: a NaN no longer passes for a small gap, and the refinery's day is the same on Linux and on a Mac

**Both holes are closed, and all six criteria are met.** Before, 47 of 59 scripts accepted a table with a NaN in its first or last number. Now none does. The refinery's day has the digest `4d25b37c` on x86-64 Linux and on aarch64 macOS. Before, 27 of its 297,288 numbers differed in the last digit.

Recorded on 2026-12-26 (UTC) on clean clones of commit `af75cfdc9099c4cc486cea1da3bf17572a0833ef`, on x86-64 Linux and, for the day and both guards, on aarch64 macOS. The whole workspace passed on x86-64 on the same commit (3,625 tests, 0 failed).

| Criterion | State | Where it is shown |
|---|---|---|
| Before: the tool, run on the scripts as RC-33.75 left them, reports accepted plants | Met. 91 of 126 plants were accepted, by 47 scripts. The tool ran on the scripts and tables of `4eb37556`, the commit before this one, where both are still those of RC-33.75 | `planted_before.txt` |
| After: every plant in every table that a script keeps is refused | Met. 126 plants, 0 accepted | `no_nan_planted.txt` |
| Every script still agrees with its true table, and every table is the same to the byte | Met. 59 scripts, 111 tables, 0 changed | `no_nan_true.txt`, `no_nan_log.jsonl` |
| The end-to-end script runs the tool, and proves that the tool notices a script whose mend is taken out | Met. Without its mend the pumps' script accepts both plants, and the tool says so | `no_nan_unmended.txt`, `no_nan_log.jsonl` |
| The day has the same digest on both machines, from the same commit | Met: `4d25b37c8e7324c131ccfdd880c26c389e48028eef6a56e0b9a2890489f4f218` | `day_log.jsonl`, `aarch64_day_log.jsonl` |
| Every number of that day is within 1 part in 10^12 of RC-33.75's, and no row comes or goes | Met. 50 of 297,288 numbers moved in 19 hours, by at most 2.0 parts in 10^15 of the number | `older_numbers_moved.txt` |

## What was wrong

**A comparison with a NaN is false.** So `if gap > limit` lets a NaN pass, and `max` may leave one out. Most scripts compared their table that way. No table held a NaN when this was found, so no result of the twin was wrong. One script had made a NaN itself: `hydrogen_stack_reference.py` divided 0 by 0 where table and calculation both say 0.

**The platform's mathematics is not the same everywhere.** `xtask check-libm` keeps powers, logarithms and roots of the platform's library out of FORL's libraries. It doesn't read examples, and the refinery's day is written by one. Three examples, and six files that they share with tests, called such functions. The last digit of a few results then hung on the operating system. They take FrankenSim's functions now.

## What keeps it so

- `crates/forl-unitops/tests/plant_tables.rs` reads every table of the twin and fails on a NaN or an infinity.
- `crates/forl-flowsheet/tests/example_math.rs` fails when an example of `forl-flowsheet` or `forl-unitops`, or a file that one of them takes in, calls one of 26 functions of the platform.
- Both run in the push gate. The Python scripts run each night with `scripts/gate/nightly.py`, and `scripts/e2e/rc_33_no_nan.sh` plants the NaNs.

## What this does not show

- **Plants anywhere else.** The tool puts a NaN into the first and the last number of a script's own table. It doesn't touch the other tables that a script reads. The Rust test looks at every table, but it can't say what a script would do.
- **Other examples and other runs.** The two machines were compared on this one day. `forl-world`'s examples belong to another stream of work and were not looked at.
- **A promise for every machine.** The plan promises that every machine can verify a frozen ledger, and not that each makes the same one (§13.3). Two machines did here.
- **That a check looks at the right thing.** A script that compares the wrong numbers can still be content.

## Said openly

- **The first explanation was wrong.** One cube root in an example was named as the cause of the two digests before that had been tested. Replacing it, and all others in the examples, changed neither digest. The rest of the cause stood in the shared test files.
- **The count of 48 scripts** in the documents includes the pumps' script, which RC-33.75 mended. With it 93 of the 126 plants had been accepted.
- The bead's own text says that no day from crude had been made on aarch64 before 26 December 2026 (UTC). So nobody could have seen the second hole earlier.
