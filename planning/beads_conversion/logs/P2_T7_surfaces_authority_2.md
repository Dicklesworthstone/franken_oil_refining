# P2 polish log: T7_surfaces_authority_2 (Warrant M2, M2-PILOT and M5 dispatch authority)

Round P2, slice T7_surfaces_authority_2: 31 beads reviewed, 25 changed, 6 unchanged.

Every description write used `br update <id> --if-unchanged <updated_at> --description-file desc_P2/<ref>.md`. Where an
`## Acceptance Criteria` section exists, the write also passed `--acceptance-criteria "$(python3
planning/beads_conversion/extract_ac.py <file>)"`. The three WP epics have no acceptance field, so only their descriptions
were written. Before each write the live `updated_at` was compared with the snapshot the edit was based on. No conflicts
occurred. BD-224 was written twice: the second write applied a request row and was checked against the first write's
`updated_at`.

New descriptions are in `planning/beads_conversion/desc_P2/<ref>.md`. The private helpers, all named `t7sa2_*`, are in the
session scratchpad:
- `t7sa2_dump.py`, `t7sa2_cards.py`, `t7sa2_deps.py` and `t7sa2_reach.py` dump beads, compare quotes and check edges and
  ancestors.
- `t7sa2_precheck.py` checks headings, line counts and acceptance items.
- `t7sa2_apply.py` makes the optimistic write.
- `t7sa2_request_rows.md` holds the appended request rows.

Final checks:
- `check_br.py --ids <31 refs>`: `errors: 0`, `descriptions: checked 28, failing 0`. The three WP epics are not D-checked.
- `br dep cycles --json`: `count: 0`.

## Theme: authority consistent from M0 to M5

The M0 contracts (BD-079..BD-085, BD-101.3, BD-059) and the M1 FE-39 types (BD-158) now line up with how the M2 daemon,
the M2-PILOT beads and the M5 gate use them.

1. **`AuthorizeAndReserve` has one owner per phase.**
   - BD-081 owns the K decision, `EpochSet`, the refusal payloads and FX-EDR-08.
   - BD-101.3 owns the M0 CLI-path store transaction.
   - BD-223 is the M2 daemon arm. It now depends on BD-081 and BD-101.3, uses them unchanged and takes over the same
     collection (one verifier per class, §44.9).
   - BD-223 now covers, with tests:
     - `epoch_stale` for every `EpochSet` field;
     - `reservation_conflict` (exit 6);
     - CLI-versus-daemon races;
     - kill races (`CancelledBeforeSend` versus 905).
   - BD-273's DPOR matrix now places every INV-WAR-16 case (verbatim list) into the five fixed §58.7 scenarios.
2. **`ProbeEffect` (INV-WAR-17), `ObligationQueue` (INV-WAR-19) and `AuditReceipt`/`CallerProjection` (INV-WAR-20) are
   BD-158's.** P1 ruling S3 G08-Q7 assigns them there. The new edges and text connect the consumers:
   - BD-223: daemon exits, the obligation delivery path with 411 `obligation_queue_overflow`, and audit writes.
   - BD-225: the packaging guard, 401.
   - BD-229: the probe registry and inert sink are in the deployed pilot build.
   - BD-233: FX-EDR-19 at every exit; salts are registered first.
   - BD-226: `CallerProjection` and `NoAuthorityFlags` parity across CLI, MCP and seats, with the single emitter of P1 S2
     G03-I21.
3. **`DeploymentRecord` and the loader predicate (INV-WAR-18) are BD-225's.**
   - This follows §45.11 item 3 and BD-225's own owner line ("forl-warrant (K: package types and loader predicate)").
   - BD-225 now states it builds the K types and unit-tests all nine INV-WAR-18 fixtures plus the honest control.
   - The contradictory out-of-scope line was fixed.
   - BD-367 exercises the types and predicate for G-XT-10 (request row filed).
   - BD-223 reads `DeploymentRecord` epochs for `EpochSet.deployment`, and BD-331 reads deployed digests from the records.
     New edges back both.
4. **Durability order (§62.3).** The six steps, the tail-versus-mid-log rule and `ConsistentCutWitness` 502 are carried in
   BD-223, in BD-273's crash scenarios and in WP-M2-02. BD-294 keeps the full crash matrix.
5. **Key class and custody.**
   - The plan rows now appear in BD-222, BD-286, BD-223, BD-229, BD-233, BD-234, BD-271.x, BD-272 and BD-273: 303
     `presence_step_missing`, 304 `custody_adr_missing` and 304 `key_class_not_durable` (BD-059's hook).
   - BD-222 maps `KeyDomain::Test` to `KeyClass::NonDurableDev` and tests that a rehearsal record never becomes durable.
   - BD-286 stays deferred. It refuses with `custody_adr_missing` before the ADR, mints the first `Durable` keys, and keeps
     refusing dev-key records afterwards.
   - New edges: BD-222 → BD-059, BD-229 → BD-059, BD-223 → BD-059, BD-286 → BD-207 and BD-286 → BD-081.
6. **KILL-WAR-E.**
   - BD-223 now writes one scoped record per enabled configuration, with `production_delegation_enabled` and the reason.
     A null-only configuration is NotFired with the reason (see the questions below). A verifier gap is Pending.
   - BD-234, BD-272 and BD-235 (BD-235 as Guidance) cite that record once a grant is live under (b) or (c) (§46.4).
7. **KILL-WAR-P (P1 S4 G10-I11, binding).**
   - BD-350 quotes the current §67.2 row and adds a `panel_complete` flag and a one-line claim rule.
   - BD-225 reads the record at run time. There is no edge, because BD-350 → BD-225 already exists and the reverse would be
     a cycle. A missing record, or a NotFired record on an incomplete panel, is treated as Pending.
   - WP-M2-02 states the binding rule.
8. **BET-10 (P1 S4 G10-I12).**
   - BD-227 now has one ordered status truth table. `Pending{IncompleteComparison}` covers an incomplete comparison or an
     unqualified ratio. `Pending{Unresolved}` is the otherwise case.
   - An unqualified ratio neither falsifies nor passes.
   - An undeclared m refuses 715 `study_parameter_undeclared`.
9. **G-M5-AUTH (BD-273).**
   - The exit list is corrected. All 301–313, 401–408 and 411 codes exit 7. Only the 306 subcase `reservation_conflict`
     exits 6, and the 306 base row exits 7. The old text gave exit 6 for 306 and omitted 305, 307, 310, 313, 402, 405 and
     408.
   - Added the FE-39 DPOR cases, the durability crash points and the key-class rules.
   - Added oracle definitions for "unauthorized effect" and "wall breach", as Guidance built from INV-WAR-2/-3/-16/-17/-18/-20.
   - Added two acceptance items.
10. **Adapters (BD-271, .1, .2, .3).** The §44.11 adapter contract is now explicit:
    - work comes from the outbox;
    - the manifest declares the race boundary ("Each adapter manifest declares the race boundary between its last epoch
      recheck and the external side effect");
    - each outcome maps to a reservation state;
    - there is no duplicate dispatch of an `Indeterminate` effect;
    - key-class rules apply.
    BD-271.3's checklist cites the race boundary and BD-286's trust-root digest.

## Changed beads

| Ref | br id | Summary | Class |
|---|---|---|---|
| WP-M2-02 | forl-wp-m2-02-e9p | Track dependencies corrected: BD-224 needs BD-283; BD-223 is no longer independent; the new edges are listed. Added an FE-39 ownership-by-phase table, key-class and custody rules, the binding KILL-WAR-P and BET-10 status rules, and three WP e2e steps (dev-key durable append, obligation flood, missing KILL-WAR-P record). | substantive |
| BD-222 | forl-ceremony-h3hx | Edge → BD-059. Added the signer refusal-key table (303 `presence_step_missing`, 304 `custody_adr_missing`, 304 `key_class_not_durable`), the `KeyDomain::Test` → `NonDurableDev` mapping, custody-ruling detection (row plus ADR digest), 2 acceptance items, unit and e2e tests, and refusal and e2e logging. | structural |
| BD-223 | forl-wd-9csq | Edges → BD-081, BD-101.3, BD-158, BD-225, BD-059. Fixed the out-of-scope error (`check()` is BD-080, not BD-158). Added the one-verifier-per-class handover, per-field `epoch_stale`, the CLI-and-daemon race, the `ObligationQueue` daemon path (411), `AuditReceipt`/`CallerProjection`, policy-bound intents (INV-WAR-18; Guidance on placement), key-class records, the scoped KILL-WAR-E record fields, 5 acceptance items, and the matching tests and log fields. | structural |
| BD-224 | forl-whatif-b30w | Verbatim acceptance refreshed (post-P1 text) and the matching acceptance item. Added the no-authority envelope (`NoAuthorityFlags`, `gate_eligible = false`, single emitter), 407 row ownership (forl-warrant row, forl-whatif raise site), and the request row: `engine_version_matches_bd153` (fork budget not applied and hourly claim Pending on a mismatch; `perf` and `e2e` version fields). | substantive |
| BD-225 | forl-policy-1bcu | Edge → BD-158. Made the K types and loader predicate explicit (§45.11), with all nine INV-WAR-18 fixtures plus the honest control at unit level, and fixed the contradictory out-of-scope line. Added the run-time KILL-WAR-P read (no edge: it would be a cycle) with missing or malformed records treated as Pending, the binding panel rule, the packaging probe guard, 3 acceptance items, tests and logs. | structural |
| BD-226 | forl-mcpfull-yb6t | Added `NoAuthorityFlags` single-emitter parity and `CallerProjection` / fixed-length `diagnostic_visibility_denied` parity across CLI, MCP and seats; a card never carries an `AuditReceipt`. Added planted defects, 1 acceptance item and refusal logging. | substantive |
| BD-227 | forl-bet10-5vog | Added the ordered status truth table (`Pending{IncompleteComparison}` versus `Pending{Unresolved}`; an unqualified ratio neither falsifies nor passes), 715 `study_parameter_undeclared` for an undeclared m, 1 acceptance item, truth-table fixtures and a property, and the kill-row log fields. | substantive |
| BD-286 | forl-ceremprod-xqua | Edges → BD-207 (production slot) and BD-081 (Warrant verifier). Still deferred. Added: before the ADR every operation refuses `custody_adr_missing`; after it, keys are `Durable` and dev-key records still refuse `key_class_not_durable`; manifests are signed on Z-SIGNER; OPEN-SEC-01 coupling; 2 acceptance items, tests and logs; a revoked-ADR edge case (Guidance). | structural |
| BD-330 | forl-m2records-9nkz | Verbatim acceptance refreshed: the fixture classes are now enumerated in the plan, with a digest pin and the NotApplicable rule. The matching acceptance item and the former [U] note were updated. | substantive |
| BD-330.1 | forl-m2records-1-3gst | Fixture-class acceptance item aligned with the post-P1 BD-330 plan text (digest pin, BD-217, G-CON-02, NotApplicable). Added digest-pin, independence and capacity tests. | marginal |
| BD-330.2 | forl-m2records-2-b628 | BD-124 (an existing P1 edge) added to Inputs. | marginal |
| BD-350 | forl-warp-56tn | §67.2 quote refreshed to the current row (the old wording "in the gym" was stale). Added lanes (§44.4), the one-line claim rule, `panel_complete`, the run-time consumer contract with BD-225, the gym-fixture key rule, tests and logs; authority lane G/P is Guidance. | substantive |
| WP-M2-03 | forl-wp-m2-03-yeu | Parallel-work text updated for the new edges (BD-233 → BD-158, BD-309; BD-229 → BD-158, BD-059; BD-331 → BD-225). Added shared background on pilot authority, key class and the conduct owner ruling, and fixture-arm e2e assertions. | marginal |
| BD-229 | forl-p-deploy-dxpb | Edges → BD-158 and BD-059. Added the deployed build's authority surface: null-only, dormant daemon, probe refusal at `warrant release`, and a dev-key durable append refusing 304 (§63.9 failure mode). Added 1 acceptance item, tests, the e2e step and a lead question about pilot dev-key records. | structural |
| BD-233 | forl-p-war04-azyu | Edges → BD-158 (`ProbeEffect` registry and inert sink) and BD-309 (approver queue, 311 at enqueue). BD-228 listed in Inputs. Added salt registration, a refused-at-enqueue salt not being an observation, FX-EDR-19 at every exit, the key-class rule, 1 acceptance item, tests and refusal, e2e and human logs. | structural |
| BD-234 | forl-p-war05-cni9 | Added the KILL-WAR-E binding once a grant is live under (b) or (c) (§46.4), with the BD-223 record cited; a `NonDurableDev` grant refusing 304 `key_class_not_durable` (step 6 Pending); FE-39 dispatch refusals (304 `epoch_stale`, 306 `reservation_conflict` exit 6, 307, 309) in the failure table; 1 acceptance item, tests and logs. | substantive |
| BD-235 | forl-p-exit-3ntt | The authority option is recorded. Added the KILL-WAR-E citation when a grant exists (Guidance), key-class labelling of pilot records, tests and e2e logs. No change to verdicts or blocking rules. | marginal |
| BD-331 | forl-conductfirst-z1h3 | Edge → BD-225. Owner ruling (P1 owner list S4 row 2) quoted, including the near-duplicate hold for counsel review that is never auto-passed (lineage detection is Guidance). Deployments are now read from `DeploymentRecord`s. Added NotTriggered without a pilot, 2 acceptance items, tests and human and e2e logs. | structural |
| WP-M5-02 | forl-wp-m5-02-p1c | Gates line corrected to the current §71.3 row: KILL-M5-SCALE moved to WP-M5-01 (P1 S5 G14-I3), whereas the old text said "§71.3 lists it here". Added FE-39, key-class and exit-code background. | substantive |
| BD-271 | forl-disp-optz | Added the shared FE-39 adapter contract (outbox, race boundary, outcome → reservation state, key class) and completed the refusal list. | marginal |
| BD-271.1 | forl-disp-1-hys0 | Added the outbox and race-boundary manifest, the outcome-to-`ReservationState` mapping (905 held until reconciled, no duplicate write), production-root-only proofs, 1 acceptance item, fixtures and log fields. | substantive |
| BD-271.2 | forl-disp-2-kirc | Same contract as BD-271.1, plus the stop-work and obligation-overflow 411 rules, fixtures and log fields. | substantive |
| BD-271.3 | forl-disp-3-u298 | Added the FE-39 checklist items per routed configuration (race-boundary manifest; trust-root digest and race-case coverage as Guidance), the key-class rule, fixtures and gate and e2e logs. | substantive |
| BD-272 | forl-bet14b-rztx | Added the granted-write authority path (`AuthorizeAndReserve`, adapter race boundary, KILL-WAR-E binding under (c)), key-class durability for DoA signatures, the completed refusal list (306 exit 6, 905), tests and logs. | substantive |
| BD-273 | forl-auth5-yvgr | Exit codes corrected to the §60.9 rows. Added the FE-39 invariants (INV-WAR-16 verbatim list, -17, -18, -19, -20), durability and cuts, the key rules, oracle definitions and a scenario mapping (both Guidance), 2 acceptance items, extra planted defects, tests and refusal, oracle and e2e logs. | substantive |

Totals: changed 25; structural 7; substantive 13; marginal 5.

New blocking edges (all from slice beads; cycle check before and after; `br dep cycles` count 0):

| From | To |
|---|---|
| BD-223 forl-wd-9csq | BD-081 forl-a2tok-e1j, BD-158 forl-warfull-kyu5, BD-101.3 forl-wp-m0-10-sl9.3, BD-059 forl-ssfreeze-o4q, BD-225 forl-policy-1bcu |
| BD-222 forl-ceremony-h3hx | BD-059 forl-ssfreeze-o4q |
| BD-286 forl-ceremprod-xqua | BD-207 forl-verify-8bvt, BD-081 forl-a2tok-e1j |
| BD-225 forl-policy-1bcu | BD-158 forl-warfull-kyu5 |
| BD-233 forl-p-war04-azyu | BD-158 forl-warfull-kyu5, BD-309 forl-integwf1-zq0p |
| BD-229 forl-p-deploy-dxpb | BD-158 forl-warfull-kyu5, BD-059 forl-ssfreeze-o4q |
| BD-331 forl-conductfirst-z1h3 | BD-225 forl-policy-1bcu |

Before adding any edge, `t7sa2_reach.py` confirmed it was not already transitive. The dependents were not ancestors, so
none of the edges could close a cycle. None of the edges points onto a conditional bead from an unconditional one. BD-286
gained blockers, but it stays deferred.

## Requests file

Applied:
- The lead's generic row ("any bead whose verbatim plan acceptance changed in P1"): BD-224 and BD-330 were stale and were
  refreshed; the other 19 slice beads with a plan card matched `plan_tool.py card` (the BD-330.x and BD-271.x children and the WP epics have no card of their own). Marked "APPLIED T7_surfaces_authority_2".
- The T5_worlds_gym_1 row for BD-224 (`engine_version_matches_bd153`): applied as written. Marked "APPLIED
  T7_surfaces_authority_2".

Appended, for beads outside the slice:
- BD-367 (forl-xt10-y736): cite BD-225, not BD-158, for the package types and loader predicate.
- BD-242 (forl-m2exit-m7mv): refresh the stale KILL-WAR-P trigger quote to the current §67.2 row.
- Outputs lists to match the new edges:
  - BD-158 (forl-warfull-kyu5): BD-223, BD-225, BD-229, BD-233.
  - BD-059 (forl-ssfreeze-o4q): BD-222, BD-223, BD-229.
  - BD-081 (forl-a2tok-e1j): BD-223, BD-286.
  - BD-101.3 (forl-wp-m0-10-sl9.3): BD-223.
  - BD-207 (forl-verify-8bvt): BD-286.
  - BD-309 (forl-integwf1-zq0p): BD-233.

## Unchanged beads

| Ref | br id | Reason |
|---|---|---|
| BD-228 | forl-p-agree-60ah | Trigger bead (G-DATA-01). No authority contract crosses it; its quote matches the card, and its tests, logs and NotTriggered path are complete. |
| BD-230 | forl-p-import-rosl | Snapshot import with tenant walls. Its 508/510/601 refusals, labels and clearance check are consistent with BD-229 and BD-331; no FE-39 surface; quote current. |
| BD-231 | forl-p-rcn0-hw70 | `rcn0-parity`. Reconciliation only, no authority path; quote current. |
| BD-232 | forl-p-fwd-wmrq | Forward quarters, G-M2P-FINDING, G-M2P-PROG and KILL-M2-OVERLAY. The G11-I9 related edge from BD-242 exists; no authority contract; quote current. |
| BD-330.3 | forl-m2records-3-e8g3 | Already records G-SR-TWIN:M2 from BD-224's evidence ("BD-224 produced the M2 what-if twin evidence") and depends on BD-224. Surface parity of authority fields now sits in BD-226, which this child already depends on. |
| BD-330.4 | forl-m2records-4-ce9s | G-GYM-11 and G-SG-10:M2. P1 already carries G10-Q4 (no defaulted MDE; 715); nothing authority-related to align. |

## Plan errors (quoted)

1. **`epoch_stale` row versus `EpochSet`.**
   - §60.9 `epoch_stale` says: "a commit against a grant, policy, registry, kill or stop-work epoch later than its
     `CheckReceipt`".
   - §44.11 says: "`EpochSet { grant, policy, deployment, registry, kill, stop_work, moc, cumulative }`", and "It verifies
     that the current grant, policy, deployment, registry, kill, stop-work and MOC epochs equal the" receipt's.
   - The §60.9 row omits the deployment and MOC epochs. BD-223 treats a mismatch on any `EpochSet` field as `epoch_stale`,
     following §44.11. The cumulative revision mismatch is `reservation_conflict`.
2. **The one-verifier-per-class refusal has no code.** §44.9 says "from then on the CLI path refuses the classes the daemon
   serves (one verifier per class)", but §60.9 names no code or subcase for that refusal. BD-223 uses 302 as Guidance.
3. **Loader refusals without keys.** §44.11's loader also rejects "a wrong site, equipment set, executor or configuration
   digest; an expired or superseded version", but only `epoch_stale` and `policy_not_deployed` have §60.9 keys. BD-225
   reports the others as 312 `policy_not_deployed` with the failing field, as Guidance.
4. **G-M5-AUTH's oracles are undefined.** §66.6 G-M5-AUTH: "0 unauthorized effects or wall breaches across 1,000
   `LabRuntime` DPOR seeds". Neither term is defined operationally, and §58.7's "12 runtime-fed oracles" are runtime
   oracles, not authority oracles. BD-273 carries Guidance definitions.

## Questions for the lead

1. **KILL-WAR-E with null dispatch only.** The plan says "A null-only configuration records why no production trigger is
   observable". BD-223 records that configuration as NotFired with `production_delegation_enabled = false` and the reason.
   Should a vacuous observation be Pending instead (§70.2 rule 6)? BD-242 reads this status.
2. **Where pilot A2 records live.** Before OPEN-OWN-19 every pilot token is `NonDurableDev`, so BD-059's hook refuses
   durable appends of pilot approval and dispatch records. BD-229, BD-233 and BD-235 treat them as fixture or development
   lane records. They are enough for G-WAR-04 diagnostics and counts, but they are not durable production evidence. Is
   that the intended pilot reading?
3. **The one-verifier-per-class refusal code.** Is 302 with the serving verifier in the payload acceptable (Guidance in
   BD-223), or should §60.9 gain a subcase?
4. **Loader refusals for target binding, expiry and supersession.** Should these be 312 `policy_not_deployed` subcases
   (Guidance in BD-225), or new keys?
5. **G-M5-AUTH oracles.** Should BD-273's Guidance definitions (built from INV-WAR-2, -3, -16, -17, -18 and -20) become the
   gate's oracles, recorded by erratum?
6. **The `epoch_stale` row.** Should the §60.9 row text be widened to every `EpochSet` field (plan error 1)?
7. **BD-286 after a revoked ADR.** Do records signed under a later-revoked custody ADR stay verifiable against the root
   that was current when they were signed (Guidance in BD-286)?
8. **BD-227's truth table.** BD-227 places an unqualified token ratio under `Pending{IncompleteComparison}` rather than
   `Pending{Unresolved}`, and lets the loss falsifier fire on a complete comparison whatever the ratio's qualification. Do
   you confirm this row order (Guidance)?
9. **BD-331's near-duplicate detection.** Lineage-based detection, with a model that has no lineage receipt treated as held,
   is Guidance. Is a stricter or looser rule wanted before OPEN-MKT-10 is ruled?

## Notes

- Before this round, BD-223 depended only on BD-080, BD-034 and BD-045. It now also waits for BD-225 (M2, same WP) and
  for BD-081, BD-101.3, BD-158 and BD-059, all of which are earlier phases. Every one of these is already upstream of
  BD-242, so the M2 exit's longest chain is unchanged.
- No ruling was changed. Rulings applied: P1 S2 G03-I5, I21, I28, Q9 and Q10; S3 G08-Q7; S4 G10-I5, I6, I9, I10, I11, I12,
  I13 and Q4, G11-I3, and owner list rows 1, 2 and 4; S5 G14-I3 and G14-Q4 (edge BD-271.3 → BD-273 kept).
