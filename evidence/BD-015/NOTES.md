# BD-015: the first public forecast registrations

Bead `forl-fcst-reg-fiu`. On 2026-11-30, 14 uncalibrated `Forecast`-class public registrations were counted in
`forecasts/wk0` across three families: F1 (5), F2 (6) and F3 (3). Each one has:

- two verified RFC 3161 receipts, from DigiCert and FreeTSA;
- the public commit hash
  [`3e0dc35`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/3e0dc3584017a23aafe7bc33a01cbc917eab20b7);
- a companion baseline registered beside it;
- a CRPS scoring contract fixed before resolution.

No score is published, and nothing here asserts a current qualification (§72.2 rule 3; §52.4).

## Order of events (UTC, 2026-11-30)

| Time | Event |
|---|---|
| 10:21:48 | `forecasts/wk0/questions.json` frozen: 14 questions, each with its cutoff pinned |
| 10:21:53–10:22:23 | 13 baseline inputs fetched; bytes archived outside git, locators in `inputs.jsonl` |
| 10:22:53, 10:22:55 | the KILL-RET-LEDGER pre-registration stamped by DigiCert, then FreeTSA |
| 10:23:55 | the pre-registration's latest possible issuance (gen_time plus the 60 s fallback accuracy) |
| 10:24:00.5 | the first registration recorded (`register` refuses 510 until the instant above has passed) |
| 10:24:00–10:25:49 | 39 registrations recorded; 78 tokens, all verified |
| 10:26:32 | commit `3e0dc35` pushed to `origin/main` |
| after push | all 39 indexed to `3e0dc35` and admitted: `TwoIndependentTsa`, counted, `Forecast` |

The valid time starts at 2026-12-05T05:00Z (F1, F2) and 2026-12-09T05:00Z (F3). Every proven commit time is more than
four days before its start, so the lead class is `Forecast`, not `Nowcast`.

## The pre-registration (KILL-RET-LEDGER, §10.10)

- **File:** `forecasts/wk0/preregistration/preregistration.json`, BLAKE3
  `b90ae475d80ce8ecbe514709a9d5edcec26b71bce088eb520e21082de2506d90`. Its receipts and `proof.jsonl` sit beside it.
- **Families:** F1–F6 (the recurring public-aggregate families).
- **Lead classes:** `Forecast` and `Nowcast`.
- **Primary baseline per family and lead class (§10.3):** seasonal-naive where §10.3 lists it (F1, F2, F6), otherwise
  the family's listed baseline (F3 and F4 persistence, F5 climatology).
- **Out of scope, as the plan says:** F7, F7r and F8 are Internal. F9 does not enter the test (R4-cod_1-18). F10 and
  F11 are public only on source admission.
- **Verification:** `wk0_registrations.py verify-prereg` re-verifies both receipts with the independent verifier and
  the pinned oracle (OpenSSL 4.1.0); they agree. It also checks that the latest possible issuance precedes the first
  recorded registration.

## The questions and their pinned cutoffs (§10.2, X2 #16)

| Family | Questions | Resolver | Target | `release_due` | Cutoff source |
|---|---|---|---|---|---|
| F1 | PADD 1–5 percent utilization | WPSR `SRC:EIA-03`, first release | week ending Fri 2026-12-11 | 2026-12-16T15:30Z | EIA's published WPSR schedule |
| F2 | PADD 2 and 3 crude (ex-SPR), total gasoline and distillate stocks | WPSR `SRC:EIA-03`, first release | same week | 2026-12-16T15:30Z | EIA's published WPSR schedule |
| F3 | CER percent of capacity: Ontario; Quebec & Eastern Canada; Western Canada | `SRC:CA-13`, first update containing the week | week ending Tue 2026-12-15 | 2027-01-04T05:00Z | declared |

- **F1, F2:** the WPSR schedule page (archived among the inputs) gives Wednesday 10:30 a.m. eastern. Its exception
  list does not include the week ending 2026-12-11.
- **F3:** CER publishes no update schedule for this file. On 2026-11-30 its latest week was 2026-10-20, about a
  six-week lag with monthly updates. The declared cutoff precedes the earliest plausible update containing the target
  week.
  - If an update appears earlier, `wk0_registrations.py first-availability` records it, and the earlier instant binds.
  - Every registration at or after it is then excluded (510, subcase `registration`). The tests plant this case.
- **Region classes:** PADDs and CER regions (each aggregates at least three refiners) are public aggregates under the
  OPEN-RET-01 guard. No question names a site.

## Models (from the archived bytes only)

Each question has 19 quantiles, q05 to q95, under CRPS. The contract:

- linear interpolation between registered quantiles;
- point masses of 0.05 at q05 and at q95;
- support [0, ∞).

All 39 bodies share one contract digest: `blake3:201258f3…`.

| Author | Method |
|---|---|
| `forl-baseline-persistence:v1` | The last value at the anchor, plus the empirical quantiles (type 7) of h-week changes |
| `forl-baseline-seasonal-naive:v1` | The value 52 weeks before the target, plus the quantiles of 52-week differences |
| `forl-wk0-seasonal-rw:v1` (entrant) | Seasonal random walk: the last value plus last year's h-week change over the same weeks; quantiles of its own historical errors |

- **Error window:** the five years before the anchor; 258 errors (EIA) or 253 (CER).
- **Anchors:** 2026-11-20 for EIA (h = 3) and 2026-10-20 for CER (h = 8).
- **Rounding:** utilization to 0.1, stocks to whole thousand barrels.
- **No lookahead:** a test proves that weeks after the anchor never change a model.
- **Authors:** roles and model versions only.
- **Abstentions:** 0 for the entrant.

## Results

| Check | Result |
|---|---|
| `forl_forecast.py check` (the forecast registration receipt verifier) | exit 0. 39 registrations; chain verified from genesis; 78 tokens verified by both verifiers; 0 problems |
| `wk0_registrations.py count` | counted total 14: F1 5, F2 6, F3 3; all `Forecast`. The 25 exclusions are all "a companion baseline, not an entrant forecast" |
| `scripts/e2e/bd_015_first_registrations.sh` | exit 0. Five steps: terms and eligibility, pre-registration, receipt verifier, count, evidence |
| `scripts/forecast/test_bd_015.py` | 30 tests pass (three consecutive runs). BD-014's 27 still pass |

Resolver terms (514, §49.4):

- Each resolver's terms page was snapshotted as its classification: EIA's copyright and reuse page, and the Open
  Government Licence – Canada.
- Every e2e run re-checks the visible-text digest. A change refuses with 514 `source_terms_changed` until the source is
  re-classified.

## What this bead does not register, and why

| Item | Status | Reason |
|---|---|---|
| C125, C126 (F9, Internal) | split to **BD-015.1** (`forl-00b3`), which blocks BD-280 | No source in the plan's registry resolves either question, and the body schema requires an `SRC:` id. C126 also needs its qualifying-release rule and point probability frozen. Registering would have meant inventing a source |
| F5 FIRMS | not registered | The FIRMS API needs a map key tied to an operator e-mail. When it is used: VIIRS NOAA-20/21 only (planted S-NPP and Terra cases refuse) |
| F6 EMTS | not registered | The cadence is [U] and no cutoff can be pinned (Pending, X2 #16). The export is a Qlik app |
| F8 TCEQ | Pending | No BD-375 `Analyze` basis for ST-25; no entry and no climatology baseline is computed |
| F4 | not registered | Not a §49.8 named input; it would not count |

## Files

| File | What it is |
|---|---|
| `forecast.jsonl` | The `forecast` profile, one line per registration. Each line has: id; per-receipt TSA, token BLAKE3, genTime and accuracy; commit hash; resolution (`SRC:` id, release, vintage rule); `score: null`; family; visibility; role; lead; `counted` with its exclusion reasons; baseline ids; contract BLAKE3; file digests |
| `summary.json` | The counts and exclusions, `scores_published: 0`, `qualification_asserted: false`, and the BLAKE3 of `forecast.jsonl` |
| `report.jsonl` | BD-014's own report over the same ledger, for cross-checking |
| `check_output.json` | The receipt verifier's output |
| `count.json` | The full count with per-registration reasons |
| `e2e.jsonl` | The `e2e` step log (append-only) |

The baseline inputs are content-addressed at `FORL_FORECAST_INPUTS` (default
`/Users/Shared/forl-archive/forecast-inputs`), outside git. `forecasts/wk0/inputs.jsonl` records each one's URL, UTC
time, HTTP status, size, BLAKE3 and rights.
