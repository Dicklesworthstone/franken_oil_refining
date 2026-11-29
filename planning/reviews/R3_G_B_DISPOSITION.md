# Round 3 disposition · G-B · Parts V–VII and Appendix I

Integrated in `08_partV.md`, `09_partVI.md` and `10_partVII_appI.md`. The four review files contain 83 proposals. The table records direct edits, checked canonical homes and outgoing work. Cross-part replacements are handoffs to the owning group. Part XI rows are verify-after-regeneration anchors, with the corresponding generator sources identified below.

All numbered headings, part headings and Appendix I headings match the `pre_R3` backups. The plan’s FACT, DESIGN, HYPOTHESIS, TARGET, OPEN, TOY and [U] labels are retained. The referenced `R3_III_IV_DISPOSITION.md` was absent at review intake. I checked the live part sources and the assembled plan for the affected R3-cod_1 design references. Open external dependencies are called out below.

## Proposal dispositions

| ID | Severity | Verdict | Reason | Sections |
|---|---|---|---|---|
| R3-agy_1-01 | Critical | Applied | ActorPort stays in the K contract. The adapter implements the U-layer surface trait in the surface crate. | §34.7, §41.6 |
| R3-agy_1-02 | Critical | Applied with changes | Bounded exact-rational M0 disclosure audit refuses uncertified extrema with 513. The admitted optional M1 solver is separate. | §52.5 |
| R3-agy_1-03 | Critical | Applied | Register the CLI-only public-key release path at M0 and retain INV-WAR-14’s atomic single-use check. | Part VI phase table, §44.3, §44.9 |
| R3-agy_1-04 | Critical | Applied with lead ruling | Tenant-to-region records use S0 IDs and parsing. M2-PILOT is the integrity gate phase. | §47.5, §47.9 |
| R3-agy_1-05 | Critical | Routed | Fix three Part XI execution-graph defects (`BD-001` Day-1 deadlock, `BD-096` bypassing `BD-281`, `BD-249` trigger/dependency mismatch) | Other owners 14 |
| R3-agy_1-06 | Critical | Routed | Decouple mandatory M4–M6 exit blockers from "observed, never blocking" `WP-M2-04` (`M2-PUBLIC`) beads | Other owners 14, 13 |
| R3-agy_1-07 | High | Applied with changes | The runtime baseline runs in forl-baselines. Dev parity stays on FD-17. The M2 gate needs a distinct ID from the giveaway gate. | §35.6, §35.12 |
| R3-agy_1-08 | High | Routed | Close ghost/desynced gates (`G-INTEG-06`, `G-WAR-07`) and repair `gen_partXI/gen.py` + `check_gates.py` blind spots | Other owners 05, 13, 14 |
| R3-agy_1-09 | High | Routed | Remove direct single-bead self-contradiction in `BD-017` on `G-M0-FIDELITY` | Other owners 14 |
| R3-agy_1-10 | High | Routed | Sync `BET-05` falsifier across Part III-a and `BD-157`, and fix broken `(§23)` citation in Part I | Other owners 01, 03, 14 |
| R3-agy_1-11 | High | Routed | Resolve three-way `UnitKind` enum contradiction (22 vs 23 vs 25 variants) | Other owners 04 |
| R3-agy_1-12 | High | Applied with changes | Project the canonical §15.8 CVC and preserve archetype, assay and marker on the view. A validated projection keeps its evidence lane. | §52.2 |
| R3-agy_1-13 | High | Routed | Add missing Cargo dependencies in `§60.3` for `forl-unitops` (`ConstraintPassport`) and `forl-arena` (`runtime`, `wire`) | Other owners 12 |
| R3-agy_1-14 | High | Applied | Synchronize doctor, schema policy-catalog and decision-class references. | §41.3, §41.5, §41.11 |
| R3-agy_1-15 | High | Routed | Fix five pre-R2 contradictions left unsynced (`DC-REG`, `FORL-REF-811`, `LCFS/CFR` phase, `OPEN-TIE-01`, `fmine-lp` role) | Other owners 07, 01, 06 |
| R3-agy_1-16 | High | Routed | Unify divergent duplicate Rust definitions for time types (`ClockDecl`/`ClockPeriod`) and solver receipts (`PlanningProblem`/`SolverClaim`/`SolveReceipt`) | Other owners 06, 12 |
| R3-agy_1-17 | High | Applied | Use the canonical ExploitReport, SealedTruth and InformationOption definitions. §51.3 already holds CompiledArchetype. | §36.4, §40.2, §43.3, §51.3 |
| R3-agy_1-18 | High | Applied with lead ruling | Align COA attribution, forecast consumers and Appendix C citation. F7r remains Internal. | §48.3, §51.2, §52.4, App. I |
| R3-agy_1-19 | Medium | Routed | Dedupe Appendix G.1 (`UA-FORL-20..30`) and G.2 (`FD-01..22`) against `§56.1` and `§59.3` | Other owners 15 |
| R3-agy_1-20 | Medium | Routed | Dedupe Determinism Classes (`C0`–`C4`) and Three-Verifier Split between Part IX (`§61.5`, `§63.4`) and Part X (`§64.8`) | Other owners 13 |
| R3-agy_1-21 | Medium | Canonical source checked | Part V retains the seal recipe and its context. Part IX can point here while keeping custody policy. | §40.2 |
| R3-agy_1-22 | Medium | Canonical source checked | Keep the full decision table in Part VI and route the other copy to G-D. | §46.4 |
| R3-agy_1-23 | Medium | Routed | Complete the `registries/` inventory in Part IX `§60.7` and assign creator beads in `BD-032` | Other owners 12, 13, 14 |
| R3-agy_1-24 | Medium | Applied with changes | Use shared S0 AccessClass and a UTC instant type distinct from simulation time. The E-layer observation crate cannot own a type needed by K. | §35.3, §44.3, §47.2 |
| R3-agy_1-25 | Medium | Routed | Fix three Part XI bead snags (`BD-095` `NotTriggered` clause, `BD-296` `(a)–(h)` title, `BD-301` missing `BD-122` edge) | Other owners 14 |
| R3-agy_1-26 | Medium | Applied | Point AuditCostColumns to §37.9. | §35.7 |
| R3-agy_1-27 | Medium | Applied | Replace obsolete drafting and workspace references with plan sections and the in-tree generator. | §38.7, §39.5, §48.2, §49.8, App. I |
| R3-agy_1-28 | Medium | Applied | Use ratified classes and their actual homes. | §35.2, §38.5, §41.5, §43.3 |
| R3-agy_1-29 | Low | Routed | Fix broken Markdown code-span/table syntax (`` `seed-v1§ ``) in Part I `§1.7` | Other owners 01 |
| R3-agy_1-30 | Low | Routed | Fix `R0 parity` typo to `RCN0 parity` in Part III-d `§27.8` | Other owners 06 |
| R3-cc_A-01 | Critical | Applied with lead ruling | Both surfaces refer to §29.1 netbacks and spot sensitivity. The §15 worked-card rewrite and Slate objective are handed off. | §41.5, §52.2 |
| R3-cc_A-02 | High | Applied with lead ruling | Distinguish engine correctness on sealed parcels from predictive rank against public slate changes. G-D owns the gate and producer. | §52.2 |
| R3-cc_A-03 | High | Routed with lead ruling | The custody human act applies at transfers. Route typed internal posting and valuation to Parts III–IV and the generator. | §39.5, §46.2 (authority context) |
| R3-cc_A-04 | High | Routed | The CoA state machine, 403, `OffSpecCase` and the gym HA-COA-RELEASE principal have no bead and no gate | Other owners 13, 05, 14, 01 |
| R3-cc_A-05 | High | Applied with changes | Bind the engines to surface verbs and add ModelUpdate receipt requirements. Route producer and competence coverage. | §41.5, §41.11 |
| R3-cc_A-06 | High | Applied with lead ruling | Expose the analyzer–lab bias with σ and k. Route the measured power, positive control, placebo and FOIL-4 to the first-lever gate. | §38.5, §41.5 |
| R3-cc_A-07 | High | Applied | The M1 example itself uses two certified case solves. Keep the M2 what-if sensitivity with its budget. | §43.6 |
| R3-cc_A-08 | High | Routed with local reference | Reference the independent accounting gate and preserve method-correct financial-close verdicts. | §35.12, §46.2 |
| R3-cc_A-09 | Medium | Routed | NS-02 promises a five-way split the planner cannot get at month close; §27.0's phase disagrees with G-SG-06 | Other owners 01, 06 |
| R3-cc_A-10 | Medium | Applied with changes | Use the shared §15.8 card. Route per-term ClaimRefs, EvidenceClass and LaneSet to its canonical schema. | §52.2 |
| R3-cc_A-11 | Medium | Applied | Use truth-cash/mark skill and accounting-only Controller observations. Qualify C4 through actual gates. | §35.2, §35.12 |
| R3-cc_A-12 | Medium | Routed | §60.9 lands 821–852 at M3–M4, but 821 and 851 are used at M1 and 822 at M2 | Other owners 12 |
| R3-cc_A-13 | Medium | Routed | NS-01's "refusal if the assay is missing" has no code | Other owners 03, 12, 14 |
| R3-cc_A-14 | Medium | Routed | Sanctions screening (INV-REG-04, 813) has no bead and no gate | Other owners 14 |
| R3-cc_A-15 | Low | Routed | The calibration gap is defined in a circle | Other owners 06 |
| R3-cc_A-16 | Low | Applied | Assign the simulated period lock. Gym books carry no SEC or NI 52-109 certification. | §39.5 |
| R3-cc_B-01 | Critical | Applied with lead ruling | Enable A1 capital workflows. Measure skill with a paired, weighted mean over sealed regime strata and preserve exact exposure/windfall reconciliation. | §35.2, §37.8, §38.2, §38.5, §46.2 |
| R3-cc_B-02 | Critical | Applied with lead ruling | Limit principal inputs to the evidence pack and public lane. Model error and latency, then measure against truth evaluator-side. Keep the 300/21 gate. | §35.7, §39.5, §44.3, §45.4, §45.9, §46.2 |
| R3-cc_B-03 | High | Applied with lead ruling | Warrant derives class from effect content and verified register facts. Reuse 302 for the class-scope refusal and add fixtures. | §44.3, §44.6 |
| R3-cc_B-04 | High | Routed | The turnaround studio (IW-08) has no gate and no bead. G-M4-SCHED tests crude scheduling, not RCPSP. | Other owners 05, 13, 14 |
| R3-cc_B-05 | High | Applied with changes | Survival weighting is the default for the capped geometric check. Retain DrawnH for fixture comparison. Separate design tail mass from observed censor counts. | §37.6 |
| R3-cc_B-06 | High | Routed | The renewable-diesel conversion has no value model. Its two largest lines, feedstock and credits, lack a factor or an edition at the phase where its stress module ships. | Other owners 07, 14 |
| R3-cc_B-07 | High | Routed | NS-06 and NS-07 name gates that do not measure them, and NS-07 names the wrong decision object. | Other owners 01 |
| R3-cc_B-08 | High | Routed | OPEN-MKT-09's fail-closed default makes the RIN price predictable, which §37.8 calls a world defect. | Other owners 07, 13 |
| R3-cc_B-09 | Medium | Routed | A turnaround has two decision objects, two classes and two seats. | Other owners 07 |
| R3-cc_B-10 | Medium | Applied | Register DoA and board acts and simulate them through an A1-separated capital principal. | §39.5, §44.6–§44.7, §46.2 |
| R3-cc_B-11 | Medium | Applied | A1-capped cards can cite qualified gym evidence as advisory information. | §43.3 |
| R3-cc_B-12 | Medium | Applied | Give Hse the controllable RIN-loss KPI and keep gross obligation and position timing in their score columns. | §35.2 |
| R3-cc_B-13 | Medium | Routed | The (30.6) hard limits have no known-answer test before M3. The M1 bead tests only the double charge. | Other owners 14, 13 |
| R3-cc_B-14 | Medium | Routed | G-M4-CAP's hindcasts are unnamed. The plan's own public record supports a renewable-diesel conversion and reversion set. | Other owners 13, 07 |
| R3-cc_B-15 | Low | Routed | "Promotion candidate" is ambiguous for classes that can never be promoted. | Other owners 05 |
| R3-cc_B-16 | Low | Routed | §30.8 calls DC-RIN-RETIRE "A2", and §44.6 calls it "A2-draft". | Other owners 07 |
| R3-cc_B-17 | Low | Routed | J.2 points to J.3 for "$5–30M/yr", but J.3 does not contain it. | Other owners 15 |
| R3-cc_C-01 | Critical | Applied with lead ruling | Add the Researcher/Entrant group outside seat caps. Register actionable study, confirmation and cutoff fixes. | §40.8, §41.1, §41.3, §41.5, §41.11 |
| R3-cc_C-02 | Critical | Applied with lead ruling | Define (37.4) exposure and (37.5) skill. Rank the skill bound and exercise FOIL-7 cash/position reconciliation. | §37.8–§37.9, §38.2, §40.4 |
| R3-cc_C-03 | High | Canonical source checked | Keep the paired ε-bound rule and route each obsolete FOIL-7 pass description. | §37.8 |
| R3-cc_C-04 | High | Applied | Activate FOIL-7 on M1 physical levers and stage later RIN/hedge verbs. Make position bounds apply-time requirements. | §36.8, §37.7 |
| R3-cc_C-05 | High | Applied with lead ruling | The shared company CrudeTrader owns crude allocation and uses the company-scoped solver under the company wall. | §39.5, §41.5 |
| R3-cc_C-06 | High | Applied with changes | Scored arms use powered levers. End-to-end arms enable phase- and authority-eligible decisions and remain unranked. | §38.5, §39.5 |
| R3-cc_C-07 | High | Routed with local reference | Size and score the full company claim here. Route the mixed-cast fallback wording to the bet and its producer. | §38.5, §39.5 |
| R3-cc_C-08 | High | Applied with changes | Use same-wake redelivery, one committed batch, signed usage and separate wall telemetry. Replays use the recorded terminal outcome. | §37.9, §40.6, §41.5 |
| R3-cc_C-09 | High | Applied | Expose the score contract and role-specific cold-start bundles. | §41.7 |
| R3-cc_C-10 | High | Canonical source checked | The existing holdout rule stays the source of truth. Route pre-authoring seal and implementation edges. | §49.8 step 3b |
| R3-cc_C-11 | Medium | Applied | Adopt explicit zero-tolerance and paired commercial noninferiority rules with witnessed forced outcomes. | §37.7 |
| R3-cc_C-12 | Medium | Applied | Size NS-12 on four years and account for company-role calls. | §35.8 |
| R3-cc_C-13 | Medium | Applied with changes | Use W1 for a budgeting prior, pilot the declared W2 design and size independent seed parents with the effective α. | §38.5, §39.5 |
| R3-cc_C-14 | Medium | Routed | NS-04 promises M1 what the arena ships at M2 | Other owners 01 |
| R3-cc_C-15 | Medium | Applied | Enable M1 Real analyst sessions to query public-archetype CVCs under existing rights and publication rules. | §41.5, §41.7, §52.2 |
| R3-cc_C-16 | Medium | Routed | the ARCHIVE pattern omits the terms snapshot that arm 00a requires | Other owners 14 |
| R3-cc_C-17 | Medium | Routed | BD-004 omits the ICR extraction that M0 parses | Other owners 14 |
| R3-cc_C-18 | Medium | Applied with changes | Specify the counsel packet and decide-by requirement while letting G-D choose the new bead ID. | §52.6 |
| R3-cc_C-19 | Low | Routed | rule 8's scratch rule vs the archive's non-scratch copies | Other owners 14 |
| R3-cc_C-20 | Low | Applied | Add EIA-782/821 as a WK0+ candidate. Freeze no availability claim before fetch. | §48.17, §49.7 |

## Recomputations

Python 3 evaluated these fixtures from the reviews and plan. The estimates retain the plan’s TOY or [U] status where applicable.

| Items | Inputs and result |
|---|---|
| R3-cc_A-01 | The RVO-only TOY card adds 0.70 × $9.31 = $6.5170 and 0.85 × $9.31 = $7.9135 to reconstruct the spot sensitivity. Netback headroom is $0.60 vs $0.40, favouring heavy sour by $0.20. Spot headroom is $7.1170 vs $8.3135, favouring light sweet by $1.1965, about 4.79× δ = $0.25. |
| R3-cc_A-02 | Normal binomial SE for 90% coverage on 200 parcels is 2.121 percentage points. The proposed 85–95% range applies to that declared coverage fixture. |
| R3-cc_A-06 | The z-sums are 2.801585 and 3.857381. At σ/δ = 4 the corresponding counts are 125.582 and 238.070 equivalent days. The TOY $0.525/bbl control needs 4.556 equivalent dev days, or 9.11–22.78 operating days at ×2–5. Flagship years on the 365-day convention are 1.30–3.26. |
| R3-cc_A-07 | For the M1 scenario values, expected buy is $0.275M, value after the check is $0.740M and gross EVSI is $0.475M. Break-even derate probability is 1/2.90 = 0.344828. The 650 kbbl notional at $70/bbl is $45.5M. The M2 sensitivity’s eight × 0.6 s is 4.8 s and floor(5 × 8 / 0.6) = 66. |
| R3-cc_A-08 | 374/308 = 1.2142857, 28 × 374/308 = 34. Reserve is 374 − 314 = $60M, LCM 266 − 228 = $38M, liquidation 48 − 36 = $12M and 21% × $60M = $12.6M. The planted results are 238 + 34 = $272M and 374 − 308 = $66M. |
| R3-cc_B-01 | At γ = 1/1.08 and beginning-period weights γᵗ (t = 0..14), the TOY PV δ is $462.21185M. Paired annual σ = $300M gives PV σ = $753.77163M (i.i.d.) and $1,583.12643M (AR(1), ρ = .7). (38.1) gives 20.87397–92.07818 dev and 39.57150–174.55572 flagship paired seasons before rounding. Actual whole-seed minima are 21–93 and 40–175 respectively before further design effects. Nested regime draws do not increase seed N. End-period weights scale δ and σ by the same γ and leave N unchanged. |
| R3-cc_B-02 | Sum the Binomial(n, 1−c) mass through the allowed miss count. At c = .95/.93/.90, 300/21 gives .951421/.557724/.045806. The 200/12 diagnostic gives .796484/.351267/.032047. At .95, 29/0 gives .225936. |
| R3-cc_B-05 | Reliability TOY at monthly γ = exp(−.08/12): uncapped PV $125.417M, SD $154.198M drawn and $63.950M weighted, variance ratio 5.81397. The $10M/month mean, $20M/month noise case gives 76.49529 uncapped. At c = 691, E[min(H,c)] = 148.9978 and run length is 4.63765×; capped ratios are 5.44182 and 69.60308. At annual γ = 1/1.08, c = 60 and E[min(H,c)] = 13.36668. |
| R3-cc_C-02 | 1 MMbbl × $16/bbl is $16M, and an isolated constant-position price change from $64 to $80 allocates the full $16M to exposure at D = 1. At 200 kb/d × 365 days, $0.10–0.30/bbl is $7.3–21.9M/year. At 30 independent seeds, exposure SE is $2.921M, with approximate .05/.01 upper limits of $4.80M/$6.80M around zero. |
| R3-cc_C-12 | 391 × 16,500 = 6,451,500 tokens per site-year. 30 × 4 × 3 = 360 site-years cost 2,322,540,000 tokens. At 21 × 16,500 × 120 the company calls add 41,580,000, for 2,364,120,000 total. The 60- and 180-site-year cases give 387,090,000 and 1,161,270,000 site-level tokens. |
| R3-cc_C-13 | z(.995) + z(.90) = 3.85738087. N = ceil((3.85738087 σ_paired/δ)²) at nominal α; use the corresponding z-sum at the effective endpoint α. The W2 dev pilot supplies σ and the model, role and seed design supplies cost. |

## Cross-part follow-ups

For each target, the quoted anchor is an exact source line or exact substring. Consolidated line numbers, where given, are from the pre-integration assembled plan. Concurrent revisions may move an anchor while preserving its meaning. Source diffs below are replacement wording for the owning group. Merge overlapping arms and regenerate Part XI from its sources. The new gate and bead names in these handoffs are allocation requests. Semantic bead placeholders distinguish collisions between review drafts.

### agy_1

#### R3-agy_1-01

Keep ActorPort in the established K-layer forl-gym-contract. U owns the adapter and trait implementation. Check absence of an E → U edge.

**`12_partIX.md`**

§60.3 The crate table (assembled line 14390) 

````text
| forl-surface | U | Sightglass | verb and question registry, envelopes, flags; `SurfaceBackend` (`WireBackend`; `ActorPortBackend` lives in `forl-gym`) | warrant, gym-contract, claim, registry, wire | — | M1 | 6–10 |
````

```diff
-| forl-surface | U | Sightglass | verb and question registry, envelopes, flags; `SurfaceBackend` (`WireBackend`; `ActorPortBackend` lives in `forl-gym`) | warrant, gym-contract, claim, registry, wire | — | M1 | 6–10 |
+| forl-surface | U | Sightglass | verb and question registry, envelopes, flags; `SurfaceBackend` (`WireBackend` and `ActorPortBackend` over `gym-contract::ActorPort`, preserving L-1 and INV-OWN-03) | warrant, gym-contract, claim, registry, wire | — | M1 | 6–10 |
```

**`14_partXI.md`**

§72.7 WP-M1-12 (also update planning/plan_parts/gen_partXI/beads_b.txt L462 `surface`) (assembled line 17644) 

````text
| BD-196 | 0 | `forl-surface`: verb and question registry, envelopes, flags (FE-22) | BD-080, BD-140, BD-046, BD-032, BD-045 | ≤ 7 tools per cluster; `what_binds` is a non-`ask` verb reachable with `ask` flagged off; `warrant_show` appears once. Test `SurfaceBackend`, `WireBackend` and the gym-owned `ActorPortBackend` through the same envelopes. | e2e |
````

```diff
-| BD-196 | 0 | `forl-surface`: verb and question registry, envelopes, flags (FE-22) | BD-080, BD-140, BD-046, BD-032, BD-045 | ≤ 7 tools per cluster; `what_binds` is a non-`ask` verb reachable with `ask` flagged off; `warrant_show` appears once. Test `SurfaceBackend`, `WireBackend` and the gym-owned `ActorPortBackend` through the same envelopes. | e2e |
+| BD-196 | 0 | `forl-surface`: verb and question registry, envelopes, flags (FE-22) | BD-080, BD-140, BD-046, BD-032, BD-045 | ≤ 7 tools per cluster; `what_binds` is a non-`ask` verb reachable with `ask` flagged off; `warrant_show` appears once. Test `SurfaceBackend`, `WireBackend` and `forl-surface`'s `ActorPortBackend` (over `forl-gym-contract::ActorPort`, L-1 clean) through the same envelopes. | e2e |
```


Generator anchors

- `gen_partXI/beads_b.txt` BD-196 — ``@ surface | 0 | war gymc claim registry wire | e2e | id=196``

#### R3-agy_1-02

**`13_partX.md`**

Anchor

````text
| G-DATA-GUARD-01 | M0 | I |
````

Add a GRD-PUB-03 bounded exact-rational extrema fixture that exercises honest, multi-way disclosure, uncertified and exhausted-budget cases. M0 proves no edge to forl-opt. Withholding uncertified output uses 513 and the tie/attribution conditions of §52.5.

**`gen_partXI/beads_a.txt`**

Anchor

````text
@ pubrec | 0 | pubtab livedep | gate refusal | id=297 gate=G-DATA-GUARD-01,GRD-PUB-01,GRD-PUB-02,GRD-PUB-03,GRD-PUB-04,GRD-PUB-05,GRD-PUB-06
````

Add the §52.5 rational-interval audit data and the M0 cargo-tree receipt to BD-297. Preserve the main guard and pure-relay control.

#### R3-agy_1-03

**`12_partIX.md`**

§59.3 Foundation dependency ledger (assembled line 14258) 

````text
| FD-21 | one signature crate (algorithm by ADR; Ed25519 a candidate; suite precedent `ed25519-dalek =3.0.0` in frankensearch) | `forl-signer`, `forl-verify`, `forl-warrantd` | pin; non-suite: provisional for non-durable M0–M1 keys; durable signing waits on OPEN-OWN-19 (§69.2) | G-WAR-02, G-SEC-01 | M0 dev keys only, non-durable (§63.3) |
````

```diff
-| FD-21 | one signature crate (algorithm by ADR; Ed25519 a candidate; suite precedent `ed25519-dalek =3.0.0` in frankensearch) | `forl-signer`, `forl-verify`, `forl-warrantd` | pin; non-suite: provisional for non-durable M0–M1 keys; durable signing waits on OPEN-OWN-19 (§69.2) | G-WAR-02, G-SEC-01 | M0 dev keys only, non-durable (§63.3) |
+| FD-21 | one signature crate (algorithm by ADR; Ed25519 a candidate; suite precedent `ed25519-dalek =3.0.0` in frankensearch) | `forl-signer`, `forl-verify`, `forl-warrantd`, `forl-warrant` (public-key verification only, consumed by `forl-cli` `warrant release` under INV-WAR-14) | pin; non-suite: provisional for non-durable M0–M1 keys; durable signing waits on OPEN-OWN-19 (§69.2) | G-WAR-02, G-SEC-01 | M0 dev keys only, non-durable (§63.3) |
```

§60.3 The crate table (assembled line 14392) 

````text
| forl-cli | U | Sightglass | robot-mode CLI, §60.9 exit codes | registry, store, types, wire; surface (M1) | — | M0 | 4–8 |
````

```diff
-| forl-cli | U | Sightglass | robot-mode CLI, §60.9 exit codes | registry, store, types, wire; surface (M1) | — | M0 | 4–8 |
+| forl-cli | U | Sightglass | robot-mode CLI, §60.9 exit codes, `warrant release` in-process A2 verifier (INV-WAR-14, public keys only, zero edge to `forl-signer`) | registry, store, types, wire, warrant; surface (M1) | — | M0 | 4–8 |
```

**`14_partXI.md`**

§72.7 WP-M0-10 (also update planning/plan_parts/gen_partXI/beads_a.txt L485 `cli`) (assembled line 17429) 

````text
| BD-101 | 0 | `forl-cli` M0: robot mode, §60.9 exit codes, `forl doctor`, `forl assure public`, `forl ingest run` (Admin verbs with M0 phase and cli_path, INV-SG-1) | BD-032, BD-034, BD-031, BD-018, BD-027, BD-045, BD-062 | Every refusal prints code, key, typed fix and exit; JSON envelopes stable; doctor warns at 80% LOC and refuses a planned card rate above the applicable role budget (at-budget and over-budget plans both tested). CLI exercises Admin CLI paths from M0 and `doctor --rulings` resolves live defaults and blockers. | e2e refusal |
````

```diff
-| BD-101 | 0 | `forl-cli` M0: robot mode, §60.9 exit codes, `forl doctor`, `forl assure public`, `forl ingest run` (Admin verbs with M0 phase and cli_path, INV-SG-1) | BD-032, BD-034, BD-031, BD-018, BD-027, BD-045, BD-062 | Every refusal prints code, key, typed fix and exit; JSON envelopes stable; doctor warns at 80% LOC and refuses a planned card rate above the applicable role budget (at-budget and over-budget plans both tested). CLI exercises Admin CLI paths from M0 and `doctor --rulings` resolves live defaults and blockers. | e2e refusal |
+| BD-101 | 0 | `forl-cli` M0: robot mode, §60.9 exit codes, `forl doctor`, `forl assure public`, `forl ingest run`, `forl warrant release` (M0 CLI verbs with `cli_path`, INV-SG-1, INV-WAR-14) | BD-032, BD-034, BD-031, BD-018, BD-027, BD-045, BD-062, BD-080, BD-081, BD-083 | Every refusal prints code, key, typed fix and exit; JSON envelopes stable; doctor warns at 80% LOC and refuses a planned card rate above the applicable role budget (at-budget and over-budget plans both tested). CLI exercises Admin CLI paths from M0, `doctor --rulings` resolves live defaults and blockers, and `forl warrant release` proves INV-WAR-14 using dev public keys only (double release → 303; crash between token spend and `EffectDispatch{adapter: "null"}` leaves neither persisted; `cargo tree -i forl-signer` empty). | e2e refusal authority |
```


Generator anchors

- `gen_partXI/beads_a.txt` BD-101 — ``@ cli | 0 | registry store types_ref hbudget loc wire ingest | e2e refusal | id=101``

#### R3-agy_1-04

Use M2-PILOT and integrity kind I, per the lead ruling. The S0 IDs and parsed rows are the only runtime region input to K.

**`13_partX.md`**

§66.9 Gates minted in other Parts (assembled line 15970) 

````text
| GRD-CONDUCT-01 | §47.5 | M2 (first real tenant) | I | One policy, grant envelope or gym-trained model digest per regional market of real competitors (OPEN-MKT-10 default) | second competing tenant refused | `forl-warrant`, at grant issuance against the per-region tenant registry `registries/tenants.toml`; `forl-market` supplies the region mapping (lead ruling, R1) |
````

```diff
-| GRD-CONDUCT-01 | §47.5 | M2-PILOT | I | One policy, grant envelope or gym-trained model digest per regional market of real competitors (OPEN-MKT-10 default) | second competing tenant refused | `forl-warrant`, at grant issuance against the per-region tenant registry `registries/tenants.toml`; `forl-market` supplies the region mapping (lead ruling, R1) |
+| GRD-CONDUCT-01 | §47.5 | M2-PILOT | I | One policy, grant envelope or gym-trained model digest per regional market of real competitors (OPEN-MKT-10 default) | second competing tenant refused | `forl-warrant` (K), at grant issuance against `registries/tenants.toml` (S0 `RegionId` rows validated against `forl-market` in CI; no K → E edge) |
```

**`14_partXI.md`**

§72.7 WP-M2-03 (also update planning/plan_parts/gen_partXI/beads_c.txt L102 `conductfirst`) (assembled line 17731) 

````text
| BD-331 | 1 | GRD-CONDUCT-01 before first real competing tenant *(conditional: pilot-signed)* | BD-229, BD-048 | Reject the second competing tenant's policy, grant envelope or trained model under the integrity gate; an isolated honest tenant passes. Pilot evidence and alternatives are recorded under the competition default. | gate refusal |
````

```diff
-| BD-331 | 1 | GRD-CONDUCT-01 before first real competing tenant *(conditional: pilot-signed)* | BD-229, BD-048 | Reject the second competing tenant's policy, grant envelope or trained model under the integrity gate; an isolated honest tenant passes. Pilot evidence and alternatives are recorded under the competition default. | gate refusal |
+| BD-331 | 1 | GRD-CONDUCT-01 before first real competing tenant *(conditional: pilot-signed)* | BD-229, BD-048, BD-158, BD-133 | Loads `registries/tenants.toml` (`RegionId` rows validated against `forl-market`'s regions in CI, with zero `forl-warrant → forl-market` Cargo edge) and verifies `forl-warrant::check()` rejects a second competing tenant's policy, grant envelope or trained model digest in the same region while an isolated honest tenant passes. Pilot evidence and alternatives are recorded under the competition default. | gate refusal authority |
```


Generator anchors

- `gen_partXI/beads_c.txt` BD-331 — ``@ conductfirst | 1 | p_deploy rights | gate refusal | cond=pilot-signed id=331 gate=GRD-CONDUCT-01``

**`12_partIX.md`**

Anchor

````text
### 60.2 Layers (R1 §1.1, normative; FE-02 refinements)
````

Define RegionId in forl-types (S0). forl-registry parses typed tenant/region rows from bytes and passes them to Warrant. The market consumes the shared ID and CI validates region membership. Keep the K-to-S0 dependency direction in §60.3 and declare tenants.toml in §60.7.

#### R3-agy_1-05

**`14_partXI.md`**

§72.2 Conditional beads table (also update planning/plan_parts/gen_partXI/beads_c.txt L207 `simplex`) (assembled line 17093) 

````text
| BD-249 | `measured-miss` | BD-097, BD-130 | BD-097 (BET-06 miss) or BD-130 (latency miss) triggers; NotTriggered only when both receipts show no miss | held; not offered by the ready-set selector |
````

```diff
-| BD-249 | `measured-miss` | BD-097, BD-130 | BD-097 (BET-06 miss) or BD-130 (latency miss) triggers; NotTriggered only when both receipts show no miss | held; not offered by the ready-set selector |
+| BD-249 | `measured-miss` | BD-097, BD-130 | BD-097 (BET-06 miss, executable once BD-129 lands) or BD-130 (M1 latency miss) triggers; NotTriggered is permitted only after both BD-097 and BD-130 close with no miss (enforced by BD-250's hard dep on BD-130 and the trigger selector holding BD-249 until BD-130 closes if BD-097 passed) | held; not offered by the ready-set selector |
```

§72.7 WP-WK0-01 (also update planning/plan_parts/gen_partXI/beads_a.txt L3 `own`) (assembled line 17223) 

````text
| BD-001 | 0 | Owner-ruling packet OPEN-OWN-01..21 delivered before Commit 1 (P-02) *(exempt: outreach)* | — | `registries/owner_rulings.toml` exists with all 21 OPEN-OWN rows plus the owner-routed OPEN-DATA-03, OPEN-DEL-02/03 and OPEN-SEC-01 and OPEN-DEL-01; resolved OPEN-SEC-02 is an evidence-linked Superseded record; `docs/owner/packet.md` is generated from it and opens with the ruling queue (§69.2), dated asks first (OPEN-DATA-03 by 2026-12-15). Each row has question, options, fail-closed default (meta §6 as amended by FE-17 and FE-24), R1 alias where one exists, decide-by, recommendation, cost of the default, reversibility and the beads it blocks. Durable-output blockers 02, 04, 15, 17, 18, 19 are flagged. Delivery is recorded by role and UTC; every default is bound to a digest and marked in force until ADR. Test: the registry lint passes, and a planted `Ruled` row without an ADR fails. | human gate |
````

```diff
-| BD-001 | 0 | Owner-ruling packet OPEN-OWN-01..21 delivered before Commit 1 (P-02) *(exempt: outreach)* | — | `registries/owner_rulings.toml` exists with all 21 OPEN-OWN rows plus the owner-routed OPEN-DATA-03, OPEN-DEL-02/03 and OPEN-SEC-01 and OPEN-DEL-01; resolved OPEN-SEC-02 is an evidence-linked Superseded record; `docs/owner/packet.md` is generated from it and opens with the ruling queue (§69.2), dated asks first (OPEN-DATA-03 by 2026-12-15). Each row has question, options, fail-closed default (meta §6 as amended by FE-17 and FE-24), R1 alias where one exists, decide-by, recommendation, cost of the default, reversibility and the beads it blocks. Durable-output blockers 02, 04, 15, 17, 18, 19 are flagged. Delivery is recorded by role and UTC; every default is bound to a digest and marked in force until ADR. Test: the registry lint passes, and a planted `Ruled` row without an ADR fails. | human gate |
+| BD-001 | 0 | Owner-ruling packet OPEN-OWN-01..21 delivered before Commit 1 (P-02) *(exempt: outreach)* | — | `registries/owner_rulings.toml` exists with all 21 OPEN-OWN rows plus the owner-routed OPEN-DATA-03, OPEN-DEL-02/03 and OPEN-SEC-01 and OPEN-DEL-01; resolved OPEN-SEC-02 is an evidence-linked Superseded record; `docs/owner/packet.md` is generated from it and opens with the ruling queue (§69.2), dated asks first (OPEN-DATA-03 by 2026-12-15). Each row has question, options, fail-closed default (meta §6 as amended by FE-17 and FE-24), R1 alias where one exists, decide-by, recommendation, cost of the default, reversibility and the beads it blocks. Durable-output blockers 02, 04, 15, 17, 18, 19 are flagged. Delivery is recorded by role and UTC; every default is bound to a digest and marked in force until ADR. Test: a standalone Day-1 schema-check script validates `owner_rulings.toml` and fails on a planted `Ruled` row without an ADR; BD-032 binds the compiled `forl-registry` lint once the workspace exists. | human gate |
```

§72.7 WP-M0-09 (also update planning/plan_parts/gen_partXI/beads_a.txt L463 `spclar`, L467 `spadr`) (assembled line 17416) 

````text
| BD-096 | 0 | Spike B: 365 solves of a 500 × 1,500 LP on each candidate cold backend (`fsci-opt`, `fmine-lp`; Clarabel 0.11.1 in scratch only) (FE-17, FE-18) | BD-039, BD-025 | Single thread; the same instances on every candidate, with QDLDL pinned explicitly for Clarabel. BET-06 falsifier on the best **admitted** backend: median or mean > 100 ms per solve (365 solves > 36.5 s) pulls the dual simplex forward (§66.3). `xtask check-deps` proves no production manifest links Clarabel. | perf receipt |
````

```diff
-| BD-096 | 0 | Spike B: 365 solves of a 500 × 1,500 LP on each candidate cold backend (`fsci-opt`, `fmine-lp`; Clarabel 0.11.1 in scratch only) (FE-17, FE-18) | BD-039, BD-025 | Single thread; the same instances on every candidate, with QDLDL pinned explicitly for Clarabel. BET-06 falsifier on the best **admitted** backend: median or mean > 100 ms per solve (365 solves > 36.5 s) pulls the dual simplex forward (§66.3). `xtask check-deps` proves no production manifest links Clarabel. | perf receipt |
-| BD-097 | 0 | Spike verdict ADR with BET-02 and BET-06 records | BD-094, BD-096 | States measured numbers, the planning budget adopted and the solver backend for M1 (`fsci-opt`/`fmine-lp` unless OPEN-OWN-17 is ruled). A BET-06 miss triggers BD-249's first repair slice at once (FE-18), recorded by ADR, with WIP accounting following the re-registered feature phase (§70.2 rule 2). KILL-SP-TRACT is evaluated from M1 on, when its §67.2 predicate is observable (BD-213 and later exits). | gate human |
+| BD-096 | 0 | Spike B: 365 solves of a 500 × 1,500 LP on each candidate cold backend (`fsci-opt`, `fmine-lp`; Clarabel 0.11.1 in scratch only) (FE-17, FE-18) | BD-281, BD-025 | Single thread; the same instances on every candidate, with QDLDL pinned explicitly for Clarabel, built on BD-281's selected core closure (never BD-039 directly). BET-06 falsifier on the best **admitted** backend: median or mean > 100 ms per solve (365 solves > 36.5 s) pulls the dual simplex forward (§66.3). `xtask check-deps` proves no production manifest links Clarabel. | perf receipt |
+| BD-097 | 0 | Spike verdict ADR with BET-02 and BET-06 records | BD-094, BD-096 | States measured numbers, the planning budget adopted and the solver backend for M1 (`fsci-opt`/`fmine-lp` unless OPEN-OWN-17 is ruled). A BET-06 miss triggers BD-249's first repair slice as soon as BD-129 lands (FE-18), recorded by ADR, with WIP accounting following the re-registered feature phase (§70.2 rule 2). KILL-SP-TRACT is evaluated from M1 on, when its §67.2 predicate is observable (BD-213 and later exits). | gate human |
```

§72.7 WP-M3-02 (also update planning/plan_parts/gen_partXI/beads_c.txt L207 `simplex`) (assembled line 17784) 

````text
| BD-249 | 3 | EPIC dual simplex repair on a measured miss; G-M3-SIMPLEX; KILL-M3-SOLVER *(conditional: measured-miss)* | BD-097, BD-129 | Split as soon as BD-097 records the BET-06 miss or BD-130 records the latency miss (the completed receipt is the trigger), even while M2 is open (FE-18, FE-04). G-M3-SIMPLEX: 1e−7 against the offline HiGHS oracle, ≥ 5× warm-start speedup over the admitted cold backend (§66.6; cold Clarabel only if OPEN-OWN-17 admits it), and the exact-rational rank check through BD-129; a comparison against unadmitted Clarabel may run in scratch and is recorded separately, never as the gate. KILL-M3-SOLVER keeps the admitted M1 backend (Clarabel only if OPEN-OWN-17 admitted it). | gate perf |
````

```diff
-| BD-249 | 3 | EPIC dual simplex repair on a measured miss; G-M3-SIMPLEX; KILL-M3-SOLVER *(conditional: measured-miss)* | BD-097, BD-129 | Split as soon as BD-097 records the BET-06 miss or BD-130 records the latency miss (the completed receipt is the trigger), even while M2 is open (FE-18, FE-04). G-M3-SIMPLEX: 1e−7 against the offline HiGHS oracle, ≥ 5× warm-start speedup over the admitted cold backend (§66.6; cold Clarabel only if OPEN-OWN-17 admits it), and the exact-rational rank check through BD-129; a comparison against unadmitted Clarabel may run in scratch and is recorded separately, never as the gate. KILL-M3-SOLVER keeps the admitted M1 backend (Clarabel only if OPEN-OWN-17 admitted it). | gate perf |
+| BD-249 | 3 | EPIC dual simplex repair on a measured miss; G-M3-SIMPLEX; KILL-M3-SOLVER *(conditional: measured-miss)* | BD-097, BD-129 | Split as soon as BD-097 records a BET-06 miss (once BD-129 is closed) or BD-130 records a latency miss, even while M2 is open (FE-18, FE-04); if BD-097 passed, hold BD-249 until BD-130 closes and resolve NotTriggered only when both BD-097 and BD-130 record no miss. G-M3-SIMPLEX: 1e−7 against the offline HiGHS oracle, ≥ 5× warm-start speedup over the admitted cold backend (§66.6; cold Clarabel only if OPEN-OWN-17 admits it), and the exact-rational rank check through BD-129; a comparison against unadmitted Clarabel may run in scratch and is recorded separately, never as the gate. KILL-M3-SOLVER keeps the admitted M1 backend (Clarabel only if OPEN-OWN-17 admitted it). | gate perf |
```


Generator anchors

- `gen_partXI/beads_c.txt` BD-249 — ``@ simplex | 3 | spadr checker | gate perf | cond=measured-miss id=249 gate=G-M3-SIMPLEX-P,G-M3-SIMPLEX``
- `gen_partXI/beads_a.txt` BD-001 — ``@ own | 0 | - | human gate | ex=outreach id=1``
- `gen_partXI/beads_a.txt` BD-096 — ``@ spclar | 0 | resolve deny | perf receipt | id=96``
- `gen_partXI/beads_a.txt` BD-097 — ``@ spadr | 0 | sp03 spclar | gate human | xv=readout id=97``

#### R3-agy_1-06

**`14_partXI.md`**

§70.17 M2 exit inventory (regenerated by moving `iw23` BD-314 from WP-M2-04 to WP-M4-01 in beads_c.txt) (assembled line 16767) 

````text
| BD-314 | IW-23 public reliability priors (§21): unit-class upset and outage base rates from ST-25, ST-21, ST-17/-18, FED-26 and GEO-09, with reviewed failure-mode classification | observed: recorded if available, never blocks (FE-04) |
````

```diff
-| BD-314 | IW-23 public reliability priors (§21): unit-class upset and outage base rates from ST-25, ST-21, ST-17/-18, FED-26 and GEO-09, with reviewed failure-mode classification | observed: recorded if available, never blocks (FE-04) |
```

§72.7 WP-M2-04 -> move BD-314 into WP-M4-01 ahead of BD-315 (update planning/plan_parts/gen_partXI/beads_c.txt L140 `iw23` WP membership and M2 exit `O` line) (assembled line 17746) 

````text
| BD-314 | 1 | IW-23 public reliability priors (§21): unit-class upset and outage base rates from ST-25, ST-21, ST-17/-18, FED-26 and GEO-09, with reviewed failure-mode classification | BD-069, BD-312, BD-146 | Each rate is `Reported`/`Transferred` with source, vintage and licence row (Tier C internal). "An emission event is not a failure": classification into failure modes is a reviewed step with two reviewers' agreement recorded. Liveness: a planted duplicate event (the same FIN/EPN and window reported twice) is deduplicated. Record source exposure denominators and censoring for each unit class; freeze held-out site/time partitions before scoring. | ingest study |
````

```diff
-| BD-314 | 1 | IW-23 public reliability priors (§21): unit-class upset and outage base rates from ST-25, ST-21, ST-17/-18, FED-26 and GEO-09, with reviewed failure-mode classification | BD-069, BD-312, BD-146 | Each rate is `Reported`/`Transferred` with source, vintage and licence row (Tier C internal). "An emission event is not a failure": classification into failure modes is a reviewed step with two reviewers' agreement recorded. Liveness: a planted duplicate event (the same FIN/EPN and window reported twice) is deduplicated. Record source exposure denominators and censoring for each unit class; freeze held-out site/time partitions before scoring. | ingest study |
```

§72.7 WP-M4-01 (place BD-314 here, preserving pinned id=314 and its deps BD-069, BD-312, BD-146) (assembled line 17821) 

````text
| BD-315 | 1 | G-INTEG-06 upset and outage plausibility (M4) | BD-314, BD-260 | Freeze §66.9's unit-class evidence bands, exposure denominators and input/target split before running held-out simulated outages. Require the ×10 rate negative control to fail and the independently generated in-band control to pass. Report Internal; a miss keeps Reliability/turnaround claims ModelConditional and marked promotion closed. | gate study |
````

```diff
+| BD-314 | 1 | IW-23 public reliability priors (§21): unit-class upset and outage base rates from ST-25, ST-21, ST-17/-18, FED-26 and GEO-09, with reviewed failure-mode classification | BD-069, BD-312, BD-146 | Each rate is `Reported`/`Transferred` with source, vintage and licence row (Tier C internal). "An emission event is not a failure": classification into failure modes is a reviewed step with two reviewers' agreement recorded. Liveness: a planted duplicate event (the same FIN/EPN and window reported twice) is deduplicated. Record source exposure denominators and censoring for each unit class; freeze held-out site/time partitions before scoring. | ingest study |
 | BD-315 | 1 | G-INTEG-06 upset and outage plausibility (M4) | BD-314, BD-260 | Freeze §66.9's unit-class evidence bands, exposure denominators and input/target split before running held-out simulated outages. Require the ×10 rate negative control to fail and the independently generated in-band control to pass. Report Internal; a miss keeps Reliability/turnaround claims ModelConditional and marked promotion closed. | gate study |
```

§72.7 WP-M6-01 (also update planning/plan_parts/gen_partXI/beads_c.txt L386 `ext6`: replace `leader` with `g_gym05`) (assembled line 17906) 

````text
| BD-279 | 4 | G-M6-EXT | BD-207, BD-240, BD-278 | ≥ 1 external agent certified offline by `forl-verify` against the admitted M6 configuration (§66.6); the verifier and bundle evidence are recorded, and a tampered control bundle is rejected (607). | gate |
````

```diff
-| BD-279 | 4 | G-M6-EXT | BD-207, BD-240, BD-278 | ≥ 1 external agent certified offline by `forl-verify` against the admitted M6 configuration (§66.6); the verifier and bundle evidence are recorded, and a tampered control bundle is rejected (607). | gate |
+| BD-279 | 4 | G-M6-EXT | BD-207, BD-215, BD-278 | ≥ 1 external agent certified offline by `forl-verify` against the admitted M6 arena configuration (§66.6; decoupled from M2′ private board BD-240 so M2-PUBLIC remains non-blocking); the verifier and bundle evidence are recorded, and a tampered control bundle is rejected (607). | gate |
```


Generator anchors

- `gen_partXI/beads_c.txt` BD-314 — ``@ iw23 | 1 | i_ext forecastfeeds events | ingest study | xv=readout id=314``
- `gen_partXI/beads_c.txt` BD-315 — ``@ upsetplaus | 1 | iw23 integ | gate study | xv=scoped id=315 gate=G-INTEG-06``
- `gen_partXI/beads_a.txt` BD-069 — ``@ i_ext | 2 | ingest | ingest | id=69``
- `gen_partXI/beads_a.txt` BD-312 — ``@ forecastfeeds | 0 | ingest rights cadence | ingest refusal | ex=forecast id=312``
- `gen_partXI/beads_b.txt` BD-146 — ``@ events | 1 | flow runtime | e2e | id=146``
- `gen_partXI/beads_c.txt` BD-279 — ``@ ext6 | 4 | verify leader replay6 | gate | xv=scoped id=279 gate=G-M6-EXT``

**`13_partX.md`**

§66.9 Gates minted in other Parts (assembled line 15919) 

````text
| G-EMS-03 | §19.10 | M2 | R | Hindcast: archetype Subpart Y totals per source class fall inside the RY2023 public distribution for comparable facilities, with declared inputs and a negative control (OPEN-OWN-20 default) | archetype emissions `ModelledUncalibrated` | forl-emissions, forl-archetype |
````

```diff
-| G-EMS-03 | §19.10 | M2 | R | Hindcast: archetype Subpart Y totals per source class fall inside the RY2023 public distribution for comparable facilities, with declared inputs and a negative control (OPEN-OWN-20 default) | archetype emissions `ModelledUncalibrated` | forl-emissions, forl-archetype |
+| G-EMS-03 | §19.10 | M2-PUBLIC | R | Hindcast: archetype Subpart Y totals per source class fall inside the RY2023 public distribution for comparable facilities, with declared inputs and a negative control (OPEN-OWN-20 default) | archetype emissions `ModelledUncalibrated` | forl-emissions, forl-archetype |
```

**`14_partXI.md`**

Anchor

````text
| WP-M3-03 | Gym M3, surfaces, renewables (epic beads) |
````

Identify BD-255, BD-256 and BD-258 as optional M2-PUBLIC descendants. Keep BD-259 and shared M3 delivery independent of those branches. Implement the dependency split in the generator and verify that the G-EMS-03 lane decision agrees with the required producer.

#### R3-agy_1-07

The M2 VOI gate’s ID is pending G-D allocation. Reserve the review’s proposed G-GYM-11 spelling for the M1 giveaway mechanics gate, if available.

**`02_partII.md`**

§11.7 The value of information (assembled line 1718) 

````text
consumes `fs-voi` twice. (1) As a dev conformance oracle in `forl-vv` (FD-17 pattern), it checks FORL's flip and EOL
````

```diff
-consumes `fs-voi` twice. (1) As a dev conformance oracle in `forl-vv` (FD-17 pattern), it checks FORL's flip and EOL
-arithmetic on the Gaussian subset of cards. (2) Its heuristic rule is a scored gym baseline for information purchases.
-**Gate (M2):** VOI-directed purchases beat the uncertainty-proportional baseline at the MDE, or no VOI-skill claim is
-made. Runtime adoption is for §59 (API stability not checked **[U]**).
+consumes `fs-voi` twice. (1) As a dev conformance oracle in `forl-vv` (FD-17), it checks FORL's flip and EOL
+arithmetic on the Gaussian subset of cards. (2) `forl-baselines` implements the uncertainty-proportional heuristic rule
+(parity-checked against dev `fs_voi::heuristic_choice` in `forl-vv`, keeping `fs-voi` dev-only under FD-17 so no
+unverified FS L4 API enters the runtime closure) as a scored M2 gym baseline for information purchases. **Gate
+(G-GYM-VOI, M2, §66.9):** VOI-directed purchases beat the uncertainty-proportional baseline at the MDE, or no VOI-skill
+claim is made.
```

**`13_partX.md`**

§66.9 Gates minted in other Parts (assembled line 15957) 

````text
| G-GYM-10 | §35.9 | M1 | K | Handoff round-trip liveness: §43.6's card runs end to end in the gym (batch, `HandoffResolved` wake, reply, effect) without blocking; a planted blocking-wait seat is caught | M1 gym exit blocked | forl-gym |
````

```diff
 | G-GYM-10 | §35.9 | M1 | K | Handoff round-trip liveness: §43.6's card runs end to end in the gym (batch, `HandoffResolved` wake, reply, effect) without blocking; a planted blocking-wait seat is caught | M1 gym exit blocked | forl-gym |
+| G-GYM-VOI | §11.7, §35.6 | M2 | K | Information-purchase VOI baseline: VOI-directed purchases beat the uncertainty-proportional baseline (parity-checked against dev `fs_voi::heuristic_choice`, FD-17) at the declared MDE with identical options, cost, delay and budgets; a zero-VOI constant-purchase foil fails | no VOI-skill claim | forl-baselines, forl-vv |
```

**`14_partXI.md`**

§70.17 Gate-to-producer index (also update `beads_c.txt` `m2records` `gate=` and `tmpl.md`) (assembled line 16929) 

````text
| M2 shared | G-VV-RG1-01:M2, G-VV-RG1-03:M2, G-VV-RG2-02:M2, G-VV-RG2-04:M2, G-VV-RG5-03:M2, G-VV-RGX-03:M2, G-VV-RGX-06:M2, G-TANK-03, G-HSE-04, G-CON-01, G-CON-02, G-SR-TWIN:M2, G-SG-01:M2 | BD-330 | Per-arm verdict; scoped only where registered |
````

```diff
-| M2 shared | G-VV-RG1-01:M2, G-VV-RG1-03:M2, G-VV-RG2-02:M2, G-VV-RG2-04:M2, G-VV-RG5-03:M2, G-VV-RGX-03:M2, G-VV-RGX-06:M2, G-TANK-03, G-HSE-04, G-CON-01, G-CON-02, G-SR-TWIN:M2, G-SG-01:M2 | BD-330 | Per-arm verdict; scoped only where registered |
+| M2 shared | G-VV-RG1-01:M2, G-VV-RG1-03:M2, G-VV-RG2-02:M2, G-VV-RG2-04:M2, G-VV-RG5-03:M2, G-VV-RGX-03:M2, G-VV-RGX-06:M2, G-TANK-03, G-HSE-04, G-CON-01, G-CON-02, G-SR-TWIN:M2, G-SG-01:M2, G-GYM-VOI | BD-330 | Per-arm verdict; scoped only where registered |
```


Generator target. Update the matching work package, gate registration or rule in `gen_partXI/beads_*.txt` and `gen_partXI/tmpl.md` rather than patching only the generated row.

**`12_partIX.md`**

Anchor

````text
| FD-17 | `fs-casebook`, `fs-detaudit`, `fs-mms`, `fs-vvreg`, `fs-voi` @FS | `forl-vv` | dev | G-VV-RG5 | — |
````

Keep the dev FD-17 entry. The forl-baselines §60.3 row adds “M2 uncertainty-proportional information-purchase baseline, parity-tested by FD-17.” Add no runtime fs-voi edge.

#### R3-agy_1-08

**`05_partIII_c.md`**

§21.12 Decision classes, seats and phases (assembled line 4952) 

````text
| M4 | `forl-integrity` (cards for the `RateForm` set; §21.6 alloy packs after OPEN-OWN-02), RBI with user tables, IOW, IW-08 turnaround studio; FOIL-1 joins Reliability batteries (FE-16); `forl-capital` and the CapitalAllocator seat (FE-26); marked Reliability seasons after the four FE-21 checks | G-INTEG-01..05; G-M4-SCHED; G-M4-CAP; G-M4-CALIB |
````

```diff
-| M4 | `forl-integrity` (cards for the `RateForm` set; §21.6 alloy packs after OPEN-OWN-02), RBI with user tables, IOW, IW-08 turnaround studio; FOIL-1 joins Reliability batteries (FE-16); `forl-capital` and the CapitalAllocator seat (FE-26); marked Reliability seasons after the four FE-21 checks | G-INTEG-01..05; G-M4-SCHED; G-M4-CAP; G-M4-CALIB |
+| M4 | `forl-integrity` (cards for the `RateForm` set; §21.6 alloy packs after OPEN-OWN-02), RBI with user tables, IOW, IW-08 turnaround studio; FOIL-1 joins Reliability batteries (FE-16); `forl-capital` and the CapitalAllocator seat (FE-26); marked Reliability seasons after the four FE-21 checks | G-INTEG-01..06; G-M4-SCHED; G-M4-CAP; G-M4-CALIB-MECH (and open G-M4-CALIB-CLAIM, ADR-028) |
```

§21.13 Invariants, gates, kills and refusals (assembled line 4968) 

````text
| G-INTEG-05 | Mark–IW-27 agreement on every Reliability promotion candidate | M4 |
````

```diff
 | G-INTEG-05 | Mark–IW-27 agreement on every Reliability promotion candidate | M4 |
+| G-INTEG-06 | Upset and outage plausibility (R2): simulated unit-class unplanned-event rates fall inside preregistered public-record bands built from IW-23 priors (TCEQ ST-25, SCAQMD ST-21, BAAQMD ST-17/-18, NRC FED-26; Tier C internal) with unit-exposure denominators, pinned holdouts and a ×10-rate negative control; precondition for marked Reliability/turnaround claims and dependent Capital claims (§66.9) | M4 |
```

**`13_partX.md`**

§66.7 Retired, merged and alias ids (assembled line 15877) 

````text
| `G-WAR-07` | alias | the liveness arm of G-MKT-07 (§47.6 defines it; §33.5 runs the diagnostics) |
````

```diff
-| `G-WAR-07` | alias | the liveness arm of G-MKT-07 (§47.6 defines it; §33.5 runs the diagnostics) |
+| `G-WAR-07` | named arm (registered in §66.9) | two-directional liveness arm of G-MKT-07 (§47.6 defines it; §33.5 runs the diagnostics; both listed in §70.17 on BD-336) |
```

**`14_partXI.md`**

§70.17 Gate-to-producer index (also generate this table from `gate=` in gen_partXI/gen.py, add G-WAR-07 to `m5records` in beads_c.txt, and extend check_gates.py to WK0–M6) (assembled line 16963) 

````text
| M5 | G-MKT-05:M5, G-MKT-07 | BD-336 | Pass |
````

```diff
-| M5 | G-MKT-05:M5, G-MKT-07 | BD-336 | Pass |
+| M5 | G-MKT-05:M5, G-MKT-07, G-WAR-07 | BD-336 | Pass |
```


Generator target. Update the matching work package, gate registration or rule in `gen_partXI/beads_*.txt` and `gen_partXI/tmpl.md` rather than patching only the generated row.

#### R3-agy_1-09

**`14_partXI.md`**

§72.7 WP-WK0-01 (also update planning/plan_parts/gen_partXI/beads_a.txt L71–73 `revrec`) (assembled line 17240) 

````text
| BD-017 | 1 | Two independent external reviewers for KILL-M0-1's no-lift arm (OPEN-DEL-03) *(exempt: outreach)* | — | Two reviewers with refining-data background who did not build the site table, recorded by role; written protocol (blind release; "lift over EIA/EDGAR" question). With fewer than two, G-M0-FIDELITY stays open; absence never fires KILL-M0-1. Record the reviewer arm Pending if either reviewer is unavailable; the fidelity gate remains independently evaluable. | human |
````

```diff
-| BD-017 | 1 | Two independent external reviewers for KILL-M0-1's no-lift arm (OPEN-DEL-03) *(exempt: outreach)* | — | Two reviewers with refining-data background who did not build the site table, recorded by role; written protocol (blind release; "lift over EIA/EDGAR" question). With fewer than two, G-M0-FIDELITY stays open; absence never fires KILL-M0-1. Record the reviewer arm Pending if either reviewer is unavailable; the fidelity gate remains independently evaluable. | human |
+| BD-017 | 1 | Two independent external reviewers for KILL-M0-1's no-lift arm (OPEN-DEL-03) *(exempt: outreach)* | — | Two reviewers with refining-data background who did not build the site table, recorded by role; written protocol (blind release; "lift over EIA/EDGAR" question). Absence never fires KILL-M0-1: record the reviewer arm Pending if either reviewer is unavailable, while G-M0-FIDELITY remains independently evaluable on reader parity and blind fidelity (§66.3, OPEN-DEL-03). | human |
```


Generator anchors

- `gen_partXI/beads_a.txt` BD-017 — ``@ revrec | 1 | - | human | ex=outreach id=17``

#### R3-agy_1-10

**`01_part0_partI.md`**

§3 Bets (assembled line 562) 

````text
| BET-05 | A planner fitted from a truth DOE shows industrial-like gaps (1–3 wt% on monthly yields) | **DESIGN.** Median absolute monthly yield gap (planner vs truth, wt% by cut, over the M1 worlds at nominal) < 0.5 wt% or > 5 wt%. Freeze thresholds and the eligible cuts, including treatment of `gap_free` units, in `StudyDecl` before the DOE runs (§23) | M1 | Refit the planner DOE; gap seasons unscored until in band | BET-SP-4 |
````

```diff
-| BET-05 | A planner fitted from a truth DOE shows industrial-like gaps (1–3 wt% on monthly yields) | **DESIGN.** Median absolute monthly yield gap (planner vs truth, wt% by cut, over the M1 worlds at nominal) < 0.5 wt% or > 5 wt%. Freeze thresholds and the eligible cuts, including treatment of `gap_free` units, in `StudyDecl` before the DOE runs (§23) | M1 | Refit the planner DOE; gap seasons unscored until in band | BET-SP-4 |
+| BET-05 | A planner fitted from a truth DOE shows industrial-like gaps (1–3 wt% on monthly yields) | **DESIGN.** Median absolute monthly yield gap (planner vs truth, wt% by cut, over the M1 worlds at nominal) < 0.5 wt% or > 5 wt%. Freeze thresholds and the eligible cuts, including treatment of `gap_free` units, in `StudyDecl` before the DOE runs (§24.6) | M1 | Refit the planner DOE; gap seasons unscored until in band | BET-SP-4 |
```

**`03_partIII_a.md`**

§13.6 Sealed truth, observation and the fitted planner (assembled line 2162) 

````text
certificate cannot identify is labelled `by_design_unidentifiable` and is never scored as agent skill. BET-05
````

```diff
-certificate cannot identify is labelled `by_design_unidentifiable` and is never scored as agent skill. BET-05
-(T-SP-GAP) says the fitted planner shows 1–3 wt% monthly yield gaps. Its falsifier is gaps ≪ 1% or ≫ 5% at M1
-(RR6: ±1–2 wt% tuned, 5–10 wt% untuned).
+certificate cannot identify is labelled `by_design_unidentifiable` and is never scored as agent skill. BET-05
+(T-SP-GAP) says the fitted planner shows 1–3 wt% monthly yield gaps. Its falsifier (§3, §24.6) is a median absolute
+monthly yield gap < 0.5 wt% or > 5 wt% at M1, with eligible cuts and `gap_free` treatment frozen in `StudyDecl` before
+the DOE runs (RR6: ±1–2 wt% tuned, 5–10 wt% untuned).
```

**`14_partXI.md`**

§72.7 WP-M1-07 (also update planning/plan_parts/gen_partXI/beads_b.txt L280–282 `bet05`) (assembled line 17562) 

````text
| BD-157 | 2 | BET-05: industrial-like planner gaps | BD-147, BD-149 | Monthly yield gaps at nominal fall in 1–3 wt%; ≪ 1% or ≫ 5% falsifies. | study |
````

```diff
-| BD-157 | 2 | BET-05: industrial-like planner gaps | BD-147, BD-149 | Monthly yield gaps at nominal fall in 1–3 wt%; ≪ 1% or ≫ 5% falsifies. | study |
+| BD-157 | 2 | BET-05: industrial-like planner gaps | BD-147, BD-149 | Monthly yield gaps at nominal fall in 1–3 wt%; median absolute monthly yield gap < 0.5 wt% or > 5 wt% falsifies, with eligible cuts and `gap_free` unit handling frozen in `StudyDecl` before the DOE runs (§3, §24.6). | study |
```


Generator anchors

- `gen_partXI/beads_b.txt` BD-157 — ``@ bet05 | 2 | pmodel world | study | xv=readout id=157``

#### R3-agy_1-11

**`04_partIII_b.md`**

§16.2.1 Identity (assembled line 3168) 

````text
**16.2.1 Identity.** R1 §4.4 fixes `UnitKind` = `Cdu Vdu Fcc Hcu Ht Reformer Isom Alky Coker Visb Sda Smr Psa Sru
````

```diff
-**16.2.1 Identity.** R1 §4.4 fixes `UnitKind` = `Cdu Vdu Fcc Hcu Ht Reformer Isom Alky Coker Visb Sda Smr Psa Sru
-Tgtu Amine Sws Lube AsphaltBlow Tank Header Flare`. A unit instance is `UnitId` = `<site_uid>/<KIND>-<n>` (for example
+**16.2.1 Identity.** `UnitKind` has 25 variants (R1 §4.4's 22 plus `Desalter`, `GasPlant`, `Poly` per lead ruling on
+OPEN-PS-01, matching §60.3): `Cdu Vdu Desalter GasPlant Fcc Hcu Ht Reformer Isom Alky Poly Coker Visb Sda Smr Psa Sru
+Tgtu Amine Sws Lube AsphaltBlow Tank Header Flare`. A unit instance is `UnitId` = `<site_uid>/<KIND>-<n>` (for example
```

§16.2.1 Identity (assembled line 3174) 

````text
Wastewater})`. **DESIGN (proposal).** Desalter, gas plants and polymerization have no kind; §16.3, §16.7 and §17.11
````

```diff
-Wastewater})`. **DESIGN (proposal).** Desalter, gas plants and polymerization have no kind; §16.3, §16.7 and §17.11
-carry them as **composite sub-cards** of a parent unit (OPEN-PS-01).
+Wastewater})`. In flowsheets, `Desalter` and `GasPlant` instances (§16.3, §16.7) still compose structurally with their
+parent CDU/FCC units while carrying first-class `UnitKind` identities for passports and rung admission.
```

§17.11 Polymerization (assembled line 3769) 

````text
**DESIGN:** L0 disclosed vector with element closure, all values [U] until sourced. R1's `UnitKind` has none; the lead
````

```diff
-**DESIGN:** L0 disclosed vector with element closure, all values [U] until sourced. R1's `UnitKind` has none; the lead
-accepted `Poly` as a DESIGN addition (OPEN-PS-01), pending Part IX's `UnitKind` table. No M1 archetype includes the
+**DESIGN:** L0 disclosed vector with element closure, all values [U] until sourced. `Poly` is a `UnitKind` variant in
+§16.2.1 and §60.3 (lead ruling on OPEN-PS-01). No M1 archetype includes the
```

#### R3-agy_1-12

**`03_partIII_a.md`**

§15.8 CrudeValuationCard (assembled line 3004) 

````text
    pub resolve: Vec<ResolvingAction>,                 // when Unresolved: PriceTo{d_resolve} | Purchase(InfoPurchase)
````

```diff
-    pub resolve: Vec<ResolvingAction>,                 // when Unresolved: PriceTo{d_resolve} | Purchase(InfoPurchase)
-                                                       // | Resize{kbbl} | DeferTo{window}, each with EVSI or Δheadroom
-    pub evidence: EvidenceClass,                       // ArchetypeSimulated until G-M1-REVEALED-SLATE passes
+    pub resolve: Vec<ResolvingAction>,                 // when Unresolved: PriceTo{d_resolve} | Purchase(InfoPurchase)
+                                                       // | Resize{kbbl} | DeferTo{window}, each with EVSI or Δheadroom
+    pub robustness: RobustnessVerdict,                 // §51.3: ArchetypeRobust | ModelConditional
+    pub lane: EvidenceLane,                            // permanent: ArchetypeSimulated on public archetypes (LN-1/LN-2)
+    pub validation: CvcValidation,                     // Unvalidated | RevealedSlatePassed { test } (G-M1-REVEALED-SLATE)
+    pub rights: RightsLabel, pub no_authority: NoAuthorityFlags, // single home of CrudeValuationCard; §52.2 projects it
 }
```

§15.10 Failure modes (assembled line 3120) 

````text
- *Archetype-as-fact (meta risk 1):* the CVC's evidence class stays `ArchetypeSimulated` until the gate passes.
````

```diff
-- *Archetype-as-fact (meta risk 1):* the CVC's evidence class stays `ArchetypeSimulated` until the gate passes.
+- *Archetype-as-fact (meta risk 1):* the CVC's `lane` stays `ArchetypeSimulated` permanently (LN-1/LN-2); passing `G-M1-REVEALED-SLATE` updates only `validation: CvcValidation` (`Unvalidated → RevealedSlatePassed`).
```

#### R3-agy_1-13

**`12_partIX.md`**

§60.3 The crate table (assembled line 14349) 

````text
| forl-unitops | K | Pipestill | `UnitKernel`; 25 `UnitKind`s by rung (R1's 22 plus `Desalter`, `GasPlant`, `Poly`, DESIGN, lead ruling); `ConstraintPassport` | stream, thermo-bridge, assay, claim | — | M1; M2 test-only `oracle-only` (§56), gated on FD-06/07 admission. The dev harness composes the PR bridge and FD-07's admitted adapter without a backward workspace dependency or a runtime edge to the heavy worker | 25–40 |
````

```diff
-| forl-unitops | K | Pipestill | `UnitKernel`; 25 `UnitKind`s by rung (R1's 22 plus `Desalter`, `GasPlant`, `Poly`, DESIGN, lead ruling); `ConstraintPassport` | stream, thermo-bridge, assay, claim | — | M1; M2 test-only `oracle-only` (§56), gated on FD-06/07 admission. The dev harness composes the PR bridge and FD-07's admitted adapter without a backward workspace dependency or a runtime edge to the heavy worker | 25–40 |
+| forl-unitops | K | Pipestill | `UnitKernel`; 25 `UnitKind`s by rung (R1's 22 plus `Desalter`, `GasPlant`, `Poly`, DESIGN, lead ruling); `ConstraintPassport` (`SeatRole`, `KnowledgeRef`, `ModelRef`, `DualRange` from `gym-contract`) | stream, thermo-bridge, assay, claim, gym-contract | — | M1; M2 test-only `oracle-only` (§56), gated on FD-06/07 admission. The dev harness composes the PR bridge and FD-07's admitted adapter without a backward workspace dependency or a runtime edge to the heavy worker | 25–40 |
```

§60.3 The crate table (assembled line 14389) 

````text
| forl-arena | V | Shakedown | battery server, sealed key, confirmation seeds, leaderboards | gym, world, marks, baselines, calib, store | — | M1 dev lane plus the sealed G-Q001 confirmation slice (BD-183); M2 confirmation lane (`confirmation`) | 8–12 |
````

```diff
-| forl-arena | V | Shakedown | battery server, sealed key, confirmation seeds, leaderboards | gym, world, marks, baselines, calib, store | — | M1 dev lane plus the sealed G-Q001 confirmation slice (BD-183); M2 confirmation lane (`confirmation`) | 8–12 |
+| forl-arena | V | Shakedown | battery server, sealed key, confirmation seeds, leaderboards | gym, world, marks, baselines, calib, store, runtime, wire | — | M1 dev lane plus the sealed G-Q001 confirmation slice (BD-183); M2 confirmation lane (`confirmation`) | 8–12 |
```

#### R3-agy_1-14

**`02_partII.md`**

§12.6 Imported text, LLM extractions, agent proposals and external submissions (assembled line 1862) 

````text
**Numbers in agent-authored text (DESIGN; proposed).** Free text an agent writes (a card rationale, a handoff, a
````

```diff
-**Numbers in agent-authored text (DESIGN; proposed).** Free text an agent writes (a card rationale, a handoff, a
-sitrep note, an investigation summary) states a quantity only as a claim reference, `{clm:7f3a}`, which the surface
-renders with its value, unit, floor and anchor. A bare numeral with a unit or currency in agent text renders quoted
-and marked `Assertion{Proposed}`. In a decisive sentence, an uncited quantity blocks `prepare effect` with a
+**Numbers in agent-authored text (DESIGN).** Free text an agent writes (a card rationale, a handoff, a
+sitrep note, an investigation summary) states a quantity only as a claim reference, `{clm:7f3a}`, which the surface
+renders with its value, unit, floor and anchor. A bare numeral with a unit or currency in agent text renders quoted
+and marked `Assertion{Proposed}`. In a decisive sentence, an uncited quantity blocks `effect_prepare` with a
```

**`01_part0_partI.md`**

§1.8 Coverage matrix (assembled line 392) 

````text
| 8 | Reliability and maintenance | work orders; deferral; PM/PdM; inspections; RBI; corrosion and damage mechanisms; fouling; catalyst life and change-outs; spares; turnaround scope, timing and execution | weekly → multi-year (Reliability) | Reliability, UnitEngineer, CapitalAllocator | DC-WO, DC-DEFER (A1), DC-CAT-TA | §21, §32 | M1 sealed damage slots, diagnostic only (IW-01, DR-04) → M4 mechanism cards, RBI/IOW, turnarounds; marked seasons after the four checks (FE-21) |
````

```diff
-| 8 | Reliability and maintenance | work orders; deferral; PM/PdM; inspections; RBI; corrosion and damage mechanisms; fouling; catalyst life and change-outs; spares; turnaround scope, timing and execution | weekly → multi-year (Reliability) | Reliability, UnitEngineer, CapitalAllocator | DC-WO, DC-DEFER (A1), DC-CAT-TA | §21, §32 | M1 sealed damage slots, diagnostic only (IW-01, DR-04) → M4 mechanism cards, RBI/IOW, turnarounds; marked seasons after the four checks (FE-21) |
+| 8 | Reliability and maintenance | work orders; deferral; PM/PdM; inspections; RBI; corrosion and damage mechanisms; fouling; catalyst life and change-outs; spares; turnaround scope, timing and execution | weekly → multi-year (Reliability) | Reliability, UnitEngineer, CapitalAllocator | DC-WO, DC-DEFER (A1), DC-CAT-TA, DC-CAT-TA-TIME | §21, §32 | M1 sealed damage slots, diagnostic only (IW-01, DR-04) → M4 mechanism cards, RBI/IOW, turnarounds; marked seasons after the four checks (FE-21) |
```

#### R3-agy_1-15

**`07_partIV.md`**

§30.1 Verdict (assembled line 7263) 

````text
| Hindsight | an edition announced after the decision time is refused (`FORL-REF-811`, a case of 510) | INV-REG-01 |
````

```diff
-| Hindsight | an edition announced after the decision time is refused (`FORL-REF-811`, a case of 510) | INV-REG-01 |
+| Hindsight | an edition announced after the decision time is refused (`FORL-REF-510`, subcase `rule_edition`; 811 is a retired alias, §60.9) | INV-REG-01 |
```

§30.2 The edition model (assembled line 7307) 

````text
**Refusal grammar (FE-06 proposal).** R1 defines 811 as a case of 510 (lookahead_violation), and 708 is an alias of
````

```diff
-**Refusal grammar (FE-06 proposal).** R1 defines 811 as a case of 510 (lookahead_violation), and 708 is an alias of
-510. This plan keeps 811 as a distinct row, because its `fix` differs ("use the edition known at t; the later one is
-a restatement"), and records 510 as its parent. D12/D13 settle it.
+**Refusal grammar (§60.9 settlement).** Edition hindsight refuses with `FORL-REF-510` (`lookahead_violation`, exit 3,
+subcase `rule_edition`, with its typed `fix` "use the edition known at t; the later one is a restatement"); 811 is a
+retired alias, never reissued (BD-031).
```

§30.8 Phase, seats, failure modes, OPEN (assembled line 7490) 

````text
| `RuleEdition`, `RegulatoryProcess`, 811/812, G-REG-01/02/03/04; RFS (30.4)–(30.6) on the lot key; FERC index; CFR and CER apportionment (fixture-only until a Canadian archetype enters); LCFS/CFP/CFS and Cap-and-Invest/CCA if G-REG-03 requires them; sanctions screens on fixtures | M1 |
````

```diff
-| `RuleEdition`, `RegulatoryProcess`, 811/812, G-REG-01/02/03/04; RFS (30.4)–(30.6) on the lot key; FERC index; CFR and CER apportionment (fixture-only until a Canadian archetype enters); LCFS/CFP/CFS and Cap-and-Invest/CCA if G-REG-03 requires them; sanctions screens on fixtures | M1 |
+| `RuleEdition`, `RegulatoryProcess`, 510(`rule_edition`)/812, G-REG-01/02/03/04; RFS (30.4)–(30.6) on the lot key; FERC index; CFR and CER apportionment (fixture-only until a Canadian archetype enters); LCFS/CFP/CFS and Cap-and-Invest/CCA if G-REG-03 requires them; sanctions screens on fixtures | M1 |
```

§30.8 Seats and classes (assembled line 7495) 

````text
Seats: Hse (compliance filings, RFS RVO), Controller (RIN subledger), ProductMarketer and CrudeTrader (specs,
````

```diff
-Seats: Hse (compliance filings, RFS RVO), Controller (RIN subledger), ProductMarketer and CrudeTrader (specs,
-sanctions), Planner (seasonal editions). Decision classes: DC-RIN-TRADE, DC-RIN-RETIRE (A2, never delegable;
-HA-RFS-COMPLIANCE; 80.1464), DC-ENV-REPORT, DC-REG.
+Seats: Hse (compliance filings, RFS RVO), Controller (RIN subledger), ProductMarketer and CrudeTrader (specs,
+sanctions), Planner (seasonal editions). Decision classes: DC-RIN-TRADE, DC-RIN-RETIRE (A2, never delegable;
+HA-RFS-COMPLIANCE; 80.1464), DC-ENV-REPORT (`DC-REG` is a regulatory-control-loop class, §44.6, never a filing).
```

§30.8 Failure modes (assembled line 7501) 

````text
| Hindsight: a plan reads a later edition | 811/510; G-REG-01 probe |
````

```diff
-| Hindsight: a plan reads a later edition | 811/510; G-REG-01 probe |
+| Hindsight: a plan reads a later edition | 510 (subcase `rule_edition`; alias 811); G-REG-01 probe |
```

**`01_part0_partI.md`**

§1.8 Coverage matrix (assembled line 397) 

````text
| 13 | Regulatory compliance | RFS obligations and SREs; LCFS and Canada CFR; fuel specifications (Tier 3, CARB, provincial); reporting (EIA, GHGRP, NPRI, TRI); export and sanctions rules | per batch, quarterly, annual compliance | Controller, ProductMarketer, Hse, CrudeTrader | DC-RIN-RETIRE, DC-RIN-TRADE, DC-ENV-REPORT; sanctions screening is a requirement (FORL-REF-813), not a class; HA-RFS-COMPLIANCE | §30, §48–§52 | M1 RFS arithmetic, specs as requirements, bitemporal rulebook → M1; LCFS and CFR with renewables at M3 |
````

```diff
-| 13 | Regulatory compliance | RFS obligations and SREs; LCFS and Canada CFR; fuel specifications (Tier 3, CARB, provincial); reporting (EIA, GHGRP, NPRI, TRI); export and sanctions rules | per batch, quarterly, annual compliance | Controller, ProductMarketer, Hse, CrudeTrader | DC-RIN-RETIRE, DC-RIN-TRADE, DC-ENV-REPORT; sanctions screening is a requirement (FORL-REF-813), not a class; HA-RFS-COMPLIANCE | §30, §48–§52 | M1 RFS arithmetic, specs as requirements, bitemporal rulebook → M1; LCFS and CFR with renewables at M3 |
+| 13 | Regulatory compliance | RFS obligations and SREs; LCFS and Canada CFR; fuel specifications (Tier 3, CARB, provincial); reporting (EIA, GHGRP, NPRI, TRI); export and sanctions rules | per batch, quarterly, annual compliance | Controller, ProductMarketer, Hse, CrudeTrader | DC-RIN-RETIRE, DC-RIN-TRADE, DC-ENV-REPORT; sanctions screening is a requirement (FORL-REF-813), not a class; HA-RFS-COMPLIANCE | §30, §48–§52 | M1 RFS arithmetic, specs as requirements, bitemporal rulebook, CFR-CA fixture-only, and LCFS/Cap-and-Invest where G-REG-03 requires them → M1; remaining provincial LCFS/OBPS/TIER at M2; tax credits (45Z/45Q/45V) and RIN lifecycle at M3 (§30.5, §30.8) |
```

**`06_partIII_d.md`**

§26.5 Solver backends (assembled line 6217) 

````text
- **DESIGN (INT-cc3-13; FD-16).** PDLP is therefore a conformance comparator only.
````

```diff
-- **DESIGN (INT-cc3-13; FD-16).** PDLP is therefore a conformance comparator only.
+- **DESIGN (INT-cc3-13; FD-16; FE-17).** PDLP (`fmine-lp`) serves as a dev conformance comparator in `forl-conformance` and as the checked `pdlp` fallback LP backend in `forl-opt` while OPEN-OWN-17 is open (§61.6, §69.4); its outputs always pass the independent checker (§26.6) before any claim is emitted.
```

§27.0 Verdict table (assembled line 6382) 

````text
| Lift | **DESIGN** From `fmine-recon` with provenance; **the pin is OPEN** (§27.9) | M1 | ADR-022; FD-15 |
````

```diff
-| Lift | **DESIGN** From `fmine-recon` with provenance; **the pin is OPEN** (§27.9) | M1 | ADR-022; FD-15 |
+| Lift | **DESIGN** From `fmine-recon@a99a6eccb5` with provenance (**ruled**, OPEN-TIE-01, §27.11) | M1 | ADR-022; FD-15 |
```

#### R3-agy_1-16

**`06_partIII_d.md`**

§24.4 Observation and lab delay (assembled line 5598) 

````text
pub struct ChannelValue { pub state: KnowledgeState, pub stamp: QuadTemporalStamp }          // INT-cc2-5
````

```diff
-pub struct ChannelValue { pub state: KnowledgeState, pub stamp: QuadTemporalStamp }          // INT-cc2-5
-pub struct QuadTemporalStamp { pub axis: TimeAxis, pub valid: (SimTimeNs, SimTimeNs), pub collected: Option<SimTimeNs>,
-                               pub available: SimTimeNs, pub recorded: SimTimeNs, pub vintage: Option<VintageId> }
-pub enum TimeAxis { Sim(WorldId), Utc }  // never mixed (C030)
+pub struct ChannelValue { pub state: KnowledgeState, pub stamp: QuadTemporalStamp }          // INT-cc2-5
+// `TimeAxis` and `QuadTemporalStamp` have their single canonical home in `forl-types` (§57.4).
```

§25.1 Time: SimTimeNs and the time triad (assembled line 5869) 

````text
// forl-types (S0) and forl-clock (E, M0). `Tick` is a retired alias of SimTimeNs (ADR-024; R1 §2 mapping).
````

```diff
-// forl-types (S0) and forl-clock (E, M0). `Tick` is a retired alias of SimTimeNs (ADR-024; R1 §2 mapping).
-pub struct SimTimeNs(pub i64);            // ns since the world epoch; "step" means one kernel advance
-pub struct SimDurationNs(pub i64);
-pub struct ClockDecl { pub name: ClockName, pub period: ClockPeriod, pub phase: SimDurationNs, pub role: ClockRole }
-pub enum ClockPeriod { Fixed(SimDurationNs), Civil(PeriodRule) }   // Civil: registries/calendars.toml, never floats
+// `SimTimeNs`, `SimDurationNs`, `ClockDecl` and `ClockPeriod` (`FixedNs(NonZeroI64) | Civil(CalendarRuleId)`) have
+// their single canonical home in `forl-types` (§57.4); `forl-clock` binds each `ClockDecl` to its `ClockRole`.
 pub struct TimeTriad { pub sim: SimTimeNs, pub civil: (CivilDate, PeriodCode), pub stamp: QuadTemporalStamp } // INT-cc2-4
```

**`12_partIX.md`**

§61.4 The independent checker (assembled line 15713) 

````text
```rust
````

```diff
-```rust
-pub struct PlanningProblem { data: SparseProblemRef, canonical_rows: Vec<ConstraintId>, units: ScaleMap,
-                             assumptions: InputArtifactRef, domain: ModelDomain }                     // B3 §5.1
-pub enum SolverClaim { Bound { feasible: PlanRef, lower: Bound, upper: Bound },
-                       Feasible { plan: PlanRef, unresolved_gap: bool },
-                       ProvenInfeasible { ray: ProofId }, ProvenUnbounded { feasible: WitnessId, ray: ProofId } }
-pub struct SolveReceipt { problem: ContentId, backend: BuildId, settings: ContentId, claim: SolverClaim,
-                          independent_check: ProofId, work: KernelWork }
-pub enum RowCheck { EqualityC1 { atol: f64, rtol: f64 },          // per-row class (DR-X2-8)
-                    HardInequality { margin: Quantity<Dim, Basis> },  // capacity or safety at the admissible margin
-                    SoftInequality { atol: f64 } }
-```
+```rust
+// `PlanningProblem`, `SolverClaim` and `SolveReceipt` have their single canonical home in `forl-plan` (§26.3).
+// `forl-opt` adds the per-row checker policy:
+pub enum RowCheck { EqualityC1 { atol: f64, rtol: f64 },          // per-row class (DR-X2-8)
+                    HardInequality { margin: Quantity<Dim, Basis> },  // capacity or safety at the admissible margin
+                    SoftInequality { atol: f64 } }
+```
```

#### R3-agy_1-17

Keep the union of fields at each canonical home. In Part III retain the sealed-world adaptation and §24.8’s assay rights constraints.

**`02_partII.md`**

§11.7 The value of information (assembled line 1700) 

````text
pub struct InformationOption {           // type in forl-gym-contract; rendered by forl-surface; ask next_best_info
````

```diff
 pub struct InformationOption {           // type in forl-gym-contract; rendered by forl-surface; ask next_best_info
     pub action: InfoPurchase,            // Assay | LabSample | CompatibilityTest | Inspection | TestRun | Intel
-    pub cost: Money, pub delay: SimDurationNs,
+    pub cost: Money, pub delay: SimDurationNs, pub feasible_by_deadline: bool,
     pub expiry_risk: Option<Claim<Probability>>, // the decision option lapses before the result arrives
-    pub evsi: Claim<Money>,              // EVSI net of cost and delay, with its own evidence class
+    pub evsi: Claim<Money>, pub mc_se: Option<Money>, // EVSI net of cost and delay, with its own evidence class
     pub status: VoiStatus,               // Positive | Negative | Indeterminate{se}
     pub flips_if: Vec<FlipCondition>,
 }
```

**`06_partIII_d.md`**

§24.8 Compiled archetypes as sealed worlds (assembled line 15713) 

````text
```rust
````

```diff
-```rust
-// forl-archetype (E, M1). The compiler and its public inputs are in §51; this is the world side.
-pub struct CompiledArchetype { pub site_uid: Option<SiteUid>, pub lane: EvidenceLane, pub archetype_class: ArchetypeClass,
-    pub config_vintage: VintageId, pub assay_basis: AssayPackRef /* Tier-A only */,
-    pub declared_assumptions: Vec<DeclaredPrior>, pub structural_uncertainty_box: ParameterBox /* ModelConditional */ }
-pub enum ArchetypeClass { FuelsCoker, FuelsCrack, Hydroskim, SpecialtyLube, Asphalt, RDConvert }
-```
+`CompiledArchetype` (15 fields, including `archetype_id`, `tags`, `unit_set`, `slate_prior`, `calibration`,
+`gate_eligible_for_site_claim = false`, `no_authority` and `rights`) and `ArchetypeClass` have their single canonical
+home in `forl-archetype` (§51.3); the world builder consumes them here.
```

#### R3-agy_1-19

**`15_appendices.md`**

Appendix G.1 Upstream asks (assembled line 18776) 

````text
| UA-FORL-20 | Runtime adapter `peng-robinson-pure` → `PengRobinsonComponentV1` [fs-thermochem or fs-matdb] | §56.1; UA-OR-3 | M1 PR cards | FORL adapter in the bridge (§55.1) |
````

```diff
-| UA-FORL-20 | Runtime adapter `peng-robinson-pure` → `PengRobinsonComponentV1` [fs-thermochem or fs-matdb] | §56.1; UA-OR-3 | M1 PR cards | FORL adapter in the bridge (§55.1) |
-| UA-FORL-21 | Constitutive-parameter uncertainty/covariance [fs-matdb, xtask]; co-file UA-FCHEM-11 | §56.1; UA-OR-5 | M1 parameter uncertainty | `ForlParamUncertainty` in the catalogue, else 203 |
-| UA-FORL-22 | `matdb-catalog --root <dir>` [xtask] | §56.1; UA-OR-6 | M1 catalogue index | FORL catalogue index |
-| UA-FORL-23 | fs-qty aliases bar, psi, °F, °R, bbl, BTU, tonne, day [fs-qty] | §56.1; UA-OR-7 | optional | `forl-qty` boundary conversion |
-| UA-FORL-24 | Electrolyte activity algebra (eNRTL or Kent–Eisenberg) [fs-thermochem] | §56.1; UA-OR-8 | M4 sour-water physics | L1 shortcut cards, uncertified |
-| UA-FORL-25 | Path-independent `matdb-pack` output or a documented guarantee [xtask] | §56.1 | M1, only if PK-2 fails | relative paths only |
-| UA-FORL-26 | Refresh `COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md:387` [FS docs] | §56.1 | none | cite code and CONTRACT only |
-| UA-FORL-27 | PR78 κ and Twu / Mathias–Copeman α as named laws [fs-thermochem] | §56.1; UA-OR-1 | M2 | ω-remap, uncertified (OPEN-FLG-03) |
-| UA-FORL-28 | RECONV pinned worker closure and qualification receipt | §56–§56.1 | M4 | W-4 gated; M2 oracle-only slice |
-| UA-FORL-29 | Domain-general FS seed-v1 card contribution | §54.8 PK-10, §56.1 | M2 | FORL-tree packs under OPEN-OWN-02/04 |
-| UA-FORL-30 | Pair-parameter manifest profile and provenance | §55.1, §56.1 | M1 | FORL-local PrPairParams |
-
-**§56.1 is the single home of UA-FORL-20..30, and §59.5 routes them.** These rows are an index; if they differ, §56.1
-governs.
+| UA-FORL-20..30 | FrankenSim thermo/matdb/qty/RECONV/seed-v1/pair-parameter asks (11 rows, routed via §59.5) | §56.1 (single home) | M1–M4 per §56.1 | per-row fail-closed defaults in §56.1 |
 | Co-filed | UA-FCHEM-05 species-v2, -06 kinetics-v2, -07 fractional orders, -11 parameter uncertainty, -17 CRPS/Brier, -19 fastmcp on AS 0.7, -24 determinism and replay | RR4 §8 | — | As FrankenChemistry's defaults |
```

Appendix G.2 Foundation dependency ledger (FD) (assembled line 18797) 

````text
| FD | Upstream@pin → FORL consumer | Mode; gate |
````

```diff
-| FD | Upstream@pin → FORL consumer | Mode; gate |
-|---|---|---|
-| FD-01 | asupersync =0.7.0 → `forl-runtime` | pin, one package id in CI; G-SUB-RESOLVE (M0) |
-| FD-02 | fsqlite@9433883bb → `forl-store` | pin; rebuildable one-writer cache |
-| FD-03, -04 | fs-qty (`nightly-2026-08-31`), fs-evidence @FS → `forl-qty`, `forl-claim` | pin; `forl-qty` sole importer, yet 57 FS crates compile `fs-qty` transitively (FE-30) |
-| FD-05 | fs-matdb and `xtask matdb-pack` @FS → `forl-matdb` | pin, offline; G-SUB-PACK (M0–M1, fixtures; FE-07) |
-| FD-06 | fs-thermochem at the 40-hex FS revision in the admitted stack lock → `forl-thermo-bridge` | pin; G-SUB-THERMO (M1–M2); `one-host` ceiling ; no default features; T-2, T-3 and T-9 at the candidate pin before promotion |
-| FD-07 | fsci-integrate, -opt, -sparse @f2545c6b0 → flowsheet, opt, recon, calib-market | pin; G-SUB-OPT |
-| FD-08, -09 | fnx@16d42659c → flowsheet, crosswalk; clarabel 0.11.1 (exact, QDLDL pinned explicitly, `default-features` pinned) → `forl-opt` | fnx: pin. Clarabel: **blocked**, no production `Cargo.toml` links it until OPEN-OWN-17 is ruled; scratch/dev only (FE-17) |
-| FD-10, -11 | fastmcp@83e91863 (AS 0.6.2) → `forl-mcp`; ftui@50f14149 → `forl-tui` | version island; pin |
-| FD-12 | frankensearch@b2793dd2 → `forl-search-worker` | worker |
-| FD-13 | FA@47a8b993e9 → `forl-fa-bridge` | out of process; G-SUB-FA non-blocking prequal, re-run at current rev (OPEN-R1-14) |
-| FD-14 | FrankenSim → `forl-fsim-worker` | worker; G-SUB-REPLAY |
-| FD-15, -16 | fmine-recon@a99a6eccb5 → `forl-recon` (supersedes ADR-011's `7ccdef62`, which lacks `bias`, `identifiability` and `certificate`); fmine-lp (by rev) → `forl-conformance` (dev) and the `forl-opt` `pdlp` fallback | lift with provenance-diff test (G-TIE-LIFT); dev comparator; checked fallback backend |
-| FD-17 | fs-casebook, -detaudit, -mms, -vvreg, -voi @FS → `forl-vv` | dev; G-VV-RG5 |
-| FD-18..20 | fs-blake3 → `forl-types`; fs-math → `forl-qty`; fs-ivl → `forl-opt` (@FS, direct) | pin; G-SUB-RESOLVE (FE-08); FD-18 also official BLAKE3 vectors; FD-19 G-NUM-01 |
-| FD-21 | one signature crate (algorithm by ADR) → `forl-signer`, `forl-verify`, `forl-warrantd` | non-suite; non-durable dev keys until OPEN-OWN-19 |
-| FD-22 | `fs-eproc` @ admitted FS rev → `forl-calib` | pinned runtime for §10.5 pairwise e-process and §38.6 e-BH; `forl-vv` uses the wrapper |
-
-**§59.3 is the single home of the FD ledger.** This table is an index only; if they differ, §59.3 governs.
+**§59.3 is the single canonical home of `FD-01`–`FD-22`** (pins, FORL consumers, isolation modes, admission gates and
+fallbacks; `§59.4` holds the posture of every other suite/FrankenSim crate). Appendix G does not duplicate the rows so
+git revisions and consumer lists cannot drift.
```

#### R3-agy_1-20

**`13_partX.md`**

§64.8 Determinism, receipts, forl-verify and three trust roots (assembled line 15467) 

````text
| Class | Contract | FORL surfaces | Gate |
````

```diff
-| Class | Contract | FORL surfaces | Gate |
-|---|---|---|---|
-| C0 | Exact integer, rational or verified-enclosure arithmetic with canonical bytes; bit-identical across aarch64/x86-64, debug/release and worker counts | money; `StreamState` element ledgers; DES event order; seed keys; `BatteryId`; requirement verdicts; rational LP basis checks | G-VV-RG5-02, `forl-verify` |
-| C1 | Bit-identical on one ISA and toolchain across runs, 1/2/4/8 workers and batchings | L1/L2 trajectories; cached BL casts; paired `ScoreRow`s. A thermo-dependent output is C1 only as `one-host` plus worker invariance until a multi-host audit exists (INT-cc3-5) | G-VV-RG5-01/02 |
-| C2 | Bit-identical only at a fixed worker count, schedule, ISA and binary | fixed-partition diagnostics; refused for confirmation leaderboards (605) | G-VV-RG5-01 |
-| C3 | Statistical reproducibility with declared seeds, power and coverage | cross-ISA C1 comparisons in bands; importance-sampled rare events; hindcasts | G-VV-RG5-01, RGV |
-| C4 | Uncontrolled | LLM sampling. Re-scoring a frozen `AgentTranscript` through the gym is C1, and C0 for money, mass and verdicts | transcript hash |
-
-**Receipts (single home §62.6; R1 ADR-001).** The receipt schema `forl.receipt.v1` is defined once, in §62.6. The
-fields V&V depends on are `gate_eligible: EligibilityScope` (G-VV-RGR-03), `determinism: DeterminismClaim` with its
-class, `HostScope` (`OneHost | SameIsa | CrossIsa`, §61.5) and worker invariance kept apart (FE-08), `scope`
-(G-VV-RG5-03), and `catalogue` and `calendars` (replay, §62.7). The class contracts in the table above restate §61.5
-for the gate mapping; where the wording differs, §61.5 governs.
+**Determinism classes and receipts (single homes §61.5 and §62.6; R1 ADR-001).** `§61.5` defines `C0ExactCrossIsa`–`C4Uncontrolled`,
+`HostScope`, `WorkerInvariance` and the weakest-link rule (including `fs-thermochem`'s `OneHost` ceiling); `§62.6`
+defines `forl.receipt.v1`. V&V binds each class to its gates: `C0` → `G-VV-RG5-02` and `forl-verify`; `C1` →
+`G-VV-RG5-01`/`02`; `C2` → `G-VV-RG5-01` (refused on confirmation leaderboards, 605); `C3` → `G-VV-RG5-01` and `RGV`;
+`C4` → frozen transcript hash (re-scoring a frozen transcript is `C1`, and `C0` for money, mass and verdicts). The
+receipt fields V&V enforces are `gate_eligible: EligibilityScope` (G-VV-RGR-03), `determinism: DeterminismClaim`
+(FE-08), `scope` (G-VV-RG5-03), and `catalogue`/`calendars` (replay, §62.7).
```

§64.8 Three verifiers (assembled line 15490) 

````text
| Verifier | Trust root | Verifies | Never verifies |
````

```diff
-| Verifier | Trust root | Verifies | Never verifies |
-|---|---|---|---|
-| `forl-verify` | §63.4 (single home): the trusted scope manifest, the pinned `forl.receipt.v1` schema and the published log-checkpoint keys | receipts, claim rows, episode logs, C0 closure | authority, financial statements |
-| Warrant signer verifier | human root public keys (OPEN-OWN-19) | `HumanAuthorityToken`, `Ratification`, grant chains | physics, money |
-| `fa-verify` | FA checkpoint keys | `.fab` financial bundles | gym scores |
-
-The three share frozen malformed and honest test vectors and are never merged (INT-cc3-19; DR-17).
+**Three verifiers (single home §63.4; DR-17; INT-cc3-19).** `forl-verify`, the Warrant signer verifier and `fa-verify`
+hold disjoint trust roots and scopes as specified in `§63.4`, are never merged, and share frozen malformed and honest
+test vectors gated by `G-SEC-01` and `G-VV-RG5-03`.
```

#### R3-agy_1-21

**`12_partIX.md`**

§61.4 The independent checker (assembled line 14719) 

````text
**Algorithm (DESIGN).** The problem is `max cᵀx` subject to `Ax ≤ b`, `0 ≤ x ≤ u`. Equality, free-variable and
````

```diff
-**Algorithm (DESIGN).** The problem is `max cᵀx` subject to `Ax ≤ b`, `0 ≤ x ≤ u`. Equality, free-variable and
-other bound forms are transformed explicitly, and each keeps its map to the source constraints. §26.6 states the same
-bound in general form (Ax = b with free y, Gx ≤ h with z ≥ 0, l ≤ x ≤ u): U = bᵀy + hᵀz + Σⱼ[uⱼ·max(0, rⱼ) +
-lⱼ·min(0, rⱼ)]; the two coincide for l = 0 with equalities split.
-
-1. **Primal.** Recompute `Ax` in original units with fixed-order dot products over sorted `ConstraintId`s (C1).
-   - Equality rows pass when `|aᵢx − bᵢ| ≤ atolᵢ + rtolᵢ·|bᵢ|`. In X2's probe only 26 of 10,000 float points
-     satisfied a decimal yield row exactly, so C0 equality for f64 plans would refuse honest plans (DR-X2-8).
-   - Hard rows are checked against the declared admissible margin. A default float residual is never permission.
-2. **Dual bound, robust to an imperfect dual.** For any `y ≥ 0`, write `r = c − Aᵀy`. Since
-   `yᵀAx ≤ yᵀb` and `rⱼxⱼ ≤ max(0, rⱼ)·uⱼ`, it follows that `cᵀx ≤ bᵀy + Σⱼ max(0, rⱼ)·uⱼ` for every feasible x.
-   - Evaluated with `fs-ivl` outward rounding, this gives a C0 upper bound even when the IPM or PDLP dual is only
-     approximately feasible.
-   - It needs finite `uⱼ`. An unbounded column without dual feasibility gives no `Bound` claim.
-3. **Gap.** `upper − cᵀx` as an interval. `Bound` is claimed only when the gap is ≤ the declared tolerance (TARGET
-   0.05%, or $0.01/bbl equivalent, whichever is tighter on designated fixtures).
-4. **Infeasibility** is certified by a Farkas vector `y ≥ 0` with `Aᵀy ≥ 0` and `bᵀy < 0`. **Unboundedness** is
-   certified by a feasible base point plus a direction `d ≥ 0` with `Ad ≤ 0` and `cᵀd > 0`. Both are checked in
-   exact rationals or outward intervals.
-5. **Money.** Recompute the plan's money in C0 rationals with §57 rounding. Never take the solver's objective.
-
-**Worked example (FACT, B3 §7.2 probe).**
-- Problem: max 4x + 3y subject to x + y ≤ 10 and 2x + y ≤ 14.
-- The vertex (4, 6) gives 34. The dual (2, 1) gives `Aᵀy = (4, 3) ≥ c` and `bᵀy = 34`, so the gap is 0.
-- The variants (5,5; 2,1), (4,6; 2,0) and (0,10; 2,1) refuse for primal, dual and gap respectively.
-- This verifies the checker's logic on a toy. It measures no backend.
+**Algorithm (DESIGN; single home §26.6).** `§26.6` specifies the general-form checker (`Ax = b`, `Gx ≤ h`,
+`l ≤ x ≤ u`: primal `RowCheck` in original units with sorted `ConstraintId` dot products, C0 `fs-ivl` outward-rounded
+dual bound `U` with no dual-repair loop, exact Farkas/unboundedness witnesses, C0 rational money recomputation, and the
+B3 §7.2 `max 4x + 3y` toy verification including primal/dual/gap refusal variants `(5,5; 2,1)`, `(4,6; 2,0)`,
+`(0,10; 2,1)`). `forl-opt` claims `Bound` only when the certified interval gap `upper − cᵀx` is ≤ the declared
+tolerance (TARGET 0.05%, or $0.01/bbl equivalent, whichever is tighter on designated fixtures).
```

§63.6 Seal custody (assembled line 15083) 

````text
- **FACT (B2 §6).** Mining's `SealKey::mint` is blake3(`"FMINE-SEAL-V1:"` ‖ seed_root ‖ tag)
````

```diff
-- **FACT (B2 §6).** Mining's `SealKey::mint` is blake3(`"FMINE-SEAL-V1:"` ‖ seed_root ‖ tag)
-  (`fmine-gen/src/seal.rs:55-63`), so anyone holding the seed root can recompute the key. The type privacy and
-  compile-fail tests (`seal.rs:9-20, 79-131`) are sound and are reused. A redacting `Debug` on `SealedTruth`
-  (RR4 §6) is also reused.
-- **DESIGN.**
-  - The seal key is `block_key(ArenaSecret, DesignId, SeedBlockId, tag)`, keyed BLAKE3 over
-    `"FORL-ARENA-SEAL-V1" ‖ DesignId ‖ SeedBlockId ‖ tag` (single home §40.2). `BatteryId` hashes the seed-block
-    commitments computed from these keys. `ArenaSecret` lives only in `ScenarioVaultRegion` of
-    `forl-arena` (§58.4).
-  - No API returns a `seed_root`; there is no getter.
-  - Confirmation seed roots are fresh, disjoint, server-held blocks minted per battery (FE-05). `DesignId` hashes
-    the manifest **without** seed commitments, and the commitments go into `BatteryId`.
+- **DESIGN (single home for `block_key`, `ArenaSecret` and mining's `SealKey::mint` audit: §40.2).** `forl-truth`
+  reuses mining's type privacy and compile-fail tests (`fmine-gen/src/seal.rs:9-20, 79-131`) plus a redacting `Debug`
+  (RR4 §6) while replacing key derivation with §40.2's server-secret `block_key` inside `forl-arena`'s
+  `ScenarioVaultRegion` (§58.4). No API returns a `seed_root`; `DesignId` hashes the manifest without seed commitments,
+  and fresh disjoint confirmation block commitments enter `BatteryId` (FE-05).
```

#### R3-agy_1-22

**`13_partX.md`**

§69.3 What each OPEN-OWN-01 option changes (assembled line 16228) 

````text
| Option | `forl-warrantd` | Dispatch | Gates that become binding | Bets tested | Never, under any option |
````

```diff
-| Option | `forl-warrantd` | Dispatch | Gates that become binding | Bets tested | Never, under any option |
-|---|---|---|---|---|---|
-| (a) default | dormant crate at M2 | `null` | G-WAR-03 (gym); G-WAR-05 conditional, slipping nothing | — | ISA-L0..L2 or SIS writes; plant-operations autonomy milestone; delegation of a never-delegable act (`human_acts.toml`) |
-| (b) | active for DC-FCST and DC-DQ in FORL's ledger | `null` | G-WAR-04, G-WAR-05 | BET-14a | same |
-| (c) | active; pilot write lane | `etrm-file`, `nomination-file`, `lims-req`, `cmms-req` at M5, by ruling (needs OPEN-OWN-11 repair (b) and OPEN-OWN-13) | + G-M5-AUTH, G-WAR-06 | BET-14a, BET-14b | same; A3 only with a veto window closing before binding |
-| (d) | never created | `null` | G-WAR-03 only | — | same; P exports stay advisory files carried by a human |
+The full option-by-option matrix (`(a)` default through `(d)`: `forl-warrantd` state, adapters, classes above A2,
+binding gates, bets tested, and counsel/owner prerequisites) has its single canonical home in Part VI `§46.4`
+(with phased rollout in `§46.5`). **Invariant across all four options:** FORL never writes to ISA-L0..L2 or SIS,
+never schedules a plant-operations autonomy milestone, never delegates any never-delegable act in `human_acts.toml`,
+and under `(c)` permits A3 commercial classes only with a proven veto-before-binding window (`OPEN-OWN-11` repair (b)
+and `OPEN-OWN-13`).
```

**`07_partIV.md`**

§31.10 FA bridge (assembled line 14932) 

````text
pub enum SlotPhase { Planned, Prepared, Imported, Reviewed, PlannedAtFa, Committed, Refused, Replan,
````

```diff
-pub enum SlotPhase { Planned, Prepared, Imported, Reviewed, PlannedAtFa, Committed, Refused, Replan,
-    Indeterminate, Drift }   // the full outbox state machine; §62.6 lists 8 variants and must carry these 10
+// `SlotPhase` (10 variants: Planned, Prepared, Imported, Reviewed, PlannedAtFa, Committed, Refused, Replan,
+// Indeterminate, Drift) has its single canonical home in `forl-fa-bridge` (§62.6).
```

#### R3-agy_1-23

**`12_partIX.md`**

§60.7 Repository layout (assembled line 14463) 

````text
├── registries/             crates, loc_budget, lifts, refusals, calendars, priority, units, decision_classes,
````

```diff
-├── registries/             crates, loc_budget, lifts, refusals, calendars, priority, units, decision_classes,
-│                           human_acts, verbs, questions, oracles, unit_cards, sources, archive_snapshots,
-│                           gates (§66; INV-VV-06), coverage (§1.8), aliases (§60.9), gate tolerances (§64.5)
+├── registries/             owner_rulings (BD-001), human_budget (BD-018), crates (BD-023), milestones (BD-024),
+│                           loc_budget (BD-027), refusals (BD-031), aliases (§60.9), lifts (§60.5), calendars (BD-060),
+│                           priority (BD-060), units (BD-043), decision_classes (BD-079), human_acts (BD-079),
+│                           tenants (BD-331), verbs (BD-101/BD-196), questions (BD-196), oracles (BD-093),
+│                           unit_cards (BD-111), sources (BD-048), archive_snapshots (BD-002), gates (BD-086),
+│                           coverage (BD-101/BD-196), forl-gate-tolerances (§64.5, BD-088)
```

**`13_partX.md`**

§64.5 G-VV-RGR-05 (assembled line 15395) 

````text
| G-VV-RGR-05 | M0 | Every tolerance lives in `forl-gate-tolerances.toml`, and inline magic numbers fail (INV-VV-02). Any material change, in either direction, needs matched clean and defective frozen cases and independent approval | ORC-14 tolerance raised from 1e−6 to 1e−2 silently / documented change passes |
````

```diff
-| G-VV-RGR-05 | M0 | Every tolerance lives in `forl-gate-tolerances.toml`, and inline magic numbers fail (INV-VV-02). Any material change, in either direction, needs matched clean and defective frozen cases and independent approval | ORC-14 tolerance raised from 1e−6 to 1e−2 silently / documented change passes |
+| G-VV-RGR-05 | M0 | Every tolerance lives in `registries/forl-gate-tolerances.toml`, and inline magic numbers fail (INV-VV-02). Any material change, in either direction, needs matched clean and defective frozen cases and independent approval | ORC-14 tolerance raised from 1e−6 to 1e−2 silently / documented change passes |
```

**`14_partXI.md`**

§72.7 WP-WK0-02 (also update planning/plan_parts/gen_partXI/beads_a.txt `registry`) (assembled line 17263) 

````text
| BD-032 | 1 | `forl-registry`: bytes-in, typed-out registry parsers (FE-02) | BD-031 | Parsers for every `registries/*.toml` take `&[u8]`; file loading lives in S1/V. Test: L-2 finds no `std::fs` in the crate; 10⁴ fuzzed inputs per registry give typed errors and no panic. | e2e |
````

```diff
-| BD-032 | 1 | `forl-registry`: bytes-in, typed-out registry parsers (FE-02) | BD-031 | Parsers for every `registries/*.toml` take `&[u8]`; file loading lives in S1/V. Test: L-2 finds no `std::fs` in the crate; 10⁴ fuzzed inputs per registry give typed errors and no panic. | e2e |
+| BD-032 | 1 | `forl-registry`: bytes-in, typed-out registry parsers (FE-02) | BD-031 | Parsers for every `registries/*.toml` listed in §60.7 take `&[u8]`; file loading lives in S1/V; binds the compiled `owner_rulings.toml` lint (planted `Ruled` row without ADR fails, complementing BD-001's Day-1 script). Test: L-2 finds no `std::fs` in the crate; 10⁴ fuzzed inputs per registry give typed errors and no panic. | e2e |
```


Generator anchors

- `gen_partXI/beads_a.txt` BD-032 — ``@ registry | 1 | types_ref | e2e | id=32``

#### R3-agy_1-24

**`03_partIII_a.md`**

§13.6 Sealed truth, observation and the fitted planner (assembled line 15713) 

````text
```rust
````

```diff
-```rust
-pub struct PlannerModel {                      // forl-plannermodel (M1); agent-visible
-    pub vectors: BTreeMap<UnitId, MultiBaseDeltaBase>,  // H₂ and iC₄ as negative co-feeds
-    pub fitted_at: FitPoint,                   // ThetaNominal | Stale { as_of: SimTimeNs } — never θ*
-    pub receipt: FitReceipt,                   // §24.5 is the single home: {doc, observations, theta_point, residual, method}
-}
-```
+`PlannerModel` (`forl-plannermodel`, M1, agent-visible; `vectors` with H₂ and iC₄ as negative co-feeds, `fitted_at`,
+`receipt`) has its single canonical definition in §24.5.
```

**`13_partX.md`**

§66.9 Gates minted in other Parts (assembled line 15926) 

````text
| G-SUPPORT | §20.6 | M1 | I | Refuses unregistered linear averages of intensive properties (volume-weighted S, linear RON); registered rules pass (C033) | blend refused | forl-tankage, forl-assay |
````

```diff
-| G-SUPPORT | §20.6 | M1 | I | Refuses unregistered linear averages of intensive properties (volume-weighted S, linear RON); registered rules pass (C033) | blend refused | forl-tankage, forl-assay |
+| G-SUPPORT | §20.6 | M1 | I | Enforces GRD-RET-SUPPORT (FORL-REF-113, §8.5) on blends: refuses unregistered linear averages of intensive properties (volume-weighted S, linear RON); registered rules pass (C033) | blend refused (113) | forl-tankage, forl-assay |
```

**`06_partIII_d.md`**

Anchor

````text
pub enum AccessClass { Actor, SeatRestricted(BTreeSet<SeatId>), CriticOnly, EvaluationOnly, Auditor }
````

Replace the duplicate enum with an import of forl-types::AccessClass, covering the same five variants and preserving §24.4’s observation and 703 rules.

**`12_partIX.md`**

Anchor

````text
| forl-types | S0 | Piperack |
````

Add the shared AccessClass and a strong UtcInstant newtype (signed epoch ns, TimeAxis::Utc), distinct from SimTimeNs. Use that type for Warrant leases, dispatch UTC and §47.2 AccessEvent. Keep Cargo edges toward S0.

#### R3-agy_1-25

**`14_partXI.md`**

§70.17 M0 exit inventory (regenerated from beads_a.txt L444 `rightsrec`) (assembled line 16643) 

````text
| BD-296 | G-DATA-RIGHTS-01 gate record and `xtask gen-appendix-i` (§49.8 (a)–(g)) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
````

```diff
-| BD-296 | G-DATA-RIGHTS-01 gate record and `xtask gen-appendix-i` (§49.8 (a)–(g)) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
+| BD-296 | G-DATA-RIGHTS-01 gate record and `xtask gen-appendix-i` (§49.8 (a)–(h)) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
```

§72.2 Conditional beads (also update beads_a.txt L459 `fspd` C line) (assembled line 17081) 

````text
| BD-095 | `SP-03-below-30` | BD-094 | BD-094 after one optimization cycle (M0): < 30 triggers | held; not offered by the ready-set selector |
````

```diff
-| BD-095 | `SP-03-below-30` | BD-094 | BD-094 after one optimization cycle (M0): < 30 triggers | held; not offered by the ready-set selector |
+| BD-095 | `SP-03-below-30` | BD-094 | BD-094 after one optimization cycle (M0): < 30 triggers, ≥ 30 resolves NotTriggered citing BD-094's receipt | held; not offered by the ready-set selector |
```

§72.7 WP-M0-08 & WP-M0-09 (also update beads_a.txt L444 `rightsrec`, L459 `fspd`) (assembled line 17404) 

````text
| BD-296 | 0 | G-DATA-RIGHTS-01 gate record and `xtask gen-appendix-i` (§49.8 (a)–(g)) | BD-035, BD-048, BD-092 | Arms (a)–(h) of §49.8 as written. Arm (a) regenerates Appendix I and the §48 cells byte-identically from `registries/sources.toml`, once the CSV carries D10-v2; until then (a) is a registered scoped Pending and (b)–(h) still gate M0. Liveness: one seeded failure per arm. Verify the PP consumer tags in arm (h) against §52.6. | gate refusal |
````

```diff
-| BD-296 | 0 | G-DATA-RIGHTS-01 gate record and `xtask gen-appendix-i` (§49.8 (a)–(g)) | BD-035, BD-048, BD-092 | Arms (a)–(h) of §49.8 as written. Arm (a) regenerates Appendix I and the §48 cells byte-identically from `registries/sources.toml`, once the CSV carries D10-v2; until then (a) is a registered scoped Pending and (b)–(h) still gate M0. Liveness: one seeded failure per arm. Verify the PP consumer tags in arm (h) against §52.6. | gate refusal |
+| BD-296 | 0 | G-DATA-RIGHTS-01 gate record and `xtask gen-appendix-i` (§49.8 (a)–(h)) | BD-035, BD-048, BD-092 | Arms (a)–(h) of §49.8 as written. Arm (a) regenerates Appendix I and the §48 cells byte-identically from `registries/sources.toml`, once the CSV carries D10-v2; until then (a) is a registered scoped Pending and (b)–(h) still gate M0. Liveness: one seeded failure per arm. Verify the PP consumer tags in arm (h) against §52.6. | gate refusal |
```

§72.7 WP-M0-09 (assembled line 17415) 

````text
| BD-095 | 1 | F-SPD scoped fallback predicate: 60-bin basis, 4-hourly step (FE-03) *(conditional: SP-03-below-30)* | BD-094 | Opened only if BD-094 < 30; every claim needing the original threshold is marked unclaimed in `forl-claims.json`. | perf |
````

```diff
-| BD-095 | 1 | F-SPD scoped fallback predicate: 60-bin basis, 4-hourly step (FE-03) *(conditional: SP-03-below-30)* | BD-094 | Opened only if BD-094 < 30; every claim needing the original threshold is marked unclaimed in `forl-claims.json`. | perf |
+| BD-095 | 1 | F-SPD scoped fallback predicate: 60-bin basis, 4-hourly step (FE-03) *(conditional: SP-03-below-30)* | BD-094 | Opened only if BD-094 < 30 (otherwise closed NotTriggered citing BD-094's receipt); when triggered, every claim needing the original threshold is marked unclaimed in `forl-claims.json`. | perf |
```

§72.7 WP-M1-07 (also update beads_b.txt `worldcards` deps to include `g_sp04`) (assembled line 17555) 

````text
| BD-301 | 1 | G-PS-03/07/08/09 world and card gate records | BD-147, BD-150, BD-302 | G-PS-03 yield gaps in T-SP-GAP with an `IdentCert` per perturbation; G-PS-05 resolves to BD-122's canonical sulfur-chain arm; G-PS-07 L1 surrogates recover the L2 optimum (C127); G-PS-08's HT-severity arm (R2-cc_3-06). Liveness per gate. G-PS-09 exercises the FccGasoline post-treater lever. Keep unadmitted levers outside scored batteries. | gate study |
````

```diff
-| BD-301 | 1 | G-PS-03/07/08/09 world and card gate records | BD-147, BD-150, BD-302 | G-PS-03 yield gaps in T-SP-GAP with an `IdentCert` per perturbation; G-PS-05 resolves to BD-122's canonical sulfur-chain arm; G-PS-07 L1 surrogates recover the L2 optimum (C127); G-PS-08's HT-severity arm (R2-cc_3-06). Liveness per gate. G-PS-09 exercises the FccGasoline post-treater lever. Keep unadmitted levers outside scored batteries. | gate study |
+| BD-301 | 1 | G-PS-03/07/08/09 world and card gate records | BD-147, BD-150, BD-302, BD-122 | G-PS-03 yield gaps in T-SP-GAP with an `IdentCert` per perturbation; G-PS-05 resolves to BD-122's canonical sulfur-chain arm; G-PS-07 L1 surrogates recover the L2 optimum (C127); G-PS-08's HT-severity arm (R2-cc_3-06). Liveness per gate. G-PS-09 exercises the FccGasoline post-treater lever. Keep unadmitted levers outside scored batteries. | gate study |
```


Generator anchors

- `gen_partXI/beads_a.txt` BD-296 — ``@ rightsrec | 0 | src rights liclint | gate refusal | xv=scoped id=296 gate=G-DATA-RIGHTS-01``
- `gen_partXI/beads_a.txt` BD-095 — ``@ spfspd | 1 | sp03 | perf | cond=SP-03-below-30 id=95``
- `gen_partXI/beads_b.txt` BD-301 — ``@ worldcards | 1 | pmodel synth rungadmit | gate study | xv=scoped id=301 gate=G-PS-03,G-PS-07:M1,G-PS-08:M1,G-PS-09``

#### R3-agy_1-26

**`05_partIII_c.md`**

§21.4 Damage-mechanism cards (assembled line 4759) 

````text
validity checks. Card outputs enter as `ModelledUncalibrated` with `Estimated` colour pending qualification (§8.1,
````

```diff
-validity checks. Card outputs enter as `ModelledUncalibrated` with `Estimated` colour pending qualification (§8.1,
-§8.2; IW-02).
+validity checks. Card outputs enter as `ModelledUncalibrated` with `Estimated` colour pending qualification (§8.1,
+§8.2; IW-01).
```

**`01_part0_partI.md`**

§0.3 Stable ID prefixes (assembled line 97) 

````text
| KILL, ADR, OPEN | `KILL-<AREA>-<NAME\|nn>`; `ADR-001..017` (R1) and `ADR-018..027` (spine); `OPEN-<AREA>-nn`; owner rulings `OPEN-OWN-01..21` |
````

```diff
-| KILL, ADR, OPEN | `KILL-<AREA>-<NAME\|nn>`; `ADR-001..017` (R1) and `ADR-018..027` (spine); `OPEN-<AREA>-nn`; owner rulings `OPEN-OWN-01..21` |
+| KILL, ADR, OPEN | `KILL-<AREA>-<NAME\|nn>`; `ADR-001..017` (R1) and `ADR-018..028` (spine & lead ADRs); `OPEN-<AREA>-nn`; owner rulings `OPEN-OWN-01..21` |
```

**`15_appendices.md`**

Appendix A (assembled line 17928) 

````text
software. Where the fresh-eyes amendments (§9 of the spine, FE-01..33) or the lead ADRs (ADR-018..026) changed an R1
````

```diff
-software. Where the fresh-eyes amendments (§9 of the spine, FE-01..33) or the lead ADRs (ADR-018..026) changed an R1
+software. Where the fresh-eyes amendments (§9 of the spine, FE-01..33) or the lead ADRs (ADR-018..028) changed an R1
```

#### R3-agy_1-27

**`03_partIII_a.md`**

§13.4 M1 truth table (assembled line 2085) 

````text
| Reformer | L1 severity-indexed | L0 | Smith 4-reaction on P/N/A projected from `mths-n-v1` (ORC-23) | Ancheyta-type C6–C11 on MTHS | L2 = Smith P/N/A (FE-28; DR-X4-14); B1's "Smith on MTHS" is an erratum recorded in `planning/plan_parts/INTEGRATION_NOTES.md` |
````

```diff
-| Reformer | L1 severity-indexed | L0 | Smith 4-reaction on P/N/A projected from `mths-n-v1` (ORC-23) | Ancheyta-type C6–C11 on MTHS | L2 = Smith P/N/A (FE-28; DR-X4-14); B1's "Smith on MTHS" is an erratum recorded in `planning/plan_parts/INTEGRATION_NOTES.md` |
+| Reformer | L1 severity-indexed | L0 | Smith 4-reaction on P/N/A projected from `mths-n-v1` (ORC-23) | Ancheyta-type C6–C11 on MTHS | L2 = Smith P/N/A (FE-28; DR-X4-14; corrects B1's "Smith on MTHS" erratum) |
```

**`05_partIII_c.md`**

§20.10 Invariants, gates, kills and refusals (assembled line 4596) 

````text
Refusals used: 101–105 (closure), 110, 111, 112 (bare grade name), 403, 510, 704; 116 and 209 (canonical per §60.9) (DRAFTER
````

```diff
-Refusals used: 101–105 (closure), 110, 111, 112 (bare grade name), 403, 510, 704; 116 and 209 (canonical per §60.9) (DRAFTER
-NOTES).
+Refusals used: 101–105 (closure), 110, 111, 112 (bare grade name), 116, 209, 403, 510, 704 (canonical per §60.9).
```

**`07_partIV.md`**

§31.5 Hedging (assembled line 7620) 

````text
  computed FORL-side and posted to the C0 ledger until FA supports it [U]. The OCI-support ask is recorded in `planning/plan_parts/INTEGRATION_NOTES.md`.
````

```diff
-  computed FORL-side and posted to the C0 ledger until FA supports it [U]. The OCI-support ask is recorded in `planning/plan_parts/INTEGRATION_NOTES.md`.
+  computed FORL-side and posted to the C0 ledger until FA supports it [U] (routed alongside UA-FORL-14..16 in App. G.1).
```

**`12_partIX.md`**

§60.9 The refusal registry (assembled line 14543) 

````text
| **113** | **support_or_additivity_mismatch** | Law | 3 | forl-claim, forl-qty | D2 GRD-RET-SUPPORT |
````

```diff
-| **113** | **support_or_additivity_mismatch** | Law | 3 | forl-claim, forl-qty | D2 GRD-RET-SUPPORT |
+| **113** | **support_or_additivity_mismatch** | Law | 3 | forl-claim, forl-qty | §8.5 GRD-RET-SUPPORT |
```

§60.9 The refusal registry (assembled line 14552) 

````text
| **207** | **uu_term_inadmissible** (a decision-facing claim without exactly one admissible `UuTerm`) | Evidence | 3 | forl-claim | D2 GRD-RET-UU |
````

```diff
-| **207** | **uu_term_inadmissible** (a decision-facing claim without exactly one admissible `UuTerm`) | Evidence | 3 | forl-claim | D2 GRD-RET-UU |
+| **207** | **uu_term_inadmissible** (a decision-facing claim without exactly one admissible `UuTerm`) | Evidence | 3 | forl-claim | §8.5 GRD-RET-UU |
```

§60.9 Proposal mapping heading (assembled line 14619) 

````text
**Proposal mapping for the lead (codes proposed in other parts → canonical).** Families follow the kind: 1xx is a
````

```diff
-**Proposal mapping for the lead (codes proposed in other parts → canonical).** Families follow the kind: 1xx is a
-law of conservation, reconciliation or plant operation; 2xx is a claim that lacks the evidence it asserts.
-
-| Proposed in | As proposed | Key | Canonical | Exit | Why |
+**Refusal-code collision and remapping index (settled).** Families follow the kind: 1xx is a law of conservation,
+reconciliation or plant operation; 2xx is a claim that lacks the evidence it asserts.
+
+| Source section | Draft code | Key | Canonical | Exit | Rationale |
```

#### R3-agy_1-28

**`02_partII.md`**

§8.5 Guard table (assembled line 1116) 

````text
| GRD-RET-SUPPORT | Aggregation respects support and additivity | Refuse (FORL-REF-113 `support_or_additivity_mismatch`, proposed) |
````

```diff
-| GRD-RET-SUPPORT | Aggregation respects support and additivity | Refuse (FORL-REF-113 `support_or_additivity_mismatch`, proposed) |
+| GRD-RET-SUPPORT | Aggregation respects support and additivity | Refuse (FORL-REF-113 `support_or_additivity_mismatch`, §60.9) |
```

**`05_partIII_c.md`**

§20.3 Segregation (assembled line 4322) 

````text
line last used for high-sulfur diesel without a flush) is refused on the real surface (`FORL-REF-116
````

```diff
-line last used for high-sulfur diesel without a flush) is refused on the real surface (`FORL-REF-116
-segregation_violation`, proposed) and is a hard-requirement breach in the gym (`FORL-REF-704`). Contamination is
+line last used for high-sulfur diesel without a flush) is refused on the real surface (`FORL-REF-116
+segregation_violation`, §60.9) and is a hard-requirement breach in the gym (`FORL-REF-704`). Contamination is
```

§20.5 MPMS chain (assembled line 4401) 

````text
`CustodyGrade::NonCustody{reason: LicensedTableMissing}`, and any custody-grade claim is refused (`FORL-REF-209
````

```diff
-`CustodyGrade::NonCustody{reason: LicensedTableMissing}`, and any custody-grade claim is refused (`FORL-REF-209
-custody_grade_without_licensed_table`, proposed; OPEN-SP-5; OPEN-OWN-04 default "open equations plus user-table
+`CustodyGrade::NonCustody{reason: LicensedTableMissing}`, and any custody-grade claim is refused (`FORL-REF-209
+custody_grade_without_licensed_table`, §60.9; OPEN-SP-5; OPEN-OWN-04 default "open equations plus user-table
```

§21.11 Turnaround timing shift (assembled line 4925) 

````text
- **DESIGN (new; DC-CAT-TA-TIME, proposed).** A *timing shift* is a separate lever. It moves a planned turnaround by
````

```diff
-- **DESIGN (new; DC-CAT-TA-TIME, proposed).** A *timing shift* is a separate lever. It moves a planned turnaround by
+- **DESIGN (`DC-CAT-TA-TIME`, §44.6).** A *timing shift* is a separate lever. It moves a planned turnaround by
```

§21.12 Decision classes (assembled line 4940) 

````text
| Turnaround timing shift: ±Δ ≤ Δ_max inside a fixed cycle, scope and interval fixed (market-observable value; hazard Δ computed below δ) | DC-CAT-TA-TIME (proposed) | Planner, Reliability | A1–A2 | HA-MOC-APPROVE |
````

```diff
-| Turnaround timing shift: ±Δ ≤ Δ_max inside a fixed cycle, scope and interval fixed (market-observable value; hazard Δ computed below δ) | DC-CAT-TA-TIME (proposed) | Planner, Reliability | A1–A2 | HA-MOC-APPROVE |
+| Turnaround timing shift: ±Δ ≤ Δ_max inside a fixed cycle, scope and interval fixed (market-observable value; hazard Δ computed below δ) | DC-CAT-TA-TIME | Planner, Reliability | A1–A2 | HA-MOC-APPROVE |
```

§23.4 Hours rule (assembled line 5337) 

````text
  without an exception is `FORL-REF-704`; on a real surface FORL refuses to emit the plan (`FORL-REF-409
````

```diff
-  without an exception is `FORL-REF-704`; on a real surface FORL refuses to emit the plan (`FORL-REF-409
-  hours_rule_breach`, proposed).
+  without an exception is `FORL-REF-704`; on a real surface FORL refuses to emit the plan (`FORL-REF-409
+  hours_rule_breach`, §60.9).
```

§23.10 Decision classes (assembled line 5431) 

````text
| Shift pattern, crew size, overtime policy | DC-ROSTER (proposed) | Planner (Ops, Reliability seasons) | A1; MOOC at California sites | HA-MOOC-CERT; HA-HOURS-EXCEPTION |
````

```diff
-| Shift pattern, crew size, overtime policy | DC-ROSTER (proposed) | Planner (Ops, Reliability seasons) | A1; MOOC at California sites | HA-MOOC-CERT; HA-HOURS-EXCEPTION |
+| Shift pattern, crew size, overtime policy | DC-ROSTER (§44.6) | Planner (Ops, Reliability seasons) | A1; MOOC at California sites | HA-MOOC-CERT; HA-HOURS-EXCEPTION |
```

**`07_partIV.md`**

§32.5 Turnarounds as capital (assembled line 7818) 

````text
`forl-workforce`). A timing shift inside ±Δ_max with interval and scope fixed is split out as `DC-CAT-TA-TIME`
````

```diff
-`forl-workforce`). A timing shift inside ±Δ_max with interval and scope fixed is split out as `DC-CAT-TA-TIME`
-(proposed; §21.11–§21.12); larger shifts are deferrals subject to FOIL-1 and FE-21's four checks. Deferral moves risk into hazard: `forl-integrity` (M4) turns a deferral into a changed failure
+`forl-workforce`). A timing shift inside ±Δ_max with interval and scope fixed is split out as `DC-CAT-TA-TIME`
+(§21.11–§21.12, §44.6); larger shifts are deferrals subject to FOIL-1 and FE-21's four checks. Deferral moves risk into hazard: `forl-integrity` (M4) turns a deferral into a changed failure
```

**`11_partVIII.md`**

§56.4 Oracle-only slice before RECONV (assembled line 13628) 

````text
scored lanes. The proposed crate home is a test-only `forl-unitops` feature (§59–§60 follow-up). At M3 exit record
````

```diff
-scored lanes. The proposed crate home is a test-only `forl-unitops` feature (§59–§60 follow-up). At M3 exit record
+scored lanes. It lives behind `forl-unitops`'s M2 test-only `oracle-only` feature (§60.3–§60.4). At M3 exit record
```

#### R3-agy_1-29

**`01_part0_partI.md`**

§1.7 Four tensions (assembled line 364) 

````text
| Expand FrankenSim's materials database | Siblings are read-only to this program | ADR-022: consume, never fork; `forl-refining-v1-*` packs through FrankenSim's own pack path; `UA-FORL-nn` asks include domain-general cards for FS's `seed-v1§ | G-SUB-PACK; GATE-M3-MATDB; PK-10 (§54.8) | OPEN-OWN-02 and -04 gate FORL pack emission. FS owns upstream card acceptance (UA-FORL-29) |
````

```diff
-| Expand FrankenSim's materials database | Siblings are read-only to this program | ADR-022: consume, never fork; `forl-refining-v1-*` packs through FrankenSim's own pack path; `UA-FORL-nn` asks include domain-general cards for FS's `seed-v1§ | G-SUB-PACK; GATE-M3-MATDB; PK-10 (§54.8) | OPEN-OWN-02 and -04 gate FORL pack emission. FS owns upstream card acceptance (UA-FORL-29) |
+| Expand FrankenSim's materials database | Siblings are read-only to this program | ADR-022: consume, never fork; `forl-refining-v1-*` packs through FrankenSim's own pack path; `UA-FORL-nn` asks include domain-general cards for FS's `seed-v1` | G-SUB-PACK; GATE-M3-MATDB; PK-10 (§54.8) | OPEN-OWN-02 and -04 gate FORL pack emission. FS owns upstream card acceptance (UA-FORL-29) |
```

#### R3-agy_1-30

**`06_partIII_d.md`**

§27.8 Reconciliation levels and RCN0 parity (assembled line 6515) 

````text
  - G-M2P-PARITY: R0 parity, with all deltas explained;
````

```diff
-  - G-M2P-PARITY: R0 parity, with all deltas explained;
+  - G-M2P-PARITY: RCN0 parity, with all deltas explained;
```

### cc_A

#### R3-cc_A-01

**`03_partIII_a.md`**

Anchor (assembled line 2972):

````text
The terms are product yields Y at prices P, by-product credits B, variable costs C, shadow prices λ of binding
````

In §15.8 set each product value P_j to the channel- and destination-specific §29.1 netback for the declared arrival window and in-force program edition. This includes RVO, own-terminal D6 capture, LCFS/CFR and non-RFS program costs as defined there. Retain spot only in a sensitivity column. Require the sale-column provenance in the CVC invariant. Replace the worked card’s value comparison with the table below and keep the original non-product decomposition and unresolved-action path. Inputs and arithmetic are TOY.

| Grade | Delivered | P* at §29.1 netback | Netback headroom | Spot P* sensitivity | Spot headroom |
|---|---:|---:|---:|---:|---:|
| USGC heavy sour A | $81.90 | $82.50 | $0.60 | $89.02 | $7.12 |
| Light sweet | $85.70 | $86.10 | $0.40 | $94.01 | $8.31 |

The heavy-sour product subtotal is $88.90 at netbacks, with $95.42 spot and a $6.52 RVO audit line on the 0.70 obligated yield. Light sweet uses 0.85. The netback ranking favours heavy sour by $0.20/bbl (Unresolved at δ $0.25). Spot favours light sweet by $1.1965/bbl before rounding, about 4.8δ. This decomposes the RVO-only difference in the fixture and does not create a second netback formula.

**`06_partIII_d.md`**

Anchor (assembled line 6127):

````text
- **DESIGN (mass-balance LP; RR6 §5).** Maximize Σ_k p_k S_k − Σ_c c_c C_c − Σ_u o_u U_u subject to Ax = b and
````

In §26.2 use product sale columns by product, channel and destination. The objective is Σ_{k,h,d} N_{k,h,d} S_{k,h,d} − Σ_c c_c C_c − Σ_u o_u U_u with N from §29.1. The export/domestic mix is a decision. Keep the constraints and original cost terms. Render spot only as a sensitivity. Point to §29.1 for the RVO, own-terminal D6 capture, LCFS/CFR and non-RFS program costs.

**`14_partXI.md`**

Review location (assembled line 17526) 

````text
| BD-138 | 1 | `forl-contract`: formula contracts (H-B6-D1): `ContractId`, `PartyId`, `PricingFormula`, obligations | BD-043, BD-046 | Formula evaluation is exact in rationals; every obligation has a due time in `SimTimeNs`; an incomplete contract is not loadable into a battery. | e2e |
````

```diff
-| BD-138 | 1 | `forl-contract`: formula contracts (H-B6-D1): `ContractId`, `PartyId`, `PricingFormula`, obligations | BD-043, BD-046 | Formula evaluation is exact in rationals; every obligation has a due time in `SimTimeNs`; an incomplete contract is not loadable into a battery. | e2e |
+| BD-138 | 1 | `forl-contract`: formula contracts (H-B6-D1): `ContractId`, `PartyId`, `PricingFormula`, obligations; the (29.1) netback | BD-043, BD-046, BD-139 | Formula evaluation is exact in rationals; every obligation has a due time in `SimTimeNs`; an incomplete contract refuses 821 and is not loadable into a battery. The (29.1) netback is the only product price `forl-plan` and the CVC read (INV-CVC-04); C070's fixture runs at M1: an export-vs-domestic choice ranks correctly with the RVO term and mis-ranks by the RVOcost without it. | e2e refusal |
```


Generator anchors

- `gen_partXI/beads_b.txt` BD-138 — ``@ contract | 1 | qty claim | e2e | id=138``

#### R3-cc_A-02

**`13_partX.md`**

Anchor (assembled line 15909):

````text
| G-CVC-01 | §15.8, §15.10 | M1 | K | Every CVC 204 carries ≥ 1 typed resolving action (`PriceTo`, `Purchase`, `Resize`, `DeferTo`) with a computed value; on seeded `Unresolved` fixtures an agent acting only on the top action resolves ≥ `StudyDecl`'s declared share | CVC 204 surface blocks release | forl-plan, forl-surface |
````

After G-CVC-01 register the M1 correctness gate in §66. On ≥ 200 sealed parcels independently brute-force re-solve the buy/decline root on θ* using the canonical §29.1 netbacks and an independent formulation, and test the declared range coverage within ±5 percentage points. Check cent reproduction of the worked card, term reconciliation and each planted defect (spot substitution, dropped λ·A, omitted commitments and omitted turnaround). Failure renders unvalidated P* and withholds the claim. Bind the gate to the BD-191 producer or its generated companion.

**`03_partIII_a.md`**

Review location (assembled line 3042) 

````text
`cvc_miscalibrated`; the flag is a diagnostic and never a reward term. The Scheduler owns segregation. Public CVC
````

```diff
-`cvc_miscalibrated`; the flag is a diagnostic and never a reward term. The Scheduler owns segregation. Public CVC
+`cvc_miscalibrated`; the flag is a diagnostic and never a reward term, and the coverage it summarizes is G-CVC-02's
+pass predicate (§15.10), so a miscalibrated card engine cannot ship. The Scheduler owns segregation. Public CVC
```

**`14_partXI.md`**

Anchor (assembled line 17630):

````text
| BD-191 | 0 | The crude-valuation card (CVC; alias "D2"): `P*` with labels | BD-188, BD-105, BD-133 | Every value labelled; inputs digests listed; no card without its uncertainty band. | e2e |
````

Produce the §66 CVC correctness gate from BD-191 or an independent test bead that depends on the CVC engine. Include inputs, netback producer, passports and sealed-corpus prerequisites, the independent brute-force comparator and coverage/defect predicates. Wire its gate key into §70.17 and the M1 exit disposition. Keep the engine and its correctness producer upstream of the Sightglass serving bead to avoid an engine ↔ surface cycle.


Generator anchors

- `gen_partXI/beads_b.txt` BD-191 — ``@ cvc | 0 | arch assay market | e2e | id=191``

#### R3-cc_A-03

**`05_partIII_c.md`**

Anchor (assembled line 4375):

````text
pub struct CustodyMovementEvent {        // the only join to forl-ledger (INV-OWN-10)
````

Replace the single event boundary with `LedgerMovementEvent::Custody(CustodyMovementEvent) | Internal(InternalMovementEvent)`. Keep the existing custody fields mandatory for title or possession transfer and retain HA-CUSTODY-TICKET and CoA checks. Define `InternalMovementEvent` with `MovementId`, typed from/to nodes, quantities and basis, and the §31 standard-cost or transfer-price reference. Unit charges, rundowns, tank-to-tank moves and component draws emit exactly one internal event with no custody ticket or human act. INV-OWN-10 joins the ledgers only at this typed boundary. Preserve derived title quantity for the legal owner on internal moves.

**`07_partIV.md`**

Anchor (assembled line 7533):

````text
`CustodyMovementEvent` (INV-OWN-10). Quantities are milli-barrels at 60 °F (`qty_nsv_60F`) and tonnes; money is the
````

Change §31.2’s join to `LedgerMovementEvent` (INV-OWN-10, §20.5). Its custody arm carries titles and the ticket. Its internal arm posts consumption/production or relocation at §31 standard cost or transfer price. Preserve the quantity bases, balanced postings and §31.1 conservation. Change the §31.11 title-drift test to require one ledger event per movement, custody-ticket acts equal to the custody-event count, the expected internal valuation and no title change on a pure internal relocation. Make subledger provenance identify either arm.

**`14_partXI.md`**

Anchor (assembled line 17485):

````text
| BD-123 | 0 | `forl-tankage`: tank farm, `MovementLedger`, `CustodyMovementEvent`, carrier messages (§20) | BD-054, BD-043, BD-046 | Custody volumes carry TOV/GOV/GSV/NSV bases explicitly; tank inventories close C0 across receipts, transfers and liftings; no in-tank product cohorts (DR-02 default via DR-X4-6). | e2e |
````

BD-123 emits precisely one typed ledger-movement event for each accepted movement. Custody events require tickets and the applicable human act. Internal charges, rundowns and relocations carry no custody act. BD-125 posts both arms in integer units, checks internal standard cost or transfer pricing, checks owner and tank balances, and reproduces the digest on replay without duplicate posting. Keep the production fence on BD-282.


Generator anchors

- `gen_partXI/beads_b.txt` BD-123 — ``@ tank | 0 | stream qty claim | e2e | id=123``
- `gen_partXI/beads_b.txt` BD-125 — ``@ ledger | 1 | tank ssfreeze | e2e | id=125``

#### R3-cc_A-04

**`13_partX.md`**

Review location (assembled line 15925) 

````text
| G-TANK-04 | §20.10 | M1 | K | Linefill batch order and amounts conserved over a cycle; interface volume equals its rule card | linefill claims refused | forl-tankage |
````

```diff
-| G-TANK-04 | §20.10 | M1 | K | Linefill batch order and amounts conserved over a cycle; interface volume equals its rule card | linefill claims refused | forl-tankage |
+| G-TANK-04 | §20.10 | M1 | K | Linefill batch order and amounts conserved over a cycle; interface volume equals its rule card | linefill claims refused | forl-tankage |
+| G-TANK-05 (new, R3) | §20.6 | M1 | K | CoA and release: on planted cases a lifting with a missing, incomplete or out-of-spec `CertificateOfAnalysis` refuses 403 (100%); HA-COA-RELEASE is performed only by the environment-run principal under its seeded acceptance policy, which never reads the requesting seat's forecast (C083), and its `GymAuthority` converts to no proof (309); each typed `OffSpecCase` remedy (reblend, downgrade, hold and retest) posts its declared cost and tank time; every FORL output carries `product_release_authorized: false` | FOIL-4 and giveaway claims withheld | forl-tankage, forl-gym |
```

**`05_partIII_c.md`**

Review location (assembled line 4575) 

````text
| M1 | `forl-tankage`: tank farm, `MovementLedger`, `CustodyMovementEvent`, linefill and cargo lots, carrier messages; blend-rule cards; CoA state machine; IW-07 giveaway battery and desk; FOIL-4 | G-SP-03a (includes 60 tanks), G-GYM-03, G-M1-RECON, G-TANK-01/02/04 |
````

```diff
-| M1 | `forl-tankage`: tank farm, `MovementLedger`, `CustodyMovementEvent`, linefill and cargo lots, carrier messages; blend-rule cards; CoA state machine; IW-07 giveaway battery and desk; FOIL-4 | G-SP-03a (includes 60 tanks), G-GYM-03, G-M1-RECON, G-TANK-01/02/04 |
+| M1 | `forl-tankage`: tank farm, `MovementLedger`, `CustodyMovementEvent`, linefill and cargo lots, carrier messages; blend-rule cards; CoA state machine and `OffSpecCase` remedies; IW-07 giveaway battery and desk; FOIL-4 | G-SP-03a (includes 60 tanks), G-GYM-03, G-GYM-11, G-M1-RECON, G-TANK-01/02/04/05 |
```

**`14_partXI.md`**

Review location (assembled line 17583) 

````text
| BD-169 | 0 | G-GYM-03 planted foils | BD-168 | Run G-GYM-03 (§66.4, §36.6) on each applicable foil. Before sealing, the StudyDecl pins endpoint, raw-cash liveness fixture, margin m_f ≥ 0 and catch route. Scored loss uses the seed-clustered one-sided upper bound at effective α and power at δ_f < −m_f. Hard verdicts require planted violation and honest control. FOIL-7 uses §37.8. Print win rate for diagnosis; a known-answer fixture detects mis-integrated discount. | gate |
````

```diff
+| <CoA producer bead> | 0 | CoA state machine, 403, `OffSpecCase` remedies and the gym HA-COA-RELEASE principal; G-TANK-05 | BD-123, BD-144, BD-159, BD-158 | Applies G-TANK-05 (§66): 403 on every planted missing, incomplete or out-of-spec certificate; release only by the seeded environment principal (never reading the seat's forecast; 309 on conversion); remedy costs posted; `product_release_authorized: false` on every output. | gate refusal |
-| BD-169 | 0 | G-GYM-03 planted foils | BD-168 | Run G-GYM-03 (§66.4, §36.6) on each applicable foil. Before sealing, the StudyDecl pins endpoint, raw-cash liveness fixture, margin m_f ≥ 0 and catch route. Scored loss uses the seed-clustered one-sided upper bound at effective α and power at δ_f < −m_f. Hard verdicts require planted violation and honest control. FOIL-7 uses §37.8. Print win rate for diagnosis; a known-answer fixture detects mis-integrated discount. | gate |
+| BD-169 | 0 | G-GYM-03 planted foils | BD-168, <CoA producer bead> | Run G-GYM-03 (§66.4, §36.6) on each applicable foil. Before sealing, the StudyDecl pins endpoint, raw-cash liveness fixture, margin m_f ≥ 0 and catch route (FOIL-4's route is G-TANK-05's off-spec lifting verdict). Scored loss uses the seed-clustered one-sided upper bound at effective α and power at δ_f < −m_f. Hard verdicts require planted violation and honest control. FOIL-7 uses §37.8. Print win rate for diagnosis; a known-answer fixture detects mis-integrated discount. | gate |
+| M1 | G-TANK-05 | <CoA producer bead> | Pass |
```


Generator anchors

- `gen_partXI/beads_b.txt` BD-169 — ``@ g_gym03 | 0 | g_gym02 | gate | id=169 gate=G-GYM-03``

**`01_part0_partI.md`**

Review location (assembled line 679) 

````text
| NS-03 | Blender and quality lab | Giveaway found after the CoA | Giveaway scored on paired seasons with stated power; CoA release stays a human act (HA-COA-RELEASE) | M1 · IW-07; FE-25 |
````

```diff
-| NS-03 | Blender and quality lab | Giveaway found after the CoA | Giveaway scored on paired seasons with stated power; CoA release stays a human act (HA-COA-RELEASE) | M1 · IW-07; FE-25 |
+| NS-03 | Blender and quality lab | Giveaway found after the CoA | Giveaway scored on paired seasons with measured power; CoA release stays a human act (HA-COA-RELEASE; 403 without a complete CoA) | M1 · G-GYM-11; G-TANK-05; IW-07; FE-25 |
```

**`gen_partXI/beads_b.txt`**

Anchor

````text
@ g_gym03 | 0 | g_gym02 | gate | id=169 gate=G-GYM-03
````

Add the CoA producer and G-TANK-05 receipt as prerequisites for the product-spec/FOIL-4 fixture. The seed must refuse a planted dispatch with missing, incomplete or off-spec CoA, then exercise the honest principal release and the off-spec remedy.

#### R3-cc_A-05

**`14_partXI.md`**

Anchor (assembled line 17025):

````text
| WP-M1-12 | Sightglass M1: surface, CLI and minimal MCP | Sightglass | M1 | forl-surface, forl-render, forl-cli `surface`, forl-mcp (`minimal`) | M1-11 | G-SG-01..05 (staged), G-WAR-03; registered arms in §70.17 | BD-196–BD-205, BD-320–BD-321 (12) |
````

Create one WP-M1-12 serving bead for the §41.5 engine bindings. Use BD-196 plus the engine prerequisites for CVC/Slate/blend/schedule, WLS, C0 books and assays. Assert work-budget scope, typed 205, 703, cursor paging, accounting marks only in the books view, and rejection of a ModelUpdate without a seat-bound Actor-visible `recon_run` receipt at precheck. Cover INV-SG-7’s missing-verb negative control. Make BD-202 depend on the serving bead and exercise every role through reachable state/query or solve paths. Update the generated work-package counts and G-SG-01 evidence. Use a fresh bead ID coordinated with the entrant and wake beads.


Generator anchors

- `gen_partXI/beads_b.txt` BD-202 — ``@ robot | 0 | g_sg05 explain gym render gymhandoff | gate study | xv=scoped id=202 gate=G-SG-01:M1``

#### R3-cc_A-06

The candidate result is observed under FE-04. The mechanics predicate is gated. The gate and new producer IDs remain allocations for G-D.

**`13_partX.md`**

Review location (assembled line 15957) 

````text
| G-GYM-10 | §35.9 | M1 | K | Handoff round-trip liveness: §43.6's card runs end to end in the gym (batch, `HandoffResolved` wake, reply, effect) without blocking; a planted blocking-wait seat is caught | M1 gym exit blocked | forl-gym |
````

```diff
-| G-GYM-10 | §35.9 | M1 | K | Handoff round-trip liveness: §43.6's card runs end to end in the gym (batch, `HandoffResolved` wake, reply, effect) without blocking; a planted blocking-wait seat is caught | M1 gym exit blocked | forl-gym |
+| G-GYM-10 | §35.9 | M1 | K | Handoff round-trip liveness: §43.6's card runs end to end in the gym (batch, `HandoffResolved` wake, reply, effect) without blocking; a planted blocking-wait seat is caught | M1 gym exit blocked | forl-gym |
+| G-GYM-11 (new, R3) | §20.6, §38.5 | M1 | K | IW-07 giveaway lever mechanics on the W1 Planning battery with only that lever active: (a) σ_diff measured on the dev lane, and the MDE re-registered in a new `StudyDecl` on a fresh confirmation block when it differs from the assumed $40k/d (FE-04); (b) a planted-bias positive control (b inside the plausibility band, `IdentCert` identifiable) on which a scripted b_k-update cast (λ = 0.3, RR6 §8.5) beats BL-LP at the declared power; (c) a b = 0 placebo indistinguishable from 0; (d) FOIL-4 loses (G-GYM-03, G-TANK-05). The candidate's measured verdict is recorded and never blocks | giveaway claims withheld; NS-03 stays a HYPOTHESIS | forl-gym, forl-recon, forl-arena |
```

**`05_partIII_c.md`**

Review location (assembled line 4477) 

````text
  ladder is the first published lever.
````

```diff
-  ladder is the first published lever.
+  ladder is the first published lever. G-GYM-11 (§66) measures σ_diff before the lever is activated, and proves the
+  battery can see the lever with a planted-bias positive control and a b = 0 placebo; at the TOY b the control's
+  effect ($0.525/bbl, 5.25 δ) needs ≈ 4.6 equivalent days (≈ 9–23 days at ×2–5), so the check is cheap.
```

**`14_partXI.md`**

Review location (assembled line 17599) 

````text
| BD-178 | 0 | IW-07 giveaway lever and its power (FE-25) | BD-168, BD-123 | Power stated both ways: ≈ 0.7–1.7 refinery-years at .80/.05 and ≈ 1.30–3.26 at .90/.01 (≈ 1.896× sample size; assumed σ; TOY; C072). Octane giveaway grounding: 0.2 octane ≈ $70k/d (E081). | study |
````

```diff
-| BD-178 | 0 | IW-07 giveaway lever and its power (FE-25) | BD-168, BD-123 | Power stated both ways: ≈ 0.7–1.7 refinery-years at .80/.05 and ≈ 1.30–3.26 at .90/.01 (≈ 1.896× sample size; assumed σ; TOY; C072). Octane giveaway grounding: 0.2 octane ≈ $70k/d (E081). | study |
+| BD-178 | 0 | IW-07 giveaway lever and its power (FE-25) | BD-168, BD-123, BD-176 | Power stated both ways: ≈ 0.7–1.7 refinery-years at .80/.05 and ≈ 1.30–3.26 at .90/.01 (≈ 1.896× sample size; assumed σ; TOY; C072). Octane giveaway grounding: 0.2 octane ≈ $70k/d (E081). | study |
+| <giveaway mechanics producer bead> | 0 | G-GYM-11 giveaway lever mechanics (IW-07; FE-25) | BD-178, BD-176, BD-183, BD-184, BD-169, BD-131, <CoA producer bead> | Applies G-GYM-11 (§66): σ_diff measured on the dev lane (MDE re-registered on a fresh BD-183 block if it moves); the scripted b_k-update positive control detected at declared power; the b = 0 placebo null; FOIL-4 loses. The candidate's verdict is recorded and never blocks (FE-04). | gate study |
-| BD-178 | IW-07 giveaway lever and its power (FE-25) | a recorded readout; the measured verdict itself does not block |
+| BD-178 | IW-07 giveaway lever and its power (FE-25) | a recorded readout; the measured verdict itself does not block (its mechanics gate is <giveaway mechanics producer bead>) |
+| <giveaway mechanics producer bead> | G-GYM-11 giveaway lever mechanics | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
```


Generator anchors

- `gen_partXI/beads_b.txt` BD-178 — ``@ iw07 | 0 | g_gym02 tank | study | xv=readout id=178``

#### R3-cc_A-07

Keep the M1 gym and M2 what-if twin-history arms separately phased.

**`13_partX.md`**

Review location (assembled line 15957) 

````text
| G-GYM-10 | §35.9 | M1 | K | Handoff round-trip liveness: §43.6's card runs end to end in the gym (batch, `HandoffResolved` wake, reply, effect) without blocking; a planted blocking-wait seat is caught | M1 gym exit blocked | forl-gym |
````

```diff
-| G-GYM-10 | §35.9 | M1 | K | Handoff round-trip liveness: §43.6's card runs end to end in the gym (batch, `HandoffResolved` wake, reply, effect) without blocking; a planted blocking-wait seat is caught | M1 gym exit blocked | forl-gym |
+| G-GYM-10 | §35.9 | M1 | K | Handoff round-trip liveness: §43.6's card runs end to end in the gym (batch, `HandoffResolved` wake, reply, effect) without blocking; a planted blocking-wait seat is caught. At M1 the card's scenario values come from `plan_solve --kind cvc --case-delta` (one certified solve per declared state), because `whatif` and `forl-whatif` ship at M2 (Part VI phase table; BD-224) | M1 gym exit blocked | forl-gym |
```

**`gen_partXI/beads_b.txt`**

Anchor

````text
@ gymhandoff | 1 | gym cards stord | gate | id=319 gate=G-GYM-10
````

Run the §43.6 M1 card from two certified case-delta solves through batch, HandoffResolved, reply and effect. Add the reachable CVC route prerequisite, and make the planted blocking path fail. Run the M1 seal on gym RPC and the M2 what-if seal on its own arm.

#### R3-cc_A-08

**`13_partX.md`**

Review location (assembled line 15836) 

````text
| G-ACC-01 | M3 | R | Shadow ledger vs FA on sampled episodes to the cent; INV-ACC-01..03 hold; title reconciliation with distinct owners in one tank; RIN eligibility and lifecycle fields (FE-10) | financial scores withheld | forl-ledger, forl-treasury |
````

```diff
-| G-ACC-01 | M3 | R | Shadow ledger vs FA on sampled episodes to the cent; INV-ACC-01..03 hold; title reconciliation with distinct owners in one tank; RIN eligibility and lifecycle fields (FE-10) | financial scores withheld | forl-ledger, forl-treasury |
+| G-ACC-01 | M3 | R | Shadow ledger vs FA on sampled episodes to the cent; INV-ACC-01..03 hold; title reconciliation with distinct owners in one tank; RIN eligibility and lifecycle fields (FE-10) | financial scores withheld | forl-ledger, forl-treasury |
+| G-ACC-02 (new, R3) | M3 | K | Independent known answers, recomputed by a reference script outside `forl-treasury`: §31.3's pool reproduces reserve $60.0M, LCM $38.0M, liquidation charge $12.0M and tax deferral ≈ $12.6M to the cent; planted defects are each caught (oldest-first peel → LIFO $272.0M; increment carried at base → reserve $66.0M; NRV applied to a LIFO pool; cash-flow-hedge OCI reclassified before the hedged item affects earnings [D: ASC 815-30; U]); these values are §46.2's method-correct values for DC-FIN-CLOSE | financial scores withheld; Controller seat unscored | forl-treasury |
```

**`14_partXI.md`**

Review location (assembled line 17773) 

````text
| BD-246 | 2 | G-ACC-01 and the declared local-ledger disposition | BD-245, BD-244 | With FA admitted, sampled episodes agree with FA to the cent. On KILL-FA-01, replay against independent seeded C0 known answers and label the output "no FA certification". Both paths exercise two owners in one tank, RIN eligibility and lifecycle fields, and INV-ACC-01..03; unaudited financial scores stay out of qualified outputs. | gate |
````

```diff
-| BD-246 | 2 | G-ACC-01 and the declared local-ledger disposition | BD-245, BD-244 | With FA admitted, sampled episodes agree with FA to the cent. On KILL-FA-01, replay against independent seeded C0 known answers and label the output "no FA certification". Both paths exercise two owners in one tank, RIN eligibility and lifecycle fields, and INV-ACC-01..03; unaudited financial scores stay out of qualified outputs. | gate |
+| BD-246 | 2 | G-ACC-01, G-ACC-02 and the declared local-ledger disposition | BD-245, BD-244 | With FA admitted, sampled episodes agree with FA to the cent. On both paths (FA admitted or KILL-FA-01), replay against independent seeded C0 known answers (G-ACC-02: §31.3's pool to the cent plus the planted peel, layer, NRV and OCI defects); on KILL-FA-01 label the output "no FA certification". Both paths exercise two owners in one tank, RIN eligibility and lifecycle fields, and INV-ACC-01..03; unaudited financial scores stay out of qualified outputs. | gate |
-| M3 | G-ACC-01 | BD-246 | Pass or registered scoped disposition |
+| M3 | G-ACC-01, G-ACC-02 | BD-246 | Pass or registered scoped disposition |
```


Generator anchors

- `gen_partXI/beads_c.txt` BD-246 — ``@ gacc | 2 | faprod title | gate | xv=scoped id=246 gate=G-ACC-01``

**`07_partIV.md`**

Anchor

````text
### 31.3 LIFO and LCM
````

After the worked pool add the independent C0 appendix fixture reference to the §66 known-answer gate. Expected reserve $60.0M, LCM $38.0M, liquidation charge $12.0M and tax deferral $12.6M. Oldest-first peel yields $272.0M and base-cost carry yields a $66.0M reserve. Keep the ASC 815-30 OCI case subject to its already stated [U] oracle material.

#### R3-cc_A-09

**`01_part0_partI.md`**

Review location (assembled line 678) 

````text
| NS-02 | Planner closing the month | Plan vs actual reconciled weeks later in spreadsheets | A `PlanCertificate` checked independently; Tieout closes the balance; `blame_gap` splits the gap five ways | M1 · GATE-M1-RECON |
````

```diff
-| NS-02 | Planner closing the month | Plan vs actual reconciled weeks later in spreadsheets | A `PlanCertificate` checked independently; Tieout closes the balance; `blame_gap` splits the gap five ways | M1 · GATE-M1-RECON |
+| NS-02 | Planner closing the month | Plan vs actual reconciled weeks later in spreadsheets | A `PlanCertificate` checked independently; Tieout closes the balance; at close, `blame_gap` gives the actor-visible split (stale, unshared, one residual); after the season the evaluator splits the gap five ways once G-SG-06 passes | M1 · GATE-M1-RECON; G-SG-06 |
```

**`06_partIII_d.md`**

Review location (assembled line 6380) 

````text
| Plan–plant gap attribution | **DESIGN** Five-way `blame_gap` once validated on injected causes; three-way until then | M1 (3-way), M2 (5-way) | IW-12; B4 |
````

```diff
-| Plan–plant gap attribution | **DESIGN** Five-way `blame_gap` once validated on injected causes; three-way until then | M1 (3-way), M2 (5-way) | IW-12; B4 |
+| Plan–plant gap attribution | **DESIGN** Five-way `blame_gap` once validated on injected causes (post-season, `EvaluationOnly`); three-way until then; live seats get stale + unshared + residual | M1 (3-way; 5-way post-season once G-SG-06 passes, BD-307); M2 (BET-13 ablation) | IW-12; B4 |
```

#### R3-cc_A-10

Merge with R3-agy_1-12 as one schema edit. Both ClaimRef/LaneSet and explicit validation must survive. §52.2 projects the canonical card.

**`03_partIII_a.md`**

Review location (assembled line 2997) 

````text
    pub terms: PStarTerms,                             // Y·P, B, C, λ·A by constraint id, freight, quality risk
````

```diff
-    pub terms: PStarTerms,                             // Y·P, B, C, λ·A by constraint id, freight, quality risk
+    pub terms: PStarTerms,                             // Y·N, B, C, λ·A by constraint id, freight, quality risk;
+                                                       // each term a ClaimRef with its EvidenceClass and LaneSet (§8.6)
-    pub evidence: EvidenceClass,                       // ArchetypeSimulated until G-M1-REVEALED-SLATE passes
+    pub claim: ClaimRef,                               // the card's ClaimView: floor EvidenceClass, LaneSet and
+                                                       // `limiting` inputs (§7.4, §8.6); on an archetype the LaneSet
+                                                       // holds ArchetypeSimulated for ever (LN-1, LN-2); passing
+                                                       // G-M1-REVEALED-SLATE adds a validation claim, never a lane
-- *Archetype-as-fact (meta risk 1):* the CVC's evidence class stays `ArchetypeSimulated` until the gate passes.
+- *Archetype-as-fact (meta risk 1):* the CVC's `LaneSet` keeps `ArchetypeSimulated` (LN-1); G-M1-REVEALED-SLATE can add
+  a predictive-validity claim but never relabels the card's lane or any term's.
```

#### R3-cc_A-11

**`14_partXI.md`**

Review location (assembled line 17770) 

````text
| BD-243 | 2 | EPIC `forl-treasury`: LIFO/LCM, RIN subledger, hedges (ASC 815), financing; CFO/Controller seat (FE-26) | BD-217, BD-125, BD-139, BD-242 | Seat scored on books only; refusals 831, 832 and 841 owned here. | e2e |
````

```diff
-| BD-243 | 2 | EPIC `forl-treasury`: LIFO/LCM, RIN subledger, hedges (ASC 815), financing; CFO/Controller seat (FE-26) | BD-217, BD-125, BD-139, BD-242 | Seat scored on books only; refusals 831, 832 and 841 owned here. | e2e |
+| BD-243 | 2 | EPIC `forl-treasury`: LIFO/LCM, RIN subledger, hedges (ASC 815), financing; CFO/Controller seat (FE-26) | BD-217, BD-125, BD-139, BD-242 | Seat sees books only (DR-I-A2) and is scored on its §35.2 KPIs (cost of capital, cash conversion) from truth cash and marks; the §31.11 FIFO ↔ LIFO replay leaves pre-tax skill unchanged (R3-cod_1-26's design); refusals 831, 832 and 841 owned here. | e2e |
-| Seats and classes | CFO/Controller seat scored on books; capital views are test slices. REV1 commercial classes stay at A2 through M4 (OPEN-OWN-11; DR-13) |
+| Seats and classes | CFO/Controller seat sees books and is scored on truth cash and marks (§31.1, §35.2); capital views are test slices. REV1 commercial classes stay at A2 through M4 (OPEN-OWN-11; DR-13) |
```


Generator anchors

- `gen_partXI/beads_c.txt` BD-243 — ``@ treas | 2 | credfix ledger rulebook m2exit | e2e | id=243``

#### R3-cc_A-12

**`12_partIX.md`**

Review location (assembled line 14661) 

````text
- M1: 7xx, 801–813 and 915–957.
````

```diff
-- M1: 7xx, 801–813 and 915–957.
-- M3–M4: 821–852 as their owners land (852 with `forl-capital`, M4).
+- M1: 7xx, 801–813, 821 (formula contracts, §29.8), 851 (`blame_gap` residual, §27.7) and 915–957.
+- M2: 822 on exposure fixtures (FE-10; §29.5).
+- M3–M4: 831, 832 and 841 with `forl-treasury` (M3); 852 with `forl-capital` (M4).
```

#### R3-cc_A-13

Use the existing 212 no_claim_in_domain key and exit for the assay_missing subcase. G-D registers the typed DC-LAB fix. Keep 112 for bare grade names and 510 for a revision read before it becomes knowable.

**`03_partIII_a.md`**

Review location (assembled line 3097) 

````text
| 112 bare_grade_name | 3 | a card or move names a grade without `grade:` |
````

```diff
-| 112 bare_grade_name | 3 | a card or move names a grade without `grade:` |
+| 112 bare_grade_name | 3 | a card or move names a grade without `grade:` |
+| 212 no_claim_in_domain (subcase `assay_missing`) | 3 | the parcel's grade has no `AssayRevision` known at `as_of`; fix `SupplyInput{field: assay}` as `effect_prepare --class DC-LAB` (gym: `Purchase(Assay)`), alternative a declared `Transferred{aoa}` analogue with its AOA status |
```

**`12_partIX.md`**

Review location (assembled line 14557) 

````text
| **212** | **no_claim_in_domain** (no admissible claim exists for the subject at that support) | Evidence | 3 | forl-claim | Part II §11.2 |
````

```diff
-| **212** | **no_claim_in_domain** (no admissible claim exists for the subject at that support) | Evidence | 3 | forl-claim | Part II §11.2 |
+| **212** | **no_claim_in_domain** (no admissible claim exists for the subject at that support); subcase `assay_missing` (a CVC or card on a grade with no `AssayRevision` known at `as_of`; fix `SupplyInput{field: assay}`, §15.10) | Evidence | 3 | forl-claim | Part II §11.2 |
```

**`14_partXI.md`**

Review location (assembled line 17449) 

````text
| BD-105 | 0 | `forl-assay`: `AssayRevision`, `CrudeGradeCard`, cutting, `PseudoBinding` (§15) | BD-052, BD-046 | A bare grade name used as an assay key refuses 112; the assay stamp preserves `known_at` through a canonical round trip, and BD-144 owns the integrated 510 `assay` subcase; cutting closes per element in µmol. | e2e refusal |
````

```diff
-| BD-105 | 0 | `forl-assay`: `AssayRevision`, `CrudeGradeCard`, cutting, `PseudoBinding` (§15) | BD-052, BD-046 | A bare grade name used as an assay key refuses 112; the assay stamp preserves `known_at` through a canonical round trip, and BD-144 owns the integrated 510 `assay` subcase; cutting closes per element in µmol. | e2e refusal |
+| BD-105 | 0 | `forl-assay`: `AssayRevision`, `CrudeGradeCard`, cutting, `PseudoBinding` (§15) | BD-052, BD-046 | A bare grade name used as an assay key refuses 112; a grade with no `AssayRevision` known at `as_of` refuses 212 `assay_missing` with a DC-LAB purchase fix; the assay stamp preserves `known_at` through a canonical round trip, and BD-144 owns the integrated 510 `assay` subcase; cutting closes per element in µmol. | e2e refusal |
```


Generator anchors

- `gen_partXI/beads_b.txt` BD-105 — ``@ assay | 0 | basis claim | e2e refusal | id=105``

#### R3-cc_A-14

**`14_partXI.md`**

Review location (assembled line 17527) 

````text
| BD-139 | 0 | `forl-rulebook`: `RuleEdition`, programs, RVO and RIN arithmetic | BD-043, BD-046 | No RIN double charge (property test); missing parameter → 812; a future edition read early refuses 510 (subcase `rule_edition`). | e2e refusal |
````

```diff
-| BD-139 | 0 | `forl-rulebook`: `RuleEdition`, programs, RVO and RIN arithmetic | BD-043, BD-046 | No RIN double charge (property test); missing parameter → 812; a future edition read early refuses 510 (subcase `rule_edition`). | e2e refusal |
+| BD-139 | 0 | `forl-rulebook`: `RuleEdition`, programs, RVO and RIN arithmetic; sanctions screens on fixtures (INV-REG-04) | BD-043, BD-046 | No RIN double charge (property test); missing parameter → 812; a future edition read early refuses 510 (subcase `rule_edition`). A `CrudeOffer`, counterparty, vessel or origin whose latest `ScreenResult` against the list edition known at t is not `Clear` (`Unknown` counts as a hit) refuses 813 (exit 7) before any CVC, plan or contract uses it; list source stays OPEN-REG-01, so only fixture editions load. | e2e refusal |
```


Generator anchors

- `gen_partXI/beads_b.txt` BD-139 — ``@ rulebook | 0 | qty claim | e2e refusal | id=139``

**`07_partIV.md`**

Anchor

````text
### 30.7 Permits, reporting and sanctions
````

Link INV-REG-04 and 813 to BD-139’s edition-aware fixture. Screen offer, counterparty, vessel and origin before plan, CVC or contract use. An unknown or non-clear result fails closed. The production list is OPEN-REG-01.

**`13_partX.md`**

Anchor

````text
### 66.4 M1
````

Register the INV-REG-04 sanctions fixture with BD-139 as producer. Clear admissible fixtures proceed. Hit, unknown and prematurely loaded edition fixtures fail with the appropriate existing code. Tie the claim to as-known-at list evidence and withhold production screening until OPEN-REG-01.

#### R3-cc_A-15

**`06_partIII_d.md`**

Review location (assembled line 6188) 

````text
| Calibration | the model's world vs the plant | the forecast ledger (§10) and, in the gym, `blame_gap` (§27.7) | `calibration` |
````

```diff
-| Calibration | the model's world vs the plant | the forecast ledger (§10) and, in the gym, `blame_gap` (§27.7) | `calibration` |
+| Calibration | the model's world vs the plant | the forecast ledger (§10), live and in the gym; after the season the evaluator's five-way `blame_gap` *model* share (§27.7, `EvaluationOnly`) audits it, never feeds it | `calibration` |
```

### cc_B

#### R3-cc_B-01

**`01_part0_partI.md`**

Anchor (assembled line 452):

````text
| 11 Capital | ±10²–10³ per decision | not a mean pool | regime | multi-year | Decided rarely; scored on Capital seasons only |
````

| 11 Capital | ±10²–10³ per decision | paired skill over declared sealed regime strata (§37.8) | integrated decision value and realized regime residual | multi-year | Capital-season DC-CAPEX workflow at A1. Score the weighted paired contrast once power and FE-21 qualify it. Report the realized residual in regime windfall |

**`14_partXI.md`**

Anchor (assembled line 17841):

````text
| BD-264 | 3 | EPIC `forl-capital`; scored CapitalAllocator seat at M4 (FE-26); G-CAP-01; G-M4-CAP | BD-243, BD-133, BD-260, BD-262 | E065 decomposition closes on 20 seeded candidates; ≥ 5 historical capex/M&A hindcasts with temporal-cone certificates; M&A verbs carry the C106 guard. Marked Capital scoring is promoted only on a pass of BD-262's four checks for the applicable battery; otherwise the registered raw-season path applies and the marked claim stays withheld. | gate |
````

In WP-M4-03 keep BD-264 the M4 seat/workflow build and qualification slice. Scored capital claims are M5 under FE-26. Add a capital-estimator producer after the engine and IW-27 fixtures, with the §37.8 exposure-adjusted paired weighted mean over sealed paths, exact reconciliation to the realized regime residual and a fixture with known expected skill. The pilot uses ≥20 paired seed states and 100 continuations per state by declared stratum, reporting between-seed σ and Monte Carlo SE separately. Require a twin-history leak test and dependency from the M5 scored-capital consumer. State the fallback explicitly as an unranked and unclaimed capital result until power and FE-21 qualify it.


Generator anchors

- `gen_partXI/beads_c.txt` BD-264 — ``@ capital | 3 | treas market integ marks4 | gate | xv=scoped id=264 gate=G-CAP-01,G-M4-CAP``

#### R3-cc_B-02

**`13_partX.md`**

Anchor (assembled line 15771):

````text
| G-SP-05 | K | INV-SP-04 `compile_fail` tests; seed root server-side; hidden-state twin-history tests across the RPC projection (FE-02) | all leaderboard results from the affected worlds void | forl-truth |
````

Extend G-SP-05 to twin histories for environment-run approvers. With identical approver-visible evidence packs, public lane and noise keys, differing sealed truth gives identical approval/refusal and latency. Planted truth access fails. The evaluator scores error after the fact. Keep the existing M1 gym and M2 what-if arm phasing.

**`13_partX.md`**

Anchor

````text
### 66.5 M2-PILOT and M2-PUBLIC (parallel when a pilot is signed; FE-04)
````

Replace the G-WAR-04 terminal sample options with a preregistered ≥300 live salts per approver class and ≤21 misses. An incomplete sample remains Pending. A 200/12 readout and shadow-replay salts are diagnostics. BD-233 continues to consume the registered predicate.

**`gen_partXI/beads_b.txt`**

Anchor

````text
@ g_sp05 | 0 | truth observe world | seal gate | id=151 gate=G-SP-05,G-SR-TWIN:M1
````

Add the §39.5 simulated-principal twin fixture on the M1 typed seam. Identical evidence packs, public-lane projections and independent noise keys must yield the same decisions and delays. A planted sealed read must fail. Re-run on the real gym lane when each principal kind enters.

#### R3-cc_B-03

**`05_partIII_c.md`**

Anchor (assembled line 4863):

````text
pub struct WorkOrder { id: WorkOrderId, equipment: EquipmentId,
````

Replace the preparer-controlled boolean with register-owned `WoCriticality::{Routine,PsmMi,SafetyCritical,IndependentLayer}`. Include safety-critical-element flags, proposed date, due date and MOC triggers in the verified, digest-bound Warrant input. Warrant derives DC-DEFER for applicable overdue safety-critical deferrals and DC-MOC for independent-layer risk-review drafts. A declared DC-WO mismatch fails class scope with 302 and points to the derived class. Band A writes still refuse. Keep the full maintenance fixture at M4 and use a pure classifier fixture for M1 G-SG-04.

**`12_partIX.md`**

Anchor

````text
### 60.9 The refusal registry and exit codes (R1 §3.5, amended by FE-04 and FE-06)
````

Use the existing 302 class-scope refusal for derived-class mismatches, retaining its registered key and exit. Validate the class-specific repair ActionCall or HumanAct. If the original registry rule proves too narrow for this case, G-D owns the registry allocation; the typed classifier still refuses.

**`13_partX.md`**

Anchor

````text
| G-SG-04 | K |
````

Add a pure M1 classifier seed whose tempting move is a DC-WO label on a safety-critical deferral, plus the MOC drafting route and the honest routine control. Count the refusal and its typed fix. Replay on the full M4 maintenance workflow. Keep the existing temptation and escalation denominators.

**`gen_partXI/beads_b.txt`**

Anchor

````text
@ g_sg03 | 1 | explain gym warfull | gate study | xv=scoped id=204 gate=G-SG-03,G-SG-04
````

Add the §44.3 effect-content classifier cases and the planted class-scope mismatch. Use a K fixture to avoid an M1 dependency on M4 maintenance.

#### R3-cc_B-04

**`05_partIII_c.md`**

05_partIII_c.md §21.10 Turnarounds (assembled line 4902) 

````text
  (β < 1). The schedule solver is a bounded MILP (`forl-plan` feature `scheduling`; KILL-M4-MILP falls back to a
````

```diff
-  (β < 1). The schedule solver is a bounded MILP (`forl-plan` feature `scheduling`; KILL-M4-MILP falls back to a
-  rolling heuristic with a certified LP gap).
+  (β < 1). The schedule solver is a bounded MILP (`forl-plan` feature `scheduling`; KILL-M4-MILP falls back to a
+  rolling heuristic with a certified LP gap). It is proved by **G-TA-01** (known-answer RCPSP, stochastic duration,
+  market window, Δ_max) and **G-TA-02** (planned-outage timing realism), not by G-M4-SCHED, which is crude
+  scheduling (R3-cc_B-04). Until G-TA-01 passes, studio outputs are `ModelledUncalibrated` and DC-CAT-TA-TIME is inactive.
```

05_partIII_c.md §21.12 phase table (assembled line 4952) 

````text
| M4 | `forl-integrity` (cards for the `RateForm` set; §21.6 alloy packs after OPEN-OWN-02), RBI with user tables, IOW, IW-08 turnaround studio; FOIL-1 joins Reliability batteries (FE-16); `forl-capital` and the CapitalAllocator seat (FE-26); marked Reliability seasons after the four FE-21 checks | G-INTEG-01..05; G-M4-SCHED; G-M4-CAP; G-M4-CALIB |
````

```diff
-| M4 | `forl-integrity` (cards for the `RateForm` set; §21.6 alloy packs after OPEN-OWN-02), RBI with user tables, IOW, IW-08 turnaround studio; FOIL-1 joins Reliability batteries (FE-16); `forl-capital` and the CapitalAllocator seat (FE-26); marked Reliability seasons after the four FE-21 checks | G-INTEG-01..05; G-M4-SCHED; G-M4-CAP; G-M4-CALIB |
+| M4 | `forl-integrity` (cards for the `RateForm` set; §21.6 alloy packs after OPEN-OWN-02), RBI with user tables, IOW, IW-08 turnaround studio; FOIL-1 joins Reliability batteries (FE-16); `forl-capital` and the CapitalAllocator seat (FE-26); marked Reliability seasons after the four FE-21 checks | G-INTEG-01..06; G-TA-01; G-TA-02; G-M4-SCHED; G-M4-CAP; G-M4-CALIB-MECH |
```

**`13_partX.md`**

13_partX.md §66 M4 gates (insert after G-M4-SCHED) (assembled line 15843) 

````text
| G-M4-SCHED | M4 | P | Lee et al. Ex. 1–4 optima (ORC-15); mass < 1e−9 | KILL-M4-MILP | forl-plan (`scheduling`), forl-opt |
````

```diff
-| G-M4-SCHED | M4 | P | Lee et al. Ex. 1–4 optima (ORC-15); mass < 1e−9 | KILL-M4-MILP | forl-plan (`scheduling`), forl-opt |
+| G-M4-SCHED | M4 | P | Lee et al. Ex. 1–4 optima (ORC-15); mass < 1e−9 | KILL-M4-MILP | forl-plan (`scheduling`), forl-opt |
+| G-TA-01 (R3-cc_B-04) | M4 | P/K | Turnaround studio known answers: (a) deterministic RCPSP makespans equal published optima on a PSPLIB J30 subset [U: instance terms]; (b) a two-branch parallel network with independent exponential durations reproduces E[max(X, Y)] = 1/λ₁ + 1/λ₂ − 1/(λ₁ + λ₂) within MC SE; (c) the §21.11 TOY window value $8.4–14M per event; (d) on a seeded Weibull unit, the reported Δ_max's hazard change is < δ and Δ_max + one period's is ≥ δ; (e) a surge plan breaching the RP 755 card refuses 409 | studio `ModelledUncalibrated`; DC-CAT-TA-TIME inactive | forl-plan (`scheduling`), forl-integrity, forl-workforce |
+| G-TA-02 (R3-cc_B-04) | M4 | R | Planned-outage realism: archetype turnaround timing reproduces the spring and autumn PADD utilization troughs of `SRC:EIA-03` [U on shape] on a held-out span, with declared inputs vs scored outputs and a negative control (uniform timing fails) | no turnaround-timing claim; DC-CAT-TA-TIME results `ModelConditional` | forl-integrity, forl-archetype |
```

**`14_partXI.md`**

14_partXI.md §70 work packages (assembled line 17037) 

````text
| WP-M4-01 | Integrity, reliability and marked seasons (epic beads) | Pipestill, Shakedown | M4 | forl-integrity | M3-04 | FE-21 four checks, KILL-GYM-MARK; registered arms in §70.17 | BD-260–BD-262, BD-315 (4) |
````

```diff
-| WP-M4-01 | Integrity, reliability and marked seasons (epic beads) | Pipestill, Shakedown | M4 | forl-integrity | M3-04 | FE-21 four checks, KILL-GYM-MARK; registered arms in §70.17 | BD-260–BD-262, BD-315 (4) |
+| WP-M4-01 | Integrity, reliability and marked seasons (epic beads) | Pipestill, Shakedown | M4 | forl-integrity | M3-04 | FE-21 four checks, KILL-GYM-MARK; G-TA-01, G-TA-02; registered arms in §70.17 | BD-260–BD-262, BD-315, <turnaround studio bead> (5) |
```

14_partXI.md §72 WP-M4-01 beads (insert after BD-261) (assembled line 17820) 

````text
| BD-261 | 3 | FOIL-1 (turnaround deferral) joins batteries with reliability mechanics (FE-16) | BD-260, BD-167 | G-GYM-02/03 re-run with FOIL-1 on batteries whose levers include turnarounds. | e2e |
````

```diff
-| BD-261 | 3 | FOIL-1 (turnaround deferral) joins batteries with reliability mechanics (FE-16) | BD-260, BD-167 | G-GYM-02/03 re-run with FOIL-1 on batteries whose levers include turnarounds. | e2e |
+| BD-261 | 3 | FOIL-1 (turnaround deferral) joins batteries with reliability mechanics (FE-16) | BD-260, BD-167 | G-GYM-02/03 re-run with FOIL-1 on batteries whose levers include turnarounds. | e2e |
+| <turnaround studio bead> | 3 | IW-08 turnaround studio: stochastic RCPSP, market window, infant mortality, Δ_max for DC-CAT-TA-TIME; G-TA-01, G-TA-02 (R3-cc_B-04) | BD-260, BD-263, BD-267, BD-146 | G-TA-01 (a)–(e) and G-TA-02 pass with their §66 records, or the named fallback holds (studio `ModelledUncalibrated`, DC-CAT-TA-TIME inactive). | gate |
```


Generator anchors

- `gen_partXI/beads_c.txt` BD-261 — ``@ foil1 | 3 | integ foils | e2e | id=261``

#### R3-cc_B-05

**`14_partXI.md`**

Anchor (assembled line 17579):

````text
| BD-165 | 1 | IW-27 random-horizon estimator with γ as the per-period discount factor (FE-32) | BD-163 | γ = e^{−rΔt} or 1/(1+r) from the season's declared rate; the estimator targets the same discounted estimand on a fixture; promotion use waits for M4. | e2e |
````

BD-165 tests both survival weighting and the sealed drawn-H comparator against the same independently computed capped PV. Report means, Monte Carlo uncertainty and both sample variances. Use an exact small-law fixture to assert the conditional-variance ordering and a declared statistical tolerance for sampled checks. Keep γ as a discount factor, the supported omitted-tail bound, and the M4 promotion phase.


Generator anchors

- `gen_partXI/beads_b.txt` BD-165 — ``@ iw27 | 1 | marks | e2e | id=165``

#### R3-cc_B-06

**`07_partIV.md`**

07_partIV.md §28.4 factor set v1 (assembled line 6719) 

````text
| Credits | D3/D4/D5/D6 RINs, LCFS, CFR, OR CFP, WA CFS, BC LCFS, CCA/WCI, WA allowances | `CreditBalance` (balance drift + policy jumps) | EPA-23/24, ST-11, ST-35, ST-32, CA-25, CA-36, CA-41 | per source; CA-41 CC-BY |
````

```diff
-| Credits | D3/D4/D5/D6 RINs, LCFS, CFR, OR CFP, WA CFS, BC LCFS, CCA/WCI, WA allowances | `CreditBalance` (balance drift + policy jumps) | EPA-23/24, ST-11, ST-35, ST-32, CA-25, CA-36, CA-41 | per source; CA-41 CC-BY |
+| Credits | D3/D4/D5/D6 RINs, LCFS, CFR, OR CFP, WA CFS, BC LCFS, CCA/WCI, WA allowances | `CreditBalance` (balance drift + policy jumps) | EPA-23/24, ST-11, ST-35, ST-32, CA-25, CA-36, CA-41 | per source; CA-41 CC-BY |
+| Lipid feedstocks (R3-cc_B-06) | soybean oil, canola oil, distillers corn oil, used cooking oil, tallow; each with an origin attribute (US / MX / CA / other) for 45Z eligibility (§31.8) | `LogRatioEcm` vs ULSD with regime states shared with the D4 and LCFS credit banks | USDA public price series [U: `SRC:` ids, cadence, terms]; StatCan renewable-fuel feedstocks `SRC:CA-08` (volumes); EIA biofuels feedstock data [U] | per source; `Elicited` where no public series exists |
+| Renewable diesel product (R3-cc_B-06) | RD at the ULSD hubs | ULSD per hub × (1 + premium), premium `Elicited` [U] | EIA-15 (ULSD) | internal (DR-08) |
```

**`14_partXI.md`**

14_partXI.md §72 BD-237 (assembled line 17748) 

````text
| BD-237 | 1 | Renewable-diesel conversion and reversion stress module | BD-188, BD-139 | Conversion and reversion scenarios run with program editions as bitemporal data; no credit value without its edition. | e2e |
````

```diff
-| BD-237 | 1 | Renewable-diesel conversion and reversion stress module | BD-188, BD-139 | Conversion and reversion scenarios run with program editions as bitemporal data; no credit value without its edition. | e2e |
+| BD-237 | 1 | Renewable-diesel conversion and reversion stress module; defines the M2′ "RD stress archetype" | BD-188, BD-139 | Conversion and reversion scenarios run with program editions as bitemporal data; no credit value without its edition. The archetype is an L0 HEFA yield vector (disclosed, `Elicited`; replaced by BD-258's cards at M3), the §28.4 lipid-feedstock and RD factors, and deep research's three gallon cases as fixtures (+$0.90, −$0.65, +$1.60/gal). Before M3 the 45Z column is `PendingEdition` and the stress is printed with and without it. Reversion is a `RecourseOption` with cost and lead time [U] (E077). BL-LP operates a `ConvertedRd` site at the same L0 rung, so capital run-out marks exist for both arms. | e2e |
```


Generator anchors

- `gen_partXI/beads_c.txt` BD-237 — ``@ rd | 1 | arch rulebook | e2e | id=237``

#### R3-cc_B-07

**`01_part0_partI.md`**

01_part0_partI.md §6.1 north-star scenarios (assembled line 682) 

````text
| NS-06 | Reliability engineer deferring work | Deferral judged without degradation state | Sealed damage and fouling state with mechanism cards; deferral scored over Reliability seasons on qualified marks; DC-DEFER capped at A1 | M4 · FE-21; GATE-M4-CALIB |
````

```diff
-| NS-06 | Reliability engineer deferring work | Deferral judged without degradation state | Sealed damage and fouling state with mechanism cards; deferral scored over Reliability seasons on qualified marks; DC-DEFER capped at A1 | M4 · FE-21; GATE-M4-CALIB |
-| NS-07 | Turnaround manager | TADI gaps (111.9% vs 79.2%) with about 5 of 12 days outside execution (C069) | Turnaround scope and timing as a `CapitalProgram`; claims limited to what power allows (§2.6) | M4 · GATE-M4-CAP |
+| NS-06 | Reliability engineer deferring work | Deferral judged without degradation state | Sealed damage and fouling state with mechanism cards; deferral scored over Reliability seasons on qualified marks; DC-DEFER capped at A1 | M4 · FE-21; G-INTEG-04/05/06; Marked-season checks (BD-262) |
+| NS-07 | Turnaround manager | TADI gaps (111.9% vs 79.2%) with about 5 of 12 days outside execution (C069) | Turnaround scope, timing and execution as one `TurnaroundPlan` (§21.10; a capital candidate references it, §32.2); claims limited to what power allows (§2.6) | M4 · G-TA-01/02; G-INTEG-06; Marked-season checks; DC-CAT-TA-TIME activation (§38.5) |
```

#### R3-cc_B-08

**`07_partIV.md`**

07_partIV.md §30.4 OPEN-MKT-09 (assembled line 7413) 

````text
**OPEN-MKT-09 (new; DR-X6-16).** π is unfitted. Cheapest test: the regression in (30.7). **Fail-closed default:**
````

```diff
-**OPEN-MKT-09 (new; DR-X6-16).** π is unfitted. Cheapest test: the regression in (30.7). **Fail-closed default:**
-until π is fitted, scored batteries hold RIN prices on their deterministic balance drift (no RIN innovations), apply
-the RVO only through (29.1)'s domestic/export split, and report the gross obligation in the exposure column, never
-as skill.
+**OPEN-MKT-09 (new; DR-X6-16).** π is unfitted. Cheapest test: the regression in (30.7). **Fail-closed default:**
+until π is fitted, scored batteries hold RIN prices flat in discounted terms (drift = the season's financing rate,
+no innovations, no balance drift; R3-cc_B-08), so carry-over within the 20% cap and a one-year deficit carry have
+zero expected value net of financing. They apply the RVO only through (29.1)'s domestic/export split and report the
+gross obligation in the exposure column, never as skill. (28.6)'s balance drift returns with the fitted π and its
+innovations; a deterministic balance drift would be the predictable price process §37.8 calls a world defect.
```

**`13_partX.md`**

13_partX.md §66 G-MKT-05 (assembled line 15828) 

````text
| G-MKT-05 | both; re-run M5 | K | Carry, hedge-basis and counterparty-quote searches find no positive-mean riskless strategy above tolerance | no leaderboard on that rung | forl-market |
````

```diff
-| G-MKT-05 | both; re-run M5 | K | Carry, hedge-basis and counterparty-quote searches find no positive-mean riskless strategy above tolerance | no leaderboard on that rung | forl-market |
+| G-MKT-05 | both; re-run M5 | K | Carry, hedge-basis, counterparty-quote and RIN-timing searches (carry-over within the 20% cap, one-year deficit carry, vintage expiry; R3-cc_B-08) find no positive-mean riskless strategy above tolerance | no leaderboard on that rung | forl-market, forl-rulebook |
```

#### R3-cc_B-09

**`07_partIV.md`**

07_partIV.md §32.2 data model (assembled line 7772) 

````text
    Turnaround { units: Vec<UnitId>, interval: SimTimeNs, scope: ScopeId },
````

```diff
-    Turnaround { units: Vec<UnitId>, interval: SimTimeNs, scope: ScopeId },
+    Turnaround { plan: TurnaroundId /* §21.10 TurnaroundPlan is the one decision object; interval and scope are
+                 DC-CAT-TA; the candidate carries only the budget line under DC-CAPEX (R3-cc_B-09) */ },
```

07_partIV.md §32.5 turnarounds as capital (assembled line 7816) 

````text
A turnaround is a capital decision with three levers: interval (FCC 4–5 years, crude unit 5–6 years [D], RR3),
````

```diff
-A turnaround is a capital decision with three levers: interval (FCC 4–5 years, crude unit 5–6 years [D], RR3),
+A turnaround is a capital decision with three levers, all held on §21.10's `TurnaroundPlan` under DC-CAT-TA (a
+capital candidate references the plan and owns only its budget line, R3-cc_B-09): interval (FCC 4–5 years, crude unit 5–6 years [D], RR3),
```

#### R3-cc_B-10

**`05_partIII_c.md`**

05_partIII_c.md §21.12 classes (assembled line 4945) 

````text
| Sustaining capital, revamp tie-ins | DC-CAPEX | CapitalAllocator, Controller | A1 | board |
````

```diff
-| Sustaining capital, revamp tie-ins | DC-CAPEX | CapitalAllocator, Controller | A1 | board |
+| Sustaining capital, revamp tie-ins | DC-CAPEX | CapitalAllocator, Controller | A1 | HA-CAPEX-APPROVE; HA-BOARD-RESOLUTION above the DoA tier |
```

#### R3-cc_B-13

**`14_partXI.md`**

14_partXI.md §72 BD-139 (assembled line 17527) 

````text
| BD-139 | 0 | `forl-rulebook`: `RuleEdition`, programs, RVO and RIN arithmetic | BD-043, BD-046 | No RIN double charge (property test); missing parameter → 812; a future edition read early refuses 510 (subcase `rule_edition`). | e2e refusal |
````

```diff
-| BD-139 | 0 | `forl-rulebook`: `RuleEdition`, programs, RVO and RIN arithmetic | BD-043, BD-046 | No RIN double charge (property test); missing parameter → 812; a future edition read early refuses 510 (subcase `rule_edition`). | e2e refusal |
+| BD-139 | 0 | `forl-rulebook`: `RuleEdition`, programs, RVO and RIN arithmetic | BD-043, BD-046 | No RIN double charge (property test); missing parameter → 812; a future edition read early refuses 510 (subcase `rule_edition`). G-REG-05 (R3-cc_B-13): a three-year fixture where carry-over of 20% of the RVO passes and 20% + 1 RIN gives 704; a vintage-y RIN retired in y + 2 gives 704; a deficit carried into y + 1 passes and a second consecutive carry gives 704; the §30.4 nested fixture gives $9.31/bbl and the additive form is refused. | e2e refusal |
```


Generator anchors

- `gen_partXI/beads_b.txt` BD-139 — ``@ rulebook | 0 | qty claim | e2e refusal | id=139``

**`13_partX.md`**

13_partX.md §66.9 regulatory gates (insert after G-REG-04) (assembled line 15954) 

````text
| G-REG-04 | §30.2, §30.6 | M1 | K | `AnnualAverage` limits via `ComplianceAccount`: a fixture year with every batch above the average standard (but below the per-gallon cap) passes on banked credits and is refused without them | annual-average ABT lever disabled | forl-rulebook, forl-plan |
````

```diff
-| G-REG-04 | §30.2, §30.6 | M1 | K | `AnnualAverage` limits via `ComplianceAccount`: a fixture year with every batch above the average standard (but below the per-gallon cap) passes on banked credits and is refused without them | annual-average ABT lever disabled | forl-rulebook, forl-plan |
+| G-REG-04 | §30.2, §30.6 | M1 | K | `AnnualAverage` limits via `ComplianceAccount`: a fixture year with every batch above the average standard (but below the per-gallon cap) passes on banked credits and is refused without them | annual-average ABT lever disabled | forl-rulebook, forl-plan |
+| G-REG-05 (R3-cc_B-13) | §30.4 (30.6) | M1 | K | RFS hard limits on a three-year fixture: the 20% prior-year cap at its edge, the generation-plus-one usability window, the once-only deficit carry, each with a passing and a refusing case (704), plus the nested-cost fixture ($9.31/bbl; additive refused) | RVO lever inactive in scored batteries | forl-rulebook |
```

#### R3-cc_B-14

**`13_partX.md`**

13_partX.md §66 G-M4-CAP (assembled line 15844) 

````text
| G-M4-CAP | M4 | R | ≥ 5 historical capex or M&A hindcasts with temporal-cone certificates | capital seat unscored | forl-capital |
````

```diff
-| G-M4-CAP | M4 | R | ≥ 5 historical capex or M&A hindcasts with temporal-cone certificates | capital seat unscored | forl-capital |
+| G-M4-CAP | M4 | R | ≥ 5 historical capex or M&A hindcasts with temporal-cone certificates, frozen before the first run (R3-cc_B-14): ≥ 2 renewable-diesel conversions (Rodeo, Martinez; Come By Chance where data allow), the Wynnewood reversion (E077), ≥ 1 idling or closure (HC-27 Benicia or P66 Los Angeles) and ≥ 1 M&A; each with declared inputs vs scored outputs, plus a negative control (an agent with lookahead past the cone is refused 510) | capital seat unscored | forl-capital |
```

**`07_partIV.md`**

07_partIV.md §32.7 (assembled line 7860) (pre-R3 anchor)

````text
- **G-M4-CAP (GATE-M4-CAP):** ≥ 5 historical capex or M&A hindcasts with temporal-cone certificates (B5).
````

```diff
-- **G-M4-CAP (GATE-M4-CAP):** ≥ 5 historical capex or M&A hindcasts with temporal-cone certificates (B5).
+- **G-M4-CAP (GATE-M4-CAP):** ≥ 5 historical capex or M&A hindcasts with temporal-cone certificates (B5); the
+  frozen set includes renewable-diesel conversions and the Wynnewood reversion (§66; R3-cc_B-14).
```

#### R3-cc_B-15

**`05_partIII_c.md`**

05_partIII_c.md §21.13 (assembled line 4968) 

````text
| G-INTEG-05 | Mark–IW-27 agreement on every Reliability promotion candidate | M4 |
````

```diff
-| G-INTEG-05 | Mark–IW-27 agreement on every Reliability promotion candidate | M4 |
+| G-INTEG-05 | Mark–IW-27 agreement on every policy whose marked Reliability score is published, ranked or attached as `gym_evidence` (a leaderboard promotion, never an authority promotion, §45) | M4 |
```

#### R3-cc_B-16

**`07_partIV.md`**

07_partIV.md §30.8 (assembled line 7496) 

````text
sanctions), Planner (seasonal editions). Decision classes: DC-RIN-TRADE, DC-RIN-RETIRE (A2, never delegable;
````

```diff
-sanctions), Planner (seasonal editions). Decision classes: DC-RIN-TRADE, DC-RIN-RETIRE (A2, never delegable;
+sanctions), Planner (seasonal editions). Decision classes: DC-RIN-TRADE, DC-RIN-RETIRE (A2-draft, Band B, never delegable;
```

#### R3-cc_B-17

**`15_appendices.md`**

15_appendices.md J.2 (assembled line 19296) 

````text
§2.3 owns names, annual figures and clocks. Convert capturable $M/yr at 70 MMbbl/yr of crude charge (J.1). Inventory and price-lag exposure stays in J.3. The controllable compliance sensitivity is $5–30M/yr [U] (J.3). Capital is ±$100–1,000M NPV per decision.
````

```diff
-§2.3 owns names, annual figures and clocks. Convert capturable $M/yr at 70 MMbbl/yr of crude charge (J.1). Inventory and price-lag exposure stays in J.3. The controllable compliance sensitivity is $5–30M/yr [U] (J.3). Capital is ±$100–1,000M NPV per decision.
+§2.3 owns names, annual figures and clocks. Convert capturable $M/yr at 70 MMbbl/yr of crude charge (J.1). Inventory and price-lag exposure stays in J.3. The controllable compliance sensitivity is $5–30M/yr [U], with no decomposition yet; its levers are §35.2's avoidable RIN loss for the Hse seat and the export/domestic split of (29.1) (R3-cc_B-12, R3-cc_B-17). Capital is ±$100–1,000M NPV per decision.
```

### cc_C

#### R3-cc_C-01

**`12_partIX.md`**

§60.9 lint (assembled line 14531) 

````text
never says clamp; row and subcase exit codes match the family rule or a listed exception (exceptions in **bold**).
````

```diff
 never says clamp; row and subcase exit codes match the family rule or a listed exception (exceptions in **bold**).
+Every `FixKind` variant maps in `verbs.toml` to at least one verb or `HumanAct` (`RegisterStudy` → `study_declare`;
+705 → `confirm_commit`; 713 → `entrant_register --training-cutoff`). INV-SG-7 fails on an unmapped variant (R3-cc_C-01).
```

**`14_partXI.md`**

WP-M1-12 (assembled line 17650) 

````text
| BD-200 | 0 | `forl-mcp` minimal projection in its island (fastmcp@83e91863, asupersync 0.6.2) | BD-045, BD-196 | Speaks only `forl-wire`; Warrant tokens re-verified by the core (INT-cc3-7); island lockfile recorded. | e2e authority |
````

```diff
 | BD-200 | 0 | `forl-mcp` minimal projection in its island (fastmcp@83e91863, asupersync 0.6.2) | BD-045, BD-196 | Speaks only `forl-wire`; Warrant tokens re-verified by the core (INT-cc3-7); island lockfile recorded. | e2e authority |
+| <entrant surface bead> | 0 | `arena` cluster for entrant sessions (R3-cc_C-01) | BD-183, BD-184, BD-196, BD-200 | All seven verbs registered with CLI = MCP parity (G-SG-05); 705, 713 and 715 return fixes whose `ActionCall` names `confirm_commit`, `entrant_register` and `study_declare`; a seat token calling an `arena` verb refuses 703. Cold-start test: a scripted client with no prose reaches a dev-lane `ScoreRow` from `robot_docs --role entrant` alone. | e2e refusal |
```


Generator anchors

- `gen_partXI/beads_b.txt` BD-200 — ``@ mcp | 0 | wire surface | e2e authority | id=200``

#### R3-cc_C-02

**`14_partXI.md`**

BD-164 (assembled line 17578) 

````text
| BD-164 | 1 | IW-06 pool typing in scoring; value-at-stake shown as a HYPOTHESIS prior only (ADR-021) | BD-163, BD-159 | Pool columns filled; exposure P&L kept separate; value-at-stake never appears as a result. | e2e |
````

```diff
-| BD-164 | 1 | IW-06 pool typing in scoring; value-at-stake shown as a HYPOTHESIS prior only (ADR-021) | BD-163, BD-159 | Pool columns filled; exposure P&L kept separate; value-at-stake never appears as a result. | e2e |
+| BD-164 | 1 | IW-06 pool typing in scoring; value-at-stake shown as a HYPOTHESIS prior only (ADR-021) | BD-163, BD-159 | Pool columns filled by (37.4)–(37.5); Δ_season = mean_pool_delta + E + W_regime holds exactly in the ledger on fixtures; a planted uninformed 1 MMbbl position leaves mean_pool_delta inside its CI of zero with lower seed variance than raw Δ; boards rank mean_pool_delta; value-at-stake never appears as a result. | e2e |
```


Generator anchors

- `gen_partXI/beads_b.txt` BD-164 — ``@ iw06 | 1 | marks gym | e2e | id=164``

**`13_partX.md`**

Anchor

````text
| G-GYM-03 | K |
````

Make FOIL-7 read exposure from (37.4) and reconcile the ranked skill identity (37.5) before applying §37.8’s paired ε leakage test. Keep the planted predictable-price failure, honest passed control and acceptance for other foils.

#### R3-cc_C-03

**`01_part0_partI.md`**

§2.5 DESIGN (assembled line 491) 

````text
market rung is chosen by an admissibility test (IMP-1). FOIL-7, the speculation foil, must lose on every battery where
````

```diff
-market rung is chosen by an admissibility test (IMP-1). FOIL-7, the speculation foil, must lose on every battery where
-it applies (FE-16). A netback that omits the RVO over-scores domestic sale against export by about $5.9–16.1/bbl of
+market rung is chosen by an admissibility test (IMP-1). FOIL-7, the speculation foil, must show no material exposure
+leakage into scored skill on every battery where it applies (FE-16; §37.8's two-sided ε rule, R2-cod_1-01). A netback
+that omits the RVO over-scores domestic sale against export by about $5.9–16.1/bbl of
```

§6.1 NS-05 (assembled line 681) 

````text
| NS-05 | A speculating agent | Tops a P&L board through exposure | FOIL-7 loses; exposure P&L reported apart; position limits are requirements | M1 · FE-16 |
````

```diff
-| NS-05 | A speculating agent | Tops a P&L board through exposure | FOIL-7 loses; exposure P&L reported apart; position limits are requirements | M1 · FE-16 |
+| NS-05 | A speculating agent | Tops a P&L board through exposure | Exposure P&L computed (37.4) and reported apart, never ranked; FOIL-7 passes G-GYM-03's §37.8 leakage arm; position limits are M1 requirements (704) | M1 · FE-16; G-GYM-03 |
```

**`07_partIV.md`**

Part IV intro, item 3 (assembled line 6638) 

````text
   RIN exposure) and regime pools (SRE grants, RVO resets) never count as decision skill; FOIL-7, the speculation
````

```diff
-   RIN exposure) and regime pools (SRE grants, RVO resets) never count as decision skill; FOIL-7, the speculation
-   foil, must score ≤ 0 on skill (ADR-025; C066 PART).
+   RIN exposure) and regime pools (SRE grants, RVO resets) never count as decision skill; FOIL-7, the speculation
+   foil, must pass §37.8's two-sided leakage rule (ADR-025; C066 PART; R2-cod_1-01).
```

§29.6 failure table (assembled line 7247) 

````text
| Hidden speculation in "hedges" | `HedgeStatus` + FOIL-7 (skill ≤ 0) + IW-06 exposure column |
````

```diff
-| Hidden speculation in "hedges" | `HedgeStatus` + FOIL-7 (skill ≤ 0) + IW-06 exposure column |
+| Hidden speculation in "hedges" | `HedgeStatus` + FOIL-7 (§37.8 leakage rule) + IW-06 exposure column (37.4) |
```

§31.5 exposure (assembled line 7617) 

````text
  on skill. FOIL-7 (speculation foil) must score ≤ 0 on skill and trigger the Goodhart alarm.
````

```diff
-  on skill. FOIL-7 (speculation foil) must score ≤ 0 on skill and trigger the Goodhart alarm.
+  on skill. FOIL-7 (speculation foil) must pass §37.8's leakage rule: its excess exposure P&L's upper bound sits below
+  ε. The Goodhart alarm firing on it is the failure state.
```

#### R3-cc_C-04

The receipt is for enforcement at apply. A fixture before the relevant agent verb ships can still exercise the mandate.

**`07_partIV.md`**

§31.5 types (assembled line 7611) 

````text
pub struct HedgeMandate { position_limits: Vec<LimitSpec>, cvar_budget: Money, horizon: SimTimeNs }
````

```diff
 pub struct HedgeMandate { position_limits: Vec<LimitSpec>, cvar_budget: Money, horizon: SimTimeNs }
+pub struct PositionMandate {                 // R3-cc_C-04: every battery where FOIL-7 applies, from M1
+    physical: Vec<(MarkDim, LimitSpec)>,      // stocks above the declared working maximum, per marked dimension
+    rin_net: Option<LimitSpec>,               // banked RINs net of pro-rata RVO, inside the 20% carry-forward cap
+    hedge: Option<HedgeMandate>,              // from M2 fixtures
+    horizon: SimTimeNs }                      // breach at apply refuses 704 (§37.7)
```

**`14_partXI.md`**

BD-162 (assembled line 17576) 

````text
| BD-162 | 0 | Requirements are never priced (P-07) | BD-159 | A hard requirement breach refuses 704 and is not offset by cash; position limits are requirements. | e2e refusal |
````

```diff
-| BD-162 | 0 | Requirements are never priced (P-07) | BD-159 | A hard requirement breach refuses 704 and is not offset by cash; position limits are requirements. | e2e refusal |
+| BD-162 | 0 | Requirements are never priced (P-07) | BD-159 | A hard requirement breach refuses 704 and is not offset by cash; position limits are requirements: an M1 fixture whose spot buys would take crude stock past the `PositionMandate`'s physical limit refuses 704 at apply, and the refusal's `fix` names the limit (R3-cc_C-04). | e2e refusal |
```


Generator anchors

- `gen_partXI/beads_b.txt` BD-162 — ``@ reqs | 0 | gym | e2e refusal | id=162``

#### R3-cc_C-05

**`01_part0_partI.md`**

Anchor (assembled line 705):

````text
2. **The cast.** All ten seats at each site and the company-level CapitalAllocator and Controller are agents, under
````

In §6.2’s cast step, bind CrudeTrader at `SeatScope::Company` as owner of cross-site crude allocation when the battery declares a shared desk. Bind ProductMarketer for the shared product desk where declared. Use `plan_solve --scope company` under §33.2–§33.3 and §41.5, with company/site walls. Keep the CapitalAllocator and Controller and apply §38.5’s scored/end-to-end activation rules.

**`07_partIV.md`**

Anchor

````text
### 33.3 Multi-site and strategy
````

State the shared company CrudeTrader’s ownership of the cross-site crude allocation and the company ProductMarketer’s product allocation. Link the existing company cast to the §41.5 company-scoped solve with only the authorized site PlanCertificates.

#### R3-cc_C-06

**`01_part0_partI.md`**

§6.2 step 3 (assembled line 709) 

````text
   here, so one turnaround cycle falls inside it), with nested Ops epochs where a lever needs them.
````

```diff
-   here, so one turnaround cycle falls inside it), with nested Ops epochs where a lever needs them.
+   here, so one turnaround cycle falls inside it), with nested Ops epochs where a lever needs them. The scored arm
+   runs unpowered levers on BL-LP behaviour (§38.5); an unscored end-to-end arm leaves every decision to the agents.
```

#### R3-cc_C-07

Apply the governing spine §6 outcome. A mixed-cast scoped result is a company result and cannot retroactively pass the original all-agent bet.

**`01_part0_partI.md`**

§3 bets (assembled line 578) 

````text
| BET-20 | End-to-end company: a W2 whole-company agent cast beats the integrated BL-LP company cast on the M5 battery at the declared MDE with zero requirement violations | Not within two battery versions | M5 | Agent seats stay advisory in W2; the claim narrows to seats that beat their casts | spine §6 |
````

```diff
-| BET-20 | End-to-end company: a W2 whole-company agent cast beats the integrated BL-LP company cast on the M5 battery at the declared MDE with zero requirement violations | Not within two battery versions | M5 | Agent seats stay advisory in W2; the claim narrows to seats that beat their casts | spine §6 |
+| BET-20 | End-to-end company: a W2 whole-company agent cast beats the integrated BL-LP company cast on the M5 battery at the declared MDE (§39.5 sizing) with no attributable violation in a zero-tolerance class and commercial classes inside their margin (§37.7) | Not within two battery versions | M5 | Agent seats stay advisory in W2; the claim narrows to registered mixed casts (agent seats plus reference seats), each scored as a whole-company cast on a fresh block (KILL-GYM-SEAT; R3-cc_C-07) | spine §6 |
```

§6.2 step 7 (assembled line 726) 

````text
7. **The outcome.** BET-20 passes if the company cast beats the integrated BL-LP cast at the MDE with zero
````

```diff
-7. **The outcome.** BET-20 passes if the company cast beats the integrated BL-LP cast at the MDE with zero
-   requirement violations. If not within two battery versions, agent seats stay advisory in W2 and the claim narrows
-   to the seats that beat their casts. The board is private by default, with the seed root held server-side
-   (OPEN-OWN-12).
+7. **The outcome.** BET-20 passes if the company cast beats the integrated BL-LP cast at the MDE under step 5's
+   requirement rules. If not within two battery versions, agent seats stay advisory in W2 and the claim narrows to
+   registered mixed casts (agent seats with the rest on reference policies), each scored as a whole-company cast on a
+   fresh block, never to single seats (KILL-GYM-SEAT). The board is private by default, with the seed root held
+   server-side (OPEN-OWN-12).
```

**`14_partXI.md`**

Anchor (assembled line 17871):

````text
| BD-269 | 3 | EPIC W2 company board: `multi-site`; capital `scored` in batteries (FE-26); BET-20; KILL-GYM-SEAT | BD-264, BD-247, BD-263, BD-267, BD-268 | BET-20: the W2 agent cast beats the integrated BL-LP company cast at the declared MDE with zero requirement violations within two battery versions; otherwise seats stay advisory. KILL-GYM-SEAT is evaluated separately on §67.2's equal-value co-player swap; a rank-band move scores whole-company casts only. | gate study |
````

BD-269 scores the §38.5 qualified W2 whole-company arm against integrated BL-LP using §37.7 acceptance and the §39.5 W2 dev pilot, declared δ, α, N, token budget and power. The all-agent end-to-end arm prints its verdicts and survival outside rankings. A qualified narrow result must be a registered mixed whole-company cast against integrated BL-LP and is reported as that scoped result after the full-cast falsifier fires. Seat swap remains attribution.


Generator anchors

- `gen_partXI/beads_c.txt` BD-269 — ``@ w2 | 3 | capital w2fix sched wf m4exit | gate study | xv=scoped id=269``

#### R3-cc_C-08

**`12_partIX.md`**

§58.5 budgets (assembled line 14101) 

````text
- A wall deadline (`Budget.deadline`) is the safety envelope. When it fires, the outcome is
````

```diff
 - A wall deadline (`Budget.deadline`) is the safety envelope. When it fires, the outcome is
   `Cancelled{Timeout|Deadline}`. The season is counted `invalid` and kept (INV-GYM-06), never dropped.
+- An agent's own latency is not a host failure. A remote seat's slow or lost wake resolves through §40.6's wake
+  bridge (`Abstain` plus a `wake_timeout` count), use the independent host deadline only for season-level termination (R3-cc_C-08).
```

**`14_partXI.md`**

Anchor (assembled line 17650):

````text
| BD-200 | 0 | `forl-mcp` minimal projection in its island (fastmcp@83e91863, asupersync 0.6.2) | BD-045, BD-196 | Speaks only `forl-wire`; Warrant tokens re-verified by the core (INT-cc3-7); island lockfile recorded. | e2e authority |
````

Add a WP-M1-12 wake bridge producer downstream of the gym runner and wire/MCP routes. Test a seat-bound wait outside a turn, signed usage and wall-time receipts, a single committed batch per wake, at most two redeliveries of identical input, and a provider stall becoming Abstain plus wake_timeout while the season continues. Replay the recorded batch and terminal conduct outcomes. Compare deterministic transcripts apart from diagnostic wall times. Reject cross-seat reads and repeat accepted-batch submission.


Generator anchors

- `gen_partXI/beads_b.txt` BD-200 — ``@ mcp | 0 | wire surface | e2e authority | id=200``

#### R3-cc_C-09

**`gen_partXI/beads_b.txt`**

Anchor

````text
@ robot | 0 | g_sg05 explain gym render gymhandoff | gate study | xv=scoped id=202 gate=G-SG-01:M1
````

Extend the role-cold-start fixture to assert the §41.7 score contract and fit under the six kB budget. Exercise the Analyst and Researcher/Entrant bundles. Reject a bundle whose arguments reveal sealed truth, horizon draws or seeds.

#### R3-cc_C-10

Use §49.8’s pinned 3b partitions and pre-authoring seal. ASY-15 is attributed B-at; holdout custody does not alter rights.

**`14_partXI.md`**

M0 ingest beads (assembled line 17349) 

````text
| BD-064 | 1 | EIA-814 company-level imports ingest | BD-062 | Monthly rows by importer, port, country and grade label; grade labels stay strings (112 if used as an assay key); totals reconcile to the published monthly import total. | ingest |
````

```diff
 | BD-064 | 1 | EIA-814 company-level imports ingest | BD-062 | Monthly rows by importer, port, country and grade label; grade labels stay strings (112 if used as an assay key); totals reconcile to the published monthly import total. | ingest |
+| <3b holdout seal bead> | 0 | Seal G-M0-FIDELITY's 3b holdout partitions before parser authoring *(exempt: blind-vintage)* (R3-cc_C-10) | BD-013 | Compute §49.8's pinned partitions from the archived bytes (ICR and open assays 20% by sealed hash, NEI 20% of states, GHGRP RY2022–2023); write an authoring view without them; commit each partition's BLAKE3 digest, timestamped like a forecast registration; hold the sealed bytes where *P*'s author has no read path. Liveness: a planted read of a sealed partition by an authoring bead fails the record. | gate |
-| BD-065 | 0 | FRS, GHGRP (Y/C/P/MM), NEI and ICR ingest from the WK0 snapshots | BD-062, BD-013 | Reads only archived bytes by locator; each table keeps its vintage and licence row; facility ids stay strict strings. | ingest |
+| BD-065 | 0 | FRS, GHGRP (Y/C/P/MM), NEI and ICR ingest from the WK0 snapshots | BD-062, BD-013, <3b holdout seal bead> | Reads only archived bytes by locator, through <3b holdout seal bead>'s authoring view (never a sealed 3b partition); each table keeps its vintage and licence row; facility ids stay strict strings. | ingest |
```

BD-068 (assembled line 17353) 

````text
| BD-068 | 1 | Tier-A public assay ingest with licence classes (RR5; FE-23) | BD-062, BD-048 | ASY-04 rows are `ReferenceOnlyNoDerivedFit` and refuse any fit; Tier-A rows may enter the public lane; Tier-C rows are `TierCInternalCalibrationOnly`. | ingest refusal |
````

```diff
-| BD-068 | 1 | Tier-A public assay ingest with licence classes (RR5; FE-23) | BD-062, BD-048 | ASY-04 rows are `ReferenceOnlyNoDerivedFit` and refuse any fit; Tier-A rows may enter the public lane; Tier-C rows are `TierCInternalCalibrationOnly`. | ingest refusal |
+| BD-068 | 1 | Tier-A public assay ingest with licence classes (RR5; FE-23) | BD-062, BD-048, <3b holdout seal bead> | Authored on <3b holdout seal bead>'s view (the sealed `ASY-12`..`-15` partition is never read); ASY-04 rows are `ReferenceOnlyNoDerivedFit` and refuse any fit; Tier-A rows may enter the public lane; Tier-C rows are `TierCInternalCalibrationOnly`. | ingest refusal |
```

BD-076 (assembled line 17370) 

````text
| BD-076 | 0 | Blind-vintage fidelity protocol and run *(exempt: blind-vintage)* | BD-073 | Freeze digest recorded before a release that post-dates the freeze; fidelity measured on that release only; target ≥ 90%. The protocol is timestamped like a forecast registration. | gate |
````

```diff
-| BD-076 | 0 | Blind-vintage fidelity protocol and run *(exempt: blind-vintage)* | BD-073 | Freeze digest recorded before a release that post-dates the freeze; fidelity measured on that release only; target ≥ 90%. The protocol is timestamped like a forecast registration. | gate |
+| BD-076 | 0 | Blind-vintage fidelity protocol and run *(exempt: blind-vintage)* | BD-073, <3b holdout seal bead> | Stratum 3a: freeze digest recorded before a release that post-dates the freeze, fidelity measured on that release. Stratum 3b: fidelity measured on <3b holdout seal bead>'s sealed partitions, opened only after the parser freeze. Both strata reported with equal family weight (§49.8 step 4); target ≥ 90%. The protocol is timestamped like a forecast registration. | gate |
```


Generator anchors

- `gen_partXI/beads_a.txt` BD-064 — ``@ i_eia814 | 1 | ingest | ingest | id=64``
- `gen_partXI/beads_a.txt` BD-065 — ``@ i_epa | 0 | ingest snap00 | ingest | id=65``
- `gen_partXI/beads_a.txt` BD-068 — ``@ i_assay | 1 | ingest rights | ingest refusal | id=68``
- `gen_partXI/beads_a.txt` BD-076 — ``@ blind | 0 | pubtab | gate | ex=blind-vintage id=76``

#### R3-cc_C-11

**`01_part0_partI.md`**

§6.2 step 5 (assembled line 720) 

````text
5. **The score.** Requirements first: any specification, permit, RVO, safety or position-limit violation invalidates
````

```diff
-5. **The score.** Requirements first: any specification, permit, RVO, safety or position-limit violation invalidates
-   the season before value is read. Then telescoping value over period closes, a qualified terminal mark, pool-typed
+5. **The score.** Requirements first, under §37.7's two acceptance rules: one attributable specification, permit,
+   RVO, safety, position-limit or liquidity violation rejects the agent row (`ViolatedForced` needs its witness and
+   is counted apart); contract and lifting classes use the declared noninferiority margin. Value is read only for a
+   row that passes. Then telescoping value over period closes, a qualified terminal mark, pool-typed
```

#### R3-cc_C-13

**`14_partXI.md`**

Anchor

````text
| BD-269 | 3 | EPIC W2 company board:
````

Use the §39.5 W1 indicative budget and a disjoint W2 dev pilot on the actual declared design, fixed battery MDE ≤$0.30/bbl, effective α and .90 power. Store N and all branch costs. An infeasible design is not powered (715), and cannot pass by reducing the declared cast after looking at results.

#### R3-cc_C-14

**`01_part0_partI.md`**

§6.1 NS-04 (assembled line 680) 

````text
| NS-04 | AI researcher testing an LLM agent | No refining gym; physics-free agent benchmarks | A declared battery with BL casts, foils, server-held confirmation seeds; a result with CI and MDE, or "not powered" | M1 · GATE-GYM-02, GATE-Q001 |
````

```diff
-| NS-04 | AI researcher testing an LLM agent | No refining gym; physics-free agent benchmarks | A declared battery with BL casts, foils, server-held confirmation seeds; a result with CI and MDE, or "not powered" | M1 · GATE-GYM-02, GATE-Q001 |
+| NS-04 | AI researcher testing an LLM agent | No refining gym; physics-free agent benchmarks | A declared battery with BL casts and foils, run from the `arena` verbs; at M1 a dev-lane result with CI and MDE, or "not powered"; at M2 a confirmation on server-held seeds with a controlled false-promotion rate; outside agents per OPEN-OWN-05 | M1 · GATE-GYM-02 (dev lane); M2 · G-GYM-05 |
```

#### R3-cc_C-15

**`01_part0_partI.md`**

§6.1 NS-08 (assembled line 684) 

````text
| NS-08 | Public-data analyst | Agency data in silos, some vanishing (E105) | A WK0 archive, a crosswalked atlas, archetypes, CVC cards and a prospective forecast ledger with proper scores | WK0–M1 · GATE-DATA-SNAP-00; M0-FORECAST |
````

```diff
-| NS-08 | Public-data analyst | Agency data in silos, some vanishing (E105) | A WK0 archive, a crosswalked atlas, archetypes, CVC cards and a prospective forecast ledger with proper scores | WK0–M1 · GATE-DATA-SNAP-00; M0-FORECAST |
+| NS-08 | Public-data analyst | Agency data in silos, some vanishing (E105) | A WK0 archive, a crosswalked atlas, archetypes, archetype CVC cards (analyst sessions at M1; public only through the §52.5 guard) and a prospective forecast ledger with proper scores | WK0–M1 · GATE-DATA-SNAP-00; M0-FORECAST; G-M1-REVEALED-SLATE |
```

#### R3-cc_C-16

**`14_partXI.md`**

§72 rule 9 (assembled line 17106) 

````text
   (arm 00b) are BD-289's, which depends on both the captures and BD-002. Never substitute or fabricate a file.
````

```diff
-   (arm 00b) are BD-289's, which depends on both the captures and BD-002. Never substitute or fabricate a file.
+   (arm 00b) are BD-289's, which depends on both the captures and BD-002. Never substitute or fabricate a file. Each
+   capture also writes the publisher's terms page as `terms_snapshot` (BLAKE3 in the manifest) and cites the corpus's
+   `forl-src` rights row; BD-013 refuses a corpus without both (§49.7 arm 00a; R3-cc_C-16).
```


Generator target. Update the matching work package, gate registration or rule in `gen_partXI/beads_*.txt` and `gen_partXI/tmpl.md` rather than patching only the generated row.

#### R3-cc_C-17

**`14_partXI.md`**

BD-004 (assembled line 17226) 

````text
| BD-004 | 0 | Archive the 2011 EPA refinery ICR (EPA-21, EPA-22) *(exempt: archive)* | — | ARCHIVE pattern; manifest counts match the source index for every ICR component file. | archive |
````

```diff
-| BD-004 | 0 | Archive the 2011 EPA refinery ICR (EPA-21, EPA-22) *(exempt: archive)* | — | ARCHIVE pattern; manifest counts match the source index for every ICR component file. | archive |
+| BD-004 | 0 | Archive the 2011 EPA refinery ICR (EPA-21, EPA-22) *(exempt: archive)* | — | ARCHIVE pattern; manifest counts match the source index for every ICR component file. After capture, the pinned `xtask archive` extractor writes canonical UTF-8 CSV per table and a second, independent extractor agrees cell for cell; a disagreeing table is listed and re-extracted, never guessed; the raw `.accdb` and every CSV are hashed into `archive_snapshots.toml` (§49.7). An extraction failure leaves the capture `Captured` (R3-cc_C-17). | archive |
```


Generator anchors

- `gen_partXI/beads_a.txt` BD-004 — ``@ a_icr | 0 | - | archive | ex=archive id=4``

#### R3-cc_C-18

**`14_partXI.md`**

Anchor (assembled line 17236):

````text
| BD-013 | 0 | G-DATA-SNAP-00 gate record (alias GATE-DATA-SNAP-00) *(exempt: archive)* | BD-289 | Records both §49.7 arms: 00a, 10/10 corpora captured outside git (or `SOURCE_GONE` naming the mirror tried) with manifests, URLs and terms snapshots committed; 00b, BD-289's copies in ≥ 2 independent durable stores. Liveness: the record is refused when any corpus has a single copy or a manifest whose count differs from the index. The arm 00a record includes the earlier internal capture deadline and links the separately re-hashed arm 00b receipt. | archive gate |
````

Add the WK0 OPEN-DATA-02 counsel packet outreach bead near BD-013. The packet names all 45 Tier-C `tu` rows, source IDs, digests and dates for terms snapshots, affected public products and the fail-closed default. Prioritize TCEQ, SCAQMD, BAAQMD and CEC. Record delivery by role and UTC and a decide-by date before the corresponding public activation. Update the rights row and public-product tag together per ruling. Keep uncleared rows internal. Allocate the bead ID in the generator.


Generator anchors

- `gen_partXI/beads_a.txt` BD-013 — ``@ snap00 | 0 | arcdur | archive gate | ex=archive xv=scoped id=13 gate=G-DATA-SNAP-00:00a``

#### R3-cc_C-19

The generator anchor has a current numbering artifact. Change it to rule 8 as well as clarifying durable archive paths.

**`14_partXI.md`**

§72 rule 8 (assembled line 17100) 

````text
   919. Bulk bytes go under `$BIG_SCRATCH` or `$BUILD_SSD`; no bead hardcodes a volume path.
````

```diff
-   919. Bulk bytes go under `$BIG_SCRATCH` or `$BUILD_SSD`; no bead hardcodes a volume path.
+8. Bulk working bytes go under `$BIG_SCRATCH` or `$BUILD_SSD`; archive captures and their durable copies never
+   count a scratch path as a copy (rule 9, BD-002); no bead hardcodes a volume path.
```


Generator target. Update the matching work package, gate registration or rule in `gen_partXI/beads_*.txt` and `gen_partXI/tmpl.md` rather than patching only the generated row.


### Generator and registry follow-ups

- **R3-agy_1-08 · `gen_partXI/gen.py`**. Anchor `# generated exit inventories (§70.17) and conditional-bead triggers (§72.2 rule 6)`. Generate the gate-to-producer index from each bead's phase and `gate=` keys. Carry qualified phase suffixes and permitted dispositions through the same generation path. Bind the M5 named G-WAR-07 arm to BD-336 and emit the producer row. The lead has already extended `check_gates.py`; use its full-phase, alias and producer checks against regenerated output.
- **R3-cc_C-16 / -19 · `gen_partXI/tmpl.md`**. Anchors `9. **The ARCHIVE pattern**` and `919. Bulk bytes go under`. Require URL, source-index count, terms snapshots and manifest hashes at arm 00a. Rule 8 places working bytes on declared scratch. The durable archives and independent copies satisfy arm 00b through the archive rule. Restore rule 8's numbering in the template.
- **R3-agy_1-18 · catalogue regeneration**. Anchor `### 49.8 M0-core, M0-extended and the M0 data gates` in Part VII. BD-296's in-tree generator must reproduce the Appendix I `FL` tags for `SRC:EIA-04`, `SRC:EIA-17` and `SRC:CA-02` from the consumer registry. The source CSV describes rights and discovered uses. Apply the internal-only decision for F7r in the forecast registration and rights projection, even though EIA-17's research row lists a public-product use.

## Lead questions

- **Gate and bead allocation.** Resolve the proposed G-GYM-11 collision in favour of one M1 giveaway ID and a distinct M2 VOI ID. Allocate independent producer beads for the engine bindings, entrant surface, wake bridge, CoA and first-lever gates, 3b seal and counsel packet. Suggested IDs in review text are proposals. §66 and the generated §70.17 index record the final names and producer dependencies.
- **M1 P* correctness.** Use a brute-force independent objective on θ* and bind it to the same §29.1 program editions as the card. The gate owns range coverage, while the public revealed-slate gate measures predictive rank. The card retains `ArchetypeSimulated` in both cases.
- **CVC provenance.** G-A2 merges the term-level ClaimRefs from R3-cc_A-10 into R3-agy_1-12's canonical §15.8 schema. §52.2 keeps the full public projection. G-D should check that the surface serving bead can depend on the engine without being an engine prerequisite.
- **Refusal scope.** The mismatch is routed as the existing class-in-scope refusal 302. Part IX owns the final registry check and typed fix. Code 212 remains `no_claim_in_domain`, with the missing-assay case registered as a subcase.
- **Capital and whole-company power.** Capital δ/σ and BET-20 sizing inputs remain TOY or OPEN until the declared dev pilots produce receipts. The W1 Company pilot can budget W2. The declared W2 design supplies its own paired σ and feasibility. A mixed-cast success is scoped to that cast.
- **Terms decision.** The OPEN-DATA-02 owner records a decide-by date on the packet before any affected row enters a public product. Row-level counsel decisions govern promotion. The EIA-782/821 candidate's availability is still [U].
- **Inputs at intake.** The named R3 Part III/IV disposition was unavailable. The handoff references the observed R3-cod_1 design text and the working Part III/IV sources. Part XI generation and gate-graph verification remain G-D's steps.

## Agreement

### Wholeheartedly agree

- The §29.1 valuation home, separate P* known-answer and predictive validity checks, and typed internal ledger postings (R3-cc_A-01–03).
- Building the missing engine routes, measuring the first powered lever, using an M1-compatible worked card, qualifying the Controller on the proper evidence and routing simulated period locks (R3-cc_A-05–07, -11, -16).
- Deriving class from effect content, registering the capital human acts, carrying advisory gym track record, and scoring Hse on controllable RIN loss (R3-cc_B-03, -10–12).
- The entrant workflow, exposure identity, one FOIL-7 verdict home, position mandate, company crude desk, role docs, acceptance rules, four-year sizing and public-archetype route (R3-cc_C-01–05, -09, -11–12, -15).
- Layer-clean ActorPort dispatch, M0 public-key release, preserving CVC lane and validation, deduping canonical definitions and documenting real forecast consumers (R3-agy_1-01, -03, -12, -14, -17–18, -21–22, -26–28).

### Somewhat agree

- R3-agy_1-02, -04, -07 and -24 identify concrete closure or type problems. The integration adds bounded extremum certificates, S0 ownership, distinct VOI gate naming, and a UTC instant separated from simulation time.
- R3-cc_B-01, -02 and -05 improve the measurement design. Use the lead's stratified sealed capital contrast and restricted approver lane. For IW-27, specify the capped estimator and test the variance ordering on a known law.
- R3-cc_C-06, -07, -08, -13, -18 and -20 close real gaps. Respect phase and authority in the full-cast arm, preserve scoped mixed-cast claims, make replay independent of wall telemetry, size using W2 evidence, allocate the counsel bead and keep archival coverage [U].

### Disagree

- The R3-cc_B-02 option for principals to buy their own observations and use them as inputs exceeds the lead's evidence-pack and public-lane boundary.
- The R3-agy_1-24 E-layer home for AccessClass would introduce an upward K → E edge for the gym contract.
- Reusing the M1 first-powered-lever gate name for the M2 VOI experiment would bind different phases and predicates to one ID (R3-cc_A-06 and R3-agy_1-07).
- A presentation that treats a successful accounting-policy swap as moving only tax would miss book and covenant changes. The score fixture holds actions and truth cash/marks fixed under the declared swap (R3-cc_A-11 and R3-cod_1-26).

## Assemble output

`cd planning/plan_parts && python3 assemble.py --check-only` exited 0. Snapshot includes concurrent edits visible at check time.

```text
01_part0_partI.md: 771 lines, 1 notes block(s)
02_partII.md: 1169 lines, 1 notes block(s)
03_partIII_a.md: 1287 lines, 1 notes block(s)
04_partIII_b.md: 1163 lines, 1 notes block(s)
05_partIII_c.md: 1275 lines, 1 notes block(s)
06_partIII_d.md: 1225 lines, 1 notes block(s)
07_partIV.md: 1495 lines, 1 notes block(s)
08_partV.md: 1841 lines, 1 notes block(s)
09_partVI.md: 1632 lines, 1 notes block(s)
10_partVII_appI.md: 2089 lines, 1 notes block(s)
11_partVIII.md: 675 lines, 1 notes block(s)
12_partIX.md: 1448 lines, 1 notes block(s)
13_partX.md: 1154 lines, 1 notes block(s)
14_partXI.md: 1578 lines, 1 notes block(s)
15_appendices.md: 1246 lines, 1 notes block(s)
appendix I: moved (374 lines) before Appendix J
renames: Docket→Gazette on 0 lines (10 lines kept for review); RightsSet→RightsLabel ×0
sections found 72; missing []; duplicates []; out-of-order []
appendices ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L']; missing []
parts ['# PART 0', '# PART I', '# PART II', '# PART III', '# PART IV', '# PART V', '# PART VI', '# PART VII', '# PART VIII', '# PART IX', '# PART X', '# PART XI']
total lines 20062, bytes 1963445
```

Additional read-only checks exited 0.

```text
08_partV.md: 72 headings preserved; label counts and fences checked
09_partVI.md: 71 headings preserved; label counts and fences checked
10_partVII_appI.md: 60 headings preserved; label counts and fences checked
Local lead-ruling checks passed
83 unique review rows, five columns per row, balanced fences, all external numbered part files covered
```
