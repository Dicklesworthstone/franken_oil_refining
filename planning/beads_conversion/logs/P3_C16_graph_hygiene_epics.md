# P3 · C16_graph_hygiene_epics (program, phase and exit epics; whole-graph hygiene)

Slice: the 36 refs in `slices_p3.json` → `C16_graph_hygiene_epics` (PLAN-FORL, the ten phase epics, nine WP epics,
BD-094–BD-097, the nine exit beads, BD-334 and BD-334.1–.3), plus graph hygiene for the whole graph.

The new descriptions are in `planning/beads_conversion/desc_P3/<ref>.md`. Every write used `br update --if-unchanged`,
and each was applied only after checking that the live description still equalled the snapshot it was built from.
Two blocking edges were added with `br dep add`; `br dep cycles --json` is empty after them.

Private helpers (scratchpad, named `c16_`): `c16_dump.py`, `c16_bv.py`, `c16_graph.py`, `c16_facts.py`,
`c16_slack.py`, `c16_plansec.py`, `c16_verb.py`, `c16_inv.py`, `c16_build.py`, `c16_apply.py`, `c16_refresh.py`,
`c16_requests.py`.

Method:
- Every "verbatim" quote in the slice was compared against the current plan:
  - the §70.1 rows;
  - the §70.3–§70.11 exit-gate and kill cells;
  - the §72.7 acceptance cells;
  - the §70.17 inventories;
  - §72.2, §72.5 and spine §9.
- Every graph fact in the slice was recomputed from `br` and from `beads_export.json`: counts, chains, roots,
  cross-phase inputs, exit edges and split children.
- Rulings were grepped for each ref first: `P2R_rulings_R1–R3`, `P2R_errata_*`, `P1_lead_decisions.md` and
  `P3_requests.md`.
- Concurrency: the other P3 slices created 20 children while this pass ran (BD-043.1–.3, BD-117.3, BD-138.1–.3,
  BD-158.1–.4, BD-159.3, BD-176.4, BD-223.1–.2, BD-307.1, BD-326.7, BD-377.1–.3). A second pass, `c16_refresh.py`,
  re-derived the affected counts, chains and roots in PLAN-FORL, PHASE-M0, PHASE-M1 and PHASE-M2. Any later split
  will make these snapshot figures stale again (see Questions).

## Beads changed

| Ref | br id | Change | Class |
|---|---|---|---|
| PLAN-FORL | forl-program-11g | Issue counts are now 186 children and 626 issues (snapshot, with a pointer to `check_br.py` for the live figure). Further changes: <br>• §72.5 edges 1236 → 1256. <br>• The longest chain is now the 54-bead P2R chain, through BD-054 → BD-056 → BD-376 → BD-105. <br>• The chain to BD-213 is 33 beads. <br>• New "live chain in `br`" bullet: 94 issues, 51 to BD-213. <br>• BD-062 fan-out 15 → 16. <br>• FE-01 now uses the τ_ret wording (P2R R2-21). <br>• FE-41 now has the full `GateRunRef` list and its three new sentences (P2R R1-1). <br>• §72.2 rule 7 now has the amended last-child, consumer and importer text. <br>• The "Bead-level edges held in `br` only" paragraph is replaced by the current plan text (P1, P2 and P2R groups, row-order group, stage-2 group, child-source examples). <br>• New paragraph on the `br`-only conditionals: BD-249.1–.4 `measured-miss`, BD-271.1–.3 `owner-ruling`, and BD-302.1 `lever-promotion` (P2R R2-28); 24 conditional-labelled issues in all. <br>• E2E step 3 now names the seven `br` trigger labels. <br>• The stale FE-41 provenance note is resolved. | substantive |
| PHASE-WK0 | forl-phase-wk0-31g | The program chain is 54 beads, not 52. The 12-issue live chain is named. The day-one ready set in `br` is 19 issues (BD-008.1/.2). The duplicated `archive` log row is merged; both rows had the same fields. | substantive |
| PHASE-M0 | forl-phase-m0-cj3 | Program-chain segment: BD-052 → BD-054 → BD-056 → BD-376, leaving to BD-105 (it was BD-109). The in-phase chain is 14, not 13, with its new path. The live chain is 21. There are 6 live roots (BD-294 → BD-086 is a held edge). The cross-phase figure "21 beads" becomes 38 beads from 25 distinct WK0 producers. Split children were added to the WP table (M0-02, -04, -05, -06, -10) and the header (27; BD-312.1..4). | substantive |
| PHASE-M1 | forl-phase-m1-32p | The chain now enters from BD-376 → BD-105 (it was BD-054 → BD-109). The chain to BD-213 is 33 beads, not 31. The BD-109/BD-105 tie is noted. The live in-phase chain is 31 issues, replacing the stale "equal-length 20-bead" note. The chain from the program root to BD-213 is 51 issues in `br`. There are 12 live roots. The cross-phase figure "43" becomes 64 beads from 46 producers. Split children were added to 15 WP rows and the header (72). The §70.5 kills quote was missing the plan's KILL-SP-TRACT clause, which is now added. | substantive |
| PHASE-M2 | forl-phase-m2-mx8 | The live chain is 8, through BD-330.1–.4. Live roots: BD-223 is replaced by BD-223.1, plus BD-302.1. The cross-phase figure "42" becomes 23 beads from 45 producers. WP children added: BD-302.1, BD-223.1–.2, BD-330.1–.4. The BD-242 acceptance quote now matches the current §72.7 cell (in-place M3 split, P2R errata). | substantive |
| PHASE-M2-PILOT | forl-phase-m2-pilot-7sq | Cross-phase inputs 13 → 14 (BD-213). Priority P0 → P1. | marginal |
| PHASE-M2-PUBLIC | forl-phase-m2-public-pgc | BD-297 was added to the Hindcast and Board chain inputs, and cross-phase inputs go from 16 to 17. The BD-242 acceptance quote was refreshed. Priority P0 → P1. | substantive |
| PHASE-M3 | forl-phase-m3-g7n | The live chain is 12. Live roots are now named. BD-355 and BD-356 were added to "Not upstream of BD-259", with the §72.5 sentence quoted. BD-259 has 18 blocking edges in `br`: 12 rows plus 6 last children. Priority P0 → P1. | substantive |
| PHASE-M4 | forl-phase-m4-xph | The live chain is 12, and live roots are now named. BD-268 has 17 blocking edges in `br`: 14 plus 3 last children. WP children added: BD-347.1–.2 and BD-334.1–.3. The BD-268 acceptance quote now matches the current cell. Priority P0 → P1. | substantive |
| PHASE-M5 | forl-phase-m5-erk | The live chain is 7, and live roots are now named. BD-274 has 11 blocking edges in `br`: 9 plus 2. The BD-274 acceptance quote now matches the current cell (in-place M6 split). Priority P0 → P1. | substantive |
| PHASE-M6 | forl-phase-m6-5jr | "Last 5 of the 52" becomes "of the 54". The live chain is 11, and live roots are now named. BD-288 has 12 blocking edges in `br`: 9 plus 3. Priority P0 → P1. | substantive |
| WP-WK0-03 | forl-wp-wk0-03-d6h | The chain is 54 beads, not 52. The BD-280 acceptance quote now matches the current cell (KILL-VV-COST at WK0; `SourceGone` with and without mirror bytes). | substantive |
| WP-M1-14 | forl-wp-m1-14-zz7 | The BD-213 acceptance quote now matches the current cell: G-REG-06 and G-HSE-03 read Pass only when both scoped arms pass. The §70.5 kills row gains the KILL-SP-TRACT clause. | substantive |
| WP-M2-05 | forl-wp-m2-05-cfy | The BD-242 acceptance quote now matches the current cell: G-M2P-PROG is produced by BD-232, and the M3 split is in place. | substantive |
| WP-M3-04 | forl-wp-m3-04-5ke | The §70.8 kills quote now matches the current plan: "keep the admitted M1 backend: Clarabel only if OPEN-OWN-17 admitted it …". | substantive |
| WP-M6-02 | forl-wp-m6-02-yiz | The chain is 54 beads, not 52. The §70.11 kills quote is now "L3 and external simulators as offline oracles only (§67.2)". | substantive |
| BD-213 | forl-m1exit-zwav | The §70.5 kills row gains the KILL-SP-TRACT clause. This bead decides that kill. | substantive |
| BD-242 | forl-m2exit-m7mv | The verbatim plan acceptance is refreshed, adding the in-place M3 split. The AC already carried it. | substantive |
| BD-259 | forl-m3exit-2smt | The §70.1 M3 row quote and the §70.8 kills quote are refreshed ("keep the admitted M1 backend …"). | substantive |
| BD-268 | forl-m4exit-hqae | The verbatim plan acceptance is refreshed, adding the in-place M5 split. The AC already carried it. | substantive |
| BD-274 | forl-m5exit-hrww | The verbatim plan acceptance is refreshed, adding the in-place M6 split and the children of record. The AC already carried it. | substantive |
| BD-288 | forl-m6exit-d6la | The §70.11 kills row is refreshed ("L3 and external simulators as offline oracles only (§67.2)"). | substantive |
| BD-334.1 | forl-m4records-1-5qfd | P3 request (lead, P2R R2 erratum 29; ruling R2-23). The G-INTEG-02 law now matches the corrected §16.4: <br>• the base law has no Pr factor; <br>• Panchal 1999 uses Re^{−0.66}·Pr^{−0.33} at T_film; <br>• Polley 2002 uses T_w with γ·Re^{0.8} removal; <br>• the RR6 discrepancy is kept as [U]. <br>ORC-38 now runs on the card's declared `FoulingForm`, and a card without one is refused 902 at load. The AC field and description are updated, and the test `ginteg02_fouling_form_in_digest` is added. | substantive |

Structural changes:
- Two edges were added. BD-169 (`forl-g-gym03-u82k`, slice C08) → BD-162 (`forl-reqs-l5wv`, C07), and BD-373
  (`forl-hsepolicy-p3f2`, C02) → BD-162. Both are noted in `P3_requests.md`, with requests that the owners name BD-162
  under Inputs.
- BD-162 is in the Requirements group ("Requirements are never priced (P-07)"). Its Outputs section names both beads
  as consumers through the 704 refusal, but it had no dependent in `br`, so no gate or exit reached it. It now sits
  under BD-185, BD-187 and BD-213.
- Neither edge can form a cycle (BD-162 depends only on BD-159), and neither changes the ready set.
- Six phase-epic priorities went from P0 to P1, under the same rule the import used for WP epics (an epic's priority
  is the minimum of its children's): M2-PILOT (WP-M2-03 is P1), M2-PUBLIC (WP-M2-04 P1), M3 (minimum WP P1), M4 (P1),
  M5 (P1) and M6 (P1).
- PLAN-FORL, PHASE-WK0, PHASE-M0, PHASE-M1 and PHASE-M2 stay P0.

## Beads reviewed and left unchanged

| Ref | br id | Reason |
|---|---|---|
| BD-094, BD-095, BD-096, BD-097 | forl-sp03-qqsa, forl-spfspd-82hl, forl-spclar-trph, forl-spadr-ssea | The plan acceptance quotes are verbatim (0 sentences missing), the deps equal §72.7, and no P2R ruling or erratum touches them. BD-095 stays deferred (`conditional:SP-03-below-30`). The BET-02, BET-06 and KILL-SP-TRACT texts match §3, §67.2 and §70.4. |
| BD-104 | forl-m0exit-rgx8 | The quote matches the plan cell, including "Decides KILL-M0-1 (§67.2 trigger)". It has 33 blocking edges and a `related` edge to BD-077, matching §70.17. P2R R1 rulings 9, 12, 48 and 49 are already applied. |
| BD-280 | forl-wk0exit-iek | The quote matches the current cell, and it has 12 blocking edges. |
| BD-334, BD-334.2, BD-334.3 | forl-m4records-4lf7, forl-m4records-2-k61o, forl-m4records-3-jpel | The plan acceptance is verbatim and P2R R1-51 is applied. The task split follows the convention: the parent blocks on its children, and the children are parent-child to WP-M4-05. The plan priority P2 is kept. |
| WP-M0-09 | forl-wp-m0-09-zpe | The order of work, BD-249.1–.4 → BD-097, the spike catalogue, BET-02/06 and the e2e code map all match the plan. |
| WP-M0-11 | forl-wp-m0-11-c6e | It has 33 producers by theme, and the §70.4 gates and kills match the current cells. The exit contract and code map match P2R-R1 question 3. |
| WP-M4-05, WP-M5-03 | forl-wp-m4-05-999, forl-wp-m5-03-x61 | Both are summaries, not verbatim quotes. The counts, inventories and code map are correct. |

Verified true and not edited:
- **Exits:** every exit's `related` edges equal its §70.17 observed rows, and BD-242's extra BD-232 edge is the
  listed exception. In every exit bead, the stated blocking count matches the live count.
- **Inventories:** the phase-epic inventory summaries match the §70.17 rows.
- **PLAN-FORL** matches the plan for §70.1, §70.2, §66.1, §67.1, §72.3, §60.7, §44.4, the crate map and the 10-row
  M6 inventory.

## Whole-graph hygiene

**Orphans (no blockers).** `bv --robot-insights` lists 19 orphans. They are exactly the §72.6 day-one roots, with
BD-008.1 and BD-008.2 in place of BD-008. These are true roots: §49.7 and §72.6 say the captures wait on no decision.

**Sinks (no dependents)**, decided one by one:

| Bead | Disposition |
|---|---|
| BD-162 | Missing consumer edges. Added: BD-169 → BD-162 and BD-373 → BD-162. |
| BD-053 | Possibly missing a consumer. Its Outputs section names BD-098, BD-100 and production packs (BD-248). WP-M0-04 calls it "a P2 leaf". Filed as a request (BD-248.2 → BD-053, owner decides) and a lead question. |
| BD-143 | Possibly missing a consumer. Its Outputs section names BD-192 and BD-260 ("replaces the diagnostic … on the same slots"). Filed as requests: BD-260.2 → BD-143 and BD-192 → BD-143, owners decide. |
| BD-041 | True leaf. It is the weekly toolchain monitor, and its consumers use it by function. |
| BD-077, BD-235, BD-272, BD-287, BD-332, BD-349, BD-351, BD-358–BD-369, BD-371 | True leaves. Each is observed by its exit through a `related` edge, and §70.17 says observed rows never block. |
| BD-254.2, BD-255.2, BD-256, BD-258.2 | True leaves. These are optional M3 beads; §72.5 says they are "not exit prerequisites". |
| BD-302.1 | True leaf. It is conditional (`lever-promotion`) and deferred. |
| BD-352 | True leaf. The PHASE-M0 epic closure covers it, and it has consumers by function only. |
| BD-288 | The program end. |

**Articulation points.** `bv` lists BD-008, BD-241, BD-289, BD-052, BD-265, BD-281, BD-077, BD-159, BD-375, BD-073 and
BD-045. All of them are undirected cut-vertices created by single-neighbour leaves or children; for example BD-008
with BD-008.1/.2, and BD-077 with BD-017. None is a scheduling bottleneck. No split is needed.

**Bottlenecks (betweenness).**
- The exits BD-242, BD-259, BD-213, BD-268, BD-104 and BD-274 are bottlenecks by design: §70.2 rule 1 says gates end
  phases. They are not split.
- BD-243.4, BD-188, BD-298, BD-149 and BD-300 are already split, or are gate beads whose acceptance is one record.

**Priorities.**
- Plan priorities equal `br` priorities for every plan bead.
- `--robot-priority`'s "decrease" recommendations are rejected: BD-242, BD-001, BD-043, BD-046, BD-159, BD-259,
  BD-281, BD-021, BD-213 and BD-086 are on the §72.5 chain and are plan P0.
- Inversions on the exits' zero-slack chains were filed for the owning slices:
  - BD-069: P2 → P1.
  - BD-310: P2 → P1.
  - BD-126: P2 → P1.
  - BD-260 and BD-260.1–.4: P3 → P2.
  - As guidance: BD-262, BD-264.x and BD-346 → P2; BD-270.1–.5 and BD-273 → P2; BD-275.x, BD-276.x, BD-278 and
    BD-279 → P3.

**bv suggestions rejected.**
- All 20 `missing_dependency` suggestions pair parallel archive captures, which wait on no decision (§49.7, §72.6).
- All 30 label suggestions (`log:gate` and `phase:m0` on WK0 archive beads) contradict §72.3 and §72.5.
- `--robot-alerts` reports 0 alerts.

**Ready set.** It holds 19 issues: the 18 §72.6 roots, with BD-008.1 and BD-008.2 in place of BD-008.
`check_br.py` reports `ready_not_in_roots` as exactly BD-008.1 and BD-008.2.

**Final checks.**
- `check_br.py --quiet` reports 0 errors over the whole graph (626 issues, G7 included).
- `check_br.py --ids <slice refs>,BD-162,BD-169,BD-373` reports 0 errors.
- `br lint` on the 36 slice ids reports 0 issues.
- `br dep cycles --json` is empty.

## Plan errors (quoted)

1. **BD-162 has no §72.7 dependent.** Its own Outputs section says: "No direct dependent in §72.7. Consumers through
   the season row and the 704 refusal: FOIL-7 and the W1 foils (BD-167), G-GYM-03 (BD-169), the season rows read by
   BD-164 and G-Q001 (BD-187), and HSE verdict reporting (BD-373)."
   - The plan lists BD-162 as a P0 M1 bead, but no exit reaches it.
   - Erratum candidates (filed as a lead row):
     - BD-169's "Depends on" cell gains BD-162 (both are in WP-M1-08, and BD-162's row is earlier).
     - The §72.2 row-order group gains "BD-373 → BD-162 (WP-M1-08)".
     - §72.5 edges would become 1257.
2. **BD-053 and BD-143 have no dependents in the plan graph.**
   - Each names indirect consumers (quoted under Sinks).
   - If the plan means them to be checked by an exit, it lacks the edge. If not, WP-M0-04's "a P2 leaf" is the only
     statement of that intent for BD-053, and BD-143 has none.

## Questions for the lead

1. The phase-epic and PLAN-FORL graph facts are a snapshot taken after 20 concurrent P3 splits. Should the
   integrator re-run a count refresh once every P3 slice has finished? The figures are split-children counts, live
   chains and live roots. Slice C05 had not yet logged when this pass ended.
2. Confirm the phase-epic priority rule: an epic's priority is the minimum of its WP priorities, which moved six
   phase epics from P0 to P1. The alternative is to keep phase epics hard-coded at P0, as the import did.
3. The exit zero-slack chains in M4, M5 and M6 carry P3 and P4 beads behind P1 exits, and the plan sets those
   priorities. Should P3 raise them? Requests have been filed and the owners decide. Raising them moves `br` away
   from §72.5's priority counts.
4. BD-053 and BD-143: should they be leaves, or consumed (see Plan errors 2)?
