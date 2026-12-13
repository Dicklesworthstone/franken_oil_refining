# F6: monthly reported RIN generation forecasts

F6 runs through the public WK0 lifecycle using EPA monthly CSV exports: fetch,
frozen recurring questions, build, signed registration, admission, replay,
external submissions, observed scoring, comparisons, calibration and immutable
score history. The source adapter is `scripts/forecast/epa_rins.py`; the
integration reuses its single parser and retained CSV/catalogue evidence.

The resolver is the [EPA monthly production catalogue](https://www.epa.gov/fuels-registration-reporting-and-compliance-help/spreadsheet-rin-generation-and-renewable-fuel).
The adapter's `history` command reports revisions. A registered forecast keeps
the exact input vintage selected by its frozen cutoff.

## Question meaning

| Field | Required value or meaning |
| --- | --- |
| `family` / `source_id` | `F6` / `SRC:EPA-23` |
| `d_code` / `series` | String `3` through `7`, paired with `D3` through `D7` |
| Source measure | `RIN_QUANTITY`: reported monthly RIN generation |
| `quantity` / `unit` | `Count` / `RINs` |
| `region` / `region_kind` | `US` / `national` |
| `aggregation` / `visibility` | `monthly` / `Public` |
| `target_month` | Exact `YYYY-MM` calendar month |
| `horizon` | UTC month start through the exclusive UTC start of the next month |
| `decimals` | Integer `0` |
| `input_format` | `epa-rins-csv` |
| `input_urls` | One-element array containing the stable EPA catalogue URL |
| `baselines` / `primary_baseline` | `["SeasonalNaive"]` / `SeasonalNaive` |
| `vintage_rule` | `FirstRelease`; observed-only results remain explicitly labelled pending stronger release evidence |

The source's `RIN_YEAR` and `Production Month` identify the reporting month,
with D-code retained in the series identity. `BATCH_VOLUME` remains a separate
measure in gallons. It never substitutes for RIN generation. The model does not
infer an equivalence factor, net out transactions or retirements, or interpret
these quantities as credit prices.

February 2028 spans `2028-02-01T00:00:00Z` through
`2028-03-01T00:00:00Z`, including its leap day. Model and report fields use
`anchor_month`, `target_month` and `horizon_months`. Months are never converted
to four weeks or a fixed number of days.

## Versioned monthly models

`scripts/forecast/monthly_rin_models.py` implements
`forl.monthly-rin-models@1`, separately from the weekly model policy.

The selected D-code must have a numeric observation for the selected edition's
reporting month and **72 consecutive numeric months ending there**. Sixty
months, including the anchor, form the training window; twelve earlier months
provide seasonal support. Missing rows and blank values never become zero.
Gaps before the active 72-month window do not invalidate a sufficiently complete
modern series. Sparse or currently absent D-codes refuse instead of silently
moving their anchor back to an older month.

Horizons are **one through twelve calendar months after the anchor**. Both
models use the same `60 - h` historical origins for horizon `h`, whose
outcomes were already observed by the anchor. The explicit minimum is 48 errors.
Publication lag can make a forthcoming target month several model months ahead.

For observations `y[t]`, anchor `a` and target `a+h`:

- **SeasonalNaive** uses point `y[a+h-12]` and historical errors
  `y[t+h] - y[t+h-12]` at the matched origins.
- **The entrant** uses point `y[a] + y[a+h-12] - y[a-12]` and its own errors
  `(y[t+h] - y[t]) - (y[t+h-12] - y[t-12])`.

Both produce q05 through q95 using type-7 empirical quantiles, a zero support
floor and half-even rounding to integer RINs. The existing registered linear
completion and endpoint atoms provide exact completed-distribution CRPS in RIN
units. The distributions remain explicitly uncalibrated.

Built-in authors are
`ModelVersion:forl-baseline-monthly-seasonal-naive:v1` and
`ModelVersion:forl-wk0-monthly-seasonal-rw:v1`. Each built-in registration
records its monthly model version, window, seasonal lag, minimum error policy,
actual error count and calendar horizon.

The existing preregistration already names F6 and SeasonalNaive for Forecast
and Nowcast. Its historical bytes, including the old `monthly [U]` cadence
label, remain unchanged. Existing weekly versions, authors, question fields
and output shapes remain unchanged.

## Input and outcome vintages

EPA uses different CSV URLs for successive editions. The question keeps the
catalogue as its resolver. Every built or registered input retains the **actual
CSV URL**, edition, parser, completion UTC, CSV digest/length, catalogue
digest/length and source classification.

At the frozen cutoff, selection takes the newest actually observed edition and
then its latest capture. An older edition downloaded later cannot replace it.
Conflicting equal-time captures refuse. CSV and catalogue bytes are rehashed
and their edition link reverified through freeze, build, register, replay and
observed scoring. The capture and information cutoff must precede registration.

An edition whose reporting month has not ended cannot enter the archive.
`inputs_as_of` fixes the information set; it does not backdate round creation.
Every generated round records its actual creation time.

Outcome resolution follows the effective newest-edition frontier at each
completed fetch, preserving the earliest numeric target found. Later revisions
do not rewrite it, and old-edition backfills cannot reverse that frontier. The
score keeps the complete CSV and catalogue evidence. Missing unrelated history
does not block resolution of a numeric target.

The earliest captured target can already contain revisions made before that
capture. The question's `FirstRelease` field names its intended official
resolution; descriptive observed scoring does not claim to fulfill it.
These receipts establish **FirstFetch/FirstObserved**. Edition labels and URL
dates do not establish the original publication UTC. Ordinary F6 scores report
`DescriptiveFirstObserved`, `outcome_basis="FirstObserved"` and
`official_resolution="PendingFirstReleaseEvidence"`.
`--release-mode PubliclyAvailableAtTime` remains pending for F6, and
`qualification_asserted` remains false.

An early observed target closes new registration even if the declared deadline
is later. Inputs and newly observed outcomes are checked again under the same
lock used by capture append. External submissions receive these checks and
inherit the exact monthly question, lead class and companions.

## Recurring workflow

Use a configured WK0 ledger with its verified preregistration and TSA settings;
keep source objects in the existing external input store. Set `RIN_LEDGER`
and `RIN_STORE` to those locations.

This illustrative December-to-January template uses **declared example
deadlines**, not an EPA publication schedule. Replace its deadlines and initial
cutoff declaration with the intended values before use.

```json
{
  "inputs": [{
    "source_id": "SRC:EPA-23",
    "url": "https://www.epa.gov/fuels-registration-reporting-and-compliance-help/spreadsheet-rin-generation-and-renewable-fuel",
    "format": "epa-rins-csv"
  }],
  "questions": [{
    "qid": "F6-D4-2026-12-template",
    "family": "F6",
    "visibility": "Public",
    "source_id": "SRC:EPA-23",
    "region": "US",
    "region_kind": "national",
    "d_code": "4",
    "series": "D4",
    "observable": "Reported monthly RIN generation",
    "propkey": "rin_generation",
    "support": "US D4 reported generation during one calendar month",
    "instance": "month 2026-12",
    "release": "EPA monthly production export; declared deadline",
    "release_due": "2027-02-01T00:00:00Z",
    "vintage_rule": "FirstRelease",
    "cutoff_source": "declared",
    "cutoff_note": "Example declared deadline; no publisher schedule assertion",
    "cutoff_pinned_utc": "2026-12-07T00:00:00Z",
    "target_month": "2026-12",
    "horizon": {"start": "2026-12-01T00:00:00Z", "end": "2027-01-01T00:00:00Z"},
    "quantity": "Count",
    "unit": "RINs",
    "aggregation": "monthly",
    "decimals": 0,
    "baselines": ["SeasonalNaive"],
    "primary_baseline": "SeasonalNaive",
    "input_format": "epa-rins-csv",
    "input_urls": ["https://www.epa.gov/fuels-registration-reporting-and-compliance-help/spreadsheet-rin-generation-and-renewable-fuel"]
  }]
}
```

Fetch current data and inspect the exact template commitment:

```sh
python3 scripts/forecast/wk0_registrations.py terms \
  --ledger "$RIN_LEDGER" --store "$RIN_STORE" \
  --cores 1 --mem-gb 1 --wall-min 5
python3 scripts/forecast/wk0_registrations.py fetch \
  --ledger "$RIN_LEDGER" --store "$RIN_STORE" --questions rin-template.json \
  --cores 1 --mem-gb 1 --wall-min 5
python3 scripts/forecast/wk0_rounds.py describe --template rin-template.json \
  --cores 1 --mem-gb 1 --wall-min 5
```

Use the returned `template_blake3` and an actual completed capture UTC in the
schedule below. Every template question must occur exactly once. Monthly
releases use `target_month`; weekly questions require separate `target_week`
releases if a cohort contains both.

```json
{
  "schema": "forl.forecast.round-schedule.v1",
  "round_id": "rin-2027-01",
  "template_blake3": "REPLACE_WITH_THE_EXACT_TEMPLATE_BLAKE3",
  "inputs_as_of": "REPLACE_WITH_THE_ACTUAL_CAPTURE_UTC",
  "releases": [{
    "questions": ["F6-D4-2026-12-template"],
    "target_month": "2027-01",
    "horizon": {"start": "2027-01-01T00:00:00Z", "end": "2027-02-01T00:00:00Z"},
    "release_due": "2027-03-01T00:00:00Z",
    "release": "EPA monthly production export; declared deadline",
    "cutoff_source": "declared",
    "cutoff_note": "Example declared deadline; no publisher schedule assertion"
  }]
}
```

Freeze it with:

```sh
python3 scripts/forecast/wk0_rounds.py freeze \
  --template rin-template.json --schedule rin-schedule.json \
  --ledger "$RIN_LEDGER" --store "$RIN_STORE" \
  --cores 1 --mem-gb 1 --wall-min 5
```

The result's `next_commands` supplies exact `terms`, `build` and `register`
commands against the retained document. Targets must advance their template by
whole calendar months and lie one to twelve months after the selected input
anchor. Monthly boundaries are exact UTC month boundaries; the weekly civil-time
adjustment cannot alter them. Identical retries return the original document.
Reusing a round identity with changed content refuses, including concurrent
attempts.

Capture subsequent source editions directly, without changing a retained
question document:

```sh
python3 scripts/forecast/epa_rins.py fetch \
  --ledger "$RIN_LEDGER" --store "$RIN_STORE" \
  --cores 1 --mem-gb 1 --wall-min 5
```

After registration, use the existing ledger `index` and `admit` commands with
the actual committed registration and TSA bytes. `replay` uses the frozen
source vintage. After capturing new exports, `score-observed`,
`scorecard-observed`, `compare-entrants`, `record-observed` and `score-history`
use the same ledger/store. Monthly comparisons and calibration expose
`horizon_months`; quarterly sensitivity uses the target month's calendar
quarter. F6 enters the public-family count through the existing verified
admission path.

## Verification

`test_monthly_rin_models.py` covers leap years, year transitions, all twelve
horizons, matched-error counts, an independent exact-rational quantile oracle,
missing months, integer precision and half-even rounding.

`test_epa_rin_forecasts.py` covers source binding, count/volume separation,
retained catalogue and CSV integrity, revisions, backfill precedence, frozen
cutoffs, unfinished periods, concurrent rounds, lock-time refusals and unchanged
historical preregistration. Its signed lifecycle uses two real independent local
TSA roots and a real local git remote through admission, external submission,
replay, scoring, calibration, comparison, immutable history and count. This is
local functional evidence and does not assert a native milestone gate or prove
EPA's original publication time.
