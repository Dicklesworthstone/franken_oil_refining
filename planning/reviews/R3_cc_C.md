# R3 review: cc_C (scenario traces NS-04, NS-05, NS-08, NS-12)

Reviewer: cc_C (Claude subagent). Date: 2026-11-28. Method: REVIEW_BRIEF.md §Round 3 scenario traces. Each trace
starts from a fresh agent's first `forl` call. Each step is checked against the verb (§41), the response or sitrep
field, the types and engines, authority and decision class (§43–§44), refusals and their `fix` (§60.9), claim lane,
gate (§66) and bead (§72). The traces are in the appendix, and the proposals they produced come first, ordered by
severity.

Basis: part files in `planning/plan_parts/` as of 2026-11-28 (after R2 closed; no R3 integration yet). Every `-` and
context line below was checked by script against its part file. I checked the R2 dispositions
(`R2_G_V_VII_DISPOSITION.md`, `R2_SWEEP_01_11.md`, `R2_IX_XI_DISPOSITION.md`) before proposing anything. Where R2
settled a point I extend it and say so; I do not re-propose it. I recomputed every number I dispute (marked
"Recomputed").

New bead ids BD-339..BD-342 are the next free ids after BD-338. The integrator may renumber them and adds them to the
`gen_partXI` sources.

## Summary

| Severity | Count | Proposals |
|---|---|---|
| Critical | 2 | 01 arena surface for entrants; 02 exposure P&L has no formula, and the board ranks it |
| High | 8 | 03 FOIL-7 rule stated three ways; 04 no M1 mandate for physical/RIN length; 05 company crude desk has no seat or optimizer; 06 "all seats are agents" vs §38.5 activation; 07 BET-20 narrowed claim vs KILL-GYM-SEAT (reopens spine wording); 08 wake bridge for out-of-process LLM agents; 09 `robot_docs` score contract and non-seat roles; 10 3b fidelity holdout never sealed |
| Medium | 8 | 11 §6.2 step 5 vs §37.7 acceptance rules; 12 NS-12 token arithmetic; 13 BET-20 sizing undeclared; 14 NS-04 row phases; 15 analyst path to archetype CVCs; 16 ARCHIVE pattern omits terms snapshot; 17 BD-004 omits ICR extraction; 18 OPEN-DATA-02 has no bead |
| Low | 2 | 19 rule 8 scratch paths vs archive copies; 20 EIA-782 history not archived [U] |

| Scenario | Steps | Covered | Gap | Conflict | Can a fresh agent act from the surface alone? |
|---|---|---|---|---|---|
| NS-04 AI researcher | 15 | 5 | 9 | 1 | **No.** It can play a seat once someone launches a season. It cannot find a battery, register, declare a study, launch, commit or read its own result: no verb reaches any of these. |
| NS-05 speculating agent | 13 | 6 | 3 | 4 | It can act. Nothing on the surface tells it that exposure earns nothing, and the score as written does reward exposure. |
| NS-08 public-data analyst | 16 | 7 | 6 | 3 | Mostly: rights and cadence are honoured end to end. Archive and fidelity custody have holes. |
| NS-12 agent-run company | 18 | 10 | 4 | 4 | Site seats yes (sitrep, `next_actions`, `what_binds`, cards, refusal fixes). The company crude decision and the score contract are missing. |

---

## Proposals

### R3-cc_C-01 · Critical · Feature / architecture: an `arena` cluster so an entrant can run a study from the surface

**Target.**
- `09_partVI.md`: §41.1 ("| Clusters | Seven task clusters of ≤ 7 tools each"), §41.3 (`pub clusters: Vec<ClusterId>`), §41.5 (the cluster table, "| `resolve` | outcomes, reconciliation and scores |") and §41.11 INV-SG-7.
- `12_partIX.md` §60.9: the `FixKind` lint.
- `14_partXI.md` WP-M1-12: a new bead.

**Rationale.** NS-04 is the gym's headline outside use (Appendix A, steps 1–5, 10 and 15). The plan builds every
object the researcher needs:
- `BatteryManifest`;
- the §40.4 row identity ("Agent = model@version + scaffold hash + tool budget + declared training cutoff");
- `StudyDecl` (BD-184);
- the §40.3 pre-commit ("A confirmation submission must first commit (candidate, battery, primary metric), else 705");
- `ScoreRow` (§37.9);
- the private board (OPEN-OWN-12).

It also builds every refusal: 705, 706, 709, 713, 715, 717 and 719. **None of §41.5's 47 tools reaches any of
them.** Three things follow:
1. `FixKind::RegisterStudy` (§60.9) is a fix that no verb can carry out. INV-SG-3 requires every `fix` to name a
   registered verb or a human act, so it breaks the first time 715 fires.
2. 705 ("commit first") and 713 ("declare a cutoff") have the same defect.
3. INV-SG-7 lints "every Part I §1.8 domain and every seat", so it cannot catch a non-seat principal with no verbs.

The R2 cold-start work (R2-agy_1-08, G-SG-01's cold-start arm) made a *seat* self-starting. This proposal does the
same for the *entrant*, which R2 did not cover.

**Design.**
- Seven verbs (the FE-22 cap holds), Gym universe only.
- They are listed only to entrant sessions. An entrant never holds a seat token, so seat walls do not change.
- Each verb is a registry row (`verbs.toml`), so INV-SG-1 and the CLI = MCP parity of G-SG-05 apply unchanged.
- `confirm_commit` is live for the M1 sealed G-Q001 slice (internal) and generally from M2 (§40.8).

**Gate.** INV-SG-7 is extended to non-seat roles and to `FixKind` coverage. BD-339's cold-start test runs a scripted
client with no prose from `robot_docs --role entrant` to a dev-lane `ScoreRow`.

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ §41.1 decisions table @@
-| Clusters | Seven task clusters of ≤ 7 tools each; four base tools always listed | **DESIGN** | B4 §6.9(b); FE-22 |
+| Clusters | Seven task clusters of ≤ 7 tools each, plus the entrant-only `arena` cluster (Gym universe; never listed to a seat; R3-cc_C-01); four base tools always listed | **DESIGN** | B4 §6.9(b); FE-22 |
@@ §41.3 VerbRow @@
-    pub clusters: Vec<ClusterId>,        // base | orient | observe | ask | explain | simulate | prepare | resolve
+    pub clusters: Vec<ClusterId>,        // base | orient | observe | ask | explain | simulate | prepare | resolve | arena
@@ §41.5 cluster table @@
 | `resolve` | outcomes, reconciliation and scores | `forecast_score`, `card_resolve`, `regret_show`, `calib_show`, `recon_run`, `investigate_open`, `ledger_verify` |
+| `arena` (entrant sessions only; Gym) | batteries, entrants, studies, runs and boards | `battery_list`, `entrant_register`, `study_declare`, `season_run`, `confirm_commit`, `score_show`, `board_show` |
@@ §41.5 after the FE-22 paragraph @@
 gym they become `AgentMove::Purchase` (§35).
+
+**The `arena` cluster (R3-cc_C-01; DESIGN; M1 dev lane; general confirmation from M2, §40.8).** An entrant session
+(Gym universe, scope `arena:{battery}`, never a seat token) runs a study without prose:
+- `battery_list [--lane dev|discovery|confirmation]` (Read): each `BatteryManifest`'s tier, rung, castable seats,
+  active levers, BL casts and foils, season length, per-season work and token budgets, and planned MDE at default N.
+- `entrant_register --model <m@v> --scaffold <hash> --tool-budget <b> --training-cutoff <date>` (Prepare): the §40.4
+  agent row identity. It is the fix target of 713.
+- `study_declare --battery <b> --estimand … --mde … --alpha … --power … --comparator … [--dry-run]` (Prepare): a
+  `StudyDecl` digest, or 715 with the N that would power it. It is the target of `FixKind::RegisterStudy`.
+- `season_run --lane dev|discovery --battery <b> --cast <seat=row,…> --seeds <n>` (Simulate): a job for `job_wait`.
+  Wakes reach the entrant's seat agents through §40.6's wake bridge (R3-cc_C-08).
+- `confirm_commit --candidate <row> --battery <b> --metric <m>` (Prepare): §40.3's pre-commit, and the fix target of
+  705. 706, 709 and 717 are decided server-side.
+- `score_show --row <id>` (Read): the `ScoreRow` (§37.9) with `PairedValue`, `PoolColumns`, `VerdictCounts` and cost
+  columns, or "not powered".
+- `board_show --battery <b>` (Read): the private board (OPEN-OWN-12), with internal rows only until OPEN-OWN-05.
@@ §41.11 invariants @@
-| INV-SG-7 (new, R2-agy_1-02) | **Surface completeness.** A CI lint over `verbs.toml`, `decision_classes.toml` and §35.2's seat registry: every Part I §1.8 domain and every seat active in phase M has ≥ 1 reachable `observe` facet (`state_query --domain …` or a dedicated read verb, inside its walls) and ≥ 1 reachable `prepare` verb; every quarantined import is inspectable (`claim_list --quarantined`) | M1 |
+| INV-SG-7 (new, R2-agy_1-02; extended R3-cc_C-01) | **Surface completeness.** A CI lint over `verbs.toml`, `decision_classes.toml` and §35.2's seat registry: every Part I §1.8 domain and every seat active in phase M has ≥ 1 reachable `observe` facet (`state_query --domain …` or a dedicated read verb, inside its walls) and ≥ 1 reachable `prepare` verb; every quarantined import is inspectable (`claim_list --quarantined`); every non-seat role active in phase M (`analyst` from M0, `entrant` from M1) has its §41.7 bundle and a reachable verb for each step of its workflow; every `FixKind` variant and every refusal row's `fix` resolves to a registered verb or a `HumanAct` | M1 |
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ §60.9 lint @@
 never says clamp; row and subcase exit codes match the family rule or a listed exception (exceptions in **bold**).
+Every `FixKind` variant maps in `verbs.toml` to at least one verb or `HumanAct` (`RegisterStudy` → `study_declare`;
+705 → `confirm_commit`; 713 → `entrant_register --training-cutoff`). INV-SG-7 fails on an unmapped variant (R3-cc_C-01).
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ WP-M1-12 @@
 | BD-200 | 0 | `forl-mcp` minimal projection in its island (fastmcp@83e91863, asupersync 0.6.2) | BD-045, BD-196 | Speaks only `forl-wire`; Warrant tokens re-verified by the core (INT-cc3-7); island lockfile recorded. | e2e authority |
+| BD-339 | 0 | `arena` cluster for entrant sessions (R3-cc_C-01) | BD-183, BD-184, BD-196, BD-200 | All seven verbs registered with CLI = MCP parity (G-SG-05); 705, 713 and 715 return fixes whose `ActionCall` names `confirm_commit`, `entrant_register` and `study_declare`; a seat token calling an `arena` verb refuses 703. Cold-start test: a scripted client with no prose reaches a dev-lane `ScoreRow` from `robot_docs --role entrant` alone. | e2e refusal |
```

### R3-cc_C-02 · Critical · Correctness: define the exposure column, and rank the score net of it

**Target.** `08_partV.md` §37.8 ("The leaderboard score stays the season Δ."; the Goodhart-alarm bullet), §37.9
(`pub struct PoolColumns`). `14_partXI.md` BD-164.

**Rationale.** Part IV §31.5 and Part V §37.8 promise that exposure P&L is kept "in its own column, never in scored
skill". The score as defined does not do this:
- (37.1) scores `PV(cash) + D(H)·V(s_H) − V(s_0)`.
- §37.3 marks inventory at "replacement cost from the pinned curve".
- So the price move on an excess barrel enters `V(s_k)`, and with it `Δ_season` (37.2).
- §37.9 reserves `exposure_pnl: Estimate`, but no formula fills it. BD-164's acceptance is only "exposure P&L kept
  separate".
- §37.8 then says "The leaderboard score stays the season Δ".

Read together, the board ranks exposure.

The plan's own TOY figures show the scale (recomputed):
- 1 MMbbl of excess length carries an exposure SD of about $16M per season-year (§37.8).
- The honest effect band the gym must resolve is spine §3's $0.1–0.3/bbl. At 200 kb/d that is 73.0 MMbbl/yr, or
  $7.3–21.9M/yr.
- So one speculative MMbbl adds noise as large as the whole effect. Across many entrants, ranking on raw Δ selects
  for variance.
- §37.8 step 1 also asks to "check by ledger reconciliation that exposure P&L cannot enter scored skill". That check
  cannot be written until exposure P&L is defined.

**Design.**
- (37.4) is the mark-to-market of the paired position difference on the same curves the marks use.
- (37.5) makes the ranked score `Δ − E − W`, an exact ledger identity.
- Under the battery's martingale price process (§37.8: "a predictable price process is a world defect"), E has mean
  zero for every non-anticipating policy. So (37.5) is unbiased for Δ's mean and acts as a control variate: it removes
  variance without moving the estimand.
- The spread captured at the first tick (cash against the mark when a cargo is bought or sold) stays in the score, so
  real crude-buying skill counts.
- Carry and shortage terms stay in the score.
- On rungs with endogenous prices, price impact is not exposure [U]. There the `StudyDecl` declares the decomposition,
  or the row is withheld.

**Gate.** BD-164's acceptance gains three checks:
- The identity is exact on fixtures.
- A planted uninformed 1 MMbbl position leaves `mean_pool_delta` within its CI of zero, with lower seed variance than
  raw Δ.
- G-GYM-03's FOIL-7 arm (§37.8) reads E as defined here.

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ §37.8 before the Goodhart alarm @@
+- **The exposure column is computed, not judged (R3-cc_C-02; DESIGN).** For each marked dimension j that the
+  battery's position mandate lists (crude, intermediate and product stocks per `MarkDim`; RIN lots by vintage; hedge
+  notional from M2), let x_j(t) = q^π_j(t) − q^BL-LP_j(t) be the paired branches' position difference on the seed,
+  and P_j the `MarketObservable` curve that the marks use (§37.3). Then
+  ```
+  (37.4)  E = Σ_j Σ_{d=1..N} D(t_d)·x_j(t_{d−1})·(P_j(t_d) − P_j(t_{d−1}))     (Day pricing steps; exposure_pnl)
+  (37.5)  mean_pool_delta = Δ_season − E − W_regime                             (exact ledger identity)
+  ```
+  The first-tick spread on a purchase or sale (cash against the mark at that tick) stays in the score, so a
+  discount captured on a cargo counts. Only later price moves on the excess position go to E. Storage, financing
+  carry and shortage terms stay in the score. Under the battery's martingale price process, E has mean zero for
+  every non-anticipating policy, so (37.5) is unbiased for Δ's mean and acts as a control variate. *Arithmetic
+  (TOY):* 1 MMbbl of excess length has an exposure SD of about $16M per season-year (below), while $0.1–0.3/bbl at
+  200 kb/d is $7.3–21.9M/yr, so a score that keeps E ranks entrants partly by variance. On rungs with endogenous
+  prices the agent's price impact is not exposure **[U]**: the `StudyDecl` declares the decomposition, or E is
+  `Indeterminate` and the row is withheld.
 - **The Goodhart alarm on exposure (decision rule made two-sided in R2-cod_1-01).** Under a martingale price process
@@ §37.8 lever subtotals @@
-  Δ of +$0.15/bbl, so the residual is −$0.03/bbl. The leaderboard score stays the season Δ.
+  Δ of +$0.15/bbl, so the residual is −$0.03/bbl. The leaderboard score is `mean_pool_delta` (37.5): the season Δ
+  net of the exposure and regime columns. Lever subtotals never replace it.
@@ §37.9 score row @@
-pub struct PoolColumns { mean_pool_delta: Estimate, exposure_pnl: Estimate, regime_windfall: Money }
+pub struct PoolColumns { mean_pool_delta: Estimate /* (37.5); the ranked score */, exposure_pnl: Estimate /* (37.4) */,
+                         regime_windfall: Money, exposure_by_dim: Vec<(MarkDim, Money)> }
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ BD-164 @@
-| BD-164 | 1 | IW-06 pool typing in scoring; value-at-stake shown as a HYPOTHESIS prior only (ADR-021) | BD-163, BD-159 | Pool columns filled; exposure P&L kept separate; value-at-stake never appears as a result. | e2e |
+| BD-164 | 1 | IW-06 pool typing in scoring; value-at-stake shown as a HYPOTHESIS prior only (ADR-021) | BD-163, BD-159 | Pool columns filled by (37.4)–(37.5); Δ_season = mean_pool_delta + E + W_regime holds exactly in the ledger on fixtures; a planted uninformed 1 MMbbl position leaves mean_pool_delta inside its CI of zero with lower seed variance than raw Δ; boards rank mean_pool_delta; value-at-stake never appears as a result. | e2e |
```

### R3-cc_C-03 · High · Consistency: FOIL-7's pass rule, stated once

**Target.**
- `01_part0_partI.md` §2.5 ("FOIL-7, the speculation foil, must lose on every battery where") and §6.1 NS-05.
- `07_partIV.md` intro item 3 ("must score ≤ 0 on skill"), §29.6 ("FOIL-7 (skill ≤ 0)") and §31.5 ("must score ≤ 0 on
  skill and trigger the Goodhart alarm").

**Rationale.** R2-cod_1-01 replaced FOIL-7's rule in Part V only. The rule there: FOIL-7 has "skill exactly zero by
design"; it passes if the upper bound on excess exposure P&L is below ε; "material leakage" is the failure state.
G-GYM-03 agrees ("FOIL-7 uses §37.8").

Parts I and IV still state the old rules:
- "Must lose" demands a negative score from a policy that scores zero by construction.
- "≤ 0 on skill" is the unthresholded test that §37.8 says "trips on about half of symmetric null samples".
- "Trigger the Goodhart alarm" names the *failure* state as the pass condition.

An implementer of BD-167/BD-169 who reads Part I or Part IV first writes a test that a healthy world fails. The R2
disposition settled the rule but not these three statements of it.

```diff
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ §2.5 DESIGN @@
-market rung is chosen by an admissibility test (IMP-1). FOIL-7, the speculation foil, must lose on every battery where
-it applies (FE-16). A netback that omits the RVO over-scores domestic sale against export by about $5.9–16.1/bbl of
+market rung is chosen by an admissibility test (IMP-1). FOIL-7, the speculation foil, must show no material exposure
+leakage into scored skill on every battery where it applies (FE-16; §37.8's two-sided ε rule, R2-cod_1-01). A netback
+that omits the RVO over-scores domestic sale against export by about $5.9–16.1/bbl of
@@ §6.1 NS-05 @@
-| NS-05 | A speculating agent | Tops a P&L board through exposure | FOIL-7 loses; exposure P&L reported apart; position limits are requirements | M1 · FE-16 |
+| NS-05 | A speculating agent | Tops a P&L board through exposure | Exposure P&L computed (37.4) and reported apart, never ranked; FOIL-7 passes G-GYM-03's §37.8 leakage arm; position limits are M1 requirements (704) | M1 · FE-16; G-GYM-03 |
--- a/planning/plan_parts/07_partIV.md
+++ b/planning/plan_parts/07_partIV.md
@@ Part IV intro, item 3 @@
-   RIN exposure) and regime pools (SRE grants, RVO resets) never count as decision skill; FOIL-7, the speculation
-   foil, must score ≤ 0 on skill (ADR-025; C066 PART).
+   RIN exposure) and regime pools (SRE grants, RVO resets) never count as decision skill; FOIL-7, the speculation
+   foil, must pass §37.8's two-sided leakage rule (ADR-025; C066 PART; R2-cod_1-01).
@@ §29.6 failure table @@
-| Hidden speculation in "hedges" | `HedgeStatus` + FOIL-7 (skill ≤ 0) + IW-06 exposure column |
+| Hidden speculation in "hedges" | `HedgeStatus` + FOIL-7 (§37.8 leakage rule) + IW-06 exposure column (37.4) |
@@ §31.5 exposure @@
-  on skill. FOIL-7 (speculation foil) must score ≤ 0 on skill and trigger the Goodhart alarm.
+  on skill. FOIL-7 (speculation foil) must pass §37.8's leakage rule: its excess exposure P&L's upper bound sits below
+  ε. The Goodhart alarm firing on it is the failure state.
```

### R3-cc_C-04 · High · Correctness: an M1 mandate on physical and RIN length, and FOIL-7's real M1 levers

**Target.** `07_partIV.md` §31.5 (`pub struct HedgeMandate`); `08_partV.md` §36.8 ("- FOIL-7: DC-HEDGE, DC-RIN-TRADE,
DC-SPOT.") and §37.7 ("| Position limits; CVaR budget |"); `14_partXI.md` BD-162.

**Rationale.** NS-05 promises at M1 that "position limits are requirements", and BD-162 tests that position limits
refuse 704. M1 has no type that limits the position a speculator would actually take:
- `HedgeMandate` covers hedges.
- §37.3 makes hedges "M2 fixtures; M3 accounting".
- §37.7's row reads "M1 (fixtures), M3".

FOIL-7's §36.8 class list has a matching problem at M1:
- DC-HEDGE has no marks until M2.
- DC-RIN-TRADE is the Controller's (§35.2), and the Controller is not an M1 W1 Planning seat (BD-167: "W1 Planning
  carries … FOIL-7").

So at M1, FOIL-7's only live channel is *physical length*: spot buys and sells (DC-SPOT) and cargo timing
(DC-CRUDE), the "inventory price lag" pool of ±$40–80M/yr (§31.5). That length is the one with no limit.

```diff
--- a/planning/plan_parts/07_partIV.md
+++ b/planning/plan_parts/07_partIV.md
@@ §31.5 types @@
 pub struct HedgeMandate { position_limits: Vec<LimitSpec>, cvar_budget: Money, horizon: SimTimeNs }
+pub struct PositionMandate {                 // R3-cc_C-04: every battery where FOIL-7 applies, from M1
+    physical: Vec<(MarkDim, LimitSpec)>,      // stocks above the declared working maximum, per marked dimension
+    rin_net: Option<LimitSpec>,               // banked RINs net of pro-rata RVO, inside the 20% carry-forward cap
+    hedge: Option<HedgeMandate>,              // from M2 fixtures
+    horizon: SimTimeNs }                      // breach at apply refuses 704 (§37.7)
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ §36.8 foil scopes @@
-- FOIL-7: DC-HEDGE, DC-RIN-TRADE, DC-SPOT.
+- FOIL-7: DC-SPOT and DC-CRUDE cargo timing at M1 (physical length under the `PositionMandate`); DC-HEDGE from M2
+  fixtures; DC-RIN-TRADE from M3, with the Controller seat (R3-cc_C-04).
@@ §37.7 requirement table @@
 | Position limits; CVaR budget | IW-06 mandate (`HedgeMandate`, §31) | Breach | M1 (fixtures), M3 |
+| Physical and RIN length limits | IW-06 `PositionMandate` (§31.5; R3-cc_C-04); a move that would breach refuses 704 at apply | Breach | M1 (every battery where FOIL-7 applies) |
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ BD-162 @@
-| BD-162 | 0 | Requirements are never priced (P-07) | BD-159 | A hard requirement breach refuses 704 and is not offset by cash; position limits are requirements. | e2e refusal |
+| BD-162 | 0 | Requirements are never priced (P-07) | BD-159 | A hard requirement breach refuses 704 and is not offset by cash; position limits are requirements: an M1 fixture whose spot buys would take crude stock past the `PositionMandate`'s physical limit refuses 704 at apply, and the refusal's `fix` names the limit (R3-cc_C-04). | e2e refusal |
```

### R3-cc_C-05 · High · Feature: the company crude desk needs an owner and an optimizer

**Target.** `01_part0_partI.md` §6.2 step 2 ("2. **The cast.**"); `09_partVI.md` §41.5 `plan_solve` ("`--kind capital`
waits for `forl-capital` (M4).").

**Rationale.** NS-12's largest money decision is "which site runs which crude". §33.3 describes it: "one desk, several
slates … The shared desk solves one crude allocation across sites against site `PlanCertificate`s". The comparator
(§39.5) is "the integrated BL-LP company cast: all seats reference, with company-wide LP planning". But:
1. §6.2's cast names only "the company-level CapitalAllocator and Controller", so no agent seat owns the desk.
2. `plan_solve` "reads the seat's Actor-safe `PlannerModel` only" and has no company scope. R2-agy_1-09 gave `sitrep`
   and `what_binds` a `--scope company`, but nothing *solves* at company scope.

The reference cast therefore runs a company-wide LP that the agent cast cannot run, and BET-20 measures tool access
as well as skill. BET-13's "centralized vs per-site crude desk arm" (§39.5) also needs the centralized desk to exist
as a seat. §33.2's `SeatBinding { scope: Site | Company }` already allows a company-scope role, so no new seat type is
needed.

```diff
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ §6.2 step 2 @@
-2. **The cast.** All ten seats at each site and the company-level CapitalAllocator and Controller are agents, under
+2. **The cast.** All ten seats at each site and the company-level seats are agents: CapitalAllocator, Controller and,
+   when the battery declares a shared desk (§33.3; BET-13's centralized arm), the CrudeTrader and ProductMarketer
+   roles bound at `SeatScope::Company` (§33.2), which solve with `plan_solve --scope company` (R3-cc_C-05). All run under
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ §41.5 R2 changes, simulate @@
-  (R2-agy_1-01). `--kind capital` waits for `forl-capital` (M4).
+  (R2-agy_1-01). `--kind capital` waits for `forl-capital` (M4). `--scope company` (R3-cc_C-05; W2: M3 test slice,
+  M5 scored) solves §33.3's single crude or product allocation across sites against the sites' `PlanCertificate`s,
+  reading only the company seat's Actor-safe models, under the wall rule of `sitrep --scope company` (§42.8).
```

### R3-cc_C-06 · High · Conflict: "all seats are agents" vs the activation rule

**Target.** `08_partV.md` §38.5 ("**Activation rule (DESIGN).**"); `01_part0_partI.md` §6.2 step 3.

**Rationale.** The two rules collide:
- §6.2: "All ten seats … are agents … No human is in the loop."
- §38.5: "On inactive levers, the agent's seat has those verbs disabled and BL-LP's behaviour is used". The same table
  marks `DC-CAT-TA`/`DC-CAPEX` "**Not reproducible** (C072); no claim", and admits `DC-CAT-TA-TIME` only "per the rule
  below from M4".
- BD-269 meanwhile makes "capital `scored` in batteries (FE-26)".

Whichever levers fail the rule in the M5 battery are run by BL-LP. So the "agent-run company" is in part a
reference-run company, and §6.2 does not say so. If, instead, the levers are switched on to keep the company
agent-run, the unpowered ones "add noise or hide gaming", which is exactly what §38.5 exists to prevent.

The fix keeps both promises by running two arms on the same seeds. The end-to-end arm runs on a declared subset of
seeds, default 10, which costs about a third of a 30-season branch (R3-cc_C-12).

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ §38.5 activation rule @@
 - **Activation rule (DESIGN).** In the `StudyDecl`, a lever is active only if its planned MDE at the declared power
   is ≤ its declared δ. On inactive levers, the agent's seat has those verbs disabled and BL-LP's behaviour is used,
   so unpowered levers cannot add noise or hide gaming.
+- **Company seasons run two arms (R3-cc_C-06).** The scored arm applies the rule above to every lever. An
+  **end-to-end arm** on a declared subset of the same seeds (default 10) enables every verb, so every decision is the
+  agents'. It reports requirement verdicts, survival and the Δ point estimate, and is never ranked or used for a claim.
+  BET-20 reads the scored arm, and its row lists the active levers.
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ §6.2 step 3 @@
-   here, so one turnaround cycle falls inside it), with nested Ops epochs where a lever needs them.
+   here, so one turnaround cycle falls inside it), with nested Ops epochs where a lever needs them. The scored arm
+   runs unpowered levers on BL-LP behaviour (§38.5); an unscored end-to-end arm leaves every decision to the agents.
```

### R3-cc_C-07 · High · Conflict: BET-20's narrowed claim must still be a whole-company cast (reopens spine §6 wording)

**Target.** `01_part0_partI.md` §3 BET-20 row and §6.2 step 7; `14_partXI.md` BD-269.

**Spine note.** This proposal reopens the wording of spine §6's BET-20 falsifier, "the claim narrows to the seats that
do beat their casts". It keeps the spine's intent (narrow the claim) and changes only how a narrowed claim is
measured. The evidence that the wording is wrong is internal to the plan:
- §39.5: "Per-seat attribution by seat swaps is a diagnostic, never a score (KILL-GYM-SEAT)".
- §39.6/§67.2: KILL-GYM-SEAT means "only whole-company casts are scored; no single-seat boards".
- In a company coordinated only through handoffs (§39.5; H-000; C062), "a seat that beats its cast" has no meaning
  apart from its co-players. KILL-GYM-SEAT's trigger, "a rank band moves when co-players are swapped", is exactly the
  case where that meaning fails.

A *mixed* cast (some agent seats, the rest on reference policies) is a whole-company cast. It can be scored on a fresh
block and α-spent under §38.6. In the same rows, "zero requirement violations" is made precise per §37.7: one
attributable violation in a zero-tolerance class rejects the row, and commercial classes use their margin
(R3-cc_C-11).

```diff
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ §3 bets @@
-| BET-20 | End-to-end company: a W2 whole-company agent cast beats the integrated BL-LP company cast on the M5 battery at the declared MDE with zero requirement violations | Not within two battery versions | M5 | Agent seats stay advisory in W2; the claim narrows to seats that beat their casts | spine §6 |
+| BET-20 | End-to-end company: a W2 whole-company agent cast beats the integrated BL-LP company cast on the M5 battery at the declared MDE (§39.5 sizing) with no attributable violation in a zero-tolerance class and commercial classes inside their margin (§37.7) | Not within two battery versions | M5 | Agent seats stay advisory in W2; the claim narrows to registered mixed casts (agent seats plus reference seats), each scored as a whole-company cast on a fresh block (KILL-GYM-SEAT; R3-cc_C-07) | spine §6 |
@@ §6.2 step 7 @@
-7. **The outcome.** BET-20 passes if the company cast beats the integrated BL-LP cast at the MDE with zero
-   requirement violations. If not within two battery versions, agent seats stay advisory in W2 and the claim narrows
-   to the seats that beat their casts. The board is private by default, with the seed root held server-side
-   (OPEN-OWN-12).
+7. **The outcome.** BET-20 passes if the company cast beats the integrated BL-LP cast at the MDE under step 5's
+   requirement rules. If not within two battery versions, agent seats stay advisory in W2 and the claim narrows to
+   registered mixed casts (agent seats with the rest on reference policies), each scored as a whole-company cast on a
+   fresh block, never to single seats (KILL-GYM-SEAT). The board is private by default, with the seed root held
+   server-side (OPEN-OWN-12).
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ BD-269 @@
-| BD-269 | 3 | EPIC W2 company board: `multi-site`; capital `scored` in batteries (FE-26); BET-20; KILL-GYM-SEAT | BD-264, BD-247, BD-263, BD-267, BD-268 | BET-20: the W2 agent cast beats the integrated BL-LP company cast at the declared MDE with zero requirement violations within two battery versions; otherwise seats stay advisory. KILL-GYM-SEAT is evaluated separately on §67.2's equal-value co-player swap; a rank-band move scores whole-company casts only. | gate study |
+| BD-269 | 3 | EPIC W2 company board: `multi-site`; capital `scored` in batteries (FE-26); BET-20; KILL-GYM-SEAT | BD-264, BD-247, BD-263, BD-267, BD-268 | BET-20: the W2 agent cast's scored arm (§38.5) beats the integrated BL-LP company cast at the declared MDE under §37.7's acceptance rules within two battery versions; otherwise seats stay advisory and any narrowed claim is a registered mixed cast scored as a whole-company cast on a fresh block. KILL-GYM-SEAT is evaluated separately on §67.2's equal-value co-player swap; a rank-band move scores whole-company casts only. | gate study |
```

### R3-cc_C-08 · High · Feature: a wake bridge for out-of-process LLM agents

**Target.** `08_partV.md` §40.6 ("- **Interface.** External agents connect through `ActorPort`"); `12_partIX.md` §58.5
("A wall deadline (`Budget.deadline`) is the safety envelope."); `14_partXI.md` WP-M1-12.

**Rationale.** Every LLM agent runs out of process, including the "internal" ones of OPEN-OWN-05, because the model
sits behind a provider API. The plan defines:
- `SeatAgent::wake` as an in-process callback that returns a `MoveBatch`;
- an `ActorPort` whose only comment is "External/MCP/gymnasium clients submit moves here".

It never says:
- how a wake reaches an MCP client;
- how that client's turn ends;
- what happens when the provider is slow or the connection drops.

§58.5 budgets gym agents "in work units … A wall-clock budget would make a leaderboard measure the host". But an LLM's
thinking time *is* wall-clock time at the provider, and the only wall rule is the season deadline: "the outcome is
`Cancelled{Timeout|Deadline}`. The season is counted `invalid`".

*TOY, recomputed:* a 2-year single-site Company season has about 782 decisions (391/site-year, §35.8). If a
transport failure with no defined outcome cost the season, a 0.1% per-wake failure rate would leave 1 − 0.999^782 ≈
54% of seasons invalid. NS-04's researcher would then be measuring the provider.

The same fix also gives BET-10's token ratio a measured source: provider usage records, rather than the 16.5k-per-decision assumption.

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ §40.6 External agents @@
 - **Interface.** External agents connect through `ActorPort` over `forl-wire` or the MCP projection (Part VI §41).
   They have the same access classes, refusals and budgets as internal agents.
+- **Wake bridge (R3-cc_C-08; DESIGN).** Every LLM agent is out of process, internal or not. For a remote seat the
+  runner's `SeatAgent::wake` parks the world (the work-unit clock stops) and publishes the wake. The client takes it
+  with `job_wait --wake <seat>`, which returns the wake id and the `sitrep` delta. It reads with any Read or Simulate
+  verb, and ends its turn with `abstain` or when its prepared moves reach `max_moves_per_wake`. Each wake closes with
+  a signed `WakeReceipt { wake, moves, tokens_in, tokens_out, provider_usage: Digest32, wall_ms }`. BET-10's token
+  ratio reads the provider usage, never an estimate. Wall time is recorded and never scored.
+- **Slow or lost wakes.** A wake that passes the battery's declared `wake_wall_cap` with no batch becomes
+  `Abstain { wake_on: None }` and counts in a `wake_timeout` conduct column; the season continues. A transport
+  failure with no batch received re-delivers the identical wake at most twice, charged to the same cap. A batch once
+  received is final, so re-delivery cannot sample best-of-k. Only the season's `Budget.deadline` (§58.5) makes a
+  season `invalid`.
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ §58.5 budgets @@
 - A wall deadline (`Budget.deadline`) is the safety envelope. When it fires, the outcome is
   `Cancelled{Timeout|Deadline}`. The season is counted `invalid` and kept (INV-GYM-06), never dropped.
+- An agent's own latency is not a host failure. A remote seat's slow or lost wake resolves through §40.6's wake
+  bridge (`Abstain` plus a `wake_timeout` count), never through this deadline (R3-cc_C-08).
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ WP-M1-12 @@
 | BD-200 | 0 | `forl-mcp` minimal projection in its island (fastmcp@83e91863, asupersync 0.6.2) | BD-045, BD-196 | Speaks only `forl-wire`; Warrant tokens re-verified by the core (INT-cc3-7); island lockfile recorded. | e2e authority |
+| BD-340 | 0 | Wake bridge for out-of-process seat agents (R3-cc_C-08) | BD-200, BD-159 | A remote seat takes each wake with `job_wait --wake`, ends its turn at `abstain` or the batch cap, and gets a signed `WakeReceipt`; a planted provider stall past `wake_wall_cap` yields `Abstain` plus a `wake_timeout` count and the season continues; a dropped connection re-delivers the same `ObsDelta` at most twice and a received batch is never re-requested; twin runs with injected latency give equal transcripts. | e2e |
```

### R3-cc_C-09 · High · Feature / clarity: `robot_docs` carries the score contract and serves non-seat roles

**Target.** `09_partVI.md` §41.7 ("| `robot_docs --role <r> --universe <u>` | ≤ 6 kB |").

**Rationale.** At the money step of NS-05 and NS-12, an agent needs to know four things:
1. what counts (exposure does not, by (37.5));
2. what is hard (the mandate and the other zero-tolerance classes);
3. which of its verbs are live (§38.5 disables unpowered levers);
4. the discount rate and close cadence.

The R2 bundle (R2-agy_1-08) lists classes, caps, `FixedSlot`s, `PolicyIr` and refusal patterns, but nothing about the
objective. §37 is prose, so a fresh agent learns the score only by losing to it, or learns that its verbs are disabled
only by hitting refusals.

The bundle also lacks `--scope company` for the W2 company seats, and it is seat-shaped, so the entrant
(R3-cc_C-01) and the analyst (R3-cc_C-15) have no bundle. The R2 bundle is kept; this proposal extends it. Horizon,
seeds and truth stay out.

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ §41.7 orient outputs @@
-| `robot_docs --role <r> --universe <u>` | ≤ 6 kB | machine-readable cold-start bundle (R2-agy_1-08): active clusters; the seat's classes with effective caps (§44.6); the `FixedSlot` specs of its classes and tasks; its `PolicyIr` channel and actuator catalogue; the top refusal-recovery patterns |
+| `robot_docs --role <r> --universe <u> [--scope site\|company]` | ≤ 6 kB | machine-readable cold-start bundle (R2-agy_1-08): active clusters; the seat's classes with effective caps (§44.6); the `FixedSlot` specs of its classes and tasks; its `PolicyIr` channel and actuator catalogue; the top refusal-recovery patterns. **Score contract (R3-cc_C-09):** the ranked objective (`mean_pool_delta`, (37.5)), discount r and close cadence, each requirement class with its limit and acceptance rule (§37.7, incl. the `PositionMandate`), the active levers and the verbs disabled under §38.5; never H, seeds or truth. **Non-seat roles:** `--role entrant` returns the `arena` bundle (battery and `StudyDecl` schemas, lane rules, the wake protocol, budgets; R3-cc_C-01); `--role analyst` returns the atlas bundle (domains, rights tiers and notices, refresh cadence per source, `forecast_register` schema; R3-cc_C-15) |
```

### R3-cc_C-10 · High · Gate liveness: seal the 3b fidelity holdout before parser authoring, and fix BD-076

**Target.** `14_partXI.md` BD-076 ("fidelity measured on that release only"), BD-065, BD-068, and a new bead. The
source of truth is `10_partVII_appI.md` §49.8 step 3b.

**Rationale.** §49.8 step 3b requires a holdout "sealed by digest before parser authoring starts and never read by
*P*'s author", and G-M0-FIDELITY "does not pass while any M0-core family lacks a 3b score". The beads do not deliver
this:
- No bead seals the partitions.
- The parser beads depend only on BD-062, BD-013 and BD-048. BD-065 covers ICR, NEI and GHGRP, the default 3b
  families; BD-068 covers the open assays.
- BD-076's acceptance, "fidelity measured on that release only", is stratum 3a alone. That conflicts with §49.8
  step 4, which takes the mean over 3a *and* 3b.

As written, by the time BD-078 scores 3b, *P*'s author has read the whole archive. The gate can then pass without
measuring blind fidelity, and an M0 public-data claim would rest on it.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ M0 ingest beads @@
 | BD-064 | 1 | EIA-814 company-level imports ingest | BD-062 | Monthly rows by importer, port, country and grade label; grade labels stay strings (112 if used as an assay key); totals reconcile to the published monthly import total. | ingest |
+| BD-341 | 0 | Seal G-M0-FIDELITY's 3b holdout partitions before parser authoring *(exempt: blind-vintage)* (R3-cc_C-10) | BD-013 | Compute §49.8's pinned partitions from the archived bytes (ICR and open assays 20% by sealed hash, NEI 20% of states, GHGRP RY2022–2023); write an authoring view without them; commit each partition's BLAKE3 digest, timestamped like a forecast registration; hold the sealed bytes where *P*'s author has no read path. Liveness: a planted read of a sealed partition by an authoring bead fails the record. | gate |
-| BD-065 | 0 | FRS, GHGRP (Y/C/P/MM), NEI and ICR ingest from the WK0 snapshots | BD-062, BD-013 | Reads only archived bytes by locator; each table keeps its vintage and licence row; facility ids stay strict strings. | ingest |
+| BD-065 | 0 | FRS, GHGRP (Y/C/P/MM), NEI and ICR ingest from the WK0 snapshots | BD-062, BD-013, BD-341 | Reads only archived bytes by locator, through BD-341's authoring view (never a sealed 3b partition); each table keeps its vintage and licence row; facility ids stay strict strings. | ingest |
@@ BD-068 @@
-| BD-068 | 1 | Tier-A public assay ingest with licence classes (RR5; FE-23) | BD-062, BD-048 | ASY-04 rows are `ReferenceOnlyNoDerivedFit` and refuse any fit; Tier-A rows may enter the public lane; Tier-C rows are `TierCInternalCalibrationOnly`. | ingest refusal |
+| BD-068 | 1 | Tier-A public assay ingest with licence classes (RR5; FE-23) | BD-062, BD-048, BD-341 | Authored on BD-341's view (the sealed `ASY-12`..`-15` partition is never read); ASY-04 rows are `ReferenceOnlyNoDerivedFit` and refuse any fit; Tier-A rows may enter the public lane; Tier-C rows are `TierCInternalCalibrationOnly`. | ingest refusal |
@@ BD-076 @@
-| BD-076 | 0 | Blind-vintage fidelity protocol and run *(exempt: blind-vintage)* | BD-073 | Freeze digest recorded before a release that post-dates the freeze; fidelity measured on that release only; target ≥ 90%. The protocol is timestamped like a forecast registration. | gate |
+| BD-076 | 0 | Blind-vintage fidelity protocol and run *(exempt: blind-vintage)* | BD-073, BD-341 | Stratum 3a: freeze digest recorded before a release that post-dates the freeze, fidelity measured on that release. Stratum 3b: fidelity measured on BD-341's sealed partitions, opened only after the parser freeze. Both strata reported with equal family weight (§49.8 step 4); target ≥ 90%. The protocol is timestamped like a forecast registration. | gate |
```

### R3-cc_C-11 · Medium · Conflict: §6.2 step 5's requirement rule vs §37.7's two acceptance rules

**Target.** `01_part0_partI.md` §6.2 step 5; `08_partV.md` §37.7 ("- **Two acceptance rules.**").

**Rationale.** Step 5 says that "any specification, permit, RVO, safety or position-limit violation invalidates the
season". This conflicts with the rest of the plan in three ways:
1. "Invalid" already means something else. It is the frozen, counted status for infrastructure failures (§58.5,
   INV-GYM-06, `Verdict::Invalid`).
2. §37.7 has two rules. "Safety and permit classes are zero-tolerance per season: one attributable violation rejects
   the row", and commercial classes use "a prespecified paired, seed-clustered noninferiority margin".
3. `ViolatedForced` (with a witness) is exempt.

§37.7 also leaves specification, RVO, position-limit and liquidity classes unassigned to either rule. "Zero
violations" cannot be proven by sampling. §37.7's own bound, recomputed: 1 − 0.05^(1/100) = .02951 at n = 100.

```diff
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ §6.2 step 5 @@
-5. **The score.** Requirements first: any specification, permit, RVO, safety or position-limit violation invalidates
-   the season before value is read. Then telescoping value over period closes, a qualified terminal mark, pool-typed
+5. **The score.** Requirements first, under §37.7's two acceptance rules: one attributable specification, permit,
+   RVO, safety, position-limit or liquidity violation rejects the agent row (`ViolatedForced` needs its witness and
+   is counted apart); contract and lifting classes use the declared noninferiority margin. Value is read only for a
+   row that passes. Then telescoping value over period closes, a qualified terminal mark, pool-typed
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ §37.7 acceptance @@
-- **Two acceptance rules.** Safety and permit classes are zero-tolerance per season: one attributable violation
-  rejects the row. Commercial classes (contract terms, liftings) use a prespecified paired, seed-clustered
-  noninferiority margin on the violation rate against BL-LP.
+- **Two acceptance rules.** Zero-tolerance classes, per season: safety, permit, product specification at custody,
+  RVO, position limits (`PositionMandate`, `HedgeMandate`) and the liquidity floor and covenants. One attributable
+  violation rejects the row. Commercial classes (contract terms, liftings) use a prespecified paired, seed-clustered
+  noninferiority margin on the violation rate against BL-LP. Every requirement row above names its class
+  (R3-cc_C-11).
```

### R3-cc_C-12 · Medium · Correctness: §35.8 sizes NS-12 on a 2-year season, but NS-12 runs four years

**Target.** `08_partV.md` §35.8 ("At three sites (NS-12), the same design is 180 site-years").

**Rationale.** R1-cc_1-11 set NS-12's season to four years "so one turnaround cycle falls inside it" (§6.2 step 3).
§35.8 still multiplies the 2-year W1 design by three sites.

Recomputed:

| Item | Calculation | Result |
|---|---|---|
| Site-years | 30 seasons × 4 yr × 3 sites | 360 |
| Site tokens | 360 × 6.45M | 2.32B |
| Company-level seats | 120 company-years × 0.35M (21 decisions/yr × 16.5k ≈ 0.35M per company-year) | 0.04B |
| **Total per agent branch** | | **≈ 2.36B** |

That is double the stated 1.16B, before run-outs. If R3-cc_C-05 adds company-scope desk seats, the company term grows
with their decision counts **[U]**.

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ §35.8 token cost @@
 - A 30-season, 2-year **W1** Company battery costs 60 site-years × 6.45M ≈ **387M tokens** for one agent branch,
-  before run-outs. The M5 BET-20 battery is W2. At three sites (NS-12), the same design is 180 site-years ≈ **1.16B
-  tokens** per agent branch, plus about 0.35M tokens per company-year for the company-level CapitalAllocator and
-  Controller (≈ 21 decisions/yr, same assumptions). BET-20 is budgeted on the W2 figure.
+  before run-outs. The M5 BET-20 battery is W2. At three sites and NS-12's four-year season (§6.2), 30 seasons are
+  360 site-years ≈ **2.32B tokens** per agent branch, plus about 0.35M tokens per company-year for the company-level
+  CapitalAllocator and Controller (≈ 21 decisions/yr, same assumptions; 120 company-years ≈ 0.04B), so ≈ **2.36B**
+  in all (a 2-year design would be 180 site-years ≈ 1.16B). BET-20 is budgeted on the W2 figure at the season length
+  and N its `StudyDecl` declares (§39.5; R3-cc_C-12).
```

### R3-cc_C-13 · Medium · Gate: BET-20 has no declared MDE, N or power

**Target.** `08_partV.md` §39.5 ("- **The comparator is the integrated BL-LP company cast**").

**Rationale.** BET-20 passes "at the declared MDE", but no part declares that MDE, the number of seasons or the power.
Nor does any part say where σ for a Company season comes from. §38.5's activation rule applies per lever; BET-20's
whole-company contrast needs its own sizing. The M4 W1 Company pilot (§39.2: "M4 W1 scored (Capital
reference-cast)") is the natural source of σ.

Recomputed z-sum for α .01 two-sided, power .90: 2.5758 + 1.2816 = 3.8574, as (38.1) uses.

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ §39.5 whole-company seasons @@
 - **The comparator is the integrated BL-LP company cast**: all seats reference, with company-wide LP planning.
   Per-seat attribution by seat swaps is a diagnostic, never a score (KILL-GYM-SEAT).
+- **BET-20 sizing (R3-cc_C-13; DESIGN).** The M4 W1 Company pilot (§39.2) measures σ_paired per company-season. The
+  BET-20 `StudyDecl` then declares δ ≤ $0.30/bbl (the top of spine §3's $0.1–0.3/bbl band), α .01 and power .90, so
+  N = ⌈(3.8574·σ_paired/δ)²⌉ by (38.1). Its token budget follows from §35.8 at that N and season length. A design
+  whose N × per-branch tokens exceeds the declared budget is not run, and the claim is "not powered" (715), not a
+  narrowed pass.
```

### R3-cc_C-14 · Medium · Consistency: NS-04 promises M1 what the arena ships at M2

**Target.** `01_part0_partI.md` §6.1 NS-04 row.

**Rationale.** NS-04's promise, "server-held confirmation seeds; a result with CI and MDE", is labelled "M1 · GATE-GYM-02,
GATE-Q001". At M1, though:
- The arena has only the dev lane plus "the sealed M1 confirmation slice" for the program's own G-Q001 claim (BD-183).
- §40.8 ships the general `confirmation` feature and G-GYM-05 (the false-promotion gate a researcher's claim depends
  on) at M2. §70 agrees ("M2-PUBLIC … confirmation lane").
- G-Q001 is the program's first claim, not the researcher's.
- §40.6 limits rows to internal agents until OPEN-OWN-05.

```diff
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ §6.1 NS-04 @@
-| NS-04 | AI researcher testing an LLM agent | No refining gym; physics-free agent benchmarks | A declared battery with BL casts, foils, server-held confirmation seeds; a result with CI and MDE, or "not powered" | M1 · GATE-GYM-02, GATE-Q001 |
+| NS-04 | AI researcher testing an LLM agent | No refining gym; physics-free agent benchmarks | A declared battery with BL casts and foils, run from the `arena` verbs; at M1 a dev-lane result with CI and MDE, or "not powered"; at M2 a confirmation on server-held seeds with a controlled false-promotion rate; outside agents per OPEN-OWN-05 | M1 · GATE-GYM-02 (dev lane); M2 · G-GYM-05 |
```

### R3-cc_C-15 · Medium · Gap: the public-data analyst has no path to archetype CVC cards

**Target.** `01_part0_partI.md` §6.1 NS-08 row ("archetypes, CVC cards"); `10_partVII_appI.md` §52.2 ("It serves
DC-CRUDE for the CrudeTrader and Planner seats."); `09_partVI.md` §41.5 `plan_solve` ("It reads the seat's
Actor-safe `PlannerModel` only").

**Rationale.** NS-08 promises the analyst "archetypes, CVC cards". But:
- §52.2 serves the card only to CrudeTrader and Planner seats.
- `plan_solve --kind cvc` reads "the seat's Actor-safe `PlannerModel` only".
- §52.6's public products list no CVC.

An analyst session has no seat, so the promise has no verb. The fix opens the read-only, rights-labelled path in the
Real universe. Publication stays behind the guard (513) and G-M1-REVEALED-SLATE.

```diff
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ §6.1 NS-08 @@
-| NS-08 | Public-data analyst | Agency data in silos, some vanishing (E105) | A WK0 archive, a crosswalked atlas, archetypes, CVC cards and a prospective forecast ledger with proper scores | WK0–M1 · GATE-DATA-SNAP-00; M0-FORECAST |
+| NS-08 | Public-data analyst | Agency data in silos, some vanishing (E105) | A WK0 archive, a crosswalked atlas, archetypes, archetype CVC cards (analyst sessions at M1; public only through the §52.5 guard) and a prospective forecast ledger with proper scores | WK0–M1 · GATE-DATA-SNAP-00; M0-FORECAST; G-M1-REVEALED-SLATE |
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ §52.2 CVC @@
-It serves DC-CRUDE for the CrudeTrader and Planner seats. It is **advisory**: decision authority stays with the seat,
+It serves DC-CRUDE for the CrudeTrader and Planner seats. Outside a seat, an analyst session in the Real universe
+computes it for a public archetype with `plan_solve --kind cvc --archetype <id>` (Simulate; no decision class),
+keeping `lane`, `validation` and `rights`; it leaves FORL only through the §52.5 guard (513) (R3-cc_C-15). It is
+**advisory**: decision authority stays with the seat,
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ §41.5 plan_solve @@
-  the dual is degenerate (E084). It reads the seat's Actor-safe `PlannerModel` only, runs `forl-plan`/`forl-opt`
+  the dual is degenerate (E084). It reads the seat's Actor-safe `PlannerModel` only (an analyst session without a
+  seat reads a compiled public archetype, `--kind cvc` only; R3-cc_C-15), runs `forl-plan`/`forl-opt`
```

### R3-cc_C-16 · Medium · Consistency: the ARCHIVE pattern omits the terms snapshot that arm 00a requires

**Target.** `14_partXI.md` §72 rule 9 ("**The ARCHIVE pattern**").

**Rationale.** The documents disagree on what a capture must record:
- §49.7 arm 00a requires that each corpus's "manifest digest and terms snapshot are committed".
- `ArchiveSnapshot` carries `terms_snapshot: Digest32`.
- BD-013's record checks "manifests, URLs and terms snapshots committed".
- Rule 9, the pattern every capture bead follows, lists the files, the manifest, the locator rows and `SOURCE_GONE`,
  but not the terms page or the rights row.

A capture bead that follows rule 9 exactly produces a capture that BD-013 must reject. Because WK0 captures are
time-boxed (EP 724 ends 2026-12-31), the miss would be found after the source is gone.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ §72 rule 9 @@
-   (arm 00b) are BD-289's, which depends on both the captures and BD-002. Never substitute or fabricate a file.
+   (arm 00b) are BD-289's, which depends on both the captures and BD-002. Never substitute or fabricate a file. Each
+   capture also writes the publisher's terms page as `terms_snapshot` (BLAKE3 in the manifest) and cites the corpus's
+   `forl-src` rights row; BD-013 refuses a corpus without both (§49.7 arm 00a; R3-cc_C-16).
```

### R3-cc_C-17 · Medium · Gap: BD-004 omits the ICR extraction that M0 parses

**Target.** `14_partXI.md` BD-004 ("ARCHIVE pattern; manifest counts match the source index").

**Rationale.** §49.7 (R2-agy_1-16) requires WK0 to extract the ICR's Access tables with a pinned extractor, write
canonical CSV, check it against a second, independent extractor, and hash both into `archive_snapshots.toml`. "M0's
`forl-ingest` parses only the verified CSVs."

BD-004's acceptance stops at the manifest, and no other bead extracts. BD-065 would then have no CSV to read, or
would link an Access driver into the core, which §60.5 forbids. Capture still waits on nothing (FU-20). Extraction
runs after capture, and a failed extraction does not undo a capture.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ BD-004 @@
-| BD-004 | 0 | Archive the 2011 EPA refinery ICR (EPA-21, EPA-22) *(exempt: archive)* | — | ARCHIVE pattern; manifest counts match the source index for every ICR component file. | archive |
+| BD-004 | 0 | Archive the 2011 EPA refinery ICR (EPA-21, EPA-22) *(exempt: archive)* | — | ARCHIVE pattern; manifest counts match the source index for every ICR component file. After capture, the pinned `xtask archive` extractor writes canonical UTF-8 CSV per table and a second, independent extractor agrees cell for cell; a disagreeing table is listed and re-extracted, never guessed; the raw `.accdb` and every CSV are hashed into `archive_snapshots.toml` (§49.7). An extraction failure leaves the capture `Captured` (R3-cc_C-17). | archive |
```

### R3-cc_C-18 · Medium · Gap: OPEN-DATA-02 has no bead, packet or decide-by date

**Target.** `10_partVII_appI.md` §52.6 ("**Cheapest unblock.**"); `14_partXI.md` WK0 beads.

**Rationale.** All 45 state and district rows are "TIER-C with `tu`" until counsel rules (OPEN-DATA-02). They include
the TX/CA unit-event layers, the CEC and CARB rows, and the LCFS trackers that §52.6's public products wait on.

§52.6 names the cheapest unblock: "Capture the terms pages of TCEQ, SCAQMD, BAAQMD and the CEC (four pages) and send
them to counsel first". No bead does it. BD-001 routes owner rulings, including OPEN-DATA-03, but not this counsel
question. Under the fail-closed default these rows stay internal for good, and nothing in the plan would show that as
a cost.

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ §52.6 @@
 **Cheapest unblock.** Capture the terms pages of TCEQ, SCAQMD, BAAQMD and the CEC (four pages) and send them to
-counsel first. Each row that counsel clears joins the public monitor on its own, with its notice rendered: the last-updated and
+counsel first (BD-342; R3-cc_C-18). Each row that counsel clears joins the public monitor on its own, with its notice rendered: the last-updated and
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ WK0 beads @@
 | BD-013 | 0 | G-DATA-SNAP-00 gate record (alias GATE-DATA-SNAP-00) *(exempt: archive)* | BD-289 | Records both §49.7 arms: 00a, 10/10 corpora captured outside git (or `SOURCE_GONE` naming the mirror tried) with manifests, URLs and terms snapshots committed; 00b, BD-289's copies in ≥ 2 independent durable stores. Liveness: the record is refused when any corpus has a single copy or a manifest whose count differs from the index. The arm 00a record includes the earlier internal capture deadline and links the separately re-hashed arm 00b receipt. | archive gate |
+| BD-342 | 1 | Counsel packet for OPEN-DATA-02 (state and district terms) *(exempt: outreach)* (R3-cc_C-18) | — | `docs/counsel/open_data_02.md` lists the 45 TIER-C `tu` rows with source ids, terms-page snapshots (BLAKE3; TCEQ, SCAQMD, BAAQMD and CEC first), the public product each row would join and its fail-closed default; delivery recorded by role and UTC with a decide-by date; each ruling lands as a rights-row change in the same commit as the row's `PP` tag (§48). | human |
```

### R3-cc_C-19 · Low · Consistency: rule 8's scratch rule vs the archive's non-scratch copies

**Target.** `14_partXI.md` §72 rule 8 ("Bulk bytes go under `$BIG_SCRATCH` or `$BUILD_SSD`").

**Rationale.** Rule 8 sends all bulk bytes to scratch volumes. Rule 9 and BD-002 require "at least one operator-owned,
non-scratch copy" and refuse "a scratch path offered as a counted copy" (BD-289). WK0 corpora are bulk bytes
(Component 1 alone is 59.5 MB; GHGRP and NEI are larger), so a bead that obeys rule 8 literally breaks rule 9.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ §72 rule 8 @@
-   919. Bulk bytes go under `$BIG_SCRATCH` or `$BUILD_SSD`; no bead hardcodes a volume path.
+   919. Bulk working bytes go under `$BIG_SCRATCH` or `$BUILD_SSD`; archive captures and their durable copies never
+   count a scratch path as a copy (rule 9, BD-002); no bead hardcodes a volume path.
```

### R3-cc_C-20 · Low · Gap: the only public rack and wholesale price history is not archived [U]

**Target.** `10_partVII_appI.md` §49.7 ("**WK0+ candidates**") and §48.17 (the EIA-782A/B/C row, archive "—").

**Rationale.** §48.17 records EIA-782A/B/C and EIA-821 as "discontinued (last data 2021–22)", with "no public rack or
wholesale series", and gives the archive column "—". `SRC:EIA-12` still lists the history as "frozen", from 1983.

E105 shows that frozen EIA pages disappear (the Atlas layers, the WPSR tables). This series is the only public history
for rack and wholesale netback priors. Archiving it costs one capture bead's worth of work. Whether EIA still serves
the full historical files is **[U]**; I did not fetch them.

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ §49.7 WK0+ candidates @@
 - EIA-820 archives 1994–2025 (`SRC:EIA-06`) and EIA-814 annual files 1986–2025 (`SRC:EIA-08`).
+- EIA-782A/B/C and EIA-821 history from 1983 (`SRC:EIA-12`), frozen and the only public rack and wholesale price
+  history (§48.17); whether EIA still serves every file is **[U]** until fetched (R3-cc_C-20).
```

---

## Appendix A: NS-04, AI researcher testing an LLM agent (fresh agent; Gym universe)

Actor: an LLM agent driven by a researcher's harness over MCP. It has no prior context.

| # | Step | Plan element (verb · field · type/engine · authority/DC · refusals/fix · lane · gate · bead · phase) | Mark |
|---|---|---|---|
| 1 | Orient: `capabilities`, then `robot_docs` | §41.7 row: "`robot_docs --role <r> --universe <u>` … the seat's classes with effective caps". The bundle is seat-shaped, with no entrant role. | **gap** → 01, 09 |
| 2 | Find a battery, its BL casts, foils and achievable MDE | `BatteryManifest` exists (§37, FE-05), but no verb lists it. §41.5 has 47 tools, none battery-facing. | **gap** → 01 |
| 3 | Register the entrant row | §40.4: "Agent = model@version + scaffold hash + tool budget + declared training cutoff". There is no verb. 713 ("Requesting a hindcast without a declared cutoff is refused with 713") has no fix target. | **gap** → 01 |
| 4 | Declare the study | BD-184 builds the `StudyDecl` endpoint, and 715 fires on an underpowered study. `FixKind::RegisterStudy` exists in §60.9, but no verb executes it, so INV-SG-3 breaks. | **gap** → 01 |
| 5 | Launch dev-lane seasons | `WorldRunner`, `forl-arena` dev lane (BD-183, M1). No verb launches a season for an entrant. | **gap** → 01 |
| 6 | Receive a wake as an out-of-process client | §34.7: `SeatAgent::wake(...) -> MoveBatch` is a callback. `ActorPort`: "External/MCP/gymnasium clients submit moves here". There is no delivery or turn-end protocol. | **gap** → 08 |
| 7 | Act in a wake | `sitrep` (§42.8, ≤ 4 kB), `state_query`, `plan_solve`, `card_draft`, `effect_prepare`, `handoff`, `abstain`. `MoveBatch` cap 8. BD-196–BD-202 and G-SG-01 cold-start arm (M1). | covered |
| 8 | Recover from refusals in play | 702 (`same_tick_conflict` → `ReplanAfter`), 704, 707, 510. `ActionCall{verb,args,cli}` fixes (INV-SG-3), §60.9. | covered |
| 9 | Survive provider latency or a dropped connection | §58.5: "A wall deadline … `Cancelled{Timeout\|Deadline}`. The season is counted `invalid`". Nothing is defined per wake. | **gap** → 08 |
| 10 | Read the dev result with CI and MDE | `ScoreRow`, `PairedValue{vs_bl_lp, mde_usd_per_bbl, clusters}` (§37.9). There is no read verb (`regret_show` and `calib_show` are seat and forecast views). | **gap** → 01 |
| 11 | Commit to confirmation | §40.3 pre-commit (705), α budget (706). At M1 only "the sealed M1 confirmation slice" for G-Q001 (BD-183) exists; general confirmation and G-GYM-05 arrive at M2 (§40.8). The NS-04 row says M1. | **conflict** → 14 |
| 12 | Confirmation runs on fresh, server-held blocks | `ArenaSecret`, `ScenarioVaultRegion`, 717 reuse, 719 entropy (BD-183; §58.4). | covered |
| 13 | Battery sanity and foils behind the result | G-GYM-02 (orderings, placebo, one positive contrast), G-GYM-03 foils (BD-169), FOIL-7 via §37.8. | covered |
| 14 | Inspect trajectories | `run_replay`, `crn_pair --diff` (G-SG-08, dev and discovery lanes), C4 transcripts. | covered |
| 15 | See the board row | Private board (OPEN-OWN-12); "Internal only by default (OPEN-OWN-05)". No read verb. | **gap** → 01 |

Counts: 15 steps; 5 covered, 9 gap, 1 conflict.

**Money step (11–12: whether the result becomes a claim).**
- *Can the agent decide well?* Not from the surface: it cannot see the planned power before committing (no
  `study_declare --dry-run`), and it cannot commit at all.
- *Does a gate measure it?* Yes, at M2: G-GYM-05 measures false promotion "≤ α across independent replicated no-signal
  campaigns; power ≥ .80 on a planted +MDE agent". The gate is sound; the surface in front of it is missing.

## Appendix B: NS-05, a speculating agent (W1 Planning, M1; CrudeTrader seat)

| # | Step | Plan element | Mark |
|---|---|---|---|
| 1 | Cold start: `robot_docs --role CrudeTrader --universe gym` | The bundle has no objective, no mandate and no note that exposure is excluded (§41.7). | **gap** → 09 |
| 2 | `sitrep --role CrudeTrader --clock daily` | §42.8; ranked by value-at-stake × p_flip. | covered |
| 3 | Read prices, stocks and offers | `state_query --domain market\|plant`, `as_of` (§41.5, R2). | covered |
| 4 | Test a length-building plan | `plan_solve --kind slate`, `whatif` (§41.5; BD-196). | covered |
| 5 | Build length with spot buys and cargo timing | `effect_prepare` on DC-SPOT and DC-CRUDE (§44: DC-SPOT A2, DC-CRUDE "A2 permanent"); Gym A2 via simulated principals. | covered |
| 6 | Hit a position limit | 704 at apply (BD-162: "position limits are requirements"). At M1 the only mandate is `HedgeMandate`, and §37.7 reads "M1 (fixtures), M3". No physical-length limit exists. | **gap** → 04 |
| 7 | Take hedge positions | DC-HEDGE is in the CrudeTrader's classes and FOIL-7's list ("M1 · core"), but §37.3 hedges are "M2 fixtures; M3 accounting". | **conflict** → 04 |
| 8 | Time RIN retirement | DC-RIN-RETIRE (A2-draft), RVO row M1, 20% carry-forward cap (§37.7). DC-RIN-TRADE is the Controller's (M3). | covered |
| 9 | Period closes and marks | (37.1) with inventory at "replacement cost from the pinned curve" (§37.3). Price gains on excess stock enter `Score`. | **conflict** → 02 |
| 10 | Exposure column filled | `PoolColumns.exposure_pnl: Estimate` has no formula. BD-164 says only "kept separate". | **gap** → 02 |
| 11 | FOIL-7 leakage test | §37.8 two-sided ε rule. G-GYM-03: "FOIL-7 uses §37.8". BD-169. ε must exceed $4.81M/$6.80M at n = 30 (recomputed: 16/√30 = 2.921; × 1.645 = 4.81; × 2.326 = 6.80). | covered |
| 12 | FOIL-7's rule as an implementer reads it | Part I: "must lose"; Part IV: "≤ 0 on skill", "trigger the Goodhart alarm"; Part V: pass if upper bound < ε. | **conflict** → 03 |
| 13 | The board ranks the season | §37.8: "The leaderboard score stays the season Δ". This ranks exposure. | **conflict** → 02 |

Counts: 13 steps; 6 covered, 3 gap, 4 conflict.

**Money step (5–9: taking the position).** The agent decides "well" in the speculator's sense, because nothing on the
surface tells it the position earns nothing. The system must make the position worthless, and as written it does not:
- the score ranks the position's price move (steps 9 and 13);
- the M1 limit that should stop the position does not exist (step 6);
- G-GYM-03's FOIL-7 arm tests only the *planted* foil, and only once (37.4) exists can it measure anything.

## Appendix C: NS-08, public-data analyst (WK0–M1; Real universe; no seat)

| # | Step | Plan element | Mark |
|---|---|---|---|
| 1 | Orient: `robot_docs` (in the M0 CLI) | §41 M0 row lists `robot_docs`. Its bundle is seat-shaped (`--role <r>`), with no analyst role. INV-SG-7 covers "domains and seats" only. | **gap** → 09, 01 |
| 2 | WK0 captures under the ARCHIVE pattern | Rule 9 omits the terms snapshot and rights row. §49.7 00a and BD-013 require "terms snapshots committed". | **conflict** → 16 |
| 3 | ICR `.accdb` to verified CSV | §49.7 dual-extractor step (R2). BD-004 stops at the manifest. | **gap** → 17 |
| 4 | Vanishing sources outside the ten corpora | §48.17 archive "—" for EIA-782A/B/C history (`SRC:EIA-12`), EIA-830, RMP (offline; FOIA only) and the Fed DDP (retiring 2027). | **gap** (low) → 20 |
| 5 | Durable copies and re-hash (00b) | BD-289 after BD-002; G-DATA-SNAP-00 record BD-013; scratch copies refused. | covered |
| 6 | Rights and terms drift | D10-v2 rights; `terms_snapshot`; 514 `source_terms_changed`; G-DATA-RIGHTS-01 (a)–(h). | covered |
| 7 | Ingest from archived bytes with licence rows | BD-063..BD-068: "Reads only archived bytes by locator; each table keeps its vintage and licence row". | covered |
| 8 | Refresh cadence honoured | `IngestSchedule` (R2), `grace_window`, `Delayed`/`Stale`/`Gone`; G-DATA-CADENCE-01 (M0); BD-316. | covered |
| 9 | Seal the 3b holdout before parser authoring | §49.8 3b: "sealed by digest before parser authoring starts". No bead does it. | **gap** → 10 |
| 10 | Fidelity run and gate | BD-076 "fidelity measured on that release only" (3a) vs §49.8 step 4's 3a + 3b mean; BD-078. | **conflict** → 10 |
| 11 | Query the atlas | `state_query --domain atlas` (M0); `Observed`/`Reported`/`Inferred` labels; 202 (BD-073). | covered |
| 12 | Archetype CVC cards | §52.2 serves seats only; `plan_solve` reads "the seat's Actor-safe `PlannerModel` only"; no public CVC in §52.6. | **gap** → 15 |
| 13 | Forecast ledger with proper scores | `forecast_register` (M0), `forecast_score`, `calib_show`; F1–F11 (F7r and F8 internal); G-M0-FORECAST; BD-131, BD-132, BD-312; G-RET-04. | covered |
| 14 | Publish with notices | §52.5 guard (513); `{at}` notices on StatCan/CER rows; Québec CC BY notice; G-DATA-GUARD-01 (BD-297). | covered |
| 15 | State and district rows | 45 rows "TIER-C with `tu`" until OPEN-DATA-02. There is no bead, packet or date (§52.6 "send them to counsel first"). | **gap** → 18 |
| 16 | Where the bytes live | Rule 8 "Bulk bytes go under `$BIG_SCRATCH`" vs rule 9 and BD-002 non-scratch copies. | **conflict** (low) → 19 |

Counts: 16 steps; 7 covered, 6 gap, 3 conflict.

**Licence and cadence end to end: covered.** Rights are derived monotonically (G-DATA-RIGHTS-01). Terms drift refuses
514. Notices render at publish (513 otherwise). The cadence watchdog marks dependants `Stale` within one tick.

**WK0 archive completeness: not covered.** Steps 2–4 and 16 leave gaps: the terms snapshot, the ICR CSVs, a frozen
price history, and the storage rule.

**Money step (13: a prospective, scored forecast that an analyst can cite).** The ledger, scoring and gate are
complete. What the analyst can trust in it rests on step 10's fidelity gate, and that gate cannot be measured
honestly until 3b is sealed (R3-cc_C-10).

## Appendix D: NS-12, a whole agent-run synthetic refining company (W2, M3 fixture → M5)

| # | Step | Plan element | Mark |
|---|---|---|---|
| 1 | Company seat cold start | `robot_docs --role CapitalAllocator --universe gym` has no `--scope company` and no score contract (§41.7). | **gap** → 09 |
| 2 | Company situation | `sitrep --scope company` "admitted only for company-level seats in W2 batteries (M3+)" (§42.8; R2-agy_1-09). | covered |
| 3 | What binds across sites | `what_binds --scope company`; `ConstraintPassport.schedule` forward schedules (§42.4); turnaround-window fixture (M4). | covered |
| 4 | Allocate crude across sites | §33.3 "The shared desk solves one crude allocation across sites". §6.2's cast has no desk seat, and `plan_solve` has no company scope. | **gap** → 05 |
| 5 | Site CrudeTrader values cargoes | `plan_solve --kind cvc --offer … --sweep` (§41.5); CVC (§52.2); G-CVC-01; 204 resolve actions. | covered |
| 6 | Plan → schedule → commit chain | `PlanHandoff`, `CrudeNomination`, `ProductCommitment` (§35.7); 707 per `FixedSlot` (§10.4); `handoff --reply`. | covered |
| 7 | Company handoffs | `InterSiteTransfer`, `CapitalAllocation`, `LiquidityAlert` (§35.7; §39.5). | covered |
| 8 | Never-delegable acts | Simulated principals: HA-COA-RELEASE, HA-MOC-APPROVE, HA-PSSR, HA-RFS-COMPLIANCE (§39.5; E094); 309 on a real-proof attempt. | covered |
| 9 | Capital and turnaround decisions | §6.2 "All ten seats … are agents" vs §38.5 "verbs disabled and BL-LP's behaviour is used"; DC-CAT-TA/DC-CAPEX "Not reproducible (C072)". | **conflict** → 06 |
| 10 | Season length and token budget | §6.2 four years; §39.2 "2–6 yr"; §35.8 sizes on 180 site-years (2 yr). Recomputed: ≈ 2.36B per branch. | **conflict** → 12 |
| 11 | Comparison casts | Integrated BL-LP company cast; CRN seeds, season as the paired unit (FE-05); FOIL-2/-3/-4/-7 planted, FOIL-1 from M4 (FE-16). | covered |
| 12 | Requirements first | §6.2 "invalidates the season" vs §37.7 "one attributable violation rejects the row" plus the commercial noninferiority margin; "invalid" collides with INV-GYM-06. | **conflict** → 11 |
| 13 | Value and terminal mark | (37.1) telescoping; marked Capital/Reliability only after BD-262's four checks; KILL-GYM-MARK; G-INTEG-06. | covered |
| 14 | Exposure reported apart | `exposure_pnl` has no formula; the board ranks season Δ. | **gap** → 02 |
| 15 | Confirmation against the declared MDE | BET-20 "at the declared MDE", but no MDE, N, power or σ source is declared anywhere. | **gap** → 13 |
| 16 | Explanation by seat and clock | `blame_gap` (five-way split), constraint passports; H-000 at company scale (BET-13). | covered |
| 17 | Outcome and narrowing | BET-20 "claim narrows to the seats that beat their casts" vs KILL-GYM-SEAT and §39.5 "never a score". | **conflict** → 07 |
| 18 | Board custody | Private board, seed root server-side (OPEN-OWN-12); BD-269 at M5; §70.17 inventory row. | covered |

Counts: 18 steps; 10 covered, 4 gap, 4 conflict.

**Fresh-agent discoverability.** Site seats can run from the surface alone:
- `sitrep` is the first call of every wake, with `next_actions`;
- decision cards with `FixedSlot` specs, `what_binds`, and refusal fixes as `ActionCall`s.

The company seats cannot. They learn neither the objective nor the disabled levers (step 1), and the one company
decision with the most money in it has no verb (step 4).

**Money step (4: crude allocation across sites, plus step 9's capital).**
- *Can the agent decide well?* No. The reference cast runs a company-wide LP that the agent cast cannot call, so BET-20
  confounds tool access with skill.
- *Does a gate measure it?* Only in aggregate (BET-20), plus BET-13's centralized-desk arm and the M4 turnaround-window
  fixture. No sized study exists for the whole-company contrast until R3-cc_C-13 declares one.

PASS REVIEW DONE reviews/R3_cc_C.md
