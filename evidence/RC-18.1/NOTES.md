# RC-18.1: constant inputs are digested once

Code: `b4da3685969dae1b986dd697588f0aae355f6d97`, against `8bf5b8327d5b3cdc029828f0b0832fa4e8da1f6b` before it. x86-64 Linux (128 threads, shared
with other work, load average 116), in a clone of its own. The script that measures was still a draft then and not committed.

| Criterion | Where it is shown |
|---|---|
| Every pair on RC-12.1's digest list is still there at three sizes; new pairs are listed; exact outputs unchanged | `digests.csv` has no row: none gone, none new, out of 689, 2,437 and 7,974. The script stops if a final state differs. The whole workspace passed at `867711b`: 3,071 tests, none failed (`evidence/RC-18.1/suite.txt`). That is `6364823` before it was moved onto a later parent. The two differ in evidence, documents and the tracker, not in code. |
| No public field can change a value whose digest is stored | `AtomicWeights` and `AdmittedSpec` have private fields only, and no method takes `&mut self`. A `compile_fail` example in `forl-stream` tries to change a weight's revision. `StandingPlant` holds its controls and its kernels together, both private |
| A stored digest is the one that is made anew, on random values | `stored_equals_recomputed`, 1,000 random weights in `forl-stream` and 1,000 random specifications in `forl-tankage`: `test_stored_equals_recomputed.txt`. In `forl-unitops` this bead changed tests only and stores nothing |
| A constant that is digested again is noticed | `a_constant_is_digested_once` in `forl-world`, since `6364823d529a82d11ed55502b03f0455c332c732`. The weights, a tank's specification, the kernels and the names of a cut's columns were made to be digested again, one after the other, with the digest itself still right. The test notices each. The fifth fault, the name of a species' column, is noticed by `a_split_makes_no_name_that_the_layout_has` in `forl-stream`: this plant splits hydrogen and nitrogen only by the nanomole and never asks for that name (`planted.txt`) |
| Each of the four items under 0.5% of step time | `profile.csv`: none of 1,000 stops at any size fell into one of the four. With 95% confidence each is below 0.3% |
| The gain at three sizes | `times.csv` and the table below |

`test_rc_12_scaling.txt` is the test record. It makes the whole digest list again and compares it with the one on record. It ran at `6364823d529a82d11ed55502b03f0455c332c732`,
where RC-18.4 had since changed 45 rows of that list on purpose and RC-18.3 had let it begin before the plant is built. `digests.csv` compares the
two builds of this bead alone. `scripts/e2e/rc_18_digest_cost.sh OUT --step constants` made `digests.csv` and `times.csv`. The script at `6364823d529a82d11ed55502b03f0455c332c732`
runs the step again on the same two commits and finds the same. The two tests on random values came later, in `6364823d529a82d11ed55502b03f0455c332c732`: an independent reader
found that the bead asks for them and that they were missing. `profile.csv` counts where a debugger found the program at 1,000 random moments.

Microseconds for one settled hour, median of 5 rounds in turns:

| Plant | Month | Before | After | Times as fast |
|---|---|---|---|---|
| small | 1 | 574 | 425 | 1.35 |
| small | 12 | 1,440 | 1,271 | 1.13 |
| middle | 1 | 2,865 | 1,700 | 1.69 |
| middle | 12 | 3,793 | 2,554 | 1.48 |
| large | 1 | 8,236 | 6,717 | 1.23 |
| large | 12 | 9,053 | 8,130 | 1.11 |

**What this does not show**

- A gain from the atomic weights. The bead counts them with 9.4% of a step. `c510b9e` (RC-11.2) had already kept their digest, in a cell that was
  filled at the first question. This commit put a plain field in its place, as the bead asks. The message of `b4da368` says that every hour digested
  the weights. That was no longer so.
- Faster crates only. Most of the gain is in the example plants, which no longer build their unit kernels every hour. They were 7% to 24% of an
  hour. A caller that builds them anew each time gains only what the tanks' specifications took, 3% to 10%.
- A calm host. The rounds alternate between the two builds, so both met the same load. An idle machine timed all of RC-18 together:
  `evidence/RC-18.4/times-aarch64.csv`.
