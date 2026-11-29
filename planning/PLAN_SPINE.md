# PLAN SPINE — binding brief for drafting COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md

Lead operator: Claude Code session, 2026-11-27. This file is **binding** on every drafter. If a source contradicts it,
follow this file and record the conflict in your `DRAFTER NOTES` block (§10).

## 1. Deliverable and voice

- **Target.** `/Users/jemanuel/projects/franken_oil_refining/COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md`, a sibling
  of the FrankenSim, FrankenMining, FrankenAccounting and FrankenChemistry plans. FrankenMining
  (`~/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md`, 9,496 lines) is the worked
  example for depth, tone and structure; FrankenChemistry
  (`~/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`) is the most recent sibling.
- **Name.** FrankenOilRefining (short form **FORL**). Crates `forl-*` (R1 ADR-001; OPEN-OWN-02 pending).
- **Audience.** A fresh implementing agent, or an expert refiner, who has read none of the planning artifacts. The
  plan must be **self-contained**:
  - explain every concept the first time it appears, including refining terms (a reader may know software and not
    refining, or refining and not software);
  - give the reason for every architectural choice;
  - never say "see B3" in place of content.
- **Provenance.** Cite in brackets after the claim, for example "(DR-X4-7; C054; E070)". Pointers, not substitutes.
  - B1–B7, X1–X7, ADJ: Brenner passes, cross-exams, adjudications (`planning/brenner/analyses/`).
  - DR-X<n>-<k> / DR-I-*: adjudication rows. **DR-01..DR-30**: meta disagreement register rows.
  - LC-n: lead checks in the register. INT-cc<n>-<k>: ADJ integration settlements.
  - C###: audited MOR claims (cite the status when it matters: VER / PART / HYP). E###: MOR_CASE evidence.
  - IW-##: idea-wizard ideas. ADR-###: decision records. FE-*: fresh-eyes audit findings (§9).
  - R1..R6 research reports are cited as **RR1..RR6** (to avoid clashing with "R1" the reconciliation).
- **Labels.** Bold, at the start of a claim or row:
  - **FACT**: verified, cited;
  - **DESIGN**: decided here;
  - **HYPOTHESIS**: testable, not yet tested;
  - **TARGET**: a measurable goal, calibrated later;
  - **OPEN**: unresolved; always with a fail-closed default;
  - **TOY**: a number from a toy model or probe, not decision grade;
  - **[U]**: unverified external statement.
- **Style.**
  - FrankenSim house style: dense, concrete, tables where they carry structure, short declarative sentences.
  - No marketing, no filler, no restating of the brief, no praise of the design.
  - Wrap prose at about 118 characters.
  - `code` for crate, type, field, file and verb names.
  - **WK0 and M0–M6 are phases defined by their exit gates, never months** (ADR-018 gives the indicative calendar).
  - Numbers carry units and a source. $/bbl figures say which barrel (crude charge unless stated).

## 2. The thesis in five sentences (all parts must be consistent with this)

1. FrankenOilRefining is a bottom-up simulation system and **gym** for every management decision in oil refining —
   crude choice to capital allocation, unit targets to turnarounds, contracts to compliance — built in pure Rust on
   asupersync, the franken suite, FrankenSim and franken_accounting, so that AI agents can run whole refining
   companies end to end and be measured honestly while doing it.
2. **Bottom-up means ledger-up**: every reported physical quantity (a flow, inventory or transfer) decomposes into
   exact integer element-amount ledger entries over a versioned, attributed 5 °C boiling basis (forecasts, prices,
   scores and other decision outputs carry typed evidence instead; R4-cod_1-19, lead ruling R4-G1 LQ-2); unit physics climbs a per-unit fidelity ladder (L0 vectors → L1
   kernels → L2 rigorous → L3 offline molecular/kinetic) that earns authority per unit and per decision; sealed L1
   truth drives a world the agents cannot see, and the agent-visible planner model is fitted from observations of it.
3. The refinery value incumbent tools leave on the table sits mostly in **couplings across owners and decision clocks**
   (shadow prices, stale or unshared constraints, degradation state), so the gym scores whole policies by **realizable owner value** (expected discounted after-tax distributable cash
   to the parent under the declared mandate and risk limits; exposure, luck and windfalls are attribution columns,
   never deleted value; FE-34) on paired seasons against cached reference policies and planted Goodhart foils, with requirements deciding acceptance before
   any value is read and every number carrying its evidence lane.
4. Inside the gym, autonomy is total — every seat from crude trader to capital allocator can be an agent, and a whole
   synthetic company can run with no human in the loop; in a real company the human act moves up from approving
   effects, to ratifying envelopes, to ratifying policies, without being removed, and FORL never writes to plant
   control (ISA-95 L0–L2) or any safety instrumented system.
5. Calendar time and data rot cannot be bought back, so archival of the public record, the prospective forecast
   ledger and pilot outreach start in week 0, and every later capability waits for the gate that can power it.

## 3. Owner intent vs session findings (critical framing)

The owner asked for (E001–E012): a complete bottom-up simulation system and gym for **all aspects** of refining
management, to make the most productive use and money of refining assets over the long term; the optimal
agent-intuitive, agent-ergonomic, agent-legible system for AI agents to **manage entire refining companies and assets
end to end autonomously** and unlock large performance gains; built on asupersync and the franken suite; leveraging
and **expanding** FrankenSim's materials database; with FrankenMining as the worked example; and with attention to
**free, detailed US and Canadian public data** from government, regulators and other entities (FERC, DOE/EIA, …).

The session found three tensions. The plan resolves each the same way chemistry did: **build the owner's full scope
as designed, gated roadmap work, and show the arithmetic that decides the order.** Never describe owner-requested
scope as dropped, out of scope, or deferred indefinitely. It is **gated**.

- **Bottom-up (ADR-019).** Molecules-in-the-loop and a whole-plant DAE were killed *as the simulation loop*
  (H-B1-B, H-B1-E). The plan still designs, in full, the molecular naphtha segment (`mths-n-v1`) at L2, L3 offline
  molecular/kinetic models as calibration and truth-stress sources, the index-1 DAE lane (M6), and the FrankenChemistry
  boundary for molecules. Each is a gated lane with an admission test; none sits on the M0–M1 critical path. State
  what would promote it (BET-01 falsifier) and what the owner can change (OPEN-OWN-15).
- **End-to-end autonomy (ADR-020).** In the gym: full autonomy for every seat and for whole companies (W1 single
  site, W2 multi-site company, W3 competitive market) is first-class scope, not a demo. In a real company: the human
  root of authority is a legal and safety fact for certification acts and safety layers (C084–C087, C099, C118), and
  a design choice for commercial classes (C088–C090, C110). The plan designs lanes A/E/P/G and the real-company path
  completely, ships every agent-eligible class at no more than A2 (agent prepares, named human approves; some classes —
  DC-APC, DC-MOC, DC-DEFER, DC-CAPEX — are capped at A1; DC-SIS has no agent path in either universe, the gym
  simulating trips as scored environment outcomes, and DC-REG has none in the Real universe, gym setpoints only, §46.2),
  and lets
  the owner choose how far the
  real-world lanes go (OPEN-OWN-01 options (a)–(d)). No plant-operations autonomy milestone is scheduled; dispatch
  adapters exist only behind an owner ruling. Show what each OPEN-OWN-01 option changes.
- **Massive performance gains (ADR-021).** Decision-capturable value for a 200 kb/d complex refinery is order
  10⁷–10⁸ $/yr, about $0.27–2.3/bbl (C064, **HYPOTHESIS**; the earlier $35–140M headline did not reproduce), with no
  decision clock holding a majority (C073, VER: ~25% hourly–daily, ~40% monthly, ~35% slower). The plan claims **no**
  improvement until the gym measures it on a powered, foil-qualified battery; it states which levers are powerable
  when (C072) and what the gym must resolve: policy differences of about $0.1–0.3/bbl with stated power, because
  vendor-claimed gains cluster at $0.25–0.50/bbl (C131, PART).
- **"Expand FrankenSim's materials database" (ADR-022).** Consume, never fork. FORL emits `forl-refining-v1-*` packs
  through FrankenSim's own pack path (after OPEN-OWN-02), files upstream asks (`UA-FORL-nn`) for everything FrankenSim
  must change, and designs the full refining materials catalogue (pseudo-components, assays, catalysts, materials of
  construction and corrosion data, property methods) as matdb-shaped data.

## 4. Fixed structure (section numbers are fixed so cross-references work)

| Part | Sections | Drafter | Lines |
|---|---|---|---|
| Header + PART 0 DOCUMENT CONTROL | 0.1 labels · 0.2 what "implemented" means · 0.3 stable ID prefixes (R1 §3) · 0.4 reading guide and the twelve most important sentences · 0.5 subsystem codenames (§5 below) · 0.6 how this plan was produced (Brenner, MOR, IW, research, reviews) · 0.7 plan hygiene: FrankenMining lessons (E030 tractability drift, E031 gate gaming) | D1 | 650 total with Part I |
| PART I THESIS | §1 What refinery management and its software get wrong, and what FrankenOilRefining is (incl. §1.x **coverage matrix**: every management domain in §8 → decisions, clocks, seats, decision classes, sections) · §2 Where the money is: value pools by decision clock and what the gym must resolve · §3 Bets with falsifiers · §4 Readers and their questions · §5 Goals, non-goals, anti-goals · §6 North-Star scenarios (before → after; include an agent-run synthetic company season) | D1 | |
| PART II THE EPISTEMIC CORE (Retain) | §7 The universal Claim, evidence classes and evidence lanes · §8 Admission and the no-laundering rules NL-1..8 · §9 Time and knowledge: the quad-temporal stamp, as-of, bitemporality, lookahead refusal · §10 The forecast and calibration ledger, incl. the prospective public ledger (IW-18) · §11 Refusals, unknowns and the value of information · §12 Imported claims: incumbent outputs, vendor figures, announcements (MOR D001) | D2 | 600 |
| PART III THE REFINERY, END TO END (I) | §13 The spine: ledger-up conservation, the L0–L3 ladder, calibrate-down (Pipestill architecture) · §14 Cutpoint: basis, components, `StreamState`, the C0 element ledger, attribute algebra · §15 Crude and feedstocks: assays, identity, contaminants (TAN, salts, metals, Cl), compatibility, the crude-valuation card (CVC) | D3 | 900 |
| PART III (II) | §16 Pipestill I: desalting, atmospheric and vacuum distillation, gas plant · §17 Pipestill II: conversion (FCC, hydrocracker, coker, visbreaker, SDA, reformer, isomerization, alkylation, polymerization; lubes and asphalt) · §18 Pipestill III: hydroprocessing, hydrogen (SMR/PSA, network), sulfur chain (amine, SWS, SRU, TGTU) · §19 Utilities, energy, flare and emissions physics (`forl-emissions`, ADR-023) | D4 | 900 |
| PART III (III) | §20 Gantry: tankage, blending, product quality and certification, oil movements, linefill, custody, docks, racks and terminals · §21 Plant state: catalysts, fouling, damage mechanisms (`forl-integrity`, IW-01), reliability, maintenance, RBI/IOW, turnarounds · §22 HSE and process safety as data (PSM, RP 754 events, permits, fenceline, water, waste, incidents) · §23 People: crews, shifts, fatigue, contractors, competence and human throughput (`forl-workforce`, ADR-023) | D5 | 900 |
| PART III (IV) | §24 Shadow Refinery: sealed worlds, truth, observation, the planner model, archetypes, what-if · §25 Clocks, events and the simulation loop · §26 Slate: planning, scheduling and optimization (`PlanCertificate`, solvers, independent checker) · §27 Tieout: closure, data reconciliation, yield and loss accounting, plan–plant gap attribution | D6 | 900 |
| PART IV THE WORLD OUTSIDE THE FENCE | §28 Contango: the market world MX0–MX3, factor kernel, IMP-1 · §29 Netback: contracts, counterparties, logistics (pipelines and FERC tariffs, marine/Jones Act, rail, truck) and obligations · §30 Gazette: regulation as bitemporal data (RFS/RINs/SRE, LCFS, Canada CFR, Tier 3/CARB specs, Title V, GHGRP, OBPS, OFAC) · §31 Treasury: books, inventory accounting (LIFO/LCM), hedging (ASC 815), credit, covenants, tax credits, the FA bridge · §32 Revamp: capital, turnarounds as capital, conversions (renewable diesel), decarbonization, closures, M&A · §33 The refining company: corporate seats, multi-site, strategy, competitors and conduct | D7 | 1000 |
| PART V THE GYM (Shakedown) | §34 The paired season as the atom; nesting · §35 Seats, moves, decision cards, standing orders, exception wakes, information purchases, handoffs · §36 Casts, foils and baselines · §37 Scoring: telescoping value, marks, requirements, pool typing (IW-06), mark-free check (IW-27) · §38 Statistics: `StudyDecl`, pairing, power, MDE, lever-specific power · §39 Season kinds, world tiers, curricula and whole-company seasons · §40 Arena: seal custody, confirmation, leaderboards, contamination, external agents, the RL annex | D8 | 1000 |
| PART VI THE AGENT SURFACE AND AUTHORITY (Sightglass, Warrant) | §41 Sightglass: the verb and question registry, clusters, projections (CLI/MCP/TUI/seats) · §42 Explanation: `why`, `why_not`, `what_binds`, `diff_plans`, `blame_gap`, constraint passports, sitrep · §43 The decision lifecycle and DecisionCards · §44 Warrant: human roots, lanes A/E/P/G, decision classes, legal bands, never-delegable acts · §45 Promotion, demotion, the OT boundary, MOC/PSSR · §46 Autonomy end to end: what agents run in the gym, and the staged path for a real company (each OPEN-OWN-01 option) · §47 Conduct, confidentiality and tenant walls | D9 | 900 |
| PART VII FENCELINE: PUBLIC DATA AND THE REFINERY ATLAS | §48 The free public record of US and Canadian refining: every agency and source family (FERC, DOE/EIA, EPA, OSHA, CSB, PHMSA, STB, SEC, CFTC, Census/USITC, state agencies such as CARB/TCEQ/BAAQMD; CER, ECCC/NPRI/GHGRP-Canada, StatCan, NRCan, provincial regulators), what each holds at what grain and cadence, licence, and what FORL uses it for · §49 Ingest, licence tiers, WK0 archival and vintages · §50 The crosswalk and the refinery atlas · §51 The archetype compiler · §52 Public products: D2 cards, hindcasts, the forecast ledger | D10 | 900 + App. I |
| PART VIII MATERIALS DATA AND FRANKENSIM (Flange) | §53 What FrankenSim and matdb supply today (checked) · §54 Extending matdb for refining: packs, `SpeciesToken`s, pseudo-components, assays, catalysts, materials of construction and corrosion, property methods; the pack emitter · §55 The thermo bridge and certified regions · §56 FrankenSim workers, heavy physics, upstream asks | D11 | 550 |
| PART IX SUBSTRATE, SUITE AND ENGINEERING (Piperack) | §57 Quantities, money and time · §58 asupersync: runtime, `Cx` ownership, regions, budgets, cancellation, LabRuntime · §59 Suite consumption and the foundation dependency ledger · §60 Workspace, crate map, layering and budgets · §61 Numerics, solvers and determinism classes C0–C4 · §62 Storage, CAS, receipts and replay · §63 Security, secrets and seal custody | D12 | 800 |
| PART X VERIFICATION, GATES, RISKS AND OPEN QUESTIONS (Crosscheck) | §64 The gauntlet RG0–RG5, RGV, RGX, RGR, RGO · §65 The claims registry `forl-claims.json` · §66 Gate register · §67 Kill criteria · §68 Risks and the pre-mortem · §69 Open questions and the owner-ruling packet | D13 | 800 |
| PART XI DELIVERY | §70 Phases WK0, M0–M6 (ships, gates, kills, fallbacks) · §71 Work packages · §72 The first beads (BD-001 …) with dependencies | D14 | 900 |
| APPENDICES | A Glossary (R1 §6, extended) · B Brenner verdict register · C Disagreement register (DR-01..30) · D Idea wizard 30 → 5 → 15 · E MOR fold-in · F Mathematics compendium · G Upstream asks and the foundation dependency ledger · H Evidence register index · I Public data source catalogue (D10) · J Worked economics · K Prior art and the "already answered" watch list · L Lessons from FrankenMining | D15 (I by D10) | 900 |

Section numbering is fixed. Sub-numbering inside a section (§21.3, §21.4 …) is the drafter's.

## 5. Codenames (R1 §5; define them in §0.5; use them as section titles where they fit)

| Codename | Subsystem | Crates |
|---|---|---|
| **Piperack** | substrate | types, qty, registry, runtime, store |
| **Retain** | epistemic core | claim, calib |
| **Cutpoint** | basis, assay, stream identity | basis, assay, stream |
| **Pipestill** | plant physics | unitops, flowsheet, thermo-bridge, integrity, emissions |
| **Gantry** | tankage, movements, custody, racks | tankage |
| **Shadow Refinery** (two words, always) | sealed worlds | clock, truth, observe, events, plannermodel, archetype, world, whatif, workforce |
| **Tieout** | closure and reconciliation | balance, recon |
| **Slate** | planning and optimization | plan, opt |
| **Contango** | market world | market, calib-market |
| **Netback** | contracts and counterparties | contract |
| **Gazette** | regulation (crate keeps the name `forl-rulebook`); renamed from R1's "Docket", which collides with franken_accounting's Docket subsystem (FA plan §9) — ADR-027 | rulebook |
| **Treasury** | books | ledger, treasury, fa-bridge |
| **Revamp** | capital | capital |
| **Fenceline** | public data | src, ingest, crosswalk, public, geo-sa |
| **Warrant** | authority | warrant, warrantd, signer, dispatch-\*, policy |
| **Sightglass** | agent surface | surface, render, cli, mcp, tui |
| **Shakedown** | gym | gym-contract, scenario, gym, marks, baselines, arena, gymnasium |
| **Crosscheck** | verification | vv, verify, conformance, xtask |
| **Flange** | upstream adapters | wire, matdb, fsim-worker, search-worker |

## 6. Binding decisions

- **Canonical sources** (all paths under `/Users/jemanuel/projects/franken_oil_refining/`):
  - Crate map, layering, ID scheme, refusal registry, key schema, codenames, glossary, ADR-001..017, OPEN-R1-01..16:
    `planning/brenner/analyses/R1_unified_crate_map_and_schema.md`.
  - Verdicts per PQ, design per PQ, build order, bets, owner packet, residual risks, plan requirements P-01..P-25:
    `planning/brenner/distillations/meta_synthesis.md`.
  - Disagreements: `planning/brenner/distillations/disagreement_register.md` (DR-01..30, LC-1..8).
  - Audited claims: `MOR_CLAIMS.jsonl` (137 claims, audited) and `MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md`.
    The report's N1–N3 are **not audited**; cite them as "MOR N1 (unaudited)" if at all.
  - Fresh-eyes amendments: §9 below (overrides R1 and meta where it speaks).
- **Lead ADRs** (continue R1's sequence):
  - **ADR-018 — Phases and calendar.** WK0 and M0–M6 are defined by exit gates. Indicative calendar for staffing only:
    WK0 = weeks 0–2; M0 ≈ months 0–2; M1 ≈ 2–6; M2/M2′ ≈ 6–12; M3 ≈ 12–18; M4 ≈ 18–24; M5 ≈ 24–30; M6 ≈ 30–36
    (meta §4 "honest reach"). Never write "month 3" as if it were a gate.
  - **ADR-019 — Full ladder as gated lanes** (§3). L0–L2 in the loop; L3, MTHS-at-L2 expansion and the DAE lane are
    designed in full and admitted per unit by evidence.
  - **ADR-020 — Autonomy framing** (§3). Gym lane G is first-class, all seats, all tiers. Real-company lanes follow
    OPEN-OWN-01, default (a). Never-delegable acts (`registries/human_acts.toml`) and the OT boundary are invariants,
    not defaults.
  - **ADR-021 — No unmeasured value claims** (§3). Value-at-stake (IW-06) is shown to agents as a prior and labelled
    HYPOTHESIS; it never justifies scope (P-23) and never appears as a result.
  - **ADR-022 — Consume, never fork.** FrankenSim, franken_accounting, franken_mining and every sibling are read-only
    to this program. Every change there is a `UA-FORL-nn` ask routed through the owner. Lifting code requires a
    recorded commit and provenance (e.g. `fmine-recon@a99a6eccb5`, which FD-15 pins in place of R1 ADR-011's
    `7ccdef62`: only a99a6ecc holds `bias.rs`, `identifiability.rs` and `certificate.rs`; §0.8, §59.3). Binding under
    `attribution = lead_default` until OPEN-OWN-15 rules (C023; §0.8).
  - **ADR-023 — Two crates added to R1's map.** `forl-emissions` (K; combustion, SMR, FCC regenerator, flare,
    fugitive and sulfur emissions from flowsheet state; feeds Gazette reporting and permit requirements; first slice
    M1 for CO₂ and SO₂) and `forl-workforce` (E; crews, shifts, fatigue rules after API RP 755, contractors and
    turnaround surge, competence records; first slice M4). Both obey R1's layer rule; D12 places them in the crate
    table. Any other new crate is a proposal in DRAFTER NOTES only.
  - **ADR-024 — Clock type name.** The time type is `SimTimeNs(i64)`, nanoseconds since the world epoch (R1 ADR-003
    resolution; meta PQ-1). `Tick` is a retired alias, kept in R1 §2's mapping. "Step" means one kernel advance.
  - **ADR-025 — Foil ids.** Active core FOIL-1..4 (INT-cc3-20); B7's degenerate-dual arbitrageur and phantom-enthalpy
    pumper become **FOIL-5** and **FOIL-6** in a separate defective-world lane; the IW-06 speculation foil is
    **FOIL-7**. No other numbering is used.
  - **ADR-026 — `StreamState` conserved columns.** Per DR-01/LC-1: element amounts (µmol; nmol for traces) are
    the conserved columns; defined-species amounts (µmol) are balanced state columns that change only through admitted
    reaction extents (Δn = Nξ with A·N = 0; amended by FE-35, which also types attributed lumps and pseudocomponents); mass is derived in `i128` with pinned weights; there is no
    `mass_mg` conserved column. Freeze waits for the Rust 10⁵-step HT/SRU/FCC property test (the ADR-017 lock; §0.8).
  - **ADR-027 — Gazette.** The regulation subsystem's codename is **Gazette** (where US and Canadian rules are
    published: the Federal Register, the Canada Gazette, state and provincial registers). "Docket" is retired because
    franken_accounting already names its evidence/provenance subsystem Docket; when the plan refers to FA's subsystem
    it writes "FA Docket". Supersedes R1 §5 and OPEN-R1-06.
  - **ADR-028 — Scoped calibration exit.** G-M4-CALIB's "≥ 24 resolved prospective quarters" cannot be met within
    M0–M6 on the ADR-018 calendar (about eight quarters resolve by M4 and twelve by M6; round-1 review R1-cod_1-05, Part XI OPEN-DEL-04).
    The gate is split: its *mechanics* arm (registration, resolution, proper scoring, the fallback path) is an M4 exit
    item; its *calibration claim* arm stays open, and until it passes every forecast-consuming surface uses §66.6's
    named uncalibrated fallback and says so. No phase exit hard-depends on the claim arm; the claim arm is re-tested
    each quarter and promotes automatically when it passes. Calibration is never asserted from fewer quarters. R4 ruling 13: the
    declared unit is the resolved forecast interval per (family, version, lead class), clustered by calendar quarter;
    the claim passes only when a preregistered cluster-robust sequential 95% interval for 80% coverage lies wholly
    inside [0.72, 0.88] (a quarter-level unit could never pass: Clopper–Pearson needs ≥ 105 units; §10.6, §66.6).
  - **ADR-029 — Expansion tracks A01–A12 (external deep review, cited `EDR <id>`, 2026-11-28; lead).** Twelve capability tracks join
    the plan as DESIGN, each with one home section, one owner crate, a first deliverable, an acceptance gate
    `G-XT-01..12` with a named fallback ("the track stays research"), and beads. **No track gate blocks an existing
    phase exit** (FE-04), except where a track carries a foundational repair, and then only the affected claim waits.
    Four crates are added to the map, each justified because no existing crate owns the responsibility:
    `forl-lab` (K; the method-faithful virtual laboratory, A03, first slice M1 for PH-07's method-specific
    observables), `forl-compile` (E; the decision compiler, A01, M3), `forl-voi` (E; experiment design and
    decision-sensitive fidelity allocation, A02 M3 and A07 M4) and `forl-synth` (E, Revamp; process and capital
    synthesis, A05, M5). The other tracks extend existing crates: A04 rights and real-options graph → `forl-plan`
    (M3); A06 challenge league → `forl-vv` + `forl-baselines` (M3); A08 coordination laboratory → `forl-gym` +
    `forl-arena` (M4); A09 transfer atlas and `DataFitnessCertificate` → `forl-claim` + `forl-calib` (certificate
    M2, atlas M4); A10 policy assurance and retirement → `forl-policy` + `forl-warrant` (M2-PILOT); A11 specialty
    qualification graph → `forl-contract` + `forl-lab` (M4); A12 value and resilience frontiers → `forl-treasury` +
    `forl-capital` + `forl-flowsheet` (M5). Supersedes ADR-023's "any other new crate is a proposal" for these four.
- **Owner-ruling IDs.** OPEN-OWN-01..19 are meta §6 items OPEN-OWN-1..19, in order, zero-padded, plus OPEN-OWN-20
  (U09) and OPEN-OWN-21 (OPEN-WAR-04) per FE-24. Each lists its R1 alias `OPEN-OWN-Unn` where one exists. Defaults are
  the meta defaults as amended by FE-17. Durable-output blockers: 02, 04, 15, 17, 18, 19 (FE-17).
- **Bets.** BET-01..18 are meta §5 BET-1..18, in order, with BET-14 split into BET-14a/14b (FE-13) and falsifiers
  amended by FE-18..FE-20 and FE-29. Add:
  - **BET-19 (bottom-up):** at least one L3 or MTHS lane passes per-unit admission (changes a crude-pair or mode
    ranking that the L1/L2 world gets wrong at > $0.25/bbl, confirmed on a frozen pair) by M4; falsifier: no tested lane
    makes a qualifying correction (toward the admitted oracle, > $0.25/bbl, on a frozen pair) by M5 → L3 stays
    calibration-only. The bet is scored on the lanes tested by M5; an incomplete lane set does not make it `Untested`
    (R4-cod_1-09; lead ruling R4-G1 LQ-1).
  - **BET-20 (end-to-end company):** a W2 whole-company agent cast beats the integrated BL-LP company cast on the M5
    battery at the declared MDE with zero requirement violations; falsifier: it does not within two battery versions
    → agent seats stay advisory in W2 and the claim narrows to the seats that do beat their casts. The narrowed claim
    is a registered mixed cast (agent seats where they beat their casts, BL-LP seats elsewhere) scored as a
    whole-company cast on a fresh block, never a single-seat board (R3-cc_C-07; lead ruling LQ-G-C-1).
- **Verification.** B7's tiers as R1 names them (G-VV-RG*). Two-directional liveness: a planted defect must fail and
  the honest version must pass. A fooled gate is INC0 for the program (ADR-008's severity names). Three verifiers, three trust roots (DR-17).
- **Toolchain.** `nightly-2026-08-31` (LC-4) with a week-1 compile receipt. One asupersync package id (=0.7.0) in the
  main workspace, proven in CI; version islands per R1 ADR-013.
- **Machine envelope.** Every job declares a budget (cores, memory, wall time) enforced by `forl-runtime`; retries are
  charged cumulatively. Big scratch lives on `$BUILD_SSD`/`$BIG_SCRATCH`; never hardcode a volume path.

## 7. Required elements every part must carry, where relevant

- A verdict or summary table at the top of each major section.
- The data model as Rust-like type sketches (sketches, not code), using R1's key schema names exactly.
- Invariants (INV-*), gates (G-*), kill criteria (KILL-*), refusals (`FORL-REF-nnn`) using R1's IDs.
- OPEN items, each with a fail-closed default.
- Failure modes and how they are detected.
- The decision classes (R1 `DecisionClassId`) and gym seats (R1 `SeatId` roles) the section serves.
- Which phase ships what (WK0, M0–M6), consistent with meta §4.
- How a refiner would recognise the thing (real-world grounding: units, typical magnitudes with sources, the
  industry practice it mirrors or departs from).

## 8. What "complete" must cover: every aspect of refining management

The owner asked for **all aspects**. The §1 coverage matrix must map each domain below to its decisions, clocks,
seats, decision classes, sections and phase. Parts III–VI must make each one concrete. A domain that is gated still
gets its data model, its decisions and its gate.

| Domain | Decisions that must be representable |
|---|---|
| Crude and feedstock supply | crude valuation and selection, term vs spot, tenders, cargo and pipeline arrivals, compatibility, intermediate purchases, opportunity crudes, sanctions screening |
| Planning | annual business plan and budget, monthly LP plan, crude and product slates, mode selection (max distillate / max gasoline), seasonal (RVP) transitions, backcasting and plan–actual review |
| Scheduling | crude receipts and tank allocation, unit run schedules, blend schedules, shipments and nominations, inventory targets |
| Unit operations | unit targets and severities, APC/RTO targets (advisory export only), energy and hydrogen balance, sulfur plant, utilities, shift handover, operating envelopes (IOW) |
| Blending and quality | recipes, giveaway, certification (CoA), lab and LIMS requests, off-spec handling, reblends |
| Oil movements and logistics | linefill, tank-to-tank, docks, racks, pipelines (FERC tariffs, nominations, prorationing), marine (charter, demurrage, Jones Act), rail, truck, exchanges |
| Commercial and trading | product sales channels (rack, branded, contract, spot, export), pricing formulas, hedging, RIN and LCFS credit trading, counterparty credit, inventory financing (S&O) |
| Reliability and maintenance | work orders, deferral, PM/PdM, inspections, RBI, corrosion and damage mechanisms, fouling, catalyst life and change-outs, spares, turnaround scope, timing and execution |
| HSE and process safety | PSM elements (PHA, MOC, PSSR, incident investigation), RP 754 events, flaring, fenceline monitoring, air permits (Title V, NSPS Ja, MACT CC), water (NPDES), waste (RCRA), spills, community |
| Energy and emissions | fuel gas balance, steam and power, purchased energy, CO₂/CH₄/N₂O inventories (GHGRP Subpart Y/C/P; Canada GHGRP, OBPS), carbon programs, CCS and low-carbon hydrogen options |
| People | staffing, shift patterns, fatigue limits, training and competence, contractors and turnaround surge, approver and reviewer capacity |
| Finance | margin capture, unit cost, inventory accounting (LIFO/LCM), hedge accounting, cash and working capital, credit lines and covenants, taxes and credits (e.g. 45Z [U]), insurance, the monthly close |
| Regulatory compliance | RFS obligations and SREs, LCFS and Canada CFR, fuel specifications (Tier 3, CARB, provincial), reporting (EIA, GHGRP, NPRI, TRI), export and sanctions rules |
| Capital and portfolio | sustaining capital, debottlenecks, revamps, renewable-diesel and co-processing conversions, decarbonization projects, idling and closure, acquisitions and divestitures |
| The company | multi-site optimization, supply and trading organization, corporate strategy, disclosure (SEC filings), competitor response under antitrust constraints |

## 9. Fresh-eyes amendments (FE-*)

Phase 7 fresh-eyes audits by non-Claude families (`planning/brenner/analyses/FE_cod1_R1_meta.md`,
`FE_agy1_meta.md`) may override R1 or meta. The lead lists accepted amendments here before drafting starts; if this
section says "pending", follow R1 and meta and flag any doubt in DRAFTER NOTES.

Status: **both audits accepted in full (FE-01..FE-33 below).** Where an amendment and R1/meta differ, the amendment
wins.

**From `FE_cod1_R1_meta.md` (4 CRITICAL, 7 HIGH, 1 MEDIUM; all accepted by the lead):**

- **FE-01 (CRIT, C0 and origins).** Conserved columns per ADR-026; measured or rounded mass is a view or an explicit
  residual, never a second conserved column; atom closure is enforced across every reaction's inputs and products.
  `OriginVec`: 8 is inline capacity only — every origin with share ≥ τ_ret is retained (spill to heap; an origin at
  exactly τ_ret is retained) or the state is refused; truncate once, after canonical n-ary aggregation. `IdealVol60`
  is an extensive, **non-conserved** account; true standard volume comes from a shrinkage/VCF rule and is never summed
  as if conserved.
- **FE-02 (HIGH, crate graph).** R1's graph (69 crates, 178 named edges) is acyclic and layer-clean, but five edges
  break milestone closure: M0 `forl-matdb` → M1 `forl-assay` (keep assay out of the M0 manifest slice) and M2
  `forl-warrantd` → the four M5 file adapters (late adapters are named features, enumerated per milestone). V&V dev
  edges are finite and phase-specific. R1 §1.1's layer table is normative. K is Cx-free (stricter than mining, whose
  K allows `Cx<cap::None>`). S0 registry code is bytes-in/typed-out; file loading lives in S1/V. What-if gets an
  actor-safe planner document; the `compile_fail` import test is necessary, not sufficient — add hidden-state
  twin-history tests across the RPC projection.
- **FE-03 (CRIT, gate prerequisites).** No gate may precede the slice it tests.
  - G-WAR-01/02 at M0 require minimal `forl-warrant` invariant tests and a minimal `forl-signer` key-custody proof
    at M0 (move those slices forward); the full signer ceremony stays later.
  - The M0 forecast ledger is **M0-FORECAST**: ≥ 10 timestamped, uncalibrated registrations; calibration scoring
    (`forl-calib`) arrives at M1.
  - Sightglass: M1 ships the CLI and a minimal MCP projection (move `forl-mcp`'s first slice to M1); what-if at M2;
    TUI at M3. G-SG-05 parity is staged by the surfaces installed at each phase.
  - One competence gate with two arms replaces G-ROBOT-01 / G-GYM-09 / G-SG-01 drift: gym arm ≥ 36 of 40 tasks with zero
    hard violations and zero out-of-class reads; surface arm ≥ 36 of 40 tasks across 6 roles. Each arm passes with
    P = 0.952 at 95% competence and 0.076 at 80% (lead ruling at EDR close; the old ≥ 18/20 passed an 80%-competent
    agent with P = 0.206).
  - A2 tokens are single-use and bound to one effect digest, atomically; gym approvals are a distinct type that cannot
    convert to a real authority proof.
  - Speed: GATE-SP-03's claim (≥ 300 hourly refinery-years per core-hour; 64 forks in ≤ 5 s on 8 cores) is held, not
    waived; the interim planning budget is 100; F-SPD (< 30) triggers a **scoped** fallback predicate (60-bin basis,
    4-hourly step) and every claim that needs the original threshold stays unclaimed.
- **FE-04 (CRIT, phase progression).** There is **no hard phase lock** (B5's REF-507 lock is retired, DR-23). The rule
  is the WIP budget: ≤ 15% of weekly closes on work ≥ 2 phases ahead, derived from crate ownership, with exemptions for
  outreach, archive, forecast and blind-vintage work. M2-Pilot and M2′-Public run in parallel when a pilot is signed;
  G-WAR-05 is conditional and covers FORL-ledger classes only. `p_pilot ≈ 0.85` is an elicited sensitivity crossover,
  not a probability estimate. GATE-M0-FIDELITY passes at ≥ 90% plus reader parity; < 80% blind, or two reviewers
  finding no lift, fires KILL-M0-1 (public delivery narrows to fixtures); 80–< 90% → repair and retest or a scoped
  transition. GATE-Q001 gets a separately declared **narrowed exit** for when fewer than three families can be powered
  (DR-11). Keep the placebo, a feasible comparator, the five BL casts and FOIL-1..4 at their scopes; a changed MDE is
  re-registered on fresh confirmation draws; Wave-1 hindcasts keep the input/target split and a negative control.
- **FE-05 (CRIT, gym keys and atom).** The paired and scored unit is the **season** (cluster by seed); period closes
  are telescoping audit records (R1 §4.10 is wrong to call the period the scored atom). Decision cards carry fixed
  per-task forecast slots with candidate-independent missingness. IW-06 pool columns and IW-27 `HorizonLaw` fields are
  reserved in the M1 `BatteryManifest`. `DesignId` = hash of the pre-execution manifest **without** seed commitments;
  commitments go into `BatteryId`; confirmation uses fresh, disjoint, server-held blocks. `WorldIndex` axes are
  specified: market shocks, crude lots, weather, demand, logistics (one alias for "carrier"), regulation,
  counterparty, macro (bucketed); equipment and instruments use life/sample indexes; endogenous prices are recomputed
  per branch. Tests: same-tick precedence, axis checks, required vintage on every sourced observation.
- **FE-06 (HIGH, refusals and grammar).** B5's reconciliation-identifiability refusal gets its own code (not 104,
  which is B1's bad basis map); `FORL_CATALOGUE_CHANGED` gets a row distinct from stale-anchor; wrong catalogue, wrong
  digest and missing input are distinct codes. Every row records owner, typed `fix`, class and exit. 607 is the sole
  offline-bundle mismatch; 811 vs 510/708 and 604→715 are proposals for D12/D13 to settle in DRAFTER NOTES. Exits
  follow mining where mining defines them (501→8, 502→6, 505→8, 506→5). ID grammar is per-kind productions with exact
  scoped aliases, so `G-VV-RG2-01`, `BET-GYM-01b` and `OPEN-C0BASIS-01` parse; GATE-Q001 gets a canonical gate row.
  **Never write bare D1/D2**: H-B5-D1 (LP parity) and H-B5-D2 (crude valuation) are hypothesis halves; the product is
  the **crude-valuation card (CVC; alias "D2")**, KILL-CVC (alias KILL-D2); B6's split is H-B6-D1 (formula contracts)
  and H-B6-D2 (scripted counterparties).
- **FE-07 (HIGH, material identity).** FrankenSim `MaterialStateId` is (chemistry, phase, process, revision), not a
  species token; FORL keeps `SpeciesToken` and material IDs separate. FS detects duplicate pack IDs within one ingest
  bundle or store; global uniqueness is FORL policy. After OPEN-OWN-02, FORL-qualified non-formula IDs for C4+ isomers
  (FS `C4H10` = n-butane) with a byte-equality collision guard. Reading existing FS IDs needs no prefix ruling.
  G-SUB-PACK at M0–M1 runs on existing or isolated fixture packs; namespace, rights, format and first-consumer
  acceptance re-run at the production milestone after OPEN-OWN-02.
- **FE-08 (HIGH, toolchain and replay).** Admitting `nightly-2026-08-31` requires the FS leaf build/test closure
  [U]; if it fails, FS leaves run behind a worker on FrankenSim's own nightly (an early, named fallback with its
  supported slices). Bind the admitted FS revision and list which of `fs-blake3`/`fs-ivl`/`fs-math` are direct deps.
  GATE-SP-08 runs at 1/2/4/8 workers. Host scope is recorded separately from worker/batch invariance; one-host
  perturbation never establishes cross-host replay; a result carries its weakest dependency's scope.
- **FE-09 (HIGH, rights).** Confidentiality and licence are **not** a linear lattice: carry tenant/wall sets and
  independent licence obligations, with monotone derivation and count/absence tests. Assay rights follow RR5 (ASY-04
  reference-only; direct vs derived restrictions). EIA-derived factors stay internal (DR-08, OPEN-R1-08) in Contango
  and in M1 market acceptance; public market-factor promotion uses Tier-A rights only, other public products publish
  under §49.3 rule 5, and every use needs an affirmative `UseGrant` (FE-37; R5-A lead answer).
- **FE-10 (HIGH, commercial ladder).** M2 credit/hedge/S&O gates cover formula and exposure **fixtures** only; M3
  brings accounting and title reconciliation (distinct owners in one tank; RIN eligibility and lifecycle fields beyond
  the lot key). M3 CFO/capital views and a two-site W2 are test slices behind a feature; scored capital needs M4
  integrity; scored multi-site is M5. G-FA stays a non-blocking prequalification at M1–M2 with its 3,000-entry budget
  until the workload is measured [U]; KILL-FA-1 exits to a local C0 ledger labelled "no FA certification". B6/X6
  numbers: −$38.20M/5 yr is a saved script result sensitive to tie-breaking (**TOY**); 0.915/0.593 is a single-regime
  anchor probe, not the M1 calibration. Per-family ECM coupling is provisional. Keep the predictive ADF and Day-clock
  mixed-frequency qualification; monthly Planning batteries may start first.
- **FE-11 (HIGH, verification).** `forl-verify` = digest chain + independently recomputable C0 checks, bound to a
  trusted scope (expected first/last indices, events, initial state, close witnesses), tested on omitted/fake/harmless
  cases before it claims completeness; audited hashing and codec deps are named beside the signature crate; three
  trust roots. Oracle subcases are phased (O-18 source-only at M0–M1, executable at G-THERMO); RGV is keyed to
  reconciliation/plausibility claims. **RGX-02(a) is not a mandatory blocker by default** (DR-07 OPEN): fixed foils
  and reproducible above-MDE failures block; extra search catches are measured (catches, cost, false positives) until
  BET-16 decides. KILL-VV-CEREMONY: < 50% green **at M1 exit**, or the LOC cap hit twice **in one milestone**.
- **FE-12 (MED, evidence).** MOR is final: 68 VERIFIED, 61 PARTIALLY_SUPPORTED, 5 HYPOTHESIS, 3 NON_MATERIAL, none
  pending — OPEN-R1-16 is closed; cite C### with status. The policy exclusion of real-plant autonomy cites C118 (PART)
  and E025, not C125. crates.io availability: 13 exact checks per primary prefix, historical. Codename collision sweep
  and Clarabel's default QDLDL are [U]: pin QDLDL explicitly and show it in G-OPT.

**From `FE_agy1_meta.md` (5 CRITICAL, 7 HIGH, 6 MEDIUM, 3 LOW; all accepted by the lead):**

- **FE-13 (CRIT, BET-14).** Split: **BET-14a** — FORL-ledger information classes (DC-FCST, DC-DQ kept in FORL's own
  ledger) are adoptable, tested at M2 (conditional) through G-WAR-05; **BET-14b** — external-write classes (DC-LAB
  via the LIMS conduit, DC-SCHED as schedule-of-record, DC-WO and DC-DQ's CMMS requests via `cmms-req`; R4-cc_J-04),
  tested only on the post-M2 pilot write lane, at or before M5,
  conditional on OPEN-OWN-01 and OT/cyber review (DR-X5-14). Fail-closed: no A3/A4 outside FORL's ledger before M5.
- **FE-14 (CRIT, legal controls).** `registries/human_acts.toml` and `decision_classes.toml` are jurisdiction-aware:
  - MOC/PSSR authorization is a **legal floor in California** (8 CCR 5189.1(n)(4)–(5): qualified personnel,
    appropriate methods, employee participation; C086 PART) and a DESIGN prudence floor under federal PSM
    (29 CFR 1910.119(l)). California promotions emit both statutory packages: MOOC under (t) **and** MOC under (n),
    with Major Change DMR/HCA ((n)(3)) and HF ((s)(5)) when a hazard is introduced or worsened; operator shutdown and
    employee stop-work rights ((q)(5)(A)) cannot be countermanded by any FORL effect (C099 VER, C100).
  - C085 (VER) in full: some acts admit **no delegation at all** (SEC Rule 13a-14 certifications; NI 52-109), and
    others require a verifiable human-to-human designee chain that checks the rule's conditions (40 CFR 70.2
    responsible official; 8 CCR 5189.1(t)(5); pipeline affidavits).
  - C098 (VER): trading effects carry CME Tag 50 per ATS, firm-wide position aggregation (17 CFR 150.2,
    150.4(a)(2) — one FORL policy running several accounts aggregates), bona fide hedge status; price-reporting
    submissions stay at L1 or are barred (17 CFR 180.1(a)(4); 16 CFR 317.3).
  - C106 (VER, with C105): M&A verbs carry a pre-closing ordinary-course guard (no acquirer direction of target
    operations; gun-jumping) and a clean-team wall.
  - C108 (VER): pipeline nominations check verified receipt capacity (gym verdict `air_barrels`), and DC-NOM splits
    into DC-NOM (agent-preparable nomination) and **DC-NOM-AFFIDAVIT** (Band B, officer/designee-sworn verification).
  - Canada: CSA Z767, E2 Regulations and provincial rows are **OPEN-WAR-04** (all [U]); Canadian sites run at A2 + P
    only until ruled (now OPEN-OWN-21).
- **FE-15 (CRIT, promotion steps).** Promotion of a decision class keeps B4 §6.4's **six separate steps**: (1) decision
  record — `n_eff ≥ n_req` (59 for SEV1, 299 for SEV2) with zero severe errors, a declared restart rule (DR-X5-6),
  as-prepared digest scoring in which human rejections and material edits count as candidate severe errors until
  adjudicated, and measured-state checks (weaker evidence → refusal `-206`) (DR-X5-9); (2) non-inferior regret — upper
  80% CI ≤ δ_class against the human and LP-plus-scripted baselines on paired as-known-at replays; (3) calibration —
  e-process at 1/α or n ≈ 300 resolved fixed-slot forecasts (DR-X5-4, DR-X3-13); (4) the gym precondition; (5) the
  approver OC curve over 200–300 salts (DR-X5-5); (6) DoA signature with segregation of duties. `RegimeBand` is defined
  on observable statistics only, never on latent market regimes (DR-X5-10). The P channel carries a ratification
  attention budget, salted policies, and a `ReplayReport` evidence class with its divergence fraction (DR-X5-12).
- **FE-16 (CRIT, foil scoping).** Foils are scoped to a battery's **active levers**. M1 W1 Planning batteries carry
  FOIL-2, FOIL-3, FOIL-4 and FOIL-7; FOIL-1 (turnaround deferral) joins at M4 with reliability/turnaround mechanics
  (DR-I-M3; X7 RGX-01). GATE-GYM-02/03 test the foils applicable to the battery. (Register §C gains the DR-I-M3 vs
  INT-cc3-20 conflict; D15 records it in Appendix C.)
- **FE-17 (CRIT, owner packet).** OPEN-OWN-11 offers only INV-WAR-12-admissible options: repair (a) (REV1 commercial
  classes capped at A2), repair (b) (up to A3 only with a proven veto-before-binding window), or one level lower for
  every SEV2 class; B4's unamended table is not an option (it fails INV-WAR-12 at load). **Durable-output blockers are
  OPEN-OWN-02, 04, 15, 17, 18 and 19**, each scoped to the artifacts it blocks (not 03). OPEN-OWN-17 is fail-closed:
  the M0 Clarabel spike runs in scratch/dev only; no production `Cargo.toml` links Clarabel until the owner rules;
  `fsci-opt` and `fmine-lp` are the fallbacks.
- **FE-18 (HIGH, BET-6).** Falsifier restored to ADJ_cc2 OPEN-4(b): median or mean > 100 ms per solve (365 solves
  > 36.5 s) pulls the dual simplex forward.
- **FE-19 (HIGH, BET-10).** Falsifier: loss > MDE **or** measured token ratio (including wake cascades, bursts and tool
  payloads) > 15% (X3).
- **FE-20 (HIGH, BET-15/16).** BET-15 uses X7's adopted amendment (DR-X7-18): reproducible incident classes caught
  through G-VV gates, mutant escapes per family and criticality, independent audit — not bead counts or an IID mutant
  rate. BET-16 adds an honest-control bound: zero false INC0 on honest controls.
- **FE-21 (HIGH, marks).** Marked Reliability and Capital seasons need **four** checks: full-state marks (DR-X3-4),
  the alternative-continuation test (DR-X3-5), GATE-GYM-04 TOST equivalence (CI ⊂ [−m, +m] on adverse-state strata
  with independent run-outs; DR-X3-7), and the IW-27 random-horizon check.
- **FE-22 (HIGH, Sightglass).** `what_binds` is a non-`ask` verb reachable while `ask` is flagged off, inside the
  ≤ 7-tools-per-cluster cap (merge or replace a tool in `explain` or `observe`); `warrant_show` appears once (drop
  the duplicate in `orient`).
- **FE-23 (HIGH, licence tiers and lanes).** Two distinct licence classes: `TierCInternalCalibrationOnly` (may enter
  internal fits; never packed or redistributed) and `ReferenceOnlyNoDerivedFit` (e.g. ASY-04; never fitted). Two
  distinct enums: `EvidenceLane` (which world: `PublicObserved`, `ArchetypeSimulated`, `SyntheticTruth`,
  `PilotObserved`) and `EventObservationClass` (how a real-site event is known: `ObservedRegulatorOrSatellite`,
  `ReportedDisclosure`, `InferredFromAggregates`), never merged (FE_agy1 F-23; Part II §8).
- **FE-24 (HIGH, owner packet completeness).** Add **OPEN-OWN-20** (U09: how gym realism is validated without private
  data — hindcasts against EIA/EPA/CER aggregates, DR examples, published cases; default: Wave-1/Wave-2 hindcasts with
  declared inputs vs scored outputs and a negative control, and no leaderboard claims realism beyond them) and
  **OPEN-OWN-21** (OPEN-WAR-04, Canadian governance; default A2 + P only). Every OPEN-OWN row lists its R1 alias
  (`OPEN-OWN-Unn`) where one exists. U04–U07 get explicit dispositions in §69 (U04 → ADR-013 version islands;
  U05 → BET-02/GATE-SP-03; U06 → BET-06/G-OPT/DR-05; U07 → BET-01/BET-19/ADR-019). Add a public-lane publication guard
  (C081, C109: dissemination and pooling create exposure the gym itself does not) to Part VII, and C127 (VER;
  decision-oriented surrogate gating against phantom optima) to §13 and §26 and to M6 calibrate-down.
- **FE-25 (MED, power).** State both: blending/giveaway needs about 0.7–1.7 refinery-years at dev .80/.05 and about
  1.30–3.26 at flagship .90/.01 (≈ 1.896× sample size on the unrounded dev range 0.688–1.720; assumed σ; TOY)
  (C072). R2 correction (LQ-R2G-1): the earlier 1.33–3.22 multiplied the rounded dev range.
- **FE-26 (MED, capital seat).** The CapitalAllocator seat arrives at M4 (`forl-capital`) and is scored on the dev lane
  in the Capital qualification pilot (recorded `ScoreRow`s, `gate_eligible=false`, no leaderboard or promotion claim);
  it is scored in confirmation batteries at M5; M3 has `forl-treasury` and the CFO/Controller seat (consistent with
  FE-10). R4 clarification (R4-cc_J-03): M4 = dev-lane scored, M5 = battery-scored.
- **FE-27 (MED, StreamState).** Inorganic salts are whole-stream trace accounts (DR-X4-5), not additive attributes;
  TAN is carried (R1 v0 dropped it); `PeriodId` is not the scored atom (FE-05).
- **FE-28 (MED, M1 truth set).** M1 L1 truth includes the offsites and utilities B1 lists: amine, SWS, SRU/TGTU, fuel
  gas, H₂, steam, flare, cooling water, wastewater. Reformer L2 = Smith P/N/A kinetics; HT L1 = lumped sulfur
  (DR-X4-14); single-hazard importance sampling with ex-ante ESS (DR-X4-18).
- **FE-29 (MED, BET-11/BET-18).** BET-11 falsifier: GATE-SG-03 fails once (BET-SG-1); fails twice → KILL-SG-Q.
  BET-18: the cap is ≤ 15% and the kill is a > 14-day deadlock on M0/M1 blockers; > 25% is a warning only (DR-X1-7).
- **FE-30 (MED, fs-qty reach).** Isolating `fs-qty` behind `forl-qty` keeps `forl-types` feature-free, but Cargo still
  compiles `fs-qty` transitively through `fs-evidence`, `fs-matdb`, `fs-thermochem` and `fs-vvreg` (57 FS crates depend
  on it); G-RESOLVE monitors this (qualifies DR-15/LC-2).
- **FE-31 (LOW, C0 status).** DR-01 is RESOLVED-pending-owner-ratification (OPEN-OWN-18). The "other/ash" column makes
  the universal width 8; a 200 kb/d site overflows `i64` hydrogen in ~7.24 years, so cumulative ledgers are `i128`.
- **FE-32 (LOW, γ erratum).** IW-27's γ is the per-period discount **factor** (γ = (1 + r_eff)^(−Δt) with Δt in years, or e^{−r_c·Δt} for a
  continuous rate; 1/(1 + r) only for a one-year period), never the rate
  r = WACC; IW and by_agy are wrong on this point.
- **FE-33 (LOW, revealed slate).** GATE-M1-REVEALED-SLATE and BET-09 control for transport (pipeline and Jones Act
  availability) as well as capacity and ownership/licence/OFAC (by_cod).

- **FE-34 (CRIT, owner-value objective; EDR CD-04, GA-07, CD-08, GA-12, PH-18).** Every battery declares its
  primary utility. For company and capital tasks it is **`OwnerValue`**: expected discounted after-tax distributable
  cash to the parent (or parent-equity value) under the declared mandate (`PositionMandate`) and risk constraints, with a full-state
  continuation mark. Narrow operations tasks declare their exact operating-cash subset. Exposure P&L (37.4), realized
  regime windfalls, forecast value, storage and timing, operations, financing and tax are **attribution columns**,
  never subtracted from the score. The old (37.5) `mean_pool_delta` survives only as the explicitly named secondary
  task `MarketNeutralSkill`, with a matched uninformed benchmark. Predictable components of the physical price process
  (seasonality, convenience yield, risk premia) are legitimate; the world defects are executable arbitrage the world
  fails to price (CD-11) and information leakage. Forecast and timing value is measured by matched ablations at equal
  mandate and risk. Luck is controlled by the paired CRN design and fresh confirmation, not by deleting exposure value.
  FOIL-7 becomes the information-free speculator: zero expected incremental `OwnerValue` against the matched
  uninformed benchmark, and refused on any mandate breach. Ownership boundaries are explicit: minority interests,
  taxes, restricted cash and contractual restrictions route value to its actual beneficiary (a $10M transfer to a
  60%-owned affiliate moves $4M to outside holders). Running service consequences (missed deliveries, emergency
  procurement, lost customers) are charged when they occur, not only through terminal potentials. BET-20 and every
  ranked comparison use `OwnerValue`. Fixtures: the 100 → 103 storage case (+2, never −1), the minority-interest
  transfer, an after-tax LIFO election, a mandated hedge that lowers expected cash but meets the risk objective.
- **FE-35 (CRIT, exact material semantics; EDR PH-01–03, C07–08).** Element amounts are conserved. Molecular species
  change only through admitted reaction extents: Δn = Nξ, with A·N = 0 verified independently for every admitted N.
  Components are typed `ComponentKind { DefinedSpecies, AttributedLump, Pseudocomponent, Unresolved }` in one
  canonical `ComponentLayout`. An attributed lump keeps unresolved atom amounts and never reaches a molecular or Gibbs
  adapter as though it were a molecule. Molecular realizability (a nonnegative composition satisfying formula, element
  and subaccount constraints) is a separate check from element closure. Apportionment is exact over a declared integer
  domain: canonical integer or rational weights, checked quotient and remainder, explicit overflow bounds and
  deterministic tie order, never f64 quotas (fixture: X = 2⁵⁴ − 1 split (½, ½) must total X). Verification of a
  supplied ledger is distinct from deterministic generation of it across architectures.
- **FE-36 (CRIT, qualification statistics; EDR GA-01–03, GA-14, C03–04; amends FE-15 step 1 and step 3).** No
  qualification may restart until a clean streak appears (true rate 1.1%: a clean 299-block has probability
  0.03661771, and at least one among 100 attempts 0.97601908). Each promotion uses either a preregistered terminal
  block with an explicit attempt and version error budget recorded in an `AttemptLedger`, or an anytime-valid
  confidence sequence over the full admissible history. A reset is a typed `ChangePointEvent` with alpha accounting,
  never the erasure of a failure. Dependence comes from a declared sampling model (independent, clustered or a
  defensible dependence bound); a lag-1 effective sample size never enters a zero-failure formula. An e-process that
  does not alarm is monitoring, not positive evidence; positive calibration needs confidence sets or equivalence
  bounds over decision-relevant strata. Every statistical gate declares its good rate p_good and unacceptable rate
  p_bad and prints P(pass) at both. Every predictive representation carries an exact `ScoringContract` (a finite
  quantile grid declares weights, interpolation and tails before it may claim CRPS), and bias correction uses
  family-specific links (no multiplicative correction on quantities that can be zero or negative).
- **FE-37 (HIGH, public observation and use rights; EDR CD-01–03, CD-13–14, CD-19).** Imports are receipts, not charge:
  public refinery series are explained by a stock-and-flow observation model (receipts, stocks, transfers, charge,
  timing, coverage). Vintages are typed `ObservedPayload` (immutable bytes as published) or `ReconstructedLatest`; a
  claim of historical availability needs the exact payload, and reconstructed history is exploratory only. Use rights
  are affirmative: a `UseGrant { tenant, source, vintage, actions ⊆ {Fetch, Retain, Analyze, Fit, RedistributeRaw,
  RedistributeDerived}, purpose, territory, expiry, conditions, evidence }` decides each action; `RightsLabel` stays
  the monotone output restriction. Unknown terms grant only quarantine capture (Fetch and Retain for rights review),
  never Analyze or Fit. Archetypes use a capability vector, not a precedence class; absence from a registry is not
  evidence of retirement. Corroboration counts independent observations, not duplicate provenance.
- **FE-38 (HIGH, sim-to-real and claim structure; EDR C01, C05, PH-26, A09).** Claims carry independent `SubjectWorld`,
  `EvidenceOriginSet`, `ClaimKind { Observation, Forecast, Counterfactual, ArithmeticIdentity, AdministrativeRecord }`
  and `ValidationScope`. A model trained on synthetic worlds reaches a real-site forecast only through a versioned
  `TransferValidation` (domain, held-out site evidence, discrepancy model, support limits, expiry); it creates a new
  modelled forecast and never relabels a synthetic observation. Expired transfer validation removes the admission and
  keeps the provenance.
- **FE-39 (HIGH, transactional authority and durability; EDR GA-04–06, GA-15, GA-21, C09).** Authorization has one
  linearization point, `AuthorizeAndReserve`, binding policy and stop epochs, capability validity, quantity and money
  reservations, outstanding and indeterminate actions, and the durable dispatch intent; an indeterminate action never
  releases its reservation. Review probes are a distinct `ProbeEffect` type in a separate signing domain with an inert
  sink: approving every defective probe produces no external effect. A ratified policy runs only under a current
  `DeploymentRecord` (target and configuration identity, deployment acknowledgement, lease, runtime guard status,
  retirement acknowledgement, fallback). Hard obligations travel on a durable acknowledged `ObligationQueue` with
  deadlines and overflow behavior, never only in the dollar-ranked sitrep. Diagnostics keep a restricted full audit
  receipt and a caller-visible projection. Persistence declares a physical durability order (CAS blob, file,
  directory, log acknowledgement) and consistent cuts across related logs.
- **FE-40 (HIGH, causal and identification claims; EDR GA-08, GA-09, GA-13, PH-09, PH-13, C02).** A current
  infeasibility certificate never proves historical unavoidability; "forced" losses need an `AvoidabilityWitness`
  over the earlier information set and admissible policy class. Dollar attribution needs a counterfactual intervention
  model; timestamps alone identify nothing, and a Shapley attribution defines every coalition's intervention.
  Identifiability reports observational-equivalence classes and whether unresolved alternatives change the decision
  (local Fisher rank is not global identification). Observed outcomes and counterfactual replay credit stay distinct.
  Sealed physical truth and reconciled accounting truth are different objects. The CSB catalogue supports mechanism
  discovery and challenge generation, never a calibrated occurrence denominator.
- **FE-41 (MED, delivery semantics; EDR DL-01–08, C13–14; amends FE-04's WIP measure).** WP edges are descriptive; any
  executable dependency is a typed receipt predicate (`AllOf`, `AnyOf`, `Observe`, `When`). A closed bead is not a
  current gate pass: a gate result is a `GateRunRef { gate, predicate digest, arm, scope, configuration digest, input
  receipts, window, revision }` (§66.1), and a fixture pass never certifies a later deployment. Integrated acceptance
  tests have their real producers as ancestors. Authority mutation gates adjudicate redundant and equivalent mutants
  instead of punishing defense in depth. Owner declarations match each bead's write set. The WIP budget measures
  active work allocation, not close counts.

## 10. Drafter rules

- Write only your output file `planning/plan_parts/<NN>_<part>.md` (path given in your prompt).
- Never edit sources. Never delete files. All repositories are read-only. No git operations.
- Read the sources named in your prompt; read large files in parts (`grep -n '^#'` first, then ranges); never read a
  file over 1 MiB whole. `MOR_CLAIMS.jsonl` rows can be pulled with `grep '"id": "C0NN"'` or `jq`.
- Do not invent facts, numbers, citations, statutes, standards clauses or licence terms. Unverified statements get
  **[U]**. A number you derive gets its derivation (inline or in Appendix F).
- Keep IDs exactly as R1 §3 and this spine define them. Never renumber an ID that R1, meta or this spine assigns.
  New IDs you mint must use R1's grammar and your section's area code, and be listed in DRAFTER NOTES.
- Start with the Part/section headings exactly as §4 gives them (`# PART <roman> — <TITLE>` for a part,
  `## <n>. <title>` for a section, `## Appendix <L> · <title>` for an appendix, under `# APPENDICES`). Only D1 writes
  the document title; only the first drafter of a Part writes its `# PART` heading (D3 for Part III; D4–D6 start at
  their first `##` section). Write the content, not a summary of it: data models, algorithms, equations, tables, worked examples.
- End your file with a fenced block headed `DRAFTER NOTES`: contradictions between sources, departures from this
  spine and why, new IDs minted, and cross-references to other sections you assumed. The lead strips it.
