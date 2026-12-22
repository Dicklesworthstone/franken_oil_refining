# RC-09.1: the gym contract compared with the native world

The comparison is `docs/delivery/gym_contract_map.md`. `map_check.json` is the output of `scripts/e2e/rc_09_contract_map.sh`, which reads
the contract's source and the map and fails if a public item has no row, two rows or a stale one.

| Criterion | Where it is shown |
|---|---|
| Every public item has a row and a verdict | `map_check.json`: 69 items, 19 exact, 32 convertible, 9 unavailable, 9 in conflict |
| Each conflict has a proposed resolution with its cost on both sides | The map, proposals P1 to P7. Every conflict row names its proposal |
| The BD-140 owner has answered every proposed change, or it is listed as open | BD-140 has no assignee. P1 to P7 are listed as open in the map and in a comment on BD-140 |
| Every refusal the runner needs has a registered raiser or a line in RC-08's packet | The map, R1 to R5. Only 903 lacks one for `forl-world`; it is in `docs/owner/wk0_rulings.md` as a question for the owner |

The comparison was tested by writing the runner from it (RC-09.2). It needed one change to the world, which the map had predicted (W1), and
none to the contract. One thing was missing from the map: an order without an expiry or an escalation trigger refuses 711, which
`forl-world` may not raise. That is R5 now.

What this does not show:

- That the contract is right. The map says where the two differ, and seven proposals wait for whoever takes BD-140.
- That a verdict is correct. The script checks that each item has a row; the verdicts were made by reading.
