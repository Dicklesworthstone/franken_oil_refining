# RC-33.61: the columns for light hydrocarbons settle in far fewer rounds, to the same numbers

**The refinery from crude is solved in 0.52 and 0.49 of its old time, and its three columns in 0.25 and 0.23 (two runs each; 0.75 and 0.5 allowed).** Of the 352 numbers that it prints, 15 moved, by at most 5.8e-12 of themselves, where 1 part in 10^9 was allowed. No limit in a test changed.

Recorded on 2026-12-24 (UTC) on x86-64 Linux, on a clean clone of commit `3c48db3914e95c6fe6ccfc386729f65a1ac26ad4`, against its parent `82c2b7df3b55c53e22ffb2e96601016482be81ec`. The whole workspace passed on the same host on `121815bb`, which has the same code of this bead and of RC-33.62 on an older main (3,342 tests, 0 failed): main has since gained a test of forl-world (`rc_13_order`), two scripts, registries and documents of RC-13.2 and RC-13.3, which passed a suite of their own (`543ac8df`); `cargo check` and ten lints passed on the commit that was pushed. Nothing of this bead ran on aarch64: the build host for it had no space left.

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 4 are carried out as written, and a failure is reported as a failure | Met. All four hold | `numbers.txt`, `seconds.txt`, `test_mixing.txt` |
| The end of a column is still decided by a plain round through its own balances | Met | `crates/forl-flowsheet/src/light_column.rs`, `crates/forl-flowsheet/CONTRACT.md` |
| No limit in a test and no refusal code changed | Met: the commit touches no test file | `test_*.txt`; the commit's list of files |
| `CONTRACT.md` says how a column comes to its end, and names the method's source | Met: "How it comes to its end", with Anderson (Journal of the ACM 12, 547, 1965) | `crates/forl-flowsheet/CONTRACT.md` |

## The judgments

| | Found | Allowed | |
|---|---|---|---|
| 1. Every printed number of `crude_refinery` | at most 5.8e-12 | 1e-9 | holds |
| 2. Time of the whole refinery, new over old | 0.52 and 0.49 | 0.75 | holds |
| 2. Time of its three columns together | 0.25 and 0.23 | 0.5 | holds |
| 3. Tests with unchanged limits | all pass | all | holds |
| 4. The method alone on three straight lines | ends after four rounds | four | holds |

`published_refinery` was not judged: 10 of its 189 numbers moved, by at most 3.5e-12.

## What has to be told

- **The limits foretell nothing.** They were chosen when a first trial had already been seen, and the rule says so.
- **The first comparison was void.** It laid the old programs beside themselves, because `cargo test --examples` does not build the programs again that `cargo build --examples` makes. The script here builds each program where the clone stands and checks that old and new differ.
- **The host was busy.** Old and new ran in turn, twice, and `runs.txt` has the load beside each time. The times are no measurement of a quiet machine.

## What this does not show

- **That every column takes the shorter way to the same end.** It was compared for the columns of the refinery from crude and of `published_refinery`, and the measured columns pass their tests. A column with two solutions could end at the other one.
- **How it does on aarch64.** Rounding differs there, so the number of rounds may.
