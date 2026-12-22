# RC-01: main compiles and its tests have run

Host: the dsr build host, native aarch64 macOS. x86-64 was not run: every rch worker refused for lack of a free slot
when it was tried on 2026-12-22.

| File | What it holds |
|---|---|
| `e2e.jsonl` | One row per step of `scripts/e2e/rc_01_main_builds.sh` on a clean clone |
| `tests.jsonl` | One row per test binary and doc-test crate |
| `tally.txt` | Totals per crate, and every failure sorted into known and unknown |
| `linefill_dispatch.txt` | Output of the example that did not compile |
| `test_checkpoint.txt` | `cargo test` output of the test that the broken example kept from ever building |

The clean-clone run is of `caf3cd7`: 2476 tests passed and 1 failed, the known one below. It used
`CARGO_PROFILE_DEV_OPT_LEVEL=1`, with overflow checks and debug assertions on. A run of the working tree in the default
profile earlier the same day, before RC-02.1's repairs, gave 2470 passed and 7 failed, all seven on RC-02's list.
`test_checkpoint.txt` is of `87169c6`, on the same clone and with the same profile.

In the `cargo test` output, the host's scratch folder is written as `$WORK`. Nothing else in it was changed.

## What was wrong

- **The build.** `linefill_dispatch.rs` failed with E0283 since `4dc6365` (2026-12-06), so `cargo test --workspace` ran
  nothing. One type annotation fixes it.
- **Three tests contradicted a rule that was already in `main` when they landed.** None of them had ever passed. The
  derivations are in the message of `6aa173c`; the introducing commits are `70cf0e7`, `550c3f2` and `0c800d5`.

## A mistake made on the way

`6aa173c` also added a close-policy row that the typed registry loader refused. Five tests failed because of it. The
full run had been made before that row was added, so only the clean-clone run showed it. `b764bd2` repairs it, and
nothing was pushed in between.

## Still open

- `bd_031 live_tree_registration_is_clean` fails on 11 refusal sites in `forl-world`. They wait for the owner's ruling
  (RC-08).
- The bead asks the owner of `forl-src` to confirm in writing the reading of plan section 49.3 on which the third test
  now rests: a reader under a use grant is not a member of `tenants`. That confirmation is not here. It is not one of
  the acceptance criteria.
