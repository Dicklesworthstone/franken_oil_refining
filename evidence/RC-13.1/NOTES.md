# RC-13.1: which commits name no bead

Code: `e11412e8808a867f2cba8f147907a2749c568bf2`, run at `8ef488b963435f80c1d232528a9015d499515fc6` on x86-64 Linux, in a clean clone.

| Criterion | Where it is shown |
|---|---|
| Replayed over 2026-12-04T06:20-05:00 to `63608f2` it reports 209 commits and 192 without a `BD-` id | Last row of `replay.jsonl`; `replay.txt` names each of the 192. An independent reader counted both with plain git |
| A range with one unlinked commit exits non-zero and names it | `planted.txt`; also `a_commit_without_a_bead_or_a_reason_is_a_finding` and `the_command_reads_a_repository_and_leaves_merges_out` |
| An unknown id fails, a closed id warns | `planted.txt` names the unknown one, and `an_unknown_id_is_a_finding_even_beside_a_known_one` holds it. The warning is shown by `a_closed_bead_is_a_warning_unless_the_commit_closes_it` only |
| Lines changed for WK0, M0 and later phases, labelled `diagnostic, not allocation` | `lines_by_phase` and `lines_are` in the last row of `replay.jsonl` |

`test_rc_13.txt` is the test record: 9 of 9 passed. `replay.jsonl` has a row for each commit: its beads, crates, lines and phases.
`scripts/e2e/rc_13_commit_links.sh OUT` makes these files again.

**What the replay says of those 209 commits**

| Lines changed in | Lines |
|---|---|
| crates that start in WK0 | 506 |
| crates that start in M0 | 8,661 |
| crates that start in M1 | 67,541 |
| no crate | 38,714 |

**What it does not say**

- An id counts wherever it stands in the message. That a commit does the work of the bead it names is not checked.
- A closed bead gives a warning only if every bead that the commit names is closed. A commit that changes the tracker's file gives none, since
  it may be the one that closes the bead.
- The phase is the first one of the crate in `registries/crates.toml`. Work for M0 in a crate that starts in M1 counts for M1.
- Nothing runs this lint before a push yet. That is for RC-03.1.
