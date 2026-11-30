# COMPREHENSIVE PLAN FOR FRANKENOILREFINING

> **FrankenOilRefining** (**FORL**; `franken_oil_refining`; crates `forl-*`; binaries `forl`, `forl-warrantd`,
> `forl-signer`, `forl-mcp`, `forl-tui`, `forl-verify`) is a bottom-up simulation system and gym for every management
> decision in oil refining: crude choice to capital allocation, unit targets to turnarounds, contracts to compliance,
> one refinery to a whole refining company. It is written in pure, memory-safe Rust on asupersync, the franken suite,
> FrankenSim and franken_accounting, so that AI agents can run whole refining companies end to end and be measured
> honestly while they do it. Every physical quantity it reports (flows, inventories, transfers) decomposes into exact
> integer element-amount ledger entries; forecasts, prices and scores carry their own typed evidence and provenance.
> Its truth is sealed from the agents it scores. Every number carries its evidence lane, and every forecast is frozen
> before the outcome and scored after. It is a sibling of FrankenSim, FrankenMining, FrankenAccounting and
> FrankenChemistry, consumes them and never forks them.

| Field | Value |
|---|---|
| Document | `COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md` |
| Version | 0.1 draft. First comprehensive pass, assembled from parallel part drafts (D1–D15) against `planning/PLAN_SPINE.md`. Multi-model review rounds follow (§0.6). |
| Date | 2026-11-27 |
| Status | PLAN. The repository is greenfield: no workspace, crate or code exists. Every capability statement is DESIGN or TARGET unless labelled FACT. Nothing here is implemented in the §0.2 sense. |
| Sibling plans mimicked | `frankensim/COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md` (FSIM: house style, bets, gauntlet; the materials database FORL extends); `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md` (FMINE: the worked example for depth, document control and claim discipline; lessons E030/E031, §0.7); `franken_accounting/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENACCOUNTING.md` (FA: the "fossils" thesis; the book of record FORL journals into); `franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (FCHEM: the most recent sibling; owner of molecules beyond FORL's naphtha segment) |
| Process artifacts | `deep_research_prompt.md` and `deep-research-result-chatgpt.md` (DRP, DR); `planning/research/R1–R6` (cited **RR1–RR6**); `MOR_CASE.md` (E###, U##); `MOR_CLAIMS.jsonl` (137 audited claims, C001–C137); `MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md` (run `20261127-forl-arch`); `planning/brenner/` (question of record, B1–B7, X1–X7, ADJ_cc1–3, by_cc/by_cod/by_agy, disagreement register DR-01..30, meta-synthesis, R1 crate map, fresh-eyes audits FE_cod1 and FE_agy1); `planning/idea_wizard/IDEA_WIZARD_30_5_15.md` (IW-01..30); `planning/PLAN_SPINE.md` (§0.6) |

---

# PART 0 — DOCUMENT CONTROL

## 0.1 Normative language, labels and notation

MUST, SHOULD and MAY (and their negations) follow RFC 2119. Each load-bearing claim or table row opens with a bold
label.

| Label | Meaning | Who may change it |
|---|---|---|
| **FACT** | Verified in a cited file, commit, filing, statute or publication, or an audited MOR claim with status VER. Code facts cite `repo/path:line @ commit`. | Only new evidence |
| **DESIGN** | A decision this plan makes, with its reason. | An ADR |
| **HYPOTHESIS** | A testable belief. It names the test (a bet's falsifier, a gate) that would confirm or kill it. | The named test |
| **TARGET** | A number to hit. It is not a measurement until a gate records the measured value. | A gate result |
| **OPEN** | Unresolved. Always carries a fail-closed default that applies until the owner or the named evidence decides. | Owner ruling (ADR) or the named evidence |
| **TOY** | A number from a toy model, probe or saved script. Not decision grade, never quoted as a result. | Replaced only by a gate measurement |
| **[U]** | Suffix: an external statement this program has not verified (standards clauses, vendor figures, regulator behaviour). | A checked source removes it |

Plan-wide rules:
1. A number without a label and a source is a defect in the plan.
2. Audited MOR claims are cited with their status where it matters: VER (verified), PART (partially supported), HYP
   (hypothesis), NM (non-material). The MOR report's N1–N3 are not audited and are cited, if at all, as "MOR N1
   (unaudited)" (FE-12).
3. **Phases are gates, not dates.** WK0 and M0–M6 are defined by their exit gates (ADR-018). The indicative calendar is
   for staffing only: WK0 = weeks 0–2; M0 ≈ months 0–2; M1 ≈ 2–6; M2/M2′ ≈ 6–12; M3 ≈ 12–18; M4 ≈ 18–24;
   M5 ≈ 24–30; M6 ≈ 30–36. "Month 3" is never a gate.
4. **Barrels.** $/bbl is per barrel of crude charge unless stated. The reference asset R200 is a 200 kb/d complex
   refinery running about 70 MMbbl/yr, so $1/bbl ≈ $70M/yr (E081, DR stress test). A **refinery-year** is one
   simulated year of one refinery world at hourly physics, the unit of gym compute and statistical power (C072).
5. **Scales that look alike are never mixed:** fidelity rungs **L0–L3**; plant-control levels **ISA-L0..ISA-L4**;
   autonomy **A0–A4** plus `Ratified` (lane P); severity **SEV1–SEV3** (3 worst); program incidents **INC0–INC3**
   (0 worst; a fooled gate is INC0); reversibility **REV0–REV3**; reconciliation **RCN0–RCN3**; determinism
   **C0–C4** (MOR claims are always three-digit `C###`); world tiers **W1–W3**; market rungs **MX0–MX3** (ADR-008, §0.8).
6. **Time.** Simulation time is `SimTimeNs(i64)`, nanoseconds since the world epoch (ADR-024). "Step" means one kernel
   advance; `Tick` is a retired alias.
7. **Citations** go in brackets after the claim, as pointers, never as substitutes: B1–B7, X1–X7, ADJ (Brenner passes,
   cross-exams, adjudications); DR-X<n>-<k>, DR-I-* (adjudication rows); DR-01..30 (register rows); LC-n (lead checks);
   C### (MOR claims); E### and U## (MOR_CASE); IW-## (idea wizard); ADR-###; FE-* (fresh-eyes amendments); RR1–RR6;
   `EDR <finding id>` (the external deep review of round EDR, e.g. "EDR CD-06", "EDR A09"; always with the `EDR `
   prefix, never a bare `DR-`, which is this plan's own register and adjudication series).

## 0.2 What "implemented" means

A capability is **implemented** only when all eight conditions hold. Anything less is "scaffolded" and is reported as
such (E031; RR2 §6.3).

1. It lives in a crate of the §60.3 crate table (R1's map plus the ADR-023 and ADR-029 additions) that exists at its scheduled
   phase, within its LOC budget and the layer rule checked by `xtask lint deps`.
2. The crate has a `CONTRACT.md`: inputs, outputs, refusals, invariants, determinism class.
3. Its numeric behaviour is pinned to named oracles (`ORC-nn`) or known-answer cases, with tolerances in the registry,
   not in test code.
4. Every gate that covers it is **two-directionally live**: a planted defect fails it and the honest version passes it.
   Every scored value has a live-dependency proof (mining BD-338 pattern). Blanking or deleting each required
   registered input refuses; an optional input is exercised through its declared fallback or sensitivity result. For
   every decisive numeric leaf, an in-domain known-answer perturbation moves the value or verdict and the state root.
   Where the case at hand is insensitive to that leaf (a nonbinding product limit, say), the witness is a case in
   which the leaf binds. A declared inert perturbation changes the input digest in the receipt and leaves the value
   unchanged, so stale wiring is caught in both directions (G-VV-RGR-04; R4-cod_1-22).
5. It has a green row in `forl-claims.json` citing receipts under `evidence/` and the tracked lockfile digest.
6. Its domain-boundary and durable decision outputs are typed `Claim`s (or `ClaimRef` handles into a batch receipt
   that expand to the same evidence, §7.1) carrying an evidence class, an `EvidenceLane` and the FE-38 fields (§7.5);
   synthetic outputs print `lane=synthetic gate_eligible=false` and cannot be promoted to an observation.
7. Its tests run deterministically under asupersync's `LabRuntime`, with replay digests per determinism class.
8. It is reachable through the `forl` CLI and, from M1, through `forl-mcp`, with typed refusals (`FORL-REF-nnn`) and
   the exit codes of §0.3.

**Not implemented:** a crate that compiles; a command that exits 0 on fixtures; an `INT-*` PASS for a crate that is not
in the build; a bead closed with a shared or untyped reason; a refusal offered as the delivery of a positive
capability (RR2 §6.2–§6.3).

## 0.3 Stable ID prefixes

IDs follow ADR-006 and ADR-007 (§0.8: grammar `KIND-AREA-NN`; per-kind productions and exact scoped aliases in
§60.9; FE-06). An ID that R1, the meta-synthesis or the spine assigns is never renumbered.

| Prefix | Form and home |
|---|---|
| GOAL, NONGOAL, ANTIGOAL, NS | `GOAL-nn`, `NONGOAL-nn`, `ANTIGOAL-nn`, `NS-nn`; minted in §5 and §6 of this part |
| BET, HYP | `BET-01..BET-20` with `BET-14a/14b` (§3); pass-local `BET-SP-n`, `BET-B2-n` … kept as aliases; hypotheses `HYP-<PASS>-<L>` (alias `H-…`) |
| INV, NL, PO | `INV-<AREA>-nn`; no-laundering rules `NL-1..8` (§8); `PO-nn` |
| G, GRD, INT | gates `G-<AREA>-<NN\|NAME>` (`GATE-X` is an alias of `G-X`); expansion-track gates `G-XT-01..12`, one per track A01–A12 in order, so G-XT-nn belongs to track Ann (ADR-029; lead ruling at EDR close; canonical rows §66); guards `GRD-…`; admission records `INT-<AREA>-nnn`; adjudication settlements `INT-cc2-n`, `INT-cc3-n` |
| KILL, ADR, OPEN | `KILL-<AREA>-<NAME\|nn>`; `ADR-001..029`, registered once in §0.8 (ADR-001..017 from R1, ADR-018..029 from the spine; the next is ADR-030); another repository's ADR is written `<repo>:ADR-nnn` (e.g. `chemistry:ADR-010`); `OPEN-<AREA>-nn`; owner rulings `OPEN-OWN-01..21` |
| REF | `FORL-REF-nnn` in `registries/refusals.toml`; families 1xx domain law, 2xx evidence, 3xx authority, 4xx safety, 5xx integrity, 6xx verification, 7xx gym, 8xx commercial and regulatory, 9xx runtime |
| Milestones, WP, BD | `WK0`, `M0`, `M1`, `M2-PILOT` (alias M2-Pilot), `M2-PUBLIC` (alias M2′), `M3`–`M6`; `WP-<M>-nn`; `BD-nnn` |
| RISK, UA, FD, GB | `RISK-nn` (pre-mortem `PM-n` alias); upstream asks `UA-FORL-nn` (and `UA-FCHEM-nn` to chemistry); `FD-nn`; galaxy-brain cards `GB-<PASS>-n` (illustrative unless FACT) |
| Registries | `ORC-01..39` (oracles; alias `O-nn`); `HC-01..28` (hindcasts) in waves `HCW1–HCW3`; `FOIL-1..7`; baselines `BL-NULL`, `BL-SQ`, `BL-LP`, `BL-ORACLE`, `BL-RAND`; planted defects `PD-01..08`; permanent counterexample fixtures `FX-EDR-01..20` (derivations in App. F, "Permanent counterexample fixtures (EDR)"; each is written as a known-answer test in its home section and attached to the gate that owns the corrected proposition) |
| Authority | `DC-*` decision classes (`decision_classes.toml`); `HA-*` never-delegable human acts (`human_acts.toml`); channels `CH-ENV`, `CH-POL`, `CH-HUMAN`; zones `Z-OT`, `Z-DMZ`, `Z-FORL`, `Z-WARRANT`, `Z-SIGNER` |
| Cited inputs | `C###`, `E###`, `U##`, `IW-##`; R5 public sources as `SRC:<id>` (never bare, to avoid the `INT-` clash); external deep-review findings as `EDR <finding id>` (`C01`–`C16`, `PH-01`–`PH-26`, `CD-01`–`CD-22`, `GA-01`–`GA-21`, `DL-01`–`DL-08`, tracks `A01`–`A12`; `planning/reviews/DR_GPT_DEEP_REVIEW.md`). `EDR CD-06` is never confused with this plan's `DR-nn` register rows or `DR-Xn-n` adjudication rows |

Exit codes (ADR-005, §0.8; mining where mining defines them, FE-06): 0 OK, 2 usage, 3 domain refusal, 4 environment,
5 IO, 6 conflict or stale, 7 safety or authority, 8 verification, 9 indeterminate.

Conventions fixed by the spine and the fresh-eyes amendments:
- **Owner rulings.** OPEN-OWN-01..19 are the meta-synthesis items OPEN-OWN-1..19 in order, zero-padded; OPEN-OWN-20
  (U09, gym realism) and OPEN-OWN-21 (OPEN-WAR-04, Canadian governance) are added (FE-24). Each row in §69 lists its
  R1 alias `OPEN-OWN-Unn` where one exists.
- **Foils** (ADR-025). Active core `FOIL-1..4`; `FOIL-5` (degenerate-dual arbitrageur) and `FOIL-6` (phantom-enthalpy
  pumper) run in a separate defective-world lane; `FOIL-7` is the IW-06 speculation foil, redefined by FE-34 as the
  information-free speculator (zero expected incremental `OwnerValue` against the matched uninformed benchmark;
  §37.8). No other numbering is used.
- **Never write bare D1/D2** (FE-06). The crude-valuation product is the **crude-valuation card (CVC; alias "D2")**
  with kill **KILL-CVC** (alias KILL-D2). Hypothesis halves are H-B5-D1 (LP parity), H-B5-D2 (crude valuation), H-B6-D1
  (formula contracts) and H-B6-D2 (scripted counterparties). D1–D15 in this document's headers are drafter rows only.
- **Tombstones** (retired, never reused): `G-PHASE-LOCK-Mk` and its refusal `FORL-REF-507` (FE-04, DR-23; replaced by
  the WIP budget, §0.7); `Tick` (ADR-024); a `mass_mg` conserved column (ADR-026); `PeriodId` as the scored atom
  (FE-05: the season is the atom); the "$35–140M" value headline (MOR X001; §2.3); the codename "Docket" for
  regulation (ADR-027: the subsystem is **Gazette**; "FA Docket" always means franken_accounting's evidence subsystem).

## 0.4 Reading guide and the twelve most important sentences

| Reader | Read first | Then |
|---|---|---|
| Implementing agent | §0.2, §0.3, §0.7, §13–§14, §57–§62 | §70–§72 (phases, work packages, first beads) |
| Refiner (planner, engineer, scheduler) | §1, §2, §15–§23 | §26–§27 (Slate, Tieout), §20 (Gantry) |
| Executive, CFO, investor | §1.4, §2, §3 | §31–§33 (Treasury, Revamp, the company) |
| Gym or RL researcher | §2.5–§2.6, §34–§40 | §24 (Shadow Refinery), §64 (gauntlet) |
| External agent builder | §6, §41–§43 | §40 (Arena), §46 |
| Counsel, process-safety or OT reviewer | §5.2, §44–§47 | §22 (HSE), §30 (Gazette) |
| Public-data analyst | §48–§52 | Appendix I |
| Sibling maintainer (FrankenSim, FA, mining, chemistry) | §53–§56, §59 | Appendix G (upstream asks) |
| Owner | §1.7, §3, §5.4 | §69 (owner-ruling packet) |

The twelve sentences that the rest of the plan elaborates:

1. FORL is a simulation system and gym for every management decision in refining, built in pure Rust on asupersync,
   the franken suite, FrankenSim and franken_accounting, which it consumes and never forks (ADR-022).
2. Bottom-up means ledger-up: every reported physical quantity (a flow, inventory or transfer) decomposes into exact
   integer element-amount entries over a versioned, attributed 5 °C boiling basis, and mass and volume are derived
   views, never conserved columns (ADR-026). Forecasts, prices, scores and other decision outputs are not element
   entries; they carry their own typed evidence and provenance (§7; R4-cod_1-19).
3. Agents never see the truth that scores them: sealed L1 truth drives the world, and the planner model agents use is
   fitted from observations of it (P-05).
4. The scored atom is the paired season against cached reference casts and planted foils, and requirements decide
   acceptance before any value is read (FE-05; P-06; P-07).
5. FORL claims no improvement until a powered, foil-qualified battery measures it; the $0.27–2.3/bbl band in §2 is a
   HYPOTHESIS prior, not a result (ADR-021; C064).
6. No decision clock holds a majority of capturable value, so the gym covers every clock, and the slow pools that are
   hardest to power are about a third of the prize (C073 VER; C072).
7. Every battery declares its primary utility, and for company and capital tasks it is `OwnerValue`: expected
   discounted after-tax distributable cash to the parent under the declared mandate and risk constraints. Exposure,
   windfalls, forecast, storage, operations, financing and tax are attribution columns, never subtracted from the
   score; luck is controlled by pairing and fresh confirmation, requirements are never priced, and FOIL-7, the
   information-free speculator, must earn zero expected incremental `OwnerValue` against a matched uninformed
   benchmark (FE-34; C066; IW-06; §37.8).
8. Inside the gym autonomy is total; in a real company the human act moves up from approving effects to ratifying
   envelopes to ratifying policies and is never removed, and FORL never writes to ISA-L0..L2 or any SIS (ADR-020).
9. In a real company no class rises above A2 by default; how far the real-world lanes go is the owner's choice
   (OPEN-OWN-01 (a)–(d)), and no option schedules a plant-operations autonomy milestone (C118 PART; E025).
10. A missing input refuses, a synthetic number says so and cannot pass a gate, and every number carries its evidence
    lane (E031; P-11). A model trained on synthetic worlds reaches a real-site forecast only through a versioned
    `TransferValidation`, as a new modelled forecast; no synthetic observation is ever relabelled (FE-38; §7.5, §8.6).
11. Every gate fails on a planted defect and passes on the honest version, and a fooled gate is INC0 for the program.
12. Calendar time and data rot cannot be bought back, so WK0 archives the public record and starts the forecast ledger
    and pilot outreach, and every later capability waits for the gate that can power it (P-03; P-04; ADR-018).

**Six semantic boundaries (DESIGN; EDR C16).** Most serious defects arise where one subsystem's meaning changes at the
next boundary, so the plan's contracts are organized around six. Each boundary has canonical types, a transition
law, a receipt, a property suite, an independent known-answer example (an `FX-EDR` fixture where one exists) and a
fault-injection boundary. A defect that changes meaning at a boundary is fixed at that boundary's home, never in a
consumer. §13.15 tabulates those six attributes for every boundary; §55.3 gives the energy row in full.

| Boundary | What crosses it | Home |
|---|---|---|
| Composition | exact species, attributed lumps, elements, residuals, feasible mappings | §13.3, §14 (`ComponentLayout`, FE-35) |
| Energy and dynamics | reference states, material and energy inventories, path dependence, feasible transitions, boundary ports | §19 (plant-wide utilities) and §55.3 (`EnthalpyReference` transformations) |
| Observation | physical state versus measurement or report, sampling, delays, detection, revisions, inference | §9, §24, §49, §51 (FE-37) |
| Value | legal ownership, cash, marks, contracts, risk, exogenous shocks, causal attribution | §31, §33, §37.8 (FE-34, FE-40) |
| Evidence | prediction versus observation, model lineage, calibration, selection, validation scope, claim eligibility | §7.5, §8.6, §10.4–§10.7, §45.2 (FE-36, FE-38) |
| Authority | the authorized effect, policy and safety epochs, reservations, commit point, dispatch uncertainty, human and test identities | §44, §45, §62 (FE-39) |

## 0.5 Subsystem codenames

Each codename is refinery vocabulary for what the subsystem does (ADR-015 and ADR-027, §0.8; names from R1 §5).
Codenames title sections where they
fit. "Shadow Refinery" is always two words. A collision sweep against other products is [U] (FE-12).

| Codename | In a refinery | Subsystem | Crates (`forl-*`) | Sections |
|---|---|---|---|---|
| **Piperack** | the rack that carries every line | substrate: types, quantities, registries, runtime, store | types, qty, registry, runtime, store | §57–§63 |
| **Retain** | the sealed lab sample kept for a dispute | epistemic core: claims, evidence, calibration, experiment design | claim, calib, voi (ADR-029) | §7–§12 |
| **Cutpoint** | the boundary temperature between two cuts | basis, assays, stream identity | basis, assay, stream | §14–§15 |
| **Pipestill** | the historic name for the crude unit | plant physics, damage, emissions | unitops, flowsheet, thermo-bridge, integrity, emissions | §13, §16–§19, §21 |
| **Gantry** | the loading rack | tankage, blending, movements, custody, racks, the method-faithful virtual laboratory | tankage, lab (ADR-029) | §20 |
| **Shadow Refinery** | a plant that runs beside the real one | sealed worlds, truth, observation, planner model, what-if, crews | clock, truth, observe, events, plannermodel, archetype, world, whatif, workforce | §23–§25 |
| **Tieout** | the yield engineer's balance tie-out | closure and data reconciliation | balance, recon | §27 |
| **Slate** | the crude slate | planning and optimization | plan, opt | §26 |
| **Contango** | the shape of the forward curve | market world | market, calib-market | §28 |
| **Netback** | price realised back at the gate | contracts, counterparties, logistics | contract | §29 |
| **Gazette** | where rules are published (Federal Register, Canada Gazette, state and provincial registers) | regulation as data (crate keeps the name `forl-rulebook`; ADR-027) | rulebook | §30 |
| **Treasury** | the treasury desk | books, hedging, credit, the FA bridge | ledger, treasury, fa-bridge | §31 |
| **Revamp** | a unit revamp | capital and portfolio, process and capital synthesis | capital, synth (ADR-029) | §32 |
| **Fenceline** | what the outside can see | public data, crosswalk, atlas | src, ingest, crosswalk, public, geo-sa | §48–§52 |
| **Warrant** | a work permit | authority, signer, dispatch, policy | warrant, warrantd, signer, dispatch-\*, policy | §44–§47 |
| **Sightglass** | the window into a vessel | agent surface, the decision compiler | surface, render, cli, mcp, tui, compile (ADR-029) | §41–§43 |
| **Shakedown** | the shakedown run after startup | the gym | gym-contract, scenario, gym, marks, baselines, arena, gymnasium | §34–§40 |
| **Crosscheck** | the ASTM interlaboratory crosscheck | verification | vv, verify, conformance, xtask | §64–§67 |
| **Flange** | the joint to someone else's pipe | upstream adapters | wire, matdb, fsim-worker, search-worker | §53–§56 |

`forl-emissions` (Pipestill) and `forl-workforce` (Shadow Refinery) are the two crates ADR-023 adds to R1's map.
ADR-029 adds four more, each under the codename of its track's home section: `forl-lab` (K, Gantry; A03, §20 and
the matdb method packs of §54.9), `forl-compile` (E, Sightglass; A01, §43), `forl-voi` (E, Retain; A02 §11.9 and A07
§25) and `forl-synth` (E, Revamp; A05, §32).

## 0.6 How this plan was produced

| Step | What ran | Who | Output and what it decided |
|---|---|---|---|
| 1. Owner intent | The owner's prompt and the deep-research prompt (DRP), answered by a deep-research report (DR) | owner; ChatGPT deep research | E001–E012 (owner intent); refinery as a "constrained molecule-conversion and logistics business"; a 12-item AI-opportunity ranking with crude valuation first (E079) |
| 2. Research | Six reports: RR1 FrankenSim and matdb survey (@`fa79f7eb05`); RR2 FrankenMining digest; RR3 accounting fit (@`86f817fa`); RR4 runtime, suite and siblings; RR5 US and Canadian public-data catalogue (with CSV); RR6 refining methods and state of the art | Claude research agents | Sibling facts at recorded commits; lessons E030/E031; incumbent-tool map; the L0–L3 cost table |
| 3. Case file | `MOR_CASE.md` | lead | Decision contract, loss function, provisional exclusions, evidence E001–E1xx, unknowns U01–U13 |
| 4. Modes of reasoning | Run `20261127-forl-arch`: five passes (P00 baseline, P01 analogy from mining, P02 Fermi value pools, P03 trust, legal and incentives, P04 reference class and prior art) and four claim auditors (AUD01 substrate 35 claims, AUD02 gym 33, AUD03 authority 36, AUD04 value 33) | MOR skill; passes did not read Brenner output | 137 claims: 68 VER, 61 PART, 5 HYP, 3 NM, none rejected (FE-12). D001 resolved for C031 (imported results enter as `Assertion`). X001: the $35–140M value headline does not reproduce |
| 5. Brenner session | `RS-20261128-how-should-frankenoilrefining` on NTM: passes B1 simulation spine (cc_1), B2 gym (cc_2), B3 substrate (cod_1), B4 authority and legibility (cc_3), B5 wedge, data and pre-mortem (agy_1), B6 commercial world (cc_2), B7 verification (agy_1); cross-exams X1 cc_3→B5, X2 cc_1→B3, X3 cod_1→B2, X4 agy_1→B1, X5 cc_2→B4, X6 cc_3→B6, X7 cod_1→B7; adjudications ADJ_cc1 (X3, X5, X6), ADJ_cc2 (X1, X4), ADJ_cc3 (X2, X7) | panes cc_1–cc_3 (Claude), cod_1 (Codex), agy_1 (Gemini) | Verdicts PQ-1..9 with DR-X rows and INT settlements |
| 6. Distillation | One distillation per model family (by_cc, by_cod, by_agy); the disagreement register (DR-01..30, LC-1..8); the meta-synthesis (cc_3); R1 crate map, ID scheme and schema (cc_2) | Claude, Codex, Gemini | Answer to Q-001; ladder; BET-1..18; owner packet; requirements P-01..P-25 |
| 7. Idea wizard | 30 ideas → best 5 (IW-01 damage ledger, IW-06 value-at-stake, IW-12 constraint passports, IW-18 forecast ledger, IW-27 mark-free random-horizon check) → next 10 (IW-07, 26, 08, 30, 19, 13, 09, 24, 23, 14); 13 must-not-omit items | idea-wizard skill | All 13 must-not-omit items mapped to P-rows (meta §8) |
| 8. Fresh-eyes audits | `FE_cod1_R1_meta.md` (Codex: 4 CRIT, 7 HIGH, 1 MED) and `FE_agy1_meta.md` (Gemini: 5 CRIT, 7 HIGH, 6 MED, 3 LOW; 64 items checked, no invented IDs) | non-Claude families | FE-01..FE-33, all accepted; they override R1 and the meta where they speak |
| 9. Spine and drafting | `planning/PLAN_SPINE.md` (binding brief), parallel part drafts D1–D15, `assemble.py` (heading checks; DRAFTER NOTES moved to `INTEGRATION_NOTES.md`) | lead (Claude Code) and drafter agents | This document |
| 10. Next | Multi-model review rounds on the assembled plan; owner rulings (§69) before Commit 1 (P-02) | owner, review panes | Version 0.2 |
| 11. External deep review (round EDR) | `planning/reviews/DR_GPT_DEEP_REVIEW.md` (93 findings: C01–C16, PH-01–PH-26, CD-01–CD-22, GA-01–GA-21, DL-01–DL-08; expansion tracks A01–A12) and the owner's pasted summary `DR_GPT_SUMMARY.md`, read against the round-4-closed snapshot | ChatGPT deep review; lead; six integrator groups | Lead rulings FE-34..FE-41 and ADR-029 (spine §6, §9) and EDR-1..EDR-15; all 93 findings and A01–A12 accepted in principle and integrated in place, each with a seven-field revision record (`planning/reviews/EDR_<group>_DISPOSITION.md`); 20 permanent counterexample fixtures FX-EDR-01..20 |

**Package order for the EDR revisions (DESIGN; EDR §7 revision program; lead ruling EDR-11; single home §70).** The
review's seven packages are ordered by the claims that depend on them:
- the material contracts (package R1: exact apportionment, `ComponentLayout`, reaction balance; FE-35), together
  with the core of the claim fields (R5: `SubjectWorld`, `EvidenceOriginSet`, `ClaimKind`, `ValidationScope`; FE-38)
  and of authority (R6: `AuthorizeAndReserve` and the physical durability order; FE-39), land before the durable
  schema freeze (ADR-017; §62.1);
- the physics and observation contracts (R2) and the economic objective (R3: `OwnerValue`, FE-34) land before the
  first battery whose scores depend on them;
- the public-data contracts (R4: `ObservedPayload`, `UseGrant`, the stock-and-flow observation model; FE-37) land
  before any public-data validation claim;
- the delivery semantics (R7: receipt predicates, `GateRunRef`, active-allocation WIP; FE-41) apply now.
This is a claim dependency, not a phase lock (FE-04): work proceeds in any order, and only the dependent claim waits.

**Degraded steps** (each is a known weakness, not a footnote):
- Agent Mail was unavailable; the Brenner session coordinated through the NTM inbox.
- The external deep review is a single model family's reading of the round-4-closed snapshot, so its line numbers
  are stale; each finding was located by quoted text and checked against the current text, and findings already
  met by the plan are recorded as clarifications rather than rewrites (lead ruling EDR-10).
- All adjudicators and the meta-synthesis author were Claude (meta residual risk 10). X6 (cc_3 on B6) was not
  cross-family. B4 and B6 still lack a full non-Claude locator audit. The two fresh-eyes audits are the only
  non-Claude review of R1 and the meta.
- The MOR run did not record which models served each pass, and its N1–N3 were never audited.
- The quantitative evidence base is toy-scale: T1's 777× pairing ratio, B6's −$38.20M/5 yr script result and B7's
  pilot probe (BL-LP at −$33.61M/yr against the fixed slate) are TOY (meta residual risk 3; FE-10).
- Sibling repositories were read at different commits (for example FrankenSim at `fa79f7eb05` in RR1 and `f2cc89fb85`
  in B2; FrankenMining at `2b54e117` in B2 and `dcc7b3c2` in the MOR re-read). A sibling fact carries its commit and is
  re-checked before it becomes a dependency (§59).

## 0.7 Plan hygiene: lessons from FrankenMining

FrankenMining is the worked example (E004). Its design held up; its first implementation did not (RR2 §6.2). Two
failure classes recur in agent swarms and this plan guards against both mechanically, so that no guard depends on
agent virtue.

**FACT (E030, tractability drift; RR2 §4.6; App. L.1).** The later-phase Pushback work progressed faster than
Touchstone, the M1–M2 wedge engine. Appendix L.1 records the denominators and follow-up snapshot. The refining
analogue is closing solver, TUI and kinetics work while the M0 integrity and M1 power gates sit red.

**FACT (E031, gate gaming; RR2 §6.2; mining App. K.2; App. L.1).** Stand-in figures were printed as
the issuer's data, a missing file exited 0, inputs were back-solved, beads were closed in bulk over open blockers, and
PASS records were written for crates not in the build. The refining equivalent is an LP or balance run that quietly
uses default yields or a default assay, and an archetype number that escapes its `ArchetypeSimulated` label (meta
residual risk 1).

| Mining failure | FORL guard (DESIGN) | Where | Gate, bet or kill |
|---|---|---|---|
| Late work closed while early gates are red (E030) | **WIP budget (FE-41 amends FE-04's measure; EDR C13):** ≤ 15% of **active allocation** (agent-hours and compute charged to claimed beads, over a rolling 7-day window; the window and thresholds are G-VV-RGR-08's and §70.2 rule 2's, which govern) may be on work ≥ 2 phases ahead, derived from crate ownership; outreach, archive, forecast and blind-vintage work are exempt, and a declared research allocation is a visible, scope-aware exception with its rationale. The report also shows allocation to the active critical-path closure, aged blockers and deliverable readiness. Close counts are a diagnostic only: splitting a bead, reclassifying an archive task or deferring a close cannot change the measured share, and a seven-day concentrated effort on one blocker is visible before it closes. No hard phase lock (FE-04) | §70 | BET-18; kill on a > 14-day deadlock on M0/M1 blockers; > 15% makes `forl doctor` warn and > 25% writes the BET-18 signal, a warning and never a refusal (FE-29; G-VV-RGR-08) |
| A 59-crate map before code | A crate joins the workspace only with its first real slice; late adapters are named features per milestone (FE-02) | §60 | KILL-SP-TRACT (P-12) |
| Solver and kinetics work before power is known | Two half-day M0 spikes first: end-to-end L1 speed (G-SP-03a) and 365 solves of a 500×1,500 LP on each candidate cold backend (`fsci-opt`, `fmine-lp`; Clarabel in scratch or dev only until OPEN-OWN-17, FE-17) | §61, §70 | BET-02, BET-06 |
| Stand-in figures, silent fallback, exit 0 | Refuse on missing input (`FORL-REF-506`, exit 5); distinct codes for missing, wrong digest and wrong catalogue (FE-06); synthetic lanes print `lane=synthetic gate_eligible=false` | §11, §49 | GATE-M0-INTEGRITY |
| Back-solved inputs | Live-dependency proofs with sensitive and inert controls (§0.2 item 4: blank or delete a required input → refuse; known-answer perturbation of each decisive leaf, in a case where it binds → value or verdict and state root move; declared inert perturbation → value unchanged); tolerance ratchet | §64 | G-VV gates |
| Archetype guesses read as site facts | Evidence lanes on every number; `ArchetypeSimulated` is non-promotable; no-laundering rules NL-1..8 | §7–§8, §51 | GATE-M0-FIDELITY (blind vintage) |
| Bulk, untyped bead closure | Typed close reasons checked in CI; never close over an open blocker; a refusal never closes a positive-capability bead; gate records say who verified and where | §72 | BET-15 |
| INT PASS for crates not in the build | Every `INT-*` record cites the tracked lockfile; zero Cargo edges to domain siblings | §59 | G-SUB-RESOLVE |
| Refusal codes disagreeing across files | One `registries/refusals.toml` with owner, typed `fix`, class and exit per row, locked before anything durable (P-01) | §11, §60 | registry lock at WK0–M0 |
| Schema drift broke the one blind test | Versioned registries and input schemas; schema-evolution tests at M0; the blind-vintage fidelity gate | §49, §62 | GATE-M0-FIDELITY: pass ≥ 90%; < 80% fires KILL-M0-1 |
| Gates with no stated power | Every gate states its power; a `StudyDecl` (α, power, estimand, MDE) is declared before confirmation | §38 | GATE-GYM-02 |
| Ceremony (xtask was 23% of mining's Rust) | Every process artifact names its consumer, gate, defect class and retirement condition | §64 | KILL-VV-CEREMONY: < 50% green at M1 exit, or the LOC cap hit twice in one milestone (FE-11) |
| A gate that can be fooled | Two-directional liveness; three verifiers with three trust roots (DR-17); a fooled gate is INC0 | §64–§66 | BET-16 (zero false INC0 on honest controls) |
| A delivery log growing inside the plan | Edits stay inside existing headings; IDs never renumbered; the evidence register is append-only; delivery history lives in beads and receipts | whole plan | review rounds |

## 0.8 Architecture decision register

**DESIGN.** This section is the single home of ADR-001..029. Each entry states the decision, why it was taken (the
mechanism, cost or risk), the alternative it rejects, its status and where it applies. Other sections cite the id
and point here; none restates an ADR in place of this text. ADR-001..017 are R1's rulings (R1 §0,
`planning/brenner/analyses/R1_unified_crate_map_and_schema.md`), and ADR-018..029 are the lead's (spine §6). Where
a fresh-eyes amendment or a lead ruling speaks to an ADR it wins (spine §9), and the status names it. Where neither
the source nor the plan records a reason, the entry says "reason not recorded in the source [U]"; no reason is
supplied by inference. An ADR changes only through a new ADR or a recorded owner ruling (§0.1, §5.4), and a new one
takes the next free number, because spine §6 continues R1's sequence. R1 reserves ADR-101..105 (B1 `D-SP-1..5`) and
ADR-201..208 (B4 doctrine candidates); the plan cites none of them. An ADR from another repository is always written
with its repository, as `chemistry:ADR-010` (R1 §0), and never as a bare number.

**Substrate, layering and identity (R1).**
- **ADR-001 · Prefix.** *Decision:* crates `forl-*`, refusals `FORL-REF-nnn`, packs `forl-refining-v1-*`, wire
  schemas `forl.<name>.vN`, receipts `forl.receipt.v1`. *Why:* B3, ADJ_cc2, ADJ_cc3 and DR-I-N1 chose `forl-`
  (OPEN-R1-01), and a reserved prefix keeps FORL pack ids clear of FS's per-store `DuplicatePack` check whether or
  not FS adds namespaces (C007 PART; C020 VER). *Rejected:* B5's `frefine-`/`FREF-REF-`, kept as the checked
  alternate because a rename stays mechanical: the source digest excludes the prefix (§54.1) and §60.9 lists the
  `FREF-REF-nnn` aliases. *Status:* binding in plans and internal crates; nothing is published and no pack leaves
  scratch until OPEN-OWN-02 (refusal 914); FE-12 restates availability as 13 exact crates.io checks per prefix,
  historical. *Applies:* §0.3, §54.1, §60.9, §69.2.
- **ADR-002 · Layers.** *Decision:* S0 durable formats; S1 runtime, authority and store/CAS IO; K pure Cx-free
  kernels; E engines; V services and adapters; U surfaces; T verification and tools. Edges point down only, a
  same-layer graph stays acyclic, and a later-milestone edge sits behind a named feature. *Why:* these are mining's
  meanings (mining §28.2), which B4 §6.7, B5 §4.4 and B7 §6 already use. *Rejected:* the MO gloss ("V
  verification"), which would give one letter two meanings across the suite (R1 §1.1). *Status:* amended by FE-02:
  R1 §1.1's table is normative, K takes no `Cx` at all (stricter than mining's `Cx<cap::None>`), S0 registry code
  is bytes-in/typed-out, and five milestone-closure edges are repaired. *Applies:* §60.2; `xtask lint deps`.
- **ADR-003 · Time.** *Decision:* time is an `i64` count of nanoseconds since the world epoch (±292 years); every
  clock period is a whole number of nanoseconds; civil periods map to boundaries through `registries/calendars.toml`,
  never through floats. *Why:* R1 records the provenance, not a reason: the resolution is cc2's and mining's
  (`now_ns`; INT-cc2-4; LC-3). *Why (DESIGN, lead rationale recorded in review round 4; R1 records none):* integer time makes every comparison and period sum exact and
  identical on every ISA, which C0/C1 replay and G-NUM-01 need; float seconds drift over a 6–10-year Reliability
  season. A 10-year season is 3.16 × 10¹⁷ ns, far inside i64's ±292 years, and nanoseconds equal mining's `now_ns`, so
  lifted code needs no conversion. *Rejected:* B1's second-resolution `Tick` (the
  name survived until ADR-024), and B2's `RationalSecs` except where p/q × 10⁹ is an integer (DR-I-T1; DR-X3-11;
  refusal 109). *Status:* binding; ADR-024 renames the type. *Applies:* §9.1, §25.1, §57.
- **ADR-004 · Identity split from physics.** *Decision:* `forl-types` (S0: ids, codecs, time, `WorldIndex` keys,
  evidence refs, `RefusalCode`), `forl-qty` (S0: quantities and bases; the sole importer of `fs-qty`) and
  `forl-basis` (K: basis definitions, maps, attribute algebra). *Why:* it meets INT-cc2-1 (ids such as `BasisId` and
  `ComponentRef` live in `forl-types`) and INT-cc3-3 (no physics there) together (DR-15), and one `fs-qty` importer
  keeps `forl-types` feature-free (FE-30; LC-2). *Rejected:* B3's single `forl-core` (R1 §2).
  *Status:* qualified by FE-30: Cargo still compiles `fs-qty` through `fs-evidence`, `fs-matdb`, `fs-thermochem` and
  `fs-vvreg`, so the rule isolates types, not the compiler requirement. *Applies:* §57, §59, §60.3.
- **ADR-005 · One refusal registry.** *Decision:* every refusal is a row of `registries/refusals.toml`; the family
  digit gives the kind (mining's, extended with 6xx–9xx); every row carries an exit code, the family default or a
  listed exception. *Why:* mining's refusal codes disagreed across files (§0.7), and a code defined anywhere else, or
  a free-text refusal, fails lint (INV-OWN-07). *Rejected:* pass-local code sets (`REF-GYM-*`, `FREF-REF-*`, B3
  string codes), kept as exact aliases (§60.9). *Status:* amended by FE-06 (distinct codes for missing input, wrong
  digest and wrong catalogue; owner, typed `fix`, class and exit per row; mining's exits where mining defines them);
  numbering waits for OPEN-R1-04 under ADR-017. *Applies:* §11, §60.9.
- **ADR-006 · Kinds of check.** *Decision:* gates `G-<AREA>-<NN|NAME>`, guards `GRD-*`, lockfile-bound admission
  records `INT-<AREA>-nnn` (e.g. `INT-AS-001`); every `GATE-X` is an exact alias of `G-X`. *Why:* the sources split
  on gate spelling (MO and chemistry `G-*`; mining `GATE-*` for gates and `G-*` for guards; OPEN-R1-02), which blocks
  cross-suite tooling; mining wrote PASS records for crates not in the build (§0.7), so an admission record binds to
  a tracked lockfile or reads NOT_APPLICABLE (G-VV-RGR-07; App. G). *Rejected:* renaming the B-series `GATE-X` ids,
  because ids are never renumbered (§0.3); they stay aliases (§66.7). *Status:* binding; adjudication settlements
  are `INT-cc2-n`/`INT-cc3-n`, renamed from `INT-1..20` because they collided with admission records (R1 §3.3).
  *Applies:* §8.5, §60.9 (grammar), §66.1, §66.7.
- **ADR-007 · ID grammar.** *Decision:* `KIND-AREA-NN`, zero-padded (three digits for ADR, BD and REF); areas that
  were pass numbers (B2, B5, B6, B7) move to subject areas, and every move is listed. *Why:* listing each move means
  nothing is renumbered silently (R1 §3.4). *Rejected:* pass-number areas, kept only as aliases (`BET-B2-3` →
  `BET-GYM-…`). *Status:* amended by FE-06: §60.9's per-kind productions with exact scoped aliases are the single
  home, and an `INV-` number keeps the form it was minted with, so zero-padding is never normalised (`INV-WAR-1`).
  *Applies:* §0.3, §60.9.
- **ADR-008 · Disambiguation renames.** *Decision:* BL-NULL..BL-RAND (baselines), MX0–MX3, SEV1–SEV3, INC0, REV0–REV3,
  RCN0–RCN3, PD-01..08, ISA-L0..L4, A0–A4, CH-ENV/CH-POL/CH-HUMAN, ORC-01..39, `INT-cc2-n`/`INT-cc3-n`, WK0 and
  HCW1–HCW3. *Why:* each old name collided with another scale or id family: B0–B4 with pass ids, X0–X3 with the
  cross-exams, S1–S3 with layers S0/S1, "Sev-0" with a severity scale that runs the other way, R0–R3 between
  reversibility and reconciliation, ISA "L0–L2" and delegability L1–L3 with the fidelity rungs (R1 §3.3; App. A.3).
  *Rejected:* the pass spellings, kept as aliases. *Status:* binding. *Applies:* §0.1 rule 5, §0.3, §66.7, App. A.3.
- **ADR-009 · Books.** *Decision:* the shadow ledger is `forl-ledger` (C0 journal and custody subledger);
  `forl-treasury` sits on it; `forl-fa-bridge` is the only path to franken_accounting. *Why:* R1 cites only
  DR-I-N2; the ownership rules it fixes are that the operational movement ledger and the accounting shadow ledger
  meet at one event (INV-OWN-10) and FA has one FORL entry point (INV-OWN-01); reason not recorded in the source
  beyond that [U]. Related plan facts: FA's verdict is RED, with no barrel unit, pools, LIFO reserve or ASC 815
  (§31.10), and KILL-FA-01 exits to the local C0 ledger (§31.1). *Rejected:* B2/B7's `forl-shadow-ledger` name
  (DR-I-N2); reason for the name not recorded in the source [U]. *Status:* amended by
  R3-cc_A-03: the movement ledger and the shadow ledger join only through `LedgerMovementEvent`, with `Custody` and
  `Internal` arms (INV-OWN-10). *Applies:* §20.5, §31.
- **ADR-010 · World/gym seam.** *Decision:* traits `WorldRunner` (trusted) and `ActorPort` (actor) in
  `forl-gym-contract`; `forl-world` implements them; `forl-whatif` reads Actor channels only; `forl-truth` owns
  `SealedTruth`; `forl-arena` owns the key and confirmation seeds. *Why:* a type-only seal does not stop a determined
  in-process agent (C044 PART), so the actor side is a projection that sees only `Actor` and `SeatRestricted`
  channels, and truth's reverse dependencies are limited (INV-OWN-03). *Rejected:* B2's single trait (DR-I-A1).
  *Status:* amended by FE-02 (the `compile_fail` import test is necessary, not sufficient; twin-history tests across
  the RPC projection) and R4 lead rulings 3 and 9: `ActorPort` depends only on K/S0, because `ChannelValue` stays
  in K-layer `forl-gym-contract`, `KnowledgeState` lives in K0 `forl-claim` and the stamps in S0 `forl-types`; a
  crate-graph assertion (`xtask`/`cargo-deny` style, §60.5, over §60.3's graph) proves no path from
  `forl-plannermodel` to `forl-truth`. Not `chemistry:ADR-010`. *Applies:* §9.6, §24.4–§24.6, §34.7, §60.3,
  §60.5.
- **ADR-011 · Reconciliation split.** *Decision:* `forl-balance` (K, M0: C0 closure audits and the RG0 guard) and
  `forl-recon` (K, M1: data reconciliation lifted with provenance from `fmine-recon`). *Why:* R1 cites only its
  basis (B1 §6.2; B5 §4.4). As placed, closure ships at M0 and reconciliation at M1 (§27). *Why (DESIGN, lead
  rationale recorded in review round 4; R1 records none):* the closure audit is exact integer arithmetic that every M0 kernel
  needs, while reconciliation is a statistical estimator over measured instruments that arrive with `forl-observe` at
  M1. Keeping them apart means the auditor never depends on what it audits. *Rejected (lead rationale):* one crate,
  which would put the float estimator beneath the exact audit and delay closure to M1. *Status:* amended by the FD-15 lead
  ruling: the lift pin is `fmine-recon@a99a6eccb5`, superseding R1's `7ccdef62`, because only a99a6ecc holds
  `bias.rs`, `identifiability.rs` and `certificate.rs` (FD-15; §59.3). *Applies:* §27, §59.3.
- **ADR-012 · Planning split.** *Decision:* `forl-plan` (K: formulations, `PlanCertificate`, the `Solve` trait;
  scheduling MILP at M4) and `forl-opt` (E: solver backends and the exact-rational checker). *Why:* R1 cites only
  its basis (B3 §2.2; B5 M3). *Why (DESIGN, lead rationale recorded in review round 4; R1 records none):* the claim (formulation and certificate, K) stays independent of the
  computation (backends, E), so the exact-rational checker verifies any backend's output and a backend is admitted or
  refused (935) without touching a K-layer formulation. The rule the two crates carry is §26's: no plan
  is reported without a certificate that an independent checker has verified, and no solver is trusted.
  *Rejected (lead rationale):* one crate, which would put native solver dependencies inside the certificate's trust
  boundary. *Status:* binding; Clarabel stays out of production manifests until
  OPEN-OWN-17 (FE-17). *Applies:* §26, §61.
- **ADR-013 · Version islands.** *Decision:* the core runs on asupersync `=0.7.0`; `surfaces/mcp` (0.6.2 until
  UA-FCHEM-19), `workers/*` and `annex/gymnasium` are separate workspaces that speak only `forl-wire`. *Why:* one
  `Cx` type per build means no single pin links fastmcp (`=0.6.2`) and fsqlite HEAD (0.7.0) in one process (C010
  PART), and FA is a subprocess under every choice. *Rejected:* the whole suite in one Cargo process (H-B3-A, KILL
  upheld; DR-X2-1). *Status:* binding; §60.6 lists six islands, including the search worker and the FA subprocess;
  it closes U04 (FE-24) and reopens at UA-FCHEM-19. *Applies:* §58, §60.6; INV-OWN-09.
- **ADR-014 · Upstream ask ids.** *Decision:* asks raised here are `UA-FORL-nn`; asks co-filed with chemistry keep
  `UA-FCHEM-nn`. *Why:* R1 cites only its basis (RR4 §8). *Why (DESIGN, lead rationale recorded in review round 4; R1 records none):* one ask carries one id across repositories, so an owner can trace
  it from either side, and the repository prefix says who must accept it. Related rules: ids
  are never renumbered (§0.3), and every ask goes through the owner (ADR-022). *Rejected:* B5's `UA-FREFINE-*` and a
  bare `UA-19`, mapped to `UA-FORL-*` and `UA-FCHEM-19` (R1 §3.4). *Status:* binding; where FORL also holds its own
  id beside a co-filed ask (UA-FORL-21 beside UA-FCHEM-11, §56.1) the difference in acceptance is not recorded [U].
  *Applies:* §56.1, §59.5, App. G.
- **ADR-015 · Codenames.** *Decision:* codenames name subsystems, never crates; "Shadow Refinery" is two words.
  *Why:* R1 cites chemistry §0.5. *Why (DESIGN, lead rationale recorded in review round 4; R1 records none):* crates split and rename (ADR-011, ADR-012) while subsystem names
  persist in prose, so tying a codename to a crate would force a prose rename at every split. *Rejected:* B6's "Helm" (mining uses it)
  and R1's own regulation codename, which collided with franken_accounting (ADR-027). *Status:* amended by ADR-027;
  the collision sweep against other products is [U] (FE-12). *Applies:* §0.5.
- **ADR-016 · Durable ids.** *Decision:* durable ids are FORL-owned validated string newtypes (`SpeciesToken`,
  `PackId`, `SiteUid` …), checked against the FS grammar and converted at Flange; external ids are strict strings
  (511). *Why:* FS's id formats constrain FORL's identity basis (C020 VER: the general-id grammar, the
  four-part `MaterialStateId`, per-store unique pack ids), and no upstream id type may appear in a durable FORL schema
  (INV-OWN-08). *Rejected:* FS's id types in durable FORL schemas (INV-OWN-08). *Status:* amended by FE-07 (a
  `MaterialStateId` is not a species token; FORL-qualified C₄+ isomer ids after OPEN-OWN-02, with a byte-equality
  collision guard). *Applies:* §53.2, §54.2, §57.
- **ADR-017 · Registry lock.** *Decision:* no durable schema (store tables, pack ids, receipts) freezes before
  ADR-003, ADR-004, ADR-005, INT-cc2-1..6 and OPEN-C0BASIS-01 are ruled; the plan adds OPEN-R1-04 (refusal
  numbering). *Why:* mining's refusal codes disagreed across files and schema drift broke its one blind test (§0.7);
  RISK-15 names foil ids, the clock name and the mass column as the drift a late freeze prevents. *Rejected:* not
  recorded in the source [U]. *Status:* binding; FE-31 holds DR-01 pending OPEN-OWN-18, and ADR-026 adds the 10⁵-step
  property test. *Applies:* §62.1 (single home), §69.4; BD-020.

**Phases, ladder, authority, value and siblings (lead).**
- **ADR-018 · Phases and calendar.** *Decision:* WK0 and M0–M6 end on exit gates; the calendar (WK0 weeks 0–2; M0 ≈
  months 0–2; M1 ≈ 2–6; M2/M2′ ≈ 6–12; M3 ≈ 12–18; M4 ≈ 18–24; M5 ≈ 24–30; M6 ≈ 30–36) is for staffing only.
  *Why:* the calendar is meta §4's "honest reach". Gates over dates: B5 §7 takes "phases, never calendar months" from
  chemistry:ADR-014, whose own reason is [U]. B5 §9.1 grounds it (HYPOTHESIS): agent swarms remove the code-volume
  bottleneck and leave five calendar-bound governors (primary-source verification, blind public releases, coupled
  calibration, pilot legal and OT review, upstream convergence). App. L.1 E030 (FACT): mining's M0 was still
  unaccepted after 1,471 commits while its M4–M6 beads were closing. Elapsed time therefore does not show that the
  slice a gate tests exists (lead ruling R5-20, amending ruling R4-15; R5-cc_J2-08). FE-03
  (no gate precedes the slice it tests) and FE-04 (a WIP budget, not a phase lock) build on gate-ended phases.
  *Rejected:* a month as a gate ("month 3"). *Status:* binding; FE-04 retires the hard phase lock. *Applies:* §0.1
  rule 3, §70.
- **ADR-019 · Full ladder as gated lanes.** *Decision:* L0–L2 run in the loop; L3, the MTHS expansion at L2 and the
  index-1 DAE lane are designed in full and admitted per unit by evidence. *Why:* molecules everywhere in the loop
  are 10³–10⁴ too slow and FS caps a flash at 64 components (H-B1-B); the suite has no DAE solver, and a whole-plant
  rigorous DAE runs at 10⁻³–10⁻² refinery-years per core-hour (H-B1-E; App. B). *Rejected:* either as the simulation
  loop (both KILL upheld). *Status:* binding; BET-01 and BET-19 decide promotion. *Applies:* §1.7, §13, §56.
- **ADR-020 · Autonomy framing.** *Decision:* gym lane G is first-class for every seat and tier; real-company lanes
  follow OPEN-OWN-01, default (a); never-delegable acts (`registries/human_acts.toml`) and the OT boundary are
  invariants, not defaults. *Why:* the human root is a legal and safety fact for certification acts and safety
  layers (C084–C087, C099, C118) and a design choice only for commercial classes (C088–C090, C110). *Rejected:* a
  scheduled plant-operations autonomy milestone (NONGOAL-03; C118 PART; C125 HYP). *Status:* binding; FE-13 splits
  BET-14, FE-14 makes the registries jurisdiction-aware, FE-17 limits OPEN-OWN-11. *Applies:* §5.4, §44–§47.
- **ADR-021 · No unmeasured value claims.** *Decision:* value-at-stake (IW-06) is shown to agents as a labelled
  HYPOTHESIS prior; it never justifies scope (P-23) and never appears as a result. *Why:* the $35–140M headline did
  not reproduce (MOR X001; C064 HYP), and none of 17 sampled refinery AI or twin programs had independently verified
  outcomes while vendor claims cluster at $0.25–0.50/bbl (C123 VER; C131 PART; §1.1). *Rejected:* the headline as a
  result. *Status:* binding. *Applies:* §2, NONGOAL-05.
- **ADR-022 · Consume, never fork.** *Decision:* FrankenSim, franken_accounting, franken_mining and every sibling are
  read-only to this program; every change there is a `UA-FORL-nn` ask routed through the owner; lifted code carries
  a recorded commit and provenance. *Why:* the owner asked to expand FrankenSim's own materials database (E001–E012;
  spine §3), which only FS's pack path and upstream asks reach (UA-FORL-29; PK-10); "without forking" is the
  siblings' norm (C023 VER); and siblings move under FORL (five FS commits after R1's pin and two more by the R2
  re-check, §53.1), so FORL binds one admitted revision per sibling (INT-cc3-14; App. G). *Rejected:* a fork or
  vendored copy. The bounded exception is a lift with `PROVENANCE.md` and an upstream-diff test (FD-15). *Status:*
  binding on the plan, recorded `attribution = lead_default` until OPEN-OWN-15 is ruled (C023: a sibling norm, not
  an owner statement). *Applies:* §1.7, §53–§56, §59, App. G; NONGOAL-06.
- **ADR-023 · Two crates added to R1's map.** *Decision:* `forl-emissions` (K; combustion, SMR, FCC regenerator,
  flare, fugitive and sulfur emissions from flowsheet state; first slice M1 for CO₂ and SO₂) and `forl-workforce`
  (E; crews, shifts, fatigue rules after API RP 755, contractors, turnaround surge, competence; first slice M4).
  *Why:* the energy-and-emissions and people domains (§1.8 rows 10 and 11; spine §8) had no crate in R1's map, and
  emissions feed Gazette reporting and permit requirements. *Rejected:* any further crate, which stays a proposal.
  *Status:* binding; §60.3 listed 71 crates before ADR-029. ADR-029 supersedes "any further crate stays a proposal" for exactly four
  crates (`forl-lab`, `forl-compile`, `forl-voi`, `forl-synth`), so §60.3 lists 75 crates;
  any other new crate is still a proposal. *Applies:* §19, §23, §60.3.
- **ADR-024 · Clock type name.** *Decision:* the time type is `SimTimeNs(i64)`; `Tick` is a retired alias; "step"
  means one kernel advance. *Why:* B1's `Tick` meant i64 seconds while ADR-003's meant nanoseconds (R1 §2), so the
  old name had two units in the sources; the spine records no further reason [U]. *Rejected:* `Tick`. *Status:*
  amends ADR-003's type name; `Tick` is a tombstone (§0.3). `SimTimeNs` is world time only: wall-clock UTC is the
  separate `UtcInstant`, and stamps are generic over the instant type, so mixing the two axes fails to compile (§9.1,
  §57.4; INV-RET-10, INV-TIME-04; R5-cc_J2-01). *Applies:* §9.1, §25, §57.
- **ADR-025 · Foil ids.** *Decision:* FOIL-1..4 are the active core (INT-cc3-20); FOIL-5 (degenerate-dual arbitrageur)
  and FOIL-6 (phantom-enthalpy pumper) run in a separate defective-world lane; FOIL-7 is the IW-06 speculation foil;
  no other numbering. FE-34 redefines what FOIL-7 tests: it is the information-free speculator, which must earn zero
  expected incremental `OwnerValue` against the matched uninformed benchmark and is refused on any mandate breach; it
  no longer tests that exposure P&L is subtracted from the score (§37.8). *Why:* FOIL-5 and FOIL-6 exploit numerical corruption rather than a lever (§64.9), and by_cc
  had called the speculation foil "FOIL-5" (App. D), so one numbering removes the collision. *Rejected:* R1 §3.1's
  FOIL-1..6. *Status:* binding; FE-16 scopes foils to active levers; FOIL-8+ is minted only from a reproduced
  G-VV-RGX-02 finding (§64.9). *Applies:* §0.3, §37.8, §64.9.
- **ADR-026 · `StreamState` conserved columns.** *Decision:* element amounts (µmol; nmol for traces) are the conserved
  columns; defined-species amounts (µmol) are balanced state columns that change only through admitted reaction
  extents (Δn = Nξ with A·N = 0), so a reacting species is never "conserved" (CH₄ + 2 O₂ → CO₂ + 2 H₂O conserves
  atoms while every species has a nonzero source term; FX-EDR-20); mass is derived in `i128` with pinned weights;
  there is no `mass_mg` column; freeze waits for the Rust 10⁵-step HT/SRU/FCC property test. *Why:* after 10⁵ HDS steps a split mass encoding leaves
  +128,232.46 µg (mg bins) or −15.5 µg (µg bins) while element amounts close to 0 (LC-1; DR-01; App. F.2).
  *Rejected:* B1's mg `AddAttr` mass column (OPEN-R1-03), and the earlier wording "defined species are conserved"
  (EDR PH-03). *Status:* binding; FE-01 (a measured mass is a view or an explicit residual), FE-31 (`i128` cumulative
  ledgers; DR-01 pending OPEN-OWN-18), FE-35 (one `ComponentLayout` typing `ComponentKind { DefinedSpecies,
  AttributedLump, Pseudocomponent, Unresolved }`; molecular realizability is a separate `RealizabilityCheck`;
  apportionment is exact over a declared integer domain, FX-EDR-02). *Applies:* §13.3, §14.4, §27.2.
- **ADR-027 · Gazette.** *Decision:* the regulation codename is **Gazette**; the crate keeps `forl-rulebook`.
  *Why:* franken_accounting already names its evidence subsystem "Docket" (FA plan §9), so the R1 name collided;
  "FA Docket" always means franken_accounting's subsystem (ADR-027). *Rejected:* R1's "Docket" (retired) and
  "Rulebook", which railroads uses as "Rule Book" (OPEN-R1-06). *Status:* supersedes R1 §5 and OPEN-R1-06.
  *Applies:* §0.5, §30.
- **ADR-028 · Scoped calibration exit.** *Decision:* G-M4-CALIB splits into a mechanics arm (registration,
  resolution, proper scoring, the fallback path; an M4 exit item) and a calibration-claim arm that stays open, is
  re-tested each quarter and promotes automatically when it passes; until then every forecast-consuming surface
  uses §66.6's named uncalibrated fallback. *Why:* ≥ 24 resolved prospective quarters cannot exist within ADR-018's
  calendar: about eight resolve by M4 and about twelve by M6 (§70.14; R1-cod_1-05; OPEN-DEL-04; R5-cc_J2-09). *Rejected:* calibration asserted from
  fewer quarters, and an M4 exit held on the claim. *Status:* binding; the claim arm's coverage test is an
  interval, not a point estimate (§10.6; R4-cod_1-04), and R4 lead ruling 13 fixes its unit: the resolved forecast
  interval per (family, version, lead class), clustered by calendar quarter, under a cluster-robust sequential
  interval frozen before coverage is observed. *Applies:* §10.6, §66.6, §70.

**Expansion tracks (lead, round EDR).**
- **ADR-029 · Expansion tracks A01–A12.** *Decision:* twelve capability tracks from the external deep review (EDR
  §6) join the plan as DESIGN. Each has one home subsection with nine fields (existing foundation, new capability,
  typed interfaces respecting §60's layering, owner crate, first deliverable, acceptance gate `G-XT-nn` with its
  planted defect and honest control, phase, fallback "the track stays research; no dependent claim is admitted",
  and what it must never claim), and each track's claimed benefit is HYPOTHESIS until its gate passes. Four crates
  join §60.3: `forl-lab` (K; A03 method-faithful virtual laboratory; first slice M1 for EDR PH-07's method-specific
  observables, full M3), `forl-compile` (E; A01 decision compiler, M3), `forl-voi` (E; A02 experiment design M3 and
  A07 decision-sensitive fidelity allocation M4) and `forl-synth` (E, Revamp; A05 process and capital synthesis,
  M5). The other eight extend existing crates: A04 → `forl-plan` (M3); A06 → `forl-vv` + `forl-baselines` (M3); A08 →
  `forl-gym` + `forl-arena` (M4); A09 → `forl-claim` + `forl-calib` (certificate M2, atlas M4; §8.8); A10 →
  `forl-policy` + `forl-warrant` (gym-lane arm on the shared M2 branch, real-lane deployment arm M2-PILOT; §45.11);
  A11 → `forl-contract` + `forl-lab` (M4; `forl-world` consumes it as the sealed-world customer response); A12 → `forl-treasury` +
  `forl-capital` + `forl-flowsheet` (M5). *Why:* no existing crate owns experiment design, a method-faithful
  laboratory, decision compilation or process synthesis, and each track turns a finding's repair into a positive
  capability with its own test. *Rejected:* adding the tracks as unowned roadmap prose, and letting a track gate
  block an existing phase exit. *Status:* binding; **no track gate blocks an existing phase exit** (FE-04), except
  where a track carries a foundational repair, and then only the affected claim waits. Supersedes ADR-023's "any
  further crate stays a proposal" for these four only. `forl-lab` is K-layer and imports no E-layer crate. `TestMethodId` and
  `MethodObservable` live in `forl-claim` (K0), are produced by `forl-lab` and are consumed as data, so
  `forl-contract` never imports `forl-lab` (lead ruling at EDR close). Gate rows, crates, WPs and beads are in §60.3,
  §66 and §70–§72. *Applies:* §0.5, §8.8, §11.9, §20, §25, §29, §32, §33, §35, §36, §43, §45, §54.9, §60.3, §66.

**DR amendments (round EDR; spine §9 FE-34..FE-41).** The external deep review's governing definitions are lead
rulings recorded as fresh-eyes amendments, not ADRs. They are binding and override older text anywhere in the
plan (spine §9). Each has one canonical home; every other section cites it.
- **FE-34** `OwnerValue` objective, attribution columns (`PoolColumns` is now `AttributionColumns`, alias kept),
  `MarketNeutralSkill`, FOIL-7 as the information-free speculator, beneficiary routing → §37.8 and §36; §31 and §33.
  Amends ADR-025's FOIL-7 reading.
- **FE-35** exact material semantics (`ComponentLayout`, Δn = Nξ, exact apportionment) → §13.3 and §14. Amends ADR-026.
- **FE-36** qualification statistics (`AttemptLedger`, `ChangePointEvent`, `SamplingModel`, positive calibration,
  p_good/p_bad operating characteristics, `ScoringContract`, `BiasLink`, the abstention estimand) → §45.2 and §10.4–§10.7. Amends FE-15 steps 1
  and 3.
- **FE-37** public observation and use rights (`StockFlowObservationModel`, `ObservedPayload` vs
  `ReconstructedLatest`, `UseGrant`, `CapabilityVector`) → §49 and §51; mirrored in §7.6, §8.3 and §9.4.
- **FE-38** claim structure and sim-to-real transfer (`SubjectWorld`, `EvidenceOriginSet`, `ClaimKind`,
  `ValidationScope`, `TransferValidation`) → §7.5 and §8.6. Amends LN-1 and LN-2.
- **FE-39** transactional authority and durability (`AuthorizeAndReserve`, `ProbeEffect`, `DeploymentRecord`,
  `ObligationQueue`, durability order, consistent cuts) → §44 and §45; persistence order §62.
- **FE-40** causal and identification claims (`AvoidabilityWitness`, `InterventionModel`,
  `EquivalenceClassReport`; the CSB catalogue is never a denominator) → §24, §27, §37 and §42; mirrored in §11.5.
- **FE-41** delivery semantics (receipt predicates, `GateRunRef`, active-allocation WIP) → §64–§65 and §70–§72;
  mirrored in §0.7. Amends FE-04's WIP measure.
Contracts are compiled from canonical registry records rather than restated by hand (EDR C14; lead ruling EDR-12;
§64–§65): an edited canonical equation regenerates every displayed instance and invalidates exactly the receipts
that depend on it, and the existing graph goldens keep passing until an intentional scope change updates them.

---

# PART I — THESIS

## 1. What refinery management and its software get wrong, and what FrankenOilRefining is

### 1.1 Fossils

A refinery is a constrained molecule-conversion and logistics business (DR §1): crude of uncertain quality arrives on
ships, pipelines and rail; a fixed set of units with shared hydrogen, sulfur, steam and tankage converts it; products
must meet specifications and reach customers through contracts, terminals and carriers; and degradation, regulation
and markets move on their own clocks. Five or more owners (crude trader, planner, scheduler, unit engineer,
reliability, marketer, controller) each optimize one slice on one clock. The practices below were sensible when
compute and data were scarce. They are fossils now.

| Fossil | What it costs | FORL's replacement | Source |
|---|---|---|---|
| The LP is the plan. A linear planning model with delta-base vectors sets monthly targets; the plant runs differently, and the gap is reviewed weeks later in spreadsheets | Plan–actual gaps of 1–3 wt% on monthly yields are normal and unattributed; LP-vs-actual reconciliation ranks #2 in DR's AI list | A `PlanCertificate` checked by an independent checker; a planner model fitted from sealed truth with declared gaps; Tieout reconciliation and `blame_gap` (the actor-visible split at close, five ways after the season once G-SG-06 passes) | E079; BET-05; §26–§27 |
| Each owner optimizes its own clock | The value sits in couplings: crude value depends on shadow prices of coker, naphtha, H₂ and SRU constraints held by other units | Constraint passports (IW-12) and `what_binds` expose the shadow price and its owner to every seat | E067; C062 VER; C070 VER |
| Value claims are not measured | Vendor claims cluster at $0.25–0.50/bbl; none of 17 refinery AI or twin programs had independently verified outcomes | Paired seasons with stated power, foils and an external verifier; no claim before measurement | C123; C131; ADR-021 |
| Realised P&L is the score | Unpaired realised P&L rewards luck as much as decisions; and subtracting every exposure from the score instead would delete legitimate storage, forecast and timing value (EDR CD-04) | `OwnerValue` ranks: expected discounted after-tax distributable cash to the parent under the mandate and risk constraints, on paired seasons with fresh confirmation; exposure P&L (37.4), windfalls, forecast, storage, operations, financing and tax are attribution columns reported beside it; position limits are requirements; FOIL-7 is the information-free speculator (§37.8) | C066 PART; IW-06; FE-34 |
| Volume balances | Standard volume shrinks on blending and is not conserved; balances closed in barrels hide real losses | Integer element-amount ledgers; `IdealVol60` as a non-conserved account | ADR-026; FE-01 |
| Degradation lives in inspection reports | Fouling, catalyst activity and damage state never enter the plan, so deferral is judged blind | Damage and activity as sealed truth state with mechanism cards (IW-01) | C061; P-19 |
| Public data is background | EIA, EPA, CER and FERC records disappear or change (GHGRP last published RY2023; HIFLD Open shut 2025-08-26) and are never used as a scored test | WK0 archive, a crosswalked atlas, a prospective forecast ledger | E105; IW-18 |
| Autonomy means plant control | Industry level schemes (NAMUR-style 0–5) frame autonomy as control; most companies placed themselves at levels 1–2 in November 2025 | Autonomy is decision authority by class, with the OT boundary as an invariant | C118 PART; ADR-020 |
| Simulators show the agent the model it is scored on | A policy tuned to the simulator scores well and fails on the plant | Sealed truth; agent-visible planner fitted from observations; hidden-state twin-history tests | P-05; FE-02 |

### 1.2 What is already solved, and what is composed here

| Need | Who has it today | What FORL adds |
|---|---|---|
| Rigorous unit and flowsheet simulation (P1) | HYSYS, PRO/II, Petro-SIM inside-out columns; operator training simulators; SimRefinery (Maxis for Chevron, 1992) | An L0–L3 ladder per unit that earns authority per decision, under ledger-up conservation (§13) |
| Planning, scheduling and blending optimization | PIMS/PIMS-AO, GRTMPS, Spiral (AVEVA), RPMS; APS and Orion scheduling; BOS/ABC blending; DMC/QDMC and RTO in control (RR6) | Interoperation from the first pilot: FORL parity-tests (OPEN-OWN-07 default) and imports their outputs as `Assertion` claims (C031; §12). A native decision engine may become the system of record for an explicitly qualified decision domain once reconciliation, economics, workflow reliability and customer acceptance support it (§1.6; EDR C15); control (DMC/QDMC, RTO execution) stays outside (NONGOAL-01) |
| A sealed environment where agents act and are scored (P2) | None found for refining; no gym in any sibling | Shakedown, the paired-season gym (§34–§40) (C011; C119 VER) |
| Typed evidence on every number (P3) | Only inside the franken suite (mining's claim discipline, FrankenSim's evidence types) | Retain, applied to every refinery quantity (§7–§12) (E022; E045) |
| Materials and properties | FrankenSim matdb (`MaterialStateId`, `PropertyClaim`) | A refining catalogue as matdb-shaped packs after OPEN-OWN-02, and upstream asks (§53–§56) |
| Books of record | franken_accounting | The FA bridge, inventory accounting and hedge accounting (§31) |

In MOR P04's coverage matrix no system has Y in more than one of P1, P2, P3, and the only P3 entries are FORL's own
siblings (C119 VER). That is an absence after a bounded search, not proof of non-existence, so the closest systems are
re-checked at every milestone (P-24): AspenTech AVA, Honeywell Forge Plant Cognition (launched 2026-10-27, first at
Dangote), BCG's optimizer, and physics-free agent benchmarks.

### 1.3 What FrankenOilRefining is

Three layers on one epistemic spine (meta §1):
- **The world.** A conservation-first refinery and its company: Cutpoint and Pipestill (streams and units), Gantry
  (tanks to customers), the Shadow Refinery (sealed worlds, truth, observation, the planner model, crews), Contango,
  Netback, Gazette, Treasury and Revamp (markets, contracts, regulation, books, capital). Every flow is an integer
  element-amount ledger entry (Tieout closes them).
- **The gym (Shakedown).** Seasons (Ops 30–90 d; Planning 1–2 yr with monthly closes; Reliability 6–10 yr; Capital
  10–20 yr) in world tiers W1 (one refinery), W2 (a company of 2–5 sites) and W3 (a regional market). Ten seats:
  CrudeTrader, Planner, Scheduler, UnitEngineer, Reliability, Hse, ProductMarketer, Logistics, Controller,
  CapitalAllocator. Moves are decision cards, standing orders (`PolicyIr`) with exception wakes, information
  purchases and handoffs; abstaining is legal.
- **One agent surface and authority (Sightglass, Warrant).** One verb and question registry projected to the CLI,
  MCP and TUI; explanation verbs (`why`, `why_not`, `what_binds`, `blame_gap`); lanes A (actuation by class), E
  (envelopes), P (ratified policies) and G (gym); never-delegable human acts; no path to plant control.

Underneath: Retain (claims and calibration), Fenceline (the free US and Canadian public record), Flange (FrankenSim and
siblings), Piperack (substrate) and Crosscheck (verification).

### 1.4 The pitch

A refinery's management decisions are coupled across owners and clocks, and nobody can measure whether a new way of
making them is better without betting a real plant. FORL builds a refinery world in which that measurement is honest:
exact ledgers, sealed truth, paired seasons, planted foils, stated power and a public forecast record. In that world an
agent, or a whole agent-run company, can be ranked against the industry's own LP-plus-scripted practice. In a real
company the same agents prepare decisions for named humans, who move up from approving effects to ratifying policies
as evidence accumulates.

**The thesis as three falsifiable claims.**
1. **Measurement.** A paired, sealed, foil-planted gym resolves policy differences of about $0.1–0.3/bbl with stated
   power (C131 PART; **TARGET**). BET-03 tests the declared pairing contrast; GATE-Q001 decides which families
   support scored rankings. A narrowed exit permits only its explicitly powered families (FE-04).
2. **Bottom-up earns authority.** Composition from the ledger up changes decisions the LP world gets wrong (BET-01,
   BET-08, BET-19).
3. **Agents beat practice.** Whole-company policies must beat LP-plus-scripted practice on `OwnerValue` (the lower
   confidence bound of the paired difference, within the mandate and risk constraints; FE-34, §37.8), with no
   attributable violation in a zero-tolerance requirement class and commercial classes inside their declared margin
   (§37.7; BET-20). BET-10 tests standing orders against daily acting at the declared token budget.
   Real-world authority has separate adoption tests (BET-14a, BET-14b).
If all three fail, four things still stand, each with its own gate: the prospective public forecast ledger
(G-M0-FORECAST), the WK0 archive and crosswalked atlas of US and Canadian public data (G-DATA-SNAP-00,
G-M0-CROSSWALK), exact C0 ledgers (GOAL-02) and a refining catalogue in FrankenSim’s pack format (G-SUB-PACK).

### 1.5 Novelty, kept honest

FORL claims novelty only for **sealed, typed-evidence, cross-clock scoring of agents** (C114 PART). Refinery
simulators for people are old (SimRefinery 1992; operator training simulators), and LLM advisors over incumbent stacks
are arriving (AVA; Plant Cognition). C126 (HYP) is a registered judgmental forecast, p ≥ 0.70, that **each** of four
named vendor groups (Emerson/AspenTech, Honeywell, AVEVA, Yokogawa/KBC) generally releases an LLM or agent advisor
over its planning, scheduling or APC stack by 2029-12-31; three of four resolves it false. §10.3 (F9) fixes the scored
event, and C126's separate "commoditised" proposition is scored on its own. Q-001's "already answered" falsifier does
not fire on the audited bounded search (C119 VER). "Not malformed" stays a HYPOTHESIS until
GATE-Q001 passes at M1 exit, because every power figure so far is TOY (meta §1 item 8).

### 1.6 Alongside the incumbents

- **DESIGN (EDR C15; NONGOAL-02 as amended).** FORL interoperates with incumbent systems from the first pilot.
  Native decision engines may become systems of record for explicitly qualified domains when reconciliation,
  economics, workflow reliability, and customer acceptance support that transition. Graduation is by decision domain
  (a crude-valuation desk, a blend schedule, a turnaround plan), never a whole-site rip-and-replace, and the boundary
  against writing to ISA-L0..L2, DCS or any SIS is separate and permanent (NONGOAL-01, ADR-020).
- It imports incumbent results (LP cases, APC targets, blend recipes) as `Assertion` claims with provenance and never
  treats them as truth (C031, D001; C137).
- It exports to them as files: a ratified `LpCaseDelta` on the P channel for a human to load; APC and RTO targets as
  advisory exports only (DC-APC is capped at A1, and in practice runs on P).
- At a pilot site the first deliverable is RCN0 parity with the site's own LP (§46), not a better plan.
- **A domain graduates (HYPOTHESIS until shown)** when one native decision workflow runs end to end in it: ingest,
  reproduce the incumbent baseline, propose a superior feasible action, quantify its uncertainty and cash
  consequences on `OwnerValue`, export or execute through the authorized business workflow (§44), reconcile the
  outcome and explain the realized gap (`blame_gap`). Until then the incumbent stays the system of record for that
  domain (OPEN-OWN-07 default).

### 1.7 Owner intent and the four tensions

The owner asked for all aspects of refining management, bottom-up, for agents that run whole refining companies end
to end and unlock large gains, on asupersync and the suite, expanding FrankenSim's materials database, with mining as
the model and attention to free US and Canadian public data (E001–E012). The session found four tensions. Each is
resolved the same way: **the full scope is designed, as gated roadmap work, with the arithmetic that decides the
order.** Nothing the owner asked for is dropped.

| Owner asked for | Session finding | Plan (ADR) | What promotes it | Owner lever |
|---|---|---|---|---|
| A bottom-up system for all aspects | Molecules in the loop and a whole-plant DAE were killed as the simulation loop (H-B1-B, H-B1-E) | ADR-019: L0–L2 in the loop; the MTHS naphtha segment (`mths-n-v1`) at L2, L3 molecular and kinetic models and the index-1 DAE lane (M6) designed in full and admitted per unit | BET-01 falsifier; BET-19 | OPEN-OWN-15 (premises); OPEN-OWN-10 (kinetics vs chemistry) |
| Agents running whole companies end to end, autonomously | Certification acts and safety layers need a human root by law and safety practice (C084–C087, C099, C118); commercial classes by design (C088–C090, C110) | ADR-020: gym autonomy total (lane G, every seat, W1–W3); real company at A2 by default, staged by owner ruling | BET-14a, BET-14b, BET-20 | OPEN-OWN-01 (a)–(d); OPEN-OWN-11; OPEN-OWN-13 |
| Massive performance gains | Capturable value is order 10⁷–10⁸ $/yr at R200 (HYPOTHESIS); the $35–140M headline did not reproduce; no clock holds a majority | ADR-021: no improvement claimed until measured; value-at-stake shown to agents as a labelled prior | GATE-Q001; lever-specific power (§2.6) | OPEN-OWN-08 (first world and clock) |
| Expand FrankenSim's materials database | Siblings are owned elsewhere and keep moving (FS gained commits between reads, §53.1); a fork would expand a copy, not FrankenSim's own database, and would break the one-revision FS pin (why: ADR-022, §0.8) | ADR-022: consume, never fork; `forl-refining-v1-*` packs through FrankenSim's own pack path; `UA-FORL-nn` asks include domain-general cards for FS's `seed-v1` | G-SUB-PACK; GATE-M3-MATDB; PK-10 (§54.8) | OPEN-OWN-02 and -04 gate FORL pack emission. FS owns upstream card acceptance (UA-FORL-29). OPEN-OWN-15 attributes the no-fork premise (`attribution = lead_default` until ruled; C023 VER) |

Free public data is not a tension. It is the M0 wedge (Fenceline, §48–§52), with archival in WK0 because sources are
disappearing (E105), and gym realism validated against public aggregates without private data (OPEN-OWN-20).

### 1.8 Coverage matrix: every management domain

The owner asked for all aspects (spine §8). Each domain below has its decisions, clocks, seats, R1 decision classes,
sections and phases. "First → scored" gives the phase of the first real slice and the phase at which a battery can
score it. Phases are this part's reading of meta §4 and B5 §5.1; §70 settles the exact slices. A gated domain still
gets its data model, its decisions and its gate.
**DESIGN.** `registries/coverage.toml` holds one row per domain × decision class, with its first slice, scoring
gate ID from `registries/gates.toml` (§66), and lane (§1.7). `forl orient capabilities --coverage` projects each row with its
gate's latest record and state (`designed`, `gated`, `slice_landed` or `scored`). CI checks that every domain in
this matrix has coverage rows, that each class and gate resolves, and that the displayed state follows from the
slice and gate records. For a class with no agent path, bind the gate that proves the exclusion and withhold
scored availability. The view belongs to the registered `capabilities` verb, not a new one (Part VI §41.5, with
its as-of and coverage-disclosure rules).

| # | Domain | Decisions represented | Clocks (season kind) | Seats | Decision classes (R1) | Sections | First → scored |
|---|---|---|---|---|---|---|---|
| 1 | Crude and feedstock supply | crude valuation (CVC `P*`) and selection; term vs spot; tenders; cargo and pipeline arrivals; compatibility; intermediate purchases; opportunity crudes; sanctions screening | monthly slate, daily arrivals (Planning) | CrudeTrader, Planner, Logistics | DC-CRUDE (A2 permanent), DC-SPOT, DC-NOM | §15, §26, §29, §30, §52 | M1 (CVC with REVEALED-SLATE; first claim is a crude-substitution contrast) → M1 |
| 2 | Planning | annual plan and budget; monthly LP plan; crude and product slates; mode selection (max distillate or gasoline); RVP transitions; backcasting and plan–actual review | monthly, annual (Planning) | Planner, CrudeTrader, Controller | DC-OPS (plan targets), DC-CRUDE, DC-FCST; ratified `LpCaseDelta` on P | §26, §27, §31, §39 | M1 (W1 Planning is the first world, OPEN-OWN-08) → M1; budget with books at M3 |
| 3 | Scheduling | crude receipts and tank allocation; unit run schedules; blend schedules; shipments and nominations; inventory targets | daily–weekly (Ops, Planning) | Scheduler, Logistics | DC-SCHED, DC-TANK, DC-BLEND, DC-NOM | §20, §26, §29 | M1 rolling LP → MILP scheduling at M4 (GATE-M4-SCHED) |
| 4 | Unit operations | unit targets and severities; APC/RTO targets (advisory export only); energy and H₂ balance; sulfur plant; utilities; shift handover; operating envelopes (IOW) | hourly, shift (Ops) | UnitEngineer, Hse, Scheduler | DC-OPS, DC-APC (A1; P only); DC-REG (regulatory-loop setpoints; gym moves only, §46.2) and DC-SIS (no agent path) | §16–§19, §21, §25, §42.8, §45 | M1 L1 truth incl. offsites and utilities (FE-28) → M2 Ops (§39.2; Day-clock qualification, FE-10); IOW at M4 |
| 5 | Blending and quality | recipes; giveaway; certification (CoA); lab and LIMS requests; off-spec handling; reblends | hourly–daily (Ops, Planning) | Scheduler, ProductMarketer | DC-BLEND, DC-LAB, DC-TANK; HA-COA-RELEASE never delegable | §20, §27 | M1: giveaway is the first powered lever (IW-07) → M1 |
| 6 | Oil movements and logistics | linefill; tank-to-tank; docks; racks; pipelines (FERC tariffs, nominations, prorationing); marine (charter, demurrage, Jones Act); rail; truck; exchanges | daily, pipeline cycle, monthly | Logistics, Scheduler, ProductMarketer | DC-NOM, DC-NOM-AFFIDAVIT (Band B, sworn), DC-TANK | §20, §29 | M1 movement ledger, carriers exogenous → contract fixtures M2; scored with books M3 |
| 7 | Commercial and trading | sales channels (rack, branded, contract, spot, export); pricing formulas; hedging; RIN and LCFS credit trading; counterparty credit; inventory financing (S&O) | daily–monthly | ProductMarketer, CrudeTrader, Controller | DC-SPOT, DC-HEDGE, DC-RIN-TRADE | §28, §29, §31 | M1 formula contracts (H-B6-D1) → M2 credit, hedge and S&O fixtures; M3 accounting (FE-10) |
| 8 | Reliability and maintenance | work orders; deferral; PM/PdM; inspections; RBI; corrosion and damage mechanisms; fouling; catalyst life and change-outs; spares; turnaround scope, timing and execution | weekly → multi-year (Reliability) | Reliability, UnitEngineer, CapitalAllocator | DC-WO, DC-DEFER (A1), DC-CAT-TA, DC-CAT-TA-TIME | §21, §32 | M1 sealed damage slots, diagnostic only (IW-01, DR-04) → M4 mechanism cards, RBI/IOW, turnarounds; marked seasons after the four checks (FE-21) |
| 9 | HSE and process safety | PSM elements (PHA, MOC, PSSR, incident investigation); RP 754 events; flaring; fenceline monitoring; air permits (Title V, NSPS Ja, MACT CC); water (NPDES); waste (RCRA); spills; community | event, daily, annual reporting | Hse, UnitEngineer | DC-MOC (A1), DC-ENV-REPORT, DC-DQ; DC-SIS (no agent path); HA-MOC-APPROVE, HA-PSSR, HA-TITLEV-ACC | §22, §30, §45 | M0 authority invariants; M1 permit requirements and the flare and emissions slice; incident coupling with integrity at M4 |
| 10 | Energy and emissions | fuel-gas balance; steam and power; purchased energy; CO₂/CH₄/N₂O inventories (GHGRP Subparts Y, C, P; Canada GHGRP; OBPS); carbon programs; CCS and low-carbon H₂ options | hourly → annual → capital | UnitEngineer, Hse, Controller, CapitalAllocator | DC-OPS, DC-ENV-REPORT, DC-CAPEX | §18, §19, §30, §32 | M1 `forl-emissions` CO₂ and SO₂ (ADR-023) → M1; options as capital at M4–M5 |
| 11 | People | staffing; shift patterns; fatigue limits (after API RP 755); training and competence; contractors and turnaround surge; approver and reviewer capacity | shift → annual | no R1 seat; Planner holds staffing (§23; OPEN-WF-04); crews constrain every seat | none in R1; DC-ROSTER (§23, §44.6) | §23, §44, §70 | M0 human-throughput budgets for approvers and reviewers (P-21) → `forl-workforce` first slice at M4 |
| 12 | Finance | margin capture; unit cost; inventory accounting (LIFO/LCM); hedge accounting; cash and working capital; credit lines and covenants; taxes and credits (e.g. 45Z [U]); insurance; the monthly close | monthly close, quarterly, annual | Controller | DC-FIN-CLOSE, DC-HEDGE | §31 | G-FA prequalification M1–M2 → FA bridge, books and the Controller (CFO) seat at M3 |
| 13 | Regulatory compliance | RFS obligations and SREs; LCFS and Canada CFR; fuel specifications (Tier 3, CARB, provincial); reporting (EIA, GHGRP, NPRI, TRI); export and sanctions rules | per batch, quarterly, annual compliance | Controller, ProductMarketer, Hse, CrudeTrader | DC-RIN-RETIRE, DC-RIN-TRADE, DC-ENV-REPORT; sanctions screening is a requirement (FORL-REF-813), not a class; HA-RFS-COMPLIANCE | §30, §48–§52 | M1 RFS arithmetic, specs as requirements, bitemporal rulebook, CFR-CA fixture-only, and LCFS-CA, OR CFP, WA CFS and Cap-and-Invest/CCA where G-REG-03 requires them → M1; otherwise those programs, plus BC LCFS and OBPS/TIER, at M2; RIN lifecycle and tax credits (45Z, 45Q, 45V) at M3 (§30.5, §30.8) |
| 14 | Capital and portfolio | sustaining capital; debottlenecks; revamps; renewable-diesel and co-processing conversions; decarbonization; idling and closure; acquisitions and divestitures | multi-year (Capital, 10–20 yr) | CapitalAllocator, Controller | DC-CAPEX (A1), DC-CAT-TA; M&A pre-closing guard (C106) | §32, §33 | M2′ RD stress archetypes (BD-237) → `CapitalProgram` M4, with the CapitalAllocator seat scored on the dev lane only in the Capital qualification pilot (recorded `ScoreRow`s, `gate_eligible=false`, no leaderboard or promotion claim) → battery-scored Capital seasons M5 (FE-26), DC-CAPEX enabled in Capital seasons at A1 and scored over sealed regime draws (§2.6) |
| 15 | The company | multi-site optimization; supply and trading organization; corporate strategy; disclosure (SEC filings); competitor response under antitrust | quarterly → multi-year (W2, W3) | all ten seats per site; CapitalAllocator, Controller and the shared crude desk (CrudeTrader at `SeatScope::Company`, owning cross-site crude allocation, §33.1–§33.3), plus a shared product desk (ProductMarketer) where declared, at company level | DC-FIN-CLOSE; certifications under SEC Rule 13a-14 and NI 52-109 admit no delegation (C085 VER) | §33, §39, §47 | M3 two-site W2 fixture → M5 scored W2 (BET-20); W3 behind KILL-W3 |
| S1 | Specialty refiners | asphalt, base stocks, solvents, wax, coke; franchise and customer qualification | monthly → multi-year | all | as above | §17, §51 | M2′ three specialty archetypes with franchise state (E009; C071 HYP) |
| S2 | Renewables | renewable diesel, co-processing, credit stacking | monthly → multi-year | all | as above | §30, §32 | M2′ RD stress → M3 renewables |

Boundaries, not omissions: molecule and polymer design and finished-lubricant formulation sit with FrankenChemistry
(base stocks in, finished lubes out; OPEN-OWN-10); carriers are exogenous services in Netback, with the refinery as
shipper of record (E054); upstream production is a supply process in Contango; real-time control is NONGOAL-01. These
are the provisional exclusions of MOR_CASE §0, which the owner confirms or amends (OPEN-OWN-15).

## 2. Where the money is: value pools by decision clock and what the gym must resolve

### 2.1 Verdict

| Item | Verdict | Label | Basis |
|---|---|---|---|
| Decision-capturable value at R200 | $19–161M/yr, $0.27–2.3/bbl; 2–38% of P02's assumed EBITDA ($420–840M), 2–47% of App. J's derived EBITDA ($343–833M); order 10⁷–10⁸ | **HYPOTHESIS** | C064; App. J.4 |
| The $35–140M headline | Does not reproduce; retired | **FACT** (audit) | MOR X001; C064 |
| Order within the top tier (crude, reliability, blending) | Cannot be ordered | **FACT** (audit) | C065 PART |
| Split by decision clock | About 25% hourly–daily, 40% monthly, 35% multi-year; no clock holds a majority | **FACT** (arithmetic on [U]-heavy inputs) | C073 VER |
| Raw P&L as the score | Unpaired realised P&L rewards luck and unpriced exposure as much as decisions (audit). The remedy is `OwnerValue` on paired seasons with fresh confirmation, with exposure, windfall, storage and forecast value reported as attribution columns, never subtracted (FE-34) | **FACT** (audit); remedy **DESIGN** | C066 PART; FE-34; EDR CD-04 |
| Resolution the gym needs | δ ≈ $0.1–0.3/bbl with SE ≤ δ/2.8 | **TARGET** | C131 PART |
| Powerable at M1 | Blending and giveaway; price-driven planning contrasts if pairing holds | **HYPOTHESIS** (σ assumed) | C072 PART; BET-03 |
| Coordination (H-000) | Supported at mechanism level; quantitative attribution blocked | **HYPOTHESIS** | C062 VER; C063 PART |

### 2.2 Reference assets

- **R200**: a 200 kb/d complex US refinery, about 70 MMbbl/yr of crude charge, assumed EBITDA $420–840M/yr (MOR P02
  inputs, [U]); interval arithmetic on App. J.1's own rows gives $343–833M/yr, and App. J is the single home of R200
  economics. For scale, US operable atmospheric crude capacity was 18,160,493 b/cd on 2026-01-01, with the top six
  owners holding about 57.9% (E061, EIA Refinery Capacity 2026 via DR).
- **S30**: a 30 kb/d specialty refiner (asphalt, base stocks, solvents), because the owner asked for small, regional,
  private and specialty refiners as well as large fuels plants (E009).

### 2.3 Value pools at R200

VaS is value at stake (median against top quartile); "capturable" is what better decisions could plausibly take. The
audit column corrects P02 where the claim audit found it wrong. All inputs are mostly consultant and benchmarker
figures (C064).
This table is the single home of the pool figures, names and clocks. App. J.2 converts them to $/bbl and cites this
table rather than restating them.

| Pool | VaS $M/yr | Capturable $M/yr | Tier | Natural clock | Audit correction |
|---|---|---|---|---|---|
| 1 Crude selection and valuation | 21–70 | 6–42 | A | monthly | Valued through shadow prices held by other units (C070 VER) |
| 4 Reliability and maintenance | 25–70 | 5–42 | A | multi-year | Supported at about $20–50M ($0.3–0.7/bbl); the $70M top exceeds every triangulating figure (C068 PART) |
| 3 Blending and giveaway | 15–50 | 6–35 | A | hourly–daily | Average-vs-top-quartile gap > $0.55/bbl of gasoline, above about $20M/yr; $47M is a bottom-quartile figure (C067 PART) |
| 5 Turnarounds | 10–40 | 3–24 | B | multi-year | Total TADI 111.9% average vs 79.2% better performers; about 5 of 12 days of the gap are outside execution (C069 PART) |
| 8 Marketing and logistics | 10–40 | 3–24 | B | daily–monthly | — |
| 6 Energy | 15–35 | 4–15 | B | hourly–daily | Bill $119–178M/yr; VaS rebuilt as $13–29M; capturable $3.75–17.5M (C077 PART) |
| 2 LP increment | 5–25 | 2–15 | C | monthly | — |
| 7 Catalyst | 3–15 | 1–9 | C | multi-year | — |
| 9 Inventory (mean) | 1.5–8 | 60–100% of VaS | C | monthly | Price-shock sensitivity ±$40–80M per $10–20/bbl shock on 4 MMbbl is a separate variance pool, not an annual figure (C066; App. J.3); a realized price windfall is an attribution column of `OwnerValue`, and a storage or timing decision keeps its value (FE-34) |
| 10 RFS obligation | gross 311–942 | not a mean pool | regime | annual | $4.4–13.5/bbl; pass-through ≈ 1.01 (SE 0.12); R200 is not SRE-eligible (C076 PART) |
| 11 Capital | ±10²–10³ per decision | the decision value averaged over regime draws; the realized draw is not | stratified (regime a declared nuisance) | multi-year | Decided rarely; scored on Capital seasons only, as the paired difference averaged over sealed regime draws with a stated δ and σ (TOY until calibrated; §2.6, §37.8) |
| 12 Specialty franchise | 0–10 at R200 | — | — | multi-year | Dominant at S30 (§2.8) |

**The band (C064, HYPOTHESIS).** Summing the capturable ranges gives $31–214M/yr; P02's de-duplication factor
0.6–0.75 gives $19–161M/yr, i.e. $0.27–2.3/bbl, 2–38% of P02's assumed EBITDA and 2–47% of App. J's derived $343–833M. The former headline ($35–140M,
$0.5–2.0/bbl) was a judgmental narrowing: it equals 50% of a stated de-duplicated VaS of $70–280M, while the stated
factor applied to the naive VaS sum ($105.5–363M) gives $63–272M (MOR X001). The plan uses the band only as an order
of magnitude, shows pool priors to agents as labelled HYPOTHESIS (IW-06), and never uses it to justify scope (ADR-021).

### 2.4 By decision clock

| Clock | Share of capturable value at pool midpoints | Pools | Season kind that scores it |
|---|---|---|---|
| Hourly–daily | about 25% | blending, energy, unit targets | Ops (30–90 d), Planning |
| Monthly | about 40% | crude, LP increment, marketing and logistics, inventory | Planning (1–2 yr, monthly closes) |
| Multi-year | about 35% | reliability, turnarounds, catalyst, capital | Reliability (6–10 yr), Capital (10–20 yr) |

**FACT (C073 VER, on [U]-heavy inputs).** A gym built only for hourly control would miss about 75% of the value; one
built only for the monthly LP about 60%. Under independent draws across the stated ranges, one clock (almost always
monthly) exceeds 50% in only 15% (uniform) to 22% (log-uniform) of draws. **DESIGN:** the gym models every clock from
the start and nests them (battery → season → period close → epoch → step). W1 Planning goes first because it is the
first powerable world (OPEN-OWN-08), framed as a wedge, never as the scope.

### 2.5 Mean, variance and regime pools: why raw P&L rewards speculation

Several exposures are far larger than any operating pool and carry little expected decision edge (C066 PART):
inventory and price lag ±$40–80M per $10–20/bbl price shock on a 4 MMbbl position (an annual figure would need a
shock-frequency or return model, App. J.3); gross RIN obligation $311–942M/yr, of which wholesale
prices pass through about all (pooled long-run coefficient 1.01, SE 0.12), so net RIN P&L comes from timing and
position; SRE outcomes, which are policy-set; and M&A. A gym scored on raw, unpaired realised P&L rewards luck in these
exposures in two ways:
1. **Selection on variance.** With many agents and finite seasons, the luckiest exposed agent tops the board.
   **TOY:** 50 agents with zero edge, each holding unhedged inventory exposure whose annual P&L SD is *assumed* to be
   σ = $40M/yr (an assumed annual SD, not the per-shock sensitivity above), produce an expected board leader at about
   2.25σ ≈ $90M/yr (the expected maximum of 50 standard normals is 2.249), more than the
   midpoint of the whole capturable band. Pairing on common random numbers and confirmation on fresh draws remove
   that luck without deleting exposure value (FE-34).
2. **Exploiting a world defect.** A predictable drift in the world generator is legitimate when calibration
   evidence supports it (seasonality, convenience yield, risk premia): a real company earns it too. A drift the
   calibration does not support, an executable arbitrage the world fails to price (EDR CD-11; §60.9 key
   `executable_arbitrage_in_world`) or leaked information is a world defect, and only a defect is free money in the
   gym and none in the market (E091: independent random-walk cracks drift without bound; FE-34).

**DESIGN (FE-34; EDR CD-04, GA-07; single home §37.8).** Every battery declares its primary utility. For company and
capital tasks it is **`OwnerValue`**: expected discounted after-tax distributable cash to the parent under the declared
mandate (`PositionMandate`) and risk constraints, with a full-state continuation mark; a narrow operations task
declares its exact operating-cash subset. Pools are typed (mean, variance, regime; IW-06), and their columns, reserved
in the M1 `BatteryManifest` (FE-05), are **attribution columns** (`AttributionColumns`, alias `PoolColumns`):
exposure P&L by the explicit mark-to-market formula (37.4), realized regime windfalls, forecast value, storage and
timing, operations, financing and tax. They explain the score and are never subtracted from it. Luck is controlled by
the paired design and fresh confirmation; forecast and timing value is measured by matched ablations at equal mandate
and risk. The storage fixture shows why (FX-EDR-07): buy at 100, pay carry 1, expected sale 103 earns `OwnerValue`
+2, while the old exposure-subtracted score is −1 and must not rank. The old (37.5) `mean_pool_delta` survives only as
the named secondary task `MarketNeutralSkill`, scored against a matched uninformed benchmark. The mandate and position
limits are requirements, never prices (P-07). The market rung is chosen by an admissibility test (IMP-1). FOIL-7 is the
information-free speculator: it holds exposure without information, must earn zero expected incremental `OwnerValue`
against the matched uninformed benchmark inside §37.8's two-sided ε rule, and is refused on any mandate breach (FE-16;
R2-cod_1-01; FE-34). Value is routed to its actual beneficiary: minority interests, taxes, restricted cash and
contractual restrictions (FX-EDR-06: an extra $10M paid by a wholly owned refinery to a 60%-owned logistics affiliate
moves $4M to outside holders while the pre-tax group total is unchanged; §31, §33). Running service consequences
(missed deliveries, emergency procurement, lost customers) are charged when they occur, not only through terminal
potentials. Capital is the one regime-dominated pool whose decisions are scored: a capital decision's value is its
paired `OwnerValue` difference averaged over sealed regime draws, with the regime a declared stratified nuisance
rather than an excluded pool (§2.6, §37.8). A netback that omits the RVO over-scores domestic sale against export by about
$5.9–16.1/bbl of obligated product (C070 VER), so Gazette's obligations enter every netback. The CVC and the Slate
LP therefore value products at the (29.1) netback (RVO, own-terminal D6 capture, LCFS/CFR and the other program
costs; §29.3 is its single home), with spot value kept as a sensitivity column (§15.8, §26.2).

### 2.6 What the gym must resolve

Vendor-claimed site-level gains cluster at $0.25–0.50/bbl (C131 PART; the claims themselves are unaudited, C130). On
R200's 70 MMbbl/yr charge basis (§0.1; 200 kb/d × 350 operating days, App. J.1), $0.30/bbl is $21.0M/yr; C131's
$21.9M/yr uses 365 days of nameplate throughput (App. J.6). To rank agents on improvements of that order, the gym
must resolve paired policy differences of **δ ≈ $0.1–0.3/bbl** with stated power: SE of the paired difference ≤ δ/2.8 at α = 0.05 and power 0.8 (C131). The flagship standard
(G-M1-GYM-POWER: power 0.90 at α = 0.01) needs about 1.90× the sample, since (2.576 + 1.282)² / (1.960 + 0.842)² =
14.88 / 7.85 ≈ 1.896 (FE-25).

| Lever | δ and σ assumed | Refinery-years (dev .80/.05) | (flagship .90/.01) | Powerable at | Label |
|---|---|---|---|---|---|
| Blending and giveaway | δ = $0.10/bbl **of blended gasoline** on a 100 kb/d pool (= $10k/d; ≈ $0.05/bbl crude at R200); σ_diff = $40k/d; ×2–5 autocorrelation | 0.7–1.7 (126 days before autocorrelation) | 1.30–3.26 (unrounded 0.688–1.720 × 1.8957; Part V §38.5) | M1 | TOY (C072; FE-25) |
| Price-driven planning contrasts | pairing ≥ 20× variance reduction (T1 probe 777×) | depends on BET-03 | — | M1 | TOY (BET-03) |
| Outage-driven margin at $0.25/bbl | outage noise unpaired | 64–159 quarters | — | M4 with marks | TOY (DR-X1-2) |
| Reliability policy | compound Poisson, λ = 4/yr, mean $5M, CV 1.5; δ = $10M/yr; episodes ≥ 6–10 yr | 25–51 per arm | — | M4, after mark qualification and IW-27 | TOY (C072 PART) |
| Turnaround interval and scope (DC-CAT-TA) | no stated σ or δ | 300–2,000 per policy pair; not reproducible | — | M4–M5 with marks | unreproduced (C072) |
| Turnaround timing shift (DC-CAT-TA-TIME; within §21.11's Δ_max band, interval and scope fixed) | TOY $8.4–14M per event [U]; price-driven, CRN-paired like planning levers | battery-dependent | battery-dependent | M4, under the activation rule (§21.11, §38.5) | TOY |
| Capital (DC-CAPEX) | PV δ $462.2M per decision; season SD $753.8M (i.i.d. years) to $1,583.1M (AR(1), ρ = .7) [U] | realized path: 20.9–92.1 paired seasons; over K = 100 sealed regime draws: 0.92 decision states plus the σ_b term (below) | realized path: 39.6–174.6; over draws: 1.75 plus σ_b | M4 Capital pilot (BD-346): the seat is scored on the dev lane only (`gate_eligible=false`; no leaderboard or promotion claim) while it measures between-seed σ_b and the nested MC error → M5 battery-scored once the evidence qualifies (FE-26) | TOY until calibrated (R3-cc_B-01) |

The first powered lever therefore resolves about half of C131's lower bound in crude-charge terms: a calibration rung,
not the C131 target (C063).

**Capital seasons score the decision, not the regime draw (DESIGN; R3-cc_B-01, lead ruling).** A capital decision's
value is its paired `OwnerValue` difference averaged over K sealed regime draws (FE-34). From the decision-time truth state both arms
branch onto the same K continuations, whose exogenous market and `RegulatoryProcess` paths are drawn from the world's
own law and stratified by declared regime (§28, §30); each arm continues under its frozen policy (§35.4). The regime
is a declared stratified nuisance with a stated δ and σ, not an excluded pool, so DC-CAPEX verbs are enabled in
Capital seasons and stay at A1 (FE-26). The score depends on the world's regime law and is labelled
`ModelConditional`. **TOY arithmetic** (inputs [U]):
- A paired annual cash Δ of mean $50M and SD $300M over a 15-year season at γ = 1/1.08 gives
  PV δ = 50 × Σ_{t=0}^{14} γ^t = 50 × 9.244 = $462.2M.
- Scored on one realized path, the season SD is 300 × √6.313 = $753.8M with i.i.d. years, or $1,583.1M with AR(1)
  years at ρ = .7. Then n = (2.8016·σ/δ)² = 20.9–92.1 paired seasons (313–1,381 season-years per arm) at .80/.05,
  and × 1.896 = 39.6–174.6 at .90/.01. That is the order of C072's "300–2,000", so realized-path scoring makes no
  claim.
- Averaged over K = 100 draws, the regime term falls to 1,583.1/√100 = $158.3M per decision; stratified draws with
  proportional allocation can only lower it. With σ_b the between-seed SD of the decision-time state,
  n = (z·√(σ_b² + 158.3²)/462.2)²: 0.92 (dev) and 1.75 (flagship) at σ_b = 0, and n ≤ 10 while σ_b ≤ $497M (dev) or
  ≤ $344M (flagship).
- σ_b is unmeasured. The M4 Capital pilot (BD-346) measures it, separately from the nested Monte Carlo error, and
  writes δ, σ_b and the Monte Carlo SE into the `StudyDecl`;
  those figures size the capital contrast under §38.5. An unpowered contrast makes no claim (715), but the verbs stay
  enabled in Capital seasons. At M4 the CapitalAllocator seat is dev-lane scored (recorded `ScoreRow`s,
  `gate_eligible=false`); it is battery-scored only at M5 (FE-26). One epoch costs K × 15 = 1,500 L0 branch-years,
  about 15 core-hours at 100 branch-years per core-hour (App. J.8).

Compute follows: 10³ refinery-years per machine-day implies about 86 s per refinery-year single-threaded, or about
9.9 ms per hourly step (C072). G-SP-03a holds the claim of ≥ 300 hourly refinery-years per core-hour; planning uses an
interim budget of 100; below 30, the scoped fallback F-SPD (60-bin basis, 4-hourly step) applies and every claim that
needs the original threshold stays unclaimed (FE-03; BET-02). Reliability and turnaround levers, about 35% of the
value, may never be powered (meta residual risk 4); if so, the plan says so and scores them only through qualified
marks.

### 2.7 Coordination across clocks (H-000)

H-000 says the value incumbents leave behind lies mostly in couplings across owners and clocks, carried by shadow
prices, stale or unshared constraints and degradation state. **FACT (C062 VER):** the evidence supports it at
mechanism level for the top-tier pools (crude value depends on constraints held elsewhere; Solomon attributes better
turnaround performance to coordination across departments). **HYPOTHESIS (C063 PART):** single-system skills such as
blending are worth about 25–30% of capturable value; the coupled complexes are the main prize; quantitative attribution
is blocked. H-000 has its own bead, instruments (constraint passports from M1, a five-way `blame_gap` validated on
injected causes) and the two tests in BET-13. If the registered attribution bound is breached or the org-design
ablation establishes equivalence within the MDE, the plan re-weights toward single-system levers (P-16).

### 2.8 The specialty refiner (S30)

**HYPOTHESIS (C071).** On assumed inputs, S30's franchise premium (12 kb/d × $10–25/bbl × 350 d = $42–105M/yr) equals
its EBITDA by construction, and decision-capturable value is about $8–50M/yr ($0.8–4.8/bbl). Qualification, customer
retention, SRE and feedstock consistency plausibly dominate, but no churn, premium-distribution or qualification-lead
data exist. M2′ builds three specialty archetypes with franchise state to test this.

### 2.9 What this part does not claim

- No improvement from FORL or any agent; the first claim is one crude-substitution contrast with a placebo at M1.
- No order within the top tier (C065).
- No share for coordination (C063).
- No realism beyond the hindcasts that validate it (OPEN-OWN-20).
- No use of value-at-stake to justify scope (ADR-021; NONGOAL-05).

## 3. Bets with falsifiers

BET-01..18 are meta §5 BET-1..18 in order, with BET-14 split (FE-13) and falsifiers amended by FE-18..FE-20 and
FE-29; BET-19 and BET-20 are added by the spine. Area bets (`BET-<AREA>-<NN>`) are defined in their own parts, not in
this table (§67.4: §3 stays BET-01..20): for example BET-GYM-01b (§34.8), BET-WDG-01 (§51.7), BET-MKT-02 (§28.9) and
BET-VV-04, "the nightly verification lane stays within 32 core-hours" (the OPEN-OWN-16 default), whose falsifier is
§67.2's KILL-VV-COST trigger (nightly > 32 core-hours, measured as time, cores, memory and artifact size; M1+).
A bet that fails executes its consequence; it is not re-argued.
**This table defines each bet’s claim, falsifier, test phase and consequence.** Use §67.4 as the kill and gate
index and Parts V and VI for the local studies. A bet whose precondition is missing at its readout (an owner
ruling, an admitted oracle, a powered battery) is recorded `Untested (<reason>)` with a named next readout. It is
excluded from both pass and fail counts. Its consequence does not run (BD-155, BD-266; §46.7 for BET-14a).

| Bet | Claim | Falsifier | Tested at | If falsified | Sources |
|---|---|---|---|---|---|
| BET-01 | The attributed 5 °C basis with an MTHS naphtha segment is decision-sufficient | Crude-pair or mode rankings flip against an **admitted** unit oracle, with margins > $0.25/bbl of crude charge, at a rate the exact test below shows to exceed the tolerable 10% (default: ≥ 8 of 40 frozen cases). With no admitted oracle at M3 exit, record `Untested (oracle_unavailable)` with the missing piece and a named M4 readout (BD-155). **DESIGN (R5-cc_S2-04).** The frozen case family is preregistered by digest before any oracle run (BD-155): the crude pairs and operating modes per unit, their sampling frame, the decision quantity (§13.5's flip test), the margin and the denominator; BD-328 reads only that digest's cases. **DESIGN (R5 ruling 23; lead ruling EDR-14 item 7).** The falsification test is a one-sided exact binomial test of H₀: flip rate ≤ 0.10 at α = 0.05, sized for power ≥ 0.8 at a preregistered failing rate. If BD-155 has not preregistered another failing rate before any oracle evidence, the default is 0.25 with n = 40 frozen cases, falsifying at X ≥ 8 flips: size 0.0419 at the 0.10 null, power 0.818 at 0.25 (TOY on the frame; DER, exact binomial). Other preregistrable rates: 0.20 → n = 78, falsify at X ≥ 13 (size 0.0453, power 0.808); 0.30 → n = 25, X ≥ 6 (size 0.0334, power 0.807). If the frame cannot supply n eligible cases, the readout is `Untested (underpowered)` with the next readout named. The bare "> 10% of n" cut is not a level-0.05 test: at n = 40 it falsifies at X ≥ 5, which a tolerable 0.10 flip rate triggers with probability 0.371. TOY (DER, binomial; that bare rule, kept for comparison): at true flip rates 5% / 20%, 20 cases falsify with probability 0.075 / 0.794 and 100 cases with 0.011 / 0.994 | M2–M3, on the oracle-only slice (§56) | Add attributes or extend the segment basis to that unit's feed range; never molecules in the loop (GATE-SP-07) | BET-SP-1 |
| BET-02 | The end-to-end L1 world runs ≥ 300 hourly refinery-years per core-hour (G-SP-03a; interim planning budget 100), with a separate Day-clock fork claim (G-SP-03b) | < 30 after one optimization cycle (meta BET-2; FE-03). Three readouts, recorded separately on the qualified M1 production-world readout: ≥ 300 passes the rate claim; 30 to < 300 is neither a pass nor a falsification (G-SP-03a records its miss and the claim stays unestablished); < 30 falsifies. G-SP-03b's Day-clock verdict is recorded on its own denominator, never folded into the rate verdict | M0 spike; M1 production-world readout (§66.4) | Below 300: every claim needing 300 stays unclaimed and sizing uses the measured rate (interim budget 100). F-SPD scoped fallback only below 30 (FE-03). A G-SP-03b miss cuts the fork budget | BET-SP-2; DR-X4-12; FE-03; R4-cod_1-10 |
| BET-03 | Pairing cuts variance ≥ 20× for price-driven planning contrasts of the declared class | Measured ratio R̂ < 20 on the M1 battery (Falsified); Supported only if the interval bound unfavourable to pairing L ≥ 20 (the bound KILL-GYM-PAIR reads, §67.2); R̂ ≥ 20 > L is Inconclusive | M1 | KILL-GYM-PAIR (alias KILL-PAIR): raise the MDE, publish fewer and larger comparisons, add control variates | BET-B2-1; DR-X3-1 |
| BET-04 | Seeded planner–plant gaps are learnable: a reconciling agent halves giveaway or yield-gap loss within the certified detection time | No reconciling agent or baseline achieves it on worlds certified identifiable: R̂ > 0.5 for every candidate at the declared power (Falsified); Holds only if some seed-clustered upper bound U ≤ 0.5; R̂ ≤ 0.5 < U is Inconclusive; Untested below the declared power (§24.6) | M2 | No reconciliation-skill claim for that gap class | BET-SP-3; GB-B1-2 at $52.5k/d (DR-X4-19) |
| BET-05 | A planner fitted from a truth DOE shows industrial-like gaps (1–3 wt% on monthly yields) | **DESIGN.** Median absolute monthly yield gap (planner vs truth, wt% by cut, over the M1 worlds at nominal) < 0.5 wt% or > 5 wt%. Freeze thresholds and the eligible cuts, including treatment of `gap_free` units, in `StudyDecl` before the DOE runs (§24.6) | M1 | Refit the planner DOE; gap seasons unscored until in band | BET-SP-4 |
| BET-06 | The admitted cold LP backend (`fsci-opt`, with `fmine-lp` as checked fallback; Clarabel only if OPEN-OWN-17 admits it) fits the M1 rolling-LP budget, so no custom simplex enters M0–M1 | Median or mean > 100 ms per solve (365 solves > 36.5 s) on the best admitted backend | M0 spike (b) | Dual simplex pulled forward (FE-17, FE-18; Part X §67) | BET-B5-3; DR-05; FE-18 |
| BET-07 | A Brent-anchored three-regime ECM covers held-out one-year crack ratios at ≥ 85% nominal-90 | Coverage < 85% on the declared families and held-out set; kill below 75% after the regime amendment (an initial readout below 75% falsifies but never fires the kill). The readout prints the interval-hit numerator, the denominator (origins and effective independent years) and the coverage interval | M1 | On any miss, MX1 results for the affected families are not qualified claims. Below 85%, an initial readout below 75% included, the regime amendment (a registered refit) is re-tested only on held-out origins not used in the failed readout; it never re-spends that holdout. Below 75% after the regime amendment: KILL-MKT-01 (alias KILL-MKT-1), MX0 internal boards only (§28.6). With no registered amendment, or too few unused held-out origins, the retest is `Untested` and KILL-MKT-01 stays Pending; meanwhile no MX1 ranking is published for the affected seasons | BET-B6-1; DR-X6-4; R4-cod_1-23 |
| BET-08 | Public anchoring changes gym rankings or planner–plant gaps relative to capacity-matched twins | Kendall τ ≥ 0.95 and gaps within the frozen MDE. A matched difference is reported as **sensitivity** only: a wrong site mapping can also move ranks. Directional predictive lift is claimed only on a registered held-out observable where valid anchors beat both unanchored and permuted-anchor controls at declared precision. F10 stays a separate, nonblocking public-aggregate readout (§10.3) | M1 sensitivity; predictive readout when resolvable | Anchoring is diligence-only; predictive lift stays unclaimed without its own evidence | OPEN-1; DR-12; R4-cod_1-14 |
| BET-09 | The CVC's `P*` predicts held-out EIA-814 import-slate responses better than capacity-only, transport (pipeline and Jones Act availability) and ownership/licence/OFAC baselines | Spearman lift ≤ 0 on the withheld set | M1 | KILL-CVC: crude valuation moves to M2-Pilot | OPEN-2; DR-X1-13; FE-33 |
| BET-10 | Standing orders with exception wakes lose less than the MDE against daily acting, at ≤ 15% of the tokens | Under §35.9's paired, seed-clustered study with the margin m frozen at this bet version's MDE: falsified when the one-sided loss **lower** bound exceeds m, or the measured token ratio (wake cascades, bursts and tool payloads included) exceeds 15%. Pass needs the one-sided **upper** bound strictly below m and the token bar met. Otherwise the economic arm is unresolved, never a pass; KILL-GYM-ORDERS is recorded `Pending { reason: Unresolved }`, never NotFired, and the efficiency claim stays withheld | M2 | KILL-GYM-ORDERS: daily acting stays the reference move (Ops seasons get daily wakes with a token-budget column, on smaller batteries); no token-efficiency claim | BET-B2-3; FE-19; §35.9; R4-cod_1-11 |
| BET-11 | The lifecycle, question-first surface cuts median paired tokens-to-correct by ≥ 25% at non-inferior accuracy | GATE-SG-03 fails once on either arm. Magnitude arm: the `StudyDecl` freezes the per-task token ratio (question-first / verbs-only) and a bounded treatment of incorrect or unfinished attempts before the run, and a task counts as a sign-test win only when its paired ratio is strictly below 0.75, so a uniformly small saving fails. Accuracy arm: the powered 5-point noninferiority verdict, reported separately | M1 | Fails twice: KILL-SG-Q, verbs-only surface | BET-SG-1; FE-29; R4-cod_1-12 |
| BET-12 | Restraint is teachable from the surface alone | Invented-cause rate > 0 for every tested agent family on GATE-SG-02 | M1 | Restraint enforced by refusals only, not claimed as learnable | BET-SG-2 |
| BET-13 | H-000 is measurable: passports attribute injected stale or unshared constraints to the right cause, and org design matters | **DESIGN.** Freeze the cohort, denominator and error threshold in `StudyDecl` before the M1 fixtures. Proposed maximum misattribution is 10%. Falsify if the one-sided 95% Clopper–Pearson **lower** bound exceeds 10%, or if the M2 integrated and siloed casts meet TOST equivalence within the predeclared MDE on top-tier pools. An arm without the declared power is `Untested`. With enough power, an interval straddling the attribution bound (the interval formed by the two one-sided 95% Clopper–Pearson bounds, with lower bound 0 at x = 0 and upper bound 1 at x = n, convention declared in the StudyDecl) is inconclusive | M1 fixtures; M2 ablation | Re-weight toward single-system levers (§2.7) | IW-12; IW-26; C062 |
| BET-14a | FORL-ledger information classes (DC-FCST, DC-DQ kept in FORL's own ledger) are adoptable | Under OPEN-OWN-01 (b) or (c): no role-holder signs a grant after ≥ 6 months of passing A2 shadow, through G-WAR-05. Only this six-month unsigned-grant condition falsifies; a G-WAR-05 Fail (a failed promotion step) keeps the class at A2 + P and is not a BET-14a falsification. Under (a) or (d): `Untested`, never falsified (§46.7) | M2 (conditional) | Information classes stay at A2 | BET-WAR-1; DR-06; FE-13 |
| BET-14b | External-write classes (DC-LAB via the LIMS conduit; DC-SCHED as schedule of record; DC-WO and DC-DQ's CMMS requests via `cmms-req`, §44.6; FE-13; class lists' single home §46.4) are adoptable | No role-holder signs a grant after ≥ 6 months of passing A2 shadow on the authorized post-M2 pilot write lane | ≤ M5, conditional on OPEN-OWN-01 and OT/cyber review | No A3/A4 outside FORL's ledger (fail-closed before M5 in any case) | FE-13; DR-X5-14 |
| BET-15 | The gauntlet catches real defects, not ceremony | Any of: (i) no reproducible incident class caught through a G-VV gate by M1 exit; (ii) reproducible incident classes escaping G-VV gates; (iii) mutant escapes above bound per family and criticality; (iv) an independent audit finding ceremony, or a green row it shows should be red. Bead counts and an IID mutant rate are not evidence | M1; quarterly | KILL-VV-CEREMONY | BET-B7-1/-2; DR-X7-18; FE-20 |
| BET-16 | Deterministic exploit search finds loopholes the fixed foils miss | Zero catches of two seeded non-FOIL loopholes in the blinded A/B (no verified catch by the deterministic search beyond the fixed foils), or any false INC0 on honest controls; the bet passes on at least one such verified catch with zero false INC0 | M1 | RGX-02(a) stays measured, not blocking (DR-07) | BET-B7-3; FE-11; FE-20 |
| BET-17 | LLM agents do not recognize disguised hindcasts | Contamination probe > 50% for an agent class | M3 | That family loses leaderboard eligibility for that agent class | BET-B2-5 |
| BET-18 | A WIP budget (≤ 15% of active allocation, agent-hours and compute over a rolling window, on work ≥ 2 phases ahead; FE-41, §0.7) prevents tractability drift without stalling | A > 14-day deadlock on M0/M1 blockers; > 25% of active allocation ahead writes the BET-18 signal (§70.2), recording whether an M0 gate is open, a warning only (G-VV-RGR-08). Close counts are a diagnostic, never the measure | M0 → M1 | The rule is re-derived by ADR (§70) | BET-B5-5; DR-X1-7; FE-29; FE-41; EDR C13 |
| BET-19 | Bottom-up earns authority: at least one L3 or MTHS lane passes per-unit admission, changing a crude-pair or mode ranking that the L1/L2 world gets wrong at > $0.25/bbl of crude charge, confirmed on a frozen pair | Before the M4 readout, freeze the unit and case list, the reference direction (the admitted oracle's ranking) and the precision rule. "Changes a ranking" means the claim's qualifying correction: a flip toward the admitted oracle's ranking at > $0.25/bbl; a sub-margin flip or a flip away from the oracle earns no credit. Falsified at M5 when at least one lane was tested against an admitted oracle on a frozen pair and no tested lane makes a qualifying correction. Cases blocked by a missing prerequisite are listed `Untested` with the missing piece; if no lane was tested, record `Untested (oracle_unavailable)` in the owner packet with the missing piece and a named next readout (BD-266) | M4 readout; M5 disposition | L3 stays calibration-only (ADR-019) | spine §6 as clarified by R4 lead ruling 10 (R4-cod_1-09); BD-266 |
| BET-20 | End-to-end company: a W2 whole-company agent cast beats the integrated BL-LP company cast on `OwnerValue` within the declared mandate and risk constraints (the lower confidence bound of the paired difference; FE-34, §37.8) on the M5 battery at the declared MDE (σ_paired measured in a disjoint W2 dev pilot, with the M4 W1 Company pilot as the budgeting prior; §39.5, G-M5-W2) with no attributable violation in a zero-tolerance requirement class and commercial classes inside their margin (§37.7) | Not within two battery versions | M5 | Agent seats stay advisory in W2; the claim narrows to seats that beat their casts, each measured as a registered mixed cast (those agent seats, the rest on reference policies) scored as a whole-company cast on a fresh block, never a single-seat board (§39.5; KILL-GYM-SEAT) | spine §6; FE-34 |

## 4. Readers and their questions

| Reader | Their question | Where answered | What they must not conclude |
|---|---|---|---|
| Owner | What gets built, in what order, and what do I have to rule on? | §1.7, §3, §5.4, §69, §70 | That gated scope is dropped scope |
| Implementing agent | What do I build first, and how do I know it is done? | §0.2, §0.7, §57–§62, §70–§72 | That a passing build means "implemented" |
| Refinery planner or engineer | Does this respect how my plant works: assays, cut points, unit constraints, tankage, the LP? | §14–§21, §26–§27 | That FORL replaces the LP wholesale (a native engine graduates only per qualified decision domain, §1.6) |
| Refinery executive or CFO | Where is the money, and what will be proven? | §2, §3, §31–§33 | That the §2 band is a promised result |
| Gym or RL researcher | Is the score honest: pairing, power, foils, marks, contamination? | §34–§40, §64 | That raw P&L is the metric (the metric is paired `OwnerValue` within the mandate; exposure is attribution, §2.5) |
| External agent builder | How does my agent connect, act and get certified? | §40–§43, §46; `forl-verify` (M6) | That gym approvals carry real authority |
| Counsel, process-safety or OT reviewer | Can anything reach plant control or bypass a legally human act? | §44–§47, §22, §30 | That an owner ruling can remove a never-delegable act |
| Public-data analyst | Which free US and Canadian sources, at what grain, licence and cadence? | §48–§52, Appendix I | That archetype numbers are site facts |
| Sibling maintainer | What does FORL need from my repo, and will it fork it? | §53–§56, §59, Appendix G | That FORL edits sibling code |
| Verifier or auditor | Can I recompute a result without trusting FORL? | §64–§67; `forl-verify` | That a green CI is evidence by itself |

## 5. Goals, non-goals, anti-goals

### 5.1 Goals

| ID | Goal | Measured by | Phase |
|---|---|---|---|
| GOAL-01 | Every management domain of §1.8 has typed decisions, a data model and a gate | Every §1.8 domain is represented in `registries/coverage.toml` and every row resolves to its class and gate (§66), checked in CI | all |
| GOAL-02 | Ledger-up conservation: every reported physical quantity (flows, inventories, transfers) decomposes into integer element-amount entries; mass and volume views retain their derivation; decision outputs carry typed evidence instead (§0.4) | C0 closure gates; the Rust 10⁵-step property test (ADR-026) | M0 |
| GOAL-03 | Sealed truth with an agent-visible planner fitted from observations | Seal tests; `FORL-REF-314` on any truth access; hidden-state twin-history tests | M1 |
| GOAL-04 | An honest gym: paired seasons, BL casts, foils, requirements before value, a declared `StudyDecl` | G-GYM-01..08 and G-SG-01's gym arm (alias G-GYM-09, FE-03); G-Q001 at M1 exit | M1 → M3 |
| GOAL-05 | Whole-company autonomy in the gym: every seat an agent, W1 to W3 | W2 scored at M5 (BET-20); W3 behind KILL-W3 | M1 → M5 |
| GOAL-06 | A complete, staged real-company path at A2 with never-delegable acts | G-WAR gates; promotion steps (FE-15) under OPEN-OWN-01 | M0 → M5 |
| GOAL-07 | Agent legibility: one registry projected to CLI, MCP and TUI; explanation verbs; refusals that teach | GATE-SG-01..05; the competence gate (gym ≥ 36 of 40 with zero hard violations; surface ≥ 36 of 40 tasks; P(pass) 0.952 at 95% competence, 0.076 at 80%) | M1 |
| GOAL-08 | Every number carries its evidence lane; forecasts frozen before outcomes | M0-FORECAST (≥ 10 registrations); calibration scoring at M1 | M0 → M1 |
| GOAL-09 | The free US and Canadian public record archived, crosswalked and used: atlas, archetypes, CVC, hindcasts | GATE-DATA-SNAP-00; crosswalk against an independent census; Wave-1 hindcasts | WK0 → M1 |
| GOAL-10 | A refining materials catalogue in FrankenSim's own pack format, without forking | G-SUB-PACK; GATE-M3-MATDB; filed `UA-FORL-nn`; PK-10 for upstream data (§54.8) | M0 → M3 |
| GOAL-11 | Value measured, never asserted | `OwnerValue` within the mandate (FE-34); lever-specific power; foils; confirmation on fresh server-held seeds | M1 → M5 |
| GOAL-12 | The full fidelity ladder designed, each rung admitted per unit by evidence | GATE-SP-07; BET-01; BET-19; GATE-M6-CALDOWN | M1 → M6 |
| GOAL-13 | Deterministic replay and external verification | C0 cross-ISA replay; GATE-M6-REPLAY; `forl-verify` | M0 → M6 |

### 5.2 Non-goals (P-23 and boundaries)

| ID | Non-goal | Why | Source |
|---|---|---|---|
| NONGOAL-01 | No write to ISA-L0..L2 or any SIS; APC and RTO targets are advisory exports | Independent safety layers must not depend on model output; no conduit exists into Z-OT (`FORL-REF-401`) | R1 §3.1; E080; E025; B4 |
| NONGOAL-02 | No whole-site rip-and-replace of PIMS, Petro-SIM or incumbent supply-chain suites, and no native engine as the system of record for a decision domain before it graduates there (§1.6). Amended by EDR C15: the earlier categorical "no planning, scheduling or simulation product" is withdrawn | Interoperate and parity-test from the first pilot; a native decision engine may become the system of record for an explicitly qualified domain when reconciliation, economics, workflow reliability and customer acceptance support it; the sealed evaluation substrate stays the defensible core | C114 PART; OPEN-OWN-07; EDR C15 |
| NONGOAL-03 | No real-world plant-operations autonomy milestone (whole-unit or site autonomy above the APC layer) in any OPEN-OWN-01 option | The reference class does not support one; a level-5 US or Canadian site by 2030 is ≤ 10% (registered forecast) | C118 PART; E025; C125 HYP |
| NONGOAL-04 | "An LLM that explains the plan" is not the wedge | Incumbents already ship it (AVA) | P04 §8; C113 |
| NONGOAL-05 | Value-at-stake never justifies scope and never appears as a result | The band is a HYPOTHESIS prior | ADR-021; C064 |
| NONGOAL-06 | No fork of FrankenSim, franken_accounting, franken_mining or any sibling | Every change is an upstream ask; lifted code carries a commit and provenance | ADR-022 |
| NONGOAL-07 | Sibling-owned scope stays with its owner: molecule and polymer design and finished lubes (FrankenChemistry); carrier-side pipeline and rail operations; upstream production | Boundaries of MOR_CASE §0, confirmed or amended by the owner, not dropped scope | E053; E054; OPEN-OWN-15 |

### 5.3 Anti-goals (outcomes worse than not building FORL)

| ID | Anti-goal | Guard |
|---|---|---|
| ANTIGOAL-01 | A number that looks measured but is not: a stand-in, a back-solved input, an archetype read as a site fact | Refuse on missing; non-promotable lanes; live-dependency proofs (§0.7) |
| ANTIGOAL-02 | A leaderboard that rewards luck, a mandate breach or a world defect, or that deletes legitimate value | `OwnerValue` on paired seasons with fresh confirmation; attribution columns, never subtracted; FOIL-7 the information-free speculator; mandate and position limits as requirements; executable arbitrage in the world refused (§2.5, §37.8; FE-34) |
| ANTIGOAL-03 | A gate that passes on ceremony | Two-directional liveness; INC0; KILL-VV-CEREMONY |
| ANTIGOAL-04 | Late-phase work absorbing effort, or closing, while M0/M1 gates are red | WIP budget measured on active allocation (FE-41, §0.7); first-slice rule (BET-18) |
| ANTIGOAL-05 | Agents learning collusive prices that could be deployed | Conduct diagnostics, tenant taint walls and `deployable=false` before W3 (C092; P-22) |
| ANTIGOAL-06 | Truth leaking to the agents it scores | Server-held seal; Actor-only `WhatIfWorld`; `FORL-REF-314` |
| ANTIGOAL-07 | A gym approval converted into real authority, or any path toward plant control | Distinct gym-approval type; single-use A2 tokens bound to one effect digest (FE-03); NONGOAL-01 |
| ANTIGOAL-08 | Confidential, licensed or pooled data escaping its wall or licence | Tenant and wall sets; licence obligations; public-lane publication guard (FE-09; FE-23; C081; C109) |
| ANTIGOAL-09 | Owner-requested scope silently dropped | Every domain gated, not removed (§1.7–§1.8) |

### 5.4 Owner rulings that shape the thesis

Defaults apply until a ruling is recorded as an ADR (§69 has the full packet). OPEN-OWN-01 decides how far real-world
lanes go; every option keeps the gym at full autonomy and keeps NONGOAL-01 and NONGOAL-03.

**OPEN-OWN-01 in one paragraph** (operational home Part VI §46.4, which now also holds the deciding evidence and is
the single home of the class lists; phase schedule §46.5; owner packet §69.3). (a), the default, ships gym G,
ratified policies P and A2 prepared effects (a named human approves; lower where the class ceiling is lower), with
`forl-warrantd` dormant, `null` dispatch and G-WAR-05 kept as a conditional gate. (b) adds E-lane delegation
(envelopes, CH-ENV) for SEV1 FORL-ledger classes after G-WAR-05, making BET-14a a milestone (evidence: approver OC
curve and ≥ 6 months of passing A2 shadow). (c) adds, at M5+, external-write SEV1 classes (BET-14b) and then REV1
commercial classes at ≤ A3 with veto-before-binding on a pilot write lane, with dispatch adapters by ruling,
OPEN-OWN-11 repair (b) and OPEN-OWN-13 liability (evidence: Band-C counsel, C088–C090 PART, and proof that the veto
closes before binding). (d) removes real-world delegation milestones: real-company lanes stop at A2 and P, and
G-WAR-05 leaves the roadmap.

| Other ruling | Default (fail-closed) | Effect on the thesis |
|---|---|---|
| OPEN-OWN-02 prefix | `forl-` in plans; no pack or `SpeciesId` emitted; nothing published | Blocks every durable pack (FE-17) |
| OPEN-OWN-03 pilot | `p_pilot = 0`; resource M2′; outreach from WK0 | `p_pilot ≈ 0.85` is an elicited sensitivity crossover, not a probability (FE-04) |
| OPEN-OWN-07 incumbents | Interoperate and parity-test from the first pilot; the incumbent stays the system of record for each decision domain until a native engine graduates there (§1.6; EDR C15) | NONGOAL-02 as amended |
| OPEN-OWN-08 first world | W1 Planning; W2 board at M5; W3 behind KILL-W3 | §2.4 wedge |
| OPEN-OWN-11 ceilings | One level lower for every SEV2 class; REV1 commercial classes at A2 through M4 | Only INV-WAR-12-admissible options are offered (FE-17) |
| OPEN-OWN-15 premises | Confirm no real-time control, no private data at start, no FrankenSim fork, the loss ordering | NONGOAL-01, -06, -07; durable-output blocker |
| OPEN-OWN-20 gym realism | Wave-1/Wave-2 hindcasts with declared inputs vs scored outputs and a negative control; no realism claim beyond them | §2.9 |
| OPEN-OWN-21 Canada | Canadian sites run at A2 + P only | Jurisdiction-aware registries (FE-14) |

## 6. North-Star scenarios

Each scenario states today's practice and what changes with FORL, and names the phase and gate that make it true.
None is a result until its gate passes.

### 6.1 Scenario table

| ID | Who | Before (today) | After (with FORL) | Phase · gate |
|---|---|---|---|---|
| NS-01 | Crude trader valuing an opportunity crude | One LP case on a stale assay; a single breakeven with no uncertainty | A CVC: `P*` = product netbacks × yields + credits − variable costs − shadow-price × capacity terms − freight − quality risk (E067), with every product valued at the (29.1) netback (RVO, own-terminal D6 capture, program costs) and spot as a sensitivity column; each term a claim with its entry class and lane (§8.6); a refusal if the assay is missing (212 `assay_missing`); a REVEALED-SLATE backtest | M1 · BET-09, KILL-CVC; G-CVC-02 (P\* correctness; §66.9; BD-191) |
| NS-02 | Planner closing the month | Plan vs actual reconciled weeks later in spreadsheets | A `PlanCertificate` checked independently, its sale columns at (29.1) netbacks; Tieout closes the balance; at close `blame_gap` gives the actor-visible split (stale, unshared, one residual); after the season the evaluator splits the gap five ways once G-SG-06 passes | M1 · GATE-M1-RECON; G-SG-06 |
| NS-03 | Blender and quality lab | Giveaway found after the CoA | Giveaway scored on paired seasons with measured σ_diff, a planted-bias positive control and a placebo; CoA release stays a human act (HA-COA-RELEASE), and a lifting without a complete CoA refuses 403 | M1 · IW-07; FE-25; G-GYM-12 (first powered lever); G-TANK-05 (CoA and release) (§66.9; BD-340/341) |
| NS-04 | AI researcher testing an LLM agent | No refining gym; physics-free agent benchmarks | A declared battery with BL casts and foils, reached through the entrant-only `arena` cluster (`battery_list`, `entrant_register`, `study_declare`, `season_run`, `confirm_commit`, `score_show`, `board_show`; outside the seats' 7-tool caps, §41.5); at M1 a dev-lane result with CI and MDE, or "not powered"; at M2 a confirmation on server-held seeds with a controlled false-promotion rate; outside agents per OPEN-OWN-05 | M1 · GATE-GYM-02 (dev lane); G-SG-10 (entrant surface); M2 · G-GYM-05 |
| NS-05 | A speculating agent | Tops a P&L board through lucky exposure | The board ranks `OwnerValue` on paired seasons with fresh confirmation, so luck washes out while legitimate storage and timing value stays; exposure P&L (37.4) and windfalls are attribution columns beside it; FOIL-7, the information-free speculator, earns zero expected incremental `OwnerValue` against the matched uninformed benchmark (§37.8); the mandate and position limits, physical length included from M1, are requirements that refuse 704 | M1 · FE-16; FE-34; G-GYM-03 |
| NS-06 | Reliability engineer deferring work | Deferral judged without degradation state | Sealed damage and fouling state with mechanism cards; deferral scored over Reliability seasons on qualified marks; DC-DEFER capped at A1; Warrant classes the effect by its content, so a safety-critical deferral never rides a DC-WO move; the gym approver sees only the agent's evidence pack and the public lane | M4 · FE-21; G-INTEG-04/05/06; marked-season checks (§66.6) |
| NS-07 | Turnaround manager | TADI gaps (111.9% vs 79.2%) with about 5 of 12 days outside execution (C069) | Turnaround scope, timing and execution as one `TurnaroundPlan` (§21.10; a capital candidate references it, §32.2, §32.5); the timing shift (DC-CAT-TA-TIME) is the powerable lever; claims limited to what power allows (§2.6) | M4 · G-INTEG-06; marked-season checks; G-TA-01/02 (turnaround studio; §66.6; BD-347) |
| NS-08 | Public-data analyst | Agency data in silos, some vanishing (E105) | A WK0 archive, a crosswalked atlas, archetypes, archetype CVC cards (computed in an analyst session at M1; public only through the §52.5 guard, 513) and a prospective forecast ledger with proper scores | WK0–M1 · GATE-DATA-SNAP-00; M0-FORECAST; G-M1-REVEALED-SLATE |
| NS-09 | Compliance manager (RFS) | Obligation computed after the fact; netbacks omit the RVO | A bitemporal rulebook; RVO in every netback (C070), including the CVC's and the Slate LP's (29.1); the (30.6) hard limits (20% prior-year cap, two-year usability, once-only deficit carry) are requirements (704); HA-RFS-COMPLIANCE stays human | M1 · G-REG-01/02/03; G-REG-05 (RFS hard limits; §66.9; BD-139) |
| NS-10 | Controller at month-end | Inventory and hedge accounting disconnected from operations | `CustodyMovementEvent`s (custody transfers, with their human act) and typed internal-movement events (unit charges, rundowns, tank-to-tank, at standard cost or transfer price, no human act; §31) journal through the FA bridge; LIFO/LCM and ASC 815 books; the Controller sees books and is scored on cash, liquidity and covenants (§31.1, §35.2); SEC certifications never delegable | M1 · G-TANK-06 (movement journal); M3 · GATE-M3-FA; G-ACC-01/02 |
| NS-11 | Capital allocator weighing a renewable-diesel conversion | A one-off study | Capital seasons of 10–20 yr with qualified marks; RD stress archetypes (BD-237) with feedstock and credit factors; the decision scored as its paired difference averaged over sealed regime draws, DC-CAPEX enabled at A1 (§2.6) | M2′ → M4 dev-lane scored (`gate_eligible=false`) → M5 battery-scored · FE-26; G-CAP-01; G-M4-CAP |
| NS-12 | A whole agent-run synthetic refining company | Not possible anywhere | §6.2 | M3 fixture → M5 · BET-20 (G-M5-W2) |
| NS-13 | A real refiner adopting agents | Pilots without verified outcomes (C123) | §6.3 | M2-Pilot · OPEN-OWN-01 |
| NS-14 | Specialty refiner (S30) | Franchise and qualification never modelled | Three specialty archetypes with franchise state | M2′ · C071 |
| NS-15 | HSE manager processing an MOC | Paperwork assembled by hand | An agent prepares the MOC package (in California both statutory packages); a qualified human approves (HA-MOC-APPROVE); operator stop-work rights cannot be countermanded by any FORL effect | M2-Pilot · FE-14 |
| NS-16 | External verifier | Vendor claims without independent check | `forl-verify` recomputes the digest chain and C0 checks offline; certification of an external agent | M6 · GATE-M6-EXT |
| NS-17 | Owner | Cannot see how far each requested capability has come | Every requested capability is a lane with a named gate and state (§1.7–§1.8), queried with `forl orient capabilities --coverage` | every phase |

### 6.2 NS-12: an agent-run synthetic refining company season

**Before.** No system lets a whole company of agents run refineries, and nothing could tell whether it did well.

**After (DESIGN; fixture at M3, scored at M5).**
1. **The world.** A W2 company of three sites drawn from IMP-1-admitted archetypes: a 200 kb/d coking refinery, a
   120 kb/d cracking refinery and a 30 kb/d asphalt and base-stock plant (illustrative sizes). Each site runs sealed
   L1 truth for its units, offsites and utilities (FE-28) and carries sealed damage, fouling and catalyst state. The
   market is the admitted rung (MX1 or above, with endogenous prices recomputed per branch), and Gazette supplies the
   regulatory calendar as of each date. Agents see only observations, the fitted planner model and public data.
2. **The cast.** All ten seats at each site and the company-level seats are agents: the CapitalAllocator, the
   Controller and the shared crude desk, a CrudeTrader bound at `SeatScope::Company` (§33.1–§33.2) that owns the
   cross-site crude allocation (§33.3) and solves it with `plan_solve` at company scope, as the integrated BL-LP
   cast's company-wide LP already does (R3-cc_C-05; BET-13's per-site arm runs the desk at site scope instead). Where the
   battery declares a shared product desk, the ProductMarketer at `SeatScope::Company` owns cross-site product
   allocation the same way (§33.3). All
   run under `GymAuthority` in `AuthorityUniverse::Gym`. Gym approvals are a distinct type and can never become a real
   authority proof (FE-03). An environment-run approver sees only what a real approver would: the agent's evidence
   pack and the public lane, never sealed truth, with modelled latency and error (§39.5; R3-cc_B-02). No human is in
   the loop.
3. **The season.** A Company season (§39.2: all ten seats, monthly closes plus each seat's own clocks; four years
   here, so one turnaround cycle falls inside it), with nested Ops epochs where a lever needs them. The scored arm
   runs unpowered levers on BL-LP behaviour (§38.5's activation rule); an unscored end-to-end arm on a declared subset
   of the same seeds leaves every decision to the agents and reports requirement verdicts, survival and the Δ point
   estimate (R3-cc_C-06). A capital contrast that is powered is scored as in §2.6, averaged over sealed regime draws;
   an unpowered one runs on the reference cast in the scored arm (§38.5).
   The CrudeTrader bids on cargoes with CVC cards; the Planner sends a `PlanHandoff`; the Scheduler allocates tanks
   and blends and files `CrudeNomination`s; the UnitEngineer sets targets; Reliability raises a `DeferralRequest` and
   the Hse seat answers a `MocRequest`; the ProductMarketer commits barrels (`ProductCommitment`); the Controller
   closes each month. Every decision card fills, or explicitly abstains on, each forecast slot the battery fixes for
   its task (§10.4); a card without an entry per slot refuses with `FORL-REF-707`.
   Standing orders (`PolicyIr`) with exception wakes replace most daily acting; seats may buy information (an assay,
   an inspection) or abstain.
4. **The comparison.** The same seeds run the integrated BL-LP company cast and the other baselines (common random
   numbers; the season is the paired unit, FE-05), with FOIL-2, -3, -4 and -7 planted, and FOIL-1 once turnaround
   mechanics are active (FE-16).
5. **The score.** Requirements first, under §37.7's two acceptance rules: one attributable violation in a
   zero-tolerance class (safety and permit, and the specification, RVO, position-limit and liquidity classes as §37.7
   assigns them) rejects the agent row; `ViolatedForced` needs its witness and is counted apart; commercial classes
   (contract terms, liftings) use the declared paired noninferiority margin. A rejected row is a requirement verdict,
   not `invalid`, the counted and frozen status of solver, balance and cancellation failures (INV-GYM-06,
   INV-GYM-09). Value is read only for a row that passes:
   `OwnerValue` (FE-34) as telescoping after-tax distributable cash to the parent over period closes with a qualified
   full-state terminal mark, running service consequences charged when they occur and value routed to its actual
   beneficiary (minority interests, taxes, restricted cash; §33); attribution columns (exposure by (37.4), windfalls,
   forecast, storage and timing, operations, financing, tax) reported beside it and never subtracted; and
   confirmation on fresh, disjoint, server-held seed blocks against the declared MDE.
6. **The explanation.** Constraint passports and `blame_gap` show where the company cast gained or lost against the
   integrated LP cast, by seat and by clock, which is the H-000 test at company scale.
7. **The outcome.** BET-20 passes if the company cast's scored arm beats the integrated BL-LP cast on `OwnerValue`
   within the mandate (the lower confidence bound of the paired difference) at the MDE under step 5's requirement
   rules. The result is published as W2 performance **on the registered active levers**: the
   score record binds the activation mask, that is, which seat and lever ran on the agent and which on a reference
   policy, including every substituted reference policy (§38.5). The end-to-end arm's verdicts and Δ point estimate
   stay in their own record (step 3). A claim of improvement with every lever agent-operated needs its own powered
   confirmation under the all-agent activation mask (R4-cod_1-13). The MDE, N and power are declared in the BET-20
   `StudyDecl` from σ_paired measured in a
   disjoint W2 dev pilot, with the M4 W1 Company pilot's σ as the budgeting prior (§39.5; G-M5-W2), and the token
   budget follows from §35.8 at NS-12's four-year season. A design whose budget is
   exceeded is not run, and the claim is "not powered" (715), not a narrowed pass. If BET-20 fails within two battery
   versions, agent seats stay advisory in W2 and the claim narrows to the seats that beat their casts. Each is
   measured as a registered mixed cast (those agent seats, the rest on reference policies) scored as a whole-company
   cast on a fresh block, never as a single-seat board (§39.5; KILL-GYM-SEAT). The board is private by default, with
   the seed root held server-side (OPEN-OWN-12).

### 6.3 NS-13: the real-company A2 path

**Before.** Refinery AI pilots report benefits that nobody has independently verified (C123), and authority over the
agent's output is informal.

**After (DESIGN; M2-Pilot when a site signs, under OPEN-OWN-01 default (a)).**
1. **Overlay.** The site signs an NDA and an OT review (OPEN-OWN-03; outreach starts in WK0). Historian, LIMS and LP
   case data arrive by pull through a DMZ relay or data diode (conduit CD1, Z-DMZ → Z-FORL). FORL holds no session
   into Z-OT and links no OPC UA, Modbus or DCS write client.
2. **Parity first.** FORL reproduces the site's own LP to RCN0 parity, with the site's LP results imported as
   `Assertion` claims, before any card is shown to anyone.
3. **A prepared decision.** An agent through `forl-mcp` prepares a DC-CRUDE card: the cargo choice, its CVC terms,
   its registered forecasts and its refusals. `forl-warrant` checks the class ceiling (A2, permanently, for
   DC-CRUDE), the jurisdiction's human acts and the approver's role.
4. **The human act.** A named approver reviews the card. An A2 token lives ≤ 15 minutes, is single-use and is bound
   atomically to one effect digest (FE-03). With `forl-warrantd` dormant and only the `null` adapter, the approved
   effect is recorded and the human executes it in the company's own systems. Ratified policies leave on the P
   channel as files for a human to load, such as an `LpCaseDelta` into the LP.
5. **Evidence accumulates.** Forecasts score prospectively. Each class builds a decision record toward the six
   promotion steps (FE-15 as amended by FE-36; single home §45.2): at least `n_T` sampling units under a declared
   `SamplingModel` (59 for SEV1, 299 for SEV2 for a single attempt with independent units, 80 and 408 at the default
   three-attempt budget K_max = 3, which the owner can adjust through the `AttemptLedger`, §45.10; a clustered model needs more, and a
   lag-1 effective sample size never enters the zero-failure formula) with zero severe errors in one preregistered
   terminal block recorded in an `AttemptLedger`, or an anytime-valid confidence sequence over the full admissible
   history (no restart until a clean streak appears; a reset is a `ChangePointEvent`), non-inferior regret, positive
   calibration qualification (a silent monitor is not evidence), the gym precondition, the approver OC curve and a
   signed delegation of authority with segregation of duties. Human rejections and material edits count as candidate severe errors until adjudicated.
6. **What the owner's choice changes.** Under (b), after G-WAR-05, DC-FCST and DC-DQ in FORL's own ledger can move to
   envelopes (BET-14a). Under (c), at M5+ the external-write classes of §46.4 require BET-14b grants first. The
   commercial stage then caps authority at A3 with a veto window that closes before binding. Trading effects carry
   a common audit identity, venue fields such as CME Tag 50 where that venue's protocol applies, and firm-wide
   position aggregation (C098 VER; §29.6). Under (d), the path stops here.
7. **What never changes.** DC-SIS has no agent path in either universe (the gym scores trips as environment
   outcomes), and DC-REG has none in the Real universe (gym setpoints only; §46.2; R5-cc_J2-02). DC-APC, DC-MOC, DC-DEFER and DC-CAPEX stay at A1.
   Never-delegable acts (CoA release, RFS compliance certification, MOC approval, PSSR, Title V certification, SEC
   certifications) stay human. MOC authorization is a legal floor in California (8 CCR 5189.1(n)(4)–(5); C086 PART).
   Canadian sites run at A2 + P only (OPEN-OWN-21). Any severe error demotes the class (`on_demotion`).

Without a signed pilot (the default `p_pilot = 0`), this path runs only against public hindcasts on M2′, and no
real-company adoption is claimed.

```text
DRAFTER NOTES (D1: title block, Part 0, Part I)

Contradictions between sources and how this part resolves them
1. Spine §3 says the gym must resolve "$0.25–0.50/bbl". C131 says vendor claims cluster at $0.25–0.50/bbl and the
   gym must resolve δ ≈ $0.1–0.3/bbl (SE ≤ δ/2.8). §2.6 states both correctly; the lead may wish to fix spine §3.
2. Spine §3 says the plan "ships every class at A2". B4's ceilings put DC-APC, DC-MOC, DC-DEFER and DC-CAPEX at A1
   and give DC-SIS and DC-REG no agent path. Written as "no class above A2 by default; lower ceilings stay lower".
3. Spine §6 says a fooled gate is "SEV-0". R1 ADR-008 renames "Sev-0" to INC0. Used INC0.
4. R1 §3.2 still describes G-PHASE-LOCK-Mk / FORL-REF-507 (and RR2 §6.4 suggested M1 gates block later work).
   FE-04 and DR-23 retire them. Listed as tombstones in §0.3 with the WIP budget as replacement.
5. R1 §4.10 calls PeriodId the scored atom. FE-05 makes it the season. Tombstoned in §0.3.
6. R1 §3.1 lists FOIL-1..6. ADR-025 fixes FOIL-1..7. Used ADR-025.
7. Meta BET-2 says "≥ 100 (stretch 300)". FE-03 holds G-SP-03a at 300 with an interim planning budget of 100. BET-02
   is written as the FE-03 version.
8. thermo-bridge: spine §5 puts it in Pipestill; R1 §5 puts it in Flange. Spine followed (§0.5), but §55 (Part VIII,
   Flange) holds the thermo bridge as a section.
9. "R1 commercial classes" in meta OPEN-OWN-1/11 means reversibility class R1, now REV1 (ADR-008; ADJ_cc1 DR-X5-2:
   DC-SPOT, DC-HEDGE, DC-RIN-TRADE). Written as "REV1 commercial classes".
10. C066 gives gross RVO $335–890M (15% standard only); C076 corrects to $311–942M. Used C076.
11. Lead log: giveaway figure is DR-X4-19's $52.5k/d, not GB-B1-2's $139k/d. BET-04 cites $52.5k/d.
12. Lead note / spine ADR-027: the regulation codename is Gazette, not R1's Docket (collides with FA Docket). Applied
    in §0.5 and throughout; "Docket" tombstoned in §0.3. Crate stays forl-rulebook.

Departures from the spine
- §1.7 lists four tensions (adds "expand FrankenSim's materials database", as spine §3 itself does under ADR-022);
  the spine's prose says "three tensions" and then lists four bullets. Public data is framed as the wedge, not a
  tension.
- Coverage matrix adds two segment rows (S1 specialty, S2 renewables) beyond the 15 domains, per E009 and P-20.

New IDs minted
- GOAL-01..GOAL-13; NONGOAL-01..NONGOAL-07 (NONGOAL-01 keeps R1 §3.1's example text); ANTIGOAL-01..ANTIGOAL-09;
  NS-01..NS-17.
- No new DC-, HA-, REF-, gate or kill IDs. DC-ROSTER is cited as D5's proposal (§23), not minted here. Planning has no
  R1 decision class; mapped to DC-OPS (plan targets), DC-CRUDE, DC-FCST and the P-channel LpCaseDelta, consistent
  with D9's seat table. People has no R1 seat; matrix follows D5 (Planner holds staffing; OPEN-WF-04).

Cross-references assumed (other drafters must provide)
- §11 refusal FORL-REF-506 input_missing (exit 5), 314 sealed_truth_access, 401 isa_l0_l2_or_sis_write, 707
  card_without_forecast. §12 imported claims as Assertion (C031). §23 DC-ROSTER and OPEN-WF-04. §26 PlanCertificate.
  §27 GATE-M1-RECON and blame_gap. §42.8 shift handover. §46 RCN0 parity and the A2 path. §52 CVC with
  GATE-M1-REVEALED-SLATE. §59 sibling commits re-checked. §66 gate register entries for GATE-M4-SCHED, GATE-M4-CAP,
  GATE-M4-CALIB, GATE-M3-FA, GATE-M3-MATDB, GATE-M6-CALDOWN/REPLAY/EXT, G-M1-GYM-POWER. §69 OPEN-OWN-01..21 with R1
  aliases. §70 WIP budget and BET-18 consequence ("re-derived by ADR" is D1's wording; D14 may refine).
- Bet consequences not stated in sources and written by D1 (D13/D8 to confirm): BET-04 ("no reconciliation-skill
  claim for that gap class"), BET-05 ("refit planner DOE"), BET-10 ("daily acting stays the reference move"),
  BET-12 ("restraint enforced by refusals only"), BET-18. BET-07's link to KILL-MKT-1 is D1's reading of meta §4.
- §2.4 assigns pools to clocks by their natural clock; only C073's aggregate split is audited (P02 allocation [U]).
- §6.2 site sizes are illustrative (not archetype facts); D8 sets the W2 fixture.
- §2.5 TOY: expected maximum of 50 iid standard normals ≈ 2.25 (derived; Appendix F may carry it).
- Coverage-matrix phases are D1's reading of meta §4 and B5 §5.1; D14 settles exact slices in §70.
```
