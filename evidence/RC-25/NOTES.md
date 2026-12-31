# RC-25: the forecasts scored again, by other code

State on 2026-12-30: both programs give the same 11 scores to the last digit, and leave the same three questions open. The
bead stays open with RC-06, which waits for Canada's numbers for the week ending 2026-12-15.

| File | What it holds |
|---|---|
| `second_scores.jsonl` | What `scripts/forecast/independent_scores.py` says: each loss as an exact fraction |
| `comparison.jsonl` | 138 comparisons with `evidence/RC-06/scorecard.json` by `compare_scores.py`: all equal |
| `tampering.jsonl` | Five copies of the ledger, four of them changed, and what noticed each change |
| `AMBIGUITIES.md` | Every place where the rules allow a second reading, with the scores of both readings |
| `e2e.jsonl` | One row per step of `scripts/e2e/rc_25_independent_scores.sh` |

- **Who wrote it.** An AI agent that was given the preregistration, the registrations and the publisher's raw files, and was
  told to open neither the first scorer nor its results. It reported that it had not. It is the same kind of author as the
  first scorer's, so a mistake that both would make alike is not excluded.
- **How equal is meant.** The first scorer computes with fractions and prints 28 digits. Its own function is called again and
  its fraction compared, and then the printed digits with the same fraction.
- **The outcomes** come from the file that EIA served, not from the values that FORL had read out of it.
- **A forged ledger.** Whoever changes a forecast and then makes all ids, digests and links again gets a ledger that is sound
  in itself. The chain check and the scorer accept it. The time stamps do not.
- **What nothing here notices.** The lines that name the captured outcomes carry no time stamp. A forger who changes an
  outcome, its file name, the bundle and the line together is caught by the public git history alone.
- **Canada's three questions.** How they will be read was written down before their week was published
  (`AMBIGUITIES.md`, section 12). The two scorers read one rare case differently: a week whose percent is empty.
