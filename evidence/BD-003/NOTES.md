# BD-003 evidence: STB EP 724 (`SRC:FED-25`), snapshot WK0-10

Captured on 2026-11-30 (UTC) by `scripts/e2e/bd_003_ep724.sh`, with a declared budget of 4 cores, 2 GB and 180 minutes.

## Result

- **Status: `Partial`.** The page offers 6,536 files. 6,516 were captured (1,431,302,095 bytes) and every one
  re-hashes to its manifest BLAKE3. The other 20 return HTTP 404 at the publisher. A second, independent client (curl)
  confirmed each 404 on the same day. They are dead links on STB's own page, so the row is never relabelled complete
  (plan §70.13).
- **The consolidated "All Class I" workbook is captured:** `EP724 Consolidated Data through 2026-11-18.xlsx`, 7,852,848
  bytes, `Last-Modified: Thu, 19 Nov 2026 13:46:35 GMT`. The page states that this spreadsheet "will be discontinued"
  after December 31, 2026.
- Manifest digest `blake3:6f775c38328c7f380bc30100ddf57c4a7ae1cb8ad5bfab95f213bc1d4fa20597` (`manifest.blake3`).
  The row is in `registries/archive_snapshots.toml`, the per-object receipts are in `capture.jsonl`, and the check
  output is in `check_output.json`.
- The intake is `file:///Users/Shared/forl-archive/intake` (content-addressed, objects read-only). This is the one
  operator-owned, non-scratch copy that arm 00a needs. The two durable stores of arm 00b are BD-289's work, after the
  OPEN-DATA-03 ruling (decide by 2026-12-15).

## The 20 missing files

- **Mirror tried:** the plan's named successor, `https://opendata.stb.gov/`. It hosts datasets, not the published files,
  so nothing was substituted.
- **Internet Archive mirror (supplementary):** `supplementary/wayback-2026-11-30T032308Z/`. Every missing URL had a
  Wayback snapshot, most from 2022-04-08.
  - 7 copies have content.
  - 13 came back HTTP 200 with an empty body, which suggests the files were already empty at STB when Wayback
    crawled them. This could not be confirmed: the CDX index refused connections right afterwards.
  - The mirror copies are kept with their provenance and are not counted in WK0-10; the original wins (§49.9).
- **Escalation:** the owner escalation record with the gap list is `escalation.json`, written early (the plan's date is
  2026-12-24).

## The gap rule (ADR-030, ruling E), applied 2026-12-22

`gap_rule/second_client.jsonl` has one row per missing file: the capture's own failure, what curl got on 2026-12-22, and
the Internet Archive copy if there is one. All 20 return
HTTP 404 to both clients, and 7 have an Internet Archive copy with content.

- The row in `registries/archive_snapshots.toml` stays `Partial` and still lists every missing file. `gone_record` and
  `gone_record_blake3` point to the proof, and an edited proof refuses 505.
- Arm 00a accepts such a row as `gone_files`. It is never counted as archived whole.
- `gap_rule/check_output.json` is the named check over the whole intake after that: every object re-hashed, exit 0.
- `scripts/archive/second_client.py` wrote the record. A refusal (HTTP 401, 403, 429) or a timeout never counts as gone.

## The sweeps of late December

Each sweep (`scripts/archive/ep724_edition.py`) stores the current index, the terms and the consolidated workbook, and writes its own receipt and
manifest. WK0-10 keeps its original vintage.

| Swept (UTC) | Workbook with data through | Bytes | Receipt |
|---|---|---|---|
| 2026-12-22 12:43 | 2026-12-16 | 7,903,796 | `supplementary/edition-2026-12-22T124335Z-o04ge3os/` |
| 2026-12-30 21:16 | 2026-12-23 | 7,916,335 | `supplementary/edition-2026-12-30T211636Z-td4vbpxp/` |
| 2026-12-31 23:50 | 2026-12-30 | 7,927,066 | `supplementary/edition-2026-12-31T235014Z-mcsju8dj/` |

- The edition through 2026-12-30 was put up on 2026-12-31 at 13:37 UTC. The page says that this workbook will be discontinued after that day. If one
  more edition appears all the same, another sweep adds its receipt here.
- After the last sweep the named check ran over the whole intake again. Every object was re-hashed, it exited 0, and its output is byte for byte
  `gap_rule/check_output.json`.
- **Owner decision:** made on 2026-12-22; see the gap rule above.

## Rights observation (for BD-035 and BD-375)

- **Weekly files:** these are filings by the Class I railroads that STB posts, not works STB wrote. The "US
  government work" classification in Appendix I (`A/RA`) may cover only STB's own consolidated workbook.
- **Terms page:** STB's Policies and Notices page has a Disclaimers section but no copyright statement.
- Capture needs only `Fetch` and `Retain`, so none of this blocked the capture.
