# RC-05: the releases that resolve forecast round 1

State on 2026-12-23: 11 of 14 questions captured, 3 pending, none missing. The bead stays open for the three.

## Captured

| Release | Captured | Object | What it supports |
|---|---|---|---|
| WPSR of 2026-12-16, week ending 2026-12-11 | 2026-12-22T12:31:13Z | bundle `af698672…` in `forecasts/wk0/wpsr_releases.jsonl` | All 11 F1 and F2 questions. A late capture, `PublisherReleaseWindow`; no first sight is claimed |
| CER weekly crude runs | 2026-12-22T12:25:33Z | `4faef29e…` in `forecasts/wk0/inputs.jsonl` | The latest week in it is 2026-11-17, so it does not yet answer the three F3 questions |
| WPSR of 2026-12-23, week ending 2026-12-18 | 2026-12-23T17:03:53Z | bundle `0f5e82ce…` in `forecasts/wk0/wpsr_releases.jsonl` | No question of round 1. It is the newest edition for the next weekly round (RC-07) |
| CER weekly crude runs, fetched again | 2026-12-23T17:03:51Z | `4faef29e…`, the same bytes as the day before | Still nothing after 2026-11-17 |

`captures.json` is the machine-readable result and `watchdog.json` the watchdog's report. The watchdog lists the WPSR
tables as `Recovered`: they arrived in this archive after their deadline.

## Still open

The three F3 questions need the CER week ending 2026-12-15, captured before 2027-01-04T05:00Z. The regulator overwrites
the file and publishes no schedule for it, so it has to be fetched again after each update.

## What did not work, and what was done about it

- **EIA's terms check could not be made.** `wk0_registrations.py terms` recorded the Canadian terms page (text unchanged
  since 2026-11-30). `www.eia.gov` then answered HTTP 403 to the project's client. No check of EIA's terms page is recorded
  for this capture. The last recorded one is of 2026-11-30.
- **The dated-page route could not be used** for the same reason. The edition was captured from EIA's release host
  instead; `docs/forecast/wpsr_release_host.md` describes the route and its limits. The client name was not changed.
- **No independent copy of the values was found.** The Internet Archive holds EIA's weekly page as of
  2026-12-16T16:07:37Z (stored as `c08c3a98…`). That copy lists the new file names, but the page fills in its dates and
  figures by script, so it corroborates the change of format and not the values.
- The tables of that edition were also stored as loose files (`psw00.csv`, `psw01.2.csv`, `psw02.2.xlsx`, `table0.pdf`).
  They are extra copies and are not indexed.
