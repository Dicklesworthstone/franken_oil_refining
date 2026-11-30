# BD-005 evidence: GHGRP Subparts Y, C, P and MM, RY2010–RY2023, plus EPA-14 and the EIP FOIA RY2024 set (WK0-02)

Captured from 2026-11-30T05:16:43Z to 05:53:02Z by `scripts/e2e/bd_005_ghgrp.sh`. Declared budget: 3 cores, 2 GB,
240 minutes.

## Result

- **Status: `Captured`. All 59 parts are `Captured` and nothing is missing.**
  - 568 files, 393,761,853 bytes.
  - Arm 00a of `G-DATA-SNAP-00` passes for WK0-02. Arm 00b (two durable stores) is BD-289's work, after OPEN-DATA-03.
- **Digests:**
  - row manifest: `blake3:592997b36ac6028ffa95a9f60dcadb67034604bfc2fd19206290d3659d02ec74` (`manifest.blake3`);
  - the 59 part manifests: `parts.blake3`. The canonical part manifests are also in each store under
    `manifests/WK0-02/`;
  - EPA terms snapshot: `blake3:5fa49d7697b372f101addb3f39a2f30a827348bf36b6c189f049d3d13dde29b2`;
  - table inventory: `blake3:7eaeb99bae9b46adf52e55adc1fecfc3ed13bbc1890e3ae47c22a5d4425b5838`;
  - archive manifest evidence check (`check_output.json`, exit 0):
    `blake3:8d20a1b95a495650da3853c7ab33d1c951800b2b1fd4883f9b85847b8b72eabf`.
- **Re-hash count:** the check re-hashed 523 objects. That is 521 distinct blobs, plus the terms page and the
  inventory. The 48 zero-row extracts share one empty blob, so 568 files make 521 distinct blobs.

## The parts

| Part | Content | Rows, RY2010–2023 | Bytes |
|---|---|---:|---:|
| `EPA-11:Y:RY2010` … `RY2023` (14) | the 17 Envirofacts `y_*` tables plus `ghg.pub_dim_facility` | 181,019 | 50,139,507 |
| `EPA-12:C:RY2010` … `RY2023` (14) | the 12 `c_*` tables, all reporting facilities nationwide | 2,087,748 | 291,137,841 |
| `EPA-12:P:RY2010` … `RY2023` (14) | the 4 `p_*` tables | 8,278 | 457,329 |
| `EPA-13:MM:RY2010` … `RY2023` (14) | the 6 `mm_*` tables | 20,506 | 1,338,022 |
| `EPA-12:C:unit-fuel-zip` | `emissions_by_unit_and_fuel_type_c_d_aa.zip` (Last-Modified 2024-10-11) | — | 11,303,638 |
| `EPA-14` | the data-sets page, `2023_data_summary_spreadsheets.zip` (2024-10-15), `ghgp_data_parent_company.xlsb` (2024-10-11) | — | 36,450,648 |
| `local:EIP-FOIA-RY2024` | EIP's page, the Drive folder listing, the RY2024 workbook and the FOIA close-out letter | — | 2,934,868 |

- **How the tables were enumerated.**
  - The Envirofacts metadata service (`metadata.qb_subject_area_tables`, schema `ghg`) is the table list. It is
    archived as `table_inventory` and cited by every (RY, subpart) part as `enumerated_from`.
  - It lists 17 `y_`, 12 `c_`, 4 `p_` and 6 `mm_` tables, all active.
  - `ghg.pub_dim_facility` is added to the Y parts because the plan's EPA-11 route names it. It is filtered on its
    `year` column; the other tables use `reporting_year`.
  - Each request is `https://data.epa.gov/efservice/ghg.<table>/<column>/equals/<year>/CSV`. `capture.jsonl` records
    the exact query, UTC, HTTP status, bytes, BLAKE3 and row count of every object.
- **How each extract was reconciled.**
  - Envirofacts sends no row count, so each extract of N rows was checked by paging. `N:N` must return one row and
    `N+1:N+1` none; an empty extract must return nothing at `1:1`.
  - All 560 extracts reconciled on the first fetch.
  - 48 extracts are empty, and each was confirmed empty by paging. These are tables EPA has no rows for in some years:
    `mm_crudeoilreceived` and `mm_prodbymeasmthd` in 11 years each, `y_delayedcoking_drumsetdetails` in 6, and the
    five Tier 2 and Tier 3 monthly-input C tables in 4 years each.
- **Subpart C is nationwide.** The C tables cover every GHGRP facility that reports combustion, not only refineries.
  That keeps the closed panel whole; ingest (BD-065) selects the refinery facilities by id.
- **The data-sets page** (last updated 2026-07-30) linked all three named files. None needed the RR5 fallback route.
- **FLIGHT was not used.** No FLIGHT export stands in for any extract.
- **Ids:** the archived CSVs are the bytes Envirofacts served. Nothing was re-saved through a spreadsheet, so the
  7-digit facility ids stay text (§49.4 step 4).

## The EIP FOIA RY2024 set (`local:EIP-FOIA-RY2024`)

- **Where it is:**
  - the landing page is https://environmentalintegrity.org/2024-greenhouse-gas-reporting-program-data/;
  - its "Download data" link is a public Google Drive folder that lists two files:
    `2024_GHGRP_Direct_Emitter_Summary_Data_EIP.xlsx` (1,309,156 bytes) and
    `2025-EPA-07958 Close Out Letter (SL).pdf` (1,050,097 bytes);
  - the FOIA request number is `2025-EPA-07958`, from the letter's file name.
- **What it is:** EIP's page says it obtained the 2024 emissions data from EPA through a FOIA request. The workbook is
  EIP's direct-emitter summary. It is not EPA's subpart-level tables, so it does not extend the Envirofacts panel to
  RY2024.
- **Its own record:** the part carries vintage `RY2024`, source "EIP FOIA" and the pending catalogue id `SRC:EPA-36`.
  Its terms snapshot is the EIP page itself, because EIP publishes no terms page. The page's only rights statement is
  the footer "© 2025 Environmental Integrity Project. All Rights Reserved."
- **Quarantine:** all four objects are in `file:///Users/Shared/forl-archive/quarantine` (mode 0700) and nowhere else.
  The part is quarantine-only {`Fetch`, `Retain`} (FE-37).
  - An analysis read must refuse 508 `use_grant_missing` until a catalogue row and a `UseGrant` exist. That refusal
    belongs to the ingest reader (BD-065), which does not exist yet; this capture records the rule in the part.

## Rights observation

The EPA terms snapshot is EPA's Disclaimers page. RR5 records the four GHGRP rows as "US federal work; public domain
(17 USC 105)". The page itself says:
- documents "may be freely distributed and used for non-commercial, scientific and educational purposes";
- "commercial use of the documents available from the EPA websites may be protected under the U.S. and Foreign
  Copyright Laws";
- separately, "geospatial data produced by the EPA is by default in the public domain … under 17 U.S.C. § 105".

These rows stay `A/RA` in Appendix I. Whether the documents clause narrows the data's licence is for BD-035 and
counsel; it does not change what capture may do (`Fetch`, `Retain`).
