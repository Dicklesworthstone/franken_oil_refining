# P2 polish log · T3_claims_calib_tracks_1

Theme: the claim and calibration machinery from M0 to M6. It covers:
- claim lanes;
- `ForecastRegistration` with two verified RFC 3161 receipts (`SingleTsaPlusGit` is never counted; an unverifiable CMS
  signature fails closed);
- one decoder and admitter (`forl-ingest`'s `forecast_ledger`);
- the §10.6 `CalibrationMonitor` (threshold derived from `monitor` and `alpha`, never stored: 1/α single, 2/α per score
  for the two-score sequential PIT; an alarm demotes and never qualifies);
- forl-calib as the single runtime `fs-eproc` importer for e-processes and confidence sequences;
- `TransferValidation` (type in forl-claim at M0, records admitted by forl-calib from M2, TV-1..TV-5);
- the ADR-029 track rules (a G-XT gate blocks only its own track's claim, is observed at the exits and never blocks
  one), with the post-erratum §70.17 index wording.

Reviewed 33 refs (7 WP epics, 26 beads); changed 33 (structural 1, substantive 29, marginal 3). New description texts
are in `planning/beads_conversion/desc_P2/<ref>.md`. Every write used `br update --if-unchanged <updated_at>`; none
conflicted, and each bead was re-read after the write to confirm that its description and acceptance criteria match
the file. One blocking edge was added. `br dep cycles --json` is empty after it (`{"cycles":[],"count":0,...}`).
`check_br.py --ids <33 refs>` reports 0 errors and 0 failing descriptions (26 plan beads checked). Its warnings are
global; the two that touch this slice (BD-050 → BD-086 and BD-050 → BD-073.4) are lead-decision edges held in br only.
Each of the 26 plan beads quotes its current plan acceptance (checked against `plan_tool.py card`).

## Requests file

- **Lead row** (BD-086 inputs and br-only edges): applied for this slice and marked. BD-050 lists BD-086 and BD-073.4
  as held in br only, and BD-049 does the same for BD-062.
- **Generic row** ("any bead whose verbatim plan acceptance changed in P1"): applied and marked. BD-047 and BD-051 had
  stale quotes and were refreshed (`PublicObserved` `Observation`; `Assertion{origin}`). The other 24 plan beads match.
- **Rows aimed at this slice from other slices:** none.
- **Rows appended for outside beads:** none. I drafted a BD-014 request (state the §10.2 TSA fail-closed rule, the [U]
  verifier crate and the `openssl ts` oracle), then dropped it because the live BD-014 already says all three.

## Changed beads

| Ref | br id | Change | Class |
|---|---|---|---|
| BD-367 | forl-xt10-y736 | **Edge added → BD-131** (forl-calib-osgl): the assurance arm measures the residual and emits `MonitorSpec`s with forl-calib (§45.11; §60.3 forl-policy deps "calib (M2 `assurance`, A10)"). Typed outputs, with a rule that monitors and the residual are measured or labelled. The loader key mapping is Guidance: wrong target or expired → 312 `policy_not_deployed`; stale, revoked or superseded → 304 `epoch_stale`. Adds 304 `custody_adr_missing` (OPEN-OWN-19) in ratification, a BD-131 Inputs bullet, a new AC item, tests (`loader_keys_by_case`, `monitor_spec_threshold_derived`, `residual_measured_or_labelled`, `production_key_refused`) and a refusal table with 902/919. | structural |
| BD-049 | forl-freg-5ou | §10.2 header and the TSA lead-decision paragraph quoted verbatim. Fail-closed token verification with `NotVerified{reason}`. The stale forl-vv text is replaced by the `forecast_ledger` layering. BD-062 is held in br only. New AC item for fail-closed receipts. Targets in forl-claim and forl-ingest. Eight new tests (unverifiable CMS, port/reference disagreement, nowcast, accuracy moves commit time, frozen cutoff, Sim axis, sole-caller lint). e2e, logging, 510/213 raisers updated; stale questions resolved. | substantive |
| BD-050 | forl-g-fcst-uja | TSA fail-closed rule; `TwoIndependentTsa` naming (Guidance); `receipts_verified` counts only `Verified`; admission through BD-073.4. Pure predicate in forl-claim, with the harness in forl-vv `vv-m0` reading through `forecast_ledger` (Guidance). BD-086 and BD-073.4 Inputs bullets. New AC item. Tests: unverifiable receipt, reads through `forecast_ledger` only, cutoff mismatch. The e2e always appends to `gate_runs.toml`. | substantive |
| BD-046 | forl-claim-gg2 | The `TransferValidation` type (§8.6 fields) and a pure `admits` check (Forecast/Counterfactual only; an `Observation` is refused by LN-1/202). forl-calib admission and versioning are from M2. Outputs BD-047, BD-366, BD-371. New AC item and three TV tests. Empty `LaneSet` → 208 `lane_set_empty`. 212 producer text. | substantive |
| BD-047 | forl-nl-g1j | AC item and verbatim quote: "relabelled as a `PublicObserved` `Observation`". Open question resolved. TV fixtures use BD-046's type. | substantive |
| BD-051 | forl-imported-v80 | AC item and quote: `Assertion{origin}`. e2e step 2 names 212 `lifecycle_transition_unevidenced`. Stale questions resolved. | substantive |
| BD-048 | forl-rights-seh | The §47.2 inconsistency and the 301-owner risk are marked resolved by P1 rulings. | marginal |
| WP-M0-03 | forl-wp-m0-03-p4p | Order of work adds the br-only edges BD-062, BD-086 and BD-073.4. TV type seam at M0. One `forecast_ledger` decoder and admitter; TSA fail-closed. e2e steps 5–6 extended. | substantive |
| WP-M1-05 | forl-wp-m1-05-ewi | Order adds BD-073.4 and BD-183.1. Where scoring lives (forl-calib rules; the forl-arena `forecast_ledger` scoring module). Consumers BD-160, BD-183.1/.2, BD-299.1–.3, BD-367. The `CalibrationMonitor` threshold rule verbatim. e2e steps 1, 2 and 5. | substantive |
| BD-131 | forl-calib-osgl | Monitor struct and §10.6 verbatim. Derived threshold: a stored `alarm_at` is refused with 902. Alarm → `MonitorVerdict`/`DemotionSignal::CalibrationDrift`, never a qualification. 213 raisers. Outputs BD-183.1/.2, BD-299.1–.3, BD-160, BD-367. New AC item. Tests: OC tolerance (0.974500 at n = 400), `monitor_threshold_derived_not_stored`, `alarm_demotes_never_qualifies`, `sequential_pit_two_scores`, `nl8_score_formula`. | substantive |
| BD-132 | forl-scorem0-siwa | Owner is forl-arena's `forecast_ledger` scoring module (the §60.3 row quoted). Verified receipts only. Entrant admission through BD-073.4 → `forecast_ledger` (no second admitter). Entrant curves come from author fills only; e-value is monitoring. BD-183.1 Inputs bullet and Outputs BD-299.1–.3. Two test targets and five new tests. 506 key fixed. | substantive |
| BD-366 | forl-xt09-4lvy | TV background (TV-1..5; the CalibRecord-alarm trigger). The forl-calib TV admitter is in scope as Guidance. TV-2 breach → 212 `outside_validation_scope` (Guidance). Option costs as data (InformationOption question). Inputs BD-035; TV type from BD-046; Outputs BD-371. New AC item. tv2–tv5 tests. Refusal table with keys. | substantive |
| WP-M2-06 | forl-wp-m2-06-i43 | BD-131 input. Post-erratum index wording. TV records and monitors background. Loader mapping note and custody refusal. e2e A09 step 5 and A10 step 4 extended. | substantive |
| WP-M3-05 | forl-wp-m3-05-9d4 | BD-355 deps include BD-354 (erratum S5 7). Statistics background: OC, 715 subcases, 705, the single fs-eproc importer, the derived threshold. Real-site 212. A03 e2e adds 510 `prediction_receipt_late`. Inconsistency marked resolved. | substantive |
| BD-355 | forl-compilescaf-x3l8 | Provenance deps add BD-354 (erratum S5 7). Problem digest covers fixed slots and their `ScoringContractRef`s. Callee refusals pass through unchanged (841, 304, 306, 312) and make the plan refused. Decode refusals: 902 (exit 5) and 505 (exit 8). Tests: §60.3 dep equality, 902/505, refusal pass-through, slot contract in digest, 919. Numbered e2e steps and refusal logging. | substantive |
| BD-356 | forl-voiscaf-22yb | The inference plan uses forl-calib e-processes, CS and e-BH (single fs-eproc importer; §10.6 derived threshold). Preregistration refusals as Guidance: 705 `studydecl_not_frozen`; 715 `study_parameter_undeclared`. Typed `InferencePlan` (Guidance names). BD-131 input text. Tests: 705, 715, calib-only inference, cost without `Claim`, 919. Failure modes add 212 and the lint. | substantive |
| BD-358 | forl-xt01-g4m2 | The measurement contract is typed: `FixedSlot` + `ScoringContractRef` + `ResolutionRule` + `ActionCondition` + track. Compiled-action slots go to `DecisionSystem` (Guidance). 213 `scoring_contract_missing` / `predictive_representation_malformed`. Committed forecasts registered on the gym ledger. Post-erratum index row. Tests: slots typed, 213, registration before outcome (510 `registration`), 306 `reservation_conflict`. Refusal list. | substantive |
| BD-359 | forl-xt02-8q3j | The interval comes from forl-calib (CS or e-process at 1/α; selection-adjusted routine), with simulated post-selection coverage (Guidance). OC declared before the run, with 715 subcases and 705. BD-131 input. Post-erratum index row. Tests: OC/715, 705, post-selection coverage, calib-only interval, 212. Study and e2e logging; refusal list. | substantive |
| BD-361 | forl-xt04-5a3d | Post-erratum index row. 606 `executable_arbitrage_in_world` with its fix. An exercise on unrevealed information → 510, with the §26.3 `tree_conditioned_on_unavailable_info` subcase for tree exercises (Guidance). Tests: unrevealed `InfoKey`, 212, tolerance in config, 919. Consumer and refusal logging. | substantive |
| BD-363 | forl-xt06-hma3 | Post-erratum index row. A frozen `StudyDecl` with an OC. 715 subcases and 705. Clopper–Pearson from forl-calib (Guidance). Tests: OC/715, 705, exact recall interval. Study and e2e logging; refusal list. | substantive |
| BD-370 | forl-labfull-zlnz | Post-erratum index row. M1 refusal keys carried to M3: 510 `prediction_receipt_late` with its `Fix::None`; 113 `method_observable_mismatch` asserted by code, key, subcase, exit and fix, including CCR vs MCR; missing TVP → 506/`Pending`; 212; 919. Refusal logging. | substantive |
| BD-360 | forl-xt03-kow8 | Applied P1 S3 rulings. 510 `prediction_receipt_late` replaces the stale `observation` Guidance; the fix is `Fix::None {…}` per §60.9, not NarrowClaim. TVP is a run-time input with no BD-109 edge, and a missing TVP gives 506/`Pending` (G06-I5). The ORC-09 second vector is pinned (G06-I4): `orc09_known_answers` drops "Indeterminate". The §70.17 cite is post-erratum. New tests: `missing_tvp_506_pending`, `real_site_accuracy_212`. Three stale gaps marked resolved. | substantive |
| BD-364 | forl-xt07-mjpj | The `perf` profile is corrected to §72.3 (cores, memory, wall time, solves/s, percentile table). The saving-with-CI fields are moved to Guidance study fields. Statistics from forl-calib. Same-sample control variate → 715 `control_mean_population_mismatch` (§60.9). Post-erratum index row. Tests: 715 control mean, unequal entitlement, evidence off, 212, perf fields, 919. | substantive |
| BD-365 | forl-xt08-27nl | The deps bullet is split, one bead per bullet, with the forl-calib transitive note. 715 OC/parameter subcases and 705. Post-erratum index row. Sealed-future passport → 510 `gym_read` (Guidance). Tests: OC/715, 705, dependent family not counted, real-company effect refused, 919. Logging; refusal list. | substantive |
| BD-369 | forl-xt12-9ly6 | §66.10 row verbatim (kind R) and post-erratum index row. Study discipline: frozen `StudyDecl` with OC, 715 subcases, 705, 715 for unequal resources, forl-calib intervals. 919 budget. Tests: liquidity 841, study, frontier replay, 212, 919. Numbered e2e steps; e2e logging; refusal list. | substantive |
| BD-368 | forl-xt11-5jv1 | Post-erratum index row; kind K. 113 `method_observable_mismatch` with full key, class, exit and fix. Tests: cross-key 113, `review_by` reversion → 821, elicited parameters not calibrated, real customer act required plus 212, 919. Elicited-as-calibrated → 213 (Guidance; a monitor never qualifies). Refusal logging. | substantive |
| BD-371 | forl-atlas-fr7t | The §8.6 expiry triggers include a `CalibRecord` alarm under the §10.6 derived threshold: the alarm demotes and never qualifies. The atlas indexes only records admitted by forl-calib's admitter (BD-366). Post-erratum index row; kind K. Tests: alarm-triggered revalidation (1/α = 20), alarm never qualifies, two-score PIT at 2/α = 40, supersession and box exit, unadmitted record ignored, cross-tenant refused, 919. A stored threshold → 902. InformationOption question. | substantive |
| BD-357 | forl-synthscaf-m7p5 | Evidence class is never raised by synthesis. Next experiment is a BD-356 `ExperimentDesign` reference. Budget. Eleven named tests (exclusivity, precedence, free utilities infeasible, certified bound only, origin `Synthesized`, empty feasible set, 212, 821, 919). Numbered e2e steps; refusal and candidate logging. | substantive |
| WP-M4-06 | forl-wp-m4-06-8u9 | BD-371 reads forl-calib-admitted records. Post-erratum §70.17 wording and gate kinds. Study refusals (715 subcases, 705, control mean). The calibration-machinery rule (derived threshold; alarm demotes and is a TV revalidation trigger). e2e step 5 adds cross-track checks. `perf` per §72.3; refusal logging. | substantive |
| WP-M5-04 | forl-wp-m5-04-hqv | Post-erratum §70.17 rows. Gate kinds (G-XT-05 K, G-XT-12 R) with study refusals. Calibration machinery. Numbered e2e with absent/Pending/Fail exit simulation and 212/715 cross-track checks. Refusal logging. | substantive |
| WP-M1-15 | forl-wp-m1-15-t84 | ORC-09 vectors pinned (G06-I4). Rulings carried by BD-360: 510 `prediction_receipt_late` with `Fix::None`, TVP as a run-time input (506/`Pending`), observed M1 arm. Verdict rule and provenance use the post-erratum §70.17 row. e2e steps 5–6 add both vectors, the 510 planted case and the missing-TVP case. Refusal logging for 510 and 506. | substantive |
| BD-362 | forl-xt05-a1ah | The §70.17 index cite now uses the post-erratum observed wording (S5 G13-I10). | marginal |
| BD-354 | forl-labscaf-15vj | Outputs add BD-355 (G12-I5 edge BD-355 → BD-354, already in br). The ORC-09 plan gap is marked resolved (second vector pinned in §14.10). | marginal |

## Reviewed and unchanged

None. Every bead in the slice carried at least one stale index cite, ruling or cross-bead inconsistency against the
theme.

## Plan errors and gaps found

1. **§10.6 / §45.10 OC table.** The row "400: 0.975" (±8 margin at n = 400) recomputes to 0.974500, edges 0.041 and
   0.042. To three places it is 0.974 or 0.975 depending on the rounding rule. BD-131's test uses a 1e−3 tolerance and
   logs the exact value.
2. **§8.8 item 3.** `InformationOption` costs are listed as a K input, but `InformationOption` is a forl-gym-contract
   type (§11.7). gym-contract is in neither forl-calib's nor forl-claim's §60.3 deps. BD-366 and BD-371 read option
   costs as plain data and add no edge.
3. **FE-15 step 2.** It says "80% CI", but §45.2 uses a one-sided 90% bound. This is noted in BD-131; the bead follows
   §45.2.
4. **Timestamp policy names.** The plan names only `SingleTsaPlusGit`. The counted policy name `TwoIndependentTsa` comes
   from BD-014, and BD-049 and BD-050 follow it as Guidance.
5. **§60.9 has no code for a TV-2 breach** (a holdout not independent of the training lineage). BD-366 uses 212
   `outside_validation_scope` as Guidance.
6. **§45.11 loader refusals.** The loader refuses stale, wrong-target, expired and revoked packages "each with
   `epoch_stale` or `policy_not_deployed`", but no case → key map is given. BD-367 gives one as Guidance.
7. **§72.7 BD-364 logging profiles are `gate, perf`,** yet G-XT-07 reports a saving with its CI. The bead had listed
   study fields under `perf`. It now uses the §72.3 `perf` fields and logs the saving with study fields as Guidance. A
   `study` profile on the §72.7 row would close the gap.

## Questions for the lead

1. **The forl-calib TV admitter.** §8.6 says records are "admitted and versioned by forl-calib", but no bead owns the
   general admitter. BD-366 hosts it in forl-calib `data-fitness` as Guidance, and BD-371 consumes it. Confirm, or name
   another owner.
2. **TV-2 breach code.** Is 212 `outside_validation_scope` right (Guidance in BD-366), or should §60.9 add a subcase?
3. **InformationOption deps.** Add gym-contract to forl-calib's §60.3 deps, or move the cost record into forl-claim?
4. **BD-367 loader key mapping** (wrong target or expired → 312; stale, revoked or superseded → 304). Confirm or
   correct.
5. **The 0.975 entry.** Print 0.9745, or state the rounding rule.
6. **BD-050 runner placement.** The pure predicate is in forl-claim and the gate harness in forl-vv `vv-m0` (Guidance).
   Confirm.
7. **510 subcases used as Guidance:**
   - BD-361: a non-tree exercise on unrevealed information has no subcase; a tree exercise uses
     `tree_conditioned_on_unavailable_info`.
   - BD-365: a sealed-future passport read → `gym_read`.
8. **Track label for compiled-action measurement slots.** BD-358 assigns `DecisionSystem` per §10.4 / EDR GA-18
   (Guidance). Confirm.
9. **Elicited parameters presented as calibrated.** BD-368 uses 213 `calibration_required` (Guidance). Confirm.

No ruling looked wrong; none was overridden.
