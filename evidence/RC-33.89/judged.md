log:study
# RC-33.89, judged

The rule was stamped at 16:48:49 UTC on 27 December 2026 and the expectation at 16:48:50, both by DigiCert and FreeTSA. All results below come from commit `4d7d5d5c9b60d7edb07653ee59eeb0c0d5869efa`, on x86-64 and on aarch64, but for the 216 hours in judgment 5, which ran on a draft with the same refinery.

| Judgment | Found | Allowed | |
|---|---|---|---|
| 1. The site closes in each of the 24 hours | Open by 10.9 to 13.7 W while 353 to 434 MW burn, at most 3.2e-8. Of the named lines, in 100 of what burns: steam records at most 0.086, warmer air 0.059, the fuel's warmth 0.093 | 1e-7 of what burns; each kind of named line 0.1 in 100 | HOLDS |
| 2. A second calculation without FORL's code | 2,784 numbers of 24 hours: each line within 1e-9 of what burns, each exchanger's heat within 2.7e-9 and its approach within 1.4e-8 K, each duty within 8e-9; what the trays say of their two heaters lies within 0.14 in 100 | 1e-6, duties as the rule's table says | HOLDS |
| 3. Only what may move moves | 284,064 numbers stand in both days. Outside the rows that may move, 1,597 move by a hair within the rule's limits and none by more. The heat of all fires is the same within 5e-15 | nothing else | HOLDS |
| 4. Day and year on x86-64 and aarch64 | The same bytes: day `f1780db7…`, year `12d891b5…` | the same bytes | HOLDS |
| 5. The month keeps its money and its choices | 100 months for six managers and 100 proofs: no field of money moved, only the power left and the digests. 172 of 172 settings run, and none of 216 hours is refused that ran before | nothing but power, heat and digests | HOLDS |

Judgments 1 to 3 had been seen before the stamp, and rule and expectation say so. So only 4 and 5 were open, and both were expected to hold.

No plant judges any of this, and no level in docs/twin.md rises. A closed balance proves that each heat has a giver and a taker. It does not prove how much it is.
