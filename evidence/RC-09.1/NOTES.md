# RC-09.1: the gym contract compared with the native world

The comparison is `docs/delivery/gym_contract_map.md`. `map_check.json` is the output of `scripts/e2e/rc_09_contract_map.sh`, which reads
the contract's source and the map and fails if a public item has no row, two rows or a stale one.

| Criterion | Where it is shown |
|---|---|
| Every public item has a row and a verdict | `map_check.json`: 69 items, 19 exact, 32 convertible, 9 unavailable, 9 in conflict |
| Each conflict has a proposed resolution with its cost on both sides | The map. Eight conflict rows name one of the proposals P1 to P7, and `WorldRunner::apply_checked` names W1, a change to the world that has landed |
| The BD-140 owner has answered every proposed change, or it is listed as open | BD-140 has no assignee. P1 to P7 are listed as open in the map and in a comment on BD-140 |
| Every refusal the runner needs has a registered raiser or a line in RC-08's packet | The map, R1 to R5. Only 903 lacks one for `forl-world`; it is in `docs/owner/wk0_rulings.md` as a question for the owner |

The comparison was tested by writing the runner from it (RC-09.2). It needed one change to the world, which the map had predicted (W1).
No type or method of the contract changed; its crate now re-exports `forl_types::Refusal`. The runner showed where the map was wrong or
silent, and the map now says what the runner does: an order without an expiry or an escalation trigger refuses 711 (R5); a token that
was not delivered is refused by `forl-world` itself (R2); a wake set does not say why a seat woke; `close_period` refuses before it reads
its key; the contract does not say how often a standing order's rule runs; a clock wake that cannot come is refused; and after a failed
restore the two methods that cannot refuse answer as if no season were open.

Another session read the map against the contract and the runner, asked for one correction (the row `AgentMove::Order`, made in
`2f1bcd3b`), and then agreed to the close.

What this does not show:

- That the contract is right. The map says where the two differ, and seven proposals wait for whoever takes BD-140.
- That a verdict is correct. The script checks that each item has a row; the verdicts were made by reading.
