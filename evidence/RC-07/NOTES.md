# RC-07: a forecast round every week

The bead stays open until two weekly rounds in a row have been registered in time, resolved and scored. What works, how to
run a round and when FORL may claim anything: `docs/forecast/standing_round.md`.

| File | What it holds |
|---|---|
| `weekly_change_judged.json` | The new model, round 1's and both baselines on 364 target weeks, by question |
| `monthly_change_judged.json` | The monthly model, the first one and the seasonal naive on EPA's first counts of 59 months, by class |
| `weekly_change_chosen.json`, `monthly_change_chosen.json` | The same programs on years on which the models were chosen (`--first 2000-01-01 --until 2019-12-31 --every 4`; `--first 2019-08 --until 2021-12`) |
| `e2e.jsonl` | One row per step of `scripts/e2e/rc_07_standing_round.sh`, once it has run on the public ledger |

## The new weekly model, and how it was chosen

Round 1's model was put on trial on EIA's history first. It loses more than persistence, which repeats the last value: 26%
more up to 2019 and 32% more since. With a round every week since January 2020 it would have earned no claim against it.

- **Choice.** 28 variants of the line were compared on target weeks up to 2019, every fourth week, over 20 series of the report. They
  lost between 0.90 and 0.95 of what persistence loses, so the choice among them mattered little. The trial program and its tables are not
  in the repository. `weekly_change_chosen.json` has the model taken: 0.892 there, round 1's model 1.257.
- **Frozen on 2026-12-28 at 19:12:33 UTC**, before any number of a target week after 2019 had been computed for it. The
  file's SHA-256 was `75d8ec3f6d5386e640adcc6a29cd9c9deae492f71437f1c27c8e4ef0d6e7a571`. Nobody but this machine's clock
  vouches for that time. Since then only the reader of its `backtest` command changed: it takes EIA's archived workbook now.
- **Condition, written before the run.** The standing rounds use it if its loss, relative to persistence and averaged over the
  eleven questions, is below 1 and below that of round 1's model. No second choice is made on these years.
- **Judged once, 19:13:56 UTC**, on all 364 target weeks from 2020-01-03 to 2026-12-18: 0.912, round 1's model 1.319, the
  seasonal naive 2.673. Below 1 on each of the eleven. The condition holds.
- **What is weak about it.** Between its 5% and 95% quantiles lay 84.1% to 91.2% of the outcomes, so it is somewhat too
  sure of itself. EIA's history holds revised values, not the first releases that the rounds are scored on.

## The monthly model

The same procedure on EPA's counts of renewable fuel credits.

- **Choice.** 16 variants on target months from July 2016 to 2021, in the edition of October 2026, which holds revised counts. Neither
  the trial program nor its table is in the repository. `monthly_change_chosen.json` has the model taken on the first counts of August
  2019 to 2021, the only ones of those years that can be read: 0.912 of the seasonal naive's loss, the ledger's first monthly model 1.295.
- **The first judgment asked the wrong question.** It used revised counts from January 2022 on, and the new model won there too. But the ledger
  scores EPA's first count, and a forecast sees only the edition of its time. A rehearsal of the January round showed the difference:
  the newest count of D3 was a tenth of the month before.
- **Judged again, once, 2026-12-28 at 19:48:31 UTC**, by a program whose file had SHA-256
  `e7c0b477241e400db0350e16b7cdd140af6b8b3cd6660b141f73f84ade9ecf05`. Model unchanged, conditions written before: 141 editions of
  EPA's file, 59 target months, two months ahead. 0.701 of the seasonal naive's loss, the first model 0.860, so the round uses it. The
  model had been seen on nearly the same months before, on revised counts; what was new is the outcome and the information.
- **Which classes are asked** follows from EPA's files alone: the median of the last twelve first counts over the second counts, at
  least 0.90. D4 0.999, D5 0.946, D6 1.000. D3 has 0.086 and is left out. The field `first_over_second_count` has them; it was added to the
  program after the judgment, whose other numbers came out the same.
- **What is weak about it.** Its 5% to 95% ranges held 66% of the outcomes for D4, and all of them for D5.
- **Found on the way.** `epa_rins.py` had passed over EPA's edition of November 2026, whose name has a hyphen, and called October's the
  newest. A link that calls itself a monthly edition is now read or refused.

## The claim rule

- It differs from the bead in three points, each time to FORL's disadvantage. A number that EIA never publishes counts −1 like a lost one,
  where the bead says 0. A round is divided by all eleven questions, where the bead divides by those registered. And a missed week counts
  −1 too, where the bead only lists it.
- 10,000 simulated runs without any skill, two rounds open, all eleven questions winning and losing together: 1.05% claim
  within 104 weeks. The bead allows 5%. `scripts/forecast/test_rc_07_wealth.py` runs one, two and three open rounds, and two
  planted faults that it has to see: one account for linked rounds, and losing rounds left out.

## What an independent reader found before the first round

A second agent, which had written none of it, attacked the programs on temporary ledgers. All suites were green, and ten
things were wrong. Six would have written something false or useless into a ledger that cannot be corrected:

- `admit` after an authority's failure sealed half-stamped registrations. The next `open` added the stamps, and `check` failed for good.
- No forecast of the new monthly model could ever be scored: the scorer knew only the first model's version.
- "EPA's first count" was the first edition that the archive had fetched. That can be a corrected one.
- `open` looked at the clock once. A run across the start of the week registered answers that count as lost, where the round was only missed.
- `open-month` pinned its cutoff before it knew the edition. A run without the edition, or with an old one, spoiled the month.
- A program killed between a registration's file and its line in the chain left a ledger that `open` called good and `check` did not.

The other four: missed weeks cost nothing; `status` did not notice other questions than the stamped ones; the week asked for and the numbers
used could come from two editions; and these notes gave numbers without a file, among them 17 variants where there had been 28.

The same reader then read the mended programs, and the first remedy for missed weeks did not hold. It let a week go free if the next
round's stamps were older than the week's numbers. But a round looks two weeks ahead, and the first of them is published before the next round
is registered. Leaving out the rounds that begin badly gave a claim without any skill in 77% of the reader's 3,000 simulated runs. So every missed
week counts −1 now. Three smaller faults are mended with it: a round could vanish from `status` together with its question document; a stamp that
arrived after the admission was still filed; and past an entry that was cut off the chain could go on, so that it could never be entered.

A third look found five more ways to a better account, each open to whoever may write into the ledger, and `check` was content with all of
them: a second rule after lost rounds; one good week counted under several weeks' names; a question document that named the stamped
questions but asked only one of them; baselines registered with other numbers than the archive gives; and a release date moved in EIA's
calendar, so that a lost round stayed pending. `status` now makes each round's document again and compares it whole, counts a missing outcome
21 days after the end of its week without asking the calendar, and computes all numbers again before a claim. On a full disk a half-written
file or line made the ledger unreadable; now it is whole or not there, also on a really full
volume of the Mac that runs the rounds.

Each fault in the programs has a test in `test_rc_07_round.py` or `test_monthly_change.py` that fails on the programs before, except the one
about two editions, which can no longer differ because both are read from one place.

## January's round of renewable fuel credits

Registered and stamped by both authorities on 29 December 2026 between 03:38:16 and 03:39:30 UTC, with the programs of commit
`d3551004979cd4414c1159f64b6ff9ff0305b0dd` and EPA's edition of November. Millions of credits for January 2027, median and 5% to 95%:

| | FORL | seasonal naive |
|---|---:|---:|
| D4 | 597.3 (505.6 to 700.2) | 530.1 (238.5 to 668.9) |
| D5 | 24.4 (10.1 to 40.7) | 23.1 (7.6 to 37.2) |
| D6 | 1,259.0 (1,155.0 to 1,353.7) | 1,236.6 (1,142.3 to 1,297.5) |

The first start stopped before anything was registered: `terms` refused with 514, because the page with Canada's open licence had changed
since 30 November. The two archived snapshots of 22 and 29 December were compared word by word. The licence is the same. The page has a new notice
that older browsers may lose access from January 2027. It was classified again, and the round began anew. `terms` compares the whole visible page, so it will stop again
when that notice goes.

## Not yet shown

- No weekly round is registered yet, and no rule is stamped.
- EIA's page with its terms answered our client with 403 on 22 and 28 December. `open` refuses until the terms have been read
  within the last seven days.
- No monthly round is scored yet. No claim rule covers it.
- A rehearsal went too far. On 28 December 2026, between 21:14 and 21:16 UTC, a faulty script registered January's three questions in two
  private copies of the ledger and had both authorities stamp them. The copies are not used. Both hold the same numbers, made by this
  program from EPA's edition of November, and the real round holds the same.
