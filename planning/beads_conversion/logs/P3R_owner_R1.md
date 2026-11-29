# P3R owner items, group R1

Each item has its fail-closed default applied in the beads (principle 7). People appear by role only. The rulings are
in `P3R_rulings_R1.md`, and the errata are in `P3R_errata_R1.md`.

| Item | Default applied | What the owner must decide | Beads |
|---|---|---|---|
| OPEN-OWN-18 (with OPEN-R1-04) as it bears on BD-248.2's production packs whose rows carry C0 element amounts (P3 C05 question 7; P3R-R1 ruling 45) | Stricter reading (principles 7 and 8): the §62.1 registry lock also reaches a production pack whose rows carry C0 element columns. Such a pack meets BD-059's 304 `freeze_without_ruling` at BD-248.2's emit until OPEN-OWN-18 and OPEN-R1-04 are both ruled. A pack whose family carries no C0 columns proceeds under G-M3-MATDB's own conditions (OPEN-OWN-02 and OPEN-OWN-04). BD-248.1's frozen inventory records, per family, whether its rows carry C0 element columns, so a later ruling applies without a re-freeze. Dry runs in `Scratch` are not reached by the lock. | Whether OPEN-OWN-18's scope ("No frozen schema or durable C0 receipts", §69.4) covers production packs carrying C0 element amounts, or only durable schemas and receipts. If it does not, BD-248.2's `c0_pack_freeze_304` case is dropped and those packs wait only on OPEN-OWN-02 and -04. OPEN-R1-04's ratification is the lead role's (P1 G01-Q9; its row is in `registries/owner_rulings.toml` per P3R-R1 ruling 16), not the owner's. | BD-248.1 (forl-packs-1-zvf0), BD-248.2 (forl-packs-2-5p30); the guard is BD-059 (forl-ssfreeze-o4q) |
