# P2 polish log: T1_substrate_vv_exits_3 (V&V beads, exit WPs, phase exits WK0–M6, M4 records)

Round P2, slice T1_substrate_vv_exits_3: 40 beads reviewed, 26 changed, 14 unchanged.

**How the writes were made.**
- Every description write used `br update <id> --description-file desc_P2/<ref>.md --if-unchanged <updated_at>`.
- Where the checklist changed, the write also passed `--acceptance-criteria`. For task beads that text came from
  `extract_ac.py`. For WP epics with a non-empty acceptance field, it was the `## Success Criteria` body.
- Before each write, the live description was compared with the snapshot the edit was based on. There were no
  conflicts.
- BD-242, BD-288 and BD-211 were written a second time, each against the `updated_at` of its first write:
  - BD-242 applied a request row;
  - BD-288 restored a verbatim inventory cell;
  - BD-211 added refusal tests.

**Files and helpers.**
- New descriptions are in `planning/beads_conversion/desc_P2/<ref>.md`.
- The private helpers are in the session scratchpad, all named `T1_substrate_vv_exits_3_*`:
  - `_dump`, `_dumpall`: dumps.
  - `_inv`, `_invdesc`, `_kids`, `_gidx`, `_rows`: the inventory against the live graph, split children, and the
    gate-index and kill-index rows.
  - `_acc`, `_acc72`: the quote against `plan_tool.py card` and the §72.7 cell.
  - `_common`: shared blocks.
  - `_e280` … `_e288`, `_ewp`, `_evv`: editors.
  - `_apply`: the optimistic write.

**Final checks.**
- `check_br.py --ids <40 refs>`: `errors: 0`, `descriptions: checked 32, failing 0`. The 8 WP epics are not D-checked;
  their seven required headings were verified separately against the live text.
- `br dep cycles --json`: `count: 0`.
- `bv --robot-insights`: 0 cycles; the only orphans are epics. `bv --robot-suggest` returned no suggestions for the
  slice.

## Theme: every exit's §70.17 inventory checked against the live producer beads

1. **Inventories regenerated verbatim.** Each exit's inventory table was replaced with the generated §70.17 table from
   `plan_tool.py sec 70.17`, so each permitted verdict is quoted exactly. Each exit's phase gate-index and kill-index
   rows were also inserted or asserted verbatim.

   | Exit | Rows | Blocking | Observed |
   |---|---|---|---|
   | WK0 (BD-280) | 12 | 12 | 0 |
   | M0 (BD-104) | 34 | 33 | 1 |
   | M1 (BD-213) | 81 | 79 | 2 |
   | M2 (BD-242) | 32 | 20 | 12 |
   | M3 (BD-259) | 17 | 12 | 5 |
   | M4 (BD-268) | 20 | 14 | 6 |
   | M5 (BD-274) | 14 | 9 | 5 |
   | M6 (BD-288) | 10 | 9 | 1 |

   - The P1 errata rows are now in: BD-036 and BD-043 (M0), BD-138 (M1), BD-374 (M2), BD-275 (M6). So is BD-274's
     renamed cell.
   - G-XT gate-index rows now read "observed (ADR-029; Pass needed only for the track's own claim)" at M1–M5.
2. **Live edges against the inventory.**
   - Every non-observed row had a direct blocking edge already.
   - Every observed row has a `related` edge. The one exception was BD-242 → BD-374, which is now added.
   - BD-242 → BD-232 stays a listed `related` exception with no inventory row (ruling S4 G11-I9).
   - The KILL-M2-OVERLAY decision is read through BD-235.
3. **Children of split epics.** The children of a split epic carry `parent-child` edges to the epic, and the epic
   does not block on them. An exit's edge to the epic therefore did not wait for the last child, which carries the
   epic's acceptance and labels under §72.2 rule 7. P2 added 14 direct blocking edges from exits to last children:
   - BD-259: BD-245.3, BD-248.3, BD-251.3, BD-252.2, BD-253.2, BD-249.4 (deferred with its conditional epic BD-249).
   - BD-268: BD-263.3, BD-264.4, BD-267.4.
   - BD-274: BD-269.5, BD-270.5.
   - BD-288: BD-275.4, BD-276.4, BD-277.3.

   Each child chain is linear, so the last child covers its siblings. The task splits (BD-036, BD-139, BD-299, BD-325,
   BD-326, BD-330, BD-334, BD-347, …) already block their parents. BD-271.1–.3 are deferred children of an observed
   epic and correctly have no edge from BD-274. A recheck on a fresh dump found 0 uncovered producers.
4. **Kill rows match their deciders.**
   - KILL-M5-SCALE is decided by BD-335 and recorded by BD-274. BD-274's title, H1, acceptance item and quote follow
     the renamed §70.17 row.
   - KILL-VV-COST reads "NotFired or Pending at WK0" in BD-280. A Fired WK0 record is refused as not a permitted WK0
     record.
   - KILL-M0-1's §67.2 row, with its OC clause, is in BD-104.
   - BD-213 records the observed deciders BD-349 (KILL-RET-MAP) and BD-360 (G-XT-03). It reads the carried KILL-M0-1
     from the closed M0 record.
   - BD-242's KILL-WAR-P and KILL-MKT-02 trigger quotes were refreshed (request row).
5. **Scoped, conditional and composite arms.** BD-213 states the composites:
   - G-REG-06 passes only when `:edge-tuples` (BD-139) and `:transaction` (BD-138) both pass;
   - G-HSE-03 passes only when `:fixture` (BD-306) and `:in-season` (BD-373) both pass.

   BD-104 lists BD-296's arms (b)–(i), including (i) "Affirmative use grants (FE-37; EDR CD-03)". BD-249's conditional
   row reads Pass, or NotTriggered with the trigger evidence.
6. **One exit contract.** All eight exits (and, in summary, all eight exit WPs) carry the same block:
   - **Inventory check.**
     - The list is regenerated from `br` and diffed with the §70.17 table.
     - A last-child edge is attributed to its parent.
     - Observed rows have `related` edges only.
     - A mismatch keeps the exit open with exit 3.
   - **Index rows** are copied from producers and deciders, never recomputed.
   - **Five readouts at every exit:**
     - the watch list (BD-019);
     - WIP per kind, with the current §72.3 `wip` fields;
     - the owner-ruling rendering (§70.2 rule 7);
     - the P-23 review (§70.15);
     - the BD-024 isolated-build receipt.
   - **Shared exit codes:** 0 closed; 3 open, with the record still written; 2 on 919; 5 on 506 or 902; 8 on 505 or
     601. The old "exit 9" in BD-268, BD-274 and BD-288 is replaced.
   - **Tests.** Fourteen shared unit tests (`inventory_equals_live_graph`, `split_child_edge_attributed_to_parent`,
     `observed_row_blocking_edge_rejected`, …), plus e2e steps and log lines.
   - **Features.** Tests run with per-phase forl-vv features (`--features vv-m0` … `vv-m6`). BD-280 keeps
     `cargo test -p xtask --test bd_280`.
7. **Exit scripts match the phase epics.** The scripts are `scripts/e2e/bd_<n>_<phase>_exit.sh` for all eight exits,
   and the wrappers are `wp_m2_05_m2_exit.sh`, `wp_m4_05_m4_exit.sh` (renamed from `wp_m4_05_exit.sh`),
   `wp_m5_03_m5_exit.sh` and `wp_m6_02_m6_exit.sh`. A scan of all 605 beads found no other inconsistent exit-script
   name.
8. **Splits at the preceding exit (§71.2 rule 5).**
   - BD-242 (M3 epics), BD-259 (M4), BD-268 (M5) and BD-274 (M6) amend the stage-2 children of record in place. They
     re-scope a child, add one at the next free k, or hold one, and never delete or recreate a child. The last child
     keeps each epic's acceptance.
   - BD-274's M6 split duty is new text, with tests `m6_split_amended_in_place_no_duplicates` and
     `m6_child_on_withheld_claim_held`.

## Beads changed

| Ref | br id | Change | Class |
|---|---|---|---|
| BD-242 | forl-m2exit-m7mv | Inventory regenerated (32 rows; BD-374 observed). `related` edge to BD-374 added. Verbatim M2 shared, pilot and public gate and kill rows. PD §64.6 7/7 quote. M3 split amended in place (11 epics). Exit contract, tests, `vv-m2`, exit 3. KILL-WAR-P and KILL-MKT-02 triggers refreshed (request row). Quote refreshed | structural |
| BD-259 | forl-m3exit-2smt | Six last-child blocking edges. Inventory and gate index regenerated. M4 split amended in place. Exit contract, `last_child_edges_cover_split_epics`, `vv-m3`, exit 3. Lead notes resolved. Quote refreshed | structural |
| BD-268 | forl-m4exit-hqae | Three last-child blocking edges. Gate index regenerated (G-XT observed). M5 split amended in place (BD-269.1–.5, BD-270.1–.5, BD-271.1–.3). Exit contract, tests, `vv-m4`, exit 9 → 3 | structural |
| BD-274 | forl-m5exit-hrww | Title, H1 and acceptance follow the §70.17 row ("recording the KILL-M5-SCALE decision (decided by BD-335)"). Two last-child edges. G-XT-05 and G-XT-12 observed. M6 split duty added. Exit contract, tests, `vv-m5`, exit 9 → 3 | structural |
| BD-288 | forl-m6exit-d6la | Inventory regenerated (BD-275 row, BD-274 cell). Three last-child edges. KILL-M5-SCALE read from BD-335. Exit contract, readouts, tests, e2e and logs, `vv-m6`, exit 9 → 3. BD-275 erratum marked applied | structural |
| BD-280 | forl-wk0exit-iek | KILL-VV-COST index row and §67.2 text; a Fired WK0 record keeps WK0 open. `SourceGone` with mirror bytes versus a lost corpus, per part (request row). Rule 10 quote fixed. WK0 gate rows verbatim. Exit contract and new tests | substantive |
| BD-104 | forl-m0exit-rgx8 | Inventory regenerated (34 rows: BD-043 S, BD-036 P). Class counts P 22, S 8, R 2, E 1, O 1. BD-296 arms (b)–(i). M0 gate rows and 5 kill rows. KILL-M0-1 OC clause; the old OC question resolved. Exit contract, `vv-m0`, exit 3 | substantive |
| BD-213 | forl-m1exit-zwav | Inventory regenerated (81 rows, BD-138). Gate and kill index regenerated. Composite G-REG-06 and G-HSE-03 arms. Observed kill deciders. Carried kills; KILL-VV-COST from M1 as Guidance. Exit contract, tests, `vv-m1`, exit 3 | substantive |
| WP-WK0-03 | forl-wp-wk0-03-d6h | Exit contract summary. KILL-VV-COST "NotFired or Pending at WK0; binds from M1". Current `wip` fields | substantive |
| WP-M0-11 | forl-wp-m0-11-c6e | 31 → 33 blocking producers; BD-036 and BD-043 named. Exit contract. `vv-m0`. Current `wip` fields | substantive |
| WP-M1-14 | forl-wp-m1-14-zz7 | 78 → 79 blocking. Composite arms criterion. Exit contract. `vv-m1`. Exit 3. Current `wip` fields | substantive |
| WP-M2-05 | forl-wp-m2-05-cfy | 11 → 12 observed (BD-374). 31 → 32 rows. The M3 split criterion now covers all eleven M3 epics, amended in place. Exit contract. Exit 3. Current `wip` fields | substantive |
| WP-M3-04 | forl-wp-m3-04-5ke | The M4 split criterion now amends in place and names the children of record. Last-child edges. Exit contract. Exit 3. Current `wip` fields | substantive |
| WP-M4-05 | forl-wp-m4-05-999 | Wrapper renamed `wp_m4_05_m4_exit.sh`. Edge-coverage criterion. M5 split amended in place. Exit contract. Exit 3 | substantive |
| WP-M5-03 | forl-wp-m5-03-x61 | "Recording the KILL-M5-SCALE decision". Last-child edges. M6 split (BD-275.1–.4, BD-276.1–.4, BD-277.1–.3). Exit contract | substantive |
| WP-M6-02 | forl-wp-m6-02-yiz | BD-275 in the order of work. 9 → 10 inventory producers. Last-child edges. Exit contract | substantive |
| BD-298 | forl-pdm1-sxx2 | Quote, acceptance item and body follow the post-P1 cell: "BD-334 (BD-334.3) produces PD-07 after the FOIL-1 slice, and BD-268 records the 8/8 matrix" | substantive |
| BD-326 | forl-vvm1-j36o | Quote and acceptance item carry the held-out genesis definition (P1 S2 G05-Q11 erratum); the open question resolved | substantive |
| BD-211 | forl-bet15-7ly4 | §67.2 KILL-VV-MUTANT trigger quoted verbatim. Both 715 subcases separated: `study_parameter_undeclared` for a missing per-family bound (§67.2 row, §60.9) and `operating_characteristic_undeclared` for a missing OC (§66.1). Three refusal tests, an e2e step, the `refusal` log profile and a failure-mode line | substantive |
| BD-212 | forl-kvc-we7m | §67.2 KILL-VV-CEREMONY trigger verbatim (`CapHit` receipts at the declared cadence; an undeclared cadence reads Pending). The "hit" question resolved. `undeclared_cadence_pending` test | substantive |
| BD-326.4 | forl-wp-m1-13-b5v.7 | Parent acceptance quote carries the held-out genesis definition; the open question marked resolved | marginal |
| BD-334 | forl-m4records-4lf7 | PD-07 inconsistency note marked resolved by the BD-298 erratum | marginal |
| BD-334.3 | forl-m4records-3-jpel | The same resolution note | marginal |
| BD-299.1 | forl-wp-m1-13-b5v.1 | Test `g_ret_04_oc_undeclared_715` renamed to the canonical key `g_ret_04_operating_characteristic_undeclared_715` | marginal |
| BD-299.2 | forl-wp-m1-13-b5v.2 | The same rename (`g_ret_05_…`) | marginal |
| BD-299.3 | forl-wp-m1-13-b5v.3 | The same rename (`g_ret_08_…`) | marginal |

Totals: 5 structural, 15 substantive, 6 marginal.

## Beads reviewed and left unchanged

| Ref | br id | Reason |
|---|---|---|
| BD-208 | forl-conf-3iew | Quote equals the card. No stale key, `wip` field or exit-code text. Tests and logging already complete |
| BD-209 | forl-rgx-ya4e | Quote equals the card. RGX-02(a) measured, not blocking, as the M1 row says |
| BD-210 | forl-c1mat-tzrp | Quote equals the card. G-VV-RG5-01 host scope matches the M1 gate index |
| BD-299 | forl-retm1-fs1t | Quote equals the card. Its children carry the gates; the exit edge reaches BD-299.1–.3 through BD-299 |
| BD-308 | forl-secrec-iafj | Quote equals the §72.7 cell; it differs from the card only by the "Produces G-SEC-01 (§66.9 predicate)." suffix |
| BD-311 | forl-rtm1-o6hu | Quote equals the card. G-RT-01 M1 arm matches the gate index |
| BD-326.1 | forl-wp-m1-13-b5v.4 | Child of BD-326; RG0 records unaffected by the held-out genesis change |
| BD-326.2 | forl-wp-m1-13-b5v.5 | Child of BD-326; RG1/RG2 records unaffected |
| BD-326.3 | forl-wp-m1-13-b5v.6 | Child of BD-326; RG3/RG4 records unaffected |
| BD-326.5 | forl-wp-m1-13-b5v.8 | Child of BD-326; RGX records unaffected |
| BD-326.6 | forl-wp-m1-13-b5v.9 | Child of BD-326; RGR records unaffected |
| BD-334.1 | forl-m4records-1-5qfd | Quote equals the card; the M4 integrity arms match the gate index |
| BD-334.2 | forl-m4records-2-k61o | Quote equals the card; the M4 workforce and HSE arms match the gate index |
| BD-349 | forl-retmap-enom | Quote equals the card. It is an observed KILL-RET-MAP decider with a `related` edge from BD-213, as the inventory says |


## Request rows

- **Applied.** Two rows in `logs/P2_requests.md` were marked "APPLIED T1_substrate_vv_exits_3":
  - BD-280: per-part `SourceGone` with mirror bytes versus a lost corpus;
  - BD-242: the KILL-WAR-P trigger.
- **Appended.** Seven rows for outside beads:
  - PHASE-M0: 32 → 34 producers.
  - PHASE-M1: 80 → 81.
  - PHASE-M2: 31 → 32 rows, with 12 observed including BD-374.
  - PHASE-M5: BD-274's title and acceptance quote, the KILL-M5-SCALE item resolved, the M6 children named.
  - PHASE-M6: 9 → 10, with BD-275.
  - All eight PHASE epics: the current §72.3 `wip` fields, plus Guidance on exit code 3.
  - BD-026: Guidance on copying KILL-VV-COST from M1.

## Plan errors found (quoted; not fixed)

1. **KILL-VV-COST has no recording exit from M1.** The §70.17 kill index has one row: "KILL-VV-COST | WK0 (measured;
   binds M1+ per §67.2) | BD-026 | NotFired or Pending at WK0; Fired, NotFired or Pending from M1". The closing note
   says "its decision record reads NotFired or Pending at WK0, and Fired, NotFired or Pending from M1". No M1–M6
   inventory carries BD-026, so no exit records the decision once the kill can fire.
2. **BD-274's acceptance cell does not name the M6 split.** §71.2 rule 5: "M3–M6 WPs hold epic beads. Each is split
   into beads of one week or less at the preceding phase's exit … before any of its work is claimed". §72.5 counts M6's
   epics among those split at the preceding exit. But BD-274's acceptance ("Records BET-19's M5 readout (BD-266) and
   carries its disposition into M6. …") does not mention the split. BD-274 states the duty from §71.2 rule 5 and
   PHASE-M6.

## Questions for the lead

1. **KILL-VV-COST from M1** (plan error 1). Which exit records the decision? BD-213 copies BD-026's latest record as
   information only, without a blocking edge. Should BD-026 become an observed or blocking row from M1, or should the
   kill index gain an M1+ row?
2. **Amend-in-place split reading.** P1 ruling S5 G12-Q6 (the M4 split at BD-259) was extended by analogy to:
   - BD-242 (M3 epics);
   - BD-268 (M5 epics: BD-269.1–.5, BD-270.1–.5, BD-271.1–.3);
   - BD-274 (M6 epics: BD-275.1–.4, BD-276.1–.4, BD-277.1–.3).

   The children of record are re-scoped, added at the next free k, or held, and never deleted or recreated. Confirm
   this reading.
3. **Shared exit-script code map.** Confirm it, so the PHASE epics can adopt it (request row): 0 closed; 3 open or
   inventory mismatch, with the record still written; 2 on 919; 5 on 506 or 902; 8 on 505 or 601; 9 not used.
   - The plan names no code for "exit stays open". §60.9's table reads "3 | domain-law refusal" and "9 |
     indeterminate".
   - BD-280 already used 3, read as the phase law refusing to close the exit. BD-268, BD-274 and BD-288 used "exits 9";
     P2 aligned them on 3, because an open exit is a determinate, recorded outcome.
   - 3 is shared with StudyLaw and Law refusals (for example 715). The exit record and the `refusal` log tell them
     apart by refusal code.
4. **Direct last-child edges.** P2 added 14 edges from exits to the last children of split epics, because epics do not
   block on their children in br. Should BD-036's importer emit these edges, so a re-import does not drop them?
   (Guidance, not a plan requirement: the §72.7 dependency column lists only the epics.)
5. **BD-211's 715 subcases (resolved reading; confirm).** Ruling S2 G05-Q13 says "else 715" without naming a key.
   BD-211 now uses `study_parameter_undeclared` for a missing per-family bound (the §67.2 row; §60.9 "a preregistration
   value the plan leaves open") and `operating_characteristic_undeclared` for a missing OC (§66.1). §69.7 lists
   KILL-VV-MUTANT among the users of both keys.
