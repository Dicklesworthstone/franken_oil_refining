# RC-12: simulation speed as a function of plant size

Commit `4f0dc0d9e5890267133d1403c932b0437dc8f331`. The work is in RC-12.1 and RC-12.2, both closed. This folder holds one more run of their tests at the commit above, on native
aarch64 macOS and on native x86-64 Linux.

| Criterion | Where it is shown |
|---|---|
| The grid runs unattended in under 15 minutes on one host and writes one table | `evidence/RC-12.2/`: 52 plants in half a minute (`run-1` to `run-3`), one table each, `grid.jsonl` |
| The held-out largest plant lies inside the interval, or the model is rejected and that is reported | `evidence/RC-12.2/runs.md`: the product of powers is rejected in all three runs, the sum of work in two |
| The rate at G-SP-03a's size, predicted with an interval and measured, with what is not counted yet | `evidence/RC-12.2/NOTES.md`. Read again after each step since: `evidence/RC-18.6/` and `evidence/RC-18.7/` |
| At least 90% of the time has a named cause | 93.3% to 94.0% in `evidence/RC-12.2/runs.md`, 95.6% to 96.9% in `evidence/RC-18.7/before-after.md` |
| Stops met while timing go to RC-19 | The empty feed tank that stopped the first probe is RC-19's, closed: `evidence/RC-19/`. The timed plants of RC-12.2 to RC-18.7 did not stop |

The third criterion asked for a predicted upper bound. It was amended on 2026-12-24, as RC-12.2's was: a generated plant bounds a real one from
neither side. `evidence/RC-12.1/table.md` still has the old words in its heading. The interval that the sum of work predicts is narrow, and the
measured rate missed it in one of three runs with 14 units at L0 and in two of three with 31.

What the measurements led to, in refinery-years per core-hour on an Apple M4 that ran no other build or test, for 180 components, 6 units at L1 and 60 tanks:

| Units at L0 | RC-12.2 | RC-18.6 | RC-18.7 |
|---|---|---|---|
| 14 | 58 | 104 | 144 |
| 31, as in the composed hour of section 13.9 of the plan | 35 | 64 | 89 |

The gate asks for 300. These are readings of made-up plants, not BD-094's. x86-64 was never timed on an idle host.
