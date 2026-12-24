# RC-18.7: the same results of splits, mixes and masses with less work

Commit `90e4d4466ee96440a05cbd194e88cde36647bc67`. Before means the commit of RC-18.6's runs, `353bcf3439da28dc299f4fd6dca2a53845126cb8`. The commits
between them add a law for the heavy end of an assay and open or close beads. The generated plants use none of that.

| Criterion | Where it is shown |
|---|---|
| The cost of an hour before and after on the same idle host, three runs each, with 14 and 31 units at L0 | `before-after.md`, from `evidence/RC-18.6/run-1` to `run-3` and from `run-1` to `run-3` here |
| Nothing that is printed or recorded changes | README's outputs, the fixed runs and the pinned digests, below |
| Each rewritten step is compared with a plain second writing of its rule | `forl-balance/rc_18_same_results` and `forl-stream/rc_18_same_results`, `test_*.txt`; the audit in `forl-balance/bd_057_attributed_replay`; the digest writer in `forl-types/rc_18_digest_writer` |
| Splitting unresolved material gives the exact shares, in a test that fails on the code before | `forl-stream/rc_18_stream`, `unresolved_material_can_be_split`, below |
| Every planted fault is noticed, or its miss is reported | `faults.txt`, below |

## What an hour costs

Refinery-years per core-hour on the same Apple M4, with no other build or test, over three runs each:

| Plant with 180 components, 6 units at L1 and 60 tanks | Before | After |
|---|---|---|
| 14 units at L0, month 1 | 103.8, 104.2, 102.7 | 143.7, 143.7, 143.9 |
| 14 units at L0, month 12 | 103.9, 104.3, 104.3 | 144.1, 143.9, 144.4 |
| 31 units at L0, month 1 | 63.8, 63.1, 63.9 | 89.9, 87.7, 89.5 |
| 14 units at L0, and every unit sees every cut | 50.9, 50.9, 50.9 | 66.7, 64.5, 67.0 |

The gate asks for 300. What these plants lack, and that they are no bound for a real one, stands in `evidence/RC-12.2/NOTES.md`. BD-094 takes
the reading that counts for BET-02, not this one. x86-64 was not timed.

Of an hour with 14 units (3,841 µs before, 2,758 after, for the mean of the three runs) the splitters' own work fell most, from 532 to 208
µs. Receipts into tanks fell from 728 to 568, the digests of the units' streams from 347 to 235, the reactors and the crude cuts each
by about half. The receipts of the units' splits stayed at 505 µs: each still hashes a name of 32 bytes for its column, and shorter
ones would change digests. The drums (572 µs) and the receipts into tanks are now the largest costs.

## Nothing recorded changes

- README's 117 commands print the bytes that were recorded at RC-18.6, on native aarch64 macOS and on native x86-64 Linux.
- The 209 digests that the fixed runs of `scripts/e2e/rc_18_digest_cost.py` list are the same as at RC-18.6.
- No pinned digest in a test was edited.

## A fault of an earlier step

RC-18.3 (`6364823d`, on main since 24 December) kept the names of the columns with the layout, but none for a slot of unresolved material.
Splitting a stream with such material then panicked. No plant or example here has such a slot, and no test had one. The commit before this one,
`cc7116ac9e08867f56ecc118e8527a9212f71e4e`, gives those slots their names again. On the commit before that, two tests fail:
`unresolved_material_can_be_split` and `a_layout_keeps_the_names_of_its_columns`.

## Checks

- The whole suite on native aarch64 macOS at the commit above: 2,740 passed, 0 failed, 0 ignored, 384 targets. It leaves out xtask, whose 387
  tests passed on native x86-64 Linux at `ece58f843424d47c89a3432bf8f4a73e0a0bf304`. That commit differs from this one by one unused `mut` in a test.
- The new tests of forl-balance and forl-stream also pass on the code before (`cc7116ac9e08867f56ecc118e8527a9212f71e4e`), so they hold the old behaviour and not only the new.
- 57 faults were planted one at a time (`faults.txt`): 56 were noticed, one of them by a test that then does not end. One was not: a product of 128
  bits that wraps in the shares. A product that wraps leaves at least 2^64 units to hand out, and the same refusal follows, so no result differs.
- An independent reader, an AI session started for this, read a draft (`e8a7c7f9`) and found no input whose result differs. It ran nothing. It found
  that the split was compared far from the ends of the ranges and without a refusal, the audit with one stream and no reaction, and the mass
  without amounts below nothing; and four sentences of the commit message that said too much. The tests and the message were changed after
  that. It has not read the later tests or this file.

## Not covered

- A carry of a species is settled in the tests of mix and split by the same formula written a second time. A mistake in the rule itself, which
  RC-18.7 does not touch, would stand in both.
- Some lines can not be reached through the public functions, so no test can hold them: chlorine bound to a species (admission refuses it), an
  element that a card cannot name, and a sum of the audit that leaves 128 bits.

## Files

- `run-1` to `run-3`: every plant timed (`grid.jsonl`) and the script's report (`model.md`), as in RC-12.2. No run is left out.
- `before-after.md`: these runs beside RC-18.6's.
- `faults.txt`, `test_forl_balance.txt`, `test_forl_stream.txt`.
