# P3 polish log: C05_materials_integrity

Slice: 49 refs (8 WP epics, 41 beads) covering forl-matdb, assay, lab, thermo-bridge, integrity, emissions, compile,
synth and tankage. All bead changes were made with `br` (`--if-unchanged`, `RUST_LOG=error`, `--lock-timeout 60000`).
New descriptions are in `planning/beads_conversion/desc_P3/<ref>.md`. Rulings were grepped per ref before each change:
P1 S3 (G06-I15, F3-I3, damage slots), P2R R2-16, R2-22, R2-23 with erratum 29, and the lead rows in `P3_requests.md`.

Result: reviewed 49, changed 32 (structural 9, substantive 13, marginal 10), unchanged 17. `br dep cycles --json` is
empty after every structural change. `check_br.py --ids <49 refs>` reports 0 errors, with 41 descriptions checked and
0 failing.

## Beads changed

| Ref | br id | Summary | Class |
|---|---|---|---|
| BD-260 | forl-integ-bjlt | Damage timing quotes the corrected §21.1/§21.13 (errata 27 and 28; R2-22). The old "§15.5's M0 placement being an erratum" wording is replaced; §15.5 and §21.3 always said M1, and wall loss is a forl-truth slot, not a `StreamState` column. Phase-feature bullet: INV-INTEG-01 runs "from the M1 forl-truth slots" (BD-142), and BD-054 keeps INV-SP-15. New fouling-forms bullet (corrected §16.4; `FoulingForm`; 902). Priority P3 → P2 (C13 request row; zero-slack chain) | structural |
| BD-260.1 | forl-integ-1-cxjc | INV-INTEG-01 now quotes "M4 (property from the M1 forl-truth slots)". The M0 `StreamState` accounts carry no wall state, so the "property runs on both" text is removed. The truth-placement paragraph now cites erratum 27. New test `inv_integ_01_same_episodes_as_m1` re-runs BD-142's M1 episodes at M4. Priority P3 → P2 | structural |
| BD-260.2 | forl-integ-2-4aqo | Lead P2R-errata fouling row applied. Base law has no Pr term. Panchal 1999 is Re^{−0.66}·Pr^{−0.33} at T_film, never β = −0.8. Polley 2002 is Re^{−0.8}·Pr^{−0.33} at T_w with γ·Re^{0.8}, the values BD-112.1's card declares, with the §16.4 [U] recorded. `FoulingForm` sits in the digest, with variant field sets equal to BD-112.1's for byte parity. 902 `registry_load_rejected` is raised at load. New tests `fouling_form_declared` and `fouling_form_missing_902`, plus an e2e step, logging fields, a refusal row and an acceptance item. Priority P3 → P2 | structural |
| BD-260.3 | forl-integ-3-yagw | Guidance: the rate-as-probability load refusal (G-INTEG-01 planted arm) uses 902 `registry_load_rejected`, since the plan names no code. Priority P3 → P2 | structural |
| BD-260.4 | forl-integ-4-wrnl | The CVC fouling term (§21.6 "through Ebert–Panchal") is evaluated through BD-260.2's declared `FoulingForm` and records the card id and digest. New test `cvc_fouling_term_uses_declared_form`. Priority P3 → P2 | structural |
| BD-262 | forl-marks4-rsu3 | MARKED-SEASON-CHECKS composes forl-marks (the §66.6 owner), forl-gym, forl-arena and forl-world, which imports integrity at M4. Its single target moves to `cargo test -p forl-vv --features vv-m4 --test bd_262` (§72.2 rule 3), with every case kept. Priority P3 → P2 | structural |
| BD-121 | forl-emis-3b0i | §60.3 gives forl-emissions no flowsheet or balance edge, so inputs now arrive as data: port `StreamState`s, emission hooks, and typed internal-transfer routes built by the composer. Derived-mass unit slip fixed (m_fg = 10³·n_µmol·W, through BD-054's table). New consistency check with forl-balance: C and S to air equal the site-closure to-air terms, and RG0 passes, in `forl-vv` `vv-m1` `bd_121_compose`. Added the C0 default and 304 `freeze_without_ruling` production-write lock, plus exact window integrals for G-HSE-02 (co-owner). New tests: `derived_mass_fg_units`, `stack_fed_only_by_internal_transfers`, `deps_exactly_60_3`, `window_integral_exact`, `balance_consistency_c_s`, `production_write_304`. All known answers kept. Edge BD-121 → BD-059 | structural |
| BD-123.1 | forl-tank-1-vd38 | Draws go through forl-stream's split with forl-balance's sole apportioner (BD-376.2), injected. Tankage implements none, keeps the receipt digest, and returns 102 unchanged (`raised_by` forl-balance; R2-16). The C0 default and 304 lock are added. New tests `draw_uses_injected_apportioner`, `no_local_apportioner` and `durable_tank_table_304`, plus an e2e step and two acceptance items. Edges BD-123.1 → BD-376.2 and → BD-059 (M0; §72.1 order; G06-I15 test-only dev-dependency pattern) | structural |
| BD-370 | forl-labfull-zlnz | Adds the §54.9 pack arm: two editions → two rows, cross-key refusal, PK-9 domain-exclusion check, ORC-09 from packed constants, Tier C precision → 509 at E-3, and the native fallback. These features had no owner. Three targets: forl-lab (pure, injected constants), forl-matdb `packs` (`bd_370_method_card`) and forl-vv `vv-m3` (`bd_370_gate`). No lab → matdb/contract/tankage dependency. Plan question on matdb ids. Edge BD-370 → BD-248.1 | structural |
| BD-261 | forl-foil1-kq49 | FOIL-1 is a forl-baselines cast (§60.3). Policy cases go to `cargo test -p forl-baselines --test bd_261`; battery runs and G-GYM-02/03 records go to `forl-vv` `vv-m4`. Every named case is kept and assigned | substantive |
| BD-314 | forl-iw23-17j3 | Pure prior construction stays in `forl-integrity --test bd_314` over decoded rows. Receipt reads, reviewer rows, partition freeze and rights refusals move to `forl-vv` `vv-m4` (forl-ingest cannot import integrity; K cannot import V). Every case is assigned | substantive |
| BD-315 | forl-upsetplaus-hce5 | The G-INTEG-06 run (forl-world, forl-events, gate registry) moves to `forl-vv` `vv-m4 --test bd_315`. The pure band rule stays in `forl-integrity --test bd_315_band`. The cycle reason (forl-world's M4 integrity edge) is stated | substantive |
| BD-351 | forl-integ-pstar-1xu8 | The decision rule stays in forl-integrity. The paired CVC replay (BD-191 in forl-archetype, E) goes to `forl-vv` `vv-m4`. Cases are assigned | substantive |
| WP-M4-01 | forl-wp-m4-01-581 | Damage-timing bullet now uses the corrected §21.1/§21.13 text. Added a fouling-forms bullet and a "where the tests run" bullet covering BD-261/262/314/315/351 | substantive |
| BD-123.2 | forl-tank-2-6a6e | Draw movements use BD-123.1's injected-apportioner draw, with the receipt digest logged and 102 unchanged. Added the durable-output lock with an e2e step and refusal rows. New test `draw_movement_receipt_digest` | substantive |
| BD-123.3 | forl-tank-3-chur | 112 layering note: tankage cannot import forl-assay, and `GradeToken` sits below K0 (request row to BD-029; lead question). Interface apportionment goes through the injected apportioner. Added the 304 lock. New tests `grade_token_from_lower_layer` and `interface_receipt_digest` | substantive |
| BD-123 | forl-tank-n3v3 | Apportioner and closure-audit layering. The forl-balance C0 audit of the integrated day runs in `forl-vv` `vv-m1 --test bd_123_balance`, with tests `integrated_day_balance_audit`, `planted_dropped_remainder_fails_audit` and `production_write_304`. Added the 304 lock, a 112 layering note and an acceptance item | substantive |
| BD-360 | forl-xt03-kow8 | Blends enter forl-lab as `StreamState` data, with no lab → tankage dependency of any kind (BD-354's `cargo tree` check). The gate composition moves to `forl-vv` `vv-m1 --test bd_360_gate` (`ledger_blends_match_fixtures`, `gate_run_recorded_observed`), and `blend_input_is_data` is added. Records the §54.9 M1-slice fallback. States that the C0 lock does not apply | substantive |
| BD-248.1 | forl-packs-1-zvf0 | Inventory lists §54.9's `method-card` family as "grammar pending", never dropped. Each family line records its C0 columns. New tests `method_card_family_listed` and `c0_columns_recorded_per_family`. Plan conflict logged | substantive |
| BD-341 | forl-coa-igfe | The combined G-TANK-05 runner (tankage, warrant, gym) moves to `forl-vv` `vv-m1 --test bd_341` (§72.2 rule 3). The `crate:forl-tankage` label stays (F3-I3) | substantive |
| BD-341.1 | forl-coa-1-3ho0 | 403 is raised by forl-warrant from the tankage verdict, consistent with BD-123.1's "Tankage never raises 403 itself". Tests take forl-warrant as a test-only dev-dependency (G06-I15), so every case still asserts the real 403. Adds the `no_tankage_403_constructor` lint | substantive |
| BD-107 | forl-contam-wl18 | Stale "Damage slots exist from M0 (`forl-integrity` slots …)" is replaced with the corrected §21.1 timing (R2-22). Adds the OPEN-OWN-18 C0 note | substantive |
| BD-248 | forl-packs-1p1l | The family list's "(method rows per §54.9)" misattribution is fixed: property-method is §54.7, and `method-card` is §54.9, held "grammar pending" by BD-248.1 | marginal |
| BD-105 | forl-assay-xayk | OPEN-OWN-18 C0 default and 304 lock note | marginal |
| BD-106 | forl-mdbassay-piel | OPEN-OWN-18 C0 default and 304 lock note (catalogue rows) | marginal |
| BD-108 | forl-layera-46ql | OPEN-OWN-18 C0 default and 304 lock note | marginal |
| BD-109 | forl-thermo-3sd3 | OPEN-OWN-18 C0 default and 304 lock note | marginal |
| BD-124 | forl-dr02-5774 | OPEN-OWN-18 C0 default and 304 lock note | marginal |
| BD-303 | forl-tankrec-3hwk | OPEN-OWN-18 C0 default and 304 lock note | marginal |
| WP-M1-01 | forl-wp-m1-01-8cm | Canonical-basis bullet now covers derived mass through BD-054's table, the OPEN-OWN-18 default with the 304 lock, and the injected apportioner (R2-16) | marginal |
| WP-M1-15 | forl-wp-m1-15-t84 | Layering bullet: no lab → tankage or lab → thermo-bridge dependency; blends as data; the `bd_360_gate` composition. Closing evidence and e2e step 3 aligned | marginal |
| WP-M3-05 | forl-wp-m3-05-9d4 | BD-370's dependency line adds BD-248.1 (the new edge) and its matdb and forl-vv test homes | marginal |

Structural edits, all to earlier-phase producers (§72.1 order respected): BD-123.1 → BD-376.2 (forl-stoich-2-g3g1),
BD-123.1 → BD-059 (forl-ssfreeze-o4q), BD-121 → BD-059 and BD-370 → BD-248.1 (forl-packs-1-zvf0). Priorities went
P3 → P2 on BD-260, BD-260.1–.4 and BD-262. `br dep cycles --json` is empty.

## Requests

Applied:
- Lead (P2R errata) fouling row, for BD-260.2 (BD-112.1 and BD-309 were C04's; BD-334.1 is C16's): status row appended.
- P3-C13 priority row (BD-260, .1–.4, BD-262 → P2): status row appended.

Appended for beads outside the slice:
- BD-142 (C06): drop wall loss from the `StreamState` accounts sentence, and add `inv_integ_01_wall_monotone_m1`.
- BD-112.1 (C04): list BD-260.2 in Outputs, and keep the `FoulingForm` variant field sets and the card digest stable.
- BD-029 (C02): define `GradeToken` with a bare-name refusal (112), or name its K0 owner.
- BD-326 (C03), BD-333 (C07) and BD-334 (C16): list the new forl-vv harness targets as other beads' harnesses.
- BD-306 (C02): cite BD-121's exact window integrals for the G-HSE-02 (c)(1)/(c)(3) detectors.
- BD-376.2 and BD-059 (C02): list the new consumers in Outputs.

## Reviewed and left unchanged

| Ref | br id | Reason |
|---|---|---|
| WP-M0-10 | forl-wp-m0-10-sl9 | M0 gate code in `forl-vv` `vv-m0` (§71.2 rule 1 exception); no C05 crate issue |
| WP-M1-03 | forl-wp-m1-03-1t3 | Already states the conditional C0 freeze held on the OPEN-OWN-18 owner ADR (BD-282, trigger producer BD-059, never on the critical path) and the critical path BD-123.1 → … → BD-126; the children now carry the 304 lock that freeze implies |
| WP-M3-02 | forl-wp-m3-02-qhc | Per-family G-M3-MATDB text is consistent; `method-card` is handled in BD-248/BD-248.1 |
| WP-M5-04 | forl-wp-m5-04-hqv | Synth and track A05/A12 text is consistent with §60.3 forl-synth deps |
| BD-098 | forl-mdbman-5grk | Consistent with §60.3 (types, store) and §54.8; no assay in the M0 slice |
| BD-100 | forl-subpack-cmav | G-SUB-PACK on Scratch fixtures in forl-matdb (V); no layering or C0 issue |
| BD-103 | forl-g-integ-0kwf | G-M0-INTEGRITY tests in forl-ingest and xtask, outside the K crates |
| BD-110 | forl-g-thermo-rv2g | G-SUB-THERMO:M1 harness in its owner crate forl-thermo-bridge; C1 one-host scope with worker invariance tested at 1/2/4/8 workers (605 otherwise) |
| BD-248.2 | forl-packs-2-5p30 | Emission gated on OPEN-OWN-02 and -04 as the plan states. Whether OPEN-OWN-18 also gates C0-bearing packs is a lead question, so nothing was added |
| BD-248.3 | forl-packs-3-j3y3 | G-M3-MATDB report matches the §66.6 predicate |
| BD-327 | forl-packm1-atll | M1 pack admission in forl-matdb `assay` feature (V); consumers exercised as data |
| BD-341.2 | forl-coa-2-gsc0 | Principal in forl-gym (E) with a forl-gym target; 309 and INC0 consistent |
| BD-354 | forl-labscaf-15vj | Lab editions are user-supplied (OPEN-OWN-04, `RestrictedClaimSet`, P1 S3); deps and `cargo tree` checks match §60.3 |
| BD-355 | forl-compilescaf-x3l8 | Deps equal §60.3's forl-compile row, including lab and treasury (P1 S5 G12-Q2), and `deps_equal_section_60_3` is tested |
| BD-357 | forl-synthscaf-m7p5 | Deps equal §60.3's forl-synth row; `check-deps` asserts no K → E edge |
| BD-358 | forl-xt01-g4m2 | G-XT-01 in its owner crate forl-compile (E), whose deps include tankage and treasury |
| BD-362 | forl-xt05-a1ah | Already split between `forl-synth --test bd_362` and `forl-vv --features vv-m5 --test bd_362_gate` (the precedent followed here) |

## Plan errors (quoted)

1. §54.1 grammar: `family = "alloy" | "catalyst-support" | "pseudo-component" | "material-tsv-v1" | "refractory" |
   "property-method" | "damage-mechanism"`. §54.9 adds: "Family `method-card`: constitutive-v1 FSMODPK packs whose
   law is the method-card ID". A `method-card` pack id fails §54.1's grammar.
2. §54.9: `method: TestMethodId, // forl-claim (K0…)` and `card: LabModelCardId` in a row "forl-matdb (V) lowers".
   But §60.3's forl-matdb deps are "types, store" (assay at M1), with no forl-claim or forl-lab edge.
3. §60.9 row "112 | bare_grade_name | Law | 3 | forl-assay". Yet `GradeToken` appears in forl-claim's `SubjectRef`
   (§7.2), forl-basis's `ComponentRef::OpaqueGrade` (§14.3) and forl-tankage's `TankService::Product(GradeToken)`
   (§20.3) and `BatchLot` (§20.7), none of which can import forl-assay. No crate or bead defines `GradeToken`.
4. §60.3's forl-emissions purpose is "… emissions from flowsheet state", but its deps are "stream, qty, claim, basis,
   unitops", with no flowsheet. Resolved in BD-121 by passing the flowsheet state in as data. An erratum could say
   "from flowsheet port states passed in by the composer".
5. §54.9 Phase: "An M1 slice for the first deliverable's keys". No WP-M1-15 owner crate is forl-matdb (§71.3), and
   production packs wait on OPEN-OWN-02 and -04. BD-360 records the §54.9 fallback ("Method cards stay FORL-native
   records in `forl-lab` with no packs").

## Questions for the lead

1. **Polley 2002 exponents.** The lead row fixes Polley 2002 at Re^{−0.8}·Pr^{−0.33} (RR6 §7.1's print). §16.4
   records this as [U]: "each card fixes its exponents from the paper it implements", and the review gives
   Re^{−0.66}·Pr^{−0.33} and T_film. BD-112.1 (C04) follows the lead row, and BD-260.2 matches it for parity, keeping
   T_w per §16.4. Confirm the card value, or name the paper value to use.
2. **`GradeToken` home.** Which crate or bead owns `GradeToken` (S0 forl-types or K0 forl-claim)? Should §60.9's 112
   owner cell also name that crate (plan error 3)? Request row filed to BD-029.
3. **`method-card` family.** Does §54.1's grammar gain `method-card` (plan error 1)? BD-248.1 holds it as "grammar
   pending" until you rule.
4. **Pack row ids.** For §54.9's `MethodPackRow`, does forl-matdb gain a forl-claim edge, or does it carry
   `TestMethodId` and `LabModelCardId` as opaque strict-string ids bound at the composition root? BD-370 marks the
   opaque option as Guidance.
5. **Test-dependency policy.** I followed P1 S3 G06-I15 (test-only dev-dependency, library import-free) for K → K
   cases with no cycle: tankage → forl-balance (BD-123.1, as BD-105 does for assay) and tankage → forl-warrant
   (BD-341.1). Compositions that need E or V crates, or that would close a cycle through forl-world's M4 integrity
   edge, moved to `forl-vv` phase features per §72.2 rule 3: BD-121, BD-123, BD-261, BD-262, BD-314, BD-315, BD-341,
   BD-351, BD-360 and BD-370. Confirm this as the general rule.
6. **Priority inversion.** BD-314 and BD-315 are P1 in §72.7, but their prerequisites BD-260.x (now P2 after the C13
   row) and, for BD-262, BD-315 itself sit on the M4 critical path. Should BD-260.1–.4 go to P1 to match BD-315?
7. **OPEN-OWN-18 and production packs.** Does the §62.1 registry lock (OPEN-OWN-18) also gate BD-248.2's production
   packs whose rows carry C0 element amounts? §69.4 scopes OPEN-OWN-18 to "No frozen schema or durable C0 receipts",
   and G-M3-MATDB names only OPEN-OWN-02 and -04. BD-248.1 now records C0 columns per family, so the answer can be
   applied without a re-freeze.
8. **403 raising path.** BD-341.1's lifting check now returns a typed verdict, and forl-warrant raises 403. This
   matches BD-123.1 and §60.9's owner cell, with forl-warrant as a test-only dev-dependency. Confirm, or name the
   crate that constructs 403 on the tankage path.
