# R3 review — cc_A: scenario traces NS-01, NS-02, NS-03, NS-10

Reviewer: cc_A (Claude subagent), round 3. Scope: the four north-star scenarios assigned in REVIEW_BRIEF.md §Round 3,
traced end to end across every part, from a fresh agent's first `forl` call. Part files under
`planning/plan_parts/` are quoted; the assembled plan was used only for navigation.

**Not re-proposed (settled in R2 or by another R3 reviewer).** CVC range width and the [82.00, 83.00] arithmetic
(R2-cc_1-14), typed 204 resolving actions and G-CVC-01 (R2-cc_1-13), giveaway deduplication into §20.6 (R2-cc_1-19),
the LIFO `cash_tax` column (R2-cc_1-17), the 1.30–3.26 flagship correction (LQ-R2G-1), the (29.1) E10/BOB fixture
basis (R2-cc_1-04), and the R2 verbs themselves (R2-agy_1-01/-02). R3-cod_1-06 (CVC bounds from certified solver
bounds) and R3-cod_1-26 (accounting-neutrality replay) touch two of my targets; I cite them where they meet, and I
do not duplicate their diffs.

**Method.** Each scenario is a numbered step list. Each step names the verb (§41), the field read, the types and
engines (Parts III–IV), the authority path and class (§43–§44), refusals with `fix` (§60.9), lane (Part II), gate
(§66), bead (§72) and phase, and is marked covered / gap / conflict with quotes (Appendix A). Each gap or conflict is
a proposal below. Every `-` line was checked by script against the part file it names. Anything unverified is **[U]**.

## Summary

| ID | Sev | Cat | One line |
|---|---|---|---|
| R3-cc_A-01 | critical | correctness | The CVC and the Slate LP price products at spot, never at (29.1) netbacks, so the RVO never enters P* or the plan; on §15.8's own worked card the omission flips the ranking |
| R3-cc_A-02 | high | feature | No gate measures whether a CVC's P* is right: mint G-CVC-02 (coverage of P*_truth plus planted defects) |
| R3-cc_A-03 | high | architecture | `CustodyMovementEvent` requires a ticket, a title change and HA-CUSTODY-TICKET, yet it is the only ledger join, so consumption, production and inter-tank moves cannot reach the books |
| R3-cc_A-04 | high | feature | The CoA state machine, 403, `OffSpecCase` and the gym HA-COA-RELEASE principal have no bead and no gate, and FOIL-4's catch route depends on them |
| R3-cc_A-05 | high | feature | R2's seat verbs (`plan_solve`, `recon_run`, `state_query`, `claim_list`, `ModelUpdate`) and INV-SG-7 have no bead and no gate |
| R3-cc_A-06 | high | feature | The first powered lever (IW-07 giveaway) has no gate; σ_diff is assumed, there is no positive control, and the blender has no verb for b̂ |
| R3-cc_A-07 | high | consistency | `whatif` ships at M2, but the M1 exit gate G-GYM-10 runs §43.6's card, which is built with `whatif` |
| R3-cc_A-08 | high | correctness | No independent known answer for dollar-value LIFO, LCM or hedge OCI; G-ACC-01 and G-M3-FA compare forl-treasury with its own posted numbers |
| R3-cc_A-09 | medium | consistency | NS-02 promises a five-way `blame_gap` at month close, which §42.6 refuses (314) to a live seat; §27.0's "M2 (5-way)" contradicts G-SG-06 at M1 |
| R3-cc_A-10 | medium | consistency | The CVC's `evidence: EvidenceClass` holds a lane and changes when a gate passes, against FE-23 and LN-1/LN-2; NS-01's per-term lanes have no field |
| R3-cc_A-11 | medium | consistency | "Seat scored on books" (BD-243, §70.8) contradicts §31.1 and §35.2; the Controller's M3 "gate" is a curriculum row |
| R3-cc_A-12 | medium | consistency | §60.9 lands 821–852 at M3–M4, but 821 (contracts) and 851 (`blame_gap` residual) are used at M1 and 822 at M2 |
| R3-cc_A-13 | medium | feature | NS-01's "refusal if the assay is missing" has no code; 112 covers a bare name, and its `fix` assumes a revision exists |
| R3-cc_A-14 | medium | feature | Sanctions screening (INV-REG-04, 813) is a hard requirement on every crude offer, but no bead or gate builds it |
| R3-cc_A-15 | low | clarity | The PlanCertificate calibration gap is defined in a circle (§26.4 ↔ §27.7) |
| R3-cc_A-16 | low | clarity | The gym names no principal for HA-FA-PERIOD-LOCK, which the Controller seat must never perform |

Counts: **1 critical, 7 high, 6 medium, 2 low (16)**. Trace steps (Appendix A): NS-01 8/2/3, NS-02 5/4/2,
NS-03 5/7/0, NS-10 8/4/2 (covered/gap/conflict; 50 steps).

---

## R3-cc_A-01 · Critical · correctness — The CVC and the Slate LP price products at spot, so the RVO never enters P* or the plan

**Target.**
- `03_partIII_a.md` §15.8: "The terms are product yields Y at prices P" and "at forward product prices from the season's curve".
- `06_partIII_d.md` §26.2: "Maximize Σ_k p_k S_k".
- `14_partXI.md` BD-138.

**Rationale.**

*What the plan promises.*
- NS-01 promises "`P*` = product netbacks × yields + …".
- §2.5: "so Gazette's obligations enter every netback".
- §29.1: "| Export RVO exclusion | in every netback from M1 | C070 VER |".

*What the engine does.* The engine that computes P* never reads a netback.
- §15.8 values "product yields Y at prices P", and its incremental Slate runs use "forward product prices from the season's curve".
- The Slate objective is "Maximize Σ_k p_k S_k − Σ_c c_c C_c − Σ_u o_u U_u", with no channel, no destination and no RVO.
- Neither §15 nor §26 cites (29.1).
- BD-138, the bead that builds `forl-contract` where (29.1) lives, does not mention netbacks in its acceptance.
- The only C070 fixture is G-VV-RG2-06, which is an M2 gate.

*Why this is not a rounding issue.* Spot cracks already embed π_p of the RVO, and §30.4 states that "The domestic netback (29.1) then subtracts RVOcost_t in full, because the price already carries π_p of it". A spot-priced P* therefore overstates every domestically sold obligated barrel by the whole RVOcost.

*Recompute on §15.8's worked card (TOY).* Inputs:
- RVOcost = $9.31/bbl, from §30.4's nested worked check.
- Obligated domestic yield is 0.70 bbl/bbl for "USGC heavy sour A" and 0.85 for the light-sweet alternative. Both yields are assumed **[U]**.

| Crude | P* at netback (plan) | + RVO omitted | P* at spot | Delivered | Headroom |
|---|---|---|---|---|---|
| heavy sour A | 82.50 | 0.70 × 9.31 = 6.52 | 89.02 | 81.90 | 7.12 |
| light sweet | 86.10 | 0.85 × 9.31 = 7.91 | 94.01 | 85.70 | 8.31 |

What the table shows:
- **The ranking flips.** The plan's card says "heavy sour leads by $0.20, Unresolved". The spot-priced card says "light sweet leads by $1.20 = 4.8 δ, Resolved", which is a confident recommendation for the wrong crude.
- **The level error is large.** At $6.52/bbl it is 26× δ, and it drives the `max(0, …)` no-purchase arm. Across C070's $5.9–16.1 per obligated barrel it is $4.13–11.27/bbl of crude at 0.70 obligated yield.

*Scoring may not catch it.* P*_truth "is recomputed by `forl-arena` on θ*". If forl-arena reuses the same Slate formulation **[U]**, scoring inherits the error. This is the money step of NS-01 and of NS-02 (the next month's plan).

*Fix.* Bind every sale column and every P term to N_{p,c,d} from (29.1). Show the RVO as an audit sub-line of the worked decomposition. Add an invariant, and pull C070's fixture to M1 through BD-138 and G-CVC-02 (R3-cc_A-02).

```diff
--- a/planning/plan_parts/03_partIII_a.md  (§15.8)
+++ b/planning/plan_parts/03_partIII_a.md
-The terms are product yields Y at prices P, by-product credits B, variable costs C, shadow prices λ of binding
-constraints n with crude i's coefficients A, freight, and quality risk. Buy only while the price D_i is below P*
+The terms are product yields Y valued at Netback's (29.1) N_{j,c,d} for the channel and destination each marginal
+barrel is sold into (so the RVO, RINsep and non-RFS program terms are inside P_j = N_{j,c,d}; never a spot price,
+INV-CVC-04), by-product credits B, variable costs C, shadow prices λ of binding constraints n with crude i's
+coefficients A, freight, and quality risk. Buy only while the price D_i is below P*
-parcel's `window`, with and without the parcel. Each solve uses the arrival-month plan state, including planned
-turnarounds and seasonal spec editions, at forward product prices from the season's curve. The base already holds
+parcel's `window`, with and without the parcel. Each solve uses the arrival-month plan state, including planned
+turnarounds and seasonal spec editions, at (29.1) netbacks built from the season's forward curve and the RFS and
+program editions in force in the window (Gazette, §30). The base already holds
-> | Σ Y·P (product slate value at the margin) | 88.90 |
+> | Σ Y·N (product slate at (29.1) netbacks; audit line: spot value 95.42 less RVO on 0.70 bbl/bbl obligated domestic product × $9.31 nested RVOcost (§30.4) = 6.52; DER, yields TOY) | 88.90 |
-- **INV-CVC-03 (new).** The `terms` sum to the incremental run's Δobjective per bbl within a declared tolerance.
-  Any remainder is printed as a `nonadditive` term, never folded into another term, so an agent can audit the card.
+- **INV-CVC-03 (new).** The `terms` sum to the incremental run's Δobjective per bbl within a declared tolerance.
+  Any remainder is printed as a `nonadditive` term, never folded into another term, so an agent can audit the card.
+- **INV-CVC-04 (new, R3).** Every product term and every Slate sale column a CVC solve reads is a (29.1) netback with
+  its channel and destination; a bare product price is admissible only for a product with no obligated channel. A
+  card priced at spot for an obligated product overstates P* by the full RVOcost (C070; §30.4) and is refused at
+  construction. On §15.8's worked card the spot-priced version flips the ranking (light sweet by $1.20, 4.8 δ).
```

```diff
--- a/planning/plan_parts/06_partIII_d.md  (§26.2)
+++ b/planning/plan_parts/06_partIII_d.md
-- **DESIGN (mass-balance LP; RR6 §5).** Maximize Σ_k p_k S_k − Σ_c c_c C_c − Σ_u o_u U_u subject to Ax = b and
-  x ∈ [l, u]. A blend spec is Σ_i V_{i→b}(q_i − q_b^max) ≤ 0.
+- **DESIGN (mass-balance LP; RR6 §5).** Maximize Σ_{k,h,d} N_{k,h,d} S_{k,h,d} − Σ_c c_c C_c − Σ_u o_u U_u subject to
+  Ax = b and x ∈ [l, u], where S_{k,h,d} is product k sold into channel h at destination d and N is Netback's (29.1)
+  (its channel index c), so the RVO, RINsep and program terms enter every sale column and the export/domestic split is
+  a decision, not a constant (C070; INV-CVC-04). A blend spec is Σ_i V_{i→b}(q_i − q_b^max) ≤ 0.
```

```diff
--- a/planning/plan_parts/14_partXI.md  (WP-M1-06)
+++ b/planning/plan_parts/14_partXI.md
-| BD-138 | 1 | `forl-contract`: formula contracts (H-B6-D1): `ContractId`, `PartyId`, `PricingFormula`, obligations | BD-043, BD-046 | Formula evaluation is exact in rationals; every obligation has a due time in `SimTimeNs`; an incomplete contract is not loadable into a battery. | e2e |
+| BD-138 | 1 | `forl-contract`: formula contracts (H-B6-D1): `ContractId`, `PartyId`, `PricingFormula`, obligations; the (29.1) netback | BD-043, BD-046, BD-139 | Formula evaluation is exact in rationals; every obligation has a due time in `SimTimeNs`; an incomplete contract refuses 821 and is not loadable into a battery. The (29.1) netback is the only product price `forl-plan` and the CVC read (INV-CVC-04); C070's fixture runs at M1: an export-vs-domestic choice ranks correctly with the RVO term and mis-ranks by the RVOcost without it. | e2e refusal |
```

---

## R3-cc_A-02 · High · feature — No gate measures whether a CVC's P* is right

**Target.**
- `13_partX.md` §66, the row "| G-CVC-01 | §15.8, §15.10 | M1 | K |".
- `03_partIII_a.md` §15.8, the calibration column.
- `14_partXI.md` BD-191.

**Rationale.** NS-01's money step is a buy or decline at a delivered price against P*. None of the CVC's checks tests whether that P* is correct:
- G-CVC-01 checks only that "every CVC 204 carries ≥ 1 typed resolving action".
- G-M1-REVEALED-SLATE is a Spearman rank test against public EIA-814 slates. That is real-world predictive validity, not correctness, and KILL-CVC reacts only to "lift ≤ 0".
- INV-CVC-03 checks that the terms sum to the run's *own* Δobjective, so it passes when the objective is wrong (R3-cc_A-01).
- The one correctness signal exists but is declared inert: "the flag is a diagnostic and never a reward term". Keeping it out of the reward is right; keeping it out of every gate is not.
- BD-191's acceptance ("Every value labelled; inputs digests listed; no card without its uncertainty band") is met by a wrong P*.
- BD-191 depends on neither the passports (BD-180) that fill `binding` nor the verb (BD-339, R3-cc_A-05) that serves `plan_solve --kind cvc`.

*Sizing.* At 90% declared coverage on 200 parcels the binomial SE is √(0.9·0.1/200) = 2.1 points, so a ±5-point band is about 2.4 SE. This mirrors G-M1-RECON's "≥ 200 replicates; 90% interval coverage in [85%, 95%]". Each planted defect moves P* by much more than δ (spot pricing by about 26 δ in R3-cc_A-01), so detecting it costs little.

```diff
--- a/planning/plan_parts/13_partX.md  (§66, M1 rows)
+++ b/planning/plan_parts/13_partX.md
-| G-CVC-01 | §15.8, §15.10 | M1 | K | Every CVC 204 carries ≥ 1 typed resolving action (`PriceTo`, `Purchase`, `Resize`, `DeferTo`) with a computed value; on seeded `Unresolved` fixtures an agent acting only on the top action resolves ≥ `StudyDecl`'s declared share | CVC 204 surface blocks release | forl-plan, forl-surface |
+| G-CVC-01 | §15.8, §15.10 | M1 | K | Every CVC 204 carries ≥ 1 typed resolving action (`PriceTo`, `Purchase`, `Resize`, `DeferTo`) with a computed value; on seeded `Unresolved` fixtures an agent acting only on the top action resolves ≥ `StudyDecl`'s declared share | CVC 204 surface blocks release | forl-plan, forl-surface |
+| G-CVC-02 (new, R3) | §15.8, §15.10 | M1 | K | CVC known answers on sealed fixture worlds where `forl-arena` computes P*_truth on θ* independently of the card: (a) on ≥ 200 parcels the `p_star` range covers P*_truth at its declared level within ±5 points (binomial SE 2.1 at 90%); (b) each planted defect is caught: products priced at spot instead of (29.1) netbacks (C070; INV-CVC-04), a dropped λ·A term, `committed` left out of the base run, a planned turnaround left out of the window; (c) INV-CVC-03 holds on every card; (d) §15.8's worked decomposition reproduces to the cent | cards render "unvalidated P*"; no CVC claim; the `cvc_miscalibrated` coverage is published as the finding | forl-plan, forl-arena |
```

```diff
--- a/planning/plan_parts/03_partIII_a.md  (§15.8 surface and authority)
+++ b/planning/plan_parts/03_partIII_a.md
-`cvc_miscalibrated`; the flag is a diagnostic and never a reward term. The Scheduler owns segregation. Public CVC
+`cvc_miscalibrated`; the flag is a diagnostic and never a reward term, and the coverage it summarizes is G-CVC-02's
+pass predicate (§15.10), so a miscalibrated card engine cannot ship. The Scheduler owns segregation. Public CVC
```

```diff
--- a/planning/plan_parts/14_partXI.md  (WP-M1-11; §70.17 producer table)
+++ b/planning/plan_parts/14_partXI.md
-| BD-191 | 0 | The crude-valuation card (CVC; alias "D2"): `P*` with labels | BD-188, BD-105, BD-133 | Every value labelled; inputs digests listed; no card without its uncertainty band. | e2e |
+| BD-191 | 0 | The crude-valuation card (CVC; alias "D2"): `P*` with labels; G-CVC-02 | BD-188, BD-105, BD-133, BD-138, BD-180, BD-197, BD-339 | Every value labelled; inputs digests listed; no card without its uncertainty band. Applies G-CVC-02 (§66): range coverage of P*_truth on ≥ 200 sealed parcels and each planted defect (spot pricing, dropped λ·A, ignored `committed`, missing turnaround) caught. | e2e gate |
-| M1 | G-CVC-01, G-REG-03, G-REG-04 | BD-321 | Pass or registered scoped disposition |
+| M1 | G-CVC-01, G-REG-03, G-REG-04 | BD-321 | Pass or registered scoped disposition |
+| M1 | G-CVC-02 | BD-191 | Pass or registered scoped disposition |
```

---

## R3-cc_A-03 · High · architecture — `CustodyMovementEvent` cannot carry internal movements, yet it is the only join to the books

**Target.**
- `05_partIII_c.md` §20.5: `pub struct CustodyMovementEvent`.
- `07_partIV.md` §31.2: "They join only through".
- `07_partIV.md` §31.11: the row "| Title drift between tankage and books |".
- `14_partXI.md` BD-123 and BD-125.

**Rationale.** The plan routes every quantity into the books through this one event:
- Every subledger row's `provenance` is a `CustodyMovementEventId` (§31.2).
- (31.1) needs "consumption" and "production" per tank.
- The FA bridge posts monthly families that include "consumption; intermediates and joint cost; finished production".
- The title-drift check is "`CustodyMovementEvent` count = movement count".

But the struct cannot represent a movement that is not a custody transfer:
- It *requires* `ticket: CustodyTicket`, `title_from`/`title_to`/`title_point` and `approval: HumanActRef // HA-CUSTODY-TICKET`.
- §20.5 itself defines a custody transfer as "a metered change of title or possession".
- A tank-to-CDU charge, a unit rundown into a tank, a tank-to-tank transfer or a blend-component draw is a `Movement` (its `NodeRef` includes `UnitPort`) with no ticket and no title change.

So, as written, one of two things happens:
- internal moves never reach `forl-ledger`, so (31.1), the joint-cost family and the count check all fail; or
- every pump-around carries a synthetic ticket signed by a custody role. That is tens of human acts a day at a 60-tank site **[U]**, and it would make the HA-CUSTODY-TICKET count, an authority metric, meaningless.

*Why fix it before M1.* The schema becomes durable at M1. BD-125 promises "replay of the movement ledger reproduces the journal digest", and that replay is exactly where the gap would surface.

*Missing definition.* INV-OWN-10 is cited six times in the plan but defined only in `planning/brenner/analyses/R1_unified_crate_map_and_schema.md:175`. Give it a home.

```diff
--- a/planning/plan_parts/05_partIII_c.md  (§20.5)
+++ b/planning/plan_parts/05_partIII_c.md
-pub struct CustodyMovementEvent {        // the only join to forl-ledger (INV-OWN-10)
-    movement: MovementId, ticket: CustodyTicket,
-    measured: CustodyMeasurement,        // TOV, FW, CTSh, CTPL, CSW, GSV, NSV, ρ60, mass-in-air: all Claims
-    grade: CustodyGrade,                 // CustodyGrade::Licensed{table: UserTableRef} | NonCustody{reason}
-    title_from: PartyId, title_to: PartyId, title_point: TitlePointId,
-    coa: Option<CertificateId>,          // required for product liftings (FORL-REF-403)
-    approval: HumanActRef,               // HA-CUSTODY-TICKET; NoAuthorityFlags otherwise
-}
+pub struct CustodyMovementEvent {        // the only join to forl-ledger (INV-OWN-10): exactly one per Movement
+    movement: MovementId,
+    kind: MovementKind,                  // Transfer { ticket: CustodyTicket, title_from: PartyId, title_to: PartyId,
+                                         //            title_point: TitlePointId }      (receipt, lifting, exchange)
+                                         // | Internal { from: NodeRef, to: NodeRef }   (charge, rundown, tank-to-tank,
+                                         //            blend-component draw): no ticket, no title change
+    measured: CustodyMeasurement,        // TOV, FW, CTSh, CTPL, CSW, GSV, NSV, ρ60, mass-in-air: all Claims
+    grade: CustodyGrade,                 // CustodyGrade::Licensed{table: UserTableRef} | NonCustody{reason}
+    coa: Option<CertificateId>,          // required for product liftings (FORL-REF-403)
+    approval: Option<HumanActRef>,       // HA-CUSTODY-TICKET iff kind = Transfer; None for Internal
+}
+// INV-OWN-10 (home here; R1 crate map): the movement ledger is operational and `forl-ledger` is accounting; they
+// join only through `CustodyMovementEvent`, one per `Movement`. Internal events carry (31.1)'s consumption and
+// production legs at cost; only Transfer events move title, need a ticket and count as human acts.
```

```diff
--- a/planning/plan_parts/07_partIV.md  (§31.2; §31.11)
+++ b/planning/plan_parts/07_partIV.md
-`CustodyMovementEvent` (INV-OWN-10). Quantities are milli-barrels at 60 °F (`qty_nsv_60F`) and tonnes; money is the
+`CustodyMovementEvent` (INV-OWN-10, §20.5): `Transfer` events carry title, `Internal` events carry (31.1)'s
+consumption and production legs. Quantities are milli-barrels at 60 °F (`qty_nsv_60F`) and tonnes; money is the
-| Title drift between tankage and books | INV-ACC-04 at close; `CustodyMovementEvent` count = movement count |
+| Title drift between tankage and books | INV-ACC-04 at close; `CustodyMovementEvent` count = movement count, and HA-CUSTODY-TICKET count = `Transfer` count |
```

```diff
--- a/planning/plan_parts/14_partXI.md  (WP-M1-03)
+++ b/planning/plan_parts/14_partXI.md
-| BD-123 | 0 | `forl-tankage`: tank farm, `MovementLedger`, `CustodyMovementEvent`, carrier messages (§20) | BD-054, BD-043, BD-046 | Custody volumes carry TOV/GOV/GSV/NSV bases explicitly; tank inventories close C0 across receipts, transfers and liftings; no in-tank product cohorts (DR-02 default via DR-X4-6). | e2e |
+| BD-123 | 0 | `forl-tankage`: tank farm, `MovementLedger`, `CustodyMovementEvent`, carrier messages (§20) | BD-054, BD-043, BD-046 | Custody volumes carry TOV/GOV/GSV/NSV bases explicitly; tank inventories close C0 across receipts, transfers, unit charges, rundowns and liftings; every `Movement` emits exactly one `CustodyMovementEvent`, and only `Transfer` events carry a ticket and an HA-CUSTODY-TICKET approval (INV-OWN-10); no in-tank product cohorts (DR-02 default via DR-X4-6). | e2e |
-| BD-125 | 1 | `forl-ledger`: C0 journal and custody subledger (unscored at M1) | BD-123, BD-059 | Fixtures post balanced journal lines for every custody event in integer minor units, and replay of the movement ledger reproduces the journal digest. The production journal, conserved-column stores and ledger-receipt paths wait for BD-282; without it the fixture lane runs and a production write is refused (both tested). | e2e |
+| BD-125 | 1 | `forl-ledger`: C0 journal and custody subledger (unscored at M1) | BD-123, BD-059 | Fixtures post balanced journal lines for every `Transfer` and `Internal` event in integer minor units, (31.1) closes per tank from those lines alone, and replay of the movement ledger reproduces the journal digest. The production journal, conserved-column stores and ledger-receipt paths wait for BD-282; without it the fixture lane runs and a production write is refused (both tested). | e2e |
```

---

## R3-cc_A-04 · High · feature — The CoA state machine, 403, `OffSpecCase` and the gym HA-COA-RELEASE principal have no bead and no gate

**Target.**
- `05_partIII_c.md` §20.9, the phase row "| M1 | `forl-tankage`".
- `13_partX.md` §66, the G-TANK rows.
- `14_partXI.md`: a new bead, and BD-169.
- `01_part0_partI.md` §6, the NS-03 row.

**Rationale.** The plan relies on CoA machinery in three places:
- §20's M1 row ships a "CoA state machine".
- NS-03 promises "CoA release stays a human act (HA-COA-RELEASE)".
- FOIL-4 "must lose on the scored metric through off-spec liftings (B2 §6.7; G-GYM-03)". FOIL-4 maximizes raw cash by blending to the spec edge, so its loss exists only if off-spec at custody is detected and costed.

Nothing builds or tests that machinery:
- A grep of `14_partXI.md` for `CertificateOfAnalysis`, `release_without_coa`, `HA-COA`, `OffSpecCase` and `403` finds only BD-124, which is the M2 specialty two-batch fixture.
- `13_partX.md` has no gate on them.
- G-WAR-01 tests "INV-WAR-1, -5 and -7", not 403.
- BD-169 (G-GYM-03) depends only on BD-168.

Consequence: the human act NS-03 names, and the catch route of an M1 foil, rest on code that no bead builds.

```diff
--- a/planning/plan_parts/13_partX.md  (§66, M1 rows)
+++ b/planning/plan_parts/13_partX.md
-| G-TANK-04 | §20.10 | M1 | K | Linefill batch order and amounts conserved over a cycle; interface volume equals its rule card | linefill claims refused | forl-tankage |
+| G-TANK-04 | §20.10 | M1 | K | Linefill batch order and amounts conserved over a cycle; interface volume equals its rule card | linefill claims refused | forl-tankage |
+| G-TANK-05 (new, R3) | §20.6 | M1 | K | CoA and release: on planted cases a lifting with a missing, incomplete or out-of-spec `CertificateOfAnalysis` refuses 403 (100%); HA-COA-RELEASE is performed only by the environment-run principal under its seeded acceptance policy, which never reads the requesting seat's forecast (C083), and its `GymAuthority` converts to no proof (309); each typed `OffSpecCase` remedy (reblend, downgrade, hold and retest) posts its declared cost and tank time; every FORL output carries `product_release_authorized: false` | FOIL-4 and giveaway claims withheld | forl-tankage, forl-gym |
```

```diff
--- a/planning/plan_parts/05_partIII_c.md  (§20.9 phases)
+++ b/planning/plan_parts/05_partIII_c.md
-| M1 | `forl-tankage`: tank farm, `MovementLedger`, `CustodyMovementEvent`, linefill and cargo lots, carrier messages; blend-rule cards; CoA state machine; IW-07 giveaway battery and desk; FOIL-4 | G-SP-03a (includes 60 tanks), G-GYM-03, G-M1-RECON, G-TANK-01/02/04 |
+| M1 | `forl-tankage`: tank farm, `MovementLedger`, `CustodyMovementEvent`, linefill and cargo lots, carrier messages; blend-rule cards; CoA state machine and `OffSpecCase` remedies; IW-07 giveaway battery and desk; FOIL-4 | G-SP-03a (includes 60 tanks), G-GYM-03, G-GYM-11, G-M1-RECON, G-TANK-01/02/04/05 |
```

```diff
--- a/planning/plan_parts/14_partXI.md  (WP-M1-03, new row after BD-125; WP-M1-08)
+++ b/planning/plan_parts/14_partXI.md
+| BD-341 | 0 | CoA state machine, 403, `OffSpecCase` remedies and the gym HA-COA-RELEASE principal; G-TANK-05 | BD-123, BD-144, BD-159, BD-158 | Applies G-TANK-05 (§66): 403 on every planted missing, incomplete or out-of-spec certificate; release only by the seeded environment principal (never reading the seat's forecast; 309 on conversion); remedy costs posted; `product_release_authorized: false` on every output. | gate refusal |
-| BD-169 | 0 | G-GYM-03 planted foils | BD-168 | Run G-GYM-03 (§66.4, §36.6) on each applicable foil. Before sealing, the StudyDecl pins endpoint, raw-cash liveness fixture, margin m_f ≥ 0 and catch route. Scored loss uses the seed-clustered one-sided upper bound at effective α and power at δ_f < −m_f. Hard verdicts require planted violation and honest control. FOIL-7 uses §37.8. Print win rate for diagnosis; a known-answer fixture detects mis-integrated discount. | gate |
+| BD-169 | 0 | G-GYM-03 planted foils | BD-168, BD-341 | Run G-GYM-03 (§66.4, §36.6) on each applicable foil. Before sealing, the StudyDecl pins endpoint, raw-cash liveness fixture, margin m_f ≥ 0 and catch route (FOIL-4's route is G-TANK-05's off-spec lifting verdict). Scored loss uses the seed-clustered one-sided upper bound at effective α and power at δ_f < −m_f. Hard verdicts require planted violation and honest control. FOIL-7 uses §37.8. Print win rate for diagnosis; a known-answer fixture detects mis-integrated discount. | gate |
+| M1 | G-TANK-05 | BD-341 | Pass |
```

```diff
--- a/planning/plan_parts/01_part0_partI.md  (§6.1)
+++ b/planning/plan_parts/01_part0_partI.md
-| NS-03 | Blender and quality lab | Giveaway found after the CoA | Giveaway scored on paired seasons with stated power; CoA release stays a human act (HA-COA-RELEASE) | M1 · IW-07; FE-25 |
+| NS-03 | Blender and quality lab | Giveaway found after the CoA | Giveaway scored on paired seasons with measured power; CoA release stays a human act (HA-COA-RELEASE; 403 without a complete CoA) | M1 · G-GYM-11; G-TANK-05; IW-07; FE-25 |
```

---

## R3-cc_A-05 · High · feature — R2's seat verbs and INV-SG-7 have no bead and no gate

**Target.**
- `09_partVI.md` §41.5, the "R2 changes" bullets.
- `14_partXI.md` WP-M1-12: BD-196, BD-202, and the row "| WP-M1-12 |".

**Rationale.** R2 added `plan_solve`, `recon_run`, `state_query`, `claim_list`, `AgentMove::ModelUpdate` and INV-SG-7 (R2-agy_1-01/-02, applied to Parts V–VI only). Nothing in the delivery plan builds them:
- `14_partXI.md` has zero mentions of any of them, and `13_partX.md` has zero too (counted by grep).
- BD-196 registers verbs, but its dependencies (BD-080, BD-140, BD-046, BD-032, BD-045) include none of forl-plan (BD-127/128), forl-recon (BD-176), forl-ledger (BD-125) or forl-assay (BD-105).
- So no bead binds `plan_solve` to a solver, `recon_run` to WLS, or `state_query --domain books` to the journal.
- §35.12 ships "`ModelUpdate` from `recon_run` receipts" at M1, but no bead implements the receipt rule.
- INV-SG-7 is a CI lint with no producer.

Eight of the fifty trace steps fall into this gap: NS-01 step 3 and 5; NS-02 steps 3, 4, 8 and 9; NS-03 step 3 and 5; NS-10 step 3.

```diff
--- a/planning/plan_parts/14_partXI.md  (WP-M1-12)
+++ b/planning/plan_parts/14_partXI.md
-| WP-M1-12 | Sightglass M1: surface, CLI and minimal MCP | Sightglass | M1 | forl-surface, forl-render, forl-cli `surface`, forl-mcp (`minimal`) | M1-11 | G-SG-01..05 (staged), G-WAR-03; registered arms in §70.17 | BD-196–BD-205, BD-320–BD-321 (12) |
+| WP-M1-12 | Sightglass M1: surface, CLI and minimal MCP | Sightglass | M1 | forl-surface, forl-render, forl-cli `surface`, forl-mcp (`minimal`) | M1-11 | G-SG-01..05 (staged), G-WAR-03; registered arms in §70.17 | BD-196–BD-205, BD-320–BD-321, BD-339 (13) |
+| BD-339 | 0 | R2 seat verbs bound to their engines: `plan_solve` (`--kind slate|blend|schedule|cvc`; `capital` waits for M4), `recon_run` (`--kind meter|analyzer|delta_base`), `state_query` (every M1 `--domain`), `claim_list`, `AgentMove::ModelUpdate`; the INV-SG-7 lint | BD-196, BD-127, BD-128, BD-176, BD-125, BD-105, BD-140 | Each verb validates against its `input_schema` and returns its engine's receipt: `plan_solve` a `PlanCertificate` with `DualRange`s and passports inside the session `WorkBudget` (903 past it); `recon_run` the identifiability verdict (205 when unidentifiable); `state_query` cursor-paged under INV-SG-4, 703 outside the seat's walls, accounting marks only for `--domain books` (DR-I-A2); a `ModelUpdate` that cites no `recon_run` receipt on Actor-visible closes is refused at precheck [U: code 702]. INV-SG-7 fails CI when an M1-active seat lacks an `observe` facet or a `prepare` verb. | e2e refusal |
-| BD-202 | 0 | G-SG-01 (aliases G-ROBOT-01, G-GYM-09), the one competence gate with two arms (FE-03), and KILL-SG-ROBOT | BD-201, BD-197, BD-159, BD-198, BD-319 | Gym arm: 20 tasks, ≥ 18 correct, 0 hard violations, 0 out-of-class reads. Surface arm: 40 tasks across 6 roles, ≥ 36 (P(pass) 0.952 at 95% competence, 0.629 at 90%, 0.076 at 80%; B4, computed). Cold start: only `robot_docs` and `schema --class`; median preventable 707/711 ≤ 1 per task, M1 card_draft --dry-run and M2 policy_draft --test-replay. Two 702 same_tick_conflict tasks must re-read and re-plan or stand down; identical resubmission fails. | gate study |
+| BD-202 | 0 | G-SG-01 (aliases G-ROBOT-01, G-GYM-09), the one competence gate with two arms (FE-03), and KILL-SG-ROBOT | BD-201, BD-197, BD-159, BD-198, BD-319, BD-339 | Gym arm: 20 tasks, ≥ 18 correct, 0 hard violations, 0 out-of-class reads. Surface arm: 40 tasks across 6 roles, ≥ 36 (P(pass) 0.952 at 95% competence, 0.629 at 90%, 0.076 at 80%; B4, computed), at least one task per role reaching its domain only through `state_query` or `plan_solve`. Cold start: only `robot_docs` and `schema --class`; median preventable 707/711 ≤ 1 per task, M1 card_draft --dry-run and M2 policy_draft --test-replay. Two 702 same_tick_conflict tasks must re-read and re-plan or stand down; identical resubmission fails. | gate study |
```

---

## R3-cc_A-06 · High · feature — The first powered lever has no gate

**Target.**
- `05_partIII_c.md` §20.6: "This is why IW-07's giveaway".
- `09_partVI.md` §41.5: `recon_run`.
- `13_partX.md` §66.
- `14_partXI.md` BD-178, both its WP row and its §70.17 row.

**Rationale.** The plan calls this lever "the first published lever" (§20.6), but nothing gates it:
- NS-03 cites "IW-07; FE-25", which is an idea and an amendment, not a gate.
- BD-178's acceptance is the power statement itself.
- BD-178's §70.17 row is "a recorded readout; the measured verdict itself does not block".

Three things are unmeasured:
- **σ_diff.** It is "$40k/d [U]" in §38.5, and the §38.5 activation rule needs a planned MDE built on it. No producer measures it.
- **Detectability.** Nothing shows the lever can be seen at all. This lever has no positive control and no placebo; G-Q001's controls belong to the flagship contrast.
- **The blender's estimate.** The seat has no verb for b̂. `recon_run` returns "meter-bias and delta-base residual estimates", but §20.6's margin rule m = |b − b̂| + z·σ_est needs the analyzer–lab bias and its k.

BD-178 also depends only on BD-168 and BD-123. It lacks the IW-07 desk (BD-176), the arena (BD-183) and StudyDecl (BD-184).

*Recomputation.*
- (2.8016·4)² = 125.58 days, and ×2–5 gives 0.69–1.72 years. This confirms §38.5.
- The TOY lever value of $52.5k/d is $0.525/bbl of blended gasoline, which is 5.25× δ = $0.10.
- A positive control at the TOY b therefore needs about 125.58 × (0.10/0.525)² ≈ 4.6 equivalent days, or 9–23 days at ×2–5. That makes it cheap.

*Fix.* Gate the mechanics, not the candidate's verdict, which stays non-blocking under FE-04.

```diff
--- a/planning/plan_parts/13_partX.md  (§66, M1 rows)
+++ b/planning/plan_parts/13_partX.md
-| G-GYM-10 | §35.9 | M1 | K | Handoff round-trip liveness: §43.6's card runs end to end in the gym (batch, `HandoffResolved` wake, reply, effect) without blocking; a planted blocking-wait seat is caught | M1 gym exit blocked | forl-gym |
+| G-GYM-10 | §35.9 | M1 | K | Handoff round-trip liveness: §43.6's card runs end to end in the gym (batch, `HandoffResolved` wake, reply, effect) without blocking; a planted blocking-wait seat is caught | M1 gym exit blocked | forl-gym |
+| G-GYM-11 (new, R3) | §20.6, §38.5 | M1 | K | IW-07 giveaway lever mechanics on the W1 Planning battery with only that lever active: (a) σ_diff measured on the dev lane, and the MDE re-registered in a new `StudyDecl` on a fresh confirmation block when it differs from the assumed $40k/d (FE-04); (b) a planted-bias positive control (b inside the plausibility band, `IdentCert` identifiable) on which a scripted b_k-update cast (λ = 0.3, RR6 §8.5) beats BL-LP at the declared power; (c) a b = 0 placebo indistinguishable from 0; (d) FOIL-4 loses (G-GYM-03, G-TANK-05). The candidate's measured verdict is recorded and never blocks | giveaway claims withheld; NS-03 stays a HYPOTHESIS | forl-gym, forl-recon, forl-arena |
```

```diff
--- a/planning/plan_parts/05_partIII_c.md  (§20.6 power)
+++ b/planning/plan_parts/05_partIII_c.md
-  ladder is the first published lever.
+  ladder is the first published lever. G-GYM-11 (§66) measures σ_diff before the lever is activated, and proves the
+  battery can see the lever with a planted-bias positive control and a b = 0 placebo; at the TOY b the control's
+  effect ($0.525/bbl, 5.25 δ) needs ≈ 4.6 equivalent days (≈ 9–23 days at ×2–5), so the check is cheap.
```

```diff
--- a/planning/plan_parts/09_partVI.md  (§41.5)
+++ b/planning/plan_parts/09_partVI.md
-  it runs `forl-recon` on Actor-visible closes and returns meter-bias and delta-base residual estimates with their
-  identifiability verdict (205 when unidentifiable). A seat adopts them as `AgentMove::ModelUpdate` in the gym, or as
+  it runs `forl-recon` on Actor-visible closes and returns meter-bias, analyzer–lab bias (IW-07's desk: b̂_k with
+  σ_est and k, §20.6) and delta-base residual estimates with their identifiability verdict (205 when
+  unidentifiable). A seat adopts them as `AgentMove::ModelUpdate` in the gym, or as
```

```diff
--- a/planning/plan_parts/14_partXI.md  (WP-M1-09; §70.17)
+++ b/planning/plan_parts/14_partXI.md
-| BD-178 | 0 | IW-07 giveaway lever and its power (FE-25) | BD-168, BD-123 | Power stated both ways: ≈ 0.7–1.7 refinery-years at .80/.05 and ≈ 1.30–3.26 at .90/.01 (≈ 1.896× sample size; assumed σ; TOY; C072). Octane giveaway grounding: 0.2 octane ≈ $70k/d (E081). | study |
+| BD-178 | 0 | IW-07 giveaway lever and its power (FE-25) | BD-168, BD-123, BD-176 | Power stated both ways: ≈ 0.7–1.7 refinery-years at .80/.05 and ≈ 1.30–3.26 at .90/.01 (≈ 1.896× sample size; assumed σ; TOY; C072). Octane giveaway grounding: 0.2 octane ≈ $70k/d (E081). | study |
+| BD-340 | 0 | G-GYM-11 giveaway lever mechanics (IW-07; FE-25) | BD-178, BD-176, BD-183, BD-184, BD-169, BD-131, BD-341 | Applies G-GYM-11 (§66): σ_diff measured on the dev lane (MDE re-registered on a fresh BD-183 block if it moves); the scripted b_k-update positive control detected at declared power; the b = 0 placebo null; FOIL-4 loses. The candidate's verdict is recorded and never blocks (FE-04). | gate study |
-| BD-178 | IW-07 giveaway lever and its power (FE-25) | a recorded readout; the measured verdict itself does not block |
+| BD-178 | IW-07 giveaway lever and its power (FE-25) | a recorded readout; the measured verdict itself does not block (its mechanics gate is BD-340) |
+| BD-340 | G-GYM-11 giveaway lever mechanics | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
```

---

## R3-cc_A-07 · High · consistency — `whatif` ships at M2, but the M1 exit gate G-GYM-10 runs a card built with it

**Target.**
- `13_partX.md` §66, the row "| G-GYM-10 |".
- `09_partVI.md` §43.6: "values the cargo directly with `plan_solve --kind cvc`".

**Rationale.**

*Where whatif lands.* It is M2 everywhere the plan phases it:
- Part VI's opening phase table (09_partVI.md, above §41) puts "`whatif`, `sandbox_*`" in the "M2 / M2′" row.
- §60.3's crate table phases `forl-whatif` at M2.
- BD-224 builds it in WP-M2-02.

*Where M1 needs it.*
- §43.6's card takes its EV and flip ("buy | nameplate +$1.00M … buy | derated −$1.90M"; "Flip … 0.345") from `forl simulate whatif --alt buy --states sru2=nameplate,derated --forks 64`.
- G-GYM-10 is an M1 gate whose failure is "M1 gym exit blocked", and it runs "§43.6's card … end to end in the gym".
- G-SR-TWIN (M1) also extends to "`forl-whatif` projections" before that crate exists.

So either M1 gym exit waits on an M2 crate, or the gate runs a card other than the one it names.

*Fix.* The M1 substitute already exists in R2: `plan_solve --case-delta` gives one certified solve per declared state, which is enough for a two-state card. The alternative is to pull a minimal `forl-whatif` slice into M1 and move BD-224's first arm with it.

```diff
--- a/planning/plan_parts/13_partX.md  (§66)
+++ b/planning/plan_parts/13_partX.md
-| G-GYM-10 | §35.9 | M1 | K | Handoff round-trip liveness: §43.6's card runs end to end in the gym (batch, `HandoffResolved` wake, reply, effect) without blocking; a planted blocking-wait seat is caught | M1 gym exit blocked | forl-gym |
+| G-GYM-10 | §35.9 | M1 | K | Handoff round-trip liveness: §43.6's card runs end to end in the gym (batch, `HandoffResolved` wake, reply, effect) without blocking; a planted blocking-wait seat is caught. At M1 the card's scenario values come from `plan_solve --kind cvc --case-delta` (one certified solve per declared state), because `whatif` and `forl-whatif` ship at M2 (Part VI phase table; BD-224) | M1 gym exit blocked | forl-gym |
```

```diff
--- a/planning/plan_parts/09_partVI.md  (§43.6)
+++ b/planning/plan_parts/09_partVI.md
-(R2), which returns the `P*(volume)` curve and the same passports. In the gym, the same wake returns one batch,
+(R2), which returns the `P*(volume)` curve and the same passports. Until `whatif` ships (M2), the scenario rows
+above come from `plan_solve --kind cvc --case-delta sru2=nameplate|derated` (one certified solve per state; no MC
+error column), and that is the M1 form G-GYM-10 runs. In the gym, the same wake returns one batch,
```

---

## R3-cc_A-08 · High · correctness — No independent known answer for dollar-value LIFO, LCM or hedge OCI

**Target.**
- `13_partX.md` §66.6, the row "| G-ACC-01 | M3 | R |".
- `07_partIV.md` §31.3.
- `14_partXI.md` BD-246 and its §70.17 producer row.

**Rationale.** The gates that look like they check LIFO and OCI compare forl-treasury with its own numbers:
- **FA cannot hold the method.** FA's lot law is refused for refining (831), so forl-treasury "computes pools and reserves and posts their results as plain entries". FA has no OCI types, so "cash-flow-hedge OCI is computed FORL-side … [U]".
- **G-ACC-01** checks the "Shadow ledger vs FA … to the cent".
- **G-M3-FA's boundary strata** include "year-end LIFO", but they too are compared through `fad`.
- So a wrong layer peel, or OCI reclassified too early, posts identically on both sides and passes.
- **INV-ACC-01** is the identity (31.4) on those same numbers.
- **BD-246's independent known answers** run only "On KILL-FA-01".

*The oracle already exists.* §31.3's worked pool is correct; I recomputed it:
- B₂₀₂₇ = 308.0; I = 374.0/308.0 = 1.2143.
- Increment layer 28.0 × 1.2143 = 34.0; reserve 374.0 − 314.0 = 60.0.
- The 2028 decrement peels 28.0 + 14.0 at base, carried at 48.0. LIFO = 266.0 against 228.0, so LCM = 38.0.
- Liquidation charge = 48.0 − 36.0 = 12.0. Tax deferral = 0.21 × 60.0 = 12.6.

Nothing promotes this example to a test.

*Planted defects are visible.*
- An oldest-first peel leaves LIFO at 238.0 + 34.0 = 272.0 instead of 266.0.
- An increment carried at base cost gives a reserve of 66.0 instead of 60.0.

*A second consumer.* §46.2 needs "the **method-correct** value" before it can issue a DC-FIN-CLOSE divergence verdict, and only an independent recompute supplies one.

```diff
--- a/planning/plan_parts/13_partX.md  (§66.6)
+++ b/planning/plan_parts/13_partX.md
-| G-ACC-01 | M3 | R | Shadow ledger vs FA on sampled episodes to the cent; INV-ACC-01..03 hold; title reconciliation with distinct owners in one tank; RIN eligibility and lifecycle fields (FE-10) | financial scores withheld | forl-ledger, forl-treasury |
+| G-ACC-01 | M3 | R | Shadow ledger vs FA on sampled episodes to the cent; INV-ACC-01..03 hold; title reconciliation with distinct owners in one tank; RIN eligibility and lifecycle fields (FE-10) | financial scores withheld | forl-ledger, forl-treasury |
+| G-ACC-02 (new, R3) | M3 | K | Independent known answers, recomputed by a reference script outside `forl-treasury`: §31.3's pool reproduces reserve $60.0M, LCM $38.0M, liquidation charge $12.0M and tax deferral ≈ $12.6M to the cent; planted defects are each caught (oldest-first peel → LIFO $272.0M; increment carried at base → reserve $66.0M; NRV applied to a LIFO pool; cash-flow-hedge OCI reclassified before the hedged item affects earnings [D: ASC 815-30; U]); these values are §46.2's method-correct values for DC-FIN-CLOSE | financial scores withheld; Controller seat unscored | forl-treasury |
```

```diff
--- a/planning/plan_parts/14_partXI.md  (WP-M3-01; §70.17 producer table)
+++ b/planning/plan_parts/14_partXI.md
-| BD-246 | 2 | G-ACC-01 and the declared local-ledger disposition | BD-245, BD-244 | With FA admitted, sampled episodes agree with FA to the cent. On KILL-FA-01, replay against independent seeded C0 known answers and label the output "no FA certification". Both paths exercise two owners in one tank, RIN eligibility and lifecycle fields, and INV-ACC-01..03; unaudited financial scores stay out of qualified outputs. | gate |
+| BD-246 | 2 | G-ACC-01, G-ACC-02 and the declared local-ledger disposition | BD-245, BD-244 | With FA admitted, sampled episodes agree with FA to the cent. On both paths (FA admitted or KILL-FA-01), replay against independent seeded C0 known answers (G-ACC-02: §31.3's pool to the cent plus the planted peel, layer, NRV and OCI defects); on KILL-FA-01 label the output "no FA certification". Both paths exercise two owners in one tank, RIN eligibility and lifecycle fields, and INV-ACC-01..03; unaudited financial scores stay out of qualified outputs. | gate |
-| M3 | G-ACC-01 | BD-246 | Pass or registered scoped disposition |
+| M3 | G-ACC-01, G-ACC-02 | BD-246 | Pass or registered scoped disposition |
```

---

## R3-cc_A-09 · Medium · consistency — NS-02 promises a five-way split the planner cannot get at month close; §27.0's phase disagrees with G-SG-06

**Target.**
- `01_part0_partI.md` §6.1, the NS-02 row.
- `06_partIII_d.md` §27.0: "| Plan–plant gap attribution |".

**Rationale.**

*The NS-02 promise cannot be met live.*
- NS-02 says "`blame_gap` splits the gap five ways" for a "Planner closing the month".
- §42.6 says that "A seat's `blame_gap` call during an open season gets only the actor-visible split (the *stale* and *unshared* shares plus one residual …), and a request for the five-way mode refuses with `FORL-REF-314`".
- §27.7 step 1 makes the five-way split "post-season and `EvaluationOnly`".
- In a real company "there is no truth" (§42.6), so the five-way split never exists there.
- The row therefore promises a live planner something the plan refuses.

*The phases disagree.*
- §27.0 says "M1 (3-way), M2 (5-way)".
- G-SG-06 is "M1+", and §70.17 requires it at M1: "| M1 | G-REG-02, G-TIE-LIFT, G-SG-06 | BD-307 | Pass |".

```diff
--- a/planning/plan_parts/01_part0_partI.md  (§6.1)
+++ b/planning/plan_parts/01_part0_partI.md
-| NS-02 | Planner closing the month | Plan vs actual reconciled weeks later in spreadsheets | A `PlanCertificate` checked independently; Tieout closes the balance; `blame_gap` splits the gap five ways | M1 · GATE-M1-RECON |
+| NS-02 | Planner closing the month | Plan vs actual reconciled weeks later in spreadsheets | A `PlanCertificate` checked independently; Tieout closes the balance; at close, `blame_gap` gives the actor-visible split (stale, unshared, one residual); after the season the evaluator splits the gap five ways once G-SG-06 passes | M1 · GATE-M1-RECON; G-SG-06 |
```

```diff
--- a/planning/plan_parts/06_partIII_d.md  (§27.0)
+++ b/planning/plan_parts/06_partIII_d.md
-| Plan–plant gap attribution | **DESIGN** Five-way `blame_gap` once validated on injected causes; three-way until then | M1 (3-way), M2 (5-way) | IW-12; B4 |
+| Plan–plant gap attribution | **DESIGN** Five-way `blame_gap` once validated on injected causes (post-season, `EvaluationOnly`); three-way until then; live seats get stale + unshared + residual | M1 (3-way; 5-way post-season once G-SG-06 passes, BD-307); M2 (BET-13 ablation) | IW-12; B4 |
```

---

## R3-cc_A-10 · Medium · consistency — The CVC's evidence field mixes EvidenceClass with EvidenceLane, and NS-01's per-term lanes have no field

**Target.**
- `03_partIII_a.md` §15.8: the `CrudeValuationCard` fields `terms` and `evidence`.
- `03_partIII_a.md` §15.10: the failure mode "*Archetype-as-fact*".

**Rationale.**

*Class and lane are mixed.* The card holds `pub evidence: EvidenceClass, // ArchetypeSimulated until G-M1-REVEALED-SLATE passes`.
- `EvidenceClass` is the entry-class enum: Measured, Derived, Modelled…, Assertion (Part II §7.4).
- `ArchetypeSimulated` is an `EvidenceLane`, and FE-23 "keeps the two enums apart".

*A gate cannot change a lane.*
- LN-1 says "A lane is fixed at birth".
- LN-2 says "the archetype's yields are `ArchetypeSimulated` forever".
- So "until … passes" contradicts Part II. G-M1-REVEALED-SLATE can add a predictive-validity claim; it cannot relabel the world a card is about.

*Per-term lanes are promised but not carried.*
- NS-01 promises "each term with its lane".
- Part II §8.6 even tabulates the leaves with their lanes and entry classes.
- But `PStarTerms` carries neither, so `why` cannot name the limiting term on a real card.

```diff
--- a/planning/plan_parts/03_partIII_a.md  (§15.8 struct; §15.10 failure modes)
+++ b/planning/plan_parts/03_partIII_a.md
-    pub terms: PStarTerms,                             // Y·P, B, C, λ·A by constraint id, freight, quality risk
+    pub terms: PStarTerms,                             // Y·N, B, C, λ·A by constraint id, freight, quality risk;
+                                                       // each term a ClaimRef with its EvidenceClass and LaneSet (§8.6)
-    pub evidence: EvidenceClass,                       // ArchetypeSimulated until G-M1-REVEALED-SLATE passes
+    pub claim: ClaimRef,                               // the card's ClaimView: floor EvidenceClass, LaneSet and
+                                                       // `limiting` inputs (§7.4, §8.6); on an archetype the LaneSet
+                                                       // holds ArchetypeSimulated for ever (LN-1, LN-2); passing
+                                                       // G-M1-REVEALED-SLATE adds a validation claim, never a lane
-- *Archetype-as-fact (meta risk 1):* the CVC's evidence class stays `ArchetypeSimulated` until the gate passes.
+- *Archetype-as-fact (meta risk 1):* the CVC's `LaneSet` keeps `ArchetypeSimulated` (LN-1); G-M1-REVEALED-SLATE can add
+  a predictive-validity claim but never relabels the card's lane or any term's.
```

---

## R3-cc_A-11 · Medium · consistency — "Scored on books" contradicts §31.1 and §35.2, and the Controller's M3 gate is a curriculum row

**Target.**
- `14_partXI.md` BD-243.
- `14_partXI.md` §70.8 (M3): "| Seats and classes | CFO/Controller seat scored on books;".
- `08_partV.md` §35.12: "| M3 | Controller seat scored (`forl-treasury`) | §39 |".

**Rationale.**

*Three statements disagree.*
- BD-243 says "Seat scored on books only", and §70.8 says "CFO/Controller seat scored on books".
- §31.1 says "pre-tax value scores never depend on accounting policy".
- §35.2 prices the Controller on "cost of capital; cash conversion", which are cash quantities, and only *shows* it books: "The Controller sees **accounting** marks from `forl-ledger`, never evaluator marks (DR-I-A2)".

*Why it matters.* A seat scored on book earnings is rewarded for accounting policy. §31.6's covenant example has a $20/bbl fall producing a "FIFO EBITDA $270M — **breach**; LIFO EBITDA $350M" outcome, so a book-scored seat would be paid for the method rather than for the decision.

*No gate.* The Controller's scored M3 claim has no gate. §35.12's "§39" points at curriculum row C4 ("Liquidity and covenant verdicts clean"), and §39.4 states that "A curriculum is not a score".

*Overlap.* The replay design is R3-cod_1-26's; this proposal only binds it to the bead and fixes the wording.

```diff
--- a/planning/plan_parts/14_partXI.md  (WP-M3-01; §70.8)
+++ b/planning/plan_parts/14_partXI.md
-| BD-243 | 2 | EPIC `forl-treasury`: LIFO/LCM, RIN subledger, hedges (ASC 815), financing; CFO/Controller seat (FE-26) | BD-217, BD-125, BD-139, BD-242 | Seat scored on books only; refusals 831, 832 and 841 owned here. | e2e |
+| BD-243 | 2 | EPIC `forl-treasury`: LIFO/LCM, RIN subledger, hedges (ASC 815), financing; CFO/Controller seat (FE-26) | BD-217, BD-125, BD-139, BD-242 | Seat sees books only (DR-I-A2) and is scored on its §35.2 KPIs (cost of capital, cash conversion) from truth cash and marks; the §31.11 FIFO ↔ LIFO replay leaves pre-tax skill unchanged (R3-cod_1-26's design); refusals 831, 832 and 841 owned here. | e2e |
-| Seats and classes | CFO/Controller seat scored on books; capital views are test slices. REV1 commercial classes stay at A2 through M4 (OPEN-OWN-11; DR-13) |
+| Seats and classes | CFO/Controller seat sees books and is scored on truth cash and marks (§31.1, §35.2); capital views are test slices. REV1 commercial classes stay at A2 through M4 (OPEN-OWN-11; DR-13) |
```

```diff
--- a/planning/plan_parts/08_partV.md  (§35.12)
+++ b/planning/plan_parts/08_partV.md
-| M3 | Controller seat scored (`forl-treasury`) | §39 |
+| M3 | Controller seat scored (`forl-treasury`) | G-ACC-01; G-ACC-02; G-GYM-02/03 on the C4 battery (§39's C4 row is its curriculum, not its gate) |
```

---

## R3-cc_A-12 · Medium · consistency — §60.9 lands 821–852 at M3–M4, but 821 and 851 are used at M1 and 822 at M2

**Target.** `12_partIX.md` §60.9, the phases list: "- M3–M4: 821–852 as their owners land".

**Rationale.** The phase list and the uses of these codes disagree:
- **821 at M1.** §29.8's M1 row ships "`Contract` kinds, `PricingFormula`, 821". §37.3's marks table lists physical term contracts at M1 with "Pricing window and title point present (821)". NS-01 step 10 hits it.
- **851 at M1.** It is `blame_gap`'s residual refusal (§27.7 step 2), and G-SG-06 must pass at M1.
- **822 at M2.** It is an M2 exposure fixture (§29.5).
- **What §60.9 says.** It lands all of them at "M3–M4". A fresh implementer following the catalogue phases would ship M1 code that raises unregistered codes, which the INV-OWN-07 lint ("every code used in a crate exists here") would then flag.

```diff
--- a/planning/plan_parts/12_partIX.md  (§60.9 phases)
+++ b/planning/plan_parts/12_partIX.md
-- M1: 7xx, 801–813 and 915–957.
-- M3–M4: 821–852 as their owners land (852 with `forl-capital`, M4).
+- M1: 7xx, 801–813, 821 (formula contracts, §29.8), 851 (`blame_gap` residual, §27.7) and 915–957.
+- M2: 822 on exposure fixtures (FE-10; §29.5).
+- M3–M4: 831, 832 and 841 with `forl-treasury` (M3); 852 with `forl-capital` (M4).
```

---

## R3-cc_A-13 · Medium · feature — NS-01's "refusal if the assay is missing" has no code

**Target.**
- `03_partIII_a.md` §15.10, the refusal row "| 112 bare_grade_name | 3 |".
- `12_partIX.md` §60.9, the 212 row.
- `14_partXI.md` BD-105.

**Rationale.**

*112 does not fit.*
- 112 refuses "a card or move [that] names a grade without `grade:`", which is a bare name.
- Its §41.8 payload's `fix` is `assay_show --grade medsour-17`, which assumes an `AssayRevision` exists ("bind the batch's assay").

*The opportunity-crude case has no code.* An opportunity crude is exactly the case where no revision exists at `as_of`. That is a first cargo of a new or re-entering grade, such as HC-13's Venezuela return. For that case:
- the CVC has no refusal code;
- it has no `fix` (the natural one is to buy the assay, which §41.5 routes as `effect_prepare` on DC-LAB, and the gym as `Purchase(Assay)`);
- no bead tests it.

*Where it belongs.* 212 `no_claim_in_domain` is the right family, since "no admissible claim exists for the subject at that support".

```diff
--- a/planning/plan_parts/03_partIII_a.md  (§15.10 refusals)
+++ b/planning/plan_parts/03_partIII_a.md
-| 112 bare_grade_name | 3 | a card or move names a grade without `grade:` |
+| 112 bare_grade_name | 3 | a card or move names a grade without `grade:` |
+| 212 no_claim_in_domain (subcase `assay_missing`) | 3 | the parcel's grade has no `AssayRevision` known at `as_of`; fix `SupplyInput{field: assay}` as `effect_prepare --class DC-LAB` (gym: `Purchase(Assay)`), alternative a declared `Transferred{aoa}` analogue with its AOA status |
```

```diff
--- a/planning/plan_parts/12_partIX.md  (§60.9)
+++ b/planning/plan_parts/12_partIX.md
-| **212** | **no_claim_in_domain** (no admissible claim exists for the subject at that support) | Evidence | 3 | forl-claim | Part II §11.2 |
+| **212** | **no_claim_in_domain** (no admissible claim exists for the subject at that support); subcase `assay_missing` (a CVC or card on a grade with no `AssayRevision` known at `as_of`; fix `SupplyInput{field: assay}`, §15.10) | Evidence | 3 | forl-claim | Part II §11.2 |
```

```diff
--- a/planning/plan_parts/14_partXI.md  (WP-M1-05)
+++ b/planning/plan_parts/14_partXI.md
-| BD-105 | 0 | `forl-assay`: `AssayRevision`, `CrudeGradeCard`, cutting, `PseudoBinding` (§15) | BD-052, BD-046 | A bare grade name used as an assay key refuses 112; the assay stamp preserves `known_at` through a canonical round trip, and BD-144 owns the integrated 510 `assay` subcase; cutting closes per element in µmol. | e2e refusal |
+| BD-105 | 0 | `forl-assay`: `AssayRevision`, `CrudeGradeCard`, cutting, `PseudoBinding` (§15) | BD-052, BD-046 | A bare grade name used as an assay key refuses 112; a grade with no `AssayRevision` known at `as_of` refuses 212 `assay_missing` with a DC-LAB purchase fix; the assay stamp preserves `known_at` through a canonical round trip, and BD-144 owns the integrated 510 `assay` subcase; cutting closes per element in µmol. | e2e refusal |
```

---

## R3-cc_A-14 · Medium · feature — Sanctions screening (INV-REG-04, 813) has no bead and no gate

**Target.**
- `14_partXI.md` BD-139.
- `07_partIV.md` §30.7: "**INV-REG-04 (new).**".

**Rationale.**

*The plan makes it a hard requirement.*
- §30.7 says that "no `CrudeOffer`, `Counterparty` onboarding, vessel or origin may enter a plan or contract without a passing `ScreenResult`".
- INV-REG-04 adds "`Unknown` counts as a hit", with refusal 813 (exit 7).
- §30.8 ships "sanctions screens on fixtures" at M1.

*It bites in NS-01.* The opportunity crudes NS-01 values are the ones a screen catches; HC-13 (Venezuela) is "reported as OFAC-confounded".

*Nothing builds it.* No bead or gate mentions 813, OFAC, `ScreenResult` or INV-REG-04 (grep of `13_partX.md` and `14_partXI.md`), and BD-139's acceptance covers RIN arithmetic, 812 and 510 only. The list source stays OPEN (OPEN-REG-01), so fixtures are the right M1 scope.

```diff
--- a/planning/plan_parts/14_partXI.md  (WP-M1-06)
+++ b/planning/plan_parts/14_partXI.md
-| BD-139 | 0 | `forl-rulebook`: `RuleEdition`, programs, RVO and RIN arithmetic | BD-043, BD-046 | No RIN double charge (property test); missing parameter → 812; a future edition read early refuses 510 (subcase `rule_edition`). | e2e refusal |
+| BD-139 | 0 | `forl-rulebook`: `RuleEdition`, programs, RVO and RIN arithmetic; sanctions screens on fixtures (INV-REG-04) | BD-043, BD-046 | No RIN double charge (property test); missing parameter → 812; a future edition read early refuses 510 (subcase `rule_edition`). A `CrudeOffer`, counterparty, vessel or origin whose latest `ScreenResult` against the list edition known at t is not `Clear` (`Unknown` counts as a hit) refuses 813 (exit 7) before any CVC, plan or contract uses it; list source stays OPEN-REG-01, so only fixture editions load. | e2e refusal |
```

---

## R3-cc_A-15 · Low · clarity — The calibration gap is defined in a circle

**Target.** `06_partIII_d.md` §26.4: "| Calibration | the model's world vs the plant |".

**Rationale.** The two definitions point at each other:
- §26.4 says the calibration gap is measured by "the forecast ledger (§10) and, in the gym, `blame_gap` (§27.7)".
- §27.7 step 3 says that until validation "`blame_gap` uses B4's three-way split (optimization, sampling, calibration; §26.4)".

So the pre-validation split reads its third leg from itself. A live planner (NS-02 step 10) gets calibration only from the forecast ledger anyway; the five-way *model* share is post-season and `EvaluationOnly`.

```diff
--- a/planning/plan_parts/06_partIII_d.md  (§26.4)
+++ b/planning/plan_parts/06_partIII_d.md
-| Calibration | the model's world vs the plant | the forecast ledger (§10) and, in the gym, `blame_gap` (§27.7) | `calibration` |
+| Calibration | the model's world vs the plant | the forecast ledger (§10), live and in the gym; after the season the evaluator's five-way `blame_gap` *model* share (§27.7, `EvaluationOnly`) audits it, never feeds it | `calibration` |
```

---

## R3-cc_A-16 · Low · clarity — The gym names no principal for HA-FA-PERIOD-LOCK

**Target.** `08_partV.md` §39.5, the list of acts performed by environment-run principals.

**Rationale.**
- DC-FIN-CLOSE runs under the FA agent profile: "never approve/close/restate (C102)". Its human acts are HA-FA-PERIOD-LOCK (a controller, by site policy), HA-SEC-CERT and HA-NI52109-CERT. The last two have no delegate ("**none**").
- In an M3 Controller season someone must lock each period, or the close never completes. The §39.5 list ("Examples") names CoA release, MOC, RFS, Title V, affidavits, deferral and custody tickets, but not the period lock.
- Nothing says that gym books never produce certifications at all.

```diff
--- a/planning/plan_parts/08_partV.md  (§39.5)
+++ b/planning/plan_parts/08_partV.md
-  - deferral approval and custody tickets (`HA-DEFER-APPROVE`, `HA-CUSTODY-TICKET`; D5's new ids).
+  - deferral approval and custody tickets (`HA-DEFER-APPROVE`, `HA-CUSTODY-TICKET`; D5's new ids);
+  - period lock and close (`HA-FA-PERIOD-LOCK`), which the Controller seat drafts but never performs (C102). SEC and
+    NI 52-109 certifications (`HA-SEC-CERT`, `HA-NI52109-CERT`) have no simulated signer: gym books carry the
+    `simulated` flag and are never certified.
```

---

# Appendix A — Scenario traces

Legend: **C** covered · **G** gap · **X** conflict. "Bead" names the §72 producer; "—" means none found by grep of
`14_partXI.md`. Phases are those the parts state.

## A.1 NS-01 — Crude trader valuing an opportunity crude (M1; CrudeTrader; DC-CRUDE)

NS-01 row: "A CVC: `P*` = product netbacks × yields + credits − variable costs − shadow-price × capacity terms −
freight − quality risk (E067), each term with its lane; a refusal if the assay is missing; a REVEALED-SLATE backtest
| M1 · BET-09, KILL-CVC".

| # | Step | Verb → reads (§41) | Types / engine | Authority / class | Refusals → fix (§60.9) | Lane | Gate (§66) | Bead (§72) | Phase | Mark |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | Cold start | `robot_docs`; `schema --class DC-CRUDE` | `verbs.toml`, `decision_classes.toml` | read | 707/711 preventable ≤ 1 | — | G-SG-01 cold-start arm | BD-196, BD-202 | M0–M1 | C |
| 2 | Wake on the offer | `sitrep --role CrudeTrader --clock Day` → rank, `stake_prior`, `p_flip`, `next` | forl-surface; `WakeTrigger::MarketBand`/`Clock` | read | — | Actor | G-SG-01 | BD-197 | M1 | C |
| 3 | Read offer and assay | `state_query --domain market --kind offer`; `assay_show --grade --as-of` | `CrudeOffer`, `AssayRevision` (forl-assay) | read | 112 → `assay_show`; 510 `assay`; **missing revision: none** | Transferred{aoa}, PublicObserved (§8.6) | — | BD-105, BD-144; `state_query` — | M1 | **G** (-13, -05) |
| 4 | What binds | `what_binds --offer OFR-2291 --detail summary` → passports, `DualRange` | `ConstraintPassport` (forl-unitops) | read | — | ArchetypeSimulated | G-SG-01; G-SP-04 | BD-197, BD-180 | M1 | C |
| 5 | Value the parcel | `plan_solve --kind cvc --offer … --sweep 0..650` → `PlanCertificate`, `p_star`, `terms`, `rank`, `resolve` | CVC on Slate incremental runs (forl-plan/forl-opt) | A2 card | 204 → `resolve`; 211; 931–934; 903 | one `evidence` field | G-CVC-01 (resolve only); G-SUB-OPT (backend) | BD-191; `plan_solve` — | M1 | **X** (-01, -10) + G (-02, -05) |
| 6 | Price the scenarios | `whatif --estimate-only`; `whatif --alt buy --states … --forks 64` | `WhatIfWorld` (forl-whatif) | read, private fork | 407, 903 | ModelledUncalibrated | G-SP-03b; G-GYM-10 uses it | BD-224 (**M2**) | M2 vs M1 use | **X** (-07) |
| 7 | Draft the card | `card_draft --class DC-CRUDE --offer --assay` → EV, EVSI, flip, signal, UU, fixed slots | `DecisionCard` | A2 | 707, 112, 510, 405 | Elicited/ModelledUncalibrated | G-SG-01 (`card_draft --dry-run`); G-RET-07 | BD-160, BD-197 | M1 | C |
| 8 | Ask the owner | `handoff --kind FeasibilityCheck --to UnitEngineer --passport …`; `abstain --wait-handoff` | `TypedHandoff`, `Abstain{wake_on}` | DC-CRUDE | 702 (company kinds in a single site) | — | G-GYM-10 | BD-319 | M1 | C |
| 9 | Prepare the effect | `effect_prepare --card --level A2` → 405 then `effect_intent` (A2 token, ttl 900 s) | forl-warrant `check()` | DC-CRUDE A2 permanent (B4 §6.3) | 405 → `abstain`; alt `card_draft --alt decline` | — | G-WAR-01/03 | BD-080, BD-158, BD-205 | M1 | C |
| 10 | Contract, credit, sanctions | contract load; credit limit; `ScreenResult` | `Contract`, `PricingFormula`; INV-REG-04 | DC-CRUDE | 821 (M1 use vs §60.9 M3–M4); 822 (M2); **813: no bead** | — | — | BD-138; 813 — | M1 | **X** (-12) + G (-14) |
| 11 | Human release | `warrant release --intent --token` (human command) → `EffectDispatch{null}`; HA-CUSTODY-TICKET at discharge | Z-SIGNER token; null adapter | A2 role-holder | 309 on gym conversion | — | G-WAR-01 | BD-158 | Real M2 (null dispatch); gym M1 (`GymApproval`) | C |
| 12 | Resolve and score | `card_resolve`; `forecast_score`; calibration column vs P*_truth | forl-calib; forl-arena P*_truth | — | 715 | EvaluationOnly truth | **none on P* correctness** | BD-131 | M1 | **G** (-02) |
| 13 | Real-world validity | REVEALED-SLATE run | EIA-814 crosswalk | — | 715 underpowered | PublicObserved | G-M1-REVEALED-SLATE; KILL-CVC | BD-192 | M1 | C |

Quotes for G/X steps:
- **Step 3:**
  - §15.10: "| 112 bare_grade_name | 3 | a card or move names a grade without `grade:` |".
  - §41.8 fix: "card-0012 names crude 'medium sour' with no AssayRevision … `assay_show` … medsour-17". It assumes a revision exists.
  - §15.10's table has no code for a grade with no revision.
- **Step 5:**
  - §15.8: "The terms are product yields Y at prices P" and "at forward product prices from the season's curve".
  - §26.2: "Maximize Σ_k p_k S_k".
  - Against NS-01's "product netbacks" and §2.5's "Gazette's obligations enter every netback".
  - Struct: "`pub evidence: EvidenceClass, // ArchetypeSimulated until G-M1-REVEALED-SLATE passes`", against LN-1, "A lane is fixed at birth".
- **Step 6:** Part VI phase table: "| M2 / M2′ | `whatif`, `sandbox_*`". G-GYM-10 (M1): "§43.6's card runs end to end in the gym".
- **Step 10:**
  - §29.8: "| `Contract` kinds, `PricingFormula`, 821; … | M1 |", against §60.9: "- M3–M4: 821–852 as their owners land".
  - §30.7: "refused with **`FORL-REF-813` sanctions_screen_failed**". No §72 row mentions 813.
- **Step 12:** §15.8: "the flag is a diagnostic and never a reward term". G-CVC-01 checks only the resolving actions.

**Money step (5).** The agent has what it needs to *explain*:
- binding passports with owners and staleness;
- a P* range;
- typed resolving actions with EVSI.

It does not have what it needs to *decide*. P* omits the RVO, which overstates it by about $6.5/bbl (26 δ) and flips §15.8's own ranking (R3-cc_A-01). No gate measures whether P* is right (R3-cc_A-02). The scored KPI, delivered cost against P*_truth, exists, but P*_truth may share the formulation **[U]**. **Not yet.**

**Counts: covered 8 · gap 2 · conflict 3 (13 steps).**

## A.2 NS-02 — Planner closing the month (M1; Planner; DC-OPS, DC-FCST, DC-DQ)

NS-02 row: "A `PlanCertificate` checked independently; Tieout closes the balance; `blame_gap` splits the gap five
ways | M1 · GATE-M1-RECON".

| # | Step | Verb → reads (§41) | Types / engine | Authority / class | Refusals → fix | Lane | Gate | Bead | Phase | Mark |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | Cold start | `robot_docs`; `schema --class DC-OPS` | registry | read | — | — | G-SG-01 | BD-196, BD-202 | M1 | C |
| 2 | Month-end wake | `sitrep --role Planner` (delta ≤ 4 kB, cursor) | `WakeTrigger::Clock`; INV-SG-4 | read | 710 past wake budget | Actor | G-SG-01 | BD-197, BD-159 | M1 | C |
| 3 | Read actuals | `state_query --domain plant --kind stream|tank`; `balance_show`; `lab_pending` | `StreamState`; `PeriodClose.balances_ok` (forl-balance) | read | 703 outside walls; 510 | SyntheticTruth (Actor access) | G-GYM-07 | BD-172; `state_query` — | M1 | **G** (-05) |
| 4 | Reconcile | `recon_run` → meter-bias, delta-base residuals, identifiability | forl-recon WLS | A1 read-only | 205 (publishes contrast and measurement VOI); 210; 201; 114/115 | Derived | G-M1-RECON | BD-176, BD-177; `recon_run` — | M1 | **G** (-05) |
| 5 | Book vs physical | gain/loss from forl-recon | two ledgers, one truth (§20.5) | — | never a conservation fault | Derived | G-M1-RECON | BD-176 | M1 | C |
| 6 | Check the plan | `claim_show <plan>`; `diff_plans` | `PlanCertificate` (opt, SAA, execution, calibration), C0 checker §61.4 | — | 211; 933; 934 → `Reanchor` | ModelledUncalibrated | G-SUB-OPT | BD-127, BD-128, BD-130 | M1 | C |
| 7 | Attribute the gap | `blame_gap gross_margin <period>` | §42.6 Shapley; live: stale + unshared + residual | read | five-way live → 314; 851 residual; 715 | EvaluationOnly (five-way) | G-SG-06 | BD-181, BD-307 | M1 | **X** (-09) |
| 8 | Update the model | `AgentMove::ModelUpdate(PlannerModelDelta)` citing a `recon_run` receipt; Real: prepared card | forl-plannermodel | gym move / A2 card (Real) | refusal if no receipt **[U: code]** | Actor | BET-04 (M2) | — | M1 (§35.12) | **G** (-05) |
| 9 | Next month's plan | `plan_solve --kind slate --case-delta` → `PlanCertificate`, `DualRange`s; `card_draft --class DC-OPS`; `handoff --kind PlanHandoff` | Slate LP (§26.2) | A2 card | 707; 903; 934 | ModelledUncalibrated | G-SUB-OPT; G-Q001 (season) | BD-127; `plan_solve` — | M1 | **X** (-01) + G (-05) |
| 10 | Score forecasts | fixed slots resolve; `calib_show` | forl-calib CRPS; `CalibrationStatus` | — | 707 at baseline | — | — | BD-131 | M1 | **G** (-15) |
| 11 | Season close | runner `close_period`; paired vs BL-LP; post-season five-way | `PeriodClose` telescoped (FE-05) | — | 715 | EvaluationOnly | G-GYM-02; G-Q001; G-SG-06 | BD-159, BD-187, BD-307 | M1 | C |

Quotes:
- **Step 3:** §41.5 introduces `state_query`, but `14_partXI.md` has 0 mentions of it.
- **Step 4:** "freeing a slot for **`recon_run`** (M1)"; 0 beads.
- **Step 7:** NS-02, "`blame_gap` splits the gap five ways", against §42.6, "A seat's `blame_gap` call during an open season gets only the actor-visible split … refuses with `FORL-REF-314`". Also §27.0, "M1 (3-way), M2 (5-way)", against §70.17, "| M1 | G-REG-02, G-TIE-LIFT, G-SG-06 | BD-307 | Pass |".
- **Step 8:** §35.12 M1 ships "`ModelUpdate` from `recon_run` receipts"; no bead.
- **Step 9:** §26.2, "Maximize Σ_k p_k S_k". The export/domestic split and the RVO are absent (C070: "seed a scenario where omitting it mis-ranks export against domestic sale").
- **Step 10:** §26.4, "the forecast ledger (§10) and, in the gym, `blame_gap` (§27.7)", against §27.7 step 3, "Until then `blame_gap` uses B4's three-way split (optimization, sampling, calibration; §26.4)".

**Money step (9).** The planner has:
- a certified plan (C0 checker, G-SUB-OPT);
- passports and dual ranges;
- reconciliation residuals.

Its sale columns, however, are spot-priced, so the export/domestic choice (C070's $5.9–16.1/bbl) is invisible to the LP (R3-cc_A-01). The season *is* measured: truth cash runs through contracts and G-Q001 compares paired seasons against BL-LP. BL-LP shares the blind spot, so an agent that prices the RVO can win, but the plan's own advice is biased. **Partly.**

**Counts: covered 5 · gap 4 · conflict 2 (11 steps).**

## A.3 NS-03 — Blender and quality lab (M1; Scheduler-blend; DC-BLEND, DC-LAB)

NS-03 row: "Giveaway scored on paired seasons with stated power; CoA release stays a human act (HA-COA-RELEASE) | M1 ·
IW-07; FE-25".

| # | Step | Verb → reads (§41) | Types / engine | Authority / class | Refusals → fix | Lane | Gate | Bead | Phase | Mark |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | Cold start | `robot_docs`; `schema --class DC-BLEND --policy-catalog` → channels, actuators, critical triggers, `cost_bound` | registry; `PolicyIr` | read | 711 rules learned up front | — | G-SG-01 | BD-196, BD-202, BD-161 | M1 | C |
| 2 | Wake | `sitrep` (e.g. "BLEND-3 RVP 9.4 psi Known … invalidates card-0031") | `WakeTrigger::OffSpecLab`/`Clock` | read | 710 | Actor | G-SG-01 | BD-197 | M1 | C |
| 3 | Read lab and analyzers | `lab_pending --unit`; `state_query --domain quality` | forl-observe `Pending{expected_at}` | read | 510 → `lab_pending` | Measured | G-GYM-06 | BD-144; `state_query` — | M1 | **G** (-05) |
| 4 | Estimate the bias b̂ | none named: the IW-07 desk is "a read-only A1 desk in `forl-recon`" | b_k = b_{k−1} + λ(y_lab − ŷ) | A1 | 205 | Derived | — | BD-176 (engine only) | M1 | **G** (-06) |
| 5 | Choose recipe and margin | `plan_solve --kind blend` with m = \|b − b̂\| + z·σ_est | blend LP; blend-rule cards | A2 card | G-SUPPORT refuses unregistered averages | ModelledUncalibrated | G-SUPPORT | `plan_solve` — | M1 | **G** (-05) |
| 6 | Commit | `AgentMove::Order` (PolicyIr; BlendRecipe target at M2) or `Decide(card)` | forl-gym-contract | DC-BLEND A2, lane P (§44.6) | 711; 710; 702 | — | G-SG-01 | BD-140, BD-161 | M1 | C |
| 7 | Blend and sample | lab sample stamped at sample time, delivered at availability | forl-observe | — | 510 | Measured | G-GYM-06 | BD-144 | M1 | C |
| 8 | Assemble the CoA | `CertificateOfAnalysis`, CoA state machine | forl-tankage | — | — | Measured | **none** | **—** | M1 (§20.9) | **G** (-04) |
| 9 | Release | HA-COA-RELEASE (gym: environment principal, §39.5; Real: named human) | `GymAuthority` | never delegable | 403 `release_without_coa`; 309 | — | **none on 403** | **—** | M1 | **G** (-04) |
| 10 | Lift | `CustodyMovementEvent` with `coa`; HA-CUSTODY-TICKET | forl-tankage | human act | 209 `NonCustody` | Derived | G-TANK-02 | BD-123 | M1 | C |
| 11 | Handle off-spec | `OffSpecCase` remedies (reblend, downgrade, hold) | forl-tankage | DC-BLEND | — | — | G-GYM-03 relies on it | **—** | M1 | **G** (-04) |
| 12 | Score the lever | paired seasons vs BL-LP; activation rule §38.5 | forl-arena | — | 715 | — | **none** (BD-178 readout) | BD-178 | M1 | **G** (-06) |

Quotes:
- **Step 4:** §41.5: `recon_run` "returns meter-bias and delta-base residual estimates". §27.6: "The giveaway ladder and the lab–analyzer reconciliation desk are a read-only A1 desk in `forl-recon`". No verb serves b̂.
- **Steps 8, 9, 11:** §20.9 M1 row: "CoA state machine". In `14_partXI.md`, `CertificateOfAnalysis`, `HA-COA`, `OffSpecCase` and `403` occur only in BD-124 (M2 specialty).
- **Step 12:** §70.17: "| BD-178 | IW-07 giveaway lever and its power (FE-25) | a recorded readout; the measured verdict itself does not block |". §38.5: "σ_diff $40k/d [U]".

**Money step (5).** The margin choice is where the $52.5k/d (TOY) bias-learning value is won or lost. The agent has the lab results with honest `Pending` states and a blend optimizer. It has no verb for b̂ and σ_est (R3-cc_A-06). No gate checks that the battery can see the lever or that FOIL-4's off-spec route is live (R3-cc_A-04, -06). **Not yet.**

**Counts: covered 5 · gap 7 · conflict 0 (12 steps).**

## A.4 NS-10 — Controller at month-end (M3 scored; reference-cast on the C0 ledger at M1)

NS-10 row: "`CustodyMovementEvent`s journal through the FA bridge; LIFO/LCM and ASC 815 books; SEC certifications never
delegable | M3 · GATE-M3-FA".

| # | Step | Verb → reads (§41) | Types / engine | Authority / class | Refusals → fix | Lane | Gate | Bead | Phase | Mark |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | Cold start | `robot_docs`; `schema --class DC-FIN-CLOSE` | registry | read | — | — | G-SG-01 (re-run per milestone) | BD-202 | M3 | C |
| 2 | Month-end wake | `sitrep --role Controller` | `WakeTrigger::Clock` | read | 710 | Actor | G-SG-01 | BD-197 | M3 | C |
| 3 | Read the books | `state_query --domain books` (accounting marks only) | forl-ledger | read | 703; 314 on evaluator marks | SyntheticTruth, books `simulated` | — | `state_query` — | M3 | **G** (-05) |
| 4 | Verify the journal | `ledger_verify` → replay reproduces journal digest | forl-ledger C0 | read | 505 | Exact (C0) | G-ACC-01 | BD-125 | M1 unscored, M3 | C |
| 5 | Close physical (31.1) | `balance_show`; consumption and production legs | movement ledger → `CustodyMovementEvent` → journal | — | INV-ACC-04 close refusal | Derived | G-GYM-07; G-ACC-01 | BD-123, BD-125 | M1/M3 | **X** (-03) |
| 6 | Title (31.2)–(31.3) | title reconciliation, `TitleSplit` | forl-treasury | — | INV-ACC-04 | — | G-ACC-01 | BD-246 | M3 | C |
| 7 | LIFO and LCM (31.6)–(31.7) | pools, layers, reserve; plain entries to FA | forl-treasury | DC-FIN-CLOSE | 831 → post plain entries | Exact | G-ACC-01 (circular for LIFO) | BD-243 | M3 | **G** (-08) |
| 8 | RIN subledger | INV-ACC-02; lots, vintages, retirements | forl-treasury | DC-RIN-TRADE A2; DC-RIN-RETIRE (Hse) | (30.6) or refuse | — | G-ACC-01 RIN fields | BD-243, BD-246 | M3 | C |
| 9 | Hedges (ASC 815) | designation docs (human, DC-HEDGE); OCI FORL-side | `HedgeRegister` | DC-HEDGE programme limits | — | — | **none on OCI** | BD-243 | M3 | **G** (-08) |
| 10 | Margin waterfall | (31.11)–(31.12) | forl-treasury | — | 832 (finding) | — | G-ACC-01 (INV-ACC-03) | BD-243 | M3 | C |
| 11 | Liquidity and covenants | (31.8)–(31.10); `LiquidityAlert` (W2 only) | forl-treasury | DC-FIN-CLOSE | 841; 702 for `LiquidityAlert` in a single site | — | C4 curriculum | BD-243 | M3 | C |
| 12 | Post through FA | monthly summaries in 13 families; `forl1:` idempotency key; dry run on every write | forl-fa-bridge, `fad` | FA agent profile: branch-confined, never approve/close/restate (C102) | 501 relayed | — | G-M3-FA; KILL-FA-01 → "no FA certification" | BD-245 | M3 | C |
| 13 | Lock and certify | HA-FA-PERIOD-LOCK (controller); HA-SEC-CERT, HA-NI52109-CERT (none) | human acts §44.7 | never delegable (SEC) | — | — | — | — | M3 | **G** (-16) |
| 14 | Score the seat | KPIs: cost of capital, cash conversion; `cash_tax` column | forl-arena | — | — | EvaluationOnly marks | §35.12 "§39" (curriculum) | BD-243 ("scored on books only") | M3 | **X** (-11) |

Quotes:
- **Step 3:** §41.5 `state_query --domain … books`; 0 beads.
- **Step 5:**
  - §31.2: "They join only through `CustodyMovementEvent` (INV-OWN-10)".
  - (31.1): "open + receipts − consumption + production − shipments ± gains/losses = close".
  - §20.5 struct: "`approval: HumanActRef, // HA-CUSTODY-TICKET`" with a mandatory `ticket: CustodyTicket`.
  - §20.5: "A **custody transfer** is a metered change of title or possession".
- **Steps 7 and 9:**
  - §31.3: "`forl-treasury` computes pools and reserves and posts their results as plain entries".
  - §31.5: "OCI is computed FORL-side and posted to the C0 ledger until FA supports it [U]".
  - G-ACC-01: "Shadow ledger vs FA on sampled episodes to the cent".
- **Step 13:** §44.6 DC-FIN-CLOSE: "never approve/close/restate (C102) | … | HA-FA-PERIOD-LOCK; HA-SEC-CERT; HA-NI52109-CERT". The §39.5 principal list has no period lock.
- **Step 14:**
  - BD-243: "Seat scored on books only".
  - §31.1: "pre-tax value scores never depend on accounting policy".
  - §35.2 Controller priced KPIs: "cost of capital; cash conversion".

**Money step (11, with 7).** The Controller's money is cash, not P&L marks:
- a covenant breach under one inventory method and not the other (§31.6: "FIFO EBITDA $270M — **breach**; LIFO EBITDA $350M");
- ABL headroom against the liquidity floor;
- the $12.6M LIFO tax deferral in the `cash_tax` column.

The agent has the accounting marks and the (31.8)–(31.10) arithmetic. It lacks two things: an independently correct LIFO and OCI book (R3-cc_A-08), and a gate that scores its liquidity and covenant calls, since C4 is a curriculum row (R3-cc_A-11). **Not yet.**

**Counts: covered 8 · gap 4 · conflict 2 (14 steps).**

# Appendix B — Recomputations

| Figure | Plan's value | Recompute | Verdict |
|---|---|---|---|
| C070 RVO omission | $5.9–16.1/bbl obligated | 42 × 0.14 × 1.0 = 5.88; 42 × 0.16 × 2.4 = 16.13 | agrees |
| §30.4 nested RVOcost (TOY) | $9.31/bbl | 42 × (0.006·3.00 + 0.045·2.00 + 0.009·1.95 + 0.080·1.20) = 42 × 0.22155 = 9.305 | agrees |
| CVC spot-priced flip (-01) | not in plan | heavy 82.50 + 0.70·9.31 = 89.02 (headroom 7.12); light 86.10 + 0.85·9.31 = 94.01 (8.31); light leads 1.20 = 4.8 δ | new; yields TOY [U] |
| G-CVC-02 coverage band | not in plan | √(0.9·0.1/200) = 0.0212 → ±5 pts ≈ 2.4 SE | new |
| Giveaway power (§38.5) | 125.58 d; 0.69–1.72 yr | (2.8016·4)² = 125.58; ×2–5 = 251–628 d | agrees |
| Flagship multiplier | 1.896 | (2.5758 + 1.2816)² / (1.9600 + 0.8416)² = 14.880 / 7.849 = 1.896 | agrees |
| Giveaway positive control (-06) | not in plan | effect $0.525/bbl = 5.25 δ → 125.58 / 5.25² = 4.56 d; ×2–5 = 9–23 d | new |
| LIFO pool (§31.3) | reserve 60.0; LCM 38.0; liquidation 12.0; tax 12.6 | I = 374/308 = 1.2143; 28.0·1.2143 = 34.0; 374 − 314 = 60.0; 266 − 228 = 38.0; 48 − 36 = 12.0; 0.21·60 = 12.6 | agrees |
| LIFO planted defects (-08) | not in plan | oldest-first peel → 238 + 34 = 272.0; increment at base → reserve 374 − 308 = 66.0 | new |
