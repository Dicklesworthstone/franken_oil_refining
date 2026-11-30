# BD-011 evidence: CEC Weekly Fuels Watch workbook with the north/south split (`SRC:ST-01`), snapshot WK0-08

Captured on 2026-11-30 (UTC 04:59) by `scripts/e2e/bd_011_cec.sh`. Declared budget: 1 core, 1 GB, 20 minutes.

## Result

- **Status: `Captured`.**
  - The Region check passes. The resolved workbook carries `Northern California` and `Southern California` from
    2005-01-07 through 2026-02-06. Every week from 2026-02-13 on is statewide only (`(All)`).
  - Arm 00a of `G-DATA-SNAP-00` passes for WK0-08. Arm 00b (two durable stores) is BD-289's work, after OPEN-DATA-03.
- **Resolution chain:**
  - `https://www.energy.ca.gov/media/6522` answers HTTP 200 with an HTML page, not a redirect.
  - That page links `/sites/default/files/2026-10/WFW_Data_Web_ADA.xlsx` (732,908 bytes).
  - The file at the 2026-10 path carries Last-Modified 2026-11-25, so a dated path is replaced in place. Its `YYYY-MM`
    segment does not mark the data week.
- **Five files, 2,291,315 bytes:**
  - the Fuels Watch landing page;
  - the `/media/6522` page;
  - the resolved workbook;
  - two earlier dated paths that CEC still serves: `2026-09/` (730,378 bytes, Last-Modified 2026-09-30) and `2026-08/`
    (726,487 bytes, Last-Modified 2026-08-19).
  - The capture probed 36 months of earlier paths, back to 2023-10. Only those two answered.
  - Both earlier files are candidate originals, not mirrors. They are listed in the row's `candidate_originals` with
    their digests. Each also passes the Region check, with the same split weeks.
- **Citation dates** (CEC asks for both):
  - last updated: "Date of Last Upload: November 25, 2026", from the workbook's Info sheet (`citation_last_updated`);
  - data range: "January 07, 2005 through the week ending November 20, 2026";
  - retrieval date: 2026-11-30.
- **Digests:**
  - manifest: `blake3:a1480dc8394e5b0dcba818860d6fe7b33c9f1560855a7dae7e2ce4ecab3c56ef` (`manifest.blake3`);
  - terms snapshot: `blake3:f3ab2d2d7853e242504f67ea94e530eca85af55b2abeb4c756bef6d139af55d7`;
  - archive manifest evidence check (`check_output.json`, exit 0):
    `blake3:1c32c6a7c504f70e296ba8933938dc2f4659e4e020aaf2ed32131418bf5df84d`;
  - Region check, re-derived from the archived bytes (`region_check_output.json`, exit 0):
    `blake3:77008884a5cf3f59d99ba9880a5c14e69496e408755b8d5345d79886861f7c37`;
  - the capture-time Region check, per workbook and per Region value, is in `region_check.json`.
- **Quarantine store:** `file:///Users/Shared/forl-archive/quarantine`, mode 0700, kept apart from the general WK0
  intake. `ST-01` has unknown terms (`tu`), so this is a quarantine capture only {`Fetch`, `Retain`} (FE-37).
  - The workbook was read only for the Region check, which is rights review, not analysis.
  - `Analyze` and `Fit` wait for a recorded grant (BD-375, with counsel through BD-342).

## Rights observation for counsel

CEC's Conditions of Use page is the archived terms snapshot. It says most site materials are "free for public use
consistent with the Public Records Act (California Government Code Section 6250 et. seq.), provided the Energy
Commission is credited". It also says that "use or modification of these materials or information for commercial or
profit-making purposes is prohibited".

That second clause bears directly on the `C/FR {at,tu}` row. It has been added to OPEN-DATA-02 in
`planning/beads_conversion/OWNER_QUESTIONS.md`. A citation request is not a licence (§49.3).

## Notes for consumers

- **The split is history only.** No week after 2026-02-06 carries a Region split. The first statewide-only week in the
  bytes is 2026-02-13. The plan attributes the change to PRC 25364 confidentiality.
- **Vintages (§49.6).** Each archived workbook is exactly what CEC published at retrieval. A later download of a revised
  series is `ReconstructedLatest` for earlier periods FORL did not capture live.
- **Later weekly vintages.** Rerunning `scripts/e2e/bd_011_cec.sh` is a replay. The WK0-08 row is never rewritten: a
  changed workbook writes a supplementary record under `supplementary/` and exits 8.
