# FrankenOilRefining — Audited Multi-Mode Analysis

**Primary question:** What should the design of FrankenOilRefining (FORL) be? That covers architecture, epistemic
core, simulation spine, gym, agent surface, suite consumption, data lanes, wedge and sequencing. The answer must let
someone write `COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md` that a fresh implementing agent can execute.

**Scope:** U.S. and Canadian refining assets and refining companies end to end, including the gym and the public-data
lane. Exclusions are provisional and OPEN to the owner: upstream production, carrier-side pipeline and rail
operations, petrochemical molecule design and finished-lubricant formulation, and real-time equipment control
(MOR_CASE §0).

**Decision horizon:** The plan is written now. The build horizon is about 24–36 months by sibling analogy (E027),
which is itself OPEN.

**Evidence cutoff:** 2026-11-27. The evidence is MOR_CASE E001–E219 (with in-place corrections and audit notes) and
sibling repositories read at the commits cited in the evidence rows. The mining plan was re-read at `dcc7b3c2` for
conflict D001.

**Run ID:** `20261127-forl-arch`. **Canonical ledger:** `MOR_CLAIMS.jsonl` holds 137 claims: 68 VERIFIED,
61 PARTIALLY_SUPPORTED, 5 HYPOTHESIS, 3 NON_MATERIAL and 0 REJECTED, each audited by one of four fresh auditors.

Statuses are abbreviated **VER** (VERIFIED), **PART** (PARTIALLY_SUPPORTED, so the corrected, narrower statement
is what is reported), **HYP** (HYPOTHESIS) and **NM** (NON_MATERIAL). Every claim cited here is stated in its
audited (corrected) form, condensed. The `statement` field in the ledger is authoritative.

## Summary on one screen

| Question | Audited answer | Claims | Confidence |
|---|---|---|---|
| What is FORL's distinctive core? | A typed-evidence claim kernel plus a closed-loop, sealed, multi-clock refinery gym. A bounded search found no public or licensable system that combines refinery physics, an agent environment with sealed scoring, and typed evidence. | C119–C122, C135 | Moderate |
| What can be reused from siblings? | Patterns, yes. Gym code, no: no sibling implements an agent environment, so every gym contract is a new durable format. | C011, C029–C059 | High |
| What does "bottom-up" mean in practice? | Calibrate-down. L3 first-principles models run offline as sealed truth generators, and fast L0/L1 models run in the loop. In-loop fidelity should go to constraints, shadow prices and degradation state before molecular kinetics. | C054, C061, C019 | Moderate |
| How is FrankenSim used? | Consume fs-thermochem early: its closure has no asupersync. The refining unit stack is FORL-owned. Packs need a format-conformance gate and a `forl-` prefix. | C053, C018, C020, C007 | High |
| Solvers | Build a warm-started bounded dual simplex and a deterministic B&B in any case. Mining's PDLP does not transfer: its x is primal-infeasible and it has no warm start. Clarabel admission is an owner policy call. | C008, C021, C041 | High |
| Accounting | franken_accounting (FA) is the book of record through a subprocess, never in the inner loop. FORL keeps a shadow ledger, FA replays sampled episodes, and inventory and RIN subledgers are FORL-side. | C015, C057, C039 | High |
| Gym structure | A sequential state core for hour-to-month clocks, with decision cards for sparse multiyear choices. Closed-loop seals live in an out-of-process evaluation service. Agents act through optimizers. | C012, C044, C128 | High / Moderate |
| Scoring | Score plant-truth outcomes on CRN-paired counterfactuals. Breaches of safe limits are verdicts, not prices. Add a terminal asset-condition mark and random horizons. Label every score `lane=synthetic`. | C016, C017, C066, C075, C082, C095 | Moderate |
| Statistical power | The gym must resolve about $0.1–0.3/bbl. Blending needs about 1 refinery-year; reliability needs 25–51 refinery-years per arm. Multi-rate fidelity is cheaper, but an hourly L2 loop is not ruled out. | C072, C131 | Moderate (σ assumed) |
| Where is the value? | Order of 10⁷–10⁸ $/yr at a 200 kb/d site. No decision clock holds a majority. The top tier cannot be ordered. The headline $35–140M figure does not reproduce. | C064 (HYP), C065, C073 | Low |
| Authority | A durable delegability registry per decision class and jurisdiction, with role-bound tokens and every class shipped at L1. Signature acts stay human, and safety layers have no agent path. | C084–C090, C110, C111 | Moderate–High |
| Legal exposure of the gym | None found for synthetic worlds. Exposure starts at real effects, pooled private data, one policy shared across competitors, and publishing inferences about named sites. | C109, C081, C091 | Moderate |
| Wedge | Not settled. Re-run the GB-38 analysis over five refining candidates. Touchstone is a candidate, not a given. | C036, C027, C037, C026 | Moderate |
| Owner rulings needed first | U02, U13, U10, U11, the loss ordering, the §0 premises and the dependency policy | C013, C023, C024, C008, C089 | — |
| Genuine conflicts | One: the evidence class of incumbent outputs. A source read resolved it in favour of C031. | D001 | High |

## Bottom Line

**What appears true.** FORL has an unoccupied design target. A bounded search found no public or licensable system
that provides all three of P1 (a bottom-up multi-unit refinery simulator), P2 (an agent environment with sealed
scoring across operational, commercial and capital decisions) and P3 (typed evidence and uncertainty) (C119–C122). No
sibling has gym code (C011).

Mining supplies transferable patterns: the claim envelope, evidence classes, reconciliation math, the integrity
countermeasures and the authority mechanism (C031, C035, C046, C059). Refining breaks them in specific places:
- The problem is sequential (C012).
- Seals must be closed-loop and enforced out of process (C044).
- Duals are non-unique (C040).
- Additivity needs blend rules and a shrinkage-aware basis (C033, C034).
- Compliance instruments need lot ledgers (C039).

The substrate supplies thermochemistry (C018, C053). It supplies none of the following, which are FORL work (C015,
C019, C021, C041): petroleum characterisation, columns, reactors, blending, sparse warm-started LP/QP, a gym, or an
accounting engine fast enough for accelerated years.

**Which values govern.** Owner intent:
- a bottom-up simulation and gym for long-term productive, profitable use of refining assets (E001);
- the optimal agent-legible system for managing refining companies "end to end autonomously" (E002);
- built on asupersync and the franken suite, leveraging and expanding FrankenSim and matdb (E003);
- mining as the worked example (E004);
- U.S./Canadian public data (E007);
- acquisition, value and design use cases (E008);
- specialty refiners (E009);
- a reproducible, hindsight-free database (E010);
- AI measured against LP/APC/DCS/LIMS, with independent process-safety controls (E011).

Several premises are **not** owner-attributed: the loss ordering (C024), "no private data", "without forking", and the
exclusion of all real-time control. Only that exclusion's safety-layer part rests on the owner (E011) (C023). The law
permits agent execution for most commercial decisions, while signature acts stay with named human roles (C084,
C088–C090, C110).

**What to do.** Write the plan around the audited core, and do not pre-commit to a wedge:
- The claim kernel, with refining adaptations.
- The closed-loop, sealed, multi-clock gym, with calibrate-down fidelity and the audited scoring contract.
- FA as subprocess book of record, plus FORL shadow ledger and subledgers.
- A delegability registry that ships every class at L1, with no real-effect path until U02.
- A public-data lane with entity resolution, vintages and licence and competitor taint.

Before durable formats freeze, put one packet of owner rulings to the owner (U02, U13, U10, U11, loss ranking, §0
premises, dependency admission), then re-run the GB-38 wedge comparison over the refining candidates (C036).

**What could reverse this.**
1. U02 is ruled "real autonomy now". The real effect plane, OT security and liability then become first-milestone
   architecture (C025).
2. A public or licensable system appears that provides P1, P2 and P3 together. The watch list is Honeywell Forge Plant
   Cognition, AspenTech AVA, and an academic merger of a planning benchmark with OperAItor-style scoring (C114, C119).
3. Pilot-site data appears (U01), which changes the wedge values (C027, C036).
4. U13 is ruled RL-first, which changes the throughput target and the FA certification policy (C013, C015).

### Recommended posture

**Action class: ROBUST.** Each element is an audited claim with a cheap reversal. Together they hold across the
plausible answers to U02, U10, U11 and U13, because the registry, effect-type split and lane labels make those rulings
data or configuration rather than format rewrites (C025, C045, C090). The bundle connects audited claims. It is not a
new claim.

### Confidence basis

**Moderate overall.**
- *High* for substrate facts. These come from direct repository reads that auditors re-read in code: crate census,
  FA unit table and clock path, FrankenSim identity grammar, solver inventory, asupersync lockfiles, and the mining
  seal API.
- *High* for primary legal text: eCFR/LII text fetched for 29 CFR 1910.119, 40 CFR 68/70/80/1090, 17 CFR 240/180/150
  and 8 CCR 5189.1.
- *Moderate* for the gym design consequences. These are deductive and analogical. No FORL code exists, so nothing
  was executed.
- *Low* for value sizing. Inputs are mostly consultant, benchmarker and vendor figures, and σ values are assumed.

Most material claims rest on one method group (research-report reads, mining-plan reads or primary legal text). Where
an auditor re-read the primary artifact, recomputed the arithmetic or fetched the source, the confidence above
reflects that independent route. Agent count plays no part in it.

## Decision Contract

- **Decision owner / authority.** The project owner sets intent (E001–E012) and rules on OPEN items (MOR_CASE §0).
- **Success criterion.** A self-contained, dependency-aware, justified plan that is consistent with the sibling plans,
  honest about what exists, and decomposable into beads.
- **Most costly errors (stated in §0, ordering not owner-attributed, C024).**
  1. False certainty and wrong architecture locked in early.
  2. A gym that rewards unsafe or uneconomic behaviour, including simulator-artefact exploitation.
  3. Plans that claim suite capabilities that do not exist.
  4. Unbounded scope with no wedge.
  5. Missed upside from under-ambition.

  E011 (owner) partly supports a caution-first ordering. E002 pulls the other way (C024).
- **Attributed values / obligations.**
  - Owner: E001–E012.
  - Law, for real-lane acts only: OSHA PSM, EPA RMP/Title V/RFS/NSPS/MACT, SEC/NI 52-109, CFTC/FTC conduct rules,
    California 8 CCR 5189.1 and Canadian federal layers (C084–C104).
  - Machine rules: E013.
- **Project identity / non-negotiables.** Pure Rust; asupersync; franken suite; FrankenSim and matdb consumed and
  extended (E003); FA as book of record (E037, E042).
- **Deployment / use context.** No FORL code exists. No pilot-site data is assumed at the start; this is INF, and
  U01 is open.
- **Reversible choices.** Plan text is cheap to change. Crate names, durable formats, matdb pack ids, ledger formats,
  token formats and the gym scoring contract become expensive once implemented (§0 Changeability). The data-lane
  schema belongs on that list too (C005).

## Verified Material Findings and Decision Inputs

The load-bearing claims get compact blocks, each in its audited wording, condensed. The supporting claims follow in
one table.

### F1 — C023 / C024: Several §0 premises and the loss ordering are not owner-attributed
**Status:** VER (both) · value · **Relevance:** High · **Evidence:** E001–E003, E011, E025, E031, E070, E114, E125
**What is and is not owner-attributed (C023).** §0's exclusions are "provisional, OPEN to owner". The premise
"No private refinery data at start" is an inference from E070 and E114. "Without forking" is a sibling norm (E125),
not an owner statement. E011 (the owner, via DRP §23) attributes only the safety-layer part of the real-time-control
exclusion to the owner.

**The loss ordering (C024).** It is untagged and matches mining's template, so it is a lead-operator construct. It is
in soft tension with E002, while E011 partly supports caution.

**Action implication:** In the plan, cite E011 for independent safety layers. Mark the other premises OPEN, and ask
the owner to rank the losses.

### F2 — C089 / C110: Commercial autonomy is legally available; how far to go is the owner's call
**Status:** PART (both) · value · **Relevance:** High
**What the law permits (C089).** For most Band C decisions, rule text permits delegability L2 or L3, so "end to end
autonomously" (E002) is legally achievable there. Mining's uniform never-actuate posture is stricter than the law.

There are two exceptions. Sworn verification steps embedded in commercial processes, such as Enbridge nomination
affidavits, stay Band B. Retained human authority does not cure antitrust exposure from shared pricing algorithms
(Cornish-Adebiyi, 3d Cir. 2026).

**Four things to keep apart (C110).**
1. Legal fact: Band B acts belong to named human roles.
2. Prudential judgment: safety independence is right regardless of law.
3. Owner value: how far up the ladder to go (U02). E011 already settles Band A.
4. Product preference: single-company or multi-tenant.

### F3 — C119 (+C120–C122): No public or licensable system provides P1 ∧ P2 ∧ P3
**Status:** VER · observation · **Relevance:** Critical · **Evidence:** E155, E201–E208, E211–E212
**Statement:** As of 2026-11-27, Q-001's "already answered" falsifier is not triggered. No row in P04's coverage
matrix has Y in more than one column, and the only P3-type Y is inside the franken suite. The nearest system is
Honeywell Forge Plant Cognition (launched 2026-10-27, first at Dangote). It offers agents and an Omniverse twin "for
simulation-based training and planning", with benefits estimated "based on preliminary data" and no public scoring
contract.

The supporting claims:
- P1 is covered only by licensed portfolios (C120).
- No refinery-scale sealed agent environment is public. The nearest are single-process, such as OperAItor
  (2611.05179: a 113-variable DAE with 11 SIFs and 20 fault scenarios), or physics-free, such as EnterpriseArena
  (C121).
- Incumbent outputs carry point estimates with no typed uncertainty (C122).

**Limit:** This is absence after a bounded search, not proof of non-existence.

**Action implication:** Claim novelty only for sealed, typed-evidence, cross-clock scoring for agents (C114), and keep
a watch list as a reversal trigger.

### F4 — C011: No agent environment exists anywhere in the suite
**Status:** VER · observation · **Relevance:** Critical · **Evidence:** E028, E058, E122, E126, E127, E133
**What exists.** No crate in mining, robotics or chemistry implements observation, action, transition, reward and
episode ranking. What exists instead:
- Mining has a sealed-truth harness: `SealedTruth`/`SealKey` with compile_fail doctests, and `ScoringHarness`.
- Robotics' referee is a dynamics airlock.
- Chemistry has no crates, and its plan KILLs VecEnv stepping.

**Consequence.** Every FORL gym contract is a new durable format. Only the patterns can be reused: compile-fail seal
discipline and keyed Philox streams.

### F5 — C012: Refining operations are sequential; chemistry's bandit argument does not transfer
**Status:** VER · deductive · **Relevance:** High
**Statement:** A problem reduces to a contextual bandit only if actions do not influence future states. Refining
actions change tank inventories and qualities, linefill, catalyst activity, fouling, contracts and cash. Exogenous
carried state such as prices does not by itself make a problem sequential.

A sequential state-transition core is therefore warranted for the hour-to-month clocks, with sparse multiyear
decisions scored as decision cards. A documented divergence from chemistry meets sibling consistency. The claim does
not settle whether the scored atom is a step or an episode.

### F6 — C044: Sealed worlds must be closed-loop and enforced out of process
**Status:** PART · deductive · **Relevance:** Critical · **Evidence:** E028, E058, E092, E126, E136, E137
**What transfers.** Mining's seal transfers as a type pattern: private payload, a key that cannot be constructed
outside the crate, compile_fail doctests, and identifiability probes that must refuse.

**Where it breaks for a gym.**
1. Mining worlds are open-loop. A gym must seal evolving latent state and its observation channel. CRN-paired
   comparison is strongly preferred, though not logically required.
2. `ScoringHarness::new(seed_root, harness_tag)` and `SealedTruth::seed_root()` are public, and tags are public gate
   names. Any caller holding a sealed world can therefore re-derive the key.

**Action implication:** Hold evaluation worlds, seeds and tags in an out-of-process evaluation service. Keep runtime
traces out of seal and episode identity, because traces are unstable across asupersync versions (C005). The sealed
state is a hidden plant-state ledger with transition models, delayed observation operators and projection receipts
(C048, VER).

### F7 — C016 / C017: Two Goodhart classes; slow degradation is a power problem for short episodes
**Status:** PART (both) · causal / deductive · **Relevance:** Critical (loss item 2)
**Two ways to gain score (C016).**
- (a) Intertemporal and externality Goodhart: deferring maintenance, running past limits, violating permits, or
  draining inventory.
- (b) Exploiting simulator artefacts: conservation leaks, extrapolation beyond validity boxes, and unit bugs.

The planner/plant seam is an artefact path only if the scorer reads planner-model quantities or the truth is
unphysical. An agent that learns the seeded mismatch is doing the intended task. Class (b) needs closure assertions,
refusal on extrapolation, and scoring on plant-truth outcomes.

**Slow degradation (C017).** Its consequences mature over 2–5 years (hydrotreater catalyst) or 4–6 years (FCC/CDU
turnarounds), or arrive as rare failures, so default episodes of days to months under-penalise them. There are three
remedies: long-horizon L0/L1 episodes, importance-sampled stress sets, or a terminal condition valuation. The terminal
valuation is itself a Goodhart target. Permit breaches can be verdicts inside an episode, and a terminal inventory
mark catches depletion.

**Related claims.** Deferral is one of several co-equal classes, not the central one (C050, PART). Gym Goodhart
reaches reality through human adoption even without autonomy (C006, PART).

### F8 — C066: Variance pools are huge, carry little edge, and must not be scored as skill
**Status:** PART · causal · **Relevance:** High · **Evidence:** E073, E074, E092, E157, E158, E166–E168
**Statement:** Inventory and price-lag exposure (±$40–80M/yr at R200), gross RIN exposure, SRE outcomes and M&A dwarf
the operating pools. They carry little expected decision edge or are policy-set. With RIN pass-through near one, net
RIN variance arises from timing and position.

A raw-P&L scorer rewards exposure in two ways: through leaderboard selection on variance, and through any
predictability in the simulated price process. Adding variance pools to mean pools is a category error.

**Action implication:** Score operating skill on CRN-paired, price-path-matched counterfactuals. Report variance and
regime pools separately. Test the generator for exploitable predictability.

The generator must also be cointegrated, using VECM/OU cracks, since independent per-product paths are a defect
(C043, VER). The two requirements are compatible; see N2.

### F9 — C072 / C131 / C073: What the gym must resolve, and at what compute
**Status:** C072 PART, C131 PART, C073 VER · deductive · **Relevance:** High · **Evidence:** E174, E219, E076
**Resolution target (C131).** Vendor-claimed site AI gains cluster at $0.25–0.50/bbl, so ranking agents needs about
$0.1–0.3/bbl resolution. The paired-difference standard error must satisfy SE ≤ δ/2.8 (α 0.05, power 0.8).

**What that costs (C072, assumed σ).**
- Blending (δ = $0.10/bbl) needs about 0.7–1.7 refinery-years.
- Reliability needs about 25–51 refinery-years per arm, with episodes of at least 6–10 years.
- The turnaround/capital figure is not reproducible.
- Pricing one policy pair per machine-day at 10³ refinery-years implies about 86 s per refinery-year. That is about
  9.9 ms per hourly step single-threaded, or about 630 ms per step per core on 64 cores.

Multi-rate fidelity is cheaper, but an always-hourly L2 loop is not shown to be unreachable.

**Where the value sits by clock (C073).** At P02 midpoints, about 25% is hourly–daily, 40% monthly and 35%
multi-year. A single-clock gym therefore misses 60–75%, and any single-clock-first choice is a wedge.

### F10 — C054 / C061: Calibrate-down reconciles "bottom-up" with where decision value lies
**Status:** C054 VER, C061 PART · deductive · **Relevance:** High · **Evidence:** E082, E086, E135, E137, E173
**First-principles models as truth generators (C054).** Mining's rejection of first-principles models inverts in a
no-data gym. L3 models become sealed truth generators and surrogate-fitting sources, with no identifiability from
plant data needed. Scale still keeps L3 offline (10 ms–s per call). The cost moves to generator realism (U09).
Mining's four never-conflated claims (parity, known answers, reconciliation, performance) should apply to the
generator.

**Where in-sim value lies (C061).** In-sim decision value depends mainly on constraint, shadow-price and
degradation-state fidelity, more than on molecular kinetics. It also arises with a perfect planner model, from price
timing, assay variability, lab delay and tank heels. Reliability pools need multi-year hazard memory, and S30 value
needs a customer-state model.

### F11 — C018 / C019 / C053 / C020: What FrankenSim supplies and how to consume it
**Status:** C018 VER, C019 PART, C053 VER, C020 VER · **Relevance:** High · **Evidence:** E033, E043–E050, E118, E119
**What FrankenSim supplies (C018).** fs-thermochem provides PR76 (≤64 components) with a PT flash, stability, Gibbs
equilibrium (≤128 species), NRTL/UNIQUAC and IAPWS water. Absent: petroleum characterisation, pseudo-components,
columns, refinery reactors, blending, fouling or corrosion models, and LP. The PH flash is in fs-material: 652 lines,
asupersync-coupled, and count-ratcheted, which restricts new work but is not a freeze.

**What FORL builds (C019).** The refining unit stack is FORL-owned. Heat balances can close by three routes: an
out-of-workspace fs-material worker, a FORL PH flash (R1's 300-line estimate is low by about 2×), or FORL-owned
fraction correlations. None of this blocks an L0/L1 gym.

**How to depend on it (C053).** fs-thermochem's closure is seven FrankenSim crates with no asupersync, so it can be
pinned early, with lifting as the fallback. matdb extension needs a format-conformance gate, because mining's emitter
writes JSON with SHA-256, not TSV with BLAKE3.

**Identity grammar (C020).** Ids are at most 128 bytes, start with an ASCII alphanumeric, and use only `_ + - . ( ) [
]` beyond alphanumerics. Pack ids are unique per store, with no namespaces. Use a `forl-` pack prefix now (C007,
PART).

### F12 — C010 / C021 / C041 / C008: The runtime pin and the solver work FORL owns
**Status:** C010 PART, C021 PART, C041 PART, C008 VER · **Relevance:** High (U04, U06)
**The runtime pin (C010).** One Cx type per build means no single pin links both fastmcp 0.14.0 (=0.6.2) and fsqlite
HEAD (0.7.0) in process. FA (=0.5.0) is a subprocess either way, and ftui 0.11 links under either pin.
- 0.6.2 gives in-process fastmcp, released fsqlite 0.5.1, frankensearch and mining's precedent.
- 0.7.0 gives the E052 fixes and sibling alignment (chemistry is on 0.7.0), but MCP runs out of process.

**What the suite has (C021).** No sparse or warm-startable QP exists in the suite. Other limits:
- `linprog` is dense and has no presolve.
- `milp` defaults to 2,048 nodes and has no cuts.
- Small dense SQP exists (fsci-opt SLSQP and trust-constr; fs-ascent), which suits small blend problems only.

**Why mining's PDLP does not transfer (C041).** It *passed* its kill test at ε = 1e-6. The real reasons it does not
fit refining are a primal-infeasible x (row violations up to 1.7e4), no presolve, and no basis or warm start.

**What admission decides (C008).** Admission policy is unset. Clarabel (Apache-2.0) and faer (MIT) would pass a
mining-style allowlist and remove the conic/QP IPM build. A warm-started bounded dual simplex and a deterministic B&B
are FORL builds either way.

### F13 — C015 / C057: franken_accounting is the book of record, never the inner loop
**Status:** VER (both) · deductive · **Relevance:** Critical · **Evidence:** E036–E042, E093, E094, E116, E117, E132
**Why FA cannot sit in the loop (C015).**
- A cold post costs O(book) (fa-rcw1 IN_PROGRESS).
- On the mandated `fad` path, timed effects fire only on a corroborated wall-clock tick, so accelerated dates never
  fire them.
- There is no barrel unit.

So high-throughput lanes need a FORL-side deterministic shadow ledger with FA-compatible semantics, plus FA replay
certification of sampled episodes. A low-throughput lane can certify every graded episode only within the projected
≈10–100 company-years per machine-day (R3, not benchmarked). That requires explicit reversals, explicit depreciation
and fresh small books.

**What stays outside FA (C057).** Under mining's Bullion pattern, FA is the only book of record via pinned subprocess.
Operational detail enters as summaries plus Workpapers, and each metric is one function over certified inputs. FA
lacks LIFO pools, dollar-value LIFO, LCM/NRV, intermediation and RIN accruals, so these become a FORL inventory
subledger, not FA features. FA's unit table is sealed per book (C002), so a barrel row is an upstream ask, needed only
if FA books quantities.

### F14 — C014: What can and cannot be validated without private data
**Status:** PART · deductive · **Relevance:** High (U01, U09) · **Evidence:** E070, E103, E105–E114
**What cannot be validated.** Unit-level plant truth must be synthetic, and unit-level yield and margin realism cannot
be validated at the start.

**What can, coarsely.** Site-level realism can be checked only at a few sites:
- Par Pacific publishes, for each of its four refineries, throughput, a yield slate, margin per bbl and cost per bbl.
- GHGRP subpart MM is a per-site throughput proxy through RY2023.

**What public data validates otherwise.** Configuration (EIA-820, 2011 ICR), event frequency and duration (TCEQ, NRC,
satellite), CHP fuel, aggregates and hindcasts. LP state, shadow prices, tanks, contracts and unit yields stay
non-public. 52 of the 242 R5 rows rest on search snippets or memory (C003).

### F15 — C084 / C085 / C086: Signatures belong to named human roles; MOC is a legal floor in California
**Status:** C084 VER, C085 VER, C086 PART · **Relevance:** Critical · **Evidence:** E176–E183, E194
**Who must sign (C084).**
- SEC officers sign personally, with no power of attorney (13a-14).
- NI 52-109: the CEO and CFO certify personally.
- Title V: the responsible official certifies "after reasonable inquiry".
- RFS: the owner or a responsible corporate officer.
- RMP: a qualified person.
- California MOOC: the refinery manager or a designee.
- Enbridge affidavits: an officer or designee.

**What tokens must encode (C085).** Tokens are role-bound. They carry verifiable designee chains where a rule permits
a designee, and no delegation pattern exists where a rule bars one.

**MOC (C086).** Federal PSM names no MOC approver, so human approval there is policy. California 5189.1(n)(4)–(5)
requires qualified personnel and employee participation for all MOCs. That makes human performance of an MOC a legal
floor in California. The L1 ceiling stays everywhere.

### F16 — C109 / C081: The gym creates no legal exposure found; dissemination and pooling do
**Status:** C109 PART, C081 VER · **Relevance:** High · **Evidence:** E089, E107, E108, E176–E187
**Statement:** Synthetic worlds, and internal calibration use of public data, create no material exposure found apart
from licensing (U12). Exposure starts at four points:
- (a) the real-company effect boundary;
- (b) private pilot data from two or more competitors entering shared artifacts;
- (c) deploying gym-trained policies, especially one policy across several competitors (hub-and-spoke);
- (d) publishing inferred facts about named refineries, which can implicate 17 CFR 180.1(a)(4) and
  information-exchange antitrust.

Unilateral use of public data triggers nothing found (C081). Algorithmic pricing learns supracompetitive prices
without communicating (C092, VER: Calvano 2020; Fish et al.). Assad et al. show an association, not a mechanism.

### Other audited decision inputs

| Theme | Claim (status) | Decision-relevant content (audited, condensed) |
|---|---|---|
| Prior art | C113 (VER) | Emerson completed the AspenTech acquisition (2025-03-12). AspenTech AVA is an LLM agent over PIMS. Cross-clock scheduling was still shipping in 2026-07. |
| Prior art | C123 (VER), C136 (VER) | 17-program sample: 0 independently verified outcomes. Site-wide twin announcements can lack outcomes years later. |
| Prior art | C124 (PART) | Documented refinery AI control is unit-scoped and layered on APC/DCS (Imubit) or advisory (Port Arthur). FKDPP is not refinery evidence. |
| Prior art | C135 (PART), C112 (VER) | EnterpriseArena: "only 15.4% of trials survive" 132 months, a measurement gap. Q-gym and Q-real need separate reference classes (n = 0, so no base rate). |
| Prior art | C130 (VER) | Vendor AI value claims are unaudited (Imubit $0.30–0.50/bbl in 2024; Honeywell ">29 c/bbl" preliminary; BCG $0.1–0.5/bbl). $0.30/bbl at 200 kb/d ≈ $21.9M/yr. |
| Gym | C128 (VER) | Act through optimizers. RL pricing of intermediates came within 6.81% of perfect-information MP; direct RL reached 4,438 vs 25,149. |
| Gym | C045 (PART), C056 (VER) | One verb registry, with gym semantics by delegability class. The gym ships its own planner, scheduler, surrogates and reference policies; the real lane never replaces LP/APC/DCS/LIMS (entry class: D001). |
| Scoring | C070 (VER) | Netbacks carry RVO. Omitting the RFS export exclusion over-scores domestic sale by about $5.9–16.1/bbl of obligated product. |
| Scoring | C040 (VER), C042 (PART), C047 (PART) | Marginal values by paired re-solves (duals are non-unique). Three-gap PlanCertificate with pooling bounds, and `opt_gap=None` when unbounded. One residual, one adaptive corrector. |
| Envelope | C031 (PART), C032 (VER) | Mining Part II transfers as semantics, but at least five elements are mining-specific. fmine-claim code is weaker than the plan (no mix rule, one UU form): do not lift it. |
| Envelope | C033 (PART), C034 (VER), C035 (VER) | Additivity carries rule and basis; StdVolume needs a shrinkage card. Multi-axis basis type. Reconcile mass and elements with node-typed conserved sets. |
| Envelope | C051 (PART), C052 (PART), C137 (VER) | Licences are a flag product. Entity resolution produces Derived claims anchored on EPA FRS. Announcements enter as `Assertion`. |
| Envelope | C058 (VER), C059 (VER) | No product release without a CoA per spec layer. Mining M0 integrity countermeasures transfer unchanged (refuse on a silent default assay). |
| Authority | C088 (PART), C097 (VER) | Band C is bounded by conduct rules, not human mandates. RFS: 20% prior-year cap, two-year validity, narrow 80.1473 defence. |
| Authority | C078 (VER), C099 (VER), C100 (PART) | Versioned jurisdiction packs with NSPS Ja and MACT CC timers. California MOOC triggers; promotion as MOC/MOOC; stop-work is never a negative score. |
| Authority | C101, C103, C104 (PART) | Agent transactions fall within ICFR scope. Canada: s. 217.1 duty and s. 22.1 liability; a named accountable human is prudent, not a textual floor. |
| Authority | C105–C108 (VER), C080 (PART) | HSR gun-jumping, so a pre-closing guard. FERC 1c excludes oil; nominations capped at verified capacity. Bounded nulls on AI statutes. |
| Value pools | C062 (VER), C063 (PART) | H-000 is not falsified, but attribution is BLOCKED. Blending is a calibration rung, not the main prize. |
| Value pools | C065, C067, C068, C069 (PART) | Tier A cannot be ordered. Reliability ≈ $20–50M/yr. Blending > $0.55/bbl (avg-vs-TQ). Turnaround non-execution gap ≈ 5 of 12 days. |
| Value pools | C074, C076, C077 (PART) | Capture cause unverified. Gross RIN ≈ $311–942M/yr with pass-through ≈ 1; R200 is SRE-ineligible. Energy pool below tier A but overlapping it. |
| Mapping | C029 (PART), C038 (VER), C049 (PART) | CapitalProgram omits compliance capex, intermediation and shareholder returns. The Hallmark pattern is law-neutral. TARP becomes an IOW automaton, with proof-test audits calibrated to failure rates. |
| Mapping | C055 (VER), C060 (PART), C028 (VER) | 20-section chapter template. Part III map is provisional only. The chemistry plan makes no refining-boundary commitment. |
| Substrate | C001, C009 (VER), C005 (PART), C006 (PART) | Mining facts at the cited commits. The durable list should add the data-lane schema. Harm via human adoption. |
| Non-material | C004, C022, C094 (NM) | Stainless count; historical §0 citations; market gym as a collusion instrument (open option only if U11). |

## Conditions and Pivotal Unknowns

| Claim / ID | Unknown or condition | Why pivotal | Current evidence | Cheapest resolving step | Decision under each branch |
|---|---|---|---|---|---|
| U02; C089, C110, C025, C046, C118 | Intended real autonomy level | Effect plane, OT security, liability, token format | Law permits L2/L3 for most Band C; Band B human; E011 fixes Band A | Owner ruling | Gym/advisory only: no real-effect type needed. Band C promotion: registry ceilings and role tokens. Real plant control now: first-milestone architecture |
| U13; C013 | Gym consumer: LLM agents, RL, or both | Throughput target, FA certification, step interface | FA certifies ≈10–100 company-years per machine-day; RL needs far more | Owner ruling or a stated throughput target per lane | LLM: decision-cadence steps; FA can certify graded episodes. RL: vectorised core, shadow ledger, sampled FA replay. Both: separate lanes |
| U10; C114, C056 | Coexist with or replace incumbents | Non-goals, wedge, trust path | Licensed portfolios cover P1; AVA already ships | Owner ruling | Coexist: neutral evaluation substrate, parity tests. Replace: different product, no audited support. A third option, an agent surface over incumbent tools, is unevaluated |
| U11; C093, C091 | Single refinery, company, or competitive market | State size; collusion risk | Pricing algorithms learn supracompetitive prices | Owner ruling | Market lane only with collusion probes and `deployable=false` |
| C024 | Owner ranking of the five losses | Wedge breadth, sequencing | Ordering inherited from mining, untagged | Owner ranks the losses | Under-ambition moved up: broader early scope becomes defensible |
| C023 | §0 premises (data, forking, control exclusion) | Pre-selects the wedge family; pre-answers part of U02 | Not owner-attributed | Owner confirms or reverses each premise | Each reversal reopens PQ-5 or PQ-4 |
| C008 | Admission of non-suite pure-Rust crates | Largest numerics item | Clarabel and faer pass a mining-style allowlist | Owner ruling or written dependency policy | Admit: no IPM build. Refuse: build a conic/QP IPM. Simplex and B&B are built either way |
| U04; C010 | asupersync 0.6.2 vs 0.7.0 | Process topology, MCP in-process or not | One Cx per build; FA always a subprocess | Lead or owner decision; check fastmcp's 0.7 plans | 0.6.2: in-process MCP. 0.7.0: suite alignment and fixes |
| U01; C027, C036, C014 | Pilot-site data, when and from whom | Wedge, calibration lane | No public unit-level operations data | Owner knowledge; then re-elicit V(S1) and V(S2) | Data: yield accounting and reconciliation gain V(S1). None: public and synthetic candidates |
| U09; C054, C014 | Generator realism without private data | Credibility of any leaderboard | Coarse site checks (Par Pacific, GHGRP MM), hindcasts | Pin a hindcast set and per-site checks before the first leaderboard | Fails: scores stay `lane=synthetic` research artifacts |
| U12; C117, C051 | Licences of assays, oracles and standards | Pack and oracle legality | NEMS needs licensed solvers; DWSIM is GPL-3.0; PC-Gym is MIT; the 2503.22057 repo has no licence | Licence audit per oracle (R016) | Restricted: internal-only flags; never in public packs |
| C062, C063 | Is the value gap mainly cross-clock coordination (H-000)? | Main scored target | Mechanism-level support; attribution BLOCKED | Plant backcast logs with root-cause tags (unavailable publicly) | Yes: score cross-clock coupling. No: single-system skills dominate |
| C007 | FrankenSim namespaced downstream packs | Where FORL packs live | No FrankenSim response found | Read FrankenSim's answer to UA-28, or ask its owner | Either way the `forl-` prefix holds |
| U03; C073 | Which clock first | Timestep, fidelity, compute | No clock holds a majority | Wedge choice (R015) | Any single-clock start is labelled a wedge |

## Recommended Actions and Experiments

The ordering follows each claim's own stated horizon: before formats freeze, from the first leaderboard, before the
first compliance output, before trading verbs. It is not a new milestone plan. Every R### is an audited
recommendation claim.

### Step 0 — Owner-ruling packet (connects C013, C023, C024, C008, C089, C110, C114)
Before any durable format freezes, put one packet of questions to the owner: U02, U13, U10, U11, the loss ranking, the
§0 premises and dependency admission. Each is settled by an owner ruling (see the table above).

Until the rulings arrive, plan under the robust defaults:
- no real-effect path;
- every class at L1;
- `lane=synthetic` on every score;
- non-goals labelled provisional.

### R001 — Label every published score `lane=synthetic`; never market gym rank as plant performance
**Claim:** C082 (VER) · **Class:** DOMINANT · **Supports:** C044, C014
**Why:** Sealed truth measures state that real companies cannot measure, and success in simulation is not adoption.
L2RPN drew more than 300 participants and one super-human demonstration, but no live control-room use was found. This
guards loss item 1.
**Cost:** A field and a renderer rule.
**Reversal:** Only validated real-world outcome evidence.
**Acceptance test:** Every published score carries the label.

### R002 — Make deferral and limit-running unprofitable within an episode
**Claim:** C095 (VER) · **Class:** ROBUST · **Supports:** C016, C017, C050
**What to do:**
- (a) Breaches of documented safe limits get verdicts, never prices (29 CFR 1910.119(d)(2)(i)(D), (f)(1)(ii), (j)(5)).
- (b) Apply a terminal mark of hidden asset condition at replacement or expected-failure cost.
- (c) Use random horizons.

**Alternatives checked:** Random horizons alone fail, because deferral that pays before termination still pays.
**Reversal:** A seeded-hazard ablation shows no deferral without (b) and (c).
**Acceptance test:** Run that ablation per element, and audit the terminal mark itself as a Goodhart target (C017).

### R003 — Score decision value by paired counterfactual, not by capture rate or raw P&L
**Claim:** C075 (PART) · **Class:** ROBUST · **Supports:** C074, C066, C043, C044
**What to do:** The KPI is the paired counterfactual margin (same world, same seeds). Capture is reported as context
only, and variance and regime pools are reported separately (C066).
**Why:** Within a common world, a capture difference is a scaled decision effect. The objection is that capture is a
ratio, which can be moved through its denominator, and it is uninformative across worlds.
**Reversal:** A disclosed decomposition attributing most capture variance to controllable factors.

### R004 — Incentive countermeasures in scoring and approval
**Claim:** C083 (PART) · **Class:** ROBUST · **Supports:** C016, C050
**What to do:**
- Value terminal inventory and linefill at replacement cost plus a shortage penalty.
- Audit-sample the quality of leading indicators rather than counting them.
- Require preparer ≠ approver. An agent approver must come from a different model family, and a human approves above
  registered ceilings.
- Score risk forecasts with strictly proper rules and per-agent calibration.
- Do not let an agent's own forecast buy approval: decouple the two, or use decision-aware scoring.

**Uncertainty:** The incentive literature was recalled, not fetched.
**Acceptance test:** Seeded-lever ablations show each lever stops paying when its countermeasure is on.

### R005 — Score reporting tasks as divergence verdicts against the method-correct value
**Claim:** C096 (PART) · **Class:** ROBUST · **Supports:** C084
**What to do:** Reward never reads a reported value. The reference is the prescribed method applied to the reporter's
available observations, not the latent truth, and each task declares its reference.
**Acceptance test:** A misreporting policy under imperfect detection scores no better than a truthful one, and a
method-compliant report is never penalised for method error.

### R006 — Ship strong LP and heuristic reference policies with every scored task
**Claim:** C116 (PART) · **Class:** DOMINANT · **Supports:** C135, C056
**What to do:** Follow PC-Gym, OR-Gym and BOPTEST practice.
**Caution:** Do not plan around agents trailing the baselines. Agents that use the in-gym LP as a tool may match them
immediately.
**Acceptance test:** Every scored task ships with at least one reference policy.

### R007 — Build a few deep, versioned, frozen scenarios first; budget curation as its own work package
**Claim:** C134 (PART) · **Class:** ROBUST · **Supports:** C132, C133 (both weak)
**Why:** The case rests on scope and integrity (loss items 4 and 1; E031), not on the weakly evidenced point that
curation is slow. The north star is unchanged: breadth follows once integrity gates exist.
**Acceptance test:** Each scenario carries a version, a framework KPI set and a reference policy, and passes an
integrity check before leaderboard use.

### R008 — A durable delegability registry; every class ships at L1
**Claim:** C090 (PART) · **Class:** ROBUST · **Supports:** C084–C086, C088, C089, C099, C100
**What to do:** Each registry entry holds a class id, rule citations, jurisdiction, required role and designee chain,
floor, ceiling, evidence-pack type, refusal codes and gym treatment. `prepare_*` verbs resolve the class, and tokens
are role-bound (C085).
- Promotion from L1 to L2 is itself an L1 act, earned from a shadow-mode track record and calibration.
- Band B is never promotable.
- In California, a promotion can trigger MOC and MOOC obligations.

Corrections to the P03 table: split nominations from sworn affidavits, make the MOC floor jurisdiction-specific, and
record Title V's conditions for an authorized representative.

**Reversal:** If the owner bans real effects, the registry stays cheap.
**Acceptance test:** Every `prepare_*` verb resolves to exactly one class per jurisdiction.

### R009 — Define "autonomous" in the plan glossary
**Claim:** C111 (PART) · **Class:** CONDITIONAL (owner acceptance, U02) · **Supports:** C110, C084, C088, C090
**Definition:** "Agent-executed within a decision class's registered envelope, under a named accountable human."
- Band B acts are performed by the required human role, or by a lawful designee.
- Band A safety layers have no agent path.
- Retained human authority does not by itself cure shared-algorithm antitrust exposure.

### R010 — Schedule no real-world plant-operations autonomy milestones; define autonomy levels inside the gym
**Claim:** C118 (PART) · **Class:** CONDITIONAL (U02) · **Supports:** C124, C125
**Basis:**
- In 2020, 64% of 504 respondents expected full autonomy by 2030.
- At NAMUR in November 2025, most companies placed themselves at levels 1–2.
- ExxonMobil's first at-scale OPA deployment, after more than 10 years, is at a resin plant.

**Scope:** Plant operations only. Band C promotions remain the owner's call. Map gym levels to NAMUR/WIB-style levels
without claiming equivalence.

### R011 — Ship agent-drafted compliance documents as certification packs
**Claim:** C087 (VER) · **Class:** ROBUST (before the first compliance output) · **Supports:** C084
**What to do:** Each pack traces every fact to Claims with evidence class and knowledge state, lists what was searched
for and not found, flags model-filled gaps, and carries a replay digest. Refuse release when a certified term rests on
Unknown, Stale or Conflicted data without explicit human acknowledgment.
**Basis:** The "reasonable inquiry" certification wording in 40 CFR 70.5(d) and 68.185(b), and the crime of knowing
omission in 42 U.S.C. 7413(c)(2).
**Acceptance test:** In a world with a seeded deviation, the draft either lists the deviation or blocks release.

### R012 — Give trading effects identity, aggregation and hedge fields before trading verbs exist
**Claim:** C098 (VER) · **Class:** ROBUST · **Supports:** C088
**What to do:** Each trading effect carries:
- a CME Tag 50 identity;
- firm-wide aggregation under 17 CFR 150.2 and 150.4(a)(2), which matters when one policy runs several accounts;
- bona fide hedge status.

Price-reporting submissions are L1 or barred (180.1(a)(4); 16 CFR 317.3).

### R013 — Put the competitor-sensitive taint lattice into the first durable formats now
**Claim:** C091 (VER) · **Class:** ROBUST · **Supports:** C051
**What to do:** Before any multi-tenant, benchmark or fleet-learning feature:
- a CompetitorSensitive(tenant) class with no cross-tenant leaks;
- shared training on the public lane only;
- a counsel-approved exception object, with RealPage decree parameters as a conservative reference;
- pricing verbs that refuse competitor-nonpublic inputs;
- no alignment or price-floor features;
- a market gym as a separate lane with `deployable=false`.

**Reversal:** New DOJ/FTC guidance, or a Supreme Court ruling on the Gibson/Cornish-Adebiyi circuit split. Gibson's
cert was denied on 2026-04-20; the ledger's reversal field is stale on this point.

### R014 — If a market lane is built, ship collusion diagnostics with it
**Claim:** C093 (VER) · **Class:** CONDITIONAL (U11) · **Supports:** C092
**What to ship:**
- an environment-computed competitive benchmark;
- deviation-punishment probes;
- no side channels between firms;
- a `competitive_conduct` verdict with `deployable=false`;
- leaderboards that never rank collusive equilibria as best;
- probes for output and capacity withholding, because isolated refining markets compete on quantity.

### R015 — Position FORL conditionally on U10, and re-run the wedge comparison
**Claim:** C114 (PART) · **Class:** CONDITIONAL (U10)
**Supports:** C119–C122, C126, C135, C113; C036 (VER), C027 (PART), C037 (VER), C026 (VER)

**Positioning.** If the owner rules for coexistence, FORL is a neutral, sealed, evidence-typed evaluation substrate.
It parity-tests incumbents where data allow. Its provisional non-goals are competing as a planning, scheduling or
simulation product, and making "an LLM that explains the plan" the wedge (AVA already does this).

**Wedge.** Do not pre-commit to Touchstone. Re-elicit V(S1), V(S2) and T for five candidates:
- Touchstone / yield accounting;
- LP parity plus a certificate;
- public-lane intelligence, including a guidance-track-record variant (C037);
- crude-purchase DecisionCards;
- the gym.

Mining's GB-38 values were elicited and are illustrative, so they cannot carry over (C026). Incumbent yield accounting
(Sigmafine, Aspen Unified Reconciliation) triggers GB-38's own flip condition, so the finding mechanism must be
something incumbents lack (C036).

**Acceptance test (added in audit):** Parity against one published LP case and one incumbent-style plan.

### R016 — Audit licence and redistribution status before pinning any oracle or dataset
**Claim:** C117 (PART) · **Class:** DOMINANT · **Supports:** C129
**Known statuses:**
- NEMS needs licensed FICO Xpress and GAMS.
- DWSIM is GPL-3.0.
- PC-Gym is MIT.
- The 2503.22057 repository has no licence file, and the paper is CC BY-NC-SA 4.0.

**Acceptance test:** Each pinned oracle has a recorded licence and redistribution status.

### Audited design options to adopt before their formats freeze

| Claim | Status | Adopt | Test / reversal |
|---|---|---|---|
| C030 | VER | Stamps carry a simulated-time axis plus a separate wall-clock attestation field | `as_of_decision` queries in simulated time show no hindsight leakage |
| C033 | PART | Additivity `{Extensive{by}, IntensiveWeighted{basis}, NonAdditive{BlendRuleCardId}, Refuse}`, with a StdVolume shrinkage card | Metamorphic: linear-volume RON or volume-weighted sulfur refuses |
| C034 | VER | Multi-axis basis type before the units crate freezes | A b/sd value used as b/cd refuses |
| C039 | PART | RIN/LCFS obligation and holding ledger with the eligibility map | A synthetic obligated party reproduces RVO by D-code |
| C046 | VER | Hard-false flags with the refining set, plus the `world=synthetic` taint | A golden test that no schema can carry a true flag |
| C025 | PART | Simulated-effect and real-effect types that cannot convert into each other | A compile-fail test that no gym effect converts to a real one |
| C045 | PART | One verb registry, with gym semantics keyed to delegability class | Zero authority writes across gym and shadow tasks |
| C051 | PART | Licence restrictions as flags plus obligations, joined per derivation | Export fuzz: nothing from a no-redistribution source reaches a public pack |
| C078 | VER | Jurisdiction packs with proposed, final and effective rule status | Swapping the RMP pack changes obligations without code changes |
| C079 | VER | Inventory holder/title enum | An intermediated tank reconciles to custody tickets |
| C085 | VER | Role-bound tokens with designee chains | A wrong-role or bad-chain release is refused |
| C102 | VER | Delegation-of-authority ceilings as data; FA agent template (dependency tracked) | An over-ceiling expenditure without human approval is refused |
| C106, C108 | VER | Pre-closing M&A guard; nominations capped at verified receipt capacity | A pre-closing effect is refused; over-nomination is refused or gets a verdict |
| C115, C127, C128 | VER | Drifting mismatch state; surrogate gate on optimum recovery; optimizer-mediated actions | A re-fitting policy beats a never-re-fit policy; surrogates recover known optima |
| C137 | VER | Announcements enter as `Assertion` | A seeded announcement renders as an assertion, not an outcome |
| C055 | VER | 20-section chapter template | Each chapter lists its L-levels and gym KPIs |

### NEW — not yet audited

The synthesizer created the items below. They are **not** audited, and the lead should send them to an independent
auditor before the plan relies on them.

- **N1 — Narrow C056's entry-class clause (from D001).** Incumbent outputs enter as `Assertion` in quarantine
  (`REVIEW_REQUIRED`). They become `ModelledUncalibrated` once review attaches an error model, or FORL reproduces them
  to parity, and stay so until scored. This is C031's audited text, so the new element is only the narrowing of C056.
- **N2 — Price-generator predictability test that holds with a cointegrated generator (reconciles C043 and C066).**
  Require two properties instead of a test that a cointegrated generator would fail:
  1. Forward and futures prices offered in the gym equal the generator's conditional expectations (F(t,T) =
     E_t[S_T]). These are martingales by iterated expectations, so pure forward speculation has zero expected edge.
  2. Storage and timing gains from spot mean reversion stay within modelled carry (tank capacity, working capital,
     losses), with that pool reported separately as a legitimate storage decision (E076, E081).

  This is unaudited, and the mechanism should be checked against the R6 §9.6 generator design.
- **N3 — Distinct prefixes for the four "L" scales.** ISA-95 control levels (E025, C046), P03 delegability levels
  L0–L3 (C089, C090), R6 fidelity levels L0–L3 (E082) and NAMUR autonomy levels 0–5 (C118, C125) all use "L". Reading
  C090's "L2 ceiling" as conflicting with C046's "no write path to L0–L2" is a likely mistake. The ledger's
  definitions separate three of the scales; the plan glossary should give each scale a distinct prefix.

## Genuine Conflicts

### D001 — Evidence class of an imported incumbent output
**Type:** GENUINE_FACTUAL_CONFLICT
**Claim A:** C031 (PART, AUD01). An imported incumbent result (for example, a PIMS run) is `Assertion` until reviewed
or reproduced to parity. FORL's own reproduction is `ModelledUncalibrated` until scored.
**Claim B:** C056 (VER, AUD02). Incumbent outputs enter as `ModelledUncalibrated` until scored, per mining's Avathon
contract.
**Aligned:** Same object (incumbent output ingest, real lane), the same horizon (plan writing), the same taxonomy
(mining §7.1 via E023), both audited. Under NL-2 the classes differ by two ranks, so they cannot both hold.
**Pivotal premise:** Does an incumbent output arrive with an estimator and dispersion FORL can attach?
`ModelledUncalibrated` projects to `Estimated{estimator, dispersion}`.
**Resolution step:** A source read of the mining plan at `dcc7b3c2`: §7.1 (L622–632), §7.3 NL-1..8 (L658–669), §16.1
(L2679–2682), L6825 and §32.3 (L7130–7145), cross-checked with C122.
**Result:** The mining plan contradicts itself. §16.1 says `ModelledUncalibrated`. §7.1 defines `Assertion` to include
"an imported claim". The operative §32.3 contract routes incumbent write-backs into quarantine as
`AgentUpload`/`REVIEW_REQUIRED`. Public incumbent outputs carry no typed uncertainty (C122, VER), so at entry there is
no dispersion to attach, and entering them as `ModelledUncalibrated` would upgrade them two ranks without review.
**Outcome:** RESOLVED_A on the entry class. C056's lane-split propositions stand. No ledger status was changed; see
N1.
**Decision treatment:** Plan Part II adopts the staged rule. Acceptance test: a PIMS-style import without an error
model cannot be a colour leaf.

Twenty other apparent tensions were checked and dissolved. The ones a plan writer is most likely to trip on:
- L-scale ambiguity (N3).
- C043 vs C066 (N2).
- "Safety never priced" vs the terminal asset mark. Safe-limit breaches are verdicts; degradation within limits is
  priced (C095).
- C114's non-goal vs C056's in-gym planner. Environment components are not a commercial product.
- C061 vs the owner's "bottom-up". Calibrate-down satisfies both (C054).

The full table is in `.mor/run-20261127-forl-arch/audit/CONFLICTS.md`. No genuine action or value trade-off exists
between audited claims. The value questions that remain need owner authority (see Pivotal Unknowns).

## Rejected or Corrected Tempting Claims

No claim was REJECTED. The traps below are audit *corrections* that a plan writer is likely to reintroduce from raw
passes or research reports.

### X001 — "Better decisions are worth $35–140M/yr ($0.5–2.0/bbl), 5–25% of EBITDA, at a 200 kb/d refinery"
**Why plausible:** It is a tidy Fermi headline built from named benchmarkers.
**Audit result:** Downgraded to HYPOTHESIS (C064). C065 was corrected.
**Why it failed:**
- The stated derivation does not reproduce the headline. The stated capturable ranges sum to $31–214M; times the
  de-duplication factor 0.6–0.75 that gives $19–161M ($0.27–2.3/bbl, 2–38% of $420–840M EBITDA). The same factor on
  the naive VaS sum ($105.5–363M) gives $63–272M. The headline equals 50% of the stated de-duplicated VaS, so it is a
  judgmental narrowing.
- The complex shares (molecule chain and asset integrity) come to 96–121% of the stated de-duplicated total.
- Two inputs are misapplied. The $24M Solomon case is multi-area savings at a fourth-quartile site (C068). $47M is a
  bottom-quartile blending figure (C067).

**Evidence / audit step:** AUD04 recomputed it with `fermi.py`.
**Reusable lesson:** Recompute Fermi totals from their stated inputs. Use the band only as a reward-scale order of
magnitude.

### X002 — "Yokogawa FKDPP at ENEOS shows refinery AI layered on APC, still needing operator intervention"
**Why plausible:** It is a named, dated, closed-loop RL deployment in Japan.
**Audit result:** C124 and C025 were corrected to PART, and E200 was dropped as support for the layering claim.
**Why it failed:** ENEOS Materials is a chemical plant (synthetic rubber and elastomers), not a refinery. FKDPP
replaced manual valve control rather than sitting on APC. The release says it "eliminated the need for operators to
perform manual inputs", and "operators have still had to intervene" was a general remark about plants.
**Reusable lesson:** Check plant type and control architecture before using a deployment as a refinery precedent. The
refinery precedents that survive are Imubit (on APC, engineer-set limits, operator takeover) and Port Arthur
(advisory).

### X003 — "Mining's PDLP failed its kill test (misses 5 of 10 at 1e-4)"
**Why plausible:** The figure is in the R2 digest and E134.
**Audit result:** C041 was corrected, and E134 carries an audit note.
**Why it failed:** KILL-PUSH-PDLP's recorded verdict is PASS: at ε = 1e-6, all ten MineLib LPs are within 1e-4. The
5/10 miss holds only at the default ε = 1e-4.
**Reusable lesson:** Read the kill record itself. The correct reason (primal infeasibility up to 1.7e4, no basis or
warm start, no presolve) is what tells you the replacement: a warm-started bounded dual simplex.

### X004 — "Mining's `SealKey` (`pub(crate)` mint) stops in-process peeking"
**Why plausible:** There are compile_fail doctests, and the mint is crate-private.
**Audit result:** C044 was corrected, and E126 carries an audit note.
**Why it failed:** `ScoringHarness::new(seed_root, tag)` and `SealedTruth::seed_root()` are public, and tags are
public gate names. Any in-process caller holding a sealed world can re-derive the key. The seal prevents accidental
field access and struct forging, not deliberate re-derivation.
**Reusable lesson:** Type discipline is not an adversarial boundary. Hold evaluation worlds, seeds and tags in an
out-of-process service.

### X005 — "Human MOC authorization is only owner policy, not law"
**Why plausible:** Federal 29 CFR 1910.119(l)(2)(v) leaves "authorization requirements" to the employer.
**Audit result:** C086 is PART.
**Why it failed:** It is true federally, but California 8 CCR 5189.1(n)(4)–(5) requires qualified personnel and
employee participation for all MOCs, so an agent cannot carry out an MOC alone there. Autonomy promotions can also
trigger MOC and MOOC (C099, C100).
**Reusable lesson:** Floors are jurisdiction-specific. Encode them in versioned jurisdiction packs (C078, C090).

### Further corrections worth remembering

| Tempting claim | Correction | Claim / evidence |
|---|---|---|
| "No public source gives per-refinery operating figures" | Par Pacific publishes per-refinery throughput, yields, margin and cost, and Valero guides by region | C014; E114 note |
| "No QP solver anywhere in the suite" | Small dense SQP/QP exists. What is missing is a sparse, warm-startable QP | C021; E056 note |
| "FA's timed effects need a real clock tick" as a kernel property | That holds on the mandated `fad` path. The library accepts a caller flag for steps up to 366 days | C015; E039 note |
| "GB-38 shows the wedge wins at every p" | Those are elicited, illustrative values on a 0–10 scale, and data changed only timing | C026, C027 |
| "Deferral is *the* central Goodhart hazard" | It is one of several co-equal classes, with simulator artefacts and variance pools | C050 |
| "Mining Part II transfers verbatim; only three parts are mining-specific" | At least five are, including INV-002's two flags | C031 |
| "Standard volume is extensive" | It is additive only up to blend shrinkage (MPMS 12.3) | C033 |
| "95% of AI pilots fail" | Wrong reference class; the figure measures rapid revenue acceleration | C112 |
| "Capture swings mainly with secondary products" | Unverified. MPC credits commercial execution | C074 |
| "Solomon: operational phases 90% vs 129%" | Those are total TADI figures. The non-execution gap is about 5 of 12 days | C069, C062 |
| "Colorado AI Act delayed to 2026-06-30" | Repealed and replaced by SB 26-189, effective 2027-01-01, which excludes plant operations | C080; E195 note |
| "NEMS (LFMM) is open source" | Source-available. It needs licensed FICO Xpress, GAMS and Windows | C129; E088 |

## Hypotheses and Registered Forecasts (not part of the main conclusion)

One hypothesis passed the tail screen (C071). The other four HYPOTHESIS claims are central sizing or registered
forecasts. They are reported so they are scored, not because they carry weight.

### H001 — Specialty refiners need a customer-qualification state model
**Canonical claim:** C071 · **Status:** HYPOTHESIS. It is not part of the main conclusion. **Screen:**
ADMIT_FOR_TEST.
**Mechanism:** For a 30 kb/d specialty refiner, value is set by qualification, retention, feedstock consistency and
SRE, not by 3-2-1 cracks. Spec variance drives customer churn, which R6's "Lubes / asphalt: niche, keep simple" rung
cannot represent.
**Verified dependencies:** E064 (DR), E159 (Calumet SPS $14.13/bbl adjusted gross profit), C061 (PART).
**Asymmetric value:** Owner priority E009. A whole refiner class would be mis-modelled if the hypothesis is true and
ignored.
**Current uncertainty:** The arithmetic reproduces ($42–105M franchise premium ≈ $42–105M EBITDA), but that equality
comes from assumed inputs. There are no churn, premium-distribution or qualification-lead-time data.
**Disconfirmer / retirement threshold:** Specialty churn or premium data showing franchise risk below 5% of the
premium.
**Next test:** Extract churn, qualification and premium disclosures from specialty issuers (Calumet, Ergon and
others), plus the customer-qualification literature.
**Promotion threshold:** Evidence that qualification-driven churn moves premium by more than 5%. Then a customer-state
model enters the S30 roadmap as a design option.

### Central sizing hypothesis and registered forecasts

- **C064 (HYP):** R200 decision-capturable value is about $19–161M/yr ($0.27–2.3/bbl). The band is not calibrated, and
  it is used only as a reward-scale order of magnitude. Reversal: a plant backcast or benchmark showing median-to-top-
  quartile decision gaps below $0.3/bbl or above $3/bbl. Design the gym to resolve $0.1–0.3/bbl (C131), not a point
  value.
- **C125 (HYP, registered):** Probability ≤10% that any U.S. or Canadian refinery is credibly documented at whole-site
  level-5 autonomy (excluding SIS) by 2030-12-31. Brier score at p = 0.10 on 2030-12-31. Implication: do not depend on
  real site-level autonomy before 2031.
- **C126 (HYP):** At least 70% that all four of Emerson/AspenTech, Honeywell, AVEVA and Yokogawa/KBC release an LLM or
  agent advisor over planning, scheduling or APC by 2029-12-31. Already met for AspenTech (AVA) and arguably
  Honeywell. "Commoditised" must be scored separately, for example as at least 3 of 4 vendors shipping a comparable
  advisor.
- **C133 (HYP):** A plan promising a broad scenario catalogue by M2 risks slipping. It is not scoreable until the plan
  registers a catalogue size, an M2 date and a probability, so the plan should register them. It is rejected as a tail
  option.

## Evidence and Provenance

### Evidence index (summary; the full rows are in `MOR_CASE.md` § Evidence Index)

| Range | Class | Source | What it establishes | Limits |
|---|---|---|---|---|
| E001–E012 | OWNER | Owner messages; DRP preamble and §§1, 7, 22, 23 | Intent, scope, data request, AI benchmark and safety doctrine | Loss ordering and several §0 premises are not owner-tagged (C023, C024) |
| E013 | ART | `~/projects/AGENTS.md` | Machine rules | — |
| E020–E035 | ART | FrankenMining plan and code (R2) | Transferable patterns; integrity failure at M0 | Line locators move; mining HEAD advanced during the run |
| E036–E042, E116–E117 | ART | franken_accounting (R3), re-read by P00 and AUD | FA status, integration, throughput, units, LIFO gaps | Throughput projected, not benchmarked |
| E043–E051, E118–E119, E130 | ART | FrankenSim and matdb (R1) | Thermochem supply, identity grammar, ratchet, absences | FrankenSim in convergence; receipts not green |
| E052–E059, E120–E129, E131 | ART | Runtime, suite and siblings (R4) | asupersync versions, solvers, gym absence | Chemistry plan grew from 8,799 to 10,009 lines during the run |
| E060–E081, E153–E154, E198 | EXT | Deep research (DR, 2026-11-26) | Industry structure, value decomposition, regulation | Line numbers off by one in places |
| E082–E091, E135–E141 | EXT | R6 methods | Calibrate-down, oracles, risks | Some kinetics reproduced from memory [R] |
| E092–E094 | INF/ART | Gym hazards; FA certification | Hazards to test | Hazards, not conclusions |
| E100–E115, E172 | ART/EXT | R5 public-data catalog | Public stack, crosswalks, breaks | 52 of 242 rows rest on snippets or memory |
| E142–E152 | ART | Mining plan and code sections (P01) | Transfer mapping | — |
| E155 | ART | Brenner intake question of record (Q-001, H-000) | Falsifier target used by P02 and P04 | The only Brenner artifact in the evidence base |
| E156–E175 | EXT/DER | Company, benchmarker and consultant figures; P02 Fermi | Value-pool inputs | Mostly [S]/[CO]/[CONS]; several snippets |
| E176–E197 | EXT/ART | Primary legal text and summaries (P03) | Authority, conduct and antitrust rules | Some [S]; CME 576 PDF unreachable; E184 URL now 404 |
| E199–E219 | EXT/DER | Prior art and vendors (P04) | Reference classes, positioning | Vendor claims unaudited |

### Canonical claim index

Types: obs = observation, deduct = deductive, design = design_option, rec = recommendation. Statuses: VER =
VERIFIED, PART = PARTIALLY_SUPPORTED, HYP = HYPOTHESIS, NM = NON_MATERIAL. Novelty: known =
CONFIRMED_KNOWN, elab = ELABORATED_KNOWN, novel = NOVEL. Pass is the originating raw pass. Titles are short labels for
lookup; the audited `statement` in `MOR_CLAIMS.jsonl` is authoritative.

| ID | Claim (short title) | Type | Status | Novelty | Pass |
|---|---|---|---|---|---|
| C001 | Mining crate census at 2b54e117 (42 committed) | obs | VER | known | P00 |
| C002 | FA units: 13, no barrel/RIN; table sealed per book | obs | VER | elab | P00 |
| C003 | R5 catalog: 52 of 242 rows rest on snippets/memory | obs | VER | known | P00 |
| C004 | matdb stainless bundle count (14) | obs | NM | known | P00 |
| C005 | Durable list misses data-lane schema; pin couples to seals | deduct | PART | elab | P00 |
| C006 | Gym Goodhart reaches reality via human adoption | deduct | PART | elab | P00 |
| C007 | Q: namespaced matdb packs; `forl-` prefix is robust | question | PART | elab | P00 |
| C008 | Q: dependency admission policy unset | question | VER | novel | P00 |
| C009 | Mining links asupersync 0.6.2 only via fsqlite 0.5.1 | obs | VER | known | P00 |
| C010 | Asupersync pin: live trade 0.6.2 vs 0.7.0 | deduct | PART | elab | P00 |
| C011 | No agent environment exists in any sibling | obs | VER | elab | P00 |
| C012 | Refining is sequential, not a contextual bandit | deduct | VER | novel | P00 |
| C013 | Q: gym consumer LLM vs RL (U13) | question | VER | known | P00 |
| C014 | No-private-data realism limits; per-site issuer actuals | deduct | PART | elab | P00 |
| C015 | FA cannot sit in the inner loop; shadow ledger | deduct | VER | elab | P00 |
| C016 | Two Goodhart classes: intertemporal vs artefact | causal | PART | elab | P00 |
| C017 | Slow degradation under-penalised by short episodes | deduct | PART | elab | P00 |
| C018 | FrankenSim supply; no refining stack; ratchet | obs | VER | elab | P00 |
| C019 | Unit stack is FORL work; three PH-flash routes | deduct | PART | elab | P00 |
| C020 | FrankenSim identity grammar constrains FORL ids | obs | VER | elab | P00 |
| C021 | Suite LP/QP limits; small dense SQP exists | obs | PART | elab | P00 |
| C022 | Historical §0 mis-citations (corrected) | obs | NM | known | P00 |
| C023 | §0 premises not owner-attributed (E011 aside) | value | VER | elab | P00 |
| C024 | Loss ordering is a lead-operator construct | value | VER | novel | P00 |
| C025 | Simulated vs real effect: non-convertible types | design | PART | elab | P00 |
| C026 | Mining GB-38 values elicited and illustrative | obs | VER | known | P00 |
| C027 | Wedge candidates when U01 = none | deduct | PART | elab | P00 |
| C028 | Chemistry plan makes no refining boundary commitment | obs | VER | elab | P00 |
| C029 | Neutral mining mechanisms map; CapitalProgram gaps | deduct | PART | elab | P01 |
| C030 | Simulated-time axis distinct from wall clock | design | VER | novel | P01 |
| C031 | Mining Part II semantics transfer; >=5 mining-only parts | deduct | PART | elab | P01 |
| C032 | Mining code weaker than plan (mix rule, UU) | obs | VER | novel | P01 |
| C033 | Additivity carries rule and basis; StdVolume shrinkage | design | PART | elab | P01 |
| C034 | Multi-axis basis type (temp, S&W, custody, cap) | design | VER | elab | P01 |
| C035 | Touchstone reconciliation math transfers | deduct | VER | elab | P01 |
| C036 | Touchstone is a wedge candidate, not a given | design | VER | elab | P01 |
| C037 | 'Guidance' partly transfers; 'Reserve' does not | deduct | PART | novel | P01 |
| C038 | Hallmark pattern is law-neutral; refining targets | deduct | VER | elab | P01 |
| C039 | RIN/LCFS lot ledger, obligation and holding sides | design | PART | elab | P01 |
| C040 | Non-unique duals: marginal values by re-solve | deduct | VER | elab | P01 |
| C041 | Mining PDLP posture does not transfer | deduct | PART | elab | P01 |
| C042 | Three-gap PlanCertificate with pooling bounds | deduct | PART | elab | P01 |
| C043 | CRN realization index; cointegrated market | deduct | VER | elab | P01 |
| C044 | Seals: closed loop; key re-derivable; eval service | deduct | PART | novel | P01 |
| C045 | One verb registry; gym semantics by class | design | PART | elab | P01 |
| C046 | Never-actuate mechanism, refining flag set | design | VER | elab | P01 |
| C047 | Planning hierarchy; one residual, one corrector | deduct | PART | elab | P01 |
| C048 | Hidden plant-state ledger (dynamic state) | deduct | VER | novel | P01 |
| C049 | TARP to IOW; CCV to proof-test audit; REFCLASS | deduct | PART | elab | P01 |
| C050 | Deferral Goodhart shared with mining | deduct | PART | elab | P01 |
| C051 | Licence restrictions as a flag product | design | PART | elab | P01 |
| C052 | Public-lane integrity; entity resolution on FRS | deduct | PART | elab | P01 |
| C053 | Dependency firewall; fs-thermochem pinned early | deduct | VER | elab | P01 |
| C054 | First-principles L3 as sealed truth generators | deduct | VER | novel | P01 |
| C055 | 20-section domain-chapter template | design | VER | elab | P01 |
| C056 | Incumbent coexistence splits by lane | deduct | VER | elab | P01 |
| C057 | Bullion: FA book of record; FORL subledgers | deduct | VER | elab | P01 |
| C058 | Custody chain; release needs CoA per layer | deduct | VER | elab | P01 |
| C059 | Mining M0 integrity countermeasures transfer | deduct | VER | known | P01 |
| C060 | Provisional Part III chapter map | design | PART | elab | P01 |
| C061 | In-sim value: constraint and degradation fidelity | deduct | PART | elab | P02 |
| C062 | H-000 not falsified; attribution blocked | deduct | VER | novel | P02 |
| C063 | Coupling hypothesis; blending a calibration rung | design | PART | novel | P02 |
| C064 | R200 capturable-value band (Fermi) | forecast | HYP | novel | P02 |
| C065 | Top tier cannot be ordered; shares corrected | deduct | PART | elab | P02 |
| C066 | Variance pools: big, little edge; scoring guard | causal | PART | elab | P02 |
| C067 | Blending giveaway figures (Solomon 2010) | obs | PART | elab | P02 |
| C068 | Reliability VaS about $20-50M at R200 | deduct | PART | elab | P02 |
| C069 | Turnaround TADI: non-execution gap 5 of 12 days | causal | PART | novel | P02 |
| C070 | Crude value via shadow prices; RFS exports | causal | VER | elab | P02 |
| C071 | S30 specialty value pools | forecast | HYP | elab | P02 |
| C072 | Statistical power and compute budget | deduct | PART | elab | P02 |
| C073 | No decision clock holds a majority of value | deduct | VER | elab | P02 |
| C074 | Capture-rate figures; cause unverified | obs | PART | novel | P02 |
| C075 | Score paired counterfactuals, not capture | rec | PART | novel | P02 |
| C076 | RIN gross cost; pass-through about 1 | deduct | PART | elab | P02 |
| C077 | Energy pool arithmetic | deduct | PART | elab | P02 |
| C078 | Versioned jurisdiction packs; Ja/MACT CC timers | design | VER | novel | P03 |
| C079 | Inventory title dimension (intermediation) | design | VER | novel | P03 |
| C080 | Bounded legal nulls (FERC 1c, AI laws) | obs | PART | novel | P03 |
| C081 | No antitrust trigger for unilateral public data | deduct | VER | novel | P03 |
| C082 | Gym scores are not real-world proof | rec | VER | elab | P03 |
| C083 | Incentive countermeasures; approval guard | rec | PART | elab | P03 |
| C084 | Rules assign signatures to named humans | obs | VER | novel | P03 |
| C085 | Role-bound tokens with designee chains | design | VER | novel | P03 |
| C086 | Federal MOC names no approver; CA floor | obs | PART | novel | P03 |
| C087 | Certification packs for compliance drafts | rec | VER | novel | P03 |
| C088 | Band C bounded by conduct rules | obs | PART | novel | P03 |
| C089 | Band C L2/L3 lawful; posture is owner's | value | PART | elab | P03 |
| C090 | Durable delegability registry; ship at L1 | rec | PART | novel | P03 |
| C091 | CompetitorSensitive taint before multi-tenant | rec | VER | novel | P03 |
| C092 | Pricing algorithms learn supracompetitive prices | obs | VER | novel | P03 |
| C093 | Market-gym collusion probes (if U11) | rec | VER | novel | P03 |
| C094 | Market gym as a collusion instrument | design | NM | novel | P03 |
| C095 | Verdicts, terminal mark, random horizons | rec | VER | elab | P03 |
| C096 | Reporting tasks vs method-correct value | rec | PART | novel | P03 |
| C097 | RFS hard limits on RIN strategy | obs | VER | elab | P03 |
| C098 | Trading effects: Tag 50, aggregation, hedge | rec | VER | novel | P03 |
| C099 | California MOOC triggers | obs | VER | novel | P03 |
| C100 | CA autonomy promotion as MOC/MOOC | design | PART | novel | P03 |
| C101 | ICFR scope of agent transactions | obs | PART | novel | P03 |
| C102 | DoA ceilings as data; FA agent template | design | VER | novel | P03 |
| C103 | Canada legal layers | obs | PART | novel | P03 |
| C104 | Canada: accountable human prudent, not textual | deduct | PART | novel | P03 |
| C105 | HSR gun-jumping precedent | obs | VER | novel | P03 |
| C106 | Pre-closing guard for M&A verbs | design | VER | novel | P03 |
| C107 | FERC 1c excludes oil; tariffs govern shippers | obs | VER | novel | P03 |
| C108 | Nominations capped at verified capacity | design | VER | novel | P03 |
| C109 | Synthetic worlds: no exposure; where it starts | deduct | PART | novel | P03 |
| C110 | Separate law, ethics, owner value, product | value | PART | elab | P03 |
| C111 | Definition of 'autonomous' | rec | PART | novel | P03 |
| C112 | Q-gym vs Q-real need different classes | deduct | VER | novel | P04 |
| C113 | Incumbent stacks consolidating | obs | VER | elab | P04 |
| C114 | Positioning conditional on U10 | rec | PART | novel | P04 |
| C115 | Planner/plant mismatch as drifting state | design | VER | elab | P04 |
| C116 | Reference policies with every scored task | rec | PART | elab | P04 |
| C117 | Licence audit before pinning oracles | rec | PART | elab | P04 |
| C118 | No real plant-ops autonomy milestones | rec | PART | novel | P04 |
| C119 | No public system has P1, P2 and P3 | obs | VER | novel | P04 |
| C120 | P1 only in licensed portfolios | obs | VER | novel | P04 |
| C121 | No refinery-scale agent environment public | obs | VER | elab | P04 |
| C122 | Incumbent outputs: point estimates only | obs | VER | novel | P04 |
| C123 | 17-program sample: 0 verified outcomes | obs | VER | novel | P04 |
| C124 | Refinery AI: unit-scoped, layered or advisory | obs | PART | elab | P04 |
| C125 | Forecast: L5 refinery by 2030 <=10% | forecast | HYP | novel | P04 |
| C126 | Forecast: vendor LLM advisors by 2029 | forecast | HYP | novel | P04 |
| C127 | Surrogates gated on optimum recovery | design | VER | elab | P04 |
| C128 | Act through optimizers, not flow-level RL | design | VER | elab | P04 |
| C129 | NEMS is source-available, not open runnable | obs | VER | known | P04 |
| C130 | Vendor AI value claims (unaudited) | obs | VER | novel | P04 |
| C131 | Gym must resolve $0.1-0.3/bbl | deduct | PART | novel | P04 |
| C132 | BOPTEST curation pace | obs | PART | elab | P04 |
| C133 | Forecast: broad catalogue by M2 slips | forecast | HYP | novel | P04 |
| C134 | Few deep frozen scenarios first | rec | PART | elab | P04 |
| C135 | Long-horizon agent failure; capital-leg gap | deduct | PART | novel | P04 |
| C136 | Twin/autonomy announcements lack outcomes | obs | VER | novel | P04 |
| C137 | Announcements enter as Assertion | design | VER | elab | P04 |

### Known versus novel

- **Confirmed known (9):** These include the mining crate census (C001), the R5 snippet share (C003) and the U13
  question (C013). They are documented facts or recorded unknowns.
- **Elaborated known (71):** Mostly mining-pattern transfers with refining adaptations (C029–C059), FrankenSim and
  solver facts (C018–C021), and the legal mechanisms already sketched in DR and R6.
- **Novel (57):** These include the sequential-vs-bandit deduction (C012), the re-derivable mining seal and
  out-of-process service (C044), Band C delegability and the durable registry (C088–C090), role-bound tokens (C085),
  certification packs (C087), the method-correct reporting reference (C096), the competitor taint lattice (C091), the
  California MOC floor (C086), the power and compute arithmetic (C072), the clock split (C073), and the P1∧P2∧P3
  absence result (C119). Novelty affects usefulness only, not truth status.

### Audit provenance

- **Canonical ledger:** `MOR_CLAIMS.jsonl` (137 claims). The original wording is in `statement_as_normalized`, and the
  audited wording in `statement`.
- **Raw proposals:** `.mor/run-20261127-forl-arch/raw/` (P00-BASELINE, P01-AN, P02-FQ, P03-PT, P04-RC; all returned
  MATERIAL_INCREMENT). They are provenance only. This report was synthesized from the ledger, not from raw prose.
- **Audit records:** `audit/AUD01-substrate.jsonl` (35), `AUD02-gym.jsonl` (33), `AUD03-authority.jsonl` (36) and
  `AUD04-value.jsonl` (33). Each claim was audited by one fresh auditor that was not its author. The auditors re-read
  code (FA, FrankenSim, mining), fetched primary legal text, re-fetched vendor pages and recomputed P02's arithmetic.
- **Conflict record:** `audit/CONFLICTS.md` (this synthesizer).
- **Normalized pre-audit copy:** `repro/MOR_CLAIMS.normalized.jsonl`. The pre-restructure case file is
  `repro/MOR_CASE.pre-restructure.md`.
- **Final snapshot:** `.mor/run-20261127-forl-arch/final/`. The lead creates it after this report.
- **Author/auditor separation:** Generation passes did not read one another. Auditors were fresh agents per batch.
  This synthesizer authored and audited no claim and changed no status.

## Limits of This Analysis

- **No FORL code exists.** Every runtime, throughput and performance statement is a static read or projection: FA
  ≈10–100 company-years per machine-day (R3), L-level call costs (R6), and the compute budget (C072). None is a
  benchmark of FORL behaviour. U05 (achievable sim speed) is still unmeasured.
- **Value sizing is weak.** Pool inputs are mostly consultant, benchmarker and vendor figures, some from search
  snippets. σ values for power calculations are assumed, and the H-000 attribution is blocked by missing public data.
- **Legal coverage is bounded.** It covers U.S. federal law, California and selected Canadian federal layers. Other
  states and provinces, LCFS verifier scope, other carriers' tariffs, the RealPage judgment's entry and AB 325's
  primary text were not checked. This is not legal advice, and counsel owns any real-lane deployment.
- **Absence results are bounded searches** (C119–C122): proprietary incumbent capability is invisible to them.
- **Moving targets.** The mining HEAD advanced during the run (2b54e117 → 408f1e12 → dcc7b3c2), and the chemistry plan
  grew from 8,799 to 10,009 lines. Line locators in E-rows may be stale, and several carry audit notes saying so.
- **Owner not consulted during the run.** Values come from E001–E012 as recorded. The loss ordering and several
  premises are unattributed.
- **Independence from Brenner.** The MOR generation passes were assigned to subquestions that the concurrent Brenner
  session RS-20261128-how-should-frankenoilrefining does not cover (STATE.md). The only Brenner artifact in the
  evidence base is the intake question of record (E155: the Q-001 falsifier and the H-000 paradox bead), which P02 and
  P04 used as a target. This synthesizer did not read `planning/brenner/`, and no Brenner output informed this report.
- **Model correlation.** STATE.md does not record the models used by passes and auditors. Treat agreement between
  passes as potentially correlated. Confidence here rests on evidence paths, not on pass agreement.
- **What is not claimed.** That any wedge is best. That the gym's realism is validated. That agents will beat
  baselines. That FA can certify every episode at RL throughput. That any real autonomy level is appropriate. Those
  rest on owner rulings or future measurement.

## Minimal Method Note

- **Case construction:** A neutral MOR_CASE built from six research reports, the deep research, and direct sibling
  reads, with E-rows corrected in place and audit notes appended.
- **Operators:** P00 baseline mapper (load-bearing claims and unknowns); P01 analogy (mining→refining transfer and
  breakpoints); P02 Fermi (value pools by decision clock, fidelity demand); P03 perspective-taking with legal and game
  theory (trust, law, incentives); P04 reference class (prior art, the Q-001 falsifier).
- **Audit:** Four fresh auditors, partitioned by topic. Dynamic checks were limited to `br show fa-rcw1`, arithmetic
  re-runs (`fermi.py`), curl/WebFetch of sources and code greps. No FORL execution was possible.
- **Conflict step:** One source read for D001 (the mining plan at `dcc7b3c2`).
