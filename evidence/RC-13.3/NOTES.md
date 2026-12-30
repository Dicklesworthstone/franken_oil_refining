# RC-13.3: the world and planning crates against their beads, and what is there twice

The table describes commit `037d017af7de4492c48965b3a798ac139b6fd534`. The tests ran on x86-64 Linux at `543ac8dfeecd930337f582dd9125adeb0f7b16e0`, whose `crates/` and `xtask/` are the same. aarch64 was not run for this bead.

| File | What it is |
|---|---|
| `criteria.tsv` | One row for each acceptance criterion of every bead that carries one of the labels `crate:forl-world`, `-opt`, `-plan` or `-observe` |
| `check.json` | The summary, and the record of the criterion table check |
| `rows.jsonl` | The same rows with the commit that last wrote the head of each test |
| `planted.txt` | Five planted faults, each found |
| `duplicates.md` | Schedulers, checkpoints, wake books and rounds: copies, callers, differences, recommendation |
| `test_rc_13_order.txt` | The test that gives one instant's events to both schedulers |

## What came out

| Verdict | Criteria |
|---|---:|
| Met | 15 |
| Partly met | 53 |
| No test asserts any of it | 908 |
| Waiting for evidence only | 2 |
| *Open beads together* | 978 |
| Of closed beads, not read again | 122 |

151 beads, 1100 criteria, 73 tests named.

How a verdict was reached, what "missing" means, who read the rows and how the labels were set is in `evidence/RC-13.2/NOTES.md`; it is the same here.

Three rows were put right on 2026-12-29, after a second reader had looked at a sample: BD-152 [5] is met, BD-263.2 [1] partly, and BD-171 [3] has doctests that assert part of it. `check.json` and
`rows.jsonl` were made anew at the same commit, without the log of the test run, so they show that the two added tests are there and not that they passed in that run.

## What is there twice

Of the three that the bead names, none. The world keeps its events in the clock's queue, the runner's snapshot opens the world's own, and the three wake layers build on one another.
The reading found another: the round in which every seat that woke answers. RC-13.4 is the bead for bringing the two together.

Both schedulers run 19 events of one instant in the plan's order, in each of 38 orders of arrival. Two faults planted in `forl-clock` were noticed: roles ranked backwards, and classes
ranked backwards. The world takes its order from that same queue, so the test mainly guards against the world getting an order of its own.

## Again

```
cargo test --workspace --locked --no-fail-fast > LOG 2>&1
scripts/e2e/rc_13_tables.sh evidence/RC-13.3/criteria.tsv world,observe,opt,plan LOG OUT
```
