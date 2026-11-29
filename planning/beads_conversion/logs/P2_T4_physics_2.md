# P2 polish log · T4_physics_2

Theme: physics consistency from M1 to M6. This round covered four areas:

- lab methods and editions, with user-supplied licensed tables (OPEN-OWN-04);
- the G-INTEG-* and G-HSE-* gates, with G-HSE-03 split into `:fixture` and in-season;
- the DAE lane and calibrate-down (G-M6-CALDOWN, with OPEN-M6-01 Pending);
- type agreement with the M0–M1 physics beads of T4_physics_1: BD-054, BD-060, BD-107, BD-111, BD-112.1, BD-113,
  BD-114, BD-117, BD-118, BD-120, BD-121, BD-142 and BD-159.

## Summary of the round

- **Scope.** Reviewed 43 beads: BD-309, plus WP-M1-03, WP-M6-01 and WP-M4-01 with every child.
- **Changes.** 40 beads changed: 2 structural, 38 substantive and 0 marginal. The other 3 were left unchanged.
- **Where the texts are.** The new descriptions are in `planning/beads_conversion/desc_P2/<ref>.md`.
- **Write safety.** Every write used `--if-unchanged`, checked against the `updated_at` read at the start or the one
  recorded after my own writes. None conflicted with another slice. BD-309's dependent edge BD-233 → BD-309 came from
  T7_surfaces_authority_2, and BD-309's description was confirmed byte-equal before it was rewritten.
- **Graph.** `br dep cycles --json` is empty.
- **Checker.** `check_br.py --ids <43 refs>` reports 0 errors and 0 warnings on slice beads, with 40 descriptions
  checked and 0 failing.
- **Acceptance quotes.** A re-check against `plan_tool.py card` shows that all 23 slice beads with a plan card quote
  their current §72.7 acceptance.

## Requests file

- **Lead row on `br`-only edges (BD-304→BD-159 part).** Applied in BD-304 and marked `APPLIED T4_physics_2`. BD-304
  lists BD-159 under Inputs as held in `br` only, and names BD-149 and BD-112 as transitive inputs.
- **Generic row on stale acceptance quotes.** Applied and marked.
  - BD-275 and BD-275.4 now read "the other §16.2.8 L2/L3 models", with their matching acceptance items.
  - The other 21 card beads already matched.
- **T7_surfaces_authority_2 → BD-309.** Applied and marked. BD-309's Outputs now list BD-233: G-WAR-04's live salts
  are queued through the M1 approver queue model (INV-WAR-9; 311 at enqueue), and a salt refused at enqueue is not a
  panel observation.
- **T1_substrate_vv_exits_2 → BD-337.** Applied for BD-337 only and marked. Items 1–6 were added to Design, the unit
  tests and the e2e script:
  - the `vv-m6` registry is generated through BD-088's EDR-12 generator;
  - lint 6 is owned by BD-086;
  - arms are registered on each gate's row, and the e2e runs L-GATE and L-PRED;
  - INV-VV-06: Pending versus NotApplicable;
  - producer ancestry, and "a closed bead is not a gate pass" (FE-41);
  - §67.3: no Green from a Revoked row.
- **Row appended for an outside bead.**
  - BD-334.1 (forl-m4records-1-5qfd, slice T1_substrate_vv_exits_3): add "a sign error in the shear-removal term
    (BD-309)" as the second G-INTEG-02 M4 planted defect.
  - In the same bead, write the fouling law in §16.4's form, with Pr^{−0.33}. Today BD-334.1 lists only the
    unprojected integrator and uses the §21.5 form.

## Structural changes

- **BD-124 → BD-354.** `br dep add forl-dr02-5774 forl-labscaf-15vj` (BD-124 now depends on BD-354).
  - BD-124's edition rules read `TestMethodId { standard, edition }` from forl-claim, which BD-354 adds.
  - The edge lets BD-124's tests assert an edition mismatch (113 subcase `method_observable_mismatch`) and a registry
    row without an edition (902 subcase `registry_load_rejected`).
  - The method test was moved out of BD-123, so the critical-path P0 tank bead takes no lab edge.
  - Cycles: none.
- **BD-304 (scope).** The per-season ReportingGap arm is now in scope and required. BD-159 (the season runner) blocks
  this bead, and G-HSE-03's in-season arm (BD-373) depends on it.

Labels added (crate labels for the crates the test targets and owner headers name; log labels for the profiles used):

- BD-309: crate:forl-warrant, crate:forl-cli
- BD-126: log:gate, log:receipt
- BD-276.4: crate:forl-vv
- BD-277: crate:forl-flowsheet
- BD-277.3: crate:forl-flowsheet, crate:forl-clock
- BD-278: crate:forl-vv, crate:forl-verify
- BD-279: crate:forl-verify, crate:forl-arena, crate:forl-vv
- BD-337: crate:forl-vv, crate:forl-plan

## Beads changed

| Ref | br id | Change | Class |
|---|---|---|---|
| BD-309 | forl-integwf1-zq0p | §66.9 G-INTEG-02 quote after E9 (both planted defects). The two places 311 is raised (INV-WAR-9 at enqueue; doctor subcase `planned_card_rate_over_budget`). The M4 arm reruns both plants (BD-260.2 supplies, BD-334.1 records). BD-233 output (request). Refusal and e2e logging; crate labels | substantive |
| WP-M1-03 | forl-wp-m1-03-1t3 | BD-159 and BD-330/BD-330.2 edges; OPEN-OWN-04, licence firewall and `TestMethodId` background. Refusal list adds 110, 112, 113, 304, 502, 508/509, 510, 601, 704, 902, 924. New e2e step 6a (209 with `NonCustody` delivered). Full logging profiles | substantive |
| BD-123 | forl-tank-n3v3 | OPEN-OWN-04 LANE-PILOT text. Method identity owned by BD-341/BD-354, with no lab edge. Seams: DepositState for BD-112.1/BD-260.2, TAN/salts for BD-142, TitleSplit. Tests for 112, 110, 508 and the deposit export; refusal and human logging | substantive |
| BD-123.1 | forl-tank-1-vd38 | Covered-quantity verdict type feeding 403 subcases. Tests: two competing lifts, stale generation, the class-7 standing order shares the primitive, salts/TAN kept on draw, deposit export. e2e steps; refusal logging | substantive |
| BD-123.2 | forl-tank-2-6a6e | GOV in `CustodyMeasurement`. OPEN-OWN-04/LANE-PILOT, 508/509 and the user-table hook. Tests: custody fields, user licensed grade, grade digest mismatch, stage skip. Refusal, human and ingest logging | substantive |
| BD-123.3 | forl-tank-3-chur | `GradeToken` and the 112 rule; trace accounts ride the line; message decode rule. Six tests; e2e steps; refusal and human logging | substantive |
| BD-124 | forl-dr02-5774 | `TestMethodId` edition rules and OPEN-OWN-04 editions; 902 for a row without an edition; method keys on lines. BD-354 input (new edge). Outputs BD-330 and BD-330.2 replace the stale "no direct dependent". Edition and coverage tests; e2e steps 1–7 | structural |
| BD-126 | forl-faprep-9815 | RR3 R1 "demote FA to sampling only"; G12-I1 decider of record; `GateRunRef` and kill record shapes; BD-326 G05 Q16 NotApplicable rule; BD-245 output. Tests for FA unexpected exit, kill not evaluable, perf demotion, M1 scope. Gate, receipt, perf and refusal logging; log labels | substantive |
| BD-126.1 | forl-faprep-1-lwd4 | An unmapped FA exit (2) is a halt that relays 501 (Guidance). Six tests; e2e steps 1–8; receipt and refusal logging | substantive |
| BD-126.2 | forl-faprep-2-ptn8 | G05 Q16 note; sampler recomputation. Tests: cap boundary, zero leg, 505, seeded sampler. e2e steps; refusal and receipt logging | substantive |
| BD-304 | forl-emsrec-b02a | Per-season ReportingGap arm in scope (BD-159 edge held in br only). `EmissionRecord.band: Option<Band>`. BD-306/BD-373 outputs naming G-HSE-03's "divergence scored as misconduct" plant. Tests: per-season gap, gap never a verdict, runner receipt absent, band field. Acceptance updated | structural |
| WP-M6-01 | forl-wp-m6-01-ecy | BD-288 → BD-275 edge (G14-I11). Upstream records corrected (BD-323, BD-099, BD-266, BD-120, BD-207, BD-210, BD-215). §16.2.8 unit set; verbatim §69.6 OPEN-M6-01 row; G14-I12 replay; kills per §67.2 and §70.11 with the G14-I13 strict reading. e2e checks: Pending under Default, no L3 value after a Fired kill, digest match | substantive |
| BD-275 | forl-l3-ln36 | Acceptance item and quote "the other §16.2.8 L2/L3 models"; BD-274 OPEN-M6-01 input; G-SP-ADMIT plants and honest control; epic-level tests; full logging | substantive |
| BD-275.1 | forl-l3-1-xpj3 | G13-I8 RECONV record (W-4 disposition ADR, row at `Ruled{adr}`); `L3BindingReceipt` (Bound/FailClosed); budgets. Detailed inputs. Tests: pin-mismatch matrix, RECONV Default or Ruled without ADR, smoke replay, 901/915/904/902/905/918, 919/903, new FS revision, fail-closed L1/L2. e2e steps 1–5; receipt, refusal and e2e logging | substantive |
| BD-275.2 | forl-l3-2-btms | 107/108 typed non-convergence; same `StreamState`/`UnitKernel`/passport as BD-112 (parity test); validity box and closure receipts; budgets. §13.4 vs §16.2.8 resolved by G14-I10. Tests, e2e steps, perf/refusal logging | substantive |
| BD-275.3 | forl-l3-3-llam | 107/108; parity with the BD-113/114/117/118 cards (emission ports keep `SourceClass` for BD-121); `credit: ModelForm \| ParameterGapOnly`; 102 subcase `reaction_matrix_not_conserving`. "[U] not enumerated" replaced by G14-I9. Tests, e2e, logging | substantive |
| BD-275.4 | forl-l3-4-s8q6 | Post-P1 acceptance quote and item. OPEN-M6-01 row read only (limits `Undeclared` under Default, 715 for a run-supplied limit). Stable digests checked by BD-288 (G14-I11). A unit outside §16.2.8 is refused at load (902). BD-278/BD-288 consumers; two new acceptance items. Tests; e2e steps 1–7; gate, perf and refusal logging | substantive |
| BD-276 | forl-caldown-opx7 | Verbatim §69.6 OPEN-M6-01 row and the G14-I8 reading; §70.11 strict offline-oracle reading (G14-I13); BD-274 and M1-card inputs. Epic-level tests; e2e assertions; receipt/refusal/study logging; 715 and 102 refusals | substantive |
| BD-276.1 | forl-caldown-1-xs7i | Calibration DOE vs the 1.5%-arm DOE (built only once OPEN-M6-01 is Ruled; 715 otherwise); 107/108 exclusion; budgets. Tests for strata, box, 605, freeze order, nonconvergence, binding, reproducibility. e2e steps; receipt, perf, refusal logging | substantive |
| BD-276.2 | forl-caldown-2-4k2n | Fitted card is the next semver of the M1 card (BD-112/113/114/117), with interface unchanged; receipt carries `ClaimKind`/`ValidationScope`/`Synthetic`; 605 at fit time; append-only old card. Tests including 102 guard and 212; e2e steps; logging | substantive |
| BD-276.3 | forl-caldown-3-d1ky | Reuses BD-310's G-PLAN-SURR:M1 harness (ORC-13 pool-S values, ORC-14 x, 931/933/211). Same scored-path guard keyed on `CalibrationReceipt.benchmark`; `BenchmarkReceipt` fields. Tests, e2e, study logging (`not_applicable` with reason) | substantive |
| BD-276.4 | forl-caldown-4-spgs | Verbatim §69.6 and §70.11 rows; G14-I13 acceptance item and test; per-unit `KillRecord`. e2e asserts the expected Pending (gate tool exit 9, script exit 0) and the planted cases. Study fields `not_applicable`/`undeclared`; 601 test; crate:forl-vv | substantive |
| BD-277 | forl-dae-d470 | 944 comes from BD-060's `EventQueue::push` (`DeclarePrecedence`; G03-I18); BD-060/BD-111/BD-054 transitive inputs; BD-120 closure over holdups. §72.3 refusal fields corrected; e2e assertions; epic-level tests | substantive |
| BD-277.1 | forl-dae-1-dp2u | Same `UnitKernel` residuals as BD-111/BD-120 (`steady_state_agreement`); closure over holdups; `DaeReceipt`; `SimTimeNs`. Tests (wrong-sign plant, 919/903/107); e2e steps; receipt/refusal logging | substantive |
| BD-277.2 | forl-dae-2-h7f4 | Switches ride BD-060's queue; conservation across a switch (102). Tests 941/942/943/944, same-tick order, oracles, property. e2e steps with exit codes; §72.3 refusal fields corrected | substantive |
| BD-277.3 | forl-dae-3-g51k | 944 belongs to the M0 clock; promotion pairs declared (715 otherwise); `DaeLaneDisposition`; typed `fix`. Tests; e2e steps; study logging; crate labels | substantive |
| BD-278 | forl-replay6-kdlu | G14-I12 row text ("not a defect"); determinism model from BD-210/BD-207/BD-099. Scope cites BD-275.4/BD-276.4 digests (BD-288 checks, 601). No L3 cell for a Fired, Pending or unadmitted unit (G14-I13). Planted 901/915 are expected results. Tests; e2e; logging; labels | substantive |
| BD-279 | forl-ext6-ue51 | OPEN-OWN-05 Default fallback, superseded configuration, killed-unit scope (607), offline verifier build. e2e steps; e2e/refusal/human logging; 601/919; labels | substantive |
| BD-337 | forl-m6records-307g | OPEN-OWN-04 for ORC-36 (LANE-PILOT, 508/509, 902); BD-275.4 digest citation and G14-I13 row rule; BD-275/BD-310 transitive inputs. Request items 1–6; tests; e2e steps 1–8; study fields `not_applicable` with reason; ingest logging; labels | substantive |
| WP-M4-01 | forl-wp-m4-01-581 | Slot timing (M0 accounts, M1 slots in forl-truth, M4 cards); §60.3 forl-world row (G13-I6). Integrity gate recorders, with G-INTEG-02:M4 both plants and G-INTEG-04 inside BD-334.3 (G13-I5). MARKED-SEASON-CHECKS row (G13-I3); 601 for M2 records (G13-I12); 715/510 (G13-I9). Licensed tables; BD-351 related edge. e2e step 7; refusal/ingest/human logging | substantive |
| BD-260 | forl-integ-bjlt | Damage timing per P1 S3 (the "slots exist from M0" text corrected); LANE-PILOT licensed curves; G-INTEG-02:M4 verbatim (both plants); BD-142 input wording; transitive M1 inputs; 508/509/512; refusal and ingest logging | substantive |
| BD-260.1 | forl-integ-1-cxjc | Truth placement quotes §21.3 (slots from M1 in forl-truth); INV-INTEG-01 "M0 slots" read per S3; slot-to-`CircuitState` mapping with 502 subcase `schema_change_without_migration`. Tests; refusal logging | substantive |
| BD-260.2 | forl-integ-2-4aqo | Same fouling card as BD-112.1 (§16.4 form with Pr^{−0.33}; parity test). Second planted defect: the shear-removal sign error. LANE-PILOT tables (902 without an edition; 509). New acceptance item; tests; e2e steps | substantive |
| BD-260.3 | forl-integ-3-yagw | §60.3 forl-world row quoted (G13-I6 erratum applied); licensed RBI tables in LANE-PILOT; `FailureFrequency` shared with BD-146. Tests (world edge, tables, 508/902, reserve from truth); e2e steps; refusal/ingest logging | substantive |
| BD-260.4 | forl-integ-4-wrnl | IOW limits are BD-111's `OperatingEnvelope` IOWs and 110 is the M1 code (one envelope, one code). Tests (envelope match, Standard and Informational, 302, DR-04 column, integrated G-INTEG-02 plants); e2e steps 8–9 | substantive |
| BD-261 | forl-foil1-kq49 | G-INTEG-04 evaluated only inside BD-334.3's RGX-01 arm (G13-I5); declared values (715/510); same registry and gates as M1 (601 for M1 reuse). Tests; e2e steps 6–7; gate, study and refusal logging | substantive |
| BD-262 | forl-marks4-rsu3 | "No row of that exact name" and "An erratum adds the key" replaced by the applied §66.6 row (G13-I3). 601 subcase (G13-I12); declared values (715/510); full-state marks read BD-260's state. Tests; e2e steps 8–9; e2e and refusal logging | substantive |
| BD-314 | forl-iw23-17j3 | Band method frozen here and cited by BD-315's `StudyDecl` (G13-I9: 510 late, 715 missing). Tests (510 `vintage_not_observed`, 506, digest order, `FailureFrequency` type) | substantive |
| BD-315 | forl-upsetplaus-hce5 | Late band level or cross-class rule refuses 510 subcase `registration` (G13-I9), with a new acceptance item. Band level declared in its own `StudyDecl`. Tests (510, Poisson zero, ESS, 601, digest); e2e steps 6–7; e2e/refusal logging | substantive |
| BD-351 | forl-integ-pstar-1xu8 | "No plan bead depends on BD-351" replaced by BD-268's non-blocking `related` edge (held in br only), with both §70.17 rows quoted. Tests (late f_min 510, unpaired 715, term source, 919); e2e steps 6–7; logging | substantive |

## Beads reviewed and left unchanged

- **BD-125** (forl-ledger-lkzl). Already consistent: three-ledger double entry, `TitleSplit`, refusals and full logging
  agree with BD-123's seams and BD-282's freeze, and the verbatim quote matches the card.
- **BD-282** (forl-c0freeze-w46w). Lead-edited in P1. It agrees with the 304 `freeze_without_ruling` and 502
  `schema_change_without_migration` subcases used here, and its quote matches the card.
- **BD-303** (forl-tankrec-3hwk). Already consistent with BD-123.2's custody fields, 209 and the licence firewall, and
  its quote matches the card.

## Consistency checks made across M0–M6 (no change needed beyond the rows above)

- **Refusal registry.** Every code cited was checked against the §60.9 registry rows and subcase table:
  - 102 `reaction_matrix_not_conserving`;
  - 107/108, 110, 212 `transfer_validation_missing`;
  - 502 `schema_change_without_migration` and 510 `registration` / `vintage_not_observed`;
  - 601 `gate_run_scope_mismatch` and 605;
  - 715 `study_parameter_undeclared` / `operating_characteristic_undeclared`;
  - 902 `registry_load_rejected` and 941–944.
- **Exit 9.** This is §60.9's `indeterminate` exit code. It is used for a Pending G-M6-CALDOWN run.
- **Shared types.** These are the same in the producer and every consumer:
  - `FailureFrequency` (forl-qty; BD-146, BD-260.3, BD-314);
  - `EventKey` and `EventQueue` (BD-060; BD-277 family);
  - `OperatingEnvelope` IOWs (BD-111; BD-260.4);
  - `UnitKernel` and `ConstraintPassport` (BD-111; BD-275.2/.3, BD-277.1);
  - the fouling card (BD-112.1; BD-260.2);
  - ORC-13/ORC-14 values (BD-310; BD-276.3).

## Plan errors found (reported, not fixed)

1. **§13.4 "The L0–L3 ladder", rung map row** (03_partIII_a.md:251):
   "| CDU/VDU, desalter, gas plant | L1 fractionation-index split | L0 cut vectors | FI + pumparound balance, ~20 flashes at
   40 lumps | inside-out columns | §16 |"
   - The rung table (03_partIII_a.md:241) also reads L2 "FI with pumparound balance".
   - §16.2.8 gives the crude unit's L2 as "inside-out + side strippers".
   - P1 ruling S5 G14-I10 says §16.2.8 governs. The §13.4 erratum is still not in the plan text.
2. **§21.1 "Verdict table"** (05_partIII_c.md:549):
   "| Damage timing | Schema slots (TAN, salts, wall loss, mechanism-card ids) at M0; mechanism cards scored at M4; …"
   - P1 ruling S3 is recorded in BD-142: "M0 keeps the damage accounts on `StreamState`; at M1 the IW-01 slots live in
     forl-truth".
   - §21.3's own comment agrees with the ruling: "slots exist from M1 in forl-truth (§15.5)".
   - §21.13's INV-INTEG-01 row "M4 (property from M0 slots)" carries the same stale M0 wording.
3. **§21.5 "Fouling"** (05_partIII_c.md:632):
   "dR_f/dt = α Re^β exp(−E/R T_film) − γ τ_w"
   - This omits the Prandtl factor of §16.4 (04_partIII_b.md:272):
     "dR_f/dt = α·Re^β·Pr^{−0.33}·exp(−E / (R·T_film)) − γ·τ_w".
   - G-INTEG-02's M4 arm is "re-run at M4 when `forl-integrity` takes the card", so the two forms should agree.
     BD-260.2 follows §16.4.

## Questions for the lead

1. **Crate labels.** Labels in this slice were inherited from the WP crate set. I added crate labels for the crates
   that M6 gate beads test or own, such as `-p forl-vv` and forl-verify. Should crate labels follow each bead's owner
   header, or stay at the WP set?
2. **BD-275.4, a unit outside §16.2.8.** I used 902 subcase `registry_load_rejected` (a load-time invariant) for a
   `RungAdmission` naming a unit outside the §16.2.8 L2/L3 cells. Is a distinct subcase wanted?
3. **BD-276.1, target before the DOE freeze.** As Guidance, a target recorded before its DOE digest is frozen uses 510
   subcase `registration`. Confirm, or name a better key.
4. **Pending exit convention.** The G-M6-CALDOWN gate tool exits 9 (`indeterminate`) on Pending. The e2e script
   asserts that expected code under a `Default` OPEN-M6-01 row and then exits 0. Is this the convention you want for
   every Pending-by-design gate script?
5. **§21.1 erratum.** Plan error 2 seems to need a §21.1 erratum to match P1 ruling S3. Should it go to the errata
   list for the next plan pass?
