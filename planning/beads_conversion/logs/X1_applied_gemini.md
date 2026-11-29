# X1 applied: Gemini cross-model findings (M2–M6 critical chain and exits)

Input: `logs/X1_gemini.md` (49 findings). Rules: BRIEF_X1_APPLY and BRIEF_P1_RULINGS (principles 1–8; P3-L1..L5).
Every write went through `br update --if-unchanged`, and the descriptions are in `desc_X1/<ref>.md`. Nothing was
deleted. Fixes add, sharpen or relocate; every moved test case is kept. Plan changes are in `logs/X1_errata_gemini.md`
(X1G-E1..E5; E3 and E4 are LEAD).

P3-L2 reading used throughout. A test case moves only when its dev edge (a) is forbidden by an invariant or (b) closes a
cycle. The invariants involved:
- INV-OWN-03 bars forl-truth, forl-observe, forl-world and forl-arena from planner-side crates.
- BD-315 and BD-262 bar E crates from forl-integrity targets.
- §56 keeps the worker island out of core's Cargo graph.

Cases move to the dependent crate's own target, or to `forl-vv vv-mN` (§72.2 rule 3 for gate runs). These test-only
dev edges pass both conditions, and their cases stay where they were:
- forl-src, forl-matdb, forl-store, forl-runtime and forl-warrant;
- forl-registry, forl-ingest and forl-opt, each from a crate that it does not reach.

Statistics were recomputed with scipy and the accounting identities were re-derived before any invariant was replaced.

| # | Ref | Verdict | What changed (or why not) | Beads touched |
|---|---|---|---|---|
| 1 | BD-235 | CONFIRMED | BD-213 (M1 exit, permitted verdict "the earlier exit record closed") added to the inventory, inputs, AC and tests; the BD-235 → BD-213 blocking edge carries it | BD-235 |
| 2 | BD-235 | CONFIRMED | Stale PD-07 owner note corrected: PD-07 is produced by BD-334.3 after the FOIL-1 slice (P1 ruling S5 G13-I11) | BD-235 |
| 3 | BD-242 | CONFIRMED | Added the 21st blocking edge, BD-344.1 (G-GYM-01:M2 `:m2_latency`, P3R R2-10), to the inventory, AC and tests; permitted verdict Pass; erratum X1G-E1 for the §70.17 M2 index | BD-242 |
| 4 | BD-242 | CONFIRMED | Stale P2 "Reading/Open (for the lead)" notes replaced by P2R-R1 ruling 19 (erratum rows 37–39 applied) | BD-242 |
| 5 | BD-243.1 | CONFIRMED | Re-derived (31.13): Avail = CF − Tax − DebtService − ΔReserve, Retained = Avail − Dist, Σ d_h = Dist. The old property "to_holders + retained = distributable" fails on every row with retained ≠ 0 and was replaced by the identity-based property; the FX-EDR-06 trapped-cash row was checked. Gemini's `+released` term was not adopted because it contradicts (31.13) | BD-243.1 |
| 6 | BD-243.2 | CONFIRMED | Re-derived §31.3: for 2028, LIFO is $266.0M against the $228.0M control, a signed reserve of −$38.0M, so "LIFO carrying never exceeds …" is false. Replaced by LCM invariants: floor ≤ market ≤ ceiling, carrying = min(cost, market) ≤ cost, write-down ≥ 0, and the tax pool at cost. The FX-EDR-12 cases give write-downs of 38, 0 and 57 | BD-243.2 |
| 7 | BD-243.2 | CONFIRMED | The 709 `battery_mutated` case (owners forl-gym, forl-arena) moved to `forl-vv vv-m3`; crate:forl-vv label added | BD-243.2 |
| 8 | BD-243.3 | CONFIRMED | `HedgeMandate` now lives with `PositionMandate` in forl-gym-contract (BD-140 scope extended), and forl-treasury consumes it through a gym-contract edge (erratum X1G-E2). The `LimitSpec` edge is a LEAD sub-item (X1G-E3); BD-140 names it open | BD-243.3, BD-140 |
| 9 | BD-243.4 | CONFIRMED | Split into three targets: forl-treasury's own, forl-world's own feature target (world depends on treasury) and `forl-vv vv-m3`; every case kept; epic echo | BD-243.4, BD-243 |
| 10 | BD-245 | CONFIRMED | Stale pre-erratum "Fail → KILL-FA-01" replaced by §66.6 as amended (P3R-R3 erratum E6) with §67.2 canonical for the kill (P3R-R3 ruling 3); BD-245.3 echo | BD-245, BD-245.3 |
| 11 | BD-245.3 | CONFIRMED | The 601 scope-mismatch cases moved to `forl-vv vv-m3`, because forl-vv depends on forl-fa-bridge and the bridge constructs no 601 | BD-245.3 |
| 12 | BD-246 | CONFIRMED | The G-ACC-02 reference sits outside forl-treasury (§66.6 "a reference script outside forl-treasury"); gate tests moved to `forl-vv vv-m3`; labels crate:forl-vv and crate:forl-ledger | BD-246 |
| 13 | BD-333.4 | CONFIRMED | Producer citation corrected. G-SP-07 recomputed with `binom.sf(7,40,p)`: 0.0419 at 0.10 (≤ α = 0.05) and 0.818 at 0.25; n = 40 with c = 8 is the smallest design meeting both. The old line compared size with 0.10 instead of α | BD-333.4 |
| 14 | BD-333.4 | CONFIRMED | Added a planted defect and an honest control for each of G-SP-07:M3 and G-SP-ADMIT:M3 (INV-VV-01, §70.2 rule 5) | BD-333.4 |
| 15 | BD-259 | CONFIRMED | Row evaluation now checks predicate digest, arm, scope, configuration, revision and window (601, P3R-R1 row 70); the stale note was closed | BD-259 |
| 16 | BD-260.1 | CONFIRMED | Two targets: forl-truth (INV-OWN-03), forl-world (a cycle at M4) and forl-vv cases moved to `forl-vv vv-m4`; epic echo | BD-260.1, BD-260 |
| 17 | BD-260.1 | PARTLY | Slot mapping corrected: wall loss ↔ `CircuitState.wall_truth_mm`, with the mapping declared field by field. Gemini's wall-loss subtraction was not adopted, because BD-142 says the slot holds wall truth ("wall loss is an IW-01 slot in forl-truth … `CircuitState.wall_truth_mm`") | BD-260.1 |
| 18 | BD-260.2 | PARTLY | `dr04_slots_replaced_in_place` (forl-truth plus forl-world) moved to `forl-vv vv-m4`. `licensed_table_in_fixture_508` stays, because its forl-src and forl-matdb dev edges pass P3-L2 (2) | BD-260.2 |
| 19 | BD-260.2 | CONFIRMED | Stale `logs/P2_requests.md` pointer retired: applied in P2R-R1 ruling 53 (BD-334.1) | BD-260.2 |
| 20 | BD-260.3 | PARTLY | The sealed-truth cases and the compensator composition moved to forl-world's own target (the dependent crate; P1 S5 G13-I6), and the forl-events case to forl-vv. The forl-src and forl-matdb (508) dev edges stay | BD-260.3 |
| 21 | BD-260.3 | CONFIRMED | Added deciding tests for the §21.7 compensator, covering repairs, competing modes and at-risk intervals (INV-INTEG-06) | BD-260.3 |
| 22 | BD-260.4 | PARTLY | Wiring contract sharpened: forl-integrity (K4) returns typed verdicts only, and the E-layer effect path passes them as data to the unitops 110 check and to warrant `check()` (302/402/404). E-crate and forl-vv cases moved to `forl-vv vv-m4`. The forl-warrant and forl-runtime dev edges stay (P3R ruling 46). Epic echo | BD-260.4, BD-260 |
| 23 | BD-315 | CONFIRMED | Added `g_integ_06_miss_disposition_model_conditional` to the forl-vv target (§66.9 Fail cell; 714 on marked promotion) | BD-315 |
| 24 | BD-262 | CONFIRMED | Added deciding cases for every check row (§37.5 rows 2–4, §67.2 KILL-GYM-MARK), including check 2's honest control | BD-262 |
| 25 | BD-264.1 | PARTLY | forl-capital (E) never links forl-verify (T). It exports the `NonanticipativityCertificate`, and the replay runs in `forl-vv vv-m4`. The opt edge is a LEAD sub-item (X1G-E4), which BD-264.1 names open. Epic echo | BD-264.1, BD-264 |
| 26 | BD-264.1 | CONFIRMED | The reversed property was replaced: the gap lies within the sum of the selected candidates' `projection_loss` intervals (§26.2) | BD-264.1 |
| 27 | BD-264.2 | PARTLY | forl-capital declares the coalition configurations and decomposes over a coalition-evaluator interface. The world-linking caller (the battery, or forl-vv in tests) runs the 512 worlds. The runtime edge is a LEAD sub-item (X1G-E4) | BD-264.2 |
| 28 | BD-264.3 | CONFIRMED | `ScoreRow`/715 (forl-arena), the seat route, the 506 lookup and the world-run readouts moved to `forl-vv vv-m4`; pure cases stay | BD-264.3 |
| 29 | BD-264.3 | CONFIRMED | Added `turnaround_missing_plan_506` (an unresolved TurnaroundId refuses 506) | BD-264.3 |
| 30 | BD-264.4 | CONFIRMED | Gate runs (G-CAP-01, G-M4-CAP, KILL-CAP-01) and the forl-arena, forl-observe (510), forl-verify and forl-vv cases moved to `forl-vv vv-m4 --test bd_264` (§72.2 rule 3); six pure cases stay; AC and DoD name both targets; crate:forl-vv. The epic test plan echoes all four children | BD-264.4, BD-264 |
| 31 | BD-346 | CONFIRMED | Sealed-draw, G-SP-05 leak, 314, 715, `ScoreRow` and live-pilot perf cases moved to `forl-vv vv-m4` (INV-OWN-03); estimator cases stay; sizing thresholds recomputed (497.1 / 344.3 with exact z); labels crate:forl-vv, crate:forl-arena and crate:forl-truth added; no label removed | BD-346 |
| 32 | BD-268 | CONFIRMED | Row evaluation now includes arm and revision (601); the stale P2 notes became P2R-R1 ruling 19 citations | BD-268 |
| 33 | BD-270.1 | PARTLY | Three targets: forl-market `regional-market` (kernel, pools, walls), forl-world `regional-market` (outage CRN, plus a new MX3L battery case for the AC) and `forl-vv vv-m5` (lane flag `ScoreRow`s, 309/312, 301 tenant). The 301 matrix (forl-claim) and the 508 forl-src dev edge stay. The `regional-market` feature on forl-market is kept, with erratum X1G-E5 for §60.4. Epic echo | BD-270.1, BD-270 |
| 34 | BD-270.2 | PARTLY | `surface_parity_821_704` and the 505/506 loader cases (owner forl-store; forl-contract does no store IO) moved to `forl-vv vv-m5`. `stale_ats_operator_blocks_dc_hedge` and `dc_pra_barred` stay in the world composer, because the forl-warrant dev edge passes P3-L2 (2) | BD-270.2, BD-270 |
| 35 | BD-270.2 | CONFIRMED | Comment 30 (P2R R3 T7_1-Q1) applied: `RefusalPayload` includes `subcase` (Option, serialized when Some, agrees with `registry_row`) in the Background, AC and tests, and a planted surface that drops `subcase` fails | BD-270.2 |
| 36 | BD-270.3 | CONFIRMED | Δ and benchmark math stay in forl-market. The G-MKT-07/G-WAR-07 runs, the world-record explainer, 715, the side-channel audit and the rankings moved to `forl-vv vv-m5`. Epic echo | BD-270.3, BD-270 |
| 37 | BD-270.5 | CONFIRMED | Exit convention replaced by P2R ruling R2-27: the gate tool exits 9 on Pending, and the script asserts that exit and then exits 0. BD-274's convention (P2R-R1 ruling 20) is cited as different. BD-270.3's non-convergence step was aligned | BD-270.5, BD-270.3 |
| 38 | BD-273 | PARTLY | Three targets, with the AC and DoD listing them all: forl-conformance `bd_273_mutants` (step mutants, ordering, two checks), forl-warrantd `bd_273` (daemon DPOR) and `forl-vv vv-m5` (601 cases, `cli_and_daemon_concurrent`, `exit_codes_match_rows`, and a new M5-seat non-interference case feeding the G-M5-AUTH record). The LP-solve scenario's forl-opt dev edge passes P3-L2 (2) | BD-273 |
| 39 | BD-274 | CONFIRMED | Stale P2 notes became P2R-R1 rulings 2 and 19 citations | BD-274 |
| 40 | BD-275.2 | CONFIRMED | forl-unitops reaches L3 services only through an injected oracle. `l3_fail_closed` and `budget_undeclared_919` (owner forl-runtime) moved to `forl-vv vv-m6`, with the worker as a separate process over forl-wire (§56) | BD-275.2, BD-275 |
| 41 | BD-275.3 | CONFIRMED | The A·N check in forl-unitops is forl-balance's. forl-verify's independent recomputation and `ConservationProof` match, plus the live-worker L3 cells, moved to `forl-vv vv-m6` as three named cases | BD-275.3, BD-275 |
| 42 | BD-275.3 | CONFIRMED | Lubes L3 cell (`D2270 examples`, no credit, licensed VI hook under OPEN-OWN-04, ORC-36 per §64.7) added to the title, AC #1 and a new `lube_l3_d2270_examples` test (P1 S5 G14-I9) | BD-275.3 |
| 43 | BD-275.4 | PARTLY | 715 (forl-arena), `fail_closed_untested` (worker), OPEN-M6-01 and the G-SP-ADMIT runs moved to `forl-vv vv-m6`, as the header already said. The epic-level checks were placed explicitly. `append_only` stays (the forl-store dev edge passes P3-L2 (2)). Epic echo | BD-275.4, BD-275 |
| 44 | BD-276.1 | PARTLY | 605, 715 and `l3_only_through_binding` moved to `forl-vv vv-m6`. `doe_frozen_first` (510 `registration`) stays, because §60.9 lists forl-claim, a normal forl-unitops dependency, as the `registration` owner. Epic echo | BD-276.1, BD-276 |
| 45 | BD-276.1 | CONFIRMED | P2R R2-26 added to the AC and failure modes. `doe_frozen_first` asserts 510 `registration` for both a pre-freeze target and a late freeze, and a new `doe_absent_refuses_715` was added to the forl-vv target | BD-276.1 |
| 46 | BD-276.2 | PARTLY | `empty_benchmark_slot_blocks_scoring` (scored paths reach unitops) and `unqualified_target_605` moved to `forl-vv vv-m6`. `old_card_replay` stays, because the forl-store dev edge passes P3-L2 (2) | BD-276.2, BD-276 |
| 47 | BD-276.3 | CONFIRMED | The Haverly, ORC-14, B3 and seeded-LP cases (forl-plan/forl-opt reach unitops, and forl-opt reaches forl-plan), the fork and Slate case, and `l2_reference_recorded` moved to `forl-vv vv-m6`. Card-benchmark cases stay. Labels crate:forl-vv and crate:forl-plan. Epic echo | BD-276.3, BD-276 |
| 48 | BD-276.4 | CONFIRMED | No arm is registered in §70.17 for G-M6-CALDOWN or G-M5-MARKET, so every record carries `arm: None` with `check = …` in `configuration` (P2R-R1 ruling 13). The AC was updated and an L-PRED planted-arm test added. Same fix in BD-270.5 | BD-276.4, BD-270.5, BD-276 |
| 49 | BD-279 | CONFIRMED | Offline bundle cases stay in forl-verify (§63.5 allowlist). The OPEN-OWN-05 fallback, superseded config, killed-unit scope, record binding and a new 601 case (from the failure modes) moved to `forl-vv vv-m6`. AC and DoD name both targets | BD-279 |

Totals: 49 findings, 37 CONFIRMED, 12 PARTLY, 0 REJECTED, 0 LEAD. The two lead sub-items, X1G-E3 and X1G-E4, are
recorded as errata, and the beads name them open. 44 beads changed.
