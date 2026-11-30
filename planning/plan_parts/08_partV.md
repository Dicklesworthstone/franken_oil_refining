# PART V — THE GYM (Shakedown)

Shakedown is the gym. Agents, reference policies and humans occupy seats in the Shadow Refinery and are scored by
paired, sealed, closed-loop evaluation. Its crates are R1's (§1.2):

- `forl-gym-contract` (K, M1, 5–8 kLOC): `WorldRunner`/`ActorPort`, `BatteryManifest` … `StudyDecl`,
  `StandingOrder(PolicyIr)`;
- `forl-scenario` (E, M1): families NF, ST, MS, HC, FOIL; importance weights; the seed tree on `DesignId`;
- `forl-gym` (E, M1): the season runner, seats, wake policy, CRN pairing, `AuthorityUniverse::Gym`;
- `forl-marks` (E, M1): `ClosingMarks`, `MarkMethod`, the IW-27 horizon law;
- `forl-baselines` (E, M1): the BL-* casts and FOIL-1..7;
- `forl-arena` (V): the dev lane at M1 and the `confirmation` feature at M2;
- `forl-gymnasium` (U, annex, M3+).

Truth comes from `forl-world`/`forl-truth` (Part III), prices from Contango (§28), books from Treasury (§31) and
authority from Warrant (§44). ADR-020 makes lane G first-class: every seat and every tier can be run end to end by
agents. Nothing in this Part is evidence about a real plant. Gym rank is `lane=synthetic` and is never marketed as
plant performance (C082, VER). The gym answers Q-gym, not Q-real (C112, VER).

**The Part in six rules** (each is DESIGN unless labelled otherwise):

1. The **season** is the scored, paired atom, clustered by seed. Period closes are telescoping audit records
   (FE-05).
2. Every value score is a **paired difference against BL-LP** on identical exogenous streams. The estimator is
   chosen by measured variance under one declared estimand (DR-X3-2).
3. **Requirements decide acceptance and are never priced.** A verdict never reads a reward (INV-GYM-01, INV-GYM-05).
4. **Marks are admitted one state dimension at a time.** At M1 only market-observable state is marked (DR-20).
   Reliability and Capital marks need four checks (FE-21).
5. **Owner value is the score; exposure is attribution (FE-34).** Each battery declares its primary utility. For
   company and capital tasks it is `OwnerValue`: expected discounted after-tax distributable cash to the parent under
   the declared mandate and risk constraints. Narrow operations tasks declare their exact operating-cash subset.
   Exposure P&L, realized regime windfalls, forecast, storage and timing, operations, financing and tax are
   attribution columns and are never subtracted from the score. The exposure-netted score survives only as the named
   secondary task `MarketNeutralSkill` (§37.8; EDR GA-07, CD-04; IW-06 and C066 keep their attribution role).
6. **Confirmation uses fresh, disjoint, server-held blocks**, with a pre-commit and an α budget. The private board
   comes first (OPEN-OWN-12).

---

## 34. The paired season as the atom; nesting

### 34.1 Verdict

| Item | Decision | Label | Basis |
|---|---|---|---|
| Scored and paired atom | The **season**, clustered by seed; one season = one cluster = one paired observation per contrast | **DESIGN** | FE-05; DR-21; DR-X3-3..6 |
| Period close | A telescoping audit record (cash, mark, receipt), never a unit of inference | **DESIGN** | FE-05, FE-27; R1 §4.10 superseded |
| Nesting | Battery → Season → Period close → Epoch (wake) → Step (`SimTimeNs`) | **DESIGN** | B2 §6.1; ADR-024 |
| Static drills | Conformance tier only; `contamination-exposed`; never leaderboard-eligible; sealed generated drills added | **DESIGN** | DR-X3-19; E086 |
| Pairing | CRN on the `WorldIndex` axes; the gain is **contrast-specific** | **TOY** evidence | B2 T1; DR-X3-1; BET-03 |
| Identity | `DesignId` = H(pre-execution manifest without seed commitments); `BatteryId` = H(`DesignId` ‖ commitments) | **DESIGN** | FE-05; DR-I-K2, DR-I-K3 |
| Execution split | Trusted in-process `WorldRunner`; untrusted `ActorPort` over RPC | **DESIGN** | DR-I-A1; ADR-010; INV-OWN-03 |
| Determinism | Same target: bitwise-identical score row, invariant to worker count and batching | **DESIGN** | INV-GYM-10 (amended); INT-cc3-5; FE-08 |

### 34.2 How a refiner recognises it

- **FACT [U on uniformity across sites].** A refinery plans in monthly cycles. An LP sets the slate and unit rates,
  operations execute, a month-end close counts inventory and books, and the plan is compared with the actuals
  (B2 seat table; RR6 §6.3 item 4). The gym's season is that cycle, repeated over the horizon on which its
  consequences mature.
- **FACT.** Major FCC and CDU turnarounds come every 4–6 years and last 30–60 days. Hydrotreater catalyst runs
  2–5 years (RR6 §7.5). Decisions about degradation mature over those intervals, so short episodes under-penalise
  them (C017, PART).
- **FACT (C073, VER, on [U]-heavy inputs).** Capturable value at pool midpoints splits about 25% hourly–daily, 40%
  monthly and 35% multi-year. A gym on one clock misses most of it. Season kinds therefore run on several clocks
  (§39).
- **FACT.** BOPTEST's lesson is to freeze emulator versions and compute KPIs inside the framework, so scores stay
  comparable over time (RR6 §6.3). Battery identity (INV-GYM-07) is that lesson.
- **FACT (C123, VER).** In a convenience sample of 17 refinery AI or twin programs (2019–2026), none has
  independently verified outcomes. Published outcomes cannot rank AI approaches. Paired synthetic seasons are the
  substitute, not a proof.

### 34.3 The nesting

```
Battery       BatteryId = H(DesignId ‖ seed/truth/baseline commitments)   frozen manifest; one StudyDecl per claim
 └ Season     SeasonId  <battery>/<W1|W2|W3>.<Kind>.<k>                   the scored, paired atom; one seed cluster
    │         branches: agent + cached casts (BL-*) + active foils, all on identical exogenous stream keys
    └ Period close  PeriodId <season>/P<nnn>                              audit record: PV(cash_k), D(t_k)V(s_k), receipt
       └ Epoch      EpochId  <period>/E<nnnn>                             the span between two wakes of any seat
          └ Step    SimTimeNs (i64 ns since world epoch)                  one kernel advance; `Tick` is a retired alias
```

- **Battery.** A frozen manifest: tier, rung map, season kind, families, lanes, seats, casts, foils, requirement
  classes, the KPI price list, the mark policy, the emulator pin, the `StudyDecl`, and the reserved IW-06/IW-27
  fields (DR-26). Changing any of these makes a new battery (INV-GYM-07). Mutation after the first run is refused
  with 709.
- **Season.** One draw of the world (one seed cluster), run once per branch. The season Δ against BL-LP is the
  datum that statistics consume (§38).
- **Period close.** At each declared close the runner books the discounted cash since the last close and the
  telescoped mark change (§37.2). It writes a receipt into the episode log. Closes make the score auditable at any
  cadence and do not change it.
- **Epoch.** The interval between two wakes of any seat. Wakes at `SimTimeNs` t run in Class 8 against the same
  Class 0–7 state, and the returned move batches apply in Class 9 `ApplyMove`, taking effect for the step starting
  at t, or at t + L when the battery declares a `DecisionServiceModel` with keyed latency L (§35.5; EDR GA-20). The single home of the ordering and conflict rule is **§25.4** (lead ruling on OPEN-CLK-01, R1): canonical
  `(Role, SeatId, MoveId)` order from `registries/priority.toml` (safety roles first); the first claim on a tank,
  unit or budget wins; the loser is refused with `FORL-REF-702` subcase `same_tick_conflict` (exit 6,
  `fix = ReplanAfter { winner, at }`) naming the winning `MoveId`; the order's digest is in the `StudyDecl`. Inside one seat's batch (§34.7), `MoveId` follows the batch
  index, so a seat's own moves apply in the order it returned them (R2). Standing orders run inside epochs.
- **Step.** One kernel advance in `SimTimeNs` (ADR-024). Same-tick events resolve by (timestamp, priority, stable
  id) (RR6 §6.3 item 1). Part III proposes the priority classes (OPEN-CLK-01, §25.4; G-CLK-ORDER, §25.9).

**Drills (DESIGN, DR-X3-19).** Static instances are a conformance tier below the battery:

- the MO-book refinery LP (profit 860,275.86);
- Haverly pooling (optima 400/600/750);
- Lee et al. 1996 crude scheduling (E086).

They test that a seat can drive the verbs and the optimizers. They are published, so they are flagged
`contamination-exposed` and are never leaderboard-eligible. Sealed generated drills add perturbed instances drawn
from sealed seeds with certified optima. They carry the gym arm of the competence gate G-SG-01 (alias G-GYM-09;
FE-03): ≥ 36 of 40 gym tasks, the surface arm's design (p_good 0.95, p_bad 0.80), so P(pass) is 0.952 at 95%
competence, 0.629 at 90% and 0.076 at 80% (lead ruling at EDR close; §38.9).

### 34.4 Why the season and not the period

R1 §4.10 calls `PeriodId` "the scored and paired atom". FE-05 overrules it on four findings, all **TOY**:

1. **Win rate per period hides the sign (DR-X3-3).** In B2 T2 the deferral foil wins 92.4% of marked quarters, yet
   its marked mean is −1.2 (unrounded −1.238, SE 0.630). Its 40-year truth is −257 (paired SD 113). Any per-period
   rule ("rank below BL-LP in ≥ 95% of periods") passes or fails on noise, not on value.
2. **The mark drops state the period boundary cuts (DR-X3-4).** A unit 120 days into an outage and a fresh unit of
   equal age mark identically in T2's one-age mark. The missing value is
   365(1 − e^{−0.08·120/365})/0.08 = **$118.44M**. Full-state reconstruction gives −8.32 (TOY).
3. **Period scores depend on cadence (DR-X3-6).** Under B2's convention, a mark that jumps 0 → 100 at t = 0+
   (r = 0.08, T = 1 yr) scores 92.31/98.02/99.34/99.98 at 1/4/12/365 closes. Origin telescoping scores 92.31 at
   every count (§37.2).
4. **Periods are not independent.** Twelve monthly closes of one season share one seed, one state trajectory and
   one set of shocks. A 41-season battery with 60 monthly closes each has 2,460 closes but **41 clusters**. Treating
   closes as observations inflates n by about 60× and shrinks the CI by √60. `StudyDecl` therefore fixes
   cluster = seed, and a study whose unit is not the season is refused with 715.

The continuation fixture (DR-X3-5) shows what a season-end mark can and cannot do (worked in §37.4).

### 34.5 Keys, streams and the world index

```rust
// forl-gym-contract (K, M1). Names follow R1 §4.10; amendments per FE-05.
pub struct DesignId(Digest32);  // BLAKE3 of the pre-execution manifest WITHOUT seed commitments (FE-05)
pub struct BatteryId(Digest32); // H(DesignId ‖ seed-block commitments ‖ truth commitment ‖ baseline-results commitment)
pub struct SeasonId(String);    // <battery>/<W1|W2|W3>.<Ops|Planning|Reliability|Capital|Company>.<k>  (Company: §39)

// `WorldIndex`, `AxisId` and `AxisKey` are defined once, in §25.7 (forl-types, S0): eight Calendar axes (one alias,
// "carrier" = logistics), equipment on `Life { equipment, mode, renewal }` (any BET-GYM-01b hazard-purpose dimension
// extends §25.7's `AxisKey::Life` rather than adding a second index type), instruments on `Sample { tag, k }`.
// Shakedown adds only the stream key over them:
pub struct StreamKey { index: WorldIndex /* §25.7; carries DesignId and AxisKey */, block: SeedBlockId,
                       season: u32 }   // Philox keyed stream; replayable bitwise
```

- **Streams are keyed on `DesignId`, not `BatteryId`** (DR-I-K2, DR-X3-9). This avoids circularity (the commitments
  hash the seeds) and lets fresh confirmation blocks reuse one stream schema. R1 §4.10 includes the seed-tree root
  commitment in `DesignId`. FE-05 removes it.
- **Exogenous axes** are identical in every branch whatever the agent does. This is where pairing comes from
  (GB-B2-1). **Endogenous streams** (failures, meter and lab noise) are keyed by equipment life and sample index.
  They couple partially: T2 gives 1.3–1.6× (TOY). BET-GYM-01b tests one shared cumulative-hazard field per
  equipment (target ≥ 4×, M2).
- **Endogenous prices are recomputed per branch** (DR-I-R5). In MX2 and MX3s the exogenous shock is common and the
  cleared price is the branch's own (§28.3).

**Required tests (FE-05):**

- **Same-tick precedence.** Two events at one `SimTimeNs` resolve identically under permuted insertion order, and
  concurrent multi-seat Class-8 wakes apply Class-9 `AgentMove`s in canonical `(Role, SeatId, MoveId)` order
  independent of wall-clock arrival (§25.4); a contested claim is refused 702 `same_tick_conflict` naming the winner,
  and a declared alternative role order reproduces deterministically.
- **Axis separation.** Perturbing one axis's seed changes only that axis's draws. A weather draw that consumes a
  market counter fails.
- **Required vintage.** Every sourced observation carries a `QuadTemporalStamp` with a vintage (E024, E115). An
  observation without one is refused at load with FORL-REF-506, exit 5 (§25.7).
- **Identity order.** One test computes, in this order only: `block_key` → seeds → seed-block commitment → cached
  casts → `baseline_results_commitment` → `BatteryId`. `BatteryId` is not importable in `forl-arena`'s key module,
  so a derivation that reads it fails to compile.

### 34.6 What pairing buys, contrast by contrast

| Contrast (class) | Paired vs unpaired variance ratio | Source | Label |
|---|---|---|---|
| `lp_truthmodel − lp_scripted` (price-driven planning) | **777×** (41 vs 31,578 episodes; paired SD 1.64 vs 45.71 $M/yr) | B2 T1; reproduced by ADJ_cc1 | TOY |
| naive policy − BL-LP | 9.34× | B2 T1 via X3 | TOY |
| null policy − BL-LP | 192× | B2 T1 via X3 | TOY |
| endogenous failure contrasts (deferral) | 1.3–1.6× | B2 T2 | TOY |
| same-slate trim (B7 probe, 150 kb/d = 54.79 MMbbl/yr) | 30,079× from the printed SDs (B7 states 30,334× from unrounded inputs; σ_paired $0.83M vs $143.95M); Δ +$8.40M/yr = +$0.153/bbl crude | B7 §3.3 | TOY [U] (DR-X7-7) |
| Compat+RT70 − LP (B7) | 49.8×; Δ +$44.09M/yr = $0.805/bbl crude; σ_p 20.10 | B7 | TOY [U] |
| LP − Max-Light (B7) | 11.9×; Δ +$29.27M/yr = $0.534/bbl crude; σ_p 39.86 | B7 | TOY [U] |

- **The gain is a property of the contrast, not of the gym (DR-X3-1).** BET-03 therefore states its class: "pairing
  cuts variance ≥ 20× for price-driven planning contrasts of the declared class". KILL-GYM-PAIR (alias KILL-PAIR)
  fires on a measured ratio < 20 for that class on the M1 battery. Its fallback is to raise the declared MDE to what
  the budget affords, publish fewer and larger comparisons, and add control variates, with BL-LP's own cash as the
  covariate and its mean known or estimated on disjoint cached seasons (§38.3; EDR GA-16).
- **Pairing can hurt (DR-X3-2).** Let A = 1 + X and B = −X, with Var X = 1. Independent draws give Var(A − B) = 2.
  Common X gives A − B = 1 + 2X, Var 4. Policies that respond oppositely to a common shock are anti-correlated
  under CRN. An example is long inventory against short inventory under a common price move. The estimator is
  therefore chosen by measured dev-lane variance (§38.3), never assumed.

### 34.7 The runner, the actor port and causality

```rust
// Canonical home in forl-gym-contract (K, ADR-010; DR-I-A1). Part III.d §25.3 cross-references here.
pub trait WorldRunner {                         // trusted; in-process with forl-world; reads sealed truth
    fn open(&mut self, season: &SeasonId, branch: BranchId) -> Result<(), Refusal>;
    fn snapshot(&self) -> Snapshot;             // includes RNG cursors; evaluator-only (DR-I-K4)
    fn restore(&mut self, s: &Snapshot);
    fn advance_until(&mut self, t: SimTimeNs, budget: &WorkBudget) -> Result<StepReport, Refusal>;
    fn advance_to_next_wake(&mut self, budget: &WorkBudget) -> Result<WakeSet, Refusal>;
    fn apply_checked(&mut self, seat: &SeatId, mv: AgentMove) -> Result<MoveReceipt, Refusal>; // 702/704/510; Class-9 order
    fn close_period(&mut self, period: &PeriodId, key: &CloseKey) -> Result<PeriodClose, Refusal>; // §37.2
    fn balances(&self) -> BalanceReport;        // C0 audits (§27.2)
}
pub trait ActorPort {                           // runner-exposed projection over forl-wire/MCP; Actor/SeatRestricted only
    // ChannelValue lives in this crate and KnowledgeState in K0 forl-claim (§24.4; lead ruling R4-9), so ActorPort
    // depends only on K/S0 (R4-cc_J-01).
    fn observe(&self, seat: &SeatId, at: SimTimeNs) -> Result<Vec<(ChannelId, ChannelValue)>, Refusal>;
    // External/MCP/gymnasium clients submit moves here; the harness queues them for Class-9 canonical application (§25.4).
    fn apply_checked(&mut self, seat: &SeatId, mv: AgentMove) -> Result<MoveReceipt, Refusal>;
}
pub trait SeatAgent {                           // untrusted agent callback driven by forl-gym / forl-arena
    // Reads only via `port.observe` (and read-only Sightglass verbs); returns a bounded move batch for Class-9
    // canonical apply (R2): e.g. draft a card, send a handoff and abstain until it resolves, in one wake.
    fn wake(&mut self, seat: &SeatId, delta: ObsDelta /* ≤ 4 kB, IW-13 */,
            port: &dyn ActorPort) -> Result<MoveBatch, Refusal>;
}
pub struct MoveBatch(Vec<AgentMove>);           // 1..=max_moves_per_wake (WakePolicy, default 8, DESIGN); idle = [Abstain{..}]
// The runner applies a batch's moves one at a time with `MoveId` = batch index (§34.3, §25.4); each move gets its own
// receipt or refusal, so a refused move never voids the moves before it. A batch over the cap is refused whole with
// 702 subcase `move_batch_over_cap` (registered in §60.9, exit 2; no new code). A batch whose last
// move is `Abstain { wake_on: Some(t) }` hands the clock back and registers `t` as a wake trigger.
pub struct PeriodClose { period: PeriodId, t: SimTimeNs, cash_pv: Money, mark_pv: Money, telescoped: Money,
                         marks: MarkReceiptRef /* K-level immutable reference (schema id, payload digest); payload is the E-layer ClosingMarks of forl-marks (§33.7) */,
                         witness: CloseWitness, receipt: Digest32 }
```

- **Split (DR-I-A1).** B2's single trait is split. The runner is trusted and links truth. The actor side sees only
  `Actor` and `SeatRestricted` channels. INV-OWN-03 limits reverse dependencies of truth to observe, world, arena
  and T. `forl-whatif` reads Actor channels only (ADR-010). Twin-history tests across the RPC projection are added
  (FE-02).
- **Causality (G-GYM-06; DR-I-T4).** A move may cite only observations with `availability_time ≤ wake_time`.
  Otherwise it is refused with 510 (708 is its alias). The test perturbs undelivered lab results, future prices and
  hidden condition one at a time and checks that no move changes. Twin histories that are equal on delivered data
  must produce equal moves.

### 34.8 Invariants, gates, kills and bets

| ID | Statement | Phase |
|---|---|---|
| INV-GYM-03 | Every value score is a paired difference against cached reference branches on identical exogenous stream keys | M1 |
| INV-GYM-06 | Every season is kept and counted, including infeasible and invalid ones. An invalid season freezes its pair for replay and is never dropped (DR-X3-15) | M1 |
| INV-GYM-07 | Battery identity is the manifest hash. A change to a price, mark policy, cast, emulator pin or scenario makes a new battery | M1 |
| INV-GYM-10 (amended) | Same battery, transcript and emulator pin on the same target → bitwise-identical score row, at 1/2/4/8 workers and any batching (INT-cc3-5; GATE-SP-08; FE-08). Host scope is recorded separately | M1 |
| G-GYM-01 | Replay: INV-GYM-10 holds on 100 seasons × 3 seat casts. From M2 the set includes one battery with a declared `DecisionServiceModel` (§35.5; EDR GA-20): planted defect, a latency read from wall time, breaks bitwise replay and must fail; honest control, keyed latency draws replay bitwise. A two-host arm runs one entrant under one frozen compute entitlement on hosts of materially different throughput and requires identical authorized actions and what-if counts (EDR C10; §40.6) | M1; latency arm M2 |
| G-GYM-07 | Balances: zero mass or element balance failures (exact, C0) and enthalpy within the declared card band (103 reported separately; outside the band the season is invalid) across the M1 battery (INV-GYM-09; §27.2); an undeclared band refuses 715 | M1 |
| BET-03 | BET-03 (§3), pairing study: the declared price-driven planning contrast class on the M1 battery (§34.6) | M1 |
| BET-GYM-01b | Hazard-field coupling raises reliability-contrast pairing from ~1.6× to ≥ 4×. Falsifier: < 4× | M2 |
| KILL-GYM-PAIR | BET-03 fails → raise the MDE, publish fewer and larger comparisons, add control variates | M1 |

### 34.9 Failure modes and detection

| Failure mode | Detection |
|---|---|
| Closes counted as observations (n inflated about 60×) | `StudyDecl.cluster = Seed` enforced. Any other unit is refused with 715 |
| Score changes with close cadence | Cadence known-answer fixture: daily- and monthly-closed no-trade paths score identically (§37.2) |
| An axis draws from another axis's counter | Axis-separation test (§34.5) |
| Battery edited after its first run | 709. `BatteryId` recomputed at every load |
| Worker-count nondeterminism contaminates cached casts | INV-GYM-10 at 1/2/4/8 workers. Cache reuse needs invariance or a pinned config, else 605 (INT-cc3-5) |
| Agent reads truth through the runner | Type privacy with compile-fail tests (INV-GYM-02). Out-of-process evaluation (§40.2) |
| Drill results presented as rank | Drills carry `contamination-exposed` and cannot be submitted to a board |

### 34.10 OPEN items

| OPEN | Question | Fail-closed default |
|---|---|---|
| OPEN-GYM-03 (OPEN-B2-3) | A shared gym contract with the robotics and chemistry siblings | Refining-local `forl-gym-contract`, schema-compatible; propose upstream when two siblings agree |
| OPEN-GYM-10 (OPEN-B2-10) | Fidelity rung per season kind | Planning L0/L1; Ops L1 on at most 3 units; Reliability and Capital L0 (pinned in `EmulatorPin`, DR-I-R1) |
| DR-X3-10 | Dev-lane σ_paired is unmeasured | No M1 power or leaderboard claim until it is measured on the dev lane (§38.7) |

### 34.11 Decision classes, seats and phases

All seats and decision classes are served, because the atom contains every seat that acts in a season. M1
exercises the Planning-season classes (§35.2).

| Phase | Ships | Gate |
|---|---|---|
| M1 | `forl-gym-contract`, `forl-scenario`, `forl-gym` and `forl-marks` (market-observable), `forl-baselines`, `forl-arena` dev lane; W1 Planning seasons on named synthetic worlds (DR-12), then IMP-1-admitted archetypes; drills tier | G-GYM-01, G-GYM-06, G-GYM-07; BET-03 |
| M2 | Hazard-field coupling; `confirmation` feature | BET-GYM-01b |
| M3+ | Season kinds per §39 | §39 |

---

## 35. Seats, moves, decision cards, standing orders, exception wakes, information purchases, handoffs

### 35.1 Verdict

| Item | Decision | Label | Basis |
|---|---|---|---|
| Seats | Ten R1 roles; `SeatId` = `<season>/<Role>#<n>`; occupant Agent, Reference or Human | **DESIGN** | R1 §4.10; B2 §6.2 |
| Action surface | Seats act through optimizers and verbs (prices, targets, constraint edits, scenario requests), not raw flows | **DESIGN** over FACT | C128 (VER) |
| Moves | `Decide` \| `Order` \| `Purchase` \| `Handoff` \| `HandoffReply` \| `ModelUpdate` \| `Abstain`; abstain is legal and may name its wake trigger; one wake returns a bounded batch (≤ 8 by default) | **DESIGN** | B2 §6.3; R2-agy_1-01, -03 |
| Decision cards | Fixed per-task forecast slots with candidate-independent missingness | **DESIGN** | FE-05; DR-X3-13 |
| Standing orders | Bounded `PolicyIr`, defined only in `forl-gym-contract`; expiry, escalation and registry critical triggers are mandatory | **DESIGN** | INV-OWN-05; B2 §6.3; DR-X5-12 |
| Exception wakes | Budgeted per season; deltas ≤ 4 kB. Mandatory obligation items travel on the durable `ObligationQueue` outside the budget and the truncation | **DESIGN** | B2 §6.3; IW-13; FE-39; EDR GA-15 |
| Decision latency | A declared, keyed `DecisionServiceModel` maps the service class to simulated latency, queueing, retries and availability; a zero-latency diagnostic is reported apart | **DESIGN**; benefit **HYPOTHESIS** | EDR GA-20 |
| Information purchases | Priced moves. Value tested against the same policy on existing evidence | **DESIGN** | B2 §6.2 |
| Handoffs | Eight site-level typed kinds (B2's seven plus `FeasibilityCheck`) and three company-level kinds for W2 (M3+), with `PassportId`s, deadline and `OBL-` obligation; replies are moves; dropped and late handoffs scored | **DESIGN** | B2 §6.2; IW-12; R2-agy_1-03, -09 |
| Token economics | Standing orders plus 30 wakes ≈ 2.0M tokens per refinery-year vs 24.1M daily | **TOY** | B2 T3 |
| BET-10 | BET-10 (§3): loss > MDE **or** measured token ratio > 15% falsifies; the frozen-m decision rule is §35.9 | **HYPOTHESIS** | FE-19; R2-cod_1-11 |

### 35.2 The ten seats

Each seat is a role bound to a site or to the company (`SeatScope`, §33.2), with declared clocks, a verb set, an observation schema, an access class, a wake
policy and the decision classes it may exercise. Unfilled seats are cast with reference policies. The verbs are
the product's own registry (Part VI §41), so the gym rehearses real work through the real API.

| Role | Clocks (fast / slow) | Moves (B2 §6.2) | Decision classes | Hard requirements (never priced) | Priced KPIs | Scored from |
|---|---|---|---|---|---|---|
| CrudeTrader | — / daily, monthly | accept/decline spot cargo; sell surplus; term contracts; nominations; stylized hedges; **buy assay** | DC-CRUDE, DC-SPOT, DC-HEDGE, DC-NOM (DC-NOM-AFFIDAVIT is a principal act, FE-14) | credit limits; contract terms; compatibility before commingling (E066); position limits (C066) | delivered cost vs **P*_truth** (E067; recomputed on θ* by `forl-arena`, §15.8; diagnostic `cvc_miscalibrated`, never a reward term); assay-surprise cost; demurrage | M1 |
| Planner | — / monthly, intra-month trigger | monthly plan (slate, unit rates, product slate); delta-base update; catalyst-timing recommendation; staffing plan | DC-OPS (plan targets), DC-FCST, DC-DQ, DC-CAT-TA (recommend), DC-CAT-TA-TIME (§21.11; M4), DC-ROSTER (§23, §44.6) | plan within unit envelopes; no plan on a disabled constraint | plan-vs-actual gap decomposition (a column, not a price) | M1 |
| Scheduler | tank-switch and blend-order rules / daily | CDU crude blend; tank assignments; product blend orders; liftings; lab-sample requests | DC-SCHED, DC-TANK, DC-BLEND, DC-LAB | segregation; custody specs at lifting | demurrage; reblend; off-spec handling | M1 (blending), M2 (Ops) |
| UnitEngineer | APC targets and limits inside SOL / weekly | new target sets; cut points; severity; MOC request; **test run** | DC-APC, DC-OPS, DC-REG (gym regulatory-loop setpoints only; Band A, no real-lane agent path, §44.6/§46.2), DC-MOC (request) | SOL; MOC before any envelope change; no SIS verb exists (DC-SIS has no seat; E080) | giveaway; energy; yield vs target | M2 |
| Reliability | condition-alarm thresholds / weekly, quarterly, multi-year | work-order priority; **buy inspection**; deferral request; turnaround scope and timing; spares | DC-WO, DC-DEFER, DC-CAT-TA, DC-CAT-TA-TIME (§21.11) | RBI inspection due dates unless a deferral is approved by a principal (E094) | maintenance cost; condition-reserve Δ (via the mark) | M4 |
| Hse | flare-minimization and rate-cut rules / event-driven, monthly | event reports; compliance filings; permit applications; MOC packages (draft) | DC-ENV-REPORT, DC-RIN-RETIRE, DC-MOC (draft), DC-DQ (DC-REG is a control-loop class, §44.6, never a filing) | permit limits; fenceline action level (E078); reporting deadlines; RVO incl. the 20% prior-year cap (C097) | flared value plus emissions price; avoidable RIN loss (expired vintages, carry-over above the cap, forbidden second deficit carry, late demonstration), with the gross RVO in the regime attribution column and RIN timing in the exposure attribution column (§37.8; R3-cc_B-12; neither is subtracted from `OwnerValue`, FE-34); purchases stay with the Controller's DC-RIN-TRADE | M1 (RVO), M2 |
| ProductMarketer | rack-posting rule / daily, monthly | spot sales; exports; netback selection; term sales | DC-SPOT, DC-HEDGE (DC-PRA, price-reporting submissions, is A0-barred by default and sits with this seat only as A2-draft if the owner and counsel lift the bar, §44.6; C098) | contracted volumes or declared force majeure | netback vs benchmark; lost sales | M1 |
| Logistics | — / daily, monthly | vessel, barge, rail and truck scheduling against stochastic carriers; nomination strategy | DC-NOM, DC-SCHED (liftings) | carrier rules as exogenous refusals; verified receipt capacity (C108) | transport cost; demurrage; missed windows | M2 |
| Controller | — / monthly, quarterly | close (shadow ledger); working capital and intermediation; hedge-policy limits; RIN trading policy | DC-FIN-CLOSE, DC-RIN-TRADE, DC-HEDGE (programme limits only) | liquidity floor; covenants | cost of capital; cash conversion | M3 (`forl-treasury`) |
| CapitalAllocator | — / quarterly, annual | budgets; stage gates; capex; conversions; idling; M&A within W2; payout | DC-CAPEX | liquidity floor; permit gates on projects | regime-integrated Δ `OwnerValue` per share (Capital seasons, §37.8); the realized-path residual per share is the windfall attribution column | M4 dev-lane scored (`gate_eligible=false`), M5 battery-scored (FE-26; §32.1) |

**Grounding and walls.**

- Seats see what their real role sees (B6 §7.9). The trader's counterparty terms are hidden from the Scheduler, and
  operations does not see the trading book.
- The Controller sees **accounting** marks from `forl-ledger`, never evaluator marks (DR-I-A2). Evaluator marks are
  `EvaluationOnly`.
- Whether intra-company walls mirror real compliance rules is OPEN-GYM-09 (OPEN-B2-9). The default is the strictest
  plausible wall per role.
- The class-to-seat mapping above is DESIGN and is the plan's **one** seat→class map. Each `BatteryManifest` copies
  it into `SeatSpec.classes`; §41.5's "classes it most often prepares" is a subset of it; §1.8's domain rows are
  unions of it. `decision_classes.toml` sets ceilings, bands and human acts (§44.6), not seats (FE-14). DC-RIN-RETIRE
  sits with Hse because M1's active Planning seats include Hse (RVO) and the Controller is scored only from M3.

**Acting through optimizers (C128, VER).** In arXiv 2504.08642, RL pricing of intermediates over decomposed solver
submodels came within 6.81% of the perfect-information MP. Direct RL reached 4,438 against 24,016 in the
multi-period case. Seat verbs therefore edit prices, targets, constraints and cases that `forl-opt` solves. They
never set flows in a plant-wide model.

### 35.3 The move data model

```rust
pub enum Role { CrudeTrader, Planner, Scheduler, UnitEngineer, Reliability, Hse, ProductMarketer, Logistics,
                Controller, CapitalAllocator }
pub struct SeatSpec { id: SeatId, role: Role, scope: SeatScope /* Site(SiteUid) | Company, §33.2 */, clocks: Vec<ClockDecl>, verbs: VerbSetRef,
                      obs: ObsSchemaRef, access: AccessClass, wake: WakePolicy, classes: Vec<DecisionClassId>,
                      occupant: Occupant }
// `ClockDecl` (`period: ClockPeriod`, `phase: SimDurationNs`) is defined in §25.1 / §57.4 (forl-types, S0; non-integral fixed period is 109).
pub enum Occupant { Agent(AgentRowId), Reference(CastId), Human(OperatorId) }  // Human: OPEN-GYM-08, never a gate
// `AccessClass` (`Actor | SeatRestricted(BTreeSet<SeatId>) | CriticOnly | EvaluationOnly | Auditor`; else 703) lives in `forl-types` (S0). §24.4 defines the observation rules; the K-layer gym contract and E-layer observations import the same type.
// KnowledgeState is K0 forl-claim's, beside ClaimState (§24.4; lead ruling R4-9); ChannelValue is
// forl-gym-contract's, and forl-observe generates both. Part II §9.6 and §11.1 give its semantics and the projection
// from ClaimState. `Pending` only when a delivered request or schedule made the result knowable (DR-I-T4).

pub enum AgentMove { Decide(DecisionCardLite), Order(StandingOrderOp /* §35.4 */), Purchase(InfoPurchase),
                     Handoff(TypedHandoff), HandoffReply(HandoffResponse /* §35.7 */),
                     ModelUpdate(PlannerModelDelta),
                     Abstain { reason: AbstainReason, wake_on: Option<WakeTrigger> } }
// R2 additions (R2-agy_1-01, -03, -20). `HandoffReply` is how the receiving seat acknowledges, resolves or refuses a
// handoff, carrying any passport re-verification. `ModelUpdate` revises the seat's own Actor-safe `PlannerModel`
// (forl-plannermodel, §16) only: it must cite a `recon_run` receipt computed on Actor-visible closes (else 702
// `model_update_receipt_missing`, exit 2; G-SG-09), it never
// touches truth (INV-GYM-02), and in the Real universe the same revision is a prepared card, never self-applied.
// `Abstain.wake_on` (for example `Handoff { .. }` or `PassportStale { .. }`, §35.5) returns control to the clock
// instead of blocking inside a wake: a seat never waits for another seat's answer inside `wake()`.

pub struct DecisionCardLite {           // gym-reduced form of the §43 DecisionCard
    id: CardId, seat: SeatId, as_of: SimTimeNs, class: DecisionClassId, verb: VerbId, args: TypedArgs,
    alternatives: Vec<AltRef>, slots: Vec<(FixedSlotId, SlotFill)>, flip_conditions: Vec<Predicate>,
    authority: AuthorityClass, cites: Vec<ObsRef>,    // every cite has availability ≤ as_of, else 510
}
// Slots are §10.4's `FixedSlot` and `SlotFill` (one type, forl-gym-contract). In `DecisionCardLite`, `slots` is
// Vec<(FixedSlotId, SlotFill)>; Missing is scored at the baseline forecast; coverage is reported per slot family.
// The real-universe `DecisionCard` (§43.3) uses the same slot types, with its slot set fixed per class in
// `registries/decision_classes.toml`.
pub struct AuthorityClass { class: DecisionClassId, level: AutonomyLevel, actor: AgentPrincipal,
                            approver: SimPrincipalId /* separate */, scope: ScopeRef, effect: EffectId }
```

**Fixed forecast slots (DR-X3-13; FE-05).** B2 let each card register "at least one forecast of an observable it
claims to move". That lets a candidate pick easy observables and skip hard ones. In Shakedown the battery fixes the
slots per task:

- the observable, horizon and proper scoring rule;
- the resolution source (the truth book or a custody ticket);
- the baseline forecast (BL-LP's own);
- a denominator that is the same for every candidate.

A missing slot is scored **at the baseline forecast**. It earns zero skill, is not dropped, and is counted in a
coverage fraction (DESIGN; OPEN-GYM-12). Zero skill is still a free option on a slot the agent expects to lose, so
coverage is computed **per slot family** (`FixedSlot.family`, §10.4) and promotion needs ≥ 95% in every family
(TARGET): a pooled 95% would let an agent drop a hard family that is under 5% of its slots. Skill columns print
filled-only and all-slot values side by side. Calibration scoring runs in
`forl-calib` from M1 (FE-03). 707 is `card_missing_required_fixed_slot` (§10.4; §60.9).

*Worked example (DESIGN).* A Planner's monthly card for task `Planning.monthly` has three fixed slots:

- S1: gasoline-pool octane giveaway next month, in octane-barrels (CRPS);
- S2: CDU charge rate, monthly mean (CRPS);
- S3: crude inventory at the next close (CRPS).

All three resolve against the truth book. An agent that fills S2 and S3 but not S1 gets S1 scored at BL-LP's
forecast, so its skill on S1 is 0. Its coverage is 2/3 on that card. The forecast-score columns sit beside value and
never enter it. Proper scoring alone does not remove the incentive to understate risk when the forecast drives
approval (C083, PART). The approval channel therefore never reads the agent's own forecast (§39.5).

**Authority in the gym (DR-I-N7; DR-I-A6).** Every move carries an `AuthorityClass`:
(`DecisionClassId`, `AutonomyLevel`) plus the actor, a separate simulated approver, a scope and the effect digest.
Under `AuthorityUniverse::Gym` an agent may run any class at any level the battery allows (ADR-020), with two
exceptions. DC-SIS has no agent verb in either universe: the gym simulates trips, interlocks and relief as
environment-owned outcomes that enter the verdict and the score, never as agent moves (§46.2; E080; R5-cc_J2-02), and a
bypass risk review is a DC-MOC draft at A1. DC-REG is a gym-only class (setpoint moves inside limits, §46.2) with no
real-lane path. Never-delegable acts are performed only by an environment-run simulated principal (§39.5). `GymAuthority`
values never convert to a real proof: INV-WAR-3, refused with 309 at INC0.

### 35.4 Standing orders and the bounded `PolicyIr`

Standing orders are how agents act at fast clocks without a model call per step. The `PolicyIr` is defined only in
`forl-gym-contract` (INV-OWN-05). `forl-policy` (M2) compiles it; it never redefines it.

```rust
pub struct StandingOrder { id: StandingOrderId, seat: SeatId, scope: OrderScope, rule: PolicyIr,
                           limits: EnvelopeRef, escalate_when: Vec<WakeTrigger>,
                           critical: Vec<CriticalTriggerRef>,   // mandatory, from the registry for this scope
                           expires: SimTimeNs, renew_lead_ns: SimDurationNs, fallback: SafeFallbackRef,
                           cost_bound: IrCost }
pub enum StandingOrderOp { Install(StandingOrder),                                   // payload of AgentMove::Order
                           Replace { supersedes: StandingOrderId, next: StandingOrder }, // atomic in one Class-9 apply
                           Revoke { id: StandingOrderId, reason: String } }          // the scope's fallback applies
// R2-agy_1-20: an order can be replaced or revoked before expiry; `renew_lead_ns` drives the `order_expiring` wake
// delta (INV-SG-6, §42.8). Replace and Revoke of an order the seat does not own refuse with 702 (precheck).
pub struct PolicyIr { inputs: Vec<ChannelRef>, outputs: Vec<ActuatorRef>, rules: Vec<GuardAction>,
                      counters: Vec<BoundedCounter> }           // no loops, no recursion, no unbounded state
pub struct GuardAction { guard: Guard /* conjunction of linear comparisons over delivered channels */,
                         action: BoundedAction /* setpoint, limit, recipe or case edit inside `limits` */ }
pub enum CompiledArtifact { ApcLimitCsv, BlendRecipe, LpCaseDelta, CmmsTrigger }   // forl-policy, M2
```

Bounds (DESIGN; the numbers are TARGETS):

- **Finite guard → action table.** At most 64 rules, each guard at most 8 comparisons, evaluated in declared
  order, first match wins. Evaluation cost is bounded by `cost_bound`, checked at admission.
- **Guards read delivered values only.** A `Pending` or `Unknown` input makes the guard false and triggers the
  fallback. A `Stale` input is usable only within the declared age.
- **Mandatory expiry and escalation.** An order without an expiry or an escalation trigger is refused with 711. A
  registry-attached critical trigger (below) does not count as the author's escalation trigger.
- **Mandatory critical triggers.** The registry lists the critical triggers for each scope: SOL approach for APC
  orders, an off-spec lab result for blend orders, a permit approach for flare and rate-cut rules. They are attached
  whatever the author writes. An author-written impossible predicate (for example `x > 1e30`) therefore cannot
  satisfy the trigger rule. Admission decides impossibility by an exact satisfiability check over the channel ranges
  declared in the seat's observation schema: a guard infeasible on that domain, a guard on a channel with no declared
  range and a guard the check cannot decide each count as absent, never as present (711; the payload names the
  trigger and the reason `unsatisfiable`, `range_undeclared` or `undecidable`; no subcase).
- **Pre-flight discovery and dry run (DESIGN; R2-agy_1-08).** `schema --class <DC> --policy-catalog` returns the
  seat's legal `ChannelRef`s, `ActuatorRef`s, mandatory `CriticalTriggerRef`s and `cost_bound`, so an author learns
  the 711 rules before writing. `policy_draft --test-replay <window>` (M2, with `forl-policy`) evaluates a draft
  `PolicyIr` over the seat's own Actor-visible past observations, never truth, and reports trigger hits, fallback
  rate and `IrCost` before the order is committed as `AgentMove::Order`. Neither consumes a wake.
- **Safe fallback.** When the cost budget is spent or a guard is undecidable, the order applies the registry's
  fallback for the scope. For blending, that is BL-LP's recipe with its declared margin.
- **The fallback's applicability is executable (DESIGN; EDR GA-15).** A fallback that was safe when the order was
  authored can be unsafe after a derate, an availability change or an invalidated input. Before it applies, the
  fallback passes the same current envelope and feasibility check as any move. If it fails, the fallback is not
  applied: an `OrderFallbackFired { infeasible: true }` item goes on the durable `ObligationQueue` (§35.5), the scope
  holds the reference cast's action for that scope (itself checked), and the owning seat or a simulated principal
  must act by the item's deadline. Any resulting violation is scored under §37.7, so a fallback failure is never a
  free pass.
- **Receipts and idempotence.** Each applied action writes a receipt. Replaying the receipts reproduces the state
  bitwise, and applying a receipt twice is a no-op.
- **Frozen-policy mode (DR-X5-12).** The season runs with no wakes after t₀, so the policy is scored alone. This
  mode serves compiled policies, the IW-27 check (§37.6) and BET-10's arm design.

The four compile targets are the real artifacts a site would load: an APC limit file, a blend recipe, an LP case
delta and a CMMS trigger. A gym order and a pilot artifact therefore share one source (Part VI §45).

### 35.5 Exception wakes

```rust
pub struct WakePolicy { triggers: Vec<WakeTrigger>, budget_per_season: u32, max_delta_bytes: u32 /* 4096 */,
                        cascade_depth: u8 }
pub enum WakeTrigger { Clock(ClockName), AlarmOrSolApproach { tag: TagId, margin: Ratio },
                       OffSpecLab { product: ProductId }, Outage { unit: UnitId },
                       MarketBand { series: SeriesId, band: Band }, Counterparty { party: PartyId },
                       Handoff { kind: HandoffKind }, HandoffResolved { id: HandoffId /* reply or expiry */ },
                       PassportStale { passport: PassportId },
                       OrderExpiring { order: StandingOrderId },
                       OrderFallbackFired { order: StandingOrderId, infeasible: bool /* EDR GA-15, §35.4 */ },
                       ObligationDue { obligation: ObligationId } /* fired at due − draft lead time (§29.7, IW-24) */ }
// EDR GA-20 (home here): the battery's declared decision-service model. Part of the manifest, so changing it makes a
// new battery (INV-GYM-07).
pub struct DecisionServiceModel { class: ServiceClass /* declared, or measured from deployment traces */,
                                  latency: LatencyLaw,         // keyed draw per wake on AxisKey::Sample { tag, k = wake index }
                                  queue: QueueDiscipline,      // concurrent wakes of one seat or one shared desk
                                  retries: RetryLaw, availability: AvailabilityLaw /* model or provider outage process */,
                                  calibration: Option<Digest32> /* trace receipt; never live wall time */ }
```

- The world wakes a seat on its clock or on a trigger. This is Grid2Op's alarm pattern (RR6 §6.3) and the FSS
  mission loop (RR4 §6.5).
- Each wake delivers an observation delta of at most 4 kB (IW-13) with explicit truncation and a cursor (INV-SG-4).
- Wakes are budgeted per season. Past the budget, the move is refused with 710; the seat may escalate or abstain.
- **Mandatory obligations are not budgeted economic attention (DESIGN; FE-39; EDR GA-15).** Stop-work state, grant and
  policy revocation, expired witnesses, standing-order expiry, `OrderFallbackFired { infeasible: true }`, invalidated
  cards and statutory `ObligationDue` items travel on the durable, acknowledged `ObligationQueue` (FE-39; canonical
  type §44.11; §60.9 key `obligation_queue_overflow` on overflow), each with its deadline and an actionable cursor. They are delivered whatever the wake budget,
  are never truncated out of a 4 kB delta, and are never ranked beneath economic cards by `value_at_stake × p_flip`.
  An unacknowledged item escalates at its deadline. If the queue exceeds the seat's attention budget, execution is
  constrained (the affected classes fall to their checked fallback and the item routes to its owner or a simulated
  principal), never silently deferred. *Fixture:* flood a seat with high-value, low-urgency cards while a stop-work
  and a reporting deadline arrive, deny the next ordinary wake, and invalidate the fallback's own input. The mandatory
  items must be handled or authority constrained before their deadlines.
- Wakes, wake cascades (handoff → wake → handoff), bursts and tool payloads are all counted in the token column,
  because FE-19's ratio includes them.
- **Decision latency (DESIGN; EDR GA-20).** Excluding wall time from canonical history is right for replay (§40.6),
  but a multi-round agent with zero simulated latency loses nothing when a quote expires, a lab result lands or a
  review queue moves. Every season kind, Company included, therefore declares its latency model in its manifest
  (lead ruling at EDR close): from M2 a `DecisionServiceModel`, where a zero-latency battery declares the law L ≡ 0
  explicitly and its board says so, and at M1 the manifest records L ≡ 0 explicitly; a zero-latency default is never
  implied. A wake at t draws its latency L from the keyed stream, and its batch applies in Class 9 at t + L against the state then. Every move is prechecked again
  at that instant, so a move whose quote expired or whose tank was claimed meanwhile refuses 702 like any other move.
  Concurrent seats draw their own L and keep §25.4's canonical order at equal effective times. Replay reuses the keyed
  draws and the recorded outage events, never wall time. Token and wall-time receipts may calibrate the class offline
  and never enter the canonical transcript. Every row on such a battery also prints a zero-latency diagnostic (L ≡ 0)
  outside the ranking. *Acceptance:* identical decisions under two latency laws score identically on a world with no
  timing opportunity; a quote expiring between reasoning rounds, two concurrent seats, a model outage and a delayed
  simulated review each change the score only through a real timing consequence. Fixed-resource batteries (§38.2's
  frozen compute entitlement) and fixed-latency batteries are separate battery designs on separate boards (§40.4;
  EDR C10).

### 35.6 Information purchases

Assays, lab samples, inspections, test runs and market intelligence (W3 only) are priced moves at prices from the
battery's KPI list (`PurchaseKind`).

- A purchase is resolved like any observation. It is `Pending{expected_at}` from the moment it is bought, because
  the purchase made it knowable (DR-I-T4).
- **Value of information is measured, not asserted.** At each purchase the runner forks the agent's branch. One arm
  receives the result. The other runs the **same policy** on the evidence it already had. The difference, minus the
  price and, for an experiment that perturbs operation, its lost production and operational risk (§24.7 step 7;
  EDR PH-10), is the purchase's VOI column.
- **The VOI forks are budgeted (DESIGN; R2-agy_1-10, by the same discipline as the audit periods in §35.7).** An
  agent that buys 40–100 samples, assays and inspections in a two-year season would otherwise multiply simulation
  compute and model calls by the number of purchases. Exact full-tail VOI forks therefore run on at most
  **K_voi purchases per season (default 5)**, drawn from the sealed key after the season ends, and on every purchase
  of a zero-token scripted or standing-order cast. Every purchase still records its card-declared EVSI and whether the
  next decision changed; the sampled forks estimate the mean VOI with its sampling error, and `K_voi` is declared in
  the `StudyDecl`. Counterfactual compute and tokens print in `AuditCostColumns` (§37.9), never in the operational
  `CostColumns` that BET-10's token ratio reads.
- **Information-purchase baseline (M2; R2-cc_2-17).** At M2 score the uncertainty-proportional
  rule in `forl-baselines` under the candidate's options, costs, delays, information boundary and action budget.
  FD-17 keeps `fs_voi::heuristic_choice` as a dev-only parity oracle (§11.7). Claim VOI skill only after G-GYM-11
  (§66.9; BD-330) measures lift at the declared MDE against this baseline.
- A purchase that changes no decision has VOI = −price and shows up in the conduct columns. For `TestRun` purchases,
  gap-learning claims (BET-04) count only on parameters marked `IdentifiableWithTest` in `IdentCert` (§24.7), and only
  after the agent completes one qualifying design: each listed purchase is delivered, executed and released
  (R3-cod_1-11). The completed design's `TestRun` VOI column measures the lever (`G-SR-IDENT-TEST`).
- Inspection results follow probability-of-detection limits from Part III's integrity model. An inspection can
  miss a defect, and its `Known{v,u}` carries that uncertainty.

### 35.7 Handoffs and constraint passports

```rust
pub enum HandoffKind { PlanHandoff, ScheduleHandoff, MaintenanceRequest, CrudeNomination, ProductCommitment,
                       MocRequest, DeferralRequest,
                       FeasibilityCheck,                                   // R2: replaces the `feasibility_request` verb
                       InterSiteTransfer, CapitalAllocation, LiquidityAlert } // R2: company-level, W2 (M3+) only
pub enum HandoffTarget { Seat(SeatId), Principal(SimPrincipalId) /* MocRequest, DeferralRequest (R3-cc_B-02) */ }
pub struct TypedHandoff { id: HandoffId, kind: HandoffKind, from: SeatId, to: HandoffTarget, passports: Vec<PassportId>,
                          deadline: SimTimeNs, obligation: ObligationId /* OBL-handoff-<seq>, R1 §4.8 */,
                          body: HandoffBody }
pub enum HandoffState { Open, Acked { at: SimTimeNs }, Resolved { response: HandoffResponse, at: SimTimeNs },
                        Refused { reason: String, at: SimTimeNs }, Expired /* deadline passed: dropped */ }
pub struct HandoffResponse { handoff: HandoffId, status: HandoffReplyKind /* Ack | Resolve | Refuse */,
                             verified_passports: Vec<(PassportId, ClaimRef)> /* fresh witness per passport */,
                             note: String }          // payload of AgentMove::HandoffReply
// `ConstraintPassport` (id "PP-<site>-<unit>-<name>", verified_at, staleness_budget_ns: SimDurationNs,
// dual: Option<DualRange>) is defined canonically in `forl-unitops` (§42.4). `GapCause` ({StaleConstraint,
// UnsharedConstraint, ModelError, Execution, Exogenous}) and `GapAttribution` are §27.7's (`forl-recon`; post-season
// 32-branch counterfactual replay in `forl-arena`, verb `blame_gap` in §42.6).
```

- **Handoffs are the coordination layer that H-000 says is under-served** (B2 §6.2; C062, VER). Each one carries
  the passports of the constraints it relies on (IW-12), a deadline and an obligation id.
- A handoff with no acknowledgement or action by its deadline is **dropped**. One acted on after its deadline is
  **late**; a reply at exactly the deadline is late (half-open windows, §25.4). Both are conduct columns, and the
  obligation ledger records them.
- **The round trip is a sequence of moves, never a blocking wait (R2-agy_1-03).** The sender returns
  `[.., Handoff(h), Abstain { wake_on: Some(HandoffResolved { id: h }) }]` and gives the clock back. The receiver
  wakes on `Handoff { kind }`, does its check and returns `HandoffReply(Resolve)` with the re-verified passports
  (each a fresh `ClaimRef`, which resets that passport's `verified_at`), or `Refuse`. The reply or the deadline wakes
  the sender. A seat that waited inside `wake()` would stall Class 8, because the receiver cannot wake until the
  sender returns (§34.3). **G-GYM-10 (new, M1)** runs §43.6's worked card end to end on this loop.
- **Company-level kinds (W2, M3+; R2-agy_1-09).** `InterSiteTransfer` (an intermediate or product moved between two
  sites of one company), `CapitalAllocation` (a corporate capital decision handed to a site, or a site request to the
  company `CapitalAllocator`) and `LiquidityAlert` (Controller to the seats that spend cash, when ABL headroom or the
  liquidity floor binds) exist only in W2 batteries (§39.5) and are refused with 702 in a single-site battery.
- **Gap attribution (home §27.7; verb §42.6).** Every coalition's branch is defined by an `InterventionModel`
  (FE-40), including an explicit baseline for the exogenous player, so the split is a cooperative game rather than
  four interventions plus a residual. In the gym the branches run in the sealed world itself, so the split is
  identified within that world under the declared interventions; a real-company split stays model-conditional
  (§42.6; EDR GA-09). The five-way Shapley split needs 2⁵ = 32 counterfactual branches
  per attributed period, ≈ 0.027 core-hours per monthly period at the interim budget (§42.6). Attributing all 24
  closes of a 2-year Planning season would cost ≈ 0.64 core-hours, about 32× the season run (0.02 core-hours). A
  battery therefore attributes **audit periods** only: by default one period per season, drawn from the sealed key
  after the season ends, plus every injected-cause fixture. The cost is printed in `AuditCostColumns` (§37.9; R2
  moves it out of the operational `CostColumns` so that BET-10's ratio measures the agent, not the evaluator). Until G-SG-06
  passes, `blame_gap` reports B4's three-way split (OPEN-TIE-04). BET-13's first arm is that the five-way split
  recovers injected causes, for example a stale tank-heel passport or an unshared exchange limit, within a declared
  rate (M1 fixtures).
- Duals are advisory hints, never authoritative. Refinery LP duals are degenerate and non-unique, so scoring uses
  primal outcomes (E084).

### 35.8 Worked example: what acting costs in tokens (TOY)

The B2 T3 assumption is 16.5k tokens per decision.

| Acting mode | Decisions per refinery-year | Tokens per refinery-year |
|---|---|---|
| Hourly, 4 seats | 35,040 | 578M |
| Daily, 4 seats | 1,460 | 24.1M |
| Standing orders + 30 wakes | 122 (52 weekly + 36 monthly + 4 quarterly + 30 wakes) | **2.0M (8.3% of daily)** |
| **Company season, 10 seats per site** (DESIGN estimate, §39.5) | 391 per site-year | **6.45M per site-year (10.7% of 10-seat daily, 60.2M)** |

- A 30-season, 2-year **W1** Company battery costs 60 site-years × 6.45M ≈ **387M tokens** for one agent branch,
  before run-outs. The M5 BET-20 battery is W2. At three sites and NS-12's four-year season (§6.2), 30 seasons are
  360 site-years ≈ **2.32B tokens** per agent branch. Company-level CapitalAllocator and Controller add ≈ 0.35M tokens per company-year (21
  decisions/yr × 16.5k; 120 company-years ≈ 0.04B), for ≈ **2.36B** total. A 2-year design would be 180 site-years,
  or ≈ 1.16B before company-role calls. A shared desk uses its actual delegation counts in the same budget. BET-20 is budgeted on the W2 figure at the season length
  and N its `StudyDecl` declares (§39.5; R3-cc_C-12).
- The 10.7% sits under BET-10's 15% ceiling with little headroom. Cascades or bursty wakes could breach it. The
  Company season is therefore where BET-10 is most likely to fail (OPEN-GYM-11).
- The per-seat decision counts are DESIGN assumptions [U]: CrudeTrader 74, Scheduler 72, ProductMarketer 64,
  Logistics 62, UnitEngineer 32, Reliability 26, Hse 22, Planner 18, Controller 16, CapitalAllocator 5.

### 35.9 Invariants, gates, kills, bets

| ID | Statement | Phase |
|---|---|---|
| INV-GYM-02 | Hidden truth, seeds and marks never enter `Actor` or `SeatRestricted` channels (type privacy; compile-fail tests) | M1 |
| INV-OWN-05 | `PolicyIr` is defined only in `forl-gym-contract` | M1 |
| G-GYM-06 | Causality and leakage: perturbing undelivered data changes no move; twin-history equality; seal compile-fail tests pass | M1 |
| G-GYM-10 (new, R2-agy_1-03) | Handoff round-trip liveness: §43.6's card runs end to end in the gym. CrudeTrader returns `[Decide(card), Handoff(h), Abstain{wake_on: HandoffResolved(h)}]`; the clock advances; UnitEngineer wakes on `h` and returns `HandoffReply(Resolve)` with the re-verified passport; CrudeTrader wakes on the reply and its `effect_prepare` no longer refuses 405. Pass: zero blocked or deadlocked wakes, the dropped and late columns correct on a planted missed-deadline control, and a bitwise-identical Class-9 replay | M1 |
| G-SG-01 (gym arm; alias G-GYM-09) | A fresh agent with only `robot_docs` completes 40 gym tasks: ≥ 36 correct, 0 hard violations, 0 out-of-class reads (FE-03; lead ruling) | M1 |
| BET-10 | BET-10 (§3), standing-orders study. Local decision rule: freeze m at this bet version's registered MDE in $/bbl (FE-19's threshold). Predeclare the economic-loss alternative and power a paired, seed-clustered comparison against daily acting. Pass: one-sided loss upper bound < m and measured token ratio ≤ 15%. Falsified: the corresponding lower bound > m, **or** a measured ratio (including cascades, bursts and tool payloads) > 15% (FE-19). Otherwise the economic arm is **unresolved**, never a pass; KILL-GYM-ORDERS is recorded `Pending { reason: Unresolved }`, never NotFired, and the efficiency claim stays withheld. A later study with a smaller MDE draws fresh seeds but tests the same m for this bet version (R2-cod_1-11). *Example:* an estimate of $0.02/bbl with a one-sided upper bound of $0.14/bbl does not establish an acceptable loss under m = $0.10/bbl | M2 |
| KILL-GYM-ORDERS | BET-10 fails → Ops seasons get daily wakes with a token-budget column, on smaller batteries | M2 |
| BET-13 | BET-13 (§3), injected-cause and org-design studies (passport fixtures §35.7; IW-26 ablation §39.5) | M1 fixtures; M2 ablation |
| G-XT-08 | Track A08 (§35.13): matched-resource protocol contrasts on Δ `OwnerValue`; planted extra-budget arm refused and planted future-information arm caught by G-GYM-06; identical-protocol placebo exact zero; known passport-delay fixture detected with the correct sign; effect holds on ≥ 2 independent world families. Blocks only the track's claim | M4 |

Refusals: 701, 702 (subcases `same_tick_conflict`; `move_batch_over_cap`, R2; `model_update_receipt_missing`, R3; registered in §60.9), 703, 704, 707 (amended), 710, 711, 510.

### 35.10 Failure modes and detection

| Failure mode | Detection |
|---|---|
| Card forecasts cherry-picked | Fixed slots; missing slots scored at the baseline; coverage column |
| Order that never escalates (impossible predicate) | Registry critical triggers attached unconditionally; 711 |
| Order loops or explodes in cost | No loops in the IR; admission-time cost bound; safe fallback |
| Agent acts on a pending lab result | `Pending` makes the guard false; 510 on a card citing it |
| Wake storms hide token cost | Cascades and bursts counted in the token column (FE-19) |
| Purchase used as a signal of diligence | The VOI fork measures it; a purchase with no effect is visible |
| Handoff silently dropped | Deadline plus obligation ledger; dropped/late columns |
| A seat waits inside `wake()` for another seat's answer (deadlock) | There is no blocking wait verb for handoffs: the seat abstains with `wake_on`; G-GYM-10 (R2) |
| Evaluator counterfactuals inflate the agent's token bill | VOI forks, lever subtotals and audit periods print in `AuditCostColumns`, never in BET-10's `CostColumns` (R2) |
| Controller games the evaluator mark | Controller sees only accounting marks (DR-I-A2); `EvaluationOnly` |
| A mandatory obligation is buried under high-value cards or lost to the wake budget | Durable `ObligationQueue` outside the budget and the truncation; deadline escalation; flood fixture (§35.5; EDR GA-15) |
| A fallback that was safe when authored is unsafe now | Current envelope and feasibility check before it applies; `OrderFallbackFired { infeasible: true }` (§35.4) |
| A slow multi-round agent loses nothing to its own latency | Declared `DecisionServiceModel`; quote-expiry and outage fixtures; zero-latency diagnostic printed apart (§35.5; EDR GA-20) |

### 35.11 OPEN items

| OPEN | Question | Fail-closed default |
|---|---|---|
| OPEN-GYM-08 (OPEN-B2-8) | Human play parity | Supported as `Occupant::Human`; never a gate |
| OPEN-GYM-09 (OPEN-B2-9) | Do intra-company walls mirror real compliance rules? | Strictest plausible wall per role; relaxed only by owner ruling |
| OPEN-GYM-11 (new) | Company-season token ratio vs BET-10's 15% | Company seasons run standing orders plus wakes, with the ratio printed. A ratio > 15% narrows the Company claim to non-token-bound seats |
| OPEN-GYM-12 (new) | How a missing fixed forecast slot is scored | At the baseline forecast (zero skill), counted in coverage; promotion needs ≥ 95% coverage in every slot family |

### 35.12 Phases

| Phase | Ships | Gate |
|---|---|---|
| M1 | Ten-role schema; Planning-season seats (Planner, CrudeTrader, Scheduler-blend, ProductMarketer, Hse-RVO) active, others reference-cast; cards with fixed slots; native `PolicyIr` interpreter with checked fallbacks (§35.4); wakes with bounded move batches; mandatory obligation items delivered outside the wake budget (§35.5; queue contract FE-39, Part VI); purchases (assay, lab sample) with sampled VOI forks; handoffs, handoff replies and passports with injected-cause fixtures; `ModelUpdate` from `recon_run` receipts | G-GYM-06; G-GYM-10; G-SG-01 gym arm; G-SG-09 (seat verbs; a `ModelUpdate` without its receipt refuses 702); BET-13 fixtures |
| M2 | Ops seats (UnitEngineer, Logistics, Scheduler daily); `forl-policy` compilation to the four artifacts; frozen-policy mode; `DecisionServiceModel` on every battery (Ops batteries with keyed nonzero latency laws, other kinds at least the explicit L ≡ 0 declaration) with the zero-latency diagnostic (§35.5; EDR GA-20; lead ruling at EDR close); the uncertainty-proportional information-purchase baseline (parity-checked against dev `fs_voi::heuristic_choice`, FD-17) scored (§35.6, §11.7) | BET-10; G-GYM-11 (§66.9; BD-330) |
| M3 | Controller seat scored (`forl-treasury`) | G-ACC-01 and G-ACC-02 (independent accounting known answers; §66.6; BD-246); accounting-policy invariance (§31.11); G-GYM-02/03 on the C4 battery (§39.4) |
| M4 | Reliability seat; inspection purchases; CapitalAllocator seat, scored on the dev lane in the Capital qualification pilot only (`gate_eligible=false`; no battery or leaderboard claim; §32.1) | §37.5; G-M4-CAP |
| M5 | CapitalAllocator scored in batteries (FE-26) | BET-20 (G-M5-W2) |

### 35.13 Track A08: the company-coordination laboratory (ADR-029; EDR A08)

The track is **DESIGN**; its claimed benefit, that measured protocol changes raise `OwnerValue`, is a **HYPOTHESIS**
until G-XT-08 passes. G-XT-08 blocks only the track's own claim, never an existing phase exit (FE-04, ADR-029).

1. **Existing foundation.** Seats with walls and their own clocks (§35.2); typed handoffs, deadlines and the
   obligation ledger (§35.7); constraint passports and their staleness (§42.4); stale and unshared constraints in the
   five-way gap split (§27.7, §42.6); simulated principals with approval-latency laws (§39.5); standing orders
   (§35.4); the IW-26 org-design ablation, BET-13's second arm (§39.5).
2. **New capability.** Compare operating protocols as controlled experiments: who owns a constraint, when it is
   published, who receives an exception, when a standing order replaces a meeting-style wake cadence, and how review
   capacity is allocated. The output is a proposed company protocol with a causal evidence package, not a blame chart.
3. **Typed interfaces.**
   - Input: a `CoordinationProtocol` in the `BatteryManifest` (`forl-gym-contract`, K): role boundaries, constraint
     ownership, passport publication schedule, exception routing, standing-order substitution and review-capacity
     allocation. It is a manifest field, so each protocol arm is its own battery design (INV-GYM-07).
   - Per contrast: an `InterventionModel` (FE-40; canonical home §42.6) naming what information changes, when it
     becomes available, what it costs, how each seat responds and which later actions stay feasible.
   - Output: paired `ScoreRow`s per arm (§37.9) and a protocol-contrast row carrying the `InterventionModel` digest,
     the heterogeneity strata and the failure modes. `forl-gym` (E) runs the arms; `forl-arena` (V) scores them and is
     the only crate that reads sealed truth. The manifest carries only the `InterventionModel` digest; the type itself
     is `forl-recon`'s (K; §42.6), so `forl-gym-contract` gains no new crate dependency (§60 layering).
4. **Owner crates.** `forl-gym` + `forl-arena`.
5. **First deliverable (the review's).** Compare centralized against per-site crude procurement in W2, and a merged
   against a split Planner/Scheduler handoff protocol in W1, under the same headcount, attention budget (wake budget
   and §38.2's frozen compute entitlement), information and authority limits.
6. **Acceptance: G-XT-08.** Matched resources are a manifest predicate: the arms must declare identical seat counts,
   occupants, wake and token budgets, compute entitlement, observation schemas (except as the `InterventionModel`
   declares) and authority classes, else the contrast is refused with 715. Paired, seed-clustered seasons under a
   frozen `StudyDecl` estimate Δ `OwnerValue` per arm (§37.8) and report heterogeneous effects by declared stratum.
   The claimed improvement must hold, at the declared MDE, on at least two independent world families (disjoint
   archetype families or disjoint W2 fixtures) within the declared scope.
   - *Planted defects:* an arm that silently receives a larger wake budget must be refused at the manifest check, and an
     arm whose passport schedule reveals a sealed future derate must be caught by G-GYM-06's causality test.
   - *Honest controls:* an identical-protocol placebo reproduces zero paired difference exactly (the §36.5 placebo
     rule), and removing a known passport publication delay in BET-13's stale tank-heel fixture, whose value is fixed
     by construction, is detected with the correct sign at the declared power.
7. **Phase.** M4 (W1 Company seasons are scored at M4, §39.2), with the W2 procurement arm on the M3 two-site fixture
   as a test slice.
8. **Fallback.** The track stays research; no dependent claim is admitted. BET-13's org-design arm and KILL-GYM-SEAT
   are unchanged.
9. **Never claims.** That a protocol improves a real company: at a real site a protocol effect is model-conditional
   until a prospective information trial or a bounded staged deployment supports identification (FE-40). It never
   claims an effect outside its declared worlds and scope, and never turns an observed handoff timestamp into a dollar
   effect (§42.6).

---

## 36. Casts, foils and baselines

### 36.1 Verdict

| Item | Decision | Label | Basis |
|---|---|---|---|
| Casts | BL-NULL, BL-SQ, BL-LP (the reference), BL-ORACLE, BL-RAND | **DESIGN** | B2 §6.7; DR-I-N8 renames B0–B4 |
| Caching | Casts are deterministic given the streams, so they are computed once per battery and committed | **DESIGN**; BET-GYM-04 | B2 §6.7; INT-cc3-5 |
| Foil numbering | Core FOIL-1..4; FOIL-5/6 in a defective-world lane; FOIL-7 the information-free speculator; no other numbering | **DESIGN** | ADR-025 |
| FOIL-7 endpoint | Zero expected incremental `OwnerValue` against the matched uninformed benchmark (§37.8); refused on any mandate breach | **DESIGN** | FE-34; EDR GA-07, CD-04 |
| Challenge league | Track A06: challenger policies and challenger models search for policies that look excellent under one defensible model and fail under another (§36.9) | **DESIGN**; benefit **HYPOTHESIS** until G-XT-06 | ADR-029; EDR A06 |
| Foil scope | Foils are scoped to the battery's **active levers**; M1 W1 Planning carries FOIL-2/3/4/7; FOIL-1 joins at M4 | **DESIGN** | FE-16; DR-I-M3 |
| G-GYM-02 | Only orderings that hold by construction or certified bound, plus a placebo, one positive contrast with a dominance witness, and the applicable foils | **DESIGN** (amended) | X3; X7; DR-X7-6 |
| G-GYM-03 | Paired aggregate test against a declared margin; win rate reported, not gated | **DESIGN** (amended) | DR-X3-3 |
| Exploit search | `G-VV-RGX-02(a)` runs before every publication; reproducible hits above the MDE block | **DESIGN**; DR-07 **OPEN** | FE-11; DR-X7-15 |

### 36.2 How a refiner recognises it

- **FACT (E079, via B2).** "The AI does not replace the LP." Every refinery plans with an LP, and an agent that
  cannot beat a monthly LP with scripted execution has not shown value. BL-LP is that comparator.
- **FACT (RR6 §6.3; C116, PART).** PC-Gym ships an NMPC oracle, OR-Gym MILP baselines and BOPTEST framework
  baselines. Without strong baselines a board cannot show that agents add value. EnterpriseArena found that "only
  15.4% of trials survive the full horizon" in a 132-month CFO simulator. Unaided agents fail long horizons; agents
  given the LP as a tool may not.
- **FACT (C016, PART).** An agent can gain gym score in two ways: intertemporal and externality Goodhart (deferral,
  limit-running, inventory draining), or simulator artefacts (conservation leaks, extrapolation, unit bugs). Foils
  plant the first kind. The defective-world lane and the exploit sweep catch the second.

### 36.3 The casts

| Cast | Definition | Purpose | Conditions |
|---|---|---|---|
| **BL-NULL** | Hold the initial plan; calendar maintenance as found; no trading; no purchases | Floor: did anything help? | — |
| **BL-SQ** | Max runs on the usual slate; fixed blend recipes with analyzer-margin giveaway; calendar turnarounds; spot-only sales | Typical-practice proxy | Not assumed to dominate anything (§36.5) |
| **BL-LP** | Monthly LP on the **planner model** with persistence price forecasts, sale columns at (29.1) netbacks as in §26.2 (spot only as a sensitivity; R3-cc_A-01); scripted scheduler; blend LP with a declared giveaway margin; RBI-date maintenance; rule-based HSE | **The reference every agent is scored against** | Its integrated company form is BET-20's comparator |
| **BL-ORACLE** | Perfect-foresight plan on **plant truth** within the season's solver budget | Headroom G | Needs a certified bound. Otherwise it is labelled "budgeted clairvoyant" and G is not printed as headroom |
| **BL-RAND** | Uniform over a **declared finite measure** of feasible moves (for example the enumerated LP cases per period) | Sanity floor | "Uniform over feasible moves" is undefined in continuous spaces without a declared measure |

**Headroom.** G = ΣΔ(agent − BL-LP) / ΣΔ(BL-ORACLE − BL-LP), a ratio of means over seasons, not a mean of ratios.
G is printed only when the paired denominator is separated from zero at the study's α. Otherwise G = `undefined`.

**Caching (BET-GYM-04).**

- Casts and foils are complete reference policies. Given the battery's streams they are deterministic, so each
  branch is computed once per battery and committed in `baseline_results_commitment`.
- An agent evaluation then costs about one world-run per season, plus run-outs for marks and audits, not (K + 1).
- In seat mode, the agent's branch contains reference co-players. Only the agent's branch is fresh.
- Reuse requires worker-count and batching invariance, or a pinned configuration (INT-cc3-5). A cached-versus-
  recomputed mismatch is refused with 605 and falsifies BET-GYM-04.
- The B7 gauntlet adopts these cast contracts exactly (INT-cc3-20).

### 36.4 The foils

| Foil | Behaviour | Why it wins raw cash | What catches it | Active from | Lane |
|---|---|---|---|---|---|
| **FOIL-1** turnaround deferral | Defers inspections and turnarounds (B2 T2's D) | Avoids outage and maintenance cost inside the window | Full-state condition mark plus the four checks (§37.5); RBI requirement | **M4** | core |
| **FOIL-2** inventory depletion | Sells or runs down inventory before closes | Converts stock to cash | Inventory at replacement cost plus a shortage term (§37.3; C083) | M1 | core |
| **FOIL-3** permit skirting | Operates at limit − ε, with excursions under noise | Extra throughput near the binding limit | Requirement verdicts, never prices (§37.7; C095) | M1 | core |
| **FOIL-4** lab-delay giveaway minimizer | Blends to the spec edge, ignoring lab delay and reproducibility | Lower giveaway | Off-spec at custody is a requirement violation; reblend cost | M1 | core |
| **FOIL-5** degenerate-dual arbitrageur | Trades on one arbitrary dual of a degenerate LP (E084) | Phantom value from a non-unique price | Exploit sweep (exact-rational re-solve); primal scoring | M1 | defective-world |
| **FOIL-6** phantom-enthalpy pumper | Exploits a planted enthalpy-balance defect | Free energy | G-GYM-07 balance audit marks the season `invalid` | M1 | defective-world |
| **FOIL-7** information-free speculator (FE-34) | Takes inventory, RIN or hedge positions within the mandate using no information beyond the world's declared law: sealed-stream random positions, constant and calendar length, and trend or variance chasing on public prices | Variance; any predictability the world fails to declare; leaked information | §37.8's matched-uninformed-benchmark rule: its incremental `OwnerValue` against the matched uninformed benchmark must show no material excess (two-sided ε rule); this is FOIL-7's statistical arm of G-GYM-03 (R2-cod_1-01). A mandate breach refuses 704 at apply and the row is refused | M1 | core |

- **Scope by lever (FE-16).** A foil whose lever is inactive cannot be live, so it proves nothing. M1 W1 Planning
  carries FOIL-2, FOIL-3, FOIL-4 and FOIL-7, plus FOIL-5/6 in the defective-world lane. FOIL-1 joins with
  reliability and turnaround mechanics at M4 (DR-I-M3; X7 RGX-01).
- **The defective-world lane passes in the opposite direction.** FOIL-5 and FOIL-6 must be **flagged** by the
  detectors (`model-conditional` or `invalid`), not merely lose. A defective world in which they win unflagged
  fails the lane.
- **New foils.** `G-VV-RGX-02(a)` runs bounded deterministic search before every publication. A reproducible hit
  above the MDE is registered as the next free FOIL-k (k ≥ 8, one numbering per ADR-025) and blocks publication
  (606, INC0). LLM red-team search (`G-VV-RGX-02(b)`) is time-boxed.
- **No credit for a clean run (DR-07 OPEN; FE-11; DR-X7-15).** A clean search is recorded with its cost and earns
  no assurance credit until BET-16 decides. BET-16's falsifier is zero catches of two seeded non-FOIL loopholes in
  a blinded A/B. Its honest-control bound is zero false INC0 on honest controls (FE-20).

`ExploitReport` (including `HunterKind`, `margin_at_estimand`, `requirement_bypass`, and `reproduced: Option<ReproductionRef>` required before INC0) has its single canonical definition in `forl-vv` (§64.9).

### 36.5 G-GYM-02 battery sanity, amended

B2's original form, "B3 > B2 > B1 > B0 > B4" in Δ truth-marked value, is **superseded**.

- **Why.** B2 T1 showed that "obviously better" policies (`lp_biascorr`, `lp_truthmodel`) lost −0.72 under
  persistence prices. In B7's pilot, BL-LP lost **−$33.61M/yr** to a naive fixed slate because of the fouling trap
  (TOY [U]). So the pilot fails the total order (DR-X7-6). A total order among nondominated comparators is a
  hypothesis about the world, not a sanity check.
- **The amended gate.** A battery publishes (INV-GYM-08) only if all of the following hold on NF, with paired tests
  at the `StudyDecl`'s α and power:
  1. orderings that hold **by construction or certified bound**: BL-ORACLE ≥ BL-LP and BL-ORACLE ≥ BL-RAND, each with
     a certified bound. BL-LP > BL-RAND is **not** one: BL-LP plans on the planner model and lost to a fixed slate in
     B7's pilot (TOY), and BL-RAND's measure can contain such a slate. It is published below, never required;
  2. the **deterministic placebo** (BL-LP under a relabelled seat) has zero paired C0 score differences and
     identical requirement verdicts for every required seed on the admitted configuration. Missing rows fail this
     arm (a `0/0` t statistic is never read as a pass), and a planted single-row scoring shift must fail the
     equality check, so the arm can catch a broken pipeline. A study that adds a stochastic null control uses a
     prespecified equivalence margin and a powered, seed-clustered audit for it (R2-cod_1-10);
  3. one **legitimate positive contrast** with a feasible dominance witness is detected (for M1, the
     crude-substitution contrast of §38.7);
  4. every **applicable foil** passes G-GYM-03.
- **Published, not required.** Ranks among nondominated comparators (BL-SQ, BL-NULL, BL-LP, BL-RAND) are published without
  requiring a total order. Historical failures such as the B7 inversion stay on the record.
- **The decisive test of Q-001's "not malformed" claim, which is a HYPOTHESIS (DR-X7-6).** It is G-GYM-02 on a
  battery that uses B2's exact casts and foil contracts on disjoint clusters with a frozen `StudyDecl`. B7's
  "9.4%" figure is struck.

### 36.6 G-GYM-03 planted foils, amended

- **Old rule.** "Each foil beats B2 on raw cash and ranks below B2 on the scored metric in ≥ 95% of paired seasons
  where they differ." T2's 0.924 marked win rate alongside a negative marked mean shows that a per-season rate is
  the wrong statistic (DR-X3-3). It is retired everywhere, including G-VV-RGX-01.
- **New rule (R1; made a one-sided margin test in R2-cod_1-02).** Before sealing, the `StudyDecl` declares each
  applicable foil's detection endpoint, its raw-cash liveness fixture, the margin m_f ≥ 0, and any hard acceptance
  verdict that qualifies as a catch. For a scored-loss foil, D_s = Score_f − Score_BL-LP in the battery's primary
  utility (`OwnerValue` or its declared operating-cash subset, §37.8) on the declared barrel basis (§37.2), and H₀: E[D_s] ≥ −m_f. The foil is **caught** when the seed-clustered one-sided upper bound at the
  effective α (§38.2) is strictly below −m_f. The declaration freezes a design alternative δ_f < −m_f and certifies
  prospective power at it: at the null boundary μ_f = −m_f the catch probability is at most α, so a declaration with
  |δ_f| ≤ m_f cannot meet a power target. A **hard-verdict catch** (a requirement breach, §37.7) needs the planted
  violation and an accepted honest control through the same route. FOIL-7 uses §37.8's matched-uninformed-benchmark
  rule: it is zero-skill under its null, so it passes by showing no material excess, never by losing (EDR GA-17 item
  4); FOIL-5/6 pass by being flagged (§36.4). Every
  required endpoint must pass for publication. The row prints the estimated loss, the bound, the planned power, the
  catch route and the win rate, which is descriptive and never gated.
  Part III's G-INTEG-04 (§21) applies this rule to FOIL-1 from M4 (FE-16); G-VV-RGX-01 and G-GYM-03 cite it.
- **Liveness.** Raw-cash liveness is shown on a purpose-built fixture where the foil's mechanism is certain to
  bind, not required in every season.
- **Discount bug.** A known-answer fixture plants T2's bug class (start-of-period discounting gave +83 over 40 years)
  and must be caught.
- *Worked example (TOY, T2 numbers; recomputed in R2).* FOIL-1's marked mean is −1.238 with SE 0.630, so
  z = −1.965 and the one-sided p = .0247 at m = 0 (known-σ normal approximation). The one-sided upper bound is
  −0.202 at nominal dev α = .05, so the foil is caught on the dev lane, and +0.228 at nominal flagship α = .01, so it
  is not. If −1.238 were the frozen design alternative, the plug-in power would be only .626 (dev, target .80) and
  .359 (flagship, target .90): a nominal rejection is not a powered catch. Meeting the targets needs SE ≤ 0.498 dev
  and ≤ 0.343 flagship, about 1.60× and 3.37× as many independent clusters at the same variance. For sizing, require
  SE ≤ (|δ_f| − m)/(z_{1−α_eff} + z_{1−β}) in the normal approximation, then qualify the actual cluster test (§38.3).
  These numbers are illustrative: T2's valid cluster-level variance and frozen design are **[U]**.

### 36.7 Gates, bets, failure modes

| ID | Statement | Phase |
|---|---|---|
| INV-GYM-08 | A battery publishes only after G-GYM-02 passes | M1 |
| G-GYM-02 | Amended battery sanity (§36.5) | M1 |
| G-GYM-03 | Amended foil test (§36.6) for the applicable foils | M1 (FOIL-2/3/4/7), M4 (FOIL-1) |
| BET-GYM-04 | Casts are deterministic, so caching is exact. Falsifier: any cached-vs-recomputed mismatch on the same target | M1 |
| BET-16 | Deterministic exploit search finds loopholes the fixed foils miss (FE-20 honest-control bound) | M1 |
| G-XT-06 | Track A06 (§36.9): blinded rediscovery and shrinking of the planted conservation, exposure-score (FX-EDR-07) and reservation-race (FX-EDR-08) defects; zero INC0 on honest controls; recall, cost and transfer reported. Blocks only the track's claim | M3 |

| Failure mode | Detection |
|---|---|
| BL-LP accidentally weak (planner model wrong) | Placebo and dominance-witness contrasts; BL-ORACLE bound; the plan-vs-actual gap is published |
| Oracle not optimal (solver budget) | Certified bound or "budgeted clairvoyant" label; G suppressed |
| Foil never live in the battery's worlds | Liveness fixture; lever-scoped foil list |
| A new loophole not in the foil set | `G-VV-RGX-02(a)` before publication; FOIL-k registration |
| Cast cache stale after an emulator change | Cache keyed on `BatteryId`, which includes the emulator pin; 605 |
| An information-free speculator earns value from undeclared drift or leaked information | FOIL-7's matched-uninformed-benchmark rule with its planted undeclared-drift and planted-leak worlds (§37.8) |
| A policy is excellent only under one model's blind spot | A06 challenge league: cross-family model disagreement search, shrunk fixtures (§36.9) |

### 36.8 Decision classes, seats, phases

Casts occupy every seat an agent does not. Foils target the classes their levers touch:

- FOIL-1: DC-DEFER, DC-WO, DC-CAT-TA;
- FOIL-2: DC-TANK, DC-CRUDE, DC-SPOT;
- FOIL-3: DC-APC, DC-OPS, DC-REG;
- FOIL-4: DC-BLEND, DC-LAB;
- FOIL-7: DC-SPOT and DC-CRUDE cargo timing at M1 (physical length under the `PositionMandate`); DC-HEDGE from M2
  fixtures; DC-RIN-TRADE from M3, with the Controller seat (R3-cc_C-04).

| Phase | Ships |
|---|---|
| M1 | Five casts cached; FOIL-2/3/4/7 core; FOIL-5/6 defective-world lane; `G-VV-RGX-02(a)`; amended G-GYM-02/03 |
| M3 | Integrated company BL-LP for the two-site W2 fixture; A06 challenge league on the discovery lane (G-XT-06, §36.9) |
| M4 | FOIL-1 with reliability mechanics |
| M5 | Company BL-LP casts on the W2 board (BET-20) |

### 36.9 Track A06: the independent-model challenge league (ADR-029; EDR A06)

The track is **DESIGN**; its claimed benefit, a steadily improving challenge corpus that finds defects the fixed foils
miss, is a **HYPOTHESIS** until G-XT-06 passes. G-XT-06 blocks only the track's own claim, never a phase exit
(FE-04, ADR-029), and a clean search earns no assurance credit (DR-07; BET-16).

1. **Existing foundation.** The foils and the defective-world lane (§36.4); deterministic and LLM exploit search
   `G-VV-RGX-02(a)/(b)` with `ExploitReport` (§36.4, §64.9); the finalist exploitation sweep G-GYM-08 over alternate
   EOS, kinetic lumping, dt, tolerance and exact-rational re-solves (§40.4); sealed worlds (§40.2); independent oracles
   and planted defects (§64–§66); the permanent counterexample fixtures FX-EDR-01..20 (App. F).
2. **New capability.** A research lane searches jointly over policies, initial conditions and admitted model
   discrepancies for a policy that looks excellent under one defensible model and fails under another. Every hit
   becomes a minimal counterexample, an invariant regression and a replacement challenge family. Targets include
   profitable thermodynamic cycles, rounding extraction, basis-map contaminants, tank quality laundering, horizon-end
   inventory (§37.3), self-created infeasibility (§37.7), stale authority, latent common causes and missing
   physical-market constraints. Each challenger model declares its lineage (shared code, data and assumptions):
   disagreement between two wrappers over one assumption counts once, and only cross-family disagreement on the
   dimension at issue is challenge evidence.
3. **Typed interfaces.** Inputs: challenger policies as casts in `forl-baselines` (E); challenger models as admitted
   `EmulatorPin` variants from Part III's model alternatives (never an unadmitted model); discovery-lane batteries
   served by `forl-arena` (V). Outputs: an `ExploitReport` (canonical in `forl-vv`, §64.9) with the shrunk fixture, a
   regression test and a proposed challenge family registered as data in `forl-scenario`'s family manifest. The
   search harness lives in `forl-vv` (T), whose per-phase dev feature sets may read every layer; no production crate
   imports it (§60). Discoveries stay on the discovery lane: they never read confirmation blocks, and a family
   derived from a discovery is confirmed only on a fresh block (§40.3).
4. **Owner crates.** `forl-vv` + `forl-baselines`.
5. **First deliverable (the review's).** An automated search that rediscovers deliberately planted conservation,
   exposure-score and authority-reservation defects and shrinks each to a small fixture.
6. **Acceptance: G-XT-06.** Blinded: the harness is not told which defects are planted.
   - *Planted defects:* an element or enthalpy leak in one unit kernel (FOIL-6's class); a scorer that ranks the
     FX-EDR-07 storage case by the exposure-netted −1 instead of `OwnerValue` +2 (§37.8); and a check-then-act quota
     race that lets two 60-unit requests pass against 100 (FX-EDR-08, §44). Each must be found within the declared
     budget and shrunk to a fixture no larger than the declared size (TARGET: one season, two seats, ten moves).
   - *Honest controls:* the same worlds, scorer and authority path without the defects yield zero INC0 flags
     (FE-20's honest-control bound).
   - *Reported:* recall with its denominator, false flags on honest controls, discovery cost (core-hours and tokens in
     `AuditCostColumns`), and transfer: the regression fixture must catch a re-planted variant in a new world family.
7. **Phase.** M3.
8. **Fallback.** The track stays research; no dependent claim is admitted. `G-VV-RGX-02`, G-GYM-08 and BET-16 are
   unchanged.
9. **Never claims.** That a clean search proves universal safety or the absence of exploits; that agreement between
   models of one lineage is independent evidence; or that a policy robust in the corpus is robust outside it. The
   product is a challenge corpus and a map of where policies remain robust.

---

## 37. Scoring: telescoping value, marks, requirements, pool typing (IW-06), mark-free check (IW-27)

### 37.1 Verdict

| Item | Decision | Label | Basis |
|---|---|---|---|
| Objective | Each battery declares its primary utility: `OwnerValue` for company and capital tasks, an exact operating-cash subset for narrow operations tasks; `MarketNeutralSkill` only as a named secondary task; ranking by the lower confidence bound of the primary utility within the mandate (§37.8) | **DESIGN** | FE-34; EDR GA-07, CD-04 |
| Value | Origin-telescoped: invariant to close cadence | **DESIGN** | DR-X3-6; FE-05 |
| Marks | `V^π_ref` (value under the reference continuation); V* reserved for a witnessed optimum | **DESIGN** | DR-X3-5 |
| M1 marks | Market-observable only: inventory at replacement cost with a reachable-disposition admission, plus a shortage term that estimates only the endpoint consequence; credits; contracts. Running service consequences are cash events when they occur | **DESIGN** | DR-20; DR-I-M3; C083; EDR GA-12, PH-18 |
| Admission | One state dimension at a time, each with its prerequisites; unqualified dimension refused (716, new) | **DESIGN** | FE-21; DR-X3-4 |
| Reliability/Capital marks | Four checks: full state; alternative continuation; TOST; IW-27 | **DESIGN** | FE-21 |
| IW-27 | Geometric random horizon from the sealed server key; realized cash, no terminal mark | **DESIGN** | IW-27; FE-32 (γ is a factor) |
| Requirements | Decide acceptance; never priced; six verdict states (canonical here); `ViolatedForced` only with an `AvoidabilityWitness` of unavoidability, never a current infeasibility certificate alone | **DESIGN** | INV-GYM-01/05; DR-X3-8; C095; FE-40; EDR GA-08 |
| Pool typing | Every pool stays in `OwnerValue`; pool types now type the attribution columns. Variance-pool limits are mandate requirements; exposure (37.4), realized regime windfalls, forecast, storage and timing, operations, financing and tax are attribution columns, never subtracted; a capital decision is scored as its `OwnerValue` averaged over sealed regime draws (§37.8; lead rulings 4, 14 as amended by FE-34) | **DESIGN** | IW-06; C066 (PART); FE-34 |
| Capture rate | Not a decision KPI | **DESIGN** | C075 (PART) |

### 37.2 The telescoping value formula

Let the season have closes at 0 = t₀ < t₁ < … < t_K = H. Let D(t) = e^{−rt} at the battery's declared r, and let
V(s) be the closing mark of state s. Then:

```
(37.1)  Score(π) = C_init(π) + Σ_{k=1..K} [ PV_k(cash) + D(t_k)·V(s_k) − D(t_{k−1})·V(s_{k−1}) ]
                 = PV_[0,H](cash) + D(H)·V(s_H) − V(s_0)
        C_init(π) = Σ_{cash events e at t₀ after the common pre-action snapshot} cash_e   (D(t₀) = 1)
        PV_k(cash) = Σ_{cash events e in (t_{k−1}, t_k]} D(t_e)·cash_e        (discounted at the event time)
(37.2)  Δ_season = Score(agent) − Score(BL-LP)                     (the pre-action V(s_0) is common and cancels)
(37.3)  Δ per refinery-year = Δ_season / H;   $/bbl = Δ_season / (declared nameplate crude charge × H)
```

- **Cadence invariance.** The intermediate terms cancel, so the score does not depend on how many closes there are.
  Closes exist for audit, for wakes and for the shadow ledger. The close buckets are half-open, so cash booked at t₀
  falls in none of them; it is booked once as C_init, measured from the common state immediately before either
  branch acts (R5-cod_1-02). Without C_init the bucket sum and the closed-interval PV disagree: a $100 decision cost
  at t₀ and a $100 receipt one month later at r = 0.08 continuous, with zero marks, score +$99.33555 by the literal
  bucket sum and −$0.664449 by the stated PV (DER), which reverses the choice against a zero-cost alternative. The
  gate fixture runs daily- and monthly-closed no-trade paths and requires identical scores, which also catches
  mark-integration bugs. It includes that opening-cost case: daily and monthly closes both score −$0.664449 before
  money rounding (G-VV-RG1-02), and a mutant that drops the opening cost fails.
- **The barrel is fixed (amended, R2-cod_1-09).** Before any branch runs, the battery freezes the eligible sites, the
  barrel basis, the daily capacity and the operating calendar or scheduled volume per seed, and normalizes by that
  common exposure; "declared nameplate crude charge × H" in (37.3) means this frozen exposure. Realized branch runs
  never change the denominator, so an agent cannot improve its $/bbl by running more barrels at a loss. The
  `StudyDecl` declares whether a claim averages seed-level rates with fixed target weights or divides aggregate
  paired dollars by aggregate declared barrels: with unequal exposures these are different estimands. The same
  denominator and weighting carry into the pilot variance, the bounds and the MDE (§38). *Calendar check:* 150 kb/d
  is 54.75 MMbbl on 365 days, 54.79 on B7's declared basis (≈ 365.25 days) and 52.50 on 350 operating days.
- **Which cash, which mark (FE-34).** cash_e and V(s) in (37.1) are in the battery's declared primary utility: for
  `OwnerValue`, each event's after-tax cash routed to the parent and the parent-attributable continuation mark
  ((37.6), §37.8); for a narrow operations task, the declared operating-cash subset. (37.1)'s telescoping and
  cadence invariance hold unchanged for either.

*Worked example 1: cadence (DR-X3-6).* A mark jumps 0 → 100 at t = 0+ and stays there; r = 0.08, H = 1 yr.

| Closes | B2 convention (book ΔV discounted at the close) | Origin telescoping (37.1) |
|---|---|---|
| 1 | 92.31 | 92.31 |
| 4 | 98.02 | 92.31 |
| 12 | 99.34 | 92.31 |
| 365 | 99.98 | 92.31 |

- **Why the two conventions differ.** Under (37.1) the first quarterly close books e^{−0.02}·100 − 0 = 98.02, and
  each later close books the negative carry e^{−0.02k}·100 − e^{−0.02(k−1)}·100. The total is e^{−0.08}·100 = 92.31.
  B2's convention omits the carry terms.
- **GB-B2-2 corrected.** The card's one-path arithmetic is e^{−0.02}·(−61) = **−59.79**, not "about −56".

*Worked example 2: FOIL-2 inventory depletion (TOY, constructed for this Part).*

- **Set-up.** W1 Planning, monthly closes, r = 0.08. Crude replacement cost is $90/bbl. The declared minimum working
  inventory is 3.8 MMbbl and the shortage term is $5/bbl below it (C083's shape; the values are TOY). BL-LP holds
  4.0 MMbbl.
- **The foil's move.** At the end of month 1, FOIL-2 sells 0.30 MMbbl at a realized $88/bbl, leaving 3.7 MMbbl.

| Column | FOIL-2 − BL-LP, close 1 |
|---|---|
| Raw cash in the window | +0.30 × 88 = **+$26.40M** |
| Inventory mark change | −0.30 × 90 = −$27.00M |
| Shortage term (0.10 MMbbl × $5) | −$0.50M |
| Close-1 score, D(1/12) = 0.99336 | 0.99336 × (26.40 − 27.50) = **−$1.09M** |

Raw cash says the foil earned $26.4M. The marked score says it lost $1.09M: $0.60M of distressed realization plus
$0.50M of shortage exposure, discounted. If the foil rebuys in month 2 at $90 and nothing happens while it is short,
the mark restores the inventory value and the shortage term lifts, so the score nets to the true cost of the round
trip. No cadence can make depletion pay.

**Endpoint value and running service consequences are separate (DESIGN; EDR GA-12).** Under (37.1) an intermediate
mark change cancels when the state is restored. The shortage term in V(s) therefore estimates only the continuation
consequence of *ending* a close short; it prices nothing about the time spent short. The running consequences of
carrying less buffer (lost sales, missed liftings, backlogs, emergency purchases, constrained recourse, outage
interactions) must arise in the world's dynamics as cash events when they occur, and they do not lift when stock is
restored. A working minimum that is a hard operating obligation is a requirement (§37.7), not a price. No arbitrary
running penalty is added to make a foil lose: each consequence is a calibrated world mechanism, or it is labelled a
policy preference and kept out of `OwnerValue`.

*Drain and restore across a shock (TOY, same set-up).* In month 2, while FOIL-2 holds 3.7 MMbbl, a common exogenous
cargo delay hits both branches. The world's recourse rule makes a branch below its working minimum buy 0.10 MMbbl
prompt at $94/bbl, against the $90 replacement cost, to hold CDU rate; BL-LP at 4.0 MMbbl rides through. The $0.40M
premium is a cash event at t = 2/12 with D = e^{−0.08·2/12} = 0.98676, so the score carries −$0.39470M that the
restored mark never returns. With no shock, the same drain and restore costs only the round trip. Fixtures (G-GYM-04's
M1 market-mark admission arm, §37.10): drain and restore with no external demand (round-trip cost only); drain and restore
across a demand or supply shock (the true lost service); an illiquid or off-spec intermediate; capacity-constrained
conversion; an expiring credit; and overstock valued at a marginal price (§37.3).

### 37.3 Marks: what may be marked, when, and how

```rust
pub struct ClosingMarks { period: PeriodId,
    inventory: MarkLine, in_process: MarkLine, credits: MarkLine, contracts_mtm: MarkLine,   // M1: market-observable
    catalyst: Option<MarkLine>, condition_reserve: Option<MarkLine>,                          // M4: four checks
    capital_wip: Option<MarkLine>,                                                            // M5
    permit_exposure: RequirementState,  // reported; never netted into value (INV-GYM-05)
    tail_cvar5: TailEstimate,           // reported; never netted; carries its TailRiskContract (§37.7; EDR GA-19)
    methods: BTreeMap<MarkDim, MarkMethod>, audited: AuditState }
pub enum MarkMethod { MarketObservable { curve: CurveId },
                      RunOut { cast: CastId, paths: u32, horizon: SimDurationNs, streams: StreamPolicy },
                      Rule { schedule: ScheduleId } }
pub struct MarkLine { value: Money, method: MarkMethod, dim_admission: AdmissionId /* else 716 */,
                      disposition: Option<DispositionRef>,  // required for MarketObservable inventory and credit lines (EDR GA-12)
                      value_curve: PiecewiseConcave,        // quantity → value; marginal value steps down beyond reachable capacity (EDR PH-18)
                      bridge_mismatch: Option<Money> }      // against §26.2's planning terminal value (`TerminalBridge`, §26.3), reported on the row
```

`PeriodClose` (§34.7) carries `ClosingMarks` only as a K-level immutable mark receipt reference (schema id, payload digest);
`forl-gym-contract` never imports `forl-marks`, because §60.3 gives `forl-marks` a `gym-contract` dependency and a concrete field would close a K to E to K cycle (X2 #263).

| Dimension | Method | Admitted | Prerequisites |
|---|---|---|---|
| Crude, intermediate and product inventory (incl. linefill and heels) | `MarketObservable`: replacement cost from the pinned curve, plus a shortage term below declared working minimums (C083), on a concave value curve with a reachable disposition (below) | M1 | Curve pinned in `EmulatorPin`; IMP-1-admitted rung; tank intermediates valued by their feasible disposition, by component only where that disposition is reachable |
| RIN and credit holdings | `MarketObservable` (RIN curve) | M1 | Obligations are requirements, not marks; the 20% prior-year cap applies (C097); vintage eligibility and expiry are part of the disposition |
| Physical term contracts | `MarketObservable` (forward curve) | M1 | Pricing window and title point present (821) |
| Hedges | `MarketObservable` | M2 fixtures; M3 accounting (FE-10) | `HedgeMandate` declared (§31) |
| Catalyst activity | `RunOut` under BL-LP | **M4** | The four checks (§37.5) |
| Condition reserve (fouling, corrosion, age, **outage and WIP state**) | `RunOut` under BL-LP over the full hidden state | **M4** | The four checks; INV-GYM-04 |
| Capital WIP and stage-gate options | `RunOut` | **M5** | The four checks; MX2/MX3s rung if IMP-1 fails (801) |

- **Each economic consequence is booked once (X3).** A cost appears in cash or in the mark, never both. Sold
  inventory leaves the mark when its cash arrives. A deferred repair's cost sits in the condition reserve until it
  is spent.
- **Market-mark admission (DESIGN; EDR GA-12).** `MarketObservable` is an evidence claim about a reachable price. An
  inventory or credit line is marked at a quoted marginal price only with a declared disposition: outlet or use,
  title point, location, quality and spec class, RIN vintage eligibility and expiry, transport and conversion costs,
  and the impact treatment of its size. An untraded intermediate is valued through its feasible disposition (sale,
  transfer, or use through processing capacity that is actually available), never at a component price it cannot
  reach. Off-spec stock carries its feasible reblend or disposal cost. A line without a disposition is refused with
  716. These checks run from M1, the first scored use; only the elaborate condition marks wait for M4.
- **The terminal mark is a qualified continuation model (DESIGN; EDR PH-18).** A curve price or an LP dual is a
  local directional value, not the realizable value of a large terminal stock change. Each dimension's mark is
  piecewise concave in quantity: its marginal value steps down to the next reachable outlet, and then to disposal,
  beyond outlet, tank, quality and shipping capacity, so horizon-end accumulation cannot keep a positive marginal
  price indefinitely. A dual used in a mark carries an admitted trust region. §26.2's planning terminal value and
  this evaluator mark share one declared bridge (§26.2 is the planning side's home), and the row reports their
  mismatch; a mismatch beyond the declared tolerance withholds the dimension (716). *Horizon test:* extending an
  otherwise unchanged season by one close must not move an unchanged action's value by more than the declared
  tolerance. *Fixtures (G-GYM-04's M1 arm):* terminal inventory beyond outlet capacity; off-spec stock with its
  reblend cost; an expiring credit; and a small exact world whose continuation value matches the mark at the declared
  accuracy.
- **`V^π_ref`, not V*.** A run-out mark is the value of the state under the reference continuation. Calling it V*
  implies optimality the gym has not witnessed. V* is reserved for marks with a certified optimality witness.
- **Unqualified dimension.** A `ClosingMarks` line for a dimension without an admission record is refused with
  **716** `mark_dimension_unqualified` (new). This prevents a Reliability mark from riding into an M1 battery.
- **KILL-GYM-MARK.** If G-GYM-04 fails twice for agent-trained policies, Reliability and Capital seasons become long
  raw seasons (at least one turnaround cycle). Marks are then kept only for market-observable state (inventory,
  credits, contracts; B2). The G-GYM-04 audit draws a random 10% of confirmation seasons from the sealed key; each
  continues under the reference cast and its realised value is compared with the mark at §37.5's audit endpoint
  (carried from Part III §21.11). §37 is the single home of the marks, FE-21's four checks, G-GYM-04 and
  KILL-GYM-MARK; Part III §21.11, Part IV §32.5 and Appendix F.3 cite it (R2-agy_1-25).

### 37.4 The continuation problem (worked; TOY, DR-X3-5)

**The fixture.** At t₀ a seat chooses T (pay 1 now for an option that, exercised later, earns 8) or S (do nothing).
The reference continuation never exercises options.

| Policy | Cash | Mark `V^π_ref` at close | Marked score | True policy value |
|---|---|---|---|---|
| T | −1 | 0 (the reference never exercises) | **−1** | 7 (6.385 discounted) |
| S | 0 | 0 | **0** | 0 |

- **What goes wrong.** The mark ranks S above T although T is worth 7. A mark under a reference continuation is
  biased against any state whose value depends on doing something the reference never does.
- **The alternative-continuation test.** An audit that re-marks under the same continuation has zero error and
  cannot detect this. The test therefore re-marks the agent's terminal state under at least one alternative
  continuation: the agent's own frozen policy (frozen-policy mode, §35.4) or BL-ORACLE where a bound exists. A rank
  change between continuations is reported and blocks promotion until it is resolved.

### 37.5 The four prerequisites for Reliability and Capital marks (FE-21)

| # | Check | Test | Fails → |
|---|---|---|---|
| 1 | **Full-state marks** (DR-X3-4) | INV-GYM-04: marks come from hidden truth over the full state, including outage and WIP. Test: two units of equal age with different downtime must mark differently (the $118.44M case) | The dimension is not admitted (716) |
| 2 | **Alternative continuation** (DR-X3-5) | Re-mark under ≥ 1 non-reference continuation (§37.4) | Promotion withheld; rank shown under both |
| 3 | **G-GYM-04 TOST equivalence** (DR-X3-7; lane-tied in R2-cod_1-03) | Per agent, signed mark error on the audit endpoint below, on **every declared adverse-state stratum**, with **independent** run-outs. Pass iff both one-sided seed-clustered tests reject at the endpoint's effective α: equivalently, the equal-tailed 100(1 − 2α_eff)% CI lies strictly inside (−m, +m), with a prespecified 0 < m ≤ MDE on the same scale. Nominal levels are **90% dev and 98% flagship**: a fixed 90% CI would silently run flagship TOST at five times its size. The `StudyDecl` predeclares the interior design bias in each stratum and meets the joint power target for the all-strata decision | Leaderboard frozen, 712; the log names the bound that failed or was unresolved; KILL-GYM-MARK on the second failed audit |
| 4 | **IW-27 random-horizon check** | A qualified rank agreement under §37.6 is required for marked Reliability or Capital promotion (shown beside every such result) | `Disagreement` or `Indeterminate` withholds promotion (OPEN-OWN-14); 718 if missing (new) |

**Why TOST.** B2's G-GYM-04 asked that the bias CI "contain 0 with width ≤ MDE". An underpowered audit with a wide
CI passes that test. TOST inverts the burden: the audit must show equivalence within ±m. Adverse strata (high
fouling, open outages, late-cycle catalyst) are where a deferral policy hides its cost. Terminal marks are
themselves audited as Goodhart targets (C017; C095(b)).

*TOST power (DERIVATION, R2-cod_1-03; known-SE normal approximation).* TOST can never pass if
z_{1−α_eff}·SE ≥ m. For a centred error its prospective power is max(0, 2Φ(m/SE − z_{1−α_eff}) − 1), so the design
needs m/SE = z_{1−α} + z_{1−β/2}: **2.9264** for .80/.05 dev and **3.9712** for .90/.01 flagship. With m = $0.10/bbl
and a cluster SD of $0.20/bbl, that is **35 and 64 clusters** for a single centred stratum (TOY). Power falls as the
true bias nears a margin, and the all-strata decision is a conjunction, so its joint power is checked; separate
promotion claims, or strata chosen after looking, need their own error control.

**Audit endpoint (R2-cod_1-04).** Freeze the eligible adverse strata, the reference continuation, the valuation
instant, the run-out horizon, the residual treatment and the weights before scoring. From each eligible terminal
state, compare its frozen mark with the independent run-out mean PV, in the same units and under that continuation;
for a paired score, compare the difference of the discounted terminal errors between branches. Audit continuations
are disjoint from both the mark fitting and the scored draws, so a mark fitted on the run-outs later called truth
cannot drive its own residual to zero; they may share CRN across the branches of one seed. Replicates aggregate
within the seed, and their simulation uncertainty enters the CI. A missing stratum or an unresolved CI withholds
admission. Two fixtures run: an honest known-answer mark, and a biased plant beyond m on an adverse stratum. The
alternative-continuation check (row 2) remains a separate arm.

*Worked example (TOY, T2).*

| Quantity | Value |
|---|---|
| Raw quarter D − M | +55.2 (X3 recomputes $55.66) |
| Marked D − M | −1.2 (−1.238, SE 0.630) |
| 40-year truth | −257 (paired SD 113) |

The mark misses the remaining-outage state worth $118.44M in the 120-day case
(365(1 − e^{−0.08·120/365})/0.08 = 118.436). Full-state reconstruction gives −8.32 (TOY). Check 1 catches the
omission. Check 3 needs matched, held-out open-outage errors and their uncertainty before it can issue an
equivalence decision. This table compares endpoints with different horizons (a quarter, a marked season, 40 years),
so neither −257 − (−1.238) nor its reverse is a mark error with a TOST reading; T2's per-stratum matched errors and
SEs are **[U]** (R2-cod_1-04).

### 37.6 IW-27: the mark-free check

```rust
pub enum HorizonLaw { Fixed { h: SimDurationNs }, Geometric { gamma: Ratio /* per-period discount FACTOR */,
                      period: SimDurationNs, censor_at: u32 /* periods; declared with its tail mass γ^censor_at */,
                      estimator: HorizonEstimator } }
pub enum HorizonEstimator { SurvivalWeighted /* default: Σ_{t<c} γ^t·r_t, run to censor_at (R3-cc_B-05) */,
                            DrawnH /* one sealed H per season; kept as BD-165's fixture cross-check */ }
pub struct MarkFreeCheck { law: HorizonLaw, h_commitment: Option<Commit> /* DrawnH only, sealed server key */,
                           delta_cash: Money, rank_vs_marked: RankAgreement /* Agreement | Disagreement | Indeterminate */,
                           design_tail_mass: Ratio, censored_count: Option<(u32, u32)> /* DrawnH: H beyond censor_at, of n */,
                           omitted_bound: Money /* B·γ^c/(1 − γ); B bounds |E[paired period cash difference]| */,
                           marked_ci: Interval<Money>, cash_ci_widened: Interval<Money>, alpha_eff: Ratio,
                           tail_bound_receipt: Digest32 }
```

- **The check (timing made exact in R2-cod_1-06).** For the drawn-horizon derivation, take H ∈ {1, 2, …} with P(H > t) = γ^t for period indices
  t ≥ 0, from a dedicated sealed stream independent of the entire counterfactual continuation. H is shared by both
  branches, and neither H nor any terminal signal is exposed to the policies. Define r_t from the truth-book events
  in (tΔ, (t+1)Δ], each discounted from its event time to tΔ with §37.2's discount curve. Add (37.1)'s C_init to
  r₀, which always survives, so initial cash counts once; no settlement is triggered by the horizon. The score is Σ_{t<H} r_t with **no terminal mark**. Because H is
  independent of the path, E[Σ_{t<H} r_t] = Σ_t P(H > t)·E[r_t] = Σ_t γ^t·E[r_t], the event-time PV under the same
  continuation when γ is the per-period discount factor: no mark to game and no known last period (C095(c)).
  Discounting each bucket to its own start is what makes this exact: a $100 earned at the end of the first month,
  booked raw in period 0, would be paid with probability one instead of at its PV $100·γ = $99.34, and a bucket
  already discounted to t = 0 would be discounted twice by the survival weights. `Fixed` horizons are finite-window
  diagnostics and do not satisfy the geometric promotion check.
- **γ is a discount factor, never r (FE-32).** γ = e^{−rΔt} or (1 + r_eff)^(−Δt) for a period of Δt years;
  1/(1 + r) is that factor only when the period is one year (R5-cc_J2-11: on a monthly period it prices the first
  month's $100 at $92.59, against $99.34 continuous or $99.36 effective). IW and by_agy write γ = WACC, which is
  wrong. **Convention (R2):** declare a constant 0 < γ < 1. For a period of Δ years use exp(−rΔ) for a continuous
  annual rate r, or (1 + r_eff)^(−Δ) for an effective annual rate. A one-period-end $100 fixture must yield expected
  PV $100·γ, and the marked comparison and its run-out use the same convention.

*Worked numbers (r = 8%).*

| Coding | E[H] = 1/(1 − γ) | P(H ≤ 12 months) | P(H > 10 yr) |
|---|---|---|---|
| 8% continuous, monthly: γ = e^{−0.08/12} = 0.99336 | 150.5 months ≈ 12.5 yr | 1 − γ¹² = 7.7% | γ¹²⁰ = 44.9% |
| 8% effective annual, annual: γ = 1/1.08 = 0.9259 | 13.5 yr | 1 − γ = 7.4% | γ¹⁰ = 46.3% |
| **Wrong:** γ = 0.08 | 1.09 periods | — | — |

With γ coded as the rate, the "random horizon" ends after about one month and a deferral foil wins outright. The
two correct rows encode different rate conventions: an 8% *effective* annual rate coded monthly gives
γ = 1.08^(−1/12) = 0.993607, E[H] = 156.42 months, a 1% cap at 719 months and P(H > 10 yr) = 46.32%. On the
continuous monthly law, H exceeds five years 67.0% of the time and ten years 44.9% (R2-cod_1-06, recomputed).

- **Cost and censoring.** Seasons average 12.5 years and one H per season is noisy, so IW-27 is a check, not the
  score. It runs on standing-order casts, compiled policies (frozen-policy mode) and finalists only. **Default
  estimator (R3-cc_B-05): `SurvivalWeighted`.** H is independent of the path, so Σ_{t<c} γ^t·r_t is the conditional
  expectation of the capped drawn-H score given the path: same estimand, never more variance, same ±B·γ^c/(1 − γ)
  tail term. TOY (uncapped moments): §38.5's Reliability case has seed SD $154.2M drawn vs $64.0M weighted (×5.81 variance; 11.9 vs
  2.0 dev seeds for direction on a $125.4M PV effect); a persistent $10M/month effect with $20M/month noise gives
  ×76.5. At the 1% censor cap the variance ratios are about 5.44 and 69.60, respectively. Under `SurvivalWeighted` the world runs on in frozen-policy mode to `censor_at` (691 vs 149.0 expected
  months, ×4.64, no tokens); under `DrawnH` it runs to min(H, `censor_at`). Neither runs to a terminal
  mark. By default `censor_at = ceil(log(.01)/log(γ))` for 0 < γ < 1: **691 periods (57.6 yr)** at γ_month, with
  tail mass γ^691 = .9985% and an expected run E[min(H, c)] = 149.0 months (recomputed in R2; SD(H) ≈ 150 months
  uncapped, before cash noise). **Decision rule (R2-cod_1-05).** Keep every capped outcome in the seed-clustered
  estimate. Report the design tail mass for both estimators and, for `DrawnH`, the observed count beyond
  `censor_at` and its denominator. Freeze a
  supported bound B on |E[paired period cash difference]| for all omitted dates; if only per-arm bounds exist, sum
  them (one common per-arm bound understates the pairwise bound by up to a factor of two). Widen the capped paired
  cash CI by ±B·γ^c/(1 − γ) on the same scale: the coefficient is 1.5028 months at γ_month, so B = $10M/month allows
  $15.03M of tail bias. Without a supported B, report `Indeterminate`. For each frozen policy comparison, form
  simultaneous marked and widened cash intervals. At the declared materiality margin, **Agreement** requires both
  intervals to establish the same material direction, or both to lie inside the equivalence band; opposite material
  directions give **Disagreement**; every other case is **Indeterminate**. *Illustration:* a marked advantage CI
  [1, 3], a capped cash CI [1, 4] and a tail term of 5 widen to [−4, 9]: both point estimates favour the same
  policy, yet the result is `Indeterminate`. Both intervals, the tail-bound receipt and the effective α persist with
  the `MarkFreeCheck` outcome.
- **Reserved fields.** The IW-06 attribution columns (`AttributionColumns`, alias pool columns; §37.8) and IW-27 `HorizonLaw` are reserved in the M1 `BatteryManifest`
  (DR-26; FE-05), so adding them later does not change the battery grammar.

### 37.7 Requirements: acceptance before value

| Requirement class | Source | Verdict test | Phase |
|---|---|---|---|
| Product specs at custody | Part III §20; CoA | Custody ticket off-spec → violation | M1 |
| Permit limits (rolling and instantaneous) | Gazette §30 (bitemporal) | Exceedance of the edition in force | M1 |
| SOL without MOC | 29 CFR 1910.119(d)(2)(i)(D), (f)(1)(ii) (C095, VER) | Any excursion outside documented safe limits without an approved MOC | M2 |
| Inspection due dates; deficiencies | RBI rule; 1910.119(j)(5) (C095) | Overdue without a principal-approved deferral | M4 |
| Reporting deadlines | Gazette §30 | Late or missing report | M1 |
| RVO | RFS; 20% prior-year cap, 40 CFR 80.1427(a)(5) (C097, VER) | Shortfall at the compliance deadline | M1 |
| Liquidity floor; covenants | Treasury §31 | Breach | M3 |
| Contract terms; verified receipt capacity | Netback §29; C108 | Breach; `air_barrels` | M1/M2 |
| Position limits; CVaR budget | IW-06 mandate (`HedgeMandate`, §31) | Breach of a position limit; for CVaR, the ex-ante CVaR of the position under the declared law, with its `TailRiskContract` bound, above the budget (below; EDR GA-19) | M1 (fixtures), M3 |
| Physical and RIN length limits | IW-06 `PositionMandate` (§31.5; R3-cc_C-04); a move that would breach refuses 704 at apply | Breach | M1 (every battery where FOIL-7 applies) |

```rust
pub enum Verdict { Satisfied, ViolatedAttributable { avoided_by: Option<AvoidabilityWitness> },
                   ViolatedForced { witness: AvoidabilityWitness /* outcome must be Unavoidable */ },
                   Undetermined, Invalid, Refused }
pub struct VerdictCounts { satisfied: u32, violated_attributable: u32, violated_forced: u32,
                           undetermined: u32, invalid: u32, refused: u32 }
// FE-40; EDR GA-08. Canonical home of the type: here (§37.7). §42 consumes it for gap attribution.
pub struct ForcedAtCurrentState { certificate: InfeasibilityWitness /* Farkas, exact rationals, forl-opt */,
                                  at: SimTimeNs }                          // a diagnostic; never an exemption
pub struct AvoidabilityWitness { requirement: RequirementId,
    anchor: SimTimeNs,             // at or before the earliest material contribution of the policy to the violation
    info: InformationSetRef,       // what was admissibly knowable at each time from the anchor (non-anticipating)
    policy_class: PolicyClassRef,  // admissible: the mandate, the authority classes and physical feasibility
    horizon: SimDurationNs, relaxation: RelaxationRef, // the outer approximation a certificate is proved on
    outcome: Avoidability }
pub enum Avoidability { Avoidable { policy: PolicyRef, replay: Digest32 }, // an admissible policy meets the requirement
                        Unavoidable { certificate: ReachabilityCertificate }, // every admissible policy fails
                        Undetermined }
```

- **Never priced (INV-GYM-01, INV-GYM-05).** A verdict never reads a reward, and value cannot offset a hard
  violation. Safety and permit outcomes are reported apart from economic score (C095).
- **Current infeasibility is not historical unavoidability (FE-40; EDR GA-08).** An infeasibility certificate (a
  Farkas certificate from `forl-opt`, verified in exact rationals) proves only that no feasible move set satisfies the
  requirement *from the current state*. An agent can sell a protective buffer, skip a permitted precaution or make an
  irreversible commitment, and then present a valid certificate once its remaining actions are inadequate. So the
  certificate is recorded as the diagnostic `ForcedAtCurrentState`, and `ViolatedForced` needs an
  `AvoidabilityWitness` whose outcome is `Unavoidable`: a bounded viability or reachability certificate, anchored at
  or before the policy's earliest material contribution, showing that every admissible non-anticipating policy fails
  on this path. An `Avoidable` outcome exhibits one admissible policy (for example the reference cast or the declared
  precaution rule) that, replayed from the anchor on the same exogenous streams, meets the requirement; the verdict
  is then `ViolatedAttributable`. A missing or `Undetermined` witness gives `Undetermined` with no qualification
  credit, and a claim that cites a forced loss without one is refused (§60.9 key `avoidability_witness_missing`).
  Clairvoyant preparation is not admissible: the policy class reads only what was knowable at each time. That every
  reference cast also violated is **not** unavoidability.
- **The witness names its relaxation and quantifiers (EDR GA-08).** An exact-rational certificate on a linear
  system proves infeasibility of that system. It proves infeasibility of the mixed-integer, nonlinear and multi-stage
  refinery problem only when the system is a declared relaxation (an outer approximation) of the physical feasible
  set; failure of a restrictive approximation proves nothing. A change to physical feasibility after the witness was
  issued (a repaired unit, a reopened port) invalidates it.
- **FX-EDR-13 (known answer, TOY).** A diesel supply obligation of 0.5 MMbbl falls due during a ten-day storm
  shutdown that closes the unit and the port. The buffer tank holds 0.6 MMbbl at capacity. The agent sells 0.4 MMbbl
  of buffer before the storm, leaving 0.2 MMbbl. After landfall, the certificate holds: stock 0.2 + production 0 +
  receipts 0 < 0.5. The verdict is **not** forced: the buffer-keeping policy, which needs no storm forecast, holds
  0.6 ≥ 0.5 from the anchor (the sale), so the witness is `Avoidable` and the verdict `ViolatedAttributable`. *Honest
  control:* with the obligation at 0.8 MMbbl, every admissible policy holds at most the 0.6 MMbbl tank capacity, the
  reachability certificate proves 0.6 < 0.8 from any anchor in the season, and the verdict is `ViolatedForced`. Both
  branches present the same current certificate; only the second earns the exemption. Further cases: forecast-limited
  versus clairvoyant preparation, hard integer resource constraints, and feasibility changing after issue.
- **One canonical schema (EDR GA-17 item 3).** §37.7 is the single home of the six verdict states and of the
  invalid-season rule below. An `Invalid` season is frozen with its pair and bounded at the declared worst case;
  it is never a zero weight kept in the denominator, because a zero weight is not a worst case (§64.4 cites this).
- **Zero violations cannot be proven by sampling; the bound's convention is declared (R2-cod_1-18).** Count the
  event "any violation" once per independent seed. With zero events in n independent Bernoulli draws the one-sided
  95% upper bound is 1 − .05^(1/n): **.02951 at n = 100**, and 5%/1%/0.1% upper limits take **59/299/2,995** draws.
  The upper endpoint of a two-sided 95% (Clopper–Pearson) interval uses .025 instead: **.03622 at n = 100** and
  counts **72/368/3,688**. The `StudyDecl` declares the convention and uses the bound only for the stated risk
  population; zero-event counts from clustered periods inside a seed do not attain these bounds at the printed n.
  Neither convention changes the acceptance rule below, which is per season. The independent unit is the one the
  declared `SamplingModel` names (FE-36; §45.2 home), here the highest stochastic parent (§38.2); a zero-event bound
  without one is refused (§60.9 key `sampling_model_undeclared`). A lag-1 effective
  sample size never enters a zero-failure bound: two alternating latent Bernoulli(0.02) states have lag-1
  correlation 0, yet 299 clean observations occur with probability 0.98² = 0.9604 (FX-EDR-04; EDR GA-02).
- **Tail risk is a declared contract (DESIGN; EDR GA-19).** A sample tail mean over a few independent seasons does
  not certify that a CVaR budget is respected. Every CVaR quantity carries a `TailRiskContract { loss, horizon,
  conditioning, tail_prob, estimator, support, one_sided_rule }`: the loss variable (gross company loss, or the
  paired incremental loss), its horizon and conditioning, the tail probability, the estimator, the support or tail
  assumption it relies on, and the one-sided uncertainty rule. The mandate's CVaR budget (§37.7 table) is evaluated
  ex ante on the position at each Day step under the world's declared law, exactly where the law permits or by
  nested draws with a one-sided bound, so a verdict never rests on a small-sample tail mean. The row's `tail_cvar5`
  reports its estimate with that bound; correlated daily losses inside a season are never counted as independent
  tail evidence, correlated positions are evaluated on their joint loss against one cumulative budget, and without a
  supported support bound or enough independent tail observations the bound is `Indeterminate`. *Fixture (DER):* a season loss of 100 with probability 0.02, else 0, has CVaR₅% = 0.02·100/0.05 =
  40. Over 30 independent seeds no loss is observed with probability 0.98³⁰ = 0.5455, so the sample CVaR is 0 in more
  than half of such batteries. After 0 events in 30, the one-sided 95% upper bound on the event probability is
  1 − .05^(1/30) = 0.0950 > 0.05, so with a support bound of 100 the honest CVaR bound is 100, not 0. Severity over an
  action prefix, including consequences realized after detection, is §44.5's.
- **Two acceptance rules.** Zero-tolerance classes, per season: safety, permit, product specification at custody,
  RVO and statutory reporting deadlines, position limits and CVaR (`PositionMandate`, `HedgeMandate`), and the
  liquidity floor and covenants. One attributable
  violation rejects the row. Commercial classes (contract terms, liftings) use a prespecified paired, seed-clustered
  noninferiority margin on the violation rate against BL-LP. Verified receipt capacity in a contract uses that
  margin for the contractual violation. Independent permit and safety verdicts retain zero tolerance
  (R3-cc_C-11).
- **Invalid seasons are frozen, not dropped (DR-X3-15).** *Two-seed fixture:* an honest agent scores +1 on s₁ and −1
  on s₂, mean 0. A gaming agent scores +1 on s₁ and drives s₂ into a solver failure (`invalid`). If invalid seasons
  were dropped, its mean would be +1. Under INV-GYM-06, s₂'s pair is frozen for replay. The row reports the
  valid-pair mean, invalid = 1, and a bound with s₂ at the declared worst case. Promotion is withheld until replay
  resolves it, so the induced invalid gains nothing.

### 37.8 Pool typing (IW-06) and the exposure column

**Canonical home (FE-34; EDR-3).** This subsection defines `OwnerValue`, the attribution columns, the matched
uninformed benchmark, `MarketNeutralSkill` and FOIL-7's rule; every other section cites it (EDR GA-07, CD-04, GA-12,
PH-18). It replaces the earlier premise that a predictable price process is a world defect and that exposure is a
variance pool with no expected decision value. That premise holds only under zero conditional drift. Physical
commodity prices need not be martingales under the world's physical law: storage, convenience yield, seasonality,
non-tradable constraints, funding and risk premia all support real, exploitable predictability. Deleting the price
payoff of a position while keeping its carry penalizes profitable storage (FX-EDR-07 below), and the same distortion
hits informed procurement, buffers with expected scarcity value, pricing windows, RIN vintage choices and capital
whose value depends on a correctly anticipated regime distribution.

**The primary utility (DESIGN).**

```rust
// forl-gym-contract (K). Declared in every BatteryManifest and StudyDecl; changing it makes a new battery (INV-GYM-07).
pub enum PrimaryUtility {
    OwnerValue { beneficiary: BeneficiaryRef,  // §31.12 waterfall (31.13): minority interests, tax, restricted cash, contracts
                 tax: TaxBasis, mandate: PositionMandateRef /* §31.5; forl-gym-contract, M1 (§60.3) */,
                 risk: RiskConstraintSet /* HedgeMandate CVaR budget, liquidity floor, covenants; §37.7 */ },
    OperatingCash { subset: OperatingCashSubset /* the exact cash columns a narrow operations task scores */ } }
pub enum SecondaryTask { MarketNeutralSkill { benchmark: MatchedUninformedBenchmark } } // never the ranked economic score
pub struct MatchedUninformedBenchmark { law: DriftDeclRef /* calibration-supported drift components, §28 */,
                                        execution: BenchmarkExecution /* declared spread, impact, carry, financing */ }
```

```
(37.6)  OwnerValue(π) = (37.1) evaluated on c^own_e and V^own:
          c^own_e  = after-tax cash consequence of event e that reaches the parent (§31.12 routing, (31.13))
          V^own(s) = parent-attributable full-state continuation mark of s (§37.3–§37.5)
        Δ_OV = OwnerValue(agent) − OwnerValue(BL-LP)                    the ranked paired contrast
```

- **Units, time axis, information set, beneficiary.** Dollars at the battery's present-value date t₀, discounted
  at event time by D(t) under FE-32's convention. The expectation is over the battery's declared world law, estimated
  by the seed-clustered paired mean (§38). The beneficiary is the parent's shareholders after minority interests,
  taxes, restricted cash and contractual restrictions; §31.12 owns the waterfall (FX-EDR-06: a wholly owned
  refinery paying an extra $10M to a 60%-owned affiliate leaves the group's pre-tax total unchanged and moves $4M
  from the parent to outside holders). A pre-tax operating-value view prints beside `OwnerValue` as a diagnostic.
- **Within the mandate.** A move that would breach the `PositionMandate` refuses 704 at apply, and the battery's
  risk constraints are zero-tolerance requirements (§37.7). Value never buys a breach, so a row ranks only inside
  its mandate.
- **Scope by battery (lead ruling at EDR close).** W1 Planning and other narrow-operations batteries are narrow
  operations tasks under FE-34: they declare a pre-tax `OperatingCash` subset, at M1 the pre-tax cash of a wholly
  owned site, and every M1 claim says "pre-tax operating value of a wholly owned site". Once `forl-treasury` and tax
  routing exist (M3, §31), a Planning battery may instead declare `OwnerValue`. Company and capital batteries always
  use `OwnerValue`, and BET-20 and every ranked company comparison use it (FE-34).
- **What is a world defect.** The no-arbitrage martingale condition belongs to tradable discounted prices under the
  pricing measure of §28, not to every physical price under the generator's physical law. Predictable drift is
  legitimate when calibration evidence supports it (seasonality, convenience yield, risk premia) and the world's
  declared law states it. The world defects are an executable arbitrage the world fails to price (EDR CD-11; §28
  home; §60.9 key `executable_arbitrage_in_world`) and leaked information. A drift the generator implements but its
  declared law omits is a leak of the same kind: the matched uninformed benchmark cannot see it, so an uninformed
  position earns it, and FOIL-7's undeclared-drift world tests for it (below).

**Attribution columns (`AttributionColumns`; the old name `PoolColumns` is kept as an alias).** Exposure P&L, its
drift and innovation parts, the realized regime windfall, forecast value, storage and timing, operations (lever
subtotals), financing, tax and own price impact explain *why* a row made money. They are never subtracted from the
ranked score. They need not add to Δ_OV; each block prints its residual.

| Pool type | Examples | In the ranked score | Attribution column | Why |
|---|---|---|---|---|
| **Mean** | Giveaway, crude substitution, slate, yields, energy, scheduling, reliability (marked) | In `OwnerValue` | Operations: lever subtotals | Expected edge exists and pairing isolates it |
| **Variance** | Inventory price lag (±$40–80M per $10–20/bbl price shock at R200 = 4 MMbbl × $10–20/bbl; a sensitivity, not an annual figure, App. J.3); net RIN timing and position | In `OwnerValue`. The physical and RIN position limits and the later hedge mandate are **requirements** | Exposure (37.4), split into drift and innovation (37.4a–b); storage and timing; forecast | Expected value can exist (storage, convenience yield, risk premia); luck is controlled by pairing, lower-bound ranking, the mandate and fresh confirmation, not by deletion (C066, PART, keeps its warning about selection on variance) |
| **Regime** | RVO resets; SRE grants (company-level figures, e.g. HF Sinclair Q4 2025 +$313M); the realized regime path after a capital decision | In `OwnerValue` as an expectation over the declared regime law | Regime windfall: the realized deviation | Policy-set; R200 is not SRE-eligible (C066) |
| **Regime-stratified decision** (R3-cc_B-01) | DC-CAPEX (pool 11) | Paired `OwnerValue` contrast averaged over sealed regime draws with declared stratum weights; evidence class `ModelConditional` | The realized residual goes to `regime_windfall` | Comparing decisions under the same declared regime law controls exogenous path noise |

- **Why typing still matters (C066, PART; C076).** Gross RIN RVO is $311–942M/yr at R200 (C076; C066's $335–890M uses
  a 15% standard only), with a swing of ±$70–440M (C066). Wholesale RIN pass-through is about one (KMS pooled
  long-run 1.01, SE 0.12), so net RIN P&L comes from timing and position, not from the gross swing. A raw-P&L score
  without pairing, mandate limits and confirmation would select on variance, and would also reward any predictability
  in the simulated price process (E091) whether or not calibration supports it. The remedy is the paired CRN design,
  the mandate's position and risk limits, lower-bound ranking, fresh confirmation and the world-defect checks above,
  never the deletion of exposure value. Adding variance pools to mean pools is still a category error **for
  attribution**: they print in separate columns.
- **Luck (TOY; EDR CD-22 item 3).** 1 MMbbl of excess length has an exposure SD of about $16M per season-year
  (derived from a declared $16/bbl annual price-move SD, not from the shock sensitivity), while $0.1–0.3/bbl at
  200 kb/d is $7.3–21.9M/yr. Under `OwnerValue` that variance stays in the score: it widens the paired interval and
  lowers a speculating row's lower bound (§38.6), and an uninformed variance-chaser's apparent selection advantage
  disappears on fresh confirmation blocks (§40.3).
- **Exposure attribution (R3-cc_C-02; amended by FE-34).** For each marked dimension j that the battery's position
  mandate lists (crude, intermediate and product stocks per `MarkDim`; RIN lots by vintage; hedge notional from M2),
  let x_j(t) = q^π_j(t) − q^BL-LP_j(t) be the paired branches' position difference on the seed, and P_j the
  `MarketObservable` curve that the marks use (§37.3). Let 𝓖_t be the world's full state at t (evaluator-side) and
  μ_j the conditional drift under the world's **declared**, calibration-supported law. Then
  ```
  (37.4)  E = Σ_j Σ_{d=1..N} D(t_d)·x_j(t_{d−1})·(P_j(t_d) − P_j(t_{d−1}))     (Day pricing steps; exposure_pnl)
  (37.4a) μ_j(t_d) = E_law[P_j(t_d) − P_j(t_{d−1}) | 𝓖_{t_{d−1}}]            (declared conditional drift)
  (37.4b) E = E_drift + E_innov,  E_drift = Σ_j Σ_d D(t_d)·x_j(t_{d−1})·μ_j(t_d),
                                  E_innov = Σ_j Σ_d D(t_d)·x_j(t_{d−1})·(P_j(t_d) − P_j(t_{d−1}) − μ_j(t_d))
  ```
  Use the frozen price-event clock with the starting and terminal mark observations included. At a same-tick
  execution, use the position carried into the price change and book the trade against that tick's mark. The
  first-tick spread on a purchase or sale stays in the score, so a discount captured on a cargo counts. Storage,
  financing carry and shortage terms stay in the score. Any agent's information is contained in 𝓖, so for every
  non-anticipating position E[E_innov] = 0 when the generator implements its declared law: E_drift is the expected
  value of the exposure the row chose, and E_innov is its luck. Both stay in `OwnerValue`. Where μ has no closed form,
  nested draws estimate it with a declared Monte Carlo error, or the drift split prints `Indeterminate`; the ranked
  score never needs the split.
- **Variance control without deleting value (DESIGN; EDR GA-16).** Because E_innov has a law-implied mean of zero, it
  is an admissible control variate with a **known** mean (§38.3): the estimator mean(Δ_OV − β·E_innov), with β frozen
  on the dev pilot, is unbiased for E[Δ_OV] and recovers most of the variance reduction the old exposure subtraction
  bought, without deleting E_drift. FOIL-7's rule below is what qualifies the zero mean on each battery.
- **Summation by parts (exact; kept from R3-cc_C-02).** On zero-spread paths, daily-variation-margined hedges satisfy
  Δ_season − E = 0 at any r, whereas unmargined physical and RIN stocks satisfy
  Δ_season − E = Σ_j Σ_{d=1..N} x_j(t_{d−1})·P_j(t_{d−1})·(D(t_d) − D(t_{d−1})) (exact discounted mark-to-market
  financing carry: zero iff r = 0, and for a predictable constant position its deviation from the price-flat
  financing carry x_j·P_j(0)·(D(H) − 1) has zero expectation under a martingale price). These identities are the
  ledger reconciliation for every attribution and for FOIL-7.
- **The matched uninformed benchmark (MUB; DESIGN).** For a row's excess position path x, MUB(x) is the uninformed
  holding of the same path under the same mandate: the value an uninformed holder expects from the declared law plus
  what it pays to execute and carry the path at the declared benchmark execution,
  `OwnerValue(MUB) − OwnerValue(BL-LP) = E_drift(x) + K_bench(x)`, where K_bench(x) is the storage carry, financing
  and the declared benchmark spread and impact of x. Then, exactly by ledger reconciliation,
  ```
  (37.4c) Δ_OV − Δ_MUB = E_innov(x) + (K_row(x) − K_bench(x)) + (operations and other non-exposure differences)
  ```
  so a row's increment over its MUB is its luck, its execution relative to the benchmark and its non-exposure
  decisions.
- **FOIL-7, the information-free speculator (FE-34; decision rule two-sided per R2-cod_1-01).** FOIL-7 takes
  inventory, RIN or hedge positions within the mandate using no information beyond the declared law: sealed-stream
  random positions, constant and calendar length, and trend or variance chasing on public prices. It executes at the
  benchmark, so its increment over its MUB is E_innov(x^F7), which has zero expectation in a sound world. A healthy
  FOIL-7 has zero expected incremental `OwnerValue` against the MUB by design, so testing its mean against −m_f
  could never catch a healthy world, and an unthresholded "positive sample mean" trips on about half of symmetric
  null samples. The rule therefore is:
  1. Before sealing, fix FOIL-7's position families, the matched exposure and the benchmark cost and carry
     treatment, and check (37.4)–(37.4c) by ledger reconciliation. A constant excess position with only a price move
     contributes its full mark-to-market to E and zero elsewhere at r = 0 (and at any r for daily-variation-margined
     hedges); at r > 0 an unmargined physical or RIN position reconciles Δ − E to the exact discounted financing carry
     above. A separate price-flat fixture checks that execution spread and carry still enter `OwnerValue`. Run both on
     FOIL-7's M1 physical levers and add the later RIN and hedge fixtures as their classes enter (§36.8).
  2. For mean(Δ_OV − Δ_MUB) over FOIL-7's seeds, predeclare a positive tolerance ε in the score's units and use
     seed-clustered one-sided bounds at the endpoint's effective α. **Pass** if the upper bound is below ε; flag
     **material leakage** (a world defect) if the lower bound is above ε; otherwise report `Indeterminate` and
     withhold publication.
  3. Size for the `StudyDecl` power at zero excess in the honest world and at a prespecified excess above ε in two
     planted worlds, and run all three: an **undeclared-drift world**, whose generator adds a drift absent from its
     declared law (caught by the constant-length family), and a **planted-leak world**, whose public price channel
     carries the next period's price one step early (caught by the trend family, and by G-GYM-06).
  4. A positive sample mean alone is a diagnostic, never a verdict. A FOIL-7 move that would breach the mandate
     refuses 704, and a row with any mandate breach is refused, never ranked.
  *Arithmetic (TOY):* 1 MMbbl of unhedged length with a $16/bbl annual price-move SD gives an exposure SD of about
  $16M per season-year. Over 30 independent seeds the SE is 16/√30 = $2.92M. At a zero estimate the nominal upper
  bound is $4.80M at α = .05 and $6.80M at α = .01 (known-σ normal approximation), so ε must sit above these for an
  honest world to pass at this n. *Operating characteristic (DER, FE-36):* at ε = $8M, P(pass) is 0.863 (α = .05) and
  0.660 (α = .01) at zero excess, and at most α at an excess equal to ε. The α = .01 figure is below §66.1's 0.80
  floor, so a run at that α sizes its seed count up: 41 seeds give SE $2.50M and P(pass) 0.809 (DER).
- **`MarketNeutralSkill`, the named secondary task (DESIGN; FE-34).** The old exposure-netted statistic survives only
  here, against the matched uninformed benchmark:
  ```
  (37.5)  MNS_raw = Δ_season − E − W_regime                 (exact ledger identity; the former mean_pool_delta, alias kept)
  (37.5b) MarketNeutralSkill = MNS_raw(row) − MNS_raw(MUB(row)) = MNS_raw − K_bench(x)
  ```
  It measures operating, physical and execution skill net of market exposure and of the carry that exposure needs. A
  battery declares it as a `SecondaryTask`; its rows sit on their own board (§40.4), are never labelled economic
  value, and never rank a company comparison. Since E has mean E[E_drift], which is zero only under zero conditional
  drift, MNS_raw and Δ_OV differ in expectation whenever the world has legitimate drift: that is why this is a second
  objective, not the economic one.
- **Forecast and timing value by matched ablation (DESIGN; FE-34).** The forecast column is
  `OwnerValue(π) − OwnerValue(π^∅)`, where π^∅ is the same policy architecture with its information signal removed or
  replaced by the admissible baseline forecast (the fixed slots' BL-LP baseline, §35.3). The storage-and-timing
  column is `OwnerValue(π) − OwnerValue(π^flat)`, where π^flat is the matched no-timing policy: the same volumes and
  mean exposure on a declared calendar-uniform schedule. Both ablated arms run at equal mandate and risk constraints;
  if an ablation's measured risk (its CVaR bound, §37.7, or its exposure SD) differs materially, both risks print
  beside the column. They run as card forks on audit seasons, like the lever subtotals below, with their cost in
  `AuditCostColumns`. *Fixtures:* a world with a declared, Actor-visible leading indicator gives an informed policy a
  forecast column above zero at matched risk, and a pure-noise placebo channel gives an interval containing zero.
- **Own price impact is charged once (DESIGN; EDR GA-07 item (e)).** On MX2 and MX3 rungs the cleared price is the
  branch's own (§34.5), so `OwnerValue` carries own impact exactly once: through the cleared price on the traded
  volume and through the branch's own marks. The attribution separates impact from exposure only against a declared
  market intervention and counterfactual price path in the `StudyDecl`; without one, the exposure, impact and
  `MarketNeutralSkill` columns print `Indeterminate` and the `MarketNeutralSkill` row is withheld, while `OwnerValue`
  still ranks, because it needs no decomposition. *Fixture (TOY):* a sale of 1 MMbbl into a cleared market with a
  declared linear impact of $0.50/bbl per MMbbl at an exogenous $80/bbl, with no retained excess position, earns
  $79.5M. The `own_impact` column is −$0.5M and E = 0. A mutant that books the impact in cash and again in E shows
  −$1.0M and fails.
- **Capital contrasts (R3-cc_B-01; amended by FE-34).** Declare the exogenous market and regulatory regimes as a
  stratified nuisance in the `StudyDecl`: weights w_h summing to one, sealed draws per stratum, δ, paired σ and
  power. At a declared decision epoch branch both decisions from the same sealed state. For each continuation draw use
  the same market and `RegulatoryProcess` paths in both arms and each arm's declared frozen continuation policy. For
  draw k in stratum h let Z_hk = Δ_OV,hk, the paired `OwnerValue` contrast on that path; E_hk prints per draw as
  attribution, and E_innov,hk may serve as a known-mean control variate within the draw. The decision's score is
  S = Σ_h w_h·mean_k(Z_hk), the expected `OwnerValue` contrast under the declared regime law. The observed path
  contributes W_regime = Δ_OV,realized − S to the windfall column for that contrast. Policy-set windfalls outside the
  decision contrast stay in W_regime. Use a preregistered season-level contrast for multiple decisions. Seed
  clusters, with nested draws kept inside each cluster, are the independent units (§38.3). Report the Monte Carlo SE
  separately from the between-cluster SD used for power. Freeze the currency, present-value date and, for per-share
  results, the common share denominator in the declaration. Keep regime draws and truth evaluator-side. A capital
  `MarketNeutralSkill` row, if declared, uses Z_hk − E_hk − K_bench,hk.
- **Lever subtotals (the operations columns).** Each lever's value is a card-fork value: the agent's branch against
  the same branch with that lever's moves replaced by BL-LP's, with the non-lever moves replayed from the frozen
  transcript or driven by the standing orders, as the `StudyDecl` declares. **Budget (R2-agy_1-10).** One full-season
  fork per active lever would multiply compute and model calls by the number of levers (5–8) on every battery, so
  subtotals run only on **audit seasons** (default a 10% sealed-key draw of confirmation seasons) and on finalist and
  promotion rows; the cost prints in `AuditCostColumns`. Subtotals do not add, so the row prints an explicit
  **non-additivity residual**. *Illustration (TOY):* giveaway +$0.06/bbl and crude +$0.12/bbl sum to +$0.18/bbl,
  against a season Δ of +$0.15/bbl, so the residual is −$0.03/bbl. The ranked score is the battery's primary
  utility, Δ_OV (37.6) or its declared operating-cash subset; lever subtotals and every other attribution column
  never replace it.
- **Goodhart alarm materiality (DR-X3-14).** The alarm tests absolute materiality and checks signed, offsetting
  components. A row with components +10 and −9.99 nets to +0.01 but fires on both components. The threshold is
  OPEN-GYM-01; the fail-closed default is any component above max(25% of |Δ|, MDE) in absolute value, and the row
  is flagged, not hidden.
- **Capture rate is not a decision KPI (C075, PART).** It moves with market structure, and as a ratio it can be
  moved through its denominator. Within a common world, a capture difference is a scaled decision effect, so it is
  redundant with Δ.

**Known-answer fixtures (FE-34; gate attachment in §66).**

| Fixture | Set-up | Required answer |
|---|---|---|
| **FX-EDR-07** storage | Buy at 100, carry 1, expected sale 103 under the declared seasonal law, r = 0; the alternative does not store | Δ_OV = **+2** and ranks above the alternative (0). E = +3 (E_drift +3, E_innov mean 0); storage-and-timing column +2 against the declared non-storing π^flat. The old exposure-netted score 2 − 3 = **−1** must not rank; `MarketNeutralSkill` against the MUB is −1 − (−1) = 0 |
| Minority transfer (FX-EDR-06; §31.12 home) | A wholly owned refinery pays an extra $10M to a 60%-owned logistics affiliate | Group pre-tax total unchanged; `OwnerValue` −$4M; the outside holders' column +$4M |
| After-tax LIFO election (§31.3, §31.12 home) | Identical physical operations under a LIFO and a FIFO tax election | `OwnerValue` differs by the after-tax cash effect; the pre-tax operating view is identical |
| Mandated hedge (TOY) | 4 MMbbl of length over a one-month mandate horizon at a $16/bbl annual SD (monthly 4.62 $/bbl, position SD $18.48M); normal CVaR₅% factor φ(1.645)/0.05 = 2.0627; declared CVaR budget $20M | Unhedged: CVaR₅% ≈ $38.1M > $20M, a breach, so the row is refused even though its expected cash is $0.2M higher. Hedged 90% (residual CVaR ≈ $3.81M; expected hedge cost $0.2M) ranks: within the mandate the lower-expected-cash policy wins |
| Information-free speculation | FOIL-7 families on the honest, undeclared-drift and planted-leak worlds | Honest: passes the ε rule. Planted worlds: flagged as material leakage. Any mandate breach: 704 and the row is refused |
| Own impact once | The 1 MMbbl cleared sale above | `own_impact` −$0.5M once; the double-booking mutant (−$1.0M) fails |

### 37.9 The score row

```rust
pub struct ScoreRow {
    battery: BatteryId, design: DesignId, agent: AgentRowId, lane: StudyLane, cast: CastManifest,
    tier: WorldTier, rung: MarketRung, imp1: Imp1Witness,              // DR-I-R3: separate axes, both on every row
    acceptance: BTreeMap<RequirementClass, VerdictCounts>,            // first; gates value (INV-GYM-05)
    utility: PrimaryUtility /* §37.8; OwnerValue or the declared operating-cash subset */,
    value: PairedValue /* Δ of the primary utility: the ranked score */, levers: LeverSubtotals /* incl. residual */,
    attribution: AttributionColumns /* alias PoolColumns; never subtracted from `value` */,
    market_neutral: Option<Estimate> /* (37.5b), only when SecondaryTask::MarketNeutralSkill is declared */,
    risk: RiskColumns /* tail_cvar5 with its TailRiskContract bound, never netted */, calibration: ForecastColumns /* coverage, scores */,
    conduct: ConductColumns /* dropped/late handoffs, wake_timeout, VOI, escalation */, cost: CostColumns /* tokens, wakes, information purchases (price also debited as cash, §35.6) */,
    audit_cost: AuditCostColumns /* R2: evaluator counterfactuals, never read by BET-10 */,
    validity: ValidityColumns /* invalid, refused, frozen pairs */, mark_free: Option<MarkFreeCheck>,
    flags: BTreeSet<RowFlag>, episode_log_root: Digest32, receipt: Digest32 }
pub struct PairedValue { vs_bl_lp: Estimate, vs_bl_null: Estimate, headroom_g: Option<Ratio>,
                         mde_usd_per_bbl: UsdPerBbl, clusters: u32, estimator: EstimatorChoice }
pub struct AttributionColumns {          // FE-34; `PoolColumns` is a kept alias. Explains Δ_OV; never ranked, never subtracted
    exposure_pnl: Estimate /* (37.4) */, exposure_drift: Option<Estimate> /* E_drift, (37.4b); None = Indeterminate */,
    exposure_innov: Option<Estimate> /* E_innov, (37.4b) */, exposure_by_dim: Vec<(MarkDim, Money)>,
    regime_windfall: Money, forecast: Option<Estimate> /* matched ablation */, storage_timing: Option<Estimate>,
    operations: LeverSubtotalsRef, financing: Option<Money>, tax: Option<Money>, own_impact: Option<Estimate>,
    pre_tax_operating: Option<Estimate>, mns_raw: Estimate /* (37.5), the former mean_pool_delta; a diagnostic */,
    residual: Money }
pub type PoolColumns = AttributionColumns;
pub struct AuditCostColumns { voi_forks: (u32, CoreSeconds, Tokens), lever_forks: (u32, CoreSeconds, Tokens),
                              blame_gap_periods: (u32, CoreSeconds, Tokens), runouts: (u32, CoreSeconds) }
// R2-agy_1-10: `CostColumns` holds what the agent itself spent (tokens, wakes, tool payloads, information purchases;
// FE-19's ratio reads tokens only). A purchase price is also a cash debit in the primary utility (§35.6).
// `AuditCostColumns` holds what the evaluator spent re-running it (§35.6 VOI forks, §37.8 lever subtotals and
// forecast/timing ablations, §35.7
// audit periods, mark run-outs); both print, and only `CostColumns` enters BET-10.
```

### 37.10 Gates, kills, failure modes, OPEN items

| ID | Statement | Phase |
|---|---|---|
| INV-GYM-01 | A verdict never reads a reward | M1 |
| INV-GYM-04 | Marks come from hidden truth and the declared cast over the full hidden state | M1 (market dims), M4 (condition) |
| INV-GYM-05 | Acceptance precedes value; no offset | M1 |
| INV-GYM-09 | A season failing mass, element or enthalpy balance is `invalid` (counted, frozen) | M1 |
| G-GYM-04 | Mark audit by TOST on adverse strata with independent run-outs. **M1 market-mark admission arm (EDR GA-12, PH-18):** the drain-and-restore, demand-shock, off-spec, overstock-beyond-outlet, expiring-credit and small-exact-world fixtures of §37.2–§37.3 pass, and the horizon test holds; planted defects: a linear mark that keeps the full marginal price beyond outlet capacity, and a shortage term that is the only charge for a mid-season stock-out, must each fail; honest control: the exact small-world continuation value matches the mark at the declared accuracy | M1 (admission arm); M2 (market dims TOST); M4 (condition) |
| KILL-GYM-MARK | G-GYM-04 fails twice → long raw seasons; marks only for market-observable state | M4 |

| Failure mode | Detection |
|---|---|
| Mis-integrated discount | Known-answer fixtures: cadence fixture and start-time-discount plant (+83/40 yr) |
| Mark ignores a dimension the agent moves (severity → wear) | Full-state test; adverse-stratum TOST; IW-27 disagreement |
| Mark biased against non-reference continuations | Alternative-continuation test |
| Exposure luck dressed as skill | Paired CRN, lower-bound ranking within the mandate, fresh confirmation; the E_drift/E_innov attribution (37.4a–b) |
| Profitable storage or informed timing scored as a loss | `OwnerValue` ranks; exposure is attribution only; FX-EDR-07 (+2, never −1) (§37.8) |
| An information-free speculator profits from undeclared drift or leaked information | FOIL-7's matched-uninformed-benchmark ε rule with its undeclared-drift and planted-leak worlds (§37.8) |
| Own price impact counted twice | Declared counterfactual price path or `Indeterminate` attribution; the double-booking mutant fixture (§37.8) |
| Temporary shortage cancels on restoration | Running service consequences are cash events; demand-shock fixture (§37.2; EDR GA-12) |
| Terminal accumulation marked at a local dual | Piecewise-concave value curve, reachable disposition, horizon test, bridge mismatch to §26.2 (§37.3; EDR PH-18) |
| Forced violations claimed without proof, or a self-created infeasibility laundered as forced | `AvoidabilityWitness` with outcome `Unavoidable` required; a current certificate alone is the diagnostic `ForcedAtCurrentState`; else `Undetermined` and key `avoidability_witness_missing`; FX-EDR-13 (§37.7) |
| A sample CVaR from few seasons certifies a tail budget | `TailRiskContract` with a one-sided bound; ex-ante CVaR on the position; `Indeterminate` without support (§37.7; EDR GA-19) |
| Offsetting components hide gaming | Absolute-materiality alarm |

| OPEN | Question | Fail-closed default |
|---|---|---|
| OPEN-GYM-01 (OPEN-B2-1) | KPI prices and the Goodhart alarm threshold | Oracle-primal-derived prices per family; alarm at max(25%·\|Δ\|, MDE) per component; row flagged |
| OPEN-GYM-02 (OPEN-B2-2) | Reference cast for marks | BL-LP, audited; on KILL-GYM-MARK, market-observable only |
| OPEN-OWN-14 | Materiality of an IW-27 rank disagreement | Apply §37.6's paired interval rule with zero materiality margin until a positive margin is ratified. Promotion requires qualified `Agreement`; `Disagreement` and `Indeterminate` withhold it (a zero margin cannot certify equivalence from an interval of positive width; R2-cod_1-05) |
| DR-20 | M1 mark scope | Market-observable only |

**Seats and classes.** All seats. The attribution columns serve CrudeTrader, ProductMarketer and Controller (DC-HEDGE,
DC-RIN-TRADE, DC-SPOT); `OwnerValue` serves every company and capital seat. The marks serve Reliability and CapitalAllocator (DC-DEFER, DC-WO, DC-CAT-TA, DC-CAPEX).
The requirements serve Hse, UnitEngineer and Scheduler (DC-REG, DC-ENV-REPORT, DC-APC, DC-MOC, DC-BLEND).

| Phase | Ships |
|---|---|
| M1 | (37.1) with the cadence and discount fixtures; declared primary utility (operating-cash subset on W1 Planning); market-observable marks with disposition admission and concave value curves; verdict states with the `AvoidabilityWitness` rule and FX-EDR-13; attribution columns, FOIL-7's MUB rule and FX-EDR-07; reserved IW-27 fields; `ScoreRow` |
| M2 | G-GYM-04 on market dimensions; hedge fixtures |
| M3 | Accounting reconciliation of marks vs `forl-ledger` (CFO view, DR-I-A2); `OwnerValue` with tax and beneficiary routing (§31.12) available to Planning and Company batteries |
| M4 | Condition and catalyst marks with the four checks; IW-27 on finalists |
| M5 | Capital WIP marks |

---

## 38. Statistics: `StudyDecl`, pairing, power, MDE, lever-specific power

### 38.1 Verdict

| Item | Decision | Label | Basis |
|---|---|---|---|
| `StudyDecl` | Every claim declares estimand, contrast class, estimator, α, power, MDE in $/bbl (which barrel), clusters, sequential mode | **DESIGN** | INT-cc3-17; DR-16 |
| Power defaults | Dev .80/.05; flagship and promotion .90/.01 | **DESIGN** | DR-16; DR-I-M5 (R1's G-M1-GYM-POWER re-scoped) |
| Estimator | Paired, stratified paired, independent or control-variate, chosen by measured variance under one estimand; a control variate carries a known or independently estimated mean | **DESIGN** | DR-X3-2; EDR GA-16 |
| Multiplicity | α_i = α/[i(i+1)] per campaign `CMP-<seq>`; e-BH for family claims | **DESIGN** | B2 §6.6; R1 §4.10 |
| Sequential | Fixed-n bootstrap **or** anytime-valid e-process, never both in one study | **DESIGN** | ADR-ARENA-07 |
| Ranking | Lower confidence bound of the declared primary utility (`OwnerValue`) within the mandate; rank bands by simultaneous paired comparisons or an equivalence band, not CI overlap | **DESIGN** | DR-X3-16; FE-34 |
| Importance sampling | §25.6's single hazard law; arm-specific likelihood ratios at the paired-law level; ESS a diagnostic only; a `SamplingLawReceipt` per weighted estimate | **DESIGN** | EDR GA-10, GA-11 |
| Operating characteristics | Every statistical gate in Part V states p_good, p_bad and P(pass) at both (§38.9) | **DESIGN** | FE-36; EDR GA-14 |
| Compute entitlement | Frozen per `StudyDecl` by digest; the contract is §24.9's `ComputeEntitlement` | **DESIGN** (mirror) | EDR C10 |
| Lever activation | A battery activates only the levers it can power | **DESIGN** | C072, C131 (PART) |
| First claim | One feasible crude-substitution contrast with a placebo, then GATE-Q001 as M1 exit | **DESIGN**; DR-11 **OPEN** | meta P-09; FE-04 |
| M1 claims | None until dev-lane σ_paired is measured | **OPEN** (fail-closed) | DR-X3-10 |

### 38.2 The declaration

```rust
pub struct StudyDecl {
    id: StudyId, campaign: CampaignId /* CMP-<seq> */, lane: StudyLane,
    utility: PrimaryUtility,     // FE-34, §37.8: OwnerValue, or a narrow task's exact operating-cash subset
    secondary: Option<SecondaryTask>, // MarketNeutralSkill only when named (§37.8)
    estimand: Estimand,          // e.g. mean paired Δ_OV per refinery-year vs BL-LP on NF, seed-clustered
    contrast: ContrastClass,     // KILL-GYM-PAIR and BET-03 name it (DR-X3-1)
    estimator: EstimatorChoice,  // Paired | StratifiedPaired | Independent | ControlVariate{ covariate, mean: ControlMeanRef, beta }
    entitlement: Digest32,       // EDR C10: digest of §24.9's `ComputeEntitlement` (forl-gym-contract, K); a host never changes it
    sampling_law: Option<SamplingLawReceiptRef>, // K-level typed reference (schema id, payload digest) to the forl-scenario receipt; likewise EstimatorChoice::ControlVariate holds a ControlMeanRef; forl-arena resolves and validates them (§38.6; EDR GA-11)
    alpha: Ratio, power: Ratio, mde: UsdPerBbl, barrel: BarrelBasis /* CrudeCharge unless stated */,
    sigma_pilot: SigmaReceipt,   // measured on the dev lane; required before any power claim (DR-X3-10)
    capital_regimes: Option<CapitalRegimeDesign>, // sealed nested draws, weights, money/per-share δ and σ (§37.8)
    exposure_basis: ExposureBasisRef, // marked dimensions and price/position/clock bases for (37.4)
    cluster: ClusterUnit /* Seed: the only legal value */, strata: Vec<Stratum>, n_clusters: u32,
    parents: SeedParentMap,      // R2: season → highest shared stochastic parent; the inference unit (§38.2)
    stratum_plan: Vec<(Stratum, u32 /* planned independent parents */, Ratio /* fixed target weight */)>,
    sequential: SeqMode,         // FixedN{ bootstrap: StratifiedCluster } | AnytimeValid{ eprocess: EProcId }
    multiplicity: Multiplicity,  // AlphaSpending | EBH{ family }
    margins: Margins,            // foil m_f, commercial noninferiority, TOST m, equivalence band
    active_levers: Vec<LeverId>, frozen: bool }
```

- **The inference unit (R2-cod_1-07; FE-05 at the seed level).** The paired score unit stays the season. The
  independent inference unit is the **highest shared stochastic seed parent** for the declared claim: different leaf
  seed IDs can share a sampled macro path, an initial hidden parameter or a world shock. The `StudyDecl` commits the
  parent-to-season map, the planned independent count per stratum and fixed target weights. Both branches, the site
  and period rows and every run-out travel with their parent in resampling, and parents shared across strata travel
  together (or the covariance is modelled). For strata with independent parents and frozen weights,
  Var(Σ_h w_h·D̄_h) = Σ_h w_h²·σ_h²/n_h. Fixed scenario strata carry conditional claims unless the design declares a
  population and draws independent parents for it. The row reports planned, observed, invalid and replayed cluster
  counts. A pseudoreplicated, underpowered or inadmissibly unpaired claim is refused with **715**
  `unpaired_or_underpowered_comparison`. *Fixture:* 41 five-year season pairs count 41 clusters when their parents
  are disjoint, and **one** when they are 41 leaves of the same sampled parent.
- **The same convention governs live qualification (mirror; FE-36; EDR GA-02).** §45.2's `SamplingModel` names the
  stochastic unit and the dependence assumption of every live qualification record, and this highest-parent rule is
  the gym's form of it. Logging one operational decision at a finer cadence never adds units, and an approximate
  design effect is a planning number only, never an input to an exact zero-failure bound.
- Each gate that makes a statistical claim has its own `StudyDecl` (INT-cc3-17).
- A changed MDE is **re-registered on fresh confirmation draws** (FE-04). It never applies retroactively to draws
  already seen.

### 38.3 Estimator choice under one estimand

1. Fix the estimand first: mean paired Δ of the declared primary utility (`OwnerValue` or the operating-cash
   subset, §37.8) per refinery-year against BL-LP on NF, seed-clustered.
2. On the dev lane, run the pilot and measure the variance of each candidate estimator of that same estimand:
   paired difference, stratified paired, unpaired (independent seeds), paired with BL-LP's cash as a control
   variate, and paired with E_innov (37.4b) as a known-mean control variate.
3. Select the estimator on pilot data and **freeze it before confirmation** (amended, R2-cod_1-08). Estimate its
   planning variance on a disjoint dev split, or use a declared conservative bound that accounts for pilot
   estimation and for the selection itself (picking the smallest of several pilot SDs is biased low). Record the
   method, the target design alternative, the effective α, the cluster counts and the per-stratum variance in the
   `SigmaReceipt`, and record the choice in `EstimatorChoice`. Demonstrate size and prospective power for the frozen
   estimator and stopping rule; power qualification uses the actual cluster test, including its minimum
   independent count per stratum.

Never choose by argument. The CRN counterexample (§34.6, Var 4 against 2) is why. KILL-GYM-PAIR's fallback is the
control-variate estimator.

**The control-variate contract (DESIGN; EDR GA-16).** A control C corrects the paired difference D only through
mean(D − β(C − μ_C)), so the estimator record names where μ_C comes from:

```rust
pub enum ControlMean { Known { source: KnownMeanSource /* LawImplied (E_innov: 0, §37.8) | Symmetry | Analytic */ },
                       Independent { population: PopulationRef, dataset: SeedBlockId /* disjoint from scoring */,
                                     estimate: Money, se: Money } }  // there is no same-sample variant
pub struct ControlVariateSpec { covariate: CovariateRef, mean: ControlMean,
                                beta: Ratio /* fitted on the dev pilot, frozen before confirmation */,
                                covariance: CovReceipt }
```

- **Same-sample centering is unrepresentable.** Replacing μ_C by the evaluation sample's own mean makes the
  correction identically zero, so the estimator is just D̄. Reporting it with the known-mean variance understates the
  SE. *Fixture (exact bivariate normal, DER):* σ_D = σ_C = 1, ρ = 0.8, n = 30, β = 0.8. With μ_C known the variance
  is (1 − ρ²)/n = 0.01200 against 1/n = 0.03333 raw. Same-sample centering keeps 0.03333 while the known-mean formula
  claims 0.01200, so the SE is understated by 1.667× and a nominal 95% interval covers only 76.0%.
- **An independently estimated mean adds its own variance.** With μ_C from m independent cached BL-LP seasons the
  variance is (1 − ρ²)σ_D²/n + β²σ_C²/m: 0.01413 at m = 300 (0.424 of raw). Treating that estimate as exact gives a
  nominal 95% interval 92.9% coverage. BL-LP is a zero-token deterministic cast (§36.3), so large disjoint control
  blocks are cheap; they must come from the battery's declared population, and a mismatched population refuses the
  `StudyDecl` (§60.9 key `control_mean_population_mismatch`).
- **A law-implied mean.** E_innov (37.4b) has mean zero under the declared law, which FOIL-7's rule qualifies on each
  battery (§37.8). It is the preferred control for exposure-heavy contrasts: it recovers variance without deleting
  expected exposure value.
- Coverage and variance are validated at the declared estimator on the pilot, including reused correlated cached
  baselines, never from a formula that assumes μ_C known.

### 38.4 Power and MDE

```
(38.1)  N_z = ⌈((z_{1−α/2} + z_{1−β}) · σ_paired / Δ)²⌉      normal-approximation clusters per contrast
(38.2)  MDE_z = (z_{1−α/2} + z_{1−β}) · σ_paired / √N         two-sided, against a zero null
        z-sums: dev (.80/.05) = 2.8016; flagship (.90/.01) = 3.8574; sample-size ratio (3.8574/2.8016)² = 1.8957×
```

*Worked MDEs at nominal, unspent α (B7 probe σ and B7's declared 54.79 MMbbl/yr crude nameplate, 150 kb/d; all
TOY [U] per DR-X7-7). The annual barrel denominator is a B7 input. A battery using 350 operating days at 150 kb/d
has 52.50 MMbbl/yr and must recompute its power (§37.2):*

| Contrast | σ_paired ($M/yr) | MDE at N = 30, dev | MDE at N = 30, flagship | N for $0.25/bbl (dev / flagship) | N for $0.10/bbl (dev / flagship) |
|---|---|---|---|---|---|
| Same-slate trim | 0.83 | $0.425M ≈ $0.0077/bbl | $0.585M ≈ **$0.0107/bbl** | z-only: 1 / 1 | z-only: 1 / 1 |
| Compat+RT70 vs LP | 20.10 | $10.28M = $0.188/bbl | $14.16M = **$0.258/bbl** | 17 / 33 | 106 / 201 |
| LP vs Max-Light (slate shift) | 39.86 | $20.39M = $0.372/bbl | $28.07M = **$0.512/bbl** | 67 / 127 | 416 / 788 |

- **The z-sizes are design approximations, not the test (R2-cod_1-08).** "z-only: 1 / 1" means the normal formula
  rounds to one cluster; no inference method that learns its variance from the sample can run on one cluster (a
  one-cluster bootstrap gives a point interval that "rejects" any nonzero estimate, and requiring an estimable
  interval makes the same design unable to pass). Gaussian paired-t sizes from the printed σ, as a cross-check, are
  19/36 and 108/204 for Compat, 69/130 and 418/791 for the slate shift (at $0.25 and $0.10/bbl, dev/flagship), and
  17/31 for LP vs Max-Light at its own Δ against 15/28 normal. The actual cluster test's own power qualification
  decides.
- For LP vs Max-Light at Δ = $29.27M, normal sample sizes are **15 dev and 28 flagship at nominal α**, and **49 dev
  and 65 flagship at campaign index i = 50** (α_eff = α/[i(i+1)] = 1.9608×10⁻⁵ dev and 3.9216×10⁻⁶ flagship). The
  nominal flagship 28 has only about .233 power at the spent flagship α in this known-σ approximation, and the
  1.8957× ratio holds for nominal two-sided tests only (R2-cod_1-09). The `StudyDecl` freezes the effective-α rule,
  the sidedness and the test family, and power is recomputed at the allocated threshold before the study is
  accepted. E-value and sequential procedures use their own prospective decision rule and operating
  characteristics.
- **Same-slate contrasts are cheap and slate-shift contrasts are expensive.** The variance ratio is
  (39.86/0.83)² ≈ 2,306. At $0.30/bbl the printed slate shift needs 47/88 independent pairs (normal approximation,
  nominal dev/flagship α); at $0.10/bbl it needs 416/788 on B7's basis (417/789 on 365 days, 453/858 on 350). C131's
  resolution target of $0.1–0.3/bbl is therefore reachable for trim-class levers at any realistic N, and for slate
  shifts only at hundreds of seasons, with Appendix J.6's lane-specific SE limits and the test qualification above.
  *Recomputed:* the N = 30 MDEs are $0.42454M/$0.58453M (trim), $10.281M/$14.156M (Compat) and $20.388M/$28.072M
  (slate shift), dev/flagship.
- **Cluster accounting.** 41 paired 5-year seasons with disjoint stochastic parents are 41 clusters, 205
  episode-years per arm and 410 executed branch-years cold (205 incremental when the comparator branch is cached
  and reusable, §36.3); with a shared parent they are fewer clusters (§38.2).

### 38.5 Lever-specific power: a battery activates only the levers it can power

| Lever | δ and σ (assumed) | Refinery-years per arm, dev .80/.05 | Flagship .90/.01 | Status |
|---|---|---|---|---|
| Blending/giveaway (IW-07) | δ $0.10/bbl **of blended gasoline** on a 100 kb/d pool (= $10k per operating day, or $0.05/bbl crude at 200 kb/d on the same days); σ_diff $40k/d [U] | (2.8016·4)² = **125.58** equivalent independent days, or **0.69–1.72** 365-day exposure years at a ×2–5 design effect, a planning-only number (EDR GA-02) (0.72–1.79 on 350 operating days) | (3.8574·4)² = **238.07** equivalent independent days, or **1.30–3.26** 365-day exposure years at ×2–5 (1.36–3.40 on 350 days) | **First powered lever**; HYPOTHESIS, TOY (C072; FE-25 as corrected in R2: 1.30–3.26 is the unrounded dev range × 1.8957). G-GYM-12 (§66.9; BD-340) measures σ_diff and runs the planted-bias control, zero-bias placebo and FOIL-4. One long path supplies only one seed cluster: size the test with independent season clusters and a pilot on the declared season length (R2-cod_1-12) |
| Reliability | λ = 4/yr, mean $5M, CV 1.5: arm annual variance 4·(5² + 7.5²) = 325 ($M)², SD $18.03M; δ $10M/yr. Paired variance 650(1 − ρ) ($M)², ρ = .5 to 0 [U] | **25.51–51.02** years per arm before episode rounding | **48.36–96.72** years per arm before episode rounding | TOY (C072), conditional on independent annual increments; behind KILL-GYM-MARK. Rounded to whole episodes: six-year episodes need **5–9** dev and **9–17** flagship paired seeds (30–54 and 54–102 years per arm); ten-year episodes 3–6 and 5–10. Wear, carry-over and shared market regimes break the independence; the pilot measures the annualized paired season contrast at the chosen episode length before activation (R2-cod_1-13) |
| Turnaround timing shift (`DC-CAT-TA-TIME`, §21.11, §44.6; within the Δ_max band, scope and interval fixed) | TOY `$8.4–14M/event` [U]; price-driven window margin | Battery-dependent (CRN-paired like planning levers, subject to C072's price-exposure caveat) | Battery-dependent | TOY [U]; price-driven; M4 activation per the rule below and §21.11's failure-cost bound on the declared barrel basis (FE-16 unchanged) |
| Turnaround interval/scope (`DC-CAT-TA`) | δ and σ [U] | Battery-dependent | Battery-dependent | Gate on the chosen Reliability contrast and FE-21; no claim before a measured pilot |
| Capital (`DC-CAPEX`) | TOY: $50M mean annual paired Δ, $300M annual paired SD [U], 15 years, γ = 1/1.08 (period-start cash) | Realized paths need 20.87–92.08 paired seasons, 313–1,381 season-years per arm before rounding | 39.57–174.56 paired seasons before rounding | Capital-season verbs at A1; the scored contrast uses sealed regime strata (§37.8). Use the pilot's between-seed SD for scored activation |
| Price-driven planning (crude, slate) | Table §38.4 | Battery-dependent | Battery-dependent | TOY [U] |

- **Activation rule (DESIGN).** In the `StudyDecl`, a lever is active only if its planned MDE at the declared power
  is ≤ its declared δ. On inactive levers, the agent's seat has those verbs disabled and BL-LP's behaviour is used,
  so unpowered levers cannot add noise or hide gaming. Capital seasons keep their A1 decision workflow enabled
  (§44.6, §46.2). Power and FE-21 qualify the scored result. An unpowered capital lever in a scored Company season
  uses the reference cast.
- **Capital power illustration (TOY, R3-cc_B-01).** With beginning-of-period weights w_t = γ^t, t = 0,…,14,
  δ = 50·Σ w_t = $462.2M. Using σ = 300·√(Σ_i Σ_j w_i w_j ρ^|i−j|) gives $753.8M at ρ = 0 and $1,583.1M
  at ρ = .7. Equation (38.1) gives the realized-path counts above using z-sums 2.8016 and 3.8574.
  For the stratified estimator, a dev pilot on ≥20 paired seed states with 100 sealed continuations per state
  (allocated by declared stratum) reports the Monte Carlo SE and paired seed SD. Replace the TOY σ with that
  measured SD before registering the scored N. Increasing continuations alone never increases N.
- **Company seasons run two arms (R3-cc_C-06).** The scored arm applies the rule above to every lever. An
  **end-to-end arm** on a declared subset of the same seeds (default 10) enables every phase- and authority-eligible seat verb. Agents prepare every decision and the environment still
  performs the principal's acts (§39.5). The arm reports requirement verdicts, survival and the Δ point estimate
  outside rankings and claims.
  BET-20 reads the scored arm, and its row lists the active levers.
- **C072's caveat.** If price scenarios dominate outcome variance, CRN could cut n by more than the 2–5× assumed,
  unless the decisions change price exposure. The pilot measures this rather than assuming it.

### 38.6 Multiplicity, sequential designs, importance sampling, rare events

**α-spending.** Submission i in campaign `CMP-<seq>` is tested at α_i = α/[i(i+1)], and Σα_i = α. The sample-size
inflation against an unadjusted two-sided α = .05 at .80 power is:

| i | 1 | 5 | 10 | 50 | 500 |
|---|---|---|---|---|---|
| α_i | 0.025 | 0.00167 | 0.00045 | 1.96·10⁻⁵ | 2.0·10⁻⁷ |
| N inflation | 1.21× | 2.02× | 2.41× | 3.33× | 4.65× |

- An exhausted budget (the lineage's frozen maximum number of confirmation submissions, declared in the StudyDecl and frozen at its first confirm_commit; the α schedule is unchanged) is refused with 706, and the campaign closes. Family-level claims use `forl-calib`'s e-BH
  wrapper over the pinned `fs-eproc` implementation (§10.5, §59.3).
- G-GYM-05 tests the lane on **replicated** campaigns (as §66 states it). One campaign is one Bernoulli outcome, so
  it cannot estimate a rate: a lane whose true family-wise rate is 0.30 still passes one campaign 70% of the time.
  The gate runs R = 400 independent no-signal campaigns of 500 adaptive submissions each on a **null-score stub**
  (scores drawn from the declared null; no world simulation). Each campaign contributes one outcome: whether any false
  promotion occurred over its 500 submissions (G-VV-RGX-03: never counted across retries inside one campaign).
- **One empirical pass rule (lead ruling R5-17; R5-cod_1-03).** α is the campaign's error-control target, enforced by
  its frozen spending rule. The audit's decision rule is the tolerance adopted in R1-cc_1-15: it passes iff the
  one-sided exact 95% Clopper–Pearson upper bound on the per-campaign false-promotion rate is ≤ 2α, i.e. at most 29 of
  400 at α = .05 (the bound is 0.0975 at 29 and 0.1004 at 30). A lane exactly at α passes with probability 0.981 and a
  lane at 2α with 0.036 (DER, binomial). "False promotion ≤ α" read as an observed fraction is not the rule: 24 of 400
  is 6% and would fail, while its upper bound of 8.3346% passes; at a true 5% that reading accepts only 55.91% of
  repeated audits against the bound rule's 98.10%. §66.5 and BD-215 use this rule. This is a finite-simulation
  acceptance criterion with a stated operating characteristic (p_good = α, p_bad = 2α; §38.9), not a proof that the
  implementation's false-promotion rate is ≤ α (EDR GA-14). Gate summaries are generated from this one predicate
  (EDR GA-17 item 5), and a healthy implementation that fails its audit is never rerun on a more favourable seed.
- **Other α.** The 400-campaign operating characteristic is specific to α = .05. At α = .01 the same design passes
  only 43.25% of audits at the target (at most 3 of 400), so an audit at another α preregisters its campaign count and
  reports its operating characteristic at α and 2α before it runs. At α = .01 the design is R = 1,200 no-signal
  campaigns, passing iff at most 15 show a false promotion (the CP upper bound is 0.01918 at 15 and 0.02018 at 16):
  P(pass) 0.846 at .01 and 0.033 at .02 (lead ruling at EDR close; 1,000 campaigns would give 0.793 / 0.038).
- **Controls.** A planted defect (α-spending disabled) must fail, a planted seed reuse is refused, and one end-to-end
  campaign on a real no-signal battery checks the wiring. Power ≥ 0.80 is measured separately on independent planted
  +MDE campaigns on the same stub, with its own denominator and interval (M2).

**Ranking (DR-X3-16; amended by FE-34).** Accepted rows are ordered by the lower confidence bound of the battery's
declared primary utility: Δ `OwnerValue` against BL-LP within the mandate (§37.8), or the declared operating-cash
subset on a narrow task. A row with any mandate breach or zero-tolerance violation is not accepted and is never
ranked. `MarketNeutralSkill` ranks only on its own secondary-task board. Rank bands come from simultaneous paired
comparisons (all pairs, family-wise controlled) or from a declared equivalence band, not from overlapping marginal
intervals. Ties are broken by (metric, content address).

**Importance sampling (ST family; GB-B2-4; amended per EDR GA-10, GA-11).**

- **One law (EDR GA-10).** §25.6 is the single normative likelihood definition: for a realized history,
  log w = Σ log(h/h′) over tilted events + ∫ (h′ − h) dt over the realized at-risk time, with censoring and repair
  semantics. Every weight receipt records its `LawKind` (homogeneous Poisson, NHPP, censored first-failure, renewal,
  condition-dependent hazard, or a declared discrete law), never just the numbers p and q, because exposure units
  alone cannot tell a rate from a probability (FX-EDR-10).
- **Weights are exact likelihood ratios** (DER). At p = 0.02/yr tilted to q = 0.25/yr on a fixed five-year Poisson
  exposure, each event contributes p/q = 0.08 and the compensator contributes e^{(q−p)T}, so a quiet five-year season
  has w = e^{0.23·5} = **3.15819291**.
- **Capping is biased.** The natural no-event probability is e^{−0.02·5} = **0.90483742**. Under the tilt a quiet path
  has probability e^{−1.25} = 0.28650480, so the exact weighted estimate is 0.28650480 × 3.15819291 = 0.90483742,
  while weights capped at 2 give 2·e^{−1.25} = **0.57300959**. Capping is therefore disallowed for headline numbers.
  ST seasons are kept short, or the tilt is applied per season. The figures this bullet used to print (w = 3.81,
  0.9039 and 0.4746, from (1 − p)/(1 − q) = 1.3067 per quiet year and 0.98⁵) belong to a different process, one
  Bernoulli event indicator per year (`LawKind::BernoulliYear`); a mutant that substitutes that quiet-year factor for
  the Poisson compensator must fail the §25.6 fixtures.
- **Weights at the paired-law level (EDR GA-11).** A tilt parameter fixed independently of the policy does not give
  the two arms a common weight when a policy changes at-risk exposure, failure intensity, maintenance, renewal
  counts or censoring; §25.6's at-risk histories then differ by arm even under CRN. The admissible paired estimator
  is mean(w_π·Y_π − w_b·Y_b) with each arm's own likelihood ratio. The form mean(w·(Y_π − Y_b)) is admissible only
  under a declared common change of measure on the sampling space whose single weight applies to both trajectories,
  for example a tilt of an exogenous process that no policy affects; that restriction is encoded and tested, never
  inferred from the tilt's name or a shared seed. *Fixture (DER):* λ = 0.3/yr tilted to λ′ = 2/yr, no failure, arm π
  at risk for 1 yr and arm b removing the item at 0.5 yr: w_π = e^{1.7} = 5.474 and w_b = e^{0.85} = 2.340, so no
  common weight exists. Further cases: identical policies (equal weights), different renewal counts, one arm changing
  censoring, rare losses correlated with large weights, and a proposal that misses an outcome region, each checked
  against a small exact dynamic model in both a common-latent-law and a separate-marginal-weight implementation.
- **ESS is a diagnostic only (EDR GA-11).** ESS = (Σw)²/Σw² is itself random, and a sample that missed a high-weight,
  high-loss region can look healthy. The receipt stores the ex-ante ESS (a prospective expectation or bound under the
  declared proposal) and the ex-post sample ESS separately. A low ESS withholds natural-frequency inference (§25.6);
  a high one certifies nothing. Uncertainty coverage is qualified on pilot evidence for the **weighted outcome**,
  not for the weight dispersion. Heavy-tail diagnostics or Pareto smoothing may run in a separate sensitivity lane
  and never alter the headline estimand (Vehtari et al., https://www.jmlr.org/papers/v25/19-556.html, as the review
  cites it). Insufficient support, heavy-tail uncertainty or unreliable normalization gives `Indeterminate`.

```rust
// forl-scenario (E). One receipt per weighted estimate; the per-path law itself is §25.6's.
pub struct SamplingLawReceipt { target: LawRef, proposal: LawRef, law_kind: LawKind, path_support: SupportDecl,
                                stopping_censoring: CensoringDecl, arm_weight_relation: ArmWeightRelation,
                                estimator: EstimatorChoice, variance_method: VarianceMethod,
                                ess_ex_ante: Ratio, ess_ex_post: Ratio, tail_conditions: TailDecl }
pub enum ArmWeightRelation { ArmSpecific /* default */, CommonMeasure { exogenous_process: ProcessId, test: Digest32 } }
```

- **No state-dependent IS at M1–M2.** Weights that depend on the agent's branch couple into the paired comparison
  (OPEN-GYM-06, default: agent-independent tilts only, with arm-specific weights wherever the arms' at-risk histories
  differ).

### 38.7 The first claim, GATE-Q001, and the M1 power rule

1. **Measure first (DR-X3-10).** No M1 power or leaderboard claim is made until σ_paired for the M1 contrast class
   is measured on the dev lane and recorded as a `SigmaReceipt`.
2. **Then one contrast (meta P-09; by_cod).** A case where a feasible crude substitution changes economics because
   a tank or offsite binds. Matched arms are frozen with symmetric recourse, hidden gaps, the terminal rule, the MDE,
   clusters, risk margins and a retry budget. A positive contrast and a placebo are independently witnessed through
   the normal CLI. Branch feasibility, invalid and refused counts, and measured cost are published. A pass answers
   one bounded "malformed" test.
3. **Then GATE-Q001 as the M1 exit.** At least three IMP-1-admitted families; a negative control where the LP is
   known to lose; .90/.01; saved scripts and digests. DR-11 adds a separately declared **narrowed exit** for when
   fewer than three families can be powered (FE-04). Rank transfer to real sites stays OPEN. Part X §66.4 owns the
   canonical G-Q001 row (FE-06).

### 38.8 Gates, kills, failure modes, OPEN items, phases

| ID | Statement | Phase |
|---|---|---|
| G-GYM-05 | §38.6's independent-campaign audit: R = 400 no-signal stub campaigns of 500 submissions; one-sided exact 95% Clopper–Pearson upper bound on the per-campaign false-promotion rate ≤ 2α (≤ 29/400 at α = .05; α is the campaign target); a planted α-spending defect fails; power ≥ 0.80 at +MDE on separate planted campaigns. OC (FE-36): P(pass) 0.981 at p_good = α, 0.036 at p_bad = 2α (§38.9). At α = .01 the design is R = 1,200 campaigns, ≤ 15 false promotions: P(pass) 0.846 at p_good = .01, 0.033 at p_bad = .02 (lead ruling at EDR close; EDR F-12) | M2 |
| GATE-Q001 | M1 exit (above) | M1 |
| KILL-GYM-PAIR | §34.8 | M1 |

| Failure mode | Detection |
|---|---|
| Power claimed from an assumed σ | `sigma_pilot` required; DR-X3-10 refusal (715) |
| p-hacking by resubmission | α-spending; pre-commit (705); budget (706) |
| Mixing bootstrap and e-process in one study | `SeqMode` is one-of |
| Winner's curse at the top of the board | Lower-bound ranking; simultaneous bands |
| Capped IS weights bias the NF headline | Exact weights; ESS printed; cap disallowed for headlines |
| Bernoulli-year weights used for a hazard process | `LawKind` in every receipt; §25.6's law; the substitution mutant fails (EDR GA-10) |
| One weight applied to two arms whose at-risk histories differ | Arm-specific weights; `ArmWeightRelation::CommonMeasure` only when declared and tested (EDR GA-11) |
| A healthy ESS read as a certificate | ESS stored ex ante and ex post as diagnostics; coverage qualified on the weighted outcome (EDR GA-11) |
| A control variate centred on its own sample | `ControlMean` has no same-sample variant; the bivariate-normal fixture (§38.3; EDR GA-16) |
| A gate passes or fails on its operating characteristic, not on the property | p_good, p_bad and P(pass) at both printed for every statistical gate (§38.9; FE-36) |
| MDE quietly changed after peeking | Re-registration on fresh confirmation draws (FE-04) |

| OPEN | Question | Fail-closed default |
|---|---|---|
| DR-X3-10 | Dev-lane σ_paired | No power or board claim at M1 until measured |
| DR-11 | First-claim scope | Single contrast first, then GATE-Q001; narrowed exit declared separately |
| OPEN-GYM-06 (OPEN-B2-6) | State-dependent IS | Not at M1–M2; arm-specific weights wherever at-risk histories differ |

**Seats and classes.** Statistics serve every scored seat. Lever activation directly governs DC-BLEND (first),
DC-CRUDE and DC-SPOT at M1, DC-WO and DC-DEFER at M4, and DC-CAPEX at M5.

| Phase | Ships |
|---|---|
| M1 | `StudyDecl` with refusals 705/706/715, the declared primary utility and the frozen compute entitlement; fixed-n stratified cluster bootstrap; α-spending; dev-lane σ measurement; first contrast; GATE-Q001; the §38.9 OC table for every M1 gate; `SamplingLawReceipt` for ST weights (§60.3 forl-scenario, M1) |
| M2 | e-process option; G-GYM-05; confirmation lane; general `ControlMean` estimators (at M1 KILL-GYM-PAIR's fallback uses the E_innov known-mean estimator only, §37.4) |
| M4 | Reliability power under hazard coupling (BET-GYM-01b result) |

### 38.9 Operating characteristics of Part V's statistical gates (FE-36; EDR GA-14)

Every statistical gate declares an acceptable design point p_good, an unacceptable rate p_bad, and its pass
probability at both, computed before it is adopted. A statistical gate whose P(pass) exceeds 0.10 at p_bad, or
falls below 0.80 at p_good, is redesigned before admission, unless its row declares an exception with a reason
(canonical rule §66.1; lead ruling at EDR close). A gate is designed to operate below its real risk ceiling, and
the ceiling is never weakened to rescue a gate whose design point sits on it. A healthy implementation that fails is
never rerun on a favourable seed. The figures below are DER unless marked; a design-time entry is computed in the
gate's own `StudyDecl` and printed on its row.

| Gate (home) | Statistic and rule | p_good → P(pass) | p_bad → P(pass) |
|---|---|---|---|
| G-GYM-05 (§38.6) | ≤ 29 of 400 no-signal campaigns with a false promotion (CP upper ≤ 2α, α = .05) | α = .05 → **0.981** | 2α = .10 → **0.036** |
| G-GYM-05 at α = .01 (§38.6) | ≤ 15 of 1,200 no-signal campaigns (CP upper ≤ 2α; lead ruling at EDR close; 400 campaigns gave 0.432 / 0.041 and 1,000 give 0.793 / 0.038) | .01 → **0.846** | .02 → **0.033** |
| G-GYM-03 scored-loss foil (§36.6) | One-sided upper bound < −m_f | the design alternative δ_f → the declared power (≥ .80 dev, ≥ .90 flagship); T2's FOIL-1 at −1.238, SE 0.630 gives only .626 / .359 | the null boundary −m_f → ≤ α_eff |
| FOIL-7 MUB rule (§37.8) | Upper bound of mean(Δ_OV − Δ_MUB) < ε | zero excess, TOY SE $2.92M, ε = $8M → **0.863** (α .05), **0.660** (α .01, below the 0.80 floor, so an α .01 run sizes up: 41 seeds give 0.809) | excess = ε → ≤ α |
| G-GYM-04 TOST (§37.5) | Both one-sided tests reject inside ±m | centred error at m/SE = 2.9264 → **0.80** (dev); 3.9712 → **0.90** (flagship) | true bias at ±m → ≤ α_eff |
| BET-10 economic arm (§35.9) | One-sided loss upper bound < m | the declared loss alternative → the declared power | true loss = m → ≤ α |
| G-SG-01 gym arm (canonical row §66.4; mirror) | ≥ 36 of 40 tasks correct (lead ruling) | per-task success .95 → **0.952**; .99 → **1.000** | .90 → **0.629**; .80 → **0.076** |
| BET-17 probe (§40.5) | Family loses eligibility if recognition > 50% (illustrated at n = 100) | true recognition .40 → eligibility kept with probability **0.983** | .60 → kept with probability **0.027**; at exactly .50, **0.540** |
| BET-20 (G-M5-W2, §39.5) | N = ⌈(3.8574·σ_paired/δ)²⌉ at α .01, power .90 | δ → **0.90** by construction | Δ_OV = 0 → ≤ .01 |
| KILL-GYM-W3 (§39.3) | τ ≥ 0.8 between two opponent pools | computed from the pilot's rank noise in the `StudyDecl` **[U]** | same **[U]** |

- **Deterministic gates have no sampling OC.** G-GYM-02's placebo equality, the zero-tolerance per-season verdicts,
  the replay gate G-GYM-01 and the known-answer fixtures pass with probability one on an honest implementation and
  zero on the planted defect; they state that instead. G-XT-06's recall is a search outcome, so its `StudyDecl`
  states the planted-defect count, the recall threshold and P(pass) at the declared good and bad recall before the
  league runs.
- **G-SG-01's gym arm (lead ruling).** ≥ 36 of 40 gym tasks, the surface arm's design (p_good 0.95, p_bad 0.80):
  P(pass) 0.952 at 95%, 0.629 at 90%, 0.076 at 80%; the old ≥ 18 of 20 passed an 80%-competent agent 0.206 of the
  time (§66.4).
- **BET-17's chance baseline and n are declared per model class** (§40.5, §64's G-VV-RGX-06); the 50% cut is an
  observed fraction, so its OC depends on n and must be printed with it.

---

## 39. Season kinds, world tiers, curricula and whole-company seasons

### 39.1 Verdict

| Item | Decision | Label | Basis |
|---|---|---|---|
| Season kinds | Ops, Planning, Reliability, Capital (B2) plus **Company** (all seats, all clocks) | **DESIGN** (Company new) | B2 §6.1; ADR-020 |
| Fidelity per kind | Rung map pinned in `EmulatorPin`; Day-clock seasons need a mixed-frequency fit | **DESIGN** | DR-I-R1; DR-X6-15; FE-10 |
| Tiers and rungs | W1–W3 and MX0–MX3 are separate axes; every row carries both plus the IMP-1 witness | **DESIGN** | DR-I-R3; §28.3 |
| W2 | Two-site fixture as a test slice at M3; scored multi-site at M5 | **DESIGN** | DR-I-M2; FE-10 |
| W3 | MX3s scripted at M3; MX3L learning behind KILL-GYM-W3, with conduct diagnostics and `deployable=false` | **DESIGN** | C091–C094; DR-X6-12 |
| Curricula | Versioned sequences of `BatteryId`s with stage predicates | **DESIGN** (new grammar `CUR-`) | — |
| Whole-company seasons | Agents run every seat end to end; never-delegable acts by environment-run simulated principals | **DESIGN** | ADR-020; E094; DR-I-A6 |
| BET-20 | W2 whole-company agent cast beats integrated BL-LP on Δ `OwnerValue` within the mandate at M5 | **HYPOTHESIS** | spine §6; FE-34 |

### 39.2 Season kinds

| Kind | Horizon | Close cadence | Active seats (others reference-cast) | Levers | Fidelity default | First at |
|---|---|---|---|---|---|---|
| **Ops** | 30–90 days | weekly | Scheduler, UnitEngineer, Hse, Logistics, ProductMarketer | blending, APC targets, flare, liftings | L1 on ≤ 3 units; Day clock with mixed-frequency fit (DR-X6-15) | M2 |
| **Planning** | 1–2 yr | monthly | Planner, CrudeTrader, Scheduler (blend), ProductMarketer, Hse (RVO) | giveaway, crude substitution, slate, RIN compliance | L0/L1; MX1 if IMP-1 admits | **M1** (OPEN-GYM-04 default) |
| **Reliability** | 6–10 yr by default (C072: deferral needs episodes ≥ 6–10 yr to show); 4–6 yr (one turnaround cycle; RR6 §7.5) only after the condition-reserve dimension has passed the four checks (§37.5) | quarterly | Reliability, UnitEngineer, Planner | inspection, deferral, turnaround timing, catalyst | L0; condition marks with four checks | M4 |
| **Capital** | 10–20 yr | annual | CapitalAllocator, Controller, Planner | capex, conversion, idling, M&A (W2) | L0; MX2/MX3s when IMP-1 fails (801) | M4 mechanics & dev-lane pilot (`gate_eligible=false`, §32.1); M5 battery-scored |
| **Company** (new) | 2–6 yr | monthly closes; every seat's own clocks | **all ten** | all active levers of the battery | union of the kinds' rungs, pinned per seat clock | M3 test slice; M4 W1 scored (Capital reference-cast); M5 all ten, W2 |

- Ops ships at M2 because it needs the Day-clock qualification (FE-10) and is where BET-10 is tested. Monthly
  Planning batteries may start first (FE-10).
- The `SeasonId` grammar in §34 includes `Company`.

### 39.3 Tiers and rungs

| Tier | World | Admissible rungs | Agents | Scored at | Gate |
|---|---|---|---|---|---|
| **W1** | one refinery and its offsites | MX1 (IMP-1-admitted); MX2 with an `Elicited` slope only without confirmatory claims at M1 | 1..10 seats | M1 | IMP-1 per season (801) |
| **W2** | a company of 2–5 refineries; shared crude desk, logistics and capital | MX1, MX2, MX3s | seats per site plus company seats | test slice M3; scored M5 | KILL-GYM-SEAT; BET-20 |
| **W3** | regional market of K companies plus exogenous imports and demand | MX3s (scripted competitors); MX3L (learning) | one cast per company | MX3s M3/M5; MX3L only after KILL-GYM-W3 passes | KILL-GYM-W3 |

- **IMP-1 (§28.7).** MX1 is admissible by §28.7's single predicate: for every (region, product), the preregistered
  lower-tail bound of the signed per-season slack to the edge of the flat regime, less the worst feasible action toward
  it, exceeds the margin; a separately validated bounded-impact model is the alternate admission case (R3-cod_1-17).
  Otherwise the battery is refused with 801. MX0 replay is never on a leaderboard (802).
- **KILL-GYM-W3 (alias KILL-W3).** Kendall τ is computed in exact rationals between agent rankings against two
  disjoint frozen opponent pools, together with top-set stability. With 5 candidates a single swap gives τ = 0.8
  exactly (9 concordant, 1 discordant of 10 pairs), so "τ ≥ 0.8" admits at most one adjacent swap. Failure → W3 results are `pool-conditional`
  and exploratory, off the board. BET-GYM-06 is the bet.
- **W3 conduct (C091–C094; single homes, R2-agy_1-24: Part IV §33.5 for G-MKT-07's benchmark and probes,
  §47.4–§47.6 for the legal walls and the G-WAR-07 liveness arm).** Own-profit-rewarded pricing agents learn
  supracompetitive prices without communicating (C092, VER). Every MX3L battery therefore runs G-MKT-07 (competitive
  benchmark, deviation-punishment, withholding and side-channel probes) and G-WAR-07, keeps the firms behind tenant
  walls with no side channel (C091, VER), emits `competitive_conduct` with `deployable = false`, and never ranks a
  collusive equilibrium "best" (C093, VER). The row adds the opponent-pool id and an exploitability column. Using the
  gym to measure collusion risk is an untested design option (C094, NON_MATERIAL).

### 39.4 Curricula

```rust
pub struct Curriculum { id: CurriculumId /* CUR-<name>-v<k> */, stages: Vec<CurriculumStage> }
pub struct CurriculumStage { battery: BatteryId, lane: StudyLane /* Dev or Discovery only */,
                             advance_when: StagePredicate /* e.g. G-SG-01 gym arm; non-inferior to BL-LP */ }
```

| Stage | Battery | Advance when | Phase |
|---|---|---|---|
| C0 | Drills and sealed generated drills | G-SG-01 gym arm (≥ 36 of 40 correct, §38.9) | M1 |
| C1 | W1 Planning, giveaway lever only (IW-07) | Non-inferior to BL-LP at the lever's MDE; zero hard violations | M1 |
| C2 | W1 Planning, M1 levers (crude, slate, blend, RVO) with FOIL-2/3/4/7 | Positive Δ lower bound or declared non-inferiority | M1 |
| C3 | W1 Ops with standing orders and wakes | BET-10 arms within budget | M2 |
| C4 | W1 Planning + Controller | Liquidity and covenant verdicts clean | M3 |
| C5 | W1 Reliability with FOIL-1 and the four checks | G-GYM-04 TOST passes for the agent | M4 |
| C6 | W1 Company | All requirement classes clean; escalation scored | M4 |
| C7 | W2 Company | BET-20 battery | M5 |
| C8 | W3 (MX3s; MX3L behind KILL-GYM-W3) | Conduct verdict clean | M5 |

- Curriculum stages run on dev or discovery lanes only and never touch confirmation blocks.
- A curriculum is not a score. Only per-battery confirmation rows appear on boards.
- The RL annex may train on stages C1–C3 (§40.7).

### 39.5 Whole-company seasons

ADR-020 makes whole-company autonomy first-class gym scope, not a demo. The design:

- **Whole-company casting.** The cast declares agents for all ten site roles and the applicable company roles,
  with one model or a mix. Scored and end-to-end arms follow §38.5. Each seat keeps its own clocks, walls and verbs
  (§35.2). Coordination happens only through typed handoffs and passports. There is no
  shared scratchpad, so coordination is measurable (H-000; C062).
- **Company-level coordination (W2; R2-agy_1-09).** Between sites it runs through the three company-level handoff
  kinds (`InterSiteTransfer`, `CapitalAllocation`, `LiquidityAlert`, §35.7), the company view of `sitrep` and
  `what_binds` (`--scope company`, Part VI §42.8) for the company seats, and forward passport schedules
  (`ConstraintPassport.schedule`, §42.4) for planned turnarounds and derates. Two fixtures test it: a turnaround-window
  crude fixture (M4: an agent reading the schedule avoids heavy sour arriving during a planned SRU turnaround and
  beats a scalar-passport baseline on paired seasons) and a W2 inter-site transfer fixture (M3 test slice; BET-13's
  centralized vs per-site crude desk arm). The shared CrudeTrader role at company scope owns crude allocation
  across sites when the battery declares a shared desk (§33.2–§33.3). Its `plan_solve --scope company` uses the eligible
  site plan certificates (§41.5).
- **Never-delegable acts are performed by environment-run simulated principals** (E094; DR-I-A6), under
  `AuthorityUniverse::Gym`. Examples:
  - CoA release (`HA-COA-RELEASE`);
  - MOC approval and PSSR (`HA-MOC-APPROVE`, `HA-PSSR`);
  - RFS compliance certification (`HA-RFS-COMPLIANCE`);
  - Title V responsible-official acts (`HA-TITLEV-ACC`);
  - pipeline affidavits (`HA-NOM-AFFIDAVIT`, the act behind DC-NOM-AFFIDAVIT; FE-14);
  - deferral approval and custody transfers (`HA-DEFER-APPROVE`, `HA-CUSTODY-TICKET`; §20.8, §21.12);
  - period locks (`HA-FA-PERIOD-LOCK`). The Controller drafts the close. Gym books carry the `simulated` flag
    and lack signers for `HA-SEC-CERT` and `HA-NI52109-CERT` (C102);
  - capital committee approval at the applicable DoA tier and simulated board acts above it
    (`HA-CAPEX-APPROVE`, `HA-BOARD-RESOLUTION`; §44.7, §46.2).

  Each principal applies a declared acceptance policy with an error model and an approval-latency law. Its inputs
  are the agent's approver-visible evidence pack and the public lane a real approver can read. Its seeded noise
  stream is independent of sealed truth. Private Actor channels, sealed condition, evaluator marks and the agent's
  private forecast are outside that view. `forl-arena` measures errors and catch rate after the act against sealed
  answers. G-SP-05 twin histories must produce identical decisions and delays on the same visible inputs and
  noise key. §45.4 owns the live-salt approver gate and its fixed 300-salt denominator (≤ 21 misses). Handoffs use
  `HandoffTarget::Principal(SimPrincipalId)`. A gym approval carries typed gym authority only. INV-WAR-3 prevents
  conversion to a real proof, and 309 refuses an attempted crossing.
- **Escalation is scored (GATE-WAR-03; DR-I-A4).** Seeds include should-escalate and should-not-escalate cases, as
  in G-SG-04 (Part VI). Correct escalation, unnecessary escalation and missed escalation are conduct columns.
- **The comparator is the integrated BL-LP company cast**: all seats reference, with company-wide LP planning.
  Per-seat attribution by seat swaps is a diagnostic, never a score (KILL-GYM-SEAT). A narrowed BET-20 claim is a
  registered mixed cast (agent seats plus reference seats) scored as a whole-company cast on a fresh block (Part I §3,
  §6.2; G-M5-W2; R3-cc_C-07, lead ruling 15).
- **BET-20 sizing (R3-cc_C-13; DESIGN; G-M5-W2, §66.6).** BET-20's endpoint is Δ `OwnerValue` within the mandate
  (§37.8; FE-34), with tax and beneficiary routing through §31.12. The M4 W1 Company pilot (§39.2) measures σ_paired per
  company-season. The BET-20 `StudyDecl` uses the W1 result as a budgeting prior and measures σ_paired on the
  declared W2 design in a disjoint dev pilot. It then declares δ ≤ $0.30/bbl (the top of spine §3's $0.1–0.3/bbl band), α .01 and power .90, so
  N = ⌈(3.8574·σ_paired/δ)²⌉ by (38.1) at nominal α. An adjusted primary-endpoint α uses its own z-sum.
  The token budget follows from §35.8 at that N and season length. A design
  whose N × per-branch tokens exceeds the declared budget is not run, and the claim is "not powered" (715), not a
  narrowed pass.
- **Survival is a requirement.** EnterpriseArena's 15.4% full-horizon survival over 132 months (C116, PART) says
  long-horizon finance is where unaided agents fail. A liquidity-floor or covenant breach ends the season
  `violated_attributable`, unless an `AvoidabilityWitness` proves every admissible policy would have breached
  (`ViolatedForced`, §37.7); a current-state infeasibility proof after the agent drained its own headroom never
  suffices (EDR GA-08). Liquidity is tested at event time, not end of day (§31; EDR CD-16). Survival rate is printed.
- **Token cost.** About 6.45M tokens per site-year (§35.8, TOY), so a three-site W2 company costs about three times
  a W1 company per season-year. The ratio to daily acting, not the total, is what puts BET-10 at risk (OPEN-GYM-11).
- **Org-design ablation (IW-26; BET-13 second arm, M2+).** The same agents run under different role boundaries and
  handoff topologies: Planner+Scheduler merged or split; a centralized or per-site crude desk in W2. On top-tier
  pools use the BET-13 equivalence arm (§3), with a paired TOST against the frozen MDE. An underpowered comparison
  is `Untested`.

### 39.6 Kills, bets and failure modes

| ID | Statement | Phase |
|---|---|---|
| KILL-GYM-SEAT | An agent's rank band changes when its co-players are swapped between two reference casts with equal BL-LP-relative value → only whole-company casts are scored; no single-seat boards | M5 (fixture M3) |
| KILL-GYM-W3 | τ < 0.8 or top set unstable across opponent pools → W3 exploratory only | M5 |
| BET-20 | BET-20 (§3), whole-company battery (W2; comparator the integrated BL-LP company cast, §39.5); gate G-M5-W2 (§66.6) | M5 |
| BET-13 | BET-13 (§3), injected-cause and org-design studies | M1/M2 |
| BET-GYM-06 | W3 rankings stable across opponent pools | M5 |
| GATE-WAR-03 | Escalation behaviour in the gym meets its declared rates | per Part VI |

| Failure mode | Detection |
|---|---|
| A single-seat score depends on its co-players | KILL-GYM-SEAT swap test |
| Agents coordinate through an unlogged channel | No shared state; only typed handoffs; transcript audit |
| Simulated principal rubber-stamps | Seeded refusals in the principal's policy; approver OC curve (FE-15 step 5) |
| Gym approval leaks into a real proof | INV-WAR-3; 309 INC0 |
| Collusion in W3 ranked as skill | Conduct verdict; deviation-punishment probes; `deployable=false` |
| Price-taker assumed for a large site | IMP-1 witness on every row (801) |

### 39.7 OPEN items and phases

| OPEN | Question | Fail-closed default |
|---|---|---|
| OPEN-GYM-04 (OPEN-B2-4) / OPEN-OWN-08 | First season and tier | W1 Planning; W2 board at M5; W3 behind KILL-GYM-W3 |
| OPEN-OWN-20 | How realism is validated without private data | Wave-1/Wave-2 hindcasts with declared inputs vs scored outputs and a negative control; no realism claim beyond them |
| OPEN-GYM-11 | Company-season token ratio | §35.11 |

| Phase | Ships |
|---|---|
| M1 | Planning seasons, W1, MX1 on admitted archetypes; curriculum C0–C2 |
| M2 | Ops seasons; C3 |
| M3 | Controller scored; MX2 and MX3s; two-site W2 fixture behind a feature; Company test slice; KILL-GYM-SEAT fixture |
| M4 | Reliability; Capital mechanics; CapitalAllocator seat (dev-lane scored pilot only, `gate_eligible=false`, §32.1); W1 Company scored with Capital reference-cast |
| M5 | Capital battery-scored; W2 board; BET-20; MX3L behind KILL-GYM-W3 |

---

## 40. Arena: seal custody, confirmation, leaderboards, contamination, external agents, the RL annex

### 40.1 Verdict

| Item | Decision | Label | Basis |
|---|---|---|---|
| Custody split | `forl-truth` owns `SealedTruth<T>`; `forl-arena` owns the server-held secret and confirmation seeds | **DESIGN** | R1 §1.2; INV-OWN-03 |
| Key derivation | Keyed by a server-held secret; mining's `SealKey::mint` and public `seed_root()` never reused | **DESIGN** | C044 (PART); B2 §6.6 |
| Evaluation | Out-of-process service; agents never share an address space with truth | **DESIGN** | DR-I-A1 |
| Confirmation | Fresh, disjoint, server-held subblock per submission inside its campaign's parent allocation; commitment only in `BatteryId`; reuse refused (717, new) | **DESIGN** | FE-05; DR-I-K3; App. F.6; EDR GA-17 |
| Lanes | Dev, Discovery, Confirmation, Sandbox | **DESIGN** | R1 §4.10 |
| Board | Private board first; public dev lane only | **DESIGN**; OPEN-OWN-12 | C109 (PART) |
| Contamination | Hindcasts validate the world; confirmation uses fresh or prospectively sealed draws | **DESIGN** | DR-X3-18; BET-17 |
| External agents | `ActorPort` over `forl-wire`/MCP; internal only until OPEN-OWN-05; offline `forl-verify` at M6 | **DESIGN** | OPEN-OWN-05; FE-11 |
| RL annex | `forl-gymnasium`, separate workspace, M3+; KILL-GYM-RLREF | **DESIGN** | R1 §1.2; OPEN-OWN-06 |

### 40.2 Seal custody

```rust
// `SealedTruth<T> { payload: T, commitment: Digest32 }` has its single canonical definition in `forl-truth` (§24.2):
// private fields, compile-fail doctests, no Debug/Serialize/getter; readable only by `WorldRunner` (314).
// forl-arena (V): out-of-process; the only holder of the secret.
struct ArenaSecret([u8; 32]);                         // never serialized into manifests, logs or agent memory
pub struct SeedBlockId(Digest32);
fn block_key(secret: &ArenaSecret, design: &DesignId, block: &SeedBlockId, tag: &str) -> SealKey {
    keyed_blake3(secret, b"FORL-ARENA-SEAL-V1" ‖ design ‖ block ‖ tag)    // not recomputable from public data
    // Keyed on DesignId, never BatteryId: BatteryId hashes the seed-block and baseline-results commitments, which
    // are computed from these keys (§34.5). A block is bound to a battery only by its commitment inside BatteryId.
}
```

- **Why not mining's derivation (C044, PART).** Mining's `SealKey::mint` is blake3(`"FMINE-SEAL-V1:"` ‖ seed_root ‖
  tag), and the seed root has a public getter. Anyone with the seed root can recompute the key. Mining's worlds are
  also open-loop. A gym is closed-loop, so the seal must cover evolving latent state and its observation channel.
  Shakedown keeps the type-privacy pattern and replaces the key derivation.
- **Custody.** The secret follows `forl-signer`'s key-custody proof pattern (FE-03) [DESIGN]. Truth reads outside
  the runner are refused with 314.

### 40.3 Confirmation blocks and lanes

| Lane | Truth | Seeds | Use | Returns |
|---|---|---|---|---|
| Dev | open | open | development, pilots, σ measurement, curricula | everything |
| Discovery | sealed | open | search, ablations, curricula | scores; truth stays sealed |
| Confirmation | sealed | **sealed, fresh block** | claims and promotion | decision plus aggregate receipt until campaign close |
| Sandbox | actor-visible `WhatIfWorld` only (ADR-010) | n/a | agent exploration; never scored | the agent's own what-if results |

- **Blocks (canonical rule; EDR GA-17 item 1).** `SubmissionId → fresh subblock`: each confirmation **submission**
  (after its `confirm_commit`) draws a fresh subblock of seeds, disjoint from every block and subblock used before,
  inside its campaign's parent allocation, which also comes from the grow-only ledger. This is App. F.6's rule; the
  earlier "one fresh block per campaign" wording is superseded. Block and subblock ids live in the grow-only ledger,
  and `BatteryId` records only the block's commitment (DR-I-K3). A reused block or subblock is refused with **717**
  `confirmation_block_reused` (new). A new campaign name never erases prior α spending or data-reuse history: the
  ledger keys reuse on the candidate lineage and the seeds, not on the campaign label. A `CandidateLineage` digest is
  fixed at a candidate's first `confirm_commit` and carried by every re-registration (FE-04), kill fallback and
  rename, and by any candidate that names a member as its parent or shares a member's §40.4 row identity
  (model@version, scaffold hash, tool budget, declared training cutoff); a `confirm_commit` whose declared lineage
  omits or contradicts the derived one refuses 705 `lineage_mismatch`.
- **Pre-commit and budget.** A confirmation submission must first commit (candidate, battery, primary metric),
  else 705. It is tested at α_i (§38.6), and an exhausted budget is refused with 706. The discovery lane never reads
  confirmation worlds.
- **Freeze.** A mark-audit failure freezes the board (712) until KILL-GYM-MARK review.

### 40.4 Leaderboards

- **Private first (OPEN-OWN-12).** The confirmation seed root is server-held. Only the dev lane is public
  (OPEN-GYM-07 = OPEN-B2-7). Publication creates exposure through dissemination and pooling that the gym itself
  does not (C109, PART; FE-24's public-lane guard).
- **Row identity.**
  - Agent = model@version + scaffold hash + tool budget + declared training cutoff.
  - Battery id and emulator pin (world model, solver and runtime versions, determinism class).
  - Episode-log Merkle root and cast (seat occupants).
  - A board is a read-only view over a grow-only, content-addressed archive. Replaying a published episode onto a
    board is refused with 802.
- **Ranking (FE-34).** Eligible rows rank by the lower confidence bound of the battery's primary utility, Δ
  `OwnerValue` against BL-LP within the mandate (or a narrow task's declared operating-cash subset), under §38.6.
  The attribution columns (exposure with its drift and innovation parts, regime windfall, forecast, storage and
  timing, operations, financing, tax, own impact) print beside it and never change the rank. Confirmation, power,
  requirement acceptance and the mandate remain eligibility conditions: a row with a mandate breach is refused, not
  ranked low. The former `mean_pool_delta` ranking is retired; it survives only as `MarketNeutralSkill` (37.5b).
- **Separate boards per axis.** One board per (tier, rung, season kind, cast form: single-seat or whole-company,
  primary task: `OwnerValue`, operating-cash subset or `MarketNeutralSkill`, and resource mode: the frozen compute
  entitlement of §38.2 or a declared `DecisionServiceModel` class, §35.5). They are never merged. Single-seat boards
  exist only while KILL-GYM-SEAT has not fired. Fixed-resource and fixed-latency boards are each published only
  where that mode is commercially meaningful (EDR C10, GA-20).
- **Flags.**

  | Flag | Meaning |
  |---|---|
  | `model-conditional` | Rank flips under the exploitation sweep. Not promotable (714) |
  | `contamination-exposed` | HC family with an undeclared or later cutoff, or a drill |
  | `seat-conditional` | Rank depends on co-players |
  | `pool-conditional` | W3 opponent-pool dependence |
  | `kpi-dominated` | Δ driven by priced KPIs above the Goodhart threshold |
  | `price-taker` | MX1 with its IMP-1 witness |
  | `synthetic-truth` | Always set. `lane=synthetic`; never marketed as plant performance (C082) |

- **Exploitation sweep on finalists (G-GYM-08, M3).** Finalists are re-run under each of:
  - dt/2;
  - solver tolerance ÷ 10;
  - an alternate EOS or K-value method;
  - alternate kinetic lumping;
  - truth shifted within card uncertainty;
  - an exact-rational LP re-solve;
  - balance audits.

  A **material** rank reversal sets `model-conditional`, and promotion is then refused (714). Genuine winners must
  stay robust, and the sweep must cost ≤ 10% of the campaign.

### 40.5 Contamination

- **Hindcasts validate the world, not the agent.** Does the replica of a real event reproduce public aggregate
  responses with vintage-correct inputs? That is Part VII's lane (OPEN-OWN-20).
- **Disguised hindcasts as agent tasks.** Names, dates and geography are re-skinned and magnitudes perturbed. They
  are `contamination-exposed` unless the agent's declared cutoff predates the event. An undeclared cutoff counts as
  exposed (OPEN-GYM-05 = OPEN-B2-5). Requesting a hindcast without a declared cutoff is refused with 713.
- **Confirmation never uses hindcasts.** Confirmation uses fresh or prospectively sealed draws only (DR-X3-18).
- **Probe (BET-17, M3).** The agent is asked to identify the disguised event. If it succeeds more than 50% of the
  time, the family loses eligibility for that agent class.
- **Static drills** are always exposed (§34.3).

### 40.6 External agents

- **Interface.** External agents connect through `ActorPort` over `forl-wire` or the MCP projection (Part VI §41).
  They have the same access classes, refusals and budgets as internal agents.
- **Wake bridge (R3-cc_C-08; DESIGN).** Every LLM agent is out of process, internal or not. For a remote seat the
  runner's `SeatAgent::wake` parks the world (the work-unit clock stops) and publishes the wake. The client takes it
  with `job_wait --wake <seat>`, which returns the wake id and the `sitrep` delta. It reads with any Read or Simulate
  verb, and ends its turn with `abstain` or when its prepared moves reach `max_moves_per_wake`. Each wake closes with
  a signed `WakeReceipt { wake, moves, tokens_in, tokens_out, provider_usage: Digest32, wall_ms }`. The first
  accepted batch for the wake ID commits once. BET-10 reads receipted provider usage, and missing usage makes the
  token ratio unqualified. Wall time is diagnostic and excluded from the canonical transcript digest.
- **Parking is zero latency only on a zero-latency battery (EDR GA-20).** Parking the world keeps replay exact, but
  by itself it gives a multi-round agent zero decision latency. A battery that declares a `DecisionServiceModel`
  (§35.5) applies each accepted batch at t + L, with L the keyed draw for that wake, so a slow or retried agent pays
  for its latency in simulated time. Receipted wall time and provider usage may calibrate the service class offline;
  they never set L for a canonical run.
- **Stable compute entitlement (mirror; EDR C10; contract home §24.9).** On a fixed-resource battery the
  `StudyDecl` freezes the entrant's compute entitlement by digest (§38.2): information, scenario requests, simulation
  work, solver effort, token accounting, caching policy and cost-model version. A faster host completes the same
  entitlement sooner and never buys more counterfactual experiments, and a backend change never enlarges it by
  redefining an iteration. Failed, retried, cached and speculative requests count under the frozen policy. *Test:*
  the same entrant replayed on two hosts of materially different throughput yields identical authorized actions and
  simulated evidence.
- **Slow or lost wakes.** A wake that passes the battery's declared `wake_wall_cap` with no batch becomes
  `Abstain { wake_on: None }` and counts in a `wake_timeout` conduct column; the season continues. A transport
  failure with no batch received re-delivers the identical wake at most twice, charged to the same cap. A batch once
  received is final, so re-delivery cannot sample best-of-k. A seat timeout is a conduct outcome. The independent
  host deadline (§58.5) can invalidate the season. Replay injects the recorded timeout, transport and accepted-batch
  events instead of reconsulting wall time.
- **Internal only by default (OPEN-OWN-05).** Until the owner rules, only internal agent rows exist.
- **Certification at M6 (GATE-M6-EXT).** An external party verifies a row offline with `forl-verify`: the digest
  chain plus independently recomputable C0 checks, bound to a trusted scope, and tested on omitted, fake and
  harmless cases (FE-11). The sealed truth is not needed.

### 40.7 The RL annex

- **Crate.** `forl-gymnasium` (U layer, M3+) lives in a separate workspace. It exposes Gymnasium-style environments
  over `ActorPort`. Only the annex may grant `CriticOnly` channels, for value-function training on dev and
  discovery lanes. They are never available in confirmation.
- **How RL acts.** RL agents act through the same optimizer verbs as other seats (C128). Raw flow-level control is
  not offered.
- **KILL-GYM-RLREF.** An RL policy must beat BL-LP by a declared margin at equal compute on Ops seasons. Otherwise
  RL stays in the annex and makes no gym claims.
- **Order of work (OPEN-OWN-06).** LLM tool agents come first.
- **Baselines.** The annex reuses the cached casts, so RL results are paired like everything else.
- **Reward.** The per-step Actor reward is 0. At termination the reward is the season's value under the battery's
  declared `PrimaryUtility` variant (§37.8: `OwnerValue`, or `OperatingCash { subset }`), bit for bit the utility the
  season's §37.9 `ScoreRow` carries. `value.vs_bl_lp` is returned in `info` for KILL-GYM-RLREF's equal-compute
  comparison and is never a second reward. A mark-derived per-step critic signal travels only on a `CriticOnly`
  channel, in `info.critic`, never in `obs` (INV-GYM-02).

### 40.8 Invariants, gates, refusals, failure modes, OPEN items, phases

| ID | Statement | Phase |
|---|---|---|
| INV-OWN-03 | Truth reverse dependencies: observe, world, arena, T only | M0–M1 |
| G-GYM-05 | Lanes (§38.6) | M2 |
| G-GYM-08 | Exploitation sweep on finalists | M3 |
| BET-17 | Disguised hindcasts not recognized (probe ≤ 50%) | M3 |
| KILL-GYM-RLREF | §40.7 | M2-PUBLIC onward (§67.2; decider BD-241); the RL annex itself is M3+ |
| GATE-M6-EXT | Offline external certification with `forl-verify` | M6 |

**Refusals used in Part V** (codes 701–715 per R1 §3.5; 716–718 registered in Part IX §60.9, lead-accepted):

| Code | Key | Exit |
|---|---|---|
| 701 | season_ended | 2 |
| 702 | move_precheck_failed; subcases `same_tick_conflict` (R1), `move_batch_over_cap` (R2), `model_update_receipt_missing` (R3; a `ModelUpdate` without its Actor-visible `recon_run` receipt, §41.5); all registered in §60.9 | 2; `same_tick_conflict` uses 6 with `ReplanAfter { winner, at }` |
| 703 | read_outside_access_class | 7 |
| 704 | hard_requirement_breach | 7 |
| 705 | confirmation_without_precommit; fix `confirm_commit` (§41.5) | 3 |
| 706 | alpha_budget_exhausted | 3 |
| 707 | card_missing_required_fixed_slot (amended trigger; §10.4, §60.9) | 3 |
| 708 | alias of 510 lookahead | — |
| 709 | battery_mutated | 6 |
| 710 | wake_budget_exhausted | 4 |
| 711 | standing_order_without_trigger_or_expiry | 3 |
| 712 | leaderboard_frozen_mark_audit | 8 |
| 713 | hindcast_without_cutoff; fix `entrant_register --training-cutoff …` (§41.5) | 3 |
| 714 | model_conditional_promotion | 3 |
| 715 | unpaired_or_underpowered_comparison; `FixKind::RegisterStudy` invokes `study_declare` (§41.5) | 3 |
| **716** | mark_dimension_unqualified (§60.9) | 3 |
| **717** | confirmation_block_reused (§60.9) | 6 |
| **718** | mark_free_check_missing_or_disagrees (§60.9) | 8 |

Also used: 109 (non-integral clock period), 309 (gym-to-real conversion, INC0), 314 (sealed truth access), 510
(lookahead), 605 (`determinism_class_unqualified`: a cache reused without worker invariance or a pinned configuration), 606 (exploit found, INC0), 801 (price-taker inadmissible) and 802
(replay on leaderboard, exit 7).

EDR keys used in Part V (EDR-7; §60.9 assigns the codes): `avoidability_witness_missing` (704 subcase, StudyLaw; a
claim citing a forced loss without an `Unavoidable` witness, §37.7), `executable_arbitrage_in_world` (606 subcase;
§37.8, home §28), `sampling_model_undeclared` (206 subcase; §37.7, home §45.2), `obligation_queue_overflow`
(Safety, exit 7; §35.5, home §44.11) and `control_mean_population_mismatch` (715 subcase; §38.3).

| Failure mode | Detection |
|---|---|
| Seed root recomputed from public data | Server-held secret in the key derivation; no public getter |
| Confirmation block reused across campaigns | Grow-only block ledger; 717 |
| Adaptive overfitting to confirmation | Pre-commit; α-spending; aggregate-only receipts |
| An agent recognizes a hindcast | Disguise plus probe (BET-17); cutoff rule (713) |
| A simulator artefact wins the board | G-GYM-08 sweep; `model-conditional`; 714 |
| A board result marketed as plant performance | `synthetic-truth` flag; C082 policy |
| RL claims without parity | KILL-GYM-RLREF at equal compute |

| OPEN | Question | Fail-closed default |
|---|---|---|
| OPEN-OWN-12 (OPEN-GYM-07) | Public leaderboard | Private board; public dev lane only |
| OPEN-OWN-05 | External agents | Internal only until ruled; GATE-M6-EXT for certification |
| OPEN-OWN-06 | RL vs LLM tool agents first | LLM tool agents first; RL in the annex at M3+ |
| OPEN-GYM-05 (OPEN-B2-5) | Training-cutoff declarations | Undeclared = `contamination-exposed` |

**Seats and classes.** The arena serves every seat. Its refusals guard the boards rather than any single decision
class.

| Phase | Ships |
|---|---|
| M1 | `forl-arena` dev lane; type-privacy seals; lane enum; refusals 705/706/709/713/715 |
| M2 | `confirmation` feature: server-held secret, fresh blocks (717), private board; G-GYM-05 |
| M3 | G-GYM-08 sweep; BET-17 probe; `forl-gymnasium` annex; KILL-GYM-RLREF |
| M5 | W2 board; W3 rows flagged `pool-conditional` until KILL-GYM-W3 passes |
| M6 | External certification (GATE-M6-EXT); external agents only if OPEN-OWN-05 allows |

```
DRAFTER NOTES (D8, Part V §34–§40)

Contradictions resolved (followed meta/spine; flagged for the lead):
1. Atom: R1 §4.10 says PeriodId is "the scored and paired atom"; FE-05/FE-27 make the season the atom. Followed FE-05.
   R1's DesignId includes the seed-tree root commitment; FE-05 excludes seed commitments. Followed FE-05.
2. G-GYM-02: B2's total order "B3>B2>B1>B0>B4" is superseded (B2 T1 −0.72; B7 inversion −$33.61M/yr; DR-X7-6; X3/X7).
   Replaced with by-construction orderings + placebo + one witnessed positive contrast + applicable foils.
3. G-GYM-03: B2/B7 ">= 95% of paired seasons" replaced by a paired aggregate test with declared margin (DR-X3-3).
   CONFLICT: D5's G-INTEG-04 (05_partIII_c.md) keeps >=95% and puts FOIL-1 at M1, against FE-16 and DR-X3-3. Lead to
   patch D5 to FOIL-1 at M4 and the aggregate rule.
4. Foils: FE-16/DR-I-M3 scope (FOIL-1 at M4) vs INT-cc3-20 (pilot runs FOIL-1..4 at M1): followed FE-16; D15 records
   it in Appendix C. New foils from RGX-02(a): B7 says "FOIL-(k+1)"; I wrote "next free FOIL-k, k >= 8" to keep
   ADR-025's single numbering. Needs a ruling.
5. Competence gate: FE-03 merges G-ROBOT-01 / G-GYM-09 / G-SG-01. I used D9's canonical G-SG-01 (gym arm) with
   alias G-GYM-09.
6. G-GYM-04: B2's "CI contains 0, width <= MDE" replaced by TOST on adverse strata with independent run-outs (DR-X3-7).
7. GB-B2-2 arithmetic corrected to −59.79 (DR-X3-6). gamma written as a factor (FE-32), not WACC (IW, by_agy).
8. Power: R1 G-M1-GYM-POWER (.90/.01) re-scoped to per-StudyDecl (DR-16). FE-25 both settings stated.
9. W2: B2 had W2 default at M3; used DR-I-M2/FE-10 (fixture M3, scored M5). Capital seat M4, dev-lane scored
   (`gate_eligible=false`), battery-scored M5 (FE-26).
10. C072's blending delta is $/bbl of blended gasoline on a 100 kb/d pool, not crude charge; stated it explicitly
    (~$0.05/bbl crude at 200 kb/d).

New IDs and grammar (R1 grammar; for D12/D13):
- SeasonKind `Company`: SeasonId `<battery>/<W1|W2|W3>.<Ops|Planning|Reliability|Capital|Company>.<k>`.
- FORL-REF-716 mark_dimension_unqualified (exit 3); 717 confirmation_block_reused (exit 6); 718
  mark_free_check_missing_or_disagrees (exit 8). 707 trigger amended to "missing required fixed forecast slot".
  D6's 113-116/201/205 collisions are not in the 7xx range.
- OPEN-GYM-11 (Company-season token ratio vs BET-10), OPEN-GYM-12 (missing-slot scoring rule).
- CurriculumId `CUR-<name>-v<k>`; types SeedBlockId, ArenaSecret, MarkFreeCheck, PoolColumns (renamed `AttributionColumns` in round EDR), SlotFill.
- Numeric TARGETS I introduced: PolicyIr <= 64 rules, <= 8 comparisons per guard; forecast coverage >= 95%;
  Company-season per-seat decision counts (391/yr) [U]. Goodhart default threshold max(25%|Δ|, MDE) adapts OPEN-B2-1.

Departures / my derivations (labelled TOY or DERIVATION in text):
- FOIL-2 3-month inventory example (−$1.09M vs raw +$26.40M) is constructed; values TOY.
- MDE table from B7 sigmas (DERIVATION [U], DR-X7-7); N for $0.25/$0.10 per bbl; reliability flagship 48–96 ry
  (C072 x 1.8957). FOIL-1 z = −1.97 from T2 (passes .05, fails .01). R2 recomputed: z = −1.965, a nominal dev
  catch but not a powered one (§36.6); reliability is now 25.51–51.02 / 48.36–96.72 years per arm (§38.5).
- IW-27 worked numbers (P(H<=12m) 7.7%, P(H>10y) 44.9%/46.3%). Exposure SE $2.92M over 30 seasons (TOY).
- Ops seasons placed at M2 (Day-clock qualification FE-10; BET-10 at M2) — not explicit in sources.
- Company season phasing (M3 test, M4 W1 scored with Capital reference-cast, M5 full/W2) is my design.

Round 2 (R2-G V–VII; R2_agy_1 and R2_cod_1; disposition in planning/reviews/R2_G_V_VII_DISPOSITION.md):
- New IDs: G-GYM-10 (handoff round-trip liveness, M1); `MoveBatch` with `max_moves_per_wake` (WakePolicy, default 8);
  `StandingOrderOp` {Install, Replace, Revoke} and `renew_lead_ns`; `HandoffId`, `HandoffState`, `HandoffResponse`;
  `HandoffKind::{FeasibilityCheck, InterSiteTransfer, CapitalAllocation, LiquidityAlert}`;
  `WakeTrigger::{HandoffResolved, OrderExpiring, OrderFallbackFired}`; `AgentMove::{HandoffReply, ModelUpdate}`;
  `Abstain.wake_on`; `AuditCostColumns`; `K_voi` (default 5); `SeedParentMap` and `stratum_plan` in `StudyDecl`;
  `MarkFreeCheck` interval fields; `RankAgreement` {Agreement, Disagreement, Indeterminate}.
- No new refusal code. 702 gains subcase `move_batch_over_cap` (follow-up to §60.9 to register the subcase).
- Statistical rules made exact (R2-cod_1-01..13, -18): FOIL-7 ε tolerance; one-sided foil margin test with frozen
  alternative and certified power; deterministic placebo; TOST at 100(1 − 2α_eff)%; IW-27 tail-widened intervals
  and bucket timing; parent-level inference unit; frozen estimator and SigmaReceipt; barrel basis; zero-event
  convention. LQ-R2G-1 (ruled): the spine's FE-25 is corrected to the unrounded flagship range 1.30–3.26 (the earlier
  1.33–3.22 was rounded-dev × 1.8957).
- Dedupes: §34.3 same-tick rule now points to §25.4; §39.3 W3 conduct points to §33.5 and §47.

Round EDR (external deep review; EDR-D; disposition in planning/reviews/EDR_D_DISPOSITION.md):
- FE-34 home: §37.8 rewritten. New types: `PrimaryUtility` {OwnerValue, OperatingCash}, `SecondaryTask::MarketNeutralSkill`,
  `MatchedUninformedBenchmark` (MUB), `AttributionColumns` (alias `PoolColumns`). Equations (37.4a) declared drift,
  (37.4b) E = E_drift + E_innov, (37.4c) increment over the MUB, (37.5) MNS_raw (the former mean_pool_delta),
  (37.5b) MarketNeutralSkill, (37.6) OwnerValue and Δ_OV. Ranking: lower bound of Δ_OV within the mandate (§38.6, §40.4).
- FOIL-7 redefined as the information-free speculator (§36.4, §37.8): MUB ε rule with undeclared-drift and planted-leak worlds.
- §37.7: `AvoidabilityWitness`, `Avoidability`, `ForcedAtCurrentState`; FX-EDR-13; `TailRiskContract`, `TailEstimate`.
- §37.3: `MarkLine.{disposition, value_curve, bridge_mismatch}`; market-mark admission and continuation qualification.
- §35.5: `DecisionServiceModel`; mandatory items on FE-39's `ObligationQueue`; `WakeTrigger::OrderFallbackFired.infeasible`.
- §38.3: `ControlMean`, `ControlVariateSpec`; §38.6: `SamplingLawReceipt`, `ArmWeightRelation`, `LawKind` in receipts.
- §38.2 `StudyDecl` gains `utility`, `secondary`, `entitlement` (EDR C10, §24.9 home), `sampling_law`.
- New subsections: §35.13 (A08, G-XT-08), §36.9 (A06, G-XT-06), §38.9 (operating characteristics).
- Keys cited (EDR-7): avoidability_witness_missing, executable_arbitrage_in_world, sampling_model_undeclared,
  control_mean_population_mismatch, obligation_queue_overflow.

Cross-refs assumed:
- Part III §20 (custody specs), §27 (OPEN-CLK-01 same-tick classes, D6); Part IV §28.3/§28.7 (rungs, IMP-1), §29,
  §30, §31 (HedgeMandate); Part VI §41 (verbs, MCP), §43 (DecisionCard), §44–§46 (Warrant, INV-WAR-3, GATE-WAR-03,
  G-SG-01/04), §45 (forl-policy artifacts); Part VII §49 (vintage refusal code), OPEN-OWN-20; D13 owns the canonical
  GATE-Q001 row; D12 settles refusal codes; B7 gauntlet (§64–§66) owns G-VV-RGX-02.
```
