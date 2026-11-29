# P3 polish: C06_world_truth

Round P3, slice C06_world_truth: the 42 refs in `slices_p3.json`, covering forl-world, forl-truth, forl-scenario,
forl-observe and forl-plannermodel, plus the WP-M1-07 gates, forks, rung admission and the W2 company board.

**Focus.**
- Sealed truth: no `Debug` on seed-bearing types; the confirmation seed root stays server-side; `OracleProblem` is
  built evaluator-side under P2R R2-31; no planner closure reaches forl-truth; a θ\*-fitted planner refuses 314.
- Fork receipts carry the engine version, the 903 budget, rung admission and the BD-302.1 promotions.
- §60.3 layering for forl-world.

**Rulings applied.**
- BRIEF_P1_RULINGS principles 1–8.
- P1 S3 G07-I8 and I9, G08-I13; P1 S5 G13-I6; P1 erratum E30.
- P2R R2-28, R2-29, R2-30, R2-31, R2-13 and R2-14 (the lowest-home principle).
- The P2R lead decisions.

Grepping the rulings found nothing that this round's changes revert.

**Requests.**
- `P3_requests.md` had one row for this slice: the P3-C01_xtask row (BD-147 part). It is applied and marked
  `APPLIED P3-C06_world_truth`.
- Four request rows for beads outside the slice were appended.

**Where things are.**
- New descriptions: `desc_P3/<ref>.md`.
- Private helpers (`c06_dump.py`, `c06_all.py`, `c06_edit.py`, `c06_prio.py` and the `c06e/*.json` edit specs) are in
  the session scratchpad.
- All writes used `br update --if-unchanged`; no conflict occurred.

**Checks.**
- `check_br.py --ids <42 refs>`: 0 errors; 40 descriptions checked, 0 failing.
- `br dep cycles --json`: empty after the one new edge.

## Beads changed

Class convention:
- Priority-only changes are counted as `structural`, since they change graph scheduling and not requirements.
- A bead with both a description change and a priority change is counted once, under its description class.

| Ref | br id | Change | Class |
|---|---|---|---|
| BD-142 | forl-truth-ee90 | Adds the two θ commitments INV-SP-12 reads (§24.5 step 5). The θ_nom commitment is published beside the `PlannerDocument`; the θ\* commitment is evaluator-side only. This bead is their only producer; the evaluators raise 314. States that seed-bearing types (`SealedTruth`, the generator seed and stream handle, anything holding an RNG cursor or `SeedRef`) have no `Debug` and no `Serialize`. In confirmation the generator holds only a server-side `SeedRef`. States the §60.3 direct-deps rule (no stream, assay or warrant). Type-home note: `IdentCert` cannot live in forl-world, because it is named by forl-unitops (§16.2.6) and forl-truth; the home is a lead question. New tests: `theta_commitments_emitted`, `theta_star_commitment_evaluator_only`, `seed_bearing_no_debug`, `confirmation_seedref_only`; deps lint extended; new e2e step 5a; logging rule for the commitments. Two acceptance criteria added. | substantive |
| BD-144 | forl-observe-r7bv | §60.3 direct deps stated; the assay channel uses manifest `Value`s plus forl-truth's `AssayDelta`, with no forl-assay edge. Noise and delay stream handles and the pre-release buffer are seed-bearing (no `Debug`, no `Serialize`). New tests: `lookahead_registration` (510 `registration`: cutoff, late, already released under INV-RET-06; boundary), `no_debug_on_seed_bearing`, `direct_deps_match_60_3`. Acceptance criteria extended to the `registration` and `vintage_not_observed` subcases. | substantive |
| BD-147 | forl-pmodel-wsoe | Binding reading (principle 8): INV-OWN-03 counts dev-dependents, so no test target here may dev-depend on truth, observe, world or arena; truth-side readouts run in forl-world targets. Applied the P3-C01 request: cites BD-024's roster row `ADR-010` (an `xtask lint deps` extension, owner BD-147, M1, INV-OWN-03) and states the §69.7 exits (8/2/5/6, no `FORL-REF`); 314 remains the evaluator's refusal. New tests `no_dev_path_to_truth` and `adr010_lint_exits_69_7`; two acceptance criteria. | substantive |
| BD-157 | forl-bet05-4rzk | Test target moved from `-p forl-plannermodel --test bd_157` to `-p forl-world --test bd_157`, since the trusted-side gap needs truth and a plannermodel test target may not dev-depend on it (INV-OWN-03). The θ commitments are listed as an input. New test `planner_test_target_has_no_truth_path`. Closing-evidence acceptance criterion updated. | substantive |
| BD-149 | forl-world-t94p | New layering paragraph listing §60.3's forl-world deps. No stream, assay, warrant, balance, unitops or capital import: `OriginVec` merges and C0 audits arrive through flowsheet/tankage results, and the warrant mirror is BD-159.2's. Records the §24.2 `FlowsheetRef` vs §60.3 inconsistency, with an interim declared-edge reading (G13-I6 pattern) and a lead question. `Snapshot` (it holds RNG cursors) is made binding in the no-Debug doctest, superseding the stage-2 Guidance. New `world_direct_deps_match_60_3` lint test; one acceptance criterion. | substantive |
| BD-149.1 | forl-world-1-8uwe | Confirmation `SeedRef` is resolved only in forl-arena's `ScenarioVaultRegion` and is seed-bearing (no `Debug`, no `Serialize`). Explains why two `BatteryId`s with the same design and seed blocks draw identically (§40.2 / BD-140). The θ_nom commitment goes into the world-digest inputs; the θ\* commitment does not. Tests split out and extended: `design_keyed_draws`, `confirmation_seedref_server_side`, `theta_star_commitment_not_in_world_digest`, `manifest_component_missing_506`, `build_budget_undeclared_919`. The e2e becomes 7 asserted steps with exit codes. | substantive |
| BD-149.2 | forl-world-2-r3vl | Moves the R2-31 digest binding (BatteryId, SeasonId, BranchId, truth commitment, budget) from Guidance into binding text; field names stay Guidance. The n-ary merge is done inside the flowsheet/tankage steps (no stream or balance import). New tests: `oracle_problem_confirmation_in_process` (no bytes in the RPC `ActorPort` transcript), `oracle_problem_no_debug`. | substantive |
| BD-149.3 | forl-world-3-82b7 | θ_nom commitment published with the document and bound into its digest inputs; θ\* commitment evaluator-only. Card evaluation goes through the flowsheet step (no unitops or assay import). New test `theta_nom_commitment_published`. | substantive |
| BD-283 | forl-fork-s8fi | R2-30 made binding: a receipt cited for another engine build refuses 601 `gate_run_scope_mismatch` (fix `RerunOnAdmittedCatalogue`). Branches inherit the parent `EmulatorPin`; a branch rung change refuses 106 (INV-SP-09). The receipt records the pin digest and the `RungAdmission` ids; admission is a run-time input, because BD-302 runs after this bead. A fork of a season pinned before a BD-302.1 promotion keeps the old rungs, and promoted rungs need re-measurement. New tests: `engine_mismatch_601`, `branch_inherits_emulator_pin`, `receipt_records_pin_and_admissions`, `pre_promotion_fork_keeps_rungs`. E2e steps 6–9; 106 and 601 refusal rows; refusal logging fields; one acceptance criterion extended and one added. | substantive |
| BD-324 | forl-forkqual-vtxc | Fix `RerunOnAdmittedCatalogue` named. The configuration digest includes the `EmulatorPin`, so a later or promoted rung is a new configuration, re-run by BD-302.1 test 5. New test `rung_map_bound_receipt`; refusal row updated. | substantive |
| BD-153 | forl-g-sp03-u8cc | The `G-SP-03b:promoted` configuration digest includes the `EmulatorPin` and `RungAdmission` ids; a BD-302.1-promoted configuration is not covered (601). New test `config_digest_binds_rungs`. | substantive |
| BD-302 | forl-rungadmit-wtqa | Test 5's `CostReceipt` records the BD-324 receipt digest, the engine version and build digest, and the configuration digest. Borrowed cost evidence for another build or rung map refuses 601 and gives `AvailableNotAdmitted`. BD-283 is a run-time consumer (no edge, since the order runs the other way). New test `test5_receipt_scope`; refusal row updated. | substantive |
| BD-302.1 | forl-wp-m2-01-hq8.1 | Test 5 re-runs BD-324's protocol on the candidate configuration (the L1 card in the `EmulatorPin`) with BD-283's engine and records the version; citing the M1 receipts refuses 601. Forks of pre-admission seasons keep L0; named worlds pick up the promotion only in a new `WorldVersion`. New tests `test5_m1_receipt_refused_601` and `fork_of_prepromotion_season`; 601 and 903 refusal rows; one acceptance criterion. | substantive |
| BD-150 | forl-synth-s1en | A `lever_rung_map` change (a later admission or a BD-302.1 promotion) mints a new version with a change-log entry; old seasons keep their rungs. G-SP-LEVER precheck runs per version. New test `rung_map_change_bumps_version`. | substantive |
| BD-148 | forl-scen-y3nm | The e2e no longer runs "over BD-146's hazard processes on a fixture flowsheet": forl-scenario's §60.3 deps are gym-contract and runtime, so the laws are fixture data in `tests/fixtures/bd_148/`. A layering bullet is added (no events import; no RNG passed to K). New test `direct_deps_match_60_3`. BD-151 is listed as a consumer. | substantive |
| BD-143 | forl-dr04-t2of | Binding reading (principle 8): the sealed per-circuit flag is evaluator-side only, and any Actor-visible CVC integrity value is computed from Actor-visible inputs, otherwise G-SR-TWIN fails. The CVC rank engine is BD-191.1 (later WP), so `cvc_rank_independent` becomes a run-time input recorded `Pending` until BD-191.1 runs it (request row). New test `flag_twin_invisible`; e2e step 4a; one acceptance criterion. | substantive |
| BD-269.1 | forl-w2-1-28hi | Input citation corrected: `CapitalEntityGraph` and the §31.12 waterfall belong to forl-treasury BD-243.1 (reached through BD-247 → BD-243, BD-243.4), not BD-264. BD-264 supplies the CapitalAllocator seat logic and is not a forl-world import. New test `world_has_no_capital_edge`. | substantive |
| BD-305.1 | forl-identclock-1-e256 | The computation is in forl-world, but the certificate types must live at K3 or below (named by `TruthParams` and `UnitCard.ident`); lead question. Seal: only the `IdentVerdict` (the `LeverRungMap.ident` field type, §24.3) and the gate record leave the trusted side. New tests `identcert_type_home_below_world` and `certificate_not_actor_visible`; one acceptance criterion. Priority P1 → P0 (blocks P0 BD-318 through BD-305). | substantive |
| BD-151 | forl-g-sp05-5pje | New blocking edge BD-151 → BD-148: the seal suite formats BD-148's seed-tree node and stream key. New tests: `seed_bearing_debug_suite` (every seed-bearing type in the WP), `planner_closures_exclude_truth` (plannermodel normal, build and dev edges; baselines; whatif), `theta_star_commitment_not_in_transcript`. Input line added. | structural |
| BD-310 | forl-surmarket-0510 | Priority P2 → P0. It blocks the P0 fork engine BD-283 and BD-324 (Day clock only after a G-MKT-06 Pass). | structural |
| BD-122 | forl-g-sp04-xnfc | Priority P1 → P0. It blocks P0 BD-301, BD-185 and BD-188 with its children BD-188.1–.3. | structural |
| BD-145 | forl-g-reg01-lsm3 | Priority P1 → P0. It blocks P0 BD-318. | structural |
| BD-305 | forl-identclock-il2i | Priority P1 → P0. It blocks P0 BD-318 and the BD-187 Q001 chain. | structural |
| BD-305.2 | forl-identclock-2-wu10 | Priority P1 → P0. Its parent BD-305 is now P0. | structural |
| BD-156 | forl-g-sp08-c7bk | Priority P1 → P0. It blocks P0 BD-322. | structural |
| BD-301 | forl-worldcards-djs6 | Priority P1 → P0. It blocks the P0 first-claim bead BD-185 (forl-claim1-mxwg). | structural |
| BD-155 | forl-g-sp07-pako | Priority P2 → P1. It blocks BD-328 (P1, M2 oracle slice). | structural |
| BD-141 | forl-widx-tk8r | Clarifies that the `StreamKey` type is BD-140's (forl-gym-contract): this bead adds the key-path encoding and tests and never redeclares it. forl-runtime and forl-clock are dev-dependencies of the test target only, with no S0 → S1 normal or build edge. | marginal |
| BD-318 | forl-leverfreeze-0q8b | Test name typo `ratemap_actor_safe` → `leverrungmap_actor_safe` (same test; the rename is noted). States that the `ident` field is the `IdentVerdict` alone (§24.3). | marginal |

## Priorities

- **Inversion rule.** `bv --robot-priority` lists only its top 10. The one slice bead in it was BD-149 (P0 → P2
  suggested, because it "blocks 2 other items"). I rejected it: the same output marks BD-149 "zero slack on critical
  chain", and BD-149 is the plan's P0 world engine under BD-159 and every WP-M1-07 gate. The other changes come from
  an inversion scan: a slice bead at a lower priority than a non-exit bead it blocks is raised to that bead's priority.
- **Exit-only blockers keep their plan priority.** BD-154 (P1), BD-157 (P2), BD-269 and BD-269.5 (P3), and BD-335
  (P2) block only the M1 or M5 exit sink, which depends on nearly everything in its phase.
- **Description headers unchanged.** A header's "Plan priority" still records the plan's value.
- **Inversions outside the slice.** BD-135 and BD-137 (P1, blocking BD-310 at P0) are filed as a request row.

## Beads reviewed and left unchanged

- WP-M1-07: the epic lists the WP refusal surface (314 both subcases, 601, 714, 715, 903) and the owner set; its
  children carry the details.
- WP-M5-01: the M5 epic header, refusals (510 `registration`, 601, 704, 715, 821, 902) and children are consistent;
  M5 priority kept.
- BD-152: G-SP-01 conservation uses the 101/102 and 903/917/919 codes correctly; no seal or layering surface.
- BD-154: G-SP-06 clock invariance; the 109/903/919/944 codes and the 715 study rule are consistent; the fork budget is
  cited, not redefined.
- BD-171: G-GYM-06 causality and leakage already covers 314 `sealed_truth_access`, 510, 703, 715 and 717.
- BD-247: the two-site W2 fixture is behind a feature, unscored (FE-10); its edges to BD-149 and BD-243/BD-243.4 match
  the treasury ownership that BD-269.1 now cites.
- BD-269: the W2 epic's refusals (301, 314, 506, 703, 704, 705) and child order are consistent; the last child keeps
  the gates.
- BD-269.2: capital `scored` (FE-26) with 309/716/718/801/919; it lives in forl-capital, so no forl-world layering
  issue.
- BD-269.3: BET-20 `StudyDecl` and the dev pilot; the 705/715/717/919 subcases are correct.
- BD-269.4: KILL-GYM-SEAT swap harness on BD-247's fixture; 715 subcases correct.
- BD-269.5: G-M5-W2 confirmation run; 704/705/706/712 correct; the fresh-block rule holds.
- BD-322: G-SUB-REPLAY already refuses 601 `receipt_transplanted` and carries 605/901/904/919.
- BD-335: the G-M5-ADOPT shared denominator; its 505/506/510/919 subcases are correct.

## Plan errors (reported, not fixed)

1. **§24.2 vs §60.3, the forl-world graph type.**
   - §24.2 has `pub graph: FlowsheetRef, // forl-flowsheet: one typed graph incl. H2, SRU, steam, fuel gas, docks (§13)`
     inside `PlantWorld`.
   - §60.3's forl-world row lists "truth, observe, events, plannermodel, clock, tankage, market, contract, rulebook,
     gym-contract, **emissions**, lab; treasury (M3 `books`), **workforce (M4 `workforce`)**, **integrity (M4
     `workforce`; …)**". There is no `flowsheet`.
   - BD-149 carries an interim reading: declare the E → K edge in `registries/crates.toml`, as G13-I6 did for
     `integrity`.
2. **§25.x runner step 4 vs §60.3.**
   - Step 4 says the runner applies the items: "An inflow merge is n-ary in canonical order with a single `OriginVec`
     truncation after aggregation (DR-X4-5; FE-01)."
   - `OriginVec` is forl-stream's (K1), which is not in forl-world's row.
   - The beads read this as performed inside the flowsheet and tankage steps the runner calls. If the lead means the
     runner itself, forl-world needs a `stream` edge erratum.
3. **§24.7 names no crate for `IdentCert`.** The type is named by `UnitCard.ident: Option<IdentCert>` (§16.2.6, forl-unitops
   K3) and by `TruthParams.identifiability: Vec<IdentCert>` (§24.2, forl-truth E). §60.3 assigns its computation
   through forl-world (BD-305.1). The home must be at K3 or below; no §60.3 row lists it.

## Questions for the lead

1. **forl-world → forl-flowsheet.** Declare the edge (an erratum adding `flowsheet` to forl-world's §60.3 row), or
   route `PlantWorld.graph` through forl-truth and type it there? BD-149 assumes the edge for now.
2. **`IdentCert` / `IdentVerdict` type home.** Candidates:
   - forl-gym-contract (K1). It already hosts the evaluator-only `OracleProblem`; under the R2-13/R2-14 lowest-home
     principle it is nameable by forl-unitops, forl-world and forl-observe. forl-truth would name it through a declared
     edge or a forl-unitops re-export.
   - forl-unitops (K3), the lowest current user.

   Its fields (`TestRunKind`, `TestExecutionRef`, `ChannelId`) constrain which crate works. BD-142, BD-305.1 and
   (requested) BD-111 carry `[U]`-style notes.
3. **Meaning of "K1 crates".** The focus line "forl-world must not reach into the K1 crates" is read as the K1 crates
   absent from forl-world's §60.3 row (forl-stream, forl-assay, forl-warrant). forl-world keeps its listed K1 edges
   (contract, rulebook, gym-contract). Is that the intended scope, or should forl-world also drop its direct edges to
   contract, rulebook and gym-contract?
4. **Hazard laws reaching forl-scenario.** BD-146 says it "exposes them exactly" to forl-scenario, which has no
   `events` edge in §60.3. The request asks BD-146 to export them as K data. Confirm, or add `events` to
   forl-scenario's row instead.

## Request rows appended to `P3_requests.md`

- BD-191.1 (forl-cvc-1-fda2): the INV-CVC-02 test `integrity_column_not_ranked` on BD-143's fixtures.
- BD-135, BD-137 (forl-calmkt-2n70, forl-g-mkt02-tqgk): P1 → P0 (inversion under BD-310).
- BD-146 (forl-events-44ph): export hazard laws as data forl-scenario can name, plus a known-answer test.
- BD-111 (forl-unitops-2e00): the `IdentCert` type-home note, `[U]` until ruled.
