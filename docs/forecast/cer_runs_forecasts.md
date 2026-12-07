# Native CER inputs for public F3 forecasts

The native CA-13 adapter feeds regional refinery utilization into the existing
WK0 forecast workflow. Capture, recurring-round creation, build, registration,
replay and first-observed scoring retain the same CSV and data-dictionary
evidence. The source parser is shared with the
[CER runs reader](cer_runs.md).

The measure is the publisher's **Percent Of Capacity**, in literal percent.
Published values above 100% remain valid. Regional crude-run rates, published
four-week averages and year-to-date averages remain separate source measures;
they are not substituted for utilization.

## Define a new native question

Use a fresh question identifier when adopting the native representation.
An existing frozen question or signed registration cannot be rewritten.

Keep the ordinary F3 question fields: target Tuesday, Wednesday-to-Tuesday
reporting horizon, declared release deadline, cutoff provenance, observable,
support, rounding, and the preregistered Persistence companion. Set these native
identity fields exactly:

| Field | Required value |
|---|---|
| family | F3 |
| source_id | SRC:CA-13 |
| input_format | cer-runs-csv |
| unit | % |
| aggregation | weekly |
| cer_region | Ontario, Quebec & Eastern Canada, or Western Canada |
| region | Exactly the same value as cer_region |
| series | CER crude-runs-weekly.csv; Region=Ontario; Percent Of Capacity, replacing Ontario with the exact selected region |
| input_urls | A one-element array containing https://www.cer-rec.gc.ca/open/imports-exports/crude-runs-weekly.csv |

The source CSV's Unit column describes its rate measures in thousand cubic
metres per day. The native F3 selector chooses the separate percent-of-capacity
measure and requires the % question unit. Existing legacy questions whose unit
is percent continue through their original representation unchanged.

For the WK0 fetch command, the question document's top-level inputs array is:

~~~json
[
  {
    "source_id": "SRC:CA-13",
    "url": "https://www.cer-rec.gc.ca/open/imports-exports/crude-runs-weekly.csv",
    "format": "cer-runs-csv"
  }
]
~~~

The adapter obtains the official data dictionary as part of that capture.
Do not add a second model input for the dictionary: its exact locator is carried
inside the CSV capture receipt.

## Capture and build

Set FORL_LEDGER and FORL_FORECAST_INPUTS to the intended ledger and archive
directories. These commands use a new native-template.json containing the
question definitions and top-level inputs described above:

~~~sh
python3 scripts/forecast/wk0_registrations.py fetch \
  --ledger "$FORL_LEDGER" --store "$FORL_FORECAST_INPUTS" \
  --questions native-template.json --cores 1 --mem-gb 1 --wall-min 5

python3 scripts/forecast/wk0_registrations.py terms \
  --ledger "$FORL_LEDGER" --store "$FORL_FORECAST_INPUTS" \
  --cores 1 --mem-gb 1 --wall-min 5

python3 scripts/forecast/wk0_registrations.py build \
  --ledger "$FORL_LEDGER" --store "$FORL_FORECAST_INPUTS" \
  --questions native-template.json --cores 1 --mem-gb 1 --wall-min 5
~~~

The CSV and dictionary must both finish downloading before their capture is
available. With no explicit input cutoff, the first native build selects the
latest completed native capture visible now and records its completion instant
as inputs_as_of. An explicit --inputs-as-of selects the latest completed native
capture at or before that instant. Future cutoffs refuse.

The model receives a complete numeric Tuesday series for the selected region.
Missing utilization cells or missing reporting weeks refuse the model build;
neither becomes zero or an interpolated observation. The existing model-history
requirements still apply, including sufficient historical forecast errors and
the seasonal reference weeks.

The build retains the complete source receipt: CSV digest and length, completion
time, parser version, FirstFetch availability, ObservedPayload classification,
data-dictionary locator, row count and attribution. Registration and replay
recheck both retained objects and the capture selection. A later capture does
not replace the information set of an already built or frozen question.

## Freeze successive rounds

The [recurring-round workflow](recurring_rounds.md) accepts native F3 templates.
Supply an explicit release schedule covering the entire template cohort and set
inputs_as_of to the desired completed-capture cutoff. Target weeks must advance
on the CER Tuesday grid.

~~~sh
python3 scripts/forecast/wk0_rounds.py describe \
  --template native-template.json --cores 1 --mem-gb 1 --wall-min 5

python3 scripts/forecast/wk0_rounds.py freeze \
  --template native-template.json --schedule native-schedule.json \
  --ledger "$FORL_LEDGER" --store "$FORL_FORECAST_INPUTS" \
  --cores 1 --mem-gb 1 --wall-min 5
~~~

The freeze result names the retained question document and gives the normal
terms, build and register commands for that document. Its generated question
keeps the explicit input cutoff, exact native measure and region, and the
preregistered scoring policy. An exact retry reuses the original round identity
and actual creation time.

Before each new native registration is appended, the registration lock protects
a fresh source and dictionary check. The same check sees any already captured
target outcome; an outcome already observed before registration cannot be
ignored merely because the model used an older input cutoff.

## Replay and score observed outcomes

Use the retained question-document path returned by freeze as FORL_QUESTIONS:

~~~sh
python3 scripts/forecast/wk0_registrations.py replay \
  --ledger "$FORL_LEDGER" --store "$FORL_FORECAST_INPUTS" \
  --questions "$FORL_QUESTIONS" --cores 1 --mem-gb 1 --wall-min 5

python3 scripts/forecast/wk0_registrations.py score-observed \
  --ledger "$FORL_LEDGER" --store "$FORL_FORECAST_INPUTS" \
  --questions "$FORL_QUESTIONS" --registration "$FORL_REGISTRATION" \
  --cores 1 --mem-gb 1 --wall-min 5
~~~

Normal timestamp, commit-index and admission requirements still apply before a
registration is scored.

First-observed scoring selects the earliest completed native capture containing
a numeric target observation. A missing target stays unresolved until a numeric
observation appears. Unrelated missing historical cells do not prevent an
otherwise valid target from being read. Later revisions do not replace that
first observed outcome.

The score result retains the complete outcome capture and dictionary evidence.
Its outcome_basis is FirstObserved and its official_resolution remains
PendingFirstReleaseEvidence. A rolling file's first local capture establishes
when this system observed its bytes; it does not establish the publisher's
official first-release vintage. The feature makes no calibration or plant
qualification claim.

## Legacy coexistence and integrity

Legacy and native receipts may coexist at the same official CER URL. Each
question selects captures matching its frozen representation. A legacy capture
without a pinned dictionary does not become native evidence, and a later native
capture does not silently replace a legacy question's source binding.

Keep the old raw capture path available when continuing to resolve legacy
questions. Existing signed registrations and their original bytes remain
replayable.

A changed dictionary or parser, conflicting captures at one completion instant,
altered archive bytes, incorrect region or measure, or a cutoff differing from
the frozen round refuses the affected operation. Native adoption requires new
question identifiers rather than edits to earlier registrations.
