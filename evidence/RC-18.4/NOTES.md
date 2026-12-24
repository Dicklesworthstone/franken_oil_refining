# RC-18.4: a season's past is digested once and shared

Code: `56dc8bd2b189e75df2c7cfdba28795252d81248e`, against `4673fcb801ffa719a5371c6e8534a90fbe51f492` before it, and one more test in
`8ef488b963435f80c1d232528a9015d499515fc6`, and one for each history of `forl-world` in `6364823d529a82d11ed55502b03f0455c332c732`. x86-64 Linux (128 threads, shared with other
work, load average 125), in clones of their own. The script that measures was still a draft then and not committed, and both programs of the year
ran the later text of `provisional_endurance.rs`, so that they do the same.

An hour in month 12 of a random season took 21.5 ms and takes 0.9 ms. It no longer costs more than one in month 1.

| Criterion | Where it is shown |
|---|---|
| Incremental and full digests agree after every step of 1,000 random runs, with refused and undone moves | `incremental_equals_full` in four crates, 1,000 runs each, once straight and once with refused steps, repeated steps and steps on a dropped copy. `a_thousand_random_seasons_break_nothing` in `forl-world` adds 1,000 seasons. Debug assertions make the head again from all entries at each use; see the limits. The event queue is an exception, see below |
| Digests and hashed bytes an hour do not grow with the month; mean allocated bytes grow at most with the logarithm; the largest hour is reported | `months-*.csv` and the first table below. One exception: the random operator's number of digests |
| Any changed byte and any swap of two entries changes the digest, for the farm and for each other collection | `any_change_changes_head` and `history_order_matters` in five crates, a test for each history of `forl-world` by itself, and the planted faults below. That holds for every `History` at once: `a_changed_a_missing_or_a_moved_entry_changes_the_head` in `forl-types`. **Exception:** the event queue holds the order in which its events ran, and not the order in which they came in; see below |
| Every changed digest is listed with old value, new value and reason | `digest_list_moved.csv` has the 45 of the digest list, `pins_moved.csv` the four pinned in tests of `forl-tankage`. `tags_changed.csv` has every tag that was replaced, added or dropped: ten of states, 15 of histories, one of a constant and one stand-in. Digests that nobody had written down have a new tag there and no old value |
| Only tags of the covered histories, and tags that contain them, may change | `digests.csv`: 14 old tags and 2 new ones in the run of the standing plant. The reason for each is in `digest_list_moved.csv` |

The test records are `test_rc_18_history.txt` and `test_each_history.txt` (`forl-world`) and `test_<crate>.txt` for the other four: 28 of 28
passed. The whole workspace passed at `867711b`: 3,071 tests, none failed (`evidence/RC-18.1/suite.txt`). That is `6364823` before it was moved onto a later parent. The two differ in evidence, documents and the tracker, not in code. `scripts/e2e/rc_18_digest_cost.sh OUT --step history` made `digests.csv`, `times.csv` and `months-*.csv`.

**A year of the made-up plant, by month: an average hour**

| Operator | | Month 1 | Month 12 | Month 12 to month 1 |
|---|---|---|---|---|
| random | hashed bytes, before | 136,433 | 2,012,454 | 14.75 |
| | hashed bytes, after | 122,307 | 74,777 | 0.61 |
| | allocated bytes, before | 2.47 MB | 28.2 MB | 11.41 |
| | allocated bytes, after | 2.16 MB | 0.75 MB | 0.35 |
| | time, before | 1,634 µs | 21,542 µs | 13.2 |
| | time, after | 1,551 µs | 927 µs | 0.60 |
| scripted | hashed bytes, before and after | | | 2.87 and 0.52 |
| | allocated bytes, before and after | | | 1.90 and 0.25 |
| idle | hashed bytes, before and after | | | 2.55 and 0.50 |
| | allocated bytes, before and after | | | 1.86 and 0.24 |

Limits: 1.05 for hashed bytes, 1.38 for allocated bytes. An hour gets cheaper through the year for another reason than this bead: the event queue
holds the whole year's planned events from the start, and its digest reads those that are still ahead. That also hides growth. So the test
`a_late_day_digests_no_more_than_an_early_one` compares days with the same work.

The largest single hour allocated 253 MB before and 20.2 MB after.

The random operator causes 1.31 times as many digests an hour in month 12 as in month 1, and 1.28 times before the change. It does more then. The
script's first version would have stopped at that ratio. I let it pass after I had seen the number (`42c6b75`), and the script says so. For the
scripted and the idle operator the ratios are 1.00 and 0.96.

**An hour of the standing plant, median of 5 rounds in turns, microseconds** (`times.csv`)

| Plant | Month | Before | After | Times as fast |
|---|---|---|---|---|
| small | 1 | 415 | 394 | 1.05 |
| small | 12 | 848 | 397 | 2.14 |
| middle | 1 | 946 | 875 | 1.08 |
| middle | 12 | 1,378 | 868 | 1.59 |
| large | 1 | 7,021 | 6,857 | 1.02 |
| large | 12 | 7,385 | 6,593 | 1.12 |

**All of RC-18 together, on an idle machine** (`times-aarch64.csv`)

Apple M4 (aarch64 macOS, load average 1 to 3), three versions in turns, median of 5 rounds, microseconds: the code before RC-18.1 (`8bf5b83`), the
code with this bead (`8ef488b`), and with the names and kernels that RC-18.3 keeps since `6364823`.

| Plant | Month | Before RC-18.1 | With this bead | With the kept names | Times as fast | Refinery-years per core-hour |
|---|---|---|---|---|---|---|
| small | 1 | 173 | 119 | 110 | 1.58 | 2,373, 3,459, 3,746 |
| small | 12 | 462 | 117 | 110 | 4.21 | 890, 3,515, 3,743 |
| middle | 1 | 947 | 245 | 238 | 3.98 | 434, 1,677, 1,726 |
| middle | 12 | 1,230 | 246 | 239 | 5.15 | 334, 1,673, 1,721 |
| large | 1 | 2,577 | 1,862 | 1,561 | 1.65 | 159, 221, 263 |
| large | 12 | 2,802 | 1,868 | 1,562 | 1.79 | 147, 220, 263 |

These are upper bounds, as in RC-12.1: nothing is stored, and the plant has only three units. The goal of 300 refinery-years per core-hour is for a
plant with six units at L1 and more at L0. RC-12.2 grows such plants. Its first trials on the same machine read about 23, with 6 units at L1 and 14
at L0. The numbers and what they leave out come with that bead.

**Which collections**

The bead names eight. The state types had more: the applied operations and used lots of a pipeline, the closed periods of the books, the host's
closes and moves, and the season example's cargoes, loads and events from outside. All of them are a `History` or a shared map now
(`crates/forl-types/src/history.rs`). The new digests hold one thing more than the old ones: the order in which the entries came.

**Is every entry really under the digest?**

In 15 places the program was changed so that only the number of entries reached the digest, not the entries (`planted.txt`).

- Ten were noticed at once.
- The wakes' receipts were not. Notices that wake nobody left a receipt that no other digest held. The program was right and no test showed it.
  `receipts_that_leave_nothing_else_are_in_the_digest` does since `8ef488b`.
- Four more were not noticed either: the closed periods and the three lists of the orders. Each is under the digest a second time, so the digest was
  right. Since `6364823d529a82d11ed55502b03f0455c332c732` a test holds each of them by itself.

With these tests all 15 are noticed. So are seven other faults, in the event queue, in the outcomes of the orders and in the season's loads. One of
these had not been noticed at first: the id of a waiting wake could be left out of the queue's digest. It has a test now.

**One history is not a `History`**

The event queue keeps its past as a chain, one digest that each finished event is added to, and what waits in a map. Two things differ:

- A build with debug assertions does not make the chain again. A test does, from the list of all events, after every step of 1,000 random runs.
- The order in which events came in is not in the digest, neither for those that wait nor for those that have run. That is meant so, and older than
  this bead: the order in which they run is in it, and what is in them.

**What this does not show**

- A build with debug assertions makes the whole digest again as long as a history has 256 entries or fewer, and after that at every 256th. The
  random runs of the four crates stay below that.
- The bead proposes sorted blocks that merge. Built is a balanced tree whose versions share their nodes, without a new dependency. The two were not
  compared.
- The histories exist in memory only. Nothing was stored in the old form, so nothing had to be converted.
- The random runs are of the tests' small plants, and the year is one seed.
