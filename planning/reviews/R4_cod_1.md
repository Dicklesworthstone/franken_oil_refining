# Round 4 convergence review · cod_1

Reviewed Parts 0, I, II and VIII against the binding spine, the Round 2 disposition, the Round 3 G-C disposition and the Round 3 sweep. The thesis has a defensible sequence from a powered synthetic contrast to conditional company and pilot claims. Convergence is incomplete where a check can still promote the wrong claim, or an adapter cannot reproduce the promised receipt. The 23 changes below preserve the existing product scope, owner gates and ADR-022 boundary. The bet audit and arithmetic receipts follow the proposed edits. All paths under “Target” are relative to `planning/plan_parts/`.

## R4-cod_1-01 · Prove the lead class with the timestamp receipts

**High · correctness.** Target `02_partII.md` §10.10, “A `Forecast` also has `recorded` strictly before valid-time start.”

R2 closed the earlier-of-release cut and split the leads. It did not bind the stronger lead-class assertion to independent evidence. A registration recorded one hour before the interval starts with both receipts issued two hours after it starts still passes the current receipt requirement if release is days later. Someone reconstructing a backfilled ledger from receipts could not distinguish it from a genuine forecast. Use the conservative end of each receipt’s uncertainty interval and freeze the resulting class on admission. The M0 forecast gate must exercise that boundary.

```diff
-    pub lead: LeadClass,                 // computed: Forecast (recorded < horizon.0) or Nowcast (otherwise)
+    pub lead: LeadClass,                 // computed from the proven commit under INV-RET-06
```

```diff
-**INV-RET-06** (mining INV-008, extended). Every registration has `recorded` strictly before the earlier of the
-pinned `release_due` and actual first availability of its outcome, on its own axis (else 510). A `Forecast` also
-has `recorded` strictly before valid-time start. Compute `lead` at registration and recompute it from the pinned
-fields at scoring.
+**INV-RET-06** (mining INV-008, extended). For a public registration, the proven commit time is the latest of
+ledger `recorded` and the latest possible issuance times of both verified receipts over the same commitment.
+For a gym registration, use its sealed season-log position on that world's axis. The commit must precede both
+the pinned `release_due` and actual first availability of the outcome (else 510). Classify as `Forecast` only
+if the commit also strictly precedes valid-time start. An otherwise admissible registration is a `Nowcast`.
+Recompute at scoring from the same pinned evidence. In PO-RET-04 and G-M0-FORECAST plant a pre-start ledger time
+with one post-start receipt. It can score only as a nowcast and cannot count toward the forecast threshold.
```

## R4-cod_1-02 · Keep baseline-filled slots out of author calibration

**High · correctness.** Target `02_partII.md` §10.4, “An empty slot is an abstention.”

An agent abstaining on every slot can inherit the calibration of a good reference cast. The candidate-independent score denominator is valuable and must stay. The separate calibration path needs a participation predicate and an explicit denominator so abstention cannot satisfy FE-15 promotion. One policy-independent adverse treatment for missing entries would risk overstating actual miscalibration. Report missing entries as missing and require coverage of the registered classes or strata before author-specific calibration qualifies. Refer to §45.2 for the alarm threshold and minimum horizon.

```diff
-- An empty slot is an abstention. It is recorded, scored at the task's declared baseline forecast, and counted in the
-  denominator, so the denominator never depends on the candidate (DESIGN; DR-X3-13).
+- An empty slot is an abstention. The leaderboard scores it at the frozen baseline in the fixed-slot denominator
+  (DESIGN; DR-X3-13). Author calibration uses only the author's resolved, timely fills. Report eligible, resolved,
+  author-filled and baseline-filled counts by registered stratum in `CalibRecord`. Freeze a minimum fill fraction
+  per required stratum and the powered author-resolution minimum before the run. Withhold author calibration and
+  FE-15 step 3 until both are met. In G-RET-04 test an all-abstain entrant and an entrant filling only easy strata
+  against a calibrated honest control.
```

## R4-cod_1-03 · Separate the proper score from the bounded racing endpoint

**High · correctness.** Target `02_partII.md` §10.5, “log floored” and “bounded-score pairwise e-process.”

The hard floor makes the log score improper on the stated domain. With true binary event probability .01 and floor .05, expected loss goes from .03991 at the truthful forecast to .02996 at a forecast of zero probability. An unbounded Normal CRPS comparison also need not have a uniformly bounded loss difference when the two reported distributions can vary arbitrarily. At FS `819d36bd96`, `crates/fs-eproc/src/lib.rs:164–174,195–206,229–238` requires a finite declared paired-loss span and rejects out-of-support observations. Dropping rejected pairs would select the evidence post hoc.

```diff
-    pub rule: ScoringRule,               // Crps | Brier | LogFloored{p_min} | RankedProb | Interval{alpha}
+    pub rule: ScoringRule,               // Crps | Brier | LogPmf{partition, p_min} | RankedProb | Interval{alpha}
```

```diff
-| F5 flaring-night counts (FIRMS only; VIIRS Nightfire is licensed, App. I `SRC:GEO-07`) | log score (floored) | climatology |
+| F5 flaring-night counts (FIRMS only; VIIRS Nightfire is licensed, App. I `SRC:GEO-07`) | normalized log loss on the registered count partition | climatology |
```

```diff
-| F8 TCEQ event counts by unit class (**Internal** until OPEN-DATA-02) | log score (floored) of the count pmf | climatology |
+| F8 TCEQ event counts by unit class (**Internal** until OPEN-DATA-02) | normalized log loss on the registered count partition | climatology |
```

```diff
-| Binary: a unit trip within 30 days; an SRE granted; "within ±0.3 RON" | Brier; log floored | (p − o)²; −ln max(p_o, p_min) | reliability diagram |
-| Counts and ordered categories | log floored; ranked probability score | −ln max(f(y), p_min); Σ_k (F_k − O_k)² | expected vs observed by decile |
+| Binary: a unit trip within 30 days; an SRE granted; "within ±0.3 RON" | Brier | (p − o)² | reliability diagram |
+| Counts and ordered categories | normalized log loss or ranked probability score on the registered support | −ln f(y) for a normalized distribution, including any predeclared tail categories, or Σ_k (F_k − O_k)² | expected vs observed by decile |
```

```diff
-The floor `p_min` is a recorded design choice per family (mining §10.2). Models are raced with a bounded-score
-pairwise e-process, `fs_eproc::PairwiseRace` (`crates/fs-eproc/src/lib.rs:171`), consumed rather than re-implemented.
+If a bounded log endpoint is needed, register a finite outcome partition, including overflow, and require a
+normalized PMF with a predeclared positive minimum probability on every bin. Score that submitted PMF directly.
+Before using
+`fs_eproc::PairwiseRace` (`crates/fs-eproc/src/lib.rs:171`), pin a justified bound on the paired-loss difference
+and the support on which the conditional null holds. If either is unavailable or a loss violates the bound,
+retain the scores and mark the race unqualified. Never clip or discard individual losses to rescue a race.
```

## R4-cod_1-04 · Make the M4 calibration claim distinguish good and bad coverage

**High · correctness.** Target `02_partII.md` §10.6, “enough resolutions that a calibrated model passes with probability ≥ 0.9.”

§66.6’s coverage-only arm at 24 quarters accepts 18–21 hits. Even independent 80% coverage passes just 69.66% of the time. A 65%-coverage model passes 20.75% of the time, and a 90%-coverage model passes 42.83%. The weakness remains if “24” is counted in raw rows from the same quarter. Keep ADR-028’s mechanics exit, quarter floor and automatic promotion, while using an evidential acceptance rule and an operating-characteristic calculation for each promoted scope.

```diff
-enough resolutions that a calibrated model passes with probability ≥ 0.9. For promotion of agent decision classes the
+enough resolutions that a calibrated model passes with probability ≥ 0.9 at the registered support.
+For the prospective public claim in §66.6, 24 resolved quarters are the minimum opportunity to look. A family,
+version and lead class qualifies only when a registered sequential confidence interval for coverage is wholly
+inside [0.72, 0.88]. Declare the independent unit or quarter-cluster method and the planned operating characteristic
+at nominal 0.80 before observing coverage. Report the raw hits, quarter count and interval per scope. A repeated
+look uses the same sequential design. ADR-028's M4 mechanics exit, quarterly readout and named fallback still apply.
+For promotion of agent decision classes the
```

## R4-cod_1-05 · Specify what a translated two-phase PH calculation sums

**High · correctness.** Target `11_partVIII.md` §55.1, “H = Σ x_i h_i^ig(T) + H^R_PR − p·Σ x_i c_i.”

The displayed expression describes one phase and leaves the source of `H^R_PR` ambiguous. FrankenSim's translated state already includes the `−p·c` term (`819d36bd96`, `crates/fs-thermochem/src/eos/peng_robinson.rs:138–146,1153–1155,1220–1225`). Applying it again shifts propane enthalpy by another 14.2178 J/mol, roughly 322.4 J/kg at an in-domain 3 MPa. Using liquid enthalpy alone inside a two-phase PH solve gives the wrong energy target even if the inner PT calculation closes.

```diff
-- **PH flash (C019 PART, route b).** An outer bracketed 1-D solve on T over the PT flash, about 2× RR1's 300-line
-  estimate: H = Σ x_i h_i^ig(T) + H^R_PR − p·Σ x_i c_i (Péneloux term per `peng_robinson.rs:138-145`). h^ig from
+- **PH flash (C019 PART, route b).** Bracket T against total molar enthalpy. For PT vapour mole fraction β,
+  solve H = (1 − β)H_L(T,P,x) + βH_V(T,P,y), where each phase adds its composition-weighted ideal enthalpy to
+  the corresponding FS translated residual enthalpy. The FS residual already applies the Péneloux correction.
+  Convert a mass-specific target once using the feed molar mass. T-4 includes a nonzero-shift two-phase known
+  answer and a bad control applying the shift twice, plus the single-phase limits. h^ig from
```

## R4-cod_1-06 · Compare the native store and catalogue through a common inventory

**High · architecture.** Target `11_partVIII.md` §54.8, “the FS store-seal order, so the parity worker can compare.”

The two hashes have different preimages. FS `819d36bd96` `crates/fs-matdb-store/src/lib.rs:1169–1189` hashes length-framed ID, pack content hash and kind under its own domain. FORL's catalogue hashes full entries including rights, compiler data and consumers. Sorting both by the ID cannot establish equality. Consume the FS seal as issued. Compare the inventories and query results through their supported interfaces. This avoids implementing the FS format a second time.

```diff
-- **Digest rules (DESIGN).** The FS content hash binds bytes; the FORL source digest (BLAKE3 over the `forl-types`
-  canonical encoding, temperature unit included) binds meaning. The catalogue digest is BLAKE3 over entries sorted by
-  `pack_id` bytes, the FS store-seal order, so the parity worker can compare. At load each pack decodes through its
+- **Digest rules (DESIGN).** The FS content hash binds bytes; the FORL source digest (BLAKE3 over the `forl-types`
+  canonical encoding, temperature unit included) binds meaning. The catalogue digest binds all FORL entries sorted
+  by `pack_id`. PK-7 and W-1 record the native FS corpus seal separately. Compare the sorted, complete
+  (pack ID, kind, content hash) inventory from both sides and the pinned query answers. Bind both digests in the
+  parity receipt. Plant a missing pack and a same-ID changed pack. A FORL-only consumer-metadata change alters the
+  catalogue digest while preserving inventory parity. At load each pack decodes through its
```

```diff
-| PK-7 store parity: worker's sealed corpus and query answers equal `forl-matdb`'s | test-only | test-only |
+| PK-7 store parity: identical canonical pack inventory and pinned query results. Record the native seal and the catalogue digest separately | test-only | test-only |
```

```diff
-| W-1 store parity and coverage | Ingest and seal the same packs, then compare digest and query answers for PK-7. Run the bound use-case requests through `discover` for PK-9. Emit a digest-bound `CoverageReport` with Complete / Partial / Unavailable and named property and law gaps for the `state_query --kind material_gaps` view (Part VI §41.5) | M0–M1, test-only (DR-X2-6); re-run at each admitted FS rev | whole bundle |
+| W-1 store parity and coverage | Ingest and seal the same packs, then compare inventories and query answers for PK-7. Run the bound use-case requests through `discover` for PK-9. Emit a digest-bound `CoverageReport` with Complete / Partial / Unavailable and named property and law gaps for the `state_query --kind material_gaps` view (Part VI §41.5) | M0–M1, test-only (DR-X2-6); re-run at each admitted FS rev | whole bundle |
```

## R4-cod_1-07 · Bind thermo parameters to their evidence after lowering

**High · architecture.** Target `11_partVIII.md` §55.1, “the card's validity box becomes the component's admitted domain.”

The lowered pure and pair structures carry numerical values and a catalogue entry, while §54.3 and §54.6 allow uncertainty and constants to live outside compiler cards. A pack can be compiled and domain-compatible yet lack usable uncertainty for the selected parameter. Parity of kernel numbers does not prove INV-FLG-10 or enforce rights at consumption. Pin the actual parameter claims and retain the upstream query receipt for properties where FS emits one. This reuses FS's compiler and query receipts and expresses the missing evidence in FORL.

```diff
-- **Card adapter (G4 Down first; UA-FORL-20).** Read `critical_temperature`, `critical_pressure`, `acentric_factor`,
-  `molar_mass`, `peneloux_volume_shift` by name with dims checked (K, Pa, 1, kg/mol, m³/mol); the card's validity
-  box becomes the component's admitted domain (106 outside it). Parity: kitchen propane and n-butane cards (§53.6).
+- **Card adapter (G4 Down first; UA-FORL-20).** Read `critical_temperature`, `critical_pressure`, `acentric_factor`,
+  `molar_mass`, `peneloux_volume_shift` by name with dims checked (K, Pa, 1, kg/mol, m³/mol). Bind both lowered
+  parameter types to the exact entries and parameter claims, including any FORL uncertainty sidecar digest, and
+  retain a digest of each applicable FS property usage receipt. Verify rights and uncertainty before injection
+  and compose them into the flash claim. The intersection of parameter domains is the qualified domain
+  (106 outside it, 203 for unstated decision-input uncertainty). Extend kitchen parity with a missing sidecar
+  control that decodes successfully and refuses at decision use.
```

## R4-cod_1-08 · Prevent a zero-denominator production pack pass

**High · correctness.** Target `11_partVIII.md` §54.8, “100% of the redistribution-permitted `refining-v1` manifests compile.”

R2 correctly excluded E-3 denials from the compile rate. After the two rulings, a reviewer can still get a nominal “100%” by declaring every family excluded or supplying no manifests. Keep the compile fraction but distinguish it from demonstrated coverage. The exact denominators must be frozen before production compilation and be large enough to instantiate a consumer. This does not require packing any restricted data.

```diff
-The qualification report names cases and denominator. **G-M3-MATDB** (canonical §66 row; GATE-M3-MATDB alias): after OPEN-OWN-02 and
--04, 100% of the redistribution-permitted `refining-v1` manifests compile 2/2 with the pinned `xtask matdb-pack` (B5).
-Entries stopped before the compiler (E-3: 508/509) are listed by family and are outside the denominator. PK-1..PK-8
-re-run (FE-07); with either ruling missing, BD-248's scoped Pending applies. **Fallback:** retain only
+The qualification report names cases and denominators. **G-M3-MATDB** (canonical §66 row; GATE-M3-MATDB alias):
+after OPEN-OWN-02 and -04, freeze the planned family and first-consumer inventory and its eligible manifest subset.
+Require a nonempty eligible set and 100% of it compiling 2/2 with the pinned `xtask matdb-pack` (B5).
+Report E-3 exclusions outside the compile denominator, as well as planned, eligible, compiled and
+consumer-qualified counts per family. An empty eligible set is scoped Pending with its reason. A family claim
+requires PK-9 at its consumer phase. An omitted eligible manifest fails the report. PK-1..PK-8 re-run (FE-07);
+with either ruling missing, BD-248's scoped Pending applies. **Fallback:** retain only
```

## R4-cod_1-09 · Separate a changed decision from a corrected decision in BET-19

**High · correctness.** Target `01_part0_partI.md` §3, “no tested lane changes any ranking by M5.”

The spine’s literal falsifier leaves a hole. A $0.01/bbl flip in the wrong direction escapes “no ranking changes” and fails the claim’s > $0.25/bbl bar. One convenient case can also miss an entire unit class after a real test becomes available. Request a narrow amendment to spine §6’s BET-19 wording based on these counterexamples. The R2 oracle-availability rule, dates, per-unit admission and calibration-only fallback stay in place. The suite is a finite decision to scope delivery, with per-lane receipts.

```diff
-| BET-19 | Bottom-up earns authority: at least one L3 or MTHS lane passes per-unit admission, changing a crude-pair or mode ranking that the L1/L2 world gets wrong at > $0.25/bbl, confirmed on a frozen pair | At least one lane is tested against an admitted oracle on a frozen pair, and no tested lane changes any ranking by M5. If no lane was tested, record `Untested (oracle_unavailable)` in the owner packet with the missing piece and a named next readout (BD-266) | M4 | L3 stays calibration-only (ADR-019) | spine §6; BD-266 |
+| BET-19 | Bottom-up earns authority: at least one L3 or MTHS lane passes per-unit admission and corrects a frozen crude-pair or mode ranking against an admitted reference at > $0.25/bbl of crude charge | Freeze the unit/case list, reference direction and precision rule before the M4 readout. Pass on a qualifying correction. At M5 falsify on the completed test set if none qualifies. A sub-margin flip or a flip away from the oracle earns no credit. Record blocked cases as `Untested` with the missing prerequisite and next readout (BD-266). If the planned test set remains incomplete and no correction has qualified, record the overall claim as `Untested` and leave L3 calibration-only pending a test | M4 readout, M5 disposition | L3 stays calibration-only (ADR-019) | spine §6, clarification requested; BD-266 |
```

## R4-cod_1-10 · Give the speed target and the emergency fallback separate verdicts

**High · consistency.** Target `01_part0_partI.md` §3, BET-02, “< 30 after one optimization cycle.”

A production-world result of 150 meets neither the advertised 300 nor the < 30 kill predicate. A row reading it as a “bet pass” gives the wrong runtime claim and size budget. Conversely the slow fallback should still activate only at FE-03’s < 30 threshold. Record the Day-clock arm separately at its own denominator.

```diff
-| BET-02 | The end-to-end L1 world runs ≥ 300 hourly refinery-years per core-hour (G-SP-03a; interim planning budget 100) | < 30 after one optimization cycle; separately, G-SP-03b missed on the Day clock | M0 spike; M1 production-world readout (§66.4) | F-SPD scoped fallback; claims needing 300 stay unclaimed; a G-SP-03b miss cuts the fork budget | BET-SP-2; DR-X4-12; FE-03 |
+| BET-02 | The end-to-end L1 world runs ≥ 300 hourly refinery-years per core-hour (G-SP-03a; interim planning budget 100), with a separate Day-clock fork claim | G-SP-03a misses below 300 on the qualified production-world readout. Record G-SP-03b's Day-clock verdict separately | M0 spike; M1 production-world readout (§66.4) | Withhold rate-dependent claims on a miss. Invoke F-SPD only below 30 after one optimization cycle (FE-03). A G-SP-03b miss cuts the fork budget | BET-SP-2; DR-X4-12; FE-03 |
```

## R4-cod_1-11 · Put the existing standing-orders confidence rule in the canonical bet

**High · consistency.** Target `01_part0_partI.md` §3, BET-10, “Loss > MDE.”

The authoritative §3 row can be implemented as a point-estimate comparison. §35 already specifies a confidence-bound decision and an unresolved region. This edit brings that settlement to the home of the falsifiers. A loss of $0.02/bbl with an upper bound of $0.14 and margin of $0.10 must remain unresolved even when the token budget passes.

```diff
-| BET-10 | Standing orders with exception wakes lose less than the MDE against daily acting, at ≤ 15% of the tokens | Loss > MDE, or measured token ratio (wake cascades, bursts and tool payloads included) > 15% | M2 | KILL-GYM-ORDERS: daily acting stays the reference move (Ops seasons get daily wakes with a token-budget column, on smaller batteries); no token-efficiency claim | BET-B2-3; FE-19 |
+| BET-10 | Standing orders with exception wakes lose less than the MDE against daily acting, at ≤ 15% of the tokens | Under §35's paired seed-clustered study, falsify when the one-sided loss lower bound exceeds the frozen margin or the measured token ratio exceeds 15% (including cascades, bursts and tool payloads). Pass requires the upper bound strictly below the margin and the token bar. Otherwise record the economic result as unresolved | M2 | KILL-GYM-ORDERS: daily acting stays the reference move (Ops seasons get daily wakes with a token-budget column, on smaller batteries); no token-efficiency claim | BET-B2-3; FE-19 |
```

## R4-cod_1-12 · Make a cheap token win fail the 25% savings claim

**High · correctness.** Target `01_part0_partI.md` §3, BET-11, “GATE-SG-03 fails once.”

§41.11 names 25% while §66.4 and BD-204 say a token win within the accuracy margin. An organization that saves one token on all 40 tasks aces that sign test. At 40 independent non-tied pairs the one-sided 5% sign test rejects at ≥ 26 wins (actual α .04035, power .94556 at win probability .75). That proves nothing about a savings magnitude unless a win encodes the savings threshold. Freeze the comparison unit and treatment of failed attempts so the denominator is fixed. FE-29’s one-miss and two-miss rules remain.

```diff
-| BET-11 | The lifecycle, question-first surface cuts tokens-to-correct by ≥ 25% at non-inferior accuracy | GATE-SG-03 fails once | M1 | Fails twice: KILL-SG-Q, verbs-only surface | BET-SG-1; FE-29 |
+| BET-11 | The lifecycle, question-first surface cuts median paired tokens-to-correct by ≥ 25% at non-inferior accuracy | GATE-SG-03 fails once. Freeze the per-task token ratio, bounded treatment of incorrect or unfinished attempts, and the accuracy margin. Count a sign-test win only when the paired ratio is strictly below 0.75. Report the powered accuracy noninferiority verdict separately. A uniformly small token saving must fail the magnitude arm | M1 | Fails twice: KILL-SG-Q, verbs-only surface | BET-SG-1; FE-29 |
```

## R4-cod_1-13 · Label the W2 result by the levers the agents actually control

**High · correctness.** Target `01_part0_partI.md` §6.2 step 7, “the company cast's scored arm beats the integrated BL-LP cast.”

Round 3 correctly added both the powered active-lever arm and the fully agent-operated diagnostic arm. The opening and outcome still allow a reader to interpret a passing active-lever arm as proven improvement on all-lever autonomy. For example, reference policies can carry all capital and turnaround moves while a powered crude desk drives the measured lift. Keep both arms and the fresh mixed-cast confirmation rule. Put the evaluated policy and fallback activation mask on the score itself.

```diff
-7. **The outcome.** BET-20 passes if the company cast's scored arm beats the integrated BL-LP cast at the MDE under
-   step 5's requirement rules. The MDE, N and power are declared in the BET-20 `StudyDecl` from σ_paired measured in a
+7. **The outcome.** BET-20 passes if the company cast's scored arm beats the integrated BL-LP cast at the MDE under
+   step 5's requirement rules. Publish the result as W2 performance on the registered active levers. Bind the
+   agent and reference policy allocation by seat and lever to the score, including every substituted reference
+   policy. Report the all-agent diagnostic arm's verdict and point estimate in its own record. An all-lever
+   improvement claim requires a powered confirmation under that all-agent activation mask. The MDE, N and power
+   are declared in the BET-20 `StudyDecl` from σ_paired measured in a
```

## R4-cod_1-14 · Test whether public anchoring helps on the quantity it changes

**Medium · correctness.** Target `01_part0_partI.md` §3, BET-08, “Public anchoring changes gym rankings or planner–plant gaps.”

A large rank change can be created by a wrong site mapping or a misread capacity. It establishes sensitivity, which is what the synthetic twin test measures. A separate matched held-out metric is required before claiming predictive lift. The F10 readout was deliberately made nonblocking in R2 and remains so. A permuted-anchor control exposes a lookup that produces change without information.

```diff
-| BET-08 | Public anchoring changes gym rankings or planner–plant gaps relative to capacity-matched twins | Kendall τ ≥ 0.95 and gaps within the MDE | M1 | Anchoring is diligence-only | OPEN-1; DR-12 |
+| BET-08 | Public anchoring makes a decision-material difference relative to capacity-matched twins | Kendall τ ≥ 0.95 and gaps within the frozen MDE falsifies a material difference. Report the matched comparison as sensitivity. Claim directional predictive lift only for a registered held-out observable on which valid anchors beat both unanchored and permuted-anchor controls at declared precision. F10 remains a separate nonblocking public-aggregate readout (§10.3) | M1 sensitivity; later predictive readout when resolvable | Anchoring is diligence-only where the sensitivity claim fails; predictive lift stays unclaimed without its own evidence | OPEN-1; DR-12 |
```

## R4-cod_1-15 · Preserve fundable parity without promoting an imported assertion

**Medium · consistency.** Target `02_partII.md` §8.3, “Gate or promotion evidence.”

The generic row and GRD-RET-IMPORT bar an `Assertion` as a gate input. NS-13 and §12.8 expect a parity gate to compare a quarantined incumbent case with FORL's reproduction. A parity witness can confirm the two computations agree within tolerance while leaving the asserted outputs quarantined. Define a scoped comparator role so the implementation does not either bypass the guard or block the first pilot deliverable.

```diff
-| Gate or promotion evidence | the gate's registered claim kind (§65) | as the gate declares | as the gate declares | — | refuse-on-missing; `gate_eligible` computed |
+| Gate or promotion evidence | the gate's registered claim kind (§65). An incumbent `Assertion` may be read as a pinned comparator artifact in a parity-only receipt (§12.8) | as the gate declares | as the gate declares | apply the comparator's rights to the receipt | refuse-on-missing; `gate_eligible` computed. Parity leaves the original quarantined and cannot supply validity, calibration or efficacy evidence |
```

```diff
-| GRD-RET-IMPORT | No unreviewed `Assertion` used as a colour leaf, gate input or decisive A3/A4 input | Refuse (208, or 313 for imported text) |
+| GRD-RET-IMPORT | No unreviewed `Assertion` used as a colour leaf, as evidence for a substantive gate claim, or as a decisive A3/A4 input. Allow only the pinned parity comparator role in §8.3 | Refuse (208, or 313 for imported text) |
```

## R4-cod_1-16 · Make physical-period queries obey visibility at the close anchor

**Medium · correctness.** Target `02_partII.md` §9.3, “including results that arrived after the period.”

§9.1 explicitly permits a result to be recorded before its availability. The physical-period mode currently says “as known at the anchor” without requiring either the availability or reader test. A June result recorded before a July close but withheld pending QA until August should enter the next eligible anchored June view and must not change earlier close snapshots. This also keeps retrospective truth and visibility apart.

```diff
-- **`for_physical_period([t0, t1), anchor)`** serves period closes (Tieout §27), inventory accounting (Treasury §31) and
-  emissions inventories (§19). It groups records by `valid`, including results that arrived after the period, as known
-  at the anchor. This is how a late lab result moves into the right accounting month without leaking into the
-  decision that preceded it.
+- **`for_physical_period([t0, t1), anchor)`** serves period closes (Tieout §27), inventory accounting (Treasury §31)
+  and emissions inventories (§19). Group by `valid` using records and supersessions included in the anchor, whose
+  availability and vintage release are at or before the anchor's view time on the same axis and whose rights
+  admit the reader. A late result enters the correct physical period at the earliest eligible close or
+  restatement. G-RET-02 verifies that a recorded-but-withheld result remains absent before QA release, appears
+  after release and leaves the earlier close and as-of replay unchanged.
```

## R4-cod_1-17 · Correct the scored proposition for C126

**Medium · correctness.** Targets `01_part0_partI.md` §1.5, “≥ 70% of major vendors,” and `02_partII.md` §10.3, F9.

C126 is a probability of a conjunction over four named vendor groups, not a forecast that at least 70% of vendors ship. Under the current description 3/4 could resolve as success. The auditor reports “at least 70%” and distinguishes the separate commoditization proposition. Brier needs a numeric commitment, so preserve the stated belief as a historical bound and pin a point under the resolver before scoring. At p = .70, 3/4 qualifies as outcome 0 for C126 and scores .49; all four qualifies as outcome 1 and scores .09.

```diff
-are arriving (AVA; Plant Cognition; ≥ 70% of major vendors with LLM advisors by 2029 is a registered forecast, C126
-HYP). Q-001's "already answered" falsifier does not fire (C119 VER). "Not malformed" stays a HYPOTHESIS until
+are arriving (AVA; Plant Cognition). C126 (HYP) assigns at least 0.70 probability that all four named vendor groups
+ship a qualifying advisor by 2029-12-31. §10.3 specifies the scored event. Q-001's "already answered" falsifier does
+not fire on the audited search (C119 VER). "Not malformed" stays a HYPOTHESIS until
```

```diff
-| F9 long-horizon judgmental: C125 (whole-site L5 autonomy at a US or Canadian refinery by 2030-12-31, p = 0.10); C126 (vendor LLM advisors by 2029-12-31, ≥ 0.70) | Brier | pre-registered fixed probability with its stated reference class or expert protocol |
+| F9 long-horizon judgmental: C125 (whole-site L5 autonomy at a US or Canadian refinery by 2030-12-31, p = 0.10); C126 (all four of Emerson/AspenTech, Honeywell, AVEVA and Yokogawa/KBC release an LLM or agent advisor over planning, scheduling or APC by 2029-12-31). Freeze qualifying releases, vendor grouping and one point probability before scoring C126. The original claim is p ≥ 0.70 | Brier | pre-registered fixed probability with its stated reference class or expert protocol |
```

## R4-cod_1-18 · Give the public ledger kill a baseline that exists

**Medium · correctness.** Target `02_partII.md` §10.10, KILL-RET-LEDGER, “seasonal-naive … on every family.”

The table assigns persistence only to F3 and F4, climatology to F5/F8 and a fixed probability to F9. F9 may not resolve for years. The “all families after four quarters” test is undefined as written. Pre-register an eligible recurring family set and a primary baseline per family and lead class. Compare paired loss directly when the displayed relative skill has a zero denominator. A missing family is an explicit pending readout.

```diff
-| KILL-RET-LEDGER | After four resolved quarters, the archetype ensemble's skill against seasonal-naive is ≤ 0 on every family | The ledger continues as an agent-calibration benchmark; no claim that FORL's world models predict public aggregates |
+| KILL-RET-LEDGER | Before forecast registration, choose the recurring public aggregate families, lead classes and primary baselines from §10.3. At the four-quarter readout use matched losses, with a declared minimum denominator per segment. If every tested segment has mean entrant loss ≥ baseline loss and the registered set is complete, fire the kill. Report incomplete sets as pending with a next readout; one-off event questions do not enter this test | The ledger continues as an agent-calibration benchmark; no claim that FORL's world models predict public aggregates |
```

## R4-cod_1-19 · Bound “ledger-up” to auditable quantities

**Medium · clarity.** Target `01_part0_partI.md` title block, §0.4 and GOAL-02, “every reported quantity decomposes.”

The repeated invariant promises an integer elemental decomposition even for Brier scores, prices, forecast probabilities and a regulator's category. The C0 gates test elemental transfers, exact closure and declared derivations. Applying the universal claim literally would either block legitimate nonphysical outputs or turn the statement into a ceremonial pass.

```diff
-> honestly while they do it. Every quantity it reports decomposes into exact integer element-amount ledger entries.
+> honestly while they do it. Physical flows reconcile to exact integer element-amount ledger entries.
```

```diff
-2. Bottom-up means ledger-up: every reported quantity decomposes into exact integer element-amount entries over a
-   versioned, attributed 5 °C boiling basis, and mass and volume are derived views, never conserved columns (ADR-026).
+2. Bottom-up means ledger-up: physical transfers reconcile to exact integer element-amount entries over a
+   versioned, attributed 5 °C boiling basis. Mass and volume are derived views (ADR-026). Forecasts, prices and
+   other decision outputs carry their own typed evidence and provenance (§7).
```

```diff
-| GOAL-02 | Ledger-up conservation: every reported quantity decomposes into integer element-amount entries | C0 closure gates; the Rust 10⁵-step property test (ADR-026) | M0 |
+| GOAL-02 | Ledger-up conservation: physical transfers reconcile to integer element-amount entries; mass and volume views retain their derivation | C0 closure gates; the Rust 10⁵-step property test (ADR-026) | M0 |
```

## R4-cod_1-20 · Use the R200 charge basis and distinguish a shock from an annual loss

**Medium · correctness.** Target `01_part0_partI.md` §2.5–§2.6, “inventory and price lag ±$40–80M/yr” and “$0.30/bbl at 200 kb/d.”

One price shock has no annual denominator without a frequency or return model, as App. J.3 already explains. The §2.5 Gaussian illustration assumes an annual SD and can stay if its assumed units are distinguished from the shock. The gain conversion should use 70 MMbbl/yr at R200, yielding $21.0M/yr. $21.9M/yr uses 73 MMbbl at 365 days. The §2.3 audit-column copy for pool 9 also calls the shock annual.

```diff
-| 9 Inventory (mean) | 1.5–8 | 60–100% of VaS | C | monthly | Variance pool ±$40–80M/yr is separate (C066) |
+| 9 Inventory (mean) | 1.5–8 | 60–100% of VaS | C | monthly | Price shock sensitivity ±$40–80M per shock (C066; App. J.3) |
```

```diff
-inventory and price lag ±$40–80M/yr (4 MMbbl × $10–20/bbl); gross RIN obligation $311–942M/yr, of which wholesale
+inventory and price lag ±$40–80M per $10–20/bbl shock on 4 MMbbl (App. J.3); gross RIN obligation $311–942M/yr, of which wholesale
```

```diff
-Vendor-claimed site-level gains cluster at $0.25–0.50/bbl; $0.30/bbl at 200 kb/d is about $21.9M/yr (C130; C131
-PART). To rank agents on improvements of that order, the gym must resolve paired policy differences of **δ ≈ $0.1–0.3
+Vendor-claimed site-level gains cluster at $0.25–0.50/bbl (C131 PART). On R200's 70 MMbbl/yr charge basis,
+$0.30/bbl is $21.0M/yr ($21.9M/yr at 365 days of nameplate throughput, App. J.6).
+To rank agents on improvements of that order, the gym must resolve paired policy differences of **δ ≈ $0.1–0.3
```

## R4-cod_1-21 · Give the crude-card example an admissible publication and review path

**Medium · consistency.** Target `02_partII.md` §8.6, “Publishing it … also needs a Tier-A assay.”

The example’s netback and program terms both use the internal EIA-derived price path. Replacing just freight and the assay leaves the result internal under monotone rights and FE-09. A tariff substitution can change the numerical result along with the allowable use. §12.2 also distinguishes displaying the quarantined source in a research trace from letting it decide the card. Exercising both paths makes the attractive worked example consistent with the core guard.

```diff
-By NL-2 the card is `{Assertion}`; by NL-1 it has no colour; by LN-1 it is a world claim; by NL-7 it is internal. The
-card renders "P\* = $x/bbl (Assertion-limited: freight quote unreviewed; ArchetypeSimulated; not an observed site
-value)". `why` names the freight leaf as the class-limiting input and its cheapest upgrade: replace it with a published
-pipeline tariff (a reviewed source family, §12.7). The card's floor then rises to {`ModelledUncalibrated` (Y, N, λ),
-`Transferred{aoa}` (the assay)}. Publishing it (the public CVC product, §52) also needs a Tier-A assay (SRC:ASY-15 COA
-or the SPR assays) in place of the company library, because Tier C cannot be published (FE-09). The numbers do not change in any of these
-steps; what may be said about them does.
+By NL-2 the card is `{Assertion}`; by NL-1 it has no colour; by LN-1 it is a world claim; by NL-7 it is internal.
+The research trace may identify the quarantined freight quote. It cannot decide a ranked recommendation until
+admitted. `why` names the class-limiting leaf and its feasible upgrade: a published applicable pipeline tariff
+from a reviewed source family (§12.7). Recompute the affected terms and the floor after replacement.
+A publishable archetype CVC needs eligible replacements for both the Tier-C assay and every restricted or
+internal-only price input, including the price path inside program costs. Recompute provenance and rights from
+those leaves and apply §52.5. Substituting only the assay leaves this card internal.
```

## R4-cod_1-22 · Plant a sensitive witness for each live dependency

**Medium · correctness.** Target `01_part0_partI.md` §0.2, “perturbing each cited leaf by one unit moves the value and the state root.”

The literal condition fails valid cases. A one-unit change in an allowable product maximum will leave a nonbinding constraint and its optimum unchanged. Changing a cited historical source or switching an irrelevant dimension may change a receipt while correctly preserving the point answer. Both directions are useful. A failed equality on an irrelevant perturbation would conceal stale input wiring just as surely as ignoring a sensitive one.

```diff
-   Every scored value has a live-dependency proof: blanking or deleting each registered input refuses, and perturbing
-   each cited leaf by one unit moves the value and the state root (mining BD-338 pattern).
+   Every scored value has a live-dependency proof. Removing each required input refuses. For every decisive
+   numeric leaf, bind an in-domain known-answer perturbation that moves the relevant result or verdict and its
+   receipt. Use a binding-constraint witness when the case at hand is insensitive. Exercise optional inputs
+   through their declared fallback or sensitivity result. A declared inert perturbation preserves the relevant
+   result (mining BD-338 pattern).
```

```diff
-| Back-solved inputs | Live-dependency proofs (blank or delete → refuse; one-unit leaf perturbation → value and state root move); tolerance ratchet | §64 | G-VV gates |
+| Back-solved inputs | Live-dependency proofs with sensitive and inert controls (§0.2); tolerance ratchet | §64 | G-VV gates |
```

## R4-cod_1-23 · Keep the market retest band from inheriting an MX1 pass

**Medium · consistency.** Target `01_part0_partI.md` §3, BET-07, “Coverage < 85%; kill below 75%.”

Coverage of 81% is a genuine falsifier of the stated ≥85% threshold and falls above the §28.6 kill threshold. The current consequence defines only the terminal kill. A fresh implementer can therefore keep using a rejected model. Record the same preregistered readout band and route maintenance and retest without spending the final holdout again.

```diff
-| BET-07 | A Brent-anchored three-regime ECM covers held-out one-year crack ratios at ≥ 85% nominal-90 | Coverage < 85%; kill below 75% | M1 | Below 75%: KILL-MKT-01 (alias KILL-MKT-1), MX0 internal boards only | BET-B6-1; DR-X6-4 |
+| BET-07 | A Brent-anchored three-regime ECM covers held-out one-year crack ratios at ≥ 85% nominal-90 | Coverage < 85% on the declared family and held-out set. Print the interval-hit numerator, denominator and uncertainty | M1 | On a miss, withhold qualified MX1 claims for the affected families. At 75–<85%, refit and rerun on a fresh holdout. Below 75% after the regime amendment, apply KILL-MKT-01 (alias KILL-MKT-1), MX0 internal boards only (§28) | BET-B6-1; DR-X6-4 |
```

## Bet audit

The split BET-14 makes 21 bet rows. A numeric miss, a statistically unresolved comparison and a missing prerequisite should appear as different readouts. A powered test can still leave an interval straddling its decision boundary.

| Bet | What can actually defeat it | Review disposition |
|---|---|---|
| 01 | More than 10% material ranking reversals on the frozen, admitted oracle suite. An ineligible oracle stays untested | Keep R2's oracle-only slice and M3/M4 readout. The result applies to the tested units and margin |
| 02 | The same end-to-end hourly workload misses 300, or the separate Day-clock workload misses its fork budget | R4-cod_1-10 preserves the independent <30 fallback |
| 03 | Paired/unpaired variance reduction falls below 20× for the declared planning contrast | Keep the same contrast and seed granularity for both estimates. The 777× probe supplies no confirmation |
| 04 | No reconciling comparator halves loss inside the detection time on a certified identifiable class | Defeats the registered comparator claim for that class. If the eligible class or comparator roster is empty, record untested under §3 |
| 05 | Frozen median absolute gap <0.5 or >5 wt% with predeclared eligible cuts | Keep the distinction between the 1–3 wt% nominal target and the 0.5–5 wt% retain/refit band |
| 06 | Median or mean of the 365 admitted cold solves exceeds 100 ms | Keep FE-18. The 36.5 s aggregate condition is the mean arm |
| 07 | Held-out nominal-90 coverage misses 85% | R4-cod_1-23 supplies a consequence above the terminal kill |
| 08 | Matched twins differ too little on ranks and gaps under the frozen thresholds | R4-cod_1-14 limits the interpretation to sensitivity absent a directional prediction test |
| 09 | Spearman lift is ≤0 against the strongest required comparator on the held-out EIA-814 crude set under §52.2's eligibility and feed rules | Keep FE-33 and the Round 3 separate intermediate and domestic arms. A missing baseline is reported and cannot be silently dropped |
| 10 | Lower loss bound exceeds the margin or the token ratio exceeds 15% | R4-cod_1-11 aligns the canonical row with §35's unresolved region |
| 11 | Magnitude or accuracy arm of G-SG-03 misses once | R4-cod_1-12 makes the magnitude threshold operational. A second miss still invokes KILL-SG-Q |
| 12 | Each tested family invents a cause on G-SG-02 | Keep the program-level rule and the family-level detection/qualification records. No qualifying family means restraint is enforced through the typed path |
| 13 | Lower misattribution bound exceeds the frozen rate, or the powered organization ablation meets equivalence | Keep the R2 lower-bound choice and TOST. A straddling or unpowered interval is distinct from a pass |
| 14a | Across the owner-authorized FORL-ledger cohort no role-holder grants the class after six months of passing shadow | Keep the conditional G-WAR-05 path and explicit untested disposition under (a)/(d) |
| 14b | No actual grant on the authorized external-write lane after its passing shadow period | Keep the post-M2 pilot, owner/OT prerequisites and default ceilings |
| 15 | Qualifying escapes or mutant failures, no reproduced catch by M1 exit, or an independent audit demonstrating ceremony | Keep FE-20's outcome and evidence standard. Totals of closed beads provide no substitute |
| 16 | Zero catches of the two planted non-foil game loopholes, or any false INC0 on honest controls | Keep FE-11/20. The optional search arm stays measured on a miss |
| 17 | The frozen recognition probe clears 50% in a family, with chance control per G-VV-RGX-06 | Keep the consequence per model family. A non-detection supplies no real-world transfer evidence |
| 18 | More than 14 days deadlocked on M0/M1 blockers | Keep FE-29's separate >25% warning. The 15% staffing cap is independent of the kill |
| 19 | No decision-material correction after the planned admissible per-unit tests | R4-cod_1-09 closes the “small or wrong-direction flip” gap without using unavailable oracles as evidence |
| 20 | Two qualified battery versions fail the registered contrast or requirement acceptance | Keep the disjoint W2 dev pilot and fresh mixed-cast fallback. R4-cod_1-13 preserves the tested activation mask in the result |

## Recomputations and source boundaries

### Thesis, economics and power

| Check | Independent result |
|---|---|
| MOR audit count (§0.6, FE-12) | Parsed all 137 `MOR_CLAIMS.jsonl` rows. 68 VER + 61 PART + 5 HYP + 3 NM = 137. Auditor assignment counts in §0.6 sum to 35 + 33 + 36 + 33 = 137 |
| R200 charge, money and value ranges (§2.1–§2.3, J.1/J.4) | 200,000 × 350 = 70M bbl, or 95.89% of 365-day nameplate. Pools 1–9 sum to $105.5–353M VaS and $30.9–214M capturable. Optional pool 12 raises the VaS high to $363M. Applying 0.60/0.75 gives $63.30–264.75M VaS ($272.25M with pool 12) and $18.54–160.50M capturable. Divide before rounding for $0.26486–2.29286/bbl. The headline's $0.27 lower endpoint comes from rounding the annual value first. Under P02’s $420–840M EBITDA the unrounded corner ratios are 2.21–38.21%; under J.1’s $343–833M they are 2.23–46.79% |
| Clock allocation (§2.4, J.5) | Using J.5's 80:20 hourly/monthly split for energy and 20:80 for marketing, midpoints are $30.80M, $49.65M, $42.00M, or 25.15%, 40.55%, 34.30%. In 100,000 independent pool draws per law, Python seed 20261128 gave 14,618 uniform and 21,900 log-uniform draws with a majority. These are conditional sensitivity frequencies. Treating the whole marketing and energy pools as one-clock inputs would change the result |
| Overlapping pool footprints (J.2) | Molecule-chain pools 1+2+3+8 sum to $51–185M VaS. Asset-integrity pools 4+5+7 sum to $38–125M. Joint endpoints are 89/105.5 = 84.36% and 310/353 = 87.82%, and the midpoint share is 199.5/229.25 = 87.02% before optional pool 12 |
| RIN gross and scope (§2.3/§2.5, J.3) | 145–160 kb/d × 42 × 365 gives 2.22285–2.45280 billion gal. At 14–16% and $1.0–2.4/RIN, gross is $311.199–941.875M/yr, or $4.45–13.46 per charged barrel. At 350 days gross is $298.41–903.17M/yr. Pass-through 1.01 with SE .12 is a reported estimate, with unadjusted normal 95% interval .775–1.245. Site-specific transfer is [U] |
| Exposure and S30 (§2.5/§2.8) | A 4M-bbl position moved by $10–20/bbl has a $40–80M shock sensitivity. Integrating the 50-normal maximum gives 2.24907σ, or $89.96M at the toy $40M annual SD. S30: 12,000 × 350 × $10–25 = $42–105M/yr franchise premium. On 10.5M bbl crude charge, the assumed $8–50M is $0.762–4.762/bbl |
| Test power and blending (§2.6) | Two-sided normal z-sums 2.801585 and 3.857381 give sample-size multiplier 1.895734. $0.10 × 100 kb/d gives $10k/d, or $0.05/bbl crude at 200 kb/d if both rates use the same days. `(2.801585 × 4)^2 = 125.582` independent days. The stated autocorrelation factors give 0.68812–1.72030 dev years and 1.30449–3.26124 flagship years. These are sizing approximations, not paired season counts |
| Reliability, outage and timing (§2.6) | Compound-Poisson variance `4 × 5² × (1 + 1.5²) = 325` (million dollars squared per year). SD $18.028M and half to zero covariance between paired arms give toy 25.51–51.02 years per arm at $10M/yr MDE. This does not account for episode dependence. Timing value 70 kb/d × 40 d × $3–5/bbl = $8.4–14M. DR-X1-2's 64–159 quarters depends on the toy paired outage assumptions, including observed toy coupling .23–.38. This cannot be recomputed from “outage noise unpaired” alone [U] |
| Capital (§2.6) | At `γ=1/1.08` and `t=0..14`, δ=$462.21185M. The i.i.d. and AR(.7) covariance sums give SD $753.7716M/$1,583.1264M. Normal planning n=20.874–92.078 dev and 39.571–174.556 flagship. At K=100 AR(.7) MC SE is $158.3126M. With zero between-state SD normal n is 0.92078/1.74556. The between-state SD ceilings for normal n≤10 are $497.120M/$344.265M. Whole-season counts round up and need the actual §38 design. K×15=1,500 branch-years, or 15 core-hours per arm at 100 branch-years/core-hour if an arm requires its own branch; an uncached candidate/reference pair costs about 30 core-hours at that same assumed throughput |
| Speed and cold LP (§0.7, §2.6, §3) | 1,000 years per day single-threaded gives 86.4 s/year, or 9.863 ms per hourly step at 8,760 hours. 365×100 ms = 36.5 s. The measured end-to-end rate and variance are [U] |
| NS-12 and NS-13 (§6.2–§6.3, §35.8, §45.2) | Company campaign budgeting example 360×6.45M + 120×0.35M = 2.364B tokens under the stated four-year scenario. Exact zero-failure 95% upper limits `1−.05^(1/n)` give 4.9508% (n=59), .9969% (299), 4.8703% (60) and 2.9513% (100). These are independent-unit calculations, with the promotion contract separately requiring declared effective counts |

### Retain and Flange

| Check | Independent result |
|---|---|
| CVC netback and spot sensitivity (§8.6) | Confirmed the R3 settled arithmetic. $82.50/$86.10 minus $81.90/$85.70 yields $0.60/$0.40. At displayed $9.31 RVOcost, adding 0.70/0.85 of the cost yields $89.0170/$94.0135 and a light-sweet lead $1.1965 = 4.786δ. Netback advantage is $0.20 = 0.8δ for heavy sour. Inputs are TOY |
| CRPS (§10.5) | At outcome 89.5 and Normal forecasts (92,1.5²) and (90.5,1.2²), closed-form scores 1.713195 and .594904 pp against persistence 1.5 pp give skills −.14213 and +.60340 |
| Coverage e-process and PIT centring (§10.6/§10.7) | Log-gamma evaluation gives e(52,34)=3.32646, e(78,51)=12.31944 and e(79,51)=21.55902. The example's first crossing holds along the rounded cumulative path `k=round(.65n)`. A 65% true rate alone does not determine a crossing time. Numerical normal quadrature gives c₀=−.07484806. PIT bet validity is conditional on a correct predictive CDF on the registered information set. For discrete outcomes use randomized PIT or a registered discrete-score process |
| Surface operating characteristics (§3, §6 and §66.4) | Exact binomial tails for ≥36/40 at p=.95/.90/.80 are .95197/.62902/.07591. For ≥18/20 they are .92452/.67693/.20608 absent additional disqualification. For ≥26/32 at .90/.70 they are .96415/.11305. These figures for independent items do not include the no-invented-causes or accuracy noninferiority arms |
| VOI and time (§9, §11.7) | 02:00→10:00 is 8 h and 10:00→13:00 is 3 h. An i64 ns axis spans approximately ±292.27 years on a 365.25-day convention. Compatibility TOY: buy-now EV .450M; perfect information EV .765M and EVPI .315M. P(flag)=.1775, P(incompatible given flag)=.76056 and given clear=.018237. Test EV .69525M, EVSI .24525M before cost/delay. With lapse independent of result, q break-even .35275, net values .10620M at .2 and −.102375M at .5 |
| FrankenSim census at the historical pin (§53.1–§53.6) | Enumerated `819d36bd96` manifest paths with `git ls-tree` and read their TSV blobs with `git cat-file --batch`. All 991/991 flags read `permitted` (a statement about the manifests). 873 seed and 118 kitchen. Header counts v1/v3/v5/v6/v9 = 346/637/3/1/4. Material/constitutive/interface/species/NASA-9/contact source counts = 814/116/35/12/8/6. The cited constitutive compiler has 128 models per pack and 128 parameters / 32 axes **per model** (`xtask/src/matdb_pack/constitutive.rs:20–22,98–117`) |
| Flange units and shape (§54.2–§55.1) | Pseudo token length 87 B, model counts ceil(180/128)=2 and ceil(900/128)=8. The toy 100th zero-based bin has midpoint 452.5 °C = 725.65 K. 6 MPa exceeds the cited 5 MPa propane box. PR76 peak at ω′=2.856884, κ=2.57766859; the PR78 crossing is at ω≈1.762669. ω=.6/1/1.5 maps to .610071/1.071128/1.830798 (upper bound **about** 1.831). The remote CPU overhead ratios are 1.5–21.82× kernel cost using opposite endpoints of the stated 18–24 µs and 1.1–12 µs ranges |

Verified against documentary inputs and pinned source. Production throughput, current provider and source terms, external benchmark values, source availability, FS compiler/query execution, pilot adoption and decision uplift remain [U]. For the cross-part integration, keep §66's existing IDs and mirror the adopted predicates in their producers, notably BD-050/132 (registration and scoring), BD-100/248/327 (packs), BD-204 (surface A/B), BD-265/287 (calibration), BD-266 (BET-19) and BD-269 (BET-20). The §54.8 catalogue inventory also needs to agree with §62.4's manifest representation.
