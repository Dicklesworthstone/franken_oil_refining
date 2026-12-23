# RC-33.7: the refinery's state in one file

Measured on 2026-12-22 on native aarch64 macOS, on a clean clone of commit `ad10b4e`. On the same clone the whole workspace passed
(2,698 tests, 0 failed) and eight `xtask` lints exited 0. An earlier version of these records, for commit `5721f98`, is in the
repository's history. The tests ran with `CARGO_PROFILE_DEV_OPT_LEVEL=1`, the script in
the release profile. Nothing was run on x86-64: every `rch` worker was full.

| Criterion | State | Where it is shown |
|---|---|---|
| The streams in the file balance for every element, checked by a script that does not use FORL | Met | `log.jsonl`, written by `scripts/plant/check_state.py`, which is Python and reads only the file, `docs/twin.md` and `figures.tsv`. 1,800 element balances and 360 energy balances are exact. The mass that its own atomic masses give differs by at most 4 parts in 10^16 |
| Two runs give the same bytes | Met | `e2e_rc_33_state.txt`: `scripts/e2e/rc_33_state.sh` runs the example twice and compares. 2,954,884 bytes, BLAKE3 `9bca56080c55f42042b057fe7da81d59acdf6e8ba5c6f494895313e017582586` |
| The website session has read the file and confirms that it needs nothing more | Met | It first read a sample and asked for the inner radius of the reformer beds, their void fraction and the gas that passes each place. All three are in the file. On 2026-12-23 it read the whole file, with the digest above, and wrote that its exhibit of the reformer needs nothing more from it. Its reader finds the four beds, their heaters and the shares along each bed |

The exhibit is on franken-refining.com since commit `77b93a8`: a tab of the machines section draws the reformer's four beds from this file. Whether it looks right on a screen belongs to the website's own beads.
RC-33.20 changes the cuts of the crude tower. A trial of it on 2026-12-23 wrote this file with the same digest.

The file itself is not stored here. The command in `e2e_rc_33_state.txt` writes it again, and the digest above says whether it is the
same.

## What else the checks show

- The script finds each fault that is planted for it, one for every kind of check (`self-test` in `log.jsonl`).
- 37 values of every hour, 888 in all, stand in `figures.tsv` as well, and are equal to the figures there.
- Every unit carries the level that `docs/twin.md` gives it.
- Of the 1,587 rows of an hour, 739 come from a model, 70 are printed figures, 754 are invented and 24 are empty because nobody has
  computed them. Of the invented rows, 668 belong to what joins the units: separators, splitters, coolers and the streams between them.

## What writing the file found

Both amine columns looked for a stage's temperature to 7 parts in 100 million of a kelvin at best, and said nothing when they ran
out of tries. The loop around them then could not settle, and the refinery refused some feeds with code 107. The search is now
sharper than the loop and refuses when it fails. `test_plant_amine.txt` holds the tests for it.

## A defect of our own

From commit `126e117` to `c179beb` the checker crashed when it was asked to compare with `figures.tsv`, because that commit had added a printed
range ("138-145") to the figures and the checker read every figure as one number. No test ran that comparison, so it reached `main`. The
checker now passes over ranges.

## What this does not show

- A day in a plant. The 24 hours are 24 steady states with one changing input. What happens between them is RC-33.6.
- The inner radius of the reformer beds. No source prints it. The file says `invented` beside its 0.55 m, and a bed's height
  follows from it.
- A scene of the whole refinery. The website draws the four reformer beds and nothing else from this file.

In the records, the build folder is written as `$CARGO_TARGET_DIR` and the output folder as `OUT`. Nothing else was changed.
