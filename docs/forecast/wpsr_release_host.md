# Capture the current WPSR edition from EIA's release host

`scripts/forecast/wpsr_release_host.py` captures the edition of the Weekly Petroleum Status Report that EIA is serving
now. It is the third capture route, beside `wpsr_releases.py` (one dated archive page) and `wpsr_backfill.py` (many dated
archive pages).

## Why it exists

Two things changed in December 2026:

- **EIA replaced its tables on 2026-12-09.** The old files such as `table2.csv` are gone. The new consolidated files are
  named `psw00.csv`, `psw02.2.csv` and so on, and `wpsr_legacy.zip` holds the same edition in the old layout.
- **`www.eia.gov` refuses this project's client.** Since at least 2026-12-22 it answers HTTP 403 to the client name that
  the repository's tools send. The dated archive pages, the series history pages and the reuse-terms page are all there,
  so the older two routes cannot fetch at present. `robots.txt` also disallows paths that end in `archive/`.

The refusal is reported, not worked around: the tools keep their client name. EIA's release host, `ir.eia.gov`, accepts
that client.

## Capture

```sh
python3 scripts/forecast/wpsr_release_host.py fetch \
  --ledger forecasts/wk0 --store "$FORL_FORECAST_INPUTS" \
  --cores 1 --mem-gb 1 --wall-min 5
```

The host answers each request with a link that EIA signs for one interval. The interval opens at the release instant and
closes shortly before the next release. The edition of 2026-12-16, for example, could be fetched from 15:30 UTC that day
until 14:20 UTC on 2026-12-23. **An edition that is not captured inside its interval cannot be captured by this route
later.**

## What must agree

Nothing is indexed unless all of this holds:

- Both files (`psw02.2.csv` and `wpsr_legacy.zip`) carry the same interval, and the capture finished inside it.
- The interval opens on the Eastern date that every row gives as its release date.
- Neither file was modified after the interval opened.
- The edition covers one reporting week that ends on a Friday before the release.
- The old-layout tables 2, 4, 5 and 6 give the same 20 PADD values as the consolidated file.

## What it proves

The provenance is `PublisherReleaseWindow`. The interval and the modification time are the publisher's own statements,
kept as evidence. They are not cryptographic proof of first publication. Public availability stays bounded by the whole
Eastern release day, as in the other routes, and `captured_utc` says when this archive received the bytes. A report that
draws on both kinds of edition names both provenances. No qualification is asserted.

EIA's link carries a signature. It is not stored; only the decoded interval is.

## The history in it

`wpsr_legacy.zip` also holds EIA's weekly history workbook. `scripts/forecast/wpsr_history_workbook.py` reads the twenty
PADD series from the archived bytes, stocks from January 1990 and utilization from June 2010, without a key and without a
request. It refuses a workbook whose sheet, heading, unit or region is not the expected one, a week that is missing, and a
history that does not end in the edition's week. [The standing weekly round](standing_round.md) forecasts from it.

## Checks

```sh
bash scripts/e2e/rc_05_round1_capture.sh --verify-only
```

This re-hashes the stored round-1 releases, runs the [release watchdog](release_watchdog.md) and runs the test suites. It
makes no request. Without the flag it first captures what EIA and the Canada Energy Regulator serve at that moment.
