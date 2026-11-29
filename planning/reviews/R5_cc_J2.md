# R5 review: cc_J2, the justification re-check

Reviewer cc_J2 (Claude subagent), round 5 (confirmation). Brief: `planning/reviews/REVIEW_BRIEF.md`, "Round 5
(confirmation)", row cc_J2. Sample: 12 decisions drawn with `random.Random(20261131)`, with round 4's 20 excluded:
3 ADRs, 3 FE amendments and 6 DESIGN lines. The protocol and scoring bar are round 4's (`R4_cc_J.md`, "Scoring
table"), so the shares can be compared. The draw script, its output and the file hashes are at the end.

`-` lines quote `planning/plan_parts/*.md`, `planning/plan_parts/gen_partXI/beads_*.txt` or `planning/PLAN_SPINE.md`
exactly. Each hunk header names its file, and every `-` line was checked by exact whole-line match against that file
at the hashes below. This file re-proposes nothing settled in `R4_*_DISPOSITION.md`, `R4_SWEEP.md` or
`INTEGRATOR_BRIEF_R4.md` rulings 1–15. R5-cc_J2-08 touches ruling 15, and says why.

**Result.** JUSTIFIED 5 · THIN 4 · MISSING 0 · INCONSISTENT 3. There are 14 proposals: 3 medium and 11 low, of which
4 are STRUCTURAL and 10 MARGINAL.

Every sampled decision now has a reason somewhere in the plan, so MISSING is 0, against 1 in round 4. The three
INCONSISTENT decisions all have a sound reason at their home. Each drifted because a later rule landed in its home
but not at an older citing site:
- §57's `UtcInstant` exists, but the stamp and Part VII's receipts still type UTC as `SimTimeNs`;
- §46.2 says DC-SIS has no agent path in either universe, but §35.3 and §46.1 let a gym agent run every class;
- §49.3's D10-v2 rights admit Tier B-attribution to public products, but §8.3 still says "Tier-A rights only".

Each of the three changes a contract that a builder would code against, so on these three points the plan is not yet
at steady state. None changes the architecture. Everything else found is wording or a cross-reference.

---

## Proposals (ordered by severity)

### R5-cc_J2-01 · ADR-024: UTC instants are typed `SimTimeNs`, so INV-RET-10's `compile_fail` test cannot exist

- **Target.**
  - `02_partII.md`:
    - §9.1, the stamp ("On TimeAxis::Utc the same i64 fields hold nanoseconds since the Unix epoch");
    - §12.9, the failure row "Simulated and wall-clock time compared" and the OPEN-RET-06 row.
  - `12_partIX.md` §57.4, the `QuadTemporalStamp` declaration.
  - `10_partVII_appI.md`:
    - §49.6, the stamp copy and `as_known_at`;
    - §49.4, `FetchReceipt` and the source-health struct;
    - §49.7, the archive snapshot;
    - §52.4, `release_due_utc` and `Resolution`.
  - `ForecastRegistration` in `02_partII.md` §10.2 (`horizon: (SimTimeNs, SimTimeNs)`, `recorded: SimTimeNs`,
    `release_due: SimTimeNs`, on "Utc (public ledger) | Sim(WorldId) (gym ledger)") becomes generic in the same way.
    No diff is given for it, because the change is mechanical.
- **Category.** Correctness and consistency. **Severity.** Medium · **STRUCTURAL** (a `forl-types` contract and an M0
  invariant test). **Sampled decision.** ADR-024 (row 3).
- **Rationale.**
  1. **The plan already rules that the two times are separate types.**
     - ADR-024 defines `SimTimeNs(i64)` as "nanoseconds since the world epoch" (spine §6).
     - §57.4 adds a separate `UtcInstant(pub i64)`, "signed ns since the UTC epoch".
     - §57.5 INV-TIME-04 says `TimeAxis::Sim` and `TimeAxis::Utc` "never compare (C030) | type | compile error".
       §9.9 INV-RET-10 is "types; `compile_fail` | M0".
     - Part VI already follows the rule: "UtcInstant is the forl-types UTC instant (signed epoch nanoseconds,
       TimeAxis::Utc); it cannot take SimTimeNs" (§44.3). Its warrant and dispatch types use `UtcInstant`.
     - BD-030's acceptance asks to "Check that `UtcInstant` and `SimTimeNs` cannot be substituted and that UTC stamps
       preserve their axis".
  2. **The stamp does not follow it.**
     - §9.1 types every instant field `SimTimeNs` and stores Unix-epoch nanoseconds in those fields on the UTC axis.
       It defers "the type split" to OPEN-RET-06 and §57.
     - §57.4 repeats that layout.
     - Part VII types five UTC fields as `SimTimeNs`: `fetched_utc`, `expected_next_utc`, `retrieved_utc`,
       `release_due_utc` and `resolved_utc`.
     - With this layout, `a.available < b.available` compiles for a public stamp against a gym stamp. The
       `compile_fail` test that INV-RET-10 promises at M0 therefore cannot be written.
     - Two builders would diverge. One who follows §57.5 writes a type test that never fails to compile. One who
       follows §9.1 writes a run-time check of the axis tag. §12.9's "Compile error or refusal" records that hedge.
  3. **It breaks ADR-024's own definition.** A `SimTimeNs` on the UTC axis does not hold "ns since the world epoch".
  4. **§57 has ruled, so the fix needs no new type.** `UtcInstant` exists, so the `UtcNs` half of OPEN-RET-06 is
     stale. The fix uses only types the plan already defines:
     - make the stamp generic over its instant type;
     - a gym stamp is `QuadTemporalStamp<SimTimeNs>`, a public stamp `QuadTemporalStamp<UtcInstant>`;
     - two `Sim` stamps from different worlds still share a type, so that case stays a run-time refusal. That is what
       "or refusal" can keep meaning.
  5. **[U]** I did not check whether any gym caller passes world time to `as_known_at`. A caller that does needs an
     explicit conversion from world time to UTC, and the plan defines none.

```diff
@@ plan_parts/02_partII.md · §9.1 @@
-pub enum TimeAxis { Sim(WorldId), Utc }       // C030: never mixed (INV-RET-10)
-pub struct QuadTemporalStamp {                // R1 §4.1; E024
-    axis: TimeAxis,
-    valid: (SimTimeNs, SimTimeNs),            // physical-valid interval [start, end): when the state held
-    collected: Option<SimTimeNs>,             // sample, gauge, analyzer frame or survey time; None if no sampling lag
-    available: SimTimeNs,                     // first instant a decision-maker in this company or world could see it
-    recorded: SimTimeNs,                      // ledger commit, tied to a store anchor (§9.4)
-    vintage: Option<VintageId>,               // publication vintage of a revised series
-}
-// Invariant: collected ≤ available (INV-SP-06). recorded may precede available (books closed at day +k are
-// recorded at close and shown to seats later) or follow it (a backfilled archive). On TimeAxis::Utc the same i64
-// fields hold nanoseconds since the Unix epoch (the type split is OPEN-RET-06, §57).
+pub enum TimeAxis { Sim(WorldId), Utc }       // C030: never mixed (INV-RET-10)
+pub trait AxisInstant: Copy + Ord {}          // sealed: SimTimeNs (TimeAxis::Sim), UtcInstant (TimeAxis::Utc); §57.4
+pub struct QuadTemporalStamp<T: AxisInstant> { // R1 §4.1; E024
+    axis: TimeAxis,                           // Sim(WorldId) iff T = SimTimeNs; Utc iff T = UtcInstant (checked at
+                                              // construction and at decode)
+    valid: (T, T),                            // physical-valid interval [start, end): when the state held
+    collected: Option<T>,                     // sample, gauge, analyzer frame or survey time; None if no sampling lag
+    available: T,                             // first instant a decision-maker in this company or world could see it
+    recorded: T,                              // ledger commit, tied to a store anchor (§9.4)
+    vintage: Option<VintageId>,               // publication vintage of a revised series
+}
+// Invariant: collected ≤ available (INV-SP-06). recorded may precede available (books closed at day +k are
+// recorded at close and shown to seats later) or follow it (a backfilled archive). A gym stamp is
+// QuadTemporalStamp<SimTimeNs> and a public one QuadTemporalStamp<UtcInstant>; comparing the two does not compile
+// (INV-RET-10, INV-TIME-04). Sim stamps of two worlds share a type, so that mix stays a run-time refusal (§12.9).
@@ plan_parts/02_partII.md · §12.9 @@
-| Simulated and wall-clock time compared | INV-RET-10 | Compile error or refusal |
+| Simulated and wall-clock time compared | INV-RET-10; INV-TIME-04 | Compile error for `Sim` against `Utc` (`QuadTemporalStamp<SimTimeNs>` against `<UtcInstant>`); run-time refusal for two worlds' `Sim` axes, which share a type |
-| OPEN-RET-06 | Claim-level `ClaimState` versus R1's channel `KnowledgeState`; `UtcNs` as a distinct type | Two types with the projection of §11.1; one i64 field with an axis tag until §57 rules |
+| OPEN-RET-06 | Claim-level `ClaimState` versus R1's channel `KnowledgeState` | Two types with the projection of §11.1. The wall-clock half is closed: §57.4's `UtcInstant` is the UTC type and stamps are generic over it (§9.1) |
@@ plan_parts/12_partIX.md · §57.4 @@
-pub enum TimeAxis { Sim(WorldId), Utc }                                // C030: never mixed
-pub struct QuadTemporalStamp { axis: TimeAxis, valid: (SimTimeNs, SimTimeNs), collected: Option<SimTimeNs>,
-                               available: SimTimeNs, recorded: SimTimeNs, vintage: Option<VintageId> }   // E024
+pub enum TimeAxis { Sim(WorldId), Utc }                                // C030: never mixed
+pub trait AxisInstant: Copy + Ord {}                                   // sealed: SimTimeNs, UtcInstant (§9.1)
+pub struct QuadTemporalStamp<T: AxisInstant> { axis: TimeAxis, valid: (T, T), collected: Option<T>,
+                               available: T, recorded: T, vintage: Option<VintageId> }   // E024; T matches axis
@@ plan_parts/10_partVII_appI.md · §49.6 @@
-// Spine name SimTimeNs (ADR-024); R1 writes Tick.
-pub struct QuadTemporalStamp { axis: TimeAxis /* Utc for public data */, valid: (SimTimeNs, SimTimeNs),
-    collected: Option<SimTimeNs>, available: SimTimeNs, recorded: SimTimeNs, vintage: Option<VintageId> }
-fn as_known_at(source: SourceId, key: PropertyKey, t_dec: SimTimeNs) -> Result<PublicObservation, Refusal>;
+// Public data is stamped on the UTC axis: QuadTemporalStamp<UtcInstant> (single home §57.4; §9.1). ADR-024's
+// SimTimeNs is world time only; R1 writes Tick.
+fn as_known_at(source: SourceId, key: PropertyKey, t_dec: UtcInstant) -> Result<PublicObservation, Refusal>;
@@ plan_parts/10_partVII_appI.md · §49.4 @@
-pub struct FetchReceipt { source_id: SourceId, route: String, fetched_utc: SimTimeNs /* TimeAxis::Utc */,
+pub struct FetchReceipt { source_id: SourceId, route: String, fetched_utc: UtcInstant,
-    expected_next_utc: SimTimeNs, grace_window: SimDurationNs, health: SourceHealth /* §49.2 */ }
+    expected_next_utc: UtcInstant, grace_window: SimDurationNs, health: SourceHealth /* §49.2 */ }
@@ plan_parts/10_partVII_appI.md · §49.7 @@
-    source_ids: Vec<SourceId>, url: String, retrieved_utc: SimTimeNs,
+    source_ids: Vec<SourceId>, url: String, retrieved_utc: UtcInstant,
@@ plan_parts/10_partVII_appI.md · §52.4 @@
-    release_due_utc: SimTimeNs, target: TargetSpec /* quantity, unit, aggregation, region */,
+    release_due_utc: UtcInstant, target: TargetSpec /* quantity, unit, aggregation, region */,
-pub struct Resolution { question_id: QuestionId, vintage: VintageId /* snapshotted */, value: Quantity, resolved_utc: SimTimeNs }
+pub struct Resolution { question_id: QuestionId, vintage: VintageId /* snapshotted */, value: Quantity, resolved_utc: UtcInstant }
```

### R5-cc_J2-02 · ADR-020: §46.2 gives DC-SIS "no agent path in either universe", but §35.3 and §46.1 let a gym agent run every class

- **Target.**
  - `08_partV.md` §35.3, "Authority in the gym" ("an agent may run any class at any level the battery allows
    (ADR-020)").
  - `09_partVI.md`:
    - §46.1, the Gym row;
    - §44.6, INV-WAR-12.
  - `04_partIII_b.md` §16.8, the last row ("DC-REG, DC-SIS: never written").
- **Category.** Consistency. **Severity.** Medium · **STRUCTURAL** (a registry invariant and the gym action space).
  **Sampled decision.** ADR-020 (row 2).
- **Rationale.** ADR-020's reason is sound, and §0.8 agrees with spine §6: the human root is a legal and safety fact
  for safety layers (C084–C087, C099, C118). The citing sites disagree about which classes an agent can use in the
  gym.
  - **Sites that exclude DC-SIS.**
    - §46.2 makes DC-SIS, trips and relief "environment-owned; a trip is an outcome, never an agent move | Band A has
      no agent path in either universe (E080)".
    - §35.2's UnitEngineer row says "no SIS verb exists (DC-SIS has no seat; E080)".
  - **Sites that admit it, read literally.**
    - §35.3: "Under `AuthorityUniverse::Gym` an agent may run any class at any level the battery allows (ADR-020).
      The exceptions are never-delegable acts".
    - §46.1: "every seat and every class in lane G, including classes with no real agent path".
  - **The invariant does not cover the gym.** INV-WAR-12 checks only "an empty real-lane verb set" for DC-SIS and
    DC-REG. Nothing at registry load stops a gym DC-SIS verb.
  - **DC-REG is described two ways.** §16.8 gives DC-REG no seat ("—") and says "never written". §46.2 makes DC-REG
    "core action space" in the gym, and §35.2 gives the UnitEngineer "DC-REG (gym regulatory-loop setpoints only ...)".
    FORL-REF-401 is `isa_l0_l2_or_sis_write` (§41.8), a refusal for writes to a real plant, so "never written" holds
    only for the real plant.

  Two readers would build different gym action spaces. §46.2's rule for the gym, "operating outside a safe limit is a
  verdict, never a price (C095)", holds only if no agent can move a trip. The fix follows the two specific sites
  (§46.2, §35.2) and makes the general sites say so. INV-WAR-12 gains the gym half for DC-SIS, so the rule is checked
  at registry load, not just stated.

```diff
@@ plan_parts/08_partV.md · §35.3 @@
-Under `AuthorityUniverse::Gym` an agent may run any class at any level the battery allows (ADR-020). The exceptions
-are never-delegable acts, which only an environment-run simulated principal performs (§39.5). `GymAuthority`
+Under `AuthorityUniverse::Gym` an agent may run any class at any level the battery allows (ADR-020). The exceptions
+are DC-SIS, which has no agent verb in either universe (trips are environment outcomes, §46.2; E080), and
+never-delegable acts, which only an environment-run simulated principal performs (§39.5). `GymAuthority`
@@ plan_parts/09_partVI.md · §46.1 @@
-| Gym | every seat and every class in lane G, including classes with no real agent path, with environment-run principals for human acts | **DESIGN** | B2; B4 §6.2; E094 |
+| Gym | every seat and every class in lane G except DC-SIS (environment-owned, §46.2; E080), including DC-REG, which has no real agent path; environment-run principals perform human acts | **DESIGN** | B2; B4 §6.2; E094 |
@@ plan_parts/09_partVI.md · §44.6 @@
-  witness rule (§44.4), and DC-SIS and DC-REG must carry an empty real-lane verb set. B4's unamended table fails this check for DC-SPOT, DC-HEDGE and DC-RIN-TRADE, which is why
+  witness rule (§44.4), DC-SIS and DC-REG must carry an empty real-lane verb set, and DC-SIS an empty gym verb set (§46.2; E080). B4's unamended table fails this check for DC-SPOT, DC-HEDGE and DC-RIN-TRADE, which is why
@@ plan_parts/04_partIII_b.md · §16.8 @@
-| Regulatory control loops, safety instrumented systems | DC-REG, DC-SIS: never written (FORL-REF-401) | — | — |
+| Regulatory control loops, safety instrumented systems | DC-REG: gym setpoint moves only (§46.2); DC-SIS: no agent verb in either universe, trips are environment outcomes (E080); neither is ever written to a real plant (FORL-REF-401) | UnitEngineer (DC-REG, gym only; §35.2) | — |
```

### R5-cc_J2-03 · Rights: §8.3 admits public products on "Tier-A rights only"; §49.3 rule 5 and INV-DATA-08 admit Tier B-attribution

- **Target.** `02_partII.md` §8.3, Use admission, the row "Publish a public product". An optional hunk on
  `PLAN_SPINE.md` §9 FE-09.
- **Category.** Consistency. **Severity.** Medium · **STRUCTURAL** (the publication guard's admission rule).
  **Sampled decision.** The rights classification (`10_partVII_appI.md:60`, row 9).
- **Rationale.** The rights classification is well reasoned at its home: §49.3, "Why not a ladder", says licences are
  independent obligations and share-alike can make a result unpublishable (FE-09; C051).
  - **The current rule (D10-v2).** After the lead's ruling on DR-X1-17, public promotion admits:
    - TIER-A;
    - TIER-B-attribution, with its notices;
    - TIER-B-share-alike, only under the same licence.

    This is §49.3 rule 5, and §49.9 INV-DATA-08 enforces it with refusal 508. §49.3 also records that "FE-09's
    Tier-A-only rule covers market factors only".
  - **§8.3 still has the old rule.** Its "Publish a public product" row says "Tier-A rights only", with no scope.
    Part II's own §7.6 already scopes the rule: "their public promotion uses Tier-A rights only (FE-09); non-market
    public products follow §49.3's Tier A / Tier B-attribution rules".
  - **Two readers would build different guards.**
    - A guard built from §8.3 refuses a COA-derived public product.
    - A guard built from §49.3 admits it, as §15.3 ("shipped with attribution") and §48.13 ("publishable with the
      notice") require.
  - **The spine is the likely origin.** Its FE-09 sentence ("public promotion uses Tier-A rights only") is probably
    where §8.3's wording came from. The plan reads that sentence as scoped to market factors. The optional hunk makes
    the spine say so; the spine is lead-owned.

```diff
@@ plan_parts/02_partII.md · §8.3 @@
-| Publish a public product | per product | public lanes; world claims labelled | — | Tier-A rights only; no tenants or walls; obligations compatible | publication guard (C081, C109; §52) |
+| Publish a public product | per product | public lanes; world claims labelled | — | §49.3 rule 5: Tier A, Tier B-attribution with its notices, Tier B-share-alike only under the same licence; Tier A only for EIA-derived market factors and Contango/M1 acceptance (FE-09 as scoped; INV-DATA-08); no tenants or walls; obligations compatible | publication guard (C081, C109; §52) |
@@ PLAN_SPINE.md · §9 FE-09 (optional, lead-owned) @@
-  and in M1 market acceptance; public promotion uses Tier-A rights only.
+  and in M1 market acceptance; public promotion of those factors uses Tier-A rights only (other public products:
+  Part VII §49.3 rule 5, the lead's ruling on DR-X1-17).
```

### R5-cc_J2-04 · Water: `EffluentReport.production_kbbl` is a bare `i64` volume with no `VolumeBasis`

- **Target.** `05_partIII_c.md` §22.5, `EffluentReport`.
- **Category.** Correctness. **Severity.** Low · **STRUCTURAL** (a field type in a compliance record). **Sampled
  decision.** Water (`05_partIII_c.md:988`, row 8).
- **Rationale.**
  - The allowed load is limit × feed, so the feed volume multiplies into every effluent compliance number.
  - The plan's volume rules do not allow a bare volume:
    - §57.4: "The five volume axes. Every volume carries all five; constructors take no defaults".
    - §57.5 INV-QTY-01 forbids combining volumes whose basis differs.
    - §57.7 lists "A volume silently defaulted to 60 °F or to gross" as a failure mode.
  - `production_kbbl: i64` carries no basis and truncates to whole kbbl.
  - The plan does not say which basis a 40 CFR 419 permit states for feed [U]. The fix makes the basis a declared
    field rather than an implicit one.

```diff
@@ plan_parts/05_partIII_c.md · §22.5 @@
-pub struct EffluentReport { outfall: OutfallId, param: PropertyKey, limit_lb_per_kbbl: Fixed, production_kbbl: i64,
+pub struct EffluentReport { outfall: OutfallId, param: PropertyKey, limit_lb_per_kbbl: Fixed,
+    feed: Amount<MicroBbl<VolumeBasis>> /* the permit's declared feed basis (§57.4); kbbl is a view */,
```

### R5-cc_J2-05 · Water: the home bullet does not say why the limit is production-based; the reason sits two subsections earlier

- **Target.** `05_partIII_c.md` §22.5, the Water bullet.
- **Category.** Clarity. **Severity.** Low · **MARGINAL**. **Sampled decision.** Water (row 8).
- **Rationale.**
  - **The reason exists, away from the home.** §22.2 states it as FACT (RR6 §10.3): "Effluent guidelines (40 CFR 419)
    set production-based limits, in lb per 1,000 bbl of feed, ... by subcategory". §18.6 and §19.4 also cite
    40 CFR 419. Nothing in the plan states a rejected alternative.
  - **The home does not carry it.** The DESIGN bullet states the rule without the reason, so a reader at the home
    cannot tell that the form is regulatory rather than a modelling choice.
  - **The sites agree.** The units match everywhere (lb per kbbl, `limit_lb_per_kbbl`), and FE-28 puts wastewater in
    M1 L1 truth, as the bullet says.

```diff
@@ plan_parts/05_partIII_c.md · §22.5 @@
-- **Water (DESIGN).** Each outfall's limit is production-based: allowed load = limit (lb per 1,000 bbl) × feed
-  (kbbl). Wastewater treatment is part of M1 L1 truth (FE-28: amine, SWS, SRU/TGTU, fuel gas, H₂, steam, flare,
+- **Water (DESIGN).** Each outfall's limit is production-based because the effluent guidelines are (40 CFR 419;
+  §22.2 FACT, RR6 §10.3): allowed load = limit (lb per 1,000 bbl) × feed (kbbl), so permit headroom moves with the
+  crude rate (DERIVED). Wastewater treatment is part of M1 L1 truth (FE-28: amine, SWS, SRU/TGTU, fuel gas, H₂, steam, flare,
```

### R5-cc_J2-06 · Elementary functions: §61.1 cites only the FS source; the reason is in §59.2 and RR4, and §59.2 says "C1 lanes" where §61.1 says C0 and C1

- **Target.** `12_partIX.md` §61.1, the "Elementary functions" row; §59.2, the `fs-math` row.
- **Category.** Clarity. **Severity.** Low · **MARGINAL**. **Sampled decision.** `12_partIX.md:986` (row 11).
- **Rationale.**
  - **The decision is right and enforced the same way everywhere:**
    - §60.5 L-8 `check-libm`;
    - the §61.5 hazard table;
    - G-NUM-01 at M0 (§61.6, §66.9);
    - BD-090 and BD-293;
    - §16.9 INV-PS-04, as settled by R4-agy_1-10.
  - **The reason sits elsewhere.**
    - §59.2 quotes fs-math as "bit-identical on every conforming target by construction".
    - RR4 §2.6 says the lab runtime "does nothing about platform-libm transcendentals".
    - §61.5 requires C0 ledgers to replay across ISAs.
    - The rejected alternative, a pinned libm crate, survives only in a settled drafter note (04, after §19.10).
  - **A nit in §59.2.** It says "C1 lanes call", which a reader could take to exempt C0.

```diff
@@ plan_parts/12_partIX.md · §61.1 @@
-| Elementary functions | `fs-math` strict `det` functions in C0 and C1 lanes; platform libm banned there | **DESIGN** | `fs-math/src/lib.rs:1-12` |
+| Elementary functions | `fs-math` strict `det` functions in C0 and C1 lanes; platform libm banned there. Why: `det` is "bit-identical on every conforming target by construction" (§59.2), which C0 cross-ISA replay needs (§61.5; G-NUM-01); the runtime gives no libm determinism (RR4 §2.6). Rejected: a pinned libm crate (R4-agy_1-10) | **DESIGN** | `fs-math/src/lib.rs:1-12`; RR4 §2.6 |
@@ plan_parts/12_partIX.md · §59.2 @@
-  | `fs-math` | `forl-qty` (re-exports `det::{exp, ln, pow …}` at `crates/fs-math/src/det.rs:62, :98, :711` and `canonical_nan`) | C1 lanes call FS's strict-mode functions, "bit-identical on every conforming target by construction" (`fs-math/src/lib.rs:1-12`); platform libm is banned there | fs-ivl, fs-thermochem |
+  | `fs-math` | `forl-qty` (re-exports `det::{exp, ln, pow …}` at `crates/fs-math/src/det.rs:62, :98, :711` and `canonical_nan`) | C0 and C1 lanes call FS's strict-mode functions, "bit-identical on every conforming target by construction" (`fs-math/src/lib.rs:1-12`); platform libm is banned there (§61.1) | fs-ivl, fs-thermochem |
```

### R5-cc_J2-07 · BD-061's liveness test uses `check-libm`, which BD-090 builds, without depending on BD-090; BD-090 is P1 under two P0 beads

- **Target.** `gen_partXI/beads_a.txt`, WP-M0-04 `c0isa` and WP-M0-08 `detcls`. These are BD-061 and BD-090 in
  `14_partXI.md` §72.7; the integrator edits the source and regenerates.
- **Category.** Consistency. **Severity.** Low · **MARGINAL** (a local bead edge; no phase or gate moves).
  **Sampled decision.** `12_partIX.md:986` (row 11).
- **Rationale.**
  - **The missing edge.** BD-061 (P0) says: "Liveness: a planted platform-libm call in a C0 module fails
    `check-libm`." `check-libm` is BD-090's deliverable ("Determinism classes C0–C4 and `check-libm` (L-8)"), but
    BD-061 depends only on BD-058 and BD-026.
  - **The priority inversion.** BD-293, the G-NUM-01 gate record (P0), depends on BD-090 (P1).
  - **The fix is safe.** I parsed the bead sources and checked that BD-061 is not among BD-090's 15 ancestors, so the
    new edge creates no cycle. Both beads stay in M0.

```diff
@@ plan_parts/gen_partXI/beads_a.txt · WP-M0-04 @@
-@ c0isa | 0 | c0prop ci | e2e receipt gate | id=61
+@ c0isa | 0 | c0prop ci detcls | e2e receipt gate | id=61
@@ plan_parts/gen_partXI/beads_a.txt · WP-M0-08 @@
-@ detcls | 1 | vv qty | gate refusal | id=90
+@ detcls | 0 | vv qty | gate refusal | id=90
```

### R5-cc_J2-08 · ADR-018: cited sources do give grounding for gates over dates; cite it (a narrow challenge to ruling 15)

- **Target.** `01_part0_partI.md` §0.8, ADR-018's *Why*.
- **Category.** Clarity. **Severity.** Low · **MARGINAL**. **Sampled decision.** ADR-018 (row 1).
- **Rationale.** Ruling 15 keeps "ADR-018's gates-over-dates reason" as [U] "because they are facts no source
  records". Sources the plan already cites do record grounding, so that premise is partly wrong:
  - **B5 §7** (`planning/brenner/analyses/B5_wedge_data_premortem.md:432`): "M0–M6 are execution phases, never
    calendar months (chemistry ADR-014)". That is where the rule comes from. I did not read chemistry's own reason,
    so it stays [U].
  - **B5 §9.1** (`:482–493`), which §70.14 cites as "B5 §9". Agent swarms remove raw code volume as the bottleneck,
    "leaving five calendar-bound governors": primary-source verification, blind public releases, coupled calibration,
    pilot legal and OT review, and upstream convergence. B5 labels this HYPOTHESIS.
  - **App. L.1 E030** (FACT): mining's M0 was "still unaccepted after 1,471 commits" while its M4–M6 beads were
    closing.

  Together they give the mechanism: elapsed time does not show that the slice a gate tests exists. The proposal keeps
  chemistry's reason as [U] and labels B5 §9.1 HYPOTHESIS. If the lead holds ruling 15 as written, reject this
  proposal; ADR-018 then stays THIN.

```diff
@@ plan_parts/01_part0_partI.md · §0.8 ADR-018 @@
-  *Why:* the calendar is meta §4's "honest reach"; reason for gates over dates not recorded in the source [U]. FE-03
+  *Why:* the calendar is meta §4's "honest reach" (B5 §9, HYPOTHESIS). B5 §7 takes "phases, never calendar months"
+  from chemistry:ADR-014, whose own reason is [U]. B5 §9.1 grounds it: agent swarms remove the code-volume
+  bottleneck and leave five calendar-bound governors (source verification, blind public releases, coupled
+  calibration, pilot legal and OT review, upstream convergence), and mining's M0 was unaccepted after 1,471 commits
+  (App. L.1, E030). Elapsed time therefore does not show that the slice a gate tests exists. FE-03
```

### R5-cc_J2-09 · ADR-028 says 24 prospective quarters "cannot exist before M5"; §70.14 derives that they cannot exist by M6 either

- **Target.**
  - `01_part0_partI.md` §0.8, ADR-028.
  - `13_partX.md` §69.6, the G-M4-CALIB-CLAIM row.
  - `PLAN_SPINE.md` §6, ADR-028.

  ADR-028 is not in the sample. It is a citing site of ADR-018's calendar.
- **Category.** Consistency (a number). **Severity.** Low · **MARGINAL**. **Sampled decision.** ADR-018 (row 1).
- **Rationale.**
  - **The arithmetic.** On ADR-018's calendar, M5 ends at about month 30 and M6 at about month 36. At one distinct
    quarter per three months, about 10 quarters resolve by M5 and 12 by M6. §70.14 says so: "cannot be met
    prospectively at M4, or at M6 (about 12 quarters by 36 months)". 24 quarters need about 72 months from WK0.
  - **Why the wording matters.** "Before M5" is true, but it invites a reader to schedule the claim at M5.
  - **No gate changes.** The claim arm already waits for the quarterly re-test (§66.6).

```diff
@@ plan_parts/01_part0_partI.md · §0.8 ADR-028 @@
-  uses §66.6's named uncalibrated fallback. *Why:* ≥ 24 resolved prospective quarters cannot exist before M5 on
-  ADR-018's calendar; about eight resolve by M4 (R1-cod_1-05; OPEN-DEL-04). *Rejected:* calibration asserted from
+  uses §66.6's named uncalibrated fallback. *Why:* ≥ 24 resolved prospective quarters cannot exist within
+  ADR-018's calendar: about eight resolve by M4 and about twelve by M6 (§70.14; R1-cod_1-05; OPEN-DEL-04). *Rejected:* calibration asserted from
@@ plan_parts/13_partX.md · §69.6 @@
-| G-M4-CALIB-CLAIM (ADR-028; Part XI OPEN-DEL-04) | When can calibration be claimed? ≥ 24 resolved prospective quarters cannot exist before M5 | the claim arm stays open; every forecast-consuming surface uses §66.6's named uncalibrated fallback and says so; G-M4-CALIB-MECH alone is the M4 exit item | the quarterly re-test; it promotes automatically once ≥ 24 resolved quarters are spanned and the cluster-robust sequential interval lies wholly inside [0.72, 0.88] (§10.6; lead ruling R4-13) |
+| G-M4-CALIB-CLAIM (ADR-028; Part XI OPEN-DEL-04) | When can calibration be claimed? ≥ 24 resolved prospective quarters cannot exist within the M0–M6 calendar (about 12 by M6, §70.14) | the claim arm stays open; every forecast-consuming surface uses §66.6's named uncalibrated fallback and says so; G-M4-CALIB-MECH alone is the M4 exit item | the quarterly re-test; it promotes automatically once ≥ 24 resolved quarters are spanned and the cluster-robust sequential interval lies wholly inside [0.72, 0.88] (§10.6; lead ruling R4-13) |
@@ PLAN_SPINE.md · §6 ADR-028 @@
-  - **ADR-028 — Scoped calibration exit.** G-M4-CALIB's "≥ 24 resolved prospective quarters" cannot be met before M5
-    on the ADR-018 calendar (about eight quarters resolve by M4; round-1 review R1-cod_1-05, Part XI OPEN-DEL-04).
+  - **ADR-028 — Scoped calibration exit.** G-M4-CALIB's "≥ 24 resolved prospective quarters" cannot be met within
+    the ADR-018 calendar (about eight quarters resolve by M4 and about twelve by M6; round-1 review R1-cod_1-05,
+    Part XI OPEN-DEL-04).
```

### R5-cc_J2-10 · FE-22: the verb-list change has no reason at its home

- **Target.** `09_partVI.md` §41.5, the FE-22 paragraph.
- **Category.** Clarity. **Severity.** Low · **MARGINAL**. **Sampled decision.** FE-22 (row 5).
- **Rationale.** The spine states the rule, and §41.5 lists the four changes but not their cause. The cause is in the
  source of FE-22, FE_agy1 H-5 (`planning/brenner/analyses/FE_agy1_meta.md:79`):
  - B4 put `what_binds` in `ask`, which ships flagged off, so the binding-constraint verb was unreachable.
  - `explain` already held seven tools, `flips` among them, so adding `what_binds` there would break the ≤ 7 cap
    (§41.1: "Seven task clusters of ≤ 7 tools each").

  The current `explain` row has exactly seven tools (why, trace, why_not, what_binds, diff_plans, blame_gap,
  explain_refusal), which confirms the arithmetic.

```diff
@@ plan_parts/09_partVI.md · §41.5 @@
-FE-22 changes to B4's list: `warrant_show` appears once (base), `handover` takes its place in `orient`, `what_binds`
-moves out of `ask`, and `flips` becomes the `--flips` view of `why_not`. Information purchases (assay, retest,
+FE-22 changes to B4's list. B4 put `what_binds` in `ask`, which ships flagged off, so the binding-constraint verb was
+unreachable; `explain` already held seven tools with `flips`, so moving `what_binds` there alone would break the ≤ 7
+cap (FE_agy1 H-5). The changes: `warrant_show` appears once (base), `handover` takes its place in `orient`, `what_binds`
+moves out of `ask`, and `flips` becomes the `--flips` view of `why_not`. Information purchases (assay, retest,
```

### R5-cc_J2-11 · FE-32: "1/(1+r)" is a one-year factor; on the monthly periods of §37.6 it misprices by 7%

- **Target.**
  - `PLAN_SPINE.md` FE-32;
  - `08_partV.md` §37.6;
  - `13_partX.md` §69.2 OPEN-OWN-14;
  - `gen_partXI/beads_b.txt` (BD-165);
  - `15_appendices.md` §D.4.
- **Category.** Correctness of a stated formula. **Severity.** Low · **MARGINAL**. **Sampled decision.** FE-32
  (row 6).
- **Rationale.**
  - **The home's convention is right.** §37.6, Convention (R2): "exp(−rΔ) for a continuous annual rate r, or
    (1 + r_eff)^(−Δ) for an effective annual rate".
  - **The short form is not.** "1/(1+r)", repeated at five sites, equals the convention only when Δ is one year.
  - **The size of the error, at r = 8% and a one-month period:**
    - 1/(1.08) = 0.9259, which prices the first month's $100 at $92.59;
    - e^{−r/12} gives $99.34, the figure in §37.6;
    - 1.08^(−1/12) gives $99.36 (recomputed).
  - **The error is in the source too.** FE_agy1 L-2, which raised the erratum, also wrote "1/(1+WACC) (0.9259)"
    (`FE_agy1_meta.md:99`). A coder taking the bead text literally would code the yearly factor.

```diff
@@ PLAN_SPINE.md · §9 FE-32 @@
-- **FE-32 (LOW, γ erratum).** IW-27's γ is the per-period discount **factor** (γ = e^{−rΔt} or 1/(1+r)), never the rate
+- **FE-32 (LOW, γ erratum).** IW-27's γ is the per-period discount **factor** (γ = e^{−rΔt} or (1+r)^(−Δt) for a period of Δt years), never the rate
@@ plan_parts/08_partV.md · §37.6 @@
-- **γ is a discount factor, never r (FE-32).** γ = e^{−rΔt} or 1/(1 + r). IW and by_agy write γ = WACC, which is
+- **γ is a discount factor, never r (FE-32).** γ = e^{−rΔt} or (1 + r)^(−Δt) (1/(1 + r) only for a one-year period). IW and by_agy write γ = WACC, which is
@@ plan_parts/13_partX.md · §69.2 @@
-| OPEN-OWN-14 | — | IW-27 random-horizon γ | per season kind; global | γ = the declared per-period discount **factor** (e^{−rΔt} or 1/(1+r)), never the rate r = WACC (FE-32 erratum to IW and by_agy). A disagreement withholds promotion | IW-27 on M4 seasons | Reliability and Capital promotion |
+| OPEN-OWN-14 | — | IW-27 random-horizon γ | per season kind; global | γ = the declared per-period discount **factor** (e^{−rΔt} or (1+r)^(−Δt), §37.6), never the rate r = WACC (FE-32 erratum to IW and by_agy). A disagreement withholds promotion | IW-27 on M4 seasons | Reliability and Capital promotion |
@@ plan_parts/gen_partXI/beads_b.txt · BD-165 @@
-A γ = e^{−rΔt} or 1/(1+r) from the season's declared rate; the estimator targets the same discounted estimand on a fixture; promotion use waits for M4. Compare exact capped PV with survival weighting and the sealed drawn-H comparator. Record both means, MC errors and sample variances; verify the variance ordering on an exact small law and use a predeclared tolerance for the sampled case. Include the §37.6 omitted-tail bound.
+A γ = e^{−rΔt} or (1+r)^(−Δt) from the season's declared rate and period (§37.6); the estimator targets the same discounted estimand on a fixture; promotion use waits for M4. Compare exact capped PV with survival weighting and the sealed drawn-H comparator. Record both means, MC errors and sample variances; verify the variance ordering on an exact small law and use a predeclared tolerance for the sampled case. Include the §37.6 omitted-tail bound.
@@ plan_parts/15_appendices.md · §D.4 @@
-  (γ = e^{−rΔt} or 1/(1+r)); with that choice the random-horizon estimator targets the same discounted estimand
+  (γ = e^{−rΔt} or (1+r)^(−Δt)); with that choice the random-horizon estimator targets the same discounted estimand
```

### R5-cc_J2-12 · FE-08: §53.5 makes `fs-blake3` a direct dependency of `forl-matdb`; §59.2, FD-18 and §60.3 put it in `forl-types` only

- **Target.** `11_partVIII.md` §53.5, "FE-08 direct deps of Flange".
- **Category.** Consistency. **Severity.** Low · **MARGINAL**. **Sampled decision.** FE-08 (row 4).
- **Rationale.**
  - **The home says `forl-types` only.** FE-08 asks for the list of direct dependencies, and §59.2's DESIGN table is
    where that list lives. It gives `fs-blake3` → `forl-types` (`Digest32`). FD-18 says "`forl-types` | pin, direct",
    and §60.3's `forl-matdb` row lists only `fs-matdb` and FS `xtask matdb-pack`.
  - **§53.5's FACT does not require a second importer.** `ContentHash` is not re-exported by `fs-matdb`, which is why
    `forl-matdb` needs the type. It does not follow that `forl-matdb` must import `fs-blake3` directly, because
    `forl-matdb` already depends on `types`.
  - **Two ways to fix it.** Either the §53.5 line follows §59.2 (the diff below), or §59.2, FD-18 and the §60.3 row
    all gain `forl-matdb`. The first keeps a single importer.
  - [U] whether `Digest32` is `ContentHash` itself or a conversion from it.

```diff
@@ plan_parts/11_partVIII.md · §53.5 @@
-- **FE-08 direct deps of Flange:** `fs-matdb` and `fs-blake3` in `forl-matdb` (`ContentHash` is
-  `fs_blake3::ContentHash(pub [u8; 32])`, `fs-blake3/src/lib.rs:459`, not re-exported by `fs-matdb`);
+- **FE-08 direct deps of Flange:** `fs-matdb` in `forl-matdb`; `fs-blake3` in `forl-types` only (FD-18, §59.2),
+  which supplies `fs_blake3::ContentHash(pub [u8; 32])` (`fs-blake3/src/lib.rs:459`; not re-exported by `fs-matdb`) to `forl-matdb`;
```

### R5-cc_J2-13 · Failures: §21.8 states the proportional-hazards form as settled; §25.6 marks the form [U] under OPEN-CLK-03

- **Target.** `05_partIII_c.md` §21.8, the hazard bullet.
- **Category.** Cross-reference. **Severity.** Low · **MARGINAL**. **Sampled decision.** `05_partIII_c.md:446`
  (row 7).
- **Rationale.**
  - **The decision is justified.** The mechanism is that deferral raises risk in truth, the anti-Goodhart hook. The
    rejected alternative is event-order-dependent draws. The cost appears in the ESS rule. The oracles recompute:
    ORC-34 gives MTTF 886.227 h, and the TOY example 0.90.
  - **The two sections disagree on status.** §25.6 says "DESIGN [U on the form]", and OPEN-CLK-03's default (§25.9)
    reads "Proportional hazards with declared covariates; cards without them use an unmodulated hazard and label
    deferral effects `Estimated`". §21.8 gives the same form with neither the OPEN item nor the fallback. A card
    author who reads only §21.8 would not label deferral effects `Estimated` when covariates are missing.
  - **Noted, not proposed.** §21.8 keys streams by (seed, equipment, mode, renewal index), while §61.5 lists
    endogenous keys as (equipment, life index, purpose). §21.8 itself equates renewal and life indexes (FE-05).
    Whether "purpose" covers the failure mode is [U].

```diff
@@ plan_parts/05_partIII_c.md · §21.8 @@
-  Deferring maintenance therefore raises risk **in truth**, which is the anti-Goodhart hook (B1 §6.10).
+  Deferring maintenance therefore raises risk **in truth**, which is the anti-Goodhart hook (B1 §6.10). The
+  proportional form is OPEN-CLK-03's default (§25.6, [U] on the form): a card without declared covariates uses an
+  unmodulated hazard and labels its deferral effects `Estimated`.
```

### R5-cc_J2-14 · Custody grade: `OPEN-SP-5` does not parse under the plan's ID grammar; it is `OPEN-SP-05` elsewhere

- **Target.** `05_partIII_c.md` §20.1 (the Custody grade row), §20.5 and §20.12; `04_partIII_b.md` §17.12.
- **Category.** Consistency (an id). **Severity.** Low · **MARGINAL**. **Sampled decision.** `05_partIII_c.md:20`
  (row 12).
- **Rationale.**
  - **The id.** §60.9's ID grammar is `OPEN-<AREA>-<NN>`. §14.9, §27.6 and §27.11 write `OPEN-SP-05`; four live
    sites write `OPEN-SP-5`. The two OPEN rows (§20.12 and §27.11) agree in substance: licensed tables are
    user-supplied, and FORL ships none.
  - **The custody decision itself is justified:**
    - the mechanism: MPMS 11.1 prescribes rounding and iteration steps that change the last digits;
    - the rejected alternative: shipping licensed tables (OPEN-OWN-04);
    - the cost: results labelled `NonCustody`, refusal 209, and RISK-22;
    - a worked example that recomputes exactly: α₆₀ 4.721×10⁻⁴, C_TL 0.99053, GSV 98,855, NSV 98,361 bbl, 13,292 t,
      and ORC-07 S = 0.0972% with V_mix 99,903 bbl.

```diff
@@ plan_parts/05_partIII_c.md · §20.1 @@
-| Custody grade | Public MPMS equations ship; custody-grade rounding needs user-supplied licensed tables, else the result is labelled non-custody | **DESIGN**; OPEN-OWN-04 | RR6 §8.4; OPEN-SP-5 |
+| Custody grade | Public MPMS equations ship; custody-grade rounding needs user-supplied licensed tables, else the result is labelled non-custody | **DESIGN**; OPEN-OWN-04 | RR6 §8.4; OPEN-SP-05 |
@@ plan_parts/05_partIII_c.md · §20.5 @@
-custody_grade_without_licensed_table`, §60.9; OPEN-SP-5; OPEN-OWN-04 default "open equations plus user-table
+custody_grade_without_licensed_table`, §60.9; OPEN-SP-05; OPEN-OWN-04 default "open equations plus user-table
@@ plan_parts/05_partIII_c.md · §20.12 @@
-| OPEN-SP-5 / OPEN-OWN-04 | Licensed MPMS 11.1 rounding, ASTM D2270/D4737 | Public equations plus user-table hooks; custody-grade claims refused without the table |
+| OPEN-SP-05 / OPEN-OWN-04 | Licensed MPMS 11.1 rounding, ASTM D2270/D4737 | Public equations plus user-table hooks; custody-grade claims refused without the table |
@@ plan_parts/04_partIII_b.md · §17.12 @@
-OPEN-SP-5); O-36 runs only with the user's copy. **Passports:** VI, pour, Noack [U] (Contract, ProductMarketer).
+OPEN-SP-05); O-36 runs only with the user's copy. **Passports:** VI, pour, Noack [U] (Contract, ProductMarketer).
```

---

## Scoring table (12 decisions)

The scoring rule is round 4's, unchanged:
- **JUSTIFIED**: the home gives a mechanism, a real rejected alternative, and a cost or risk. The citing sites agree,
  or differ only on a nit noted as a low proposal.
- **THIN**: a reason exists but is partial, or lives away from the home.
- **MISSING**: no reason anywhere in the plan.
- **INCONSISTENT**: whatever the state of the reason, a citing site contradicts the home in numbers, phases, ids or
  owners, so that two readers would build or gate differently.

The citing sites were found by grep in the 15 part files, the spine and the bead sources. DRAFTER NOTES blocks were
read, but they are not counted as sites.

| # | Decision (stratum) | Home | Cited at | Why paragraph? | Alternative real? | Consistent? | §0.8 = spine §6? | Score | Proposal |
|---|---|---|---|---|---|---|---|---|---|
| 1 | ADR-018 phases end on gates; the calendar is for staffing (ADR) | §0.8 (01:402); §70 table; §70.14 | 21 lines: §0.1 rule 3, §0.3, §0.4 item 12, §0.8 (ADR-028), Part IV phase map, §49.7, Part XI intro and §70 table, §70.1, §70.14, BD-287, App A.2; spine §1, §6 | partial: "reason for gates over dates not recorded in the source [U]" (ruling 15). Grounding exists in B5 §7, B5 §9.1 and App. L.1 E030 but is not cited | yes ("month 3" as a gate) | calendar numbers agree in §0.8, spine §6 and the §70 table; nit: ADR-028's "before M5" understates §70.14's bound | yes | THIN | 08, 09 |
| 2 | ADR-020 gym lane G first-class; real lanes per OPEN-OWN-01 (ADR) | §0.8 (01:413); §46.1–§46.2 | 19 lines: §0.4, §1.1, §1.7, §13.8, §35.3, §39.1, §39.5, §41.3, §44.6, App A.2, App E.6; spine §3, §6 | yes: human root is a legal and safety fact for safety layers, a design choice for commercial classes (C084–C090, C099, C110, C118) | yes (a scheduled plant-operations autonomy milestone, NONGOAL-03) | **no**: §35.3 "any class at any level" and §46.1 "every class" against §46.2 "Band A has no agent path in either universe" for DC-SIS; INV-WAR-12 checks only the real lane; §16.8 gives DC-REG no seat while §35.2 and §46.2 make it a gym UnitEngineer class | yes | INCONSISTENT | 02 |
| 3 | ADR-024 time type `SimTimeNs(i64)`; `Tick` retired (ADR) | §0.8 (01:439); §57.1, §57.4 | 36 lines in 15 files: §9.1, §14.4, §16.2, §24.4, §25, §28.5, §34, §41.9, §49.6, §57, §68.2, BD-030, App A.2, App C.2 | partial: two units under one old name (B1 seconds, ADR-003 nanoseconds); reason-for-name [U] (ruling 15) | yes (`Tick`) | **no**: §57.4 `UtcInstant`, INV-TIME-04 "compile error", §44.3 and BD-030 against §9.1, §57.4 and §49.4–§52.4, which store UTC in `SimTimeNs` fields; OPEN-RET-06 still open on a point §57 ruled | yes (spine adds "ns since the world epoch") | INCONSISTENT | 01 |
| 4 | FE-08 nightly-08-31 admission; leaf closure; direct-dependency list (FE) | §59.2 (FE-08 list); §53.5 | 46 lines: §16.2, §16.9, §25.9, §34, §53, §55, §56, §59.2, §60.9, §61, §62, §64–§66, §68.2, §70.17, five WPs, App G.1, App L.2 | yes: X2 type-checked `fs-qty` only on 08-31 (DR-X2-5), the FE-30 reach, host scope versus worker invariance | yes (stay on 07-06; F-TOOL fallback) | nit: §53.5 puts `fs-blake3` direct in `forl-matdb`, §59.2 and FD-18 in `forl-types` only | — | JUSTIFIED | 12 |
| 5 | FE-22 `what_binds` out of `ask`; one `warrant_show` (FE) | §41.5 | 12 lines: §16.2, §41.1, §41.5, §42.4, WP-M1-12, App A.2; spine §9 | none at the home; the cause (an off flag hides the verb; `explain` was full) is in FE_agy1 H-5, outside the plan | yes (B4's list) | yes: `explain` has 7 tools, `orient` has `handover`, `flips` is `why_not --flips` | — | THIN | 10 |
| 6 | FE-32 γ is a per-period discount factor (FE) | §37.6 | 13 lines: §32.3, §37.1, §37.6, §66.6, §69.2, §70.5, WP-M1-08 (BD-165), App D.4, App F.3; spine §9 | yes: the double-discounting argument, the $99.34 fixture, the R2 convention | yes (γ = WACC) | nit: five sites write "1/(1+r)", which is right only for one-year periods | — | JUSTIFIED | 11 |
| 7 | Failures: Weibull/NHPP, condition-modulated, keyed streams (`05_partIII_c.md:446`, DESIGN) | §21.8; single home of the rare-event rules §25.6 | §21.8, §21.11, §25.6, §25.9 OPEN-CLK-03, §61.5, INV-INTEG-04, ORC-34 | yes: deferral raises risk in truth; draws independent of event order | yes (event-order-dependent draws) | nit: §21.8 omits OPEN-CLK-03 and its `Estimated` fallback; key wording versus §61.5 [U] | — | JUSTIFIED | 13 |
| 8 | Water: production-based outfall limits (`05_partIII_c.md:988`, DESIGN) | §22.5 | §18.6, §19.4, §22.2 FACT, §22.5 `EffluentReport` | away from the home: 40 CFR 419 FACT in §22.2 (RR6 §10.3) | not stated | units agree; `production_kbbl: i64` breaks §57.4's basis rule | — | THIN | 04, 05 |
| 9 | Rights classification `tier/right {obligations}`, DESIGN pending counsel (`10_partVII_appI.md:60`, DESIGN) | §49.3 | §7.6, §8.3, §15.3, §28.1, §28.4, §48.2, §48.13, §49.1, §49.3, §49.9 INV-DATA-08, §68 RISK-25, App I | yes: "Why not a ladder" (licences are independent obligations; share-alike makes results unpublishable; FE-09; C051); counts check (242 = 142+5+1+88+1+5; 36 = 26+10) | yes (mining's single chain) | **no**: §8.3 "Tier-A rights only" for any public product against §49.3 rule 5 and INV-DATA-08 (Tier B-attribution admitted); §7.6 and Part IV are correctly scoped | — | INCONSISTENT | 03 |
| 10 | §57 summary: f64 SI physics, exact integer ledgers, orthogonal volume bases, `SimTimeNs` (`12_partIX.md:12`, DESIGN) | §57.1–§57.9 | §14.4, §14.9, §20.1, §57, §60.3 `forl-qty`, the *Applies* lines of ADR-004, ADR-024 and ADR-026, BD-043 | yes: C034 (VER) bases, W-QTY-4 (i64 overflows at 2,625 days, 7.19 years), W-QTY-5 rounding order, W-TIME-1 range | yes (`mass_mg`; f64 money, mining L-6; i64 ledgers) | yes; the W-QTY-1..4 and W-TIME-1 numbers recompute exactly | — | JUSTIFIED | — (UTC typing is under 01) |
| 11 | Elementary functions: `fs-math` strict `det`; libm banned (`12_partIX.md:986`, DESIGN) | §61.1 | §16.9 INV-PS-04, §53.5, §59.2, §60.5 L-8, §61.5, §61.6 G-NUM-01, §66.9, BD-061, BD-090, BD-293 | away from the home: §59.2 ("bit-identical ... by construction"), RR4 §2.6, §61.5 | yes (a pinned libm crate, settled R4-agy_1-10) | yes in substance; nits: §59.2 says "C1 lanes"; BD-061 uses `check-libm` without a BD-090 edge | — | THIN | 06, 07 |
| 12 | Custody grade: public MPMS equations ship; licensed tables are user-supplied (`05_partIII_c.md:20`, DESIGN) | §20.1; §20.5 | §14.9, §17.12, §20.5, §20.12, §27.6, §27.11, §49.3 LANE-PILOT, §57.5 INV-QTY-04, §57.8 OPEN-QTY-01, §60.9 code 209, §66 ORC-26, RISK-22, BD-044 | yes: MPMS 11.1's rounding and iteration change the last digits, so the label is `NonCustody` | yes (shipping licensed tables, OPEN-OWN-04) | yes; nit: `OPEN-SP-5` against `OPEN-SP-05` | — | JUSTIFIED | 14 |

Totals: JUSTIFIED 5 (rows 4, 6, 7, 10, 12) · THIN 4 (rows 1, 5, 8, 11) · MISSING 0 · INCONSISTENT 3 (rows 2, 3, 9).

| Stratum | JUSTIFIED | THIN | MISSING | INCONSISTENT |
|---|---|---|---|---|
| ADR (3) | 0 | 1 | 0 | 2 |
| FE (3) | 2 | 1 | 0 | 0 |
| DESIGN (6) | 3 | 2 | 0 | 1 |

**Numbers recomputed for the sampled decisions.** All of the following match the plan:
- the IW-27 γ table (FE-32): 150.5 months, 7.7%, 44.9%, 691 periods, tail 0.9985%, 149.0, coefficient 1.5028,
  $99.34, 156.42, 719, 46.32% and 67.0%;
- failures: Weibull 0.904, given as 0.90, and ORC-34 886.227 h;
- the IS weights 0.229 and 0.821;
- the MPMS chain and ORC-07 (row 12);
- W-QTY-1 29.38 °API, W-QTY-2 98,008.09 bbl, W-QTY-3 1.00126, W-QTY-4 2,625 days or 7.19 years, and W-TIME-1
  292.27 years and 333,333,333.3 ns;
- the D10-v2 tier counts (row 9).

---

## The draw (reproducible)

**Populations.**
- **ADR.** ADR-001..ADR-028, less round 4's ADR-001, -006, -010, -014 and -022: 23 in all.
- **FE.** FE-01..FE-33, less round 4's FE-03, -11, -13, -20 and -26: 28 in all.
- **DESIGN.** Every line of `planning/plan_parts/01–15_*.md` that matches round 4's label regex, unchanged, less round
  4's 10 DESIGN decisions: 759 in all. The DESIGN-population digest is `95f4cd498c58fb41`.
  - **How the R4 lines are excluded.** Round 4's line numbers refer to the pre-R4 files. The script therefore excludes
    by identity: a key substring that occurs on exactly the R4-drawn line. It also re-derives round 4's draw on the
    pre-R4 snapshots, whose hashes equal those `R4_cc_J.md` lists, and asserts that each key sits on its drawn line.
  - **DRAFTER NOTES.** Counted with `assemble.py`'s rule, no labelled line in the population falls inside a DRAFTER
    NOTES block.

**Quota.** At least 3 per stratum, which uses 9 draws. The remaining 3 are allocated by largest remainder on stratum
size, round 4's rule. With sizes 23, 28 and 759, all three go to DESIGN, giving ADR 3, FE 3 and DESIGN 6.

**Order.** A single `random.Random(20261131)` stream draws `sample(ADR, 3)`, then `sample(FE, 3)`, then
`sample(DESIGN, 6)`, from lists in id order and file:line order.

**Hashes at draw time** (sha256, first 16 hex digits):

| File | Hash |
|---|---|
| 01 | `ea2d615f50589ac2` |
| 02 | `a06a40880f884ca8` |
| 03 | `1951398b03e87977` |
| 04 | `b5fc78bf3ea5d318` |
| 05 | `af1f5a89fbc5a715` |
| 06 | `db5cbd4c9042a3d3` |
| 07 | `ad573d1a91c90dcd` |
| 08 | `88a37b559de68caa` |
| 09 | `11ba3d8c647ce0b5` |
| 10 | `846c6e54a33c3107` |
| 11 | `33f456830416eb83` |
| 12 | `9ffc89f29a5b4470` |
| 13 | `f14fd69f02d282b7` |
| 14 | `b17a47a5579827d4` |
| 15 | `748ba7f99d0f6dbc` |
| `PLAN_SPINE.md` | `ddfe5d47b7f074a9` |
| `gen_partXI/beads_a.txt` | `27d20b02aa94c417` |
| `gen_partXI/beads_b.txt` | `49f203be3bfcb467` |

**Script.** Run it as `python3 -I draw_cc_j2.py planning/plan_parts <pre-R4 snapshot dir>`. The pre-R4 snapshots are
`.bak_pre_dref/*.pre_R4`, copied to a scratch directory.

```python
#!/usr/bin/env python3
"""R5 cc_J2 justification-check draw.

Reproduce: python3 -I draw_cc_j2.py <planning/plan_parts dir> [<pre-R4 snapshot dir>]

Population and label regex are round 4's (R4_cc_J.md, "The draw"), so the two samples are comparable.
Round 4's 20 decisions are excluded: 5 ADRs and 5 FEs by id, and 10 DESIGN lines by identity. The DESIGN
exclusion is by decision, not by line number, because round 4's line numbers refer to the pre-R4 files
(.bak_pre_dref/*.pre_R4, whose hashes equal those R4_cc_J.md lists). Each R4 line is identified by a key
substring that occurs on exactly that R4 line; every current DESIGN line in the same file carrying the key
is excluded. If the optional pre-R4 dir is given, the script re-derives R4's draw there and asserts that
each key sits on the R4-drawn line.
"""
import glob, hashlib, os, random, re, sys

PARTS = sys.argv[1]
PRE_R4 = sys.argv[2] if len(sys.argv) > 2 else None
SEED = 20261131
N = 12
FLOOR = 3
LABEL = re.compile(r"\*\*DESIGN|\|\s*DESIGN\s*\||\*\*[^*\n]*\(DESIGN[^*\n]*\*\*")   # R4's regex, unchanged
FENCE = re.compile(r"^(```+|~~~+)")

R4_ADR = ["ADR-001", "ADR-006", "ADR-010", "ADR-014", "ADR-022"]
R4_FE = ["FE-03", "FE-11", "FE-13", "FE-20", "FE-26"]
R4_DESIGN = [  # (R4 file:line at pre-R4 hashes, identity key)
    ("11_partVIII.md:355", "Correlations run as FORL kernels"),
    ("02_partII.md:560", "| Phasing | **DESIGN.** WK0 skeleton"),
    ("03_partIII_a.md:875", "| Contaminants | TAN, salts"),
    ("08_partV.md:805", "| Marks | `V^π_ref`"),
    ("05_partIII_c.md:22", "| Blend physics |"),
    ("03_partIII_a.md:99", "**Kernel order for a reaction unit (DESIGN).**"),
    ("06_partIII_d.md:85", "| L1 `Estimated` truth |"),
    ("06_partIII_d.md:801", "**Algorithm (DESIGN; B3 §5.1; DR-X2-8"),
    ("09_partVI.md:687", "| Lifecycle | Seven stages"),
    ("09_partVI.md:51", "| Registry | One full-field"),
]


def notes_spans(lines):
    """Line numbers (1-based) inside DRAFTER NOTES blocks, using assemble.py's rule."""
    inside, i = set(), 0
    while i < len(lines):
        m = FENCE.match(lines[i])
        if m and "DRAFTER NOTES" in "\n".join(lines[i:i + 2]).upper():
            j = i + 1
            while j < len(lines) and not lines[j].startswith(m.group(1)):
                j += 1
            inside.update(range(i + 1, j + 2))
            i = j + 1
            continue
        if re.match(r"^#{1,4}\s*DRAFTER NOTES", lines[i], re.I):
            inside.update(range(i + 1, len(lines) + 1))
            break
        i += 1
    return inside


def population(parts_dir):
    out, notes = [], set()
    for path in sorted(glob.glob(os.path.join(parts_dir, "[01][0-9]_*.md"))):
        name = os.path.basename(path)
        if not ("01" <= name[:2] <= "15"):
            continue
        with open(path, encoding="utf-8") as fh:
            lines = fh.read().split("\n")
        ns = notes_spans(lines)
        for n, line in enumerate(lines, 1):
            if LABEL.search(line):
                out.append((f"{name}:{n}", line))
                if n in ns:
                    notes.add(f"{name}:{n}")
    return out, notes


if PRE_R4:   # re-derive round 4's DESIGN draw and check the identity keys
    pre, _ = population(PRE_R4)
    rng4 = random.Random(20261129)
    rng4.sample([f"ADR-{i:03d}" for i in range(1, 29)], 5)
    rng4.sample([f"FE-{i:02d}" for i in range(1, 34)], 5)
    r4_lines = rng4.sample([k for k, _ in pre], 10)
    assert r4_lines == [loc for loc, _ in R4_DESIGN], r4_lines
    pre_text = dict(pre)
    for loc, key in R4_DESIGN:
        assert key in pre_text[loc], (loc, key)
    print("R4 DESIGN draw re-derived on pre-R4 files; all 10 identity keys sit on the drawn lines")

cur, notes = population(PARTS)
excluded = []
for loc, key in R4_DESIGN:
    fname = loc.split(":")[0]
    hits = [k for k, t in cur if k.startswith(fname + ":") and key in t]
    assert hits, (loc, key)
    excluded += hits
    print("exclude", loc, "->", hits)

adrs = [f"ADR-{i:03d}" for i in range(1, 29) if f"ADR-{i:03d}" not in R4_ADR]
fes = [f"FE-{i:02d}" for i in range(1, 34) if f"FE-{i:02d}" not in R4_FE]
design = [k for k, _ in cur if k not in excluded]

# Quota: at least FLOOR per stratum; the rest by largest remainder on stratum size (R4's rule).
sizes = {"ADR": len(adrs), "FE": len(fes), "DESIGN": len(design)}
extra = N - 3 * FLOOR
total = sum(sizes.values())
shares = {k: extra * v / total for k, v in sizes.items()}
quota = {k: FLOOR + int(s) for k, s in shares.items()}
left = N - sum(quota.values())
for k in sorted(shares, key=lambda k: shares[k] - int(shares[k]), reverse=True)[:left]:
    quota[k] += 1

rng = random.Random(SEED)
draw = {
    "ADR": sorted(rng.sample(adrs, quota["ADR"])),
    "FE": sorted(rng.sample(fes, quota["FE"])),
    "DESIGN": rng.sample(design, quota["DESIGN"]),
}
digest = hashlib.sha256("\n".join(design).encode()).hexdigest()[:16]
print("sizes", sizes, "quota", quota, "design-population sha256[:16]", digest,
      "design lines in DRAFTER NOTES", len(notes))
for k in ("ADR", "FE", "DESIGN"):
    print(k, draw[k])
text = dict(cur)
for loc in draw["DESIGN"]:
    print(" ", loc, "[DRAFTER NOTES]" if loc in notes else "", text[loc].strip()[:150])
```

**Output.** The DESIGN lines are truncated to 150 characters by the script.

```text
R4 DESIGN draw re-derived on pre-R4 files; all 10 identity keys sit on the drawn lines
exclude 11_partVIII.md:355 -> ['11_partVIII.md:355']
exclude 02_partII.md:560 -> ['02_partII.md:574']
exclude 03_partIII_a.md:875 -> ['03_partIII_a.md:889']
exclude 08_partV.md:805 -> ['08_partV.md:808']
exclude 05_partIII_c.md:22 -> ['05_partIII_c.md:22']
exclude 03_partIII_a.md:99 -> ['03_partIII_a.md:99']
exclude 06_partIII_d.md:85 -> ['06_partIII_d.md:85']
exclude 06_partIII_d.md:801 -> ['06_partIII_d.md:810']
exclude 09_partVI.md:687 -> ['09_partVI.md:687']
exclude 09_partVI.md:51 -> ['09_partVI.md:51']
sizes {'ADR': 23, 'FE': 28, 'DESIGN': 759} quota {'ADR': 3, 'FE': 3, 'DESIGN': 6} design-population sha256[:16] 95f4cd498c58fb41 design lines in DRAFTER NOTES 0
ADR ['ADR-018', 'ADR-020', 'ADR-024']
FE ['FE-08', 'FE-22', 'FE-32']
DESIGN ['05_partIII_c.md:446', '05_partIII_c.md:988', '10_partVII_appI.md:60', '12_partIX.md:12', '12_partIX.md:986', '05_partIII_c.md:20']
  05_partIII_c.md:446  | Failures | Weibull/NHPP competing risks; hazard modulated by condition; keyed by (seed, equipment, mode, renewal index) | **DESIGN** | B1 §6.10; RR6
  05_partIII_c.md:988  - **Water (DESIGN).** Each outfall's limit is production-based: allowed load = limit (lb per 1,000 bbl) × feed
  10_partVII_appI.md:60  - **Rights** is Part VII's committed classification, written `tier/right {obligations}` (§49.3). It is **DESIGN** pending
  12_partIX.md:12  | 57 | How are quantities, money and time represented? | Physics in f64 SI through `forl-qty`, the sole importer of `fs-qty`. Ledgers are exact intege
  12_partIX.md:986  | Elementary functions | `fs-math` strict `det` functions in C0 and C1 lanes; platform libm banned there | **DESIGN** | `fs-math/src/lib.rs:1-12` |
  05_partIII_c.md:20  | Custody grade | Public MPMS equations ship; custody-grade rounding needs user-supplied licensed tables, else the result is labelled non-custody | **
```

---

## Comparison with round 4

| Score | R4 (n = 20) | share, 95% Wilson | R5 (n = 12) | share, 95% Wilson |
|---|---|---|---|---|
| JUSTIFIED | 8 | 40% (22–61%) | 5 | 42% (19–68%) |
| THIN | 4 | 20% (8–42%) | 4 | 33% (14–61%) |
| MISSING | 1 | 5% (1–24%) | 0 | 0% (0–24%) |
| INCONSISTENT | 7 | 35% (18–57%) | 3 | 25% (9–53%) |

| Stratum | R4 J/T/M/I | R5 J/T/M/I |
|---|---|---|
| ADR | 0/1/1/3 of 5 | 0/1/0/2 of 3 |
| FE | 2/0/0/3 of 5 | 2/1/0/0 of 3 |
| DESIGN | 6/3/0/1 of 10 | 3/2/0/1 of 6 |

- **The shares cannot be told apart at these sample sizes.** INCONSISTENT fell from 35% to 25% and JUSTIFIED moved
  from 40% to 42%. A two-sided Fisher exact test gives p = 0.70 and p = 1.0. Round 4 sampled 2.4% of the
  population and round 5 samples 1.5%. The fair reading is "no detectable change in the justified share, and no sign of regression".
- **ADRs.**
  - What changed: in round 4 the ADR reasons had nowhere to live. §0.8 now holds them, and they agree with spine §6
    on all three sampled ADRs. ADR-020's reason is complete.
  - What remains has two causes:
    - reasons the lead has ruled [U] (ruling 15: ADR-018's gates-over-dates reason, ADR-024's name);
    - citing sites that drifted from a rule that later landed elsewhere (ADR-020, ADR-024).
  - R5-cc_J2-08 argues that one of the ruled [U] items has grounding in cited sources.
- **FE amendments.** None is inconsistent this round, against 3 of 5 in round 4. The three findings are nits: one
  importer line, one discount-factor shorthand, and one missing why.
- **DESIGN lines.** The share is unchanged in kind. The homes almost always hold the reason, and every worked number
  checked recomputes exactly. The one inconsistency (row 9) has the same cause as the ADR cases: §8.3 predates the
  D10-v2 ruling.
- **What the three inconsistencies share.** In each, a ruling landed in its home but not at an earlier citing site:
  - `UtcInstant` in §57;
  - D10-v2 in §49.3;
  - the Band A rule in §46.2.

  A sweep for the superseded phrases would find all of them: "Tier-A rights only", "`SimTimeNs /* TimeAxis::Utc`",
  "`_utc: SimTimeNs`", "any class at any level" and "every class in lane G". This review lists every site.
- **Steady state.** Not quite. There are 4 STRUCTURAL items, three of them medium (01, 02, 03), plus 10 MARGINAL
  ones. None changes the architecture; each makes a contract agree with a rule the plan has already adopted.

PASS REVIEW DONE reviews/R5_cc_J2.md
