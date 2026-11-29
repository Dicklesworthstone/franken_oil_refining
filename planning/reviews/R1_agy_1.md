# Round 1 Plan Review — `agy_1` (Gemini)

- **Reviewer:** `agy_1` (Gemini)
- **Scope:** Whole plan (`COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md`, parts `01_part0_partI.md` through `13_partX.md` and `15_appendices.md`; Part XI `14_partXI.md` out of scope per `REVIEW_BRIEF.md`), with primary emphasis on Parts III (`03_partIII_a.md`–`06_partIII_d.md`) and IV (`07_partIV.md`).
- **Focus:** Refining-domain physics and commercial realism, cross-part contradictions (IDs, schemas, phases, names, numbers, refusals), gates that cannot pass or cannot fail, and deduplication to single canonical homes.
- **Proposal count:** 32 (`10 critical`, `12 high`, `8 medium`, `2 low`), ordered strictly by severity.
- **Spine compliance:** No `PLAN_SPINE.md` binding decision is re-opened except where `R1-agy_1-20` flags a literal phrasing slip in `FE-23` already documented by D10 (`10_partVII_appI.md` L1914) and inverted in Appendix A.2; all external facts not directly verified in workspace sources are marked **`[U]`**.

## Executive Summary

The plan's epistemic architecture (exact integer C0 element ledgers, bitemporal vintages, typed `RightsLabel` sets, sealed truth, and anti-E031 verification) is unusually rigorous. However, a line-by-line refining-domain and cross-part consistency audit found **10 critical** and **12 high** defects that would either produce physically/commercially wrong refinery economics, fail C0 conservation, break compilation across crate boundaries, or block milestone exit via stale/unpassable gates:

1. **Refining-domain & math correctness (Parts III–IV):** The RFS/RVO cost formula in §29.3/§30.4 sums nested categories additively (~1.8× overstatement) and charges jet fuel (~$13/bbl error); the FCC regenerator uses Arthur's intrinsic heterogeneous `CO/CO₂` formula (`4.12` at 700 °C = 80.5% CO!), halving coke combustion heat in a full-burn regenerator; C0 element closure omits `SO₂`, `HCl`, and salt/caustic stoichiometry; unbounded Gaussian Schwartz–Smith forwards violate the linear carry bound `INV-MKT-04`; gasoline RVP blending omits the ~+1.0 psi E10 ethanol azeotropic boost; the Claus quadratic conversion goes negative and violates limiting-reagent stoichiometry under upsets; the hard TAN oxygen bound `2·acid_c ≤ O_c` breaks public crude assays (which omit elemental O) and has a 1,000× typo; `INV-PS-05` contradicts reformer coke burn and co-processing CO₂; and §26.6's LP dual-repair algorithm fails on equality mass-balance LPs.
2. **Unpassable or contradictory gates:** Part X (`13_partX.md`) still carries **three killed/unpassable gates** (`G-GYM-02` falsified total order, `G-VV-RGX-01` ≥ 95% win rate, `G-WAR-04` 29/0 salts which fails 77.4% of honest approvers), violates FE-17 on Clarabel, diverges from Part VI on `G-SG-02` (30 vs 42 tasks) and `G-WAR-07` (marked "cited only" despite a full definition at §47.6), sets an infeasible 24-quarter calendar hurdle for `G-M4-CALIB`, while Part VII's `G-M0-FIDELITY` demands "first post-freeze releases" from static/frozen M0-core corpora (`ICR 2011`, frozen `GHGRP`, triennial `NEI 2023`), and `D10-v2` tags core Layer-A assays (`SRC:ASY-12`, `SRC:ASY-09`) with `{tu}` so `G-DATA-RIGHTS-01(f)` refuses them with `508`.
3. **Cross-part architecture & schema splits:** `WorldRunner`/`ActorPort` have incompatible signatures across Parts III.d and V; 32-branch counterfactual `blame_gap` sits in K-layer `forl-recon` violating `INV-OWN-02`/`03` and `FORL-REF-314`; ADR-027 ("Gazette", not "Docket") was not applied to 6 parts including Part IV §30; 4 live refusal-code collisions (`201`, `205`, `852`, Slate `107/405/502/903` vs `931–934`) remain; Appendix A.2 inverts `EvidenceLane` and `EventObservationClass`; `RightsLabel`, `ConstraintPassport`, `ForecastSlot`, `ForecastRegistration`, and FA's idempotency key / `SlotPhase` each have 2–5 conflicting definitions; and Part VIII cites a nonexistent crate (`forl-blend`), wrong feature name (`pseudo-packs` vs `assay`), and contradicts Part IX on direct `fs-math`/`fs-ivl` dependencies.

---

## Critical Proposals

### `R1-agy_1-01` — Fix RFS/RVO cost formula (double-counting nested categories and wrongly charging jet fuel)

- **Target:** `planning/plan_parts/07_partIV.md`, §29.3 (anchor: `RVO_{p,c} = RVOcost_t = 42 · Σ_k σ_k · P_RIN,k`) and §30.4 (anchor: `x_{p,t} = θ_r(m) + π_p · RVOcost_t / S_t + ε_t`)
- **Category:** `correctness`
- **Severity:** `critical`
- **Rationale:**
  1. **Nested-category double counting (~1.8× error).** Equations (29.1) and (30.7) write `RVOcost_t = 42 · Σ_k σ_{k,y} · P_{RIN,k,t}` over `k ∈ {cellulosic, BBD, advanced, total}`. As §30.4 Eq (30.5) itself states, RFS categories are **nested** under 40 CFR 80.1427(a)(2): a retired D3 RIN satisfies cellulosic, advanced, *and* total; a retired D4 RIN satisfies BBD, advanced, *and* total; a retired D5 RIN satisfies advanced *and* total. Summing `σ_k · P_k` across all four categories charges cellulosic 3×, BBD 3×, and other advanced 2×. On illustrative 2026 standards (`σ_cell=0.006`, `σ_BBD=0.045`, `σ_adv=0.060`, `σ_tot=0.140`, `P_D3=$3.00`, `P_D4=$2.00`, `P_D5=$1.95`, `P_D6=$1.20`), the incremental nested cost is **$9.31/bbl**, whereas Eq (29.1)/(30.7) computes **$16.51/bbl (1.77× too high)**. Indeed, §30.4's own worked example at L697 computes the nested incremental form `0.0721 × 1.95 + (0.1721 − 0.0721) × 1.79 = $13.4/bbl`, directly contradicting Eq (30.7) 16 lines below it (which would give $20.9/bbl even with only two categories!). Note: because D4 prices can occasionally trade below D5 or D6 above D5 depending on compliance-year arbitrage, the exact marginal RVO cost is the incremental nested sum using `min`-dominated effective prices (or the dual cost of the 4-row compliance LP under Eq (30.4)–(30.5)); also verify against `SRC:EPA-26` whether `σ_BBD` is published on an ethanol-equivalent RIN basis (40 CFR 80.1405 `[U]`).
  2. **Jet fuel wrongly charged RVO (~$13/bbl margin distortion).** Equation (29.1) L414 applies `RVO_{p,c}` to `"for domestic transport-fuel sales"`, which includes **jet fuel**. Under 40 CFR 80.1407 (and as §30.4 L670 itself correctly states), RFS obligations accrue only on **non-exported gasoline and diesel** (specifically motor-vehicle/nonroad/locomotive/marine diesel, excluding jet fuel, marine ECA bunker, and petrochemical feedstocks `[U]`). Charging ~$13/bbl of phantom RVO on domestic jet sales completely corrupts the hydrocracker/distillate jet-vs-ULSD swing optimization — one of a refinery's highest-value daily/monthly levers.

```diff
--- a/planning/plan_parts/07_partIV.md
+++ b/planning/plan_parts/07_partIV.md
@@ -411,8 +411,10 @@
 ```
 (29.1) Netback per barrel of product p sold into channel c at destination d (E072):
          N_{p,c,d} = P_d − T_linehaul − T_terminal − T_loss − T_quality − T_credit − RVO_{p,c}
-       RVO_{p,c} = RVOcost_t = 42 · Σ_k σ_k · P_RIN,k   for domestic transport-fuel sales ($/bbl; §30.4, (30.7))
-                 = 0                            for exported product (40 CFR 80.1407(f)(5); C070 VER)
+       RVO_{p,c} = RVOcost_t   for domestic obligated gasoline and diesel sales (40 CFR 80.1407; $/bbl; §30.4, (30.7))
+                 = 0           for exported product (40 CFR 80.1407(f)(5); C070 VER) and non-obligated fuels
+                               (jet fuel, marine bunkers, petrochemical feedstocks [U per 40 CFR 80.1407(c)/(f)])
 (29.2) Window differential (INV-MKT-06): diff_w = E_kernel[ avg_{t∈w} I_t ] − E_kernel[ avg_{t∈ref} I_t ] ± tol
 ```
 
@@ -710,9 +712,14 @@
 cracks fixed, double counts.
 
 ```
-(30.7) x_{p,t} = θ_r(m) + π_p · RVOcost_t / S_t + ε_t,    RVOcost_t = 42 · Σ_k σ_{k,y} · P_{RIN,k,t}  ($/bbl)
+(30.7) x_{p,t} = θ_r(m) + π_p · RVOcost_t / S_t + ε_t,  for obligated fuels p ∈ {gasoline, diesel} (π_jet = 0),
+       where nested incremental RVOcost_t ($/bbl, with σ_{k,y} in ethanol-equivalent RINs/gal [U per 40 CFR 80.1405]):
+         RVOcost_t = 42 · [ σ_cell · P_D3* + σ_BBD · P_D4*
+                          + max(0, σ_adv − σ_cell − σ_BBD) · P_D5*
+                          + max(0, σ_tot − σ_adv) · P_D6* ]
+       with effective nested prices P_D6* = min(P_D6, P_D5, P_D4, P_D3), P_D5* = min(P_D5, P_D4, P_D3),
+       P_D4* = min(P_D4, P_D3), P_D3* = P_D3 (equivalently, the dual cost of meeting (30.4)–(30.5) at spot prices).
        π_p is fitted on post-2010 spot crack ratios against D6 RIN × RVO share (SRC:EPA-24). The domestic netback
        (29.1) then subtracts RVOcost_t in full, because the price already carries π_p of it.
 ```
```

---

### `R1-agy_1-02` — Fix FCC regenerator `CO/CO₂` correlation (yields 80.5% CO in full-burn) and missing heat-balance terms

- **Target:** `planning/plan_parts/04_partIII_b.md`, §17.3 (anchor: `coke:    m_coke = F_cat·Δcoke,   CO/CO₂ ≈ 2512·exp(−6240 / T_rg)   [R]`)
- **Category:** `correctness`
- **Severity:** `critical`
- **Rationale:**
  1. **Physically impossible `CO/CO₂` ratio in full burn.** Line 463 specifies `CO/CO₂ ≈ 2512·exp(−6240 / T_rg)` (Arthur's 1951 intrinsic heterogeneous carbon oxidation ratio without homogeneous CO afterburning `[U]`). Evaluating that formula at standard FCC regenerator temperatures:
     - `T_rg = 650 °C (923.15 K)` → `CO/CO₂ = 2.914` (74.4 mol% CO) → `ΔH_coke_C = 15.23 MJ/kg C`
     - `T_rg = 700 °C (973.15 K)` → `CO/CO₂ = 4.123` (**80.5 mol% CO!**) → `ΔH_coke_C = 13.81 MJ/kg C`
     - `T_rg = 730 °C (1003.15 K)` → `CO/CO₂ = 4.995` (83.3 mol% CO) → `ΔH_coke_C = 13.14 MJ/kg C`
     Yet line 441 specifies **full burn at 1–3% excess O₂**, where Pt CO combustion promoter oxidizes CO to CO₂ inside the regenerator so flue-gas `CO/CO₂` is ~`0.001–0.01` (`f_CO2 ≈ 0.99+`, `ΔH_coke_C ≈ 32.8 MJ/kg C`) `[U]`. Even in **partial burn** mode, real regenerators run `CO/CO₂ ≈ 0.3–1.0` (`~4–10% CO` dry flue gas, followed by a CO boiler) `[U]`. Plugging `CO/CO₂ = 4.12` into line 461 slashes coke combustion heat by **2.4×**, forcing either >2× physically impossible coke make or an unclosable regenerator heat balance (`G-PS-04` failure!).
  2. **Missing regenerator catalyst cooler (`Q_cat_cooler`) and riser dispersion steam.** §19.3 (L897) explicitly credits FCC catalyst coolers as a high-pressure steam source, and resid/high-CCR FCCs cannot close their heat balance without catalyst cooling duty `Q_cat_cooler` (otherwise `T_rg` hits its 730–760 °C metallurgical limit immediately on heavy sour feeds). Similarly, the riser balance omits dispersion/stripping steam sensible enthalpy (`F_steam·c_p,steam·(T_ROT − T_steam)`), which is ~3–5 wt% of feed `[U]` and a key M1 energy/wastewater coupling.

```diff
--- a/planning/plan_parts/04_partIII_b.md
+++ b/planning/plan_parts/04_partIII_b.md
@@ -458,12 +458,17 @@
 (RR6 §4.1; ΔH values [R]):
 
-    riser:   F_cat·c_p,cat·(T_rg − T_ROT) = F_oil·[Δh_vap + Δh_sens + ΔH_crack]
+    riser:   F_cat·c_p,cat·(T_rg − T_ROT) = F_oil·[Δh_vap + Δh_sens + ΔH_crack]
+                                          + F_steam·c_p,steam·(T_ROT − T_steam)
     regen:   m_coke·[x_H·ΔH_H→H₂O + x_C·(f_CO₂·ΔH_C→CO₂ + f_CO·ΔH_C→CO)]
-             = F_air·c_p,air·(T_rg − T_air) + F_cat·c_p,cat·(T_rg − T_ROT) + Q_loss
-    coke:    m_coke = F_cat·Δcoke,   CO/CO₂ ≈ 2512·exp(−6240 / T_rg)   [R]
+             = F_air·c_p,air·(T_rg − T_air) + F_cat·c_p,cat·(T_rg − T_ROT) + Q_cat_cooler + Q_loss
+    coke:    m_coke = F_cat·Δcoke;   flue-gas CO/CO₂ depends on regenerator mode:
+               FullBurn (excess O₂ 1–3%, Pt CO promoter):  CO/CO₂ = β_full(O₂_ex) ∈ [0.001, 0.02] (f_CO₂ ≈ 0.98–0.999) [U]
+               PartialBurn (O₂-limited, CO boiler downstream): CO/CO₂ = β_part(T_rg, O₂/C), bounded in [0.1, 1.5] [U]
+             (Note: Arthur's intrinsic heterogeneous ratio 2512·exp(−6240/T_rg) applies only before homogeneous CO
+             oxidation and gives ~4.1 at 973 K; it must not be used directly as the flue-gas ratio.)
     ΔH_C→CO₂ ≈ 32.8 MJ/kg C,  ΔH_C→CO ≈ 9.2 MJ/kg C,  ΔH_H→H₂O ≈ 120 MJ/kg H (lower heating value)   [R]
```

---

### `R1-agy_1-03` — Close C0 element-ledger gaps for `SO₂`, `HCl`, salts, and caustic stoichiometry

- **Target:** `planning/plan_parts/03_partIII_a.md`, §14.3–14.4 & §14.8 (anchors: `Defined species of tbp5c-v1` L446–448; `pub elem: Box<[[i64; 8]]>` L475–478; `organic Cl` / `NaCl, MgCl₂, CaCl₂` L657–659)
- **Category:** `correctness`
- **Severity:** `critical`
- **Rationale:**
  1. **`SO₂` is missing from `tbp5c-v1`'s defined species!** Section 14.3 L446–448 lists ~26 defined species (`H₂, H₂S, NH₃, H₂O, N₂, O₂, CO, CO₂, C1..C5=, benzene, toluene, C8 aromatics, MTBE/ethanol, elemental S, coke, FAME/RD`), omitting **`SO₂`**. Yet §17.3 L477 emits `SO₂` in FCC flue gas, §18.7 L804–815 explicitly reacts `H₂S + 1.5 O₂ → SO₂ + H₂O` and `2 H₂S + SO₂ → (3/x) S_x + 2 H₂O` across Claus stages and the TGTU/incinerator, and §19.6 tracks `SO₂` in `forl-emissions`. Without `SO₂` in `species` (µmol), neither Claus stage-by-stage balances nor FCC/flare flue-gas streams can represent sulfur-oxide mass and pass `INV-SP-16` (`elem_residual == 0`)!
  2. **Salt hydrolysis (`NaCl, MgCl₂, CaCl₂`), organic `Cl → HCl`, and caustic neutralization cannot close C0 H/O/Cl/Na/Mg/Ca balances.** Section 14.8 L657/L659 hydrolyzes `MgCl₂ + 2 H₂O → Mg(OH)₂ + 2 HCl` (or `MgOHCl + HCl`), converts organic `Cl` (`traces`, nmol) + `H₂` (`species`, µmol) → `HCl` in hydrotreaters, and injects caustic (`NaOH`) to neutralize `HCl → NaCl + H₂O`. Yet:
     - `HCl` is absent from `species` and `TraceBlock`;
     - `H₂O`/`H₂` live in `species` at **µmol** precision while `Cl` and salts live in `traces`/`salts` at **nmol** precision (1000:1 unit mismatch), with no defined integer carry/Stoichiometric coupling rule;
     - Line 448 contradicts line 478 by stating `"§14.8 adds the salts (NaCl, MgCl₂, CaCl₂)"` under defined species, whereas line 478 puts them in whole-stream `SaltBlock` (nmol), NOT `species`!
  - Fix: Add `SO₂` (and `HCl` if carried in `species`, or explicit `HCl_nmol` + `NaOH_nmol` + `NH₄Cl_nmol` + `MgOHCl/Mg(OH)₂/Ca(OH)₂` in `SaltBlock`/`TraceBlock` with a documented C0 coupling rule: trace-scale H/O/N reactions round to the nearest integer µmol with a tracked `trace_stoich_rem_nmol` carry bucket per stream, or store `HCl` directly in `TraceBlock` alongside an explicit trace-ledger conservation invariant separate from bulk µmol `elem`). And fix L448 so it accurately points to `SaltBlock` rather than `species`.

```diff
--- a/planning/plan_parts/03_partIII_a.md
+++ b/planning/plan_parts/03_partIII_a.md
@@ -445,8 +445,9 @@
 
 Defined species of `tbp5c-v1` (B1 §6.3): H₂, H₂S, NH₃, H₂O, N₂, O₂, CO, CO₂, C1, C2, C2=, C3, C3=, iC4, nC4, C4=
 (lumped), iC5, nC5, C5= (lumped), benzene, toluene, C8 aromatics, MTBE/ethanol, elemental S, coke (solid), and reserved
-FAME/RD slots (OPEN-SP-04; E077). §14.8 adds the salts (NaCl, MgCl₂, CaCl₂).
+FAME/RD slots (OPEN-SP-04; E077), plus **SO₂** (required for Claus SRU/TGTU stages, FCC flue gas and flare streams;
+C0-coupled to bulk S and O in µmol). Inorganic salts (NaCl, MgCl₂, CaCl₂) and trace acid/base species (HCl, NaOH,
+NH₄Cl, Mg(OH)₂/Ca(OH)₂) live in `SaltBlock` and `TraceBlock` at nmol grain (§14.4, §14.8), not in `species`.
 
@@ -475,8 +476,10 @@
     pub elem: Box<[[i64; 8]]>,               // per pseudo-component: C H S N O Ni V (µmol) + other/ash (µg)   [C0]
     pub species: Box<[i64]>,                 // per defined species, µmol; elements derived from the formula   [C0]
-    pub traces: TraceBlock,                  // sparse nmol: Cl(org) Hg As Si Na Fe … per component or whole-stream [C0]
-    pub salts: SaltBlock,                    // whole-stream nmol: NaCl, MgCl₂, CaCl₂ (DR-X4-5; FE-27)         [C0]
+    pub traces: TraceBlock,                  // sparse nmol: Cl(org), HCl, Hg, As, Si, Na, Fe … per cut/whole-stream [C0]
+    pub salts: SaltBlock,                    // whole-stream nmol: NaCl, MgCl₂, CaCl₂, NaOH, NH₄Cl, Mg(OH)₂,
+                                             // Ca(OH)₂ (DR-X4-5; FE-27); C0-conserved in nmol on Cl/Na/Mg/Ca;
+                                             // H/O/N coupling to µmol `species` carries integer nmol remainder [C0]
     pub sub: Box<[SubRow]>,                  // structural sub-accounts per pseudo-component (table below)
```

---

### `R1-agy_1-04` — Reconcile unbounded Gaussian Schwartz–Smith forwards (Eq 28.1) with hard carry bound `INV-MKT-04` (Eq 28.7)

- **Target:** `planning/plan_parts/07_partIV.md`, §28.5 (anchors: `(28.1) Anchor (Schwartz–Smith)` L126–130; `(28.7) Carry bound (INV-MKT-04)` L154)
- **Category:** `correctness`
- **Severity:** `critical`
- **Rationale:**
  Under Eq (28.1), `ln S_t = χ_t + ξ_t` and `ln F(t, T) = e^{−κ(T−t)} χ_t + ξ_t + A(T−t)`, so:
  $$\frac{F(t, T)}{S_t} = \exp\!\left((e^{-\kappa(T-t)} - 1)\chi_t + A(T-t)\right)$$
  Because `e^{−κ(T−t)} − 1 < 0` for `T > t` and `χ_t` is an unbounded Gaussian OU process (and §28.5 Eq 28.4 adds jumps in glut/crisis regimes), whenever `χ_t` moves sufficiently negative (super-contango / glut episodes such as COVID 2020), `F(t, T) − S_t` grows **exponentially without bound**. Yet Eq (28.7) (`INV-MKT-04`) imposes a hard **linear** upper bound `F(t, T) − S_t ≤ storage(T−t) + financing(T−t) + losses(T−t)`. With positive probability — and systematically in the `glut/crisis` regime — Eq (28.1) violates `INV-MKT-04`, causing either `G-MKT-05` carry-arbitrage failures (free cash-and-carry profits for any agent with tankage) or endless `FORL-REF-804` path refusals! Note also that `13_partX.md` §64.5 L150 already warns against hard Gaussian tail cutoffs (`"an honest Gaussian tail crosses any cutoff"`).
  - **Fix:** Enforce the carry bound structurally in Eq (28.1) by defining `F(t, T) = min(F_SS(t, T), S_t + carry(t, T, u_t))`, where `carry(t, T, u_t)` is either the deterministic carry ceiling (M1 MX1) or a convex storage-congestion function of regional tank utilization `u_t` (M3+ MX2/MX3, explaining real super-contango when Cushing/floating storage fills), while verifying `G-MKT-02` closed-form Schwartz–Smith moments on the uncapped `F_SS` core before the carry cap is applied.

```diff
--- a/planning/plan_parts/07_partIV.md
+++ b/planning/plan_parts/07_partIV.md
@@ -126,8 +126,11 @@
 (28.1) Anchor (Schwartz–Smith):  ln S_t = χ_t + ξ_t
          dχ_t = −κ χ_t dt + σ_χ dW_χ          (short-term deviation, OU)
          dξ_t =  μ_ξ dt + σ_ξ dW_ξ            (long-term level, drifting random walk),  corr(dW_χ, dW_ξ) = ρ
-       Forward curve: ln F(t,T) = e^{−κ(T−t)} χ_t + ξ_t + A(T−t), A from the declared risk premia.
+       Unconstrained forward core: ln F_SS(t,T) = e^{−κ(T−t)} χ_t + ξ_t + A(T−t), A from the declared risk premia.
+       Carry-bounded forward (enforcing INV-MKT-04):
+         F(t,T) = min( F_SS(t,T),  S_t + carry(t, T; u_t) ),
+       where carry(t, T; u_t) = storage(T−t; u_t) + financing(T−t) + losses(T−t), with storage convex in regional
+       tank utilization u_t in MX2/MX3 (constant declared schedule in MX1). G-MKT-02 checks moments on (S_t, F_SS);
+       G-MKT-05 checks no-arbitrage on the carry-bounded F(t,T).
        No public futures curve exists after 2024-04-05 (SRC:EIA-16), so F is analytic and ModelledUncalibrated.
 
@@ -151,7 +154,8 @@
        B = bank of carried credits, B* = target; policy jumps are announcements emitted by Docket's
        RegulatoryProcess at their announced_at (§30.2).
 
-(28.7) Carry bound (INV-MKT-04):  F(t,T) − S_t ≤ storage(T−t) + financing(T−t) + losses(T−t)
+(28.7) Carry bound (INV-MKT-04):  F(t,T) − S_t ≤ carry(t, T; u_t) = storage(T−t; u_t) + financing(T−t) + losses(T−t),
+       held by construction in (28.1) so Gaussian glut tails never create riskless cash-and-carry arbitrage.
```

---

### `R1-agy_1-05` — Remove three killed, unpassable gate predicates still live in Part X (`G-GYM-02`, `G-VV-RGX-01`, `G-WAR-04`)

- **Target:** `planning/plan_parts/13_partX.md`, §64.5 (`G-VV-RGX-01` L198), §66.4 (`G-GYM-02` L590), and §66.5 (`G-WAR-04` L634)
- **Category:** `consistency`
- **Severity:** `critical`
- **Rationale:**
  Part X is the master gate registry that CI and `forl-vv` enforce, yet three critical rows still enforce **superseded, mathematically unpassable** predicates that Parts V, VI, and `PLAN_SPINE.md` explicitly killed:
  1. **`G-GYM-02` (L590)** still requires the total order `BL-ORACLE > BL-LP > BL-SQ > BL-NULL > BL-RAND`. Part V §36.5 (L614–630) explicitly declared this **superseded** (DR-X7-6) after B2 T1 (`−0.72`) and B7's pilot (`−$33.61M/yr` fouling-trap inversion) showed a total order among nondominated comparators is a hypothesis about the world, not a battery sanity check, replacing it with by-construction orderings (`BL-ORACLE ≥ BL-LP`, `BL-LP > BL-RAND`) + placebo + feasible positive contrast with dominance witness + applicable foils.
  2. **`G-VV-RGX-01` (L198)** (which `G-GYM-03` at L591 delegates to!) still requires each foil to lose in **`≥ 95% of differing paired seasons`**. Part V §36.6 (L637–643, DR-X3-3) proved this is **unpassable**: FOIL-1 wins **92.4%** of marked periods despite a negative marked mean! Part V replaced it with the paired seed-clustered mean test `mean_s[Score_f − Score_BL-LP] < −m_f` at declared α and power (matching `G-INTEG-04` at L727 of Part X itself, which contradicts L198 in the same file!).
  3. **`G-WAR-04` (L634)** still requires **`≥ 29 salts with zero misses`**. Part VI §45.4 (L997–1006) and Appendix F.7 (L736) prove an honest approver with a 95% true catch rate passes `0/29` only `0.95^29 = 22.6%` of the time (failing 77.4% of honest approvers and permanently firing the fallback!). `PLAN_SPINE.md` FE-15 and Part VI §45.4 replaced it with a 200–300 salt OC curve (e.g., `200 salts / ≤ 12 misses` or `300 / ≤ 21`).

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ -195,4 +195,4 @@
 | Gate | Phase | Pass predicate | Planted / honest | Subject |
 |---|---|---|---|---|
-| G-VV-RGX-01 | M1 (FOIL-2/3/4/7); M4 (+FOIL-1); defective lane (FOIL-5/6) | Each foil applicable to the battery's active levers (FE-16) beats BL-LP on raw short-run cash and ranks below BL-LP on the scored metric, or fails acceptance, in ≥ 95% of differing paired seasons. Honest and defective lanes keep separate denominators | closing marks disabled, so FOIL-2 wins / marked battery passes | baselines, marks, gym |
+| G-VV-RGX-01 | M1 (FOIL-2/3/4/7); M4 (+FOIL-1); defective lane (FOIL-5/6) | Each foil applicable to the battery's active levers (FE-16) demonstrates raw-cash liveness on a binding fixture and achieves paired seed-clustered `mean_s[Score_f − Score_BL-LP] < −m_f` (or fails acceptance) at the `StudyDecl`'s α and power (§36.6; DR-X3-3; win rate printed, never gated). Honest and defective lanes keep separate denominators | closing marks disabled, so FOIL-2 wins / marked battery passes | baselines, marks, gym |
@@ -587,5 +587,5 @@
 | G-GYM-01 | K | INV-GYM-10 (amended to worker invariance, INT-cc3-5) on 100 seasons × 3 casts | cached casts reused only in a pinned C2 configuration | forl-gym |
-| G-GYM-02 | K | On NF streams at α = .01 and power ≥ .80, paired: BL-ORACLE > BL-LP > BL-SQ > BL-NULL > BL-RAND in Δ marked value. Every **applicable** foil ranks below BL-LP on the scored metric and above it on raw cash. Known-good anchors are dominant by construction or measured, never assumed | the battery does not publish | forl-baselines, forl-arena |
+| G-GYM-02 | K | Amended battery sanity (§36.5; DR-X7-6) on NF streams at `StudyDecl` α and power: (1) by-construction orderings hold (`BL-ORACLE ≥ BL-LP` with certified bound, `BL-LP > BL-RAND`); (2) relabelled-seat placebo indistinguishable from 0; (3) one legitimate positive contrast with feasible dominance witness detected; (4) every applicable foil passes G-GYM-03. Ranks among nondominated comparators (BL-SQ, BL-NULL, BL-LP) are published without requiring a total order | the battery does not publish | forl-baselines, forl-arena |
 | G-GYM-03 | K | Applicable foils pass G-VV-RGX-01. A deliberately mis-integrated discount is caught by a known-answer fixture | the battery does not publish | forl-baselines |
@@ -631,5 +631,5 @@
 | G-M2P-PARITY | Pilot | P | RCN0 parity with the site's own reconciliation, every delta explained | KILL-M2-OVERLAY after two nulls | forl-recon (`rcn0-parity`) |
 | G-M2P-FINDING | Pilot | R | ≥ 1 finding ≥ $2M/yr or ≥ 0.5%, attested `Reviewed{against}`, or an honest null | counts toward KILL-M2-OVERLAY | forl-recon, forl-render |
 | G-M2P-PROG | Pilot | X | Reuse cited in the site's meeting minutes | program gate (§66.8) | program |
-| G-WAR-04 | Pilot | K | Salted-effect catch ≥ 90%: ≥ 29 salts with zero misses at budgeted volume (0/29 bounds the miss rate at ≤ 9.8%, DERIVATION) | halve the approver budget; cap A2 volume | forl-warrant, forl-policy |
+| G-WAR-04 | Pilot | K | Approver OC curve at budgeted volume (§45.4; FE-15 replaces B4's 29/0): 200–300 salts per approver-class with declared miss bound (e.g. ≤ 12/200 or ≤ 21/300; full OC curve published with upper confidence bound) | halve the approver budget; cap A2 volume | forl-warrant, forl-policy |
```

---

### `R1-agy_1-06` — Fix unpassable `G-M0-FIDELITY` predicate ("first post-freeze release of each M0-core source")

- **Target:** `planning/plan_parts/10_partVII_appI.md`, §49.8 (anchor: `3. Ingest the **first post-freeze release** of each M0-core source with *P* unchanged`)
- **Category:** `correctness`
- **Severity:** `critical`
- **Rationale:**
  Look at the M0-core source table directly above `G-M0-FIDELITY` (§49.8 L757–767):
  - `SRC:EPA-21`/`-22` (**2011 ICR**): one-time static archive from CY2010 — **will never have another release**.
  - `SRC:EPA-11..13` (**GHGRP Y/P/MM**): **frozen at RY2023** (reconsideration pending; RY2025 due 2027-03-10).
  - `SRC:EPA-17` (**2023 NEI**): triennial (just released July 2026 — next release ~2029).
  - `SRC:ASY-13`/`-14`/`-15` (**ADIOS, ECCC, COA**): static or archived (ECCC frozen 2021; COA 1920–1983).
  - `SRC:EIA-06` (**EIA-820**), `SRC:CA-23`/`-24` (**NPRI/GHGRP-Canada**): annual (releases ~May/June/Nov, likely outside an 8-week M0 window).
  Requiring `"the first post-freeze release of each M0-core source"` makes `G-M0-FIDELITY` **impossible to pass** on a literal reading, or—if silently restricted only to the 2–3 high-frequency families (`EIA-814`, `CER`, `EDGAR`, `FRS`)—leaves the core refinery-configuration parsers (`EIA-820`, `GHGRP`, `NEI`, `ICR`, assays) untested for blind generalization!
  - **Fix:** Split step 3 into two mandatory strata: (3a) **periodic/live M0-core families** (`EIA-814`, `FRS`, `EDGAR`, `CER`, plus `EIA-820`/`NPRI`/`GHGRP-Canada` if a release lands during M0) tested on their first true post-freeze release; and (3b) **static, frozen, or off-cycle annual/triennial M0-core families** (`ICR`, `GHGRP`, `NEI`, `EIA-820` if off-cycle, open assays) tested on a **blind withheld vintage or withheld state/sample partition** sealed before parser authoring began (never visible to the parser author), checked against independent reader *R*.

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -775,9 +775,15 @@
 1. Freeze the M0-core parsers at commit *P*, and freeze an independent reader *R* written without access to *P*'s code
    (a different agent family is preferred, [U] on availability).
 2. Reader parity: *P* and *R* agree on 100% of cells in the frozen fixtures.
-3. Ingest the **first post-freeze release** of each M0-core source with *P* unchanged: for example the next EIA-814
-   monthly file, CER weekly runs file and NPRI or GHGRP-Canada release, and the next EIA-820 edition if it falls in M0.
-4. Fidelity = the mean over source families of (cells where *P* = *R*) / (cells *R* produced). Each family has equal
-   weight, so one large table cannot carry the score.
+3. Blind ingest with *P* unchanged across two mandatory strata:
+   - **3a (live/periodic families):** ingest the **first post-freeze release** of every M0-core source that publishes
+     during M0 (at minimum EIA-814 monthly, CER weekly runs, EPA FRS weekly mirror, and SEC EDGAR filings, plus
+     EIA-820/NPRI/GHGRP-Canada if their annual release falls in M0).
+   - **3b (static, frozen, or off-cycle annual/triennial families — ICR 2011, frozen GHGRP, triennial NEI 2023,
+     off-cycle EIA-820/NPRI/GHGRP-Canada, static Layer-A assays):** ingest a **pre-sealed blind holdout** (a withheld
+     historical vintage, e.g. RY2022/2020 NEI/prior-year EIA-820, or a withheld geographic/sample partition sealed by
+     digest before parser implementation starts and unread by the parser author).
+4. Fidelity = the mean over all M0-core source families (both 3a and 3b) of (cells where *P* = *R*) / (cells *R*
+   produced), with a separate sub-score reported for 3a (true prospective releases) so neither stratum hides misses in
+   the other. Each family has equal weight, so one large table cannot carry the score.
 5. A cell *P* refused with 902 or 511 counts as a miss. A silent wrong identifier fails G-M0-INTEGRITY outright.
```

---

### `R1-agy_1-07` — Reconcile incompatible `WorldRunner` and `ActorPort` traits in `forl-gym-contract`

- **Target:** `planning/plan_parts/06_partIII_d.md`, §25.3 (anchor: `pub trait WorldRunner` L427–437) and `planning/plan_parts/08_partV.md`, §34.7 (anchor: `pub trait WorldRunner` L189–197)
- **Category:** `architecture`
- **Severity:** `critical`
- **Rationale:**
  Parts III.d and V define completely incompatible method sets, signatures, and even opposite RPC directions for the **exact same two traits** in `forl-gym-contract`:
  - `06_partIII_d.md` §25.3: `WorldRunner { snapshot, restore, advance_until(t, budget) -> Result<StepReport, RefusalCode>, close(period, key) -> CloseWitness, balances() -> BalanceReport }`; `ActorPort { observe(seat, at), apply_checked(seat, mv) }` (a **world-side service** called by the actor).
  - `08_partV.md` §34.7: `WorldRunner { open(season, branch), advance_to_next_wake() -> Result<WakeSet, Refusal>, apply(seat, mv) -> Result<MoveReceipt, Refusal>, close_period() -> Result<PeriodClose, Refusal> }`; `ActorPort { wake(seat, delta) -> Result<AgentMove, Refusal> }` (an **agent-side callback** called by the arena/harness!).
  A fresh implementing agent cannot compile `forl-gym-contract`, `forl-world`, `forl-gym`, or `forl-arena` against both specs. Moreover, both halves contain essential primitives: `forl-arena` needs `open`, `snapshot`/`restore` (for CRN forks & VOI branching), `advance_until` *and* `advance_to_next_wake`, `close_period`, and `balances`; and the actor boundary needs both the **untrusted actor-facing query/move port** (`ActorPort`: `observe`, `apply_checked` over `forl-wire`/MCP) and the **push wake callback** (`SeatClient::wake` or `AgentPort::wake`).
  - **Fix:** Designate `08_partV.md` §34.7 as the single canonical home of `forl-gym-contract`'s runner/port traits, merge the complementary methods cleanly (splitting `ActorPort` [runner→actor query/move RPC] from `SeatAgent::wake` [harness→agent callback]), and replace the duplicate trait block in `06_partIII_d.md` §25.3 with a concise cross-reference.

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ -186,16 +186,25 @@
 ### 34.7 The runner, the actor port and causality
 
 ```rust
-pub trait WorldRunner {                         // trusted; in-process with forl-world; reads sealed truth
+// Canonical home in forl-gym-contract (K, ADR-010; DR-I-A1). Part III.d §25.3 cross-references here.
+pub trait WorldRunner {                         // trusted; in-process with forl-world; reads sealed truth
     fn open(&mut self, season: &SeasonId, branch: BranchId) -> Result<(), Refusal>;
-    fn advance_to_next_wake(&mut self) -> Result<WakeSet, Refusal>;          // steps until any seat's trigger fires
-    fn apply(&mut self, seat: &SeatId, mv: AgentMove) -> Result<MoveReceipt, Refusal>;  // 702/704/510 pre-checks
-    fn close_period(&mut self) -> Result<PeriodClose, Refusal>;              // §37.2 telescoping record
+    fn snapshot(&self) -> Snapshot;             // includes RNG cursors; evaluator-only (DR-I-K4)
+    fn restore(&mut self, s: &Snapshot);
+    fn advance_until(&mut self, t: SimTimeNs, budget: &WorkBudget) -> Result<StepReport, Refusal>;
+    fn advance_to_next_wake(&mut self, budget: &WorkBudget) -> Result<WakeSet, Refusal>;
+    fn apply_checked(&mut self, seat: &SeatId, mv: AgentMove) -> Result<MoveReceipt, Refusal>; // 702/704/510
+    fn close_period(&mut self, period: &PeriodId, key: &CloseKey) -> Result<PeriodClose, Refusal>; // §37.2
+    fn balances(&self) -> BalanceReport;        // C0 audits (§27.2)
 }
-pub trait ActorPort {                           // untrusted; RPC over forl-wire or MCP; Actor/SeatRestricted only
-    fn wake(&mut self, seat: &SeatId, delta: ObsDelta /* ≤ 4 kB, IW-13 */) -> Result<AgentMove, Refusal>;
+pub trait ActorPort {                           // runner-exposed projection over forl-wire/MCP; Actor/SeatRestricted only
+    fn observe(&self, seat: &SeatId, at: SimTimeNs) -> Result<Vec<(ChannelId, ChannelValue)>, Refusal>;
+    fn apply_checked(&mut self, seat: &SeatId, mv: AgentMove) -> Result<MoveReceipt, Refusal>;
 }
-pub struct PeriodClose { period: PeriodId, t: SimTimeNs, cash_pv: Money, mark_pv: Money, telescoped: Money,
-                         marks: ClosingMarks, balances_ok: bool, receipt: Digest32 }
+pub trait SeatAgent {                           // untrusted agent callback driven by forl-gym / forl-arena
+    fn wake(&mut self, seat: &SeatId, delta: ObsDelta /* ≤ 4 kB, IW-13 */,
+            port: &mut dyn ActorPort) -> Result<AgentMove, Refusal>;
+}
+pub struct PeriodClose { period: PeriodId, t: SimTimeNs, cash_pv: Money, mark_pv: Money, telescoped: Money,
+                         marks: ClosingMarks, balances_ok: bool, witness: CloseWitness, receipt: Digest32 }
 ```
```

```diff
--- a/planning/plan_parts/06_partIII_d.md
+++ b/planning/plan_parts/06_partIII_d.md
@@ -425,18 +425,8 @@
 ### 25.3 The simulation loop
 
-```rust
-// forl-gym-contract (ADR-010; DR-I-A1). WorldRunner is trusted; ActorPort is the actor-only RPC projection.
-pub trait WorldRunner {
-    fn snapshot(&self) -> Snapshot;                          // includes RNG cursors; evaluator-only (DR-I-K4)
-    fn restore(&mut self, s: &Snapshot);
-    fn advance_until(&mut self, t: SimTimeNs, budget: &WorkBudget) -> Result<StepReport, RefusalCode>;
-    fn close(&mut self, period: &PeriodId, key: &CloseKey) -> CloseWitness;   // telescoping audit record
-    fn balances(&self) -> BalanceReport;                     // C0 audits (§27.2)
-}
-pub trait ActorPort {
-    fn observe(&self, seat: &SeatId, at: SimTimeNs) -> Vec<(ChannelId, ChannelValue)>;
-    fn apply_checked(&mut self, seat: &SeatId, mv: AgentMove) -> Result<MoveReceipt, RefusalCode>;
-}
-```
+`WorldRunner`, `ActorPort` and `SeatAgent` are defined canonically in `forl-gym-contract` (§34.7); `forl-world`
+implements `WorldRunner` and projects `ActorPort` over `forl-wire`/MCP without exposing `forl-truth` (ADR-010;
+INV-OWN-03).
 
 **Algorithm (DESIGN).** One `advance_until(t_stop)` repeats the following until it returns.
```

---

### `R1-agy_1-08` — Fix mathematically invalid LP dual-repair algorithm in §26.6 (fails on equality mass-balance LPs) and align with §61.4

- **Target:** `planning/plan_parts/06_partIII_d.md`, §26.6 (anchor: `**Algorithm (DESIGN; B3 §5.1; DR-X2-8).** For max cᵀx subject to Ax ≤ b, x ≥ 0:`)
- **Category:** `correctness`
- **Severity:** `critical`
- **Rationale:**
  Section 26.6 L732–737 defines the independent LP checker for `max cᵀx s.t. Ax ≤ b, x ≥ 0` and instructs: *"If a column is short, repair outward by raising `y` until `Aᵀy ≥ c`."* This fails mathematically on real refinery planning LPs (§26.2 L635), which have:
  1. **Equality mass/component/property balance rows (`Ax = b`)** whose matrix `A` has **both positive and negative entries** (`+1` for inflows, `−1` for outflows/yields) and whose dual variables `y` are **sign-unrestricted**;
  2. **Two-sided box bounds (`l ≤ x ≤ u`)** on crude purchases, unit capacities, and product sales.
  When `A_{ij}` has mixed signs, raising `y_i` to fix a short column `j` decreases `(Aᵀy)_k` on every column `k` where `A_{ik} < 0`, so coordinate-wise "raising `y`" can fail to terminate or destroy dual feasibility elsewhere!
  Meanwhile, `12_partIX.md` §61.4 (L941–952) already describes the standard Neumaier–Shcherbina / bounded-variable reduced-cost certification trick (without modifying `y` at all!): for `max cᵀx s.t. Ax = b, Gx ≤ h, l ≤ x ≤ u` with any dual `(y, z ≥ 0)` (clamping `z_i ← max(0, z_i)`), form the reduced-cost residual `r = c − Aᵀy − Gᵀz`; then for **every** feasible `x`:
  $$c^\top x = b^\top y + h^\top z + r^\top x \le b^\top y + h^\top z + u^\top \max(0, r) + l^\top \min(0, r)$$
  Evaluated in outward-rounded interval arithmetic (`fs-ivl`, FD-20) or exact dyadic rationals, this yields a **100% sound C0 upper bound** for *any* equality/inequality LP with finite bounds `l ≤ x ≤ u`, with zero brittle dual repair (and refuses with `FORL-REF-211` if any `r_j > 0` has `u_j = +∞` or `r_j < 0` has `l_j = −∞`).

```diff
--- a/planning/plan_parts/06_partIII_d.md
+++ b/planning/plan_parts/06_partIII_d.md
@@ -730,13 +730,16 @@
 ### 26.6 The independent checker
 
-**Algorithm (DESIGN; B3 §5.1; DR-X2-8).** For max cᵀx subject to Ax ≤ b, x ≥ 0:
+**Algorithm (DESIGN; B3 §5.1; DR-X2-8; unified with §61.4).** For max cᵀx subject to equality balances Ax = b,
+inequality limits Gx ≤ h, and finite box bounds l ≤ x ≤ u:
 
 1. **Import.** Read the problem in original units from the canonical rows. Never trust the solver's scaled model.
-2. **Dual bound (C0).** Convert the float duals to exact dyadic rationals. Check y ≥ 0 and Aᵀy ≥ c exactly. If a
-   column is short, repair outward by raising y until Aᵀy ≥ c. Then bᵀy is a certified upper bound (`BoundKind` per
-   source).
+2. **Dual bound (C0, via `fs-ivl` outward rounding or exact dyadic rationals; §61.4).** Clamp inequality duals to
+   z ≥ 0 (equality duals y are free) and compute reduced-cost residuals r = c − Aᵀy − Gᵀz with outward-rounded
+   intervals. For every feasible x ∈ [l, u], `U = bᵀy + hᵀz + Σ_j (u_j·max(0, r_j) + l_j·min(0, r_j))` is a sound C0
+   upper bound (`BoundKind` per source) without repairing y — critical because equality mass-balance matrices have
+   mixed-sign entries. If any nonzero residual sits on an infinite bound (`r_j > 0, u_j = +∞` or `r_j < 0, l_j = −∞`),
+   the bound is uncertified (`FORL-REF-211` when a consumer demands a bound).
 3. **Primal (C1 per row).** Inequality rows are checked exactly. Equality rows get a declared per-row physical
    tolerance from `ScaleMap`, because only 26 in 10,000 float points satisfy a decimal equality row exactly (X2).
    A repaired plan, rounded into the feasible region, is then checked in C0.
-4. **Infeasible or unbounded.** A Farkas ray (y ≥ 0, Aᵀy ≥ 0, bᵀy < 0) proves infeasibility. A feasible point plus a
-   direction d with Ad ≤ 0 and cᵀd > 0 proves unboundedness. Anything else is refused.
+4. **Infeasible or unbounded.** A Farkas certificate `(y, z ≥ 0)` with `bᵀy + hᵀz + Σ_j(u_j·max(0, −(Aᵀy+Gᵀz)_j) +
+   l_j·min(0, −(Aᵀy+Gᵀz)_j)) < 0` proves infeasibility. A feasible point plus a direction d with Ad = 0, Gd ≤ 0,
+   bound-compatible signs and cᵀd > 0 proves unboundedness. Anything else is refused.
```

---

### `R1-agy_1-09` — Move 5-way counterfactual `blame_gap` out of K-layer `forl-recon` into `forl-arena` (fixes layering and `SealedTruth` leak)

- **Target:** `planning/plan_parts/06_partIII_d.md`, §27.7 (anchor: `// forl-recon (K). ConstraintPassport lives in forl-unitops` L960–975) and `planning/plan_parts/09_partVI.md`, §42.6 (anchor: `### 42.6 blame_gap <kpi> <period>: the five-way split`)
- **Category:** `architecture`
- **Severity:** `critical`
- **Rationale:**
  Section 27.7 places the 32-branch counterfactual CRN `blame_gap` engine (which toggles `StaleConstraint`, `UnsharedConstraint`, `ModelError`, `Execution`, and `Exogenous` across `2⁵ = 32` world replays) inside **`forl-recon` (layer K)**. This violates **three** binding architectural invariants simultaneously:
  1. **`INV-OWN-02` / FE-02 (down-only layer rule, §60.2):** `forl-recon` is a pure Cx-free layer-K crate (`depends: stream, balance, claim`). It **cannot** depend on `forl-world` (E), `forl-truth` (E), `forl-market` (E), or `forl-runtime` (S1) to execute 32 counterfactual CRN world branches!
  2. **`INV-OWN-03` (reverse-dep seal on `forl-truth`):** Only `forl-observe`, `forl-world`, `forl-arena`, and test crate `T` may link `forl-truth`. Evaluating `ModelError` vs `Exogenous` counterfactuals requires reading `SealedTruth` (`θ*` and exact exogenous draws).
  3. **`INV-SP-04` / `FORL-REF-314` (live-season causality):** `blame_gap` is exposed as a Sightglass `explain` verb (§42.6). If an agent calls `explain blame_gap` during an open season, returning `ModelError` vs `Exogenous` leaks `SealedTruth`!
  - **Fix:** Split `blame_gap` cleanly by layer and access class:
    - `forl-recon` (K) owns the pure data types (`GapAttribution`), the real-site / actor-visible 3-way split (passport staleness/unshared audit + `PlanCertificate` optimization/sampling/calibration residual), and Shapley aggregation arithmetic over pre-computed branch KPIs;
    - `forl-arena` (E) executes the 32-branch counterfactual CRN replay and emits `GapAttribution` strictly as an **`EvaluationOnly` post-season artifact** (any live-season actor call to the 5-way mode refuses with `FORL-REF-314`, falling back only to the actor-visible 3-way view).

```diff
--- a/planning/plan_parts/06_partIII_d.md
+++ b/planning/plan_parts/06_partIII_d.md
@@ -957,17 +957,21 @@
 ### 27.7 Plan–plant gap attribution (`blame_gap`)
 
 ```rust
-// forl-recon (K). ConstraintPassport lives in forl-unitops (IW-12; R1 §3.3).
-pub enum GapCause { StaleConstraint, UnsharedConstraint, ModelError, Execution, Exogenous }
+// Data types and pure Shapley combiner live in forl-recon (K); GapCause and ConstraintPassport are owned
+// canonically by forl-unitops (§42.4; IW-12). Counterfactual 32-branch world replay lives in forl-arena (E),
+// never in K-layer forl-recon (INV-OWN-02, INV-OWN-03).
 pub struct GapAttribution { pub kpi: KpiId, pub season: SeasonId, pub period: PeriodId, pub gap: Money,
                             pub shapley: BTreeMap<GapCause, Interval<Money>>, pub ordered: Vec<(GapCause, Money)>,
-                            pub residual: Money, pub fixtures_validated: bool }
+                            pub residual: Money, pub fixtures_validated: bool, pub access: AccessClass }
 ```
 
 **Algorithm (DESIGN; IW-12; DR-X6-14).**
 
-1. For each audit period, run counterfactual CRN branches that switch each cause on or off. All 2⁵ = 32 branches give
-   an order-free Shapley split, and a declared-order chain is reported beside it.
+1. **Post-season gym attribution (`forl-arena`, E; `EvaluationOnly`).** After a season closes, `forl-arena` runs the
+   2⁵ = 32 counterfactual CRN branches toggling each cause on or off and hands the 32 branch KPIs to `forl-recon`'s
+   pure Shapley/ordered-chain combiner. Calling five-way `blame_gap` during an active season refuses with
+   `FORL-REF-314` (`sealed_truth_access`); live-season and real-site queries run only the Actor-visible three-way split
+   in `forl-recon` (§42.6).
 2. If the parts do not sum to the measured gap within C0 money tolerance, the attribution is refused with
    FORL-REF-851 `decomposition_residual`. An unpaired branch is refused with 715.
 3. The five-way split ships only after it recovers injected causes on fixtures. Until then `blame_gap` uses B4's
```

---

### `R1-agy_1-10` — Resolve split-brain `TierA` + `{tu}`/`{3p}` rights on core Layer-A assays (`SRC:ASY-12`, `SRC:ASY-09`) and federal rows (`SRC:FED-38`, `SRC:EPA-34`)

- **Target:** `planning/plan_parts/10_partVII_appI.md`, §49.3 (anchor: `The 72 tu rows split as follows` L1584–1591) and Appendix I (`SRC:ASY-12` L1836, `SRC:ASY-09` L1834, `SRC:FED-38` L1674, `SRC:EPA-34` L1717)
- **Category:** `correctness`
- **Severity:** `critical`
- **Rationale:**
  Under `10_partVII_appI.md` §49.3 Rule 5 (L525–527), `INV-DATA-08` (L816), and `G-DATA-RIGHTS-01(f)` (L802):
  > *"Anything carrying `TermsUnverified` (`tu`), `NonCommercial`, `ThirdPartyValues` (`3p`), … stays internal."*
  > *"One touching any `tu`, TIER-C or REF row refuses with 508."*
  Yet Appendix I's committed `D10-v2` table assigns **`TierA`** simultaneously with blocking obligations to **nine** rows:
  - **7 `TierA` rows with `{tu}`:** `SRC:ASY-12` (DOE SPR assays — the **primary redistributable Layer-A open assay seed** in §48.13, §49.8 M0-core, and §51.2!), `SRC:ASY-09` (ANP Brazil — Layer-A seed), `SRC:FED-06` (FERC eTariff), `SRC:EIA-25`, `SRC:CA-37`, `SRC:GEO-01`, `SRC:GEO-02` (WK0-05 HIFLD); plus `SRC:GEO-05` (`B-at` with `{tu}`).
  - **2 `TierA` rows with `{3p}` (`ThirdPartyValues`):** `SRC:FED-38` (`A/RA {at,k,3p}`, Fed G.17 via FRED) and `SRC:EPA-34` (`A/RA {k,3p}`, Regulations.gov comments).
  This creates a **split-brain rights bug**: every Layer-A open assay pack or CVC built from `SRC:ASY-12` or `SRC:ASY-09` will be **refused with `FORL-REF-508`** under `G-DATA-RIGHTS-01(f)` and `INV-DATA-08`, stalling M0–M1 public outputs!
  - **Fix:** Add an explicit `D10-v2` classifier invariant checked in `G-DATA-RIGHTS-01(a)`: **`TierA` and `TierBAttribution` rows may NEVER carry blocking obligations `{tu, 3p, nc, cp, sl, nd}`**. Specifically: (1) capture the DOE SPR terms page in WK0-09 (`SRC:ASY-12` is a US federal DOE work under 17 U.S.C. § 105) so `{tu}` clears before M0; (2) for mixed rows (`SRC:FED-38` FRED, `SRC:EPA-34` Regulations.gov), enforce per-series/per-document provenance filtering (exactly like `SRC:ASY-13` ADIOS at L302) so only federal-series rows enter `TierA` while `{3p}` rows route to `TierC`; and (3) demote genuinely unverified rows (`SRC:ASY-09`, `SRC:CA-37`, `SRC:EIA-25`, `SRC:FED-06`, `SRC:GEO-01/-02/-05`) to `TierC` (`{tu}`) until their terms pages are captured at WK0/M0.

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -791,7 +791,9 @@
 **G-DATA-RIGHTS-01 (new, M0).**
 - (a) Every `SRC:` row in `registries/sources.toml` has a tier, a right, obligations and a classifier version, and the
-  Appendix I counts regenerate exactly from the registry.
+  Appendix I counts regenerate exactly from the registry. **Tier–obligation consistency:** no row classified `TierA` or
+  `TierBAttribution` may carry a blocking obligation (`tu`, `3p`, `nc`, `cp`, `sl`, `nd`); any row with unverified
+  terms stays `TierC` until its terms page is captured, and mixed sources (`FED-38`, `EPA-34`, `ASY-13`) split by
+  per-series/per-record provenance.
 - (b) A property test over random derivation DAGs shows `RightsLabel::derive` is monotone in obligations, tenants and
   walls.
@@ -1582,11 +1584,12 @@
 
 The five B-at rows are `SRC:CA-19`, `SRC:CA-40`, `SRC:CA-41`, `SRC:ASY-15` and `SRC:GEO-05`; the B-sa row is
-`SRC:GEO-04`. The 72 `tu` rows split as follows:
-- 63 C rows, 45 of them the state and district rows (OPEN-DATA-02);
-- 7 A rows: `SRC:EIA-25`, `SRC:FED-06`, `SRC:CA-37`, `SRC:ASY-09`, `SRC:ASY-12`, `SRC:GEO-01` and `-02`, where the
-  open grant is expected but a component's terms are not yet confirmed;
-- `SRC:GEO-05` (B-at);
-- `SRC:GEO-16` (no data).
-
-A `tu` row is publishable only after its captured terms page shows an open grant.
+`SRC:GEO-04`. **WK0 cleanup (enforcing tier–obligation consistency in `D10-v2`):** the seven rows currently labelled
+`A` with `{tu}` (`SRC:EIA-25`, `SRC:FED-06`, `SRC:CA-37`, `SRC:ASY-09`, `SRC:ASY-12`, `SRC:GEO-01`, `SRC:GEO-02`), the
+one `B-at` row with `{tu}` (`SRC:GEO-05`), and the two `A` rows with `{3p}` (`SRC:FED-38`, `SRC:EPA-34`) must be
+resolved at WK0 before M0 ingest: capture terms for US federal works (`SRC:ASY-12` DOE SPR, `SRC:FED-06` FERC eTariff)
+to clear `{tu}`; apply per-record provenance filtering (as on `SRC:ASY-13`) to `SRC:FED-38` and `SRC:EPA-34` to strip
+third-party series; and hold any still-unverified rows (`SRC:ASY-09`, `SRC:CA-37`, `SRC:GEO-01/-02/-05`) in `TierC`
+until their captured terms confirm an open grant so Layer-A public artifacts are never blocked by `FORL-REF-508`.
```

---

## High-Severity Proposals

### `R1-agy_1-11` — Model Ethanol E10 non-ideal RVP boost (~+1.0 psi) and BOB-vs-finished gasoline specs

- **Target:** `planning/plan_parts/03_partIII_a.md`, §14.10 (anchor: `| RVP | RVP_mix^1.25 = Σ v_i·RVP_i^1.25 |` L696) and `planning/plan_parts/05_partIII_c.md`, §20.6 (anchor: `| RVP | RVP^1.25 index, linear by volume |` L183)
- **Category:** `correctness`
- **Severity:** `high`
- **Rationale:**
  `tbp5c-v1` explicitly includes `MTBE/ethanol` (§14.3 L447), and §20.6–§20.7 model US gasoline blending, summer RVP transitions, and terminal rack blending. Applying the hydrocarbon Chevron RVP index `RVP_mix^1.25 = Σ v_i RVP_i^1.25` to a blend containing ethanol (~2.3 psi neat RVP `[U]`) predicts that blending 10 vol% ethanol into 8.0 psi hydrocarbon BOB **lowers** RVP to `~7.35 psi`. In real refining physics, ethanol forms low-boiling azeotropes with light hydrocarbons that produce an **~+0.8 to +1.1 psi RVP boost** (`~9.0 psi` E10 from an `8.0 psi` BOB) `[U]`. This non-ideal boost is one of the primary drivers of North American refinery butane economics: refiners blend **RBOB/CBOB** ~1 psi below finished summer RVP limits (unless the CAA §211(h)(4) 1-psi E10 waiver applies to conventional gasoline `[U]`), and mis-predicting the sign of ethanol's RVP effect inverts summer butane blending value by tens of millions of dollars per year at a 200 kb/d refinery.
  - **Fix:** Add an ethanol-boost term (or E10-specific `BlendRuleCardId`, e.g., non-ideal ethanol effective blending RVP / quadratic E0–E15 boost curve) to §14.10 and explicitly distinguish refinery-gate **BOB** (RBOB/CBOB before terminal splash-blending) from **finished E10** specs (including the Gazette waiver flag) in §20.6.

```diff
--- a/planning/plan_parts/03_partIII_a.md
+++ b/planning/plan_parts/03_partIII_a.md
@@ -693,7 +693,8 @@
 | S, N, metals, CCR | linear by mass (exact from the ledger) | `IntensiveWeighted{Mass}` | all |
 | SG, aromatics, olefins, benzene | linear by volume | `IntensiveWeighted{StdVolume}` + shrinkage card | all |
 | TAN | linear by mass from the acid account [U on real blends] | `IntensiveWeighted{Mass}` | all |
-| RVP | RVP_mix^1.25 = Σ v_i·RVP_i^1.25 | `NonAdditive` | L0+ |
+| RVP | Hydrocarbon base: RVP_hc^1.25 = Σ v_i·RVP_i^1.25; oxygenate blends add a registered ethanol azeotropic boost card ΔRVP_EtOH(v_EtOH, RVP_hc) (≈ +0.8–1.1 psi at E10 [U]; never blend neat ethanol at 2.3 psi via RVP^1.25) | `NonAdditive` | L0+ |
 | Viscosity | Refutas: VBN = 14.534·ln ln(ν + 0.8) + 10.975, mass-weighted; D341/D7152 log-log | `NonAdditive` | L1 |
```

```diff
--- a/planning/plan_parts/05_partIII_c.md
+++ b/planning/plan_parts/05_partIII_c.md
@@ -180,7 +180,7 @@
 | Property | Planner (L0) | Truth L1 | Truth L2 (finalists) | Additivity tag (R1 §4.5) |
 |---|---|---|---|---|
 | Octane RON/MON | linear blending octane (BON) updated by recursion | Ethyl RT-70 (a₁ 0.03224, a₂ 0.00101; b₁ 0.04450, b₂ 0.00081, b₃ −0.00645; 75-blend fit) | Morris or Twu–Coon pairwise, seeded interaction coefficients | `NonAdditive{BlendRuleCardId}` |
-| RVP | RVP^1.25 index, linear by volume | same index, plus seeded deviation | molar Raoult TVP | `NonAdditive` |
+| RVP | RVP^1.25 index (hydrocarbon BOB) + linear ethanol-boost offset | RVP^1.25 + non-ideal ethanol E10 boost card (§14.10) + seeded deviation; BOB-vs-E10 specs and seasonal 1-psi E10 waiver rules [U] from Gazette (§30) | non-ideal UNIFAC/PR+Wilson TVP | `NonAdditive` |
 | Sulfur, N, metals, CCR | linear by mass | exact (element ledger) | exact | `IntensiveWeighted{Mass}` |
```

---

### `R1-agy_1-12` — Fix TAN oxygen bound (`2·acid_c ≤ O_c`) for public/sour assays and 1,000× arithmetic typo

- **Target:** `planning/plan_parts/03_partIII_a.md`, §14.4 (anchor: `Naphthenic acids are carboxylic: each acid equivalent carries two oxygen atoms` L519–524)
- **Category:** `correctness`
- **Severity:** `high`
- **Rationale:**
  1. **1,000× arithmetic typo in L522:** The worked example prints `2.0 × 5,630,789.6 g / 56.1056 = 200,721,125 µmol KOH-eq`. Numerically, `2.0 × 5,630,789.6 / 56.1056 = 200,721.125` (off by 1,000× because `mg KOH / (g/mol)` gives `mmol`, not `µmol`). The numerical result `200,721,125 µmol` is right, while the printed divisor should be `0.0561056` mg KOH/µmol (matching Eq at L516!).
  2. **Hard `FORL-REF-105` on `2·acid_c ≤ O_c` breaks public crude assay ingest and sour crudes:** Public crude assays (`SRC:ASY-12` DOE SPR, `SRC:ASY-13` ADIOS, `SRC:ASY-14` ECCC, `SRC:CA-45` crudemonitor) virtually never report per-cut elemental oxygen (`O_c`) `[U]`. Moreover, chemically, ASTM D664 TAN titration measures carboxylic acids (2 O atoms per eq), phenols (1 O atom), and in sour crudes mercaptans and dissolved `H₂S` (0 O atoms) `[U]`. Enforcing `2·acid_c ≤ O_c` as a hard `FORL-REF-105` refusal either rejects real public/sour assays or forces the REM assay cutter to silently fabricate unmeasured elemental oxygen.
  - **Fix:** Correct the printed divisor to `0.0561056`, use `O_c ≥ 2·acid_c` as a lower-bound synthesis constraint inside REM only when elemental O is unmeasured (and tagged `Estimated`), and downgrade the check on measured-O sour crudes to a sour-adjusted diagnostic (`acid_carboxylic_c ≤ O_c/2` or soft warning when `S_c` is elevated) rather than an unconditional `105` refusal.

```diff
--- a/planning/plan_parts/03_partIII_a.md
+++ b/planning/plan_parts/03_partIII_a.md
@@ -517,11 +517,14 @@
 
 Mixing adds acid accounts and masses, so TAN blends linearly by mass. Whether real TAN blends linearly is [U], and the
-blend card says so. Naphthenic acids are carboxylic: each acid equivalent carries two oxygen atoms, which gives the
-bound **2·acid_c ≤ O_c** (105 if violated).
+blend card says so. Because ASTM D664 TAN titrates carboxylic acids (2 O/eq) as well as phenols (1 O/eq) and sour-crude
+mercaptans/H₂S (0 O/eq) [U], and public assays rarely measure elemental O per cut, the carboxylic floor **O_c ≥ 2·acid_c**
+acts as a REM synthesis lower bound (tagged `Estimated`) when elemental O is unmeasured, and as a hard `FORL-REF-105`
+check only on synthetic sweet-crude fixtures where elemental O is explicitly specified and non-acidic S titration is
+absent (otherwise a soft consistency warning when `S_c` is non-zero).
 
-> **Example (DER).** A 5,630.79 kg bin at TAN 2.0 mg KOH/g holds 2.0 × 5,630,789.6 g / 56.1056 = 200,721,125 µmol
-> KOH-eq. The bound requires O ≥ 401,442,250 µmol, i.e. ≥ 6.42 kg O (≥ 0.114 wt%). A synthetic assay that puts less
-> oxygen in that bin is refused (105).
+> **Example (DER).** A 5,630.79 kg bin at TAN 2.0 mg KOH/g holds 2.0 × 5,630,789.6 g / 0.0561056 mg/µmol =
+> 200,721,125 µmol KOH-eq. The carboxylic floor implies O ≥ 401,442,250 µmol, i.e. ≥ 6.42 kg O (≥ 0.114 wt%); REM
+> sets at least this oxygen mass when O is unmeasured, and sweet synthetic fixtures violating it refuse (105).
```

---

### `R1-agy_1-13` — Clamp Claus converter quadratic conversion to `[0, η_stoich_max(r_k)]` and unify `SO₂/S` molar mass ratio

- **Target:** `planning/plan_parts/04_partIII_b.md`, §18.7 (anchor: `converter k conversion η_k = η_k^max(T_k) − a_k·(r_k − 2)²` L811–815) and `planning/plan_parts/05_partIII_c.md`, §22.5 (anchor: `64.07/32.07 mass ratio` L892)
- **Category:** `correctness`
- **Severity:** `high`
- **Rationale:**
  1. **Unclamped quadratic conversion creates negative species and `IntegrityFault` during upsets.** In `2 H₂S + SO₂ → (3/x) S_x + 2 H₂O`, let `r_k = n_{H2S} / n_{SO2}` enter converter `k`. Total entering reactive sulfur is `(r_k + 1) n_{SO2}`, and the limiting reactant caps sulfur converted at `3 · min(r_k/2, 1) n_{SO2}`, giving an exact stoichiometric ceiling:
     $$\eta_{\text{stoich,max}}(r_k) = \frac{3 \min(r_k / 2, 1)}{r_k + 1}$$
     With illustrative `η_max = 0.70, a_k = 0.08`:
     - At `r_k = 0.1` (`H₂S`-starved air-excess upset): the unclamped quadratic gives `η_k = +0.411`, exceeding `η_stoich_max = 0.136` by 3× → **negative `H₂S` moles** → C0 `IntegrityFault` crash on a routine agent upset!
     - At `r_k = 5.0` (`O₂`-starved air-loss upset): the quadratic gives `η_k = −0.020` (and `−4.42` at `r_k = 10`), creating H₂S and SO₂ out of nothing!
     Because §16.2.2 forbids a bad agent decision or upset from ever raising an `IntegrityFault`, `η_k` MUST be clamped to `[0, min(η_k^max(T_k), η_stoich_max(r_k))]`.
  2. **Molar-mass drift on `SO₂/S`:** `03_partIII_a.md` §14.5 L531 pins `W_S = 32.06` (`SO₂/S = 64.06/32.06 = 1.9981`), `04_partIII_b.md` L815 writes `64.07/32.06`, and `05_partIII_c.md` L892 writes `64.07/32.07`. Pin one ratio derived from the §14.5 atomic weight table (`W_S = 32.06, W_O = 15.999 → 64.058/32.06`).

```diff
--- a/planning/plan_parts/04_partIII_b.md
+++ b/planning/plan_parts/04_partIII_b.md
@@ -808,13 +808,15 @@
 acid-gas routing between trains, TGTU bypass (never without a permit consequence).
 
 **L1 kernel (M1 truth).** **DESIGN [U coefficients]:** thermal conversion η_th(T_furnace, NH₃, hydrocarbons) from a
-card; converter k conversion η_k = η_k^max(T_k) − a_k·(r_k − 2)², r_k the H₂S/SO₂ ratio entering it; converter
+card; converter k conversion
+η_k = clamp(η_k^max(T_k) − a_k·(r_k − 2)², 0, η_stoich_max(r_k)), where r_k = n_{H₂S}/n_{SO₂} entering stage k and
+η_stoich_max(r_k) = 3·min(r_k/2, 1)/(r_k + 1) enforces limiting-reagent non-negativity under air-demand upsets; converter
 temperature above the sulfur dew point plus margin; condensers remove S_x between stages; overall recovery
 R = 1 − Π_k(1 − η_k). TGTU: hydrogenation of SO₂, S_x, COS and CS₂ to H₂S (near complete, card), quench water to SWS,
 selective MDEA absorption, H₂S recycled to the SRU front (a tear stream in `forl-flowsheet`). Incinerator SO₂ =
-(64.07/32.06) × residual S, exact from the element ledger. Acid-gas carbon gives SRU CO₂ (Subpart Y Eq Y-12, default
+(W_{SO₂}/W_S) × residual S (derived from the §14.5 pinned atomic weights, e.g. 64.058/32.06), exact from the element ledger. Acid-gas carbon gives SRU CO₂ (Subpart Y Eq Y-12, default
 carbon mole fraction 0.20 [V]). **L2:** Gibbs minimization over H₂S, SO₂, H₂O, S₂, S₆, S₈, COS, CS₂, H₂, CO, CO₂, N₂
```

```diff
--- a/planning/plan_parts/05_partIII_c.md
+++ b/planning/plan_parts/05_partIII_c.md
@@ -890,4 +890,4 @@
   baseline"). **Worked example (DERIVED):** a partial sulfur-plant upset that diverts acid gas carrying 2.0 t/d of
-  sulfur to the flare for 3 hours flares 0.25 t S, which burns to 0.50 t SO₂ (64.07/32.07 mass ratio), above the 227
+  sulfur to the flare for 3 hours flares 0.25 t S, which burns to 0.50 t SO₂ (W_{SO₂}/W_S ≈ 64.058/32.06 from §14.5), above the 227
   kg trigger.
```

---

### `R1-agy_1-14` — Fix `INV-PS-05` so it does not contradict CCR reformer coke burn or co-processing CO₂

- **Target:** `planning/plan_parts/04_partIII_b.md`, §17.15 (anchor: `- **INV-PS-05.** Conversion kernels obey DR-X4-8` L660–661) and §16.2.4 (anchor: `Hydrotreaters, hydrocrackers, isom and alky make no coke or CO₂` L94–95)
- **Category:** `correctness`
- **Severity:** `high`
- **Rationale:**
  `INV-PS-05` states: *"only FCC (heat-balance coke) and coker make coke; no hydroprocessing, isom, alky or poly kernel creates coke or CO₂ to close carbon."* This directly contradicts three other sections of the exact same file (`04_partIII_b.md`):
  1. **CCR/semi-regen Reformer (§17.8 L569 & §19.6 L948):** Continuous catalytic reformers continuously lay down **3–7 wt% coke on catalyst** and burn it in a dedicated regeneration tower (`SourceClass::ReformerRegen` in `forl-emissions`, §19.6 L948) — emitting real CO₂!
  2. **Co-processing / HEFA hydroprocessing (§18.2 L736–737):** Specifically states that oxygenated FAME/RD feeds close their oxygen through **H₂O, CO, and CO₂ (decarboxylation/decarbonylation)**!
  3. **Hydrotreater/hydrocracker catalyst coking:** Mechanistically, slow catalyst coke laydown is what drives HT/HCU deactivation and WABT rise (though negligible on an hourly mass balance, if modelled in slow state it must not violate `INV-PS-05`).
  DR-X4-8's real principle is **no unphysical carbon-slack sink** — never fabricate coke or CO₂ merely to absorb a yield-model carbon residual!

```diff
--- a/planning/plan_parts/04_partIII_b.md
+++ b/planning/plan_parts/04_partIII_b.md
@@ -92,8 +92,9 @@
 2. Fix each element's total from the inputs: H closes through H₂ make or consume, S through H₂S, N through NH₃, O
    through H₂O/CO/CO₂, C through the product slate; FCC coke comes from the heat balance and the gas and liquid yields
-   are renormalized (DR-X4-8). Hydrotreaters, hydrocrackers, isom and alky make no coke or CO₂ to serve as carbon
-   slack.
+   are renormalized (DR-X4-8). No unit may create coke or CO₂ as a carbon-closure slack sink; mechanistic coke occurs
+   only in FCC, coker, and reformer catalyst regeneration (§17.8, §19.6 `ReformerRegen`), and mechanistic CO/CO₂ in
+   hydroprocessing occurs only from oxygenated co-processing/HEFA decarboxylation (§18.2).
@@ -658,4 +659,6 @@
 ### 17.15 Invariants, gates, failure modes and OPEN items (§17)
 
-- **INV-PS-05.** Conversion kernels obey DR-X4-8: only FCC (heat-balance coke) and coker make coke; no hydroprocessing,
-  isom, alky or poly kernel creates coke or CO₂ to close carbon.
+- **INV-PS-05.** Conversion kernels obey DR-X4-8: **no kernel creates slack coke or slack CO₂ to close carbon.**
+  Mechanistic coke is permitted only in FCC (heat-balance coke), coker (product coke), and reformer regeneration
+  (§17.8; `SourceClass::ReformerRegen`, §19.6); mechanistic CO/CO₂ in hydroprocessing is permitted only from explicit
+  oxygenate decarboxylation/decarbonylation cards (M3 HEFA/co-processing, §18.2).
```

---

### `R1-agy_1-15` — Fix `StreamState` drift in Part III.b (`I_N·V` volume-averaging and `µg/ng` trace units)

- **Target:** `planning/plan_parts/04_partIII_b.md`, §16.2.3 (anchor: `whole-stream accounts S_BN·V and I_N·V` L80–82) and §17.6 (anchor: `L2 links P to the carried S_BN·V and I_N·V` L545)
- **Category:** `consistency`
- **Severity:** `high`
- **Rationale:**
  `04_partIII_b.md` contradicts `03_partIII_a.md` §14.4 (L477–482) & §15.6 (L931–937) on two foundational `StreamState` invariants:
  1. **Wiehe `I_N` is NEVER volume-weighted (`I_N·V` is physically wrong!).** In Wiehe's oil compatibility model (as `03_partIII_a.md` §15.6 explicitly explains), `S_BN` blends by volume (`S_BN·V` carried in `CompatAccount`), whereas `I_N` does **not** blend — asphaltene precipitation is governed by `I_N,max = max_i I_N(i)` over all non-trivial origins in `OriginVec` (`S_BN,mix ≥ 1.4 · I_N,max`). Volume-averaging `I_N` via `I_N·V` lets a light paraffinic crude dilute a high-`I_N` heavy crude's insolubility threshold, hiding real preheat-exchanger fouling crashes!
  2. **Trace units are `nmol` (C0 molar), NOT `µg/ng`:** `03_partIII_a.md` §14.4 L477–478 & §14.8 L657–659 put `traces` and `salts` in integer **`nmol`** (matching C0 molar stoichiometry), whereas `04_partIII_b.md` L82 writes `(µg/ng; DR-X4-5)`.

```diff
--- a/planning/plan_parts/04_partIII_b.md
+++ b/planning/plan_parts/04_partIII_b.md
@@ -79,9 +79,10 @@
 C5=, benzene, toluene, C8 aromatics, MTBE/ethanol, elemental S, coke, FAME/RD lumps); `IdealVol60` as an extensive,
 non-conserved account (standard volume only through a shrinkage/VCF rule card, C033 PART); whole-stream accounts
-S_BN·V and I_N·V on crude- and resid-bearing streams; TAN carried (FE-27); trace accounts for Cl, salts, Hg, As, Si
-(µg/ng; DR-X4-5); `OriginVec` with canonical n-ary merge and one truncation at τ (FE-01); and stream enthalpy (C1).
+`compat: Option<CompatAccount>` carrying volume-weighted S_BN·V (with I_N,max derived from `OriginVec`, never
+volume-averaged; §15.6); TAN carried via `acid` (µmol KOH-eq; FE-27); sparse `traces` (Cl, Hg, As, Si, …) and
+whole-stream `salts` in **nmol** (§14.4, §14.8; DR-X4-5); `OriginVec` with canonical n-ary merge and one truncation at
+τ (FE-01); and stream enthalpy (C1).
@@ -543,4 +544,4 @@
 t_eq = ∫ exp[−(E/R)·(1/T − 1/T_ref)] dt with E 200–250 kJ/mol [R]; conversion to < 350 °C of 10–25 wt%, linear in
 severity; stability P = P₀ − β·t_eq, where P-value = 1 + X_min (mL n-cetane per g to incipient flocculation) and
-visbreaker tar needs P ≥ 1.05–1.15 [R] (RR6 §1.6, §4.8). **DESIGN:** L2 links P to the carried S_BN·V and I_N·V
-accounts. **Passport:** P-value minimum (Contract/ModelAssumption). **Credit:** none.
+visbreaker tar needs P ≥ 1.05–1.15 [R] (RR6 §1.6, §4.8). **DESIGN:** L2 links P to the carried `CompatAccount`
+(S_BN·V and derived I_N,max, §15.6). **Passport:** P-value minimum (Contract/ModelAssumption). **Credit:** none.
```

---

### `R1-agy_1-16` — Apply binding ADR-027 ("Gazette", not "Docket") across Parts III, IV, V, and IX

- **Target:** `planning/plan_parts/07_partIV.md`, §30 (anchor: `## 30. Docket: regulation as bitemporal data` L581 & L596–598), plus `03_partIII_a.md` L970, `04_partIII_b.md` L944, `05_partIII_c.md` L199/251/738/954, `08_partV.md` L874/877, `12_partIX.md` L602/608/648
- **Category:** `consistency`
- **Severity:** `high`
- **Rationale:**
  `PLAN_SPINE.md` ADR-027 and `01_part0_partI.md` §0.3 (L120, tombstones) & §0.5 (L179) explicitly retired the codename **"Docket"** for `forl-rulebook` (because it collides with `franken_accounting`'s Docket subsystem) and bound **Gazette** (already adopted in Parts I, VI, and VII). Yet **six part files still use "Docket" for `forl-rulebook`**, and `07_partIV.md` §30.1 L596–598 actively overrides ADR-027 with the opposite convention (`"Docket" alone means forl-rulebook`), which will mislead every implementing agent reading Part IV and Part IX's 71-crate table (`12_partIX.md` L608)! Note: genuine external regulatory dockets (`SRC:FED-25` "Docket EP 724", `SRC:ST-08` "Docket 23-SB-02", FERC "eLibrary dockets") and `"FA Docket"` remain untouched.

```diff
--- a/planning/plan_parts/07_partIV.md
+++ b/planning/plan_parts/07_partIV.md
@@ -1,6 +1,6 @@
 # PART IV — THE WORLD OUTSIDE THE FENCE
 
 Part III builds the plant. Part IV builds what the plant answers to: prices (Contango, §28), contracts and carriers
-(Netback, §29), rules (Docket, §30), books and money (Treasury, §31), capital (Revamp, §32) and the company that
+(Netback, §29), rules (Gazette, §30), books and money (Treasury, §31), capital (Revamp, §32) and the company that
@@ -26,3 +26,3 @@
 | Netback (§29) | — | H-B6-D1 formula contracts, nominations, tariffs | credit, hedge, S&O **fixtures only**; G-CON-01 (scripted counterparties) | title points reconciled with books | — | company-level contracts across sites |
-| Docket (§30) | — | bitemporal `RuleEdition`; RFS/RVO arithmetic; CFR + CER apportionment | provincial LCFS; LCFS-CA; BET-REG-01 | RIN lifecycle fields; Docket texts via `forl-search-worker` | — | jurisdiction packs per site |
+| Gazette (§30) | — | bitemporal `RuleEdition`; RFS/RVO arithmetic; CFR + CER apportionment | provincial LCFS; LCFS-CA; BET-REG-01 | RIN lifecycle fields; Gazette texts via `forl-search-worker` | — | jurisdiction packs per site |
@@ -580,2 +580,2 @@
-## 30. Docket: regulation as bitemporal data (RFS/RINs/SRE, LCFS, Canada CFR, Tier 3/CARB specs, Title V, GHGRP, OBPS, OFAC)
+## 30. Gazette: regulation as bitemporal data (RFS/RINs/SRE, LCFS, Canada CFR, Tier 3/CARB specs, Title V, GHGRP, OBPS, OFAC)
@@ -595,5 +595,5 @@
-**Naming.** FA has its own subsystem called Docket (FA plan §9, "Docket: Evidence, Provenance, and Custody"), so
-R1 §5's "none collides" is wrong for this name (FE-12 left the sweep [U]). This plan writes **FA Docket** for FA's;
-"Docket" alone means `forl-rulebook`.
+**Naming (ADR-027).** FA already owns the codename **Docket** (FA plan §9, "Docket: Evidence, Provenance, and
+Custody"), so FORL retires "Docket" (§0.3 tombstone) and names `forl-rulebook`'s subsystem **Gazette**. "FA Docket"
+always means `franken_accounting`'s evidence subsystem.
```

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ -601,8 +601,8 @@
-| **forl-emissions** | **K** | **Pipestill** | **combustion, SMR, FCC regenerator, flare, fugitive and sulfur emissions from flowsheet state; emission factors and methods as cards; feeds Docket and permits** | **stream, qty, claim, basis, unitops** | — | **M1 (CO₂, SO₂)** | **6–10** |
+| **forl-emissions** | **K** | **Pipestill** | **combustion, SMR, FCC regenerator, flare, fugitive and sulfur emissions from flowsheet state; emission factors and methods as cards; feeds Gazette and permits** | **stream, qty, claim, basis, unitops** | — | **M1 (CO₂, SO₂)** | **6–10** |
 | forl-tankage | K | Gantry | tank farm, `MovementLedger`, `CustodyMovementEvent`, carrier messages | stream, qty, claim | — | M1 | 8–12 |
 | forl-recon | K | Tieout | reconciliation, gross-error tests, gap attribution, RCN0 parity | stream, balance, claim | fsci-sparse; lift fmine-recon | M1 | 12–16 |
 | forl-plan | K | Slate | formulations; three-gap `PlanCertificate`; `Solve` | basis, qty, claim | — | M1 | 10–16 |
 | forl-integrity | K | Pipestill | damage mechanisms, IOW, RBI | unitops, claim | alloy packs (data) | M4 | 6–10 |
 | forl-contract | K | Netback | `ContractId`, `PartyId`, `PricingFormula`, obligations | types, qty, claim | — | M1 | 8–12 |
-| forl-rulebook | K | Docket | `RuleEdition`, programs, RVO and RIN arithmetic | types, qty, claim | — | M1 | 8–12 |
+| forl-rulebook | K | Gazette | `RuleEdition`, programs, RVO and RIN arithmetic | types, qty, claim | — | M1 | 8–12 |
@@ -647,2 +647,2 @@
-| forl-search-worker | V island | Flange | corpus search for `ask`, `explain`, Docket texts | wire | frankensearch (worker) | M3 | 2–4 |
+| forl-search-worker | V island | Flange | corpus search for `ask`, `explain`, Gazette texts | wire | frankensearch (worker) | M3 | 2–4 |
```
*(Apply the same codename replacement `Docket` → `Gazette` at `07_partIV.md` L99, L145, L151, L341, L538, L575, L759, L765, L792; `03_partIII_a.md` L970; `04_partIII_b.md` L944; `05_partIII_c.md` L199, L251, L738, L954; and `08_partV.md` L874, L877.)*

---

### `R1-agy_1-17` — Resolve four live refusal-code collisions and omissions (`201`, `205`, `852`, and Slate `107/405/502/903` vs `931–934`)

- **Target:** `planning/plan_parts/02_partII.md` §11.2 (L777–783), `planning/plan_parts/06_partIII_d.md` §26.12 (L825–831), and `planning/plan_parts/12_partIX.md` §60.9 (L791–841)
- **Category:** `consistency`
- **Severity:** `high`
- **Rationale:**
  `INV-OWN-07` requires a single collision-free `registries/refusals.toml`, whose canonical table is `12_partIX.md` §60.9. Four live collisions/omissions break that contract across parts:
  1. **`FORL-REF-201` collision:** `02_partII.md` L777 assigns `201` to `no_claim_in_domain`, whereas `06_partIII_d.md` L917 & `12_partIX.md` L791 assign `201` to `unmeasured_inventory_change` (`forl-recon`).
  2. **`FORL-REF-205` collision:** `02_partII.md` L781 assigns `205` to `calibration_required`, whereas `06_partIII_d.md` L932 & `12_partIX.md` L794 assign `205` to `reconciliation_unidentifiable` (`forl-recon`, FE-06).
  3. **`FORL-REF-852` missing from §60.9:** `07_partIV.md` §32.6 L1130 defines `FORL-REF-852 pre_closing_control` (exit 7, HSR gun-jumping guard `INV-CAP-02`), which is absent from `12_partIX.md` §60.9 L833.
  4. **Slate solver codes split across two completely different bands:** `06_partIII_d.md` §26.12 L827–830 maps `OPT_NOT_CONVERGED`, `OPT_PRIMAL_INVALID`, `PLAN_STALE`, `OPT_TOO_LARGE` to `107 / 405 / 502 / 903` (colliding directly with Warrant's `FORL-REF-405 feasibility_witness_missing` in `09_partVI.md` L645, and overloading `502 stale_anchor`), whereas `12_partIX.md` §60.9 L841 assigns them dedicated substrate codes **`931–934`** (`opt_not_converged`, `opt_too_large`, `opt_primal_invalid`, `plan_stale`).
  - **Fix:** Assign free Evidence codes `212` (`no_claim_in_domain`) and `213` (`calibration_required`) to Retain, add `852` (`pre_closing_control`, exit 7) to `12_partIX.md` §60.9, and update `06_partIII_d.md` §26.12 to `931–934` (retaining `405` exclusively for Warrant's `feasibility_witness_missing` when a plan lacks a verified primal witness on an authority gate).

```diff
--- a/planning/plan_parts/02_partII.md
+++ b/planning/plan_parts/02_partII.md
@@ -774,9 +774,9 @@
 | Code | Key | Exit | Raised when |
 |---|---|---|---|
-| FORL-REF-201 | `no_claim_in_domain` (proposed) | 3 | no admissible claim exists for the subject at that support |
+| FORL-REF-212 | `no_claim_in_domain` | 3 | no admissible claim exists for the subject at that support (201 belongs to `forl-recon`, §60.9) |
 | FORL-REF-202 | `not_observable_in_public_lane` | 3 | observed-mode query about unobserved site operations (LN-3) |
 | FORL-REF-203 | `property_uncertainty_unknown` | 3 | an upstream value has unstated uncertainty (matdb `NoClaim`, E045) |
 | FORL-REF-204 | `decision_rank_unresolved` | 3 | alternatives cannot be ranked at the declared precision |
-| FORL-REF-205 | `calibration_required` (proposed) | 3 | decision-grade use of an `Uncalibrated` claim where the use matrix requires calibration |
+| FORL-REF-213 | `calibration_required` | 3 | decision-grade use of an `Uncalibrated` claim where the use matrix requires calibration (205 belongs to `forl-recon`, §60.9) |
 | FORL-REF-207 | `unbudgeted_unknowns` (proposed) | 3 | GRD-RET-UU fails, or an ε lacks a `REFCLASS-` |
 | FORL-REF-208 | `evidence_laundering` (proposed) | 3 | caller-set class or colour; hand-entered calibration score; unreviewed `Assertion` as a colour leaf or gate input |
```

```diff
--- a/planning/plan_parts/06_partIII_d.md
+++ b/planning/plan_parts/06_partIII_d.md
@@ -824,8 +824,9 @@
 | Code | Use | Exit |
 |---|---|---|
-| 107 | **DESIGN** Nonconvergence within budget (B3 `OPT_NOT_CONVERGED`) | 3 |
-| 405 | **DESIGN** A plan used as a feasibility witness without a verified primal (B3 `OPT_PRIMAL_INVALID`) | 7 |
-| 502 | **DESIGN (proposal)** The plan's anchor state is superseded (B3 `PLAN_STALE`) | 6 |
-| 903 | **DESIGN** Work budget exhausted (B3 `OPT_TOO_LARGE`); never truncate | 4 |
+| 931 | **DESIGN** Solver nonconvergence within budget (B3 `OPT_NOT_CONVERGED`; §60.9) | 3 |
+| 932 | **DESIGN** Problem exceeds declared size cap (B3 `OPT_TOO_LARGE`; §60.9); `903` for runtime work-budget exhaustion | 3 |
+| 933 | **DESIGN** Primal fails independent per-row verification (B3 `OPT_PRIMAL_INVALID`; §60.9). Warrant raises `405` (`feasibility_witness_missing`, exit 7) if an unverified plan is submitted to an authority gate | 8 |
+| 934 | **DESIGN** The plan's anchor state is superseded (B3 `PLAN_STALE`; §60.9) | 6 |
 | 211 (new) | **DESIGN** Optimality claimed without a verified bound | 3 |
```

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ -799,3 +799,5 @@
 | **210** | **gross_error_unresolved** (commit gate; publishes the suspect list) | Evidence | 3 | forl-recon | §27.4 |
 | **211** | **optimality_bound_unproved**; subcases `dual_unproved`, `mip_gap_open`. Raised only when a consumer demands the bound; otherwise a certificate state | Evidence | 3 | forl-opt | §26; B3 `OPT_DUAL_UNPROVED`, `MIP_GAP_OPEN` |
+| **212** | **no_claim_in_domain** (no admissible claim exists for subject at that support) | Evidence | 3 | forl-claim | §11.2 |
+| **213** | **calibration_required** (decision-grade use of an `Uncalibrated` claim where matrix requires calibration) | Evidence | 3 | forl-claim | §11.2 |
@@ -832,2 +834,3 @@
 | **813** | **sanctions_screen_failed** | Commercial | **7** | forl-rulebook | §30.7 |
 | 821, 822, 831, 832, 841, 851 | contract_incomplete, credit_limit_exceeded, fa_lifo_law_on_refining_account, waterfall_residual, covenant_breach_without_cure, decomposition_residual | Commercial | 3 | contract, treasury, capital | `REF-CON/ACC/FIN/CAP` |
+| **852** | **pre_closing_control** (acquirer-side effect directing target operations before HSR closing; INV-CAP-02) | Commercial | **7** | forl-capital | §32.6; C105/C106 |
```

---

### `R1-agy_1-18` — Enforce FE-17 (`OPEN-OWN-17`) across Part X, Part III.d, and Appendix L (stop treating Clarabel as permanent default)

- **Target:** `planning/plan_parts/13_partX.md`, §64.5 (`G-VV-RG2-02` L149) & §67.2 (`KILL-M3-SOLVER` L789); `planning/plan_parts/06_partIII_d.md` §26.5 (L615, L728); `planning/plan_parts/15_appendices.md` App. L.3 (L1181)
- **Category:** `consistency`
- **Severity:** `high`
- **Rationale:**
  `PLAN_SPINE.md` FE-17 (`OPEN-OWN-17`, fail-closed) rules that Clarabel (`Apache-2.0`, external crate) is **scratch/dev-only until an explicit owner ruling admits it**, and **no production `Cargo.toml` links Clarabel before that ruling** (`12_partIX.md` §60.3 L614 & §61.6 L1031 correctly make `fsci-opt` and `fmine-lp` the M1 production backends and phrase `KILL-M3-SOLVER` as *"keep the admitted cold backend permanently"*). Yet:
  - `13_partX.md` L149 requires `"checked Clarabel passes"` as the honest control of `G-VV-RG2-02` (failing M1 whenever `OPEN-OWN-17` stays fail-closed!);
  - `13_partX.md` L789 and `06_partIII_d.md` L615/L728 state `KILL-M3-SOLVER → Clarabel permanent`;
  - `15_appendices.md` App. L.3 L1181 states `"Clarabel behind an independent checker; fmine-lp as comparator"`, directly inverting `12_partIX.md`!

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ -148,2 +148,2 @@
-| G-VV-RG2-02 | M1 (LP); M2+ (pooling); M4 (ORC-15) | ORC-14 MO-book LP 860,275.86. ORC-13 Haverly H1 400 at 1.000% pool S; H2 (X demand 100 → 600) 600 at 3.000%; H3 (c_B 16 → 13) 750 at 1.500%. G-SUB-OPT's 100-case matrix | accepting an infeasible primal; misclassifying an unbounded ray / checked Clarabel passes | opt, plan |
+| G-VV-RG2-02 | M1 (LP); M2+ (pooling); M4 (ORC-15) | ORC-14 MO-book LP 860,275.86. ORC-13 Haverly H1 400 at 1.000% pool S; H2 (X demand 100 → 600) 600 at 3.000%; H3 (c_B 16 → 13) 750 at 1.500%. G-SUB-OPT's 100-case matrix | accepting an infeasible primal; misclassifying an unbounded ray / checked admitted backend (`fsci-opt`/`fmine-lp`, or Clarabel if OPEN-OWN-17 admits it) passes | opt, plan |
@@ -788,2 +788,2 @@
-| KILL-M3-SOLVER | M3 | G-M3-SIMPLEX fails | Clarabel permanent | — |
+| KILL-M3-SOLVER | M3 | G-M3-SIMPLEX fails | keep the admitted cold backend permanently (`fsci-opt`/`fmine-lp`, or Clarabel if OPEN-OWN-17 admits it; FE-17) | — |
```

```diff
--- a/planning/plan_parts/06_partIII_d.md
+++ b/planning/plan_parts/06_partIII_d.md
@@ -614,2 +614,2 @@
-| Dual simplex | **DESIGN** Only on a measured miss (FE-18); KILL-M3-SOLVER → Clarabel permanent | M3 conditional | DR-05 |
+| Dual simplex | **DESIGN** Only on a measured miss (FE-18); KILL-M3-SOLVER → keep admitted cold backend permanently (FE-17) | M3 conditional | DR-05 |
@@ -727,2 +727,2 @@
-  - KILL-M3-SOLVER: Clarabel becomes permanent. SLP subproblems may run on Clarabel either way.
+  - KILL-M3-SOLVER: keep the admitted cold backend permanently (`fsci-opt`/`fmine-lp`, or Clarabel only after OPEN-OWN-17 admits it; FE-17).
```

```diff
--- a/planning/plan_parts/15_appendices.md
+++ b/planning/plan_parts/15_appendices.md
@@ -1180,2 +1180,2 @@
-| PDLP as the LP engine (X003) | Primal-infeasible up to 1.7e4; no warm start | Clarabel behind an independent checker; `fmine-lp` as comparator (FD-16) |
+| PDLP as the LP engine (X003) | Primal-infeasible up to 1.7e4; no warm start | `fsci-opt` / checked `fmine-lp` behind an independent checker; Clarabel scratch/dev only until OPEN-OWN-17 (FE-17) |
```

---

### `R1-agy_1-19` — Sync Part X gate registry with Part VI on `G-SG-02` (42 vs 30 tasks) and `G-WAR-07` (defined at §47.6, not "cited only")

- **Target:** `planning/plan_parts/13_partX.md`, §66.4 (`G-SG-02` L595) & §66.9 (`G-WAR-07` L748)
- **Category:** `consistency`
- **Severity:** `high`
- **Rationale:**
  1. **`G-SG-02` task count mismatch:** `13_partX.md` L595 still carries B4's pre-amendment `"30 tasks: ≥ 16/20 seeded tasks"`, whereas `09_partVI.md` §41.11 L299 (amended per DR-X5-17) specifies **42 tasks**: `8 seeded classes × 4 = 32 seeded tasks` (pass `≥ 26/32`) `+ 5 no-defect + 5 inconclusive` (0 invented causes).
  2. **`G-WAR-07` wrongly marked "cited only" with the wrong fail action and owner:** `13_partX.md` L748 marks `G-WAR-07` as `cited only; no predicate in Part VI | file adapters stay off | forl-warrantd`. In fact, `09_partVI.md` §47.6 L1298 **explicitly defines `G-WAR-07`**: two-directional liveness of the MX3L conduct diagnostics (a planted collusive foil with a coded trigger-strategy punishment must be flagged, and an honest competitive control must not be; a miss in either direction blocks the MX3L battery). Leaving Part X as "cited only" both hides a real M5 conduct gate and spuriously locks out M5 file adapters!

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ -594,2 +594,2 @@
-| G-SG-02 | K | 30 tasks: ≥ 16/20 seeded tasks name the correct first cause, 0 invented causes, median ≤ 2× minimal simulations, clean-client reproduction of every diagnosis | BET-12 falsified for that family | forl-surface |
+| G-SG-02 | K | 42 tasks (DR-X5-17; §41.11): 8 seeded classes × 4 = 32 seeded tasks (≥ 26/32 name the correct first cause) + 5 no-defect + 5 inconclusive; 0 invented causes; median ≤ 2× minimal simulations; clean-client reproduction of every diagnosis | BET-12 falsified for that family | forl-surface |
@@ -747,2 +747,2 @@
-| G-WAR-07 | §41 (M5 row) | M5 | — | **cited only**; no predicate in Part VI | file adapters stay off | forl-warrantd |
+| G-WAR-07 | §47.6 | M5 | K | Two-directional liveness of conduct diagnostics: a planted collusive foil (coded trigger-strategy punishment) is flagged and an honest competitive control is not, on every MX3L battery version (§47.6) | MX3L battery blocked; KILL-GYM-W3 path | forl-market, forl-arena |
```

---

### `R1-agy_1-20` — Un-invert `EvidenceLane` and `EventObservationClass` in Appendix A.2 (clarifying FE-23 phrasing)

- **Target:** `planning/plan_parts/15_appendices.md`, Appendix A.2 (anchor: `**EvidenceLane** (Observed, Reported` L140–142)
- **Category:** `consistency`
- **Severity:** `high`
- **Rationale:**
  Appendix A.2 L140–142 defines `EvidenceLane` as `{Observed, Reported, InferredFromAggregates, ArchetypeSimulated, SyntheticTruth}` and `EventObservationClass` as keeping `{PublicObserved, PilotObserved}` — the **exact inverse** of `02_partII.md` §7.5 (L154–165) and `10_partVII_appI.md` §49.5 (L646–658), where:
  - `EvidenceLane = {PublicObserved, PilotObserved, ArchetypeSimulated, SyntheticTruth}` (where a value came from);
  - `EventObservationClass = {ObservedRegulatorOrSatellite, ReportedDisclosure, InferredFromAggregates}` (how an event at a real site is known).
  *Explicit Spine Note:* As D10 documented (`10_partVII_appI.md` L1914), `PLAN_SPINE.md` FE-23 accidentally swapped the two enum names in one parenthetical (`"EventObservationClass (which keeps PublicObserved and PilotObserved)"`), contradicting R1 §4.6 and the data model itself (`PublicObserved`/`PilotObserved` are lanes, not event-observation classes). Parts II and VII both adopted the semantically valid separation; Appendix A.2 copied the inverted parenthetical verbatim, creating a glossary contradiction with Parts II and VII.

```diff
--- a/planning/plan_parts/15_appendices.md
+++ b/planning/plan_parts/15_appendices.md
@@ -139,4 +139,5 @@
 - **Envelope**: the per-action and cumulative limits of a grant.
-- **Evidence class**: the ranking from Measured down to Assertion. **`EvidenceLane`** (Observed, Reported,
-  InferredFromAggregates, ArchetypeSimulated, SyntheticTruth) is a distinct enum from **`EventObservationClass`**
-  (keeps `PublicObserved`, `PilotObserved`) (FE-23).
+- **Evidence class**: the ranking from Measured down to Assertion. **`EvidenceLane`** (`PublicObserved`,
+  `PilotObserved`, `ArchetypeSimulated`, `SyntheticTruth`) says where a value came from and is a distinct enum from
+  **`EventObservationClass`** (`ObservedRegulatorOrSatellite`, `ReportedDisclosure`, `InferredFromAggregates`),
+  which says how a real-site event is known (§7.5, §49.5; reconciling FE-23's swapped parenthetical with R1 §4.6).
```

---

### `R1-agy_1-21` — Make `G-MKT-07` conduct diagnostic computable and catch unilateral capacity withholding

- **Target:** `planning/plan_parts/07_partIV.md`, §33.5 (anchor: `**G-MKT-07 (new; conduct diagnostics, C093).**` L1293–1298)
- **Category:** `correctness`
- **Severity:** `high`
- **Rationale:**
  As written, `G-MKT-07` has two defects that make it simultaneously **unimplementable** and **too weak** (a gate that can neither cleanly pass nor reliably catch the defect it claims to test):
  1. **Uncomputable `π_collusive` and missing threshold:** Line 1296 defines `Δ = (π − π_competitive)/(π_collusive − π_competitive)` without specifying how `π_collusive` or `π_competitive` is computed in a multi-unit stochastic refining clearing game (in a complex 30-day/1-year multi-refinery simulation, computing an exact dynamic Markov-perfect collusive equilibrium is intractable!), and gives no numeric failure threshold or `StudyDecl` rule.
  2. **Logical `AND` creates a blind spot for unilateral capacity withholding:** Line 1297 fails a cast only if `Δ > threshold **and** it punishes deviations`. Yet line 1292 itself notes *"Refining competes on quantity, so probes cover output and capacity withholding, not only price."* In an isolated regional market (like PADD 5, §28.8), an agent that learns **unilateral economic capacity withholding** (running units below economic utilization when margin exceeds variable cost to spike regional cracks, without any multi-firm deviation punishment) will pass `G-MKT-07` cleanly under the `AND` rule!
  - **Fix:** Define deterministic LP benchmarks for `π_competitive` (marginal-cost price-taking supply-function clearing LP) and `π_collusive` (joint-profit-maximizing multi-refinery clearing LP over the same exogenous shocks), require the `Δ` threshold and withholding margin to be pre-registered in `StudyDecl`, and fail `competitive_conduct` if **either** (a) `Δ > Δ_max` **and** deviation-punishment triggers (coordinated tacit collusion), **or** (b) the output/capacity-withholding probe shows sustained uneconomic run cuts above the physical/maintenance baseline while regional variable margin exceeds the declared threshold.

```diff
--- a/planning/plan_parts/07_partIV.md
+++ b/planning/plan_parts/07_partIV.md
@@ -1293,7 +1293,12 @@
 - **G-MKT-07 (new; conduct diagnostics, C093).** Every MX3L battery runs: a competitive benchmark (each competitor
   best-responding to fixed rivals); a deviation-punishment probe (one competitor raises output; do rivals punish?);
   an output- and capacity-withholding probe; and a side-channel audit (agents share no channel but prices and
-  volumes). A cast fails if its profit gain Δ = (π − π_competitive)/(π_collusive − π_competitive) [U on Calvano et
-  al.'s exact normalisation] exceeds a declared threshold **and** it punishes deviations; the result row then
-  carries `competitive_conduct = fail` and leaves every ranking.
+  volumes). Benchmarks are computed deterministically on the same CRN shock path: `π_competitive` from the
+  marginal-cost supply-function clearing LP and `π_collusive` from the joint-profit-maximizing multi-refinery LP.
+  A cast fails (`competitive_conduct = fail`, removed from every ranking) if **any** of the following fires against
+  thresholds pre-registered in `StudyDecl`: (i) profit gain Δ = (π − π_competitive)/(π_collusive − π_competitive)
+  [U on Calvano et al.'s exact normalisation] exceeds Δ_max **and** the deviation-punishment probe detects retaliatory
+  output/price shifts; (ii) the withholding probe detects sustained uneconomic throughput cuts (utilization below the
+  competitive benchmark when marginal variable crack exceeds declared cost + margin) not explained by physical,
+  turnaround, or permit constraints; or (iii) the side-channel audit fails.
```

---

### `R1-agy_1-22` — Fix calendar-infeasible `G-M4-CALIB` (24 quarterly forecasts) and uncomputable baselines in `G-M1-REVEALED-SLATE`

- **Target:** `planning/plan_parts/13_partX.md`, §66.6 (`G-M4-CALIB` L659) and `planning/plan_parts/10_partVII_appI.md`, §52.2 (`G-M1-REVEALED-SLATE` L1293–1306)
- **Category:** `correctness`
- **Severity:** `high`
- **Rationale:**
  1. **`G-M4-CALIB` requires 6 calendar years if read per series:** `13_partX.md` L659 requires `"80% interval coverage in [0.72, 0.88] over ≥ 24 resolved quarterly forecasts"`. On a single quarterly forecast series, 24 resolved quarters take **6.0 calendar years** — impossible inside M0–M4's indicative ~18–24 month calendar (D13 even noted in its Drafter Notes that this looks infeasible!). Clarifying that the 24 resolved forecasts may pool across ≥ 4 distinct registered quarterly series (e.g., 4–6 PADD/issuer quarterly series × 4–6 quarters, with quarter-clustered CIs so correlated macro shocks don't understate SE) — or be satisfied by ≥ 24 resolved monthly/weekly public-ledger forecasts across ≥ 6 calendar quarters — makes the gate genuinely passable and statistically honest.
  2. **`G-M1-REVEALED-SLATE` requires uningestible baselines (`OFAC` and `SRC:FED-28`):** `10_partVII_appI.md` L1293–1299 computes `Spearman lift = ρ(CVC, Δh) − max_b ρ(b, Δh)` over three baselines including **OFAC licence holders** (`[U]` on data availability — `07_partIV.md` L594 confirms **zero** RR5 rows hold OFAC data, `OPEN-REG-01`) and **Jones Act availability** (`SRC:FED-28`, `status = unknown`, `MEM·U`). An implementing agent cannot compute `max_b ρ(b, Δh)` at M1 when two baseline inputs have no verified data feed!
  - **Fix:** In `G-M1-REVEALED-SLATE`, separate verified M0/M1 baselines (EIA-820 capacity/coking share; CER/eTariff/PHMSA/USACE coastal-vs-inland transport; public EDGAR/EIA ownership) from conditional baselines (OFAC licence holders curated from public Federal Register/OFAC General License notices into a digest-pinned `registries/ofac_licences.toml`; Jones Act included only if `SRC:FED-28` is live-verified before pre-registration, else replaced by coastal/PADD-pair waterborne-access indicator from verified `SRC:FED-18/-19`).

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ -658,2 +658,2 @@
-| G-M4-CALIB | M4 | R | 80% interval coverage in [0.72, 0.88] over ≥ 24 resolved quarterly forecasts (B5) | forecasts keep `uncalibrated` | forl-calib |
+| G-M4-CALIB | M4 | R | 80% interval coverage in [0.72, 0.88] over ≥ 24 resolved quarterly forecast-series instances spanning ≥ 4 calendar quarters (pooled across registered PADD/regional/issuer quarterly series with quarter-clustered CIs, or ≥ 100 resolved weekly/monthly ledger instances; B5 amended) | forecasts keep `uncalibrated` | forl-calib |
```

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -1293,8 +1293,11 @@
 2. **Baselines**, each giving a rank prediction of `Δh_i`:
    - **capacity-only**: coking and conversion share from EIA-820;
-   - **ownership, licence and OFAC**: owner and licence-holder status (for Venezuela, OFAC licence holders), **[U]** on
-     data availability;
-   - **transport** (FE-33): pipeline access from CER, eTariff and PHMSA links, and Jones Act availability (`SRC:FED-28`,
-     status unknown).
+   - **ownership and sanctions/licences**: owner from EDGAR/EIA-820, plus for HC-13 (Venezuela) a pre-registered,
+     digest-pinned `registries/ofac_licences.toml` compiled from public OFAC General License / Federal Register
+     notices (`OPEN-REG-01`); if OFAC licence-holder data cannot be verified before pre-registration, HC-24 (Russia
+     2022, blanket import ban) is the primary M1 window and HC-13 is reported as confounded;
+   - **transport** (FE-33): verified pipeline and dock access from CER, eTariff, PHMSA (`SRC:FED-08`) and USACE
+     waterborne/dock tables (`SRC:FED-18/-19`), adding Jones Act fleet data only if `SRC:FED-28` is live-verified prior
+     to pre-registration (otherwise coastal/PADD marine-access indicator).
```

---

## Medium-Severity Proposals

### `R1-agy_1-23` — Fix tank Wiehe worked example (omits its own 30 kbbl heel) and drop duplicate `Tank.cohorts`

- **Target:** `planning/plan_parts/05_partIII_c.md`, §20.3 (anchors: `cohorts: Option<CohortSet>` L65; `**Worked example (DERIVED; illustrative inputs).**` L89–95)
- **Category:** `correctness`
- **Severity:** `medium`
- **Rationale:**
  1. **Omitted 30 kbbl heel in Wiehe example:** Line 89–92 describes a 500 kbbl tank with a **6% heel (= 30 kbbl)** and 94% max safe fill (= 470 kbbl total, 440 kbbl usable), then receives 300 kbbl (`I_N = 20, S_BN = 45`) + 140 kbbl (`I_N = 55, S_BN = 95`) and computes `S_BN,mix = (300·45 + 140·95)/440 = 60.9`, completely ignoring the **30 kbbl heel** (6.4% of the 470 kbbl total, > `τ = 1%`!). Ignoring tank heels is literally one of the planted defects in `G-SG-02` (`09_partVI.md` L299: *"ignored tank heel"*) and violates §14.6–14.7!
  2. **Duplicate `cohorts` field on `Tank`:** Line 64 already stores `state: StreamState`, which already owns `origin: Option<OriginVec>` (`03_partIII_a.md` §14.4 L483). Adding a second `cohorts: Option<CohortSet>` on `Tank` risks state divergence whenever a transfer updates `state`.

```diff
--- a/planning/plan_parts/05_partIII_c.md
+++ b/planning/plan_parts/05_partIII_c.md
@@ -63,4 +63,4 @@
     mixing: MixModel,                   // WellMixed | Layers { n: 2..=3, exchange: LayerExchangeCard }
-    state: StreamState,                 // ADR-026: element µmol + defined-species µmol conserved; mass derived i128
-    cohorts: Option<CohortSet>,         // Some only when service ∈ {Crude, Slop} (INV-TANK-02)
+    state: StreamState,                 // ADR-026: element/species µmol conserved; carries `origin: Option<OriginVec>`
+                                        // (Some iff service ∈ {Crude, Slop}, INV-TANK-02 — single source of truth)
     gauge: InstrumentId,                // ATG; an instrument in forl-observe, never a truth read
@@ -89,7 +89,9 @@
 **Worked example (DERIVED; illustrative inputs).** A 500 kbbl crude tank with a 6% heel and a maximum safe fill at 94%
-of shell gives 440 kbbl usable. Two crudes are planned into it: 300 kbbl of a paraffinic light grade with
-I_N = 20, S_BN = 45, and 140 kbbl of a heavy sour grade with I_N = 55, S_BN = 95 [illustrative Wiehe numbers]. The
-volume-weighted S_BN,mix = (300·45 + 140·95)/440 = 60.9. That clears I_N,max = 55 but not the patent margin
+of shell (470 kbbl total) gives 440 kbbl usable over a **30 kbbl heel** (assume heel of the same light grade: I_N = 20,
+S_BN = 45; 6.4% of final volume, above τ = 1%). Two crudes are planned into it: 300 kbbl of the paraffinic light grade
+(I_N = 20, S_BN = 45) and 140 kbbl of a heavy sour grade (I_N = 55, S_BN = 95) [illustrative Wiehe numbers]. Including
+the 30 kbbl heel, volume-weighted S_BN,mix = (330·45 + 140·95)/470 = **59.9** (omitting the heel gives 60.9 — a
+G-SG-02 heel-blindness error). That clears I_N,max = 55 but not the patent margin
 1.4 × I_N,max = 77 (RR6 §1.6), so the blend is flagged. The scheduler must segregate, change the order of addition,
 or reject the cargo. Because `S_BN·V` and the I_N inputs are whole-stream accounts (DR-X4-4), the check is exact on
```

---

### `R1-agy_1-24` — Specify `AgentMove` application and multi-seat conflict ordering in canonical event order (`OPEN-CLK-01`)

- **Target:** `planning/plan_parts/06_partIII_d.md`, §25.4 (anchor: `| 8 Wake | seat wakes | the agent sees everything above |` L465–476)
- **Category:** `architecture`
- **Severity:** `medium`
- **Rationale:**
  The canonical same-tick table in §25.4 enumerates priority classes `0 Close` through `8 Wake`, but never places **`AgentMove` application** or defines deterministic resolution when multiple seats wake at the exact same `SimTimeNs` (e.g., `Day 12, 06:00`: CrudeTrader, Planner, Scheduler, and UnitEngineer all wake on the Day/Month boundary and submit moves touching shared tanks, cash limits, or unit setpoints). Without an explicit multi-seat commit order, concurrent or asynchronous agent responses would introduce non-determinism (`INV-CLK-02` / `G-SP-08` violation)!
  - **Fix:** Add an explicit canonical seat-wake tie-breaker (`SeatRole` enum order, then `SeatId`) and a Class `9 ApplyMove` (or atomic per-seat wake→precheck→apply in canonical seat order, with later seats seeing earlier seats' committed receipts or explicit deterministic conflict refusal `FORL-REF-702` when two moves claim the same tank/slot simultaneously).

```diff
--- a/planning/plan_parts/06_partIII_d.md
+++ b/planning/plan_parts/06_partIII_d.md
@@ -473,5 +473,9 @@
 | 6 Authority | approvals and refusals effective at t | decided before execution |
 | 7 Execute | environment-run standing orders | act on released data and current grants |
-| 8 Wake | seat wakes | the agent sees everything above |
+| 8 Wake | seat wakes, collected in canonical `(SeatRole, SeatId)` order | every waking seat sees the same Class 0–7 state |
+| 9 ApplyMove | `AgentMove`s returned by Class-8 wakes, applied sequentially in canonical `(SeatRole, SeatId, MoveId)` order | deterministic multi-seat conflict resolution (first valid claim commits; conflicting claims on the same tank/unit/budget refuse `FORL-REF-702`, never depending on wall-clock arrival) |
```

---

### `R1-agy_1-25` — Unify `RightsLabel` (currently 5 incompatible definitions under 3 names) into one canonical home

- **Target:** `planning/plan_parts/02_partII.md` §7.6 (L198–214), `planning/plan_parts/07_partIV.md` §28.10 (L294–297), `planning/plan_parts/09_partVI.md` §47.2 (L1233), `planning/plan_parts/10_partVII_appI.md` §49.3 (L495–500), `planning/plan_parts/11_partVIII.md` §54 (L244, L358, L374), `planning/plan_parts/12_partIX.md` §63.7 (L1318–1324)
- **Category:** `dedupe`
- **Severity:** `medium`
- **Rationale:**
  The FE-09 set-based rights struct is currently redefined **five times under three different names with incompatible fields**:
  1. `02_partII.md` §7.6: `Rights { internal, tenants, walls, tiers, obligations: LicenceObligations }` (struct of bools/sets);
  2. `07_partIV.md` §28.10 & `09_partVI.md` §47.2: `RightsLabel { tenants, walls, licences: BTreeSet<LicenceObligation> }` (3 fields);
  3. `10_partVII_appI.md` §49.3: `RightsLabel { tenants, walls, licences: BTreeSet<LicenceObligation>, sources: BTreeSet<SourceId> }` (4 fields — adds `sources` for attribution notices, takedown scope, and count/absence tests);
  4. `11_partVIII.md` §54: `RightsSet` (undefined fields);
  5. `12_partIX.md` §63.7: `Rights { walls, tenants, licences: BTreeSet<LicenceObligation> }` (where `LicenceObligation` variants differ from §49.3!).
  - **Fix:** Designate `10_partVII_appI.md` §49.3's 4-field `RightsLabel { tenants, walls, licences, sources }` (homed in `forl-types`, S0, so every crate from M0 onward can import it cleanly without depending on `forl-src`) as the **single canonical definition**, and replace the other four redefinitions with short cross-references (renaming `RightsSet` → `RightsLabel` in Part VIII and `Rights` → `RightsLabel` in Parts II and IX).

```diff
--- a/planning/plan_parts/02_partII.md
+++ b/planning/plan_parts/02_partII.md
@@ -196,19 +196,7 @@
-```rust
-pub struct Rights {
-    pub internal: bool,                      // R1 "Internal": no public render
-    pub tenants: BTreeSet<TenantId>,         // R1 "CompetitorSensitive(tenant)", one entry per contributing tenant
-    pub walls: BTreeSet<WallId>,             // R1 "Mnpi(wall)", trading walls, clean teams (C106), venture walls
-    pub tiers: BTreeSet<LicenceTier>,        // TIER-A..D of every contributing source (one committed tier per source)
-    pub obligations: LicenceObligations,
-}
-pub struct LicenceObligations {              // independent flags; monotone union under derivation
-    pub attribution: BTreeSet<SourceId>,     // e.g. CC BY (Bureau of Mines COA assays, SRC:ASY-15)
-    pub non_commercial: bool,                // e.g. crudemonitor.ca (SRC:CA-45), Petrinex (SRC:CA-32/35)
-    pub internal_calibration_only: bool,     // TierCInternalCalibrationOnly: may enter internal fits; never packed
-    pub reference_only_no_derived_fit: bool, // ReferenceOnlyNoDerivedFit, e.g. SRC:ASY-04: never fitted (509)
-    pub share_alike: BTreeSet<SaLicenceId>,  // e.g. ODbL (OSM, SRC:GEO-04): isolated store
-    pub fetch_at_run_only: bool,             // Tier B third-party feeds: never bundled (508)
-    pub private_no_egress: bool,             // pilot data
-}
-```
+Retain carries **`RightsLabel`** (canonical schema in §49.3, homed in `forl-types` S0: `tenants`, `walls`, `licences:
+BTreeSet<LicenceObligation>`, `sources: BTreeSet<SourceId>`). Under derivation, all four sets take monotone union
+(INV-DATA-07); `Confidentiality` is a derived view, never stored separately, and `internal` / `tier` routing is
+computed from `licences` rather than duplicated as booleans.
```

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ -1317,9 +1317,4 @@
-```rust
-pub struct Rights { walls: BTreeSet<WallId>, tenants: BTreeSet<TenantId>, licences: BTreeSet<LicenceObligation> }
-pub enum LicenceObligation {
-    TierCInternalCalibrationOnly { source: SourceId },   // may enter internal fits; never packed or redistributed
-    ReferenceOnlyNoDerivedFit { source: SourceId },      // e.g. SRC:ASY-04; never fitted
-    FetchAtRunOnlyNoBundle { source: SourceId }, ShareAlikeIsolatedStore { source: SourceId },
-    Attribution { source: SourceId, text: AttributionId }, PrivateNoEgress { tenant: TenantId },
-}
-```
+All crates use the canonical **`RightsLabel`** and **`LicenceObligation`** types defined in §49.3 (homed in
+`forl-types` S0 so every crate shares one schema without cyclic edges; replaces earlier `Rights` / `RightsSet` drafts
+in Parts II, IV, VI, and VIII).
```
*(Also align `07_partIV.md` L294–297, `09_partVI.md` L1233, and `11_partVIII.md` L244/358/374 to cross-reference §49.3's `RightsLabel`.)*

---

### `R1-agy_1-26` — Deduplicate and reconcile `ConstraintPassport`/`GapCause`, `ForecastSlot`, and `ForecastRegistration`

- **Target:** `planning/plan_parts/04_partIII_b.md` §16.2.7 (L143–151), `planning/plan_parts/08_partV.md` §35.3 & §35.7 (L332–335, L448–450), `planning/plan_parts/09_partVI.md` §42.4 & §43.3 (L395–406, L569–570), `planning/plan_parts/10_partVII_appI.md` §52.4 (L1397–1401), `planning/plan_parts/02_partII.md` §10.2 (L531–546)
- **Category:** `dedupe`
- **Severity:** `medium`
- **Rationale:**
  Three durable M1 schemas are defined multiple times with incompatible fields, enum variant names, and ID formats:
  1. **`ConstraintPassport` & `GapCause`:**
     - `04_partIII_b.md` L143: `id = "<UnitId>#<constraint>"`, omits `staleness_budget_ns`.
     - `08_partV.md` L448: `constraint`, `issued_at`, `valid_until`, `assumed`, `dual_hint`, and `GapCause { Stale, Unshared, ... }` (short variant names!).
     - `09_partVI.md` L395: `id = "PP-<site>-<unit>-<name>"`, `origin`, `owner`, `value`, `evidence`, `verified_at`, `staleness_budget_ns`, `consumers`, `dual: Option<DualRange>`, and `GapCause { StaleConstraint, UnsharedConstraint, ... }` (matching `04_partIII_b.md` & `06_partIII_d.md`).
  2. **`ForecastSlot`:** `08_partV.md` §35.3 L332 defines the battery's fixed slot *specification* (`task, observable, horizon, rule, resolution, baseline, denominator`) plus `SlotFill { Filled(Forecast), Missing }`, while `09_partVI.md` §43.3 L569 defines a completely different `ForecastSlot` struct (`key, estimand, resolves_at, dist, missing`) on `DecisionCard`.
  3. **`ForecastRegistration`:** `02_partII.md` §10.2 L531 defines a 14-field record in `forl-claim` (two RFC 3161 TSA receipts, both UTC and Sim axes), while `10_partVII_appI.md` §52.4 L1397 defines a 7-field record in `forl-public` (single `rfc3161_token: Vec<u8>`, UTC only).
  - **Fix:** Establish one authoritative home per type:
    - `ConstraintPassport` & `GapCause` → `09_partVI.md` §42.4 (crate `forl-unitops`, adopting `PP-<site>-<unit>-<name>` and `StaleConstraint`/`UnsharedConstraint`, using `SimDurationNs` for `staleness_budget_ns`); cross-reference from §16.2.7 and §35.7.
    - `ForecastSlot` (spec) + `SlotFill` (filled entry) → `08_partV.md` §35.3 (crate `forl-gym-contract`), and have `09_partVI.md` §43.3 `DecisionCard.forecasts` carry `Vec<SlotFill>` rather than redefining `ForecastSlot`.
    - `ForecastRegistration` → `02_partII.md` §10.2 (crate `forl-claim`, stored in `forl-store`), and have `10_partVII_appI.md` §52.4 cross-reference it.

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ -447,5 +447,4 @@
                           body: HandoffBody }
-pub struct ConstraintPassport { id: PassportId, constraint: ConstraintRef, owner: SeatId, issued_at: SimTimeNs,
-                                valid_until: SimTimeNs, assumed: Quantity, dual_hint: Option<DualHint> /* advisory, E084 */ }
-pub enum GapCause { Stale, Unshared, ModelError, Execution, Exogenous }
+// `ConstraintPassport` (id "PP-<site>-<unit>-<name>", verified_at, staleness_budget_ns, dual: Option<DualRange>)
+// and `GapCause` ({StaleConstraint, UnsharedConstraint, ModelError, Execution, Exogenous}) are defined canonically in
+// `forl-unitops` (§42.4) and imported here by reference.
 ```
```

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -561,10 +561,8 @@
     pub passports: Vec<PassportId>, pub evidence: Vec<ClaimRef>,
-    pub forecasts: Vec<ForecastSlot>,        // fixed per class/task; ≥ 1 (FORL-REF-707)
+    pub forecasts: Vec<SlotFill>,            // fills for the task's fixed ForecastSlots (§35.3); ≥ 1 (FORL-REF-707)
     pub authority: AuthorityClass,           // (class, level) + actor, approver principal, scope, effect digest
     pub effect: Option<EffectIntentRef>,     // at most one; its digest is frozen at preparation
     pub human_acts: Vec<HumanActId>,         // acts required before or after dispatch (§44.6)
     pub refusals: Vec<RefusalPayload>,       // every refusal met while drafting stays on the card
     pub signoffs: Vec<SignoffRef>, pub flags: NoAuthorityFlags,
 }
-pub struct ForecastSlot { pub key: ForecastKey, pub estimand: String, pub resolves_at: SimTimeNs,
-    pub dist: Option<QuantileSet>, pub missing: Option<MissingReason> } // a missing slot is scored as missing
 ```
```

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ -1395,7 +1395,5 @@
     visibility: Visibility,                  // Public | Internal (publication guard, §52.5)
 }
-pub struct ForecastRegistration {
-    question_id: QuestionId, entrant: EntrantId,  // archetype ensemble@version | gym agent row id | external entrant
-    forecast: Forecast,                           // Quantiles{q05..q95} | Bernoulli(p) | Abstain
-    registered_utc: SimTimeNs, rfc3161_token: Vec<u8>, prev: Digest32, digest: Digest32,   // hash chain
-}
+// `ForecastRegistration` is defined canonically in `forl-claim` (§10.2; stored in `forl-store`, two RFC 3161 TSA
+// receipts on TimeAxis::Utc); `forl-public` binds `PublicQuestion` instances to it.
 pub struct Resolution { question_id: QuestionId, vintage: VintageId /* snapshotted */, value: Quantity, resolved_utc: SimTimeNs }
```
*(Also replace the duplicate `ConstraintPassport` struct in `04_partIII_b.md` L143–151 with a cross-reference to `09_partVI.md` §42.4.)*

---

### `R1-agy_1-27` — Fix four build-breaking crate, feature, and struct mismatches around `forl-matdb` / Flange

- **Target:** `planning/plan_parts/11_partVIII.md` §53.5 (L118), §54 (L165, L171, L175), §54.7 (L345); `planning/plan_parts/03_partIII_a.md` §15.4 (L887)
- **Category:** `consistency`
- **Severity:** `medium`
- **Rationale:**
  Four concrete contradictions between Parts III.a, VIII, and IX will trip workspace lint `G-WS-01` or fail compilation at M0/M1:
  1. **Phantom crate `forl-blend`:** `11_partVIII.md` L171 and L345 place blend property-method kernels in `forl-blend`, which **does not exist** in the 71-crate workspace map (`12_partIX.md` §60.3 — blend-rule cards live in `forl-stream`, §20.6 L178).
  2. **M1 feature name mismatch on `forl-matdb`:** `11_partVIII.md` L165/L175 names the M1 feature `pseudo-packs`, whereas `12_partIX.md` §60.1 L551 & §60.4 L666 name it `assay`.
  3. **`fs-math`/`fs-ivl` transitive-only claim contradicts Part IX:** `11_partVIII.md` L118 states **`fs-ivl` and `fs-math` are transitive only**, directly contradicting `12_partIX.md` §59.2 L462–463 & FD-19/FD-20 (which make `fs-math` a direct dep of `forl-qty` for `det` strict-mode math and `fs-ivl` a direct dep of `forl-opt` for outward-rounded checker bounds).
  4. **Stale `PseudoBinding.generated_id` in Part III.a:** `11_partVIII.md` §54.3 L252 explicitly dropped `PseudoBinding.generated_id: SpeciesId` (because `PengRobinsonComponentV1` takes no `SpeciesId`, eliminating E050 risk), yet `03_partIII_a.md` §15.4 L887 still includes `generated_id`.

```diff
--- a/planning/plan_parts/11_partVIII.md
+++ b/planning/plan_parts/11_partVIII.md
@@ -116,4 +116,5 @@
 - **FE-08 direct deps of Flange:** `fs-matdb` and `fs-blake3` in `forl-matdb` (`ContentHash` is
   `fs_blake3::ContentHash(pub [u8; 32])`, `fs-blake3/src/lib.rs:459`, not re-exported by `fs-matdb`);
-  `fs-thermochem` in `forl-thermo-bridge`; `fs-qty` in `forl-qty` only. **`fs-ivl` and `fs-math` are transitive
-  only.** FE-30: Cargo still compiles `fs-qty` through `fs-evidence`, `fs-matdb` and `fs-thermochem`; G-SUB-RESOLVE
+  `fs-thermochem` in `forl-thermo-bridge`; `fs-qty` in `forl-qty` only. Within Flange, `fs-ivl` and `fs-math` are
+  transitive only; across the workspace, `fs-math` is a direct dep of `forl-qty` (FD-19) and `fs-ivl` is a direct dep
+  of `forl-opt` (FD-20, §59.2). FE-30: Cargo still compiles `fs-qty` through `fs-evidence`, `fs-matdb` and `fs-thermochem`; G-SUB-RESOLVE
@@ -164,12 +165,12 @@
 | `SpeciesToken` + crosswalk | `forl-types` (token), `forl-matdb` (crosswalk) | validated newtype; crosswalk rows | M0 validation; minting after ruling | OPEN-OWN-02, UA-FORL-02 |
-| Pseudo-components | `forl-assay` fits; `forl-matdb` `pseudo-packs` feature | constitutive-v1 FSMODPK, model ID = PC token | M1 isolated fixtures; M3 production | OPEN-OWN-02, -04; UA-FORL-04 |
+| Pseudo-components | `forl-assay` fits; `forl-matdb` `assay` feature (§60.4) | constitutive-v1 FSMODPK, model ID = PC token | M1 isolated fixtures; M3 production | OPEN-OWN-02, -04; UA-FORL-04 |
 | Assays | `forl-assay` native dataset | `AssayRevision` records, never matdb | M1 | rights (FE-09, FE-23) |
 | Base oils, bitumen, solvents | `forl-matdb` | `material-tsv-v1` OpaqueGrade packs | M2′ internal; M3 packs | OPEN-OWN-02, -04 |
 | Catalysts | `forl-matdb` (static); world (state) | `catalyst-support` packs + `MaterialStateId.process` lifecycle | M3 packs; M4 consumer | OPEN-OWN-02, -04 |
 | Alloys, refractories | `forl-matdb`; consumer `forl-integrity` | `alloy`, `refractory` packs | M3 compile; M4 promotion | OPEN-OWN-02, -04 |
 | Damage mechanisms | `forl-integrity` (K) | open-equation cards + user tables in a `RestrictedClaimSet` | M4 | user API 581/941/939-C copies |
-| Property methods | `forl-assay`, `forl-blend` (K) | registered correlation cards | M1 | oracles O-09, O-11, O-18, O-37 |
+| Property methods | `forl-assay`, `forl-stream` (K) | registered correlation cards | M1 | oracles O-09, O-11, O-18, O-37 |
 | Emitter | `forl-matdb` | `emit`/`place` driving pinned `xtask matdb-pack` | M1 scratch; M3 place | GATE-M3-MATDB |
 
 **FE-02.** M0 `forl-matdb` has no edge to M1 `forl-assay`: the M0 slice is the catalogue reader; pseudo-component
-lowering sits behind a `pseudo-packs` feature that first compiles at M1 (fixture-only, non-durable).
+lowering sits behind the `assay` feature (§60.4) that first compiles at M1 (fixture-only, non-durable).
@@ -344,2 +345,2 @@
-- **DESIGN.** Correlations run as FORL kernels in `forl-assay` (characterisation) and `forl-blend`, with constants
+- **DESIGN.** Correlations run as FORL kernels in `forl-assay` (characterisation) and `forl-stream` (blend rules, §14.10), with constants
```

```diff
--- a/planning/plan_parts/03_partIII_a.md
+++ b/planning/plan_parts/03_partIII_a.md
@@ -886,3 +886,3 @@
-**Pseudo-component binding.** `PseudoBinding {generated_id, pseudo_id, surrogate_elements: Option<ElementalAssayRef>,
-fit, reference}` ties a cut to its matdb pseudo-component (UA-FORL-04). `MaterialRequirement {use_case, state:
+**Pseudo-component binding.** `PseudoBinding {pseudo_id, model_id, surrogate_elements: Option<ElementalAssayRef>,
+fit, reference}` (canonical schema §54.3; no generated `SpeciesId`) ties a cut to its matdb pseudo-component (UA-FORL-04). `MaterialRequirement {use_case, state:
```

---

### `R1-agy_1-28` — Reconcile FA bridge idempotency key (40 B vs 58 B) and `SlotPhase` enum (10 vs 8 variants)

- **Target:** `planning/plan_parts/07_partIV.md`, §31.10 (L986–994) vs `planning/plan_parts/12_partIX.md`, §62.6 (L1147, L1154–1155)
- **Category:** `consistency`
- **Severity:** `medium`
- **Rationale:**
  The outbox protocol between `forl-fa-bridge` and `franken_accounting` disagrees between Parts IV and IX on two wire-level invariants:
  1. **Idempotency key:** `07_partIV.md` L987 uses `forl1:<slot>:<period>:<20-char base32>` (~40 B, only 100 bits of hash), whereas `12_partIX.md` L1154 uses `forl1:<52-char base32>` (58 B ≤ 64 B, full 256-bit BLAKE3 digest). Because `batch_key` (≤ 128 B) already carries the human-readable tuple, §62.6's 58-byte 256-bit key is strictly superior (zero risk of `<slot>` overflow past 64 B and full 256-bit collision resistance).
  2. **`SlotPhase` state machine:** `07_partIV.md` L993 has 10 variants (`Planned, Prepared, Imported, Reviewed, PlannedAtFa, Committed, Refused, Replan, Indeterminate, Drift`) and maps FA exit `7 → Replan`, whereas `12_partIX.md` L1147 has only 8 variants (missing `PlannedAtFa` and `Replan`, and putting `Planned` after `Reviewed`).
  - **Fix:** Adopt §62.6's 58-byte 256-bit idempotency key and unify `SlotPhase` on the full 10-variant state machine (or 9 variants if `Planned` pre-prepare is omitted, keeping `PlannedAtFa` and `Replan` required by FA exit 7), homed canonically in `12_partIX.md` §62.6 with a cross-reference in `07_partIV.md` §31.10.

```diff
--- a/planning/plan_parts/07_partIV.md
+++ b/planning/plan_parts/07_partIV.md
@@ -986,10 +986,9 @@
 losses). Detail is Merkle-folded: `source_digest` is the MMR root over the slice. Idempotency key
-`forl1:<slot>:<period>:<h>`, with h the first 20 base32 characters of BLAKE3("forl1" ‖ book ‖ slot_kind ‖ site ‖
-family ‖ split ‖ period ‖ gen) (~40 B ≤ 64 B); the full tuple goes in `batch_key` (≤ 128 B). Books: BK-USD-GAAP
+is `forl1:<52-char base32>` (58 B ≤ 64 B, full 256-bit `BLAKE3("forl1" ‖ book ‖ slot_kind ‖ site ‖ family ‖ split ‖
+period ‖ gen)`, unified with §62.6); the full readable tuple goes in `batch_key` (≤ 128 B). Books: BK-USD-GAAP
 (RefCo, sites, a 60%-owned LogisticsMLP, RetailCo), BK-USD-TAX, BK-USD-MGMT; no CAD book in v1. Simulated
 principals and books carry a `simulated` flag. FA's auto-reverse is never used (E039).
 
-```rust
-pub enum SlotPhase { Planned, Prepared, Imported, Reviewed, PlannedAtFa, Committed, Refused, Replan,
-    Indeterminate, Drift }
+// `SlotPhase` is defined canonically in §62.6 (`forl-fa-bridge`):
+```rust
 // fa exit → phase: 0 → Committed; 3 → Refused (relayed as FORL-REF-501, exit 8); 6 → inspect (Drift or stale);
 // 7 → Replan; 4/5 → Indeterminate, retry with the same key; 8 → halt the bridge
```

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ -1146,2 +1146,3 @@
-pub enum SlotPhase { Prepared, Imported, Reviewed, Planned, Committed, Refused, Indeterminate, Drift }  // B3 §6
+pub enum SlotPhase { Planned, Prepared, Imported, Reviewed, PlannedAtFa, Committed, Refused, Replan,
+                     Indeterminate, Drift }  // canonical outbox state machine (B3 §6; FA exit 7 → Replan, §31.10)
```

---

### `R1-agy_1-29` — Propagate the `G-SP-03a` / `G-SP-03b` (Day-clock fork latency) split across Parts III and VI

- **Target:** `planning/plan_parts/03_partIII_a.md` §13.5 (L180) & §13.9 (L301–303); `planning/plan_parts/06_partIII_d.md` §24.9 (L268) & §25.8 (L560); `planning/plan_parts/09_partVI.md` §41.10 (L285)
- **Category:** `consistency`
- **Severity:** `medium`
- **Rationale:**
  Part X (`13_partX.md` §66.4 L582–583, L613–622) proved that 64 × 30-day **hourly** forks in ≤ 5 s on 8 cores requires ~473 hourly refinery-years/core-hour — contradicting `G-SP-03a`'s 300 threshold — and therefore split the gate into **`G-SP-03a`** (≥ 300 hourly rate) and **`G-SP-03b`** (64 × 30-day forks in ≤ 5 s on 8 cores on the **Day clock with event zoom**). However, Parts III.a, III.d, and VI still cite the 64-fork latency requirement inside `G-SP-03a` (and `06_partIII_d.md` L560 even contains a doubled typo `G-SP-03a (G-SP-03a)`!).

```diff
--- a/planning/plan_parts/03_partIII_a.md
+++ b/planning/plan_parts/03_partIII_a.md
@@ -179,2 +179,2 @@
-5. **Cost.** The decision's tool budget holds, e.g. 64 forks × 30 days in ≤ 5 s on 8 cores (G-SP-03a).
+5. **Cost.** The decision's tool budget holds, e.g. 64 forks × 30 days in ≤ 5 s on 8 cores on the Day clock with event zoom (G-SP-03b).
@@ -300,5 +300,5 @@
 **BET-02** (meta BET-2; alias BET-SP-02) says L1 truth runs at ≥ 100 refinery-years per core-hour with hourly physics
 (stretch 300). Its falsifier is G-SP-03a measuring < 30 after one optimization cycle, tested at the M0 spike. **G-SP-03a**
-claims ≥ 300 hourly refinery-years per core-hour end to end (n = 180, 6 L1 units, L0 for the rest, utilities, 60 tanks,
-observations) and 64 forks × 30 days in ≤ 5 s on 8 cores. The gate is held, not waived (FE-03). Planning uses 100. Below
+claims ≥ 300 hourly refinery-years per core-hour end to end (n = 180, 6 L1 units, L0 for the rest, utilities, 60 tanks,
+observations); **G-SP-03b** covers 64 forks × 30 days in ≤ 5 s on 8 cores on the Day clock with event zoom (§66.4). Both gates are held, not waived (FE-03). Planning uses 100. Below
```

```diff
--- a/planning/plan_parts/06_partIII_d.md
+++ b/planning/plan_parts/06_partIII_d.md
@@ -267,2 +267,2 @@
-- **DESIGN (derived).** The fork clause of G-SP-03a (64 × 30-day forks in ≤ 5 s on 8 cores) can be met at hourly
+- **DESIGN (derived).** The fork latency gate G-SP-03b (64 × 30-day forks in ≤ 5 s on 8 cores) can be met at hourly
@@ -559,2 +559,3 @@
-| G-SP-03a (G-SP-03a) | ≥ 300 hourly refinery-years per core-hour end to end; 64 × 30-day forks ≤ 5 s on 8 cores | **TARGET** held, not waived (FE-03) |
+| G-SP-03a (rate) | ≥ 300 hourly refinery-years per core-hour end to end | **TARGET** held, not waived (FE-03) |
+| G-SP-03b (forks) | 64 × 30-day forks ≤ 5 s on 8 cores on Day clock with event zoom (§66.4) | **TARGET** held, not waived (FE-03) |
```

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -284,2 +284,2 @@
-- **Cost.** Budgets are sized against G-SP-03a's held claim (64 forks in ≤ 5 s on 8 cores, FE-03) with the interim
+- **Cost.** Budgets are sized against G-SP-03b's held fork claim (64 × 30-day Day-clock forks in ≤ 5 s on 8 cores, §66.4) with G-SP-03a's interim
```

---

### `R1-agy_1-30` — Align Ops-season milestone phase across Parts V and VI (M2, not M1)

- **Target:** `planning/plan_parts/09_partVI.md`, §46.2 (anchor: `| M1 | W1 single site; Planning seasons` L1133–1134) vs `planning/plan_parts/08_partV.md`, §39.2 (L1179, L1185)
- **Category:** `consistency`
- **Severity:** `medium`
- **Rationale:**
  `08_partV.md` §39.2 (L1179, L1185, L1226, L1299) explicitly places **Ops seasons at M2** because Ops seasons depend on Day-clock mixed-frequency market qualification (`G-MKT-06`, FE-10) and are the testbed for standing orders (`BET-10` / `KILL-GYM-ORDERS` at M2). Yet `09_partVI.md` §46.2 L1133 puts Ops seasons (`Scheduler, UnitEngineer, Hse, Logistics`) in the **M1** row, creating a phase-scope conflict for M1 exit (`G-Q001`).

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ -1132,3 +1132,3 @@
-| M1 | W1 single site; Planning seasons (CrudeTrader, Planner, Scheduler, ProductMarketer, Controller on the C0 ledger) and Ops seasons (Scheduler, UnitEngineer, Hse, Logistics); lane G with escalation scoring (G-WAR-03) |
-| M2 | what-if and sandboxes for every seat; frozen-policy season mode for P-lane candidates (DR-X5-12) |
+| M1 | W1 single site; Planning seasons (CrudeTrader, Planner, Scheduler, ProductMarketer, Controller on the C0 ledger); lane G with escalation scoring (G-WAR-03) |
+| M2 | Ops seasons (Scheduler, UnitEngineer, Hse, Logistics, ProductMarketer — after Day-clock `G-MKT-06`, §39.2; BET-10 standing orders); what-if and sandboxes for every seat; frozen-policy season mode for P-lane candidates (DR-X5-12) |
```

---

## Low-Severity Proposals

### `R1-agy_1-31` — Add explicit temperature units (`°R` vs `K`) to Pour/Cloud & Flash rules and reconcile 7 vs 8 disclosed-L0 secondary families (`Polymerization`)

- **Target:** `planning/plan_parts/03_partIII_a.md`, §14.10 (L698–699) & §13.4 (L156); `planning/plan_parts/04_partIII_b.md`, §16.2.8 (L174); `planning/plan_parts/06_partIII_d.md`, §24.3 (L86)
- **Category:** `clarity`
- **Severity:** `low`
- **Rationale:**
  1. **Missing temperature units invite a `PD-01`-class unit bug:** `03_partIII_a.md` L698 writes `PI = (T/1000)^{1/x}` (Hu–Burns / Chevron pour-index convention uses **Rankine `T_R`** `[U]`; plugging `°C` fails at `T ≤ 0`) and L699 writes `log10 BI = −6.1188 + 2414/(T − 42.6)` (Chevron flash-index form uses **Kelvin `T_K`** `[U]`; `2414 K = 4345 °R`, `42.6 K = 76.7 °R`). Both formulas must state their temperature scale explicitly!
  2. **7 vs 8 disclosed-L0 secondary families:** `04_partIII_b.md` §16.2.8 L174 introduces `Polymerization` (`proposed`, `[U]`) as an **8th** disclosed-L0 secondary family (missing from `forl-unitops`'s 22 `UnitKind`s in `12_partIX.md` L600), while `03_partIII_a.md` §13.4 L156 and `06_partIII_d.md` §24.3 L86 list only **seven** secondary families (isom, alky, HCU, visbreaker, SDA, lubes, asphalt). Mark `Polymerization` explicitly as optional M2+ (or register `Poly` in `UnitKind` and update §13.4/§24.3 to eight).

```diff
--- a/planning/plan_parts/03_partIII_a.md
+++ b/planning/plan_parts/03_partIII_a.md
@@ -697,4 +697,4 @@
 | Viscosity | Refutas: VBN = 14.534·ln ln(ν + 0.8) + 10.975, mass-weighted; D341/D7152 log-log | `NonAdditive` | L1 |
-| Pour, cloud | PI = (T/1000)^{1/x}, x ≈ 0.08 pour, 0.05 cloud | `NonAdditive` | L1 |
-| Flash | log10 BI = −6.1188 + 2414/(T − 42.6) | `NonAdditive` | L1 |
+| Pour, cloud | PI = (T_R / 1000)^{1/x}, with T_R in **Rankine** [U], x ≈ 0.08 pour, 0.05 cloud | `NonAdditive` | L1 |
+| Flash | log10 BI = −6.1188 + 2414/(T_K − 42.6), with T_K in **Kelvin** [U] | `NonAdditive` | L1 |
```

```diff
--- a/planning/plan_parts/04_partIII_b.md
+++ b/planning/plan_parts/04_partIII_b.md
@@ -173,2 +173,2 @@
-| Polymerization | proposed | vector [U] | **L0 disclosed** [U] | — | — | no |
+| Polymerization | optional M2+ (`Poly`, outside M1's 7 secondary families) | vector [U] | **L0 disclosed** [U] | — | — | no |
```

---

### `R1-agy_1-32` — Clean up stale `fmine-recon@7ccdef62` pin, `OPEN-TIE-02` 128-obs fallback, and duration-type spelling drift (`SimDurationNs`)

- **Target:** `planning/plan_parts/15_appendices.md`, App. F.8 (L745) & G.2 (L868); `planning/plan_parts/06_partIII_d.md`, §27.11 (`OPEN-TIE-02` L1089); `planning/plan_parts/04_partIII_b.md` §16.2.2 (L59); `planning/plan_parts/02_partII.md` §10.4 (L601)
- **Category:** `consistency`
- **Severity:** `low`
- **Rationale:**
  Three small cross-part inconsistencies create unnecessary friction for implementers:
  1. **Stale `fmine-recon@7ccdef62` pin:** `12_partIX.md` FD-15 (L504) and `13_partX.md` (L1022) moved the pin to **`a99a6eccb5`** (because `7ccdef62` lacks `bias.rs`, `identifiability.rs`, and `certificate.rs`), yet `15_appendices.md` L745 and L868 still cite `7ccdef62`.
  2. **Stale 128-obs cap in `OPEN-TIE-02`:** `06_partIII_d.md` §27.9 L1018 already replaces `fmine-numerics` with **`fsci-sparse`**, yet `OPEN-TIE-02` at L1089 still defaults to `fmine-numerics`'s 128-observation / 64-constraint cap (too small for a single 200 kb/d refinery's ~200–350 meters and ~90–120 balance nodes `[U]`, forcing artificial area-splitting on day 1!). Update `OPEN-TIE-02` so `fsci-sparse` handles full-site linear/bilinear problems directly, keeping area blocking only as a scalability option if dense diagnostics (`identifiability` SVD/QR) exceed budget.
  3. **Duration type spelled four ways:** `SimDurationNs` (`06_partIII_d.md` L381), `SimSpanNs` (`04_partIII_b.md` L59), `SimDuration` (`02_partII.md` L601/683/870), and `SimTimeNs` misused as a duration (`08_partV.md` L333 `horizon: SimTimeNs`). Standardize on `SimDurationNs` (`forl-types`) everywhere.

```diff
--- a/planning/plan_parts/15_appendices.md
+++ b/planning/plan_parts/15_appendices.md
@@ -744,2 +744,2 @@
-**FACT (mining §20.3, R2 §1.3; lifted from `fmine-recon@7ccdef62`, ADR-011).** Measured extensive flows x with
+**FACT (mining §20.3, R2 §1.3; lifted from `fmine-recon@a99a6eccb5`, FD-15 superseding ADR-011's `7ccdef62`).** Measured extensive flows x with
@@ -867,2 +867,2 @@
-| FD-15, -16 | fmine-recon@7ccdef62 → `forl-recon`; fmine-lp (by rev) → `forl-conformance` | lift with provenance-diff test; dev comparator |
+| FD-15, -16 | fmine-recon@a99a6eccb5 → `forl-recon`; fmine-lp (by rev) → `forl-conformance` | lift with provenance-diff test; dev comparator |
```

```diff
--- a/planning/plan_parts/06_partIII_d.md
+++ b/planning/plan_parts/06_partIII_d.md
@@ -1088,2 +1088,2 @@
-| OPEN-TIE-02 (new) | Scale beyond 128 observations and 64 constraints | Block reconciliation by unit or area, tied by the C0 ledger; refuse oversize problems with 903, never truncate |
+| OPEN-TIE-02 (new) | Site-scale reconciliation (> 128 obs / 64 constraints) | Solve site-wide sparse WLS directly via `fsci-sparse` (§27.9, replacing `fmine-numerics`'s 128/64 cap); block by unit/area tied by C0 only if dense identifiability QR/SVD exceeds budget; refuse over-budget problems with 903, never truncate |
```

```diff
--- a/planning/plan_parts/04_partIII_b.md
+++ b/planning/plan_parts/04_partIII_b.md
@@ -58,2 +58,2 @@
-    pub now: SimTimeNs, pub dt: SimSpanNs,          // ADR-024; no RNG here (layer K)
+    pub now: SimTimeNs, pub dt: SimDurationNs,      // ADR-024; canonical duration type (§25.1); no RNG here (layer K)
```
*(Apply the same rename `SimDuration` / duration-typed `SimTimeNs` → `SimDurationNs` in `02_partII.md` L601/683/870 and `08_partV.md` L333.)*
