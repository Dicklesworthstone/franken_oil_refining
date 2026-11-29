# P2 polish log: T5_worlds_gym_1

Round P2 (thematic). Slice: WP-M1-07 (Shadow Refinery: sealed worlds, 33 refs including the BD-149.1–.3 and
BD-305.1–.2 children) and the WP-M1-08 gym core head (WP-M1-08, BD-158, BD-159, BD-159.1, BD-159.2), 38 refs. Theme:
keep sealed truth and the gym consistent from M1 to M5:
- seed-root custody, leakage probes and seal logging;
- world forks (903, rung admission, lever freezes);
- the single rare-event law (§25.6);
- the `OracleProblem` that BD-149.2 builds, with no forl-truth import in planners or baselines;
- season-runner wakes, the 702/704/711 refusals and CRN pairing.
Every consumer must see the same contract.

Method:
- Each bead was dumped with `br show --json` and read in full. It was re-read immediately before writing.
- Edits were exact-string replacements in a private helper (`t5g1_apply.py`). Each edit had to match exactly once in
  the freshly read text. The result was written to `desc_P2/<ref>.md` and pushed with
  `br update --if-unchanged <updated_at> --description-file`. `--acceptance-criteria` was also passed when the AC
  section changed.
- No write lost a race.
- Plan facts were checked with `plan_tool.py` (cards, and §§17.4, 20.13, 24.2, 25.6, 25.9, 34.7, 36.3, 37.9, 38.2,
  38.7, 38.8, 60.3, 60.9, 63.6, 66.4, 72.2, 72.7) and against the P1 rulings and errata (S3, S4).
- Plan acceptance was compared verbatim (`plan_tool.py card`, normalised whitespace) for all 31 plan beads. All match
  after the BD-152 and BD-154 refreshes. The WP epics and the stage-2 children have no plan acceptance cell.
- No dependency edge was added or removed. `br dep cycles --json` returns `{"cycles":[],"count":0,...}`.
- `check_br.py --ids <38 refs>` reports `"errors": 0` and descriptions `checked 36, failing 0`.

## Beads changed

| Ref | br id | Change | Class |
|---|---|---|---|
| WP-M1-07 | forl-wp-m1-07-o6m | Seed custody now follows the G07-I8 / E30 ruling: no `Debug` impl at all, enforced by a compile_fail test. Added that G-SP-05 re-runs at every principal activation (register in BD-151) and BL-ORACLE's `OracleProblem` path (G08-I13). 903 is named as §60.9's generic code and refused whole. Added the 714 `lever_rung_unqualified` and 715 `two_family_tilt` subcases and a paragraph on edges held in br only (BD-144 → BD-354). The WP e2e now builds the `OracleProblem` and asserts it never reaches `ActorPort`, plants a θ\*-fitted receipt (314), checks the engine version on the BD-324 receipt and logs refusal lines for 314/510/601/702/714/715/903/919. | substantive |
| BD-142 | forl-truth-ee90 | Removed the redacting-`Debug` reading in favour of no `Debug` at all (G07-I8), with a compile_fail doctest that a planted manual impl fails. Added the damage-slot path M0 `StreamState` → M1 forl-truth → M4 forl-integrity (G07-I1). A Guidance note says to print the commitment through an accessor. | substantive |
| BD-144 | forl-observe-r7bv | Names what BD-354 supplies: `VirtualLab::predict` gives a `Claim<MethodObservable>` carrying r/R and the domain. The edge BD-144 → BD-354 is noted as held in br only (§72.2; G07-I4), and BD-149 reaches BD-354 through this bead. An [U] note says a `MethodObservable`'s own r/R replaces the card band. Added the test `lab_from_method_observable`. Stale stage-2 note superseded. | substantive |
| BD-147 | forl-pmodel-wsoe | The INV-SP-12 θ\* check is placed on the evaluator side (BD-149.3 checks the delivered fit; BD-157 checks the receipts) and refuses 314 `planner_fitted_at_truth_theta` with exit 7 and `Fix::None { why }` (G07-I9). Added the world children and BD-305.1/.2 as consumers, the tests `receipt_theta_star_refused` and `check_fit_receipt_pure` (Guidance), refusal lines that never log the θ\* value, and a refusal-table row. Stale Guidance superseded. | substantive |
| BD-148 | forl-scen-y3nm | Added the 715 `two_family_tilt` refusal surface (exit 3, forl-scenario, `RegisterStudy`; G07-I10), named in the test, the e2e step, the refusal log and the table. The receipt is required on every weighted row and must carry `law_kind`. Added compile_fail `no_debug_on_seed_types` (G07-I8) and the BD-159/.1/.2 consumer contract (never pool weighted with NF). Recorded the §38.8 phase-table erratum: `SamplingLawReceipt` at M1, general `ControlMean` at M2. | substantive |
| BD-149 | forl-world-t94p | Custody now says no `Debug` at all (G07-I8), and `Snapshot` is covered as Guidance. Added a list of producer→consumer contracts, including BD-166's `OracleProblem` through BD-149.2. The P1 G07-I4 ruling now states BD-149 reaches BD-354 through BD-144. Added the tests `no_debug_on_sealed` and `oracle_problem_season_bound`. The e2e logs the `OracleProblem` digest in `seal.jsonl` and asserts it is absent from `ActorPort`. | substantive |
| BD-149.1 | forl-world-1-8uwe | No `Debug` (derived or manual) on sealed or seed types, enforced by a compile_fail doctest; a planted manual impl fails (G07-I8 / E30). Added an AC item and a ruling entry that supersedes the stage-2 redacting reading. | substantive |
| BD-149.2 | forl-world-2-r3vl | Added the evaluator-side builder of BL-ORACLE's `OracleProblem`: §60.3 quoted, the K type from BD-140 and the edge to BD-166 (G08-I13). The field set is Guidance. Corrected the BD-138/BD-139 ids. Added an AC item for 510/704/702 `move_batch_over_cap` and the tests `oracle_problem_digest_bound`, `oracle_problem_no_seed_material` and `oracle_problem_not_on_port`. Wrote numbered e2e steps, `seal` lines with the digest and caller, 314 for an Actor-side path, and 919 for an undeclared solver budget. | substantive |
| BD-149.3 | forl-world-3-82b7 | Added the INV-SP-12 receipt check after the delivered fit, refusing 314 `planner_fitted_at_truth_theta` and refusing the battery (G07-I9). An undeclared DOE size refuses 715 `study_parameter_undeclared` (alias `study_value_undeclared`; G07-Q1, now binding). Added consumers through BD-149 (BD-157, BD-310, BD-301, BD-224), AC items, tests, numbered e2e steps and refusal/seal logging. | substantive |
| BD-151 | forl-g-sp05-5pje | Custody now says no `Debug` at all (G07-I8 / E30). Added the G-SR-TWIN:M2 reuse by BD-224/BD-330.3. Added a **principal activation register** for the seam later phases need (§66.4 "Re-run at principal activation"), covering the M1 CoA and G-WAR-03 principals, M3 `HA-FA-PERIOD-LOCK`, the M4 workforce approvers and the M5 capex and board principals. Activation fails closed without a scoped G-SP-05 `GateRunRef`. Added the tests `principal_rerun_scoped` and `principal_activation_requires_record` and an e2e `--principal <kind>` re-run mode (Guidance). | substantive |
| BD-152 | forl-g-sp01-gj43 | Applied the lead request: the verbatim acceptance and the G-SP-01 predicate now include INV-SP-13 (P1 S3 E33). Scope and AC cover INV-SP-01/03/05/13. Added the tests `inv_sp_13_derived_mass` and `planted_stored_mass_column`. | substantive |
| BD-153 | forl-g-sp03-u8cc | The `G-SP-03b:promoted` receipt records the fork engine version and build digest from BD-283's receipt, and BD-224 must match it (G10-I6); the mismatch handling is Guidance. Output to BD-224 extended and an AC item added. Added the test `engine_version_recorded` (runs on another build are excluded from p95), the engine fields in `gate` lines and refusal lines for 903/601. | substantive |
| BD-154 | forl-g-sp06-7unz | Refreshed the verbatim acceptance to "BET-SP-06 band" and noted the erratum. | marginal |
| BD-157 | forl-bet05-4rzk | Added the test `theta_star_fit_refused` (314 `planner_fitted_at_truth_theta`, `Fix::None`; G07-I9) and `doe_size_undeclared_715` (G07-Q1). Added an e2e step that asserts 314 and 705, refusal lines for 314/705/709/715/919 and a refusal-table row. Stale Guidance superseded. | substantive |
| BD-158 | forl-warfull-kyu5 | Added the crate-graph arm: forl-warrant deps stay exactly `types, registry, claim` with no K1→K1 forl-gym-contract edge, and the INV-WAR-3 doctests move to forl-vv `vv-m1` (G08-I8). A DC-SIS move refuses 401 `gym_sis_move` with `Fix::None`, mirrored by the BD-159.2 precheck (F1-I10). A G-WAR-01:M1 Fail now means M1 does not close (G08-I9). Recorded the `ObligationQueue` forl-store collection (G08-Q7) and refreshed the verbatim quote. Added AC items, tests, e2e commands (`--features full`, `forl-vv --features vv-m1 --doc inv_war_3`) and the crate-graph assertion. | substantive |
| BD-159 | forl-gym-4rne | Refusals now include 704 `avoidability_witness_missing` (exit 3, `RunSimulation`), the binding 711 reading (no expiry, or no author-declared trigger, where registry critical triggers do not count; G08-Q8a), 714 `lever_rung_unqualified` at freeze, 401 `gym_sis_move` and the 708-alias lint. Added the BD-354 path via BD-149 → BD-144 and BD-179 → BD-354 (held in br only), plus the BD-148 receipt contract. The sweep table, AC, tests and e2e step cover the new subcase lines. Stale note superseded. | substantive |
| BD-159.2 | forl-gym-2-j6wc | forl-gym maps gym-contract `AuthorityClass` into warrant-local inputs, because there is no warrant↔gym-contract edge (G08-I8). The precheck mirrors 401 `gym_sis_move` (F1-I10). Added the `ObligationQueue` delivered outside the wake budget and 411 `obligation_queue_overflow` (G08-Q7). Class-9 apply runs the 704 guard at apply, and `recon_run` ownership is BD-339.2's. Named the consumers through BD-159 (BD-344, BD-339.2, BD-161, BD-162). Added an AC item, tests (`gym_sis_move_401`, `obligation_overflow_411`, `authority_class_mapping`), refusal logging and failure modes. | substantive |
| BD-283 | forl-fork-s8fi | Added the engine receipt (G10-I6, binding): every `ForkSet` and every 903 writes one `forl.receipt.v1` record with the fork engine version and build digest, which BD-324, BD-153 and BD-224 read. The field name is Guidance. Added BD-224 as a consumer (built `from_actor`, never `PlantWorld`) and an AC item. Added the tests `engine_version_in_receipt`, `branch_isolation` and `entitlement_counts_retries`, plus `receipt.jsonl` and an e2e assertion. 903 is labelled §60.9's generic code and refused whole. | substantive |
| BD-305.2 | forl-identclock-2-wu10 | The IS-law arm now checks the liveness rule 715 `two_family_tilt` (G07-I10) in Background, AC, the test `two_family_tilt_715` and failure modes. Added the tests `receipt_records_lawkind` and `weighted_natural_pool_refused` (§25.9). Wrote numbered no-mock e2e steps and added `e2e`, `refusal` (702/506/109/715) and `study` (per-law weights, ESS) log lines. | substantive |
| BD-318 | forl-leverfreeze-0q8b | The G-SP-LEVER freeze refusal is 714 `lever_rung_unqualified` (exit 3, `SupplyInput { field: decision_only }`, raised by forl-world and forl-arena; G07-I11), named in the test, e2e, refusal log and table; superseded the stage-2 `NarrowClaim`. Added BD-197 (Sitrep `LeverRungMap`) as a consumer. Added the later-phase seam: every M2+ freeze, including §17's G-SP-LEVER rung promotions, runs this precheck and raises the same 714. | substantive |
| BD-322 | forl-replayrec-xsen | A transplanted receipt refuses 601 `receipt_transplanted` (exit 8, forl-vv, `RerunOnAdmittedCatalogue`; G07-I18), named in the test, table and ruling entry. Replay receipts carry no `ArenaSecret` or `seed_root` and seed types have no `Debug` (G07-I8); added the test `replay_receipt_no_seed_material`. Added refusal logging and an e2e write of `{gate,receipt,refusal}.jsonl`. | substantive |
| BD-324 | forl-forkqual-vtxc | `ForkBudgetReceipt` gains `engine`, the fork engine version and build digest copied from BD-283's receipt (G10-I6). Treating another build as another configuration (601) is Guidance. Noted that BD-153 records the version and BD-224 compares it. Extended an AC item and added the test `engine_bound_receipt`, `receipt` and `refusal` logging for 903/601, and the label "§60.9's generic work-budget code" for 903. | substantive |
| WP-M1-08 | forl-wp-m1-08-zd2 | Added BL-ORACLE's `OracleProblem` path (G08-I13) and the "budgeted clairvoyant" consequence (ordering arm unmet, so no publish; G08-Q8d). Added a sealed-truth and custody paragraph for the gym: `ActorPort` only, no `Debug`, G-SP-05 re-run at principal activation, ST receipts never pooled, 715 `two_family_tilt`. The refusal list gains the 704 subcases, the binding 711 reading, 401 `gym_sis_move`, 411 and the 314 θ\* subcase. Added the no-K1→K1 note (G08-I8). The G-WAR-01:M1 Fail now means M1 does not close, replacing "the plan states no separate fallback… (reported to the lead)" (G08-I9). E2E step 1 uses `--features full` and the forl-vv `vv-m1` doctests, step 3 asserts the `OracleProblem` digest and its absence from seats, and step 4 adds the 401 and second-711 fixtures. | substantive |

Totals: changed 23 (structural 0, substantive 22, marginal 1).

## Beads reviewed and left unchanged

| Ref | br id | Reason |
|---|---|---|
| BD-122 | forl-g-sp04-xnfc | Custody (`ArenaSecret`, `DesignId`-keyed `block_key`, commitments only) and leakage probes are already stated; the verbatim acceptance matches; no theme ruling targets it. |
| BD-141 | forl-widx-tk8r | `WorldIndex` axes, with the seed tree and `JobBudget` from BD-033 and `ArenaSecret` from BD-183, already match the producers; the acceptance matches. |
| BD-143 | forl-dr04-t2of | Already in forl-truth with no forl-integrity edge, and the M4 card replaces the diagnostic without a slot-schema change. This matches G07-I1, whose M0→M1→M4 path is now stated in BD-142, the slot owner. Custody and 314 are present. |
| BD-145 | forl-g-reg01-lsm3 | Custody and the 510 owner are stated; bitemporal regulation is outside the theme's contracts; the acceptance matches. |
| BD-146 | forl-events-44ph | Already carries the single §25.6 law with `LawKind`, the 3.15819291 / 0.90483742 / 0.57300959 known answer and the Bernoulli-year mutant. Its budgets (919/903) and seal keys match BD-148 and BD-305.2. |
| BD-150 | forl-synth-s1en | Confirmation uses fresh server-held blocks and no API returns a seed root. Every world passes the G-SP-LEVER precheck (BD-318) before a battery. Consistent. |
| BD-155 | forl-g-sp07-pako | Custody is stated (`DesignId`-keyed draws; the preregistration commits digests, never secrets); no theme contract changes. |
| BD-156 | forl-g-sp08-c7bk | Already uses the `block_key` derivation and server-held blocks; the 1/2/4/8 replay contract matches BD-159.1's INV-GYM-10. |
| BD-301 | forl-worldcards-djs6 | Custody is stated and its consumers (BD-149.3 via BD-149) match; no ruling targets it. |
| BD-302 | forl-rungadmit-wtqa | Already consumes BD-324's pre-admission fork budget with 903 refused whole, and feeds BD-318's G-SP-LEVER; nothing in the G10-I6 engine-version contract is required of rung admission. |
| BD-305 | forl-identclock-il2i | The integration bead already records G-CLK-AXIS with the IS-law arm and the mutant; the 715 liveness detail was added to its harness child BD-305.2. |
| BD-305.1 | forl-identclock-1-e256 | The IdentCert harness keeps the evaluator-side certificate, custody and 903/919. Consistent. |
| BD-306 | forl-hserec-viw5 | Custody (no `seed_root` getter, confirmation commitments only) and the leakage probes are stated; the G-HSE-03 in-season consumer (BD-373) is already named. |
| BD-310 | forl-surmarket-0510 | Custody and the converse leakage probe are stated. The G-MKT-06 receipt consumed by BD-283 and BD-324 matches their text. |
| BD-159.1 | forl-gym-1-48w8 | Already states forl-gym never imports forl-truth (INV-OWN-03), opening cash and origin telescoping, and INV-GYM-10. The changes to the parent and its sibling need nothing here. |

## Requests from P2_requests.md applied

- The lead row for BD-152 (INV-SP-13 in the verbatim quote) was applied. Marked `APPLIED T5_worlds_gym_1`.
- The lead row "any bead whose verbatim plan acceptance changed in P1": BD-152, BD-154 and BD-158 were refreshed, and
  the other 28 plan beads compared and match. Marked.
- The lead row on edges held in br only: the BD-144→BD-354 part was applied in BD-144, with BD-149 and BD-159 pointing
  to it. BD-179→BD-354 and BD-304→BD-159 belong to the slices owning BD-179 and BD-304. Marked with that scope.

## Requests appended to P2_requests.md (beads outside this slice)

| Ref | br id | Request |
|---|---|---|
| BD-341.2 | forl-coa-2-gsc0 | Re-run the G-SP-05 principal-twin arm for `HA-COA-RELEASE` at activation (scoped `GateRunRef`, fail-closed), and replace the sentence saying no G-SP-05 edge exists. Consider the edge BD-341.2 → BD-151. |
| BD-205 | forl-g-war03-2rpa | Run the same activation re-run for G-WAR-03's environment-run principals; G-WAR-03 stays Pending without it. Consider BD-205 → BD-151. |
| BD-243, BD-243.4 | forl-treas-fsl9, forl-treas-4-u1f5 | Same, for `HA-FA-PERIOD-LOCK` (M3). |
| BD-267.3 | forl-wf-3-saye | Same, for `HA-PSSR` and `HA-MOOC-CERT` (M4). |
| BD-269.2 | forl-w2-2-4t9b | Same, for `HA-CAPEX-APPROVE` and `HA-BOARD-RESOLUTION` (M5). |
| BD-183.1 | forl-arena-1-8it7 | At battery load, refuse 314 `planner_fitted_at_truth_theta` (G07-I9), with a test and a refusal line. The serving bead does not list it today. |
| BD-224 | forl-whatif-b30w | Add the test `engine_version_matches_bd153` and engine-version log fields (G10-I6); the producers now record the field. |

A request to BD-166 was considered and dropped: its Open question on how truth reaches BL-ORACLE is already resolved by G08-I13.

## Plan errors found (reported, not fixed)

- None new. Every earlier inconsistency this slice touches is already settled by a P1 erratum or ruling:
  - the §63.6 redacting `Debug` (E30);
  - §38.7/§38.8 `SamplingLawReceipt` at M1 (E29, G07-I7);
  - the §66.3 G-WAR-01 M1 fallback (G08-I9);
  - the BET-SP-6 alias;
  - INV-SP-13 in G-SP-01 (E33).
- Ownership gap, which is not a text error. §17.4 says "L1 (M2+; triggered by G-SP-LEVER, §24.3): conversion-indexed
  yield curves + hydrogen atom balance + WABT deactivation" for the HCU. No bead in this slice, and none found by
  search, owns the M2+ rung promotion that G-SP-LEVER triggers. BD-318 now states only the seam, that every later
  freeze runs the same precheck and the same 714.

## Questions for the lead

1. **§17.4 owner.** Who owns the M2+ rung promotions triggered by G-SP-LEVER, such as HCU L1? Should a later-phase
   bead (an M2 world or unitops bead) take an edge to BD-318 and BD-302 for them?
2. **G-SP-05 activation edges.** BD-151 now has the principal activation register. Should the activating beads
   (BD-341.2, BD-205, BD-243.4, BD-267.3, BD-269.2) take blocking edges to BD-151, or should the register stay a
   description-level seam that each bead's activation path checks at run time? None of these edges would form a cycle
   by phase order, but each needs a `br dep cycles` check.
3. **Engine-mismatch handling (G10-I6).** The ruling says the version "must equal" BD-153's, but not what happens on a
   mismatch. BD-153 and BD-324 carry Guidance: the fork limit does not apply, the claim stays Pending, and citing the
   receipt for another build is a 601 `gate_run_scope_mismatch`. Confirm, or name the binding refusal.
4. **`OracleProblem` fields (G08-I13).** The plan does not fix the type's fields. BD-149.2 gives the content as
   Guidance: the sealed trajectory of exogenous draws (prices, crude arrivals, events, weather), the true θ\* over the
   season horizon, and the season's solver budget. The digest is bound to battery, season, branch, truth commitment and
   budget. BD-140 owns the type, so confirm the field set there.
