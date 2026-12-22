# RC-12.1: one settled hour at three plant sizes

Commit `0ca561ce0d0966a1adeea25215bff513bc97a1ea`, native aarch64 macOS (14 cores, shared with other work), on a clean clone. x86-64 was not run.

| Criterion | Where it is shown |
|---|---|
| Three sizes with median, p95, digest share and refinery-years per core-hour, on a named host and commit | `table.md`, from `times.jsonl` and `counts.jsonl` |
| All three plants close mass, elements and energy exactly | `test_rc_12_scaling.txt`: atoms, ash and mass are added up again from the stocks and everything that crossed the fence, apart from the world's own audits. Energy is read from the world's own totals |
| The heading, and what is missing | `table.md` |
| Two runs agree within 5% | `table.md`, column "Second run": at most 3.5%. Two earlier measurements missed it, see below |
| Digests, bytes and repeats for each size, and two runs with identical counts | `table.md` and, by schema tag, `tags.txt`. The script stops if two counting runs differ |
| The digest list is checked in, and three faults change it | `crates/forl-world/tests/rc_12_scaling/digest_list.txt`, 194 rows; `faults.txt` |

The plants:

- **small**: the probe's own plant, 3 units, 4 tanks, 5 components
- **middle**: 56 idle tanks of 180 components beside it, the scratch plant of the reality check
- **large**: the same 60 tanks, with 180 components in the working stocks and the moving streams too

Month 12 starts from 365 product releases, generated without the hours between them. Each figure is over 600 single hours at the small
size and 100 at the others.

What the reading says:

- At full width a settled hour takes 21 ms: 19 refinery-years per core-hour, where the target is 300. The probe's own plant makes 1,458, and 701 after a year of releases.
- At the middle size 727 of the 2,497 digests an hour are of stream inventories, and they are 96% of the bytes. The same count as in the
  reality check, taken again with other code. RC-18.5 removes them.
- 47% to 63% of the time goes into hashing itself, and writing the bytes that are hashed comes on top.

The measurement was taken three times on 2026-12-22, one after the other, while the other work on the host was dying down. The files
here are the third. Difference between the two runs of each, in the order of the table:

| Load average at the start | small 1 | small 12 | middle 1 | middle 12 | large 1 | large 12 |
|---|---|---|---|---|---|---|
| 6.2 | +5.6% | +0.9% | +2.6% | +1.0% | +0.8% | +2.5% |
| 4.8 | +1.2% | +3.8% | +1.5% | -0.4% | -4.0% | -6.3% |
| 4.0 | +2.8% | -0.8% | -3.5% | -1.1% | -2.0% | +1.6% |

So differences under about 7% between two measurements on this host mean nothing.

The faults of `faults.txt` were planted in a scratch copy, one at a time, and taken out again. Each is one wrong field in the bytes
of a `forl-tankage` digest. The whole test suite did not notice them on 2026-12-22. The digest list does: 9, 8 and 7 of its rows move.

What this does not show:

- Use of the script differs from the bead's text: it takes an output folder and always measures three sizes, there is no `--sizes`.
- The speed of a full plant. Three of six units, the content store, checkpoints, forks and claim expansion are missing, so every figure
  is an upper bound.
- A year. The hours are timed one at a time from one state, not over a season.
- That the list sees everything. It holds the digests of one fixed run: six hours with an outage, a refused hour, a change of mode, a
  withdrawal and a draw without a specification. What that run does not do, the list cannot see.
- The full list of every digest is not kept here. `plant_scaling pairs` prints it at any commit (11,103 lines).
