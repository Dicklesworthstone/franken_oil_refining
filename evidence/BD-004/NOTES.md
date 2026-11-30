# BD-004 evidence: 2011 Petroleum Refinery ICR, Components 1–4 (`SRC:EPA-21`, `SRC:EPA-22`), snapshot WK0-01

Captured and extracted on 2026-11-30 (UTC 06:35–06:40) by `scripts/e2e/bd_004_icr.sh`. Declared budget: 2 cores,
16 GB, 120 minutes. Intake: `file:///Users/Shared/forl-archive/intake`, the general WK0 store. Neither source is `tu`.

## Result

- **Status: `Partial`.**
  - Part **EPA-21** (Component 1) is `Captured`.
  - Part **EPA-22** (Components 2–4) is `Partial`. Its 16 EPA objects are captured, but its 11 regulations.gov
    docket documents are not:
    - the documents are EPA-HQ-OAR-2010-0682-0074, -0076 and -0078 through -0086;
    - the regulations.gov v4 API answered HTTP 429 on the first call. The public `DEMO_KEY` allows 10 calls a day
      (`x-ratelimit-limit: 10`), and `Retry-After` pointed at 00:00 UTC.
    - Each document needs one call (`?include=attachments`). Its files then come from `downloads.regulations.gov`,
      which needs no key.
    - After the first 429 the capturer stops calling the API. Every uncalled document is named in `missing`, and
      nothing is guessed.
  - The named check exits 5 only because the row is `Partial`. It reports no integrity problem.
- **Resume:**
  - Command: `FORL_ICR_RESUME=1 scripts/e2e/bd_004_icr.sh`. It re-hashes and reuses the 16 archived EPA objects.
  - With a free api.data.gov key in `FORL_REGULATIONS_API_KEY`, the 11 calls fit one run.
  - With `DEMO_KEY`, they take two days.
  - The new capture supersedes this `Partial` row. The extraction then re-runs and appends the same CSV digests: it
    is deterministic, and the replay test checks this.
- **Files captured, raw:** 16 files, 1,092,007,964 bytes.
  - EPA-21: `petroleumrefineryicr_component1_non-cbi_master_copy_to_post.accdb`, 59,506,688 bytes (ACE12 / Access 2007,
    209 tables).
  - EPA-22:
    - the Components 2–4 `.accdb` (597,458,944 bytes) and its zip (33,427,290 bytes). The zip's one member is
      byte-identical to the posted `.accdb`, so it is not extracted twice;
    - the modeling-file `.accdb` (230,760,448 bytes);
    - the HEM inputs zip (22,115,284 bytes; 113 members, `.xls`);
    - the KMZ zip (5,064,971 bytes);
    - five EPA test-report pages and the five reports they link (`bphuskycoker.pdf`, `exxonmobildcu.pdf`,
      `houstonrefiningcoker.pdf`, `la3c0610_829_unit205_marathon_garyville.pdf`,
      `source_test_report_coker_steam_vent.pdf`).
  - The ICR page ("Last updated on September 21, 2026") and the EPA disclaimers page are archived as the index page
    and the terms snapshot.
- **Per-component counts:** EPA-21 has an index of 1 and 1 captured. EPA-22 has an index of 27, with 16 captured and
  11 named missing. The explicit object index is in the intake (`index_snapshot`).

## Extraction

- **Every table qualified: 211 of 211.**
  - That is 209 tables in Component 1, plus `Actual_HAPs+CAPs+Other` (350,743 rows × 66 columns) and
    `Final NEI-HEM Emission Inventory Crosswalk` (246,649 rows × 51 columns). In total 833,626 rows.
  - Extractor A and extractor B agree cell for cell on every table, and their canonical CSVs are byte-identical.
  - The 211 CSVs (428,037,637 bytes) are appended to WK0-01's `files` under their database's part: 209 under EPA-21
    and 2 under EPA-22. No raw entry changed.
  - The disagreement list is empty.
- **Extractors, pinned (`extraction.json` `extractors`):**
  - **A: mdb-reader 3.2.1.** A TypeScript reader of Access files, run on Node v26.8.1 by
    `scripts/archive/mdbreader_extract/extract.mjs`.
    - Installed with `npm ci --ignore-scripts` from the committed
      `scripts/archive/mdbreader_extract/package-lock.json`. Every dependency was resolved to a version published
      before 2026-11-15.
    - Integrity `sha512-HpLlTT6Et8vp4H0JzI3BrzI…`.
  - **B: Jackcess 5.0.4.** A Java library, run on OpenJDK 21.0.12.1 by `scripts/archive/jackcess_extract/Extract.java`.
    - The jar is sha256 `19a7494a56f439a57fda85c059b019b665802085cec5ae8186d1e028cc1bdfbc`, checked against Maven
      Central's `.sha1`.
    - The capturer refuses any other jar.
  - **Independence.** The two are separate code bases in different languages by different authors. They share only
    knowledge of the file format: mdb-reader's currency decoder cites mdbtools' `money.c`, and its attachment type
    follows Jackcess's semantics. The fixture tests show they really do differ where the format is subtle. A time of
    day before 1899-12-30 (Access stores 1899-12-29 06:00 as −1.25) reads as 1899-12-28 18:00 in mdb-reader and as
    1899-12-29 06:00 in Jackcess. That table is listed, not offered.
- **mdbtools 1.0.1, which RR5's caveat names, is a recorded cross-check only.** It differs from A on 35 of 211 tables
  (the `mdbtools` field of each table in `extraction.json`). A probe of Component 1 found three causes:
  - it prints doubles with 16 significant digits, which drops information (`20.77` for the stored
    `20.770000000000003`);
  - it renders dates before 1900 as `1900-01-00`;
  - it reads a zero-length string as NULL. Access keeps the two apart.

  So mdbtools alone would have silently altered values. It qualifies nothing here.
- **access-parser 0.0.6** (Python) was tried first. It crashed while reading this file's catalog (a memo overflow
  pointer), so it is not used.
- **Canonical form:**
  - one writer is applied to each extractor's own typed values;
  - RFC 4180 quoting, UTF-8, LF line ends, header in Access column order;
  - NULL is an empty unquoted field and a zero-length string is `""`;
  - rows are sorted by their encoded bytes, since an Access table has no row order;
  - integers are written as digits; doubles in the shortest round-trip form, with no exponent and no trailing `.0`;
    singles in the shortest float32 round-trip form;
  - currency and numeric values as exact decimals; booleans as `1`/`0`;
  - date/times as `YYYY-MM-DD HH:MM:SS`, rounded half up to the second;
  - text exactly as stored.

  Each table's column kinds are recorded in `extraction.json`, so BD-065 knows `facility_id` is text and never
  float-coerces it.
- **Crash path (e2e step 6a), on the same real bytes:** extractor B's wall time was set to 0 against a copy of the
  registry taken right after step 4.
  - The budget guard stopped B, and the extraction exited 5.
  - The registry copy and the raw capture receipt are byte-identical afterwards, no CSV was listed or verified, and
    an attempt record was written.
- **Locale:** both extractors run with `LC_ALL=C`. The tests re-run the extraction under `de_DE.UTF-8` and get the same
  agreement digest.

## Digests

- Row manifest, raw files plus CSVs (`manifest.blake3`):
  `blake3:249a1e45fed125cade14d170e906aa25431b886c00b71f3c8a8c06f9f37cc59e`. 227 files, 1,520,045,601 bytes.
- Raw manifest, which is also the raw capture receipt's manifest:
  `blake3:bc91a9a868c24dbe6a6c26f4ddef70df9ebbee30d15f8bdff794c39d9731aa56`.
- Part sub-manifests:
  - EPA-21: `blake3:3ff4dd9ddb5b851d9719243e695dca47a780004d824ca695f2bf65d0a8c26f51`; raw
    `blake3:881c0870e8ac3c01dca0af31fbb8d9a866f9853345965dd5f00693e9cfee7df9`.
  - EPA-22: `blake3:e7b25b418cee4dbdb4d8055582a2e1364bd72927b53cc7b1e91925ac48b5d7e1`; raw
    `blake3:99763946e79cb2a1abe4f6a0ff30029c56c22be2b43e1149de0603aca2559b6e`.
- Raw capture receipt (`raw_capture.json`, also in the intake):
  `blake3:a18fd42d20e25ff316282aefa68040281fd3f6c76fc33d894c48bb425bf19008`.
- Extraction record (`extraction.json`, also in the intake):
  `blake3:aa54483d19dc094bf799df7a66ed403e132ecc9b2bf5a35a58aa46d6a881d6ad`.
- Agreement digest: `blake3:7ed22c564ebdd4666200ff189393862ba6a99d080cee74220c184278d86c613c`.
- Disagreement list, empty: `blake3:61902d483e1dec69293f6ce2eb2f67e63dd6f3cc1023a5eaaf420062202bf849`.
- Terms snapshot: `blake3:5fa49d7697b372f101addb3f39a2f30a827348bf36b6c189f049d3d13dde29b2`.
- Archive manifest and extraction evidence check (`check_output.json`, exit 5 for `Partial`):
  `blake3:36b10b78326edf9450b96603b6f1d59f8aca600dcd7a830c95096c9b58395fc8`.

## Notes for consumers

- **Personal data.** Component 1's `facility_contacts` table holds the published names, phone numbers and e-mail
  addresses of 210 facility contacts. They are archived as published, in the intake only. No cell value is in git:
  the evidence holds table names, column names, counts and digests, and any disagreeing cells would stay in the
  intake.
- **CBI.** Fields EPA marked CBI stay as published, blank or marked. `cbi_tracking` (3,850 rows) lists them, and
  nothing is imputed.
- **Rights.** EPA's disclaimers page is the terms snapshot. The same page bears on the "public domain" reading, as
  recorded for BD-005 (OPEN-DATA-02).
- **`xtask archive`** (BD-021) must reproduce these CSV digests byte for byte. The canonical writer is
  `icr_capture.py`'s `canonical_csv`, and the column kinds per table are in `extraction.json`.
