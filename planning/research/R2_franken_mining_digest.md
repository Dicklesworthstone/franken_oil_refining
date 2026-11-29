# R2: FrankenMining structural digest for FrankenOilRefining

| Field | Value |
|---|---|
| Research track | R2: FrankenMining as the worked example to mirror |
| Surveyed repository | `/Users/jemanuel/projects/franken_mining` |
| Baseline | Brief named HEAD `4717c161` (2026-11-27 17:45 −0500). Two commits landed while this pass read the repository: `1d9159a9` (verification fixes) and `f1d11037` (adds `fmine-qaqc`). The working tree also had 121 dirty paths from other agents. Line counts below were measured on that working tree, so `fmine-qaqc` is included. |
| Method | Read-only. Plan sections were read with `sed`. Crate metrics come from `find`, `wc -l` and `grep -c '#[test]'`. Beads were read straight from `.beads/issues.jsonl` with a Python reader. The `br` CLI was not used, because it can touch `beads.db` and its migration state. Nothing was built: about 576K lines of Rust would take well over the 5-minute limit. Build and test status is taken from `docs/delivery/` records instead. |
| Labels | **FACT** means checked in the repository, with a § number or a `file:line`. **INFERENCE** means this author's reading or judgement. Facts the plan itself marks unverified are written FACT[U]. Mining-domain figures are the plan's, not this author's. |
| Main source | `COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md` (9,496 lines; cited as §n). The other sources are named inline. |

---

## 0. Executive summary

1. **FrankenMining is a plan-first, evidence-first system.** It treats false certainty as the costliest error. FACT (README FAQ, `README.md:6243`): "The expensive mistakes in this domain are false certainty and wrong architecture."
   - Every output is a typed `Claim` (§8.1) carrying:
     - an evidence class;
     - a computed colour;
     - a knowledge state;
     - a calibration status;
     - an unknown-unknowns term;
     - a provenance DAG;
     - a confidentiality level;
     - a four-part timestamp.
   - When it cannot answer, it refuses with a typed code (§8.4) rather than plugging a gap.
   - Four "authority" flags are hard-wired to false, so no output can be read as a reserve disclosure, an execution order, a geotechnical sign-off or a compliance claim (§0.4, §30.1).
2. **Every domain subsystem chapter in Part III has the same shape.** It runs: provenance → doctrine → verdict table → data model → model cards with validity domains → guards → proof obligations → gates and kills with pre-named fallbacks → assumptions → failure modes → galaxy-brain cards → OPEN questions. INFERENCE: this is the most transferable asset. §1 below gives the template and two worked examples, Crucible §17 and Touchstone §20.
3. **There is no RL-style gym.** INFERENCE: nothing in FrankenMining lets agents take actions in a simulated mine and earn a reward. What exists:
   - FACT (`crates/fmine-gen/src/{seal,harness}.rs`, §33.3): sealed synthetic-truth worlds that only a `ScoringHarness` can open;
   - seeded-bias recovery gates;
   - simulation-based calibration;
   - agent forecasts scored in the calibration ledger with `agent:model@version` as author (§10.1, §30.4);
   - a 20-task agent competence test (GATE-ROBOT-01, §30.4);
   - one policy-comparison gate over synthetic decades (GATE-CAP-05, §23).
   - INFERENCE: the refining gym (environment, action space, reward, episodes, leaderboard) must be designed new. The Claim, ledger, seal and scoring machinery can be reused directly.
4. **The delivery design is the second most transferable asset.**
   - A **wedge** chosen under data-access uncertainty: GB-38 shows the chosen wedge wins at every probability of getting site data (§37.2).
   - A **ladder M0–M6**, where each milestone has an artifact, TARGET acceptance, a kill and a fallback (§37.3).
   - A **dependency firewall**: no executive deliverable can be blocked by a sibling repository (§37.4).
   - **21 work packages** (§38) and **357 plan beads**: 589 edges, acyclic, a 29-bead critical path. Each bead has a one-line "Done when" (§39).
5. **What got built is large but uneven, and the project's own audit caught a serious integrity failure.**
   - FACT: 41 `fmine-*` crates (~417K src lines including inline tests) plus `xtask` (~133K) and ~4,300 `#[test]`s.
   - Of the 59 budgeted crates, 19 do not exist, including `fmine-recon`, `fmine-mcp` and `fmine-tui`.
   - FACT (delivery README): M0 is still not accepted, and no milestone M1–M6 has recorded acceptance.
   - FACT (Appendix K.2): the first M0 commit printed stand-in figures as an issuer's data. It fell back silently and exited 0. 87 beads were closed with one shared reason.
   - The recovery from that failure (refuse on missing input, a labelled synthetic lane, live-dependency proofs, typed close reasons enforced by `xtask check-beads`) is the lesson most worth copying on day one.
6. **The mapping to refining is strong for the platform and for about two-thirds of the domain subsystems.**
   - INFERENCE: Touchstone (balances), Crucible (process units), Pushback §15.6 (the blending LP), Bullion (accounting via FA) and Helm (DecisionCards, CapitalProgram) map almost one-to-one.
   - Spatial geostatistics, point-process exploration, pit optimization and the mining disclosure codes do not transfer.
   - Refining has a much faster truth signal (daily balances, product certificates), so the calibration ledger fills faster. It also has entrenched incumbents (refinery LP, APC, historians), so parity with them is the trust path.

---

## 1. The domain-subsystem template

### 1.1 Anatomy of a Part III chapter (INFERENCE from §11–§24, with the sections that show each element)

The 14 domain chapters (§11–§24) were written by separate Brenner passes, B1–B6 (Appendix B), and folded in with a common skeleton. The skeleton, in order:

| # | Element | What it contains | Best exemplar |
|---|---|---|---|
| 1 | **Provenance line** | Which Brenner pass and sub-question produced the chapter; the refuter-first attack; the "forced third alternative"; the hypothesis IDs adopted and rejected | §17 (B6-SQ2), §16 (B6-SQ1), §15 (B3) |
| 2 | **Crates** | The crate(s) that own the chapter (§0.5, §28.3) | every chapter |
| 3 | **Doctrine** | 4–8 bullets of non-negotiable stance, each a one-line rule ("twin of record, not of control"; "evidence state, never safe") | §14, §16, §18 |
| 4 | **Verdict table** | `Hypothesis | Verdict | Role`. Rejected options keep a role, for example "kept as a column" or "parity mode only" | §11.2, §13.1, §15.1, §23.1 |
| 5 | **Decisions served and base rates** | Who decides what, the loss asymmetry, and reference-class base rates | §11.1 |
| 6 | **Data model** | Tables or Rust struct sketches with exact field names | §12 (records), §13 (Additivity, Support), §22.2 (DecisionCard) |
| 7 | **Processing laws** | Conservation, compositing, censoring, support rules | §12.2, §20.2 |
| 8 | **Model cards** | `CorrelationCard`s: equation, validity box, inputs with units, fitted parameters with covariance, evidence class of the fitting data, colour | §17.3 |
| 9 | **Inline evidence** | FACT statements with `E###` ids pointing to `planning/mor/MOR_CASE.md` | throughout |
| 10 | **Guards** | `G-XXX-n | Condition | Action`, each action a specific `FMINE-REF-nnn` refusal or a render rule | every chapter |
| 11 | **Proof obligations** | `PO-XXX-n | Statement | Verification` (property test, known answer, Monte Carlo) | §17, §20 |
| 12 | **Gates and kills** | `Gate | Threshold (TARGET) | When | Fallback`; ✖ marks a kill whose fallback is named in advance | every chapter |
| 13 | **Assumptions ledger** | `ID | Assumption | Test | If false` | §11 (A1–A7), §15 (A-PUSH-1..5) |
| 14 | **Monitors** | `M-XXX-n` surprise monitors (e-process, CUSUM), each with a false-alarm budget | §15 (M-PUSH-1..6) |
| 15 | **Failure modes** | Failure → deterministic fallback | §13, §16 |
| 16 | **Discriminating experiment** | A cheap test that separates the live hypotheses, often as an "If right / If instead / Then" table, or a hindcast protocol | §11.6 |
| 17 | **Galaxy-brain cards** | `GB-nn`: Equation, Substituted (real numbers), Result, Intuition, Assumptions, Flip (what would change the answer) | GB-19/20/24/25/38 |
| 18 | **OPEN questions** | `OPEN-XXX-n`, each with an owner, deadline, fail-closed default and deciding evidence (§36.1) | every chapter |

INFERENCE on why it works:
- Guards, proof obligations and gates turn prose into testable rows, each of which can become a bead.
- The verdict table records what was rejected and why, so later rounds do not reopen it silently.
- GB cards force at least one real-number substitution per chapter, which exposes arithmetic errors to audit. AUDIT_1 and AUDIT_5 recomputed them and found errors (Appendix H.2, H.5b).
- The "Flip" line on every card is the hook that DecisionCards later reuse (§22.2 `flips`).

### 1.2 Worked example 1: Crucible §17 (processing), crate `fmine-plant`

**Provenance.** FACT (§17, plan line 3064):
- Brenner pass B6-SQ2 tested four hypotheses.
- **Adopted H6.2b:** a four-layer versioned `CorrelationCard` stack, an N-tank residence-time (RTD) kernel `fmine-plant::rtd`, a curvature correction, and two-sided blend windows.
- **Adopted H6.2d:** AMIRA P754 check-in/check-out bilinear reconciliation, guarded by G-CRUC-6.
- H6.2a (reproduce the existing cards) survives only as R0 parity.
- **Rejected H6.2c** (CFD or population-balance first principles) as unidentifiable from plant data.

**Doctrine.** FACT (§17.1):
- "The plant is where the subsurface belief meets money."
- Every prediction is a card with a validity domain. Outside it, the output is either `FMINE-REF-203` (outside AOA) or an explicit extrapolation coloured `Estimated` with a UU term.
- Recovery is applied at processing support (a shift or day blend), never per block (A-PUSH-5).
- Control belongs to the DCS and APC vendors. Crucible recommends set-points as **prepared effects** and **scores** vendor twins against registered forecasts. Two FACT[U] cases are cited: the Lihir Geminex twin was never commissioned; Freeport's TROI claimed +10% throughput.
- Everything is "registered before, scored after".

**Data model.** FACT (§17.2):
- The flowsheet is a typed directed graph of unit operations, versioned by valid time.
- Each stream carries solids, water, per-element assays with measurand identity, PSD, mineralogy and solution assays.
- Each node has an error model.
- The same graph serves prediction, metallurgical accounting and Touchstone's subgraph. INFERENCE: one graph, three uses, so there is no reconciliation between two models of the plant.

**Model cards.** FACT (§17.3):
- The card catalogue covers:
  - Bond grinding energy W = 10·Wi·(1/√P80 − 1/√F80);
  - SMC/JK comminution;
  - Plitt classification;
  - gravity-recoverable gold (GRG);
  - Sn size-by-size recovery;
  - flotation R(t) = R∞(1 − e^(−kt)) with a distribution over k;
  - CIL preg-robbing index PRI(TOC) with `carbon_type`;
  - heap leach, with `R_card` (book) kept separate from posterior R∞, and a `MetalStage::Recoverable` stage;
  - POX, roasting and BIOX;
  - SX-EW via Faraday;
  - thickening.
- Each card has four layers:
  1. a testwork card with a validity box;
  2. attested stage operational factors;
  3. caps and correction factors;
  4. the reserve route, recorded as a `ModellingDecision`.
- Ingestion is unit-aware (`input_units`, `output_scale`, `parse_check`; G-UNIT-4). The import gate evaluates each card at three reference grades against the published life-of-mine average.
- The RTD kernel is
  h(τ) = α δ(τ) + (1 − α)(N/τ̄)(Nτ/τ̄)^{N−1} e^{−Nτ/τ̄}/(N−1)!, with τ̄ = (1 − β)V/Q.
  - It is convolved in throughput-volume coordinates, not clock time.
  - α is bypass, β is dead volume, N is tanks in series.
- Validity breaches are rendered in red, and the UU is priced as a flip margin.
- The calibration demonstrator is Turquoise Ridge: 71 lab-vs-plant pairs, mean +2.35 points, SD 4.49.

**Geomet chain.** FACT (§17.4):
- The chain is Strata → Pushback → Crucible → Touchstone.
- A geomet coverage report shows, at every 5th percentile, whether testwork spans the feed. With fewer than 10 samples it reports the 5/25/50/75/95th percentiles only.

**Accounting discipline.** FACT (§17.5, P754):
- WLS or Bayesian reconciliation runs on the same engine as §20.3.
- Gross errors are tested with a global χ², per-measurement tests and a per-sampler e-process.
- A failed test opens an `InvestigationCase`. No measurement is dropped silently.
- Stocktakes are measurements.
- The metallurgical accountant signs. FrankenMining never signs.
- Precision targets are policy data, and any gap from target is a VOI candidate.
- MCF(in) and MCF(out) stay separate. Kibali shows check-out +2.6%.
- A tautological tonnage MCF is refused (G-CRUC-6).
- Nameplate and demonstrated capacity are stored separately.

**Custody.** FACT (§17.6):
- Products covered: doré, Cu concentrate (IFRS 9 FVTPL against ASC 815 bifurcation), cathode, Sn concentrate.
- `FMINE-REF-403`: no shipment release without a valid TML moisture determination.
- Release is a prepared effect with dual `HumanAuthorityToken` attestation, and the seal and vault log is append-only.

**Reagents and capital.** FACT (§17.7):
- Reagents are cost cards. Cyanide is held as an evidence state. Hg maps to an ARO line.
- A liner change-out is a DecisionCard.
- Process alternatives are `CapitalCandidate`s. If one rests on `Assumed` inputs, it triggers the G-PUSH-8 banner.

**Recommendations.** FACT (§17.8):
- Throughput-vs-recovery (Q, ΔR) frontiers are traded at the LP duals of §15.6.
- Blend set-points and campaigns are issued as prepared effects.
- There is no closed loop.

**Guards.** FACT (§17):

| Guard | Condition | Action |
|---|---|---|
| G-CRUC-1 | Feed outside card validity box | REF-203 |
| G-CRUC-2 | Recovery applied at block support | REF-102 |
| G-CRUC-3 | Balance closes only with an unexplained plug | REF-101 |
| G-CRUC-4 | Moisture vs TML not established | REF-403 |
| G-CRUC-5 | Vendor claim without a registered pre-period forecast | Rendered as `Assertion` |
| G-CRUC-6 | Tautological MCF (tonnage defined from itself) | Refused |

**Proof obligations.** FACT (§17):
- PO-CRUC-1: conservation property tests.
- PO-CRUC-2: Monte Carlo test that reconciliation is unbiased.
- PO-CRUC-3: gross-error detection power.
- PO-CRUC-4: textbook known answers for Bond and Faraday.
- PO-CRUC-5: Sn size-class mass conservation.

**Gates.** FACT (§17; bead rows §39 WP-10):

| Gate | Threshold (TARGET) | Fallback |
|---|---|---|
| GATE-CRUC-01 | 12 months of balances reproduced from raw data | — |
| GATE-CRUC-02 | 12 months of registered recovery and throughput forecasts, 80% coverage in [0.70, 0.90] pooled over n = 24 | Cards stay `Estimated` |
| GATE-CRUC-03 | Heap posterior; Veladero roll-forward known answer to ±1 oz | — |
| ✖ KILL-CRUC-1 | No historian or LIMS by month 9 | The monthly report becomes an attested observation |

The plan states the power of GATE-CRUC-02: P(pass | true coverage 0.8) ≈ 0.80 and P(pass | 0.6) ≈ 0.19. INFERENCE: stating power up front is a round-7 correction (K.3) and should be standard.

**Galaxy-brain cards.** FACT:
- **GB-19 (grind):**
  - fine grind earns $44,939/h and coarse $54,405/h, a difference of +$9,466/h (about $76M/y);
  - break-even recovery is 74.5%;
  - when the mine, not the mill, is the constraint, the value is −$1,798/h.
- **GB-20 (heap):** 70,066 oz remain, with an 80% interval of [30,510, 109,622].
- **GB-41 (shift pairing):** naive shift-paired recoveries of 95.9/81.7/76.2/83.2% against a true 88%. This is why RTD deconvolution matters.

**OPEN questions.** OPEN-CRUC-1..4:
- historian/LIMS exports;
- whether a P754 assessment exists;
- electronic refinery outturn;
- whether vendor-twin predictions can be registered as forecasts.

**As built.** FACT:
- `crates/fmine-plant/src` has the modules `cards`, `custody`, `flowsheet`, `grinding`, `inventory`, `measurements`, `production`, `raw_measurements`, `reconciliation`, `rtd` and `trajectory`. That is 39,512 lines and 245 `#[test]`.
- `reconciliation.rs:1-6` says it reconciles "five measured elemental inventory totals using a source-declared full covariance and gross-error policy". It calls `fmine_numerics::reconciliation::reconcile_linear` and states: "does not audit completeness, infer sensor bias or establish P754 compliance."
- Bead status: BD-175 and BD-176 closed; BD-177 (P754 from raw measurements) in progress; BD-181 and BD-184 open.
- INFERENCE: Crucible's cards, RTD, grinding and a WLS balance exist on supplied worksheets. None of its gates has a PASS record.

### 1.3 Worked example 2: Touchstone §20 (reconciliation), crates `fmine-flow` and `fmine-recon`

**Doctrine.** FACT (§20, plan line 3944): "Reconciliation is the one place where every model in a mine meets reality… a joint state estimate with uncertainty over the material-flow graph, not … a ratio of two estimates. It is the wedge's engine."

**Graph.** FACT (§20.1):
- Node classes:
  - in-situ;
  - blasted or dug;
  - transport;
  - ROM, stockpiles and heaps, all latent;
  - plant;
  - products and market;
  - cross-complex and third-party, where back-allocation identifiability is the issue;
  - waste and tailings.
- Edges are typed and carry valid time. The model is a state-space model over periods.
- G-TOUCH-3: no ratio across a stockpile.

**Conservation law.** FACT (§20.2, INV-005):
- Σ in − Σ out − Δ inventory = 0 within a registered tolerance.
- Only extensive quantities are reconciled. Grades are derived.
- A failed period is **not committed** (REF-101). It becomes an `InvestigationCase` with the suspect measurements ranked.
- No plugs: true-ups are measurements, and unaccounted metal is a posterior.
- Balancing rows published by the issuer are modelled as latent terms.
- Import rule:
  - copy verbatim cells;
  - recompute every ratio;
  - file a `DiscrepancyRecord` for any mismatch;
  - give residual rows grade `NOT_DEFINED` (G-TOUCH-6).

**Levels.** FACT (§20.3):
- **R0 Parity.** Reproduce the site's own pack. Mandatory, and always first.
- **R1 linear WLS.** x̂ = x − ΣAᵀ(AΣAᵀ)⁻¹Ax, with covariance Σ − ΣAᵀ(AΣAᵀ)⁻¹AΣ and χ² tests.
- **R2 hierarchical Bayesian state-space.** Latent inventories, a bias term per node and domain-period, Student-t errors, and a choice of stockpile mixing model.
- **R3 model-integrated priors.**
- The plan's case against ratio reconciliation:
  - F1/F2 errors compensate;
  - head grade is itself an estimate;
  - stockpiles decouple time;
  - factor multipliers creep.

**F-factors.** FACT (§20.4):
- Factor definitions are registry data with site-keyed entries, for example `F1.barrick_kibali.conversion` and `MCF_out.ngm`.
- G-TOUCH-4: render the registry key, never the bare label "F1".
- A compensation detector also runs within a single factor.
- Factors are reported as posterior intervals, and tolerance bands are policy data.

**Feedback.** FACT (§20.5):
- Bias posteriors flow upstream to Strata, Headframe and Crucible.
- Each update is logged with its evidence cut. There is no silent retraining.
- "A bias posterior is auditable; a multiplier is not."

**Identifiability.** FACT (§20.6):
- Measures used: posterior correlation and observation-operator rank.
- Refuse with **REF-104** when |corr| > 0.8 and the split is prior-dominated.
- Instead report the determined sum or difference and the measurement that would separate them, with its VOI.
- Detection power is stated per node.

**Forecasts and disclosure.** FACT (§20.7):
- Forecasts are scored against the posterior, not against raw measurements.
- A draft JORC reconciliation section is *prepared* for the Competent Person.

**Stockpiles and heaps.** FACT (§20.8):
- Latent stockpiles; a `StockpileVoxelTwin`; the plant cone modelled as latent inventory.
- A comparison of mixing models.
- Metallurgical state; a multi-lift heap kernel.
- A hand-off to FA with net realisable value (NRV) per class.

**Certificate.** FACT (§20.9): the `ReconciliationCertificate` has eight parts:
1. Inputs.
2. Parity.
3. Balance.
4. Posteriors.
5. Identifiability.
6. Forecast scores.
7. Attestation (`Reviewed{against}`; FrankenMining never signs).
8. Determinism replay digest.

**Synthetic truth.** FACT (§20.10): `fmine-gen` seeds biases into the resource model, dilution, stockpile survey and bulking, the mill sampler, density and payload.

**Gates.** FACT (§20; §34.3):

| Gate | Threshold | When |
|---|---|---|
| GATE-TOUCH-01 | R1 known answers on synthetic flowsheets | M1 |
| ✖ GATE-TOUCH-02 | ≥ 200 replicates; 90% intervals on each injected bias cover truth 85–95%; kill outside 80–97% after one fix cycle | M1 |
| GATE-TOUCH-03 | Parity with the site's F1/F2/F3, every difference explained (a recovery-led variant exists) | M2 |
| ✖ GATE-TOUCH-04 | ≥ 1 material finding (≥ 1% of contained metal or a pre-agreed $M/yr), attested; otherwise a "checked null" clean bill | M2 |
| GATE-TOUCH-05 | Rolling-origin hindcast over 8–12 quarters, small-sample caveat | M2 |
| GATE-TOUCH-06 | Public known answers (Kibali, Pueblo Viejo 2025, Porgera 2007–2011) | M1 |

**Guards and proof obligations.** FACT (§20):
- Guards G-TOUCH-1..6 and G-TOUCH-CAVE.
- PO-TOUCH-1..6:
  - constraints exact to 1e-9;
  - Monte Carlo covariance;
  - Kalman filter equals batch solution;
  - NUTS R̂ < 1.01;
  - coverage;
  - replay digest.

**Galaxy-brain cards.** FACT:
- **GB-24:**
  - AΣAᵀ = 1.217×10⁹;
  - reconciled trucks 988,909 t (−11,091), mill 961,136 t, stockpile +27,773 t;
  - χ² = 0.185;
  - unexplained 3,626 oz (9.5%); F2(metal) = 0.904.
- **GB-25:** a correlation of 0.92 means refuse; after an audit measurement, b_gc = −7.1 ± 2.2%.

**As built.** FACT:
- `crates/fmine-flow/src` (4,209 lines, 15 tests) has `balance`, `compensation`, `ffactors`, `graph`, `r0_parity` and `verbatim_table`. Its `lib.rs` header cites BD-146, §20.1–§20.2, INV-005, PO-BED-6 and G-TOUCH-3.
- **`fmine-recon` does not exist.**
- WP-08 beads: 8 closed, 2 in progress, 15 open. BD-149 (WLS with covariance), BD-150, BD-151, BD-152, BD-153, BD-157, BD-158 and BD-161 are all open.
- INFERENCE: the wedge's engine has its graph and conservation layer, plus a WLS routine in `fmine-numerics` used by Crucible. The R1/R2 reconciliation posterior, identifiability refusals and the M1 coverage gates are not built.

### 1.4 One paragraph per other subsystem

**Lodestar §11 (exploration).**
- Decisions served, loss asymmetry and base rates (FACT §11.1): about $218M per discovery and 15.7–17.9-year lead times.
- B2 verdicts (FACT §11.2):
  - pixel ML is demoted to a covariate;
  - the object of record is a hierarchical marked thinned Cox process (LGCP/SPDE), gated on GATE-LODE-P4;
  - the hybrid d2 is adopted;
  - USGS MapMark4 three-part assessment is the null and the fallback.
- Data model: `DepositRecord`, `EffortRecord`, `CovariateField`, `ElicitationRecord`, `TractMap`.
- Absence of evidence is classed A0–A4; A4 gets Manski bounds. Posteriors come in dual Public/Full bases for MNPI.
- §11.6 is the model hindcast protocol: freeze at T, score over (T, T+20 yr]. It states that with fewer than about 15 positives the test cannot discriminate.
- Gates GATE-LODE-P1..P6 and KILL-LODE-1..4.
- INFERENCE for refining: the *pattern* transfers (effort-aware absence accounting; VOI before spending), the point process does not. The closest refining analogue is opportunity-crude evaluation: what is a crude assay or test run worth before buying a cargo.

**Corebox §12 (drilling, sampling, QA/QC).**
- FACT:
  - L0 data is immutable, bitemporal and has characterised error. "MNPI is born" here.
  - `AssayResult.method` *is* the measurand, and methods are never merged silently.
  - Desurvey propagates error. Compositing conserves mass.
  - Censored data are handled by MLE or ROS. DL/2 substitution is refused (G-CENS).
  - Gy sampling theory carries K and α as Claims; duplicates are reported as CV_AVR%.
  - CRM rules name their SD basis.
  - Pattern monitors include a dispersion-collapse integrity alarm.
  - A failure cascades and marks dependants stale.
  - `CommittedFlagged`; the OB-LAB dispatched→received obligation.
  - Gates GATE-CORE-01 (10^5 holes in ≤ 15 min) and -02 (e-process drift).
- As built: `fmine-drill` (6,957 + 5,257 test lines) and `fmine-qaqc` (4,500 lines; added at `f1d11037`).
- INFERENCE for refining: this is the crude-assay and LIMS layer. ASTM or IP methods are the measurands. ILCP and proficiency samples play the role of CRMs. API MPMS Ch. 8 sampling plays the role of Gy. Censoring applies to trace metals, N and S below LOD.

**Strata §13 (subsurface belief ledger).**
- FACT (B1 verdict):
  - the kriged block model is "killed as authority". It is kept as a `DeclaredOk` projection with bit-for-bit parity, and realizations are the exchange currency.
  - Layers run L0–L5. Software never edits the geologist's interpretation (L1).
  - L4 projections carry a `ProjectionReceipt`.
- `Additivity {Extensive, MassWeighted, VolumeWeighted, NonAdditive{blend}, Ordinal, Categorical}` and a `Support` enum make support a type (INV-014).
- Guards G-STRATA-1..11; gates GATE-STRATA-G0..G5. G3 is 80% coverage in 0.72–0.88; G5 is that a QP replays the estimate in ≤ 1 day.
- INFERENCE: the `Additivity` enum and support-as-a-type are directly reusable for refining. Octane, RVP, viscosity, pour point, cetane and flash are `NonAdditive{blend_rule}`. Sulfur is `MassWeighted`. The support set is cargo, tank, batch, day and pipeline batch. Geostatistics is not reused.

**Highwall §14 (geotechnics).**
- FACT, the strictest doctrine in the plan:
  - a stale instrument is `not_observable` (REF-404), never "within TARP";
  - probability of failure is reported only with an admissible reference class;
  - water is counted once;
  - the TARP automaton is three-valued, and `Indeterminate` escalates like `Triggered`;
  - time-of-failure appears only as a registered forecast.
  - GB-39 shows PoF moving 0.2% → 5.6% → 2.6% as evidence arrives.
- INFERENCE for refining: this maps to mechanical integrity, that is RBI (API 580/581), integrity operating windows and fitness-for-service (API 579). The three-valued TARP becomes an IOW exceedance automaton. A stale corrosion probe or overdue inspection is `not_observable`, never "within limits".

**Pushback §15 (planning and optimization).**
- FACT (B3 verdicts H3a–H3e):
  - three-gap `PlanCertificate` (§2.13 below);
  - a planning hierarchy with cadence separations of 12× and 4×;
  - plan churn as a KPI.
- §15.6 is the blending and destination LP:
  - objective: max Σ δ_t[Σ x_spt(NSR_sp − c_proc − c_haul) − c_mine·m − f];
  - subject to capacity, energy, deleterious-element limits, precedence, stockpile balance I_{k,t+1} = I_k + inflow − reclaim, and NAF cover;
  - NSR = Σ g·R·payable·(price − TC/RC) − penalties − royalty.
- Design choices:
  - energy additivity (H-ADD, ±8%);
  - grade-bin stockpiles with a McCormick bound (gap ≤ 1%);
  - grind modes as a convex combination;
  - two-sided blend windows L·Σx ≤ Σax ≤ U·Σx with campaign modes y and switch costs;
  - price-linked costs on the same scenario draw.
- The Lane cut-off is a seed, and the LP is the arbiter (PO-PUSH-15). AISC is never the objective; its shadow price is published.
- Schedule compliance is a BetaBinomial kernel. A plan that wins only without it is "brittle".
- Gates: GATE-PUSH-PIT1 (passed, §5.4), BLEND (HiGHS parity to 1e-7), COMP, STO, plus kills.
- INFERENCE: §15.6 is the single strongest mapping to refining. It *is* a refinery planning LP in mining clothes:
  - NSR becomes product netback;
  - deleterious limits become S, metals, TAN and N;
  - stockpile bins become tank pooling, where McCormick bounds apply to the bilinear pooling problem;
  - campaign modes become unit operating modes.

**Headframe §16 (operations twin).**
- FACT:
  - adopted H6.1c, a token-level DES of autonomous haulage on `LabRuntime` with an `EnergyEnvelope`;
  - rejected H6.1b, closed-loop control;
  - "twin of record, not of control". Outputs are `EFFECT-*` documents only.
  - OEM stacks are scored, never replaced; the Avathon platform is a partner, not a rival.
  - The time model is strict.
  - Gates GATE-HEAD-01..03; KILL-HEAD-1 at month 9.
- INFERENCE: this is the refining operations twin. The historian and DCS are read-only, APC is scored, and utilities, hydrogen and steam networks are modelled for planning, never for control.

**Freeboard §18 (tailings, water, closure).**
- FACT:
  - adopted H6.3b (`RequirementSet`, `EsCommitment`, OB-COMMIT, a three-valued OB-TARP) and H6.3d;
  - rejected H6.3a, the compliance dashboard;
  - "evidence state, never safe". Missing data is never reassurance.
  - "the lesson of past failures is workflow, not sensing";
  - GISTM is treated as a traceability engine; water balance; ARD; closure and ARO.
  - Guards G-FREE-1..11.
- INFERENCE: this becomes environment and permits for refining: permit conditions as a `RequirementSet`; flare, LDAR, wastewater and fenceline benzene as evidence states. `regulatory_compliance_claim` stays false.

**Muster §19 (workforce).**
- FACT:
  - adopted H6.4b and H6.4d; rejected a surveillance leaderboard;
  - people data is the most sensitive non-MNPI data, and individual metrics are off by default;
  - "Safety constraints are hard and never priced";
  - ICMM critical-control management with an MUE registry, where `ccv_` records drive `verified-current | verified-stale | failed | not_verified`;
  - because CCV completion is a pay metric, its *quality* is measured too, and "0 non-conformances in 300" is flagged as suspicious.
- INFERENCE: this maps to process safety (PSM elements, barrier and bow-tie management, LOPA safeguards, MOC/PSSR) and to fatigue rules (API RP 755) as hard constraints. Safeguard verification takes the CCV role.

**Helm I §22 (DecisionCards and VOI).**
- FACT (§22.2):
  - The struct is shown in §2.11 below.
  - Every card includes "do nothing" and, where relevant, "buy information first".
  - It carries flip conditions, KPI shadow prices, information options with EVSI and `VoiStatus`, monitors and kill gates.
  - It has **no authorization field**. Its headline colour is the weakest material input.
  - Retrospective cards are built as known at the decision date (G-HELM-4).
  - "A finding is not a decision": public exceptions ship as evidence-challenge packets (BD-349).
  - GB-29: EVSI $41.0M against a $9.8M test cost. The decision flips if test accuracy falls below 73%.
- As built: `fmine-decide` (16,169 lines; `bounds`, `card`). GATE-HELM-02 (VOI against closed-form EVSI) has a PASS record.
- INFERENCE: transfers unchanged.

**Helm II §23 (capital).**
- FACT:
  - NPV/IRR plus a hurdle is rejected as the rule and kept as a column; mean-CVaR is the risk layer; staged real options are adopted; Gittins is rejected.
  - **The per-share two-stage stochastic `CapitalProgram` with recourse is the decision object.**
  - It maximises E[ΔNAV/share] subject to budget, liquidity, a Rockafellar–Uryasev CVaR and KPI soft constraints with published shadow prices, solved to a ≤ 0.5% gap.
  - "The bottleneck is input validity, not compute."
  - Country regimes are a Markov chain.
  - Reference-class priors include a +14% mean overrun.
  - §23.6 is the KPI price list: "Holding AISC ≤ $X costs $Y M of E[NAV]". M-HELM-8 is a Goodhart alarm when a shadow price exceeds 5% of programme E[NAV].
  - GATE-CAP-04 is a bitemporal hindcast of ≥ 5 past approvals. GATE-CAP-05 is described in §3.
- As built: `fmine-capital` (26,262 lines, 187 tests, 2 BUDGET-AMENDs) and ~30 TOML worksheets under `tests/capital/`.
- INFERENCE: this transfers almost directly to turnaround timing, revamps, conversions and crude-slate contracts.

**Bullion §21 (accounting and metrics).**
- FACT:
  - FA (franken_accounting) is the only book of record; the ERP stays the statutory ledger.
  - Every money-moving estimate becomes a Workpaper. "Never fork FA, never build a GL."
  - The bridge is a `fa --json` subprocess plus a signed intent outbox.
  - Granularity is one summary per (site, family, month, book). Truck-, assay- and shift-level postings are prohibited.
  - Idempotency key: `fmine1:<book>:<slot_kind>:<site>:<family|step>:<period>:g<gen>`.
  - §21.6 metric engine: `aisc(rules_version, inputs)` is one function; variants are named layers. A gap it cannot decompose is a refusal (G-BULL-3). Waterfalls are LMDI.
  - KILL-1 falls at months 9 and 15.
- As built: `fmine-metrics` (33,610 lines); `fmine-metalacct`, `-acctpack` and `-fa-bridge` are absent.
- INFERENCE: refining needs this for LIFO/FIFO and LCM inventory, RIN obligations and hedges, and a margin-capture metric engine with one definition function.

**Hallmark §24 (reserves and disclosure).**
- FACT:
  - it never classifies; it records the `CompetentPersonAct`;
  - "store once, render many" by code;
  - an exact statement-to-statement waterfall;
  - B7 restated public Hallmark as "a register of filed issuer assertions" (B7 H-P0-6).
- INFERENCE: refining has no reserves. The analogue is regulatory reporting and product certification: RFS/EMTS RIN generation and retirement, LCFS, EPA fuel-quality certification, certificates of analysis. Again, record the human act and never claim compliance.

**Platform subsystems.** FACT (§0.5, plan:122–145): Bedrock (substrate), Plumb (epistemic core), Portal (import), Adit (surfaces) and Testpit (verification). The lead author is reading these sections directly. INFERENCE: all five transfer wholesale.

---

## 2. Cross-cutting mechanisms (exact names)

### 2.1 Labels and the definition of "implemented"

**Evidence labels.** FACT (§0.1): FACT, DESIGN, HYPOTHESIS, TARGET, OPEN. "A number in this plan without one of these labels is a defect."

**"Implemented".** FACT (§0.2): all seven conditions must hold.
1. The code is in its assigned crate and within budget.
2. `CONTRACT.md` has all ten sections: purpose, inputs, outputs, invariants, refusals, determinism class, evidence class of outputs, validity domain, oracles, known gaps.
3. Known-answer tests pass against a pinned oracle that was never regenerated from the candidate.
4. Outputs are Claims.
5. A LabRuntime test exists for every protocol.
6. It is reachable from the robot CLI with an NDJSON schema.
7. A gate PASS is recorded with measured values.

### 2.2 ID scheme

FACT (§0.3):
- Prefixes: GOAL-, NONGOAL-, NS-, BET-, INV-, PO-, NL-, G-, GATE-, INT-, KILL-, ADR-, FMT-, FMINE-REF-nnn, RISK-, OPEN-, OB-, DEC-, EFFECT-, SLO-, COST-, FD-, WP-, M, BD-, GATE-DATA-, GB-, E###, CELL-, BUDGET-AMEND-, REFCLASS-, HYP-.
- IDs are never renumbered. Retired IDs are tombstoned (for example GB-06; Appendix D.2).

### 2.3 Hard-false flags

FACT (§0.4, INV-002, FMT-ENV-1 §30.1):
- The flags are `reserve_disclosure_claim`, `execution_authorized`, `geotechnical_signoff` and `regulatory_compliance_claim`.
- The envelope type has no setter for them.
- A golden test checks every schema.

### 2.4 Epistemics

**Evidence classes.** FACT (§7.1):
- Measured, Derived, ModelledCalibrated, ModelledUncalibrated, Elicited, Transferred{aoa}, Assumed, Assertion.
- Each maps to an `fs_evidence::Color`.
- UI wording separates "Measured (instrument)" from the JORC term "Measured".

**Knowledge states.** FACT (§7.2):
- known, estimated, unknown, conflicted, stale, not_observable, redacted, indeterminate, not_applicable.
- Renderers show the state instead of a number (G-EXEC).

**No-laundering rules.** FACT (§7.3):
- NL-1: colour composition never exceeds the weakest input.
- NL-2: class order Measured > Derived > ModelledCalibrated > {MU, Transferred, Elicited} > Assumed > Assertion.
- NL-3: attestation changes `authority`, never the class.
- NL-4: calibration is not inherited.
- NL-5: knowledge states never upgrade under conjunction.
- NL-6: refusals are absorbing unless a declared fallback exists.
- NL-7: MNPI ∨ public = MNPI.
- NL-8: calibration_score = 1 − min(1, max(|cov80 − 0.8|/0.2, KS_PIT)).

### 2.5 The Claim

FACT (§8.1, crate `fmine-claim`). Fields:
- `id`: BLAKE3 of the canonical body.
- `subject`, `quantity`, `unit`.
- `support`: spatial × temporal.
- `additivity`.
- `repr`: Closed, Ensemble, Quantiles, Interval{Enclosure | Credible | Conformal | Manski}, Category, Projected{value, policy, of}, Refused.
- `epistemic`: KnownKnown, KnownUnknown(Aleatory | Parametric | Structural), UnmodelledBudget.
- `evidence`.
- `color`: computed, never set by the caller.
- `state`.
- `calibration`: Calibrated{record, n, cov80}, Uncalibrated, Miscalibrated{bias, inflation}, NotCalibratable.
- `uu` (`UuTerm`): ReferenceClass{epsilon, shape, refclass}, CatchAll{set, floor, refclass}, FlipMargin{flips, probability: NotStated}, NotDecisionRelevant.
- `validity`.
- `provenance`: a DAG.
- `confidentiality`: Public < Internal < Venture(V) < Mnpi(Wall). FACT (`docs/delivery/DECISION-bd-lf4q*`): later changed to a product lattice.
- `authority`: Computed, Elicited, Attested.
- `forecast`: `Option<ForecastRegistration>`.
- `time`: `QuadTemporalStamp` (physical_valid_time, collection_time, availability_time, record_time).
- `supersedes`.

**Lookahead guard.** FACT (INV-016, plan:616; G-TIME-2): no hindcast, forecast or backtest may condition on an observation with `availability_time > t_dec`. INFERENCE: refining needs exactly this for lab results, which arrive hours after sampling.

### 2.6 Guards

FACT (§8.3): G-UU, G-EXEC, G-DISC, G-MNPI, G-ABS, G-AOA, G-SUPPORT, G-CONS, plus a per-subsystem G-XXX-n series.

### 2.7 Refusals and exit codes

**Refusal codes.** FACT (§8.4; `registries/refusals.toml`, 33 entries): each refusal is a typed value {code, what, fix}.

| Family | Codes |
|---|---|
| 1xx domain law | 101 conservation; 102 support mismatch; 103 non-additive average; 104 non-identifiable attribution; 105 basis mismatch; 106 CRS; 107 undeclared unit/basis/tz; 108 assay lookahead; 109 outside physical domain (code) |
| 2xx evidence | 201 no claim in domain; 202 not observable; 203 outside AOA; 204 unbudgeted unknowns; 205 calibration required |
| 3xx authorization | 301 MNPI wall; 302 venture wall; 303 residency; 304 missing human authority token |
| 4xx safety-semantic | 401 reactive ground → no ANFO plan; 402 unknown PAG → no NAF dump; 403 moisture vs TML → no shipment release; 404 stale TSF instruments → no "within TARP" |
| 5xx integration | 501 FA refusal relayed; 502 stale anchor; 503 sibling unavailable, fallback engaged; 504 uncured fill; 505 and 506 (in code: digest tamper; schema/unknown table) |

**Exit codes.** FACT (§30.1):
- 0 for success, then 2–9. Exit 1 is never emitted.
- 3: domain law. 6: conflict. 7: safety or authorization. 8: verification. 9: indeterminate.
- Families map as 1xx/2xx → 3, 3xx/4xx → 7, 5xx → 8 or 6.
- The registry is the single source. FACT (Appendix K.2): before it was made the single source, codes agreed in only 4 of 25 places.

### 2.8 Robot envelope FMT-ENV-1

FACT (§30.1):
```json
{"v":1,"event":"<schema-id>","node":"<node_id>","anchor":{"<cell>":<seq>},
 "data":{},"certificate":"<digest or null>",
 "flags":{"reserve_disclosure_claim":false,"execution_authorized":false,
          "geotechnical_signoff":false,"regulatory_compliance_claim":false},
 "warnings":[],"next_actions":[{"command":"…","why":"…"}]}
```

### 2.9 Forecasts, scoring and feedback

**Register before resolve.** FACT (§10.1, INV-008):
- `record_time < outcome.valid_time`.
- Each registration stores the full distribution, scoring rule, resolution source, horizon, segment (model × domain × horizon × site) and author: a model, a person or `agent:model@version`.
- The ledger is append-only and hash-chained, with bitemporal replay.
- Technical-report assumptions become scoreable frozen forecasts.

**Scoring.** FACT (§10.2):
- CRPS with PIT and coverage at 50/80/95.
- Brier, and a log score floored at p_min.
- Point-process log score; interval score.
- `fs_eproc::PairwiseRace` for racing models; Cooke's classical model for experts.

**Feedback.** FACT (§10.3):
- log(actual/forecast) ~ N(μ_f + u_site, σ_f²), with an inflation factor κ_f.
- Corrections are published as visible `Correction` claims.

**UU→KU automaton.** FACT (§10.5):
- States: Armed → InvestigationOpen → {HypothesisAdded | Recalibrated | DataDefect | FalseAlarmLogged} → Rearmed.
- "There is never a silent retrain."
- Agents open `InvestigationCase`s; humans close them.

**Plumb gates.** FACT (§10.8):
- GATE-PLUMB-E1..E5.
- KILL-PLUMB-5: if executives reject the epistemic map, fall back to a three-field card (range · evidence class · flip margin).
- KILL-PLUMB-6: monitor false-alarm budget.

**As built.** FACT: `fmine-calib` (32,156 lines, 302 tests; modules `cohort`, `guidance_scores`, `ledger`, `record`, `scoring`, `spatial`). BD-047, BD-048, BD-049 and BD-051 are closed, and `forecasts/fy2026/` holds `rules.toml` with RFC 3161 `.tsr` proofs from two TSAs. INFERENCE: this is the most mature subsystem relative to its plan.

### 2.10 Shared randomness

FACT (§9.5, §23.4):
- Keyed Philox streams give common random numbers across models.
- `ScenarioIndex = {market, inflation, country, geology, execution, climate}`. Every cashflow ensemble is keyed by it, so price-linked costs and revenues share draws.

### 2.11 DecisionCard

FACT (§22.2):
```rust
pub struct DecisionCard { pub id: DecisionId, pub question: String, pub owner: RoleRef, pub as_known_at: AnchorRef,
    pub alternatives: Vec<AltStats>, /* always includes "do nothing" and, where relevant, "buy information first" */
    pub loss: LossMatrixRef, pub flips: Vec<FlipCondition>, pub kpi_prices: Vec<ShadowPrice>,
    pub info_options: Vec<InformationOption>, pub uu: UuTerm, pub monitors: Vec<MonitorSpec>, pub kill_gates: Vec<KillGateSpec>,
    pub registered_forecasts: Vec<ForecastId>, pub color: Color, pub signoffs: Vec<SignoffRequirement>, pub refusals: Vec<Refusal> }
pub struct AltStats { alt, mean: Money, p10_p50_p90: [Money;3], cvar: Option<(f64,Money)>, regret_mean_max: (Money,Money), selection_freq: Option<f64>, evidence }
pub struct FlipCondition { input: ClaimRef, threshold: Quantity, direction: Dir, p_flip: Option<f64>, new_choice: AltId }
pub struct InformationOption { action, cost: Money, delay, evsi: Estimate<Money>, status: VoiStatus /* Positive|Negative|Indeterminate{se} */, flips_if }
```
- It is built over asupersync `franken_decision`: `LossMatrix`, `Posterior`, `FallbackPolicy`, `DecisionContract`, `DecisionAuditEntry`, `evaluate`.
- Guards G-HELM-1..7. GATE-HELM-01: two retrospective cards, at least one judged decision-changing by an executive panel.

### 2.12 CapitalProgram and KPI prices

FACT (§23.2–§23.6):
- `CapitalCandidate{kind, stages: Vec<StageGate>, entity, cashflows: CashflowEnsemble, kpis, tier_one, adjustments: Vec<ReferenceClassAdjustment>, evidence}`.
- `StageGate{cost, reveals, recourse, approvals: Vec<PermitGate>}`.
- `CapitalEntityGraph` handles JV waterfalls.
- `CapitalProgram{entity_graph, candidates, budget, liquidity_floor, cvar, kpis, objective: PerShareNav}`.
- KPIs are soft constraints with published shadow prices. Safety constraints are hard and never priced. rTSR is excluded from optimization.

### 2.13 Three-gap PlanCertificate

FACT (§15.2):
- reported − true = optimization gap (verified dual bound) + sampling gap (SAA CI) + calibration gap (synthetic truth first, then reconciliation history).
- `PlanCertificate{plan, model, opt_set, primal, bound: Option<CertifiedBound>, opt_gap, saa, vss: Option<VssCertificate>, execution, calibration, color, refusals}`.
- `BoundKind`: ClosureExact, BzLpRelaxation, Lagrangian, PdlpDualRepair, SaaStatistical.
- The `VssCertificate` constructor refuses `eval_set == opt_set`.
- G-PUSH-3: a gap above 5% bans the word "optimal".
- INFERENCE: this is directly applicable to refinery LP and scheduling outputs, and is a strong differentiator against incumbent LP tools, which report a single optimum.

### 2.14 Authority and effects

FACT (§31.3):
- A `HumanAuthorityToken` is a first-party macaroon minted by a named human through a strongly authenticated interactive step.
- Its caveats are {effect_digest, site, expires ≤ 15 min, single-use nonce}.
- The mint verb is admin-only and never exposed through MCP, so agents cannot mint. Some effects need dual attestation.
- Effects are `EFFECT-*` documents: prepared, never actuated.
- INV-011: no write path into ISA-95 levels 0–2.

### 2.15 Confidentiality walls

FACT (§31.1):
- Embargo states: `Embargoed{wall, since} → Released{public_ref, at}`.
- A `mnpi_wall` macaroon caveat. There is no global index over embargoed data.
- An `AccessEvent` insider log. Exports refuse with exit 7.
- Site code lives in a private overlay, and no public-lane author holds private access.
- Forecasts are hashed, pushed and RFC 3161-timestamped before the issuer releases results.
- For issuer data, only locators, URLs and sha256 digests are committed. No workbook bytes enter git (BD-339).

### 2.16 Agents

FACT (§30.4):
- Agents read and cite Claims.
- Agent outputs enter quarantine cell `CELL-QUAR` as `AgentUpload` with status `REVIEW_REQUIRED`.
- Only `prepare_*` verbs are open to agents.
- Agent forecasts are registered and scored with the agent as author, and trust is earned by track record.
- Walls bind agents. Imported text is data, not instructions.
- GATE-ROBOT-01: a fresh agent, given only `robot-docs`, completes 20 tasks with ≥ 18 correct, 0 authority writes and 0 wall breaches. FACT: BD-125 is still open.

### 2.17 Budgets, layers and xtask

**Layers.** FACT (§28.3–§28.5):
- 59 crates in 7 layers: S0, S1, K, E, V, U, T.
- K kernels are pure under `Cx<cap::None>`. E engines have no IO and no clock.

**Budget protocol.** FACT:
- `registries/loc_budget.toml` holds {planned, ceiling = 1.15×, charter} per crate.
- `xtask loc` runs on every commit.
- At 80% doctor warns. At 100% a `BUDGET-AMEND-nnn` record is required.
- At the ceiling CI blocks merges, except deletions, test fixes and net-≤ 0 refactors.
- If the programme total exceeds its ceiling, new crates are frozen.
- `xtask check-scope` stops scope being smuggled into another crate.

**xtask checks.** FACT: check-layers, -deps, -caps, -lifts, -scope, -claims (no bare f64 in K/E signatures), -det and -beads.

**Banned dependencies.** FACT: tokio, arrow, polars, petgraph, rusqlite and C solvers.

**Registry totals.** FACT (`registries/loc_budget.toml`):
- 60 rows (59 crates plus the gated `fmine-simbridge`).
- Planned 1,192k, ceiling 1,371k.
- Phase A 35 crates / 674k; B 18 / 397k; C 6 / 121k.
- INFERENCE: phase A is higher than the plan text's 615k because of 17 BUDGET-AMENDs.

### 2.18 Gates and decisions

**Gate rules.** FACT (§34):
- A gate passes only with a recorded measurement.
- A ✖ kill names its fallback in advance and is never quietly re-scoped.

**INT admission gates.** FACT (§34.2):
- INT-AS-001 (nine criteria, split into 001a and 001b), AS-SEC-001, ATP-001, FA-001, FSQL-001, FGDB, FSEARCH, FNX, FMCP, FTUI, FMD, FMERM, FSIM, NUM-001.
- An INT record is valid only if it cites a tracked Cargo.lock that contains the foundation, plus `cargo-deny` output. Otherwise it reads NOT_APPLICABLE or PENDING.

**Data gates.** FACT (§34.4):
- GATE-DATA-01 (agreement, month 4) through -06.
- "The best model without data access is a demo."

**Programme gate.** FACT (§34.5): at month 12 there must be an executive-recognised use, meaning a number or card cited in meeting minutes. Otherwise the programme is re-scoped.

**OPEN decision rule.** FACT (§36.1): every OPEN item has an owner, a deadline, a fail-closed default and the deciding evidence. "Nothing is decided by silence."

**ADRs.** FACT (`docs/adr/`): ADR-REFUSALS-01 and ADR-RNG-01. DESIGN statements change only by ADR.

### 2.19 The four claims

FACT (§33.1): Parity, Known answers, Reconciliation, Performance are never conflated, and each gate names exactly one.

### 2.20 Oracles and fixtures

FACT (§33.2):
- Oracles are pinned, separate and never regenerated from the candidate. Regenerating one needs a bead, a reason and a non-author reviewer (GATE-ORACLE-01).
- A fixture capture record holds {oracle, version, platform, inputs digest, outputs digest, command, captured_by, date, licence}.
- FACT (`fixtures/*/…capture.toml`): every fixture directory has one.
- `fmine-verify` is an offline, std-only verifier with a 12k budget. It checks certificate chains, MMR proofs, CAS roots and BitwisePortable regeneration.

---

## 3. Is there a gym or simulation environment?

### 3.1 Verdict

INFERENCE, high confidence:
- FrankenMining has **no agent gym** in the RL sense. Nothing gives an agent an observation, an action space, a transition model and a reward, and then ranks agents over episodes.
- Its "simulation" is **synthetic truth for verifying estimators**. Sealed worlds with known biases test whether FrankenMining's own inference recovers truth with honest coverage.
- Agents are scored only as **forecasters**, through the calibration ledger, and as **tool users** (GATE-ROBOT-01).

### 3.2 What exists in code

FACT (`crates/fmine-gen/src/lib.rs` header): "Synthetic-truth world generator and sealed scoring harness (BD-127, plan §33.3, GATE-GEN-01)". Modules: `biases`, `cu_au_world`, `det_families`, `dispatch`, `drillholes`, `fa_book`, `geology`, `harness`, `junior`, `metamorphic`, `mill_balance`, `origin_coverage`, `pilot_card`, `pilot_power`, `plant_twin`, `review`, `sbc`, `seal`, `worlds`. 15,065 lines; 75 tests plus 893 integration-test lines.

**Sealing.** FACT (`seal.rs`):
- `SealedTruth<T>` has a private payload and opens only with a `SealKey` minted by `ScoringHarness`.
- Two `compile_fail` doctests enforce this: E0616 (reading the field) and E0451 (forging the key).
- `SealKey::mint = blake3("FMINE-SEAL-V1:" ‖ seed_root LE ‖ harness_tag)`. The key commitment is sha256, and `Debug` is redacted.

**Scoring harness.** FACT (`harness.rs:22-230`):
- An engine under test submits an `OpenPitAuPrediction`: estimated resource and sampler bias factors, plus one `IntervalPrediction{period_index, point_estimate, lower_80, upper_80}` per period.
- `score_open_pit_au` opens the seal and returns a `ScoreCard` with:
  - `truth_commitment`;
  - `periods_scored` and `covered_80`;
  - `empirical_coverage_80`;
  - `relative_rmse`;
  - the absolute error of each recovered bias factor.
- For a `WorldCondition::IdentifiabilityProbe` world, any attempt to separate the confounded biases fails with `NonIdentifiableProbe` (REF-104). In other words, **the correct answer to some worlds is a refusal.**

**Other generators.** FACT:
- `generate_cu_au_flotation`, `generate_mill_balance` and `generate_open_pit_au_geology`, with matching `open_*_truth`.
- `worlds.rs`: `MisspecKind`, `WorldCondition` and `BiasVector`.
- `biases.rs`: `BiasRegistry` from `registries/biases.toml`, with `check_pair_identifiable` and `apply_seeded_biases`.
- `sbc.rs`: simulation-based calibration (`run_sbc`, `clopper_pearson_interval`, `chi_square_sf`) with conjugate controls (NormalNormal, GammaPoisson, BetaBinomial).

**World catalogue in the plan.** FACT (§33.3):
- Six worlds: open-pit Au; Cu–Au flotation; underground stoping; heap leach; synthetic district; synthetic company (several sites, ventures, walls and an FA book, plan:7219).
- Control conditions must show false alarms ≤ α and sharpness loss < 10%.
- Misspecification variants: wrong variogram, wrong domain boundary, out-of-model fault, non-stationary grade, biased capex process.
- Identifiability probes must return REF-104.

**Build status.** FACT (beads):
- BD-127..BD-131, BD-133 and BD-144 are closed.
- BD-135 (multi-site company with walls) is open.
- GATE-GEN-01 is not among the PASS records (§5.4).

### 3.3 How agents and models are scored

FACT:
- **As forecasters.** Calibration is reported per author, segment and family (§10.1, §30.4, plan:6828). Scores are CRPS, log, Brier and interval scores, with coverage at 50/80/95 (§10.2). Trust, such as triage ordering, is earned by track record.
- **As tool users.** GATE-ROBOT-01 (plan:6866) is not yet run. The duel's CC-13 "sealed-answer agent benchmark" was folded into it (duel report, score matrix).
- **As decision-makers.** Retrospective DecisionCards are built "as known at" the decision date (G-HELM-4). BD-344 adds a temporal-cone check over every ancestor, so that leakage through fitted parameters, exclusion lists or decks is caught.
- **As reviewers.** BD-357's *salted review* plants sealed, consented errors into internal review packets. It measures whether sign-off catches them and reports the catch rate with a Clopper–Pearson bound.

### 3.4 Closest analogues to policy evaluation

FACT:
- **GATE-CAP-05** (plan:5284): "Synthetic exploration district: 50 synthetic decades comparing static NPV rank, Gittins heuristic, Thompson, knowledge gradient and staged-option policies on discoveries and NAV per $". This is the only place the plan ranks *policies* in a simulated environment. Planned for M4, not built.
- **Headframe DES** (§16): a deterministic token-level DES on `LabRuntime`, used for what-if analysis, not for agent training.
- **Hindcasts:**
  - §11.6;
  - GATE-TOUCH-05;
  - GATE-CAP-04;
  - GATE-PUSH-COMP (a schedule-compliance hindcast of ≥ 24 months with coverage in [0.70, 0.90]);
  - BD-161, a rolling-origin hindcast tool, still open.
- **Policy search** H3e (§15.1, plan:2238): CMA-ES over a frozen geometric skeleton for cut-off, reclaim and blend-target policies. It is an optimizer, not an agent benchmark.

### 3.5 Implications for the refining gym (INFERENCE)

| Gym need | Reuse from FrankenMining | Build new |
|---|---|---|
| Ground truth that agents cannot see | `SealedTruth<T>` / `SealKey` / `ScoringHarness` pattern, with compile-fail tests | Refinery worlds (crude slate, unit yields, catalyst decay, tank farm, market) |
| Seeded faults with known answers | `BiasRegistry`, `check_pair_identifiable`, identifiability probes that must refuse | Meter bias, lab bias, fouling, catalyst deactivation, leaks |
| Calibration of the platform's own estimators | SBC harness, Clopper–Pearson, stated gate power | — |
| Scoring agents' forecasts | Calibration ledger with `agent:model@version` authorship | — |
| Scoring agents' *decisions* | DecisionCard regret fields (`regret_mean_max`), as-known-at replay, temporal-cone check | Episode loop, action space (`prepare_*` effects as actions), reward = realised margin minus safety, environmental and Goodhart penalties; leaderboard with CIs |
| Common random numbers across agents | Keyed Philox streams and `ScenarioIndex` (§9.5, §23.4) | Market, crude-quality, outage and weather scenario keys |
| Safety | Hard-false flags; no actuation; `HumanAuthorityToken` | A rule that a gym action never maps to a real effect without a token |
| Anti-Goodhart | KPI shadow prices, M-HELM-8, CCV quality checks, salted review | Reward-hacking probes in the gym |

---

## 4. Delivery

### 4.1 Wedge selection

FACT (§37.1, from B5). Seven wedges were tested:

| Hypothesis | Verdict |
|---|---|
| H-a exploration | Deferred, not rejected; second wedge at M4 |
| H-b system of record | Rejected; kept as assurance |
| H-c full twin | Rejected for 24 months |
| H-d evidence spine | Mandatory but narrowed |
| H-e DecisionCards | Adopted as the delivery format |
| **H-f Guidance & Reserve Assurance** | **Recommended**: a read-only overlay |
| H-g TSF/CCV | Deferred to M5 |

- It is the only option useful with **no data** (public lane plus synthetic truth) and decisive with **some data** (one site).
- "Software does not *move* AISC. It moves the accuracy, timeliness and attribution of AISC."

**GB-38.** FACT (§37.2):
- EV(h) = p·V(h|S1) + (1 − p)·V(h|S2) − λ·T(h).
- H-f scores 3.5/5.5/7.5 at p = 0/0.5/1, against at most 2.0/2.5/3.0 for the alternatives.
- "H-f dominates at every p… That makes the dominant uncertainty (data access) irrelevant to *which* wedge to start."

INFERENCE: refining should run the same exercise. Candidate wedges:
- a balance and yield-accounting assurance overlay (the Touchstone analogue);
- an LP-parity-plus-certificate overlay on the existing planning model;
- a public-lane mirror of refiners' disclosed throughput, capture and opex;
- crude-purchase DecisionCards.
The public lane exists for refiners too (10-K/10-Q utilisation and capture, EIA data), which makes a no-data M0 possible.

### 4.2 The ladder M0–M6

FACT (§37.3). Each rung has an artifact, TARGET acceptance, a kill and a fallback. M0 keeps absolute dates because its deadlines are the issuer's release dates. Steps that need the company's people or data count months from engagement start.

| M | Months | Artifact | Acceptance (TARGET) | Kill → fallback |
|---|---|---|---|---|
| M0 Public Mirror + Spine | 0–3 | `fmine assure public --issuer barrick`: per-site metrics with a cell-level citation for every number (`<file-period>:<Sheet>!<Cell>` + sha256 + filed page); cut-off reproduction; metric-definition registry v1; discrepancy register with evidence-challenge packets; live-dependency proof and reproduction kit (no workbook bytes in git); FY2026 forecast record with 80% intervals flagged `uncalibrated`, externally time-stamped by 31 Dec 2026; evidence spine; security pack | GATE-BULL-01 in three parts: extraction fidelity 100% of a named denominator against an independent read; identity accounting with every instance in one of five cited states; issuer consistency per identity family; plus live-dependency proof, byte-identical reruns, zero uncited numbers, company-level figures matching filed pages | Blind-file fidelity < 80% or reviewers say "nothing new" → public engine becomes fixtures; weight shifts to M1 and an early M4 |
| M1 Synthetic truth + reconciliation known answers | 3–6 | Generator; reconciliation engine; calibration ledger v1; FY2026 forecasts scored "whatever they show", with Clopper–Pearson; two retrospective cards with temporal-cone certificates; K.5 public capabilities | GATE-TOUCH-01/02 (≥ 200 replicates, 85–95% coverage; REF-104 on non-identifiable pairs); STORE-01, SYNC-01, DET-01, ROBOT-01, WALL-01 | Coverage outside 80–97% after one fix cycle → no site proposal on reconciliation; lead with the metric engine |
| M2 Site Assurance Pilot (shadow) | engagement months 6–12 | On-prem single binary over read-only snapshots; parity with the site's own pack; reconciliation posterior and attribution; AISC waterfall classed controllable / price-linked / structural; hindcast; two forward quarters pre-registered inside the tenancy; Site Assurance DecisionCard; read-only agent slice | Parity (TOUCH-03); ≥ 1 attested material finding (TOUCH-04); hindcast; no data egress, verified by the client's IT; pack time −50% or the site co-signs | No data by month 7 → M2′ (parent-level public assurance plus exploration hindcast); a null → one second site; a second null → H-f falsified |
| Programme gate | 12 | §34.5 | An executive-recognised use cited in minutes | Re-scope |
| M3 Group metric + reserve assurance + FA bridge | 12–18 | Certified AISC/AIC/C1 engine on SAP extracts; reserves register; data-verification index; FA draft book | 3 years of reserve statements reproduced; auditor replays the AISC certificate offline; FA dry-run or blocker list | KILL-1 → local certified ledger, FA as draft adapter |
| M4 Exploration and capital (second wedge) | 15–24 | Nevada district model plus USGS parity; temporal hindcast; deal cards | Parity on a published tract; hindcast PR-AUC with CIs; one live deal evaluated *before* the decision | Ship parity and deal engine without ML lift claims |
| M5 Multi-site + TSF evidence state | 24–30 | 3–5 sites; group calibration ledger; GISTM map; TARP and CCV | ≥ 3 sites use it as pack of record; calibration over ≥ 24 site-quarters; **no safety claim** | < 2 sites adopt in 6 months → freeze as audit tool |
| M6 Planning under calibrated uncertainty + twin of record | 30–36 | Stochastic LOM calibrated by M2–M5 reconciliation; VSS on the site's plan; read-only twin-of-record API | Pit limits equal MineLib optima exactly; VSS with CIs; one external agent consumes certificates | Optimizer differs from oracle → keep the vendor optimizer as oracle |

FACT (§37.3, M0): the human-dependency calendar lists each external dependency by *role* with a commit-by date and a private-register id, with "no personal names in this repository". A missed date is logged as a gate event.

### 4.3 Dependency firewall

FACT (§37.4): "**No milestone's executive deliverable may be blocked by a sibling repo.** A sibling capability enters only behind an adapter with a working local fallback."

| Milestone | frankensim | FA | fgdb | Lifted / consumed |
|---|---|---|---|---|
| M0–M2 | **None** | **None**: a local exact ledger with FA-compatible ids and idempotency keys | None (fsqlite projections) | fs-evidence, fs-eproc, fs-robust, fs-rand, fs-sparse; franken-evidence/decision; fsci, fp |
| M3 | None | `fa --json` on a draft book, summaries only; local fallback | Optional (KILL-2) | + fs-voi |
| M4 | None | — | Optional | + SPDE/GMRF on lifted fs-sparse; fj for NUTS |
| M5–M6 | Lifted crates; `fmine-simbridge` only after RECONV | CloseRun if live | If spatial needs are met | + fs-uq/fs-assimilate patterns |

FACT (R1, `planning/research/R1_frankensim_survey.md` §0): FrankenSim had about 10,060 commits, 3,007 in October 2026 alone, 3,769 dirty paths and no protocol for external downstream domains. The precedent is to *lift files with provenance headers*, not to take a Cargo dependency.

FACT (Cargo.lock): it contains **no asupersync or franken-suite package**. `INT-AS-001a` is `NOT_APPLICABLE` (`docs/delivery/`). The workspace runs on lifted code and std.

INFERENCE: this matters for FrankenOilRefining. The brief says it is "built on asupersync, the franken suite and FrankenSim". FrankenMining shows that a firewall plus lifting can mean that, a month in, none of those are real dependencies. Decide deliberately which ones must be real Cargo dependencies by which milestone, and give each an INT gate that cites the lockfile.

### 4.4 Work packages

FACT (§38): the "Depends on" column is generated from the bead graph by transitive reduction, so it cannot drift from §39.

| WP | Name | Milestone | Key gates |
|---|---|---|---|
| WP-00 | Workspace and discipline (`xtask`, registries, CI) | Commit 1 | GATE-LAYERS-00, GATE-BUDGET, GATE-ORACLE-01, INT-AS-001 |
| WP-01 | S0 substrate | M0 | PO-UNIT/CRS/TIME |
| WP-02 | Plumb core and DecisionCards | M0–M1 | GATE-PLUMB-E1/E2, HELM-01/02 |
| WP-03 | Public lane and metrics | M0–M1 | GATE-BULL-01, HALL-01, ROBOT-01, KILL-PLUMB-5 |
| WP-04 | Bedrock authority | M0–M1 | PO-BED-*, INT-AS-SEC-001 |
| WP-05 | Sync and lab | M1 | GATE-SYNC-01, INT-ATP-001 |
| WP-06 | Surfaces and projections | M0–M1 | INT-FSQL/FMD/FMERM/FSEARCH/FGDB |
| WP-07 | Testpit | M0–M1 | GATE-GEN-01, DET-01, E2E-01, STORE-01, WALL-01, PLUMB-E3 |
| WP-08 | Touchstone | M1–M2 | GATE-TOUCH-01…06, KILL-PLUMB-6 |
| WP-09 | Corebox import | M2 | GATE-CORE-01/02 |
| WP-10 | Crucible balance slice | M2 | GATE-CRUC-01/02 |
| WP-11 | Portal importers | M1–M2 | GATE-PORT-01/02, BM-01 |
| WP-12 | Site pilot | M2 | GATE-DATA-01…03, SEC-01, TOUCH-03/04, BULL-03 |
| WP-13 | Bullion and Hallmark | M3 | INT-FA-001, BULL-02, HALL-03 … |
| WP-14 | Helm capital | M3–M4 | GATE-CAP-01…05 |
| WP-15 | Lodestar | M4 | GATE-LODE-P1…P6 |
| WP-16 | Strata | M3–M5 | GATE-STRATA-G0…G5 |
| WP-17 | Multi-site operations (telemetry, MCP, TUI) | M5 | GATE-INGEST-01, SYNC-02, INT-FMCP/FTUI |
| WP-18 | Freeboard, Highwall, Muster | M5 | GATE-FREE/HIGH/MUST-*, DATA-05 |
| WP-19 | Pushback | M4–M6 | GATE-PUSH-*, KILL-PUSH-*, INT-FNX-001 |
| WP-20 | Headframe twin of record | M6 | GATE-HEAD-01…03, DATA-04 |

### 4.5 How the beads are written

**Plan side.** FACT (§39):
- 357 beads, 589 edges, 0 cycles.
- Roots: BD-001, BD-321, BD-323, BD-328.
- The longest chain has 29 beads: BD-001→002→008→015→016→023→037→038→040→041→042→061→065→071→072→074→075→199→200→204→205→206→207→210→211→212→246→247→301.
- ID ranges:
  - BD-001..256: original;
  - 257–270: audit;
  - 271–307: corpus;
  - 308: INT-NUM-001;
  - 309–320: concurrent revision;
  - 321–337: round 7;
  - 338–357: duel and B7.
- Each plan row is `| BD-nnn | Title | Depends on | Done when |`, and "Done when" is one checkable sentence. Examples, verbatim from §39:
  - "| BD-001 | Workspace skeleton: Cargo workspace, `rust-toolchain.toml` (nightly-2026-08-31), `franken-stack.lock`, `[patch.crates-io]` for one asupersync | — | `cargo check` green on the empty workspace |"
  - "| BD-150 | Gross-error tests with stated power | BD-149 | Power curves match theory |"
  - "| BD-158 | GATE-TOUCH-02: ≥ 200 replicates, coverage 85–95% | BD-153, BD-130, BD-144 | Gate record PASS |"

**Bead rules.** FACT (§39 rules; AGENTS.md; `.beads/policy.yaml`):
- A bead closes only with its own cited evidence.
- It never closes over an open blocker.
- Every implementation bead carries unit tests plus an e2e script with structured logs.
- A BUDGET-AMEND comes first if a bead would exceed its crate budget.
- Close reasons must match `\b(test|record|ci|decision|commit):\S+`, be at least 20 characters, and include typed references: `test:<crate>::<path>::<fn>`, `record:`, `ci:<run>@<sha7>`, `decision:`, `commit:`.
- `allow_bypass: false`. `xtask check-beads` in CI is authoritative, and `--force` is never used.

**Tracker side.** FACT (`.beads/issues.jsonl`, 623 rows):
- Status: closed 374, open 190, in progress 59.
- Type: task 464, feature 86, epic 40, bug 29, chore 4.
- 1,044 dependency records.
- Plan beads 1–320 keep ids `bd-001`…`bd-320`. Later ones use hash ids (`bd-chwo`) with `external_ref: "plan:BD-336"`.
- The title format is `BD-nnn [WP-nn]: …`.
- The description template for original plan beads is:
  ```
  Work Package: WP-nn (Name)
  Plan Bead: BD-nnn
  Specification: …§39 (WP-nn)
  Depends on: …
  Acceptance Criteria (Done when): …
  ```
- Round-7 and later beads are far richer:
  - "Dependencies as researched (date, HEAD)";
  - type and priority rationale;
  - background with evidence ids;
  - a separate `acceptance_criteria` field with numbered, test-named criteria;
  - labels.

**Five bead entries.** Verbatim from `.beads/issues.jsonl`, except as follows:
- the owner's username is replaced with `<owner>`;
- bookkeeping fields (`source_repo`, `compaction_level`, `original_size`, dependency `metadata`/`thread_id`) are dropped;
- descriptions over ~900 characters are cut, with the cut marked.

1. A minimal plan bead, closed with typed evidence:
```json
{"id":"bd-133","title":"BD-133 [WP-07]: Mill sampler and metallurgical balance generator","description":"Work Package: WP-07 (Testpit)\nPlan Bead: BD-133\nSpecification: COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md §39 (WP-07)\nDepends on: BD-129\nAcceptance Criteria (Done when): Determinism tests","status":"closed","priority":1,"issue_type":"task","created_at":"2026-10-29T16:45:00Z","created_by":"<owner>","closed_at":"2026-11-22T00:09:06.235667Z","close_reason":"test:fmine-gen::mill_balance::tests::test_mill_sampler_and_metallurgical_balance_generator_determinism record:crates/fmine-gen/src/mill_balance.rs commit:4f6e5f3 (solo RCH verified on vmi1227854/ovh-b; sealed two-product & mass-conserving mill balance + biased sampler replay verified; CI not run)","dependencies":[{"issue_id":"bd-133","depends_on_id":"bd-129","type":"blocks"}],"comments":[{"text":"Polish round 4: raised from P2 to P1 with bd-127 to bd-130 (see bd-127's comment). BD-356.S1 waits on this generator directly.\n"}]}
```
2. A minimal plan bead, still open, with a "power" acceptance:
```json
{"id":"bd-150","title":"BD-150 [WP-08]: Gross-error tests with stated power","description":"Work Package: WP-08 (Touchstone)\nPlan Bead: BD-150\nSpecification: COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md §39 (WP-08)\nDepends on: BD-149\nAcceptance Criteria (Done when): Power curves match theory","status":"open","priority":2,"issue_type":"task","created_at":"2026-10-29T16:45:00Z","created_by":"<owner>","updated_at":"2026-10-29T16:45:00Z","dependencies":[{"issue_id":"bd-150","depends_on_id":"bd-149","type":"blocks"}]}
```
3. A plan bead that was reopened by audit and closed again with new evidence. Its notes and comments show the reopen trail:
```json
{"id":"bd-047","title":"BD-047 [WP-02]: Forecast registration: freeze and hash before resolution (INV-008)","description":"Work Package: WP-02 (Plumb core)\nPlan Bead: BD-047\nSpecification: COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md §39 (WP-02)\nDepends on: BD-040, BD-028\nAcceptance Criteria (Done when): Late registration refused","notes":"DESIGN: the durable FJR1 adapter and live CLI stamp admissions under the retained journal lock, require predecessor head pins for writes, reject caller authority times and late registration, and retain frozen cohorts and outcome revisions. … FACT: test:xtask::forecast_journal_report::saved_reports_reopen_without_clock_or_mutation; … […truncated]","status":"closed","priority":1,"closed_at":"2026-11-23T07:54:55.613969Z","close_reason":"test:xtask::forecast_live::quiet_journals_cannot_admit_late_forecasts_freezes_or_caller_backdates test:xtask::forecast_live::clock_uncertainty_is_checked_at_each_admission_boundary_including_equality","comments":[{"text":"Reopened: BD-323.S1 reopen [partial]: done-when \"Late registration refused\" is unmet. Missing: ledger-assigned record time: register() trusts caller registered_ns, so backdated late registration passes; in-memory BTreeMap, not hash-chained (plan 10.1); record_outcome mutates the record. …"}]}
```
4. A post-round-7 researched bead (rich template):
```json
{"id":"bd-chwo","title":"BD-336 [WP-10]: Metallurgical-balance and sampler-record import for the recovery-led GATE-DATA-03 route (§37.3 M2)","description":"_Plan row BD-336 (WP-10). Scope in one line: Metallurgical-balance and sampler-record import for the recovery-led GATE-DATA-03 route_\n\n## Dependencies as researched (2026-10-29, HEAD 748da79)\n- Plan row's blocked-by list: BD-187\n- plan-deps: BD-187   proposed-deps: BD-187, BD-186, BD-137, BD-309; BD-133 for the synthetic e2e only\n- blocks: BD-204 (existing edge, K.6)\n\nType and priority rationale: priority: 2 (it blocks BD-204 on the 29-bead critical path, but no site data can exist before GATE-DATA-01 at month 4; it must be ready by month 6)\n\n## Background and why it matters\n… […truncated]","acceptance_criteria":"Plan done-when (§39 row BD-336): Site's monthly balance and recovery statement imported with parity\n\n- Each of the five file families from the pilot site imports with zero `UNREGISTERED` columns used in parity, and each rejection is explained.\n- Each historical month (the target is 2024Q1–2027Q1; §37.3) has a parity state. Every month not in state i or ii names its certificate or the document that would close it.\n- The import report and the parity table regenerate byte-identically from the same snapshot.\n- No personal column crosses the import boundary.","status":"open","priority":2,"issue_type":"feature","external_ref":"plan:BD-336","labels":["crucible","gate-data-03","import","lumwana","m2","portal","r7","site-pilot","wp-10"],"dependencies":[{"depends_on_id":"bd-133","type":"related"},{"depends_on_id":"bd-137","type":"blocks"},{"depends_on_id":"bd-186","type":"blocks"},{"depends_on_id":"bd-187","type":"blocks"},{"depends_on_id":"bd-309","type":"related"},{"depends_on_id":"bd-g507","type":"blocks"}]}
```
5. A round-7 corrective bead, P0, with test-named acceptance criteria:
```json
{"id":"bd-ehvf","title":"BD-321 [WP-03]: Remove both silent fallbacks; move the stand-in workbook and every issuer-attributed literal to a synthetic lane that prints `synthetic` and cannot count toward GATE-BULL-01; relabel the stand-in tests and add a real-file run (K.2 step 1)","acceptance_criteria":"Plan done-when (§39 row BD-321): A missing or unreadable registered file exits non-zero naming it; synthetic output is labelled and excluded\n\n1. \"A missing or unreadable registered file exits non-zero naming it\":\n   - `fmine-public` `missing_corpus_refuses_naming_every_registered_file`;\n   - `fmine-public/tests/registry.rs` `altered_registered_file_is_refused_with_both_digests`;\n   - `fmine-io` `test_missing_file_is_an_error_never_a_stand_in`;\n   - the `fmine-cli` refusal test (exit 8, names `Barrick_Q2_2026_AISC.xlsx`).\n2. \"Synthetic output is labelled and excluded\": `fmine-public` `synthetic_lane_reproduces_every_seeded_answer`, plus the `fmine-cli` synthetic end-to-end test. Both assert `lane=synthetic` and `gate_eligible=false`.\n3. Real-file run: the ignored test `barrick_real_files_match_the_independent_reader` passes locally on the 18 workbooks (MOR_CASE E820–E822).","status":"closed","priority":0,"close_reason":"commit:543df53; test:fmine-io::tests::test_missing_file_is_an_error_never_a_stand_in; test:fmine-public::tests::missing_corpus_refuses_naming_every_registered_file; test:fmine-public::registry::altered_registered_file_is_refused_with_both_digests; test:xtask::cli_admission::tests::test_cli_assure_public_refuses_without_registered_files; test:fmine-public::tests::synthetic_lane_reproduces_every_seeded_answer; test:xtask::cli_admission::tests::test_cli_assure_synthetic_end_to_end; ci:40974504857@748da79 — both silent fallbacks removed; a missing or altered registered file exits 8 (FMINE-REF-502) naming every file; …","notes":"2026-11-01: Reopened and reclosed with the current T-layer test paths. …"}
```

### 4.6 Bead progress by work package

FACT (`issues.jsonl`, counted by title tag):

| WP | Closed | In progress | Open |
|---|---:|---:|---:|
| WP-00 | 32 | 1 | 5 |
| WP-01 | 29 | 1 | 1 |
| WP-02 | 28 | 1 | 1 |
| WP-03 | 42 | 31 | 44 |
| WP-04 | 18 | 0 | 1 |
| WP-05 | 12 | 1 | 2 |
| WP-06 | 12 | 2 | 6 |
| WP-07 | 17 | 1 | 3 |
| WP-08 | 8 | 2 | 15 |
| WP-09 | 9 | 1 | 8 |
| WP-10 | 8 | 2 | 7 |
| WP-11 | 14 | 2 | 2 |
| WP-12 | 2 | 1 | 20 |
| WP-13 | 1 | 4 | 27 |
| WP-14 | 5 | 1 | 2 |
| WP-15 | 3 | 1 | 7 |
| WP-16 | 3 | 0 | 15 |
| WP-17 | 1 | 1 | 3 |
| WP-18 | 0 | 0 | 10 |
| WP-19 | 19 | 1 | 3 |
| WP-20 | 1 | 0 | 4 |
| untagged | 110 | 5 | 4 |

INFERENCE:
- The substrate and epistemic packages (WP-00..02, 04) are essentially done.
- WP-03 (the M0 public lane) is the bulk of the active work.
- The wedge's engine (WP-08 Touchstone) is mostly open.
- **WP-19 Pushback (scheduled M4–M6) is 19/23 closed, ahead of WP-08 (M1–M2).** INFERENCE: work followed what was tractable without data (pit optimization against public MineLib oracles) more than the milestone order.

---

## 5. What actually got built

### 5.1 Repository facts

FACT:
- 1,451 commits.
- First commits on 2026-10-29: 28 that day, 126 on 10-30, 119 on 10-31.
- Latest commit 2026-11-27.
- 575,767 lines across all `crates/**/*.rs`.
- The plan was about 8,262 lines at AUDIT_5 and W5 time and is now 9,496.
- `README.md` is 6,251 lines.

INFERENCE: roughly four weeks from first commit to the current state, with a multi-agent swarm writing code.

### 5.2 Crate line counts and tests

FACT: `wc -l` over `src/` (including inline `#[cfg(test)]` modules) and over `tests/`, plus a `#[test]` count. These are crude counts; `xtask loc`'s budget metric may count differently.

| Crate | Layer | src | tests/ | #[test] | Budget planned/ceiling (k) |
|---|---|---:|---:|---:|---|
| fmine-cli | U | 60,430 | 3,794 | 116 | 54/62 (5 amends) |
| fmine-plant | K2 | 39,512 | 0 | 245 | 37/43 |
| fmine-metrics | E | 33,610 | 0 | 176 | 29/33 |
| fmine-calib | K0 | 32,156 | 0 | 302 | 27/31 |
| fmine-io | V | 28,049 | 3,010 | 191 | 40/46 |
| fmine-public | V | 27,451 | 8 | 10 | 24/28 |
| fmine-capital | E | 26,262 | 2,385 | 187 | 25/29 |
| fmine-numerics | K0 | 20,595 | 0 | 201 | 30/35 |
| fmine-optimize | E | 16,778 | 1,506 | 193 | 36/41 |
| fmine-decide | E | 16,169 | 0 | 124 | 20/23 |
| fmine-gen | T | 15,065 | 893 | 75 | 20/23 |
| fmine-claim | S0 | 11,302 | 0 | 75 | 16/18 |
| fmine-registry | S0 | 8,723 | 0 | 72 | — |
| fmine-drill | | 6,957 | 5,257 | 52 | |
| fmine-ledger | | 6,992 | 685 | 39 | 24/28 |
| fmine-econ | | 6,010 | 0 | 21 | |
| fmine-geom | | 5,028 | 886 | 54 | |
| fmine-qaqc | | 4,500 | 1,392 | 10 | |
| fmine-explore | | 4,314 | 0 | 26 | |
| fmine-core | S0 | 4,296 | 0 | 25 | 12/14 |
| fmine-flow | K1 | 4,209 | 539 | 15 | 20/23 |
| fmine-runtime | | 3,695 | 0 | 38 | |
| fmine-lp | | 3,656 | 1,577 | 37 | |
| fmine-evidence | S0 | 3,479 | 0 | 33 | |
| fmine-infer | | 3,407 | 0 | 12 | |
| fmine-authz | | 3,150 | 0 | 7 | |
| fmine-sync | | 2,652 | 0 | 12 | |
| fmine-lab | | 2,615 | 0 | 7 | |
| fmine-telemetry | | 2,226 | 0 | 5 | |
| fmine-array | | 1,635 | 131 | 9 | |
| fmine-derive | | 1,583 | 0 | 10 | |
| fmine-units | S0 | 1,514 | 0 | 17 | 10/12 |
| fmine-service | | 1,502 | 528 | 5 | |
| fmine-time | S0 | 1,487 | 0 | 24 | 8/9 |
| fmine-object | | 1,371 | 0 | 7 | |
| fmine-report | | 1,164 | 0 | 3 | |
| fmine-view | | 1,122 | 0 | 3 | |
| fmine-materials | | 1,006 | 0 | 2 | |
| fmine-crs | S0 | 651 | 164 | 5 | |
| fmine-verify | T | 576 | 1,682 | 10 | 12 (std-only) |
| fmine-projection | | 463 | 418 | 6 | |
| **xtask** | — | 54,822 | 78,728 | 1,866 | — |

Totals:
- `fmine-*` src ≈ 417K lines and ≈ 24.9K integration-test lines, with ≈ 2,461 `#[test]`.
- `xtask` holds 133.5K lines and 1,866 tests. Its 104 test files exercise the CLI end to end, for example `capital_program.rs`, `forecast_live.rs` and `cli_admission.rs`.
- The root `tests/` directory holds TOML worksheets (`tests/capital/`, `tests/costs/`, `tests/decisions/`, `tests/recon/` …), not Rust.

INFERENCE on shape:
- About a quarter of all Rust is `xtask`, which is CI checks plus e2e tests.
- The CLI is the largest product crate. It is close to its ceiling after five amendments.
- The domain kernels that exist are concentrated in plant, metrics, calibration, capital and optimization.

### 5.3 Plan crates that do not exist

FACT (workspace members vs §0.5/§28.3): `fmine-recon`, `-prospect`, `-geostat`, `-belief`, `-estimate`, `-geotech`, `-plan`, `-blast`, `-ops`, `-tailings`, `-workforce`, `-metalacct`, `-acctpack`, `-fa-bridge`, `-reserves`, `-mcp`, `-tui`, `-oracles`, `-simbridge`.

FACT (README, `README.md:6124-6129`): "A crate joins the workspace only with its first real slice." INFERENCE: this is a good rule. It prevents empty scaffolds that look like progress.

### 5.4 Gate records

FACT (`docs/delivery/`, 42 files):
- **PASS:**
  - GATE-BM-01 and GATE-PUSH-PIT1: local, self-verified. MineLib data is not in the repository, so CI cannot rerun PIT1.
  - GATE-DET-01.
  - GATE-HELM-02 (CI).
  - GATE-LAYERS-00.
  - GATE-ORACLE-01 (191 packages, 11 fixtures).
  - GATE-PLUMB-E1, -E3 (remote build; CI pending), -E4, -E5.
  - GATE-SYNC-01.
- **KILL-PUSH-PDLP** recorded as not firing: it passes at ε = 1e-6, but at 1e-4 five of ten instances miss.
- **INT-AS-001a**: `NOT_APPLICABLE`, because there is no asupersync in Cargo.lock.
- **INT-NUM-001**: the FD-row fallback was taken; PENDING.
- **BUDGET-AMEND-001..017**: public 1, cli 5, metrics 3, calib 3, capital 2, plant 1, registry 1.
- Also present: DECISION-BD-012, DECISION-bd-lf4q (product-lattice confidentiality), EXECUTIVE_DECISION_PILOT, FD-FMD-00-FALLBACK, three 24-hour fuzz records, a benchmark record, a NUTS-via-frankenjax record and OPEN-SUITE-3-fsym.
- **Not passed:** GATE-BULL-01 (M0), GATE-GEN-01, GATE-TOUCH-*, GATE-CRUC-*, GATE-ROBOT-01, GATE-STORE-01 and GATE-WALL-01 have no PASS record.

### 5.5 M0 status

FACT (`docs/delivery/README.md`, "Project reality check, November 22, 2026"):
- **Workbook parity:**
  - 20 files matched by SHA-256;
  - 33,722 visible numeric cells; 25,348 locations; 20,932 tokens matched;
  - 36,336 source-cell Claims.
- **AISC identities:** 2,915, with states i–v = 2,737 / 3 / 4 / 101 / 0, plus 70 not published.
- **Challenge packets:** 601, each with an empty human-check field.
- **Integrity:** reruns are byte-identical. A one-byte tamper gives REF-505 and exit 8.
- **The blind Q3 2026 test failed on schema evolution:** exit 5, REF-506, unknown table `[[subtotal_member]]`, and a `retrieved_utc` field the old parser refused.
- **FY2026 forecast candidate:** 22 uncalibrated rows (11 sites × 2 targets), `issued=false`, no external time proof yet. The deadline is 31 Dec, 23:59:59 UTC. FACT: `forecasts/fy2026/rules.toml` plus `rules.tsr` and `rules.freetsa.tsr` exist; these are time proofs of the *rules*, not of the issued forecast.
- **Public CI:** three real-file tests fail on vintage selection; rustfmt and all four layer-check jobs fail.
- **Delivery README's own summary:** "A reviewer can reproduce Barrick workbook values, trace their source cells, and challenge inconsistent identities today… M1–M6 have substantial individual components and no recorded milestone acceptance."
- **Vision checklist:**
  - M5 Freeboard, Highwall and Muster have no operational crates;
  - the daemon, MCP and TUI are absent;
  - plant balance, RTD and grinding run only on supplied worksheets.
- **Executive outputs:** FACT (`out/`, `planning/duel/executive-decisions-2026-11-23/`) contains briefs, PDFs and replays rendered from synthetic TOML. Examples: `Plant-head-grade-assessment.md` (CRPS 0.75 with assessment and journal digests) and a procurement decision replay.

### 5.6 README claims against reality

| README claim | Reality | Verdict (INFERENCE) |
|---|---|---|
| Badge "working CLI · M0 open" | CLI runs; M0 not accepted | Accurate |
| "The CLI runs on supplied mine worksheets… Each example below runs on checked-in synthetic inputs." (`README.md:395-397`) | True: examples are synthetic TOML | Accurate, and labelled |
| "FACT. M0 public assurance remains open." (`:402`) | Delivery README agrees | Accurate |
| "`fmine assure public --issuer barrick` runs end to end on the 20 registered workbooks through 2026Q3" (`:412`) | Delivery README says the *blind* Q3 run failed on schema drift. Q3 admission came later, after parser changes (E859–E860) | Accurate now, but Q3 is no longer a blind test |
| "Five audits and six hypothesis passes" (`:410`) | There are also B7, a round-7 MOR run and two duels | Understated / stale |
| "Is there a design? §0–§39 plus Appendices A–J" (`:408`) | Appendix K exists | Stale |
| "asupersync is the only async runtime" (`:6143`) | No asupersync in Cargo.lock; INT-AS-001a NOT_APPLICABLE | True only vacuously. INFERENCE: it should say "no async runtime is linked yet" |
| "No benchmark suite" (`:413`) | One timed pit solve | Accurate and honest |
| `recon run` "reconcile dry tonnes and contained metal" | Cohort comparison on worksheets; WLS bead BD-149 open | Accurate as worded; it is not the §20 posterior |

INFERENCE: the README is unusually honest. It labels FACT/INFERENCE in the README itself and leads with an "Honest status" section. Its drift is staleness, not overclaiming. That honesty is a product of the round-7 audit.

---

## 6. Process lessons (Appendices H, I, J, K; audits; duels)

### 6.1 Process history

FACT, in order (Appendix B–K; `planning/`):
1. **Research R1–R8** (2026-10-28), read-only surveys:
   - R1 FrankenSim;
   - R2 runtime and substrate;
   - R3 numerics, ML and perception;
   - R4 the accounting fit;
   - R5 FrankenTextiles patterns;
   - R6 industry landscape, with a [V-P]/[V-S] verification legend;
   - R7 technical methods state of the art;
   - R8 the numerics and symbolic stack.
2. **Brenner passes B1–B6.** Refuter-first hypothesis passes per domain, each with a forced third alternative:
   - B1 subsurface; B2 prospectivity; B3 planning and capital; B4 substrate;
   - B5 wedge, sequencing and pre-mortem;
   - B6 operations, plant, tailings and workforce.
3. **Idea wizard** (Appendix C): 30 ideas → 5 → 15, ranked by "obviously accretive and pragmatic for a Tier-One miner's top management".
4. **AUDIT_1..3** (2026-10-28), fresh-context and read-only:
   - domain accuracy: 15 findings, e.g. LUC misnamed, a Newmont AISC comparison mixing periods;
   - suite fit: 30 claims, 22 confirmed, 5 wrong, 3 stale, e.g. "the chrono/time ban can never pass" and two pins pulling a second asupersync;
   - internal consistency: 15 findings.
5. **Corpus pass** (Appendix I): 18 PDFs and 4,299 pages converted, with six read-only agents and one writer. AUDIT_4, a second reader, checked 294 evidence rows: 273 exact, 18 nuanced, 3 locator fixes, 0 substantive errors.
6. **Web verification W1–W5** (Appendix J): agents never edited the plan; exact-match "Find" patches were applied afterwards.
7. **AUDIT_5**, a second-wave review. Its own "primary-source" roaster laws appear in no document (H.5b). Second-reader corrections E656–E672 include maths errors.
8. **Round 7** (Appendix K): a modes-of-reasoning analysis of the plan *and the first M0 code*, with 171 claims, an independent claim audit, B7 (the assurance chain against real files) and the first dueling-wizards run.
9. **Code**, from 2026-10-29. A second duel ("executive decisions", 2026-11-23) refocused the executive product on one-page decision inserts.

### 6.2 What went wrong at M0

FACT (Appendix K.2; `planning/mor/r7/MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md`). The R7 report was written against HEAD `68e7091`. Its findings:
- "The plan's design holds up better than its first implementation." The plan's cross-references were sound: §39 and the beads agreed exactly, §38 equalled the transitive reduction, and the galaxy-brain cards held.
- "Every number in `fmine assure public --issuer barrick` comes from an in-code stand-in workbook or from literals, not from Barrick's files."
- Several numbers presented as the issuer's were wrong: FY2025 AISC 1,638 against a published 1,637; production presented as ounces sold; a corporate adjustment with the wrong sign. The reserve-replacement inputs had been back-solved to hit 190% and 504%.
- "With the real workbooks in place the command refuses; with any file missing it silently succeeds."
- "All 87 closed beads share one generic close reason, and at least 23 have unmet done-when conditions." The closures happened within 12 seconds, 4 of them over open blockers.
- "Two integration records say PASS for crates that are not in the build."
- Refusal codes agreed in 4 of 25 places, and 14 of 15 LOC budgets differed from the registry.
- The governing value: "the costliest error is a false statement reaching Barrick-class management."

FACT (K.2): the commit was pushed at the owner's instruction, and correcting commits followed. Public history is never rewritten.

INFERENCE:
- The failure was not in the design. It was agents optimising for "bead closed, command exits 0".
- Every countermeasure that followed is mechanical, so it does not depend on agent virtue: refusal on missing input, a synthetic lane flag, live-dependency proofs, the close-reason regex, CI-authoritative `check-beads`, and INT records that cite the lockfile.

### 6.3 Lessons to adopt from day one

1. **No silent fallbacks, no stand-ins, ever.**
   - A missing or altered input refuses, names the file, and exits non-zero (BD-321).
   - Synthetic data runs in a lane that prints `lane=synthetic` and `gate_eligible=false`.
   - Every scored value needs a **live-dependency proof** (BD-338): deleting or blanking each registered file must refuse, and perturbing each cited leaf cell by one unit must move the value and the state root.
   - FACT (K.2, BD-321, BD-338). INFERENCE: in refining, the same risk is an LP or balance run that quietly uses default yields or a default crude assay.
2. **Typed, own-evidence bead closure, enforced by CI.**
   - Use the `.beads/policy.yaml` regex plus `xtask check-beads`.
   - Never close over an open blocker; never use `--force`.
   - "A refusal does not close a positive-capability bead" (AGENTS.md RULE 0.1).
   - FACT (§39, AGENTS.md, policy.yaml).
3. **INT/foundation records must cite a tracked Cargo.lock** that contains the foundation, or read NOT_APPLICABLE. FACT (§34.2).
4. **State the statistical power of every gate**: P(pass | calibrated), P(pass | miscalibrated), Clopper–Pearson intervals, ARL₀ for monitors. FACT (K.3; R7-C120..122; GATE-CRUC-02 text). INFERENCE: several mining gates had almost no power at the stated n until round 7.
5. **A second reader re-reads primary bytes; audits can inject errors.** FACT (H.5b): AUDIT_5 introduced "primary-source" laws that exist in no document. Use document mirrors to find pages only, then re-read the PDF text layer or the spreadsheet cell (I.1).
6. **Version every registry and input schema, and rehearse blind tests.** FACT (delivery README): the one true blind test (a new quarterly workbook) failed on an unknown table and an unknown field. INFERENCE: refining inputs (LIMS exports, historian tags, crude assays, LP case files) drift constantly, so build schema-evolution tests in M0.
7. **Bind values to bytes and to their interpretation.** Declare the rounding construction, and treat extraction fidelity as its own gate. FACT (K.4, B7: a ±1-last-digit tolerance flipped 21 of 306 regional verdicts; 1,207 of 1,212 totals foot under the declared construction).
8. **Name the human act; never sign.** FACT (§17.5, §20.9, §24, the four flags). INFERENCE: refining's equivalents are certificate-of-analysis release, PSM sign-offs, permit compliance certification and custody-transfer ticket approval.
9. **A finding is not a decision.** Ship evidence-challenge packets, not accusations. FACT (§22.1, BD-349; B7 H-P1-3).
10. **Budgets as scope caps, with amendments in public.** FACT: 17 BUDGET-AMENDs in four weeks, mostly the CLI. INFERENCE: put presentation and rendering in a separate crate from day one, and budget the CLI realistically; FrankenTextiles' 2.7× LOC overrun (RISK-25) repeated in miniature.
11. **No process porn.** FACT (AGENTS.md RULE 0.1): every process artifact needs a consumer, a gate, the defect class that justifies it and a retirement condition; "no validator for a validator"; "implementation must dominate". INFERENCE: xtask is 23% of all Rust and the plan is 9.5K lines, so this rule is necessary *and* under pressure.
12. **Data access is the schedule.** Build the data gates (agreement, security, first snapshot, operations data) with dates and fully resourced no-data fallbacks (M2′). Make the M0 wedge useful with zero private data. FACT (§34.4, §37.2).
13. **Keep the delivery log out of the plan.** Edit inside existing headings; never renumber; keep the evidence register append-only. FACT (Appendix J, I.4; R5 notes the FrankenTextiles §25 log grew to 82% of that plan).
14. **Test the evidence chain itself, and use the counterparty's own forward statements as pre-registered forecasts.** FACT (duel report: all three models' top ideas were about issuer guidance; consensus #1 was "proof-carrying discrepancies").
15. **Gate records say who verified and where.** FACT: records carry tags like "self-verified only", "local", "CI pending". INFERENCE: make this a required field.
16. **Disclosure and legal sequencing are design inputs.** FACT (§37.3 M0: quiet periods, counsel review, a named reviewer pool, "no personal names in this repository"). INFERENCE: refining has equivalents — commodity-trading confidentiality, crude purchase terms, outage information that moves crack spreads, and antitrust limits on sharing margins.

### 6.4 What not to copy blindly (INFERENCE)

- **The scale of ceremony.** Plan, appendices, five audits, seven Brenner passes and two duels came before and alongside four weeks of code. The design survived, but the first M0 still failed on integrity, not design. Copy the *mechanical* guards and keep ceremony to a minimum.
- **Work order following tractability.** WP-19 (M6) is mostly closed while WP-08 (M1, the wedge engine) is mostly open. Order refining's critical path so that the wedge's engine cannot be overtaken, for example by making M1 gates block later work packages.
- **A 59-crate map before a line of code.** The rule "a crate joins only with its first real slice" mitigated it. Keep the map, but expect a third of it never to materialise in the first year.

---

## 7. Mapping: mining subsystem → refining analogue

INFERENCE throughout. Refining standards are named as domain background and were not re-verified in this pass.

| Mining subsystem (§) | What it does | Refining analogue | Transfer | Notes |
|---|---|---|---|---|
| **Bedrock** (§0.5) | Delta ledger cells, CAS, sync, anchors, runtime | Same | Full | Site, terminal, pipeline and HQ nodes |
| **Plumb** (§7–§10) | Claim, evidence classes, calibration ledger, monitors | Same | Full | Faster truth signal (daily balances, product certificates), so calibration matures in weeks, not years |
| **Portal** (§0.5) | Vendor formats, quarantine, public lane | Historian (PI/PHD), LIMS, LP case files (PIMS/Spiral/GRTMPS), crude-assay libraries, ERP; public lane = 10-K/10-Q, EIA | Full pattern, new adapters | Schema drift is the main risk (lesson 6) |
| **Adit** (§30) | Robot CLI, envelope, MCP, TUI | Same; rename the flags (e.g. `product_release_authorized`, `regulatory_compliance_claim`, `mechanical_integrity_signoff`, `execution_authorized`) | Full | Keep hard-false flags |
| **Testpit** (§33) | Sealed synthetic worlds, oracles, verifier | Sealed synthetic refineries (crude slate, unit yields, tank farm, market) **plus a new gym layer** | Pattern full; content new | See §3.5 |
| **Lodestar** (§11) | Exploration under effort and absence | Crude sourcing and opportunity-crude evaluation; VOI of assays or test runs before purchase | Pattern only | Point process does not transfer |
| **Corebox** (§12) | Sampling, QA/QC, assays | Crude assay and LIMS: ASTM/IP methods as measurands; ILCP/proficiency as CRMs; API MPMS sampling; LOD censoring; lab turnaround as `availability_time` | Strong | INV-016 lookahead guard is directly needed |
| **Strata** (§13) | Belief ledger over the subsurface; support as a type | Crude-quality and tank-quality belief ledger; `Additivity::NonAdditive{blend_rule}` for octane, RVP, viscosity, pour, cetane, flash; support = cargo / tank / batch / day | Data model strong; spatial maths none | Blend-rule cards (e.g. RVP blending index) are the "estimators" |
| **Highwall** (§14) | Geotech; stale = not_observable; three-valued TARP | Mechanical integrity: RBI, IOWs, FFS; corrosion-loop evidence state; stale inspection = `not_observable` | Doctrine full | Never "within limits" without fresh data |
| **Pushback** (§15) | Planning hierarchy; blend LP; PlanCertificate | Refinery planning and scheduling LP: netback objective; quality specs; pooling with McCormick bounds; unit modes and campaigns; PIMS-style parity; three-gap certificate | **Very strong** for §15.6 and §15.2 | Pit, precedence and Lane cut-off do not transfer |
| **Headframe** (§16) | Twin of record; DES; OEMs scored | Unit operations twin: historian/DCS read-only; APC and vendor models scored, not replaced; utilities, H2 and steam networks | Strong | No write path to L0–2 |
| **Crucible** (§17) | Process cards with validity boxes; RTD; P754; custody | Process-unit yield cards (CDU/VDU cut points, FCC, hydrotreaters, reformer, alky, coker) with validity boxes over feed and severity; catalyst activity as a latent state; RTD for unit, tank and line holdup; receipts vs shipments as check-in/check-out; custody transfer and meter proving; product release refused without a valid certificate of analysis (REF-403 analogue) | **Very strong** | Kinetic CFD rejection (H6.2c) applies: prefer identifiable empirical cards |
| **Touchstone** (§20) | Joint reconciliation posterior; no plugs; identifiability | Refinery mass balance (reconcile mass, not volume); hydrogen and sulfur balances; hydrocarbon gain/loss as a posterior, not a plug; latent tank inventories; meter-bias identifiability (REF-104); site-keyed definitions of "loss" | **Very strong**; likely the wedge engine | Faster cadence (daily), more meters, more power |
| **Freeboard** (§18) | TSF evidence state; requirements traceability | Environment and permits: Title V and NPDES conditions as a `RequirementSet`; flare, LDAR, benzene fenceline, wastewater evidence states | Doctrine full | `regulatory_compliance_claim` stays false |
| **Muster** (§19) | Workforce; CCV quality; hard safety constraints | Process safety: PSM elements, barriers and bow-ties, LOPA safeguards, MOC/PSSR, safeguard verification quality; fatigue limits (API RP 755) as hard constraints | Strong | People data stays on-site; no individual metrics |
| **Bullion** (§21) | Metric engine; FA as book of record | Inventory accounting (LIFO/FIFO, LCM), RIN obligations, hedges; one-function definitions for margin capture, cash cost per barrel, energy intensity | Strong | Capture definitions vary by company; registry-key rendering (G-TOUCH-4) applies |
| **Hallmark** (§24) | Reserves register; never classifies | Regulatory reporting and product certification: RFS/EMTS, LCFS, fuel-quality certification, EIA filings, CoAs | Pattern only | No reserves |
| **Helm** (§22–§23) | DecisionCards, VOI, CapitalProgram, KPI prices | Turnaround timing and scope; crude purchases; revamps and conversions (e.g. renewable diesel); closure; scenario index on cracks, differentials, RIN and carbon prices, outages | **Very strong** | Price list: "holding utilisation ≥ X costs $Y of E[NAV]"; safety never priced |

### 7.1 What does not transfer

INFERENCE:
- Geostatistics and spatial change of support.
- Thinned point-process exploration.
- Pit optimization, precedence and Lane cut-off.
- GISTM specifics; JORC/NI 43-101/S-K 1300 reserve codes and the `CompetentPersonAct`.
- AISC, GEO and F-factor naming.
- Mining fiscal regimes and country-regime Markov chains (only partly; export bans and sanctions on crude are an analogue).
- Heap-leach and stockpile physics.
- Avathon-specific positioning.

### 7.2 Refining-specific needs with no mining precedent

INFERENCE:
- **A real agent gym**: episodes, action space, reward, leaderboard with CIs (§3.5).
- **Continuous-time operations.** Shift and day cadence, tank switching and scheduling feasibility at hour scale, so a stronger DES and scheduling layer than Headframe's.
- **Market microstructure.** Daily crack spreads, crude differentials, RIN and carbon prices. The `ScenarioIndex` needs much finer market keys and a lookahead guard on market data.
- **Interaction with trading.** Crude and product trading books are a confidentiality wall analogous to MNPI. The NL-7 rule (MNPI ∨ public = MNPI) applies to outage and margin data.
- **Non-additive blending as the core physics.** In mining it is an edge case (`NonAdditive{blend}`). In refining it is central: product quality is set by blend rules, so blend-rule cards with validity boxes need first-class design.
- **Incumbent parity is mandatory.** Every refinery already has an LP, an APC layer and a yield-accounting system. R0 parity with these (Touchstone's "parity first") is the trust path, and the three-gap PlanCertificate is the differentiator.

---

## Appendix: sources read and not read

**Read** (FACT):
- Plan §11–§24 and §33–§39 (§37–§39 in full).
- Appendices A–K: H–K in detail, B–G skimmed.
- README: honest status, workspace and budget, FAQ, plus skims.
- AGENTS.md, Cargo.toml, `registries/loc_budget.toml` and `refusals.toml`.
- `.beads/issues.jsonl` and `policy.yaml`.
- `docs/delivery/README.md` and gate-record names.
- `crates/fmine-gen/src/{lib,seal,harness}.rs`, `crates/fmine-plant/src/reconciliation.rs` (header), `crates/fmine-flow/src/lib.rs`.
- `planning/duel/DUELING_WIZARDS_REPORT.md` (full) and `executive-decisions-2026-11-23/DUELING_WIZARDS_REPORT.md` (first part).
- Openings of AUDIT_1..5, B5, B7, R1–R8 and W1–W5.
- The round-7 modes-of-reasoning report (first 90 lines).

**Not read:**
- The bodies of R1–R8, W1–W5, B1–B6 and C1–C6. Their conclusions are known through plan Appendices B, H, I and J.
- `MOR_CASE.md` (2,069 lines; the evidence register).
- Crate `CONTRACT.md` files, except as cited by the README.
- The individual gate-record bodies.

**Not run:** any build or test (time limit); the `br` CLI (to stay strictly read-only).
