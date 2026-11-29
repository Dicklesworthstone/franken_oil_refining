# P1 errata applied by I2 (12_partIX.md, 13_partX.md)

Scope: every S1–S5 row whose first-named target is §57–§69, including every "§60.9 (subcase)" row. The backups are
`plan_parts/.bak_pre_dref/12_partIX.md.pre_P1` and `13_partX.md.pre_P1`. Line numbers are for the edited files. "+handoff"
means a block for another file is in `P1_errata_handoff.md`. check_gates.py and check_beads.py were run read-only after
the edits: missing/late/ghost are all 0, there are 0 cycles and `promoted_failures False`.

## Reconciliation of duplicate or conflicting subcase keys

- **Registry-lock freeze.** S1 E12 proposed 304 `freeze_without_ruling`, S2 43 proposed 506 `registry_lock_unratified` and
  S3 E13 proposed 502 `migration_lock_held`, all for one trigger. One key, 304 `freeze_without_ruling` (Authority, exit 7,
  forl-store), now governs. 502 means a moved anchor and 506 a missing input, so either would change that code's meaning.
  The other two spellings become aliases in `registries/aliases.toml` (12_partIX.md:1120, note :1153).
- **Durable keys before OPEN-OWN-19.** S2 44 `key_class_not_durable` covered two triggers, one of which S4 24
  `custody_adr_missing` also covered. They are split, both under 304:
  - `custody_adr_missing` (forl-signer) covers a production-key request, ceremony or slot activation.
  - `key_class_not_durable` (forl-store append hook) covers a durable append of a dev-key record (INC0).
- **715 study declarations.** S2 50 and S4 38 `operating_characteristic_undeclared` match S3 E24 `oc_undeclared`, and S4 39
  `study_parameter_undeclared` matches S3 E24 `study_value_undeclared`. The first spelling of each pair is canonical and the
  S3 spellings are aliases.
- **109.** S2 37's `clock_finer_than_physics` is the 109 row key, not a subcase. Its trigger now sits in the main row, and
  S1 E10's four forl-types subcases are listed there and in the EDR table.
- **RefusalRow.** S1 E7 and S2 5 proposed different struct shapes. They are merged into one struct.
- After the edits the EDR table holds 70 rows and 83 subcase keys, with no duplicates. Each family name was checked
  against its main row, and each subcase takes its row's exit.

## S1

- S1 E4 · apply · 12_partIX.md:1529 · `job_budget: JobBudgetDecl` added to `RunnerNeutralRun`.
- S1 E5 · apply · 12_partIX.md:721 · forl-wire gains `JobBudgetDecl` (S0 mirror, xtask parity check).
- S1 E7 · adapt · 12_partIX.md:925, :940 · merged with S2 5. Wrote: "owner: CrateName, // the registry owner: the first crate in the Owner cell" and "raised_by: OwnerSet, // the Owner cell: non-empty, ordered, owner first; every crate that constructs the code (a registered raise site), with its first phase". Subcase gains `raised_by: Option<OwnerSet>`. FixKind gains "None { why: String } }   // written `Fix::None { why }`; only where INV-SG-7 finds no installed surface for the remedy".
- S1 E8 · apply · 12_partIX.md:1003–1004 · 513 and 514 exit set to **7**.
- S1 E9 · adapt · 12_partIX.md:986, :988, :1088, :1090 · wrote out the R1 §3.5 keys for 301–313 and 401–408. The EDR cells now read "306 cumulative_envelope" and "312 grant_exceeds_doa (§44.3 step 312: deployment cap, ceiling and DoA)".
- S1 E10 · apply · 12_partIX.md:1111–1113, :1133, :1147 · forl-types subcases for 109 and 511, and the forl-runtime subcase for 719, are in the EDR table. The WK0 phase line is at :1192.
- S1 E11 · apply · 12_partIX.md:1127 · 505 `mid_log_corruption`.
- S1 E12 · adapt · 12_partIX.md:1120, :1128, :1134 · 304 `freeze_without_ruling` absorbs the S2 43 and S3 E13 keys (see reconciliation). 506 `scratch_store_designated` and `store_designation_insufficient`, and 601 `same_machine_rehash`, were added as proposed.
- S1 E13 · apply · 12_partIX.md:1443 · §62.3 "refuse to open with 505 `mid_log_corruption`, exit 8".
- S1 E14 · apply · 12_partIX.md:193 · INV-QTY-03 "113 (and 112, raised by `forl-assay`, when an operand is a bare grade name)".
- S1 E15 · adapt+handoff · 12_partIX.md:281 · wrote "M0: `forl-qty` with `HeatingValueBasis` and `RinGal` (the single §57.4 definition, BD-043), and `calendars.toml` …; M1: the `ghgrp` calendar." This keeps the existing M0 line. The INV-INTEG-06 change goes to 05_partIII_c.md.
- S1 E17 · apply · 12_partIX.md:297 · forl-clock "consumes `forl-runtime`'s Philox seed tree".
- S1 E18 · apply+handoff · 12_partIX.md:861 · §60.7 "sources (schema BD-035, WK0; rows BD-375, BD-048)". The BD-032 change goes to beads_a.txt.
- S1 E19 · apply · 13_partX.md:644 · "§49.8 (a)–(i)". The BD-296 part is already in beads_a.txt:485–486.
- S1 E23 · adapt · 13_partX.md:869 · merged into the existing M1 list. Wrote "…, multi-agent non-interference, and all three `SolverRegion` cancellation schedules in §58.8 (BD-311)."
- S1 E34 · apply+handoff · 13_partX.md:1122 · one-row and alias sentence in the §69.2 intro. The §70.16 change goes to tmpl.md.
- S1 E35 · apply+handoff · 13_partX.md:1036, :1157 · F7 and OPEN-OWN-03 now read "outreach from WK0". For consistency, RISK-06 (:1056), §69.8 (:1310) and G-DATA-01 (:704) were also changed; G-DATA-01 now reads "Outreach opens at WK0 (§5.4) and OT review at M0". The §L.2 change goes to 15_appendices.md.
- S1 E38 · apply · 13_partX.md:1111 · now "after ADR-029"; the wording was later merged with S5 25.
- S1 E45 · adapt · 13_partX.md:1280 · xtask raises 505, 506 and 601 (BD-038), so the proposed "no FORL-REF code" is false for the archive verifier. Wrote "xtask lints and the bead importer exit with §60.9's exit meanings and no `FORL-REF` code: 2 …, 8 …. The `xtask archive` verifier (BD-038) is the exception: it raises the registered 505, 506 and 601 subcases (§60.9)."
- S1 E46 · apply · 12_partIX.md:878 · `planned` is declared inside the §60.3 range; a missing or out-of-range value fails `xtask loc`.
- S1 E47 · apply · 12_partIX.md:1536 · WK0 receipts carry the `forl.receipt.v1` tag; BD-045 decodes and supersedes them.
- S1 E53 · adapt · 12_partIX.md:1511–1516 · named the DTOs. Wrote "lane: LaneTag, // S0 wire DTO of `EvidenceLane` …; its owner validates it on decode", "gate_eligible: EligibilityScopeDto" and "gate_runs: Vec<GateRunRefDto>, // … forl-vv validates them". `LaneTag` is the forl-types item from I3's S1 E52 handoff.
- S1 E73 · apply · 13_partX.md:575 · INV-VV-06: NotApplicable versus Pending.

## S2

- S2 5 · adapt · 12_partIX.md:925 · merged with S1 E7. It uses an `OwnerSet` (non-empty, ordered, with phases) in place of `Box<[(CrateName, Phase)]>`.
- S2 6 · apply · 12_partIX.md:986 · "forl-claim raises 301 (GRD-RET-WALL) and 313 (GRD-RET-IMPORT) at M0".
- S2 7 · apply · 12_partIX.md:973 · 202 "forl-claim (GRD-RET-LANE, M0)".
- S2 8 · apply · 12_partIX.md:1086 · 213 raisers: forl-claim and forl-public at M0, forl-calib at M1.
- S2 9 · apply · 12_partIX.md:1000 · 510 owner cell adds forl-claim `registration` and forl-ingest `vintage_not_observed`.
- S2 10 · apply · 12_partIX.md:1192 · M0 phase line. A WK0 line was also added for the WK0 raisers of S1 E10, E11 and E12.
- S2 11 · adapt · 12_partIX.md:1192 · wrote "M1: 7xx (except the 715 M0 subcase above and 719 `runtime_entropy_mismatch`, WK0), …".
- S2 12 · apply · 12_partIX.md:770 · forl-public gains `ForecastQuestion` and depends on src. For consistency, the §60.4 M0 cell (:802) now reads "public (site table, `ForecastQuestion`)".
- S2 13 · apply · 12_partIX.md:779 · forl-cli depends on ingest and public, with the M0 verbs listed.
- S2 16 · apply · 12_partIX.md:727 · forl-basis gains the `ExactApportioner` and `RealizabilityOracle` interfaces. For consistency, forl-balance (:729) adds "basis" to its deps and becomes the sole implementation.
- S2 18 · apply · 12_partIX.md:1024 · 911 and 914 fixes written as `Fix::None { why }`.
- S2 19 · apply · 12_partIX.md:1024 · forl-basis raises 911 and 914 (K0 isomer-id guard, M0).
- S2 20 · apply · 12_partIX.md:1026 · forl-basis raises 917 (layout bind guard, M0). The EDR `lump_bound_as_molecule` raisers (:1099) were changed to match.
- S2 25 · adapt · 12_partIX.md:276 · named the keys. Wrote "(109 `non_integral_period`) and for `SimTimeNs` overflow (109 `sim_time_overflow`)".
- S2 26 · apply · 12_partIX.md:174 · "// total order (§25.4)".
- S2 27 · apply · 12_partIX.md:986 · the 301–313 keys, including the 308 note (same edit as S1 E9).
- S2 34 · adapt · 13_partX.md:931 · added the fail-closed key. Wrote "…declared in G-M0-FIDELITY's `StudyDecl` before scoring (§67.1; 715 `operating_characteristic_undeclared` otherwise, and the arm stays Pending)".
- S2 35 · apply · 12_partIX.md:718 · forl-types `KeyClass { NonDurableDev, Durable }`.
- S2 36 · apply · 12_partIX.md:1793 · §63.9 "key-class tag check at append in forl-store (304 `key_class_not_durable`)".
- S2 37 · adapt · 12_partIX.md:965 · the key is 109's row key, so no subcase row was added. The trigger and `Fix::None { why: "declare a finer physics clock" }` went into the main 109 row, which now lists the four subcases.
- S2 39 · apply · 12_partIX.md:1114 · 208 `lane_set_empty`.
- S2 40 · apply · 12_partIX.md:1115 · 212 `lifecycle_transition_unevidenced`.
- S2 41 · apply · 12_partIX.md:1151 · 917 `isomer_class_kind_mismatch`.
- S2 42 · apply · 12_partIX.md:1110 · 105 `extent_drives_species_negative`.
- S2 43 · adapt · 12_partIX.md:1120 · merged into 304 `freeze_without_ruling`; the proposed key is an alias. A durable write before an owner ruling is an authority failure, and 506 means a missing input.
- S2 44 · adapt · 12_partIX.md:1121 · split with S4 24. This key keeps only "a durable append of a record signed with a `KeyClass::NonDurableDev` key; INC0" and is raised by the forl-store append hook.
- S2 45 · adapt · 12_partIX.md:1119 · 303 `presence_step_missing`, with the home changed from "§45" to "§63.3, §66.3 G-WAR-02", where the presence step is defined.
- S2 46 · apply · 12_partIX.md:1149 · 902 `registry_load_rejected`.
- S2 47 · adapt · 12_partIX.md:1123 · 311 `planned_card_rate_over_budget`, with the home given as "§23.10, BD-101" and "enforcement at enqueue stays INV-WAR-9 (M1)".
- S2 48 · apply · 12_partIX.md:1135 · 601 `close_reason_malformed`.
- S2 49 · apply · 12_partIX.md:1136 · 601 `auditor_not_independent`.
- S2 50 · adapt · 12_partIX.md:1142 · canonical spelling, with S3's `oc_undeclared` as its alias. The trigger now covers bet runs ("a statistical gate, kill or bet run …; never defaulted").
- S2 51 · adapt · 13_partX.md:584 · merged with S4 10 at the end of the OC bullet. Wrote "A statistical run whose OC is not declared before the run refuses 715 `operating_characteristic_undeclared` (exit 3; fix `RegisterStudy`): the OC is never defaulted, and a bet arm without one stays `Untested`. A preregistration value the plan leaves open refuses 715 `study_parameter_undeclared` the same way when it is missing (§60.9)."
- S2 52 · adapt · 13_partX.md:641–642 · wrote "OC (§66.1) for the §50.4 (e) held-out arm: p_good and p_bad [U], declared in the `StudyDecl` before the run with n = the actual automatic matches (715 `operating_characteristic_undeclared` otherwise)". G-M0-FIDELITY got a matching OC sentence.
- S2 68 · adapt · 13_partX.md:224 · G-VV-RGR-10 gets the independence rule and "otherwise 601 `auditor_not_independent`".
- S2 69 · adapt · 13_partX.md:961 · wrote "above the bound declared per family before each quarterly run (715 `study_parameter_undeclared` otherwise)" and "survivors < 10% in every family, never pooled".
- S2 70 · adapt · 13_partX.md:957 · wrote "two `CapHit` receipts (scheduled `xtask loc` measurements above the 15% cap) **in one milestone**, at the cadence declared in `registries/loc_budget.toml` (an undeclared cadence reads Pending; episodes are diagnostic)". §60.8 item 7 (12_partIX.md:889) was changed to match.

## S3

- S3 E8 · adapt · 13_partX.md:283 · added to the bucket's consumer cell: "ORC-12 and ORC-23 run exact at M1 for G-PS-06 under their `OracleAdmission` (an unpinned admission leaves the arm Indeterminate and G-PS-06:M1 not Pass), and their rows stay `Estimated` until two-source promotion".
- S3 E9 · apply · 13_partX.md:828 · G-INTEG-02 adds the BD-309 shear-sign planted defect.
- S3 E10 · apply · 12_partIX.md:1019 · forl-emissions also raises 812.
- S3 E13 · adapt · 12_partIX.md:1120 · `migration_lock_held` is an alias of 304 `freeze_without_ruling`. Using 502 would change 502's meaning, which is stale anchor.
- S3 E14 · apply · 12_partIX.md:1126 · 502 `schema_change_without_migration`.
- S3 E16 · apply · 12_partIX.md:1129 · 510 `prediction_receipt_late`.
- S3 E17 · apply · 12_partIX.md:1124 · 314 `planner_fitted_at_truth_theta`.
- S3 E18 · apply · 12_partIX.md:1144 · 715 `two_family_tilt`.
- S3 E19 · apply · 12_partIX.md:1141 · 714 `lever_rung_unqualified`.
- S3 E20 · apply · 12_partIX.md:1137 · 601 `receipt_transplanted`.
- S3 E21 · apply · 12_partIX.md:1130 · 510 `tree_conditioned_on_unavailable_info`.
- S3 E22 · apply · 12_partIX.md:1125 · 401 `gym_sis_move`.
- S3 E23 · apply · 12_partIX.md:1145 · 715 `foil_out_of_lever_scope`.
- S3 E24 · adapt · 12_partIX.md:1142–1143 · `oc_undeclared` and `study_value_undeclared` are aliases of the S2 and S4 canonical keys.
- S3 E25 · apply · 12_partIX.md:1140 · 705 `studydecl_not_frozen`.
- S3 E26 · apply+handoff · 12_partIX.md:1146 · 715 `lane_not_served`. The §41.5 change goes to 09_partVI.md.
- S3 E27 · apply · 12_partIX.md:1017 · "802 emitted by forl-arena (§40.4)".
- S3 E30 · apply · 12_partIX.md:1712 · seed-bearing types get no `Debug` impl at all, checked by a `compile_fail` test.
- S3 E33 · apply+handoff · 13_partX.md:649 · "INV-SP-01/03/05/13 green … (§13.10)", which matches 03:473. The BD-152 change goes to beads_b.txt.
- S3 E34 · apply · 12_partIX.md:1031 · "band owner forl-opt; each subcase emitted by the crate its row names".
- S3 E38 · apply+handoff · 12_partIX.md:743 · `PositionMandate` and `PositionMandateRef` move to forl-gym-contract (M1). The §31.5 and §37.8 changes go to 07 and 08.
- S3 E39 · apply · 13_partX.md:647 · G-WAR-01 Fail adds "a Fail of the M1 arm (INV-WAR-3): M1 does not close".
- S3 E41 · apply · 12_partIX.md:743, :776 · `AttributionDecl` goes in gym-contract; E crates compute the records, and forl-arena assembles and byte-checks them.
- S3 E42 · apply · 12_partIX.md:743 · evaluator-only `OracleProblem`.
- S3 E43 · adapt · 13_partX.md:676 · made ±Δ_MKT `[U]`, added "a non-rejection never passes" and "(715 `operating_characteristic_undeclared` otherwise)".
- S3 E44 · apply · 13_partX.md:824 · G-TANK-05 adds "reprocess".
- S3 E45 · apply · 13_partX.md:665 · "At M1, a two-host arm".
- S3 E46 · apply · 13_partX.md:666 · BD-169 composite record; arm 3 runs on the dev lane.
- S3 E52 · adapt · 12_partIX.md:776 · the row's `forecast_ledger` would collide with forl-ingest's sole decoder (§10.2). Wrote "the `forecast_ledger` scoring module for BD-132 (M1), composing the registrations admitted by `forl-ingest`'s `forecast_ledger` (§10.2; never re-decoded here), BD-312 vintages and `forl-calib` scoring" and added the dep "ingest (M1 `forecast_ledger`)". This is V → V, with no cycle.
- S3 E53 · adapt · 13_partX.md:357, :368 · added the noncentral-t rule with recomputed figures: "N = 17 gives 0.789 at σ/Δ = 1 … N = 21, 71 and 422 at σ/Δ = 1, 2 and 5". For consistency, the worked case reads "raises them to 18,364 and 12 (8 seasons give power 0.646; recomputed, P1)".
- S3 E54 · adapt · 13_partX.md:934 · wrote "read on the interval bound unfavourable to pairing at a declared confidence (NotFired only if that bound clears 20); OC declared in the `StudyDecl` before the run (715 `operating_characteristic_undeclared` otherwise)".

## S4

- S4 2 · adapt · 13_partX.md:677 · the text as proposed, plus "(an undeclared pooled test or MC multiplier z refuses 715 `study_parameter_undeclared`)".
- S4 8 · apply · 13_partX.md:807 · G-CVC-02 OC (0.987 at 0.90; P(pass) ≤ 0.10 only for p_bad ≤ 0.81 or ≥ 0.97; recomputed exactly).
- S4 9 · apply · 13_partX.md:681 · G-M1-RECON OC and KILL-M1-RECON P(fire) (4.6 × 10⁻⁵, 0.022, 0.458; recomputed).
- S4 10 · adapt · 13_partX.md:584 · merged with S2 51 (quoted above) and placed after the liveness sentence.
- S4 12 · adapt · 12_partIX.md:1116 · the EDR row was added as proposed. §69.7 lists only P1 keys that Part X uses, and this key is not used there.
- S4 13 · adapt · 12_partIX.md:1131 · same as S4 12, for 510 `threshold_changed_after_fit`.
- S4 14 · adapt · 12_partIX.md:1132 · same as S4 12, for 510 `scored_output_as_input`.
- S4 15 · adapt+handoff · 13_partX.md:941 · no gate id was minted, because check_gates needs a §70.17 producer. Wrote "The fallback's own gate (§67.1) is BD-193's named evidence check `kill_m1_arch_fallback_acceptance` (no gate id is minted). Demotion arm: … a planted promotion refuses 212 `no_claim_in_domain`. Refit arm: … (Pending until then). The M1 exit accepts Fired once the demotion arm passes". The lead option to mint the id is in the handoff file.
- S4 17 · apply · 13_partX.md:1234 · DR-10 count declared; undeclared refuses 506 `m2prime_count`. The §69.7 506 row (:1266) now cites DR-10.
- S4 18 · apply+handoff · 13_partX.md:672 · G-SG-03 "power 0.946 … (P(pass) 0.040 at 50%; §45.10)", recomputed as 0.9456. The BD-204 change goes to beads_b.txt.
- S4 19 · apply · 13_partX.md:675 · G-WAR-03 is known-answer scoring with no OC.
- S4 22 · adapt · 12_partIX.md:1138 · one row together with S4 23, with the trigger "§30.8: a credit lot outside its vintage window; …". It is not in §69.7 because Part X does not use it.
- S4 23 · adapt · 12_partIX.md:1138 · shares the row with S4 22.
- S4 24 · adapt+handoff · 12_partIX.md:1122 · split with S2 44 (see reconciliation). The §44.1 change goes to 09_partVI.md. It is not in §69.7 because Part X does not use it.
- S4 26 · apply · 13_partX.md:953 · KILL-WAR-P per-class margin and complete panel; an undeclared margin refuses 715.
- S4 29 · apply · 12_partIX.md:1118, 13_partX.md:876, :1275 · 301 `competing_tenant_shared_digest` row, the GRD-CONDUCT-01 Fail cell and the §69.7 P1 row.
- S4 37 · adapt · 13_partX.md:266 · wrote "- M2 and M3: the admitted set stays PD-01..06 and PD-08 (denominator 7; the M3 exit needs 7/7);". The existing M4 line already says PD-07 enters at M4.
- S4 38 · adapt · 12_partIX.md:1142, 13_partX.md:1275 · merged with S2 50. Raised by forl-vv (M0) and forl-arena `study_declare` (M1); listed in §69.7.
- S4 39 · adapt · 12_partIX.md:1143, 13_partX.md:1275 · canonical key, with S3's `study_value_undeclared` as its alias; listed in §69.7.

## S5

- S5 10 · apply · 13_partX.md:208 · G-VV-RGX-05 "material" threshold is declared and frozen; otherwise 715, or 510 `registration` if late.
- S5 11 · apply · 13_partX.md:729 · G-M3-SIMPLEX-P planted and honest cases.
- S5 12 · apply · 13_partX.md:674 · G-SG-05 planted and honest cases.
- S5 15 · adapt · 13_partX.md:266 · merged into the S4 37 line as "(denominator 7; the M3 exit needs 7/7)".
- S5 18 · adapt · 12_partIX.md:1117, :1139, :1148, :1150 · four rows placed in code order, with the trigger homes named: "§29.6 INV-CON-03" for the two forl-contract keys, "§33.3, §39.3" for `w2_site_count_out_of_range` (forl-world `multi-site`, M5) and "§23.10, §23.12 OPEN-WF-01: a `DevHypothesis` error-hazard truth coupling on any scored, sealed, confirmation, pilot or published lane" (forl-workforce, M4). 704's exit is 7, as its main row shows. No duplicates.
- S5 21 · apply · 13_partX.md:741 · "(MARKED-SEASON-CHECKS; §37.5 predicate)".
- S5 22 · apply · 13_partX.md:749 · W-4 row after G-M6-EXT (§70.17 already has "M4 | W-4 | BD-323").
- S5 23 · apply · 12_partIX.md:755 · forl-world gains "integrity (M4 `workforce`; …)". E → K is allowed, and forl-integrity does not depend on world.
- S5 25 · adapt · 13_partX.md:1111 · merged with S1 E38. Wrote "after the highest ADR in force (ADR-029 at EDR close, so the next is ADR-030, §0.3); the number is assigned at ruling time."
- S5 34 · apply · 13_partX.md:1253 · OPEN-M6-01 is recorded by BD-274 as an `owner_rulings.toml` row.

## Other edits in I2 files

- **§69.4** (13_partX.md:1191): added "a durable write under the lock refuses 304 `freeze_without_ruling` (§60.9)", to match the merge.
- **§69.7** (13_partX.md:1275–1276): added a P1 keys row and a 212 `no_claim_in_domain` row for KILL-M1-ARCH.
- **§60.9 P1 note** (12_partIX.md:1153): no code is minted, the aliases are listed, and the phase and fixture rule is stated.
- **I3 handoffs applied in I2 files** (logged in the handoff file so the lead does not re-apply them):
  - S1 E20, BET-VV-04: 13_partX.md:993 and :1019.
  - S1 E52, `LaneTag` and `GuardCheck`: 12_partIX.md:718.
  - S2 60, 3b: 13_partX.md:642.
  - S3 E35, G-PS-03: 13_partX.md:810.
