# RC-13.2: the plant crates against their beads

The table describes commit `037d017af7de4492c48965b3a798ac139b6fd534`. The tests ran on x86-64 Linux at `543ac8dfeecd930337f582dd9125adeb0f7b16e0`, whose `crates/` and `xtask/` are the same. aarch64 was not run for this bead.

| File | What it is |
|---|---|
| `criteria.tsv` | One row for each acceptance criterion of every bead that carries one of the labels `crate:forl-unitops`, `-flowsheet`, `-tankage`, `-emissions`, `-stream` or `-assay` |
| `check.json` | The summary, and the record of the criterion table check |
| `rows.jsonl` | The same rows with the commit that last wrote the head of each test |
| `planted.txt` | Five planted faults, each found |

## What came out

| Verdict | Criteria |
|---|---:|
| Met | 162 |
| Partly met | 140 |
| No test asserts any of it | 804 |
| Waiting for evidence only | 6 |
| *Open beads together* | 1112 |
| Of closed beads, not read again | 361 |

217 beads, 1473 criteria, 402 tests named.

"Missing" says that no test in the workspace asserts any part of the criterion. Most of these belong to later phases, and it does not say that something is broken. "Waits" says that the code and
its tests are there and only a recorded run or a signature is lacking. RC-16 wanted these two kept apart. A closed bead's criteria are listed as closed and were not read again.

At the first reading 113 criteria were met and 186 partly. 71 small tests, on main since `a2f1274c`, completed 49 of them. No kernel turned out wrong on the way.

## How a verdict was reached

- Tests were read before source. A criterion is met only if a test asserts it, and the row names that test. Behaviour without a test is at most "partly".
- I read all rows. **A second reader sampled 20 of both tables' open rows on 2026-12-29 and disagreed with 3**, so the sample that RC-13 asks for failed and the bead stays open. Each time the table had
  said too little: tests assert more than it knew. One was a doctest, which it cannot name, and one stood in a crate outside the bead's labels. All three were in RC-13.3's table and are put right there.
  In ten more rows the reader disagreed with one, BD-118.2 [1]: partly, where the table says met. Of the 18 sampled rows that say "no test asserts any of it", 2 were wrong, so read that verdict as "I found none".
- The check proves that each named test is there and passed. It cannot prove that the test asserts what the row says.

## Labels and comments

80 open beads have the label `slice:landed` and one comment, those of RC-13.3's crates among them. The rule: a passing test asserts at least one criterion, wholly or in part. The comment gives the numbers of
the criteria under each verdict, so the label cannot be read as more than it is. Each label was set with `br update --if-unchanged`. `br comments add` has no such switch, and a comment only adds.
No bead was closed or started.

## Criteria that ask for something else than the code does

The rows' notes say what is wrong with each. BD-055 [4] wants a threshold of 0.10 and the code refuses any above 1/100. BD-105 [8] wants 1,094.94 degrees Rankine and the formula gives 1,094.98.
BD-112.2 [10], BD-116 [1], BD-118.2 [8], BD-121 [9] and BD-123.1 [2] ask for behaviour or a dependency list that the code settles differently. BD-058 [11] and BD-376.3 [6] name test targets
that have other names. Whether the criterion or the code changes is up to whoever takes the bead.

## Again

```
cargo test --workspace --locked --no-fail-fast > LOG 2>&1
scripts/e2e/rc_13_tables.sh evidence/RC-13.2/criteria.tsv assay,emissions,flowsheet,stream,tankage,unitops LOG OUT
```

The table goes stale with every bead that closes and every bead that is added, and the check then says which rows. Nothing runs it by itself.
