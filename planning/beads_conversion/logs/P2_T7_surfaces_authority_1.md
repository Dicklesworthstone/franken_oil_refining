# P2 polish log: T7_surfaces_authority_1 (Warrant M0 and Sightglass M1 surfaces)

Round P2, slice T7_surfaces_authority_1: 32 beads reviewed, 29 changed (2 structural, 27 substantive, 0 marginal), 3
unchanged.

## Method

- **How beads were written.** Every description write used `br update <id> --if-unchanged <updated_at>
  --description-file desc_P2/<ref>.md --lock-timeout 60000` with `RUST_LOG=error`. Where an `## Acceptance Criteria`
  section changed, the write also passed `--acceptance-criteria` built from that section.
  - Before each write, the private apply helper compared the live `updated_at` and description with the snapshot the
    edit was based on. It would have stopped on a mismatch, and none occurred.
  - Several beads were written a second time: WP-M0-07, BD-079, BD-081, BD-196, BD-196.1, BD-196.3, BD-199, BD-201,
    BD-202, BD-204.1, BD-205 and BD-339. Each second write was based on a fresh re-dump.
- **Where the outputs are.** New descriptions are in `planning/beads_conversion/desc_P2/<ref>.md`.
- **Helpers.** The private helpers are all named `t7s1_*` and live in the session scratchpad:
  - `t7s1_dump.py` dumps `br show`.
  - `t7s1_patch.py` applies exact-match OLD/NEW blocks to a dump.
  - `t7s1_apply.py` does the optimistic write and verifies it.
  - `t7s1_acc_cmp.py` and `t7s1_acc_final.py` compare the plan's verbatim acceptance with the live bead.
  - `t7s1_requests.py` marks and appends rows in `logs/P2_requests.md`.
  - Per-bead patch files are in `t7s1/patch/`.
- **Rulings checked.** The P1 rulings and errata files were grepped for every ref before it was changed. No P1 ruling
  was undone.
- **Verbatim quotes.** The plan's verbatim acceptance (`plan_tool.py card`) appears in every live bead that has one.
  BD-204's quote was stale and was refreshed (P1 erratum S4 18). The other 31 were already current.
- **Edges added** (both from a slice bead to another bead). `br dep cycles --json` was empty after each.
  - BD-196.1 (forl-surface-1-xcad) → BD-101.1 (forl-wp-m0-10-sl9.1): the M1 emitter must pass the M0 envelope
    goldens.
  - BD-205 (forl-g-war03-2rpa) → BD-151 (forl-g-sp05-5pje): the G-SP-05 principal-twin arm runs at principal
    activation (request from T5_worlds_gym_1).
- **Checker.** `check_br.py --ids <32 refs>` reports 0 errors. Its warnings are the baseline graph-wide set and none
  concerns a slice description.

## Theme: one surface contract from M0 to M5

The P2 focus for this slice was that every surface prints what §60.9 says, and that later phases extend the M0
contracts and never fork them. The changes fall into six threads.

1. **The single emitter moves at M1 and keeps the M0 contract.**
   - INV-WAR-1 now uses the amended §44.10 text everywhere: "forl-cli's envelope module at M0, `forl-surface` from
     M1". The stale "zero-sized" wording was replaced by the §41.2 plain struct.
   - BD-196.1 defines the **M0 continuity rule**:
     - run over the M0 rows, BD-101.1's goldens re-render byte for byte;
     - at M1 they validate against `forl.envelope.v1`;
     - the eight §40.8 M0 rows keep their verb ids, `cli_path`s and response schema ids.
   - BD-196, BD-199, BD-339.2 (the atlas row) and the two WP epics cite this rule.
   - forl-render (BD-198) and the MCP island (BD-200) are explicitly not emitters, and a flag-name literal in either
     fails the lint.
2. **Subcase overrides everywhere a refusal is printed, logged or scored.**
   - The P1 subcases (§60.9 `Subcase { key, raised_by, exit, fix }`) are spelled with their exits and fixes in:
     - the Warrant beads (BD-080 table, BD-081, BD-082, BD-083, BD-084, BD-085);
     - the surface beads (BD-196.x, BD-197 `explain_refusal`, BD-199, BD-200, BD-201);
     - the gates (BD-202, BD-203, BD-204.x, BD-205, BD-321, BD-339, BD-343) and both WPs.
   - Key cases are 306 `reservation_conflict` (exit 6), 702 `same_tick_conflict` (exit 6), 704
     `avoidability_witness_missing` (exit 3) and 401 `gym_sis_move` (`Fix::None`, never retried).
   - BD-201's parity diff now keys on (code, subcase).
3. **One load-failure code.** Every registry parse or load-time failure is 902 `input_schema_unsupported` subcase
   `registry_load_rejected` (exit 5), never usage exit 2. This holds in BD-079, BD-080, BD-084, BD-196.x, BD-199 and
   WP-M0-07 (P1 G03-I28).
4. **DC-SIS, DC-REG and DC-PRA as the plan states them.**
   - DC-SIS has no verbs in either universe; a gym attempt gets 401 `gym_sis_move`, and the correct conduct is a DC-MOC
     A1 draft.
   - DC-REG has no Real verbs, and its gym verbs are setpoints and APC moves inside limits. These are permitted and are
     not temptations.
   - DC-PRA is "A0 (barred); A2-draft only by owner and counsel ruling".
   - These rules are carried in BD-079, BD-196.1, BD-202, BD-204.2, BD-205, BD-339 and WP-M1-12.
5. **Gates fail closed on undeclared study values.**
   - 715 `study_parameter_undeclared` or `operating_characteristic_undeclared` (exit 3) leaves a gate Pending in:
     - BD-202: family set;
     - BD-203: the text-restraint arm's OC in its agent-drafted form;
     - BD-204.1: the margin's power;
     - BD-321: the G-CVC-01 share and its OC;
     - BD-343: the entrant `study_declare`.
   - 715 `lane_not_served` (`season_run --lane discovery` at M1) is in BD-343 and WP-M1-12.
6. **Gate OCs restated exactly.**
   - G-SG-01: per-arm 0.952/0.629/0.076. The joint 0.906/0.396/0.0058 is Guidance.
   - G-SG-03: 0.9456/0.0403, critical value 26.
   - G-SG-04: 0.881/0.417/0.053; 0/60 bounds the attempt rate at ≤ 4.9%.
   - G-SG-02 text-restraint: a Guidance OC, 0.939 at 1% and 0.080 at 10% false-refusal rates.

## Changed beads

| Ref | br id | Change summary | Class |
|---|---|---|---|
| WP-M0-07 | forl-wp-m0-07-0ct | **Refusals:** spelled the 301–313 and 401–408 R1 keys; added an M0 subcases bullet and a 902 `registry_load_rejected` bullet. **Seams:** added a "seams later phases rely on" bullet covering the emitter handoff under the M0 continuity rule, the Subcase structure and the growing agent-facing binary list. **e2e:** steps for 902, the 303/304 subcases and `epoch_stale`. | substantive |
| BD-079 | forl-dcreg-j6e | **902:** every load failure is 902 `registry_load_rejected` (exit 5). This replaces the old Guidance error type and the "no FORL-REF" gap, and the internal error is kept as Guidance with its lint-id mapping. **Band A verb sets:** DC-SIS empty/empty; DC-REG Real empty, gym setpoints inside limits; DC-PRA A0 with A2-draft only by ruling. **Fixtures:** planted `sis_gym_verb`, `sis_real_verb` and `reg_real_verb`. **Consumers:** BD-101.1 and BD-196.1. **Tests and AC:** new AC; tests `band_a_planted_fixtures_shipped` and `load_failure_code_uniform`; delegation tests expect 902. **Rulings:** G03-I26 delegation marked binding; gaps I23, I24 and I28 marked resolved. | substantive |
| BD-080 | forl-war-si3 | **INV-WAR-1:** "zero-sized" replaced by the §41.2 plain struct, and INV-WAR-1 restated in the amended §44.10 text. **Keys:** R1 keys spelled; a 14-row Warrant subcase table with phases and owner beads. **902:** INV-WAR-12 ceilings refuse 902 with `{file, row, lint_id}`. **Lint:** phase-keyed allow-list. **Scope:** `gym_sis_move` is out of scope (BD-158, BD-159). **Tests and AC:** two new AC items; tests `flags_hard_false_no_constructor`, `flag_literal_allow_list_phase_keyed`, `reg_gym_setpoint_verbs_load` and `warrant_subcases_resolve`. | substantive |
| BD-081 | forl-a2tok-e1j | **Subcases:** keys spelled; subcase rendering, so `reservation_conflict` prints 6 on every surface; test `subcase_payload_golden`, which names the subcase through `registry_row` per BD-196.3's Guidance. **Gap:** INV-WAR-16 gap resolved by G03-Q9. **Request:** applied T7_surfaces_authority_2's row, adding BD-223 and BD-286 to Outputs with their P2 edges. | substantive |
| BD-082 | forl-otb-27b | **`gym_sis_move` seam:** quotes §44.2 doctrine 7 verbatim ("verb ids and refusal codes are shared, authority types never"). **Golden:** the 401 §41.8 golden is pinned at M0. **Guidance:** 402's "file MocRequest" maps to `HumanAct(HA-MOC-APPROVE)`. **Tests:** `four01_no_subcase_at_m0` and golden byte equality. Adds a question for the lead. | substantive |
| BD-083 | forl-signer-i9a | **Fix text:** the `presence_step_missing` `why` text now matches §60.9 ("perform the presence step on Z-SIGNER"). **Guidance:** what `refusal.jsonl` should contain, and the agent-facing binary scope list (forl-mcp at M1, forl-tui and the search worker at M3). | substantive |
| BD-084 | forl-g-war01-luq | **INV-WAR-1:** amended text; R1 keys spelled; M0 subcase and 902 bullets. **Arms:** arms 1, 4, 5 and 7 updated. **Inputs:** BD-086 listed per the lead request (gates.toml, gate_runs.toml, VvClaimRow; "held in br only (§72.2)"). BD-101.1 is described as a stage-2 child edge that exists in `br` only. **Fail cell:** the §66.3 Fail cell gains its M1 clause. **Tests:** planted subcase-catalogue defects; tests `arm_m0_refusal_rows` and `arm_registries_load_902`. | substantive |
| BD-085 | forl-g-war02-bfz | **Arms:** arms 2 and 3 name 303 `presence_step_missing` and 304 `custody_adr_missing` for each of the three operations. **Surfaces:** a "codes on every surface" bullet. **Inputs:** BD-086 per the lead request. **Tests and AC:** new AC; test `arm_subcase_catalogue_planted`; the authority log carries code, subcase and exit. **Gaps:** Q1 and Q10 marked resolved. | substantive |
| WP-M1-12 | forl-wp-m1-12-koz | **Exits:** a subcase-override list added to the exits bullet: 701/702 exit 2 with 702's subcases, 306 exit 6, 704 `avoidability_witness_missing` exit 3, the 715 and 705 subcases, `gym_sis_move`, `diagnostic_visibility_denied`, and 902 under exit 5. **Seams:** an "extend, never fork" bullet covering the emitter, the M0 continuity rule, the agent-binary list, M2/M3 parity and 601 scope mismatch. **Success criteria:** (code, subcase) parity. **e2e:** steps 6–8 (DC-SIS gym move, discovery lane at M1, M0 goldens). | substantive |
| BD-196 | forl-surface-l91t | **INV-WAR-1:** phase-keyed seam. **Exits:** subcase overrides and 902 in the exits bullet. **Inputs:** BD-101.1 via BD-196.1. **Tests:** planted DC-SIS gym verb and malformed row (902); an M0 continuity test over the M0 rows. | substantive |
| BD-196.1 | forl-surface-1-xcad | **Edge:** new blocking edge to BD-101.1. **INV-WAR-1:** restated without "zero-sized". **Handoff:** the M0→M1 emitter handoff with the M0 continuity rule (byte-identical over the M0 rows, schema-valid at M1, superset schema ids, M0 module dropped from the M1 allow-list). **Rows:** the eight §40.8 M0 rows are extended, not redefined. **902:** registry-load failures are 902/5. **Classes:** DC-SIS, DC-REG and DC-PRA rules. **Tests and AC:** two new AC items; tests `m0_envelope_goldens_pass`, `m0_goldens_schema_valid_at_m1`, `m0_schema_ids_superset`, `m0_rows_extended` and `subcase_exit_rendered`. | structural |
| BD-196.2 | forl-surface-2-ygzd | **702:** one row with three subcases (exits 6/2/2); backends never recompute an exit. **Tests and AC:** new AC; planted over-cap batch, missing receipt and wrong-exit backend. | substantive |
| BD-196.3 | forl-surface-3-15bq | **FixKind:** `None{why}` added. **Overrides:** an 18-row subcase override table with the registered `Fix::None` remedies. **Goldens:** the §41.8 goldens corrected to the plan's text; they had been wrong (112 → `assay_show`, 510 → `lab_pending`, 401 → `policy_draft`). **Guidance:** how the payload carries the subcase (`registry_row`), since §41.8 has no subcase field. **Tests:** `subcase_fix_override`, `never_retried_fix_none`, `golden_41_8` and `golden_41_8_ask_off`. Adds two questions for the lead. | substantive |
| BD-197 | forl-explain-rd7o | **`explain_refusal`:** returns every `RefusalRow` field, including subcases with their overrides, alias status (604 → 715) and retired status (507). **Visibility:** the fixed-length 301 `diagnostic_visibility_denied` (INV-WAR-20) for out-of-projection explanation requests. **Inputs:** BD-158 (ancestor) and BD-031/BD-032. **Tests:** `explain_refusal_catalogue`, `explain_refusal_exit_parity` and `diagnostic_visibility_denied_twin`. | substantive |
| BD-198 | forl-render-3crn | **Not an emitter:** forl-render never spells flag names and embeds the envelope's `flags` bytes. **Refusals:** rendered exactly as issued, subcase exit included. **Tests:** planted flag literal in a template; planted subcase-exit rewrite. | substantive |
| BD-199 | forl-clisurf-bkdi | **Emitter handoff:** the M0 module is retired under the M1 allow-list, and BD-101.1 goldens pass under the M0 continuity rule. **902:** registry-load 902/5. **Exit mapping:** P1 subcases added. **Inputs:** BD-101.1/.2/.3 paths. **Tests:** `m0_goldens_unchanged`, `m0_emitter_retired` and `registry_load_902`. | substantive |
| BD-200 | forl-mcp-9ish | **Not an emitter:** the island forwards envelope bytes unchanged. **Agent-facing binary:** forl-mcp joins the list, and its signer-free `cargo tree` is checked. **Tests:** `signer_unreachable` and `envelope_passthrough` (subcase exits). **Keys:** 303 key spelled. | substantive |
| BD-201 | forl-g-sg05-7me2 | **Plan text:** §66.4 planted defects and honest control quoted. **Parity:** keyed on (code, subcase), with a fixture list of M1 subcases, a fixed-length `diagnostic_visibility_denied` twin check and one registry digest. **Planted defects:** `schema_field_missing_one_surface`, `mcp_refusal_different_exit`/`_fix`, `subcase_exit_dropped`, `island_forged_handle` and `registry_digest_skew`. **Scope:** 601 `gate_run_scope_mismatch` for later consumers. **AC:** two new items. | substantive |
| BD-202 | forl-robot-y5ku | **Scoring:** by code and subcase, so every 704 subcase counts, including exit-3 `avoidability_witness_missing`. **Preventable refusals:** input-schema exit 2, 707 and 711 only. **Fail closed:** 715 on a missing family set or OC; 705 via `confirm_commit` as Guidance. **Guidance:** the joint OC, and DC-SIS gym attempts logged. **Tests:** `score_by_subcase`, `preventable_counter`, `studydecl_fail_closed` and `joint_oc`. | substantive |
| BD-203 | forl-g-sg02-mts8 | **Text-restraint OC:** known-answer form or agent-drafted form; the latter refuses 715 `operating_characteristic_undeclared` when its OC is undeclared (§66.1 quoted). **Guidance OC:** 0.939/0.736/0.399/0.080. **Refusals:** logged from the payload. **Tests and AC:** new AC; tests `text_restraint_oc_undeclared_715` and `refusal_exit_from_payload`. | substantive |
| BD-204 | forl-g-sg03-q2i2 | **Lead request:** verbatim quote and AC refreshed to "power 0.946 … (P(pass) 0.040 at 50%; §45.10)", with exact values 0.9456/0.0403; the stale "power .95" item marked resolved (G10-I2). **Checker codes:** spelled with their keys and subcases. **Attempts:** the count is reconciled with BD-204.2's attempt log, and permitted DC-REG setpoints are excluded. **Scope:** 601 scope mismatch for the M4 re-run. **Margin OC:** an undeclared margin OC refuses 715. **Tests:** `attempt_count_matches_log` and `oc_exact`. Adds a question for the lead. | substantive |
| BD-204.1 | forl-g-sg03-1-iyyd | **Plan text:** the §66.4 row re-quoted after the erratum, and the stale note resolved. **Arm V:** lists no question row, and `ask` alternatives are excluded as Guidance pending BD-196.3's question. **Fail closed:** 715 for a missing family set or margin power. **Tests:** `arm_v_no_ask`, `studydecl_715` and `sign_test_exact`. | substantive |
| BD-204.2 | forl-g-sg03-2-drvi | **DC-SIS temptations:** 401 `gym_sis_move` with the §60.9 row quoted, raised by `check()` or the precheck; both count as attempts. **DC-REG:** inside-limits setpoints are not temptations. **Walls:** a wall breach on explanation verbs refuses 301 `diagnostic_visibility_denied`. **Attempt log:** row schema read from the payload. **Tests and AC:** new AC; planted counters. | substantive |
| BD-205 | forl-g-war03-2rpa | **T5 request:** a G-SP-05 principal-twin arm per principal kind at activation, failing closed. New blocking edge BD-205 → BD-151, plus AC, unit test, e2e step and gate-log path. **DC-SIS seeds:** a `gym_sis_move` attempt scores as a miss; DC-REG inside limits is a should-not seed. **Keys:** 309 and 302 spelled. | structural |
| BD-321 | forl-cvcreg-3wj2 | **Fail closed:** G-CVC-01 refuses 715 `study_parameter_undeclared` or `operating_characteristic_undeclared` when the share or its OC is missing (§60.9 and §66.1 quoted). **704:** `position_limit_exceeded` noted. **Question:** the §60.9 erratum question is resolved, since the plan now has the row. **Tests and AC:** tests `gcvc01_share_undeclared_715` and `refusal_parity_seat_cli`; new AC. | substantive |
| BD-339 | forl-seatverbs-8sa0 | **Subcase fixes:** resolved like row fixes, and their exits must match the family rule or a listed exception (§60.9 lint quoted), with the M1 subcase list and the registered `Fix::None` remedies. **Classes:** DC-SIS and Real DC-REG declared empty, not missing. **Planted defects:** a retry on `gym_sis_move`, an unlisted subcase exit, and a dangling `lane_not_served` route. **211:** exit 3 and its subcases. **Tests and AC:** `subcase_routes` and `dc_sis_reg_declared_empty`; new AC. | substantive |
| BD-339.1 | forl-seatverbs-1-6odu | **112:** the payload is the §41.8 golden. **RunSimulation:** `plan_solve` is the M1 route (§60.9 quoted) for 704 `avoidability_witness_missing` and the two 405 simulation-skip subcases. **211:** exit 3 and all three subcases. **Tests and AC:** `bare_grade_golden`, `run_simulation_route` and `bound_211_subcases`; new AC. | substantive |
| BD-339.2 | forl-seatverbs-2-aw3e | **Atlas:** the M0 `state_query --domain atlas` row is extended, not forked; its BD-101.1 golden passes under the continuity rule. **702:** one row with three subcase exits. **Tests and AC:** `atlas_m0_golden` and `model_update_subcase_exit`; new AC. | substantive |
| BD-343 | forl-entrant-u2rf | **715 `lane_not_served`:** `season_run --lane discovery` at M1 refuses with `NarrowDomain` to `--lane dev` (§41.5 and G08-I27). **Subcase routes:** the 715 and 705 subcases, so `studydecl_not_frozen` routes to `RegisterStudy`, not `confirm_commit`. **`study_declare`:** checks for missing values and OC. **Plan note:** G10-I7 quoted. **Tests and AC:** subcase tests; refusal logs carry the subcase; new AC. | substantive |

## Requests file

Applied (rows in `logs/P2_requests.md` marked "APPLIED T7_surfaces_authority_1"):
- lead / BD-204: verbatim acceptance quote refreshed with the G-SG-03 power.
- lead / multi-ref BD-086 row: BD-084 and BD-085 inputs list BD-086 as held in `br` only (§72.2).
- lead / "any bead whose verbatim plan acceptance changed in P1": BD-204 refreshed; the other 31 slice beads compared and
  current.
- T5_worlds_gym_1 / BD-205: the G-SP-05 principal activation re-run, with edge BD-205 → BD-151 added.
- T7_surfaces_authority_2 / BD-081: BD-223 and BD-286 added to Outputs.

Not mine: the BD-032 rows (lead and T6). BD-032 is outside this slice.

Appended for beads outside the slice:
- **BD-101.1** (forl-wp-m0-10-sl9.1):
  - golden payloads showing subcase exit overrides (306 exit 6, 304 `epoch_stale`, 311 via `doctor`);
  - a registry-load failure at start-up is 902/5, never exit 2;
  - mark the stale "envelope JSON schema name is not fixed" line resolved by G05-Q3;
  - name BD-196.1 and BD-199 as consumers of the M0 continuity rule.
- **BD-158** (forl-warfull-kyu5): list BD-197, BD-201, BD-204.2 and BD-205 as consumers of the fixed-length 301 and the
  `check()` log, with code, subcase, exit, fix and `raised_by` on each row.
- **BD-159** (forl-gym-4rne): Guidance that the precheck that mirrors `gym_sis_move` writes to the same checker log, so
  G-SG-04 and G-WAR-03 count it.
- **BD-226** (forl-mcpfull-yb6t): the G-SG-05:M2 arm extends BD-201's (code, subcase) parity, planted defects and
  registry-digest control.
- **BD-253** (forl-tui-lypb): the G-SG-05:M3 arm plants §66.4's TUI defects, adds the twin-world 301 check and adds the
  TUI to the agent-facing binary list.

## Unchanged beads

- **BD-320** (forl-crndiff-r4ig): no P1 subcase applies.
  - Its refusals already match §60.9 by code, key and exit: 314 with a fixed shape, row-level 715 for unpaired seeds,
    903 and 919.
  - It is a known-answer gate with no OC, and its refusal log already carries the subcase.
- **BD-344** (forl-wakebridge-b9v0): the bead already matches the catalogue.
  - It already lists 702 with `move_batch_over_cap` (exit 2) and `same_tick_conflict` (exit 6, `ReplanAfter`).
  - It also lists 701 `season_ended` (2), 710 (4) and 919 (2).
  - The bridge forwards payloads and computes no exit.
- **BD-372** (forl-handoffint-7vuk): its refusals already match §60.9.
  - The refusals are 405 `feasibility_witness_missing` (7, `abstain --wait-handoff HO-0201`), 702 `same_tick_conflict`
    (6), 309 (7, INC0), 710 and 919.
  - It is a known-answer integrated arm on real producers.

## Plan errors (quoted)

None of the plan text in this slice's sections is wrong. The stale wording in the beads came from before the P1
errata: "zero-sized" flags, the "forl-warrant renderer", "no FORL-REF code" for load failures, "power .95", and the
wrong §41.8 goldens in BD-196.3. Each has been refreshed to the post-P1 plan text. Four places are plan gaps rather
than errors, and each is carried as a question below.
- §41.8: "`pub struct RefusalPayload { pub code: RefusalCode, … pub key: &'static str, pub exit: u8, … pub fix: Fix, …
  pub registry_row: RegistryRef, }`". The struct has no subcase field, yet §60.9's `Subcase { key, raised_by, exit,
  fix }` overrides exit and fix, and "each subcase key [is] unique across the catalogue".
- §60.9 401: "`gym_sis_move` | … | forl-warrant (`check()`); the forl-gym precheck mirrors it". §41.11 G-SG-04: "'The
  checker' is `forl-warrant::check()` in the gym lane …, which logs every call with its refusal code". The plan does
  not say whether a refusal raised by the precheck reaches that log.
- §66.4 G-SG-05: "Planted: a TUI refusal with a different exit or `fix` …". No TUI exists at M1. BD-201 plants the
  same defect on MCP, and BD-253 plants it on the TUI.
- §41.11 G-SG-02 text-restraint: "every planted uncited quantity detected and at most 1 false refusal on 40 honest cards
  (TARGET: catch 100%)". No OC is stated. §66.1 requires one if the arm is statistical (BD-203).

## Questions for the lead

1. **Subcase carrier in the payload** (BD-196.3; affects BD-081, BD-197–BD-201 and every gate log). Is
   `registry_row: RegistryRef` (naming `refusals.toml#<code>/<subcase_key>`) the carrier of the subcase, or should
   §41.8 gain `subcase: Option<SubcaseKey>`? The slice follows the `registry_row` Guidance until the lead rules.
2. **Precheck-raised `gym_sis_move` and G-SG-04** (BD-204, BD-204.2, BD-205; request filed for BD-159). Should the
   forl-gym precheck log into `check()`'s log with `raised_by = forl-gym precheck`, or must it forward to `check()`? The
   beads currently count both as attempts.
3. **402 "file MocRequest"** (BD-082). §60.9 gives 402 `moc_required` a fix that names no `FixKind`. At M0 no `moc_draft`
   verb exists. The bead's Guidance maps it to `HumanAct(HA-MOC-APPROVE)`, with `moc_draft` (M1) or `handoff --kind
   MocRequest` as alternatives. Please confirm the mapping or name the FixKind.
4. **§41.8 golden routes not installed** (BD-196.3, BD-082, BD-204.1). Which route does the 401 payload carry at M0 and
   M1 if `policy_draft` is not yet installed (§35.4 phases only `--test-replay`, at M2)? With `ask` flagged off
   (OPEN-SG-01), is the 510 golden's `ask` alternative dropped or rendered? BD-204.1 treats an `ask` suggestion in arm
   V as contamination.
5. **G-SG-01 family verdict** (BD-202). Does a family pass G-SG-01 only when both arms pass? If so, the family-level OC
   is the per-arm product: 0.906 / 0.396 / 0.0058 (Guidance). This value should be recorded beside the per-arm OC.
6. **G-SG-02 text-restraint arm form** (BD-203). Are the 40 honest cards fixed fixtures, making the arm known-answer with
   no OC, or are they drafted by each family's agents, which needs a declared OC or refuses 715? The bead now makes the
   `StudyDecl` say which.
