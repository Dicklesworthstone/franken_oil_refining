# R4 review: cc_J, the justification check

Reviewer cc_J (Claude subagent), round 4. Brief: `planning/reviews/REVIEW_BRIEF.md`, Round 4, "Justification (cc_J)".
Sample: 20 decisions drawn with `random.Random(20261129)`: 5 ADRs, 5 FE amendments and 10 DESIGN lines. The draw
script and its output are at the end of this file. Part files were read at the hashes listed with the script. `-` lines
quote `planning/plan_parts/*.md` or `planning/PLAN_SPINE.md` exactly: all 66 `-` and context lines were checked by
exact whole-line match against their target files, at the hashes below.

**Result.** JUSTIFIED 8 · THIN 4 · MISSING 1 · INCONSISTENT 7. There are 16 proposals: 2 high, 6 medium and 8 low.
The DESIGN lines in Parts III–VI are close to steady state: 6 of 10 are justified, and their homes give a mechanism,
the rejected alternative and a worked case. The weak stratum is the ADRs. None of the 5 sampled ADRs is both
justified and consistent. The plan cites ADRs 275 times but has no ADR register: the text of ADR-001..017 exists only
in R1, outside the plan, and the spine forbids that (§1: "give the reason for every architectural choice; never say
'see B3' in place of content"). Most FE amendments carry their reasons, but 3 of 5 have drifted at one or two citing
sites.

---

## Proposals (ordered by severity)

### R4-cc_J-01 · ADR-010's seam does not hold: `ChannelValue` sits above the K-layer contract, and "no path to forl-truth" is false

- **Target.**
  - `06_partIII_d.md` §24.4 ("// forl-observe (E, M1). SimTimeNs replaces R1's retired `Tick` alias") and §24.5
    ("Deps: plan, observe, opt (R1). No path to forl-truth").
  - `08_partV.md` §35.3 ("KnowledgeState is forl-observe's").
  - `12_partIX.md` §60.3: the crate rows for `forl-gym-contract`, `forl-observe` and `forl-plannermodel`.
  - `14_partXI.md` WP-M1-07: BD-144 and BD-147. The bead rows are generated from `gen_partXI/`, so the integrator
    edits that source.
- **Category.** Architecture and correctness. **Severity.** High. **Sampled decision.** ADR-010 (row 3).
- **Rationale.** ADR-010 has a reason. §34.7 splits B2's single trait, and C044 (PART) says a type-only seal does not
  stop an in-process agent. Two defects in the crate graph undo the guarantee that reason buys.
  1. **The contract imports an E-layer type.** `ActorPort::observe` lives in `forl-gym-contract` (K) and returns
     `ChannelValue` (§34.7). §24.4 puts `ChannelValue` and `KnowledgeState` in `forl-observe` (E), and §60.3 gives
     `forl-gym-contract` only the dependencies "types, qty, claim". So one of two things is true. Either the K crate has
     an upward K → E edge, which §60.2's L-1 lint ("Down-only edges") refuses, or the trait does not compile.
     R3-agy_1-16/-24 moved `AccessClass`, `TimeAxis` and `QuadTemporalStamp` to `forl-types` for exactly this reason
     and left these two types behind.
  2. **The planner side links truth.** §60.3 gives `forl-observe` the dependency `truth`, and gives
     `forl-plannermodel` the dependency `observe`. So `forl-plannermodel` links `forl-truth`. Through it, so do
     `forl-whatif` (deps: plannermodel) and `forl-baselines` (deps: plannermodel), and the BL-LP casts in
     `forl-baselines` are what every score is paired against. Yet §24.5 and §24.6 say "No path to forl-truth", and
     §24.5's fit pipeline says "The planner side never links unit cards or truth".
  - INV-OWN-03's compile_fail test only proves that a crate cannot *name* `forl_truth`. It does not stop
    `forl-observe`'s public API from handing truth-derived values to the crates above it. That is FE-02's point that
    the test is "necessary, not sufficient".
  - A seal leak is the gym's worst failure: §63.6 voids every leaderboard result from the affected worlds.

  **Fix.** Give both types one home in `forl-gym-contract`. It is K and already depends on `claim` and `qty`, which
  hold `Value` and `Uncertainty`. `forl-observe` generates values of these types, and `forl-plannermodel` depends on
  `gym-contract` instead of `observe`. Every remaining edge then points down, and "no path to forl-truth" becomes a
  property of the dependency closure. INV-RT-01 already uses a `cargo metadata` check for a closure property, and the
  same check works here.
- **Diff.**

```diff
--- a/planning/plan_parts/06_partIII_d.md
+++ b/planning/plan_parts/06_partIII_d.md
@@ §24.4 Observation and lab delay @@
-// forl-observe (E, M1). SimTimeNs replaces R1's retired `Tick` alias (ADR-024).
+// forl-gym-contract (K, M1) is the single home of the actor-visible observation types `KnowledgeState` and
+// `ChannelValue`; forl-observe (E) generates values of them and never re-declares them (R4-cc_J-01).
+// SimTimeNs replaces R1's retired `Tick` alias (ADR-024).
 pub enum KnowledgeState { Known { v: Value, u: Uncertainty }, Pending { expected_at: SimTimeNs },
@@ §24.5 The planner model @@
-// forl-plannermodel (E, M1). Deps: plan, observe, opt (R1). No path to forl-truth (INV-OWN-03 compile_fail).
+// forl-plannermodel (E, M1). Deps: plan, gym-contract, opt. R1's `observe` edge is dropped: forl-observe links
+// forl-truth, so the edge was a transitive path to truth (R4-cc_J-01). No path to forl-truth: a `cargo metadata`
+// closure check in CI (as INV-RT-01 does for asupersync), plus INV-OWN-03 compile_fail and G-SR-TWIN.
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ §35.3 The move data model @@
-// KnowledgeState is forl-observe's (§24.4); Part II §9.6 and §11.1 give its semantics and the projection from
+// KnowledgeState is forl-gym-contract's (§24.4; forl-observe generates it); Part II §9.6 and §11.1 give its
+// semantics and the projection from
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ §60.3 The crate table @@
-| forl-gym-contract | K | Shakedown | `WorldRunner`/`ActorPort`/`SeatAgent` (single home §34.7; Part III §25.3 cites it); gym types; `StandingOrder(PolicyIr)` | types, qty, claim | — | M1 | 5–8 |
+| forl-gym-contract | K | Shakedown | `WorldRunner`/`ActorPort`/`SeatAgent` (single home §34.7; Part III §25.3 cites it); gym types; `StandingOrder(PolicyIr)`; the actor-visible `KnowledgeState` and `ChannelValue` (§24.4) | types, qty, claim | — | M1 | 5–8 |
-| forl-observe | E | Shadow Refinery | instruments, lab delay, `KnowledgeState`, lookahead guard | truth, claim, clock | — | M1 | 6–10 |
+| forl-observe | E | Shadow Refinery | instruments, lab delay, generation of `ChannelValue`s, lookahead guard | truth, claim, clock, gym-contract | — | M1 | 6–10 |
-| forl-plannermodel | E | Shadow Refinery | `PlannerModel`, fitted only from observations | plan, observe, opt | — | M1 | 5–8 |
+| forl-plannermodel | E | Shadow Refinery | `PlannerModel`, fitted only from observations; no path to `forl-truth` in its dependency closure (INV-OWN-03) | plan, gym-contract, opt | — | M1 | 5–8 |
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ WP-M1-07 (bead source: gen_partXI/) @@
-| BD-144 | 0 | `forl-observe`: instruments, lab delay, `KnowledgeState`, lookahead guard (510 owner) | BD-142, BD-060 | Subcases `observation`, `assay`, `rule_edition`, `gym_read` each refuse a read before `known_at`; lab results arrive after their declared delay. | seal refusal |
+| BD-144 | 0 | `forl-observe`: instruments, lab delay, generation of `ChannelValue`s (types in `forl-gym-contract`), lookahead guard (510 owner) | BD-142, BD-060 | Subcases `observation`, `assay`, `rule_edition`, `gym_read` each refuse a read before `known_at`; lab results arrive after their declared delay. | seal refusal |
-| BD-147 | 0 | `forl-plannermodel`: planner model fitted only from observations | BD-127, BD-144, BD-128 | The fit reads `KnowledgeState` only (compile-fail test on truth access); BET-05 measurement input recorded. | e2e |
+| BD-147 | 0 | `forl-plannermodel`: planner model fitted only from observations | BD-127, BD-144, BD-128 | The fit reads `KnowledgeState` only (compile-fail test on truth access); a `cargo metadata` check shows no `forl-truth` in the crate's dependency closure, and fails when a planted `observe` edge is added; BET-05 measurement input recorded. | e2e |
```

### R4-cc_J-02 · Give the 28 ADRs one home inside the plan, with the reasons for the sampled ADRs written there

- **Target.** `01_part0_partI.md` §0.3: the row "`ADR-001..017` (R1) and `ADR-018..028` (spine)", and a new §0.3.1
  after the Tombstones bullet. Also `13_partX.md` §69.2, row OPEN-OWN-10 ("vs chemistry ADR-010").
- **Category.** Clarity, consistency and dedupe. **Severity.** High.
  **Sampled decisions.** ADR-001, ADR-006, ADR-014 and ADR-022 (rows 1, 2, 4 and 5).
- **Rationale.** The assembled plan cites `ADR-0nn` 275 times but never states what ADR-001..017 decide. Their text
  lives only in `planning/brenner/analyses/R1_unified_crate_map_and_schema.md` §0, a planning artifact the spine says
  the reader has not read (§1, Audience). Three findings follow.
  - Of the five sampled ADRs, three (001, 006, 014) have no place in the plan where the decision is stated under its
    id, so no place exists where its reason could live.
  - ADR-007 and ADR-009 are never cited at all.
  - "ADR-010" is also used for FrankenChemistry's ADR-010 (§69.2, OPEN-OWN-10). R1 qualifies cross-repo ADRs with the
    repo name (`robotics:ADR-ARENA-10`).

  A fresh agent who meets "INC0 (§0.1; ADR-008)" or "keep `UA-FCHEM-nn` (ADR-014)" cannot look the ADR up. A
  one-table index fixes this. It gives each ADR its decision, its single home section and a one-sentence reason, and
  the paragraphs below the table give the full reasons for the sampled ADRs.
  - Rows not sampled in this round carry the reason the plan already states, with its source. Where no reason was
    checked, the row says so; it does not invent one.
  - This is the dedupe pattern the earlier rounds used: one home, everything else cross-refers.
- **Diff.**

```diff
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ §0.3 Stable ID prefixes @@
-| KILL, ADR, OPEN | `KILL-<AREA>-<NAME\|nn>`; `ADR-001..017` (R1) and `ADR-018..028` (spine); `OPEN-<AREA>-nn`; owner rulings `OPEN-OWN-01..21` |
+| KILL, ADR, OPEN | `KILL-<AREA>-<NAME\|nn>`; `ADR-001..017` (R1) and `ADR-018..028` (spine), indexed in §0.3.1; an ADR from another repo is written `<repo>:ADR-nnn` (`chemistry:ADR-010`); `OPEN-<AREA>-nn`; owner rulings `OPEN-OWN-01..21` |
@@ end of §0.3 @@
   regulation (ADR-027: the subsystem is **Gazette**; "FA Docket" always means franken_accounting's evidence subsystem).
+
+### 0.3.1 Decision records (ADR-001..028)
+
+This table is the in-plan index of every ADR. Each ADR's decision and its paragraph of *why* live at the home named
+here, and other sections cite the id. A row marked "not checked in R4" has a home that states the decision; whether
+that home also gives a full paragraph of why was not sampled.
+
+| ADR | Decision | Home | Why, in one sentence |
+|---|---|---|---|
+| ADR-001 | Prefix `forl-` for crates, `FORL-REF-nnn` for refusals, `forl-refining-v1-*` for packs and `forl.<name>.vN` for wire names; `frefine-` is the checked alternate; nothing is published or emitted before OPEN-OWN-02 | §0.3.1 (below); §54.1; §69.2 | Paragraph below |
+| ADR-002 | Layers S0 → S1 → K → E → V → U → T, with mining's meanings; edges point down only | §60.2 | Not checked in R4 |
+| ADR-003 | Time is integral nanoseconds since the world epoch; civil periods map through `calendars.toml`, never floats (the type name is ADR-024's) | §57 | Not checked in R4 |
+| ADR-004 | Identity is split from physics: `forl-types` (IDs, codecs, time, keys, refusals), `forl-qty` (quantities; the sole `fs-qty` importer) and `forl-basis` (bases, maps, attribute algebra) | §57 | Meets INT-cc2-1 (ids in `forl-types`) and INT-cc3-3 (no physics there) together (DR-15, Appendix C.2) |
+| ADR-005 | One refusal registry, `registries/refusals.toml`; the family digit gives the kind; every row carries an exit code | §60.9 | Mining's refusal codes disagreed across files (§0.7) |
+| ADR-006 | Gates `G-<AREA>-<NN\|NAME>`, guards `GRD-*`, lockfile-bound admission records `INT-<AREA>-nnn`; every `GATE-X` is an exact alias of `G-X` | §60.9 (grammar); §66.1; §66.7 | Paragraph below |
+| ADR-007 | ID grammar `KIND-AREA-NN`, zero-padded (three digits for ADR, BD and REF); areas that were pass numbers move to subject areas, and every move is listed | §0.3 | Not checked in R4 |
+| ADR-008 | Disambiguation renames: INC0 (for "Sev-0"), ISA-L0..L4, A0–A4, REV0–REV3, RCN0–RCN3, ORC-nn (for O-nn), PD-01..08, MX0–MX3, BL casts | Appendix A.3 | The old names collided across scales (Appendix A.3) |
+| ADR-009 | Books: `forl-ledger` (C0 journal and custody subledger) under `forl-treasury`; `forl-fa-bridge` is the only path to franken_accounting | §31 | Not checked in R4 (never cited by id) |
+| ADR-010 | World/gym seam: `WorldRunner` (trusted) and `ActorPort` (actor) in `forl-gym-contract`; `forl-world` implements them; `forl-truth` owns `SealedTruth`; `forl-arena` owns the key and confirmation seeds | §34.7 | A type-only seal does not stop an in-process agent (C044 PART), so the actor side is a projection that sees only Actor and SeatRestricted channels (INV-OWN-03; R4-cc_J-01) |
+| ADR-011 | Reconciliation split: `forl-balance` (C0 closure audits, RG0 guard) and `forl-recon` (data reconciliation lifted from `fmine-recon`, pin `a99a6eccb5` per FD-15) | §27 | Not checked in R4 |
+| ADR-012 | Planning split: `forl-plan` (K: formulations, `PlanCertificate`, `Solve`) and `forl-opt` (E: backends and the exact checker) | §26 | Not checked in R4 |
+| ADR-013 | Version islands: core on asupersync `=0.7.0`; `surfaces/mcp`, `workers/*` and `annex/gymnasium` are separate workspaces that speak only `forl-wire` | §60 (islands); §58 | fastmcp pins `=0.6.2` and wraps that `Cx`, so one Cargo process for the suite is killed (H-B3-A; C010 PART); it reopens at UA-FCHEM-19 |
+| ADR-014 | An upstream ask keeps the id of the repo that raised it: `UA-FORL-nn` here; asks co-filed with FrankenChemistry keep `UA-FCHEM-nn` | Appendix G | Paragraph below |
+| ADR-015 | Codenames name subsystems, never crates; "Shadow Refinery" is two words | §0.5 | Not checked in R4 |
+| ADR-016 | Durable IDs are FORL-owned validated string newtypes (`SpeciesToken`, `PackId`, `SiteUid`), checked against the FS grammar and converted at Flange | §54.2 | FS's id formats constrain FORL's identity basis (C020 VER), and no upstream id type may enter a durable FORL schema (INV-OWN-08) |
+| ADR-017 | Registry lock: no durable schema freezes before ADR-003, ADR-004, ADR-005, INT-cc2-1..6, OPEN-C0BASIS-01 (together OPEN-OWN-18) and OPEN-R1-04 are ruled | §62.1 (registry-lock row) | Not checked in R4 |
+| ADR-018 | WK0 and M0–M6 end on exit gates; the calendar (WK0 weeks 0–2 … M6 ≈ 30–36 months) is for staffing only | §70 | Not checked in R4 |
+| ADR-019 | Full ladder as gated lanes: L0–L2 in the loop; L3, the MTHS lane and the index-1 DAE lane designed in full and admitted per unit | §13 | Molecules in the loop are 10³–10⁴ too slow and the suite has no DAE solver (Appendix B, H-B1-B, H-B1-E); depth is earned per unit (BET-19) |
+| ADR-020 | Gym lane G is total for every seat and tier; real-company lanes follow OPEN-OWN-01, default (a); never-delegable acts and the OT boundary are invariants | §46 | The human root is a legal and safety fact for certification acts and safety layers (C084–C087, C099, C118) and a design choice for commercial classes (C088–C090, C110) |
+| ADR-021 | No unmeasured value claims; value-at-stake is a labelled HYPOTHESIS prior, never a scope argument or a result | §2 | The $35–140M headline did not reproduce (C064 HYP; §2.3) |
+| ADR-022 | Consume, never fork: siblings are read-only; every change is a `UA-FORL-nn` ask routed through the owner; lifted code carries a recorded commit and provenance | §0.3.1 (below); §1.7; Appendix G | Paragraph below |
+| ADR-023 | Two crates added to R1's map: `forl-emissions` (K; first slice M1, CO₂ and SO₂) and `forl-workforce` (E; first slice M4) | §60.3; §19; §23 | Not checked in R4 |
+| ADR-024 | The time type is `SimTimeNs(i64)`; `Tick` is retired | §57 | Not checked in R4 |
+| ADR-025 | Foil ids: FOIL-1..4 core; FOIL-5/6 defective-world lane; FOIL-7 speculation; no other numbering | §64.9 | Not checked in R4 |
+| ADR-026 | `StreamState` conserves element amounts (µmol; nmol traces) and defined species (µmol); mass is derived in `i128`; there is no `mass_mg` column | §14.4 | §14.4's "Changes from R1 v0" table (DR-01; LC-1) |
+| ADR-027 | The regulation codename is Gazette; "Docket" is retired | §0.5 | franken_accounting already names its evidence subsystem Docket |
+| ADR-028 | G-M4-CALIB splits into a mechanics arm (an M4 exit item) and a calibration-claim arm (open, re-tested quarterly, uncalibrated fallback) | §66 (G-M4-CALIB-MECH, -CLAIM; §66.7) | ≥ 24 resolved prospective quarters cannot exist before M5; about eight resolve by M4 |
+
+**ADR-001: why `forl-`.** Both candidate prefixes were free on crates.io: 13 exact checks per primary prefix
+(FE-12). Those checks are historical, so re-run them before any publication. `forl-` is the default for two reasons.
+It is the short form FORL that every other code already uses (`FORL-REF-nnn`, `forl.receipt.v1`). It also follows the
+siblings' short reserved prefixes (`fs-`, `fmine-`, chemistry's planned `fchem-`; C007 PART), and a reserved prefix
+keeps FORL pack ids clear of FrankenSim's per-store duplicate check (`DuplicatePack`, C020 VER) whether or not FS ever
+adds namespaces. The rejected `frefine-` stays a mechanical rename. The FORL source digest excludes the prefix (§54.1),
+so a rename re-renders ids and FS content hashes without breaking lineage, and §60.9 lists every `FREF-REF-nnn`
+alias. The cost of a wrong choice is lopsided. Before publication a rename is cheap. A published crates.io name cannot
+be reclaimed [U]. So nothing is published, no pack leaves scratch, and refusal 914 (`pack_prefix_unratified`) holds
+until OPEN-OWN-02 is ruled. A fresh agent who names a crate, schema or pack uses `forl-` and publishes nothing.
+
+**ADR-006: why four id kinds for checks.** Gates, guards, admission records and kills fail in different ways, and
+the registry loader must know which rule applies before it reads a row.
+- A gate passes only on a recorded measurement against its threshold, with a denominator and a verifier (§66.1). It
+  never precedes the slice it tests (INV-VV-06).
+- A guard is a deterministic check that refuses before render, export, decision use or publication (§8.5). It has no
+  power and no denominator.
+- An admission record (`INT-<AREA>-nnn`) states a fact about a build and is bound to a tracked `Cargo.lock`. Without
+  one it reads NOT_APPLICABLE (Appendix G.2), because mining wrote PASS records for crates that were not in the build
+  (§0.7).
+- A kill names its fallback before it can fire (§66.1).
+
+The B-series and sibling spelling `GATE-X` is kept as an exact alias of `G-X` (§66.7), not renamed, because ids are
+never renumbered (§0.3) and every source citation must still resolve. A fresh agent adding a check picks the kind by
+how the check fails: a measured threshold is a gate, a refusal before use is a guard, and a lockfile fact is an `INT`
+record.
+
+**ADR-014: why an ask keeps the id of the repo that raised it.** Every ask goes through the owner (ADR-022), and no
+repository renumbers another's ids (§0.3). When FORL joins an ask that FrankenChemistry already filed, it cites the
+`UA-FCHEM-nn` id, so the owner and the target repository never triage two ids for one change. FORL mints
+`UA-FORL-nn` only when its own acceptance condition differs. That row then names the ask it extends and states the
+difference; UA-FORL-21 beside UA-FCHEM-11 is the existing case [U: the plan does not say how their acceptance
+differs]. A fresh agent who needs an upstream change first reads Appendix G's co-filed row. If an ask with the same
+acceptance exists, it cites that id. Otherwise it mints the next `UA-FORL-nn` with a fail-closed default.
+
+**ADR-022: why consume and never fork.** FrankenSim, franken_accounting and franken_mining are owned elsewhere and keep
+moving. FS gained five commits after R1's pin and two more by the R2 re-check (§53.1), and the mining tree was dirty
+and growing during planning (C001).
+- A fork would freeze FORL on a copy that stops receiving those fixes and their qualification evidence.
+- It would expand a copy of the materials database instead of FrankenSim's own, the opposite of what the owner asked
+  (§1.7).
+- It would break the substrate's own proofs. One FS revision covers every `fs-*` crate (INT-cc3-14) and admission
+  records bind to a tracked lockfile (Appendix G.2), so a vendored or `[patch]`ed copy would make G-SUB-RESOLVE
+  certify code that FS never reviewed.
+
+The one bounded exception is a lift: copied code with a recorded commit, a `PROVENANCE.md` and an upstream-diff test
+(FD-15, `fmine-recon@a99a6eccb5`), so drift is caught, not silent. The cost is latency, because FORL waits on asks
+the owner routes. Every ask therefore has a fail-closed default, and none is a dependency on a date (§59.5).
+Attribution matters too. "Without forking" is a sibling norm (C023 VER; mining's MOR_CASE says "Consume, never fork"),
+not an owner statement. It binds this plan and is recorded `attribution = lead_default` until OPEN-OWN-15 is ruled
+(R4-cc_J-06). A fresh agent who needs FS to change files a `UA-FORL-nn` ask and proceeds under its default. It never
+edits a sibling tree or adds a `[patch]` entry.
 
 ## 0.4 Reading guide and the twelve most important sentences
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §69.2 The owner-ruling packet @@
-| OPEN-OWN-10 | — | Interim lumped/LHHW kinetics vs chemistry ADR-010; the specialty boundary | exception; defer | refining-local behind a graduation bead plus a co-filed `UA-*`; base stocks in, finished lubes out | chemistry's ratification | moving kinetics to FrankenChemistry |
+| OPEN-OWN-10 | — | Interim lumped/LHHW kinetics vs `chemistry:ADR-010`; the specialty boundary | exception; defer | refining-local behind a graduation bead plus a co-filed `UA-*`; base stocks in, finished lubes out | chemistry's ratification | moving kinetics to FrankenChemistry |
```

### R4-cc_J-03 · FE-26: the M4 capital seat is "scored" in four places and "unscored" in one; define the two steps and state why once

- **Target.**
  - `PLAN_SPINE.md` §9 FE-26.
  - `07_partIV.md`: the §32.1 `CapitalProgram` row, the Part IV phase map's Revamp row, and the §32 phases row.
  - `08_partV.md` §35.12, row M4.
- **Category.** Consistency. **Severity.** Medium. **Sampled decision.** FE-26 (row 10).
- **Rationale.** The plan gives three readings of the M4 capital seat.
  1. **Scored at M4.** The spine says "The scored CapitalAllocator seat arrives at M4", and §32.1 says "scored
     CapitalAllocator seat at **M4**". So do the Part IV phase map and the §32 phases row. G-M4-CAP's fallback,
     "capital seat unscored", also implies the seat is scored when the gate passes.
  2. **Unscored at M4.** §35.12 says "CapitalAllocator seat (unscored)".
  3. **A pilot at M4, scored at M5.** §70.9 says "A1 in the M4 Capital pilot and scored at M5 once power and FE-21
     qualify".

  An implementer of BD-264 cannot tell whether an M4 capital number is a claim. The plan already holds every reason
  needed to settle it, but they are spread over four sections:
  - FE-10: scored capital needs M4 integrity;
  - §2.6: σ_b is unmeasured until the M4 pilot (BD-346), and an unpowered contrast refuses 715;
  - §37.5: capital marks need FE-21's four checks;
  - G-M4-CAP: the capital hindcasts must pass first.

  The proposal defines "dev-lane scored" (M4) against "battery-scored" (M5), using the plan's existing lane vocabulary,
  and writes the reason once at §32.1.
- **Diff.**

```diff
--- a/planning/PLAN_SPINE.md
+++ b/planning/PLAN_SPINE.md
@@ §9 FE-26 @@
-- **FE-26 (MED, capital seat).** The scored CapitalAllocator seat arrives at M4 (`forl-capital`), scored in batteries at
-  M5; M3 has `forl-treasury` and the CFO/Controller seat (consistent with FE-10).
+- **FE-26 (MED, capital seat).** The CapitalAllocator seat arrives at M4 (`forl-capital`) and is scored on the dev lane
+  in the Capital qualification pilot (recorded `ScoreRow`s, `gate_eligible=false`, no leaderboard or promotion claim);
+  it is scored in confirmation batteries at M5; M3 has `forl-treasury` and the CFO/Controller seat (consistent with
+  FE-10).
--- a/planning/plan_parts/07_partIV.md
+++ b/planning/plan_parts/07_partIV.md
@@ Part-level phase map @@
-| Revamp (§32) | — | — | — | capital views (test slice, feature-gated) | `forl-capital`; scored CapitalAllocator seat; G-M4-CAP; KILL-GYM-MARK | scored in batteries |
+| Revamp (§32) | — | — | — | capital views (test slice, feature-gated) | `forl-capital`; CapitalAllocator seat scored on the dev lane only (§32.1); G-M4-CAP; KILL-GYM-MARK | scored in batteries |
@@ §32.1 Verdict @@
-| `CapitalProgram` | **M4** in `forl-capital` (deps: treasury, market, integrity); scored CapitalAllocator seat at **M4**, scored in batteries at **M5**; `DC-CAPEX` verbs enabled in Capital seasons at A1 (human approval) | FE-26; FE-10; R1; R3-cc_B-01 |
+| `CapitalProgram` | **M4** in `forl-capital` (deps: treasury, market, integrity); CapitalAllocator seat at **M4**, scored on the dev lane in the Capital qualification pilot (BD-264, BD-346; `gate_eligible=false`; no leaderboard or promotion claim; unscored if G-M4-CAP fails); scored in confirmation batteries at **M5**; `DC-CAPEX` verbs enabled in Capital seasons at A1 (human approval). Single home of the capital-seat phasing; why below the table | FE-26; FE-10; R1; R3-cc_B-01 |
@@ end of §32.1 @@
 | Marked Capital seasons | four checks (FE-21); skill scored as paired exposure-adjusted contrast averaged over sealed stratified regime draws (§37.8, §38.5), not excluded | FE-21; R3-cc_B-01 |
+
+**Why the capital seat is scored in two steps (FE-26; FE-10).** M4 produces the evidence that sizes and qualifies
+the M5 battery, for four reasons.
+- A capital decision moves equipment condition and turnaround timing, which only `forl-integrity` models. A capital
+  score before M4 integrity would reward ignoring degradation (FE-10).
+- The contrast's power is unknown until it is measured. σ_b stays unmeasured until the M4 pilot (BD-346) writes δ,
+  σ_b and the Monte Carlo SE into the `StudyDecl` (§2.6, §38.5), and an unpowered contrast is refused with 715.
+- Capital marks need FE-21's four checks (§37.5), which first run at M4 with Reliability.
+- G-M4-CAP's capex and M&A hindcasts must pass before any capital score is believed.
+
+So at M4 the dev-lane `ScoreRow`s are computed and kept, but none is a leaderboard result or promotion evidence. A
+fresh agent asking whether an M4 capital number may be published or cited as skill reads this paragraph: it may not.
 
 ### 32.2 Data model
@@ §32 phases @@
-| `forl-capital`, (32.1)–(32.3), turnarounds with `forl-integrity`, FOIL-1, decomposition, G-CAP-01, G-M4-CAP, KILL-GYM-MARK, scored CapitalAllocator seat | M4 |
+| `forl-capital`, (32.1)–(32.3), turnarounds with `forl-integrity`, FOIL-1, decomposition, G-CAP-01, G-M4-CAP, KILL-GYM-MARK, CapitalAllocator seat scored on the dev lane (§32.1) | M4 |
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ §35.12 Phases @@
-| M4 | Reliability seat; inspection purchases; CapitalAllocator seat (unscored) | §37.5 |
+| M4 | Reliability seat; inspection purchases; CapitalAllocator seat, scored on the dev lane in the Capital qualification pilot only (no battery or leaderboard claim; §32.1) | §37.5; G-M4-CAP |
```

### R4-cc_J-04 · FE-13: BET-14b's class list differs between parts, and §66.5 lets a failed G-WAR-05 falsify BET-14a

- **Target.**
  - `09_partVI.md` §46.7, the BET-14b row.
  - `13_partX.md` §66.5, the G-WAR-05 row ("stay A2 + P; BET-14a falsified").
  - `14_partXI.md`: the §70.10 "Seats and classes" row, the §70.17 BD-272 row and the WP-M5-02 BD-272 row. The bead
    rows are generated from `gen_partXI/`.
  - `PLAN_SPINE.md` §9 FE-13 (a clarifying edit).
- **Category.** Consistency. **Severity.** Medium. **Sampled decision.** FE-13 (row 8).
- **Rationale.** FE-13's reason for the split is present, though spread out. Information classes produce claims, not
  effects (§7). External writes reach systems FORL does not own, and they need an OT/cyber review sized at 6–18
  months (§46.4). Two citing sites have drifted from that.
  1. **Class list.** §3's BET-14b row, the canonical home of the bets, lists "DC-LAB via the LIMS conduit; DC-SCHED as
     schedule of record; DC-WO via CMMS requests". §44.6 maps DC-WO, and DC-DQ's CMMS requests, to BET-14b, and
     §46.4 and §46.5 grant DC-WO under option (c) at M5. But §46.7, §70.10 and BD-272, the only bead that tests
     BET-14b, name DC-LAB and DC-SCHED only. So a DC-WO grant could be signed at M5 with no bead that tests it.
     FE-13's criterion is "external-write classes", and DC-WO through `cmms-req` is one. The spine's parenthetical
     reads as examples. Aligning every site to §3 is therefore a clarification, not a re-opened decision.
  2. **Falsifier.** §3 falsifies BET-14a only when a grant that passed all six steps stays unsigned for 6 months, and
     under OPEN-OWN-01 (a) or (d) the bet is `Untested`, never falsified (§46.7). §66.5's G-WAR-05 row instead
     records "BET-14a falsified" on any G-WAR-05 failure. That turns "the agent is not yet good enough" into "humans
     will not adopt this", which is a different bet.
- **Diff.**

```diff
--- a/planning/PLAN_SPINE.md
+++ b/planning/PLAN_SPINE.md
@@ §9 FE-13 @@
-  ledger) are adoptable, tested at M2 (conditional) through G-WAR-05; **BET-14b** — external-write classes (DC-LAB
-  via the LIMS conduit, DC-SCHED as schedule-of-record), tested only on the post-M2 pilot write lane, at or before M5,
+  ledger) are adoptable, tested at M2 (conditional) through G-WAR-05; **BET-14b** — external-write classes (DC-LAB
+  via the LIMS conduit, DC-SCHED as schedule-of-record, DC-WO and DC-DQ's CMMS requests via `cmms-req`), tested
+  only on the post-M2 pilot write lane, at or before M5,
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ §46.7 Bets, kills and OPEN @@
-| BET-14b | external-write classes (DC-LAB via LIMS, DC-SCHED as schedule of record) are adoptable | as BET-14a, on the pilot write lane | ≤ M5, option (c) only |
+| BET-14b | external-write classes (DC-LAB via LIMS, DC-SCHED as schedule of record, DC-WO and DC-DQ's CMMS requests via `cmms-req`; §3 is the single home) are adoptable | as BET-14a, on the pilot write lane | ≤ M5, option (c) only |
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §66.5 M2-PILOT and M2-PUBLIC @@
-| G-WAR-05 | Pilot (conditional) | K | The G-WAR-04 live-salt predicate governs step 5; separate shadow-replay diagnostics never contribute. First grant for one FORL-ledger information class (DC-FCST or DC-DQ), meeting all six promotion steps (FE-15). Failure slips nothing | stay A2 + P; BET-14a falsified | forl-warrantd (created dormant) |
+| G-WAR-05 | Pilot (conditional) | K | The G-WAR-04 live-salt predicate governs step 5; separate shadow-replay diagnostics never contribute. First grant for one FORL-ledger information class (DC-FCST or DC-DQ), meeting all six promotion steps (FE-15). Failure slips nothing | stay A2 + P. A failed promotion step is a G-WAR-05 Fail, not a BET-14a falsification: BET-14a is falsified only by §3's falsifier (a grant that passed all six steps stays unsigned for 6 months); under OPEN-OWN-01 (a) or (d) it stays `Untested` | forl-warrantd (created dormant) |
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ §70.10 M5 @@
-| Seats and classes | Company seats (§33, §39). BET-14b: DC-LAB via the LIMS conduit and DC-SCHED as schedule-of-record, conditional on OPEN-OWN-01 option (c) and OT/cyber review (FE-13; DR-X5-14). DC-NOM-AFFIDAVIT stays Band B, sworn by an officer or designee (C108) |
+| Seats and classes | Company seats (§33, §39). BET-14b: DC-LAB via the LIMS conduit, DC-SCHED as schedule-of-record, and DC-WO (with DC-DQ's CMMS requests) via `cmms-req`, conditional on OPEN-OWN-01 option (c) and OT/cyber review (FE-13; DR-X5-14). DC-NOM-AFFIDAVIT stays Band B, sworn by an officer or designee (C108) |
@@ §70.17 Exit inventories (generated from gen_partXI/) @@
-| BD-272 | BET-14b on the post-M2 pilot write lane: DC-LAB via the LIMS conduit, DC-SCHED as schedule-of-record (FE-13) *(conditional: pilot-write-lane)* | observed: recorded if available, never blocks (FE-04) |
+| BD-272 | BET-14b on the post-M2 pilot write lane: DC-LAB via the LIMS conduit, DC-SCHED as schedule-of-record, DC-WO via CMMS requests (FE-13) *(conditional: pilot-write-lane)* | observed: recorded if available, never blocks (FE-04) |
@@ WP-M5-02 (bead source: gen_partXI/) @@
-| BD-272 | 3 | BET-14b on the post-M2 pilot write lane: DC-LAB via the LIMS conduit, DC-SCHED as schedule-of-record (FE-13) *(conditional: pilot-write-lane)* | BD-271, BD-234 | Activates only on a recorded, affirmative signed pilot write-lane clearance under OPEN-OWN-01 option (c) and an OT/cyber review (DR-X5-14); absent clearance is recorded as a scoped inactive lane. DC-LAB and DC-SCHED are tested separately against the admitted authority and applicability evidence; no A3/A4 outside FORL's ledger before M5. | authority study |
+| BD-272 | 3 | BET-14b on the post-M2 pilot write lane: DC-LAB via the LIMS conduit, DC-SCHED as schedule-of-record, DC-WO via CMMS requests (FE-13) *(conditional: pilot-write-lane)* | BD-271, BD-234 | Activates only on a recorded, affirmative signed pilot write-lane clearance under OPEN-OWN-01 option (c) and an OT/cyber review (DR-X5-14); absent clearance is recorded as a scoped inactive lane. DC-LAB, DC-SCHED and DC-WO (`cmms-req`) are tested separately against the admitted authority and applicability evidence; no A3/A4 outside FORL's ledger before M5. | authority study |
```

### R4-cc_J-05 · ADR-006: the single-home ID grammar has no production for `INT` records, yet "Lint refuses an unparsable ID"

- **Target.** `12_partIX.md` §60.9, the "ID grammar" bullets. FE-06 makes this the single home.
- **Category.** Correctness and consistency. **Severity.** Medium. **Sampled decision.** ADR-006 (row 2).
- **Rationale.** ADR-006 defines four id kinds for checks, but §60.9's productions cover only `G-`, `KILL-`, `GRD-`,
  `INV-`, `BET-`, `OPEN-` and `FORL-REF-`, and the list ends "Lint refuses an unparsable ID".
  - `INT-AS-001` is a registered M0 gate row (§66.2) and an M0 exit gate (§70.4), and it has no production, so the
    lint as written refuses it.
  - The `INT` prefix is also used for adjudication settlements (`INT-cc2-4`), which are provenance citations
    (Appendix H.1), not registry rows. The two uses need distinct productions.
  - Most other §0.3 kinds have no production either (`BD-nnn`, `UA-FORL-nn`, `ORC-nn` and others), so the scope of
    the lint needs one sentence.

  The reason for ADR-006 itself goes into the §0.3.1 register (R4-cc_J-02).
- **Diff.**

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ §60.9 ID grammar @@
 - `GRD-<AREA>-<NN|NAME>` parses `GRD-PUB-03` and `GRD-RET-UU`; `INV-<AREA>-<N>` keeps the number as minted
   (`INV-WAR-1`, `INV-VV-06`): zero-padding is never normalised, so `INV-WAR-01` is not `INV-WAR-1`.
+- `INT-<AREA>-<NNN>` parses `INT-AS-001`: an admission record (ADR-006) bound to a tracked `Cargo.lock`; without
+  one it reads NOT_APPLICABLE (Appendix G.2). `INT-cc<N>-<N>` (`INT-cc2-4`, `INT-cc3-20`) is an adjudication
+  settlement cited as provenance (Appendix H.1); it is never minted into a registry, and the lint rejects it in a
+  registry id field.
 - `BET-<NN>[a-z]?` and `BET-<AREA>-<NN>[a-z]?` parse `BET-14a`, `BET-GYM-01b` and `BET-WAR-03`.
@@ @@
-- Aliases are exact strings in `registries/aliases.toml`. Lint refuses an unparsable ID.
+- Every other kind listed in §0.3 (`ADR-nnn`, `BD-nnn`, `WP-<M>-nn`, `UA-FORL-nn`, `FD-nn`, `ORC-nn`, `HC-nn`,
+  `FOIL-n`, `PD-nn`, `DC-*`, `HA-*` and the rest) parses by the form §0.3 gives it.
+- Aliases are exact strings in `registries/aliases.toml`. Lint refuses an unparsable ID.
```

### R4-cc_J-06 · ADR-022: §13.8 says "No FrankenSim fork … does not move", but §69.2 offers the owner "confirm; amend" on that premise

- **Target.** `03_partIII_a.md` §13.8 ("\"No FrankenSim fork\" is ADR-022 and does not move") and `01_part0_partI.md`
  §1.7, the "Expand FrankenSim's materials database" row.
- **Category.** Consistency and clarity. **Severity.** Medium. **Sampled decision.** ADR-022 (row 5).
- **Rationale.** The two statements contradict each other.
  - OPEN-OWN-15 (§69.2) lists "no FrankenSim fork" among four unattributed premises. It offers the owner "confirm;
    amend", and until the ruling it records ADR-022 as `attribution = lead_default`. C023 (VER) backs this: "without
    forking" is a sibling norm, not an owner statement.
  - §13.8 tells the reader the premise "does not move".

  A fresh agent cannot tell whether an owner amendment is admissible. The plan's own evidence says it is: the owner
  outranks a lead ADR. The decision stays binding on the plan either way. Meanwhile §1.7's "Session finding" cell,
  "Siblings are read-only to this program", only restates the decision. The why paragraph now lives in §0.3.1
  (R4-cc_J-02).
- **Diff.**

```diff
--- a/planning/plan_parts/03_partIII_a.md
+++ b/planning/plan_parts/03_partIII_a.md
@@ §13.8 The gated lanes (ADR-019) @@
-calibrate-down gains a reconciliation check. "No FrankenSim fork" is ADR-022 and does not move. U07 is answered by
+calibrate-down gains a reconciliation check. "No FrankenSim fork" is ADR-022: binding on this plan and recorded
+`attribution = lead_default` until the owner confirms or amends it under OPEN-OWN-15 (C023 VER: a sibling norm, not an
+owner statement; why in §0.3.1). U07 is answered by
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ §1.7 Owner intent and the four tensions @@
-| Expand FrankenSim's materials database | Siblings are read-only to this program | ADR-022: consume, never fork; `forl-refining-v1-*` packs through FrankenSim's own pack path; `UA-FORL-nn` asks include domain-general cards for FS's `seed-v1` | G-SUB-PACK; GATE-M3-MATDB; PK-10 (§54.8) | OPEN-OWN-02 and -04 gate FORL pack emission. FS owns upstream card acceptance (UA-FORL-29) |
+| Expand FrankenSim's materials database | Siblings are owned elsewhere and keep moving; a fork would expand a copy, not FrankenSim, and would break the one-revision FS pin (why: §0.3.1, ADR-022) | ADR-022: consume, never fork; `forl-refining-v1-*` packs through FrankenSim's own pack path; `UA-FORL-nn` asks include domain-general cards for FS's `seed-v1` | G-SUB-PACK; GATE-M3-MATDB; PK-10 (§54.8) | OPEN-OWN-02 and -04 gate FORL pack emission. FS owns upstream card acceptance (UA-FORL-29). OPEN-OWN-15 attributes the no-fork premise |
```

### R4-cc_J-07 · The lifecycle's "simulate may be skipped only when the card says why" has no reason, no field and no guard

- **Target.** `09_partVI.md` §43.1 (the Lifecycle row), §43.3 (the `DecisionCard` schema) and §43.4 (the card guards).
- **Category.** Correctness and clarity. **Severity.** Medium. **Sampled decision.** DESIGN `09_partVI.md:687` (row 19).
- **Rationale.** The seven-stage lifecycle has a reason: a card is the unit a human reads, a forecast the unit that is
  scored, and a digest the unit that is authorized (§43). The skip rule has none, and its cited source, B4 §6.9(d),
  says nothing about skipping. Nothing enforces it either: `DecisionCard` has no field that records a skipped
  simulation, and no guard checks one.
  - Whether a skip is legal can be derived from the plan's own rules. A card's `LossMatrix` is "alternatives ×
    scenarios on CRN pairs" (G-HELM-7), and an execution effect needs a feasibility witness (405). Both come out of the
    simulate stage (`plan_solve` writes the `PlanCertificate`; `whatif` writes the forks).
  - The only cards with nothing to simulate are those whose alternatives are `DoNothing` or `BuyInformation`, or a
    FORL-ledger information write: DC-FCST and DC-DQ flags produce claims, not effects (§7; FE-13), and 405 already
    exempts `DoNothing` and a `BuyInformation` that refreshes the stale passport.

  Turning "says why" into that checkable condition gives a fresh agent a rule it can follow and a gate can test.
- **Diff.**

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ §43.1 Verdict table @@
-| Lifecycle | Seven stages; the `ask` stage may be skipped (verbs directly) and the `simulate` stage may be skipped only when the card says why | **DESIGN** | B4 §6.9(d); meta PQ-7 |
+| Lifecycle | Seven stages; the `ask` stage may be skipped (verbs directly). The `simulate` stage may be skipped only by a card with no physical or commercial execution effect (alternatives `DoNothing`, `BuyInformation`, or a FORL-ledger information write such as DC-FCST or DC-DQ flags), which records `simulation: Skipped(NoExecutionEffect)`; every other card cites the simulate-stage records its `LossMatrix` (G-HELM-7) and feasibility witness (405) were computed from (GRD-SG-SIM) | **DESIGN** | B4 §6.9(d); meta PQ-7; R4-cc_J-07 |
@@ §43.3 The card schema @@
+    pub simulation: SimulationRecord,        // Ran { plan: Option<PlanCertificateRef>, forks: Vec<Digest32> } |
+                                             // Skipped(NoExecutionEffect); checked by GRD-SG-SIM (§43.4)
     pub refusals: Vec<RefusalPayload>,       // every refusal met while drafting stays on the card
@@ §43.4 Card guards @@
 | G-HELM-7 | Regret computed on a different scenario set from the alternatives' values | refuse |
+| GRD-SG-SIM | `simulation = Skipped(NoExecutionEffect)` on a card whose alternatives include a physical or commercial execution effect, or `Ran` with no record from which the `LossMatrix` was computed | refuse the card |
```

### R4-cc_J-08 · FE-03: Part VI's G-WAR-02 requires at M0 a presence ceremony that arrives at M2

- **Target.** `09_partVI.md` §44.10, the G-WAR-02 row.
- **Category.** Consistency. **Severity.** Medium. **Sampled decision.** FE-03 (row 6).
- **Rationale.** FE-03's rule ("No gate may precede the slice it tests") is well argued. §0.7 cites mining writing
  PASS records for crates that were not in the build, and INV-VV-06 makes the registry loader refuse such a gate. FE-03
  also keeps "the full signer ceremony" later than M0. The canonical gate row (§66.3) and §63.9 agree that at M0
  minting needs only the presence *step* with non-durable development keys, and §63.3 adds the presence ceremony at
  M2. §66.3 reads: minting needs "the interactive presence step (the presence ceremony arrives at M2)". Part VI's row
  says instead "minting needs the presence ceremony (minimal `forl-signer` slice)" at M0. Read
  literally, that is a gate that cannot pass at M0, which is the failure FE-03 exists to prevent.
- **Diff.**

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ §44.10 Invariants, gates and refusals @@
-| G-WAR-02 | key-custody proof: no agent-facing binary reaches signer code; minting needs the presence ceremony (minimal `forl-signer` slice) | — | M0 |
+| G-WAR-02 | key-custody proof: no agent-facing binary reaches signer code; minting needs the interactive presence step with non-durable development keys (minimal `forl-signer` slice; the presence ceremony arrives at M2, §63.3; canonical row §66.3) | — | M0 |
```

### R4-cc_J-09 · The M1 truth set gives no reason why offsites and utilities are L1 truth; the reason (E068) sits only in §15.8

- **Target.** `03_partIII_a.md` §13.4, after the rung-map table (the home of the per-unit rung map; §16.2.8 and §24.3
  restate it).
- **Category.** Clarity. **Severity.** Low. **Sampled decision.** DESIGN `06_partIII_d.md:85` (row 17).
- **Rationale.** All three truth-set tables agree, but each cites only "FE-28". The mechanism appears only in the CVC
  section (§15.8: "E068: offsites bind"; and the parcel-scale offsite screen). A fresh agent deciding whether a new
  unit or header belongs in M1 L1 truth needs the reason and the rule where the rung map lives. The rule already
  exists as G-SP-LEVER (§24.3). The paragraph below uses only the plan's evidence: E068, thesis sentence 3, H-000,
  §19.1's "IF97 always (cheap)", the §16.2.9 per-step budget and G-SP-LEVER.
- **Diff.**

```diff
--- a/planning/plan_parts/03_partIII_a.md
+++ b/planning/plan_parts/03_partIII_a.md
@@ §13.4 The L0–L3 ladder @@
 | Offsites and utilities: fuel gas, H₂ network, steam, flare, cooling water, wastewater | L1 balances | capacity rows | — | — | in M1 truth (FE-28) |
@@ after the rung-map table @@
+**Why offsites and utilities are L1 truth at M1 (FE-28; E068).** Offsites and utilities (H₂, SRU, amine, SWS, fuel
+gas, flare, steam, cooling water, wastewater) often bind before crude nameplate (E068), and the value FORL targets sits
+in couplings across owners (spine thesis sentence 3; H-000). The planner sees them as capacity rows, while truth runs
+their L1 balances. So an agent that prices an amine, SWS, SRU or H₂ limit correctly has a real lever, and the CVC's
+parcel-scale offsite screen (§15.8) has something true to screen against. They are cheap to run: steam is IF97
+always (§19.1), and a header is one kernel solved every step within §16.2.9's per-step budget. A fresh agent adding a
+unit or header to M1 truth checks two things: does it bind a decision that an active lever scores, and does it fit
+the §16.2.9 budget? If both hold, it is L1 truth. If not, it is disclosed L0, and G-SP-LEVER requires `decision_only`
+credit for any lever whose curvature-bearing unit is at disclosed L0 (§24.3).
+
 Disclosed L0 truth means the planner and truth share that unit's model *form*; θ* may offset its vector's parameters
```

### R4-cc_J-10 · §54.7 gives no reason why property correlations are FORL kernels rather than FrankenSim methods, and the crate map omits them

- **Target.** `11_partVIII.md` §54.7, the DESIGN bullet ("Correlations run as FORL kernels"), and `12_partIX.md`
  §60.3, the `forl-stream` and `forl-assay` rows.
- **Category.** Clarity and consistency. **Severity.** Low. **Sampled decision.** DESIGN `11_partVIII.md:355` (row 11).
- **Rationale.** The bullet says what and where, but not why. The only reason it gives ("there is no `forl-blend`
  crate in the §60 map") is a constraint, not a reason. The evidence is in the plan:
  - FrankenSim has no characterisation methods (§53 thermo row, C018 VER);
  - FS's `seed-v1` takes only domain-general data (UA-FORL-29);
  - C033 (PART) explains why blend rules must be registered cards with validity boxes, since G-SUPPORT refuses
    unregistered linear averages;
  - §20's blend ladder depends on a deliberate gap between the planner's rules and truth's.

  The §60.3 crate rows, which set the LOC budgets, also do not list property-method or blend-rule cards among what
  `forl-stream` and `forl-assay` own, although §54's table (row "Property methods") does. While editing, the bullet
  switches to the canonical oracle ids `ORC-nn` (§0.3: `O-nn` is an alias) and the canonical gate id G-VV-RG2-01
  (§66.4: G-M1-ORACLES is a pointer to it).
- **Diff.**

```diff
--- a/planning/plan_parts/11_partVIII.md
+++ b/planning/plan_parts/11_partVIII.md
@@ §54.7 Property methods @@
 - **DESIGN.** Correlations run as FORL kernels in `forl-assay` (characterisation) and `forl-stream` (blend-rule cards,
   §14.10; there is no `forl-blend` crate in the §60 map), with constants
   and validity as registered cards, optionally emitted as `property-method` constitutive-v1 packs (law = method ID,
   parameters = constants; RR1 G1). Methods (RR6 §1.4–1.6, §2.5): RD80/RD87, Kesler–Lee, Lee–Kesler ω, Twu, Watson
-  K; Lee–Kesler ideal-gas c_p; RVP^1.25 index; Refutas (O-37: 14.534/10.975); D4737 cetane index (O-09: 45.2);
-  shrinkage (O-07; C033 PART: StdVolume needs a card; FE-01: `IdealVol60` is non-conserved); Wiehe S_BN/I_N.
-- **Oracle gating (B7:486).** O-09, O-11, O-18 and O-37 stay `Estimated` until the two-source check at M1
-  (`GATE-M1-ORACLES`). Serves DC-BLEND, DC-CRUDE, DC-LAB; Planner, ProductMarketer, CrudeTrader.
+  K; Lee–Kesler ideal-gas c_p; RVP^1.25 index; Refutas (ORC-37: 14.534/10.975); D4737 cetane index (ORC-09: 45.2);
+  shrinkage (ORC-07; C033 PART: StdVolume needs a card; FE-01: `IdealVol60` is non-conserved); Wiehe S_BN/I_N.
+- **Why FORL kernels and registered cards.** FrankenSim has no characterisation or blend correlations (§53 thermo
+  row; C018 VER), and these correlations are refining-specific, so ADR-022's upstream route for domain-general data
+  (UA-FORL-29) does not fit them. They are K-layer kernels because every cut and blend result enters C0/C1 replay
+  (§61.5) and must run Cx-free (FE-02). They are registered cards with validity boxes, not inline formulas, for two
+  reasons. An unregistered linear average (volume-weighted sulfur, linear RON) is the defect G-SUPPORT refuses
+  (C033 PART). And §20's planner–truth gap must be a declared difference between cards, not an accident of code. A
+  new correlation is therefore a `PropertyMethodCard` with an oracle row (§64.7), placed in the crate that consumes
+  it: `forl-assay` for characterisation, `forl-stream` for blending.
+- **Oracle gating (B7:486).** ORC-09, ORC-11, ORC-18 and ORC-37 stay `Estimated` until the two-source check at M1
+  (G-VV-RG2-01; ORC-18 is source-only until G-SUB-THERMO). Serves DC-BLEND, DC-CRUDE, DC-LAB; Planner,
+  ProductMarketer, CrudeTrader.
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ §60.3 The crate table @@
-| forl-stream | K | Cutpoint | `StreamState`, `OriginVec`, n-ary merge and split, `StepReceipt` | basis, qty, claim | — | M0 | 6–10 |
+| forl-stream | K | Cutpoint | `StreamState`, `OriginVec`, n-ary merge and split, `StepReceipt`; blend-rule `PropertyMethodCard`s (§14.10, §54.7; M1) | basis, qty, claim | — | M0 | 6–10 |
-| forl-assay | K | Cutpoint | `AssayRevision`, `CrudeGradeCard`, cutting, `PseudoBinding` | basis, claim | — | M1 | 8–12 |
+| forl-assay | K | Cutpoint | `AssayRevision`, `CrudeGradeCard`, cutting, `PseudoBinding`; characterisation `PropertyMethodCard`s (§54.7) | basis, claim | — | M1 | 8–12 |
```

### R4-cc_J-11 · §15.5's Phase column says "M1 account" for contaminants that §15.1 and §14.4 carry from M0

- **Target.** `03_partIII_a.md` §15.5, the contaminant table.
- **Category.** Consistency. **Severity.** Low. **Sampled decision.** DESIGN `03_partIII_a.md:875` (row 13).
- **Rationale.** The decision is well argued. §21 explains that TAN and chloride drive naphthenic-acid corrosion,
  NH₄Cl deposition and HCl dew point, and R1 v0 dropped TAN, which is why INV-SP-15 exists. §15.1 says these accounts
  are "carried in C0 accounts from M0", and §14.4's M0 `StreamState` holds every one of them: `traces` covers Cl, Hg,
  As, Si and Na, `salts` covers the salts, and `elem` covers Ni and V. §15.5's Phase column instead says "M1 account"
  for Na, Hg, As and Si, "M1 accounts" for chloride, and "M1" for salts.
  - An M0 implementer of BD-054 who reads §15.5 could leave these columns out of the M0 schema.
  - Adding them later is the schema change that ADR-017 and FE-27 exist to prevent.

  The column means the phase at which a *consumer* first uses the account, so the fix relabels it.
- **Diff.**

```diff
--- a/planning/plan_parts/03_partIII_a.md
+++ b/planning/plan_parts/03_partIII_a.md
@@ §15.5 Contaminants @@
-| Contaminant | Carried as (§14) | Threshold or mechanism (RR6 §7.2; IW-01) | Consumers | Phase |
+| Contaminant | Carried as (§14) | Threshold or mechanism (RR6 §7.2; IW-01) | Consumers | First consumer (every account exists from M0, §14.4; INV-SP-15) |
-| Chloride → NH₄Cl | Cl (salts + organic) | deposits when p_NH₃·p_HCl > K_p(T), ln K_p = A − B/T, ΔH ≈ 176 kJ/mol | CDU overhead, HT effluent | M1 accounts; M4 cards |
+| Chloride → NH₄Cl | Cl (salts + organic) | deposits when p_NH₃·p_HCl > K_p(T), ln K_p = A − B/T, ΔH ≈ 176 kJ/mol | CDU overhead, HT effluent | M1; M4 cards |
-| Na | trace | FCC catalyst poison [U] | FCC | M1 account |
+| Na | trace | FCC catalyst poison [U] | FCC | M1 |
-| Hg | trace | partitions to light ends [U on the partition model] | gas plant, wastewater, product specs | M1 account |
+| Hg | trace | partitions to light ends [U on the partition model] | gas plant, wastewater, product specs | M1 |
-| As, Si | trace | naphtha HT catalyst poisons; Si from coker antifoam [U] | NHT, reformer, isom | M1 account |
+| As, Si | trace | naphtha HT catalyst poisons; Si from coker antifoam [U] | NHT, reformer, isom | M1 |
```

### R4-cc_J-12 · ADR-014: Appendix G states the co-filing rule with no reason and no test for when to mint a new id

- **Target.** `15_appendices.md`, the Appendix G introduction.
- **Category.** Clarity. **Severity.** Low. **Sampled decision.** ADR-014 (row 4).
- **Rationale.** ADR-014 appears once in the plan, as a clause with no reason. The one co-filed case in the plan holds
  two ids for what may be one change: UA-FORL-21 is "co-file UA-FCHEM-11" (§56.1), and Appendix G's co-filed row also
  lists UA-FCHEM-11. A fresh agent cannot tell when to mint and when to cite. The reason and the test go into the
  §0.3.1 register (R4-cc_J-02). Here Appendix G gets the operative sentence and a cross-reference.
- **Diff.**

```diff
--- a/planning/plan_parts/15_appendices.md
+++ b/planning/plan_parts/15_appendices.md
@@ Appendix G · Upstream asks and the foundation dependency ledger @@
 FORL consumes and never forks (ADR-022). Every change another repository must make is a `UA-FORL-nn` ask routed
-through the owner; asks co-filed with FrankenChemistry keep `UA-FCHEM-nn` (ADR-014). Each ask has a fail-closed
-default that lets FORL proceed without it.
+through the owner; asks co-filed with FrankenChemistry keep `UA-FCHEM-nn` (ADR-014; why in §0.3.1). FORL mints a
+`UA-FORL-nn` beside an existing ask only when its acceptance condition differs, and that row names the ask it extends
+and the difference; otherwise FORL cites the existing id. Each ask has a fail-closed default that lets FORL proceed
+without it.
```

### R4-cc_J-13 · ADR-001: §69.2 points to R1 §2 for "rename is mechanical" instead of the plan's own mechanism

- **Target.** `13_partX.md` §69.2, the OPEN-OWN-02 row.
- **Category.** Clarity (self-containment). **Severity.** Low. **Sampled decision.** ADR-001 (row 1).
- **Rationale.** "(rename is mechanical, R1 §2)" sends the reader to a planning artifact outside the plan, which spine
  §1 forbids. The plan itself holds the mechanism: §54.1's namespace independence (the source digest excludes the
  prefix) and the `FREF-REF-nnn` alias column in §60.9. The reason for `forl-` now lives in §0.3.1 (R4-cc_J-02).
- **Diff.**

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §69.2 The owner-ruling packet @@
-| OPEN-OWN-02 | OPEN-OWN-U08; OPEN-R1-01 | Crate, code and pack prefix | `forl-`/`FORL-REF-`; `frefine-`/`FREF-REF-` | `forl-` in plans and internal crates (rename is mechanical, R1 §2); nothing published | 13 exact crates.io checks per prefix, historical (FE-12) | **crate publication; emission of `forl-refining-v1-*` and `forl-pc-v1-…` packs; minting `SpeciesToken`/`PackId` into any shared store; the G-M3-MATDB re-run.** Reading FS ids is not blocked (FE-07) |
+| OPEN-OWN-02 | OPEN-OWN-U08; OPEN-R1-01 | Crate, code and pack prefix | `forl-`/`FORL-REF-`; `frefine-`/`FREF-REF-` | `forl-` in plans and internal crates (rename is mechanical: the source digest excludes the prefix, §54.1, and §60.9 lists the `FREF-REF-nnn` aliases; why `forl-`: §0.3.1); nothing published | 13 exact crates.io checks per prefix, historical (FE-12) | **crate publication; emission of `forl-refining-v1-*` and `forl-pc-v1-…` packs; minting `SpeciesToken`/`PackId` into any shared store; the G-M3-MATDB re-run.** Reading FS ids is not blocked (FE-07) |
```

### R4-cc_J-14 · INV-SG-1 is phased M1 in §41.11, but the §41 phase table says it "holds from M0"

- **Target.** `09_partVI.md` §41.11, the INV-SG-1 row.
- **Category.** Consistency. **Severity.** Low. **Sampled decision.** DESIGN `09_partVI.md:51` (row 20).
- **Rationale.** The registry decision is among the best justified in the sample (§41.2 gives five reasons, each tied
  to a mining FACT). The phase table ships a registry-generated CLI at M0 "so INV-SG-1 holds from M0", and the Admin
  row repeats that. The invariant row still says M1, so a CI parity check could be scheduled a phase late.
- **Diff.**

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ §41.11 Invariants, gates, bets and kills @@
-| INV-SG-1 | CLI, MCP, TUI and seats expose exactly the registry, with identical schemas and refusals | M1 |
+| INV-SG-1 | CLI, MCP, TUI and seats expose exactly the registry, with identical schemas and refusals, for the surfaces installed in each phase (CLI from M0; MCP and seats from M1; TUI from M3) | M0 |
```

### R4-cc_J-15 · FE-11's ceremony budget is counted two ways: §65.7 adds `forl-claims.json` to the 15% LOC cap

- **Target.** `13_partX.md` §65.7, the "Budget" bullet.
- **Category.** Consistency. **Severity.** Low. **Sampled decision.** FE-11 (row 7).
- **Rationale.** KILL-VV-CEREMONY fires when "the 15% LOC cap" is hit twice in one milestone (§67.2), so the numerator
  must have one definition. The canonical gate row G-VV-RGR-09 (§64), §60.8 rule 6 and §64's failure table all count
  `xtask` plus `forl-vv`. §65.7 adds `forl-claims.json`, a data file. The fix aligns §65.7 with the gate row. The
  maintenance cost of the claims registry is already covered by §65.7's own clause that setup, maintenance and wall
  time are measured.
- **Diff.**

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §65.7 The ceremony budget @@
-- **Budget.** `forl-claims.json`, `xtask` and `forl-vv` together stay ≤ 15% of workspace LOC (G-VV-RGR-09). Setup,
-  maintenance and wall time are measured, not only LOC.
+- **Budget.** `xtask` and `forl-vv` together stay ≤ 15% of workspace LOC (G-VV-RGR-09; the numerator KILL-VV-CEREMONY
+  counts). Setup, maintenance and wall time, including `forl-claims.json` upkeep, are measured, not only LOC.
```

### R4-cc_J-16 · Kernel order step 5 does not say carbon is apportioned as integers, so "closure by construction" is implicit for C

- **Target.** `03_partIII_a.md` §13.3, kernel order step 5.
- **Category.** Clarity. **Severity.** Low. **Sampled decision.** DESIGN `03_partIII_a.md:99` (row 16).
- **Rationale.** The decision's own reason is "Closure then holds by construction, not by test". Steps 2–4 make that
  explicit for S, N, O, metals and H. Step 5 says only that the lumps are "renormalized to the carbon that remains",
  and an agent who renormalizes in floating point and rounds will hit `elem_residual ≠ 0`, which is IntegrityFault 102
  (the `ClosureReceipt` in §13.3). One clause closes the gap.
- **Diff.**

```diff
--- a/planning/plan_parts/03_partIII_a.md
+++ b/planning/plan_parts/03_partIII_a.md
@@ §13.3 Ledger-up conservation @@
 5. Carbon moves with mass. Coke is fixed first (FCC heat balance, coker card), then the liquid and gas lumps are
-   renormalized to the carbon that remains.
+   renormalized to the carbon that remains, and that integer µmol C is apportioned across lumps and bins by the same
+   largest-remainder rule, so carbon also closes by construction.
```

---

## Scoring table (20 decisions)

Scoring rule:
- **JUSTIFIED**: the home gives a mechanism, a real rejected alternative, and a cost or risk; the citing sites agree,
  or differ only on a nit noted as a low proposal.
- **THIN**: a reason exists but is partial, or lives away from the home.
- **MISSING**: no reason anywhere in the plan.
- **INCONSISTENT**: whatever the state of the reason, a citing site contradicts the home in numbers, phases, ids or
  owners, so that two readers would build or gate differently.

| # | Decision (stratum) | Home | Cited at (checked by grep in the parts and the assembled plan) | Why paragraph? | Alternative real? | Consistent? | Fresh agent can decide? | Score | Proposal |
|---|---|---|---|---|---|---|---|---|---|
| 1 | ADR-001 prefix `forl-` (ADR) | none in plan; §0.3, §54.1, §69.2 OPEN-OWN-02 | §0.3 rows; §54.1 namespace independence; §60.9 `FREF-REF` aliases; §69.1/§69.2 OPEN-OWN-02 and U08; BD-020, BD-098, BD-248; App G UA-FORL-03 | partial: "rename is mechanical, R1 §2" (external pointer); "Cheap before publication"; no reason for `forl-` over `frefine-` | yes (`frefine-`, checked; FE-12) | yes (13 checks per prefix everywhere) | for naming yes, for why no | THIN | 02, 13 |
| 2 | ADR-006 gate, guard and INT kinds; `GATE-X` alias (ADR) | §60.9 ID grammar (FE-06) | §0.3 G/GRD/INT row; §8.5 guards; §66.1 aliases; §66.7 alias table; G-Q001 note | none | yes (`GATE-` spelling kept as alias) | **no**: no `INT` production although "Lint refuses an unparsable ID" and INT-AS-001 is an M0 gate (§66.2, §70.4); `INT-` shared with `INT-ccN-n` settlements | partly | INCONSISTENT | 05, 02 |
| 3 | ADR-010 world/gym seam (ADR) | §34.7 | §24.2, §24.4, §24.5, §24.6, §25.3, §34.7, §35.3, §41 seat row, §60.3, §63.6, App A; also "chemistry ADR-010" in §69.2 (a different ADR) | yes (§34.7 split; C044 PART; FE-02 twin-history) | yes (B2's single trait) | **no**: K-layer `ActorPort` returns `ChannelValue` homed in E-layer `forl-observe`; `forl-plannermodel` → `forl-observe` → `forl-truth` contradicts "No path to forl-truth" (§24.5, §24.6) | would build an upward edge or a transitive truth link | INCONSISTENT | 01, 02 |
| 4 | ADR-014 asks keep the raising repo's id (ADR) | App G intro (one clause) | §0.3 RISK/UA row; App G co-filed row; §56.1 UA-FORL-21 "co-file UA-FCHEM-11" | none | not stated | ambiguous (two ids, UA-FORL-21 and UA-FCHEM-11, for one co-filed ask) | cannot tell when to mint and when to cite | MISSING | 12, 02 |
| 5 | ADR-022 consume, never fork (ADR) | none (§1.7 row, NONGOAL-06, App G, §59.5) | 23 lines: §1.7, §5.2, §13.8, §27 lift, §54, §56.1, §59.5, §69.2, App G, App L, §70.2, §72 | thin: "Siblings are read-only to this program" restates the decision; the lift-with-provenance rule is present (FD-15) | implied (fork or vendor), not argued | **no**: §13.8 "does not move" vs §69.2 OPEN-OWN-15 "confirm; amend", `attribution = lead_default` (C023 VER) | knows the rule; not whether the owner can amend it | INCONSISTENT | 06, 02 |
| 6 | FE-03 no gate precedes its slice (FE) | INV-VV-06 (§66.1); per-item rows | 65 lines: §2.6, §10.3, §13.9, §16.2.9, §25.8, §41, §44.10, §66.3, §70, BD-202, BD-085 | yes (§0.7 E031: PASS records for crates not in the build; speed arithmetic §13.9, §2.6) | yes (B5 and meta timing) | **no**: §44.10 G-WAR-02 at M0 needs "the presence ceremony", which arrives at M2 (§63.3; §66.3 says "presence step") | yes, except G-WAR-02 | INCONSISTENT | 08 |
| 7 | FE-11 `forl-verify` scope; RGX-02(a) measured; KILL-VV-CEREMONY (FE) | §63.5, §64.9, §67.2 | 28 lines: §36, §60.8, §63.5, §64.9, §65.7, §66, §67.2, App C DR-07, BD-207, BD-209, BD-212 | yes (symmetric defects cancel in paired reward; B7's 25% trigger cannot fire under a 15% cap; three trust roots, DR-17) | yes (B7's blocking search) | nit: §65.7 counts `forl-claims.json` in the 15% LOC cap | yes | JUSTIFIED | 15 |
| 8 | FE-13 BET-14a/14b split (FE) | §3 BET rows; §46.7 | 20 FE-13 lines and 46 BET-14a/b lines: §3, §5.4, §7, §20.8, §44.6, §46.4, §46.5, §46.7, §66.5, §70, BD-234, BD-272 | yes, spread out (claims not effects, §7; OT/cyber review 6–18 months, §46.4) | yes (B4's single BET-14) | **no**: DC-WO in BET-14b in §3, §44.6, §46.4, §46.5, but not in §46.7, §70.10 or BD-272; §66.5 lets a G-WAR-05 Fail falsify BET-14a | DC-WO grants untested | INCONSISTENT | 04 |
| 9 | FE-20 BET-15/16 evidence (FE) | §3; §64 | 8 lines: §0.7, §3, §36.4, §64 (BET table, KILL-VV-MUTANT), BD-209, BD-211 | yes (bead closure is gameable, E031 §0.7; "Mutants are not IID, so G-VV-RGR-10 reports per-family denominators") | yes (bead counts; IID mutant rate) | yes | yes | JUSTIFIED | — |
| 10 | FE-26 capital seat phasing (FE) | §32.1 | 21 lines: §21, §32.1, Part IV phase map, §32 phases, §35.12, §39, §46.2, §70.8–§70.10, BD-264, BD-269 | present but spread out (FE-10 integrity; σ_b pilot BD-346, §2.6; FE-21 checks; G-M4-CAP) | yes (meta and B2 capital at M3) | **no**: "scored seat at M4" (spine, §32.1, phase map, §32 phases) vs "(unscored)" (§35.12) vs "pilot at M4, scored at M5" (§70.9) | cannot tell if an M4 number is a claim | INCONSISTENT | 03 |
| 11 | Property correlations as FORL kernels (`11_partVIII.md:355`, DESIGN) | §54.7 | §54 table row "Property methods"; §14.10; §20.6 blend table; §60.3 crate rows (omit them) | none for FORL-side vs FS-side; "no `forl-blend` crate" is a constraint | implied (FS method; a `forl-blend` crate) | nit: crate rows omit the cards; `O-nn` alias where `ORC-nn` is canonical | knows where, not why | THIN | 10 |
| 12 | Forecast-ledger phasing (`02_partII.md:560`, DESIGN) | §10 | 20 G-M0-FORECAST lines: §10.1–§10.3, §52.4, §60.3 forl-calib row, §66.3, §70.4, BD-050 | yes (§10.1: "a week not recorded cannot be bought back"; scoring waits for `forl-calib`, FE-03) | yes (R1's ledger in `forl-calib` at M1) | yes (§10.2 placement matches §52.4 and §60.3) | yes | JUSTIFIED | — |
| 13 | Contaminants in C0 accounts from M0 (`03_partIII_a.md:875`, DESIGN) | §14.4 schema; §15.5 | §14.4, §14.10, §15.5, §16, §21.6 (05:584), INV-SP-15, BD-054, App E row 1 | yes (§21: damage mechanisms; R1 v0 dropped TAN) | yes (R1 v0; additive attributes) | **no**: §15.5 Phase column says "M1 account" for Na, Hg, As, Si and chloride, against "from M0" | an M0 schema could omit traces | INCONSISTENT | 11 |
| 14 | Marks are `V^π_ref`, V* reserved (`08_partV.md:805`, DESIGN) | §37.3 | §21.11 (05:744), §37.3, §37.4, §37.5 | yes (§37.3; §37.4 worked fixture; alternative-continuation test) | yes (calling the mark V*) | yes | yes | JUSTIFIED | — |
| 15 | Blend physics ladder (`05_partIII_c.md:22`, DESIGN) | §20.1 verdict row; reason in §20.6 | §13.4 blending row, §14.10, §20.1, §20.6, §54.7 | yes ("if the planner LP equals plant truth, agents learn nothing about giveaway", RR6 §13c; G-SUPPORT, C033) | yes (planner = truth) | yes (ORC-09 45.2 and Refutas match §54.7) | yes | JUSTIFIED | — |
| 16 | Kernel order for a reaction unit (`03_partIII_a.md:99`, DESIGN) | §13.3 | §13.3 closure table, `ClosureReceipt`, §17 cards | yes ("closure holds by construction, not by test"; struck slack rules, DR-X4-8) | yes ("coke or CO/CO₂ closes C") | yes; nit: step 5's integer carbon is implicit | yes | JUSTIFIED | 16 |
| 17 | M1 L1 truth set incl. offsites (`06_partIII_d.md:85`, DESIGN) | §13.4 rung map (also §16.2.8, §24.3) | §13.4, §13.10 phases, §16.2.8, §19.1, §22, §24.3, BD-117, BD-118 | thin: FE-28 cited; E068 "offsites bind" only in §15.8 | yes (capacity rows) | yes (three tables agree) | knows the set, not the rule for a new unit | THIN | 09 |
| 18 | Independent LP checker algorithm (`06_partIII_d.md:801`, DESIGN) | §26.6 (§61.4 points to it) | §26.5, §26.6, §61.1, §61.4, refusal 211 row (§60.9) | yes (weak duality; struck repair loop with its reason; DER counterexample) | yes ("raise y until Aᵀy ≥ c") | yes (211 subcases registered) | yes | JUSTIFIED | — |
| 19 | Seven-stage lifecycle with skips (`09_partVI.md:687`, DESIGN) | §43 | §43 intro, §43.1, §43.2, §43.3, §43.4, §35 `DecisionCardLite` | partial: the units are stated; none for "simulate may be skipped only when the card says why" (B4 §6.9(d) has no such rule) | n/a | no mechanism: no card field, guard or refusal records the reason | cannot tell when skipping is legal | THIN | 07 |
| 20 | One registry generates every surface (`09_partVI.md:51`, DESIGN) | §41.2 | §41 crate and phase tables, §41.2, §41.11, G-SG-05, BD-101 | yes (§41.2: five reasons with mining FACTs) | yes (mining's 4-field, hand-formatted surface) | nit: INV-SG-1 row says M1 vs "holds from M0" | yes | JUSTIFIED | 14 |

Totals: JUSTIFIED 8 (rows 7, 9, 12, 14, 15, 16, 18, 20) · THIN 4 (rows 1, 11, 17, 19) · MISSING 1 (row 4) ·
INCONSISTENT 7 (rows 2, 3, 5, 6, 8, 10, 13).

| Stratum | JUSTIFIED | THIN | MISSING | INCONSISTENT |
|---|---|---|---|---|
| ADR (5) | 0 | 1 | 1 | 3 |
| FE (5) | 2 | 0 | 0 | 3 |
| DESIGN (10) | 6 | 3 | 0 | 1 |

What a fresh agent gets. For the DESIGN lines, the home almost always holds the reason, and five of the six justified
lines include a worked case or counterexample. For FE amendments the reason is usually present, but citing sites in
other parts drift; that drift accounts for 3 of the 7 inconsistencies. For ADRs the reason has nowhere to live.
R4-cc_J-02 gives it one, and it is the proposal with the most leverage in this file.

---

## The draw (reproducible)

**Populations.**
- ADR-001..ADR-028: R1 ADR-001..017 and the spine's ADR-018..028 (spine §6), 28 in all.
- FE-01..FE-33: spine §9, 33 in all.
- DESIGN: every line of `planning/plan_parts/01–15_*.md` matching the label regex in the script, 764 in all. The
  matched forms are a bold label opening a claim or cell (`**DESIGN**`, `**DESIGN.**`, `**DESIGN (…)**`), a bare
  label cell (`| DESIGN |`, used in §13–§15), and `(DESIGN…)` inside a bold run-in heading. Plain-prose mentions and
  table headers are not labels.
- The DESIGN population includes the few labelled lines inside DRAFTER NOTES blocks, which `assemble.py` strips. None
  of the 10 drawn lines falls inside one: every drawn line number is below its file's DRAFTER NOTES start.

**Quota.** At least 5 per stratum, which uses 15 draws. The remaining 5 are allocated by largest remainder on stratum
size. With sizes 28, 33 and 764, every one goes to DESIGN, giving ADR 5, FE 5 and DESIGN 10.

**Order.** A single `random.Random(20261129)` stream draws `sample(ADR, 5)`, then `sample(FE, 5)`, then
`sample(DESIGN, 10)`, from lists in id order and file:line order.

**Part-file hashes at draw time** (sha256, first 16 hex digits): 01 `9bbd8747a8eaa611`, 02 `2a28ee6557fcf3bf`, 03
`36b5bbfe7e6faba3`, 04 `d90537e609e9b840`, 05 `b1719d97fc6156c4`, 06 `8f2e933ef7aabff2`, 07 `2d9c9313ff2287f1`, 08
`12a58c4656d8816f`, 09 `bdb92356f9936fe7`, 10 `383c9d5a440ea496`, 11 `a87595f5d1c58e22`, 12 `fdc1de0e32d329eb`, 13
`674a1d71653bc953`, 14 `0f60c2eb8b67c691`, 15 `3b997b83f0433836`. DESIGN-population digest: `8518fdd4f36435b3`. A later
edit to the part files changes line numbers and the DESIGN population. To reproduce the draw, run the script on files
with these hashes.

**Script** (run as `python3 -I draw_cc_j.py planning/plan_parts`):

```python
#!/usr/bin/env python3
"""R4 cc_J justification-check draw. Reproduce: python3 -I draw_cc_j.py <planning/plan_parts dir>"""
import glob, hashlib, os, random, re, sys

PARTS = sys.argv[1]
SEED = 20261129
# Label forms (spine section 1 "Labels"): a bold label opening a claim or cell (**DESIGN**, **DESIGN.**,
# **DESIGN (...)**), a bare label cell (| DESIGN |), or DESIGN inside a bold run-in heading
# (**Rules (DESIGN).**). Mentions of the word in plain prose or table headers are not labels.
LABEL = re.compile(r"\*\*DESIGN|\|\s*DESIGN\s*\||\*\*[^*\n]*\(DESIGN[^*\n]*\*\*")

adrs = [f"ADR-{i:03d}" for i in range(1, 29)]      # spine section 6: R1 ADR-001..017 + lead ADR-018..028
fes = [f"FE-{i:02d}" for i in range(1, 34)]        # spine section 9: FE-01..FE-33
design = []
for path in sorted(glob.glob(os.path.join(PARTS, "[01][0-9]_*.md"))):
    name = os.path.basename(path)
    if not ("01" <= name[:2] <= "15"):
        continue
    with open(path, encoding="utf-8") as fh:
        for n, line in enumerate(fh, 1):
            if LABEL.search(line):
                design.append(f"{name}:{n}")

# Stratified quota: at least 5 per stratum; the remaining 5 of 20 go by largest remainder on stratum size.
sizes = {"ADR": len(adrs), "FE": len(fes), "DESIGN": len(design)}
extra = 20 - 15
total = sum(sizes.values())
shares = {k: extra * v / total for k, v in sizes.items()}
quota = {k: 5 + int(s) for k, s in shares.items()}
left = 20 - sum(quota.values())
for k in sorted(shares, key=lambda k: shares[k] - int(shares[k]), reverse=True)[:left]:
    quota[k] += 1

rng = random.Random(SEED)
draw = {
    "ADR": sorted(rng.sample(adrs, quota["ADR"])),
    "FE": sorted(rng.sample(fes, quota["FE"])),
    "DESIGN": rng.sample(design, quota["DESIGN"]),
}
digest = hashlib.sha256("\n".join(design).encode()).hexdigest()[:16]
print("sizes", sizes, "quota", quota, "design-population sha256[:16]", digest)
for k in ("ADR", "FE", "DESIGN"):
    print(k, draw[k])
```

**Output.**

```text
sizes {'ADR': 28, 'FE': 33, 'DESIGN': 764} quota {'ADR': 5, 'FE': 5, 'DESIGN': 10} design-population sha256[:16] 8518fdd4f36435b3
ADR ['ADR-001', 'ADR-006', 'ADR-010', 'ADR-014', 'ADR-022']
FE ['FE-03', 'FE-11', 'FE-13', 'FE-20', 'FE-26']
DESIGN ['11_partVIII.md:355', '02_partII.md:560', '03_partIII_a.md:875', '08_partV.md:805', '05_partIII_c.md:22', '03_partIII_a.md:99', '06_partIII_d.md:85', '06_partIII_d.md:801', '09_partVI.md:687', '09_partVI.md:51']
```

The ten drawn DESIGN lines, at draw time:

| Line | Text (abridged at the first cell boundary) |
|---|---|
| `11_partVIII.md:355` | "- **DESIGN.** Correlations run as FORL kernels in `forl-assay` (characterisation) and `forl-stream` (blend-rule cards," |
| `02_partII.md:560` | "\| Phasing \| **DESIGN.** WK0 skeleton; M0 registrations without scoring (G-M0-FORECAST); M1 scoring in `forl-calib` \|" |
| `03_partIII_a.md:875` | "\| Contaminants \| TAN, salts, Cl, Ni/V, Na, Hg, As, Si carried in C0 accounts from M0; damage slots at M0; mechanism cards scored at M4 \| DESIGN \|" |
| `08_partV.md:805` | "\| Marks \| `V^π_ref` (value under the reference continuation); V* reserved for a witnessed optimum \| **DESIGN** \|" |
| `05_partIII_c.md:22` | "\| Blend physics \| Planner L0 linear indices and BONs; truth L1 RT-70 and index rules; L2 pairwise interaction \| **DESIGN** \|" |
| `03_partIII_a.md:99` | "**Kernel order for a reaction unit (DESIGN).**" |
| `06_partIII_d.md:85` | "\| L1 `Estimated` truth \| CDU/VDU, FCC, hydrotreaters (lumped sulfur), reformer, coker, SMR/PSA, sulfur chain; offsites and utilities: … \|" |
| `06_partIII_d.md:801` | "**Algorithm (DESIGN; B3 §5.1; DR-X2-8; one algorithm with §61.4).** For max cᵀx subject to equality balances Ax = b," |
| `09_partVI.md:687` | "\| Lifecycle \| Seven stages; the `ask` stage may be skipped (verbs directly) and the `simulate` stage may be skipped only when the card says why \|" |
| `09_partVI.md:51` | "\| Registry \| One full-field `registries/verbs.toml` plus `registries/questions.toml`; every surface is generated from them \|" |

PASS REVIEW DONE reviews/R4_cc_J.md
