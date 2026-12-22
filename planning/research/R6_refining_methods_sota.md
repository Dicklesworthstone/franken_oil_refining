# R6: Refining Technical Methods, State of the Art for FrankenOilRefining

Research agent R6 · prepared 2026-11-27 · scope: the published equations, data and benchmarks that a pure-Rust, seeded, deterministic refinery simulator and agent gym needs.

---

## 0. How to read this report

**Purpose.** For each modelling domain this report gives:

1. the standard industrial practice;
2. the best published methods;
3. the equations or model structure an implementer needs;
4. the parameters needed and where public values exist;
5. typical accuracy;
6. known pitfalls;
7. a fidelity ladder from L0 to L3.

It ends with a fidelity ladder per unit, a list of pinned known-answer oracles, and the top modelling risks.

**Fidelity levels used throughout:**

| Level | Meaning | Typical cost per call | Use in the gym |
|---|---|---|---|
| **L0** | Fixed vectors, lookup tables, linear yield or blend rules | ~ns–µs | Planning LP, fast training episodes, very long horizons (years) |
| **L1** | Published empirical correlations with a few state variables (delta-base, correlation-based yields, index blending, FOPDT dynamics) | µs | Default for operations episodes (days to months) |
| **L2** | Lumped kinetics, shortcut thermodynamics, steady-state tray-by-tray with simplified K-values (inside-out inner loop), reduced dynamic models | ms | "Engineer mode" episodes, RTO, unit-level tasks |
| **L3** | Rigorous: cubic EOS with pseudo-components, MESH or inside-out columns, PFR kinetic reactors with heat balance, Gibbs reactors, distributed fouling or corrosion models | 10 ms–s | Oracles, calibration of L0–L2 surrogates, offline validation |

The guiding architectural principle is **calibrate down, not up**. L3 models generate the data that fits the L1 and L2 surrogates. The gym runs L1 or L2 in the loop and uses L3 only to regenerate surrogates or as a held-out "plant truth". This keeps episodes fast and deterministic, and it makes plant-model mismatch a controllable, seeded experimental variable rather than an accident.

**Verification tags:**

- **[V]**: checked against a primary or authoritative secondary source during this research session. The source is listed in §14.
- **[R]**: reproduced from standard literature without being re-checked this session. Treat these coefficients as *to be verified against the cited primary source before pinning as an oracle*.
- **[D]**: derived or computed in this session from [V] equations, for example a closed-form oracle value.

**Units.** Equations are given in the units of the original correlation. Mixing °R with K-form constants is the single most common implementation bug for petroleum correlations; §1.2 has a worked example of exactly this bug. Every Rust correlation should carry a unit-typed signature, for example a newtype `Rankine(f64)`, and a unit-conversion property test.

---

## 1. Crude characterization

### 1.1 Industrial practice

A crude **assay** is a laboratory characterization of a crude. It includes:

- whole-crude properties: API gravity, sulfur, TAN, pour point, RVP, metals (Ni and V), MCRT, salt, and BS&W;
- a **TBP** distillation per ASTM D2892 (15/5 column, up to about 400 °C AET);
- ASTM D5236 potstill for the vacuum residue;
- cut properties for typically 10–20 cuts, such as LPG composition, LSR, naphtha PONA, kerosene smoke and freeze, diesel cetane and cloud, VGO metals and nitrogen, and residue CCR, asphaltenes and viscosity.

Refiners hold assay libraries and update them, for example with Crude Monitoring/"assay management" tools. Commercial simulators then "cut" the curve into pseudo-components.

- **Distillation types.** Lab and online distillations come as ASTM D86 (gasolines and distillates, vol% basis, atmospheric), D1160 (heavy fractions at 10 mmHg), D2887 (SimDis by GC, wt% basis), and D7169 (high-temperature SimDis for residues).
- **Fast assays.** Refiners increasingly use NIR, NMR or FT-ICR-MS-based "rapid assays". They also use composition-based assay prediction, which reconstructs a full assay from a few bulk measurements plus a library of molecules.

### 1.2 Distillation interconversion

**Implementation spine: the API Technical Data Book (TDB) procedures.** The API TDB, Petroleum Refining, is currently in its 10th edition, September 2023 [V: API 2025 catalog]. Procedure 3A1.1 covers D86↔TBP, 3A2.1 covers D1160↔TBP at 10 mmHg, 3A3.2 covers D2887→TBP, and 5A1.19 covers vacuum-to-atmospheric conversion (Maxwell–Bonnell).

**(a) D86 → TBP, 1994 API (Daubert) method** [V: Jechura, Colorado School of Mines CBEN409 lecture notes, which also state that this is consistent with the "API94" option in Aspen Plus]:

$$T_{TBP,50} = 0.87180\,(T_{D86,50})^{1.0258}\qquad(°F)$$
$$\Delta T_{TBP,i} = A_i\,(\Delta T_{D86,i})^{B_i}\qquad(°F\ \text{differences})$$

| Segment | A | B |
|---|---|---|
| 100%–90% (use 99%) | 0.11798 | 1.6606 |
| 90%–70% | 3.0419 | 0.75497 |
| 70%–50% | 2.5282 | 0.82002 |
| 50%–30% | 3.0305 | 0.80076 |
| 30%–10% | 4.9004 | 0.71644 |
| 10%–0% (use 1%) | 7.4012 | 0.60244 |

Accumulate the differences outward from the 50% point. Riazi (ASTM MNL50, 2005) tabulates the same method with constants in K-differences, so do not mix the two tables.

**[D] check (pinned oracle O-05).** D86 = {91, 128, 174, 218, 267, 330, 415} °F at {0, 10, 30, 50, 70, 90, 100}% gives TBP = {14.3, 79.5, 155.6, 218.4, 279.9, 349.3, 538.0} °F. This was reproduced exactly in this session from the Jechura worked example.

**(b) D86 → TBP, 1987 API (Riazi–Daubert) method:** $T_{TBP}=a\,T_{D86}^{\,b}$ with T in °R [V Jechura]:

| % | 0 | 10 | 30 | 50 | 70 | 90 | 95 |
|---|---|---|---|---|---|---|---|
| a | 0.9167 | 0.5277 | 0.7429 | 0.8920 | 0.8705 | 0.9490 | 0.8008 |
| b | 1.0019 | 1.0900 | 1.0425 | 1.0176 | 1.0226 | 1.0110 | 1.0355 |

This form is pointwise. It can produce non-monotonic TBP curves, so keep the 1994 method as the default and enforce monotonicity as a post-condition.

**(c) D2887 → TBP, 1994 API** [V Jechura]. $T_{TBP,50}=T_{D2887,50}$, and the differences use the same power-law form:

| Segment | 100–95 | 95–90 | 90–70 | 70–50 | 50–30 | 30–10 | 10–0 |
|---|---|---|---|---|---|---|---|
| A | 0.02172 | 0.97476 | 0.31531 | 0.19861 | 0.05342 | 0.011903 | 0.15779 |
| B | 1.9733 | 0.8723 | 1.2938 | 1.3975 | 1.6988 | 2.0253 | 1.4296 |

D2887 is on a **wt%** basis. Convert to vol% with cut densities before blending with D86 or TBP data.

**(d) D1160 → TBP at 10 mmHg.** Treat the curves as equal at ≥50%. Below 50%, convert the differences with a quartic $\Delta T_{TBP}=a\Delta T+b\Delta T^2+c\Delta T^3+d\Delta T^4$ (API Fig. 3A2.1). The 0–10% coefficients are {2.23652561, −1.39334703E−2, 3.6358409E−5, 1.433117E−8}, and the 10–50% coefficients are {1.35673984, −5.4126509E−3, 2.9883895E−5, −6.007274E−8} [V Jechura].

**(e) Sub-atmospheric → normal boiling point (Maxwell–Bonnell, API 5A1.19)** [V Jechura; D]. For 2 ≤ P ≤ 760 mmHg:

$$\log_{10}P=\frac{2663.129X-5.994296}{95.76X-0.972546}$$
$$T'_b=\frac{748.1X}{1/T+0.3861X-0.00051606}\quad(T,T'_b\ \text{in K})$$

Apply the Watson-K correction $T_b=T'_b-2.5f(K_W-12)\log_{10}(P/760)$, with f = 1 for T_b > 400 °F, 0 below 200 °F, and linear in between.

- The equivalent °R form uses 0.2145 and 0.0002867 in place of 0.3861 and 0.00051606.
- **Pitfall found in this session:** using the K-form constants with T in °R returned 572 °F instead of the correct 635 °F. This is pinned oracle O-06: 437 °F at 40 mmHg gives T′_b = 1094.98 °R (635 °F) with K_W = 12.

**(f) Average boiling points (API 2B1.1).**

- VABP = (T10+T30+T50+T70+T90)/5 on D86.
- Slope SL = (T90−T10)/80.
- MeABP = VABP − Δ, with the correction given by ln Δ₄ = −0.94402 − 0.00865 (VABP−32)^0.6667 + 2.99791 SL^0.333 (°F) [V Jechura].
- WABP, MABP and CABP use analogous Δ₁–Δ₃.
- The **Watson K** uses MeABP: $K_W = (\mathrm{MeABP}\,[°R])^{1/3}/SG$. API gravity is $141.5/SG-131.5$.

### 1.3 Pseudo-component ("cut") generation

**Practice.**

- Cut the TBP curve into pseudo-components (hypos) on a fixed temperature grid. Commercial defaults are roughly 25 °F (≈14 °C) wide up to 800 °F, 50 °F to 1200 °F, and 100 °F above that. This gives 30–60 cuts.
- Each cut gets a normal boiling point (mid-volume TBP), SG from the assay gravity curve, and M, Tc, Pc, ω, and so on, from correlations (§1.4).
- If no gravity curve exists, assume constant K_W across cuts and back-solve the K_W that reproduces whole-crude SG [V Jechura]: $K_W = SG_{crude}^{-1}\sum_i v_i (T_{b,i})^{1/3}/\sum v_i$, the volumetric blend of cube-root boiling points.

**Distribution models** for extrapolating the heavy tail and C7+:

- the Whitson (1980) three-parameter gamma pdf in M;
- Riazi's (1989) model, $(T-T_0)/T_0=[(A/B)\ln(1/(1-Y))]^{1/B}$ [V Jechura].

**Recommended Rust design.**

- Keep a canonical internal representation: a **fixed global pseudo-component basis**, for example 1 °C-resolution TBP bins from −50 to 850 °C AET plus discrete light ends C1–C5, H2S, H2, N2, CO2 and H2O.
- Map each crude onto this basis once.
- Planning-level cuts are aggregations of the fine basis. This makes crude blending exact, since it is linear in the fine basis, and makes all downstream unit models crude-agnostic.

### 1.4 Property correlations

**Riazi–Daubert (1980)** two-parameter form [R, re-derived D]: $\theta=a\,T_b^{\,b}SG^{\,c}$.

| θ | a (T_b in K) | b | c | Range |
|---|---|---|---|---|
| M | 1.6607e−4 | 2.1962 | −1.0164 | M 70–300 |
| T_c (K) | 19.06232 | 0.58848 | 0.3596 | T_b 300–620 K |
| P_c (bar) | 5.53027e7 | −2.3125 | 2.3201 | |

The original Hydrocarbon Processing (1980) °R/psia constants are M: 4.5673e−5, T_c: 24.2787 and P_c: 3.12281e9. I confirmed in this session that the °R and K sets convert into each other exactly. That conversion is a good unit property test.

**Riazi–Daubert (1987) extended** (API TDB 2B2.1 for M) [V for M; R for T_c and P_c]: $\theta=a\,e^{(bT_b+cSG+dT_bSG)}T_b^{\,e}SG^{\,f}$. For M, with T_b in K: a = 42.965, b = 2.097e−4, c = −7.78712, d = 2.08476e−3, e = 1.26007, f = 4.98308. The T_c and P_c coefficient sets (Riazi MNL50 Table 2.5) are T_c: {9.5233, −9.314e−4, −0.544442, 6.4791e−4, 0.81067, 0.53691} and P_c (bar): {3.1958e5, −8.505e−3, −4.8014, 5.749e−3, −0.4844, 4.0846}.

[D] sanity check against NIST values for n-alkanes:

| | M | T_c | P_c |
|---|---|---|---|
| n-octane, true | 114.23 | 568.7 K | 24.9 bar |
| n-octane, RD87 | 114.9 | 571.6 K | 24.3 bar |
| n-hexadecane, true | 226.45 | 723.0 K | 14.0 bar |
| n-hexadecane, RD87 | 232.9 | 724.3 K | 13.3 bar |

**Kesler–Lee (1976)** (T in °R, P_c in psia) [R; D-checked]:
$$T_c=341.7+811SG+(0.4244+0.1174SG)T_b+(0.4669-3.2623SG)\,10^5/T_b$$
$$\ln P_c=8.3634-\tfrac{0.0566}{SG}-\big(0.24244+\tfrac{2.2898}{SG}+\tfrac{0.11857}{SG^2}\big)10^{-3}T_b+\big(1.4685+\tfrac{3.648}{SG}+\tfrac{0.47227}{SG^2}\big)10^{-7}T_b^2-\big(0.42019+\tfrac{1.6977}{SG^2}\big)10^{-10}T_b^3$$

- [D] for n-octane: T_c = 568.3 K (true 568.7) and P_c = 24.2 bar (true 24.9).
- The Kesler–Lee M correlation overpredicts light paraffins by about 8% in my check (123 vs 114 for n-octane). Use RD87 for M.

**Acentric factor (Lee–Kesler)** for T_br ≤ 0.8 [R; D-checked, ω(n-octane) = 0.391 vs. true 0.398]:
$$\omega=\frac{-\ln(P_c/1.01325)-5.92714+6.09648/T_{br}+1.28862\ln T_{br}-0.169347T_{br}^6}{15.2518-15.6875/T_{br}-13.4721\ln T_{br}+0.43577T_{br}^6}$$

For T_br > 0.8 (Kesler–Lee): $\omega=-7.904+0.1352K_W-0.007465K_W^2+8.359T_{br}+(1.408-0.01063K_W)/T_{br}$.

The **Edmister** alternative is $\omega=\tfrac{3}{7}\tfrac{\log_{10}(P_c/P_a)}{T_c/T_b-1}-1$.

**Twu (1984)** uses an n-alkane reference-state perturbation. A correlation gives T_c°, P_c°, V_c° and SG° of the hypothetical n-alkane with the same T_b, and the properties are then perturbed by ΔSG = exp(5(SG° − SG)) − 1. It is the default in several simulators for heavy fractions because it extrapolates better above 1000 °F. Implement it from Twu, *Fluid Phase Equilibria* 16:137 (1984) [R].

**Other properties needed per cut:**

- liquid density (Rackett/COSTALD, or simply the assay SG);
- viscosity at two temperatures, ASTM D341 Walther: $\log\log(\nu+0.7)=A-B\log T$;
- molecular type (PNA) via Riazi–Daubert n-d-M type methods;
- hydrogen content (ASTM D3343 or the Riazi C/H correlations), which is needed for H₂-consumption balances;
- sulfur and nitrogen distribution, from the assay curve, interpolated by mid-volume.

**Accuracy.** RD87 and Kesler–Lee give T_c within ~1% and P_c within ~3–5% for T_b < 800 K. M is within 3–5%. Error grows quickly above 850 K AET and for highly aromatic fractions (K_W < 10.5). This is why heavy-end property extrapolation is the top characterization risk.

### 1.5 Property blending rules

Planning LPs need **linear** blending. The standard trick is to blend a nonlinear *index* linearly and back-transform it. Write constraints in linear form as $\sum_i V_i(I_i-I_{spec})\le 0$, which removes the denominator [V Jechura].

| Property | Standard rule | Notes |
|---|---|---|
| SG, aromatics, olefins, benzene (vol%), T-points* | linear by volume | *distillation points are not truly linear. Use blend-curve interpolation (§1.2) or "volume % evaporated at T" (E200, E300) blended linearly |
| Sulfur, N, metals, CCR | linear by **mass** ($w_i = V_i SG_i/\sum V SG$) | volume-based sulfur blending is a classic LP bug |
| RVP | $RVP_{mix}^{1.25}=\sum v_i RVP_i^{1.25}$ [V Jechura] | Chevron index. Alternatives: blending vapor-pressure indices (exponent 1.20–1.25), or rigorous TVP from molar Raoult with M per component. GPSA: TVP@100°F ≈ 1.07 RVP + 0.6 [V] |
| Viscosity (ASTM D7152) | ASTM method: $\log\log(\nu+0.7)$ blended (D341 form). D7152 also defines the **Wright** method and adds correction terms for ν < 2 mm²/s [V ASTM D7152 abstract] | Jechura gives the simple vol-weighted log-log(ν+0.7) form [V] |
| Viscosity (fuel oil) | **Refutas**: VBN = 14.534 ln ln(ν+0.8) + 10.975 (ν in cSt), mass-weighted [R]. Inverse ν = exp(exp((VBN−10.975)/14.534)) − 0.8 | [D] 50/50 wt of 10 cSt and 380 cSt gives 42.2 cSt |
| Pour, cloud, freeze points | Index blending: $PI_i = (T_i/1000)^{1/x}$ with T in °R and x ≈ 0.08 for pour and ≈ 0.05 for cloud (Hu & Burns 1970). Penn State FSC 432 uses a chart lookup in (ASTM 50%, PP) space [V source exists; exponent R] | Semwal & Varshney report updated x ≈ 0.079 [V snippet]. Also note the "pour depressant" nonlinearity: waxy blends can deviate by > 10 °F |
| Flash point | Index: $\log_{10}BI = -6.1188 + 2414/(T-42.6)$ (T in °F) (Wickey–Chittenden 1963) [R] | Mostly governed by the lightest component. Rigorous: Le Chatelier on vapor composition |
| Smoke point, aniline point, cetane | Smoke and aniline: blend index tables. Cetane: blend the **cetane index** linearly or use blending cetane numbers | Cetane number blends nonlinearly with high-aromatic LCO |
| Octane (RON, MON) | Ethyl RT-70 interaction method, below | Linear-by-volume octane is wrong by 1–3 numbers for olefinic or aromatic blends |

**Ethyl RT-70 (Healy et al. 1959) octane blending** [V coefficients: Jechura citing Maples, *Petroleum Refinery Process Economics*, 2nd ed. 2000]:

$$R=\bar R+a_1(\overline{RJ}-\bar R\bar J)+a_2(\overline{O^2}-\bar O^2)+a_3(\overline{A^2}-\bar A^2)^2$$
$$M=\bar M+b_1(\overline{MJ}-\bar M\bar J)+b_2(\overline{O^2}-\bar O^2)+b_3\Big(\frac{\overline{A^2}-\bar A^2}{100}\Big)^2$$

Here J = R − M (sensitivity), O and A are olefins and aromatics in vol%, and overbars are volume averages.

| Fit set | a₁ | a₂ | a₃ | b₁ | b₂ | b₃ |
|---|---|---|---|---|---|---|
| 75 blends | 0.03224 | 0.00101 | 0 | 0.04450 | 0.00081 | −0.00645 |
| 135 blends | 0.03324 | 0.00085 | 0 | 0.04285 | 0.00066 | −0.00632 |

Other octane blending methods:

- **Stewart (1959)** blends with olefin-weighted "blending octane" terms.
- **Morris (1975)** uses pairwise interaction coefficients: $R=\sum v_iR_i+\sum_{i<j}I_{ij}v_iv_j$.
- The **Twu–Coon (1997)** interaction model is widely used in blend optimizers.
- **Bonus/blending-value** methods are the planning-LP workhorse. Each component gets a *blending* octane (BON) that differs from its neat octane, and the BON is updated by recursion as the pool changes.
- For the gym: L0 is linear BON, L1 is RT-70, and L2 is the Morris/Twu–Coon pairwise model with seeded "true" interaction coefficients. That makes the plant's octane slightly different from the planner's model, which is a realistic giveaway source.

**Cetane index, ASTM D4737 Procedure A** [R; D-checked]:
$$CCI=45.2+0.0892T_{10N}+(0.131+0.901B)T_{50N}+(0.0523-0.420B)T_{90N}+0.00049(T_{10N}^2-T_{90N}^2)+107B+60B^2$$

with $B=e^{-3.5D_N}-1$, $D_N=D-0.85$ (D is density in g/mL at 15 °C), $T_{10N}=T_{10}-215$, $T_{50N}=T_{50}-260$ and $T_{90N}=T_{90}-310$ (°C, D86).

- **Analytic oracle O-09:** D = 0.85 with T = (215, 260, 310) gives exactly 45.2.
- [D] D = 0.84 with T = (220, 270, 330) gives 51.73.
- D4737 states that Procedure A errors are within ±2 CN for 65% of fuels in the 32.5–56.5 range, and it excludes biodiesel blends [V ASTM abstract].

**Volumetric shrinkage, API MPMS 12.3** [V Jechura]: $S=4.86\times10^{-8}C(100-C)^{0.819}(G_L-G_H)^{2.28}$ (vol%), where C is the vol% of the light component. Oracle O-07: 5,000 bbl of 86.5 °API with 95,000 bbl of 30.7 °API gives S = 0.0972% and V_mix = 99,903 bbl.

### 1.6 Crude compatibility and asphaltene stability

**Wiehe Oil Compatibility Model (OCM)** (Wiehe & Kennedy 2000, *Energy & Fuels* 14:56; Wiehe 2012, *Energy & Fuels* 26:4004) [V references and model structure; ExxonMobil patents US5871634 and US5997723]:

- Each oil has an insolubility number **I_N** and a solubility blending number **S_BN**, on a scale where n-heptane = 0 and toluene = 100: $I_N = 100(\delta_f-\delta_H)/(\delta_T-\delta_H)$ and $S_{BN}=100(\delta_{oil}-\delta_H)/(\delta_T-\delta_H)$.
- The **heptane dilution test** finds the volume V_H of heptane that just flocculates asphaltenes from V_O of oil. The **toluene equivalence test** finds the minimum toluene % (TE) in a heptane–toluene mix that keeps asphaltenes soluble at high dilution.
- Then $I_N\approx TE$ and $S_{BN}=I_N(1+V_H/V_O)$ [R derivation consistent with the volume-average rule].
- **Mixture rule:** $S_{BN,mix}=\sum_i V_iS_{BN,i}/\sum V_i$. The blend is **compatible iff $S_{BN,mix}>\max_i I_{N,i}$** over all oils in the mixture, including order-of-addition transients. Patents use a margin, for example S_BN,mix > 1.4 × I_N,max [V].
- Non-asphaltenic oils (I_N = 0) can still precipitate others' asphaltenes. Paraffinic shale or condensate added to a heavy sour crude is the classic incompatibility, which causes preheat-train fouling and desalter upsets.

**Other stability indices:**

- **P-value** (Shell): P = 1 + X_min, where X_min is the mL of n-cetane per g of residue to incipient flocculation. Visbreaker tar is typically required to have P ≥ 1.05–1.15 [R].
- **ASTM D7157** gives an intrinsic stability S-value with S_a and S_o.
- **ASTM D7060** gives the maximum flocculation ratio and peptizing power.

**Gym use:** carry (I_N, S_BN) per crude; compute the tank-blend S_BN/I_N ratio; and make fouling rate (§7.1) and desalter performance functions of the compatibility margin. This creates a realistic, non-obvious crude-blending constraint that a naive LP misses.

### 1.7 Molecular-level characterization

| Approach | Key references | What it is | Gym role |
|---|---|---|---|
| **Structure-Oriented Lumping (SOL)** | Quann & Jaffe, *IECR* 31:2483 (1992); *Chem. Eng. Sci.* 51:1615 (1996); Jaffe, Freund & Olmstead, *IECR* 44:9840 (2005, resid extension) [R] | Each molecule is a vector of ~22 structural increments (A6, A4, A2, N6, N5, N4…, R, br, me, IH, AA, heteroatoms NS, RS, AN, NN, RN, NO, RO, KO). Reactions are rules on vectors. A typical crude needs ~3,000–20,000 SOL molecules | L3 "molecular truth" for property prediction and reaction rules; too heavy for the loop |
| **Molecular Type & Homologous Series (MTHS)** | Peng (1999) PhD, UMIST; Zhang (1999); Aye & Zhang, *IECR* 44:9712 (2005) [R] | Matrix of rows (homologous series: n-P, i-P, N, A, …) × columns (carbon number or boiling cut). Bulk properties come from molecule-level blending. Fits to PONA, distillation and density | **Recommended L2 representation** for naphtha and gasoline (reformer, isom, blending) |
| **Stochastic reconstruction** | Neurock, Nigam, Trauth & Klein, *Chem. Eng. Sci.* 49:4153 (1994); Hudebine & Verstraete, *Chem. Eng. Sci.* 59:4755 (2004) [R] | Monte Carlo sampling of molecular attributes (number of rings, side-chain lengths, and so on) from pdfs whose parameters are optimized to match analytics | Generating diverse synthetic crudes from a seeded parameter vector, which is good for gym crude libraries |
| **Reconstruction by entropy maximization (REM)** | Hudebine & Verstraete, *Oil Gas Sci. Tech.* 66:437 (2011) [R] | Adjust the mole fractions of a fixed molecule library to maximize Shannon entropy subject to the analytic constraints. It is convex, which makes it fast and deterministic | **Recommended**: deterministic assay completion from partial data. It solves with Clarabel's exponential cone or with Newton on the dual |
| **Composition-based assay prediction** | Industrial (molecular-based assays, "crude fingerprint" NIR/NMR). Academic: Klein et al., *Molecular Modeling in Heavy Hydrocarbon Conversions* (CRC 2006) [R] | Predict full assay from fast measurements using a molecule library | The gym can model "lab budget": cheap fast assay vs. expensive full assay |

### 1.8 Pitfalls

- Mixing vol%, wt% and mol% bases between D86, D2887 and TBP.
- Non-monotonic converted curves.
- Extrapolating the heavy end beyond the potstill EP.
- Volume-basis sulfur blending.
- Inconsistent light-ends handling: the "TBP IBP" versus a measured C1–C5 GC.
- Losing mass on cut aggregation. Enforce mass closure to 1e−9 relative.
- Using K_W from VABP instead of MeABP.

### 1.9 Fidelity ladder: crude and blending

| Level | Characterization | Blending |
|---|---|---|
| L0 | Fixed cut yields and properties per crude (planning assay) | Linear by vol/wt; RVP^1.25; linear BON |
| L1 | Fine TBP basis plus RD87/Kesler–Lee cut properties; constant-K_W gravity | Index blending (Refutas, PPI, flash); RT-70 octane; D4737 cetane |
| L2 | MTHS for C5–C12 and lumped PNA by cut; Wiehe OCM | Pairwise-interaction octane; molar TVP |
| L3 | REM or SOL molecular reconstruction | Rigorous EOS TVP and flash; molecular octane models (out of scope) |

---

## 2. Thermodynamics

### 2.1 Industrial practice

Refinery simulators default to the following:

- **Peng–Robinson** or **SRK** with petroleum pseudo-components for hydrocarbon VLE.
- **Grayson–Streed** (Chao–Seader with GS coefficients) or **Braun K10** for H₂-rich and vacuum systems, especially in older crude and vacuum models.
- **IAPWS-IF97** steam tables for the utility side.
- **API TDB / Lee–Kesler** enthalpy and heat-capacity correlations.
- Specialized packages for amines (electrolyte NRTL or Kent–Eisenberg), sour water (API SWEQ) and glycols.

### 2.2 Cubic EOS

**Peng–Robinson (1976)** [R, textbook-standard]:

$$P=\frac{RT}{v-b}-\frac{a\,\alpha(T)}{v(v+b)+b(v-b)},\quad a=0.45724\frac{R^2T_c^2}{P_c},\ b=0.07780\frac{RT_c}{P_c},\ \alpha=[1+m(1-\sqrt{T_r})]^2$$

- $m=0.37464+1.54226\omega-0.26992\omega^2$.
- **PR78**, for ω > 0.49 and recommended for heavy cuts: $m=0.379642+1.48503\omega-0.164423\omega^2+0.016666\omega^3$.
- Cubic in Z: $Z^3-(1-B)Z^2+(A-3B^2-2B)Z-(AB-B^2-B^3)=0$.
- Fugacity: $\ln\phi_i=\frac{b_i}{b}(Z-1)-\ln(Z-B)-\frac{A}{2\sqrt2B}\Big(\frac{2\sum_jx_ja_{ij}}{a}-\frac{b_i}{b}\Big)\ln\frac{Z+(1+\sqrt2)B}{Z+(1-\sqrt2)B}$.
- van der Waals mixing: $a=\sum\sum x_ix_j\sqrt{a_ia_j}(1-k_{ij})$ and $b=\sum x_ib_i$.

**SRK (Soave 1972):** a = 0.42748 R²T_c²/P_c, b = 0.08664 RT_c/P_c and m = 0.480 + 1.574ω − 0.176ω². **Péneloux volume translation** fixes liquid density without changing VLE.

**Binary interaction parameters for petroleum systems:**

- Hydrocarbon–hydrocarbon k_ij ≈ 0 for similar species.
- **Chueh–Prausnitz** form for light–heavy pairs: $k_{ij}=A\big[1-\big(\frac{2(V_{ci}V_{cj})^{1/6}}{V_{ci}^{1/3}+V_{cj}^{1/3}}\big)^n\big]$.
- **PPR78** (Jaubert & Mutelet, *FPE* 224:285, 2004) gives temperature-dependent group-contribution k_ij(T). It was extended to H₂, CO₂, N₂, H₂S and H₂O. PPR78 is the best published *predictive* option for pseudo-components because it needs only group structure, which MTHS or SOL can supply [R].
- Water–hydrocarbon: **Kabadi–Danner (1985)** SRK modification.
- H₂S/CO₂–hydrocarbon k_ij come from literature tables (Knapp et al., DECHEMA).

**Pitfalls:**

- Cubic EOS liquid densities are off by 5–15% without volume translation.
- PR or SRK with default k_ij poorly predicts H₂ solubility in heavy oils. That matters for hydroprocessing H₂ balance.
- The cubic root choice near critical points must use the Gibbs-energy criterion.
- Never extrapolate α(T) above T_r > 5. Use Mathias–Copeman or Twu α for supercritical H₂ if needed.

### 2.3 Grayson–Streed / Chao–Seader

$K_i=\nu_i^L\gamma_i/\phi_i^V$, where:

- ν^L comes from a corresponding-states polynomial in (T_r, P_r, ω), $\log\nu=\log\nu^{(0)}+\omega\log\nu^{(1)}$, with a dedicated set for H₂ and CH₄ in GS;
- γ comes from Scatchard–Hildebrand regular solution theory, $\ln\gamma_i=v_i(\delta_i-\bar\delta)^2/RT$;
- φ^V comes from Redlich–Kwong.

It is valid to roughly 260–430 °C and below about 20 MPa. It is still widely used for crude and vacuum heaters and hydrotreater effluent. Coefficients are in Grayson & Streed (6th World Petroleum Congress, 1963) and Chao & Seader (*AIChE J.* 7:598, 1961) [R].

**Gym value:** using GS for the "planner's model" and PR for "plant truth" gives realistic, explainable model mismatch.

### 2.4 Steam: IAPWS-IF97

IF97 covers five regions:

- Region 1, compressed liquid: Gibbs g(p,T).
- Region 2, vapor: g(p,T).
- Region 3, near-critical: Helmholtz f(ρ,T).
- Region 4, saturation: quadratic in β = p^{1/4}.
- Region 5, high-T vapor.

Backward equations T(p,h), T(p,s) and v(p,T) for region 3 come from IAPWS supplementary releases. Official verification values are pinned as oracles O-01 to O-04 [V IAPWS IF97-Rev, Tables 5, 15, 33, 35]:

| Region | Inputs | Pinned outputs |
|---|---|---|
| 1 | T = 300 K, p = 3 MPa | v = 0.100215168e−2 m³/kg, h = 115.331273 kJ/kg, s = 0.392294792 kJ/kg·K, c_p = 4.17301218, w = 1507.73921 m/s |
| 2 | T = 300 K, p = 0.0035 MPa | v = 39.4913866, h = 2549.91145, s = 8.52238967 |
| 2 | T = 700 K, p = 30 MPa | v = 0.542946619e−2, h = 2631.49474 |
| 3 | T = 650 K, ρ = 500 kg/m³ | p = 25.5837018 MPa, h = 1863.43019 |
| 4 | T = 300 / 500 / 600 K | p_s = 0.00353658941 / 2.63889776 / 12.3443146 MPa |

IAPWS recommends verification in 8-byte reals. Existing Rust implementations are `seuif97` (Rust with C and Python bindings, 36 properties, 12 input pairs) and `if97` [V]. These are good cross-checks, but I recommend an in-crate implementation for determinism and auditability, since the IF97 equations are about 1,500 lines.

### 2.5 Enthalpy and heat capacity of petroleum fractions

**Standard practice:** H(T,P) = H^ig(T) + departure(T,P).

- The ideal-gas part comes from the **Lee–Kesler (1975) ideal-gas c_p correlation** in K_W and ω: $c_p^{ig}=A_0+A_1T+A_2T^2-C(B_0+B_1T+B_2T^2)$, with $A_0=-1.41779+0.11828K_W$ and so on, and $C=[(12.8-K_W)(10-K_W)/10\omega]^2$ [R]. Alternatively use API TDB 7D procedures.
- The departure comes from the same EOS used for VLE, or from Lee–Kesler corresponding states.
- Liquid c_p can use the Kesler–Lee or Watson–Nelson correlations.
- Reference state: ideal gas at 25 °C with elements or component heats of formation. **Consistency of the reference state across all unit models is mandatory** for reactor heat balances. Use heats of formation per pseudo-component from group contribution or heating value (ΔH_f = −HHV + Σ ΔH_f of combustion products).

**Accuracy:** ±2–5% on enthalpy differences, which is adequate for heater duties. Reactor ΔH_rxn should come from hydrogen consumption (hydroprocessing, roughly 40–60 kJ per mol H₂ consumed for saturation) or from product/feed heat-of-formation differences, not from small differences of large enthalpies.

### 2.6 Flash algorithms

**Rachford–Rice (1952):** $g(\beta)=\sum_i\frac{z_i(K_i-1)}{1+\beta(K_i-1)}=0$.

- Bracket β in $(1/(1-K_{max}),\,1/(1-K_{min}))$ and tighten with the Leibovici–Neoschil window.
- Solve with safeguarded Newton, or Newton on the convex transformed function.
- Negative-flash allowed (Whitson & Michelsen 1989) [R].
- Robust alternatives: Li, Johns & Ahmadi (2012) *FPE* 316:85 [V], and the precision-robust variants documented in Caleb Bell's `chemicals.rachford_rice` [V].

**Michelsen (1982) stability test** (*FPE* 9:1–19; phase split 9:21–40) [R]:

- Tangent-plane distance $tm(\mathbf W)=1+\sum_iW_i(\ln W_i+\ln\phi_i(\mathbf W)-d_i-1)$, with $d_i=\ln z_i+\ln\phi_i(\mathbf z)$.
- The feed is unstable if any stationary point has tm < 0.
- Initialize with Wilson $K_i=\frac{P_{c,i}}{P}\exp[5.373(1+\omega_i)(1-T_{c,i}/T)]$, using both vapor-like ($W=zK$) and liquid-like ($W=z/K$) trials.
- Then run the phase split: successive substitution with GDEM/DEM acceleration, switching to second-order Newton on $\alpha_i=2\sqrt{W_i}$ variables near convergence.

**PH and PS flashes:** use an outer Newton or Brent on T with an inner PT flash, or the Michelsen "Q-function" formulation (Michelsen & Mollerup, *Thermodynamic Models: Fundamentals and Computational Aspects*, 2nd ed., 2007) [R]. They are needed for adiabatic flashes, valves and column feeds.

**Three phases with water:**

- **L1:** free-water assumption, the industry default for refinery hydrocarbon systems below about 200 °C. Water forms a pure aqueous phase, its solubility in hydrocarbon comes from API TDB 9A1 correlations, and hydrocarbon solubility in water is neglected.
- **L3:** full three-phase VLLE flash with Kabadi–Danner SRK or PR with tuned k_ij. Use a stability test after each two-phase solution.

**Pitfalls:**

- Trivial-solution convergence near critical points.
- Failure to detect a second liquid.
- Mismatched K-value and enthalpy models.
- Non-reproducible iteration counts. Pin a maximum number of iterations and the tolerance, and make the iteration sequence deterministic, with no parallel reductions in sums.

### 2.7 Fidelity ladder: thermo

| Level | VLE | Enthalpy | Water/steam |
|---|---|---|---|
| L0 | Fixed split fractions per unit | Fixed specific heats | Steam enthalpy table at a few header pressures |
| L1 | K = f(T, P) from Wilson or Antoine/Maxwell–Bonnell vapor pressure (ideal) | Lee–Kesler c_p, ideal gas plus latent heat | IF97 regions 1, 2, 4 |
| L2 | Grayson–Streed / K10 | Lee–Kesler with departure | Full IF97 |
| L3 | PR78/SRK with PPR78 k_ij, Michelsen stability, VLLE | EOS departure | Full IF97 plus backward equations |

---

## 3. Separation: crude/vacuum distillation, gas plant, amines

### 3.1 Industrial practice

The crude unit runs in this order: desalter → preheat train → furnace → atmospheric column with three to four side strippers and two to three pumparounds → vacuum furnace → vacuum column (wet or dry) with pumparound sections and wash-oil grid.

Products are specified by cutpoints and by **gaps and overlaps**, for example (5% of heavy cut) − (95% of light cut) in D86 °C, with a positive value meaning a gap. Commercial rigorous models (HYSYS, PRO/II, Petro-SIM) use inside-out column algorithms. Planning LPs use fixed cut yields per crude with **swing cuts**.

### 3.2 Rigorous column models

**MESH equations** for stage j and component i [R, standard]:

- **M:** $L_{j-1}x_{i,j-1}+V_{j+1}y_{i,j+1}+F_jz_{i,j}-(L_j+U_j)x_{i,j}-(V_j+W_j)y_{i,j}=0$.
- **E:** $y_{i,j}=K_{i,j}x_{i,j}$, optionally with Murphree efficiency.
- **S:** $\sum_i y_{i,j}=\sum_i x_{i,j}=1$.
- **H:** the enthalpy balance with Q_j.

Here U and W are liquid and vapor side draws. Pumparounds are liquid draws that return cooled to a higher stage. Side strippers are separate small columns whose vapor returns to the main column.

Solution methods:

- **Bubble-point (Wang–Henke 1966)** for narrow-boiling columns. **Sum-rates** for absorbers.
- **Naphtali–Sandholm (1971)** simultaneous Newton, which is robust with good initialization.
- **Inside-out (Boston & Sullivan 1974; Boston 1980; Russell 1983)**:
  - The inner loop uses simple models, $\ln K_{i,j}=\ln\alpha_{i,j}+\ln K_{b,j}$ with $\ln K_{b,j}=A_j-B_j(1/T_j-1/T^*)$ and enthalpy linear in T, and solves for **stripping factors** $S_j=K_{b,j}V_j/L_j$.
  - The outer loop updates the α, A, B and enthalpy parameters from rigorous thermo.
  - Inside-out is the industry standard because the rigorous thermo calls (the expensive part) are few.
  - Russell's (1983) formulation handles crude columns with side strippers and pumparounds [R].
- **Equation-oriented** formulations (IDAES, gPROMS style) with Newton, complementarity for phase disappearance, and homotopy initialization.

**Crude-column specifics:**

- stripping steam to the bottom and side strippers;
- **overflash** of 2–5 vol% of feed;
- flash-zone pressure and temperature (~340–370 °C) limited by cracking;
- vacuum flash-zone temperature ~380–420 °C;
- HVGO metals and CCR entrainment via a wash-section efficiency.

**Pumparound duty** is a degree of freedom that trades heat recovery (preheat-train CIT) against internal reflux and fractionation quality. This is a real and valuable optimization lever for the gym.

### 3.3 Shortcut (FUG) methods [R, standard]

- **Fenske:** $N_{min}=\ln\!\big[\frac{x_{LK,D}}{x_{HK,D}}\frac{x_{HK,B}}{x_{LK,B}}\big]/\ln\alpha_{LK,HK}$.
- **Underwood:** $\sum_i\frac{\alpha_iz_i}{\alpha_i-\theta}=1-q$, then $R_{min}+1=\sum_i\frac{\alpha_ix_{i,D}}{\alpha_i-\theta}$.
- **Gilliland (Molokanov form):** $Y=\frac{N-N_{min}}{N+1}=1-\exp\!\Big[\frac{1+54.4X}{11+117.2X}\frac{X-1}{\sqrt X}\Big]$ with $X=\frac{R-R_{min}}{R+1}$.
- **Kirkbride feed stage:** $N_R/N_S=[(z_{HK}/z_{LK})(x_{LK,B}/x_{HK,D})^2(B/D)]^{0.206}$.

For crude columns, **Packie (1941)** and **Watkins (*Petroleum Refinery Distillation*, 1979)** give gap/overlap versus reflux and stage correlations (Packie charts). These are the right L1 for "fractionation quality as a function of pumparound and reflux".

### 3.4 Planning-level CDU models

1. **Fixed cut yields** per crude (L0). Product = Σ_c F_c y_{c,k}, with properties averaged linearly.
2. **Swing cuts.** A swing cut s lies between cuts k and k+1. Its volume $V_s=\sum_cF_cy_{c,s}$ is split by decision variables $x_{s\to k}+x_{s\to k+1}=V_s$, and properties are averaged with the base cut. The **improved swing-cut** model (Menezes, Kelly & Grossmann, *IECR* 52:18324, 2013) splits each swing cut into "light" and "heavy" portions with different properties [R]. It is linear and LP-friendly, and it is the recommended L1 for planning.
3. **Fractionation-index (FI) models** (Geddes, *AIChE J.* 4:389, 1958; Alattas, Grossmann & Palou-Rivera, *IECR* 50:6860, 2011; and the multiperiod MINLP of Alattas et al., *IECR* 51:12852, 2012) [R]:
   - Each product split follows a Fenske-like relation $\ln(d_i/b_i)=FI_k\ln(P^{sat}_i/P^{sat}_{ref})+c_k$ over pseudo-components i.
   - The FI is fitted per section.
   - FI models capture cut overlap (tails) with a few parameters and stay nonlinear-but-smooth.
   - This is the recommended **L2** CDU model: it has realistic tails and costs microseconds.
4. **Hybrid/inferential** models (Mahalec & Sanchez, *Comput. Chem. Eng.* 2012) map tray temperatures to cut points [R]. They are useful for soft sensors (§8).

### 3.5 Gas plant, amine treating and sour water

**Gas plant/saturated gas plant:**

- absorber/sponge absorber (Kremser L1, sum-rates L3);
- deethanizer, debutanizer and C3/C4 splitter (FUG L1, inside-out L3);
- LPG specs (C2 in C3, C5 in C4, H₂S/COS).

**Amine absorber (H₂S/CO₂ with MEA/DEA/MDEA):**

- **Practice:** rich loading is limited by corrosion to about 0.30–0.35 mol acid gas per mol amine for MEA, 0.35–0.45 for DEA and 0.45–0.55 for MDEA. Lean loadings are about 0.005–0.05. Typical circulation runs 5–25 gal amine/lb-mol acid gas [R, Kohl & Nielsen *Gas Purification*, 5th ed. 1997].
- **VLE:** **Kent–Eisenberg (1976)** apparent-equilibrium speciation (amine protonation and carbamate equilibria with T-dependent apparent constants, plus Henry's constants) is the L2 workhorse. **Electrolyte-NRTL** (Austgen et al., *IECR* 28:1060, 1989) is L3 [R].
- **Absorber:** an equilibrium-stage model with Murphree efficiencies (CO₂ is kinetically limited in MDEA, so MDEA selectivity to H₂S is a rate effect). L3 is rate-based with enhancement factors.
- **Gym value:** amine circulation versus steam-to-reboiler versus H₂S slip in fuel gas (SO₂ permit) is a good small control task.

**Sour water stripper:** NH₃/H₂S/CO₂ volatility per **API SWEQ** (API Publication 955, 1978) at L2. Electrolyte NRTL is L3. At L1 use split fractions, for example H₂S > 99.9% removed, residual NH₃ 10–50 ppmw, and steam ~1.0–1.5 lb/gal stripped water [R].

### 3.6 Fidelity ladder: separation

| Unit | L0 | L1 | L2 | L3 |
|---|---|---|---|---|
| CDU/VDU | Fixed cut yields | Swing / improved swing cuts plus Packie gap/overlap | FI model on the fine basis, with pumparound heat balance | Inside-out with side strippers, PR/GS thermo |
| Gas plant columns | Split fractions | FUG | Inside-out with ideal K | Inside-out with PR |
| Amine | Fixed H₂S removal | Loading-limited mass balance | Kent–Eisenberg stage model | e-NRTL rate-based |
| SWS | Splits | Splits plus steam ratio | API SWEQ equilibrium stages | e-NRTL |

---

## 4. Conversion units: kinetic and yield models

### 4.0 The LP representation every unit needs: base and delta-base vectors

Refinery LPs model a unit as a **yield vector** per unit feed. The vector includes negative entries for co-feeds (H₂, iC₄) and utilities (steam, power, cooling water, fuel).

The **delta-base** form corrects the base yields for feed quality away from the base:

$$y_k = y_k^{base}+\sum_q \Delta y_{k,q}\,(q^{feed}-q^{base})\quad\text{(linear in feed flow × quality)}$$

Feed qualities q are K_W, API, CCR, sulfur, and so on. In the LP the term becomes linear because q^feed × F is a pooled quantity. The "relative activity" bookkeeping (Jechura's example) is a convenient way to see it.

[V Jechura example; pinned oracle O-10] Base C5–180 yield 8.1, ΔK_W column 1.0, ΔAPI column 3.6, and relative activities (1, 1, 0.5) give a corrected C5–180 yield of 10.9.

Jechura's alkylation yield vector, per unit butylene, is also a usable L0 template [V]:

| Feeds | Products | Utilities |
|---|---|---|
| butylene −1.0000 | nC₄ 0.1271 | steam 7.28 lb |
| iC₄ −1.2000 | C₅ 0.0680 | power 2.45 kWh |
| | alkylate 1.5110 | CW 2.48 Mgal |
| | alky bottoms 0.1190 | fuel 0.69 MMBtu |
| | tar 0.0096 | |

**Recommended pattern for every conversion unit in FrankenOilRefining:**

1. Implement an L2/L3 kinetic model.
2. Generate a seeded design-of-experiments over feed quality and operating variables.
3. Fit delta-base vectors around several base points, giving a piecewise or multi-base LP like PIMS "multiple base" vectors.
4. Fit an L1 smooth surrogate (polynomial or monotone spline) for the operations loop.

The planner then sees L0 vectors, while the plant runs L1 or L2. This is exactly the real-world LP-versus-plant gap.

### 4.1 Fluid catalytic cracking (FCC)

**Practice.**

- Feed: VGO or resid at 500–540 °C riser outlet, catalyst/oil 5–8, riser residence 2–4 s.
- Regenerator: 680–760 °C in full or partial burn.
- The unit is **heat-balanced**: the coke burned supplies the reaction and feed heat, so coke yield is set by the heat balance rather than by kinetics alone. This "delta-coke" constraint is the defining FCC behavior that any gym model must reproduce.
- APC (DMC) manipulates feed preheat, riser outlet temperature, air rate and the slide valves.

**Lumped kinetics.**

- **Weekman–Nace (1970) 3-lump** (*AIChE J.* 16:397) [V reference; structure R]. Gas oil (A) → gasoline (B) with k₁; A → gas+coke (C) with k₃; B → C with k₂. Gas oil cracking is second order:
  $$r_A=-(k_1+k_3)C_A^2\phi,\quad r_B=k_1C_A^2\phi-k_2C_B\phi,\quad r_C=k_3C_A^2\phi+k_2C_B\phi$$
  Catalyst decay is $\phi=e^{-\alpha t_c}$ (time on stream), the Voorhies coke-on-catalyst law $C_c=At_c^{n}$ (n ≈ 0.5), or $\phi=e^{-k_cC_c}$ (Froment form, preferred because it couples to the coke balance).
- **4-lump** (Lee, Chen & Kwong 1989) separates coke from gas. **5-lump** (Ancheyta-Juárez et al., 1997–1999) splits LPG and dry gas. **10-lump Mobil** (Jacob, Gross, Voltz & Weekman, *AIChE J.* 22:701, 1976) uses paraffins, naphthenes, aromatic rings and aromatic side chains in light and heavy fractions, plus gasoline and C+coke. It includes nitrogen poisoning and aromatic adsorption terms and was the industrial standard for decades [R]. Higher-detail models include Ancheyta's 6-lump and SOL/single-event kinetics (Froment and coworkers).
- **Riser model:** 1-D plug flow of gas with catalyst slip factor ψ ≈ 1.2–2.0, adiabatic, with feed vaporization at the bottom. Integrate in z with an implicit ODE solver; the reactions are stiff when C/O is high.

**Regenerator.**

- Coke burn: $r_{c}=k_cP_{O_2}C_{c}$.
- Intrinsic CO/CO₂ ratio from Arthur (1951): $\mathrm{CO/CO_2}\approx 2512\exp(-6240/T[K])$ [R].
- CO afterburning in the dilute phase.
- Bubbling-bed hydrodynamics via **Kunii–Levenspiel** (*Fluidization Engineering*, 2nd ed. 1991) [R]. Bubble-cloud and cloud-emulsion interchange: $K_{bc}=4.5\,u_{mf}/d_b+5.85\,D^{1/2}g^{1/4}/d_b^{5/4}$ and $K_{ce}=6.77\,(D\varepsilon_{mf}u_b/d_b^3)^{1/2}$.
- Overall first-order rate: $K_f=\gamma_bk+\big[1/K_{bc}+1/(\gamma_ck+[1/K_{ce}+1/(\gamma_ek)]^{-1})\big]^{-1}$.

**Heat and coke balances (L1 core):**

- Riser: $F_{cat}c_{p,cat}(T_{rg}-T_{ROT})=F_{oil}[\Delta h_{vap+sens}(T_{feed}\to T_{ROT})+\Delta H_{crack}]$.
- Regenerator: $\text{coke}\cdot[x_H\,\Delta H_{H_2\to H_2O}+x_C(f_{CO_2}\Delta H_{C\to CO_2}+f_{CO}\Delta H_{C\to CO})]=F_{air}c_p(T_{rg}-T_{air})+F_{cat}c_{p,cat}(T_{rg}-T_{ROT})+Q_{loss}$.
- Heats of combustion: ΔH(C→CO₂) ≈ 32.8 MJ/kg C, (C→CO) ≈ 9.2 MJ/kg C, (H→H₂O, gas) ≈ 120 MJ/kg H [R].
- Delta coke = coke yield/(C/O) ≈ 0.5–1.0 wt%. Air rate follows from stoichiometry plus excess O₂ (full burn about 1–3% O₂ in flue gas).

**Catalyst activity and inventory:**

- Activity balance: $dA/dt=(\dot m_{fresh}/W)(A_{fresh}-A)-k_dA$, with metals deactivation via Ni-equivalent (Ni + V/4, among other definitions).
- Fresh catalyst makeup is about 0.1–0.3 lb/bbl.

**Open benchmark model.** **McFarlane, Reineman, Bartee & Georgakis (1993)**, "Dynamic simulator for a model IV fluid catalytic cracking unit", *Comput. Chem. Eng.* 17:275. The paper gives the complete equation set for the reactor/regenerator section. The model is multivariable, strongly interacting and nonlinear, and the original was distributed in ACSL [V bibliographic record]. Arbel, Huang, Rinard, Shinnar & Sapre (*IECR* 34:1228, 1995) is the standard reference for full-burn and partial-burn multiplicity and control. **These are the best available pinned dynamic oracles for an FCC** [R for numerical content].

**Accuracy.** Industrial 4–5-lump models fit gasoline and conversion yields within ±1–2 wt% after tuning. Untuned "literature" kinetics are off by 5–10 wt%. That is acceptable for a gym if the plant truth is itself a seeded parameterization.

**Pitfalls:**

- Failing to close the heat balance, so coke becomes a free variable.
- Ignoring regenerator multiplicity (partial burn has multiple steady states).
- Ignoring the afterburn temperature constraint.
- Treating gasoline octane as fixed. FCC naphtha RON rises with ROT at about +0.15–0.3 RON/°C.

### 4.2 Hydrocracking

**Practice.**

- VGO, HCGO or DAO feed at 370–420 °C and 100–200 bar H₂, with a pretreat (HDN) bed followed by cracking beds and cold-H₂ quenches.
- Conversion runs 60–100% (with recycle).
- Chemical H₂ consumption is ~1,500–2,500 scf/bbl.

**Models:**

- **Stangeland (1974)** (*Ind. Eng. Chem. Process Des. Dev.* 13:71) discrete-lump yield model, using four parameters [R]:
  - rate constant versus normalized boiling point, $k_i=k_0[T_{r,i}+A(T_{r,i}^3-T_{r,i})]$;
  - product distribution from the cracked lump via a cubic-in-normalized-TBP cumulative function with shape parameter B;
  - light-gas fraction C as an exponential of boiling point.
  - The model was implemented for two-stage units by **Mohanty, Saraf & Kunzru (*Fuel* 70:295, 1991)**.
  - An industrial application with plant-data fitting is Canan & Arkun, WCECS 2012. It treats lumps below ~400 K as not cracking and allows a lump to crack only to lumps at least two removed. Mass balance: $\dot m\,dC_i/dW=-k_iC_i+\sum_jk_jP_{ij}C_j$ [V].
- **Continuous lumping: Laxminarasimhan, Verma & Ramachandran (*AIChE J.* 42:2645, 1996)** [V reference; structure R]:
  - Normalized TBP $\theta=(T-T_l)/(T_h-T_l)$ and reactivity $k=k_{max}\theta^{1/\alpha}$.
  - Species-type distribution $D(k)$.
  - Yield distribution $p(k,K)=\frac{1}{S_0\sqrt{2\pi}}\big[e^{-((k/K)^{a_0}-0.5)^2/a_1}+A-B\big]$, normalized so mass is conserved. Here A and B are offset terms and δ controls the light-end tail.
  - Governing equation: $\frac{dC(k)}{d\tau}=-kC(k)+\int_k^{k_{max}}p(k,K)\,K\,C(K)\,D(K)\,dK$.
  - Five to six parameters, fitted per catalyst. Elizalde & Ancheyta (*Fuel* 90:3542, 2011; *Appl. Catal. A* 382:205, 2010) give solution details and T and P dependence [V].
- **Hydrogen consumption (L1):** an atom balance gives $H_2 = \sum_{prod} m_k w_{H,k}-\sum_{feed} m_f w_{H,f}$, with product H content from cut correlations. This is the most robust method.
- **L2 stoichiometry:** per mol S removed (2–4 mol H₂ depending on molecule), per N (4–5), per aromatic ring saturated (3), per olefin (1), and per C–C scission (1).

### 4.3 Hydrotreating (naphtha, kerosene, diesel, VGO)

**Practice.**

- Fixed-bed trickle reactors at 300–400 °C and 30–150 bar.
- Product sulfur targets are 10 ppm (ULSD) and < 0.5 ppm (reformer feed).
- Units are operated by **WABT**: $WABT=\sum_{beds} w_b(T_{in,b}+2T_{out,b})/3$.
- Catalyst deactivates, so WABT is raised by roughly 0.5–3 °C/month. **End of run (EOR)** is reached at a WABT limit of ~400–420 °C, set by metallurgy, aromatics equilibrium, color or cycle-length economics.

**HDS kinetics:**

- **Apparent nth order:** $\frac{1}{n-1}(S_{out}^{1-n}-S_{in}^{1-n})=k_{app}/LHSV^{\beta}$, with n ≈ 1.5–2.0 for lumped sulfur. The apparent order comes from the reactivity distribution of the sulfur species.
- **Langmuir–Hinshelwood with H₂S inhibition:** $r=\frac{k\,C_S\,C_{H_2}}{(1+K_{H_2S}C_{H_2S})^2}$. A two-lump version separates "easy" (thiophenes and benzothiophenes) from "hard" (4,6-DMDBT) sulfur. The hard lump dominates the ULSD regime; Broderick & Gates (*AIChE J.* 27:663, 1981) give DBT kinetics [R].
- **Korsten & Hoffmann (*AIChE J.* 42:1350, 1996)** three-phase trickle-bed reactor model with two-film mass transfer, H₂ and H₂S solubility (Henry's constants from correlations), and LH HDS rates [V reference]. Mederos & Ancheyta (*Appl. Catal. A* 332:8, 2007) extend it to dynamics and quench [R]. *Use Korsten–Hoffmann as the L3 oracle.* Its pilot-plant data are published in the paper.
- **HDN and HDA:** HDN is first order (organic N inhibits HDS). Aromatics saturation is equilibrium-limited at high T, which causes the "aromatics turnover" above ~370 °C.

**Deactivation:** $k(t)=k_0\,a(t)$ with $a=1/(1+k_dt)$ or coke- and metals-based a(t). Required WABT(t) is found by inverting the conversion equation. This is an excellent **gym mechanic**: the agent chooses throughput and severity, and that consumes catalyst life, which moves the turnaround date.

### 4.4 Catalytic reforming

**Practice.**

- Semi-regenerative units (three to four fixed beds, cycle 6–24 months) or CCR (continuous regeneration).
- 480–530 °C and 3.5–35 bar, H₂/HC 3–8.
- Reformate RON 95–104.
- H₂ yield ~800–1,700 scf/bbl, rising with severity and N + 2A.
- Interheaters between beds because the reactions are strongly endothermic.

**Smith (1959) four-reaction model** (*Chem. Eng. Prog.* 55(6):76) [V that the constants match secondary reproductions; units R]. Lumps are paraffins P, naphthenes N and aromatics A; T is in °R, partial pressures in atm, rates in lb-mol/(h·lb cat):

| Reaction | Rate | Constants |
|---|---|---|
| N ⇌ A + 3H₂ | $r_1=k_{f1}(p_N-p_Ap_{H}^3/K_{p1})$ | $k_{f1}=e^{23.21-34750/T}$, $K_{p1}=e^{46.15-46045/T}$ atm³ |
| N + H₂ ⇌ P | $r_2=k_{f2}(p_Np_H-p_P/K_{p2})$ | $k_{f2}=e^{35.98-59600/T}$, $K_{p2}=e^{8000/T-7.12}$ atm⁻¹ [R] |
| N + (n/3)H₂ → lighter (hydrocracking) | $r_3=k_{f3}\,p_N/P$ | $k_{f3}=e^{42.97-62300/T}$ [R] |
| P + ((n−3)/3)H₂ → lighter | $r_4=k_{f4}\,p_P/P$ | $k_{f4}=e^{42.97-62300/T}$ [R] |

Heats of reaction are roughly +71,000 Btu/lb-mol for dehydrogenation and −36,950 for N→P, with about −51,000 to −56,000 for hydrocracking [R]. Each reactor is an adiabatic PFR, and the temperature drop in reactor 1 is ~50–80 °C.

Higher-fidelity models:

- **Krane et al. (1959)**: 20 lumps and 53 reactions.
- **Ramage et al. (Mobil KINPTR, 1980/1987)**: 13 lumps with coke.
- **Padmavathi & Chaudhuri (*Can. J. Chem. Eng.*, 1997)** [R].
- **Ancheyta-Juárez & Villafuerte-Macías (*Energy & Fuels* 14:1032, 2000)**: carbon-number lumps C6–C11 P/N/A [R]. This is the recommended **L2**, because it maps onto MTHS (§1.7).

**Coke and CCR.** Coke on catalyst runs ~3–7 wt% at the CCR regenerator inlet. Model the coke rate as $\dot c\propto P^{-a}(H_2/HC)^{-b}e^{-E/RT}$ and, for semi-regen, use the cycle length.

**Gym value:** the reformer is the refinery's H₂ source. Severity trades octane-barrels against reformate yield, H₂ and coke, and couples to every hydrotreater.

### 4.5 Isomerization (C5/C6)

Isomerization is equilibrium-limited, and the equilibrium favors branched isomers at low T:

- chlorided alumina at 120–180 °C (needs organic chloride injection, feed S < 0.5 ppm, water-sensitive);
- zeolitic catalyst at 250–280 °C;
- sulfated zirconia in between.

Once-through isomerate RON is ~80–84, and ~87–92 with DIH or PSA recycle. Liquid yield is ~97–99 vol% [R].

- **L1:** approach-to-equilibrium, $x_{iso}=x_{iso}^{eq}(T)-\epsilon$, plus benzene saturation (100%) and an H₂ consumption balance.
- **L2:** Gibbs equilibrium among the C5 and C6 isomers from standard ΔG_f (NIST/TRC) with a kinetic approach factor.

### 4.6 Alkylation (H₂SO₄ vs. HF; ionic-liquid alternatives)

**Practice.** iC₄ plus C₃–C₅ olefins give alkylate with RON 90–98 and MON 88–94.

Key variables:

- external iC₄/olefin ratio (H₂SO₄ 7–10:1; HF 10–15:1);
- reaction temperature (H₂SO₄ 4–10 °C, needing refrigeration; HF 25–40 °C, cooling water);
- acid strength (H₂SO₄ 88–95 wt%; HF 85–92 wt%);
- olefin space velocity and mixing.

Typical yields [R, Gary & Handwerk/Kaiser Ch. 11]:

| Olefin | Alkylate | iC₄ consumed | Alkylate RON |
|---|---|---|---|
| C₄= | ~1.70–1.78 bbl/bbl | ~1.1–1.2 bbl | ~96–98 (RON 97.3 in G&H Table 12.1 [V]) |
| C₃= | ~1.7–1.8 bbl | ~1.2–1.3 bbl | ~90–93 (RON 90.8 [V]) |

Acid consumption:

- **H₂SO₄:** ~13–35 lb per bbl alkylate. It rises sharply with temperature, low I/O, feed contaminants (butadiene, oxygenates, water, mercaptans), C₃= and amylenes.
- **HF:** ~0.1–0.5 lb per bbl, much lower, with ASO (acid-soluble oil) yield as the loss.

**L1 model:**

- alkylate octane as a linear-plus-interaction function of (T, I/O, acid strength, OSV, olefin mix), fitted to published STRATCO/UOP charts;
- acid consumption as an exponential in T plus contaminant terms;
- spent-acid regeneration (SAR) as a sulfur loop.

Detailed kinetics: Albright and coworkers (*IECR* 1988 onward), including the hydride-transfer mechanism. Chevron's ionic-liquid alkylation (ISOALKY) is a newer commercial route [R].

**Gym value:** HF alkylation carries **rare-event risk** (HF release, with mitigation by water spray and modified-HF additives). This is a natural place to model low-probability, high-consequence events.

### 4.7 Delayed coking

**Practice.**

- Vacuum residue (CCR 15–30 wt%) is heated to ~490–505 °C in the furnace and cracks in coke drums operated in pairs (1–3 pairs).
- The cycle is fill 12–24 h, and most modern cokers are designed for 18 h and run at 16 h or less [V Jechura]. After filling come switch, steam-out, water quench, drain, unhead, hydraulic cutting, rehead and test, and warm-up.
- Drum pressure is 1–3.5 bar(g), and the recycle ratio is 0–20%.

**Yields:**

- **Gary & Handwerk correlation (G&H 5th ed., Ch. 5)** in wt% of feed versus feed CCR (wt%) [R; V that G&H give coke, gas and gasoline correlations with gas oil by difference]: coke = 1.6·CCR; gas (C₄⁻) = 7.8 + 0.144·CCR; naphtha = 11.29 + 0.343·CCR; gas oil = 100 − coke − gas − naphtha.
- **Volk et al. (2002)**, from the University of Tulsa coking consortium, give yields versus CCR, temperature and pressure [R]. A 2023 refit for industrial units multiplies gas, gasoline, gas oil and coke by 0.634, 0.589, 1 and 1.116 [V snippet].
- Jechura gives an RCR–CCR conversion, $RCR=\exp[-0.236+0.883\ln CCR+0.0657\ln^2 CCR]$ [V].

**Drum inventory:** the coke mass in a drum follows from 40 CFR 98 Eq. Y-18a, with geometry and default bulk density 0.0191 t/ft³ [V].

**Gym value:**

- The drum cycle is a **discrete-event schedule**, and the coker is often the residue bottleneck.
- Drum switching causes fractionator transients.
- Coke handling and marketing link to commercial modelling, since fuel-grade versus anode-grade coke is a pricing question.

### 4.8 Visbreaking

Mild thermal cracking (440–490 °C) reduces residue viscosity and the cutter-stock requirement. Conversion is limited by **product stability**, measured by P-value or S-value (§1.6).

- **Severity** is the equivalent residence time at a reference temperature (commonly 427 °C/800 °F): $t_{eq}=\int e^{-\frac{E}{R}(\frac1T-\frac1{T_{ref}})}dt$, with E ~ 200–250 kJ/mol [R].
- **L1:** yields linear in severity, with typical conversion to < 350 °C of 10–25 wt%; and stability decreases with severity via $P = P_0 - \beta\,t_{eq}$. The stability constraint binds well before the throughput limit.

### 4.9 Solvent deasphalting (SDA)

Propane, butane or pentane solvent at solvent/oil 4–13 vol/vol, near the solvent critical temperature. DAO yield (the "lift") rises from propane to pentane and with temperature closer to critical.

- **L1:** DAO yield = f(solvent, S/O, T − T_c). Contaminant rejection follows a partition-coefficient model, $X_{DAO}/X_{feed}=\text{lift}^{\beta_X-1}$, with β_X < 1 for metals, CCR and asphaltenes [R].
- **L3:** SAFT- or regular-solution phase equilibrium of the asphaltene–resin–solvent system. This is out of scope except as an offline calibrator.

### 4.10 Steam methane reforming (SMR) and PSA hydrogen

**Practice.**

- Natural gas or refinery gas goes through hydrodesulfurization, ZnO, pre-reformer, reformer tubes (Ni catalyst, 850–900 °C outlet, 20–30 bar, steam/carbon 2.5–3.5), HT shift, (LT shift) and PSA.
- PSA delivers ≥ 99.9% H₂ at 85–90% recovery, and the tail gas fuels the furnace.
- CO₂ is ~9–10 kg per kg H₂ including fuel [R].
- 40 CFR 98 subpart P covers H₂-plant GHG reporting.

**Xu & Froment (1989)** (*AIChE J.* 35:88–96), Ni/MgAl₂O₄, the most widely used SMR kinetics [V reference; parameters R, widely reproduced]:

$$r_1=\frac{k_1}{p_{H_2}^{2.5}}\frac{p_{CH_4}p_{H_2O}-p_{H_2}^3p_{CO}/K_1}{DEN^2},\ r_2=\frac{k_2}{p_{H_2}}\frac{p_{CO}p_{H_2O}-p_{H_2}p_{CO_2}/K_2}{DEN^2},\ r_3=\frac{k_3}{p_{H_2}^{3.5}}\frac{p_{CH_4}p_{H_2O}^2-p_{H_2}^4p_{CO_2}/K_3}{DEN^2}$$

$DEN=1+K_{CO}p_{CO}+K_{H_2}p_{H_2}+K_{CH_4}p_{CH_4}+K_{H_2O}p_{H_2O}/p_{H_2}$, with p in bar and rates in kmol/(kg cat·h). The parameters are:

- k₁ = 4.225e15 exp(−240.1 kJ/mol/RT);
- k₂ = 1.955e6 exp(−67.13/RT);
- k₃ = 1.020e15 exp(−243.9/RT);
- K_CO = 8.23e−5 exp(70.65/RT);
- K_H₂ = 6.12e−9 exp(82.90/RT);
- K_CH₄ = 6.65e−4 exp(38.28/RT);
- K_H₂O = 1.77e5 exp(−88.68/RT).

**Pitfalls:**

- Effectiveness factors are 0.01–0.05 because the reaction is strongly diffusion-limited (Xu & Froment Part II, *AIChE J.* 35:97). Using intrinsic rates without η wildly overpredicts.
- Tube-wall temperature limits (creep life) are the real constraint.

**Ladder:**

- L1: equilibrium at outlet T with an approach-to-equilibrium ΔT of 5–15 °C, plus a firing balance.
- L2: Xu–Froment 1-D PFR with η.
- L3: 2-D tube with furnace radiation (zone method).

### 4.11 Sulfur recovery (Claus) and tail gas

**Practice.**

- In the reaction furnace (≥ 1,250 °C if NH₃ is present), one-third of the H₂S burns to SO₂.
- Claus equilibrium: $2H_2S+SO_2\rightleftharpoons\tfrac{3}{x}S_x+2H_2O$.
- Thermal stage conversion is ~60–70%. Two to three catalytic converters with reheat and condensers bring overall recovery to ~94–97%. A TGTU (SCOT-type hydrogenation plus amine) brings it to 99.8–99.9%, followed by the incinerator [R, GPSA Engineering Data Book Sec. 22].
- Air-demand control holds H₂S:SO₂ = 2:1 by tail-gas analyzer.

**Models:**

- **L1:** fixed conversion per stage as a function of converter temperature.
- **L2:** Gibbs-energy minimization with species H₂S, SO₂, H₂O, S₂, S₆, S₈, COS, CS₂, H₂, CO, CO₂ and N₂, using JANAF/NASA thermo. COS and CS₂ hydrolysis is kinetically limited, and sulfur condensation is set by the sulfur dew point.
- The equilibrium conversion curve has a minimum near 500–600 °C (the shift from S₂ to S₈ speciation), which is a good oracle shape test.

### 4.12 Lube base oils

**Solvent route:**

1. Vacuum distillation into lube cuts.
2. Furfural, NMP or phenol extraction. Raffinate yield falls as VI rises.
3. MEK/toluene dewaxing to a pour point target. Wax yield is a function of n-paraffin content and the dewaxing temperature (pour point ≈ dewax T + 3–6 °C).
4. Hydrofinishing.

**Catalytic route:** hydrocracking/hydrotreating followed by **hydroisomerization dewaxing** (Pt/SAPO-11-type, "ISODEWAXING"), which retains VI and supports Group II and III production.

**Base oil groups (API 1509):**

| Group | Sulfur | Saturates | VI |
|---|---|---|---|
| I | > 0.03% | or < 90% | 80–120 |
| II | ≤ 0.03% | ≥ 90% | 80–120 |
| III | ≤ 0.03% | ≥ 90% | ≥ 120 |

**VI** is calculated per ASTM D2270 from KV40 and KV100 via the L/H tables, and the standard contains worked examples usable as oracles.

**L1 model:** yield–VI tradeoff curves per crude and cut.

### 4.13 Asphalt (bitumen) blowing

Air oxidation of vacuum residue or SDA pitch at 230–290 °C raises the softening point and lowers penetration.

- **L1:** softening point and penetration versus blowing time, as first-order approach to a target, with rate ∝ air rate·exp(−E/RT).
- **Penetration index** (Pfeiffer–Van Doormaal): $PI=\frac{20-500A}{1+50A}$, $A=\frac{\log 800-\log pen_{25}}{T_{R\&B}-25}$ [R]. [D] oracle O-12: pen 100 dmm with R&B 45 °C gives PI = −0.791.
- Emissions defaults (40 CFR 98 Eqs. Y-14/Y-15, uncontrolled) are 1,100 t CO₂ and 580 t CH₄ per MMbbl blown [V].

### 4.14 Conversion fidelity ladder (summary; full per-unit table in §13a)

| Unit | L0 (LP) | L1 (ops loop) | L2 (engineer) | L3 (oracle) |
|---|---|---|---|---|
| FCC | Delta-base on API, K_W, CCR, conversion | 4-lump yield surrogate plus heat and coke balance (algebraic) | 5–6-lump riser PFR, regenerator CSTR with CO/CO₂, activity balance | 10-lump with Kunii–Levenspiel regenerator; Model IV dynamics |
| Hydrocracker | Delta-base at fixed conversion | Conversion-indexed yield curves plus H atom balance | Stangeland discrete lumps on the fine basis with bed heat balance and quench | Laxminarasimhan continuous lumping plus trickle-bed H₂ solubility |
| Hydrotreaters | Vectors (S removal fixed) | nth-order HDS with WABT deactivation | Two-lump LH with H₂S inhibition, multi-bed | Korsten–Hoffmann three-phase |
| Reformer | Vectors at RON | Severity-indexed yields and H₂ (fitted) | Smith four-reaction adiabatic PFR train | Carbon-number PNA kinetics (Ancheyta/Krane) |
| Isom | Vectors | Approach to equilibrium | Gibbs plus approach | — |
| Alky | Vectors per olefin | Octane and acid correlations | Lumped kinetics (Albright-type) | — |
| Coker | G&H CCR correlation | Volk correlation plus drum DES | Kinetic resid cracking (lumped) | — |
| SMR/PSA | H₂ per fuel vector | Equilibrium with approach ΔT | Xu–Froment PFR with η | 2-D tube plus furnace |
| SRU | Fixed recovery | Stage conversion curves | Gibbs with S_x speciation | Gibbs plus kinetics for COS/CS₂ |

---

## 5. Refinery planning and scheduling optimization

### 5.1 Industrial practice

Planning runs monthly, multi-period (1–12 periods) LP or SLP on commercial tools:

- **Aspen PIMS** and **PIMS-AO**, which adds a nonlinear "Advanced Optimization" engine;
- Haverly **GRTMPS**;
- **Spiral** Suite;
- Honeywell **RPMS** (legacy);
- AVEVA **Spiral/Unified Supply Chain**.

Scheduling (days to weeks) uses simulation-based tools (Aspen Petroleum Scheduler/Orion, AVEVA, Honeywell) with heuristics and some MILP. Blending uses nonlinear blend optimizers (BOS/ABC) online.

The core data structure is the **model matrix**:

- crude availability and price;
- unit yield vectors (base plus delta-base);
- capacities (unit feed, utilities, tankage);
- **pooling and recursion** structures (unknown pool qualities);
- product blends with specs (index-linearized);
- demand and price.

### 5.2 LP formulations and recursion

**Mass-balance LP:**

$$\max\ \sum_k p_kS_k-\sum_cc_cC_c-\sum_u o_uU_u\quad\text{s.t. }A\mathbf x=\mathbf b,\ \mathbf x\in[\mathbf l,\mathbf u]$$

Specs are written as $\sum_i V_{i\to b}(q_i-q^{max}_b)\le0$.

- **Pooling.** When a stream's quality q_i is itself the result of upstream mixing (an intermediate tank, or a unit feed whose delta-base depends on feed quality), the term $V_{i\to b}q_i$ is **bilinear**.
- **Recursion (Haverly 1978).** Guess q, solve the LP, recompute q from the solution, and repeat. It can converge to a non-global or non-optimal point, and Haverly demonstrated this on his three-crude pooling problem.
- **Distributive recursion** (PIMS/GRTMPS): write $q_iV_{i\to b}=\hat q_iV_{i\to b}+e_i\,\delta_{i\to b}$. The "error" variable e_i is the difference between the true and guessed pool quality, distributed to destinations in proportion to their share of the pool. The LP then "sees" first-order sensitivity, so convergence is usually fast.
- **Successive LP (SLP)** with trust region: linearize $xy\approx x_0y+xy_0-x_0y_0$ (Palacios-Gomez, Lasdon & Engquist, *Mgmt. Sci.* 28:1106, 1982) [R].
- **Nonlinear** solution with a general NLP solver (PIMS-AO uses such an engine). Initialize from the recursed LP.

### 5.3 Pooling problem and global methods

Formulations:

- **p-formulation** (Haverly): flows and pool qualities.
- **q-formulation** (Ben-Tal, Eiger & Gershovitz 1994): flow fractions.
- **pq-formulation** (Quesada & Grossmann 1995; Tawarmalani & Sahinidis 2002): q plus RLT cuts. It is the tightest standard formulation.

**McCormick envelopes** for $w=xy$ with x ∈ [x^L, x^U] and y ∈ [y^L, y^U]:

$$w\ge x^Ly+xy^L-x^Ly^L,\ w\ge x^Uy+xy^U-x^Uy^U,\ w\le x^Uy+xy^L-x^Uy^L,\ w\le xy^U+x^Ly-x^Ly^U$$

Global methods include spatial branch-and-bound (BARON, ANTIGONE, SCIP, Couenne, Gurobi ≥ 9 nonconvex), piecewise McCormick, and multiparametric disaggregation (Kolodziej, Castro & Grossmann, *J. Global Optim.* 57:1039, 2013) [R]. Misener & Floudas (2009) review benchmark instances.

**Benchmark instances:**

- **Haverly 1**: global optimum profit **400** (MINLPLib "haverly", 12 variables, 9 constraints, best known −400 in minimization form) [V].
- **Haverly 2**: 600, with the product-B demand bound raised [R, standard literature].
- **Haverly 3**: 750, with crude-B cost reduced to 13 [R].
- Foulds 2–5, Ben-Tal 4–5, Adhya 1–4 and RT2 are in MINLPLib and QPLIB [V that MINLPLib and GAMSLib host haverly].
- The GALINI pooling-at-scale paper (arXiv 2105.01687) gives large instances [V exists].

**Implication for a pure-Rust stack:**

- Global pooling at refinery scale is not needed in the loop. The industry runs recursion or SLP and accepts local optima.
- The gym should provide recursion and SLP as the "planner's tool".
- Small-instance global optima (spatial B&B over McCormick relaxations, about 1–2k lines of Rust on top of an LP) serve as **oracles** to score agents that claim better plans.

### 5.4 Crude-oil scheduling MILP/MINLP

**Lee, Pinto, Grossmann & Park (1996)**, *IECR* 35:1630 [V]:

- Discrete time: vessels → storage tanks → charging tanks → CDUs.
- Constraints: inventory bounds, key-component concentration bounds and demand.
- Objective: unloading, sea-waiting, inventory and changeover costs.
- Bilinear tank mixing is linearized by tracking component flows. This introduces the well-known **composition discrepancy** (Li, Karimi & Srinivasan, *AIChE J.* 48:2002, 2002) [R].
- An industrial-size case has 3 vessels, 6 storage tanks, 4 charging tanks and 3 CDUs over 15 intervals [V]. The four test examples in the paper are the de facto benchmark set.

Successors:

- **Jia, Ierapetritou & Kelly (*IECR* 42:3085, 2003)**: continuous-time, event-based [R].
- **Reddy, Karimi & Srinivasan (2004)**.
- **Mouret, Grossmann & Pestiaux (*IECR* 48:8515, 2009)**: priority-slot [R].
- **Li, Misener & Floudas (*AIChE J.* 58:205, 2012)**: continuous-time MINLP with global optimization. It is a rigorous relaxation of Lee's discrete-time model and solves Lee's four instances [V].
- **Castro & Grossmann (*IECR* 53:15127, 2014)**: RTN continuous-time with multiparametric disaggregation [V].
- A 2016 comparison found discrete time better for cost minimization and continuous time better for gross-margin maximization [V].

**Blend scheduling:** Glismann & Gruhn (2001); Jia & Ierapetritou (*IECR* 42:825, 2003) for gasoline blending and distribution; Méndez, Grossmann, Harjunkoski & Kaboré (*Comput. Chem. Eng.* 30:614, 2006) for simultaneous blending and scheduling with iterative linearization of nonlinear blending; Kelly & Mann (*Hydrocarbon Processing*, 2003) for crude blend scheduling [R].

### 5.5 Multi-period, uncertainty and decomposition

- **Multiperiod:** inventory-linked periods with start and end inventory valuation. The end-inventory valuation is a key pitfall, because a wrong value makes the optimizer drain or fill tanks at the horizon. Use LP-derived marginal values as terminal values.
- **Two-stage stochastic programming:** crude purchase decisions are first stage, and operations by scenario are second stage (Yang & Barton, *AIChE J.* 62:1038, 2016; Pongsakdi et al. 2006; Neiro & Pinto, *Comput. Chem. Eng.* 28:871, 2004) [R]. Risk measures: CVaR and downside risk.
- **Robust:** Bertsimas–Sim budget sets on yields and prices.
- **Decomposition:** Lagrangian (across periods or refineries), Benders (crude selection/investment versus operations; Oliveira, Gupta, Hamacher & Grossmann, *Comput. Chem. Eng.* 50:184, 2013), and ADMM for multi-site [R].
- **Shadow prices and marginal values:**
  - The dual of the crude availability constraint is the crude's marginal value; break-even crude price = market price + dual.
  - Product duals give marginal product values.
  - Spec-constraint duals price quality giveaway ($/bbl per octane-number).
  - **Pitfall:** refinery LPs are highly degenerate, so duals are non-unique. Crude valuation should use **parametric/incremental runs**, displacing a marker crude in steps, and report ranges. An interior-point solver returns analytic-center duals, which differ from simplex vertex duals. The gym's scoring must not depend on which dual is chosen.

**Pinned LP oracle (O-14)** [V]. The MO-book refinery LP (Postek, Zocca, Gromicho & Kantor, *Hands-On Mathematical Optimization with Python*, CUP 2025; derived from Seborg et al. *Process Dynamics and Control*, Example 19.3):

| Input | Value |
|---|---|
| Crude 1 | 28,000 available at $72 + $1.5 processing; yields gasoline/kerosine/fuel oil/residual 80/5/10/5% |
| Crude 2 | 15,000 at $45 + $3; yields 44/10/36/10% |
| Product capacities | 24,000 / 2,000 / 6,000 / 2,500 |
| Product prices | $108 / $72 / $63 / $30 |

| Result | Value |
|---|---|
| Optimal profit | **860,275.86** |
| Crude 1 | 26,206.9 |
| Crude 2 | 6,896.6 |
| Capacity shadow prices | gasoline 14.0, kerosine 262.6, fuel oil 0, residual 0 |

### 5.6 Fidelity ladder: planning

| Level | Model | Solver need |
|---|---|---|
| L0 | Single-period LP with fixed vectors and linear blending | LP (dual simplex, warm start) |
| L1 | Multiperiod LP with delta-base and distributive recursion | LP in a loop (warm start critical) |
| L2 | SLP/NLP with nonlinear blending (RT-70) and FI CDU | QP/NLP (SQP over an LP/QP core) |
| L3 | MINLP scheduling (Lee/Li–Misener–Floudas) and stochastic planning | MILP B&B plus spatial B&B (oracle only) |

---

## 6. Dynamics, control and agent benchmarks

### 6.1 Dynamic models for gym realism

**First-order plus dead time (FOPDT)** per (MV, CV) pair:

- Model: $\tau\dot y+y=Ku(t-\theta)$.
- Exact zero-order-hold discretization: $y_{k+1}=ay_k+K(1-a)u_{k-d}$, with $a=e^{-\Delta t/\tau}$ and $d=\lceil\theta/\Delta t\rceil$.
- Use SOPDT or integrating models for levels and pressures.

Typical magnitudes [R, typical APC model libraries]:

| Response | Time constant | Dead time |
|---|---|---|
| CDU side-draw composition to draw rate or pumparound | 20–90 min | 5–20 min |
| Furnace outlet temperature to firing | 2–10 min | |
| FCC ROT to regen slide valve | seconds | |
| FCC regenerator temperature | 10–30 min | |
| Hydrotreater bed temperature | 10–60 min | |
| Reformer octane to inlet temperature | 30–90 min | |
| Tank qualities | days (mixing) | |

**Tanks and inventories:**

- Volume: $dV/dt=\sum F_{in}-\sum F_{out}$.
- Perfect-mixing quality: $d(Vq)/dt=\sum F_{in}q_{in}-F_{out}q$, using mass-basis qualities where appropriate.
- Optional stratification, with two to three layers and a heel.
- Pipelines carry batch plug flow with interface mix volumes.

**Lab and analyzer delays:**

- Lab samples are taken one to three per shift, with results 1–8 h later.
- On-line analyzers have 5–20 min dead time plus a cycle time.
- Inferential (soft-sensor) predictions are bias-corrected when lab results arrive (§8.5).
- This creates genuine **partial observability with delayed, irregular observations**, which most existing gyms lack.

### 6.2 APC, MPC and RTO

**DMC** (Cutler & Ramaker 1980) and **QDMC** (García & Morshedi 1986) [R]:

- Step-response model $\hat y_{k+j}=y^{free}_{k+j}+\sum_{i=1}^{j}s_i\Delta u_{k+j-i}$.
- Dynamic matrix $\mathbf A$ (Toeplitz in step coefficients).
- Objective $\min_{\Delta U}\|\Gamma_y(\mathbf A\Delta U+Y^{free}-R)\|^2+\|\Gamma_u\Delta U\|^2$ subject to bounds on u, Δu and predicted y. This is a QP per step that Clarabel solves directly.
- Industrial MPC layers an **LP/QP steady-state target calculation** above the dynamic QP. The Qin & Badgwell (*Control Eng. Practice* 11:733, 2003) survey describes DMCplus, RMPCT and others [R].

**RTO:**

- Steady-state detection, then parameter estimation (reconciliation, §8), then economic optimization on a rigorous model, then setpoint download to MPC.
- Limitations: plant-model mismatch and slow cycles (Darby, Nikolaou, Jones & Nicholson, *J. Process Control* 21:874, 2011) [R].
- **Modifier adaptation** (Marchetti, Chachuat & Bonvin, *IECR* 48:4804, 2009) corrects gradients with plant measurements [R].
- **Gym value:** the agent's role as "RTO engineer" is to choose targets under mismatch.

**Safety instrumented systems:**

- Standards: IEC 61511 / ISA 84.
- Average probability of failure on demand: 1oo1 ≈ λ_DU·TI/2; 1oo2 ≈ (λ_DU·TI)²/3 + β·λ_DU·TI/2, where β covers common cause [R].
- SIL bands: SIL1 is 1e−2 to 1e−1, SIL2 is 1e−3 to 1e−2, and so on.
- The gym should model SIS trips as discrete events with:
  - demand rate from process excursions;
  - spurious trip rate;
  - bypass state, which is a key human/agent decision with risk consequences;
  - proof-test intervals.

### 6.3 Existing RL and agent benchmarks: what they get right and wrong

| Benchmark | What it is | Gets right | Misses for a refinery-scale gym |
|---|---|---|---|
| **PC-Gym** (Bloor, …, del Rio Chanona, Mowbray; arXiv 2410.22093, 2024) [V] | Gymnasium environments for CSTR, multistage extraction, crystallization, and others, with constraint handling, disturbance generation, modular rewards, and an **NMPC oracle** baseline | Oracle-relative scoring, constraints and disturbances as first-class objects | Single-unit and short-horizon; no economics, inventories, scheduling, lab delays or rare failures |
| **OR-Gym** (Hubbs, …, Grossmann, Wassick; arXiv 2008.06319, 2020) [V] | OR problems (knapsack, VRP, newsvendor, multi-echelon inventory with or without backlog), benchmarked against MILP solved to optimality | Optimization-oracle baselines; supply-chain dynamics | No process physics; stylized |
| **Tennessee Eastman** (Downs & Vogel, *Comput. Chem. Eng.* 17:245, 1993); **revised TE** (Bathelt, Ricker & Jelali, *IFAC-PapersOnLine* 48(8):309, 2015) [V] | Plant-wide, open-loop-unstable reactor/condenser/separator/stripper with 41 measurements, 12 MVs and 21 disturbance (IDV) types | Plant-wide interactions, faults and a standard disturbance set. Wrappers include pyTEP and AIRI's iprl_benchmark (simplified TEP, CSTR, distillation Gym envs) [V] | Generic chemistry; no economics or planning layer; fault set is fixed and well-known, so it can be overfit |
| **BOPTEST** / BOPTEST-gym (Blum, Chen, Wetter, Helsen et al., *J. Building Perf. Sim.* 14(5):586, 2021) [V] | Standardized building emulators (FMUs), a run-time environment, **six standard KPIs** computed by the framework, boundary-condition and forecast data, and test scenarios | **Best design pattern to copy**: frozen emulators, framework-computed KPIs, scenario catalog and forecast API | Not industrial and not multi-agent |
| **Vending-Bench** (Backlund & Petersson, arXiv 2502.15840, 2025) and Vending-Bench 2 [V] | LLM agent runs a simulated vending business over long horizons; v2 is one simulated year with adversarial suppliers, delivery failures and refunds | Long-horizon coherence; agents' failure modes (meltdowns, hallucinated escalation) | Toy economics; no physics |
| **SupChain-Bench** (arXiv 2602.07342, 2026) [V abstract] | LLM supply-chain knowledge plus long-horizon SOP-grounded tool use | SOP/tool-use realism | Not quantitative-physics grounded |
| Others [R]: safe-control-gym, Grid2Op/L2RPN (power grid ops), CityLearn, SustainGym, ChemGymRL, Distillation-Gym (design, COCO/ChemSep-based [V]) | | Grid2Op: multi-timescale, topology actions, and "alarm" human-in-loop features | |

**What a refinery-scale gym needs** (design requirements distilled from the gaps above):

1. **Multi-timescale coupling** in one seeded world clock:
   - seconds to minutes for control (L1/L2 dynamics, optional);
   - hours for operations shifts;
   - days for scheduling;
   - months for planning and turnarounds;
   - years for capital.
   - Use event-driven simulation with fixed-step sub-integrators per unit and deterministic event ordering (timestamp, then priority, then stable ID).
2. **Partial observability:** sensor noise and bias, delayed lab results, sparse analyzers, stale inventories (tank gauges once per shift), and commercial information asymmetry.
3. **Rare, consequential failures:**
   - equipment failure processes (Weibull/NHPP, §7);
   - corrosion and fouling degradation states;
   - SIS trips, crude incompatibility, and loss of containment.
   - Use seeded **importance-sampled** scenario sets so that rare events appear often enough for evaluation without biasing the reported KPIs. Report both natural-frequency and stressed scores.
4. **Multi-agent roles:**
   - planner (monthly LP);
   - scheduler;
   - board operator/APC;
   - trader (crude and product);
   - reliability engineer;
   - HSE/compliance;
   - CFO/capital allocation.
   - Each role has its own action space, information set and KPI. Cross-role contracts (the plan handed to the scheduler, for example) are explicit messages.
5. **Oracle-relative scoring** in the PC-Gym and BOPTEST style: each scenario ships with a reference policy (for example LP with perfect foresight plus a tuned MPC) and framework-computed KPIs:
   - gross margin;
   - giveaway;
   - energy (EII-like);
   - emissions;
   - incidents;
   - inventory deviation;
   - constraint violations.
6. **Frozen emulator versions** and pinned oracles, so scores are comparable across time. This is BOPTEST's key lesson.
7. **Anti-overfitting:** held-out crude libraries generated by stochastic reconstruction (§1.7), held-out price paths, and randomized but seeded plant-truth parameter perturbations.

---

## 7. Reliability and integrity

### 7.1 Fouling (crude preheat train)

**Practice:**

- The preheat train recovers 60–70% of the CDU heat.
- Fouling reduces furnace inlet temperature (CIT) by 10–40 °C over months, costing fuel and CO₂, and sometimes throughput because of furnace or hydraulic limits.
- Exchangers are cleaned on rotation.

**Ebert–Panchal threshold model** (Ebert & Panchal 1997, Engineering Foundation conference on fouling mitigation; presented at San Luis Obispo in 1995) [V via the Wilson, Ishiyama & Polley review "Twenty years of Ebert and Panchal—what next?", *Heat Transfer Eng.* 38:669, 2017]:

$$\frac{dR_f}{dt}=\alpha\,Re^{\beta}\,\exp\!\Big(-\frac{E}{RT_{film}}\Big)-\gamma\,\tau_w$$

- **Panchal et al. (1999):** $\alpha Re^{-0.8}Pr^{-0.33}\exp(-E/RT_{film})-\gamma\tau_w$ [V].
- **Polley et al. (2002):** the exponential is evaluated at the **wall** temperature, and the removal term becomes $\gamma Re^{0.8}$ [V].
- Film temperature $T_{film}\approx T_b+0.55(T_w-T_b)$.
- The **threshold** condition is dR_f/dt = 0. It defines a velocity–wall-temperature boundary below which no net fouling occurs.
- Activation energies are fitted per crude, typically tens of kJ/mol [R]. Some pilot data fit poorly (Knudsen et al.) [V].
- Alternatives: asymptotic Kern–Seaton, $R_f=R_f^\infty(1-e^{-t/\tau})$; and linear fouling.

**Distributed exchanger model:** Coletti & Macchietto (*IECR* 50:4515, 2011) give a dynamic, distributed shell-and-tube model with deposit layer growth, thermal and hydraulic coupling (ΔP rises as flow area falls), and refinery data [R].

**Cleaning scheduling** is an MINLP (Smaïli, Vassiliadis & Wilson 2001; Lavaja & Bagajewicz 2004) [R]. **It is a natural gym task for the reliability-engineer role.**

**Gym mechanics:** make the fouling rate a function of the crude blend's compatibility margin (Wiehe, §1.6), asphaltene content, desalter performance and velocity. This produces real cross-role coupling between trader, planner and reliability engineer.

### 7.2 Corrosion and damage mechanisms

API RP 571 (*Damage Mechanisms Affecting Fixed Equipment in the Refining Industry*, 3rd ed. 2020 [R]) is the taxonomy. The mechanisms the gym should model are:

| Mechanism | Driver | Model |
|---|---|---|
| **High-temperature sulfidation** (H₂-free) | T 230–400 °C, S wt%, alloy | **Modified McConomy curves** (rate vs. T, with sulfur multiplier), per API RP 939-C (sulfidation guideline, 2nd ed. 2019 [R]). McConomy 1963 is the original. Low-Si carbon steel corrodes much faster, which was a factor in the Chevron Richmond 2012 fire |
| **H₂/H₂S sulfidation** | Hydroprocessing effluent | **Couper–Gorman curves** (1971 NACE) rate vs. T and H₂S mol% by alloy [R] |
| **Naphthenic acid corrosion** | TAN > ~0.5 mg KOH/g, 220–400 °C, velocity/shear | API 581 tabulated rates vs. TAN, T, S and velocity. Note the S–NAC interaction: sulfide films can be protective [R] |
| **HTHA** | pH₂, T, time, steel grade, PWHT | **API RP 941 Nelson curves**. The 8th ed. (Feb 2016) added a separate non-PWHT carbon steel curve. Time-dependent curves (WRC) suggest the curve corresponds to about 20 years of service. A 9th ed. with design curves only had passed balloting, but publication was unconfirmed in this session [V] |
| **Ammonium bisulfide (NH₄HS)** | REAC/hydroprocessing effluent | Kp = mol% NH₃ × mol% H₂S; NH₄HS wt% in sour water; velocity limits. API RP 932-B guidance [R] |
| **Ammonium chloride salt deposition** | NH₃ + HCl in overheads and effluents | Deposition when $p_{NH_3}p_{HCl}>K_p(T)$, with ln K_p = A − B/T from the dissociation thermodynamics (ΔH ≈ 176 kJ/mol, NIST) [R] |
| **HCl dew-point corrosion** (CDU overhead) | Chloride salt hydrolysis in the heater (MgCl₂ > CaCl₂ ≫ NaCl) | Desalter efficiency (90–99%) and caustic injection; HCl partition at the water dew point [R] |
| **Polythionic acid SCC, CUI, amine SCC, wet H₂S (HIC/SOHIC)** | Shutdown air/moisture; insulation; amine; sour water | Event-triggered damage susceptibilities (API 581 D_f factors) |

### 7.3 Risk-based inspection (API RP 580/581)

API RP 581 **4th edition was published January 2025** [V], superseding the 2016 3rd edition and its 2019/2020 addenda. A move to sunset the semi-quantitative method has been discussed [V Inspectioneering]. API RP 580 sets the RBI program framework.

Quantitative core [R]:

- $\text{Risk}(t)=PoF(t)\times CoF$.
- $PoF(t)=gff_{total}\times D_f(t)\times F_{MS}$, with generic failure frequencies by component type (on the order of 3e−5/yr for many vessels and pipes) split by hole size.
- **Thinning damage factor** from a Bayesian update of corrosion-rate confidence with inspection effectiveness categories (A–E) and a structural-reliability (β) formulation in the 3rd edition onward.
- CoF from release rate (hole size, phase), consequence area (flammable/toxic) and financial consequence.
- A 5×5 risk matrix.

**Gym role:** the reliability agent chooses inspection plans and turnaround scope. The hidden plant-truth corrosion rate is revealed noisily by inspection, which is a classic POMDP.

### 7.4 Failure-rate data and stochastic failure processes

**Data sources:**

- **OREDA** handbook, 6th ed. 2015 (SINTEF/NTNU/DNV GL, two volumes), now replaced by OREDA@cloud [V]. It is offshore-biased, but pumps, compressors, heat exchangers and valves transfer.
- CCPS *Guidelines for Process Equipment Reliability Data* and PERD.
- IEEE 493 (Gold Book) for electrical equipment.
- exida SERH for SIS devices.
- Lees' *Loss Prevention*.

**Models:**

- Weibull: $R(t)=e^{-(t/\eta)^\beta}$ (β < 1 infant mortality, which matters after turnarounds; β > 1 wear-out).
- Renewal processes for replace-on-failure.
- Minimal-repair **NHPP (Crow–AMSAA)**: $E[N(t)]=\lambda t^\beta$.
- Competing risks across failure modes.
- Equipment-state Markov models (OK, degraded, failed) with condition monitoring.

**Determinism:** sample failure times from a counter-based RNG keyed by (seed, equipment ID, failure mode, renewal index). This makes outcomes reproducible regardless of event-processing order.

### 7.5 Turnarounds and catalyst life

- Major turnarounds come every 4–6 years (FCC and CDU), with minor ones in between.
- Duration is 30–60 days, and cost is about $5–50 per bbl of annual capacity, highly variable [R].
- Planning uses CPM/PERT with resource constraints (RCPSP).
- Catalyst change-outs (hydrotreaters 2–5 y, reformer semi-regen cycles, FCC continuous makeup) are coordinated with turnarounds.
- Startup and shutdown periods have elevated incident rates.

**Gym:**

- The turnaround is a project-scheduling subproblem: duration is a stochastic function of scope and crew.
- The interval decision trades catalyst EOR, fouling and corrosion state against lost margin.

---

## 8. Data reconciliation, yield accounting and soft sensing

### 8.1 Linear reconciliation

The problem is $\min_{\mathbf x}(\mathbf y-\mathbf x)^T\Sigma^{-1}(\mathbf y-\mathbf x)$ subject to $A\mathbf x=0$, with closed form $\hat{\mathbf x}=\mathbf y-\Sigma A^T(A\Sigma A^T)^{-1}A\mathbf y$ (Kuehn & Davidson 1961) [R].

- **Unmeasured variables:** eliminate by **Crowe's matrix projection** (Crowe, Garcia Campos & Hrymak, *AIChE J.* 29:881, 1983) using a QR factorization. Classify variables as observable or unobservable and redundant or non-redundant.
- **Global test:** $\gamma=\mathbf r^TV^{-1}\mathbf r\sim\chi^2_m$, with residual $\mathbf r=A\mathbf y$ and $V=A\Sigma A^T$.
- **Measurement test** (Mah & Tamhane 1982): adjustments $\mathbf d=\Sigma A^TV^{-1}\mathbf r$ with covariance $W=\Sigma A^TV^{-1}A\Sigma$, and $z_j=|d_j|/\sqrt{W_{jj}}\sim N(0,1)$ at a Bonferroni-corrected level.
- **GLR** (Narasimhan & Mah 1987) handles leaks and biases, with serial elimination.
- Reference text: Narasimhan & Jordache, *Data Reconciliation and Gross Error Detection* (Gulf, 2000), whose chapter examples are usable as oracles [R].

**Closed-form oracle O-24 [D]:** one splitter $F_1=F_2+F_3$ with measurements y = (100, 60, 35) and σ = (2, 1, 1).

- r = 5 and V = 4 + 1 + 1 = 6.
- $\hat x = y - \Sigma A^T r/V$ with $A=[1,-1,-1]$, so $\hat x_1=100-4\cdot5/6=96.667$, $\hat x_2=60+5/6=60.833$ and $\hat x_3=35.833$.
- γ = 25/6 = 4.17. That exceeds χ²₁(0.95) = 3.84, so the global test **flags** a gross error.
- Measurement test: $z_1=3.333/\sqrt{16/6}=2.04$. With a single constraint every z_j equals √γ = 2.04, so the error cannot be localized. This "non-identifiability" is itself a useful oracle.

### 8.2 Component and nonlinear balances

- **Bilinear reconciliation** of flows × compositions: sulfur ($\sum F_kw_{S,k}=0$ over a unit including H₂S to the SRU) and hydrogen (make-up + reformer H₂ = consumption + purge + fuel).
- Solve by Gauss–Newton/SQP on the linearized constraints, or by Crowe's (1986) bilinear projection [R].
- Refinery **hydrogen and sulfur balances** are the most diagnostic: the sulfur balance closes to ±2–5% in good refineries [R].
- **Mass versus volume:** reconcile on **mass**. Refinery *volume* gain (processing gain) is real, because product density is lower than crude density; EIA reports US refinery processing gain at roughly 6% of crude input. Mass loss (flare, fuel, unaccounted) is ~0.2–1%. A gym that balances volumes without density will create or destroy money.

### 8.3 Yield accounting systems

The commercial reference is **Sigmafine** (originally Pimsoft, now AVEVA/OSIsoft). It works on a model of nodes (units, tanks) and arcs (meters, pipes) with:

- per-period mass balances;
- tank inventory changes (gauge to GSV to NSV to mass);
- meter uncertainty classes;
- reconciliation with gross-error detection;
- unit-level yield reports feeding back to the planning LP's actual-versus-plan analysis ("model accuracy").

The gym should implement this as the **accounting truth** for scoring, so that agents are scored on reconciled, not raw, numbers, just as in industry.

### 8.4 Custody transfer and tank gauging (API MPMS)

**Relevant MPMS chapters:**

- Ch. 2: tank calibration/strapping.
- Ch. 3: tank gauging, 3.1A manual and 3.1B ATG.
- Ch. 4/5/6: provers and meters.
- Ch. 7: temperature.
- Ch. 8: sampling.
- Ch. 9: density.
- Ch. 10: S&W.
- Ch. 11: physical properties, with 11.1 temperature and pressure volume correction.
- Ch. 12: calculations, with 12.3 shrinkage (§1.5).
- Ch. 13: statistics/uncertainty.
- Ch. 17: marine.

**Calculation chain:**

- $GSV=(TOV-FW)\cdot CTSh\cdot CTPL$
- $NSV=GSV\cdot CSW$
- Mass = NSV × density₆₀ × air-buoyancy factor.

**Volume correction (API MPMS 11.1-2004 / ASTM D1250-04)** [V equation and constants via Wikipedia's summary of the 2004 standard]:

$$C_{TL}=\exp\{-\alpha_{60}\Delta T[1+0.8\alpha_{60}(\Delta T+\delta_{60})]\},\qquad\alpha_{60}=\frac{K_0}{\rho_{60}^2}+\frac{K_1}{\rho_{60}}+K_2$$

ρ₆₀ is in kg/m³, ΔT = t − 60 °F, and δ₆₀ = 0 when correcting to 60 °F.

| Commodity group | K₀ | K₁ | K₂ |
|---|---|---|---|
| Crude oil | 341.0957 | 0 | 0 |
| Fuel oils (−10 to 37.1 °API) | 103.8720 | 0.2701 | 0 |
| Jet/light gas oils (37.1–48 °API) | 330.3010 | 0 | 0 |
| Transition zone (48–52 °API) | 1489.0670 | 0 | −0.00186840 |
| Gasolines (52–100 °API) | 192.4571 | 0.2438 | 0 |
| Lube oils | 0 | 0.34878 | 0 |

The 2004 standard also includes the pressure correction $C_{PL}=1/(1-F(P-P_e))$ with a compressibility F (API 11.2.1 form) [R], the ITS-90 temperature conversion, and specified rounding and iteration procedures for observed-to-base density. **These procedures (rounding, convergence loop) must be implemented exactly for custody-grade agreement.** The standard is purchased. Test properties that need no purchase: C_TL(60 °F) = 1 and monotone in t. Full table values require the licensed standard.

**Typical uncertainties** [R]: ATG level ±1–3 mm; tank volume ±0.1–0.3%; Coriolis ±0.1–0.25%; turbine/ultrasonic ±0.15–0.5%; orifice ±1–2%; plant-internal (non-custody) meters ±2–5%. These numbers drive Σ in §8.1.

### 8.5 Soft sensors and lab-delay handling

- **Inferentials** predict lab properties (cut points, RVP, flash, freeze, octane) from process variables. Methods include PLS/PCR, pressure-compensated tray temperatures, and first-principles (FI-model) inferentials.
- **Bias update** on lab arrival: $b_k=b_{k-1}+\lambda(y^{lab}_{t_s}-\hat y_{t_s})$, evaluated at the **sample time t_s**, not the arrival time, with λ ≈ 0.2–0.5 and outlier rejection.
- **Kalman filtering** with out-of-sequence or delayed measurements uses state augmentation (stacked delay states) or retrodiction.
- **Gym:** the observation API must timestamp samples at the sample time and deliver them at the arrival time. Agents that use future information should be detectably impossible.

---

## 9. Commercial and market modelling

### 9.1 Margins, differentials and netbacks

**Crack spreads:**

- $3{-}2{-}1=[2P_{gasoline}+P_{distillate}-3P_{crude}]/3$ in $/bbl, converting $/gal × 42.
- Other variants: 5-3-2, 2-1-1, and regional ones (USGC: RBOB/ULSD/LLS or WTI MEH; NWE: Brent with EBOB/ULSD).

**Gross product worth:** $GPW=\sum_k y_kP_k$.

- **Netback** = GPW − refining variable cost − freight.
- **Crude differential** = crude price − marker (Brent, WTI, Dubai/Oman). Quality escalators adjust for API and sulfur.
- A crude's **value-in-use** comes from the LP (§5.5). The gym's trader should buy crudes on LP marginal value versus offered differential, which is exactly the real decision.

**Realized versus indicative margin:** realized margins are lower than indicator cracks. Causes include product mix (coke, sulfur, LPG, fuel oil at a discount), secondary-product discounts, crude premiums, RINs, opex, energy and inventory effects.

### 9.2 Freight and logistics costs

- **Worldscale** (Worldscale Association, flat rates published annually per route in $/t): cost = (WS points/100) × flat rate × cargo tonnes.
  - Time-charter equivalent: TCE = (freight revenue − voyage costs)/voyage days.
  - AFRA gives average freight rate assessments.
- **Pipelines** are tariffs per bbl by origin–destination. US interstate oil pipelines are FERC-regulated, with ceiling levels indexed annually to PPI-FG plus an X-factor that is reset in five-year reviews [R; current X-factor not verified].
- Batch cycles, linefill and quality give-up (interface downgrade) all matter.
- **Rail, barge and truck:** per-bbl costs plus a cycle-time model.
- **Transportation LP:** $\min\sum c_{ij}x_{ij}$ subject to supply, demand and capacity. It is the core of regional models (§9.6).

### 9.3 Inventory, contango and carry

- Carry arbitrage holds when $F_T-S_0>c_{storage}+rS_0T+\text{losses}$.
- Convenience yield: $\delta=r+c-\frac{1}{T}\ln(F_T/S_0)$.
- Refiners' working inventory valuation (US: LIFO; IFRS: FIFO/weighted average) creates large accounting-versus-economic differences, which matters for the CFO role.

### 9.4 Hedging

- Minimum-variance hedge ratio $h^*=\rho\sigma_S/\sigma_F$.
- Crack-spread hedges use NYMEX RBOB/HO/WTI or ICE Brent/gasoil.
- Basis risk (location and grade) and margining or liquidity are both risks.
- **Gym:** the trader can hedge forward margins. Scoring must penalize risk (CVaR of the P&L), not just mean P&L.

### 9.5 Environmental credit economics

**RFS RINs.** The obligated party's RVO is $RVO_d=\text{std}_d\times(\text{gasoline}+\text{diesel produced or imported})$ for categories D3, D4, D5 and D6 (nested: cellulosic ⊂ advanced ⊂ total).

- The equivalence value is RINs per gallon: ethanol 1.0, biodiesel 1.5, renewable diesel about 1.6–1.7 [R].
- RIN cost per gallon of obligated fuel ≈ Σ_d std_d·P_RIN,d.
- Small-refinery exemptions add policy jumps.

**California LCFS (and similar programs in OR and WA)** [R]:

- Credits or deficits (t) = $(CI_{std}\cdot EER-CI_{fuel})\times E\times10^{-6}$, with E in MJ and CI in gCO₂e/MJ.
- The schedule of CI standards tightens annually.
- Petroleum gasoline and diesel generate deficits.

**Policy-parameter caution:** RVO volumes, LCFS step-downs and EU ETS benchmarks change by rulemaking. Keep them in **versioned scenario data files**, never in code.

### 9.6 Price-process models for seeded scenario generation

**Single-commodity models** [R, standard finance literature]:

- **Schwartz (1997)** one-factor: $d\ln S=\kappa(\mu-\ln S)dt+\sigma dW$.
- **Gibson–Schwartz (1990)** two-factor with stochastic convenience yield δ: $dS=(\mu-\delta)Sdt+\sigma_1SdW_1$, $d\delta=\kappa(\alpha-\delta)dt+\sigma_2dW_2$.
- **Schwartz–Smith (2000)** short/long: $\ln S=\chi+\xi$, $d\chi=-\kappa\chi dt+\sigma_\chi dW_\chi$, $d\xi=\mu_\xi dt+\sigma_\xi dW_\xi$. This is the recommended crude-price backbone.
- **Jumps:** Merton compound Poisson. **Regime switching:** Hamilton Markov chain, which captures 2008-, 2014-, 2020- and 2022-type regimes.

**Cracks and spreads:**

- Mean-reverting OU with **seasonal mean**, for example a gasoline summer premium: $dX=\kappa(\theta(t)-X)dt+\sigma dW+JdN$.
- Exact discretization: $X_{t+\Delta}=\theta+(X_t-\theta)e^{-\kappa\Delta}+\sigma\sqrt{(1-e^{-2\kappa\Delta})/2\kappa}\,\varepsilon$. This gives a closed-form moment oracle.
- **Cointegration:** product and crude prices are cointegrated. A **VECM** (Engle–Granger 1987; Johansen 1991) keeps cracks stationary while levels wander. A naive independent-GBM generator produces unrealistic, unbounded cracks, which is a common gym pitfall.
- Volatility clustering via GARCH(1,1) innovations.

**Scenario trees** for stochastic planning:

- moment matching (Høyland & Wallace, *Mgmt. Sci.* 47:295, 2001);
- scenario reduction by Kantorovich distance (Dupačová, Gröwe-Kuska & Römisch, *Math. Prog.* 95:493, 2003) [R].

**Determinism:** use counter-based RNG streams (Philox or ChaCha keyed by (seed, stream ID, step)), so that adding a new random consumer does not perturb existing paths.

### 9.7 Regional supply and demand models

- **EIA NEMS** is now open-source on GitHub (github.com/EIAgov/NEMS). It is a snapshot per AEO release and allows the AEO2025 results to be replicated [V].
- Its **Liquid Fuels Market Module (LFMM)** is a regional refinery LP written in **GAMS** and solved with FICO Xpress [V via repository README mirror]. It models refining regions, crude supply curves, product demand, imports and exports, and renewable fuels. It is an excellent public source of **unit yield vectors, capacities and cost structures** for calibrating the gym's regional market.
- Complementary data: EIA refinery capacity reports (unit capacities by refinery), PSM/PSA (balances), and processing-gain and yield statistics.

---

## 10. Emissions and environmental modelling

### 10.1 Combustion emission factors

**AP-42 Ch. 1.4 (natural gas)** [R]:

| Pollutant | Factor, lb per 10⁶ scf |
|---|---|
| CO₂ | ≈ 120,000 |
| CO | 84 |
| NOx, uncontrolled small boilers | ~100 |
| NOx, large wall-fired | ~190–280 |
| NOx, low-NOx burners | ~50–140 |
| PM (total) | 7.6 |
| SO₂ | 0.6 |
| VOC | 5.5 |

These are referenced to 1,020 Btu/scf.

- Refinery fuel gas: compute SO₂ from H₂S content (mass balance), and CO₂ from carbon content (subpart C Tier 3).
- AP-42 Ch. 5.1 covers petroleum refining (FCC, SRU, blowdown, and so on); Ch. 7.1 covers organic liquid storage tanks (standing and working losses, the TANKS 5.x equations); Ch. 13.5 covers industrial flares [R].

### 10.2 GHGRP (40 CFR Part 98)

**Subpart C Table C-1** CO₂ factors, kg/MMBtu HHV [R]:

| Fuel | Factor |
|---|---|
| Natural gas | 53.06 |
| Fuel gas | 59.00 |
| Distillate No. 2 | 73.96 |
| Residual No. 6 | 75.10 |
| Propane | 62.87 |
| Petroleum coke | 102.41 |

CH₄ and N₂O factors are in Table C-2.

**Subpart Y (petroleum refineries)** [V, eCFR §98.253 as of 2026]:

| Source | Method and defaults |
|---|---|
| Flares | Eq. Y-1a/b/2/3, assumed combustion efficiency **0.98**, daily or weekly flare-gas carbon. MVC = 849.5 scf/kg-mol at 68 °F (836.6 at 60 °F) |
| FCC/fluid coker regenerator | Eq. Y-6 (CEMS-style): $CO_2=\sum_h Q_r\frac{\%CO_2+\%CO}{100}\frac{44}{MVC}0.001$, with Q_r measured or from the air/O₂ balance (Eq. Y-7a/b). Eq. Y-8 default: $CO_2=Q_{unit}\cdot CBF\cdot0.001\cdot CC\cdot44/12$, with **CBF = 7.3 kg coke/bbl (FCC), 11 (fluid coking), CC = 0.94** |
| Sulfur recovery | Eq. Y-12, default carbon mole fraction in sour gas **0.20**; tail-gas recycle correction 95% |
| Asphalt blowing (uncontrolled) | **1,100 t CO₂ and 580 t CH₄ per MMbbl** |
| Delayed coking decoking CH₄ | Eqs. Y-18a–e. Drum coke mass from geometry with bulk density **0.0191 t/ft³** |
| Process vents | Eq. Y-19 |
| Storage tanks | **0.1 t CH₄/MMbbl** default (Eq. Y-22); unstabilized crude CH₄ mole fraction default 0.27 (Eq. Y-23) |

**[D] oracle O-27:** an FCC processing 10 MMbbl/yr with defaults gives Eq. Y-8 CO₂ = 10⁷ × 7.3 × 0.001 × 0.94 × 44/12 = **251,607 t/yr**.

H₂ plants report under subpart P, and combustion under subpart C.

### 10.3 Flaring, fenceline and wastewater

- **Flares (Refinery Sector Rule, 40 CFR 63 subpart CC, §63.670)** [R]: combustion-zone net heating value NHV_cz ≥ 270 Btu/scf (15-min average), dilution parameter NHV_dil ≥ 22 Btu/ft² where applicable, tip velocity limits, no visible emissions, and pilot monitoring. Flare minimization plans and NSPS Ja root-cause analysis are triggered at 500 lb SO₂/24 h.
- **Benzene fenceline (§63.658)** [R]: two-week passive samplers (Methods 325A/B) around the perimeter. The annual rolling average Δc (max − min) must stay below the **9 µg/m³ action level**, or a root-cause and corrective action is triggered.
- **Wastewater:**
  - Benzene NESHAP (40 CFR 61 subpart FF, "BWON") requires controls if total annual benzene is ≥ 10 Mg/yr.
  - Emissions are modelled with EPA WATER9.
  - Effluent guidelines (40 CFR 419) give production-based limits (lb per 1,000 bbl feed) for BOD₅, TSS, COD, oil and grease, phenols, ammonia, sulfide and chromium by subcategory (topping, cracking, petrochemical, lube, integrated) [R].
- **Gym:** a seeded dispersion-free fenceline proxy, for example benzene Δc as a function of tank and wastewater emissions and wind sectors, gives the HSE role a measurable target.

### 10.4 CO₂ intensity and complexity-weighted benchmarks

- Typical refinery intensity is roughly 20–60 kg CO₂e per bbl of crude, depending strongly on complexity and H₂ production [R].
- Absolute intensity per barrel penalizes complex refineries, so regulators use **complexity-weighted** denominators:
  - **Solomon CWB** (Complexity Weighted Barrel), used in California cap-and-trade, with unit factors that are not fully public [V CARB report];
  - **CWT** (CO₂-Weighted Tonne, originally "Complexity Weighted Tonne"), developed by Solomon with CONCAWE for the EU ETS, whose factors are **public** via Commission Decision 2011/278/EU [V].

**CWT formula** [V CARB/Ecofys report, Appendix A]:

$$CWT=1.0183\sum_i TP_i\cdot CWTF_i+298+0.315\,TP_{AD}\quad(\text{kt/yr})$$

TP_AD is atmospheric crude distillation fresh feed. Selected factors [V]:

| Unit (basis) | Factor | Unit (basis) | Factor |
|---|---|---|---|
| Atmospheric crude distillation (F) | 1.00 | Residual hydrotreating (F) | 1.55 |
| Vacuum distillation (F) | 0.85 | VGO hydrotreating (F) | 0.90 |
| Solvent deasphalting (F) | 2.45 | Hydrogen production (P) | 300.00 |
| Visbreaking (F) | 1.40 | Catalytic reforming (F) | 4.95 |
| Thermal cracking (F) | 2.70 | Alkylation (P) | 7.25 |
| Delayed coking (F) | 2.20 | C4 isomerization (R) | 3.25 |
| Fluid coking (F) | 7.60 | C5/C6 isomerization (R) | 2.85 |
| Flexicoking (F) | 16.60 | Oxygenate production (P) | 5.60 |
| Coke calcining (P) | 12.75 | Propylene production (F) | 3.45 |
| Fluid catalytic cracking (F) | 5.50 | Asphalt manufacture (P) | 2.10 |
| Other catalytic cracking (F) | 4.10 | Polymer-modified asphalt blending (P) | 0.55 |
| Distillate/gasoil hydrocracking (F) | 2.85 | Sulphur recovery (P) | 18.60 |
| Residual hydrocracking (F) | 3.75 | Aromatic solvent extraction (F) | 5.25 |
| Naphtha/gasoline hydrotreating (F) | 1.10 | Lube solvent extraction (F) | 2.10 |
| Kerosene/diesel hydrotreating (F) | 0.90 | Lube solvent dewaxing (F) | 4.55 |
| Catalytic wax isomerisation (F) | 1.60 | Lube hydrocracking (F) | 2.50 |
| POX for H₂/methanol (SG) | 44.00 | Air separation (P, kNm³ O₂) | 8.80 |

Bases: F is net fresh feed, R is reactor feed including recycle, P is product, and SG is syngas.

**EU benchmark values:**

- 2013–2020: 0.0295 t CO₂ per CWT [R].
- 2021–2025: 0.0228 [R; consistent with Argus' statement that the 2026–30 preliminary value of 0.0232 is +1.75%].
- 2026–2030: set by Commission Implementing Regulation (EU) 2026/1412 of 26 June 2026 [V regulation; refinery value to verify in Annex I].

**Recommendation:** use CWT as the gym's open, reproducible **"EII/CEI-like" index**. Compute expected emissions = benchmark × CWT, and score emissions efficiency as actual/expected.

### 10.5 Life-cycle carbon intensity

- **PRELIM** (Petroleum Refinery Life-cycle Inventory Model, University of Calgary, Bergerson group). Latest public version **v1.5.1, December 2021**, an Excel/XLSM model with PDF documentation, with use permitted under terms set by Dr. Bergerson [V].
  - It maps crude assay → refinery configuration (several archetypes) → unit energy and H₂ use → product-specific GHG intensities, with allocation options.
  - It is the best open source of **per-unit energy-use correlations as a function of crude quality**. Its documented equations can be re-implemented, citing them, rather than ported.
- **GREET** (Argonne): the petroleum refining module allocates by LP-based process-unit energy (Elgowainy et al., *ES&T* 48:7612, 2014) [R]. CA-GREET is used for LCFS.
- **OPGEE** (Stanford): open-source upstream oil-production GHG model, giving crude-specific upstream CI for well-to-refinery-gate [R].
- **Gym:** product CI = upstream (OPGEE-like lookup per crude) + refinery allocation (PRELIM-like) + transport. This feeds LCFS and CBAM-type carbon costs.

---

## 11. Benchmarking indices

**Nelson Complexity Index** (W. L. Nelson, OGJ, 1960s; factors per OGJ reports) [V Wikipedia table]: $NCI=\sum_iF_i\,C_i/C_{CDU}$.

| Unit | Factor (1998 OGJ) | Unit | Factor |
|---|---|---|---|
| Crude distillation | 1.0 | Catalytic cracking | 6.0 |
| Vacuum distillation | 2.0 | Catalytic hydrocracking | 6.0 |
| Thermal processes (coking, visbreaking) | 2.75 (older reports 5.0) | Alkylation/polymerization | 10.0 |
| Catalytic hydrorefining | 3.0 | Oxygenates | 10.0 |
| Catalytic hydrotreating | 2.0 [R, OGJ] | Aromatics/isomerization | 15.0 |
| Catalytic reforming | 5.0 | Lubricants | 60.0 (older reports 10.0) |
| Asphalt | 1.5 | Hydrogen (per MMcfd) / sulfur (per t/d) | ~1 / ~240 [R, OGJ conventions] |

**[V] oracle O-29:** with CDU 100, VDU 60 and reformer 30, NCI = 1.0 + 1.2 + 1.5 = **3.7**.

**Solomon indices** (public descriptions only):

- **EDC (Equivalent Distillation Capacity):** Σ unit capacity × EDC factor, with Nelson-like factors maintained by Solomon (not public).
- **EII (Energy Intensity Index):** 100 × actual energy / "standard energy". Standard energy = Σ (unit throughput × standard unit energy factor), plus offsites and sensible-heat allowances.
- **Maintenance indices:** maintenance cost per EDC, mechanical availability, and turnaround index (annualized turnaround cost per EDC).
- **Personnel index:** work-hours per EDC.
- **CEI (Carbon Emissions Index).**
- **CWB:** see §10.4.

**Recommendation:** the gym implements **open analogues** with public factors and names them accordingly, for example "F-EII", "F-EDC" (Nelson-factor-based) and "CWT intensity", to avoid implying Solomon methodology.

---

## 12. Open-source prior art (learn from, do not depend on)

| Project | Language and licence | What to learn | Maturity |
|---|---|---|---|
| **DWSIM** | VB.NET/C#, **GPL-3.0** (some LGPL components) [V] | Petroleum characterization (assay → hypos), inside-out columns, flash framework. GPL means learn only, do not copy code | Mature, widely used |
| **COCO/ChemSep** | Freeware (CAPE-OPEN), not open source; ChemSep-LITE free [R] | Column models (ChemSep: equilibrium and rate-based), CAPE-OPEN interfaces | Mature |
| **neqsim** (Equinor) | Java, Apache-2.0 [R] | Oil and gas EOS (SRK, PR, CPA), process equipment, and an Ebert–Panchal-type `FoulingModel` class [V class exists] | Active |
| **Cantera** | C++/Python, BSD-3 [R] | NASA polynomials, Gibbs equilibrium (VCS), kinetics. Good **oracle** for Claus and SMR equilibrium | Mature |
| **CoolProp** | C++, MIT [R]; Rust wrappers `rfluids`/`coolprop-sys` (MIT, FFI, not pure Rust) [V] | Reference Helmholtz EOS for H₂O (IAPWS-95), H₂, CH₄, CO₂ and others, for validating cubic EOS | Mature |
| **Caleb Bell's `thermo`, `chemicals`, `fluids`, `ht`** | Python, MIT [R] | Equation-level reference implementations with literature citations, such as `chemicals.rachford_rice` [V]. Excellent **differential-testing oracles** offline | Mature |
| **OpenModelica / Modelica Standard Library** (Modelica.Media incl. IF97 [V]), ThermoSysPro, ExternalMedia | Modelica, BSD-3 / OSMC-PL [R] | Dynamic DAE formulation patterns, media interfaces, IF97 implementation notes | Mature |
| **IDAES-PSE** | Python/Pyomo, BSD-style [R] | Equation-oriented flowsheets, smooth cubic-EOS phase-equilibrium formulations (complementarity), initialization strategies | Active |
| **Pyomo** + **MO-book** | Python, BSD-3 [R] | Refinery LP with duals (oracle O-14) [V] | Mature |
| **GAMS Model Library / MINLPLib / QPLIB** | Instance libraries [V] | haverly and other pooling instances, refinery planning models | Stable |
| **PRELIM** | Excel, owner's terms [V] | Crude-quality-dependent unit energy and LCA | Stable (v1.5.1) |
| **GREET / OPGEE** | Excel/.NET, Python [R] | LCA allocation; upstream CI | Active |
| **EIA NEMS (LFMM)** | Fortran/GAMS (needs Xpress), public domain [V] | Regional refinery LP structure and data | Annual |
| **PC-Gym, OR-Gym, BOPTEST, pyTEP** | Python [V] | Gym API, KPI and oracle design | Active |

### 12.1 Rust ecosystem: thermodynamics and numerics

| Crate | Licence | Pure Rust? | Notes |
|---|---|---|---|
| `feos` / `feos-core` | MIT/Apache-2.0 (feos-pcsaft listed dual) [V partial] | Yes | PC-SAFT, gc-PC-SAFT, PeTS and others; Python bindings; `feos-core` includes a reference Peng–Robinson [V]. Rehner, Bauer & Gross, *IECR* 2023. Uses `num-dual` (hyper-dual autodiff), which is valuable for exact Jacobians |
| `num-dual` | MIT/Apache [R] | Yes | Forward-mode and hyper-dual AD; use for EOS derivatives and Newton Jacobians |
| `vle-thermo` | pre-1.0 [V] | Yes | 22+ cubic EOS and flash types; immature |
| `seuif97`, `if97`, `rust-steam`, `xsteamrs` | various [V] | Yes | IF97. seuif97 is the most complete; others are partial |
| `nalgebra`, `faer` | Apache/MIT [R] | Yes | Dense and sparse linear algebra. faer has a sparse LU and Cholesky, needed for simplex and IPM |
| `argmin` | MIT/Apache [R] | Yes | General nonlinear optimization (BFGS, trust region, Nelder–Mead) for parameter fitting |

### 12.2 Pure-Rust LP/MILP/QP solver availability (critical)

| Solver | Problem classes | Pure Rust | Licence | Duals/basis | Maturity and limits |
|---|---|---|---|---|---|
| **Clarabel** (Oxford Control Group) [V] | LP, QP, SOCP, exponential, power, SDP (interior point, HSDE) | **Yes** | **Apache-2.0** | Duals yes; **no basis**, no warm start | Production-grade (also used by CVXPY); v0.11.x. Best pure-Rust continuous solver |
| **microlp** (fork of archived `minilp`) [V] | LP (simplex) + **MILP by branch-and-bound**; v0.6: time limits, MIP gap, node limits, resume | **Yes**, WASM-capable | MIT/Apache (per crate) [R] | Basis-based | The authors warn it "may still cycle or lose precision on some hard problems"; slow in debug builds |
| **ripsolve** v0.4.0 (Oct 2026) [V] | MILP branch-and-cut with simplex nodes, presolve and cuts; LP/MPS readers | **Yes** | MIT | — | Targets models up to about 1,000 rows; very new |
| otspot, tpt-opt-milp, numra-optim [V names] | MILP/MIQP B&B | Yes | various | — | Experimental |
| `good_lp` [V] | Modelling layer; backends coin_cbc, highs, lpsolve, **microlp**, scip, **clarabel**, cplex, lp-solvers | Layer only | MIT | via backend | Mature modelling API |
| `highs` / `highs-sys` [V] | LP/MILP/QP (HiGHS) | **No** (builds C++ HiGHS statically) | MIT | Full basis, duals, ranging | Excellent; use as an **offline oracle** or opt-in feature |
| `russcip` (SCIP 10 bundled) [V] | MILP/MINLP global | **No** (C) | Apache-2.0 (SCIP) | — | Use as an offline oracle for pooling and scheduling |

**Recommendation:**

1. **Continuous problems** (planning LP, blending QP, MPC QP, reconciliation, REM entropy via exponential cone): use **Clarabel**, single-threaded with a fixed iteration cap. Clarabel's analytic-center duals are a *feature* for degenerate refinery LPs because they are unique, but document that they differ from simplex vertex duals.
2. **Warm-started recursion/SLP and sensitivity ranging:** write an **in-house bounded dual simplex** (sparse LU via `faer`, Forrest–Tomlin or Markowitz updates, Harris ratio test, deterministic pricing). This is about 4–8k lines and is the single most valuable numerical component to own. microlp is a starting reference.
3. **MILP** (crude scheduling, turnaround and cleaning scheduling): an in-house deterministic branch-and-bound over (2), using best-bound-then-depth node selection with stable tie-breaking. Use **microlp/ripsolve** as cross-checks for small instances, and HiGHS/SCIP as offline oracles behind a non-default Cargo feature.
4. **NLP** (FI CDU, RT-70 blending, kinetic parameter fitting): SQP using Clarabel QP subproblems, or `argmin` trust-region methods for fitting.

**Determinism rules:** no multithreaded reductions in scored paths; stable ordering everywhere (BTreeMap or IndexMap, never HashMap iteration); fixed tolerances and iteration caps; and explicit FMA policy. Compare oracles with tolerance bands rather than bit-equality across platforms, but keep bit-reproducibility within one platform and toolchain for replay.

---

## 13. Synthesis

### 13a. Recommended fidelity ladder per unit: what the gym runs and why

"Default loop" is what runs inside scored operations episodes. "Planner model" is what the agent's LP or SLP tools expose. "Plant truth" is the hidden model the world actually evolves with. "Oracle/calibrator" is used offline.

| Area / unit | Planner model | Default loop (plant truth) | Engineer mode | Oracle / calibrator | Why |
|---|---|---|---|---|---|
| Crude characterization | L0 cut tables | L1 fine-TBP basis + RD87/Kesler–Lee | L2 MTHS (naphtha) + Wiehe OCM | L3 REM/stochastic reconstruction | A fine basis makes blending exact and every unit crude-agnostic |
| Product blending | L0 linear/BON + RVP^1.25 | L1 RT-70, Refutas, PPI, D4737 | L2 pairwise-interaction octane | — | Giveaway between planner (L0) and truth (L1/L2) is a core skill signal |
| Thermo | — | L1 ideal K + Lee–Kesler H | L2 Grayson–Streed | L3 PR78/PPR78 + Michelsen | L3 is too slow in the loop; used to fit L1 K-tables |
| Steam/utilities | L0 header enthalpies | L1–L2 IF97 | IF97 | IF97 verification tables | IF97 is cheap enough to always run |
| CDU/VDU | L0 cut yields / L1 swing cuts | **L2 FI model** + pumparound heat balance + preheat-train fouling | Inside-out (L3-lite) | L3 inside-out with PR | FI captures overlaps and tails at µs cost |
| Gas plant / amine / SWS | L0 splits | L1 FUG / loading balance | L2 Kent–Eisenberg, SWEQ | L3 e-NRTL | Mostly constraint-relevant (H₂S slip, LPG specs) |
| FCC | L0 delta-base (multi-base) | **L1 4-lump yield surrogate + algebraic heat/coke balance + activity balance + FOPDT dynamics** | L2 5-lump riser PFR + regen | L3 10-lump + Kunii–Levenspiel; Model IV dynamics | The heat balance must close at every level; dynamics needed for upset tasks |
| Hydrocracker | L0 delta-base at conversion | L1 conversion-indexed yields + H atom balance + WABT deactivation | L2 Stangeland discrete lumps | L3 Laxminarasimhan | H₂ balance and catalyst life matter more than detailed yields |
| Hydrotreaters | L0 vectors | **L1 nth-order HDS + WABT/EOR deactivation** | L2 two-lump LH + H₂S inhibition | L3 Korsten–Hoffmann | The catalyst-life ↔ severity ↔ turnaround coupling is the key decision |
| Reformer | L0 vectors at RON | L1 severity-indexed yields/H₂/coke | L2 Smith 4-reaction PFR train | L3 C6–C11 PNA kinetics | The H₂ source of the refinery; octane-barrel trade |
| Isom | L0 | L1 approach to equilibrium | L2 Gibbs | — | Small, equilibrium-dominated |
| Alkylation | L0 per-olefin vectors | L1 octane + acid-consumption correlations | L2 lumped kinetics | — | Rare-event (HF) and acid cost are what matter |
| Delayed coker | L0 G&H CCR correlation | **L1 Volk-type yields + drum-cycle discrete-event model** | — | — | Discrete drum events drive scheduling realism |
| Visbreaker / SDA | L0 | L1 severity/lift + stability constraint | — | — | Stability-limited |
| SMR + PSA | L0 H₂/fuel vector | L1 equilibrium with approach ΔT + PSA recovery | L2 Xu–Froment PFR with η | L3 2-D tube + furnace | H₂ balance and CO₂ |
| Claus/TGTU | L0 recovery | L1 stage conversion curves | L2 Gibbs with S_x | Cantera-checked Gibbs | SO₂ permit compliance |
| Lubes / asphalt | L0 | L1 yield–VI / blowing-time curves | — | D2270 examples | Niche, keep simple |
| Tanks / logistics | L0 inventories | L1 mixing tanks + batch pipelines + vessels | Stratified tanks | — | Inventory and quality transitions are central for schedulers |
| Control | — | L1 FOPDT/SOPDT MIMO + DMC/QP | L2 nonlinear reduced dynamics | PC-Gym-style NMPC oracle | Most agents act on setpoints, not valves |
| Reliability | — | L1 Weibull/NHPP failures + Ebert–Panchal fouling + corrosion-rate tables | L2 distributed exchanger model | API 581 calculations | Rare events and degradation drive TA/capital decisions |
| Accounting | — | L1 WLS reconciliation + gross-error tests on mass | Bilinear S/H₂ balances | Closed-form and textbook examples | Scoring must use reconciled numbers |
| Markets | — | Schwartz–Smith crude + cointegrated VECM/OU cracks + jumps/regimes | — | Closed-form OU moments | Realistic, bounded cracks |
| Emissions | — | Subpart C/Y calculations + CWT intensity | AP-42 detail | eCFR defaults | Regulatory-grade arithmetic is cheap and exact |

### 13b. Pinned known-answer oracles

Each oracle should be a test fixture with source, inputs, expected outputs, tolerance and tag. "[D]" values were computed in this session from verified equations, and the fixture must also record the formula version.

| ID | Oracle | Expected | Tolerance | Source |
|---|---|---|---|---|
| O-01 | IF97 Region 1, T = 300 K, p = 3 MPa | v = 0.100215168e−2 m³/kg; h = 115.331273; s = 0.392294792; c_p = 4.17301218; w = 1507.73921 | 1e−9 rel | IAPWS IF97-Rev Table 5 [V] |
| O-02 | IF97 Region 2, (300 K, 0.0035 MPa), (700 K, 0.0035 MPa), (700 K, 30 MPa) | v = 39.4913866 / 92.3015898 / 0.542946619e−2; h = 2549.91145 / 3335.68375 / 2631.49474 | 1e−9 | Table 15 [V] |
| O-03 | IF97 Region 3, T = 650 K, ρ = 500 | p = 25.5837018 MPa; h = 1863.43019 | 1e−9 | Table 33 [V] |
| O-04 | IF97 saturation at 300 / 500 / 600 K | 0.00353658941 / 2.63889776 / 12.3443146 MPa | 1e−9 | Table 35 [V] |
| O-05 | D86 → TBP (API 1994) | D86 {91, 128, 174, 218, 267, 330, 415} °F gives TBP {14.3, 79.5, 155.6, 218.4, 279.9, 349.3, 538.0} °F | ±0.1 °F | Jechura CBEN409 [V, D reproduced] |
| O-06 | Maxwell–Bonnell | 437 °F at 40 mmHg, K_W = 12, gives T_b = 1094.98 °R (635 °F) | ±0.1 °R | Jechura [V, D] |
| O-07 | API MPMS 12.3 shrinkage | 5,000 bbl 86.5 °API into 95,000 bbl 30.7 °API gives S = 0.0972 vol%, V = 99,903 bbl, API_mix = 32.6 | ±0.0005% | Jechura [V, D] |
| O-08 | 3-stock gasoline blend, (R+M)/2 = 87, linear octane, RVP^1.25 | RVP 9: v(nC₄, LSR, reformate) = (0.0560, 0.2329, 0.7111). RVP 15: (0.1596, 0.2274, 0.6130) | 1e−4 | Data: Jechura/G&H Table 12.1 [V]; solution [D] |
| O-09 | D4737 Procedure A reference point | D = 0.85, T10/50/90 = 215/260/310 °C gives CCI = 45.200; D = 0.84, T = 220/270/330 gives CCI = 51.727 | 1e−3 | [D from R equation; verify against the ASTM text] |
| O-10 | Delta-base correction | C5–180 base 8.1, Δ(K_W) 1.0, Δ(API) 3.6, activities (1, 1, 0.5) give 10.9 | exact | Jechura [V] |
| O-11 | Property correlations vs. NIST n-alkanes | RD87: n-C₈ M = 114.9, T_c = 571.6 K, P_c = 24.33 bar; n-C₁₆ M = 232.9, T_c = 724.3 K, P_c = 13.26 bar. Kesler–Lee n-C₈ T_c = 568.3 K | regression 1e−3 | [D] (true: 114.23 / 568.7 / 24.9; 226.45 / 723.0 / 14.0) |
| O-12 | Penetration index | pen₂₅ = 100, R&B = 45 °C gives PI = −0.791 | 1e−3 | [D] |
| O-13 | Haverly pooling 1/2/3 | Global profit 400 / 600 / 750; recursion from bad starts must be able to stall at a local point | exact | MINLPLib haverly [V] (H1); H2/H3 [R] |
| O-14 | MO-book refinery LP | Profit 860,275.86; crude1 = 26,206.9; crude2 = 6,896.6; capacity duals gasoline 14.0, kerosine 262.6, fuel oil 0, residual 0 | 1e−6 rel | MO-book (Postek et al. 2025) [V] |
| O-15 | Lee et al. 1996 crude scheduling, Examples 1–4 | Reproduce reported optimal costs; Li–Misener–Floudas 2012 continuous-time values ≤ discrete-time | as reported | *IECR* 35:1630 [V]; *AIChE J.* 58:205 [V] |
| O-16 | Rachford–Rice | z = (0.5, 0.5), K = (2, 0.5) gives β = 0.5, x = (1/3, 2/3), y = (2/3, 1/3). z = (0.2, 0.3, 0.5), K = (3, 1.2, 0.4) gives β = 0.2038419, x = (0.142077, 0.288249, 0.569674) | 1e−9 | [D] |
| O-17 | Fenske–Underwood–Gilliland, binary | α = 2.5, x_D = 0.95, x_B = 0.05, z = 0.5 saturated liquid gives N_min = 6.42687, R_min = 1.1. At R = 1.65 (Molokanov): Y = 0.45404, N = 12.603 | 1e−5 | [D] |
| O-18 | PR78 pure-component vapor pressure | n-C₃ to n-C₁₀ P^sat at T_r = 0.7 matches NIST within ±2% (ω definition); propane–n-butane bubble pressure matches NIST/literature within ±3% | band | NIST WebBook [R] |
| O-19 | Michelsen stability | Known unstable/stable feeds (for example methane–n-decane, Michelsen 1982 examples) give the correct sign of tm; differential test vs. Caleb Bell `thermo` | sign + 1e−6 | Michelsen 1982 [R]; `thermo` [R] |
| O-20 | SMR equilibrium | CH₄/H₂O at S/C = 3, 25 bar, 1123 K: equilibrium composition from own Gibbs solver equals Cantera (GRI or NASA thermo) | 1e−4 mol frac | Cantera [R] |
| O-21 | Xu–Froment intrinsic kinetics | Reproduce Xu & Froment (1989) Part I integral-reactor data within the paper's fit quality; zero rate at equilibrium | per paper | *AIChE J.* 35:88 [R] |
| O-22 | Claus equilibrium curve | Conversion vs. T has its minimum in the ~500–700 °C band and rises at both ends (S₂/S₆/S₈ speciation); matches Cantera Gibbs | shape + 1e−3 | GPSA Sec. 22 [R] |
| O-23 | Smith reformer | K_p1(900 °F) = exp(46.15 − 46045/1359.67) = 2.1646e5 atm³; k_f1 = 0.095591. Reproduce Rase case study 108 profile | 1e−4 rel | Smith 1959 [V constants]; Rase [R] |
| O-24 | Linear reconciliation, single splitter | y = (100, 60, 35), σ = (2, 1, 1) gives x̂ = (96.667, 60.833, 35.833); γ = 4.167 > 3.84 (flag); all z = 2.041 | 1e−3 | [D] |
| O-25 | Reconciliation textbook cases | Narasimhan & Jordache (2000) worked examples (flow networks with gross errors) | per text | [R] |
| O-26 | VCF (MPMS 11.1-2004) | C_TL(60 °F) = 1 for all groups; K₀/K₁/K₂ table as §8.4; monotonic in T; licensed table spot checks | exact / 1e−5 | [V constants] |
| O-27 | GHGRP Eq. Y-8 | 10 MMbbl/yr FCC, CBF 7.3, CC 0.94 gives 251,607 t CO₂/yr | 1 t | 40 CFR 98.253 [V, D] |
| O-28 | CWT computation | Throughputs (kt): CDU 10,000; VDU 4,000; FCC 3,000; reformer 1,500; NHT 2,000; DHT 3,000; H₂ 50; alky 400; SRU 100. Σ = 61,985; CWT = 1.0183·Σ + 298 + 0.315·10,000 = **66,567.3 kt** | 0.1 | CARB/Ecofys report, EU Decision 2011/278 [V, D] |
| O-29 | Nelson Complexity Index | CDU 100, VDU 60, reformer 30 gives NCI 3.7 | exact | [V] |
| O-30 | FCC Model IV | Steady state and open-loop step responses of McFarlane et al. (1993) | per paper | *Comput. Chem. Eng.* 17:275 [R] |
| O-31 | Tennessee Eastman base case | Downs–Vogel base-case steady state (for example reactor pressure ≈ 2705 kPa, reactor T ≈ 120.4 °C) and IDV responses, using the revised Bathelt–Ricker–Jelali code | per model | [R] / [V reference] |
| O-32 | PC-Gym CSTR | Reproduce the NMPC-oracle-relative scores for one environment to validate the gym's scoring harness | per paper | arXiv 2410.22093 [V] |
| O-33 | OU exact discretization | κ = 2, θ = 10, σ = 3, X₀ = 4, t = 0.5 gives E = 7.79272, Var = 1.94550; Monte Carlo with 10⁶ seeded paths within 3σ_MC | 1e−5 (analytic) | [D] |
| O-34 | Weibull | η = 1000 h, β = 2 gives MTTF = 886.227 h; NHPP E[N(t)] = λt^β | 1e−6 | [D] |
| O-35 | Kunii–Levenspiel bubbling bed | Levenspiel *Chemical Reaction Engineering* 3rd ed., Ch. 20 worked example (first-order conversion in a bubbling bed) | per text | [R] |
| O-36 | ASTM D2270 VI | Worked examples in the standard (VI ≤ 100 and > 100 branches) | 0.5 VI | [R, licensed] |
| O-37 | RT-70 and blending invariants | Single-component blend returns component RON/MON; zero spread in O and A removes the interaction terms; Refutas round-trip VBN⁻¹(VBN(ν)) = ν; 50/50 wt of 10 and 380 cSt gives 42.16 cSt | 1e−9 / 1e−2 | [D] |
| O-38 | Ebert–Panchal threshold | For given (α, E, γ), the analytic threshold wall temperature at velocity u solves α Re^β e^{−E/RT} = γ τ_w; check the root and the sign of dR_f/dt on either side. Reproduce the Polley 2002 threshold curves | 1e−6 | [D]; Wilson et al. 2017 [V] |
| O-39 | Volume-vs-mass closure invariant | Any refinery run: Σ mass in = Σ mass out + reconciled losses (to 1e−9); volume gain = f(density) consistent | 1e−9 | Property test |

### 13c. Top 10 modelling risks

1. **Heavy-end characterization error propagates everywhere.** Extrapolated T_b > 850 K properties (M, SG, CCR, metals, asphaltenes) drive VDU, coker, FCC and HDS behavior, and the correlations are least accurate there. *Mitigation:* REM or stochastic reconstruction anchored to resid analytics, uncertainty-carrying properties, and sensitivity tests.
2. **Heat-balance and reference-state inconsistency.** Reactor heat balances (FCC coke, hydroprocessing exotherm, reformer endotherm) computed from enthalpy differences with inconsistent references create energy and money from nothing. *Mitigation:* a single ideal-gas-formation reference across all units, with atom and enthalpy closure checks on every step.
3. **Planner/plant mismatch that is either zero or unrealistic.** If the planner LP equals plant truth, agents learn nothing about giveaway or model risk. If the mismatch is random noise, there is no learnable structure. *Mitigation:* plant truth is L1/L2 with seeded, physically structured parameter perturbations, and planner vectors are fitted from plant-truth DOE (the industry workflow).
4. **Unit-system bugs in correlations** (°R vs. K, psia vs. bar, vol vs. wt vs. mol). This session found one in Maxwell–Bonnell. *Mitigation:* unit-typed APIs and a pinned oracle per correlation.
5. **Non-determinism in numerics:** iterative solvers (flash, columns, LP, B&B) whose iteration paths depend on float summation order, threads or hash ordering. *Mitigation:* deterministic algorithms, stable ordering, fixed caps, per-platform golden files, and tolerance-band oracles.
6. **LP degeneracy and dual non-uniqueness** make "marginal value" signals, crude valuation and scoring unstable. *Mitigation:* score on primal outcomes; compute crude values by incremental runs; use interior-point analytic-center duals or report ranges.
7. **Recursion/SLP non-convergence or local optima** in pooling and delta-base structures, with silent wrong plans. *Mitigation:* convergence diagnostics, multistart, and small-instance global oracles (spatial B&B on McCormick).
8. **Unrealistic price dynamics:** independent GBM products cause unbounded cracks, missing seasonality, and regime and jump effects. *Mitigation:* cointegrated VECM/OU cracks with seasonal means and regime switching, calibrated to public EIA/CME history, with closed-form moment oracles.
9. **Rare-event miscalibration:** failure, fouling and corrosion rates either too rare to matter in evaluation or so frequent that they dominate. *Mitigation:* natural-frequency base rates from OREDA/CCPS-class data, separately seeded stress scenario sets with importance weights, and both scores reported.
10. **Regulatory and parameter drift and licensing.** RVOs, LCFS standards, EU benchmarks and API/ASTM editions change. Several key standards (MPMS 11.1, API 581, ASTM D2270/D4737) are licensed texts whose exact procedures (rounding, iteration) matter. *Mitigation:* versioned policy and parameter datasets with provenance, a "standard edition" field on every calculation, and avoiding redistribution of licensed tables (ship equations plus user-supplied tables).

---

## 14. References

Sources marked [V] were checked in this session. URLs are given where they were used.

**Characterization, blending, thermo**
- J. Jechura, CBEN409 lecture notes, Colorado School of Mines (updated 2019): *Feedstocks & Products* (D86/D2887/D1160↔TBP, Maxwell–Bonnell, MPMS 12.3 shrinkage, average boiling points, RVP index) [V]: https://people.mines.edu/jjechura/wp-content/uploads/sites/120/2019/02/CBEN409_02_Feedstocks_Products.pdf ; *Blending & Optimization* (Ethyl RT-70 coefficients from Maples 2000; G&H Table 12.1 blend stocks; delta-base example) [V]: https://people.mines.edu/jjechura/wp-content/uploads/sites/120/2019/02/CBEN409_11_Blending_Optimization-1.pdf ; *Coking* [V]: https://people.mines.edu/jjechura/wp-content/uploads/sites/120/2019/02/CBEN409_06_Coking.pdf
- API Technical Data Book—Petroleum Refining, 10th ed., Sept 2023 (API 2025 catalog) [V]: https://www.api.org/-/media/files/publications/2025-catalog/2025_pubs%20catalog.pdf
- M. R. Riazi, *Characterization and Properties of Petroleum Fractions*, ASTM MNL50 (2005) [V edition].
- Riazi & Daubert, *Hydrocarbon Processing* (1980); *IECR* 26:755 (1987). Kesler & Lee, *Hydrocarbon Processing* 55(3):153 (1976). Twu, *FPE* 16:137 (1984). Lee & Kesler, *AIChE J.* 21:510 (1975) [R]. M correlation form: Engineering ToolBox (Riazi–Daubert extended) [V].
- ASTM D7152 (viscosity of blends; ASTM and Wright methods) [V abstract]: https://store.astm.org/d7152-23.html ; ASTM D4737-21 (calculated cetane index) [V abstract]: https://store.astm.org/d4737-21.html
- Hu & Burns, *Hydrocarbon Processing*/OGJ (1970) pour, cloud and flash indices [V citation]; Penn State FSC 432 pour-point blending [V]: https://courses.ems.psu.edu/fsc432/node/740
- Wiehe & Kennedy, *Energy & Fuels* 14:56 (2000); Wiehe, *Energy & Fuels* 26:4004 (2012); US 5871634 and US 5997723 [V]: https://patents.google.com/patent/US5871634
- Quann & Jaffe, *IECR* 31:2483 (1992); Hudebine & Verstraete, *Chem. Eng. Sci.* 59:4755 (2004) [R].
- Peng & Robinson, *IECFund.* 15:59 (1976); Soave, *Chem. Eng. Sci.* 27:1197 (1972); Jaubert & Mutelet, *FPE* 224:285 (2004); Michelsen, *FPE* 9:1 and 9:21 (1982); Michelsen & Mollerup (2007) [R].
- IAPWS, Revised Release on IAPWS-IF97 (verification tables) [V]: https://iapws.org/documents/release/IF97-Rev.download
- Li, Johns & Ahmadi, *FPE* 316:85 (2012); `chemicals.rachford_rice` docs [V]: https://chemicals.readthedocs.io/chemicals.rachford_rice.html

**Separation & conversion**
- Boston & Sullivan, *Can. J. Chem. Eng.* 52:52 (1974); Russell, *Chem. Eng.* 90(21) (1983); Naphtali & Sandholm, *AIChE J.* 17:148 (1971) [R]. Menezes, Kelly & Grossmann, *IECR* 52:18324 (2013); Alattas, Grossmann & Palou-Rivera, *IECR* 50:6860 (2011) [R].
- Weekman & Nace, *AIChE J.* 16:397 (1970) [V citation]; Jacob et al., *AIChE J.* 22:701 (1976); McFarlane et al., *Comput. Chem. Eng.* 17:275 (1993) [V record]; Arbel et al., *IECR* 34:1228 (1995) [R].
- Laxminarasimhan, Verma & Ramachandran, *AIChE J.* 42:2645 (1996) [V]; Elizalde & Ancheyta, *Fuel* 90:3542 (2011) [V]; Stangeland, *IECPDD* 13:71 (1974); Canan & Arkun, WCECS 2012 [V]: https://www.iaeng.org/publication/WCECS2012/WCECS2012_pp1154-1158.pdf
- Korsten & Hoffmann, *AIChE J.* 42:1350 (1996) [V citation].
- Smith, *Chem. Eng. Prog.* 55(6):76 (1959) [V constants via secondary sources]; Ancheyta-Juárez & Villafuerte-Macías, *Energy & Fuels* 14:1032 (2000) [R].
- Xu & Froment, *AIChE J.* 35:88 and 35:97 (1989) [V citation].
- Gary, Handwerk & Kaiser, *Petroleum Refining: Technology and Economics*, 5th ed. (CRC 2007) [V cited]; Kaiser, de Klerk, Gary & Handwerk, 6th ed. (2020) [R]; Maples, *Petroleum Refinery Process Economics*, 2nd ed. (2000) [V cited].

**Optimization & scheduling**
- Haverly, *SIGMAP Bull.* 25:19 (1978); MINLPLib haverly [V]: https://www.minlplib.org/haverly.html
- Lee, Pinto, Grossmann & Park, *IECR* 35:1630 (1996) [V]; Li, Misener & Floudas, *AIChE J.* 58:205 (2012) [V]; Castro & Grossmann, *IECR* 53:15127 (2014) [V].
- MO-book refinery production and shadow pricing [V]: https://ampl.com/mo-book/notebooks/05/refinery-production.html

**Control, gyms & agent benchmarks**
- PC-Gym, arXiv 2410.22093 [V]: https://arxiv.org/abs/2410.22093v1 ; OR-Gym, arXiv 2008.06319 [V]: https://arxiv.org/abs/2008.06319v1
- Bathelt, Ricker & Jelali, IFAC-PapersOnLine 48(8):309 (2015) [V citation]; AIRI iprl_benchmark [V]: https://github.com/AIRI-Institute/iprl_benchmark
- BOPTEST, *J. Building Perf. Sim.* 14(5):586 (2021) [V]: https://github.com/ibpsa/project1-boptest/blob/master/README.md
- Vending-Bench, arXiv 2502.15840 [V]: https://arxiv.org/abs/2502.15840 ; SupChain-Bench, arXiv 2602.07342 [V]: https://arxiv.org/abs/2602.07342
- Distillation Gym (Midgley 2020) [V]: https://github.com/lollcat/DistillationTrain-Gym
- Qin & Badgwell, *Control Eng. Practice* 11:733 (2003); Darby et al., *J. Process Control* 21:874 (2011) [R].

**Reliability**
- Wilson, Ishiyama & Polley, "Twenty Years of Ebert and Panchal—What Next?", *Heat Transfer Eng.* (2017) [V]: https://www.repository.cam.ac.uk/handle/1810/267015
- API RP 581, 4th ed. (Jan 2025) [V]: https://inspectioneering.com/journal/2025-08-28/11677/sunsetting-api-rp-581-risk-based-inspection-semi-quantitative-methodology ; API RP 941 8th ed. (2016) and time-dependent curves [V]: https://e2g.com/?p=33027 ; CSB HTHA safety alert [V]: https://www.csb.gov/assets/1/20/Safety_Alert_HTHA_Final.pdf
- OREDA Handbook 6th ed. (2015) and OREDA@cloud [V]: https://oreda.com/handbook

**Measurement & reconciliation**
- Volume correction factor (API MPMS 11.1-2004 constants) [V]: https://en.wikipedia.org/wiki/Volume_correction_factor
- Narasimhan & Jordache (2000); Crowe et al., *AIChE J.* 29:881 (1983) [R].

**Markets, regional models**
- EIA NEMS open source [V]: https://github.com/EIAgov/NEMS ; https://www.eia.gov/tools/open-source-code
- Schwartz, *J. Finance* 52:923 (1997); Schwartz & Smith, *Mgmt. Sci.* 46:893 (2000); Gibson & Schwartz, *J. Finance* 45:959 (1990) [R].

**Emissions & benchmarking**
- 40 CFR 98.253 (Subpart Y) [V]: https://www.ecfr.gov/current/title-40/chapter-I/subchapter-C/part-98/subpart-Y/section-98.253
- CARB/Ecofys, *Development of GHG efficiency benchmarks…* (2012), CWT factors (Appendix A) [V]: https://ww2.arb.ca.gov/sites/default/files/cap-and-trade/meetings/08282012/refinerydraft.pdf
- Commission Implementing Regulation (EU) 2026/1412 (benchmarks 2026–2030) [V]: https://eur-lex.europa.eu/eli/reg_impl/2026/1412/oj ; Argus on preliminary values [V]: https://www.argusmedia.com/en/news-and-insights/latest-market-news/2821293-eu-ets-benchmarks-largely-unchanged-in-latest-update
- Nelson complexity index [V]: https://en.wikipedia.org/wiki/Nelson_complexity_index
- PRELIM v1.5.1 [V]: https://www.ucalgary.ca/energy-technology-assessment/open-source-models/prelim

**Software**
- Clarabel (Apache-2.0) [V]: https://github.com/oxfordcontrol/Clarabel.rs ; good_lp backends [V]: https://github.com/rust-or/good_lp ; microlp [V]: https://docs.rs/crate/microlp/latest ; ripsolve 0.4.0 [V]: https://docs.rs/ripsolve/latest/ripsolve/ ; highs-sys (MIT) [V]: https://docs.rs/crate/highs-sys/latest ; russcip [V]: https://docs.rs/crate/russcip ; feos [V]: https://docs.rs/crate/feos/latest ; vle-thermo [V]: https://docs.rs/vle-thermo ; seuif97 [V]: https://zenodo.org/record/8246428 ; rfluids [V]: https://docs.rs/rfluids ; DWSIM (GPL-3.0) [V]: https://github.com/DanWBR/dwsim ; neqsim FoulingModel [V]: https://equinor.github.io/neqsimhome/javadoc/site/apidocs/neqsim/process/mechanicaldesign/heatexchanger/FoulingModel.html

## Corrections

Added 2026-12-22, when the unit models were compared with their publications (`docs/twin.md`). The text above is unchanged.

- §4.4, heats of reaction of the reformer: 71,000, −36,950 and −51,000 to −56,000 are joules per mole of hydrogen, not Btu per
  pound-mole. The slope of the K_p1 in the same table gives 213 kJ per mole of naphthene, or 71 per mole of hydrogen.
- §4.4, Krane et al. (1959): the network as printed in Processes 2019, 7, 192 has 50 steps with a rate above zero, between 20 lumps and hydrogen.
- §7.1, Panchal et al. (1999): the exponent of the Reynolds number is −0.66, not −0.8 (Chambon et al. 2015, p. 75; Wilson, Ishiyama
  and Polley 2017, Table A1).
- §7.1, Polley et al. (2002): three reviews print two different laws, and the paper could not be opened. Treat it as not confirmed.
- Coker decoking methane: the equations in force are Y-18a to Y-18f (81 FR 89261, 9 December 2016; Y-18b as amended in 89 FR 31930, 25 April
  2024). They count the steam made at depressurization and 7.9 kg of methane per tonne of it. The single Eq. Y-18 with a void fraction and a
  methane fraction ended with 2018.
