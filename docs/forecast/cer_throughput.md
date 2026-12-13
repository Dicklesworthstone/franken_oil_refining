# CER pipeline throughput, capacity and reported utilization

`scripts/forecast/cer_throughput.py` captures and replays the Canada Energy
Regulator's monthly pipeline observations for `SRC:CA-11`. It provides an
operational reader for Mainline, Keystone, Trans Mountain and Line 9, immutable
revision histories, and a utilization report for supported complete product
groups at one reporting point.

The source is the CER's [Pipeline Throughput and Capacity Data (Guide BB)](https://open.canada.ca/data/en/dataset/dc343c43-a592-4a27-8ee7-c77df56afb34).
All five rate measures retain the publisher's unit, **1000 m3/d** (thousand cubic
metres per day). These are rates, not monthly totals. Pipeline observations do
not establish refinery receipts or the availability of physical spare capacity.
This Python adapter makes no native qualification, forecast gate or bead
completion claim.

## Capture and replay

`b3sum` must be on `PATH`. Keep the receipt ledger and content store outside the
repository. Each command requires positive, finite CPU, memory and wall-time
budget declarations.

```sh
python3 scripts/forecast/cer_throughput.py fetch \
  --pipeline mainline \
  --ledger /tmp/forl-cer-ledger --store /tmp/forl-cer-inputs \
  --cores 1 --mem-gb 1 --wall-min 5
```

Use `keystone`, `trans-mountain` or `line9` to capture another complete dataset.
`fetch` downloads the pinned dictionary and the selected fixed official CSV,
checks the entire snapshot, retains both byte streams by BLAKE3, and appends a
receipt only after successful validation. It does not accept arbitrary URLs or
observation filters.

Copy the returned `utc` into the read cutoff:

```sh
python3 scripts/forecast/cer_throughput.py as-of \
  --pipeline mainline --as-of 2026-12-08T01:53:06.479526Z \
  --period 2026-09 --key-point ex-Gretna \
  --ledger /tmp/forl-cer-ledger --store /tmp/forl-cer-inputs \
  --cores 1 --mem-gb 1 --wall-min 5

python3 scripts/forecast/cer_throughput.py history \
  --pipeline mainline --as-of 2026-12-08T01:53:06.479526Z \
  --period 2026-09 --key-point ex-Gretna \
  --ledger /tmp/forl-cer-ledger --store /tmp/forl-cer-inputs \
  --cores 1 --mem-gb 1 --wall-min 5
```

The example timestamp refers to the development smoke capture; use a timestamp
from your own ledger. `as-of` selects the most recently completed whole snapshot
visible at the cutoff for that pipeline. Both the CSV and dictionary are
rehashed on every selected read. Conflicting captures at the same instant,
incorrect row counts, changed source identity and corrupted bytes refuse.

Availability is **FirstFetch at response completion**, after both downloads.
Fetching a current CSV containing older months does not create an archive that
was available in those older months. A reporting month must have ended before
the capture month. The reporting date and the capture timestamp remain separate.

`history` compares the requested month across verified visible captures and
returns `Appeared`, `Revised` and `Disappeared` records with before/after values,
the relevant CSV locators and dictionary evidence. Numeric-equivalent spellings
such as `45.0` and `45.00` are not numerical revisions. A row absent from the
latest snapshot remains absent; an older value is not silently restored.

The optional exact-string filters are `--company`, `--key-point`, `--product`,
`--trade-type` and `--direction`. Months use `YYYY-MM`. No missing month, row or
cell is filled with zero. A blank numeric cell becomes `null`, while explicit
zero remains its original string. `published_measures` distinguishes a missing
cell from a measure whose column is absent in that dataset.

## Publisher schema and identity

The full identity is month, company, pipeline, key point, direction, trade type
and product. Separate points or segments are never combined into a pipeline
total. Repeated product names with different trade types remain distinct.
Trade labels are opaque publisher categories: an `import` label does not turn
the published throughput into a negative value.

The common 15-column schema contains dates and identity, coordinates, throughput,
nameplate capacity, available capacity and reason for variance. Keystone and
Trans Mountain additionally publish committed and uncommitted volume columns,
making 17 columns. All five measures remain separate source decimal strings.
Coordinates and system-level blank coordinates are retained. The normalized
pipeline name removes surrounding whitespace, while `pipeline_raw` retains the
publisher's exact spelling, including the current trailing CRLF characters.
UTF-8 byte-order marks are supported.

The parser `forl.cer-throughput@1` binds the exact ordered schema for each file
and dictionary digest
`blake3:68810277648b2d6cf58869285f0c758a3c3f81fbf719aa51b7dc0b5274330fc8`.
Changed columns or dictionary bytes require a reviewed parser version. Negative
rates, nonfinite numbers, duplicate identities, invalid coordinates and
inconsistent Date/Month/Year fields refuse. The dictionary's prose about the
introduction of committed volumes is not used to erase values actually present
in the published CSV.

The catalogue describes a **Trans Mountain product classification change in
May 2024**, with a separate archived resource for older definitions. This
adapter reads the current official file as published. It preserves the rows
and exact product strings on both sides of May 2024 and does not merge the
archived resource, rename historical categories or assert a continuous product
definition across that change.

## Reported utilization at compatible points

```sh
python3 scripts/forecast/cer_throughput.py utilization \
  --pipeline mainline --as-of 2026-12-08T01:53:06.479526Z \
  --period 2026-09 --key-point ex-Gretna \
  --ledger /tmp/forl-cer-ledger --store /tmp/forl-cer-inputs \
  --cores 1 --mem-gb 1 --wall-min 5
```

The CER defines utilization as throughput divided by available capacity **at the
same point** in the [2026 crude pipeline report, footnote 47](https://www.cer-rec.gc.ca/en/data-analysis/facilities-we-regulate/canadas-pipeline-system/2026/crude-oil/index.html).
The versioned `forl.cer.point-products@1` consumer supports these explicit
published partitions, after grouping by month, company, pipeline and key point:

| Dataset and point | Required complete direction / trade / product slots |
| --- | --- |
| Mainline, ex-Gretna | east / export / domestic light / ngl; east / import / foreign light; east / intracanada / domestic light / ngl; east / intracanada / export / domestic heavy |
| Mainline, Into-Sarnia | east / import / foreign light; east / intracanada / export / domestic heavy; east / intracanada / export / domestic light / ngl |
| Keystone, International boundary at or near Haskett, Manitoba | south / export / domestic heavy; south / export / domestic light |
| Line 9, system | east / intracanada / aggregate of heavy, medium, light crude petroleum |

The slash-containing trade and product names in this table are exact publisher
strings; the JSON `expected_partition` arrays expose the three fields separately.
All required product flows and available capacities must be numeric, coordinates
must match, and repeated capacities must agree. Capacity is then counted once.
Nameplate capacity is preserved but is not a substitute for missing available
capacity. An absent or extra product slot makes the ratio unavailable. Older or
different product partitions can therefore remain unavailable even when some
flows and capacities are present.

Keystone also publishes a `total` row with blank direction and trade type,
committed and uncommitted service volumes, and no throughput. That row remains
in `components`, contributes no additional physical flow, and its available
capacity must agree with the product rows. A numeric throughput appearing in
that auxiliary row makes the group ambiguous and unavailable.

Trans Mountain currently provides throughput at Burnaby, Sumas and Westridge
without capacities at those points, and system capacity without system
throughput. The report preserves every observation and returns explicit
`MissingAvailableCapacity` or `MissingThroughputAtCapacityPoint` results. It
does not combine the outlets into an inferred system flow. Unsupported groups,
missing product flow, conflicting capacities or coordinates, and zero capacity
also have explicit unavailable reasons, without a guessed ratio.

Supported calculations use exact rational arithmetic from source decimal
spellings. `throughput`, `available_capacity`, `utilization_fraction` and
`reported_capacity_difference` are exact rational strings; the difference is
available capacity minus throughput in `1000 m3/d`. `utilization_percent` is a
six-decimal, half-even display. Values above 100% and negative reported
differences remain valid results. As the CER's [flow and capacity explanation](https://www.cer-rec.gc.ca/en/data-analysis/facilities-we-regulate/look-pipeline-flow-capacity/crude-oil-liquids-pipeline-flow-capacity.html)
and report explain, reported utilization does not prove how much additional
crude can physically move. Every result carries
`physical_spare_capacity_asserted: false`.

## Fixed official resources and attribution

The source CSVs are the official [Mainline](https://www.cer-rec.gc.ca/open/energy/throughput-capacity/enbridge-mainline-throughput-and-capacity.csv),
[Keystone](https://www.cer-rec.gc.ca/open/energy/throughput-capacity/keystone-throughput-and-capacity.csv),
[Trans Mountain](https://www.cer-rec.gc.ca/open/energy/throughput-capacity/trans-mountain-throughput-and-capacity.csv)
and [Line 9](https://www.cer-rec.gc.ca/open/energy/throughput-capacity/enbridge-line9-throughput-and-capacity.csv)
files, together with their [shared dictionary](https://www.cer-rec.gc.ca/open/energy/throughput-capacity/oil-pipeline-data-dictionary.csv).
The registry classifies `SRC:CA-11` as Tier A / RA with attribution obligation
`at:SRC:CA-11`. Receipts, observations, revisions and derived reports retain the
publisher, dataset, source URL, licence URL and notice:

> Contains information licensed under the Open Government Licence – Canada.

The [Open Government Licence – Canada](https://open.canada.ca/en/open-government-licence-canada/)
applies. Small attributed fixtures retain unchanged selected source cells and
the exact dictionary; `tests/fixtures/cer_throughput/provenance.json` records the
full original downloads' URLs, completion timestamps, byte lengths and BLAKE3
digests. Fixture dates do not establish historical availability.

## Verification

```sh
PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover \
  -s scripts/forecast -p test_cer_throughput.py -v
```

The suite covers actual source schemas and raw spellings, missing versus zero,
completion cutoffs, immutable revisions and disappearance, dictionary and CSV
corruption, conflicting receipts, source drift, complete product partitions,
repeated capacities, Keystone service totals, unsupported Trans Mountain
ratios, exact arithmetic, above-100% utilization, and positive CLI workflows.
