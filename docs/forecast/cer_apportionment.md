# CER pipeline apportionment archive

`scripts/forecast/cer_apportionment.py` captures Canada Energy Regulator source
`SRC:CA-12` and makes its monthly pipeline nomination constraints available for
verified historical reads. It retains the complete CSV and its data dictionary,
records when both responses finished, and preserves every subsequent capture.
The commands provide observations for Canadian supply and pipeline-constraint
analysis. They do not register a forecast or qualify a public product.

## Capture and read

Run from the repository root. Set `FORL_FORECAST_LEDGER` to the existing ledger,
`FORL_FORECAST_INPUTS` to its content-addressed input store, and `BIG_SCRATCH` to
an operator scratch directory outside git. The adapter uses the same locked
`inputs.jsonl` and BLAKE3 object store as the forecast archive.

```sh
python3 scripts/forecast/cer_apportionment.py fetch \
  --ledger "$FORL_FORECAST_LEDGER" --store "$FORL_FORECAST_INPUTS" \
  --cores 1 --mem-gb 1 --wall-min 5 \
  > "$BIG_SCRATCH/cer-capture.json"

CER_AS_OF=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["utc"])' \
  "$BIG_SCRATCH/cer-capture.json")

python3 scripts/forecast/cer_apportionment.py as-of \
  --ledger "$FORL_FORECAST_LEDGER" --store "$FORL_FORECAST_INPUTS" \
  --as-of "$CER_AS_OF" --period 2026-09 \
  --company 'Trans Mountain Pipeline ULC' --key-point system \
  --cores 1 --mem-gb 1 --wall-min 5

python3 scripts/forecast/cer_apportionment.py history \
  --ledger "$FORL_FORECAST_LEDGER" --store "$FORL_FORECAST_INPUTS" \
  --as-of "$CER_AS_OF" --period 2026-09 \
  --company 'Trans Mountain Pipeline ULC' --key-point system \
  --cores 1 --mem-gb 1 --wall-min 5
```

`fetch` always captures the complete current official file and its dictionary.
It needs no API key and accepts no caller-supplied URL. Repeating the capture
appends another observation time; existing content is verified and reused.
Every command requires finite, positive declarations for cores, memory and wall
time. HTTP reads also have bounded body sizes and a timeout.

`as-of` selects the latest complete capture whose `utc` is at or before the
specified UTC instant. Omit the optional filters to see every reported row in
that snapshot. `history` requires one `--period YYYY-MM` and returns additions,
revisions and disappearances across the captures available by the cutoff.
`--company`, `--pipeline` and `--key-point` are optional exact-string filters.
A selection with no observations refuses rather than returning a manufactured
zero.

## What the values mean

The source's row identity is **month, company, pipeline and key point**. Separate
line segments and locations remain separate observations; this adapter does not
sum them or merge company-level denominators. Names retain their exact publisher
spelling, including trailing CRLF present in some pipeline fields. JSON escapes
those characters. A pipeline filter must match them exactly; company and
key-point filters are often sufficient for a convenient selection.

| Output field | Interpretation |
| --- | --- |
| `period` | Calendar month identified by the source's consistent Date, Month and Year fields. |
| `original_nominations` | The published daily nomination rate, in **1000 m3/d**. |
| `accepted_nominations` | The published daily accepted nomination rate, in **1000 m3/d**. |
| `apportionment_fraction` | The published decimal fraction of one: **`"0.19"` means 19%**, and `"0.0"` means a reported zero. |
| `latitude`, `longitude` | Published coordinates, or `null` when absent, including system-level rows. |
| `source_policy` | Source identity, publisher, licence, licence link and attribution obligation. |

Numeric values remain strings with the publisher's decimal spelling. Blank
numeric cells become `null`. Negative nomination rates, non-finite numbers and
apportionment outside `[0,1]` refuse as unsupported data. A missing accepted
nomination is never derived from the original rate and the apportionment value;
a missing apportionment is never inferred from equal original and accepted
rates. Committed and uncommitted nominations can have different treatment.
Neither nominal rate is a monthly volume, an observed pipeline throughput, a
refinery receipt or an individual shipper allocation.

The fixed fractional encoding is supported by a direct publisher cross-check:
the official CSV gives Trans Mountain's January–March 2018 values as `0.35`,
`0.32` and `0.32`, while CER's [apportionment explanation](https://www.cer-rec.gc.ca/en/data-analysis/energy-markets/market-snapshots/2018/market-snapshot-what-is-pipeline-apportionment.html)
reports those same months as 35%, 32% and 32%. The parser does not guess scale
from the range of values in an individual response.

## Availability and revisions

The live file contains historical observation months. A capture made today is
an `ObservedPayload` available on a **FirstFetch** basis after both complete
response bodies have arrived. Its old rows do not establish that those values
were available in an earlier year. A cutoff before the archive's first capture
refuses `510 vintage_not_observed`; it never backdates a current download using
the row date or an HTTP Last-Modified header.

Each receipt binds the CSV and dictionary by BLAKE3 and byte count. Both objects
are reverified when reading a selected snapshot and every snapshot traversed by
`history`. A corrupted latest eligible capture causes refusal rather than a
silent fallback to older data. Captures after the requested cutoff are not
used. Conflicting payloads at the same completion instant also refuse.

History compares each exact row identity between complete snapshots:

- `Appeared`: the row first becomes visible to this archive.
- `Revised`: a nomination, apportionment or coordinate changes, including a
  transition to or from missing data.
- `Disappeared`: a previously present row is absent from the next complete
  snapshot.

Equivalent numeric spellings, such as `0.19` and `0.1900`, do not create a value
revision, although both captured files remain retained. Each history entry
includes the before and after observations, current capture evidence, previous
capture evidence, the dictionary locator and attribution. The first appearance
is the first observation by this archive, not a claim about the publisher's
original release date. Missing calendar months are not filled.

## Source and parser version

The source catalogue's `SRC:CA-12` row identifies the following fixed resources:

- [Official apportionment CSV](https://www.cer-rec.gc.ca/open/energy/throughput-capacity/apportionment.csv).
- [Official data dictionary](https://www.cer-rec.gc.ca/open/energy/throughput-capacity/oil-pipeline-apportionment-data-dictionary.csv).
- [Government of Canada dataset record](https://open.canada.ca/data/en/dataset/dc343c43-a592-4a27-8ee7-c77df56afb34).

Parser `forl.cer-apportionment@1` pins the dictionary's exact 924 bytes to
`blake3:4bf14d4064a7e9e0850d1e0dbec60be737c6b2fc761a43959f32200c4e571edd`.
A changed dictionary requires review and a new parser version. The parser also
checks the exact CSV columns, unique complete row identities, consistent month
fields and the source's numeric encoding. It cannot silently accept a different
unit or descriptor merely because familiar column names remain present.

The source is Tier A with redistribution class RA and obligation
`at:SRC:CA-12`, under the [Open Government Licence – Canada](https://open.canada.ca/en/open-government-licence-canada/).
Reports, individual observations and revision entries carry the publisher and
notice: **Contains information licensed under the Open Government Licence –
Canada. Source: Canada Energy Regulator.** This source attribution does not
assert forecast admission, publication guard approval or gate qualification.

| Refusal | Meaning |
| --- | --- |
| `902 input_schema_unsupported` | Changed dictionary/schema, malformed values, ambiguous row identity or invalid selectors. |
| `506 input_missing_or_unreadable` | Failed/incomplete HTTP response, missing archived bytes or no matching observations. |
| `505 digest_mismatch` | Changed retained bytes, conflicting simultaneous captures or inconsistent receipt evidence. |
| `510 lookahead_violation` | No observed capture by the cutoff, or a receipt that lacks FirstFetch completion evidence. |
| `919 job_budget_undeclared` | Missing, non-finite or non-positive budget declarations. |

## Verification

```sh
PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover \
  -s scripts/forecast -p test_cer_apportionment.py -v
```

The suite uses eight unchanged records from the official CSV, including missing
original/accepted nominations, missing apportionment, reported zeros, absent
coordinates and publisher names containing CRLF. The small sample is a parser
fixture, not a historical availability receipt; its source URLs, acquisition
time, full upstream payload digest and attribution are in
`tests/fixtures/cer_apportionment/provenance.json`. The suite also covers actual
CAS retention and corruption, completion-time cutoffs, revisions, disappearance,
dictionary changes, exact identity, deterministic reads, successful CLI reads
and history, and budget refusals. These Python checks do not close the broader
native ingest bead or assert a gate result.
