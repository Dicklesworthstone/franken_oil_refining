# P3 polish log · C15_authority_workers

Slice crates: forl-warrantd, forl-warrant, forl-signer, forl-dispatch-null, forl-fsim-worker, forl-search-worker.
26 slice beads were reviewed, plus 6 new children created by two splits. Every write used
`br update --if-unchanged <updated_at>`, and the description files are in `desc_P3/<ref>.md`.
`br dep cycles --json` was empty after each structural change. Running `check_br.py --ids <slice refs and new children>`
reports 0 errors, with 28 descriptions checked and 0 failing.

The rulings were grepped for every ref before it was changed: P2R R2-06, R2-24, R2-27, R2-36, R2-44 and R2-46; R3
T7_2-PE1, -PE2, -Q1, -Q2, -Q7 and T7_1-Q4; P1 S3 G08-I8, G08-Q7, F1-I10; and S4 G10-I11, G10-I12. No row in
`logs/P3_requests.md` targeted a C15 ref before this round, and four rows were appended for beads outside the slice.

## Changed beads

| Ref | br id | Change | Class |
|---|---|---|---|
| BD-158 | forl-warfull-kyu5 | **Split** into BD-158.1–.4 under the granularity rule. BD-158 had five independent deliverables across forl-warrant, forl-store and forl-vv, about 2.5–4 kLOC. The plan bead stays the integration step and the owner of record. It keeps the acceptance, `G-WAR-01:M1`, the INV-WAR-3 arm and the crate-graph check, and it blocks on all four children. Added a layering note: forl-warrant (K1) never imports forl-store (S1), and the store-backed queue test moves to forl-vv `vv-m1`, following the G08-I8 pattern. The P1 tests are mapped to the child targets, and the new test `integration_children_closed` checks the children's evidence. | structural |
| BD-158.1 | forl-warfull-1-g28w | New child, parent-child to WP-M1-08, blocked by BD-080. Covers the gym-lane `check()` over `SimTimeNs`, 309 in both directions, the lane-G class rules (401 `gym_sis_move`, DC-REG, never-delegable acts) and the INV-WAR-13 lint and 411. Test target `bd_158_1`; e2e `bd_158_1_gym_lane.sh`. | structural |
| BD-158.2 | forl-warfull-2-razl | New child, blocked by BD-080. Covers the INV-WAR-17 `ProbeEffect`, the inert sink, the probe registry and 401 `probe_effect_to_live_sink`. | structural |
| BD-158.3 | forl-warfull-3-0pad | New child, blocked by BD-080 and BD-034. Covers the INV-WAR-19 `ObligationItem`/`ObligationKind`/`ObligationQueue` and 411 `obligation_queue_overflow`. The pure model is tested in forl-warrant and the store-backed round trip in `forl-vv --features vv-m1 --test bd_158_3_store`. Ownership stays with BD-158. | structural |
| BD-158.4 | forl-warfull-4-9dz7 | New child, blocked by BD-080 and BD-158.1. Covers the INV-WAR-20 `AuditReceipt`/`CallerProjection`, 301 `diagnostic_visibility_denied` and the `check()` log contract (R2-53). | structural |
| BD-223 | forl-wd-9csq | **Split** into BD-223.1 and BD-223.2, which BD-223 blocks on. BD-223 keeps the acceptance, KILL-WAR-E, the incident-evidence verifier and the integrated `bd_223` target and e2e. Stated the full R2-06 loader map in Design and the AC: epoch first; below current, or at or below Superseded/Revoked, is 304; otherwise wrong target, expired or never activated is 312, naming the field. Added the tests `policy_epoch_below_current`, `policy_epoch_superseded`, `policy_wrong_target`, `policy_expired` and `epoch_checked_first`. Added the labels crate:forl-warrant, crate:forl-store, log:refusal and log:e2e (R2-24). | structural |
| BD-223.1 | forl-wd-1-gyj8 | New child, parent-child to WP-M2-02. Blocked by BD-080, BD-081, BD-101.3, BD-034, BD-045 and BD-059. Covers the daemon core: the `AuthorizeAndReserve` arm (seven epochs, cumulative re-evaluation, FX-EDR-08, the CLI/daemon race), 302 `class_served_by_other_verifier`, outbox and kill races (905), the §62.3 order, 502, 304 `key_class_not_durable`, the R3 T7_2-Q2 dev-key default and the M5 stubs. | structural |
| BD-223.2 | forl-wd-2-l2c9 | New child, blocked by BD-223.1, BD-158 and BD-225. Covers the probe guard at every exit (401), `ObligationQueue` delivery (411), audit writes (301) and policy-bound intents with the R2-06 map and one test per case. | structural |
| BD-080 | forl-war-si3 | The `CheckReceipt` binds the seven epochs plus the cumulative revision, and the revision re-evaluates (R3 T7_2-PE1). Completed the Warrant subcase table with `class_misdeclared` (M0, which was missing), `board_not_public` (R2-36), `class_served_by_other_verifier` (R3 T7_2-PE2) and `authority_row_not_current` (R2-44). The AC and `warrant_subcases_resolve` now list every later-phase key. | substantive |
| BD-081 | forl-a2tok-e1j | Fixed a conflict with R3 T7_2-PE1. The text said "any mismatch [of all eight EpochSet fields] → epoch_stale"; now the seven epochs give 304 and a cumulative-revision CAS failure re-evaluates, refusing 306 only over the limit. Updated the AC. `epoch_stale_each_field` now covers seven fields, and `cumulative_revision_bump_reevaluates` was added with a planted defect. | substantive |
| BD-082 | forl-otb-27b | The 401 fix is phase-keyed in Background and Failure modes: `Fix::None` at M0, and the §41.8 golden from M1 (R3 T7_1-Q4, already in Design). | marginal |
| BD-083 | forl-signer-i9a | Island binaries are now scanned in their own workspace with `--manifest-path`: "did not match any packages" counts as absent and passes, and any other cargo error fails. An empty or short scope list fails. Added the tests `reverse_deps_island_workspace` and `agent_binary_scope_list_complete`. `refusal.jsonl` is now binding (BD-085 and BD-308 compare against it), with the label log:refusal. Added the dev-key default (R3 T7_2-Q2). | substantive |
| BD-084 | forl-g-war01-luq | The M0 and later subcase lists now match BD-080's table, adding `class_misdeclared` and the R2/R3 subcases. | marginal |
| BD-085 | forl-g-war02-bfz | Arm 1 scans `forl-fsim-worker` in its island workspace. Added a planted island fixture, the test `arm_no_agent_reach_island`, and the rule that a core-workspace scan of an island is an error. | substantive |
| BD-099 | forl-fsimw-bqjt | Added island closure (`cargo metadata` shows only forl-wire) and the worker's place on the agent-facing scan list. Added 903 `work_budget_exhausted` (exit 4), the tests `island_links_only_forl_wire`, `preflight_order_golden`, `budget_exhausted_903` and `refusal_payload_fields`, the e2e steps for 904 and 902, and "exit 0 only if every assertion held". The §72.3 refusal and e2e fields are logged. Added the labels log:refusal and log:e2e. **Priority P1 → P0**: it blocks BD-295 (P0, the G-RT-01 M0 arm), has in-degree 7 and is on the M0 path. | substantive |
| BD-040 | forl-ftool-gt9 | The worker now speaks the shared wire codes: 902 for an unadmitted or unsupported slice (§56), 904 for a stale generation, and 905 for a lost reply, which is never blind-retried. The island raises no 301–313 code. Added tests, an e2e step and `refusals.jsonl`. The bead stays deferred. | substantive |
| BD-222 | forl-ceremony-h3hx | Added the dev-key owner default (R3 T7_2-Q2). Rehearsal records stay on the development lane, are archived and are never re-signed, and their scope carries `key_class = NonDurableDev`. A durable consumer refuses 601. Added three tests and a failure line. | substantive |
| BD-227 | forl-bet10-5vog | Added the owner-crate labels crate:forl-gym, crate:forl-arena, crate:forl-gym-contract and crate:forl-marks (R2-24). The e2e now recomputes the status from the logged bounds and asserts it equals the recorded row. A Pending tool exits 9, and the script asserts that and continues (R2-27). The e2e exits 0 only if every assertion held. BD-163 (CostColumns) is confirmed upstream, so no edge is needed. | substantive |
| BD-254 | forl-search-w9f9 | Fixed "901 on a lock or catalogue mismatch". It is now 901 for the stack lock and 915 `forl_catalogue_changed` (exit 6) for a non-admitted source catalogue (§60.9 915 row; as BD-099). Authority codes stay core-side. The search worker joins the M3 agent-facing scan list. | substantive |
| BD-254.1 | forl-search-1-emqh | Applied the same 901/915 split to Design and the AC. Added an AC item and a Design bullet for the agent-facing scope list and island scan. Added the tests `catalogue_mismatch_refuses_915`, `indeterminate_never_resent` and `island_scope_list_signer_absent`. The e2e now has explicit 902/901/915/904 steps and "exit 0 only if every assertion held". | substantive |
| BD-254.2 | forl-search-2-ifo8 | Test placement per R2-46: `stale_source_reindexed` moved to the island target and `not_installed_reports_no_corpus` to the forl-surface relay target. The guard target keeps only the 313/208 raising tests. | substantive |
| BD-271 | forl-disp-optz | The failure modes now include 302 `class_served_by_other_verifier`, the R2-06 loader keys for policy-bound requests, and the cumulative revision being treated as not an epoch. The bead stays deferred. | substantive |
| BD-271.1 | forl-disp-1-hys0 | Added 302 `class_served_by_other_verifier` and the R2-06 loader keys to the failure modes. The bead stays deferred. | substantive |
| BD-271.2 | forl-disp-2-kirc | Same additions as BD-271.1. The bead stays deferred. | substantive |
| BD-273 | forl-auth5-yvgr | Epoch binding per R3 T7_2-PE1. KILL-WAR-E on the null configuration stays BD-223's Pending `production_delegation_not_enabled` (R3 T7_2-Q1); the staged control never writes NotFired. Added the R2-06 loader cases to the episode-lifecycle scenario. Added the tests `deployment_*`, `epoch_checked_first`, `cumulative_revision_not_epoch` and `null_config_kill_war_e_pending`. Added the labels crate:forl-conformance (an owner crate), log:refusal and log:e2e. **Priority P3 → P2**: it is on the §72.5 critical path (BD-268 → BD-270 → BD-273 → BD-274) and blocks BD-274 (P1). | substantive |
| BD-286 | forl-ceremprod-xqua | `prod_verifier_rejects_test_sig` now asserts a code for each artefact: 303 for a test-key token or session cert, 304 `no_grant` for a test-key grant, and 607 for a test-key bundle or manifest. The per-artefact table is Guidance. The bead stays deferred. | substantive |
| WP-M0-07 | forl-wp-m0-07-0ct | The FE-39 text now names the seven epochs and says the cumulative revision is not an epoch. The seam list names every later subcase and its owner, and the island-scan rule. | marginal |
| WP-M2-02 | forl-wp-m2-02-e9p | The daemon track now shows BD-223.1 → BD-223.2 → BD-223, and the ownership table names BD-158's children and the 302 subcase. Added the seven-epoch rule, the R2-06 loader keys and the KILL-WAR-E null-configuration status rule (R3 T7_2-Q1). The success criteria now include BD-223.1–.2. | marginal |
| WP-M5-02 | forl-wp-m5-02-p1c | The inherited FE-39 background now has the seven-epoch rule and the R2-06 keys. Added a KILL-WAR-E status bullet (R3 T7_2-Q1). | marginal |

## Reviewed and left unchanged

| Ref | br id | Reason |
|---|---|---|
| WP-M6-01 | forl-wp-m6-01-ecy | Consistent. The fsim-worker `l3-physics` dependency (BD-099) and the RECONV gating are stated, and it has no authority or wire-code content to align. |
| BD-271.3 | forl-disp-3-u298 | Already has the FE-39 activation checklist, the key-class rule, 601 `gate_run_scope_mismatch` and the KILL-WAR-E staged control. It is deferred and consistent with BD-273 after this round's edits. |
| BD-272 | forl-bet14b-rztx | Already has the granted-write path (`check()` → `AuthorizeAndReserve` → adapter), the key-class rule and the per-class separation. It is deferred and NotTriggered by default. |

## Checks done (no change needed)

- **One owner per type.** I grepped all beads for each type:
  - `AuthorizeAndReserve`/`EpochSet`: BD-081 (K) and BD-101.3 (CLI) at M0, and BD-223 at M2.
  - `ObligationQueue`: only BD-158. Every consumer (BD-159, BD-159.2, BD-161, BD-197, BD-223, BD-271.2, BD-273) cites BD-158.
  - `ProbeEffect` and `AuditReceipt`/`CallerProjection`: BD-158.
  - `DeploymentRecord` and the loader: BD-225.
  - `KeyClass`: BD-083 in forl-types (P1 G03-Q10).
  - `WorkerBinding`: BD-099.

  The splits keep these owners.
- **Layering against §60.3.** forl-warrant takes no forl-gym-contract edge and no forl-store edge, and the BD-158 note covers this. forl-signer takes types and wire only. forl-warrantd takes warrant, store, runtime, wire and dispatch-null. The worker islands take wire only, and BD-099 and BD-254.1 now test this.
- **KILL-WAR-E** is null-only Pending in BD-223 (it was already correct), and BD-273, WP-M2-02 and WP-M5-02 now state it. **KILL-WAR-P** follows the complete-panel rule (P1 S4 G10-I11) in WP-M2-02. Its decision bead, BD-350, is outside the slice and already cites the rule.
- **Missing dependencies.** `bv --robot-suggest` returned no missing-dependency suggestion for any C15 bead.
- **Priority inversions.** BD-222, BD-223 and BD-227 are P1/P2 and block BD-242 (the M2 exit, P0). I left them, because they match the M2 distribution and the plan priorities. BD-040 is deferred, so it is not raised even though BD-281 is P0.

## Plan errors (quoted, not fixed)

1. **forl-gym has no forl-store edge.**
   - §60.3 row `forl-gym | E | … | gym-contract, scenario, warrant, lab, runtime` has no forl-store edge.
   - Yet §72.7 BD-158 (after the P1 erratum) says "with the `ObligationQueue` as a forl-store collection".
   - BD-159.2 delivers gym obligations "from the durable queue".
   - Which crate persists gym-lane obligation items is therefore unsettled. forl-warrant (K) cannot persist them either.
2. **BD-273's priority conflicts with the critical path.**
   - §72.5 lists "… BD-268 → BD-270 → BD-273 → BD-274 → …" as the critical path.
   - The §72.7 priority column gives BD-270 and BD-273 P3, while BD-274 is P1.
   - BD-273 was raised to P2 here, and a request row covers BD-270.
3. **No code for a test-key signature at the production verifier.**
   - §72.7 BD-286 says "an `AuthorityProof` signed with a test key is refused by the production verifier".
   - Neither that text nor §60.9 names a code for this case.
   - BD-286 now maps it to 303, 304 `no_grant` or 607 by artefact, marked as Guidance.

## Questions for the lead

1. **Splits.** BD-158 and BD-223 were split under P3 granularity, and both plan beads stay owner, acceptance and gate/kill holder.
   - Do you accept the splits?
   - The BD-158 children are parent-child to WP-M1-08, which is outside this slice. A request row asks WP-M1-08's slice to list them.
2. **Gym-lane obligation persistence** (plan error 1). Which crate writes gym-lane `ObligationQueue` records?
   - Option 1: forl-gym gains a store edge (a §60.3 erratum).
   - Option 2: the gym receives obligation items through the season's domain log in forl-runtime or lab.
3. **BD-286 test-key codes.** Please confirm the mapping:
   - 303 for a token or session cert;
   - 304 `no_grant` for a grant;
   - 607 `bundle_mismatch` for a verifier bundle or manifest.

   Alternatively, rule a dedicated subcase such as 303 `key_class_not_production`.
4. **BD-099 903.** I used the general 903 `work_budget_exhausted` (exit 4), as the P1 lead decision on 903 allows, for a worker job that exhausts its declared budget. §56 does not list 903 for workers. Is that acceptable?
5. **BD-083 `refusal.jsonl`.** It is now binding, with the label log:refusal, although the plan's logging profile for BD-083 is `authority` only. BD-085's arms and G-SEC-01 compare against these lines. Is that acceptable?
6. **Priorities that deviate from the plan.**
   - BD-099: P1 → P0. It blocks BD-295 (P0).
   - BD-273: P3 → P2. It is on the critical path.

   No ruling looked wrong. R3 T7_2-PE1's erratum covers §60.9, and the bead text now follows it everywhere in the slice.
