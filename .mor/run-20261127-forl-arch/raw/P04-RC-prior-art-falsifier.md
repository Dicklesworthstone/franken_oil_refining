RESULT_STATUS: MATERIAL_INCREMENT

# P04-RC — Reference class and prior-art falsifier (run 20261127-forl-arch)

Operator: Reference class. Assignment: P04-RC-prior-art-falsifier. Fresh-context subagent, 2026-11-27. Read-only; this
is the only file written. I did not read `planning/brenner/analyses/` or other agents' raw outputs.

**Tags.**
- [F] = I fetched and read the page (via the WebFetch summariser).
- [S] = search-result snippet or summary only, no page fetched.
- [U] = unverified or unknown.
- [DER] = my arithmetic. [INF] = my inference.
- **Every external source was accessed 2026-11-27.** The source register is in §10.
- "Vendor-claimed" (V) means the figure comes from the vendor, operator or consultant, and nobody independent has
  audited it.

---

## 0. Bottom line

1. **Falsifier: NOT already answered.** No public or licensable system has all three of:
   - (P1) a bottom-up multi-unit refinery simulator with assays, offsites, scheduling and planning;
   - (P2) an agent environment with sealed scoring across operational, commercial and capital decisions;
   - (P3) typed evidence and uncertainty on its outputs.

   What does exist:
   - P1 is covered substantially, but only by **licensed commercial portfolios**: Emerson/AspenTech most completely,
     then KBC/Yokogawa, AVEVA and Haverly.
   - P2 has no refinery instance.
   - P3 is absent from every external public description I found.
2. **The closest systems come at it from two directions:**
   - **Incumbents putting agents over their stacks:**
     - AspenTech AVA explains LP marginal values in Unified PIMS.
     - Honeywell Forge Plant Cognition (2026-10-27) offers agents plus an Omniverse twin "for simulation-based training
       and planning".
     - BCG built a proprietary "AI agents" optimizer for an unnamed Latin American refiner.
   - **Physics-free agent benchmarks** (EnterpriseArena, YC-Bench, CEO-Bench, Vending-Bench) are adding long horizons
     and capital decisions.
   - None of these seals its scoring or types its uncertainty in public.
3. **Base rates:**
   - In a bounded sample of 17 refinery AI or twin programs, I found 0 independently verified outcomes.
   - All documented closed-loop AI in refining is unit-scoped and either sits on top of APC/DCS or is advisory.
   - No refinery-wide RL or agent control deployment was found.
   - Autonomy forecasts have slipped. In 2020, 64% expected "fully autonomous operations" by 2030; at the NAMUR
     meeting in November 2025, most companies placed themselves between level 1 and level 2.
4. **The lessons with the most weight:**
   - Predictive fit is not decision quality: the "phantom optima" result (L2).
   - Direct RL on plant-wide refinery planning gives infeasible or trapped plans (L3).
   - Model maintenance and decay are the persistent cost (L5).
   - Frozen emulators with framework KPIs work, but curating them is slow (L6).
   - An announcement is not a deployment (L1).

---

## 1. WHAT I CHECKED

**Local files.**
- `MOR_CASE.md`: all of it.
- `question_of_record.md`: all of it, including the Falsifier.
- `R6_refining_methods_sota.md`: §5.1, §6.3, §11, §12 and §12.2. I extend these sections and do not repeat them.
- `deep-research-result-chatgpt.md`: the AI-opportunity section (E079, E080).

**57 web searches (2026-11-27), grouped by area.**
- **AspenTech and Emerson:** Imubit; Emerson–AspenTech acquisition; Aspen Unified/PIMS/scheduling; GDOT; Mtell;
  Fidelis; HYSYS Petroleum Refining reactors; PIMS uncertainty and Monte Carlo; strategic and multi-site planning;
  AVA.
- **Other vendors:** Yokogawa FKDPP (ENEOS) and FKDPP after 2023; KBC Petro-SIM and the Rompetrol outcome; AVEVA
  Spiral/PRO/II/Unified Supply Chain; Haverly; Honeywell UniSim/Profit/Forge.
- **Operators and enterprise programs:** ExxonMobil OPA and refinery ML; Shell Pernis; SK Innovation; ADNOC
  ENERGYai; Aramco Metabrain and Aramco–Emerson; bp–Palantir; C3–Baker Hughes; Cognite; Reliance (twice);
  refinery LLM copilots; Beyond Limits; Applied Computing; agentic whole-refinery startups.
- **Benchmarks and gyms:** AssetOpsBench; LLM process-control benchmarks; business-simulation LLM benchmarks;
  refinery RL environments; Gymnasium refinery or blending environments; deep RL crude scheduling; PC-Gym licence;
  BOPTEST adoption; L2RPN outcomes.
- **Public models:** NEMS LFMM; DWSIM; IDAES/Pyomo refinery benchmarks.
- **Training sims and games:** refinery games; IFP refinery game; operator training simulators (OTS).
- **Autonomy roadmaps:** Yokogawa IA2IA; NAMUR MTP/NOA; autonomy-level taxonomies; Yokogawa 2020 survey.
- **Adoption and gaps:** AI pilot scaling rates; refiner 10-K mentions of Imubit; Solomon quartiles; the gap between
  the LP plan and actual operation; Darby 2011 on real-time optimization (RTO).

**Pages fetched and read [F].**
- Imubit customers page and its 2024 launch release.
- Yokogawa FKDPP press release.
- BCG, "The AI-First Refiner".
- Control Global on the Port Arthur coker pilot.
- arXiv 2504.08642, 2503.22057, 2506.02255, 2503.19195, 2611.05179, 2603.23638, 2608.23885 and 2211.07357.
- The `EIAgov/NEMS` README.
- Petro-SIM 7.7 release.
- Honeywell Forge Plant Cognition.
- Borouge PoC.
- OGJ on Petromidia.
- Emerson CSO/MBO release.
- ExxonMobil OPA page.
- Powtech on NAMUR.
- Control Design on the six levels of autonomy.
- Semafor on Archimetis.
- Not read: the MDPI RTO-evaluation page returned **403**, and the RIL AGM transcript PDF was **not read**.

**Limits.**
- Snippets come from a summariser, so many vendor facts are [S] only.
- No paywalled journals or proprietary vendor documentation were accessible.
- An "absence" finding means none was found in a bounded search; it is not proof of non-existence.
- Internal systems at the majors could exist undisclosed [U].

---

## 2. Reference classes and causal comparability

FORL has two different outcome questions. Each needs its own reference class.
- **Q-gym** asks whether a physically honest, multi-clock refinery gym with sealed scoring gets built and used.
  Relevant classes: RC-D, RC-E, RC-F.
- **Q-real** asks whether agents scored in it earn authority in real companies, which is the owner's intent (E002).
  Relevant classes: RC-A, RC-B, RC-C, RC-G.

Using a Q-real base rate to judge Q-gym is the overreach this operator is warned about.

| RC | Class | Shared causal mechanism | Where comparability breaks |
|---|---|---|---|
| A | Commercial planning, scheduling and simulation stacks | Same assay/LP/delta-base/recursion physics and economics; same clocks (E076, E084) | Built for human planners; licensed; no sealed evaluation |
| B | Closed-loop AI or RL at unit level | An agent acts on a plant; sim-to-real; safety layering (E080) | Unit-scoped; minutes-scale clock; no commercial or capital decisions |
| C | Enterprise AI, twin and copilot programs | Organisational adoption across functions; the coordination thesis H-000 | Proprietary; outcomes undisclosed or vendor-claimed |
| D | Open-source and academic process and refinery models | A public-data-only spine (E070, E114) | Academic scale; few multi-clock models; licensing traps |
| E | Gyms and agent benchmarks | Sealed or framework-computed scoring; frozen emulators (E058, E090) | Not refinery; toy economics or single unit |
| F | Human training simulators and business games | Simulation that trains and evaluates decision-makers | Humans, not agents; scoring rarely published |
| G | Autonomy roadmaps | Forecasts of when autonomy is earned (U02) | Level definitions differ between bodies |

**Sensitivity to a broader or narrower class.**
- *Broader:* "enterprise AI pilots", where 95% are said never to reach production (MIT NANDA). That figure is
  contested: a Wharton critique says the methodology is opaque [S] (S57). It shares no refinery or physics mechanism,
  so I **did not import it**.
- *Narrower:* "a refinery-wide agent environment with sealed multi-clock scoring" has **n = 0**, so there is no base
  rate. The verdict rests on adjacent classes, and its uncertainty is stated accordingly.

---

## 3. Coverage matrix

Key:
- **Y** = meets the property; **P** = partial; **N** = not in any public description found; [U] = unknown.
- Outcome evidence: **I** = independent; **V** = vendor-, operator- or consultant-claimed; **A** = announcement only;
  **—** = none found.

| System (owner) | P1 multi-unit sim + assays + offsites + scheduling + planning | P2 agent env, sealed scoring, ops + commercial + capital | P3 typed evidence and uncertainty | Openness | Outcome evidence | Refs |
|---|---|---|---|---|---|---|
| Aspen Unified PIMS / PIMS-AO + Unified Scheduling (CSO/MBO, 2026) + GDOT + HYSYS Petroleum Refining + Fidelis (Emerson/AspenTech) | **Y as a licensed portfolio**: HYSYS PR has "rigorous modeling for all refinery reactors" and updates PIMS sub-models; multi-site PIMS; CSO takes data from PIMS. Offsites depth [U]. | **N**. AVA is an LLM advisor, not an environment. | **P**: Monte Carlo only in Fidelis (RAM/capex) [S] | Proprietary | V: GDOT "16 refinery sites"; PIMS-AO at >15 sites of one supermajor; Mtell warnings 45–60 days ahead | S04–S12 |
| Petro-SIM 7.7 + Acuity Process Twin Pro (KBC/Yokogawa) | **P/Y**: digital twin, expanded reactor suite, RTO, ML hybrid hub. Native scheduling [U]. | **N** | **N** ("UQ not mentioned" [F]) | Proprietary | Rompetrol site-wide twin (2020): **no outcome found by 2026** | S13–S15 |
| AVEVA Unified Supply Chain (ex-Spiral) + PRO/II | **P/Y**: planning, scheduling, assay, distribution; PRO/II link | **N** | **N** [U] | Proprietary | V: ADNOC "80% faster decisions" | S16 |
| Haverly GRTMPS / H/CAMS / H/Sched / H/Gal-XE | **P/Y**: planning, assay, scheduling, blending; unit physics through partner simulators | **N** | **N** [U] | Proprietary | V: Co-op scheduling horizon from 4–5 days to weeks | S17 |
| Honeywell UniSim + UOP + Forge Plant Cognition | **P**. Profit Suite and RPMS [U]. | **P(-)**: agents plus a twin "for training and planning"; no scoring contract | **N**: "preliminary, not guaranteed" | Proprietary | **A**: Dangote, future tense, >$0.29/bbl estimate | S18 |
| Imubit closed-loop AIO | **N** (unit learned models) | **N** | **N** | Proprietary | V: >90 → >100 controllers; $0.25–0.50/bbl; only Preem named | S01, S02 |
| Yokogawa FKDPP | **N** (one column) | **N** | **N** | Proprietary | V: 35-day test (2022) → adopted 2023; −40% steam | S03 |
| Aramco–Emerson hybrid models | **P** (CCR/Platformer, inside a multi-site, multi-period LP) | **N** | **N**: "98.5% accuracy" is a point metric | Proprietary | V | S21 |
| BCG agentic optimizer (Latin America, unnamed) | **P** [U]: supply, operations, blending, inventory | **N** | **N** | Proprietary | V: ">$80M" | S29 |
| Shell/C3; bp/Palantir; Cognite Atlas; ADNOC ENERGYai; Applied Computing; Archimetis; Beyond Limits | **N** (data, ML, LLM layers) | **N** | **N** | Proprietary | V or A | S22–S32 |
| EIA NEMS LFMM | **P**: regional refinery LP only | **N** | **N** | Source on GitHub; needs **licensed Xpress + GAMS (+AIMMS)** on Windows; licence "specific" [F] | Run each year for AEO | S40 |
| DWSIM | **P**: assay manager and flowsheets | **N** | **N** | GPL/LGPL | Favourable independent comparison (oil and gas) [S] | S41 |
| IDAES / Pyomo / MO-book | **P** | **N** | **N** | BSD-style | Academic | R6 §12 |
| Du et al. 2025 open planning benchmark (2503.22057) | **P**: delta-base planning, 3 cases incl. multi-period | **N** | **N** | Paper CC BY-NC-SA; no repo link seen [F] | Academic | S39 |
| Li et al. 2025 RL planning (2504.08642) | **P**: up to 79,200 variables | **N**: no released environment | **N** | No code [F] | Academic | S38 |
| SafeOR-Gym | **N** (blending environment [S]) | **P**: safe-RL CMDP, OR-level | **N** | No repo link seen [F] | Academic | S42 |
| PC-Gym; Tennessee Eastman; OperAItor (2026-11) | **N** (single process; OperAItor is a 113-variable DAE with 11 SIFs) | **P**: oracle-relative scoring; OperAItor scores LLM agents on economic loss across 20 fault scenarios | **N** | Open (repo [U]) | Academic | S44, S50 |
| BOPTEST | **N** (buildings) | **P/Y pattern**: frozen emulators, framework KPIs, scenario catalogue | **N** | Open | 8 cases plus 5 in development (2025) [S] | S48 |
| Grid2Op / L2RPN | **N** | **P**: multi-timescale operations, competitions | **N** | Open | >300 participants; "super-human" in simulation; no live deployment found | S49 |
| Mining-Gym | **N** | **P**: discrete-event simulation, Gymnasium, failure scenarios | **N** | "Open-source" (repo [U]) | Academic | S43 |
| EnterpriseArena / YC-Bench / CEO-Bench / Vending-Bench / AssetOpsBench | **N** (no physics) | **P**: long-horizon commercial and capital decisions | **N** | Mixed | EnterpriseArena: **15.4%** survive [F] | S45–S47 |
| SimRefinery (Chevron, 1992/93); IHRDC game; OTS (OmegaLand, DeltaV, STRATCO) | **P**: SimRefinery modelled Richmond for managers; OTS cover unit dynamics | **P(-)**: training, not sealed scoring | **N** | Private or commercial | V: OTS start-ups | S51, S52, S58 |
| FrankenSim matdb (internal sibling) | **N** today (E047, E049) | **N** | **Y-type**: `PropertyClaim` uncertainty with refusals (E045) | Internal | — | MOR_CASE |

**Reading the matrix.**
- No row has Y in more than one column.
- P1's Y needs several separately licensed products, and even then P2 and P3 are N.
- The only Y-type for P3 is inside FORL's own sibling suite (E022, E045). That is the inheritance FORL is designed
  to use, not external prior art.

---

## 4. Outcomes and base rates

### 4.1 RC-A: entrenched, consolidating, still integrating across clocks
- **Consolidation.**
  - Emerson completed its AspenTech acquisition on 2025-03-12 at $265/share, and AspenTech was delisted [S] (S04).
  - KBC is part of Yokogawa (S13).
  - Spiral became AVEVA Unified Supply Chain (S16).
  - Haverly has operated since 1962 [S] (S17).
- **Integration across clocks is still a product frontier six years on.**
  - Aspen Unified (PIMS + scheduling + GDOT) launched in 2020 [S] (S05).
  - CSO/MBO, fed by Unified PIMS, was announced on 2026-07-16: separately licensed, with no customer figures and no
    mention of AI or uncertainty [F] (S06).
  - AVA explains marginal values and constraints (V14.3, broadened in May 2026) [S] (S10). Experts quoted in trade
    press call its benefits "more incremental and less visible" than vendors suggest [S].
- **The gap between plan and actual is still framed as open.**
  - Aramco–Emerson (2026) describe the aim as "minimising gaps between planning and execution" (V) (S21).
  - PTQ Q2 2026: "manual recalibration … cannot keep pace … stale models erode credibility" [S].
  - Hydrocarbon Processing (2026): a ~10% deviation between plan and actual is "not unusual"; single source [S] (S56).
  - **[INF]:** this supports H-000's premise. It also shows incumbents attacking the same gap with hybrid models and
    LLM advisors.
- **Adoption figures are vendor-claimed.**
  - GDOT cases: Motiva +1% jet yield, 3 °F less flash giveaway and 0.5 ppm less sulfur giveaway; a UK refinery +10%
    middle distillates.
  - None is audited [S] (S07).
- **Uncertainty.** No PIMS Monte Carlo or stochastic feature was found. AspenTech places Monte Carlo in Fidelis
  (RAM/capex) [S] (S09).

### 4.2 RC-B: unit-level closed-loop AI is real but narrow
- **Imubit.**
  - Claims ">90 closed-loop applications" (2024-09) [F] and ">100 controllers; 7+ years in production" (2026) [F].
  - It runs "in closed loop on top of the existing APC", writes to the DCS when no APC exists, moves setpoints every
    1–10 minutes, and "operators can take over at any time". Models learn from "the site's own historical data" [F].
  - Claimed value: $0.25–0.50/bbl (V).
  - The only named refinery is Preem Lysekil FCC, with no number given.
  - "7 of the top 10 U.S. refiners trust Imubit" is a trust claim, not a deployment count [F].
  - No mention was found in any refiner 10-K [S] (S01, S02).
- **Yokogawa FKDPP.**
  - Scope: one distillation column at ENEOS Materials. The test ran 840 h from 2022-01-17, and the plant adopted the
    controller in 2023.
  - Claimed: −40% steam and CO₂ against manual control (V).
  - The release itself concedes that "there are many areas where highly-experienced operators have still had to
    intervene" [F] (S03).
  - No deployments after 2023 were found [S].
- **Cross-industry anchor (DeepMind/Google/Trane cooling).** About 9% and 13% energy savings at two sites. The stated
  hard problems were *evaluation*, *learning from offline data* and *constraint satisfaction* [F] (S54).
- **Refinery LLM pilot at Port Arthur (Honeywell Experion Operations Assistant, TotalEnergies coker, from May 2025).**
  - Advisory only. Steam-dip warnings came about 18 minutes earlier.
  - The drum-level model (75% accurate) was **dropped**. The alarm decision support is still in "extended evaluation".
  - The practitioner's verdict: "not plug-and-play and needs support" [F] (S19).
- **Base rate [INF].** Every documented AI control deployment in refining that I found is:
  - unit-scoped;
  - layered on APC/DCS within limits set by engineers, or advisory;
  - outcome-claimed by the vendor or operator.

  The numerator is about 100 or more applications. The denominator, units across ~124 U.S. sites (E061), cannot be
  computed from public data.

### 4.3 RC-C: announcements far outnumber verified outcomes
This is a bounded convenience sample of 17 programs, not a random one. Borouge is petrochemical.

| Status | Programs | n |
|---|---|---|
| Independently verified outcome | none found | **0** |
| Quantified claim (V) | Shell/C3 Pernis (≈$2M in two weeks; warnings 4–75 days ahead; >10,000 assets) [S]; BCG Latin America (>$80M) [F]; Aramco–Emerson (98.5%) [S]; SK Innovation Smart Plant 2.0 (≥10bn KRW/yr target, >40 projects) [S]; Port Arthur (18 min) [F]; Borouge ("up to 20%") [F]; Beyond Limits ("up to 10%", unnamed) [S] | 7 |
| Announcement or aspiration, no outcome found | KBC–Rompetrol twin (2020; the 2026 benefits are credited to APC and alarms) [F]; Honeywell–Dangote (future tense) [F]; Reliance "world's first end-to-end autonomous refinery" (said at the 2025 and 2026 AGMs) [S]; ADNOC ENERGYai (upstream focus) [S]; Archimetis (no customers named) [F]; Applied Computing ("up to 10%" energy) [S]; ExxonMobil 2021 Baytown/Baton Rouge pilots [S] | 7 |
| Platform or contract only | bp–Palantir AIP (5 years) [S]; C3–Baker Hughes JV (to 2028) [S]; Cognite Atlas (Idemitsu quote) [S] | 3 |

- **[INF]** Confidentiality is normal in industrial settings, so the lack of independent audits is **not evidence of
  failure**. It does mean that published outcomes cannot rank AI approaches, and that limits any FORL parity or
  hindcast claim built on them.
- SK Innovation (2026) states "AI recommends, humans decide" [S] (S28). This matches the sibling doctrine (E025).

### 4.4 RC-G: autonomy forecasts versus observed levels
- **2020 forecast.** A Yokogawa/Omdia survey (n≈500) found 64% expected fully autonomous operations by 2030 [S]
  (S34). The survey's definition is [U].
- **2025 observation.** At the NAMUR meeting in November 2025, "most companies placed themselves somewhere between
  levels 1 and 2". Level 5 "remains more of a vision". The barriers named were weak basic automation and high
  investment with savings "not always visible" [F] (S35).
- **The levels are not standard.**
  - WIB/NAMUR 0–5; NAMUR NE 161 (2016) with three levels; ARC (2020) [S].
  - Honeywell's six levels, where "autonomous" means acting "within a secure, bounded domain" [F] (S36).
  - Yokogawa IA2IA: a maturity model with no dated public roadmap found [S] (S37).
- **ExxonMobil OPA.**
  - The effort is more than 10 years old (as of Feb 2025) [F].
  - First commercial-scale deployment: the Baton Rouge **Resins Finishing Plant** (chemical, not a refinery), with
    >100 controllers and ~1,000 I/O [S].
  - Lifecycle cost claimed at least 20% lower (V). No rollout timeline is published [F] (S33).
- **Base rate [INF].** Forecasts have slipped by one or two levels or more in about five years. Even open-architecture
  *plumbing* took about a decade to reach one non-refinery commercial site.

### 4.5 RC-D, RC-E and RC-F: public models, gyms and training sims (Q-gym)
- **No public refinery gym exists.**
  - The refinery-RL papers do not release environments: planning (2504.08642) and crude scheduling with PPO or SAC
    (2022–26) [F/S].
  - The one open planning benchmark (2503.22057) has no repository link I could see and no scheduling, dynamics,
    uncertainty or agent interface [F].
- **Curation is slow.** BOPTEST went from its 2021 paper (JBPS 14(5):586–610) to 8 cases plus 5 in development by
  2025 [S] (S48).
- **Success in simulation is not deployment.** L2RPN 2020 drew more than 300 participants and one "super-human"
  agent. No live RTE control-room use was found [S] (S49).
- **Agents fail at long-horizon capital decisions.** EnterpriseArena tested 23 LLMs: 15.4% of trials survive 132
  months, and scale does not reliably help [F] (S45).
- **Human refinery simulators are old and private.**
  - SimRefinery (Maxis for Chevron, 1992/93, $75k, aimed at managers, never released) [S].
  - OTS are routine for unit start-ups [S].
  - IHRDC runs a team business game for an integrated refining and petrochemical complex [S] (S51, S52, S58).
- **Licensing traps.**
  - NEMS needs licensed Xpress, GAMS and AIMMS on Windows, under a "specific" licence [F] (S40). This qualifies E088's
    "open source".
  - DWSIM is GPL.
  - PC-Gym's software licence is [U].

---

## 5. Falsifier verdict

**"Already answered": NO.** No single system has P1, P2 and P3 together.

- **P1 alone: met substantially, and only commercially.** The closest is the **Emerson/AspenTech** portfolio:
  Unified PIMS + Unified Scheduling + GDOT + HYSYS PR + Fidelis + AVA. Next come KBC Petro-SIM 7.7 + Acuity, AVEVA
  Unified Supply Chain + PRO/II, and Haverly.
- **P2: no refinery instance.** The design precedents are BOPTEST (frozen emulators and framework KPIs), OperAItor
  (LLM agents scored on economic loss in a dynamic plant with SIFs), EnterpriseArena (capital and financing over a
  long horizon), Grid2Op (multi-timescale operations) and SafeOR-Gym (constrained blending).
- **P3: not met by any external system.**
- **The nearest integrated attempt is Honeywell Forge Plant Cognition (2026-10-27).**
  - It combines agents with a whole-plant twin "for simulation-based training and planning".
  - It is announced, proprietary and at an early stage, with no public scoring contract or uncertainty typing.
  - It targets the client's own operations, not a shared benchmark.
  - The next nearest is BCG's bespoke agentic optimizer.
- **Residual risk [U].** A major may hold an internal multi-clock simulator with agent evaluation. A LinkedIn-only
  claim about a "Superbrain" at a bp Texas refinery was seen and is unverified [S] (S24). An undisclosed system cannot
  be adopted, benchmarked or used as a trust anchor.
- **Reversal condition.** A public or licensable system documents all of: a sealed scoring contract spanning
  operations, commercial and capital decisions; a multi-unit, assay-driven refinery model; and uncertainty on its
  outputs. The likeliest sources are a Forge or AVA "agent simulation environment", or an academic merger of a
  2503.22057-style planning benchmark with OperAItor-style scoring.

**A sharper reading.** The components are mature and owned by incumbents, and the agent layer is arriving from both
directions in 2026. Nobody is visibly building the **evaluation and evidence layer**: sealed truth, typed uncertainty,
frozen versioned scenarios and cross-clock scoring.
- **[INF]** This favours positioning FORL as a neutral evaluation and evidence substrate that can coexist with and
  parity-test incumbents (U10).
- It disfavours positioning FORL as a replacement planning or simulation suite, or as "an LLM that explains the LP",
  which AVA already does.

---

## 6. Lessons and anti-patterns (each tied to a cited case)

| # | Lesson or anti-pattern | Case | Implication for FORL (design input) |
|---|---|---|---|
| L1 | **An announcement is not a deployment.** | KBC–Rompetrol site-wide twin announced in 2020 (S14); the 2026 Petromidia results credit **APC and alarm management**, and no twin outcome was found (S15) [F]. Honeywell's Dangote launch is in the future tense (S18). Reliance has said "autonomous refinery" at two AGMs (S27). | An announcement is an *Assertion* in the evidence classes (E023). Public intelligence must separate announcements from commissioned or performing events (cf. E063). |
| L2 | **Fit is not decision quality.** | Dake, Bindlish & Rawlings (2608.23885): models that fit the plant well show "phantom optima", and "the training optimizer alone can be yet another source of error" [F] (S53). Aramco's "98.5% accuracy" is a fit metric (S21). | Gate surrogates and calibrated-down models (E082) on decision-oriented known-optimum tests (E086 oracles; seeded LP-optimal versus naive plans), not on R² or MAPE. |
| L3 | **Direct RL on plant-wide planning fails; decomposition with solvers works.** | 2504.08642: direct RL "could result in infeasible solutions" and is "trapped in local optima" (mean reward 4,438 vs 24,016 for the MP baseline). The decomposition is 6.8% below the real-time MP in Case 1 but solves more than 95% faster [F] (S38). | Agents act *through* optimizers by setting prices, targets and constraints. The AI does not replace the LP (E079, E084). |
| L4 | **Deployed AI sits inside layered authority.** | Imubit: on top of APC, limits set by engineers, operator takeover (S01). Port Arthur is advisory (S19). FKDPP still needed intervention (S03). Forge offers manual, semi- and fully autonomous modes with override [S]. | Autonomy is granted in the gym. The real effect plane stays layered, with SIS independent (E025, E080). Score recommendations under that layering. |
| L5 | **Model decay and maintenance are the persistent cost.** | PTQ 2026 (S56). "Ineffective LP model maintenance" [S]. Darby et al. 2011 on RTO steady-state waits and detection tuning [S] (S55). KBC sells Acuity to "keep models current" (S13). | Treat planner/plant mismatch as seeded first-class state (E082, E091). Make re-fitting delta-bases and updating assays scored decisions. |
| L6 | **Frozen emulators + framework KPIs work, but curation is slow.** | BOPTEST: 2021 → 8 cases plus 5 in development by 2025 (S48). R6 §6.3. | Build a few deep, versioned scenarios first. Budget curation as its own work package. |
| L7 | **Success in simulation is not adoption.** | L2RPN: a "super-human" agent in simulation and no live use found (S49). | Label leaderboards `lane=synthetic` (E031). Never market gym rank as plant performance. |
| L8 | **Long-horizon commercial and capital decisions are where agents fail.** | EnterpriseArena: 15.4% survival (S45); Vending-Bench meltdowns (R6 §6.3). | The capital leg of P2 is a real gap and a differentiator. Ship strong LP and heuristic baselines first (E090), and expect them to lead early. |
| L9 | **Claimed value is about $0.25–0.50/bbl, so the gym must resolve effects of that size.** | Imubit (S01, S02); Honeywell >$0.29 (S18); BCG $0.1–0.5/bbl ops and $0.5–1.2/bbl EBIT by 2030 (S29). [DER] $0.30/bbl × 200 kb/d × 365 d ≈ **$21.9M/yr**. | This feeds Q-001's "malformed" test. Seed-to-seed scoring noise must sit well below about $0.1–0.3/bbl, with a stated power analysis (U09). |
| L10 | **Incumbents are consolidating and converging on the cross-clock gap.** | Emerson–AspenTech (S04); Unified (2020) → CSO/MBO (2026) (S05, S06); AVA (S10); Aramco hybrid models (S21). | H-000 has support, but the coordination layer is contested. Non-goal: competing as a planning, scheduling or simulation product. Wedge: what incumbents structurally lack, namely open, sealed, evidence-typed evaluation. |
| L11 | **"Open" often is not.** | NEMS needs licensed solvers (S40); DWSIM is GPL (S41); 2503.22057 has no repo seen (S39); PC-Gym licence [U] (S50). | Audit the licence of every oracle and dataset before pinning it (E089, U12). Correct E088. |
| L12 | **Autonomy timelines slip, and level definitions differ.** | 64% by 2030 (2020 survey) versus L1–2 observed (2025) (S34, S35). OPA took about 10 years to reach one commercial chemical site (S33). | Schedule no real-world autonomy milestones. Define FORL autonomy levels inside the gym and map them to WIB/NAMUR without claiming equivalence (U02). |
| L13 | **A refinery management sim is old; scoring and evidence are what is new.** | SimRefinery 1992/93 (S51); OTS (S52); IHRDC game (S58). | Claim novelty only for sealed, typed-evidence, cross-clock scoring for agents. A human-training market is possible [INF]. |
| L14 | **Do not import an ill-fitting base rate.** | The "95% of AI pilots fail" figure is contested (S57). | Use RC-B, RC-C and RC-G evidence for Q-real and RC-E evidence for Q-gym. |

---

## 7. CANDIDATE CLAIMS

**P04-c01 — Observation (absence after a bounded search).**
- **Statement:** As of 2026-11-27, no public or licensable system provides P1 ∧ P2 ∧ P3, so Q-001's "already answered"
  falsifier is not triggered.
- **Scope:** Open, academic and commercial systems with public descriptions; P1/P2/P3 as defined in the question of
  record.
- **Evidence:** §3; S01–S58; R6 §6.3 and §12.
- **Inference:** Each property appears somewhere, but no row has more than one.
- **Assumptions:** Public descriptions do not grossly understate capability. Proprietary internal systems cannot count
  as "answered" because they cannot be adopted.
- **Alternative or defeater check:**
  - The likeliest defeater is an internal system at a major (bp "Superbrain", a single unverified LinkedIn claim [S]).
  - Next is Forge Plant Cognition, which has no scoring contract or uncertainty typing [F].
- **Reversal:** A documented sealed scoring contract across operations, commercial and capital decisions on a
  multi-unit assay-driven model with typed output uncertainty.
- **Materiality:** High; it gates Q-001.
- **Uncertainty:** Moderate; search coverage limits and no access to proprietary docs.

**P04-c02 — Observation.**
- **Statement:** P1 is substantially covered only by licensed commercial portfolios, with Emerson/AspenTech the most
  complete. No open system covers it.
- **Scope:** 2020–2026 products.
- **Evidence:** S05–S13, S16, S17, S39–S41.
- **Inference:** Coverage is a union of separately licensed products, and their integration was still shipping in
  2026 (S06).
- **Assumptions:** Vendor feature claims are accurate. Offsites depth [U].
- **Alternative or defeater check:** NEMS, DWSIM, IDAES and 2503.22057 each cover only a slice.
- **Reversal:** An open system demonstrates unit physics + planning + scheduling on public assays.
- **Materiality:** High for non-goals: do not chase PIMS or HYSYS parity as the wedge.
- **Uncertainty:** Moderate.

**P04-c03 — Observation.**
- **Statement:** No refinery-scale agent environment with sealed scoring is public. The nearest precedents are
  single-process (OperAItor, PC-Gym, TE), other domains (BOPTEST, Grid2Op, Mining-Gym), OR-level (SafeOR-Gym) or
  physics-free (EnterpriseArena, YC-Bench, CEO-Bench, Vending-Bench).
- **Scope:** 2020–2026.
- **Evidence:** S38, S39, S42–S50; E058.
- **Inference:** The refinery-RL papers release no environments.
- **Assumptions:** arXiv and GitHub searches would surface one if it existed.
- **Alternative or defeater check:** SafeOR-Gym's blending environment [S] is a blending OR problem, not a refinery.
- **Reversal:** A public refinery environment with held-out scenarios and a scoring contract.
- **Materiality:** High.
- **Uncertainty:** Moderate; code may lag the papers.

**P04-c04 — Observation.**
- **Statement:** Incumbent and AI-vendor outputs are publicly described with point estimates or "accuracy" figures.
  No typed uncertainty or provenance on planning, scheduling or optimization outputs was found. Monte Carlo appears
  only in Fidelis (RAM/capex).
- **Scope:** 2020–2026 public descriptions.
- **Evidence:** S01, S02, S09, S13 [F: UQ not mentioned], S18, S21.
- **Inference:** P3 is a structural gap and a differentiator.
- **Assumptions:** Uncertainty features would be marketed if they existed.
- **Alternative or defeater check:** LP ranging exists in standard tools [U], but it is not an evidence class plus
  calibration (E022, E023).
- **Reversal:** A vendor documents calibrated intervals and provenance on planning outputs.
- **Materiality:** Medium–high.
- **Uncertainty:** Moderate.

**P04-c05 — Observation (base rate).**
- **Statement:** Of 17 sampled refinery AI or twin programs (2019–2026), 0 have independent verification, 7 have
  vendor or operator quantified claims, 7 are announcements or aspirations without outcomes, and 3 are platform or
  contract only.
- **Scope:** A bounded convenience sample.
- **Evidence:** §4.3; S14–S32.
- **Inference:** Published outcomes cannot rank AI approaches in refining.
- **Assumptions:** The classification is as read from the sources.
- **Alternative or defeater check:** Confidentiality explains the lack of audits, so I infer no failure.
- **Reversal:** Audited or peer-reviewed operator outcome studies appear.
- **Materiality:** Medium; constrains hindcast and parity claims.
- **Uncertainty:** High sampling uncertainty.

**P04-c06 — Observation.**
- **Statement:** All documented AI control deployments in refining are unit-scoped and layered on APC/DCS (with limits
  set by engineers and operator takeover) or advisory. No refinery-wide RL or agent control was found.
- **Scope:** 2019–2026.
- **Evidence:** S01–S03, S19; S54 for the cross-industry case.
- **Inference:** Real deployments layer their authority (E025, E080).
- **Assumptions:** A site-wide deployment would be publicised.
- **Alternative or defeater check:** Reliance and Forge "autonomy" are announcements. The Borouge PoC is petrochemical
  and gives no unit detail [F].
- **Reversal:** A documented multi-unit closed-loop deployment with an authority description.
- **Materiality:** High for PQ-4.
- **Uncertainty:** Moderate.

**P04-c07 — Forecast.**
- **Statement:** Whole-site fully autonomous operation (WIB/NAMUR L5 or equivalent) of any U.S. or Canadian refinery
  will not be credibly documented by 2030-12-31. Probability that it will be: ≤10% (judgment).
- **Scope:** Site operations excluding SIS.
- **Evidence:** S34 versus S35; S33; S03; S19.
- **Inference:** Extrapolated reference-class pace.
- **Assumptions:** Level definitions comparable to WIB/NAMUR; no regulatory step-change.
- **Alternative or defeater check:** Reliance's aspiration (outside the US/Canada) [S].
- **Resolution:** On 2030-12-31, check for operator or regulator-recognised L5 operation.
- **Materiality:** Medium; FORL should define autonomy inside the gym (U02).
- **Uncertainty:** Judgmental, small n.

**P04-c08 — Forecast and positioning.**
- **Statement:** By about 2029, the major incumbents will ship LLM or agent advisors over their planning, scheduling
  and APC stacks, so "an LLM that explains the plan" will be commoditised. Probability ≥70% (judgment).
- **Scope:** Emerson/AspenTech, Honeywell, AVEVA, Yokogawa/KBC.
- **Evidence:** S10 (AVA already ships for DMC3, GDOT and Unified PIMS), S18, S19, S06.
- **Inference:** Trend extrapolation.
- **Assumptions:** No safety incident freezes adoption.
- **Alternative or defeater check:** Scepticism about "incremental" benefit slows uptake, not shipping [S].
- **Resolution:** 2028–29 release notes.
- **Materiality:** High for the wedge and non-goals.
- **Uncertainty:** Moderate.

**P04-c09 — Design (method).**
- **Statement:** Learned, hybrid or calibrated-down surrogates should enter scored paths only after they recover known
  optima on decision-oriented benchmarks (E086, seeded LP-optimal versus naive). Fit metrics alone are insufficient.
- **Scope:** All agent-visible or planner surrogates.
- **Evidence:** S53 [F]; S21.
- **Inference:** Direct transfer of the phantom-optima mechanism.
- **Assumptions:** FORL uses calibrate-down (E082).
- **Alternative or defeater check:** Exact LP or first-principles truth models are less exposed. The rule targets
  surrogates.
- **Reversal:** FORL experiments show that fit-gated surrogates rank policies the same way the truth model does.
- **Materiality:** High (loss items 1 and 2).
- **Uncertainty:** Low–moderate; one paper, but the mechanism is general.

**P04-c10 — Design.**
- **Statement:** Agent action spaces for planning and scheduling should act through optimizers (prices, targets,
  constraint edits, scenario requests), not raw flow-level RL over plant-wide models.
- **Scope:** Monthly and daily clocks.
- **Evidence:** S38 [F]; E079; E084.
- **Inference:** Generalised from three industrial case studies in one paper.
- **Assumptions:** Non-convex pooling and recursion (R6 §5.2–§5.3).
- **Alternative or defeater check:** End-to-end RL may work on small sub-problems (crude-scheduling PPO/SAC [S]).
- **Reversal:** An end-to-end agent matches the MP baseline on a held-out multi-period benchmark.
- **Materiality:** Medium–high (PQ-2, PQ-7).
- **Uncertainty:** Moderate.

**P04-c11 — Observation (correction).**
- **Statement:** E088's "EIA NEMS (incl. LFMM) is open source" needs qualifying. The source is on GitHub under
  licences the README calls "specific", and LFMM needs licensed FICO Xpress plus GAMS on 64-bit Windows.
- **Scope:** The AEO2026 snapshot.
- **Evidence:** S40 [F]; R6 §12 (which notes Xpress).
- **Inference:** None needed.
- **Assumptions:** The README is current.
- **Alternative or defeater check:** The code may be public domain [U]; the solvers stay licensed either way.
- **Reversal:** The LICENSE file shows public domain and an open-solver path exists.
- **Materiality:** Low–medium (E089, U12).
- **Uncertainty:** Low.

**P04-c12 — Observation and derivation.**
- **Statement:** Claimed site-level AI value clusters at $0.25–0.50/bbl (Imubit; Honeywell >$0.29 preliminary). BCG
  projects $0.5–1.2/bbl EBIT by 2030. At 200 kb/d, $0.30/bbl ≈ $21.9M/yr. A gym that cannot resolve differences of
  about $0.1–0.3/bbl cannot rank agents on the improvements vendors claim.
- **Scope:** Site margin effects.
- **Evidence:** S01, S02, S18, S29; [DER].
- **Inference:** Sets a resolution target for the "malformed" power test.
- **Assumptions:** The vendor magnitudes are the right order [unverified].
- **Alternative or defeater check:** Smaller true effects would make the requirement stricter.
- **Reversal:** Independent measurement shows effects about 10× larger.
- **Materiality:** High (U09).
- **Uncertainty:** The magnitudes are vendor-claimed.

**P04-c13 — Observation and forecast.**
- **Statement:** Curating frozen-emulator benchmarks is slow (BOPTEST: 8 cases plus 5 in development about four years
  after 2021). A plan that promises a broad scenario catalogue at an early milestone will likely slip, so a few deep,
  versioned scenarios is the base-rate-consistent plan.
- **Scope:** Scenario sizing.
- **Evidence:** S48 [S]; L6.
- **Inference:** Transfer of curation effort across domains.
- **Assumptions:** Comparable effort per scenario.
- **Alternative or defeater check:** Agentic generation may speed authoring. FrankenMining shows the binding risk is
  integrity, not speed (E031).
- **Resolution:** Count frozen scenarios at M2.
- **Materiality:** Medium (sequencing).
- **Uncertainty:** Moderate.

**P04-c14 — Observation.**
- **Statement:** Long-horizon commercial and capital decision-making is where current LLM agents fail most
  (EnterpriseArena: 15.4% survival over 132 months; scale does not reliably help). P2's capital and commercial leg is
  therefore a measurement gap that neither refinery tools nor process gyms address.
- **Scope:** LLM agents, 2026.
- **Evidence:** S45 [F]; S46 [S]; R6 §6.3.
- **Inference:** Cross-domain transfer.
- **Assumptions:** The failure modes (observation, timing, sizing) generalise.
- **Alternative or defeater check:** Domain-tooled agents that call an LP may do better. That is what the gym should
  measure.
- **Reversal:** Agents reach high survival and near-oracle returns on refinery capital scenarios.
- **Materiality:** Medium–high.
- **Uncertainty:** Moderate; these are preprints.

**P04-c15 — Observation (anti-pattern).**
- **Statement:** Site-wide digital-twin announcements in this class can lack published outcomes years later. The
  KBC–Rompetrol twin (2020) has none; the operator's 2026 release credits APC and alarm management instead. FORL's
  evidence classes and public-intelligence lane must not treat announcements as performance.
- **Scope:** Refinery twin programs.
- **Evidence:** S14 [S], S15 [F], S18 [F].
- **Inference:** Absence after a bounded search.
- **Assumptions:** The operator would credit the twin if it had delivered.
- **Alternative or defeater check:** The twin may underpin the APC targets without being named [U].
- **Reversal:** A Rompetrol or KBC benefit quantification.
- **Materiality:** Medium.
- **Uncertainty:** Moderate.

---

## 8. Suggested consumption by the plan
- **Q-001 check:** the "already answered" branch is not triggered (c01). Keep §5's closest-systems list as the watch
  list for the reversal condition.
- **Candidate non-goals:**
  - Do not compete as a planning, scheduling or simulation product against PIMS, Petro-SIM or Unified Supply Chain
    (c02, c08, L10).
  - Set no real-world autonomy milestones (c07, L12).
  - Do not make "LLM explains the plan" the wedge (c08).
- **Positioning:** a neutral, sealed, evidence-typed evaluation substrate that can parity-test incumbents where data
  allow (U10). Its differentiators are P2 and P3 (c03, c04, c14).
- **Design inputs:** c09 (decision-oriented surrogate gating), c10 (solver-mediated actions), c12 (resolution target),
  c13 (few deep scenarios), L4 (layered authority), L5 (model maintenance as a scored decision).

## 9. NULL OR BLOCKED RESULT
Not null. These sub-areas remain thin:
- independent outcome evidence for any refinery AI program (none found);
- FKDPP after 2023;
- Honeywell Profit Suite / RPMS status;
- how OTS score trainees;
- the PC-Gym software licence;
- the exact WIB/NAMUR level definitions;
- the RIL 2026 AGM transcript (not read).

---

## 10. Source register (all accessed 2026-11-27)

| ID | Source | Tag |
|---|---|---|
| S01 | Imubit customers — https://imubit.com/customers | F |
| S02 | Imubit launch, Hydrocarbon Processing (2024-09-20) — https://www.hydrocarbonprocessing.com/news/2024/09/imubit-launches-closed-loop-ai-optimization-solution-powered-by-reinforcement-learning/ | F |
| S03 | Yokogawa FKDPP/ENEOS (2023-03-30) — https://www.yokogawa.com/news/press-releases/2023/2023-03-30/ | F |
| S04 | Emerson completes AspenTech acquisition (2025-03-12) — https://www.emerson.com/en/corporate/news/2025/emerson-completes-acquisition-of-remaining-outstanding-shares-of-aspentech | S |
| S05 | Aspen Unified — https://www.aspentech.com/en/products/msc/aspen-unified-for-refinery-planning-and-scheduling ; ARC — https://www.arcweb.com/industry-best-practices/aspentechs-unified-solution-helps-users-move-toward-self-optimizing-plant | S |
| S06 | Emerson CSO/MBO (2026-07-16) — https://www.emerson.com/en/corporate/news/2026/emerson-automates-refinery-scheduling-to-improve-margins | F |
| S07 | GDOT brochure — https://www.aspentech.com/en/resources/brochure/aspen-gdot ; GDOT blog — https://www.aspentech.com/en/blog/blog/Connecting_the_Value_Chain_GDOT_Addresses_Critical_Need_for_Refineries | S |
| S08 | HYSYS refinery reactors — https://www.aspentech.com/en/products/pages/refinery-reactors | S |
| S09 | Aspen Fidelis — https://www.aspentech.com/en/resources/blog/increase-profit-reduce-risk-by-knowing-all-the-answers | S |
| S10 | AVA for Unified PIMS — https://www.aspentech.com/en/products/msc/industrial-ai-for-planning-aspen-virtual-advisor-ava-for-unified-pims-aup ; Chemical Processing — https://www.chemicalprocessing.com/automation/control-systems/article/55388648/ai-comes-to-advanced-process-control | S |
| S11 | Aspen Mtell case — https://solutions.aspentech.com/en/resources/case-studies/refinery-gets-asset-failure-predictions-with-nearly-a-month-of-lead-time | S |
| S12 | PIMS-AO supermajor — https://www.casestudies.com/company/aspen-technology/case-study/global-supermajor-deploys-aspen-pims-ao-globally | S |
| S13 | Petro-SIM 7.7 (2026-10-09) — https://www.hydrocarbonengineering.com/product-news/09102026/kbc-a-yokogawa-company-announces-launch-of-petro-sim-77/ | F |
| S14 | Rompetrol–KBC twin (2020) — https://www.hydrocarbonprocessing.com/news/2020/05/rompetrol-to-achieve-digital-transformation-with-kbc-digital-twin | S |
| S15 | OGJ, Petromidia (2026-07-14) — https://www.ogj.com/refining-processing/news/55390844/digitalization-paying-off-for-rompetrols-petromidia-refinery | F |
| S16 | AVEVA Unified Supply Chain — https://www.aveva.com/en/products/unified-supply-chain/ ; Assay — https://www.aveva.com/en/products/crude-assay-management/ | S |
| S17 | Haverly — https://oilreviewmiddleeast.com/technical-focus/refinery-planning-and-optimisation-haverly-systems | S |
| S18 | Honeywell Forge Plant Cognition (2026-10-27) — https://www.engineering.com/honeywell-launches-ai-platform-for-refinery-operations/ | F |
| S19 | Port Arthur coker pilot (2026-06-11) — https://www.controlglobal.com/show-coverage/honeywell-users-group/article/55383668/honeywell-ai-pilot-aids-coker-unit-operations-at-totalenergies-refinery | F |
| S20 | Borouge PoC (2026-01-07) — https://tradearabia.com/News/332046/Borouge-advances-industry-first-AI-autonomous-operations-at-Ruwais | F |
| S21 | Emerson–Aramco (2026-04) — https://www.emerson.com/en/corporate/news/2026/emerson-aramco-deploy-ai-solution-higher-refinery-yield-volume | S |
| S22 | C3 AI Pernis — https://c3.ai/ai-sensors-keep-fuel-flowing-at-europes-largest-refinery/ ; JPT — https://jpt.spe.org/shell-scales-predictive-maintenance-to-10-000-pieces | S |
| S23 | C3–Baker Hughes renewal (2025-05-28) — https://www.businesswire.com/news/home/20250528701047/en/C3-AI-and-Baker-Hughes-Renew-and-Expand-Joint-Venture-Agreement | S |
| S24 | Palantir–bp (2024-09-09) — https://www.businesswire.com/news/home/20240909534283/en/Palantir-and-bp-Agree-to-5-Year-Strategic-Relationship-With-New-AI-Capabilities | S |
| S25 | Cognite Atlas AI (2025-09) — https://www.businesswire.com/news/home/20250909488860/en | S |
| S26 | ADNOC/AIQ ENERGYai (2025-01) — https://worldoil.com/news/2025/1/16/adnoc-and-aiq-successfully-complete-trial-phase-of-agentic-ai-solution | S |
| S27 | Reliance AGM 2026 — https://www.businesstoday.in/latest/corporate/story/reliance-agm-2026-ril-maintained-refinery-throughput-amid-west-asia-conflict-says-anant-ambani-538101-2026-06-19 (transcript not read: https://www.ril.com/sites/default/files/2026-07/49thAGM_Transcript.pdf) | S |
| S28 | SK Innovation — https://www.asiae.co.kr/en/article/2024052611030416716 ; https://view.asiae.co.kr/en/article/2026091510545604231 | S |
| S29 | BCG, AI-First Refiner (2026-04-24) — https://www.bcg.com/publications/2026/the-ai-first-refiner-faster-decisions-better-margins | F |
| S30 | Applied Computing — https://thenextweb.com/news/applied-computing-20m-series-a-orbital-oil-gas | S |
| S31 | Semafor, Archimetis (2026-02-11) — https://www.semafor.com/article/02/11/2026/ex-google-exec-launches-ai-firm-for-oil-refineries | F |
| S32 | ARC, Beyond Limits — https://www.arcweb.com/industry-best-practices/refinery-advisor-solution-optimizes-commercial-plan-using-cognitive-hybrid | S |
| S33 | ExxonMobil OPA — https://corporate.exxonmobil.com/news/corporate-news/pioneering-a-new-automation-technology (F); Control Engineering — https://www.controleng.com/articles/new-insights-100-controller-exxonmobil-open-process-automation (S) | F/S |
| S34 | Yokogawa 2020 survey — https://www.yokogawa.com/uk/news/press-releases/2020/2020-09-16/ | S |
| S35 | Powtech, NAMUR (2026-02-09) — https://www.powtech-technopharm.com/en/industry-insights/2026/article/autonomous-plants-in-the-fast-lane | F |
| S36 | Control Design, six levels — https://www.controldesign.com/articles/2021/the-6-levels-of-industrial-autonomy | F |
| S37 | Yokogawa IA2IA — https://www.yokogawa.com/solutions/featured-topics/ia2ia | S |
| S38 | arXiv 2504.08642 — https://arxiv.org/html/2504.08642v1 | F |
| S39 | arXiv 2503.22057 — https://arxiv.org/abs/2503.22057 | F |
| S40 | EIAgov/NEMS — https://github.com/EIAgov/NEMS | F |
| S41 | DWSIM — https://en.wikipedia.org/wiki/DWSIM | S |
| S42 | SafeOR-Gym, arXiv 2506.02255 — https://arxiv.org/abs/2506.02255 | F (BlendingEnv detail S) |
| S43 | Mining-Gym, arXiv 2503.19195 — https://arxiv.org/abs/2503.19195 | F |
| S44 | OperAItor, arXiv 2611.05179 — https://arxiv.org/abs/2611.05179 | F |
| S45 | EnterpriseArena, arXiv 2603.23638 — https://arxiv.org/abs/2603.23638 | F |
| S46 | YC-Bench — https://arxiv.org/html/2604.01212v1 ; CEO-Bench — https://arxiv.org/html/2606.18543 | S |
| S47 | AssetOpsBench, arXiv 2506.03828 — https://arxiv.org/abs/2506.03828 | S |
| S48 | BOPTEST — https://eta-publications.lbl.gov/publications/building-optimization-testing ; catalogue — https://www.osti.gov/biblio/3009414 | S |
| S49 | L2RPN retrospective, arXiv 2103.03104 — https://arxiv.org/abs/2103.03104 | S |
| S50 | PC-Gym — https://github.com/MaximilianB2/pc-gym | S |
| S51 | SimRefinery — https://en.wikipedia.org/wiki/SimRefinery | S |
| S52 | Yokogawa OTS (PTTAR) — https://www.yokogawa.com/library/resources/references/flawless-refinery-start-up-assured-by-operator-training-simulator/ | S |
| S53 | Dake, Bindlish, Rawlings, arXiv 2608.23885 — https://arxiv.org/abs/2608.23885 | F |
| S54 | Luo et al., arXiv 2211.07357 — https://arxiv.org/abs/2211.07357 | F |
| S55 | Darby et al., *J. Process Control* 21:874–884 (2011), via secondary citations | S |
| S56 | PTQ Q2 2026 — https://ptqmagazines.digitalrefining.com/PTQ-Q2-2026/57 ; Hydrocarbon Processing — https://hydrocarbonprocessing.com/news/2026/06/digital-exclusive-margin-left-on-the-table-the-hidden-cost-of-supply-chain-capability-gaps-in-hydrocarbon-processing-part-1/ | S |
| S57 | CIO Dive — https://www.ciodive.com/news/why-enterprise-ai-pilots-fail/808751/ | S |
| S58 | IHRDC — https://ihrdc.com/?p=9478 | S |
| — | Internal: MOR_CASE E002, E022–E025, E031, E045, E047, E049, E058, E061, E063, E070, E076, E079–E092, E114, U02, U09, U10, U12; R6 §5.1, §6.3, §11, §12 | ART |
