# P3 polish log: C03_vv_verify (forl-vv, forl-verify)

Round P3, slice C03_vv_verify: 39 slice beads plus one new child (BD-326.7). Every write used `br update
--if-unchanged <updated_at>`. Descriptions are in `desc_P3/<ref>.md`. `br dep cycles --json` was empty after each
structural change. `check_br.py --ids <slice refs + BD-326.7>` reported 0 errors and 38 descriptions checked, with 0
failing.

## Beads changed

| Ref | br id | Change | Class |
|---|---|---|---|
| BD-086 | forl-vv-f8t8 | FE-41 field list as in the spine erratum (arm, input receipts, revision). Amended 601 trigger: predicate digest, arm, scope, configuration, revision or window. Mutation adjudication follows §64.5 RGR-10 and §67.2. One L-GATE/L-PRED implementation, re-sourced from BD-036.2's WK0 snapshot form: **edge BD-086 → BD-036.2**. Canonical `GateRunRef`/`ReceiptPredicate` owner relative to BD-036.3's WK0 DSL fixtures (R1-11; G02-27). xtask target renamed to `bd_086`. New tests `lgate_registry_form_matches_snapshot_form` and `gate_run_scope_mismatch_per_field`, plus an AC item. P3-C01 request: BD-024 roster row cited; §69.7 exception question added | structural |
| BD-087 | forl-live2-gn38 | Named the mutation-audit owners and stated the §64.5 adjudication rule. Per-scope KILL-VV-FOOLED record as Guidance: the `KillDecision` shape plus scope, revision, window, revoked and freeze; the current decision is resolved per phase scope, and a missing one reads Pending. Added the KILL-VV-COST lane-window rule (RG0/RGR pairs stay per PR). **Edge BD-087 → BD-036.3** (KillDecision and the evaluator). New tests `current_decision_per_phase_scope` and `cost_fallback_lane_window_pending`, plus an AC item | structural |
| BD-088 | forl-claimslint-h6zb | FE-41 and 601 wording updated (arm, revision). The phase-registry generator moved from Guidance to an ownership statement (G05-Q5; P2 row 50; R3 ruling 30), with an AC item. New tests `phase_registry_second_generator_fails` and `scope_mismatch_arm_and_revision`. P3-C01 request: roster row cited; 601/602 exception question added | substantive |
| BD-089 | forl-rg0-twde | New test `rg0_rgr_stay_per_pr_under_cost_fallback` and an AC item: all four per-PR checks stay per PR under KILL-VV-COST's registered fallback | substantive |
| BD-090 | forl-detcls-xlte | P2R-R2 request applied: `DeterminismClass` and `HostScope` come from forl-types (BD-029). This bead owns the classification rules, `check-libm` and 605. The remaining §61.5 claim parts are ruled out of forl-vv on layering grounds (forl-wire S0 and forl-balance K2 carry them): request row to BD-029, plus a lead question. xtask target renamed to `bd_090`. New test `determinism_types_imported_not_defined`, plus an AC item. P3-C01 request: §69.7 exits (8/2/5/6, no FORL-REF), roster row L-8, consumer BD-042; new test `check_libm_exit_codes_69_7` | substantive |
| BD-091 | forl-intlint-h1hd | "BLAKE3 (or the plan's canonical digest)" now reads BLAKE3-256 `Digest32` (G05-Q2). The gate section quotes the amended RGR-07 three-state honest control, mapped to tests | marginal |
| BD-092 | forl-liclint-45jd | Amended RGR-09 honest controls quoted. New honest test `tier_a_into_same_fitter_passes`, paired with the ASY-04 planted case, plus an AC item. P3-C01 request: roster row 'licence' cited; §69.7 exception question with an erratum proposal | substantive |
| BD-093 | forl-oracreg-iy6d | 601 trigger amended. `GateArmId` renamed to `ArmId` (registered arms, R1-13). The schema home of the `oracles.toml` typed rows and load lints is forl-registry (§60.3; R1-11 precedent). The stale "no §60.9 code" question is replaced by 902 `registry_load_rejected` (G05-Q1). New tests `unregistered_arm_refused` and `dual_scope_load_902`, plus an AC item | substantive |
| BD-207 | forl-verify-8bvt | Verifier ownership map, one owner per check (§63.4, §64.8). In scope: the M1 A·N = 0 recomputation at registration and replay, from card bytes and the pinned formula table; the stored `ConservationProof` is never trusted; 102 `reaction_matrix_not_conserving`; a tampered card still gives 607. Five beads already cited this as BD-207's, and it applies the P3-C04 request. BD-377.2's `nonantic_replay` module sits under this bead's allowlist and LOC row. INV-WAR-2 plan error reported; UntrustedCandidate layering question asked. **Edges BD-207 → BD-376.3, BD-057, BD-111**. New tests `a_n_zero_replayed_from_card_bytes`, `unit_card_proof_recomputed`, `no_authority_chain_verification` and `allowlist_covers_nonantic_replay`, plus two AC items | structural |
| BD-210 | forl-c1mat-tzrp | Input bullet: BD-090 supplies the rules and the lint; the §61.5 types live in forl-types (R2-14) | marginal |
| BD-211 | forl-bet15-7ly4 | Exclusion rule quoted verbatim from §67.2 ("kept in the denominator report"; only non-equivalent, non-redundant survivors count), and the AC reworded to match. New tests `falsely_redundant_survivor_counts` and `excluded_mutants_listed_in_denominator_report`. Guidance on the rate denominator. Priority raised p1 → p0 (on the WP-M1-13 critical path; p0 BD-212 blocks on it) | substantive |
| BD-298 | forl-pdm1-sxx2 | Priority raised p1 → p0: `bv --robot-insights` bottleneck that blocks every exit from M1 to M6 (BD-213, BD-235, BD-242, BD-259, BD-268, BD-274, BD-288) plus BD-334 and BD-363 | marginal |
| BD-299.3 | forl-wp-m1-13-b5v.3 | G-RET-07 walk Guidance aligned with BD-207's single-owner verifier map | marginal |
| BD-308 | forl-secrec-iafj | One owner per verifier at M1. forl-verify is BD-207. The signer-verifier arm is BD-081's forl-warrant public-key chain verification (step 303) until BD-223 (M2) hosts it. The fa-verify leg reads NotApplicable or Pending per G05-Q16 and INV-VV-06. Lead question added. Priority raised p1 → p0 (critical path BD-207 → BD-308 → BD-326) | substantive |
| BD-326 | forl-vvm1-j36o | Child list, the 36-key mapping, e2e step 1 and the DoD updated for the BD-326.7 split. FE-41 and 601 wording updated. Mutation adjudication harmonized (§64.5/§67.2, planted/honest). G05-Q16 reconciled with INV-VV-06 (E73). Kill records read at derivation (KILL-VV-FOOLED M1 scope; KILL-VV-COST M1 window). BD-208 named as producer. P3-C11 request: harness targets `bd_193_replica` and `bd_194_battery`. New tests `bd126_excluded_not_applicable_vs_not_installed_pending`, `kill_decisions_cited_in_verdicts` and `seven_children_cover_36_keys`, plus AC items. **Edge BD-326 → BD-326.7** | structural |
| BD-326.1 | forl-wp-m1-13-b5v.4 | **Edge BD-326.1 → BD-208**: RG0-07:M1 has "conformance" as a subject (§72.2 rule 6). BD-129 named as the RG0-05 checker producer (reached by ancestry). G05-Q16 reading cited | structural |
| BD-326.2 | forl-wp-m1-13-b5v.5 | RG2-04:M1 reading under G05-Q16 and INV-VV-06, with tests and an AC item | substantive |
| BD-326.3 | forl-wp-m1-13-b5v.6 | **Split.** Re-scoped to RG3: six gates, the per-slice metamorphic fixtures, and the shared fixture registry and loader. RG4 moved to BD-326.7. Title changed. NotApplicable/Pending AC reconciled. Planted/honest test pairs completed. e2e renamed `bd_326_3_rg3_m1.sh`. 902 for a slice outside the manifest | structural |
| BD-326.4 | forl-wp-m1-13-b5v.7 | **Edge BD-326.4 → BD-208**: RG5-02 C1 differentials and the BLAKE3 differential behind RG5-03. BD-207 named as the RG5-03 producer | structural |
| BD-326.5 | forl-wp-m1-13-b5v.8 | **Edge BD-326.5 → BD-208**: RGX property and differential evidence | structural |
| BD-326.6 | forl-wp-m1-13-b5v.9 | Per-family bound declared before each quarterly run (715), families never pooled, defence-in-depth rule. New tests `family_bound_undeclared_715` and `families_never_pooled` | substantive |
| BD-326.7 | forl-wp-m1-13-b5v.10 | **New child** (split from BD-326.3): RG4-01, RG4-02 and RG4-03:M1, with per-boundary chaos fixtures, named injections and typed outcomes. Parent-child to WP-M1-13. Blocks on BD-326's 14 blocking deps and on sibling BD-326.3; BD-326 blocks on it. Full template, test target `bd_326_7`, e2e `scripts/e2e/bd_326_7_rg4_m1.sh`, gate and e2e profiles | structural |
| BD-337 | forl-m6records-307g | Kill records read at derivation (M6 scope and window), with a test and an AC item; FE-41 and 601 wording. Reviewed for granularity and left unsplit: the five arms wrap evidence that BD-275–BD-278 produce | substantive |
| BD-363 | forl-xt06-hma3 | `GateRunRef` listing gains `arm: None` and the amended 601 trigger | marginal |
| WP-M0-08 | forl-wp-m0-08-sk0 | FE-41 field list; amended 601 trigger; mutation adjudication text in §64.5/§67.2 form, with planted/honest cases | substantive |
| WP-M1-13 | forl-wp-m1-13-b5v | Child table and counts updated for BD-326.7; mutation adjudication harmonized; P3 producer edges to BD-208 recorded | substantive |

Totals: 26 changed (9 structural, 12 substantive, 5 marginal).

Structural edges added:
- BD-086 → BD-036.2
- BD-087 → BD-036.3
- BD-207 → BD-376.3, BD-057, BD-111
- BD-326.1 → BD-208
- BD-326.4 → BD-208
- BD-326.5 → BD-208
- BD-326.7 → 15 deps
- BD-326 → BD-326.7

Every edge is acyclic.

## Beads reviewed and left unchanged

Each of these was checked with targeted scans: FE-41 and 601 wording, `arm` in `GateRunRef`s, NotApplicable/Pending, mutation text, kill citations, test and e2e naming, and priority.

| Ref | Reason |
|---|---|
| BD-061 | C0 cross-ISA replay already uses registered `:C0` (R1-13), cites BD-090 for L-8, and its test and e2e naming is consistent |
| BD-206 | RG2-01:M1 already uses the excluded-NotApplicable / not-installed-Pending reading |
| BD-209 | RGX-02(a) measured, not blocking; KILL-VV-EXPLOIT owner; no stale wording found |
| BD-212 | KILL-VV-CEREMONY; NotApplicable use is consistent; already p0 |
| BD-278 | G-M6-REPLAY consumes forl-verify (BD-207) and adds no second verifier; p4 matches plan P4 |
| BD-279 | G-M6-EXT certifies with forl-verify (BD-207 edge present); p4 matches plan P4 |
| BD-293 | G-NUM-01 record; consistent with BD-090's lint |
| BD-299, BD-299.1, BD-299.2 | G-RET split already follows G7 and task conventions; no stale wording |
| BD-311 | G-RT-01 M1 arm; feeds RG4-01 (now BD-326.7, which cites it) |
| BD-317 | PD matrix at M0 already states the amended INV-VV-06 reading |
| BD-349 | Card readout; no finding |
| BD-353 | Fixture corpus; no stale wording |

Priority note: `bv --robot-priority` suggested lowering BD-086 from p0 to p2 ("Blocks 1 other item"). Its own reasoning says "Deep in critical path (depth 86) … Zero slack on critical chain", and `--robot-insights` lists BD-086 as a bottleneck and keystone, so it stays p0.

## Plan errors (quoted, not fixed)

1. **§44.10 vs §63.4.**
   - §44.10, INV-WAR-2 row, check column: "type; `forl-verify` chain check; planted unsigned dispatch".
   - §63.4, `forl-verify` row, "Never does": "verify human authority or FA ledger law".
   - BD-207 follows §63.4.
2. **§26.6 step 6 vs §60.3.**
   - §26.6 step 6: "An `UntrustedCandidate` (an incumbent's plan) passes steps 1–5 through `forl-verify`".
   - Steps 1–5 are the exact checker in forl-opt (BD-129).
   - §60.3 gives forl-verify the dependencies "types (`verify-core`, no fs-qty)", so it cannot import forl-opt.
3. **§69.7 exception sentence.**
   - The sentence: "The `xtask archive` verifier (BD-038) is the exception".
   - Missing from it:
     - `check-licence` (508/509/512, exit 7);
     - `check-forl-claims` (601 subcases; 602 from the ratchet).
   - These come from the C01 request and are recorded in BD-086, BD-088 and BD-092.
4. **§63.4 signer verifier.**
   - §63.4 homes the signer verifier "in `forl-warrantd`". forl-warrantd lands dormant at M2 (BD-223).
   - G-SEC-01 (M1) needs that verifier for the three-verifier vectors. At M1 the only implementation is BD-081's public-key chain verification in forl-warrant.

## Questions for the lead

1. **G05-Q16 vs §66.1 INV-VV-06 as amended (E73).**
   - G05-Q16: "Optional BD-126 absent | The RG0-06/RG2-04/RG3-06/RG4-03 M1 arms are `NotApplicable`, naming BD-126; never Pass or Fail".
   - §66.1: "An arm reads NotApplicable only for a slice the manifest or selected closure excludes; a manifest slice not installed at run time reads Pending".
   - Applied in BD-326 and its children, and in BD-308: excluded from the selected closure → NotApplicable naming BD-126; in the manifest but not installed → Pending.
   - Please confirm.
2. **§61.5 claim parts have no §60.3 home.** The parts are `WorkerInvariance`, `DeterminismClaim`, `ComputationDeterminism`, `EncodingDeterminism`, `ReplayInputScope`, `RegenerationScope`, `DependencyRef` and `TransformRef`.
   - forl-wire (S0) and forl-balance (K2) carry them, so they cannot live in forl-vv (T).
   - Proposed home: forl-types (BD-029), under principle 4 and R2-14. A request row is filed.
3. **BD-208 producer edges.**
   - BD-208's outputs name BD-326 and BD-207 "by evidence", without edges.
   - P3 added BD-326.1, .4 and .5 → BD-208 (§72.2 rule 6).
   - BD-207 → BD-208 was not added: the BLAKE3 differential is dev-only evidence for RG5-03, now carried through BD-326.4. An edge would put BD-128 (the LP backends) on forl-verify's path.
   - Please confirm.
4. **UntrustedCandidate.** Proposed reading of §26.6 step 6:
   - forl-verify checks the imported bundle's digests and scope (607);
   - BD-129's checker runs steps 1–5;
   - request row to BD-129.
5. **CD5 package check (§45.11 item 3).** No bead owns it.
   - Request row: BD-367 delivers it as a forl-verify module under BD-207's allowlist, as BD-377.2 does for `nonantic_replay`.
6. **G-SEC-01 signer-verifier arm at M1.** Is it BD-081's forl-warrant verification until BD-223 exists? See plan error 4.
7. **§69.7 exception sentence.** Erratum proposals are recorded in BD-086, BD-088 and BD-092: add `check-licence` and `check-forl-claims`.

## Requests appended to `P3_requests.md`

- Status rows: P2R-R2 (BD-090), the three P3-C01 rows, P3-C11 (BD-326) and P3-C04 (BD-207), each marked APPLIED P3-C03_vv_verify.
- New rows:
  - BD-029: §61.5 claim parts move to forl-types.
  - BD-036.3: FE-41 quote; BD-086 as the canonical type owner; KillDecision scope fields.
  - BD-335, BD-022, BD-104, BD-158: old FE-41 quote.
  - 601 trigger in BD-300, BD-104, BD-213, BD-242, BD-274, BD-288, BD-325, BD-257, BD-280.
  - `arm` and revision in BD-316, BD-358, BD-359, BD-361, BD-253, BD-253.2.
  - BD-186 and BD-255.2: KillDecision owner is BD-036.3.
  - BD-367: CD5 package-check module, plus an edge to BD-207.
  - BD-225: cite BD-367 for the CD5 module.
  - BD-264.1: cite BD-377.2's `nonantic_replay`.
  - BD-129: UntrustedCandidate wording.
  - BD-333: split under P3 granularity.
