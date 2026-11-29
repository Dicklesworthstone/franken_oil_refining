# P2R owner items, slice R2

Each item has its fail-closed default applied in the beads. People appear by role only.

| Item | Default applied | What the owner must decide | Beads |
|---|---|---|---|
| OPEN-OWN-05 / OPEN-OWN-12: `board_show` for a principal that is not a registered internal principal (R2-36; T5_2 question 4) | §41.5 default: the board is private (OPEN-OWN-12) with internal rows only (OPEN-OWN-05). A non-internal `board_show` refuses 301 `board_not_public` (exit 7, fixed length, no row count, never an empty board in its place); the fix names the owner ruling. | Whether and when any non-internal principal (a pilot tenant, reviewer or the public) may read the board, and which rows; until then the refusal stands. | BD-183.1 (`forl-arena-1-8it7`) |
| DC-PRA (price-reporting submissions) bar (R2-44; T5_3 question 2) | §44.6 default: DC-PRA is A0-barred, so no grant can name it and a submission refuses 304 `no_grant`; a stale `HA-ATS-OPERATOR` row refuses 304 `authority_row_not_current`. | Whether the owner and counsel lift the bar, which would let the ProductMarketer seat hold DC-PRA as A2-draft only (§44.6). | BD-270.2 (`forl-mx3l-2-5389`) |
