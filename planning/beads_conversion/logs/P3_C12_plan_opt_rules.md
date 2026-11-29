# P3 polish log: C12_plan_opt_rules (forl-plan, forl-opt, forl-fa-bridge, forl-rulebook, forl-contract)

Reviewed 31 slice beads (29 plan and child beads plus WP-M1-04 and WP-M4-02). Created 6 child beads through two
granularity splits. Every write used `--if-unchanged`, after checking that the bead text had not changed since the
snapshot. New descriptions are in `planning/beads_conversion/desc_P3/<ref>.md`.

`br dep cycles --json` is empty. `check_br.py --ids <slice refs + 6 children>` reports 0 errors (35 descriptions
checked, 0 failing; G7 holds).

**Graph diagnostics.**
- `bv --robot-priority` (top 10) and `--robot-suggest` (top 50) had no slice-specific items.
- `--robot-plan` lists only the two WPs as actionable.
- `--robot-insights` critical-path scores:
  - BD-139.1 is 73, BD-139 is 71, BD-138 is 70, BD-127 is 69 and BD-128 is 68. BD-129 and BD-377 are both 61, and
    BD-130 is 60.
  - BD-138 (p1) therefore sat between p0 BD-139 and p0 BD-127 on one chain.
  - BD-377 (p1) sat beside p0 BD-129 on the only path into p0 BD-130.
  - No slice bead is an articulation point.

## Changed beads

| Ref | br id | Change | Class |
|---|---|---|---|
| BD-377 | forl-nonantic-wp2y | **Split** into BD-377.1–.3 (four independent certificate families). Parent keeps the plan acceptance and the integration (50-row yield LP honest control, assembly tests, e2e that runs the child scripts first). Edges added: BD-377 → .1, .2, .3 and → BD-129. Priority p1 → p0 (critical path to BD-130). **Layering binding reading:** the forl-plan library never imports forl-opt; `Solve` comes in as a trait object, checker verdicts arrive as `CheckReport` data, and integration tests use forl-opt as a dev-dependency only (BD-042 precedent). Header no longer says it "consumes forl-opt". Each test is mapped to its child target; none dropped | structural |
| BD-377.1 | forl-wp-m1-04-30i.1 | New: `BoundFrame` comparison semantics, `StatisticalBound`, `SaaReport`, frame-agreement gaps (PH-24), `TerminalBridge`, horizon test, 716. Adds `bridge_tolerance_undeclared_refused` and `shifted_scenario_law_gap_open`. p0 | structural |
| BD-377.2 | forl-wp-m1-04-30i.2 | New: tree builder on `InfoFiltrationId`, `NonanticipativityCertificate`, 510 `tree_conditioned_on_unavailable_info`. Also the `forl-verify` partition replay module that §26.2 requires but no bead owned (principle 4). Edges → BD-127, BD-046, BD-128, BD-207. p0 | structural |
| BD-377.3 | forl-wp-m1-04-30i.3 | New: `ExecutionProjection`, C0 tank-level recheck, BD-129 `check_projected` report, 933 `execution_projection_missing` raised by forl-plan (P1 G07-I16). Edges → BD-127, BD-123, BD-128, BD-129. p0 | structural |
| BD-138 | forl-contract-ewhh | **Split** into BD-138.1–.3 (about seven deliverables). Parent keeps `TransactionEligibility`, the `G-REG-06:transaction` arms and record, `CONTRACT.md` and the e2e (child scripts first). Tests are mapped to children; none dropped. Edges BD-138 → .1, .2, .3. Priority p1 → p0. Adds the INV-CON-03 owner statement: first produced by BD-217 (M2), extended by BD-270.2 (M5); BD-138 raises neither subcase at M1 | structural |
| BD-138.1 | forl-wp-m1-06-6av.1 | New: IDs, kinds/families/payloads, INV-CON-01 and CIF, exact `PricingFormula`, (29.2) differential (INV-MKT-06), `EmbeddedOption`, 821 with `contract_family_field_inapplicable`. Edges → BD-043, BD-046. p0 | structural |
| BD-138.2 | forl-wp-m1-06-6av.2 | New: the (29.1) netback single valuation (RVO via BD-139.2, RINsep, INV-MKT-09, PC_g, `IncidenceBasis`, FERC), C070 reversal, §15.8 card. Edges → BD-138.1, BD-139, BD-043. p0 | structural |
| BD-138.3 | forl-wp-m1-06-6av.3 | New: state machine and performance events (eligibility hook), nominations (29.3)–(29.4)/INV-CON-02, the §29.7 `ObligationRegister`, dependency proof. An illegal transition is a typed error (Guidance; the plan registers no code). Edges → BD-138.1, BD-046, BD-139. p0 | structural |
| BD-263.1 | forl-sched-1-k18k | Cites BD-377.3 (not BD-127) as owner of `ExecutionProjection`/`project`/933 and BD-129 `check_projected`; it extends them without forking. Edges added → BD-377.3 and → BD-129 (M4 → M1, no cycle) | structural |
| BD-263.2 | forl-sched-2-gj82 | Cites BD-377 for `BoundFrame` gaps, `NonanticipativityCertificate` and `TerminalBridge`, which the schedule certificate carries. Edge added → BD-377 | structural |
| BD-129 | forl-checker-jfjt | Designs the "projected-plan recheck entry point" that was in scope but undesigned: `check_projected(lattice, projected, rows) -> CheckReport` (C0 integer and tank rows, C1 per-row flows; `PrimalInvalid` names row and time; forl-plan raises 933). Adds acceptance, three tests, an e2e step, and BD-377.3 as output | substantive |
| BD-128 | forl-opt-ebv9 | OPEN-OWN-17 fail-closed at run time (P1 owner S3): a solve routed to an unadmitted backend refuses 935 (exit 4), naming the backend and the missing admission, with no silent fallback. Scratch Clarabel results never become receipts. Adds acceptance, tests `unadmitted_backend_935`, `no_silent_fallback`, `clarabel_receipt_not_borrowed` and `admitted_backend_dispatches`, and widens the 935 table row. Keeps "scratch/dev only" and the fsci-opt/fmine-lp fallbacks | substantive |
| WP-M1-04 | forl-wp-m1-04-30i | Order of work and critical path updated for the BD-377 split and the BD-377 → BD-129 edge (now BD-129 → BD-377.3 → BD-377 → BD-130); layering note; bead count | substantive |
| BD-139.2 | forl-rulebook-2-w8j3 | Replaced the incoherent "backend admitted for the K layer through forl-opt-free closed forms" with a binding reading: §60.3 gives forl-rulebook no external deps, so the nested LP is solved in-crate in exact rationals. Method stays Guidance. Adds acceptance, `no_optimizer_in_tree` and `nested_lp_exact_rational` | substantive |
| BD-361 | forl-xt04-5a3d | Scope wording: K graph edges plus `RightEdge` data built by forl-market and forl-treasury. Adds an 804 `interior_slope_invalid` quote-load handling rule (no RightEdge; withheld right; never clipped) with test `mx2_quote_with_invalid_slope_not_consumed` and an acceptance row. Binding reading: the M3 consumers are forl-plan `ConsumerKind` adapters and forl-capital (M4) reuses the entry point. Test command now uses `--features rights-graph` | substantive |
| BD-245.2 | forl-faprod-2-bncd | Design freeze per P2R R3-9 (715 `study_parameter_undeclared` naming e.g. `fa_certification_q`; 510 `registration` when late). Missing admission receipt gives Pending. FA refusal during replay is relayed as 501 and fails the arm. 919. Eight new tests, e2e steps with exit codes, `study`/`refusal` logging of the kill record. Labels +log:e2e, +log:study, +log:refusal | substantive |
| BD-245.3 | forl-faprod-3-ye7s | Binding reading (principle 8): a G-M3-FA Fail with KILL-FA-01 NotFired records Fail with the blocker list and activates the named "no FA certification" fallback; the kill record is not rewritten. Adds acceptance and test `gate_fail_with_kill_notfired_activates_fallback` plus honest control `honest_company_year_passes` | substantive |
| BD-249.1 | forl-simplex-1-lcup | Trigger producers binding reading: only BD-097 and BD-130 decide; a §26.5 SLP-benchmark receipt is listed as observed only. Refusal codes named (505 `digest_mismatch` exit 8, 506 exit 5, 601, 919). Three tests, `refusal` logging. Labels +log:e2e, +log:refusal | substantive |
| BD-250 | forl-gopt3-6lzp | Per-backend feature sets (`dual-simplex` only if built, `clarabel` only after OPEN-OWN-17), recorded in the `GateRunRef` configuration; an unadmitted backend refuses 935 and its record is the scoped refusal (acceptance row) | substantive |
| BD-368 | forl-xt11-5jv1 | The customer response law lives in forl-world, so its cases now run in `cargo test -p forl-world --test bd_368_response_law` (two new tests). Label +crate:forl-world. Priority p3 → p2 to match plan P2 (no recorded reason for p3; sibling track BD-361 is p2) | substantive |
| BD-245 | forl-faprod-quay | Test commands use `--features production` (§60.4) | marginal |
| BD-245.1 | forl-faprod-1-3y9i | Test commands use `--features production` | marginal |
| BD-249 | forl-simplex-t810 | Test commands use `--features dual-simplex` | marginal |
| BD-249.2 | forl-simplex-2-tg9f | Closing-evidence command uses `--features dual-simplex`, consistent with the test plan | marginal |
| BD-249.3 | forl-simplex-3-2esq | Same | marginal |
| BD-249.4 | forl-simplex-4-nl1d | Same; NotTriggered record tests also run under default features | marginal |
| BD-263 | forl-sched-rq5k | Layering note: the forl-plan library has no forl-opt import; `scheduling` integration tests take forl-opt as a dev-dependency | marginal |
| BD-126.1 | forl-faprep-1-lwd4 | Label +log:receipt (it writes `forl.receipt.v1` lines) | marginal |
| BD-126.2 | forl-faprep-2-ptn8 | Labels +log:receipt, +log:refusal (it writes both) | marginal |

## Reviewed and unchanged

- **BD-126** (forl-faprep-9815): KILL-FA-01 decider of record, scoped records per P1 S5 G12-I1. Sampler numbers
  recomputed: ⌈log 0.05 / log(1 − q)⌉ = 59, 299 and 2,995.
- **BD-127** (forl-plan-mzv9): three deliverables, at the split threshold rather than over it. Already states "no
  solver dependency". The e2e solve step stays Pending until BD-128, a run-time input (principle 3; BD-128 depends on
  BD-127).
- **BD-130** (forl-g-opt-ad32): arms, planted and honest controls match §66.2 verbatim. Latency is a separate perf
  readout (G07-I2). It now reaches the BD-377 children through BD-377.
- **BD-139** (forl-rulebook-onfd): two G-REG-06 scopes (P2R R3-3, E8) and the RIN 704 subcases are correct. The parent
  blocks on its children.
- **BD-139.1** (forl-rulebook-1-b5al): editions, 812 and 510 `rule_edition` are correct. The `LimitSpec` limit
  editions for INV-CON-03 are routed through the BD-217 request.
- **BD-139.3** (forl-rulebook-3-zlzy): `G-REG-06:edge-tuples` arms and 813 `sanctions_ownership_unresolved` are
  consistent with BD-138.
- **BD-263.3** (forl-sched-3-tnw4): G-M4-SCHED and KILL-M4-MILP are verbatim. The freeze rule (715/510, R3-9) and the
  refusal logging are complete.
- **WP-M4-02** (forl-wp-m4-02-q1w): consistent with the epic. No slice bead defines `TurnaroundId`; its home stays
  forl-types (P2R R3-8).

## Requests appended to `logs/P3_requests.md`

- **BD-207:** list BD-377.2's `nonantic_replay` as a forl-verify check.
- **BD-217:** state that it owns `TradingEffectTags` and the INV-CON-03 check from M2.
- **BD-270.2:** cite BD-217 as the owner and only extend it.
- **WP-M1-06:** record the BD-138 children.
- **BD-149.2:** `position_limit_exceeded` is produced by BD-217 at M2, not BD-138.
- **BD-264:** reuse BD-361's valuation entry point.

None of the earlier rows targets this slice.

## Plan errors (reported, not fixed)

1. **Three trigger statements for the dual simplex.**
   - §26.5: "measured miss: the FE-18 falsifier, or the M2 warm-start and SLP benchmark missing the M3 budget".
   - §61.1: "**Trigger** (build it): a profiled ≥ 2× end-to-end season gain at matching proof quality is projected, or
     BET-06's falsifier fires".
   - §72.7 BD-249 acceptance: "Split on the BD-097 miss once BD-129 closes, or on the BD-130 latency miss".

   Only the last one names producing beads.
2. **§60.9 935 row covers only QP.** It reads "an inequality-active reconciliation or QP is requested while no QP
   backend is admitted, OPEN-OWN-17". The P1 owner default (S3) says "An unadmitted backend refuses 935
   `opt_backend_not_admitted`". The row's trigger text should cover any unadmitted backend.
3. **KILL-FA-01 vs G-M3-FA.**
   - §66.6 G-M3-FA: "Fail → KILL-FA-01".
   - §67.2 KILL-FA-01 trigger: "FA stays RED, or lacks `BBL60` or RIN units".

   A G-M3-FA failure on a cent difference meets neither trigger clause, so the "Fail →" route has no kill condition to
   fire.

## Questions for the lead

1. **935 erratum.** Should §60.9's 935 trigger be widened to "a solve routed to a backend without an admission receipt"
   (P1 owner S3), and §61.6 updated to match? BD-128 now applies the wide reading.
2. **SLP benchmark trigger.** Should §26.5's M2 warm-start and SLP benchmark be a registered trigger producer for
   BD-249? If so, which bead produces it? BD-249.1 now lists it as observed only.
3. **KILL-FA-01 on a gate failure.** Should §67.2's KILL-FA-01 trigger add "or G-M3-FA fails on the candidate"?
   BD-245.3 applies the fallback through the gate's scoped disposition and leaves the kill record unchanged.
4. **Partition replay owner.** The `forl-verify` partition replay is assigned to BD-377.2 (principle 4, first
   producer), and a request asks BD-207 to list it. Confirm it should not move to a forl-verify bead.
5. **Dev-dependency reading.** forl-plan integration tests take forl-opt as a dev-dependency (a dev-only reverse
   edge). Confirm that the §60.5 layering lint accepts this; BD-042 already reports dev-only closures separately.
6. **G-XT-04 at M3.** The tank-capital consumer runs as a forl-plan `rights-graph` adapter, because forl-capital
   appears at M4. Confirm, or name an M3 home.
7. **Priorities.** BD-138 and BD-377 now sit at br p0 while the plan priority says P1, because both are on the M1
   critical path between p0 beads. Confirm.
