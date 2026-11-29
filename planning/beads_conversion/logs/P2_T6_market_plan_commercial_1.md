# P2 polish log · T6_market_plan_commercial_1

Theme: the commercial chain from M1 to M3, across market, plan and settlement: market factor model (FE-09/FE-32, cracks
in $/bbl, FE-37), Slate plan certificates and bound framing, KILL-CVC, the two G-REG-06 scopes, confirmation seeds and
the FX-EDR fixtures. The work was checked against the treasury, capital and scheduling consumers (BD-243, BD-264,
BD-263).

Reviewed 49 beads; changed 23 (structural 4, substantive 13, marginal 6). New description texts are in
`planning/beads_conversion/desc_P2/<ref>.md`. Every write used `--if-unchanged`, and none conflicted.
`br dep cycles --json` is empty after the six new edges. `check_br.py --ids <49 refs>` reports 0 errors.

## Requests file

- **Generic row** ("any bead whose verbatim plan acceptance changed in P1"): applied and marked
  `APPLIED T6_market_plan_commercial_1`. Five plan beads had stale quotes: BD-129, BD-130, BD-137, BD-138 and BD-139.
  Two children quoted BD-139's stale parent text: BD-139.1 and BD-139.3. All seven were refreshed, and every P1
  addition was kept. A re-check shows that every plan bead in the slice now quotes its current plan acceptance.
- **Rows appended for outside beads:**
  - BD-032: list BD-133.2 and `registries/factors.toml`.
  - BD-183: list BD-181 and BD-177.
  - BD-063, BD-312 and BD-067: list BD-134.

## Changed beads

| Ref | br id | Change | Class |
|---|---|---|---|
| BD-133.2 | forl-market-2-pq71 | Added edge → BD-032 (forl-registry, the S0 parser). Named `registries/factors.toml` (§28.10, §60.7; digest-pinned). An unknown or unpinned factor refuses 803. A `ReconstructedLatest` vintage offered as historical refuses 510 `vintage_not_observed` (FE-37, INV-DATA-14). New tests `factor_unpinned_803` and `reconstructed_latest_510`. The registry digest is now logged. | structural |
| BD-134 | forl-imp1-0w1o | Added edges → BD-063 (EIA-820 capacity), BD-312 (PSM PADD balances, CER runs) and BD-067 (CER/StatCan). These replace the unnamed "External … Fenceline beads" input. CEC balances come via BD-011/BD-375, with a 508 `UseGrant` rule and a Guidance fallback. | structural |
| BD-177 | forl-g-recon-v21i | Added edge → BD-183 (sealed key, `DesignId`/`BatteryId` for the replicates). The §66.4 G-M1-RECON row is refreshed with its OC. The stale "the plan does not give the OC" and "Erratum proposed" text is gone. FE-37 is re-attributed (PH-12 is the EDR site-scale arm). | structural |
| BD-181 | forl-blame-rjpj | Added edge → BD-183 (the forl-arena crate and dev lane that run the 32 counterfactual CRN branches, §27.7, §42.6), with an Inputs bullet. | structural |
| WP-M1-04 | forl-wp-m1-04-30i | The refusal summary gains 510 `tree_conditioned_on_unavailable_info` (fix `Reanchor`, Red certificate) and 716 for a `TerminalBridge` mismatch. New bullets cover L-9 checker independence and the later-phase seams (`ExecutionReport`, §32.3 filtration for BD-264, BD-263). The e2e scenario asserts L-9 and the 510 tree arm. | substantive |
| BD-129 | forl-checker-jfjt | L-9 `check-scope` is now binding, not Guidance (the plan acceptance names it). Acceptance item and verbatim quote updated. Stale open question removed. | substantive |
| BD-377 | forl-nonantic-wp2y | Acceptance item for 510 `tree_conditioned_on_unavailable_info` (registered §60.9 subcase, fix `Reanchor`, Red certificate). Refusal table and log fields updated. Stale "Guidance" open question corrected. New Design bullet: `PlanCertificate.execution: Option<ExecutionReport>`. Capital consumer corrected to BD-264 (M4 A1, M5 scoring), not "§32, M5". | substantive |
| BD-135 | forl-calmkt-2n70 | New test `vintage_not_observed_510` (FX-EDR-17: 100 not 80) and an acceptance item for the refusal it already listed. | substantive |
| BD-136 | forl-bet07-6ad3 | Verdict-ladder gap closed: an initial readout below 75% is falsified, and the kill is decided only after the amendment retest. The fail-closed handling is marked Guidance and raised with the lead. New test `initial_below_75_no_direct_fire`. | substantive |
| BD-137 | forl-g-mkt02-tqgk | Acceptance item and §66.4 quote now use the pooled-panel ensemble test (a random-walk or PD-06 generator fails it; 715 when undeclared). "Erratum proposed" replaced by "applied". Verbatim quote refreshed. | substantive |
| BD-138 | forl-contract-ewhh | Fixed the contradiction "produces no gate": the bead records `G-REG-06:transaction`. All eight §29.5 arms are now in acceptance, with one test each. Fail → unscreened input stays refused. Added the `gate` log profile and label `log:gate`. Verbatim quote refreshed. | substantive |
| BD-139 | forl-rulebook-onfd | G-REG-06 work rescoped to `:edge-tuples` (acceptance, gates, logs, DoD). Planted defects: naive 25%, Unknown-as-Clear, list-only clear. Honest controls: clear fixtures and the honest fixed point. `PermittedUnderGrant` moves to BD-138's scope per G09-I4. G-REG-05 704 subcases added (`credit_vintage_ineligible`, `deficit_carry_prohibited`). BD-243 phase corrected to M3. Verbatim quote refreshed. | substantive |
| BD-139.2 | forl-rulebook-2-w8j3 | The 704 verdicts carry the §60.9 subcases `credit_vintage_ineligible` and `deficit_carry_prohibited` (fix `SupplyInput { field: credits }`, account state recorded) in design, acceptance, tests and failure modes. | substantive |
| BD-139.3 | forl-rulebook-3-zlzy | Licence layering: the rulebook returns licence coverage, and BD-138 assembles `PermittedUnderGrant`. Gate-arm logs use `G-REG-06:edge-tuples`. Parent quote refreshed. | substantive |
| WP-M1-06 | forl-wp-m1-06-6av | Success Criteria: G-REG-06 in two scopes (BD-139 `:edge-tuples`, BD-138 `:transaction`). The pooled unit-root text replaces the "logged as plan inconsistency" note (now resolved in the plan). `registries/factors.toml` named. The e2e writes both scoped records. Epic acceptance field kept in step. | substantive |
| BD-217 | forl-credfix-1wgi | Hedge fixtures exercise INV-CON-03: 821 `trading_effect_tags_missing` and 704 `position_limit_exceeded` (§60.9, P1 G14-I7), in acceptance, tests and failure modes. Added `refusal` and `gate` (G-VV-RG2-06) log records. | substantive |
| BD-243.3 | forl-treas-3-x0cj | RIN retirement refusals named: 704 subcases from the forl-rulebook rule card, with account state. INV-CON-03 regulatory limits are kept separate from `HedgeMandate` breaches. New tests and an e2e assertion. `refusal` log fields itemised. | substantive |
| BD-130 | forl-g-opt-ad32 | Verbatim quote refreshed (it carried an extra sentence). | marginal |
| BD-139.1 | forl-rulebook-1-b5al | Parent verbatim quote refreshed (G-REG-06 two scopes). | marginal |
| WP-M1-09 | forl-wp-m1-09-8rc | Crates line follows the §71.3 row. Corrected the misattribution "reconciliation uses the stock-flow observation model of FE-37": the site-scale rules are EDR PH-11/PH-12 and INV-TIE-01, and FE-37's `StockFlowObservationModel` (§51.4 step 4) is context. | marginal |
| BD-176 | forl-recon-n4th | The same FE-37 re-attribution: context only, not implemented in forl-recon. | marginal |
| BD-176.2 | forl-recon-2-ztw5 | The same FE-37 re-attribution. | marginal |
| BD-243 | forl-treas-fsl9 | Refusal summary names the RIN retirement 704 subcases and the INV-CON-03 upstream screen. | marginal |

## Reviewed and unchanged

| Ref | br id | Reason |
|---|---|---|
| BD-127 | forl-plan-mzv9 | `PlanCertificate` fields match §26.3. The 933 subcase is correct. BD-263 and BD-377 consumers are named. |
| BD-128 | forl-opt-ebv9 | Backends and pins match §26.5/§59.3. The Clarabel/OPEN-OWN-17 gate is intact. |
| BD-133 | forl-market-3ol2 | Crack in $/bbl (FX-EDR-14), FE-32 γ and the BD-264 consumer are all correct. |
| BD-133.1 | forl-market-1-tyy7 | C321 formula, negative cracks, FE-32 and the ×42 mutants are correct. |
| BD-176.1 | forl-recon-1-p76h | Lift pin, GB-24/GB-25 values and code map are correct. |
| BD-176.3 | forl-recon-3-wmwj | Shapley toy, 851, 715, 205 and 314 are correct. |
| BD-178 | forl-iw07-gzvj | FE-25 numbers recomputed: 2.8016² and 3.8574² ratio 1.896; $70k/d grounding is correct. |
| BD-182 | forl-h000-ujwh | BET-13 readout ladder and the P1 G09-I7 715 rule are intact. |
| BD-307 | forl-regtie-vlo4 | The G09-I8 test-package split and the FX-EDR-13 arms are correct. |
| WP-M2-01 | forl-wp-m2-01-hq8 | Fresh server-held subblocks, α_i = α/[i(i+1)] and the FX-EDR-01/10/14 values are correct. |
| BD-214 | forl-confirm-5d5e | 719 on mint; leakage probe; α_i values recomputed (0.025 … 2.0·10⁻⁷). |
| BD-215 | forl-g-gym05-2ff8 | OC recomputed: 0.981/0.875/0.330/0.036 at R = 400; 0.846/0.033 at R = 1,200; CP 0.01918/0.02018. |
| BD-216 | forl-g-gym04-1vo0 | G-GYM-04 and KILL-GYM-MARK rows match §66.5/§67.2. |
| BD-218 | forl-iw26-5kel | The OC rule (G09-I7) is present. W2 arm waits for M5. |
| BD-219 | forl-bet04-comp | Consistent with BD-178 ($52.5k/d) and `IdentCert`. |
| BD-220 | forl-geosa-isr4 | §48.15 inputs, 202 and 508 rules are correct. |
| BD-221 | forl-gfa-8tpm | The arm verdicts "Record the measurement" match §70.17. |
| BD-284 | forl-g-mkt05-mi4q | Matches the §66.5 row: FX-EDR-11 606 `executable_arbitrage_in_world`, honest control and RIN timing arms. |
| BD-285 | forl-g-thermo2-qsiv | Consistent with the §66.2 G-SUB-THERMO M2 arm. |
| BD-328 | forl-oracledev-ey7b | Oracle-only slice and Untested rules are correct. |
| BD-329 | forl-seedpk-xi3l | The WK0 OPEN-OWN-02/04 rows (506) from P1 are present. |
| BD-338 | forl-f10readout-x0s2 | KILL-RET-LEDGER Pending rule and minimum denominator are correct. |
| WP-M3-01 | forl-wp-m3-01-52h | Downstream BD-264/BD-369 seams are named. FE-32 is used for continuation γ. |
| BD-243.1 | forl-treas-1-q1rm | (31.14) `OwnerValue` with FE-32 γ; BD-264 consumer named. |
| BD-243.2 | forl-treas-2-8rwg | FX-EDR-12 LCM cases and 821 `lcm_bounds_missing` are correct. |
| BD-243.4 | forl-treas-4-u1f5 | Holds the epic acceptance verbatim. Margin waterfall is in $/bbl. |

**KILL-CVC.** No bead in this slice states or decides it. The decider is BD-192 (WP-M1-11), so there was nothing to
align here.

## Plan errors found (quoted; plan not edited)

1. **§66.9 G-REG-06 row.** The owner column reads only "forl-rulebook", and the row lists every §29.5 arm in one
   predicate:
   > "| G-REG-06 | §30.7 | M1 | K | INV-REG-04: clear fixtures proceed; … prohibition at a later performance event,
   > and `Unresolved` → `sanctions_ownership_unresolved`; … | unscreened input stays refused | forl-rulebook |"

   §29.5, §72.7 (BD-138, BD-139) and §70.17 now record the gate in two scopes: BD-139 `:edge-tuples` in forl-rulebook
   and BD-138 `:transaction` in forl-contract. The §66.9 row should name both owner crates and both scopes.
2. **§72.2 "Bead-level edges held in `br` only".** The list does not contain the six P2 edges added here:
   - BD-133.2→BD-032
   - BD-134→BD-063
   - BD-134→BD-312
   - BD-134→BD-067
   - BD-181→BD-183
   - BD-177→BD-183

   If the lead keeps that list complete, they need adding.

## Questions for the lead

1. **BD-136, BET-07 / KILL-MKT-01.** §3 and §67.2 define the amendment retest only for 75 to < 85% ("At 75 to < 85% the
   regime amendment is re-tested only on held-out origins the failed readout did not use"). The kill fires on
   "coverage < 75% after the regime amendment".

   The plan does not say what happens when the initial readout is below 75%. The bead now applies a fail-closed
   Guidance reading:
   - the readout is falsified and claims are withheld;
   - a registered amendment is retested on unused origins, and the kill is decided on that retest;
   - with no amendment, or too few unused origins, the retest is `Untested` and KILL-MKT-01 stays Pending.

   Please confirm, or rule that an initial readout below 75% fires the kill directly.
2. **StudyDecl producer edges.** BD-177, BD-178, BD-182, BD-136 and BD-181 freeze a `StudyDecl` and refuse 715, but
   none has BD-184 (the dev-lane `StudyDecl` endpoint) as an ancestor. M0 beads (for example BD-078) also use
   `StudyDecl`, so the type's producer is unclear. I added no edge. Should the M1 study beads depend on BD-184?
