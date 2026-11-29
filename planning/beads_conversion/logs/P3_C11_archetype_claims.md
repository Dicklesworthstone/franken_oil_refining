# P3 polish log: C11_archetype_claims (forl-archetype, forl-claim, forl-calib)

Reviewer: the bead polisher for slice C11. Reviewed: all 35 slice refs. Every description change went through
`planning/beads_conversion/desc_P3/<ref>.md` and `br update --description-file … --if-unchanged <updated_at>` (plus
`--acceptance-criteria` from `extract_ac.py` when the checklist changed). Edits were applied to each bead's current
text as re-read from `br`. Priority changes used `br update -p --if-unchanged`. No edges were added or removed.
`check_br.py --ids <slice refs>`: 0 errors, 30 descriptions checked, 0 failing. `br dep cycles --json`: empty.

## Beads changed

| Ref | br id | Change | Class |
|---|---|---|---|
| BD-188.2 | forl-arch-2-fi17 | Compile input manifest: one row per series read, with vintage, payload digest, `available` and compile step; the manifest digest is sealed into `archetype_id`. Hindcast compiles are now a binding reading (principle 8; §52.3 and §51.4 steps 3, 4, 6, 9): contemporaneous census, EIA-814 slate prior read at the cutoff (HC-13 scored window excluded), and a per-compile IMP-1 hook digest, so admission stays Pending until BD-134 has a matching run on split-clean inputs. BD-313 owns the check. Adds 4 tests, an e2e step, a log field, an AC item and an open-question note. | substantive |
| BD-188.1 | forl-arch-1-o8o3 | The seal hashes the manifest digest, and this bead owns the manifest type and the step-3 rows. The sealed `lane` is always `ArchetypeSimulated`. `SyntheticOnly` is a standing, not a fifth `EvidenceLane` (FE-23), and standing is a separate record. BD-313 is listed as a consumer (P2R R1-46 edge). Adds 2 tests (one `compile_fail`) and an AC item. | substantive |
| BD-188.3 | forl-arch-3-x5gm | Typed admission record (IMP-1 Admitted, Pending or Failed with the hook digest; G-SP-04 run; FCC; release). Quotes §51.7 verbatim: "admitted is not qualified", and BD-193 owns the predicate. Adds 2 tests and an AC item. | substantive |
| BD-188 | forl-arch-4hia | Integrates the split on hindcast inputs (manifest, IMP-1 per compile, BD-313 owner) and the §51.7 qualified definition with its owner. Output rows updated (BD-195 reads the predicate; BD-313 consumer). Adds a planted e2e arm, 2 tests, a log field and an AC item. | substantive |
| BD-193 | forl-hcw1-1eus | Before any replica, BD-313's split check runs on the bundle, the compile manifest and the IMP-1 input set. IMP-1 is per compile. A refused or Pending case counts as U under the interval rule, never dropped. Adds the calibration-overlap refusal. BD-193 is now the single owner of the standing record and the §51.7 qualified predicate; `SyntheticOnly` is a standing. Harness split (§60.3; R2-09 pattern): pure verdicts in `forl-archetype --test bd_193`, replicas in `forl-vv --features vv-m1 --test bd_193_replica`. Header, scope, inputs, outputs, 3 AC items, 9 tests, e2e steps, logging and DoD updated. | substantive |
| BD-195 | forl-dr10-wd1n | Replaced the stale "[U] … erratum proposed" text with §51.7 verbatim (P1 G09-I12 applied; P2R R1-38) and the five conditions. The predicate is read from BD-193, never re-derived. Adds 2 tests and resolves the [U] in Open questions. Priority p2 → p1: M1 exit dependency (BD-213 p0, whose other deps are p0/p1). | substantive |
| BD-049 | forl-freg-5ou | Two receipts and independence (§10.2, §10.3, §52.4; BD-014's "same TSA or shared trust root: not independent"). `TimeReceipt` gets its type home here (Guidance shape: `Rfc3161` on Utc, `SeasonLog` on Sim, typed per axis). `timestamp_policy` is derived, never caller-set: 902 on a new submission asserting it, while a WK0 label is recomputed and logged, never refused or edited. Erratum note updated (R2-04 applied). Adds 4 tests, an AC item and failure modes. | substantive |
| BD-050 | forl-g-fcst-uja | The counting rule's `policy(r)` is BD-049's computed value and is recomputed by the gate. Independence is required (distinct operator and different root). Exclusion reasons `same_tsa`, `shared_trust_root` and `policy_recompute_mismatch` are reasons only; no code is minted. Planted defects and an honest control added, plus 2 tests. The closing-evidence AC now cites `forl-vv --features vv-m0 --test bd_050_gate` (R2-09). | substantive |
| BD-194 | forl-anchor-phg7 | A single-policy battery refuses the 715 base key `unpaired_or_underpowered_comparison` (no `underpowered` subcase exists in §60.9; principle 2). Harness split: pure parts in `forl-archetype`, paired battery runs in `forl-vv --features vv-m1 --test bd_194_battery`. Adds 2 tests, an e2e step, failure modes, DoD and an AC item. | substantive |
| BD-239 | forl-hcw2-fmvf | Applies the same split to M2′ compile manifests and IMP-1 input sets. Per-archetype decisions extend BD-193's standing record (`SyntheticOnly` is a standing). Replicas run in `forl-vv --features vv-m2 --test bd_239_replica` (§60.4 "M2 (both branches)"). Adds 3 tests, an e2e step, DoD and an AC item. | substantive |
| BD-236 | forl-spec-kgyr | Layering: `forl-archetype` cannot import `forl-world`. The IW-30 machine is tested in `forl-world --test bd_236_iw30` and the composed season in `forl-vv --features vv-m2 --test bd_236_season`. Adds 2 tests, an e2e step, DoD and an AC item. | substantive |
| BD-237 | forl-rd-h62a | Layering finding: `forl-rulebook` and `forl-market` are undeclared deps, BL-LP is in `forl-baselines`, and `RecourseOption` is in `forl-capital` (M4). Fail-closed placement: the `RDConvert` class and the reversion declaration go in `forl-archetype`, and the composed scenarios in `forl-vv --features vv-m2 --test bd_237_stress`. Question for the lead below. Every listed test is kept and assigned to a target. Adds a dependency lint and an AC item. | substantive |
| BD-131 | forl-calib-osgl | New `single_fs_eproc_importer` test (`cargo tree -i fs-eproc`, with a planted second importer) and an AC item (INV-OWN-01). The derived-threshold test was already correct and is kept. | substantive |
| BD-132 | forl-scorem0-siwa | `timestamp_policy` is recomputed at scoring from the pinned receipts under BD-049's independence rule. A mismatch is withheld and logged. Adds test `policy_recomputed_at_scoring`. | substantive |
| BD-265 | forl-calib4-kx5a | Surface probes moved to `forl-vv --features vv-m4 --test bd_265_surfaces`, because `forl-calib` cannot import surface, render, CLI or MCP. Pipeline text fixed: resolution belongs to BD-132's forl-arena `forecast_ledger` (P1 G08-I33), not forl-calib. Adds an independence test. AC and DoD updated. | substantive |
| BD-287 | forl-calib4c-cwub | `surfaces_uncalibrated_until_pass` moved to `forl-vv --features vv-m4 --test bd_287_surfaces`. AC updated. | substantive |
| WP-M1-11 | forl-wp-m1-11-yul | Shared background and success criteria now state the split on compiler and IMP-1 inputs, the §51.7 definition with BD-193 as owner, and the harness placement. Adds 2 planted exits to the WP e2e. | marginal |
| WP-M2-04 | forl-wp-m2-04-e26 | Consistency with BD-239, BD-236 and BD-237: split on manifests and IMP-1, standing append, harness placement, and the `RecourseOption` question. | marginal |
| BD-048 | forl-rights-seh | Priority p1 → p0: blocks 13 p0 beads (BD-070.1, BD-073, BD-073.1–.3, BD-108, BD-292, BD-296, BD-312, BD-312.1–.3, BD-345). | structural |
| BD-051 | forl-imported-v80 | Priority p1 → p0: blocks BD-292 (p0, G-RET-01..03 M0 gate records), its only dependent. | structural |

## Beads reviewed and left unchanged

| Ref | br id | Reason |
|---|---|---|
| WP-M0-03 | forl-wp-m0-03-p4p | Children carry the changes. Epic text consistent with BD-046 to BD-051. |
| WP-M1-05 | forl-wp-m1-05-ewi | Fixed slots, 707, derived monitor threshold and the fs-eproc single importer are already stated as in BD-131. |
| WP-M2-06 | forl-wp-m2-06-i43 | The admitter is forl-calib's and built by BD-366 (R2-08); consistent. |
| BD-046 | forl-claim-gg2 | Four `EvidenceLane` variants kept apart from `EventObservationClass` (FE-23). `lane_set_empty` 208 and `TransferValidation::admits` are correct. bv's suggestion p0 → p2 is rejected: K0 core type in M0, ancestor of every claim bead. |
| BD-047 | forl-nl-g1j | NL rules, Retain-lane 202 raise site and fallbacks with their own lane label are consistent. |
| BD-191 | forl-cvc-wtys | Test packages ruled binding (P1 G09-I9). The card keeps `ArchetypeSimulated` permanently, consistent with BD-188.1. |
| BD-191.1 | forl-cvc-1-fda2 | Same as BD-191; the lane is permanent. |
| BD-191.2 | forl-cvc-2-ino2 | G-CVC-02 OC verified (n = 200, [170, 190]: 0.987 at 0.9; 0.0854 and 0.0808 at the edges). |
| BD-192 | forl-revslate-v8ao | Compile at `t_cut` (§51.4 step 4) is consistent with the manifest rule. No change needed. |
| BD-240 | forl-leader-eceu | `synthetic-truth` is §40.4's board flag spelling (plan text), not an `EvidenceLane` spelling error. Tests are in forl-arena. |
| BD-241 | forl-adopt-j84c | forl-arena tests. Confirmation-lane codes 705, 706 and 717 are consistent. |
| BD-266 | forl-bet19-dcob | p3 matches the M4 cohort (BD-268's deps are mostly p3). Tests are in forl-basis, per the owner crates. |
| BD-332 | forl-publicm2records-vp1k | forl-emissions test. Already applies 510 to HCW2 (P2R R1-45). |
| BD-366 | forl-xt09-4lvy | Single owner of the general `TransferValidation` admitter (R2-08), with 212 `holdout_not_independent` (R2-05). |
| BD-371 | forl-atlas-fr7t | Indexes admitted records only and never admits. Feature `transfer-atlas` matches §60.4's M4 row. |

## Plan errors found (reported, not fixed)

1. **§52.4 against §10.2.** §52.4: "labelled `timestamp_policy = TwoIndependentTsa` … the registration carries `timestamp_policy = SingleTsaPlusGit`." The §10.2 `ForecastRegistration` struct has no `timestamp_policy` field. It has only "`receipts: Vec<TimeReceipt>`, // Utc: RFC 3161 tokens from two TSAs; Sim: season-log sequence and digest". The beads now treat the policy as derived from the receipts and stored beside the record, never caller-set (BD-049, BD-050, BD-132).
2. **§32.2 and §60.4 against §72.7 BD-237.** `RecourseOption` is a §32.2 type (`StageGate { …, recourse: Vec<RecourseOption>, … }`), and its crate, `forl-capital`, first exists at M4 ("| M4 | integrity, capital, **workforce** (3) |"). The M2′ bead BD-237 must "Model reversion as RecourseOption with lead time and cost [U]".
3. **§60.9 against §51.4.** The 510 `scored_output_as_input` row reads "forl-archetype (HCW1 or HCW2 bundle digest) | §52.3: an HCW1 or HCW2 scored output offered as an input". §51.4 step 4 ("Imported receipts by site and month come from EIA-814") and step 9 (the IMP-1 hook and BD-134's market-rung inputs) feed compiler inputs that overlap §52.3's scored outputs ("stock draws, crack response, … slate shifts"). The plan does not say whether the split covers them. Applied under principle 8.
4. **§51.4 step 9 against step 3.** Step 9 says "BD-134 decides IMP-1 before the compiler exists, on capacity inputs derived by this formula … An archetype's IMP-1 admission is Pending until this step's emitted hook output has the same digest". Step 3 compiles hindcasts "from the union of the contemporaneous historical census vintages", so a hindcast compile's hook digest differs from the present-census one. The plan never says how a hindcast archetype becomes IMP-1-admitted. It stays Pending, and BD-134 was asked to run IMP-1 per compile (`P3_requests.md`).
5. **§60.3 against §66.4 and §66.5.** forl-archetype's deps are "flowsheet, assay, opt, claim". Yet it is named owner of G-M1-HINDCAST-W1, G-M1-ANCHOR-LIFT and G-M2PUB-HINDCAST, whose evidence needs forl-world replicas, forl-observe channels and forl-gym batteries. The forl-calib gate rows G-M4-CALIB-MECH and G-M4-CALIB-CLAIM likewise need forl-surface and forl-render. Resolved in the beads by moving those compositions to forl-vv per-phase harnesses (§60.3 "per-phase dev feature sets `vv-m0` … `vv-m6`").

## Questions for the lead

1. **`RecourseOption` at M2′ (BD-237).** Name its M2′ home. Options: a declaration record that forl-capital's type reads at M4 (the fail-closed placement now in the bead), an earlier forl-capital types slice, or moving the type to a K crate.
2. **Harness placement.** Confirm the extension of the P2R R2-09 pattern: pure verdicts in the owner crate, and compositions in forl-vv `vv-mN`. Targets: `bd_193_replica` and `bd_194_battery` (vv-m1); `bd_239_replica`, `bd_236_season` and `bd_237_stress` (vv-m2); `bd_265_surfaces` and `bd_287_surfaces` (vv-m4). Also confirm that M2′ uses `vv-m2` (§60.4 "M2 (both branches)").
3. **Principle-8 reading of the split.** Confirm the binding reading in BD-193 and BD-239: BD-313's check covers the bundle, the compile input manifest and the IMP-1 input set. A refused or IMP-1-Pending case counts as unscorable (U) under the P2R R1-44 interval rule.
4. **Qualification owner.** Confirm BD-193 as the single owner of the §51.7 predicate and the standing record. Confirm `SyntheticOnly` as a forl-archetype standing, not an `EvidenceLane` variant.

## Requests appended to `logs/P3_requests.md`

- BD-313: the split check accepts manifest and IMP-1 input-set rows, with planted HC-13 and HC-10 fixtures.
- BD-134: record the full input set; run IMP-1 per hindcast compile at the case cutoff on split-clean inputs.
- BD-213: cite BD-193 as the owner of the qualified predicate; `SyntheticOnly` is a standing.
- BD-326, BD-330.1, BD-334.3: list the new forl-vv harness targets under their feature sets.
