# RC-18.3: what does not change keeps its digest

Two commits. `e40ed9aa76bf30505c479e7eed75b328544c6849` keeps the digests of tanks, contents and the farm; before it was RC-18.1,
`b4da3685969dae1b986dd697588f0aae355f6d97`. `6364823d529a82d11ed55502b03f0455c332c732` keeps the names of the columns that a split shares out and the digest of a plant's kernels;
before it was `0d9b50660c1fdc3bc5913b2effbda8bcb4c0e0cd`. x86-64 Linux, 128 threads, shared with other work, in clones of their own. The script that measures was still a draft at
the first commit and not committed.

I first meant to close this bead with the first commit alone. My note said that the names of the columns were 49% of the digests of a full-size hour
and nearly all repeats, and left them to others. An independent reader found that they are in this bead's scope. The second commit stores them.

| Criterion | Where it is shown |
|---|---|
| Every pair on RC-12.1's digest list is still there at three sizes; new pairs only of types this bead stores, and listed; exact outputs unchanged | None is gone. First commit, `digests.csv`: two new at each size, one state of the farm and one of a tank, because a value now gets its digest when it is made. Second commit, `names/digests.csv`: 14 new at each size, the names of columns that the run never splits. The script stops if a final state differs. The whole workspace passed at `867711b`: 3,071 tests, none failed (`evidence/RC-18.1/suite.txt`). That is `6364823` before it was moved onto a later parent. The two differ in evidence, documents and the tracker, not in code. |
| The expected share of repeated bytes, written down before any code, and the measured one at most 5 points above | `expected.txt`, `names/expected.txt` and the first two tables below. The first commit is 0.1 points above in one row and below or equal in the others. The second is below in four rows and above in two, one of them by more than 5 points. The reason stands below the table |
| Any tag that still repeats more than 1% is named with its reason | The third table below |
| Tank digests grow with the number of changed tanks, at three sizes | `tags.csv`, `forl.tankage.tank-state.provisional.v3`: 36, 540 and 540 an hour before, 4 at every size after. An hour changes four tanks |
| Stored and recomputed digests agree after every step of 1,000 random runs, with refused and undone moves | `test_rc_18_random_moves.txt`. A build with debug assertions makes every kept digest again at each use and stops at a difference. Two tests change a tank and a farm behind the digest's back and must be stopped. `test_rc_18_reuse.txt` has the three tests that the bead names |
| The gain at three sizes | `times.csv`, `names/times.csv` and the last two tables |

`scripts/e2e/rc_18_digest_cost.sh OUT --step reuse` made `digests.csv` and `times.csv` in both places. The counts do not depend on the machine.
Since the second commit the digest list begins before the plant is built. Otherwise a name that is made with the plant would have left the list.

**Repeated bytes, percent of all hashed bytes: the first commit**

| Plant | Month | Before | Expected | Measured |
|---|---|---|---|---|
| small | 1 | 34.4 | 17.7 | 17.7 |
| small | 12 | 51.6 | 4.9 | 5.0 |
| middle | 1 | 75.7 | 14.6 | 13.4 |
| middle | 12 | 64.5 | 5.6 | 4.6 |
| large | 1 | 53.3 | 41.7 | 41.7 |
| large | 12 | 53.8 | 35.1 | 35.1 |

**The second commit**

| Plant | Month | Before | Expected | Measured | Repeated bytes an hour, expected | Measured |
|---|---|---|---|---|---|---|
| small | 1 | 17.7 | 16.3 | 11.7 | 5,435 | 3,757 |
| small | 12 | 17.9 | 4.5 | 11.9 | 5,516 | 3,841 |
| middle | 1 | 13.4 | 12.2 | 8.7 | 5,421 | 3,758 |
| middle | 12 | 13.5 | 4.1 | 8.9 | 5,480 | 3,859 |
| large | 1 | 41.7 | 38.3 | 28.7 | 148,210 | 109,650 |
| large | 12 | 41.7 | 31.1 | 28.7 | 148,097 | 109,697 |

**Two shares are above what I expected, both in month 12: the small plant by 7.4 points, the middle one by 4.8.** The mistake is in the expectation.
I computed it from counts of the first commit, where an hour in month 12 still hashed every past release. RC-18.4 was in the code by then and had
taken those 90,000 bytes away, so the same repeats are a larger share of fewer bytes. The last two columns do not have that problem: in every row
fewer bytes repeat than expected. The same calculation on the counts just before the second commit expects 16.4% and 12.3% in these two rows, and
11.9% and 8.9% were measured. There are two reasons for the rest. The kernels were not in the expectation. And I took a repeated stream to be as
long as an average one, while the streams that repeat are short.

**What still repeats more than 1%**

`names/repeats.txt` tells whether a digest was made before in the same hour or in an earlier one, over 20 hours. `repeats.txt` is the same before
the second commit.

| Tag | An hour | Same hour | Earlier hour | Why it stays |
|---|---|---|---|---|
| `forl.balance.exact-card-apportionment` | 26, large 1,770 | 0 | 9, large 1,060 | The receipt of a split, made anew by each split. The same amount, split by the same shares as in an earlier hour, has the same receipt. Each value is digested once |
| `forl.stream-inventory` | 17 | 3 | 1, large 3.6 | A stream that is the same, grain for grain, as an earlier one. It is a new value each time |
| `forl.stream-apportionment` | 7, large 4 | 0 | 3, large 0 | Names of trace substances and of columns whose name holds an amount. The layout does not fix them |
| `forl.balance.unit-energy` | 6 | 3 | 0 | The energy balance of three units, digested by the unit and again by the audit of the whole plant. The audit is there to check the unit, so it does not take over its digest |
| `forl.flowsheet.sequence-state` | 2 | 0 | 1 | The state after an hour is digested again as the state before the next |
| `forl.l0-conversion.configuration` | 1 | 0 | 1 | The settings of the converter, which the example passes each hour |
| `forl.tank-release-coverage` | 2, month 12 | 0 | 1 | The coverage of a released tank is made again each time the tank gets a new digest |
| `forl.tankage.contents` | 9, large only | 0 | 1.8 | Contents that are the same, grain for grain, as in an earlier hour |
| `forl.plant-dispatch.feed-spec`, `forl.world.uncommitted-settlement` | 1 | 0 | 1 | Fixed words of the example and of the settlement |

Only a table that looks equal values up would take away the first two rows without changing a digest, and the bead rules that out. One receipt for a
whole split would shrink the first row too, with new digests, and is not part of this bead. The kernels, which were digested three times an hour,
are gone from the list.

**Microseconds for one settled hour, median of 5 rounds in turns**

The first commit (`times.csv`):

| Plant | Month | Before | After | Times as fast |
|---|---|---|---|---|
| small | 1 | 429 | 362 | 1.18 |
| small | 12 | 1,292 | 756 | 1.71 |
| middle | 1 | 1,712 | 828 | 2.07 |
| middle | 12 | 2,547 | 1,215 | 2.10 |
| large | 1 | 6,752 | 5,817 | 1.16 |
| large | 12 | 7,618 | 6,429 | 1.18 |

The second (`names/times.csv`):

| Plant | Month | Before | After | Times as fast |
|---|---|---|---|---|
| small | 1 | 363 | 344 | 1.06 |
| small | 12 | 359 | 344 | 1.04 |
| middle | 1 | 822 | 811 | 1.01 |
| middle | 12 | 828 | 822 | 1.01 |
| large | 1 | 5,906 | 4,957 | 1.19 |
| large | 12 | 5,876 | 4,944 | 1.19 |

**What this does not show**

- What it costs to build a layout. It makes its names then, 1,426 for the full-size plant. An hour of that plant made 1,768 before, so the layout
  has paid for itself after the first hour. A layout that no split ever uses costs more than it did.
- A check at each use that the kept names are right. A debug build makes the digest of a tank again, but not these names. The tests
  `a_layout_keeps_the_names_of_its_columns` and `a_split_names_every_account_it_divides` compare them. `a_split_makes_no_name_that_the_layout_has`
  sees that a split does not make them again. Six faults planted in the names were noticed by one or more of the three (`names/planted.txt`).
