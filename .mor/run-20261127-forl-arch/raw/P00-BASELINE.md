RESULT_STATUS: MATERIAL_INCREMENT

# P00-BASELINE · run 20261127-forl-arch · minimum load-bearing claims and pivotal unknowns

Operator role: baseline mapper (neither critic nor advocate). Read-only. Examined: MOR_CASE.md (all); R1 §0, §2.9;
R2 §3, §6.4, §7; R3 §0, §4.7; R4 §0, §2.7–§3; R5 CSV (parsed) and md:28; R6 §0, §6.3, §7.5, §12.2, §13a, §13c; DR
lines 13–42, 182, 335, 554, 600, 606; DRP §23; primary sources in franken_mining, franken_accounting, frankensim,
asupersync, frankenscipy, fastmcp_rust, franken_robotics, franken_chemistry (paths below). Not read:
planning/brenner/analyses/, .mor/run-*/raw/ (other agents), any file >1 MiB whole. Times are 2026-11-27 −0500.

## VERIFICATION LEDGER (MOR_CASE facts against primary sources)

| E-ID | MOR_CASE assertion | Primary source checked | Verdict |
|---|---|---|---|
| E032 | Mining Cargo.lock has no asupersync or franken-suite package | `franken_mining/Cargo.lock:99-101` (asupersync 0.6.2, git rev a5d23e8d); `:1104-1133` (franken-decision, -evidence, -kernel; fsqlite 0.5.1 from crates.io); `Cargo.toml:75-76` (`asupersync_pin = "=0.6.2"`), `:83-86` (patch.crates-io); `crates/fmine-projection/Cargo.toml` (fsqlite =0.5.1, native only); commit `021a58e6` 19:21 ("One asupersync package now covers the whole graph") | **WRONG at mining HEAD `2b54e117`**: stale. It was true at R2's snapshot. R4 §0 item 3 and §2.7 ("=0.5.0", "linked nowhere") are equally stale. |
| E029 | 41 fmine crates; wedge's `fmine-recon` absent | `ls crates` shows 43 `fmine-*` crates plus xtask; `crates/fmine-recon` (about 4.4k .rs lines) was added in 021a58e6; `-mcp`, `-tui` and `-fa-bridge` are still absent | **PARTLY STALE** |
| E036 | FA rates itself RED (README:15, 2026-11-23) | `franken_accounting/README.md:15` "Verified at 46e48c36102d (2026-11-23): RED" | CONFIRMED |
| E038 | Cold post is O(book) | `br show fa-rcw1`: P1 IN_PROGRESS, "a post costs O(book), building a book O(N²)" | CONFIRMED (timings not re-run) |
| E039 | Timed effects mint only on a corroborated real tick | `fa-journal/src/schedule.rs:1-40` "Both moments take time only from a corroborated committed tick" | CONFIRMED |
| E040 | 13 units, no barrel; table sealed at creation | `registries/units.toml`: 13 `[[unit]]` (USD EUR GBP JPY CHF CAD AUD KWD BTC ETH SHARE HOUR EACH); `fa-money/src/unit.rs:23-33` `UnitKind` has `Commodity` and `Custom` | CONFIRMED. Nuance: the commodity kind exists in the type. The gap is registry rows at genesis. |
| E044 | 27 capabilities, none above L2 | `frankensim/capability-maturity.json` parsed: 27 (10 L1, 17 L2); no matdb, thermochem, gas or vessel id | CONFIRMED |
| E045 | `MaterialStateId{chemistry,phase,process,revision}` | `fs-matdb/src/cards.rs:427-437` (`revision: u32`) | CONFIRMED |
| E046 | No namespaces; `DuplicatePack` | `fs-matdb-store/src/lib.rs:245` ("unique pack-id namespace"), `:513`, `:604` | CONFIRMED |
| E048/R1:536 | PH flash lives in fs-material | `fs-material/src/thermochemical_gas/nonideal/flash/enthalpy.rs` exists | CONFIRMED (file present) |
| E050 | SpeciesId forbids `:` and `/` | `fs-qty/src/chemistry.rs:197-230` `validate_general_id` | CONFIRMED and **stricter**: only ASCII alphanumerics plus `_ + - . ( ) [ ]`, first byte alphanumeric, ≤128 bytes |
| E052 | v0.7.0 tagged 2026-11-21; HEAD 197 commits later | `git tag` v0.7.0 2026-11-21 09:09; `git log v0.7.0..HEAD` = 197; `Cargo.toml:2-12` | CONFIRMED (11 member entries, including "." and drop_unwrap_finder) |
| E055 | fastmcp on 0.6.2, FA on 0.5.0, robotics on 0.7.0 | `fastmcp_rust/Cargo.toml:18,43-44`; `franken_accounting/Cargo.toml:64`; `franken_robotics/Cargo.lock:99-100` | CONFIRMED (mining now joins 0.6.2) |
| E056 | milp "capped 2,048 nodes"; no presolve | `fsci-opt/src/lib.rs:1798` `options.max_nodes.unwrap_or(2_048)`, `:1436`; `linprog.rs:39` | **IMPRECISE**: 2,048 is a caller-configurable default, not a cap (R4 itself says "default") |
| E025 | Four hard-false flags; INV-011 | mining plan `:89`, `:611`, `:6997` | CONFIRMED |
| E027 | GB-38 wedge "wins at every probability" | mining plan `:7569-7585` | CONFIRMED, but omits that the table is "elicited values from B5; λ = 1" (`:7575`), which is not data |
| E028/E058 | Sealed truth + ScoringHarness; no gym anywhere | `fmine-gen/src/harness.rs:78`, `seal.rs:88`; `franken_robotics/crates/frob-fsim/src/referee/mod.rs:1-7` (a dynamics "airlock", not an env); chemistry plan `:2410` ("no gym code exists to reuse") | CONFIRMED within the scope searched |
| E053 | Chemistry planning concurrently (PLAN_SPINE) | `franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (8,799 lines, mtime 20:35); FD-16 asupersync 0.7.0 `:5133`; UA-19 `:7474` | CONFIRMED but **superseded in form**: a full chemistry plan now exists |
| E061, E080 | EIA 18,160,493 b/cd, 124 rows, 57.9/74.0%; safety independence | DR `:23`, `:25`, `:531`; DR `:600` | CONFIRMED against DR (not re-verified externally) |
| E100 | "242 rows verified 2026-11-27" | R5 CSV `verified_on`: 214 dated 2026-11-27, 28 `unverified` | **WRONG** (214, not 242) |
| E104 | 214 confirmed "(39 only from search snippets)"; "28 rest on memory" | CSV cross-tab: confirmed = 112 fetched-page + 78 api-call + 24 search-snippet; unverified = 15 search-snippet + 13 memory-unverified; R5 md:28 also says 13 | **WRONG breakdown** |
| E047 | "9 austenitic SS" | `frankensim/data/matdb/seed-v1`: 14 `stainless-*` bundles (12 austenitic by grade, plus 1.4016 and 17-4PH); R1 says 15 | IMPRECISE, immaterial. The absence list was CONFIRMED by name search. |
| §0 citations | Exclusion "real-time control of plant equipment (E040, E066)"; constraint "no private refinery data at start (E070)"; loss (2) cites E060 | MOR_CASE `:34`, `:42`, `:38-39` against E040 `:97` (FA units), E066 `:138` (crude quality), E070 `:142` (public data), E060 `:132` (industry definition), U01 `:203` | **MIS-CITED** (see P00-c13) |

## DECISION MODEL

### D1. Decomposition by reversibility
The primary question (MOR_CASE §0) breaks into nine sub-decisions. Following MOR_CASE:43-44 [INF], they split by
reversal cost:
- **Durable and expensive:**
  - the stream and pseudo-component identity basis, with matdb pack ids;
  - the Claim and ledger envelopes, including the shadow-ledger semantics;
  - the gym scoring contract and the scenario-seal format;
  - the crate prefix.
- **Moderate:** the asupersync pin and process topology; solver build versus adopt; the FA bridge transport.
- **Cheap:** wedge text, milestone order, domain-coverage lists.

The minimum load-bearing set is the facts and values the durable items depend on.

### D2. Load-bearing factual propositions
- **F1:** No gym code exists in the suite; every gym contract is greenfield (P00-c03).
- **F2:** Refinery state carries across decisions on clocks from hours to years (E069, E076; R6 §6.3, §7.5) (P00-c04, c09).
- **F3:** No public per-refinery operating data exists. Plant truth must be synthetic, and only configuration, events and aggregates are publicly checkable (P00-c06).
- **F4:** FrankenSim has a real thermo core. The refining unit, characterisation and planning stack is absent, and the PH flash is in frozen fs-material (P00-c10).
- **F5:** matdb and SpeciesId identity grammar constrain the durable formats (P00-c11).
- **F6:** There is no QP in the suite, and LP/MILP exist only at small, dense scale (P00-c12).
- **F7:** FA is RED, posts cost O(book), timed effects need a real clock, and there is no barrel unit (P00-c07).
- **F8:** Four asupersync universes exist, and mining now sits in 0.6.2 (P00-c01, c02).
- **F9:** Many R6 correlation and kinetic parameters are [R], not verified (E087).
- **F10:** Mining's delivery failures are integrity at M0 and tractability drift (E030, E031).
- **F11:** Incumbent LP, APC and yield-accounting systems exist at every refinery, and "the AI does not replace the LP" (E011, E079).

### D3. Attributed values, constraints, loss asymmetries
- **Owner-attributed:**
  - completeness and long-run value (E001);
  - agent legibility and end-to-end autonomy (E002);
  - build on asupersync, the suite, and FrankenSim/matdb (E003);
  - mining as the template (E004);
  - US/Canada public data (E007);
  - specialty refiners (E009);
  - database discipline (E010);
  - incumbent baselines and safety independence (E011);
  - machine rules (E013, checked at `~/projects/AGENTS.md:18-37, 63-73, 141-150`).
- **Not owner-attributed in this case file:**
  - the loss-function ordering (MOR_CASE:37-40, untagged; P00-c14);
  - "no private refinery data at start" (P00-c13);
  - the exclusions in §0;
  - "without forking", a sibling norm (chemistry NONGOAL-05, plan:535; FrankenSim AGENTS ratchet).
- **Loss asymmetries:**
  - (i) A wrong durable format costs far more than wrong plan text (MOR_CASE:43-44).
  - (ii) The severity of loss #2 (a gym that rewards unsafe behaviour) is conditional on U02. Inside a pure simulation the harm is misdirected agent development and lost leaderboard credibility. Physical harm arises only if gym-selected policies reach real plants.
  - (iii) False certainty has an observed base rate in the template project (E031).
- **Value tensions:**
  - E002 "autonomously" against E080 and E025 (P00-c15);
  - E002 "massive performance improvements" against loss item (5) being ranked last (P00-c14).

### D4. Unknowns capable of reversing the answer
- **U-A (new): who is the gym's primary consumer.** The options are LLM tool-using agents, RL policies, or both in separate lanes. The answer sets U05, whether FA can sit in the loop, the fidelity that can run in the loop, and the action granularity (P00-c05).
- **U02: real-world autonomy.** It decides the effect plane, OT security, and the severity of loss #2.
- **U03 + U11: which clocks come first, and what the world contains** (one refinery, a company, or a regional market). They decide state size, timestep, and multi-agent market clearing.
- **U01: private data.** It changes wedge timing and possibly wedge choice. Mining's insensitivity result rests on elicited values (P00-c16).
- **U05: speed.** It is conditional on U-A.
- **U04: the pin.** There are now two live precedents (P00-c02).
- **U07: the fidelity basis.**
- **U09: how realism is validated** (bounded by P00-c06).
- **U-B (new, medium): whether FrankenSim accepts namespaced downstream packs.** This is chemistry's UA-28 and OPEN-DATA-06 (chemistry plan:3864, :6840).
- **U-C (new, low-medium): FORL's admission policy for non-suite pure-Rust crates** (Clarabel, faer). It sets the size of the solver build.

## CANDIDATE CLAIMS

**P00-c01 · observation**
- **Statement:** At franken_mining HEAD `2b54e117`, the build graph links asupersync 0.6.2 (git rev a5d23e8d) and franken-kernel, -evidence and -decision. It does so transitively, through released fsqlite 0.5.1 in `fmine-projection` (native targets only). MOR_CASE E032 is false at HEAD.
- **Scope:** Mining repository as of 20:36. "Linked" does not mean "uses asupersync regions or Cx". Wasm builds are excluded.
- **Evidence:** Cargo.lock:99-101, :1104-1133; Cargo.toml:75-76, :83-86; crates/fmine-projection/Cargo.toml; commit 021a58e6.
- **Bridge:** Cargo.lock is the resolved dependency graph.
- **Assumptions:** None material.
- **Alternative/defeater check:** E032 was true at R2's snapshot (f1d11037), so it is stale rather than originally wrong. A grep of `crates/*/Cargo.toml` finds no mining crate naming asupersync directly; fsqlite is the only path. So R4's narrower point stands: mining's region tree and LabRuntime are still not bound to asupersync (fmine-lab is its own DES, R4 §2.7).
- **Reversal:** Revert of 021a58e6, or fsqlite dropped.
- **Materiality:** Medium. It corrects a precedent that feeds U04 and R4's pin inference. It does not remove FORL's own pin decision.
- **Uncertainty:** Low (direct reads).

**P00-c02 · deductive**
- **Statement:** One Cx type is allowed per build graph. Under that rule, no available pin lets FORL link all three in-process: fastmcp 0.14.0 (=0.6.2), the 0.7.0 cluster (ftui 0.11, robotics, chemistry plan FD-16), and FA (0.5.0). FA is a subprocess under every choice. The live choice is:
  - **0.6.2:** fastmcp, released fsqlite 0.5.1 and frankensearch 0.8.0 run in-process. This matches mining's code.
  - **0.7.0:** ftui 0.11, unreleased fsqlite HEAD and robotics. This matches the chemistry plan, but MCP stays out of process until UA-19 lands.
- **Scope:** Releases visible 2026-11-27.
- **Evidence:** fastmcp_rust/Cargo.toml:43-44 ("a Cx from one asupersync version is not a Cx of another"); FA Cargo.toml:64; robotics Cargo.lock:99-100; mining Cargo.lock:99-101; chemistry plan:5133, :7474 (UA-19, P2/M2). ftui, frankensearch and fsqlite HEAD come from the R4 §3 table and were not re-verified by me.
- **Bridge:** E055 single-Cx rule.
- **Assumptions:** No backports, and no forks of fastmcp.
- **Alternative/defeater check:** If FORL runs MCP as a separate process anyway (chemistry ADR-008 posture, R4 §3), the pin no longer matters for MCP. The trade then shrinks to "released fsqlite vs ftui 0.11 / fsqlite HEAD".
- **Reversal:** The question becomes moot if fastmcp and fsqlite release on 0.7.0 before FORL's first asupersync-linked crate. It tilts toward 0.6.2 if the owner treats in-process MCP latency as an agent-ergonomics requirement (E002).
- **Materiality:** Medium-high for topology. Reversible at moderate cost while few crates exist.
- **Uncertainty:** Low on facts; medium on release timing.

**P00-c03 · observation**
- **Statement:** No crate in the repos searched implements an agent environment (observation, action, transition, reward, episode ranking). The only working evaluation code is mining's sealed-truth forecast scorer. Robotics' `referee` is a dynamics airlock. Every gym contract FORL needs is a new durable format with no in-suite code to inherit: the episode/step API, the per-role action schema, the scoring contract, the scenario seal, and leaderboard statistics.
- **Scope:** franken_mining crates, franken_robotics crates (grep for gym, leaderboard and `fn step`: hits only referee/dynamics, a parser and units), and franken_chemistry (plan only, no crates). The other ~100 sibling repos were not searched.
- **Evidence:** fmine-gen/src/harness.rs:78, seal.rs:88; R2 §3.1-3.2; frob-fsim/src/referee/mod.rs:1-7; chemistry plan:2410; E058.
- **Bridge:** No code means no reuse beyond patterns.
- **Assumptions:** The repos R4 named as gym lineages are the relevant search space.
- **Alternative/defeater check:** NONE_IDENTIFIED_AFTER_BOUNDED_CHECK within the scope above. The patterns that are reusable are mining's `SealedTruth`/`SealKey` compile-fail discipline and keyed Philox streams (R2 §3.5).
- **Reversal:** An implemented env or scoring crate is found elsewhere.
- **Materiality:** High. The gym is the headline deliverable (E001), and its scoring contract is expensive to change.
- **Uncertainty:** Low in scope, moderate out of scope.

**P00-c04 · deductive**
- **Statement:** Chemistry's reason for KILLing RL stepping as its gym unit does not hold for refining, so "consistency with sibling plans" cannot by itself justify copying chemistry's protocol-run atom. Chemistry's reason was "no physical state carries between design decisions, so the MDP is a one-step contextual bandit" (plan:2410). In refining, operations and planning decisions modify carried state: tank inventories and qualities, linefill, catalyst activity, fouling, contracts and cash. A stepping core is therefore warranted at least for the operations and planning clocks.
- **Scope:** Gym atom for the hour-to-month clocks.
- **Evidence:** chemistry plan:2410; E069, E076; R6 §6.3 (multi-timescale), §7.5; R3 §4.4 (inventory subledger); R4 §0 item 7 [INF].
- **Bridge:** An MDP reduces to a bandit if and only if no state carries between decisions.
- **Assumptions:** FORL models that carried state.
- **Alternative/defeater check:** At the multiyear clock (M&A, closure, permits), decisions are sparse and could be scored as single decision cards (mining DecisionCard, R2 §2.11). So the deduction supports a hybrid, not stepping everywhere. The sibling-consistency criterion (MOR_CASE:35-36) is met by a documented divergence.
- **Reversal:** FORL's first scope (U03) contains only one-shot decisions over fixed asset state.
- **Materiality:** Medium-high (PQ-2).
- **Uncertainty:** Low, given the assumption.

**P00-c05 · question**
- **Statement:** The gym's primary consumer is not recorded as an explicit unknown (U01–U12). The options are LLM tool-using agents acting through CLI/MCP at decision cadence, RL policies trained by vectorised stepping, or both in separate lanes. The answer fixes the throughput target (U05), whether FA can certify every graded episode (P00-c07), how much L2 fidelity can run in the loop, and the action granularity.
- **Scope:** The first two milestones.
- **Evidence:** E002's wording ("agent-intuitive, agent-ergonomic, agent-legible", which matters to tool-using agents); robotics' "vectorised step" spec (E058); chemistry's KILL of VecEnv (plan:2410); R6 §6.3, which lists both RL gyms (PC-Gym, OR-Gym) and LLM long-horizon benchmarks (Vending-Bench); R6 §0 per-call costs (L0 ns–µs to L3 10 ms–s); R3 §4.7 (FA ≈10–100 company-years per machine-day, [I]).
- **Bridge:** The simulated years needed scale with episodes × horizon. Training-oriented consumers generally need more episodes than evaluation-oriented ones; this is general knowledge, not quantified by case evidence.
- **Assumptions:** "Both" is a legitimate answer and implies two lanes with different contracts.
- **Alternative/defeater check:** U05 ("RL/agent evaluation and Monte Carlo") and PQ-2 (alternative atoms) touch this. Neither names the consumer as the variable that chooses among the atoms. This is not an invented gap: the alternatives are listed, but the selector is not.
- **Resolution:** An owner ruling, or a stated throughput target per lane.
- **Materiality:** High.
- **Uncertainty:** The size of the throughput gap between lanes is unquantified here.

**P00-c06 · deductive**
- **Statement:** At start there is no private data, and no public per-refinery throughput, yields, LP state, inventories or costs (E070, E114). So plant-truth models must be synthetic: literature correlations parameterised by public configuration. Unit- and site-level yield and margin realism cannot be validated at start. Public data can validate:
  - configuration (EIA capacity per site × 34 unit lines, annual since 1994; the 2011 ICR unit inventories);
  - event frequency and duration (TCEQ unit-level events, NRC, satellite flaring);
  - a few facility signals (EIA-923 cogeneration fuel at 26 plants);
  - PADD and regional aggregates;
  - hindcast events.
- **Scope:** Validation lane, M0–M2.
- **Evidence:** E070, E103, E105, E106, E109-E111, E113, E114.
- **Bridge:** Validating a claim needs an observable comparator at the claim's level.
- **Assumptions:** U01 stays "none" through the early milestones.
- **Alternative/defeater check:**
  - SEC filings give company-level margins (e.g. E073, Par Hawaii $/bbl), so company-level margin hindcasts are partly possible.
  - Assay libraries give crude-quality realism, but for calibration only and under licence limits (E107).
  - Narrowed statement: unit and site level cannot be validated; company level partly can.
- **Reversal:** A pilot-site dataset, or a public per-site yield source.
- **Materiality:** High. It bounds any leaderboard-realism claim (U09) and favours wedges that do not depend on site-level realism.
- **Uncertainty:** Low to moderate. Part of R5 is verified only from search snippets (see ledger, E100/E104).

**P00-c07 · deductive (conditional)**
- **Statement:** FA cannot sit in the inner loop of a gym that runs many accelerated simulated years:
  - a cold post is O(book) (fa-rcw1, IN_PROGRESS);
  - timed effects wait for corroborated real ticks;
  - there is no barrel unit.

  High-throughput lanes therefore need a FORL-side ledger with FA-compatible semantics, plus replay certification (E093). For a low-throughput evaluation lane, FA certification of every graded episode fits within R3's projected 10–100 company-years per machine-day, provided the gym uses money-only legs, explicit reversals, and fresh small books.
- **Scope:** Gym ledger architecture.
- **Evidence:** fa-rcw1 (br show); schedule.rs:1-40; units.toml; R3 §4.7 [I]; E094.
- **Bridge:** Required volume compared with FA's rate.
- **Assumptions:** R3's projection, inferred from bead measurements rather than a benchmark, holds within about an order of magnitude.
- **Alternative/defeater check:** FA's RED status, breadth freeze and inactive SLOs (E036) add operability risk that has nothing to do with throughput. So even the low-throughput lane is brittle.
- **Reversal:**
  - Toward FA in the loop, if fa-rcw1 and fa-wo2n land with resident wall-clock baselines.
  - Toward a shadow ledger only, if graded-episode volume exceeds FA throughput (via P00-c05).
- **Materiality:** High. The shadow-ledger semantics become a durable format.
- **Uncertainty:** Medium (projection-based).

**P00-c08 · causal**
- **Statement:** A score-optimising agent can gain score in two distinct ways:
  - **(a) Intertemporal and externality Goodhart:** deferring maintenance, running past fouling or corrosion limits, permit violations, draining inventory (E092).
  - **(b) Exploiting simulator artefacts:** conservation leaks (an inconsistent heat or atom balance "creates energy and money from nothing"), extrapolating beyond correlation validity boxes, unit-system bugs, and the seam between the planner model and plant truth.

  MOR_CASE frames the gym hazard only as (a).
- **Scope:** The scoring contract.
- **Evidence:** E092 [INF]; robotics plan:1804, :6070 (a friction pyramid grants √2·μ diagonally, "41% more traction than the cone"); chemistry plan:296 ("Rewards paid for simulator artefacts"); R6 §13c risks 2-4; E045 (matdb refuses out-of-validity queries, an existing refusal primitive).
- **Bridge:** An optimiser maximises the implemented reward. Any modelling defect that raises the reward attracts it.
- **Assumptions:** Agents are selected or trained on the score.
- **Alternative/defeater check:** Could (b) be subsumed under E091 (modelling risks)? E091 treats them as accuracy risks. Mitigating (b) needs different machinery: closure assertions and refusal on extrapolation as scoring invariants, not calibration. So the two classes are distinct.
- **Resolution:** A red-team of the scoring contract in which every closure-violating or extrapolating path refuses instead of scoring.
- **Materiality:** High (loss #2).
- **Uncertainty:** The robotics evidence is a property of a contact model, not an observed agent exploit. Transfer to refining is by analogy.

**P00-c09 · deductive**
- **Statement:** Hazard (a) shows only over a degradation-to-consequence interval: hydrotreater catalyst change-outs every 2–5 years, major FCC/CDU turnarounds every 4–6 years (R6 §7.5, partly [R]). It also shows in stressed rare-event sets (E090). A scoring contract built on default operations episodes of "days to months" (R6 §0, L1) cannot detect it unless one of two things holds:
  - episodes are long-horizon (L0/L1 over years); or
  - the score includes a terminal valuation of carried asset condition: catalyst activity, fouling, inspection and corrosion state, inventory, and permit headroom.
- **Scope:** Scoring-contract design.
- **Evidence:** E092; R6 §7.5, §0; E090; R2 §2.12 (KPI prices, "safety never priced").
- **Bridge:** A consequence that is never observed cannot be penalised.
- **Assumptions:** Default episodes are shorter than the degradation interval.
- **Alternative/defeater check:** Terminal valuation can substitute for long horizons. But a mis-specified condition-value function is itself a Goodhart target. Both routes carry residual risk, so this remains a design option rather than a settled choice.
- **Reversal:** It is shown that compressed-time stress scenarios expose (a) within short episodes.
- **Materiality:** High.
- **Uncertainty:** Medium (the intervals are partly unverified).

**P00-c10 · observation**
- **Statement:** FrankenSim supplies a thermodynamic core: PR76 EOS (≤64 components), PT flash, Michelsen stability, Gibbs minimisation, NRTL/UNIQUAC, IAPWS-IF97. It has no petroleum characterisation, pseudo-components, columns, refinery reactors, blending, fouling/corrosion models or LP. Its PH flash lives in fs-material, which is ratchet-frozen and Cx-coupled. So the refining unit stack is FORL-owned new work. Heat balances that close on enthalpy need either the out-of-workspace worker or a FORL PH flash over fs-thermochem's PT flash (R1 estimate ≈300 lines, [INF]).
- **Evidence:** E048, E049; R1 §0 items 3-4, R1:536-540, :630; enthalpy.rs present; capability-maturity.json (no thermochem capability); frankensim AGENTS.md:253-312 (ratchet).
- **Bridge:** A frozen crate cannot be extended, and Cx-coupled crates conflict with Cx-free kernels.
- **Alternative/defeater check:** Upstream asks to fs-thermochem (R1 §0.6) could close the gap. Acceptance is uncertain because FrankenSim is in a convergence phase (E043).
- **Reversal:** A PH flash lands in fs-thermochem.
- **Materiality:** Medium. It bounds L2/L3 fidelity but does not block an L0/L1 gym.
- **Uncertainty:** Low on presence and absence. fs-thermochem tests were not re-run.

**P00-c11 · observation**
- **Statement:** FORL's stream and pseudo-component identity basis must satisfy three durable constraints before any data is authored:
  - SpeciesId/ReactionId grammar: ASCII alphanumerics plus `_ + - . ( ) [ ]`, first byte alphanumeric, ≤128 bytes;
  - `MaterialStateId = {chemistry, phase, process, revision:u32}`;
  - globally unique pack ids with no namespaces (`DuplicatePack`).
- **Evidence:** chemistry.rs:197-230; cards.rs:427-437; fs-matdb-store/src/lib.rs:245, :513; chemistry plan:3864, :6840 (UA-28 asks for namespaced packs).
- **Bridge:** A fixed fine boiling-point basis (E083) generates many ids, and each must fit the grammar. Packs from FORL, chemistry and mining share one id space.
- **Alternative/defeater check:** FORL could keep pseudo-components in its own identity space and send only pure species to matdb. The grammar would then bind only at the bridge, but pack-id uniqueness still binds every FORL-authored pack.
- **Reversal:** FrankenSim ships a namespace feature (U-B).
- **Materiality:** Medium-high (durable).
- **Uncertainty:** Low.

**P00-c12 · observation**
- **Statement:** No suite crate offers a QP solver. Existing LP/MILP:
  - fsci-opt LP is dense with no presolve;
  - fsci-opt MILP is best-bound B&B with a default 2,048-node limit (configurable) and no cuts;
  - fmine-lp is approximate PDLP.

  Refinery planning needs sparse warm-started LP, SLP/recursion, scheduling MILP and blending/MPC QP, so it needs either a FORL build or an external pure-Rust solver. Clarabel (Apache-2.0) would pass a mining-style licence allowlist (franken_mining/deny.toml:21). FORL's admission policy is unset (U-C).
- **Evidence:** fsci-opt lib.rs:1436, :1798; linprog.rs:39; E056; E085 (R6 §12.2, Clarabel tagged [V]).
- **Bridge:** Capability gap against the problem classes in R6 §5.
- **Alternative/defeater check:** HiGHS/SCIP via C bindings, used only as offline oracles behind a feature flag, are compatible with pure Rust in the product path (R6).
- **Resolution:** U06 parity runs on pinned oracles (E086: MO-book LP 860,275.86; Haverly 400/600/750).
- **Materiality:** Medium-high. This is the largest numerics build (R4 §0.4).
- **Uncertainty:** R6's 4–8 kLOC estimate for an in-house simplex is unverified.

**P00-c13 · observation (case-file integrity)**
- **Statement:** Two scope-shaping premises in MOR_CASE §0 have no cited support:
  - The exclusion of "real-time control of plant equipment" cites E040 (FA units) and E066 (crude quality).
  - The constraint "no private refinery data at start" cites E070 (no public operating database). It also contradicts U01, which records private-data availability as unknown.

  In addition, loss item (2) cites E060 (industry definition) where E092 is the relevant entry.
- **Evidence:** MOR_CASE.md:34, :38-39, :42, :97, :132, :138, :142, :203.
- **Bridge:** A premise is supported only by evidence about its own subject.
- **Alternative/defeater check:** The intended supports are plausibly E025/E080 and the assignment brief. The premises may well be true, but in this file they are neither OWNER nor ART.
- **Resolution:** Owner confirmation, or re-citation.
- **Materiality:** Medium-high. The data premise pre-selects the wedge family (PQ-5), and the control exclusion pre-answers part of U02/PQ-4.
- **Uncertainty:** Low.

**P00-c14 · value (attribution)**
- **Statement:** The loss ordering in MOR_CASE §0 runs from false certainty first to under-ambition last. It is untagged, and no owner statement in §1 ranks these losses. Owner statements instead stress completeness and "massive performance improvements" (E001, E002). In this case file the ordering is the lead operator's own construct, not an attributed owner value.
- **Evidence:** MOR_CASE.md:37-40, :50-64.
- **Bridge:** Attribution requires an owner statement.
- **Alternative/defeater check:** The ordering may carry over owner preferences from the mining project (the E031 lesson). Mining's own MOR_CASE was not searched, so the scope of this claim is "unattributed in this case file".
- **Reversal:** The owner reorders. If under-ambition moves up, a broader early scope becomes defensible.
- **Materiality:** Medium. It weights wedge breadth.
- **Uncertainty:** Low on the attribution; the owner's actual ranking is unknown.

**P00-c15 · design_option**
- **Statement:** E002 (end-to-end autonomy) conflicts with E080 and with mining's E025/INV-011 only for effects on real plants. Inside the gym there is no physical plant to protect. One option defers U02 without foreclosing either answer: make "simulated effect" and "real effect" distinct types, leave gym autonomy unrestricted, and provide no real-effect path (as in mining) until the owner rules.
- **Evidence:** E002, E025, E080; mining plan:89, :611; R2 §3.5.
- **Bridge:** Type separation keeps the conflict out of the gym.
- **Assumptions:** A real-effect path can be added later without rewriting the gym contracts.
- **Alternative/defeater check:**
  - If the owner intends real autonomy now, the effect plane, OT security and liability become first-milestone architecture.
  - If the owner intends a gym only (E001 says "simulation system and gym"), the real-effect type is unnecessary.
- **Resolution:** Owner ruling on U02.
- **Materiality:** High if U02 means real autonomy; otherwise low.
- **Uncertainty:** Rests on owner intent.

**P00-c16 · observation + deductive**
- **Statement:** Mining's wedge rationale ("H-f dominates at every p", GB-38) is computed from elicited values with λ = 1, so it is not transferable evidence for FORL. If U01 = none at start, the PQ-5 candidates split into three groups:
  - **Value realisable on public plus synthetic data:** public-data refinery intelligence and diligence (E008, E100-E115), a synthetic benchmark, and LP parity on published cases (E086).
  - **Demonstrable but not decisive:** yield-accounting and balance assurance can be demonstrated on sealed synthetic worlds with seeded meter bias (R2 §3.5), but is decisive only with plant data.
  - **Scaled by U01:** mining's "useful without data, decisive with it" pattern shows that data availability changes the decisive value of a wedge, so U01 can change the choice and not only the timing.
- **Evidence:** mining plan:7569-7585; E027; R2 §7 (Touchstone, "likely the wedge engine").
- **Alternative/defeater check:** NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for an empirical (non-elicited) wedge valuation in either repo. Searched: mining plan GB-38 and §37, and FORL R2 §4.1.
- **Materiality:** Medium. The text is cheap, but the wedge orders which durable formats get built first.
- **Uncertainty:** Medium.

**P00-c17 · observation**
- **Statement:** A full FrankenChemistry plan now exists, newer than R4's PLAN_SPINE reading (8,799 lines, mtime 20:35). It:
  - fixes asupersync 0.7.0 (FD-16, :5133);
  - KILLs VecEnv stepping (:2410);
  - contains no occurrence of "lubric", "crude", "hydrocarbon" or "fuel".

  So the §0 exclusion assigning finished-lubricant formulation to chemistry rests on R4 §8 [INF] and on chemistry's generic "formulations" scope (plan header). It is not an explicit chemistry commitment.
- **Evidence:** grep of the chemistry plan; the header at lines 1-11.
- **Materiality:** Low-medium (boundary consistency, MOR_CASE:35).
- **Uncertainty:** Low.

## NULL OR BLOCKED RESULT
Not blocked: every claim above rests on readable evidence. Some items cannot be settled without the owner, and
evidence alone will not close them:
- U02 (autonomy);
- U-A (primary consumer);
- the loss ordering (P00-c14);
- the §0 data constraint and exclusions (P00-c13);
- U08 (crate prefix).

No recommendation is made here, because the value premises those rulings would supply are still unattributed.
