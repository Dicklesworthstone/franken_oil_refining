# BD-012 evidence: StatCan legacy tables (`SRC:CA-03`), ECCC oil database (`SRC:CA-26` = `SRC:ASY-14`), DOE SPR assays (`SRC:ASY-12`) and COA (`SRC:ASY-15`), snapshot WK0-09

Captured on 2026-11-30 (UTC 07:32) by `scripts/e2e/bd_012_ca_assays.sh`.
- Declared budget: 1 core, 8 GB, 90 minutes.
- The run wrote a side registry and was merged into `registries/archive_snapshots.toml` with
  `forl_archive.py merge`, so it could run beside the TRI capture.
- Stores:
  - ASY-12 bytes are in the quarantine store, `file:///Users/Shared/forl-archive/quarantine` (mode 0700), because its
    terms are unverified (`tu`);
  - the other three parts are in the general intake, `file:///Users/Shared/forl-archive/intake`.

## Result

**Status: `Partial`.** The row has one part per source:

| Part | Status | Files | Bytes | What is missing |
|---|---|---:|---:|---|
| ASY-12 (SPR assays) | `Captured` | 21 | 1,875,236 | — |
| CA-26 (ECCC database) | `Captured` | 15 | 16,728,450 | — |
| ASY-15 (COA) | `Captured` | 2 | 6,729,788 | — |
| CA-03 (StatCan) | `Partial` | 18 | 29,925,272 | the table viewer page `tv.action?pid=2510004401` |

The row totals 56 files and 55,258,746 bytes. The named check ("WK0-09 per-source manifest and licence-row evidence
check") exits 5 only because the row is `Partial`. It found no integrity problem:
- every object re-hashed;
- all 56 files have the signature their names claim;
- all 9 zips open.

- **ASY-12:**
  - the assay page;
  - its 16 Excel files: 11 `.xlsx`, and 5 `.xls` in OLE format. The 2021, 2024 and 2026 vintages cover Bayou
    Choctaw, Big Hill, Bryan Mound and West Hackberry, sweet and sour, assay and PIANO;
  - the Crude Oil Assay Manual and the three SDS PDFs the page links.
  - The page lists exactly 16 Excel files, so the count check holds; a short count is never padded.
  - The catalogue's older-year routes (`/reports/Assays/<year>/`, 2015–2025) were probed:
    - 2016, 2017, 2018, 2021 and 2024 answer 403;
    - the other years answer 200 with the site's generic page and no file listing.
    - None is counted, and every probe is logged as `older_year_probe`.
- **CA-26:**
  - the CKAN `package_show` record (licence `ca-ogl-lgo`, modified 2021-07-30);
  - its 11 resources: the EN and FR CSV, XLSX, per-oil PDF zips and methods PDFs, the references PDF, and two landing
    pages;
  - the publisher's directory listing, and the two files only that listing holds (`.dir_metadata.json` and the
    metadata XML `bbe47635-805a-4580-a98d-9674e5b0c3de.xml`).
  - Every file's size agrees with the listing's rounded size (`listed_size_disagreements` 0). One example is the EN
    CSV: 458,794 bytes, listed as "448 KiB".
- **ASY-15:**
  - the OpenEI submission page, which states CC BY 4.0. It is also this part's terms snapshot;
  - `coa.zip`, 6,659,786 bytes. Both routes (OpenEI `files/178/coa.zip` and NETL `netl-file/coa.zip`) served identical
    bytes. That makes one content-addressed file with both source URLs (`routes_equal` true).
- **CA-03:** six full-table CSV zips (25-10-0044, -0041, -0042, -0043, -0014, -0076; the largest is 25100044, at
  27,443,797 bytes), the six WDS route answers, and the six WDS cube-metadata records.
  - The WDS status flags are recorded as returned. Five tables are `CURRENT` (code 2), though they end in 2018-12 or,
    for 25-10-0014, in 2016-02. 25-10-0076 is `ARCHIVED` (code 1).
  - WDS answers bursts with HTTP 503, so metadata is fetched one table per POST, with at least five attempts.
- **The one gap:** the table viewer page `https://www150.statcan.gc.ca/t1/tbl1/en/tv.action?pid=2510004401` answers
  every request with HTTP 403 and a Cloudflare "Security Check" page.
  - The data it shows is the 25-10-0044 full-table zip, which is captured.
  - The mirror was tried: the Internet Archive holds a 2026-10-19 snapshot. It is recorded in the `object_unfetched`
    record and not substituted.
  - Closing this gap needs a fetch that passes the bot check, which this capturer does not attempt.

## The ECCC app shell, and why the first run was superseded

The package's data-donnees URLs now redirect to `data-donnees.az.ec.gc.ca`. That catalogue app answers every file
URL with its own HTML shell: HTTP 200, `text/html`, 2,200 bytes.
- **The first run** (UTC 07:18; evidence kept in `superseded/run-20261130T071845Z/`) stored that shell as the CSV,
  XLSX and PDF resources.
  - Only the two zips failed, because their central directory did not open, so CA-26 was `Partial` for the wrong
    reason.
  - That row stayed in the side registry and was never merged.
- **The fix:**
  - The capturer now checks every body's signature against its name: an HTML page under `.csv`, `.json` or `.xml`;
    no `PK\x03\x04` under `.xlsx` or `.zip`; no OLE or zip signature under `.xls`; no `%PDF` under `.pdf`.
  - A mismatch is logged as `served_type_mismatch`, with the body's digest and `recorded=False`.
  - The file is then fetched through the publisher's own API, `https://data-donnees.az.ec.gc.ca/api/file?path=…`.
    That is the route the catalogue app itself reads. It is not a mirror.
  - Both URLs are recorded: `listed_url` (the CKAN URL) and `served_url`, with `resolved_via` `publisher_api`.
  - The same signature check now runs in the shared base check. It re-verified every file of WK0-01, -02, -06, -08
    and -10 (8,693 files), and none was a substituted page.
- **Credentials kept out of the logs:** the API redirects the two directory-only files to signed Azure blob URLs.
  Logs now keep the path and replace a signed query with `?<signed-query-redacted>`. Eleven log lines were redacted
  this way before commit.

## Licence rows (FE-23), provisional until the ids are in `registries/sources.toml`

| Source | Tier | Redistribution | Obligations |
|---|---|---|---|
| ASY-12 | `TierA` | `Unverified` | `TermsUnverified`: stays `tu` until BD-375 records a basis (17 U.S.C. §105) or a grant |
| CA-26 | `TierA` | `RedistributableWithAttribution` | `Attribution` (OGL-Canada) |
| ASY-15 | `TierBAttribution` | `RedistributableWithAttribution` | `Attribution(CC BY 4.0 notice)`; packs wait for OPEN-OWN-04 |
| CA-03 | `TierA` | `RedistributableWithAttribution` | `Attribution` (Statistics Canada Open Licence) |

Each row carries its part's terms digest. The terms pages are:
- SPR: `disclaimer.html`;
- OGL-Canada: the licence page;
- ASY-15: the OpenEI submission page;
- StatCan: the open licence page, reached by a redirect from `/en/reference/licence`.

## Digests

| Object | Digest |
|---|---|
| WK0-09 manifest (56 files) | `blake3:b48869dbee102af8ab9f13f93d6cf5617758d65219e8ecf323c294cd8ee39e52` |
| Row terms digest (over the four parts' terms digests) | `blake3:d30aa7232fdcf6337cfb51088f6b77db211686859082d664cad83244869ed021` |
| Licence rows | `blake3:a2fa6bc06c63ee9b7aa04213cd50f8be1bb5e68ffddc5080f1cbf9dbf299f8aa` |
| ASY-12 sub-manifest | `blake3:a6d1ad6ade819c0ae170203170bfc952bfdd7813fc9cf3fcaa4bb9cec9d65edc` |
| CA-26 sub-manifest | `blake3:465b0f755dd08e2cfe5ccf9460ad828311784580faf94ad2a9b48fcff61ac7f1` |
| ASY-15 sub-manifest | `blake3:4edeade65667b7e39cb4f1cb3e8609a25ad2fdfe6da44d637dbda825e716186b` |
| CA-03 sub-manifest | `blake3:fed0fb947716b5634518eb40954e3848a1c0264c9b8ba00da82ef9d51d3f4e4e` |

`check_output.json` (exit 5, `Partial`, no other problem) is
`blake3:f396b2c16ed77b855fdb9d167139c5187ce9b1a3ebfdc4fc41f0cdf3013e0dc3`. The check produced byte-identical output
against the side registry and, after the merge, against `registries/archive_snapshots.toml`.
