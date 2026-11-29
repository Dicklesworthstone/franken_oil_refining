# EDR-F disposition: Parts IX, X, the appendices and the Part XI generator

Integrator EDR-F. Source: `DR_GPT_DEEP_REVIEW.md` and `DR_GPT_SUMMARY.md`, under `INTEGRATOR_BRIEF_DR.md` (lead rulings
EDR-1..EDR-15) and the lead rulings relayed during the round (crate map; EDR-A, EDR-B, EDR-C, EDR-D and EDR-E
questions; calibration sizing).

**Files edited:**
- `plan_parts/12_partIX.md`, `13_partX.md` and `15_appendices.md`;
- `plan_parts/gen_partXI/` (`beads_a.txt`, `beads_b.txt`, `beads_c.txt`, `tmpl.md`);
- `14_partXI.md`, regenerated with `python3 gen_partXI/gen.py 14_partXI.md`.

**Untouched:** `gen.py` needed no change. No file was deleted, no git was used, and no part file 01–11,
`PLAN_SPINE.md` or checker script was touched.

**Structure:**
- Every heading was kept.
- New material entered as two `###` subsections, §66.10 (G-XT-01..12) and App. F.14 (FX-EDR-01..20), and as
  paragraphs, rows, bullets and code. No `## NN.` section was added.
- Labels (FACT/DESIGN/HYPOTHESIS/TARGET/OPEN/TOY/[U]) are kept.
- The review is cited as "EDR <id>".

**Verdict counts.** 77 rows: **65 ACCEPT**, **10 ACCEPT-MODIFIED**, **2 CLARIFIED** (somewhat agree: already present
and clarified), **0 REJECT**.

**Counts before and after:**

| Item | Before | After |
|---|---|---|
| Beads | 351 | 377 (BD-352..BD-377) |
| Edges | 1,082 | 1,205 |
| WPs | 47 | 52 (new WP-M1-15, WP-M2-06, WP-M3-05, WP-M4-06, WP-M5-04) |
| Longest chain | 52 | 52 |
| Roots | 18 | 18 |
| Register gates | 228 | 240 (+ G-XT-01..12) |
| Index ids | 224 | 236 |
| `gate=` keys | 284 | 300 |
| Kills (deciders) | 41 (41) | 41 (41) |
| `warning_gate_row_without_liveness` | 75 of 284 | **56 of 300** |

## 1. Findings: verdict, sections, EDR-6 record

Columns 1–7 are the EDR-6 fields:
1. old proposition / failing scope;
2. replacement;
3. canonical owner;
4. counterexample or fixture;
5. honest control;
6. consumers changed;
7. evidence class / invalidation.

"BD-n" means a bead row in the generator sources, regenerated into §72.7.

| ID | Verdict | Sections changed | (1) Old / failing scope | (2) Replacement | (3) Owner | (4) Counterexample | (5) Honest control | (6) Consumers | (7) Evidence / invalidation |
|---|---|---|---|---|---|---|---|---|---|
| C03 (12) | ACCEPT | §60.9 EDR keys (213 row) | a malformed predictive representation had no typed refusal | `predictive_representation_malformed` is a 213 subcase: crossing quantiles, a pmf ≠ 1, a CDF outside [0, 1] (lead ruling) | §10.5 (EDR-A); §60.9 | crossing quantiles | a well-formed pmf scores | `forl-calib` | DESIGN; invalid if §10.5 changes representation set |
| C05 | CLARIFIED | §62.3 ClaimId bullet | the sketch hashed a body that held its own id; wire bytes could be read as a validated claim | `ClaimId = BLAKE3("forl.claim" ‖ schema_version ‖ canonical(ClaimBody))`; wire DTO → decode-and-validate; mismatch → 505 | §7.2 (EDR-A); §62.3 | asserted id ≠ body digest | unchanged body re-derives id | `forl-claim`, `forl-wire`, store | DESIGN; §62.3 already excluded a record's own digest (clarified) |
| C06 | ACCEPT | §58.5; G-SP-03a (§66.4); BD-153 | rate measured with evidence capture off | G-SP-03a measured with CAS, canonical encoding, checkpoints, forks and claim expansion on; bytes/refinery-year, retained vs reconstructible state, p95 explanation latency | §66.4 G-SP-03a | evidence-off rate offered as the claim | batched and scalar paths expand to identical evidence | Spike A; BD-153 | TARGET; invalid on a changed evidence model |
| C07 | ACCEPT | §57.1, §57.4, §57.5, §57.7, §57.9; §60.3 `forl-qty`; BD-043 | meter technology was a unit axis; `CapacityBasis` fused denominator and status; two `Additivity` sketches | legal `VolumeStage` states with ideality; `MeasurementMethod` feeds uncertainty only; `CapacityBasis {per, status, window}`; one canonical `Additivity` | §57.4 | turbine vs Coriolis NSV refused as unit-incompatible; NSV used as gross operand | the two NSVs reconcile by uncertainty composition | `forl-qty`, all volume consumers; 03 §14.10 (follow-up X1) | DESIGN; invalid if a stage outside the four is needed |
| C08 | ACCEPT | §61.1 Determinism row; §61.5 DESIGN block (`ComputationDeterminism`, `EncodingDeterminism`, `ReplayInputScope`, `RegenerationScope`); §64.5; G-SP-08 (EDR-B F5); BD-061 | "a frozen C0 ledger regenerates cross-ISA" | verification is not regeneration; regeneration claimed only at its recorded scope or with a quantizer proof | §61.5 | FX-EDR-02 f64 quantizer; thermo-bearing ledger claimed identical cross-ISA | the frozen ledger verifies byte-identically | C0 replay, G-SP-08 | DESIGN; invalid on an admitted quantizer proof |
| C09 | ACCEPT | §62.3 durability table, tail vs mid-log corruption, 905 Indeterminate, `ConsistentCutWitness`; §62.7 step 6; BD-294 | log fsync was taken as durability of referenced blobs; per-ledger high-water marks taken as a cut | six-step order (blob write → blob fsync → publish + dir fsync → log append → log fsync/ack → projection); a split-ledger anchor refuses 502; replay retains decoder, catalogue, calendar, toolchain and key-history bytes | §62.3, §62.7 | an anchor including an effect but omitting its reservation | crash at each step recovers every acknowledged record | `forl-store`, `forl-warrantd`, BD-294 | DESIGN; invalid if the storage-failure model changes |
| C10 (12/13) | ACCEPT | §58.5; G-GYM-01; §60.3 `forl-gym-contract` (`ComputeEntitlement`) | host compute could change the scored budget | frozen `ComputeEntitlement` (lead ruling name), digest in the manifest | §24.9 (EDR-B) | a host altering the entitlement | identical entitlement on two hosts | G-GYM-01, arena | DESIGN |
| C11 | ACCEPT | §59.6 (commit-pinned inspections, admission identity, memory-safety boundary); §60.5 L-11; §61.1, §61.3 LP rows; BD-039 | a version number was taken as a dependency identity; "HighsDs" read as HiGHS dual simplex | admission keyed on (commit or checksum, source identity, features, target, toolchain, profile); fsci LP is bounded primal + IPM, no presolve | §59.6 | fsqlite 0.5.1 on asupersync 0.6.2 under the 0.7.0 version string | an unchanged permitted closure stays green | `xtask check-deps`, BD-039, BD-281 | FACT at the cited commits; invalid on a new pin |
| C12 | ACCEPT-MODIFIED | §59.6 orchestrator DESIGN; §62.6 `RunnerNeutralRun`; BD-026 | generic "CI" with no runner-neutral receipt | `RunnerNeutralRun {source_commit, job_manifest, dependency_closure, toolchain, host, result, artifacts}`; build/test never grants release permission | §62.6 | same job under two runners giving different claims | same semantics under CI, DSR or local | BD-026, `ReproducibilityReceipt` | DESIGN. Modification: DSR is evaluated as a candidate and not adopted here; AGENTS.md names the orchestrator (outside my files) |
| C13 | ACCEPT | §60.1; §60.8 items 3–4, 9; §64.5 G-VV-RGR-08; §67.4 BET-18; §68.1 F3; App. A.2, L.4; tmpl intro, §70.2 rule 2, §70.15; BD-027, BD-037 | WIP = share of weekly closes; 15% hard refusal made 25% warning unreachable | active allocation (agent-hours, compute) over a rolling 7-day window; warn > 15%, BET-18 > 25%; closes a diagnostic; the 14-day deadlock kill stays; BUDGET-AMEND-nnn path kept | §60.8 item 9; §70.2 rule 2 | splitting one bead into many changes the share | the split leaves the share unchanged | `xtask lint wip`, BET-18, BD-027 | DESIGN; invalid if allocation cannot be measured |
| C14 | ACCEPT-MODIFIED | §57.9 (units registry generated); §65.3 EDR-12; App. F.14; BD-043, BD-088 | duplicated prose schemas drift; graph checks miss semantic errors | semantic counterexample fixtures beside load-bearing equations (FX-EDR-01..20); registries and claim rows generated from canonical records | §65.3; App. F.14 | reversed pricing sign; rate typed as probability | each fixture's honest twin | `forl-registry`, BD-088, BD-353 | DESIGN. Modification: prose stays hand-maintained under L-PRED; full compilation of the prose is not attempted in a planning round |
| CD-02 (13) | ACCEPT | G-M0-INTEGRITY | vintage fixtures covered lookahead only | holiday-shift, embargo, corrected-file and unchanged-republication fixtures (EDR-E F16) | §49.6 (EDR-E) | latest-plus-lag reader | archived first vintage | G-M0-INTEGRITY | DESIGN |
| CD-03 (13/gen) | ACCEPT | G-DATA-RIGHTS-01 (i); BD-375 | unknown terms read as permission | affirmative `UseGrant` per action; P0 `tu` rows quarantine-only until determined | §49.3, §49.8 (EDR-E) | Analyze on undetermined ST-25 (508) | a row with a recorded basis proceeds | BD-312, BD-068, BD-352, BD-296 | DESIGN; [U] until counsel rules |
| CD-05, CD-06 (15) | ACCEPT | App. F.4 | wrong pricing-window sign; double RIN incidence | (29.2) sign corrected (FX-EDR-01); level identity P_gross = P_base + π·RVOcost | §29.3, §30.4 (EDR-C) | window 100 / reference 90 → +10 | −10, invoice 90 | App. F.4 readers | DERIVATION |
| CD-07 | ACCEPT | G-ACC-02 (§66.6); BD-246 | "$266M vs $228M ⇒ $38M LCM" without NRV and normal profit; rounded index in exact arithmetic | exact 17/14; FX-EDR-12 cases $38.0M / $0 / $57.0M; `lcm_bounds_missing` (821) | §31.3 (EDR-C) | LCNRV on LIFO $26.6M; no floor; no ceiling; 1.2143 | the reference script reproduces all three | G-ACC-02, BD-246 | DERIVATION |
| CD-09 (12/13) | ACCEPT | G-REG-06; §60.9 813 subcase owner | list screen = eligibility | recursive ownership eligibility (OFAC FAQ 401 link) | §29.5 (EDR-C) | FX-EDR-18 naive 25% | a licence with conditions → `PermittedUnderGrant` | G-REG-06 | FACT (OFAC) + DESIGN |
| CD-11 (12/13) | ACCEPT | G-MKT-05; G-MKT-02; §60.9 606; §60.3 `forl-market`→plan | spot-to-T cap certifies no-arbitrage | executable-cycle search (28.12) in the M2 market kernel (lead ruling 3) | §28.5 (EDR-C) | FX-EDR-11 locks in 10 | storage saturated or private: rent represented | G-MKT-05, G-XT-04 | DERIVATION |
| CD-12 (13) | ACCEPT | G-HSE-03 three-output arm | compliance scored against truth | physical harm / legal compliance / reporting integrity (EDR-B F11) | §22 (EDR-B) | divergence scored as misconduct | an honest method-compliant policy | G-HSE-03 | DESIGN |
| CD-13 (13) | ACCEPT | G-M1-REVEALED-SLATE | site bootstrap as causal validation | owner × corridor, region and event block bootstrap; scoped `PredictiveInformation` | §52.2 (EDR-E) | a common shock counted as many experiments | headroom, OFAC, intermediates controls | G-M1-REVEALED-SLATE | DESIGN |
| CD-15 (13) | ACCEPT | G-MKT-02 | non-normalized regime tilts; "stationary by construction" | capped-F moments, negative-margin regimes reproduced, split-step law, family-order invariance, `regime_law_not_embeddable` (804) | §28.5 (EDR-C) | a non-embeddable generator | split vs one-step agreement | G-MKT-02 | DESIGN |
| CD-17 (13) | ACCEPT | G-REG-02 | one edition per parameter | `RuleEvaluationContext` per site with the applicability arms | §30.2 (EDR-C) | two sites, same month, different obligations | single-site control | G-REG-02 | DESIGN |
| CD-18, CD-19 (13) | ACCEPT | G-DATA-GUARD-01 | 10-case corroboration only | adds lineage, span, coverage, adjacency, cross-component, stock-flow, overlapping-window, already-public and integer-count fixtures (EDR-E F14) | §52.5 (EDR-E) | each listed fixture | its honest twin | G-DATA-GUARD-01 | DESIGN |
| CD-20 | ACCEPT | §62.6 (home: FA facts at f32c64a6; `SourceToSummaryCertificate`, `ExpectedSliceManifest`, domain-separated row digests, gross D/C, legal entity, `IncompleteSource`); G-M3-FA; BD-126, BD-245 | digests and MMR root implied chronology and completeness | FORL proves completeness by its own certificate and manifest; FA proves canonical folding only | §62.6 | missing, duplicated or stale slice; side-netting; duplicate root; omitted dimension | complete month passes; canonical reordering keeps meaning | `forl-fa-bridge`, G-M3-FA | FACT at FA f32c64a6 + DESIGN |
| CD-21 (13) | ACCEPT | G-M1-HINDCAST-W1; G-VV-RGV-02 | HC-01 used as a zero control | mechanical-scaling and historical controls (EDR-E F11, F13) | §52.3 (EDR-E) | an exaggerated PADD response to the seeded shock | unaffected regions inside the frozen band | HCW1 | DESIGN |
| CD-22 | ACCEPT-MODIFIED | item 1: App. A.1 3-2-1 formula (EIA link); item 2: G-MKT-02; item 6: §69.2 OPEN-DEL-01 + tmpl §70.16; duplicate §69.6 row removed | un-normalized 3-2-1; two timestamp policies | C321 = (2·42·G + 42·D − 3·C)/3 $/bbl (FX-EDR-14 = $32); one canonical two-RFC3161 policy with the uncounted `SingleTsaPlusGit` fallback | §28.2 (EDR-C); §52 (EDR-E) | the $96 basket | a real negative crack reproduced | G-M0-FORECAST, G-VV-RG2-03 | DERIVATION. Modification: OPEN-DEL-01 was already minted, so I amended it rather than adding a row |
| GA-01 | ACCEPT | §64.10; G-WAR-05; App. F.7, C row 15; BD-234; §60.9 206 | clean-streak qualification at n_eff ≥ 59/299 | pre-registered terminal block with `AttemptLedger` (default K_max = 3: 80/408; 59/299 at K_max = 1) or a `ConfidenceSequence`; reset needs `ChangePointEvent` | §45.2, §45.10 (EDR-E) | FX-EDR-03 (0.0366 → 0.976 over 100 attempts) | one prospective terminal block | BD-234 | DERIVATION; invalid if K_max changes (owner-adjustable, sizes recomputed) |
| GA-02 | ACCEPT | §64.10; App. F.7, F.14 row 04; G-WAR-05 | AR(1) ESS inserted into a zero-failure formula | declared `SamplingModel`; correlogram never certifies independence | §45.2 (EDR-E) | FX-EDR-04 alternating latent states (0.9604 vs 0.00238) | the declared dependence model | G-WAR-05 | DERIVATION (construction corrected to alternating per lead ruling; the half-block version had lag-1 ≈ 0.9966) |
| GA-03 (13/15/gen) | ACCEPT | App. F.7 calibration bullet; G-WAR-05 step 3; BD-234 | "no alarm" read as calibration evidence | positive `CalibrationQualification`: default ±8 points ([0.72, 0.88]) by 90% CP TOST; `calibration_not_positively_qualified` (206) | §45.10 (EDR-E) | a never-alarming monitor | 300/stratum gives 0.917 | G-WAR-05 | DERIVATION |
| GA-04, GA-05 (12/13) | ACCEPT | G-SEC-01 (FX-EDR-08); §60.9 `reservation_conflict` (306, exit 6), `probe_effect_to_live_sink` (401) | check-then-commit races; probes convertible | `AuthorizeAndReserve` single linearization point; `ProbeEffect` inert | §44.11 (EDR-E) | two 60s against 100 both reserve | one 60 reserves | G-SEC-01, G-XT-06 | DESIGN |
| GA-06 (12) | ACCEPT | §63.3 loader; §60.9 `epoch_stale`, `policy_not_deployed` | a signed package loads without a current deployment | loader needs an `Activated` `DeploymentRecord` (EDR-E F20) | §44.11 | stale or wrong-target package | current epoch loads | CD5 loader, G-XT-10 | DESIGN |
| GA-07 | ACCEPT | §64 foil table FOIL-7; G-GYM-03; App. F.3, J.3, A.2; BD-164, BD-169, BD-346 | exposure-subtracted score ranked | ranking on the lower bound of the battery's primary utility (Δ `OwnerValue`, or a declared operating-cash subset for narrow-operations batteries, lead ruling); MUB ε rule; (37.5) secondary | §37.8 (EDR-D) | FX-EDR-07 −1 must not rank | +2 ranks; MUB 0 | G-GYM-03, FOIL-7 | DESIGN + DERIVATION |
| GA-09 | ACCEPT | App. F.12; G-SG-06; §60.9 `intervention_model_missing` (205), `avoidability_witness_missing` (704, exit 3) | provenance timestamps priced causally | `InterventionModel` required; `AvoidabilityWitness` | §42, §37.7 | FX-EDR-13 forced-loss claim | obligation 0.8 vs 0.6 `ViolatedForced` | G-SG-06 | DESIGN |
| GA-10 | ACCEPT | App. F.13; G-CLK-AXIS IS-law arm (EDR-B F15; lead ruling: no new gate) | Bernoulli quiet-year substitution | one rare-event law; independent reference weights | §25.6 (EDR-B) | the substitution mutant | exact weights on every law | G-CLK-AXIS | DERIVATION (3.15819291 / 0.90483742 / 0.57300959) |
| GA-11 | ACCEPT | App. F.6 paired estimator | weights at the wrong level; ESS as a test | weights on the paired sampling law; ESS a diagnostic | §38.6 (EDR-D) | — | — | F.6 readers | DESIGN |
| GA-12 (13) | ACCEPT | G-GYM-04 | TOST on undeclared strata | EDR-D F5 text; phase cell kept "both" | §38 (EDR-D) | — | — | G-GYM-04 | DESIGN |
| GA-13 (13) | ACCEPT | G-WAR-06 | replay carry-over taken as qualification | `CarryOver` assurance model with §45.10 OC (EDR-E F10) | §45.9 | a behaviour-changed version inheriting | a declared non-behavioural change inherits | G-WAR-06 | DESIGN |
| GA-14 | ACCEPT-MODIFIED | §64.10 OC bullet; §66.1 OC rule; G-RET-06, G-GYM-05, G-WAR-04, G-SG-01, HCW1, HCW2 rows; §67.1, §67.2 KILL-RET-ALARM; BD-086, BD-202, BD-215, BD-299 | gates declared one rate only | every statistical gate declares p_good, p_bad and P(pass) at both | §66.1 | FX-EDR-16 boundary world passing | 2.5% world passes | all statistical rows | DERIVATION. Modification: I set a redesign trigger (P(pass) ≥ 0.5 at p_bad or ≤ 0.8 at p_good); lead question Q8 |
| GA-15, GA-16 (12) | ACCEPT | §60.9 `obligation_queue_overflow` (411), related keys | — | subcases of existing codes | §44.11 | — | — | `forl-warrant` | DESIGN |
| GA-17 | ACCEPT | App. F.6 `SubmissionId` sub-block; §57.4 `SimDurationNs` axis-neutral (alias `DurationNs`, lead ruling); §64.4 schema-home pointer; App. A.2 | repeated rules; duration typed as sim-only | one canonical form per rule; only instants carry an axis | §57.4 | a duration rejected on the UTC axis | instant + duration keeps the instant's axis | `forl-types` | DESIGN |
| GA-20 (13) | ACCEPT | G-GYM-01 | compute budget not frozen | `ComputeEntitlement` | §24.9 | — | — | G-GYM-01 | DESIGN |
| GA-21 (12) | ACCEPT | §63.7 audit-visibility bullet; §60.9 `diagnostic_visibility_denied` (301) | full audit receipt visible to callers | `CallerProjection`; inspection scope for `AuditReceipt` | §44.11 | twin worlds distinguishable | identical projections | `forl-warrant` | DESIGN |
| PH-01–PH-03 | ACCEPT | §60.3 `forl-basis`/`forl-balance`; §60.9 102, 105, 917; G-SP-01 FE-35 arm; G-EMS-02; App. F.14 rows 02, 20; BD-376 (new) | atom closure without a stoichiometric matrix; f64 apportionment | `ComponentLayout`, `StoichMatrix` A·N = 0, `ReactionExtent`, `RealizabilityCheck`, exact apportionment; FAME and RD two lump slots (lead ruling) | §13.10, §14.13 (EDR-B) | CH₄ + H₂O → CO + 2 H₂; f64 quota; FX-EDR-02 tie to lower `ComponentIx` | combustion and SMR close | G-SP-01, G-EMS-02, G-PS-01 | DERIVATION |
| PH-04, PH-05 (13) | ACCEPT | G-SUB-THERMO (T-10; T-11 after readmission; lead ruling); G-PS-04 plant-wide arm; §60.9 924; BD-110, BD-285 | heat cards on mixed references | one `EnthalpyReference` (§55.3) | §55.3 (EDR-A) | bare IF97 h at a formation port; −114/+86 pair | ±105 pair | G-SUB-THERMO, G-PS-04 | DESIGN |
| PH-06, PH-08, PH-10–PH-12, PH-14–PH-22, PH-24, PH-25 (12/13/gen) | ACCEPT | §66 arms on G-TANK-01, G-SP-06, G-SR-IDENT-TEST, G-M1-RECON, G-INTEG-02, G-PS-02, G-SUB-OPT; §60.3 `forl-plan`, `forl-qty`, `forl-integrity`, `forl-recon`, `forl-claim` (`InfoKey`, `InfoFiltrationId`, lead ruling); §60.9 933 `execution_projection_missing` (lead ruling); BD-377 (new) | per EDR-B rows | per EDR-B F3–F22 (applied verbatim) | Parts III (EDR-B) | as each row states | as each row states | listed gates | DESIGN; homes are EDR-B's |
| PH-07 | ACCEPT | §60.2 layering paragraph; §60.3 `forl-claim` (`TestMethodId`, `MethodObservable`, lead ruling; `MethodId` retired) and `forl-lab` (Gantry); §60.9 113; App. A.1 cetane index; BD-354, BD-360, BD-370 | properties as method-free numbers | `Claim<MethodObservable>` keyed by `TestMethodId` and edition; no contract→lab edge | §20.13 (EDR-B); §60.2 | D4737 index compared with a D613 spec | same-method comparison | `forl-contract`, `forl-lab` | DESIGN |
| DL-01 | ACCEPT | tmpl §71.1 Prerequisites and Acceptance rows, §70.15; BD-036 | "a WP closes when all its beads close" re-blocks optional work | WP edges descriptive; status derived per scope from receipt predicates; optional/conditional/recurring members never block | §71.1 | BD-287 holding WP-M4-05 | required producer removed still blocks | WP views, `xtask beads import` | DESIGN |
| DL-02 | ACCEPT | tmpl §71.2 rule 1; WP-M0-06, M0-08, M1-08, M1-12, M2-04, M3-03, M4-03, M5-01 headers | WP owner sets missed real production crates | per-bead write sets; WP owner set = their union; `forl-vv` exception never grants production permission | §71.2 | BD-258 in `forl-unitops`; BD-270 in `forl-market` | an unrelated edit fails | BD-036, phase derivation | DESIGN |
| DL-03 | ACCEPT | G-HSE-03 (`:fixture` BD-306, in-season BD-373); G-GYM-10 (`:kernel` BD-319, integrated BD-372); BD-265 + surface/render/clisurf/mcp edges | integrated gates passed against fixtures | separate arms; integrated arm runs on the real producers | §66 rows | a stand-in passing the integrated arm | real producers pass | m1exit, BD-265 | DESIGN |
| DL-04 | ACCEPT | §65.2 `GateBinding.run`; §65.3; §66.1 `GateRunRef`, `ReceiptPredicate`, `ReceiptTerm`; G-M5-AUTH; tmpl §72.2 rules 3, 6, §70.2 rule 5; BD-086, BD-266, BD-273, BD-287 | "bead closed" read as "currently qualified" | immutable scoped `GateRunRef`; append-only execution instances per scope | §66.1 | M4 digest discharging M5; null-dispatch run qualifying an adapter | matching scoped run passes | scheduler, exits | DESIGN |
| DL-05 | ACCEPT | G-M5-AUTH; §67.2 KILL-VV-MUTANT; §64.5; BD-273 | every removed `check()` step had to yield an integrated breach | local proof obligation per step; integrated witness only for non-redundant mutants | §66.6 | two independent checks on one effect | removing both fails integrated | G-M5-AUTH | DESIGN |
| DL-06 | ACCEPT | BD-130 | OPEN-OWN-17 blocked every backend's production pass | it applies only to a non-suite backend such as Clarabel | BD-130 | — | — | BD-130, BD-250 | DESIGN |
| DL-07 | ACCEPT-MODIFIED | §64.7 one-schedule DESIGN and Ready-row; G-M1-ORACLES; G-SUB-THERMO; BD-093, BD-110, BD-285, BD-326 | ORC-18 "source-only at M0–M1 and executable at G-SUB-THERMO" | `SourceVerified` through M1; `Executable` only at the M2 arm (T-8) (lead ruling); dual-scope rows refused | §64.7 / §54.7 | a row requesting both scopes | single-scope row loads | four beads | DESIGN. Modification: my first draft allowed M1 execution; replaced by the lead ruling |
| DL-08 | ACCEPT | BD-036 | replays tested reachability only | seven scenarios with ready, exit, active and withheld sets; typed transition system | BD-036 | a claim activating without current qualification | required producer still blocks | `xtask beads import` | DESIGN |
| A01 | ACCEPT | §66.10 G-XT-01; WP-M3-05; BD-355, BD-358 | decision artifacts built separately | one problem digest compiles four outputs | `forl-compile` (Sightglass) | re-minted unaltered outputs | feasible cargo compiles | m3exit (observed) | HYPOTHESIS until G-XT-01 |
| A02 | ACCEPT | G-XT-02; BD-356, BD-359 | — | experiment design with true costs | `forl-voi` (Retain) | designer ignoring lost production | oracle design | m3exit | HYPOTHESIS |
| A03 | ACCEPT-MODIFIED | G-XT-03 (M1 / M3 / M4 arms); WP-M1-15; BD-354, BD-360, BD-370 | — | method-faithful lab | `forl-lab` (Gantry) + `forl-claim` types | TVP returned as DVPE | ORC-09 CCI 45.200 / 51.727 | m1exit, m3exit | HYPOTHESIS. Modification: types in K0 (lead ruling); M1 slice |
| A04 | ACCEPT-MODIFIED | G-XT-04; §60.3 plan→tankage, market→plan; BD-361 | — | rights graph | `forl-plan` | FX-EDR-11 capacity-blind 10 | private tank rent 10 | m3exit | HYPOTHESIS. Modification: added edges (EDR-C F13) |
| A05 | ACCEPT | G-XT-05; WP-M5-04; BD-357, BD-362 | — | synthesis | `forl-synth` (Revamp) | free steam | manual candidate recovered | m5exit | HYPOTHESIS |
| A06 | ACCEPT | G-XT-06; BD-363 | — | blinded challenge league | `forl-vv` + `forl-baselines` | three planted defects | zero INC0 | m3exit | HYPOTHESIS |
| A07 | ACCEPT | G-XT-07 (§25.10); WP-M4-06; BD-364 | — | fidelity selector | `forl-voi` `fidelity` | uncounted bias | exact continuation | m4exit | HYPOTHESIS |
| A08 | ACCEPT | G-XT-08; BD-365 | — | matched-resource coordination | `forl-gym` + `forl-arena` | larger wake budget (715) | identical-protocol placebo = 0 | m4exit | HYPOTHESIS |
| A09 | ACCEPT-MODIFIED | G-XT-09 (M2 certificate / M4 atlas); WP-M2-06; BD-366, BD-371 | — | data fitness + transfer atlas | `forl-claim` + `forl-calib` | unauthorized data improves a claim | honest record | m2exit, m4exit | HYPOTHESIS. Modification: two arms |
| A10 | ACCEPT-MODIFIED | G-XT-10; WP-M2-06; §60.4 policy `assurance` note; BD-367 | — | assurance and retirement contract | `forl-policy` + `forl-warrant` | approved defective probe executes (FX-EDR-19) | valid policy keeps operating | m2exit (observed) | HYPOTHESIS. Modification: producer on the shared M2 branch (`warrantd` dormant), so the track never waits on a pilot; lead question Q5 |
| A11 | ACCEPT-MODIFIED | G-XT-11; §60.2; BD-368 | — | qualification graph | `forl-contract` + `forl-lab`; `forl-world` consumer (lead ruling) | unqualified top premium | qualified premium reachable | m4exit | HYPOTHESIS |
| A12 | ACCEPT | G-XT-12; §60.3 treasury/capital/flowsheet `frontier`; BD-369 | — | value and resilience frontier | three crates | trapped $30M counted | feasible frontier | m5exit | HYPOTHESIS |
| Repository facts (summary §11) | ACCEPT | §59.6 table (asupersync, fastmcp_rust, frankensqlite, frankenscipy, franken_chemistry plan-only, franken_accounting 13 units without BBL60, franken_mining patterns) | stale prose identities | commit-pinned FACT rows with what each does and does not prove | §59.6 | — | — | FD rows, UA-FORL-14..16 | FACT at the cited commits |
| Delivery clarifications (§5 of the review) | ACCEPT | BD-013, BD-038, BD-280; tmpl §70.3; §70.2 rule 5; §72.2 rule 2 | "10/10"; one gate file; "one acceptance test" | two denominators (accounted-for vs archived); generated gate view over immutable runs; one entry point reporting each arm | tmpl §70, §72 | a metadata record counted as archived bytes | SOURCE_GONE kept visible | WK0 exit | DESIGN |
| EDR-8 (beads) | ACCEPT | BD-352..BD-377 in the EDR-8 order: BD-352 ruling 27; BD-353 fixtures; BD-354..357 scaffolds; BD-358..371 tracks; BD-372, BD-373 DL-03; BD-374 ruling 24; BD-375 P0 rights (lead ruling on EDR-E); BD-376, BD-377 (EDR-B F23) | — | each new bead has a real phase, real deps and a liveness pair | §72.7 | — | — | exits | DESIGN |
| EDR-11 | ACCEPT | tmpl intro; §70.2 rule 11 | — | package order is a claim dependency, not a phase lock | §70.2 | — | — | — | DESIGN |
| EDR-12 | ACCEPT | §65.3; BD-088 | a claim could activate on stale evidence | generated from canonical records; a changed digest invalidates exactly its receipts | §65.3 | stale `GateRunRef` | re-run under new digest | `forl-claims.json` | DESIGN |
| Ruling 23 (BET-01) | ACCEPT | G-SP-07; §67.4 BET-01; BD-155 | case count unfixed [U] | exact binomial; default n = 40, X ≥ 8 (EDR-14 item 7; EDR-A F8) | §3, §66.4 | fewer than n cases | preregistered n-case readout | BD-328 | DERIVATION |
| Ruling 24 (specialty) | ACCEPT | G-M2PUB-SPEC; §69.6 OPEN-SPEC-01; BD-374, BD-236; WP-M2-04 header | L1 card producer [U] | BD-374 produces the lubes/asphalt cards; the rest OPEN-SPEC-01 | §17.12–13 | wrong PI sign (O-12) | PI = −0.791 | BD-236 | DESIGN |
| Ruling 25 (M6) | ACCEPT | G-M6-CALDOWN; §67.2 KILL-M6-L3; §69.6 OPEN-M6-01 | — | per ruling | §66.6 | — | — | m6exit | DESIGN |
| Ruling 27 (§52.6 views) | ACCEPT | BD-352; WP-M0-06 header | — | M0 relayed views with rights tier and notice | §52.6 | planted Tier-C value refused | relayed Tier-A view | BD-297 | DESIGN |
| EDR-14 item 5 (`AxisStamp`) | ACCEPT | §57.4; §62.3 `LogRecord.stamp`; BD-030; App. A.2 | — | stored form on either axis | §57.4 | other-axis as-of filter | round-trip both variants | `forl-types` | DESIGN |
| R5-A F5/F6 (carried) | ACCEPT | BD-030, BD-080 | — | AxisStamp test; DC-SIS gym-verb liveness | beads | DC-SIS gym verb row | unamended defaults load | BD-080 | DESIGN |
| Lead crate-map rulings (codenames) | CLARIFIED | §60.3 (`forl-lab` Gantry, `forl-compile` Sightglass); WP headers | codenames I had guessed | lead codenames | §60.3 | — | — | 01 §0.5 already matches | — |

## 2. Recomputations (python3, scipy)

| Quantity | Result |
|---|---|
| G-RET-06, N = 1,000, CP 95% upper < 5% | accepts ≤ 38 (CP(38) = 0.049513, CP(39) = 0.050634). P(pass): 0.99991 at 2%, 0.994862 at 2.5%, 0.938079 at 3%, 0.413504 at 4%, 0.043348 at 5%, 0.001213 at 6% |
| G-GYM-05, R = 400, CP upper ≤ 2α | accepts ≤ 29 (CP(29) = 0.097539, CP(30) = 0.100355). P(pass): 0.980966 at .05, 0.874908 at .06, 0.329935 at .08, 0.035661 at .10, 0.001276 at .12. An observed-fraction cutoff of .05 passes 0.559112 at .05 |
| G-WAR-04, 300 salts, ≤ 21 misses | P(accept): 0.9999, 0.9514, 0.8056, 0.5577, 0.3049, 0.0458 at catch .97, .95, .94, .93, .92, .90 |
| BET-01 default | n = 40, reject at X ≥ 8: size 0.0419, power 0.81805 at 0.25. Smallest (n, c): 78/13 at 0.20, 40/8 at 0.25, 25/6 at 0.30 |
| G-SG-01 gym arm (lead ruling) | ≥ 36/40: 0.952 at .95, 0.629 at .90, 0.0759 at .80, 0.99995 at .99. The old ≥ 18/20: 0.9245, 0.6769, 0.2061, 0.99900 |
| HCW1 ≥ 4/5 | 0.91854 at 0.90, 0.1875 at 0.50 |
| HCW2 ≥ 14/18 | 0.97181 at 0.90, 0.71635 at 0.80, 0.01544 at 0.50 |
| GA-01 / FX-EDR-03 | 0.989^299 = 0.03661771; 1 − (1 − 0.03661771)^100 = 0.97601908; 1 − 0.05^{1/299} = 0.00996915 |
| Attempt budget | n_T = ⌈ln(α/K)/ln(1 − p)⌉: 59/80/90/104 at 5% and 299/408/459/528 at 1% for K = 1/3/5/10. P(ever falsely qualify), K = 3: 0.04887 (408, 1%), 0.04873 (80, 5%) |
| Planning years at n_T = 408 | 0.3726 (per shift), 1.1178 (daily), 7.846 (weekly), 34.0 (monthly), 1,836 (turnaround every 4.5 yr). At 299: 0.2731 / 0.8192 / 5.75 / 24.92 / 1,345.5 |
| Confidence sequence, λ = ln 2 | clean units 119.83 → 120 (5%), 599.15 → 600 (1%). Extra units per failure: 27.73 (5%) and 138.63 (1%). Exact OC at 1% over 3,650 units: 0.90366 at 0.5%, 0.04399 at 1% |
| GA-02 / FX-EDR-04, alternating | P(all 299 clean) = 0.98² = 0.9604 vs 0.98^299 = 0.00238. Simulated lag-1 correlation: −0.002 (alternating) vs 0.99664 (half-block); half-block same-state pair share 297/298 = 0.99664 |
| Calibration TOST, 90% CP | ±8 points ([0.72, 0.88]): n = 300 gives 0.91721 at .80 (edges 0.03945 / 0.04931); n = 750 gives 0.99976. ±5 points ([0.75, 0.85]): n = 750 gives 0.91446 (edges 0.04453 / 0.04306); n = 300 gives 0.38479 (edges 0.04190 / 0.04453) |
| GA-10 | 3.15819291, 0.90483742, 0.57300959 |
| FX-EDR-10 | 1 − e⁻² = 0.8646647; at 0.1/yr: 0.0951626 |
| FX-EDR-14 | (2·42·2.50 + 42·3.00 − 3·80)/3 = $32.0/bbl |
| FX-EDR-02 | X = 2⁵⁴ − 1 = 18,014,398,509,481,983; X//2 = 9,007,199,254,740,991; float(X) = 2⁵⁴ (True) |
| Mutants 0/100 | 1 − 0.05^{1/100} = 2.95% |
| FX-EDR-07 | Δ `OwnerValue` = 103 − 100 − 1 = +2 |

## 3. Cross-part follow-ups (6)

| # | Target file (group) | Exact quoted anchor | Replacement | Finding |
|---|---|---|---|---|
| X1 | `03_partIII_a.md` §14.10 (EDR-B) | "`Extensive{by: Mass\|StdVolume\|Moles\|Energy}` (StdVolume needs a shrinkage card)," | "`Extensive{by: Mass\|Moles\|Energy}`, `StdVolume{shrinkage: ShrinkageCardId}` (the one canonical `Additivity` enum, §57.4; EDR C07)," | C07 |
| X2 | `10_partVII_appI.md` §52.6 (EDR-E) | "relays NRC reports and FIRMS detections, which are Tier A, under GRD-PUB-02." | append " BD-352 builds the M0 product views (ruling 27), and BD-375 records the P0 rights determinations for `ST-01`, `ST-02`, `ST-11`, `ST-25` and `ASY-12` (OPEN-DATA-02; FE-37)." | ruling 27; CD-03 |
| X3 | `09_partVI.md` §45.11 (EDR-E) | "7. **Phase.** M2-PILOT." | "7. **Phase.** M2-PILOT for a real target package; the gym-lane first deliverable (BD-367) runs on the shared M2 branch with `warrantd` dormant and is observed at the M2 exit (§60.4)." (pending Q5) | A10 |
| X4 | `08_partV.md` G-SG-01 rows (EDR-D; the lead said it mirrors at close) | "A fresh agent with only `robot_docs` completes 20 gym tasks: ≥ 18 correct, 0 hard violations, 0 out-of-class reads (FE-03)" | "A fresh agent with only `robot_docs` completes 40 gym tasks: ≥ 36 correct, 0 hard violations, 0 out-of-class reads (FE-03; lead ruling)" | GA-14 |
| X5 | `08_partV.md` OC table (EDR-D) | "\| G-SG-01 gym arm (canonical row §66.4; mirror) \| ≥ 18 of 20 tasks correct \| per-task success .95 → **0.925**; .99 → **0.999** \| .90 → **0.677**; .80 → **0.206** \|" | "\| G-SG-01 gym arm (canonical row §66.4; mirror) \| ≥ 36 of 40 tasks correct (lead ruling) \| per-task success .95 → **0.952**; .99 → **1.000** \| .90 → **0.629**; .80 → **0.076** \|" | GA-14 |
| X6 | `08_partV.md` (EDR-D) | "- **G-SG-01's gym-arm design point is OPEN for the lead.**" (the whole bullet, through "its canonical row is §66.4's (EDR-F follow-up).") | "- **G-SG-01's gym arm (lead ruling).** ≥ 36 of 40 gym tasks, the surface arm's design (p_good 0.95, p_bad 0.80): P(pass) 0.952 at 95%, 0.629 at 90%, 0.076 at 80%; the old ≥ 18 of 20 passed an 80%-competent agent 0.206 of the time (§66.4)." | GA-14 |

**Other groups' follow-ups to EDR-F.** These were applied, verified, or need no action:
- **EDR-A:** F1–F9 applied. F10 (05 line 257) was already applied by EDR-B.
- **EDR-B:** F1–F23 applied (F15 and F21 under the lead's rulings).
- **EDR-C:** F1–F15 applied.
- **EDR-D:** F1–F18 and F23 applied.
- **EDR-E:** F1–F21, F23 and F24 applied. F22 was already applied.

## 4. Lead questions

1. **Refusal keys are subcases, not new codes.** All EDR keys in §60.9 map to existing parent codes:
   - `reservation_conflict` goes to 306 (exit 6);
   - `avoidability_witness_missing` goes to 704 (exit 3);
   - `execution_projection_missing` goes to 933.

   Do you confirm that no new code is minted?
2. **`VvClaimKind`.** App. A.2 keeps §64.2's verification kind as `VvClaimKind`, a separate type from the
   evidence-model `ClaimKind`. Do you confirm the rename?
3. **G-XT-03's M1 arm.** It is registered at M1 (BD-360) and observed at ⟦m1exit⟧, with M3 and M4 arms after. Is an M1
   observed arm wanted, or should the track start at M3?
4. **DL-03 arm suffixes.** I used `G-GYM-10:kernel` (BD-319) and integrated (BD-372), and `G-HSE-03:fixture`
   (BD-306) and in-season (BD-373). Are these the canonical arm names?
5. **G-XT-10's producer.** BD-367 is on the shared M2 branch, but the home section §45.11 says M2-PILOT. The check
   passes because M2 ≤ M2-PILOT. Should the gym-lane deliverable stay pilot-independent (follow-up X3), or move into
   the conditional pilot WP?
6. **Ruling 24.** BD-374 (`speccards`) is a new bead producing the M2′ L1 lubes and asphalt cards in WP-M2-04, which
   now names `forl-unitops` `specialty-l1`. Is that the intended producer?
7. **G-GYM-04's phase cell.** I kept it as "both" to avoid a late producer. Confirm.
8. **OC redesign trigger (GA-14).** §66.1 says a statistical gate is redesigned if P(pass) ≥ 0.5 at p_bad or ≤ 0.8
   at p_good. These thresholds are mine. Do you accept them?
9. **P0 rights bead (BD-375).** It is WK0 and depends on `own`, `src` and `counselterms` (BD-342). Its dependents
   are BD-312, BD-068, BD-352 and BD-296. Should the WK0 exit also record it?

## 5. Check outputs

**Before** (start of the round):
- gen: beads 351, edges 1082, wps 47, chain 52, roots 18.
- check_beads: cycles 0, later-phase deps 0.
- check_gates:
  - register 228 gates, aliases 30, index 224, gate= keys 284, kills 41;
  - all failures 0;
  - `warning_gate_row_without_liveness` 75 of 284.

**After.** `python3 gen_partXI/gen.py 14_partXI.md && python3 check_beads.py && python3 check_gates.py && python3 assemble.py --check-only` exited with status 0:

```text
beads 377 edges 1205 wps 52 chain 52 roots 18
phase {'WK0': 42, 'M0': 84, 'M1': 145, 'M2': 25, 'M2-PILOT': 9, 'M2-PUBLIC': 8, 'M3': 25, 'M4': 21, 'M5': 11, 'M6': 7}
dups [] unknown_deps [] cycles 0 weak_acceptance []
deps_on_later_phase 0 []
register gates 240 {...}; aliases 30; index ids 236; beads 377; gate= keys 300
missing_producer 0 []
late_or_absent_producer 0 []
alias_and_canonical 0 []
ghost_index_ids 0 []
gate_key_not_in_index 0 []
warning_unphased_rows 0 []
warning_gate_not_named_in_producer_row 0 of 300 keys []
kills 41; decider keys 41
warning_kill_undecided 0 []
warning_kill_not_named_in_decider_row 0 []
warning_kill_decider_late 0 []
warning_kill_key_not_in_register 0 []
warning_kill_phase_unparsed 0 []
warning_gate_row_without_liveness 56 of 300 keys [...]
promoted_failures False
sections found 72; missing []; duplicates []; out-of-order []
appendices ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L']; missing []
EXIT=0
```

## 6. Agreement lists

**Wholeheartedly agree:**
- C03, C06, C07, C08, C09, C10, C11, C13;
- CD-02, CD-03, CD-05, CD-06, CD-07, CD-09, CD-11, CD-12, CD-13, CD-15, CD-17, CD-18, CD-19, CD-20, CD-21;
- GA-01, GA-02, GA-03, GA-04, GA-05, GA-06, GA-07, GA-09, GA-10, GA-11, GA-12, GA-13, GA-15, GA-16, GA-17, GA-20,
  GA-21;
- PH-01–PH-08, PH-10–PH-12, PH-14–PH-22, PH-24, PH-25;
- DL-01–DL-06, DL-08;
- A01, A02, A05, A06, A07, A08, A12;
- the repository facts, the delivery clarifications, EDR-11 and EDR-12.

**Somewhat agree (with reason):**
- **C05.** The plan already excluded a record's own digest (§62.3). I added only the ClaimId construction and the
  decode-and-validate rule.
- **C12.** I adopted the runner-neutral receipt. DSR is a candidate to evaluate, not a decision this plan can take.
- **C14.** The semantic fixtures and generated registries are right. Compiling all prose from one source is a
  tooling programme beyond a planning round. L-PRED and the fixtures carry the guarantee meanwhile.
- **CD-22.** Item 6 amended the existing OPEN-DEL-01 row rather than minting a duplicate.
- **GA-14.** The OC rule is right. The numeric redesign trigger is mine (Q8).
- **DL-07.** The review's point is right. The lead's schedule (`Executable` only at the M2 arm) replaced my first
  M1 draft.
- **A03, A04, A09, A10, A11.** Each needed a narrow layering, edge or phase modification (see rows), not a change of
  intent.

**Disagree (with reason):** none. Where the review's literal construction was wrong in its integration (the FX-EDR-04
half-block wording), the lead's alternating construction was applied and recomputed. No finding was rejected.
