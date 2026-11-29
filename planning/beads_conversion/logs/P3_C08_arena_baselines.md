# P3 · C08_arena_baselines

Polisher log for round P3, slice C08_arena_baselines (31 refs). Rewritten descriptions are in
`planning/beads_conversion/desc_P3/<ref>.md`. Each rewrite was applied with `br update --description-file …
--if-unchanged <updated_at>`, plus `--acceptance-criteria` when the AC changed. No row in `logs/P3_requests.md`
targeted only this slice; the shared P3-C01 row for BD-183.1 is applied and marked.

## Changes

| Ref | br id | Change | Class |
|---|---|---|---|
| BD-168 | forl-g-gym02-wb1q | New edge → BD-184 (P2R R3 rule: a bead that freezes a `StudyDecl` and refuses 715 blocks on the endpoint; here the dev-lane `StudyDecl`, arm 3's OC and the lever-power `SigmaReceipt`). Inputs line names BD-184. Label `crate:forl-arena` added. | structural |
| BD-284 | forl-g-mkt05-mi4q | New edge → BD-184. Fails closed: a missing tolerance, search budget, cycle bound, LP scope or seed count refuses 715 `study_parameter_undeclared`; a missing stochastic-search OC [U] refuses 715 `operating_characteristic_undeclared`; the deterministic cycle search has P(pass) 1/0. New AC item, 2 tests, refusal line. Labels market/rulebook/vv added. | structural |
| BD-338 | forl-f10readout-x0s2 | New edge → BD-184. The segment table (families, lead classes, primary baseline, minimum denominator) is frozen before the first F10 registration; a late table is refused (510 `registration`, marked Guidance). A missing denominator or baseline refuses 715 `study_parameter_undeclared`; a missing KILL-RET-LEDGER OC [U] refuses 715 and the kill stays Pending. New AC item, 3 tests, refusal line. Labels calib/archetype/gym added. | structural |
| BD-359 | forl-xt02-8q3j | New edge → BD-184. Inputs line covers the validator, the 715 raiser and 705 `studydecl_not_frozen`. | structural |
| BD-364 | forl-xt07-mjpj | New edge → BD-184. Fails closed on decision set, ranking bound, margins, `min_effect`, error budget and entitlement (715 `study_parameter_undeclared`), and on the statistical-arm OC (715 `operating_characteristic_undeclared`). New AC item, 2 tests, refusal line. The header's plan priority is corrected from P2 to P3, the §72.7 value; br already had P3. | structural |
| WP-M1-10 | forl-wp-m1-10-0gd | Refusals gain 705 `lineage_mismatch` (R2-38), 713, 802 (emitted by forl-arena) and 301 `board_not_public` (R2-36). New list of out-of-WP `StudyDecl` consumers: the R3 edges BD-177/178/181/182/136 → BD-184, BD-177/181 → BD-183, and the five P3 edges. The critical path is updated, with chain lengths measured in br (BD-185 43, BD-187 45, BD-213 50 through BD-202), so the new edge does not lengthen M1. | substantive |
| WP-M2-01 | forl-wp-m2-01-hq8 | The lane's i counts the candidate lineage (R2-38). The 10% run-out selection (§37.3, quoted) is served by BD-214 and audited by BD-216, which is owned by forl-marks and does not import forl-arena. Confirmation-row admission covers 716/718/712/802, plus 705 subcases and 301. The P3 edges to BD-184 are noted. A success criterion is added. E2E steps 1–2 now cover rename (α₃), 705 `lineage_mismatch`, `RunoutSelection` before results, and `AuditCostColumns.runouts`; a `study` log profile is added. | substantive |
| BD-163 | forl-marks-o3bu | G-GYM-04's M1 market-mark admission arm is made explicit: the suite is the arm, and an M1 dimension's `AdmissionId` is minted only from a passing arm run, else 716 (stricter reading, principle 8). New tests: `drain_restore_across_demand_shock`, `shortage_only_stockout_planted` (the §66.5 planted defect had no test), `m1_admission_arm_mints_record`. New AC item and e2e step 4a. | substantive |
| BD-183 | forl-arena-eiha | M1 refusal list, CONTRACT AC and failure modes gain 705 `lineage_mismatch` and 301 `board_not_public`. `acceptance_lineage_alpha` asserts 705 `lineage_mismatch`. | substantive |
| BD-183.1 | forl-arena-1-8it7 | Admission step (2) names BD-163's arm-minted `AdmissionId`. Step (4) names BD-216's `MarkAuditFreeze`/`KillGymMarkReview` records (run-time input, no edge). The 712 test plants a freeze and then a review. P3-C01 request applied: `check-caps` (L-3) is owned by BD-042, with its INV-TIME-06 scope. | substantive |
| BD-183.2 | forl-arena-2-41ns | The α ledger is keyed by lineage (R2-38), with a 705 `lineage_mismatch` AC, failure line and test. Run-out selection and stream tags are reserved in `block_key` for M2 (§37.3; the M1 slice mints none), with test `runout_tags_reserved`. | substantive |
| BD-185 | forl-claim1-mxwg | Confirmation goes through BD-183.2's grow-only ledger on the battery BD-183.1 serves. Adds 705 `lineage_mismatch`, server-executed allocation, and no confirmation lane verb (§41.5). Tests `confirm_commit_lineage_mismatch_705` and `no_confirmation_lane_verb`. Guidance: the placebo arm spends no α_i. | substantive |
| BD-186 | forl-killpair-am6c | BET-03 mapping (R2-37): NotFired iff Supported. A missing confidence level, interval method or cluster count refuses 715 `study_parameter_undeclared` and the kill stays Pending. 2 AC items; tests `confidence_level_undeclared_715` and `bet03_mapping_consistent` with (R̂, L) pairs (25,21), (25,15), (12,8). | substantive |
| BD-187 | forl-q001-q8kt | The stale "§72.5's longest chain runs through it" is replaced with the quoted chain (via BD-213). Adds 705 `lineage_mismatch` with test and failure line. Labels gym/baselines added. | substantive |
| BD-214 | forl-confirm-5d5e | Lineage continues from M1 (R2-38), with both 705 subcases. Run-out service added (§37.3/37.5/37.9): keyed `RunoutSelection` committed before results, ids withheld until campaign close, BL-LP continuations on reserved streams, 717 on cross-use, spend in `AuditCostColumns.runouts`. TOST, freeze and kill stay in BD-216. Confirmation-row admission covers published, mandate, 716, 718, 712, 802 and not-powered. 3 AC items, 8 tests, e2e step 4a, seal/study log fields. | substantive |
| BD-215 | forl-g-gym05-2ff8 | Each stub campaign is its own `CandidateLineage` (R2-38). A design check requires R distinct lineage digests. Planted defects: a single-lineage stub, and a relabel that resets i. New AC item, test `campaign_is_lineage`, e2e step 2, and a lineage digest in `campaigns.jsonl`. Label `crate:forl-vv` added. | substantive |
| BD-216 | forl-g-gym04-1vo0 | Quotes the §37.3 audit draw and §60.3 layering. Audits exactly BD-214's committed selection. Underpowered 10% draw refuses 715, else Untested. Append-only `MarkAuditFreeze`/`KillGymMarkReview` records are what 712 reads. 4 AC items, 5 tests, e2e and `freeze.jsonl`. Labels marks/vv added. | substantive |
| BD-219 | forl-bet04-comp | A class holds only if the seed-clustered one-sided upper bound of R at the declared level is ≤ 0.5 (a point estimate alone never holds). Confidence, interval method, seed count, window rule and R_alt are fail-closed (715), and so is the OC (715). New AC item, 2 tests, refusal line. Labels gym/recon/vv added. | substantive |
| WP-M4-06 | forl-wp-m4-06-8u9 | BD-364's new edge to BD-184 is recorded; the e2e step 5 cross-track check gains 715 `study_parameter_undeclared` for BD-364. | marginal |
| BD-184 | forl-studydecl-wn4s | Outputs list the five P3 consumers and the transitive ones (BD-169 via BD-168; BD-215/216/218/219 via BD-214). | marginal |
| BD-217 | forl-credfix-1wgi | br priority P2 → P1 (`br update -p 1`), with a br comment. Reason: it blocks P1 beads BD-284 (scoped M2 exit gate) and BD-330 (plan P1) with BD-330.1–.4, a priority inversion; the header keeps plan P2. Labels contract/rulebook/market added. | marginal |
| BD-340 | forl-giveaway-70iw | "Submission i in campaign `CMP-<seq>`" now reads "on the candidate lineage" (R2-38); the plan quote above it is unchanged. Labels gym/recon/tankage added. | marginal |
| BD-218 | forl-iw26-5kel | Owner-crate labels gym/vv added (R2-24). | marginal |
| BD-221 | forl-gfa-8tpm | Owner-crate labels fa-bridge/vv added (R2-24). | marginal |
| BD-285 | forl-g-thermo2-qsiv | Owner-crate labels thermo-bridge/vv added (R2-24). | marginal |
| BD-329 | forl-seedpk-xi3l | Owner-crate labels matdb/vv added (R2-24). | marginal |

Structural commands, run from the project root with `RUST_LOG=error … --lock-timeout 60000`:

- `br dep add forl-g-gym02-wb1q forl-studydecl-wn4s`
- `br dep add forl-g-mkt05-mi4q forl-studydecl-wn4s`
- `br dep add forl-f10readout-x0s2 forl-studydecl-wn4s`
- `br dep add forl-xt02-8q3j forl-studydecl-wn4s`
- `br dep add forl-xt07-mjpj forl-studydecl-wn4s`
- `br update forl-credfix-1wgi -p 1`

Every edge was checked for cycles beforehand, and none was already transitive. `br dep cycles --json` is empty
afterwards. Edges not added:

- BD-169, BD-165: BD-169 already reaches BD-184 through BD-168, and BD-165's 715 is a manifest-load check.
- BD-215, BD-216, BD-218, BD-219: already transitive through BD-214.

## Reviewed, unchanged

- **BD-165** (forl-iw27-ruhh): IW-27 estimator. Its 715 is a manifest-load check, not a `StudyDecl` freeze, so it gets no BD-184 edge. Its γ convention and its owner of the omitted-tail bound agree with BD-163.
- **BD-166** (forl-base-gh0h): BL-ORACLE reads plant truth only through the evaluator-only `OracleProblem` (BD-140 type, BD-149.2 instance; G08-I13). The forl-baselines dependencies match §60.3.
- **BD-167** (forl-foils-kkky): foils are scoped to active levers. 715 `foil_out_of_lever_scope` is already present; nothing is stale.
- **BD-169** (forl-g-gym03-u82k): α is already keyed on the candidate lineage. It reaches BD-184 through BD-168.
- **BD-356** (forl-voiscaf-22yb): forl-voi scaffold. Its layering matches §60.3, and its consumers BD-359 and BD-364 now carry the BD-184 input.

## Plan errors (reported, not fixed)

1. **No M1 producer row for G-GYM-04's M1 admission arm.** §66.5 gives the phase as "M1 (admission arm); M2
   (market dims TOST); M4 (condition)", and the gate index says "Market-mark admission arm (from M1 …)". The §72.4
   producer table has only "| M2 shared | G-GYM-04 | BD-216 | Pass or registered scoped disposition |", and no M1
   row. BD-163 now treats the arm's result as an admission record (`AdmissionId`), not as a `GateRunRef`.
2. **BD-217's plan priority is below its consumers'.** §72.7 has "| BD-217 | 2 |" while its consumers have
   "| BD-284 | 1 |" and "| BD-330 | 1 |". br is now P1, and the plan row is left as it is.

## Questions for the lead

1. **Should BD-183.1 be split?** It carries about 9 deliverables: serving with 709, lane enum and dev lane, 713,
   admission 716/718/712/802, 301 board privacy, 605 cache reuse, the per-entry record, the INV-GYM-08 guard and
   check-caps. I left it whole because the binding rulings (G08-I12, G08-I16, G08-I27, R2-36) and several consumers
   (BD-163, BD-216, BD-214) cite BD-183.1 by name. Should it split into a serving/lanes child and a board-admission
   child?
2. **How should a straddling BET-04 interval read (BD-219)?** I applied the stricter reading: a class holds only
   when the upper bound is ≤ 0.5. Should a straddling interval (R̂ ≤ 0.5 < upper bound) read Falsified, or
   Inconclusive as in the BET-03 three-state mapping (R2-37)?
3. **Should BD-217 stay at br P1 or return to plan P2?** P1 fixes the inversion that bv reported.
4. **Should there be a `G-GYM-04:M1` `GateRunRef`, and who produces it** (plan error 1)? Today BD-163 mints
   admission records from the arm.
5. **Is BD-168 → BD-184 acceptable against the WP order?** The edge runs from WP-M1-08 to WP-M1-10, which reverses
   the WP order. It is acyclic, and the M1 exit chain is unchanged at 50 edges through BD-202.
6. **What refusal code should a late KILL-RET-LEDGER segment table raise (BD-338)?** The plan names no code; the
   bead uses 510 `registration` as Guidance.

## Requests appended to `logs/P3_requests.md`

- **WP-M1-01** (forl-wp-m1-01-8cm): the gym-contract line should name the declaration-only `AttributionDecl`.
  `AttributionColumns` is forl-arena's, assembled by BD-183.1 (§60.3; G08-I12; R2-55).
- **BD-240** (forl-leader-eceu): name BD-216's `MarkAuditFreeze`/`KillGymMarkReview` as the input behind 712, add
  edge → forl-g-gym04-1vo0 (acyclic) and a freeze/review test.
- **P3-C01 row (BD-183.1 part)**: marked `APPLIED P3-C08_arena_baselines for BD-183.1`.

## Checks

- `br dep cycles --json`: `{"cycles":[],"count":0,…}`.
- `python3 planning/beads_conversion/check_br.py --ids <31 refs>`: errors 0. No warning names a slice bead.
