# BD-010 evidence: DOE CESER hurricane situation reports (`SRC:FED-31`), snapshot WK0-07

Captured on 2026-11-30 (UTC 07:46 to 07:59) by `scripts/e2e/bd_010_ceser_sitreps.sh`.
- Declared budget: 1 core, 4 GB, 150 minutes.
- Store: the general intake, `file:///Users/Shared/forl-archive/intake`.
- The run wrote a side registry, `FORL_REGISTRY`, so it could run beside the NEI capture. It was then merged into
  `registries/archive_snapshots.toml` with `forl_archive.py merge`.

## Result

**Status: `Captured`.** The row holds:
- 248 files, 84,875,086 bytes, and nothing missing;
- 222 SitReps across 15 events;
- the hurricane-response index, the per-event pages and the terms page (`https://www.energy.gov/web-policies`).

The named check ("CESER SitRep manifest and published-stamp evidence check") exits 0. It re-hashed every object and
verified the signature of all 248, and its index count is 247 (the terms page is the 248th file).

| Event | SitReps | Printed clock time | Date only | From the mirror |
|---|---:|---:|---:|---:|
| Hurricane Katrina (2005) | 39 | 39 | 0 | 39 |
| Hurricane Rita (2005) | 3 | 1 | 2 | 3 |
| Hurricanes Maria, Irma and Harvey (archived page, 2017-08-26 to 2017-09-19) | 38 | 38 | 0 | 0 |
| Hurricanes Nate, Maria, Irma and Harvey | 60 | 60 | 0 | 0 |
| Hurricane Laura | 1 | 0 | 1 | 0 |
| Hurricane Sally | 4 | 4 | 0 | 0 |
| Hurricane Delta | 4 | 4 | 0 | 0 |
| Hurricane Zeta | 6 | 6 | 0 | 0 |
| Tropical Storm Isaias | 4 | 4 | 0 | 0 |
| Hurricane Ian | 21 | 21 | 0 | 0 |
| Hurricane Fiona | 10 | 10 | 0 | 0 |
| Hurricane Idalia | 5 | 5 | 0 | 0 |
| Hurricane Beryl | 5 | 4 | 1 | 0 |
| Hurricane Helene | 15 | 6 | 9 | 0 |
| Hurricane Milton | 7 | 6 | 1 | 0 |
| **Total** | **222** | **208** | **14** | **42** |

- **`published` is the printed issue time and nothing else.**
  - 208 SitReps print a clock time, for example "September 13, 2005 (3:00 PM EDT)".
  - 14 print only a date, for example "Friday, July 12, 2024". Each of those is recorded as a one-day interval
    (`2024-07-12/2024-07-13`), never with an invented clock time.
  - No stamp comes from the retrieval time or an HTTP header.
- **Required ranges (X2 #11).** HC-10 (Harvey, 2017) has 98 SitReps from the publisher.
- **HC-02 (Katrina and Rita, 2005):** the current index links no 2005 SitRep, so `coverage.json` sets the HC-02
  flag.
  - The publisher's archived routes (`http://www.oe.netl.doe.gov/hurricanes_emer/katrina.aspx` and `rita.aspx`)
    answer "No route to host", because the NETL host is gone.
  - The recorded mirror has both pages, in Internet Archive snapshots from 2006-09-22. The 42 SitReps they link
    were fetched as raw `id_` copies.
  - Each of the 42 is labelled `source: mirror` with its original NETL URL. That is the bead's allowed route for a
    range with no index link ("the same index with a fixture archived route holding them yields captured 2005
    SitReps"); it is not a substitution.
- **Redirects:**
  - energy.gov's 301→302 chains are recorded hop by hop.
  - PDF links on the alias hosts (`doe.gov`, `cms.doe.gov`, `energy.gov`) are fetched from `www.energy.gov`, the
    host they redirect to. Both URLs are kept.

## Why runs 1 and 2 were superseded

Both earlier runs wrote `Partial` rows to the side registry, which this run superseded. Their evidence is kept in
`superseded/`.

| Run | Status | Cause | Fix |
|---|---|---|---|
| `run-20261130T071851Z` | `Partial`, 12 missing | The Internet Archive refused bursts of connections, and the DOE alias hosts failed. | Mirror fetches are paced (`--mirror-delay`, 3 s) and retried with backoff. Alias hosts are retried on `www.energy.gov`. |
| `run-20261130T073241Z` | `Partial`, 1 missing | One mirror probe had a single attempt. | Mirror probes get at least five attempts. |

Neither fix changes what counts: a SitRep is still captured only when its bytes re-hash and its printed stamp parses.

## `SOURCE_GONE` for dead URLs, and the replay that shows it

The acceptance asks that "a dead URL logs `SOURCE_GONE` plus the mirror tried". In run 3, the dead NETL routes were
logged as `route_unresolved` followed by a separate `mirror_probe`. The literal `SOURCE_GONE` event was written only
for a dead index.

The capturer now writes a `SOURCE_GONE` event for every URL that stays dead, carrying the mirror lookup made for it:
- for a dead archived route, in the coverage loop;
- for a dead listed object, right after its `object_unfetched` record.

The mirror lookup is recorded and never substituted, and the index keeps its own single `SOURCE_GONE` row.
`test_bd_010.py` covers all three cases.

The row is `Captured`, so it is never rewritten, and the evidence for the fix is a live replay,
`supplementary/2026-11-30T080339Z/`:
- it logged `SOURCE_GONE` for `katrina.aspx` and `rita.aspx`, with mirror snapshots `20060922212316` and
  `20060922212640`, and `substituted: false`;
- its 247 fetched objects are byte-identical to the row's (`identical: true`);
- only the generated SitRep metadata file differs;
- its check output equals run 3's.

## Digests

| Object | Digest |
|---|---|
| WK0-07 manifest (248 files) | `blake3:a1d5e5ea2953451b5fdfd089fdec9257cf575d919b6710c835776ff50b3f7bd4` |
| SitRep metadata (`sitreps.jsonl`, 222 records) | `blake3:27a6c104c441db029596bb316a3d676a1ed260c4eb6592382ea4dd27518aab7a` |
| `check_output.json` (exit 0) | `blake3:be59ba60282a315c4ee9a94e3cea5c946890215fc29d0ebdbf9e7d3c17712819` |
