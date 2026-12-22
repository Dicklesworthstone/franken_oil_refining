# RC-06: forecast round 1, scored by the rules set beforehand

State on 2026-12-22: 11 of 14 questions scored, 3 pending. The bead stays open for the three Canadian ones, which wait
for a release that covers the week ending 2026-12-15 (RC-05).

| File | What it holds |
|---|---|
| `scorecard.json` | Every registration's status and score, as of the UTC inside it |
| `e2e.jsonl` | One row per step of `scripts/e2e/rc_06_round1_scores.sh` |
| `replay_second_host.jsonl` | The same script with `--verify-only` on another machine, from a copy of the archived bytes |

The page is `docs/forecast/round_1_results.md`. The scores were appended once to `forecasts/wk0/observed_scores/`.

- **What decided the scoring.** The score, the primary baseline and the exclusions come from the preregistration. It does
  not say how to combine questions, so no combined score is given.
- **One observation.** The 11 questions resolve on one weekly report. Nothing here supports a claim of skill or
  calibration.
- **The capture was late.** EIA's report of 2026-12-16 was captured on 2026-12-22. The scores use the release mode
  `PubliclyAvailableAtTime`, and no first sight is claimed.
- **Frozen bytes.** One digest over all registrations, receipts, preregistration files and tokens is the same before and
  after the run (step 5).
- **OpenSSL on the second host.** The timestamp check accepts only OpenSSL 4.1.0. That host has 3.6.5, so the replay used
  a copy of the first machine's 4.1.0 build, with its config, through `FORL_OPENSSL`. Its first two attempts stopped at
  step 1 for want of the right version and then of the config file.
- **Not independent code.** The replay runs the same scripts on a second machine. A second implementation, written from
  the rules alone, is RC-25.
