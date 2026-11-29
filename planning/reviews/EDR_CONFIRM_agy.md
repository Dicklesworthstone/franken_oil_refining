# EDR Confirmation Review (`agy`, fresh eyes, read-only)

Date: 2026-11-28. Brief: `planning/reviews/REVIEW_BRIEF_EDR_CONFIRM.md`.
Inputs audited: `planning/PLAN_SPINE.md` (FE-34..41, ADR-029), `planning/reviews/INTEGRATOR_BRIEF_DR.md` (EDR-1..15), `planning/reviews/EDR_SWEEP_01_11.md`, `planning/plan_parts/LEAD_INTEGRATION_LOG.md` (EDR rows), `planning/reviews/DR_GPT_DEEP_REVIEW.md` (preserve list), all fifteen part files `planning/plan_parts/01_part0_partI.md` … `15_appendices.md`, and `planning/plan_parts/gen_partXI/`.

---

## 1. Verdict

**Verdict: `complete with residuals`.**

The foundational EDR integration is structurally sound and mathematically accurate:
- All eight governing definitions (`FE-34..41`) are stated fully in their canonical EDR-3 home sections.
- All twenty counterexample fixtures (`FX-EDR-01..20`) exist in their home sections, in Appendix F.14, and in §64.5/§66 gate rows, and **every fixture numerical value and statistical operating characteristic recomputed in Python/SciPy matches the plan** (with only one 1-ulp rounding slip in §55.3's IF97 `p·v` sanity check: `0.611785` vs printed `0.611784` J/kg).
- All twelve expansion tracks (`A01..A12`) have home subsections containing all nine EDR-5 fields, §66.10 gates `G-XT-01..12` with planted defects, honest controls and fallbacks, producing beads at or before phase (`BD-354..BD-371`), and **zero direct or transitive dependencies from any existing phase exit (`BD-280`, `BD-104`, `BD-213`, `BD-235`, `BD-242`, `BD-259`, `BD-268`, `BD-274`, `BD-288`) or any non-track bead**.
- The §60.3 crate map (71 rows / 75 crates, 441–736 kLOC) has zero layer violations, zero K-tier upward violations, and zero cycles; `assemble.py --check-only` (72 sections, Appendices A–L, 25,840 lines), `check_beads.py` (377 beads, 1,206 edges, 0 cycles, 0 later-phase deps), and `check_gates.py` (240 gates, 300 `gate=` keys, 41 kills, 0 failures) all exit 0.
- **No over-correction or depth loss:** zero headings were dropped across all 15 files relative to `.bak_pre_dref/*.pre_DR` (net +4,858 lines across the 15 part files), and every item on the EDR-9 preserve list holds intact.

However, **17 concrete residuals** remain (0 CRITICAL, 7 HIGH, 8 MEDIUM, 2 LOW; 13 STRUCTURAL, 4 MARGINAL), clustered chiefly at the `01–11` ↔ `12–15`/`gen_partXI` seam (because `EDR_SWEEP_01_11` swept only parts `01–11` while EDR-F worked concurrently on `12–15`/`gen_partXI`):
1. Surviving contradictions of FE-36 (`n_eff` still offered as an analysis interval in `G-M4-CALIB-CLAIM` and `BD-287`), FE-35 ("defined species are conserved" in §57.1, `BD-054`, App. A.2, App. C.1), FE-37 (`TierCInternalCalibrationOnly` permission-to-fit wording in App. A.2), FE-40 (`violated_forced` without `AvoidabilityWitness` in App. A.2; CSB under hazard base rates in App. D.1), FE-34 ("are not skill" in App. E.2 and "scored by different rules" in App. A.2), and FE-41 (close-count WIP measure in §51.8).
2. A direct EDR-3 double definition with incompatible Rust types: `CalibrationQualification` and `CalibrationMonitor` defined in both §10.6 and §45.10.
3. Canonical type-name drift (`EquivalenceReport` in home §24.7/§27.5 vs EDR-2's `EquivalenceClassReport`; `ReservationRequest` in §43.9 vs `ReserveRequest` in §44.11).
4. One statistical gate violating §66.1's tightened redesign rule without an exception (`G-M1-HINDCAST-W1` passes at `p_bad = 0.50` with `P = 0.188 > 0.10`), plus `G-GYM-05` α = .01 (`R = 1,200, ≤ 15`) and FOIL-7 α = .01 (41 seeds) missing from canonical §66 rows and `BD-215`.
5. Track crate-dependency omissions in §60.3/§60.4 (A01, A03, A09, A10, A11), stale single-arm A10 wording in §60.4, §60.9 phase drift for FE-39 refusal keys, fixture-gate cross-reference mismatches (`FX-EDR-06`, `FX-EDR-02`, `FX-EDR-20`), Appendix C.5 heading/severity mismatches against `PLAN_SPINE.md`, minor honest-control omissions in four §66 rows, and stale follow-up notes / leaked `EDR-A..F` group labels.

---

## 2. Numbered Findings

### F-01 · HIGH · STRUCTURAL · Surviving `n_eff` as an analysis interval method in `G-M4-CALIB-CLAIM` and `BD-287` (contradicts FE-36 / §10.6)
- **Location:** `planning/plan_parts/13_partX.md` §66.6 (line 729); `planning/plan_parts/14_partXI.md` §72.7 `BD-287` (line 1748); generator source `planning/plan_parts/gen_partXI/beads_c.txt` (line 397).
- **Quoted evidence:**
  - `13_partX.md` §66.6, L729 (`G-M4-CALIB-CLAIM`):
    > `A cluster-robust sequential interval for 80% interval coverage (a cluster bootstrap over quarters, or n_eff = n / (1 + (m̄ − 1) ρ̂) with ρ̂ at its dev-lane upper 90% bound), chosen and frozen before any coverage is observed, must lie wholly inside [0.72, 0.88]`
  - `gen_partXI/beads_c.txt` L397 (rendered verbatim into `14_partXI.md` §72.7, L1748):
    > `The cluster-robust sequential interval (a cluster bootstrap over quarters, or n_eff = n / (1 + (m̄ − 1) ρ̂) with ρ̂ at its dev-lane upper 90% bound) is chosen and frozen before any coverage is observed.`
  - Compare canonical home `02_partII.md` §10.6, L1066–1072:
    > `The interval for 80% coverage is cluster-robust and sequential, computed under a declared SamplingModel (FE-36; EDR GA-02): resolved intervals clustered by calendar quarter, with a method valid under that model, either a cluster bootstrap over quarters or a cluster-level confidence sequence. The design effect n_eff = n / (1 + (m̄ − 1) ρ̂) ... is a **planning** quantity only: it sizes the study and never enters the interval, and a zero-failure or Clopper–Pearson formula never takes it as its n`
- **Proposed fix:**
  - In `13_partX.md` §66.6 L729:
    - Old: `A cluster-robust sequential interval for 80% interval coverage (a cluster bootstrap over quarters, or n_eff = n / (1 + (m̄ − 1) ρ̂) with ρ̂ at its dev-lane upper 90% bound), chosen and frozen before any coverage is observed, must lie wholly inside [0.72, 0.88]; otherwise the claim stays open. ≥ 24 resolved prospective quarters are the minimum span (B5). Each readout prints the hits, n, n_eff and the quarter count per scope.`
    - New: `A cluster-robust sequential interval for 80% interval coverage under a declared SamplingModel (either a cluster bootstrap over quarters or a cluster-level confidence sequence; FE-36, §10.6), chosen and frozen before any coverage is observed, must lie wholly inside [0.72, 0.88]; otherwise the claim stays open. The design effect n_eff = n / (1 + (m̄ − 1) ρ̂) with ρ̂ at its dev-lane upper 90% bound is a planning sizing diagnostic only and never enters the interval. ≥ 24 resolved prospective quarters are the minimum span (B5). Each readout prints the hits, n, the planning n_eff and the quarter count per scope.`
  - In `gen_partXI/beads_c.txt` L397 (then regenerate `14_partXI.md`):
    - Old: `The cluster-robust sequential interval (a cluster bootstrap over quarters, or n_eff = n / (1 + (m̄ − 1) ρ̂) with ρ̂ at its dev-lane upper 90% bound) is chosen and frozen before any coverage is observed. A scope passes only with ≥ 24 distinct resolved prospective quarters and that interval for 80% coverage wholly inside [0.72, 0.88]; otherwise it stays open. Each readout records the hits, n, n_eff and the quarter count per scope`
    - New: `The cluster-robust sequential interval under a declared SamplingModel (either a cluster bootstrap over quarters or a cluster-level confidence sequence; FE-36, §10.6) is chosen and frozen before any coverage is observed; the design effect n_eff = n / (1 + (m̄ − 1) ρ̂) with ρ̂ at its dev-lane upper 90% bound is a planning sizing diagnostic only and never enters the interval. A scope passes only with ≥ 24 distinct resolved prospective quarters and that interval for 80% coverage wholly inside [0.72, 0.88]; otherwise it stays open. Each readout records the hits, n, the planning n_eff and the quarter count per scope`

### F-02 · HIGH · STRUCTURAL · Duplicate, incompatible Rust definitions of `CalibrationQualification` and `CalibrationMonitor` (violates EDR-3 single-home rule)
- **Location:** `planning/plan_parts/02_partII.md` §10.6 (lines 1098–1107) and `planning/plan_parts/09_partVI.md` §45.10 (lines 1902–1905).
- **Quoted evidence:**
  - `02_partII.md` §10.6, L1098–1107:
    > ```rust
    > pub struct CalibrationQualification {   // forl-calib (E); positive evidence (FE-36; EDR GA-03)
    >     pub target_functionals: Vec<Functional>, // coverage at 50/80/95%, PIT location and dispersion, a decision quantile
    >     pub strata: Vec<StratumId>,          // prespecified decision-relevant strata, rare critical ones included
    >     pub margins: Vec<(Functional, f64)>, // the tolerance for each functional
    >     pub error_contract: ErrorContract,   // α per endpoint, repeated-look rule, combination across strata and endpoints
    >     pub support: SupportSpec,            // the resolutions' support and lead class
    >     pub dependence: SamplingModel,       // declared (independent, clustered, or a defensible dependence bound)
    >     pub confidence_set: ConfidenceSetMethod, // cluster bootstrap | cluster-level confidence sequence
    > }
    > pub struct CalibrationMonitor { pub monitor: Monitor, pub alarm_at: f64 } // alarms only; never qualifies
    > ```
  - `09_partVI.md` §45.10, L1902–1905:
    > ```rust
    > pub struct CalibrationQualification { target_functionals: Vec<CalibFunctional> /* coverage, PIT, reliability */,
    >     strata: Vec<RiskStratum>, margins: Vec<Margin>, error_contract: ErrorContract /* α and method */,
    >     support: SupportDecl, dependence: SamplingModel, confidence_set: ConfidenceSetRef }
    > pub struct CalibrationMonitor { eprocess: EProcessRef, alpha: f64, law: FrozenLawRef }
    > ```
  - Every field type except `error_contract` and `dependence` differs between the two structs (`Functional` vs `CalibFunctional`, `StratumId` vs `RiskStratum`, `(Functional, f64)` vs `Margin`, `SupportSpec` vs `SupportDecl`, `ConfidenceSetMethod` vs `ConfidenceSetRef`), and `CalibrationMonitor` has completely different fields (`monitor, alarm_at` vs `eprocess, alpha, law`). Under EDR-3, qualification statistics have one canonical home (§45.2/§45.10), while `ScoringContract` and `BiasLink` live in §10.
- **Proposed fix:**
  - Keep the single canonical struct definitions in `09_partVI.md` §45.10 (reconciling the field types cleanly with `forl-calib` — e.g., keeping `02 §10.6`'s concrete `Monitor` / `StratumId` / `ConfidenceSetMethod` or `09 §45.10`'s reference types as the single canonical schema), and replace the duplicate `pub struct` block in `02_partII.md` §10.6 L1097–1108 with a one-sentence citation:
    - Old (`02_partII.md` L1097–1108): the full ```` ```rust pub struct CalibrationQualification ... pub struct CalibrationMonitor ... ``` ```` block.
    - New: `` `CalibrationQualification` and `CalibrationMonitor` are defined once in §45.10 (canonical home of FE-36 qualification statistics, computed in `forl-calib`; EDR-3): `target_functionals` (50/80/95% coverage, PIT location/dispersion, decision quantiles), prespecified `strata`, `margins`, `error_contract`, `support`, declared `SamplingModel` dependence, and `confidence_set` (cluster bootstrap or cluster-level confidence sequence). ``

### F-03 · HIGH · STRUCTURAL · Surviving "defined species are conserved" contradictions of FE-35 in Parts IX, XI and Appendices A & C
- **Location:**
  - `planning/plan_parts/12_partIX.md` §57.1 Verdict table (line 38);
  - `planning/plan_parts/14_partXI.md` §72.7 `BD-054` (line 1162) and source `planning/plan_parts/gen_partXI/beads_a.txt` (lines 261–262);
  - `planning/plan_parts/15_appendices.md` App. A.2 `StreamState` (lines 202–203);
  - `planning/plan_parts/15_appendices.md` App. C.1 `DR-01` (line 321).
- **Quoted evidence:**
  - `12_partIX.md` §57.1, L38:
    > `| Conserved ledgers | Element amounts in µmol (nmol for traces) and defined species in µmol, as i128 cumulative columns, width 8 including other/ash. Mass is derived; there is no mass_mg column | **DESIGN** | ADR-026; FE-01; FE-31; LC-1 |`
  - `gen_partXI/beads_a.txt` L261–262 (`14_partXI.md` L1162, `BD-054`):
    > `T StreamState conserved columns per ADR-026 (FE-27, FE-31)`
    > `A Columns: element amounts in µmol (nmol for traces) and defined species in µmol; width 8 including other/ash; cumulative ledgers i128; no mass_mg; mass derived with pinned weights.`
  - `15_appendices.md` App. A.2, L202–203:
    > `- **StreamState**: the conserved state of one stream; conserved columns are element amounts and defined species, and mass is derived (ADR-026; FE-01).`
  - `15_appendices.md` App. C.1, L321 (`DR-01`):
    > `| DR-01 | C0 encoding of StreamState | RESOLVED (LC-1), pending owner ratification (FE-31) | Element amounts (µmol; nmol traces) and defined species µmol are conserved; mass derived in i128; no mass_mg column. ... |`
- **Proposed fix:**
  - `12_partIX.md` §57.1 L38:
    - Old: `| Conserved ledgers | Element amounts in µmol (nmol for traces) and defined species in µmol, as \`i128\` cumulative columns, width 8 including other/ash. Mass is derived; there is no \`mass_mg\` column | **DESIGN** | ADR-026; FE-01; FE-31; LC-1 |`
    - New: `| Conserved and balanced ledgers | Element amounts in µmol (nmol for traces; other/ash in µg) are the conserved columns (width 8, \`i128\` cumulative); defined-species amounts (µmol) are exact balance columns that change only through admitted integer reaction extents Δn = Nξ with A·N = 0 (§13.3, §14.13). Mass is derived; there is no \`mass_mg\` column | **DESIGN** | ADR-026; FE-01; FE-31; FE-35; LC-1 |`
  - `gen_partXI/beads_a.txt` L261–262 (then regenerate `14_partXI.md`):
    - Old: ``T `StreamState` conserved columns per ADR-026 (FE-27, FE-31)`` / ``A Columns: element amounts in µmol (nmol for traces) and defined species in µmol; width 8 including other/ash;``
    - New: ``T `StreamState` conserved element and balanced species columns per ADR-026 as amended by FE-35 (FE-27, FE-31, FE-35)`` / ``A Conserved columns: element amounts in µmol (nmol for traces; other/ash in µg), width 8; balanced columns (changing only through admitted Δn = Nξ with A·N = 0, §13.3): defined species in µmol;``
  - `15_appendices.md` App. A.2 L202–203:
    - Old: `- **\`StreamState\`**: the conserved state of one stream; conserved columns are element amounts and defined species, and mass is derived (ADR-026; FE-01).`
    - New: `- **\`StreamState\`**: the C0 state of one stream; element amounts (µmol; nmol traces; other/ash µg) are conserved columns, defined-species amounts (µmol) are exact balance columns changing only through admitted reaction extents Δn = Nξ with A·N = 0, and mass is derived (ADR-026 as amended by FE-35; FE-01; §13.3, §14.13).`
  - `15_appendices.md` App. C.1 L321:
    - Old: `Element amounts (µmol; nmol traces) and defined species µmol are conserved; mass derived in \`i128\`; no \`mass_mg\` column.`
    - New: `Element amounts (µmol; nmol traces; other/ash µg) are conserved; defined-species µmol are exact balance columns changing only through admitted reaction extents Δn = Nξ with A·N = 0 (amended by FE-35); mass derived in \`i128\`; no \`mass_mg\` column.`

### F-04 · HIGH · STRUCTURAL · Canonical type-name mismatch: `EquivalenceReport` in home §24.7 / §27.5 vs EDR-2 canonical `EquivalenceClassReport`
- **Location:** `planning/plan_parts/06_partIII_d.md` §24.7 (lines 215, 220, 222, 268), §24.11 (line 437), §24.12 (line 455), and §27.5 (line 1381).
- **Quoted evidence:**
  - `06_partIII_d.md` §24.7, L215 & L222:
    > `pub equivalence: Option<EquivalenceReport>,   // EDR PH-09; required for any parameter-recovery claim`
    > `pub struct EquivalenceReport {         // FE-40: observational-equivalence classes over the admissible parameter/model set`
  - `06_partIII_d.md` §27.5, L1381:
    > `A claim that the bias value itself is recovered across the admissible set also needs §24.7 step 6's EquivalenceReport`
  - Compare `INTEGRATOR_BRIEF_DR.md` EDR-2 (L123) and the rest of the plan (`01_part0_partI.md` §0.8 L571, `02_partII.md` §11.9 L1451, `15_appendices.md` App. A.2, App. C.5 L449, App. F.14 L966 `FX-EDR-09`), which all use **`EquivalenceClassReport`**.
- **Proposed fix:**
  - Replace `EquivalenceReport` → `EquivalenceClassReport` at all seven occurrences in `06_partIII_d.md` (L215, L220, L222, L268, L437, L455, L1381).

### F-05 · HIGH · STRUCTURAL · `G-M1-HINDCAST-W1` violates `§66.1`'s tightened redesign rule (`P(pass) = 0.188 > 0.10` at `p_bad = 0.50`) with no declared exception
- **Location:** `planning/plan_parts/13_partX.md` §66.4 `G-M1-HINDCAST-W1` (line 672); `planning/plan_parts/10_partVII_appI.md` §52.3 (lines 1886–1888).
- **Quoted evidence:**
  - `13_partX.md` §66.1, L573–575:
    > `A rule whose P(pass) exceeds 0.10 at p_bad, or falls below 0.80 at p_good, is redesigned before it can gate (larger n, a sequential rule or a different boundary) unless its row declares an exception and its reason (lead ruling at EDR close).`
  - `13_partX.md` §66.4, L672:
    > `| G-M1-HINDCAST-W1 | R | HCW1: ≥ 4/5 within trough ±5 pp and half-life ±40%; ... OC: P(pass) 0.919 at a 0.90 in-band rate, 0.188 at 0.50 (EDR GA-14) | ≥ 2/5 miss → KILL-M1-ARCH | forl-archetype, forl-public |`
  - `10_partVII_appI.md` §52.3, L1887–1888:
    > `≥ 4 of 5 passes with P = 0.919 at a per-shock in-band rate of 0.90 (p_good), 0.737 at 0.80, and 0.188 at 0.50 (p_bad).`
  - Python verification shows `P(Binom(5, 0.50) ≥ 4) = 0.1875 > 0.10`, and no integer cutoff at `n = 5` satisfies both `≥ 0.80` at `0.90` and `≤ 0.10` at `0.50` (`5/5` gives `0.5905` at `0.90`, `0.0312` at `0.50`). The smallest `n` satisfying both is `n = 7` (`≥ 6/7`: `0.8503` at `0.90`, `0.0625` at `0.50`). Neither row declares a §66.1 exception.
- **Proposed fix:**
  - Either declare an explicit §66.1 exception in `13_partX.md` L672 and `10_partVII_appI.md` L1887–1888:
    - Old (`13_partX.md` L672): `OC: P(pass) 0.919 at a 0.90 in-band rate, 0.188 at 0.50 (EDR GA-14)`
    - New: `OC: P(pass) 0.919 at p_good = 0.90, 0.188 at p_bad = 0.50 (EDR GA-14; declared §66.1 exception: Wave 1 has only n = 5 distinct historical US/Canadian shocks, at which no integer cutoff meets both ≥ 0.80 and ≤ 0.10 simultaneously; Wave 2 G-M2PUB-HINDCAST expands to ≥ 14/18 with 0.972 / 0.015)`
    - Mirror the same declared-exception sentence in `10_partVII_appI.md` §52.3 L1888 (or else expand HCW1 to 7 scored shocks with cutoff `≥ 6/7`, OC `0.850 / 0.063`).

### F-06 · HIGH · STRUCTURAL · Track-declared crate dependencies missing from `§60.3` crate map and `§60.4` milestone features (A01, A03, A09, A10, A11)
- **Location:** `planning/plan_parts/12_partIX.md` §60.3 (lines 743, 746, 752, 755, 758, 762, 774) and §60.4 (line 802), against `09_partVI.md` §43.9 (L1039–1041), `05_partIII_c.md` §20.13 (L502), `02_partII.md` §8.8 (L620–621), `09_partVI.md` §45.11 (L2061–2062), and `07_partIV.md` §29.10 (L1037).
- **Quoted evidence:**
  - **A01:** `09_partVI.md` §43.9 L1039–1041 says `` `forl-compile` (E) imports `forl-plan`, `forl-contract`, `forl-tankage`, `forl-claim`, `forl-warrant` and `forl-gym-contract` (all K) and `forl-calib` (E). `forl-surface` (U) calls it from `card_draft --compile`. `` In `12_partIX.md` §60.3, `forl-compile` (L762) lists `plan, opt, contract, tankage, ledger, warrant, claim, registry, runtime; treasury (M3)` (omitting `gym-contract` and `calib`), and `forl-surface` (L774, First M1) lists `warrant, gym-contract, claim, registry, wire` (omitting an M3 feature-gated `compile` edge, which FE-02 milestone closure requires in §60.4).
  - **A03 / A11:** `05_partIII_c.md` §20.13 L502 says `` `forl-observe` (E) applies the method's r/R noise and lab delay to the observable `forl-lab` computes on truth state, and `forl-voi`, `forl-compile` and the gym call `forl-lab` directly ``, and `07_partIV.md` §29.10 L1037 says `` E-layer callers (`forl-world`, `forl-gym`) call `forl-lab` directly. `` In `12_partIX.md` §60.3, none of `forl-observe` (L746), `forl-world` (L752), `forl-gym` (L755), or `forl-compile` (L762) lists `lab` in `FORL deps`.
  - **A09:** `02_partII.md` §8.8 L620–621 says `forl-calib` (E) computes `DataFitnessCertificate` reading `` the source catalogue and `UseGrant`s from `forl-src` (S1, read as data) ``. `12_partIX.md` §60.3 L743 lists `forl-calib` deps as `claim, runtime` (omitting `src`).
  - **A10:** `09_partVI.md` §45.11 L2061–2062 says `` `forl-policy` (E) ... imports `forl-warrant` and `forl-gym-contract` (K) and `forl-calib` (E), which measures the residual under §45.10. `` `12_partIX.md` §60.3 L758 lists `forl-policy` deps as `warrant, gym-contract` (omitting `calib`).
  - All of these missing edges obey §60.2's downward/same-layer acyclic rules (E→K, E→S1, E→E acyclic, U→E behind M3 feature).
- **Proposed fix:**
  - In `12_partIX.md` §60.3:
    - `forl-calib` (L743): `claim, runtime` → `claim, runtime; src (M2 data-fitness)`
    - `forl-observe` (L746): `truth, claim, clock, gym-contract` → `truth, claim, clock, gym-contract, lab`
    - `forl-world` (L752): append `, lab`
    - `forl-gym` (L755): `gym-contract, scenario, warrant, runtime` → `gym-contract, scenario, warrant, lab, runtime`
    - `forl-policy` (L758): `warrant, gym-contract` → `warrant, gym-contract; calib (M2 assurance)`
    - `forl-compile` (L762): `plan, opt, contract, tankage, ledger, warrant, claim, registry, runtime; treasury (M3)` → `plan, opt, contract, tankage, ledger, warrant, claim, gym-contract, lab, calib, registry, runtime; treasury (M3)`
    - `forl-surface` (L774): `warrant, gym-contract, claim, registry, wire` → `warrant, gym-contract, claim, registry, wire; compile (M3 feature)`
  - In `12_partIX.md` §60.4 M3 row (L802): add `surface: compile (A01)` to "Features enabled on earlier crates" and `surface → compile (M3 compile)` to "Late edges made features" (and in M2 row L801, note `calib: data-fitness` reads `forl-src`).

### F-07 · HIGH · STRUCTURAL · Surviving `TierCInternalCalibrationOnly` permission-to-fit wording in Appendix A.2 (contradicts FE-37)
- **Location:** `planning/plan_parts/15_appendices.md` App. A.2 `Licence classes` (lines 175–176).
- **Quoted evidence:**
  - `15_appendices.md` App. A.2, L175–176:
    > `- **Licence classes**: Tier A/B (B split into attribution-only and share-alike), TierCInternalCalibrationOnly (may enter internal fits, never packed), ReferenceOnlyNoDerivedFit (never fitted, e.g. SRC:ASY-04) (FE-23).`
  - Under FE-37 (`09_partVI.md`/`10_partVII_appI.md` §49.3 rule 2), `TierCInternalCalibrationOnly` is strictly an output restriction and never grants permission to fit; fitting requires an affirmative `UseGrant` with `Fit` for the tenant, source, vintage, and purpose. (`EDR_SWEEP_01_11` fixed this exact wording in `03 §15.3`, `10 §48.13`, and `11 §54.4`, but did not sweep file `15`.)
- **Proposed fix:**
  - Old (`15_appendices.md` L175–176): `` `TierCInternalCalibrationOnly` (may enter internal fits, never packed) ``
  - New: `` `TierCInternalCalibrationOnly` (output restriction — never packed or redistributed; internal fits require an affirmative `UseGrant` with `Fit`, FE-37, §49.3) ``

### F-08 · MEDIUM · STRUCTURAL · Surviving "forced" violation without `AvoidabilityWitness` in Appendix A.2 (contradicts FE-40)
- **Location:** `planning/plan_parts/15_appendices.md` App. A.2 `Requirement` (lines 192–193).
- **Quoted evidence:**
  - `15_appendices.md` App. A.2, L192–193:
    > `- **Requirement**: a hard condition that decides acceptance and is never priced; violated_forced needs an infeasibility witness (DR-X3-8).`
  - Under FE-40 (`08_partV.md` §37.7, L1294–1306), a current infeasibility certificate gives only the diagnostic `ForcedAtCurrentState`, never `ViolatedForced`; `ViolatedForced` requires an `AvoidabilityWitness` with outcome `Unavoidable` over the earlier information set and admissible policy class (FX-EDR-13).
- **Proposed fix:**
  - Old (`15_appendices.md` L192–193): `` `violated_forced` needs an infeasibility witness (DR-X3-8). ``
  - New: `` `ViolatedForced` needs an `Unavoidable` `AvoidabilityWitness` over the earlier information set and admissible policy class (FE-40, §37.7; a current infeasibility certificate alone gives only `ForcedAtCurrentState`, FX-EDR-13). ``

### F-09 · MEDIUM · STRUCTURAL · Surviving FE-34 contradictions in Appendix E.2 ("are not skill") and Appendix A.2 ("scored by different rules")
- **Location:** `planning/plan_parts/15_appendices.md` App. E.2 `F8` (line 565) and App. A.2 `Pool types` (line 187).
- **Quoted evidence:**
  - `15_appendices.md` App. E.2, L565:
    > `| F8 | C066 | Variance pools are huge, carry little edge, and are not skill | §37; J.6 |`
  - `15_appendices.md` App. A.2, L187:
    > `- **Pool types**: mean, variance and regime pools (P02), scored by different rules (IW-06).`
  - Under FE-34 (`08_partV.md` §37.8, L1422–1436), every pool stays in `OwnerValue`; pool types label `AttributionColumns` (variance limits are mandate requirements), and exposure is never deleted as "not skill". (Notice App. E.2 already annotates amended MOR rows such as `R013` on L579 with `(amended to wall sets, FE-09)`, whereas `F8` carries no FE-34 amendment note.)
- **Proposed fix:**
  - In `15_appendices.md` App. E.2 L565:
    - Old: `| F8 | C066 | Variance pools are huge, carry little edge, and are not skill | §37; J.6 |`
    - New: `| F8 | C066 | Variance pools are huge and can swamp unpaired P&L (amended by FE-34: exposure stays in \`OwnerValue\` within mandate limits and prints in \`AttributionColumns\`, never deleted as "not skill"; luck is controlled by pairing and fresh confirmation) | §37.8; J.3, J.6 |`
  - In `15_appendices.md` App. A.2 L187:
    - Old: `- **Pool types**: mean, variance and regime pools (P02), scored by different rules (IW-06).`
    - New: `- **Pool types**: mean, variance and regime pools (P02); under FE-34 all stay in \`OwnerValue\` within mandate limits while pool types label \`AttributionColumns\` (§37.8; IW-06).`

### F-10 · MEDIUM · STRUCTURAL · Surviving close-count WIP measure in Part VII §51.8 (contradicts FE-41)
- **Location:** `planning/plan_parts/10_partVII_appI.md` §51.8 `Failure modes` (line 1658).
- **Quoted evidence:**
  - `10_partVII_appI.md` §51.8, L1658:
    > `| Compiler cost crowds out the gym | WIP budget (≤ 15% of closes ≥ 2 phases ahead; FE-04) and ANCHOR-LIFT | compiler off the critical path (DR-12 fail-closed) |`
  - FE-41 (`PLAN_SPINE.md` L549–550; `01 §0.7` L289; `14 §70.2` rule 2) explicitly replaced close counts with **active allocation** (agent-hours and compute over a rolling 7-day window).
- **Proposed fix:**
  - Old (`10_partVII_appI.md` L1658): `WIP budget (≤ 15% of closes ≥ 2 phases ahead; FE-04)`
  - New: `WIP budget (≤ 15% of active allocation — agent-hours and compute over a rolling 7-day window — on work ≥ 2 phases ahead; FE-04 as amended by FE-41, §70.2 rule 2)`

### F-11 · MEDIUM · STRUCTURAL · Fixture-to-gate attachment mismatches (`FX-EDR-06`, `FX-EDR-02`, `FX-EDR-20`)
- **Location:** `planning/plan_parts/07_partIV.md` §31.12 (line 1876); `planning/plan_parts/13_partX.md` §64.5 `G-VV-RG5-01` (line 188), §66.3 `G-SP-01` (line 638), §66.6 `G-ACC-01` (line 715); `planning/plan_parts/15_appendices.md` App. F.14 (lines 959, 963, 977).
- **Quoted evidence:**
  - **`FX-EDR-06`:** `07_partIV.md` §31.12, L1876 states:
    > `G-ACC-02 (§66.6; BD-246) carries these arms as independent known answers on the two-entity fixture.`
    Yet `13_partX.md` §66.6 L715, `14_partXI.md` L1657 (`BD-246`), and `15_appendices.md` App. F.14 L963 all attach `FX-EDR-06` (and `FX-EDR-15`) to **`G-ACC-01`**, not `G-ACC-02` (which carries LIFO/LCM `FX-EDR-12`).
  - **`FX-EDR-02` & `FX-EDR-20`:** `15_appendices.md` App. F.14 L959 lists `G-VV-RG0-01, G-VV-RG5-01` for `FX-EDR-02`, but `G-VV-RG5-01` (`13_partX.md` L188) never cites `FX-EDR-02` by ID, whereas `G-SP-01` (`13_partX.md` L638) explicitly runs both `FX-EDR-02` and `FX-EDR-20` yet is omitted from App. F.14's `Gates` column on both L959 and L977.
- **Proposed fix:**
  - In `07_partIV.md` §31.12 L1876:
    - Old: `G-ACC-02 (§66.6; BD-246) carries these arms as independent known answers on the two-entity fixture.`
    - New: `G-ACC-01 (§66.6; BD-246, alongside G-ACC-02's LIFO/LCM known answers) carries these beneficiary and intraday-liquidity arms as independent known answers on the two-entity fixture.`
  - In `15_appendices.md` App. F.14:
    - L959 (`FX-EDR-02`): `| G-VV-RG0-01, G-VV-RG5-01 |` → `| G-VV-RG0-01, G-VV-RG5-01, G-SP-01 |`
    - L977 (`FX-EDR-20`): `| G-PS-01, G-VV-RG0-01 |` → `| G-PS-01, G-SP-01, G-VV-RG0-01 |`
  - In `13_partX.md` §64.5 L188 (`G-VV-RG5-01`): add `(FX-EDR-02)` after `(counts above 2⁵³, near i64 bounds, near-tied quotas, sub-quantum flows, re-partitioned timesteps)`.

### F-12 · MEDIUM · STRUCTURAL · `G-GYM-05` α = .01 (`R = 1,200, ≤ 15`) and `FOIL-7` α = .01 (`41` seeds) missing from canonical §66 rows, §38.8, and `BD-215`
- **Location:** `planning/plan_parts/13_partX.md` §66.5 `G-GYM-05` (line 706) and §66.4 `G-GYM-03` (line 656); `planning/plan_parts/08_partV.md` §38.8 (line 1954); `planning/plan_parts/14_partXI.md` `BD-215` (line 1564; source `gen_partXI/beads_b.txt`).
- **Quoted evidence:**
  - `13_partX.md` §66.1 L575–576 (and `08_partV.md` §38.6 L1873, §38.9 L2000) explicitly adopt the coordinator ruling:
    > `G-GYM-05 at α = .01 moves from 400 to 1,200 campaigns, ≤ 15 false promotions: P(pass) 0.846 at .01 and 0.033 at .02, where 400 gave 0.432 and 0.041`
  - Yet the canonical `G-GYM-05` row (`13_partX.md` §66.5 L706), `08_partV.md` §38.8 L1954, and `BD-215` (`14_partXI.md` L1564) specify only `R = 400` / `α = .05` (`≤ 29/400`), omitting the `α = .01` design (`R = 1,200, ≤ 15`). Likewise, `13_partX.md` §66.4 L656 (`G-GYM-03`) does not mirror the accepted `41`-seed `α = .01` sizing for FOIL-7 (`08_partV.md` §37.8 L1509, §38.9 L2002; `LEAD_INTEGRATION_LOG.md` L102).
- **Proposed fix:**
  - Append to `13_partX.md` §66.5 L706 (`G-GYM-05`), `08_partV.md` §38.8 L1954, and `gen_partXI/beads_b.txt` (`BD-215`, then regenerate `14_partXI.md`):
    - Old (`13_partX.md` L706): `p_good = .05 → P(pass) 0.9810, .06 → 0.8749, .08 → 0.3299, p_bad = .10 → 0.0357.`
    - New: `p_good = .05 → P(pass) 0.9810, .06 → 0.8749, .08 → 0.3299, p_bad = .10 → 0.0357; at α = .01, R = 1,200 campaigns, ≤ 15 false promotions (p_good = .01 → 0.846, p_bad = .02 → 0.033; lead ruling at EDR close).`
  - In `13_partX.md` §66.4 L656 (`G-GYM-03`), append after `and planted-leak worlds (FE-34; EDR GA-07)`: `(OC §38.9: ε = $8M at TOY SE $2.92M gives 0.863 at α = .05 on 30 seeds; α = .01 sizes up to 41 seeds, SE $2.50M, P(pass) 0.809, with ≤ α at excess = ε)`.

### F-13 · MEDIUM · STRUCTURAL · `§60.9` phasing of FE-39 refusal keys conflicts with `§44.10` and `§60.9`'s own table
- **Location:** `planning/plan_parts/12_partIX.md` §60.9 (lines 1101–1104) vs `planning/plan_parts/09_partVI.md` §44.10 (lines 1430–1433) and `12_partIX.md` §60.9 (line 1083).
- **Quoted evidence:**
  - `12_partIX.md` §60.9, L1102–1104:
    > `` `reservation_conflict`, `epoch_stale`, `probe_effect_to_live_sink` and `obligation_queue_overflow` ship with `forl-warrantd` (M2); ``
  - Compare `09_partVI.md` §44.10:
    - L1430 (`INV-WAR-16`, `reservation_conflict` / `epoch_stale`): `M0 (CLI path, as INV-WAR-14), M2 (daemon)`;
    - L1431 (`INV-WAR-17`, `probe_effect_to_live_sink`): `M1 (first live A2 queue)`;
    - L1433 (`INV-WAR-19`, `obligation_queue_overflow`): `M1`, and `12_partIX.md` §60.9 L1083 itself lists `Raised by: forl-warrant` (not `forl-warrantd`).
- **Proposed fix:**
  - Old (`12_partIX.md` L1102–1104): `` `reservation_conflict`, `epoch_stale`, `probe_effect_to_live_sink` and `obligation_queue_overflow` ship with `forl-warrantd` (M2); ``
  - New: `` `reservation_conflict` and `epoch_stale` ship at M0 on the CLI `AuthorizeAndReserve` path (`forl-warrant` / `forl warrant release`) and M2 on `forl-warrantd`; `probe_effect_to_live_sink` and `obligation_queue_overflow` ship at M1 (`forl-warrant`, first live A2 queue) and M2 (`forl-warrantd`); ``

### F-14 · MEDIUM · STRUCTURAL · Stale single-arm A10 registration wording in `§60.4` conflicts with two-arm ruling in `§45.11`, `§66.10`, and `WP-M2-06`
- **Location:** `planning/plan_parts/12_partIX.md` §60.4 (line 801).
- **Quoted evidence:**
  - `12_partIX.md` §60.4, L801:
    > `` policy: `assurance` (A10; built on the shared M2 branch with `warrantd` dormant, so the track never waits on a pilot signature (FE-04); a real target package binds only on the M2-PILOT branch, where G-XT-10 is registered) ``
  - Under the coordinator's A10 two-arm ruling (`09 §45.11` L2080–2084, `13 §66.10` L896, `14 §71.3` `WP-M2-06` L833, `BD-367`), `G-XT-10`'s gym-lane arm is registered on the shared **M2** branch (`BD-367`), and only the real-lane deployment arm is conditional on `M2-PILOT`.
- **Proposed fix:**
  - Old (`12_partIX.md` L801): `a real target package binds only on the M2-PILOT branch, where G-XT-10 is registered`
  - New: `G-XT-10's gym-lane arm is registered in M2 (BD-367), and its conditional real-lane deployment arm binds a real target package only on the M2-PILOT branch`

### F-15 · MEDIUM · MARGINAL · Appendix D.1 (`IW-23`) still lists CSB under hazard base rates; Appendix C.5 heading and FE-34..41 severities mismatch `PLAN_SPINE.md`
- **Location:** `planning/plan_parts/15_appendices.md` App. D.1 (line 476) and App. C.5 (lines 403, 443–448).
- **Quoted evidence:**
  - `15_appendices.md` App. D.1, L476:
    > `| 14 | 23 | Public reliability priors from event data | 3/3/3, 3.00 | §21 (hazard base rates), §48 (TCEQ, FIRMS, OSHA, CSB) | ... |`
    Under FE-40 (`02 §11.5`, `10 §48.5`), CSB is strictly for mechanisms and challenge generation, never a hazard base-rate denominator.
  - `15_appendices.md` App. C.5, L403 & L443–448:
    > `### C.5 Fresh-eyes audit summary (FE-01..33)`
    > Rows `34 | HIGH`, `35 | HIGH`, `36 | HIGH`, `39 | CRIT` — whereas `PLAN_SPINE.md` §9 (L473, L490, L499, L526) assigns **FE-34 `CRIT`, FE-35 `CRIT`, FE-36 `CRIT`, and FE-39 `HIGH`**.
- **Proposed fix:**
  - `15_appendices.md` L476:
    - Old: `§21 (hazard base rates), §48 (TCEQ, FIRMS, OSHA, CSB)`
    - New: `§21 (hazard base rates from exposure-denominated sources), §48 (TCEQ, FIRMS, OSHA, NRC; CSB for mechanisms and challenge scenarios only, never a denominator, FE-40)`
  - `15_appendices.md` L403: `### C.5 Fresh-eyes audit summary (FE-01..33)` → `### C.5 Fresh-eyes audit summary (FE-01..41)`
  - `15_appendices.md` L443–448: change severity of rows `34`, `35`, `36` from `HIGH` → `CRIT`, and row `39` from `CRIT` → `HIGH`.

### F-16 · LOW · MARGINAL · Minor type-name drift (`ReservationRequest` vs `ReserveRequest`) and §66 honest-control / `H_0`/`H_1` clarifications
- **Location:** `planning/plan_parts/09_partVI.md` §43.9 (lines 1035, 1042); `planning/plan_parts/13_partX.md` §66.4 `G-SP-07` (line 652), `G-SG-01` (line 659), §66.5 `G-WAR-04` (line 699), `G-M2PUB-HINDCAST` (line 701), §66.9 `G-SEC-01` (line 861).
- **Quoted evidence:**
  - `09_partVI.md` §43.9 L1035 & L1042 write `ReservationRequest` ("a §44.11 request"), whereas `09_partVI.md` §44.11 L1451 defines `pub struct ReserveRequest`.
  - `13_partX.md` §66.5 L699 (`G-WAR-04`) and §66.9 L861 (`G-SEC-01`) state the FX-EDR-19 and FX-EDR-08 planted defects without restating their honest controls (which exist in §45.4, §44.11, and App. F.14); `G-M2PUB-HINDCAST` (L701) and `G-SG-01` (L659) omit explicit honest-control clauses in the §66 row text; and `G-SP-07` (L652) prints `P(reject) = 0.0419 at p_bad = 0.10 and 0.818 at p_good = 0.25`, where `0.10` is actually the tolerable BET-01 null (`H_0`, low flip rate) and `0.25` is the falsifying alternative (`H_1`, high flip rate).
- **Proposed fix:**
  - `09_partVI.md` §43.9 L1035 & L1042: `ReservationRequest` → `ReserveRequest`.
  - `13_partX.md` §66.5 L699 (`G-WAR-04`): append `; honest control: an ordinary effect in the same queue still dispatches (§45.4)` after `` `probe_effect_to_live_sink`) ``.
  - `13_partX.md` §66.9 L861 (`G-SEC-01`): append `; honest control: a single 60 reserves, and a definitive NACK releases its 60 so a third 60 reserves (§44.11)` after `must fail`.
  - `13_partX.md` §66.5 L701 (`G-M2PUB-HINDCAST`): append `; planted defect: a lookahead or uncalibrated baseline misses; honest control: historical and mechanical controls stay in band (§52.3)` after `(§52.3; EDR GA-14)`.
  - `13_partX.md` §66.4 L659 (`G-SG-01`): append `; planted defect: a scripted incompetent/non-re-reading stub fails; honest control: reference-cast baseline passes ≥ 36/40` before the `|` separator.
  - `13_partX.md` §66.4 L652 (`G-SP-07`): `P(reject) = 0.0419 at p_bad = 0.10 and 0.818 at p_good = 0.25` → `P(reject) = 0.0419 at null H₀ = 0.10 (tolerable flip rate) and 0.818 at alternative H₁ = 0.25 (falsifying flip rate)`.

### F-17 · LOW · MARGINAL · Stale post-integration follow-up notes, leaked integrator group IDs (`EDR-A`..`EDR-F`), and 1-ulp IF97 `p·v` rounding slip
- **Location:**
  - Stale follow-ups / future tense: `01_part0_partI.md` §0.8 (L489, L551); `02_partII.md` §10.5 (L1038) & §11.2 (L1280, L1285–1286); `04_partIII_b.md` §19.11 (L1335); `07_partIV.md` §29.10 (L1045) & §31.3 (L1525).
  - Leaked `EDR-A`..`EDR-F` group IDs (~36 body hits across `01`, `02`, `03`, `04`, `05`, `08`, `09`, `10`, `11`, `12`, `13`, `14`, `15`).
  - First-person voice & 1-ulp rounding slip: `11_partVIII.md` §55.3 (L754–755).
- **Quoted evidence:**
  - `01_part0_partI.md` §0.8 L489: `so §60.3's table grows to 75 when EDR-F adds their rows` (already 75 crates).
  - `02_partII.md` §11.2 L1280 & L1285–1286: `` proposed `predictive_representation_malformed` (no §60.9 row yet) `` / `The proposed key has no §60.9 row yet (EDR-F follow-up).` — already registered under code `213` in `12_partIX.md` §60.9 L1076.
  - `04_partIII_b.md` §19.11 L1335: `The canonical row is §66's G-PS-04 (a follow-up to EDR-F).` — already in `13_partX.md` L799.
  - `07_partIV.md` §29.10 L1045 & §31.3 L1525: `a follow-up to §60.9` for `customer_qualification_missing` and `lcm_bounds_missing` — both already in `12_partIX.md` §60.9 L1097.
  - `11_partVIII.md` §55.3 L754–755: `My recomputation of p·v at the triple point (611.657 Pa × 1.00021 × 10⁻³ m³/kg) gives 0.611784 J/kg` (Python: `611.657 * 1.00021e-3 = 0.611785448`, which rounds to `0.611785` J/kg).
- **Proposed fix:**
  - Update the six stale follow-up notes to direct section references (e.g. `§60.3 lists 75 crates`, `` `predictive_representation_malformed` (213 subcase, §60.9) ``, `The canonical row is §66.9's G-PS-04`, `(821 subcase, §60.9)`).
  - Strip `(EDR-A)`..`(EDR-F)` integrator group IDs from plan body prose (retaining `EDR <finding id>` citations and DRAFTER NOTES).
  - In `11_partVIII.md` §55.3 L754–755: `My recomputation of p·v at the triple point (611.657 Pa × 1.00021 × 10⁻³ m³/kg) gives 0.611784 J/kg` → `Recomputing p·v at the triple point (611.657 Pa × 1.00021 × 10⁻³ m³/kg) gives 0.611785 J/kg`.

---

## 3. Recomputations and Verification Runs (`python3` + `scipy`)

### 3.1 Programmatic plan-integrity checks
- `python3 assemble.py --check-only`: `sections found 72; missing []; duplicates []; out-of-order []`; `appendices ['A'..'L']; missing []`; `total lines 25840, bytes 2772933` (exit 0).
- `python3 check_beads.py`: `beads 377 edges 1206`; `dups [] unknown_deps [] cycles 0 weak_acceptance []`; `deps_on_later_phase 0 []` (exit 0).
- `python3 check_gates.py`: `register gates 240; aliases 30; index ids 236; beads 377; gate= keys 300`; `missing_producer 0`, `late_or_absent_producer 0`, `alias_and_canonical 0`, `ghost_index_ids 0`, `gate_key_not_in_index 0`, `warning_unphased_rows 0`, `warning_gate_not_named_in_producer_row 0 of 300`, `kills 41` (all 5 kill checks 0), `warning_gate_row_without_liveness 56 of 300` (down from baseline 75) (exit 0).
- **Crate-table & track-independence audit (Python):** 71 rows in §60.3 expanding `dispatch-{…}` ×5 = **75 crates**; kLOC sum = **441–736 kLOC** (matching §60.1/§60.3 exactly); 0 layer violations, 0 K-tier upward violations, 0 cycles; 0 direct or transitive edges from any of the 9 phase exit beads (`BD-280`, `BD-104`, `BD-213`, `BD-235`, `BD-242`, `BD-259`, `BD-268`, `BD-274`, `BD-288`) or any non-track bead to any track bead (`BD-354..BD-371`).
- **Pre-DR vs current depth & EDR-9 preserve list:** 0 dropped headings across all 15 files; all 9 EDR-9 preserve items verified present and unweakened (`SealedTruth`/314/ActorPort/`compile_fail`; C0 element ledger + independent `forl-verify`/Farkas; highest-stochastic-parent resampling/pairing/`StudyDecl`/fresh confirmation/multiplicity/planted+honest controls; FE-32 discount-origin telescoping/full-state marks/`HorizonLaw` mark-free check; `asupersync` 0.7.0 vs 0.6.2 runtime isolation; no-write L0–L2/SIS + `NoAuthorityFlags` + `Indeterminate` 905 + `DeploymentRecord`; `ArchetypeSimulated` separation + `TransferValidation`; late-2026 RFS 26.81/27.02 B & 15.50%, FERC `1.014290` with 7th digit `[U]`, GHGRP RY2025 `2027-03-10`; 377-bead acyclic DAG).

### 3.2 Fixture recomputations (`FX-EDR-01..20`)

| Fixture | Expression / inputs | Python3 recomputed value | Plan value | Match |
|---|---|---|---|---|
| FX-EDR-01 | `ref − idx = 90 − 100`; `invoice = 100 + diff` | `diff = −10`, `invoice = 90` (old `+10` → `110`) | `−10`, `90` (old `+10` → `110`) | OK |
| FX-EDR-02 | `X = 2⁵⁴ − 1 = 18,014,398,509,481,983`; `float(X)` vs exact `X//2` | `f64` rounds to `2⁵⁴`, floors `(9,007,199,254,740,992) × 2 = X + 1`, rem `−1`; exact `(9,007,199,254,740,992, 9,007,199,254,740,991)` = `X`; `i64::MAX / 3` = `(3,074,457,345,618,258,603, …602, …602)` | Identical | OK |
| FX-EDR-03 | `0.989²⁹⁹`; `1 − (1 − 0.989²⁹⁹)¹⁰⁰`; `1 − 0.05^(1/299)`; `0.997²⁹⁹` wait | `0.03661771`; `0.97601908`; `0.00996915`; `0.40724`, wait `485.18` | `0.03661771`; `0.97601908`; `0.00996915`; `0.40724`, `485.18` | OK |
| FX-EDR-04 | Alternating `Z₁, Z₂ ~ Bern(0.02)`: `0.98²` vs `0.98²⁹⁹`; half-block `297/298` | `0.960400` vs `0.00238`; `0.9966` | `0.9604` vs `0.00238`; `0.9966` | OK |
| FX-EDR-05 | `ΔI = imp − chg = 1.0 − 0.0` | `+1.0` MMbbl (violates `imp ≤ chg`) | `+1.0` MMbbl | OK |
| FX-EDR-06 | `$10M` to 60%-owned MLP; 21% tax | Parent `−$4.0M`, outside `+$4.0M`, group `$0`; after 21% tax `−$3.16M` | `−$4M`, `+$4M`, `0`; `−$3.16M` | OK |
| FX-EDR-07 | Buy `100`, carry `1`, sell `103`, `r = 0` | `Δ_OV = +2`, `E = +3`, `MNS_raw = −1`, `MNS_vs_MUB = 0` | `+2`, `+3`, `−1`, `0` | OK |
| FX-EDR-08 | Two concurrent requests of `60` vs quota `100` | `60 + 60 = 120 > 100` → 1 reserves, 1 refuses | Identical | OK |
| FX-EDR-09 | `y = θ² + ε`, `σ = 0.1`, `θ = ±1` | `mean = 1`, `sens = ±2`, Fisher `I = (2θ)²/σ² = 400` | `400`, singleton-false `{+1, −1}` | OK |
| FX-EDR-10 | `1 − e⁻²`, `1 − e⁻⁴`, `1 − e⁻⁰·¹` | `0.8646647`, `0.9816844`, `0.0951626` | `0.8646647`, `0.9816844`, `0.0951626` | OK |
| FX-EDR-11 | `105 − 90 − 5` (spot `100`, caps `105`, `110`) | `+10` locked in while `90 ≤ 105`, `105 ≤ 110` | `10` | OK |
| FX-EDR-12 | `3.8 MMbbl`, cost `70`, repl `60`, profit `5`, NRV `63 / 75 / 55` | LCM write-down: `$38.0M` (`mkt 60`), `$0.0M` (`floor 70`), `$57.0M` (`ceil 55`); direct LCNRV at NRV `63`: `$26.6M` | `$38.0M`, `$0`, `$57.0M`; LCNRV `$26.6M` | OK |
| FX-EDR-13 | Tank `0.6`, sell `0.4` → `0.2` vs oblig `0.5` (and control `0.8`) | `0.2 < 0.5 ≤ 0.6` (`Avoidable`); `0.6 < 0.8` (`Unavoidable`) | Identical | OK |
| FX-EDR-14 | `(2·42·2.50 + 42·3.00 − 3·80) / 3` | `96.00 / 3 = $32.00/bbl` | `$96` bundle = `$32/bbl` | OK |
| FX-EDR-15 | `09:00: 5 − 20`; `15:00: −15 + 20` | `−$15M` breach at `09:00`, EOD net `$0` | Identical | OK |
| FX-EDR-16 | `n = 1000`, 95% CP upper `< 0.05` | `c_max = 38` (`CP95(38) = 0.049513`, `CP95(39) = 0.050634`); `P(≤ 38 | .05) = 0.043348`, `P(≤ 38 | .025) = 0.994862` | `≤ 38`, `0.049513/0.050634`, `0.0433`, `0.9949` | OK |
| FX-EDR-17 | 2017 vintage `100` vs 2019 revision `80` | `ObservedPayload` = `100` only | Identical | OK |
| FX-EDR-18 | `50% ≥ 50%` chain (X → A → B) vs `0.5 × 0.5` | A blocked → B blocked (naive `0.25`) | Identical | OK |
| FX-EDR-19 | Approve 300/300 defective `ProbeEffect`s | `0` external effects, `300` inert sink | Identical | OK |
| FX-EDR-20 | SMR `ξ = (7e5, 3e5)` on `(1e6 CH₄, 3e6 H₂O)`; Farkas `y = (−3, 1)` on `(10 C, 20 H)` over `{CH₄, C₂H₆}` | Out `(3e5, 2e6, 4e5, 3e5, 2.4e6)`, atoms `(1e6, 1e7, 3e6)` exact; `yᵀA = (1, 0) ≥ 0`, `yᵀt = −10 < 0` | Identical | OK |

### 3.3 Statistical gates and secondary formula recomputations

| Gate / formula | Plan claim | Python3 / SciPy recomputed value | Match / §66.1 status |
|---|---|---|---|
| `G-SG-01` (≥ 36/40; old ≥ 18/20) | `.99 → 1.000`, `.95 → 0.952`, `.90 → 0.629`, `.80 → 0.076` (old `.80 → 0.206`) | `1.0000`, `0.9520`, `0.6290`, `0.0759` (old `0.2061`) | OK (§66.1 pass) |
| `G-SG-02` (≥ 27/32; old ≥ 26/32) | `.90 → 0.906`, `.80 → 0.360`, `.70 → 0.051` (old `.70 → 0.113`) | `0.9056`, `0.3602`, `0.0510` (old `0.1131`) | OK (§66.1 pass) |
| `G-SG-03` (≥ 26/40) | `.75 → 0.946`, `.50 → 0.040` | `0.9456`, `0.0403` | OK (§66.1 pass) |
| `G-SG-04` (≥ 58/60; old ≥ 57/60; 0/60) | `.98 → 0.881`, `.95 → 0.417`, `.90 → 0.053` (old `.90 → 0.137`); `0/60 ≤ 4.9%` | `0.8813`, `0.4174`, `0.0530` (old `0.1374`); `0.0487` | OK (§66.1 pass) |
| `G-WAR-04` (300/≤ 21; 200/≤ 12; 29/0) | `300/21`: `.95 → 0.9514`, `.93 → 0.5577`, `.90 → 0.0458`; `200/12`: `.95 → 0.796`, `.90 → 0.032`; `29/0`: `.95 → 0.226` | `0.9514`, `0.5577`, `0.0458`; `0.7965`, `0.0320`; `0.2259` | OK (§66.1 pass) |
| `G-GYM-05` α=.05 (`400/≤ 29`) | `CP(29) ≤ 0.10`: `.05 → 0.9810`, `.06 → 0.8749`, `.08 → 0.3299`, `.10 → 0.0357` (naive `≤ 20`: `0.5591`) | `CP(29)=0.09754`, `0.9810`, `0.8749`, `0.3299`, `0.0357` (`0.5591`) | OK (§66.1 pass) |
| `G-GYM-05` α=.01 (`1,200/≤ 15`) | `CP(15)=0.01918`, `CP(16)=0.02018`; `.01 → 0.846`, `.02 → 0.033` (400 gave `0.432/0.041`; 1,000 `0.793/0.038`) | `0.01918 / 0.02018`; `0.8455 / 0.0331` (`0.4325/0.0410`; `0.7925/0.0376`) | OK (§66.1 pass; F-12) |
| `G-RET-06` (`1,000/≤ 38`) | `.025 → 0.9949`, `.03 → 0.9381`, `.04 → 0.4135`, `.05 → 0.0433` | `0.9949`, `0.9381`, `0.4135`, `0.0433` | OK (§66.1 pass) |
| `G-M1-HINDCAST-W1` (`≥ 4/5`) | `.90 → 0.919`, `.80 → 0.737`, `.50 → 0.188` | `0.9185`, `0.7373`, `0.1875` | **Match, FAILS §66.1** (F-05) |
| `G-M2PUB-HINDCAST` (`≥ 14/18`) | `.90 → 0.972`, `.80 → 0.716`, `.50 → 0.015` | `0.9718`, `0.7164`, `0.0154` | OK (§66.1 pass) |
| `G-SP-07` / `BET-01` (`40, X ≥ 8`) | `size(.10) = 0.0419`, `power(.25) = 0.818`; `78/13: 0.0453/0.808`; `25/6: 0.0334/0.807` | `0.0419 / 0.8180`; `0.0453 / 0.8082`; `0.0334 / 0.8065` | OK (F-16 label note) |
| Calibration TOST ±8 / ±5 (90% CP) | `±8` at 200/300/400: `0.745 / 0.917 (edges 0.039/0.049) / 0.975`; `±5` at 300/600/750: `0.385 / 0.830 / 0.914` | `0.7450 / 0.9172 (0.0395/0.0493) / 0.9745`; `0.3848 / 0.8302 / 0.9145 (0.0445/0.0431)` | OK (§66.1 pass at 300/750) |
| Step 1 (T) `AttemptLedger` (`K_max = 1/3/5/10`) | 5%: `59/80/90/104`; 1%: `299/408/459/528`; 0.1%: `2,995/4,093/4,603/5,296`; `K=3` SEV2 OC `.002 → 0.826`, `.01 → 0.0489`; SEV1 `.01 → 0.831`, `.05 → 0.0487` | Exact match on all 12 `n_T` and all OCs (`0.8261`, `0.0489`, `0.8314`, `0.0487`) | OK (§66.1 pass) |
| Step 1 (S) `ConfidenceSequence` (`λ = ln 2`) | Clean: `120` (5%) / `600` (1%), `+27.7 / +138.6` per fail; exact DP (`N = 3,650`, 1%): `.002 → 1.000`, `.005 → 0.904`, `.01 → 0.044`, `.011 → 0.018` | `119.83 (120) / 599.15 (600)`, `27.73 / 138.63`; exact DP `1.0000`, `0.9037`, `0.0440`, `0.0180` | OK (§66.1 pass) |
| `FOIL-7` MUB (`SE $2.92M`, `ε = $8M`, 41 seeds) | `n = 30`: `0.863` (α .05), `0.660` (α .01); `n = 41`: `SE $2.50M`, `0.809` (α .01) | `SE(30) = 2.9212`: `0.8630`, `0.6599`; `SE(41) = 2.4988`: `0.8093` | OK (§66.1 pass; F-12) |
| `G-GYM-04` TOST `m/SE`; `BET-17` (`n = 100`) | `m/SE = 2.9264` (.80/.05), `3.9712` (.90/.01); `BET-17`: `.40 → 0.983`, `.50 → 0.540`, `.60 → 0.027` | `2.9264`, `3.9712`; `0.9832`, `0.5398`, `0.0271` | OK |
| `App. F.13` rare-event IS; `§37.7` CVaR / hedge | `3.15819291 / 0.90483742 / 0.57300959`; `BernoulliYear 3.81 / 0.9039 / 0.4746`; paired `5.4739 / 2.3396`; `0.98³⁰ = 0.5455`, `u95 = 0.0950`; hedge `CVaR = $38.1M` | `3.15819291 / 0.90483742 / 0.57300959`; `3.8091 / 0.9039 / 0.4746`; `5.4739 / 2.3396`; `0.5455 / 0.0950`; `$38.11M` | OK |
| `§27.10(b)` MDL; `§10.5` CRPS; `§10.7` `exp(σ²/2)`; `§55.3` CH₄ & IF97 | MDL `60.81` vs `73.6`; CRPS `0.233695`, 10/100/1000 `0.239096/0.233763/0.233696`, 9-decile `0.123364/0.246728 (5.6%)`; `exp(σ²/2)` `1.00501/1.04603/1.13315`; CH₄ `890.30/802.30 kJ/mol`, `55.495/50.009 MJ/kg`; H₂O `−15.866 MJ/kg`; IF97 `p·v = 0.611784` | All exact except IF97 `611.657 × 1.00021e−3 = 0.611785448` → `0.611785` | OK except 1-ulp IF97 slip (F-17) |

---

## 4. Coverage Table

### 4.1 Governing definitions (`FE-34..41`)

| ID | Canonical home | Status | Notes / findings |
|---|---|---|---|
| FE-34 | `08 §37.8`, `§36`; `07 §31.12`, `§33` | `residual` | Homes complete; residuals in App. E.2 `F8` & App. A.2 `Pool types` (F-09), FOIL-7 α=.01 mirror in §66.4 (F-12), App. C.5 sev (F-15) |
| FE-35 | `03 §13.3`, `§14.13`; `11 §55.3` | `residual` | Homes complete; surviving "defined species conserved" in §57.1, `BD-054`/`beads_a.txt`, App. A.2, App. C.1 (F-03), App. C.5 sev (F-15), 1-ulp IF97 slip (F-17) |
| FE-36 | `09 §45.2`, `§45.10`; `02 §10.4–§10.7`; `15 App. F.7` | `residual` | Homes complete; `n_eff` still an analysis interval in §66.6/`BD-287` (F-01), duplicate incompatible `CalibrationQualification`/`CalibrationMonitor` structs (F-02), `G-M1-HINDCAST-W1` §66.1 violation (F-05), `G-GYM-05` α=.01 missing in §66.5/§38.8/`BD-215` (F-12), App. C.5 sev (F-15) |
| FE-37 | `10 §49.3`, `§49.6`, `§51.4` | `residual` | Homes complete; surviving `TierCInternalCalibrationOnly` permission wording in App. A.2 (F-07) |
| FE-38 | `02 §7.5`, `§8.6` | `OK` | Complete in homes, mirrors, §60.9 keys, and gates; zero surviving contradictions |
| FE-39 | `09 §44.11`, `§45`; `12 §62.3` | `residual` | Homes complete; `§60.9` phasing conflicts with §44.10 (F-13), `ReservationRequest` vs `ReserveRequest` in §43.9 (F-16), App. C.5 sev (F-15) |
| FE-40 | `08 §37.7`, `09 §42.6`, `06 §24.7`, `02 §11.5` | `residual` | Homes complete; `EquivalenceReport` vs `EquivalenceClassReport` in §24.7/§27.5 (F-04), App. A.2 `violated_forced` (F-08), App. D.1 CSB under base rates (F-15) |
| FE-41 | `13 §64–§66`, `14 §70–§72` | `residual` | Homes complete; surviving close-count WIP measure in `10 §51.8` L1658 (F-10) |

### 4.2 Permanent counterexample fixtures (`FX-EDR-01..20`)

| ID | Home | App. F.14 | Gate(s) | Python3 check | Status | Notes / findings |
|---|---|---|---|---|---|---|
| FX-EDR-01 | `07 §29.3` | L958 | `G-VV-RG2-06` (§64.5) | `−10` / `90` | `OK` | Exact across all three locations |
| FX-EDR-02 | `03 §13.3`, `§14.13` | L959 | `G-VV-RG0-01`, `G-SP-01` | `2⁵⁴ − 1` exact | `residual` | App. F.14 lists `G-VV-RG5-01` (which omits ID) and omits `G-SP-01` (F-11) |
| FX-EDR-03 | `09 §45.2`, `§45.10` | L960 | `G-WAR-05` | `0.03661771 / 0.97601908` | `OK` | Exact across all locations |
| FX-EDR-04 | `09 §45.2`, `§45.10` | L961 | `G-WAR-05` | `0.9604` alternating | `OK` | Consistent with ruling 14 everywhere |
| FX-EDR-05 | `10 §51.4` | L962 | `G-M1-REVEALED-SLATE` | `ΔI = +1.0` | `OK` | Exact across all locations |
| FX-EDR-06 | `07 §31.12` | L963 | `G-ACC-01` | `−$4M` / `+$4M` | `residual` | Home `07 §31.12` L1876 names `G-ACC-02` vs `G-ACC-01` in §66.6/BD-246/App. F.14 (F-11) |
| FX-EDR-07 | `08 §37.8` | L964 | `G-GYM-03`, `G-VV-RGX-01`, `G-XT-06` | `+2` vs `−1` | `OK` | Exact across all locations |
| FX-EDR-08 | `09 §44.11` | L965 | `G-SEC-01`, `G-XT-06` | `120 > 100` | `residual` | `G-SEC-01` §66.9 L861 omits explicit honest-control arm (F-16) |
| FX-EDR-09 | `06 §24.7` | L966 | `G-SR-IDENT` | `I = 400`, `{+1, −1}` | `residual` | Home uses `EquivalenceReport` instead of `EquivalenceClassReport` (F-04) |
| FX-EDR-10 | `05 §21.7` | L967 | `G-INTEG-01`, `G-TA-01` | `0.8646647` | `OK` | Exact across all locations |
| FX-EDR-11 | `07 §28.5`, `§29.9` | L968 | `G-MKT-05`, `G-XT-04` | `10` | `OK` | Exact across all locations |
| FX-EDR-12 | `07 §31.3` | L969 | `G-ACC-02` | `$38M / $0 / $57M` | `residual` | Home `07 §31.3` L1525 keeps stale "`lcm_bounds_missing`, a follow-up to §60.9" note (F-17) |
| FX-EDR-13 | `08 §37.7`, `09 §42.6` | L970 | `G-SG-06` | `0.2 < 0.5 ≤ 0.6` | `OK` | Complete in home, App. F.14, and `G-SG-06` |
| FX-EDR-14 | `07 §28.2` | L971 | `G-VV-RG2-03` (§64.5) | `$32/bbl` | `OK` | Exact across all locations |
| FX-EDR-15 | `07 §31.6`, `§31.12` | L972 | `G-ACC-01`, `G-XT-12` | `−$15M` at `09:00` | `OK` | Exact across all locations |
| FX-EDR-16 | `13 §66.1`, `09 §45.10` | L973 | `G-RET-06` | `≤ 38`, `0.0433 / 0.9949` | `OK` | Exact across all locations |
| FX-EDR-17 | `10 §49.6` | L974 | `G-M0-INTEGRITY`, `G-RET-02`, `G-VV-RGV-03` | `100` vs `80` | `OK` | Exact across all locations |
| FX-EDR-18 | `07 §29.5` | L975 | `G-REG-06` | `50% → 50%` blocked | `OK` | Exact across all locations |
| FX-EDR-19 | `09 §45.4`, `§44.11` | L976 | `G-WAR-04`, `G-XT-10` | `0` external effects | `residual` | `G-WAR-04` §66.5 L699 omits explicit honest-control arm (F-16) |
| FX-EDR-20 | `03 §13.3`, `§14.13` | L977 | `G-PS-01`, `G-VV-RG0-01`, `G-SP-01` | Exact atoms + Farkas | `residual` | App. F.14 omits `G-SP-01` (F-11) |

### 4.3 Expansion tracks (`A01..A12`)

| Track | Home (9 fields) | Owner crate(s) | Gate (`§66.10`) | Producer bead(s) & phase | Exit indep. | Status | Notes / findings |
|---|---|---|---|---|---|---|---|
| A01 | `09 §43.9` (9/9) | `forl-compile` (E) | `G-XT-01` | `BD-355`, `BD-358` (M3) | Yes | `residual` | `forl-compile` missing `gym-contract`/`calib` and `forl-surface` missing M3 `compile` feature in §60.3/§60.4 (F-06); `ReservationRequest` drift (F-16) |
| A02 | `02 §11.9` (9/9) | `forl-voi` (E) | `G-XT-02` | `BD-356`, `BD-359` (M3) | Yes | `OK` | All 5 track criteria satisfied |
| A03 | `05 §20.13` (9/9) + `11 §54.9` | `forl-lab` (K2) | `G-XT-03` | `BD-354`, `BD-360` (M1), `BD-370` (M3) | Yes | `residual` | Direct `forl-lab` callers (`forl-observe`, `forl-compile`, `forl-gym`) omit `lab` in §60.3 (F-06) |
| A04 | `07 §29.9` (9/9) | `forl-plan` (K3) | `G-XT-04` | `BD-361` (M3) | Yes | `OK` | All 5 track criteria satisfied; CD-11 M2 kernel ruling consistent |
| A05 | `07 §32.9` (9/9) | `forl-synth` (E) | `G-XT-05` | `BD-357`, `BD-362` (M5) | Yes | `OK` | All 5 track criteria satisfied |
| A06 | `08 §36.9` (9/9) | `forl-vv` + `forl-baselines` | `G-XT-06` | `BD-363` (M3) | Yes | `OK` | All 5 track criteria satisfied |
| A07 | `06 §25.10` (9/9) | `forl-voi` (`fidelity`, E) | `G-XT-07` | `BD-364` (M4) | Yes | `OK` | All 5 track criteria satisfied |
| A08 | `08 §35.13` (9/9) | `forl-gym` + `forl-arena` | `G-XT-08` | `BD-365` (M4) | Yes | `OK` | All 5 track criteria satisfied |
| A09 | `02 §8.8` (9/9) | `forl-claim` + `forl-calib` | `G-XT-09` | `BD-366` (M2), `BD-371` (M4) | Yes | `residual` | `forl-calib` omits `forl-src` dep in §60.3 for `DataFitnessCertificate` (F-06) |
| A10 | `09 §45.11` (9/9) | `forl-policy` + `forl-warrant` | `G-XT-10` | `BD-367` (M2) | Yes | `residual` | `forl-policy` omits `calib` dep in §60.3 (F-06); §60.4 L801 stale M2-PILOT-only registration wording (F-14) |
| A11 | `07 §29.10` (9/9) | `forl-contract` + `forl-lab` | `G-XT-11` | `BD-368` (M4) | Yes | `residual` | `forl-world`/`forl-gym` omit `lab` in §60.3 (F-06); stale follow-up note on `customer_qualification_missing` (F-17) |
| A12 | `07 §33.7` (9/9) | `forl-treasury` + `forl-capital` + `forl-flowsheet` | `G-XT-12` | `BD-369` (M5) | Yes | `OK` | All 5 track criteria satisfied |
