# BD-009 evidence: CSB completed-investigation corpus (`SRC:FED-14`), snapshot WK0-06

Crawled on 2026-11-30 (UTC) by `scripts/e2e/bd_009_csb.sh`. Declared budget: 3 cores, 2 GB, 300 minutes; video byte
budget 0, so video metadata only.

## Result

- **Status: `Partial`.**
  - The frozen denominator has **134 investigations**, and all 134 pages are captured.
  - 1,377 files in all (1,152,190,660 bytes):
    - 1,032 documents (report PDFs and recommendation status-change PDFs);
    - 170 linked pages (filtered recommendation tables and video pages);
    - 134 investigation pages;
    - 40 listing pages (20 completed-investigation pages and 20 recommendations-table pages);
    - the generated investigation index.
  - Six objects are unreachable at the publisher, so the row is never labelled complete.
- **Digests:**
  - manifest: `blake3:c8955edac653c1be21434e622c3f6ff954368e70fa8c26d61bf1daa0ab9ef628` (`manifest.blake3`);
  - the row is in `registries/archive_snapshots.toml`;
  - the investigation index (one row per frozen investigation, from captured bytes only) is in the intake, with its
    digest in the row's `investigation_index` field;
  - the evidence check output is `check_output.json`. Integrity passes; it exits 5 only because the row is Partial.
- **Two attempts:**
  - The first crawl (`capture.jsonl` and `denominator.json` at the top of this directory) lost three investigation
    pages to transient HTTP 500s: Imperial Sugar, Macondo, and Valero McKee Refinery.
  - The crawler now retries each object five times. The second crawl, `supplementary/2026-11-30T034506Z/`, captured
    all 134 investigation pages and superseded the Partial row. A Captured row is never rewritten.
- **Intake:** `file:///Users/Shared/forl-archive/intake`, shared with WK0-10. It is the one operator-owned, non-scratch
  copy; the two durable stores are BD-289's work, after OPEN-DATA-03.

## The six unreachable objects

| Object | At the publisher | Internet Archive mirror |
|---|---|---|
| `/recommendations/?F_InvestigationId=36` (one investigation's recommendations table) | Redirects to CSB's 500 page | 2017-11-11 copy kept |
| `/assets/1/20/2009_American_Communities’_Right_to_Public_Information_Act.pdf` | Rejected by CSB's URLScan filter (the `’` in the name) | 2022-10-11 copy kept |
| `Status_Change_Summary_Gov_&_Legis_WA_(Tesoro_R7)_O-ARAR1.pdf` | Rejected by URLScan (the `&` in the name) | None |
| `Status_Change_Summary_OSHA_(Hoeganaes_R1&R2)_C-RS_superseded.pdf` | Rejected by URLScan | None |
| `Status_Change_Summary_OSHA_(Hoeganaes_R1&R2)_C-RS_superseded1.pdf` | Rejected by URLScan | None |
| `Status_Change_Summary_WA_L&I_-_DOSH_(Tesoro_R9)_O-ARAR1.pdf` | Rejected by URLScan | None |

The site's own filter blocks these links whichever way the name is encoded, so no client can reach them. The mirror
copies are in `supplementary/wayback-2026-11-30T043301Z/`, kept with their provenance and not counted in WK0-06.

## The gap rule (ADR-030, ruling E), applied 2026-12-22

`gap_rule/second_client.jsonl` has one row per missing file: the capture's own failure, what curl got on 2026-12-22, and
the Internet Archive copy if there is one. All six fail for
both clients (five HTTP 404, one HTTP 500), and two have an Internet Archive copy.

- The row in `registries/archive_snapshots.toml` stays `Partial` and still lists every missing file. `gone_record` and
  `gone_record_blake3` point to the proof, and an edited proof refuses 505.
- Arm 00a accepts such a row as `gone_files`. It is never counted as archived whole.
- `gap_rule/check_output.json` is the named check over the whole intake after that: every object re-hashed, exit 0.
- `scripts/archive/second_client.py` wrote the record. A refusal (HTTP 401, 403, 429) or a timeout never counts as gone.

## Notes for consumers

- **Rights:** the terms snapshot is CSB's Disclaimers page, which has no copyright or reuse statement. The rights link
  is the Appendix I `A/RA` row until BD-035 or BD-375 records the source row. Capture needs only `Fetch` and `Retain`.
- **No base rates:** CSB picks what it investigates, so this corpus is for mechanism discovery, drill scenarios and
  hindcasts. It must never be used as an occurrence denominator or a base rate (FE-40).
- **Videos:** CSB's videos are YouTube embeds. Their pages and embed URLs are captured as metadata; no video bytes
  were kept, because the budget is 0.
