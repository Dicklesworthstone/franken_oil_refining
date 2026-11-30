# BD-012 fixtures

`scripts/archive/test_bd_012.py` serves a fixture site from these files and from bytes the test builds in memory. The
zips use fixed timestamps, so every run serves the same bytes.

| File | What it is |
|---|---|
| `ckan_package.json` | The real `package_show` record for the ECCC Crude Oil and Petroleum Product Database (open.canada.ca, read 2026-11-30): its id, title, licence (`ca-ogl-lgo`), `metadata_modified` and all 11 resources (EN and FR CSV, XLSX, per-oil PDF zip, methods PDFs, references PDF, two landing pages). The resource URLs are moved to `{base}/data/eccc-db/`, which the test replaces with the fixture host. |
| `wds_cube_metadata.json` | StatCan WDS `getCubeMetadata` fields for the six CA-03 tables. Five are the values WDS returned on 2026-11-30: tables that ended in 2016 or 2018 are flagged `CURRENT` (code 2), and 25100076 is `ARCHIVED` (code 1). For 25100043, WDS answered 503 on every attempt, so its row is a modeled value (labelled "fixture value"). The capture records these flags as returned and never corrects them. |

Built in the test:
- the SPR assay page with its 16 Excel links (the live file names), the Crude Oil Assay Manual and an SDS PDF;
- the older-year directories: 2018 is 403, as on the live site, and 2019 is a listing with one file;
- the COA submission page (CC BY 4.0) and its two zip routes;
- the WDS full-table routes and their zips;
- a mirror API;
- the ECCC catalogue app as it behaves since 2026: every file URL under `/data/` answers 200 with the app's HTML shell
  (`eccc_app_shell`). The publisher's API (`/ecapi/file?path=` and `/ecapi/path_contents?path=`) serves the real
  bytes and a directory listing whose rounded sizes match them, plus two files the package record does not list.

Planted cases:
- one Excel file dead;
- 15 Excel links instead of 16;
- all four sources gone;
- COA routes whose digests differ;
- a missing terms page;
- a stripped rights link;
- a second WK0-09 row;
- a stray part id and a missing part;
- licence rows without `TermsUnverified` or attribution, or in the wrong FE-23 class;
- a WDS 503 that a retry recovers;
- the app shell with the publisher API reachable (resolved, `Captured`) and unreachable (`Partial`, never the shell);
- the shell's bytes planted under the EN CSV's name, which the base check's signature test refuses;
- signed storage URLs (Azure SAS, S3), which logs keep only as a path.
