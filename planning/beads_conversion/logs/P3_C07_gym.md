# P3 polish — slice C07_gym (forl-gym, forl-gymnasium, forl-gym-contract, forl-policy)

Round P3, crate slice C07_gym: 33 slice beads were reviewed, and one new child bead (BD-159.3) was created.
- New descriptions are in `planning/beads_conversion/desc_P3/<ref>.md`.
- Every rewrite used `br update --if-unchanged`. There was one conflict, on BD-159: only an edge I had added changed its timestamp, the description was unchanged, and I re-applied.
- After the changes, `br dep cycles --json` is empty, and `check_br.py --ids <slice refs>,BD-159.3` reports 0 errors (33 descriptions checked, 0 failing).

## Focus answers

1. **Season runner from M1 to M5.** It is now consistent from M1 through M5 in these respects:
   - Wakes follow the BD-159.2 / BD-344 bridge, with t + L at M2 and L ≡ 0 recorded at M1.
   - The refusals are consistent across BD-159, BD-159.2, BD-161, BD-344 and BD-255.1:
     - 702 subcases: `same_tick_conflict` (exit 6, `ReplanAfter`), `move_batch_over_cap` (exit 2) and `model_update_receipt_missing` (exit 2);
     - 704 and its subcase `avoidability_witness_missing` (exit 3);
     - 711 (exit 3), where a registry critical trigger never counts;
     - 401 `gym_sis_move` (exit 7, `Fix::None`, never retried).
   - CRN pairing on `DesignId`-keyed streams is consistent.
   - BD-159 has a new "Seams the later phases use" bullet. It covers M2 `DecisionServiceModel` and `confirmation`, the W2 company seats (BD-247/BD-269) and the W3 MX3L casts (BD-270), all on the same BD-140 types.
2. **G-SG-04: precheck refusal in the checker log.**
   - Before P3, the producer side did not reach the log. BD-159 held the rule as Guidance only, BD-159.2 did not log precheck refusals, and BD-158.4 (which owns the `check()` log contract) has no writer API. The consumers (BD-204.2, BD-205) were already binding.
   - Now BD-159 and BD-159.2 bind P2R ruling R3 T7_1-Q2 (errata E20/E21):
     - the same writer is used;
     - `raised_by = forl-gym precheck`;
     - the row is written before the refusal returns;
     - a failed append, or a mismatch between the season-close counter and the rows, makes the season `Invalid`.
   - Each rule has planted tests.
   - The writer API itself is requested from BD-158.4.
3. **Competence gate (G-SG-01 gym arm, ≥ 36 of 40).**
   - The OC was recomputed with the binomial tail: 0.952 / 0.629 / 0.076.
   - The task source was missing: §34.3 says sealed generated drills "carry the gym arm", and no bead built them. New child BD-159.3 builds them.
   - BD-159.2 now logs move digests, `observe` calls and the per-task 703/704 counts, so "re-read and re-plan; identical resubmission fails" can be scored from the logs alone.
   - The BD-202 side is a request row.
4. **Gymnasium adapter.**
   - BD-255.1 now states the adapter contract over the gym contract:
     - one `step` is one wake with one final batch;
     - `terminated` is set at 701 and `truncated` when the season is `Invalid`;
     - `info` carries the full refusal payload;
     - nothing is retried;
     - seeds are sealed, and there is no Snapshot or restore;
     - the reward is the declared utility, and a critic signal travels only on `CriticOnly`;
     - compute is metered for "equal compute".
   - BD-255.2 now separates the `CriticOnly` field, adds the forl-arena 703 check at lane admission, and covers pairing with 605.
   - New edges: BD-255.1 → BD-344 and BD-255.1 → BD-196.
5. **Multi-seat play.**
   - W2 and W3 already reuse the M1 `SeatSpec`, `Occupant`, Class-9 order and refusals without forking them.
   - BD-140 now holds the single-home gym types inventory, with a scan test.
   - BD-365 fills BD-140's `CoordinationProtocol` slot without adding a second type.
   - The W2/W3 beads still need to name BD-140 as the type home (request row).

## Beads changed

| Ref | br id | Change | Class |
|---|---|---|---|
| BD-159 | forl-gym-4rne | Changes:<br>• P2R R3 T7_1-Q2 made binding (precheck row through the same writer, write-then-refuse, invalid on a missing row or counter mismatch), with 2 AC items and the tests `precheck_and_check_same_payload` and `precheck_refusal_without_row_invalidates_season`.<br>• Added a drills-tier bullet, a G-SG-01 evidence bullet with the recomputed OC, and the M2–M5 seams bullet.<br>• Added a `BatteryId` recompute-at-load test.<br>• Added e2e steps 6–8 and 401 log fields.<br>• Now blocks on BD-159.3, and cites BD-158.4 as the writer owner. | substantive |
| BD-159.1 | forl-gym-1-48w8 | Changes:<br>• Header now reads "Child 1 of 3".<br>• Outputs state that BD-159.2 uses this bead's invalid-season path for a missing checker-log row (the cause set stays open), and that BD-159.3 runs drills inside the lifecycle. | marginal |
| BD-159.2 | forl-gym-2-j6wc | Changes:<br>• R3 ruling made binding.<br>• Added the ordered precheck pipeline (701 → 401 mirror → 411 → 702 → `check()` → apply) with write-then-refuse and close-time reconciliation.<br>• Added the apply-instant seam: t_eff = t + L, with L ≡ 0 at M1.<br>• Added the G-SG-01 logs (move digests, `observe.jsonl`, 703/704 counts).<br>• 3 AC items and 6 tests added.<br>• Outputs now include BD-253.1 (request P3-C14). | substantive |
| BD-159.3 | forl-gym-3-ok0f (new) | Drills tier (§34.3, §34.11). It covers:<br>• static ORC-14 and ORC-13 drills;<br>• Lee 1996 `Pending` until M4 (ORC-15);<br>• sealed generated drills with certificates verified by BD-129;<br>• `contamination-exposed` on every drill row, never board-eligible;<br>• the 40-task G-SG-01 gym-arm manifest, including the two 702 tasks.<br>Wiring:<br>• Parent-child of WP-M1-08.<br>• Blocks on BD-159.1, BD-159.2, BD-140, BD-148, BD-127, BD-129, BD-158 and BD-149.<br>• BD-159 blocks on it.<br>• Priority p0. | structural |
| WP-M1-08 | forl-wp-m1-08-zd2 | Changes:<br>• BD-159.3 added to the split-children list, the crate bullet, the order of work, the split edges and the evidence list.<br>• BD-166 → BD-170 / BD-175 noted.<br>• BD-158.1–.4 named (request P3-C15). | marginal |
| BD-140 | forl-gymc-j7ly | Changes:<br>• Added a gym types inventory table covering §35.3, §35.5, §35.7 and §10.4, with plan fields and behaviour owners. `forl-types` imports: BD-029 and BD-030.<br>• Added the operational impossible-predicate rule (Guidance; fails closed).<br>• Inputs and Outputs made explicit.<br>• 2 AC items added.<br>• 4 tests added: `gym_type_single_home`, `gym_types_plan_fields`, `coordination_protocol_slot_empty`, `impossible_author_trigger`.<br>• 2 lead questions recorded. | substantive |
| BD-161 | forl-stord-6pzu | Changes:<br>• §35.10 row quoted; operational impossible-predicate rule (Guidance).<br>• Test `impossible_predicate_domain_711` added.<br>• Priority p1 → p0, because it gates P0 BD-202 and BD-213 through BD-319. | substantive |
| BD-205 | forl-g-war03-2rpa | Applied the P2R-R2 request row:<br>• R2-17 erratum wording; the plan cell now reads "BD-159, BD-158, BD-151".<br>• R2-29: refusal 601 `gate_run_scope_mismatch` (exit 8, `RerunOnAdmittedCatalogue`) at principal activation, with AC item, test `principal_activation_601` and an e2e assert.<br>Also added the R3 invalid-season rule (AC, planted test, e2e step 4a, log fields). | substantive |
| BD-344 | forl-wakebridge-b9v0 | Changes:<br>• Quoted §35.5 decision latency and its acceptance.<br>• Added the §60.3 layering (no wire edge in forl-gym; transports in forl-surface and forl-mcp).<br>• Defined latency application: keyed L, t_eff, re-precheck, recorded outages, zero-latency diagnostic.<br>• 3 AC items and 8 tests added (the five §35.5 fixtures, planted wall-time L, the diagnostic row, `no_wire_edge_in_gym`), plus e2e step 5a.<br>• Recorded a plan gap: no bead owns the M2 `DecisionServiceModel` rollout. | substantive |
| BD-255 | forl-gymn-au8l | Adapter contract summary added, plus the child edges and the inputs reached through the children. | marginal |
| BD-255.1 | forl-gymn-1-d4no | Changes:<br>• New edges → BD-344 and → BD-196 (held in br only; R2-17).<br>• Full adapter contract: step = wake, termination and truncation, the `info` payload, no retry or resubmit, no seed or snapshot, reward mapping (Guidance), compute metering.<br>• 4 AC items and 12 tests added, plus a 6-step e2e and `episodes.jsonl`. | structural |
| BD-255.2 | forl-gymn-2-5bzf | Changes:<br>• INV-GYM-02 and the §60.9 703 raisers added.<br>• Separate `critic` field; forl-arena 703 at lane admission; paired casts with 605.<br>• 2 AC items, 3 tests and the e2e asserts added. | substantive |
| BD-365 | forl-xt08-27nl | Changes:<br>• Header and provenance "Plan priority P2" corrected to P3 (§72.7).<br>• Added the single `CoordinationProtocol` type seam (an empty slot leaves `DesignId` byte-identical), with an AC item and test `coordination_protocol_single_type`. | substantive |
| BD-170 | forl-g-gym01-nvji | Added edge → BD-166. The 3 casts and the cached-versus-recomputed comparison read it, and the old "transitively" claim was false. Plan erratum reported. | structural |
| BD-175 | forl-bet03-ussr | Added edge → BD-166 (the cached BL-LP and casts), and corrected the false "transitively" claim. Plan erratum reported. | structural |
| BD-172 | forl-g-gym07-n83u | Corrected the transitive-input wording: BD-058 is not upstream (BD-056, BD-057 and BD-376 are, through BD-152). | marginal |
| BD-164 | forl-iw06-2tyi | Priority p1 → p0: it blocks P0 BD-169 (G-GYM-03). | marginal (priority) |
| BD-164.1 | forl-iw06-1-d9m8 | Priority p1 → p0: it blocks P0 BD-183.1 and BD-164. | marginal (priority) |
| BD-164.2 | forl-iw06-2-fnb6 | Priority p1 → p0: it is a child of BD-164, now P0. | marginal (priority) |
| BD-319 | forl-gymhandoff-ky3b | Priority p1 → p0: it blocks P0 BD-202 and BD-213 (M1 exit). The boundary test `reply_at_deadline_is_late` was already present. | marginal (priority) |
| BD-257 | forl-war06-l3hx | Priority p3 → p2: it is a required M3 exit producer (§70.17 "M3 \| G-WAR-06 \| BD-257"), and its only dependent is P1 BD-259. Left at p3, it would rank with the optional continuations. | marginal (priority) |

Totals: 21 changed; 4 structural, 8 substantive, 9 marginal (5 of them priority only).

## Reviewed, unchanged

| Ref | br id | Reason |
|---|---|---|
| BD-160 | forl-cards-jrlc | Slot types are cited from BD-140, and 707 and the per-family coverage match §10.4 and §35.3. The real-lane `DecisionCard` owner is a lead question, not this bead's. |
| BD-162 | forl-reqs-l5wv | 704 and its subcase `avoidability_witness_missing` (exit 3) match §60.9 and BD-159. The raiser is consistent at apply. |
| BD-179 | forl-lab-s1nz | Gym-lane LIMS delays and 510 are consistent with §24.4 and the runner contract. |
| BD-180 | forl-passports-f4zd | The `ConstraintPassport` home in forl-unitops is cited correctly, and the gym-contract types `SeatRole` and `DualRange` are cited from BD-140. |
| BD-225 | forl-policy-1bcu | The §60.3 deps (warrant, gym-contract, calib) match the row, and `PolicyIr` is consumed and never redefined (INV-OWN-05). |
| BD-252 | forl-mcgate-49zt | The EPIC structure, G7 last-child rule and 714 are consistent. |
| BD-252.1 | forl-mcgate-1-d31e | Sweep harness tests and logging are complete. |
| BD-252.2 | forl-mcgate-2-cgvr | Holds the acceptance and the G-GYM-08 record. 714 is consistent with BD-183.1's flags. |
| BD-256 | forl-bet17-5kzp | Hindcast cutoff, 713 and `contamination-exposed` are consistent with BD-183.1 and §40.4. |
| BD-333 | forl-m3records-0qqx | Readout bead. Its inputs and records are consistent with §70.17. |
| BD-350 | forl-warp-56tn | §45.9 comparison. No gym-contract type is re-declared. |
| BD-367 | forl-xt10-y736 | The A10 gym arm at M2 is consistent with §70.2 rule 12. The edge to BD-131 is the R2-17 erratum. |
| BD-372 | forl-handoffint-7vuk | The integrated G-GYM-10 arm reuses BD-319's handoff types and boundary rule. |

## Requests appended to `logs/P3_requests.md`

- **BD-158.4 (forl-warfull-4-9dz7).** One public gym-lane `checker.jsonl` append API, shared by `check()` and the forl-gym precheck, with test `precheck_row_via_same_writer` (R3 T7_1-Q2, "same writer").
- **BD-202 (forl-robot-y5ku).** The gym-arm tasks come from BD-159.3's manifest, and the re-read and identical-resubmission rules are scored from BD-159.2's `observe.jsonl`.
- **BD-269, BD-269.1, BD-269.4, BD-269.5, BD-270, BD-270.1.** Name BD-140 as the home of `SeatSpec`, `Role`, `Occupant` and `AgentMove`, and BD-029 as the home of `SeatId`, `SeatScope` and `AccessClass` (wording only).

Rows applied, marked `APPLIED P3-C07_gym`:
- P2R-R2 BD-205;
- P3-C14_surfaces BD-159.2;
- P3-C15_authority_workers WP-M1-08.

## Plan errors (reported, not fixed)

1. **§72.7 rows for BD-170 and BD-175 omit BD-166.**
   - The rows read "| BD-170 | 1 | G-GYM-01 replay | BD-159 |" and "| BD-175 | 1 | BET-03: pairing variance reduction | BD-159 |".
   - Both beads read BD-166's cached casts. G-GYM-01 runs "100 seasons × 3 seat casts", and BET-03 is the paired versus unpaired comparison against cached BL-LP.
   - BD-166 is not upstream of BD-159.
   - Under the R2-17 edge-home rule, both edges stay within WP-M1-08 and so belong in the §72.7 cells. Proposed erratum: add BD-166 to both "Depends on" cells.
2. **§34.11 M1 row lists "drills tier", but no §72.7 bead owns it.**
   - §34.3 requires that "Sealed generated drills add perturbed instances drawn from sealed seeds with certified optima".
   - forl-gym (E; deps "gym-contract, scenario, warrant, lab, runtime") cannot compute certified optima itself.
   - BD-159.3 was added, using a harness step with BD-127 and BD-129.
3. **§35.12 M2 row has no M2 bead in §72.7.**
   - The row reads "`DecisionServiceModel` on every battery (Ops batteries with keyed nonzero latency laws, other kinds at least the explicit L ≡ 0 declaration) with the zero-latency diagnostic".
   - BD-170 only registers G-GYM-01's latency arm as `Pending`.
4. **§43.1 and §43.9 place types in `forl-gym-contract` that no bead defines.**
   - §43.1 places `DecisionCard` ("One schema in `forl-gym-contract` (K), assembled by `forl-surface`"), and §43.9 places `DecisionProblem` beside it.
   - No bead owns their definitions. BD-140 defines only `DecisionCardLite`, and BD-160 excludes the real-lane card, yet BD-355 consumes `DecisionProblem`.

## Questions for the lead

1. **Who owns drill certification?**
   - BD-159.3 uses a drill-build harness step that runs BD-127 (forl-plan) and is verified by BD-129. forl-gym has no edge to forl-plan or forl-opt (§60.3).
   - Is that acceptable, or should a named generator crate own it?
   - Which code is logged when an instance is uncertified? The Guidance is 506; the rule that the instance is never offered is fail-closed.
2. **How does admission decide that an author predicate is "impossible" (§35.4, §35.10)?**
   - BD-140 and BD-161 propose an exact satisfiability check over the channel ranges declared in the seat's observation schema.
   - A trigger on a channel with no declared range, or one the check cannot decide, would count as absent, so the order refuses 711.
   - Is this the intended reading?
3. **What is the gymnasium reward mapping?**
   - BD-255.1 proposes: per-step Actor reward 0, the season-end declared utility at termination, and any mark-derived signal only on `CriticOnly` (INV-GYM-02).
   - The plan says only "Reward is the battery's declared utility".
4. **Which M2 bead carries the §35.12 rollout?**
   - It would switch batteries to `DecisionServiceModel` and run G-GYM-01's latency arm. BD-344 builds the mechanism and the §35.5 fixtures at M1.
5. **Which bead owns the `DecisionCard` (§43.1) and `DecisionProblem` (§43.9) definitions in `forl-gym-contract`?**
6. **Should `bv --robot-priority`'s suggestion stand?**
   - It suggests lowering BD-159 (P0 → P2). I rejected it: BD-159 is an articulation point with more than 40 dependents on the M1 critical path.
   - Please confirm.
