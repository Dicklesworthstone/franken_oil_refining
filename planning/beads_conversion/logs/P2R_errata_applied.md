# P2R errata applied (plan sources; lead-delegated integrator)

Method: `BRIEF_P1_ERRATA.md`. All rows were verified against the plan sources (every old text occurs exactly once) and
`P2R_rulings_R1.md`. `LEAD_INTEGRATION_LOG.md` has no P2R entry, so no row is `already`. Backups:
`plan_parts/.bak_pre_dref/<basename>.pre_P2R` (spine, gen.py, tmpl.md, beads_{a,b,c}.txt, 10, 12, 13, 14, 15,
INTEGRATION_NOTES.md, the assembled plan, beads_export.json). Paths below are relative to `planning/`; `X/` =
`plan_parts/gen_partXI/`. Bead-file line numbers point to the `@` or `# WP-` line.

## R1

Checks after the batch: gen.py 377 beads, 1248 edges (was 1236; +12 from rows 6–10 and 13–18), 52 WPs, chain 52,
roots 18; check_beads 0 dups, 0 unknown, 0 cycles, 0 later-phase deps; check_gates missing/late/ghost 0, drift 0,
gate= keys 303 (+1, row 23), `promoted_failures False`; assemble 72 sections, appendices A–L, 26,144 lines;
beads_export.json refreshed (1248 dep edges).

- R1 1 · apply · PLAN_SPINE.md:548 · FE-41 now lists `GateRunRef { gate, predicate digest, arm, scope, configuration digest, input receipts, window, revision }` (§66.1); paragraph rewrapped. Consistency, same fact: §65.3 plan_parts/13_partX.md:493 "version and validity window" → "revision and validity window"; §60.9 `gate_run_scope_mismatch` trigger plan_parts/12_partIX.md:1109 "predicate digest, scope, configuration, version or window" → "predicate digest, arm, scope, configuration, revision or window" (§66.1 has no `version` field; §65.3 already names an earlier arm as 601 evidence). §66.1 and §72.2 rule 3 already matched.
- R1 2 · apply · X/gen.py:18 · the kill index is generated, so the cells went into `KILL_INDEX_OVERRIDES`; the rendered row (14_partXI.md:764) carries the given phase and decision-record text verbatim.
- R1 3 · adapt · X/tmpl.md:303 · references written as ⟦wk0exit⟧, ⟦m1exit⟧…⟦m6exit⟧, ⟦ci⟧, ⟦live2⟧ (they render as the given BD ids). One clause narrowed, because BD-087 is not an ancestor of the WK0 exit BD-280: wrote "(each decider is an ancestor of every exit that records it)" for "(both deciders are ancestors of every exit)". Ancestry was checked on the graph: BD-026 reaches BD-280 and every later exit; BD-087 reaches BD-104 and every later exit.
- R1 4 · apply · X/beads_a.txt:437 · WP-M0-08 owner crates add "forl-registry (BD-086's typed rows and load lints for `gates.toml`, `gate_runs.toml` and the `forl-claims.json` claim rows)".
- R1 5 · adapt · X/beads_a.txt:437 · the §71.3 row and the §72.7 header are rendered from the same WP header field, so they cannot carry two texts. §71.3 (14_partXI.md:835) shows row 4's wording, not "forl-registry (BD-086's registry schemas)".
- R1 6 · apply · X/beads_a.txt:439 · BD-086 deps add BD-032 (`registry`).
- R1 7 · apply · X/beads_a.txt:540 · BD-103 deps add BD-060 (`clock`).
- R1 8 · apply · X/beads_a.txt:327 · BD-345 deps add BD-062, BD-014 (both rows listed earlier).
- R1 9 · apply · X/beads_a.txt:335 · BD-066 deps add BD-345.
- R1 10 · apply · X/beads_a.txt:339 · BD-067 deps add BD-345. BD-071 (census) now has BD-345 as a plan-graph ancestor through BD-067, as ruling 28 says.
- R1 11 · adapt · X/tmpl.md:425 · the row-order group was added as given (positions checked: BD-063 and BD-064 precede BD-345 in WP-M0-05, and BD-088 precedes BD-093 in WP-M0-08). The last item reads "BD-313 → BD-188.1, and the edge from each bead that depends on a split epic to that epic's last child (rule 7)", because amended rule 7 covers every consumer of a split epic, not only the exits.
- R1 12 · adapt · X/tmpl.md:417 · first sentence as given. The rationale sentence covered only the work-package group, so it now reads "Each points from a bead to one in a work package listed later, to a later row of its own work package, or to a stage-2 child, so listing it there would break the §72.1 order (every dependency is listed earlier)." The closing sentence now reads "The §72.7 rows show the subset that follows the §72.1 order" (it was "the work-package-ordered subset").
- R1 13 · apply · X/beads_b.txt:470 · BD-189 deps add BD-297.
- R1 14 · apply · X/beads_b.txt:474 · BD-190 deps add BD-297.
- R1 15 · apply · X/beads_b.txt:478 · BD-191 deps add BD-297.
- R1 16 · apply · X/beads_b.txt:492 · BD-193 deps add BD-297.
- R1 17 · apply · X/beads_c.txt:178 · BD-238 deps add BD-297.
- R1 18 · apply · X/beads_c.txt:192 · BD-240 deps add BD-297. Rows 13–18 leave §71.3's reduced WP prerequisites unchanged.
- R1 19 · adapt · X/tmpl.md:397 · the stated reason was checked against `check_br.py` G7 and `lastchild_edges.py`: br passes a blocked parent's state down to its children, the importer adds consumer edges, and the sibling cover is checked rather than added. Wrote "The last child blocks, directly or through its siblings, on every sibling, and every bead that depends on the epic also blocks on its last child. ⟦beadimp⟧'s importer derives those consumer edges (§72.4 pass 2) and checks the sibling cover, because in `br` an epic cannot block on its own children (a blocked parent passes its state down to them)."
- R1 20 · adapt · plan_parts/13_partX.md:220 · uses the column's own "planted / honest" separator (as in RGR-05 and RGR-08), not "; honest:". Wrote "… once the M1 blend slice is present / the unweakened gate fails PD-08 with its exact expected reason, PD-08's honest twin passes, and the rows stay `Green`". "Exact expected reason" is INV-VV-01's wording.
- R1 21 · adapt · plan_parts/13_partX.md:221 · uses the same separator, and the wording follows §G ID grammar and Appendix G.2: "PASS written before the pin is in the lock / a record with a tracked `Cargo.lock`, `cargo-deny` output and a single-package-id proof reads PASS, a declared admission awaiting evidence reads `PENDING`, and an admission record that cites no tracked lockfile reads `NOT_APPLICABLE` (Appendix G.2)".
- R1 22 · adapt · plan_parts/13_partX.md:223 · uses the same separator: "`SRC:ASY-04` into a fitter; `xtask` over budget / a Tier-A source into the same fitter passes, a Tier-C source used only in an internal calibration passes, and `xtask` + `forl-vv` at or below 15% of workspace LOC passes".
- R1 23 · adapt · X/beads_a.txt:468 · the index is generated from `gate=` keys, so BD-061 gained `gate=G-SP-08:C0`. The generator renders "| M0 | G-SP-08:C0 | BD-061 | Pass |" (14_partXI.md:596) in bead order, among the WP-M0-08 producers, not after the G-SUB-RESOLVE:qty row. G-SP-08 is a §66.4 (M1) gate; BD-061 is M0 and a direct dependency of BD-104; the row adds "Produces G-SP-08:C0 (§66.4 predicate)."
- R1 24 · apply · plan_parts/10_partVII_appI.md:963 · §49.7 row rules and the 902 raise site as given (the `ArchivedFile.part` field exists in the struct). Consistency: in the 00a arm (line 971), "The snapshot is `Captured`, or `SourceGone` with a mirror" → "The snapshot, part by part (the row rules above), is `Captured`, or `SourceGone` with a mirror". Without this, a multi-part row with a mirror-held `SourceGone` part would contradict the per-part rule.
- R1 25 · apply · plan_parts/12_partIX.md:1149 · 902 trigger names the §49.7 row rules. No code or subcase minted.
- R1 26 · apply · plan_parts/13_partX.md:1282 · BD-038 relays forl-registry's 902 with its `FORL-REF` code.
- R1 27 · apply · X/beads_c.txt:180 · BD-238 test follows §49.3 under DR-X1-17 (513 confirmed as the publication-guard code).
- R1 28 · adapt · plan_parts/10_partVII_appI.md:1944 · the text said "the unscorable-event rule below", but row 29 places that rule earlier, in the Wave-1 bullet. Wrote "each archetype's decision uses the unscorable-event rule above (Wave 1)". 715 `study_parameter_undeclared` is a registered §60.9 subcase. Rewrapped.
- R1 29 · apply · plan_parts/10_partVII_appI.md:1923 · **Unscorable events** interval rule as given (506 = input_missing_or_unreadable). Consistency, so the producer rows state it too (br already carries it, ruling 44): BD-193 X/beads_b.txt:492 adds "An unscorable shock is never dropped or imputed: §52.3's interval rule gives Pass, Fail or Pending for the gate and Fired, NotFired or Pending for the kill (2 misses and 1 unscorable: the gate fails and the kill is Pending)."; BD-239 X/beads_c.txt:182 adds "An unscorable event is never dropped or imputed (§52.3 interval rule), and each archetype's failing rule is declared in the `StudyDecl` before any scored read (§52.3)."
- R1 30 · apply · plan_parts/13_partX.md:941 · KILL-M1-ARCH trigger as given (the Phase cell is unchanged, so check_gates still parses it).
- R1 31 · apply · plan_parts/13_partX.md:712 · G-M2PUB-HINDCAST as given. Consistency: the §66.4 G-M1-HINDCAST-W1 row (line 683) gets the matching clause "(an unscorable shock is never dropped: X ≥ 6 passes, X + unscorable < 6 fails, otherwise Pending; §52.3)", since §52.3 says the rule holds for that gate too and §66.4 is its canonical home.
- R1 32 · apply · plan_parts/12_partIX.md:1132 · 510 `scored_output_as_input` extended to HCW2. No other statement of the subcase exists.
- R1 33 · apply · plan_parts/10_partVII_appI.md:1296 · §50.4 census `Analyze` default (P1 G04-I1/Q1, checked in P1_rulings_S2).
- R1 34 · apply · plan_parts/10_partVII_appI.md:1020 · §49.8 census row.
- R1 35 · apply · plan_parts/10_partVII_appI.md:1046 · §49.8 3b sentence, at the nested-list indent.
- R1 36 · apply · plan_parts/15_appendices.md:334 · DR-10 cross-reference. The §51.7 definition is present (10_partVII_appI.md:1672).
- R1 37 · apply · X/beads_c.txt:510 · BD-274 names the M6 split. The children BD-275.1–.4, BD-276.1–.4 and BD-277.1–.3 are present in snapshot r3_P2, and the M6 epics are exactly BD-275, BD-276 and BD-277.
- R1 38 · apply · X/beads_c.txt:216 · BD-242 amend-in-place wording.
- R1 39 · apply · X/beads_c.txt:450 · BD-268 amend-in-place wording.
- R1 40 · adapt · plan_parts/13_partX.md:1284 · the text is as given; every code was checked against §60.9 (919 → 2, 506/902 → 5, 505/601 → 8, 3 = domain-law refusal, 9 = indeterminate). It is placed after the xtask-exits bullet (row 26) instead of after the 507 bullet, so the two tool exit maps sit together.
- R1 41 · adapt · X/tmpl.md (`{{GRAPH}}`; no hand edit) · the §72.5 count is generated. With every edge row applied it renders "**edges:** 1248" (14_partXI.md:1029), and also in the §0 summary row and the §72.8 result line. Writing the proposed literal "1236 plus …" text would leave a stale count.

### Plan changes that need a matching br change (lead syncs br)

- Edges now in §72.7 cells. The errata say each is in br since P2; please confirm: BD-086 → BD-032; BD-103 → BD-060;
  BD-345 → BD-062, BD-014; BD-066 → BD-345; BD-067 → BD-345; BD-189, BD-190, BD-191, BD-193, BD-238, BD-240 → BD-297.
- Edges listed as br-only in §72.2 (no plan cell): BD-063, BD-064 → BD-345; BD-088 → BD-093; BD-313 → BD-188.1
  (ruling 46 says added); the 14 exit → last-child edges (rule 7, importer-derived).
- Label `crate:forl-registry`: WP-M0-08's owner crates now include forl-registry. `import_to_br.py crates_of()` puts
  this label on the WP epic (forl-wp-m0-08-sk0) and on all 13 WP-M0-08 beads (BD-061, BD-086–BD-093, BD-293, BD-296,
  BD-317, BD-353). The WP description's "Crates:" text changes too.
- Gate key / label `gate:G-SP-08:C0` on BD-061 (forl-c0isa-eec1). Its description now also says it produces
  G-SP-08:C0 (§66.4 predicate).
- No other br change: the gen.py kill-index override, the tmpl text, and the acceptance text on BD-193, BD-238,
  BD-239, BD-242, BD-268 and BD-274 match descriptions that rulings 12, 18, 19, 42 and 44 already changed in br.

### Flagged, not edited

- The P1 G04-I1 `Analyze` default also bears on §50.5's Canadian seed, which uses `CA-46` and `CA-21`
  (10_partVII_appI.md:1315), and on BD-313's input `ST-03` (X/beads_b.txt:489). Neither was ruled in P1 or P2R, and
  FE-37 refuses an ungranted `Analyze` at run time, so the text was left as it is for a lead decision.

## R3

Source: `P2R_errata_R3.md` (30 rows; E9 withdrawn and skipped), `P2R_rulings_R3.md`, and the P2R lead decision in
`P1_lead_decisions.md` on the `Analyze` default. Every old text was re-checked against the post-R1 sources and occurs
exactly once; E14, E18 and E28 add rows. New backups taken (`.pre_P2R`, cp -n): 01, 02, 03, 04, 05, 06, 07, 08, 09 and
11 part files. Checks after the batch: gen.py 377 beads, 1252 edges (+4: E11 3, E12 1), chain 52, roots 18;
check_beads 0 dups, unknown, cycles and later-phase deps; check_gates missing/late/ghost 0, drift 0, gate= keys 303,
liveness warning 50 (was 51: G-M3-SIMPLEX now names planted cases), `promoted_failures False`; assemble 72 sections,
appendices A–L, 26,169 lines; beads_export.json refreshed (1252 dep edges).

- R3 E1 · apply · plan_parts/05_partIII_c.md:1534 · §23.11 KILL-WF-01 row as given (arm letters (b), (c), (e), (f) checked against the §66.6 G-TA-01 row). Consistency, same fact: BD-267's acceptance X/beads_c.txt:413 said "a change within seed noise records Fired"; it now reads "the last child decides the maintenance half on its frozen `StudyDecl` (which also declares the turnaround candidate manifest) and records only NotFired or Pending; the turnaround half and any Fired are in ⟦studio⟧'s M4-scoped completion record (§23.11, §70.17), and on Fired `forl-workforce` stays a capacity-and-compliance checker [U: seed-noise band]".
- R3 E2 · apply · X/gen.py:25 · the kill index is generated and had no way to override the decider cell, so gen.py gained `KILL_DECIDER_NOTES` (with an unknown-kill lint). The rendered row (14_partXI.md:773) matches the given text verbatim.
- R3 E3 · apply · plan_parts/01_part0_partI.md:962 · §3 BET-07 falsifier.
- R3 E4 · apply · plan_parts/01_part0_partI.md:962 · §3 BET-07 consequence. Consistency: the §67.2 KILL-MKT-01 trigger (plan_parts/13_partX.md:936) gains "(an initial readout below 75% never fires it; with no registered amendment or too few unused held-out origins the retest is `Untested` and the kill stays Pending, §3)". The §28.6 KILL-MKT-01 row (07_partIV.md:285) was already consistent.
- R3 E5 · apply · plan_parts/07_partIV.md:284 · §28.6 BET-07 row.
- R3 E6 · apply · X/beads_b.txt:150 · BD-136 acceptance.
- R3 E7 · apply · plan_parts/15_appendices.md:739 · §F.4 Anchor bullet; rewrapped.
- R3 E8 · apply · plan_parts/13_partX.md:856 · G-REG-06 owner cell names both scopes (they match BD-139 `gate=G-REG-06:edge-tuples` and BD-138 `gate=G-REG-06:transaction`).
- R3 E9 · skipped · — · withdrawn by the coordinator. The §72.2 opening sentence already reads "P1, P2 and P2R" since R1 row 12.
- R3 E10 · apply · X/tmpl.md:422 · first br-only group extended. Checked: WP-M1-10 (BD-183, BD-184) is listed after WP-M1-09 and WP-M1-06 and already reaches both through its prerequisites.
- R3 E11 · apply · X/beads_b.txt:142 · BD-134 deps add BD-063, BD-067, BD-312 (all M0, listed earlier).
- R3 E12 · apply · X/beads_c.txt:96 · BD-330 deps add BD-088.
- R3 E13 · apply · plan_parts/07_partIV.md:1510 · INV-ACC-04 now names 832 `title_drift_at_close`; rewrapped.
- R3 E14 · apply · plan_parts/12_partIX.md:1151 · §60.9 subcase row as given, placed in code order in the P1 block (after 821 `trading_effect_tags_missing`). The block note (line 1156) now reads "**P1 rows (bead polish, rounds P1 and P2R).** … come from the P1 rulings and the P2R rulings and are in code order". Its later sentences now read "A P1 or P2R subcase ships with the crate that raises it" and "the bead its ruling names". 832 = Commercial, exit 3, treasury.
- R3 E15 · apply · plan_parts/13_partX.md:730 · G-M3-SIMPLEX predicate with its planted and honest cases (933 `opt_primal_invalid` exists, exit 8).
- R3 E16 · apply · plan_parts/12_partIX.md:718 · §60.3 forl-types gains `TurnaroundId`.
- R3 E17 · apply · plan_parts/07_partIV.md:379 · §28.8 load error now names 804 `interior_slope_invalid`; β_{r,p} > 0 is (28.10)'s constraint; rewrapped.
- R3 E18 · apply · plan_parts/12_partIX.md:1149 · subcase row in code order (after 719, before 821).
- R3 E19 · adapt · plan_parts/09_partVI.md:349, :360 · struct lines as given, but with "serialised", the spelling of the `NextAction` comment in the same block. The sentence opens the prose paragraph after the struct, and I added the fix override that ruling 11 states, because the struct's `fix` comment would otherwise read row-only. Wrote "`registry_row` resolves to `refusals.toml#<code>/<subcase>` (or `#<code>`) and agrees with `subcase`; a generated INV-OWN-07 test fails any payload where they disagree. A subcase's `exit` and `fix` override its row's (§60.9)."
- R3 E20 · apply · plan_parts/09_partVI.md:446 · §41.11 G-SG-04 precheck logging.
- R3 E21 · apply · plan_parts/12_partIX.md:1126 · `gym_sis_move` raised-by cell.
- R3 E22 · apply · plan_parts/13_partX.md:674 · G-SG-05 planted defect by installed surface.
- R3 E23 · apply · plan_parts/05_partIII_c.md:1082 · §22.3 402 fix encoding (`HA-MOC-APPROVE`, `moc_draft` and the `MocRequest` handoff kind all exist in the plan); rewrapped.
- R3 E24 · apply · plan_parts/09_partVI.md:365 · §41.8 goldens phasing; rewrapped.
- R3 E25 · apply · plan_parts/13_partX.md:670 · G-SG-01 family OC. Recomputed independently: the binomial tail at ≥ 36 of 40 is 0.951972, 0.629018 and 0.075914, and the squares are 0.906250, 0.395663 and 0.005763.
- R3 E26 · apply · plan_parts/09_partVI.md:444 · G-SG-02 text-restraint form clarification.
- R3 E27 · apply · plan_parts/12_partIX.md:1089 · `epoch_stale` now names seven epochs; `EpochSet` (09_partVI.md:1458) has exactly these. Consistency: the §44.4 `check()` comment (09_partVI.md:1171) listed five epochs and now reads "A `CheckReceipt` binds the grant, policy, deployment, registry, kill, stop-work and MOC epochs and the cumulative-state revision it read, so a commit against any later epoch refuses; a moved cumulative revision re-evaluates instead (FX-EDR-08)."
- R3 E28 · apply · plan_parts/12_partIX.md:1119 · subcase row in code order (after 301, before 303). 302 = Authority, exit 7.
- R3 E29 · apply · plan_parts/09_partVI.md:1424 · §44.9 clause; paragraph rewrapped.
- R3 E30 · adapt · plan_parts/13_partX.md:744 · oracle definitions as given. The old text continued ", **and** liveness by local proof obligation (EDR DL-05):", which no longer parsed after the inserted sentences, so it now reads "… leaves the gate Pending. The gate **also** needs liveness by local proof obligation (EDR DL-05): …".
- R3 E31 · apply · X/beads_c.txt:75 · BD-223 null-only configuration records KILL-WAR-E Pending.

### R3 lead decision: the census `Analyze` default everywhere (P1_lead_decisions.md, "P2R lead decisions")

- LD §50.5 seed · plan_parts/10_partVII_appI.md:1327 · rewritten: "**Seed** from the granted Canadian records: CER (`SRC:CA-19`), GHGRP-Canada and NPRI (the ECCC join below), and for Québec `NUM_SAGO` (`SRC:CA-40`, BD-070.1). The CFA roster (`SRC:CA-46`) and the NRCan Fact Book (`SRC:CA-21`) are not analysed until an `Analyze` grant: the owner default keeps them quarantine-only {Fetch, Retain} (§50.4; P1 G04-I1). Once granted, each is kept as its own `DatedCapacityTuple` source beside CER's: …". This matches the G-M0-CROSSWALK (b) arm, which already matches the Canadian set to GHGRP-Canada/NPRI or `NUM_SAGO` ids.
- LD BD-313 · X/beads_b.txt:488 · acceptance adds "`ST-03` (the CEC list) stays under the census `Analyze` default (§50.4): until it is granted, the input is quarantine-only {Fetch, Retain}, HC-27, the case that uses it, stays `Pending` (an unscorable event under §52.3, never dropped), and an analysis read refuses 508 `use_grant_missing`." HC-27 is a Wave-1 scored shock, so R1's interval rule keeps it in the 7.
- LD consistency, each a use of `ST-03`, `CA-46` or `CA-21` (catalogue and source-map rows left as they are):
  - §48.9 terms paragraph (10_partVII_appI.md:212) adds: "The CEC list `SRC:ST-03` is the exception: until its `Analyze` grant it is quarantine-only {Fetch, Retain} (§50.4), so it is neither a census input nor a hindcast input (HC-27 stays `Pending`, BD-313)."
  - §48.9 CEC "FORL use" cell (:220) adds "(the refinery list `ST-03` feeds HC-27 and the census only once `Analyze` is granted, §50.4)".
  - §48.10 role cells: `CA-21` (:251) "roster cross-check once `Analyze` is granted (`CA-21` is quarantine-only until then, §50.4)"; `CA-46` (:268) "crosswalk census input (internal) once `Analyze` is granted; quarantine-only until then (§50.4)".
  - §50.6 lifecycle evidence: P66 Los Angeles (:1355) "company; the CEC list once `Analyze` is granted (§50.4)"; Come By Chance (:1358) "CFA, NRCan once `Analyze` is granted (§50.4); until then the transition waits on other dated positive evidence". This follows §50.6's "absence is not closure" rule.
  - §50.9 atlas (:1422) adds "and until an `Analyze` grant they are quarantine-only and not read at all (§50.4)".
  - §52.3 HC table, HC-27 sources (:1885): "ST-03 (`Pending` until its `Analyze` grant, §50.4)".
- Flag for the lead, not edited: §48.9 still says state-agency `tu` rows are used internally "until counsel rules". Under FE-37 that needs each row's P0 rights determination (OPEN-DATA-02). Only `ST-03` is ruled.

### R3 plan changes that need a matching br change

- Edges now in §72.7 cells: BD-134 → BD-063, BD-067, BD-312 (P2 edges in br per ruling 4; confirm), and BD-330 → BD-088 (added by ruling 30).
- Edges listed as br-only in §72.2: BD-177, BD-181 → BD-183 (P2), and BD-136, BD-177, BD-178, BD-181, BD-182 → BD-184 (ruling 2 says added).
- BD-313 description (forl-hcwinputs-6ks8): the `ST-03` Pending and 508 text, as the lead decision's P3 request row.
- No label or gate key changed in R3. The BD-267, BD-136, BD-223 and BD-330 description text matches what rulings 1, 7, 22 and 30 already wrote to br.

## R2

Source: `P2R_errata_R2.md` (39 rows), `P2R_rulings_R2.md`, `P2R_owner_R2.md`. Every old text was re-checked against
the post-R3 sources. Five rows did not match as written: rows 8 and 29 are multi-line, rows 9 and 19 were already
extended by R3 E16 and E10, and row 20's sentence was reworded in R1. Each was re-anchored and checked. Backups: 02 part
file (cp -n, kept as it was before the first edit). Checks after the batch: gen.py 377 beads, 1256 edges (+4: rows
15–18), longest chain 54 (was 52: BD-054 → BD-056 → BD-376 → BD-105 now lengthens it), roots 18; check_beads 0 dups,
unknown, cycles and later-phase deps; check_gates missing/late/ghost 0, gate= keys 303, `promoted_failures False`;
assemble 72 sections, appendices A–L, 26,205 lines; beads_export.json refreshed (1256 dep edges). Rows 15–19 and the
row-20 child edges were checked against the read-only snapshot `snapshots/r3_P2.json`: every one is already a
blocking edge in br.

- R2 1 · apply · plan_parts/09_partVI.md:2021 · §45.10 ±8 at n = 400 now 0.974. Recomputed independently (exact 90% Clopper–Pearson TOST on [0.72, 0.88]): 0.9744998; the other ±8 rows reproduce (0.744956, 0.917206).
- R2 2 · apply · plan_parts/12_partIX.md:746 · forl-calib deps add gym-contract (forl-gym-contract deps are types, qty, claim; no cycle). Consistency: §8.8 item 3 (02_partII.md:621) now reads "`InformationOption` costs (`forl-gym-contract`, K, read as data; §60.3)".
- R2 3 · apply · plan_parts/12_partIX.md:1117 · 212 `holdout_not_independent`, in code order. Consistency: §8.6 TV-2 (02_partII.md:552) adds "a breach refuses 212 `holdout_not_independent`".
- R2 4 · apply · plan_parts/09_partVI.md:2094 · §45.11 G-XT-10 loader map; 304 `epoch_stale` (fix `Reanchor`) and 312 `policy_not_deployed` (fix `HumanAct(activation)`) match their §60.9 rows. Consistency, same fact stated three more times: (a) the §44.11 loader list (09_partVI.md:1569) now says "checks the epoch first and then the activation" and maps superseded → `epoch_stale` and wrong target or expired → `policy_not_deployed`. (b) The §60.9 `policy_not_deployed` trigger (12_partIX.md:1090) now reads "… valid for its site, equipment set, executor and configuration digest at the load instant (wrong target, expired or never activated; the loader checks the epoch first)". (c) The `epoch_stale` trigger (:1089, R3 E27 text kept) adds "; at the package loader, a package epoch below the current one for its (site, executor), or at or below a `Superseded` or `Revoked` record's (§44.11, §45.11)".
- R2 5 · apply · X/beads_c.txt:424 · BD-364 logs `gate perf study`.
- R2 6 · apply · plan_parts/10_partVII_appI.md:1986 · §52.4 names `TwoIndependentTsa`; rewrapped. Consistency: OPEN-DEL-01 (13_partX.md:1129) adds "labelled `timestamp_policy = TwoIndependentTsa`".
- R2 7 · apply · plan_parts/12_partIX.md:1135 · 510 `exercise_on_unrevealed_info`, in code order.
- R2 8 · apply · plan_parts/04_partIII_b.md:67 · two comment lines above `pub struct StepReceipt` (≤ 118 columns).
- R2 9 · adapt · plan_parts/12_partIX.md:718 · the cell already held R3 E16's `TurnaroundId`, so the new ids follow it: "ID newtypes (including `RegionId`, `MocTriggerId`, `ValuationPolicyRef`, `TurnaroundId`, and the physics ids `UnitId` (process unit, `<site_uid>/<KIND>-<n>`), `UnitCardId`, `Rung` and `PassportId`, whose registry rows and unit-contract use stay with forl-unitops, §16.2); `DeterminismClass` and `HostScope` (§61.5, FE-08)". Consistency: (a) §16.2.1 (04_partIII_b.md:38) adds "`UnitId`, `UnitCardId`, `Rung` and `PassportId` are S0 types in forl-types (§60.3), and forl-unitops keeps their grammar check (902 on failure) and registry rows". (b) The §16 departures note (04_partIII_b.md:1379) said "Lead may move it to R1 §3"; it now reads "the type is S0 in forl-types (§60.3, P2R R2-14)". (c) A comment above the §61.5 enums (12_partIX.md:1311) reads "DeterminismClass and HostScope are S0 types in forl-types (§60.3): K and S1 crates both carry them (FE-08)".
- R2 10 · apply · plan_parts/12_partIX.md:97 · `Quantity` uses `MeasureUnitId`.
- R2 11 · apply · plan_parts/12_partIX.md:148 · `UnitPrice` uses `MeasureUnitId`.
- R2 12 · apply · plan_parts/12_partIX.md:265 · G-QTY-01 C07 case; rewrapped. I grepped every other `UnitId` in the plan; each names a process unit.
- R2 13 · apply · plan_parts/07_partIV.md:2368 · `FrontierAxis` uses `MeasureUnitId`.
- R2 14 · apply · plan_parts/03_partIII_a.md:1137 · §14.13 injection sentence; rewrapped. Consistency: the §60.3 forl-balance row (12_partIX.md:729) said "which forl-stream and forl-basis receive by injection"; it now names forl-assay (cutting) and forl-thermo-bridge as well.
- R2 15 · apply · X/beads_b.txt:7 · BD-105 deps add `stoich` (BD-376).
- R2 16 · apply · X/beads_b.txt:23 · BD-109 deps add `stoich` (BD-376).
- R2 17 · apply · X/beads_c.txt:209 · BD-367 deps add `calib` (BD-131).
- R2 18 · apply · X/beads_b.txt:575 · BD-205 deps add `g_sp05` (BD-151).
- R2 19 · adapt · X/tmpl.md:423 · the group now ends with R3 E10's edges, so the new edge goes after them: "…; BD-136, BD-177, BD-178, BD-181 and BD-182 → BD-184; BD-124 → BD-354." Checked: WP-M1-15 depends directly on WP-M1-03.
- R2 20 · adapt · X/tmpl.md:432 · since R1 the closing sentence reads "The §72.7 rows show the subset that follows the §72.1 order". The given "appear in neither list" would contradict the stage-2 group, which lists the parent → child edge BD-313 → BD-188.1, and every example has a child bead as its source. Wrote "Beyond the stage-2 edges in the last group, an edge whose source is a child bead (BD-nnn.k, created by a split) is held in `br` only and is listed nowhere, because §72.7 has rows for parent beads only; examples are …" (examples as given). Consistency: the longest chain now runs BD-212 → BD-213 → BD-242 and never through BD-187 (G-Q001); it did not before P2R either. The template sentence (X/tmpl.md:488) now reads "The longest chain runs through the M1 exit (BD-213), the M2 exit and …".
- R2 21 · apply · PLAN_SPINE.md:292 · FE-01 `OriginVec` retention; rewrapped.
- R2 22 · apply · plan_parts/03_partIII_a.md:890 · §14.7 quote matches FE-01; rewrapped.
- R2 23 · apply · plan_parts/05_partIII_c.md:127 · §20.4 FE-01 bullet; rewrapped. Other "above τ" uses (03_partIII_a.md:881, 05_partIII_c.md:96) are toy shares far above the threshold, so they were left unchanged.
- R2 24 · apply · plan_parts/03_partIII_a.md:254 · reformer L2 cell (matches §14.12 "mths-n-v1 maps ship at M2–M3").
- R2 25 · adapt · plan_parts/03_partIII_a.md:251 · the row covers CDU/VDU, desalter and gas plant, while the given cells describe only the crude unit. Each family now gets its own §16.2.8 cell: "| crude unit: inside-out + side strippers; vacuum unit: inside-out; gas plants: rigorous column; desalter: none (§16.2.8) | crude unit: inside-out, PR78 (UA-FORL-10); none for the others (§16.2.8) | §16; the crude unit's L1 truth is FI + pumparound balance + preheat fouling (§16.2.8) |".
- R2 26 · apply · plan_parts/03_partIII_a.md:241 · L2 rung row.
- R2 27 · apply · plan_parts/05_partIII_c.md:549 · §21.1 damage timing.
- R2 28 · apply · plan_parts/05_partIII_c.md:953 · INV-INTEG-01 phase.
- R2 29 · adapt · plan_parts/04_partIII_b.md:276–283 · Base law applied. Removing Pr^{−0.33} from the free-β law is right: §21.5 (05_partIII_c.md:632), §15.6 (03_partIII_a.md:1391) and RR6 §7.1 (research/R6_refining_methods_sota.md:1080) all give it without Pr. So does Table A1 of the review RR6 cites as its [V] source (Wilson, Ishiyama and Polley, Heat Transfer Eng. 2017, Cambridge repository 1810/267015, page 28, read directly). The card-option exponents were not applied as given. That table gives Panchal et al. (1999) as a·Re^{−0.66}·Pr^{−0.33}·exp(−E_a/RT_f) − c·τ_w, not Re^{−0.8}, and Polley et al. (2002) as a·Re^{−0.66}·Pr^{−0.33}·exp(−E_a/RT_f) − c·u^{0.8}. RR6 line 1082's "Re^{−0.8}" for Panchal 1999 therefore disagrees with its own cited source. Wrote: "with two card options that fix the Reynolds exponent and add a Prandtl factor: Panchal et al. (1999), α·Re^{−0.66}·Pr^{−0.33}·exp(−E / (R·T_film)) − γ·τ_w, and Polley et al. (2002), which evaluates the exponential at the wall (T_w) and writes removal as γ·Re^{0.8} (§21.5). The card declares its `FoulingForm`, with its exponents, in its digest; a card without one is refused at load (902). [U: RR6 §7.1 prints Re^{−0.8}·Pr^{−0.33} for both options, while the review it cites (Wilson, Ishiyama and Polley 2017, Table A1) gives Re^{−0.66}·Pr^{−0.33} for both and T_film for Polley; each card fixes its exponents from the paper it implements.]" §21.5 and §15.6 are unchanged and now agree with §16.4 on the base law. Polley's wall temperature is kept, as §21.5's FACT row and RR6 state it; the [U] note records the review's T_film.
- R2 30 · apply · X/beads_b.txt:388 · BD-173 acceptance follows §66.4 G-MKT-01.
- R2 31 · apply · plan_parts/12_partIX.md:1120 · 301 `board_not_public`, in code order (301 rows before R3's 302 row). Consistency: §41.5 `board_show` (09_partVI.md:209) adds "Any other principal is refused with 301 `board_not_public` (fixed length, never an empty board; §60.9)."
- R2 32 · apply · plan_parts/01_part0_partI.md:958 · BET-03 falsifier reads the bound L.
- R2 33 · apply · X/beads_b.txt:397 · BD-175 acceptance.
- R2 34 · apply · plan_parts/08_partV.md:2258 · §40.3 `CandidateLineage` (the §40.4 identity fields match 08_partV.md:2270); rewrapped.
- R2 35 · apply · plan_parts/12_partIX.md:1147 · 705 `lineage_mismatch`.
- R2 36 · apply · plan_parts/12_partIX.md:1154 · 715 `reference_casts_not_equivalent`. Consistency: the §67.2 KILL-GYM-SEAT trigger (13_partX.md:946) adds "(a swap between casts not shown equal within the declared band refuses 715 `reference_casts_not_equivalent`)".
- R2 37 · apply · plan_parts/12_partIX.md:1126 · 304 `authority_row_not_current`, after `custody_adr_missing`.
- R2 38 · adapt · plan_parts/12_partIX.md:1143 · row as given, but placed after `receipt_transplanted`, the last 601 row, rather than after `auditor_not_independent`, so it stays in code order before the 704 rows. 703 is StudyLaw, exit 7, as in the 701–714 row.
- R2 39 · apply · plan_parts/13_partX.md:934 · KILL-GYM-PAIR names BD-175's `StudyDecl`.
- R2 non-errors (R2-03, R2-20, R2-33, the S5 36 note and T5_1): verified and not edited. The §45.2 bound sentence, the §13.4 governs-note and the §38.5 planning-only label are all present.

### R2 flags for the lead (not plan edits)

- RR6 §7.1 (research/R6_refining_methods_sota.md:1082) gives Panchal et al. (1999) as Re^{−0.8}·Pr^{−0.33}. The review it cites gives Re^{−0.66}·Pr^{−0.33}, and for Polley et al. (2002) Re^{−0.66}·Pr^{−0.33}, T_film and removal c·u^{0.8}. RR6 is not a plan source and was not edited. §21.5's FACT sentence "Polley et al. evaluate the exponential at the wall" depends on RR6; read the 1999 and 2002 papers before ORC-38 fixes the card forms.
- The R2-23 bead text in br (BD-112.1, BD-309, BD-260.2) and the BD-334.1 request row state "Pr^{−0.33} belongs to Panchal 1999 (β = −0.8)". They should match §16.4: Panchal 1999 at Re^{−0.66}, with the RR6/review discrepancy [U].

### R2 plan changes that need a matching br change

- Edges now in §72.7 cells: BD-105 → BD-376, BD-109 → BD-376, BD-367 → BD-131 and BD-205 → BD-151. All four are already blocking edges in br (snapshot r3_P2.json). No br change.
- §72.2 br-only list: BD-124 → BD-354 is already in br (snapshot). The child-bead examples are in br (snapshot), except BD-183.1 → BD-164.1, which ruling R2-39 says was added after it.
- Label `log:study` on BD-364 (forl-xt07-mjpj): ruling R2-07 says it was added; please confirm.
- Description text: BD-112.1, BD-309, BD-260.2 and the BD-334.1 request row (fouling forms, flag above).
- No new gate key or crate label. The seven new §60.9 subcases are already named in their beads by rulings R2-05, -10, -36, -38, -43, -44 and -47.
