# CER regional refinery crude-run archive

`scripts/forecast/cer_runs.py` retains and reads Canada Energy Regulator source
`SRC:CA-13`: weekly refinery crude runs, utilization and published averages for
Ontario, Quebec & Eastern Canada, and Western Canada. One shared parser serves
the observation commands and consumers of its verified archive receipts.

The adapter captures the complete current CSV together with its version-pinned
data dictionary. It provides `fetch`, `as-of` and `history`; all six published
numeric measures remain available without rebuilding them from other columns.

## Operator workflow

Run from the repository root. Use an existing ledger and its input store through
`FORL_FORECAST_LEDGER` and `FORL_FORECAST_INPUTS`; keep the receipt output under
an operator `BIG_SCRATCH` directory outside git.

```sh
python3 scripts/forecast/cer_runs.py fetch \
  --ledger "$FORL_FORECAST_LEDGER" --store "$FORL_FORECAST_INPUTS" \
  --cores 1 --mem-gb 1 --wall-min 5 \
  > "$BIG_SCRATCH/cer-runs-capture.json"

CER_RUNS_AS_OF=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["utc"])' \
  "$BIG_SCRATCH/cer-runs-capture.json")

python3 scripts/forecast/cer_runs.py as-of \
  --ledger "$FORL_FORECAST_LEDGER" --store "$FORL_FORECAST_INPUTS" \
  --as-of "$CER_RUNS_AS_OF" --period 2026-11-17 --region Ontario \
  --cores 1 --mem-gb 1 --wall-min 5

python3 scripts/forecast/cer_runs.py history \
  --ledger "$FORL_FORECAST_LEDGER" --store "$FORL_FORECAST_INPUTS" \
  --as-of "$CER_RUNS_AS_OF" --period 2026-11-17 --region Ontario \
  --cores 1 --mem-gb 1 --wall-min 5
```

`fetch` needs no API key and accepts no caller-supplied URL. It retrieves only
the fixed official weekly CSV and its dictionary. Each successful capture
appends a receipt to the same locked `inputs.jsonl` used by the forecast input
archive; BLAKE3 objects are immutable and verified when reused. The command
requires finite, positive core, memory and wall-time declarations. HTTP reads
also have fixed byte limits and a timeout.

`as-of` reads the latest complete capture available by a UTC instant. Omit
`--period` for all reported weeks or omit `--region` for all three published
regions. `history` requires an exact week-ending `--period YYYY-MM-DD`; region
is optional. Region labels must match the source exactly, including
`'Quebec & Eastern Canada'` and `'Western Canada'`. No Canada-wide aggregate
or refinery-specific value is derived.

## Measures and missingness

Each row is identified by **week-ending date and region**. Source dates are
parsed from their exact `MM/DD/YYYY` form and returned as ISO `YYYY-MM-DD`.
The six numeric fields retain the original decimal strings.

| Published column | Output field | Unit |
| --- | --- | --- |
| Crude Volumes For The Week | `crude_runs` | thousand cubic metres per day |
| Percent Of Capacity | `percent_of_capacity` | `%`, literal percentage |
| 4 Week Average | `four_week_average` | thousand cubic metres per day |
| 4 Week Average Last Year | `four_week_average_last_year` | thousand cubic metres per day |
| YTD Average | `ytd_average` | thousand cubic metres per day |
| YTD Average Last Year | `ytd_average_last_year` | thousand cubic metres per day |

Despite the first column's name, the crude-run measure is a **daily rate** for
the reporting week, not the week's total volume. It is not converted to barrels
or multiplied by seven. The averages remain the publisher's reported values;
they are not reconstructed from the retained rows.

Utilization `"95.910"` means **95.910%**, not a fraction of one. Values above
100% are valid in this source and remain unchanged; the attributed fixture
includes the published `"105.760"`. This encoding differs from the CA-12
apportionment fraction. Negative values and non-finite numeric strings refuse.

Blank numeric cells are `null`, and a reported `"0.000"` remains a reported
zero. Missing weeks and regions are not inserted or filled. Consumers that
require a complete weekly model history must check their own selected grid.

`week_end_last_year` preserves the publisher's reference date, or `null` if it
is blank. Early 1990 records repeatedly name January 2, 1990 as this reference.
The parser retains that reported date without forcing a 364-day offset or
silently replacing the source's last-year averages.

## Capture time and revision history

The source is a rolling full-history file. Each successful fetch is an
`ObservedPayload` with **FirstFetch** availability after both complete HTTP
response bodies arrive. Its receipt binds the data and dictionary by BLAKE3 and
byte count. Older observation dates and HTTP Last-Modified metadata cannot
establish the availability of an uncaptured earlier payload.

Consequently, a download made today can be used at today's capture time. It
cannot prove what was available to a forecast made in 1990 or before any other
historical release. A cutoff before the first retained capture refuses
`510 vintage_not_observed`.

Reads rehash both retained objects and verify the source, fixed URL, format,
parser, completion metadata, attribution policy and actual row count. A damaged
latest eligible snapshot refuses rather than falling back silently to an older
snapshot. Captures after the cutoff are excluded. Different payloads at one
completion instant are ambiguous and refuse.

History compares each region/week between complete snapshots. It reports
`Appeared`, `Revised` and `Disappeared`; revisions include changes to any of the
six measures, missingness, or the published last-year reference date. Equivalent
decimal spellings such as `95.910` and `95.9100` do not create a value revision,
although both raw files remain retained. Before/after observations and current
and previous capture evidence travel with each change, including the dictionary
locator and attribution.

## Source, descriptor and reuse

- [Official weekly crude-run CSV](https://www.cer-rec.gc.ca/open/imports-exports/crude-runs-weekly.csv).
- [Official data dictionary](https://www.cer-rec.gc.ca/open/imports-exports/crude-runs-data-dictionary.csv).
- [Government of Canada dataset record](https://open.canada.ca/data/en/dataset/5c0099e0-7081-404e-a95f-b0541de06630).

Parser `forl.cer-runs@1`, format `cer-runs-csv`, pins the exact 638-byte dictionary
to `blake3:83f89a81dc89eefb9a9d22d168de2c35cd87cea7a9eb54cb4570acf957b086a2`.
The dictionary has field/description records without a header and an additional
YTD glossary entry. A changed dictionary requires review and a new parser
version; familiar column names alone cannot admit it. Duplicate region/week
identities, changed rate units or regions, malformed dates, changed columns and
invalid numeric values also refuse `902 input_schema_unsupported`.

The reusable Python interface provides `fetch_input(ledger, store)`,
`parse_payload(data, dictionary)`, `visible_captures(ledger, cutoff)`,
`verified_capture(receipts_at_one_instant, store)`, `as_of(...)` and `history(...)`.
`verified_capture` validates complete receipt objects even when called directly
by a forecast consumer. Retain the entire locator, including its dictionary,
source policy and completion metadata. The new format is distinct from legacy
raw CER receipts at the same URL.

The catalogue classifies CA-13 as Tier A/RA with obligation `at:SRC:CA-13` under
the [Open Government Licence – Canada](https://open.canada.ca/en/open-government-licence-canada/).
Reports, observations and revisions carry the publisher, source and licence
links, plus the notice: **Contains information licensed under the Open Government
Licence – Canada. Source: Canada Energy Regulator.** These data receipts do not
assert forecast admission, public-product approval, native ingest completion or
gate qualification.

## Verification

```sh
PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover \
  -s scripts/forecast -p test_cer_runs.py -v
```

The attributed eight-record fixture covers all three regions, all six measures,
current records, utilization above 100% and the publisher's early reference-date
anomaly. `tests/fixtures/cer_runs/provenance.json` records the official URLs,
acquisition time and full upstream hashes; the sample is a parser fixture, not
an earlier-availability receipt. Tests exercise successful CLI capture/read/history,
direct forecast locator verification, all-measure revisions, missingness,
disappearance, immutable evidence, cutoff isolation, dictionary changes,
legacy-format coexistence, deterministic reads and budget refusals.
