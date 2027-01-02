# PART IV — THE WORLD OUTSIDE THE FENCE

Part III builds the plant. Part IV builds what the plant answers to: prices (Contango, §28), contracts and carriers
(Netback, §29), rules (Gazette, §30), books and money (Treasury, §31), capital (Revamp, §32) and the company that
owns one or more sites (§33). The crates are R1's: `forl-market` and `forl-calib-market` (E), `forl-contract` (K),
`forl-rulebook` (K), `forl-ledger` (K), `forl-treasury` (E), `forl-capital` (E) and `forl-fa-bridge` (V); the world
composition is `forl-world` (E) with features `books` (M3), `multi-site` (W2, M5) and `regional-market` (W3, M5).

Four rules hold across the Part. They are what makes the outside world scoreable rather than decorative.

1. **Exogenous shocks are shared, endogenous prices are not.** Every branch of a paired season draws the same
   market, regulatory, counterparty, logistics and macro innovations from one `WorldIndex` (FE-05; DR-X6-6). Any
   price that the refinery's own action moves is recomputed per branch (DR-I-R5; INV-MKT-08 below).
2. **Requirements are never priced** (meta P-14). RFS hard limits, permit limits, position limits, covenants and
   liquidity floors are requirements with verdicts, not penalty terms an optimizer may trade (C097 VER; C075 PART).
3. **Score owner value; attribute exposure** (FE-34, amending meta P-22 and IW-06; EDR CD-04, GA-07). Every battery
   declares its primary utility. For company and capital tasks it is `OwnerValue` (home §37.8): expected discounted
   after-tax distributable cash to the parent under the declared `PositionMandate` and risk constraints. Exposure P&L
   (inventory price lag, RIN length), realized regime windfalls (SRE grants, RVO resets, the realized path after a
   capital decision), forecast, storage and timing, operations, financing and tax are attribution columns, never
   subtracted from the score; luck is controlled by CRN pairing and fresh confirmation. The old exposure-subtracted
   score survives only as the named secondary task `MarketNeutralSkill`. FOIL-7 is the information-free speculator:
   zero expected incremental `OwnerValue` against the matched uninformed benchmark, refused on any mandate breach
   (ADR-025; §36; C066 PART; R2-cod_1-01, R3-cc_C-03). Value reaches its actual beneficiary through the §31.12
   waterfall (minority interests, taxes, restricted cash, contractual restrictions).
4. **The outside world is cheap.** At MX0–MX2 it costs < 1% of the plant step (B6 §7.11 ⊞, **TARGET**).

**Part-level phase map** (gates, not months; ADR-018; meta §4 as amended by FE-10, FE-14, FE-26):

| Capability | WK0–M0 | M1 | M2 / M2′ | M3 | M4 | M5 |
|---|---|---|---|---|---|---|
| Contango (§28) | WK0 snapshot of spot archives (MX0, internal) | MX1 Brent-anchored kernel, monthly; IMP-1 on archetypes; G-MKT-01/02 | Day-clock fit after G-MKT-06 | MX3s scripted clearing; continuous MX2 slope from MX3s; G-MKT-04 | capital rung MX2/MX3s | MX3L behind KILL-GYM-W3; G-M5-MARKET |
| Netback (§29) | — | H-B6-D1 formula contracts, nominations, tariffs | credit, hedge, S&O **fixtures only**; G-CON-01 (scripted counterparties) | title points reconciled with books | — | company-level contracts across sites |
| Gazette (§30) | — | bitemporal `RuleEdition`; RFS/RVO arithmetic; CFR + CER apportionment (fixture-only at M1); LCFS/Cap-and-Invest if G-REG-03 requires it | provincial LCFS; LCFS-CA/Cap-and-Invest if not pulled to M1 by G-REG-03; BET-REG-01 | RIN lifecycle fields; Gazette texts via `forl-search-worker` | — | jurisdiction packs per site |
| Treasury (§31) | — | C0 `forl-ledger` (unscored), RVO lines; G-FA prequal (non-blocking) | exposure fixtures | `forl-treasury`: LIFO/LCM, RIN subledger, ASC 815, ABL, covenants, S&O; G-M3-FA; KILL-FA-01 | — | multi-entity books |
| Revamp (§32) | — | — | — | capital views (test slice, feature-gated) | `forl-capital`; CapitalAllocator seat scored on the dev lane only (`gate_eligible=false`, §32.1); G-M4-CAP; KILL-GYM-MARK | scored in batteries |
| Company (§33) | — | Controller seat on C0 ledger in Planning seasons | — | two-site W2 fixture (feature-gated) | — | W2 scored (KILL-GYM-SEAT, BET-20); W3 behind KILL-GYM-W3; KILL-M5-SCALE |

## 28. Contango: the market world MX0–MX3, factor kernel, IMP-1

### 28.1 Verdict

| Item | Verdict | Basis |
|---|---|---|
| HYP-B6-A (H-B6-A) replay of history | **internal only**; never on a leaderboard (`FORL-REF-802`, exit 7) | contamination, licence (DR-X6-5), one path |
| HYP-B6-B factor kernel | **core** of the market world | T1 cointegration; DR-X6-4 anchor probe; DR-X6-10 |
| Kernel anchor | **Brent** for coastal product ratios; WTI and inland grades as logistics spreads | DR-X6-4 (single-regime probe, not the M1 calibration; FE-10) |
| Regimes | 3 states per family, distillate-tight first; per-family coupling **provisional** | DR-X6-10; OPEN-MKT-02; FE-10 |
| HYP-B6-E rung choice | rung chosen per season by **IMP-1**; M1 batteries only on IMP-1-admitted archetypes | DR-03 OPEN; DR-I-R2 |
| MX2 band | **interior slope mandatory**, continuous, strictly monotone, sourced from MX3s | DR-X6-1, DR-X6-2 |
| HYP-B6-C clearing | **MX3s** (scripted) at M3; **MX3L** (learning) behind KILL-GYM-W3 at M5 | DR-X6-12; meta PQ-8 |
| B6 T2c ranking reversal | **TOY**, tie-break sensitive; −$38.20M/5 yr is the saved script's output | DR-X6-1; FE-10 |
| GB-B6-3 "parity-band cliff" | **KILLED** (values a dominated policy) | DR-X6-3 |
| Rights | EIA-derived factors **internal**; fitting any factor needs an affirmative `UseGrant` with the `Fit` action (§49.3; FE-37; EDR CD-03); public market promotion on Tier-A rights only (§49.3 rule 6; other public products follow rule 5, §8.3; R5-cc_J2-03) | FE-09; FE-23; FE-37; DR-08; OPEN-OWN-04 |
| Physical price law | predictable seasonality, convenience yield and declared risk premia are legitimate when calibration supports them; the world defects are executable arbitrage the world fails to price (INV-MKT-10) and leaked information | FE-34; EDR CD-04, CD-11 |

### 28.2 How a refiner recognises it

A planner prices the slate from benchmark cracks (the 3-2-1, regional Gulf Coast, Chicago, New York Harbor and Los
Angeles cracks), crude differentials to a marker, seasonal gasoline grades and freight. Contango emits the same
objects: daily index observations per hub and product, as an assessment service would publish them, plus crude
differentials and freight. It does not use licensed assessments (Argus, Platts: `SRC:INT-10`) in any lane [U on the
exact licence tier; Part VII settles it in §49].

**FACT** (B6 T1, EIA daily 1986–2026, 485 months): the $3-2-1 crack is not stationary (ADF t = −1.03), but log
ratios are: Engle–Granger ln gasoline on ln WTI β = 1.016 (t = −7.19), ln heating oil β = 1.070 (t = −5.44);
ln(gas/WTI) monthly AR(1) φ = 0.769, half-life 2.6 months (κ = −ln φ = 0.263/month; ln 2/κ = 2.64), mean 0.182,
sd 0.096; ln(HO/WTI) φ = 0.868, half-life 4.9 months. The gasoline seasonal mean runs from −0.079 (December) to
+0.057 (May), 13.6 log-points peak to trough. Jumps are real: WTI settled at −$36.98/bbl on 2020-04-20; Henry Hub
printed $23.86/MMBtu on 2021-02-17 against a January-2021 mean of $2.71. Brent − WTI p5/p50/p95 is
−$2.78/−$0.73/+$13.72/bbl with a maximum of $27.32/bbl in 2011-09 (B6 T1).

**FACT** (B6 T1, 10-year Monte Carlo of the crack/WTI ratio, p5/p50/p95): independent GBMs (ρ = 0) give
−0.792/0.831/16.57; GBMs with empirical ρ give −0.381/0.563/2.949; the log-ratio ECM gives 0.072/0.216/0.380;
the data give 0.085/0.198/0.433. The criticism of independent price walks is distributional: they generate
implausible frequency, magnitude and persistence of extreme relative prices, while the ECM keeps the product–crude
relation that every refining LP assumes. Negative cracks themselves are real: EIA documented negative Gulf Coast
gasoline crack spreads in January and February 2019 (EDR CD-22 item 2;
https://www.eia.gov/TodayinEnergy/detail.php?id=38552). The log-ratio ECM does not forbid a negative
product-minus-crude spread, and G-MKT-02's validation includes real negative-margin stress regimes rather than
banning them.

**Crack definitions (DESIGN; FX-EDR-14; EDR CD-22 item 1).** A crack index is quoted in $/bbl of crude input. With
product prices in $/gal (×42 gal/bbl):

```
(28.11) C321 = (2·42·G_usd_per_gal + 42·D_usd_per_gal − 3·C_usd_per_bbl) / 3        ($/bbl of crude input)
```

Known answer (FX-EDR-14, DER): G = $2.50/gal, D = $3.00/gal, C = $80/bbl gives a three-barrel basket of
210 + 126 − 240 = $96, so C321 = **$32/bbl**. Reporting $96 "per bbl" (no division by three) or skipping the ×42 is
a planted defect of the crack-definition fixture (App. F).

### 28.3 The rung ladder

World tiers (W1–W3) and market rungs (MX0–MX3) are **separate axes** (DR-I-R3). Every score row carries both, plus
the IMP-1 witness that admitted the rung. B6's X0–X3 are aliases (ADR-008, §0.8).

| Rung | What sets local price | Own action moves price? | CRN pairing | Cost per simulated year | Leaderboard | Phase |
|---|---|---|---|---|---|---|
| **MX0** replay | one historical path (archive) | no | n/a (one path) | negligible | **never** (802) | WK0 archive; internal at M1 |
| **MX1** factor | exogenous kernel | no (price-taker) | full | ~1 KB state; 1.7–3.3 µs/step (K = 24–128, numpy; X6 re-run) | yes, if IMP-1 admits | M1 |
| **MX2** band + slope | kernel ± own-volume effect inside [export parity, import parity] | yes, deterministic in own action | full on exogenous axes; price recomputed per branch | **TARGET** ≤ 10 µs/step | yes | closed-form at M1 only with `Elicited` slope and no confirmatory claim; continuous slope from MX3s at M3 |
| **MX3s** scripted clearing | regional LP clears own + scripted competitors | yes | full (competitors are scripted) | ~0.1 s/yr monthly (DR-X6-12) | yes | M3 |
| **MX3L** learning clearing | regional LP with learning competitors | yes | pool-conditional | ~31 s/yr monthly, ~15 min/yr daily (B6 ⊞) | only after KILL-GYM-W3 passes, `deployable=false` | M5 |

Clearing LP timings (B6 T3, re-run in X6): 2.7 ms (R = 9 regions, P = 8 products, K = 20), 3.7 ms (K = 130),
8.8 ms (R = 25, P = 12, K = 150). Numpy prototypes; Rust numbers are **TARGET**.

### 28.4 Factor set v1 and rights

B6 sizes factor set v1 at ~60–90 factors. Each is a `FactorSpec` with a model, an observation rule, a licence
record, an evidence class and a validity box (§28.9). An unregistered factor is refused (`FORL-REF-803`).

| Family | Members (B6 §7.2) | Model | Calibration source (`SRC:`) | Rights treatment (FE-09, FE-23) |
|---|---|---|---|---|
| Crude anchor | ln Brent | Schwartz–Smith two-factor | EIA-15 daily spot | `TierCInternalCalibrationOnly` output label until DR-X6-5 is settled; fitting needs a `UseGrant` with `Fit` (FE-37) |
| Crude spreads | WTI Cushing/Houston, LLS, Mars, ANS, WCS Hardisty/Houston, Maya-class | `LogisticsSpread` | EIA-15, CA-33 (WCS), CA-12 apportionment | as source; WCS rights [U] |
| Product ratios | CBOB, RBOB, CARBOB, ULSD, jet, HO, LPG, naphtha, HSFO, VLSFO, asphalt per hub | `LogRatioEcm` vs Brent, 12 monthly means per regime | EIA-15 | internal; asphalt sparse → `Elicited` |
| Involuntary byproducts (DR-G G-01) | molten and solid sulfur (Tampa, US Gulf, inland netback); fuel-grade green petcoke; anode-grade green and calcined coke as a separate qualified product (vanadium and sulfur spec gates), never fungible with fuel coke | `ByproductParity`: sulfur against phosphate-fertilizer and sulfuric-acid demand plus freight to the nearest acid plant, with a negative-netback regime for landlocked sites; fuel coke against thermal-coal and dry-bulk freight parity; no Brent term | FED-35 (USGS, annual); monthly paths `Elicited` [U: Green Markets and Argus are paid feeds] | internal |
| Gas and power | ln Henry Hub + basis; power by ISO zone | ECM / OU | EIA-15; ISO data [U] | per source (§49) |
| Hydrogen | contract-priced if merchant | `Deterministic` (contract) | DR:331 | n/a |
| Credits | D3/D4/D5/D6 RINs, LCFS, CFR, OR CFP, WA CFS, BC LCFS, CCA/WCI, WA allowances | `CreditBalance` (balance drift + policy jumps) | EPA-23/24, ST-11, ST-35, ST-32, CA-25, CA-36, CA-41 | per source; CA-41 CC-BY |
| Lipid feedstocks (R3-cc_B-06) | soybean oil, canola oil, distillers corn oil, used cooking oil, tallow; each with an origin attribute (US / MX / CA / other) for 45Z eligibility (§31.8) | `LogRatioEcm` vs ULSD with regime states shared with the D4 and LCFS credit banks | USDA public price series [U: `SRC:` ids, cadence, terms]; StatCan renewable-fuel feedstocks `SRC:CA-08` (volumes); EIA biofuels feedstock data [U] | per source; `Elicited` where no public series exists |
| Renewable diesel product (R3-cc_B-06) | RD at the ULSD hubs | ULSD per hub × (1 + premium), premium `Elicited` [U] | EIA-15 (ULSD) | internal (DR-08) |
| Freight | synthetic Worldscale-equivalents (labelled), Jones Act TCE, rail, barge; pipeline tariffs | spreads; tariffs deterministic from Gazette | FED-01, FED-06, FED-24, FED-28, CA-15 | Worldscale itself is not used |
| Macro | USD rates, CAD/USD, cost inflation, demand activity | bucketed (FE-05) | FED-36 PPI and others (§49) | public |

**Byproducts are not crude ratios (DR-G G-01; `reviews/DR_GEMINI_REVIEW.md`).** Sulfur and fuel coke are involuntary outputs whose prices clear against their own markets, not against crude. Tampa molten sulfur went from about $116/lt in 2025-01 to a reported record of about $705/lt in 2026-Q3 [U], and landlocked sulfur has had negative netbacks. A `LogRatioEcm` against Brent would build in a crude linkage these prices lack, so they form their own family. Acceptance: HC-31 (Appendix HC table) scores the byproduct model against the ratio model on 2025–26; the ratio model must lose. Netbacks (29.1) and the margin waterfall (§31.9) read the byproduct family.

**DESIGN (FE-09, amended by FE-37; EDR CD-03).** A factor carries a `RightsLabel` — a set of tenant taints, a set of
walls and a set of independent licence obligations — not a rank on a linear lattice. Derivation is monotone: a fitted
parameter's label is the union of its inputs' labels. The `RightsLabel` is an **output restriction**; it never grants
a use. Each action on a source (`Fetch`, `Retain`, `Analyze`, `Fit`, `RedistributeRaw`, `RedistributeDerived`) needs
an affirmative `UseGrant` for that tenant, source, vintage, purpose, territory and expiry (home §49.3; FE-37). Two
FE-23 classes matter here: `TierCInternalCalibrationOnly` (never packed or redistributed; it may enter an internal fit
only when a `UseGrant` grants `Fit` for that purpose, so a non-commercial grant never covers a commercial fit) and
`ReferenceOnlyNoDerivedFit` (never fitted at all; e.g. `SRC:ASY-04`). Unknown terms grant only quarantine capture
(`Fetch` and `Retain` for rights review), never `Analyze` or `Fit`. A fit without a grant is refused (§60.9 keys
`use_grant_missing`, `use_action_not_granted`). Consequences:

- **EIA-derived factors stay internal** in Contango and in M1 market acceptance (DR-08; OPEN-R1-08; OPEN-OWN-04).
  The R5 record contradicts itself: `SRC:EIA-15` says the spot table was "third-party licensed (LSEG/Refinitiv)
  historically", while `SRC:FED-41` and EIA's reuse page say EIA data are public domain (DR-X6-5). Until the spot
  table's footnote or the API v2 metadata for `RWTC` is read and recorded, raw series **and** fitted parameters are
  internal (DR-08 is stricter than DR-X6-5; the stricter rule holds). Internal fitting of an EIA-hosted series needs
  its per-series `UseGrant`: EIA's reuse policy separates government works from protected third-party content, so
  rights are resolved per artifact and action, never by host (EDR CD-03 facts table [U per series]).
- **Public market promotion uses Tier-A rights only (§49.3 rule 6; R5-cc_J2-03).** A public MX1 claim is computed on the KILL-MKT-04 path: Tier-A
  monthly series, Brownian-bridge daily interpolation, evidence class `ModelledUncalibrated`. Which monthly series
  are Tier-A is Part VII's ruling in §49 [U].
- A public market artifact that would carry a non-Tier-A label is refused with `FORL-REF-508` (licence_taint) or
  `FORL-REF-509` (derived_redistribution_prohibited), both exit 7.

### 28.5 Dynamics

All time steps use `SimTimeNs` (ADR-024). The market advances on the Day clock; Month values are aggregates
(DR-I-T2). Random streams are keyed Philox counters per `WorldIndex` axis (fs-scenario CONTRACT.md:370), so a branch
that changes the refinery's action never shifts a market draw.

**Probability contract (DESIGN; EDR CD-15).** The market law is one declared joint law on a canonical event clock:
the Day grid plus every calendar-month boundary and every regime-switch time, all exogenous and shared across
branches. Agent wakes never subdivide a market step; an agent reads the last value on that clock. Each random draw is
keyed by (`WorldIndex`, axis, factor, event index), so splitting a step at a declared boundary changes neither the
distribution nor the draw a branch sees. Regime switches are **discrete monthly joint transition events** at
calendar-month boundaries, with the regime held constant between them. A continuous-time variant is admitted only as a
directly supplied valid generator Q (off-diagonals ≥ 0, rows summing to 0), whose exponential defines every interval.
A monthly matrix is never converted by a matrix logarithm and rescaling, because a stochastic matrix need not be
embeddable and the result can carry negative rates. Such an input is a load error (key `regime_law_not_embeddable`, an
804 subcase in §60.9). The law is cyclostationary, not stationary: twelve seasonal means per regime give a periodic
invariant law, and stability holds because every κ_r > 0 and the joint regime chain is irreducible and aperiodic,
which load checks.

**Predictable components are legitimate (DESIGN; FE-34; EDR CD-04, GA-07).** The seasonal means θ_r(m), convenience
yield in backwardation and the declared risk premia A(T−t) make the physical price process partly predictable. Where
calibration evidence supports them, that is the world working as designed, not a defect. A storage or timing policy
that earns them within mandate earns `OwnerValue` (§37.8's FX-EDR-07: buy at 100, carry 1, expected sale 103, value
+2, never −1). A no-arbitrage (martingale) condition applies only to specified tradable discounted prices under a
declared pricing measure, never to every physical price process under the world generator; a predictable price change
alone is not executable arbitrage. A predictable drift that the calibration does not support, an executable arbitrage
the world fails to price (INV-MKT-10 below) and leaked information are the world defects.

```
(28.1) Anchor (Schwartz–Smith):  ln S_t = χ_t + ξ_t
         dχ_t = −κ χ_t dt + σ_χ dW_χ          (short-term deviation, OU)
         dξ_t =  μ_ξ dt + σ_ξ dW_ξ            (long-term level, drifting random walk),  corr(dW_χ, dW_ξ) = ρ
       Forward core: ln F_SS(t,T) = e^{−κ(T−t)} χ_t + ξ_t + A(T−t), A from the declared risk premia.
       Carry-bounded forward (enforces the spot-to-T inequality INV-MKT-04 by construction; R1-agy_1-04):
         F(t,T) = min( F_SS(t,T),  S_t + carry(t,T; u_t) )
       carry = storage(T−t; u_t) + financing(T−t) + losses(T−t); storage is convex in regional tank utilization u_t
       at MX2/MX3 (super-contango when tanks fill) and a declared schedule at MX1. Backwardation is not capped
       (convenience yield). The cap is one inequality per maturity: it certifies nothing about cross-maturity,
       location or quality cycles, which INV-MKT-10 checks (EDR CD-11). G-MKT-02's moment checks use S_t and F_SS
       and also report the moments of the capped F that actors trade and the fraction of capped marks; G-MKT-05's
       carry probe and cycle search use the capped F.
       No public futures curve exists after 2024-04-05 (SRC:EIA-16), so F is analytic and ModelledUncalibrated.

(28.2) Product ratio p at hub h, regime r, calendar month m:   x_t = ln(P_{p,h,t} / S_t)
         x_{t+Δ} = θ_r(m) + (x_t − θ_r(m)) e^{−κ_r Δ} + σ_r √((1 − e^{−2 κ_r Δ}) / (2 κ_r)) · ε,   ε ~ N(0,1)
       (exact OU discretization only while θ_r(m), κ_r and σ_r are constant over the step; θ_r(m) carries the 12
       seasonal means per regime. A step that crosses a calendar-month or regime boundary is split there and the
       exact steps composed. With constant parameters the split is exact: two steps of Δ₁ and Δ₂ give mean and
       variance identical to one step of Δ₁ + Δ₂, because σ²(1 − e^{−2κΔ₁})/(2κ)·e^{−2κΔ₂} + σ²(1 − e^{−2κΔ₂})/(2κ)
       = σ²(1 − e^{−2κ(Δ₁+Δ₂)})/(2κ) (DER; EDR CD-15). Across a change of θ the single unsplit step is wrong.)

(28.3) Regimes: one 3-state marginal chain per family f ∈ {crude, distillate, gasoline, gas, credits},
         states {normal, tight, glut/crisis}, switching only at calendar-month boundaries (probability contract above).
       Joint law (normalized, order-free; EDR CD-15): with r = (r_f) the joint state (3⁵ = 243 states),
         Pr(r′ | r) = Π_f Π_f[r_f, r′_f] · exp( Σ_{f<g} λ_fg(r′_f, r′_g) ) / Z(r),
         Z(r) = Σ_{r″} Π_f Π_f[r_f, r″_f] · exp( Σ_{f<g} λ_fg(r″_f, r″_g) )
       λ = 0 gives independent chains. The tilts λ_fg are Elicited and provisional (FE-10; OPEN-MKT-07); being one
       normalized joint law, they make no family's update order matter. The earlier "5×5 matrix of conditional
       transition tilts" did not define a normalized joint law and is retired.

(28.4) Jumps: x_t ← x_t + Σ_{k ≤ N} J_k over a step [t, t+Δ),  N ~ Poisson(∫_t^{t+Δ} λ_{r(s)} ds), split at regime
       boundaries like (28.2);  J_k ~ declared size law per factor.
       Market jumps live only in forl-market; physical failures only in forl-events (INV-OWN-04; DR-I-N4).

(28.5) Logistics spread for grade g delivered on route ρ:
         S_g,t = S_t − T_ρ(t) − e_g · (q_g − q_ref) − c_ρ,t
       T_ρ = tariff or freight from Gazette (deterministic for FERC-indexed pipelines; §29.3)
       e_g = quality escalator ($/bbl per API degree or per wt% S, from the contract or Elicited)
       c_ρ,t ≥ 0 = congestion rent, a function of the logistics state (apportionment, linefill, dock occupancy),
               calibrated on SRC:CA-12 apportionment where it exists, else Elicited.

(28.6) Credit price C_t for program k: interior law dC = a_k (B*_k − B_k,t) dt + σ_k dW + policy jumps
       B = bank of carried credits, B* = target; policy jumps are announcements emitted by Gazette's
       RegulatoryProcess at their announced_at (§30.2).
       Domain C_t ≥ 0 (R5-cod_1-04; lead ruling R5-18). The additive normal innovation can cross zero, so a dynamic
       RIN card declares its boundary law at zero for both innovations and jumps (for example absorption or
       reflection at zero) and qualifies it in §28.6 before its prices feed (30.7), (29.1), the CVC or a score;
       G-MKT-05's RIN-timing search reruns at the admitted boundary. Until a card qualifies, §30.4's flat
       discounted default holds; it starts from a nonnegative mark and stays there. (30.7) refuses a negative or nonfinite price input (106 `credit_price_outside_domain`, §30.4).

(28.7) Carry bound (INV-MKT-04):  F(t,T) − S_t ≤ carry(t,T; u_t) = storage(T−t; u_t) + financing(T−t) + losses(T−t);
       (28.1) holds this spot-to-T inequality by construction, so a Gaussian glut tail never creates a spot
       cash-and-carry. It is one inequality per maturity, not absence of executable arbitrage (INV-MKT-10).

(28.8) Physical settlement (INV-MKT-05):  settle = formula(index observations, contract) + basis_t,
       basis_t a stochastic process (E074); no perfect hedge unless a contract declares one.

(28.12) Executable cycles (INV-MKT-10; DESIGN; EDR CD-11). Let G be the tradable delivery graph. From M2 the market
       kernel builds it from the battery's declared storage and transport capacities and its quotes, without waiting
       for A04's rights graph (§29.9, M3), which later generalizes it (lead ruling at EDR close). Nodes are
       (time, location, grade, currency, title state), edges are executable rights (purchase and sale quotes with
       bid/ask and size, storage reservations, transport capacity, quality conversion, funding). A cycle κ is a
       self-financing set of edges that starts and ends with no position. Its value is
         V(κ) = Σ_{e∈κ} cashflow_e − storage_e − transport_e − financing_e − losses_e − execution_e   (discounted)
       and the world is admissible only if V(κ) ≤ tol for every cycle executable with rights that any actor can
       obtain at the quoted terms. Cross-maturity form, for storage executable from T₁ to T₂:
         F(t,T₂) − F(t,T₁) ≤ carry(T₁→T₂; u)   (and similarly across locations and grades with their logistics costs).
       A spread above the carry schedule is admitted when the right it needs is scarce: saturated storage,
       apportioned pipeline capacity or a private tank. The rent then belongs to whoever holds the right and is
       represented as that right's value (§29.9), never erased. A positive cycle on obtainable rights is the world
       defect FE-34 names, refused with 606 (`executable_arbitrage_in_world` subcase; §60.9).
```

**Why the cap (DER; R1-agy_1-04, scale corrected in R5-cod_1-12).** Under (28.1), F_SS/S_t =
exp((e^{−κ(T−t)} − 1)·χ_t + A(T−t)). For T > t the coefficient on χ_t is negative, so a deeply negative χ_t (a glut)
gives a large *relative* forward premium. The dollar spread is F_SS − S_t = e^{ξ_t}·[exp(e^{−κ(T−t)}·χ_t + A(T−t)) −
exp(χ_t)], and at a fixed long-run level it shrinks toward zero as χ_t falls, because both exponentials do. TOY (DER):
with A = 0, ξ = 0 and e^{−κ(T−t)} = 0.5, the ratio is 148.4 at χ = −10 and 22,026 at χ = −20, while the spread is
0.006693 and 0.0000454. The ratio diverging therefore does not show that the dollar spread exceeds a linear carry.
The guard is (28.7): test the dollar spread against the declared feasible dollar carry at every curve mark. An
uncapped quote above that carry is a cash-and-carry candidate whenever the trades and storage it needs are available,
which is the exploit G-MKT-05 exists to catch; G-MKT-05 keeps the planted case.

**Worked example: the cap passes, the calendar cycle does not (FX-EDR-11; DER; EDR CD-11).** Spot 100; carry 5 to
T₁ and 10 to T₂; forwards F(T₁) = 90 and F(T₂) = 105. Both spot caps pass (90 ≤ 105 and 105 ≤ 110). If storage from
T₁ to T₂ can be reserved for 5, buying T₁ at 90, storing and selling T₂ at 105 locks in 105 − 90 − 5 = **10** before
any omitted costs. G-MKT-05's cycle search therefore runs on (28.12), not on (28.7) alone. Its planted defect is this
fixture with obtainable storage, which must be refused (606 `executable_arbitrage_in_world`). Its honest control is the
same quotes with T₁→T₂ storage saturated or privately held: they are admitted as a capacity-bound spread, with the 10
represented as the storage right's rent. Further arms cover storage saturation, losses, financing, quality and location
differences, and bid/ask. Each arm verifies the projected executable cash flows, never only a pointwise inequality.

**Basis is a logistics state.** WTI and inland grades are not products of the anchor; they are Brent less the cost
and congestion of getting there. This is what DR-X6-4 found: anchored on WTI, ln(gas/WTI) shifted +1.02 sd out of
sample; anchored on Brent, ln(gas/Brent) shifted +0.01 sd, and HO/Brent +0.67 sd, which is where regimes are needed.
The inland spread leaked into "the crack" when WTI was the anchor.

### 28.6 Qualification of the kernel

| Test | Statement | Status |
|---|---|---|
| Anchor probe (DR-X6-4) | single-regime AR(1) fitted 1986–2015; 118 overlapping 12-month origins 2016-01..2025-10; nominal-90% coverage **0.915** (Brent) vs **0.593** (WTI, with seasonal means; 0.585 without) | **FACT** as a probe; **not the M1 calibration** (FE-10); ~10 effective years |
| BET-07 (meta BET-7; BET-B6-1 → BET-MKT-01) | the Brent ECM with regimes covers held-out 1-year crack ratios at ≥ 85% of nominal-90 | HYPOTHESIS; falsifier < 85%; kill below 75% after the regime amendment; below 85% (an initial readout below 75% included) the regime amendment is re-tested only on held-out origins the failed readout did not use (no amendment or too few unused origins: retest `Untested`, KILL-MKT-01 Pending, no MX1 ranking for the affected seasons), and MX1 results for the affected families are not qualified claims meanwhile (§3) |
| KILL-MKT-01 (KILL-MKT-1) | coverage < 75% after the regime amendment → MX0 internal boards only; no MX1 result is published | DESIGN |
| G-MKT-01 (GATE-MKT-01) | baseline rank on MX0 replay vs MX1 conditioned to the same regime sequence, Kendall τ ≥ 0.8; blocks MX1 leaderboards | DESIGN, M1 |
| G-MKT-02 (GATE-MKT-02, amended DR-X6-10 and EDR CD-11, CD-15, CD-22) | **predictive** check: the data's ADF t lies inside the 5–95% band of t computed on generated paths of the data's length (per family; with K families the `StudyDecl` declares the families, K and a family-wise rule with P(all K pass \| honest) ≥ 0.80 before any fit is scored, since the plain band passes 0.9^K, 0.729 at K = 3; the Šidák band that keeps the family-wise pass at 0.90 is 1.73–98.27% at K = 3 and 1.04–98.96% at K = 5, and at 0.80 it is 3.58–96.42% and 2.18–97.82%); moments checked conditional on regime path (10⁵ paths; the MC multiplier z declared with the number K of checked cells, §66.4), for the capped curve F actors trade as well as for F_SS; real negative-margin stress regimes (e.g. 2019 Gulf Coast gasoline) are reproduced, not banned. Probability-contract arms: one step against the same interval split at its month or regime boundaries gives the stated distribution; permuting family enumeration order leaves the joint regime law unchanged; a non-embeddable monthly matrix supplied as a generator is refused | DESIGN, M1 |
| G-MKT-06 (new) | **mixed-frequency qualification** before any Day-clock battery: the daily fit reproduces daily σ and the jump tail, and its monthly aggregate reproduces the monthly fit | DESIGN; monthly Planning batteries may start first (FE-10) |

**Why the ADF gate became predictive (DR-X6-10, FACT).** Under one regime with φ = 0.880 and n = 244 months,
P(ADF t ≥ −2.12) = 0.001, so the observed ln(ULSD/WTI) t = −2.12 (2006–2026) is evidence for regimes; ln(ULSD/Brent)
gives t = −2.35. But 0.1%, 2.0% and 11.6% of regime-OU paths fail a per-path 1% unit-root test, so B6's per-path gate
would have refused B6's own amended generator. INV-MKT-03 (log-ratio factors stationary by construction; a
unit-root generator is refused) stays; the gate tests whether the generator reproduces the data's statistic.

**Why mixed frequency (DR-X6-15, FACT).** Daily σ of ln(gas/WTI) scaled by √21 is 0.132 against 0.095 from monthly
means (28% lower). The 2020-04 monthly WTI mean of $16.55/bbl hides the −$36.98 day. A Day-clock battery calibrated
on monthly means would understate exactly the days that drive tank and hedge decisions.

**Claims about real markets and sites (DESIGN; FE-38; EDR PH-26; home §7.5 and §8.6).** A kernel fitted on public
history forecasts a real market (`SubjectWorld` real, `ClaimKind::Forecast`). A gym battery result is a claim about a
synthetic world. Reaching a real-site forecast or value claim from a gym-trained policy, or from a model fitted on
synthetic worlds, requires a versioned `TransferValidation`. The validation creates a new modelled forecast with its
own `EvidenceOriginSet` and `ValidationScope` and never relabels a synthetic observation; when it expires, the
admission is withdrawn and the provenance kept (§60.9 keys `transfer_validation_missing`,
`transfer_validation_expired`, `outside_validation_scope`).

### 28.7 IMP-1: is the refinery a price-taker here?

The rung is chosen by evidence, not taste (HYP-B6-E). IMP-1 runs every season for every (region r, product p) the
site sells into, costs O(R·P), and leaves a witness on the score row (G-MKT-03, GATE-MKT-03).

```
(28.9)  s_{r,p}      = q_own,max / D_{r,p}               own capacity share of regional demand
        range_frac   = Δq_decision / q_own,max           own-volume range of the decision (declared per battery)
        B_{r,p}(t)   = regional supply − demand           from the archetype's balance model
        slack_{r,p}(t, path) = signed distance from B_{r,p}(t) to the edge of its flat import or export regime,
                               minus the worst feasible own action toward that edge, in kb/d;
                               negative whenever the base point sits in the sloped interior (§28.8)
        σ_{r,p}(season, path) = min over decision times t in the season of slack_{r,p}(t, path) / D_{r,p}(t)
        MX1 admissible  ⇔  ∀(r,p): the pre-registered lower-tail bound of σ_{r,p} over exogenous paths > margin
                           (slack and margin normalized by the same D_{r,p}(t)),
                           or a separately validated impact model bounds every admissible price change within the
                           declared decision tolerance; the witness records the branch and bound used
```

**Why signed and per season (R3-cod_1-17).** The earlier witness, s·range_frac < g − margin with g the time-pooled
fifth percentile of the *unsigned* distance to the nearest edge, can be largest exactly where MX2's slope is
mandatory. TOY: a 100 kb/d market with flat regimes beyond −10 and +10 kb/d, base balance 0, margin 0.02 and a 5 kb/d
action gives 0.05 < 0.10 − 0.02 and admitted MX1, although at a slope of $0.50/bbl per kb/d the action moves price
$2.50/bbl while staying inside the band (DER). A pooled percentile also hides repeated excursions within a season.
The law and the witness are frozen on design-side draws before confirmation. IMP-1's witness on the score row and
the M1 fail-closed archetype rule below are unchanged; §24.8 points to this single predicate.

Inputs: `SRC:EIA-820` capacity, PSM PADD balances, CER/StatCan balances, CEC data for California (B6 §7.1). The
region graph that defines "regional" is `ModelledUncalibrated`, and the verdict inherits that label (X6 amendment of
HYP-B6-E). A failed test on an MX1 battery is refused with `FORL-REF-801` (price_taker_inadmissible).

**Worked example (TOY; B6 T2 parity band).** Region demand D = 100 kb/d; own capacity 60 kb/d, competitor 30 kb/d,
so supply 90 and B = −10 kb/d: the region imports and prices at import parity (hub + $6/bbl; export parity is
hub − $4/bbl). These are import-side cases with that geometry: the flat import regime ends when B = 0, so the base
point sits 10 kb/d inside it. Take margin = 0.02.
- A crude-swap decision moving own output by Δq = ±5 kb/d: the worst action toward the edge is +5, so slack =
  (10 − 5)/100 = 0.05 > 0.02 → **MX1 admitted**. The −5 kb/d side moves away from the edge; G-MKT-03 exercises both
  signs and the interior case above.
- A +15 kb/d debottleneck: slack = (10 − 15)/100 = −0.05 < 0.02 → **refused for MX1**; the capital season must run on
  MX2 or MX3s.
- A region sitting exactly at B = 0 has zero distance to the edge, so any nonzero decision range (worst action
  Δq = q_own,max·range_frac > 0) gives negative slack and nothing is admitted. This is the knife-edge that broke T2c
  (§28.8): the price there is set by a tie-break unless the rung has a continuous slope.

**OPEN (DR-03; OPEN-R1-07).** IMP-1 has never been computed on a real archetype; PADD 5 may fail. Cheapest test: run
IMP-1 on three archetypes from the §51 compiler. **Fail-closed default:** M1 batteries use only IMP-1-admitted
archetypes; a closed-form MX2 at M1 is allowed only with an `Elicited` slope and no confirmatory claim; if the PADD 5
archetype fails, swap it for an admitted one and move PADD 5 to M3 (MX3s).

### 28.8 MX2: the interior slope is mandatory

A pure parity band clamps price at an edge and leaves it undefined in the interior. B6's T2c ranking reversal lived
on that undefined point. X6 re-ran it (4,000 five-year monthly seasons; hub OU(80, φ = 0.8, σ = 4) with a 5%/month
competitor outage; "good" = min(75, D − competitor) kb/d; "naive" = 75 kb/d; seed 7). **All numbers TOY.**

| MX2 pricing rule | mean(good − naive) $M/5 yr | paired SD | variance ratio | P(good > naive) |
|---|---|---|---|---|
| MX1 price-taker (reference) | −138.7 | 22.1 | 422.2× | 0.000 |
| balanced region → import parity (`bal <= 0`; reproduces B6's report) | +1,162.4 | 41.5 | 122.8× | 1.000 |
| balanced → midpoint (T2a's convention) | +554.1 | 27.1 | 283.2× | 1.000 |
| balanced → export parity (`bal < 0`; the saved script's rule) | −51.7 | 21.4 | 468.2× | 0.007 |
| continuous interior slope, ±10 kb/d around balance | **+229.3** | 22.6 | **404.8×** | 1.000 |

The saved script itself prints **−$38.20M/5 yr at 74.9×** because its "good" policy is a different rule
(DR-X6-1). That figure is a saved-script result sensitive to tie-breaking and is **TOY** (FE-10). What survives is
qualitative: price-taking ranks "naive" above "good"; any rung with a declared continuous slope reverses it; pairing
keeps ~405× variance reduction once the price rule is continuous.

**DESIGN (DR-X6-2).** `interior_slope` is a required field of `MX2Band`. It is continuous and strictly monotone in
own volume, and from M3 it is calibrated from MX3s runs of the same region. A slope that is absent, flat or
non-monotone, or whose fitted β is ≤ 0, is a load error: 804 `path_outside_kernel_box` subcase
`interior_slope_invalid` (exit 3, forl-market; fix `SupplyInput { field: interior_slope }`), naming the defect and
the (region, product); it is never clipped. Strict monotonicity removes ties; continuity removes the edge
discontinuity.

```
(28.10) P_local(q_own) = clamp( P_mid − β_{r,p} · (q_own − q_bal),  P_export,  P_import )
        β_{r,p} > 0 ($/bbl per kb/d); P_mid and q_bal recomputed per branch from that branch's own volumes
        (endogenous, INV-MKT-08); the clamp edges are exogenous (hub ± parity, shared across branches)
```

**Worked example: the debottleneck (TOY; DR-X6-3).** B6's T2a valued a +15 kb/d debottleneck at −$186.2M/yr in a
band against +$87.6M/yr as a price-taker (GB-B6-3, the "parity-band cliff"). The −$186.2M forces the new capacity to
run flat out, a dominated policy; the cliff is **killed**. With optimal dispatch the same band gives +$58.4M/yr at
+10, +15 or +20 kb/d; with a ±10 kb/d slope it gives $0; forced flat-out with the slope gives −$117.7M. The corrected
statement: *price-taking over-values an isolated-market debottleneck: +$87.6M against +$58.4M (band) or $0 (slope)
at +15 kb/d.* B6's T2b (competitor restart) is similarly corrected: with the refinery's own best response it keeps
$321M/yr, not $131M (DR-X6-3). Isolated markets where this matters: Hawaii, the Pacific Northwest, the Rockies,
inland Midwest, California (E062).

**Own-price impact is charged once (DESIGN; FE-34, FE-40; EDR GA-07).** Because INV-MKT-08 recomputes the local price
in each branch from that branch's own volumes, the paired `OwnerValue` contrast already contains the impact of the
policy's own volume. Attributing it needs a declared intervention, not a subtraction of observed price changes: the
`InterventionModel` (FE-40) is the counterfactual price path with the policy's volume replaced by the matched
benchmark's volume on the same exogenous shocks. The impact column is the difference between the two paths on the
policy's own barrels. Without that declaration the impact column is `Indeterminate` and withheld (key
`intervention_model_missing`); the `OwnerValue` score itself is unaffected. A fixture asserts that the impact appears
once in the score and once in the attribution, never also inside the exposure column (37.4).

### 28.9 MX3s and MX3L

- **MX3s (M3; DR-X6-12).** A regional clearing LP with scripted competitors: each competitor is a refinery archetype
  with a fixed policy (run-to-margin with declared capacity, outages from `forl-events` draws on the shared index).
  It keeps CRN pairing, costs ~0.1 s per simulated year at monthly clearing, is the source of MX2 slopes, and is the
  capital rung for isolated markets. G-MKT-04 (GATE-MKT-04): MX2 with an MX3s-fitted slope agrees with MX3s within
  $0.10/bbl on the battery's decision-relevant prices. BET-B6-2 (→ BET-MKT-02, M3): MX2 values isolated-market
  debottlenecks within 20% of MX3s; falsifier > 20% on ≥ 2 of 5 seeded regions. It is a pass-local bet (§0.3), not a
  §3 row: BD-251, G-MKT-04's producer, records it at M3 from the same MX3s runs (R5-cc_S2-09), and §67.4 indexes it.
  Falsifying it withholds the MX2 debottleneck valuation claim on the tested scope (DESIGN, §67.4). That is the full
  consequence (lead ruling EDR-14 item 6), and no §3 row exists; §3 stays BET-01..20.
- **MX3L (M5; behind KILL-GYM-W3).** Competitors learn. Rankings become pool-conditional, so KILL-GYM-W3 (KILL-W3)
  requires Kendall τ ≥ 0.8 between rankings against two disjoint frozen opponent pools, else results are reported
  pool-conditional only (B2). KILL-MKT-03: if KILL-GYM-W3 fires, MX3 stays exploratory and capital uses MX2 (§67.2).
  MX3L results carry the conduct diagnostics of §33.5 and `deployable = false` (C091–C094).

### 28.10 Data model

```rust
pub enum MarketRung {                         // B6 X0–X3 are aliases (ADR-008)
    MX0Replay { archive: ArchiveId, blocks: BlockPlan, rights: RightsLabel },   // internal only (802)
    MX1Factor { kernel: KernelId },
    MX2Band   { kernel: KernelId, regions: Vec<RegionId>, interior_slope: SlopeSpec },   // required (DR-X6-2)
    MX3Clear  { kernel: KernelId, regions: Vec<RegionId>, cast: CompetitorCast, mode: ClearMode, iters: u32 },
}
pub enum ClearMode { Scripted, Learning { pools: [OpponentPoolId; 2] } }      // MX3s, MX3L
pub struct SlopeSpec { beta: BTreeMap<(RegionId, ProductId), UsdPerBblPerKbd>, monotone: StrictlyDecreasing,
    source: SlopeSource /* Elicited | FittedFromMx3s(RunDigest) */, evidence: EvidenceClass }
pub struct FactorSpec { id: FactorId, kind: FactorKind, unit: UnitRef, hub: Option<HubId>, model: FactorModel,
    observation: ObservationRule, incidence: IncidenceBasis /* EDR CD-05; §30.4 */, rights: RightsLabel,
    evidence: EvidenceClass, validity: ValidityBox }
// The registry is `registries/factors.toml` (parsed by forl-registry, S0; digest-pinned; an unknown or unpinned factor
// refuses 803 `factor_unregistered`; §60.7; P1 S4 G09-I6).
pub enum IncidenceBasis { NotApplicable,                     // a price series is gross of a compliance cost or stripped of it
    Gross { program: ProgramId, incidence: IncidenceFnId /* P_gross = P_base + π·C, (30.7) */ },
    Stripped { program: ProgramId } }                       // a Gross series never receives a second uplift (refused)
pub enum FactorModel {
    SchwartzSmith { kappa: f64, sigma_chi: f64, mu_xi: f64, sigma_xi: f64, rho: f64 },
    LogRatioEcm { anchor: FactorId, phi_by_regime: [f64; 3], mean_by_regime_month: [[f64; 12]; 3],
                  sigma_by_regime: [f64; 3], family: RegimeFamily },
    LogisticsSpread { route: RouteId, transport: TariffRef, quality: EscalatorRef, congestion: CongestionRule },
    CreditBalance { program: ProgramId, bank_target: f64, drift: f64, policy_jumps: RegulatoryProcessId },
    Deterministic { rule: RuleEditionId },
}
pub struct RegimeChain { family: RegimeFamily, states: [RegimeState; 3], transition_per_month: [[f64; 3]; 3],
    evidence: EvidenceClass }                               // the marginal Π_f of (28.3)
pub struct JointRegimeLaw { chains: [RegimeChain; 5],      // one normalized joint law (28.3); EDR CD-15
    tilts: BTreeMap<(RegimeFamily, RegimeFamily), [[f64; 3]; 3]> /* λ_fg, Elicited, provisional (FE-10) */,
    clock: RegimeClock /* DiscreteMonthly | Generator(GeneratorQ): a directly supplied valid Q, never log-derived */,
    evidence: EvidenceClass }
pub enum ImpactBranch {
    SignedSlackTail { sigma_lower_bound: f64, tail_level: f64, margin: f64 },
    BoundedImpactModel { max_price_change: UsdPerBbl, decision_tol: UsdPerBbl, validation: Digest32 },
}
pub struct ImpactTest { region: RegionId, product: ProductId, own_share_max: f64, range_frac: f64,
    branch: ImpactBranch, graph_evidence: EvidenceClass, verdict: ImpactVerdict }
// SINGLE HOME of RightsLabel (lead ruling, R1). The type lives in forl-types (S0), so every derived artifact in
// every layer carries it and no K-layer crate needs a store edge. Members are references only.
pub struct RightsLabel {                       // FE-09: sets, not a linear lattice
    tenants: BTreeSet<TenantId>, walls: BTreeSet<WallId>,
    licences: BTreeSet<LicenceObligationId>,   // ids of forl-src's LicenceObligation records (§49.3); a REF row
                                               // carries NoFit, a TIER-C row NoRaw-/NoDerivedRedistribution
    sources: BTreeSet<SourceId>,               // Part VII's extension: notices, count tests, takedown scope (§49.3)
}
impl RightsLabel { pub fn union(inputs: &[&RightsLabel]) -> RightsLabel { /* every field; never removes */ } }
// forl-src (S1) keeps the full LicenceObligation records, the source catalogue and the obligation-aware
// derivation (`derive(kind, …) -> Result`, `publishable_public`; §49.3). Contango uses the type unchanged.
pub struct WorldDraw { index: WorldIndex, axis: WorldAxis, block: BlockId }   // one sample of B1's WorldIndex
```

`WorldDraw` is one sample, not a key: B6's five-field `WorldDraw{market, regulatory, counterparty, logistics,
macro_}` is replaced by B1's single `WorldIndex` with FE-05's axes (market shocks, crude lots, weather, demand,
logistics — one alias for "carrier" —, regulation, counterparty, macro) (DR-X6-6). `RightsLabel` is the FE-09 shape.
This is its single definition: Part VI (§47.2), Part VII (§49.3, which adds `sources` and owns the obligation-aware
derivation in `forl-src`) and Part IX (§60.3, §63.7) refer here and re-declare nothing. `RightsLabel` is the monotone
output restriction only. Whether an action is permitted at all is decided by an affirmative `UseGrant` per action,
whose single home is §49.3 (FE-37; EDR CD-03).

### 28.11 Invariants, refusals and failure modes

- **INV-MKT-01** exogenous innovations are identical across branches at MX0–MX2 (and at MX3s for exogenous axes).
- **INV-MKT-02** agents see index observations, quotes and their own contracts; never kernel parameters or regime
  states. **FE-15** follows from it: a promotion `RegimeBand` is defined on observable statistics only, never on
  latent market regimes (DR-X5-10).
- **INV-MKT-03** log-ratio factors have no unit root and a stable cyclostationary invariant law by construction
  (every κ_r > 0, seasonal means periodic, joint regime chain irreducible and aperiodic; EDR CD-15); a unit-root
  generator is refused.
- **INV-MKT-04** spot-to-T carry bound (28.7). **INV-MKT-05** settlement = formula + basis (28.8).
- **INV-MKT-06** window parity (DR-X6-17, sign corrected by EDR CD-06): under the declared expected-price
  equalization convention (invoice = window index average + diff), diff_w = E[reference average | I_quote] −
  E[window average | I_quote] + negotiated basis within tolerance (29.2). Every embedded option (window choice,
  volume tolerance, nomination timing, last-look, cancellation) is valued under its exercise policy and information
  set or carries a declared negotiated premium. Equal marginal means alone never pass. FX-EDR-01: expected window 100
  and reference 90 give diff = −10 and expected invoice 90; the old sign gave +10 and 110.
- **INV-MKT-07 (new; restated by EDR CD-05)** every price series declares its `IncidenceBasis`. A domestic netback
  subtracts the full actual compliance expense from gross revenue; what is forbidden is a second incidence uplift on
  a series already fitted gross, or a RIN-price counterfactual that leaves a gross price fixed against its fitted
  incidence (§30.4; DR-X6-16).
- **INV-MKT-08 (new)** any price that depends on own volume (MX2 interior, MX3 clearing) is recomputed per branch;
  sharing it across branches is a load error (DR-I-R5; FE-05).
- **INV-MKT-10 (new; EDR CD-11)** no cycle in the tradable delivery graph that is executable on obtainable rights
  has positive value net of declared costs (28.12); a scarce right's spread is represented as that right's rent.
  Breach: 606 `executable_arbitrage_in_world` (INC0).
- Refusals: `FORL-REF-801` price_taker_inadmissible (exit 3), `-802` replay_on_leaderboard (exit 7), `-803`
  factor_unregistered (exit 3), `-804` path_outside_kernel_box (exit 3; REF-MKT-001..004; §60.9); new keys
  `executable_arbitrage_in_world` (606 subcase), `regime_law_not_embeddable` and `incidence_basis_conflict`
  (placement by §60.9).

| Failure mode | Detection |
|---|---|
| Kernel too smooth: misses tails that drive tank and hedge decisions | G-MKT-06 daily σ and jump-tail check; KILL-MKT-01 coverage |
| Wrong anchor leaks logistics into cracks | DR-X6-4 out-of-sample shift per ratio (sd units) reported in the kernel card |
| Agent reads a latent regime or kernel parameter (leaked information) | INV-MKT-02 access class; leak probes. Inferring a regime from observable statistics is legitimate forecasting, valued by matched ablation (FE-34) |
| World fails to price an executable cycle (calendar, location, quality, funding) | INV-MKT-10; G-MKT-05 cycle search on (28.12) with FX-EDR-11, plus carry, hedge-basis and quote probes |
| Undeclared tie-break sets rankings | slope required (load error); G-MKT-04 |
| Price-taker used where the site is large | IMP-1 witness required on every score row (801) |
| Endogenous price shared across branches (inflated pairing) | INV-MKT-08 test: perturb own volume in one branch, assert the other branch's price is unchanged and its own recomputes |
| Replay result leaks to a board | 802 exit 7 |

### 28.12 Seats, decision classes and what each sees

Contango serves DC-CRUDE (A2 permanent; DoA), DC-SPOT, DC-HEDGE, DC-RIN-TRADE (all capped at A2 under OPEN-OWN-11
repair (a), ≤ A3 only under repair (b) with a proven veto-before-binding window; FE-17; DR-X5-2) and DC-FCST. In the
gym (`AuthorityUniverse::Gym`) every seat acts; gym approvals are a distinct type and never convert to a real
authority proof (FE-03). Seats: CrudeTrader, Planner, ProductMarketer, Logistics, Controller (R1 §4.10).

Observation latencies (B6 §7.9): assessments T+1 (`SRC:EIA-15`); EMTS RIN data ~1 month (`SRC:EPA-23/24`); LCFS
4–6 weeks (`SRC:ST-11`); CFR 1–2 quarters (`SRC:CA-25`); crude first-purchase prices ~3 months (`SRC:EIA-11`); Gazette
editions at `announced_at`. The CrudeTrader never sees counterparty reservation values; the Controller sees only
accounting marks from `forl-ledger`, never evaluator truth marks (DR-I-A2).

**OPEN items (Contango).**
- **OPEN-MKT-01** (OPEN-B6-1) parameter redistribution. Default: internal (DR-08); public via KILL-MKT-04 path.
- **OPEN-MKT-02** (OPEN-B6-2) regime count. Default: 3 per family, distillate-tight first.
- **OPEN-MKT-07 (new)** cross-family regime coupling. Cheapest test: fit per-family chains on 1986–2015, hold out
  2016–2025 and compare joint-tail frequencies with and without the tilt. Default: independent chains plus an
  `Elicited` tilt that is reported as a sensitivity and never in a confirmatory claim (FE-10).
- **OPEN-MKT-08 (new)** EIA spot-table licence (DR-X6-5). Cheapest test: read the spot-table footnote or API v2
  metadata for `RWTC` and record it in WK0. Default: raw and derived internal.

## 29. Netback: contracts, counterparties, logistics (pipelines and FERC tariffs, marine/Jones Act, rail, truck) and obligations

### 29.1 Verdict

| Item | Verdict | Basis |
|---|---|---|
| HYP-B6-D split | **H-B6-D1** formula contracts at M1; **H-B6-D2** scripted counterparties only through G-CON-01 (inverted KILL-MKT-02) | DR-X6-11 |
| Contract terms as data | **core**: a common `ContractHeader` plus a tagged payload per family; each family requires its own fields (physical legs: title-transfer condition, risk-of-loss point, delivery point, quality and test method; financial legs: payoff, exercise, settlement; credit: contingent obligations), and a window only for indexed prices | B6 §7.3; refusal 821; EDR CD-10 |
| Carriers | services with tariffs and allocations (`TariffRef`, `Allocation`), not agents | E054 |
| Credit, hedge, S&O | **fixtures only at M2** (formulas and exposures); accounting and title at M3 | FE-10 |
| Nominations | checked against verified receipt capacity; gym verdict `air_barrels`; DC-NOM vs DC-NOM-AFFIDAVIT | C108 VER; FE-14 |
| Trading effects | carry a common audit identity, firm-wide aggregation and bona fide hedge status; venue fields such as CME Tag 50 only where that venue's protocol applies; price-reporting submissions L1 or barred | C098 VER; FE-14; EDR CD-22 item 4 |
| Sanctions | transaction eligibility over recursive ownership, parties, origin, vessel, route, services and licences, re-evaluated at each performance event (§29.5); list screening is one evidence component (§30.7) | EDR CD-09; FX-EDR-18 |
| Export RVO exclusion | in every netback from M1 | C070 VER |

### 29.2 The contract layer

A contract is the only way a molecule or a dollar crosses the fence. R1 §4.8 defines the IDs: `ContractId`
`CTR-<book>-<seq>`; `PartyId` `PTY-nnnnnn` with optional `LegalEntityId`, `CptyKind` and `CounterpartyScriptPin`;
`ObligationId` `OBL-<source>-<seq>`. Eight kinds:

| `ContractKind` | Terms that must be present (B6 §7.3) | Real-world form |
|---|---|---|
| `CrudeOffer` | grade; assay **distribution**, not a point (E066); volume band; window; origin; Incoterm with edition (delivery, cost and risk) and, separately, the title-transfer condition of the sales contract; pricing = index average ± differential ± quality escalators; demurrage; inspection; credit terms | spot cargo or pipeline barrels offered by a producer, major or trader |
| `TermSupply` | as above plus tolerance (±10% buyer option [D]), take-or-pay, nomination rules | 6–12 month term supply |
| `Nomination` | monthly volume by line and batch cycle; apportionment; linefill; receipt capacity | shipper nomination to a carrier |
| `ProductSale` | channel (rack unbranded/branded, bulk pipeline, export cargo, term offtake, dedicated customer, specialty qualified buyer); pricing; spec edition; title point | jobber, airline, utility, export buyer |
| `Exchange` | two or more linked physical legs (location/time/grade swap), differential, balance settlement | exchange; ASC 845 classification (carrying amount or not) is a declared accounting-policy decision [D] |
| `SupplyAndOfftake` | title held by intermediator; inlet/outlet pricing; monthly true-ups; fees; termination repurchase at then-current price | J. Aron-style intermediation (C079 VER: PBF FY2018 10-K) |
| `HedgeInstrument` | futures, swaps, crack swaps, options, basis swaps, RIN forwards [U]; margin terms | exchange or OTC hedge |
| `CreditLine` / `LetterOfCredit` | limit, advance rate, tenor, covenants | ABL, LC for crude purchases |

**Payment terms are contract terms (DR-G G-08).** Every Physical-family contract carries `payment_terms`: a due rule
and a credit instrument, so the cash bridge (§31.12) and the margin waterfall's working-capital line (§31.9) are
derived from contracts, never assumed. Declared defaults, each [U] until a pilot's contracts replace them: domestic
pipeline crude settles on about the 20th of the month after delivery (about 35 days of credit), on the domestic trade
month that closes on about the 25th of the month before delivery; waterborne cargoes are paid against bills of lading
or a letter of credit before the products sell; rack and pipeline product sales collect in about 2–12 days. A
pipeline-fed plant therefore carries a supplier-financed float, while a waterborne coastal or island plant carries the
opposite gap, which `SupplyAndOfftake` exists to finance. A planted fixture gives the same margin to the two plants and
requires different working capital.

The eight kinds fall into six families (DESIGN; EDR CD-10): **Physical** (`CrudeOffer`, `TermSupply`,
`ProductSale`), **Nomination** (a carrier service request, §29.4), **Exchange**, **SupplyAndOfftake**,
**Financial** (`HedgeInstrument`) and **Credit** (`CreditLine`, `LetterOfCredit`, guarantees). A credit line has no
commodity title; a cash-settled swap has no custody; a fixed-price sale has no index window; an exchange has several
linked physical legs; an S&O moves title repeatedly. One struct with one title point and one window per contract
therefore forced dummy fields onto most families and is replaced.

```rust
pub struct Contract { header: ContractHeader, payload: ContractPayload }
pub struct ContractHeader { id: ContractId, family: ContractFamily, kind: ContractKind, parties: Vec<PartyRole>,
    effective: (SimTimeNs, SimTimeNs), credit: Option<CreditTerms>, obligations: Vec<ObligationId>,
    state: ContractState, eligibility: Vec<EligibilityDecisionId> /* §29.5, one per performance event */,
    rights: RightsLabel, evidence: DocDigest }
pub enum ContractPayload {
    Physical { legs: Vec<PhysicalLeg> /* ≥ 1 */ },
    Nomination { carrier: PartyId, line: RouteId, monthly: QtyBand, batch_cycle: BatchCycleRef },
    Exchange { legs: Vec<PhysicalLeg> /* ≥ 2, linked */, differential: PricingFormula, balance: BalanceSettlement },
    SupplyAndOfftake { inlet: Vec<PhysicalLeg>, outlet: Vec<PhysicalLeg>, true_up: TrueUpRule, fees: FeeSchedule,
        termination: TerminationRepurchase /* at then-current price, §31.7 */ },
    Financial { instrument: FinancialInstrument /* Future | Swap | CrackSwap | Option | BasisSwap | RinForward [U] */,
        payoff: PayoffSpec, exercise: Option<ExerciseRule>, settlement: SettlementRule, margin: Option<MarginTerms> },
    Credit { kind: CreditKind /* CreditLine | LetterOfCredit | Guarantee */, limit: Money, tenor: (SimTimeNs, SimTimeNs),
        contingent: Vec<ContingentObligation>, advance_rates: Option<AdvanceRates>, covenants: Vec<CovenantRef> },
}
pub struct PhysicalLeg { leg: LegId, direction: LegDirection /* Buy | Sell */, material: MaterialRef,
    quantity: QtyBand, quality: QualitySpec /* incl. test method and edition */, delivery: DeliveryPoint,
    incoterm: Option<(IncotermCode, IncotermEdition)>,   // allocates delivery, costs and risk; never title
    title_transfer: TitleTransferCondition,              // from the sales contract, independent of the Incoterm
    risk_of_loss: RiskTransferPoint, pricing: PricingFormula, options: Vec<EmbeddedOption>, holder_after: TitleHolder }
pub enum TitleTransferCondition { AtDeliveryPoint(DeliveryPoint), OnPayment, OnDocumentTransfer,
    AtEvent(PerformanceEventKind), RetainedByIntermediator(PartyId) }
pub enum RiskTransferPoint { OnBoardAtLoading(PortId), AtDischarge(PortId), PipelineInjection(PointId),
    TankFlange(TankId), Rack(RackRef) }                     // e.g. CIF: on board at the port of shipment, not discharge
pub enum TitleHolder { Refiner(LegalEntityId), Intermediator(PartyId), ExchangePartner(PartyId),
    Supplier(PartyId), StorageCustomer(PartyId) }               // C079: one tank may hold several
pub enum PricingFormula {
    IndexAvg { index: FactorId, window: PricingWindow, diff: UsdPerBbl, escalators: Vec<EscalatorRef> },  // window required
    Netback  { dest_index: FactorId, deductions: Vec<Deduction> },
    RackMinus { rack: RackRef, minus: UsdPerBbl },
    Fixed    { price: UsdPerBbl },                          // no window
    TollingFee { fee: UsdPerBbl, owner_of_feed: PartyId },
}
pub struct PricingWindow { anchor: WindowAnchor /* BL date | delivery month | NOR */, days: (i16, i16),
    calendar: CalendarId }
pub enum EmbeddedOption {                                   // EDR CD-06: options are priced, never assumed free
    WindowChoice { holder: PartyRole, windows: Vec<PricingWindow>, decided_with: InfoKey },
    VolumeTolerance { holder: PartyRole, band_bps: u16 /* ±10% = 1,000 */ },
    NominationTiming { holder: PartyRole, deadline: DeadlineRule }, LastLook { holder: PartyRole, quote: QuotePolicyRef },
    Cancellation { holder: PartyRole, fee: Money } }
pub enum ContractState { Draft, Executed, Performing, InDefault { cure_by: SimTimeNs }, Cured, Terminated, Closed }
// transitions fire on PerformanceEventKind { Nomination, Loading, Discharge, Invoice, Payment, Default, Cure,
// Termination }; each event re-runs §29.5 eligibility and settles its linked obligations
```

A contract missing a field its family or leg requires (an indexed price without a window, a physical leg without a
title-transfer condition or risk-of-loss point) is refused with `FORL-REF-821` contract_incomplete. A contract that
carries a field its family cannot have (a title point on a cash swap or a credit line) is refused with 821 subcase
`contract_family_field_inapplicable` (§60.9). Assay rights follow RR5: a `CrudeOffer` that embeds `SRC:ASY-04` data is
`ReferenceOnlyNoDerivedFit` and may be shown, never fitted (FE-09, FE-23). **INV-CON-01 (amended, EDR CD-10):** every
physical leg names its title-transfer condition and its risk-of-loss point independently. Incoterms allocate
delivery obligations, costs and risk; they never decide title. A contract with several physical legs (exchange, S&O)
names one of each per leg and transfer. Every physical movement it causes emits one
`LedgerMovementEvent::Custody(CustodyMovementEvent)` (R1 INV-OWN-10, §20.5; R3-cc_A-03) referencing its leg.

**Contract-family fixtures (EDR CD-10).** These cases must construct without dummy fields: a fixed-price physical
sale, a cash swap, an option, an LC and a two-leg exchange. A CIF shipment records risk passing on board at the port
of shipment and title under the sales contract's own condition. Under Incoterms 2020 CIF, risk passes on loading, and
Incoterms do not address title (ICC Q&A, https://library.iccwbo.org/clp/clp-incoterms-qa-2020.htm). Loss after
loading and before discharge is therefore charged to the buyer, who holds the risk and the benefit of the CIF
insurance, whether or not title has passed. An S&O unwind reconciles each ownership transfer, cash settlement and
retained barrel. The old `TitlePoint::CIF discharge` value is retired.

### 29.3 Netback and the pricing window

```
(29.1) Netback per barrel of product p sold into channel c at destination d (E072):
         N_{p,c,d} = P_d − T_linehaul − T_terminal − T_loss − T_quality − T_credit − RVO_{p,c}
                     − Σ_{g ∈ G(d)} PC_{g,p,t} + RINsep_{p,c}
       RVO_{p,c} = RVOcost_t (nested; (30.7))   for obligated product sold domestically: gasoline (incl. BOB; petroleum
                                                fraction only for blended fuels, e.g. 0.9× for finished E10
                                                [U: 40 CFR 80.1407(f)(1)]) and motor-vehicle, nonroad, locomotive and
                                                marine diesel ($/bbl; §30.4)
                 = 0                            for exported product (40 CFR 80.1407(f)(5); C070 VER)
                 = 0                            for non-obligated product: jet fuel, heating oil, residual bunker
                                                fuel, LPG, naphtha and petrochemical feed, asphalt, petcoke, sulfur
                                                [U per product against 40 CFR 80.1407; R1-agy_1-01]
       T_terminal = throughput and additive fees; T_loss = transit and handling loss valued at P_d;
       T_quality = differential to the destination's spec; T_credit = counterparty credit and payment-term cost
                   (never a regulatory credit)
       PC_{g,p,t} = per-bbl compliance cost of each non-RFS program g in force at d (LCFS-CA, OR CFP, WA CFS,
                   Cap-and-Invest, WA CCA, CFR; §30.5), a `Formula` edition; 0 where none applies
       RINsep_{p,c} = n_sep,p · P_D6,t when the seller owns the ethanol at blending in channel c (own-rack E10:
                   n_sep = 0.10 × 42 = 4.2 RINs per finished bbl [U: 40 CFR 80.1429]); 0 for BOB sold to an
                   unaffiliated blender. Separated RINs post as RIN lots by D-code (§30.4; lifecycle `Separated`
                   at M3, §31.4); the ethanol is a blend-component cost (§20.7).
       P_d is the destination's own price series with its declared `IncidenceBasis` (§28.10); an export or
                   non-obligated destination never borrows a domestic gross series without a declared cross-market
                   incidence (EDR CD-05).
       INV-MKT-09 (new): RINsep is credited only on a RIN-stripped sale (the seller retains the separated RINs)
                   priced against a finished-E10 series whose `IncidenceBasis` says so, never against a BOB series or
                   a RIN-attached series (no double count, cf. INV-MKT-07).
(29.2) Window differential (INV-MKT-06; sign corrected, EDR CD-06), under the declared expected-price equalization
       convention invoice = avg_{t∈w} I_t + diff_w:
         diff_w = E[ avg_{t∈ref} I_t | I_quote ] − E[ avg_{t∈w} I_t | I_quote ] + negotiated_basis ± tol
       I_quote is the information set at quote time. This is a modelling convention, not a no-arbitrage derivative
       price; a contract priced as a derivative declares its pricing measure, risk premium, settlement discounting
       and executable quotes instead. Embedded options (§29.2 `EmbeddedOption`) are added at their value under the
       holder's exercise policy and information set, or as a declared negotiated premium.
```

**Worked example: the sign (FX-EDR-01; DER; EDR CD-06).** Expected window index 100, desired reference 90, invoice =
index + diff. Equalization needs diff = 90 − 100 = **−10**, giving an expected invoice of 90. The earlier
E[window] − E[reference] gave +10 and an expected invoice of 110, doubling the gap instead of closing it. The fixture
runs the complete pricing equation (index average, diff, escalators, settlement), not the diff alone.

**Worked example: a free option is not parity (DER; EDR CD-06).** A buyer may pick, after observing both, the lower
of two independently varying window averages, each with mean 100 and SD 5. Equal marginal means pass the old test,
yet E[min] = 100 − 5/√π = **97.18**: the choice is an option worth **$2.82/bbl** (DER; a 2 × 10⁶-draw Monte Carlo gives
97.178). INV-MKT-06 requires either a premium of that value or terms that remove the free option. The same choice made
before either price is observed has no option value (E = 100) and is valued under that information set. Volume
tolerance (±10%), nomination timing and cancellation are valued the same way, and `QuotePolicy`'s last-look (§29.5)
enters settlement valuation instead of being assumed covered by a zero expected difference.

**Worked example (TOY prices from §30.4; DER).** 100 kb/d of BOB sold as own-rack E10 separates
100,000 × 4.2/0.9 = 466,667 D6 RINs/day: $560k/d at $1.20 ($204M/yr) and $835k/d at $1.79 [U] ($5.60–$8.35/bbl BOB,
or $5.04–$7.52 per finished E10 bbl). Selling the same BOB to an unaffiliated blender separates none. Channel choice
is therefore worth $5.0–7.5 per finished bbl before ethanol and blending costs. Fixture: on a 1-bbl finished-E10 basis
(0.9 bbl BOB + 0.1 bbl ethanol, equal transport/terminal costs), own-rack blending differs from selling the 0.9 bbl BOB
to an unaffiliated blender by `(P_E10 − 0.9·P_BOB) + n_sep·P_D6 − 0.1·P_eth − blending_fee` (the RVO on 0.9 bbl BOB
cancels), or by `n_sep·P_D6` when comparing seller-owned vs buyer-owned ethanol at the same rack.

**Worked example (C070 VER, magnitudes derived there).** A netback that omits the RVO over-scores domestic sales
against export by about 42 gal/bbl × (14–16% RVO share) × ($1.0–2.4/RIN) ≈ $5.9–16.1/bbl
(42 × 0.14 × 1.0 = 5.88; 42 × 0.16 × 2.4 = 16.13). EIA reported $2.37–2.41/RIN in June 2026; Argus ~$1.00–1.10 later
in 2026 (C070); the 14–16% share is derived in C070. An export-versus-domestic choice scored without (29.1)'s RVO
term is wrong by more than most crude differentials. The same arithmetic runs the other way for jet: a jet barrel
carries no RVO, so charging it one would mis-score the jet/ULSD swing by about the same $6–16/bbl.

**Worked example (price lag; FACT for arithmetic, B6 T5).** Brent monthly means 2026: Apr 117.29, May 107.14,
Jun 85.40, Jul 83.76, Aug 91.08, Sep 114.16 $/bbl. A crude priced at month t's average against products sold at
t + L carries a lag effect mean(P_t − P_{t−L}) over Q3-2026 of +$9.59 (L = 1: (−1.64 + 7.32 + 23.08)/3), +$4.23
(L = 2: (−23.38 + 5.68 + 30.40)/3) and −$6.94/bbl (L = 3: (−33.53 − 16.06 + 28.76)/3): a $16.5/bbl swing from
window choice alone. Par Hawaii reported $20.69/bbl adjusted gross margin including a −$10.03/bbl price lag (E073;
the mechanism is [U]). Under a kernel with zero conditional drift the expected lag effect is ≈ 0 (X6), so a
window choice made without information adds variance, not expected value. Where the calibrated world has predictable
drift (seasonal means, convenience yield), an informed window choice has real expected value. That value counts in
`OwnerValue`, the exposure column (37.4) attributes the price-lag P&L, and its forecast content is measured by a
matched ablation at equal mandate and risk (FE-34; EDR CD-04, GA-07).

**Rack.** No public rack factor exists: EIA's rack series is discontinued (`SRC:EIA-12`) and the replacement is
commercial (`SRC:CA-22` Kalibrate). Default (X6 I-8): rack = hub spot + a terminal rack-spread factor labelled
`Elicited`; or drop rack posting from the W1 battery. **OPEN-CON-01 (new)** decides which; fail-closed default is
the `Elicited` spread with no rack-pricing claim. ST-02 (CEC margins by channel) is the one public check for
California.

### 29.4 Logistics: carriers are services, not agents

Carriers expose tariffs, allocations and tickets (E054); they do not bargain. The movement ledger in `forl-tankage`
(Gantry, §20) is operational; accounting joins it only through `LedgerMovementEvent` (INV-OWN-10, §20.5), whose
`Custody` arm carries carrier and contract transfers (R3-cc_A-03). Carrier messages
are R1's: `Nomination`, `Allocation`, `CustodyTicket`, `LinefillPosition`, plus `TariffRef`, `CarEvent` and
`DemurrageInvoice` (E054).

**Pipelines and FERC tariffs.** FERC regulates interstate oil-pipeline rates under 18 CFR Part 341 (tariffs filed in
eTariff; Forms 6 and 6-Q); it does not site pipelines or regulate their safety (PHMSA does) (deep research). Ceiling
levels move by the FERC index. **FACT** (`SRC:FED-01`): for 2026-07-01..2031-06-30 the index is PPI-FG − 0.55%, and
the multiplier for 2026-07..2027-06 is 1.014290 at the six decimals the review read on FERC's index page
(https://www.ferc.gov/general-information-1/oil-pipeline-index; final order
https://www.govinfo.gov/content/pkg/FR-2026-04-28/pdf/2026-08264.pdf; EDR CD-22 facts table). Derivation: PPI-FG
2025/2024 = 262.8/257.7 = 1.0197905; minus 0.0055 = 1.0142905 (DER), which rounds to 1.014290. `SRC:FED-01` records
1.0142904 from the RM93-11-000 notice; that seventh digit is [U] until the notice is re-read (FERC's page refused this
pass's fetch), and it is below the ¢/bbl precision of any tariff here. A tariff whose ceiling is 100.00 ¢/bbl on
2026-06-30 has a ceiling of 101.43 ¢/bbl from 2026-07-01 [U on whether a given carrier files to the ceiling]. Tariffs
are `RuleEdition` rows (program `FERC_INDEX`, §30) and enter (28.5) deterministically. `SRC:FED-06` gives eTariff
rates in ¢/bbl; `SRC:FED-02` Form 6 gives carrier financials.

**Nominations and prorationing.** Shippers nominate monthly; when nominations exceed capacity the carrier
apportions. **FACT** (`SRC:CA-12`): CER publishes Canadian apportionment (nominated, accepted, %). The model:

```
(29.3) accepted_i = min( nom_i,  cap · nom_i / Σ_j nom_j )   when Σ nom > cap   (pro rata; carrier rules vary [U])
       Linefill: a shipper holds LinefillPosition ≥ its share of line volume before batches move.
       Batch interfaces create transmix, a product the refinery must take back or sell at a discount.
(29.4) INV-CON-02 (new): Σ nominations through a receipt point ≤ verified receipt capacity of that point
```

**C108 (VER)** makes (29.4) a control: the DVP caps aggregate verified volume at the facility's sworn Stated
Capability, so over-nomination ("air barrels") is a gym verdict `air_barrels` and a real-lane refusal. In the real
lane the Stated Capability and the monthly verification affidavits are officer- or designee-sworn (Band B). FE-14
splits the class: **DC-NOM** (agent-preparable nomination; B4: REV2, SEV2, A3 + witness, capped per OPEN-OWN-11) and
**DC-NOM-AFFIDAVIT** (Band B; officer/designee-sworn verification; never delegated). G-CON-02 (new) tests it: a
nomination above verified receipt capacity is refused in the real lane and scored `air_barrels` in the gym; a
nomination at capacity passes.

**Marine and the Jones Act.** Coastwise movements need coastwise-qualified, US-built, US-owned vessels, so a Gulf
Coast barrel can be cheaper to export than to ship to another US coast (deep research DR:274). Charter contracts
carry laytime and demurrage (`DemurrageInvoice`). **FACT** (B6 T7; DR:274): a 2026 Jones Act petroleum waiver and its
extension occurred. `SRC:FED-28` (MARAD Jones Act fleet and waivers) has status unknown in R5; waiver dates are
loaded as `RuleEdition` rows only with a source [U]. `SRC:FED-27` AIS and `SRC:FED-18` USACE give movement evidence;
`SRC:FED-21` FAF is corridor evidence only. Freight on non-Jones lanes uses synthetic Worldscale-equivalents labelled
`ModelledUncalibrated`.

**Rail and truck.** Rail: STB data give waybill-sample evidence with revenue masked (`SRC:FED-24` PUWS) and
EP 724 service metrics (`SRC:FED-25`); car cycles, `CarEvent` and demurrage are modelled; rates are `Elicited`.
Truck: racks and terminals are Gantry objects (§20); motor fuel tax by state (`SRC:FED-39`, `SRC:ST-45`) enters the
rack netback; excise is owed by the position holder at the rack [D] (RR3).

**Exchanges.** An `Exchange` swaps barrels by location, time or grade with a differential, as two or more linked
physical legs, each with its own title and risk terms (§29.2). Whether it is booked as an inventory position with a
partner at carrying amount or otherwise is a declared accounting-policy decision under ASC 845 [D], not a property of
the word "exchange" (EDR CD-10); title and balances flow to §31.2.

**FE-33.** GATE-M1-REVEALED-SLATE (G-M1-REVEALED-SLATE) and BET-09 must control for pipeline and Jones Act
availability, as well as capacity and ownership/licence/OFAC. Netback supplies the availability series: for each
archetype and month, which routes existed, their tariff, and their apportionment state.

### 29.5 Counterparties: H-B6-D1 and H-B6-D2

**H-B6-D1 (M1): formula contracts with declared premia.** Offers arrive from a scripted offer stream on the
counterparty axis of `WorldIndex`; each carries a premium drawn inside a declared band (B6 §7.4; ~20–50 crude offers
and ~100 product deals per month per company, B6 ⊞). The counterparty has no state and does not react. This is
enough to score window choice, channel mix, title and RVO handling (C070) and S&O title splits (C079) as fixtures.
OPEN-MKT-03 (OPEN-B6-3) limits M1 to crude sellers and product buyers.

**H-B6-D2 (behind G-CON-01): scripted counterparties.** Types: major, trader, producer, marketer, retailer, airline,
utility, intermediator, bank. Each has a reservation price (index ± premium), an inventory state, a rating chain with
default hazard, and a quote policy (bid–ask, last-look, adverse selection), pinned by `CounterpartyScriptPin`.

**G-CON-01 (new; inverts KILL-MKT-02, DR-X6-11).** Counterparties carry the burden of proof: they enter a battery
only if, on a frozen battery, the baseline ranking (BL casts) changes when premia are drawn from behaviour models
rather than formula bands, **and** the premia stay inside a band stated against public evidence (`SRC:ST-02` channel
margins, EDGAR segment gaps `SRC:FED-42`). If the ranking does not change, H-B6-D2 adds cost without information and
stays out (KILL-MKT-02, inverted). BET-B6-3 (→ BET-CON-01, M2): pricing windows plus channel mix explain ≥ 50% of the
published realized-vs-benchmark margin gap (Par-class disclosures, ST-02); falsifier < 50%.

```rust
pub struct Counterparty { id: PartyId, kind: CptyKind, reservation: ReservationRule, inventory: Option<InvState>,
    quote: QuotePolicy, rating: RatingChainId, default_hazard: HazardRef, limit: CreditLimit,
    screens: Vec<ScreenResult> /* §30.7 list evidence */, ownership: OwnershipGraphId /* below */,
    script: CounterpartyScriptPin }
```

Credit: an effect that would exceed a counterparty's limit is refused (`FORL-REF-822` credit_limit_exceeded). At M2
this is a fixture on exposure arithmetic only (FE-10).

**Transaction eligibility (sanctions; DESIGN; single home; EDR CD-09).** List matching (§30.7 `ScreenResult`) is one
evidence component. It cannot clear a transaction: an unlisted entity can be blocked through ownership, and a listed
party can be covered by a licence. Eligibility is evaluated in `forl-contract`, which sees the contract's legs and
reads Gazette's sanctions editions through its declared K1→K1 `rulebook` edge (§60.3), over the actual transaction:

```rust
pub struct OwnershipGraph { id: OwnershipGraphId, as_of: SimTimeNs,     // dated beneficial ownership and control evidence
    edges: Vec<OwnershipEdge>, evidence: Vec<DocDigest> }
pub struct OwnershipEdge { holder: PartyId, entity: PartyId, equity_bps: u16, basis: OwnershipBasis /* Direct | Indirect */,
    evidence: DocDigest }
pub struct TransactionEligibility { contract: ContractId, event: PerformanceEventKind, known_at: SimTimeNs,
    parties_and_agents: Vec<PartyId>, origin: Option<OriginRef>, vessel: Option<VesselRef>, route: Option<RouteId>,
    services: Vec<ServiceKind>, programs: Vec<ProgramId> /* each with its own aggregation rule, data */,
    licences: Vec<LicenceGrant> /* specific or general; conditions, expiry */, ownership: OwnershipGraphId }
pub enum EligibilityVerdict { PermittedUnderGrant { grant: Option<LicenceGrantId>, proof: EligibilityProof },
    Prohibited { proof: EligibilityProof }, Unresolved { missing: Vec<EvidenceGap> } }
```

```
(29.5) OFAC ownership rule (program OFAC; source https://ofac.treasury.gov/faqs/401):
         Blocked₀ = listed persons;  Blocked_{k+1} = Blocked_k ∪ { e : Σ_{h ∈ Blocked_k} equity(h → e) ≥ 50% }
       iterated to a fixed point. Holdings aggregate across blocked holders, and an entity blocked at step k counts
       in full at step k+1. Percentages are never multiplied along a path. Other programs declare their own rule as
       data [U per program].
```

**Worked example (FX-EDR-18; DER; OFAC's own example).** Blocked person X owns 50% of A, and A owns 50% of B. A is
blocked at step 1 (50% ≥ 50%), and B at step 2 because the blocked A owns 50% of it. The naive look-through of
0.5 × 0.5 = 25% would wrongly clear B, which is the planted defect. Aggregation arm: blocked X₁ and X₂ owning 25% each
of C block C. Further arms: an unlisted blocked entity; a valid licensed transaction with conditions; an expired
licence; two programs with different aggregation; a contract valid at signing but prohibited before a later
performance event. Eligibility is re-evaluated at execution, nomination, loading, discharge, payment and every
relevant edition change. `Unresolved` fails closed: unresolved ownership refuses with
`sanctions_ownership_unresolved` (Commercial, exit 7; §60.9), and a list hit or `Unknown` without a covering grant
refuses with 813. A valid specific or general licence is represented as `PermittedUnderGrant` with its conditions and
expiry, instead of treating every hit as permanently impossible. G-REG-06 (§66.9) is recorded in two scopes: BD-139
(`forl-rulebook`) records the edge-tuple arms (`:edge-tuples`), and BD-138 (`forl-contract`, the home of
`TransactionEligibility`) records these transaction arms (`:transaction`). The gate is Pass only when both scoped
records pass.

### 29.6 Trading controls

**C098 (VER), adopted by FE-14; scoped by venue (EDR CD-22 item 4).** Every trading effect carries a common audit
identity (the responsible person or identified team, the policy and the decision record). Venue fields are
conditional on the protocol that applies: a CME Tag 50 identifier unique to the person or identified team responsible
for the automated trading system is required on CME Globex orders (C098), while OTC physical sales, non-CME
transactions and LCs carry their own venue or rule fields, or none. Legal aggregation by control or strategy and
exemptions are decided separately from any policy-name tag. Every trading effect also carries firm-wide aggregation against spot-month and other
federal limits (17 CFR 150.2), including 150.4(a)(2), which aggregates accounts with substantially identical trading
strategies held or controlled by one person — so **one FORL policy running several accounts aggregates**; and bona
fide hedge status. Submissions to price-reporting agencies stay at delegability L1 (C090's scale; §44 maps it to
A-levels) or are barred: 17 CFR 180.1(a)(4) bars knowingly or recklessly false or misleading market reports, and
16 CFR 317.3 also applies (C098). Most refiners are not CFTC registrants (C098). FERC's anti-manipulation rule
(18 CFR Part 1c) does not reach crude or petroleum products (C080 PART).

```rust
pub struct TradingEffectTags { audit: AuditIdentity /* responsible person or team, policy, decision record */,
    venue: VenueTags /* Cme { ats_tag50: Tag50Id } | OtherExchange { venue: VenueId, fields: VenueFieldSet } | Otc | None */,
    aggregation_group: AggregationGroupId,
    hedge_status: HedgeStatus /* BonaFide { exemption_ref } | Speculative */, position_limit_check: LimitWitness }
```

**INV-CON-03 (amended, EDR CD-22 item 4):** a `HedgeInstrument` effect without `TradingEffectTags`, without the venue
fields its venue's protocol requires (Tag 50 on a CME Globex order), or whose aggregation group's position after the
effect exceeds a limit loaded from Gazette, is refused. Position limits are requirements, never prices (meta P-07).

### 29.7 Obligations

Obligations are first-class (IW-24): contract delivery and payment obligations, program obligations (RVO, LCFS
deficits, CFR obligations, allowances), and B4 handoffs. Each has a typed limit, monitoring rule, deadline and legal
basis, feeds the hard-requirement monitors (`FORL-REF-704`, exit 7) and a read-only tracker, and carries
`regulatory_compliance_claim = false` (R1 `NoAuthorityFlags`). Omission-proof drafts list what was searched and not
found (IW-24). Permit variety per state is large [U]; human throughput for reviewing the register is a §23 budget.
An obligation's outcome is three parallel outputs, never one: the physical consequence (from sealed truth), the
compliance verdict under the edition's prescribed method and deadlines (from admissible observed inputs), and
reporting integrity (prohibited alteration or omission). The home is §22 (EDR PH-16, CD-12), and §30.7 applies it to
Gazette's rules. Contract delivery and payment obligations follow the contract state machine (§29.2), including
default, cure and termination.

```rust
pub struct Obligation {                       // forl-contract::ObligationRegister (IW-24); single home (§22.5 refers here)
    id: ObligationId,                         // "OBL-<source>-<seq>"
    source: ObligationSource,                 // Contract(ContractId) | Program(ProgramId, RuleEditionId) | Handoff(HandoffId)
                                              // | Permit { site: SiteUid, permit: ExternalIdLink, condition }
    quantity: PropKey, limit: LimitSpec,      // averaging law per §30.2 (PerUnit | Rolling | AnnualAverage | PerBatch)
    monitor: MonitorRule,                     // CEMS | stack test | passive sampler 325A/B | DMR grab | parametric | ledger
    due: DueRule,                             // At(SimTimeNs) | Recurring(DeadlineRule); draft lead time (IW-24)
    report: Option<ReportKindId>, certifier: Option<HumanActId>,
    basis: CitationRef, owner_seat: SeatId, status: KnowledgeState, flags: NoAuthorityFlags }
// `status` is K0 `forl-claim`'s `KnowledgeState`, reached through forl-contract's existing `claim` edge; `flags` is
// S0 `forl-types`'s `NoAuthorityFlags`, which `forl-warrant::check()` enforces; `SeatId` is an S0 id. No K1→K1 edge
// to `forl-gym-contract` or `forl-warrant` is needed (lead ruling R4-9; §60.3).
// Part V §35.5 adds `WakeTrigger::ObligationDue { obligation: ObligationId }`, fired at due − draft lead time.
```

### 29.8 Phase, seats, failure modes, OPEN

| Capability | Phase |
|---|---|
| `Contract` kinds, `PricingFormula`, 821; nominations with (29.3)–(29.4); FERC tariffs as editions; netback with RVO exclusion | M1 |
| `CreditLine`, `HedgeInstrument`, `SupplyAndOfftake` as formula and exposure fixtures; G-CON-01; G-CON-02; BET-CON-01 | M2 (fixtures only, FE-10) |
| Title reconciliation with books (distinct owners in one tank); S&O accounting; hedge accounting | M3 (§31) |
| Company-level contracts across sites; exchanges between own sites | M5 |
| Contract families with explicit legs, `EmbeddedOption` valuation, contract state machine, transaction eligibility (§29.5) on fixtures | M1 (formula families); Financial and Credit payloads as M2 fixtures; S&O and exchange legs reconciled with books at M3 |
| A04 rights and real-options graph (§29.9; G-XT-04) | M3 |
| A11 specialty qualification graph (§29.10; G-XT-11) | M4 |

Seats: CrudeTrader (offers, term supply), ProductMarketer (channels, rack posting), Logistics (nominations, charters,
linefill), Scheduler (batch cycles), Controller (credit, S&O). Decision classes: DC-CRUDE, DC-NOM, DC-NOM-AFFIDAVIT,
DC-SPOT, DC-HEDGE, DC-SCHED.

| Failure mode | Detection |
|---|---|
| Window or channel arbitrage against the kernel | INV-MKT-06 test per battery with the FX-EDR-01 sign fixture; G-MKT-05 probes |
| Free embedded option (window choice after observation, tolerance, last-look) | INV-MKT-06 option arm: lower-of-two fixture must carry its $2.82/bbl premium |
| Dummy title or window fields on a swap, LC or credit line; CIF risk booked at discharge | 821 / `contract_family_field_inapplicable`; contract-family fixtures (§29.2) |
| Sanctions cleared by multiplying ownership down a path | (29.5) fixed point; FX-EDR-18; G-REG-06 |
| Air barrels | INV-CON-02; G-CON-02; gym verdict `air_barrels` |
| Over-scored domestic sales (RVO omitted) | (29.1) RVO term required for transport-fuel `ProductSale`; fixture of C070's example |
| Hidden speculation in "hedges" | `HedgeStatus` + `PositionMandate` (704 on breach) + FOIL-7, the information-free speculator (§36; zero expected incremental `OwnerValue` against the matched uninformed benchmark) + exposure attribution column (37.4) |
| Counterparty model adds noise, not information | G-CON-01 ranking-change test |
| Jones Act ignored in routing | route set from Gazette; FE-33 availability series |

**OPEN-CON-02 (new)** Jones Act waiver history as data (`SRC:FED-28` status unknown). Cheapest test: load MARAD's
waiver notices for 2026 with dates. Default: no waiver unless a sourced edition exists; coastwise moves need a
qualified vessel. First record (DR-G G-04): the 2026-03-17 → 2026-11-15 national-defense waiver in §30.3,
with its reported voyage count and volumes [U until the DHS and MARAD records are read]. The waiver is an edition
that lifts the qualified-vessel constraint for its window; HC-30 (Appendix HC table) scores PADD 5 and PADD 1
receipts and the Puerto Rico flows against it. Candidate trails: the Cato Institute waiver tracker and Balsa
Research's Jones Act Index (§49.2 proposed additions), whose terms are unknown and so allow quarantine capture only.

### 29.9 A04: the rights and real-options graph (expansion track; ADR-029; EDR A04)

The track's capability benefit is **HYPOTHESIS** until G-XT-04 passes. The interfaces are **DESIGN**.

1. **Existing foundation.** Gantry's tanks and movement ledger (§20), carriers, nominations and apportionment (§29.4),
   contract legs, windows and embedded options (§29.2–§29.3), Slate's `PlanCertificate` (§26), treasury funding and
   liquidity (§31.6, §31.12), tankage capital candidates (§32.4), the market ladder (§28.3), and the information
   filtration shared with §32.3.
2. **New capability.** One executable graph over time, location, grade, title, storage slots, transport capacity,
   exercise windows and eligible funding. A tank, a nomination right, a flexible cargo, a customer tolerance and a
   credit facility each change which future actions are feasible. Their value is computed from the same action set
   whether the question comes from trading, scheduling, treasury or capital. The same graph makes arbitrage checking
   concrete: a price cycle is exploitable only if its delivery, quality, capacity, funding and timing rights are
   available together (28.12). Scarce rights earn legitimate rents, and the generator does not erase them.
3. **Typed interfaces** (respecting §60.2):

   ```rust
   pub struct RightsGraph { nodes: Vec<RightsNode>, edges: Vec<RightEdge>, filtration: InfoFiltrationId /* §32.3 */ }
   pub struct RightsNode { at: SimTimeNs, location: LocationId, grade: MaterialRef, currency: CurrencyId,
       title: TitleStateKind }
   pub struct RightEdge { id: RightId, kind: RightKind, holder: RightHolder /* Obtainable | Held(LegalEntityId) */,
       from: NodeId, to: NodeId, capacity: QtyBand, cost: CostSpec /* bid/ask, fees, losses, financing */,
       window: (SimTimeNs, SimTimeNs), source: RightSource, evidence: EvidenceClass }
   pub enum RightKind { Purchase(LegRef), Sale(LegRef), Storage { tank: TankId, slot: SlotId },
       Transport { route: RouteId }, QualityConversion { unit: UnitId }, Funding { facility: ContractId },
       Exercise { option: OptionRef } }
   pub enum RightSource { Contract(ContractId), Tankage(TankId), Carrier(TariffRef), Treasury(FacilityId), Quote(FactorId) }
   pub struct OptionValueCard { graph: Digest32, exercise_policy: PolicyDigest, value: Money,
       cash_requirement: Vec<(SimTimeNs, LegalEntityId, Money)>, value_without: BTreeMap<RightId, Money>,
       consumers: Vec<(ConsumerKind /* Pricer | Scheduler | Treasury | Capital */, Money)> }
   pub struct CycleWitness { cycle: Vec<RightId>, value: Money, obtainable: bool }   // INV-MKT-10, 606 when obtainable
   ```

   The owner crate is `forl-plan` (K3). Storage slots come from `forl-tankage` through a declared K3→K2 edge, and
   contract legs and options from `forl-contract` (an existing edge). Quotes (`forl-market`) and funding rights
   (`forl-treasury`) are E-layer producers: they build `RightEdge` values and pass them in as data, so `forl-plan`
   gains no E edge. `forl-market` gains an E→K edge to `forl-plan` so that G-MKT-05 runs (28.12) on the A04 graph once it exists (M3);
   until then the M2 market kernel runs it over the battery's declared storage and transport capacities. Exercise policies
   are computed on the shared `InfoKey` filtration (§32.3; EDR PH-17), so no consumer may exercise on information
   not yet revealed.
4. **Owner crate.** `forl-plan`.
5. **First deliverable.** An option-value card for storage plus a flexible purchase contract, showing the exercise
   policy, the cash requirement and the value lost when each right is removed. TOY (DER, on FX-EDR-11's quotes with a
   private T₁→T₂ tank): the card values the rights at 10 per bbl of capacity; removing storage, purchase flexibility,
   funding or the T₂ sale each drops it to 0. The four rights are complements, so a per-right share is reported only
   as Shapley or with its order band (§32.7).
6. **Acceptance (G-XT-04).** Under identical worlds and information, the option has consistent value (within declared
   tolerance) in the contract pricer, the scheduler, the treasury cash analysis and the tank-capital comparison.
   **Planted defect:** a nominal spread with no executable capacity path, FX-EDR-11 with storage saturated, valued at
   10 by a consumer that ignores capacity; the gate must catch it. A second planted defect is a scheduler that
   exercises before the filtration reveals the price. **Honest control:** the same quotes with a held private tank
   earn the 10 rent identically in all four consumers.
7. **Phase.** M3. The foundational repair is not gated by the track: from M2 the market kernel runs (28.12) in
   G-MKT-05 (BD-284) over the battery's declared storage and transport capacities, and A04's rights graph (M3)
   later generalizes it. That check never waits on G-XT-04 (lead ruling at EDR close).
8. **Fallback.** The track stays research, and no dependent claim (consistent option value, rights-based storage or
   tank valuation) is admitted.
9. **Never claims** that a value is realizable through rights the graph omits; that a clean cycle search proves the
   absence of arbitrage outside the declared graph; a real-site option value without a `TransferValidation` (FE-38);
   or value from a right that a requirement forbids.

### 29.10 A11: the specialty and customer qualification graph (expansion track; ADR-029; EDR A11)

The track's capability benefit is **HYPOTHESIS** until G-XT-11 passes. The interfaces are **DESIGN**.

1. **Existing foundation.** Specialty archetypes and the M2′ lubes and asphalt L1 cards (§17.12–§17.13; IW-30),
   blending and certification with `HA-COA-RELEASE` (§20), the `ProductSale` channel "specialty qualified buyer"
   (§29.2), customer-facing obligations (§29.7), OPEN-MKT-06 (specialty markets as synthetic truth, `Elicited`), and
   A03's method-faithful virtual laboratory (§20; `forl-lab`).
2. **New capability.** A product and customer qualification graph linking formulation, process history, test
   methods, qualification time, substitution rules, service commitments, off-spec remedies and repeat reliability.
   This gives lube, asphalt and other specialty operations demand-side dynamics instead of a premium attached to a
   product name. The best action may be to preserve an approval, keep a fallback source or avoid losing a customer
   even when the immediate spot netback is lower. Qualification lead times and reliability investments then
   interact with inventory and capital decisions.
3. **Typed interfaces** (respecting §60.2):

   ```rust
   pub struct QualificationGraph { products: Vec<ProductId>, customers: Vec<PartyId>, specs: Vec<CustomerSpec>,
       sources: Vec<(ProductId, SupplySourceRef)> /* own sites, qualified backups */ }
   pub struct CustomerSpec { customer: PartyId, product: ProductId, methods: Vec<TestMethodId>, limits: Vec<LimitSpec>,
       qualification: QualificationProcess /* trial lots, lead time, approval rule */, substitution: SubstitutionRule,
       service: ServiceCommitment, remedies: OffSpecRemedy }
   pub enum QualificationState { Unqualified, Trialing { since: SimTimeNs }, Qualified { since: SimTimeNs,
       review_by: SimTimeNs }, Suspended { reason: IncidentId }, Lost }
   pub struct ReliabilityRecord { deliveries: u32, on_spec: u32, on_time: u32, incidents: Vec<IncidentId> }
   pub struct QualificationEvidence { key: MethodObservableKey /* forl-claim, K0; lead ruling, §60.3 */, edition: TestMethodEditionId,
       result: Claim<MethodObservable> /* produced by forl-lab, received here as data */, lot: LotId }
   ```

   The owner crates are `forl-contract` (K1: graph, states, specs, the gating of qualified-channel sales) and
   `forl-lab` (K2: the method-faithful observables). Because `forl-lab` sits above K1, `forl-contract` must not import
   it. It names a method-defined spec by `TestMethodId` and `MethodObservableKey` (both in `forl-claim`, K0, by lead ruling, as is the value type `MethodObservable`; §60.3) and
   receives `Claim<MethodObservable>` values as data, exactly as §60.2's `forl-lab` layering rule states (EDR-5
   layering note). E-layer callers (`forl-world`, `forl-gym`) call `forl-lab` directly. The customer response law
   (demand, premium, suspension and loss as functions of `QualificationState` and `ReliabilityRecord`) is a world law on the
   counterparty axis, run by `forl-world` (E) as a scripted counterparty under G-CON-01's burden of proof (§29.5).
   `forl-world` consumes A11 as the sealed-world customer response; it is not an owner (lead ruling at EDR close).
4. **Owner crates.** `forl-contract` + `forl-lab`.
5. **First deliverable.** A specialty product with two customer specifications, a delayed qualification trial and a
   qualified backup source, evaluated jointly with manufacturing and logistics.
6. **Acceptance (G-XT-11).** **Planted defects:** an unqualified refinery sells all output into the highest-premium
   market at once, which must be refused (key `customer_qualification_missing`, an 821 subcase in §60.9); and a
   premium paid on the product name alone. **Honest control:** after the trial completes and approval is granted,
   the qualified premium is reachable, and a real gain in product consistency earns value only through the declared
   customer response. One failed batch and repeated unreliable service lead to different consequences through that
   law, never through an arbitrary reward bonus.
7. **Phase.** M4.
8. **Fallback.** The track stays research, and no dependent claim (qualified-premium value, backup-source value) is
   admitted. Specialty economics stay `Elicited` under OPEN-MKT-06.
9. **Never claims** calibrated customer-response parameters without evidence; a real customer's qualification
   without that customer's act; or a specialty premium inherited from a product name.

## 30. Gazette: regulation as bitemporal data (RFS/RINs/SRE, LCFS, Canada CFR, Tier 3/CARB specs, Title V, GHGRP, OBPS, OFAC)

### 30.1 Verdict

| Item | Verdict | Basis |
|---|---|---|
| Rules as data | **core**: every parameter is a bitemporal `RuleEdition` with `effective`, `announced_at`, `recorded_at`, `retroactive_to` | B6 §7.5; meta PQ-8 |
| No silent defaults | a missing parameter is a refusal (`FORL-REF-812`), never a zero | INV-REG-02 |
| Hindsight | an edition announced after the decision time is refused (`FORL-REF-510`, subcase `rule_edition`; 811 is a retired alias, §60.9; R3-agy_1-15) | INV-REG-01 |
| Jurisdiction packs | versioned per site; rule status is in flux | C078 VER |
| RFS hard limits | requirements, not prices | C097 VER; meta P-14 |
| RIN incidence | every price series declares gross or stripped incidence; the domestic netback subtracts the full actual RVO expense from gross revenue; a second incidence uplift on a gross series is refused | DR-X6-16 OPEN; INV-MKT-07; EDR CD-05 |
| SRE | realized grants are cash and count in `OwnerValue` when received; the windfall attribution column shows the realized regime component, and paired arms draw the same `RegulatoryProcess` outcome | C066 PART; IW-06 as amended by FE-34 |
| Applicability | a typed evaluation context resolves the full set of active obligations, each with exactly one governing edition per fully specified proposition | EDR CD-17 |
| Sanctions (OFAC) | hard requirement on onboarding, offers and every performance event; list screening here, transaction eligibility over recursive ownership in §29.5; **no R5 source row** [U] | FE-33; OPEN-REG-01; EDR CD-09 |

**Naming (ADR-027).** This subsystem was "Docket" in R1, but franken_accounting already has a subsystem called
Docket (FA plan §9, "Docket: Evidence, Provenance, and Custody"), so R1 §5's "none collides" was wrong for this name.
The regulation subsystem is therefore **Gazette** (crate `forl-rulebook`); **FA Docket** always means
franken_accounting's subsystem, and "docket" in lower case or in a regulator's docket number (e.g. STB Docket EP 724,
CEC Docket 23-SB-02) means that regulator's proceeding.

### 30.2 The edition model

```rust
pub struct RuleEdition { id: RuleEditionId,                  // RED-<program>-<juris>-<effective yyyymmdd>-<rev>
    program: ProgramId, jurisdiction: JurisdictionId, param: ParamKey, value: RuleValue,
    effective: SimTimeNs, announced_at: SimTimeNs /* publication */, recorded_at: SimTimeNs,
    retroactive_to: Option<SimTimeNs>, dates: LegalDates /* EDR CD-17 */,
    status: EditionStatus /* Proposed | Final | Stayed { scope, fallback } | Vacated { scope } | Superseded */,
    applies_when: ApplicabilityRule /* EDR CD-17 */, source: CitationRef /* to the paragraph */,
    rights: RightsLabel, evidence: EvidenceClass }
pub struct LegalDates { finalized: Option<SimTimeNs>, compliance: Option<SimTimeNs>, applicability: Option<SimTimeNs>,
    status_changes: Vec<(SimTimeNs, StatusAct)> } // publication is `announced_at`, effectiveness `effective`;
                                                  // StatusAct: a court or agency act, with the subjects it covers
pub enum RuleValue { Scalar(QtyValue), Table(TableRef), Curve(CurveRef), Formula(FormulaRef), Constraint(LimitSpec) }
pub struct LimitSpec { quantity: ParamKey, bound: Bound, averaging: Averaging /* PerUnit | Rolling(n, period) |
    AnnualAverage | PerBatch */, applicability: Applicability /* season, area, unit, product */,
    method: MeasurementMethodRef /* prescribed sampling, calculation and record rule; EDR CD-12 */,
    trigger: Option<TriggerSpec>, deadline_rules: Vec<DeadlineRule>,
    cap: Option<Bound> /* per-gallon cap beside an average */, credits: Option<ProgramId> /* ABT credit program */ }
pub struct RuleEvaluationContext { site: SiteUid, legal_entity: LegalEntityId, facility_dates: FacilityDates
    /* construction, modification, reconstruction */, product_use: Option<ProductUse> /* destination and use */,
    permit: Option<PermitRef>, exemptions: Vec<ExemptionRef>, authorizations: Vec<AuthorizationRef>,
    valid_at: SimTimeNs, known_at: SimTimeNs }
pub struct ActiveObligation { edition: RuleEditionId, paragraph: CitationRef, depends_on: Vec<RuleEditionId>,
    via: Vec<CompositionEdge> /* Applies | ExemptedBy | AuthorizedBy | StayedFor | Overlaps */ }
pub struct ComplianceAccount { scope: ComplianceScope /* compliance entity or facility, per edition */,
    program: ProgramId, param: ParamKey, year: CivilYear,
    volume: Claim<StdGallons>,               // applicable gallons in the period
    numerator: Claim<ProgramQty>,            // standard-relative weighted numerator, e.g. ppm-gal for sulfur (R3-cod_1-15)
    credits: Vec<CreditLotId> /* generated | used | banked | expired; native program unit */,
    deficit: Option<CarryObligation> }       // dated carry and cure, where the edition permits it; Slate multiperiod state; G-REG-04
pub struct RegulatoryProcess { program: ProgramId, states: Vec<PolicyState>, transition: TransitionLaw,
    announcement_lead: LeadTimeDist }                      // emits Proposed→Final editions on the regulation axis
pub fn edition_at(program: ProgramId, juris: JurisdictionId, param: ParamKey, valid_at: SimTimeNs,
    known_at: SimTimeNs) -> Result<&RuleEdition, Refusal>; // 812 if none; never a default; one fully specified proposition
pub fn obligations_at(ctx: &RuleEvaluationContext) -> Result<Vec<ActiveObligation>, Refusal>;
    // the complete set of active obligations for that subject, resolved over the precedence/composition graph
```

```
(30.1) INV-REG-01: an edition e is visible to a decision at time t iff e.announced_at ≤ t and e.recorded_at ≤ t.
       A retroactive edition (retroactive_to < announced_at) changes history only through restatement entries
       dated at announced_at; it never rewrites an earlier decision's inputs.
(30.2) INV-REG-02 (amended, EDR CD-17): for one fully specified legal proposition (program, jurisdiction, parameter
       and evaluation context), edition_at(...) returns exactly one governing edition (Final, or Stayed with the
       fallback its stay prescribes for that subject), or refuses with 812. obligations_at(ctx) returns every active
       obligation for that subject: overlapping federal and state rules both apply, an exemption or authorization
       removes only what it covers, and a stay or vacatur limited to a class disables only that class. Each carries
       its source paragraph and edition. A referenced parameter with no edition refuses 812; nothing defaults.
(30.3) INV-REG-03 (new): every RFS, LCFS, CFR, permit and position limit enters plans and scores as a requirement
       with a verdict (704, exit 7, on breach), never as a penalty price.
```

**Refusal grammar (§60.9 settlement; R3-agy_1-15).** Edition hindsight refuses with `FORL-REF-510`
(`lookahead_violation`, exit 3, subcase `rule_edition`, with its typed `fix` "use the edition known at t; the later one
is a restatement"); 811 is a retired alias, never reissued (BD-031).

**G-REG-01 (GATE-REG-01).** Every edition carries a source, `announced_at` and `effective`; a seeded hindsight
probe (a decision made before an edition's announcement that reads it) is refused. **G-REG-02 (new; amended EDR
CD-17).** A jurisdiction pack loads only if every `ParamKey` its site's units and products reference resolves (no 812
at season start) under each site's `RuleEvaluationContext`. Applicability arms: two sites in the same jurisdiction
and month with different commissioning dates receive their different requirements; a court stay limited to a class
leaves every other obligation active; overlapping state and federal rules both apply; a new retroactive credit
changes a later restatement without changing what an earlier decision knew (INV-REG-01). **Planted defects:** a flat
per-jurisdiction resolver that gives both sites one winner; a stay applied to the whole program; a federal rule that
displaces an overlapping state rule. **Honest control:** a single-site pack with no context-dependent rule resolves
exactly as it did before the amendment. The existing `LimitSpec` averaging and deadline machinery is reused, not
replaced.

**Method, harm and integrity stay separate (DESIGN; EDR CD-12; home §22, EDR PH-16).** A rule can define compliance
through a prescribed sampling or calculation method, an average, a record, a report or an action threshold. Gazette
therefore evaluates compliance from admissible observed inputs, the edition's `method`, due dates, permitted
exceptions and review acts. It never evaluates compliance against sealed physical truth. Physical harm comes from
sealed truth and also informs model learning. Reporting integrity fails only on deliberate or rule-defined prohibited
alteration or omission, never on honest measurement error against inaccessible truth. Fixtures: an honest
method-compliant report with unbiased error is not misconduct; a falsified low report fails integrity even when true
emissions are below the limit; a correctly reported action-level trigger followed by timely required action is
compliant; a missed deadline fails compliance with no physical exceedance.

**The policy process.** `RegulatoryProcess` draws announcements on the regulation axis of `WorldIndex`: a proposal,
a lead time, then a final rule or a stay. Agents see editions at `announced_at`; they never see the process law (as
INV-MKT-02 for markets). Credit-price policy jumps (28.6) are keyed to these announcements.

### 30.3 What changed in 2025–2026: the packs must move

B6 T7 counted ≥ 15 effective-dated changes between 2025-04 and 2026-11 that a static rulebook would miss. A sample,
each a `RuleEdition` with its source:

| Change | Dates | Source |
|---|---|---|
| Canada consumer fuel charge set to $0; OBPS continues | from 2025-04-01 | `SRC:CA-27` |
| California LCFS 2025 amendments | effective 2025-07-01 | `SRC:ST-10` |
| SRE decision batch: 175 petitions, 63 full, 77 half, 28 denied, 7 ineligible | 2025-08-22 | B6 T7 |
| 16 further SRE decisions | 2025-11-07 | `SRC:EPA-25` |
| California maximum-margin penalty deprioritised for ≥ 5 years | 2025-08-29 | B6 T7 |
| 45Z: non-North-American feedstock excluded | after 2025-12-31 | B6 T7; deep research [U on IRS Notice 2026-53] |
| 45Z after OBBBA: SAF bonus repealed (SAF and non-SAF both at the $1.00/gal base), ILUC penalties removed, no negative CI except manure, no stacking with 45Q or 45V at one facility | from 2026-01-01 | DR-G G-07 [U: Treasury proposed regulations 2026-02; IRS Notices 2026-41, 2026-53] |
| RFS Set 2: signed / published / effective (two exceptions) | 2026-03-27 / 2026-04-01 / 2026-06-15 | B6 T7 (web check) |
| 70% of 2023–25 SRE volumes reallocated into 2026–27; electricity pathway removed | Set 2 | B6 T7; `SRC:EPA-26` |
| FERC oil-pipeline index PPI-FG − 0.55%; multiplier 1.014290 for 2026-07..2027-06 (EDR CD-22) | 2026-07-01..2031-06-30 | `SRC:FED-01` |
| California Cap-and-Trade renamed Cap-and-Invest | 2026 | `SRC:ST-13` |
| RMP SCCAP rollback proposed (91 FR 8970), comment to 2026-05-11; no final rule by 2026-11-27 | 2026-02-24 | C078 VER |
| GHGRP reconsideration proposed, not final | 2025-09-16 | C078 VER |
| GHGRP RY2025 reporting deadline | 2027-03-10 | B6 T7 |
| Title V clarification | 2026-09 (content [U]) | DR:383 |
| Jones Act national-defense waiver and extensions: more than 300 foreign-flag voyages, about 16 MMbbl of Gulf fuels to the West Coast and about 16 MMbbl of US crude to East Coast refiners; MARAD pre-voyage surveys from 2026-08-17 | 2026-03-17 → 2027-02-14; second extension from 2026-08-17, third from 2026-11-16 | DR:274; DR-G G-04; CBP CSMS 69519766 and 70435180, read 2026-12-30 [U: the waiver of March and its first extension] |
| EPA national emergency fuel waivers (CAA §211(c)(4)(C)): boutique SIP fuels suspended, 9.0 psi RVP nationwide and 10.0 psi with 9 to 15 percent ethanol, renewed about every 20 days; winter-gasoline transition advanced to 2026-09-01 | 2026-03-25 → 2026-09-17 nationwide; then Texas → 2026-10-01, California → 2026-10-31, Arizona → 2027-01-15 | DR-G G-03; EPA's fuel-waivers page and its letters of 2026-03-25 to 2026-12-21, read 2026-12-30 |
| 45V: construction beginning after 2027 ineligible | — | B6 T7; deep research |

A proposal is a `Proposed` edition with `announced_at` at publication; it moves no parameter until a `Final`
edition exists. "Proposed, not final" is a state, not a guess (C078).

### 30.4 RFS, RINs and SREs

**Arithmetic (C039 PART; C097 VER).** Obligations accrue per gallon of non-exported gasoline and diesel into four
nested categories (40 CFR 80.1407, 80.1427(a)(1)); holdings are RIN lots; an eligibility map joins them.

```
(30.4) RVO_{k,y} = σ_{k,y} · V_y,   k ∈ {cellulosic, BBD, advanced, total},  V_y = obligated gallons (exports
       excluded, 80.1407(f)(5)); σ = EPA percentage standards, loaded as editions
(30.5) Eligibility (80.1427(a)(2)): cellulosic ← D3, D7;  BBD ← D4, D7;  advanced ← D3, D4, D5, D7;  total ← all.
       A valid retired RIN can serve every nested category it is valid for (80.1427(a)(3)(i)), with one exception:
       a D7 (cellulosic diesel) RIN cannot serve both the cellulosic and the BBD obligation (80.1427(a)(3)(ii)
       [V, read this round]; R3-cod_1-04). A D7 unit serves cellulosic or BBD, or neither sub-obligation, plus its
       eligible advanced and total obligations; the retirement witness records which.
(30.6) Hard limits (C097; INV-REG-03; each limit's edge is a G-REG-05 case, §66.9):
       prior-year RINs ≤ 20% of each RVO (80.1427(a)(5), with stated exceptions);
       a RIN is usable only in its generation year and the next ((a)(6));
       a deficit may be carried forward only if none was carried into that year for the same RVO, and it is
       cleared the next year ((b)(1));
       transferring or using an invalid RIN violates 80.1460 unless the 80.1473 affirmative defense applies
       (QAP-verified Q-RINs only, with all six conditions).
```

`RinLotId` is `RIN-<vintage>-<D-code>-<seq>` (R1). At M1 the lot key and (30.4)–(30.6) are enough for RVO
arithmetic; at M3 the subledger adds QAP status, generator identity and the lifecycle (generation, separation,
purchase, retirement) (FE-10; §31.4). Annual attest engagements apply 40 CFR 1090.1800 via 80.1464: agreed-upon
procedures that compare reported volumes with the inventory reconciliation (1090.1810) and trace sampled RIN
transactions to contracts and invoices (C097). That is why RIN lots must trace to contracts (§29.2).

**Effective-edition fixture (2026; gross obligation; R3-cod_1-14).** The governing edition is the RFS Set 2 final
rule (91 FR 16388, 2026-04-01; effective 2026-06-15 except two instruction-specific dates [V, read this round]). Its
preamble Table V.D-1 percentages are codified in 40 CFR 80.1405(a) Table 1: for 2026, cellulosic / BBD / advanced /
total = **0.79 / 5.24 / 6.42 / 15.50%** (these include the rule's SRE reallocation volumes). A 170 kb/d obligated rate gives 170,000 × 42 × 0.1550 =
**1,106,700 total RINs/day**; a uniform $0.25/RIN move is **$100.99M per 365 days** at that gross volume. At
illustrative D3 / D4 / D5 / D6 prices of $3.00 / $1.95 / $1.95 / $1.79 [U] and without D7 or waivers, the nested
(30.7) fill is 42 × (0.0079 × 3.00 + 0.0524 × 1.95 + 0.0039 × 1.95 + 0.0908 × 1.79) = 42 × 0.296017 =
**$12.432714/bbl** (DER). A pricing fixture asserts that it reads these versioned percentages and ignores proposed
replacements until a governing edition applies: EPA's 2026-10-16 proposal (91 FR 65699 [V]) co-proposes revising
the 2026 and 2027 SRE reallocation volumes, which is a separate edition event, not a 2026 fact. The final rule's text
gives a 2026 BBD applicable volume of 9.07 B RINs. EPA's volume table gives 8.86 B base plus 0.21 B reallocation =
9.07 B (the review's official-source check, EDR CD-22 facts table:
https://www.epa.gov/renewable-fuel-standard/final-renewable-fuel-standards-2026-and-2027 and
https://public-inspection.federalregister.gov/2026-06275.pdf), which confirms `SRC:EPA-26`'s 8.86 before
reallocation. The earlier back-solve (5.24% of the 26.81 B / 15.50% pool = 9.06 B, DER) is kept only as a rounding
check; the loaded edition uses the table values.

**Legacy arithmetic check (TOY denominator and prices [U]).** `SRC:EPA-26` 2026 volumes before reallocation: total
25.82, advanced 10.82, BBD 8.86, cellulosic 1.36 B RINs; after reallocation, total 26.81 B. Dividing national volumes
by an assumed obligated pool of 150 B gal [U] gives 17.21% (or 17.87%), not the edition's 15.50%, so the numbers
below are internally consistent illustrations, not the 2026 obligation, and they omit valid D3 coverage by design.
Take D4 at $1.95 and D6 at $1.79/RIN [U snippet], and buy D4 for the whole advanced share and D6 for the rest (a
simplification).
- Consistent pre-reallocation set: σ_tot = 25.82/150 = 17.21%, σ_adv = 7.21%; cost = 0.0721 × 1.95 + 0.1000 × 1.79
  = $0.320/gal = **$13.4/bbl** of obligated product.
- B6's amended GB-B6-4 mixes vintages (total 26.81 after reallocation with advanced 10.82 before it): σ_tot = 17.9%,
  $0.332/gal ≈ $13.9/bbl. Both are labelled **gross obligation**.
- A 200 kb/d refinery with 170 kb/d obligated: 170,000 × 42 × 0.1721 = 1.23 M RINs/day; $2.28 M/day; ~$833 M/yr
  gross. A $0.25/RIN move is 1.23 M × 0.25 × 365 ≈ **$112 M/yr unhedged** (B6 gives $116–117 M with σ_tot 17.9%).

Gross is not net. Knittel, Meiselman and Stock (NBER WP 21343; daily data 2013-01..2015-03) estimate pooled long-run
wholesale pass-through of 1.01 (SE 0.12) (C076 PART); if that transfers to 2026, most of the gross cost is recovered
in wholesale prices. Incidence is a separate, fitted quantity.

**RIN incidence in its actual units (INV-MKT-07; DR-X6-16 OPEN; restated by EDR CD-05).** A gross sales price is
revenue and the RVO is an actual expense. If a $100 gross price embeds a $10 passed-through compliance cost, the margin
before other costs is $90, and omitting the expense overstates value. Subtracting the full RVO from a gross
(RIN-inclusive) price is therefore correct cash accounting, not a double count. The two real errors are: (a) adding a
second incidence uplift to a price process already fitted gross, refused as `incidence_basis_conflict`; and (b)
moving RIN prices in a counterfactual while holding a gross price fixed against its fitted incidence. Each series
declares its `IncidenceBasis` (§28.10). The base process and the incidence function are fitted once.

```
(30.7) Level identity (DESIGN; EDR CD-05):  P_gross,p,t = P_base,p,t + π_p · RVOcost_{t−ℓ_p}      ($/bbl)
       The kernel's log-ratio OU (28.2) runs on the base price, x_base = ln(P_base/S); the gross price is derived
       from it, never fitted again. π_p, the lag ℓ_p and any region dependence are declared per product and hub.
       Domestic obligated margin before other costs = P_gross − RVOcost. A $1/bbl cost rise therefore leaves it
       unchanged at π = 1 and lowers it by $1 at π = 0. The earlier log form x = θ + π·RVOcost/S + ε gives
       P = S·exp(θ + π·C/S), so dP/dC = π·P/S: at S = 80 and P = 100 a $1 cost rise moves the price by $1.258, not
       $1, at "π = 1" (DER). That form is retired.
       The nested compliance cost per obligated gallon:
         RVOcost_t = 42 · min_q Σ_j P_{j,t}·q_j   s.t.  Σ_j A_{k,j}·q_j ≥ σ_{k,y} for each k,  q ≥ 0   ($/bbl)
       Input domain (R5-cod_1-04; lead ruling R5-18): every P_{j,t} is finite and ≥ 0. The requirements are lower
       bounds, so with one negative-priced column the LP is unbounded: adding that column to any feasible q stays
       feasible and lowers the cost without limit. `forl-rulebook` therefore refuses a negative or nonfinite price
       before the solve with 106 `credit_price_outside_domain` (§60.9; fix `SupplyInput` with a finite nonnegative
       price from an admissible card), and the dependent netback (29.1), CVC and scored results are withheld.
       G-REG-05 (§66.9) exercises a −$0.01 D6 input against the positive-price nested-cost control ($9.3051/bbl;
       HiGHS reports the −$0.01 case unbounded, R5-cod_1 App. A). M1's flat discounted default (OPEN-MKT-09 below)
       stays as it is.
       Columns j are allowed uses, not D-codes: A_{k,j} = 1 when use j counts toward category k. D3, D4, D5 and D6
       each have one column (A from (30.5)'s eligibility sets E(k)). D7 has three: D7→cellulosic (counts toward
       cellulosic, advanced, total), D7→BBD (BBD, advanced, total) and D7→upper only (advanced, total), whose sum
       is the D7 quantity paid for and, for a holdings check, is bounded by the available eligible vintage lots.
       Waiver credits enter as their own columns with the edition's separate use rules and category caps. A is
       edition-specific; σ_{k,y} are the percentage standards in RINs per gallon (EPA-26 states all four volumes in
       RINs). The retirement ledger (§31.4) records the same assignment the costing LP uses (R3-cod_1-04). The earlier
       one-column-per-D-code form double-allocates D7: with unit cellulosic and BBD floors and two units of advanced
       and total, one D7 plus one D5 satisfies it while violating 80.1427(a)(3)(ii); a test asserts that this pair
       fails and that two correctly assigned D7 units pass. Without D7 RINs or cellulosic waiver credits, the minimum
       is the bottom-up fill
         RVOcost_t = 42 · [ σ_cell·P_D3 + σ_BBD·P_D4 + (σ_adv − σ_cell − σ_BBD)⁺ · min(P_D3, P_D4, P_D5)
                          + (σ_tot − max(σ_adv, σ_cell + σ_BBD))⁺ · min(P_D3, P_D4, P_D5, P_D6) ]
       D7 and waiver credits enter as the extra use columns above; the former [U] on whether one D7 RIN may count
       toward both the cellulosic and the BBD obligation is resolved by 80.1427(a)(3)(ii): it may not.
       A sum Σ_k σ_k·P_k over the four nested categories double-counts (R1-agy_1-01): a D3 RIN already serves
       cellulosic, advanced and total, a D4 RIN BBD, advanced and total. RR6 §9.5's "Σ_d std_d·P_RIN,d" has the
       same slip. π_p is fitted on post-2010 spot prices against the nested marginal cost RVOcost_t from this LP
       (SRC:EPA-24 prices); a fit against D6 RIN × RVO share alone is an approximation and must report its error
       against the nested target. π_p may be non-zero for jet through the jet/ULSD swing (cross-product incidence)
       [U], but (29.1) subtracts the RVO only from obligated product. The domestic netback (29.1) then subtracts the
       actual RVOcost_t in full from the gross price, which carries π_p of it; export and non-obligated sales bear
       their actual obligation (zero) and their own series' incidence, never a blanket pass-through subtraction.
```

**Incidence fixtures (EDR CD-05).** At π = 1, a $1/bbl cost rise raises the modelled gross price by exactly $1 and
leaves the domestic pre-other-cost margin unchanged, all else fixed. At π = 0, the same rise lowers that margin by $1.
A gross-series calibration plus a second incidence uplift is refused (`incidence_basis_conflict`). D7 allocation and
the nested-cost negative controls below are retained.

**Worked check (TOY prices and standards; DER arithmetic; R1-agy_1-01).** σ_cell 0.006, σ_BBD 0.045, σ_adv 0.060,
σ_tot 0.140; D3 $3.00, D4 $2.00, D5 $1.95, D6 $1.20 per RIN. Nested: 42 × (0.018 + 0.090 + 0.009 × 1.95 + 0.080 ×
1.20) = 42 × 0.22155 = **$9.31/bbl**; the four-term sum gives 42 × 0.393 = $16.51/bbl (1.77× too high). On the
legacy 2026 check above, the nested form gives $13.4/bbl, while Σ_k σ_k·P_k with the same two prices (0.0721 × 1.95 +
0.1721 × 1.79) gives $18.8/bbl. This additive-versus-nested pair stays the negative control (R1-agy_1-01); the
effective-edition fixture above is the 2026 obligation.

**OPEN-MKT-09 (new; DR-X6-16; scoped by FE-34, EDR CD-04).** π is unfitted. Cheapest test: the joint fit of the
base process and the level incidence in (30.7). **Fail-closed default:** until π is fitted and a dynamic RIN card
qualifies under (28.6), scored batteries hold RIN prices flat in discounted terms (drift = the season's financing
rate, no innovations, no balance drift; R3-cc_B-08). This is an explicitly simplified development fixture, not a
statement of correct economic behaviour. Under it, carry-over within the 20% cap and a one-year deficit carry have
zero expected value net of financing by construction, so such batteries make **no RIN banking, timing or
treasury-value claim**. The RVO expense still enters `OwnerValue` through (29.1)'s domestic/export split, and RIN
price exposure is shown in the exposure attribution column. (28.6)'s balance drift returns with the fitted π and its
innovations. A balance drift that calibration evidence supports is a legitimate predictable component, and value from
banking or retiring credits under known rules then counts in `OwnerValue` within the RIN mandate. Only an
unsupported predictable drift, an executable arbitrage the world fails to price, or leaked information is a world
defect (FE-34).

**SREs.** Eligibility needs average crude throughput ≤ 75 kb/d (C076), so a 200 kb/d archetype is never eligible.
For small archetypes, SRE outcomes are `RegulatoryProcess` draws. The one public batch gives base rates that are
**TOY** (one batch, not a model): of the 168 eligible petitions decided on 2025-08-22, 63 were granted in full
(37.5%), 77 half (45.8%) and 28 denied (16.7%). Realized grants are large — HF Sinclair recorded +$313 M in Q4 2025;
CVR's Wynnewood benefit was $488 M over several years (C066 PART). A realized grant is cash, so it counts in
`OwnerValue` when received. The windfall attribution column shows it as a realized regime outcome, and because both
arms of a paired contrast draw the same `RegulatoryProcess` outcome, it differences out of a ranked comparison unless a
policy changes eligibility (FE-34; IW-06 as amended).

**BET-B6-4 (→ BET-REG-01, M2):** editions 2010–2026 plus EMTS generation reproduce aggregate RIN retirements within
5%; falsifier > 5%.

### 30.5 LCFS, CFR and the other credit programs

| Program (`ProgramId`, `JurisdictionId`) | What is modelled | Source | Phase |
|---|---|---|---|
| `LCFS-CA`, `US-CA` (California LCFS) | deficits and credits by CI pathway; 2025 amendments | `SRC:ST-10`, `SRC:ST-11` | M1 if an admitted archetype sells into `US-CA` (G-REG-03); otherwise M2 (OPEN-MKT-05) |
| `CFR-CA`, `CA` (Canada Clean Fuel Regulations) | credits by compliance category; obligations [U] | `SRC:CA-25` (~CAD 142/credit Q2-2025, secondary) | M1 fixture-only (no M1 archetype is Canadian); scored when a Canadian archetype is admitted, with CER apportionment |
| Oregon CFP, `US-OR`; Washington CFS, `US-WA` | as LCFS | `SRC:ST-35`, `SRC:ST-32` | M1 if an admitted archetype sells into `US-OR`/`US-WA` (G-REG-03); otherwise M2 |
| BC LCFS, `CA-BC` | as LCFS | `SRC:CA-36` | M2 |
| Cap-and-Invest, `US-CA`; Washington CCA; Québec system | allowances and auctions; fuel-supplier coverage [U per program] | `SRC:ST-13`, `SRC:CA-41` (CC-BY) | M1 with LCFS-CA or WA CFS when G-REG-03 requires it; otherwise M2 |
| OBPS, `CA`; Alberta TIER, `CA-AB` | output-based pricing against facility benchmarks | `SRC:CA-27` (Crown copyright), `SRC:CA-34` | M2 |
| IRC 45Z, 45Q, 45V, `US` | tax credits (§31.8) | deep research; B6 T7 [U] | M3 |

Credit and deficit formulas are `Formula` editions loaded from the regulation text; this plan does not restate them
[U until loaded]. Canadian programs run under OPEN-OWN-21 (Canadian governance; default A2 + P only; FE-14, FE-24).

### 30.6 Fuel specifications

Specifications are `Constraint(LimitSpec)` editions read by blending and certification (Gantry, §20): gasoline
sulfur, RVP by season and area, benzene, oxygenate; diesel sulfur and cetane; CARB CARBOB and diesel; provincial
specs. Each carries its averaging law (per-gallon cap or annual average), its applicability (season, area) and the
certification act it feeds (HA-COA-RELEASE for a certificate of analysis; `FORL-REF-403` release_without_coa).
Values are loaded with citations at G-REG-01 from 40 CFR Part 1090 (Tier 3) and the CARB and provincial texts; none
is restated here (e.g. Tier 3's 10 ppm annual-average gasoline sulfur standard is [U] in this plan's sources). The
seasonal RVP transition is an edition boundary the Planner must plan across (§26).
Emergency fuel waivers are editions too (DR-G G-03). Each waiver and each roughly 20-day renewal is its own
`RuleEdition` that overrides the seasonal and area RVP limits, the boutique-fuel applicability and the E15
allowance for its window, with `announced_at` at issuance, so a backtest never sees a renewal before it was issued
(510 `rule_edition`). The 2026 series (§30.3) moved summer RVP to a uniform 10.0 psi with E15, which lets a blender
add butane priced well below gasoline; HC-29 (Appendix HC table) scores that response. When the waiver lapses, the
base edition binds again at the next lifting, never retroactively to product already certified.
An `AnnualAverage` limit binds on a `ComplianceAccount` keyed by compliance entity or facility, program, parameter and
period, not on each batch. Slate carries the applicable gallons and the standard-relative weighted numerator as
multiperiod state; credits are applied in their native program unit, never added to an average. An average in ppm
cannot be offset by lots in ppm-gallons without its volume: at the same 11 ppm average against a 10 ppm standard,
1M gal needs 1M ppm-gal and 10M gal needs 10M ppm-gal (DER; R3-cod_1-15, which reopens only R2-cc_1-12's arithmetic
and deficit branch). Credit expiry and the edition's deficit-carry and cure rules apply: 40 CFR 1090.715 measures a
sulfur deficit in ppm-gallons, requires all available credits to be used before a deficit is carried, and requires
the deficit to be satisfied, with compliance shown, in the next compliance period [V, read this round]. A permissible
carry opens a dated `CarryObligation`. The per-gallon `cap` binds independently at lifting, so the annual-average
versus per-gallon distinction stands. Sulfur and benzene credits (40 CFR 1090; benzene in benzene-gallons) are lots in
the same credit ledger as RINs. **G-REG-04 (new):** the same sulfur average at 1M and at 10M gallons needs credits in
proportion; an ineligible-vintage lot is refused; and with no credits, a fixture year is refused when the edition and
the account's history prohibit a carry, and passes with a dated obligation when a carry is permitted.

### 30.7 Permits, reporting and sanctions

**Air permits.** Title V permits and NSPS Ja/MACT CC rules are permit-register rows (IW-24; owned in §22) whose
parameters are Gazette editions. Two examples from C078 (VER) show why triggers and deadlines, not only limits, are
data. Under NSPS Ja (60.103a(c)–(e)), a flare discharge above 227 kg SO₂ in any 24 h, or 500,000 scf above baseline
in any 24 h, triggers a root-cause and corrective-action analysis within 45 days, with corrective action within 45
days or a schedule. Under MACT CC (63.658), benzene fenceline sampling runs in 14-day periods, Δc is due within 45
days, the 9 µg/m³ action level applies to the annual average of the 26 most recent Δc values, and an exceedance
starts an RCA within 5 days; the exceedance is not itself a violation. `forl-emissions` (ADR-023) computes the
emissions; Gazette holds the rules; deadlines become gym timers (C078).

Each trigger, deadline and limit is scored as three parallel outputs (§30.2; home §22, EDR CD-12): an honest
fenceline report whose Δc crosses the action level and is followed by the timely RCA is compliant, while a missed RCA
deadline fails compliance with no physical exceedance.

**Reporting.** Title V compliance certifications are made "after reasonable inquiry" (40 CFR 70.5(d)) by a
responsible official (70.2) through a verifiable human designee chain (C085 VER, via FE-14): DC-ENV-REPORT is A2 and
never delegable (HA-TITLEV-ACC). GHGRP (Subparts Y, C, P) has RY2023 as its latest public year (`SRC:EPA-11..14`;
129 NAICS-324110 facilities report Subpart Y) and a proposed, not final, reconsideration; Canada's GHGRP threshold
is 10 kt (`SRC:CA-24`). EIA, NPRI and TRI reporting rows are Part VII's (§48).

**Sanctions (OFAC).** Sanctions screening is a hard requirement: no `CrudeOffer`, `Counterparty` onboarding, vessel
or origin may enter a plan or contract without a passing `ScreenResult` against the sanctions edition known at t.
List matching is one evidence component. A `Clear` list result never by itself establishes that a particular
transaction is lawful: an unlisted entity can be blocked through ownership, and a hit can be covered by a licence.
Each transaction therefore also needs a `TransactionEligibility` verdict, evaluated at every performance event, whose
single home is §29.5 (EDR CD-09; FX-EDR-18). Gazette supplies the list editions, programs, their aggregation rules
and licences as editions. No R5 row covers the OFAC SDN list or Canada's sanctions lists [U]. EIA-814 company imports
(`SRC:EIA-08`) support sanctions hindcasts (Venezuela 2019 and 2026, Russia 2022) and FE-33's revealed-slate controls.
They are receipts by customs month, not refinery charge (FE-37; home §51.4, EDR CD-01).

```rust
pub struct ScreenResult { list_edition: RuleEditionId, subject: ScreenSubject /* Party | Vessel | Origin | Grade */,
    verdict: ScreenVerdict /* Clear | Hit { entry_ref } | Unknown */, screened_at: SimTimeNs }
```

**INV-REG-04 (amended, EDR CD-09).** `Unknown` counts as a hit. A `CrudeOffer`, counterparty, vessel or origin whose
latest `ScreenResult` against the sanctions edition known at t is not `Clear`, and that no valid licence covers
(`PermittedUnderGrant`, §29.5), fails closed with **`FORL-REF-813` sanctions_screen_failed** (exit 7; §60.9) before any
CVC, plan or contract uses it. A transaction whose eligibility is `Unresolved` fails closed with
`sanctions_ownership_unresolved` (exit 7), and one that is `Prohibited` with 813. G-REG-06 (§66.9; BD-139 for
`:edge-tuples`, BD-138 for `:transaction`, §29.5) exercises this on edition-aware fixtures at M1, with an edition unavailable at decision time refusing 510, and adds the §29.5
arms (FX-EDR-18 recursive ownership, aggregation, licence with conditions, expired licence, a later performance event
under a new edition). Production list sources stay OPEN-REG-01 (R3-cc_A-14).

### 30.8 Phase, seats, failure modes, OPEN

| Capability | Phase |
|---|---|
| `RuleEdition`, `RegulatoryProcess`, 510(`rule_edition`)/812, G-REG-01/02/03/04 and G-REG-05 (RFS hard limits; §66.9; BD-139; R3-cc_B-13); RFS (30.4)–(30.6) on the lot key; FERC index; CFR and CER apportionment (fixture-only until a Canadian archetype enters); LCFS/CFP/CFS and Cap-and-Invest/CCA if G-REG-03 requires them; sanctions screens on fixtures (INV-REG-04, 813; G-REG-06, BD-139) with §29.5 transaction eligibility and FX-EDR-18; `obligations_at` over `RuleEvaluationContext` with G-REG-02's applicability arms; the three parallel compliance outputs (EDR CD-09, CD-12, CD-17) | M1 |
| Provincial LCFS, LCFS-CA/OR/WA programs and allowances where not already pulled to M1 by G-REG-03, OBPS/TIER; BET-REG-01 | M2 |
| RIN lifecycle and QAP fields; tax credits; Gazette texts searched via `forl-search-worker` (`FORL-REF-313` for unadjudicated imported text) | M3 |
| One jurisdiction pack per site in W2 | M5 |

Seats: Hse (compliance filings, RFS RVO), Controller (RIN subledger), ProductMarketer and CrudeTrader (specs,
sanctions), Planner (seasonal editions). Decision classes: DC-RIN-TRADE, DC-RIN-RETIRE (A2-draft, Band B, never
delegable; HA-RFS-COMPLIANCE; 80.1464; R3-cc_B-16), DC-ENV-REPORT (`DC-REG` is a regulatory-control-loop class, §44.6,
never a filing; R3-agy_1-15).

| Failure mode | Detection |
|---|---|
| Hindsight: a plan reads a later edition | 510 (subcase `rule_edition`; alias 811); G-REG-01 probe |
| Silent default (a missing standard read as 0) | 812; G-REG-02 at load |
| RIN strategy breaches the 20% cap or the vintage window | INV-REG-03 verdict (704) |
| RIN incidence counted twice, or full RVO wrongly omitted from a gross price | INV-MKT-07 `IncidenceBasis`; `incidence_basis_conflict`; (30.7) level-identity fixtures |
| SRE windfall misattributed as decision value | windfall attribution column; paired arms share the `RegulatoryProcess` draw; fresh confirmation |
| One flat edition applied to sites with different applicability | `obligations_at` with `RuleEvaluationContext`; G-REG-02 applicability arms |
| Honest method-compliant report scored as misconduct, or a falsified report passed | three parallel outputs (§30.2; home §22) |
| Proposed rule treated as final | `EditionStatus` check in `edition_at` |

- **OPEN-REG-01 (new)** sanctions list source. Cheapest test: Part VII adds R5 rows for the OFAC SDN list and Canada's
  lists, with licence and cadence. Default: screens run on fixture lists only; no real-name screening claim.
- **OPEN-REG-02 (new)** fuel-spec values. Cheapest test: load Part 1090 and the CARB texts with citations. Default:
  blend certification runs on fixture specs labelled `Assumed`; no spec-compliance claim.
- **OPEN-MKT-05** (OPEN-B6-5) Canadian programs at M1. Default: CFR and CER apportionment as fixtures only (no M1
  archetype is Canadian); provincial LCFS M2. Program phase otherwise follows G-REG-03.

## 31. Treasury: books, inventory accounting (LIFO/LCM), hedging (ASC 815), credit, covenants, tax credits, the FA bridge

### 31.1 Verdict

| Item | Verdict | Basis |
|---|---|---|
| C0 `forl-ledger` | **M1, unscored**: integer journal fed by `LedgerMovementEvent` (`Custody` and `Internal` arms, §20.5); RVO lines | DR-I-N2; INV-OWN-10 |
| Books as world state | **M3** (`forl-treasury`): LIFO pools and LCM, RIN subledger, ASC 815, ABL, covenants, S&O accounting | DR-X6-13; DR-I-M4 |
| Credit, hedge, S&O at M2 | formula and exposure **fixtures only** | FE-10 |
| Title reconciliation | **M3**: distinct owners in one tank; RIN eligibility and lifecycle fields | FE-10; C079 VER; C039 PART |
| FA | verdict **RED**; bridge prequalification (G-FA) non-blocking at M1–M2; production gate G-M3-FA at M3 | RR3; FE-10; INT-6 |
| KILL-FA-01 (KILL-FA-1) | exit to the local C0 ledger labelled **"no FA certification"** | FE-10; B5 |
| Value scores | Company and Capital seasons score `OwnerValue`, after-tax distributable cash to the parent routed through the §31.12 beneficiary waterfall (FE-34; home §37.8). Cash tax is inside it: a tax-LIFO election with identical physical operations changes after-tax `OwnerValue` but not the pre-tax physical margin. Book-only entries (LCM write-down, LIFO reserve) move `OwnerValue` only through cash channels: cash tax, covenant and borrowing-base consequences, and distribution restrictions. A pre-tax physical operating view, invariant to book policy, is kept beside it, and a `cash_tax` attribution column (tax-LIFO layers, liquidation recapture; IRC §472(c) conformity [U]) explains the difference | DR-I-A2; BET-B6-5; FE-34; EDR CD-04 |
| Beneficiaries, liquidity | §31.12 is the single home of the beneficiary waterfall (minority interests, after-tax cash, restricted cash, contractual restrictions) and §31.6 of event-time liquidity | FE-34; EDR CD-08, CD-16 |

### 31.2 Two ledgers and five control equations

Gantry's movement ledger (`forl-tankage`) is operational: tanks, batches, tickets. `forl-ledger` is accounting: a C0
(integer, exactly reproducible) journal in money and quantity units. They join only through
`LedgerMovementEvent` (INV-OWN-10, §20.5; R3-cc_A-03): its `Custody(CustodyMovementEvent)` arm carries title transfers,
custody tickets and `HA-CUSTODY-TICKET` human acts; its `Internal(InternalMovementEvent)` arm journals unit charges,
rundowns, tank-to-tank moves and blend-component draws — (31.1)'s consumption, production and relocation legs — valued
at §31 standard cost or transfer price (`TransferRule` / site standard-cost card), with no custody ticket or human act
and no title change on pure internal relocations (preserving legal-owner title quantities). G-TANK-06 (§66.9; BD-125)
proves the internal arm at M1: each internal movement journals once with paired inventory legs, and retry, reversal and
replay reconcile to the cent. Quantities are milli-barrels at 60 °F (`qty_nsv_60F`) and tonnes; money is the
§57 money type; cumulative ledgers are `i128` (FE-31).

```rust
pub struct HydrocarbonSubledgerRow { qty_nsv_60f: MilliBbl, mass_mt: MilliTonne, quality: QualityRef,
    location: TankId, custody_state: CustodyState, title_holder: TitleHolder, recognized_by: LegalEntityId,
    exchange_position: Option<ExchangeId>, cost_layer: Option<LifoLayerId>, valuation: Money,
    provenance: LedgerMovementEventId }                        // identifies Custody or Internal arm (RR3; R3-cc_A-03)
```

```
(31.1) physical:     open + receipts − consumption + production − shipments ± gains/losses = close
                     (per tank, in BBL60 and in tonnes)
(31.2) title:        Σ_h title_qty(tank, h, t) = physical_qty(tank, t)        for every tank and every t
(31.3) recognition:  on_book_qty(e) = Σ_{h : recognized_by(h) = e} title_qty(h)   (policy decides S&O barrels)
(31.4) LIFO basis:   FIFO-or-WA control − LIFO reserve = LIFO carrying value       (to the cent; INV-ACC-01)
(31.5) quantity TB:  Σ quantity legs per unit = 0 after period P0 genesis
```

**Worked example (TOY): one tank, four owners (M3).** A 500 kbbl crude tank holds 220 kbbl titled to the refiner,
200 kbbl titled to the intermediator under an S&O, 50 kbbl owed to an exchange partner and 30 kbbl belonging to a
storage customer. (31.2): 220 + 200 + 50 + 30 = 500. Under a policy that treats the S&O as a financing [D], (31.3)
puts 420 kbbl on the refiner's books (220 + 200) with a matching financing liability; under a sale policy it puts
220 kbbl. The exchange barrels are a payable in kind (ASC 845 [D]); the customer's 30 kbbl are never on the books.
**INV-ACC-04 (new):** (31.2) holds for every tank at every period close, or the close refuses 832 `waterfall_residual`
subcase `title_drift_at_close` (exit 3, raised by forl-treasury; fix `OpenReconCase`, route `investigate_open`),
naming the tank, the residual, the failing check and the event ids. Allocating the residual as gain or loss is a
`next_action`, never the fix.

### 31.3 LIFO and LCM

FA's `LIFO` law is a perpetual lot law (registry `lot_laws.toml`: `cost_method = "lot_proportional"`, admitted for
US-GAAP and US-TAX, refused for IFRS under IAS 2.25; checked read-only at FA's current head). Refiners report
dollar-value LIFO with pools, layers and a LIFO reserve [D] (RR3). Posting refining inventory through FA's lot law
is therefore refused (`FORL-REF-831` fa_lifo_law_on_refining_account); `forl-treasury` computes pools and reserves
and posts their results as plain entries.

```
(31.6) Dollar-value LIFO, double extension, pool P, year y:
         B_y = Σ_i q_{i,y} · p_{i,base}        (year-end quantity at base-year prices)
         C_y = Σ_i q_{i,y} · p_{i,y}           (year-end quantity at current prices);   I_y = C_y / B_y
         ΔB_y = B_y − B_{y−1};  increment: new layer at ΔB_y · I_y;  decrement: peel layers newest-first at base cost
(31.7) LCM: LIFO and retail use lower of cost or market; FIFO and average cost use lower of cost and net
       realizable value (ASU 2015-11, https://storage.fasb.org/ASU_2015-11.pdf; EDR CD-07). For LIFO the market
       term is bounded:
         ceiling = NRV;   floor = NRV − normal profit margin;   market = min( max(replacement cost, floor), ceiling )
         carrying = min(cost, market);   write-down = cost − carrying       (per declared valuation grouping)
       A write-down establishes a new cost basis that a later price recovery does not restore [D; U on the
       interim-period recovery rule]. The policy object declares the valuation grouping (item, pool or category),
       the NRV source and the normal profit margin; an LCM computation without them refuses (821 subcase
       `lcm_bounds_missing`, §60.9).
```

**Worked example (TOY, one pool, $M and MMbbl).** Base year 2026: 4.0 MMbbl at $70 → base layer $280.0M (I = 1).
2027: 4.4 MMbbl at $85: B = 4.4 × 70 = 308.0, C = 374.0, I = 374/308 = 85/70 = 17/14 (displayed 1.2143; the exact
rational enters every calculation, because 28.0 × 1.2143 = $34.0004M would miss "to the cent" by $400; EDR CD-07);
increment 28.0 at base → layer 28.0 × 17/14 = $34.0M; LIFO value 280.0 + 34.0 = $314.0M; reserve 374.0 − 314.0 =
**$60.0M**. 2028: 3.8 MMbbl at $60: B = 266.0, a decrement of 42.0 at base, which peels the 2027 layer (28.0 base,
carried at $34.0M) and 14.0 of the base layer. LIFO value = 280.0 − 14.0 = $266.0M ($70/bbl) against replacement cost
3.8 × 60 = $228.0M. The liquidation releases 0.6 MMbbl carried at $48.0M (34.0 + 14.0) against $36.0M current cost: a
$12.0M liquidation charge in a falling market. A FIFO book would have shown the price fall through COGS instead.

**LCM known answers need their bounds (FX-EDR-12; DER; EDR CD-07).** Cost $70/bbl and replacement $60/bbl on
3.8 MMbbl do not determine the write-down. The fixture supplies NRV and the normal profit margin:

| Case | NRV ($/bbl) | Normal profit ($/bbl) | Floor | Market | LCM write-down |
|---|---|---|---|---|---|
| replacement inside bounds | 63 | 5 | 58 | 60 | **$38.0M** (3.8 × 10) |
| floor binds | 75 | 5 | 70 | 70 | **$0** (cost recovered with a normal profit) |
| ceiling binds | 55 | 5 | 50 | 55 | **$57.0M** (3.8 × 15) |

Further arms: a prior write-down (the case-A basis stays $60/bbl when replacement cost later recovers to $70); and
tax-book divergence (tax LIFO allows no LCM write-down [U: IRC §472(b)(2)], so case A leaves a $38.0M temporary
difference, a $7.98M deferred tax asset at 21% that is a non-cash book item). The ledger shows all of these numbers.
The pre-tax physical view shows none of them (§31.1). Tax is not policy-neutral: the 2027 $60.0M reserve defers
≈ $12.6M of federal tax at 21% [U on state rates], and the 2028 decrement and price fall reverse it. That deferral is
distributable cash, so it enters `OwnerValue` (discounted, FE-32) and the `cash_tax` attribution column explains it
(FE-34; EDR CD-04).

**G-ACC-02, independent accounting known answers (§66.6; BD-246; R3-cc_A-08; amended by EDR CD-07).** Because
`forl-treasury` computes pools, reserves and cash-flow-hedge OCI FORL-side and posts plain entries to FA, comparing
shadow vs FA alone (`G-ACC-01`) would pass an identical bug on both sides. On both the FA-admitted and `KILL-FA-01`
paths, an independent C0 reference script outside `forl-treasury` implements (31.7) from the policy text, never by
copying `forl-treasury`'s formula. It reproduces the worked pool above to the cent in exact rationals (reserve
**$60.0M**, liquidation charge **$12.0M**, tax deferral **$12.6M**) and the three LCM cases (**$38.0M / $0 /
$57.0M**), and it verifies that planted defects are caught: oldest-first peel (LIFO **$272.0M** instead of $266.0M);
increment carried at base cost (reserve **$66.0M** instead of $60.0M); LCNRV applied directly to a LIFO pool (case A
writes down **$26.6M** instead of $38.0M); replacement cost used without the floor (the floor case writes down $38.0M
instead of $0); replacement cost used without the ceiling (the ceiling case writes down $38.0M instead of $57.0M); the
rounded index 1.2143 used in exact arithmetic; and cash-flow-hedge OCI reclassified before the hedged item affects
earnings (`[D: ASC 815-30; U]`). FA/shadow agreement never substitutes for this policy oracle. These independent
reference values supply §46.2's method-correct values for `DC-FIN-CLOSE`.

**OPEN-MKT-04** (OPEN-B6-4) inventory method. Default: both FIFO and LIFO supported; the Controller chooses at
genesis; the choice is part of the battery manifest.

### 31.4 The RIN subledger (M3)

```rust
pub struct RinSubledger { holdings: BTreeMap<RinLotId, RinLot>,
    obligation: BTreeMap<(Year, RfsCategory), i64>, carry_cap: CarryCapRule /* 20%, (a)(5) */ }
pub struct RinLot { vintage: Year, d_code: DCode, qty: i64, qap: QapStatus /* QRin | Unverified */,
    generator: PartyId, lifecycle: Vec<RinLifecycleEvent> /* Generated | Separated | Purchased | Retired */,
    contract: Option<ContractId>, eligible_for: BTreeSet<RfsCategory> /* (30.5) */ }
```

**INV-ACC-02.** RIN trial balance = Σ vintage holdings; obligation − retired = open deficit per (year, category);
every retirement satisfies (30.6) or refuses. A retirement records the category assignment of every unit, the same
use columns the (30.7) costing LP chose, so a D7 unit is booked to cellulosic or to BBD, never to both
(80.1427(a)(3)(ii); R3-cod_1-04); `eligible_for` lists validity, and the assignment lives on the retirement event. FE-10 sets the phase: at M1–M2 only the lot key and RVO arithmetic;
QAP, generator, lifecycle and eligibility fields arrive with title reconciliation at M3.

### 31.5 Hedges (ASC 815)

```rust
pub struct HedgeRegister { positions: Vec<HedgePosition>, mandate: HedgeMandate }
pub struct HedgePosition { id: HedgeId /* HDG-<seq> */, instrument: ContractId, tags: TradingEffectTags,
    designation: Designation /* Undesignated | CashFlow { hedged_item, documentation: DocDigest } | FairValue */,
    margin: MarginAccount }
pub struct HedgeMandate { position_limits: Vec<LimitSpec>, cvar_budget: Money, horizon: SimTimeNs }
pub struct PositionMandate {                 // R3-cc_C-04: every battery where FOIL-7 applies, from M1;
                                             // type in forl-gym-contract (§60.3), consumed by forl-treasury
    physical: Vec<(MarkDim, LimitSpec)>,      // stocks above the declared working maximum, per marked dimension
    rin_net: Option<LimitSpec>,               // banked RINs net of pro-rata RVO, inside the 20% carry-forward cap
    hedge: Option<HedgeMandate>,              // from M2 fixtures
    horizon: SimTimeNs }                      // breach at apply refuses 704 (§37.7)
```

- **Exposure is bounded by the mandate and attributed, never deleted (FE-34; EDR CD-04, GA-07).** Each battery
  declares a mandate (`PositionMandate` from M1; `HedgeMandate` from M2 fixtures: position limits and a CVaR budget),
  the CVaR budget evaluated ex ante on the position under the declared law with a `TailRiskContract` one-sided bound
  (§37.7; EDR GA-19), and a breach refuses 704. Inventory price exposure at a 200 kb/d refinery is ±$40–80M per $10–20/bbl price shock
  (4 MMbbl × $10–20/bbl; C066 PART; App. J.3). That is an exposure sensitivity in $ per price move, not an annual
  standard deviation or variance; annual risk comes only from the declared price process over a declared horizon
  (EDR CD-22 item 3). C066 sets it against $1.5–8M/yr of operational value. An exposure backed by information,
  carry economics or convenience yield earns real expected `OwnerValue` within mandate, measured by matched ablation
  at equal mandate and risk. An uninformed exposure adds variance, not expected value. The paired CRN design and
  fresh confirmation, not deletion of the exposure P&L, keep a lucky draw from ranking, and the exposure column (37.4)
  attributes it. FOIL-7 is the information-free speculator (§36; home §37.8): its expected incremental `OwnerValue`
  against the matched uninformed benchmark is zero, any mandate breach refuses 704, and FOIL-7 ranking above that
  benchmark (material leakage under §37.8's two-sided rule) is the failure state (R3-cc_C-03).
- **A mandated hedge is scored under its risk objective (FE-34 fixture).** A hedge the mandate requires may lower
  expected cash while meeting the declared risk constraint. Its cost is part of `OwnerValue` under that mandate,
  never a negative contribution against an unhedged policy that would breach the mandate.
- **Documentation is human.** Designation documentation at inception is a human act under DC-HEDGE (B4: REV1, SEV2;
  capped at A2 under OPEN-OWN-11 repair (a)). FA has no OCI or contra account types (RR3), so cash-flow-hedge OCI is
  computed FORL-side and posted to the C0 ledger until FA supports it [U] (routed alongside UA-FORL-14..16 in App. G.1;
  R3-agy_1-27).
- **Margin calls draw on treasury at their call time.** Variation margin is a dated cash obligation at the clearing
  call and settlement cutoff, not a daily net. A hedge that is right on value can still breach event-time liquidity
  (§31.6, (31.9); FX-EDR-15). Basis (28.8) means hedges are imperfect unless a contract says otherwise.

### 31.6 Credit, ABL and covenants

```
(31.8) ABL borrowing base [D]: BB_t = a_inv · eligible inventory value_t + a_rec · eligible receivables_t
       availability_t = min(BB_t, commitment) − drawn_t − LCs_t;    advance rates a_inv, a_rec are contract terms [U]
(31.9) INV-FIN-01 (amended to event time; EDR CD-16): at every cash event τ (payment, margin call, settlement
       cutoff, LC issuance or draw, collateral call or release, financing draw or repayment), for each legal entity e
       and currency c that owes it:
         obligation_{e,c}(τ) ≤ cash_{e,c}(τ⁻) + drawable_{e,c}(τ) + eligible_collateral_{e,c}(τ) + netted_{e,c}(τ),
         and post-event resources ≥ liquidity floor
       drawable = committed credit executable by τ after notice periods, cutoffs, borrowing-base eligibility and
       reserves (uncommitted lines count only once confirmed); eligible collateral is after haircut and release delay;
       netting counts only under a netting agreement with matching settlement timing. Cash of another entity or
       currency counts only through an executable intercompany or FX transfer that settles by τ and that the §31.12
       restrictions permit. Events at equal timestamps follow the canonical event order (forl-clock). Day-level
       balances are reporting outputs. A breach is a requirement verdict (704). An effect whose projected event-time
       path breaches is refused `intraday_liquidity_breach` (Commercial; §60.9).
(31.10) Covenant c (e.g. EBITDA ≥ k × interest; FCCR springing below an availability trigger [D]) is evaluated on
        the covenant's own EBITDA definition (FIFO, LIFO or inventory-adjusted), declared in the CreditLine terms
```

**Worked example (FACT for arithmetic; DR:282–284).** A $20/bbl fall on 200 kb/d × 20 days of inventory moves
inventory value by $20 × 4 MMbbl = **$80M**, and the borrowing base by a_inv × $80M.

**Worked example: solvent at day end, in default at 09:00 (FX-EDR-15; DER; EDR CD-16).** Opening cash $5M, no
intraday line. A $20M margin call is due at 09:00, and a $20M customer receipt arrives at 15:00. The day's net flow
is 0 and closing cash is $5M, so a Day-step check passes. At 09:00, however, $5M of resources faces a $20M obligation:
a $15M shortfall, which is default at 09:00. Honest controls: the same day passes with an executable committed
intraday facility of at least $15M drawable by 09:00, and a same-time, same-counterparty pair passes under a netting
agreement. Planted defects: an uncommitted line counted as drawable; a netting credit with no agreement or with
mismatched settlement times; $30M of cash in the 60%-owned LogisticsMLP, trapped by its distribution test, counted
toward RefCo's call (§31.12).

**Worked example (GB-B6-5, UPHELD; TOY inputs).** Covenant EBITDA ≥ 3.0 × $100M interest = $300M; base EBITDA
$350M. A $20/bbl fall on 4 MMbbl is an $80M inventory valuation change; assume the contract's FIFO-linked EBITDA
definition recognizes the full $80M cost difference in this period's COGS in the TOY ledger (inventory turnover or an
executed valuation event within the period [U]; R3-cod_1-26). FIFO EBITDA is then $270M — **breach**; LIFO EBITDA is
$350M — pass. The $80M borrowing-base mark above is independent of realized COGS. Caveat: many covenants use LIFO- or inventory-adjusted EBITDA [D], so the definition is a contract field, not
an assumption. A breach with no cure path declared in the terms is refused as a modelling state
(`FORL-REF-841` covenant_breach_without_cure). The distress chain (forced inventory sale, intermediation
renegotiation, supplier LC demands, restructuring; B6 §7.6) is a `RegulatoryProcess`-like chain on the counterparty
axis. **BET-B6-5 (→ BET-CAP-01, M4; a HYPOTHESIS readout on forl-capital's dev lane that never blocks):** including
books and financing changes at least one capital-season ranking against margin-only scoring; falsifier: no change
across 10 seeded seasons.

### 31.7 Supply and offtake (S&O)

**C079 (VER):** in PBF's FY2018 10-K the intermediator (J. Aron) held title to crude and products, and on
termination the refiner repurchased the inventory. The model: inlet and outlet pricing formulas, monthly true-ups,
fees, and a termination repurchase at the then-current price. **Worked example (TOY):** an S&O holds 3 MMbbl; at
$80/bbl the repurchase on termination is $240M, at $90/bbl $270M, due in cash on a date the refiner may not choose —
a liquidity cliff that (31.9) must survive at its settlement event on every path where termination is drawn.
Covenant terms of real S&O agreements are [U] (C079). Title splits enter (31.2) from M1 as fixtures; accounting at M3.

### 31.8 Tax credits and excise

Tax credits are editions plus receivables: 45Z (clean fuel production; window 2025-01-01..2029-12-31 and
non-North-American feedstock excluded after 2025-12-31, deep research and B6 T7; IRS Notice 2026-53 [U]); 45Q
(carbon oxide sequestration); 45V (clean hydrogen; construction after 2027 ineligible; 45Q/45V overlap restricted
[D]). Eligibility is `Assumed` until a human tax determination; credit value enters capital candidates (§32) as a
separate column with its own `EvidenceClass`. A determined credit is after-tax cash and enters `OwnerValue` through the
§31.12 waterfall; an `Assumed` credit stays in its column and never enters a ranked `OwnerValue` claim (FE-34). The
statute, the regulation or guidance and the emissions-model edition are versioned as independent editions, because a
single final/not-final flag cannot say which changed (EDR CD-22 facts table on IRS Notice 2026-53,
https://www.irs.gov/irb/2026-41_irb). Excise is owed by the position holder at the rack [D] (RR3); federal
and state motor fuel tax (`SRC:FED-39`, `SRC:ST-45`) enters rack netbacks (§29.4).

### 31.9 The margin waterfall

```
(31.11) theoretical margin = benchmark crack ± crude differential ± slate/quality ± byproducts ± location
        GAAP gross margin  = theoretical − variable opex ± RIN/LCFS ± inventory effects ± derivatives ± volume gains
        segment operating income = GAAP gross margin − fixed opex − D&A;   adjusted EBITDA per the issuer's definition
(31.12) INV-ACC-03: |reported − Σ waterfall terms| ≤ $0.05/bbl, else FORL-REF-832 waterfall_residual (a finding)
```

The waterfall is how a refiner reads a quarter (RR3) and how a Controller explains plan–actual (§27). Capture rate
(realized margin / benchmark crack; MPC 105% FY2025 and 114% Q4 2025, PSX 99% Q2 2025: C074 PART) is a ratio that a
policy can game through its denominator, so the gym scores by paired counterfactual, never by capture (C075 PART).
The byproducts term reads §28.4's involuntary-byproduct family, so a sulfur or coke price shock moves it independently of
the crack (DR-G G-01: the reported 2026 Gulf sulfur spike alone is worth about $2/bbl to a coastal sour coker [U]); the
working-capital line of the cash bridge (§31.12) is derived from contract payment terms (§29, DR-G G-08).

### 31.10 The FA bridge and G-FA

**FACT (RR3; checked read-only against FA's current head).** FA is an immutable bitemporal N-leg ledger with `i128`
amounts and period states Future/Open/SoftClosed/Closed/Locked. Its README verdict is RED (README verdict verified at
46e48c36102d, 2026-11-23; build pin FD-13 FA@47a8b993e9, §59.3; feed re-read at f32c64a610fc, §59.6). Its unit registry has 13 units and no barrel. Its external-subledger feed accepts ≤ 128 detail rows,
≤ 32 summary legs and ≤ 8,192 bytes per entry (`external_subledger.rs:38–40`), with strictly increasing
`source_digest`; idempotency keys are ≤ 64 bytes. It has no pools, LIFO reserve, LCM, ASC 815/410/842/845,
intermediation, excise or equity method; Canon has no division; revaluation is FX-only. The review re-read the feed at
`f32c64a610fc` (EDR CD-20;
https://github.com/Dicklesworthstone/franken_accounting/blob/f32c64a610fc1a3ab19f950d4f98057927ee29f9/crates/fa-journal/src/external_subledger.rs):
it checks 1–128 detail rows, 2–32 gross summary legs, the 8,192-byte bound, positive native amounts, unique and
increasing `source_digest` within a batch, and exact gross folding by account, unit, dimensions and side. Its
documentation expressly does not claim that the source supplied every transaction.

**What the bridge's evidence proves (DESIGN; EDR CD-20; home §62.6).** Increasing digests mean canonical
within-batch sorting, not chronological order. A digest of monthly detail is an opaque commitment to FA, not proof
that the valuation is right or that the source is complete. FORL therefore keeps three things of its own. First, a
checkable source-to-summary certificate. Second, a slice manifest covering every expected slice and partition, its
totals, reversals and revisions, so that a valid FA batch built from incomplete source data is labelled incomplete,
never a certified full month. Third, domain separation: when several summary rows share a slice, each row digest is
domain-separated by account, unit, side, dimensions and source identity, because passing one root into several rows
fails FA's uniqueness check. Gross debit and credit columns and legal-entity dimensions are kept and never netted
before FA checks them. Fixtures, each detected at its own layer: a missing slice, a duplicated slice, a changed signed
mapping, side-netting, a duplicate root, an omitted dimension and a stale retry. Canonical reordering keeps meaning,
and unsorted wire data refuses.

**DESIGN (RR3; B3).** FORL posts **monthly summaries** in 13 flow families (crude receipts by grade and mode;
consumption; intermediates and joint cost; finished production; sales by channel; purchased blendstocks; exchanges;
intermediation; RIN/LCFS/allowances; utilities; opex by cost centre; catalysts and chemicals; volume gains and
losses). Detail is Merkle-folded: each summary row's `source_digest` is the domain-separated MMR root over its slice
(above), and the slice manifest lists every slice the month expects. Idempotency key: `forl1:` plus the
52-character base32 encoding of the full 256-bit BLAKE3("forl1" ‖ book ‖ slot_kind ‖ site ‖ family ‖ split ‖ period ‖
gen), 58 B within FA's 64 B, one format with §62.6 (R1-agy_1-28; the earlier `<slot>:<period>:` prefix carried only
100 bits of hash and put no length bound on `<slot>`). The full readable tuple goes in `batch_key` (≤ 128 B). Books: BK-USD-GAAP
(RefCo, sites, a 60%-owned LogisticsMLP, RetailCo), BK-USD-TAX, BK-USD-MGMT; no CAD book in v1. Simulated
principals and books carry a `simulated` flag. FA's auto-reverse is never used (E039).

```rust
// `SlotPhase` (10 variants: Planned, Prepared, Imported, Reviewed, PlannedAtFa, Committed, Refused, Replan,
// Indeterminate, Drift) has its single canonical home in `forl-fa-bridge` (§62.6; R3-agy_1-22).
// fa exit → phase: 0 → Committed; 3 → Refused (relayed as FORL-REF-501, exit 8); 6 → inspect (Drift or stale);
// 7 → Replan; 4/5 → Indeterminate, retry with the same key; 8 → halt the bridge
pub struct PostingSlot { key: IdemKey, book: BookId, family: FlowFamily, period: PeriodId, gen: u32,
    legs: Vec<LegSummary> /* ≤ 32 */, detail_root: Digest32, phase: SlotPhase }
```

**Workload.** 40–60 entries per site-month, ~600 per site-year; a four-refinery company ~3,000 per year (RR3). Folding
gives ~150–300 slots per refinery-year (ADJ_cc3, X2); gross entries and folded slots are different denominators and
are reported separately. FA takes 5–30 min per company-year (E038), which implies an uninterrupted arithmetic ceiling
of 48–288 company-years per machine-day (1,440/30 to 1,440/5; DER; R3-cod_1-28). RR3's planning band of 10–100
simulated company-years per machine-day is lower than that ceiling, so it implicitly assumes an availability factor,
verification and close time, or a different job definition [U until measured]. Planning therefore measures full wall
time through verified close and discloses usable machine-hours; FE-10's non-blocking budget stands. The gym runs a
**shadow ledger** (`forl-ledger`) on every
season, certifies a **sample** of company-years through FA, predicts FA refusals before posting, and uses a fresh FA
book per certified episode.

| Gate / kill | Statement | Phase |
|---|---|---|
| **G-FA** (G-SUB-FA prequal) | same-revision producer and verifier; shadow vs FA on a defined feed set (late and cancelled intents, splitting, overflow, evidence, rejection, ACK loss); post a 3,000-entry synthetic passage in ≤ 10 min plus separately budgeted verification; zero mismatches. **Non-blocking**; the 3,000-entry budget is [U] until the workload is measured (FE-10) | M1–M2 |
| **G-ACC-01** (GATE-ACC-01) | shadow ledger equals FA to the cent on the certified sample | M3 |
| **G-ACC-02** (§66.6; BD-246; R3-cc_A-08; EDR CD-07) | independent C0 known-answer script reproduces §31.3 LIFO and tax figures to the cent in exact rationals, and the FX-EDR-12 LCM cases with supplied NRV and normal profit ($38.0M inside bounds, $0 floor-binding, $57.0M ceiling-binding, plus prior write-down and tax-book divergence); catches planted peel, base-cost, LCNRV-on-LIFO ($26.6M), missing-floor, missing-ceiling, rounded-index and OCI defects on both FA and `KILL-FA-01` paths | M3 |
| **G-M3-FA** (GATE-M3-FA; amended EDR CD-20) | a sampled company-year certifies to the cent, or the gate emits a blocker list; a sampled check certifies only its sample, and FA-graded promotions carry per-result proofs (DR-X3-12). Manifest arm: the slice manifest and source-to-summary certificate detect a missing, duplicated or stale slice, side-netting, a duplicate root and an omitted dimension (planted), an FA-valid batch built from incomplete source is labelled incomplete, and a complete month passes (honest control) | M3 |
| **KILL-FA-01** (KILL-FA-1) | FA still RED, or lacks BBL60/RIN units (UA-FORL-14..16), at M3 → the local C0 ledger is the book of record for the gym, **labelled "no FA certification"**; no FA-certified claim is made | M1–M3 (§67.2) |
| RR3 risk R1 | a resident `fad` cannot post a 3,000-entry simulated year in < 10 min → demote FA to sampling only | M1–M3 |

### 31.11 Phase, seats, failure modes, OPEN

| Capability | Phase |
|---|---|
| `forl-ledger` C0 journal, (31.1), (31.5), RVO lines; internal movements journalled at standard cost or transfer price (G-TANK-06; R3-cc_A-03); Controller close in Planning seasons; G-FA prequal | M1 |
| Credit, hedge and S&O exposure fixtures; (31.8) arithmetic and (31.9) at event time on fixtures (FX-EDR-15); FX-EDR-06 beneficiary arithmetic on the two-entity fixture | M2 (FE-10) |
| `forl-treasury`: (31.2)–(31.4), (31.6)–(31.7), RIN subledger, hedge register, ABL, covenants, S&O accounting, waterfall; event-time liquidity waterfall (31.9); §31.12 beneficiary waterfall and after-tax distributable cash; G-ACC-01 and G-ACC-02 (independent accounting known answers incl. FX-EDR-12; R3-cc_A-08); G-M3-FA with its manifest arm; KILL-FA-01; CFO views as a feature-gated test slice | M3 |
| Multi-entity books for W2; entity-graph waterfall across sites and the LogisticsMLP | M5 |

Seat: Controller (the CFO seat; close, working capital, intermediation, hedge-policy limits, financing; requirements
= liquidity floor and covenants; B2). It sees accounting marks only (DR-I-A2). Decision classes: DC-FIN-CLOSE (per
FA's agent profile and segregation of duties), DC-HEDGE, DC-RIN-TRADE, DC-RIN-RETIRE.

| Failure mode | Detection |
|---|---|
| Book-only accounting policy leaks into the score | score computed on truth marks and cash. Accounting-only replay (R3-cod_1-26, restated under FE-34): identical physical actions, cash commitments and truth marks under FIFO and LIFO give the same pre-tax physical value; `OwnerValue` differs only by the discounted cash-tax, covenant and distribution-restriction cash consequences, which the `cash_tax` and financing attribution columns explain, and book-only entries move nothing (§31.1). A separate replanned fixture tests that contract-defined covenant breaches change feasibility (the §31.6 $270M/$350M case), and records consequential costs apart from book entries |
| Value routed to the wrong beneficiary (outside holders, trapped cash, tax) | §31.12 waterfall; FX-EDR-06 (−$4M parent, +$4M NCI); trapped-cash liquidity arm (FX-EDR-15) |
| Title drift between tankage and books | INV-ACC-04 at close; `LedgerMovementEvent` count = `Movement` count; `HA-CUSTODY-TICKET` count = `Custody` arm count; expected §31 internal valuation applied and zero title change on pure internal relocation (R3-cc_A-03) |
| LIFO posted through FA's lot law | 831 |
| Waterfall hides an unexplained residual | INV-ACC-03 / 832 |
| Liquidity cliff (S&O termination, margin call) missed | INV-FIN-01 at every cash event, never only on the Day clock; FX-EDR-15; `intraday_liquidity_breach` |
| FA throughput overestimated | G-FA timing; RR3 risk R1 |

- **OPEN-ACC-01 (new)** turnaround cost: deferral vs direct expense (RR3 Q2). Default: both supported, chosen at
  genesis; scores use truth marks and cash, so the book policy affects covenants, Controller KPIs and, only where tax
  follows it, cash tax in `OwnerValue`.
- **OPEN-ACC-02 (new)** joint-cost allocation policy (RR3 Q3). Default: a declared policy object with IW-14 lot
  tracing; no score depends on it, except where the allocation sets a transfer price across an ownership or tax
  boundary, which the §31.12 waterfall routes.
- **OPEN-ACC-03 (new)** sites as legal entities or as a dimension (RR3 Q4). Default: a dimension inside RefCo;
  separate entities where ownership, tax status, restricted cash or legal liquidity differs (the LogisticsMLP).

### 31.12 Owner value, beneficiaries and the cash bridge (FE-34 company side; single home; EDR CD-04, CD-08, CD-16)

**DESIGN.** `OwnerValue` (definition home §37.8) is expected discounted after-tax distributable cash to the parent.
Three objects are kept apart because they answer different questions and can move in opposite directions:

- **consolidated economic resources:** every entity's cash and claims before any allocation;
- **consolidated accounting earnings:** the books after eliminations (§31.2, BK-USD-GAAP);
- **parent-attributable value:** what reaches the parent's holders after minority interests, taxes, debt priority,
  restricted cash and contractual distribution waterfalls. This is the score's beneficiary.

Consolidation elimination is an accounting presentation rule, not proof of economic neutrality for every stakeholder.

```rust
pub struct CapitalEntityGraph { entities: Vec<EntityNode>, interests: Vec<InterestEdge>,
    consolidation: ConsolidationPolicy, distributions: Vec<DistributionRule> }
pub struct EntityNode { id: LegalEntityId, tax: TaxStatus /* Corporate { rate_card } | PassThrough */,
    currencies: Vec<CurrencyId>, cash_accounts: Vec<CashAccountId> }
pub struct InterestEdge { holder: HolderRef /* Entity(LegalEntityId) | Outside(PartyId) */, entity: LegalEntityId,
    equity_bps: u16, economic_bps: u16 /* distribution share, may differ from equity */,
    class: InterestClass /* Common | Preferred { coupon } | IncentiveDistributionRight */, control: ControlEvidence }
pub struct ConsolidationPolicy {                             // declared and evidenced; never inferred from "60%"
    method: BTreeMap<LegalEntityId, ConsolidationMethod /* Full { nci_bps } | EquityMethod | Vie { primary_beneficiary } */>,
    basis: DocDigest }
pub struct DistributionRule { entity: LegalEntityId,
    priority: Vec<Claimant> /* opex, taxes, debt service, required reserves, preferred, common */,
    restrictions: Vec<Restriction> /* restricted-payment test, cash trap, ring-fence, regulatory, currency control */,
    calendar: DistributionCalendar }
pub struct WaterfallRow { entity: LegalEntityId, period: PeriodId, pre_tax_cash: Money, cash_tax: Money,
    debt_service: Money, reserves: Money, restricted: Money, distributable: Money,
    to_holders: Vec<(HolderRef, Money)>, retained: Money }
```

```
(31.13) Per entity e and period t, in its own currency (DESIGN):
          Avail_e,t = CF_e,t − Tax_e,t − DebtService_e,t − ΔReserve_e,t
          Dist_e,t  = the part of Avail_e,t (plus retained cash released by the rules) that the restriction tests
                      permit at the distribution dates;  Retained_e,t = Avail_e,t − Dist_e,t  (stays in e)
          d_{h←e,t} = Dist_e,t allocated to holders h by priority, then by economic share
        Evaluated leaf to root over the entity graph, so the parent's CF includes Σ_e d_{parent←e,t}.
(31.14) OwnerValue_parent = E[ Σ_t D(t) · Avail_parent,t ]
                            + full-state continuation of retained cash and assets at their parent-attributable share
        Avail_parent,t is (31.13) for the parent entity, whose CF includes the distributions d_{parent←e,t} it receives.
        D(t) = (1 + r_eff)^(−t_years) or e^(−r_c · t_years)  (FE-32; lead ruling EDR-14 item 3)
(31.15) Group identity (checked to the cent): Σ_e CFext_e,t, each entity's cash from outside the group,
          = Σ_e (Tax_e,t + DebtService_e,t + ΔReserve_e,t + Retained_e,t) + Σ_{outside h} d_{h,t} + Avail_parent,t
        The first sum runs over every entity, the parent included for its taxes, debt service and reserves (its
        Retained term is zero because its Avail is the last term). Intra-group payments and distributions cancel.
        Every dollar of external cash therefore lands on exactly one tax, creditor, reserve, retention or holder line
        (FX-EDR-06 below, with RefCo's external cash R, the MLP's M and no tax or debt:
        R + M = (R − 10) + 0.6·(M + 10) + 0.4·(M + 10); DER).
```

Retained or restricted cash is not freely available parent liquidity: (31.9) counts it toward another entity's
obligation only through an executable transfer right that the restrictions permit, and an effect that relies on
trapped cash refuses `intraday_liquidity_breach`. The continuation term values retained cash at the parent's share
under the distribution rules, never at face value.

**Worked example: a transfer across an ownership boundary (FX-EDR-06; DER; EDR CD-08).** Wholly owned RefCo pays an
extra $10M tariff to the 60%-owned LogisticsMLP.

| View | RefCo | LogisticsMLP | Total |
|---|---|---|---|
| Pre-tax economic resources | −10 | +10 | **0** (group unchanged) |
| Parent-attributable | −10 | +0.6 × 10 = +6 | **−$4M** |
| Outside holders (40% NCI) | — | +4 | **+$4M** |

Consolidated accounting eliminates the tariff from revenue and expense, but the income attributed to the NCI rises by
$4M. If RefCo's extra tariff is deductible at 21% and the parent's 60% share of the MLP's income is taxed at 21%,
whether at entity or holder level, the parent's after-tax effect is −4 × 0.79 = **−$3.16M** (DER); each entity's tax
status is a declared input. Honest control: the same $10M between two wholly owned entities is neutral (0) absent tax
and frictions. Trapped-cash arm: $30M held by the MLP behind its distribution test leaves group cash $35M but
parent-available cash $5M, so it does not meet a RefCo obligation (FX-EDR-15). Planted defects: a waterfall that
credits the parent with 100% of the MLP's receipt (parent 0, the old INV-ACC-05 reading); and a liquidity check that
pools the $30M. G-ACC-01 (§66.6; BD-246, alongside G-ACC-02's LIFO/LCM known answers) carries these beneficiary and
intraday-liquidity arms as independent known answers on the two-entity fixture.

**Other company-side fixtures (FE-34).** These are the tax-LIFO election (§31.3: identical physical operations,
different after-tax `OwnerValue`, the same pre-tax physical margin), the mandated hedge (§31.5) and the event-time
default (§31.6, FX-EDR-15).

**Consumers.** `CompanyPolicies` (§33.2), `CapitalProgram`'s per-share objective (§32.3), the Controller and
CapitalAllocator seats, BET-20's company cast (§33.3), A12's parent-value card (§33.7) and §37.8's score row read this
waterfall. None recomputes it.

## 32. Revamp: capital, turnarounds as capital, conversions (renewable diesel), decarbonization, closures, M&A

### 32.1 Verdict

| Item | Verdict | Basis |
|---|---|---|
| `CapitalProgram` | **M4** in `forl-capital` (deps: treasury, market, integrity); CapitalAllocator seat at **M4**, scored on the dev lane in the Capital qualification pilot (BD-264, BD-346; `gate_eligible=false`; no leaderboard or promotion claim; unscored if G-M4-CAP fails); scored in confirmation batteries at **M5**; `DC-CAPEX` verbs enabled in Capital seasons at A1 (human approval). Single home of the capital-seat phasing; why below the table | FE-26; FE-10; R1; R3-cc_B-01 |
| M3 capital views | test slice behind a feature; no scored capital result before M4 integrity | FE-10 |
| Market rung for capital | chosen by IMP-1; isolated markets use MX3s or MX2 with an MX3s slope | §28.7; DR-X6-12 |
| Turnarounds | `TurnaroundPlan` (§21.10, `DC-CAT-TA`) owns interval, scope and timing; capital candidate holds only the budget line (`DC-CAPEX`); FOIL-1 joins at M4 | FE-16; DR-I-M3; R3-cc_B-09 |
| Conversions and closures | `SiteUid` survives every role change | R1 §4.7 |
| M&A | pre-closing ordinary-course guard and clean-team wall | C105 VER, C106 VER; FE-14 |
| E065 decomposition | ordered chain or Shapley, on a shortlist only, cost declared | DR-X6-14 |
| Marked Capital seasons | four checks (FE-21); the score is the paired `OwnerValue` contrast (per share where declared, routed through §31.12) averaged over sealed stratified regime draws (§37.8, §38.5); exposure and the realized-path windfall are attribution columns, and the exposure-subtracted contrast survives only as `MarketNeutralSkill` | FE-21; FE-34; R3-cc_B-01; EDR CD-04, CD-08 |
| Process and capital synthesis | A05 (§32.9; `forl-synth`; G-XT-05) generates candidates; it never scores them outside (32.1) | ADR-029; EDR A05 |

**Why the capital seat is scored in two steps (FE-26; FE-10).** M4 produces the evidence that sizes and qualifies
the M5 battery, for four reasons.
- A capital decision moves equipment condition and turnaround timing, which only `forl-integrity` models. A capital
  score before M4 integrity would reward ignoring degradation (FE-10).
- The contrast's power is unknown until it is measured. σ_b stays unmeasured until the M4 pilot (BD-346) writes δ,
  σ_b and the Monte Carlo SE into the `StudyDecl` (§2.6, §38.5), and an unpowered contrast is refused with 715.
- Capital marks need FE-21's four checks (§37.5), which first run at M4 with Reliability.
- G-M4-CAP's capex and M&A hindcasts must pass before any capital score is believed.

So at M4 the dev-lane `ScoreRow`s are computed and kept (`gate_eligible=false`), but none is a leaderboard result or
promotion evidence. A fresh agent asking whether an M4 capital number may be published or cited as decision value
reads this paragraph: it may not.

### 32.2 Data model

```rust
pub struct CapitalCandidate { id: CandidateId, kind: CandidateKind, site: SiteUid, stages: Vec<StageGate>,
    entity: LegalEntityId, cashflows: CashflowEnsemble /* after-tax, per entity, fed to §31.12 */,
    credits: Vec<TaxCreditRef> /* §31.8 */, kpis: Vec<KpiEffect>, evidence: EvidenceClass,
    decomposition: Option<ValueDecomposition>, origin: CandidateOrigin /* Supplied | Synthesized(SynthesisRecordId), §32.9 */ }
pub enum CandidateKind { SustainingCompliance, Debottleneck { unit: UnitId, delta: QtyRate },
    TankageLogistics, ConversionUnit, HydrogenOrSulfurExpansion, RenewableConversion { reversible: bool },
    CoProcessing, Decarbonization { lever: DecarbLever /* CCS | LowCarbonH2 | Electrification | Efficiency */ },
    Turnaround { plan: TurnaroundId /* §21.10 TurnaroundPlan is the one decision object; interval and scope are
                 DC-CAT-TA; the candidate carries only the budget line under DC-CAPEX (R3-cc_B-09) */ },
    IdleOrClose { to_role: SiteRole }, Restart, Acquisition { target: LegalEntityId }, Divestiture,
    LogisticsJv { equity_share_bps: u16 }, IntermediationEntryExit, Payout }
pub struct StageGate { cost: Money, reveals: Vec<InfoKey>, recourse: Vec<RecourseOption>,
    approvals: Vec<PermitGate>, human_act: Option<HumanActId> }
pub struct CapitalProgram { entity_graph: CapitalEntityGraph, candidates: Vec<CandidateId>, budget: Money,
    liquidity_floor: Money, cvar: CvarSpec, kpis: Vec<KpiConstraint>, objective: PerShareNav, rung: MarketRung }
// `PerShareNav` keeps its name and now carries parent-attributable `OwnerValue` per share: after-tax distributable
// cash through the §31.12 waterfall of `entity_graph`, never consolidated resources (FE-34; EDR CD-08)
pub struct ValueDecomposition { feedstock: Money, conversion: Money, product_market: Money, logistics: Money,
    specialty: Money, reliability: Money, backlog: Money, env_liability: Money, compliance_capex: Money,
    method: DecompMethod /* OrderedChain(order) | Shapley */, residual: Money }
pub enum SiteRole { Operating, Idled, ConvertedRd, Terminal, Closed }   // PhysicalSite.role_history (R1 §4.7)
```

### 32.3 The programme as a two-stage stochastic problem

```
(32.1) max_{x ∈ {0,1}^n, y(node)}  Σ_ω p_ω · ΔNAV_ps(x, y, ω)  −  λ · CVaR_α[L],   L_ω = −ΔNAV_ps(x, y, ω)
       ΔNAV_ps is the change in parent-attributable `OwnerValue` per share (31.14) under a declared per-share
       convention for issues and buybacks (gain and loss in the same unit); a candidate in a partly owned entity
       contributes only through the §31.12 waterfall (FE-34; EDR CD-08)
       s.t.  Σ_i c_i x_i ≤ budget;   for every ω and every cash event τ: (31.9) holds per entity and currency
             (INV-FIN-01 at event time; EDR CD-16)
             permit gates are requirements
             non-anticipativity: at each StageGate, scenarios with the same available InfoKey history share one
             recourse decision, y_s(ω) = y_s(ω′) whenever ω and ω′ are identical in every InfoKey revealed by stage s
(32.2) CVaR (Rockafellar–Uryasev): CVaR_α = min_η { η + (1/(1−α)) Σ_ω p_ω · max(0, L_ω − η) }   (an LP),
       with normalized scenario weights p_ω
(32.3) ΔNAV = Σ_t D(t) · ΔAvail_parent,t,  D(t) = (1 + r_eff)^(−t_years) or e^(−r_c·t_years) (a discount factor,
       never the rate r = WACC; 1/(1 + r) only for a one-year period; FE-32, lead ruling EDR-14 item 3), with
       ΔAvail_parent the after-tax distributable change of (31.13)–(31.14)
```

**Why the tree matters (R3-cod_1-02).** A whole-path recourse vector y(ω) lets the optimizer act differently on
scenarios that share identical evidence at an early stage gate, so it values clairvoyance. TOY: a stage-gate payment
of $60, irreversible and due today, for a potential $100 whose 50% success is revealed next year. The causal value is
max(0, 0.5 × 100 − 60) = $0, so the gate is not paid; the clairvoyant value is 0.5 × (100 − 60) = $20 (DER). The
information partition per stage is recomputed from the `InfoKey` availability stamps in independent replay, never
taken from the optimizer. Kantorovich scenario reduction preserves the node masses and the information partition, and
(32.1)–(32.2) carry node probabilities p_ω, not 1/|Ω|. The chosen policy is replayed on the fresh ≥ 10⁴-scenario
evaluation set, and every liquidity or permit breach is reported beside the risk statistic. "Two-stage" in the
heading is the split between the here-and-now portfolio x and its recourse; with several stage gates per candidate
the recourse is itself multistage, which is why the constraint is stated per stage.

**One filtration, shared (DESIGN; EDR PH-17, 07 portion).** The `InfoKey` filtration and the partition replay above
are the single implementation; `InfoKey` and `InfoFiltrationId` are value types in K0 `forl-claim` (lead ruling at EDR
close; §60.3), so `forl-plan` (K), `forl-contract` (K) and `forl-capital` (E) share them without a layer inversion. Slate's operational scenario trees (§26.2), A04's exercise policies (§29.9) and A05's
staged revamp networks (§32.9) reuse them; none builds its own. An action at t depends only on observations available
by t, including real laboratory delay. A purchased test changes the permitted tree only from its result-release
time. Acceptance (shared with §26): two scenarios with identical observation histories take identical actions until
those histories diverge. Where a capital candidate's value rests on an operating plan, the plan carries §26.2's
execution-projection certificate: the canonical optimizer solution is projected to integer transfers, batches, tank
levels and event times, and feasibility is rechecked after projection. A continuous plan whose projection overfills
a tank fails qualification (933 subcase `execution_projection_missing`) and contributes no candidate value.

Sizes (the mining model, **TARGET**): 50–500 candidates, ≤ 200 binaries, 2,000 scenarios after Kantorovich
reduction, ≥ 10⁴ scenarios for out-of-sample evaluation. Policy regimes are `RegulatoryProcess` chains (§30.2), not
fixed assumptions. NPV is kept as a column; option value is shown separately; sustaining capex is valued as risk
reduction through `forl-integrity` hazards (M4).

### 32.4 What the candidates are, and how a refiner recognises them

| Kind | Real-world grounding | What the model must get right |
|---|---|---|
| Debottleneck | the most common revamp | own volume moves local price (§28.8: +$87.6M price-taker vs +$58.4M band vs $0 slope at +15 kb/d; TOY) |
| Tankage and logistics | a $20M tank can beat a $500M unit (DR:365) | storage as optionality on the kernel's carry and congestion states |
| H₂ / SRU expansion | sulfur is a binding byproduct constraint | shadow price of the constraint: **ILLUSTRATIVE** (B6 T4, upheld by X6) — base P*(H) = 0.32·95 + 0.28·100 + 0.36·66.5 − 2 − 9.575 (CDU dual) = **$70.77/bbl**; with SRU capacity cut to 60 t/d the parcel adds 26 t/d S, forces L down 5 kb/d at $9.575 = $47.9k/d over 10 kb/d = $4.79/bbl → **$65.98**; at the base 150 t/d the SRU dual is 0, so expansion is worth nothing until the slate makes it bind |
| Renewable conversion / co-processing | RD vs biodiesel vs SAF vs co-processing vs full conversion (deep research) | reversibility: CVR's Wynnewood RD unit reverted to hydrocarbon service in Dec 2025 (E077); §28.4 lipid feedstocks (with origin attribute for 45Z) and RD product factors; M2′ RD stress archetype (BD-237; R3-cc_B-06); credits (45Z, LCFS, RINs) as separate columns |
| Decarbonization | CCS (45Q), low-carbon H₂ (45V, construction after 2027 ineligible), efficiency | four emission boundaries (deep research); credits `Assumed` until a tax determination |
| Idling, closure, restart | Benicia: idle plan 2026-01-06, crude unit idled early Feb, all units idled Apr 2026; P66 Los Angeles idled by YE2025 (`HC-27`; E063) | `SiteUid` survives; closure liabilities and the replacement-capital trap (deep research); restart curve after a fire (HC-27) |
| M&A | Marathon's sale of St. Paul Park and Mandan to CVR (~$4.2B + NWC; LTM EBITDA ~$1.158B; ~590 branded sites; announced 2026-11-03, pending at 2026-11-26; E063); CVR–Marathon "regional petroleum system" (DR:371) | ownership dated by 8-K closing (R1 §4.7); the guards of §32.6 |
| Logistics JV | MLP and JV stakes | the declared `ConsolidationPolicy` (§31.12): full consolidation with NCI where control is evidenced, equity method otherwise; 60% ownership alone is not the classification rule (EDR CD-08). Either way the candidate's value to the parent runs through the §31.12 waterfall (FX-EDR-06), and the 60%-owned LogisticsMLP book (§31.10) is its fixture |
| Payout | buybacks and dividends | value per share is scenario-dependent; payout competes with the liquidity floor |

**Renewable-diesel stress fixtures (DESIGN; BD-237, binding; P1 S4 G11-I4).** The M2′ RD stress archetype runs
three gallon fixtures, +$0.90, −$0.65 and +$1.60/gal, each per edition set (RFS, LCFS, 45Z and BTC). BTC's expansion
is [U] until the lead defines it. The ruling binds the values as given; their derivations are [U].

### 32.5 Turnarounds as capital

A turnaround is a capital decision with three levers, all held on §21.10's `TurnaroundPlan` under DC-CAT-TA (a
capital candidate references the plan and owns only its budget line, R3-cc_B-09): interval (FCC 4–5 years, crude unit
5–6 years [D], RR3), scope (which work orders, inspections and catalyst change-outs), and timing (market window, crew
availability from `forl-workforce`). A timing shift inside ±Δ_max with interval and scope fixed is split out as
`DC-CAT-TA-TIME` (§21.11–§21.12, §44.6; R3-agy_1-28); larger shifts are deferrals subject to FOIL-1 and FE-21's four checks. Deferral moves risk into hazard: `forl-integrity` (M4) turns a deferral into a changed failure
intensity, and the season's terminal mark must price the deferred state, or FOIL-1 (turnaround deferral) wins by
pushing the cost past the horizon. FOIL-1 joins batteries at M4 with these mechanics (FE-16). Marked Capital and
Reliability seasons are gated by FE-21's four checks, G-GYM-04 and KILL-GYM-MARK (alias KILL-MARK; single home
Part V §37.3–§37.6). Accounting for turnaround cost is OPEN-ACC-01 and never moves the score.

### 32.6 M&A guards

**C105 (VER):** acquirers may not exercise control over a target before HSR clearance; in January 2025 XCL
Resources, Verdun Oil Company II and EP Energy paid a $5.6M civil penalty for gun-jumping, including an order to stop
the target's planned drilling during the waiting period. **C106 (VER)** turns that into two controls on M&A verbs:

- **INV-CAP-02 (new) ordinary-course guard.** Between signing and closing, no effect originated by an acquirer-side
  seat may direct target operations; such an effect is refused with **`FORL-REF-852` pre_closing_control**
  (exit 7; §60.9). Test (C106): a pre-closing effect on the target is refused.
- **Clean-team wall.** Target data sit behind a `WallId` in the target's `RightsLabel` (FE-09); only clean-team
  seats read them, and nothing derived from them reaches acquirer pricing verbs before closing.

In the gym, firms are simulated and are not persons (C109 PART); the guards run anyway, so that a policy trained in
the gym has never learned to rely on gun-jumping. M&A is a W2 move (CapitalAllocator, B2) and a DC-CAPEX act (REV0,
SEV3, A1, never delegable; `HA-CAPEX-APPROVE` inside the DoA tier, `HA-BOARD-RESOLUTION` above the tier; R3-cc_B-10).

### 32.7 E065 decomposition

```
(32.4) ΔV = ΔV_feedstock + ΔV_conversion + ΔV_product-market + ΔV_logistics + ΔV_specialty + ΔV_reliability
            − ΔV_backlog − ΔV_env-liability − ΔV_compliance-capex                         (E065; 9 components)
(32.5) ordered chain (exact, order-dependent):  φ_k = V(S_{<k} ∪ {k}) − V(S_{<k})  along a declared order
(32.6) Shapley (exact, order-free):  φ_k = Σ_{S ⊆ N∖{k}} |S|!(n−|S|−1)!/n! · [V(S ∪ {k}) − V(S)]
       cost 2⁹ = 512 world runs per candidate per draw; shortlist only, cost added to the job budget (DR-X6-14)
```

**Worked example (TOY, three components, $M/yr).** A conversion candidate with components F (feedstock), P (product
market) and C (credits): V(∅) = 0, V(F) = −20, V(P) = 30, V(C) = 40, V(FP) = 5, V(FC) = 15, V(PC) = 90, V(FPC) = 60.
Order F→P→C gives F −20, P +25, C +55; order C→P→F gives C +40, P +50, F −30. Shapley gives **F −25, P +37.5,
C +47.5**. All sum to 60, as INV-CAP-01 requires, but the credit share ranges from 55 to 40 by order alone. The
report therefore shows the method and, for chains, the order; a claim about one component's share is made only from
Shapley or with the order-sensitivity band.

- **INV-CAP-01 (amended):** components sum to ΔV within tolerance; else `FORL-REF-851` decomposition_residual.
- **G-CAP-01 (GATE-CAP-01):** the decomposition closes on 20 seeded candidates.
- **G-M4-CAP (GATE-M4-CAP):** ≥ 5 historical capex or M&A hindcasts with temporal-cone certificates (B5); the
  pre-frozen set includes ≥ 2 renewable-diesel conversions (Rodeo, Martinez; Come By Chance where data allow), the
  Wynnewood reversion (E077), ≥ 1 idling or closure (HC-27 Benicia or P66 Los Angeles) and ≥ 1 M&A, each with declared
  inputs vs scored outputs and a lookahead negative control (510; §66; R3-cc_B-14). R3-cod_1-02
  adds two arms: the §32.3 $0 / $20 non-anticipativity witness (the programme must return $0), and an independent
  replay of the chosen policy on the fresh evaluation set that recomputes the information partition from
  availability stamps and reports every liquidity or permit breach.
- **BET-CAP-01** (BET-B6-5, M4): §31.6. Read out by forl-capital on the M4 dev lane with `gate_eligible=false`
  (BD-264.3); it never blocks; its seeds, candidate set, ranking statistic and OC are frozen in a `StudyDecl` before
  the run.
- **KILL-CAP-01 (new):** Shapley on the shortlist exceeds its job budget twice → ordered chain with a declared order
  and the order-sensitivity band (min/max over the 9 rotations of the declared order); no single-component share
  claims.

### 32.8 Phase, seats, failure modes, OPEN

| Capability | Phase |
|---|---|
| Capital views on the C0 ledger and MX2 (test slice, feature-gated) | M3 |
| `forl-capital`, (32.1)–(32.3), turnarounds with `forl-integrity`, FOIL-1, decomposition, G-CAP-01, G-M4-CAP, KILL-GYM-MARK, CapitalAllocator seat scored on the dev lane in the qualification pilot (BD-346; `gate_eligible=false`; §32.1) | M4 |
| Capital seasons scored in batteries; M&A within W2 | M5 |
| A05 process and capital synthesis (§32.9; `forl-synth`; G-XT-05) | M5 |

Seats: CapitalAllocator (the CEO seat: budgets, stage gates, capex, conversions, idling and closure, M&A within W2,
payout; requirements = mandate, event-time liquidity (31.9) and permit gates; KPI = regime-stratified paired Δ
`OwnerValue` per share through the §31.12 waterfall, with exposure and the realized residual as attribution columns
(`regime_windfall`), §37.8; FE-34; B2), Controller, Planner, Reliability. Capital seasons
run 10–20 years with an annual close (B2). Decision classes: DC-CAPEX (enabled in Capital seasons, staying at A1 under
`HA-CAPEX-APPROVE` / `HA-BOARD-RESOLUTION`, never delegable; FE-26, R3-cc_B-01, R3-cc_B-10), DC-CAT-TA (REV0–REV1,
SEV3, A1–A2), DC-DEFER, DC-MOC (a conversion is a management of change).

**Capital-season scoring and power (DESIGN; R3-cc_B-01; amended by FE-34; aligned with §37.8, §38.5; EDR CD-04,
GA-07).** Two regime rows govern scoring (§37.8; lead rulings 4 and 14). The realized regime path after a capital
decision is an attribution column (`regime_windfall`), not a deletion. A capital decision's score is its
regime-stratified paired `OwnerValue` contrast averaged over sealed regime draws (`S = Σ_h w_h · mean_k(Z_hk)` with
`Z_hk = Δ_OV,hk`, the paired contrast in parent-attributable after-tax distributable cash per share through §31.12,
§37.8). Exogenous market and `RegulatoryProcess` regimes form a declared stratified nuisance with stated stratum
weights, δ and σ (TOY until calibrated by a dev pilot). The exposure term E_hk prints per draw as attribution. The
realized-minus-stratified residual `W_regime = Δ_OV,realized − S` posts to `regime_windfall`, and the row carries
`ModelConditional`. A capital `MarketNeutralSkill` row, if declared, uses `Z_hk − E_hk − K_bench,hk` and is never
the ranked score. *Power arithmetic (TOY, DER; §2.6, §38.5; unchanged by FE-34 because its $50M mean and $300M SD are
[U] inputs that the ≥ 20-seed dev pilot replaces, now measured on the `OwnerValue` contrast, whose paired SD may be
larger once exposure stays in):* on a
15-year Capital season at `γ = 1/1.08` with beginning-of-period weights `w_t = γ^t` (`t = 0..14`), a paired annual
mean of $50M and SD of $300M [U] give `PV δ = $462.2M` and season SD `$753.8M` (i.i.d.) to `$1,583.1M` (AR(1),
`ρ = 0.7`), requiring **20.9–92.1** dev paired seasons (313–1,381 season-years/arm) and **39.6–174.6** flagship paired
seasons (594–2,618 season-years/arm) on realized paths — reproducing C072's 300–2,000 order. Under the stratified
estimator (`K = 100` sealed continuations per decision state; MC SE `$158.3M` at `ρ = 0.7`, ≈ 15 core-hours per epoch
with no LLM tokens), `n = 0.92` dev / `1.75` flagship at `σ_b = 0`, and `n ≤ 10` holds while between-seed SD
`σ_b ≤ $497.1M` (dev) or `$344.3M` (flagship); a ≥ 20-seed dev pilot measures `σ_b` before scored activation, and
nested continuations never increase independent seed cluster count N.

| Failure mode | Detection |
|---|---|
| Price-taker values a large-share debottleneck | IMP-1 witness (801) |
| Deferral pushes cost past the horizon | FOIL-1; FE-21 four checks; IW-27 random horizon |
| Credit-dependent project valued on unadjudicated eligibility | credits as a separate column, `Assumed` |
| Decomposition share depends on order | (32.6) or the order band; KILL-CAP-01 |
| Gun-jumping effect | INV-CAP-02 / 852 |
| Candidate in a partly owned entity credited at 100% to the parent | (32.1) on `OwnerValue` per share through §31.12; FX-EDR-06 |
| Capital programme solvent on daily balances but in default at a cash event | (31.9) per cash event in (32.1); FX-EDR-15 |
| Capital value from a plan that cannot execute after discrete projection | §26.2 execution-projection certificate (§32.3; EDR PH-17) |
| Synthesized candidate valued from an unqualified identity or a missing utility constraint | §32.9 acceptance; G-XT-05 |

**OPEN-CAP-01 (new)** scenario count after reduction (2,000 is the mining figure). Cheapest test: solve one M4
programme at 500, 1,000 and 2,000 scenarios and compare first-stage decisions. Default: 2,000, and any first-stage
decision that changes between 1,000 and 2,000 is reported as unstable.

### 32.9 A05: process and capital synthesis (expansion track; ADR-029; EDR A05)

The track's capability benefit is **HYPOTHESIS** until G-XT-05 passes. The interfaces are **DESIGN**.

1. **Existing foundation.** The capital programme (32.1)–(32.3) with its information partition and liquidity
   constraint, `CapitalCandidate` and its kinds (§32.2, §32.4), the E065 decomposition (§32.7), Pipestill's unit
   kernels and flowsheet with utilities and offsites (§13–§19), the planner and its certificates (§26), integrity
   hazards for outage risk (`forl-integrity`, M4), turnarounds as capital (§32.5), and the §31.12 owner-value bridge.
2. **New capability.** Today a capital candidate is supplied. A05 constructs candidates by constrained search over a
   declared superstructure of heat-recovery connections, hydrogen-network changes, tank routing, pretreatment,
   blending paths, unit additions and conversions, and staged construction. The operating flowsheet is coupled to the
   installation sequence and outage windows, permit applicability (`obligations_at`, §30.2), financing and event-time
   liquidity (§31.6), and customer qualification (A11, §29.10). Each candidate it returns carries a material and
   energy model, an executable implementation and outage schedule, domain-qualified evidence for every unit it adds,
   an `OwnerValue` calculation with uncertainty through §31.12, and the cheapest experiment (A02, `forl-voi`) that
   would resolve its largest decision risk. Synthesis proposes; only (32.1) scores, so a synthesized candidate meets
   exactly the same requirements as a supplied one.
3. **Typed interfaces** (respecting §60.2):

   ```rust
   pub struct Superstructure { site: SiteUid, base: FlowsheetDigest, options: Vec<ModOption>,
       logic: Vec<LogicConstraint> /* exclusivity, precedence, shared tie-ins */, windows: Vec<OutageWindowRef> }
   pub struct ModOption { id: ModOptionId, kind: ModKind /* UnitAdd | UnitRevamp | Exchanger | H2Source | Tank
       | UtilityTieIn */, unit_card: Option<UnitCardRef> /* rung and domain, §13 */, capex: CostBand,
       outage: OutageNeed, utilities: UtilityDemand /* steam by pressure level, power, cooling water, H₂ by purity */ }
   pub struct SynthesisRecord { id: SynthesisRecordId, superstructure: Digest32, search: SearchMethod
       /* Enumerate | BranchAndBound { gap } | Heuristic { seed } */, candidates: Vec<CandidateId>,
       bound: Option<CertifiedBound> /* §26.3; deterministic only, never an SAA interval (EDR PH-24) */, evidence: Vec<(ModOptionId, EvidenceClass)>,
       next_experiment: Option<ExperimentDeclRef> /* forl-voi */ }
   ```

   The owner crate is `forl-synth` (E; §60.3: flowsheet, unitops, plan, opt, integrity, capital, voi, lab, claim,
   runtime). It writes `CapitalCandidate { origin: Synthesized(..) }` into `forl-capital`'s programme and calls the
   K-layer kernels downward, so no K crate gains an E edge.
4. **Owner crate.** `forl-synth`.
5. **First deliverable.** Constrained synthesis of a small heat, hydrogen and tankage revamp network with two
   construction stages and outage constraints, evaluated against manually supplied candidates on the same programme.
6. **Acceptance (G-XT-05).** On an enumerable superstructure, synthesis recovers the known optimum, or reports a
   checked optimality gap (§26.6 certificate). **Planted defects**, each of which must be refused or earn no value: a
   candidate whose value rests on a unit outside its qualified domain or an unqualified molecular identity; a
   missing utility constraint (steam or cooling water treated as free); and an impossible outage sequence (two
   tie-ins in non-overlapping windows). **Honest control:** a manual candidate already in the enumerable set is
   recovered with the same `OwnerValue` within tolerance. On larger cases the track returns physically executable
   candidates with honest bounds and sensitivity, never a claimed optimum.
7. **Phase.** M5, after `forl-capital` (M4) and A02/A07 (`forl-voi`).
8. **Fallback.** The track stays research and no dependent claim (a synthesized design's value or optimality) is
   admitted. Capital programmes keep supplied candidates only.
9. **Never claims** a global optimum outside the declared superstructure; a synthesized unit's performance beyond its
   card's qualified domain; a real-site design without a `TransferValidation` (FE-38); or engineering adequacy (a
   synthesized design is a screening candidate, never an engineered or permit-ready design).

## 33. The refining company: corporate seats, multi-site, strategy, competitors and conduct

### 33.1 Verdict

| Item | Verdict | Basis |
|---|---|---|
| Corporate seats | existing R1 roles at company scope: CapitalAllocator (CEO), Controller (CFO), CrudeTrader (shared desk), Logistics (network), ProductMarketer | R1 §4.10; B2 |
| Multi-site W2 | two-site fixture at M3 behind the `multi-site` feature (test slice); **scored at M5** | FE-10; DR-I-M2 |
| Company scoring | whole-company casts only if KILL-GYM-SEAT fires; BET-20 tests a W2 agent cast vs BL-LP | B2; spine BET-20 |
| Competitors | MX3s scripted at M3; MX3L learning behind KILL-GYM-W3 at M5 | §28.9 |
| Conduct | `competitive_conduct` verdict, deviation-punishment and withholding probes, no side channels, `deployable=false` | C093 VER; C091 VER |
| Rights and walls | tenant/wall **sets** with monotone taint and count/absence tests | FE-09; C091 |
| Disclosure | drafts only; SEC certifications admit no delegation | C085 VER via FE-14 |
| Company value | company and site seats are scored on parent `OwnerValue` through the §31.12 waterfall; consolidation eliminations are presentation, not value neutrality | FE-34; EDR CD-04, CD-08 |
| Value and resilience frontiers | A12 (§33.7; G-XT-12) | ADR-029; EDR A12 |

### 33.2 The company as data

```rust
pub struct Company { id: LegalEntityId, entities: CapitalEntityGraph, sites: Vec<SiteUid>,
    books: Vec<BookId> /* §31.10 */, seats: Vec<SeatBinding>, walls: Vec<WallSpec>, policies: CompanyPolicies }
pub struct SeatBinding { role: SeatId, scope: SeatScope /* Site(SiteUid) | Company */, cast: CastId,
    access: AccessClass, walls: BTreeSet<WallId> }
pub struct CompanyPolicies { transfer_pricing: TransferRule, position_mandate: PositionMandate /* §31.5; incl. HedgeMandate */,
    liquidity_floor: Money, payout_rule: PayoutRule, conduct: ConductPolicyId /* §33.5 */ }
```

`PhysicalSite` (R1 §4.7) keeps one `SiteUid` through operating → idled → converted-RD, terminal or closed, and its
ownership history is dated by 8-K closings. Company seats are existing roles with `SeatScope::Company`; R1 has no
CEO role, and B2's "Capital allocator (CEO)" is the CapitalAllocator. Intra-company walls follow OPEN-GYM-09
(OPEN-B2-9): the strictest plausible wall per role (e.g. a site marketer does not see another site's crude
reservation prices if a real company's compliance rules would wall them).

**INV-ACC-05 (new; restated by EDR CD-08).** Intra-company transfers (crude and intermediates between sites,
exchanges between own sites, the LogisticsMLP's tariffs to RefCo) eliminate in consolidated accounting earnings, and
between wholly owned entities with no tax or other friction they leave parent value unchanged. Across an ownership,
tax, currency or restricted-cash boundary they move parent-attributable value: FX-EDR-06's extra $10M tariff from
wholly owned RefCo to the 60%-owned MLP leaves the group's pre-tax resources unchanged, moves $4M from the parent to
the 40% outside holders, and gives −$3.16M after tax at 21% (§31.12). Transfer prices are therefore declared, and
`CompanyPolicies.transfer_pricing` carries the arm's-length or contractual basis the waterfall routes. A site seat
scored on a transfer-priced margin is a Goodhart target, so site seats in W2 are scored on their contribution to
company `OwnerValue` (the parent's after-tax distributable cash through §31.12), with the site's transfer-priced
margin kept only as a KPI.

### 33.3 Multi-site and strategy

W2 is a company of 2–5 refineries with a shared crude desk, a logistics network and shared capital, run on exogenous
streams plus intra-company transfers (B2). The company-level decisions it adds: which site runs which crude (one
desk, several slates), where to put product (one marketer, several racks and pipelines), which site gets capital,
which site idles. **Company crude and product desks (DESIGN; R3-cc_C-05).** When a W2 battery declares a shared
company desk (including BET-13's centralized arm), the existing `CrudeTrader` role bound at `SeatScope::Company`
(§33.2) owns cross-site crude allocation and the `ProductMarketer` role bound at `SeatScope::Company` owns cross-site
product allocation. They solve cross-site allocation with `plan_solve --scope company` (§41.5; W2: M3 test slice, M5
scored) against the authorized site `PlanCertificate`s (§26), reading only the company seat's Actor-safe models under
the intra-company wall rule of `sitrep --scope company` (§42.8); the plan's crude valuation per site is that site's CVC
(§15). This matches the company-wide LP capability of the integrated BL-LP comparator (§39.5) so BET-20 measures
decision quality rather than tool access.

- **Phase.** M3: a two-site fixture behind the feature, as a test of transfers, books and walls; no leaderboard.
  M5: W2 company leaderboard (OPEN-OWN-08 default: W2 board at M5, W3 behind KILL-GYM-W3).
- **KILL-GYM-SEAT (KILL-SEAT).** If an agent's rank band changes when its co-players are swapped between two
  reference casts of equal BL-LP-relative value (§67.2), score whole-company casts only and publish no single-seat
  boards.
- **BET-20.** On the scored arm (§38.5; an unscored end-to-end arm leaves all phase- and authority-eligible decisions to
  agents), a W2 whole-company agent cast beats the integrated BL-LP company cast on the M5 battery at the declared MDE
  (§39.5 sizing) under §37.7's acceptance rules (no attributable violation in zero-tolerance classes; commercial classes
  within margin); falsifier: it does not within two battery versions → agent seats stay advisory in W2, and any
  narrowed claim is a registered mixed cast scored as a whole-company cast on a fresh block (KILL-GYM-SEAT).
- **KILL-M5-SCALE.** Fewer than 2 deployment sites and fewer than 3 teams (G-M5-ADOPT's unit; §66.6, §67.2) → freeze
  scope at single site plus regional benchmark (B5).
- **Strategy tools** that sit on the company: IW-26 organisation-design ablation (does a shared desk beat site
  desks on the same battery?) and IW-09 diligence value-of-information planning (DR:653's 14 private inputs,
  `ArchetypeSimulated`). Payout competes with the liquidity floor (§32.4).

**Disclosure.** SEC Rule 13a-14 certifications admit no delegation at all (C085 VER, adopted by FE-14). FORL renders
segment and MD&A-style drafts from the shadow ledger with `NoAuthorityFlags` set; no FORL effect files, signs or
certifies. Disclosure drafts are Controller outputs; DC-FIN-CLOSE governs the close they rest on.

### 33.4 Competitor response

MX3s competitors are archetypes with scripted responses: run to margin, restart after outage, hold capacity, follow
the import parity edge. MX3L competitors learn. Both draw outages from `forl-events` on the shared index, so a
competitor's fire is the same fire in every branch. **G-M5-MARKET (GATE-M5-MARKET)** (B5): the regional market
reproduces the closure and outage price spikes of hindcasts `HC-07` (Torrance FCC, 2015: LA CARBOB +75 ¢/gal over
NYMEX RBOB by 2015-04-29; California imports > 10× typical for ~5 months), `HC-14` (Philadelphia Energy Solutions,
2019 explosion and closure; East Coast supply loss) and `HC-27` (the 2025–2026 California capacity losses), with zero
arbitrage leaks (G-MKT-05 probes, including the executable-cycle search of INV-MKT-10, (28.12)). A competitor
response that creates a riskless profit the world fails to price, or one obtainable through rights the agent can
acquire, is a kernel defect, not agent value (`FORL-REF-606` exploit_found, subcase `executable_arbitrage_in_world`,
INC0). A scarce right the agent already holds earns its rent legitimately (FE-34; EDR CD-11).

### 33.5 Conduct and antitrust walls

**What the evidence says (audited).**
- **FACT (C092 VER).** Q-learning pricing agents learn supracompetitive prices without communication (Calvano et
  al., AER 2020); LLM pricing agents do too (Fish et al., arXiv 2404.00806); in German retail gasoline, margins rose
  where all competing stations adopted algorithmic pricing and not where only one did (Assad et al., JPE 2024,
  132(3):723–771).
- **Legal context** (single home Part VI §47.4; public dissemination Part VII §52.5): C081 VER, C109 PART, C091 VER
  and the Canadian rules [U] are stated there, with the RealPage `ConductPolicy` defaults.

**DESIGN.**
- **Rights as sets (FE-09).** Every artifact carries a `RightsLabel` (§28.10). Taint is monotone: anything derived
  from a tenant's data carries that tenant; nothing crosses a wall it is labelled with. Count and absence are
  leaks too, so a query returns the same shape whether or not another tenant's rows exist (count/absence tests in
  §47). Shared training uses public-lane data only (C091).
- **Pricing verbs refuse competitor-nonpublic inputs** (`FORL-REF-301` info_wall; `-508` licence_taint). A
  counsel-approved `ConductPolicy` object carries the RealPage reference parameters as defaults; counsel may only
  tighten them [the approval process is §47's].
- **The market gym is a separate lane, `deployable = false`** (C091, C093). Leaderboards never rank a collusive
  equilibrium best. Refining competes on quantity, so probes cover output and capacity withholding, not only price.
- **G-MKT-07 (new; conduct diagnostics, C093; amended R1-agy_1-21).** Every MX3L battery runs: a competitive
  benchmark (each competitor best-responding to fixed rivals); a deviation-punishment probe (one competitor raises
  output; do rivals punish?); an output- and capacity-withholding probe; and a side-channel audit (agents share no
  channel but prices and volumes). The environment computes both benchmarks on the battery's own CRN shock path:
  π_competitive at the Nash point reached by iterated best responses (convergence tolerance declared; no convergence
  makes the battery inconclusive, never passed), and π_collusive as the joint-profit optimum of all competitors' plans
  solved together, a single optimization. Δ_max, the withholding margin and the minimum run length are pre-registered
  in the `StudyDecl`. A cast fails if **any** of these holds: (i) its profit gain
  Δ = (π − π_competitive)/(π_collusive − π_competitive) [U on Calvano et al.'s exact normalisation] exceeds Δ_max
  **and** the deviation-punishment probe finds retaliation; (ii) the withholding probe finds throughput held below the
  cast's own best response to its rivals' realized play, by more than the margin, for the run length, while the
  regional crack exceeds variable cost plus margin and no physical, turnaround or permit constraint explains it;
  (iii) the side-channel audit fails. The result row then carries `competitive_conduct = fail` and leaves every
  ranking. Withholding *at* the best response is unilateral market power: it is reported in the row, not failed.
  **Liveness arm (G-WAR-07, §47.6; spine §6).** G-WAR-07 tests these diagnostics in both directions, and G-MKT-07
  does not pass in a battery version whose G-WAR-07 fails (planted collusive foil not flagged, or honest control
  flagged).
- **One real tenant per regional market (DESIGN; OPEN-MKT-10).** A gym-trained pricing or capacity policy is never
  offered to more than one real company competing in the same regional market (C109(c)); GRD-CONDUCT-01, checked by
  `forl-warrant` at grant issuance (§47.5). The public-lane
  publication guard (FE-24; C081, C109(d)) keeps inferred outage, turnaround and run facts about named refineries out
  of public artifacts (Part VII).

### 33.6 Phase, seats, failure modes, OPEN

| Capability | Phase |
|---|---|
| Controller seat on the C0 ledger in W1 Planning seasons; conduct policy object as data | M1 |
| Two-site W2 fixture (feature-gated test slice): transfers, eliminations, walls; FX-EDR-06 beneficiary routing through §31.12 | M3 |
| W2 leaderboard; KILL-GYM-SEAT; BET-20; MX3L with G-MKT-07 and KILL-GYM-W3; G-M5-MARKET; KILL-M5-SCALE | M5 |
| A12 value and resilience frontiers (§33.7; G-XT-12) | M5 |

Decision classes: DC-CAPEX, DC-CRUDE, DC-SPOT, DC-HEDGE, DC-NOM at company scope; DC-FIN-CLOSE. Seats: all
company-scope roles above, plus per-site seats.

| Failure mode | Detection |
|---|---|
| Collusive equilibrium ranked best | G-MKT-07; `competitive_conduct` column |
| Cross-tenant leak through counts | count/absence tests (FE-09; §47) |
| Same policy sold to rival real refiners | OPEN-MKT-10 default; tenant registry per region |
| Site seat games transfer prices | INV-ACC-05; company `OwnerValue` scoring through §31.12 |
| Transfer across an ownership boundary scored as neutral | §31.12 waterfall; FX-EDR-06 |
| Trapped cash at one entity counted as funding another | (31.9) with §31.12 restrictions; FX-EDR-15 trapped-cash arm |
| Common utility or liquidity shock treated as independent across sites | A12 (§33.7); G-XT-12 |
| Single-seat ranking is cast-dependent | KILL-GYM-SEAT |

- **OPEN-GYM-09** (OPEN-B2-9) intra-company walls. Default: strictest plausible wall per role.
- **OPEN-MKT-10 (new)** whether one real tenant per regional market is the right deployment rule. Cheapest test:
  counsel review of C109(c) against the `ConductPolicy` object. Default: one tenant per region; no shared policy.
- **OPEN-MKT-06** (OPEN-B6-6) specialty markets (asphalt, base oils, wax, anode coke, sulfur, solvents). Default:
  synthetic truth only, `Elicited` (B6 §7.8; IW-30; DR-24 places specialty at M2/M2′; C071 HYP).

### 33.7 A12: value and resilience frontiers across the company (expansion track; ADR-029; EDR A12)

The track's capability benefit is **HYPOTHESIS** until G-XT-12 passes. The interfaces are **DESIGN**.

1. **Existing foundation.** Shared utility networks (fuel gas, steam, power, cooling water; §19.2–§19.4), multi-site
   W2 worlds (§33.3), treasury and event-time liquidity (§31.6), the §31.12 beneficiary waterfall, capital programmes
   (§32.3), emissions and water accounting (§19), and the audit and run-cost columns (`AuditCostColumns`, §37.9).
2. **New capability.** The achievable frontier of parent `OwnerValue`, reliability, liquidity, emissions, water use,
   information expense, compute and human attention. A board then inspects real alternatives instead of one opaque
   score: more hydrogen flexibility versus less inventory, water reuse versus power exposure, faster agent decisions
   versus human review capacity, a profitable site intervention versus a parent-level funding constraint. Utility
   feasibility includes pressure, quality, temperature, deliverability and common-cause disturbances, not only
   aggregate capacity. The cash bridge reaches the actual beneficiary after taxes, minority interests, restricted
   cash, debt and closure obligations (§31.12).
3. **Typed interfaces** (respecting §60.2):

   ```rust
   pub struct UtilityDeliveryCondition { carrier: UtilityCarrier /* Steam(PressureLevel) | H2 { purity } | Power
       | CoolingWater | FuelGas */, pressure: QtyBand, temperature: QtyBand, quality: Vec<LimitSpec>,
       path: Vec<UtilityEdgeId> /* header or pipe path to the consumer */ }
   pub struct CommonCauseShock { id: ShockId, axis: AxisId /* forl-events, shared index */,
       affects: Vec<UtilityNodeId> /* grid feed, cooling tower, H₂ plant */ }
   pub struct FrontierAxis { metric: FrontierMetric /* OwnerValue | Reliability | LiquidityHeadroom | Emissions
       | Water | InfoExpense | Compute | HumanAttention */, unit: MeasureUnitId, sense: Sense }
   pub struct FrontierPoint { policy: PolicyDigest, values: Vec<(FrontierMetric, Estimate)> /* with CIs */,
       feasibility: FeasibilityReplay /* executed under the declared uncertainty */, resources: ResourceBudgetRef }
   pub struct ParentValueCard { waterfall: Vec<WaterfallRow> /* §31.12 */, reconciliation: Digest32
       /* (31.15) group identity */, liquidity: Vec<LiquidityEventCheck> /* (31.9) */ }
   ```

   Owners are split by layer. `forl-flowsheet` (K4) owns `UtilityDeliveryCondition` and deliverability, so a
   nominal steam or H₂ quantity without its delivery conditions is unavailable at the kernel. `forl-treasury` (E)
   owns `ParentValueCard` and the waterfall. `forl-capital` (E) owns the frontier sweep, calling the flowsheet
   downward. Common-cause shocks draw on `forl-events`' shared index, so one grid outage is the same outage at every
   site that depends on it.
4. **Owner crates.** `forl-treasury` + `forl-capital` + `forl-flowsheet`.
5. **First deliverable.** A two-site utility and liquidity disruption study with a fully reconciled parent-value
   card and equal-resource policy comparisons.
6. **Acceptance (G-XT-12).** A common power or cooling-water shock affects every dependent unit at both sites
   consistently. **Planted defects:** a steam or H₂ quantity credited without its pressure, purity or path (it must
   be unavailable); independent per-site draws of a shared grid outage; the MLP's trapped $30M counted toward RefCo's
   obligation (FX-EDR-15 arm, §31.6); a parent-value card that fails (31.15). **Honest control:** frontier points
   remain feasible when executed and evaluated under their declared uncertainty, and equal-resource comparisons
   charge each policy its declared compute and attention.
7. **Phase.** M5, with W2.
8. **Fallback.** The track stays research and no dependent claim (a frontier, a resilience ranking) is admitted.
   Company scores keep the single primary utility of §37.8.
9. **Never claims** that a frontier replaces the declared primary utility in ranking; a frontier point that was not
   executed under its uncertainty; a real company's frontier without a `TransferValidation` (FE-38); or emissions or
   water figures as regulatory reports (§30 and §19 own those).

```
DRAFTER NOTES (D7, Part IV §28–§33)

Contradictions between sources, and how this draft handled them
1. Codename collision: FA's plan §9 is "Docket: Evidence, Provenance, and Custody"; R1 §5 says no codename collides.
   This draft writes "FA Docket" for FA's subsystem (§30.1). D1 (§0.5) and D15 (glossary) should adopt that or the
   lead should rename one of them. FE-12 left the sweep [U]; this is one confirmed hit. (Settled by ADR-027: FORL's
   subsystem is Gazette. The global rename had turned FA's own title into "Gazette" in this note; restored at round 1.)
2. FE-09 vs R1 §4.6 linear Confidentiality: sketched a set-valued `RightsLabel` (tenants, walls, licence obligations)
   in §28.10 and used it in §29, §32.6, §33.5. D9 (§47) owns the schema; D12 must drop the lattice from forl-types.
   (Settled at integration: the canonical schema is §49.3.)
3. R1 ProgramId suffix "CA" is ambiguous: `LCFS-CA` means California, `CFR-CA` means Canada. Kept R1's IDs and
   always printed the JurisdictionId beside them (§30.5). Proposal for D12/D15: jurisdiction-free ProgramIds.
4. R1 §3.4 maps BET-B6-1..5 to "BET-MKT-, BET-CON-, BET-REG-, BET-ACC-, BET-CAP-01 by subject". Read as: B6-1 →
   BET-MKT-01 (= meta BET-07), B6-2 → BET-MKT-02, B6-3 → BET-CON-01, B6-4 → BET-REG-01, B6-5 → BET-CAP-01
   (no BET-ACC-01). D13 should confirm.
5. Licence of EIA spot data: R5 SRC:EIA-15 vs SRC:FED-41 (DR-X6-5). Applied DR-08's stricter rule (raw and derived
   internal) per FE-09; logged as OPEN-MKT-08 with the cheapest test.
6. FE-10 vs FE-26 on M3 seats: reconciled as Controller close on the C0 ledger from M1 (B2 Planning seat list);
   treasury and CFO views at M3 as a feature-gated test slice; CapitalAllocator scores on the dev lane at M4
   (`gate_eligible=false`) and in confirmation batteries at M5 (FE-26).
7. G-FA: FE-10 keeps the 3,000-entry budget [U]; ADJ_cc3/X2 derive ~150–300 slots per refinery-year. Kept 3,000
   as a non-blocking budget and printed both (§31.10).
8. KILL-FA-1: meta says "local certified C0 ledger labelled uncertified"; FE-10 says labelled "no FA
   certification". Used FE-10's wording.
9. FE-06 proposal: kept 811 as its own row with parent 510 (708 is already an alias of 510). D12/D13 settle.
10. B6 GB-B6-4 (amended) mixes 2026 totals after reallocation with advanced before it; §30.4 shows the consistent
    pre-reallocation set ($13.4/bbl) beside B6's ($13.9/bbl); both are gross obligation with [U] prices and pool.
11. B6's five-field `WorldDraw` replaced by B1's `WorldIndex` with FE-05 axes; `WorldDraw` kept only as one sample.
12. B4 gives DC-NOM A3 + witness and DC-SPOT A4 + witness; FE-17/DR-X5-2 cap them. Wrote "capped per OPEN-OWN-11"
    for DC-NOM (it is REV2, so the REV1 cap of repair (a) may not reach it) — D9 should state DC-NOM's ceiling.
13. C098/C108 say "L1" (C090 delegability scale). R1 §3.3 maps delegability to A0–A4 without a table; §29.6 defers
    the mapping to §44 (D9).
14. RR3 checked FA at 86f817fa; R1 pins 47a8b993e9. FA facts in §31.10 were re-checked read-only at FA's current
    head (13 units, no barrel; LIFO law refused for IFRS; feed caps 128/32/8,192 at external_subledger.rs:38–40;
    README RED verified at 46e48c36102d). D12 binds the admitted revision.
15. Raw P03's Canadian Competition Act details are not in the audited claim set; marked [U] (§33.5).

Departures from the spine (none intended); design choices beyond the sources, each labelled in the text
- "One real tenant per regional market" for gym-trained pricing or capacity policies (§33.5): DESIGN derived from
  C109(c); OPEN-MKT-10 with counsel review as the test.
- Company seats as existing roles with `SeatScope::Company` (R1 has no CEO role; B2's "Capital allocator (CEO)" =
  CapitalAllocator). Proposal for D8/D12; no new SeatId role minted.
- Cash-flow-hedge OCI computed FORL-side because FA has no OCI/contra account types (RR3): needs a new UA-FORL ask
  (number to be assigned by the lead/D11/D15).
- Profit-gain conduct index in G-MKT-07 attributed to Calvano et al. with [U] on the exact normalisation.

New IDs minted (R1 grammar; area codes MKT, CON, REG, ACC, FIN, CAP)
- Invariants: INV-MKT-07 (no RVO on RIN-embedded cracks without fitted π), INV-MKT-08 (endogenous prices recomputed
  per branch), INV-CON-01 (one title point and one risk-transfer point; movements emit CustodyMovementEvent),
  INV-CON-02 (nominations ≤ verified receipt capacity), INV-CON-03 (trading effects carry Tag 50 / aggregation /
  hedge status; limits are requirements), INV-REG-03 (program and permit limits are requirements), INV-REG-04
  (sanctions: Unknown = hit), INV-ACC-04 (title balance per tank), INV-ACC-05 (intra-company eliminations),
  INV-FIN-01 (liquidity floor on the Day clock), INV-CAP-02 (pre-closing ordinary-course guard).
- Gates: G-MKT-06 (mixed-frequency Day-clock qualification), G-MKT-07 (conduct diagnostics for MX3L), G-CON-01
  (counterparty admission; inverted KILL-MKT-02), G-CON-02 (receipt-capacity / air_barrels), G-REG-02 (pack
  completeness at load).
- Kill: KILL-CAP-01 (Shapley over budget → ordered chain with order band).
- OPEN: OPEN-MKT-07 (regime coupling), OPEN-MKT-08 (EIA spot licence), OPEN-MKT-09 (RIN pass-through π; DR-X6-16),
  OPEN-MKT-10 (one tenant per region), OPEN-CON-01 (rack factor; X6 I-8), OPEN-CON-02 (Jones Act waiver data),
  OPEN-REG-01 (sanctions list source), OPEN-REG-02 (fuel-spec values), OPEN-ACC-01 (turnaround deferral vs expense),
  OPEN-ACC-02 (joint-cost policy), OPEN-ACC-03 (sites as entities vs dimension), OPEN-CAP-01 (scenario count).
- Refusals (proposed, for D12/D13): FORL-REF-813 sanctions_screen_failed (exit 7); FORL-REF-852 pre_closing_control
  (exit 7). Both are 8xx rows with exit-7 exceptions (bold in the registry).
- ProgramIds (proposed): OFAC (sanctions lists, US), TIER3 / CARB fuel-spec packs; DecisionClassId DC-NOM-AFFIDAVIT
  is FE-14's, not minted here.

Cross-references assumed
§15 (CVC per site), §20 Gantry (racks, certification, CustodyMovementEvent), §22 (permit register, IW-24), §23
(forl-workforce crews for turnarounds), §26 (PlanCertificate, seasonal RVP planning), §27 (plan–actual waterfall),
§37 (IW-06 pool columns, IW-27 random horizon), §38 (MDE), §40 (leaderboards, contamination), §44 (delegability
L1 → A-level mapping; DC ceilings), §47 (RightsLabel schema, count/absence tests, ConductPolicy approval), §49
(Tier-A rulings per series), §51 (archetype compiler; IMP-1 inputs), §57 (money type), §66–§67 (gate and kill rows
for every ID above), §70 (phase table consistency with the Part-level phase map at the top of Part IV).

Length: ~1,400 lines against a 1,000-line budget. If the lead must cut: §28.4's factor table and §31.10's FA facts
overlap with Parts VII and IX; §29.4's rail/truck paragraph and §32.4's grounding table can be shortened.
```
