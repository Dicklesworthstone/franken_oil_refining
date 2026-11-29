# P1 errata · slice S3

These are proposed plan-text corrections for the lead to apply. Rulings are in `P1_rulings_S3.md`. "§60.9 (subcase)" rows
add a subcase-key row in the §60.9 table under an existing family code, with that family row's exit. No new numeric code
is minted.

| # | File or § | Old text | New text | Reason |
|---|---|---|---|---|
| E1 | §70 cell BD-109 | "Heavy, H₂ and aqueous regimes are labelled uncertified (P-15)." | "… labelled uncertified (meta P-15; §14.11, §55)." | The tag is undefined in the plan (G06-I1). |
| E2 | §54.8 case table | "PK-9 promotion … \| n/a" (M0–M1 column) | "PK-9 promotion … \| per promoted family (fixtures; §66.2)" | §66.2 G-SUB-PACK runs PK-9 at M1 (G06-I2). |
| E3 | §70.17 gate-to-producer index | "M1 \| G-XT-03 \| BD-360 \| Pass" | "M1 \| G-XT-03 \| BD-360 \| observed (FE-04; a track claim needs Pass)" | Lead answer: G-XT-03 keeps its M1 observed arm (G06-I3). |
| E4 | §14.10, §20.6 (ORC-09) | "reproduce ORC-09 (CCI = 45.200 and 51.727)" | "… and 51.727 at D = 0.84, T₁₀/T₅₀/T₉₀ = 220/270/330 °C, tolerance 1e−3 (R6 O-09)" | The second value had no input vector (G06-I4). |
| E5 | §70 cell BD-107 | "a fixture blend of two crudes known to be incompatible" | "… incompatible (the TOY §15.6 pair, labelled TOY; no real-crude screening claim until a sourced pair is registered)" | No sourced pair exists (G06-I7). |
| E6 | §16.2 `StepReceipt` comment | "else IntegrityFault → exit 8" | "else IntegrityFault → exit 3 (§60.9 Law)" | §60.9 is canonical for exits (G06-I10). |
| E7 | §14.12 | "`mths-n-v1` maps ship at M2–M3 with the first L2 reformer" | "… ship at M2–M3; the M1 L2 Smith card runs on P/N/A lumps from bin sub-accounts or a fixture PIONA" | M1 L2 timing (G06-I11). |
| E8 | §64.7 bucket | ORC-12 and ORC-23 under "M2–M4 [R]" | "ORC-12 and ORC-23: exact at M1 for G-PS-06 under `OracleAdmission`; `Estimated` until two-source promotion" | G-PS-06 row is canonical (G06-I12). |
| E9 | §66 G-INTEG-02 row | planted defects as listed | add "a planted sign error in the shear-removal term" | BD-309's cell names it; both run (G06-I16). |
| E10 | §60.9 812 row | owner forl-rulebook | "forl-rulebook; also raised by forl-emissions (INV-EMS-04)" | G06-I20. |
| E11 | §31.10 | "verified at 46e48c36102d, 2026-11-23" | "README verdict verified at 46e48c36102d; build pin FD-13 FA@47a8b993e9 (§59.3); feed re-read at f32c64a610fc (§59.6)" | Three revisions with three roles (G06-I23). |
| E12 | §31.10 KILL-FA-01 | "M3" | "M1–M3" | §67.2 is canonical for kills (G06-I24). |
| E13 | §60.9 (subcase) | — | 502 `migration_lock_held`: production write, freeze or receipt before OPEN-OWN-18 is ratified; forl-store; exit 6; fix NarrowClaim (fixture lane) | G06-I25. |
| E14 | §60.9 (subcase) | — | 502 `schema_change_without_migration`: post-freeze schema change without a migration record; forl-store; exit 6; fix SupplyInput{migration_record} | G06-I25. |
| E15 | §20.5, §14.10 | "`CustodyMeasurement, // TOV, FW, CTSh, CTPL, CSW, GSV, NSV …`" and "GSV = (TOV − FW) · CTSh · CTPL" | add the GOV stage: "TOV, FW, GOV, CTSh, CTPL, CSW, GSV, NSV"; "GOV = TOV − FW; GSV = GOV · CTSh · CTPL" | §57's four `VolumeStage` states TOV/GOV/GSV/NSV (G06-I26). |
| E16 | §60.9 (subcase) | — | 510 `prediction_receipt_late`: a `PredictionReceipt` sealed at or after its result's availability; forl-lab; exit 3 | G06-I6. |
| E17 | §60.9 (subcase) | — | 314 `planner_fitted_at_truth_theta`: planner receipt fitted at θ*; evaluator; exit 7; battery refused | G07-I9. |
| E18 | §60.9 (subcase) | — | 715 `two_family_tilt`: a weighted estimate with two tilted hazard families; forl-scenario; exit 3 | G07-I10. |
| E19 | §60.9 (subcase) | — | 714 `lever_rung_unqualified`: G-SP-LEVER freeze with an unadmitted rung; forl-world, forl-arena; exit 3; fix declare decision_only | G07-I11. |
| E20 | §60.9 (subcase) | — | 601 `receipt_transplanted`: replay receipt bound to another run or catalogue; forl-vv; exit 8; fix RerunOnAdmittedCatalogue | G07-I18. |
| E21 | §60.9 (subcase) | — | 510 `tree_conditioned_on_unavailable_info`: scenario tree reads unavailable information; forl-plan; exit 3; Red certificate | G07-I18. |
| E22 | §60.9 (subcase) | — | 401 `gym_sis_move`: gym move of class DC-SIS; forl-warrant (forl-gym precheck mirrors); exit 7; `Fix::None` | F1-I10. |
| E23 | §60.9 (subcase) | — | 715 `foil_out_of_lever_scope`: FOIL-1 on a W1 manifest; forl-baselines; exit 3; fix drop until BD-261 | G08-I11. |
| E24 | §60.9 (subcase) | — | 715 `oc_undeclared` and 715 `study_value_undeclared` (payload names the field); forl-arena; exit 3; fix RegisterStudy | Principles 5 and 6, all [U] values. |
| E25 | §60.9 (subcase) | — | 705 `studydecl_not_frozen`: unfrozen `StudyDecl` at `confirm_commit`; forl-arena; exit 3 | G08-I30. |
| E26 | §60.9 (subcase); §41.5 | `season_run --lane dev\|discovery` | add "(discovery from M2; at M1 refused 715 `lane_not_served`)"; new subcase 715 `lane_not_served`, forl-arena, exit 3 | §40.8 M1 ships the dev lane only (G08-I27). |
| E27 | §60.9 802 row | owner forl-market | "family owner forl-market; emitted by forl-arena (§40.4)" | G08-I26. |
| E28 | §15.5 | IW-01 damage slots with `forl-integrity` at M0 | "M0: damage accounts on `StreamState`; M1: slots in forl-truth; M4: forl-integrity" | §60.3 phases (G07-I1). |
| E29 | §38.7 | `SamplingLawReceipt` at M2 | "M1" | §60.3 and BD-148 (G07-I7). |
| E30 | §63.6 | "redacting Debug" | "no Debug impl (§24.2, §40.2); compile_fail test" | G07-I8. |
| E31 | §70 cell BD-154 | "BET-SP-6 band" | "BET-SP-06 band" | `BET-<AREA>-<NN>` grammar (G07-I3). |
| E32 | §70 cell BD-129 | "the checker shares no code path with the solver (lint)" | "… (lint L-9, check-scope; planted solver import must fail)" | Lint unnamed (G07-I17). |
| E33 | §66.3 G-SP-01 | "INV-SP-01/03/05" | "INV-SP-01/03/05/13" | §13.10 lists INV-SP-13 (G07-I15). |
| E34 | §60.9 931–934 band row | owner forl-opt | "band owner forl-opt; each subcase emitted by the crate its row names" | G07-I16. |
| E35 | §16.9 G-PS-03 | "On each M1 archetype" | "On each named M1 synthetic world (an archetype claim needs its own run)" | G07-I13. |
| E36 | §22.11 | "an evaluator artifact (forl-gym, E)" | "adjudicated in forl-events (`hse`); the in-season evaluator runs in forl-gym" | §66.9 owner (G08-I3). |
| E37 | §70.17 | "M1 \| G-HSE-03 \| BD-373" | "M1 \| G-HSE-03:in-season \| BD-373; composite G-HSE-03 after :fixture and :in-season" | DL-03 suffixes canonical (G08-I4). |
| E38 | §60.3 forl-gym-contract; §37.8 | `PositionMandate` home §31.5 (Treasury, M3) | add `PositionMandate`/`PositionMandateRef` to forl-gym-contract (M1); forl-treasury consumes it; declared wherever FOIL-7 applies | F1-I6, G08-I5. |
| E39 | §66.3 G-WAR-01 | Fail → "M0 does not close" | add "M1 arm (INV-WAR-3): Fail → M1 does not close" | G08-I9. |
| E40 | §70 cell BD-166 | "Each cast beats naive policies on the battery's own streams" | "… (read through §36.5: only certified-bound orderings are required)" | G08-I10. |
| E41 | §60.3 | `AttributionColumns`, `ControlVariateSpec`, `ControlMean` in forl-arena | add "declaration-only `AttributionDecl` in forl-gym-contract; E crates compute E-local records; forl-arena assembles and byte-checks" | G08-I12. |
| E42 | §60.3 forl-gym-contract | — | add evaluator-only `OracleProblem` (built by forl-world from truth; consumed by forl-baselines) | G08-I13. |
| E43 | §66.4 G-MKT-01 | "Kendall τ ≥ 0.8, value differences inside the CIs" | "identical order (with three casts, τ = 1); per cast, the (1 − 2α) CI of the paired MX1 − MX0 value difference lies inside a declared ±Δ_MKT; OC declared in the `StudyDecl`" | G08-I14. |
| E44 | §66.9 G-TANK-05 | "(reblend, downgrade, hold and retest)" | "(reblend, downgrade, hold and retest, reprocess)" | §20.6 (G08-I17). |
| E45 | §66.4 G-GYM-01 | "From M2, a latency arm: … A two-host arm: …" | "From M2, a latency arm: … At M1, a two-host arm: …" | §34.8 "M1; latency arm M2" (G08-I19). |
| E46 | §66.4 G-GYM-02 | "every applicable foil passes G-GYM-03" | add "(the composite record is written by BD-169 after G-GYM-03; arm 3 runs on the dev lane)" | Ordering (G08-I16). |
| E47 | §34.8 G-GYM-07 | "zero … enthalpy balance failures … at the declared tolerance" | "… enthalpy within the declared card band (103 reported separately; outside the band the season is invalid)" | §27.2 (G08-I20). |
| E48 | §70 cell BD-185 | "Produces FIRST-CONTRAST (§70.5 predicate)" | "(§66.4 predicate)" | G08-I23. |
| E49 | §20.6 | "about 126 paired days"; "≈ 4.6 … ≈ 9.1–22.8" | "125.58 paired days"; "4.56 … 9.11–22.78" | Match §38.5/§66.9 (G08-I25). |
| E50 | §38.8 M2 row | "`ControlMean` estimators" | add "at M1 KILL-GYM-PAIR's fallback uses the E_innov known-mean estimator only" | G08-I28. |
| E51 | §37.9 `CostColumns` comment | "/* tokens, wakes */" | "/* tokens, wakes, information purchases (price also debited as cash, §35.6) */" | G08-I32. |
| E52 | §60.3 | composer of forecast scoring not named | add `forecast_ledger` module in forl-arena (V) for BD-132 | G08-I33. |
| E53 | §64.10 | "N = ⌈((z₁₋α/₂ + z₁₋β)·σ_paired/Δ)²⌉" | add "then increase N until the noncentral-t power at Δ is ≥ 1 − β" | The z-formula gives 0.789 at σ/Δ = 1 (G08-Q6d). |
| E54 | §67.2 KILL-GYM-PAIR | "paired/unpaired ratio < 20" | "… < 20, read on the interval bound unfavourable to pairing (confidence declared); OC declared before the run" | G08-Q5g, Q6b. |
| E55 | §20.6 `CoaState` | no transition into `Withdrawn` | "`Withdrawn`: from Released or Held by an explicit recorded withdrawal act; terminal; a lift refuses 403" | G08-Q8c. |
| E56 | §35.7 handoffs | "A handoff with no acknowledgement or action by its deadline is dropped" | add "a reply at exactly the deadline is late (half-open windows, §25.4)" | G08-Q8b. |
| E57 | §35.5 | escalation trigger rule for 711 | add "a registry-attached critical trigger does not count as the author's escalation trigger" | G08-Q8a. |
| E58 | §70 cell BD-163 | "(P-08)" | "(meta P-08; App. D.3 item 4)" | F2-I8. |
| E59 | §44.10 INV-WAR-13/17/19/20 | no owning bead | add the owner note "BD-158 (forl-warrant `full`, M1)" to the §70 bead table row for BD-158 | G08-Q7. |
