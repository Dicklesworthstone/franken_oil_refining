# EDR close sweep: parts 01–11

Date: 2026-11-28. Brief: `reviews/SWEEP_BRIEF_EDR.md`, plus the coordinator's later message adding the EDR-F
follow-ups, the A10 phase ruling, G-GYM-05 at α = .01 and the tightened redesign rule.

**Scope.** Edits were made only in `plan_parts/01_part0_partI.md` … `11_partVIII.md`. I did not edit 12–15,
`gen_partXI/`, `PLAN_SPINE.md` or any checker script; 12, 13 and 15 were grepped read-only, to inform the lead
questions. No file was deleted and git was not used.

**Method.**
- Before the first edit, all eleven files were snapshotted to the session scratchpad (`sweep_edr/pre/`).
- Every edit was an exact-string replacement with an asserted match count of 1.
- Every changed number was recomputed with python3 and scipy.

**Size of the change.** 284 changed lines (diff lines, old plus new) across the eleven files. Headings are unchanged. Every
FACT/DESIGN/HYPOTHESIS/TARGET/TOY label survives. OPEN changes in three places:
- 08: one fewer, because the "G-SG-01 gym-arm design point is OPEN for the lead" bullet was retired by ruling 1;
- 03 and 10: more, from new OPEN-DATA-02 citations.

[U] rises by one in 10 (F17). Reviews are cited as `EDR <id>`; no bare `DR-` citation was added.

---

## 1. Cross-part follow-ups

**EDR-A**

| ID | Target | Status | What was done or found |
|---|---|---|---|
| F10 | 05 §20.13 code comment | already applied | It already read "forl-claim (K0; lead ruling on A03)" (EDR-B). Ruling 7 also aligned the alias comment at line 480 ("the canonical method id type (lead ruling; §60.3)"). |
| F11 | 05 §21.6 | already applied | The "**Damage states (DESIGN; EDR PH-15).**" paragraph and the `MechanismState` enum were present. |
| F12 | 03 §13.3; 04 | adapted | 03 §13.3 already read "§55.3 owns" (EDR-B). Following F12's note, I applied the same §55 → §55.3 change to every other `EnthalpyReference` citation (details below). |

F12's other citations:
- 03 §13.3 line 200 comment;
- 03 §13.15 table row "(§55.3, §13.3)";
- 03 §14.4 line 699 comment;
- 04 §16.2 `energy_ref` comment;
- 04 §17.3 "one `EnthalpyReference` per card (§55.3; EDR PH-04)";
- 04 §18.3 "the card's §55.3 `EnthalpyReference`";
- 04 §19.2 "conventions of the §55.3 `EnthalpyReference`";
- 04 §19.3 "declared §55.3 transform (ER-2)";
- 04 §19.11: "(§55.3; §13.3)" and both "[U … pinned in §55.3]".

**EDR-B**

| ID | Target | Status | What was done or found |
|---|---|---|---|
| A1 | 11 §54.2 R-ST-5 | applied | "Lumps (C4=, C5=, C8 aromatics, coke, FAME and RD; FAME and RD are two slots because FAME carries ester oxygen and RD does not, §14.3)". |
| A2 | 11 §54.2 table | applied | "C4=, C5=, C8 aromatics, coke, FAME, RD (six slots, §14.3)". |
| C1 | 07 §29.10 code | applied | `key: MethodObservableKey /* forl-claim, K0; lead ruling, §60.3 */`. |
| C2 | 07 §29.10 prose | adapted (ruling 7) | Now reads "(both in `forl-claim`, K0, by lead ruling, as is the value type `MethodObservable`; §60.3)". |
| C3 | 07 §32.9 code | applied | `bound: Option<CertifiedBound> /* §26.3; deterministic only, never an SAA interval (EDR PH-24) */`. |
| C4 | 07 §32.3 | applied | "the plan carries §26.2's …". The §32.8 failure row was changed to "§26.2 execution-projection certificate" for the same reason. |
| D1 | 08 §35.6 | applied | "minus the price and, for an experiment that perturbs operation, its lost production and operational risk (§24.7 step 7; EDR PH-10)". |
| D2 | 08 §38.2 code | applied | `entitlement: Digest32, // EDR C10: digest of §24.9's \`ComputeEntitlement\` (forl-gym-contract, K); a host never changes it`. |
| D3 | 08 §37.3 code | applied | "// against §26.2's planning terminal value (`TerminalBridge`, §26.3), reported on the row". |

**EDR-C**

| ID | Target | Status | What was done or found |
|---|---|---|---|
| F16 | 09 §44.8 Tag 50 row | applied | "every CME Globex order carries the ATS's Tag 50 (C098), and other venues their own protocol fields; every trading effect carries the common audit identity and firm-wide aggregation (§29.6); HA-ATS-OPERATOR row must be current". |
| F17 | 10 §48.4 `SRC:FED-01` | adapted | The FERC index page returned HTTP 403, so the notice could not be re-read. The row now gives "multiplier 1.014290 … at the six decimals of FERC's index page (EDR CD-22; §29.4); the notice's seventh digit (1.0142904, RM93-11-000) is [U] until it is re-read". Check (python3): 262.8/257.7 − 0.0055 = 1.0142905. The seventh digit cannot be derived, because the PPI inputs are rounded to 0.1. |
| F18 | 01 §6.3 NS-13 path item 6 | applied | "Trading effects carry a common audit identity, venue fields such as CME Tag 50 where that venue's protocol applies, and firm-wide position aggregation (C098 VER; §29.6)." |
| F19 | 06 §26.2 | already applied | EDR-B had already added the filtration and execution-projection bullets. |

**EDR-D**

| ID | Target | Status | What was done or found |
|---|---|---|---|
| F19 | 06 §24.9 | already applied | The compute entitlement sentence was present. |
| F20 | 06 §26.2 | already applied | The feasible-continuation terminal model (`TerminalBridge`) was present. |
| F21 | 06 §25.6 | already applied | The `SamplingLawReceipt` (§38.6) / `LawKind` bullet was present. |
| F22 | 07 §31.5 | applied | Added "the CVaR budget evaluated ex ante on the position under the declared law with a `TailRiskContract` one-sided bound (§37.7; EDR GA-19)". See the note below. |

F22 note: it was absent before this sweep. The brief's phrase "EDR-E reports F22 … as applied" refers to EDR-E's own F22 (gen_partXI OPEN-DEL-01), not EDR-D F22.

**EDR-E**

| ID | Target | Status | What was done or found |
|---|---|---|---|
| A1 | 02 §10 verdict table, "Promotion calibration" row (the follow-up calls it "§2 table") | adapted (ruling 2) | The follow-up's ±5-point text was replaced by ruling 2's numbers (below). |
| A2 | 02 §10.6 | adapted (ruling 2) | The default margin is explained the same way (below). Lines were reflowed. |
| A3 | 01 §6.3 FE-15 summary (item 5) | adapted (ruling 4) | The figures were reworded for ruling 4's attempt budget (below). |
| B1 | 05 §23.9 | already applied | Verified: "n_T = 80 for SEV1 or 408 for SEV2 at K_max = 3". |
| B2 | 05 §22 | already applied | Verified: the single-attempt wording is present. |
| B3 | 03 §15.9 Statistic row | already applied | Verified. |
| B4 | 06 §27.7 | already applied | Verified: the `GapCause` / `InterventionModel` (§42.6) wording is present. |
| C1 | 07 §28 rights rows | already applied | Verified: fitting needs an affirmative `UseGrant` with `Fit` (§49.3). |

EDR-E A1, A2 and A3 in detail:
- **A1 (02 §10, Promotion calibration row).**
  - The default margin is ±8 points around nominal-80 coverage, [0.72, 0.88] as in ADR-028, tested by a 90% Clopper–Pearson TOST.
  - At n ≈ 300, P = 0.917 for a calibrated forecaster and 0.039 at the 0.72 edge. That figure is an acceptance probability, not positive evidence by itself.
  - A class declaring ±5 points needs 750 per stratum (P = 0.914). Cross-references: §45.10; lead ruling.
- **A2 (02 §10.6).**
  - Same figures: ±8 at 300 gives 0.917 and 0.039; ±5 needs 750 (0.914), and 300 gives only 0.385.
  - The public ADR-028 claim keeps its own 95% interval.
  - The n = 30 / 44.1% history is kept.
- **A3 (01 §6.3 FE-15 summary).**
  - Now reads: "59 for SEV1, 299 for SEV2 for a single attempt with independent units, 80 and 408 at the default three-attempt budget K_max = 3, which the owner can adjust through the `AttemptLedger`, §45.10".
  - `n_req` was renamed `n_T`.

**EDR-F**

| ID | Target | Status | What was done or found |
|---|---|---|---|
| X1 | 03 §14.10 | applied | "`Extensive{by: Mass\|Moles\|Energy}`, `StdVolume{shrinkage: ShrinkageCardId}` (the one canonical `Additivity` enum, §57.4; EDR C07)". |
| X2 | 10 §52.6 | applied | Appended "BD-352 builds the M0 product views (ruling 27), and BD-375 records the P0 rights determinations for `ST-01`, `ST-02`, `ST-11`, `ST-25` and `ASY-12` (OPEN-DATA-02; FE-37)." |
| X3 | 09 §45.11 item 7 | adapted (A10 ruling) | Now "Phase. Two arms" (details below). |
| X4 | 08 §35.9 G-SG-01 M1 row | applied (ruling 1) | 40 gym tasks, ≥ 36 correct, 0 hard violations, 0 out-of-class reads (FE-03; lead ruling). |
| X5 | 08 §38.9 OC table | applied (ruling 1) | ≥ 36 of 40: .95 → 0.952, .99 → 1.000; .90 → 0.629, .80 → 0.076. |
| X6 | 08 §38.9 OPEN bullet | applied (ruling 1) | Replaced by "**G-SG-01's gym arm (lead ruling).**" with the OC and the old 18/20 → 0.206 note. |

X3's two arms:
- The gym-lane arm (G-XT-10, producer BD-367) is pilot-independent. It runs on the shared M2 branch with `forl-warrantd` dormant and is observed at the M2 exit, never blocking it (FE-04).
- The real-lane deployment arm is M2-PILOT, conditional on a signed pilot (§70.6).
- 01 §0.8 ADR-029 was aligned to match.

**Totals:** 34 follow-ups.

| Status | Count | Follow-ups |
|---|---|---|
| Applied | 16 | EDR-B A1, A2, C1, C3, C4, D1–D3; EDR-C F16, F18; EDR-D F22; EDR-F X1, X2, X4–X6 |
| Already applied | 11 | EDR-A F10, F11; EDR-C F19; EDR-D F19–F21; EDR-E B1–B4, C1 |
| Adapted | 7 | EDR-A F12; EDR-B C2; EDR-C F17; EDR-E A1–A3; EDR-F X3 |

---

## 2. Lead rulings

### Ruling 1: G-SG-01 gym arm is ≥ 36 of 40

Sections changed:
- 08 §34.3: the nesting text now gives the ≥ 36 of 40 design, P(pass) 0.952 / 0.629 / 0.076 (§38.9).
- 08 §35.9: the M1 gate row (X4).
- 08 §38.9: the OC row (X5) and the bullet replacing the OPEN item (X6).
- 08 §39.4: the curriculum row C0 "(≥ 36 of 40 correct, §38.9)".
- 09 §41.11: the G-SG-01 row (gym arm 40 / ≥ 36; the old 18/20 passed an 80% agent with P = 0.206).
- 09 §45.10: the OC row.
- 01 §5.1: GOAL-07.

Kept as historical: the 09 notes block, line 2377 ("gym 20 tasks >= 18").

### Ruling 2: default calibration margin is ±8 points with a 90% CP TOST

Sections changed:
- 02 §10: the verdict table row (EDR-E A1).
- 02 §10.6 (EDR-E A2).
- 09 §45.2: the step-3 cell.
- 09 §45.3: added the planning-size sentence.
- 09 §45.10: a new "Default margin" bullet; the worked-OC block became a six-row table (below); the step-3 OC row was split into "default margin" (0.917; 0.039 / 0.049) and "declared ±5" (0.914; ≤ 0.045).

| Margin | n | P(pass) at 0.80 | P(pass) at an edge |
|---|---|---|---|
| ±8 | 200 | 0.745 | ≤ 0.047 |
| ±8 | 300 | 0.917 | 0.039 at 0.72, 0.049 at 0.88 |
| ±8 | 400 | 0.975 | ≤ 0.042 |
| ±5 | 300 | 0.385 | ≤ 0.045 |
| ±5 | 600 | 0.830 | ≤ 0.048 |
| ±5 | 750 | 0.914 | ≤ 0.045 |

Every place says that n ≈ 300 is the probability of accepting a calibrated forecaster, not positive evidence by
itself. EDR-E's 0.915 was a rounding slip: 0.91446 rounds to 0.914.

### Ruling 3: promotion step 2 is a one-sided 90% upper bound

Sections changed (09 only):
- §45.2 step 2: "the upper end of a two-sided 80% interval, i.e. a one-sided 90% upper bound (α₂ = 0.10; lead ruling at EDR close; EDR GA-03)". The "pending the lead" text is gone.
- §45.2 intersection–union paragraph: "step 2 at α₂ = 0.10 … and no stronger joint assurance is claimed".

### Ruling 4: K_max = 3 by default, adjustable through the `AttemptLedger`

Sections changed:
- 09 §45.2: the step-1 cell.
- 09 §45.10: new "*Attempt budget.*" bullet (80 / 408 at K_max = 3; 59 / 299 only for a single attempt).
- 01 §6.3: EDR-E A3.

### Ruling 5: P0 rights determination (BD-375)

Sections changed in 10:
- §49.3 rule 2: a new sub-bullet covering:
  - the five rows `ST-01`, `-02`, `-11`, `-25` and `ASY-12`;
  - the WK0 bead BD-375;
  - a `UseGrant`, or a statutory basis under 17 U.S.C. §105 (`GrantBasis::PublicDomain`);
  - WK0 archival unaffected;
  - M0 consumers use the declared fallback.
- §49.8: the ASY-12 cell.
- §49.10: the WK0 row.
- §52.6: X2.

For consistency, the ASY-12 rows in 03 §15.3, 10 §48.13 and 11 §54.4 now wait for BD-375 (see §3).

### Ruling 6: θ_lube and θ_asphalt preregistered by digest

Section changed: 10 §51.4. The thresholds are preregistered by digest in the archetype-compiler bead, from the public
capacity distribution, before any fit. Until then the `CapabilityVector` is reported raw with no class label: no
primary class or derived tag, and no consumer conditions on one.

### Ruling 7: type and crate names

Sections changed:
- 05 §20.13: the line-480 comment.
- 03 §14.10: line 992 ("the canonical method id type by lead ruling").
- 03 §13.14: `SamplingLawReceipt` "(home §38.6)".
- 06 §25.1: the `SimDurationNs` comment (alias `DurationNs`, an axis-neutral span).
- 06 §26.3: `InfoKey` and `InfoFiltrationId` are in K0 `forl-claim`; the "proposed" and lead-question wording is removed.
- 07 §32.3: the same.
- 07 §29.10: C2.
- 08 §38.2: D2.
- 08 §38.1 verdict table: the compute entitlement row now names §24.9's `ComputeEntitlement`.
- 01 §0.8 ADR-029: `TestMethodId` and `MethodObservable` are in `forl-claim` (K0), produced by `forl-lab` and consumed as data; `forl-contract` never imports `forl-lab`.

Already consistent: the codenames in 01 §0.5 (Gantry, Sightglass, Retain, Revamp).

### Ruling 8: refusal subcase 933 `execution_projection_missing`

Sections changed:
- 06 §26.2.
- 06 §26.12: the failure table and the 933 row.
- 07 §32.3.

### Ruling 9: A11 owners

Sections changed:
- 07 §29.10: `forl-world` consumes A11 as the sealed-world customer response and is not an owner.
- 01 §0.8 ADR-029: A11 → `forl-contract` + `forl-lab`.

### Ruling 10: CD-11 cycle check runs in the M2 market kernel

Sections changed in 07:
- §28.5 (28.12): G is built from M2 over the declared storage and transport capacities and quotes; A04 (M3) later generalizes it.
- §29.9: items 3 and 7.

### Ruling 11: battery utility and latency by scope

Sections changed in 08:
- §37.8: "Scope by battery". Narrow-operations batteries such as W1 Planning use a pre-tax `OperatingCash` subset. Company and capital batteries always use `OwnerValue`.
- §35.5: every season kind, Company included, declares its latency model. From M2 that is a `DecisionServiceModel`, with L ≡ 0 explicit for a zero-latency battery. At M1 the manifest records L ≡ 0 explicitly. A zero-latency default is never implied.
- §35.12: the M2 phase row.

### Ruling 12: ORC-18

Already consistent in 11 §54.7 and §55. I added a pointer to the §54.7 "Oracle gating" bullet: "ORC-18 then stays `SourceVerified` through M1 and is `Executable` only at the M2 arm".

### Ruling 13: G-XT-nn belongs to track Ann

Section changed: 01 §0.3. Every G-XT reference in 01–11 matches its track. The 09 notes-block "lead question" (line 2467) is kept as historical.

### Ruling 14: FX-EDR-04 is the alternating construction

Section changed: 09 §45.10. The construction now uses Z₁ and Z₂ (odd and even decisions), with correlation 0 and P = 0.9604. It notes that a half-block version has lag-1 correlation ≈ 297/298 ≈ 0.997. 08 §37.7 (line 1334) was already alternating.

### A10 ruling (coordinator): two arms

Sections changed: 09 §45.11 item 7 (X3) and 01 §0.8 ADR-029.

### G-GYM-05 at α = .01 (coordinator)

Sections changed in 08:
- §38.6 "Other α": R = 1,200 campaigns, pass iff ≤ 15 false promotions; the CP upper bound is 0.01918 at 15 and 0.02018 at 16.
- §38.9 row: P(pass) 0.846 at .01 and 0.033 at .02. The row notes that 400 campaigns gave 0.432 / 0.041 and 1,000 give 0.793 / 0.038.

### Redesign rule (coordinator)

The rule now reads: a gate is redesigned if P(pass) > 0.10 at p_bad or < 0.80 at p_good, unless its row declares an exception with a reason.

Sections changed in 08:
- §38.9 intro: the rule (canonical §66.1). It was the only statement of the rule in 01–11.
- §37.8 and §38.9 FOIL-7 row: at α .01 the rule gives 0.660, below the floor, so an α .01 run sizes up. 41 seeds give SE $2.50M and P(pass) 0.809.

Two 09 rows violate the new rule. They are left for the lead (Q1).

---

## 3. Surviving-contradiction sweep (01–11)

| Proposition | Hits (file: line, current) | Resolution |
|---|---|---|
| "world defect" for a predictable price process | 01: 831, 834, 1026; 07: 55, 178; 08: 1367, 1410, 1413, 1497 | **Kept.** Each defines a world defect as an executable arbitrage the world fails to price, or leaked information. Predictable drift is called legitimate. 08:1367 is the marked superseded-premise note (EDR PH-18). |
| "outside skill" / "is not skill" deleting value | 0 hits; 03:338 "never scored as agent skill" | **Kept.** 03:338 concerns `by_design_unidentifiable` effects (identifiability), not exposure. |
| "variance pool" | 01:792; 08:1368, 1436 | **Kept.** 01:792 is an attribution column (inventory price-shock sensitivity), not subtracted from the score. 08:1368 is the superseded premise. 08:1436 restates the category error. |
| `mean_pool_delta` as the ranked score | 01:846; 08: 1513, 1604, 2277, 2497; 09:330 | **Kept.** Each hit is only the former alias of MNS_raw / `MarketNeutralSkill` (retired as a ranking). |
| "clean streak" as qualification | 01:1178; 05:1485; 09:1621 | **Kept.** All are prohibitions ("no restart until a clean streak appears"; "selecting a clean streak … is not"). |
| "restart rule" | 09: 1657–1660 | **Kept.** The rule is marked withdrawn (P(299 clean) = 0.40724 at 0.3%). |
| `n_eff` / ESS in a zero-failure formula | 02: 1069–1079; 09: 1781–1782, 1956; ESS hits in 03, 05, 06, 08 | **Kept.** 02 is a labelled planning design effect for a hit-count band ("not the analysis"). 09:1781 is a labelled planning comparison of DR-X5-7's old formula. 09:1956 withdraws the lag-1 ESS. The other ESS hits are importance-sampling diagnostics, never in a zero-failure bound. |
| "imports ≤ runs" / imports as charge | 10: 1418, 1579, 1660 | **Kept.** These are the removal statement, FX-EDR-05's worked case and the failure row naming the old error. |
| period end + max publication lag as a vintage | 10: 828, ~836, ~875 | **Kept.** 828 states the correct rule. ~836 is the superseded leak example. ~875 is FX-EDR-17. |
| `TierCInternalCalibrationOnly` as a permission to fit (ASY-01..03) | 03 §15.3 line 1255 "internal fits; never packed" | **Fixed.** Now "internal fits only under a `UseGrant` with `Fit` (§49.3; FE-37); never packed". |
| same (crudemonitor) | 03 §15.3 line 1256 "lot-variability fits, internal" | **Fixed.** Now "… only under a `UseGrant` with `Fit` for a non-commercial purpose (§49.3; FE-37)". |
| same (Tier C row) | 11 §54.4 line 348 "internal fits; never packed" | **Fixed.** Same qualifier. |
| same (crudemonitor) | 10 §48.13 line 312 "Layer B variability calibration" | **Fixed.** Now "… only under a non-commercial `UseGrant` with `Fit` (§49.3)". |
| ASY-12 fitted or shipped before its rights determination (ruling 5 consistency) | 03 §15.3 line 1250; 10 §48.13 line 305; 11 §54.4 line 347 | **Fixed.** Each is now gated on BD-375's P0 rights determination (§49.3). |
| `TierCInternalCalibrationOnly`, other hits | 02: 330, 443; 07: 117, 133; 10: 310, 429, 543, 587, 635, 706; 11:336; 10:2599 (notes) | **Kept.** All say "output restriction" and require a `UseGrant` with `Fit`. 10:2599 is a historical note. |
| "defined species … conserved" | 02 §7.3 line 148: "the conserved columns are element and species amounts" | **Fixed.** Now "The conserved columns are element amounts; defined-species amounts are exact balance columns that change only through admitted reaction extents, Δn = Nξ (ADR-026 as amended by FE-35; FE-01; §13.3)". |
| same, other hits | 01: 507, 511; 03: 16, 46, 69, 73, 610, 1093; 04:20; 05:65; 06: 1263, 1296 | **Kept.** 01:511 quotes the rejected wording. The rest state "balanced, not conserved". |
| f64 quotas in apportionment | 03: 161, 547, 832, 1021, 1045, 1093–1095 | **Kept.** 547 describes the failure (EDR PH-01). 832 is the planted FX-EDR-02 defect. 161 and 1021 say "never f64 quotas". 1045 canonicalizes the f64 split to an integer weight before §14.13's rule. 1093 lists the replaced propositions. |
| +10 pricing differential | 07 §29.3 line 686 | **Kept.** This is FX-EDR-01's worked example quoting the old rule's wrong answer (+10, invoice 110). (29.2) carries the corrected sign. |
| probability > 1 from a rate | 05 §21: 744, 754 | **Kept.** 744 is the RBI FACT, immediately typed as `FailureFrequency` by the PH-14 bullet. 754 quotes "probability 2" as a type error (FX-EDR-10). |
| 3-2-1 crack per bundle | 07 §28: 59, 65, 87, 91; 10: 1518, 1522, 1630 | **Kept.** (28.11) gives C321 in $/bbl of crude input and names the "$96 per bbl" error. The 10 hits concern specialty-site scoring, not units. |
| "forced" losses without an `AvoidabilityWitness` | 01:1127; 08: 969, 1274–1318, 1637, 2155, 2404 | **Kept.** Every hit requires an `Unavoidable` witness; a current certificate alone is `ForcedAtCurrentState`. The other "forced" hits are unrelated: 07:389 flat-out operation, 07:579, 07:1665 forced sale, 05:513/516 CCR. |
| Good–Turing over CSB as a probability | 02:1336 | **Kept.** It is a corpus-discovery statistic only and never enters ε_ref or any failure probability. |
| CSB used as a base rate (related, FE-40; EDR C02) | 10 §48.1 line 41; §48.5 line 143; §48.16 line 367; §48.18 line 414 | **Fixed.** CSB is now "for mechanisms and challenge generation only, never an occurrence rate/denominator". The other base-rate sources carry exposure denominators. 02:1359 and 05: 811, 977, 1010 were already correct. |

**Totals:** 7 rows fixed, covering 12 locations. 17 rows kept, each with its reason above.

---

## 4. Check outputs

**`python3 assemble.py --check-only`** (from `plan_parts/`, after the last edit):

```
sections found 72; missing []; duplicates []; out-of-order []
appendices ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L']; missing []
parts ['# PART 0', '# PART I', ..., '# PART XI']
total lines 25840, bytes 2772430
```

**Coverage checker** (`check_edr_coverage.py . ../reviews`):

```
findings+tracks 105, fixtures 20, track gates 12; missing from plan: 0 []
```

Missing count: **0** (baseline 0).

**Table integrity**

Before and after counts of lines beginning with `|`, and of table lines not ending in `|`:

| File | Table lines | Not `|`-terminated | Changed lines |
|---|---|---|---|
| 01 | 280 → 280 | 0 → 0 | 20 |
| 02 | 292 → 292 | 1 → 1 | 15 |
| 03 | 242 → 242 | 0 → 0 | 18 |
| 04 | 104 → 104 | 0 → 0 | 16 |
| 05 | 260 → 260 | 2 → 2 | 2 |
| 06 | 263 → 263 | 0 → 0 | 15 |
| 07 | 271 → 271 | 3 → 3 | 31 |
| 08 | 492 → 492 | 1 → 1 | 57 |
| 09 | 524 → 528 | 0 → 0 | 68 |
| 10 | 755 → 755 | 1 → 1 | 31 |
| 11 | 131 → 131 | 1 → 1 | 11 |

The +4 in 09 is intended: the §45.10 worked-OC table grew from 3 to 6 rows, and the step-3 OC row was split in two.

**Recomputations** (python3, scipy):

| Quantity | Result |
|---|---|
| G-SG-01, ≥ 36/40 | 0.9520 (p = .95), 0.6290 (.90), 0.0759 (.80) |
| G-SG-01, old ≥ 18/20 | 0.9245, 0.6769, 0.2061 |
| TOST ±8 | n = 200: 0.7450 (edges 0.0468 / 0.0364); n = 300: accept 230–254, 0.9172 (0.0395 / 0.0493); n = 400: 0.9745 (0.0406 / 0.0416) |
| TOST ±5 | n = 300: 0.3848; n = 600: 0.8302; n = 750: accept 583–620, 0.9145 (0.0445 / 0.0431) |
| Smallest n with P ≥ 0.90 | 278 at ±8; 710 at ±5 |
| n_T = ⌈ln(0.05/K)/ln(1 − p)⌉ at K = 1/3/5/10 | p = 5%: 59/80/90/104; p = 1%: 299/408/459/528 |
| FX-EDR-04 | (0.98)² = 0.9604 against 0.98²⁹⁹ = 0.00238; half-block lag-1 = 297/298 = 0.9966 |
| G-GYM-05, CP upper ≤ 0.02 | R = 400: ≤ 3, 0.4325 / 0.0410; R = 1,000: ≤ 12, 0.7925 / 0.0376; R = 1,200: ≤ 15, 0.8455 / 0.0331 (CP 0.01918 at 15, 0.02018 at 16) |
| FOIL-7 | SE $2.92M, ε = $8M: 0.8632 (α .05), 0.6603 (α .01). 41 seeds: SE = 2.92·√(30/41) = $2.498M, P(pass) at α .01 = 0.8088 |
| G-SG-02 (p_good .90, p_bad .70) | ≥ 26/32: 0.9642 / 0.1131; ≥ 27/32: 0.9056 / 0.0510 |
| G-SG-04 (p_good .98, p_bad .90) | ≥ 57/60: 0.9678 / 0.1374; ≥ 58/60: 0.8813 / 0.0530 |

---

## 5. Lead questions

1. **G-SG-02 and G-SG-04 fail the new redesign rule.**
   - Their 09 §41.11 rows, their 09 §45.10 OC rows and their canonical §66 rows (13) give P(pass) above 0.10 at p_bad: G-SG-02 ≥ 26/32 gives 0.113 at 0.70, and G-SG-04 ≥ 57/60 gives 0.137 at 0.90. Neither row declares an exception.
   - Minimal fixes keeping the task counts: ≥ 27 of 32 (0.906 / 0.051) and ≥ 58 of 60 (0.881 / 0.053).
   - I left 09 unchanged, so the mirror stays equal to 13 until the lead decides.
2. **Ruling 6 was read literally.** Before the θ digest exists there is no class label at all (no primary class and no derived tag). Please confirm a raw-only `CapabilityVector` is intended.
3. **F17.** The FERC notice is still unread (HTTP 403). Its seventh digit (1.0142904) is [U] in 10 §48.4. The 12–15 mirrors, if any, should match.
4. **Calibration rounding.** EDR-E's 0.915 for ±5 at n = 750 is 0.914 (0.91446). 12, 13 and 15 have no 0.915 in this sense (only the unrelated 0.915/0.593 probe), but any gen or §66 text quoting the ±5 row should use 0.914.
5. **FOIL-7 at α .01.** Under the redesign rule I added that an α .01 run sizes up to 41 seeds (P(pass) 0.809). Please confirm, and mirror it in §66 if wanted.
6. **M1 latency.** In 08 §35.5, "every season kind declares its latency model" is phased: an explicit L ≡ 0 manifest record at M1, and a `DecisionServiceModel` from M2 (matching §35.12's M2 row). Please confirm.
