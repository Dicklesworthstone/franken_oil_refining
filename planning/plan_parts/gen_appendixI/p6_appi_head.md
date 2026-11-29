
## Appendix I · Public data source catalogue

Appendix I lists every row of RR5's catalogue (`planning/research/R5_public_data_catalog.csv`: 242 rows, checked
2026-11-27). This is the owner's requested list of free, detailed US and Canadian data on refining assets.
- **Copied mechanically by a script:** ID, Dataset (form or series), Publisher, Grain, Cadence · lag, From, Status, P
  and Ver. Cells are cut at a word boundary, and "…" marks a cut. The CSV stays authoritative for full text: the URL and
  API or download route, key fields, what the source answers and cannot answer, and the licence wording.
- **D10's committed DESIGN classification:** Rights and FORL (classifier D10-v1, §49.3). At M0, CI regenerates this
  appendix from `registries/sources.toml` (G-DATA-RIGHTS-01 (a)).

**Legend.**
- **Ver**, from RR5 §0 `verified_on` and `verification_method`:
  - **API**: checked by an API call on 2026-11-27.
  - **PAGE**: checked by a fetched page.
  - **SNIP**: checked from a search snippet (weaker).
  - **SNIP·U**: a search snippet, unverified.
  - **MEM·U**: from memory, unverified.
  - Rows marked ·U are **[U]** wherever this plan relies on them.
- **P**: P0 is the first-build ingest set, P1 the second wave, P2 context or niche (RR5 §0). P0 is not M0-core (§49.8).
- **Status**: the head of the CSV `status_2026` field. Read the CSV for the full status note.
- **Rights** is written `tier/right {obligations}`.
  - Tier: **A**, **B**, **C** = `TierCInternalCalibrationOnly`, **REF** = `ReferenceOnlyNoDerivedFit`, **—** = no data
    exists.
  - Right: **RA** `RedistributableWithAttribution`, **FR** `FetchAtRunOnlyNoBundle`, **SA** `ShareAlikeIsolatedStore`,
    **IM** `InternalMetricsOnlyNoBytes`, **RO** `ReferenceOnlyNoDerivedFit`.
  - Obligations: **at** attribution or citation; **k** key, registration or login; **3p** third-party values inside;
    **nc** non-commercial; **sa** share-alike; **cp** copyright with no open licence; **tu** terms unverified; **nd**
    no derived redistribution.
  - Public promotion needs tier A (FE-09), and the state, district and Crown rows await OPEN-DATA-02.
- **FORL** consumer codes:
  - **XW**: `forl-crosswalk` and the atlas (§50);
  - **AC**: `forl-archetype` (§51);
  - **AS**: assay layers, written AS(A) for Layer A, AS(B) for Layer B and AS(ref) for reference only (§48.13);
  - **HC**: the hindcast library (§52.3);
  - **FL**: the forecast ledger (§52.4);
  - **CVC**: the crude-valuation card and its revealed-slate falsifier (§52.2);
  - **GZ**: Gazette (`forl-rulebook`; codename Docket before ADR-027);
  - **EM**: `forl-emissions`;
  - **CT**: Contango (`forl-market`, `forl-calib-market`);
  - **NB**: Netback and logistics (`forl-contract`);
  - **RL**: reliability and event priors (IW-23);
  - **GS**: `forl-geo-sa`;
  - **WF**: `forl-workforce`;
  - **PP**: public product (§52.6);
  - **CX**: context only.

**Counts (CSV for verification and priority; D10-v1 for rights).**

| Family | Rows | P0 | Verified (non-·U) | Tier A | Tier B | Tier C | REF | No data |
|---|---|---|---|---|---|---|---|---|
| EIA | 30 | 8 | 30 | 27 | 3 | 0 | 0 | 0 |
| Other US federal | 42 | 2 | 37 | 40 | 1 | 1 | 0 | 0 |
| EPA | 35 | 8 | 34 | 34 | 1 | 0 | 0 | 0 |
| US states and districts | 45 | 4 | 29 | 0 | 42 | 3 | 0 | 0 |
| Canada | 47 | 8 | 45 | 28 | 14 | 5 | 0 | 0 |
| Crude assays | 15 | 4 | 15 | 4 | 1 | 5 | 1 | 4 |
| Mexico and international | 10 | 0 | 10 | 0 | 8 | 2 | 0 | 0 |
| Geospatial, satellite, grid | 18 | 2 | 14 | 9 | 5 | 3 | 0 | 1 |
| **Total** | **242** | **36** | **214** | **142** | **75** | **19** | **1** | **5** |

The verification totals are 78 API, 112 PAGE, 24 SNIP, 15 SNIP·U and 13 MEM·U. RR5 removed four duplicate rows (GEO-03
= EIA-25, GEO-06 = CA-20, GEO-17 = FED-27, ASY-11 = CA-45), so those IDs do not appear. RR5's numbering also skips
ASY-11, GEO-03, GEO-06 and GEO-17 for this reason. `SRC:ASY-14` and `SRC:CA-26` are the same ECCC database, catalogued
once as an assay source and once as a Canadian federal source.

