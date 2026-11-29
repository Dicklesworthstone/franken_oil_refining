# P2 polish log: T2_data_public_2 (public products from M0 to M2-PUBLIC)

Round P2, slice T2_data_public_2: 47 beads reviewed (WP-M0-06, WP-M0-09, WP-M1-11 and WP-M2-04 with their beads); 47
changed, 0 unchanged.

Every description write went through `br update <id> --description-file desc_P2/<ref>.md --if-unchanged
<updated_at>`, after a check that the live description still equalled the dumped base. Where the `## Acceptance
Criteria` checklist changed (BD-072, BD-352, BD-237), the write also passed `--acceptance-criteria "$(python3
planning/beads_conversion/extract_ac.py <file>)"`. WP-M1-11's acceptance field holds its `## Success Criteria`, so its
write passed that section's text. WP-M0-06 and WP-M2-04 have empty acceptance fields, and they were left empty. There
were no conflicts.

New descriptions are in `planning/beads_conversion/desc_P2/<ref>.md`. The private helpers are all named `t2dp2_*` and
live in the session scratchpad: `t2dp2_lib.py`, `t2dp2_push.py`, `t2dp2_dump.py`, `t2dp2_anc.py`, `t2dp2_rows.py`,
`t2dp2_acc_check.py`, `t2dp2_graph.py` and the per-bead edit scripts `t2dp2_e_*.py`.

Final checks:
- `check_br.py --ids <47 refs>` reports `errors: 0` and `descriptions: checked 43, failing 0`. The remaining
  warnings for slice beads are the pre-existing parent→child and §72.2 br-only edges.
- `br dep cycles --json` reports `count: 0` after every edge added.
- Every plan bead's "Plan acceptance (verbatim)" quote equals `plan_tool.py card` (32 of 32).
- The verbatim gate and kill rows match the cards. Three beads quote the plan cell split across bullets; the content is
  verbatim and no requirement is lost:
  - BD-297: GRD-PUB-03's audit paragraph is abridged around its quoted sentences, and the bead says so.
  - BD-236: the G-M2PUB-SPEC predicate.
  - BD-332: the G-VV-RGV-01/02 planted and honest cells.

## Theme findings (what was made consistent)

1. **Crosswalk rules (§50.4 (a), (b) and §66.3, post-P1).** "a typed exception is recorded, signed and listed but is
   not a match: the arm passes only on matched counts". The rule now holds the same way at each step:
   - BD-072's statistics and tests;
   - BD-070's join (AER out until §50.5's owner ruling) and BD-071's census states (`CensusUnmatched`);
   - BD-073.1's fallback matched subset;
   - BD-188 and BD-188.1 step 1 (only `Matched` sites compile; an `Open` item blocks);
   - BD-238's export (matched sites only, plus a required `CoverageStatement`; typed exceptions are listed there,
     never published as matched rows);
   - BD-332's RGV-01 fleet;
   - the WP-M0-06, WP-M1-11 and WP-M2-04 criteria.

   The OC for arm (e) is declared in the `StudyDecl`, with n = actual automatic matches (715 otherwise).
2. **Fidelity families (§66.3 G-M0-FIDELITY 3b).** BD-078 and BD-076 carry "a digest-sealed blind holdout for every
   M0-core family: a pinned partition for static… and a withheld prior vintage for families that publish during M0".
   They also carry the OC sentence (715 `operating_characteristic_undeclared` when it is missing).
3. **Hindcast waves.**
   - HCW1 (BD-193, BD-313):
     - pass at ≥ 6 of 7, OC 0.850 / 0.063, with HC-02 and HC-20 in Wave 1;
     - KILL-M1-ARCH fires at ≥ 3 of 7 and carries the `kill_m1_arch_fallback_acceptance` arms;
     - the split check is 510 `scored_output_as_input`, raised by forl-archetype;
     - a hindcast without a cutoff refuses 713.
   - HCW2 (BD-239):
     - pass at ≥ 14 of 18, OC 0.972 / 0.716 / 0.015;
     - the §52.3 Wave-2 table is now in the bead;
     - BD-313's bundle contract and split check are reused;
     - preregistration values are under 715 `study_parameter_undeclared`;
     - the verifier and trust root are stated.
   - WP-M1-11 had a stale KILL-CVC line: "KILL-CVC fires when the CI upper bound is ≤ 0". It now follows the P1
     ruling S4 G09-I2 and the applied §52.2 step 4: the point lift decides the kill and the CI decides the gate.
4. **Lookahead refusal 510.** The subcases are now the same everywhere they are used: `observation`, `registration`,
   `vintage_not_observed`, `threshold_changed_after_fit` and `scored_output_as_input`.
5. **Publication rights gates.** G-DATA-GUARD-01's Fail column is "no public artifact ships", but no phase-level or
   §72.7 edge put the M0 guard record before the later public products. P2 added these blocking edges:
   - BD-189, BD-190, BD-191 and BD-193 (M1) → BD-297;
   - BD-238 and BD-240 (M2′) → BD-297.

   BD-236, BD-239 and BD-332 now reach BD-297 through BD-190 and BD-238. Each of these beads says so, and BD-297's
   Outputs lists them. BD-352's activation needs a verified rights receipt.
6. **Public-release receipts.** Every public projection writes one `forl.receipt.v1` record that cites BD-297's
   `GateRunRef`. This covers the M0 atlas `Published` record, the §52.6 views, BD-189/190/191 projections, BD-193
   result exports, BD-238's export, BD-236 cards, BD-332 records and BD-240's dev lane. The receipt shape is marked
   Guidance where the plan gives none.
7. **Tests and logging.**
   - Every bead's e2e script now asserts the exit code and the refusal code for each planted step.
   - Each bead has the `e2e` and `refusal` §72.3 profiles, plus `study`, `gate`, `receipt`, `seal`, `human` or `perf`
     where its plan profile calls for them.
   - Tests were renamed to the §60.9 key, for example `operating_characteristic_undeclared_715`.

## Changed beads

| Ref | br id | Change summary | Class |
|---|---|---|---|
| WP-M0-06 | forl-wp-m0-06-bct | Deps, BD-073.4 and the guard's src dependency. Public-release receipts and the granted-input census. Strict crosswalk Success Criteria (a)/(b) with the OC. Fidelity 3b and its OC. New criteria and e2e exits. Lists the later public products that now block on BD-297. | substantive |
| BD-070 | forl-xwalk-frv | AER removed from the join until §50.5. Inputs with br ids. Outputs BD-073.1–.3, BD-071 and BD-188/238. Strict gate text, 3 tests, e2e exits; stale open questions cleaned. | substantive |
| BD-071 | forl-census-0vj | `CensusDisagreement` → `CensusUnmatched` (§50.2 enum). Output note, e2e exits, ingest/e2e/refusal/human logging, 2 tests. Rulings updated; the granted-input erratum is still pending in the plan. | substantive |
| BD-072 | forl-g-xwalk-l4u | §66.3 row with the OC; §50.4 (a)/(b) strict text with AER. BD-086 as a br-only input (P2 request). Fallback output to BD-238; BD-188 takes matched sites only. Statistics rewritten, 5 tests renamed or added, e2e exits, e2e/refusal/study logging. AC changed. | substantive |
| BD-073 | forl-pubtab-ffd | §60.3 row quote. `Published`-record receipt (Guidance). BD-073.4 note. Outputs BD-188.1–.3 and BD-297.1–.2. e2e exits; src resolved. | substantive |
| BD-073.1 | forl-pubtab-1-frvg | e2e exits: 513 GRD-PUB-06 for a `ReconstructedLatest` value shown as observed, the fallback matched subset, 919. | marginal |
| BD-073.2 | forl-pubtab-2-7lr2 | e2e refusal-record details; G04-I3 applied. | marginal |
| BD-073.3 | forl-pubtab-3-pv6j | NOAA-20 only at M0 (G04-I7). Test `noaa20_only_at_m0`; 506. | substantive |
| BD-073.4 | forl-wp-m0-06-bct.1 | §60.3 quote, e2e exit codes and logging; errata applied. | marginal |
| BD-074 | forl-livedep-cgz | Corrected outputs: BD-297.1/.2 keep already-published aggregates in the matrix; BD-352 added. Receipt Guidance, e2e exits. | substantive |
| BD-075 | forl-reader-9eq | e2e exits; e2e and human logging. | marginal |
| BD-076 | forl-blind-gl0 | 3b for every family. TSA verification rule (lead decision). Protocol cites BD-078's StudyDecl OC (715). Statistics, 3 tests, e2e exits, seal/forecast/e2e/human logging. | substantive |
| BD-077 | forl-extrev-3rv | §72.2 rule 6 → rule 10 (no personal data). Related edge to BD-104 explained. Statistics wording, e2e exits and logging. | marginal |
| BD-078 | forl-g-fid-igl | Verbatim §66.3 row refreshed (3b, OC). BD-086 as a br-only input (P2 request). Statistics; test renamed plus 3 added. e2e exits; study/e2e/refusal logging. | substantive |
| BD-297 | forl-pubrec-g6r | GRD-PUB-01..06 verbatim (03 abridged, said so). BD-086 br-only (P2 request). Outputs list every later public product that now blocks on it. Statistics as a fixed corpus plus a lead question. e2e exits; e2e and receipt logging. | substantive |
| BD-297.1 | forl-pubrec-1-v1cp | BD-074 input (blocking) with Guidance on use. e2e exits; stale 903 nuance closed. | marginal |
| BD-297.2 | forl-pubrec-2-tlqt | e2e exits per case; logging. | marginal |
| BD-352 | forl-pubviews-m44 | §52.6 delivery quote. Activation requires a verified rights receipt (`ReceiptUnverified`). Public-release receipt. BD-312.4 br id and BD-074 input. New AC item and tests; acceptance quote refreshed. AC changed. | substantive |
| WP-M0-09 | forl-wp-m0-09-zpe | BD-249.1–.4 note, e2e exit step, e2e logging. | marginal |
| BD-094 | forl-sp03-qqsa | e2e exits (an invalid stubbed run mints no code); logging. | marginal |
| BD-095 | forl-spfspd-82hl | e2e exits; logging. | marginal |
| BD-096 | forl-spclar-trph | e2e exits (935, 931–933 misses, 505); logging. | marginal |
| BD-097 | forl-spadr-ssea | Outputs BD-249.1–.4 and the both-receipts rule (§72.2 rule 6). e2e exits; logging. | marginal |
| WP-M1-11 | forl-wp-m1-11-yul | KILL-CVC line fixed to the point-lift rule (G09-I2; §52.2 post-P1). Added: BD-297 edges, crosswalk scope, θ refusal codes, registration refusals (510/713/715), HCW1 OC and fallback-acceptance arms, G-CVC-02 OC, e2e exits, receipt profile. AC (Success Criteria) rewritten. | substantive |
| BD-188 | forl-arch-4hia | §51.4 step 1 crosswalk admission (matched only; typed exceptions excluded; fallback). Liveness codes 212/510 (G09-I10, now in §60.9). IMP-1 hook ruling G09-I5. e2e exits; stale [U] and "plan inconsistency" notes resolved. | substantive |
| BD-188.1 | forl-arch-1-o8o3 | Step 1 strict "matched". Tests `unmatched_site_not_admitted` and `open_review_item_blocks_site`. e2e exits (212, 510, 919). Erratum marked applied. | substantive |
| BD-188.2 | forl-arch-2-fi17 | e2e exits (510 `observation` and `vintage_not_observed`); IMP-1 hook digest check step; 919. | marginal |
| BD-188.3 | forl-arch-3-x5gm | e2e: matched sites only, hook-digest Pending, PADD 5 swap, held-out never used to calibrate (§51.6), 919. | marginal |
| BD-189 | forl-pubarch-17bg | New blocking edge → BD-297. §60.3 crate row post-P1 (deps add `src`). GRD-PUB-04 row. e2e exits (202, 513, 919, banner on a composite) and receipt step; refusal and receipt logging. | structural |
| BD-190 | forl-spectag-2vf3 | New blocking edge → BD-297. e2e exits (513, 202, Tier-C-only, 919) and receipt per atlas revision; refusal logging. | structural |
| BD-191 | forl-cvc-wtys | New blocking edge → BD-297. G-CVC-02 verbatim row refreshed with the §66.9 OC (G09-I7 erratum applied). Receipt step, e2e exits (513, 112, 314, 715, 919); refusal and receipt logging. | structural |
| BD-191.1 | forl-cvc-1-fda2 | e2e exits for every planted refusal in its table. | marginal |
| BD-191.2 | forl-cvc-2-ino2 | `oc_undeclared_715` → `operating_characteristic_undeclared_715`; `parcel_count_below_200_715`. e2e exits; e2e, refusal and study logging. | marginal |
| BD-192 | forl-revslate-v8ao | Added §70.17 KILL-CVC row and the post-P1 §52.2 step 4 verbatim; erratum marked applied. Test rename. e2e exits (715 ×3, 510, 112, 919); e2e and refusal logging. | substantive |
| BD-193 | forl-hcw1-1eus | New blocking edge → BD-297; input line added. Earlier this round: cutoff/713/510 split check, 715 rules, Pending denominator Guidance, KILL-M1-ARCH row and fallback erratum, 6 tests, e2e exits, logging. | structural |
| BD-194 | forl-anchor-phg7 | Test rename; `single_policy_battery_refused`. e2e exits (715, 202, 919); e2e and refusal logging. OC [U] tied to G09-I7. | marginal |
| BD-195 | forl-dr10-wd1n | §69.6 DR-10 row post-P1 (506 `m2prime_count`) quoted. e2e exits (506, 919, zero qualified); e2e, refusal and human-profile logging. | marginal |
| BD-313 | forl-hcwinputs-6ks8 | Erratum applied (row quote). Raise site is forl-archetype (forl-public never emits). Cutoff/713. Output to BD-239's Wave-2 contract seam. Split tests, e2e exits, logging. Lead question on the raise-site edge. | substantive |
| WP-M2-04 | forl-wp-m2-04-e26 | BD-072/BD-297 edges in the critical path. HCW2 contract, 510/713/715 and the denominator Guidance. Crosswalk product rules and Tier-B reading. GRD-PUB-04 and receipts. Three new Success Criteria; e2e exits; e2e/refusal/receipt profiles. | substantive |
| BD-236 | forl-spec-kgyr | Crosswalk and guard ancestry note; public projection through the guard with a receipt. e2e exits (209, 213, 212, 926, 919, Pending); refusal logging. | marginal |
| BD-237 | forl-rd-h62a | BTC [U] quote refreshed in the AC item and Provenance. §32.4/F.14 mirror (G11-I4 erratum). e2e exits. AC changed. | substantive |
| BD-238 | forl-fleet-w4y5 | New blocking edge → BD-297. §49.3 reading of the OPEN-OWN-04 default (raw Tier-B bytes and derived parameters refuse 513; B-attribution values with notices export, as at M0). Strict crosswalk scope and fallback with a required `CoverageStatement`. AER not exported. Export receipt; 7 tests; e2e exits; refusal and receipt logging; lead question. | structural |
| BD-239 | forl-hcw2-fmvf | §52.3 Wave-2 table. BD-313 bundle contract and split (510 `scored_output_as_input`). 715 preregistration values. Fixed-18 Pending rule (Guidance). M2′ failing rule required in the `StudyDecl` (none invented). Fallback-acceptance arms, verifier and trust root, 8 tests, e2e exits, e2e/refusal logging, lead questions. | substantive |
| BD-240 | forl-leader-eceu | New blocking edge → BD-297 (GRD-PUB-04; the public dev lane). e2e exits (714, 802, 712, 719, 314, 513, 919); e2e, refusal and receipt logging. | structural |
| BD-241 | forl-adopt-j84c | §40.7/§40.8 inconsistency resolved (G11-I7 erratum applied; G11-Q5). e2e exits; e2e, refusal and study logging. | marginal |
| BD-332 | forl-publicm2records-vp1k | Matched-set fleet and guard ancestry through BD-238. 510 `scored_output_as_input` through BD-239. 3 tests; e2e exits (510 ×3, 812, 508, 513, 919); e2e, refusal and receipt logging. | substantive |
| BD-374 | forl-speccards-d3x5 | Exit verdict rule cites the new observed §70.17 row (G11-I5 erratum applied). e2e exits (209, 926, input validation, 919); refusal logging. | marginal |

Totals: changed 47; structural 6 (BD-189, BD-190, BD-191, BD-193, BD-238, BD-240); substantive 20; marginal 21.

Edges added this round, all blocking (`br dep add <dependent> <dependency>`):
- forl-pubarch-17bg → forl-pubrec-g6r
- forl-fleet-w4y5 → forl-pubrec-g6r
- forl-spectag-2vf3 → forl-pubrec-g6r
- forl-cvc-wtys → forl-pubrec-g6r
- forl-hcw1-1eus → forl-pubrec-g6r
- forl-leader-eceu → forl-pubrec-g6r

`br dep cycles --json` reports `count: 0` after each.

## Beads reviewed and left unchanged

None. Every bead in the slice needed at least asserted e2e exit codes or a missing logging profile, and most needed a
P2 consistency fix.

## P2_requests.md

- Applied and marked "APPLIED T2_data_public_2": the BD-086 br-only row (BD-072, BD-078, BD-297), and the "verbatim
  plan acceptance changed in P1" row (BD-352 and BD-237 refreshed; the other 30 plan beads equal the card).
- No new requests for out-of-slice beads. Checked and already consistent:
  - BD-049 and BD-014 state the lead decision that an unverifiable CMS signature does not count;
  - BD-134 states G09-I5;
  - BD-070.1 keeps AER/Petrinex out as an owner item;
  - BD-312.4 lists BD-352 as its consumer.

## Plan errors found (quoted; the plan is not edited)

1. **The G-DATA-GUARD-01 Fail column has no ordering edge.** §66.3 G-DATA-GUARD-01 says Fail → "no public artifact
   ships". Yet the §72.7 dependency cells of the later public products do not name BD-297:
   - "| BD-189 | 1 | `forl-public` `archetype` and `recon` features (named late edges) | BD-188, BD-176 |";
   - "| BD-238 | 2 | Fleet-wide crosswalk as a public data product (DR-10 default) | BD-188, BD-072 |".

   The phase epics have no blocking edges, so nothing ordered the M0 guard record first. P2 holds the six edges in `br`
   only.
2. **§52.3 gives no M2′ failing rule.** It says "Failing archetypes take the KILL-M1-ARCH logic". But KILL-M1-ARCH
   (§67.2) counts misses among the 7 HCW1 shocks, and §52.3 does not say when a single archetype "fails" among the 18.
3. **No rule for unscorable events.** §52.3 and §66.5 fix the denominators (7 and 18) and forbid dropping "a missed
   shock from the denominator" through merges. They give no rule for an event that cannot be scored, such as a missing
   vintage (506) or a scored output with no rights-cleared target. BD-193 and BD-239 carry a Pending rule as Guidance.
4. **The §60.9 trigger names HCW1 only.** The row is "| `scored_output_as_input` | 510 lookahead_violation | Evidence
   | 3 | forl-archetype (HCW1 bundle digest) | §52.3: an HCW1 scored output offered as an input (P1 G09-I10) |". The
   same split applies to HCW2 ("declared inputs vs scored outputs", G-VV-RGV-02 "HCW2 at M2′"). BD-239 and BD-332 apply
   the subcase to the Wave-2 bundles.
5. **The granted-input census erratum (P1 G04-I1/Q1) is not yet in the plan.** §50.4 still lists the census with no
   grant condition: "GHGRP Subpart Y RY2023 (EPA, 129 facilities); TRI RY2024; the CEC list …; the CFA, NRCan and CER
   Canadian rosters." BD-071 follows the ruling.
6. **The "qualified archetype" erratum (P1 G09-I12) is still pending in §51.7.** The text is "the measured person-days
   and core-hours per qualified archetype at M1 exit", with no definition. The §69.6 half (506 `m2prime_count`) is
   applied.
7. **BD-238's acceptance and §49.3 disagree on Tier-B.**
   - §72.7 BD-238: "Test: without an OPEN-OWN-04 permission, Tier-B bytes and derived parameters are refused at
     export by the publication guard (513)".
   - §49.3: "Public products built from TIER-A and TIER-B-attribution rows (with notices), and from B-share-alike rows
     only under the same licence, do ship under the lead's ruling on DR-X1-17".

   The two readings differ for B-attribution field values. BD-238 applies the §49.3 reading: raw bytes and derived
   parameters are refused, and values with notices export.

## Questions for the lead

1. Confirm the six P2 blocking edges onto BD-297 (BD-189, BD-190, BD-191, BD-193, BD-238, BD-240), and add them to
   §72.7 or to the §72.2 "Bead-level edges held in `br` only" list.
2. BD-297 has a "≥ 95% of compliant FORL-computed artifacts pass" arm on a fixed seeded corpus. Is that a statistical
   row under §66.1, needing an OC, or a deterministic corpus check? BD-297 treats it as a fixed corpus.
3. BD-238: which Tier-B reading is binding before OPEN-OWN-04, the acceptance's or §49.3's (plan error 7)? If it is the
   stricter one, `battribution_value_with_notice_exports` becomes a 513 refusal, and fields atlas v0 already publishes
   (for example the CER `CA-19` roster tuples) would be withdrawn at M2′.
4. Define the per-archetype "failing" rule at M2′ (plan error 2). Until then, BD-239 requires the `StudyDecl` to
   declare it, with P(fire) at p_good and p_bad, and refuses 715 `study_parameter_undeclared` otherwise.
5. Rule on unscorable hindcast events against the fixed denominators (plan error 3). The Guidance in BD-193 and BD-239
   is: X ≥ pass line passes; X + unscorable below the pass line fails; anything else is Pending.
6. Extend the §60.9 `scored_output_as_input` trigger text to HCW2 bundles (plan error 4), or name another subcase.
7. BD-313's split check is raised by forl-archetype, but BD-313 has no `br` edge to BD-188 or BD-188.1, so the crate
   may not exist when BD-313 starts. Add an edge, or let BD-313 ship the check as a pure function that forl-archetype
   re-exports?
8. Apply the pending P1 errata for G04-I1/Q1 (§49.8/§50.4 granted-input census) and G09-I12 (§51.7 qualified-archetype
   definition).
