# Round 3, group G-C disposition: Parts 0–I, II and VIII

**Integrator:** Claude subagent. **Files edited:** `planning/plan_parts/01_part0_partI.md`, `02_partII.md` and
`11_partVIII.md`, and no others. **Backups:** `planning/plan_parts/.bak_pre_dref/*.pre_R3`; a diff against each was
taken before editing, and it showed nothing had been applied yet. **Inputs:** `R3_agy_1.md`, `R3_cc_A.md`, `R3_cc_B.md`
and `R3_cc_C.md` (the portions that target these files), the lead rulings in `INTEGRATOR_BRIEF_R3.md`, spine §3/§6/§9,
and `R3_LEAD_CHECKS.md` for context.

**Verification method.** Every claim about another part was grepped in `COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md`
or in the live part file:
- (29.1) lives in §29.3 (§29.1 is the verdict table);
- §30.5/§30.8 phases;
- 403 `release_without_coa`;
- 212, 113, 812, 704 and 715;
- G-SUPPORT (§66.9);
- `oracle-only` (§60.3, §60.4);
- §24.6 holds BET-05's DOE rule;
- `SeatScope::Company` and the shared crude desk (§33.1–§33.3);
- KILL-GYM-SEAT (§33.6, §39.5, §67.2);
- G-INTEG-04/05/06 and the marked-season checks row (§66.6);
- `invalid` = solver/balance/cancellation failures (INV-GYM-06, INV-GYM-09);
- App. J.8's 100 branch-years per core-hour.

G-B's concurrent edits to 08/09/10 (the `arena` cluster, (37.4)–(37.5), the regime-stratified capital row, the §39.5
approver boundary, BET-20 sizing, `--scope company`) were read so that Part I cites what they landed. No code or
gate id was minted (ruling 11). Where a scenario needs a gate G-D has not yet registered, the text names the gate by
function with "(§66; proposal id)".

## Dispositions

| Proposal | Severity | Verdict | Reason | Sections touched |
|---|---|---|---|---|
| R3-agy_1-07 | high | Adapted | §11.7 now says `forl-baselines` implements the uncertainty-proportional rule, parity-checked against dev `fs_voi::heuristic_choice` in `forl-vv`, so `fs-voi` stays dev-only under FD-17 and no unchecked FS L4 API enters the runtime closure. The gate is named "registered in §66 with a producer bead, Part X", not "G-GYM-11": that id is also proposed by R3-cc_A-06 (lead question 2), and only G-D mints | 02 §11.7 |
| R3-agy_1-10 | high | Adopted | BET-05's DOE pointer was §23 (People); verified §24.6 holds the `StudyDecl` freeze | 01 §3 |
| R3-agy_1-14 | high | Adopted (01/02 portion) | §1.8 domain 8 lists DC-CAT-TA-TIME. §12.6 drops "proposed" and names the canonical verb `effect_prepare`. G-B has already applied the 09 portion (doctor `cli_path`, `--policy-catalog`, Reliability row) | 01 §1.8; 02 §12.6 |
| R3-agy_1-15 | high | Adapted | §1.8 domain 13 phases rewritten from the live §30.5/§30.8 rows: CFR-CA fixture-only; LCFS-CA, OR CFP, WA CFS and Cap-and-Invest/CCA at M1 where G-REG-03 requires them, otherwise M2 with BC LCFS and OBPS/TIER; RIN lifecycle and tax credits (45Z, 45Q, 45V) at M3. The proposal's "remaining provincial LCFS" wording was replaced by the programs §30.5 actually lists | 01 §1.8 |
| R3-agy_1-17 | high | Adopted (02 portion) | `InformationOption` gains `feasible_by_deadline: bool` and `mc_se: Option<Money>`, each on its own commented line. §11.7 is the single home; G-B has already pointed §43.3 to it | 02 §11.7 |
| R3-agy_1-19 | medium | Adopted (no edit here) | §56.1 already is the single home of UA-FORL-20..30; the dedupe lands in App. G (G-D) | — |
| R3-agy_1-24 | medium | Adopted (02 portion) | GRD-RET-SUPPORT now names G-SUPPORT (§20.6, §66.9) as its gate on blends; the reverse link goes to §66.9 | 02 §8.5 |
| R3-agy_1-26 | medium | Adopted (01 portion) | ADR-018..028; ADR-028 is a spine ADR (PLAN_SPINE.md ADR-028), so the label "(spine)" stays | 01 §0.3 |
| R3-agy_1-28 | medium | Adopted (02, 11 portions) | 113 is canonical in §60.9; the `oracle-only` feature is landed in §60.3/§60.4 | 02 §8.5; 11 §56 (the "Oracle-only slice" paragraph; the review's "§56.4") |
| R3-agy_1-29 | low | Adopted | Broken code span `seed-v1§` fixed | 01 §1.7 |
| R3-cc_A-01 | critical | Adapted per ruling 1 | §8.6 now composes P\* = ΣY·N + … with N the (29.1) netback, adds a leaf row for the RVO, RINsep and program terms (Gazette editions × the rung's credit-price path; 812 on a missing parameter), and keeps spot as a sensitivity column, with the flip worked on §15.8's TOY card. §2.5 states that the CVC and the Slate LP read (29.1), and that §29.3 is its single home. NS-01, NS-02 and NS-09 promise netbacks | 01 §2.5, §6.1; 02 §8.6 |
| R3-cc_A-02 | high | Adapted (gate to G-D) | NS-01's gate column cites the P\* correctness gate by function (§66; ruling 2) | 01 §6.1 |
| R3-cc_A-03 | high | Adapted per ruling 3 | NS-10: `CustodyMovementEvent`s for custody transfers (with their human act) plus typed internal-movement events at standard cost or transfer price, with no human act, both journal through the FA bridge | 01 §6.1 |
| R3-cc_A-04 | high | Adapted (gate to G-D) | NS-03: a lifting without a complete CoA refuses 403 (verified `release_without_coa`); the CoA gate is named by function. G-TANK-05 is not used (ruling 11) | 01 §6.1 |
| R3-cc_A-06 | high | Adapted (gate to G-D) | NS-03 promises measured σ_diff, a planted-bias positive control and a placebo; the first-powered-lever gate is named by function (ruling 2) | 01 §6.1 |
| R3-cc_A-09 | medium | Adopted | NS-02 and the §1.1 fossil row: the actor-visible split at close, five-way after the season once G-SG-06 passes (§42.6 refuses five-way live with 314) | 01 §1.1, §6.1 |
| R3-cc_A-10 | medium | Adapted | Part II's portion: §8.6 now states that each P\* term is a claim with its entry class and `LaneSet`, and that an archetype card keeps `ArchetypeSimulated` for ever (LN-1, LN-2), with G-M1-REVEALED-SLATE adding a validation claim and never a lane. The struct fix is 03's (follow-up) | 02 §8.6 |
| R3-cc_A-11 | medium | Adopted (01 portion) | NS-10: the Controller sees books and is scored on cash, liquidity and covenants (§31.1, §35.2) | 01 §6.1 |
| R3-cc_A-13 | medium | Adapted | §11.2 (Part II owns 212) gains subcase `assay_missing` with its `SupplyInput{field: assay}` fix. A subcase is not a new number; G-D mirrors it in §60.9. NS-01 cites it | 01 §6.1; 02 §11.2 |
| R3-cc_B-01 | critical | Adapted per ruling 4 | Pool 11 retyped "stratified (regime a declared nuisance)", scored as the paired difference averaged over sealed regime draws. §2.5 states that capital is the one scored regime-dominated pool. The §2.6 lever table splits turnaround interval/scope, the timing shift and capital. A new paragraph shows the power arithmetic: realized path 20.9–92.1 / 39.6–174.6 seasons; 100 draws give a $158.3M MC SE; n ≤ 10 while σ_b ≤ $497M dev or $344M flagship; 15 core-hours per epoch. DC-CAPEX is enabled in Capital seasons at A1 (§1.8 domain 14, NS-11). This matches G-B's §37.8/§38.5 text | 01 §1.8, §2.3, §2.5, §2.6, §6.1, §6.2 |
| R3-cc_B-02 | critical | Adopted per ruling 5 (01 portion) | §6.2 step 2 and NS-06: a gym approver sees only the agent's evidence pack and the public lane, never sealed truth, with modelled latency and error (G-B's §39.5) | 01 §6.1, §6.2 |
| R3-cc_B-03 | high | Adopted per ruling 6 (01 portion) | NS-06: Warrant classes the effect by its content, so a safety-critical deferral never rides DC-WO | 01 §6.1 |
| R3-cc_B-04 | high | Adapted (gates to G-D) | NS-07 cites the turnaround-studio gates by function; the G-TA-01/02 placeholders are not used | 01 §6.1 |
| R3-cc_B-06 | high | Adapted (01 portion) | §1.8 domain 14 and NS-11 cite BD-237 as the home of the RD stress archetype, and NS-11 promises feedstock and credit factors (07 §28.4 follow-up) | 01 §1.8, §6.1 |
| R3-cc_B-07 | high | Adapted | NS-06 now cites FE-21, G-INTEG-04/05/06 and the marked-season checks (§66.6), not GATE-M4-CALIB. NS-07 names one `TurnaroundPlan` (§21.10; candidate in §32.2, §32.5), the DC-CAT-TA-TIME lever and G-INTEG-06 plus the marked-season checks, not GATE-M4-CAP. Placeholder ids are dropped | 01 §6.1 |
| R3-cc_B-09 | medium | Adopted (consistency only) | NS-07 states the single decision object; the dedupe itself is 07's | 01 §6.1 |
| R3-cc_B-13 | medium | Adapted (gate to G-D) | NS-09 lists the (30.6) hard limits as 704 requirements, the verified G-REG-01/02/03 gates, and an RFS hard-limit gate by function | 01 §6.1 |
| R3-cc_C-01 | critical | Adopted per ruling 7 (01 portion) | NS-04 names the entrant-only `arena` cluster (`entrant_register`, `study_declare`, `season_run`, `confirm_commit`, `score_show`) outside the seats' 7-tool caps, as G-B landed it in §41.5 | 01 §6.1 |
| R3-cc_C-02 | critical | Adopted per ruling 8 (01 portion) | §2.5, the §1.1 fossil row, NS-05 and §6.2 step 5: exposure is computed by (37.4), inventory price moves at constant position are exposure, and the board ranks skill | 01 §1.1, §2.5, §6.1, §6.2 |
| R3-cc_C-03 | high | Adopted (01 portion) | FOIL-7 "must lose" replaced by §37.8's two-sided leakage rule, checked against (37.4) | 01 §2.5, §6.1 |
| R3-cc_C-04 | high | Adopted (01 portion) | NS-05: position limits, physical length included from M1, refuse 704. The `PositionMandate` type is 07's | 01 §6.1 |
| R3-cc_C-05 | high | Adopted per ruling 9 | The existing §33.1 role fits: the shared crude desk is the CrudeTrader at `SeatScope::Company`, owns cross-site allocation and solves at company scope (§6.2 step 2; §1.8 domain 15). BET-13's per-site arm is noted | 01 §1.8, §6.2 |
| R3-cc_C-06 | high | Adopted | §6.2 step 3: the scored arm runs unpowered levers on BL-LP behaviour, and an unscored end-to-end arm leaves every decision to the agents. A powered capital contrast is scored as in §2.6, an unpowered one runs on the reference cast (G-B's §38.5) | 01 §6.2 |
| R3-cc_C-07 | high | Adapted | The spine §6 wording "the claim narrows to the seats that do beat their casts" is kept. A narrowed claim is defined as a registered mixed cast (those agent seats, the rest on reference policies) scored as a whole-company cast on a fresh block, never a single-seat board (KILL-GYM-SEAT). This keeps the spine's intent without amending it; lead question 1 | 01 §3, §6.2 |
| R3-cc_C-11 | medium | Adopted | §6.2 step 5 and §1.4 claim 3 follow §37.7's two acceptance rules. A rejected row is a requirement verdict, not `invalid` (reserved by INV-GYM-06/09 for solver, balance and cancellation failures). The class list defers to §37.7, which G-B has already updated | 01 §1.4, §3, §6.2 |
| R3-cc_C-12 | medium | Adopted (cross-reference) | §6.2 step 7 budgets tokens "from §35.8 at NS-12's four-year season"; G-B now states 2.36B | 01 §6.2 |
| R3-cc_C-13 | medium | Adopted (cross-reference) | BET-20 row and step 7: MDE, N and power come from the M4 W1 Company pilot's σ (§39.5); an over-budget design is "not powered" (715) | 01 §3, §6.2 |
| R3-cc_C-14 | medium | Adopted | NS-04: M1 dev lane (GATE-GYM-02); M2 confirmation on server-held seeds (G-GYM-05); outside agents per OPEN-OWN-05 | 01 §6.1 |
| R3-cc_C-15 | medium | Adopted (01 portion) | NS-08: archetype CVC cards computed in an analyst session at M1, public only through the §52.5 guard (513); G-M1-REVEALED-SLATE is added to the gate column | 01 §6.1 |

**Counts:**
- 39 rows: 24 Adopted (one, R3-agy_1-19, needs no edit in G-C files), 15 Adapted, 0 Rejected.
- Scenario-consistency edits that no single proposal asked for:
  - NS-02 sale columns at netbacks;
  - NS-09's netback wording;
  - §1.8 domain 15;
  - the §1.1 fossil exposure row.

Each is logged under its ruling in the table above.

## Scenario consistency (§6.1, §3) against the traces

| Scenario | Trace verdict (reviewer) | Action |
|---|---|---|
| NS-01 | "Not yet": P\* omits the RVO, no P\* gate, no assay-missing code (cc_A) | Promise kept; netbacks, 212 `assay_missing` and the P\* gate cited. Delivery: 03 §15.8, 06 §26.2, 12 §60.9, 13 §66, 14 (follow-ups) |
| NS-02 | "Partly": five-way split unavailable live; spot sale columns (cc_A) | Promise fixed (actor-visible split at close; five-way post-season). Netbacks to 06 §26.2 |
| NS-03 | "Not yet": no CoA/403 bead or gate, no lever gate, no b̂ verb (cc_A) | Promise kept; gates by function; 05/09/13/14 follow-ups |
| NS-04 | 9 gaps: no entrant surface; confirmation is M2 (cc_C) | Promise fixed to M1 dev lane / M2 confirmation; `arena` cluster now in 09 |
| NS-05 | 4 conflicts: no MTM formula, no M1 physical limit, FOIL-7 rule stated three ways (cc_C) | Promise kept; (37.4) landed by G-B; 07 must land the physical limit and FOIL-7 wording |
| NS-06 | wrong gate cited; approver leaks truth; declared class (cc_B) | Gates corrected; ruling 5 and 6 promises added; 13 G-SP-05 arm |
| NS-07 | wrong gate and object; no studio gate (cc_B) | Promise fixed (one `TurnaroundPlan`; timing lever); studio gates to 13/14 |
| NS-08 | 6 gaps: analyst CVC path, archive completeness (cc_C) | CVC path promise narrowed to analyst sessions and the guard; archive gaps are 10/14's (cc_C-16..20, not in G-C files) |
| NS-09 | RFS hard limits untested at M1 (cc_B) | Promise kept; hard limits named; gate to 13/14 |
| NS-10 | "Not yet": internal movements cannot reach books; book-scored Controller (cc_A) | Promise fixed per ruling 3 and cc_A-11; 05/07/14 follow-ups |
| NS-11 | "No": pool typed regime, DC-CAPEX disabled, no RD factors (cc_B) | Promise fixed per ruling 4; RD factors to 07 §28.4 and BD-237 |
| NS-12 | desk had no owner; seats-vs-activation conflict; BET-20 unsized (cc_C) | §6.2 steps 2, 3, 5 and 7 fixed; BET-20 row aligned |

## Recomputations (python3)

| Figure | Computation | Result | Where |
|---|---|---|---|
| Capital PV δ | 50 × Σ_{t=0}^{14} (1/1.08)^t = 50 × 9.2442 | **$462.2M** | §2.6 |
| Capital season SD, i.i.d. | 300 × √Σ γ^{2t} = 300 × √6.3130 | **$753.8M** | §2.6 |
| Capital season SD, AR(1) ρ = .7 | 300 × √(Σ_i Σ_j γ^{i+j} ρ^{\|i−j\|}) | **$1,583.1M** | §2.6 |
| Realized-path n, dev .80/.05 | (2.8016 σ/δ)² | **20.87 / 92.08** seasons; × 15 = 313 / 1,381 season-years | §2.6 |
| Realized-path n, flagship .90/.01 | (3.8574 σ/δ)², ratio 1.8957 | **39.57 / 174.56** seasons (594 / 2,618 season-years) | §2.6 |
| MC SE at K = 100 | 1,583.1/√100 | **$158.3M** (i.i.d.: $75.4M) | §2.6 |
| n at σ_b = 0 | (z·158.3/462.2)² | **0.921** dev, **1.746** flagship | §2.6 |
| σ_b bound for n ≤ 10 | √((462.2·√10/z)² − 158.3²) | **$497.1M** dev, **$344.3M** flagship | §2.6 |
| Pilot epoch cost | 100 × 15 = 1,500 branch-years ÷ 100 per core-hour | **15 core-hours** | §2.6 |
| Spot-priced P\* (TOY) | 82.50 + 0.70 × 9.31; 86.10 + 0.85 × 9.31 | **89.02; 94.01** (unrounded 89.017; 94.0135) | 02 §8.6 |
| Headrooms and flip | 89.017 − 81.90; 94.0135 − 85.70; difference / 0.25 | **7.12; 8.31; 1.20 = 4.79 δ** | 02 §8.6 |
| RVOcost check | 42 × 0.22155 | **9.305** (§30.4's $9.31) | 02 §8.6 |
| Level error | 0.70 × 9.31; ÷ 0.25; 0.70 × 5.9–16.1 | **6.52 (26 δ); 4.13–11.27** | rationale |
| §37.7 sampling bound (cc_C-11) | 1 − 0.05^{1/100} | **0.02951** | rationale |
| NS-12 tokens (cc_C-12) | 360 × 6.45M + 120 × 0.35M | **2.322B + 0.042B = 2.364B** | 08 (G-B), cited |
| BET-20 z-sum (cc_C-13) | 2.5758 + 1.2816 | **3.8574** | 08 (G-B), cited |
| RD economics (cc_B-01) | 50,000 × 42 × 365; × (+0.90, −0.65, +1.60) | **766.5M gal; +$689.85M, −$498.23M, +$1,226.40M** | rationale |

Script: `<session-scratchpad>/r3gc2.py`.
The scratchpad version of `r3gc.py` first used t = 1..15 discounting (δ $428.0M). The ratios and n are unchanged.
The plan uses t = 0..14 to match cc_B and G-B (beginning-of-period weights).

## Cross-part follow-ups

Anchors are quoted from the live files at the time of writing; match by meaning if an owner has since edited. "Apply
as proposed" means the proposal's own diff, unchanged, is the replacement text.

### 03_partIII_a.md (G-A2)

1. **R3-cc_A-01 (ruling 1).**
   - **Anchor:** «The terms are product yields Y at prices P, by-product credits B».
   - **Replace with:** «The terms are product yields Y valued at the (29.1) netback N_{j,c,d} for the channel and
     destination each marginal barrel is sold into (RVO, RINsep and program terms inside N; §29.3 is the single
     home), by-product credits B».
   - **Also:**
     - «at forward product prices from the season's curve» → «at (29.1) netbacks built from the season's forward
       curve and the RFS and program editions in force in the window (§30)»;
     - add the spot audit sub-line to the worked card's «Σ Y·P» row;
     - keep P\* = 82.50 and 86.10 as the netback values. Part II §8.6 now quotes 82.50 + 6.52 = 89.02 and 86.10 + 7.91
       = 94.01 as the spot-priced flip (light sweet by $1.20 = 4.8 δ). If the card's numbers change, tell G-D (Not
       mine: 01–11) so that §8.6 is updated.
2. **R3-cc_A-10.**
   - **Anchor:** «pub evidence: EvidenceClass, // ArchetypeSimulated until G-M1-REVEALED-SLATE passes».
   - **Replace with:** a `claim: ClaimRef` field carrying the floor `EvidenceClass`, the `LaneSet` and the `limiting`
     inputs, plus per-term `ClaimRef`s in `PStarTerms`.
   - The lane stays `ArchetypeSimulated` (LN-1, LN-2), as Part II §8.6 now states. Same for the §15.10 «Archetype-as-fact»
     line. Overlaps R3-agy_1-12.
3. **R3-cc_A-13.**
   - **Anchor:** «| 112 bare_grade_name | 3 | a card or move names a grade without `grade:` |».
   - **Add below it:** «| 212 no_claim_in_domain (subcase `assay_missing`) | 3 | the parcel's grade has no
     `AssayRevision` known at `as_of`; fix `SupplyInput{field: assay}` as `effect_prepare --class DC-LAB` (gym
     `Purchase(Assay)`), or a declared `Transferred{aoa}` analogue |».
   - This matches Part II §11.2.
4. **R3-agy_1-10.**
   - **Anchor (§13.6):** «Its falsifier is gaps ≪ 1% or ≫ 5% at M1».
   - **Replace with:** «Its falsifier (§3, §24.6) is a median absolute monthly yield gap < 0.5 wt% or > 5 wt% at M1,
     with eligible cuts and `gap_free` treatment frozen in `StudyDecl` before the DOE runs».

### 05_partIII_c.md (G-A2)

1. **R3-cc_A-03 (ruling 3).**
   - **Anchor (§20.5):** «pub struct CustodyMovementEvent { // the only join to forl-ledger (INV-OWN-10)».
   - **Change:** add a typed internal-movement event (unit charges, rundowns, tank-to-tank, blend-component draws)
     valued at standard cost or transfer price per §31, with no `CustodyTicket` or human act. Custody transfers keep
     `HA-CUSTODY-TICKET`.
   - Part I NS-10 now promises this.
2. **R3-cc_A-04.**
   - **Anchor (§20.9 M1 row):** «blend-rule cards; CoA state machine; IW-07 giveaway battery and desk».
   - **Replace with:** «CoA state machine and `OffSpecCase` remedies», and cite the CoA gate G-D registers.
3. **R3-cc_A-06.**
   - **Anchor (§20.6):** «ladder is the first published lever.».
   - **Append:** the first-powered-lever gate sentence (σ_diff measured before activation; planted-bias control; b = 0
     placebo; ≈ 4.6 equivalent days at the TOY b), citing the gate id G-D assigns.
4. **R3-cc_B-04.** §21.10 and §21.12 M4 row: the turnaround studio's gates, under the ids G-D assigns. Part I NS-07 now
   cites them by function.
5. **R3-agy_1-26.** Anchor «§8.2; IW-02).» → «§8.2; IW-01).».
6. **R3-agy_1-28.** Apply as proposed for §20.3, §20.5, §21.11, §21.12, §23.4 and §23.10.

### 06_partIII_d.md (G-A2)

1. **R3-cc_A-01 (ruling 1).**
   - **Anchor (§26.2):** «Maximize Σ_k p_k S_k − Σ_c c_c C_c − Σ_u o_u U_u».
   - **Replace with:** the sale columns S_{k,h,d} at N_{k,h,d} from (29.1), so the export/domestic split is a
     decision, with spot value as a sensitivity column. Part I NS-02 now promises netback-priced sale columns.
2. **R3-cc_A-09.**
   - **Anchor (§27.0):** «| Plan–plant gap attribution | **DESIGN** Five-way `blame_gap` once validated on injected
     causes; three-way until then | M1 (3-way), M2 (5-way) |».
   - **Change:** apply as proposed: five-way post-season and `EvaluationOnly` once G-SG-06 passes (BD-307) at M1;
     live seats get stale + unshared + residual.
3. **R3-agy_1-15.** Apply as proposed:
   - anchor «PDLP is therefore a conformance comparator only.» → the FE-17 checked `pdlp` fallback while OPEN-OWN-17
     is open;
   - anchor «**the pin is OPEN** (§27.9)» → ruled `fmine-recon@a99a6eccb5`.

### 07_partIV.md (G-A2)

1. **R3-cc_C-03 (and ruling 8).** Apply as proposed to these anchors:
   - «foil, must score ≤ 0 on skill (ADR-025; C066 PART).» (intro item 3);
   - «FOIL-7 (skill ≤ 0)» (§29.6);
   - «must score ≤ 0 on skill and trigger the Goodhart alarm.» (§31.5).

   Cite (37.4), which G-B has landed. Part I now states the §37.8 leakage rule.
2. **R3-cc_C-04.**
   - **Anchor:** «pub struct HedgeMandate { position_limits: Vec<LimitSpec>, cvar_budget: Money, horizon: SimTimeNs }».
   - **Change:** add the M1 `PositionMandate` (physical length per `MarkDim`, RIN net length, hedge from M2; breach
     refuses 704).
   - Part I NS-05 now promises "physical length included from M1". G-B's §37.8 already speaks of "physical and RIN
     position limits".
3. **Ruling 3 / R3-cc_A-03.**
   - **Anchor (§31.2):** «They join only through».
   - **Change:** add the internal-movement event as the second join, at standard cost or transfer price. Also update
     the §31.11 title-drift check («`CustodyMovementEvent` count = movement count») so that it counts both events.
4. **R3-cc_B-06.** §28.4 factor set: add the lipid-feedstock rows (with an origin attribute for 45Z) and the RD
   product row, as proposed. Part I NS-11 now promises feedstock and credit factors.
5. **R3-cc_B-09.** §32.2 «Turnaround { units: Vec<UnitId>, interval: SimTimeNs, scope: ScopeId }» and §32.5: reference
   the one `TurnaroundPlan` (§21.10). Part I NS-07 now says one decision object.
6. **R3-agy_1-15.** Apply as proposed:
   - §30.1 «`FORL-REF-811`, a case of 510»;
   - §30.2 «This plan keeps 811 as a distinct row»;
   - §30.8 «DC-ENV-REPORT, DC-REG.», and the 811 rows.
7. **R3-agy_1-28.** §32.5 «(proposed; §21.11–§21.12)» → drop "proposed" for DC-CAT-TA-TIME.

### 08_partV.md (G-B)

Most portions are already on disk; these are the items found still open or needing a check.

1. **R3-agy_1-26.** Anchor «`AuditCostColumns` (§37.10» → «(§37.9». Check: the anchor was not found in the live
   file, so it may already be fixed.
2. **R3-cc_B-01 / ruling 4.**
   - **Anchor (§37.8):** «| **Regime** | … the realized regime path after a capital decision | Excluded from skill;
     shown as windfalls |».
   - The text is consistent with Part I §2.3/§2.6 as written; no change requested.
   - The Part I §2.6 numbers (δ $462.2M; σ $753.8M–$1,583.1M; MC SE $158.3M at K = 100) match §38.5's capital
     illustration. Keep them in step.
3. **R3-cc_C-07.**
   - **Anchor (§39.5):** «Per-seat attribution by seat swaps is a diagnostic, never a score (KILL-GYM-SEAT).»
   - **Append:** «A narrowed BET-20 claim is a registered mixed cast (agent seats plus reference seats) scored as a
     whole-company cast on a fresh block (Part I §3, §6.2).»
   - Pending lead question 1.

### 09_partVI.md (G-B)

1. **R3-cc_A-06.**
   - **Anchor (§41.5 `recon_run`):** «meter-bias and delta-base residual estimates».
   - **Change:** add the analyzer–lab bias b̂_k with σ_est and k (IW-07's desk). Not found in the live file, so check
     whether it is already applied.
2. **R3-cc_B-03 (ruling 6).** §44.6: Warrant's classifier assigns the class from effect content, and a mismatch
   refuses. Part I NS-06 now promises this.

### 10_partVII_appI.md (G-B)

- **R3-cc_C-15.** Already applied («Outside a seat, an analyst session in the Real universe»). No further change.

### 12_partIX.md (G-D)

1. **R3-cc_A-13.**
   - **Anchor (§60.9):** «| **212** | **no_claim_in_domain** (no admissible claim exists for the subject at that
     support) | Evidence | 3 | forl-claim | Part II §11.2 |».
   - **Append to the meaning:** «; subcase `assay_missing` (a CVC or card on a grade with no `AssayRevision` known at
     `as_of`; fix `SupplyInput{field: assay}`, §11.2, §15.10)».
2. **R3-agy_1-28 / -24.** Anchor «| **113** | **support_or_additivity_mismatch** | … | D2 GRD-RET-SUPPORT |» → «§8.5
   GRD-RET-SUPPORT» (also R3-agy_1-27).
3. **R3-agy_1-07.** FD-17 stays dev-only («`fs-voi` @FS | `forl-vv` | dev»). Confirm that the `forl-baselines` row in
   §60.3 has no `fs-voi` dependency, since the rule is implemented in FORL and parity-checked in `forl-vv`.

### 13_partX.md (G-D)

Gates named by function in Part I or II, which G-D must register with producer beads:
1. **P\* correctness** (R3-cc_A-02; ruling 2). Suggested by the lead: the CVC's P\* against a brute-force re-solve on
   true parameters, with range coverage.
2. **First powered lever** (R3-cc_A-06; ruling 2).
3. **CoA/403/`OffSpecCase`/gym HA-COA-RELEASE** (R3-cc_A-04; placeholder G-TANK-05).
4. **VOI information-purchase baseline** (R3-agy_1-07, cited in §11.7). **Id collision:** both agy_1-07 and cc_A-06
   propose `G-GYM-11`; assign two ids.
5. **RFS (30.6) hard limits** (R3-cc_B-13; placeholder G-REG-05).
6. **Turnaround studio known answers and realism** (R3-cc_B-04; placeholders G-TA-01/02).

Also:
- **R3-agy_1-24.**
  - **Anchor (§66.9):** «| G-SUPPORT | §20.6 | M1 | I | Refuses unregistered linear averages of intensive properties».
  - **Replace with:** «Enforces GRD-RET-SUPPORT (FORL-REF-113, §8.5) on blends: refuses unregistered linear averages
    …», with fallback «blend refused (113)».
- **R3-cc_B-02.** The G-SP-05 twin-history arm covers environment-run principals (as proposed).

### 14_partXI.md / gen_partXI (G-D)

1. **R3-agy_1-10.**
   - **Anchor:** «| BD-157 | 2 | BET-05: industrial-like planner gaps | BD-147, BD-149 | Monthly yield gaps at nominal fall
     in 1–3 wt%; ≪ 1% or ≫ 5% falsifies.».
   - **Replace with:** the frozen falsifier «median absolute monthly yield gap < 0.5 wt% or > 5 wt% … (§3, §24.6)».
   - Generator source: `beads_b.txt` `bet05`.
2. **R3-agy_1-07.** BD-330 `gate=` key and the §70.17 «M2 shared» row gain the VOI gate id G-D assigns.
3. **R3-cc_C-07.**
   - **Anchor:** BD-269 «otherwise seats stay advisory».
   - **Append:** «; a narrowed claim is a registered mixed cast scored as a whole-company cast on a fresh block».
   - Replace «with zero requirement violations» by «under §37.7's acceptance rules».
4. **Ruling 4 / R3-cc_B-01.** Add the capital σ pilot bead (BD-new-01 in the proposal): it measures σ_b and the MC SE
   on ≥ 20 seeded decision states at K = 100. Part I §2.6 cites "the M4 Capital pilot".
5. **R3-cc_B-06.** BD-237 acceptance defines the M2′ RD stress archetype (as proposed). Part I §1.8 domain 14 and
   NS-11 cite BD-237.
6. **R3-cc_A-13.** BD-105 adds the 212 `assay_missing` refusal (as proposed).
7. **R3-cc_A-01.** BD-138 acceptance adds the (29.1) netback as the only product price `forl-plan` and the CVC read, and
   pulls C070's fixture to M1 (as proposed).
8. **R3-cc_A-11.** BD-243 «Seat scored on books only» → «sees books, scored on truth cash and marks (§31.1, §35.2)».
   §70.8 likewise.
9. **R3-cc_A-03 / -04 / -06, R3-cc_B-04, R3-cc_B-13.** Producer beads for the gates in the 13_partX.md list.

### 15_appendices.md (G-D)

- **R3-agy_1-26.** Anchor «the lead ADRs (ADR-018..026)» → «(ADR-018..028)», matching Part I §0.3.

**Follow-up counts by target file:**

| File | Count |
|---|---|
| 03 | 4 |
| 05 | 6 |
| 06 | 3 |
| 07 | 7 |
| 08 | 3 |
| 09 | 2 |
| 10 | 1 (already applied) |
| 12 | 3 |
| 13 | 8 |
| 14/gen | 9 |
| 15 | 1 |
| **Total** | **47** |

## Lead questions

1. **Spine §6, BET-20 wording (R3-cc_C-07).** Part I keeps the spine's "the claim narrows to the seats that do beat
   their casts". It defines that narrowed claim as a registered mixed cast scored as a whole-company cast on a fresh
   block, which is never a single-seat board. Should the spine sentence itself be amended to say so, or is the Part
   I gloss sufficient?
2. **G-GYM-11 collision.** R3-agy_1-07 (the VOI baseline gate) and R3-cc_A-06 (the first-powered-lever gate) both mint
   `G-GYM-11`. G-D should assign two ids. Parts I and II name both gates by function until then.
3. **"Regime pools never count as skill."** Ruling 4 makes the capital regime a stratified nuisance that is
   integrated out, so the decision is skill and the realized draw is not. Part I §2.3/§2.5 now say this explicitly.
   G-B kept §37.8's "Regime … Excluded from skill" row for the realized path and added a "Regime-stratified decision"
   row. Confirm that this two-row reading is the intended one.
4. **§15.8 worked-card numbers.** Part II §8.6 quotes §15.8's P\* = 82.50/86.10 as the netback values and derives the
   spot flip from them. If G-A2's recompute under ruling 1 changes those values, §8.6 needs a matching edit in a
   later pass. G-D cannot edit 02.

## Assemble check

```text
01_part0_partI.md: 813 lines, 1 notes block(s)
02_partII.md: 1188 lines, 1 notes block(s)
03_partIII_a.md: 1287 lines, 1 notes block(s)
04_partIII_b.md: 1163 lines, 1 notes block(s)
05_partIII_c.md: 1275 lines, 1 notes block(s)
06_partIII_d.md: 1225 lines, 1 notes block(s)
07_partIV.md: 1495 lines, 1 notes block(s)
08_partV.md: 1841 lines, 1 notes block(s)
09_partVI.md: 1632 lines, 1 notes block(s)
10_partVII_appI.md: 2089 lines, 1 notes block(s)
11_partVIII.md: 675 lines, 1 notes block(s)
12_partIX.md: 1448 lines, 1 notes block(s)
13_partX.md: 1154 lines, 1 notes block(s)
14_partXI.md: 1578 lines, 1 notes block(s)
15_appendices.md: 1246 lines, 1 notes block(s)
appendix I: moved (374 lines) before Appendix J
renames: Docket→Gazette on 0 lines (10 lines kept for review); RightsSet→RightsLabel ×0
sections found 72; missing []; duplicates []; out-of-order []
appendices ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L']; missing []
parts ['# PART 0', '# PART I', '# PART II', '# PART III', '# PART IV', '# PART V', '# PART VI', '# PART VII', '# PART VIII', '# PART IX', '# PART X', '# PART XI']
total lines 20123, bytes 1973216
```

The headings of 01, 02 and 11 are identical to their `.pre_R3` backups. No FACT/DESIGN/HYPOTHESIS/TARGET/OPEN/TOY/[U]
label count fell.

## Agreement

**Wholeheartedly agree:**
- R3-cc_A-01 / ruling 1: a spot-priced P\* flips the plan's own worked card.
- R3-cc_B-01 / ruling 4: realized-path capital scoring is unpowerable by construction, and integrating over sealed
  regime draws is the right estimator.
- R3-cc_C-02 / ruling 8.
- R3-cc_C-03.
- R3-cc_C-11: "invalidates" collided with `invalid`.
- R3-cc_C-14.
- R3-cc_A-09.
- R3-cc_B-07.
- R3-cc_A-03 / ruling 3.
- R3-cc_B-02 / ruling 5: a truth-reading approver is an unpriced inspection oracle.
- R3-agy_1-10, -14, -17, -24, -26, -28 and -29.
- R3-cc_C-05 / ruling 9: §33.1 already had the role.
- R3-cc_C-06.
- R3-cc_C-13.

**Somewhat agree:**
- **R3-agy_1-07.** The design is right, but the gate id is not mine to mint, and it collides with cc_A-06's.
- **R3-agy_1-15.** Right in substance. The proposed phase text paraphrased §30.5 loosely, so I rewrote it from the
  live rows.
- **R3-cc_A-02, -04 and -06, R3-cc_B-04 and -13.** The gaps are real. The placeholder ids cannot be used outside
  G-D, so Part I cites the gates by function.
- **R3-cc_A-10 and -13.** The Part II portions are right. The struct change and the registry change belong to
  others.
- **R3-cc_C-04.** The M1 physical-length limit is needed. The type is 07's to define.
- **R3-cc_C-07.** The measurement fix is right. I would not amend the spine without the lead, so it is applied as a
  gloss.
- **R3-cc_C-15.** Right. I narrowed the promise to analyst sessions.
- **R3-cc_B-06.** Right. Part I cites BD-237 and the factors; the substance lands in 07 and 14.

**Disagree:** none. No proposal touching these files was rejected.
