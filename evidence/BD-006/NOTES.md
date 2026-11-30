# BD-006 evidence: TRI Basic Data and Basic Plus files, RY1987–RY2024 (`SRC:EPA-15`), snapshot WK0-03

Captured on 2026-11-30 (UTC 06:51–07:43) by `scripts/e2e/bd_006_tri.sh`.
- Declared budget: 2 cores, 16 GB, 240 minutes.
- Intake: `file:///Users/Shared/forl-archive/intake`, the general WK0 store. The source is not `tu`.

## Result

- **Status: `Captured`.** Both parts are `Captured`, nothing is missing, and the named check exits 0 with no
  problem.
- **Files:** 88 files, 4,766,841,405 bytes.
- **Part `EPA-15:BasicData`:** 39 files, 2,491,901,318 bytes.
  - It holds the national Basic Data File for each of the 38 report years the page lists (1987–2024): 2,490,986,306
    bytes, 122 columns in every year. The largest is RY2001, at 76,158,420 bytes.
  - It also holds the August 2024 Basic Data documentation PDF.
  - The page's year list and its download template
    (`https://data.epa.gov/efservice/downloads/tri/mv_tri_basic_download/{year}_{geo}/csv`) are parsed from the
    archived page. Each year's URL comes from that template.
- **Part `EPA-15:BasicPlus`:** 49 files, 2,274,940,087 bytes.
  - It holds the 38 national Basic Plus zips (`us_<year>.zip`, 2,267,722,189 bytes), served from
    `/system/files/other-files/2025-11/`. Their Last-Modified dates fall between 14 Nov 2025 and 23 Jan 2026.
  - It also holds the "TRI Basic Plus data files guides" page and the ten file-type PDFs it links (1a, 1b, 2a, 2b,
    3a, 3b, 3c, 4, 5, 6).
- **End of the panel:** the archived page lists years through 2024. A probe of the template for RY2025 answers HTTP
  404. It is logged as `end_of_panel_probe` and not counted, so the panel ends at RY2024, the `--last-year` scope.
  No listed year was beyond scope.
- **Terms:** the EPA disclaimers page
  (`https://www.epa.gov/web-policies-and-procedures/epa-disclaimers`), the same snapshot for both parts.

## The refinery subset is a query, not a filter

The archived files stay national and unfiltered.
- The refinery subset is recorded as a query object for consumers to apply, with `applied_to_archive` false: field
  `30. PRIMARY NAICS` = `324110` on `EPA-15:BasicData`.
- It is stored in the intake and in `evidence/BD-006/naics_query.json` (blake3:8c8aca63…0610a).
- Its per-year yields come from the archived bytes. Each yield carries the BLAKE3 of the subset, re-serialized with
  `csv.writer` and `\n` line ends, so the check can reproduce it:
  - 136,313 rows in all;
  - from 2,957 (RY1994) to 3,996 (RY2017);
  - 3,197 in RY1987 and 3,463 in RY2024.
- The check re-profiles every served file. It recounts all 38 years' rows (77,295 in RY2024 up to 98,610 in RY2001)
  and reproduces each subset digest.
  - A pre-filtered file would reproduce its subset digest, so only the row count exposes it. The planted
    `basic_2024_US_prefiltered.csv` fixture covers that case.

## Facility ids are recorded as served

The profile counts `2. TRIFD` values that do not match `^[0-9]{5}[A-Z0-9]{10}$` (a 5-digit ZIP then 10 characters).
- The count is 41 in RY1987. It stays between 12 and 59 until RY2003, then rises every year: 104 in RY2004, 2,151 in
  RY2008, 10,584 in RY2016 and 17,577 in RY2024.
- Every such value is 15 characters long and has four digits before its first letter.
- The archive does not alter them. The check recounts them from the archived bytes, so a capture that "fixed" ids
  would fail (the planted `basic_2024_US_coerced_trifd.csv` case).
- What the profile does not establish is why. It may be ZIP codes with a dropped leading zero, or a later id scheme.
  Consumers that key on TRIFD should not assume the 5-digit-ZIP form.

## Digests

| Object | Digest |
|---|---|
| WK0-03 manifest (88 files) | `blake3:d605f5fa7b82e59b4a98eb828ba70256ee76a543ffb7cd1f6c1e54dcb54c9da1` |
| NAICS query object | `blake3:8c8aca63f2ef82bc942489262b1c188b766131db662d299020f4a82e98e0610a` |
| Terms snapshot (EPA disclaimers) | `blake3:5fa49d7697b372f101addb3f39a2f30a827348bf36b6c189f049d3d13dde29b2` |
| Basic Data index page | `blake3:2b18773cfd7217bc0c8202c83ea565969ee1da8ac14dd5f7bb9fa74bcc0349e7` |
| Basic Plus index page | `blake3:eacbcb10d5514abcb72c91e2787da1b5f5e202f74e2b19925845585b59a88be6` |
| `check_output.json` ("archive manifest evidence check", exit 0, arm 00a pass) | `blake3:9b151aaf447ff04be29bd826b1637a9a7247eeb4181a566a4a82dfec0112e0b7` |

The check also verified the file signature of all 88 objects (`objects_type_verified`), as described in the next
section.

## Notes for consumers

- **Signature check:** the shared base check verifies that each archived object is what its name says. It was added
  on 2026-11-30, when BD-012 found an HTML app shell served with status 200 for CSV, XLSX and PDF URLs.
- **Durable copies:** `arm_00b_gap` is true. A second store, BD-289, is not yet in place.
