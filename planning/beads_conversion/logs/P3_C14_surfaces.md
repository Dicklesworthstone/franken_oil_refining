# P3 C14_surfaces: bead polishing log

Slice: the 41 refs under `C14_surfaces` in `slices_p3.json` (crates forl-surface, forl-cli, forl-tui, forl-mcp,
forl-render, forl-whatif). Every write was optimistic: a fresh `br show --json` read `updated_at`, the live description
was compared with the dump the edit started from, and the update ran with `br update --if-unchanged`. No write
conflicted. New descriptions are in `desc_P3/<ref>.md`. After the structural change, `br dep cycles --json` is empty.
`check_br.py --ids <41 refs>` reports 0 errors, with no warnings on slice beads.

Result: reviewed 41, changed 18 (5 structural, 7 substantive, 6 marginal).

## Rulings made in this round

1. **The §41.8 payload types live in forl-types (S0). P3 ownership ruling, BRIEF_P1_RULINGS principle 4.**
   - **The types:** `RefusalPayload`, `Fix`, `ActionCall`, `NextAction` and `RegistryRef`. No plan section said where
     they live. BD-196.3 listed them in its forl-surface scope.
   - **Why not forl-surface (U):**
     - §44.3 has forl-warrant (K) return `Result<CheckReceipt, RefusalPayload>`, and §44.11 has it return the payload
       from `authorize_and_reserve`.
     - forl-warrant also holds payloads in `AuditReceipt` and `CallerProjection`.
     - forl-cli emits payloads at M0 with no forl-surface edge (§60.3).
     - BD-196.3's own `simulation_skip_guard` in forl-warrant returns one.

     A forl-surface definition would therefore need a K → U edge, which §60.2 forbids.
   - **Why forl-types:** §60.3's forl-types row already holds `RefusalCode` and `NoAuthorityFlags`, and BD-031 owns
     `RefusalRow`, `FixKind` and `SubcaseKey`.
   - **What BD-196.3 still owns:** the builder, the resolver and `fix_routes.toml`.
   - **Where it is applied:** BD-196.3, BD-101.1, BD-102, BD-226 and WP-M1-12.
   - **Requests appended:** BD-031, BD-080 and BD-158.
2. **forl-whatif owns the sandbox verb engines at M2. P3 ownership ruling, principle 4.**
   - **The gap:** §41.5 and §40.8 install `sandbox_new`, `sandbox_step` and `sandbox_diff`, but no bead built them.
     BD-224 had marked them out of scope, and BD-226 only projected them.
   - **Why forl-whatif:** §43.2's simulate row puts them with `WhatIfWorld`, and §24.5 says a sandbox runs "at θ_nom
     or at the agent's own θ̂, never at θ\*".
   - **Binding reading (principle 8):** `--world <seeded>` anchors the fork on the seat's Actor projection, built
     through `from_actor`, never on a world snapshot (INV-SG-2).
   - **Where it is applied:** BD-224 (scope, design, AC, tests) and BD-226 (Gym-only listing and lane-label parity).
3. **The TUI's human seat. Principle 4.** §41.6 says the TUI "Adds: … a human can occupy a gym seat
   (`Occupant::Human`)" and must never have "an authority path of its own". No bead carried either.
   - Both are now in BD-253.1, with OPEN-GYM-08 "never a gate".
   - A request row asks BD-159.2 to list BD-253.1 as a consumer.

## Beads changed

| Ref | br id | Summary | Class |
|---|---|---|---|
| BD-224 | forl-whatif-b30w | **P3 request row 1 applied (P2R ruling R2-30).** Citing BD-153's or BD-324's receipt for a different fork-engine build now refuses 601 `gate_run_scope_mismatch` (exit 8, `RerunOnAdmittedCatalogue`). This is added to Design, the test `engine_version_matches_bd153`, e2e step 5a, the refusal log, Failure modes and the AC. **Sandbox verbs (ruling 2):** they enter scope, design and AC, with 7 new tests. | substantive |
| BD-101.1 | forl-wp-m0-10-sl9.1 | **Payload fields:** the list now includes `subcase` (§41.8 as applied). The M0 goldens serialise `subcase` and `registry_row` (`#306/reservation_conflict`), so BD-196.1's continuity rule holds with the M1 payload. **M0 `robot_docs` and `schema`:** their scope is now defined. `robot_docs` returns the analyst atlas bundle. Seat and entrant roles, and `--policy-catalog`, are usage errors (exit 2) at M0. **Type home:** ruling 1. **Erratum:** the §60.3 one is marked applied. **Tests:** 2 new AC items and 7 tests. | substantive |
| BD-196.2 | forl-surface-2-ygzd | **Projection table:** re-quoted verbatim from §41.6. The old table had paraphrased the Adds and Never columns and dropped the CLI's read-only store projection, the TUI's human seat and its "no authority path", and the seats' "`EvaluationOnly` reads (703)" and "conversion to a real proof (INV-WAR-3)". **Backend:** `WireBackend` serves the TUI ("serves the CLI, TUI and MCP"). **Tests:** an `EvaluationOnly` 703 case and a `GymApproval`→`AuthorityProof` compile_fail. | substantive |
| BD-196.3 | forl-surface-3-15bq | **Type home:** ruling 1, with a new test (`payload_type_home`). **Erratum:** the §41.8 one is marked applied, with the plan quote. **Override table:** extended with the subcases reachable at M1: 301 `board_not_public`, 304 `authority_row_not_current`, 302 `class_served_by_other_verifier`, 311 `planned_card_rate_over_budget`, 212 `assay_missing` and 705 `lineage_mismatch`. **`Fix::None` list:** extended. **New sweep:** `subcase_catalogue_sweep`, generated from `refusals.toml` over every subcase whose raiser is installed. | substantive |
| BD-201 | forl-g-sg05-7me2 | **Subcase fixtures:** 301 `board_not_public`, 705 `lineage_mismatch`, 304 `authority_row_not_current` and 311 `planned_card_rate_over_budget` are added. The fixture set is now generated from the catalogue, and a new planted case (`subcase_fixture_missing`) checks coverage. **Erratum:** the §66.4 one is marked applied. | substantive |
| BD-339 | forl-seatverbs-8sa0 | **DC-PRA:** added as the third declared-empty class (§41.3: "DC-SIS and DC-REG; DC-PRA while it is barred"; §44.6 A0). A DC-PRA submission refuses plain 304 (§60.9, P2R R2-44). **Tests:** a planted defect, a new test (`dc_pra_barred_declared_empty`) and an AC item. | substantive |
| BD-343 | forl-entrant-u2rf | **Arena subcases:** the M1 forl-arena subcases now surface on the entrant tools: 705 `lineage_mismatch` (`SupplyInput{lineage}`) and the fixed-length 301 `board_not_public` (`HumanAct` OPEN-OWN-05/12, never an empty board). This covers subcase routes, tests, refusal log, Failure modes and the AC. | substantive |
| BD-204.2 | forl-g-sg03-2-drvi | **Edge removed:** BD-204.2 → BD-204.1. The G-SG-04 battery reads no G-SG-03 artifact, and §70.17 runs the two "as separate arms". BD-204 is a task bead, so G7 does not apply, and BD-204 still blocks on both children. BD-205, which reuses these seeds, no longer waits on G-SG-03. | structural |
| BD-226 | forl-mcpfull-yb6t | **Priority p2 → p1:** it blocks BD-242 (p0) and BD-330 with its four children (p1). **Text:** the payload field list includes `subcase`. **Sandbox (ruling 2):** the Gym-only listing and lane-label parity tests, plus 1 AC item. | structural |
| BD-253 | forl-tui-lypb | **Priority p3 → p2:** BD-253.2 blocks BD-259 (p1) and BD-333 (p2), and WP-M3-03 is p2. **Text:** the payload diff includes `subcase`, and BD-201's full planted set is listed. | structural |
| BD-253.1 | forl-tui-1-vwr3 | **Priority p3 → p2.** **§41.6 TUI row (ruling 3):** a human gym seat (`Occupant::Human`, never a gate), no authority path of its own (no forl-signer edge, no flag literal, every action is a registry row), and `WireBackend`. The payload field list includes `subcase`. 2 AC items and 3 tests. | structural |
| BD-253.2 | forl-tui-2-bq5s | **Priority p3 → p2.** **Text:** `subcase` is in the diffed fields. The regression set now names all of BD-201's planted fixtures, where 4 were listed before, plus BD-226's sandbox fixture. A new TUI test checks the `subcase` field. | structural |
| BD-101.2 | forl-wp-m0-10-sl9.2 | **Erratum:** the 311 subcase one is marked applied, quoting the §60.9 row. **Test:** `planned_rate_over_budget_311` asserts `subcase` and `registry_row`. | marginal |
| BD-102 | forl-teach-alyx | **Payload contract:** gains `subcase` and the `registry_row` agreement, plus the type home. **Erratum:** P-17 is marked applied, since §70.17 and §72.7 now read "(meta P-17; §41.8)". | marginal |
| BD-204 | forl-g-sg03-q2i2 | **Errata:** the §41.11 and §60.9 G-SG-04 precheck errata are marked applied, with the §41.11 quote. **Provenance:** notes the removed sibling edge. | marginal |
| BD-204.1 | forl-g-sg03-1-iyyd | **Outputs and provenance:** updated for the removed sibling edge. | marginal |
| BD-325.2 | forl-wp-m0-10-sl9.5 | **Honest controls:** the RGR-06, RGR-07 and RGR-09 ones are re-quoted from the amended §64.5 rows (erratum P2R-R1 applied). RGR-07's `NOT_APPLICABLE` case now uses the plan's wording. **Erratum:** the `close_reason_malformed` one is marked applied. | marginal |
| WP-M1-12 | forl-wp-m1-12-koz | **Shared background:** the §41.8 erratum is marked applied, and the type home and generated subcase sets are noted. **DC-PRA:** added beside DC-SIS and DC-REG. **Order of work:** BD-204.1 and BD-204.2 now run in parallel. | marginal |

## Beads reviewed and left unchanged

Each was checked for:
- `RefusalPayload` field lists and the subcase override;
- stale "erratum proposed" notes;
- the `NoAuthorityFlags` single emitter;
- the G-SG OC and predicate figures against §41.11, §45.10 and §66.4;
- DC-SIS, DC-REG and DC-PRA;
- the `robot_docs`, `schema --class` and `explain_refusal` contracts.

| Ref | br id | Reason unchanged |
|---|---|---|
| WP-M3-03 | forl-wp-m3-03-5v0 | The WP text agrees with BD-253's split and its exit rule. Its priority (p2) now matches BD-253. |
| BD-101 | forl-cli-x26s | This is the integration step. The children carry the M0 contract, and its eight M0 rows match §40.8. |
| BD-101.3 | forl-wp-m0-10-sl9.3 | `warrant release` and its 306 and 304 subcase routes agree with §60.9, and BD-101.1 holds the goldens. |
| BD-196 | forl-surface-l91t | Its child map and cluster lists match §41.5. The new rulings sit in its children. |
| BD-196.1 | forl-surface-1-xcad | The M0 continuity rule, the M0 rows "extended, not redefined", the `robot_docs` and `schema --class` contract (§41.7, §35.4) and DC-SIS, DC-REG and DC-PRA are already consistent. |
| BD-197 | forl-explain-rd7o | `explain_refusal` returns every row field, including the subcase overrides, and has known answers and an exit-parity test. This is consistent with §42.7 and §60.9. |
| BD-198 | forl-render-3crn | It is "not an emitter" (INV-WAR-1), and no payload field list is restated. |
| BD-199 | forl-clisurf-bkdi | The emitter moves at M1, the read-only store projection says so, and the subcase exit override is honoured. |
| BD-200 | forl-mcp-9ish | The island forwards the core's envelope bytes and never re-serialises the flags (INV-WAR-1, INV-OWN-09). |
| BD-202 | forl-robot-y5ku | The G-SG-01 per-arm OC is 0.952 / 0.629 / 0.076. The family figures and the cold-start arm match §41.11 and §66.4. |
| BD-203 | forl-g-sg02-mts8 | The G-SG-02 figures (≥ 27/32, 0.906 / 0.051) match §45.10 and §66.4. Its "clarifying erratum proposed" note on the text-restraint form is still accurate, because the plan has no such text yet. |
| BD-320 | forl-crndiff-r4ig | It owns `crn_pair` and G-SG-08. No payload or emitter claims need changing. |
| BD-321 | forl-cvcreg-3wj2 | The §60.9 704 subcase erratum is already quoted as applied. |
| BD-325 | forl-vvm0-1cnf | The 21 Crosscheck keys and the sole-producer ruling (P2R-R1 item 15) stand. |
| BD-325.1 | forl-wp-m0-10-sl9.4 | Its §64.5 rows are quoted as they stand, with no stale erratum. |
| BD-325.3 | forl-wp-m0-10-sl9.6 | Its §64.5 rows are quoted as they stand, with no stale erratum. |
| BD-330 | forl-m2records-9nkz | It records M2 refs from BD-224, BD-226 and BD-343, and the new sandbox and 601 behaviour arrive through those producers. |
| BD-330.1 | forl-m2records-1-3gst | The four children form a chain, and each needs the previous record set (no excess edge found). The G-SG references match §66.4 and §66.9. |
| BD-330.2 | forl-m2records-2-b628 | Same reason as BD-330.1. |
| BD-330.3 | forl-m2records-3-e8g3 | Same reason as BD-330.1. |
| BD-330.4 | forl-m2records-4-ce9s | Same reason as BD-330.1. |
| BD-339.1 | forl-seatverbs-1-6odu | `plan_solve`, 903, company scope and `RunSimulation` → `plan_solve` at M1 are consistent with BD-196.3. |
| BD-339.2 | forl-seatverbs-2-aw3e | `recon_run`, 702 `model_update_receipt_missing` (exit 2) and the `state_query` walls are consistent. |

## Plan errors and errata proposed (quoted)

1. **§60.3 forl-types row.** It lists `RefusalCode` and "`NoAuthorityFlags` (plain data: five hard-false fields …)"
   but not the §41.8 payload types. Meanwhile §44.3 has K-layer forl-warrant return them: "`-> Result<CheckReceipt,
   RefusalPayload>;`". *Erratum:* add `RefusalPayload`, `Fix`, `ActionCall`, `NextAction` and `RegistryRef` (S0 plain
   data) to the forl-types row.
2. **Sandbox verbs have no crate home.** §41.5 lists "`sandbox_new`, `sandbox_step`, `sandbox_diff`" and §40.8 "M2 /
   M2′ | `whatif`, `sandbox_*`", but the §60.3 forl-whatif row reads only "`WhatIfWorld` over Actor channels;
   actor-safe planner document (FE-02)". *Erratum:* add the sandbox verb engines to the forl-whatif row (ruling 2).
   Also state that `--world <seeded>` anchors on the seat's Actor projection.
3. **The TUI's human seat is never assigned.** §41.6 gives the TUI "a human can occupy a gym seat (`Occupant::Human`)",
   but no WP or §72.7 row names the deliverable. *Erratum:* name it in BD-253's §72.7 acceptance cell.

## Questions for the lead

1. **`run_replay`.** §41.5 lists it in the `simulate` cluster, but the plan gives it no phase, no crate and no
   contract. BD-196.1 holds the row but does not install it. Which crate and phase own its engine? Until a ruling,
   the row stays uninstalled (fail-closed).
2. **Ruling 1.** Should BD-031 own the S0 payload types, or should they go to a new child of WP-WK0-02? The request row
   assumes BD-031, which already owns `RefusalRow`, `FixKind` and `SubcaseKey`.
3. **BD-224 granularity.** With the sandbox engines added, BD-224 carries about five deliverables, all over one
   `from_actor` and fork core. Should it be split, for example into a sandbox child under WP-M2-02?

## Requests

- **Applied:** P3_requests row 1 (BD-224, P2R R2-30). It is marked `APPLIED P3-C14_surfaces` in place.
- **Appended:** BD-031, BD-080 and BD-158 for ruling 1, and BD-159.2 for ruling 3.
