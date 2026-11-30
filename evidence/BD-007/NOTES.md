# BD-007 evidence: the 2023 NEI (SRC:EPA-17), snapshot WK0-04

Status: **Partial**. Row `WK0-04` is in `registries/archive_snapshots.toml`, merged from a side registry with
`forl_archive.py merge`, so the parallel captures stayed separate. The named check, "archive manifest evidence check",
exits 5. Four TSD objects are documented missing, and each one has a `SOURCE_GONE` record plus the mirror that was tried.
Nothing was substituted or fabricated. The bead stays open: whether documented-missing *conditional* objects still
count as Captured is the owner's gap-rule item (decide-by 2026-12-24). No gate qualification is claimed.

## Runs

The archived bytes were identical in all three runs: 276 objects, 483,781,986 bytes, manifest
`blake3:ef06542301cb5c85dfbcfa31896b28ca1594374965e82b3822b002b50a3ec304`, and 0 mismatches when every object was
re-hashed. Every run declared the budget cores 1, memory 8 GB, wall 150 min. The runs differ only in the capturer
version, which improved how missing objects are reported.

| Run | Start (UTC) | End (UTC) | Capturer BLAKE3 | Missing | Notes |
|---|---|---|---|---|---|
| 1 | 2026-11-30T07:18:48Z | 07:43:51Z | `252d06a7…` | 5 | Its outputs were preserved in `superseded/run-20261130T071848Z/` |
| 2 | 07:46:51Z | 08:41:41Z | `28662c07…` | 4 | Dropped run 1's false "missing" `TSD/true`, an HTML attribute value the run-1 link parser had read as a URL; superseded run 1's Partial row (same manifest) |
| 3 | 08:45:45Z | 09:18:21Z | `97f8c11f…` (committed in f8737bb) | 4 | Added the `SOURCE_GONE` plus mirror receipts; superseded run 2's row (same manifest) |

## Documented-missing objects

All four are documentation (TSD) objects. Both required point files are present, and the CRCs of their zip central
directories were verified:

- the facility-process by-region zip: 11 members;
- the SMOKE FF10 point flat file: 1 member.

| Object (under `gaftp.epa.gov/air/nei/2023/doc/TSD/`) | HTTP | Wayback (`available` API, timestamp 20261127) |
|---|---|---|
| `ICI-references` | 404 after 4 attempts | no snapshot (`closest: null`) |
| `figures/Section-4/image1.png` | 404 | no snapshot |
| `figures/Section-5/image1.png` | 404 | no snapshot |
| `figures/Section-6/image1.png` | 404 | no snapshot |

`ICI-references` is a broken link on EPA's own TSD page: the page links to it without an extension, and the
`ICI-references.html` page it means was archived (46,742 bytes, `blake3:4ac5a0b3…`). The three `image1.png` figures
are referenced by the TSD book but are not on the server.

## Evidence files

| File | BLAKE3 |
|---|---|
| `capture.jsonl` (append-only, 865 records over the 3 runs) | `4dc0a46a6265f73613603fde8e7131b497c296fc9ec999dd3861037521656780` |
| `scoped_list.jsonl` | `6c2d54df72e06faf3e532c6139b6e72cb4f6e398b286b40bdfed0d5604e75372` |
| `manifest.blake3` | `de275b62b0e4d368a1fcd83935c4082ea0d6622b791f4b33cb78fe47b0b964ed` |
| `check_output.json` (side registry, written by the e2e run) | `6c42d8fbe50d6ec828e8447f51c0f4465304b4578fcf402756b716923f720795` |
| `check_output_main_registry.json` (rerun after the merge) | `6c42d8fbe50d6ec828e8447f51c0f4465304b4578fcf402756b716923f720795` (identical) |

The check reports:

- `objects_rehashed` 276 and `objects_type_verified` 276;
- `index_count` 280, matching `index_count_rederived` 280;
- `arm_00a: fail`, because the row is Partial;
- `arm_00b_gap: true`, because the `stores` that would satisfy arm 00b are BD-289's work.

The terms snapshot is `blake3:5fa49d76…` (EPA disclaimers page). The rights link is Appendix I `SRC:EPA-17`, Rights
`A/RA`; its `sources.toml` row is pending BD-035.

## What would close the bead

Either of two things:

- an owner ruling that lets a documented-missing conditional object (a `SOURCE_GONE` with its mirror tried) count
  toward Captured;
- EPA restoring the four objects, followed by a replay.

Under arm 00a's fail branch ("`SOURCE_GONE` plus mirror; never fabricate"), the present row is already the truthful
fallback.
