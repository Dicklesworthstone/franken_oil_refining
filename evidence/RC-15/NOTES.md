# RC-15: README, CHANGELOG and AGENTS.md against the records

Commit `b9832b113fdbb32e50d75fa0395959a142fc70df`, on x86-64 Linux and aarch64 macOS, each on a clean clone with `planning/`.

| Criterion | Where it is shown |
|---|---|
| Each wrong statement that the bead lists is corrected | The table below |
| Making the status block again changes nothing on a clean tree, and closing a bead changes it | `<host>/docs.txt`, lines 1 to 3 |
| CHANGELOG covers the work up to the parent of the closing commit | Sections 54 to 62, by capability. `<host>/docs.txt` does not check that; it was read against `git log` |
| The regeneration steps in AGENTS.md run as written | `<host>/docs.txt`: steps 1 to 5, and no file of the clone changes. Step 6 asks the tracker's database, which a clone does not have, and was run in the checkout: `step-6.txt`. It runs as written and ends with exit 1, see below |
| `xtask scan volume-paths` exits 0 | `scan.txt` |

| Statement of 2026-12-22 | Now |
|---|---|
| README: none of BD-021 to BD-025 is closed | Gone since RC-15.1. The block counts closed beads from the tracker |
| README: `registries/gates.toml` does not exist, `lint refusals` fails at 93 sites | Gone since RC-15.1. The lint passes |
| README: many example results are pending | Filled in by RC-04, whose script holds the 117 commands and 336 numbers |
| CHANGELOG ends on 2026-12-03 | It ends on 2026-12-24 |
| AGENTS.md: step 1 names a file that is not there | Corrected by RC-15.1. The script runs the step, and that is what holds it: `xtask lint docs` reads paths in links and alone between backticks in the three documents, and no command lines |

**The block** between the two markers in README comes from `.beads/issues.jsonl`, `registries/goals.toml` and the gate runs under `evidence/`, and from nothing else. It carries a digest
of its own text, so a number that somebody changes by hand is told apart from one that the records have moved past. Five planted defects were found: a closed item, a count changed by hand,
and a path that is not there in each of the three documents.

**What this does not show**

- That the tracker passes step 6. It names 37 beads whose descriptions lack headings of the template: RC-27.1, and RC-33.27 to RC-33.62. It found no fault in edges, cycles
  or labels. RC-22 asks for 0 errors, so it is settled there, and the check stays as it is.
- That every sentence in the three documents is true. The lint checks the block and the paths, and no others.
- That the block stays fresh. Any bead that closes makes it stale, and by the bead's design no push stops at that. The nightly run that would report it is RC-03.2 and does not exist yet.
