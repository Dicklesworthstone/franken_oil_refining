# P1 errata handoffs (integrators → lead)

Append-only. One block per change: erratum id, from, file, old text, new text.

## I3 · S1 E20 (BET-VV-04) → 13_partX.md §67.4
- From: I3. §3 keeps BET-01..20 (§67.4, EDR-14 item 6); I3 added a pointer sentence in §3 (01_part0_partI.md:944) instead of a row. The bet's definition belongs with §67.
- Old text (§67.4 intro): "Its consequence below (withhold the MX2 debottleneck valuation claim on the tested scope) is complete, and it has no §3 row: §3 stays BET-01..20 (EDR-14 item 6)."
- New text: "Its consequence below (withhold the MX2 debottleneck valuation claim on the tested scope) is complete, and it has no §3 row: §3 stays BET-01..20 (EDR-14 item 6). BET-VV-04 (R1's rename of meta BET-B7-4: the nightly verification lane stays within 32 core-hours, the OPEN-OWN-16 default) likewise has no §3 row; its falsifier is §67.2's KILL-VV-COST trigger, measured by BD-026."
- And add the §67.4 table row: "| BET-VV-04 | KILL-VV-COST (§67.2 fallback lane split) | nightly lane measured as time, cores, memory and artifact size (BD-026; M1+) |"

## I3 · S1 E52 (`RightsOps::publishable_public` S0 arguments) → 12_partIX.md §60.3 forl-types row
- From: I3. §49.3 now reads `fn publishable_public(&self, lane: LaneTag, guard: &dyn GuardCheck) -> Verdict;` with "forl-claim maps `EvidenceLane` to `LaneTag`, and forl-public's `PublicationGuard` implements `GuardCheck`" (10_partVII_appI.md:540). The two S0 items need a home in the forl-types row.
- Old text (§60.3 forl-types row, items cell): "… `RefusalCode`; **`WorkMeter`**; **`NoAuthorityFlags`** (plain data: …"
- New text: "… `RefusalCode`; **`WorkMeter`**; `LaneTag` and the `GuardCheck` trait (S0 arguments of forl-src's `RightsOps::publishable_public`, §49.3; forl-claim maps `EvidenceLane` to `LaneTag`, forl-public's `PublicationGuard` implements `GuardCheck`); **`NoAuthorityFlags`** (plain data: …"

## I3 · note on S2 24 vs S3 E33 (G-SP-01) → lead check
- I3 rejected S2 24 (§13.10 wording "INV-SP-01/03/05 green (the §66.3 predicate), with INV-SP-13 … as a close-blocking arm") because S3 E33 (I2, §66.3) resolves the same mismatch the other way: §66.3 G-SP-01 gains INV-SP-13 ("INV-SP-01/03/05" → "INV-SP-01/03/05/13"), which is what §13.10 (03_partIII_a.md:473) already says. No change in 03. If I2 rejects S3 E33, the lead should apply S2 24 to 03_partIII_a.md:473 instead.

## I3 · note on S2 22 (I1's row, τ_ret) → lead, extra places in I3 files
- Besides §20.1 and §14.7, the old phrase "every origin above τ is retained/kept" also appears in 05_partIII_c.md:16 (§20.1 cohort row), 15_appendices.md:184 (glossary `OriginVec`: "above τ retained or the state refused") and 15_appendices.md:660 (App. F.1 Origins: "every origin above τ is retained (heap spill) or the state is refused"). 03_partIII_a.md:887 quotes FE-01's wording and should stay. Suggested new text in each: "every origin with share ≥ τ_ret is retained".

## I3 · S2 57 (crosswalk exceptions are not matches) → gen_partXI/beads_a.txt BD-072 (I1)
- From: I3. §50.4 (a)/(b) now say a typed exception "is recorded, signed and listed but is not a match: the arm passes only on matched counts (§66.3)" (10_partVII_appI.md:1295).
- Old text (BD-072 acceptance): "… at most 2 exceptions, each listed in the M0 report …" (and any "or carry a typed exception" reading of the arms)
- New text: "… a typed exception is recorded, signed and listed but is not a match: the arm passes only on matched counts (§66.3); a strict fail triggers the §50.4 fallback."
- Correction (I3, same item): BD-072's acceptance already reads "≥ 98% of the 124 US CDU sites matched, i.e. ≥ 122 …, 100% of Canadian sites" with no exception clause, so it agrees with the new §50.4 text. No change to BD-072 is needed; the block above is informational only.

## I3 · S2 60 (3b covers every M0-core family) → 13_partX.md §66.3 G-M0-FIDELITY (I2)
- From: I3. §49.8 step 3's 3b bullet now reads "**3b (every M0-core family …):** a **digest-sealed blind holdout**: a pinned partition (a withheld state, year or sample partition) for static, frozen or off-cycle families, and a withheld prior vintage … for families that publish during M0" (10_partVII_appI.md:1032).
- Old text (§66.3 G-M0-FIDELITY): "(3b) a digest-sealed blind holdout (withheld vintage or partition) for static, frozen or off-cycle families"
- New text: "(3b) a digest-sealed blind holdout for every M0-core family: a pinned partition for static, frozen or off-cycle families and a withheld prior vintage for families that publish during M0"

## I3 · S3 E35 (G-PS-03 scope) → 13_partX.md §66.9 G-PS-03 row (I2)
- From: I3. §16.9 now reads "On each named M1 synthetic world (an archetype claim needs its own run; else 601 `gate_run_scope_mismatch`), monthly yield gaps …" (04_partIII_b.md:469).
- Old text (§66.9 G-PS-03): "Monthly yield gaps per product fall in T-SP-GAP on each M1 archetype, with an `IdentCert` per perturbation"
- New text: "Monthly yield gaps per product fall in T-SP-GAP on each named M1 synthetic world (an archetype claim needs its own run; else 601 `gate_run_scope_mismatch`), with an `IdentCert` per perturbation"

## I3 · S3 E59 (INV-WAR-13/17/19/20 owner) → gen_partXI/beads_b.txt BD-158 row (I1)
- From: I3. The first-named § (§44.10) is I3's, but the erratum's only edit is in the §72.7 bead row; §44.10's table cites no beads, so nothing changes in 09_partVI.md.
- Old text (BD-158 `A` line): "No gym type converts into `AuthorityProof` (`compile_fail`); full `check()` over gym lane G."
- New text: "No gym type converts into `AuthorityProof` (`compile_fail`); full `check()` over gym lane G. Owns INV-WAR-13, INV-WAR-17, INV-WAR-19 and INV-WAR-20 (§44.10; BD-158, forl-warrant `full`, M1), with the `ObligationQueue` as a forl-store collection (P1 S3 G08-Q7)."

## I3 · S4 7 (`registries/factors.toml`) → 12_partIX.md §60.7 registries list (I2)
- From: I3. §28.10 now names "The registry is `registries/factors.toml` (parsed by forl-registry, S0; digest-pinned; an unknown or unpinned factor refuses 803 `factor_unregistered`). The file name is proposed (P1 S4 G09-I6) until the lead confirms or renames it." (07_partIV.md:435). The lead confirms the name.
- Old text (§60.7 tree): "│                           gates (BD-086),"
- New text: "│                           gates (BD-086), factors (BD-133.2; §28.10, name proposed),"

## I1 · S3 E48 (FIRST-CONTRAST predicate home) → `plan_parts/gen_partXI/gen.py` line 12 (generator, not an I1 source file)
- From: I1. BD-185's row text "Produces FIRST-CONTRAST (§70.5 predicate)" is written by gen.py from `OTHER_PREDICATES`; the predicate is §66.4's "First contrast" row (ruling G08-I23). Regenerate 14_partXI.md after the change.
- Old text: `"FIRST-CONTRAST": "70.5",`
- New text: `"FIRST-CONTRAST": "66.4",`

## I1 · S1 E21 (KILL-VV-COST kill-index row) → `plan_parts/gen_partXI/gen.py` kill-index writer
- From: I1. The §70.17 kill-index row text is fixed by gen.py (phase = decider's phase, verdict = the generic "Fired, NotFired or Pending (§70.2 rule 6)"). I1 added a note under `{{KILL_INDEX}}` in tmpl.md (line 302): "KILL-VV-COST is measured from WK0 by ⟦ci⟧ and binds from M1 (§67.2): its decision record reads NotFired or Pending at WK0, and Fired, NotFired or Pending from M1." BD-026 and BD-280 say the same.
- Old text (generated row): "| KILL-VV-COST | WK0 | BD-026 | Fired, NotFired or Pending (§70.2 rule 6) |"
- New text (needs a per-kill override in gen.py): "| KILL-VV-COST | WK0 (measured; binds M1+ per §67.2) | BD-026 | NotFired or Pending at WK0; Fired, NotFired or Pending from M1 |"

## I1 · P1 edges the bead source cannot hold → lead (gen.py rule or br-only)
- From: I1. gen.py requires every dep to be listed earlier in file order, and each edge below would make a WP-level cycle (checked), so no reorder fixes it. They stay in `br` only. Options: relax gen.py's position rule to a pure acyclicity check, or keep them br-only and say so in each bead's text (done for BD-295 → BD-099, S1 E27: "that blocking edge is held in `br` only, because ⟦fsimw⟧'s WP is listed after this one (§72.1 order)").
- Edges: BD-295→BD-099 (S1 E27); BD-050, BD-058, BD-072, BD-078, BD-084, BD-085, BD-290, BD-291, BD-292, BD-297, BD-316 → BD-086 (S2 G03 Q1); BD-294, BD-281, BD-295, BD-042 → BD-086 (P1 lead decision); BD-049→BD-062; BD-059→BD-083; BD-179→BD-354; BD-144→BD-354; BD-304→BD-159.

## I1 · edges now in the plan that `br` may lack → lead (`.beads/` untouched)
- BD-235→BD-213 (S1 E44: the M2-PILOT inventory's "earlier exit record closed" row now comes from this dep).
- BD-104→BD-043 (S1 E1/E2: BD-104 joins `G-SUB-RESOLVE:qty` with BD-281's record).
- BD-213→BD-138 (S4 5: M1 exit reads both G-REG-06 arms). BD-224→BD-283 (S4 21). BD-281.1 is a br child of BD-281 (S1 E3), described in BD-281's text only.

## I1 · S2 22 (τ_ret wording) → I3 files
- From: I1. BD-055 now reads "every origin with share ≥ τ_ret is retained or the state is refused (an origin at exactly τ_ret is retained)", title "spill at or above τ_ret". §14.7 (03_partIII_a.md:869) already reads "Every origin with share ≥ τ_ret is retained"; 03_partIII_a.md:887 quotes FE-01 and stays.
- Old text (05_partIII_c.md:16, §20.1 cohort row): "every origin above τ is kept or the state is refused"
- New text: "every origin with share ≥ τ_ret is kept or the state is refused"
- Same change at 15_appendices.md:184 and :660 (I3's note above lists them).

## I1 · S2 58 (credit tracker producer) → 10_partVII_appI.md:2166–2167 §52.6 Delivery
- From: I1. BD-352 now "relays BD-312.4's credit tapes (`EPA-24`, `CA-25`, `CA-41`; BD-312.4 is a child task of BD-312)"; BD-312 is in WP-M0-05.
- Old text: "Delivery of the imported crude-quality tracker, the tightness dashboards and the compliance-credit cost tracker is [U: assign an executing WP and verify the full source and rights receipts]."
- New text: "Delivery of the imported crude-quality tracker and the tightness dashboards is [U: assign an executing WP and verify the full source and rights receipts]. The compliance-credit cost tracker is BD-352 with producer BD-312.4 (WP-M0-05)."

## I1 · S4 31 (RD stress fixtures and BTC) → 07_partIV.md §32 and 15_appendices.md App. F.14
- From: I1. BD-237 now reads "with RFS, LCFS, 45Z and BTC editions (BTC: expansion [U], defined by the lead at first use), and the three gallon fixtures (+$0.90, −$0.65, +$1.60/gal)". Ruling G11-I4: the fixtures are binding as given; BTC stays [U].
- Old text: (none; the fixtures appear only in BD-237's acceptance cell)
- New text (add in §32, near the "Renewable conversion / co-processing" row at 07_partIV.md:1995, and as an App. F.14 row): "Renewable-diesel stress fixtures (BD-237, binding): +$0.90, −$0.65 and +$1.60/gal, each per edition set (RFS, LCFS, 45Z, BTC); BTC's expansion is [U] until the lead defines it." The ruling gives no derivations; supply them or label them [U].

## I1 · notes for the lead (no edit asked)
- S4 25: BD-350 now exports `exit_verdict` "observed". BD-349 and BD-351 also carry `xv=readout` and render the same observed text in §70.17; change them to `xv=observed` if the export should agree.
- S4 32: BD-374 is now a direct observed (O) entry of BD-242, so its inventory row renders "observed: recorded if available, never blocks (FE-04)" without "reaches the exit through BD-236".

## I3 · S5 (no other-file changes needed)
- From: I3. The S5 rows I own (6, 8, 17, 19, 20, 24, 29, 30, 33, 36) touched only I3 files. S5 19's refusal `hypothesis_coupling_outside_dev` (213, exit 3) is cited at 05_partIII_c.md:1547 and needs S5 18's §60.9 row (I2). S5 17 now says "306 subcase `reservation_conflict`" in four places in my files, matching the §60.9 key table as it stands.

## I1 · S5 notes for the lead (no other-file edit needed)
- Edges now in the plan; check `br` has them: BD-355→BD-354 (S5 7), BD-249→BD-130 (S5 9), BD-288→BD-275 (S5 38).
- S5 37: BD-275's M6 inventory row uses gen.py's generic scoped text. The erratum's "(named fallback: calibrated L1/L2 path runs, L3 calibration-only; claims withheld)" needs a per-bead verdict override in gen.py if the row itself must say it.
- S5 3: §71.3's prerequisite column is the transitive reduction, so WP-M3-04 shows "M3-03". The direct set is now written in WP-M3-04's gates cell instead.

## I2 · applied the I3 handoffs that target I2's files (lead: do not re-apply)
- From: I2. Applied as written: S1 E20 (BET-VV-04 sentence and §67.4 row, 13_partX.md:993, :1019), S2 60 (§66.3 G-M0-FIDELITY 3b, 13_partX.md:642), S3 E35 (§66.9 G-PS-03, 13_partX.md:810) and S1 E52 (`LaneTag` and `GuardCheck` in the §60.3 forl-types row, 12_partIX.md:718; it sits after I2's new `KeyClass` item, so the handoff's old text no longer matches verbatim).
- I3's note on S2 24 vs S3 E33: I2 applied S3 E33 as written ("INV-SP-01/03/05/13 green on ≥ 10⁵ generated cases (§13.10)", 13_partX.md:649), matching 03_partIII_a.md:473. No change to §13.10.

## I2 · S1 E15 (HeatingValueBasis/RinGal at M0) → 05_partIII_c.md §21.13 INV-INTEG-06 (I3)
- From: I2. §57.9 now ships `HeatingValueBasis` and `RinGal` with `forl-qty` at M0 (12_partIX.md:281).
- Old text (05_partIII_c.md:958, INV-INTEG-06 phase cell): "| M1 (type), M4 (RBI) |"
- New text: "| M0 (type, BD-043), M4 (RBI) |"

## I2 · S1 E18 (fix-route owner) → gen_partXI/beads_a.txt BD-032 `@ registry` A line (I1)
- From: I2. §60.7 reads "fix_routes (BD-196/BD-339)" (12_partIX.md:862).
- Old text (beads_a.txt:140): "⟦surface⟧ (questions and fix routes)"
- New text: "⟦surface⟧ (questions), ⟦surface⟧ and ⟦seatverbs⟧ (fix routes, BD-196/BD-339; §60.7)"
- S1 E19's BD-296 part is already in beads_a.txt:485–486 ("(a)–(i)", "(b)–(i) still gate M0"); no handoff.

## I2 · S1 E34 (OPEN-DATA-03 = OPEN-DEL-02) → gen_partXI/tmpl.md §70.16 OPEN-DEL-02 row (I1)
- From: I2. §69.2 now states the one-row rule (13_partX.md:1122).
- Old text (tmpl.md:274, row end): "capture never waits on the ruling (lead ruling, FU-20) |"
- New text: "capture never waits on the ruling (lead ruling, FU-20); one `owner_rulings.toml` row keyed OPEN-DATA-03 with alias OPEN-DEL-02, and a duplicate row is refused (§69.2) |"

## I2 · S1 E35 (outreach from WK0) → 15_appendices.md §L.2 (I3)
- From: I2. §68.1 F7, §68.2 RISK-06, §66.5 G-DATA-01, §69.2 OPEN-OWN-03 and §69.8 now say WK0; OT review stays at M0.
- Old text (15_appendices.md:1341): "WK0 archive; pilot outreach and OT review from M0;"
- New text: "WK0 archive; pilot outreach from WK0 (§5.4) and OT review from M0;"

## I2 · S3 E26 (discovery lane not served at M1) → 09_partVI.md §41.5 (I3)
- From: I2. §60.9 adds 715 `lane_not_served` (12_partIX.md:1146).
- Old text (09_partVI.md:200): "(Simulate): a job for `job_wait`."
- New text: "(Simulate): a job for `job_wait` (discovery from M2; at M1 refused 715 `lane_not_served`)."

## I2 · S3 E38 (`PositionMandate` home) → 07_partIV.md §31.5 and 08_partV.md §37.8 (I3)
- From: I2. §60.3 forl-gym-contract now owns `PositionMandate`/`PositionMandateRef` (M1; forl-treasury consumes; 12_partIX.md:743).
- Old text (07_partIV.md:1600): "// R3-cc_C-04: every battery where FOIL-7 applies, from M1"
- New text: "// R3-cc_C-04: every battery where FOIL-7 applies, from M1; type in forl-gym-contract (§60.3), consumed by forl-treasury"
- Old text (08_partV.md:1382): "mandate: PositionMandateRef /* §31.5 */,"
- New text: "mandate: PositionMandateRef /* §31.5; forl-gym-contract, M1 (§60.3) */,"

## I2 · S3 E33 (G-SP-01 includes INV-SP-13) → gen_partXI/beads_b.txt BD-152 `@ g_sp01` A line (I1)
- Old text (beads_b.txt:282): "A INV-SP-01/03/05 green on ≥ 10⁵ generated cases;"
- New text: "A INV-SP-01/03/05/13 green on ≥ 10⁵ generated cases;"

## I2 · S4 18 (G-SG-03 power) → gen_partXI/beads_b.txt BD-204 `@ g_sg03` A line (I1)
- Old text (beads_b.txt:572): "sign test α = .05 and power .95 at a 75% win rate"
- New text: "sign test α = .05 and power 0.946 at a 75% win rate (P(pass) 0.040 at 50%; §45.10)"

## I2 · S4 24 (`custody_adr_missing`) → 09_partVI.md §44.1 Signatures row (I3)
- Old text (09_partVI.md:1073): "Ed25519 is the candidate | **DESIGN**; OPEN-OWN-19 |"
- New text: "Ed25519 is the candidate; before the OPEN-OWN-19 ruling, `create_production_key`, `run_production_ceremony` and `activate_signature_slot` refuse 304 `custody_adr_missing` (§60.9) | **DESIGN**; OPEN-OWN-19 |"

## I2 · S4 15 (KILL-M1-ARCH fallback gate) → lead decision, gen_partXI/tmpl.md §70.17 (I1)
- From: I2. §67.2 now names BD-193's evidence check `kill_m1_arch_fallback_acceptance` as the fallback's gate and mints no id (13_partX.md:941), because check_gates.py needs a §70.17 producer row for any §66 id.
- If the lead wants the id, add it in both places together: §66.4 row `G-M1-ARCH-FALLBACK` (predicate as in §67.2) and §70.17 "| M1 | G-M1-ARCH-FALLBACK | BD-193 | Pass |".

## I2 · §60.9 reconciled keys → bead texts (I1; consistency, from S2 43, S3 E13, S3 E14, S2 44, S4 24)
- BD-059 `@ ssfreeze` (beads_a.txt:291). Old: "are each refused, while the fixture lane runs". New: "are each refused 304 `freeze_without_ruling` (§60.9), while the fixture lane runs".
- BD-125 `@ ledger` (beads_b.txt:109). Old: "a production write is refused (both tested)". New: "a production write is refused 304 `freeze_without_ruling` (both tested)".
- BD-282 `@ c0freeze` (beads_b.txt:118). Old: "a later schema change without a migration record is refused." New: "a later schema change without a migration record is refused 502 `schema_change_without_migration` (exit 6)."
- BD-083 `@ signer` (beads_a.txt:426). Old: "Production root keys stay blocked by OPEN-OWN-19." New: "Production root keys stay blocked by OPEN-OWN-19: `create_production_key`, `run_production_ceremony` and `activate_signature_slot` refuse 304 `custody_adr_missing`; forl-store's append hook refuses a durable dev-key record with 304 `key_class_not_durable` (§60.9, §63.9)."
- No bead or part file cites the absorbed spellings `registry_lock_unratified`, `migration_lock_held`, `oc_undeclared` or `study_value_undeclared` (grep, all part and bead sources).
