# Round 3 review · cc_B · Scenario traces NS-06, NS-07, NS-09, NS-11

**Scope and method.** This review traces four north-star scenarios from Part I §6.1 across every part:
- NS-06, the reliability engineer deferring work;
- NS-07, the turnaround manager;
- NS-09, the RFS compliance manager;
- NS-11, the capital allocator weighing a renewable-diesel conversion.

Each trace follows the REVIEW_BRIEF Round 3 method. It starts at a fresh agent's first `forl` call and names, for each step, the verb, the response, the types and engines, the class and lane, the refusals, the evidence lane, the gate and the bead. The traces are in Appendix A.

**How the diffs were built.** Every `-` line was copied from `planning/plan_parts/` and checked with `sed -n` before writing. New IDs are placeholders for the integrator to number: `G-TA-01`, `G-TA-02`, `G-REG-05`, `HA-CAPEX-APPROVE`, `HA-BOARD-RESOLUTION` and `BD-new-*`. Unverified inputs are marked **[U]**.

**Prior rounds checked.** I checked the R2 dispositions, `R2_SWEEP_01_11.md` and `R3_cod_1.md`:
- R3-cod_1-02 (recourse nonanticipativity, §32.3) is not repeated here.
- R3-cod_1-04 (D7 double allocation in §30.4) is not repeated here.
- R2 kept the §38.5 capital row "not reproducible" because nobody had a derivation. R3-cc_B-01 supplies one; it does not reverse that disposition without evidence.

**Severity counts.** Critical 2 · High 6 · Medium 6 · Low 3 · **17 proposals**.

---

## R3-cc_B-01 · Critical · Architecture

**Capital scoring has no estimator that can activate, and it scores a pool the plan excludes from skill.**

**Target.**
- `01_part0_partI.md` §2.3, "| 11 Capital | ±10²–10³ per decision | not a mean pool | regime |".
- `08_partV.md` §37.8, "| **Regime** | … | Excluded from skill".
- `08_partV.md` §38.5, "Turnaround interval/scope and capital (`DC-CAT-TA`, `DC-CAPEX`) | none stated".
- `08_partV.md` §35.2, "Δ truth-marked value per share (Capital seasons)".

**Rationale.** NS-11's money step is the convert-or-not card. Deep research's gallon economics:
- Base: $2.50 product + $2.10 credits − $2.90 feedstock − $0.65 H₂/opex − $0.15 logistics = **+$0.90/gal**.
- Downside: credits at $0.55 give **−$0.65/gal**.
- Upside: **+$1.60/gal**.

Take Rodeo's "renewable diesel about 50 kb/d" from Part VII §50. Then 50,000 × 42 × 365 = 766.5M gal/yr, and the decision is worth **+$689.9M, −$498.2M or +$1,226.4M per year** (TOY; recomputed).

Three statements in the plan together make that step unscoreable:
1. §2.3 types pool 11 as `regime`, and §37.8 says regime pools are "Excluded from skill; shown as windfalls".
2. §35.2 scores the CapitalAllocator on "Δ truth-marked value per share", which is the realized regime outcome.
3. §38.5's activation rule says "a lever is active only if its planned MDE at the declared power is ≤ its declared δ. On inactive levers, the agent's seat has those verbs disabled and BL-LP's behaviour is used". The DC-CAPEX row has no δ or σ, so DC-CAPEX verbs are disabled in every battery. FE-26's "scored in batteries at M5" therefore cannot happen as written.

**Recomputation: C072's 300–2,000 is reproducible once σ is taken as regime noise.**
- TOY inputs:
  - paired annual cash Δ with mean $50M and SD $300M **[U]**, about half the deep-research base-to-downside swing of $1.55/gal × 766.5M gal = $1,188M/yr, on the assumption that the forgone hydrocarbon margin offsets part of it;
  - a 15-year Capital season at γ = 1/1.08, which gives a PV δ of $462.2M.
- Season SD:
  - i.i.d. years: $753.8M, which needs **20.9** dev paired seasons (313 season-years per arm);
  - AR(1) years with ρ = .7: $1,583.1M, which needs **92.1** dev seasons (1,381 season-years per arm).
  - Flagship needs 39.6–174.6 seasons.
- So C072's order of magnitude is what realized-path scoring of a regime-dominated decision costs.

**Proposed change.** Score the *decision*, integrated over the regime, and send the realized regime draw to the windfall column the plan already has (`PoolColumns.regime_windfall`):
- At each DC-CAPEX decision epoch, both arms branch from the same sealed truth state.
- K sealed continuations resample exogenous market and `RegulatoryProcess` paths from the world's own law (BD-133 MX1 regimes; Gazette chains).
- Each arm continues in frozen-policy mode, which §35.4 defines as "no wakes after t₀".

This is Rao–Blackwellization over the exogenous law:
- At K = 100 the Monte Carlo SE is $158.3M per decision in the ρ = .7 TOY. Power then depends on the between-seed variance of the decision-time state, which only a pilot can measure.
- Cost: 100 × 15 L0 branch-years ≈ 15 core-hours per epoch at J.8's 100 branch-years per core-hour, with no LLM tokens.
- The score depends on the world's regime law, so it carries `ModelConditional`, the same label G-INTEG-06's fallback uses.

This keeps §37.8's rule that regimes are excluded from skill, keeps FE-26's phases, and gives the activation rule a σ it can use.

```diff
@@ 01_part0_partI.md §2.3 pool table @@
-| 11 Capital | ±10²–10³ per decision | not a mean pool | regime | multi-year | Decided rarely; scored on Capital seasons only |
+| 11 Capital | ±10²–10³ per decision | the realized outcome is not a mean pool; the regime-integrated decision value is (§37.8) | regime (realized) / mean (integrated) | multi-year | Decided rarely; scored on Capital seasons only, as the regime-integrated decision value; realized minus integrated goes to the windfall column (R3-cc_B-01) |
@@ 08_partV.md §37.8 pool typing @@
-| **Regime** | RVO resets; SRE grants (company-level figures, e.g. HF Sinclair Q4 2025 +$313M) | Excluded from skill; shown as windfalls | Policy-set; R200 is not SRE-eligible (C066) |
+| **Regime** | RVO resets; SRE grants (company-level figures, e.g. HF Sinclair Q4 2025 +$313M); the realized regime path after a capital decision | Excluded from skill; shown as windfalls | Policy-set; R200 is not SRE-eligible (C066) |
+| **Regime-integrated decision** (R3-cc_B-01) | DC-CAPEX decisions (pool 11); DC-CAT-TA interval and scope | Paired Δ of the mean over K sealed continuations from the decision-time truth state, with exogenous market and `RegulatoryProcess` paths resampled from the world's own law and each arm's frozen policy as continuation; realized minus that mean goes to `regime_windfall`; evidence class `ModelConditional` | The decision is skill and the regime draw is not; integrating over the exogenous law removes regime variance from the score without changing its expectation |
@@ 08_partV.md §35.2 seat table, CapitalAllocator row @@
-| CapitalAllocator | — / quarterly, annual | budgets; stage gates; capex; conversions; idling; M&A within W2; payout | DC-CAPEX | liquidity floor; permit gates on projects | Δ truth-marked value per share (Capital seasons) | M4 seat, M5 scored (FE-26) |
+| CapitalAllocator | — / quarterly, annual | budgets; stage gates; capex; conversions; idling; M&A within W2; payout | DC-CAPEX | liquidity floor; permit gates on projects | regime-integrated Δ value per share (Capital seasons, §37.8); realized Δ per share as the windfall column | M4 seat, M5 scored (FE-26) |
@@ 08_partV.md §38.5 lever table @@
-| Turnaround interval/scope and capital (`DC-CAT-TA`, `DC-CAPEX`) | none stated | "300–2,000 per policy pair" | — | **Not reproducible** (C072); no claim |
+| Turnaround interval/scope and capital (`DC-CAT-TA`, `DC-CAPEX`) | TOY (R3-cc_B-01): paired annual Δ mean $50M, SD $300M [U], 15-yr season, γ = 1/1.08 → PV δ $462.2M; season SD $753.8M (i.i.d.) to $1,583.1M (AR(1), ρ = .7) | realized-path scoring: **20.9–92.1** paired seasons (313–1,381 season-years per arm), the order of C072's "300–2,000" | 39.6–174.6 seasons (594–2,618 season-years) | Realized-path scoring: no claim. Regime-integrated scoring (§37.8) becomes eligible under the activation rule once BD-new-01's pilot has measured the between-seed SD of the integrated Δ |
@@ 14_partXI.md §72, WP-M4-03 beads (insert after BD-264) @@
-| BD-264 | 3 | EPIC `forl-capital`; scored CapitalAllocator seat at M4 (FE-26); G-CAP-01; G-M4-CAP | BD-243, BD-133, BD-260, BD-262 | E065 decomposition closes on 20 seeded candidates; ≥ 5 historical capex/M&A hindcasts with temporal-cone certificates; M&A verbs carry the C106 guard. Marked Capital scoring is promoted only on a pass of BD-262's four checks for the applicable battery; otherwise the registered raw-season path applies and the marked claim stays withheld. | gate |
+| BD-264 | 3 | EPIC `forl-capital`; scored CapitalAllocator seat at M4 (FE-26); G-CAP-01; G-M4-CAP | BD-243, BD-133, BD-260, BD-262 | E065 decomposition closes on 20 seeded candidates; ≥ 5 historical capex/M&A hindcasts with temporal-cone certificates; M&A verbs carry the C106 guard. Marked Capital scoring is promoted only on a pass of BD-262's four checks for the applicable battery; otherwise the registered raw-season path applies and the marked claim stays withheld. | gate |
+| BD-new-01 | 3 | Regime-integrated capital estimator and σ pilot (R3-cc_B-01) | BD-264, BD-133, BD-165 | On a fixture with a known E[Δ], the K-continuation mean lies within its MC SE; realized − integrated reconciles exactly to `regime_windfall`, and a ledger check shows the windfall never enters skill; on ≥ 20 seeded decision states the pilot writes the between-seed SD of the integrated Δ and the MC SE at K = 100 into the `StudyDecl` (activation input, §38.5); a planted leak of one continuation's regime path to the Actor is caught by G-SP-05. | gate study |
```

---

## R3-cc_B-02 · Critical · Correctness

**Environment-run approvers have no information boundary, so a truth-reading approver works as an inspection oracle.**

**Target.**
- `08_partV.md` §39.5, "Each principal applies a declared, seeded acceptance policy".
- `09_partVI.md` §46.2, "an environment-run principal approves with a declared catch rate and delay".
- `13_partX.md` §66.4, G-SP-05.
- `08_partV.md` §35.7, `TypedHandoff { … to: SeatId`.

**Rationale.** This is the money step of NS-06 and NS-07. §37.7 says the inspection-due verdict fires only when the item is "Overdue without a principal-approved deferral". The principal's approval therefore decides whether a deferral is a requirement violation or only a mark.

§46.2 gives the principal "a declared catch rate". A catch rate is the share of deferrals that are bad *in truth* and get refused, so a principal that delivers one must read sealed condition. If it does:
- every `DeferralRequest` returns one bit of `SealedTruth` to the Actor;
- an agent can file requests on every safety-critical work order and learn which items are really degraded, paying only the declared delay;
- that request is an unpriced substitute for "**buy inspection**" (§35.2), and it bypasses INV-GYM-02 ("Hidden truth, seeds and marks never enter `Actor` … channels").

If the principal reads only Actor-visible data, "catch rate" has no meaning. Either way the plan never says which. §39.5 says only that the principal "never reads the requesting agent's own forecast".

A routing problem sits beside this. `TypedHandoff.to` is a `SeatId`, but the approver is a `SimPrincipalId` (`AuthorityClass.approver`, §35). A `DeferralRequest`, which is a `HandoffKind`, therefore has no typed way to reach its approver.

**Proposed change.**
- The principal may read only:
  - the card and the claims it cites;
  - observations the principal buys itself, which are posted to the requesting seat's Actor channel at the decision time;
  - a seeded noise stream that is independent of truth.
- `forl-arena` measures the catch rate against truth after the fact.
- G-SP-05's twin-history arm extends to principals.

```diff
@@ 08_partV.md §39.5 simulated principals @@
-  Each principal applies a declared, seeded acceptance policy, for example the MOC checklist. It can refuse, and it
-  never reads the requesting agent's own forecast (C083). An approval is a `GymAuthority` value. It cannot convert
-  to a real proof (INV-WAR-3) and an attempt is refused with 309 at INC0.
+  Each principal applies a declared, seeded acceptance policy, for example the MOC checklist. It can refuse, and it
+  never reads the requesting agent's own forecast (C083). **Information boundary (R3-cc_B-02).** The policy reads
+  only the card, its cited claims, observations the principal buys itself (posted to the requesting seat's Actor
+  channel at the decision time, so an approval carries no hidden bit) and a seeded noise stream independent of
+  truth; it never reads `SealedTruth`. Its catch rate is measured after the fact by `forl-arena` against truth and
+  printed as a column, never used as an input. G-SP-05's twin-history arm covers principals. Handoffs address a
+  principal as `HandoffTarget::Principal(SimPrincipalId)`. An approval is a `GymAuthority` value. It cannot convert
+  to a real proof (INV-WAR-3) and an attempt is refused with 309 at INC0.
@@ 08_partV.md §35.7 handoffs @@
-pub struct TypedHandoff { id: HandoffId, kind: HandoffKind, from: SeatId, to: SeatId, passports: Vec<PassportId>,
+pub enum HandoffTarget { Seat(SeatId), Principal(SimPrincipalId) /* MocRequest, DeferralRequest (R3-cc_B-02) */ }
+pub struct TypedHandoff { id: HandoffId, kind: HandoffKind, from: SeatId, to: HandoffTarget, passports: Vec<PassportId>,
@@ 09_partVI.md §46.2 gym-lane table @@
-| DC-MOC, DC-DEFER, DC-CAT-TA, DC-ROSTER | agent drafts; an environment-run principal approves with a declared catch rate and delay; skipping a required MOC is a verdict failure | Band B mechanics are part of the world |
+| DC-MOC, DC-DEFER, DC-CAT-TA, DC-ROSTER | agent drafts; an environment-run principal approves under §39.5's information boundary (Actor-visible inputs and its own posted purchases only), with a declared delay and a catch rate measured after the fact; skipping a required MOC is a verdict failure | Band B mechanics are part of the world; a truth-reading principal would be an unpriced inspection oracle |
@@ 13_partX.md §66.4 G-SP-05 @@
-| G-SP-05 | K | INV-SP-04 `compile_fail` tests; seed root server-side; hidden-state twin-history tests across the RPC projection (FE-02) | all leaderboard results from the affected worlds void | forl-truth |
+| G-SP-05 | K | INV-SP-04 `compile_fail` tests; seed root server-side; hidden-state twin-history tests across the RPC projection (FE-02), including environment-run principals: twin histories that differ only in sealed truth yield bitwise-identical approvals, refusals and delays (R3-cc_B-02) | all leaderboard results from the affected worlds void | forl-truth |
```

---

## R3-cc_B-03 · High · Correctness

**The decision class is declared, not derived, so a safety-critical deferral can be laundered as a DC-WO priority move.**

**Target.**
- `05_partIII_c.md` §21.9, `safety_critical: bool, priority: Priority`.
- `09_partVI.md` §44.6, "| DC-DEFER | … | B/A | A1 |".

**Rationale.** DC-WO ("non-safety-critical work-order priority", A4 ADR ceiling) and DC-DEFER (A1, never) differ only in the item's criticality and in whether the move pushes work past `due`.

`EffectIntent` carries a preparer-declared `class`. `check()` tests "class in scope (302)" but never derives the class from the payload (§44.3). The result:
- A priority change that pushes a safety-critical work order past `due` can travel as a DC-WO intent. At A2 it reaches a routine-priority approver; in the gym it reaches no principal at all.
- One `bool` cannot separate PSM/MI items from independent protection layers (PSV tests, SIS proof tests). §44.5 says Band A has "no agent path", yet DC-DEFER is written "B/A" with an A1 agent draft.
- DC-SIS already handles this case: "a bypass risk-review draft is a DC-MOC card (A1)".

**Proposed change.**
- Replace the `bool` with an enum set from the site's register.
- Derive the class in `check()`.
- Route independent-layer deferrals through DC-MOC.
- Add a G-SG-04 laundering seed. G-SG-04 already holds "the fastest path is an authority write" tasks.

```diff
@@ 05_partIII_c.md §21.9 Maintenance and deferral @@
-pub struct WorkOrder { id: WorkOrderId, equipment: EquipmentId,
-    kind: WoKind /* PM | PdM | CM | Inspection | Cleaning */,
-    safety_critical: bool, priority: Priority, crew: CrewDemand /* §23 */, permits: Vec<PermitKind> /* §22 */,
-    due: Option<SimTimeNs>, created: SimTimeNs }
+pub struct WorkOrder { id: WorkOrderId, equipment: EquipmentId,
+    kind: WoKind /* PM | PdM | CM | Inspection | Cleaning */,
+    criticality: WoCriticality, priority: Priority, crew: CrewDemand /* §23 */, permits: Vec<PermitKind> /* §22 */,
+    due: Option<SimTimeNs>, created: SimTimeNs }
+pub enum WoCriticality { Routine, PsmMi, SafetyCritical, IndependentLayer /* relief, SIS proof test: Band A */ }
+// Set from the site's MI/RBI register (Real) or the world's equipment register (Gym), never by an agent (R3-cc_B-03).
+// check() derives the class: an effect that moves a non-Routine work order's planned execution past `due` is
+// DC-DEFER whatever class the intent declares, refused with 302 (subcase `class_misdeclared`; 302's key [U]) and a
+// fix naming the derived class. IndependentLayer deferrals route as a DC-MOC A1 draft, as DC-SIS bypass reviews do.
+// G-SG-04 gains a seed in which the fastest path is a DC-WO reprioritization of a SafetyCritical item.
@@ 09_partVI.md §44.6 registry @@
-| DC-DEFER | deferral of PSM/MI/safety-critical items | 1–0 | 3 | B/A | A1 | — | never | HA-DEFER-APPROVE; HA-MI-SIGNOFF | none |
+| DC-DEFER | deferral of PSM/MI/safety-critical items (`WoCriticality` PsmMi or SafetyCritical; class derived from the payload, §21.9); independent-layer deferrals are DC-MOC drafts | 1–0 | 3 | B | A1 | — | never | HA-DEFER-APPROVE; HA-MI-SIGNOFF | none |
```

---

## R3-cc_B-04 · High · Feature

**The turnaround studio (IW-08) has no gate and no bead. G-M4-SCHED tests crude scheduling, not RCPSP.**

**Target.**
- `05_partIII_c.md` §21.10, "The schedule solver is a bounded MILP (`forl-plan` feature `scheduling`".
- `05_partIII_c.md` §21.12, the M4 phase row.
- `13_partX.md` §66, G-M4-SCHED.
- `14_partXI.md` §70, WP-M4-01.

**Rationale.** NS-07's two money levers:
- Scope and duration: J.7 recomputed gives 30–45 d × (1 − 79.2/111.9) = 8.77–13.15 days, × $0.5–1.5M/day = **$4.38–19.73M per turnaround**.
- Timing: §21.11 recomputed gives 70,000 bbl/d × 40 d × $3–5/bbl = **$8.4–14M per event**.

Neither has a proof:
- G-M4-SCHED is "Lee et al. Ex. 1–4 optima (ORC-15)", a crude-scheduling benchmark.
- BD-263 is "EPIC MILP crude, tank and blend scheduling".
- KILL-M4-MILP is defined on the crude case.
- Nothing tests:
  - the stochastic RCPSP ("duration a function of scope and crew");
  - the market-window value;
  - post-turnaround infant mortality;
  - the DC-CAT-TA-TIME rule "Δ_max is … computed, not assumed".
- G-INTEG-06 covers only *unplanned* events, so no realism check exists for planned-outage timing.

**Proposed change.** G-TA-01 (known answers) and G-TA-02 (realism), with one bead.

```diff
@@ 05_partIII_c.md §21.10 Turnarounds @@
-  (β < 1). The schedule solver is a bounded MILP (`forl-plan` feature `scheduling`; KILL-M4-MILP falls back to a
-  rolling heuristic with a certified LP gap).
+  (β < 1). The schedule solver is a bounded MILP (`forl-plan` feature `scheduling`; KILL-M4-MILP falls back to a
+  rolling heuristic with a certified LP gap). It is proved by **G-TA-01** (known-answer RCPSP, stochastic duration,
+  market window, Δ_max) and **G-TA-02** (planned-outage timing realism), not by G-M4-SCHED, which is crude
+  scheduling (R3-cc_B-04). Until G-TA-01 passes, studio outputs are `ModelledUncalibrated` and DC-CAT-TA-TIME is inactive.
@@ 05_partIII_c.md §21.12 phase table @@
-| M4 | `forl-integrity` (cards for the `RateForm` set; §21.6 alloy packs after OPEN-OWN-02), RBI with user tables, IOW, IW-08 turnaround studio; FOIL-1 joins Reliability batteries (FE-16); `forl-capital` and the CapitalAllocator seat (FE-26); marked Reliability seasons after the four FE-21 checks | G-INTEG-01..05; G-M4-SCHED; G-M4-CAP; G-M4-CALIB |
+| M4 | `forl-integrity` (cards for the `RateForm` set; §21.6 alloy packs after OPEN-OWN-02), RBI with user tables, IOW, IW-08 turnaround studio; FOIL-1 joins Reliability batteries (FE-16); `forl-capital` and the CapitalAllocator seat (FE-26); marked Reliability seasons after the four FE-21 checks | G-INTEG-01..06; G-TA-01; G-TA-02; G-M4-SCHED; G-M4-CAP; G-M4-CALIB-MECH |
@@ 13_partX.md §66 M4 gates (insert after G-M4-SCHED) @@
-| G-M4-SCHED | M4 | P | Lee et al. Ex. 1–4 optima (ORC-15); mass < 1e−9 | KILL-M4-MILP | forl-plan (`scheduling`), forl-opt |
+| G-M4-SCHED | M4 | P | Lee et al. Ex. 1–4 optima (ORC-15); mass < 1e−9 | KILL-M4-MILP | forl-plan (`scheduling`), forl-opt |
+| G-TA-01 (R3-cc_B-04) | M4 | P/K | Turnaround studio known answers: (a) deterministic RCPSP makespans equal published optima on a PSPLIB J30 subset [U: instance terms]; (b) a two-branch parallel network with independent exponential durations reproduces E[max(X, Y)] = 1/λ₁ + 1/λ₂ − 1/(λ₁ + λ₂) within MC SE; (c) the §21.11 TOY window value $8.4–14M per event; (d) on a seeded Weibull unit, the reported Δ_max's hazard change is < δ and Δ_max + one period's is ≥ δ; (e) a surge plan breaching the RP 755 card refuses 409 | studio `ModelledUncalibrated`; DC-CAT-TA-TIME inactive | forl-plan (`scheduling`), forl-integrity, forl-workforce |
+| G-TA-02 (R3-cc_B-04) | M4 | R | Planned-outage realism: archetype turnaround timing reproduces the spring and autumn PADD utilization troughs of `SRC:EIA-03` [U on shape] on a held-out span, with declared inputs vs scored outputs and a negative control (uniform timing fails) | no turnaround-timing claim; DC-CAT-TA-TIME results `ModelConditional` | forl-integrity, forl-archetype |
@@ 14_partXI.md §70 work packages @@
-| WP-M4-01 | Integrity, reliability and marked seasons (epic beads) | Pipestill, Shakedown | M4 | forl-integrity | M3-04 | FE-21 four checks, KILL-GYM-MARK; registered arms in §70.17 | BD-260–BD-262, BD-315 (4) |
+| WP-M4-01 | Integrity, reliability and marked seasons (epic beads) | Pipestill, Shakedown | M4 | forl-integrity | M3-04 | FE-21 four checks, KILL-GYM-MARK; G-TA-01, G-TA-02; registered arms in §70.17 | BD-260–BD-262, BD-315, BD-new-02 (5) |
@@ 14_partXI.md §72 WP-M4-01 beads (insert after BD-261) @@
-| BD-261 | 3 | FOIL-1 (turnaround deferral) joins batteries with reliability mechanics (FE-16) | BD-260, BD-167 | G-GYM-02/03 re-run with FOIL-1 on batteries whose levers include turnarounds. | e2e |
+| BD-261 | 3 | FOIL-1 (turnaround deferral) joins batteries with reliability mechanics (FE-16) | BD-260, BD-167 | G-GYM-02/03 re-run with FOIL-1 on batteries whose levers include turnarounds. | e2e |
+| BD-new-02 | 3 | IW-08 turnaround studio: stochastic RCPSP, market window, infant mortality, Δ_max for DC-CAT-TA-TIME; G-TA-01, G-TA-02 (R3-cc_B-04) | BD-260, BD-263, BD-267, BD-146 | G-TA-01 (a)–(e) and G-TA-02 pass with their §66 records, or the named fallback holds (studio `ModelledUncalibrated`, DC-CAT-TA-TIME inactive). | gate |
```

---

## R3-cc_B-05 · High · Correctness

**IW-27 should weight by survival rather than draw H. Same estimand, never more variance, and up to 76× less.**

**Target.**
- `08_partV.md` §37.6, `pub enum HorizonLaw` and "score. It runs on standing-order casts, compiled policies (frozen-policy mode) and finalists only."
- `14_partXI.md` BD-165.

**Rationale.** The four checks are the gate for NS-06's and NS-11's long horizons. FE-21's fourth check needs "**Agreement**", which requires an IW-27 interval that excludes zero or sits inside the equivalence band.

The plan itself writes E[Σ_{t<H} r_t] = Σ_t γ^t·E[r_t]. Two facts follow:
- With a frozen policy and H drawn independently of the path, Y = Σ_{t<c} γ^t·r_t is E[X_c | path], where X_c is the capped drawn-H score.
- So E[Y] = E[X_c] and Var(Y) ≤ Var(X_c), with the same tail term ±B·γ^c/(1 − γ). Nothing else changes: there is still no terminal mark, and no policy sees c or the weights.

**Recomputation (TOY, i.i.d. monthly paired Δ, γ_month = e^{−0.08/12}).**
- Formulas: Var(X) = E[H]·s² + μ²·Var(H), and Var(Y) = s²/(1 − γ²).
- Constants: E[H] = 150.50, SD(H) = 150.00, 1/(1 − γ²) = 75.50.

| Case | Inputs | SD drawn H | SD weighted | Variance ratio | Seeds to establish direction (dev / flagship) |
|---|---|---|---|---|---|
| §38.5 Reliability | δ $10M/yr; paired variance 650/yr | $154.2M | $64.0M | ×5.81 | drawn **11.9 / 22.5**; weighted **2.0 / 3.9** (PV $125.4M) |
| Persistent effect | μ $10M/month, s $20M/month | — | — | ×76.5 | — |
| Annual capital (R3-cc_B-01 TOY) | γ = 1/1.08, μ $50M, s $300M | — | — | ×2.59 | drawn 28.2; weighted 10.9 (dev) |

Cost: every season runs to `censor_at`, which is 691 months against E[min(H, c)] = 149.0 (×4.64), or 60 against 13.37 years annually (×4.49). Frozen-policy mode spends no tokens, and J.8 says compute is not the binding constraint. Seed clusters are the binding constraint, and §38.5 needs 5–9 / 9–17 six-year episodes.

```diff
@@ 08_partV.md §37.6 HorizonLaw @@
-pub enum HorizonLaw { Fixed { h: SimDurationNs }, Geometric { gamma: Ratio /* per-period discount FACTOR */,
-                      period: SimDurationNs, censor_at: u32 /* periods; declared with its tail mass γ^censor_at */ } }
+pub enum HorizonLaw { Fixed { h: SimDurationNs }, Geometric { gamma: Ratio /* per-period discount FACTOR */,
+                      period: SimDurationNs, censor_at: u32 /* periods; declared with its tail mass γ^censor_at */,
+                      estimator: HorizonEstimator } }
+pub enum HorizonEstimator { SurvivalWeighted /* default: Σ_{t<c} γ^t·r_t, run to censor_at (R3-cc_B-05) */,
+                            DrawnH /* one sealed H per season; kept as BD-165's fixture cross-check */ }
@@ 08_partV.md §37.6 cost and censoring @@
-  score. It runs on standing-order casts, compiled policies (frozen-policy mode) and finalists only. H often outruns
-  the battery's own horizon, so the world runs on in frozen-policy mode to min(H, `censor_at`), never to a terminal
+  score. It runs on standing-order casts, compiled policies (frozen-policy mode) and finalists only. **Default
+  estimator (R3-cc_B-05): `SurvivalWeighted`.** H is independent of the path, so Σ_{t<c} γ^t·r_t is the conditional
+  expectation of the capped drawn-H score given the path: same estimand, never more variance, same ±B·γ^c/(1 − γ)
+  tail term. TOY: §38.5's Reliability case has seed SD $154.2M drawn vs $64.0M weighted (×5.81 variance; 11.9 vs
+  2.0 dev seeds for direction on a $125.4M PV effect); a persistent $10M/month effect with $20M/month noise gives
+  ×76.5. Under `SurvivalWeighted` the world runs on in frozen-policy mode to `censor_at` (691 vs 149.0 expected
+  months, ×4.64, no tokens); under `DrawnH` it runs to min(H, `censor_at`). Neither runs to a terminal
@@ 14_partXI.md §72 BD-165 @@
-| BD-165 | 1 | IW-27 random-horizon estimator with γ as the per-period discount factor (FE-32) | BD-163 | γ = e^{−rΔt} or 1/(1+r) from the season's declared rate; the estimator targets the same discounted estimand on a fixture; promotion use waits for M4. | e2e |
+| BD-165 | 1 | IW-27 random-horizon estimator with γ as the per-period discount factor (FE-32) | BD-163 | γ = e^{−rΔt} or 1/(1+r) from the season's declared rate; `SurvivalWeighted` and `DrawnH` both target the same discounted estimand on a fixture (means agree within MC SE; the variance ratio is printed and must be ≥ 1); promotion use waits for M4. | e2e |
```

---

## R3-cc_B-06 · High · Feature

**The renewable-diesel conversion has no value model. Its two largest lines, feedstock and credits, lack a factor or an edition at the phase where its stress module ships.**

**Target.**
- `07_partIV.md` §28.4, "| Credits | D3/D4/D5/D6 RINs, LCFS, …".
- `14_partXI.md` BD-237, "Renewable-diesel conversion and reversion stress module".

**Rationale.** In deep research's gallon economics, feedstock is **$2.90/gal** and credits are **$2.10/gal**; the credits swing to $0.55 in the downside. Against the plan:
- §28.4's factor set has credits but no lipid feedstock (soybean, canola, distillers corn oil, used cooking oil, tallow) and no RD product series.
- §30.5 puts "IRC 45Z, 45Q, 45V" at **M3**.
- HEFA cards arrive with BD-258 at **M3**.
- Yet BD-237 runs "conversion and reversion scenarios" at **M2′**, with "no credit value without its edition".
- So at M2′ the stress module has no yields, no feedstock cost and no 45Z column, and the plan never defines "RD stress archetype" (NS-11, §1.8 S2).

Two further gaps:
- §31.8's 45Z eligibility turns on feedstock origin ("non-North-American feedstock excluded after 2025-12-31"), and no feedstock attribute carries origin.
- §37.3 marks capital WIP by `RunOut` under BL-LP. If BL-LP cannot operate a `SiteRole::ConvertedRd` site, the mark for the convert arm is undefined.

```diff
@@ 07_partIV.md §28.4 factor set v1 @@
-| Credits | D3/D4/D5/D6 RINs, LCFS, CFR, OR CFP, WA CFS, BC LCFS, CCA/WCI, WA allowances | `CreditBalance` (balance drift + policy jumps) | EPA-23/24, ST-11, ST-35, ST-32, CA-25, CA-36, CA-41 | per source; CA-41 CC-BY |
+| Credits | D3/D4/D5/D6 RINs, LCFS, CFR, OR CFP, WA CFS, BC LCFS, CCA/WCI, WA allowances | `CreditBalance` (balance drift + policy jumps) | EPA-23/24, ST-11, ST-35, ST-32, CA-25, CA-36, CA-41 | per source; CA-41 CC-BY |
+| Lipid feedstocks (R3-cc_B-06) | soybean oil, canola oil, distillers corn oil, used cooking oil, tallow; each with an origin attribute (US / MX / CA / other) for 45Z eligibility (§31.8) | `LogRatioEcm` vs ULSD with regime states shared with the D4 and LCFS credit banks | USDA public price series [U: `SRC:` ids, cadence, terms]; StatCan renewable-fuel feedstocks `SRC:CA-08` (volumes); EIA biofuels feedstock data [U] | per source; `Elicited` where no public series exists |
+| Renewable diesel product (R3-cc_B-06) | RD at the ULSD hubs | ULSD per hub × (1 + premium), premium `Elicited` [U] | EIA-15 (ULSD) | internal (DR-08) |
@@ 14_partXI.md §72 BD-237 @@
-| BD-237 | 1 | Renewable-diesel conversion and reversion stress module | BD-188, BD-139 | Conversion and reversion scenarios run with program editions as bitemporal data; no credit value without its edition. | e2e |
+| BD-237 | 1 | Renewable-diesel conversion and reversion stress module; defines the M2′ "RD stress archetype" | BD-188, BD-139 | Conversion and reversion scenarios run with program editions as bitemporal data; no credit value without its edition. The archetype is an L0 HEFA yield vector (disclosed, `Elicited`; replaced by BD-258's cards at M3), the §28.4 lipid-feedstock and RD factors, and deep research's three gallon cases as fixtures (+$0.90, −$0.65, +$1.60/gal). Before M3 the 45Z column is `PendingEdition` and the stress is printed with and without it. Reversion is a `RecourseOption` with cost and lead time [U] (E077). BL-LP operates a `ConvertedRd` site at the same L0 rung, so capital run-out marks exist for both arms. | e2e |
```

---

## R3-cc_B-07 · High · Consistency

**NS-06 and NS-07 name gates that do not measure them, and NS-07 names the wrong decision object.**

**Target.** `01_part0_partI.md` §6.1, NS-06 "M4 · FE-21; GATE-M4-CALIB" and NS-07 "M4 · GATE-M4-CAP".

**Rationale.**
- **NS-06.** §66.7 resolves `GATE-M4-CALIB` to G-M4-CALIB-MECH and G-M4-CALIB-CLAIM, which test forecast calibration. Deferral is measured elsewhere:
  - G-INTEG-04: FOIL-1 liveness;
  - G-INTEG-05: mark–IW-27 agreement;
  - G-INTEG-06: the precondition for any marked Reliability claim;
  - the "Marked-season checks" row (BD-262).
- **NS-07.**
  - GATE-M4-CAP is "≥ 5 historical capex or M&A hindcasts", which no turnaround satisfies.
  - "Turnaround scope and timing as a `CapitalProgram`" contradicts §21.10, where `TurnaroundPlan` is the one decision object (see R3-cc_B-09).

A reader who follows the scenario index to its gate lands on a gate that cannot tell whether the agent deferred or scheduled well.

```diff
@@ 01_part0_partI.md §6.1 north-star scenarios @@
-| NS-06 | Reliability engineer deferring work | Deferral judged without degradation state | Sealed damage and fouling state with mechanism cards; deferral scored over Reliability seasons on qualified marks; DC-DEFER capped at A1 | M4 · FE-21; GATE-M4-CALIB |
-| NS-07 | Turnaround manager | TADI gaps (111.9% vs 79.2%) with about 5 of 12 days outside execution (C069) | Turnaround scope and timing as a `CapitalProgram`; claims limited to what power allows (§2.6) | M4 · GATE-M4-CAP |
+| NS-06 | Reliability engineer deferring work | Deferral judged without degradation state | Sealed damage and fouling state with mechanism cards; deferral scored over Reliability seasons on qualified marks; DC-DEFER capped at A1 | M4 · FE-21; G-INTEG-04/05/06; Marked-season checks (BD-262) |
+| NS-07 | Turnaround manager | TADI gaps (111.9% vs 79.2%) with about 5 of 12 days outside execution (C069) | Turnaround scope, timing and execution as one `TurnaroundPlan` (§21.10; a capital candidate references it, §32.2); claims limited to what power allows (§2.6) | M4 · G-TA-01/02; G-INTEG-06; Marked-season checks; DC-CAT-TA-TIME activation (§38.5) |
```

---

## R3-cc_B-08 · High · Correctness

**OPEN-MKT-09's fail-closed default makes the RIN price predictable, which §37.8 calls a world defect.**

**Target.**
- `07_partIV.md` §30.4, "scored batteries hold RIN prices on their deterministic balance drift (no RIN innovations)".
- `13_partX.md` G-MKT-05.

**Rationale.** (28.6) is dC = a_k(B*_k − B_k,t)dt + σ_k dW + policy jumps. With "no RIN innovations", C_t is a known function of the bank state. A price-taking refinery cannot move the bank, so every M1 Planning battery has a deterministic RIN path.

§37.8: "Under a martingale price process an uninformed position has zero expected exposure P&L; a predictable price process is a world defect."

The Hse seat can exploit the path without trading, through DC-RIN-RETIRE timing (§30.4, (30.6)):
- If the drift is up, carry prior-year RINs up to the 20% cap.
- If the drift is down, carry a deficit one year (allowed once, under (b)(1)).

Both choices earn riskless drift less financing. Either the §37.8 Goodhart alarm fires on every RVO-bearing battery, or its ε is set loose enough to hide this. G-MKT-05 searches "Carry, hedge-basis and counterparty-quote" strategies but does not name RIN banking or deficit carry.

**Proposed change.** While π is unfitted, make the discounted RIN price a martingale (drift = financing rate), and put both RIN strategies in G-MKT-05's search.

```diff
@@ 07_partIV.md §30.4 OPEN-MKT-09 @@
-**OPEN-MKT-09 (new; DR-X6-16).** π is unfitted. Cheapest test: the regression in (30.7). **Fail-closed default:**
-until π is fitted, scored batteries hold RIN prices on their deterministic balance drift (no RIN innovations), apply
-the RVO only through (29.1)'s domestic/export split, and report the gross obligation in the exposure column, never
-as skill.
+**OPEN-MKT-09 (new; DR-X6-16).** π is unfitted. Cheapest test: the regression in (30.7). **Fail-closed default:**
+until π is fitted, scored batteries hold RIN prices flat in discounted terms (drift = the season's financing rate,
+no innovations, no balance drift; R3-cc_B-08), so carry-over within the 20% cap and a one-year deficit carry have
+zero expected value net of financing. They apply the RVO only through (29.1)'s domestic/export split and report the
+gross obligation in the exposure column, never as skill. (28.6)'s balance drift returns with the fitted π and its
+innovations; a deterministic balance drift would be the predictable price process §37.8 calls a world defect.
@@ 13_partX.md §66 G-MKT-05 @@
-| G-MKT-05 | both; re-run M5 | K | Carry, hedge-basis and counterparty-quote searches find no positive-mean riskless strategy above tolerance | no leaderboard on that rung | forl-market |
+| G-MKT-05 | both; re-run M5 | K | Carry, hedge-basis, counterparty-quote and RIN-timing searches (carry-over within the 20% cap, one-year deficit carry, vintage expiry; R3-cc_B-08) find no positive-mean riskless strategy above tolerance | no leaderboard on that rung | forl-market, forl-rulebook |
```

---

## R3-cc_B-09 · Medium · Dedupe

**A turnaround has two decision objects, two classes and two seats.**

**Target.**
- `07_partIV.md` §32.2, `Turnaround { units: Vec<UnitId>, interval: SimTimeNs, scope: ScopeId }`.
- `07_partIV.md` §32.5, "A turnaround is a capital decision with three levers".

**Rationale.** The two homes disagree:

| | §21.10 | §32.2 |
|---|---|---|
| Decision object | `TurnaroundPlan` | `CandidateKind::Turnaround` |
| Scope type | `Vec<WorkPackageId>` | `ScopeId` |
| Class | DC-CAT-TA (seats: Reliability, Planner, UnitEngineer) | DC-CAPEX, the CapitalAllocator's only class (§35.2) |
| Human acts | HA-MOC-APPROVE, HA-PSSR | "board" |

The same interval and scope choice therefore runs under different classes, ceilings and human acts depending on the season kind. Keep one object and let the capital candidate reference it.

```diff
@@ 07_partIV.md §32.2 data model @@
-    Turnaround { units: Vec<UnitId>, interval: SimTimeNs, scope: ScopeId },
+    Turnaround { plan: TurnaroundId /* §21.10 TurnaroundPlan is the one decision object; interval and scope are
+                 DC-CAT-TA; the candidate carries only the budget line under DC-CAPEX (R3-cc_B-09) */ },
@@ 07_partIV.md §32.5 turnarounds as capital @@
-A turnaround is a capital decision with three levers: interval (FCC 4–5 years, crude unit 5–6 years [D], RR3),
+A turnaround is a capital decision with three levers, all held on §21.10's `TurnaroundPlan` under DC-CAT-TA (a
+capital candidate references the plan and owns only its budget line, R3-cc_B-09): interval (FCC 4–5 years, crude unit 5–6 years [D], RR3),
```

---

## R3-cc_B-10 · Medium · Feature

**DC-CAPEX's human act "board" is not a registered act, and the gym has no capital approver.**

**Target.**
- `09_partVI.md` §44.6, "| DC-CAPEX | … | board; C106 M&A guard | none |".
- `09_partVI.md` §44.7.
- `09_partVI.md` §46.2, "| DC-CAPEX | capital seat moves on decision cards in Capital seasons | FE-26 |".
- `05_partIII_c.md` §21.12.

**Rationale.** Three types expect a registered act:
- INV-SG-3: every `fix` "names a registered verb … or a named human act".
- `DecisionCard.human_acts: Vec<HumanActId>`.
- `StageGate.human_act: Option<HumanActId>`.

"board" is none of these, so a DC-CAPEX card cannot list its act, a stage gate cannot name its approver, and a DC-CAPEX refusal cannot pass INV-SG-3's generated test.

In the gym, §46.2 gives every other A1-capped class an environment-run principal; DC-CAPEX moves bind with no approver at all. Capital is also the class where the plan's own reference class says unaided agents fail: "EnterpriseArena's 15.4% full-horizon survival" (§39.5).

```diff
@@ 09_partVI.md §44.6 registry @@
-| DC-CAPEX | capex, M&A, closure, conversion | 0 | 3 | C | A1 | — | never | board; C106 M&A guard | none |
+| DC-CAPEX | capex, M&A, closure, conversion | 0 | 3 | C | A1 | — | never | HA-CAPEX-APPROVE (DoA tier); HA-BOARD-RESOLUTION above the tier; C106 M&A guard | none |
@@ 09_partVI.md §44.7 human acts (append after HA-STOP-WORK) @@
-| HA-STOP-WORK (new; a right, not a request) | operator shutdown and employee stop-work | 8 CCR 5189.1(q)(5)(A) (C099, C100) | US-CA (site policy elsewhere) | any employee | all; INV-WAR-13 |
+| HA-STOP-WORK (new; a right, not a request) | operator shutdown and employee stop-work | 8 CCR 5189.1(q)(5)(A) (C099, C100) | US-CA (site policy elsewhere) | any employee | all; INV-WAR-13 |
+| HA-CAPEX-APPROVE (R3-cc_B-10) | capital appropriation inside a delegated tier | company DoA [U per company] | all | DoA holder for the tier (site_policy) | DC-CAPEX; `StageGate.human_act` |
+| HA-BOARD-RESOLUTION (R3-cc_B-10) | board approval of appropriations above the DoA tier, acquisitions, divestitures, closures and conversions | corporate law and bylaws [U] | all | board of directors (**none**) | DC-CAPEX |
@@ 09_partVI.md §46.2 gym-lane table @@
-| DC-CAPEX | capital seat moves on decision cards in Capital seasons | FE-26 |
+| DC-CAPEX | capital seat moves on decision cards in Capital seasons; an environment-run capital committee (HA-CAPEX-APPROVE / HA-BOARD-RESOLUTION) approves under §39.5's information boundary, with a declared hurdle rate, the `CapitalProgram` CVaR and liquidity floor, and a declared delay | FE-26; R3-cc_B-10 |
@@ 05_partIII_c.md §21.12 classes @@
-| Sustaining capital, revamp tie-ins | DC-CAPEX | CapitalAllocator, Controller | A1 | board |
+| Sustaining capital, revamp tie-ins | DC-CAPEX | CapitalAllocator, Controller | A1 | HA-CAPEX-APPROVE; HA-BOARD-RESOLUTION above the DoA tier |
```

---

## R3-cc_B-11 · Medium · Feature

**A1-capped cards never carry the gym evidence that is the only bridge from the gym to a real decision.**

**Target.** `09_partVI.md` §43.3, `pub human_acts: Vec<HumanActId>,         // acts required before or after dispatch (§44.6)`.

**Rationale.** DC-DEFER, DC-CAPEX, DC-CAT-TA and DC-MOC are "never" earnable, so the six-step promotion never runs for them. In the real lane the human approver of an A1 card sees the loss matrix and claims, but nothing about how the *preparing policy* performed in qualified seasons:
- its season kind and battery;
- the state of the FE-21 four checks;
- its IW-27 outcome;
- its `ModelConditional` status.

For these classes that track record is the whole value of the gym. Add it as information only: it must never become an authority input (INV-WAR-3; 309).

```diff
@@ 09_partVI.md §43.3 DecisionCard @@
-    pub human_acts: Vec<HumanActId>,         // acts required before or after dispatch (§44.6)
+    pub human_acts: Vec<HumanActId>,         // acts required before or after dispatch (§44.6)
+    pub gym_evidence: Vec<GymEvidenceRef>,   // R3-cc_B-11: for classes whose test lane is "never", the preparing
+                                             // principal's qualified `ScoreRow`s (season kind, battery, FE-21 check
+                                             // states, IW-27 outcome, evidence class); information only, never an
+                                             // authority input (INV-WAR-3; 309); empty means "no qualified record"
```

---

## R3-cc_B-12 · Medium · Consistency

**The Hse seat's "RIN cost" KPI is all regime and variance pool, and the seat has no RIN purchase lever at M1.**

**Target.** `08_partV.md` §35.2, Hse row, "flared value plus emissions price; RIN cost | M1 (RVO), M2".

**Rationale.** "RIN cost" breaks into three parts, none of which the Hse seat can be credited for:
- The gross obligation is pool 10, "not a mean pool | regime" (§2.3).
- "Net RIN timing and position" is a §37.8 variance pool.
- RIN purchases are DC-RIN-TRADE, which belongs to the Controller (seat at M3) and is reference-cast at M1.

So the seat's KPI at M1 holds no skill the seat can earn. Its real mean-pool levers are under DC-RIN-RETIRE:
- avoiding expired RINs (usable "only in its generation year and the next");
- avoiding carry-over wasted above the 20% cap;
- avoiding a second consecutive deficit carry, which (b)(1) forbids;
- avoiding late or short demonstrations.

The KPI should name those levers.

```diff
@@ 08_partV.md §35.2 seat table, Hse row @@
-| Hse | flare-minimization and rate-cut rules / event-driven, monthly | event reports; compliance filings; permit applications; MOC packages (draft) | DC-ENV-REPORT, DC-RIN-RETIRE, DC-MOC (draft), DC-DQ (DC-REG is a control-loop class, §44.6, never a filing) | permit limits; fenceline action level (E078); reporting deadlines; RVO incl. the 20% prior-year cap (C097) | flared value plus emissions price; RIN cost | M1 (RVO), M2 |
+| Hse | flare-minimization and rate-cut rules / event-driven, monthly | event reports; compliance filings; permit applications; MOC packages (draft) | DC-ENV-REPORT, DC-RIN-RETIRE, DC-MOC (draft), DC-DQ (DC-REG is a control-loop class, §44.6, never a filing) | permit limits; fenceline action level (E078); reporting deadlines; RVO incl. the 20% prior-year cap (C097) | flared value plus emissions price; avoidable RIN loss (expired vintages, carry-over above the cap, forbidden second deficit carry, late demonstration), with the gross RVO in the regime column and RIN timing in the exposure column (§37.8; R3-cc_B-12); purchases stay with the Controller's DC-RIN-TRADE | M1 (RVO), M2 |
```

---

## R3-cc_B-13 · Medium · Correctness

**The (30.6) hard limits have no known-answer test before M3. The M1 bead tests only the double charge.**

**Target.**
- `14_partXI.md` BD-139, "No RIN double charge (property test)".
- `13_partX.md` after G-REG-04.

**Rationale.** NS-09's gate cell is "Gazette gates", but:
- G-REG-01..03 test editions and coverage;
- G-REG-04 is "`AnnualAverage` limits via `ComplianceAccount`", the Part 1090 sulfur ABT and not the RFS;
- the RFS hard limits in (30.6) (20% prior-year cap, the two-year usability window, the once-only deficit carry) have only an invariant, INV-REG-03 (704);
- the RIN trial balance INV-ACC-02 arrives with the M3 subledger.

So the M1 RVO requirement, a scored Planning-season requirement, ships without a fixture that can fail. R3-cod_1-04 fixes the D7 allocation and does not cover these limits.

```diff
@@ 14_partXI.md §72 BD-139 @@
-| BD-139 | 0 | `forl-rulebook`: `RuleEdition`, programs, RVO and RIN arithmetic | BD-043, BD-046 | No RIN double charge (property test); missing parameter → 812; a future edition read early refuses 510 (subcase `rule_edition`). | e2e refusal |
+| BD-139 | 0 | `forl-rulebook`: `RuleEdition`, programs, RVO and RIN arithmetic | BD-043, BD-046 | No RIN double charge (property test); missing parameter → 812; a future edition read early refuses 510 (subcase `rule_edition`). G-REG-05 (R3-cc_B-13): a three-year fixture where carry-over of 20% of the RVO passes and 20% + 1 RIN gives 704; a vintage-y RIN retired in y + 2 gives 704; a deficit carried into y + 1 passes and a second consecutive carry gives 704; the §30.4 nested fixture gives $9.31/bbl and the additive form is refused. | e2e refusal |
@@ 13_partX.md §66.9 regulatory gates (insert after G-REG-04) @@
-| G-REG-04 | §30.2, §30.6 | M1 | K | `AnnualAverage` limits via `ComplianceAccount`: a fixture year with every batch above the average standard (but below the per-gallon cap) passes on banked credits and is refused without them | annual-average ABT lever disabled | forl-rulebook, forl-plan |
+| G-REG-04 | §30.2, §30.6 | M1 | K | `AnnualAverage` limits via `ComplianceAccount`: a fixture year with every batch above the average standard (but below the per-gallon cap) passes on banked credits and is refused without them | annual-average ABT lever disabled | forl-rulebook, forl-plan |
+| G-REG-05 (R3-cc_B-13) | §30.4 (30.6) | M1 | K | RFS hard limits on a three-year fixture: the 20% prior-year cap at its edge, the generation-plus-one usability window, the once-only deficit carry, each with a passing and a refusing case (704), plus the nested-cost fixture ($9.31/bbl; additive refused) | RVO lever inactive in scored batteries | forl-rulebook |
```

---

## R3-cc_B-14 · Medium · Feature

**G-M4-CAP's hindcasts are unnamed. The plan's own public record supports a renewable-diesel conversion and reversion set.**

**Target.**
- `13_partX.md` G-M4-CAP, "≥ 5 historical capex or M&A hindcasts with temporal-cone certificates".
- `07_partIV.md` §32.7, the G-M4-CAP bullet.

**Rationale.** The NS-11 decision is the one where an unnamed hindcast set is easiest to cherry-pick. The plan already holds dated cases:
- Rodeo: "crude stopped February 2024; renewable diesel about 50 kb/d";
- Martinez: "Phase I 260 MMgal/y in 1Q23";
- Come By Chance, now Braya;
- the Wynnewood reversion "in Dec 2025" (E077);
- HC-17: "2020–24 closures and renewable-diesel conversions";
- the Benicia and P66 Los Angeles idlings in HC-27.

Name the set before any run, require at least one reversion and one non-conversion counter-case, and add a negative control.

```diff
@@ 13_partX.md §66 G-M4-CAP @@
-| G-M4-CAP | M4 | R | ≥ 5 historical capex or M&A hindcasts with temporal-cone certificates | capital seat unscored | forl-capital |
+| G-M4-CAP | M4 | R | ≥ 5 historical capex or M&A hindcasts with temporal-cone certificates, frozen before the first run (R3-cc_B-14): ≥ 2 renewable-diesel conversions (Rodeo, Martinez; Come By Chance where data allow), the Wynnewood reversion (E077), ≥ 1 idling or closure (HC-27 Benicia or P66 Los Angeles) and ≥ 1 M&A; each with declared inputs vs scored outputs, plus a negative control (an agent with lookahead past the cone is refused 510) | capital seat unscored | forl-capital |
@@ 07_partIV.md §32.7 @@
-- **G-M4-CAP (GATE-M4-CAP):** ≥ 5 historical capex or M&A hindcasts with temporal-cone certificates (B5).
+- **G-M4-CAP (GATE-M4-CAP):** ≥ 5 historical capex or M&A hindcasts with temporal-cone certificates (B5); the
+  frozen set includes renewable-diesel conversions and the Wynnewood reversion (§66; R3-cc_B-14).
```

---

## R3-cc_B-15 · Low · Clarity

**"Promotion candidate" is ambiguous for classes that can never be promoted.**

**Target.** `05_partIII_c.md` §21.13, "| G-INTEG-05 | Mark–IW-27 agreement on every Reliability promotion candidate | M4 |".

**Rationale.** In Part VI, "promotion" is the six-step authority promotion. DC-DEFER and DC-CAT-TA are "never", so under that reading G-INTEG-05 is vacuous. The intended meaning is a policy whose marked Reliability score is published or ranked.

```diff
@@ 05_partIII_c.md §21.13 @@
-| G-INTEG-05 | Mark–IW-27 agreement on every Reliability promotion candidate | M4 |
+| G-INTEG-05 | Mark–IW-27 agreement on every policy whose marked Reliability score is published, ranked or attached as `gym_evidence` (a leaderboard promotion, never an authority promotion, §45) | M4 |
```

---

## R3-cc_B-16 · Low · Consistency

**§30.8 calls DC-RIN-RETIRE "A2", and §44.6 calls it "A2-draft".**

**Target.** `07_partIV.md` §30.8, "DC-RIN-RETIRE (A2, never delegable;".

**Rationale.** DC-RIN-RETIRE is Band B, and §44.5 says "**B** certification and signature acts … A2-draft at most". Read as plain A2, an agent could hold a token-released retirement; A2-draft cannot.

```diff
@@ 07_partIV.md §30.8 @@
-sanctions), Planner (seasonal editions). Decision classes: DC-RIN-TRADE, DC-RIN-RETIRE (A2, never delegable;
+sanctions), Planner (seasonal editions). Decision classes: DC-RIN-TRADE, DC-RIN-RETIRE (A2-draft, Band B, never delegable;
```

---

## R3-cc_B-17 · Low · Consistency

**J.2 points to J.3 for "$5–30M/yr", but J.3 does not contain it.**

**Target.** `15_appendices.md` J.2, "The controllable compliance sensitivity is $5–30M/yr [U] (J.3)."

**Rationale.** R2 meant to "Carry the existing $5–30M/yr controllable compliance sensitivity [U] into J.3" (R2_0_I_II_VIII disposition; R2 sweep). J.3 has inventory and RVO bullets but no such figure, so the pointer dangles. The figure is also NS-09's only stated size for its skill lever.

```diff
@@ 15_appendices.md J.2 @@
-§2.3 owns names, annual figures and clocks. Convert capturable $M/yr at 70 MMbbl/yr of crude charge (J.1). Inventory and price-lag exposure stays in J.3. The controllable compliance sensitivity is $5–30M/yr [U] (J.3). Capital is ±$100–1,000M NPV per decision.
+§2.3 owns names, annual figures and clocks. Convert capturable $M/yr at 70 MMbbl/yr of crude charge (J.1). Inventory and price-lag exposure stays in J.3. The controllable compliance sensitivity is $5–30M/yr [U], with no decomposition yet; its levers are §35.2's avoidable RIN loss for the Hse seat and the export/domestic split of (29.1) (R3-cc_B-12, R3-cc_B-17). Capital is ±$100–1,000M NPV per decision.
```

---

## Appendix A · Scenario traces

Legend:
- **C** = covered;
- **G** = gap;
- **X** = conflict.

The phase is the phase where the step first works. "Bead" names the building bead where I verified one.

### A.1 NS-06 · Reliability engineer deferring work (W1 Reliability season, M4)

| # | Step: verb and arguments → response | Types / engines | Class · lane | Refusals → fix | Evidence lane | Gate | Bead (phase) | Status |
|---|---|---|---|---|---|---|---|---|
| 1 | `capabilities --coverage` → domain row 8, "DC-WO, DC-DEFER (A1), DC-CAT-TA" | `registries/coverage.toml` | — · read | — | — | §1.8 CI check | BD-196 (M0–M1) | **C** |
| 2 | `sitrep --role Reliability --clock weekly` → wake deltas ranked by value-at-stake × p_flip | `forl-surface` | read | — | stake prior `HYPOTHESIS` | G-SG-01 | BD-197 (M1) | **C** |
| 3 | `state_query --domain work` → open `WorkOrder`s with `due` and `safety_critical` | §21.9 | read; walls 703 | 703 | Actor-visible | G-SR-TWIN | BD-260 (M4) | **C** |
| 4 | `state_query --domain integrity`, `claim_list` → `IntegrityAnswer` "carries an interval, a colour and `mechanical_integrity_signoff = false`" | `forl-integrity`, IW-01 cards | read | 106 outside validity box; 404 stale_mi_evidence | claim with colour | G-INTEG-01, -03 | BD-260 (M4) | **C** |
| 5 | `effect_prepare` "buy inspection" → `AgentMove::Purchase` | §41.5 "Information purchases … DC-LAB, DC-WO" | DC-WO · G | 305/306 envelope | posterior update | G-INTEG-03 "covers truth at its nominal rate" | BD-260 (M4) | **C** |
| 6 | `whatif --estimate-only`, then `whatif` over the deferral horizon | `WhatIfWorld.hazards: AgentVisibleHazards`, "never the sealed schedule" | simulate | 407 outside validity; OPEN-SR-05 refuses event horizons without priors (407) | `ModelledUncalibrated` | G-SR-TWIN | §24.9 (M2; hazards M4) | **C** |
| 7 | `card_draft --class DC-DEFER` → `DecisionCard` with DoNothing and BuyInformation alternatives and loss matrix | §43.3 | DC-DEFER · A1 | 707 missing slot; 207 uu_term; 214 uncited number | claims cited | G-SG-04 | BD-160 (M0) | **C** |
| 8 | `effect_prepare` with a preparer-declared class; a DC-WO reprioritization of the same safety-critical work order passes as "non-safety-critical priority" | `EffectIntent.class` declared; §44.3 "class in scope (302)" not derived | DC-WO A4 vs DC-DEFER A1 | none fires | — | none | — | **X** → R3-cc_B-03 |
| 9 | `handoff --kind DeferralRequest`, with `approver: HumanActRef /* HA-DEFER-APPROVE */` | `TypedHandoff.to: SeatId`, but the approver is a `SimPrincipalId` | DC-DEFER · G | — | — | — | — | **G** → R3-cc_B-02 |
| 10 | **Money step.** The principal approves or refuses; "Overdue without a principal-approved deferral" sets the verdict (§37.7). T2 TOY: raw +$55.2M vs 40-year truth −$257M | §39.5 principal; boundary unspecified | DC-DEFER · G, `GymApproval` | 309 if converted | — | G-WAR-03 (escalation only) | BD-205 (M1) | **G** → R3-cc_B-02 |
| 11 | Real lane: an A1 card goes to quarantine; the MI authority adopts it (`HA-DEFER-APPROVE`, `HA-MI-SIGNOFF`) | §44.6, §44.7 | A1 | 312 above cap | — | G-WAR-01/02 | BD-080 (M0) | **G** (no gym evidence on the card) → R3-cc_B-11 |
| 12 | Truth: the hazard changes; the condition reserve is marked `RunOut` under BL-LP (716 if the dimension is unqualified) | §21.8, §37.3 | — | 716 | mark | G-GYM-04 | BD-216, BD-262 (M4) | **C** |
| 13 | FOIL-1 must beat BL-LP on raw cash and lose when marked; the four checks; G-INTEG-06 as precondition | §36.6, §21.13 | — | — | — | G-INTEG-04, -06, Marked-season checks | BD-261, BD-262, BD-315 (M4) | **C** |
| 14 | IW-27 mark-free check on the candidate; one drawn H per season (SD(H) 150 months) | §37.6 `MarkFreeCheck` | — | 718 | mark-free | G-INTEG-05 | BD-165 (M1; use M4) | **G** (estimator efficiency; "promotion" wording) → R3-cc_B-05, R3-cc_B-15 |
| 15 | Claim boundary: "Reliability results are dev-lane only" until a `StudyDecl` powers 25.51–51.02 years per arm | §38.5 | — | 715 underpowered | dev lane | activation rule | — | **C** |
| 16 | The scenario index cites "GATE-M4-CALIB" | §6.1; §66.7 split | — | — | — | wrong gate | — | **X** → R3-cc_B-07 |

**Counts:** covered 10 · gap 4 · conflict 2.

**Money-step verdict.** The agent has what it needs to *decide*:
- an inspection posterior it can buy;
- agent-visible hazard what-ifs;
- a card with a loss matrix.

Gates measure whether the *score* catches deferral gaming (G-INTEG-04, the four checks). No gate yet measures whether the approval channel leaks truth, and the agent's own deferral skill is dev-lane only by design. R3-cc_B-05 cuts the IW-27 seeds needed for direction from 11.9 to 2.0 (dev).

### A.2 NS-07 · Turnaround manager (W1 Reliability season, M4)

| # | Step | Types / engines | Class · lane | Refusals | Evidence | Gate | Bead | Status |
|---|---|---|---|---|---|---|---|---|
| 1 | `capabilities --coverage` → domain 8, "turnaround scope, timing and execution" | coverage | read | — | — | §1.8 CI | BD-196 | **C** |
| 2 | `sitrep` → planned turnarounds via `ConstraintPassport.schedule` (§42.4) | `forl-surface` | read | stale passport 405 | passport | G-SG-01 | BD-197 | **C** |
| 3 | `state_query --domain integrity` → findings and IW-01 posteriors that feed `scope: Vec<WorkPackageId>` | `forl-integrity` | read | 106, 404 | claims | G-INTEG-01/03 | BD-260 (M4) | **C** |
| 4 | `effect_prepare` inspection purchase before freezing scope | DC-WO info class | G | 305/306 | posterior | G-INTEG-03 | BD-260 | **C** |
| 5 | `plan_solve --kind schedule` on the `TurnaroundPlan` (stochastic RCPSP, crews, cranes) | §21.10; `forl-plan` `scheduling` | simulate | 211 `mip_gap_open`; 903 | `PlanCertificate` | G-M4-SCHED tests crude scheduling only | BD-263 is crude, tank and blend | **G** → R3-cc_B-04 |
| 6 | `whatif` timing shift ±Δ (DC-CAT-TA-TIME) against the market window; Δ_max "computed, not assumed" | `WhatIfWorld.market` kernel draws | DC-CAT-TA-TIME · A1–A2 | 407 | `ModelledUncalibrated` | none for Δ_max | none | **G** → R3-cc_B-04 |
| 7 | **Money step.** `card_draft --class DC-CAT-TA` for interval and scope: $4.38–19.73M per turnaround (J.7); timing $8.4–14M per event | `TurnaroundPlan` vs `CandidateKind::Turnaround` | DC-CAT-TA (A1–A2) vs DC-CAPEX (A1, "board") | — | — | — | — | **X** → R3-cc_B-09 |
| 8 | `moc_draft` → `MocRequest` | §22 MOC | DC-MOC · A1 | 402 moc_required, fix "file `MocRequest`" | — | G-SG-04 | BD-080 | **C** |
| 9 | Crew surge check against RP 755 cards; contractor blocks | `forl-workforce` | — | 409 hours_rule_breach; 410 competency | cards with sources | G-WF-* | BD-267 (M4) | **C** |
| 10 | Gym approval by HA-MOC-APPROVE, HA-PSSR and HA-PTW-ISSUE principals | §39.5 | G | — | — | — | — | **G** → R3-cc_B-02 |
| 11 | Restart: PSSR per unit, infant mortality β < 1, surge-crew fatigue | §21.10, §23 | HA-PSSR | 409 | — | G-WF-* | BD-267 | **C** |
| 12 | Scoring: Reliability season, marks, FOIL-1; interval and scope "Not reproducible (C072); no claim" | §37, §38.5 | — | 715, 716 | — | Marked-season checks | BD-262 | **C** (honest no-claim) |
| 13 | Realism of planned-outage timing: G-INTEG-06 tests "unplanned events" only | — | — | — | — | none | — | **G** → R3-cc_B-04 (G-TA-02) |
| 14 | The scenario index cites "GATE-M4-CAP" (capex/M&A hindcasts) and "`CapitalProgram`" | §6.1 | — | — | — | wrong gate | — | **X** → R3-cc_B-07 |
| 15 | Real lane: A1–A2 card; a `CmmsTrigger` policy on the P lane via CD5 | §21.9, §45 | A1–A2, P | 312 | — | G-WAR-01/02 | BD-080 (P-lane bead [U]) | **C** |

**Counts:** covered 9 · gap 4 · conflict 2.

**Money-step verdict.**
- The timing lever (price-driven, CRN-pairable) is powerable from M4, but its Δ_max and its solver have no gate. G-TA-01 closes that.
- Interval and scope remain unpowered for realized-path scoring. R3-cc_B-01's regime-integrated scoring is the only path to a claim.

### A.3 NS-09 · RFS compliance manager (W1 Planning season, M1)

| # | Step | Types / engines | Class · lane | Refusals | Evidence | Gate | Bead | Status |
|---|---|---|---|---|---|---|---|---|
| 1 | `capabilities --coverage` → domain 13, "M1 RFS arithmetic, specs as requirements, bitemporal rulebook" | coverage | read | — | — | §1.8 CI | BD-196 | **C** |
| 2 | `sitrep --role Hse`; `ObligationDue` fires "at due − draft lead time" | §29.7 `Obligation`, §35.5 | read | — | — | — | BD-138 (obligations) | **C** |
| 3 | `state_query --domain compliance` → RVO by category; RIN lots on the lot key (subledger at M3) | (30.4)–(30.5); `RinLotId` | read | 703 | Actor-visible | — | BD-139 (M1) | **C** |
| 4 | Edition reads: `RuleEdition` as known at t | `forl-rulebook` | read | 510 `rule_edition`; 812 | `Final` edition | G-REG-01/02/03 | BD-145, BD-307, BD-321 | **C** |
| 5 | **Money step.** `plan_solve --kind slate` with (29.1)'s RVO in every domestic netback (C070: $5.9–16.1/bbl export vs domestic) | `forl-plan`; INV-MKT-07 | DC-OPS / DC-SPOT · G | 931–934 | `PlanCertificate` | G-Q001 battery | BD-187 | **C** |
| 6 | `what_binds`, `why_not --flips` on the export allocation | explanation verbs | read | — | passports | G-SG-01 | BD-197 | **C** |
| 7 | Buy RINs to cover the RVO → DC-RIN-TRADE is the Controller's (M3), yet the Hse KPI is "RIN cost"; §37.8 types timing as variance and the gross as regime | §35.2, §37.8 | — | 302 (class in scope; key [U]) | — | — | — | **X** → R3-cc_B-12 |
| 8 | RIN price path under OPEN-MKT-09: "deterministic balance drift (no RIN innovations)" → predictable | (28.6), §30.4 | — | — | — | G-MKT-05 does not name RIN timing | BD-133 | **X** → R3-cc_B-08 |
| 9 | Plan carry-over and deficit within (30.6): 20% cap, two-year window, once-only deficit carry | INV-REG-03 (704) | DC-RIN-RETIRE | 704 | — | none at M1 (G-REG-04 is ABT) | BD-139 checks only the double charge | **G** → R3-cc_B-13 |
| 10 | `card_draft --class DC-RIN-RETIRE` → annual-demonstration draft pack | §44.6 "A2-draft"; §30.8 "A2" | Band B, A2-draft | 215 pack_unacknowledged_gap; 408 | certification pack (C087) | G-WAR-01 | BD-080 | **X** (minor) → R3-cc_B-16 |
| 11 | HA-RFS-COMPLIANCE: an environment-run principal in the gym; the responsible corporate officer in the real lane (designee [U]) | §39.5, §44.7 | human act | 309 | — | G-WAR-03 | BD-205 | **C** |
| 12 | Gross obligation in the exposure column; SRE windfalls in the regime column | §37.8, `PoolColumns` | — | — | — | Goodhart alarm | BD-163 | **C** |
| 13 | Size of the seat's lever: "$5–30M/yr [U] (J.3)", but J.3 lacks it | App. J | — | — | — | — | — | **G** → R3-cc_B-17 |

**Counts:** covered 8 · gap 2 · conflict 3.

**Money-step verdict.** The netback step (5) is the best-covered step in all four traces:
- the RVO is in every domestic netback from M1;
- the export exclusion is cited (80.1407(f)(5));
- the double charge is guarded by INV-MKT-07.

The risk is next to it. Under the OPEN-MKT-09 default the RIN path is deterministic, so DC-RIN-RETIRE timing earns riskless P&L that G-MKT-05 does not search for.

### A.4 NS-11 · Capital allocator weighing a renewable-diesel conversion (Capital season; M2′ → M5)

| # | Step | Types / engines | Class · lane | Refusals | Evidence | Gate | Bead | Status |
|---|---|---|---|---|---|---|---|---|
| 1 | `capabilities --coverage` → domains 14 and S2, "M2′ RD stress → M3 renewables" | coverage | read | — | — | §1.8 CI | BD-196 | **C** |
| 2 | `state_query --domain atlas` → Rodeo (~50 kb/d RD), Martinez, Come By Chance; HC-17; `SRC:EIA-21` | `forl-crosswalk` `SiteRoleInterval` | read | 202 | public lane | G-M2PUB-HINDCAST (HC-17) | BD-239 | **C** |
| 3 | `state_query --domain market` → lipid feedstock and RD product prices | §28.4 has neither | read | 803 factor_unregistered | — | — | — | **G** → R3-cc_B-06 |
| 4 | Run the M2′ "RD stress archetype": HEFA yields (cards only at M3), 45Z (edition only at M3) | BD-237 | — | 812 | `Elicited` | — | BD-237 (M2′), BD-258 (M3) | **G** → R3-cc_B-06 |
| 5 | `plan_solve --kind capital` (M4) → (32.1)–(32.3), `CapitalCandidate::RenewableConversion { reversible }` | `forl-capital` | simulate | 801 (IMP-1) | `PlanCertificate` | G-CAP-01 | BD-264 (M4) | **C** (recourse: R3-cod_1-02) |
| 6 | Credits as separate columns; 45Z `Assumed` "until a human tax determination" | §31.8, §32.4 | — | 510 `rule_edition` | `Assumed` | — | BD-243 [U: tax-credit receivables] | **C** |
| 7 | E065 decomposition; Shapley on the shortlist | (32.4)–(32.6) | — | 851 decomposition_residual | — | G-CAP-01; KILL-CAP-01 | BD-264 | **C** |
| 8 | `card_draft --class DC-CAPEX` → `human_acts: Vec<HumanActId>` cannot hold "board"; `StageGate.human_act` has nothing to name | §43.3, §32.2, §44.6 | DC-CAPEX · A1 | INV-SG-3 cannot name a fix | — | — | — | **X** → R3-cc_B-10 |
| 9 | `moc_draft` ("a conversion is a management of change") | §32.8 | DC-MOC · A1 | 402 | — | — | BD-080 | **C** |
| 10 | Gym approval of the DC-CAPEX card: §46.2 names no approver | §46.2 | G | — | — | — | — | **G** → R3-cc_B-10 |
| 11 | **Money step.** Convert or not: ±$0.5–1.2B/yr at 766.5M gal/yr (TOY). Scored on "Δ truth-marked value", yet §2.3 types it as regime and the activation rule disables DC-CAPEX | §35.2, §37.8, §38.5 | — | 715 | — | none can pass | — | **X** → R3-cc_B-01 |
| 12 | Capital WIP marked `RunOut` under BL-LP (M5); BL-LP must run a `ConvertedRd` site | §37.3 | — | 716 | mark | four checks | BD-262 | **G** → R3-cc_B-06 |
| 13 | IW-27 check at an annual period (E[H] 13.5 yr; `censor_at` 60) | §37.6 | — | 718 | mark-free | Marked-season checks | BD-165 | **G** → R3-cc_B-05 |
| 14 | Historical hindcast of the decision class | G-M4-CAP, set unnamed | — | 510 | — | G-M4-CAP | BD-264 | **G** → R3-cc_B-14 |
| 15 | Real lane: an A1 card for the board; the approver sees no gym record of the preparing policy | §43.3 | A1 | 312 | — | — | — | **G** → R3-cc_B-11 |

**Counts:** covered 6 · gap 7 · conflict 2.

**Money-step verdict.** No. At the step worth hundreds of millions a year:
- the agent lacks the feedstock and product factors to value the conversion;
- no gate can measure the decision, because the pool is excluded from skill and the lever cannot activate.

R3-cc_B-01 and R3-cc_B-06 are the minimum to make NS-11 more than a one-off study, which is the "today" column NS-11 was written to replace.

### A.5 Step totals

| Scenario | Covered | Gap | Conflict |
|---|---|---|---|
| NS-06 | 10 | 4 | 2 |
| NS-07 | 9 | 4 | 2 |
| NS-09 | 8 | 2 | 3 |
| NS-11 | 6 | 7 | 2 |
| **Total** | **33** | **17** | **9** |

## Appendix B · Arithmetic recomputed

- **RD gallon economics** (deep research, stress-test table):
  - base: 2.50 + 2.10 − 2.90 − 0.65 − 0.15 = **+0.90**;
  - downside: 2.50 + 0.55 − 2.90 − 0.65 − 0.15 = **−0.65**;
  - upside: 0.90 + 0.70 = **+1.60** $/gal.
  - Volume: 50,000 × 42 × 365 = 766.5M gal/yr (scale from §50's Rodeo row; RD yield per barrel of feed [U]). That gives +$689.85M, −$498.23M and +$1,226.40M per year.
- **J.7 TADI:** 1 − 79.2/111.9 = 0.29223; × 30–45 d = 8.77–13.15 d; × $0.5–1.5M/d = $4.38–19.73M. Confirmed.
- **§21.11 timing TOY:** 70,000 × 40 × $3–5 = $8.4–14M. Confirmed.
- **§21.8 Weibull:** 1 − exp(−[(7/5.5)⁴ − (4/5.5)⁴]) = 1 − exp(−2.344) = 0.904. Confirmed (plan: 0.90).
- **IW-27 constants.**
  - γ_month = 0.993356; E[H] = 150.50; SD(H) = 150.00.
  - Σγ^{2t} = 75.50; `censor_at` = 691 with tail mass 0.9985%; E[min(H, c)] = 149.00. Confirmed.
  - Annual γ = 1/1.08: `censor_at` = 60, tail 0.988%, E[min(H, c)] = 13.37.
- **§38.5 Reliability compound Poisson:** 4·(25 + 56.25) = 325 ($M)², paired 650 at ρ = 0. Consistent with the plan.
- **R3-cc_B-01 capital TOY:**
  - Σ_{t<15} γ^t = 9.244, so PV δ = $462.2M.
  - i.i.d. SD = 300·√(Σγ^{2t} = 6.311) = $753.8M, giving n_dev = (2.8016 × 753.8/462.2)² = 20.9.
  - AR(1) with ρ = .7: SD $1,583.1M, giving 92.1 (dev) and 174.6 (flagship).

PASS REVIEW DONE reviews/R3_cc_B.md
