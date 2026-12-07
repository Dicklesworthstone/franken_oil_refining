# Historical 3-2-1 crack indices from retained EIA spot prices

`scripts/forecast/eia_cracks.py` computes an Internal 3-2-1 crack index from three
explicitly selected series in one complete, verified EIA-15 capture. It turns the
retained market tapes into a reproducible daily economic series while preserving
the exact input vintage, original quotes, and source-use restrictions.

The formula is the comprehensive plan's §28.2 / FX-EDR-14 definition:

```text
C321 = (2 × 42 × gasoline_USD_per_gal
          + 42 × distillate_USD_per_gal
          − 3 × crude_USD_per_bbl) / 3
```

The unit is **USD per barrel of crude input**. Gasoline at $2.50/gal, distillate at
$3.00/gal and crude at $80/bbl produce a $96 three-barrel basket, hence **$32/bbl**.
Negative quotes and negative indices remain valid. This benchmark represents a
fixed three-barrel basket; site-specific yields, energy, taxes and operating costs
belong to refinery economics.

## Prepare the retained inputs

First capture a complete `SRC:EIA-15` daily spot query using
[`eia_vintages.py`](../../scripts/forecast/eia_vintages.py). The one query must
contain all three requested series. Narrow its date range or facets until it fits
a complete response; the existing capture path refuses incomplete pagination.
Keep the exact keyless query URL: it identifies both the archived payload and its
use grant. Supply the API key through `EIA_API_KEY` when fetching.

```sh
python3 scripts/forecast/eia_vintages.py fetch \
  --source-id SRC:EIA-15 --url "$FORL_SPOT_QUERY" \
  --ledger "$FORL_FORECAST_LEDGER" --store "$FORL_FORECAST_INPUTS" \
  --cores 1 --mem-gb 1 --wall-min 5
```

An explicit Analyze grant with retained evidence is required at the actual read
time. It must cover the selected payload, exact query, principal, purpose and
territory. A historical data cutoff does not renew an expired grant. See
[market_tapes.md](market_tapes.md) for the grant format and evidence requirements.
This command reuses that same authorization path and source policy.

Select the crude, gasoline and distillate series from the retained response's
metadata. Supply three distinct identifiers; there are no implicit market or
product defaults. Each selected series must resolve to one stable `duoarea`,
`product`, and `process` identity throughout that capture. The resolved dimensions
are reported with the selection. The operator is responsible for choosing the
intended regional basket; the command preserves those choices explicitly.

Supported original publisher units are exact strings:

| Role | Supported units |
|---|---|
| Crude | `Dollars per Barrel`, `$/BBL` |
| Gasoline | `Dollars per Gallon`, `$/GAL` |
| Distillate | `Dollars per Gallon`, `$/GAL` |

Other unit strings require an explicit future extension. The command rejects
them instead of guessing currency, cents-to-dollars conversion, or a price basis.
The original unit remains attached to every component.

## Compute a daily history at a data cutoff

```sh
python3 scripts/forecast/eia_cracks.py \
  --url "$FORL_SPOT_QUERY" \
  --crude-series "$FORL_CRUDE_SERIES" \
  --gasoline-series "$FORL_GASOLINE_SERIES" \
  --distillate-series "$FORL_DISTILLATE_SERIES" \
  --ledger "$FORL_FORECAST_LEDGER" --store "$FORL_FORECAST_INPUTS" \
  --as-of "$FORL_DATA_CUTOFF" \
  --principal research-desk --purpose Research --territory US \
  --cores 1 --mem-gb 1 --wall-min 5
```

`--as-of` selects the latest complete capture observed by that UTC instant. It
controls **capture availability**, while the query's date range controls which
price periods the response contains. `availability_basis` remains `FirstFetch`:
an old observation date does not establish when the publisher originally
released those particular bytes. A later captured revision changes the result
at later cutoffs; the earlier cutoff retains its original payload and result.

All three legs come from the same verified snapshot. This is a daily history
within one selected capture. To inspect how the underlying quotes changed across
captures, use the existing `eia_vintages.py history` command.

The Python entry point is:

```python
history(url, ledger, store, cutoff,
        crude_series, gasoline_series, distillate_series,
        principal="research-desk", purpose="Research", territory="US",
        visibility="Internal")
```

## Matching dates and retaining gaps

The output date set is the union of observation dates in the three selected
series. Dates that occur only in unrelated series do not enter the result.
The command joins exact dates, without filling forward, interpolating or
inventing trading-calendar sessions.

Each row has one of two statuses:

| Status | Value | Meaning |
|---|---|---|
| `Computed` | Exact rational string | All three components are present and have numeric values on that date. |
| `MissingComponents` | `null` | At least one leg is absent or has a publisher missing value. |

`missing_components` names each missing role and distinguishes
`ObservationAbsent` from `PublisherValueMissing`. A completely absent requested
series refuses the request, because the configured basket cannot be resolved.
If all series exist but their dates do not overlap, the result can consist
entirely of explicit gaps. `coverage` reports total dates, computed dates, gaps,
and missing counts by role.

Arithmetic uses `Fraction(Decimal(value))`, matching the archive's admitted
decimal spelling without introducing binary floating-point rounding. Values are
labelled `ExactRational`: `32` means exactly 32, while `1/100` means exactly 0.01.
The original publisher decimal strings remain in `components`.

## Evidence and access labels

The JSON response uses `schema="forl.eia.crack-history.v1"` and includes:

- The formula, algorithm version, output unit and explicit role-to-series mapping.
- Full original normalized component rows, including publisher values and dimensions.
- The shared archive receipt, capture digest and size, cutoff and availability basis.
- Current Analyze authorization and source policy.
- Internal restrictions on computed values, missing rows and coverage counts.

The computation reads and verifies the existing archive. It does not mutate the
input index, grants, terms history or payload files. Outputs remain Internal and
carry `qualification_asserted=false`. Analyze permission establishes neither Fit
permission nor redistribution permission. Native market-factor qualification and
F7 forecast registration remain separate workflows.

## Refusals

The existing reader checks archived payload bytes and permission evidence before
the calculation. Missing or expired authorization refuses with 508, Public
visibility with 513, changed archive/evidence bytes with 505, and a data cutoff
before any observed capture with 510. Invalid role assignments, unstable series
identity or unsupported units refuse with 902. A selected series absent from the
capture refuses with 506. The CLI requires positive finite cores, memory and wall
time; an undeclared or invalid budget refuses with 919.

The regression suite is `scripts/forecast/test_eia_cracks.py`. It exercises the
known-answer basket, exact arithmetic, negative values, missingness, explicit
identities and units, revisions, current permissions, damaged evidence and CLI
behavior through synthetic capture/CAS fixtures.
