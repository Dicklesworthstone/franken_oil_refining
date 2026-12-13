# Internal PADD retail-price forecasts

`scripts/forecast/eia_retail_forecast.py` produces one-, two-, three- and
four-week price distributions from one retained EIA retail series. Each horizon
includes a random walk, seasonal naive model and seasonal random walk, together
with their historical error counts and exact quantiles.

The command consumes the `SRC:EIA-17` weekly market archive described in
[market_tapes.md](market_tapes.md). It performs no network requests. Its output
is an **Internal F7r model artifact**, with `status: UnregisteredModelOutput`
and `qualification_asserted: false`.

## Capture the history, then compute

The input must be a weekly `/v2/petroleum/pri/gnd/data/` query with an explicit
series in one of the five PADDs. Keep the API key in `EIA_API_KEY`; the retained
URL must omit it. Narrow the query enough to return every requested row in one
complete response, within the archive's 5,000-row limit.

For example, this query selects East Coast all-grades retail gasoline. EIA's
[published series page](https://www.eia.gov/dnav/pet/hist/LeafHandler.ashx?n=PET&s=EMM_EPM0_PTE_R10_DPG&f=W)
identifies the weekly series and its dollars-per-gallon units. Adjust the date
window to include the latest observation and sufficient history for your run.

```sh
FORL_RETAIL_QUERY='https://api.eia.gov/v2/petroleum/pri/gnd/data/?frequency=weekly&data%5B0%5D=value&facets%5Bduoarea%5D%5B0%5D=R10&facets%5Bproduct%5D%5B0%5D=EPM0&facets%5Bprocess%5D%5B0%5D=PTE&start=2020-01-01&end=2026-12-07&offset=0&length=5000'
FORL_RETAIL_SERIES='EMM_EPM0_PTE_R10_DPG'

python3 scripts/forecast/eia_vintages.py fetch \
  --source-id SRC:EIA-17 --url "$FORL_RETAIL_QUERY" \
  --ledger "$FORL_FORECAST_LEDGER" --store "$FORL_FORECAST_INPUTS" \
  --cores 1 --mem-gb 1 --wall-min 5
```

Use the successful receipt's completed-response `utc` as `FORL_DATA_CUTOFF`, or
choose a later explicit UTC cutoff for which the first forecast target remains
in the future. The ledger and raw input store should remain outside the git
repository. The forecast command uses the same exact keyless query URL:

```sh
python3 scripts/forecast/eia_retail_forecast.py \
  --url "$FORL_RETAIL_QUERY" --series "$FORL_RETAIL_SERIES" \
  --ledger "$FORL_FORECAST_LEDGER" --store "$FORL_FORECAST_INPUTS" \
  --as-of "$FORL_DATA_CUTOFF" --history-weeks 260 \
  --visibility Internal --cores 1 --mem-gb 1 --wall-min 5
```

The JSON report goes to standard output. This computation does not append a
forecast registration, obtain timestamps, record an outcome, or update a
scorecard. It can also be called from Python:

```python
report = eia_retail_forecast.forecast(
    query_url, ledger_directory, raw_input_store, data_cutoff, series_id,
    history_weeks=260, visibility="Internal",
)
```

## Exact series and history requirements

The selected series must keep one `duoarea`, `product`, `process` and unit
throughout the captured history. The accepted areas are `R10`, `R20`, `R30`,
`R40` and `R50`, reported as PADD 1 through PADD 5. National, state and sub-PADD
series are outside this adapter's scope. Other series in a complete capture
are ignored after the capture itself has been validated.

The accepted unit strings are `Dollars per Gallon` and `$/GAL`. The chosen
string is retained unchanged. A unit change within the selected series
refuses, even between these two accepted spellings. No price is converted to
barrels, cents or another currency. Finite negative observations and negative
model quantiles are preserved.

Let `H` be `history_weeks`. It defaults to 260 and must be an integer from
104 through 520. The computation requires **H + 52 consecutive, nonmissing
weekly observations**, ending at the latest selected period. Thus the default
requires 312 observations; the minimum setting requires 156. The extra 52
weeks supply the seasonal operands for every training origin.

Every required date is exactly seven days apart. A missing row or a publisher
missing-value marker produces a refusal listing the affected periods. Extra
off-grid observations inside this support window also refuse. Older missing
observations outside the required window do not shorten or enlarge training.
No interpolation, forward fill or replacement from another capture occurs.

Decimal inputs are converted to exact rational values. The implementation
accepts finite decimals with at most 1,000 coefficient digits and an absolute
exponent of at most 1,000, and refuses larger representations before expanding
them. Output values are terminating decimal strings without context rounding
or arbitrary display precision.

## Models and uncertainty

Let `a` be the latest observed week, `y(t)` its price series, and `h` one of
1, 2, 3 or 4. A seasonal year is exactly **52 weeks**, not a calendar-year date
substitution. All three models use the same origins, from `a - H + 1` through
`a - h`, so every training endpoint is observed by `a`.

| Model | Base point for target `a + h` | Historical error at origin `t` |
|---|---|---|
| `RandomWalk` | `y(a)` | `y(t+h) - y(t)` |
| `SeasonalNaive` | `y(a+h-52)` | `y(t+h) - y(t+h-52)` |
| `SeasonalRandomWalk` | `y(a) + y(a+h-52) - y(a-52)` | `y(t+h) - y(t) - y(t+h-52) + y(t-52)` |

For each model and horizon, the command adds empirical error quantiles to the
base point. Each error sample has **H - h** observations, with a fixed minimum
of 100. The output retains the first and last error-origin dates and the sample
size so a consumer can verify the training window.

Empirical quantiles use Hyndman-Fan type 7: sort the errors, locate zero-based
position `(n - 1) * p`, and interpolate between the adjacent order statistics.
There are 19 probability levels, `0.05`, `0.10`, ... `0.95`. The report declares
`LinearQuantile` interpolation between the resulting knots and `EndpointAtoms`
for the remaining probability at the endpoints. Coincident knots can add to
those atoms. The distribution support is `Real`.

`base_point` is the model's structural prediction. `median` is the base point
plus the median historical error and can differ from it. This makes any
empirical location correction visible. These historical residual distributions
are uncalibrated; the command does not measure held-out coverage or establish
forecast skill.

## Availability and revisions

The archive selects the latest complete capture at or before `--as-of` and
rechecks the retained raw bytes against the receipt. The report carries that
receipt in `archive`, including its source policy, original query, parser,
digest, length and completed-response time. Availability remains `FirstFetch`.

The following time checks are separate:

- The requested information cutoff cannot be later than the actual execution
  time.
- The selected series cannot contain an observation after the cutoff.
- The first target, seven days after the latest observed period, must be after
  the cutoff. For this comparison, the target date starts at 00:00:00 UTC.

If the latest capture is stale, the command refuses the entire four-horizon
bundle. It does not present an already elapsed first target as a forecast just
because later horizons remain in the future. Fetch a newer complete tape or
use a genuine earlier captured information set.

Later revisions remain separate captures. Reusing an earlier cutoff selects
the original payload and reproduces its numerical predictions. Recomputing
that output after its targets have elapsed remains possible, but its status
stays `UnregisteredModelOutput`; historical reconstruction cannot create a
past forecast registration. Permission checks record the actual execution
time rather than borrowing the historical data cutoff.

A corrupt or ambiguous selected capture refuses. The adapter never falls back
to an older good capture to conceal missing or damaged current evidence.

## Rights and output fields

The archive retains an explicit `Analyze` authorization for the EIA own-survey
retail source. The model report also emits a separate `fit_authorization` with
action `Fit`, basis `PublicDomain`, source `SRC:EIA-17` and the actual check
time, using the source policy already represented in the market archive.
Third-party spot `Analyze` grants do not authorize this model or change its
source. See [market_tapes.md](market_tapes.md) for the grant and terms-review
contracts.

Internal F7r restrictions remain on the report, each horizon and each model.
Attribution and API-key obligations remain in the source policy. Public
artifact and public forecast eligibility are false. `--visibility Public`
refuses before archive access. Any `terms_review` signal from the archived
source authorization remains attached to the output.

The principal result fields are:

| Field | Meaning |
|---|---|
| `schema`, `model_version`, `status` | Versioned output contract and unregistered status |
| `series`, `dimensions`, `region`, `unit` | Exact selected series and unchanged units |
| `as_of`, `archive`, `availability_basis` | Information cutoff and retained input evidence |
| `history`, `parameters` | Required support, training start and fixed model parameters |
| `distribution` | Probability levels and declared completion rules |
| `rows` | Four target periods, each containing all three models |
| `source_policy`, `use_authorization`, `fit_authorization`, `terms_review` | Output restrictions and current permission decisions |

## Refusals and verification

| Code | Typical cause |
|---|---|
| 506 | Missing selected series, required week, seasonal operand or retained payload |
| 505 | Corrupt retained bytes or conflicting payloads at one completion instant |
| 510 | Future cutoff, unavailable vintage, future observation or elapsed first target |
| 513 | Requested Public output |
| 902 | Wrong route, unstable identity or units, unsupported area, malformed decimal or off-grid history |
| 919 | Missing, nonfinite or nonpositive job budgets |

`scripts/forecast/test_eia_retail_forecast.py` uses synthetic responses through
the actual capture, content-addressed store and vintage selector. It checks
constant, linear, seasonal and irregular numerical oracles; exact precision;
all four horizons; missingness; source identity; revisions; time restrictions;
corruption; permission labels; and a successful CLI subprocess. These checks
support this Python implementation without asserting a native qualification
gate or registered forecast performance.
