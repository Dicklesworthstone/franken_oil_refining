# P3R errata applied, integrator I2 (`12_partIX.md` §57–§63, `13_partX.md` §64–§69)

Backups: `planning/plan_parts/.bak_pre_dref/12_partIX.md.pre_P3R` and `13_partX.md.pre_P3R` (`cp -n`, before the first
edit). Inputs: `P3R_errata_R1.md`, `P3R_errata_R2.md`, `P3R_errata_R3.md`, `P3R_errata_lead.md`, checked against
`P3R_rulings_R*.md`, the P1 and P2R applied logs and `LEAD_INTEGRATION_LOG.md`. No conflict with an applied P1 or P2R
erratum was found: R1 E1 extends the P1 S1 E45 sentence and does not reverse it. Lead L-E1 targets §49.3 (I3), so it
is not counted here. No handoffs. No numeric code was minted, and every new subcase takes its family row's exit.
OC numbers were recomputed with scipy (R2 E18, R2 E20; see the notes).

## Rows

- R1 E1 · adapt · 13_partX.md:1285 · §69.7: the four named exceptions (i)–(iv) as proposed, set as a nested list. Two
  adaptations: the closing sentence moved to the lead-in, so it does not fold into item (iv), and ruling 4's
  closed-list rule was added. Wrote: "Four named exceptions carry registered codes; every other xtask check exits 2,
  5, 6 or 8 with no `FORL-REF` code. The list is closed: a later xtask code needs its own named exception here (P3R-R1
  ruling 4)." The 602 relay is grounded in BD-088 ("A loosened tolerance without an ADR refuses 602").
- R1 E2 · adapt · 12_partIX.md:1115, :1135, :1137–1138, :1145, :1172 · the six rows, text as proposed, placed in
  code order rather than all after `strict_string_parse`, because the block "is in code order" (P1 S5 18 precedent):
  112 `grade_token_bare_name` after the 109 rows; 505 `derived_id_mismatch` after `mid_log_corruption`; 508
  `check_licence_taint` and 509 `check_licence_no_fit` after the 506 row; 512 `check_licence_pack_refused` after
  `strict_string_parse`; 902 `canonical_decode_rejected` after `w2_site_count_out_of_range`. For consistency, the
  "P1 rows" heading and paragraph (:1175) now say "rounds P1, P2R and P3R". The paragraph adds "A row whose raiser is
  outside its code's Owner cell (for example forl-types or xtask) names that raiser; the Owner cell stays as printed,
  and the code's own raisers keep their keys (P3R-R1 rulings 1, 9 and 36)". The Phases M0 line (:1220) adds the three
  `check_licence_*` subcases (xtask, BD-092).
- R1 E3 · apply · 13_partX.md:870 · G-WS-01 covers every online §60.5 lint; `arm: None`.
- R1 E4 · apply · 12_partIX.md:818 · L-1 gains `edge_not_in_crate_table`, `dev_edge_forbidden` and `dev_edge_cycle`
  (P3-L2). These are xtask lint findings (exit 8, no `FORL-REF` code), so they are not §60.9 subcases.
- R1 E5 · apply · 12_partIX.md:1216 · the WK0 phase line names 902 `canonical_decode_rejected`, 505
  `derived_id_mismatch` and 112 `grade_token_bare_name` (forl-types). The line was rewrapped.
- R1 E6 · apply · 12_partIX.md:719 · forl-types: `GradeToken`, the §61.5 claim parts, the §57.4 M0 additions and the
  §41.8 payload types. Merged with R3 E15 in the same clause (see there).
- R1 E7 · apply · 12_partIX.md:399 · `scratch: ScratchQuota` added to the `JobBudget` sketch. §62.6 `JobBudgetDecl`
  mirrors the §58.5 fields, so it needs no edit.
- R1 E8 · apply · 13_partX.md:1100 · §69.1: one `owner_rulings.toml` row for OPEN-R1-04 (`owner_role = "lead"`, P1 S1
  G01-Q9 verified), read by §62.1's registry lock.
- R1 E11 · apply · 12_partIX.md:1706 · §63.4 signer verifier: forl-warrant FD-21 at M1 (BD-081), hosted in
  forl-warrantd from M2 (BD-223), one implementation.
- R1 E12 · apply · 12_partIX.md:1330 · §61.5 sketch comment as proposed, split over three comment lines.
- R1 E13 · apply · 12_partIX.md:733 · forl-unitops gains the declared `balance` edge. K3 → K2 is legal; balance's deps
  are stream, claim and basis, so the edge is acyclic.
- R1 E14 · adapt · 12_partIX.md:1034 · the 941–944 Owner cell splits 941–943 (flowsheet, K-layer DAE lane) from 944
  (forl-clock, on the E-layer driver's push), as ruled. The method name was dropped, because §24.2 (06_partIII_d.md:45)
  types `PlantWorld.events: EventQueue` as forl-events' ("// forl-events (§25.6)"), while ruling 29 calls it "BD-060's
  `EventQueue`" (forl-clock). Wrote: "forl-clock (944, raised by forl-clock's canonical-order push when the E-layer
  driver pushes the lane's `EventKey`; the K lane never calls forl-clock)". **Lead note:** the home of `EventQueue`
  (forl-events in §24.2, forl-clock/BD-060 in ruling 29 and BD-277) is unresolved. No erratum asks for a change.
- R1 E18 · apply · 12_partIX.md:735 · forl-emissions reads flowsheet port states passed in by the composer, with no
  flowsheet edge.
- R2 E1 · apply · 12_partIX.md:756 · forl-world gains the `flowsheet` edge (E → K4, acyclic).
- R2 E3 · apply · 12_partIX.md:749 · forl-truth gains the `gym-contract` edge (E → K1; gym-contract deps are types,
  qty and claim, so it is acyclic).
- R2 E4 · apply · 12_partIX.md:744 · forl-gym-contract holds the `IdentCert` family and the hazard-law record.
- R2 E12 · apply · 12_partIX.md:1001 · the 510 `registration` trigger is widened to a late study field, and forl-calib
  is added as raiser (M2). §64.5 RGX-05 already reads "510 `registration` if late".
- R2 E15 · apply · 12_partIX.md:1110 · `gate_run_scope_mismatch` adds forl-public (`release`, M0).
- R2 E17 · apply · 13_partX.md:677 · G-MKT-02's unit-root arm runs on the generated log crack ratios ln(P_product/P_anchor).
- R2 E18 · adapt · 13_partX.md:677 · recomputed with scipy. (2Φ(3) − 1)^100 = 0.7631 (correct), but the Šidák z =
  3.075, 3.276 and 3.467 at K = 50, 100 and 200 give a family-wise 0.90, not 0.80. The minimum z for 0.80 is 2.844,
  3.058 and 3.260. Wrote: "(the MC multiplier z is declared with the number K of checked cells so that P(all K cells
  pass \| honest) ≥ 0.80, §66.1; the Šidák z = 3.075, 3.276 and 3.467 at K = 50, 100 and 200 gives 0.90, and the 0.80
  floor needs z ≥ 2.844, 3.058 and 3.260; z = 3 at K = 100 passes an honest kernel only 0.763)". The bias figures in
  the reason (0.0118 at z = 4.06; 0.465, 0.545, 0.620 and 0.815) also recompute.
- R2 E20 · apply · 13_partX.md:681 · G-M1-RECON counts one indicator per replicate on the declared focal quantity.
  Recomputed (pass iff 170 ≤ hits ≤ 190): 0.9870 at 0.90, 0.0854 at 0.81 and 0.0808 at 0.97. KILL-M1-RECON P(fire)
  is 4.59e-5, 0.0220 and 0.458. The printed OC stands.
- R2 E21 · apply · 13_partX.md:982 · §67.3: BD-232 reads BD-192's KILL-CVC record as a run-time input (no edge).
- R2 E24 · apply · 12_partIX.md:720 · forl-qty holds `RecourseOption` (first produced at M2′ by BD-237).
- R2 E25 · apply · 12_partIX.md:753 · forl-archetype gains the `qty` edge (E → S0).
- R2 E26 · apply · 12_partIX.md:764 · forl-capital gains the `qty` edge (E → S0).
- R3 E1 · apply · 12_partIX.md:1242 · §61.1's trigger is a measured miss (BD-097, BD-130, or an observed benchmark
  miss against a pre-declared M3 budget); the ≥ 2× gain is the build target. §26.5 (E2) is I3's.
- R3 E4 · apply · 12_partIX.md:1033 · 935 widened to any solve on an unadmitted backend; the payload names the
  backend.
- R3 E5 · apply · 12_partIX.md:1401 · OPEN-NUM-01 gets the same widening. For consistency, §69.4's statement of the
  OPEN-OWN-17 default (13_partX.md:1199–1200) adds "and any solve routed to a backend without an admission receipt
  refuses 935 likewise (§60.9)".
- R3 E6 · apply · 13_partX.md:725 · G-M3-FA "Fail →" is the scoped disposition to KILL-FA-01's named fallback; the
  kill record follows §67.2. No other plan text routes a G-M3-FA Fail to the kill.
- R3 E9 · adapt · 12_partIX.md:1166 · `exchange_id_missing` (821), placed after `trading_effect_tags_missing`. The
  ruling is cited in the trigger cell, as P1 rows do: "(P3R-R3 rulings 12, 15)". The Phases M3–M4 line (:1228) adds
  the three 821 subcases with forl-treasury (M3).
- R3 E10 · adapt · 12_partIX.md:1167 · `rin_lifecycle_cause_missing` (821), with the trigger citing "(P3R-R3 rulings
  12, 16)".
- R3 E11 · adapt · 12_partIX.md:1168 · `rin_eligibility_not_derived` (821), with the trigger citing "(P3R-R3 rulings
  12, 16)".
- R3 E12 · adapt · 12_partIX.md:1124 · `no_delegation_act` (302), after `class_served_by_other_verifier`, with the
  trigger citing "(P3R-R3 rulings 13, 17)". The Phases M3–M4 line adds it with forl-workforce (M4). §19.8 and §23.8
  already use the key (I3's files).
- R3 E13 · adapt · 12_partIX.md:1162 · `person_ranking_without_intervals` (715), after
  `reference_casts_not_equivalent`, with the trigger citing "(P3R-R3 ruling 12)". Phases: the M1 line now excepts
  "the 715 M4 subcase below", and the M3–M4 line adds it with forl-workforce (M4).
- R3 E15 · adapt · 12_partIX.md:719 · merged into R1 E6's `RefusalCode` clause (both rows rewrite it). Wrote:
  "`RefusalCode`, with the §41.8 payload types `RefusalPayload` (carrying `subcase: Option<SubcaseKey>`), `Fix`,
  `ActionCall`, `NextAction` and `RegistryRef` (S0 plain data, no serde);". §41.8 has the `subcase` field.
- R3 E16 · apply · 12_partIX.md:757 · forl-whatif owns the `sandbox_new`, `sandbox_step` and `sandbox_diff` engines.

## Checks

- §60.9's P1/P3R subcase block is in code order (63 rows, 0 out of order). Each row's exit equals its family row's
  exit, and the 11 new keys are unique in the catalogue.
- Every table in both files keeps a constant column count, with escaped pipes ignored.
- Both files were diffed against the `.pre_P3R` backups: only the edits above.
