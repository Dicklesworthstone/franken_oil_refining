# FrankenOilRefining — Idea Wizard: 30 ideas → best 5 → next 10, with overlap check

| Field | Value |
|---|---|
| Method | idea-wizard Phases 1–4: ground in the corpus; 30 ideas winnowed to 5; next 10; overlap check and merge. Phase 5 (beads) is deferred until the owner approves the plan. |
| Date / cutoff | 2026-11-27 |
| Subject | The FrankenOilRefining planning corpus, before `COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md` exists. No code exists. |
| Grounding read | `AGENTS.md`; `MOR_CASE.md` (E001–E115, U01–U13, PQ-1..7, §0 decision contract); `planning/brenner/intake/question_of_record.md` (H-000); `analyses/B1`–`B7`; `X1_cc3_on_B5.md`; `X3_cod1_on_B2.md` (disposition, §2.2–§3, §6); `.mor/run-20261127-forl-arch/raw/P01`–`P04`; `planning/research/R1`, `R5`, `R6` (cited sections); DR lines 539–552, 596, 653; `br list --json` in `planning/brenner` (40 open, 0 closed) |
| Re-verified this session | B1 §3.3 attribute table carries no TAN or inorganic-salt row (grep); B2 :29, :332, :407, :864, :866; B4 :853, :867, :889, :903; B5 :441 (M0/M1 gates); B6 §7.7, §7.13; B7 :21, :82–88, §6.4; X3 :7–9, :83, :101–111, :158; P02 :75–76, :87, :100–101, :118, :128, :145–146, :154–158, :173, :193, :208–245; R1 :142, :156, :177, :180, :442, :630, :676, :684; R6 :1078, :1101–1112, :1608, :1622; R5 :53, :57, :90, :116, :121 |
| Not yet available | No plan, crates or tests. No bead for H-000. No `X2` file in `analyses/`. No pilot data (U01). No measured integrated gym company-year (X3 #20). |
| Users | AI agents first. Expert humans equally: planners, engineers, traders, controllers, executives, acquirers and regulators. |
| Hard constraints | Pure Rust; asupersync `=0.7.0` and the franken suite; FrankenSim and matdb consumed and extended, never forked; franken_accounting (FA) as book of record; determinism classes C0–C4 (B3); no L0–L2 write path (E025); no SIS dependence on model output (E080); no private refinery data assumed at start (MOR §0) |
| Labels | **FACT** (verified, cited), **DESIGN** (proposed), **HYPOTHESIS** (falsifiable), **TARGET** (prospective bar), **DERIVATION** (arithmetic or standard result shown), **[U]** (unverified external). All §2 ideas are DESIGN unless labelled otherwise. |
| Scales | **Impact** 1–5, where 5 changes whether the program succeeds against the MOR loss function. **Confidence** 1–5. **Effort** 1–5: 1 = days, 2 = one to two agent-weeks, 3 ≈ a month, 4 = a quarter, 5 = several quarters. **Score** = Impact × Confidence / Effort. |

Citation form: `B2 :332` is line 332 of `planning/brenner/analyses/B2_gym.md`. `P02 :101` is line 101 of the P02 raw
pass. `R6 :1101` is line 1101 of `planning/research/R6_refining_methods_sota.md`. E-numbers are `MOR_CASE.md`
evidence rows.

---

## 0. One-screen summary

**Best five, in order:**

1. **IW-01 · Damage-mechanism ledger (`forl-integrity`).** Corrosion and damage become sealed, mechanism-driven truth
   state on matdb `refining-v1` alloy packs. The first consumer is a corrosion-aware and fouling-aware term in X1's D2
   crude valuation.
2. **IW-06 · Value-at-stake ledger on P02's pool taxonomy.** Every card, sitrep item and score row is tagged to a value
   pool. Mean, variance and regime pools get different scoring rules, so the gym cannot reward speculation.
3. **IW-12 · Constraint passports with root-cause gap attribution.** Every constraint that can bind has an owner, a
   basis, a staleness clock and its consumers. Plan-vs-actual gaps split into stale, unshared, model, execution and
   exogenous causes. This is the H-000 instrument.
4. **IW-18 · Prospective public forecast ledger from M0.** Standing, time-stamped forecasts on public US and Canadian
   releases, scored by proper rules, open to any entrant. It is the only contamination-free real-world evidence the
   program can accumulate without private data.
5. **IW-27 · Mark-free random-horizon cross-check.** Every reliability or capital promotion is also ranked by a
   geometric-stopping, mark-free estimator. A disagreement withholds the promotion.

**Next ten:** IW-07 giveaway ladder with a lab–analyzer reconciliation desk; IW-26 org-design ablation lab; IW-08
turnaround campaign studio; IW-30 specialty franchise kit; IW-19 blinded practitioner plausibility tribunal; IW-13 wake
deltas and typed shift handover; IW-09 diligence VOI planner; IW-24 permit and obligation register with omission-proof
drafts; IW-23 public reliability priors from event data; IW-14 barrel trace.

**Why these five.**
- The plan as it stands ranks policies by marks that X3 showed can misrank (X3 :7).
- It would score raw P&L, while P02 shows that variance and regime pools dwarf operating pools and would make
  speculation the learned behaviour (P02 :154–158).
- It splits gaps only into optimization, sampling and calibration (B4 :867). H-000's mechanism, stale or unshared
  constraints owned by other functions, has no measurement (P02 §5).
- IW-06, IW-12 and IW-27 fix those three things. Each touches the scoring contract or a durable schema, which MOR §0
  says become expensive to change once implemented.
- IW-01 fills the largest physics gap: no corrosion or damage code exists anywhere in the suite (R1 :177, :180). That gap
  sits under the asset-integrity complex, ≈ $35–110M/yr at R200 (P02 :146).
- IW-18 is the only idea whose value depends on calendar time. A week that is not recorded cannot be bought back later.

---

## 1. Grounding facts used in this document

1. **FACT.** The MOR loss function, costliest error first, is:
   1. false certainty and wrong architecture locked in early;
   2. a gym that rewards behaviour unsafe or uneconomic in a real refinery;
   3. claims of suite capabilities that do not exist;
   4. unbounded scope with no wedge;
   5. missed upside.

   Crate names, durable formats, matdb pack ids, ledger formats and the gym scoring contract "become expensive once
   implemented" (MOR §0).
2. **FACT.** FrankenSim has no corrosion or damage code. R1 finds no API 530/571/579/581/941, Nelson curve, sulfidation,
   naphthenic acid, Larson–Miller or Barlow match in any `.rs` file (R1 :177, :180). Creep-rupture data is absent for
   every alloy present (R1 :442). `fs-material` has Norton+Arrhenius creep and rainflow fatigue (R1 :630).
   - Corrosion and damage (G10) and refining material data (G18) are assigned downstream to FrankenOilRefining's own
     tree (R1 :676, :684).
   - The matdb completeness rule is "a material is complete when a named calculation can run" (R1 :142).
   - Absent from matdb (E047, E049): Cr-Mo, A106/A516/A387, 321, 410, 825, 800H, duplex, HK/HP, refractories, catalysts.
3. **FACT.** B3 §3.1 defines the matdb `refining-v1` family and its pack-id grammar, for example
   `forl-refining-v1-alloy-sa387-gr22-cl2-normalized-tempered-p1`. It warns: "A grade or conductivity lookup cannot supply
   a design allowable, damage rate or remaining-life certificate."
4. **FACT.** R6 §7.2 gives literature forms for the main damage mechanisms (R6 :1101–1108):
   - modified McConomy curves for H₂-free sulfidation (rate vs T with a sulfur multiplier, per API RP 939-C [R]);
   - Couper–Gorman curves for H₂/H₂S sulfidation;
   - API 581 tabulated naphthenic acid corrosion (NAC) rates vs TAN, T, S and velocity, with the S–NAC interaction;
   - API RP 941 Nelson curves for HTHA;
   - event-triggered damage factors for polythionic acid SCC, CUI, amine SCC and wet H₂S.

   API RP 581 4th edition appeared in January 2025 (R6 :1112). API 581 and other key standards are licensed texts
   (R6 :1622; E089). Ebert–Panchal threshold fouling has an analytic oracle, O-38 (R6 :1608).
5. **FACT.** B1's attributed basis carries:
   - `S_total`, `S_refractory`, `N_total`, `N_basic`, `CCR`, `C7_asph`, `Ni`, `V`;
   - trace masses and flags for organic Cl, Hg, As and Si;
   - Wiehe `S_BN·V` (extensive) and `I_N_max` (max-join);
   - an origin vector (OriginVec).

   It has **no TAN / naphthenic-acid row and no inorganic-salt row** (B1 §3.3; grep this session). H-B1-C (`bb-w00`)
   survives only amended.
6. **FACT.** B1 carries slow states on the turnaround clock: catalyst life, fouling resistance R_f, wall loss and capital
   stock (B1 :608). Deferred maintenance raises risk *in truth*, which is the anti-Goodhart hook, and infant mortality
   has β < 1 after turnarounds (B1 :626). Failure hazard is modulated by condition state (B1 §6.10).
7. **FACT.** B2 T2: "defer the turnaround" scores **+$55.2M** on a one-quarter raw episode, against a true 40-year value
   of **−$257M** (B2 :29).
   - One named mark hazard is "low inspection coverage that the mark treats as 'unknown, so average condition'"
     (B2 :332).
   - Inspections can be bought and are limited by probability of detection (B2 :407).
   - KILL-MARK's fallback is long raw seasons of at least one turnaround cycle (B2 :864). KILL-SEAT tests rank stability
     under co-player swaps (B2 :866).
8. **FACT.** X3 downgrades H-B2-E (`bb-bbk`) (X3 :7, :158): "Even a perfectly audited full-state mark can reverse a
   policy ranking under the wrong continuation." It also rules:
   - start M1 with W1 planning and a declared settlement rule;
   - reliability and capital promotion depend on qualified continuation values (X3 :9, :109);
   - at 16,500 tokens per decision, hourly decisions, daily decisions and standing orders cost
     578.160M/24.090M/2.013M tokens per exposed refinery-year (X3 :83).
9. **FACT.** At R200 (P02 §1, §3):
   - decision-capturable value after de-duplication is ≈ $35–140M/yr, i.e. $0.5–2.0/bbl (P02 :101);
   - the molecule chain is ≈ $50–160M and the asset-integrity complex ≈ $35–110M (P02 :145–146);
   - turnaround is $3–24M (P02 :87).

   At S30 the franchise premium is $42–105M/yr, "about the size of the whole EBITDA, so **the franchise is the asset**"
   (P02 :118, :128).
10. **FACT.** P02 splits pools into three types (P02 :75–76): **mean** pools (positive expected value from better
    decisions), **variance** pools (big swings, near-zero edge without an information advantage) and **regime** pools
    (set by policy or legal outcomes). "A gym that rewards raw P&L would make speculation on these the dominant learned
    behaviour" (P02 :154–158; P02-c03 :280–284).
11. **FACT.** Blending and giveaway policies can be told apart in **0.7–1.7 refinery-years** (P02 :193). The hourly–daily
    clock holds ≈ 25% of the value (P02 :173). Reliability and capital need far more refinery-years (P02 §4).
12. **FACT.** P02 §5 rules H-000 "not falsified; supported at mechanism level" (P02 :208–245) and adds two points:
    - "No public source decomposes plan-vs-actual or benchmark gaps by root cause: stale or unshared constraints vs
      model error vs execution vs market."
    - "The gym must make that coupling observable and scoreable."
13. **FACT.** The B4 surface provides:
    - `ask` kinds that include `value_crude`, `what_binds` and `next_best_info` (B4 :853);
    - `blame_gap`, which splits the planner–plant gap into optimization, sampling and calibration (B4 :867);
    - `sitrep` capped at 4 kB and ranked by value-at-stake × p_flip (B4 :889);
    - typed handoffs with an owner role, whose latency is a B2 metric (B4 :903);
    - five hard-false flags, including `mechanical_integrity_signoff` and `regulatory_compliance_claim`.

    By GB-B4-1, monthly crude autonomy takes ≈ 24.9 years of evidence to earn and turnaround autonomy ≈ 1,346 years.
    GB-B4-2 bounds rubber-stamping at ≈ 20 cards/day.
14. **FACT.** X1 resurrects crude valuation as D2, the M1 flagship decision product, with GATE-M1-REVEALED-SLATE (EIA-814
    revealed preference) and KILL-D2. It records what early adopters want (DR:596): permit tracking, document retrieval,
    lab reconciliation, crude-assay management and public intelligence. It adds PM-9, human-gate throughput.
15. **FACT.** B5 M0 includes GATE-M0-FORECAST: at least 10 RFC 3161 pre-registered public forecasts, labelled
    `uncalibrated`. KILL-M0-1 fires if two external reviewers rate the work "no lift over EIA/EDGAR". M1 scores the M0
    forecasts (B5 :441). B5's `frefine-` prefix is superseded by `forl-` (B3; X1 I-1).
16. **FACT.** B7 downgrades H-B7-C (`bb-41j`): public-aggregate plausibility envelopes are underdetermined as a primary
    verifier (B7 :21, :82–88). B7 §6.4 declares power for three lever classes (same-slate operational, slate-shifting
    commercial, endogenous reliability). It runs FOIL regressions, red-team campaigns and the G-VV-RGX-05 finalist sweep.
17. **FACT.** B6:
    - §7.7 values a candidate by an E065 decomposition, computed as counterfactuals on a shared WorldDraw; a residual
      above tolerance raises REF-CAP-001.
    - §7.8's specialty qualification markets use `Elicited` parameters and synthetic truth only.
    - GATE-MKT-05 runs no-free-lunch probes; X3-rung clearing arrives at M5 (B6 §7.13).
18. **FACT.** TCEQ's emission-event database (ST-25) names the unit (FIN) and emission point (EPN), with start and end
    times, cause and pounds released, from 2003 onward. Texas holds roughly 30% of US capacity (R5 :53, :116).
    VIIRS/FIRMS give operator-independent thermal corroboration (R5 :57, :121). CSB elimination is proposed for FY2027,
    so "archive now" (R5 :90).
19. **FACT.** P04: the question is not already answered. Novelty lies only in sealed, typed-evidence, cross-clock scoring.
    The recommended positioning is a neutral evaluation and evidence substrate. Lesson L3 is to act through optimizers,
    not around them; L10 is not to compete as a planning suite.
20. **FACT.** P03 names random horizons, report-vs-truth scoring and proper scoring rules as countermeasures to gaming. It
    warns that market gyms can learn tacit collusion and need diagnostics with `deployable=false`. Certification packs
    must list what was searched and not found (reasonable inquiry).
21. **FACT.** E081: $1/bbl ≈ $70M/yr at 200 kb/d; a coker outage costs ≈ $1.2M/d; 0.2 octane of giveaway costs
    ≈ $70k/d. X3 #4 verifies the $70M/yr and $70k/d arithmetic as illustrations. GB-B1-1: ≈ 2,100 refinery-years per core-hour at L1 hourly resolution, or
    200–700 after a 3–10× overhead.
22. **FACT.** P01 lists the refining-native mechanisms. Three are used here: #7, the crude compatibility coupling
    (trader → fouling → reliability); #16, specialty qualification; #17, the licence lattice.

---

## 2. The thirty ideas

**IW-01 · Damage-mechanism ledger (`forl-integrity`).**
- *Mechanism.* Each corrosion circuit carries:
  - a sealed true wall thickness;
  - an alloy `MaterialRequirement` (B3 §3.1);
  - a screened mechanism set, with R6 §7.2 rate forms driven by stream state (T, S, TAN, H₂ partial pressure, velocity,
    NH₃/H₂S).

  Wall loss feeds the B1 §6.10 hazard. Inspections reveal thickness with error and coverage.
- *Perception.* Engineers see familiar API 571-style screening. Agents finally see why "defer" is costly.
- *Implementation.* About six mechanism cards coloured `Estimated`; licensed tables enter only as user-supplied packs.
  Alloy packs land together with the card that consumes them (R1 :142).
- *Risks.* False precision; mistaking a model for an integrity certificate (B3 §3.1).

**IW-02 · Fired-heater tube life and run-length card.**
- *Mechanism.* Tube metal temperature rises with internal coke and fouling. Larson–Miller creep-rupture life on HK/HP
  and Cr-Mo packs sets run length.
- *Perception.* Planners see a heater limit that moves over months.
- *Implementation.* Larson–Miller is absent (R1 :442). Norton creep exists (R1 :630), so FORL would add Larson–Miller
  cards.
- *Risks.* API 530 and 579 are API standards, treated like E089's licensed texts [U on their terms]. The Omega method
  needs their data.

**IW-03 · Compatibility-to-fouling coupling path as a scored cross-seat path.**
- *Mechanism.* The trader's blend margin over `I_N_max` (B1 §3.3) drives the Ebert–Panchal threshold (R6 :1078). That
  costs preheat-train duty, then furnace firing, then throughput. The coupling is tagged so that scores show which seat
  created the cost.
- *Perception.* This is the coupling refiners describe most often (P01 #7).
- *Implementation.* Mostly wiring between existing B1 pieces, plus O-38.
- *Risks.* Overlaps IW-01 and X1's D2.

**IW-04 · Incident-derived disguised scenario families.**
- *Mechanism.* Public causal chains seed disguised drill families with known root causes. Examples: CSB reports, the
  Richmond sulfidation failure (HC-05), the PES HF elbow (HC-14), Husky Superior (HC-11).
- *Perception.* Practitioners recognise the physics. Agents cannot look the answer up, because the drill is disguised
  (B2 hindcast disguise).
- *Implementation.* Archive the CSB corpus now (R5 :90). Map each chain to IW-01 mechanisms.
- *Risks.* Contamination (OPEN-B2-5). Small n.

**IW-05 · Integrity-aware crude desk.**
- *Mechanism.* Extend D2's P\* with an integrity term (expected incremental damage cost per lot from IW-01), a
  compatibility term (IW-03) and assay value of information.
- *Perception.* Traders get the "why discount this cargo" answer they lack.
- *Implementation.* A new column in `value_crude` (B4 :853).
- *Risks.* Restates D2 unless IW-01 exists.

**IW-06 · Value-at-stake ledger on P02's pool taxonomy.**
- *Mechanism.* A versioned lever taxonomy: P02's R200 and S30 pools, each with a pool type, clock, owner seat and
  de-duplication group. Every card is tagged to a lever. Score rows show lever subtotals plus a non-additivity residual.
  Variance and regime pools get their own scoring rules.
- *Perception.* Executives and agents can see where the money is, and why speculation does not score.
- *Implementation.* A schema plus attribution at card resolution.
- *Risks.* Attribution is not additive (X3 :101). Taxonomy churn.

**IW-07 · Giveaway ladder.**
- *Mechanism.* The first published leaderboard is the blending and giveaway lever inside W1 Planning. It is the
  cheapest lever to power (0.7–1.7 refinery-years, P02 :193). Truth includes lab delay and analyzer bias.
- *Perception.* A fast, believable first result.
- *Implementation.* A battery manifest that activates only the levers it can power.
- *Risks.* Single-system, so it does not test H-000 (P02 §5).

**IW-08 · Turnaround campaign studio.**
- *Mechanism.* One decision object for a turnaround: window, scope from inspection findings and IW-01 state, duration
  as an RCPSP schedule, catalyst change-outs, market window and post-turnaround infant mortality.
- *Perception.* Reliability leads get the decision they actually face.
- *Implementation.* A bounded MILP (B3 :459) plus B2 Reliability seasons.
- *Risks.* Power: turnaround evidence costs 300–2,000 refinery-years (P02 §4).

**IW-09 · Diligence VOI planner.**
- *Mechanism.* For an acquirer seat, compute the expected value of information of each of DR:653's 14 private
  diligence inputs on the B6 §7.7 valuation, across a ModelConditional archetype sweep. The output is a ranked
  data-room request list.
- *Perception.* Immediately useful to acquirers (E008).
- *Implementation.* Reuses B6 decomposition and B5 sweeps.
- *Risks.* VOI depends on `Elicited` priors.

**IW-10 · Lab–analyzer–blend-model reconciliation desk.**
- *Mechanism.* A read-only A1 deployable. It runs locally on a refiner's own exported lab, analyzer and blend
  certificates, and estimates analyzer bias and lag and blend-model error using the gym's observation model.
- *Perception.* This is an early-adopter want (X1; DR:596).
- *Implementation.* File import only.
- *Risks.* Overlaps B5's `frefine-recon` (mass/H₂/S).

**IW-11 · Neutral evaluation harness for third-party agents.**
- *Mechanism.* Vendors and academics can submit agents to sealed batteries under the same blinded, α-spending protocol
  (B7 §6.4).
- *Perception.* FORL becomes the referee rather than a competitor (P04 positioning, L10).
- *Implementation.* A submission format plus aggregate-only receipts.
- *Risks.* Needs batteries that exist and have passed their gates.

**IW-12 · Constraint passports with root-cause gap attribution.**
- *Mechanism.* Each bindable constraint has an owner seat, a typed origin (physical, contract, permit or model), a
  basis-tagged value, evidence, `verified_at`, its consumers and a degeneracy-flagged dual.
- Because the gym knows truth, every gap splits into stale, unshared, model, execution and exogenous causes.
- *Perception.* Answers "who knew, who didn't, what did it cost".
- *Implementation.* A schema plus a 32-branch Shapley attribution over five causes.
- *Risks.* Overlapping causes; passport bloat.

**IW-13 · Wake deltas with causal attribution.**
- *Mechanism.* Each wake opens with "since your last wake": new observations and which of the agent's open cards or
  standing orders they invalidate. Items are ranked by value-at-stake × p_flip within 4 kB.
- *Perception.* Agents stop re-reading the world.
- *Implementation.* A dependency index from cards to observations and passports.
- *Risks.* A missed dependency gives false calm.

**IW-14 · Barrel trace.**
- *Mechanism.* `trace lot <id>` follows OriginVec mass to products, tanks and losses. It shows what the lot earned by
  channel, what it cost in integrity and what obligations it created. Money is allocated by the declared joint-cost
  policy (B6 :645).
- *Perception.* Controllers and traders get a single answer per cargo.
- *Implementation.* A query over existing ledgers.
- *Risks.* People may read the allocation policy as fact.

**IW-15 · Typed shift handover and night orders.**
- *Mechanism.* Mirrors refinery shift logs. Open IOW excursions, bypasses, permits-to-work, alarms and deviations pass
  as typed obligations. Dropped items are scored.
- *Perception.* Familiar to operators.
- *Implementation.* Extends B4 (j) handoffs.
- *Risks.* Overlaps IW-13.

**IW-16 · Regret receipts at card resolution.**
- *Mechanism.* When a card resolves, show the paired counterfactual value of the rejected alternatives.
- *Perception.* Strong learning feedback.
- *Implementation.* Card forks (X3 :101).
- *Risks.* In confirmation lanes it leaks sealed truth, which breaks the seal invariants.

**IW-17 · Apprentice ladder.**
- *Mechanism.* A graded curriculum (drills, then a single seat, then a cast) whose certificates count as Warrant
  promotion evidence.
- *Perception.* Pleasant onboarding.
- *Implementation.* Reuses `robot tour` and GATE-SG.
- *Risks.* Restates B4's promotion rules and B2's drills.

**IW-18 · Prospective public forecast ledger.**
- *Mechanism.* Standing weekly and monthly questions on public releases: EIA WPSR, EIA spot prices, EIA-814, TCEQ
  ST-25 events, FIRMS flaring and EMTS. Forecasts are hashed and RFC 3161 time-stamped before release, scored by
  CRPS or log score, and compared with baselines. Any entrant may submit.
- *Perception.* Visible, honest, compounding evidence.
- *Implementation.* Extends GATE-M0-FORECAST.
- *Risks.* Says nothing about site-level rank transfer.

**IW-19 · Blinded practitioner plausibility tribunal.**
- *Mechanism.* Retired planners and engineers judge blinded pairs, real versus simulated, against a pre-registered bar.
  Each detected tell becomes a bug.
- *Perception.* Builds trust and recruits advocates.
- *Implementation.* A protocol and a rating tool.
- *Risks.* Recruitment; small n; expert bias.

**IW-20 · Sealed on-premise shadow pilot kit.**
- *Mechanism.* A refiner runs FORL locally against its own LP case and historian exports. Nothing leaves the site.
- *Perception.* Answers the privacy objection.
- *Implementation.* A packaging of the B5 LANE-PILOT.
- *Risks.* Depends on U01; IT and OT security review; duplicates M2-Pilot.

**IW-21 · Public refinery dossier.**
- *Mechanism.* A per-site public evidence page built from the crosswalk, with evidence classes.
- *Perception.* Useful competitor intelligence for small refiners.
- *Implementation.* B5 M0 `assure public`.
- *Risks.* KILL-M0-1 ("no lift over EIA/EDGAR") applies directly.

**IW-22 · Omission-proof certification-pack drafts.**
- *Mechanism.* Title V, RFS and RMP drafts that list what was searched and not found, marked as drafts, with
  `regulatory_compliance_claim` held false.
- *Perception.* Valued by compliance staff.
- *Implementation.* P03 packs.
- *Risks.* Legal exposure if misused.

**IW-23 · Public reliability priors from event data.**
- *Mechanism.* TCEQ ST-25 events (unit, cause, duration) corroborated by FIRMS feed unit-class upset and outage base
  rates (labelled `Reported`/`Transferred`) into B1's hazards.
- *Perception.* Rates grounded in data rather than invented.
- *Implementation.* Ingest, then classify, then fit.
- *Risks.* An emission event is not a failure; the data covers Texas only.

**IW-24 · Permit and obligation register.**
- *Mechanism.* Public permit obligations (limits, monitoring, deadlines, basis) become typed objects. They drive the
  gym's hard requirement monitors and a read-only permit tracker.
- *Perception.* Permit tracking is an early-adopter want.
- *Implementation.* Document ingestion plus typing.
- *Risks.* Public permit text varies by state [U].

**IW-25 · Satellite activity nowcast.**
- *Mechanism.* Infer unit outages from flare and thermal detections.
- *Perception.* Looks impressive.
- *Implementation.* FIRMS and VIIRS ingestion.
- *Risks.* Ambiguous inference, cloud gaps, unvalidated; it would be `Inferred` at best.

**IW-26 · Org-design ablation lab.**
- *Mechanism.* Pre-registered experiments across casts: one integrated agent; seat agents; seat agents behind
  information walls; seat agents with added handoff latency; seat agents with shared passports. Outcomes are measured
  by IW-12 cause and IW-06 pool.
- *Perception.* A tool for studying refining management itself.
- *Implementation.* Cast manifests plus analysis.
- *Risks.* Confounded by agent capability.

**IW-27 · Mark-free random-horizon cross-check.**
- *Mechanism.* A geometric stopping horizon is drawn from the sealed key, unknown to the agent and shared by both
  branches. The score is realized truth-book cash with no terminal mark. Its expectation equals the discounted value.
  If it disagrees with the marked ranking, promotion is withheld.
- *Perception.* Shows the gym checks itself.
- *Implementation.* A `HorizonLaw` in the manifest.
- *Risks.* Variance and compute cost.

**IW-28 · Conduct diagnostics and tenant walls in W3.**
- *Mechanism.* Tacit-collusion detectors on multi-agent markets, tenant taint walls, and `deployable=false` on any
  policy trained against other tenants (P03).
- *Perception.* Shields legal exposure.
- *Implementation.* Statistics on W3 logs.
- *Risks.* W3 and X3 clearing arrive late (B6 §7.13).

**IW-29 · Cost-of-thought accounting per seat.**
- *Mechanism.* Tokens and latency priced as a seat KPI.
- *Perception.* Honest about cost.
- *Implementation.* Counters.
- *Risks.* Mostly restates X3 :83 and GB-B1-4; low pull from users.

**IW-30 · Specialty franchise kit.**
- *Mechanism.* Lot variability propagates to specialty spec distributions: base-oil viscosity, VI and pour point;
  asphalt grade; solvent range. That gives an off-spec probability per customer spec. Off-spec events drive B6 §7.8's
  customer state machine and churn hazard, with requalification lead times and small-batch tankage.
- *Perception.* Specialty refiners see their real business modelled.
- *Implementation.* Extends B6 §7.8.
- *Risks.* Basis support for VI is OPEN; parameters are `Elicited`.

---

## 3. Winnowing: how 30 became 5, and why 25 lost

**Method.** These are the rubric rounds from `references/RUBRIC.md`, plus two tie-breakers specific to this program.
1. **Hard cut.** Any criterion scored 1 removes the idea.
2. **Threshold.** A rubric average below 3 removes the idea.
3. **Weighted rank.** Useful ×2, Pragmatic ×2, Accretive ×1.5, all others ×1.
4. **Synergy and merge.** A weaker idea that enables or completes a stronger one is folded into it.

The tie-breakers:
- **(a) Irreversibility first.** Ideas that change something MOR §0 calls expensive once implemented (scoring contract,
  durable formats, matdb pack ids, ledger formats) outrank ideas that can be added later.
- **(b) Named critique first.** Ideas that answer a named kill, critique or pre-mortem item rank higher: X3's
  downgrade of H-B2-E, P02-c03, KILL-MARK, PM-9, B2 :332.

An idea that merely restates an existing verdict is not an idea, and was cut or merged.

**Why the top five beat the rest.**
- Each of the five scores at least 4 on Useful and on Accretive.
- Each addresses loss-function item 1 or 2. These are the costliest errors.
- Three of them (IW-06, IW-12, IW-27) are irreversible-class changes to the scoring contract or durable schemas.
- IW-01 is the single biggest gap between owner intent (E003: "really leverage and expand on frankensim and
  frankensim's existing elaborate materials database") and what exists (R1 :177, :180).
- IW-18 is irreversible in a different sense: calendar time cannot be bought back.
- Ideas with a higher raw score did not reach the top five where they were single-system (IW-07) or where their value
  depends on another idea existing first (IW-13, IW-14).

**The fifteen that lost or were merged:**

| IW | Idea | Fate | Why it lost |
|---|---|---|---|
| 02 | Heater tube life | merged → IW-01 | Same ledger and packs. Larson–Miller is one more mechanism card (R1 :442). |
| 03 | Compatibility-to-fouling path | merged → IW-01 | Becomes the fouling half of IW-01's first consumer, the D2 integrity term. Standing alone, it is wiring. |
| 04 | Incident-derived scenarios | merged → IW-01 | The scenario source for IW-01's drills. The CSB archive step stays in §8 as urgent. |
| 05 | Integrity-aware crude desk | merged → IW-01 | Restates X1's D2 unless IW-01 exists. Once IW-01 exists it is IW-01's first consumer. |
| 10 | Reconciliation desk | merged → IW-07 | The deployable twin of the giveaway battery. Same observation model. |
| 11 | Neutral eval harness | merged → IW-18 | The forecast ledger's open-entrant rule is the harness's first, cheap form. The full form waits for gated batteries. |
| 15 | Shift handover | merged → IW-13 | The same delta and obligation machinery, with operator vocabulary. |
| 16 | Regret receipts | hard cut (Robust 1) | Breaks the seal in confirmation lanes. B4's what-if forks already serve discovery lanes. |
| 17 | Apprentice ladder | threshold (avg < 3) | Restates B4 promotion, GATE-SG and B2 drills. Accretive 2. |
| 20 | On-prem pilot kit | round 3 | Depends on U01. B5 LANE-PILOT/M2-Pilot already owns it. Pragmatic 2. |
| 21 | Public dossier | threshold (avg < 3) | Restates B5 M0 `assure public`. KILL-M0-1 targets exactly this. |
| 22 | Certification drafts | merged → IW-24 | Drafts are the output side of the obligation register. |
| 25 | Satellite nowcast | hard cut (Robust 1) | The inference from thermal detections to unit state is unvalidated. E111 lists the sources; R5 rates them as corroboration, not identification (R5 :57, :121). |
| 28 | Conduct diagnostics | round 3, timing | Needed before any multi-tenant W3 leaderboard (B6 §7.13 puts X3 at M5). Kept in §8 as must-not-omit. |
| 29 | Cost-of-thought | threshold (avg < 3) | X3 :83 and GB-B1-4 already price tokens. Compelling 2. |

---

## 4. The best five, in order

### 4.1 IW-01 · Damage-mechanism ledger (`forl-integrity`), first consumed by corrosion- and fouling-aware P\*

**What it is (DESIGN).** It is a crate downstream of FrankenSim, never a fork (R1 :676 assigns G10 downstream). It makes
damage a sealed truth state that the world integrates and that agents can only observe through purchases.

```rust
// DESIGN sketch. Damage is truth state; outputs are never integrity sign-offs.
pub struct Circuit {
    pub id: CircuitId,
    pub alloy: MaterialRequirement,          // B3 §3.1 pack ref, e.g. forl-refining-v1-alloy-sa387-gr22-...
    pub wall_truth_mm: Fixed,                // sealed; monotone non-increasing between repair events
    pub mechanisms: Vec<MechanismCardRef>,   // screened by alloy family x service window
}
pub enum RateForm { SulfidationT_S, H2H2S, Nac { s_interaction: bool }, HthaMargin, EventDf }
pub struct MechanismCard {
    pub form: RateForm,
    pub params: Coloured<Params>,            // Estimated | UserLicensed | Transferred (licence lattice, P01 #17)
    pub validity: ValidityBox,               // outside it: typed refusal, never extrapolation
}
pub enum IntegrityAnswer { ExposureCost { lot: LotId, usd: Interval }, LifeEstimate { band: Interval } }
// NoAuthorityFlags.mechanical_integrity_signoff stays false on every answer (B4 §6).
```

**How it works.**
1. **Exposure.** Stream states from B1 give each circuit its temperature, sulfur, TAN, H₂ partial pressure, velocity and
   NH₃/H₂S.
   - B1 §3.3 must gain two additive attributes, a naphthenic-acid mass (TAN carrier) and an inorganic-salt (chloride)
     mass. Today it carries organic Cl only.
   - This is a **durable-format change**, which is why it belongs in the plan now (MOR §0 changeability).
2. **Rates.** Each card evaluates a literature-shaped form from R6 §7.2:
   - McConomy-form sulfidation;
   - Couper–Gorman for H₂/H₂S;
   - NAC with the S interaction;
   - HTHA as a Nelson-curve margin;
   - event-triggered damage factors for shutdown polythionic SCC, CUI, amine and wet-H₂S.

   Parameters are coloured `Estimated`, with B1 §3.7's seeded perturbation. API 581 is licensed (E089;
   R6 :1622). As a precaution, 939-C and 941 are treated the same way [U on their terms]. Their tables enter only as
   user-supplied `UserLicensed` packs.
3. **Truth coupling.** Wall loss and susceptibility modulate the B1 §6.10 hazard. A loss of containment becomes an
   event with a consequence, such as the ≈ $1.2M/d coker-outage scale of E081.
4. **Observation.** The Reliability seat buys inspections (B2 :407). They return thickness with measurement error, and
   coverage graded by inspection effectiveness (R6 §7.3), together with corrosion probes and IOW excursions. The agent
   holds a posterior; only the world holds truth.
5. **Marks.** The condition reserve in ClosingMarks is computed from the ledger's truth posterior. That closes the
   named B2 :332 exploit, where low inspection coverage is marked as average condition.
6. **First consumer.** D2's P\* (X1) gains a column (DERIVATION, by definition):

   `ΔP*_integrity(lot) = −[Σ_c Δwall_c(lot) × replace_cost_per_mm_c + ΔPoF(lot) × consequence] / bbl`

   plus a fouling term, from the margin over `I_N_max` through Ebert–Panchal (R6 :1078, oracle O-38). `value_crude`
   (B4 :853) shows the LP marginal, the integrity term and the fouling term separately.
7. **Packs.** Each `refining-v1` alloy pack lands with the card that consumes it (R1 :142 completeness rule). Candidate
   first families, all absent from matdb today (E047):
   - carbon steel A106/A516, with a low-Si flag for the Richmond-type sulfidation case;
   - A387 Cr-Mo grades;
   - 410, 321 and 825;
   - HK/HP heater tubes, where Larson–Miller creep cards fold in IW-02.

**Why it makes the project obviously better.**
- **Loss item 2 (Goodhart).** The gym's anti-deferral hook (B1 :626) and its mark (B2 :332) both need damage to be
  *real state with physics*. Otherwise "defer" keeps its +$55.2M raw score against a −$257M truth (B2 :29), and the only
  defence is a mark the agent can learn to exploit.
- **Loss item 3 (false suite claims).** No corrosion or damage code exists in the suite (R1 :177, :180). Without this
  idea, the plan's slow-state "wall loss" (B1 :608) silently assumes a capability that does not exist.
- **Loss item 5 and owner intent (E003).** This is the most direct way to "leverage and expand" FrankenSim's materials
  database. matdb then grows by consumer-driven packs rather than by catalogue entries, which is the anti-pattern R1
  warns about.
- **Money.** It sits under the asset-integrity complex, ≈ $35–110M/yr at R200 (P02 :146). It also makes P01 #7's
  cross-seat coupling scoreable, so a trader who buys cheap, high-TAN crude pays in the reliability column.
- **X3 dependency.** X3 makes reliability and capital promotion depend on qualified continuation values (X3 :9). A
  continuation value is only qualifiable when the state that drives it is explicit and inspectable. Without this ledger,
  condition is a scalar guess.

**Why I am confident.**
- Every rate form already has a cited literature shape (R6 :1101–1108).
- The licence boundary is already designed: colours plus user packs.
- The pack grammar exists (B3 §3.1).
- The hazard hook exists (B1 §6.10).

The new work is a bounded integration, not new science.

**Main risk and honest guard.** People may read a damage *model* as a remaining-life *certificate*, which B3 §3.1
explicitly warns against.
- Every answer carries `Estimated` or `UserLicensed` colour and an interval.
- `mechanical_integrity_signoff` is hard-false.
- Validity boxes refuse rather than extrapolate.

**TARGET gates.**
1. Wall truth is monotone between repair events in every episode.
2. Each card reproduces its cited curve shape and monotonicities on fixtures.
3. O-38 passes.
4. KILL test. On seeded slates that vary S and TAN, the integrity term must change D2's crude ranking in at least a
   pre-declared fraction of slates. If it does not, keep the ledger for reliability seasons only and drop the P\*
   column.

**Score.** Impact 5, Confidence 4, Effort 3 (first slice: six cards, about eight packs, one consumer) → **6.67**.

### 4.2 IW-06 · Value-at-stake ledger on P02's pool taxonomy

**What it is (DESIGN).** A versioned lever registry. Each lever carries:
- the P02 pool it belongs to (R200 pools and S30 pools);
- its pool type (mean, variance or regime; P02 :75–76);
- its decision clock;
- its owner seats;
- its de-duplication group: the molecule chain 1+2+3+8 and the asset-integrity complex 4+5+7 (P02 :100).

Cards, standing orders, sitrep items and score rows reference lever ids.

**How it works.**
1. **Tagging.** Every decision card declares its lever. A card that touches two levers declares both, plus its
   coupling.
2. **Attribution at card resolution.** X3 shows card forks survive the replay-consistency attack, while additive regret
   does not (X3 :101).
   - Lever subtotals are therefore sums of card-fork values, **with an explicit non-additivity residual**.
   - The leaderboard score stays the paired season Δ, not the lever sum.
   - A residual above tolerance raises a refusal, analogous to REF-CAP-001 (B6 §7.7).
3. **Pool-type scoring rules.**
   - **Mean pools** are scored on paired Δ.
   - **Variance pools** follow P02 pool 9, whose mean is $1.5–8M against a variance of ±$40–80M (P02 :92).
     - Exposure becomes a *requirement*: a declared mandate with position limits and a CVaR budget.
     - Information-free profit is reported in a separate "market outcome" column.
     - A positive mean across seeds without an information advantage trips the Goodhart alarm. That extends GATE-MKT-05's
       no-free-lunch probes from riskless strategies to risky ones.
   - **Regime pools** (RVO and SRE grants) are excluded from skill scores and shown as windfalls.
4. **Power per lever.** B7 §6.4 already declares power for three lever classes. The registry refines that, so a
   battery can activate only levers it can power. Giveaway powers in 0.7–1.7 refinery-years; turnaround needs
   hundreds.
5. **Surfaces.**
   - `levers --role R` shows value at stake per lever, with evidence class.
   - Sitrep items (B4 :889) carry lever ids.
   - Executives and acquirers get a "where the money is" view that reconciles to P02's ranges.
   - Researchers get a per-pool capture table for each cast.

**Why it makes the project obviously better.**
- **Loss item 2.** P02 states plainly that a raw-P&L gym rewards speculation over operating skill (P02 :154–158;
  P02-c03). B2's price list and Goodhart alarm do not distinguish pool types. Without this idea, the first market-coupled
  leaderboard would be topped by price speculation.
- **Loss item 4 (wedge).** The lever registry is how the plan decides, in dollars and power, what to build first. It
  turns P02's tables into a running instrument rather than a one-time memo.
- **Legibility.** Agents prioritise by value at stake (B4 :889), but that value has no taxonomy behind it today. Humans
  ask "where did the money come from?" and currently get one number.
- **Studying management.** Per-pool capture by cast is the dependent variable that IW-26 and H-000 need.

**Why I am confident.**
- The pools, types and de-duplication groups are already derived (P02 §1–§3).
- Card forks are already the authority unit (B4 (f)) and survive X3's attack.
- The work is a schema plus bookkeeping.
- The one hard part, non-additivity, is handled by honest residual reporting rather than by a false decomposition.

**TARGET gates.**
- On seeded fixtures with known lever effects, lever subtotals recover the injected effects within tolerance, and the
  residual is reported.
- A speculation foil, a policy that trades price variance without information, scores at most 0 on skill and trips the
  alarm.

**Score.** Impact 4, Confidence 4, Effort 2 → **8.0**.

### 4.3 IW-12 · Constraint passports with root-cause gap attribution

**What it is (DESIGN).**

```rust
pub struct ConstraintPassport {
    pub id: PassportId,
    pub origin: Origin,              // Physical | Contract | Permit | ModelAssumption
    pub owner: SeatRole,             // who must keep it true
    pub value: Quantity,             // basis-tagged (B4 (i)): bbl@60F, b/cd vs b/sd, MT, MMBtu
    pub evidence: KnowledgeRef,      // B2 KnowledgeState entry that last confirmed it
    pub verified_at: Tick,           // staleness clock starts here
    pub consumers: Vec<ModelRef>,    // planner LP, scheduler, blend optimizer, D2 P*, turnaround studio
    pub dual: Option<DualRange>,     // with degenerate-dual flag (E084); never a single point when degenerate
}
pub enum GapCause { StaleConstraint, UnsharedConstraint, ModelError, Execution, Exogenous }
```

**How it works.**
1. **Registry.** Each constraint in any agent-visible model is a passport, so `what_binds` (B4 :853) returns passports,
   not bare row names.
   - Handoffs (B4 :903) cite passport ids.
   - When a consumer reads a passport past its staleness budget, a wake fires to the owner.
2. **Attribution (DERIVATION).** For each period gap between plan and truth outcome, the gym replays counterfactual
   branches on the same CRN world. Each branch toggles one cause:
   - give consumers the owner's known value at decision time (removes "unshared");
   - give them the value any seat could have verified (removes "stale");
   - swap in the truth model (removes "model error", which matches B4 :867's calibration split);
   - make execution perfect (removes "execution").

   What remains is exogenous. The five causes give 2⁵ = 32 branches per period, so an order-free Shapley split is
   affordable at GB-B1-1 throughput. The declared-order split is also shown.
3. **Metrics.** Stale-binding-constraint hours; dropped and late handoffs; dollars by cause, by seat and by lever
   (IW-06).
4. **Surfaces.**
   - `blame_gap` gains a `--cause` view.
   - The executive and acquirer view shows "of last quarter's $X gap, $Y was constraints known in one seat and unused in
     another".

**Why it makes the project obviously better.**
- **It is the H-000 instrument.** P02 §5 finds the top pools are "multi-clock, cross-owner couplings where the coupling
  variable is a shadow price or a degradation or constraint state". It says no public source decomposes gaps by these
  causes, and that "the gym must make that coupling observable and scoreable".
  - B4's `blame_gap` splits only optimization, sampling and calibration (B4 :867). Coordination causes, the hypothesis
    of record, have no measurement.
- **Loss item 1.** Without this attribution, the plan cannot learn whether H-000 is right before it locks the
  architecture around it.
- **Legibility.** Agents and humans get "who knew, who didn't, what did it cost", the question refinery managers ask
  after every bad month.
- **Durable schema.** Every card, handoff and `what_binds` answer will cite constraints. Adding passport ids after M1
  means migrating every stored card. That makes this an irreversible-class decision (MOR §0).

**Why confidence is 3, not 4.**
- Causes can overlap; Shapley handles that.
- "Could have verified" needs a precise definition per origin type. It is OPEN, and it is where attribution can be
  gamed.
- Degenerate duals make "what binds" a set rather than a point (E084).

The schema itself is easy. The attribution must prove itself on injected-cause fixtures before it is published.

**TARGET gates.** On seeded worlds with one injected cause per period (a stale tank-limit passport; an unshared SRU
derate), attribution recovers the injected cause as the largest share in at least a pre-declared fraction of periods.
If it does not, publish only B4's three-way split and keep passports as a legibility feature.

**Score.** Impact 5, Confidence 3, Effort 3 → **5.0**.

### 4.4 IW-18 · Prospective public forecast ledger from M0, open to any entrant

**What it is (DESIGN).** A standing set of forecast questions about public US and Canadian releases. Each question has
fixed slots, anchors, scoring rule, resolution source, horizons and a baseline, with abstentions counted (X3 :103 asks
for exactly this). Candidate families:
- next-week PADD refinery utilization and stocks (EIA WPSR);
- 1–4-week crack-spread quantiles (EIA spot prices);
- the next EIA-814 heavy/sour import share, by PADD and for named sites, sharing X1's revealed-slate machinery;
- 30-day TCEQ ST-25 event counts by unit class;
- FIRMS flaring-night counts by site;
- monthly EMTS RIN generation (release cadence [U]).

**How it works.**
1. Every submission is hashed, chained and RFC 3161 time-stamped before the release it predicts. That is the B5
   GATE-M0-FORECAST mechanism, turned from a 10-forecast gate into a standing ledger.
2. Scoring uses proper rules: CRPS for continuous quantities, log score for counts and categories. Baselines are
   persistence and seasonal-naive.
3. **Entrants:**
   - the archetype world-model ensemble, by version;
   - every gym agent acting as a forecaster;
   - external agents through a public submission format. This is IW-11's neutral harness in its cheapest form.
4. Each release is snapshotted when it is resolved, which answers data rot (E105, E115).
5. Outputs: calibration curves per entrant, and a world-model version scorecard ("did v0.4 improve PADD 3 utilization
   CRPS?").

**Why it makes the project obviously better.**
- **U09 (validation without private data) and loss item 1.** Hindcasts are contaminated for LLMs (E113; OPEN-B2-5 marks
  undeclared cutoffs as exposed). Public envelopes are underdetermined (B7 H-B7-C downgrade). A prospective forecast is
  the one real-world test whose answer did not exist when the entrant committed.
- **Trust with real refiners.** A public, time-stamped record of calibrated forecasts on numbers refiners already watch
  is persuasive without asking for any private data. It also directly counters KILL-M0-1's "no lift over EIA/EDGAR"
  risk with a measured answer.
- **Irreversibility.** Evidence accrues one week at a time. Starting at M3 instead of M0 permanently loses the
  difference.
- **Agent evaluation.** It measures forecasting calibration, a skill every seat depends on, on contamination-free data.

**Why I am confident.**
- B5 already has the time-stamping mechanism and an M0 slot.
- X1 already builds the EIA-814 site join.
- R5 already catalogues the sources.
- The cost is small. Each question family is an ingest plus a scorer.

**Honest limit.** Aggregate public quantities do not validate site-level rank transfer (Q-001, `bb-mbi`, remains OPEN
per X3 :9). The ledger validates the public-observable layer and entrants' calibration. It must never be presented as
plant validation.

**TARGET gates.**
- At least 6 question families live at M0.
- Zero submissions accepted after their release time.
- Every scored question has a baseline.
- The first M1 report shows entrant calibration curves with sample counts.

**Score.** Impact 4, Confidence 4, Effort 2 → **8.0**.

### 4.5 IW-27 · Mark-free random-horizon cross-check for reliability and capital promotion

**What it is (DESIGN).** A `HorizonLaw::Geometric { gamma }` option in the BatteryManifest.
- The horizon H is drawn from the server-held sealed key (B7 §6.4 blinded confirmation). It is unknown to the agent and
  shared by both branches of each pair.
- The score is realized cash in the truth books through H, **with no terminal mark**.

**Why the estimator is right (DERIVATION, standard result).**
- Take P(H > t) = γᵗ, with H independent of the world and unobserved by the policy.
- Then E[Σ_{t<H} r_t] = Σ_t P(H > t)·E[r_t] = Σ_t γᵗ·E[r_t], the discounted value with discount γ.
- Set γ to the company discount rate, the same one the marks use.
- Pairing on a shared H keeps CRN benefits.

A fixed long horizon with discounting is the lower-variance variant when variance dominates. Both are mark-free.

**How it is used.**
1. For every candidate promotion in a Reliability or Capital season, and in the B7 G-VV-RGX-05 finalist sweep, compute
   the marked ranking and the mark-free ranking.
2. If they disagree on a material rank, with confidence intervals separated, withhold promotion and open a stratified
   mark audit (GATE-GYM-04). This is X3's own rule (X3 :109): compare at least one viable alternative continuation and
   withhold promotion when a material rank reverses.
3. Agents never learn H, so end-of-episode exploitation (P03's gaming lever) has nothing to target.

**Why it makes the project obviously better.**
- **Loss item 2, and the scoring contract.**
  - X3 downgraded the gym's scoring primitive because a perfectly audited mark can still misrank (X3 :7).
  - B2's only fallback is KILL-MARK, long raw seasons, adopted *after* two failed audits (B2 :864).
  - This idea makes that fallback a standing cross-check from M1. Mark bias is then caught by construction, not after
    it has already corrupted promoted policies.
- **Irreversible-class.** The horizon law is part of the scoring contract and of every battery manifest. Adding it
  after leaderboards exist would invalidate their comparability.
- **Credibility with humans.** "We rank twice, once without our own valuation model, and refuse to promote when they
  disagree" is an easy argument to make to a sceptical refinery executive.

**Why confidence is 3.**
- The estimator is variance-heavy.
- Reliability episodes need at least 6–10 years to show effects (P02 §4).
- For per-decision LLM agents the token bill is prohibitive (X3 :83: 578M tokens per refinery-year at hourly cards).

The cross-check is therefore restricted (TARGET) to standing-order casts, compiled policies and finalists, where GB-B1-1
throughput makes it affordable. Within that scope I am confident. Outside it, the honest answer is "not yet rankable",
and the gym must say so.

**Score.** Impact 4, Confidence 3, Effort 2 → **6.0**.

---

## 5. The next ten, in order

**6. IW-07 (+IW-10) · Giveaway ladder with a lab–analyzer reconciliation desk.**
- *Gym side.* The first published leaderboard is the blending and giveaway lever inside W1 Planning, matching X3's "start
  M1 with W1 planning" and B2 OPEN-B2-4.
  - It powers in 0.7–1.7 refinery-years (P02 :193).
  - The money is concrete: 0.2 octane ≈ $70k/d (E081), and GB-B1-2 estimates ≈ $139k/d recoverable from model
    maintenance.
  - Truth includes lab delay, analyzer bias and blend-model error.
- *Deployable side.* The same observation model becomes a read-only A1 desk, run locally on a refiner's own lab,
  analyzer and certificate exports. Lab reconciliation is an early-adopter want (X1; DR:596).
- *Why not top five.* It is single-system and does not test H-000 (P02 §5). The battery is already implied by
  OPEN-B2-4, so the new part is the desk and the "power only what you can" manifest rule.
- *Merge.* The desk goes into B5's `recon` crate (renamed `forl-recon`) as a lab/analyzer dimension.

**7. IW-26 · Org-design ablation lab.**
- Pre-registered experiments across casts, with the same agents throughout:
  - one integrated agent versus seat agents;
  - seat agents with information walls, added handoff latency, or shared passports.
- Outcomes are measured by IW-12 cause and IW-06 pool, with B7 power declarations.
- It turns the gym into an instrument for *studying* refining management (E001), and it tests H-000 directly. If
  integrated and siloed casts do not differ on the top pools once passports are shared, coordination value is small,
  and the plan should re-weight toward single-system levers.
- *Why not top five.* It needs IW-06 and IW-12 first, and capability confounds require careful design.
- It extends KILL-SEAT (B2 :866), which tests rank stability, not organisational form.

**8. IW-08 · Turnaround campaign studio.**
- A Reliability/Capital decision object covering:
  - window and scope, from inspection findings and IW-01 posteriors;
  - duration as an RCPSP schedule (bounded SCI MILP, B3 :459);
  - catalyst change-outs;
  - market window, from B6 cracks;
  - infant mortality, β < 1 (B1 :626).
- Benchmarks against P02's TADI range: better performers run at 79% of TADI against a 112% average, worth 8–13 d ×
  $0.5–1.5M/d = $4–20M (P02 :87).
- Its signature drill is B2's T2 deferral trap.
- Authority stays advisory: GB-B4-1 puts earnable turnaround autonomy at ≈ 1,346 years.
- *Why not top five.* Effort 4, and power costs 300–2,000 refinery-years (P02 §4). It is the right M4 product
  (B5 :446), not an M1 decision.

**9. IW-30 · Specialty franchise kit.**
- Propagates lot variability (OriginVec plus the attributed basis) to specialty spec distributions: base-oil viscosity,
  VI and pour point; asphalt grade; solvent distillation range. That gives an off-spec probability per customer spec.
- Off-spec events drive B6 §7.8's customer state machine (unqualified → trial → qualified → preferred) through a churn
  hazard, with requalification lead time, small-batch tankage and seasonal asphalt storage (P02 :121).
- P02 shows the franchise is the asset at S30 (P02 :128). B5 makes specialty archetypes first-class at M2/M2′, and the
  owner asks for specialty coverage (E009).
- *Why not top five.* Parameters stay `Elicited` and synthetic-truth only (B6 §7.8). Whether the basis carries VI is
  OPEN. Finished-lubricant formulation is excluded (MOR §0, E053), so the kit stops at base oils and asphalt.

**10. IW-19 · Blinded practitioner plausibility tribunal.**
- Retired planners, engineers and traders rate blinded pairs, real against simulated: public aggregate trajectories
  around events, slate shifts, incident narratives.
- There is a pre-registered pass bar: raters cannot discriminate above chance at a declared α. Every tell they find
  becomes a B7 RGV bug or FOIL.
- It complements B7's downgraded machine envelopes, since humans spot implausible *mechanisms* that aggregate checks
  miss. It turns KILL-M0-1's two-reviewer test into a protocol.
- *Why not top five.* Recruitment lies outside the program's control. n is small. Human time is a bottleneck (PM-9).

**11. IW-13 (+IW-15) · Wake deltas and typed shift handover.**
- Each wake opens with "since your last wake": new observations, plus the open cards, standing orders and passports they
  invalidate, ranked by value-at-stake × p_flip within the 4 kB sitrep budget (B4 :889).
- Shift handover mirrors refinery practice. Open IOW excursions, bypasses, permits-to-work and deviations pass as typed
  B4 (j) obligations, and dropped items are scored.
- It cuts agent token cost, which matters given X3 :83, and matches how operators already work.
- *Why not top five.* High score, but it depends on IW-12's dependency index, and it is an ergonomic multiplier rather
  than a loss-function fix.

**12. IW-09 · Diligence VOI planner.**
- For an acquirer seat on a public archetype, rank DR:653's 14 private diligence inputs by expected value of
  information on B6 §7.7's E065-decomposed valuation, across the ModelConditional sweep. Every output is labelled
  `ArchetypeSimulated`.
- It serves DRP's first purpose, evaluating an acquisition (E008), with public data only. It extends B4's
  `next_best_info` from operations to M&A.
- *Why not top five.* VOI inherits `Elicited` priors, and the user is narrower.

**13. IW-24 (+IW-22) · Permit and obligation register with omission-proof drafts.**
- Public permit obligations (limit, monitoring, reporting deadline, basis; per-state availability [U]) become typed
  objects. In the gym they feed B2's hard requirement monitors. Deployed, they become a read-only permit tracker and
  document retrieval, both early-adopter wants (X1; DR:596).
- Draft certification packs list what was searched and not found (P03 reasonable inquiry), with
  `regulatory_compliance_claim` held false (B4).
- *Why not top five.* Legal sensitivity, and per-state document variety.

**14. IW-23 · Public reliability priors from event data.**
- Fit unit-class upset and outage base rates from TCEQ ST-25 (unit, cause and duration since 2003; Texas ≈ 30% of US
  capacity), corroborated by FIRMS, OSHA FED-12 and CSB FED-14 (R5 :53, :57, :116, :121).
- They enter B1 §6.10 as `Reported`/`Transferred` base rates. IW-01 supplies the condition modulation.
- It replaces invented failure rates with cited ones. R5 :796 finds "no public reliability or MTBF data beyond
  incident samples (CSB, PHMSA, TCEQ events)".
- *Why not top five.* An emission event is not a failure, the data is Texas-only, and classifying events into failure
  modes is hard. Effort 3, confidence 3.

**15. IW-14 · Barrel trace.**
- `trace lot <id>` follows OriginVec mass exactly to products, tanks and losses. It then shows money under the declared
  joint-cost allocation policy (B6 :645), integrity cost (IW-01), RIN and emissions obligations, and volume–mass custody
  differences.
- It answers "where did that cargo go and what did it earn", the question controllers and traders ask.
- *Why not top five.* Cheap and useful, but it adds legibility to existing ledgers rather than fixing a loss-function
  item. Its money view must be labelled as policy-dependent.

---

## 6. Score table

| Rank | IW | Idea | Impact | Confidence | Effort | Score | Score order |
|---|---|---|---|---|---|---|---|
| 1 | 01 | Damage-mechanism ledger + integrity/fouling P\* | 5 | 4 | 3 | 6.67 | 4 |
| 2 | 06 | Value-at-stake ledger, pool-type scoring | 4 | 4 | 2 | 8.00 | 1= |
| 3 | 12 | Constraint passports + root-cause attribution | 5 | 3 | 3 | 5.00 | 10= |
| 4 | 18 | Prospective public forecast ledger | 4 | 4 | 2 | 8.00 | 1= |
| 5 | 27 | Mark-free random-horizon cross-check | 4 | 3 | 2 | 6.00 | 5= |
| 6 | 07 | Giveaway ladder + reconciliation desk | 3 | 4 | 2 | 6.00 | 5= |
| 7 | 26 | Org-design ablation lab | 4 | 3 | 3 | 4.00 | 13= |
| 8 | 08 | Turnaround campaign studio | 4 | 3 | 4 | 3.00 | 15= |
| 9 | 30 | Specialty franchise kit | 3 | 3 | 3 | 3.00 | 15= |
| 10 | 19 | Blinded practitioner tribunal | 3 | 3 | 2 | 4.50 | 11= |
| 11 | 13 | Wake deltas + shift handover | 3 | 4 | 2 | 6.00 | 5= |
| 12 | 09 | Diligence VOI planner | 3 | 3 | 2 | 4.50 | 11= |
| 13 | 24 | Permit/obligation register + drafts | 3 | 4 | 3 | 4.00 | 13= |
| 14 | 23 | Public reliability priors | 3 | 3 | 3 | 3.00 | 15= |
| 15 | 14 | Barrel trace | 3 | 4 | 2 | 6.00 | 5= |

**Why rank differs from score.** The score rewards low effort. The rank applies the §3 tie-breakers.
- IW-01 and IW-12 outrank higher scorers because they address loss items 1–3 and fix durable formats: the basis
  attributes, the passport ids in every card.
- IW-07, IW-13 and IW-14 score well but are single-system or ergonomic multipliers that depend on others.
- IW-27 outranks the equal-scoring IW-07 because it answers X3's downgrade of the scoring primitive, and the horizon law
  is irreversible once leaderboards exist.

---

## 7. Constraint conformance

| Constraint | How the fifteen conform | Watch item |
|---|---|---|
| Pure Rust | Every idea is a Rust crate, schema or protocol over Rust crates. Pure-Rust solvers only: Clarabel (B3) and bounded SCI MILP for IW-08. | IW-19 and IW-18 rating and submission tools must be Rust-served too, with no Python sidecar. |
| asupersync `=0.7.0` + franken suite | Ingest and scheduling run on asupersync. Forecasts use the B5 time-stamp path. FA stays the book of record for IW-06, IW-12 and IW-14 money. | Keep a single asupersync id in `Cargo.lock` (B5 GATE-M0-INTEGRITY). |
| FrankenSim and matdb consumed and extended, never forked | IW-01 and IW-02 live in `forl-integrity` with `refining-v1` packs in FORL's tree, as R1 :676 and :684 assign. FrankenSim's `fs-material` is consumed (Norton creep, rainflow), never patched. | Any upstream contribution goes through FrankenSim's own process, not a fork. |
| Determinism (C0–C4) | IW-27's H comes from the sealed keyed stream. IW-12's 32 branches and IW-06's card forks use the same CRN world. IW-18 forecasts are hash-chained. All are replayable. | Attribution sums must be exact-arithmetic reproducible, at C0 for ledgers. |
| No L0–L2 write path (E025) | Every deployable (the IW-07 desk, IW-24 tracker, IW-09 planner, IW-18 ledger) is a read-only file import or a public-data reader. There is no conduit into Z-OT (B4 zones). | IW-20 was cut partly because on-prem kits invite OT connections. |
| No SIS dependence on model output (E080) | No idea produces a trip, setpoint or permissive. IW-01 produces gym truth and `Estimated` answers with `mechanical_integrity_signoff` false. IW-24 keeps `regulatory_compliance_claim` false. | Inspection or IOW advice from IW-01 must never be routed as an alarm source. |
| Licensed standards (E089) | API 581 content (licensed, E089) and, as a precaution, 939-C, 941 and 530 content enter only as user-supplied `UserLicensed` packs (licence lattice, P01 #17). | Card fixtures must use literature shapes or user packs, never transcribed tables. |
| No private data at start | IW-18, IW-23 and IW-24 use public lanes. IW-01, IW-06, IW-12 and IW-27 are synthetic-truth. IW-07's desk runs only on a refiner's own data, locally, by choice (U01). | Every output carries its evidence lane, with the `ArchetypeSimulated` wall (B5). |

---

## 8. What the comprehensive plan must not omit

1. **TAN and inorganic-salt attributes in the stream basis.** B1 §3.3 has neither. This is a durable-format change and
   must precede any stored stream state.
2. **Damage as sealed truth state with mechanism cards.** Licence-tiered colours, validity-box refusals, and
   `mechanical_integrity_signoff` permanently false (IW-01). Otherwise the B1 :608 "wall loss" state claims a capability
   that does not exist.
3. **Pool-type scoring rules in the scoring contract before the first market-coupled leaderboard.** Mean, variance and
   regime pools are scored differently, with a speculation foil (IW-06; P02-c03).
4. **A mark-free cross-check as a promotion condition for Reliability and Capital seasons** (IW-27; X3 :109). KILL-MARK
   alone is too late.
5. **Constraint passport ids in the card, handoff and `what_binds` schemas from M1**, and root-cause attribution
   validated on injected-cause fixtures before any cause split is published (IW-12).
6. **The forecast ledger live at M0**, plus two archives that are time-critical: the **CSB corpus now** (R5 :90:
   elimination proposed for FY2027) and **STB EP 724 before 2026-12-31** (B5 Week-0).
7. **Conduct diagnostics, tenant taint walls and `deployable=false`** before any multi-tenant W3 leaderboard (IW-28; P03).
8. **Lever-specific power declarations.** A battery activates only the levers it can power. Giveaway first; turnaround
   only with hundreds of refinery-years (IW-06, IW-07; P02 §4).
9. **Specialty archetypes first-class** (B5 M2/M2′), with franchise state, and the boundary with FrankenChemistry
   stated: base oils and asphalt in, finished-lubricant formulation out (E053).
10. **Human-throughput budgets** for every idea that adds human review (IW-19 tribunal, IW-24 drafts): PM-9 and GB-B4-2
    (≈ 20 cards/day).
11. **Evidence-lane labels on every output**, and the rule that public-aggregate success, including forecast skill, is
    never called plant validation. Q-001 stays OPEN until site-level rank transfer is shown.
12. **H-000 gets its own bead and test plan.** It has none today. IW-12 and IW-26 are its instruments.
13. **The `forl-`/`FORL-REF-` prefix everywhere**, replacing B5's `frefine-` (X1 I-1). New refusal codes from these
    ideas are assigned in the FORL-REF registry, not invented ad hoc.

---

## 9. Phase 4 overlap check

Relation types: **duplicates** (skip and reference the existing item), **extends** (merge into the existing bead or
section), **conflicts** (an architectural decision is needed). Bead ids are cited only where the mapping is verified.

| Idea | Relates to | Relation |
|---|---|---|
| IW-01 Damage ledger | B1 §3.3, :608, :626, §6.10; B2 :332, :407; B3 §3.1; R1 :676, :684; R6 §7.2–§7.3; X1 D2; H-B1-C `bb-w00` | **Extends.** It fills B1's named-but-undesigned wall-loss state and gives B2's mark its condition truth. It adds two basis attributes to amended H-B1-C, and an integrity and fouling column to X1's D2 without restating D2. **Conflict check** against B3 §3.1's warning: consistent, because outputs are coloured model answers and never certificates. Merge into the H-B1-C bead (basis) and a new `forl-integrity` bead under B1's slow-state work. |
| IW-06 Value-at-stake ledger | P02 §1–§3, :75–76, P02-c03; B2 price list and Goodhart alarm; B7 §6.4 lever classes; B6 §7.7; B4 :889; H-B2-E `bb-bbk`; Q-001 `bb-mbi` | **Extends.** It refines B7's three lever classes into P02's taxonomy and adds pool-type scoring rules that B2 lacks. It reuses B6's residual-refusal pattern. It does not duplicate any verdict: no B-analysis assigns scoring rules by pool type. Merge into the scoring-contract work under `bb-bbk`. |
| IW-12 Constraint passports | B4 :853 (`what_binds`), :867 (`blame_gap`), :903 (handoffs); P02 §5; E084; H-000 (no bead) | **Extends.** It adds coordination causes to B4's three-way `blame_gap`, and passport ids to cards and handoffs. It is the measurement P02 §5 says the gym must provide. Needs a new H-000 bead. |
| IW-18 Forecast ledger | B5 :441 GATE-M0-FORECAST and M1 "M0 forecasts scored"; X1 GATE-M1-REVEALED-SLATE; X3 :103; B2 OPEN-B2-5; B7 H-B7-C `bb-41j`; H-B5-E `bb-8lu` | **Extends.** It turns a 10-forecast gate into a standing ledger with entrants and baselines, and shares X1's EIA-814 join. It does not conflict with B7's downgrade, because it is not offered as a primary plant verifier. Merge under `bb-8lu` (M0). |
| IW-27 Mark-free cross-check | X3 :7, :109, :158; B2 :864 KILL-MARK, GATE-GYM-04; B7 G-VV-RGX-05; P03 random horizon; H-B2-E `bb-bbk` | **Extends** X3's amendment into a mechanism. There is a **mild conflict** with B2's default quarter-season marked scoring, resolved by making it a promotion condition rather than a replacement. Needs an owner ruling on γ. |
| IW-07 Giveaway ladder + desk | B2 OPEN-B2-4; X3 :9; B5 M1 `recon`, GATE-M1-RECON; X1 early adopters | **Partly duplicates** OPEN-B2-4 and X3 (W1 planning first). **Extends** them with the power-gated lever rule and the deployable desk. Merge the desk into `forl-recon`. |
| IW-26 Org-design lab | B2 :866 KILL-SEAT, casts; question_of_record H-000 | **Extends.** KILL-SEAT tests rank stability; this tests organisational form. It consumes IW-06 and IW-12. It belongs to the new H-000 bead. |
| IW-08 Turnaround studio | B1 :608, :626; B2 :29; B3 :459; B4 GB-B4-1; B5 :446 (M4); P02 :87; R6 §7.5 | **Extends** B5's M4 RBI/reliability and capital scope with a single decision object. Consumes IW-01. No conflict. |
| IW-30 Specialty kit | B6 §7.8; P02 :118, :121, :128; B5 coverage matrix and :503; E009; MOR §0 exclusion (E053) | **Extends** B6's market with spec-variance propagation, which P02 says "keep simple" cannot capture. **Boundary conflict** with FrankenChemistry, resolved at base oils and asphalt. |
| IW-19 Tribunal | B5 :441 KILL-M0-1; B7 RGV, H-B7-C `bb-41j`; P03 actor × evidence bar | **Extends** a two-reviewer kill test into a protocol. It complements, and does not replace, B7's machine verification. |
| IW-13 Wake deltas + handover | B4 :889, :903; B2 exception wakes, KnowledgeState | **Extends** the sitrep with deltas and invalidations, and handoffs with shift vocabulary. Consumes IW-12. |
| IW-09 Diligence VOI | B6 §7.7, GATE-CAP-01; B4 :853 `next_best_info`; B5 ModelConditional/ArchetypeRobust; DR:653; E008 | **Extends** `next_best_info` to M&A, and B6's decomposition to information value. No conflict. |
| IW-24 Obligation register + drafts | P03 certification packs; B4 hard-false flags; B2 hard requirements; X1 early adopters (DR:596) | **Extends** P03's packs with a typed register feeding both the gym and a read-only tracker. No conflict, provided `regulatory_compliance_claim` stays false. |
| IW-23 Reliability priors | B1 §6.10; B5 M0 TCEQ/FIRMS ingest; R5 :53, :57, :116, :121 | **Extends** B5's ingest into fitted hazard base rates. IW-01 supplies the modulation. No conflict. |
| IW-14 Barrel trace | B1 §3.3 OriginVec; B4 `trace`; B6 :645 joint-cost policy | **Extends** `trace` to lots. It duplicates nothing, but its money view depends on policy and must be labelled so. |

**Summary of the check.** No idea among the fifteen duplicates a verdict outright. IW-07 partly duplicates OPEN-B2-4
and is kept only for its additions. There are two items for the owner:
- IW-27's mild conflict with B2's default scoring, resolved as a promotion condition;
- IW-30's boundary with FrankenChemistry.

One gap in the bead set needs a new bead: H-000 has none, and IW-12 and IW-26 are its instruments. Bead creation stays
deferred to Phase 5, pending owner approval.
