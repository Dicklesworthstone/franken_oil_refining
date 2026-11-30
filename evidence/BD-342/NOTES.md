# BD-342: OPEN-DATA-02 counsel packet

Recorded 2026-11-30. The packet is `docs/counsel/open_data_02.md`, rendered from `registries/open_data_02_rows.toml`
(45 rows, `SRC:ST-01`..`ST-45`, TCEQ, SCAQMD, BAAQMD and CEC first). Check: `python3 scripts/counsel/open_data_02.py check`;
e2e: `scripts/e2e/bd_342_counsel_packet.sh`; tests: `python3 scripts/counsel/test_bd_342.py` (27 tests, OK).

Digests (BLAKE3): packet `5004a1bc39cbb460842eb68351145e6388b9ac902ea0b82a899d4ebdbadd7f62`; source
`2d7ede5d894a7a96d23d6106f09ccb954d2b6abe390ac9f707267e7f2d6a86bd`; check output
`3bc526f1665c3d8e250fe809743c9b3400c2682e7a678c37d8f631bd7da32d35`; the 45 terms-snapshot digests are in
`terms_snapshots.json` (`4c3dadb2...`) and `packet.jsonl`.

## What the snapshots are

Stored outside git in the archive intake (`bd342/<blake3>.bin`). 32 rows hold a publisher terms page, 9 hold the row's
own dataset page (no usable terms page was reachable, for example CARB's disclaimer page returned HTTP 403 or 404 to
the generic client), and 4 hold a capture-failure record (`ST-42` NJ, `ST-43` MN bot wall, `ST-44` and `ST-45` which
the catalogue gives no single URL). Failure records are digested, never omitted. Several rows of one publisher share
one snapshot digest. An earlier capture run left unreferenced blobs in the intake; they are harmless.

## Not done: needs the owner

- Delivery to counsel: `delivery.jsonl` holds `packet_delivery_pending` (role, UTC, packet digest, `delivered: false`).
  Pending: needs the owner (delivery lead), not done. No counsel contact, receipt or decide-by date exists. Each row's
  decide-by is tied to a public activation but has no calendar date; the delivery lead sets dates on delivery.
- Counsel rulings: none. `rulings.jsonl` records 45 Pending. No row is cleared; no `PP` is set.

## Notes

- Public-product mapping is from section 52.6: unit-event monitor for `ST-17`, `-18`, `-21`, `-25`; compliance-credit
  tracker for `ST-10`..`-14`, `ST-32`, `-33`, `-35` (reading "CARB LCFS and cap-and-invest, WA, OR" as those rows).
- The counsel opinion digest in the cleared-row test fixtures is synthetic; it exercises the rule only.
