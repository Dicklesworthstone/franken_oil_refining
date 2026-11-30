# BD-008.2 evidence: EIA-25 U.S. Energy Atlas petroleum layers, mirror discovery (child of WK0-05)

Captured on 2026-11-30 (UTC 08:24, run `run-20261130T082443Z-95864`) by `scripts/e2e/bd_008_2_eia_atlas_mirrors.sh`.
- Declared budget: 1 core, 4 GB, 90 minutes.
- Store: every byte is in the quarantine store, `file:///Users/Shared/forl-archive/quarantine` (mode 0700). Appendix
  I `SRC:EIA-25` is A/RA {at,tu}, so FE-37 allows Fetch and Retain only, with no Analyze or Fit until a UseGrant is
  recorded.
- This bead writes no registry row. BD-008 owns the WK0-05 row and reads `handoff.json`, the child manifest and
  its evidence.
- No current qualification is asserted: every frozen layer is a third-party copy (§49.9).

## Result

**Child status: `Partial`.** Three of the four layer kinds are held. Petroleum product pipelines have no eligible
mirror and carry a `SOURCE_GONE` receipt.

| Family | Layer kind | Status | Frozen mirrors (editions) |
|---|---|---|---|
| refinery | refinery | held | 7: as of 2019-01-01 (4 copies, 135 sites each), 2020-01-01 (136), 2021-01-01 (130), 2023-01-01 (127). Every copy's `Source` is "EIA-820 Refinery Capacity Report". |
| POL terminal | petroleum product terminal | held | 3: as of 2020-01 (1,476 terminals), 2023-06 (1,464) and 2024-06 (1,459) |
| pipeline | crude oil pipeline | held | 8 copies of the January 2020 edition, 236 lines each |
| pipeline | petroleum product pipeline | `SOURCE_GONE` | none; the receipt names all 30 attempted mirrors |

The run produced 491 files and 6,395,313 bytes. Every frozen layer's features were fetched by object id and
reconciled with its count and id list.

The named check ("mirror eligibility evidence check") exits 0 with no problem. It:
- re-hashed all 491 objects and verified their signatures;
- rebuilt the 11 result lists from the archived pages;
- recomputed all 252 eligibility rows from the archived inputs;
- checked the order, the probe, the 18 freeze records, the coverage and the receipts.

## The official route

`https://services7.arcgis.com/FGr1D95XCGALKXqM/arcgis/rest/services/Petroleum_Refineries_US_EIA/FeatureServer/22`:
- the bare route answers HTTP 200 with the ArcGIS services HTML page;
- `?f=json` and a count query both answer HTTP 200 with `{"error":{"code":499,"message":"Token Required",…}}`.

All three answers are stored as `probe/…` objects. The layer is not live, so no official data was captured. Several
ArcGIS Online items still point at this service, or at the HIFLD copy, which also answers 499. Those items are
recorded with `points_to_official`, and their service error excludes them under criterion 4.

## Search plan and order

- **Scope:** ArcGIS Online public items, by anonymous search, filtered to `type:"Feature Service"`.
- **Queries:** 11, at least two per layer kind (`search/plan.json`).
- **The plan, digested before the first query:**
  - its UTC cutoff (2026-11-30T08:24:45Z);
  - the eligibility predicate's digest (`eligibility/predicate.json`).
- **Search log:** every result page is stored. The digest of `search.jsonl` is logged before the first eligibility
  row, and selection reads only that logged list. The queries returned 52, 22, 42, 7, 13, 58, 25, 11, 37, 91 and 13
  items, which de-duplicate to 252 candidates.
- **Re-run:** all 11 queries were re-run after the freezes, and every result list was identical (`search_rerun`,
  `equal: true`).

## Eligibility

The rules are DESIGN, from the bead's acceptance (see `scripts/archive/eia_atlas_capture.py`). Every criterion's
result is on each row, and the reason names the first that fails.

| Result | Candidates |
|---|---:|
| Criterion 1 (family): not a refinery, POL terminal, crude or product pipeline layer | 120 |
| Criterion 2 (terms): Terms of Use empty | 64 |
| Criterion 3 (lineage): EIA not named, or no as-of date stated | 23 |
| Criterion 4 (consistent): service error, missing or renamed fields, non-numeric units, a regional clip, or disagreeing dates | 27 |
| Eligible and frozen | 18 |

Decisions worth knowing for BD-008:
- **Product pipelines.** None of the 30 copies qualified:
  - 15 have no Terms of Use.
  - The EIA-credited ones state no as-of date. Those are the Federal User Community "Petroleum Products Pipelines"
    (`c745d9f4…`), the CER, UMN and Huntsville copies, and others.
  - The bead's failure mode excludes a mirror with no as-of date ("lineage is not traceable"). So the kind is
    `SOURCE_GONE`, with every attempted id and its reason in the receipt.
  - A ruling that accepted another edition statement, such as the publisher's metadata, would need a new run.
- **Edition schemas.** The refinery fields are RR5's EIA-25 key-field list. The terminal and pipeline fields are the
  schema common to the EIA-credited copies.
- **A copy is national.** A state or regional clip, for example a TX–LA crude subset or a single-refinery layer,
  fails criterion 4. A national-extent subset that passes every criterion is kept. Its feature count is in its
  freeze record, so BD-008 can reconcile copies of one edition.
- **HIFLD POL terminals** (`TERM_ID`, `NAME`, …) are GEO-02 lineage, not EIA's, and fail criterion 3. GEO-02 is
  BD-008.1's corpus.
- **Kinds outside the families.** EIA-25 also lists SPR and crude-by-rail terminals, and the Atlas has HGL pipelines.
  This bead's acceptance names three families, so none of these is searched for. Copies the queries returned are
  recorded and fail criterion 1.

## Terms and rights

- **Upstream terms:** EIA's Copyrights and Reuse page, stored as `terms_snapshot`
  (`blake3:fb49a9f9e4bd17a9b29d119cde44d423f71b481318d5d89bf23dc8d29324382a`).
- **Per mirror:** each frozen item's Terms of Use text is stored as `mirrors/<id>/terms.html`.
- **Rights link:** Appendix I `SRC:EIA-25`, with D10-v2 Rights `A/RA {at,tu}`. The `registries/sources.toml` row
  waits on BD-035.

## Owners are recorded as digests; the first run is superseded

An ArcGIS item's `owner` is the publisher's username, and many are personal e-mail addresses. The first run,
`run-20261130T081449Z-19014` (08:14 UTC), wrote those usernames into its evidence files. That evidence was
never committed: before the commit, it was moved to the operator's private store,
`/Users/Shared/forl-archive/evidence-private/BD-008.2/run-20261130T081449Z/` (mode 0700).

The capturer now records each owner as `{digest, source, field}`:
- the digest is the BLAKE3 of the username;
- the source names the archived file that holds it, a search page or `mirrors/<id>/item.json` in the quarantine
  store.

The check re-derives every owner digest from those archived bytes. `test_bd_008_2.py` asserts that no username
reaches the evidence files and that a planted wrong owner fails the check.

This run (`run-20261130T082443Z-95864`, 08:24 UTC) repeated the whole capture with the fix and gave the same result:
- the same 252 candidates and the same 18 frozen mirrors, editions and feature counts;
- the same `SOURCE_GONE` receipt for product pipelines;
- 11 of 11 re-runs equal.

Its plan digest differs only because its cutoff is later. The quarantine store keeps the bytes of both runs.

## Digests

| Object | Digest |
|---|---|
| Child manifest (491 files) | `blake3:ed999968338a154e1000a568eba3a7c3862d7339e6d5d5c41c81d9e9d0d36be8` |
| Search plan | `blake3:909223dc31da20dde4bb0e8a594545802ec05ef999c67d0aa5ec916f52da6e9d` |
| Search log (`search.jsonl` at selection) | `blake3:6309d9ed3dc6ad57d4d150e0941bfc422a2fe675c1a57db4c88376aa7c201b08` |
| Eligibility predicate | `blake3:83a9dd2f39bb67c8703d2daec4940a9b5d8a294aaa4c7d08d8b329b5f6ab09ed` |
| `check_output.json` (exit 0) | `blake3:f7d3c9068a85af2657b19b876dc468ada64b91c1301628dd2cf0bf4d53cd392c` |
