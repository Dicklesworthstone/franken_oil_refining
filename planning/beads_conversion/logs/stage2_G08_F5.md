# Stage 2 · G08 fork F5 (BD-340, BD-185, BD-186, BD-187) · report saved by the lead

| BD | br id | non-empty lines | children | structural |
|---|---|---|---|---|
| BD-340 | forl-giveaway-70iw | 254 | 0 | none |
| BD-185 | forl-claim1-mxwg | 215 | 0 | none |
| BD-186 | forl-killpair-am6c | 179 | 0 | none |
| BD-187 | forl-q001-q8kt | 242 | 0 | none |

## Plan inconsistencies
1. BD-185's §72.7 cell says "Produces FIRST-CONTRAST (§70.5 predicate)". §70.5 has no such row; the predicate is the
   §66.4 "First contrast" row (the §70.17 index uses the key FIRST-CONTRAST). The §66.4 row is used.
2. G-GYM-02 (BD-168) needs the §38.7 crude-substitution contrast (BD-185) as its M1 legitimate positive contrast
   (§36.5 arm 3), but the order is BD-168 → BD-169 → BD-185. An edge BD-185 → BD-168 would be a cycle; the record is
   offered as evidence and flagged.
3. BD-175 (BET-03) depends only on BD-159 and measures "the declared class", while the named class is fixed by
   BD-185's StudyDecl. BD-186 checks that the two class digests match (Pending on a mismatch). No edge was added.
4. Rounding only: §20.6 "about 126 paired days", "≈ 4.6 … ≈ 9.1–22.8" versus §38.5/§66.9 125.58, 4.56 and
   9.11–22.78. The exact figures are used.

## Open questions for the lead
- Lane and α budget for BD-185's scored run: dev seasons disjoint from the pilot, or a confirmation sub-block?
- BD-186's fallback "fresh BD-183 confirmation block": does it spend the internal G-Q001 campaign's α?
- OCs: none for G-GYM-12 (§38.9 does not tabulate it) or KILL-GYM-PAIR (§67.1 requires one); none for
  FIRST-CONTRAST or G-Q001 until σ is measured. Marked [U], computed in each StudyDecl before the run.
- BD-340: the tolerance for "σ_diff differs from $40k/d", the plausibility band for b and the placebo equivalence
  band are not stated (guidance offered).
- G-Q001's negative control ("a negative control where the LP is known to lose") names no family.
