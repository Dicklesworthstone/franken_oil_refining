# EPA monthly RIN generation archive

`scripts/forecast/epa_rins.py` captures and reads the official EPA-23 monthly
RIN generation exports. Each edition contains the publisher's historical
production series. The adapter retains the complete CSV and the official page
that linked that edition, then makes both available for verified as-of reads
and revision histories. No API key is required.

The [official monthly production catalogue][catalogue] is the fixed entry
point. An operator may request a named edition or capture the newest listed
edition. The separate `generationbreakout_*.csv` exports contain annual
producer-type totals and are outside this adapter.

## Capture and use the observations

Choose an existing capture ledger and a content store outside the checkout.
Use the same paths for later reads. For example, after setting `BIG_SCRATCH`
to the operator's archive mount:

```sh
EPA_LEDGER="$BIG_SCRATCH/forl-epa-rins/ledger"
EPA_STORE="$BIG_SCRATCH/forl-epa-rins/inputs"

python3 scripts/forecast/epa_rins.py fetch \
  --ledger "$EPA_LEDGER" --store "$EPA_STORE" \
  --cores 1 --mem-gb 1 --wall-min 5

python3 scripts/forecast/epa_rins.py fetch --edition 2026-09 \
  --ledger "$EPA_LEDGER" --store "$EPA_STORE" \
  --cores 1 --mem-gb 1 --wall-min 5
```

Every successful capture prints its completion `utc`, concrete CSV `url`,
`edition`, BLAKE3 digest, byte count, parsed record count and nested `catalogue`
locator. Set `EPA_AS_OF` to a capture's printed UTC instant, or to a later
explicit cutoff, before querying:

```sh
python3 scripts/forecast/epa_rins.py as-of \
  --as-of "$EPA_AS_OF" --period 2026-10 --d-code 4 \
  --ledger "$EPA_LEDGER" --store "$EPA_STORE" \
  --cores 1 --mem-gb 1 --wall-min 5

python3 scripts/forecast/epa_rins.py history \
  --as-of "$EPA_AS_OF" --period 2025-12 --d-code 3 \
  --ledger "$EPA_LEDGER" --store "$EPA_STORE" \
  --cores 1 --mem-gb 1 --wall-min 5
```

Omit `--period` and `--d-code` on `as-of` to read the entire selected edition.
`history` requires a production month; omitting its D-code shows changes for all
published codes in that month. `--edition YYYY-MM` on either read command
explicitly selects that edition's captures, which is useful for inspecting an
older snapshot after a newer one has already been observed.

All commands require positive finite declarations for cores, memory and wall
time. Missing declarations refuse with `919 job_budget_undeclared`. The
adapter uses the existing content store and locked append-only `inputs.jsonl`
capture index; it does not write production data into git.

## Measures and identity

The versioned parser accepts exactly these ordered CSV columns:

```csv
FUEL_CODE,RIN_YEAR,Production Month,RIN_QUANTITY,BATCH_VOLUME
```

| Published field | Normalized field | Meaning |
| --- | --- | --- |
| `FUEL_CODE` | `d_code` | Exact code string `3`, `4`, `5`, `6` or `7` |
| `RIN_YEAR` | `rin_year` | Published four-digit production year |
| `Production Month` | `production_month` | Published month `1` through `12` |
| Year and month together | `period` | Calendar month `YYYY-MM` |
| `RIN_QUANTITY` | `rin_quantity` | Reported generation quantity, unit `RINs` |
| `BATCH_VOLUME` | `batch_volume` | Reported renewable fuel volume, unit `gallons` |

Identity is the D-code, RIN year and production month together. Duplicate
identities refuse. Counts and volumes retain their unsigned integer spellings;
there is no floating-point conversion in the archive. Blank numeric cells
become `null`. A literal zero remains `"0"`. An omitted month or D-code remains
absent, and a requested selection with no records refuses with `506`.

EPA's [generation summary documentation][generation] distinguishes generated
RIN counts from renewable fuel volumes. For example, the October 2026 D4
record reports **757,874,955 RINs** and **466,668,895 gallons**. Those are two
different measures. This adapter does not substitute gallons for RINs, infer
an equivalence factor, label these quantities as net generation, or derive a
credit price or compliance cost. Its observation kind is
`ReportedRinGeneration`.

Sparse series remain sparse. In the checked October 2026 edition, D7's last
published record is January 2026. The absence of later D7 records does not
establish zero generation for those months.

## Availability, edition ordering and revisions

The capture's `FirstFetch` instant is recorded only after both HTTP response
bodies have completed. A later download of a historical edition does not
establish that those exact bytes were available at an older cutoff. Neither
the month embedded in a filename, the upload directory, HTTP modification
metadata nor EPA's general publication schedule supplies a historical
FirstFetch receipt.

The reporting edition must also be a completed calendar month before the
capture's UTC month. A receipt claiming October data was captured during
September or October is refused as an impossible reporting chronology.

Default as-of selection uses the following order:

1. Include only captures completed on or before the requested cutoff.
2. Select the newest publisher edition among those visible captures.
3. Select the latest completed capture within that edition.
4. Verify every tied receipt agrees, rehash both retained objects, check the
   catalogue-to-CSV link, and parse the complete selected snapshot.
5. Apply the caller's production-month and D-code filters.

Consequently, downloading September after October does not rewind the current
series. A row missing from the selected October snapshot is not resurrected
from September. Captures of different editions at the same instant are ordered
by edition before payload tie checks; conflicting captures of the same edition
at the same instant refuse with `505 digest_mismatch`.

`history` follows changes in the effective selected snapshot as completed
captures become visible. It reports `Appeared`, `Revised` and `Disappeared`
records, each with before/after observations and both relevant snapshot
locators. It compares integer quantities numerically, so changing `0` to `00`
does not fabricate an economic revision. Missingness and changes in either
published measure still produce a revision.

Older editions captured after a newer visible edition are verified and listed
under `ignored_older_captures`; their download order does not fabricate a
publisher revision sequence. `--edition` provides an explicit way to inspect
their own captured history. EPA states that [reported data may change after
remedial action and updated or resubmitted reports][public-data], so retained
versions are necessary even for earlier production months.

For example, the September 2026 export reports 115,329,465 D3 RINs for December
2025, while the October export reports 115,840,900. This is a source-observed
revision between two retained payloads. Downloading those files today only
establishes their availability at today's actual capture instants.

## Evidence and source binding

Only the official HTTPS catalogue and its allowlisted monthly CSV paths are
accepted. The parser supports the two currently published EPA path families,
mixed-case month tokens and the observed `_0` filename suffix. The retained
anchor label must name the same edition as the filename. Annual breakout
files, third-party hosts, arbitrary URLs, contradictory labels, changed CSV
columns, invalid month identities and a file that does not reach its named
edition refuse.

The receipt carries the exact source ID, format `epa-rins-csv`, parser
`forl.epa-rins@1`, completion basis, observed-payload marker, source policy and
CSV/catalogue locators. `verified_capture` checks these fields and both
content-addressed objects on every read, including direct forecast callers.
An unavailable, corrupt or incompatible selected capture is an error; it does
not trigger a fallback to an older edition.

The source policy carries the repository catalogue's `SRC:EPA-23`
classification: Tier A, RA, US federal work/public domain under 17 USC 105,
with no API key and no additional listed obligations. It includes EPA
attribution and the [EPA disclaimer/change-monitor URL][terms]. This records
the declared dataset classification; it does not assert that every document
on EPA's website has the same rights.

For F6 integration, a question's stable logical input URL is the catalogue.
Its frozen input receipt retains the actual edition CSV URL and the catalogue
proof. Python callers can use `visible_captures(ledger, cutoff)`,
`select_capture(captures)` and `verified_capture(tied_receipts, store)` to
apply the same selection and verification without implementing another CSV
parser. Added registration fields such as `inputs_as_of` do not strip or
replace the source receipt.

## Validation and limits

`test_epa_rins.py` exercises real source records, exact quantities and volume
units, blank and absent values, source revisions, completion cutoffs, late
old-edition backfills, same-instant edition precedence and conflicts, retained
catalogue proof, corruption, strict source/schema binding, positive CLI
operations and required budgets. The small attributed fixtures contain
unchanged source records reserialized from September and October 2026. Their
provenance distinguishes constructed catalogue test HTML from the complete
live publisher page; the fixtures do not establish historical availability.

This is an operational Python intake and archive path. It does not claim
native Rust ingestion, a forecast quality threshold, completion of a source
qualification gate or a bead closure. Forecast construction and registration
use the separate F6 lifecycle integration.

[catalogue]: https://www.epa.gov/fuels-registration-reporting-and-compliance-help/spreadsheet-rin-generation-and-renewable-fuel
[generation]: https://www.epa.gov/fuels-registration-reporting-and-compliance-help/rins-generated-transactions
[public-data]: https://www.epa.gov/fuels-registration-reporting-and-compliance-help/public-data-renewable-fuel-standard
[terms]: https://www.epa.gov/web-policies-and-procedures/epa-disclaimers
