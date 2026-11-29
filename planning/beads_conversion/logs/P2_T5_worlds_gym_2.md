# P2 polish log: T5_worlds_gym_2

Slice: WP-M1-08 part 2 (Shakedown core: cards, standing orders, requirements, marks, IW-06/IW-27, casts, foils,
G-GYM-01/02/03/06/07, G-MKT-01/03, BET-03, lab desk, passports, handoff kernel arm, G-TANK-05, G-HSE-03 in-season),
WP-M1-10 (arena and the first claim) and WP-M3-03 part 1 (BD-252 `ModelConditional` gating). 38 refs reviewed.
Theme: gym, arena and statistics consistency from M1 to M3. The theme checks and how they came out:
- competence gate (G-SG-01: gym arm 40 tasks, ≥ 36 correct, 0 hard violations, 0 out-of-class reads; surface arm
  ≥ 36/40; OC 0.952 / 0.629 / 0.076, recomputed with scipy; old 18/20 gave 0.206): stated in BD-319's Outputs for
  BD-202; BD-202 itself already carries it;
- G-GYM-02 ordering (BD-168 reads BD-169's G-GYM-03 run as a `Pending` run-time input; BD-169 writes the composite);
- G-Q001 / §64.10 noncentral-t N 21, 71, 422 (recomputed: z start 17/67/418, z powers 0.789/0.878/0.897, N = 21 gives
  0.906) applied in BD-184, BD-185, BD-186, BD-187, BD-340 and WP-M1-10;
- α sequence keyed on the candidate lineage (§40.3) in BD-183, BD-183.2, BD-184, BD-185, BD-186, BD-187, BD-340, BD-168,
  BD-169 and WP-M1-10;
- KILL-GYM-PAIR read on the lower confidence bound of R = Var_unpaired / Var_paired (BD-175, BD-186, BD-187, WP-M1-10);
- `AttributionColumns` assembled and byte-checked in forl-arena from E-local records (BD-164, BD-164.1, BD-164.2,
  BD-183.1, BD-163, WP-M1-10; BD-140 request appended);
- the private board (OPEN-OWN-12; internal rows only until OPEN-OWN-05) in BD-183, BD-183.1, WP-M1-10.

Helpers (private, scratchpad): `t5g2_apply.py` (edit spec → `desc_P2/<ref>.md` → `br update --if-unchanged`, verify),
`t5g2_dump.py`, `t5g2_cards.py`, `t5g2_depcheck.py`, `t5g2_quotecheck.py`, `t5g2_quotecmp.py`, `t5g2_gatecheck.py`,
`t5g2_gatecmp.py`. Every write used `--if-unchanged <updated_at>` and was verified by re-reading the bead.

## Changed beads

| Ref | br id | Change | Class |
|---|---|---|---|
| BD-160 | forl-cards-jrlc | BD-131 edge (P1 G08-I7) described as a test-time scorer, not a forl-gym library dep; e2e scoring step with `xtask check-deps`; BD-341.1/.2 consumers | substantive |
| BD-161 | forl-stord-6pzu | 711 trigger question marked resolved (G08-Q8a); test `registry_critical_trigger_not_author_711` | substantive |
| BD-162 | forl-reqs-l5wv | `PositionMandate` required wherever FOIL-7 applies (715 naming `position_mandate`); 704 `avoidability_witness_missing` subcase with exit, owner and fix; tests, e2e, refusal log fields | substantive |
| BD-163 | forl-marks-o3bu | Outputs: split children (BD-164.1/.2, BD-183.1) and the declaration-only `AttributionDecl` wording | marginal |
| BD-164 | forl-iw06-2tyi | Placement per G08-I12 (E-local records; forl-arena assembles `AttributionColumns`/`ControlMean`); integrated assembly test; per-battery ε → 715 | substantive |
| BD-164.1 | forl-iw06-1-d9m8 | Title and body: E-local attribution records against `AttributionDecl` (no `AttributionColumns` type in E crates); tests `e_local_records_match_decl`, assembly; logging fields | substantive |
| BD-164.2 | forl-iw06-2-fnb6 | E_innov known-mean control variate as E-local records (§38.8 M1 rule); known-answer variance 0.01200 vs 0.03333; ε and planted excess 715 | substantive |
| BD-165 | forl-iw27-ruhh | IW-27 tail bound B: manifest declares `Supported(B)` or `Unsupported` (→ `Indeterminate`), absent → 715 (G08-Q5b); test, failure mode; coefficient 1.50276 rechecked | substantive |
| BD-166 | forl-base-gh0h | `OracleProblem` from BD-149.2; "budgeted clairvoyant" label (G08-Q8d); children consumers; plan quote refreshed (§36.5 reading) | substantive |
| BD-167 | forl-foils-kkky | FOIL-1 refusal unified to 715 `foil_out_of_lever_scope` with `Fix::None { why: "drop FOIL-1 from the manifest until BD-261" }` (Design, AC, tests, failure modes); "Plan gap" resolved | substantive |
| BD-168 | forl-g-gym02-wb1q | G-GYM-02 ordering (G08-I16): arms 1–3 records, arm 4 `Pending`, no composite here; arm 3 on dev lane; §64.10 N step-up; lineage α; tests and logging | substantive |
| BD-169 | forl-g-gym03-u82k | Writes the composite G-GYM-02 `GateRunRef` after G-GYM-03 (601 on scope mismatch); ε, m_f, δ_f → 715; lineage α; FOIL-1 via BD-167's 715 | substantive |
| BD-170 | forl-g-gym01-nvji | Current G-GYM-01 predicate ("At M1, a two-host arm"); planted wall-clock entrant; `m2_latency_arm_pending` replaces `m2_arms_pending`; casts in `StudyDecl` or 715 (G08-Q5i); two-host e2e steps and log fields; DoD | substantive |
| BD-171 | forl-g-gym06-l2lg | Perturbation sizes and seasons per kind in `StudyDecl` or 715 (F3-Q4); tests incl. false-promotion clause `Pending` (G08-I21) | substantive |
| BD-172 | forl-g-gym07-n83u | Current §34.8 row; enthalpy band and cycle budget declared or 715; 103 reported separately; AC and tests; "Lead to confirm" resolved (G08-I20) | substantive |
| BD-173 | forl-g-mkt01-5ypl | Binding G-MKT-01 reading (identical order τ = 1; per-cast TOST of MX1 − MX0 inside ±Δ_MKT; OC or 715); statistic in forl-market, harness in forl-vv `vv-m1`; renamed `..._operating_characteristic_undeclared_715`; known-answer TOST test; BD-251.1–.3 outputs; questions resolved | substantive |
| BD-174 | forl-g-mkt03-ql7f | Tail level and margin declared or 715 (G08-Q5c); 709 for a post-seal change; `refused_season_listed_not_run` replaces `refused_season_dropped`; e2e step | substantive |
| BD-175 | forl-bet03-ussr | KILL-GYM-PAIR rule and OC frozen in the measurement `StudyDecl` before the first season; R̂ and lower bound L reported; members declared (G08-Q5g); Fisher-z OC Guidance | substantive |
| BD-179 | forl-lab-s1nz | BD-354 edge stated as held in `br` only with what it supplies (request row); lab price is a cash debit in primary utility plus `CostColumns` (G08-I32); tests | substantive |
| BD-180 | forl-passports-f4zd | Per-origin staleness budgets declared or 715 (G08-Q5j): AC, test, failure mode; BD-191.1/.2 and BD-339.1/.2 consumers | substantive |
| BD-183 | forl-arena-eiha | Lineage-keyed α, 705 `studydecl_not_frozen`, 715 `lane_not_served`, forl-arena placement text; outputs BD-181 and BD-177 (T6 request) | substantive |
| BD-183.1 | forl-arena-1-8it7 | `AttributionColumns`/`ControlMean` assembly and byte check; BD-132 `forecast_ledger` seam; INV-GYM-08 guard on the composite G-GYM-02; 314 `planner_fitted_at_truth_theta` at load (T5_worlds_gym_1 request) | substantive |
| BD-183.2 | forl-arena-2-41ns | `AlphaLedger` keyed on candidate lineage (G08-Q4b); 705 `studydecl_not_frozen` (G08-I30); tests and e2e | substantive |
| BD-184 | forl-studydecl-wn4s | §64.10 noncentral-t step-up; lineage α; OC and open-value 715 subcases with §60.9 spellings; `ControlMean` M1/M2 split (G08-I28) | substantive |
| BD-185 | forl-claim1-mxwg | FIRST-CONTRAST cited as §66.4 (request row); confirmation subblock lane (G08-Q4a); §64.10 N; lineage α; OC 715; quote refreshed | substantive |
| BD-186 | forl-killpair-am6c | Decision on the lower bound L (corrected from "upper bound"); rule and OC frozen before the measurement; feasible MDE recomputed ($28.07M z, $29.80M t at α .01, $35.25M at α₂; N 127/130 for $0.25/bbl); lineage α for the fallback | substantive |
| BD-187 | forl-q001-q8kt | §64.10 known answers per family; lineage α; negative-control family named or 715 (G08-Q5h); composite G-GYM-02 prerequisite | substantive |
| BD-319 | forl-gymhandoff-ky3b | Competence gate stated for BD-202 (Guidance for the handoff tasks); deadline question resolved (G08-Q8b) | marginal |
| BD-340 | forl-giveaway-70iw | §64.10 step-up for arm (b) (σ/Δ = 4: dev 126 → 128, flagship 239 → 242; α₁ 153 → 155); MDE re-registration continues the lineage α (§40.3); tests and e2e | substantive |
| BD-341 | forl-coa-igfe | Current G-TANK-05 predicate (four remedies); remedy postings arm (C0 debit and tank occupancy); tests, e2e log fields, 715; questions resolved | substantive |
| BD-341.1 | forl-coa-1-3ho0 | `Withdrawn` edge case aligned with the ruling (403); remedy list and Withdrawn questions resolved with the errata quotes | marginal |
| BD-341.2 | forl-coa-2-gsc0 | Error model and latency law [U] → 715 (G08-Q5e); G-SP-05 principal-twin re-run at activation (fail closed) per T5_worlds_gym_1 request; new edge BD-341.2 → BD-151; tests, e2e, `e2e` log fields | structural |
| BD-373 | forl-hsepolicy-p3f2 | `G-HSE-03:in-season` record plus composite after `:fixture` and `:in-season` (G08-I4); §22.11 owner resolved (G08-I3); tests, e2e steps, outputs, DoD; plan quote refreshed | substantive |
| WP-M1-10 | forl-wp-m1-10-0gd | Lineage α (§40.3 quote), §64.10 step-up, KILL-GYM-PAIR bound, private board, forl-arena placement and deps (ingest), refusal subcases, BD-183.1 → BD-132 consumer; e2e steps 6 and 6a | substantive |
| WP-M3-03 | forl-wp-m3-03-5v0 | Title and body to the current WP name (BD-254 required, not an exit prerequisite, no corpus-search claim before it closes; S5 G12-I4); success criterion added; "Inconsistency noted" resolved | substantive |
| BD-252 | forl-mcgate-49zt | Current G-VV-RGX-05 row (material threshold frozen by digest; 715 / 510 `registration`); header WP name; open question resolved (G12-I11) | substantive |
| BD-252.1 | forl-mcgate-1-d31e | Header WP name; threshold seam in `SweepReceipt`; explicit critical allocation; rank by LCB; 709/715/919; ten named tests; e2e steps with exit codes; `e2e`/`perf` per-cell log lines | substantive |
| BD-252.2 | forl-mcgate-2-cgvr | Header WP name; full current G-VV-RGX-05 predicate quoted | marginal |

Totals: reviewed 38, changed 38: structural 1, substantive 33, marginal 4.

Graph: one edge added, BD-341.2 → BD-151 (from a slice bead outward; requested by T5_worlds_gym_1). `br dep cycles
--json` is empty after it. `bv --robot-suggest` has no suggestion that touches a slice bead. No priority changes.

## Beads reviewed and left unchanged

None. Every slice bead needed at least a ruling resolution, a gate or quote refresh, or a missing test.

## Request rows applied (logs/P2_requests.md)

- lead, BD-185 (§66.4 citation): applied earlier this round.
- lead, multi-bead `br`-only edges: BD-179 → BD-354 part applied in BD-179.
- lead, "any bead whose verbatim plan acceptance changed in P1": BD-373 refreshed; BD-185 and BD-166 refreshed
  earlier; the other 25 slice plan beads checked equal to `plan_tool.py card` (helper `t5g2_quotecmp.py`); gate
  predicates checked against the current §66 rows (helper `t5g2_gatecmp.py`; G-Q001 and G-GYM-08 checked by hand).
- T6_market_plan_commercial_1, BD-183 (outputs BD-181, BD-177).
- T5_worlds_gym_1, BD-341.2 (G-SP-05 principal-twin re-run at activation; edge added).
- T5_worlds_gym_1, BD-183.1 (314 `planner_fitted_at_truth_theta`).

Request appended: BD-140 (forl-gymc-j7ly), rename its reserved IW-06 manifest field from `AttributionColumns` to the
declaration-only `AttributionDecl` slot, because its own AC says "no `AttributionColumns` type is defined in
forl-gym-contract" and the §60.3 forl-arena row puts the assembled type in forl-arena.

## Plan errors and notes (reported, not fixed)

- §72.7 BD-173 acceptance cell still reads "Kendall τ ≥ 0.8 with value differences inside the CIs" while the §66.4
  G-MKT-01 row now reads "identical order (with three casts, τ = 1); per cast, the (1 − 2α) CI of the paired MX1 − MX0
  value difference lies inside a declared ±Δ_MKT [U]". The two agree only through the three-cast equivalence; the
  cell could cite the §66.4 reading.
- §38.5 and the IW-07 planning row give "(2.8016·4)² = **125.58** equivalent independent days" (z only). Under the
  binding §64.10 step-up the same design needs 128 (dev, two-sided .05/.80) and 242 (flagship .01/.90, against 238.07),
  and 155 at the first campaign submission's α₁ = .025. The plan labels these numbers planning-only, so this is a note
  rather than a contradiction.
- §72.7 BD-341 "Depends on" is "BD-303, BD-144, BD-160, BD-159". G-SP-05's "Re-run at principal activation" (§66.4)
  now makes BD-341.2 block on BD-151 in `br`. The edge points to an earlier WP (M1-07), so it respects the
  work-package order, but it is in no §72.7 cell.
- §66.1 says every statistical gate declares an OC "before the run", and §67.2 KILL-GYM-PAIR's OC is "declared in
  the `StudyDecl` before the run". The only run that measures the ratio is BD-175's BET-03 measurement, which comes
  before BD-186. The plan does not say which `StudyDecl` holds the kill's OC (handled in BD-175; question 1).
- §41.5 `board_show`: "the private board (OPEN-OWN-12), with internal rows only until OPEN-OWN-05". It names no
  refusal for a non-internal principal (question 4).

## Questions for the lead

1. KILL-GYM-PAIR OC placement. §67.2 requires the OC "in the `StudyDecl` before the run". BD-186 decides after BD-175
   measures, so the rule (R, lower bound, declared confidence, threshold 20) and its P(fire) OC are frozen in BD-175's
   measurement `StudyDecl` before its first season, and BD-186 checks that timestamp. Confirm this placement.
2. BET-03 point ratio against the kill bound. BET-03 keeps the plan falsifier "Measured ratio < 20" (point R̂), while
   KILL-GYM-PAIR fires on L < 20. A run with R̂ ≥ 20 > L records BET-03 Supported and the kill Fired. Confirm that the
   two readouts may disagree, or say whether BET-03 should also read L.
3. Candidate lineage. §40.3 keys α and reuse "on the candidate lineage and the seeds" but does not define lineage
   membership. The beads use Guidance: a `CandidateLineage` digest fixed at the first `confirm_commit` and carried by
   every re-registration, fallback and rename. Confirm, or give the rule.
4. `board_show` for a non-internal principal. Should it refuse (and with which code), or return an empty board?
5. BD-183.1 assembles BD-164.1/.2's E-local records at run time with no blocking edge; it tests on fixture records.
   Should BD-183.1 block on BD-164.1 and BD-164.2?
6. BD-165 reconciliation. The plan says "Without a supported B, report `Indeterminate`", and the P1 ruling (G08-Q5b)
   says B is declared per battery, else 715. The bead requires an explicit declaration, either `Supported(B)` or
   `Unsupported { reason }` (which gives `Indeterminate`); an absent field gives 715. Confirm.
7. BD-171 and ruling F3-Q4 ("perturbation sizes declared in `StudyDecl` (715)"). The row names no bead. It is applied
   to G-GYM-06's perturbation magnitudes and seasons per kind; confirm that is the intended target.
8. BD-252.1. "Critical variants allocated explicitly" has no refusal code. The bead refuses a sampled critical cell
   with 715 `study_parameter_undeclared` (marked Guidance). Confirm or assign a code.

PASS POLISH P2 T5_worlds_gym_2 reviewed=38 changed=38 structural=1 substantive=33 marginal=4
