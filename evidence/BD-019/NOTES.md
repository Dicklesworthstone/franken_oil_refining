# BD-019: "already answered" watch list, WK0 readout

Recorded 2026-11-30. `docs/delivery/watch_list.md` (BLAKE3 `82667ed5d161f2034a5a76695dfc73c5b5f304d666caf8a9c3b40b1a9e14c1a6`)
holds the five watch items, the fire condition and the re-check procedure. Check: `python3 scripts/delivery/watch_list.py check`
(output `ea355c41e1cfe4da4a14b9d05b1b542d1d671d928f1ba2549071151f86d33447`); `verify-pages` recomputed 9 stored pages;
tests `python3 scripts/delivery/test_bd_019.py` (20 tests, OK); e2e `scripts/e2e/bd_019_watch_list.sh`.
Page locators and digests: `pages.jsonl` (`49b13dea...`); the WK0 readout row is in `readout.jsonl`.

## Verdict

WK0 readout: **does not fire** for all five items. The scope was one bounded public web search per item plus ten fetched
pages. This is absence after a bounded search, not proof. The measured verdict does not block the WK0 exit and decides no
gate or kill. The readout appends one row per e2e run; the latest is the current one.

## Caveats

- The BCG publication page returned HTTP 403, so it is marked `stale` and was not read; its claim rests on a search
  result summary. Re-read it at the BD-104 check.
- The Honeywell launch date 2026-10-27 is the plan's; the captured pages show October 2026 only. The vendor value figures
  quoted by search results were not found in the captured text and are not repeated in the list.
- The keyword scans (no hits for sealed, scoring, uncertainty, assay) are a coarse test on landing pages and abstracts,
  not a reading of full vendor documentation. Vendor statements stay `[U]`.
- The two planted systems in `tests/fixtures/bd_019/` are fictional and exercise the fire rule only.
