# PART XI — DELIVERY

This Part turns Parts II–X into dated-by-gate work. §70 defines the phases by their exit gates, with what each ships,
what kills it and the fallback named in advance. §71 groups the work into packages owned by crates. §72 lists the
first {{NBEADS}} beads, ordered so that `br ready` returns useful work on day one and every later bead becomes ready
only when the slice it needs exists. Nothing here is a month. ADR-018's calendar is for staffing only.

| § | Question | Answer | Label | Basis |
|---|---|---|---|---|
| 70 | What does each phase ship, and what lets it end? | WK0 and M0–M6 end on gate records, never on dates. Every kill has a fallback named before the work starts. There is no phase lock: a WIP budget on active allocation (agent-hours and compute over a rolling 7-day window; warning above 15%) to work two or more phases ahead takes its place. The EDR package order is a claim dependency, never a phase lock | **DESIGN** | meta §4; ADR-018; FE-03, FE-04, FE-29, FE-41; DR-23; EDR C13, EDR-11 |
| 71 | How is the work packaged? | {{NWPS}} work packages (`WP-<M>-nn`), each owned by named crates and features, each closing on named gates. WP prerequisites are derived from the bead graph, never hand-written | **DESIGN** | R1 §1.3; §60.4; mining Part VI |
| 72 | What are the first beads? | {{NBEADS}} self-contained beads, {{NEDGES}} edges, {{NROOTS}} day-one roots, a longest chain of {{CHAIN}}. Each bead has an acceptance test and a logging profile; WK0–M2 beads are granular, M3–M6 are epics split at the preceding exit | **DESIGN** | meta §8 P-01..P-25; IW §4–§5 |

## 70. Phases WK0, M0–M6 (ships, gates, kills, fallbacks)

### 70.1 Verdict table

The calendar column is ADR-018's indicative staffing calendar. It is not a gate and nothing waits on it. Every
threshold below is a **TARGET** unless marked otherwise; gates use R1's `G-` spelling, with the spine's `GATE-`
spelling as alias (ADR-006 and ADR-007, §0.8; §60.9).

| Phase | Calendar (staffing only) | Ships | Exit gates | Kill → fallback | Beads |
|---|---|---|---|---|---|
| WK0 | weeks 0–2 | Ten vulnerable corpora archived to a named durable store; owner packet; registry-lock drafts; forecast-ledger skeleton; pilot NDA and OT review opened; workspace skeleton with the toolchain receipt | G-DATA-SNAP-00 and the WK0 exit record (⟦wk0exit⟧) | Dead URL → `SOURCE_GONE` plus mirror; never fabricate | {{RANGE_WK0}} |
| M0 | ≈ months 0–2 | One-id asupersync 0.7 core; Cx-free kernels; C0 `StreamState`; integrity guards; M0 crosswalk, site table and observed unit-event monitor; licence firewall; M0-FORECAST; Warrant invariants and signer custody; two spikes; the Rust C0 property test | G-SUB-RESOLVE; G-M0-CROSSWALK; G-M0-INTEGRITY; G-M0-FIDELITY; G-WAR-01/02; C0 cross-ISA replay; G-M0-FORECAST | KILL-M0-1 → public delivery narrows to fixtures; spike < 30 → F-SPD (60-bin basis, 4-hourly step) | {{RANGE_M0}} |
| M1 | ≈ 2–6 | L1 world with offsites and utilities; gym v0 on named synthetic worlds, then IMP-1-admitted archetypes; BL casts; FOIL-2/3/4/7; MX1; RFS arithmetic; formula contracts (H-B6-D1); first claim, then G-Q001; CVC with REVEALED-SLATE; IW-07 giveaway; known-answer reconciliation; Wave-1 hindcasts; CLI plus minimal MCP; ANCHOR-LIFT | G-GYM-01/02/03/06/07; G-SP-01..08; G-VV-RG2-01 (M1 subset); G-M1-RECON; StudyDecl endpoint measured; G-SG-02..05 (staged); G-SG-01; BET-07; G-MKT-01..03; G-REG-01; G-SUB-OPT; **G-Q001 (M1 exit)** | KILL-PAIR → raise the MDE; KILL-CVC → crude valuation to M2-Pilot; KILL-MKT-01 → MX0 internal boards; KILL-M1-RECON → lead M2 with LP-gap cards; KILL-M1-ARCH → `SyntheticOnly`; KILL-SG-ROBOT; KILL-SG-Q → verbs-only; KILL-VV-CEREMONY; KILL-SP-TRACT (⟦m1exit⟧) → freeze unit breadth | {{RANGE_M1}} |
| M2-PILOT (conditional) | ≈ 6–12 | Air-gapped read-only overlay; RCN0 parity; two forward quarters pre-registered; G-WAR-05 for FORL-ledger classes only | G-DATA-01..03; G-M2P-PARITY; G-M2P-FINDING; G-M2P-PROG; G-WAR-04; G-WAR-05 (conditional) | Two nulls → KILL-M2-OVERLAY (gym and specialty diligence); no agreement → M2-PUBLIC carries M2 alone | {{RANGE_M2-PILOT}} |
| M2-PUBLIC (M2′) | ≈ 6–12 | Three specialty archetypes with IW-30 state; RD stress; Wave-2 hindcasts; private board with a server-side seal; fleet crosswalk as data; shared M2 confirmation lane; credit, hedge and S&O fixtures; G-FA prequal closes | Required at ⟦m2exit⟧: G-GYM-04/05, G-MKT-05, G-VV-RG2-06, G-SUB-THERMO (M2 arm), G-GYM-11 and G-SG-10 (scoped). Observed, never blocking (FE-04): G-M2PUB-HINDCAST/-SPEC/-LEADER/-USE and G-EMS-03 | KILL-GYM-RLREF → deterministic engine primary, RL to the annex; no external use → §66.8 re-scope before M3 spending | {{RANGE_M2-PUBLIC}} (shared M2: {{RANGE_M2}}) |
| M3 | ≈ 12–18 | FA production bridge; treasury and the CFO/Controller seat; title reconciliation; continuous MX2/MX3s; `refining-v1` packs once OPEN-OWN-02 and OPEN-OWN-04 are ruled; simplex only on a measured miss; two-site W2 fixture (unscored); `ModelConditional` gating; TUI | G-M3-FA; G-M3-MATDB; G-SUB-OPT re-run; G-MKT-04; G-ACC-01/02; G-GYM-08; G-WAR-06 | KILL-M3-SOLVER → keep the admitted M1 backend; KILL-FA-01 → local C0 ledger labelled "no FA certification" | {{RANGE_M3}} |
| M4 | ≈ 18–24 | MILP scheduling; `forl-integrity` (RBI with user tables, IOW, IW-01 mechanism cards); FOIL-1; marked Reliability seasons after the four checks; `forl-capital` with the A1 CapitalAllocator workflow and dev-lane power pilot (`gate_eligible=false`); `forl-workforce` first slice | G-M4-SCHED; G-TA-01/02; G-M4-CAP; G-CAP-01; G-M4-CALIB-MECH (ADR-028); the four FE-21 checks | KILL-M4-MILP → rolling heuristic with a certified LP gap; KILL-GYM-MARK → long raw seasons | {{RANGE_M4}} |
| M5 | ≈ 24–30 | W2 company board with capital scored in batteries; MX3L behind KILL-GYM-W3 with conduct controls; dispatch adapters only by owner ruling; BET-14b on a pilot write lane if one exists | G-M5-MARKET; G-M5-AUTH; G-M5-ADOPT; G-M5-W2 (BET-20) | KILL-GYM-SEAT → seats advisory; KILL-M5-SCALE → single site plus regional benchmark | {{RANGE_M5}} |
| M6 | ≈ 30–36 | L2/L3 calibrate-down with C127 surrogate gating; the index-1 DAE lane; offline certification of an external agent | G-M6-CALDOWN; G-M6-REPLAY; G-M6-EXT | KILL-M6-L3 → calibrated L1/L2 authoritative | {{RANGE_M6}} |

### 70.2 Rules that hold in every phase

1. **Gates end phases (ADR-018).** Each phase exit bead has a generated inventory (§70.17): every producer bead, the
   gate, arm, decision or slice it carries, and the verdict permitted at that exit. Pass needs the §66 record. A scoped
   verdict names the authorized fallback, the claims withheld and the evidence. Pending blocks unless the inventory
   permits a scoped disposition for that producer. Observed producers are recorded but never block. Ordinals: WK0 = 0,
   M0 = 1, M1 = 2, both M2 branches = 3, M3 = 4, M4 = 5, M5 = 6, M6 = 7. The *current phase* is the lowest ordinal
   whose exit is open, using ⟦m2exit⟧ (the M2-PUBLIC exit) for M2. That exit requires the shared M2 producers and
   observes the M2′ public-depth gates and the pilot; the pilot has its own exit (⟦p_exit⟧) and never holds M3 back
   (FE-04). M3 spending follows §66.8, recorded at ⟦m2exit⟧.
2. **No phase lock; a WIP budget on active allocation instead (FE-04; BET-18 per FE-29; FE-41; EDR C13).** REF-507 is
   retired and never reissued (DR-23).
   A bead's phase is derived from crate ownership: the highest first-slice or feature phase, in
   `registries/crates.toml` and `registries/milestones.toml`, among the crates and features it touches. For ISO week w:

   ```text
   ahead(b)   = ord(phase(b)) − ord(current phase)
   alloc(b,t) = agent-hours plus compute charged to b over the rolling 7-day window ending at t, with share(t)
                reported per kind; a combined share uses a conversion declared before the run (else [U]);
                the thresholds apply to each kind and to the declared combination
   share(t)   = Σ{alloc(b,t) : ahead(b) ≥ 2 ∧ ¬exempt(b)} / Σ{alloc(b,t)}
   exempt(b)  ⇔ b carries exempt:outreach, exempt:archive, exempt:forecast or exempt:blind-vintage
   warn:      share(t) > 0.15  — ⟦wip⟧ names the allocation (no refusal); share(t) > 0.25 writes the BET-18 signal
   kill:      no bead in the open M0/M1 blocker closure closes for > 14 consecutive days → BET-18 falsified
   ```

   Declared research allocations (with a visible rationale) and aged blockers are reported beside the share. Close
   counts are a diagnostic column only: splitting a bead, reclassifying an exempt item or choosing a bead's size
   cannot move the share (§60.8 item 9; EDR C13). The kill's fallback is an owner ADR that re-scopes the blocked gate.
   It is never a silent lift of the budget. **DESIGN.**
3. **A crate exists only with a first slice that a gate tests (P-12; FE-03).** No gate precedes the slice it tests.
   That is why `forl-warrant`'s invariant slice and `forl-signer`'s custody slice are M0 beads (⟦war⟧, ⟦signer⟧);
   M0-FORECAST registrations live in `forl-claim` and `forl-store`, with scoring in `forl-calib` at M1 (⟦calib⟧); and
   `forl-mcp`'s minimal projection is M1 (⟦mcp⟧).
4. **Milestone closure (FE-02).** Every milestone's crate and feature set builds alone (⟦milest⟧). Late edges are named
   features (§70.12). V&V dev edges are per-phase feature sets `vv-m0` … `vv-m6`.
5. **Gate records.** Each gate result is an immutable, scoped `GateRunRef` (§66.1; FE-41): the planted-defect result,
   the honest-control result, the verifier and its trust root (three verifiers, three roots; DR-17), host scope, and
   evidence digests. `docs/delivery/gates/<gate>.md` is a generated current view and index over those runs, never the
   sole identity of the evidence across versions (EDR delivery clarifications). A
   gate that passes its planted defect is INC0 for the program (§0.1; ADR-008; B7; INV-VV-01).
6. **Kills are decisions with fallbacks.** A kill decision records Fired, NotFired or Pending against its §67 trigger.
   A dependent exit may accept Fired only once the named fallback's own acceptance has passed. The original gate verdict
   is kept beside the decision, and the record names the work the decision activates. A kill never deletes work; it
   narrows a claim.
7. **Owner rulings.** §69.1–§69.4 and `registries/owner_rulings.toml` (⟦own⟧) govern. The registry rendering lists
   blockers 02, 04, 15, 17, 18 and 19 with each bead, held artifact and effective default. `forl doctor --rulings`
   and conditional triggers read that record. The public branch remains resourced when no pilot is signed (FE-04).
8. **Human budgets (P-21).** Approver, reviewer, ceremony and sponsor time is budgeted in `registries/human_budget.toml`
   (⟦hbudget⟧). The approver line is 20 cards a day at 6 minutes, i.e. 2 hours per approver-day (PM-9; derived).
9. **Firewall.** No deliverable is blocked by a sibling. Every `INT-*` record cites the tracked lockfile (⟦intlint⟧).
   Changes to FrankenSim, franken_accounting or franken_mining are `UA-FORL-nn` asks routed through the owner (ADR-022).
10. **Calendar-bound work first (P-12; E030).** STB EP 724 must be archived before 2026-12-31 (absolute; the day
    count is derived when read). ⟦a_ep724⟧ is P0 on day one.
11. **Package order is a claim dependency, not a phase lock (EDR-11; FE-04).** The review's revision packages
    order claims, not work: the material contracts (R1) and the core of the claim fields (R5) and of
    `AuthorizeAndReserve` and the durability order (R6) come before the durable schema freeze (⟦ssfreeze⟧,
    ⟦c0freeze⟧); the physics and observation contracts (R2) and the economic objective (R3, `OwnerValue`) come before
    the first battery that depends on them; public data (R4: `ObservedPayload`, `UseGrant`) comes before any
    public-data validation claim; the delivery semantics (R7: `GateRunRef`, `ReceiptPredicate`, active-allocation
    WIP) apply now. A bead in a later package can start; its dependent claim waits for the earlier package's receipt.
    **DESIGN.**
12. **Expansion tracks are observed, never blocking (ADR-029; EDR-5, EDR-8).** Each track A01–A12 has one gate,
    G-XT-nn for track Ann (§66.10), and a first-deliverable bead (BD-358..BD-371) observed at the exit of its phase:
    G-XT-03's M1 arm at ⟦m1exit⟧; G-XT-09's certificate arm and G-XT-10 at ⟦m2exit⟧; G-XT-01, -02, -03 (M3 arm),
    -04 and -06 at ⟦m3exit⟧; G-XT-07, -08, -09 (atlas arm) and -11 at ⟦m4exit⟧; G-XT-05 and -12 at ⟦m5exit⟧. A
    failing or pending G-XT gate keeps its track in research and withholds only that track's claim. **DESIGN.**

### 70.3 WK0 — archive and registry lock

| Item | Content |
|---|---|
| Ships | ⟦snap00⟧ over ten corpora (B5 §4.2): 2011 EPA ICR; GHGRP Y/C/P/MM 2010–2023 plus EIP FOIA RY2024; TRI through RY2024; 2023 NEI; HIFLD Aug-2025 and EIA Atlas mirrors; CSB; DOE CESER SitReps; CEC Fuels Watch; StatCan legacy, ECCC 2021, DOE SPR, COA; STB EP 724. Owner packet (⟦own⟧). Registry-lock drafts (⟦lockadr⟧). Forecast skeleton and ≥ 10 registrations (⟦fcst_reg⟧). Pilot packet and OT review opened (⟦pilot⟧). Workspace with the week-1 compile receipt (⟦ws⟧) |
| Exit gate | ⟦wk0exit⟧ closes WK0 on G-DATA-SNAP-00 (10/10 corpora accounted for, reported as two counts: archived outside git, and `SOURCE_GONE` with the mirror tried; manifests and URLs committed; two durable copies on different media with one off-site (⟦arcdur⟧), re-hashed from a second machine by ⟦arcverify⟧) plus the delivery receipts in its §70.17 inventory |
| Kill → fallback | A dead URL → `SOURCE_GONE` plus a mirror attempt; never fabricate, never substitute |
| Crates created | types, registry, runtime, store, src, xtask (6) |
| Seats and classes | None. The archive serves Fenceline and the forecast ledger (DC-FCST in FORL's own ledger, gym lane only) |
| Refiner grounding | The corpora are what an analyst uses today to reconstruct a refinery from the outside: EIA capacity, EPA emissions and ICR responses, CSB incident reports |

### 70.4 M0 — public spine, integrity and two spikes

| Item | Content |
|---|---|
| Ships | G-SUB-RESOLVE with the FS leaf closure (⟦fsleaf⟧, ⟦resolve⟧) and the selected core closure, direct or F-TOOL (⟦coresel⟧); `forl-qty`, `forl-wire`, `forl-claim` with NL-1..8; C0 `StreamState` (width 8 with other/ash, `i128` cumulative, salts as trace accounts, TAN carried; FE-27, FE-31); `OriginVec`; reaction closure; the Rust 10⁵-step property test (⟦c0prop⟧); `forl-clock`; ingest of EIA-820/814, FRS, GHGRP, NEI, ICR, EDGAR, CER/ECCC/NPRI, Tier-A assays and the NRC FED-26 P0 event feed (⟦nrc⟧); crosswalk; site table with the publication guard and the observed unit-event monitor (⟦pubtab⟧); jurisdiction-aware registries; Warrant invariants, A2 tokens, OT boundary, signer custody; `forl-vv` with two-directional liveness; two spikes (⟦sp03⟧, ⟦spclar⟧); `forl-cli` |
| Exit gates | G-SUB-RESOLVE and INT-AS-001 (one asupersync id); G-M0-CROSSWALK (≥ 98% of 124 US CDU sites, i.e. ≥ 122; 100% Canadian; 0 float-ID corruption; against an independent census); G-M0-INTEGRITY (505, 506, 508, wrong catalogue 915, leaf perturbation, one id); G-M0-FIDELITY (≥ 90% blind plus reader parity); G-WAR-01/02; C0 cross-ISA replay; G-M0-FORECAST (≥ 10 timestamped uncalibrated registrations) |
| Kills → fallbacks | KILL-M0-1: blind < 80%, or two reviewers see no lift → public delivery narrows to fixtures; skip public UI; go to M1 gym and pilot outreach. 80–< 90% → repair and retest, or a scoped transition (FE-04). F-SPD: spike < 30 after one optimization cycle → 60-bin basis and 4-hourly step, claims needing 300 unclaimed (⟦spfspd⟧). BET-06 falsifier (median or mean > 100 ms per solve; 365 solves > 36.5 s) → dual simplex pulled forward (FE-18). ⟦fsleaf⟧ records a failed leaf closure → F-TOOL (⟦ftool⟧), selected at ⟦coresel⟧ |
| Crates and features | qty, wire, claim, basis, stream, balance, clock, ingest, crosswalk, public (site table), matdb (manifest, no assay), cli, vv, fsim-worker (parity), warrant (`invariants`), signer (`custody-proof`) (16) |
| Seats and classes | `decision_classes.toml` and `human_acts.toml` load with ceilings set by ADR (OPEN-OWN-11 default: one level lower for every SEV2 class). Canada rows at A2 + P only (OPEN-OWN-21). No seat yet |
| Refiner grounding | EIA-820 lists 130 sites, 124 with a CDU, 18.16 MMb/cd [as of the archived vintage]; a refining analyst recognises the site table as EIA capacity joined to EPA facility records, with each field labelled observed, reported or inferred |

**Spikes, both outside the workspace.** Spike A runs the L1 world end to end for half a day with real flash, tears,
allocation, observation and logs. It reports G-SP-03a, the rate predicate (≥ 300 hourly refinery-years per core-hour,
held, not waived), and G-SP-03b, the fork predicate (64 × 30-day forks in ≤ 5 s on 8 cores), separately. The fork predicate runs
on the Day clock by default: §24.9 and §66.4 derive that the hourly fork clause implies ≈ 473.4 (≥ 474 integral) refinery-years per
core-hour, so the two predicates are reported separately. The interim planning budget is 100 (FE-03). Spike B runs 365 solves of
a 500 × 1,500 LP, single-threaded, on each candidate cold backend: `fsci-opt` and `fmine-lp` (the FE-17 M1 backends)
and Clarabel 0.11.1 with QDLDL pinned explicitly, in scratch only. BET-06 is judged on the best admitted backend (§66.3). No production manifest links Clarabel until OPEN-OWN-17 is ruled (FE-17), and ⟦deny⟧ enforces this.

### 70.5 M1 — gym v0, the first claim, CVC and reconciliation

| Item | Content |
|---|---|
| Ships | Assays with contaminants and Wiehe compatibility; thermo bridge (one-host); L0 closed-flow development skeleton and evidence-admitted rungs, including offsites and utilities (amine, SWS, SRU/TGTU, fuel gas, H₂, steam, flare, cooling water, wastewater), reformer L2 Smith P/N/A, HT L1 lumped sulfur with `SRefractory` (FE-28; DR-X4-14); `forl-emissions` CO₂/SO₂ slice (ADR-023); tankage, CoA and OffSpecCase with no in-tank product cohorts (DR-02 default); C0 ledger with custody and internal-movement postings (unscored); plans with three-gap certificates and an independent checker; MX1 with IMP-1 per season; formula contracts; Rulebook; sealed worlds with `WorldIndex` axes (FE-05) and single-hazard importance sampling (DR-X4-18); season runner, DecisionCards with fixed forecast slots, standing orders, requirements, marks (market-observable only), IW-06 pool typing, IW-27 estimator (γ a discount factor, FE-32); BL casts; FOIL-2/3/4/7 (FOIL-1 refused until M4; FOIL-5/6 in the defective lane; FE-16); arena dev lane, sealed G-Q001 confirmation slice and the StudyDecl endpoint; the first claim (DR-11), then G-Q001; recon with the identifiability refusal (205); passports, `blame_gap`, H-000; archetype compiler, CVC, REVEALED-SLATE, Wave-1 hindcasts, ANCHOR-LIFT; Sightglass CLI plus minimal MCP, R2 seat verbs, entrant dev surface and out-of-process wake bridge; `forl-verify`; conformance; calibration scoring of the M0 forecasts |
| Exit gates | G-GYM-01/02/03/06/07; G-GYM-04's M1 market-mark admission arm (⟦marks⟧); G-SP-01..08; G-VV-RG2-01 (the phased M1 oracle subset; DR-23 withdrew "39/39 at M1"); G-M1-RECON (≥ 200 replicates; 90% intervals cover 85–95%; power ≥ 0.85); StudyDecl endpoint measured on the dev lane (DR-X3-10); G-SG-02..05 staged by installed surfaces; G-SG-01 (gym arm ≥ 36/40 with 0 hard violations and 0 out-of-class reads; surface arm ≥ 36/40); BET-07 (≥ 85% of nominal-90); G-MKT-01 (τ ≥ 0.8), -02, -03; G-REG-01; G-WAR-03; G-SUB-THERMO (M1 arm); G-SUB-OPT (100-case matrix readout); G-M1-HINDCAST-W1 (HCW1: ≥ 6/7 scored shocks within trough ±5 pp and half-life ±40%; EDR F-05); G-M1-REVEALED-SLATE; G-CVC-02, G-GYM-12, G-TANK-05/06, G-REG-05/06 and G-SG-09/10; **G-Q001** (α .01, power .90, ≥ 3 IMP-1 families, a negative control, two-half report, narrowed exit if fewer than three families can be powered). Observed, never blocking (§70.2 rule 12): G-XT-03's M1 arm (⟦xt03⟧) |
| Kills → fallbacks | KILL-GYM-PAIR (alias KILL-PAIR; paired/unpaired ratio < 20 for the named contrast class) → raise the MDE and re-register on a fresh ⟦arena⟧ confirmation block; KILL-CVC (Spearman lift ≤ 0) → crude valuation to M2-Pilot; KILL-MKT-01 (⟦bet07⟧: coverage < 75% after the regime amendment) → MX0 internal boards for the affected seasons; G-MKT-01 failure → no MX1 leaderboard (§66.4); KILL-M1-RECON (outside [80%, 97%]) → lead M2 with LP-gap and DecisionCards; KILL-M1-ARCH (≥ 3/7 Wave-1 misses; exactly 2 fails G-M1-HINDCAST-W1 without demotion) → `SyntheticOnly` and refit L1 cards; KILL-SG-ROBOT; KILL-SG-Q (G-SG-03 fails twice; FE-29) → verbs-only; KILL-VV-CEREMONY (< 50% green at M1 exit, or the LOC cap hit twice in one milestone; FE-11); KILL-SP-TRACT (> 2 units beyond L1 while G-SP-03a, G-SP-03b or G-SP-04 is unmet; decided at ⟦m1exit⟧) → freeze unit breadth until those gates pass |
| Crates and features | 34 crates (§70.12), with `forl-lab`'s observables slice (ADR-029; WP-M1-15); features `warrant/full`, `matdb/assay`, `public/archetype`, `public/recon`, `cli/surface`, `vv-m1` |
| Seats and classes | W1 Planning seats (§35), all in gym lane G. Real-company lanes stay A2 + P (OPEN-OWN-01 default (a)). DC-LAB exists in the gym only (⟦lab⟧) |
| Refiner grounding | The first claim is a planner's question: "should we swap this crude when a tank or the sulfur plant binds?" The giveaway lever is octane and RVP giveaway at the blender: 0.2 octane is worth about $70k/d (E081). Power is stated both ways: ≈ 0.7–1.7 refinery-years at dev .80/.05 and ≈ 1.30–3.26 at flagship .90/.01 (**TOY**, assumed σ; FE-25; C072) |

**Ordering inside M1.** The gym does not wait for the archetype compiler (DR-12). It runs on named synthetic worlds
(⟦synth⟧) and admits compiled archetypes when ready. The first claim (⟦claim1⟧) precedes G-Q001 (⟦q001⟧). A PADD 5
archetype that fails IMP-1 is swapped at M1 and moves to M3 with MX2 (DR-03). The DR-10 cost of one qualified
archetype is measured at M1 exit (⟦dr10⟧) and sizes M2′.

### 70.6 M2-PILOT — site shadow overlay (conditional)

| Item | Content |
|---|---|
| Ships | Data agreement; air-gapped no-egress deployment on read-only exports; snapshot import with tenant and wall sets (`PilotObserved`); `rcn0-parity`; two forward quarters pre-registered in tenancy; G-WAR-04 salts; G-WAR-05 for one FORL-ledger class (DC-FCST or DC-DQ) |
| Exit gates | G-DATA-01..03 (NDA, no-egress cyber review, 6–12-month snapshot); G-SEC-02 before production data intake (§63.9); G-M2P-PARITY (every delta explained); G-M2P-FINDING (attested finding or power-qualified honest null, §66.5); G-M2P-PROG (reuse cited in minutes); GRD-CONDUCT-01 at pilot grant issuance; G-WAR-04 (live-salt OC predicate in §66.5; shadow replays are separate diagnostics); G-WAR-05 conditional, with the six FE-15 steps as an intersection–union test (step 1: n_T = 80 for SEV1 and 408 for SEV2 at the default attempt budget K_max = 3, matching ⌈ln(0.05/3) / ln(1 − p)⌉ at p = 5% and 1%, with 59 and 299 the single-attempt values; derived check; lead ruling at EDR close) |
| Kills → fallbacks | Two power-qualified honest pilot nulls → KILL-M2-OVERLAY (gym and specialty diligence). No agreement → nothing is lost; M2-PUBLIC carries M2. G-WAR-05 Fail → stay A2 + P. BET-14a uses §3's six-month unsigned-grant condition after passing A2 shadow |
| Crates and features | recon `rcn0-parity`; deployment tooling only |
| Seats and classes | BET-14a covers FORL-ledger information classes only (FE-13). No A3/A4 outside FORL's ledger before M5. DC-LAB, DC-SCHED, and the DC-WO and DC-DQ CMMS request arms wait for BET-14b on a post-M2 write lane |
| Refiner grounding | The site sees its own planning-model case and reconciliation pack reproduced, with every delta explained, before any finding is claimed |

### 70.7 M2-PUBLIC (M2′) — specialty depth, hindcasts and a private board

| Item | Content |
|---|---|
| Ships | Three specialty archetypes (base oils, asphalt, solvent and anode coke) with IW-30 franchise state; RD conversion and reversion stress; fleet crosswalk as a public data product, not qualified worlds (DR-10 default); Wave-2 hindcasts; shared M2 entrant confirmation with fresh, disjoint, server-held blocks; a private board with a server-side seal (OPEN-OWN-12 default); credit, hedge and S&O formula and exposure fixtures only (FE-10); `forl-whatif` with twin-history tests; `forl-warrantd` dormant with `null` dispatch; the signer ceremony; G-FA prequalification closes |
| Exit gates | Required at ⟦m2exit⟧: G-GYM-04 (TOST equivalence inside [−m, +m] on adverse-state strata, §66.5); G-GYM-05 (one-sided exact 95% upper bound on per-campaign false promotions ≤ 2α over 400 independent dev campaigns at α = .05 (1,200 at α = .01), plus planted-effect power, §66.5); G-MKT-05; G-VV-RG2-06; G-SUB-THERMO (M2 arm); G-SUB-FA prequal; the M2 G-SR-TWIN arm; G-SG-05 re-run; G-SG-10 entrant confirmation and G-GYM-11 VOI (scoped). Observed at ⟦m2exit⟧, never blocking (FE-04; claims withheld until Pass under §66.5): G-M2PUB-HINDCAST (≥ 14/18 in band); G-M2PUB-SPEC (product-property oracles via user-table hooks); G-M2PUB-LEADER (foil and `dt/2`, `tol/10`, EOS exploitation audits clean); G-M2PUB-USE (≥ 2 external adopters; feeds §66.8); G-EMS-03 (archetype hindcast). Observed on the shared M2 branch, never blocking (§70.2 rule 12): G-XT-09's certificate arm (⟦xt09⟧) and G-XT-10 (⟦xt10⟧) |
| Kills → fallbacks | KILL-GYM-RLREF per §67.2 (an RL policy fails to beat BL-LP by its declared margin at equal compute on an Ops season) → deterministic LP and DecisionCard engine primary; RL moves to the annex. G-M2PUB-USE < 2 and no G-M2P-PROG → the §66.8 re-scope ADR before M3 spending |
| Crates and features | whatif, policy, warrantd (dormant), dispatch-null, geo-sa (5); arena `confirmation`; public `geo-sa`; signer `ceremony`; mcp `full` |
| Seats and classes | All seats in gym lane G; BET-04, BET-10 and BET-13 (ablation arm) measured here |
| Refiner grounding | A specialty refiner recognises its lifting problem: CoA batches, customer churn and the base-oil or asphalt slate, not a fuels LP |

**Shared M2 branch.** The shared M2 work packages (WP-M2-01, WP-M2-02 and WP-M2-06) carry the shared M2 producers.
⟦m2exit⟧ requires or observes each one as its §70.17 inventory lists (the `M2 shared` rows of the gate index), and
the track producers among them (WP-M2-06) are observed, never blocking (ADR-029). It also requires G-GYM-01:M2 (the `:m2_latency` arm, §35.12's M2 row: keyed nonzero latency laws on Ops batteries, L ≡ 0 elsewhere, the paired zero-latency diagnostic never ranked) with permitted verdict Pass. Its producer is BD-344.1, a child of BD-344 held in `br` (§72.2), so the generated index does not list it.

### 70.8 M3 — books, packs and MX2

| Item | Content |
|---|---|
| Ships | `forl-treasury` (LIFO/LCM, RIN subledger, ASC 815 hedges, financing) and the CFO/Controller seat (FE-26); title reconciliation with distinct owners in one tank (FE-10); FA production bridge; `refining-v1` packs after OPEN-OWN-02 and OPEN-OWN-04 with G-SUB-PACK re-run at production (FE-07); dual simplex only on a measured miss (DR-05); continuous MX2 and MX3s; two-site W2 test fixture (unscored); `ModelConditional` gating; TUI; search worker; HEFA and BTX cards |
| Exit gates | G-M3-FA (a sampled company-year certifies to the cent; on KILL-FA-01, the local C0 ledger evidence and a blocker list); G-M3-MATDB (after OPEN-OWN-02 and OPEN-OWN-04: 100% of redistribution-permitted manifests compile with the pinned `xtask matdb-pack`, 2/2 byte-identical); G-SUB-OPT re-run per backend; G-MKT-04 (≤ $0.10/bbl); G-ACC-01/02; G-GYM-08 (cost ≤ 10% of the campaign); G-WAR-06. Observed, never blocking (§70.2 rule 12): G-XT-01, G-XT-02, G-XT-03's M3 arm, G-XT-04 and G-XT-06 |
| Kills → fallbacks | KILL-M3-SOLVER → keep the admitted M1 backend: Clarabel only if OPEN-OWN-17 admitted it (FE-17, §67.2), else `fsci-opt`/`fmine-lp`. (B5 and meta's "Clarabel permanent" is superseded.) KILL-FA-01 → local C0 ledger labelled "no FA certification" |
| Crates and features | treasury, tui, search-worker, gymnasium, compile, voi (6; ADR-029); lab full protocol set; plan `rights-graph`; vv and baselines `challenge`; world `books`; opt `dual-simplex`; matdb `packs`; fa-bridge `production`; market MX2 |
| Seats and classes | CFO/Controller seat sees books and is scored on truth cash and marks (§31.1, §35.2); capital views are test slices. REV1 commercial classes stay at A2 through M4 (OPEN-OWN-11; DR-13) |
| Refiner grounding | The controller sees LIFO layers, RIN obligations and hedge designations reconcile to the cent against an external ledger |

### 70.9 M4 — scheduling, integrity and capital

| Item | Content |
|---|---|
| Ships | MILP crude, tank and blend scheduling (plan `scheduling`); `forl-integrity` (damage mechanisms, three-valued IOW, RBI with user-supplied API 581 tables) and IW-01 mechanism cards; FOIL-1 joins with turnaround mechanics (FE-16); marked Reliability seasons after the four FE-21 checks; `forl-capital` with an A1 CapitalAllocator workflow and the dev-lane scored sealed regime pilot (`gate_eligible=false`, FE-26); `forl-workforce` first slice (ADR-023) |
| Exit gates | G-M4-SCHED (Lee et al. Examples 1–4 [U: citation detail in §26], mass < 1e-9); G-TA-01/02 for IW-08; G-M4-CAP (≥ 5 historical capex or M&A hindcasts with temporal-cone certificates); G-CAP-01 (E065 decomposition on 20 seeded candidates); G-M4-CALIB-MECH (registration, resolution, proper scoring, the uncalibrated fallback; ADR-028), with G-M4-CALIB-CLAIM (a cluster-robust sequential interval for 80% coverage wholly inside [0.72, 0.88], on resolved intervals clustered by quarter over ≥ 24 resolved prospective quarters; §10.6) open and re-tested quarterly (⟦calib4c⟧); the four FE-21 checks; BET-19's M4 readout (⟦bet19⟧). Observed, never blocking (§70.2 rule 12): G-XT-07, G-XT-08, G-XT-09's atlas arm and G-XT-11 |
| Kills → fallbacks | KILL-M4-MILP (15-interval timeout) → rolling heuristic with a certified LP gap; SCIP/HiGHS offline oracles only. KILL-GYM-MARK → long raw seasons |
| Crates and features | integrity, capital, workforce (3); plan `scheduling`; world `workforce`; voi `fidelity`; gym and arena `coordination`; calib `transfer-atlas`; lab and contract `qualification` (ADR-029) |
| Seats and classes | CapitalAllocator A1 and scored on the M4 dev lane (`gate_eligible=false`). M5 confirmation-battery scoring follows G-M4-CAP, power and FE-21 qualification; Reliability seasons marked only after the four checks; M&A verbs carry the C106 ordinary-course guard and clean-team wall |
| Refiner grounding | A reliability engineer recognises RBI and IOW with the site's own API 581 tables; a planner recognises the crude-scheduling benchmark |

### 70.10 M5 — company board, regional market and authority at scale

| Item | Content |
|---|---|
| Ships | W2 whole-company board (`multi-site`; capital `scored` in batteries); MX3L behind KILL-GYM-W3 with conduct diagnostics, S0 tenant taint walls and `deployable = false` (P-22); trading verbs with CME Tag 50 and firm-wide aggregation (C098); dispatch file adapters only by owner ruling; BET-14b if a pilot write lane exists |
| Exit gates | G-M5-MARKET (closure-spike hindcasts with 0 arbitrage leaks); G-M5-MARKET's conduct arm G-MKT-07 (§47.6 controls on every MX3L battery version); G-M5-AUTH (0 unauthorized effects or wall breaches over 1,000 LabRuntime DPOR seeds on null dispatch, and per routed configuration before routing); G-M5-ADOPT (deployment-site and team counts, including the scoped band in §66.6); G-M5-W2 (BET-20). Observed, never blocking (§70.2 rule 12): G-XT-05 and G-XT-12 |
| Kills → fallbacks | BET-20 fails within two battery versions → agent seats advisory in W2; a registered mixed cast may be scored as a whole-company cast on a fresh block; KILL-GYM-SEAT (a rank band moves under an equal-value co-player swap; §67.2) → whole-company scoring only, no single-seat boards; KILL-M5-SCALE (the §67.2 below-band trigger) → single site plus regional benchmark |
| Crates and features | dispatch-{etrm-file, nomination-file, lims-req, cmms-req} as `forl-warrantd` features, and synth (ADR-029) (5); treasury, capital and flowsheet `frontier`; world `multi-site`, `regional-market`; capital `scored` |
| Seats and classes | Company seats (§33, §39). BET-14b: DC-LAB via the LIMS conduit, DC-SCHED as schedule-of-record, and DC-WO and DC-DQ CMMS requests via `cmms-req`, conditional on OPEN-OWN-01 option (c) and OT/cyber review (FE-13; DR-X5-14). DC-NOM-AFFIDAVIT stays Band B, sworn by an officer or designee (C108) |
| Refiner grounding | A supply-and-trading head sees a multi-site company run against a regional market with position limits as requirements and trade tags on every effect |

### 70.11 M6 — calibrate-down and the twin of record

| Item | Content |
|---|---|
| Ships | L2/L3 rungs behind per-unit admission (ADR-019), with an optional `l3-physics` worker once the owner records RECONV as met against a UA-FORL ask (Part VIII; [U]); calibrate-down with decision-oriented surrogate gating against phantom optima (C127; FE-24); the index-1 DAE lane; offline certification of an external agent |
| Exit gates | The M6 exit record (⟦m6exit⟧): G-M6-CALDOWN (L3 → L1 error < 1.5% at the B1 speed target, plus known-optima recovery on seeded planning benchmarks; C127); G-M6-REPLAY (C0 money and mass, C1 trajectories across versions); G-M6-EXT (≥ 1 external agent certified offline by `forl-verify`) |
| Kills → fallbacks | KILL-M6-L3 → calibrated L1/L2 authoritative; L3 and external simulators as offline oracles only (§67.2). BET-19 falsified by M5 → L3 stays calibration-only |
| Crates and features | none new; fsim-worker `l3-physics`; unitops L2/L3 rungs |

There is no seats or refiner-grounding row at this phase.

### 70.12 Dependency closure per milestone (FE-02)

A crate may depend only on its own or an earlier milestone's crates. §60.4 owns the creation schedule, phase features
and late named edges for all 75 crates (71 before ADR-029). ⟦milest⟧ builds each §60.4 row's closure alone.

### 70.13 Human and calendar dependencies

| Dependency | Needed by | Bead | Default if absent (fail-closed) |
|---|---|---|---|
| STB EP 724 archive | 2026-12-31 | ⟦a_ep724⟧ | escalate on 2026-12-24 with the gap list; never a partial manifest labelled complete |
| Owner packet delivered | before Commit 1 (P-02) | ⟦own⟧ | meta defaults as amended stay in force |
| Two external reviewers | KILL-M0-1 reviewer arm | ⟦revrec⟧ | The arm is observed at the M0 exit and stays Pending until both reviews arrive. G-M0-FIDELITY passes on parity and blind fidelity (§66.3) |
| Pilot NDA and sponsor | by about month 6 for an M2-Pilot (OPEN-OWN-03) | ⟦pilot⟧, ⟦p_agree⟧ | `p_pilot = 0`; M2-PUBLIC carries M2 |
| Signer ceremony and approvers | M2 rehearsal; the production ceremony after OPEN-OWN-19; G-WAR-04/05 | ⟦ceremony⟧, ⟦ceremprod⟧, ⟦p_war04⟧ | test keys only; A2 + P |
| C0 basis ruling | the `StreamState` freeze and durable C0 outputs | ⟦ssfreeze⟧, ⟦c0freeze⟧ | provisional basis in fixtures and development stores |
| Approver throughput | every A2 card | ⟦hbudget⟧ | 20 cards a day at 6 minutes per approver; above it, cards queue and the gym sizes salts down |
| Verification compute | every night | ⟦ci⟧ | 32 core-hours (OPEN-OWN-16 default); RG0 and RGR on every PR |
| Prospective quarters and denominators by lead class | G-M4-CALIB-CLAIM (the calibration-claim arm) | ⟦calib4c⟧ | forecasts stay `uncalibrated` on every consuming surface; no phase exit waits (ADR-028) |

### 70.14 Honest reach (B5 §9 as amended by the meta)

**HYPOTHESIS.** Six months gives WK0, M0 and the M1 core: the oracle subset, with no power claim before the StudyDecl
endpoint is measured. Twelve months gives M2′, or a pilot if one is signed by about month 6, and early M3.
Twenty-four months gives M3–M4 with M5 active. Autonomous live operation of a real refinery is outside this window and
outside policy: C118 (PARTIALLY_SUPPORTED) and E025 (FE-12).

**Derived check on G-M4-CALIB.** With ADR-018's calendar, M4 ends about 24 months after M0 starts. Forecasts first
registered in WK0 can have resolved at most about 8 distinct prospective quarters by then (24 months ÷ 3), and several
forecasts on one calendar quarter count once toward that span (within it, each resolved interval is a unit clustered by
quarter, §10.6). The ≥ 24 resolved quarters cannot be met prospectively at M4, or at M6
(about 12 quarters by 36 months). ADR-028 therefore splits the gate: the mechanics arm G-M4-CALIB-MECH (⟦calib4⟧) is an M4 exit item;
the calibration-claim arm G-M4-CALIB-CLAIM (⟦calib4c⟧) stays open, is re-tested each quarter and promotes when it passes; until then
every forecast-consuming surface uses §66.6's named `uncalibrated` fallback and says so. Hindcast quarters are never
counted as prospective, and calibration is never asserted from fewer quarters.

### 70.15 Delivery failure modes and their detectors

| Failure | Detector | Response |
|---|---|---|
| Tractability drift (E030): late-phase work crowds out M0/M1 gates | ⟦wip⟧ active-allocation share (EDR C13); BET-18 deadlock rule | warn and name the allocation; owner ADR on deadlock |
| Gate gaming (E031): gates that cannot fail | two-directional liveness (⟦live2⟧); close-reason lint (⟦beadpol⟧) | INC0 (§0.1; ADR-008); revoke the gate record; re-run |
| Ceremony: verification without catches | ⟦bet15⟧ and ⟦kvc⟧ | KILL-VV-CEREMONY |
| Calendar loss of public data | ⟦snap00⟧, ⟦arcverify⟧ | `SOURCE_GONE` plus mirror; never fabricate |
| Sibling dependence | ⟦intlint⟧; ADR-022 | `UA-FORL-nn` ask; named fallback (F-TOOL, fixture packs, local C0 ledger) |
| Scope justified by value-at-stake | ADR-021; P-23 review at every exit | strike the scope; value-at-stake is a prior, never a result |
| Human overload (approvers, reviewers) | ⟦hbudget⟧; `forl doctor` | queue cards; shrink salt volume; never auto-approve |
| A bead closes over an open blocker | ⟦beadpol⟧ | refused in CI |
| Claims outrun their phase | `forl-claims.json` rows carry phase and liveness; `gate_eligible = false` lanes | refused at gate (§65) |
| A closed bead read as a current qualification (EDR DL-04) | ⟦beadimp⟧ evaluates `ReceiptPredicate`s over scoped `GateRunRef`s, and ⟦m0exit⟧ depends on it directly; its seven replay scenarios. Per-scope execution instances are append-only scoped records keyed by scope digest, never new issues in the bead tracker (FE-41) | the claim stays withheld until a matching scoped run passes |
| A WP view reintroduces an optional-bead blocker (EDR DL-01) | ⟦beadimp⟧'s scenario replays through both the bead scheduler and the WP view | the WP edge is descriptive; the exit evaluates its bead predicate |

### 70.16 OPEN items minted here

| ID | Question | Fail-closed default |
|---|---|---|
| OPEN-DEL-01 | Which external timestamp authorities sign M0-FORECAST registrations? [U] | One canonical policy (EDR CD-22 item 6; §52): two independent RFC 3161 receipts, which G-M0-FORECAST counts. The named weaker fallback, one RFC 3161 token plus a public git commit hash, is labelled `timestamp_policy = SingleTsaPlusGit`, reported as weaker and never counted toward the two-receipt requirement. A git commit timestamp alone is never independent evidence of when content existed |
| OPEN-DEL-02 | Which durable store holds the WK0 archive? (Part VII's OPEN-DATA-03, owner-routed; ruling requested by 2026-12-15) | two independent operator-owned durable copies on different media, one off-site and neither on scratch storage (⟦arcdur⟧), both BLAKE3-verified from a second machine (⟦arcverify⟧); the repository keeps locators only; capture never waits on the ruling (lead ruling, FU-20); one `owner_rulings.toml` row keyed OPEN-DATA-03 with alias OPEN-DEL-02, and a duplicate row is refused (§69.2) |
| OPEN-DEL-03 | Who are the two external reviewers for KILL-M0-1's no-lift arm? | Record reviewer arm Pending when either review is missing. G-M0-FIDELITY uses parity and blind fidelity (§66.3) |
| OPEN-DEL-04 | **Closed by ADR-028.** G-M4-CALIB needs ≥ 24 resolved quarters, which cannot be prospective by M4 (§70.14) | the gate is split: G-M4-CALIB-MECH at M4 exit (⟦calib4⟧), G-M4-CALIB-CLAIM open and re-tested quarterly (⟦calib4c⟧), prospective quarters only |

Inherited items that delivery depends on: OPEN-PLAN-01 (G-SUB-OPT at M1 vs M3; default: the M1 matrix gates every scored
M1 planning claim and M3 re-runs it), OPEN-CLK-01 (same-tick classes; default: undeclared ties refuse 944, `event_order_ambiguous`),
OPEN-OWN-01..21 (§69).

### 70.17 Exit inventories (generated)

Each table lists the producers an exit bead depends on, plus the producers it observes, with the verdict permitted at
that exit (§70.2 rules 1 and 6). Where an entry also decides a kill, its trigger decision is separate from the producer’s gate or slice verdict. At a dependent exit, a Fired record must cite a passing named fallback. The scoped disposition of a `scoped` row is the gate's §66 Fail entry or the §67
fallback, named in the producer's acceptance. Tables are generated from the bead graph; an exit's isolated-build
receipt (⟦milest⟧) is attached at that exit.

{{EXITS}}

**Gate-to-producer index.** The index binds the gate keys in the bead sources to the phase and pinned producer.
The graph inventories above govern exit prerequisites, including observational and conditional edges. The registry
remains the source of the per-arm predicate, disposition and evidence contract. An unresolved or failed arm
holds its named claim unless its registered scoped disposition permits a narrower result. Aliases use §66.7.

{{GATE_INDEX}}

**Kill-to-decider index.** The decider runs or reconciles the §67.2 trigger measurements. Its WP phase shows when the decision becomes available. The register governs recurring checks. A dependent exit accepts Fired only with the named fallback passed (§70.2 rule 6). Use the exit inventory for whether Pending blocks.

{{KILL_INDEX}}

KILL-VV-COST is measured from WK0 by ⟦ci⟧ and binds from M1 (§67.2): its decision record reads NotFired or Pending
at WK0, and Fired, NotFired or Pending from M1. ⟦wk0exit⟧ records it at WK0. From M1 every exit (⟦m1exit⟧,
⟦m2exit⟧, ⟦m3exit⟧, ⟦m4exit⟧, ⟦m5exit⟧, ⟦m6exit⟧) records ⟦ci⟧'s latest KILL-VV-COST decision for its phase window,
and every exit from M0 records ⟦live2⟧'s current KILL-VV-FOOLED decision for its phase scope. These are exit terms,
not inventory producer rows (each decider is an ancestor of every exit that records it): a missing or Pending record
keeps the exit open naming the decider, and Fired is accepted only once the named fallback's own acceptance has
passed (§70.2 rule 6).

## 71. Work packages

### 71.1 Verdict table

| Item | Decision | Label | Basis |
|---|---|---|---|
| Identity | `WP-<M>-nn`, where M is WK0, M0 … M6; the M2 branches use the M2 prefix with the phase recorded per WP | **DESIGN** | ADR-007 (§0.8); §60.9 |
| Ownership | Each WP names the crates and features it creates or extends; a bead's phase comes from them (§70.2) | **DESIGN** | FE-04 |
| Prerequisites | Computed as the transitive reduction of the WP graph induced by bead edges; never hand-edited. They are a descriptive projection: there is no "all prerequisite WPs closed" readiness rule, and readiness and exits evaluate the exact bead `ReceiptPredicate` (EDR DL-01) | **DESIGN** | mining Part VI; FE-41 |
| Acceptance | A WP's status is derived, per scope, from its required members' receipt predicates (`AllOf`, `AnyOf`, `Observe`, `When`) and each named gate's scoped record (§70.2 rule 5). Optional continuations, owner-conditional beads and recurring observations (BD-255/256/258, BD-271/272, BD-287) never hold a WP or an exit (EDR DL-01) | **DESIGN** | B7; INV-VV-01; FE-41 |
| Exits | Each phase exit is its own WP, so that work depending on an ordinary M0 slice does not appear to wait for M0's exit | **DESIGN** | FE-04 |

### 71.2 Rules

1. Each bead has a write set: the crates, features and shared registry or document paths it changes. A WP's owner
   set is the union of its beads' write sets and is listed in its header, so §70.2's phase derivation, WIP accounting
   and milestone closure read the real owners. ⟦beadimp⟧ refuses a bead whose change falls outside its WP's owner set.
   Tests and fixtures in `forl-vv` are the one standing exception, and that exception never grants permission to
   change the production crate under test. Domain work stays in its production crate; a header is amended, never the
   code moved (EDR DL-02).
2. A WP never spans phases. Work that does is split, and the later part is its own WP.
3. Exempt work (outreach, archive, forecast, blind-vintage) sits in ordinary WPs and is labelled per bead.
4. Gates resolve to §66 plus its explicit delegation of the G-VV tier gates to §64.5; kills to §67, bets to §3 (and §67.4),
   ruling ids to §69 and refusals to §60.9. WP, acceptance and exit tables use canonical ids; local evidence is named
   by its producer bead or receipt path. L-GATE (⟦vv⟧) checks every canonical gate or phase arm against a phase-eligible producer in `gate=` or a named scoped disposition. Each §67.2 kill has a `kill=` decider in the bead DSL that runs or reconciles its trigger measurement at or before the registered phase. The decider records Fired, NotFired or Pending (§70.2 rule 6). The source check enforces coverage, acceptance naming and phase eligibility. Cited-only rows remain fail-closed. Each exit carries the producer edges below. L-PRED binds acceptance to the registry predicate and digest and detects local threshold overrides. This Part schedules the predicates.
5. M3–M6 WPs hold epic beads. Each is split into beads of one week or less at the preceding phase's exit, under the
   rules of §72.2, before any of its work is claimed.

### 71.3 The work-package table

{{WP_TABLE}}

## 72. The first beads (BD-001 …) with dependencies

### 72.1 Verdict table

| Item | Decision | Label |
|---|---|---|
| Count | {{NBEADS}} beads; WK0 {{COUNT_WK0}}, M0 {{COUNT_M0}}, M1 {{COUNT_M1}}; M2 {{COUNT_M2}} shared, {{COUNT_M2-PILOT}} pilot and {{COUNT_M2-PUBLIC}} public; M3–M6 epics | **DESIGN** |
| Order | Every dependency is listed earlier in the tables and is in the same or an earlier phase, so table order is a topological order and `br ready` is non-empty from day one. BD ids are pinned and never renumbered: beads added in review (BD-280 onward) sit at their table position | **DESIGN** (verified by the generator) |
| Content | Each bead names what it builds, an acceptance test with a planted defect where it gates, and a logging profile | **DESIGN** |
| Day one | {{NROOTS}} roots, led by the owner packet (BD-001), the ten archive captures (BD-003..BD-012; EP 724 and CSB first) and the archive-store ruling (BD-002); the workspace skeleton (BD-021) follows the packet's delivery (P-02) | **DESIGN** |

### 72.2 Bead rules

1. **Self-contained.** A bead's description is its table row, its WP header and the plan sections it cites. The
   WP header's `Plan sections:` identifies the home sections. Every bead inherits them and can cite more specific
   clauses when needed. A new agent can start it without reading another bead.
2. **One acceptance entry point, runnable.** The acceptance cell names one entry point and its threshold. It is
   one named entry point, not one test case: it reports each arm, scope and denominator separately and never folds
   partial success into one aggregate green result (EDR delivery clarifications). Gate beads name the
   planted defect that must fail and the honest control that must pass, either in the cell or by a liveness pointer
   to the defining paragraph or §64.5 arm. Use [U] when neither is defined. For each `gate=` key the generator appends
   `Produces G-X (§66.n predicate)` with its full arm and governing section. §66 delegates tier predicates to
   §64.5. Named evidence keys cite their own predicate sections. The registered predicate governs under L-PRED
   (§71.2 rule 4) and the cell can add fixtures and controls. For every `kill=` key the generator appends
   `Decides KILL-X (§67.2 trigger)`. On an epic the last child retains the trigger and decision receipt.
3. **Close with evidence.** A close cites `evidence/<bead>/`, the test name and the output digest. Generic close
   reasons are refused (⟦beadpol⟧). No bead closes over an open blocker. Unless the cell names another target, run
   `cargo test -p <crate> --test bd_nnn` in the first owner crate the bead changes, or in `forl-vv` for gate tests
   once that slice exists. Store planted and honest fixtures under `tests/fixtures/bd_nnn/`. Archive, human and
   other non-Rust closes cite the named evidence check, adjudication or receipt verifier. ⟦beadpol⟧ verifies the
   test or evidence check and its digest at the close commit, and on its first run re-verifies every close made
   before it existed (a digest that does not reproduce is a finding, never an edit). Closing a bead records that its implementation is done.
   It never records a current qualification: a gate bead's results are immutable, scoped `GateRunRef`s (gate,
   predicate digest, arm, scope and configuration digest, input receipts, window, revision; §66.1), and readiness and
   exits test the required `ReceiptPredicate`, never an issue's closed status (EDR DL-04).
4. **Refusals are outcomes.** A bead whose test ends in a typed refusal, where a refusal is the specified behaviour,
   passes. A bead that clamps, defaults or fabricates to avoid a refusal fails (P-11).
5. **Labels.** `phase:<id>`, `wp:<id>`, `crate:<name>` for each owner crate, `exempt:<kind>` and
   `conditional:<trigger>` where they apply. ⟦beadimp⟧ sets them.
6. **Conditional beads** declare a trigger, the bead that produces the trigger evidence, and the event that decides it
   (table below). A resolved negative trigger yields an evidenced NotTriggered close for that scope. A pending trigger
   holds the bead, and the ready-set selector does not offer it. A later positive trigger opens a matching new scope.
   The choice is explicit: one issue per BD id carries append-only execution instances, one per scope (a routed
   configuration, an M4 or M5 readout, a quarter, a pilot scope), each a scoped record keyed by scope digest, never a
   new issue. A new scope never rewrites the NotTriggered record of an earlier one, and re-import stays idempotent
   without collapsing scopes (EDR DL-04).
   ⟦beadimp⟧ replays the branch scenarios (direct and F-TOOL toolchains, owner defaults, a signed pilot and no pilot)
   against the §70.17 exits and lints each acceptance prerequisite against the graph or a declared external receipt;
   record each input's producer in the bead DSL with a `P` line. This includes every population family a gate scores,
   card or oracle it checks, registry or receipt it reads and surface it drives. Use the §60.7 registry owners,
   ⟦oracreg⟧ for registered oracles and the owner of the fixture for any local check. The generator requires each
   declared producer or named prerequisite to be an ancestor or a declared trigger producer.

{{CONDS}}

7. **Epics.** Beads titled EPIC are split before work starts. The split keeps the epic's acceptance as the
   acceptance of its last child. The last child blocks, directly or through its siblings, on every sibling, and
   every bead that depends on the epic also blocks on its last child. ⟦beadimp⟧'s importer derives those consumer
   edges (§72.4 pass 2) and checks the sibling cover, because in `br` an epic cannot block on its own children (a
   blocked parent passes its state down to them).
8. **Budgets.** Every job a bead runs declares cores, memory and wall time (spine §6); an undeclared budget refuses
   919. Bulk working bytes go under `$BIG_SCRATCH` or `$BUILD_SSD`; a scratch path cannot count as a durable
   archive copy (rule 9, BD-002). No bead hardcodes a volume path.
9. **The ARCHIVE pattern** (all WK0 corpus capture beads, §49.7 arm 00a). Use the corpus `url` and
   `api_or_download_route` in `planning/research/R5_public_data_catalog.csv` (Appendix I) with the scope in its
   §49.7 row and acceptance cell. Write content-addressed files and a checksum manifest (count, bytes and BLAKE3
   per object) to an operator-owned intake outside `$BIG_SCRATCH` and `$BUILD_SSD`. Record its absolute locator
   and one §49.7 `ArchiveSnapshot` row per snapshot in `registries/archive_snapshots.toml`. A dead URL logs
   `SOURCE_GONE` plus the mirror tried. Capture can start before the store ruling (FU-20). ⟦arcdur⟧ depends on the
   captures and ⟦arcstore⟧ and owns the durable copies and re-hash (arm 00b). Never substitute or fabricate a file.
   Store the publisher's terms page as `terms_snapshot`, record its BLAKE3 digest, and link the Appendix I `SRC:`
   row and D10-v2 Rights cell until the same id is in `registries/sources.toml`. BD-013 refuses a corpus missing
   its terms snapshot or rights link (§49.7 arm 00a).
10. **No personal data in beads.** People appear by role; outreach logs keep roles and UTC only.

**Bead-level edges held in `br` only.** These P1, P2, P2R, P3 and P3R blocking edges are in `br` but in no §72.7
"Depends on" cell. Each points from a bead to one in a work package listed later, to a later row of its own work
package, or to a stage-2 child, so listing it there would break the §72.1 order (every dependency is listed earlier).
In the first group the later work package already depends on the earlier one, so no reordering could hold the edge.
- Against the work-package order and its existing dependencies: BD-042, BD-050, BD-058, BD-281, BD-290, BD-291,
  BD-294 and BD-295 → BD-086; BD-295 → BD-099; BD-049 → BD-062; BD-304 → BD-159; BD-177 and BD-181 → BD-183;
  BD-136, BD-168, BD-177, BD-178, BD-181 and BD-182 → BD-184; BD-124 → BD-354.
- Against the work-package order: BD-072, BD-078, BD-084, BD-085, BD-292, BD-297 and BD-316 → BD-086;
  BD-059 → BD-083; BD-144 and BD-179 → BD-354.
- Against the row order inside one work package (the blocker's row is listed later): BD-063 and BD-064 → BD-345
  (WP-M0-05); BD-088 → BD-093 (WP-M0-08); BD-373 → BD-162 (WP-M1-08).
- To a stage-2 child of a split epic (the child, not the epic, is the prerequisite, and children have no §72.7 row):
  BD-313 → BD-188.1, and the edge from each bead that depends on a split epic to that epic's last child (rule 7); for
  a split task bead (P3, P3R), the edge from the plan bead to each of its children, for example BD-224 → BD-224.1 and
  BD-224.2.

`br` is the authority for these edges, and a re-import (§72.4 pass 2) keeps them. The §72.7 rows show the subset that
follows the §72.1 order, and §72.5 counts that subset. Beyond the stage-2 edges in the last group, an edge whose
source is a child bead (BD-nnn.k, created by a split) is held in `br` only and is listed nowhere, because §72.7 has
rows for parent beads only; examples are BD-253.2 → BD-226, BD-339, BD-085; BD-254.2 → BD-051, BD-196; BD-258.1 →
BD-376; BD-258.2 → BD-376, BD-282; BD-341.2 → BD-151; BD-183.1 → BD-164.1; and, from P3R, BD-344.1 → BD-344, BD-170,
BD-159, BD-140; BD-264.1 → BD-237; and, from X2 (X2-L2), BD-073.1 → BD-067; each of BD-333.1–BD-333.4 → BD-333's prerequisites. The P3R edges into the WP-M2-02
child BD-344.1 (BD-227 → BD-344.1, BD-242 → BD-344.1) are held the same way, because children have no §72.7 row.

### 72.3 Logging profiles

Every bead names one or more profiles. All logs are JSONL under `evidence/<bead>/`, small text only, with SHA-256 or
BLAKE3 digests of anything larger.

| Profile | Required fields |
|---|---|
| `e2e` | `ts_utc`, `bead`, `test`, `step`, input digests, output digest, exit code, refusal code if any, duration, host triple and scope |
| `refusal` | code, key, class, exit, owner crate, typed `fix`, subcase, the input that triggered it |
| `receipt` | a `forl.receipt.v1` record: tool versions, toolchain, lockfile digest, job budget, inputs, outputs |
| `gate` | gate id, planted-defect result, honest-control result, verifier id and trust root, host scope, record path |
| `archive` | corpus id, URL, UTC, HTTP status, bytes, BLAKE3, copy locations, `SOURCE_GONE` and mirror rows |
| `ingest` | source row, vintage, licence class, rows read, rows refused by code, totals reconciled |
| `perf` | cores, memory, wall time, refinery-years per core-hour or solves per second, percentile table |
| `seal` | seal digest, seed-root custody location (never the secret), leakage probe results |
| `authority` | decision class, lane, token digest, effect digest, refusal or grant, human act by role |
| `study` | `DesignId`, `BatteryId`, `StudyDecl` digest, MDE, α, power, estimate with CI, pairing ratio |
| `forecast` | registration id, timestamp token digest, commit hash, resolution source, score when resolved |
| `human` | role, act, UTC, artefact digest; no personal names |
| `wip` | ISO week, allocation-log source, share on active allocation per kind and any declared combination (§70.2 rule 2), warning or kill state; diagnostic columns: closes, ahead closes, exempt closes |

### 72.4 Importing into `br`

`br` generates its own ids (`br-<slug>-<hash>`), so the BD number travels as the external reference and the slug.
Until ⟦beadimp⟧ exists, a bootstrap import follows this contract (a shell `read` loop is not enough: tab splitting
collapses empty fields, and a re-run appends duplicate id mappings).

```text
Bootstrap import contract
1. Parse the §72.7 Markdown rows and WP headers into structured records. Keep empty dependency lists, acceptance,
   logging profile, owner crates, labels and the conditional trigger metadata (§72.2 rule 6).
2. Validate before touching the database: BD ids unique, zero unknown edges, the default roots equal §72.6.
3. Pass 1: look each BD id up by external ref; reject an ambiguous match; create or update exactly one issue per BD
   (`br create ... --external-ref BD-nnn`, labels phase/wp/crate/exempt/conditional).
4. Pass 2: resolve both endpoints through that unique map and reconcile the hard edges (`br dep add`).
5. Keep a conditional bead with an unresolved trigger held until its trigger evidence permits activation.
6. Abort on any command failure or empty id; the whole import is safe to re-run after an interruption.
Acceptance: every external ref and edge verified; the default ready set equals §72.6; an interrupted and resumed
import leaves zero duplicate and zero missing issues.
```

### 72.5 Graph facts

{{GRAPH}}

{{PHASE_COUNTS}}

A phase range counts every bead of the phase; the §70.17 inventory, not this table, says which ones the exit needs.
In M3, BD-247, BD-254–BD-256, BD-258, BD-355 and BD-356 are M3 beads but not exit prerequisites, and the track
producers BD-358, BD-359, BD-361, BD-363 and BD-370 are observed.

The longest chain runs through the M1 exit (BD-213), the M2 exit and the treasury and FA beads of M3 to the M6 exit.
No outside party sits on it: adoption (⟦adopt⟧), the M2′ public-depth gates and the pilot are observed by ⟦m2exit⟧,
not required, and the §66.8 spending decision is recorded there either way.

### 72.6 Day-one ready set

{{READY}}

On day one these {{NROOTS}} beads can start in parallel; the ten archive captures are among them and wait on no
decision (§49.7). The first wave behind them is the durable-store copy (⟦arcdur⟧, behind the captures and BD-002), and
the workspace skeleton (BD-021) and registry-lock drafts (BD-020) behind the owner packet (BD-001); the workspace
lints and the FS leaf receipt follow BD-021.

### 72.7 Bead tables by work package

{{BEAD_TABLES}}

```text
DRAFTER NOTES — D14, plan_parts/14_partXI.md (Part XI §70–§72)

Generation. The bead tables, the WP prerequisite column, counts, graph facts, the §70.17 exit inventories and the
§72.2 trigger table are generated from a bead list by a script that refuses unknown dependencies, duplicate keys or
ids, forward references, backward-phase edges, unknown bead references and an acceptance that requires a non-ancestor.
BD ids are pinned in the source and never renumbered. Result: {{NBEADS}} beads, {{NEDGES}} edges, {{NWPS}} WPs, {{NROOTS}} roots, longest chain {{CHAIN}}.

Conflicts and how they were resolved.
1. B5 §7.1 hard phase lock (REF-507) vs FE-04/DR-23: lock retired; WIP budget (§70.2) implemented as an amendment of
   B7's G-VV-RGR-08 rather than a new guard id. BET-18 per FE-29: kill = > 14-day deadlock; > 25% = warning.
2. Meta §6 OPEN-OWN-17 default "admit Clarabel at M0 Commit 1" vs FE-17: FE-17 wins. Spike in scratch; production
   manifests cannot link Clarabel until ruled (⟦deny⟧, ⟦opt⟧). KILL-M3-SOLVER's "Clarabel permanent" (B5, meta
   §4) becomes "keep the admitted M1 backend".
3. Meta §6 "items 2, 3, 15, 17, 18 block durable output" vs FE-17 (02, 04, 15, 17, 18, 19; not 03): FE-17 used.
4. B5/meta GATE-ROBOT-01, B2 GATE-GYM-09 and B4 GATE-SG-01: one gate with two arms (FE-03), canonical id G-SG-01
   with aliases G-ROBOT-01 and G-GYM-09, matching §66. Surface-arm pass mark ≥ 36/40 is B4's. Other ids aligned to
   §66: G-SUB-OPT (alias G-OPT), G-M3-FA, G-M3-MATDB, KILL-GYM-RLREF (alias KILL-RLREF).
5. B5 GATE-M0-INTEGRITY codes (tamper→REF-505, missing→REF-502, Tier-C→REF-305) mapped to FORL §60.9 codes: 505,
   506, 508, plus 915 for a wrong catalogue (FE-06; round 1 corrected an earlier 513).
6. B5 GATE-M1-ORACLES "39/39 at M1" withdrawn by DR-23; the M1 gate is the phased subset G-VV-RG2-01.
7. Forecast ledger: FE-03 puts calibration scoring at M1. Followed D12 (§60.3): M0-FORECAST registrations live in
   forl-claim + forl-store; forl-calib is created at M1. Crate counts follow §60.4 (6/16/33/5/4/3/4/0 = 71).
8. B5 M2′ "in-house dual simplex prototype vs HiGHS" dropped: dual simplex only on a measured miss (DR-05), HiGHS
   only as an offline oracle (C solvers banned, §60.5 L-5).
9. B5 M2′ "full PADD 1–5 + CA fleet archetypes" narrowed by the DR-10 default: fleet crosswalk is a data product,
   M2′ qualifies a few deep archetypes plus specialty; DR-10 cost measured at M1 exit.
10. GATE-SP-03 fork predicate (now G-SP-03b): follows the lead's ruling on D6 (forks on the Day clock by default; rate and fork
    predicates reported separately).
11. fmine-recon pin: follows the lead's ruling on D6 (a99a6ecc with provenance; D12 adds the FD row). D12's §60.5 L-7
    text still shows 7ccdef62 at the time of drafting (since corrected: L-7 pins fmine-recon@a99a6eccb5, FD-15).
12. G-M4-CALIB (B5) needs ≥ 24 resolved quarters; impossible prospectively by M4 under ADR-018 (derived, §70.14).
    OPEN-DEL-04 was minted fail-closed and is now closed by ADR-028 (mechanics arm at M4 exit; claim arm open).
13. M2 G-WAR-05 in B4 says "forl-warrantd created"; here warrantd is created dormant at M2 regardless of the pilot
    (R1 §1.3, §60.4) and G-WAR-05 depends on it.
14. Lead rulings applied: OPEN-OWN-17 cost in §69.4 (no QP: equality-constrained WLS only; RCN0 inequality
    arm waits; fsci-opt latency risk); eight disclosed-L0 families including polymerization; BET-14b under
    OPEN-OWN-01 option (c); recon refusal 205 per §60.9.

New IDs minted (all in §70–§72).
- WP-WK0-01..03, WP-M0-01..11, WP-M1-01..14, WP-M2-01..05, WP-M3-01..04, WP-M4-01..05, WP-M5-01..03, WP-M6-01..02.
- BD-001..{{LASTBD}}.
- INT-FS-001 is withdrawn (round 1, R1-cod_1-01): the FS leaf closure is ⟦fsleaf⟧'s receipt, not a gate id.
- OPEN-DEL-01..04 (§70.16); OPEN-DEL-04 closed by ADR-028.
- Logging profile names (§72.3) and labels `exempt:*`, `conditional:*` are conventions, not ids.
No new refusal codes, gates, kills or bets. ADR numbers for the registry-lock drafts are left to the lead.

Round-1 integration (R1-cod_1, 2026-11-28). Nine beads added (BD-280 WK0 exit, BD-281 core-closure selection, BD-282
C0 freeze after OPEN-OWN-18, BD-283 M1 fork engine, BD-284 G-MKT-05, BD-285 G-SUB-THERMO M2 arm, BD-286 production
signer ceremony after OPEN-OWN-19, BD-287 G-M4-CALIB claim arm, BD-288 M6 exit). BD-242 no longer depends on the M2′
beads or the pilot; it observes them (lead ruling on R1-cod_1-04). Refusal codes aligned to §60.9 (919, 915, 922–924,
931–934, 941–944, 208, 209, 211). Disposition: planning/reviews/R1_cod_1_DISPOSITION.md.

Round-1 cross-part sweep (2026-11-28). FU-20 (lead ruling): the ten capture beads BD-003..BD-012 no longer depend on
BD-002; capture writes content-addressed files and a checksum manifest to the archive directory, and the new BD-289
copies them into the named durable stores (depends on the captures and BD-002); BD-013 now depends on BD-289. BD-002
retitled to the OPEN-DATA-03 ruling or its default. Also: SEV-0 → INC0 (R1-cc_1-21); INV-WAR-3 arm at M1 and
unpadded INV-WAR ids (§66.3); G-M4-CALIB-MECH/-CLAIM ids (§66.6); BD-160 acceptance per §10.4. Disposition:
planning/reviews/R1_SWEEP.md.

Assumed cross-references: §12 (imported claims), §15 (assays), §17 (specialty oracles list), §19 (emissions), §20
(tankage, custody bases), §26 (G-SUB-OPT, Lee et al. citation), §35 (seats), §55 (thermo bridge), §57–§63 (Part IX,
read as drafted by D12), §59.2 (F-TOOL slices), §60.3–§60.5, §60.8–§60.9 (crate table, closure, lints, LOC, refusal
registry), §65 (claims registry), §66 (gate register), §67 (kill register), §69 (owner packet). Gate-record beads bind the canonical §66 or delegated §64.5 predicate; local acceptance adds fixture and receipt detail.

[U] items: FS leaf closure on nightly-2026-08-31 until run; RP 755 clause; Lee et al. citation
detail; specialty oracle list; G-FA 3,000-entry budget; the generic_const_exprs upstream source.
```
