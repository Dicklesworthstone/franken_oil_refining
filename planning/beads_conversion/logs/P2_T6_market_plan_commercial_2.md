# P2 polish log: T6_market_plan_commercial_2

Round P2 (thematic). Slice: WP-M3-01 part 2 (BD-244–BD-247), WP-M3-02 (BD-248–BD-251), WP-M4-02 (BD-263), WP-M4-03
(BD-264–BD-266, BD-287, BD-323, BD-346) and WP-M4-04 (BD-267, BD-347), 49 refs. Theme: keep the commercial chain
consistent from M3 to M4, with each bead's inputs matching what the M1–M2 market and plan beads produce.

Method:
- Each bead was dumped with `br show --json`, re-dumped just before writing to check for concurrent edits (none
  found), and patched by exact-string replacement into `desc_P2/<ref>.md`.
- Updates went through `br update --if-unchanged <updated_at>`. `--acceptance-criteria` was passed only where the AC
  section exists, and it changed only for BD-245.1 and BD-247.
- Plan facts were checked with `plan_tool.py` and grep over `planning/plan_parts`. The BD-287 statistics were
  recomputed with scipy: 69.7%, 20.8% and 42.8% at n = 24; first passing n = 105; a pass rate of at least 0.9 holds
  from n = 346.
- Requests: no row in `P2_requests.md` targets this slice. The generic "verbatim acceptance changed in P1" row was
  checked, and all quotes match the plan.
- No structural change was made, `br dep cycles --json` is empty, and `check_br.py --ids <49 refs>` reports 0 errors.

## Beads changed

| Ref | br id | Change | Class |
|---|---|---|---|
| BD-244 | forl-title-akr4 | Added the G-VV-RG0-06 "M3 title" seam: explicit reconciling events and no plugs, with each holder delta carrying its `LedgerMovementEventId`. Cited the BD-243.1/.2/.3 outputs consumed (`RinSubledger`, `RinLot`, `RinLotId`, (30.5)/(30.6), INV-ACC-02, `EntityGraph`, `LifoLayerId`). Listed every refusal-profile field and how to diagnose a failure. Added the plug as a planted defect. Raised the INV-ACC-04 code question for the lead. | substantive |
| BD-244.1 | forl-title-1-s4px | Inputs now name the BD-243.1 `EntityGraph` and BD-243.2 `LifoLayerId`. Close lines log the residual and the four §31.11 counts. Added the refusal profile and diagnosis, plus the plug planted defect (G-VV-RG0-06). Notes that the code is unregistered. | substantive |
| BD-244.2 | forl-title-2-nbwq | Inputs cite the BD-243.3 `RinSubledger`/`RinLot` structs verbatim and state "binds, never redefines". Added the refusal profile, reconciliation log fields and diagnosis. | substantive |
| BD-245 | forl-faprod-quay | Title and header now match the post-erratum plan title. Replaced "logged for the lead" with the binding P1 ruling S5 G12-I1 (BD-126 is decider of record; BD-245.2 writes the M3-scoped record; an earlier scope refuses 601; a missing record means Pending, and no certification runs before the refresh). BD-221 inputs now name what is consumed: blocker list, measured workload, and the M2 state as starting point only. Named BD-126.2's batch types and the external FA pin. | substantive |
| BD-245.1 | forl-faprod-1-3y9i | Production builders reuse BD-126.2's types and `split` and never fork them, across the three books and 13 flow families. Added the G-VV-RG0-06:M3 seam that BD-333 reruns: dropped leg and `EACH` barrel stand-in (new AC item and tests). Inputs name what is consumed. Logging now has per-defect diagnosis. | substantive |
| BD-245.3 | forl-faprod-3-ye7s | Reads only the M3-scoped KILL-FA-01 record: an earlier scope refuses 601 (exit 8), and a missing or Pending record leaves G-M3-FA Pending. Inputs are itemised. Added six tests (601, Pending, planted cent difference, 505, 506), e2e and refusal logging, and diagnosis. | substantive |
| BD-246 | forl-gacc-1mtz | Path selection reads only the M3-scoped KILL-FA-01 record (G12-I1): 601 otherwise, and Pending leaves the FA arm Pending while the G-ACC-02 reference still runs. Named the transitive BD-243 consumption (pool, LCM/821, RIN/OCI, FX-EDR-06 waterfall, FX-EDR-15/841, 832). Added gate, e2e and refusal fields with diagnosis, and three tests. | substantive |
| BD-247 | forl-w2fix-88x2 | Added the §39.5 "W2 inter-site transfer fixture (M3 test slice; BET-13's centralized vs per-site crude desk arm)", which BD-269.1 expects. Added the seams BD-269.1/.4 load: fixture digest, cast ids, BL-LP-relative values with equivalence evidence, seed block, `site_count = 2`, all five `CompanyPolicies` slots (902/506 at the M5 loader, G14-I7). Two AC items, eight tests, e2e steps and logs added. The open question is replaced by G12-I8. | substantive |
| BD-248.1 | forl-packs-1-zvf0 | Logging now lists every e2e and refusal field, adds per-entry E-3 outcome lines, and gives a reconciliation diagnosis. | substantive |
| BD-248.2 | forl-packs-2-5p30 | Logging now lists the e2e, refusal (914/509/508/911/`output_exists`) and receipt fields per pack, with diagnosis. | substantive |
| BD-249 | forl-simplex-t810 | G-M3-SIMPLEX-P predicate refreshed to the post-erratum row (planted and honest cases now in the row). Added the 506 `oracle_corpus` refusal. BD-130 erratum marked applied. Raised the G-M3-SIMPLEX planted/honest question for the lead. Stays deferred. | substantive |
| BD-249.1 | forl-simplex-1-lcup | BD-130 erratum marked applied ("BD-097, BD-129, BD-130"). Stays deferred. | marginal |
| BD-249.3 | forl-simplex-3-2esq | Predicate quote refreshed; "the row names no planted case" corrected. Stays deferred. | marginal |
| BD-249.4 | forl-simplex-4-nl1d | Predicate quote refreshed. Stays deferred. | marginal |
| BD-251 | forl-mx2-gki9 | Outputs now name BD-264 (MX3s is the isolated-market capital rung, reached transitively). Added a Guidance seam. | marginal |
| BD-251.1 | forl-mx2-1-vgsg | Corrected "BD-264 via the epic": BD-264 is not a plan dependent and reaches BD-251 only through BD-262/BD-260. | marginal |
| BD-263.3 | forl-sched-3-tnw4 | The time limit, node budget, objective tolerance and heuristic window are frozen in the `StudyDecl` before the first solve: 715 `study_parameter_undeclared` if missing, 510 `registration` if late (same rule as G13-I9). Unpinned ORC-15 leaves the gate and kill Pending (G13-I2). Added six tests, e2e and refusal logs, and diagnosis. | substantive |
| BD-264 | forl-capital-xxvk | BD-262 input now reads only M4-scoped records (601 for M2; G13-I12). Added the BD-251 MX3s/MX2 isolated-market rung as a transitive input. | substantive |
| BD-264.3 | forl-capital-3-3q3e | Added the BD-251 rung input for the IMP-1 witness. Raised the `TurnaroundId` placement question (no path to BD-347.1/BD-263), with Guidance. No edge added. | marginal |
| BD-264.4 | forl-capital-4-o4xg | Per-case pass rules are frozen with the `HindcastSet` (715 if undeclared, 510 `registration` if late). An M2-scoped BD-262 record refuses 601 (G13-I12). Inputs say what is consumed. Added six tests, e2e and refusal logs, and diagnosis. | substantive |
| BD-265 | forl-calib4-kx5a | Forecast lines carry timestamp policy, resolution rule, scoring rule, slot fill and quarter. Added the e2e and refusal profiles and diagnosis. | substantive |
| BD-267 | forl-wf-rha7 | Replaced "Tension (logged)" with the binding G13-I1 reading (213 `hypothesis_coupling_outside_dev`) and the G13-I9 band rule. Added the turnaround-half note. Added 213, 715 and 510 to the refusals. | substantive |
| BD-267.2 | forl-wf-2-pjxz | The §60.9 subcase erratum is now marked applied. | marginal |
| BD-267.4 | forl-wf-4-7ahh | KILL-WF-01 decision is spelled out from the trigger's "no turnaround or maintenance ranking": Fired needs both halves within the band, one half beyond gives NotFired, anything else is Pending. The turnaround half is structurally Pending at BD-267.4, and no stand-in ranking is allowed. Added the 213 check on non-dev batteries, seven tests, refusal and half-state logging, and the lead question. | substantive |
| BD-323 | forl-reconvreview-esnt | "No §66 row for W-4" replaced by the verbatim §66.6 W-4 row (applied G13-I4 erratum). The §69.1 ADR-numbering erratum is quoted as applied. | substantive |
| BD-347 | forl-studio-ym6i | The PSPLIB arm (a) default (G13-Q2) is now in the gate assembly: 508 `UseGrant`, 506 `psplib_j30_subset`, and a planted "Pass with arm (a) Pending" that must be refused. Studio outputs stay `ModelledUncalibrated` and DC-CAT-TA-TIME inactive. G-TA batteries use `TruthCoupling::Off` (213 otherwise). The KILL-WF-01 state is read, never re-decided. "Logged: forl-archetype" replaced by G13-I13 / G13-I6. Five tests added. | substantive |
| BD-347.1 | forl-studio-1-4n9p | The §60.3 forl-world → forl-integrity erratum is now marked applied. | marginal |
| BD-347.2 | forl-studio-2-2rqi | The same §60.3 erratum is marked applied. | marginal |
| WP-M4-04 | forl-wp-m4-04-3is | Owner crates and the §71.3 row now match the applied erratum (forl-plan `scheduling`, forl-integrity, forl-archetype read as data). Shared background gained OPEN-WF-01/213, the KILL-WF-01 band rule, G13-I6 layering and the PSPLIB default. | substantive |

Totals: 29 changed (0 structural, 20 substantive, 9 marginal). 20 unchanged. 49 reviewed.

## Beads reviewed and left unchanged

- **BD-245.2** (forl-faprod-2-bncd): it already carries G12-I1 in full (M3- and candidate-scoped record, BD-126 as decider, Pending without the record) and has tests for it.
- **WP-M3-02** (forl-wp-m3-02-qhc): crates, gates and order match §71.3, and the BD-249 conditional path is stated correctly.
- **BD-248** (forl-packs-1p1l): the gate, refusal list (914/509/508/911) and the OPEN-OWN-02/04 receipt dependency match §66.6 and §69.2.
- **BD-248.3** (forl-packs-3-j3y3): counts, PK-9 and the scoped-Pending rule match the G-M3-MATDB row, and its gate fields are complete.
- **BD-249.2** (forl-simplex-2-tg9f): its build scope is correct, it stays deferred, and it holds no predicate text to refresh.
- **BD-250** (forl-gopt3-6lzp): the G-SUB-OPT:M3 rerun across admitted backends is consistent. Its blocking edge on the deferred BD-249 follows the plan deps (it waits for NotTriggered or repair).
- **BD-251.2** (forl-mx2-2-e8u5) and **BD-251.3** (forl-mx2-3-gnuc): slope fit, G-MKT-04 and BET-MKT-02 (20% on ≥ 2 of 5 regions) match §28.9.
- **WP-M4-02** (forl-wp-m4-02-q1w): matches §71.3. The KILL-M4-MILP fallback is stated.
- **BD-263** (forl-sched-rq5k), **BD-263.1** (forl-sched-1-k18k), **BD-263.2** (forl-sched-2-gj82): the model and blend extension are consistent with the §26.8 TARGET and the `forl-plan` `scheduling` placement (G13-I6). The freeze rule was added in BD-263.3, which holds the gate.
- **WP-M4-03** (forl-wp-m4-03-2w1): crates and gates match §71.3, and the order and critical path agree with the graph.
- **BD-264.1** (forl-capital-1-hyup), **BD-264.2** (forl-capital-2-twza): the programme (32.1)–(32.3), FE-32 discounting, E065 decomposition, the 9-rotation band and KILL-CAP-01 budget accounting are consistent.
- **BD-266** (forl-bet19-dcob): the BET-19 row, R4 clarification, oracle-only slice and separate M4/M5 `GateRunRef`s are quoted correctly, and the study-profile fields are complete.
- **BD-287** (forl-calib4c-cwub): the G-M4-CALIB-CLAIM row and the §10.6 derivation figures were recomputed with scipy and match exactly. Freeze, 206 and promotion are complete.
- **BD-346** (forl-capitalpilot-vbmq): the sealed regime-stratified estimator and the paired σ pilot are consistent with §37.8, FE-26 and §38.5.
- **BD-267.1** (forl-wf-1-wyop), **BD-267.3** (forl-wf-3-saye): competence (410), coverage, contractors, surge, 311, MOOC (C099), PTW and the RCPSP craft-supply API are consistent with G13-I6 (the RCPSP solve sits in BD-347/forl-plan).

## Plan errors found (reported, not fixed)

1. §31.2 INV-ACC-04 says "(31.2) holds for every tank at every period close, or the close refuses", but §60.9 has no
   code or key for that refusal. BD-244/.1 assert exit 3 only.
2. §66.6 G-M3-SIMPLEX (kind F) row: "≥ 5× warm-start per-solve speedup over the admitted cold backend (§61.1, §61.6)"
   names no planted-defect or honest-control case. §70.2 rule 5 requires both on every `GateRunRef`, and G12-I12
   fixed only the -P row.
3. The KILL-WF-01 decider and graph do not fit together. §23.11 reads "Decided by BD-267, which ranks the same
   candidates with and without coupling", and the trigger covers "turnaround or maintenance" rankings. Turnaround
   rankings need BD-347's studio, but §72.7 has BD-347 depend on BD-267, and BD-267 depends on neither BD-263 nor
   BD-347. So BD-267 can never reach Fired at M4.
4. §32.2 `CandidateKind::Turnaround { plan: TurnaroundId }` is used by BD-264.3 (forl-capital). `TurnaroundPlan
   { id: TurnaroundId, … }` (§21.10) is built in BD-347.1, but no crate placement is stated for `TurnaroundId`, and no
   path exists from BD-264 to BD-347 or BD-263.

## Questions for the lead

1. **INV-ACC-04 close refusal code (BD-244, BD-244.1).** Should a title-drift close register a key? Guidance
   candidate: `title_drift_at_close` under 832 `waterfall_residual` (Commercial, exit 3, forl-treasury; INV-QTY-07
   already maps book residuals to 832), with `fix` `SupplyInput { field: gain_loss_allocation }`.
2. **G-M3-SIMPLEX planted and honest cases (BD-249, BD-249.4).** Should G12-I12 extend to the kind-F row? Guidance
   candidate: plant a cold-restart-only path, which must fail the ≥ 5× arm; the honest control is a genuine warm
   start on the frozen sequence.
3. **Who completes KILL-WF-01's turnaround half (BD-267.4)?** Guidance candidate: BD-347.2 runs the turnaround half
   on the same frozen `StudyDecl` and writes an M4-scoped completion record citing BD-267 as decider of record, and
   BD-268 reads that later record. The other option is to accept NotFired or Pending at M4. P1 G13-I9 already fixes
   the band rule and is not reopened.
4. **`TurnaroundId` placement (BD-264.3).** Guidance candidate: a newtype in `forl-plan`, which forl-capital may
   import under §60.3, with BD-264.3 testing budget-line-only candidates against a fixture id. The alternative is an
   edge BD-264.3 → BD-347.1. It was checked acyclic, but it puts the studio on the capital critical path, so no edge
   was added.
5. **BD-263.3 freeze rule.** This bead applies G13-I9's fail-closed pattern (715 `study_parameter_undeclared` / 510
   `registration`) to the KILL-M4-MILP time limit, node budget, tolerance and heuristic window, and BD-264.4 applies
   it to per-case hindcast pass rules. Please confirm that this extension of G13-I9 to those study parameters is
   intended.
6. **MX2 slope load error (BD-251.2).** The bead says a missing, flat or non-monotone `interior_slope`, or a fitted
   β ≤ 0, is "a load error, never clipped", and it tests each case. Neither the bead nor §28.9/§60.9 gives that load
   error a code, key or exit. Which §60.9 code and key should it carry? Until the lead rules, BD-251.2 stays as it is.

## Requests appended to P2_requests.md

None. The outside contracts checked against this slice's outputs were BD-269.1/.4 (BD-247 seams), BD-333
(G-VV-RG0-06:M3 seam from BD-245.1), BD-259 (M3-scoped KILL-FA-01 record), BD-268 (KILL-WF-01 record) and BD-126.2
(types reused unchanged). They are consistent once the slice's own beads are updated.
