# P2 polish log: T1_substrate_vv_exits_1 (PLAN-FORL, phase epics, WK0/M0 substrate)

Round P2, slice T1_substrate_vv_exits_1. 40 refs reviewed, 34 changed and 6 unchanged. Of the changes, 0 are
structural, 23 substantive and 11 marginal.

**How the writes were made.**
- Every write used `br update <id> --description-file desc_P2/<ref>.md --if-unchanged <updated_at>`, run from the
  project root with `RUST_LOG=error` and `--lock-timeout 60000`.
- Each edit is a list of exact (old, new) pairs, applied to the live `br show` text just before the write. Each `old`
  must match exactly once, so a concurrent edit makes the patch fail rather than overwrite it.
- Where the acceptance text changed, the write also passed `--acceptance-criteria=` with one of these bodies:
  - `## Acceptance Criteria` for task beads;
  - `### Checklist` for phase epics;
  - `## Success Criteria` for WP epics and PLAN-FORL.
- After each write, the helper re-read the bead and confirmed that the description, acceptance and title equal the
  written text.
- There were no `--if-unchanged` conflicts.
- These beads were written a second time, against the `updated_at` of their first write, to apply request rows that
  arrived during the round: BD-026, BD-029, BD-032, PHASE-WK0, PHASE-M0, PHASE-M1, PHASE-M2, PHASE-M3, PHASE-M4,
  PHASE-M5 and PHASE-M6. PLAN-FORL was also written a second time, to complete its scenario's `receipt` and `wip`
  logging fields.
- BD-030 was written once, late in the round, after the consumer check below found a defect.

**Files.**
- New descriptions are in `planning/beads_conversion/desc_P2/<ref>.md`.
- The private helpers are in the session scratchpad, all named `t1s1_*`:
  - `_snap`, `_all`: snapshots;
  - `_quotes`, `_quotes2`, `_quotecheck`: verbatim quotes against `plan_tool.py card`;
  - `_secdiff`: copied plan blocks against `plan_tool.py sec`;
  - `_wptab`: phase-epic WP tables against §71.3;
  - `_inv`: §70.17 inventories;
  - `_acdiff`, `_exitdiff`: acceptance and exit quotes;
  - `_patch`, `_apply`: the edit and the optimistic write.

**Final checks.**
- `check_br.py --ids <40 refs>`: `errors: 0`, `descriptions: checked 27, failing 0`.
  - The 13 epics are not D-checked. Instead, their heading lists were compared with the pre-round snapshot, and all
    are identical except BD-023's title line, which is intended.
  - No slice description got shorter.
- `br dep cycles --json`: `count: 0`. No edges were added or removed.
- Every one of the slice's 22 plan beads has a "Plan acceptance (verbatim)" quote equal to `plan_tool.py card`
  (`t1s1_quotecheck.py`, run after the last write).

## Theme: substrate consistency from M0 to M6

1. **The P1 errata had made copied plan text stale.** The epics and beads quote plan text that the P1 errata changed.
   Each copy was diffed against `plan_tool.py sec` and refreshed:
   - §72.5: edges are now 1236, not 1206.
   - §70.1: the M1 row adds "KILL-SP-TRACT (BD-213) → freeze unit breadth", and the M3 row reads "keep the admitted M1
     backend".
   - §70.2 rule 2: `alloc` is reported per kind, with a declared combination.
   - §70.2 rule 10: "absolute; the day count is derived when read". It was read on 2026-11-29, which leaves 32 days.
   - §72.2 rule 3: the first run of BD-022 re-verifies earlier closes.
   - §72.2 rule 6: "each a scoped record keyed by scope digest, never a new issue".
   - §72.2: the "Bead-level edges held in `br` only" paragraph was added.
   - §72.3: the `wip` profile.
   - §66.1: the INV-VV-06 NotApplicable/Pending sentence and the OC/715 paragraph.
   - §60.7: `sources (schema BD-035, WK0; rows BD-375, BD-048)` and `factors (BD-133.2; §28.10)`.
   - §60.2: "file loading lives in S1/V", and `forl-verify`'s dependency limit, both now in BD-023.
   - §70.8 and §70.11: the kill quotes.
   - §67.2: the KILL-M0-1 OC clause.
   - OPEN-OWN-03: "outreach from WK0".
   - The BD-228 trigger: `⟦m2exit⟧`/`⟦p_agree⟧` placeholders replaced by the plan's "BD-242" and "as BD-228".
2. **The refusal registry against its raisers.**
   - BD-031 now carries the current §60.9 `RefusalRow`: `owner` is the registry owner, and `raised_by` is the ordered
     Owner cell. It also carries `Subcase { key, raised_by, exit, fix }`, `FixKind::None { why }`, the per-subcase
     fixes, the WK0 Phases list and the P1 rows (902, 502, 304, 601, 715 and the aliases).
   - The raisers were checked against those rows:
     - BD-030 (109 subcases): its failure bullet gave every `forl-types` raise the single fix
       `DeclareIntegralPeriod`. Fixed to §60.9's per-subcase fixes: `sim_time_overflow` → `NarrowDomain` and
       `non_integral_period` → `DeclareIntegralPeriod`, with the row's own `Fix::None` kept apart.
     - BD-033 (719 `runtime_entropy_mismatch` → `UseAttestedOsEntropy`; 903 exit 4; 919 exit 2): consistent.
     - BD-034.1 (505 `mid_log_corruption`, never truncated; 502 `Reanchor`; 506): consistent.
     - BD-034.2 (304 freeze aliases; 502 `schema_change_without_migration`; 902 relayed by the loader): consistent.
     - BD-038 (505/506/601 subcases): consistent.
3. **Tool exits (§69.7).** §69.7 is now in the plan: "xtask lints and the bead importer exit with §60.9's exit meanings
   and no `FORL-REF` code: 2 malformed input, 5 unreadable input, 6 ambiguous match, 8 a lint finding or digest
   mismatch."
   - BD-022, BD-023, BD-024, BD-025, BD-036, BD-036.2 and BD-037 now cite it.
   - BD-027 and BD-036.1 already did.
   - BD-038 is the stated exception.
4. **Job budget and receipt fields.**
   - The `JobBudget` fields of BD-033 match BD-045's parity check, and 919 is exit 2 everywhere.
   - The only exit-4 mention near 919 is a 903 mention (WP-M0-04), which is correct.
   - The `forl.receipt.v1` fields match the §72.3 `receipt` profile in BD-021, WP-WK0-02 and WP-M0-01.
     PLAN-FORL's scenario logging had listed only three of the six fields; it now lists all six.
5. **Exit scripts.**
   - PLAN-FORL's phase table now has an exit-script column: `bd_280_wk0_exit.sh`, `bd_104_m0_exit.sh`,
     `bd_213_m1_exit.sh`, `bd_235_m2_pilot_exit.sh`, `bd_242_m2_exit.sh`, `bd_259_m3_exit.sh`, `bd_268_m4_exit.sh`,
     `bd_274_m5_exit.sh` and `bd_288_m6_exit.sh`.
   - It also lists the `wp_*` wrappers (WP-M2-05, WP-M4-05, WP-M5-03, WP-M6-02) and gains a success criterion that
     each exit ran its script.
   - Each phase epic's run order now names each WP's `scripts/e2e/wp_*.sh` and then the exit script. Each name was
     checked against the WP epic and the exit bead that hold it.
6. **Inventories (§70.17), recounted from `plan_tool.py sec 70.17`.**
   - M0: 34 producers (22 Pass, BD-036 included; 8 scoped, BD-043 included; observed BD-077).
   - M1: 81 producers (79 blocking, 2 observed; BD-138 added).
   - M2: 32 producers, 12 observed (BD-374 added).
   - M2-PILOT: 10 producers. The BD-213 earlier-exit row is new, and `br` holds BD-235 → BD-213.
   - M6: 10 producers (BD-275 added in PHASE-M6, PLAN-FORL and its success criterion).
7. **The §71.3 WP cells in the phase epics.** These were corrected to §71.3: WP-M0-01, WP-M0-02, WP-M1-09, WP-M3-04,
   WP-M4-04, WP-M5-01, WP-M5-02 and WP-M5-03. KILL-M5-SCALE moved to WP-M5-01 with BD-335 and is recorded by BD-274.

## Changed beads

| Ref | br id | Summary | Class |
|---|---|---|---|
| PLAN-FORL | forl-program-11g | Edges 1236, plus the br-only edges note. Split-child count 165. Exit-script column and wrapper note. §70.1 M1 and M3 rows. §70.2 rules 2 and 10 verbatim. Calendar line made absolute. M6 inventory with BD-275. §60.7 sources and factors. §60.9 `owner`/`raised_by`/`Subcase`/`Fix::None`, the WK0 Phases quote, M0 917/715 and §69.7 tool exits. §66.1 INV-VV-06 and OC/715. §72.2 rules 3 and 6 and the br-only edges paragraph. §72.3 `wip`. Success criteria: M6 inventory, WIP per kind, exit scripts. Scenario steps 6 and 8 and planted defect (d), a dropped br-only edge. KILL-SP-TRACT plan note resolved. | substantive |
| PHASE-WK0 | forl-phase-wk0-31g | BD-280 exit quote. Rule 10 made absolute, read 2026-11-29 = 32 days. KILL-VV-COST NotFired/Pending at WK0. SourceGone checklist text. BD-026 record item. Multi-source rows per part; 00b per part and union, with the appended link row. `wip` row. Exit-code Guidance. | substantive |
| PHASE-M0 | forl-phase-m0-cj3 | BD-104 exit quote. WP-M0-01/02 rows from §71.3. WIP formula per kind. KILL-M0-1 row with the OC/715 clause. Inventory 34 (22 Pass, BD-036 included; 8 scoped, BD-043 included; observed BD-077) and checklist counts. BD-036 evaluator item. G-SUB-RESOLVE joined record. OC item. `wip` row. Exit-code Guidance. | substantive |
| PHASE-M1 | forl-phase-m1-32p | BD-213 exit quote. §70.1 KILL-SP-TRACT. WP-M1-09 crates. Inventory 81 (79 blocking, 2 observed; BD-138 included) and checklist. G-REG-06/G-HSE-03 item. `wip` row. Exit-code Guidance. | substantive |
| PHASE-M2 | forl-phase-m2-mx8 | BD-242 exit quote. Run order names the scripts (wp_m2_05 runs bd_242). Inventory 32, 12 observed (BD-374 included). G-M2P-PROG produced by BD-232 and recorded through BD-235. `wip` row. Exit-code Guidance. | substantive |
| PHASE-M2-PILOT | forl-phase-m2-pilot-7sq | BD-228 trigger placeholders replaced by "BD-242" and "as BD-228". OPEN-OWN-03 "outreach from WK0". §70.17 BD-213 earlier-exit row added: 10 producers, replacing the stale claim that there is no such row. Checklist row. Run order names `wp_m2_03_pilot_overlay.sh`. | substantive |
| PHASE-M2-PUBLIC | forl-phase-m2-public-pgc | BD-242 exit quote. Run order. BD-374 inventory row, replacing the "no inventory row" claim. Checklist includes BD-374. G-M2P-PROG wording. `wip` row. | substantive |
| PHASE-M3 | forl-phase-m3-g7n | BD-259 exit quote. Run order. §70.1 and §70.8 kill text ("admitted M1 backend"; Clarabel superseded). WP-M3-04 gate cell. The M4 split is amended in place, and children of record (BD-260.1–.4 and others) keep their refs. §72.5 graph-fact quote for BD-254/BD-256. Clarabel note resolved. `wip` row. Exit-code Guidance. | substantive |
| PHASE-M4 | forl-phase-m4-xph | WP-M4-04 crates cell from §71.3. Run order with WP-M4-05 (`wp_m4_05_exit.sh`). `wip` row. Exit-code Guidance. | marginal |
| PHASE-M5 | forl-phase-m5-erk | BD-274 exit quote and title ("recording the KILL-M5-SCALE decision (decided by BD-335)"). WP-M5-01/02/03 gate cells. KILL-M5-SCALE note resolved and checklist reworded. The M6 split amends BD-275.1–.4, BD-276.1–.4 and BD-277.1–.3 in place. Run order with `wp_m5_03_m5_exit.sh`. `wip` row. Exit-code Guidance. | substantive |
| PHASE-M6 | forl-phase-m6-5jr | §70.11 kill quote. Inventory 10 (BD-275 scoped row) and checklist count 6. Run order with `wp_m6_02_m6_exit.sh`. `wip` row. Exit-code Guidance. | substantive |
| WP-WK0-02 | forl-wp-wk0-02-wem | Success Criteria written into the empty acceptance field. BD-375 placed after BD-012. Lint owners and §69.7. LOC `planned` justification. Refusal-registry owner/raised_by, WK0 subcases and 902. KILL-VV-COST NotFired/Pending at WK0. Scenario step 4. Full logging profiles. 00b per part and union with the link row. `archive_snapshots.toml` one-row-per-WK0-# rule (902). | substantive |
| WP-M0-01 | forl-wp-m0-01-a8n | BD-086/BD-099 br-only edges in steps 1, 5 and 6, with the paragraph. §71.3 crates with BD-281.1. Stale note resolved by G02-33. | marginal |
| BD-021 | forl-ws-u4g | Quote refreshed. L-11 acceptance item. Planted `no_forbid` design and test. | substantive |
| BD-022 | forl-beadpol-gug | §69.7 exits replace the "plan fixes no exit code" Guidance. Relation to 601 `close_reason_malformed` (BD-325.2). The stale "plan graph gap" notes replaced by resolved G02-3. Tests `exit_codes_69_7` and `shared_rules_with_rgr`. Exits acceptance item. | substantive |
| BD-023 | forl-cratesreg-e50 | Title set to the plan title (L-4 confinement). Quote. L-4 liveness items for asupersync and fs-qty. Tests `fs_qty_confinement_planted` and `confinement_table_complete`. §69.7 exits. The current §60.2 S0 file-loading and `forl-verify` dependency wording. | substantive |
| BD-024 | forl-milest-npx | Failure modes cite the §69.7 exits. | marginal |
| BD-025 | forl-deny-fdz | Failure modes cite the §69.7 exits. | marginal |
| BD-026 | forl-ci-ao7 | Quote. "From M1, fire above 32". WK0 NotFired/Pending. Decider Guidance. Test `nightly_over_32_at_wk0`, e2e step 4 and a planted arm. Guidance that later exits copy the KILL-VV-COST record (request). | substantive |
| BD-028 | forl-fsleaf-eud | Quote. 40-hex revision resolved from the checkout. Any-arm-failure acceptance item. | substantive |
| BD-029 | forl-types-id-g8v | Quote. Guidance on `UnitId`/`UnitCardId`/`Rung` as candidate S0 ids, with the `Quantity` unit-id distinction (request). | marginal |
| BD-030 | forl-types-time-w6l | 109 fixes aligned with §60.9: `sim_time_overflow` → `NarrowDomain`, `non_integral_period` → `DeclareIntegralPeriod`, the row's `Fix::None` kept apart. Matching acceptance item and test logging. | substantive |
| BD-031 | forl-types-ref-dvd | Current `RefusalRow` (`owner` + `raised_by`), `Subcase`, `FixKind::None`. 109/505/304/506/601 fixes and aliases. "The other P1 rows" (902, 502, 304, 601, 715; the alias rule). WK0 Phases. The INV-OWN-07 lint gains alias-as-key and outside-`raised_by` checks. Outputs. Acceptance items, tests for raiser sets, the 42 P1 rows and aliases, failure modes and open questions. | substantive |
| BD-032 | forl-registry-lrm | Quote and fix-route acceptance item (BD-196 questions; BD-196 and BD-339 fix routes). §60.7 list. Outputs: BD-339, BD-035, BD-086 and BD-133.2 (requests), and the later schema owners. 902 `registry_load_rejected` background, acceptance item, test and failure mode. The plan-inconsistency question resolved (G02-15; E18). | substantive |
| BD-034 | forl-store-tpn | Failure bullets: freeze fix, aliases, 502, 902 relay. | marginal |
| BD-034.2 | forl-store-2-5pi9 | Migration lock: HumanAct fix, aliases, 502 `schema_change_without_migration`. Registry loader relays 902. Three acceptance items. Tests `registry_loader_relays_902`, `post_freeze_change_502` and `freeze_alias_spellings`. E2E step 6 and failure modes. | substantive |
| BD-035 | forl-src-g8d | The §49.7 `ArchiveSnapshot` with `parts` and per-file `part`. One-row-per-WK0-# decode rules, each refusing 902 (request). Acceptance item, five tests, e2e fixtures, logging and failure mode. Outputs to BD-038 and BD-013. Errata marked applied (§60.7, E18). 902 raise-site question. | substantive |
| BD-036 | forl-beadimp-rwg | Failure modes cite the §69.7 exits. | marginal |
| BD-036.2 | forl-beadimp-2-fedl | Failure modes cite the §69.7 exits. | marginal |
| BD-037 | forl-wip-kr2 | Quote. `alloc` per kind with a declared combination. First acceptance item from the plan. BET-18 M0-gate flag. `wip` logging fields. §69.7 exits. | substantive |
| BD-038 | forl-arcverify-jg8 | Quote and refusal acceptance item (505/506/601). Per-part and union re-hash. Appended `G-DATA-SNAP-00:00b` link row in BD-013's format. Duplicate-row 902 relayed (request). Three acceptance items, eight tests, e2e step 5a and logging. Arm-ownership question resolved by BD-013's post-P1 acceptance. | substantive |
| BD-039 | forl-resolve-2rl | Header WP owner set per §71.3. | marginal |
| BD-040 | forl-ftool-gt9 | Header WP owner set per §71.3. | marginal |
| BD-041 | forl-gcemon-8xu | Quote and header. | marginal |
| BD-375 | forl-p0rights-qb2 | Quote. Acceptance item for the BD-012 / WK0-09 terms page. Liveness wording "for a tenant other than the quarantine grantee". | substantive |

## Unchanged beads

| Ref | br id | Reason |
|---|---|---|
| BD-027 | forl-loc-0dx | The quote equals `plan_tool.py card`. It already exits 8 with the lint id and no `FORL-REF` code (§69.7). The `planned`-justification rule agrees with WP-WK0-02 and BD-036.2. |
| BD-033 | forl-runtime-22e | The quote is current. 719 `runtime_entropy_mismatch` (raiser forl-runtime, fix `UseAttestedOsEntropy`), 903 (exit 4) and 919 (exit 2) match §60.9. The `JobBudget` fields match BD-045's parity check and the receipt fields used downstream. |
| BD-034.1 | forl-store-1-c4qe | 505 `mid_log_corruption` (exit 8, restore from a verified backup, never truncated), 502 `Reanchor` and 506 match §60.9. The child has no plan card of its own; its parent BD-034's quote is current. |
| BD-036.1 | forl-beadimp-1-wqm1 | The importer exits already follow §69.7 (2/5/6/8, no `FORL-REF` code; G02-Q2). The br-only edges survive re-import, as §72.2 says. |
| BD-036.3 | forl-beadimp-3-lfcf | It raises no `FORL-REF` code (§69.7) and hands `gate_run_scope_mismatch` to forl-vv's 601. It is consistent with the §72.2 rule 6 scoped records keyed by scope digest. |

## Requests applied (logs/P2_requests.md, marked `APPLIED T1_substrate_vv_exits_1`)

- lead, BD-032: the post-E18 quote and fix-route acceptance item.
- lead, "any bead whose verbatim plan acceptance changed in P1":
  - BD-021, BD-023, BD-026, BD-028, BD-029, BD-032, BD-037, BD-038, BD-041 and BD-375 were refreshed.
  - The exit quotes of BD-280, BD-104, BD-213, BD-242, BD-259 and BD-274 were refreshed in the phase epics.
  - All 22 plan beads of the slice now check equal.
- T6_market_plan_commercial_1, BD-032: the BD-133.2 `factors.toml` consumer.
- T1_substrate_vv_exits_2, BD-032: the BD-086 consumer (parser framework and 902).
- T2_data_public_1, BD-035: §49.7 `parts` and the three 902 decode refusals, with the two-part WK0-05 and duplicate
  WK0-09 fixtures.
- T2_data_public_1, BD-038: the per-part and union re-hash, the appended 00b link row and the duplicate-row 902.
- T4_physics_1, BD-029: the `UnitId`/`UnitCardId`/`Rung` Guidance.
- T1_substrate_vv_exits_3 rows:
  - PHASE-M0 (BD-077);
  - PHASE-M1 (79 blocking, 2 observed);
  - PHASE-M2 (32/12, BD-374);
  - PHASE-M5 (title, quote, resolved note, M6 children);
  - PHASE-M6 (BD-275);
  - the eight phase epics (`wip` rows and the exit-code Guidance);
  - BD-026 (the KILL-VV-COST Guidance).

## Requests appended for beads outside the slice

- BD-092 (forl-liclint-45jd, T1_substrate_vv_exits_2): name the command `xtask check-licence`, as §57.7 and §63.2 and
  beads BD-044 and BD-290 do, in place of "`xtask lint licence` (name per implementation)".

## Plan errors and gaps (quoted)

- **Spine FE-41.** It reads "a gate result is a `GateRunRef { gate, predicate digest, scope, configuration digest,
  version, validity window }`". That omits the arm and input receipts that §66.1's sketch and §72.2 rule 3 carry:
  "gate, predicate digest, arm, scope and configuration digest, input receipts, window, revision". PLAN-FORL follows
  §66.1, its home.
- **BD-274's acceptance.** It does not name the M6 split, yet §72.5 counts M6's three epics among those "split at the
  preceding exit". BD-259's acceptance states the in-place amendment for M4 ("Amends the stage-2 M4 split in place …
  never delete or recreate one"); BD-274's has no such sentence. PHASE-M5 states the M6 split from §72.5 and §72.2
  rule 7.
- **Exit scripts.** The plan names no exit-script filenames. The `bd_nnn_*_exit.sh` and `wp_*` names come from the
  exit beads and WP epics, and PLAN-FORL now cites them as bead-level names.

## Questions for the lead

1. **`RefusalRow` field names against G02-10.**
   - G02-10 reads "`owner` holds the §60.9 owner set (non-empty, ordered); `Subcase.owner: Option<CrateName>`".
   - The current §60.9 (erratum S1 E7 merged with S2 5) reads "`owner: CrateName` // the registry owner: the first
     crate in the Owner cell; `raised_by: OwnerSet` // the Owner cell: non-empty, ordered, owner first …" and
     "`Subcase { key: SubcaseKey, raised_by: Option<OwnerSet>, … }`".
   - BD-031 and PLAN-FORL follow the plan text. The ruling's substance (the ordered set, owner first) is carried by
     `raised_by`.
   - Please confirm that the plan's field names supersede the ruling's wording.
2. **A relayed 902 under §69.7.**
   - §69.7 says the `xtask archive` verifier "raises the registered 505, 506 and 601 subcases".
   - At T2's request, BD-038 now relays the 902 `registry_load_rejected` that BD-035's decode raises for a duplicate
     WK0 # row.
   - Please confirm that a relayed 902 is within §69.7's exception, rather than a plain exit 5 with no `FORL-REF`
     code.
3. **The raise site for the `archive_snapshots.toml` row rules.**
   - §60.9 gives 902 `registry_load_rejected` the Owner cell "forl-registry (relayed by the loader)".
   - The §49.7 sketch places `ArchiveSnapshot` in "forl-src, xtask archive", and BD-032 lists `archive_snapshots` row
     parsers among those BD-034 calls.
   - If `forl-src` (BD-035) checks the one-row-per-WK0-# rules, it must be in that subcase's `raised_by`, or BD-031's
     INV-OWN-07 lint fails. BD-035 carries this as an open question, with Guidance to route the rules through
     forl-registry.
