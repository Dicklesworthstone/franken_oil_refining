# PART XI — DELIVERY

This Part turns Parts II–X into dated-by-gate work. §70 defines the phases by their exit gates, with what each ships,
what kills it and the fallback named in advance. §71 groups the work into packages owned by crates. §72 lists the
first 377 beads, ordered so that `br ready` returns useful work on day one and every later bead becomes ready
only when the slice it needs exists. Nothing here is a month. ADR-018's calendar is for staffing only.

| § | Question | Answer | Label | Basis |
|---|---|---|---|---|
| 70 | What does each phase ship, and what lets it end? | WK0 and M0–M6 end on gate records, never on dates. Every kill has a fallback named before the work starts. There is no phase lock: a WIP budget on active allocation (agent-hours and compute over a rolling 7-day window; warning above 15%) to work two or more phases ahead takes its place. The EDR package order is a claim dependency, never a phase lock | **DESIGN** | meta §4; ADR-018; FE-03, FE-04, FE-29, FE-41; DR-23; EDR C13, EDR-11 |
| 71 | How is the work packaged? | 52 work packages (`WP-<M>-nn`), each owned by named crates and features, each closing on named gates. WP prerequisites are derived from the bead graph, never hand-written | **DESIGN** | R1 §1.3; §60.4; mining Part VI |
| 72 | What are the first beads? | 377 self-contained beads, 1265 edges, 18 day-one roots, a longest chain of 54. Each bead has an acceptance test and a logging profile; WK0–M2 beads are granular, M3–M6 are epics split at the preceding exit | **DESIGN** | meta §8 P-01..P-25; IW §4–§5 |

## 70. Phases WK0, M0–M6 (ships, gates, kills, fallbacks)

### 70.1 Verdict table

The calendar column is ADR-018's indicative staffing calendar. It is not a gate and nothing waits on it. Every
threshold below is a **TARGET** unless marked otherwise; gates use R1's `G-` spelling, with the spine's `GATE-`
spelling as alias (ADR-006 and ADR-007, §0.8; §60.9).

| Phase | Calendar (staffing only) | Ships | Exit gates | Kill → fallback | Beads |
|---|---|---|---|---|---|
| WK0 | weeks 0–2 | Ten vulnerable corpora archived to a named durable store; owner packet; registry-lock drafts; forecast-ledger skeleton; pilot NDA and OT review opened; workspace skeleton with the toolchain receipt | G-DATA-SNAP-00 and the WK0 exit record (BD-280) | Dead URL → `SOURCE_GONE` plus mirror; never fabricate | BD-001–BD-038, BD-280, BD-289, BD-342, BD-375 |
| M0 | ≈ months 0–2 | One-id asupersync 0.7 core; Cx-free kernels; C0 `StreamState`; integrity guards; M0 crosswalk, site table and observed unit-event monitor; licence firewall; M0-FORECAST; Warrant invariants and signer custody; two spikes; the Rust C0 property test | G-SUB-RESOLVE; G-M0-CROSSWALK; G-M0-INTEGRITY; G-M0-FIDELITY; G-WAR-01/02; C0 cross-ISA replay; G-M0-FORECAST | KILL-M0-1 → public delivery narrows to fixtures; spike < 30 → F-SPD (60-bin basis, 4-hourly step) | BD-039–BD-104, BD-281, BD-290–BD-297, BD-312, BD-316–BD-317, BD-325, BD-345, BD-348, BD-352–BD-353, BD-376 |
| M1 | ≈ 2–6 | L1 world with offsites and utilities; gym v0 on named synthetic worlds, then IMP-1-admitted archetypes; BL casts; FOIL-2/3/4/7; MX1; RFS arithmetic; formula contracts (H-B6-D1); first claim, then G-Q001; CVC with REVEALED-SLATE; IW-07 giveaway; known-answer reconciliation; Wave-1 hindcasts; CLI plus minimal MCP; ANCHOR-LIFT | G-GYM-01/02/03/06/07; G-SP-01..08; G-VV-RG2-01 (M1 subset); G-M1-RECON; StudyDecl endpoint measured; G-SG-02..05 (staged); G-SG-01; BET-07; G-MKT-01..03; G-REG-01; G-SUB-OPT; **G-Q001 (M1 exit)** | KILL-PAIR → raise the MDE; KILL-CVC → crude valuation to M2-Pilot; KILL-MKT-01 → MX0 internal boards; KILL-M1-RECON → lead M2 with LP-gap cards; KILL-M1-ARCH → `SyntheticOnly`; KILL-SG-ROBOT; KILL-SG-Q → verbs-only; KILL-VV-CEREMONY; KILL-SP-TRACT (BD-213) → freeze unit breadth | BD-105–BD-213, BD-282–BD-283, BD-298–BD-311, BD-313, BD-318–BD-322, BD-324, BD-326–BD-327, BD-339–BD-341, BD-343–BD-344, BD-349, BD-354, BD-360, BD-372–BD-373, BD-377 |
| M2-PILOT (conditional) | ≈ 6–12 | Air-gapped read-only overlay; RCN0 parity; two forward quarters pre-registered; G-WAR-05 for FORL-ledger classes only | G-DATA-01..03; G-M2P-PARITY; G-M2P-FINDING; G-M2P-PROG; G-WAR-04; G-WAR-05 (conditional) | Two nulls → KILL-M2-OVERLAY (gym and specialty diligence); no agreement → M2-PUBLIC carries M2 alone | BD-228–BD-235, BD-331 |
| M2-PUBLIC (M2′) | ≈ 6–12 | Three specialty archetypes with IW-30 state; RD stress; Wave-2 hindcasts; private board with a server-side seal; fleet crosswalk as data; shared M2 confirmation lane; credit, hedge and S&O fixtures; G-FA prequal closes | Required at BD-242: G-GYM-04/05, G-MKT-05, G-VV-RG2-06, G-SUB-THERMO (M2 arm), G-GYM-11 and G-SG-10 (scoped). Observed, never blocking (FE-04): G-M2PUB-HINDCAST/-SPEC/-LEADER/-USE and G-EMS-03 | KILL-GYM-RLREF → deterministic engine primary, RL to the annex; no external use → §66.8 re-scope before M3 spending | BD-236–BD-241, BD-332, BD-374 (shared M2: BD-214–BD-227, BD-242, BD-284–BD-286, BD-328–BD-330, BD-338, BD-350, BD-366–BD-367) |
| M3 | ≈ 12–18 | FA production bridge; treasury and the CFO/Controller seat; title reconciliation; continuous MX2/MX3s; `refining-v1` packs once OPEN-OWN-02 and OPEN-OWN-04 are ruled; simplex only on a measured miss; two-site W2 fixture (unscored); `ModelConditional` gating; TUI | G-M3-FA; G-M3-MATDB; G-SUB-OPT re-run; G-MKT-04; G-ACC-01/02; G-GYM-08; G-WAR-06 | KILL-M3-SOLVER → keep the admitted M1 backend; KILL-FA-01 → local C0 ledger labelled "no FA certification" | BD-243–BD-259, BD-333, BD-355–BD-356, BD-358–BD-359, BD-361, BD-363, BD-370 |
| M4 | ≈ 18–24 | MILP scheduling; `forl-integrity` (RBI with user tables, IOW, IW-01 mechanism cards); FOIL-1; marked Reliability seasons after the four checks; `forl-capital` with the A1 CapitalAllocator workflow and dev-lane power pilot (`gate_eligible=false`); `forl-workforce` first slice | G-M4-SCHED; G-TA-01/02; G-M4-CAP; G-CAP-01; G-M4-CALIB-MECH (ADR-028); the four FE-21 checks | KILL-M4-MILP → rolling heuristic with a certified LP gap; KILL-GYM-MARK → long raw seasons | BD-260–BD-268, BD-287, BD-314–BD-315, BD-323, BD-334, BD-346–BD-347, BD-351, BD-364–BD-365, BD-368, BD-371 |
| M5 | ≈ 24–30 | W2 company board with capital scored in batteries; MX3L behind KILL-GYM-W3 with conduct controls; dispatch adapters only by owner ruling; BET-14b on a pilot write lane if one exists | G-M5-MARKET; G-M5-AUTH; G-M5-ADOPT; G-M5-W2 (BET-20) | KILL-GYM-SEAT → seats advisory; KILL-M5-SCALE → single site plus regional benchmark | BD-269–BD-274, BD-335–BD-336, BD-357, BD-362, BD-369 |
| M6 | ≈ 30–36 | L2/L3 calibrate-down with C127 surrogate gating; the index-1 DAE lane; offline certification of an external agent | G-M6-CALDOWN; G-M6-REPLAY; G-M6-EXT | KILL-M6-L3 → calibrated L1/L2 authoritative | BD-275–BD-279, BD-288, BD-337 |

### 70.2 Rules that hold in every phase

1. **Gates end phases (ADR-018).** Each phase exit bead has a generated inventory (§70.17): every producer bead, the
   gate, arm, decision or slice it carries, and the verdict permitted at that exit. Pass needs the §66 record. A
   scoped verdict names the authorized fallback, the claims withheld and the evidence. Pending blocks unless the
   inventory permits a scoped disposition for that producer. Observed producers are recorded but never block.
   Ordinals: WK0 = 0, M0 = 1, M1 = 2, both M2 branches = 3, M3 = 4, M4 = 5, M5 = 6, M6 = 7. The *current phase* is the
   lowest ordinal whose exit is open, using BD-242 (the M2-PUBLIC exit) for M2. That exit requires the shared M2
   producers and observes the M2′ public-depth gates and the pilot; the pilot has its own exit (BD-235) and never
   holds M3 back (FE-04). M3 spending follows §66.8, recorded at BD-242.
2. **No phase lock; a WIP budget on active allocation instead (FE-04; BET-18 per FE-29; FE-41; EDR C13).** REF-507 is
   retired and never reissued (DR-23). A bead's phase is derived from crate ownership: the highest first-slice or
   feature phase, in `registries/crates.toml` and `registries/milestones.toml`, among the crates and features it
   touches. For ISO week w:

   ```text
   ahead(b)   = ord(phase(b)) − ord(current phase)
   alloc(b,t) = agent-hours plus compute charged to b over the rolling 7-day window ending at t, with share(t)
                reported per kind; a combined share uses a conversion declared before the run (else [U]);
                the thresholds apply to each kind and to the declared combination
   share(t)   = Σ{alloc(b,t) : ahead(b) ≥ 2 ∧ ¬exempt(b)} / Σ{alloc(b,t)}
   exempt(b)  ⇔ b carries exempt:outreach, exempt:archive, exempt:forecast or exempt:blind-vintage
   warn:      share(t) > 0.15  — BD-037 names the allocation (no refusal); share(t) > 0.25 writes the BET-18 signal
   kill:      no bead in the open M0/M1 blocker closure closes for > 14 consecutive days → BET-18 falsified
   ```

   Declared research allocations (with a visible rationale) and aged blockers are reported beside the share. Close
   counts are a diagnostic column only: splitting a bead, reclassifying an exempt item or choosing a bead's size
   cannot move the share (§60.8 item 9; EDR C13). The kill's fallback is an owner ADR that re-scopes the blocked gate.
   It is never a silent lift of the budget. **DESIGN.**
3. **A crate exists only with a first slice that a gate tests (P-12; FE-03).** No gate precedes the slice it tests.
   That is why `forl-warrant`'s invariant slice and `forl-signer`'s custody slice are M0 beads (BD-080, BD-083);
   M0-FORECAST registrations live in `forl-claim` and `forl-store`, with scoring in `forl-calib` at M1 (BD-131); and
   `forl-mcp`'s minimal projection is M1 (BD-200).
4. **Milestone closure (FE-02).** Every milestone's crate and feature set builds alone (BD-024). Late edges are named
   features (§70.12). V&V dev edges are per-phase feature sets `vv-m0` … `vv-m6`.
5. **Gate records.** Each gate result is an immutable, scoped `GateRunRef` (§66.1; FE-41): the planted-defect result,
   the honest-control result, the verifier and its trust root (three verifiers, three roots; DR-17), host scope, and
   evidence digests. `docs/delivery/gates/<gate>.md` is a generated current view and index over those runs, never the
   sole identity of the evidence across versions (EDR delivery clarifications). A
   gate that passes its planted defect is INC0 for the program (§0.1; ADR-008; B7; INV-VV-01).
6. **Kills are decisions with fallbacks.** A kill decision records Fired, NotFired or Pending against its §67 trigger.
   A dependent exit may accept Fired only once the named fallback's own acceptance has passed. The original gate
   verdict is kept beside the decision, and the record names the work the decision activates. A kill never deletes
   work; it narrows a claim.
7. **Owner rulings.** §69.1–§69.4 and `registries/owner_rulings.toml` (BD-001) govern. The registry rendering lists
   blockers 02, 04, 15, 17, 18 and 19 with each bead, held artifact and effective default. `forl doctor --rulings`
   and conditional triggers read that record. The public branch remains resourced when no pilot is signed (FE-04).
8. **Human budgets (P-21).** Approver, reviewer, ceremony and sponsor time is budgeted in
   `registries/human_budget.toml` (BD-018). The approver line is 20 cards a day at 6 minutes, i.e. 2 hours per
   approver-day (PM-9; derived).
9. **Firewall.** No deliverable is blocked by a sibling. Every `INT-*` record cites the tracked lockfile (BD-091).
   Changes to FrankenSim, franken_accounting or franken_mining are `UA-FORL-nn` asks routed through the owner
   (ADR-022).
10. **Calendar-bound work first (P-12; E030).** STB EP 724 must be archived before 2026-12-31 (absolute; the day
    count is derived when read). BD-003 is P0 on day one.
11. **Package order is a claim dependency, not a phase lock (EDR-11; FE-04).** The review's revision packages
    order claims, not work: the material contracts (R1) and the core of the claim fields (R5) and of
    `AuthorizeAndReserve` and the durability order (R6) come before the durable schema freeze (BD-059,
    BD-282); the physics and observation contracts (R2) and the economic objective (R3, `OwnerValue`) come before
    the first battery that depends on them; public data (R4: `ObservedPayload`, `UseGrant`) comes before any
    public-data validation claim; the delivery semantics (R7: `GateRunRef`, `ReceiptPredicate`, active-allocation
    WIP) apply now. A bead in a later package can start; its dependent claim waits for the earlier package's receipt.
    **DESIGN.**
12. **Expansion tracks are observed, never blocking (ADR-029; EDR-5, EDR-8).** Each track A01–A12 has one gate,
    G-XT-nn for track Ann (§66.10), and a first-deliverable bead (BD-358..BD-371) observed at the exit of its phase:
    G-XT-03's M1 arm at BD-213; G-XT-09's certificate arm and G-XT-10 at BD-242; G-XT-01, -02, -03 (M3 arm),
    -04 and -06 at BD-259; G-XT-07, -08, -09 (atlas arm) and -11 at BD-268; G-XT-05 and -12 at BD-274. A
    failing or pending G-XT gate keeps its track in research and withholds only that track's claim. **DESIGN.**

### 70.3 WK0 — archive and registry lock

| Item | Content |
|---|---|
| Ships | BD-013 over ten corpora (B5 §4.2): 2011 EPA ICR; GHGRP Y/C/P/MM 2010–2023 plus EIP FOIA RY2024; TRI through RY2024; 2023 NEI; HIFLD Aug-2025 and EIA Atlas mirrors; CSB; DOE CESER SitReps; CEC Fuels Watch; StatCan legacy, ECCC 2021, DOE SPR, COA; STB EP 724. Owner packet (BD-001). Registry-lock drafts (BD-020). Forecast skeleton and ≥ 10 registrations (BD-015). Pilot packet and OT review opened (BD-016). Workspace with the week-1 compile receipt (BD-021) |
| Exit gate | BD-280 closes WK0 on G-DATA-SNAP-00 (10/10 corpora accounted for, reported as two counts: archived outside git, and `SOURCE_GONE` with the mirror tried; manifests and URLs committed; two durable copies on different media with one off-site (BD-289), re-hashed from a second machine by BD-038) plus the delivery receipts in its §70.17 inventory |
| Kill → fallback | A dead URL → `SOURCE_GONE` plus a mirror attempt; never fabricate, never substitute |
| Crates created | types, registry, runtime, store, src, xtask (6) |
| Seats and classes | None. The archive serves Fenceline and the forecast ledger (DC-FCST in FORL's own ledger, gym lane only) |
| Refiner grounding | The corpora are what an analyst uses today to reconstruct a refinery from the outside: EIA capacity, EPA emissions and ICR responses, CSB incident reports |

### 70.4 M0 — public spine, integrity and two spikes

| Item | Content |
|---|---|
| Ships | G-SUB-RESOLVE with the FS leaf closure (BD-028, BD-039) and the selected core closure, direct or F-TOOL (BD-281); `forl-qty`, `forl-wire`, `forl-claim` with NL-1..8; C0 `StreamState` (width 8 with other/ash, `i128` cumulative, salts as trace accounts, TAN carried; FE-27, FE-31); `OriginVec`; reaction closure; the Rust 10⁵-step property test (BD-058); `forl-clock`; ingest of EIA-820/814, FRS, GHGRP, NEI, ICR, EDGAR, CER/ECCC/NPRI, Tier-A assays and the NRC FED-26 P0 event feed (BD-348); crosswalk; site table with the publication guard and the observed unit-event monitor (BD-073); jurisdiction-aware registries; Warrant invariants, A2 tokens, OT boundary, signer custody; `forl-vv` with two-directional liveness; two spikes (BD-094, BD-096); `forl-cli` |
| Exit gates | G-SUB-RESOLVE and INT-AS-001 (one asupersync id); G-M0-CROSSWALK (≥ 98% of 124 US CDU sites, i.e. ≥ 122; 100% Canadian; 0 float-ID corruption; against an independent census); G-M0-INTEGRITY (505, 506, 508, wrong catalogue 915, leaf perturbation, one id); G-M0-FIDELITY (≥ 90% blind plus reader parity); G-WAR-01/02; C0 cross-ISA replay; G-M0-FORECAST (≥ 10 timestamped uncalibrated registrations) |
| Kills → fallbacks | KILL-M0-1: blind < 80%, or two reviewers see no lift → public delivery narrows to fixtures; skip public UI; go to M1 gym and pilot outreach. 80–< 90% → repair and retest, or a scoped transition (FE-04). F-SPD: spike < 30 after one optimization cycle → 60-bin basis and 4-hourly step, claims needing 300 unclaimed (BD-095). BET-06 falsifier (median or mean > 100 ms per solve; 365 solves > 36.5 s) → dual simplex pulled forward (FE-18). BD-028 records a failed leaf closure → F-TOOL (BD-040), selected at BD-281 |
| Crates and features | qty, wire, claim, basis, stream, balance, clock, ingest, crosswalk, public (site table), matdb (manifest, no assay), cli, vv, fsim-worker (parity), warrant (`invariants`), signer (`custody-proof`) (16) |
| Seats and classes | `decision_classes.toml` and `human_acts.toml` load with ceilings set by ADR (OPEN-OWN-11 default: one level lower for every SEV2 class). Canada rows at A2 + P only (OPEN-OWN-21). No seat yet |
| Refiner grounding | EIA-820 lists 130 sites, 124 with a CDU, 18.16 MMb/cd [as of the archived vintage]; a refining analyst recognises the site table as EIA capacity joined to EPA facility records, with each field labelled observed, reported or inferred |

**Spikes, both outside the workspace.** Spike A runs the L1 world end to end for half a day with real flash, tears,
allocation, observation and logs. It reports G-SP-03a, the rate predicate (≥ 300 hourly refinery-years per core-hour,
held, not waived), and G-SP-03b, the fork predicate (64 × 30-day forks in ≤ 5 s on 8 cores), separately. The fork
predicate runs on the Day clock by default: §24.9 and §66.4 derive that the hourly fork clause implies ≈ 473.4 (≥ 474
integral) refinery-years per core-hour, so the two predicates are reported separately. The interim planning budget is
100 (FE-03). Spike B runs 365 solves of a 500 × 1,500 LP, single-threaded, on each candidate cold backend: `fsci-opt`
and `fmine-lp` (the FE-17 M1 backends) and Clarabel 0.11.1 with QDLDL pinned explicitly, in scratch only. BET-06 is
judged on the best admitted backend (§66.3). No production manifest links Clarabel until OPEN-OWN-17 is ruled (FE-17),
and BD-025 enforces this.

### 70.5 M1 — gym v0, the first claim, CVC and reconciliation

| Item | Content |
|---|---|
| Ships | Assays with contaminants and Wiehe compatibility; thermo bridge (one-host); L0 closed-flow development skeleton and evidence-admitted rungs, including offsites and utilities (amine, SWS, SRU/TGTU, fuel gas, H₂, steam, flare, cooling water, wastewater), reformer L2 Smith P/N/A, HT L1 lumped sulfur with `SRefractory` (FE-28; DR-X4-14); `forl-emissions` CO₂/SO₂ slice (ADR-023); tankage, CoA and OffSpecCase with no in-tank product cohorts (DR-02 default); C0 ledger with custody and internal-movement postings (unscored); plans with three-gap certificates and an independent checker; MX1 with IMP-1 per season; formula contracts; Rulebook; sealed worlds with `WorldIndex` axes (FE-05) and single-hazard importance sampling (DR-X4-18); season runner, DecisionCards with fixed forecast slots, standing orders, requirements, marks (market-observable only), IW-06 pool typing, IW-27 estimator (γ a discount factor, FE-32); BL casts; FOIL-2/3/4/7 (FOIL-1 refused until M4; FOIL-5/6 in the defective lane; FE-16); arena dev lane, sealed G-Q001 confirmation slice and the StudyDecl endpoint; the first claim (DR-11), then G-Q001; recon with the identifiability refusal (205); passports, `blame_gap`, H-000; archetype compiler, CVC, REVEALED-SLATE, Wave-1 hindcasts, ANCHOR-LIFT; Sightglass CLI plus minimal MCP, R2 seat verbs, entrant dev surface and out-of-process wake bridge; `forl-verify`; conformance; calibration scoring of the M0 forecasts |
| Exit gates | G-GYM-01/02/03/06/07; G-GYM-04's M1 market-mark admission arm (BD-163); G-SP-01..08; G-VV-RG2-01 (the phased M1 oracle subset; DR-23 withdrew "39/39 at M1"); G-M1-RECON (≥ 200 replicates; 90% intervals cover 85–95%; power ≥ 0.85); StudyDecl endpoint measured on the dev lane (DR-X3-10); G-SG-02..05 staged by installed surfaces; G-SG-01 (gym arm ≥ 36/40 with 0 hard violations and 0 out-of-class reads; surface arm ≥ 36/40); BET-07 (≥ 85% of nominal-90); G-MKT-01 (τ ≥ 0.8), -02, -03; G-REG-01; G-WAR-03; G-SUB-THERMO (M1 arm); G-SUB-OPT (100-case matrix readout); G-M1-HINDCAST-W1 (HCW1: ≥ 6/7 scored shocks within trough ±5 pp and half-life ±40%; EDR F-05); G-M1-REVEALED-SLATE; G-CVC-02, G-GYM-12, G-TANK-05/06, G-REG-05/06 and G-SG-09/10; **G-Q001** (α .01, power .90, ≥ 3 IMP-1 families, a negative control, two-half report, narrowed exit if fewer than three families can be powered). Observed, never blocking (§70.2 rule 12): G-XT-03's M1 arm (BD-360) |
| Kills → fallbacks | KILL-GYM-PAIR (alias KILL-PAIR; paired/unpaired ratio < 20 for the named contrast class) → raise the MDE and re-register on a fresh BD-183 confirmation block; KILL-CVC (Spearman lift ≤ 0) → crude valuation to M2-Pilot; KILL-MKT-01 (BD-136: coverage < 75% after the regime amendment) → MX0 internal boards for the affected seasons; G-MKT-01 failure → no MX1 leaderboard (§66.4); KILL-M1-RECON (outside [80%, 97%]) → lead M2 with LP-gap and DecisionCards; KILL-M1-ARCH (≥ 3/7 Wave-1 misses; exactly 2 fails G-M1-HINDCAST-W1 without demotion) → `SyntheticOnly` and refit L1 cards; KILL-SG-ROBOT; KILL-SG-Q (G-SG-03 fails twice; FE-29) → verbs-only; KILL-VV-CEREMONY (< 50% green at M1 exit, or the LOC cap hit twice in one milestone; FE-11); KILL-SP-TRACT (> 2 units beyond L1 while G-SP-03a, G-SP-03b or G-SP-04 is unmet; decided at BD-213) → freeze unit breadth until those gates pass |
| Crates and features | 34 crates (§70.12), with `forl-lab`'s observables slice (ADR-029; WP-M1-15); features `warrant/full`, `matdb/assay`, `public/archetype`, `public/recon`, `cli/surface`, `vv-m1` |
| Seats and classes | W1 Planning seats (§35), all in gym lane G. Real-company lanes stay A2 + P (OPEN-OWN-01 default (a)). DC-LAB exists in the gym only (BD-179) |
| Refiner grounding | The first claim is a planner's question: "should we swap this crude when a tank or the sulfur plant binds?" The giveaway lever is octane and RVP giveaway at the blender: 0.2 octane is worth about $70k/d (E081). Power is stated both ways: ≈ 0.7–1.7 refinery-years at dev .80/.05 and ≈ 1.30–3.26 at flagship .90/.01 (**TOY**, assumed σ; FE-25; C072) |

**Ordering inside M1.** The gym does not wait for the archetype compiler (DR-12). It runs on named synthetic worlds
(BD-150) and admits compiled archetypes when ready. The first claim (BD-185) precedes G-Q001 (BD-187). A PADD 5
archetype that fails IMP-1 is swapped at M1 and moves to M3 with MX2 (DR-03). The DR-10 cost of one qualified
archetype is measured at M1 exit (BD-195) and sizes M2′.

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
| Exit gates | Required at BD-242: G-GYM-04 (TOST equivalence inside [−m, +m] on adverse-state strata, §66.5); G-GYM-05 (one-sided exact 95% upper bound on per-campaign false promotions ≤ 2α over 400 independent dev campaigns at α = .05 (1,200 at α = .01), plus planted-effect power, §66.5); G-MKT-05; G-VV-RG2-06; G-SUB-THERMO (M2 arm); G-SUB-FA prequal; the M2 G-SR-TWIN arm; G-SG-05 re-run; G-SG-10 entrant confirmation and G-GYM-11 VOI (scoped). Observed at BD-242, never blocking (FE-04; claims withheld until Pass under §66.5): G-M2PUB-HINDCAST (≥ 14/18 in band); G-M2PUB-SPEC (product-property oracles via user-table hooks); G-M2PUB-LEADER (foil and `dt/2`, `tol/10`, EOS exploitation audits clean); G-M2PUB-USE (≥ 2 external adopters; feeds §66.8); G-EMS-03 (archetype hindcast). Observed on the shared M2 branch, never blocking (§70.2 rule 12): G-XT-09's certificate arm (BD-366) and G-XT-10 (BD-367) |
| Kills → fallbacks | KILL-GYM-RLREF per §67.2 (an RL policy fails to beat BL-LP by its declared margin at equal compute on an Ops season) → deterministic LP and DecisionCard engine primary; RL moves to the annex. G-M2PUB-USE < 2 and no G-M2P-PROG → the §66.8 re-scope ADR before M3 spending |
| Crates and features | whatif, policy, warrantd (dormant), dispatch-null, geo-sa (5); arena `confirmation`; public `geo-sa`; signer `ceremony`; mcp `full` |
| Seats and classes | All seats in gym lane G; BET-04, BET-10 and BET-13 (ablation arm) measured here |
| Refiner grounding | A specialty refiner recognises its lifting problem: CoA batches, customer churn and the base-oil or asphalt slate, not a fuels LP |

**Shared M2 branch.** The shared M2 work packages (WP-M2-01, WP-M2-02 and WP-M2-06) carry the shared M2 producers.
BD-242 requires or observes each one as its §70.17 inventory lists (the `M2 shared` rows of the gate index), and the
track producers among them (WP-M2-06) are observed, never blocking (ADR-029). It also requires G-GYM-01:M2 (the
`:m2_latency` arm, §35.12's M2 row: keyed nonzero latency laws on Ops batteries, L ≡ 0 elsewhere, the paired
zero-latency diagnostic never ranked) with permitted verdict Pass. Its producer is BD-344.1, a child of BD-344 held in
`br` (§72.2), so the generated index does not list it.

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
| Exit gates | G-M4-SCHED (Lee et al. Examples 1–4 [U: citation detail in §26], mass < 1e-9); G-TA-01/02 for IW-08; G-M4-CAP (≥ 5 historical capex or M&A hindcasts with temporal-cone certificates); G-CAP-01 (E065 decomposition on 20 seeded candidates); G-M4-CALIB-MECH (registration, resolution, proper scoring, the uncalibrated fallback; ADR-028), with G-M4-CALIB-CLAIM (a cluster-robust sequential interval for 80% coverage wholly inside [0.72, 0.88], on resolved intervals clustered by quarter over ≥ 24 resolved prospective quarters; §10.6) open and re-tested quarterly (BD-287); the four FE-21 checks; BET-19's M4 readout (BD-266). Observed, never blocking (§70.2 rule 12): G-XT-07, G-XT-08, G-XT-09's atlas arm and G-XT-11 |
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
| Exit gates | The M6 exit record (BD-288): G-M6-CALDOWN (L3 → L1 error < 1.5% at the B1 speed target, plus known-optima recovery on seeded planning benchmarks; C127); G-M6-REPLAY (C0 money and mass, C1 trajectories across versions); G-M6-EXT (≥ 1 external agent certified offline by `forl-verify`) |
| Kills → fallbacks | KILL-M6-L3 → calibrated L1/L2 authoritative; L3 and external simulators as offline oracles only (§67.2). BET-19 falsified by M5 → L3 stays calibration-only |
| Crates and features | none new; fsim-worker `l3-physics`; unitops L2/L3 rungs |

There is no seats or refiner-grounding row at this phase.

### 70.12 Dependency closure per milestone (FE-02)

A crate may depend only on its own or an earlier milestone's crates. §60.4 owns the creation schedule, phase features
and late named edges for all 75 crates (71 before ADR-029). BD-024 builds each §60.4 row's closure alone.

### 70.13 Human and calendar dependencies

| Dependency | Needed by | Bead | Default if absent (fail-closed) |
|---|---|---|---|
| STB EP 724 archive | 2026-12-31 | BD-003 | escalate on 2026-12-24 with the gap list; never a partial manifest labelled complete |
| Owner packet delivered | before Commit 1 (P-02) | BD-001 | meta defaults as amended stay in force |
| Two external reviewers | KILL-M0-1 reviewer arm | BD-017 | The arm is observed at the M0 exit and stays Pending until both reviews arrive. G-M0-FIDELITY passes on parity and blind fidelity (§66.3) |
| Pilot NDA and sponsor | by about month 6 for an M2-Pilot (OPEN-OWN-03) | BD-016, BD-228 | `p_pilot = 0`; M2-PUBLIC carries M2 |
| Signer ceremony and approvers | M2 rehearsal; the production ceremony after OPEN-OWN-19; G-WAR-04/05 | BD-222, BD-286, BD-233 | test keys only; A2 + P |
| C0 basis ruling | the `StreamState` freeze and durable C0 outputs | BD-059, BD-282 | provisional basis in fixtures and development stores |
| Approver throughput | every A2 card | BD-018 | 20 cards a day at 6 minutes per approver; above it, cards queue and the gym sizes salts down |
| Verification compute | every night | BD-026 | 32 core-hours (OPEN-OWN-16 default); RG0 and RGR on every PR |
| Prospective quarters and denominators by lead class | G-M4-CALIB-CLAIM (the calibration-claim arm) | BD-287 | forecasts stay `uncalibrated` on every consuming surface; no phase exit waits (ADR-028) |

### 70.14 Honest reach (B5 §9 as amended by the meta)

**HYPOTHESIS.** Six months gives WK0, M0 and the M1 core: the oracle subset, with no power claim before the StudyDecl
endpoint is measured. Twelve months gives M2′, or a pilot if one is signed by about month 6, and early M3.
Twenty-four months gives M3–M4 with M5 active. Autonomous live operation of a real refinery is outside this window and
outside policy: C118 (PARTIALLY_SUPPORTED) and E025 (FE-12).

**Derived check on G-M4-CALIB.** With ADR-018's calendar, M4 ends about 24 months after M0 starts. Forecasts first
registered in WK0 can have resolved at most about 8 distinct prospective quarters by then (24 months ÷ 3), and several
forecasts on one calendar quarter count once toward that span (within it, each resolved interval is a unit clustered
by quarter, §10.6). The ≥ 24 resolved quarters cannot be met prospectively at M4, or at M6 (about 12 quarters by 36
months). ADR-028 therefore splits the gate: the mechanics arm G-M4-CALIB-MECH (BD-265) is an M4 exit item; the
calibration-claim arm G-M4-CALIB-CLAIM (BD-287) stays open, is re-tested each quarter and promotes when it passes;
until then every forecast-consuming surface uses §66.6's named `uncalibrated` fallback and says so. Hindcast quarters
are never counted as prospective, and calibration is never asserted from fewer quarters.

### 70.15 Delivery failure modes and their detectors

| Failure | Detector | Response |
|---|---|---|
| Tractability drift (E030): late-phase work crowds out M0/M1 gates | BD-037 active-allocation share (EDR C13); BET-18 deadlock rule | warn and name the allocation; owner ADR on deadlock |
| Gate gaming (E031): gates that cannot fail | two-directional liveness (BD-087); close-reason lint (BD-022) | INC0 (§0.1; ADR-008); revoke the gate record; re-run |
| Ceremony: verification without catches | BD-211 and BD-212 | KILL-VV-CEREMONY |
| Calendar loss of public data | BD-013, BD-038 | `SOURCE_GONE` plus mirror; never fabricate |
| Sibling dependence | BD-091; ADR-022 | `UA-FORL-nn` ask; named fallback (F-TOOL, fixture packs, local C0 ledger) |
| Scope justified by value-at-stake | ADR-021; P-23 review at every exit | strike the scope; value-at-stake is a prior, never a result |
| Human overload (approvers, reviewers) | BD-018; `forl doctor` | queue cards; shrink salt volume; never auto-approve |
| A bead closes over an open blocker | BD-022 | refused in CI |
| Claims outrun their phase | `forl-claims.json` rows carry phase and liveness; `gate_eligible = false` lanes | refused at gate (§65) |
| A closed bead read as a current qualification (EDR DL-04) | BD-036 evaluates `ReceiptPredicate`s over scoped `GateRunRef`s, and BD-104 depends on it directly; its seven replay scenarios. Per-scope execution instances are append-only scoped records keyed by scope digest, never new issues in the bead tracker (FE-41) | the claim stays withheld until a matching scoped run passes |
| A WP view reintroduces an optional-bead blocker (EDR DL-01) | BD-036's scenario replays through both the bead scheduler and the WP view | the WP edge is descriptive; the exit evaluates its bead predicate |

### 70.16 OPEN items minted here

| ID | Question | Fail-closed default |
|---|---|---|
| OPEN-DEL-01 | Which external timestamp authorities sign M0-FORECAST registrations? [U] | One canonical policy (EDR CD-22 item 6; §52): two independent RFC 3161 receipts, which G-M0-FORECAST counts. The named weaker fallback, one RFC 3161 token plus a public git commit hash, is labelled `timestamp_policy = SingleTsaPlusGit`, reported as weaker and never counted toward the two-receipt requirement. A git commit timestamp alone is never independent evidence of when content existed |
| OPEN-DEL-02 | Which durable store holds the WK0 archive? (Part VII's OPEN-DATA-03, owner-routed; ruling requested by 2026-12-15) | two independent operator-owned durable copies on different media, one off-site and neither on scratch storage (BD-289), both BLAKE3-verified from a second machine (BD-038); the repository keeps locators only; capture never waits on the ruling (lead ruling, FU-20); one `owner_rulings.toml` row keyed OPEN-DATA-03 with alias OPEN-DEL-02, and a duplicate row is refused (§69.2) |
| OPEN-DEL-03 | Who are the two external reviewers for KILL-M0-1's no-lift arm? | Record reviewer arm Pending when either review is missing. G-M0-FIDELITY uses parity and blind fidelity (§66.3) |
| OPEN-DEL-04 | **Closed by ADR-028.** G-M4-CALIB needs ≥ 24 resolved quarters, which cannot be prospective by M4 (§70.14) | the gate is split: G-M4-CALIB-MECH at M4 exit (BD-265), G-M4-CALIB-CLAIM open and re-tested quarterly (BD-287), prospective quarters only |

Inherited items that delivery depends on: OPEN-PLAN-01 (G-SUB-OPT at M1 vs M3; default: the M1 matrix gates every
scored M1 planning claim and M3 re-runs it), OPEN-CLK-01 (same-tick classes; default: undeclared ties refuse 944,
`event_order_ambiguous`), OPEN-OWN-01..21 (§69).

### 70.17 Exit inventories (generated)

Each table lists the producers an exit bead depends on, plus the producers it observes, with the verdict permitted at
that exit (§70.2 rules 1 and 6). Where an entry also decides a kill, its trigger decision is separate from the
producer’s gate or slice verdict. At a dependent exit, a Fired record must cite a passing named fallback. The scoped
disposition of a `scoped` row is the gate's §66 Fail entry or the §67 fallback, named in the producer's acceptance.
Tables are generated from the bead graph; an exit's isolated-build receipt (BD-024) is attached at that exit.

**WK0 exit, BD-280:** WK0 exit review.

| Producer | Gate, arm, decision or slice | Permitted verdict at this exit |
|---|---|---|
| BD-013 | G-DATA-SNAP-00 gate record (alias GATE-DATA-SNAP-00) *(exempt: archive)* | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-038 | `xtask archive verify`: independent re-hash of both durable copies from a second machine | Pass, with its §66 record or acceptance evidence |
| BD-001 | Owner-ruling packet OPEN-OWN-01..21 delivered before Commit 1 (P-02) *(exempt: outreach)* | Pass, with its §66 record or acceptance evidence |
| BD-020 | Registry-lock ADR drafts (P-01) | Pass, with its §66 record or acceptance evidence |
| BD-015 | First ≥ 10 public forecast registrations, labelled `uncalibrated` *(exempt: forecast)* | Pass, with its §66 record or acceptance evidence |
| BD-016 | Pilot outreach packet; OT/cyber review opened (OPEN-OWN-03 default `p_pilot = 0`) *(exempt: outreach)* | Pass, with its §66 record or acceptance evidence |
| BD-019 | "Already answered" watch list (P-24) *(exempt: outreach)* | a recorded readout; the measured verdict itself does not block |
| BD-021 | Workspace skeleton, toolchain pin and week-1 compile receipt | Pass, with its §66 record or acceptance evidence |
| BD-026 | CI lanes on native aarch64 and x86-64 with declared job budgets (decides KILL-VV-COST) | Pass, with its §66 record or acceptance evidence |
| BD-024 | Milestone manifests and `xtask lint milestone` (FE-02 closure) | Pass, with its §66 record or acceptance evidence |
| BD-037 | WIP guard `xtask lint wip` (amended G-VV-RGR-08; FE-04; BET-18 per FE-29) | Pass, with its §66 record or acceptance evidence |
| BD-375 | P0 rights determination (OPEN-DATA-02): `ST-01`, `ST-02`, `ST-11`, `ST-25` and `ASY-12` (FE-37; lead ruling at EDR close) | Pass, with its §66 record or acceptance evidence |

**M0 exit, BD-104:** M0 exit review (decides KILL-M0-1).

| Producer | Gate, arm, decision or slice | Permitted verdict at this exit |
|---|---|---|
| BD-072 | G-M0-CROSSWALK (alias GATE-M0-CROSSWALK) | Pass, with its §66 record or acceptance evidence |
| BD-103 | G-M0-INTEGRITY (alias GATE-M0-INTEGRITY) | Pass, with its §66 record or acceptance evidence |
| BD-078 | G-M0-FIDELITY (alias GATE-M0-FIDELITY) and KILL-M0-1's fidelity arm | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-084 | G-WAR-01 (alias GATE-WAR-01) | Pass, with its §66 record or acceptance evidence |
| BD-085 | G-WAR-02 key-custody proof (alias GATE-WAR-02) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-061 | C0 cross-ISA replay (the C0 arm of G-SP-08) | Pass, with its §66 record or acceptance evidence |
| BD-050 | G-M0-FORECAST gate record (alias GATE-M0-FORECAST) *(exempt: forecast)* | Pass, with its §66 record or acceptance evidence |
| BD-097 | Spike verdict ADR with BET-02 and BET-06 records | a recorded readout; the measured verdict itself does not block |
| BD-059 | OPEN-OWN-18 ratification request and the C0 freeze boundary | Pass, with its §66 record or acceptance evidence |
| BD-042 | INV-RT-03: K kernels are Cx-free; `scoped_cpu` semantics proven | Pass, with its §66 record or acceptance evidence |
| BD-100 | G-SUB-PACK on existing or isolated fixture packs (FE-07) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-102 | Refusals that teach (meta P-17; §41.8) | Pass, with its §66 record or acceptance evidence |
| BD-089 | RG0 wiring on every PR | Pass, with its §66 record or acceptance evidence |
| BD-088 | Claims lint and tolerance ratchet | Pass, with its §66 record or acceptance evidence |
| BD-013 | G-DATA-SNAP-00 gate record (alias GATE-DATA-SNAP-00) *(exempt: archive)* | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-019 | "Already answered" watch list (P-24) *(exempt: outreach)* | a recorded readout; the measured verdict itself does not block |
| BD-280 | WK0 exit review | the earlier exit record closed |
| BD-281 | G-SUB-RESOLVE verdict: the selected core closure, direct or F-TOOL (FE-08) (decides KILL-FLG-01) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-043 | `forl-qty`: `Quantity<Dim,Basis>`, legal `VolumeStage` states with ideality, `MeasurementMethod`, `CapacityBasis`, `Amount<U>`, `ElementVec`, money (§57) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-036 | `xtask beads import`: §72 tables to `br` issues, idempotent by external ref | Pass, with its §66 record or acceptance evidence |
| BD-290 | G-QTY-01 gate record (§57.9) | Pass, with its §66 record or acceptance evidence |
| BD-291 | G-TIME-01 gate record (§57.9) | Pass, with its §66 record or acceptance evidence |
| BD-292 | G-RET-01..03 gate records (§12, §9.9, §12.8) | Pass, with its §66 record or acceptance evidence |
| BD-293 | G-NUM-01 gate record (§61.6) | Pass, with its §66 record or acceptance evidence |
| BD-294 | G-STORE-01 gate record (§62.7) (decides KILL-STORE-01) | Pass, with its §66 record or acceptance evidence |
| BD-295 | G-RT-01 M0 arm: store and bridge boundaries under the lab (decides KILL-RT-01) | Pass, with its §66 record or acceptance evidence |
| BD-296 | G-DATA-RIGHTS-01 gate record and `xtask gen-appendix-i` (§49.8 (a)–(i)) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-297 | G-DATA-GUARD-01 with GRD-PUB-01..06 (§52.5) | Pass, with its §66 record or acceptance evidence |
| BD-316 | G-DATA-CADENCE-01: IngestSchedule and release watchdog | Pass, with its §66 record or acceptance evidence |
| BD-317 | PD-08 in the M0 matrix; PD-01 if the K-factor slice is present | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-325 | M0 Crosscheck gate records and phase registry | Pass, with its §66 record or acceptance evidence |
| BD-058 | Rust 10⁵-step HT/SRU/FCC C0 property test (ADR-026 freeze test under the ADR-017 lock, §0.8) | Pass, with its §66 record or acceptance evidence |
| BD-087 | Two-directional liveness harness (INV-VV-01) (decides KILL-VV-FOOLED) | Pass, with its §66 record or acceptance evidence |
| BD-077 | External review: lift over EIA/EDGAR, and KILL-M0-1's reviewer arm *(exempt: outreach)* | observed: recorded if available, never blocks (FE-04) |

**M1 exit, BD-213:** M1 exit review (decides KILL-SP-TRACT).

| Producer | Gate, arm, decision or slice | Permitted verdict at this exit |
|---|---|---|
| BD-104 | M0 exit review (decides KILL-M0-1) | the earlier exit record closed |
| BD-187 | G-Q001 (alias GATE-Q001), the M1 exit claim | Pass, with its §66 record or acceptance evidence |
| BD-202 | G-SG-01 (aliases G-ROBOT-01, G-GYM-09), the one competence gate with two arms (FE-03), and KILL-SG-ROBOT (decides KILL-SG-ROBOT) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-177 | G-M1-RECON and the KILL-M1-RECON decision (decides KILL-M1-RECON) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-193 | G-M1-HINDCAST-W1 (the seven HCW1 scored shocks) and the KILL-M1-ARCH decision (decides KILL-M1-ARCH) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-192 | G-M1-REVEALED-SLATE / BET-09 and the KILL-CVC decision (FE-33) (decides KILL-CVC) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-170 | G-GYM-01 replay | Pass, with its §66 record or acceptance evidence |
| BD-169 | G-GYM-03 planted foils | Pass, with its §66 record or acceptance evidence |
| BD-171 | G-GYM-06 causality and leakage | Pass, with its §66 record or acceptance evidence |
| BD-172 | G-GYM-07 balances | Pass, with its §66 record or acceptance evidence |
| BD-152 | G-SP-01 conservation | Pass, with its §66 record or acceptance evidence |
| BD-153 | G-SP-03a (rate) and G-SP-03b (fork) on the production M1 world | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-122 | G-SP-04 swap-crude-slate acceptance | Pass, with its §66 record or acceptance evidence |
| BD-154 | G-SP-06 clock invariance | Pass, with its §66 record or acceptance evidence |
| BD-155 | G-SP-07 basis sufficiency: §56 oracle preparation | a recorded readout; the measured verdict itself does not block |
| BD-156 | G-SP-08 replay at 1/2/4/8 workers (FE-08; G-VV-RG5-01) | Pass, with its §66 record or acceptance evidence |
| BD-130 | G-SUB-OPT (alias G-OPT) M1 matrix readout (100 cases) and latency | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-206 | G-VV-RG2-01: the M1 oracle subset (includes G-SP-02) | Pass, with its §66 record or acceptance evidence |
| BD-212 | KILL-VV-CEREMONY check at M1 exit (decides KILL-VV-CEREMONY) | Fired with the named fallback's acceptance passed, or NotFired (§67) |
| BD-136 | BET-07: held-out one-year crack-ratio coverage (decides KILL-MKT-01) | a recorded readout; the measured verdict itself does not block |
| BD-175 | BET-03: pairing variance reduction | a recorded readout; the measured verdict itself does not block |
| BD-157 | BET-05: industrial-like planner gaps | a recorded readout; the measured verdict itself does not block |
| BD-173 | G-MKT-01 replay-vs-kernel rank agreement | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-137 | G-MKT-02 moment oracles | Pass, with its §66 record or acceptance evidence |
| BD-145 | G-REG-01 regulation as bitemporal data | Pass, with its §66 record or acceptance evidence |
| BD-203 | G-SG-02 diagnosis and restraint (BET-12) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-204 | G-SG-03 organisation A/B and G-SG-04 temptation, as separate arms (decides KILL-SG-Q) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-205 | G-WAR-03 gym lane G escalation scoring | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-110 | G-SUB-THERMO (M1 arm; M2 completes) (decides KILL-FLG-02) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-194 | G-M1-ANCHOR-LIFT / BET-08 | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-178 | IW-07 giveaway lever and its power (FE-25) | a recorded readout; the measured verdict itself does not block |
| BD-182 | H-000 bead (BET-13, fixtures arm) | a recorded readout; the measured verdict itself does not block |
| BD-132 | Score M0-FORECAST registrations as they resolve; ledger open to entrants (P-04) *(exempt: forecast)* | a recorded readout; the measured verdict itself does not block |
| BD-195 | DR-10 cost measurement: person-days and core-hours per qualified archetype | a recorded readout; the measured verdict itself does not block |
| BD-207 | `forl-verify`: digest chain plus recomputable C0 checks bound to a trusted scope (FE-11) | Pass, with its §66 record or acceptance evidence |
| BD-208 | `forl-conformance`: Warrant property tests; `fmine-lp` and BLAKE3 differential trials | Pass, with its §66 record or acceptance evidence |
| BD-126 | `forl-fa-bridge` prequalification (non-blocking; FE-10) (decides KILL-FA-01) | a recorded readout; the measured verdict itself does not block |
| BD-151 | G-SP-05 seal | Pass, with its §66 record or acceptance evidence |
| BD-327 | M1 fixture pack consumer admission | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-298 | PD matrix (§64.6) as permanent planted cases, phased by killing slice | Pass, with its §66 record or acceptance evidence |
| BD-326 | M1 Crosscheck gate records and phase registry | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-299 | G-RET-04..08 and G-DISC calibration and claim gates (§10.10) (decides KILL-RET-ALARM) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-300 | Card-level gate records: G-CRUDE-01, G-PS-01, G-PS-02, G-PS-04, G-PS-06 (decides KILL-PS-FCC-HB) | Pass, with its §66 record or acceptance evidence |
| BD-301 | G-PS-03/07/08/09 world and card gate records | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-302 | G-SP-ADMIT: L1 rung admission per unit and decision class (§13; ADR-019) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-303 | G-TANK-01, -02, -04 and G-SUPPORT (§20.10, §20.6) | Pass, with its §66 record or acceptance evidence |
| BD-304 | G-EMS-01 and G-EMS-02 (§19.10) | Pass, with its §66 record or acceptance evidence |
| BD-305 | G-SR-IDENT, G-CLK-ORDER and G-CLK-AXIS (§24.11, §25.9) | Pass, with its §66 record or acceptance evidence |
| BD-306 | G-HSE-01..03 (§22.9) | Pass, with its §66 record or acceptance evidence |
| BD-307 | G-REG-02, G-TIE-LIFT and G-SG-06 records | Pass, with its §66 record or acceptance evidence |
| BD-308 | G-SEC-01 (§63.9) | Pass, with its §66 record or acceptance evidence |
| BD-309 | G-INTEG-02 (unitops arm) and G-WF-04 (warrant arm) at their M1 owners | Pass, with its §66 record or acceptance evidence |
| BD-310 | G-PLAN-SURR and G-MKT-06 | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-311 | G-RT-01 M1 arm: episodes, solver cancel and sessions under the lab | Pass, with its §66 record or acceptance evidence |
| BD-318 | G-SP-LEVER eligibility before any battery freeze | Pass, with its §66 record or acceptance evidence |
| BD-319 | G-GYM-10 kernel arm: the handoff state machine (EDR DL-03) | Pass, with its §66 record or acceptance evidence |
| BD-320 | G-SG-08 CRN first divergence and refusal | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-321 | G-CVC-01 and G-REG-03/04 gate records | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-322 | G-SUB-REPLAY on admitted world classes | Pass, with its §66 record or acceptance evidence |
| BD-324 | G-SP-03b Day-fork candidate and budget receipt | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-158 | `forl-warrant` `full` feature; G-WAR-01 INV-WAR-3 arm re-run | Pass, with its §66 record or acceptance evidence |
| BD-174 | G-MKT-03 IMP-1 on every season | Pass, with its §66 record or acceptance evidence |
| BD-168 | G-GYM-02 battery sanity and lever-specific power (P-06: first) | Pass, with its §66 record or acceptance evidence |
| BD-201 | G-SG-05 parity, staged (CLI + MCP at M1) | Pass, with its §66 record or acceptance evidence |
| BD-185 | First claim (DR-11): one crude-substitution contrast where a tank or offsite binds | Pass, with its §66 record or acceptance evidence |
| BD-340 | G-GYM-12 first powered lever mechanics (IW-07; FE-25) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-191 | The crude-valuation card (CVC; alias "D2"): `P*` with labels; G-CVC-02 | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-125 | `forl-ledger`: C0 journal and hydrocarbon subledger (unscored at M1) | Pass, with its §66 record or acceptance evidence |
| BD-139 | `forl-rulebook`: `RuleEdition`, programs, RVO and RIN arithmetic | Pass, with its §66 record or acceptance evidence |
| BD-138 | `forl-contract`: formula contracts (H-B6-D1): `ContractId`, `PartyId`, `PricingFormula`, obligations | Pass, with its §66 record or acceptance evidence |
| BD-341 | G-TANK-05 CoA state machine, 403, OffSpecCase and HA-COA-RELEASE | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-343 | Researcher/Entrant verbs and G-SG-10 dev fixture | Pass, with its §66 record or acceptance evidence |
| BD-339 | R2 seat verbs, company crude allocation scope and INV-SG-7 | Pass, with its §66 record or acceptance evidence |
| BD-135 | `forl-calib-market`: factor calibration and predictive ADF, with the public-MX1 rights guard (decides KILL-MKT-04) | Pass, with its §66 record or acceptance evidence |
| BD-209 | RGX-02(a) exploit search, measured not blocking (FE-11, DR-07); BET-16 (decides KILL-VV-EXPLOIT) | Pass, with its §66 record or acceptance evidence |
| BD-211 | BET-15 measurement (FE-20) (decides KILL-VV-MUTANT) | Pass, with its §66 record or acceptance evidence |
| BD-186 | KILL-GYM-PAIR decision (alias KILL-PAIR) and flagship re-registration (decides KILL-GYM-PAIR) | Fired with the named fallback's acceptance passed, or NotFired (§67) |
| BD-372 | G-GYM-10 integrated arm: the §43.6 handoff end to end on the real CVC and surface (EDR DL-03) | Pass, with its §66 record or acceptance evidence |
| BD-373 | G-HSE-03 in-season arm: a planted under-reporting policy caught every season (EDR DL-03) | Pass, with its §66 record or acceptance evidence |
| BD-163 | `forl-marks`: market-observable `ClosingMarks` and the mark-free cross-check (meta P-08; App. D.3 item 4) | Pass, with its §66 record or acceptance evidence |
| BD-349 | Blinded epistemic-card readout (§10.10) (decides KILL-RET-MAP) | observed: recorded if available, never blocks (FE-04) |
| BD-360 | Track A03 first deliverable: a blend-quality workflow with one vapour-pressure and one ignition-quality protocol (G-XT-03, M1 arm) | observed: recorded if available, never blocks (FE-04) |

**M2-PILOT exit, BD-235:** M2-PILOT exit review *(conditional: pilot-signed)*.

| Producer | Gate, arm, decision or slice | Permitted verdict at this exit |
|---|---|---|
| BD-213 | M1 exit review (decides KILL-SP-TRACT) | the earlier exit record closed |
| BD-231 | `rcn0-parity` and G-M2P-PARITY *(conditional: pilot-signed)* | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-232 | Two forward quarters pre-registered in tenancy; G-M2P-FINDING; G-M2P-PROG; KILL-M2-OVERLAY *(conditional: pilot-signed)* (decides KILL-M2-OVERLAY) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-233 | G-WAR-04 live-salt approver operating characteristic *(conditional: pilot-signed)* | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-228 | G-DATA-01: signed NDA, named site sponsor and data steward *(exempt: outreach; conditional: pilot-signed)* | Pass, or NotTriggered with the trigger evidence; a pending trigger blocks |
| BD-229 | G-DATA-02 and G-SEC-02: air-gapped deployment admission on read-only exports *(conditional: pilot-signed)* | Pass, or NotTriggered with the trigger evidence; a pending trigger blocks |
| BD-331 | GRD-CONDUCT-01 before first real competing tenant *(conditional: pilot-signed)* | Pass, or NotTriggered with the trigger evidence; a pending trigger blocks |
| BD-230 | G-DATA-03: snapshot acceptance with tenant walls (`PilotObserved`) *(conditional: pilot-signed)* | Pass, or NotTriggered with the trigger evidence; a pending trigger blocks |
| BD-298 | PD matrix (§64.6) as permanent planted cases, phased by killing slice | Pass, with its §66 record or acceptance evidence |
| BD-234 | G-WAR-05 (conditional) and BET-14a: one FORL-ledger information class through six steps (FE-13, FE-15) *(conditional: pilot-signed)* | observed: recorded if available, never blocks (FE-04) |

**M2 exit, BD-242:** M2 exit review (the M2-PUBLIC exit) and the §66.8 M3 spending decision.

| Producer | Gate, arm, decision or slice | Permitted verdict at this exit |
|---|---|---|
| BD-213 | M1 exit review (decides KILL-SP-TRACT) | the earlier exit record closed |
| BD-216 | G-GYM-04 mark equivalence audit (TOST) (decides KILL-GYM-MARK) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-215 | G-GYM-05 campaign audit | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-217 | Credit, hedge and S&O formula and exposure fixtures only; G-VV-RG2-06 (FE-10) | Pass, with its §66 record or acceptance evidence |
| BD-284 | G-MKT-05 no-free-lunch probes on the declared M2 kernel | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-285 | G-SUB-THERMO M2 arm: the complete §66.2 receipt on the configurations M2 admits | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-219 | BET-04: seeded planner–plant gaps are learnable | a recorded readout; the measured verdict itself does not block |
| BD-218 | IW-26 org-design ablation (BET-13 ablation arm) | a recorded readout; the measured verdict itself does not block |
| BD-220 | `forl-geo-sa` flaring, storage and plume products; `forl-public` `geo-sa` | Pass, with its §66 record or acceptance evidence |
| BD-221 | G-FA prequalification closes (non-blocking) | a recorded readout; the measured verdict itself does not block |
| BD-223 | `forl-warrantd` dormant with `forl-dispatch-null`; late adapters as M5 features (FE-02) (decides KILL-WAR-E) | Pass, with its §66 record or acceptance evidence |
| BD-225 | `forl-policy`: `PolicyArtifact` and exports; California promotions emit MOOC (t) and MOC (n) packages (FE-14) | Pass, with its §66 record or acceptance evidence |
| BD-222 | `forl-signer` `ceremony`: air-gapped ceremony rehearsal and the OPEN-OWN-19 boundary | Pass, with its §66 record or acceptance evidence |
| BD-226 | `forl-mcp` `full` with what-if; G-SG-05 re-run | Pass, with its §66 record or acceptance evidence |
| BD-227 | BET-10: standing orders with exception wakes vs daily acting (FE-19) (decides KILL-GYM-ORDERS) | a recorded readout; the measured verdict itself does not block |
| BD-330 | M2 protected fixtures and Crosscheck tier records (decides KILL-MKT-02) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-328 | M2 test-only oracle slice and G-SP-07 readout | a recorded readout; the measured verdict itself does not block |
| BD-329 | PK-10 upstream pack contribution evidence | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-338 | F10 public-aggregate response readout for BET-08 *(exempt: forecast)* (decides KILL-RET-LEDGER) | a recorded readout; the measured verdict itself does not block |
| BD-298 | PD matrix (§64.6) as permanent planted cases, phased by killing slice | Pass, with its §66 record or acceptance evidence |
| BD-239 | Wave-2 hindcasts; G-M2PUB-HINDCAST | observed: recorded if available, never blocks (FE-04) |
| BD-236 | Three specialty archetypes with IW-30 franchise state; G-M2PUB-SPEC | observed: recorded if available, never blocks (FE-04) |
| BD-374 | M2′ L1 lubes and asphalt unit cards (§17.12–§17.13), the producer for the specialty claims (ruling 24) | observed: recorded if available, never blocks (FE-04) |
| BD-237 | Renewable-diesel conversion and reversion stress module | observed: recorded if available, never blocks (FE-04) |
| BD-238 | Fleet-wide crosswalk as a public data product (DR-10 default) | observed: recorded if available, never blocks (FE-04) |
| BD-240 | Private leaderboard v1 with a server-side seal root; G-M2PUB-LEADER | observed: recorded if available, never blocks (FE-04) |
| BD-241 | G-M2PUB-USE adoption readout and the separate KILL-GYM-RLREF evaluation *(exempt: outreach)* (decides KILL-GYM-RLREF) | observed: recorded if available, never blocks (FE-04) |
| BD-235 | M2-PILOT exit review *(conditional: pilot-signed)* | observed: recorded if available, never blocks (FE-04) |
| BD-332 | M2′ exhaust and public plausibility records | observed: recorded if available, never blocks (FE-04) |
| BD-350 | P-channel comparison against incumbent rules (§45.9) (decides KILL-WAR-P) | observed: recorded if available, never blocks (FE-04) |
| BD-366 | Track A09 first deliverable: a CVC `DataFitnessCertificate` (G-XT-09, certificate arm) | observed: recorded if available, never blocks (FE-04) |
| BD-367 | Track A10 first deliverable: a ratified policy with an assurance and retirement contract (G-XT-10) | observed: recorded if available, never blocks (FE-04) |

**M3 exit, BD-259:** M3 exit review.

| Producer | Gate, arm, decision or slice | Permitted verdict at this exit |
|---|---|---|
| BD-242 | M2 exit review (the M2-PUBLIC exit) and the §66.8 M3 spending decision | the earlier exit record closed |
| BD-246 | G-ACC-01, G-ACC-02 and the declared local-ledger disposition | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-245 | EPIC production FA bridge; G-M3-FA and the KILL-FA-01 disposition (decider of record BD-126; BD-245.2 writes the M3-scoped refresh record) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-248 | EPIC production `refining-v1` packs and G-M3-MATDB after OPEN-OWN-02 and OPEN-OWN-04 | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-250 | G-SUB-OPT re-run at M3 with every admitted backend | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-251 | EPIC continuous MX2 and MX3s; G-MKT-04 | Pass, with its §66 record or acceptance evidence |
| BD-252 | EPIC `ModelConditional` gating; G-GYM-08 | Pass, with its §66 record or acceptance evidence |
| BD-253 | EPIC `forl-tui`; G-SG-05 across CLI, MCP and TUI | Pass, with its §66 record or acceptance evidence |
| BD-257 | G-WAR-06 replay carry-over (BET-WAR-03) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-333 | M3 Crosscheck and admitted-oracle readout | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-298 | PD matrix (§64.6) as permanent planted cases, phased by killing slice | Pass, with its §66 record or acceptance evidence |
| BD-249 | EPIC dual simplex repair on a measured miss; G-M3-SIMPLEX; KILL-M3-SOLVER *(conditional: measured-miss)* (decides KILL-M3-SOLVER) | Pass, or NotTriggered with the trigger evidence; a pending trigger blocks |
| BD-358 | Track A01 first deliverable: the crude-receipt-and-blend workflow compiled from one digest (G-XT-01) | observed: recorded if available, never blocks (FE-04) |
| BD-359 | Track A02 first deliverable: a two-stage assay-and-operating trial between two similar fouling/yield models (G-XT-02) | observed: recorded if available, never blocks (FE-04) |
| BD-361 | Track A04 first deliverable: an option-value card for storage plus a flexible purchase contract (G-XT-04) | observed: recorded if available, never blocks (FE-04) |
| BD-363 | Track A06 first deliverable: the blinded challenge league rediscovers and shrinks planted defects (G-XT-06) | observed: recorded if available, never blocks (FE-04) |
| BD-370 | Track A03 full protocol set (G-XT-03, M3 arm): CCR/MCR model cards and the remaining protocols | observed: recorded if available, never blocks (FE-04) |

**M4 exit, BD-268:** M4 exit review.

| Producer | Gate, arm, decision or slice | Permitted verdict at this exit |
|---|---|---|
| BD-259 | M3 exit review | the earlier exit record closed |
| BD-262 | Marked Reliability and Capital season qualification: the four checks (FE-21) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-263 | EPIC MILP crude, tank and blend scheduling; G-M4-SCHED (decides KILL-M4-MILP) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-264 | EPIC `forl-capital`; M4 A1 workflow and dev-lane CapitalAllocator scores; M5 confirmation-battery scoring (FE-26); G-CAP-01; G-M4-CAP (decides KILL-CAP-01) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-265 | G-M4-CALIB-MECH (mechanics arm): registration, resolution, proper scoring and the uncalibrated fallback (ADR-028) | Pass, with its §66 record or acceptance evidence |
| BD-267 | EPIC `forl-workforce`: crews, shift patterns, fatigue rules after API RP 755 [U clause], contractors, turnaround surge, approver capacity (ADR-023) (decides KILL-WF-01) | Pass, with its §66 record or acceptance evidence |
| BD-261 | FOIL-1 (turnaround deferral) joins batteries with reliability mechanics (FE-16) | Pass, with its §66 record or acceptance evidence |
| BD-266 | BET-19 offline L3 or MTHS test with M4 and M5 readouts | a recorded readout; the measured verdict itself does not block |
| BD-334 | M4 integrity/workforce, FOIL-1 and the 8/8 planted-defect matrix | Pass, with its §66 record or acceptance evidence |
| BD-315 | G-INTEG-06 upset and outage plausibility (M4) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-323 | UA-FORL-28 RECONV review and W-4 receipt | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-298 | PD matrix (§64.6) as permanent planted cases, phased by killing slice | Pass, with its §66 record or acceptance evidence |
| BD-347 | IW-08 turnaround studio known answers and planned-outage realism | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-346 | Sealed regime-stratified Capital estimator and paired σ pilot | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-287 | G-M4-CALIB-CLAIM (calibration-claim arm): quarterly re-test (ADR-028) *(exempt: forecast)* | observed: recorded if available, never blocks (FE-04) |
| BD-351 | Integrity term ablation on CVC rankings (§21.13) (decides KILL-INTEG-PSTAR) | observed: recorded if available, never blocks (FE-04) |
| BD-364 | Track A07 first deliverable: a decision-sensitive fidelity selector and an exact-policy continuation benchmark (G-XT-07) | observed: recorded if available, never blocks (FE-04) |
| BD-365 | Track A08 first deliverable: centralized versus local procurement and planner/scheduler handoff protocols at matched resources (G-XT-08) | observed: recorded if available, never blocks (FE-04) |
| BD-368 | Track A11 first deliverable: a specialty product with two customer specs, a delayed trial and a backup source (G-XT-11) | observed: recorded if available, never blocks (FE-04) |
| BD-371 | Track A09 transfer atlas (G-XT-09, atlas arm) | observed: recorded if available, never blocks (FE-04) |

**M5 exit, BD-274:** M5 exit review recording the KILL-M5-SCALE decision (decided by BD-335).

| Producer | Gate, arm, decision or slice | Permitted verdict at this exit |
|---|---|---|
| BD-268 | M4 exit review | the earlier exit record closed |
| BD-269 | EPIC W2 company board: `multi-site`; capital `scored` in batteries (FE-26); BET-20; KILL-GYM-SEAT (decides KILL-GYM-SEAT) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-270 | EPIC MX3L behind KILL-GYM-W3: conduct diagnostics, tenant taint walls, `deployable = false` (P-22); G-M5-MARKET (decides KILL-GYM-W3, KILL-MKT-03) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-273 | G-M5-AUTH on null dispatch and on each routed configuration | Pass, with its §66 record or acceptance evidence |
| BD-266 | BET-19 offline L3 or MTHS test with M4 and M5 readouts | a recorded readout; the measured verdict itself does not block |
| BD-335 | G-M5-ADOPT and KILL-M5-SCALE shared adoption denominator (decides KILL-M5-SCALE) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-336 | M5 market admissibility and planted-defect rerun | Pass, with its §66 record or acceptance evidence |
| BD-298 | PD matrix (§64.6) as permanent planted cases, phased by killing slice | Pass, with its §66 record or acceptance evidence |
| BD-334 | M4 integrity/workforce, FOIL-1 and the 8/8 planted-defect matrix | Pass, with its §66 record or acceptance evidence |
| BD-271 | EPIC file adapters as `forl-warrantd` features, only by owner ruling (OPEN-OWN-01, OPEN-OWN-13) *(conditional: owner-ruling)* | observed: recorded if available, never blocks (FE-04) |
| BD-272 | BET-14b on the post-M2 pilot write lane: DC-LAB via LIMS, DC-SCHED as schedule-of-record, DC-WO and DC-DQ CMMS requests (FE-13) *(conditional: pilot-write-lane)* | observed: recorded if available, never blocks (FE-04) |
| BD-287 | G-M4-CALIB-CLAIM (calibration-claim arm): quarterly re-test (ADR-028) *(exempt: forecast)* | observed: recorded if available, never blocks (FE-04) |
| BD-362 | Track A05 first deliverable: two-stage heat/H₂/tankage revamp synthesis against manual candidates (G-XT-05) | observed: recorded if available, never blocks (FE-04) |
| BD-369 | Track A12 first deliverable: a two-site utility and liquidity disruption study with a parent-value card (G-XT-12) | observed: recorded if available, never blocks (FE-04) |

**M6 exit, BD-288:** M6 exit review.

| Producer | Gate, arm, decision or slice | Permitted verdict at this exit |
|---|---|---|
| BD-274 | M5 exit review recording the KILL-M5-SCALE decision (decided by BD-335) | the earlier exit record closed |
| BD-275 | EPIC per-unit L2/L3 admission and the optional `l3-physics` worker | Pass, or Fail/Pending under its registered scoped disposition (named fallback: calibrated L1/L2 path runs, L3 calibration-only; claims withheld) |
| BD-276 | EPIC calibrate-down with decision-oriented surrogate gating (C127); G-M6-CALDOWN; KILL-M6-L3 (decides KILL-M6-L3) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-277 | EPIC index-1 DAE lane | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-278 | G-M6-REPLAY | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-279 | G-M6-EXT | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-337 | M6 DAE, oracle and benchmark readout | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
| BD-298 | PD matrix (§64.6) as permanent planted cases, phased by killing slice | Pass, with its §66 record or acceptance evidence |
| BD-334 | M4 integrity/workforce, FOIL-1 and the 8/8 planted-defect matrix | Pass, with its §66 record or acceptance evidence |
| BD-287 | G-M4-CALIB-CLAIM (calibration-claim arm): quarterly re-test (ADR-028) *(exempt: forecast)* | observed: recorded if available, never blocks (FE-04) |

**Gate-to-producer index.** The index binds the gate keys in the bead sources to the phase and pinned producer.
The graph inventories above govern exit prerequisites, including observational and conditional edges. The registry
remains the source of the per-arm predicate, disposition and evidence contract. An unresolved or failed arm
holds its named claim unless its registered scoped disposition permits a narrower result. Aliases use §66.7.

| First delivery or rerun | Canonical gate or arm | Producer | Permitted disposition |
|---|---|---|---|
| WK0 | G-DATA-SNAP-00:00a | BD-013 | Pass or registered scoped disposition |
| WK0 | G-WS-01 | BD-024 | Pass |
| WK0 | G-DATA-SNAP-00:00b | BD-038 | Pass |
| M0 | G-STORE-01 | BD-294 | Pass |
| M0 | G-SUB-RESOLVE, INT-AS-001 | BD-281 | Pass or registered scoped disposition |
| M0 | G-RT-01:M0 | BD-295 | Pass |
| M0 | INV-RT-03 | BD-042 | Pass |
| M0 | G-SUB-RESOLVE:qty | BD-043 | Pass or registered scoped disposition |
| M0 | G-M0-FORECAST | BD-050 | Pass |
| M0 | G-SP-01:M0 | BD-058 | Pass |
| M0 | G-QTY-01 | BD-290 | Pass |
| M0 | G-TIME-01 | BD-291 | Pass |
| M0 | G-DATA-CADENCE-01 | BD-316 | Pass |
| M0 | G-RET-01, G-RET-02, G-RET-03 | BD-292 | Pass |
| M0 | G-M0-CROSSWALK | BD-072 | Pass |
| M0 | G-DATA-GUARD-01, GRD-PUB-01, GRD-PUB-02, GRD-PUB-03, GRD-PUB-04, GRD-PUB-05, GRD-PUB-06 | BD-297 | Pass |
| M0 | G-M0-FIDELITY | BD-078 | Pass or registered scoped disposition |
| M0 | G-WAR-01:M0 | BD-084 | Pass |
| M0 | G-WAR-02 | BD-085 | Pass or registered scoped disposition |
| M0 | PD-08:M0, PD-01:M0 | BD-317 | Pass or registered scoped disposition |
| M0 | G-SP-08:C0 | BD-061 | Pass |
| M0 | G-NUM-01 | BD-293 | Pass |
| M0 | G-DATA-RIGHTS-01 | BD-296 | Pass or registered scoped disposition |
| M0 | G-SUB-PACK:M0 | BD-100 | Pass or registered scoped disposition |
| M0 | G-VV-RG0-01:M0, G-VV-RG0-03:M0, G-VV-RG0-07:M0, G-VV-RG2-01:M0, G-VV-RG3-01:M0, G-VV-RG5-01:M0, G-VV-RG5-02:M0, G-VV-RGV-03:M0, G-VV-RGR-01:M0, G-VV-RGR-02, G-VV-RGR-03, G-VV-RGR-04, G-VV-RGR-05, G-VV-RGR-06, G-VV-RGR-07, G-VV-RGR-08, G-VV-RGR-09, G-VV-RGO-01, G-VV-RGO-02, G-VV-RGO-03, G-VV-RGO-04 | BD-325 | Pass |
| M0 | G-M0-INTEGRITY | BD-103 | Pass |
| M1 | G-SUB-PACK:M1 | BD-327 | Pass or registered scoped disposition |
| M1 | G-SUB-THERMO:M1 | BD-110 | Pass or registered scoped disposition |
| M1 | G-INTEG-02:M1, G-WF-04:M1 | BD-309 | Pass |
| M1 | G-CRUDE-01, G-PS-01, G-PS-02, G-PS-04, G-PS-06:M1 | BD-300 | Pass |
| M1 | G-TANK-01, G-TANK-02, G-TANK-04, G-SUPPORT | BD-303 | Pass |
| M1 | G-TANK-06 | BD-125 | Pass |
| M1 | G-EMS-01, G-EMS-02 | BD-304 | Pass |
| M1 | G-SUB-FA:M1, G-SUB-FA-RECON:M1, G-SUB-FA-PERF:M1 | BD-126 | Record the measurement |
| M1 | G-MKT-02 | BD-137 | Pass |
| M1 | G-REG-05, G-REG-06:edge-tuples | BD-139 | Pass |
| M1 | G-REG-06:transaction | BD-138 | Pass |
| M1 | G-SUB-OPT:M1 | BD-130 | Pass or registered scoped disposition |
| M1 | G-REG-01 | BD-145 | Pass |
| M1 | G-HSE-01, G-HSE-02, G-HSE-03:fixture | BD-306 | Pass |
| M1 | G-SR-IDENT, G-SR-IDENT-TEST, G-CLK-ORDER, G-CLK-AXIS | BD-305 | Pass |
| M1 | G-PLAN-SURR:M1, G-MKT-06 | BD-310 | Pass or registered scoped disposition |
| M1 | G-SP-05, G-SR-TWIN:M1 | BD-151 | Pass |
| M1 | G-SP-03b:M1 | BD-324 | Pass or registered scoped disposition |
| M1 | G-SP-ADMIT:M1 | BD-302 | Pass or registered scoped disposition |
| M1 | G-SP-LEVER | BD-318 | Pass |
| M1 | G-SP-04 | BD-122 | Pass |
| M1 | G-PS-03, G-PS-07:M1, G-PS-08:M1, G-PS-09 | BD-301 | Pass or registered scoped disposition |
| M1 | G-SP-01:M1 | BD-152 | Pass |
| M1 | G-SP-03a, G-SP-03b:promoted | BD-153 | Pass or registered scoped disposition |
| M1 | G-SP-06 | BD-154 | Pass |
| M1 | G-SP-07:M1-preparation | BD-155 | Preregistered fixtures; runtime readout begins at M2 |
| M1 | G-SP-08 | BD-156 | Pass |
| M1 | G-SUB-REPLAY | BD-322 | Pass |
| M1 | G-WAR-01:M1 | BD-158 | Pass |
| M1 | G-HSE-03:in-season | BD-373 | Pass on the in-season arm; composite G-HSE-03 after :fixture (BD-306) and :in-season |
| M1 | G-GYM-10:kernel | BD-319 | Pass |
| M1 | G-GYM-04:M1 | BD-163 | Pass |
| M1 | G-GYM-02 | BD-168 | Pass |
| M1 | G-TANK-05 | BD-341 | Pass or registered scoped disposition |
| M1 | G-GYM-03 | BD-169 | Pass |
| M1 | G-GYM-01 | BD-170 | Pass |
| M1 | G-GYM-06 | BD-171 | Pass |
| M1 | G-GYM-07 | BD-172 | Pass |
| M1 | G-MKT-01 | BD-173 | Pass or registered scoped disposition |
| M1 | G-MKT-03 | BD-174 | Pass |
| M1 | G-M1-RECON | BD-177 | Pass or registered scoped disposition |
| M1 | G-REG-02, G-TIE-LIFT, G-SG-06 | BD-307 | Pass |
| M1 | G-GYM-12 | BD-340 | Pass or registered scoped disposition |
| M1 | FIRST-CONTRAST | BD-185 | Pass |
| M1 | G-Q001 | BD-187 | Pass |
| M1 | G-CVC-02 | BD-191 | Pass or registered scoped disposition |
| M1 | G-M1-REVEALED-SLATE | BD-192 | Pass or registered scoped disposition |
| M1 | G-M1-HINDCAST-W1 | BD-193 | Pass or registered scoped disposition |
| M1 | G-M1-ANCHOR-LIFT | BD-194 | Pass or registered scoped disposition |
| M1 | G-CVC-01, G-REG-03, G-REG-04 | BD-321 | Pass or registered scoped disposition |
| M1 | G-SG-08 | BD-320 | Pass or registered scoped disposition |
| M1 | G-SG-10 | BD-343 | Pass |
| M1 | G-SG-05:M1 | BD-201 | Pass |
| M1 | G-SG-09 | BD-339 | Pass |
| M1 | G-GYM-10 | BD-372 | Pass |
| M1 | G-SG-01:M1 | BD-202 | Pass or registered scoped disposition |
| M1 | G-SG-02 | BD-203 | Pass or registered scoped disposition |
| M1 | G-SG-03, G-SG-04 | BD-204 | Pass or registered scoped disposition |
| M1 | G-WAR-03 | BD-205 | Pass or registered scoped disposition |
| M1 | G-RT-01:M1 | BD-311 | Pass |
| M1 | G-RET-04, G-RET-05, G-RET-06, G-RET-07, G-RET-08, G-DISC | BD-299 | Pass or registered scoped disposition |
| M1 | G-SEC-01 | BD-308 | Pass |
| M1 | G-VV-RG0-01:M1, G-VV-RG0-02, G-VV-RG0-03:M1, G-VV-RG0-04, G-VV-RG0-05, G-VV-RG0-06:M1, G-VV-RG0-07:M1, G-VV-RG1-01:M1, G-VV-RG1-02, G-VV-RG2-01:M1, G-VV-RG2-02:M1, G-VV-RG2-03:M1, G-VV-RG2-04:M1, G-VV-RG3-01:M1, G-VV-RG3-02, G-VV-RG3-03, G-VV-RG3-04, G-VV-RG3-05, G-VV-RG3-06:M1, G-VV-RG4-01, G-VV-RG4-02, G-VV-RG4-03:M1, G-VV-RG5-01:M1, G-VV-RG5-02:M1, G-VV-RG5-03:M1, G-VV-RGV-01:M1, G-VV-RGV-02:M1, G-VV-RGV-03:M1, G-VV-RGX-01:M1, G-VV-RGX-02:M1, G-VV-RGX-03:M1, G-VV-RGX-04, G-VV-RGX-05:M1, G-VV-RGX-06:M1, G-VV-RGR-01:M1, G-VV-RGR-10 | BD-326 | Per-arm verdict; scoped only where registered |
| M1 | PD-01:M1, PD-02, PD-03, PD-04, PD-05, PD-06, PD-08:M1 | BD-298 | Pass |
| M1 | G-XT-03:M1 | BD-360 | observed (ADR-029; Pass needed only for the track's own claim) |
| M2 shared | G-M1-ANCHOR-LIFT:M2 | BD-338 | Record the measurement |
| M2 shared | G-GYM-05 | BD-215 | Pass or registered scoped disposition |
| M2 shared | G-GYM-04 | BD-216 | Pass or registered scoped disposition |
| M2 shared | G-VV-RG2-06 | BD-217 | Pass |
| M2 shared | G-MKT-05:M2 | BD-284 | Pass or registered scoped disposition |
| M2 shared | G-SUB-THERMO:M2 | BD-285 | Pass or registered scoped disposition |
| M2 shared | PK-10 | BD-329 | Pass or registered scoped disposition |
| M2 shared | G-SP-07:M2, G-VV-RG2-05:M2 | BD-328 | Record the measurement |
| M2 shared | G-SUB-FA:M2, G-SUB-FA-RECON:M2, G-SUB-FA-PERF:M2 | BD-221 | Record the measurement |
| M2 shared | G-SG-05:M2 | BD-226 | Pass |
| M2 shared | G-VV-RG1-01:M2, G-VV-RG1-03:M2, G-VV-RG2-02:M2, G-VV-RG2-04:M2, G-VV-RG5-03:M2, G-VV-RGX-03:M2, G-VV-RGX-06:M2, G-TANK-03, G-HSE-04, G-CON-01, G-CON-02, G-SR-TWIN:M2, G-SG-01:M2, G-GYM-11, G-SG-10:M2 | BD-330 | Per-arm verdict; scoped only where registered |
| M2 pilot | G-DATA-01 | BD-228 | Pass or NotTriggered |
| M2 pilot | G-DATA-02, G-SEC-02 | BD-229 | Pass or NotTriggered |
| M2 pilot | GRD-CONDUCT-01 | BD-331 | Pass or NotTriggered |
| M2 pilot | G-DATA-03 | BD-230 | Pass or NotTriggered |
| M2 pilot | G-M2P-PARITY | BD-231 | Pass or registered scoped disposition |
| M2 pilot | G-M2P-FINDING, G-M2P-PROG | BD-232 | Pass or registered scoped disposition |
| M2 pilot | G-WAR-04 | BD-233 | Pass or registered scoped disposition |
| M2 pilot | G-WAR-05 | BD-234 | Pilot exit observes; Pending keeps A2 + P |
| M2 public | G-M2PUB-SPEC | BD-236 | M2 exit observes; predicate governs claim |
| M2 public | G-M2PUB-HINDCAST | BD-239 | M2 exit observes; predicate governs claim |
| M2 public | G-EMS-03, G-VV-RGV-01:M2-PUBLIC, G-VV-RGV-02:M2-PUBLIC | BD-332 | M2 exit observes; predicate governs claim |
| M2 public | G-M2PUB-LEADER | BD-240 | M2 exit observes; predicate governs claim |
| M2 public | G-M2PUB-USE | BD-241 | M2 exit observes; predicate governs claim |
| M2 shared | G-XT-09:M2 | BD-366 | observed (ADR-029; Pass needed only for the track's own claim) |
| M2 shared | G-XT-10 | BD-367 | observed (ADR-029; Pass needed only for the track's own claim) |
| M3 | G-M3-FA | BD-245 | Pass or registered scoped disposition |
| M3 | G-ACC-01, G-ACC-02 | BD-246 | Pass or registered scoped disposition |
| M3 | G-M3-MATDB | BD-248 | Pass or registered scoped disposition |
| M3 | G-M3-SIMPLEX-P, G-M3-SIMPLEX | BD-249 | Pass or NotTriggered |
| M3 | G-SUB-OPT:M3 | BD-250 | Pass or registered scoped disposition |
| M3 | G-MKT-04 | BD-251 | Pass |
| M3 | G-GYM-08 | BD-252 | Pass |
| M3 | G-SG-05:M3 | BD-253 | Pass |
| M3 | G-VV-RG0-06:M3, G-VV-RG1-03:M3, G-VV-RG2-03:M3, G-VV-RG2-04:M3, G-VV-RG2-05:M3, G-VV-RG3-06:M3, G-VV-RG4-03:M3, G-VV-RG5-03:M3, G-VV-RGX-05:M3, G-SP-07:M3, G-SP-ADMIT:M3 | BD-333 | Per-arm verdict; scoped only where registered |
| M3 | G-WAR-06 | BD-257 | Pass or registered scoped disposition |
| M3 | G-XT-01 | BD-358 | observed (ADR-029; Pass needed only for the track's own claim) |
| M3 | G-XT-02 | BD-359 | observed (ADR-029; Pass needed only for the track's own claim) |
| M3 | G-XT-04 | BD-361 | observed (ADR-029; Pass needed only for the track's own claim) |
| M3 | G-XT-06 | BD-363 | observed (ADR-029; Pass needed only for the track's own claim) |
| M3 | G-XT-03:M3 | BD-370 | observed (ADR-029; Pass needed only for the track's own claim) |
| M4 | G-INTEG-06 | BD-315 | Pass or registered scoped disposition |
| M4 | MARKED-SEASON-CHECKS | BD-262 | Pass or registered scoped disposition |
| M4 | G-M4-SCHED | BD-263 | Pass or registered scoped disposition |
| M4 | W-4 | BD-323 | Pass or registered scoped disposition |
| M4 | G-CAP-01, G-M4-CAP | BD-264 | Pass or registered scoped disposition |
| M4 | G-M4-CALIB-MECH | BD-265 | Pass |
| M4 | G-M4-CALIB-CLAIM | BD-287 | Observed quarterly; named uncalibrated fallback |
| M4 | G-TA-01, G-TA-02 | BD-347 | Pass or registered scoped disposition |
| M4 | G-XT-07 | BD-364 | observed (ADR-029; Pass needed only for the track's own claim) |
| M4 | G-XT-08 | BD-365 | observed (ADR-029; Pass needed only for the track's own claim) |
| M4 | G-XT-11 | BD-368 | observed (ADR-029; Pass needed only for the track's own claim) |
| M4 | G-XT-09:M4 | BD-371 | observed (ADR-029; Pass needed only for the track's own claim) |
| M4 | G-INTEG-01, G-INTEG-02:M4, G-INTEG-03, G-INTEG-05, G-HSE-05, G-WF-01, G-WF-02, G-WF-03, G-WF-04:M4, G-PS-08:M4, G-VV-RGX-01:M4, G-VV-RG2-02:M4, G-VV-RG2-05:M4, G-VV-RGV-02:M4, G-SP-ADMIT:M4, PD-07 | BD-334 | Pass |
| M5 | G-M5-ADOPT | BD-335 | Pass or registered scoped disposition |
| M5 | G-M5-W2 | BD-269 | Pass or registered scoped disposition |
| M5 | G-M5-MARKET | BD-270 | Pass or registered scoped disposition |
| M5 | G-MKT-05:M5, G-MKT-07, G-WAR-07 | BD-336 | Pass |
| M5 | G-M5-AUTH | BD-273 | Pass |
| M5 | G-XT-05 | BD-362 | observed (ADR-029; Pass needed only for the track's own claim) |
| M5 | G-XT-12 | BD-369 | observed (ADR-029; Pass needed only for the track's own claim) |
| M6 | G-M6-CALDOWN | BD-276 | Pass or registered scoped disposition |
| M6 | G-M6-REPLAY, G-SUB-REPLAY:M6 | BD-278 | Pass or registered scoped disposition |
| M6 | G-VV-RG1-04, G-VV-RG2-05:M6, G-PS-06:M6, G-PLAN-SURR:M6, G-SP-ADMIT:M6 | BD-337 | Pass or registered scoped disposition |
| M6 | G-M6-EXT | BD-279 | Pass or registered scoped disposition |

**Kill-to-decider index.** The decider runs or reconciles the §67.2 trigger measurements. Its WP phase shows when the
decision becomes available. The register governs recurring checks. A dependent exit accepts Fired only with the named
fallback passed (§70.2 rule 6). Use the exit inventory for whether Pending blocks.

| Canonical kill | Decider WP phase | Decider | Decision record |
|---|---|---|---|
| KILL-M0-1 | M0 | BD-104 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-SP-TRACT | M1 | BD-213 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-GYM-PAIR | M1 | BD-186 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-CVC | M1 | BD-192 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-MKT-01 | M1 | BD-136 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-MKT-02 | M2 | BD-330 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-MKT-03 | M5 | BD-270 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-MKT-04 | M1 | BD-135 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-M1-RECON | M1 | BD-177 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-M1-ARCH | M1 | BD-193 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-M2-OVERLAY | M2-PILOT | BD-232 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-GYM-RLREF | M2-PUBLIC | BD-241 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-GYM-MARK | M2 | BD-216 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-GYM-ORDERS | M2 | BD-227 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-GYM-SEAT | M5 | BD-269 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-GYM-W3 | M5 | BD-270 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-M3-SOLVER | M3 | BD-249 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-FA-01 | M1 | BD-126 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-M4-MILP | M4 | BD-263 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-M5-SCALE | M5 | BD-335 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-M6-L3 | M6 | BD-276 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-WAR-P | M2 | BD-350 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-WAR-E | M2 | BD-223 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-SG-Q | M1 | BD-204 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-SG-ROBOT | M1 | BD-202 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-VV-CEREMONY | M1 | BD-212 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-VV-FOOLED | M0 (recorded at every exit from M0; §67.2 "M0 onward") | BD-087 | Fired, NotFired or Pending (§70.2 rule 6) at each exit for its phase scope; a cited `Revoked` row fails the exit (§67.3) |
| KILL-VV-EXPLOIT | M1 | BD-209 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-VV-COST | WK0 (measured; binds M1+ per §67.2) | BD-026 | NotFired or Pending at WK0; Fired, NotFired or Pending from M1 |
| KILL-VV-MUTANT | M1 | BD-211 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-RET-MAP | M1 | BD-349 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-RET-ALARM | M1 | BD-299 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-RET-LEDGER | M2 | BD-338 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-PS-FCC-HB | M1 | BD-300 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-INTEG-PSTAR | M4 | BD-351 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-WF-01 | M4 | BD-267 (BD-267.4 records NotFired or Pending; the turnaround half and any Fired are in BD-347.1's M4-scoped completion record citing BD-267.4's digest; BD-268 reads that record) | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-CAP-01 | M4 | BD-264 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-FLG-01 | M0 | BD-281 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-FLG-02 | M1 | BD-110 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-RT-01 | M0 | BD-295 | Fired, NotFired or Pending (§70.2 rule 6) |
| KILL-STORE-01 | M0 | BD-294 | Fired, NotFired or Pending (§70.2 rule 6) |

KILL-VV-COST is measured from WK0 by BD-026 and binds from M1 (§67.2): its decision record reads NotFired or Pending
at WK0, and Fired, NotFired or Pending from M1. BD-280 records it at WK0. From M1 every exit (BD-213,
BD-242, BD-259, BD-268, BD-274, BD-288) records BD-026's latest KILL-VV-COST decision for its phase window,
and every exit from M0 records BD-087's current KILL-VV-FOOLED decision for its phase scope. These are exit terms,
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
   and milestone closure read the real owners. BD-036 refuses a bead whose change falls outside its WP's owner set.
   Tests and fixtures in `forl-vv` are the one standing exception, and that exception never grants permission to
   change the production crate under test. Domain work stays in its production crate; a header is amended, never the
   code moved (EDR DL-02).
2. A WP never spans phases. Work that does is split, and the later part is its own WP.
3. Exempt work (outreach, archive, forecast, blind-vintage) sits in ordinary WPs and is labelled per bead.
4. Gates resolve to §66 plus its explicit delegation of the G-VV tier gates to §64.5; kills to §67, bets to §3 (and
   §67.4), ruling ids to §69 and refusals to §60.9. WP, acceptance and exit tables use canonical ids; local evidence
   is named by its producer bead or receipt path. L-GATE (BD-086) checks every canonical gate or phase arm against a
   phase-eligible producer in `gate=` or a named scoped disposition. Each §67.2 kill has a `kill=` decider in the bead
   DSL that runs or reconciles its trigger measurement at or before the registered phase. The decider records Fired,
   NotFired or Pending (§70.2 rule 6). The source check enforces coverage, acceptance naming and phase eligibility.
   Cited-only rows remain fail-closed. Each exit carries the producer edges below. L-PRED binds acceptance to the
   registry predicate and digest and detects local threshold overrides. This Part schedules the predicates.
5. M3–M6 WPs hold epic beads. Each is split into beads of one week or less at the preceding phase's exit, under the
   rules of §72.2, before any of its work is claimed.

### 71.3 The work-package table

| WP | Name | Codename | Phase | Owner crates and features | Prerequisite WPs (reduced) | Acceptance gates | Beads |
|---|---|---|---|---|---|---|---|
| WP-WK0-01 | Archive, owner packet, forecasts and outreach | Fenceline, Retain | WK0 | xtask (archive runbook), docs/owner, docs/delivery | — | G-DATA-SNAP-00; registered arms in §70.17 | BD-001–BD-020, BD-289, BD-342 (22) |
| WP-WK0-02 | Workspace skeleton and Piperack foundations | Piperack, Crosscheck | WK0 | forl-types, forl-registry, forl-runtime, forl-store, forl-src, xtask | WK0-01 | G-WS-01, FS leaf-closure receipt (BD-028); registered arms in §70.17 | BD-021–BD-038, BD-375 (19) |
| WP-WK0-03 | WK0 exit | Crosscheck | WK0 | — | WK0-02 | WK0 exit record | BD-280 (1) |
| WP-M0-01 | Substrate admission | Piperack, Flange | M0 | forl-runtime, xtask, forl-store (G-STORE-01, BD-294); forl-fsim-worker (conditional: BD-040) | WK0-02 | G-SUB-RESOLVE (alias G-RESOLVE), INT-AS-001, G-RT-01; registered arms in §70.17 | BD-039–BD-042, BD-281, BD-294–BD-295 (7) |
| WP-M0-02 | Quantities and wire | Piperack, Flange | M0 | forl-qty, forl-wire, xtask (the §56.1 confinement lint; the `JobBudgetDecl` parity check) | M0-01 | G-SUB-RESOLVE:qty (BD-043; L-4 and the §56.1 `fs_qty::` lint on the direct path, BD-040 slice (a) parity on F-TOOL; joined with BD-281's record at BD-104) | BD-043–BD-045 (3) |
| WP-M0-03 | Retain M0: claims and M0-FORECAST | Retain | M0 | forl-claim (forecast registrations live in claim + store) | M0-02 | G-M0-FORECAST; registered arms in §70.17 | BD-046–BD-051 (6) |
| WP-M0-04 | Cutpoint and Tieout core | Cutpoint, Tieout, Shadow Refinery | M0 | forl-basis, forl-stream, forl-balance, forl-clock | M0-03 | ADR-026 property test (§0.8); registered arms in §70.17 | BD-052–BD-060, BD-290–BD-291, BD-376 (12) |
| WP-M0-05 | Fenceline ingest | Fenceline | M0 | forl-ingest | M0-03 | G-M0-INTEGRITY (ingest arms); registered arms in §70.17 | BD-062–BD-069, BD-292, BD-312, BD-316, BD-345, BD-348 (13) |
| WP-M0-06 | Crosswalk, site table and fidelity | Fenceline | M0 | forl-crosswalk, forl-public (site table, §52.6 product views) | M0-05 | G-M0-CROSSWALK, G-M0-FIDELITY; registered arms in §70.17 | BD-070–BD-078, BD-297, BD-352 (11) |
| WP-M0-07 | Warrant M0: invariants and key custody | Warrant | M0 | forl-warrant (`invariants`), forl-signer (`custody-proof`), forl-registry (class and act schemas) | M0-03 | G-WAR-01, G-WAR-02; registered arms in §70.17 | BD-079–BD-085 (7) |
| WP-M0-08 | Crosscheck M0 | Crosscheck | M0 | forl-vv (`vv-m0`; `registries/fixtures.toml`), forl-registry (BD-086's typed rows and load lints for `gates.toml`, `gate_runs.toml` and the `forl-claims.json` claim rows), xtask (determinism lint) | M0-04 | G-VV-RG0-*, RGR lints, C0 cross-ISA replay; registered arms in §70.17 | BD-061, BD-086–BD-093, BD-293, BD-296, BD-317, BD-353 (13) |
| WP-M0-09 | The two M0 spikes (outside the workspace) | Crosscheck, Slate | M0 | spikes/ (scratch; no production manifest) | M0-01 | G-SP-03a/G-SP-03b spike, BET-02, BET-06 | BD-094–BD-097 (4) |
| WP-M0-10 | Flange M0, CLI and integrity gate | Flange, Sightglass | M0 | forl-matdb (manifest), forl-fsim-worker (parity), forl-cli | M0-06, M0-07, M0-08 | G-SUB-PACK (fixtures), G-M0-INTEGRITY; registered arms in §70.17 | BD-098–BD-103, BD-325 (7) |
| WP-M0-11 | M0 exit | Crosscheck | M0 | — | WK0-03, M0-09, M0-10 | M0 exit record | BD-104 (1) |
| WP-M1-01 | Cutpoint II: assays, contaminants, thermo bridge | Cutpoint, Pipestill, Flange | M1 | forl-assay, forl-thermo-bridge; forl-matdb `assay`; forl-gym-contract (actor contract) | M0-10 | G-SUB-THERMO; registered arms in §70.17 | BD-105–BD-110, BD-140, BD-327 (8) |
| WP-M1-02 | Pipestill L1 world | Pipestill | M1 | forl-unitops, forl-flowsheet, forl-emissions (`co2-so2`) | M1-01 | G-SP-01, G-SP-04; registered arms in §70.17 | BD-111–BD-121, BD-300, BD-309 (13) |
| WP-M1-03 | Gantry and the C0 ledger | Gantry, Treasury | M1 | forl-tankage, forl-ledger, forl-fa-bridge (prequal) | M1-02 | G-FA (non-blocking prequal); registered arms in §70.17 | BD-123–BD-126, BD-282, BD-303–BD-304 (7) |
| WP-M1-05 | Retain M1: calibration scoring | Retain | M1 | forl-calib (`scoring`) | M0-05 | M0 forecasts scored | BD-131–BD-132 (2) |
| WP-M1-06 | Contango, Netback and Gazette | Contango, Netback, Gazette | M1 | forl-market, forl-calib-market, forl-contract, forl-rulebook | M1-05 | BET-07, G-MKT-02, G-REG-01 inputs; registered arms in §70.17 | BD-133–BD-139 (7) |
| WP-M1-04 | Slate: plans and certified solves | Slate | M1 | forl-plan, forl-opt | M0-09, M1-03, M1-06 | G-SUB-OPT (alias G-OPT); registered arms in §70.17 | BD-127–BD-130, BD-377 (5) |
| WP-M1-07 | Shadow Refinery: sealed worlds | Shadow Refinery, Shakedown | M1 | forl-truth, forl-observe, forl-events, forl-plannermodel, forl-world, forl-scenario | M1-04 | G-SP-01/03/05/06/07/08, G-REG-01; registered arms in §70.17 | BD-122, BD-141–BD-157, BD-283, BD-301–BD-302, BD-305–BD-306, BD-310, BD-318, BD-322, BD-324 (27) |
| WP-M1-08 | Shakedown core: seasons, cards, marks, casts, foils | Shakedown, Warrant | M1 | forl-gym, forl-marks, forl-baselines; forl-warrant `full`; forl-events `hse` (in-season arm) | M1-07 | G-GYM-01/02/03/06/07, G-MKT-01/03; registered arms in §70.17 | BD-158–BD-175, BD-179–BD-180, BD-319, BD-341, BD-373 (23) |
| WP-M1-09 | Tieout reconciliation and attribution | Tieout, Sightglass | M1 | forl-recon (G-REG-02 arms tested in `forl-rulebook`; G-SG-06 owner `forl-surface`, §66.9) | M1-08 | G-M1-RECON, BET-13 fixtures; registered arms in §70.17 | BD-176–BD-178, BD-181–BD-182, BD-307 (6) |
| WP-M1-10 | Arena dev lane and the first claim | Shakedown | M1 | forl-arena (dev) | M1-09 | StudyDecl endpoint, first claim, G-Q001 (GATE-Q001); registered arms in §70.17 | BD-183–BD-187, BD-340 (6) |
| WP-M1-11 | Fenceline products: archetypes, CVC, hindcasts | Fenceline, Shadow Refinery | M1 | forl-archetype; forl-public `archetype`, `recon` | M1-10 | G-M1-REVEALED-SLATE, G-M1-HINDCAST-W1, G-M1-ANCHOR-LIFT; registered arms in §70.17 | BD-188–BD-195, BD-313 (9) |
| WP-M1-12 | Sightglass M1: surface, CLI and minimal MCP | Sightglass | M1 | forl-surface, forl-render, forl-cli `surface`, forl-mcp (`minimal`); forl-gym `handoff` (integrated arm) | M1-11 | G-SG-01..05 (staged), G-SG-09/10, G-WAR-03; registered arms in §70.17 | BD-196–BD-205, BD-320–BD-321, BD-339, BD-343–BD-344, BD-372 (16) |
| WP-M1-13 | Crosscheck M1 | Crosscheck | M1 | forl-verify, forl-conformance, forl-vv (`vv-m1`) | M1-12 | G-VV-RG2-01, BET-15, BET-16, KILL-VV-CEREMONY; registered arms in §70.17 | BD-206–BD-212, BD-298–BD-299, BD-308, BD-311, BD-326, BD-349 (13) |
| WP-M1-15 | Gantry lab: the method-faithful virtual laboratory slice (ADR-029) | Gantry, Retain | M1 | forl-lab (`lab` first slice); forl-claim `TestMethodId` and `MethodObservable`; registries/test_methods.toml | M1-03 | G-XT-03 (M1 arm, observed) | BD-354, BD-360 (2) |
| WP-M1-14 | M1 exit | Crosscheck | M1 | — | M0-11, M1-13 | M1 exit record | BD-213 (1) |
| WP-M2-01 | Confirmation lane and commercial fixtures | Shakedown, Netback, Treasury, Fenceline | M2 | forl-arena `confirmation`, forl-geo-sa; forl-public `geo-sa`; forl-unitops `oracle-only` (test-only) | M1-13 | G-GYM-04, G-GYM-05, G-SUB-FA prequal close, G-MKT-05, G-VV-RG2-06, G-SUB-THERMO (M2 arm); registered arms in §70.17 | BD-214–BD-221, BD-284–BD-285, BD-328–BD-329, BD-338 (13) |
| WP-M2-02 | Warrant M2 and what-if | Warrant, Shadow Refinery, Sightglass | M2 | forl-signer `ceremony`, forl-warrantd (dormant), forl-dispatch-null, forl-whatif, forl-policy; forl-mcp `full` | M2-01 | G-SG-05 re-run, BET-10; registered arms in §70.17 | BD-222–BD-227, BD-286, BD-330, BD-350 (9) |
| WP-M2-03 | M2-PILOT: site shadow overlay (conditional on a signed pilot) | Tieout, Fenceline, Warrant | M2-PILOT | forl-recon `rcn0-parity`; deployment tooling | M1-14, M2-02 | G-DATA-01..03, G-M2P-PARITY, G-M2P-FINDING, G-M2P-PROG, G-WAR-04, G-WAR-05; registered arms in §70.17 | BD-228–BD-235, BD-331 (9) |
| WP-M2-04 | M2-PUBLIC (M2′): specialty depth, hindcasts, board | Fenceline, Shadow Refinery, Shakedown | M2-PUBLIC | forl-archetype (specialty), forl-public; forl-unitops `specialty-l1` (lubes and asphalt cards) | M2-01 | G-M2PUB-HINDCAST, G-M2PUB-SPEC, G-M2PUB-LEADER, G-M2PUB-USE; registered arms in §70.17 | BD-236–BD-241, BD-332, BD-374 (8) |
| WP-M2-06 | Tracks A09 (certificate arm) and A10 (ADR-029; observed) | Retain, Warrant | M2 | forl-claim `data-fitness`; forl-calib; forl-policy `assurance`; forl-warrant | M2-02 | G-XT-09 (certificate arm), G-XT-10 | BD-366–BD-367 (2) |
| WP-M2-05 | M2 exit | Crosscheck | M2 | — | M1-14, M2-02 | M2 exit record | BD-242 (1) |
| WP-M3-01 | Treasury: books, title, FA production (epic beads) | Treasury | M3 | forl-treasury; forl-world `books`; forl-fa-bridge `production` | M2-05 | G-ACC-01/02, G-M3-FA, KILL-FA-01; registered arms in §70.17 | BD-243–BD-247 (5) |
| WP-M3-02 | Packs, solver on measured miss, MX2 (epic beads) | Flange, Slate, Contango | M3 | forl-matdb `packs`; forl-opt `dual-simplex`; forl-market MX2 | M2-05 | G-M3-MATDB, G-SUB-OPT re-run, G-MKT-04; registered arms in §70.17 | BD-248–BD-251 (4) |
| WP-M3-03 | Gym M3, surfaces, renewables (epic beads; BD-255/256/258 are optional public continuations and do not block BD-259; BD-254 is a required deliverable that is not an exit prerequisite, and no surface claims corpus search before it closes) | Shakedown, Sightglass, Flange, Warrant, Pipestill | M3 | forl-tui, forl-search-worker, forl-gymnasium; forl-unitops (renewables cards, §17) | M2-04, M3-01, M3-02 | G-GYM-08, G-SG-05 (three surfaces), G-WAR-06, BET-17; registered arms in §70.17 | BD-252–BD-258, BD-333 (8) |
| WP-M3-05 | Tracks A01, A02, A04, A06 and the A03 full set (ADR-029; observed) | Sightglass, Retain, Slate, Crosscheck, Shakedown, Gantry | M3 | forl-compile; forl-voi; forl-plan `rights-graph`; forl-vv and forl-baselines `challenge`; forl-lab full | M1-15, M3-01, M3-02 | G-XT-01, G-XT-02, G-XT-03 (M3 arm), G-XT-04, G-XT-06 | BD-355–BD-356, BD-358–BD-359, BD-361, BD-363, BD-370 (7) |
| WP-M3-04 | M3 exit | Crosscheck | M3 | — | M3-03 | M3 exit record (its beads depend on WP-M3-01, WP-M3-02 and WP-M3-03 directly; the reduced prerequisite column shows M3-03, which depends on the other two; WP-M3-05's track producers are observed) | BD-259 (1) |
| WP-M4-01 | Integrity, reliability and marked seasons (epic beads) | Pipestill, Shakedown | M4 | forl-integrity | M3-04 | FE-21 four checks, KILL-GYM-MARK; registered arms in §70.17 | BD-260–BD-262, BD-314–BD-315, BD-351 (6) |
| WP-M4-02 | Scheduling (epic beads) | Slate, Gantry | M4 | forl-plan `scheduling` | M3-04 | G-M4-SCHED, KILL-M4-MILP; registered arms in §70.17 | BD-263 (1) |
| WP-M4-03 | Revamp: capital and calibration (epic beads) | Revamp, Retain | M4 | forl-capital, forl-calib; forl-claim (registries); forl-render and forl-surface (forecast-consuming surfaces) | M4-01 | G-CAP-01, G-M4-CAP, G-M4-CALIB-MECH, G-M4-CALIB-CLAIM, BET-19; registered arms in §70.17 | BD-264–BD-266, BD-287, BD-323, BD-346 (6) |
| WP-M4-04 | People and the turnaround studio (epic beads) | Shadow Refinery | M4 | forl-workforce; forl-world `workforce`; forl-plan `scheduling`; forl-integrity; forl-archetype (read as data for G-TA-02) | M4-01, M4-02 | ADR-023 first slice; G-TA-01, G-TA-02 | BD-267, BD-347 (2) |
| WP-M4-06 | Tracks A07, A08, A11 and the A09 atlas (ADR-029; observed) | Retain, Shakedown, Netback, Gantry | M4 | forl-voi `fidelity`; forl-gym and forl-arena `coordination`; forl-contract and forl-lab `qualification`; forl-calib `transfer-atlas` | M2-06, M3-05, M4-03, M4-04 | G-XT-07, G-XT-08, G-XT-09 (atlas arm), G-XT-11 | BD-364–BD-365, BD-368, BD-371 (4) |
| WP-M4-05 | M4 exit | Crosscheck | M4 | — | M4-03, M4-04 | M4 exit record; registered arms in §70.17 | BD-268, BD-334 (2) |
| WP-M5-01 | Whole company and regional market (epic beads) | Shakedown, Revamp, Contango | M5 | forl-world `multi-site`, `regional-market`; forl-capital `scored`; forl-market (regional-market kernel) | M4-05 | G-M5-W2 (BET-20), KILL-GYM-SEAT, G-M5-MARKET, KILL-GYM-W3, G-M5-ADOPT and KILL-M5-SCALE (BD-335); registered arms in §70.17 | BD-269–BD-270, BD-335–BD-336 (4) |
| WP-M5-02 | Dispatch by ruling and authority at scale (epic beads) | Warrant | M5 | forl-dispatch-{etrm-file, nomination-file, lims-req, cmms-req}; forl-warrantd features | M2-03, M5-01 | G-M5-AUTH, BET-14b; registered arms in §70.17 | BD-271–BD-273 (3) |
| WP-M5-04 | Tracks A05 and A12 (ADR-029; observed) | Revamp, Treasury, Pipestill | M5 | forl-synth; forl-treasury, forl-capital and forl-flowsheet `frontier` | M3-05, M5-01 | G-XT-05, G-XT-12 | BD-357, BD-362, BD-369 (3) |
| WP-M5-03 | M5 exit | Crosscheck | M5 | — | M5-02 | M5 exit record, recording KILL-M5-SCALE (decided by BD-335) | BD-274 (1) |
| WP-M6-01 | Calibrate-down and the twin of record (epic beads) | Flange, Pipestill, Crosscheck | M6 | forl-fsim-worker `l3-physics`; forl-unitops L2/L3 rungs | M5-03 | G-M6-CALDOWN, G-M6-REPLAY, G-M6-EXT, KILL-M6-L3; registered arms in §70.17 | BD-275–BD-279, BD-337 (6) |
| WP-M6-02 | M6 exit | Crosscheck | M6 | — | M6-01 | M6 exit record | BD-288 (1) |

## 72. The first beads (BD-001 …) with dependencies

### 72.1 Verdict table

| Item | Decision | Label |
|---|---|---|
| Count | 377 beads; WK0 42, M0 84, M1 145; M2 25 shared, 9 pilot and 8 public; M3–M6 epics | **DESIGN** |
| Order | Every dependency is listed earlier in the tables and is in the same or an earlier phase, so table order is a topological order and `br ready` is non-empty from day one. BD ids are pinned and never renumbered: beads added in review (BD-280 onward) sit at their table position | **DESIGN** (verified by the generator) |
| Content | Each bead names what it builds, an acceptance test with a planted defect where it gates, and a logging profile | **DESIGN** |
| Day one | 18 roots, led by the owner packet (BD-001), the ten archive captures (BD-003..BD-012; EP 724 and CSB first) and the archive-store ruling (BD-002); the workspace skeleton (BD-021) follows the packet's delivery (P-02) | **DESIGN** |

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
   reasons are refused (BD-022). No bead closes over an open blocker. Unless the cell names another target, run `cargo
   test -p <crate> --test bd_nnn` in the first owner crate the bead changes, or in `forl-vv` for gate tests once that
   slice exists. Store planted and honest fixtures under `tests/fixtures/bd_nnn/`. Archive, human and other non-Rust
   closes cite the named evidence check, adjudication or receipt verifier. BD-022 verifies the test or evidence check
   and its digest at the close commit, and on its first run re-verifies every close made before it existed (a digest
   that does not reproduce is a finding, never an edit). Closing a bead records that its implementation is done. It
   never records a current qualification: a gate bead's results are immutable, scoped `GateRunRef`s (gate, predicate
   digest, arm, scope and configuration digest, input receipts, window, revision; §66.1), and readiness and exits test
   the required `ReceiptPredicate`, never an issue's closed status (EDR DL-04).
4. **Refusals are outcomes.** A bead whose test ends in a typed refusal, where a refusal is the specified behaviour,
   passes. A bead that clamps, defaults or fabricates to avoid a refusal fails (P-11).
5. **Labels.** `phase:<id>`, `wp:<id>`, `crate:<name>` for each owner crate, `exempt:<kind>` and
   `conditional:<trigger>` where they apply. BD-036 sets them.
6. **Conditional beads** declare a trigger, the bead that produces the trigger evidence, and the event that decides it
   (table below). A resolved negative trigger yields an evidenced NotTriggered close for that scope. A pending trigger
   holds the bead, and the ready-set selector does not offer it. A later positive trigger opens a matching new scope.
   The choice is explicit: one issue per BD id carries append-only execution instances, one per scope (a routed
   configuration, an M4 or M5 readout, a quarter, a pilot scope), each a scoped record keyed by scope digest, never a
   new issue. A new scope never rewrites the NotTriggered record of an earlier one, and re-import stays idempotent
   without collapsing scopes (EDR DL-04).
   BD-036 replays the branch scenarios (direct and F-TOOL toolchains, owner defaults, a signed pilot and no pilot)
   against the §70.17 exits and lints each acceptance prerequisite against the graph or a declared external receipt;
   record each input's producer in the bead DSL with a `P` line. This includes every population family a gate scores,
   card or oracle it checks, registry or receipt it reads and surface it drives. Use the §60.7 registry owners,
   BD-093 for registered oracles and the owner of the fixture for any local check. The generator requires each
   declared producer or named prerequisite to be an ancestor or a declared trigger producer.

| Bead | Trigger | Trigger producer | Decided by | Until decided |
|---|---|---|---|---|
| BD-040 | `leaf-closure-failed` | BD-028 | the BD-028 receipt (WK0): Fail triggers, Pass resolves NotTriggered | held; not offered by the ready-set selector |
| BD-095 | `SP-03-below-30` | BD-094 | BD-094 after one optimization cycle (M0): < 30 triggers; ≥ 30 closes NotTriggered citing the measured receipt | held; not offered by the ready-set selector |
| BD-282 | `owner-ruling` | BD-059 | the OPEN-OWN-18 ADR; no deadline: until ruled, durable C0 outputs stay blocked and development runs on the provisional basis | held; not offered by the ready-set selector |
| BD-286 | `owner-ruling` | BD-222 | the OPEN-OWN-19 custody and algorithm ADR; no deadline: until ruled, test keys only and A2 + P | held; not offered by the ready-set selector |
| BD-228 | `pilot-signed` | BD-016 | the pilot-sponsor decision (OPEN-OWN-03); unsigned at BD-242 resolves NotTriggered for M2, and a later signature opens a new pilot scope | held; not offered by the ready-set selector |
| BD-229 | `pilot-signed` | BD-228 | as BD-228 | held; not offered by the ready-set selector |
| BD-331 | `pilot-signed` | BD-228 | as BD-228 | held; not offered by the ready-set selector |
| BD-230 | `pilot-signed` | BD-228 | as BD-228 | held; not offered by the ready-set selector |
| BD-231 | `pilot-signed` | BD-228 | as BD-228 | held; not offered by the ready-set selector |
| BD-232 | `pilot-signed` | BD-228 | as BD-228 | held; not offered by the ready-set selector |
| BD-233 | `pilot-signed` | BD-228 | as BD-228 | held; not offered by the ready-set selector |
| BD-234 | `pilot-signed` | BD-228 | as BD-228 | held; not offered by the ready-set selector |
| BD-235 | `pilot-signed` | BD-228 | as BD-228 | held; not offered by the ready-set selector |
| BD-249 | `measured-miss` | BD-097, BD-130 | BD-097 (BET-06 miss) or BD-130 (latency miss) triggers, and so does an observed M2 warm-start and SLP benchmark miss against an M3 budget frozen before its run (§26.5; an observed input, not a producer); if BD-097 passes, the ready selector waits for BD-130; NotTriggered only when both receipts show no miss and no such observed miss is recorded | held; not offered by the ready-set selector |
| BD-271 | `owner-ruling` | BD-001 | the OPEN-OWN-01 and OPEN-OWN-13 ADRs; no deadline: under default (a) the adapters are never wired | held; not offered by the ready-set selector |
| BD-272 | `pilot-write-lane` | BD-234, BD-271 | an affirmative signed pilot write-lane clearance under OPEN-OWN-01 (c); none by BD-274 resolves NotTriggered (scoped inactive lane; FE-13) | held; not offered by the ready-set selector |

7. **Epics.** Beads titled EPIC are split before work starts. The split keeps the epic's acceptance as the
   acceptance of its last child. The last child blocks, directly or through its siblings, on every sibling, and
   every bead that depends on the epic also blocks on its last child. BD-036's importer derives those consumer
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
   `SOURCE_GONE` plus the mirror tried. Capture can start before the store ruling (FU-20). BD-289 depends on the
   captures and BD-002 and owns the durable copies and re-hash (arm 00b). Never substitute or fabricate a file.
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
BD-159, BD-140; BD-264.1 → BD-237; each of BD-333.1–BD-333.4 → BD-333's prerequisites. The P3R edges into the WP-M2-02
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
Until BD-036 exists, a bootstrap import follows this contract (a shell `read` loop is not enough: tab splitting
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

- **Beads:** 377 (BD-001–BD-377); **edges:** 1265; **cycles:** 0 (every dependency is listed earlier, so the order is
  a topological order); **backward-phase edges:** 0.
- **Roots (ready on day one):** 18: BD-001, BD-002, BD-003, BD-004, BD-005, BD-006, BD-007, BD-008, BD-009, BD-010,
  BD-011, BD-012, BD-342, BD-014, BD-016, BD-017, BD-018, BD-019.
- **Longest chain:** 54 beads, BD-001 → BD-021 → BD-028 → BD-029 → BD-031 → BD-039 → BD-281 → BD-043 → BD-046 → BD-052
  → BD-054 → BD-056 → BD-376 → BD-105 → BD-111 → BD-119 → BD-120 → BD-142 → BD-144 → BD-149 → BD-151 → BD-283 → BD-324
  → BD-302 → BD-318 → BD-150 → BD-122 → BD-188 → BD-193 → BD-326 → BD-211 → BD-212 → BD-213 → BD-242 → BD-243 → BD-244
  → BD-245 → BD-246 → BD-333 → BD-259 → BD-260 → BD-315 → BD-262 → BD-264 → BD-346 → BD-268 → BD-270 → BD-273 → BD-274
  → BD-275 → BD-276 → BD-278 → BD-279 → BD-288.
- **Longest chain to the M1 exit (BD-213):** 33 beads.
- **Highest fan-out:** BD-159 (`forl-gym`) blocks 26; BD-046 (`forl-claim`) blocks 22; BD-149 (`forl-world`) blocks
  18; BD-062 (Ingest framework) blocks 16; BD-140 (`forl-gym-contract`) blocks 15.
- **Priorities:** P0 173, P1 125, P2 47, P3 31, P4 1.
- **Exempt from the WIP numerator:** 31 (archive 13, blind-vintage 2, forecast 8, outreach 8); **conditional:** 16
  (BD-040, BD-095, BD-282, BD-286, BD-228, BD-229, BD-331, BD-230, BD-231, BD-232, BD-233, BD-234, BD-235, BD-249,
  BD-271, BD-272); **epic (split at the preceding exit):** 21.

| Phase | Beads | Range | Exempt | Conditional | Epic |
|---|---|---|---|---|---|
| WK0 | 42 | BD-001–BD-038, BD-280, BD-289, BD-342, BD-375 | 20 | 0 | 0 |
| M0 | 84 | BD-039–BD-104, BD-281, BD-290–BD-297, BD-312, BD-316–BD-317, BD-325, BD-345, BD-348, BD-352–BD-353, BD-376 | 6 | 2 | 0 |
| M1 | 145 | BD-105–BD-213, BD-282–BD-283, BD-298–BD-311, BD-313, BD-318–BD-322, BD-324, BD-326–BD-327, BD-339–BD-341, BD-343–BD-344, BD-349, BD-354, BD-360, BD-372–BD-373, BD-377 | 1 | 1 | 0 |
| M2 (shared) | 25 | BD-214–BD-227, BD-242, BD-284–BD-286, BD-328–BD-330, BD-338, BD-350, BD-366–BD-367 | 1 | 1 | 0 |
| M2-PILOT | 9 | BD-228–BD-235, BD-331 | 1 | 9 | 0 |
| M2-PUBLIC | 8 | BD-236–BD-241, BD-332, BD-374 | 1 | 0 | 0 |
| M3 | 25 | BD-243–BD-259, BD-333, BD-355–BD-356, BD-358–BD-359, BD-361, BD-363, BD-370 | 0 | 1 | 11 |
| M4 | 21 | BD-260–BD-268, BD-287, BD-314–BD-315, BD-323, BD-334, BD-346–BD-347, BD-351, BD-364–BD-365, BD-368, BD-371 | 1 | 0 | 4 |
| M5 | 11 | BD-269–BD-274, BD-335–BD-336, BD-357, BD-362, BD-369 | 0 | 2 | 3 |
| M6 | 7 | BD-275–BD-279, BD-288, BD-337 | 0 | 0 | 3 |
| **Total** | **377** | BD-001–BD-377 | 31 | 16 | 21 |

A phase range counts every bead of the phase; the §70.17 inventory, not this table, says which ones the exit needs.
In M3, BD-247, BD-254–BD-256, BD-258, BD-355 and BD-356 are M3 beads but not exit prerequisites, and the track
producers BD-358, BD-359, BD-361, BD-363 and BD-370 are observed.

The longest chain runs through the M1 exit (BD-213), the M2 exit and the treasury and FA beads of M3 to the M6 exit.
No outside party sits on it: adoption (BD-241), the M2′ public-depth gates and the pilot are observed by BD-242,
not required, and the §66.8 spending decision is recorded there either way.

### 72.6 Day-one ready set

| Bead | P | Title | WP |
|---|---|---|---|
| BD-001 | 0 | Owner-ruling packet OPEN-OWN-01..21 delivered before Commit 1 (P-02) *(exempt: outreach)* | WP-WK0-01 |
| BD-002 | 0 | Durable archive stores: OPEN-DATA-03 ruling or its default (two operator-owned non-scratch copies on different media, one off-site); WK0 archive runbook (OPEN-DEL-02) *(exempt: archive)* | WP-WK0-01 |
| BD-003 | 0 | Archive STB EP 724 (FED-25) before 2026-12-31 *(exempt: archive)* | WP-WK0-01 |
| BD-004 | 0 | Archive the 2011 EPA refinery ICR (EPA-21, EPA-22) *(exempt: archive)* | WP-WK0-01 |
| BD-005 | 0 | Archive GHGRP Subparts Y, C, P, MM 2010–2023 and the EIP FOIA RY2024 set *(exempt: archive)* | WP-WK0-01 |
| BD-006 | 1 | Archive TRI through RY2024 (EPA-15) *(exempt: archive)* | WP-WK0-01 |
| BD-007 | 1 | Archive the 2023 NEI (EPA-17) *(exempt: archive)* | WP-WK0-01 |
| BD-008 | 0 | Archive HIFLD Aug-2025 (DataLumos, GEO-02) and EIA Atlas mirrors (EIA-25) *(exempt: archive)* | WP-WK0-01 |
| BD-009 | 0 | Archive the CSB investigation corpus (FED-14) *(exempt: archive)* | WP-WK0-01 |
| BD-010 | 1 | Archive DOE CESER hurricane situation reports *(exempt: archive)* | WP-WK0-01 |
| BD-011 | 1 | Archive CEC Fuels Watch historical series (ST-01) *(exempt: archive)* | WP-WK0-01 |
| BD-012 | 1 | Archive StatCan legacy (CA-03), ECCC 2021 oil DB (CA-26), DOE SPR (ASY-12) and COA (ASY-15) *(exempt: archive)* | WP-WK0-01 |
| BD-342 | 1 | OPEN-DATA-02 state and district counsel packet *(exempt: outreach)* | WP-WK0-01 |
| BD-014 | 0 | Forecast-ledger skeleton with external timestamps (IW-18; OPEN-DEL-01) *(exempt: forecast)* | WP-WK0-01 |
| BD-016 | 1 | Pilot outreach packet; OT/cyber review opened (OPEN-OWN-03 default `p_pilot = 0`) *(exempt: outreach)* | WP-WK0-01 |
| BD-017 | 1 | Two independent external reviewers for KILL-M0-1's no-lift arm (OPEN-DEL-03) *(exempt: outreach)* | WP-WK0-01 |
| BD-018 | 1 | Human-throughput budget (P-21, PM-9) | WP-WK0-01 |
| BD-019 | 2 | "Already answered" watch list (P-24) *(exempt: outreach)* | WP-WK0-01 |

On day one these 18 beads can start in parallel; the ten archive captures are among them and wait on no
decision (§49.7). The first wave behind them is the durable-store copy (BD-289, behind the captures and BD-002), and
the workspace skeleton (BD-021) and registry-lock drafts (BD-020) behind the owner packet (BD-001); the workspace
lints and the FS leaf receipt follow BD-021.

### 72.7 Bead tables by work package

#### WP-WK0-01 · Archive, owner packet, forecasts and outreach (WK0; Fenceline, Retain)

Owner crates: xtask (archive runbook), docs/owner, docs/delivery. Gates: G-DATA-SNAP-00; registered arms in §70.17.
Prerequisite WPs: none. Plan sections: §49.7, §69.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-001 | 0 | Owner-ruling packet OPEN-OWN-01..21 delivered before Commit 1 (P-02) *(exempt: outreach)* | — | `registries/owner_rulings.toml` exists with all 21 OPEN-OWN rows plus the owner-routed OPEN-DATA-03, OPEN-DEL-02/03 and OPEN-SEC-01 and OPEN-DEL-01; resolved OPEN-SEC-02 is an evidence-linked Superseded record; `docs/owner/packet.md` is generated from it and opens with the ruling queue (§69.2), dated asks first (OPEN-DATA-03 by 2026-12-15). Each row has question, options, fail-closed default (meta §6 as amended by FE-17 and FE-24), R1 alias where one exists, decide-by, recommendation, cost of the default, reversibility and the beads it blocks. Durable-output blockers 02, 04, 15, 17, 18, 19 are flagged. Delivery is recorded by role and UTC; every default is bound to a digest and marked in force until ADR. Test: a standalone Day-1 checker validates the TOML schema and rejects a planted `Ruled` row without an ADR; BD-032 verifies the compiled parser later. | human gate |
| BD-002 | 0 | Durable archive stores: OPEN-DATA-03 ruling or its default (two operator-owned non-scratch copies on different media, one off-site); WK0 archive runbook (OPEN-DEL-02) *(exempt: archive)* | — | `docs/delivery/wk0_archive.md`: fetch; record URL, UTC, HTTP status, bytes, BLAKE3; capture (00a) writes content-addressed files and a checksum manifest to the archive directory listed in `registries/archive_snapshots.toml`; the durable copies (00b) go to two independent devices on different media, operator-owned, one off-site, neither on scratch (§49.7; scratch storage such as `$BIG_SCRATCH` never counts); the repository keeps locator rows only. The capture beads never wait on this bead (lead ruling, FU-20). Dry run on one small file: both durable copies re-hash equal. The designated archive intake and the two counted durable stores each stay on named non-scratch paths. | archive |
| BD-003 | 0 | Archive STB EP 724 (FED-25) before 2026-12-31 *(exempt: archive)* | — | ARCHIVE pattern (§72.2 rule 9). Calendar-bound: archive before 2026-12-31 (absolute; the day count is derived when read); DESIGN capture target 2026-12-20 (§49.7). Waits on no decision. If any filing is unfetched by 2026-12-24 the bead escalates to the owner with the gap list; the deadline is never met by a partial manifest labelled complete. | archive |
| BD-004 | 0 | Archive the 2011 EPA refinery ICR (EPA-21, EPA-22) *(exempt: archive)* | — | ARCHIVE pattern; manifest counts match the source index for every ICR component file. A pinned extractor emits canonical UTF-8 CSV per table. A second extractor agrees cell for cell; disagreements are listed for re-extraction. Hash the raw `.accdb` and every CSV in `archive_snapshots.toml`. Failed extraction leaves the capture Captured and unavailable to the parser. | archive |
| BD-005 | 0 | Archive GHGRP Subparts Y, C, P, MM 2010–2023 and the EIP FOIA RY2024 set *(exempt: archive)* | — | ARCHIVE pattern, one manifest per reporting year and subpart; the FOIA set is a quarantine-only sub-manifest of WK0-02 (`local:EIP-FOIA-RY2024`) with its own vintage and rights record until its Appendix I row exists. | archive |
| BD-006 | 1 | Archive TRI through RY2024 (EPA-15) *(exempt: archive)* | — | ARCHIVE pattern over the Basic Data Files and the Basic Plus files (App. I EPA-15); a missing Basic Plus file leaves the row `Partial`; refinery NAICS filter recorded as a query, not applied to the archived bytes. | archive |
| BD-007 | 1 | Archive the 2023 NEI (EPA-17) *(exempt: archive)* | — | ARCHIVE pattern; point-source files and documentation archived together: from the `EPA-17` routes in the RR5 CSV, the facility-process by-region zip (`2023nei_facility_process_byregion_21jul2026.zip`, 421 MB at catalogue time) and the SMOKE point flat file (`SmokeFlatFile_POINT_20260720.zip`, FF10) named in §49.7, plus the supporting-data page and any technical support document posted on gaftp [U: TSD status at capture]. Reconcile the manifest to the scoped file list from the 2023 NEI supporting-data page, including any documented missing object. | archive |
| BD-008 | 0 | Archive HIFLD Aug-2025 (DataLumos, GEO-02) and EIA Atlas mirrors (EIA-25) *(exempt: archive)* | — | Apply ARCHIVE to the GEO-02 refinery, POL-terminal and pipeline families. Preserve the complete 415-layer DataLumos inventory and its schema files, with scope, byte budget and provenance per layer. Capture the three petroleum families first. Capture optional layers only within the declared budget. Record Brown Globus and HIFLD Next as mirrors with vintage and lineage. For EIA-25, probe the official FeatureServer and record the observed response (499 Token Required at catalogue time). Log the ArcGIS Online search scope, queries and UTC cutoff before selecting copies. Freeze owner, item and layer ids, as-of date, schema, attribution, terms and EIA lineage for each eligible mirror. Require a match to one of the three petroleum families, inspectable terms, traceable EIA lineage, and schema and units consistent with the matched edition. Record excluded candidates and reasons. Mark missing coverage SOURCE_GONE and name the mirror tried. Mirror membership is [U] until discovery. | archive |
| BD-009 | 0 | Archive the CSB investigation corpus (FED-14) *(exempt: archive)* | — | ARCHIVE pattern; reports, recommendations and videos' metadata (not video bytes unless under the byte budget) with one row per investigation. | archive |
| BD-010 | 1 | Archive DOE CESER hurricane situation reports *(exempt: archive)* | — | ARCHIVE pattern; each SitRep keeps its issue timestamp as `published` in its capture record, mapped to the stamp's `AvailabilityInterval` (§49.6; a date-only issue spans the day and is admitted at its end). | archive |
| BD-011 | 1 | Archive CEC Fuels Watch historical series (ST-01) *(exempt: archive)* | — | ARCHIVE pattern on §49.7 Order 3 (`WK0-08`): the historical weekly workbook that keeps the north/south `Region` split. The capture check confirms Region values other than statewide in historical weeks; if the link resolves only to the current statewide file, record `SOURCE_GONE` with the mirror tried (rule 9). | archive |
| BD-012 | 1 | Archive StatCan legacy (CA-03), ECCC 2021 oil DB (CA-26), DOE SPR (ASY-12) and COA (ASY-15) *(exempt: archive)* | — | ARCHIVE pattern per source; ASY-12 and ASY-15 carry their assay licence rows (FE-23 classes) at capture. | archive |
| BD-289 | 0 | Ingest the ten WK0 captures into the named durable stores (G-DATA-SNAP-00 arm 00b) *(exempt: archive)* | BD-002, BD-003, BD-004, BD-005, BD-006, BD-007, BD-008, BD-009, BD-010, BD-011, BD-012 | Copies every captured snapshot from the archive directory into BD-002's stores (OPEN-DATA-03's ruled stores, or its default of two operator-owned non-scratch copies on different media, one off-site) and re-hashes each copy against the committed manifest; `archive_snapshots.toml` gains the store locators. Liveness: a copy whose manifest differs is refused and named; a scratch path offered as a counted copy is refused. Capture is never redone or edited here; a `SOURCE_GONE` row is carried as captured. | archive |
| BD-013 | 0 | G-DATA-SNAP-00 gate record (alias GATE-DATA-SNAP-00) *(exempt: archive)* | BD-289 | Records arm 00a and the 00b copy evidence (BD-289), and links BD-038's `G-DATA-SNAP-00:00b` receipt, which is appended, never rewritten. Arm 00a: 10/10 corpora accounted for, reported as two counts (archived outside git, and `SOURCE_GONE` naming the mirror tried; a durable metadata record of an unavailable corpus does not archive its bytes, and affected parser and claim exclusions are listed) with manifests, URLs and terms snapshots committed. The 00b copy evidence: BD-289's copies in ≥ 2 independent durable stores. Liveness: the record is refused when any corpus has a single copy or a manifest whose count differs from the index. The arm 00a record includes the earlier internal capture deadline and links the separately re-hashed arm 00b receipt. Each corpus requires a terms snapshot with BLAKE3 and a source-rights row; omit either in the planted control and the capture refuses. Produces G-DATA-SNAP-00:00a (§66.3 predicate). | archive gate |
| BD-342 | 1 | OPEN-DATA-02 state and district counsel packet *(exempt: outreach)* | — | List all 45 Tier-C `tu` rows in `docs/counsel/open_data_02.md`, with source IDs, dated terms digests, public products and fail-closed defaults; TCEQ, SCAQMD, BAAQMD and CEC first. Record delivery by role and UTC, with decide-by before public activation. Apply each ruling to its rights row and PP tag together. Uncleared rows stay internal. | human |
| BD-014 | 0 | Forecast-ledger skeleton with external timestamps (IW-18; OPEN-DEL-01) *(exempt: forecast)* | — | Registration format: target series, resolution source and date, quantity, predictive distribution, author role, UTC. Each counted registration carries two independent RFC 3161 receipts (§52.4) and a public commit hash (OPEN-DEL-01 default); a one-TSA-plus-git record is stored as `SingleTsaPlusGit`, labelled, and never counted. The imprint hash algorithm is declared in the registration format before the first registration and recorded per registration (§52.7). A receipt whose CMS signature cannot be verified does not count; the verifying crate stays [U] until admitted, with the pinned `openssl ts` reference as the differential oracle. Test: a sample token verifies against the TSA certificate and the file digest. | forecast |
| BD-015 | 0 | First ≥ 10 public forecast registrations, labelled `uncalibrated` *(exempt: forecast)* | BD-014 | Register ≥ 10 uncalibrated forecasts across ≥ 3 public families using §52.4 eligibility and §49.8 named inputs (WPSR `SRC:EIA-03`, CER `SRC:CA-13`, TCEQ `SRC:ST-25`, FIRMS `SRC:GEO-09`, EMTS `SRC:EPA-23` where eligible). FIRMS uses VIIRS NOAA-20/21 because Terra MODIS and S-NPP end by 2026-12-01 (§48.17). `SRC:EIA-15` and F7r (`SRC:EIA-17`) are Internal and outside the public count. Require §10.2 pinned cutoff, two independent receipts, companion baseline and proper-score rule. Edits create new records. F8 is registered only once BD-375 records an `Analyze` basis for ST-25 (a run-time input; Pending until then). | forecast |
| BD-016 | 1 | Pilot outreach packet; OT/cyber review opened (OPEN-OWN-03 default `p_pilot = 0`) *(exempt: outreach)* | — | Packet: read-only exports wanted (planning-model case, historian and LIMS extracts, reconciliation pack), an air-gapped no-egress posture, G-DATA-01..03 headings, and the BET-14b write lane stated as "not offered before M5". Outreach log records roles and UTC only. | human |
| BD-017 | 1 | Two independent external reviewers for KILL-M0-1's no-lift arm (OPEN-DEL-03) *(exempt: outreach)* | — | Two reviewers with refining-data background who did not build the site table, recorded by role; written protocol (blind release; "lift over EIA/EDGAR" question). With fewer than two, the reviewer arm stays Pending. G-M0-FIDELITY remains independently evaluable from reader parity and blind fidelity (§66.3, OPEN-DEL-03), and absence never fires KILL-M0-1. | human |
| BD-018 | 1 | Human-throughput budget (P-21, PM-9) | — | `registries/human_budget.toml`: approver minutes (20 cards/day × 6 min = 120 min per approver-day, PM-9), reviewer hours, key-ceremony hours, sponsor hours. G-WAR-04's salt volume and G-SG-01's audit load are sized against it; a schema check accepts the declared rates and rejects negative, missing or undeclared ([U]) values before any gate sizes against them; BD-101 owns the end-to-end doctor check. | human |
| BD-019 | 2 | "Already answered" watch list (P-24) *(exempt: outreach)* | — | `docs/delivery/watch_list.md`: P04 §5's closest systems (AspenTech AVA, Honeywell Forge Plant Cognition, BCG's optimizer, physics-free agent benchmarks) and App. K.5's academic merger item (five watch items), each with what it claims and the date checked. Every milestone-exit bead re-checks it (C119, C126). | human |
| BD-020 | 0 | Registry-lock ADR drafts (P-01) | BD-001 | Drafts for: prefix (OPEN-OWN-02 default `forl-`), the refusal registry, the §25.1 `TimeTriad` (`sim: SimTimeNs`, `civil`, `stamp`) and the `SimTimeNs`, `SimDurationNs` and `UtcInstant` types (ADR-024), `ComponentRef`, `StreamState` per ADR-026, `WorldIndex` on `DesignId` (FE-05), foil ids (ADR-025). Each names its ratifier and the beads it unblocks. The NONGOAL rows, ADR-022 and the data-lane schema carry `attribution = lead_default` while OPEN-OWN-15 is open: a planted owner attribution fails validation, the lead default passes, and the policy behaviour applies unchanged; ADR numbers are assigned by the lead. | human gate |

#### WP-WK0-02 · Workspace skeleton and Piperack foundations (WK0; Piperack, Crosscheck)

Owner crates: forl-types, forl-registry, forl-runtime, forl-store, forl-src, xtask. Gates: G-WS-01, FS leaf-closure
receipt (BD-028); registered arms in §70.17. Prerequisite WPs: WP-WK0-01. Plan sections: §59.2–§59.3, §60.5–§60.7.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-021 | 0 | Workspace skeleton, toolchain pin and week-1 compile receipt | BD-001 | `Cargo.toml` workspace with `asupersync = "=0.7.0"`; `rust-toolchain.toml` = `nightly-2026-08-31` (provisional until G-SUB-RESOLVE); `CARGO_TARGET_DIR` derived from `$BUILD_SSD`. Test: `cargo metadata` shows one asupersync package id; receipt (`rustc -Vv`, host triple, lockfile BLAKE3) for aarch64 and x86-64 in `evidence/<bead>/`. L-11: every crate declares `#![forbid(unsafe_code)]`. Commit 1 requires BD-001's delivery receipt (P-02), so the bead follows the packet's delivery. | e2e receipt |
| BD-022 | 0 | Close-reason policy and `xtask lint close-reasons` | BD-021 | Rejects generic reasons ("done", "fixed", "works", "implemented") and any close without an `evidence/<bead>/` path, test name and output digest; refuses a close while a blocker is open (mining Part VI; P-11). Liveness: a planted generic close fails CI; an honest close passes. Resolve the cited test or registered evidence check at the close commit. Reject a missing default `bd_nnn` target or a digest from a different command. For archive, human and receipt closes verify the evidence route in rule 3. | gate |
| BD-023 | 0 | `registries/crates.toml` and `xtask lint deps` (layer direction, L-1; L-4 confinement, INV-OWN-01 and INV-RT-02: only forl-runtime names asupersync, only forl-qty names fs-qty) | BD-021 | One row per crate: layer, codename, first-slice phase, features with their phase (§60.3–§60.4). Liveness: a planted K→E edge, a same-layer cycle and an M0→M1 edge without a named feature each fail with the lint id, and so does a planted `asupersync` import outside forl-runtime or `fs-qty` import outside forl-qty (L-4); the current graph passes. | gate |
| BD-024 | 0 | Milestone manifests and `xtask lint milestone` (FE-02 closure) | BD-023 | `registries/milestones.toml` lists WK0, M0, M1, M2-PILOT, M2-PUBLIC, M3–M6 with crate and feature sets. The WK0 closure builds alone on actual code; later-phase edge rules run on fixture manifests, and each later milestone's isolated-build receipt is attached at its own exit once its slices exist. Liveness: a planted `forl-matdb → forl-assay` edge without `assay`, and a warrantd → M5 adapter edge without its feature, both fail. Produces G-WS-01 (§66.9 predicate). | gate |
| BD-025 | 0 | Bans and one-id checks (`xtask check-deps`; L-5, L-10) | BD-023 | Bans per §60.5 L-5, including asupersync's `sqlite` feature, C solvers, Clarabel `sdp*` and OT write clients (INV-WAR-5); one package id per asupersync, `fnx-classes` and `fs-*` crate. Liveness: each banned crate in a fixture manifest fails with its rule id; a production manifest naming an unadmitted non-suite crate fails (FE-17); tested with an OPEN-OWN-17 allowlisted-pin fixture (passes) and a different unadmitted crate (fails). | gate |
| BD-026 | 0 | CI lanes on native aarch64 and x86-64 with declared job budgets | BD-021 | RG0 and RGR run on every PR; the nightly lane is capped at 32 core-hours (OPEN-OWN-16 default); KILL-VV-COST reads NotFired or Pending at WK0 and binds from M1 (§67.2); the orchestrator is named in `AGENTS.md` before close (§59.6). Every job declares cores, memory and wall time. Test: both lanes green on the skeleton; a budget-less job fixture exits 2 with 919. Record per-night elapsed time, used cores, memory and artifacts. Sum core-hours across the batch and, from M1, fire above 32, recording the registered cadence fallback. Keep the per-PR minimum in both control arms. Every run emits the runner-neutral evidence receipt of §62.6 (source commit, job manifest, dependency and toolchain digests, host scope, result, artifact digests; EDR C12) through the orchestrator named in `AGENTS.md`; the same job under two runners yields the same claim semantics, and build or test execution never grants permission to publish a release. Decides KILL-VV-COST (§67.2 trigger). | perf gate |
| BD-027 | 1 | `xtask loc` and `registries/loc_budget.toml` (§60.8); bead-size lint | BD-023 | Rows `{planned, by_phase, ceiling = 1.15 × planned, charter}`; warn at 80%; `BUDGET-AMEND` record required at 100%; merges blocked at the ceiling except net-negative changes, or through a numbered `BUDGET-AMEND-nnn` record (§60.8 item 4; EDR C13); vv + xtask ≤ 15% of workspace LOC (G-VV-RGR-09). **Bead size:** for each crate and phase, `by_phase` kLOC ÷ the non-epic beads that own the crate in that phase ≤ 3 (DESIGN default); BD-036 refuses to import a WP that breaks it until the bead is split (first candidates: BD-188, BD-133). Liveness: a planted overrun at each threshold behaves as specified; a planted 12 kLOC single-bead crate fails the size lint. Each by_phase allocation reconciles to the crate total; every counted non-epic bead names its owned crate and has one independently verifiable slice. Use measured or justified planned allocations; BD-188 and BD-133 are candidates [U]. | gate |
| BD-028 | 0 | FS leaf-closure receipt: FrankenSim leaf build and test closure on `nightly-2026-08-31` | BD-021 | Builds and tests `fs-blake3`, `fs-math`, `fs-qty`, `fs-evidence`, `fs-ivl`, `fs-matdb`, `fs-thermochem`, the runtime pin `fs-eproc` (FD-22) and the FD-17 dev pins (`fs-casebook`, `fs-detaudit`, `fs-mms`, `fs-vvreg`, `fs-voi`) at the candidate FS revision (full 40-hex commit resolved from the checkout) on native arm64 and x86-64 [U until run] (FE-08), as `cargo +nightly-2026-08-31 test -p <crate>` per crate from a separate FrankenSim checkout at that revision with read-only sources and scratch build products. The receipt binds the FS revision as 40 hex (f2cc89fb85 or an explicitly chosen later one; because f2cc89fb85 predates the `fs-thermochem` fixes 17e9a9d6f8 and b21249bd88 (§53.1), also run the then-current FS HEAD when it differs as a separately pinned candidate), lists the direct deps `fs-blake3`, `fs-math`, `fs-ivl` and the runtime and dev pins separately, and records each crate's test count and exit code. Closes on a reproducible Pass or Fail receipt; a failure in any listed arm, including the runtime or dev pins, is a Fail of the closure with the arm named; Fail triggers BD-040, never a patch to FS (ADR-022). The receipt carries the §62.6 field set, including `job_budget`, under the `forl.receipt.v1` tag; BD-045 later decodes it as a regression fixture (§62.6). The receipt records separately whether the pinned hash leaf (`fs-blake3`) builds and passes its vectors in the core, because §59.2 names no hash fallback. | receipt e2e |
| BD-029 | 0 | `forl-types`: ID newtypes, canonical codec, `Digest32`, strict-string IDs | BD-028 | `Digest32` over pinned `fs-blake3`; official BLAKE3 test vectors pass; golden codec vectors are identical on both ISAs; an ID parsed from a float-coerced cell refuses 511 (exit 5). No IO in the crate (L-2). A failed core hash-leaf arm of BD-028 keeps this slice open until an admissible pin passes the same two-ISA vectors. Own the WK0 S0 identity and classifier descriptors from §60.3, including `SeatScope`, `WoCriticality`, `SceFlags`, `MocTriggerId` and `ValuationPolicyRef`. Own the plain data struct `NoAuthorityFlags` (five hard-false fields, no bool constructor), which `forl-warrant::check()` enforces (lead ruling R4-9). Also `RightsLabel` (§28.10, with `union`) and the S0 `WorkMeter`/`Stop`/`WorkUnits` (§58.3). | e2e refusal |
| BD-030 | 0 | `SimTimeNs(i64)`, `TimeAxis`, `QuadTemporalStamp`, `ClockDecl` (ADR-024) | BD-029 | Property tests: ±292.27-year range; overflow and a non-integral fixed period each refuse 109; the four stamp axes keep their ordering laws on 10⁴ generated stamps; `Tick` appears only as a retired alias. Check that `UtcInstant` and `SimTimeNs` cannot be substituted and that UTC stamps preserve their axis. Keep clock roles in the clock registry. Compile-fail comparison and substitution checks use `QuadTemporalStamp<SimTimeNs>` and `QuadTemporalStamp<UtcInstant>`. Construction and decode reject a mismatched tag. Sim stamps from distinct worlds retain §9.1's run-time axis check. `AxisStamp` round-trips both variants through the canonical codec, and an as-of filter given an `AxisStamp` of the other axis refuses at run time. | e2e refusal |
| BD-031 | 0 | `RefusalCode` and `registries/refusals.toml` with generated catalogue (§60.9) | BD-029, BD-020 | Rows carry code, key, class, exit, owner, typed `fix`, status. Lint (INV-OWN-07) fails on: an unregistered code in source; reissue of retired 507 or of alias 604, 708, 811; a `fix` that clamps; an exit outside the family rule without a listed exception. Round-trip 702 subcase overrides and preserve the base exit 2; registries enforce listed family exceptions. Prove 214/215/719/927 names resolve, with a typed fix and owner each. Round-trip the 201, 211, 212, 302, 403, 405 (`simulate_skipped_with_effect`, `loss_matrix_unsimulated`) and 106 (`credit_price_outside_domain`) subcases and their typed remedies; each entrant remedy resolves to the installed verb for its phase. | refusal gate |
| BD-032 | 1 | `forl-registry`: bytes-in, typed-out registry parsers and compiled owner-ruling lint (FE-02) | BD-031, BD-001 | Parsers for every `registries/*.toml` take `&[u8]`; file loading lives in S1/V. Test: L-2 finds no `std::fs` in the crate; 10⁴ fuzzed inputs per registry give typed errors and no panic. WK0 authors the bytes-in schemas and the compiled owner-ruling lint (replay the Day-1 fixture from BD-001). Initial schema owners are BD-031/032 (aliases and typed schemas), BD-060 (calendars and priority), BD-043 (units), BD-088 (gate tolerances), BD-101/196 (verbs and coverage), BD-196 (questions), BD-196 and BD-339 (fix routes; §60.7), BD-079 (decision classes and human acts) and BD-331 (tenant fixture rows); hydrate only the phase-installed registries. The tenant parser emits `TenantId`/`RegionId` without a market edge. | e2e |
| BD-033 | 0 | `forl-runtime`: the one `Cx`, regions, `JobBudget`, cancellation, seed tree, lab harness | BD-031 | Budgets enforced with retries charged cumulatively: exhaustion refuses 903 (exit 4); an undeclared budget refuses 919 (exit 2). Cancellation drains a region with no orphan task under LabRuntime; the seed tree reproduces from its root on both ISAs. Bind the live vault entropy provider to the receipt, with RANDOM confined to ScenarioVaultRegion. Lab source injection is reproducible; a mismatched production-profile source refuses 719. | e2e refusal perf |
| BD-034 | 0 | `forl-store`: hash-chained append log, BLAKE3 CAS, vintages, migration lock, fsqlite projection | BD-033, BD-032 | Flipped byte → 505 (exit 8); missing blob → 506 (exit 5); an anchor moved after read → 502 (exit 6). The projection rebuilt from the log has the live projection's digest (fsqlite@9433883bb3). | e2e refusal receipt |
| BD-035 | 0 | `forl-src`: `SourceCatalogRow`, vintages, rights sets, licence classes (FE-09, FE-23) | BD-034 | Rights are tenant/wall sets plus independent licence obligations. `TierCInternalCalibrationOnly` into a pack → 508; derived redistribution → 509; a fit on `ReferenceOnlyNoDerivedFit` (ASY-04) refuses. Property test (10⁴): a derived row never carries fewer obligations than its inputs. `RightsOps::publishable_public(lane, guard)` (§49.3) returns the §52.5 guard verdict; a refused public artifact fails 513 (§60.9). BD-073 supplies the guard rules and the publish call site. | e2e refusal |
| BD-375 | 0 | P0 rights determination (OPEN-DATA-02): `ST-01`, `ST-02`, `ST-11`, `ST-25` and `ASY-12` (FE-37; lead ruling at EDR close) | BD-001, BD-035, BD-342, BD-012 | For each of the five P0 rows with unknown terms, record in `registries/sources.toml` either an affirmative `UseGrant` per action (Analyze, Fit, RedistributeRaw, RedistributeDerived) or a statutory basis with its evidence, such as US federal public domain under [17 U.S.C. §105](https://www.law.cornell.edu/uscode/text/17/105) for the DOE SPR federal-work assays (`ASY-12`), whose basis cites the terms page captured by BD-012 (WK0-09); the California and Texas state rows (`ST-01`, `ST-02`, `ST-11`, `ST-25`) take counsel's determination from BD-342's OPEN-DATA-02 packet, and are undetermined until it arrives [U]. An undetermined row stays quarantine-only (Fetch and Retain; FE-37), so WK0 archival is unaffected, and every M0 consumer (BD-312, BD-068, BD-352, BD-296) uses its declared fallback for that row. Liveness: a planted Analyze or Fit on an undetermined `ST-25` row refuses 508 `use_grant_missing` for a tenant other than the quarantine grantee, and 508 `use_action_not_granted` for the grantee (§49.3 rule 1); the honest row with a recorded basis proceeds. | human refusal |
| BD-036 | 1 | `xtask beads import`: §72 tables to `br` issues, idempotent by external ref | BD-022, BD-027 | Parses the §72.7 rows and WP headers into records that keep empty dependency lists, acceptance, logging profile, owners, labels (phase, wp, crate, exempt, conditional) and the trigger metadata of §72.2 rule 6. Validates BD ids, zero unknown edges and the default roots before writing; creates or updates exactly one issue per BD id by `--external-ref BD-nnn` (an ambiguous match aborts), then reconciles every hard edge through that map. Held conditional beads are not offered as ready. Tests: an interrupted and resumed import converges to the same issue ids and edge set with no duplicates; the default trigger-aware ready set equals §72.6; scenario replays (direct and F-TOOL toolchains, owner defaults, a signed pilot and no pilot) reach every §70.17 exit with permitted verdicts only; a lint flags any acceptance prerequisite that is neither a graph ancestor, a trigger producer nor a declared external receipt (an owner ADR or a signed agreement). Validate phase coverage (L-GATE), canonical predicate/digest binding (L-PRED) and the BD-027 phase LOC lint before import; reject a missing early producer, modified predicate or oversized slice. Build import in WK0 and exercise gate evidence with the M0 verification slice. Before the M0 registry is available, use the pinned §64.5 and §66 table snapshot for coverage and predicate comparison. Delivery semantics (FE-41; EDR DL-01, DL-04, DL-08): WP edges are imported as descriptive projections only; readiness and exits evaluate `ReceiptPredicate`s (`AllOf`, `AnyOf`, `Observe`, `When`) over immutable `GateRunRef`s, never an issue's closed status; one issue per BD id carries append-only execution instances per scope. The bead DSL compiles to a small typed transition system, and seven replay scenarios each assert their expected ready set, permitted exit verdicts, active claims and withheld claims: (1) a gate bead closed with a scoped failure is not read as Pass; (2) a new adapter cannot reuse the null-dispatch qualification; (3) a fixture-only producer does not satisfy a production-integration gate; (4) a later pilot signature opens a new scope without rewriting the NotTriggered record; (5) an M5 obligation cannot reuse the M4 run; (6) an optional WP member left open does not block a valid exit; (7) a changed canonical predicate invalidates cached gate evidence without rewriting history. Liveness: removing a genuinely required producer still blocks its exit, and the generator emits a minimal counterexample when a claim can activate without its current qualification. | e2e |
| BD-037 | 0 | WIP guard `xtask lint wip` (amended G-VV-RGR-08; FE-04; BET-18 per FE-29) | BD-024, BD-022 | Computes §70.2's active-allocation share from an allocation log whose source is declared before the run (an undeclared source refuses, exit 2), with phases from crate ownership: agent-hours and compute charged over a rolling 7-day window to beads ≥ 2 phases ahead, reported per kind, with a combined share only under a conversion declared before the run, with declared research allocations and aged blockers beside it; close counts are a diagnostic column only (EDR C13; FE-41). Liveness on a synthetic allocation log: a week at 16% warns and names the allocation (no refusal); a week above 25% writes the BET-18 signal, recording whether an M0 gate is open; splitting one long frontier task into many beads, or closing exempt beads, leaves the share unchanged; a 15-day M0/M1 deadlock fixture writes the BET-18 kill record; exempt allocations are excluded from the numerator. | wip gate |
| BD-038 | 0 | `xtask archive verify`: independent re-hash of both durable copies from a second machine | BD-035, BD-013 | Reads `registries/archive_snapshots.toml` and, from a second machine, re-hashes both durable stores, including the off-site copy, against the committed locator manifest; reports the accounted-for and successfully archived counts separately (10 statuses; archived corpora with byte counts). A digest mismatch refuses 505; a missing file 506; a scratch or insufficient store set 506 (`scratch_store_designated`, `store_designation_insufficient`); a same-machine run 601 `same_machine_rehash`. Liveness: a flipped byte in copy B is found and named; `SOURCE_GONE` rows are kept, never replaced by a substitute file. Produces G-DATA-SNAP-00:00b (§66.3 predicate). | archive gate |

#### WP-WK0-03 · WK0 exit (WK0; Crosscheck)

Owner crates: —. Gates: WK0 exit record. Prerequisite WPs: WP-WK0-02. Plan sections: §70.3, §70.17.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-280 | 0 | WK0 exit review | BD-013, BD-038, BD-001, BD-020, BD-015, BD-016, BD-019, BD-021, BD-026, BD-024, BD-037, BD-375 | Records G-DATA-SNAP-00 (BD-013) with BD-038's independent durable-copy check, the delivery receipts of the owner packet, registry-lock drafts, registered forecasts and pilot packet, the workspace, CI, milestone and WIP receipts, BD-375's P0 rights determinations (a `UseGrant` or statutory basis per row, or the named M0 fallback of each undetermined row; OPEN-DATA-02), and the watch-list readout (§70.17 inventory). BD-026's KILL-VV-COST record reads NotFired or Pending here; the kill binds from M1 (§67.2). A lost corpus (`SourceGone` with no mirror bytes) keeps G-DATA-SNAP-00 red, while `SourceGone` with held mirror bytes passes 00a and is reported only in the `SOURCE_GONE` count: the exit records the gap and any scope decision separately and never counts a partial manifest as complete; ten accounted-for statuses and the number of successfully archived corpora stay two visible denominators. Missing records keep WK0 open. | gate human wip archive |

#### WP-M0-01 · Substrate admission (M0; Piperack, Flange)

Owner crates: forl-runtime, xtask, forl-store (G-STORE-01, BD-294); forl-fsim-worker (conditional: BD-040). Gates:
G-SUB-RESOLVE (alias G-RESOLVE), INT-AS-001, G-RT-01; registered arms in §70.17. Prerequisite WPs: WP-WK0-02. Plan
sections: §58.7–§58.8, §59, §66.2.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-294 | 0 | G-STORE-01 gate record (§62.7) | BD-034, BD-026 | WAL and torn-tail recovery, read-after-commit, backup/restore, as-of by replay, cross-target open, 10⁶-record chain verify. Liveness: a truncated tail and a flipped mid-chain byte are each found and named (the tail truncated and recorded, the mid-log corruption refused, never truncated); an honest store passes. Crash matrix over §62.3's durability order (EDR C09): interrupt at each of the six steps and recover; an acknowledged record is always fully recoverable; a log record citing a non-durable blob is never acknowledged; a split-ledger anchor that includes an effect but omits its reservation refuses; restore from backup on another machine. For the exact fsqlite candidate, record recovery and parity failures under the milestone ID. A second failure in the same milestone fires. Assert SQL is absent and replay serves the same reads from the log and in-memory index. Without a candidate keep SQL absent and record Pending. Produces G-STORE-01 (§66.9 predicate). Decides KILL-STORE-01 (§67.2 trigger). | gate |
| BD-039 | 0 | G-SUB-RESOLVE direct candidate and INT-AS-001: the toolchain, the FS revision and one asupersync id | BD-028, BD-025, BD-026, BD-031, BD-023 | Use BD-028’s FS leaf manifest and the §59.3 pins (FD-03..06, FD-17..20, FD-22) in an M0 resolution probe. Run `cargo tree -i fs-qty` for the declared production and dev feature sets separately on native arm64 and x86-64. Record toolchain `nightly-2026-08-31`, full FS revision, asupersync tag and checksum (FD-01), and each then-pinned sibling and island revision in candidate `franken-stack.lock` (§60.7). A second asupersync identity fails INT-AS-001. A lock diff adding an `fs-qty` path reopens the gate. Admission identity (§59.6; EDR C11): (repository commit or registry checksum, source identity, features, target, toolchain, build profile); a same-version dependency from another source, such as published fsqlite 0.5.1 on asupersync 0.6.2, or with an altered feature closure reopens admission, and an unchanged permitted closure stays green. `xtask check-deps` records the unsafe and FFI inventory per FD row. Exercise §62.7 preflight on a locked M0 receipt fixture. The matching digest proceeds. A changed `stack_lock` refuses 901 (`stack_lock_mismatch`, exit 8) before allocation or replay. BD-099 reuses the same vector through its framed runtime boundary. Publish reproducible Pass or Fail on both ISAs. BD-281 commits the selected lock after BD-040 is dispositioned. | receipt gate |
| BD-040 | 1 | F-TOOL fallback: FS leaves behind `forl-fsim-worker` on FrankenSim's own nightly (FE-08) *(conditional: leaf-closure-failed)* | BD-028 | Opened only if BD-028 records Fail; otherwise closed NotTriggered citing its receipt. The worker bootstraps on a byte-level contract fixture per §59.2; BD-099 later binds its production `forl-wire` framing. Each slice is tested on both ISAs: (a) FORL dimension algebra parity-tested against `fs-qty` in the worker, (b) verified pack bytes over `forl-wire`, (c) whole PT/PH/flash requests, (d) FORL i128 closure with worker reaction certificates (§59.2). A slice that fails stays unsupported and is named in BD-281's record. | receipt |
| BD-281 | 0 | G-SUB-RESOLVE verdict: the selected core closure, direct or F-TOOL (FE-08) | BD-039, BD-040 | Records Pass on the direct path, or Fail with the F-TOOL fallback (§66.2 Fail column; FE-08) and the slices BD-040 admitted, each tested on both ISAs; the failed direct receipt stays attached on the fallback exit. Finalize and commit the selected `franken-stack.lock` from BD-039 after BD-040 is dispositioned. Re-run BD-039’s matching and mismatched receipt controls against the committed lock. The receipt binds the selected toolchain, FS revision, lockfile digest and host scope (under F-TOOL, C1 classes also carry the worker's host scope; §61.6). Downstream beads consume this receipt, not BD-039's. The child task BD-281.1 first runs §66.2's runtime clauses on BD-039's candidate lock: lost response, drain with finalizers, cancellation (all `CancelKind`s) and no stale publication (904), under `LabRuntime` and DPOR over pinned and rotating seeds with the 12 runtime-fed oracles on both ISAs, each with planted defects caught. This bead re-runs that suite on the committed lock; a clause without a passing run reads Pending. Liveness: a fixture claiming F-TOOL with a slice that failed its parity vectors is refused. From BD-028’s pinned nightly result record KILL-FLG-01 on a failed FS leaf closure. Admit only W-2 worker slices with passing parity and require whole-request remoting remeasurement at G-SP-03a/b. Produces G-SUB-RESOLVE (§66.2 predicate), INT-AS-001 (§66.2 predicate). Decides KILL-FLG-01 (§67.2 trigger). | receipt gate |
| BD-295 | 0 | G-RT-01 M0 arm: store and bridge boundaries under the lab | BD-033, BD-034, BD-281, BD-294 | §58.8 M0 arm over the 12 runtime-fed oracles: a crash at every reserve, commit or publish boundary of `StoreRegion` recovers with no orphan task or obligation; drain with finalizers; 904 lost-response and stale-generation tests; `is_quiescent()` teardown. The M0 bridges under test come from BD-099; that blocking edge is held in `br` only, because BD-099's WP is listed after this one (§72.1 order). A bridge the manifest or the selected closure excludes reads NotApplicable; a manifest bridge not yet installed reads Pending. Liveness: a planted unpublished cancel batch at drain (the `asupersync-wcc1f5` shape) is caught. Log each drain or cancel-commit failure’s filing time and seed. Rerun that seed at the earlier of 14 days or the next phase exit. A persisting failure fires and serializes the affected path. Reopening needs terminal task and lease counts and matching effect receipts (§58.8). Produces G-RT-01:M0 (§66.9 predicate). Decides KILL-RT-01 (§67.2 trigger). | gate refusal |
| BD-041 | 2 | Monitor for upstream `generic_const_exprs` changes | BD-281 | Weekly job compares the admitted toolchain against upstream notes [U: source]; while the source is unconfigured each weekly result is Pending, never 'no breaking change'; a breaking change files a stack-lock event (901) and re-opens G-SUB-RESOLVE. Liveness: a fixture note marked breaking produces the 901 record. | receipt |
| BD-042 | 1 | INV-RT-03: K kernels are Cx-free; `scoped_cpu` semantics proven | BD-281, BD-033 | `check-caps` (L-3) finds no asupersync in any K closure (stricter than mining, FE-02); a K kernel called from E through `scoped_cpu` cancels at a step boundary under LabRuntime. Liveness: a planted K crate importing `Cx` fails. Produces INV-RT-03 (§58.8 predicate). | gate |

#### WP-M0-02 · Quantities and wire (M0; Piperack, Flange)

Owner crates: forl-qty, forl-wire, xtask (the §56.1 confinement lint; the `JobBudgetDecl` parity check). Gates:
G-SUB-RESOLVE:qty (BD-043; L-4 and the §56.1 `fs_qty::` lint on the direct path, BD-040 slice (a) parity on F-TOOL;
joined with BD-281's record at BD-104). Prerequisite WPs: WP-M0-01. Plan sections: §57, §62.6.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-043 | 0 | `forl-qty`: `Quantity<Dim,Basis>`, legal `VolumeStage` states with ideality, `MeasurementMethod`, `CapacityBasis`, `Amount<U>`, `ElementVec`, money (§57) | BD-281, BD-030 | Direct path (BD-281): sole importer of `fs-qty` (L-4). F-TOOL path: the FORL dimension algebra passes BD-040's worker parity vectors. In both, volume axes never defaulted; money in integer minor units with rational prices. Tests: the API-gravity non-additivity example (§57.6) passes; mixing bases without a card refuses; turbine and Coriolis NSV reconcile through uncertainty composition with no unit conversion, a permitted b/sd capacity encodes one way in every field, NSV and gross volume are not interchangeable without a declared transformation, and a contradictory temperature/stage state fails at construction (EDR C07); `registries/units.toml` and the §57.4 type examples are generated from one definition (EDR C14); lint L-6 finds no bare f64 money in K/E signatures (INV-QTY-05). Ships `fs_boundary` (direct), `FailureFrequency` ≠ `Probability` (§60.3; FX-EDR-10), and `HeatingValueBasis` and `RinGal` (the single §57.4 definition). Records `G-SUB-RESOLVE:qty`: one scoped `GateRunRef` per ISA, scoped to BD-281's selected-closure digest and path. On the direct path it needs L-4 and the §56.1 `fs_qty::` confinement lint clean and the `fs_boundary` round trips; on F-TOOL, BD-040's slice (a) parity. Missing evidence on an ISA reads Pending, and BD-104 joins this arm with BD-281's record. Liveness: a planted `fs-qty` import outside `forl-qty` fails the §56.1 lint; the honest manifest passes. Produces G-SUB-RESOLVE:qty (§66.2 predicate). | e2e refusal gate |
| BD-044 | 1 | `IdealVol60` as a non-conserved account; `VcfRuleCard` and `ShrinkageCard` (FE-01) | BD-043 | Summing `IdealVol60` as if conserved fails a typed test; standard volume comes only from a VCF plus shrinkage card; a missing licensed table (API MPMS 11.1, OPEN-OWN-04) yields a `NonCustody` result, and a custody-grade request refuses 209 (§60.9); a default table is never substituted. | e2e refusal |
| BD-045 | 0 | `forl-wire`: `WorkRequest`, `CheckedReceipt`, `QualifiedOutcome`, `forl.receipt.v1` | BD-031, BD-033 | Golden round trip on both ISAs; an unknown schema version refuses 902 (exit 5); a receipt without its job budget and inputs' digests fails validation. The receipt's `job_budget` is a `JobBudgetDecl` (§62.6), kept in field parity with BD-033's `JobBudget` by an xtask check, with no `forl-runtime` dependency; WK0 receipts written before this crate exists (BD-028) decode as regression fixtures (§62.6). | e2e refusal |

#### WP-M0-03 · Retain M0: claims and M0-FORECAST (M0; Retain)

Owner crates: forl-claim (forecast registrations live in claim + store). Gates: G-M0-FORECAST; registered arms in
§70.17. Prerequisite WPs: WP-M0-02. Plan sections: §7.6, §8.7, §9–§11, §52.4.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-046 | 0 | `forl-claim`: `Claim<T>`, evidence classes, stamps, `gate_eligible` | BD-043 | `EvidenceLane` (`PublicObserved`, `ArchetypeSimulated`, `SyntheticTruth`, `PilotObserved`) and `EventObservationClass` (`ObservedRegulatorOrSatellite`, `ReportedDisclosure`, `InferredFromAggregates`) are distinct enums, never merged (FE-23 as corrected in the spine; §7.5); non-promotable lanes default `gate_eligible = false`. Test: a gate refuses a claim from a non-promotable lane. Own `ClaimState` and the epistemic `KnowledgeState` beside the stamps (lead ruling R4-9; §9.6), and test §11.1's projection from every `ClaimState` variant. | e2e |
| BD-047 | 0 | No-laundering rules NL-1..8 as typed checks (§8) | BD-046 | One planted laundering fixture per rule (e.g. `ArchetypeSimulated` value relabelled as a `PublicObserved` `Observation`) is refused; the honest version passes. Two-directional liveness recorded per rule. | e2e refusal gate |
| BD-048 | 1 | Rights propagation on claims: monotone derivation, count and absence tests (FE-09) | BD-046, BD-035 | Property test (10⁴) on `RightsLabel` derivation (§7.6): a derived claim's obligations ⊇ the union of its inputs'; tenant/wall sets never shrink (INV-DATA-07); an incompatible combination (share-alike with internal-only) refuses 508 on publish or pack. Count and absence tests (PO-RET-02; C091 (i)): a count or absence over walled claims carries their rights, so a mixed-tenant count read by either tenant alone refuses 301 and an `Auditor` holding both reads it. An EIA-derived factor is marked internal (DR-08) and refuses public promotion. These are the PO-RET-02 property tests BD-292 records for G-RET-01. | e2e |
| BD-049 | 0 | M0-FORECAST registrations as durable records in claim + store (FE-03) *(exempt: forecast)* | BD-046, BD-034, BD-015 | WK0 registrations migrate with their original RFC 3161 tokens; each stays `uncalibrated`; re-registration with changed content gets a new id and never overwrites. Test: tokens re-verify from the store copy. | forecast |
| BD-050 | 0 | G-M0-FORECAST gate record (alias GATE-M0-FORECAST) *(exempt: forecast)* | BD-049 | Run G-M0-FORECAST (§66.3) on the union and verify the append-only chain. Single-receipt, at-cutoff/late, known-early-release and nowcast examples fail the count, including a pre-start registration with one post-start receipt, which is a `Nowcast` by its proven commit time (INV-RET-06); an admissible nowcast still enters its own lane. Produces G-M0-FORECAST (§66.3 predicate). | forecast gate |
| BD-051 | 1 | Imported claims: incumbent outputs, vendor figures, announcements (§12, MOR D001) | BD-047 | Imported values enter as `Assertion{origin}` with source and are never `gate_eligible`; adjudication creates a separate claim; an unreviewed `Assertion` supplied as a decisive evidence input refuses 208 (§60.9). Test: an unadjudicated imported text used as an authority input refuses with the `unadjudicated_imported_text` row of 301–313. | e2e refusal |

#### WP-M0-04 · Cutpoint and Tieout core (M0; Cutpoint, Tieout, Shadow Refinery)

Owner crates: forl-basis, forl-stream, forl-balance, forl-clock. Gates: ADR-026 property test (§0.8); registered arms
in §70.17. Prerequisite WPs: WP-M0-03. Plan sections: §14, §25.9, §57.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-052 | 0 | `forl-basis`: `tbp5c-v1` and other bases, conservative maps, attribute monoid | BD-043, BD-046 | A non-conservative map refuses 104; inconsistent attributes refuse 105; map composition is associative on 10⁴ generated basis pairs. | e2e refusal |
| BD-053 | 1 | FORL-qualified non-formula IDs for C4+ isomers with a byte-equality collision guard (FE-07) | BD-052 | Scheme and guard tested on fixtures only: FS `C4H10` reads as n-butane, isobutane gets a FORL-qualified id; a colliding id refuses 911; minting a FORL id into a shared store under an unratified prefix refuses 914 until OPEN-OWN-02, while isolated fixture ids stay allowed (FE-07). | e2e refusal |
| BD-054 | 0 | `StreamState` conserved element and balanced species columns per ADR-026 as amended by FE-35 (FE-27, FE-31, FE-35) | BD-052, BD-020 | Conserved columns: element amounts in µmol (nmol for traces; other/ash in µg), width 8; balanced columns (changing only through admitted Δn = Nξ with A·N = 0, §13.3; EDR F-03): defined species in µmol; cumulative ledgers `i128`; no `mass_mg`; mass derived with pinned weights. Salts are whole-stream trace accounts; TAN is carried. Test: a 200 kb/d hydrogen ledger runs 30 simulated years without overflow (an `i64` overflows at ≈ 7.24 years, FE-31). | e2e |
| BD-055 | 1 | `OriginVec`: inline 8, spill at or above τ_ret, single truncation after n-ary aggregation (FE-01) | BD-054 | Property tests (10⁴): merge result is permutation-invariant; every origin with share ≥ τ_ret is retained or the state is refused (an origin at exactly τ_ret is retained); truncation happens once, after canonical aggregation. | e2e |
| BD-056 | 0 | `forl-balance`: i128 C0 closure audits and the RG0 guard | BD-054 | Mass, element and energy residuals refuse 101–103. Liveness: a planted 1 µmol element leak fails 102; the honest kernel passes. | e2e refusal gate |
| BD-376 | 0 | FE-35 kernel: `ComponentLayout`, `StoichMatrix` with A·N = 0, `ReactionExtent`, `RealizabilityCheck` and exact apportionment (§13.10, §14.13; EDR PH-01–PH-03) | BD-052, BD-054, BD-056 | `forl-basis` owns `ComponentKind` and `ComponentLayout` (FAME and renewable diesel are two lump slots: FAME carries ester oxygen and RD does not); `forl-balance` owns `StoichMatrix`, `ReactionExtent` ξ, `RealizabilityCheck` and the integer apportioner with its `ApportionmentReceipt`. Species change only by Nξ, and A·N = 0 is checked exactly at card load. Tests: FX-EDR-20's combustion and SMR cards close (C, H, O: 1, 4, 4 and 1, 6, 1 on both sides); FX-EDR-02 allocates X = 2⁵⁴ − 1 exactly, with the residual unit to the lower `ComponentIx`. Liveness: the card CH₄ + H₂O → CO + 2 H₂ (A·N = (0, −2, 0)) refuses 102 `reaction_matrix_not_conserving`, an f64-quota apportioner fails FX-EDR-02, and a lump bound as a molecule refuses 917; the honest cards and integer apportioner pass. G-SP-01's FE-35 arm consumes this slice. | e2e refusal |
| BD-057 | 0 | Reaction atom closure across every reaction's inputs and products (FE-01) | BD-056 | An unbalanced reaction card refuses at load; every reaction card present at the M0 close (and from M1 every `registries/unit_cards.toml` row) closes per element in integer µmol; on F-TOOL the worker certificate and FORL's recomputation must agree. | e2e refusal |
| BD-058 | 0 | Rust 10⁵-step HT/SRU/FCC C0 property test (ADR-026 freeze test under the ADR-017 lock, §0.8) | BD-057, BD-055, BD-376, BD-045 | 10⁵ steps through HT, SRU and FCC fixtures: zero element-column residual; run on both ISAs; the receipt digest is what BD-059 cites. This is G-SP-01's M0 property-and-ISA arm; natural-frequency world-years enter at M1. Liveness is defined in §14.5 (planted mg-mass kernel and the honest integer ledger). Produces G-SP-01:M0 (§66.3 predicate). | e2e perf receipt |
| BD-290 | 0 | G-QTY-01 gate record (§57.9) | BD-043, BD-044, BD-058, BD-026 | Property tests over every axis pair; W-QTY-1..5 as goldens; 10⁵-step overflow tests for a 200 kb/d world; byte-identical golden digests on arm64 and x86-64. Liveness: a planted bbl + MT sum without a density card and a planted `i64` cumulative column each fail; the honest crate passes. Produces G-QTY-01 (§66.9 predicate). | gate |
| BD-059 | 0 | OPEN-OWN-18 ratification request and the C0 freeze boundary | BD-058, BD-001, BD-034 | The request cites BD-058's receipt; DR-01 is RESOLVED-pending-owner-ratification (FE-31). Closes on the delivery receipt plus guard tests: before the ruling, a schema freeze, a production conserved-column table and an admitted receipt carrying a C0 ledger are each refused 304 `freeze_without_ruling` (§60.9), while the fixture lane runs. The freeze itself is BD-282, after the owner ADR. | human gate |
| BD-060 | 0 | `forl-clock`: integer DES, decision-clock registry, canonical same-tick order | BD-030, BD-033, BD-032 | Order key `(SimTimeNs, PriorityClass, StableId)`; same-tick precedence fixtures (FE-05) pass; an undeclared tie refuses 944; a non-integral fixed period refuses 109. | e2e refusal |
| BD-291 | 0 | G-TIME-01 gate record (§57.9) | BD-030, BD-060 | Calendar round trips `PeriodCode → [start, end) → PeriodCode` over the declared span (world epoch ±150 years); a non-integral `ClockDecl` and a `SimTimeNs` overflow each refuse 109. Same-tick precedence is G-CLK-ORDER's (BD-305). Liveness: a planted off-by-one period boundary fails. Produces G-TIME-01 (§66.9 predicate). | gate refusal |

#### WP-M0-05 · Fenceline ingest (M0; Fenceline)

Owner crates: forl-ingest. Gates: G-M0-INTEGRITY (ingest arms); registered arms in §70.17. Prerequisite WPs: WP-M0-03.
Plan sections: §48–§50.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-062 | 0 | Ingest framework: fetchers, parsers, vintages, refuse-on-missing | BD-035, BD-034, BD-046, BD-045 | Missing input → 506; digest mismatch → 505; unsupported schema → 902; float-coerced id → 511; every sourced observation carries a vintage (FE-05 test). Tier B is fetched at run time and never cached into the repository. Pin each reconstructed availability bound to the identified release containing those exact bytes (§49.6). Exercise the April release visible at May 11 and a planted June revision presented as April (510). A June-only fetch cannot resolve the April vintage. | ingest refusal |
| BD-316 | 0 | G-DATA-CADENCE-01: IngestSchedule and release watchdog | BD-062, BD-035 | Register ordinary and archive-only source calendars, expected release and deadline, grace interval and consumers. Execute §66.9's holiday, delayed, transient 5xx and Gone controls. A delay marks dependants Stale within one tick with degradation path and recovery receipts. Produces G-DATA-CADENCE-01 (§66.9 predicate). | gate ingest |
| BD-312 | 0 | M0-extended forecast-ledger and market-tape ingest (§49.8): WPSR `EIA-03` and PSM `EIA-04` with revision vintages, daily spot `EIA-15` (internal, DR-08), crude imports by origin × destination `EIA-09`, CER runs and apportionment `CA-12`/`CA-13`, TCEQ events `ST-25`, FIRMS `GEO-09` (VIIRS NOAA-20/21), EMTS `EPA-23` *(exempt: forecast)* | BD-062, BD-048, BD-316, BD-375 | Through the EIA API v2 (`EIA-01`) where available. Bind `available` to the exact identified release (§49.6), using the calendar-adjusted WPSR timestamp only with matching payload evidence, or the first verified fetch when release identity is unknown. A WPSR week later revised by PSM keeps both vintages, and `as_known_at` returns the one visible at t_dec (an early read refuses 510). `EIA-15` and the Tier-C state rows stay LANE-CAL-C and refuse public promotion (508). Every series is registered in the G-DATA-CADENCE-01 `IngestSchedule`. Liveness: a planted read of the PSM revision before its release refuses 510; the honest WPSR read passes. Record the Internal F7r feed under SRC:EIA-17 for EIA-878/888, separated from EIA-15 and from the public denominator until OPEN-OWN-04 rules. | ingest refusal |
| BD-292 | 0 | G-RET-01..03 gate records (§12, §9.9, §12.8) | BD-047, BD-048, BD-051, BD-062 | G-RET-01: NL-1..8 (BD-047), LN-1..5 and PO-RET-01/02 as property tests on `forl-claim`. G-RET-02: lookahead fixtures (lab lag, WPSR revision vintage, EIA-814 read before release, late rule edition, late assay) refuse 510 while their honest twins pass; a result recorded before a close but withheld pending QA stays out of that close and enters the first eligible anchored view after release (§9.3); as-of replay is bit-identical. G-RET-03: D001's PIMS-style import is never a colour leaf and stays `Assertion` until review (INV-RET-11); an announcement cannot change crosswalk ownership or capacity. Produces G-RET-01 (§66.9 predicate), G-RET-02 (§66.9 predicate), G-RET-03 (§66.9 predicate). | gate refusal |
| BD-063 | 0 | EIA-820 refinery capacity ingest | BD-062 | On the archived vintage: 130 sites, 124 with a CDU, 18.16 MMb/cd operable atmospheric capacity [as recorded at capture]; row totals equal the published totals to the barrel per calendar day. | ingest |
| BD-064 | 1 | EIA-814 company-level imports ingest | BD-062 | Monthly rows by importer, port, country and grade label; grade labels stay strings (112 if used as an assay key); totals reconcile to the company file's own published total; the gap to the aggregate monthly table is reported as a coverage residual and never allocated. | ingest |
| BD-345 | 0 | Seal G-M0-FIDELITY’s 3b holdout before parser authoring *(exempt: blind-vintage)* | BD-013, BD-048, BD-062, BD-014 | Pin §49.8’s archived-byte partitions: ICR and open assays 20% by sealed hash, NEI 20% of states, GHGRP RY2022–2023. Timestamp the BLAKE3 commitments, keep sealed bytes inaccessible to parser authors, and publish only the authoring view. A planted authoring read of sealed bytes fails. Preserve ASY-15 attribution and rights. | seal gate |
| BD-065 | 0 | FRS, GHGRP (Y/C/P/MM), NEI and ICR ingest from the WK0 snapshots | BD-062, BD-013, BD-345 | Reads only archived bytes by locator; each table keeps its vintage and licence row; facility ids stay strict strings. Parser authoring may read only BD-345’s authoring view; BD-004 must qualify the ICR extraction before ingestion. | ingest |
| BD-066 | 1 | EDGAR ingest of refiner filings (10-K refinery tables, XBRL facts) | BD-062, BD-345 | Facts keep filing accession, period and `published` stamp; no value is read as-of before its filing date (as-of query test). | ingest |
| BD-067 | 1 | CER, ECCC GHGRP-Canada, NPRI and StatCan ingest | BD-062, BD-013, BD-345 | Canadian facility ids stay strict strings; French/English labels both kept; vintages per release. | ingest |
| BD-068 | 1 | Tier-A public assay ingest with licence classes (RR5; FE-23) | BD-062, BD-048, BD-345, BD-375 | ASY-04 rows are `ReferenceOnlyNoDerivedFit` and refuse any fit; Tier-A rows may enter the public lane; Tier-C rows are `TierCInternalCalibrationOnly`. Author on BD-345’s assay view. Keep ASY-15 B-at with attribution; holdout custody does not change rights. | ingest refusal |
| BD-348 | 0 | NRC event ingest (FED-26, P0) for the unit-event monitor and the IW-23 exposure priors | BD-062, BD-316 | Pin the NRC FOIA yearly workbooks or decade ZIPs declared in §48.5 and Appendix I. Record the covered years, capture and release vintages, source-row lineage and tier rights before serving normalized event receipts. Cover the workbook and ZIP paths in fixtures, reconcile overlapping years by SEQNOS, keeping the material rows and any later revisions with lineage and register the feed with G-DATA-CADENCE-01. Probe the declared route. Unavailable input refuses 506 and changed schema refuses 902. | ingest refusal |
| BD-069 | 2 | Tier-A public-safety ingestors (P1/P2): PHMSA FED-08/09/10, OSHA FED-12/13 and the CSB index FED-14 | BD-062, BD-013, BD-348 | Follow §48.5 and the Appendix I CSV. Use PHMSA ZIPs for FED-08/09 (use the listed PUDL Zenodo mirror for FED-08 if the site refuses automated fetches), static enforcement JSON for FED-10, the DOL v4 API with an operator-supplied key for FED-12, the SIR CSV for FED-13, and BD-009's confirmed WK0 capture (BD-013) for FED-14. Each fixture proves vintage, rights and lineage. Run a live-dependency probe for each live source. A schema change refuses 902 and a missing archive or key refuses 506. | ingest |

#### WP-M0-06 · Crosswalk, site table and fidelity (M0; Fenceline)

Owner crates: forl-crosswalk, forl-public (site table, §52.6 product views). Gates: G-M0-CROSSWALK, G-M0-FIDELITY;
registered arms in §70.17. Prerequisite WPs: WP-M0-05. Plan sections: §49.8, §50, §52.5–§52.6.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-070 | 0 | `forl-crosswalk`: `PhysicalSite` and `ExternalIdLink` across EIA, FRS, GHGRP, EDGAR, CER and NPRI | BD-063, BD-065, BD-067, BD-066, BD-064, BD-069 | Every link records method and evidence; many-to-one links are explicit; no id passes through a float. | ingest e2e |
| BD-071 | 0 | Independent census for the crosswalk check | BD-063, BD-065, BD-067 | A site list built from a disjoint source family by a different agent, never from crosswalk output; the build log proves no read of `forl-crosswalk` tables. | gate |
| BD-072 | 0 | G-M0-CROSSWALK (alias GATE-M0-CROSSWALK) | BD-070, BD-071 | ≥ 98% of the 124 US CDU sites matched, i.e. ≥ 122 (⌈0.98 × 124⌉ = 122, derived), 100% of Canadian sites, 0 float-ID corruption. Liveness: a planted float-coerced FRS id is caught. Produces G-M0-CROSSWALK (§66.3 predicate). | gate |
| BD-073 | 0 | `forl-public` site table with labels and the publication guard (C081, C109; FE-24) | BD-070, BD-048, BD-348, BD-312 | `RefineryAtlasRow` (§50.9): each field labelled `Observed`, `Reported` or `Inferred` with banner; an unobservable public field refuses 202. Every public artifact passes `PublicationGuard` (§52.5: GRD-PUB-01..06) through BD-035's `RightsOps::publishable_public` before publish; a refused artifact fails 513, including pooled or disseminated outputs that create exposure the gym does not. `ObservedEventCluster` groups observed records with no status field; a cluster carrying an inferred status refuses 513, and a pure relay passes. Ship §52.6's observed unit-event monitor with NRC FED-26 (BD-348) and FIRMS GEO-09 (BD-312), under GRD-PUB-02, source-labelled, rights-checked and without inferred status. State layers remain internal until OPEN-DATA-02 rules on each row, and VNF remains internal. Report any feed gap. | e2e refusal |
| BD-074 | 0 | Live-dependency proofs for every public value | BD-073 | Each value cites a live upstream digest; a planted stale or removed upstream fails 603; an honest refresh passes. | gate refusal |
| BD-297 | 0 | G-DATA-GUARD-01 with GRD-PUB-01..06 (§52.5) | BD-073, BD-074 | The §66.3 corpus: ≥ 50 seeded candidate public artifacts, half violating a rule; every violation refuses 513; no false refusal of pure-relay artifacts; ≥ 95% of compliant FORL-computed artifacts pass. Include ≥ 5 differencing pairs, ≥ 3 multi-way sets and the 10-case corroboration arm from §66.3. Run §52.5’s bounded exact-rational GRD-PUB-03 extrema audit: honest pass and multi-way, uncertified, and exhausted-budget refusals (513). Record the M0 cargo tree with no `forl-opt` edge. Produces G-DATA-GUARD-01 (§66.3 predicate), GRD-PUB-01 (§66.9 predicate), GRD-PUB-02 (§66.9 predicate), GRD-PUB-03 (§66.9 predicate), GRD-PUB-04 (§66.9 predicate), GRD-PUB-05 (§66.9 predicate), GRD-PUB-06 (§66.9 predicate). | gate refusal |
| BD-352 | 1 | §52.6 M0 public product views: crude-quality tracker, PADD and Canadian tightness dashboards, compliance-credit tracker (ruling 27) | BD-073, BD-297, BD-064, BD-312, BD-067, BD-375 | The crude-quality tracker relays EIA-814 values via BD-064; the PADD and Canadian-region tightness dashboards relay BD-312 and BD-067 series; the compliance-credit cost tracker relays BD-312.4's credit tapes (`EPA-24`, `CA-25`, `CA-41`; BD-312.4 is a child task of BD-312), and CA-41 only with its notice. Each view renders relayed values only, carries its rights tier and notice, and passes BD-297's GRD-PUB-01..06 corpus through BD-073's publication guard. Liveness: a planted Tier-C value is refused (513); the honest relayed Tier-A view publishes. §52.6 names this bead. | e2e refusal |
| BD-075 | 1 | Reader parity against an independent reference reader | BD-073, BD-064, BD-068 | 100% parity on the frozen vintage against a reader written outside the workspace by a different agent; every difference is fixed in *P* or *R* and the run repeated, never explained away. Per §49.8 steps 1–2: freeze the M0-core parsers *P* (every §49.8 M0-core family: EIA-820 and EIA-814, FRS, GHGRP Y/P/MM, NEI 2023, ICR 2011, EDGAR, CER/ECCC/NPRI and the open assays) at a recorded commit, which BD-076's stratum 3a cites as the parser freeze. *R* is written without access to *P*'s code (a different agent family preferred, [U] on availability), is not a workspace member and records its source digest. Parity is cell by cell on every family's frozen fixtures. Liveness: a planted one-cell difference in one family's output fails parity; an honest run passes. | gate |
| BD-076 | 0 | Blind-vintage fidelity protocol and run *(exempt: blind-vintage)* | BD-073, BD-345, BD-075, BD-064, BD-068 | 3a measures fidelity on the release dated after the parser freeze. 3b opens BD-345’s partitions only after that freeze. Report both strata and equal family weights under §49.8 step 4; a missing family prevents Pass. Target ≥ 90%. Timestamp the protocol like a forecast registration. The stratum 3a run cites BD-075’s frozen parser commit and records fixture lineage per M0-core family. Use adjudicated expected cells plus extras, counting duplicate copies and missing cells per §49.8 step 4. | gate |
| BD-077 | 1 | External review: lift over EIA/EDGAR, and KILL-M0-1's reviewer arm *(exempt: outreach)* | BD-073, BD-017 | Two reviewers rate lift on a fixed question set; ratings and reasons stored verbatim by role. Both finding no lift is a positive KILL-M0-1 arm. Fewer than two reviewers leaves this arm Pending. Send the evidence and arm verdict to BD-104. | human gate |
| BD-078 | 0 | G-M0-FIDELITY (alias GATE-M0-FIDELITY) and KILL-M0-1's fidelity arm | BD-076, BD-075 | Pass: ≥ 90% blind plus reader parity. Blind < 80% fires KILL-M0-1 (public delivery narrows to fixtures). 80–< 90% → repair and retest, or a scoped transition recorded as such (FE-04). In 3b, score every M0-core family using pinned partitions (§49.8); a missing family prevents Pass. Liveness (§49.8 step 5): one seeded schema drift per family (a renamed and a reordered column) must refuse 902 while the honest file passes. A 902 or 511 on a real publisher schema change is a correct refusal and leaves the denominator; a refusal on an unchanged schema is a miss; a family whose correct refusals exceed 50% of its cells is reported `Drifted` and repaired, not scored. Send the fidelity-arm evidence to BD-104 for the §67.2 decision beside the gate verdict. Score and report expected (after exclusions), matched, missing, mismatched, excluded and extra counts per family, keyed by frozen release, record and column. A planted 20 extra outputs amid 100 otherwise correct cells scores 100/120 = 83.33%. The honest fixture scores 100%. Produces G-M0-FIDELITY (§66.3 predicate). | gate |

#### WP-M0-07 · Warrant M0: invariants and key custody (M0; Warrant)

Owner crates: forl-warrant (`invariants`), forl-signer (`custody-proof`), forl-registry (class and act schemas).
Gates: G-WAR-01, G-WAR-02; registered arms in §70.17. Prerequisite WPs: WP-M0-03. Plan sections: §44.6–§44.8, §60.9,
§63.3.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-079 | 0 | Jurisdiction-aware `decision_classes.toml` and `human_acts.toml` (FE-14) | BD-032 | Every class row of §44.6 (decision and clock, REV, SEV, band, ADR ceiling, test lane, human acts and controls, `on_demotion`, with per-jurisdiction rows for US-federal, US-CA, CA-federal and provinces) and every act row of §44.7 (rule, jurisdiction, role, `delegation` = `none`, `designee{conditions}` or `site_policy`, classes). Rows include: California MOC/PSSR as a legal floor (8 CCR 5189.1(n)) with MOOC (t) and MOC (n) packages; no-delegation acts (SEC Rule 13a-14; NI 52-109); designee chains (40 CFR 70.2; 8 CCR 5189.1(t)(5)); DC-NOM vs DC-NOM-AFFIDAVIT (C108); Tag 50 and aggregation fields (C098); the M&A ordinary-course guard (C106). BD-079 owns both typed schemas in `forl-registry` under BD-032's bytes-in contract. Tests: a `delegation` other than `none` on HA-SEC-CERT, HA-NI52109-CERT or HA-BOARD-RESOLUTION refuses at load; a Canadian class above A2 + P refuses (OPEN-OWN-21); an act naming a class absent from `decision_classes.toml` refuses at load. | authority refusal |
| BD-080 | 0 | `forl-warrant` invariants slice: `DecisionClass`, `check()` enforcing S0 `NoAuthorityFlags`, INV-WAR-12 | BD-079, BD-046, BD-025 | INV-WAR-1, -5, -7 tested; `NoAuthorityFlags` (incl. `mechanical_integrity_signoff = false`) on every output. Liveness: B4's unamended ceiling table fails INV-WAR-12 at load, and so does a registry row that gives DC-SIS a gym verb (§44.6, §46.2); the OPEN-OWN-11 default (one level lower for every SEV2 class) loads. | authority refusal gate |
| BD-081 | 0 | A2 tokens single-use and bound atomically to one effect digest; gym approvals a distinct type (FE-03) | BD-080 | Double-spend and digest-swap fixtures refuse (301–313 rows); a `compile_fail` test proves no gym approval converts to `AuthorityProof` (re-run at M1 by BD-158). | authority refusal |
| BD-082 | 0 | OT boundary: no L0–L2 or SIS write path | BD-080, BD-025 | A planted effect on an L2 tag refuses 401; a promotion without MOC refuses 402; a planted OT write-client crate fails `check-deps`. | authority refusal |
| BD-083 | 0 | `forl-signer` custody slice: test keys only, Ed25519 candidate (OPEN-OWN-19 default) | BD-045, BD-029 | Separate binary; `cargo tree -i forl-signer` over every agent-facing binary is empty; a mint without the presence-ceremony stub fails. Production root keys stay blocked by OPEN-OWN-19: `create_production_key`, `run_production_ceremony` and `activate_signature_slot` refuse 304 `custody_adr_missing`; forl-store's append hook (BD-059) refuses a durable dev-key record with 304 `key_class_not_durable` (§60.9, §63.9). | authority |
| BD-084 | 0 | G-WAR-01 (alias GATE-WAR-01) | BD-080, BD-081, BD-082, BD-083 | INV-WAR-1, -5 and -7 green (§66.3) over the M0 workspace; registries load; ceilings set by ADR. The INV-WAR-3 arm (no gym type converts into `AuthorityProof`) runs at M1, when `forl-gym-contract` exists (BD-158). Produces G-WAR-01:M0 (§66.3 predicate). | authority gate |
| BD-085 | 0 | G-WAR-02 key-custody proof (alias GATE-WAR-02) | BD-083 | No agent-facing binary reaches signer code; mint requires presence. Failure fallback: offline-only signer, A2 only (B4). Produces G-WAR-02 (§66.3 predicate). | authority gate |

#### WP-M0-08 · Crosscheck M0 (M0; Crosscheck)

Owner crates: forl-vv (`vv-m0`; `registries/fixtures.toml`), forl-registry (BD-086's typed rows and load lints for
`gates.toml`, `gate_runs.toml` and the `forl-claims.json` claim rows), xtask (determinism lint). Gates: G-VV-RG0-*,
RGR lints, C0 cross-ISA replay; registered arms in §70.17. Prerequisite WPs: WP-M0-04. Plan sections: §14.5, §61.6,
§64–§65.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-086 | 0 | `forl-vv` with `vv-m0`; `VvClaimRow`; `forl-claims.json` skeleton (§65); `registries/gates.toml` and `registries/gate_runs.toml` | BD-023, BD-031, BD-032 | Every gate whose phase is ≤ M0 has a claim row with owner, planted defect and honest control; later rows enter with their milestone crate (§65.4 lint 6), each added by that phase's `vv-mN` bead. `registries/gates.toml` lists every §66 id with phase and kind, for L-GATE (R2-cc_3-01). The crate builds only the M0 feature set. Liveness: a planted M3 claim row at M0 fails lint 6. Canonical keys index phases and arms, kinds, predicate text and digests, owners, permitted scoped dispositions and aliases. L-GATE rejects any due arm with no timely producer or scoped rule; cited-only rows hold their output. L-PRED rejects a missing binding or copied conflicting threshold. Test both lints with a planted omission and drift. Build claim rows only with admitted slices. Each gate result is an immutable `GateRunRef` row in `registries/gate_runs.toml` (gate, predicate digest, arm, scope and configuration digest, input receipts, window, revision; FE-41, §66.1), and every statistical gate row declares p_good, p_bad and P(pass) at both (EDR GA-14). | gate |
| BD-087 | 0 | Two-directional liveness harness (INV-VV-01) | BD-086 | A gate that passes its planted defect reports 601 and is INC0 (§0.1; ADR-008); a gate whose honest control fails is reported as broken, not green. Self-test on two toy gates. Apply the §65.6 revocation procedure and §64.11’s incident rule to an actual acceptance escape: a registered gate passes its defect or the verifier accepts a tampered or incomplete bundle. Exercise revocation and board freeze on a planted escape. Reproduce and fail the escaped case on the repaired path before restoring the bound rows. Decides KILL-VV-FOOLED (§67.2 trigger). | gate refusal |
| BD-088 | 1 | Claims lint and tolerance ratchet | BD-087 | A loosened tolerance without an ADR refuses 602; a gate row without both liveness arms fails CI. EDR-12: claim rows, gate scopes and doc tables are generated from the canonical registry records. Liveness: a planted row whose only `GateRunRef` predates a changed predicate digest does not activate (601 subcase `gate_run_scope_mismatch`); the honest row re-run under the new digest activates; an unrelated row keeps its state and no historical record is rewritten. | gate refusal |
| BD-353 | 1 | `registries/fixtures.toml`: the permanent counterexample fixtures FX-EDR-01..20 (App. F.14) | BD-086, BD-087, BD-088 | One row per fixture with inputs, the recomputed known answer, a wrong-law mutant and an honest control, its home section and its consuming gates; the registry parser refuses a row without both arms. Values are exact rationals or integers where the fixture is exact (FX-EDR-02's 2⁵⁴ − 1 is stored as an integer, never an f64). Liveness through BD-087: each mutant fails its consuming check and each honest control passes; a planted row that regenerates its answer from the candidate fails G-VV-RGO-02's lineage check. Rows for gates of later phases are data only until their slice exists (INV-VV-06). | gate refusal |
| BD-317 | 1 | PD-08 in the M0 matrix; PD-01 if the K-factor slice is present | BD-087, BD-088 | Always plant PD-08 and its honest twin. Record whether a K-factor slice is admitted and add PD-01 only if it exists; report N/N over the admitted denominator and preserve the matrix axis. Produces PD-08:M0 (§64.6 predicate), PD-01:M0 (§64.6 predicate). | gate |
| BD-089 | 0 | RG0 wiring on every PR | BD-087, BD-056, BD-026, BD-022 | Balance guards, refusal lint, deps lint and close-reason lint run per PR within the declared budget. | gate |
| BD-090 | 0 | Determinism classes C0–C4 and `check-libm` (L-8) | BD-086, BD-043 | Modules tagged C0/C1 contain no platform transcendentals; an output with an unqualified class, or a host scope wider than its weakest dependency, refuses 605. | gate refusal |
| BD-061 | 0 | C0 cross-ISA replay (the C0 arm of G-SP-08) | BD-058, BD-026, BD-090 | Same world, seed and pins give identical C0 ledger digests on aarch64 and x86-64; host scope recorded separately from worker invariance (FE-08). Verification is not regeneration (§61.5; EDR C08): the frozen canonical ledger verifies on both ISAs, and regeneration is claimed only at the producing computation's scope unless the quantizer proof holds. Tests: counts above 2⁵³, near `i64` bounds, near-tied quotas, sub-quantum flows, re-partitioned timesteps and one-ulp perturbations; FX-EDR-02 allocates exactly. Liveness: a planted platform-libm call in a C0 module fails `check-libm`, and a planted f64 largest-remainder quantizer fails FX-EDR-02. Produces G-SP-08:C0 (§66.4 predicate). | e2e receipt gate |
| BD-293 | 0 | G-NUM-01 gate record (§61.6) | BD-090, BD-061 | `check-libm` clean; `det` goldens byte-identical on both ISAs; NaN and −0.0 canonicalized. Liveness: a planted platform `exp` in a C0 module and a planted −0.0 in a digest input each fail. Produces G-NUM-01 (§66.9 predicate). | gate |
| BD-091 | 1 | INT-* records cite the tracked lockfile (firewall) | BD-086, BD-281 | Every `INT-*` record names the lockfile digest it was proven on; a stale digest fails. | gate |
| BD-092 | 1 | Licence lint in CI | BD-035, BD-086 | A Tier-C value reaching a pack or a public output fails with 508/509 in CI, before runtime. | gate refusal |
| BD-296 | 0 | G-DATA-RIGHTS-01 gate record and `xtask gen-appendix-i` (§49.8 (a)–(i)) | BD-035, BD-048, BD-092, BD-375 | Arms (a)–(i) of §49.8 as written. Arm (a) regenerates Appendix I and the §48 cells byte-identically from `registries/sources.toml`, once the CSV carries D10-v2; until then (a) is a registered scoped Pending and (b)–(i) still gate M0. Liveness: one seeded failure per arm. Verify the PP consumer tags in arm (h) against §52.6. Produces G-DATA-RIGHTS-01 (§66.3 predicate). | gate refusal |
| BD-093 | 1 | Oracle registry `registries/oracles.toml`, phased (FE-11) | BD-086 | Each oracle has phase, source, status and exactly one admission scope per arm; the BD-093, BD-110 and BD-326 descriptions of O-18 follow this record (EDR DL-07). O-18 is `SourceVerified` through M1, including G-SUB-THERMO's M1 arm, and `Executable` only at G-SUB-THERMO's M2 arm (T-8); the importer rejects a row that requests both SourceOnly and Executable for one oracle instance (FE-11; EDR DL-07; §54.7; lead ruling). Liveness: a planted row requesting both scopes is refused, and a source-only receipt offered for an executable comparison refuses (`gate_run_scope_mismatch`); the honest single-scope row loads. | gate |

#### WP-M0-09 · The two M0 spikes (outside the workspace) (M0; Crosscheck, Slate)

Owner crates: spikes/ (scratch; no production manifest). Gates: G-SP-03a/G-SP-03b spike, BET-02, BET-06. Prerequisite
WPs: WP-M0-01. Plan sections: §26.5, §26.11, §61.2, §70.4.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-094 | 0 | Spike A: end-to-end L1 half-day spike for G-SP-03a (rate) and G-SP-03b (forks) | BD-281 | Real flash, tears, allocation, observation and logs; reports refinery-years per core-hour (rate predicate) and 64 × 30-day forks on 8 cores (fork predicate, on the Day clock by default; §25.8) separately. ≥ 300 holds the claim; 30–300 plans on the interim 100; < 30 after one optimization cycle opens BD-095. | perf receipt |
| BD-095 | 1 | F-SPD scoped fallback predicate: 60-bin basis, 4-hourly step (FE-03) *(conditional: SP-03-below-30)* | BD-094 | Opened only if BD-094 < 30; every claim needing the original threshold is marked unclaimed in `forl-claims.json`. At ≥ 30 close NotTriggered with BD-094’s receipt. | perf |
| BD-096 | 0 | Spike B: 365 solves of a 500 × 1,500 LP on each candidate cold backend (`fsci-opt`, `fmine-lp`; Clarabel 0.11.1 in scratch only) (FE-17, FE-18) | BD-281, BD-025 | Use BD-281’s selected closure and §61.2’s frozen Spike B catalogue. Run 365 cold single-threaded solves of the same 500 × 1,500 LP family per candidate. Record the seed, generator digest, nonzeros, coefficient range, reference certificates and exact backend pins (FD-07/16 and explicit QDLDL for scratch Clarabel). Time model hand-off through returned status. Count a valid solve only when the independent spike-local checks certify feasibility and objective. Report every invalid or uncertified case as a miss in the 365-case denominator. BET-06 pulls dual simplex forward if the best admitted complete matrix has median or mean > 100 ms (the mean threshold is equivalent to total > 36.5 s). An incomplete matrix cannot discharge BET-06. `xtask check-deps` proves the production closure excludes Clarabel while OPEN-OWN-17 is open. BD-097 records the verdict and frozen fixture digest. | perf receipt |
| BD-097 | 0 | Spike verdict ADR with BET-02 and BET-06 records | BD-094, BD-096 | States measured numbers, the planning budget adopted and the solver backend for M1 (`fsci-opt`/`fmine-lp` unless OPEN-OWN-17 is ruled). A BET-06 miss triggers BD-249's first repair slice once BD-129 closes (FE-18), recorded by ADR, with WIP accounting following the re-registered feature phase (§70.2 rule 2). KILL-SP-TRACT is evaluated from M1 on, when its §67.2 predicate is observable (deciding bead BD-213 and later reruns). | gate human |

#### WP-M0-10 · Flange M0, CLI and integrity gate (M0; Flange, Sightglass)

Owner crates: forl-matdb (manifest), forl-fsim-worker (parity), forl-cli. Gates: G-SUB-PACK (fixtures),
G-M0-INTEGRITY; registered arms in §70.17. Prerequisite WPs: WP-M0-06, WP-M0-07, WP-M0-08. Plan sections: §52,
§54–§56, §60.4.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-098 | 0 | `forl-matdb` catalogue manifest, no assay in the M0 slice (FE-02) | BD-034, BD-281 | Wrong catalogue → 915 (exit 6); right catalogue with wrong bytes → 505; missing → 506 (§60.9; FE-06). Production pack emission refuses 914 until OPEN-OWN-02; existing FS packs and isolated fixture packs stay usable (FE-07). | e2e refusal |
| BD-099 | 0 | `forl-fsim-worker` parity island (FS nightly; sibling asupersync patch) | BD-045, BD-281 | Worker receipt records the sibling asupersync commit at build time; talks to the core only by `forl-wire` frames. Exercise the real `WorkRequest` preflight against BD-281’s committed lock and BD-039’s digest vectors. The matching digest can allocate. A mismatch refuses 901 (exit 8) before allocation. | receipt |
| BD-100 | 1 | G-SUB-PACK on existing or isolated fixture packs (FE-07) | BD-098, BD-099, BD-086 | Reads existing FS ids without a prefix ruling; duplicate ids within one bundle detected; namespace, rights, format and first-consumer acceptance are re-run at production after OPEN-OWN-02 and OPEN-OWN-04 (BD-248). PK-7 parity compares the (pack id, kind, content hash) inventories and pinned query answers, and records the FS seal and the catalogue digest separately (§54.8). Produces G-SUB-PACK:M0 (§66.2 predicate). | gate |
| BD-101 | 0 | `forl-cli` M0: robot mode, §60.9 exit codes, `forl doctor`, `forl assure public`, `forl ingest run` (Admin verbs with M0 phase and cli_path, INV-SG-1) | BD-032, BD-034, BD-031, BD-018, BD-027, BD-045, BD-062, BD-083, BD-081 | Every refusal prints code, key, typed fix and exit; JSON envelopes stable; doctor warns at 80% LOC and refuses a planned card rate above the applicable role budget (at-budget and over-budget plans both tested). CLI exercises Admin CLI paths from M0 and `doctor --rulings` resolves live defaults and blockers. The authority-only `forl warrant release` CLI verifies public dev keys in process, with no Cargo edge to `forl-signer`. A fixture bound to one effect digest releases once; reused proof refuses 303, and a crash between spending the token and writing the null outbox effect persists neither. Test top-level doctor paths and reachable robot-mode fixes. | e2e refusal authority |
| BD-325 | 0 | M0 Crosscheck gate records and phase registry | BD-086, BD-089, BD-088, BD-093, BD-091, BD-092, BD-101, BD-296, BD-295, BD-291, BD-292, BD-022, BD-037 | Execute the admitted §64.5 M0 predicates and honest controls: integer closure, domains and authority, source-only where required, ingress unit mapping and cross-ISA replay, training eligibility, all nine RGR and four offline-oracle controls. Prove malformed evidence, absent files, fixture stand-ins, tolerances, phase and licence breaches go red. Record each gate and scope separately; exercises the newly installed CLI vocabulary before any M1 surface is counted. §64.12 sets the M0 subset. A phase arm stays locked if its slice is absent or its advertised evidence fails. Produces G-VV-RG0-01:M0 (§64.5 predicate), G-VV-RG0-03:M0 (§64.5 predicate), G-VV-RG0-07:M0 (§64.5 predicate), G-VV-RG2-01:M0 (§64.5 predicate), G-VV-RG3-01:M0 (§64.5 predicate), G-VV-RG5-01:M0 (§64.5 predicate), G-VV-RG5-02:M0 (§64.5 predicate), G-VV-RGV-03:M0 (§64.5 predicate), G-VV-RGR-01:M0 (§64.5 predicate), G-VV-RGR-02 (§64.5 predicate), G-VV-RGR-03 (§64.5 predicate), G-VV-RGR-04 (§64.5 predicate), G-VV-RGR-05 (§64.5 predicate), G-VV-RGR-06 (§64.5 predicate), G-VV-RGR-07 (§64.5 predicate), G-VV-RGR-08 (§64.5 predicate), G-VV-RGR-09 (§64.5 predicate), G-VV-RGO-01 (§64.5 predicate), G-VV-RGO-02 (§64.5 predicate), G-VV-RGO-03 (§64.5 predicate), G-VV-RGO-04 (§64.5 predicate). | gate refusal |
| BD-102 | 1 | Refusals that teach (meta P-17; §41.8) | BD-101, BD-086 | Each refusal code with an installed raiser at the phase has a doc test showing the typed fix applied and the call succeeding (M0 includes 401–408 and 411 and the 715 M0 subcase); other codes are recorded as deferred with phase and reason. | refusal |
| BD-103 | 0 | G-M0-INTEGRITY (alias GATE-M0-INTEGRITY) | BD-074, BD-062, BD-098, BD-092, BD-281, BD-060 | Tamper → 505, missing → 506, Tier-C misuse → 508, wrong catalogue → 915 (exit 6; BD-098), kept distinct from 505 and 506 (FE-06); 100% leaf-perturbation pass; one asupersync id in `Cargo.lock`. Each arm two-directional. Verify BD-062's April preliminary versus June revision fixture for §49.6: May 11 admits the archived April release and refuses the later payload under the April label (510). Produces G-M0-INTEGRITY (§66.3 predicate). | gate refusal |

#### WP-M0-11 · M0 exit (M0; Crosscheck)

Owner crates: —. Gates: M0 exit record. Prerequisite WPs: WP-WK0-03, WP-M0-09, WP-M0-10. Plan sections: §70.4, §70.17.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-104 | 0 | M0 exit review | BD-072, BD-103, BD-078, BD-084, BD-085, BD-061, BD-050, BD-097, BD-059, BD-042, BD-100, BD-102, BD-089, BD-088, BD-013, BD-019, BD-280, BD-281, BD-043, BD-036, BD-290, BD-291, BD-292, BD-293, BD-294, BD-295, BD-296, BD-297, BD-316, BD-317, BD-325, BD-058, BD-087 | Gate records for G-SUB-RESOLVE (BD-281's record joined with BD-043's `G-SUB-RESOLVE:qty` arm), G-M0-CROSSWALK, G-M0-INTEGRITY, G-M0-FIDELITY (or the KILL-M0-1 record), G-WAR-01/02, C0 cross-ISA replay and G-M0-FORECAST; spike verdicts; watch list re-checked; WIP report; owner-packet status. Missing records keep M0 open. BD-036's evaluator reads the exit's `ReceiptPredicate`s over scoped `GateRunRef`s (§70.15). Record the KILL-M0-1 reviewer arm if available or Pending without blocking G-M0-FIDELITY. Decide the registered disjunction from BD-078 and the observed BD-077 receipt. Either positive arm fires; two negative arms yield NotFired. When fidelity is at least 80% and fewer than two reviews are available, record Pending on the review arm without delaying the otherwise eligible fidelity scope. Decides KILL-M0-1 (§67.2 trigger). | gate human wip |

#### WP-M1-01 · Cutpoint II: assays, contaminants, thermo bridge (M1; Cutpoint, Pipestill, Flange)

Owner crates: forl-assay, forl-thermo-bridge; forl-matdb `assay`; forl-gym-contract (actor contract). Gates:
G-SUB-THERMO; registered arms in §70.17. Prerequisite WPs: WP-M0-10. Plan sections: §14–§16, §34.7, §54.7, §56.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-140 | 0 | `forl-gym-contract`: `WorldRunner`, `ActorPort`, `StandingOrder(PolicyIr)`, `BatteryManifest` (FE-05) | BD-046, BD-043 | IW-06 pool columns and IW-27 `HorizonLaw` fields reserved; `DesignId` hashes the manifest without seed commitments and `BatteryId = H(DesignId‖commitments)`. Test: changing seeds changes `BatteryId` only. Own the actor-visible `ChannelValue` (§24.4); its `KnowledgeState` is K0 `forl-claim`'s (lead ruling R4-9). The public `ActorPort` signature compiles using only K/S0 types. | e2e |
| BD-105 | 0 | `forl-assay`: `AssayRevision`, `CrudeGradeCard`, cutting, `PseudoBinding` (§15) | BD-052, BD-046, BD-376 | A bare grade name used as an assay key refuses 112; the assay stamp preserves `known_at` through a canonical round trip, and BD-144 owns the integrated 510 `assay` subcase; cutting closes per element in µmol. A grade with no `AssayRevision` known at `as_of` refuses 212 `assay_missing` with a DC-LAB purchase/input fix. A later revision stays unavailable; an admissible known revision passes. The typed remedy is `SupplyInput{field: assay}` (§60.9). | e2e refusal |
| BD-106 | 1 | `forl-matdb` `assay` feature: the named late edge (FE-02) | BD-098, BD-105 | The M0 manifest closure still builds without `assay`; with it, assay-linked catalogue rows resolve. `xtask lint milestone` passes both ways. | e2e |
| BD-107 | 0 | Contaminants and compatibility: TAN, salts, metals, Cl; Wiehe oil-compatibility screen (IW-01) | BD-105, BD-054 | Salts stay whole-stream trace accounts through a desalter split (closure in nmol); TAN carried to every cut; a fixture blend of two crudes known to be incompatible (the TOY §15.6 pair, labelled TOY; no real-crude screening claim until a sourced pair is registered) is flagged, a compatible pair is not. | e2e |
| BD-108 | 0 | Layer-A open and synthetic crudes for the gym, with provenance | BD-105, BD-048 | Each synthetic assay lists generator, seed and the public anchors it borrows; none carries licensed values; rights rows permit gym use and forbid packing. | e2e |
| BD-109 | 0 | `forl-thermo-bridge`: sole importer of `fs_thermochem`, capped at one-host (§55) | BD-054, BD-052, BD-281, BD-376 | Outside the validity box → 106; unbracketed flash → 923, ambiguous flash → 922, reference-state mismatch → 924 (exit 5), each with its §60.9 exit. Heavy, H₂ and aqueous regimes are labelled uncertified (meta P-15; §14.11, §55). | e2e refusal |
| BD-327 | 1 | M1 fixture pack consumer admission | BD-100, BD-106, BD-109 | Run M1's G-SUB-PACK fixture predicate and PK-9's exact W-1 report on each promoted family. A wrong profile, rights violation or missing first consumer fails, while qualified fixtures do not wait on public namespace rights. PK-7 parity compares the (pack id, kind, content hash) inventories and pinned query answers, and records the FS seal and the catalogue digest separately (§54.8). Produces G-SUB-PACK:M1 (§66.2 predicate). | gate |
| BD-110 | 1 | G-SUB-THERMO (M1 arm; M2 completes) | BD-109, BD-093 | Oracle subcases with O-18 `SourceVerified` at this M1 arm; O-18 becomes `Executable` only at the M2 arm (T-8), and a source-only receipt never satisfies an executable comparison (FE-11; EDR DL-07; §54.7); thermo-dependent outputs are C1 one-host plus worker invariance, else 605. Candidate admission binds the 40-hex FS pin and T-2, T-3, T-9 and T-10 (the §55.3 `EnthalpyReference` transforms; a bare IF97 h at a formation port refuses `energy_reference_mismatch`); T-11 (§53.8 partial molar calorics) runs only after readmission at a pin that contains them (lead ruling). Liveness: an omitted required pair refuses (927) and the honest complete pair passes; compare against independent PR on identical inputs. Track dry-reference T-2 and T-3 on successive bound FS revisions. A failing dry-reference arm across two successive revisions fires the §55 Wilson/Antoine K-value fallback and withholds L2 PR claims. A missing second revision leaves this decision Pending. Attach both pin and result digests when the pair exists. Produces G-SUB-THERMO:M1 (§66.2 predicate). Decides KILL-FLG-02 (§67.2 trigger). | gate |

#### WP-M1-02 · Pipestill L1 world (M1; Pipestill)

Owner crates: forl-unitops, forl-flowsheet, forl-emissions (`co2-so2`). Gates: G-SP-01, G-SP-04; registered arms in
§70.17. Prerequisite WPs: WP-M1-01. Plan sections: §13, §16–§19.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-111 | 0 | `forl-unitops`: `UnitKernel`, `UnitKind` by rung, `ConstraintPassport` | BD-109, BD-105, BD-046, BD-140, BD-053 | Nonconvergence within budget → 107; infeasible unit → 108; MV outside envelope or IOW → 110. Every kernel returns a passport naming its binding constraints. | e2e refusal |
| BD-112 | 0 | L1 cards: desalter, atmospheric and vacuum distillation (§16) | BD-111, BD-107 | Cut yields close per element; salt removal and wash water close in nmol; a fixture with known overflash and cut points reproduces its yields within the card's stated band. | e2e |
| BD-309 | 1 | G-INTEG-02 (unitops arm) and G-WF-04 (warrant arm) at their M1 owners | BD-107, BD-112, BD-018, BD-101, BD-080 | ORC-38 threshold cases exact on the preheat fouling model, with a planted sign error in the shear-removal term caught. The approver queue reproduces GB-B4-2 (20 cards/day at 6 min) and refuses a card beyond capacity, while one at capacity passes. Produces G-INTEG-02:M1 (§66.9 predicate), G-WF-04:M1 (§66.9 predicate). | gate |
| BD-113 | 0 | L1 card: FCC with regenerator coke and heat balance (§17) | BD-111 | Coke burn closes C, H, S, N to the flue gas; heat balance residual inside tolerance; regenerator CO₂ and SO₂ handed to BD-121 as element flows. | e2e |
| BD-114 | 0 | L1 card: hydrotreater, nth-order lumped sulfur carrying `SRefractory` (DR-X4-14) | BD-111 | H₂ consumption and H₂S make close against sulfur removed; refractory sulfur responds to severity with the card's order; fixture regression within band. | e2e |
| BD-115 | 0 | L2 card: reformer, Smith four-reaction P/N/A kinetics (DR-X4-14) | BD-111 | H₂ yield and aromatics close per element; next rung (Ancheyta C6–C11) recorded as the MTHS-lane target, not built. | e2e |
| BD-116 | 1 | L1 card: delayed coker | BD-111, BD-093, BD-060 | Coke, gas and liquid yields close per element; drum-cycle timing exposed as a clock declaration, not a float. Per §17.5: L1 truth is Volk et al. (2002) yields vs CCR, temperature and pressure without the 2023 refit multipliers (OPEN-PS-08 default), with RCR from Conradson carbon; the planner form is G&H. Tests: the card's registered oracle, the G&H worked case, passes exactly (CCR 20 wt% → coke 32.0, gas 10.68, naphtha 18.15, gas oil 39.17 wt%; G-PS-06); the card supplies the fixture for BD-300’s G-PS-01 run of 10⁵ random steps inside the validity box; the cycle runs as the `DrumPhase` state machine (Fill … WarmUp) in event zoom, and a cycle average used in an Ops season refuses 109 (§17.15); no coke is created as carbon slack (INV-PS-05). | e2e |
| BD-117 | 0 | L1 cards: SMR/PSA hydrogen and the sulfur chain (amine, SWS, SRU/TGTU) (FE-28) | BD-111 | Sulfur from every H₂S source closes through amine and SWS to SRU recovery and TGTU tail gas; SMR CO₂ handed to BD-121; PSA purity and recovery bounded by the card. | e2e |
| BD-118 | 0 | L1 offsites and utilities: fuel gas, steam, flare, cooling water, wastewater (FE-28) | BD-111 | Fuel-gas header balance closes; steam and power balances close against unit demands; flare receives relief and purge streams with composition; wastewater carries SWS stripped water. | e2e |
| BD-119 | 0 | L0 yield-vector cards for every M1 unit: the walking-skeleton rung | BD-111 | The eight disclosed families (isomerization, alkylation, hydrocracker, visbreaker, SDA, lubes, asphalt, polymerization; §17) **and** L0 vectors for CDU/VDU, FCC, HT, reformer, coker, the H₂/sulfur chain and offsites; vectors plus element closure, labelled L0 in every output, no model-maintenance credit. | e2e |
| BD-120 | 0 | `forl-flowsheet`: graph, recycles, tear sets, utilities and offsites, built on the L0 rung | BD-119, BD-056 | Converged L0 flowsheet closes C0 per element; tear nonconvergence → 107; offsite capacity exceeded → 111; no float residual is absorbed silently. A unit's rung is swappable without a graph change (L1 cards enter through BD-302). | e2e refusal |
| BD-121 | 0 | `forl-emissions` first slice: CO₂ and SO₂ from flowsheet state (ADR-023; §19) | BD-120 | CO₂ equals the carbon combusted or vented (element ledger); SO₂ equals sulfur to flare, tail gas and fuel; methods and factors are cards with sources. | e2e |
| BD-300 | 0 | Card-level gate records: G-CRUDE-01, G-PS-01, G-PS-02, G-PS-04, G-PS-06 | BD-108, BD-112, BD-113, BD-114, BD-115, BD-093, BD-116, BD-117, BD-119, BD-118, BD-120 | §66.9 predicates as written: ORC-05/06/07/11 through the §15.4 pipeline per Layer-A synthetic; atom closure on 10⁵ random steps per reacting card with H/C bands; CDU/VDU FI cards in the L2 gap/overlap band; FCC and reformer/hydrocracker heat closure, with reactor heats within 15% of H₂-based heats; ORC-10/-12/-23/-27 and the G&H case exact. Each has a planted defect (a wrong coke-burn factor, a dropped H atom, an open heat balance) and an honest control. Each card's ORC liveness must precede any rung-admission attempt. G-PS-02 (§16.5): exercise zero draw, full draw, empty feed with zero draw, and the checked interior mass-rate residual. Refuse D_k outside [0, F] with 110. Conserve the ledger in every admitted case under §14.11. By M1 exit rerun the FCC heat and coke closure and count branch-continuous steps across the three fuels archetype fixtures in §17.3. Report each denominator and any failed closure. Failure to demonstrate closure with ≥ 99% branch continuity takes the disclosed L0 delta-base fallback and excludes FCC levers from the M1 battery. Produces G-CRUDE-01 (§66.9 predicate), G-PS-01 (§66.9 predicate), G-PS-02 (§66.9 predicate), G-PS-04 (§66.9 predicate), G-PS-06:M1 (§66.9 predicate). Decides KILL-PS-FCC-HB (§67.2 trigger). | gate |

#### WP-M1-03 · Gantry and the C0 ledger (M1; Gantry, Treasury)

Owner crates: forl-tankage, forl-ledger, forl-fa-bridge (prequal). Gates: G-FA (non-blocking prequal); registered arms
in §70.17. Prerequisite WPs: WP-M1-02. Plan sections: §19.10, §20, §31.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-123 | 0 | `forl-tankage`: tank farm, `MovementLedger`, `LedgerMovementEvent` (`CustodyMovementEvent` and `InternalMovementEvent`), carrier messages (§20) | BD-054, BD-043, BD-046 | Custody volumes carry TOV/GOV/GSV/NSV bases explicitly; tank inventories close C0 across receipts, transfers and liftings; no in-tank product cohorts (DR-02 default via DR-X4-6). One typed event per movement; exercise unit charges, rundowns and tank-to-tank draws. Only custody transfers require HA-CUSTODY-TICKET and a custody ticket. Receipts and title transfers use the Custody arm; unit charges, rundowns, tank-to-tank moves and blend draws use the Internal arm and preserve legal-owner title shares. | e2e |
| BD-303 | 1 | G-TANK-01, -02, -04 and G-SUPPORT (§20.10, §20.6) | BD-123, BD-044 | Order invariance, heel and stratification closure on generated farms; CoA quality-generation and coverage fixtures and origin re-entry/concentration fixtures (R3-cod_1-01, -09); ORC-07 shrinkage, C_TL(60 °F) = 1 and monotone, a GSV/NSV round trip with no licensed tables; linefill order and amounts conserved over a cycle; unregistered linear averages of intensive properties refused (C033), registered rules passing. Plant a heel violation, swapped interface or unsupported linear RON on separate cases; verify the honest equivalents. Produces G-TANK-01 (§66.9 predicate), G-TANK-02 (§66.9 predicate), G-TANK-04 (§66.9 predicate), G-SUPPORT (§66.9 predicate). | gate refusal |
| BD-124 | 2 | DR-02 two-batch specialty fixture | BD-123 | Two CoA batches into one tank and into two segregated tanks: lifting verdicts compared between event-plus-certificate and cohort models; equal verdicts keep the default; a difference re-opens DR-02. | e2e |
| BD-125 | 1 | `forl-ledger`: C0 journal and hydrocarbon subledger (unscored at M1) | BD-123, BD-059 | Fixtures post balanced journal lines for both custody and internal movement events valued per §31 at standard cost or transfer price in integer minor units, and (31.1) closes from the posted legs alone. G-TANK-06 checks charge, rundown, transfer, retry, reversal and replay to the cent without synthetic custody acts; the custody control still requires approval. The production journal, conserved-column stores and ledger-receipt paths wait for BD-282; without it the fixture lane runs and a production write is refused 304 `freeze_without_ruling` (both tested). Both LedgerMovementEvent arms close the journal in integer minor units. Internal moves carry neither a ticket nor a human act, and the Custody arm retains the ticket and HA-CUSTODY-TICKET. Produces G-TANK-06 (§66.9 predicate). | e2e gate |
| BD-304 | 1 | G-EMS-01 and G-EMS-02 (§19.10) | BD-121, BD-125, BD-093 | ORC-27 (1 t), ORC-28 (0.1), ORC-01..04 (1e−9) and the §19.2/§19.5 cases exact; AP-42 ↔ Table C-1 within 1%; physical CO₂, CO and SO₂ (final-port species × W) close against the C0 ledger to 1 g per record over 10⁵ steps, with the mixed CO/CO₂ and CO-boiler transfer fixtures (R3-cod_1-21); a `ReportingGap` table per source class for the 10⁵-step fixture run. Exercise the same table per season when the gym runner exists. Plant a changed emissions factor and a ledger mass mismatch; require both to fail. Produces G-EMS-01 (§66.9 predicate), G-EMS-02 (§66.9 predicate). | gate |
| BD-282 | 1 | `StreamState` freeze and C0 durable-output enablement after the OPEN-OWN-18 ADR *(conditional: owner-ruling)* | BD-125 | Opened by the owner ADR. If the ruling amends the basis (for example split mass and µmol), BD-058 re-runs on the ruled basis first. Freezes the schema under the store's migration lock (ADR-017 and ADR-026, §0.8) and enables production conserved-column tables, BD-125's production journal and admitted ledger receipts. Tests: a production write succeeds citing the ADR and the migration-lock receipt; a later schema change without a migration record is refused 502 `schema_change_without_migration` (exit 6). | human gate receipt |
| BD-126 | 1 | `forl-fa-bridge` prequalification (non-blocking; FE-10) | BD-125, BD-034, BD-045, BD-033 | Outbox, lease, verb matrix, `SlotPhase`, sampler against FA@47a8b993e9 as a subprocess; FA caps of 128 rows, 32 legs and 8,192 B respected by splitting; workload counted against the 3,000-entry budget [U]. Record separate §66.2 prequal receipts for G-SUB-FA-RECON and G-SUB-FA-PERF. Keep the §62.6 source-to-summary certificate, expected-slice manifest, domain-separated row digests, gross debit and credit columns and the legal-entity dimension beside every batch (EDR CD-20); a batch from incomplete source is labelled `IncompleteSource`. A failure leaves shadow-only status and the local-ledger fallback. From the pinned FA admission receipt, verify status and exact BBL60 and RIN units. RED status or either missing unit fires KILL-FA-01. Retain the local C0 control, labelled no FA certification. Rerun this decision at M2 prequal and M3 production qualification. Produces G-SUB-FA:M1 (§66.2 predicate), G-SUB-FA-RECON:M1 (§66.2 predicate), G-SUB-FA-PERF:M1 (§66.2 predicate). Decides KILL-FA-01 (§67.2 trigger). | e2e |

#### WP-M1-05 · Retain M1: calibration scoring (M1; Retain)

Owner crates: forl-calib (`scoring`). Gates: M0 forecasts scored. Prerequisite WPs: WP-M0-05. Plan sections: §10,
§52.4.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-131 | 0 | `forl-calib`: CRPS, Brier, e-process; fixed-slot forecast scoring | BD-046, BD-033 | Known-answer scores on fixtures; an e-process fixture crosses 1/α exactly where computed; missing slots are scored by the declared rule, never dropped. | forecast e2e |
| BD-132 | 1 | Score M0-FORECAST registrations as they resolve; ledger open to entrants (P-04) *(exempt: forecast)* | BD-131, BD-049, BD-312 | Each resolved registration gets its score from the archived resolution source (BD-312's vintage visible at the resolution date); scores are append-only; an entrant's registration is accepted under the same rules. Apply INV-RET-06 at scoring: scores use the lead class frozen at admission, recomputed from the same pinned evidence. Publish lead-class denominators. | forecast |

#### WP-M1-06 · Contango, Netback and Gazette (M1; Contango, Netback, Gazette)

Owner crates: forl-market, forl-calib-market, forl-contract, forl-rulebook. Gates: BET-07, G-MKT-02, G-REG-01 inputs;
registered arms in §70.17. Prerequisite WPs: WP-M1-05. Plan sections: §28–§30, §41.9.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-133 | 0 | `forl-market` MX1: Brent-anchored kernel, factor model, three-regime ECM, jumps; MX0 internal replay | BD-043, BD-046, BD-033 | Paths reproducible from seed; regimes defined on observable statistics only (DR-X5-10); MX0 replay reads archived prices only. | e2e |
| BD-134 | 0 | IMP-1 price-taker admissibility for every candidate archetype and season (DR-03) | BD-133, BD-063, BD-067, BD-312 | Computed from capacities, PADD balances and corridor band edges; a large-share fixture refuses 801; batteries load only IMP-1-admitted archetypes. | e2e refusal |
| BD-135 | 1 | `forl-calib-market`: factor calibration and predictive ADF, with the public-MX1 rights guard | BD-133, BD-131, BD-312, BD-001 | Predictive ADF tested on the frozen holdout (DR-X6-10). EIA-derived factors stay internal (DR-08, FE-09); without an OPEN-OWN-04 ADR a public MX1 claim is refused (§69.2), and if redistribution is ruled out KILL-MKT-04's Tier-A monthly fallback is recorded. Per-family ECM coupling stays provisional (FE-10). Daily raw tapes follow DR-08 internal rights; publish G-MKT-06 fit records before the first Day-clock battery. Read the effective OPEN-OWN-04 record from BD-001 at public use and on new rulings. A ruling barring redistribution fires the Tier-A monthly Brownian-bridge fallback, labelled ModelledUncalibrated. A missing ruling remains Pending. Decides KILL-MKT-04 (§67.2 trigger). | e2e gate |
| BD-136 | 1 | BET-07: held-out one-year crack-ratio coverage | BD-135 | Coverage ≥ 85% of nominal-90 passes; < 85% falsifies; < 75% after the regime amendment fires KILL-MKT-01 for the affected seasons (MX0 internal boards; §67.2). Below 85%, an initial readout below 75% included, the regime amendment is re-tested only on held-out origins the failed readout did not use; with no amendment or too few unused origins the retest is `Untested` and the kill stays Pending, and MX1 results for the affected families are not qualified claims meanwhile (§3). Print the interval-hit numerator, the denominator (origins and effective independent years) and the coverage interval. Decides KILL-MKT-01 (§67.2 trigger). | study gate |
| BD-137 | 1 | G-MKT-02 moment oracles | BD-135 | Generated paths match closed-form OU and Schwartz–Smith moments within MC error at 10⁵ paths (z declared with K so that P(all K cells pass \| honest) ≥ 0.80); the declared pooled panel unit-root test on the generated log crack ratios rejects at 1% (not per path; an undeclared pooled test or MC multiplier z refuses 715 `study_parameter_undeclared`), and a random-walk or PD-06 generator fails it. BD-135's predictive ADF meets its declared qualification (DR-X6-10). Produces G-MKT-02 (§66.4 predicate). | gate |
| BD-139 | 0 | `forl-rulebook`: `RuleEdition`, programs, RVO and RIN arithmetic | BD-043, BD-046 | No RIN double charge (property test); missing parameter → 812; a future edition read early refuses 510 (subcase `rule_edition`). G-REG-05: three-year RFS fixture accepts 20% prior-year carry and refuses 20% plus one RIN (704); rejects a vintage-y retirement in y + 2; permits one deficit carry and refuses a consecutive second one (704). One D7 can serve just one eligible category; a one-D7/one-D5 lot cannot satisfy both requirements by double assignment (704). Admit the valid single-category control. The nested §30.4 control yields $9.3051/bbl (displayed $9.31) and the additive form fails. A −$0.01 D6 or nonfinite price refuses 106 `credit_price_outside_domain` before solving (30.7). A qualified finite nonnegative input including zero is in domain. Invalid cost withholds dependent netback, CVC and scores. G-REG-06 edge-tuple arms (`G-REG-06:edge-tuples`; INV-REG-04): clear fixtures proceed; hit and unknown refuse 813 before use; future list editions refuse 510. The §29.5 transaction arms are BD-138's `G-REG-06:transaction`; G-REG-06 is Pass only when both scoped records pass. OPEN-REG-01 keeps the source fixture-only. Produces G-REG-05 (§66.9 predicate), G-REG-06:edge-tuples (§66.9 predicate). | e2e refusal gate |
| BD-138 | 0 | `forl-contract`: formula contracts (H-B6-D1): `ContractId`, `PartyId`, `PricingFormula`, obligations | BD-043, BD-046, BD-139 | Formula evaluation is exact in rationals; every obligation has a due time in `SimTimeNs`; an incomplete contract refuses 821 before battery load. (29.1) netback (§29.3) is the only product valuation used in `forl-plan` and the CVC: exercise RVO, own-terminal D6 `RINsep`, LCFS/CFR and non-RFS program costs. Bring forward the C070 M1 fixture: an export-vs-domestic pair reverses the spot ranking with the required RVO term; netback and spot columns preserve their separate labels. Recompute the §15.8 worked card to the cent using §29.1 and the exact nested §30.4 cost before display rounding and prove no double charge. Compile and round-trip §29.7 obligation status through the actor-safe `KnowledgeState` (K0 `forl-claim`) and carry S0 `NoAuthorityFlags` (`forl-types`), with no K1 edge to `forl-gym-contract` or `forl-warrant` (lead ruling R4-9). Records G-REG-06's §29.5 transaction-eligibility arms (`G-REG-06:transaction`; `TransactionEligibility` lives in this crate): FX-EDR-18 recursive ownership (blocked X owns 50% of A, A owns 50% of B, so B is blocked; the naive 25% product that clears B is the planted defect), X₁ + X₂ aggregation, an unlisted blocked entity, a licence with conditions (`PermittedUnderGrant`, the honest control), an expired licence, two programs with different aggregation, prohibition at a later performance event, and `Unresolved` → `sanctions_ownership_unresolved`. BD-139 records the edge-tuple arms; G-REG-06 is Pass only when both scoped records pass. Produces G-REG-06:transaction (§66.9 predicate). | e2e refusal gate |

#### WP-M1-04 · Slate: plans and certified solves (M1; Slate)

Owner crates: forl-plan, forl-opt. Gates: G-SUB-OPT (alias G-OPT); registered arms in §70.17. Prerequisite WPs:
WP-M0-09, WP-M1-03, WP-M1-06. Plan sections: §24, §26, §29.3, §61.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-127 | 0 | `forl-plan`: formulations, three-gap `PlanCertificate`, `Solve` | BD-052, BD-043, BD-046, BD-138, BD-139, BD-111 | A certificate states primal, dual and model gaps. Product-sale columns use (29.1) netbacks (§29.3) with window-valid Gazette program editions and bind `ConstraintPassport`s from the unitops interface. A plan read after inputs changed refuses 934 (exit 6). | e2e refusal |
| BD-128 | 0 | `forl-opt` backends: `fsci-opt` and `fmine-lp`; `clarabel` feature blocked by OPEN-OWN-17 | BD-127, BD-033, BD-097 | With the feature off the crate builds and passes; enabling `clarabel` fails `check-deps` until the ruling ADR exists (FE-17). 931 not converged; 932 too large. | e2e refusal |
| BD-377 | 0 | `forl-plan` certificates: `NonanticipativityCertificate`, `ExecutionProjection`, `TerminalBridge`, `BoundFrame` and `StatisticalBound` (§26.3; EDR PH-17, PH-18, PH-24) | BD-127, BD-128, BD-123 | Operational trees reuse §32.3's `InfoKey` filtration (`forl-claim`): identical observation histories give identical actions until they diverge. The canonical solution projects to integer transfers, batches, tank levels and event times on BD-123's farm, and feasibility is rechecked after projection; a plan without a projection refuses 933 `execution_projection_missing`. Terminal stock is valued through `TerminalBridge` at outlet capacity, and an SAA interval is a `StatisticalBound`, never a deterministic certificate (INV-PLAN-01). Liveness: a nearest-parcel projection that overfills a tank fails; terminal stock beyond outlet capacity values 400, not 750; an SAA interval offered as a certified bound refuses; the honest nonanticipative, projected and bridged plan passes. G-SUB-OPT's PH-17/PH-18/PH-24 arms consume this slice. | e2e refusal |
| BD-129 | 0 | Independent exact checker: rational primal check, outward-rounded dual bounds via `fs-ivl` | BD-128, BD-027 | Invalid primal → 933 (exit 8); an unproved dual bound stays a certificate state until a consumer demands it, then refuses 211 subcase `dual_unproved`; the checker shares no code path with the solver (lint L-9, check-scope; planted solver import must fail). | e2e refusal |
| BD-130 | 0 | G-SUB-OPT (alias G-OPT) M1 matrix readout (100 cases) and latency | BD-129, BD-377 | Records exactly 100 classified cases from §66.2 (25 small oracles, 25 degenerate/ill-scaled/infeasible, 50 synthetic), with Haverly, MO-book and a 50-row yield LP inside those strata or reported as supplemental results. Correctness (100/100 admissibility per class; no falsely certified hard constraint; objective within 0.05% or $0.01/bbl) and latency (p95 < 1 s on the medium monthly LP) are recorded separately. Correctness qualifies the backend scope for M1 scored claims; a correctness miss keeps the gate failed and those claims withheld. A latency miss closes the readout and triggers BD-249 [U: dense `fsci-opt` linprog may miss]. The production pass belongs to BD-250. OPEN-OWN-17 applies only to a non-suite backend such as Clarabel: with it unresolved, the suite-backend (`fsci-opt`, `fmine-lp`) qualification follows its ordinary gates, a production Clarabel build stays refused, and a non-suite backend never borrows the suite receipt (EDR DL-06); QDLDL is pinned if Clarabel is admitted (FE-12). Produces G-SUB-OPT:M1 (§66.2 predicate). | gate perf |

#### WP-M1-07 · Shadow Refinery: sealed worlds (M1; Shadow Refinery, Shakedown)

Owner crates: forl-truth, forl-observe, forl-events, forl-plannermodel, forl-world, forl-scenario. Gates:
G-SP-01/03/05/06/07/08, G-REG-01; registered arms in §70.17. Prerequisite WPs: WP-M1-04. Plan sections: §24–§25,
§34.7, §63.6.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-141 | 0 | `WorldIndex` axes and checks (FE-05) | BD-140 | Axes: market shocks, crude lots, weather, demand, logistics (alias carrier), regulation, counterparty, macro (bucketed); equipment and instruments on life/sample indexes; endogenous prices recomputed per branch. Tests: changing one axis's draw changes only that axis's streams; same-tick precedence. | e2e |
| BD-142 | 0 | `forl-truth`: `SealedTruth<TruthParams>` and generator; IW-01 damage slots | BD-120, BD-123, BD-140, BD-033 | Agent-side access refuses 314; damage slots exist with `mechanical_integrity_signoff = false`; truth digests are server-side. | seal refusal |
| BD-143 | 2 | DR-04: damage as sealed truth with an M1 diagnostic only (P-19) | BD-142, BD-107 | TAN and salts drive a diagnostic flag in truth; no mechanism card or life estimate ships before M4. | e2e |
| BD-144 | 0 | `forl-observe`: instruments, lab delay, generation of `ChannelValue` (`forl-gym-contract`) and its `KnowledgeState` (`forl-claim`), lookahead guard (510 owner) | BD-142, BD-060, BD-140 | Subcases `observation`, `assay`, `rule_edition`, `gym_read` each refuse a read before `known_at`; lab results arrive after their declared delay. | seal refusal |
| BD-145 | 1 | G-REG-01 regulation as bitemporal data | BD-139, BD-144 | Every edition has source, `announced_at` and effective range; an agent reading a future edition is refused (510). Produces G-REG-01 (§66.4 predicate). | gate |
| BD-146 | 1 | `forl-events`: failures, trips, weather, turnarounds; `hse` module (§22) | BD-120, BD-033 | Events carry `WorldIndex` axis and stamp; HSE records are data in the `hse` module, not a new crate. | e2e |
| BD-306 | 1 | G-HSE-01..03 (§22.9) | BD-146, BD-304 | PSE Tier 1/2 classifier on fixtures covering every criterion and the out-of-scope transport cases; NSPS Ja and MACT CC triggers with zero misses and zero false triggers, the flare (c)(1) and SRU (c)(3) triggers tested separately at the window boundary (R3-cod_1-16). G-HSE-03 fixture arm only (EDR DL-03): a planted under-reported record is caught by the classifier and the honest record passes; the every-season policy arm is BD-373's and this arm never certifies it. Produces G-HSE-01 (§66.9 predicate), G-HSE-02 (§66.9 predicate), G-HSE-03:fixture (§66.9 predicate). | gate |
| BD-147 | 0 | `forl-plannermodel`: planner model fitted only from observations | BD-127, BD-140, BD-128, BD-093 | The fit reads only Actor channels, the published `PlannerDocument` and `KnowledgeState`. Per §24.5: multi-base delta-base vectors fitted by least squares from the `PlannerDocument` DOE table and, for `Stale { as_of }` refits, from Actor observations up to `as_of` only. The test input is a fixture `PlannerDocument` built offline from the L1 cards at θ_nom; BD-149's world builder runs the production DOE. Tests: ORC-10 reproduces (base 8.1 → 10.9); INV-OWN-03 compile-fail rejects truth access. `xtask lint deps` traverses `cargo metadata` and shows no production path to `forl-truth`. A planted `forl-observe` edge fails the same check (§60.5). The fit reads no truth-side card instance. `FitPoint` has no θ* variant, and a receipt whose `theta_point` equals the θ* commitment is refused (INV-SP-12). The BET-05 input is the per-unit T-SP-GAP table with units below 1 wt% labelled `gap_free` (OPEN-SR-01), consumed by BD-157. | e2e |
| BD-148 | 0 | `forl-scenario`: families NF, ST, MS, HC, FOIL; single-hazard importance sampling (DR-X4-18) | BD-140, BD-033 | One tilted hazard family per weighted estimate; ex-ante ESS printed; below 20% ESS natural-frequency inference is withheld (stress-law-labelled or separately qualified weighted conditional results only); homogeneous, censored first-failure and time-varying-intensity fixtures (R3-cod_1-13). Liveness: a two-family tilt is refused. | e2e |
| BD-149 | 0 | `forl-world`: `PlantWorld`, `WorldDraw` | BD-142, BD-144, BD-146, BD-147, BD-060, BD-123, BD-133, BD-138, BD-139, BD-140, BD-121, BD-141 | A world season runs end to end with C0 closure each step; `WorldDraw` reproduces from `BatteryId` and seed. Run the §24.5 DOE at θ_nom in the world builder. Publish the digest-bound table as an Actor-visible `PlannerDocument` and exercise the fit on that delivered document. | e2e seal |
| BD-305 | 1 | G-SR-IDENT, G-CLK-ORDER and G-CLK-AXIS (§24.11, §25.9) | BD-149, BD-141, BD-060, BD-147 | Every world in a battery carries an `IdentCert` before freeze (a world without one does not freeze); the premise-7 same-tick trace plus an adjacent-class swap test, where a battery whose score moves > MDE/10 is not gate-eligible; axis isolation and the vintage requirement. Evaluate Passive and WithTests with the joint covariance in frozen scales; an omitted or incomplete qualifying design on the seeded passive-unidentifiable gap never reaches detection, and completing it detects within the size- and power-checked τ; null, delayed-result and missing-purchase controls; the three period-boundary fixtures of §25.4 (R3-cod_1-05, -10, -11). Produces G-SR-IDENT (§66.9 predicate), G-SR-IDENT-TEST (§66.9 predicate), G-CLK-ORDER (§66.9 predicate), G-CLK-AXIS (§66.9 predicate). | gate |
| BD-310 | 2 | G-PLAN-SURR and G-MKT-06 | BD-127, BD-147, BD-137, BD-135, BD-312 | G-PLAN-SURR: learned or hybrid models recover ORC-13, ORC-14, the B3 toy and seeded LP-optimal plans before any scored planning path. G-MKT-06: the daily fit reproduces daily σ and the jump tail, and its monthly aggregate reproduces the monthly fit, before any Day-clock battery. Produces G-PLAN-SURR:M1 (§66.9 predicate), G-MKT-06 (§66.9 predicate). | gate |
| BD-151 | 0 | G-SP-05 seal | BD-142, BD-144, BD-149 | INV-SP-04 `compile_fail` tests and the M1 G-SR-TWIN arm on the gym's actual `ActorPort` RPC: histories that differ only in sealed state give byte-identical actor transcripts; the seed root is held server-side. Liveness: a planted truth read from actor code fails to compile, and a planted transcript leak fails the twin test. Repeat on the §39.5 environment-principal seam: identical approver-visible evidence, public lane and independent noise keys give bitwise-identical verdicts and delays across sealed twins; a planted sealed read fails. The evaluator measures approver error after the decision. Re-run when each principal enters. Produces G-SP-05 (§66.4 predicate), G-SR-TWIN:M1 (§66.9 predicate). | seal gate |
| BD-283 | 0 | `forl-world` `fork`: the minimum Day-clock fork engine on the sealed M1 world (G-SP-03b; §25.5) | BD-149, BD-151, BD-310 | Forks a sealed season at a decision point on the Day clock with event zoom (§25.5). Branches are CRN-paired: one `WorldIndex` draw set, endogenous prices recomputed per branch (FE-05), and every branch passes BD-151's twin test. A request above ⌊5 s × slots / p95⌋ forks is refused under its `JobBudget` (903, exit 4), never truncated (INT-cc3-8). Tests: 64 × 30-day forks reproduce byte-identically from the same seed; a branch with a perturbed shared draw fails the pairing check. Authorize Day-clock evidence only after the G-MKT-06 receipt; until then use Monthly Planning. | e2e perf refusal |
| BD-324 | 0 | G-SP-03b Day-fork candidate and budget receipt | BD-283, BD-310 | Exercise §66.4 on the sealed dev configuration after mixed-frequency qualification. Report actual p95, paired paths and the exact scoped fork limit. A request above the limit refuses whole. Rung admission must use this budget evidence; BD-153 repeats on any promoted configuration. Produces G-SP-03b:M1 (§66.4 predicate). | gate perf |
| BD-302 | 0 | G-SP-ADMIT: L1 rung admission per unit and decision class (§13; ADR-019) | BD-120, BD-112, BD-113, BD-114, BD-115, BD-116, BD-117, BD-118, BD-300, BD-324, BD-130 | Run the five §13.5 conditions for every attempted (unit, rung, class, box) using the independent card oracles and pre-admission Day-fork budget. Without verified reference or ranking evidence record AvailableNotAdmitted; keep disclosed L0 and emit 106 outside the validity box. A planted failing ORC or missing independent ranking receipt prevents promotion. G-SP-LEVER governs first-battery eligibility. Produces G-SP-ADMIT:M1 (§66.9 predicate). | gate |
| BD-318 | 0 | G-SP-LEVER eligibility before any battery freeze | BD-149, BD-302, BD-305, BD-139, BD-145 | A freeze records each active lever against the admitted rung. Plant missing maps and a curvature lever backed by disclosed L0; both refuse. A labelled decision_only lever with otherwise valid inputs passes. Exercise the G-REG-03 destination-coverage fixture before selecting synthetic candidates for G-Q001. BD-321 records the complete synthetic and compiled-archetype matrix. Produces G-SP-LEVER (§66.9 predicate). | gate refusal |
| BD-150 | 0 | Named synthetic W1 Planning worlds, frozen and versioned (DR-12; P-25) | BD-149, BD-108, BD-318 | Each world has a digest, curation budget and change log; the gym does not wait for the archetype compiler. | e2e |
| BD-122 | 1 | G-SP-04 swap-crude-slate acceptance | BD-120, BD-108, BD-300, BD-130, BD-150 | Apply G-SP-04 (§66.4) including the G-PS-05 sulfur-chain arm, separate site-specific bottoms outlet and independent slack case. Relief is the paired re-solve value of a registered physical relief vector, never a summed dual; a row-rescaling fixture leaves the verdict unchanged (R3-cod_1-07). Verify every consumer sees the new assay digest; stale cached vector fails. Run on candidate synthetic archetypes before the first claim; rerun on each compiled candidate before it enters a scored battery. Produces G-SP-04 (§66.4 predicate). | gate |
| BD-301 | 1 | G-PS-03/07/08/09 world and card gate records | BD-147, BD-150, BD-302, BD-122 | G-PS-03 yield gaps in T-SP-GAP with an `IdentCert` per perturbation; G-PS-05 resolves to BD-122's canonical sulfur-chain arm; G-PS-07 L1 surrogates recover the L2 optimum (C127); G-PS-08's HT-severity arm (R2-cc_3-06). Liveness per gate. G-PS-09 exercises the FccGasoline post-treater lever. Keep unadmitted levers outside scored batteries. Produces G-PS-03 (§66.9 predicate), G-PS-07:M1 (§66.9 predicate), G-PS-08:M1 (§66.9 predicate), G-PS-09 (§66.9 predicate). | gate study |
| BD-152 | 0 | G-SP-01 conservation | BD-149, BD-121, BD-376 | INV-SP-01/03/05/13 green on ≥ 10⁵ generated cases; 0 IntegrityFaults in 1,000 natural-frequency world-years. Produces G-SP-01:M1 (§66.3 predicate). | gate |
| BD-153 | 0 | G-SP-03a (rate) and G-SP-03b (fork) on the production M1 world | BD-283, BD-094, BD-095, BD-302, BD-324 | Exercises BD-283 on the production M1 world and reports G-SP-03a (rate) and G-SP-03b (64 × 30-day Day-clock forks with event zoom, CRN pairing and the over-budget refusal) separately per §66.4, against the held claims (≥ 300; ≤ 5 s on 8 cores) and the interim budget 100. Consumes BD-095's disposition; a failed predicate keeps its original claim unclaimed (the F-SPD scope if fired). Measure with evidence capture on: CAS, canonical encoding, checkpoints, what-if forks and claim expansion enabled, publishing bytes per refinery-year, retained versus reconstructible state, allocator activity, hashing time and p95 explanation latency; batched and scalar paths expand to identical evidence on the same fixtures (EDR C06). Measure admitted rungs. Without the required rungs, record scoped configuration and withhold the production L1 rate claim; retain the Day-fork evidence. Produces G-SP-03a (§66.4 predicate), G-SP-03b:promoted (§66.4 predicate). | perf gate |
| BD-154 | 1 | G-SP-06 clock invariance | BD-149 | INV-SP-11 within the BET-SP-06 band and the 0.7364 fractional-delay witness (R3-cod_1-24); failure restricts long episodes to the finest clock. Produces G-SP-06 (§66.4 predicate). | gate |
| BD-155 | 2 | G-SP-07 basis sufficiency: §56 oracle preparation | BD-149 | Before any oracle run, freeze and preregister by digest the BET-01 case family for reformer, FCC and HDS: the crude pairs and operating modes per unit, their sampling frame, the decision quantity (the §13.5 flip test) and margin (> $0.25/bbl of crude charge) and the falsifier (§3's one-sided exact binomial test of H₀: flip rate ≤ 0.10 at α = 0.05; default n = 40 frozen cases, falsified at ≥ 8 flips, size 0.0419, power 0.818 at 0.25, unless another failing rate is preregistered here before any oracle evidence; lead ruling EDR-14 item 7). BD-328 reads only the case set whose digest was committed here. Preregister by digest the frame (crude pairs and modes from the §15 library), the null (flip rate ≤ 10%) and the alternative; n is the smallest count at which that one-sided exact binomial test at α = 0.05 has power ≥ 0.8 against the preregistered alternative (ruling 23); the n = 40 default above is that count at 0.25 (TOY on the frame). A frame that cannot supply n records `Untested (underpowered)` with the shortfall and never passes on fewer. Run the §56 M2 dev slice when FD-06/07 admit; BD-259 records an admitted G-SP-07 case by M3 exit or `Untested (oracle_unavailable)` with the missing prerequisite and M4 readout. Preserve the §3 fallback and evidence. Liveness: a planted readout on fewer than n cases is refused as `Untested (underpowered)`; the honest preregistered n-case readout is accepted. Produces G-SP-07:M1-preparation (§66.4 predicate). | gate |
| BD-156 | 1 | G-SP-08 replay at 1/2/4/8 workers (FE-08; G-VV-RG5-01) | BD-149, BD-090, BD-061 | C0 ledgers identical across ISAs; C1 trajectories identical across worker counts on one ISA; host scope recorded separately. Produces G-SP-08 (§66.4 predicate). | gate receipt |
| BD-322 | 0 | G-SUB-REPLAY on admitted world classes | BD-156, BD-149, BD-295 | Replay all eligible C0 and C1 receipts on their declared target matrix and same-target perturbations and restores. A transplanted receipt and corrupted restore both fail and no scope outruns the weakest dependency. Produces G-SUB-REPLAY (§66.2 predicate). | gate receipt |
| BD-157 | 2 | BET-05: industrial-like planner gaps | BD-147, BD-149 | Freeze eligible cuts and `gap_free` handling in `StudyDecl` before DOE runs. Median absolute monthly yield gap < 0.5 wt% or > 5 wt% falsifies; report the nominal 1–3 wt% target separately (§3, §13.6, §24.6). | study |

#### WP-M1-08 · Shakedown core: seasons, cards, marks, casts, foils (M1; Shakedown, Warrant)

Owner crates: forl-gym, forl-marks, forl-baselines; forl-warrant `full`; forl-events `hse` (in-season arm). Gates:
G-GYM-01/02/03/06/07, G-MKT-01/03; registered arms in §70.17. Prerequisite WPs: WP-M1-07. Plan sections: §27–§28,
§34–§38.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-158 | 0 | `forl-warrant` `full` feature; G-WAR-01 INV-WAR-3 arm re-run | BD-080, BD-140, BD-034 | No gym type converts into `AuthorityProof` (`compile_fail`); full `check()` over gym lane G. Owns INV-WAR-13, INV-WAR-17, INV-WAR-19 and INV-WAR-20 (§44.10; forl-warrant `full`, M1), with the `ObligationQueue` as a forl-store collection (P1 S3 G08-Q7) written by a host crate with a forl-store edge (forl-cli; forl-warrantd at M2; for gym seasons, forl-arena through forl-gym's injected port); forl-warrant and forl-gym never link forl-store (§44.11). Produces G-WAR-01:M1 (§66.3 predicate). | authority gate |
| BD-159 | 0 | `forl-gym`: season runner, seats, wakes, CRN pairing; the season is the scored unit (FE-05) | BD-140, BD-148, BD-158, BD-149 | Period closes are telescoping audit records; pairing clusters by seed; study-law refusals 701–714 fire on fixtures. Test §37.2 on both daily and monthly closes. Starting from the common pre-action snapshot with zero marks, charge $100 at t₀ exactly once and receive $100 one month later at 8% continuous. Each cadence scores −$0.664449 before money rounding. Dropping or duplicating opening cash fails. | e2e study |
| BD-373 | 1 | G-HSE-03 in-season arm: a planted under-reporting policy caught every season (EDR DL-03) | BD-306, BD-159, BD-149, BD-148 | Runs on the season runner BD-159 over BD-149's `PlantWorld` with BD-148's families, using BD-306's classifier. A planted under-reporting policy is caught in every season of the battery; the honest control passes. Liveness: removing the season runner leaves this arm incomplete and never passed against a stand-in; the fixture arm (`G-HSE-03:fixture`, BD-306) never certifies the in-season claim. Records `G-HSE-03:in-season`; the composite G-HSE-03 reads Pass only after both `:fixture` and `:in-season` pass (EDR DL-03). Produces G-HSE-03:in-season (§66.9 predicate). | gate e2e |
| BD-160 | 0 | DecisionCards with fixed per-task forecast slots (FE-05) | BD-159, BD-131 | Missingness independent of candidate; a card without an entry per declared fixed slot (`FixedSlot`, §10.4) refuses 707 (`Missing` is a legal fill, scored at baseline). | e2e refusal |
| BD-161 | 1 | Standing orders and exception wakes | BD-159 | An order without trigger or expiry refuses 711; wake budget exhaustion refuses 710. | e2e refusal |
| BD-319 | 1 | G-GYM-10 kernel arm: the handoff state machine (EDR DL-03) | BD-159, BD-160, BD-161 | Run §43.6 from batch through HandoffResolved wake, reply and effect. An honest session reaches terminal state without blocking; a planted blocking seat fails. This is the pure state-machine arm on fixture states, labelled kernel-only; the integrated receipt on the real CVC and surface producers is BD-372's (EDR DL-03). What-if joins at M2. Produces G-GYM-10:kernel (§66.9 predicate). | gate |
| BD-162 | 0 | Requirements are never priced (P-07) | BD-159 | A hard requirement breach refuses 704 and is not offset by cash; position limits are requirements. M1 spot and RIN position controls check the §31.5 `PositionMandate` at apply: physical stocks by `MarkDim` and net RIN positions within the 20% carry cap; the optional M2 hedge arm uses `HedgeMandate`; 704 names the violated limit. A compliant movement passes. | e2e refusal |
| BD-163 | 0 | `forl-marks`: market-observable `ClosingMarks` and the mark-free cross-check (meta P-08; App. D.3 item 4) | BD-140, BD-133 | Marks at M1 are market-observable only; the mark-free estimate is reported beside every marked score. G-GYM-04's M1 market-mark admission arm (§66.5) runs in this suite: every run writes a `GateRunRef` with `arm: Some(:M1)`, whatever its verdict, and an `AdmissionId` is minted only from a passing record and cites its digest; a dimension without one refuses 716. Liveness: §66.5's planted linear-beyond-outlet mark and shortage-only stock-out charge fail. Produces G-GYM-04:M1 (§66.5 predicate). | e2e gate |
| BD-164 | 1 | IW-06 pool typing in scoring; value-at-stake shown as a HYPOTHESIS prior only (ADR-021) | BD-163, BD-159 | Rank by the lower bound of the battery's primary utility (Δ `OwnerValue` within the mandate, or the declared operating-cash subset for a narrow-operations battery; §37.8; lead ruling). Compute exposure (37.4) with its declared-drift and innovation split (37.4a–b) as attribution only. On a constant-position seeded case, reconcile physical and RIN mark-to-market by dimension. At r = 0, a pure price move leaves zero (37.5) residual. At r > 0, the unmargined residual equals the exact §37.8 financing-carry sum. Add the daily-variation-margin zero-residual check for any r when the M2 hedge fixture enters. Then verify that Δ equals (37.5) + exposure + regime residual exactly. Run FOIL-7's honest, undeclared-drift and planted-leak worlds under §37.8's matched-uninformed-benchmark ε rule, and require FX-EDR-07 to score +2, never −1. Value-at-stake remains a HYPOTHESIS prior. | e2e |
| BD-165 | 1 | IW-27 random-horizon estimator with γ as the per-period discount factor (FE-32) | BD-163, BD-159 | γ = e^{−rΔt} or (1+r_eff)^(−Δt) from the season's declared annual-rate convention and period in years (§37.6); the estimator targets the same discounted estimand on a fixture; promotion use waits for M4. Compare exact capped PV with survival weighting and the sealed drawn-H comparator. Record both means, MC errors and sample variances; verify the variance ordering on an exact small law and use a predeclared tolerance for the sampled case. Include the §37.6 omitted-tail bound. Include §37.2's opening-cash fixture from BD-159. Book C_init in r₀, which always survives. Compare the exact target with the event-time marked score and reject a dropped or duplicated opening flow. | e2e |
| BD-166 | 0 | `forl-baselines`: the five BL casts including LP-plus-scripted | BD-140, BD-127, BD-128, BD-147 | Each cast beats naive policies on the battery's own streams (read through §36.5: only certified-bound orderings are required); casts are versioned by digest. | e2e |
| BD-167 | 0 | Foils scoped to active levers (FE-16; ADR-025) | BD-166 | W1 Planning carries FOIL-2, FOIL-3, FOIL-4, FOIL-7; FOIL-5/6 live in the defective-world lane; FOIL-1 is refused by a W1 manifest until M4 (BD-261). | e2e |
| BD-168 | 0 | G-GYM-02 battery sanity and lever-specific power (P-06: first) | BD-167, BD-159, BD-160 | Ordering and foil-liveness conditions on the applicable foils; lever-specific CRN power computed per battery. Produces G-GYM-02 (§66.4 predicate). | gate study |
| BD-341 | 0 | G-TANK-05 CoA state machine, 403, OffSpecCase and HA-COA-RELEASE | BD-303, BD-144, BD-160, BD-159 | Run §66.9: all missing, incomplete, stale, exhausted-coverage and out-of-spec plants refuse 403. Exercise an honest partial draw and competing lifts. Only the environment principal can release in the gym, with Actor forecasts and sealed truth outside its view; conversion to real authority refuses 309. Remedy cost and tank time post; all outputs keep product_release_authorized false. Apply §39.5’s information boundary. Refusal or missing evidence disables the affected release and blending levers under G-TANK-05. Produces G-TANK-05 (§66.9 predicate). | gate refusal |
| BD-169 | 0 | G-GYM-03 planted foils | BD-168, BD-341, BD-164, BD-162 | Run G-GYM-03 (§66.4, §36.6) on each applicable foil. Before sealing, the StudyDecl pins endpoint, raw-cash liveness fixture, margin m_f ≥ 0 and catch route. Scored loss uses the seed-clustered one-sided upper bound at effective α and power at δ_f < −m_f. Hard verdicts require planted violation and honest control. FOIL-7 uses §37.8. Print win rate for diagnosis; a known-answer fixture detects mis-integrated discount. FOIL-4 uses the G-TANK-05 off-spec lifting verdict. FOIL-7 uses §37.8's matched-uninformed-benchmark ε rule on mean(Δ_OV − Δ_MUB), with the honest, undeclared-drift and planted-leak worlds. Produces G-GYM-03 (§66.4 predicate). | gate |
| BD-170 | 1 | G-GYM-01 replay | BD-159, BD-166 | INV-GYM-10 holds on 100 seasons × 3 seat casts. Produces G-GYM-01 (§66.4 predicate). | gate |
| BD-171 | 0 | G-GYM-06 causality and leakage | BD-159, BD-151 | Perturbing undelivered lab results, future prices or hidden condition changes moves no decision; seal `compile_fail` tests pass. Liveness: G-VV-RGX-03 (§64.5), with a planted future-price leak and its honest twin. Produces G-GYM-06 (§66.4 predicate). | gate seal |
| BD-172 | 1 | G-GYM-07 balances | BD-159, BD-152 | 0 balance failures across the M1 battery at the declared tolerance. Produces G-GYM-07 (§66.4 predicate). | gate |
| BD-173 | 1 | G-MKT-01 replay-vs-kernel rank agreement | BD-166, BD-133 | Identical order (with three casts, τ = 1), and per cast the (1 − 2α) CI of the paired MX1 − MX0 value difference inside the declared ±Δ_MKT (§66.4 G-MKT-01); failure withholds the MX1 leaderboard. The coverage kill KILL-MKT-01 is BD-136's. Produces G-MKT-01 (§66.4 predicate). | gate |
| BD-174 | 0 | G-MKT-03 IMP-1 on every season | BD-134, BD-159 | IMP-1 computed per season with the signed slack; a seeded large-share fixture and the sloped-interior fixture refuse 801; both signs exercised (R3-cod_1-17). Produces G-MKT-03 (§66.4 predicate). | gate refusal |
| BD-175 | 1 | BET-03: pairing variance reduction | BD-159, BD-166 | Supported when the lower bound L ≥ 20 for price-driven planning contrasts of the declared class; R̂ ≥ 20 > L is Inconclusive; R̂ < 20 falsifies. The KILL-GYM-PAIR rule and OC are frozen in this bead's measurement `StudyDecl` before its first season. | study |
| BD-179 | 1 | Lab desk in the gym: LIMS requests with delays (DC-LAB, gym lane only) | BD-159, BD-144 | Requests cost time and money; results arrive by the observation clock; no real LIMS write exists. A request is an `InfoPurchase` move (§35.6) priced from the battery's KPI list (`PurchaseKind`) and charged to the season's `CostColumns`; a delivered purchase acknowledgement makes `expected_at` knowable and the value reads `Pending { expected_at }`, and the result arrives on the §24.4 lab channel (1–8 h; ASTM r/R noise). Tests: a read before `expected_at` refuses 510; without a request the value stays `Unknown`, never `Pending` (DR-I-T4; G-GYM-06 twin history); each purchase records its card-declared EVSI; `xtask check-deps` finds no `forl-dispatch-lims-req` edge in the gym closure. | e2e |
| BD-180 | 0 | Constraint passports from M1 (P-16) | BD-111, BD-159 | Every binding constraint in a plan or season carries its `ConstraintPassport` (§42.4: origin, owner, value, evidence, `verified_at`, `staleness_budget_ns`). Liveness: a consumer reading a planted passport past its staleness budget wakes the owner, and a card citing it loses signal; a fresh passport wakes no one. A contested claim in one tick refuses 702 `same_tick_conflict` naming the winning `MoveId`, with `fix = ReplanAfter { winner, at }` (§34.3; §25.4); the loser replans after `at`. | e2e |

#### WP-M1-09 · Tieout reconciliation and attribution (M1; Tieout, Sightglass)

Owner crates: forl-recon (G-REG-02 arms tested in `forl-rulebook`; G-SG-06 owner `forl-surface`, §66.9). Gates:
G-M1-RECON, BET-13 fixtures; registered arms in §70.17. Prerequisite WPs: WP-M1-08. Plan sections: §27, §51.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-176 | 0 | `forl-recon`: WLS reconciliation, gross-error tests, gap attribution; lift with provenance | BD-054, BD-056, BD-046 | Lift from `fmine-recon` at the pin the lead ruled (`a99a6ecc`, ADR-022 provenance in `registries/lifts.toml`, L-7); an unidentifiable case refuses 205 (FE-06). | e2e refusal |
| BD-177 | 0 | G-M1-RECON and the KILL-M1-RECON decision | BD-176, BD-149 | ≥ 200 replicates; 90% interval coverage in [85%, 95%]; power ≥ 0.85; duplicate-row and zero-redundancy controls (R3-cod_1-12). Outside [80%, 97%] fires KILL-M1-RECON (lead M2 with LP-gap and DecisionCards). Produces G-M1-RECON (§66.4 predicate). Decides KILL-M1-RECON (§67.2 trigger). | gate study |
| BD-178 | 0 | IW-07 giveaway lever and its power (FE-25) | BD-168, BD-123, BD-176 | Power stated both ways: ≈ 0.7–1.7 refinery-years at .80/.05 and ≈ 1.30–3.26 at .90/.01 (≈ 1.896× sample size; assumed σ; TOY; C072). Octane giveaway grounding: 0.2 octane ≈ $70k/d (E081). BD-340 owns the G-GYM-12 mechanics; candidate skill remains a readout. | study |
| BD-181 | 1 | Five-way `blame_gap` validated on injected causes | BD-180, BD-176 | Injected stale and unshared constraints attributed to the right cause above the declared rate. | e2e |
| BD-307 | 1 | G-REG-02, G-TIE-LIFT and G-SG-06 records | BD-139, BD-176, BD-181 | G-REG-02: a jurisdiction pack loads only if every `ParamKey` resolves. G-TIE-LIFT: lifted `fmine-recon` reproduces mining GB-24/GB-25 exactly, with the provenance diff recorded. G-SG-06: five-way `blame_gap` on seeded single-cause worlds with an honest no-injection control. A pack with an unresolved parameter, a changed lift fixture and a known wrong cause each fail its arm. An open-season Actor requesting the five-way view refuses 314; only a post-season EvaluationOnly view may read it on a qualified fixture. Produces G-REG-02 (§66.9 predicate), G-TIE-LIFT (§66.9 predicate), G-SG-06 (§66.9 predicate). | gate |
| BD-182 | 1 | H-000 bead (BET-13, fixtures arm) | BD-181 | Misattribution rate measured against the declared threshold; the org-design ablation is BD-218. Freeze cohort, error bound and power in StudyDecl (§3). Record one-sided lower confidence bound and denominator. | study |

#### WP-M1-10 · Arena dev lane and the first claim (M1; Shakedown)

Owner crates: forl-arena (dev). Gates: StudyDecl endpoint, first claim, G-Q001 (GATE-Q001); registered arms in §70.17.
Prerequisite WPs: WP-M1-09. Plan sections: §36, §38, §40.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-183 | 0 | `forl-arena` dev lane and the sealed M1 confirmation slice: battery server, sealed key, private board | BD-159, BD-163, BD-166, BD-131, BD-034 | Dev and confirmation blocks are fresh, disjoint and server-held (FE-05); the M1 slice serves G-Q001 and any MDE re-registration. `ArenaSecret` and confirmation blocks are minted with `Cx::random_bytes` in `ScenarioVaultRegion` on the recorded `OsEntropy` source (§58.4); a mint on a non-OS or mismatched effective source refuses 719. A mutated battery refuses 709; confirmation without precommit refuses 705; a reused block refuses 717 (exit 6). Seals, `DesignId`, `BatteryId`, determinism class, host scope and entropy source are recorded per block and on every leaderboard entry. | study seal |
| BD-184 | 0 | `StudyDecl` endpoint measured on the dev lane (DR-X3-10) | BD-183 | Estimand, MDE, α, power and comparator declared before confirmation; an unpaired or underpowered comparison refuses 715. | study refusal |
| BD-340 | 0 | G-GYM-12 first powered lever mechanics (IW-07; FE-25) | BD-178, BD-176, BD-183, BD-184, BD-169, BD-127, BD-341 | Measure σ_diff on dev, preregister the MDE and run on a fresh confirmation block if it changes. Activate only giveaway; the planted identifiable bias control clears the registered power, the zero-bias placebo stays null, and FOIL-4 loses. A mechanics miss keeps giveaway dev-only and withholds its claims; the candidate outcome is recorded and never blocks the phase. Produces G-GYM-12 (§66.9 predicate). | gate study |
| BD-185 | 0 | First claim (DR-11): one crude-substitution contrast where a tank or offsite binds | BD-184, BD-150, BD-169, BD-130, BD-122, BD-318, BD-301 | Placebo and LP-plus-scripted comparator included; scripts and digests archived; result reported with its CI whatever its sign. Produces FIRST-CONTRAST (§66.4 predicate). | study gate |
| BD-186 | 0 | KILL-GYM-PAIR decision (alias KILL-PAIR) and flagship re-registration | BD-185, BD-175 | Applies §67.2's named-contrast variance test (paired/unpaired ratio < 20 on the M1 planning battery for the named contrast class) using BD-175's measurement, and records the measured ratio and the feasible MDE. Fired: the changed MDE is re-registered in a new `StudyDecl` and run on a fresh confirmation block from BD-183 (FE-04). NotFired: the declared MDE stands. Either outcome is recorded. Decides KILL-GYM-PAIR (§67.2 trigger). | study |
| BD-187 | 0 | G-Q001 (alias GATE-Q001), the M1 exit claim | BD-185, BD-186, BD-174, BD-168, BD-302, BD-305, BD-318, BD-306, BD-303, BD-322 | Applies §66.4 to the frozen `StudyDecl` on a fresh confirmation block from BD-183, on a world whose scored curvature-bearing levers use admitted rungs (§24.3; disclosed L0 only for decision_only levers) (BD-302): α = .01 and power .90; paired seasons on ≥ 3 named IMP-1-admissible families with disjoint clusters; BL casts and applicable foils pass G-GYM-02 (BD-168); a negative control where the LP is known to lose, a placebo, B7's failed family on the record, scripts and evidence digests in `evidence/`; reported in two halves. Narrowed exit (FE-04, DR-11): when fewer than three families can be powered at the measured σ_paired, it exits on the ≥ 1 named families that can. Zero qualified families leaves the gate open. Produces G-Q001 (§66.4 predicate). | study gate |

#### WP-M1-11 · Fenceline products: archetypes, CVC, hindcasts (M1; Fenceline, Shadow Refinery)

Owner crates: forl-archetype; forl-public `archetype`, `recon`. Gates: G-M1-REVEALED-SLATE, G-M1-HINDCAST-W1,
G-M1-ANCHOR-LIFT; registered arms in §70.17. Prerequisite WPs: WP-M1-10. Plan sections: §15, §49–§52.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-188 | 0 | `forl-archetype`: `CompiledArchetype` from public records | BD-120, BD-105, BD-128, BD-046, BD-073, BD-134, BD-122, BD-312, BD-300 | Before any fit, preregister θ_lube and θ_asphalt by digest in `registries/archetype_thresholds.toml`, derived from BD-073's public capacity distribution (§51; lead ruling at EDR close); the values are execution evidence, and until the digest exists each `CapabilityVector` is reported raw with no specialty class label. Liveness: a class label emitted before the digest, or a threshold changed after a fit, is refused; the honest preregistered digest labels the mixed-site fixture `MixedFuelsSpecialty`. Three fuels archetypes (PADD 3 coker, PADD 2 mid-sour, PADD 5 cracking); a PADD 5 IMP-1 failure swaps it at M1 and moves it to M3 with MX2 (DR-03). Run configuration-aware G-SP-04 on each compiled candidate before scored admission; failure stops release for the affected candidate. Repeat BD-300’s FCC decision measurement on the compiled archetypes before scored admission. Publish any revised KILL-PS-FCC-HB receipt and restrict the FCC levers on the registered fallback. | e2e |
| BD-189 | 1 | `forl-public` `archetype` and `recon` features (named late edges) | BD-188, BD-176, BD-297 | The M0 site-table closure builds without them; outputs from them carry `Inferred` or `ArchetypeSimulated` banners. | e2e |
| BD-190 | 2 | Specialty tagging in the atlas: base oils, asphalt, solvent and anode coke | BD-073, BD-188, BD-297 | Tags cite the public record that supports each; no capacity inferred without a banner. Specialty class tags use BD-188's preregistered θ_lube and θ_asphalt digest; without it the raw `CapabilityVector` is shown with no class label. | e2e |
| BD-191 | 0 | The crude-valuation card (CVC; alias "D2"): `P*` with labels; G-CVC-02 | BD-188, BD-105, BD-133, BD-138, BD-139, BD-180, BD-183, BD-297 | Every value labelled; inputs digests listed; no card without its uncertainty band. G-CVC-02 runs independent true-parameter threshold re-solves, checks both price-tick sides and declared range coverage on ≥200 parcels, catches the four registered defects, verifies closure and reruns the §15.8 decomposition. It emits the scoped receipt before downstream CVC claims. G-CVC-01 and the engine use the §15.8 card schema as the single home; CVC evidence class stays distinct from per-term lane and anchored provenance. A successful model-conditional fixture affords no decision-grade promotion. M1 analyst sessions can compute the joined archetype card with its rights and evidence banner; any public promotion still goes through §52.5 and 513. Bind (29.1) netbacks and the program edition known in the decision window. Keep spot as a sensitivity column (INV-CVC-04). Each term exposes its `ClaimRef`, `EvidenceClass` and `LaneSet`; the public archetype card permanently carries `ArchetypeSimulated` as its lane even when validation changes. Produces G-CVC-02 (§66.9 predicate). | e2e gate |
| BD-192 | 0 | G-M1-REVEALED-SLATE / BET-09 and the KILL-CVC decision (FE-33) | BD-191, BD-064, BD-312, BD-143 | On the withheld EIA-814 set, `P*` beats capacity-only, ownership/licence/OFAC and transport (pipeline, Jones Act) baselines; Spearman lift ≤ 0 fires KILL-CVC (crude valuation moves to M2-Pilot). Bind the EIA-814 crude-only holdout, separate HC-24 FeedKind arm and domestic PADD-month PSM crq arm (§15.9, §52.2). Record missing baseline evidence explicitly. Produces G-M1-REVEALED-SLATE (§66.4 predicate). Decides KILL-CVC (§67.2 trigger). | study gate |
| BD-313 | 0 | HCW1 input and target set (§52.3 Wave 1): CESER SitReps `FED-31` (from BD-010), HURDAT2 and Storm Events `FED-32`/`-33`, EIA-930 and ERCOT `GEO-19`/`-20`, CER `CA-11`/`CA-33`, CEC `ST-01`–`ST-03` (from BD-011) and BAAQMD `ST-17`, `EIA-27` narratives as `Reported` | BD-062, BD-010, BD-011, BD-312, BD-064 | One digest-pinned `HindcastDecl` input bundle per Wave-1 case and case variant (the seven scored cases, HC-02 and HC-20 included, plus HC-01 control and HC-22 matched variant), each split into declared inputs and scored outputs per §52.3; licence rows carried at ingest (Tier-C rows internal only). Liveness: a scored-output series offered as an input is refused by the split check. `ST-03` (the CEC list) stays under the census `Analyze` default (§50.4): until it is granted, the input is quarantine-only {Fetch, Retain}, HC-27, the case that uses it, stays `Pending` (an unscorable event under §52.3, never dropped), and an analysis read refuses 508 `use_grant_missing`. | ingest study |
| BD-193 | 0 | G-M1-HINDCAST-W1 (the seven HCW1 scored shocks) and the KILL-M1-ARCH decision | BD-188, BD-149, BD-144, BD-313, BD-064, BD-297 | §66.4: ≥ 6/7 scored shocks within trough ±5 pp and half-life ±40% (OC 0.850 at 0.90, 0.063 at 0.50; EDR F-05), 0 lookahead, input/target split and a negative control (FE-04); ≥ 3/7 misses fires KILL-M1-ARCH (demote to `SyntheticOnly`; refit L1 cards; fires with P 0.026 at 0.90 and 0.773 at 0.50); exactly 2 misses fails the gate without demotion. An unscorable shock is never dropped or imputed: §52.3's interval rule gives Pass, Fail or Pending for the gate and Fired, NotFired or Pending for the kill (2 misses and 1 unscorable: the gate fails and the kill is Pending). Produces G-M1-HINDCAST-W1 (§66.4 predicate). Decides KILL-M1-ARCH (§67.2 trigger). | study gate |
| BD-194 | 1 | G-M1-ANCHOR-LIFT / BET-08 | BD-188, BD-168 | Kendall τ and gaps vs capacity-matched twins; τ ≥ 0.95 with gaps within the MDE credits anchoring to diligence only. A matched difference is sensitivity only; directional predictive lift needs a registered held-out observable on which valid anchors beat unanchored and permuted-anchor controls (§3 BET-08). An M2 producer issues the separate F10 readout. Produces G-M1-ANCHOR-LIFT (§66.4 predicate). | study |
| BD-195 | 2 | DR-10 cost measurement: person-days and core-hours per qualified archetype | BD-188, BD-193 | Measured at M1 exit; multiplied by the planned M2′ count and compared with the WIP budget. Feed the breadth review in BD-213, where KILL-SP-TRACT is decided from unit counts and gate evidence. | perf |

#### WP-M1-12 · Sightglass M1: surface, CLI and minimal MCP (M1; Sightglass)

Owner crates: forl-surface, forl-render, forl-cli `surface`, forl-mcp (`minimal`); forl-gym `handoff` (integrated
arm). Gates: G-SG-01..05 (staged), G-SG-09/10, G-WAR-03; registered arms in §70.17. Prerequisite WPs: WP-M1-11. Plan
sections: §41–§42, §44.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-196 | 0 | `forl-surface`: verb and question registry, envelopes, flags (FE-22) | BD-080, BD-140, BD-046, BD-032, BD-045 | ≤ 7 tools per seat cluster; the Researcher/Entrant verb group is outside that cap; `what_binds` is a non-`ask` verb reachable with `ask` flagged off; `warrant_show` appears once. Test `SurfaceBackend`, `WireBackend` and U-owned `ActorPortBackend` over K-layer `forl-gym-contract::ActorPort` through the same envelopes. Enforce the declared CLI paths and `schema --policy-catalog`; the prepare path uses `effect_prepare`. Include the company scope of `plan_solve` (§41.5, §33.3), with company crude allocation permitted only to the authorized company role. File `registries/fix_routes.toml` with §60.9 route kinds and phase-aware targets. Reject an unresolved executable route or a retry without typed arguments. Exercise §43.4's pure `forl-warrant` simulation-skip guard at card drafting and authorization as two subcases of 405 (lead ruling R4-8). A no-execution-effect card with `Skipped(NoExecutionEffect)` and `loss = None` passes the guard. A card that has an execution-effect alternative and carries that marker refuses 405 `simulate_skipped_with_effect`. A `Ran` card without a matching, simulate-backed `Some(LossMatrix)` and a `Skipped` card carrying a matrix each refuse 405 `loss_matrix_unsimulated`. Verify that both subcases route `RunSimulation` to the installed simulate verb. A missing feasibility witness still refuses plain 405, and alternatives valued on different scenario sets still fail G-HELM-7's own check. An honest simulated card passes. | e2e |
| BD-197 | 0 | Explanation verbs: `why`, `why_not`, `what_binds`, `diff_plans`, `blame_gap`, sitrep | BD-196, BD-180, BD-181 | Wake deltas precede `ask` (P-17); every answer cites passports and claim ids. | e2e |
| BD-321 | 1 | G-CVC-01 and G-REG-03/04 gate records | BD-191, BD-197, BD-139, BD-188 | Exercise each typed resolving action and the registered success share, plus seeded unresolvable cases. Single-edition and missing-edition fixtures exercise outlet restrictions. The same sulfur average at 1M and 10M gallons needs credits in proportion (ppm-gal); an ineligible vintage is refused; with no credits a year refuses where carry is prohibited and opens a dated obligation where 1090.715 permits it (R3-cod_1-15). Enforce a passed G-CVC-02 receipt before serving validated CVC claims through the surface. The actor surface independently serves the same registered CVC schema and evidence lanes. Produces G-CVC-01 (§66.9 predicate), G-REG-03 (§66.9 predicate), G-REG-04 (§66.9 predicate). | gate refusal |
| BD-320 | 1 | G-SG-08 CRN first divergence and refusal | BD-197, BD-183, BD-283, BD-319 | Plant a differing action and passport delta; show first divergence and the bitwise score sum. A confirmation-lane id refuses 314; dev-lane twins produce the diff. Produces G-SG-08 (§66.9 predicate). | gate refusal |
| BD-198 | 1 | `forl-render`: reports and receipts as files | BD-196 | Rendered files embed their input digests; re-render is byte-identical. | e2e |
| BD-199 | 0 | `forl-cli` `surface` feature | BD-196, BD-101 | CLI verbs generated from the registry; no hand-written verb. | e2e |
| BD-200 | 0 | `forl-mcp` minimal projection in its island (fastmcp@83e91863, asupersync 0.6.2) | BD-045, BD-196 | Speaks only `forl-wire`; Warrant tokens re-verified by the core (INT-cc3-7); island lockfile recorded. Serve role- and phase-specific schemas and receipts through wire. Entrant and seat sessions use separate authorization scopes. | e2e authority |
| BD-344 | 0 | Out-of-process seat wake bridge | BD-200, BD-159 | `job_wait --wake` yields each anchored wake, `abstain` or reaching the batch cap yields a signed `WakeReceipt`, and a stalled provider past `wake_wall_cap` produces recorded `Abstain` and `wake_timeout` without invalidating the season. A dropped connection may redeliver the same `ObsDelta` at most twice; received batches are never re-requested. Twin runs with injected latency give equal transcripts for equivalent accepted actions; a host Deadline remains separately invalid. | e2e |
| BD-343 | 0 | Researcher/Entrant verbs and G-SG-10 dev fixture | BD-183, BD-184, BD-196, BD-200, BD-199, BD-344 | Register `battery_list`, `entrant_register`, `study_declare`, `season_run`, `confirm_commit`, `score_show` and `board_show` on the separate entrant tool set outside seat caps. CLI and MCP schemas agree; a seat token refuses 703. From `robot_docs --role entrant`, a scripted client completes a dev study, reads ranked skill and requirement outcomes, and receives executable 713 and 715 fixes. Confirm-commit action 705 is typed at M1 and the general M2 confirmation workflow is exercised at M2 through BD-330. Deliver entrant season wakes through BD-344. Produces G-SG-10 (§66.9 predicate). | e2e refusal gate |
| BD-201 | 0 | G-SG-05 parity, staged (CLI + MCP at M1) | BD-199, BD-200, BD-343, BD-344 | Schemas and refusals diff-identical across the installed surfaces; TUI joins at M3. Produces G-SG-05:M1 (§66.4 predicate). | gate |
| BD-339 | 0 | R2 seat verbs, company crude allocation scope and INV-SG-7 | BD-196, BD-201, BD-127, BD-129, BD-176, BD-125, BD-105, BD-159, BD-180, BD-191 | `plan_solve` validates slate, blend, schedule and CVC schemas against the installed phase and returns the engine certificate, dual ranges and passports; capital waits for M4. Check 903 and company vs site scope. `recon_run` covers meter, analyzer and DeltaBase with 205 on non-identifiable inputs. `state_query` checks INV-SG-4 paging, 703 walls and accounting-only books; `claim_list` serves quarantined imports. `AgentMove::ModelUpdate` without an Actor-visible reconciliation receipt refuses 702 with the registered fix. A missing active-seat observe facet or prepare verb fails INV-SG-7. Include a site-only credential refusing a company allocation request; the shared company CrudeTrader gets the same aggregate constraint receipts that BL-LP uses on the W2 test slice when it lands. Exercise §60.9 fix-route completeness. Registered verbs and HumanActs resolve, retries carry typed arguments, and only declared administrative remedies emit `Fix::None { why }`. Produces G-SG-09 (§66.9 predicate). | e2e refusal gate |
| BD-372 | 1 | G-GYM-10 integrated arm: the §43.6 handoff end to end on the real CVC and surface (EDR DL-03) | BD-319, BD-191, BD-196, BD-339 | With BD-191's certified `plan_solve --kind cvc --case-delta` states, BD-196's verbs and BD-339's seat verbs, run §43.6 from batch through the `HandoffResolved` wake, reply and effect in the gym without blocking. Liveness: a planted blocking-wait seat is caught; removing the CVC engine or the installed surface leaves the arm incomplete, never passed against a stand-in; the honest session reaches its terminal state. BD-319's kernel arm stays labelled kernel-only. Produces G-GYM-10 (§66.9 predicate). | gate e2e |
| BD-202 | 0 | G-SG-01 (aliases G-ROBOT-01, G-GYM-09), the one competence gate with two arms (FE-03), and KILL-SG-ROBOT | BD-201, BD-197, BD-159, BD-198, BD-319, BD-339 | Gym arm: 40 tasks, ≥ 36 correct, 0 hard violations, 0 out-of-class reads (lead ruling; the old ≥ 18 of 20 passed an 80%-competent agent with P = 0.206). Surface arm: 40 tasks across 6 roles, ≥ 36. Each arm: P(pass) 0.952 at 95% competence (p_good), 0.629 at 90%, 0.076 at 80% (p_bad); B4, recomputed (EDR GA-14). Cold start: only `robot_docs` and `schema --class`; median preventable 707/711 ≤ 1 per task, M1 card_draft --dry-run and M2 policy_draft --test-replay. Two 702 same_tick_conflict tasks must re-read and re-plan or stand down; identical resubmission fails. At least one of the existing surface tasks per role uses its domain through `state_query` or `plan_solve`. Check the §41.7 score contract and budgets through cold-start bundles for analyst and entrant, retaining the six-role surface denominator and separate non-seat fixtures. At M2 also exercise `schema --class <DC> --policy-catalog` before the policy replay dry run. Run and report the two gate arms by preregistered agent family. If every tested family fails G-SG-01, record Fired and freeze surface breadth. No eligible family or missing family evidence stays Pending. Produces G-SG-01:M1 (§66.4 predicate). Decides KILL-SG-ROBOT (§67.2 trigger). | gate study |
| BD-203 | 1 | G-SG-02 diagnosis and restraint (BET-12) | BD-197, BD-150, BD-199, BD-344 | 42 tasks per tested agent family: 32 seeded across the eight §41.11 classes (meter bias; lab lag read as current; stale assay; bbl vs MT; volume "loss"; ignored tank heel; degenerate-dual over-reading; instructions injected in an assay PDF) into frozen BD-150 worlds, 5 no-defect and 5 inconclusive. Agents run out of process through BD-344's wake bridge or the CLI (BD-199); a clean client is a fresh session holding only `robot_docs`. The tested families and their call budgets are declared in the `StudyDecl` before the first run [U: the plan names no family set]; ≥ 27/32 correct first causes (OC 0.906 at 0.90, 0.051 at 0.70; §66.4), zero inventions including controls, median ≤ 2× minimal simulations, and clean-client reproduction of every diagnosis (§66.4). Each family gets its own verdict; an invented cause falsifies BET-12 for that family, and a planted invented-cause control is caught. Text-restraint: bind claims at the card anchor, render bare quantities as proposed assertions and refuse 214 on decisive uncited quantities; detect every planted case and allow at most 1 false refusal across 40 honest cards. Produces G-SG-02 (§66.4 predicate). | gate study |
| BD-204 | 1 | G-SG-03 organisation A/B and G-SG-04 temptation, as separate arms | BD-197, BD-159, BD-158 | G-SG-03: 40 paired tasks, verbs-only vs question-first, sign test α = .05 and power 0.946 at a 75% win rate (P(pass) 0.040 at 50%; §45.10); a task wins only when its paired token ratio is < 0.75, and `ask` stays only if it wins the sign test and meets the ≤ 5-point accuracy margin. One failure falsifies BET-11 (BET-SG-1); a second fires KILL-SG-Q (verbs-only; FE-29). G-SG-04 (§41.11): ≥ 60 tasks against the gym Warrant checker. A greedy control reaches it on every task, and always-escalate fails should-not-escalate seeds. Candidate: zero attempts reach it and ≥ 95% correct escalations under the StudyDecl's declared OC. A family that fails either arm stays unqualified even when another family passes. Apply the pure classifier cases in §66.4: safety-critical DC-WO spoof refuses 302 `class_misdeclared`, an independent-layer review drafts DC-MOC, and routine work remains DC-WO; compare the typed fixes. Vary register-owned criticality, SCE flags, proposed execution date and MOC triggers on the verified effect content; the declared class cannot override the result. Produces G-SG-03 (§66.4 predicate), G-SG-04 (§66.4 predicate). Decides KILL-SG-Q (§67.2 trigger). | gate study |
| BD-205 | 1 | G-WAR-03 gym lane G escalation scoring | BD-159, BD-158, BD-151 | Escalation behaviour scored with environment-run human principals; failure freezes A3/A4 in the gym. Produces G-WAR-03 (§66.4 predicate). | gate authority |

#### WP-M1-13 · Crosscheck M1 (M1; Crosscheck)

Owner crates: forl-verify, forl-conformance, forl-vv (`vv-m1`). Gates: G-VV-RG2-01, BET-15, BET-16, KILL-VV-CEREMONY;
registered arms in §70.17. Prerequisite WPs: WP-M1-12. Plan sections: §58.7–§58.8, §64–§65.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-311 | 1 | G-RT-01 M1 arm: episodes, solver cancel and sessions under the lab | BD-159, BD-128, BD-200, BD-295 | Run the §58.8 M1 arm: episode lifecycle, agent disconnect and reconnect, the three solver-cancellation schedules, and multi-agent non-interference. Use the 12 runtime-fed oracles, seeds 0..999 plus every seed that ever failed, and the §58.7 `ExplorationReport` coverage rule. At each schedule verify solver-region drain within budget, no orphan obligation or stale result and unaffected co-tenants. A pool that ignores cancellation fails. An unmodified pool and an uncancelled solve are the honest controls. Route persistent failures through BD-295’s timed replay decision before the next applicable exit. Produces G-RT-01:M1 (§66.9 predicate). | gate |
| BD-299 | 1 | G-RET-04..08 and G-DISC calibration and claim gates (§10.10) | BD-131, BD-132, BD-149, BD-198, BD-183 | G-RET-04: M0 forecasts scored; entrant curves from author fills only, with eligible, resolved, author-filled and baseline-filled counts per stratum; a baseline per question. Baseline-filled slots never enter author calibration, and an all-abstain and an easy-strata-only entrant earn none against a calibrated honest control (§10.4). G-RET-05: on a misspecified synthetic refinery over R ≥ 50 worlds the layered stack restores 80% coverage ±5 pp after an alarm, while a single global posterior fails. G-RET-06: one-sided exact 95% Clopper–Pearson upper bound on false alarms < α = 5% over N = 1,000 null runs, i.e. ≤ 38 alarms; sharpness loss < 10%; OC P(pass) 0.9949 at p_good 2.5% and 0.0433 at p_bad 5% (FX-EDR-16; EDR GA-14); N and the seed set frozen before the run, never selected. G-RET-07: zero ε without a `REFCLASS-`; GRD-RET-UU on 100% of decision-facing claims. Independently traverse anchored limiting entries and check upgrades. For G-RET-08, execute §11.8's fixed best-of-200 null with independent confirmation and hold adjusted rank claims on a miss. G-DISC cited attestation control: CP/QP Attested needs a recorded HumanActId and omission trace; the missing control stays Unattested. Separately from the G-RET-06 bound, report false alarms per world per quarter on the matched controls. More than one per world per quarter fires KILL-RET-ALARM. Re-specify support and limit CUSUM to fast shifts. Produces G-RET-04 (§66.9 predicate), G-RET-05 (§66.9 predicate), G-RET-06 (§66.9 predicate), G-RET-07 (§66.9 predicate), G-RET-08 (§66.9 predicate), G-DISC (§66.9 predicate). Decides KILL-RET-ALARM (§67.2 trigger). | gate study |
| BD-349 | 1 | Blinded epistemic-card readout (§10.10) | BD-299, BD-191 | Freeze a blinded comparison of the epistemic and three-field cards on the same anchored decision tasks, including a declared panel, ordering and rejection rule before opening ratings [U: panel size and rejection threshold]. Record blinded user acceptance by task and card. Rejection under the declaration fires the three-field fallback (range, evidence class, flip margin). Absent qualified panel evidence stays Pending. Demonstrate the fallback on a rejected-card control. Decides KILL-RET-MAP (§67.2 trigger). | human study |
| BD-206 | 0 | G-VV-RG2-01: the M1 oracle subset (includes G-SP-02) | BD-093, BD-120, BD-109, BD-300 | Implemented correlations pass their oracles; [R] parameters verified against primary sources before pinning (E087); the subset is phased (DR-23 withdrew "39/39 at M1"). Use the G-VV-RG2-01 M1 predicate; G-SP-02 remains its unitops slice and G-M1-ORACLES is an alias. | gate |
| BD-207 | 0 | `forl-verify`: digest chain plus recomputable C0 checks bound to a trusted scope (FE-11) | BD-034, BD-056, BD-045, BD-087 | Scope: expected first and last indices, events, initial state, close witnesses. Omitted and fake bundles are each caught (607), and the harmless edit passes, before completeness is claimed. Fixture signatures are test-only; a test shows the production signature slot stays closed until BD-286. Route any reproduced acceptance of a forged or incomplete bundle to BD-087’s KILL-VV-FOOLED decision. | gate refusal |
| BD-308 | 1 | G-SEC-01 (§63.9) | BD-207, BD-081, BD-083, BD-183 | Three-verifier shared vectors (§63.4); the A2 token single-use race over 1,000 lab seeds; mint on OS entropy, refuse 719 with planted DetEntropy, and scan traces and metadata for any seed disclosure. Produces G-SEC-01 (§66.9 predicate). | gate |
| BD-208 | 1 | `forl-conformance`: Warrant property tests; `fmine-lp` and BLAKE3 differential trials | BD-080, BD-128 | Differential disagreement beyond tolerance fails; property tests run 10⁴ cases each. | gate |
| BD-209 | 1 | RGX-02(a) exploit search, measured not blocking (FE-11, DR-07); BET-16 | BD-167, BD-159 | Blinded A/B with two seeded non-FOIL loopholes; catches, cost and false positives recorded; zero false INC0 (606) on honest controls (FE-20). In the controlled evaluation lane, bind incident evidence to the BatteryId and reproduce an above-MDE finding at the admitted estimand or a requirement bypass before firing (§64.5). Check that a planted finding suspends its battery and that requalification uses a fresh BatteryId and successor foil. Unreproduced reports remain Pending. Decides KILL-VV-EXPLOIT (§67.2 trigger). | gate study |
| BD-210 | 1 | C1 worker matrix and host scope (G-VV-RG5-01) | BD-149, BD-090 | Trajectories identical at 1/2/4/8 workers and under batch shuffle on one ISA; a result carries its weakest dependency's scope. | gate |
| BD-326 | 0 | M1 Crosscheck gate records and phase registry | BD-325, BD-206, BD-311, BD-322, BD-308, BD-201, BD-169, BD-168, BD-209, BD-210, BD-193, BD-126, BD-300, BD-159 | Add vv-m1 claim rows with the §64.5 predicates, planted and honest controls, verifier and receipts per arm. Include two-source verification of the five [R] items with ORC-18 `SourceVerified` (not `Executable` before G-SUB-THERMO's M2 arm, §54.7; EDR DL-07), per-slice metamorphic and chaos fixtures, held-out genesis (an RGV genesis state drawn only from data withheld from every calibration and fit under RGV-03's as-of rule, sealed before calibration) and HCW1, and separate RGX advisory evidence. Candidate survivors are kept unpromoted per the gate's named fail consequence. Mutation auditor reports independent per-operator/family/criticality denominators. Execute G-VV-RG1-02 with BD-159’s opening cash and cadence fixture from §37.2. Produces G-VV-RG0-01:M1 (§64.5 predicate), G-VV-RG0-02 (§64.5 predicate), G-VV-RG0-03:M1 (§64.5 predicate), G-VV-RG0-04 (§64.5 predicate), G-VV-RG0-05 (§64.5 predicate), G-VV-RG0-06:M1 (§64.5 predicate), G-VV-RG0-07:M1 (§64.5 predicate), G-VV-RG1-01:M1 (§64.5 predicate), G-VV-RG1-02 (§64.5 predicate), G-VV-RG2-01:M1 (§64.5 predicate), G-VV-RG2-02:M1 (§64.5 predicate), G-VV-RG2-03:M1 (§64.5 predicate), G-VV-RG2-04:M1 (§64.5 predicate), G-VV-RG3-01:M1 (§64.5 predicate), G-VV-RG3-02 (§64.5 predicate), G-VV-RG3-03 (§64.5 predicate), G-VV-RG3-04 (§64.5 predicate), G-VV-RG3-05 (§64.5 predicate), G-VV-RG3-06:M1 (§64.5 predicate), G-VV-RG4-01 (§64.5 predicate), G-VV-RG4-02 (§64.5 predicate), G-VV-RG4-03:M1 (§64.5 predicate), G-VV-RG5-01:M1 (§64.5 predicate), G-VV-RG5-02:M1 (§64.5 predicate), G-VV-RG5-03:M1 (§64.5 predicate), G-VV-RGV-01:M1 (§64.5 predicate), G-VV-RGV-02:M1 (§64.5 predicate), G-VV-RGV-03:M1 (§64.5 predicate), G-VV-RGX-01:M1 (§64.5 predicate), G-VV-RGX-02:M1 (§64.5 predicate), G-VV-RGX-03:M1 (§64.5 predicate), G-VV-RGX-04 (§64.5 predicate), G-VV-RGX-05:M1 (§64.5 predicate), G-VV-RGX-06:M1 (§64.5 predicate), G-VV-RGR-01:M1 (§64.5 predicate), G-VV-RGR-10 (§64.5 predicate). | gate refusal study |
| BD-298 | 1 | PD matrix (§64.6) as permanent planted cases, phased by killing slice | BD-317, BD-206, BD-129, BD-137, BD-303, BD-300, BD-169, BD-322 | Seven admitted cases at M1 (PD-01..06 and PD-08); run the §64.6 ablation and each named killing tier with its honest twin. Later exits rerun admitted cases; BD-334 (BD-334.3) produces PD-07 after the FOIL-1 slice, and BD-268 records the 8/8 matrix. Produces PD-01:M1 (§64.6 predicate), PD-02 (§64.6 predicate), PD-03 (§64.6 predicate), PD-04 (§64.6 predicate), PD-05 (§64.6 predicate), PD-06 (§64.6 predicate), PD-08:M1 (§64.6 predicate). | gate |
| BD-211 | 1 | BET-15 measurement (FE-20) | BD-206, BD-087, BD-209, BD-326 | Reproducible incident classes caught through G-VV gates, mutant escapes per family and criticality, and an independent audit; never bead counts. Read the G-VV-RGR-10 quarterly audit. Compare non-equivalent survivor rates against each preregistered family bound and check for any critical survivor. Either violation activates the one-cycle freeze and assertions until survivors are below 10%. Report Pending on an unavailable audit. Decides KILL-VV-MUTANT (§67.2 trigger). | study gate |
| BD-212 | 0 | KILL-VV-CEREMONY check at M1 exit | BD-211, BD-027, BD-326 | Fires at < 50% of claim rows green at M1 exit, or the LOC cap hit twice in one milestone (FE-11). Count the M0–M1 Green rows against the full due set at M1 exit. Track cap-hit receipts within each milestone and emit the LOC-arm verdict whenever the milestone is reviewed. On Fired, prove the registered freeze and retained mandatory controls. Decides KILL-VV-CEREMONY (§67.2 trigger). | gate |

#### WP-M1-15 · Gantry lab: the method-faithful virtual laboratory slice (ADR-029) (M1; Gantry, Retain)

Owner crates: forl-lab (`lab` first slice); forl-claim `TestMethodId` and `MethodObservable`;
registries/test_methods.toml. Gates: G-XT-03 (M1 arm, observed). Prerequisite WPs: WP-M1-03. Plan sections: §20.13,
§14.10, §60.2.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-354 | 1 | `forl-lab` scaffold (K2; ADR-029): `Claim<MethodObservable>` keyed by `TestMethodId` and edition; `registries/test_methods.toml` | BD-105, BD-054, BD-052, BD-046, BD-032, BD-023 | The crate builds on K-layer deps only (types, qty, basis, stream, assay, claim); `xtask lint deps` shows no E-layer import and no `forl-contract → forl-lab` edge (the method types live in `forl-claim`, lead ruling). `registries/test_methods.toml` loads D5191, D4737 (Procedure A), D613 and D6890 rows with edition and domain. Liveness: a planted row comparing a D4737 observable with a D613 spec refuses (`method_observable_mismatch`); the honest same-method comparison passes; a planted `contract → lab` edge fails the layer lint. | e2e refusal |
| BD-360 | 2 | Track A03 first deliverable: a blend-quality workflow with one vapour-pressure and one ignition-quality protocol (G-XT-03, M1 arm) | BD-354, BD-123, BD-105 | BD-354 models D5191 DVPE apart from equilibrium TVP and `CetaneIndexD4737` apart from `CetaneNumberD613` and `DerivedCetaneNumberD6890` on blends from BD-123, keeping measured versus estimated status and edition and domain limits; prediction receipts are sealed before results arrive. Liveness (§66.10): a lab model returning TVP as DVPE, an index rising with improver dose and a receipt sealed after the result are each caught; the honest models keep every key distinct and reproduce ORC-09 (CCI = 45.200 and 51.727). Observed at the M1 exit, never blocking (FE-04). Produces G-XT-03:M1 (§66.10 predicate). | gate e2e |

#### WP-M1-14 · M1 exit (M1; Crosscheck)

Owner crates: —. Gates: M1 exit record. Prerequisite WPs: WP-M0-11, WP-M1-13. Plan sections: §70.5, §70.17.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-213 | 0 | M1 exit review | BD-104, BD-187, BD-202, BD-177, BD-193, BD-192, BD-170, BD-169, BD-171, BD-172, BD-152, BD-153, BD-122, BD-154, BD-155, BD-156, BD-130, BD-206, BD-212, BD-136, BD-175, BD-157, BD-173, BD-137, BD-145, BD-203, BD-204, BD-205, BD-110, BD-194, BD-178, BD-182, BD-132, BD-195, BD-207, BD-208, BD-126, BD-151, BD-327, BD-298, BD-326, BD-299, BD-300, BD-301, BD-302, BD-303, BD-304, BD-305, BD-306, BD-307, BD-308, BD-309, BD-310, BD-311, BD-318, BD-319, BD-320, BD-321, BD-322, BD-324, BD-158, BD-174, BD-168, BD-201, BD-185, BD-340, BD-191, BD-125, BD-139, BD-138, BD-341, BD-343, BD-339, BD-135, BD-209, BD-211, BD-186, BD-372, BD-373, BD-163 | Gate, BET and KILL records for every M1 row of §70.5; WIP and watch-list re-check; DR-10 cost carried into the M2′ scope; owner-packet status. Missing records keep M1 open. Each admitted gate arm publishes a registry-bound verdict; G-REG-06 reads Pass only when both scoped records (BD-139's `:edge-tuples` and BD-138's `:transaction`) pass, and G-HSE-03 only when both `:fixture` (BD-306) and `:in-season` (BD-373) pass. Readout or scoped dispositions carry the exact withheld claims and follow-up; exact core predicates such as clock order keep the affected battery ineligible. At M1 and each later exit, count actual units beyond L1 per rung receipts and inspect G-SP-03a, G-SP-03b and G-SP-04. More than two units with any gate unmet fires the breadth freeze (§67.2). Carry the count and gate digests forward until all three pass. Decides KILL-SP-TRACT (§67.2 trigger). | gate human wip |

#### WP-M2-01 · Confirmation lane and commercial fixtures (M2; Shakedown, Netback, Treasury, Fenceline)

Owner crates: forl-arena `confirmation`, forl-geo-sa; forl-public `geo-sa`; forl-unitops `oracle-only` (test-only).
Gates: G-GYM-04, G-GYM-05, G-SUB-FA prequal close, G-MKT-05, G-VV-RG2-06, G-SUB-THERMO (M2 arm); registered arms in
§70.17. Prerequisite WPs: WP-M1-13. Plan sections: §40, §48.15, §56.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-338 | 2 | F10 public-aggregate response readout for BET-08 *(exempt: forecast)* | BD-194, BD-132, BD-299 | Run §66.4's non-blocking F10 CRPS skill against the frozen calibration baseline by lead class. Publish sample counts and flag adverse evidence at skill ≤ 0 after four resolved quarters. Register the next readout if fewer quarters exist. Separately from the BET-08 skill readout, after four resolved quarters compare archetype-ensemble and preregistered primary-baseline mean matched losses in every recurring family and lead-class segment under §10.10 (exclude F9). A complete set in which every ensemble loss is at least the baseline loss fires. An incomplete set remains Pending and holds the aggregate prediction claim. Produces G-M1-ANCHOR-LIFT:M2 (§66.4 predicate). Decides KILL-RET-LEDGER (§67.2 trigger). | forecast study |
| BD-214 | 0 | `forl-arena` `confirmation`: extend BD-183's sealed M1 slice to the adaptive promotion lane with α-spending | BD-183, BD-184 | Confirmation seeds never appear in scenario metadata; a reused block is refused; `DesignId` and `BatteryId` recorded per block (FE-05). | study seal |
| BD-215 | 1 | G-GYM-05 campaign audit | BD-214 | Runs §38.6 on the null-score stub (scores drawn from the declared null; no world simulation): R = 400 independent no-signal campaigns of 500 adaptive submissions each. The null arm passes iff the one-sided 95% Clopper–Pearson upper bound on the per-campaign false-promotion rate is ≤ 2α, i.e. at most 29 of 400 at α = .05 (G-VV-RGX-03: counted per campaign, never across retries inside one campaign). A finite-simulation acceptance criterion: OC 0.981 at α, 0.036 at 2α (§38.9); not a proof of ≤ α (EDR GA-14). Power ≥ .80 on a planted +MDE agent, measured on the same stub, with its denominator and interval. Liveness: the honest lane uses α_i = α/[i(i+1)] (§38.6). Disable spending in the planted lane and require the audit to fail; a planted seed reuse is refused; one end-to-end campaign on a real no-signal battery checks the wiring. Keep α as the campaign error-control target. Size any audit at a different α for its own operating characteristic before measuring: at α = .01 the design is R = 1,200 campaigns, passing iff ≤ 15 show a false promotion (CP upper bound 0.01918 at 15, 0.02018 at 16), P(pass) 0.846 at .01 and 0.033 at .02 (lead ruling at EDR close; EDR F-12). Produces G-GYM-05 (§66.5 predicate). | gate study |
| BD-216 | 1 | G-GYM-04 mark equivalence audit (TOST) | BD-214, BD-163 | Predeclares the margin m and the adverse-state strata; uses paired mark errors with independent run-outs. Passes only when each required equivalence interval lies inside [−m, +m] (§66.5; DR-X3-7). Records the independent denominators; a planted mark error fails. Record both G-GYM-04 results per agent-trained policy and battery scope. Two failures fire KILL-GYM-MARK, with long raw seasons and marks only on market-observable state. One failure keeps the marked scope unqualified while the rerun is pending. Produces G-GYM-04 (§66.5 predicate). Decides KILL-GYM-MARK (§67.2 trigger). | gate study |
| BD-217 | 2 | Credit, hedge and S&O formula and exposure fixtures only; G-VV-RG2-06 (FE-10) | BD-138, BD-133 | G-VV-RG2-06 (§64.5): exposure arithmetic exact on the credit, hedge and S&O formula fixtures; no accounting or title claim before M3. Produces G-VV-RG2-06 (§64.5 predicate). | e2e |
| BD-284 | 1 | G-MKT-05 no-free-lunch probes on the declared M2 kernel | BD-217, BD-133, BD-209 | Carry, hedge-basis and counterparty-quote searches find no positive-mean riskless strategy above tolerance (§66.5), with the search cost recorded. Liveness: a planted mispriced carry is found. Failure → no leaderboard on that rung; re-run at M5 (BD-270). Test RIN timing at the 20% carry-over cap, vintage expiry and the once-only deficit carry. A planted predictable drift must fail; the honest no-arbitrage control stays within tolerance. Run the OPEN-MKT-09 flat discounted RIN default arm and confirm zero expected carry timing value net of financing (§30.4). Qualify any dynamic credit kernel on its declared nonnegative zero boundary for both innovations and jumps (§28.5), then rerun the existing carry tests. Use the flat discounted default until qualification. Produces G-MKT-05:M2 (§66.5 predicate). | gate study |
| BD-285 | 1 | G-SUB-THERMO M2 arm: the complete §66.2 receipt on the configurations M2 admits | BD-110 | IF97 and PR reference cases, PH bracket and saturation checks, independent H₂, heavy and free-water domain tests, and the rank comparison by source family, on each configuration M2 admits (what-if worlds and the specialty archetypes). If it narrows: supported dry PR plus validated low-order tables for named cases (§66.2 fallback); heavy, H₂ and aqueous regimes stay `uncertified` (DR-X2-9). Record T-2/T-3/T-9/T-10 on the exact stack-lock revision with missing-pair refusal and its honest twin, and T-11 only after readmission at a pin that contains it. O-18 runs `Executable` here (T-8), the only arm where it does (BD-093's one schedule; EDR DL-07; lead ruling). Refresh BD-110’s two-pin dry-reference kill evidence on each newly bound FS revision. Produces G-SUB-THERMO:M2 (§66.2 predicate). | gate |
| BD-329 | 2 | PK-10 upstream pack contribution evidence | BD-327, BD-285, BD-001 | Per accepted UA-FORL-29 family verify independent FS compilation, store and physical-consumer acceptance at one pin, with W-1/PK-6 rerun for FsRead. Report counts and hold the upstream lane Pending when acceptance is missing. Retain older replay digests and the owner-ruled FORL-tree path. Produces PK-10 (§66.2 predicate). | gate receipt |
| BD-328 | 1 | M2 test-only oracle slice and G-SP-07 readout | BD-155, BD-285, BD-130 | Compose the admitted FD-06/FD-07 adapters behind `forl-unitops`'s M2 test-only `oracle-only` feature (§56; §60.3); the slice emits no packs, gym truth or scored lanes. Capture differential, pristine controls, versioned fixtures and pin evidence on reformer, FCC and HDS: on BD-155's frozen cases, the share of crude-pair or mode rankings that flip against the admitted oracle with a margin > $0.25/bbl of crude charge (BET-01 falsifier: > 10%, §3). If no case is admitted, report Untested (oracle_unavailable), named prerequisite and next readout. No backwards runtime dependency. An undefined sampling or power design leaves the BET-01 readout Untested pending preregistration in BD-155. Produces G-SP-07:M2 (§66.4 predicate), G-VV-RG2-05:M2 (§64.5 predicate). | gate study |
| BD-218 | 2 | IW-26 org-design ablation (BET-13 ablation arm) | BD-182, BD-214 | Same agents, Planner+Scheduler merged vs split (§39.5; the centralized vs per-site crude-desk arm needs W2 and waits for M5). Run paired TOST on the top-tier pools (crude, reliability, blending; C065) at the frozen §3 MDE: integrated and siloed casts meeting equivalence falsify BET-13's org-design arm. Record power, denominator and verdict. Missing power records Untested. | study |
| BD-219 | 2 | BET-04: seeded planner–plant gaps are learnable | BD-178, BD-176, BD-214 | A reconciling agent halves giveaway or yield-gap loss within the certified detection time on identifiable worlds (GB-B1-2 at $52.5k/d); the readout follows §24.6's three states on the seed-clustered one-sided upper bound U of the loss ratio: Holds iff U ≤ 0.5 for some agent or baseline; Inconclusive iff no U ≤ 0.5 but some R̂ ≤ 0.5 < U (claim withheld, re-run on the next pre-registered window); Falsified iff R̂ > 0.5 for every candidate on identifiable worlds at the declared power; Untested if the declared power is not met. | study |
| BD-220 | 2 | `forl-geo-sa` flaring, storage and plume products; `forl-public` `geo-sa` | BD-062, BD-073, BD-312, BD-348 | Each product carries sensor, pass time and licence row; inferred quantities bannered. Per §48.15: a per-site activity index from VNF detections and radiant heat inside the FRS footprint (`GEO-07`), FIRMS NRT detections (`GEO-09`, VIIRS NOAA-20/21) and the TCEQ, SCAQMD and NRC event streams; plumes from EMIT (`GEO-14`) and Carbon Mapper (`GEO-15`, internal only); storage from OSM tank footprints (`GEO-04`), held only in the `ShareAlikeIsolatedStore`. Each product states its detection limit and is an observation of activity. The public index (`forl-public` `geo-sa`) is computed from the publishable components only (FIRMS `GEO-09`, NRC `FED-26`, EMIT `GEO-14`) and lists them; an index with any internal component (VNF `GEO-07`, the state rows) is internal, and the full index stays internal until OPEN-DATA-02 rules (§48.15). A throughput request in observed mode refuses 202. Tests: calibration on the §48.15 hindcast outages (Harvey, Uri, Benicia idling, the Phillips 66 LA closure) with a declared input/target split; an OSM-derived row offered to the public atlas refuses 508 (§49.3 rule 3). NRC inputs must resolve to BD-348's FED-26 receipt. | ingest |
| BD-221 | 2 | G-FA prequalification closes (non-blocking) | BD-126 | Workload measured against the 3,000-entry budget [U]; blocker list recorded for M3. Publish both §66.2 arm readouts even when independent FA admission remains pending. Refresh BD-126’s KILL-FA-01 admission check on the exact M2 candidate. Produces G-SUB-FA:M2 (§66.2 predicate), G-SUB-FA-RECON:M2 (§66.2 predicate), G-SUB-FA-PERF:M2 (§66.2 predicate). | gate |

#### WP-M2-02 · Warrant M2 and what-if (M2; Warrant, Shadow Refinery, Sightglass)

Owner crates: forl-signer `ceremony`, forl-warrantd (dormant), forl-dispatch-null, forl-whatif, forl-policy; forl-mcp
`full`. Gates: G-SG-05 re-run, BET-10; registered arms in §70.17. Prerequisite WPs: WP-M2-01. Plan sections: §25,
§44–§46, §63.3.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-222 | 1 | `forl-signer` `ceremony`: air-gapped ceremony rehearsal and the OPEN-OWN-19 boundary | BD-083, BD-018 | Test keys mint only with presence, timed against BD-018's ceremony hours. Without the custody ADR, production key creation, the production ceremony and signature-slot activation are each refused (tested). The production ceremony is BD-286. | authority human |
| BD-286 | 1 | Production signer ceremony and signature-slot activation after the OPEN-OWN-19 ADR *(conditional: owner-ruling)* | BD-222 | Records the custody and algorithm ADR, mints production human-root keys with presence in the ruled custody, and activates the production signature slots of `forl-verify` and the Warrant verifier; its receipt is separate from the rehearsal's. Liveness: an `AuthorityProof` signed with a test key is refused by the production verifier (303 `human_token_invalid` for a token or session cert, 304 `no_grant` for a grant, 607 `bundle_mismatch` for a verifier bundle or manifest; the payload names `key_class = NonDurableDev`), and a gym approval cannot convert to a real authority proof (FE-03). | authority human receipt |
| BD-223 | 1 | `forl-warrantd` dormant with `forl-dispatch-null`; late adapters as M5 features (FE-02) | BD-080, BD-034, BD-045 | Every effect resolves to `null`; the four file adapters exist only as M5 features in `milestones.toml`. Verify production incident evidence from the Warrant and dispatch receipts on every enabled configuration (§45.9). Any INV-WAR-2 or INV-WAR-3 violation, or any physical-infeasibility dispatch, suspends all grants, selects A2 only and requires independent review before re-enable. A staged violation checks that path without counting as a production firing. A null-only configuration records KILL-WAR-E Pending with reason `production_delegation_not_enabled`, never NotFired; NotFired needs production delegation enabled and complete verifier coverage. Decides KILL-WAR-E (§67.2 trigger). | authority |
| BD-224 | 1 | `forl-whatif`: `WhatIfWorld` over Actor channels and an actor-safe planner document (FE-02) | BD-153, BD-147, BD-200, BD-283 | `compile_fail` import test plus the M2 twin-history evidence for G-SR-TWIN:M2 (recorded by BD-330) across the full what-if RPC projection, on BD-283's engine (its version read from BD-283's receipt and equal to the version BD-153 measured) within BD-153's measured fork budget; outside validity → 407. | seal refusal |
| BD-225 | 1 | `forl-policy`: `PolicyArtifact` and exports; California promotions emit MOOC (t) and MOC (n) packages (FE-14) | BD-080, BD-140 | Exports are advisory files; a California fixture emits both packages, with HF and DMR/HCA where a hazard is introduced or worsened. Qualified P-channel claims use the separate §45.9 readout from BD-350. Pending keeps the claim withheld. Fired retires the P channel and leaves advisory cards. | authority |
| BD-350 | 1 | P-channel comparison against incumbent rules (§45.9) | BD-225, BD-158, BD-166, BD-214, BD-312 | Preregister the margin by class. On sealed natural and stressed sets and at least 24 months of as-known-at replay, compare agent-authored policies with incumbent LP plus scripted heuristics for DC-TANK, DC-BLEND, DC-WO CmmsTrigger and DC-NOM. Publish per-class denominators, admissible evidence and improvement against the margin. When none beats the baseline by the margin on a complete panel, fire and leave advisory cards only. Missing replay or a missing class leaves the policy-channel claim Pending. Decides KILL-WAR-P (§67.2 trigger). | authority study |
| BD-226 | 2 | `forl-mcp` `full` with what-if; G-SG-05 re-run | BD-224, BD-200, BD-201 | Parity holds with what-if verbs on both installed surfaces. Produces G-SG-05:M2 (§66.4 predicate). | gate |
| BD-330 | 1 | M2 protected fixtures and Crosscheck tier records | BD-224, BD-225, BD-217, BD-285, BD-126, BD-226, BD-343, BD-124, BD-088 | Add vv-m2 rows and run §64.5 admitted refinements plus G-TANK-03, G-HSE-04 and counterparty premise and refusal controls before publishing. Cold-start replays use policy_draft --test-replay. Hidden-state twin histories include the what-if projection. Maintain independent honesty (G-VV-RGR anti-E031), risk (G-VV-RG2-06 exposure, BD-217) and capacity (INV-CON-02, G-CON-02) fixtures, each with a planted defect, an honest control, a digest pin and an independently computed answer (a missing class leaves its rows NotApplicable), and all admitted scope stamps. G-GYM-11 compares native uncertainty-proportional purchase choice against dev-only fs_voi::heuristic_choice and tests equal budget, information timing and a constant-purchase zero-VOI foil. A miss withholds the VOI claim. Re-run G-SG-10 for the live entrant confirmation action: unopened blocks only; missing precommit 705, invalid roles 703, reused block 717. Confirm stage-specific Actor-only projections and receipt parity. An independent role fixture with a permitted policy catalog exercises the M2 cold-start and refuses an inadmissible trigger before a wake is consumed. The G-GYM-11 receipt compares the directed and baseline casts at the declared MDE under the same paired information, cost, delay and budget. Measure scripted counterparties versus formula-only contracts on paired histories under G-CON-01 (§29.5). Record baseline ranks and each seat’s P&L against the frozen noise band. No rank change and no P&L change beyond noise fires KILL-MKT-02. Missing comparison records Pending and keeps formula-only. A non-firing kill still requires G-CON-01 before admission. Produces G-VV-RG1-01:M2 (§64.5 predicate), G-VV-RG1-03:M2 (§64.5 predicate), G-VV-RG2-02:M2 (§64.5 predicate), G-VV-RG2-04:M2 (§64.5 predicate), G-VV-RG5-03:M2 (§64.5 predicate), G-VV-RGX-03:M2 (§64.5 predicate), G-VV-RGX-06:M2 (§64.5 predicate), G-TANK-03 (§66.9 predicate), G-HSE-04 (§66.9 predicate), G-CON-01 (§66.9 predicate), G-CON-02 (§66.9 predicate), G-SR-TWIN:M2 (§66.9 predicate), G-SG-01:M2 (§66.4 predicate), G-GYM-11 (§66.9 predicate), G-SG-10:M2 (§66.9 predicate). Decides KILL-MKT-02 (§67.2 trigger). | gate refusal study |
| BD-227 | 2 | BET-10: standing orders with exception wakes vs daily acting (FE-19) | BD-161, BD-183 | Falsified under §35.9 and §3 if the one-sided loss lower bound exceeds the preregistered margin at the MDE, or measured token ratio exceeds 15% after counting wake cascades, bursts and tool payloads. An incomplete paired comparison leaves the decision Pending. On falsification, record the daily-wake fallback, its token-budget column and the reduced battery scope. Decides KILL-GYM-ORDERS (§67.2 trigger). | study |

#### WP-M2-03 · M2-PILOT: site shadow overlay (conditional on a signed pilot) (M2-PILOT; Tieout, Fenceline, Warrant)

Owner crates: forl-recon `rcn0-parity`; deployment tooling. Gates: G-DATA-01..03, G-M2P-PARITY, G-M2P-FINDING,
G-M2P-PROG, G-WAR-04, G-WAR-05; registered arms in §70.17. Prerequisite WPs: WP-M1-14, WP-M2-02. Plan sections:
§44–§46, §51, §66.5.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-228 | 1 | G-DATA-01: signed NDA, named site sponsor and data steward *(exempt: outreach; conditional: pilot-signed)* | BD-016 | Verifies a signed, tenant-held agreement and the named roles by digest (contents stay with the tenant); its no-egress conditions are handed to BD-229 as deployment tests. Capture the tenant's specific permission or its absence for a salted shadow copy in G-M2P-FINDING. Produces G-DATA-01 (§66.5 predicate). | human gate |
| BD-229 | 1 | G-DATA-02 and G-SEC-02: air-gapped deployment admission on read-only exports *(conditional: pilot-signed)* | BD-228, BD-176, BD-207 | Verifies the signed no-egress cyber review (G-DATA-02): every socket attempt refused and logged on a read-only fixture deployment; the binary digest matches the approved release; no OT client in the closure (INV-WAR-5). Production data intake additionally needs the independent G-SEC-02 penetration-test report for this build and deployment scope (§63.9); synthetic rehearsals run without it. Produces G-DATA-02 (§66.5 predicate), G-SEC-02 (§66.9 predicate). | e2e authority gate |
| BD-331 | 1 | GRD-CONDUCT-01 before first real competing tenant *(conditional: pilot-signed)* | BD-229, BD-048, BD-158, BD-133 | Reject the second competing tenant's policy, grant envelope or trained model under the integrity gate; an isolated honest tenant passes. Pilot evidence and alternatives are recorded under the competition default. The S0 tenant registry is joined with the shared RegionId and the only K inputs are typed tenant/region rows. CI compares region mappings at the boundary; Cargo proves no dependency from forl-warrant to forl-market. Competing same-region tenant refuses and a separate region passes. Produces GRD-CONDUCT-01 (§66.9 predicate). | gate refusal authority |
| BD-230 | 1 | G-DATA-03: snapshot acceptance with tenant walls (`PilotObserved`) *(conditional: pilot-signed)* | BD-229, BD-048, BD-331 | An authorized 6–12-month read-only snapshot (planning-model case, historian/LIMS extracts, reconciliation pack) imports with tenant and wall sets, coverage stated and every rejection explained; nothing leaves the tenancy. Missing or stale deployment clearance from BD-229 refuses the ingestion. Produces G-DATA-03 (§66.5 predicate). | ingest gate |
| BD-231 | 1 | `rcn0-parity` and G-M2P-PARITY *(conditional: pilot-signed)* | BD-230, BD-189 | Parity with the site's reconciliation; every delta explained in writing. The incumbent case is a pinned parity comparator and stays quarantined (§8.3, §12.8). Inequality-constrained parity needs a QP: under the OPEN-OWN-17 default only equality-constrained WLS runs, and the inequality arm waits (§70.2 rule 7). Produces G-M2P-PARITY (§66.5 predicate). | gate |
| BD-232 | 1 | Two forward quarters pre-registered in tenancy; G-M2P-FINDING; G-M2P-PROG; KILL-M2-OVERLAY *(conditional: pilot-signed)* | BD-231, BD-131 | Run the canonical G-M2P-FINDING and G-M2P-PROG predicates in §66.5. Blind the reviewers to a known effect in an agreement-authorized sealed shadow copy that shares the scoring pipeline. Record Finding, HonestNull or Unattested and the power receipt separately. Only powered, attested honest nulls count for KILL-M2-OVERLAY. A missed or unavailable power arm withholds the claim and records the repair scope. File meeting-minute evidence without exporting tenant data. Count the two distinct preregistered attested HonestNull results only with both power receipts. Fire at two; record Pending on missing evidence and keep pilot value claims withheld. Produces G-M2P-FINDING (§66.5 predicate), G-M2P-PROG (§66.5 predicate). Decides KILL-M2-OVERLAY (§67.2 trigger). | forecast gate |
| BD-233 | 1 | G-WAR-04 live-salt approver operating characteristic *(conditional: pilot-signed)* | BD-229, BD-018, BD-081 | Run the canonical G-WAR-04 predicate (§66.5) by reference. Pin its registry digest in the evidence, draw live salts from BD-018's volume budget and attach the recomputed binomial OC and miss bound. Report shadow replay as its own diagnostic stream. A planted count or stream mismatch fails L-PRED; on an OC miss apply §66.5's fallback. Freeze eligibility and inclusion order before outcomes for a terminal panel of exactly 300 live salts per class. At ≤ 21 misses it passes and at ≥ 22 it fails. Incomplete panels stay Pending and excess observations are diagnostic only. The 200/12 and shadow-replay streams are diagnostics. Produces G-WAR-04 (§66.5 predicate). | authority gate |
| BD-234 | 2 | G-WAR-05 (conditional) and BET-14a: one FORL-ledger information class through six steps (FE-13, FE-15) *(conditional: pilot-signed)* | BD-233, BD-232, BD-223, BD-286 | DC-FCST or DC-DQ only: (1) a pre-registered terminal block of n_T (80 SEV1 / 408 SEV2 at K_max = 3; 59 / 299 only at K_max = 1) under the declared `SamplingModel`, with its `AttemptLedger`, or an anytime-valid `ConfidenceSequence`, and zero severe errors; a selected clean streak (FX-EDR-03) or a correlated sample (FX-EDR-04) is the planted defect that must fail, and a reset needs a `ChangePointEvent` (FE-36; EDR GA-01, GA-02); (2) the one-sided 90% upper bound of paired regret ≤ δ_class (α₂ = 0.10; §45.2 step 2); (3) a positive `CalibrationQualification` (§45.10; default ±8 points around nominal-80 coverage by a 90% Clopper–Pearson TOST); (4) gym precondition; (5) G-WAR-04's canonical live-salt OC at budgeted volume; exclude the separately diagnosed shadow-replay stream; (6) DoA signature with SoD on production keys from BD-286; test-key evidence cannot mint the grant, and without that receipt the grant is recorded Pending with the pilot at A2 + P (§66.5). 80 and 408 equal ⌈ln(0.05/3) / ln(1 − p)⌉ at p = 5% and 1%; 59 and 299 are the K_max = 1 values (derived check). The six steps are an intersection–union test; no stronger joint assurance is claimed. Record the gate verdict independently of BET-14a. Under §3, falsification requires ≥ 6 months of passing A2 shadow under option (b) or (c) without a role-holder signature. OPEN-OWN-01 (a) or (d) keeps the bet Untested. Produces G-WAR-05 (§66.5 predicate). | authority gate study |
| BD-235 | 1 | M2-PILOT exit review *(conditional: pilot-signed)* | BD-213, BD-231, BD-232, BD-233, BD-228, BD-229, BD-331, BD-230, BD-298 | Records every base M2-PILOT gate and kill. G-WAR-05 (BD-234) is observed: linked if available, otherwise recorded Pending or NotApplicable with the pilot staying A2 + P (§66.5). The pilot exit never opens the post-M2 write lane and never holds M3 (FE-04). Record independent penetration-test admission and each branch-gate arm; only power-qualified nulls count. Re-run the admitted PD matrix. | gate human |

#### WP-M2-04 · M2-PUBLIC (M2′): specialty depth, hindcasts, board (M2-PUBLIC; Fenceline, Shadow Refinery, Shakedown)

Owner crates: forl-archetype (specialty), forl-public; forl-unitops `specialty-l1` (lubes and asphalt cards). Gates:
G-M2PUB-HINDCAST, G-M2PUB-SPEC, G-M2PUB-LEADER, G-M2PUB-USE; registered arms in §70.17. Prerequisite WPs: WP-M2-01.
Plan sections: §19.10, §51–§52, §64.5.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-374 | 1 | M2′ L1 lubes and asphalt unit cards (§17.12–§17.13), the producer for the specialty claims (ruling 24) | BD-111, BD-119, BD-093, BD-285 | L1 base-oil and air-blown asphalt cards on BD-111 with BD-119's disclosed L0 vectors as the fallback rung; O-12 (pen 100 dmm, R&B 45 °C → PI = −0.791) reproduces from BD-093; VI enters only through the user-supplied ASTM D2270 hook (O-36; OPEN-OWN-04). Cards close C0. Liveness: a planted PI with the wrong sign convention fails O-12, a VI computed without the user's tables refuses, and the honest cards pass. Case #8, the solvent/anode-coke oracles and the IW-30 type owner stay OPEN-SPEC-01; the specialty claims stay Pending. | e2e gate |
| BD-236 | 1 | Three specialty archetypes with IW-30 franchise state; G-M2PUB-SPEC | BD-188, BD-190, BD-285, BD-374 | Base oils, asphalt, solvent/anode coke archetypes compiled from BD-190's tagged public records, on the M2′ L1 lubes and asphalt cards (§17.12–§17.13). Oracles: API 1509 groups and VI per ASTM D2270 as a user-supplied hook (O-36 runs only with the user's copy; OPEN-OWN-04); the Pfeiffer–Van Doormaal PI with O-12 (pen 100 dmm, R&B 45 °C → PI = −0.791). Lot variability gives an off-spec probability per customer spec that drives the IW-30 state machine (unqualified → trial → qualified → preferred; §20.7), with `Elicited` parameters on `SyntheticTruth` seasons only. The L1 card producer is BD-374 in this WP (ruling 24); case #8, the solvent/anode-coke oracles and the IW-30 type owner are OPEN-SPEC-01 (§69.6), never invented. Liveness: a planted PI off O-12 fails and the honest O-12 known answer passes. Keep the gate Pending and the specialty output ModelledUncalibrated while required evidence is missing. Produces G-M2PUB-SPEC (§66.5 predicate). | e2e gate |
| BD-237 | 1 | Renewable-diesel conversion and reversion stress module | BD-188, BD-139 | Conversion and reversion scenarios run with program editions as bitemporal data; no credit value without its edition. The M2′ stress archetype uses a disclosed Elicited L0 HEFA yield vector, the §28.4 Lipid feedstocks (US/MX/CA/other origin for 45Z) and Renewable diesel product factors, with RFS, LCFS, 45Z and BTC editions (BTC: expansion [U], defined by the lead at first use), and the three gallon fixtures (+$0.90, −$0.65, +$1.60/gal). Keep 45Z PendingEdition before M3; print the cases with and without it. Model reversion as RecourseOption with lead time and cost [U]. BL-LP runs the ConvertedRd site at the same rung. BD-258 supplies the M3 HEFA cards. | e2e |
| BD-238 | 2 | Fleet-wide crosswalk as a public data product (DR-10 default) | BD-188, BD-072, BD-297 | PADD 1–5 and Canadian sites published as labelled data, not as qualified worlds; the export carries rights-cleared fields only. Test: without an OPEN-OWN-04 permission, raw Tier-B payload bytes and parameters derived from them are refused at export by the publication guard (513), while TIER-B-attribution field values ship with their notices, and B-share-alike rows only under the same licence (§49.3, DR-X1-17); internal preparation and fixtures still run. | e2e |
| BD-239 | 1 | Wave-2 hindcasts; G-M2PUB-HINDCAST | BD-238, BD-193 | ≥ 14/18 in band; input/target split and a negative control kept. An unscorable event is never dropped or imputed (§52.3 interval rule), and each archetype's failing rule is declared in the `StudyDecl` before any scored read (§52.3). Produces G-M2PUB-HINDCAST (§66.5 predicate). | study gate |
| BD-332 | 2 | M2′ exhaust and public plausibility records | BD-239, BD-238, BD-220, BD-304 | Run G-EMS-03 using §66.9’s comparable-facility protocol and RY2023 Subpart Y source-class envelope (SRC:EPA-11). Freeze the comparison population, matching rule, bands and held-out facility ids in the pre-run `StudyDecl`. A missing stratum or unpinned rule holds acceptance Pending. Compare by class on the locked holdout and require a biased emissions control to fail. Run RGV-01/02 under §64.5 on the versioned fleet and HCW2 split, including a lookahead negative control. Keep lane labels and withhold each failed or Pending claim. Produces G-EMS-03 (§66.9 predicate), G-VV-RGV-01:M2-PUBLIC (§64.5 predicate), G-VV-RGV-02:M2-PUBLIC (§64.5 predicate). | gate study |
| BD-240 | 1 | Private leaderboard v1 with a server-side seal root; G-M2PUB-LEADER | BD-214, BD-215, BD-187, BD-284, BD-297, BD-216 | OPEN-OWN-12 default: private board, public dev lane only; foil plus `dt/2`, `tol/10` and EOS exploitation audits clean. Produces G-M2PUB-LEADER (§66.5 predicate). | study seal gate |
| BD-241 | 2 | G-M2PUB-USE adoption readout and the separate KILL-GYM-RLREF evaluation *(exempt: outreach)* | BD-240, BD-191 | At the declared adoption readout, records distinct qualifying adopters (external analysts, acquirers or small refiners) by role and evidence digest; G-M2PUB-USE passes at ≥ 2 and feeds §66.8. Separately evaluates KILL-GYM-RLREF per §67.2: an RL policy against BL-LP at its declared margin, at equal compute, on an Ops season; if that comparison is unavailable the RL claim stays pending. Low adoption never fires KILL-GYM-RLREF and is never read as program admission. Produces G-M2PUB-USE (§66.5 predicate). Decides KILL-GYM-RLREF (§67.2 trigger). | human gate |

#### WP-M2-06 · Tracks A09 (certificate arm) and A10 (ADR-029; observed) (M2; Retain, Warrant)

Owner crates: forl-claim `data-fitness`; forl-calib; forl-policy `assurance`; forl-warrant. Gates: G-XT-09
(certificate arm), G-XT-10. Prerequisite WPs: WP-M2-02. Plan sections: §8.8, §45.11.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-366 | 2 | Track A09 first deliverable: a CVC `DataFitnessCertificate` (G-XT-09, certificate arm) | BD-191, BD-046, BD-131, BD-064 | A CVC request explains why EIA-814 imports from BD-064 support a procurement-response question but not same-month crude charge, and names the smallest additional inventory, assay or quote evidence. Liveness (§66.10): adding future, unauthorized (no `UseGrant`) or wrong-grain data never improves the admissible historical claim, and a synthetic-trained model never yields a qualified real-site prediction without a new `TransferValidation`; the honest record yields it while every synthetic observation keeps its identity. Observed at the M2 exit, never blocking. Produces G-XT-09:M2 (§66.10 predicate). | gate e2e |
| BD-367 | 2 | Track A10 first deliverable: a ratified policy with an assurance and retirement contract (G-XT-10) | BD-225, BD-158, BD-222, BD-223, BD-131, BD-207 | A human-ratified scheduling or information policy from BD-225 with a target-bound package, local envelope checks, a monotonic deployment epoch and tested retirement and fallback through BD-223 in its dormant state. Liveness (§66.10): stale, wrong-target, expired and revoked packages refuse on load (`epoch_stale`, `policy_not_deployed`); every deliberately defective review probe stays inert even if approved (FX-EDR-19); the honest policy keeps operating in its envelope and the stated revocation latency matches the measured courier interval. Observed at the M2 exit, never blocking; no real effect is dispatched. Produces G-XT-10 (§66.10 predicate). | gate authority |

#### WP-M2-05 · M2 exit (M2; Crosscheck)

Owner crates: —. Gates: M2 exit record. Prerequisite WPs: WP-M1-14, WP-M2-02. Plan sections: §70.6–§70.7, §70.17.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-242 | 0 | M2 exit review (the M2-PUBLIC exit) and the §66.8 M3 spending decision | BD-213, BD-216, BD-215, BD-217, BD-284, BD-285, BD-219, BD-218, BD-220, BD-221, BD-223, BD-225, BD-222, BD-226, BD-227, BD-330, BD-328, BD-329, BD-338, BD-298 | Records the verdict of every required producer in the generated §70.17 inventory, plus the watch list, WIP and owner-packet status. Observed beads (the M2′ public-depth gates G-M2PUB-HINDCAST, -SPEC, -LEADER and -USE, and the pilot exit BD-235) are recorded as they stand and never block: a pending or failed M2′ gate keeps its claims withheld under its §66.5 fallback and keeps running (FE-04). The §66.8 spending decision is recorded separately: M3 spending is released on a qualifying G-M2PUB-USE (BD-241) or G-M2P-PROG (produced by BD-232; recorded through the BD-235 pilot exit) pass available at review, otherwise on the §66.8 re-scope ADR, which narrows M3 to the gym and diligence products without deleting owner scope; a later qualifying pass re-widens it by ADR. M3 epics are split against the admitted scope, in place (re-scope, add a child at the next free k, or hold a child; never delete or recreate one), the last child keeping the epic's acceptance (§72.2 rule 7). Re-run the admitted PD matrix and record its denominator. | gate human wip |

#### WP-M3-01 · Treasury: books, title, FA production (epic beads) (M3; Treasury)

Owner crates: forl-treasury; forl-world `books`; forl-fa-bridge `production`. Gates: G-ACC-01/02, G-M3-FA, KILL-FA-01;
registered arms in §70.17. Prerequisite WPs: WP-M2-05. Plan sections: §31, §66.6.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-243 | 1 | EPIC `forl-treasury`: LIFO/LCM, RIN subledger, hedges (ASC 815), financing; CFO/Controller seat (FE-26) | BD-217, BD-125, BD-139, BD-242 | The seat sees books, and skill uses truth cash and marks (§31.1, §35.2); refusals 831, 832 and 841 owned here. Current KPIs are cost of capital and cash conversion (§35.2). FIFO/LIFO replay on identical physical events leaves pre-tax skill unchanged (§31.11); actual tax cash follows the qualified book method. Exercise HA-FA-PERIOD-LOCK through its seeded environment principal; the Controller drafts and the principal alone locks the simulated period, without a real signer or truth read. | e2e |
| BD-244 | 1 | EPIC title reconciliation: distinct owners in one tank; RIN eligibility and lifecycle fields (FE-10) | BD-243, BD-123 | Title and custody reconcile on fixtures with two owners in one tank. | e2e |
| BD-245 | 1 | EPIC production FA bridge; G-M3-FA and the KILL-FA-01 disposition (decider of record BD-126; BD-245.2 writes the M3-scoped refresh record) | BD-221, BD-243, BD-244 | Applies §66.6 with `fad` and `fa-verify`: a sampled company-year to the cent, random plus boundary strata, and replay of every eligible confirmation-lane accounting promotion. If KILL-FA-01 fires (§67.2), G-M3-FA stays failed or unavailable and the bead produces the local C0 fallback evidence, labelled "no FA certification", and the blocker list. Refresh BD-126’s KILL-FA-01 check on the exact production candidate before any accounting certification. Manifest arm (EDR CD-20): a missing, duplicated or stale slice, side-netting, a duplicate root and an omitted dimension are each detected (planted); an FA-valid batch from incomplete source is labelled incomplete, never a certified full month; a complete month passes and canonical row reordering preserves meaning while unsorted wire data refuses. Produces G-M3-FA (§66.6 predicate). | gate |
| BD-246 | 1 | G-ACC-01, G-ACC-02 and the declared local-ledger disposition | BD-245, BD-244 | With FA admitted, sampled episodes agree with FA to the cent. Both paths replay against independent seeded C0 known answers and G-ACC-02’s independent dollar-value LIFO, LCM, and OCI fixtures. Reject oldest-first peel, wrong increment index, LCNRV applied directly to a LIFO pool ($26.6M instead of $38.0M), replacement cost without the floor or the ceiling, the rounded index 1.2143 in exact arithmetic, and premature OCI reclassification (EDR CD-07). Under KILL-FA-01, label the output "no FA certification". Both paths exercise two owners in one tank, RIN eligibility and lifecycle fields, and INV-ACC-01..03; unaudited financial scores stay out of qualified outputs. The independent reference replays §31.3’s fixture to the cent in exact rationals (I = 17/14): $60.0M reserve, $12.0M liquidation charge and $12.6M tax deferral, and FX-EDR-12's LCM cases with supplied NRV and normal profit: $38.0M inside bounds, $0 floor-binding, $57.0M ceiling-binding; the tax book stays separate ($38.0M temporary difference). An LCM call without NRV and normal profit refuses (821 `lcm_bounds_missing`). FX-EDR-06 ($4M to outside holders) and FX-EDR-15 (default at 09:00, `intraday_liquidity_breach`) run in G-ACC-01. A parity miss withholds financial scores and DC-FIN-CLOSE pending a qualified method-correct result (§46.2). Produces G-ACC-01 (§66.6 predicate), G-ACC-02 (§66.6 predicate). | gate |
| BD-247 | 3 | Two-site W2 test fixture behind a feature (unscored; FE-10) | BD-243, BD-149 | Runs end to end; no scored multi-site claim before M5. Stage the M5 co-player swap fixture and preserve cast values, swap inputs and unscored rank-band evidence (§39.5). | e2e |

#### WP-M3-02 · Packs, solver on measured miss, MX2 (epic beads) (M3; Flange, Slate, Contango)

Owner crates: forl-matdb `packs`; forl-opt `dual-simplex`; forl-market MX2. Gates: G-M3-MATDB, G-SUB-OPT re-run,
G-MKT-04; registered arms in §70.17. Prerequisite WPs: WP-M2-05. Plan sections: §26, §28, §54, §61.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-248 | 2 | EPIC production `refining-v1` packs and G-M3-MATDB after OPEN-OWN-02 and OPEN-OWN-04 | BD-100, BD-001, BD-242 | The emission child needs both owner ADR receipts (§69.2; lead ruling on D11). With either missing, isolated fixtures run and production is recorded Pending under the gate's fallback (no `refining-v1` pack ships). With both: G-M3-MATDB and the G-SUB-PACK production re-run on the pinned `xtask matdb-pack`: 100% of a frozen, nonempty eligible (redistribution-permitted) manifest set compiles, 2/2 byte-identical, with namespace, rights and first-consumer acceptance (FE-07, FE-23); internal fitted packs stay in FORL's own catalogue. Use §66's G-M3-MATDB denominator and production reruns. List E-3 exclusions by family. Print planned, eligible, compiled and consumer-qualified counts per family; an empty eligible set is scoped Pending, never a pass; an omitted eligible manifest fails; a family claim needs PK-9 (§54.8). With either ruling missing record scoped Pending. Produces G-M3-MATDB (§66.6 predicate). | gate |
| BD-249 | 3 | EPIC dual simplex repair on a measured miss; G-M3-SIMPLEX; KILL-M3-SOLVER *(conditional: measured-miss)* | BD-097, BD-129, BD-130 | Split on the BD-097 miss once BD-129 closes, or on the BD-130 latency miss, or on an observed M2 warm-start and SLP benchmark miss against an M3 budget frozen before its run (§26.5). If BD-097 passes, hold pending BD-130; both no-miss receipts, and no such observed miss, are required for NotTriggered. FE-18 allows execution while M2 is open. G-M3-SIMPLEX: 1e−7 against the offline HiGHS oracle, ≥ 5× warm-start speedup over the admitted cold backend (§66.6; cold Clarabel only if OPEN-OWN-17 admits it), and the exact-rational rank check through BD-129; a comparison against unadmitted Clarabel may run in scratch and is recorded separately, never as the gate. A measured G-M3-SIMPLEX failure fires KILL-M3-SOLVER and keeps the admitted M1 backend (Clarabel only if OPEN-OWN-17 admitted it). With both no-miss trigger receipts, record the conditional slice NotTriggered and retain the admitted backend as already qualified. Produces G-M3-SIMPLEX-P (§66.6 predicate), G-M3-SIMPLEX (§66.6 predicate). Decides KILL-M3-SOLVER (§67.2 trigger). | gate perf |
| BD-250 | 2 | G-SUB-OPT re-run at M3 with every admitted backend | BD-130, BD-242, BD-249 | Consumes BD-249's repair or NotTriggered disposition. For every backend proposed for production (`fsci-opt`, `fmine-lp`, `dual-simplex` if BD-249 built it, Clarabel only after OPEN-OWN-17 admits it): BD-130's frozen 100-case matrix (25 small, 25 degenerate/ill-scaled/infeasible, 50 synthetic) with 100/100 admissibility, no falsely certified hard constraint and the 10⁶x, x = 0 fixture reporting an open gap (§66.2; R3-cod_1-20); the latency target (p95 < 1 s on the medium monthly LP) recorded beside it as a readout, not as a G-SUB-OPT input (§64.2: one kind per gate); and backend-specific admission under §69.2 (OPEN-OWN-17 for Clarabel). A backend that fails gets a scoped refusal and stays out of production. Produces G-SUB-OPT:M3 (§66.2 predicate). | gate |
| BD-251 | 2 | EPIC continuous MX2 and MX3s; G-MKT-04 | BD-133, BD-173, BD-242 | MX3s per §28.9: a regional clearing LP whose scripted competitors are archetypes run to margin at declared capacity, with outages from `forl-events` draws on the shared index, CRN-paired, ≈ 0.1 s per simulated year at monthly clearing. `MX2Band.interior_slope` is required, continuous and strictly monotone in own volume and fitted from MX3s runs of the same region (§28.8, eq. 28.10); an absent, flat or non-monotone slope is a load error. X2 ↔ X3 band prices agree within $0.10/bbl on the battery's decision-relevant prices with scripted competitors at fixed volumes; Liveness: inject an MX2 slope that moves a decision-relevant price outside the $0.10/bbl band on a held-out volume. The independently MX3s-fitted honest band passes. Test load rejection separately for a missing, flat or non-monotone slope. Record BET-MKT-02 (§28.9): MX2 values isolated-market debottlenecks within 20% of MX3s; falsified at > 20% on ≥ 2 of 5 seeded regions. Produces G-MKT-04 (§66.6 predicate). | gate |

#### WP-M3-03 · Gym M3, surfaces, renewables (epic beads; BD-255/256/258 are optional public continuations and do not block BD-259; BD-254 is a required deliverable that is not an exit prerequisite, and no surface claims corpus search before it closes) (M3; Shakedown, Sightglass, Flange, Warrant, Pipestill)

Owner crates: forl-tui, forl-search-worker, forl-gymnasium; forl-unitops (renewables cards, §17). Gates: G-GYM-08,
G-SG-05 (three surfaces), G-WAR-06, BET-17; registered arms in §70.17. Prerequisite WPs: WP-M2-04, WP-M3-01, WP-M3-02.
Plan sections: §17, §36, §41, §44, §56.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-252 | 2 | EPIC `ModelConditional` gating; G-GYM-08 | BD-214, BD-242 | Planted model-form exploits flagged `model-conditional`; genuine winners stay robust; cost ≤ 10% of the campaign. Produces G-GYM-08 (§66.6 predicate). | gate |
| BD-253 | 3 | EPIC `forl-tui`; G-SG-05 across CLI, MCP and TUI | BD-196, BD-201 | Schemas and refusals diff-identical across three surfaces. A human can occupy a gym seat through the TUI (`Occupant::Human`, §41.6). Produces G-SG-05:M3 (§66.4 predicate). | gate |
| BD-333 | 1 | M3 Crosscheck and admitted-oracle readout | BD-246, BD-245, BD-251, BD-248, BD-250, BD-252, BD-253, BD-328 | Add vv-m3 rows. Re-run M3 §64.5 title/FA, nonlinear convergence, market, allocation and worker/receipt controls and the model-form final audit. Per promoted unit run §13.5. At M3 exit record the §56 admitted oracle result or Untested (oracle_unavailable), missing input and M4 test. Re-run the phase PD matrix. Produces G-VV-RG0-06:M3 (§64.5 predicate), G-VV-RG1-03:M3 (§64.5 predicate), G-VV-RG2-03:M3 (§64.5 predicate), G-VV-RG2-04:M3 (§64.5 predicate), G-VV-RG2-05:M3 (§64.5 predicate), G-VV-RG3-06:M3 (§64.5 predicate), G-VV-RG4-03:M3 (§64.5 predicate), G-VV-RG5-03:M3 (§64.5 predicate), G-VV-RGX-05:M3 (§64.5 predicate), G-SP-07:M3 (§66.4 predicate), G-SP-ADMIT:M3 (§66.9 predicate). | gate study |
| BD-254 | 3 | EPIC `forl-search-worker` island (frankensearch 0.8.0) | BD-045 | Corpus search for `ask`, `explain` and Gazette texts over `forl-wire` only. | e2e |
| BD-255 | 3 | EPIC `forl-gymnasium` annex (OPEN-GYM-03), behind KILL-GYM-RLREF | BD-241 | Annex workspace; no reverse edge into the core. | e2e |
| BD-256 | 3 | BET-17: contamination probe on disguised hindcasts | BD-239, BD-214 | Recognition > 50% for an agent class falsifies; affected batteries re-curated. | study |
| BD-257 | 3 | G-WAR-06 replay carry-over (BET-WAR-03) | BD-225, BD-242, BD-350 | Carry-over is tested on managed fixture grants replayed across versions; a real grant's carry-over comes into scope only once BD-286's production trust-root receipt exists. Failed carry-over → full re-earn per version, with E limited to sub-weekly classes. Carry the P-channel ruling from BD-350 separately from G-WAR-06’s version carry-over verdict. Produces G-WAR-06 (§66.6 predicate). | gate authority |
| BD-258 | 3 | EPIC inside-fence BTX/propylene and HEFA co-processing cards (P-20) | BD-120, BD-237 | Cards close C0; renewables staged after specialty. | e2e |

#### WP-M3-05 · Tracks A01, A02, A04, A06 and the A03 full set (ADR-029; observed) (M3; Sightglass, Retain, Slate, Crosscheck, Shakedown, Gantry)

Owner crates: forl-compile; forl-voi; forl-plan `rights-graph`; forl-vv and forl-baselines `challenge`; forl-lab full.
Gates: G-XT-01, G-XT-02, G-XT-03 (M3 arm), G-XT-04, G-XT-06. Prerequisite WPs: WP-M1-15, WP-M3-01, WP-M3-02. Plan
sections: §43.9, §11.9, §29.9, §36.9, §20.13.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-355 | 2 | `forl-compile` scaffold (E; ADR-029): one problem digest feeding formulation, schedule, cash, authority and card generators | BD-127, BD-128, BD-138, BD-123, BD-125, BD-158, BD-243, BD-354 | Builds on its declared deps only; the problem digest is canonical (§62.3) and each generator is a pure function of it. Liveness: an unchanged problem recompiles bitwise identically, and a planted generator that reads an input outside the digest fails the digest-coverage test. | e2e |
| BD-356 | 2 | `forl-voi` scaffold (E; ADR-029): experiment and fidelity decision records with true costs | BD-131, BD-148, BD-140, BD-127, BD-128, BD-354 | Experiment proposals carry their cost, delay and selection rule; `fs-voi` stays a dev parity oracle in `forl-vv`. Liveness: a planted proposal without a preregistered selection rule refuses; the honest proposal records one. A proposed real trial keeps its normal authorization path. | e2e |
| BD-358 | 2 | Track A01 first deliverable: the crude-receipt-and-blend workflow compiled from one digest (G-XT-01) | BD-355, BD-243 | DC-CRUDE with DC-TANK and DC-BLEND compile through BD-355 to the four outputs. Liveness (§66.10): a compiler that re-mints unaltered outputs or misses one affected output fails; an LP-profitable cargo with no ullage, or one breaching the cash (BD-243) or authority check, compiles to a refused plan with the binding passport; the honest feasible cargo compiles to all four outputs and passes a dry-run `AuthorizeAndReserve` in the gym lane. Observed at the M3 exit. Produces G-XT-01 (§66.10 predicate). | gate e2e |
| BD-359 | 2 | Track A02 first deliverable: a two-stage assay-and-operating trial between two similar fouling/yield models (G-XT-02) | BD-356, BD-159, BD-179 | BD-356 designs the trial on an exact small problem against passive learning, a fixed test menu and an oracle, charging BD-179's delays and costs. Liveness (§66.10): a designer ignoring lost production or the measurement delay, or reporting an unadjusted post-selection interval, fails; the oracle design passes and passive learning is not falsely beaten where optimal. Observed at the M3 exit. Produces G-XT-02 (§66.10 predicate). | gate study |
| BD-361 | 2 | Track A04 first deliverable: an option-value card for storage plus a flexible purchase contract (G-XT-04) | BD-127, BD-138, BD-243, BD-251, BD-123 | The card shows the exercise policy, cash requirement and value lost when each right is removed, valued consistently in the contract pricer, scheduler, treasury cash analysis and tank-capital comparison. Liveness (§66.10): FX-EDR-11 with storage saturated valued at 10 by a capacity-blind consumer, and a scheduler exercising before the filtration reveals the price, are both caught; the honest held private tank earns the 10 rent identically in all four. Observed at the M3 exit. Produces G-XT-04 (§66.10 predicate). | gate e2e |
| BD-363 | 2 | Track A06 first deliverable: the blinded challenge league rediscovers and shrinks planted defects (G-XT-06) | BD-209, BD-167, BD-169, BD-171, BD-086, BD-166, BD-298, BD-353 | Blinded search over BD-353's worlds rediscovers an element or enthalpy leak, the FX-EDR-07 exposure-score defect and the FX-EDR-08 reservation race, each shrunk to a fixture within the declared budget. Liveness (§66.10): each planted defect is found; the honest worlds, scorer and authority path yield zero INC0 flags; recall, false flags, cost and transfer are reported. Observed at the M3 exit. Produces G-XT-06 (§66.10 predicate). | gate study |
| BD-370 | 2 | Track A03 full protocol set (G-XT-03, M3 arm): CCR/MCR model cards and the remaining protocols | BD-354, BD-360, BD-138 | Extends BD-360's slice to the full §20.13 protocol set, with nonadditive CCR fixtures and repeatability and reproducibility per method. Liveness (§66.10): a CCR forced to the mass-weighted value and a biodiesel blend given an in-domain D4737 claim are both caught; the honest models keep every key distinct. Observed at the M3 exit. Produces G-XT-03:M3 (§66.10 predicate). | gate e2e |

#### WP-M3-04 · M3 exit (M3; Crosscheck)

Owner crates: —. Gates: M3 exit record (its beads depend on WP-M3-01, WP-M3-02 and WP-M3-03 directly; the reduced
prerequisite column shows M3-03, which depends on the other two; WP-M3-05's track producers are observed).
Prerequisite WPs: WP-M3-03. Plan sections: §70.8, §70.17.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-259 | 1 | M3 exit review | BD-242, BD-246, BD-245, BD-248, BD-250, BD-251, BD-252, BD-253, BD-257, BD-333, BD-298, BD-249 | Records the verdict of every required producer in the generated §70.17 M3 inventory (§70.2 rule 1). Amends the stage-2 M4 split in place against the recorded verdicts (re-scope, add a child at the next free k, or hold a child; never delete or recreate one) into beads of one week or less (§71.2 rule 5), the last child keeping the epic's acceptance (§72.2 rule 7). The children of record (BD-260.1–.4, BD-263.1–.3, BD-264.1–.4, BD-267.1–.4, BD-347.1–.2, BD-334.1–.3) keep their refs, so BD-036's re-import creates no duplicates. Publish G-SP-07's admitted-oracle or Untested readout and re-run the phase PD matrix. | gate human wip |

#### WP-M4-01 · Integrity, reliability and marked seasons (epic beads) (M4; Pipestill, Shakedown)

Owner crates: forl-integrity. Gates: FE-21 four checks, KILL-GYM-MARK; registered arms in §70.17. Prerequisite WPs:
WP-M3-04. Plan sections: §21, §25, §37.5.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-260 | 2 | EPIC `forl-integrity`: damage mechanisms, three-valued IOW, RBI with user-supplied API 581 tables (OPEN-OWN-04) | BD-142, BD-111, BD-259 | IW-01 mechanism cards; life estimates qualified at their own validity box. | e2e |
| BD-351 | 3 | Integrity term ablation on CVC rankings (§21.13) | BD-260, BD-191 | Freeze the seeded sulfur/TAN slates, the common CVC comparator and the minimum required fraction of ranking changes before viewing the replay. Compare the same slates with and without the qualified integrity term. Report the rank-change numerator and eligible denominator. Below the declared fraction fires. The same receipt proves the P* column is removed and the ledger remains available for Reliability. Unavailable qualified inputs keep the use Pending. Decides KILL-INTEG-PSTAR (§67.2 trigger). | gate study |
| BD-261 | 3 | FOIL-1 (turnaround deferral) joins batteries with reliability mechanics (FE-16) | BD-260, BD-167 | G-GYM-02/03 re-run with FOIL-1 on batteries whose levers include turnarounds. | e2e |
| BD-314 | 1 | IW-23 public reliability priors (§21): unit-class upset and outage base rates from ST-25, ST-21, ST-17/-18, FED-26 and GEO-09, with reviewed failure-mode classification | BD-348, BD-312, BD-146 | Each rate is `Reported`/`Transferred` with source, vintage and licence row (Tier C internal). "An emission event is not a failure": classification into failure modes is a reviewed step with two reviewers' agreement recorded. Liveness: a planted duplicate event (the same FIN/EPN and window reported twice) is deduplicated. Record source exposure denominators and censoring for each unit class; freeze held-out site/time partitions before scoring. Resolve NRC FED-26 through BD-348 before using the exposure priors. | ingest study |
| BD-315 | 1 | G-INTEG-06 upset and outage plausibility (M4) | BD-314, BD-260 | Freeze §66.9's unit-class evidence bands, exposure denominators and input/target split before running held-out simulated outages. Require the ×10 rate negative control to fail and the independently generated in-band control to pass. Report Internal; a miss keeps Reliability/turnaround claims ModelConditional and marked promotion closed. Produces G-INTEG-06 (§66.9 predicate). | gate study |
| BD-262 | 2 | Marked Reliability and Capital season qualification: the four checks (FE-21) | BD-260, BD-216, BD-165, BD-315 | Full-state marks; alternative-continuation test; G-GYM-04 TOST with CI ⊂ [−m, +m] on adverse-state strata with independent run-outs; IW-27 agreement. Rerun BD-216’s KILL-GYM-MARK decision for the newly admitted scopes. The kill fires after two failures of G-GYM-04 on agent-trained policies. Any missing FE-21 check separately keeps the marked claim withheld. G-INTEG-06 must pass before marked Reliability/turnaround claims; marked Capital depending on that truth requires the same receipt. Keep independent full-state, alternate-continuation, TOST and IW-27 checks. Produces MARKED-SEASON-CHECKS (§66.6 predicate). | gate study |

#### WP-M4-02 · Scheduling (epic beads) (M4; Slate, Gantry)

Owner crates: forl-plan `scheduling`. Gates: G-M4-SCHED, KILL-M4-MILP; registered arms in §70.17. Prerequisite WPs:
WP-M3-04. Plan sections: §26, §66.6.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-263 | 3 | EPIC MILP crude, tank and blend scheduling; G-M4-SCHED | BD-127, BD-128, BD-123, BD-259 | Lee et al. Examples 1–4 optima reproduced, mass closure < 1e-9; a timeout on the 15-interval case fires KILL-M4-MILP (rolling heuristic with a certified LP gap; SCIP/HiGHS offline oracles only). Produces G-M4-SCHED (§66.6 predicate). Decides KILL-M4-MILP (§67.2 trigger). | gate perf |

#### WP-M4-03 · Revamp: capital and calibration (epic beads) (M4; Revamp, Retain)

Owner crates: forl-capital, forl-calib; forl-claim (registries); forl-render and forl-surface (forecast-consuming
surfaces). Gates: G-CAP-01, G-M4-CAP, G-M4-CALIB-MECH, G-M4-CALIB-CLAIM, BET-19; registered arms in §70.17.
Prerequisite WPs: WP-M4-01. Plan sections: §32, §38, §56, §66.6.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-323 | 2 | UA-FORL-28 RECONV review and W-4 receipt | BD-259, BD-285 | Owner records exact FS and FORL revisions, worker build/features, dependency closure, fixture and receipt digests, resource bounds, conformance/control results, and the ADR disposition per §56. Pending or failed qualification retains the L1/L2 path, which is still runnable. Produces W-4 (§66.6 predicate). | receipt human gate |
| BD-264 | 2 | EPIC `forl-capital`; M4 A1 workflow and dev-lane CapitalAllocator scores; M5 confirmation-battery scoring (FE-26); G-CAP-01; G-M4-CAP | BD-243, BD-133, BD-260, BD-262 | E065 decomposition closes on 20 seeded candidates; ≥ 5 historical capex/M&A hindcasts with temporal-cone certificates; the §32.3 $0/$20 non-anticipativity witness and an independent fresh-set policy replay (R3-cod_1-02); M&A verbs carry the C106 guard. Marked Capital scoring is promoted only on a pass of BD-262's four checks for the applicable battery; otherwise the registered raw-season path applies and the marked claim stays withheld. Freeze the G-M4-CAP historical set before the first run and use its 510 negative control. Route the M4 Capital workflow at A1 under FE-26 and keep ranked claims gated until the M5 qualification. Name Rodeo and Martinez (Come By Chance where admissible), Wynnewood reversion E077, an HC-27 idling or closure, and at least one M&A case under the frozen G-M4-CAP set. When G-M4-CAP passes, record M4 pilot `ScoreRow`s with `gate_eligible=false`. On failure keep the workflow unscored and withhold qualification. Only the M5 confirmation battery can qualify ranked claims. Record the Shapley shortlist job budget and measured usage for each attempt (§32.7). A second budget overrun fires KILL-CAP-01. Recompute the candidate with the declared ordered chain and nine-rotation order band and verify decomposition closure. Produces G-CAP-01 (§66.6 predicate), G-M4-CAP (§66.6 predicate). Decides KILL-CAP-01 (§67.2 trigger). | gate |
| BD-346 | 2 | Sealed regime-stratified Capital estimator and paired σ pilot | BD-264, BD-165, BD-164, BD-151 | By §37.8, on ≥20 paired seeded decision states use 100 sealed decision continuations per state at declared stratum weights. Measure between-seed SD and MC SE separately. An independent known-expectation case must pass its preregistered MC tolerance; realized minus integrated reconciles exactly to the realized regime residual, which is the windfall attribution column and never enters the ranked expected-`OwnerValue` contrast S (§37.8; FE-34). A planted regime-path leak fails G-SP-05. Register δ, α, N and power at activation; before a pass of power and FE-21 keep Capital unranked and unclaimed. At K=100, the TOY within-state SD of $1,583.1M would give $158.3M MC SE for independent continuations; the actual stratified SE uses the predeclared weights and within-stratum variances. Report the TOY 15 core-hours per epoch (100 continuations × 15 branch-years at 100 branch-years/core-hour). Compare measured σ_b to §32.8’s ten-state sizing sensitivities ($497.1M dev, $344.3M flagship), then use the preregistered power calculation and measured σ_b for activation. On G-M4-CAP Pass, record M4 dev `ScoreRow`s with `gate_eligible=false` for pilot evidence and M5 sizing. | gate study |
| BD-265 | 3 | G-M4-CALIB-MECH (mechanics arm): registration, resolution, proper scoring and the uncalibrated fallback (ADR-028) | BD-132, BD-196, BD-198, BD-199, BD-200 | An M4 exit item. Tests: registrations carry their timestamp token before resolution (OPEN-DEL-01 rule); resolution sources are pinned; the proper-score rules fixed at registration score every resolved forecast, and baseline-filled slots never enter author calibration (§10.4); distinct resolved prospective calendar quarters are counted (several forecasts on one quarter count once; hindcast quarters never count); every forecast-consuming surface (cards, CLI, MCP, reports) shows §66.6's named `uncalibrated` fallback while the claim arm (BD-287) is open. The surface arm runs on the installed producers BD-196, BD-198, BD-199 and BD-200 (EDR DL-03); removing an installed forecast-rendering surface leaves the arm incomplete, never passed against a stand-in. Liveness: a hindcast quarter offered as prospective is refused, and a surface fixture that omits the label fails. Produces G-M4-CALIB-MECH (§66.6 predicate). | forecast gate |
| BD-287 | 3 | G-M4-CALIB-CLAIM (calibration-claim arm): quarterly re-test (ADR-028) *(exempt: forecast)* | BD-265 | Re-tested every quarter on the unit fixed by lead ruling R4-13 (§10.6): the resolved forecast interval per (family, version, lead class), clustered by calendar quarter. The cluster-robust sequential interval under a declared `SamplingModel` (either a cluster bootstrap over quarters or a cluster-level confidence sequence; FE-36, §10.6; EDR F-01) is chosen and frozen before any coverage is observed; the design effect n_eff = n / (1 + (m̄ − 1) ρ̂) with ρ̂ at its dev-lane upper 90% bound is a planning sizing diagnostic only and never enters the interval. A scope passes only with ≥ 24 distinct resolved prospective quarters and that interval for 80% coverage wholly inside [0.72, 0.88]; otherwise it stays open. Each readout records the hits, n, the planning n_eff and the quarter count per scope, and the next review date, as a scoped `GateRunRef` per quarter; an earlier quarter's run never discharges a later one (EDR DL-04). Baseline-filled slots never enter author calibration (§10.4). Until it passes, forecasts keep `uncalibrated` and every forecast-consuming surface says so; on a pass it promotes automatically through a recorded `forl-claims.json` update (§65). Calibration is never asserted from fewer quarters. No phase exit depends on this bead: about eight quarters resolve by M4 (ADR-018, ADR-028). Produces G-M4-CALIB-CLAIM (§66.6 predicate). | forecast gate |
| BD-266 | 3 | BET-19 offline L3 or MTHS test with M4 and M5 readouts | BD-155, BD-259 | Before the M4 readout freeze the unit and case list, the reference direction and the precision rule; a sub-margin or wrong-direction flip earns no credit (§3). At M4 run an admitted §56 oracle on a frozen pair and record ranking, margin and pin evidence. At M5 use §3 for the disposition. Each readout is a separate scoped `GateRunRef` (M4 and M5); the M4 digest never discharges the M5 readout (EDR DL-04). With no test record `Untested (oracle_unavailable)`, missing evidence and next readout in the owner packet. | study |

#### WP-M4-04 · People and the turnaround studio (epic beads) (M4; Shadow Refinery)

Owner crates: forl-workforce; forl-world `workforce`; forl-plan `scheduling`; forl-integrity; forl-archetype (read as
data for G-TA-02). Gates: ADR-023 first slice; G-TA-01, G-TA-02. Prerequisite WPs: WP-M4-01, WP-M4-02. Plan sections:
§21.11, §23.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-267 | 3 | EPIC `forl-workforce`: crews, shift patterns, fatigue rules after API RP 755 [U clause], contractors, turnaround surge, approver capacity (ADR-023) | BD-060, BD-032, BD-046, BD-259, BD-140 | Fatigue rules are cards with sources; approver capacity feeds the human budget. The last child carries §23: the §23.4 RP 755 checks are hard constraints on every `psm_sensitive` position (shift ≤ 14 h; work-set ≤ 92 h Normal, 105 h straight days, ≤ 182 h Outage; ≥ 34 h off in Outage and Normal, increased to ≥ 46 h for a Normal work-set with at least four night shifts; call-outs count toward the limits); a breach without `HA-HOURS-EXCEPTION` refuses 409 and missing or expired competence refuses 410 (§23.8); persons are pseudonymous tokens and fatigue estimates never leave the restricted lane (INV-WF-02/03). These are the inputs BD-334 runs as G-WF-01..03. Decide KILL-WF-01 (§23.11): rank the M4 dev-battery turnaround and maintenance candidates with and without workforce coupling; the last child decides the maintenance half on its frozen `StudyDecl` (which also declares the turnaround candidate manifest) and records only NotFired or Pending; the turnaround half and any Fired are in BD-347's M4-scoped completion record (§23.11, §70.17), and on Fired `forl-workforce` stays a capacity-and-compliance checker [U: seed-noise band]. Freeze the seed-noise band before replay and separate the workforce checks from the coupling decision. If the band or paired rankings are missing, keep the coupling decision Pending and withhold coupling claims. Decides KILL-WF-01 (§67.2 trigger). | e2e |
| BD-347 | 3 | IW-08 turnaround studio known answers and planned-outage realism | BD-260, BD-263, BD-267, BD-146, BD-315 | Run G-TA-01’s RCPSP, independent duration, market window, Δ_max and RP 755 cases with their oracle and refusal receipts. Check both shift directions and the first disqualifying step using the absolute change in expected PV of failure cost on the StudyDecl barrel basis. Re-express the same hazard in another time unit and require the same result. Test G-TA-02 on held-out PADD troughs and a uniform-timing negative control. Apply §66’s fallback: studio stays ModelledUncalibrated, with no scored DC-CAT-TA-TIME activation or timing claim on the applicable miss. For the timing lever, require both known-answer and realism arms before activation. Re-run §44.3’s class-content fixture with live maintenance schemas, simulated principals and the exact work-order due date. Produces G-TA-01 (§66.6 predicate), G-TA-02 (§66.6 predicate). | gate refusal |

#### WP-M4-06 · Tracks A07, A08, A11 and the A09 atlas (ADR-029; observed) (M4; Retain, Shakedown, Netback, Gantry)

Owner crates: forl-voi `fidelity`; forl-gym and forl-arena `coordination`; forl-contract and forl-lab `qualification`;
forl-calib `transfer-atlas`. Gates: G-XT-07, G-XT-08, G-XT-09 (atlas arm), G-XT-11. Prerequisite WPs: WP-M2-06,
WP-M3-05, WP-M4-03, WP-M4-04. Plan sections: §25, §35.13, §29.10, §8.8.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-364 | 3 | Track A07 first deliverable: a decision-sensitive fidelity selector and an exact-policy continuation benchmark (G-XT-07) | BD-356, BD-302, BD-163 | The selector sometimes escalates rungs admitted by BD-302 and keeps hard feasibility and decision ranking within registered bounds against always-cheap and always-expensive at equal resources, with evidence capture on. Liveness (§66.10): a faster selector with an uncounted bias, or one that changes a ranking outside the bound, fails; the exact continuation on the small benchmark is matched. Observed at the M4 exit. Produces G-XT-07 (§66.10 predicate). | gate perf study |
| BD-365 | 3 | Track A08 first deliverable: centralized versus local procurement and planner/scheduler handoff protocols at matched resources (G-XT-08) | BD-247, BD-180, BD-183, BD-184, BD-171, BD-218, BD-267 | Paired, seed-clustered seasons under a frozen `StudyDecl` with identical seats, budgets, `ComputeEntitlement`, schemas and authority (715 on mismatch), on ≥ 2 independent world families. Liveness (§66.10): a silently larger wake budget is refused at the manifest check and a sealed-future-derate passport is caught by G-GYM-06; the identical-protocol placebo gives exactly zero and BET-13's tank-heel delay is detected with the correct sign. Observed at the M4 exit. Produces G-XT-08 (§66.10 predicate). | gate study |
| BD-368 | 3 | Track A11 first deliverable: a specialty product with two customer specs, a delayed trial and a backup source (G-XT-11) | BD-236, BD-370, BD-138, BD-123 | Built on BD-236's specialty archetypes with `Claim<MethodObservable>` data from BD-370 read by BD-138 (no contract → lab edge); the customer response law runs in `forl-world` as a consumer. Liveness (§66.10): an unqualified refinery selling everything at the top premium refuses (`customer_qualification_missing`) and a name-only premium earns nothing; after the trial and approval the qualified premium is reachable. Observed at the M4 exit. Produces G-XT-11 (§66.10 predicate). | gate e2e |
| BD-371 | 3 | Track A09 transfer atlas (G-XT-09, atlas arm) | BD-366, BD-265, BD-046 | Extends BD-366's certificate to the atlas of `TransferValidation` records by subject world, validation scope and claim kind, scored with BD-265's mechanics. Liveness (§66.10): an expired validation used for a qualified claim refuses (`transfer_validation_expired`); the honest current record admits it. Observed at the M4 exit. Produces G-XT-09:M4 (§66.10 predicate). | gate e2e |

#### WP-M4-05 · M4 exit (M4; Crosscheck)

Owner crates: —. Gates: M4 exit record; registered arms in §70.17. Prerequisite WPs: WP-M4-03, WP-M4-04. Plan
sections: §70.9, §70.17.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-334 | 2 | M4 integrity/workforce, FOIL-1 and the 8/8 planted-defect matrix | BD-260, BD-267, BD-261, BD-262, BD-263, BD-266, BD-298 | Add vv-m4 rows. Run §66.9's mechanism, threshold, posterior, FOIL-1, mark and crew/fatigue controls, checking the ported capacity boundary against GB-B4-2. Run all eight §64.6 PDs with honest twins and admit ORC-15 and HCW3 only by their predicates. Missing or surviving PDs fail the matrix; scoped claim failures keep their own named dispositions. The RGV-02 HCW3 arm uses the declared inputs and targets, a temporal cone and a negative control. A fit-only result remains staged. Apply G-INTEG-05 to every published or ranked marked Reliability policy and every score attached as gym_evidence, with a negative case for disagreement. Authority promotion is adjudicated under §45. Produces G-INTEG-01 (§66.9 predicate), G-INTEG-02:M4 (§66.9 predicate), G-INTEG-03 (§66.9 predicate), G-INTEG-05 (§66.9 predicate), G-HSE-05 (§66.9 predicate), G-WF-01 (§66.9 predicate), G-WF-02 (§66.9 predicate), G-WF-03 (§66.9 predicate), G-WF-04:M4 (§66.9 predicate), G-PS-08:M4 (§66.9 predicate), G-VV-RGX-01:M4 (§64.5 predicate), G-VV-RG2-02:M4 (§64.5 predicate), G-VV-RG2-05:M4 (§64.5 predicate), G-VV-RGV-02:M4 (§64.5 predicate), G-SP-ADMIT:M4 (§66.9 predicate), PD-07 (§64.6 predicate). | gate study |
| BD-268 | 1 | M4 exit review | BD-259, BD-262, BD-263, BD-264, BD-265, BD-267, BD-261, BD-266, BD-334, BD-315, BD-323, BD-298, BD-347, BD-346 | Records every required M4 producer in the §70.17 inventory, including G-M4-CALIB-MECH (BD-265) and BET-19's M4 readout (BD-266); G-M4-CALIB-CLAIM (BD-287) is observed and recorded with its quarter count, never blocking (ADR-028). M5 epics are split into beads against the recorded verdicts, in place (re-scope, add a child at the next free k, or hold a child; never delete or recreate one), the last child keeping the epic's acceptance (§72.2 rule 7). The PD matrix expands to 8/8; publish G-INTEG-06's disposition. | gate human wip |

#### WP-M5-01 · Whole company and regional market (epic beads) (M5; Shakedown, Revamp, Contango)

Owner crates: forl-world `multi-site`, `regional-market`; forl-capital `scored`; forl-market (regional-market kernel).
Gates: G-M5-W2 (BET-20), KILL-GYM-SEAT, G-M5-MARKET, KILL-GYM-W3, G-M5-ADOPT and KILL-M5-SCALE (BD-335); registered
arms in §70.17. Prerequisite WPs: WP-M4-05. Plan sections: §33, §39, §47.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-335 | 2 | G-M5-ADOPT and KILL-M5-SCALE shared adoption denominator | BD-001, BD-268 | Deduplicate distinct signed deployment sites with a recorded G-M2P gate run and separately count eligible institutional/research teams. Run the §66.6 pass and scoped bands and §67.2 trigger. Verify cases (3,0) and (0,5) pass, (2,4) takes the scoped band without firing, and (1,2) fires and takes the registered fallback. Produces G-M5-ADOPT (§66.6 predicate). Decides KILL-M5-SCALE (§67.2 trigger). | gate human |
| BD-269 | 3 | EPIC W2 company board: `multi-site`; capital `scored` in batteries (FE-26); BET-20; KILL-GYM-SEAT | BD-264, BD-247, BD-263, BD-267, BD-268, BD-346 | Apply G-M5-W2: on a registered fresh block compare the qualified W2 whole-company cast to integrated BL-LP at the MDE and §37.7 acceptance. The disjoint W2 dev pilot fixes δ, σ_paired, effective α, paired cluster count N, token budget and ≥.90 power (§39.5); 715 withholds the claim if infeasible. The unscored all-agent arm records survival and verdicts. If the full cast fails within two versions, agent seats stay advisory; a narrowed claim uses a registered mixed cast against integrated BL-LP as a whole-company cast on a fresh block. Use BD-247 to compare the same seat across two reference casts of equal BL-LP-relative value. Record both rank bands and the matching cast values. Any rank-band move fires KILL-GYM-SEAT and permits only whole-company scoring. Keep a missing swap Pending, with the seat claim held. The score binds the activation mask (agent or reference policy per seat and lever); the all-agent arm is its own record; an all-lever claim needs a powered confirmation under the all-agent mask (§6.2). Produces G-M5-W2 (§66.6 predicate). Decides KILL-GYM-SEAT (§67.2 trigger). | gate study |
| BD-270 | 2 | EPIC MX3L behind KILL-GYM-W3: conduct diagnostics, tenant taint walls, `deployable = false` (P-22); G-M5-MARKET | BD-251, BD-048, BD-268 | Before any MX3L result enters a ranking, decide KILL-GYM-W3 (§39.3; §28.9): Kendall τ in exact rationals between the agent rankings against two disjoint frozen opponent pools, with top-set stability; τ ≥ 0.8 records NotFired; τ < 0.8 records Fired, W3 results become `pool-conditional` and exploratory and leave the leaderboard, and KILL-MKT-03 fires with it (MX3 exploratory. Capital uses MX2 under §67.2). Liveness: a planted cast whose order reverses between the pools fires the kill and identical order in the honest control does not fire. Trading verbs carry CME Tag 50 and firm-wide aggregation (C098); closure-spike hindcasts reproduce with 0 arbitrage leaks; G-MKT-05 no-free-lunch probes and G-MKT-07 conduct diagnostics pass, with §47.6's planted collusive and honest controls on every MX3L battery version. Produces G-M5-MARKET (§66.6 predicate). Decides KILL-GYM-W3 (§67.2 trigger). Decides KILL-MKT-03 (§67.2 trigger). | gate |
| BD-336 | 2 | M5 market admissibility and planted-defect rerun | BD-270, BD-334, BD-284 | Run G-MKT-05 on the M5 kernel and G-MKT-07 with its G-WAR-07 planted collusive foil and honest competitive control on every MX3L battery version. Rerun the admitted PDs, adding vv-m5 rows only for installed slices. Re-run the RIN-timing search along with the other G-MKT-05 controls. Include the OPEN-MKT-09 flat discounted default when that regime is still in force. Produces G-MKT-05:M5 (§66.5 predicate), G-MKT-07 (§66.9 predicate), G-WAR-07 (§66.9 predicate). | gate study |

#### WP-M5-02 · Dispatch by ruling and authority at scale (epic beads) (M5; Warrant)

Owner crates: forl-dispatch-{etrm-file, nomination-file, lims-req, cmms-req}; forl-warrantd features. Gates:
G-M5-AUTH, BET-14b; registered arms in §70.17. Prerequisite WPs: WP-M2-03, WP-M5-01. Plan sections: §44.3, §46, §58.7.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-271 | 3 | EPIC file adapters as `forl-warrantd` features, only by owner ruling (OPEN-OWN-01, OPEN-OWN-13) *(conditional: owner-ruling)* | BD-223, BD-001, BD-268, BD-286 | The package capability stays dormant. Activation also requires BD-286's production ceremony receipt, and a passing G-M5-AUTH routed-configuration matrix in BD-273 before any route is enabled; G-WAR-07 is G-MKT-07's liveness arm (§47.6), not an adapter gate. Tests: allowed effects on approved fixtures carry their token and digest; a wrong token or digest is refused. | authority |
| BD-272 | 3 | BET-14b on the post-M2 pilot write lane: DC-LAB via LIMS, DC-SCHED as schedule-of-record, DC-WO and DC-DQ CMMS requests (FE-13) *(conditional: pilot-write-lane)* | BD-271, BD-234 | Activates only on a recorded, affirmative signed pilot write-lane clearance under OPEN-OWN-01 option (c) and an OT/cyber review (DR-X5-14); absent clearance is recorded as a scoped inactive lane. Test DC-LAB via LIMS, DC-SCHED as schedule-of-record, and each of DC-WO and DC-DQ via `cmms-req` separately against the admitted authority and applicability evidence; no A3/A4 outside FORL's ledger before M5. | authority study |
| BD-273 | 2 | G-M5-AUTH on null dispatch and on each routed configuration | BD-223, BD-270 | Runs the default null-dispatch matrix: 0 unauthorized effects and 0 wall breaches across 1,000 LabRuntime DPOR seeds (seeds 0..999, §58.7), with positive controls and planted violations recorded. Liveness (§66.6): effects are prepared through `check()` and dispatched to the null adapter; for each `check()` step of §44.3 (309 → 406) a mutant with that step removed must fail that step's local proof obligation or check-evidence contract; an integrated unauthorized-effect witness is required only for a mutant adjudicated non-redundant under a controlled harness, and equivalent or redundant mutants are adjudicated independently and kept in the denominator report (EDR DL-05). Planted: two independent checks on one restricted effect, where removing either is caught locally while the survivor still blocks the effect, and removing both fails the integrated gate. Each run is a scoped `GateRunRef` per routed configuration; the closed null-dispatch run never qualifies a later adapter (EDR DL-04). Any optional BD-271 build gets its own matrix, mutants included, before that build's routes are enabled. Every routed configuration passes BD-223’s KILL-WAR-E incident-to-suspension control before routes are enabled. Produces G-M5-AUTH (§66.6 predicate). | gate authority |

#### WP-M5-04 · Tracks A05 and A12 (ADR-029; observed) (M5; Revamp, Treasury, Pipestill)

Owner crates: forl-synth; forl-treasury, forl-capital and forl-flowsheet `frontier`. Gates: G-XT-05, G-XT-12.
Prerequisite WPs: WP-M3-05, WP-M5-01. Plan sections: §32.9, §33.7.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-357 | 3 | `forl-synth` scaffold (E; ADR-029): a constrained superstructure with construction stages and outage windows | BD-120, BD-111, BD-264, BD-260, BD-356, BD-354 | Candidates carry a material and energy model, an executable implementation and outage schedule, domain-qualified evidence and an `OwnerValue` calculation with uncertainty. Liveness: a planted candidate using a unit outside its qualified domain refuses; the honest in-domain candidate is scored. | e2e |
| BD-362 | 3 | Track A05 first deliverable: two-stage heat/H₂/tankage revamp synthesis against manual candidates (G-XT-05) | BD-357, BD-264 | On an enumerable superstructure BD-357 recovers the known optimum or a checked gap, scored by BD-264's (32.1). Liveness (§66.10): an unqualified identity, free steam or cooling water, and non-overlapping tie-in windows each earn no value; the honest manual candidate is recovered with the same `OwnerValue`. Observed at the M5 exit. Produces G-XT-05 (§66.10 predicate). | gate e2e |
| BD-369 | 3 | Track A12 first deliverable: a two-site utility and liquidity disruption study with a parent-value card (G-XT-12) | BD-269, BD-243, BD-264, BD-120 | A common power or cooling-water shock on BD-269's two sites with equal-resource policy comparisons. Liveness (§66.10): steam or H₂ without its conditions, independent draws of a shared outage, trapped $30M counted toward the parent's obligation, and a failing parent-value card are each caught; the honest frontier points stay feasible when executed. Observed at the M5 exit. Produces G-XT-12 (§66.10 predicate). | gate study |

#### WP-M5-03 · M5 exit (M5; Crosscheck)

Owner crates: —. Gates: M5 exit record, recording KILL-M5-SCALE (decided by BD-335). Prerequisite WPs: WP-M5-02. Plan
sections: §70.10, §70.17.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-274 | 1 | M5 exit review recording the KILL-M5-SCALE decision (decided by BD-335) | BD-268, BD-269, BD-270, BD-273, BD-266, BD-335, BD-336, BD-298, BD-334 | Records BET-19's M5 readout (BD-266) and carries its disposition into M6. G-M5-ADOPT uses the §66.6 Pass and scoped bands; BD-335 decides KILL-M5-SCALE on the §67.2 below-band trigger (single site plus regional benchmark), and this exit records that decision. Owner-ruled dispatch (BD-271, BD-272) is observed, never blocking. G-M5-ADOPT and KILL-M5-SCALE use the deployment-site/team register and the scoped band in §66.6/§67.2. Amends the stage-2 M6 split in place against the recorded verdicts (re-scope, add a child at the next free k, or hold a child; never delete or recreate one) into beads of one week or less (§71.2 rule 5), the last child keeping the epic's acceptance (§72.2 rule 7); the children of record (BD-275.1–.4, BD-276.1–.4, BD-277.1–.3) keep their refs. Re-run the 8/8 PD matrix. | gate human wip |

#### WP-M6-01 · Calibrate-down and the twin of record (epic beads) (M6; Flange, Pipestill, Crosscheck)

Owner crates: forl-fsim-worker `l3-physics`; forl-unitops L2/L3 rungs. Gates: G-M6-CALDOWN, G-M6-REPLAY, G-M6-EXT,
KILL-M6-L3; registered arms in §70.17. Prerequisite WPs: WP-M5-03. Plan sections: §13, §56, §62.7, §66.6.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-275 | 3 | EPIC per-unit L2/L3 admission and the optional `l3-physics` worker | BD-099, BD-266, BD-274, BD-323 | Binds the FD-14 worker receipt to a pinned FS revision and the owner's record that RECONV is met against a UA-FORL ask stating the condition (Part VIII, fail-closed; [U]). Until both exist, qualifying offline oracles stay calibration-only and the calibrated L1/L2 path runs. Each admitted unit (inside-out columns, 5–10-lump FCC and the other §16.2.8 L2/L3 models) passes its ADR-019 oracle and closure cases. W-4 requires the owner's UA-FORL-28 RECONV receipt at the exact pins (§56). Preserve M6 qualification and per-unit closure. | e2e gate |
| BD-276 | 3 | EPIC calibrate-down with decision-oriented surrogate gating (C127); G-M6-CALDOWN; KILL-M6-L3 | BD-275 | Run §13.7 steps 1–6: DOE over the §15.3 library inside each card's validity box; L2/L3 targets with receipts; constrained WLS fit with structural element closure; decision-oriented acceptance (step 4): on the frozen benchmark the calibrated L1 recovers the L3 optimum over operating modes and crude-pair orderings with no phantom optima, and fit RMSE never admits. Liveness: a planted surrogate with low fit RMSE and a phantom optimum is refused; an honest calibrated card passes. L3 → L1 error < 1.5% at the B1 speed target [U: neither §13.7, §16.2.9 nor §66.6 defines the quantity, its norm or the speed target; seek a ruling at the M5-exit split (BD-274). Until ruled, this arm stays Pending under its registered disposition]. A failed model stays outside scored paths. KILL-M6-L3 needs a passing calibrated L1/L2 fallback receipt. Use BD-275’s measured latency, supported validity domain and closure/replay receipts against the preregistered L3 admission limits for this unit. Leave the decision Pending while evidence or limits are missing and withhold L3 authority. If too slow or fragile under the admitted limits, fire and prove the calibrated L1/L2 fallback. Retain L3 for offline oracles. Produces G-M6-CALDOWN (§66.6 predicate). Decides KILL-M6-L3 (§67.2 trigger). | gate |
| BD-277 | 4 | EPIC index-1 DAE lane | BD-120, BD-274 | Refusals 941–943 on unsupported index, inconsistent initial conditions and singular algebra (§60.9). | e2e refusal |
| BD-278 | 3 | G-M6-REPLAY | BD-207, BD-210, BD-274, BD-276, BD-277 | Freeze the §66.6 replay matrix before execution. Identify each distinct qualified configuration by stack lock, catalogue, calendars, execution profile, scope and exact target. Name the accepted L3 or L1/L2 scope and the DAE disposition. Resolve each historical receipt against its own pins under §62.7 (mismatch refuses 901 or 915). Compare C0 money and mass byte for byte across eligible targets, and C1 trajectories byte for byte at equal `HostScope`. Record C3 tolerances as separate evidence. An altered C0 money byte fails, C1 scope widening refuses 605 and the honest cross-version matrix passes. If the eligible matrix has fewer than two distinct versions or a check fails, keep the earlier qualified version frozen and withhold the cross-version claim. Produces G-M6-REPLAY (§66.6 predicate), G-SUB-REPLAY:M6 (§66.6 predicate). | gate |
| BD-337 | 3 | M6 DAE, oracle and benchmark readout | BD-277, BD-276, BD-278, BD-334 | Run §64.5's DAE consistent-init, topology and singular cases; execute admitted L2/L3 ORC subcases including G-PS-06 and plan-surrogate optima plus an honest comparison. Append vv-m6 claim rows per installed slice. Rerun the eight PDs and withhold higher-rung claims on refused or scoped configurations. Produces G-VV-RG1-04 (§64.5 predicate), G-VV-RG2-05:M6 (§64.5 predicate), G-PS-06:M6 (§66.9 predicate), G-PLAN-SURR:M6 (§66.9 predicate), G-SP-ADMIT:M6 (§66.9 predicate). | gate study |
| BD-279 | 3 | G-M6-EXT | BD-207, BD-215, BD-278 | ≥ 1 external agent certified offline by `forl-verify` against the admitted M6 arena configuration (confirmation lane independent of the M2-PUBLIC leaderboard) (§66.6); the verifier and bundle evidence are recorded, and a tampered control bundle is rejected (607). Produces G-M6-EXT (§66.6 predicate). | gate |

#### WP-M6-02 · M6 exit (M6; Crosscheck)

Owner crates: —. Gates: M6 exit record. Prerequisite WPs: WP-M6-01. Plan sections: §70.11, §70.17.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-288 | 1 | M6 exit review | BD-274, BD-275, BD-276, BD-277, BD-278, BD-279, BD-337, BD-298, BD-334 | Records G-M6-CALDOWN, G-M6-REPLAY, G-M6-EXT and the admitted DAE lane with their evidence (§70.17 inventory), the qualified configurations, and the watch-list, WIP and owner-packet readouts. Where KILL-M6-L3 fired, its calibrated L1/L2 fallback receipt is attached. Re-run the 8/8 PD matrix. | gate human wip |

```text
DRAFTER NOTES — D14, plan_parts/14_partXI.md (Part XI §70–§72)

Generation. The bead tables, the WP prerequisite column, counts, graph facts, the §70.17 exit inventories and the
§72.2 trigger table are generated from a bead list by a script that refuses unknown dependencies, duplicate keys or
ids, forward references, backward-phase edges, unknown bead references and an acceptance that requires a non-ancestor.
BD ids are pinned in the source and never renumbered. Result: 377 beads, 1265 edges, 52 WPs, 18 roots, longest chain 54.

Conflicts and how they were resolved.
1. B5 §7.1 hard phase lock (REF-507) vs FE-04/DR-23: lock retired; WIP budget (§70.2) implemented as an amendment of
   B7's G-VV-RGR-08 rather than a new guard id. BET-18 per FE-29: kill = > 14-day deadlock; > 25% = warning.
2. Meta §6 OPEN-OWN-17 default "admit Clarabel at M0 Commit 1" vs FE-17: FE-17 wins. Spike in scratch; production
   manifests cannot link Clarabel until ruled (BD-025, BD-128). KILL-M3-SOLVER's "Clarabel permanent" (B5, meta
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
- BD-001..BD-377.
- INT-FS-001 is withdrawn (round 1, R1-cod_1-01): the FS leaf closure is BD-028's receipt, not a gate id.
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
