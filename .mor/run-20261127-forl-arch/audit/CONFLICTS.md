# Genuine-conflict detection — run 20261127-forl-arch

Detector: fresh synthesizer agent, 2026-11-27 (did not read `planning/brenner/`; did not author or audit any claim).
Input: canonical `MOR_CLAIMS.jsonl` (137 claims: 68 VERIFIED, 61 PARTIALLY_SUPPORTED, 5 HYPOTHESIS, 3 NON_MATERIAL;
0 REJECTED), audited `statement` fields only. The ledger was not modified, and no status was changed.

Method (Prompt 6): every pair or cluster of claims that touches the same object or action was aligned on
proposition, claim type, definitions, scope, horizon, assumptions, value authority, audit status and logical or
action compatibility. Clusters examined: authority and autonomy (C025, C045, C046, C084–C090, C110, C111, C118,
C124, C125); FA and ledgers (C002, C015, C039, C057, C079, C102); evidence classes and incumbents (C031, C056,
C114, C122, C137); gym structure (C011, C012, C017, C044, C072, C128); scoring (C016, C017, C043, C050, C066, C075,
C083, C095, C096, C131); fidelity (C019, C054, C061, E001/E003); value pools (C064–C077); wedge (C026, C027, C036,
C037, C063, C114); legal exposure (C081, C091, C109); runtime (C005, C009, C010, C053); sequencing (C024, C133,
C134).

**Result.** One genuine conflict (D001, GENUINE_FACTUAL_CONFLICT over a durable claim-envelope rule). One bounded
resolution step (a source read) resolved it: RESOLVED_A. There are no genuine causal conflicts and no genuine
action trade-offs between audited claims. Open owner questions (U02, U10, U11, U13, loss ordering, §0 premises,
dependency admission) are pivotal unknowns that need owner authority. They are not conflicts between claims.

---

## D001 — Evidence class of an imported incumbent output (PIMS run, AI-platform write-back)

**Type:** GENUINE_FACTUAL_CONFLICT (which class the adopted mining taxonomy assigns; it decides a durable rule).

**Claim A — C031** (PARTIALLY_SUPPORTED, auditor AUD01): "an imported incumbent result (e.g. a PIMS run) is
`Assertion` ('an imported claim') until reviewed or reproduced to parity, while FORL's own reproduction of it is
`ModelledUncalibrated` until scored."

**Claim B — C056** (VERIFIED, auditor AUD02): "Real assets: mining's NONGOAL-001 and the 'Avathon contract'
transfer. Incumbent outputs enter as ModelledUncalibrated claims until scored ..."

**Alignment.** Same object: an incumbent output entering FORL's claim ledger in the real lane. Same horizon: plan
writing. Same definitions: mining §7.1 classes, adopted via E022/E023. Both claims survived audit. They cannot both
hold, because an entry claim has exactly one evidence class, and under NL-2 `ModelledUncalibrated` sits two ranks
above `Assertion` (Measured > Derived > ModelledCalibrated > {ModelledUncalibrated, Transferred, Elicited} >
Assumed > Assertion). The normalizer flagged the inconsistency, and each auditor resolved it in favour of the claim
it was auditing. AUD01 read §7.1. AUD02 read §16.1 and called the inconsistency "P01's, not the mining plan's".

**Pivotal premise.** Does an incumbent output arrive with an estimator and a dispersion that FORL can attach?
`ModelledUncalibrated` projects to colour `Estimated{estimator, dispersion}`. `Assertion` is "refused as a colour
leaf until reviewed".

**Resolution step performed.** Read `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md` at
HEAD `dcc7b3c2` (2026-11-27 21:44 -0500, 9,496 lines):

- L622–632 (§7.1): `Assertion` = "Unverified statement: an LLM extraction, an imported claim, an agent proposal",
  projected as "Refused as a colour leaf until reviewed". `ModelledUncalibrated` = "Model output without a usable
  track record", projected as `Estimated{estimator, dispersion}`.
- L658–669 (§7.3): NL-2 is the partial order above, and NL-4 says calibration is not inherited.
- L2679–2682 (§16.1, Avathon contract): "their outputs enter as `ModelledUncalibrated` claims until scored".
- L6825: "Agent outputs enter `CELL-QUAR` as evidence class `AgentUpload`, `REVIEW_REQUIRED`".
- L7130–7145 (§32.3, five-point contract, item 2): "Avathon writes back only as *evidence submissions*, graded
  `AgentUpload` or elicited, `REVIEW_REQUIRED`, into `CELL-QUAR`."

Cross-checked against C122 (VERIFIED): in public descriptions, incumbent and AI-vendor outputs carry point
estimates or accuracy/benefit figures, and no typed uncertainty or provenance was found. The FrankenSim analogue
(E045): when uncertainty is unstated, matdb returns `NoClaim`.

**Findings.**
1. The mining plan is internally inconsistent. §16.1 says `ModelledUncalibrated`, while §7.1's definition and the
   operative §32.3 contract quarantine incumbent write-backs for review. Each auditor was faithful to the section it
   read, so source fidelity alone cannot settle FORL's rule.
2. At ingest, an incumbent point estimate has no dispersion to fill `Estimated{estimator, dispersion}`. Entering it
   as `ModelledUncalibrated` would raise an imported, unreviewed point estimate two ranks without review. NL-2
   exists to block that laundering path, and it maps to loss item (1), false certainty.

**Outcome: RESOLVED_A** on the entry class. C031's text already contains the staged rule: an imported incumbent
result is `Assertion`, quarantined and review-required, until reviewed or reproduced to parity. FORL's
reproduction, or a reviewed import with an attached error model, is `ModelledUncalibrated` until scored.
`ModelledCalibrated` applies only inside a domain with a scored track record (§7.1). C056's other propositions are
unaffected: the lane split, never replacing LP/APC/DCS/LIMS in the real lane, the gym shipping its own planner,
scheduler, surrogates and reference policies, and the shadow parity path for U10.

**Ledger treatment.** The synthesizer changed no status. Recommended to the lead: send a narrowed C056 clause to an
independent auditor ("incumbent outputs enter as `Assertion` in quarantine; `ModelledUncalibrated` once review
attaches an error model, until scored"). Optional side note for the franken_mining owner: §16.1 contradicts
§7.1/§32.3.

**Decision treatment.** Plan Part II adopts the staged rule. Acceptance test: a PIMS-style import without an error
model cannot be a colour leaf, and any claim derived from it stays `Assertion` until review.

---

## Apparent tensions classified and dissolved (not conflicts)

| # | Claims | Apparent tension | Class | Why it dissolves |
|---|---|---|---|---|
| 1 | C046 vs C089/C090 | "No write path to L0–L2" vs "promotion L1→L2; L2 initial ceiling" | SEMANTIC_AMBIGUITY | ISA-95 control levels vs P03 delegability levels (the C089/C090 definitions say they are distinct). A ceiling is not a default: C090 ships every class at L1. |
| 2 | C046/C025 vs C089 | Never-actuate vs Band C legally L2/L3-capable | FACT_VS_VALUE | Law permits it (fact); posture is the owner's choice (U02). Both defer to the owner. |
| 3 | C025 vs C046 | Future plane "above APC/DCS" vs INV-011 (no writes to L0–L2, incl. BPCS) | DIFFERENT_ASSUMPTION | Both hold while U02 is open. C046 names U02 as the breakpoint, and C025 provides no real-effect path until then. |
| 4 | C118 vs C090 | No plant-ops autonomy milestones vs gated Band C promotions | DIFFERENT_SCOPE | C118 is scoped to plant operations and says its reference class does not cover Band C. |
| 5 | C114 vs C056/C116 | Non-goal "compete as planning product" vs gym ships its own planner, scheduler, reference policies | DIFFERENT_SCOPE | In-gym tools are environment components (a closed world has no incumbents), not a commercial product. |
| 6 | C043 vs C066 | Cointegrated, mean-reverting cracks vs "do not reward price predictability" | DIFFERENT_ASSUMPTION | C066 assumes "no informational edge in the price process unless the gym grants one". That holds for forward prices consistent with the generator (F(t,T)=E_t[S_T] is a martingale by iterated expectations). Spot mean reversion then pays only through storage and timing, a real decision (E076, E081), if bounded by modelled carry. Design note in the report, labelled NEW. |
| 7 | C095(b)/C083/C017 vs C046/C050 | Terminal pricing of asset condition vs "safety never priced" | DIFFERENT_SCOPE | Excursions outside documented safe limits are verdicts (C095a; 1910.119(d)(2)(i)(D)). Degradation within limits is priced. |
| 8 | C057 vs C039 vs C002 | RIN/inventory not as FA features vs "FORL-side or FA extension" vs FA unit-row ask | COMPLEMENTARY / DIFFERENT_ASSUMPTION | C057 picks one branch of C039. C002's upstream ask arises only if FA books quantities rather than money summaries. |
| 9 | C015 vs C057 | Shadow ledger vs FA as only book of record | COMPLEMENTARY | The shadow ledger is gym-internal with FA-compatible semantics. FA certifies sampled episodes, and the real lane books in FA. |
| 10 | C012 vs C128 | Sequential state core vs no raw flow-level RL | DIFFERENT_QUESTION | Environment dynamics vs action granularity. |
| 11 | C012 vs C017/C072 | Decision cards for multiyear vs long episodes for degradation | DIFFERENT_SCOPE | Capital decisions vs the delayed consequences of operating decisions. |
| 12 | C061 vs owner E001/E003 | Decision value from constraint/degradation fidelity vs "bottom-up", expand FrankenSim | FACT_VS_VALUE | Calibrate-down (C054, E082) keeps bottom-up L3 truth and FrankenSim extension, and puts in-loop fidelity where value lies. |
| 13 | C134 vs E002 / loss item 5 | Depth-first scenarios vs ambition | ONE_UNSUPPORTED | No audited claim recommends breadth-first. This is sequencing, the north star is unchanged, and it is sensitive to the owner loss ranking (C024). |
| 14 | C081 vs C109(d) / E010 | No antitrust trigger vs a constraint on public-lane publication | DIFFERENT_SCOPE | Internal unilateral use vs dissemination about named sites. |
| 15 | C039 vs C066/C076 | Full RIN lot ledger vs small net RIN exposure | DIFFERENT_QUESTION | The ledger serves compliance validity (C097) and export-exclusion scoring (C070), not P&L. |
| 16 | C075 vs C057 | Exclude capture from scoring vs render the capture metric | COMPLEMENTARY | Reported as context, not scored. |
| 17 | C044 vs C075 | "CRN pairing is a preference, not a necessity" vs "score by paired counterfactual" | COMPLEMENTARY | Logical status vs recommendation. |
| 18 | C065 vs C067/C068 | VaS upper bounds | Resolved in audit | C065's audited text defers to C067/C068. |
| 19 | C063 (internal) | "Top-tier pools are couplings" vs "blending is single-system" | Resolved in audit | Holds at complex level, not pool by pool. |
| 20 | C091 (internal) | Statement says Gibson cert denied; `resolution_or_reversal` still names "a Supreme Court ruling in Gibson v. Cendyn" | Ledger hygiene | Statement is authoritative: reversal is a Supreme Court ruling on the circuit split. |

## Value trade-offs

None between audited claims. The following need owner authority and are reported as pivotal unknowns:
- U02 autonomy level (C089, C110, C118, C025, C046).
- U10 coexistence vs replacement (C114).
- U13 lane consumer (C013).
- U11 market lane (C093).
- Loss ordering (C024).
- §0 premises (C023).
- Dependency admission (C008).

No empirical test can settle these.

## Tail-hypothesis screen (Prompt 8)

Default maximum: one admitted tail. All five HYPOTHESIS claims are still reported in the decision report as
hypotheses or registered forecasts. Their statuses are unchanged.

| Claim | Screen | Reason |
|---|---|---|
| C071 (S30 specialty pools) | ADMIT_FOR_TEST | Coherent mechanism: qualification state drives the franchise premium. Consistent with E064 and E159. Material asymmetric value for owner priority E009. Cheap test: issuer disclosures and customer-qualification literature. Retirement stated: franchise risk below 5% of premium. |
| C064 (R200 value band) | Not a tail option | Central sizing hypothesis. Used only as a reward-scale order of magnitude. |
| C125 (L5 refinery by 2030 ≤10%) | Not a tail option | Registered forecast: Brier score, resolves 2030-12-31. |
| C126 (vendor LLM advisors by 2029 ≥70%) | Not a tail option | Forecast that is mostly already met. 'Commoditised' needs operationalising. |
| C133 (catalogue slip by M2) | REJECT as tail | Not scoreable until catalogue size, M2 date and probability are registered. |
