# Monitor expected WPSR releases against the retained archive

`scripts/forecast/wpsr_watchdog.py` answers a practical question: **which declared
WPSR inputs should be available by this instant, and which forecast questions are
still waiting for them?** It verifies the actual archive, distinguishes partial
table arrivals, and reconstructs overdue and recovery intervals. It performs no
network requests and writes no files.

This is a bounded operational Python slice of BD-316 (§49.4 and §49.8). It does
not complete the Rust `IngestSchedule`, all-source calendars, durable consumer
wakes, `KnowledgeState` mutations, Gone-source adjudication, or the
G-DATA-CADENCE-01 qualification gate. A report always carries
`qualification_asserted: false`.

## Supply the expected releases explicitly

The monitor deliberately does not guess holiday changes from a Wednesday rule.
Supply a JSON schedule whose dates you have checked against the publisher's
[WPSR schedule](https://www.eia.gov/petroleum/supply/weekly/schedule.php). Every
release must include its own grace interval, in nonnegative whole seconds.
There is no default grace.

The following is an **illustrative input format**, not a verified publisher
schedule or recommended grace policy:

```json
{
  "schema": "forl.wpsr.watch-schedule.v1",
  "source_id": "SRC:EIA-03",
  "calendar": {
    "id": "reviewed-wpsr-window",
    "source_url": "https://www.eia.gov/petroleum/supply/weekly/schedule.php"
  },
  "releases": [
    {
      "target_week": "2030-01-04",
      "expected_utc": "2030-01-09T15:30:00Z",
      "grace_seconds": 3600,
      "tables": [2, 4, 5, 6],
      "consumers": ["wk0.forecasts", "refinery.data"]
    }
  ]
}
```

`target_week` is the Friday reporting week. `expected_utc` is the explicit UTC
instant for that particular release, with whole-second precision. It must fall
on an Eastern calendar day after the reporting week. The monitor imposes no
particular release weekday. `calendar.id` is a local identifier for the supplied
declaration; it does not assert admission to the Rust calendar registry.

Tables `2`, `4`, `5`, and `6` cover utilization, commercial crude stocks,
motor-gasoline stocks, and distillate stocks respectively. Select exactly the
tables each scheduled consumer needs. `consumers` is an explicit list of local
consumer identifiers; an empty list is allowed.

The report binds the exact schedule bytes with BLAKE3 and labels their basis
`OperatorDeclaredPublisherSchedule`. The source URL is a citation for the
operator's declaration; the script does not fetch it or claim that the supplied
dates have been independently checked. Unknown fields, duplicate weeks,
duplicate tables or consumers, missing grace, negative grace, and unsupported
table numbers refuse with 902.

## Read operational readiness

Use the same ledger and content-addressed store used by
`wpsr_releases.py` or `wpsr_backfill.py`:

```sh
python3 scripts/forecast/wpsr_watchdog.py \
  --schedule "$FORL_WPSR_SCHEDULE" \
  --ledger forecasts/wk0 --store "$FORL_FORECAST_INPUTS" \
  --questions forecasts/wk0/questions.json \
  --as-of 2030-01-09T17:00:00Z --mode RecordedBySystem \
  --cores 1 --mem-gb 1 --wall-min 5
```

Replace the illustrative cutoff with the actual UTC instant you want to inspect.
A future cutoff refuses 510. All three positive resource-budget flags are
required. Schedule and question files are limited to 4 MiB, schedules to 10,000
releases, active question documents to 10,000 questions, and archive snapshots
to 10,000 capture entries. The command is one finite read, not a background
poller or an installed automation.

`RecordedBySystem` is the useful operational mode: a table arrives when a
verified capture containing that table completed. For each declared table the
report provides:

- The status at the cutoff and the exact expected/deadline instants.
- The earliest qualifying bundle, its release identity, capture completion, and
  publisher availability interval.
- A current overdue interval or a closed interval with its recovery bounds.
- The matching question ids from the supplied question document.

The earliest qualifying capture is retained even if a later capture is more
complete. A later full capture cannot make an already delivered table look
late. Conversely, a table-2-only capture does not deliver stock observations.
In that case utilization questions can be current while stock questions remain
overdue. Recovery clears only the questions whose own table has arrived.

| Status | Meaning |
|---|---|
| `NotYetDue` | No visible required arrival and the expected instant has not been reached. |
| `AwaitingRelease` | No visible required arrival, but the declared grace interval has not expired. |
| `Overdue` | The required table has no visible verified arrival after its deadline. |
| `OnTime` | The arrival was established no later than the inclusive deadline. |
| `Recovered` | The table is now available, and its arrival bounds are strictly after the deadline. |
| `AvailabilityUncertain` | Publisher-day bounds overlap the cutoff after the deadline; an exact readiness/timeliness judgment is unavailable. |
| `ObservedTimingUncertain` | The table is available, but its publisher-day bounds straddle the deadline. |

At `expected_utc + grace_seconds` a missing release is still within grace. A
successful capture completed exactly then is on time. An overdue interval
starts **strictly after** that instant. With exact capture timing, it ends just
before the successful arrival. In public mode, the recovery remains an interval
when the source only establishes day-level availability.

`release_evidence: NotObserved` means that no verified arrival is visible under
the selected mode. **It does not prove the publisher never released the data.**
The archive may simply not have captured it. Similarly, a late archive capture
does not by itself establish a late publisher release. `publisher_timing` is
reported separately and may be `Unknown` or `Indeterminate`.

The top-level `monitored_health` is scoped to the supplied releases and tables:
`Delayed` if a required table is overdue, `Unknown` when evidence is insufficient,
and `Active` when available evidence supports current readiness and no overdue
item remains. It is a report, not a mutation of the source catalogue.

## Historical publisher availability

For a historical analysis, select `--mode PubliclyAvailableAtTime`. This uses
the existing `wpsr_releases.py` contract: a dated original edition establishes
the whole Eastern release-day interval. A capture retained later can support
that publisher history, while `RecordedBySystem` would keep it unavailable
until the actual capture completion.

The scheduled publication time is never substituted for the release's evidence
interval. For example, a declared 10:30 a.m. release with a one-hour grace and an
archive giving only the release date cannot prove either that the edition met
that deadline or that it missed it. During that release day the monitor reports
`AvailabilityUncertain` once the deadline passes; after the upper availability
bound it reports `ObservedTimingUncertain`. Neither status fabricates an exact
publisher timestamp or a known stale interval.

A declaration with a deadline after the entire observed release interval can
establish `OnTime`. An edition whose earliest availability is already after
the deadline can establish a bounded late recovery. The report keeps the
minimum and maximum delay separately, in exact decimal seconds.

Historical reports use currently retained evidence. The `archive_frontier`
binds the complete current source-index snapshot, and all its raw objects are
verified before any status is returned. Known conflicting editions invalidate
first-release identity even when the query cutoff precedes the later capture,
matching the existing archive query contract. This is not a claim about what
the operator knew of archive corruption or conflicting evidence at that earlier
instant.

## Question and consumer coverage

`--questions` is optional. When supplied, the monitor reads that exact document
and checks its definitions against any retained frozen question documents. It
does not rewrite, freeze, or register questions.

Only the supplied document contributes question ids. `question_coverage`
reports its digest, matched ids, and an explicit reason for each uncovered
question: another source, an unscheduled reporting week, an unsupported series,
or a table outside the declared monitoring scope. Without `--questions`, the
scope is `NotSupplied`, not an assertion of complete question coverage.

`stale_questions` lists only currently overdue mapped questions.
`uncertain_questions` lists those waiting on unresolved public availability
bounds. Consumer rows aggregate the overdue/uncertain reporting weeks of their
explicit schedule entries. No wake or message is sent.

To collect missing editions, use the existing bounded archive capture commands
and rerun the readout. A re-fetch of an old reporting week cannot satisfy a new
scheduled reporting week. Unchanged numerical values are accepted when the new
edition independently identifies the new week. A changed digest alone is never
an arrival signal. Missing or damaged retained bytes refuse 506 or 505; they are
not converted into an ordinary overdue result. Ambiguous release identities or
conflicting publisher payloads keep the existing 510 `release_ambiguous` refusal.

## Development verification

`scripts/forecast/test_wpsr_watchdog.py` exercises grace boundaries, holiday
declarations, first-capture preservation, partial recovery, old republication,
publisher-day uncertainty, known conflicts, archive tampering, frozen question
definitions, uncovered question reporting, deterministic rereads, and no input
mutation. The fixtures replace transport and the current clock; archive
parsing, hashing, persisted objects, and re-verification use the real code.

Run on an authorized verification host under the repository's execution policy:

```sh
python3 -m unittest discover -s scripts/forecast -p 'test_wpsr_watchdog.py' -v
```

This document describes regression coverage; it is not a test receipt or a claim
that the BD-316 gate has passed.
