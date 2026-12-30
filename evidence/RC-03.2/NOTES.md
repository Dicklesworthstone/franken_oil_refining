# RC-03.2: a whole night on `main`

Code: `scripts/gate/nightly.py` as it stands at `d9e9330b`, run there on 2026-12-25 on an x86-64 host with 8 jobs. The bead stays open.

- `2026-12-25.json`: all seven parts in 52 minutes and 7.33 of 24 core-hours. 572 of 581 results are good, 9 are red.
- `2026-12-25-plain.json`: the tests once more without optimisation, 10.74 core-hours. All 432 test programs end as they did with it.
- `2026-12-25-macos-python.json`: only the 74 Python suites, on an Apple M4 Pro with macOS at `cf7b9d06`. 72 are good, five of them with tests that they skip by name.

What was red, and why:

- **Seven commits had no receipt of the push gate.** They had gone to `main` in stacks of which only the last commit was judged. `evidence/RC-03.1/NOTES.md` says what became of them.
- **`scripts/archive/test_bd_289.py`** needs a second filesystem, and that host has one only.
- **`scripts/forecast/test_bd_015.py`** needs the OpenSSL that the forecast ledger pins (4.1.0). That host has 3.5.3.

| Criterion | State |
|---|---|
| One run covers every test program, doc test, lint, Python suite and README command | yes: 432 programs, 74 suites, and `lint`, `gate` and `readme` in the first file |
| All Python suites pass on Linux and macOS, or say that they skip | macOS **yes**, on two Macs. Linux **no**: one of the two above is left. Both below |
| A missing or open receipt, and what the owner's records gained, stand in the summary | yes: the seven commits, and the new rows of `xtask/push_gate.toml` |
| The run without optimisation covers every test program and names each other verdict | yes: there was none |
| It stays inside its core-hours and says what it used | yes |

**The two suites on macOS.** The first Mac can't mount a disk image over ssh and has OpenSSL 3.6.5, so the same two were red there. Both were then run by hand on a second Mac that has
OpenSSL 4.1.0, in a clean clone at the same commit: `test_bd_289.py` passed its 21 tests in 27 minutes and left no image mounted, and `test_bd_015.py` passed its 47. So each suite has passed on macOS,
but no single Mac has run all 74, and the lints, the tests and README's commands have not run there as a night.

**The two suites on Linux.** `test_bd_289.py` passes on the x86-64 host since 2026-12-29: 20 tests, and one that says by name that it needs macOS. `FORL_BD289_SECOND_FS` names a folder on that host's
second filesystem. It ran on the same `scripts/archive` as this commit holds. `test_bd_015.py` stays red there until that host has OpenSSL 4.1.0.

The night now runs under a declared budget, as the job `night` of `scripts/gate/lane.py` (BD-026). Nothing starts it at night yet: on which host, and when, is the owner's to say. `check_figures.py`, which compares the plant's fixtures with the papers they come from, never runs in it,
because the papers are not in the repository.
