# R3_cod_1 disposition: Parts III and IV (files 03–07)

- **Review:** `planning/reviews/R3_cod_1.md` (30 correctness proposals: 5 critical, 17 high, 8 medium).
- **Integrator scope:** `planning/plan_parts/03_partIII_a.md` (§13–§15), `04_partIII_b.md` (§16–§19),
  `05_partIII_c.md` (§20–§23), `06_partIII_d.md` (§24–§27) and `07_partIV.md` (§28–§33). No other part file was
  edited, and no file was deleted.
- **Backups:** `planning/plan_parts/.bak_pre_dref/*.pre_R3`. They were checked byte-identical to the working files
  before the first edit. After the rate-limit interruption, each file was re-checked against them, so nothing was
  applied twice. Every R3 insertion occurs exactly once, none occurs in a backup, and no file has a duplicated
  paragraph.
- **Guards verified:**
  - Headings (`# PART`, `## <n>.`, `###`) in 03–07: 0 diffs against `.pre_R3` (md5 of the heading lines).
  - Labels: no count of FACT / DESIGN / HYPOTHESIS / TARGET / OPEN / TOY / [U] fell in any file.
  - Refusal codes: 0 minted. The codes used are 104, 105, 106, 201, 204, 211, 403 and 935, all existing §60.9 rows.
    Three subcases a code would need are listed as follow-ups (FU-26).
  - Gates: 0 minted. Twenty existing gates got new fixtures or arms. The in-scope rows were updated; the §66 and
    Part XI mirrors are follow-ups.
  - OPEN-OWN-17: no production Clarabel or QP was added.
    - Reconciliation stays equality-constrained WLS. V⁺ in §27.4 is the pseudo-inverse of the equality-test
      covariance, not a QP.
    - The CVC backend arm runs only on the admitted `fsci-opt` and `fmine-lp`.
  - Spine (`PLAN_SPINE.md` §3, §6 ADR-018..028, §9 FE-01..33): 0 contradictions.
    - ADR-026 fixes amounts (µmol, nmol for traces) and `i128` derived mass, not a mass unit, so fg sits inside it.
    - FE-01's retain-above-τ rule is strengthened by -09.
    - FE-28's single tilted family is kept by -13.
    - FE-25 (1.30–3.26) is untouched.
- **Prior resolutions reopened, each on the merits:**
  - R2-cc_1-10, aggregation only (-07): summed duals in mixed units are not invariant to row scaling. The outlet list,
    binding-on-both rule, slack case, one assay authority and the G-PS-05 fold all stand.
  - R2-cc_1-12, arithmetic and deficit branch only (-15): an average in ppm cannot be offset by ppm-gal lots without
    the gallons. The average-versus-per-gallon-cap split stands.
  - R2-cc_1-17, the gate assertion only (-26): pretax neutrality is kept, but "moves only `cash_tax`" contradicted
    §31.1 and the covenant fixture.
  - R2-cc_1-08, the credit rule (-11): `IdentifiableWithTest` and G-SR-IDENT-TEST are kept, and qualifying designs are
    added.
  - R2-cc_1-13/-14, the use of the range (-06): the [82.00, 83.00] arithmetic is kept as dual sensitivity and no
    longer bounds P*.
  - R1-agy_1-08 (-23): the worked example now matches the repair-free bound that R1 adopted.
- **Prior resolutions preserved:**
  - R1-agy_1-01 nested versus additive RFS cost ($9.31 / $16.51; $13.4 / $18.8), kept as the negative control.
  - The R1 Class-9 role order and the ten event classes.
  - DR-02: no product cohorts.
  - The E[w²] = 4.242 example.
  - R2-cc_1-19: the §20.6 giveaway single home.
  - The `RightsLabel` and Gazette names.
- **Counts:** applied 27 · partially applied 3 · rejected 0 · lead question 0 · other part only 0.

## 1. Disposition per proposal

| ID | Sev. | Verdict | Reason (one line) | Sections touched |
|---|---|---|---|---|
| R3-cod_1-01 | crit | applied | A CoA release now binds to a tank-level quality generation, covered quantity and spec digest. One atomic check is shared with Class-7 standing orders, and a stale release refuses 403 with a replacement-sample requirement. DR-02's no-cohort default is kept | 05 §20.6, §20.10 (INV-TANK-04, G-TANK-01) |
| R3-cod_1-02 | crit | applied | Whole-path recourse y(ω) priced clairvoyance ($0 causal vs $20). Fixes: per-stage non-anticipativity on InfoKey history; per-share objective with a declared convention; weighted Rockafellar–Uryasev CVaR; mass- and partition-preserving reduction; replay with the partition recomputed independently on the fresh set | 07 §32.3, §32.7 (G-M4-CAP) |
| R3-cod_1-03 | crit | applied | Truncating to integer pg broke split invariance (2,015 vs 2,014 pg). Derived mass is now `i128` fg (pg/µmol = fg/nmol is an integer), with headroom restated | 03 §13.3, §13.10, §14.5, §14.7, §14.8, §15.10 |
| R3-cod_1-04 | crit | applied | 40 CFR 80.1427(a)(3)(ii) [read]: a D7 serves cellulosic or BBD, never both. Fixes: (30.5) rewritten; (30.7) uses allowed-use columns; the retirement records its assignment; the former [U] is closed; 1 D7 + 1 D5 must fail | 07 §30.4, §31.4 |
| R3-cod_1-05 | crit | applied | Class 0 closed before the last interval committed. The completed interval is now settled atomically before Class 0, and the Class 0 / Class 3 rows are redefined. Three G-CLK-ORDER fixtures; ten classes and the R1 role order unchanged | 06 §25.3, §25.4, §25.9 row |
| R3-cod_1-06 | high | partially applied | Applied: P* bounds come from paired certified solves; duals explain only; freight charged once; `PriceTo` strict at the executing tick; two G-CVC-01 arms. Changed: the worked example is relabelled FOB and its range renamed dual-sensitivity, not re-derived (no paired-solve data); the backend arm is limited to admitted backends (OPEN-OWN-17) | 03 §15.8, §15.10; 06 §26.7 |
| R3-cod_1-07 | high | applied | G-SP-04 uses relief vectors in physical units with paired re-solves in $/period; duals are never summed; a row-rescaling check is added. Reopens only R2-cc_1-10's aggregation | 03 §13.10; 04 §18.8; 06 §24.11 |
| R3-cod_1-08 | high | applied | Per-column largest remainder can give a child more refractory S than total S. Fixes: disjoint categories with the parent derived; coupled bounds (acid/O, CCR/asph); refuse 104; the same rule for draws | 03 §14.6, §14.11, §14.12 |
| R3-cod_1-09 | high | applied | The residual "clears below τ_ret" rule broke FE-01 on re-entry (0.9% then 0.3%). Fixes: certified per-origin bound e_o + residual_fg; keep exact or rehydrate before a crossing, else 105; worst case and 204 only when the bound can flip a verdict; no ratchet | 03 §14.7, §14.12, §15.10; 05 §20.10 |
| R3-cod_1-10 | high | applied | Fixes: joint (cross-channel, cross-time) covariance; frozen dimensionless scales; nuisance bias directions; declared rank tolerance (1e-10 default); contrasts from the nullspace before priors; the block sum only for independent blocks. Witness: 1.110 vs 100 | 06 §24.7, §24.11 |
| R3-cod_1-11 | high | applied | Fixes: declared contrast, test, α and power; τ = first availability horizon passing size and power on null and seeded trajectories; 2.8016 kept only as a sizing probe; `QualifyingDesign` (credit only when complete); ρ corrected (−0.834 / −0.735, first pass at k = 21); "11 days" replaced. The term "certified detection time τ" is kept | 06 §24.7, §24.10, §24.11 |
| R3-cod_1-12 | high | partially applied | Applied: V⁺ with df = rank(V); duplicate-row witness; zero testable rank refuses 201; raw-bias MDB = λ_req·Σ_jj/√W_jj (6.86 vs 4.57 / 1.14); a separate scalar-loss MDB; controls. Changed: Šidák is kept for two-sided jointly Gaussian tests, which Šidák's inequality makes valid under any correlation. Bonferroni or a validated cutoff applies only for GLR, one-sided or non-Gaussian statistics | 06 §27.4, §27.10, §27.11 |
| R3-cod_1-13 | high | applied | The general intensity likelihood ratio replaces the homogeneous-Poisson form: at-risk clocks per repair mode, censoring, NHPP compensator, common support, per-episode weights. Low-ESS rule: withhold natural-frequency inference. Three fixtures; 0.229 vs 0.821. The FE-28 single tilt and 4.242 example are kept | 06 §25.6; 05 §21.8 |
| R3-cod_1-14 | high | applied | Effective-edition fixture from 91 FR 16388 and 80.1405(a) Table 1 [read]: 0.79 / 5.24 / 6.42 / 15.50%; 1,106,700 RINs/d; $100.99M; $12.432714/bbl. The 91 FR 65699 proposal [read] is ignored until it governs. The old example is relabelled a legacy check (17.21% / 17.87%) | 07 §30.4 |
| R3-cod_1-15 | high | applied | `ComplianceAccount` gains scope, gallons, a standard-relative numerator and `CarryObligation`. Credits are in ppm-gal (1M vs 10M); 1090.715 [read] adds carry-then-cure; G-REG-04 is rewritten. Reopens only R2-cc_1-12's arithmetic and deficit branch | 07 §30.2, §30.6 |
| R3-cod_1-16 | high | applied | 60.103a(c) [read] has two distinct triggers: (c)(1) flare, absolute 227 kg in 24 h; (c)(3) SRU, 227 kg above emissions at the §60.102a(f) limit. ~28 min vs 27.24 min; G-HSE-02 window-boundary tests; exceptions via (f), (g) | 04 §18.7, §19.5; 05 §22.2, §22.5, §22.9 row |
| R3-cod_1-17 | high | applied | The unsigned edge distance admitted MX1 in the sloped interior ($2.50/bbl move). Fixes: signed per-season slack minus the worst action toward the edge; lower-tail bound or a validated-impact branch; worked cases recomputed as slack; §24.8 points to §28.7 | 06 §24.8; 07 §28.7 |
| R3-cod_1-18 | high | applied | m = z·√(σ_est² + σ_batch²) with a signed b̂ from released data; true b is evaluator-only; 0.1845 vs 0.0825 ON. The zero-batch-variance comparative TOY is labelled, with a FOIL-4 companion | 05 §20.6 |
| R3-cod_1-19 | high | applied | 850 K (576.85 °C) is separated from the 850 °C basis. Measured residue becomes an endpoint-tagged component, frozen at basis admission; an unsupported cut refuses 106; G-CRUDE-01 gets a 75 / 25 fixture | 03 §15.4, §15.10 |
| R3-cod_1-20 | high | applied | The lower bound comes only from an exactly checked canonical feasible witness of the same model. A C1-only primal reports an open gap (211 on demand); a relaxed model gets a distinct digest; the 10⁻⁶ witness; a G-SUB-OPT fixture | 06 §26.6, §26.11 |
| R3-cod_1-21 | high | applied | Emissions are each pollutant's final-port species amount × W; CO is not CO₂ (44.01 vs 88.02 kg); CO-boiler, fuel-gas and tail-gas flows are internal transfers; G-EMS-02 fixtures | 04 §19.6, §19.10 |
| R3-cod_1-22 | high | applied | Entrainment is a conservative full-stream draw, with concentrations from the mixed mass (9.09 ppmw). q_wash < q_min needs a qualified card, else 106; G-PS-02 witness | 04 §16.6, §16.9 |
| R3-cod_1-23 | med | applied | Worked example: kerosine breach added; both decimal-dual residuals positive; repair-free U = 860,275.902; gap 4.062. The "outward repair" row is retired (R1-agy_1-08 had struck that step) | 06 §26.10 |
| R3-cod_1-24 | med | applied | The ZOH is exact only for integer delays. Intervals split at delayed setpoint edges; 0.7364 witness on G-SP-06 | 04 §16.5 |
| R3-cod_1-25 | med | applied | Mode-specific rest (Normal 34/46 h; Outage 34 h); no reset on a mode change by default; the mixed case is [U]; 35 h tested in both modes | 05 §23.4, §23.11 row |
| R3-cod_1-26 | med | applied | Accounting-only replay (pretax value equal; book, covenant and tax may differ) is separated from a replanned covenant fixture. The $80M FIFO COGS recognition is now an explicit TOY assumption | 07 §31.6, §31.11 |
| R3-cod_1-27 | med | applied | ε_s applies only to `SaltBlock` salts; organic Cl stays with the oil; D4929 scope [U]; G-PS-01 paired fixture | 04 §16.3, §16.9 |
| R3-cod_1-28 | med | applied | 5–30 min/company-year implies 48–288 per machine-day. RR3's 10–100 is kept as RR3's figure, with the overhead [U] until measured; wall time measured through verified close; entries and folded slots reported separately | 07 §31.10 |
| R3-cod_1-29 | med | applied | Biogenic carbon becomes a bounded `bio_c ≤ C` sub-account, a new `StreamState` schema version at M3 (OPEN-SP-02), with `attribution_unresolved`; the G-EMS-02 split arm is phased at M3 | 04 §19.6, §19.10 |
| R3-cod_1-30 | med | partially applied | Applied: the temperature direction is [U], not built in; extractor and solvent-recovery conditions are separate; a matched-feed perturbation is required before a scored lever. Not applied: the reviewer's experiment citation (the source was not verified, so none is added and the opposite sign is not asserted) | 04 §17.7 |

## 2. Recomputations

All recomputed independently with `python3` before editing. Legal citations marked [read] were read this round in
primary text (law.cornell.edu for 40 CFR 80.1427, 1090.715 and 60.103a; the govinfo HTML of 91 FR 16388 and
91 FR 65699, parsed locally).

| # | Proposal | Quantity | Recomputed value | Verdict |
|---|---|---|---|---|
| 1 | -03 | H weight; 1+1 nmol split | 1,007,940 pg/µmol = 1,007.94 pg/nmol (non-integer) = 1,007,940 fg/nmol (integer). Truncated separately: 1,007 + 1,007 = 2,014 pg; whole 2,015 pg | Confirmed |
| 2 | -03 | fg headroom | i128 max 1.70×10³⁸ fg ÷ (1.126×10⁶ kg/h × 8,766 h × 10¹⁸ fg/kg) = 1.72×10¹⁰ years; 1 MMbbl tank 1.351×10⁸ kg = 1.351×10²⁶ fg | Confirmed |
| 3 | -04 | D7 double allocation | Floors: cellulosic 1, BBD 1, advanced 2, total 2. Old LP: q_D7 = 1, q_D5 = 1 satisfies all four (illegal under (a)(3)(ii)); new LP needs 2 assigned D7 | Confirmed |
| 4 | -06 | Finite-parcel P* bounds; R2 range | [(L_with − U_base)/Q, (U_with − L_base)/Q] = [18, 21] on the TOY; R2 dual range 82.002632–82.997368; lower `PriceTo` 81.352632 | Confirmed |
| 5 | -08 | Apportionment | S = 4 over (1,3,3,0,0)/7 → (0,2,2,0,0); refractory 3 → (1,1,1,0,0): child 1 impossible. Hierarchical: refractory (1,1,1,0,0) + nonrefractory (0,1,0,0,0) → S (1,2,1,0,0) | Confirmed |
| 6 | -10 | Equicorrelated information | 100 / (1 + 99 × 0.9) = 1.10988 | Confirmed |
| 7 | -11 | §24.10 TOY | k = 0: 0.19887 ± 0.21273, ρ −0.9888. k = 16: 0.10411 ± 0.05769 / 0.29471 ± 0.04867, ρ −0.8342. k = 20: ρ −0.8056. k = 21: ρ −0.7990 (first pass). k = 32: 0.10156 ± 0.04692 / 0.29728 ± 0.03488, ρ −0.7349; ratios 8.524 / 2.165. z sum 2.80159; 32/3 = 10.667 d | Plan's −0.837 / −0.739 corrected |
| 8 | -12 | Duplicate ORC-24 rows; MDB | γ = 25/6 = 4.1667, rank 1; χ²₁(0.95) 3.8415 (detects) vs χ²₂(0.95) 5.9915 (misses). Raw-bias MDB 6.8625 per meter vs old 2.80·σ_r = 4.575 / 1.144 / 1.144 | Confirmed |
| 9 | -13 | IS weights | E[w²] = e^1.445 = 4.24185, ESS/n 0.23575, squared 0.05558. First failure at 0.25 yr, λ 0.3 → 2: 0.15·e^{0.425} = 0.2294 vs fixed-T 0.15·e^{1.7} = 0.8211. No-failure w = e^{1.7} = 5.474 | Confirmed |
| 10 | -14 | 2026 edition fixture | 170,000 × 42 × 0.155 = 1,106,700 RINs/d. × $0.25 × 365 = $100,986,375. Nested 0.0079·3 + 0.0524·1.95 + 0.0039·1.95 + 0.0908·1.79 = 0.296017 $/gal = $12.432714/bbl. Legacy 25.82/150 = 17.213%, 26.81/150 = 17.873% | Confirmed |
| 11 | -14 (integrator) | BBD 9.07 vs `SRC:EPA-26` 8.86 | Pool implied by 26.81 B / 0.155 = 172.97 B gal; × 5.24% = 9.064 B. So the rule's 9.07 appears to include the reallocation and to be consistent with 8.86 before it. The table image was not read, so it stays [U] and no erratum is filed | Note only |
| 12 | -15 | ppm-gal credits | 1M gal × (11 − 10) ppm = 1M ppm-gal; 10M gal → 10M ppm-gal | Confirmed |
| 13 | -16 | NSPS Ja timing | Stack 0.2 t S × 1.998 = 0.3996 t SO₂/d; TGTU down 6 t S → 11.988 t/d. SRU excess 11.588 t/d reaches 227 kg in 28.21 min; flare from zero at 12 t/d reaches it in 27.24 min | Confirmed |
| 14 | -17 | IMP-1 interior case | Old: 0.05 < 0.10 − 0.02 = 0.08 admits; slope 0.50 × 5 = $2.50/bbl. New worked cases: (10 − 5)/100 = 0.05 > 0.02 admit; (10 − 15)/100 = −0.05 refuse | Confirmed |
| 15 | -18 | Giveaway margin | 1.65·√(0.10² + 0.05²) = 0.18448 ON vs 1.65 × 0.05 = 0.0825 ON | Confirmed |
| 16 | -19 | Temperatures | 850 K = 576.85 °C; 850 °C = 1,123.15 K | Confirmed |
| 17 | -20 | Toleranced primal | max 10⁶x, x = 0, 0 ≤ x ≤ 1: x = 10⁻⁶ passes a 10⁻⁶ tolerance with value 1; dual y = 10⁶ gives U = 0; gap −1 | Confirmed |
| 18 | -21 | CO vs CO₂ | 1 kmol CO + 1 kmol CO₂: CO₂ 44.01 kg; "carbon oxidized × 44.01/12.011" gives 88.02 kg | Confirmed |
| 19 | -22 | Entrainment | 1% × 1,000 t/d = 10 t/d liquid; × 100 ppm = 1 kg/d Ni; 1 kg / 110 t = 9.0909 ppmw | Confirmed |
| 20 | -23 | ORC-14 check | At x = (26,206.9, 6,896.6): rows 24,000.024 / 2,000.005 / 5,103.466 / 2,000.005; r = (6.0e-6, 3.6e-6); bᵀy = 860,275.68; U = 860,275.902; z = 860,271.84; gap 4.062 (0.000472%); exact optimum 860,275.8620689656 at (760000/29, 200000/29) | Confirmed |
| 21 | -24 | Fractional delay | 1 − e^{−40/30} = 0.73640 | Confirmed |
| 22 | -28 | FA throughput | 1,440/30 = 48; 1,440/5 = 288 company-years per machine-day | Confirmed |
| 23 | -02 | Stage-gate witness | Causal max(0, 0.5 × 100 − 60) = $0; clairvoyant 0.5 × (100 − 60) = $20 | Confirmed |
| 24 | -26 | FIFO COGS | $20 × 4 MMbbl = $80M; $350M − $80M = $270M | Confirmed (recognition made a TOY assumption) |

## 3. Cross-part follow-ups

The anchors below were verified against the live part files on 2026-11-28. Other round-3 integrators may be editing
those files, so re-check the line context before applying. Where a §66 row and its producer bead both change, both
are listed. Bead anchors are in `gen_partXI/beads_b.txt`, except BD-264 (`gen_partXI/beads_c.txt` L292).
`14_partXI.md` mirrors `gen_partXI/`: regenerate it, or apply the same text to both. All 39 quoted anchors were
checked to occur exactly once in their target file.

### FU-1 · `13_partX.md` §66 L589 — G-SP-04 predicate (R3-cod_1-07)
- **Anchor:**
  ```markdown
  light-sweet → heavy-sour raises the summed shadow price of the sulfur chain (SRU, amine, H₂) and of the site's bottoms outlet (coker; on `FuelsCrack`, FCC-feed CCR/metals or fuel-oil sales), with ≥ 1 binding on heavy-sour (binding on both slates passes); G-VV-RG3-04 slack case unchanged;
  ```
- **Replacement:**
  ```markdown
  light-sweet → heavy-sour raises the paired relief value ($/period: independent re-solves with and without a registered physical relief vector) of the sulfur chain (SRU, amine, H₂) and of the site's bottoms outlet (coker; on `FuelsCrack`, FCC-feed CCR/metals or fuel-oil sales), with ≥ 1 binding on heavy-sour (binding on both slates passes); duals are never summed across rows, and rescaling any row leaves the verdict unchanged (R3-cod_1-07); G-VV-RG3-04 slack case unchanged;
  ```

### FU-2 · `13_partX.md` §66 L733 — G-PS-05 pointer (R3-cod_1-07)
- **Anchor:** `heavy-sour makes ≥ 1 SRU/amine/H₂ passport bind and raises their summed shadow price over light-sweet;`
- **Replacement:** `heavy-sour makes ≥ 1 SRU/amine/H₂ passport bind and raises their paired relief value over light-sweet (never a summed dual; R3-cod_1-07);`

### FU-3 · `gen_partXI/beads_b.txt` L408 (BD-122) and `14_partXI.md` L1279 — G-SP-04 producer (R3-cod_1-07)
- **Anchor:** `Apply G-SP-04 (§66.4) including the G-PS-05 sulfur-chain arm, separate site-specific bottoms outlet and independent slack case.`
- **Replacement:** `Apply G-SP-04 (§66.4) including the G-PS-05 sulfur-chain arm, separate site-specific bottoms outlet and independent slack case. Relief is the paired re-solve value of a registered physical relief vector, never a summed dual; a row-rescaling fixture leaves the verdict unchanged (R3-cod_1-07).`

### FU-4 · `13_partX.md` §66 L741 (G-TANK-01) and BD-303 — CoA and origin fixtures (R3-cod_1-01, -09)
- **Anchor (§66):** `| Order invariance, heel and stratification closure on generated tank farms |`
- **Replacement:** `| Order invariance, heel and stratification closure on generated tank farms; CoA quality-generation and coverage fixtures (top-up after sampling, honest partial draw, delayed result, two competing lifts; INV-TANK-04); origin re-entry (0.9% then 0.3% of X) and split-concentration fixtures (§14.7) (R3-cod_1-01, -09) |`
- **Anchor (BD-303 acceptance):** `Order invariance, heel and stratification closure on generated farms;`
- **Replacement:** `Order invariance, heel and stratification closure on generated farms; CoA quality-generation and coverage fixtures and origin re-entry/concentration fixtures (R3-cod_1-01, -09);`

### FU-5 · `13_partX.md` §66 L663 (G-M4-CAP) and BD-264 (`gen_partXI/beads_c.txt`) — non-anticipativity (R3-cod_1-02)
- **Anchor (§66):** `| ≥ 5 historical capex or M&A hindcasts with temporal-cone certificates |`
- **Replacement:** `| ≥ 5 historical capex or M&A hindcasts with temporal-cone certificates; the §32.3 stage-gate witness returns $0 (not the clairvoyant $20), and an independent replay of the chosen policy on the fresh evaluation set recomputes the information partition from availability stamps and reports every liquidity or permit breach (R3-cod_1-02) |`
- **Anchor (BD-264 acceptance):** `≥ 5 historical capex/M&A hindcasts with temporal-cone certificates;`
- **Replacement:** `≥ 5 historical capex/M&A hindcasts with temporal-cone certificates; the §32.3 $0/$20 non-anticipativity witness and an independent fresh-set policy replay (R3-cod_1-02);`

### FU-6 · `13_partX.md` §66 L728 — G-CVC-01 arms (R3-cod_1-06)
- **Anchor:** ``on seeded `Unresolved` fixtures an agent acting only on the top action resolves ≥ `StudyDecl`'s declared share |``
- **Replacement:** ``on seeded `Unresolved` fixtures an agent acting only on the top action resolves ≥ `StudyDecl`'s declared share; on a degenerate fixture a change of optimal basis or admitted backend (`fsci-opt`, `fmine-lp`; no production Clarabel under OPEN-OWN-17) leaves the exactly solved primal value unchanged, and executing the top `PriceTo` offer at its price tick resolves the 204 (R3-cod_1-06) |``

### FU-7 · `13_partX.md` §66 L773 (G-REG-04) and BD-321 — ppm-gal and carry (R3-cod_1-15)
- **Anchor (§66):** ``| `AnnualAverage` limits via `ComplianceAccount`: a fixture year with every batch above the average standard (but below the per-gallon cap) passes on banked credits and is refused without them |``
- **Replacement:** ``| `AnnualAverage` limits via `ComplianceAccount` (entity or facility scope, gallons and a standard-relative numerator): the same sulfur average at 1M and 10M gallons needs 1M and 10M ppm-gal of credits; an ineligible-vintage lot is refused; with no credits, a fixture year is refused when the edition and history prohibit a carry, and passes with a dated `CarryObligation` when 40 CFR 1090.715 permits one; the per-gallon cap binds at lifting (R3-cod_1-15) |``
- **Anchor (BD-321 acceptance):** `A year of individually legal but above-average batches passes on banked credits and refuses without them.`
- **Replacement:** `The same sulfur average at 1M and 10M gallons needs credits in proportion (ppm-gal); an ineligible vintage is refused; with no credits a year refuses where carry is prohibited and opens a dated obligation where 1090.715 permits it (R3-cod_1-15).`

### FU-8 · `13_partX.md` §66 L753 (G-HSE-02) and BD-306 — two NSPS Ja triggers (R3-cod_1-16)
- **Anchor (§66):** `| NSPS Ja and MACT CC trigger detection: zero misses and zero false triggers on seeded fixtures |`
- **Replacement:** `| NSPS Ja and MACT CC trigger detection: zero misses and zero false triggers on seeded fixtures; the §60.103a(c)(1) flare and (c)(3) SRU triggers are evaluated separately on integrated amounts, with exact-equality and exceedance cases at the window boundary (§18.7; R3-cod_1-16) |`
- **Anchor (BD-306 acceptance):** `NSPS Ja and MACT CC triggers with zero misses and zero false triggers;`
- **Replacement:** `NSPS Ja and MACT CC triggers with zero misses and zero false triggers, the flare (c)(1) and SRU (c)(3) triggers tested separately at the window boundary (R3-cod_1-16);`

### FU-9 · `13_partX.md` §66 L737 (G-EMS-02) and BD-304 — species-based emissions (R3-cod_1-21)
- **Anchor (§66):** `| Physical CO₂ and SO₂ close against the C0 ledger to 1 g per record over 10⁵ steps;`
- **Replacement:** `| Physical CO₂, CO and SO₂ are final-port species amounts × pinned weight and close against the C0 ledger to 1 g per record over 10⁵ steps, including a mixed CO/CO₂ stack and an FCC → CO-boiler transfer chain counted once (R3-cod_1-21); the fossil/biogenic split arm joins at M3 (R3-cod_1-29);`
- **Anchor (BD-304 acceptance):** `physical CO₂ and SO₂ close against the C0 ledger to 1 g per record over 10⁵ steps;`
- **Replacement:** `physical CO₂, CO and SO₂ (final-port species × W) close against the C0 ledger to 1 g per record over 10⁵ steps, with the mixed CO/CO₂ and CO-boiler transfer fixtures (R3-cod_1-21);`

### FU-10 · `13_partX.md` §66 L729, L730, L727 (G-PS-01, G-PS-02, G-CRUDE-01); producer BD-300 (R3-cod_1-27, -22, -19)
- **Anchor (G-PS-01):** `| Atom closure on 10⁵ random steps per reacting card inside its validity box; H/C bands; no overflow (subsumes the ADR-026 test) |`
- **Replacement:** `| Atom closure on 10⁵ random steps per reacting card inside its validity box; H/C bands; no overflow (subsumes the ADR-026 test); the desalter pair with matched inorganic and oil-soluble organic Cl feeds leaves organic Cl with the oil (R3-cod_1-27) |`
- **Anchor (G-PS-02):** `| CDU/VDU FI cards reproduce L2 gap/overlap in band; ORC-05/06/16/17 pass |`
- **Replacement:** `| CDU/VDU FI cards reproduce L2 gap/overlap in band; ORC-05/06/16/17 pass; wash-zone entrainment is a conservative full-stream draw (zero-entrainment case and the 110 t/d / 9.09 ppmw Ni witness; R3-cod_1-22) |`
- **Anchor (G-CRUDE-01):** `through the full §15.4 pipeline and carries its basis-card digest |`
- **Replacement:** `through the full §15.4 pipeline and carries its basis-card digest; the 75 wt% distillate + 25 wt% measured-residue fixture retains 100% of mass and elements as an endpoint-tagged component and refuses a cut past the observed endpoint with 106 (R3-cod_1-19) |`
- **BD-300:** its acceptance line says "§66.9 predicates as written", so it follows the three rows above with no text change.

### FU-11 · `13_partX.md` §66 L757 (G-WF-01) and BD-334 — mode-specific rest (R3-cod_1-25)
- **Anchor:** `| API RP 755 known answers: the §23.4 cases, call-outs and the 34/46-hour rest rules |`
- **Replacement:** `| API RP 755 known answers: the §23.4 cases, call-outs and the mode-specific rest rules (Normal 34/46 h, Outage 34 h), including four nights followed by 35 h of rest in both modes (R3-cod_1-25) |`
- **BD-334:** it runs the §66.9 controls as registered; no text change.

### FU-12 · `13_partX.md` §66 L762–L764 (G-SR-IDENT, G-SR-IDENT-TEST, G-CLK-ORDER) and BD-305 (R3-cod_1-10, -11, -05)
- **Anchor (L762):** ``| Every world in a battery carries an `IdentCert` evaluated on `Passive` and `WithTests` designs before freeze |``
- **Replacement:** ``| Every world in a battery carries an `IdentCert` evaluated on `Passive` and `WithTests` designs before freeze, computed with the joint observation covariance in frozen dimensionless scales; a common-offset witness and equivalent ppm/fraction parameterizations give the same verdict (R3-cod_1-10) |``
- **Anchor (L763):** ``| On a seeded world with one passive-unidentifiable gap, buying the listed `TestRun` reaches detection within τ and omitting it never does |``
- **Replacement:** ``| On a seeded world with one passive-unidentifiable gap, completing a qualifying design (every purchase delivered and executed, observations released) reaches detection within τ, where τ passes the declared test's size and power on null and seeded-alternative trajectories, and omitting it never does; null, delayed-result and missing-purchase controls (R3-cod_1-11) |``
- **Anchor (L764):** `| The premise-7 same-tick trace, plus an adjacent-class swap test.`
- **Replacement:** `| The premise-7 same-tick trace, plus an adjacent-class swap test, plus three period-boundary fixtures (a 100 t charge in a period's last interval, a trip at midnight, season termination at midnight) whose one- and two-period closes carry the 100 t once with identical money (R3-cod_1-05).`
- **Anchor (BD-305 acceptance):** `Evaluate Passive and WithTests; an omitted TestRun on the seeded passive-unidentifiable gap never reaches detection, and buying it detects within τ.`
- **Replacement:** `Evaluate Passive and WithTests with the joint covariance in frozen scales; an omitted or incomplete qualifying design on the seeded passive-unidentifiable gap never reaches detection, and completing it detects within the size- and power-checked τ; null, delayed-result and missing-purchase controls; the three period-boundary fixtures of §25.4 (R3-cod_1-05, -10, -11).`

### FU-13 · `13_partX.md` §66 L610 (G-M1-RECON) and BD-177 — df and MDB (R3-cod_1-12)
- **Anchor (§66):** ``unidentifiable bias pairs refuse with 205 `reconciliation_unidentifiable` (FE-06; §60.9) |``
- **Replacement:** ``unidentifiable bias pairs refuse with 205 `reconciliation_unidentifiable` (FE-06; §60.9); the global test uses df = rank(V) (a duplicate-row control on ORC-24 still detects at γ = 25/6 on 1 df), and a zero-redundancy control reports no finite MDB and refuses 201 (R3-cod_1-12) |``
- **Anchor (BD-177 acceptance):** `≥ 200 replicates; 90% interval coverage in [85%, 95%]; power ≥ 0.85.`
- **Replacement:** `≥ 200 replicates; 90% interval coverage in [85%, 95%]; power ≥ 0.85; duplicate-row and zero-redundancy controls (R3-cod_1-12).`

### FU-14 · `13_partX.md` §66 L559 — G-SUB-OPT lower witness (R3-cod_1-20)
- **Anchor:** `no falsely certified hard constraint;`
- **Replacement:** `no falsely certified hard constraint; a C1-toleranced primal never closes the gap (lower bounds only from an exactly checked canonical feasible witness; the max 10⁶x, x = 0 fixture reports an open gap; R3-cod_1-20);`

### FU-15 · `13_partX.md` §66 L607 (G-MKT-03) and BD-174 — signed IMP-1 (R3-cod_1-17)
- **Anchor (§66):** `| IMP-1 computed for every season; refusal 801 fires on a seeded large-share fixture |`
- **Replacement:** `| IMP-1 computed for every season with §28.7's signed per-season slack; refusal 801 fires on a seeded large-share fixture and on the sloped-interior fixture (edges ±10 kb/d, B = 0, Δq = 5); both action signs are exercised (R3-cod_1-17) |`
- **Anchor (BD-174 acceptance):** `IMP-1 computed per season; a seeded large-share fixture refuses 801.`
- **Replacement:** `IMP-1 computed per season with the signed slack; a seeded large-share fixture and the sloped-interior fixture refuse 801; both signs exercised (R3-cod_1-17).`

### FU-16 · `13_partX.md` §66 L591 (G-SP-06) and BD-154 — fractional delay (R3-cod_1-24)
- **Anchor:** `| INV-SP-11 within the BET-SP-06 band |`
- **Replacement:** `| INV-SP-11 within the BET-SP-06 band; fractional dead time is split at delayed setpoint edges (Δt 60, θ 20, τ 30 min gives 0.7364 at the first sample; R3-cod_1-24) |`
- **Anchor (BD-154):** `INV-SP-11 within the BET-SP-6 band;`
- **Replacement:** `INV-SP-11 within the BET-SP-6 band and the 0.7364 fractional-delay witness (R3-cod_1-24);`

### FU-17 · `13_partX.md` §66 L578 — G-SP-01 named fixtures (R3-cod_1-03, -08)
- **Anchor:** `M1: 0 integrity faults in 1,000 natural-frequency world-years |`
- **Replacement:** `M1: 0 integrity faults in 1,000 natural-frequency world-years; both phases carry the named fixtures (a 1 nmol residual split and recombined and opposite-signed carries close in fg; the S = 4 / refractory S = 3 prolongation has zero child-bound violations; R3-cod_1-03, -08) |`

### FU-18 · `08_partV.md` §35.6 L497–L499 — qualifying design (R3-cod_1-11)
- **Anchor:**
  ```markdown
    gap-learning claims (BET-04) count only on parameters marked `IdentifiableWithTest` in `IdentCert` (§24.7), and the
    `TestRun` VOI column is that lever's measurement (`G-SR-IDENT-TEST`).
  ```
- **Replacement:**
  ```markdown
    gap-learning claims (BET-04) count only on parameters marked `IdentifiableWithTest` in `IdentCert` (§24.7), and only
    after the agent completes one qualifying design (every listed purchase delivered and executed, its observations
    released; R3-cod_1-11); that design's `TestRun` VOI column is the lever's measurement (`G-SR-IDENT-TEST`).
  ```

### FU-19 · `08_partV.md` §39.3 L1436 — IMP-1 restatement (R3-cod_1-17)
- **Anchor:** `- **IMP-1 (§28.7).** MX1 is admissible iff s·range_frac < g − margin for every (region, product). Otherwise the`
- **Replacement:** `- **IMP-1 (§28.7).** MX1 is admissible by §28.7's single predicate: the signed per-season slack to the edge of the flat regime, less the worst action toward it, exceeds the margin for every (region, product) (R3-cod_1-17). Otherwise the`

### FU-20 · `15_appendices.md` App. F.5 L679–L681 — IMP-1 restatement (R3-cod_1-17)
- **Anchor:**
  ```markdown
  admissible action range); g = distance of the regional balance from the nearest parity edge (import or export
  parity) as a fraction of D. MX1 is admissible iff for all (r, p): s·range_frac < g − margin. Otherwise FORL-REF-801
  ```
- **Replacement:**
  ```markdown
  admissible action range). The signed slack is the distance from the regional balance to the edge of its flat import
  or export regime, less the worst feasible own action toward that edge, as a fraction of D; it is negative in the
  sloped interior. MX1 is admissible iff for all (r, p) a pre-registered lower-tail bound of the per-season minimum
  slack exceeds the margin, or a validated impact model bounds the price change (§28.7; R3-cod_1-17). Otherwise FORL-REF-801
  ```

### FU-21 · `15_appendices.md` App. F.13 L835–L838, `gen_partXI/beads_b.txt` L214 (BD-148), `14_partXI.md` L1209 — likelihood ratio and low ESS (R3-cod_1-13)
- **Anchor (F.13):**
  ```markdown
  at natural rate p and tilted rate q over T years with k events, w = (p/q)^k·e^{−(p−q)T}; B2 T3 uses p = 0.02/yr and
  q = 0.25/yr. Effective sample size ESS = (Σw)²/Σw², printed ex ante; below 20% ESS only conditional-on-event results
  are reported, and weighted scores never pool with natural-frequency scores.
  ```
- **Replacement:**
  ```markdown
  at natural rate p and tilted rate q over a fixed exposure T with k events, w = (p/q)^k·e^{−(p−q)T}; B2 T3 uses
  p = 0.02/yr and q = 0.25/yr. In general log w = Σ log(h/h′) at tilted events + ∫ (h′ − h) dt over the realized
  at-risk time, with censoring and repair semantics (§25.6; R3-cod_1-13). Effective sample size ESS = (Σw)²/Σw²,
  printed ex ante; below 20% ESS natural-frequency inference is withheld, and only stress-law-labelled or separately
  qualified weighted conditional results are reported; weighted scores never pool with natural-frequency scores.
  ```
- **Anchor (BD-148 acceptance, both files):** `below 20% ESS the result is reported conditional-on-event only.`
- **Replacement:** `below 20% ESS natural-frequency inference is withheld (stress-law-labelled or separately qualified weighted conditional results only); homogeneous, censored first-failure and time-varying-intensity fixtures (R3-cod_1-13).`

### FU-22 · `12_partIX.md` §61.4 L1001–L1002 — lower witness in the gap step (R3-cod_1-20)
- **Anchor:**
  ```markdown
  3. **Gap.** `upper − cᵀx` as an interval. `Bound` is claimed only when the gap is ≤ the declared tolerance (TARGET
     0.05%, or $0.01/bbl equivalent, whichever is tighter on designated fixtures).
  ```
- **Replacement:**
  ```markdown
  3. **Gap.** `upper − cᵀx_w` as an interval, where x_w is a canonical feasible witness of the same model whose
     equalities, limits, integrality and linked quantities are checked exactly (§26.6 step 3). A C1-toleranced primal
     reports its residuals and an open gap; an upper bound below the witness objective fails the checker
     (R3-cod_1-20). `Bound` is claimed only when the gap is ≤ the declared tolerance (TARGET 0.05%, or $0.01/bbl
     equivalent, whichever is tighter on designated fixtures).
  ```

### FU-23 · `12_partIX.md` §60.9 — subcases needed, none minted (R3-cod_1-12, -20, -01)
- Row 201 (`unmeasured_inventory_change`): add a general **zero testable redundancy** subcase for a gross-error test
  with rank(V) = 0. §27.4 uses 201 as the nearest existing no-redundancy code.
- Row 211 (`optimality_bound_unproved`): add a subcase for a **missing canonical feasible witness**, beside
  `dual_unproved` and `mip_gap_open`.
- Code 403 (`release_without_coa`, in 401–408): add a **stale quality generation / exhausted coverage** subcase for
  §20.6.

### FU-24 · `15_appendices.md` App. C.4 — round-3 source note (R3-cod_1-30, -28)
- **Anchor:** the last line of the round-1 errata block, `blending gate relies on the index (§14.10). If the test fails in the cited unit, a corrected source is cited.`
- **Insert after:**
  ```markdown

  **Source notes found in round 3 (Parts III–IV integration).**
  - RR6 §4.9 states that SDA lift rises as temperature approaches critical. Part III §17.7 now marks that direction
    [U] and requires a matched-feed temperature perturbation before any scored SDA lever (R3-cod_1-30). The opposing
    experiment the reviewer cites is not yet verified.
  - RR3's 10–100 FA company-years per machine-day is below the 48–288 implied by E038's 5–30 min per company-year.
    §31.10 keeps RR3's band with its overhead [U] until measured (R3-cod_1-28).
  ```

## 4. Lead notes (not lead questions)

None of the proposals contradicts the spine, so there is no lead question. Three points are for the lead's attention:
1. **Refusal subcases (FU-23).** §27.4 uses 201 for zero testable redundancy. 211 and 403 need named subcases, which
   the §60.9 owner should add (or rule a different code).
2. **New primary citations.** 91 FR 16388, 91 FR 65699, 40 CFR 80.1427(a)(3), 1090.715 and 60.103a(c) are now cited
   as [V, read this round]. Appendix I admits rows only through the RR5 CSV, so no source row was proposed. The eCFR
   point-in-time candidate in §49.2 already covers Parts 60, 80 and 1090.
3. **`SRC:EPA-26` BBD.** The final rule's 9.07 B RINs looks like the post-reallocation BBD volume, which matches the
   plan's 8.86 before reallocation (recomputation 11). Reading Table V.A-1, an image in the rule, would close the [U].

## 5. Assemble output

`cd planning/plan_parts && python3 assemble.py --check-only` (final run, after all edits). Result: 72 sections, none missing,
duplicated or out of order; appendices A–L; parts 0–XI. `check_gates.py`: missing_producer 0, ghost_index_ids 0,
gate_key_not_in_index 0 (the two late producers and eight alias rows it reports predate this round and belong to
the Parts IX–XI integrator):

```text
renames: Docket→Gazette on 0 lines (10 lines kept for review); RightsSet→RightsLabel ×0
sections found 72; missing []; duplicates []; out-of-order []
appendices ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L']; missing []
parts ['# PART 0', '# PART I', '# PART II', '# PART III', '# PART IV', '# PART V', '# PART VI', '# PART VII', '# PART VIII', '# PART IX', '# PART X', '# PART XI']
total lines 20086, bytes 1968542
```

## 6. Agreement

**Wholeheartedly agree:**
- -01: a CoA must certify the material actually lifted.
- -02: non-anticipativity; whole-path recourse is clairvoyance.
- -03: fg is the only integer grain for nmol × pinned weights.
- -04: the D7 exclusion is explicit in (a)(3)(ii).
- -05: the last interval must land in its own period.
- -07: summed heterogeneous duals are not invariant to scaling.
- -08: per-column rounding gives impossible children.
- -09: FE-01 has to hold on re-entry.
- -10 and -11: the correlated-information counterexample is decisive; a fixed-look ratio is not a powered test.
- -13: the fixed-T form is wrong for censored or first-failure clocks.
- -15: ppm cannot be offset by ppm-gal without the gallons.
- -16: the flare and SRU triggers differ in the rule text.
- -17: the unsigned distance admits the very case MX2 exists for.
- -20: a toleranced primal can produce a negative gap.
- -21: CO is not CO₂.
- -22, -23, -24, -27: plain correctness fixes, each with a reproducible witness.

**Somewhat agree:**
- -06: the paired-solve bound is right. Re-deriving the worked example needs paired-solve data the fixture does not
  have, so it was relabelled instead. Backend changes must stay inside OPEN-OWN-17.
- -12: the df, rank and MDB corrections are right. The blanket rejection of Šidák is not: Šidák's inequality covers
  two-sided jointly Gaussian tests under any correlation.
- -14: a governing-edition fixture is right. The proposal's sources did not settle the BBD volume question, which
  remains [U].
- -18: right in substance. The comparative TOY is kept, labelled as zero batch variance, because FOIL-4 depends on
  the contrast.
- -19: the measured-residue component is right. It adds state, so it is frozen at basis admission rather than left
  open.
- -25: right for RP 755 as transcribed. The mixed Normal/Outage case still needs an edition ruling [U].
- -26: right, but the fix is an explicit TOY recognition assumption, not new accounting.
- -28: the arithmetic ceiling is right, but RR3's band is a source figure and is kept until wall time is measured.
- -29: the sub-account is right. It is a schema change, so it is phased at M3 (OPEN-SP-02), not M1.

**Disagree:**
- -30 (in part): the SDA direction was made [U], but the counter-experiment was not cited, because the source could
  not be verified this round. Reversing the sign on an unverified citation would repeat the original error.
- -12 (the Šidák sentence only): see above. Šidák stays the default where it is valid.
