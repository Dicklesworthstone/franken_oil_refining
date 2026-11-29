RESULT_STATUS: MATERIAL_INCREMENT

# P02-FQ-value-pools: where the money is in refining management (Fermi / quantitative)

Run `20261127-forl-arch` · Assignment `P02-FQ-value-pools` · Operator: Fermi / quantitative · Written 2026-11-27.
All external numbers were accessed 2026-11-27. The full source list (X##) is at the end.

Evidence tags: **[CO]** company disclosure (earnings release, call or filing). **[BENCH]** benchmarker statement (Solomon) seen
only in public marketing or a quotation, so it is marketing-adjacent and its methods are not visible. **[CONS]** consultant
estimate (McKinsey). **[VEND]** vendor or vendor-co-authored claim (selection bias likely). **[ACAD]** peer-reviewed or
working paper. **[GOV]** government data or rule. **[DR-ILL]** DR worked example that DR itself labels illustrative.
**[DER]** my arithmetic on stated inputs. **[U]** unverifiable this session, or an assumption I chose. "snippet" means the
number came from a search-result excerpt; I could not fetch and read the page.

---

## WHAT I CHECKED

**Internal files.**
- `MOR_CASE.md`, read whole. E060–E081 were used most; E082, E084, E091, E092 and U05 also matter here.
- `planning/brenner/intake/question_of_record.md` (H-000).
- `deep-research-result-chatgpt.md` §§ executive, physical (excerpts), commercial, cost/reliability, regulation, AI
  portfolio, and worked economics in full (lines 1–80, 231–430, 556–658, plus a grep of 81–230).
- `R6_refining_methods_sota.md`: grep for economics, plus §7.3–7.5 and the fidelity-ladder table (lines 1118–1160 and
  1536–1560).
- `R5_public_data_catalog_us_canada.md`: grep for economics, SRE and capture rows.
- I did **not** read `planning/brenner/analyses/` or any other `.mor/run-*/raw/` file.

**External sources.** About 30 web searches and 12 page fetches. Fetched and read: two Solomon case studies, the Solomon
TADI blog, the Seiver & Stefurak blending white paper (PDF text), Seiver PTQ 2015, the Knudsen & Maleki preview, EIA
refinery fuel use, the EPA Set 2 fact sheet and EIA Today in Energy (RINs). Two McKinsey pages timed out; their figures
come from consistent snippets of the article and an API reprint.

**Searched and not found** (these are the decisive gaps, see §7):
- Solomon quartile net-cash-margin gaps.
- Mechanical-availability quartile values.
- Industry demurrage totals.
- Any LP backcast root-cause decomposition.
- Catalyst cost per bbl.
- Specialty-customer churn rates.
- A refinery-level planned vs unplanned downtime series.

---

## 0. Reference assets, baseline economics, definitions

**R200, the reference fuels refinery** [U assumed configuration]:
- 200 kb/d crude, NCI about 11. Running 350 days a year gives **70 MMbbl/yr**, the DR convention (E081).
- Units: VDU about 95 kb/d, delayed coker about 40, FCC about 70, NHT/reformer about 40, alkylation about 15, isom
  about 10, DHT/ULSD about 60, FCC gasoline post-treater about 40. On-purpose SMR supplies 20–60 MMscfd of H₂.
- Products: gasoline pool about 100 kb/d (36.5 MMbbl/yr, matching DR's blending case) and distillate about 60–70 kb/d.
- Gross margin $12–18/bbl, giving $0.84–1.26B/yr. Basis [CO]: Valero 2025 refining margin $12.29/bbl (X01); MPC Q4 2025
  R&M margin $18.65/bbl (X03); PSX Q3 2025 realized $12.15/bbl (X04).
- Cash opex $5.3–5.7/bbl, giving $370–400M/yr. Basis [CO]: Valero 2025 $5.3/bbl (X01); MPC Q4 2025 $5.70/bbl (X03).
- Annualized turnaround spend $0.8–1.4/bbl, giving $55–100M/yr. Basis [CO]: MPC 2026 turnaround guidance is $1.35B on
  about 3.0 MMb/d, roughly $1.2/bbl (X03); Par Pacific deferred-turnaround outflow was $101M in 2025 (X08).
- EBITDA about $6–12/bbl, giving **$420–840M/yr**.

**S30, the reference specialty refiner** [U assumed]:
- 30 kb/d crude, 10.5 MMbbl/yr, modelled on the Ergon, Calumet and ARG class (E064).
- Slate: about 12 kb/d specialty (base oils, solvents, wax), about 9 kb/d asphalt, about 9 kb/d fuels and byproducts.
- Gross profit $12–18/bbl, giving $125–190M/yr. Basis [CO]: Calumet SPS 2025 adjusted gross profit $14.13/bbl,
  production 67,433 b/d, adjusted EBITDA $291.8M, which is about $11.9/bbl (X09). DR-ILL 15 kb/d weighted contribution
  $14.4/bbl (E081).
- EBITDA $4–10/bbl, giving $42–105M/yr [U].

**Definitions.**
- **VaS (value at stake)** is the annual gap between a median performer and a top-quartile performer on the same
  hardware. Where no quartile evidence exists, it is controllable spend × a plausible improvement fraction.
- **Capturable** is the share of VaS achievable by better decisions inside the existing hardware envelope within 1–4
  years. It excludes new units, but light instrumentation such as analyzers is flagged where needed.
- Pools are labelled by the 12 decision classes in the assignment.
- **De-duplication rule:** each dollar is booked once, to the pool whose decision changes the binding constraint. Example:
  an outage-forced crude switch counts under reliability, not crude selection.
- **Pool types.** *Mean pools* have positive expected value from better decisions. *Variance pools* have large swings but
  near-zero expected decision edge without an information advantage. *Regime pools* are set by policy or legal outcomes.

---

## 1. Ranked value-pool table: R200 (200 kb/d fuels refinery, median performer)

| Rank | Pool | VaS $/yr | VaS $/bbl crude | Capturable share → $/yr | Dominant terms (units × rate × price) | Fidelity / decision clock needed | Key sources | Overlap notes |
|---|---|---|---|---|---|---|---|---|
| 1 (tier A) | **(1) Crude selection and valuation, incl. compatibility and assay risk** | $21–70M | 0.30–1.00 | 30–60% → **$6–42M** | 70 MMbbl × $0.3–1.0/bbl differential capture [DER]. Compatibility or assay events: 0–2/yr × $1–10M [U]. **Excludes** the structural feedstock advantage (DR: $2/bbl durable is about $140M/yr, but that is location and hardware). | Monthly cargo clock (30–60 d lead) plus daily tank/compatibility execution. L1 fine-TBP basis, unit constraints with shadow prices, Wiehe OCM compatibility, seeded assay drift. Plant truth must differ from the planner model (E082–E084). | X16 Knudsen & Maleki $0.5–1/bbl active vs passive [VEND co-author, method unseen]. X17 Wan "tens of cents/bbl" from assay QC [CONS]. X18 McKinsey VCO $0.5–1/bbl, shared with pools 2, 3, 8 [CONS]. DR $1/bbl ≈ $70M/yr [DR-ILL arithmetic]. | Heavy overlap with (2): the LP produces crude values. Shares H₂/SRU shadow prices with (6), fouling and corrosion with (4), and slate netbacks with (8). |
| 2 (tier A) | **(4) Reliability, unplanned outages, maintenance strategy** | $25–70M (bottom quartile 1.5–2×) | 0.35–1.00 | 20–60% over 2–4 yr → **$5–42M** | Availability gap 1–3 pts × 70 MMbbl × unit-specific lost contribution $8–15/bbl gives $6–31M [DER, U on pts]. Maintenance-spend gap $8–24M (scaled from "250 kb/d lower quartile spends $10–30M/yr more" [BENCH, secondary, unconfirmed]). Market-tightness multiplier: outages are worth $6–12/bbl more in tight markets (X10). **Tail excluded:** catastrophic events (e.g. Husky Superior about $550M damage, R5 HC-11), expected value $0.5–20M/yr [U]. | Event-driven, continuous-time hazards (Weibull/NHPP, damage states). Weekly–monthly maintenance clock. Horizon must be at least one degradation cycle (≥4–6 yr). POMDP inspection (R6 §7.3). Outages valued by LP re-solve, not nameplate × crack (E075). | X10 McKinsey: "$20–50M/yr for mid-size refineries, median vs top quartile" [CONS, snippet]. X11 Solomon case: net gap $34M→$20M in 1 yr, mechanical downtime −41% [BENCH]. X12 Solomon case: $24M/yr potential, ">60% reactive", "90% of potential benefits … no- to low-capital" [BENCH]. | Overlaps (5): deferred scope drives failures. Overlaps (7): end-of-run drives forced outages. Overlaps (6): fouling. Overlaps (1): crude-induced corrosion. |
| 3 (tier A) | **(3) Scheduling, blending, product giveaway** | $15–50M | 0.20–0.70 | 40–70% → **$6–35M** (part needs analyzers) | Gasoline: $0.55/bbl (average vs TQ) to $1.30/bbl (bottom vs TQ) × 36.5 MMbbl = $20–47M (X14). Bottom-up check: 0.2–0.5 ON × $1.2–3.5/ON-bbl × 36.5 MMbbl = $9–64M, plus RVP 0.4 psi × $1/psi-bbl over about half a year ≈ $7M (X15; DR uses $3.5/ON-bbl). Distillate cetane/cloud/flash/sulfur $1–7M [U]. Reblends and tank blocking [U]. Some giveaway is a **deliberate buffer** for lab reproducibility and pipeline tolerance. | Hourly–daily. L1/L2 nonlinear blend truth vs L0 planner (R6 ladder), analyzer and lab noise and delay, tank heels, seasonal RVP transitions, pipeline cycle windows. | X14 Seiver & Stefurak quoting Solomon 2010 "North and South America Gasoline and Diesel Quality Analysis" [BENCH quoted in VEND paper]. X15 Seiver PTQ 2015: ≥0.5 ON and 0.4 psi typical; US total $2.0B octane + $1.3B RVP [practitioner]. X31 Sunoco Sarnia $0.08/bbl [VEND/press]. | Component values come from the LP (2). Grade specs and cycle timing are shared with (8). Ethanol and RVP waivers link to (10). |
| 4 (tier B) | **(5) Turnaround scope, timing, execution** | $10–40M | 0.15–0.55 | 30–60% → **$3–24M** | Duration: about 1 major-unit turnaround/yr at 30–45 d. Better performers run at 79% of TADI vs 112% average, so 8–13 d × $0.5–1.5M/d = $4–20M [DER]. Cost: $55–100M/yr spend × 10–25% scope or overrun = $5–25M [U fraction]. Cross-check: McKinsey says average→TQ turnaround performance is worth "+5% EBITDA", i.e. $21–42M [CONS, URL not pinned, U]. | Multi-year cycle (4–6 yr, R6 §7.5). Stochastic RCPSP. Coupled to catalyst end-of-run and degradation state. Seasonal timing. | X13 Solomon TADI blog 2019: >30% downtime reduction (≈12 days) from "better planning and coordination … in all departments" [BENCH]. X03 MPC turnaround spend [CO]. | Overlaps (4), (7), (11) (capital tie-ins) and (9) (pre-turnaround inventory build). |
| 5 (tier B) | **(8) Product marketing, netbacks, logistics, demurrage, nominations** | $10–40M (very site-dependent) | 0.15–0.55 | 30–60% → **$3–24M** | Optional volume 30–60 kb/d × $0.3–1.0/bbl netback improvement = $3–22M [DER]. DR shows export beating local by $0.90–1.00/bbl [DR-ILL]. Demurrage: 100–250 calls/yr × 0.5–1.5 excess days × $20–50k/d = $1–19M [U; 2025 TCE rates as proxy, X34]. Apportionment and linefill [U]. **RFS export exclusion** (40 CFR 80.1407(f), X36): exported gasoline and diesel carry no RVO. | Daily–monthly. Netback graph with capacities (line space, docks, racks), nomination cycles, stochastic vessel ETAs, laytime contracts, regional price model with basis structure (E072). | DR commercial § [DR-ILL]. X34 tanker TCE [trade press]. X36 eCFR [GOV, snippet]. | Overlaps (1) crude logistics, (3) cycle timing, (9) storage optionality, (10) export RVO. |
| 6 (tier B) | **(6) Energy, H₂, steam, fuel gas, utilities** | $15–35M | 0.20–0.50 | 25–50% (operational) → **$4–15M** | Energy bill: 70 MMbbl × (0.42 MMBtu/bbl × $3–4.5 + 7.3 kWh/bbl × $0.06–0.09) = **$119–179M/yr** [DER from X19 US 2024 averages; R200 is above average, so treat this as a lower bound]. Median→TQ EII gap ≈ 9% (bands 78–86 vs 56–78 [BENCH, secondary, U]) gives $11–16M. H₂ network: 5–10% of on-purpose H₂ cost ($17–78M/yr = 20–60 MMscfd × 2,364 kg/MMscf × $1.0–1.5/kg) gives $1–8M. Flare and fuel-gas balance $1–5M [U]. | Hourly–daily utilities network (IF97 steam headers, fuel-gas balance, H₂ purity network). Fouling over months (Ebert–Panchal). L1 is sufficient. | X19 EIA [GOV]. X20 Worrell & Galitsky 2005: energy ≈ "half of cash operating costs", ≈20% economic efficiency potential including capital measures [GOV-lab]. X22 CONCAWE ≈60% of EU cash opex (2012) [industry]. | The **shadow value of H₂** when H₂ limits throughput belongs to (1)/(2), not here. Fouling cleaning overlaps (4). CI and GHG link to (10). |
| 7 (tier C) | **(2) LP, plan vs actual, model accuracy (increment after 1, 3, 8)** | $5–25M | 0.07–0.35 | 30–60% → **$2–15M** | Increment of $0.05–0.25/bbl × 70 MMbbl = $3.5–17M [DER]. Unsourced deck: "10–15¢/bbl" (X33, U). Vendor: $0.5–1/bbl (Imubit) [VEND], which overlaps everything. Hydrocarbon-loss control $2–10M/yr for an average refinery (X28 [practitioner]); mass loss 0.2–1% (R6 §8). | Monthly plan vs daily actual. Structured planner/plant mismatch (E082, E091), backcasting, mass-basis reconciliation. | X33, X28. E079 rank 2 [DR]. | **As an enabler it conditions capture in (1), (3) and (8)**. Booked standalone only for the increment to avoid double counting. |
| 8 (tier C) | **(7) Catalyst management** | $3–15M | 0.04–0.20 | 30–60% → **$1–9M** | Spend $15–40M/yr [U]: FCC 70 kb/d × 0.1–0.3 lb/bbl (R6) × $1–2.5/lb [U] = $2.6–19M; hydroprocessing catalyst annualized $3–10M [U]; alkylation acid and chemicals $5–15M [U]. Decision value: FCC formulation yield shift 0.5–2 vol% × $5–15/bbl on FCC feed = $0.6–7.7M, plus addition-rate and cycle-length choices $1–5M [U]. | Weeks–years. L1 deactivation (WABT/end-of-run); "catalyst-life ↔ severity ↔ turnaround coupling is the key decision" (R6). | R6 §5, §7.5 [R/U]. No public $/bbl benchmark found. | Overlaps (5) (cycle vs turnaround date), (4) (forced end-of-run outages) and (1) (metals and N poisoning). |
| 9 (tier C, mean) | **(9) Inventory, working capital, price lag, hedging** | Mean: $1.5–8M. **Variance: ±$40–80M** | 0.02–0.11 (mean) | Mean capturable 60–100% | Carry: 4 MMbbl (20 d, DR) × $60–90 × 6–9% = $14–32M/yr; trimming 10–25% saves $1.5–8M [DER]. Variance: a $10–20/bbl move × 4 MMbbl = ±$40–80M. Par Hawaii price lag ranged from +$0.40/bbl (Q4 2025, X08) to −$10.03/bbl (Q3 2026, E073). Expected hedging value ≈ 0 minus costs (E074). Its value is avoiding distress, which is not additive in $. | Daily–quarterly. Price model with cointegrated cracks and term structure (E091), FA accounting (LIFO/FIFO, LCM), financing constraints. **Score risk-adjusted.** | X08 [CO], E073, E074 [DR]. | Overlaps (8) (storage optionality), (5) (pre-turnaround build) and (10) (RIN bank). |
| special (regime + variance) | **(10) Regulatory credits (RINs, LCFS, SRE, 45Z) and compliance cost** | Gross RVO **$335–890M/yr**. Controllable mean $5–30M [U]. Variance ±$70–440M | Gross 4.8–12.7. Controllable 0.07–0.4 | Low–moderate (mean) | Obligated gasoline + diesel 145–160 kb/d → 2.2–2.45 B gal/yr × 14–16% [DER, U] = 335–370M RINs × $1.0–2.4/RIN. The 2026 range runs from EIA $2.37–2.41 (June) through Fastmarkets about $1.76–1.95 (October) to Argus $1.00–1.10, which conflicts and is unresolved (X26, X27). **Mostly passed through**: pooled wholesale coefficient 1.01 (SE 0.12) (X24). Controllable levers: purchase timing, banking, blending position, export allocation. R200 is not SRE-eligible (>75 kb/d). LCFS and cap-and-trade apply only in CA/OR/WA. | Compliance-year clock with monthly trading. RIN market model, versioned regime, policy shocks as scenario events. | X25 EPA Set 2: 26.81/27.02 B RINs including 0.99/1.04 SRE reallocation [GOV]. X06 CVR net RIN expense $4.45–4.49/bbl [CO]. X07 PBF about $680M (2025) [secondary]. | Overlaps (8) (export exclusion), (3) (ethanol), (9) (RIN inventory). |
| special (low frequency) | **(11) Capital allocation, M&A, closure, conversion** | Per decision ±$10⁸–10⁹ NPV. Not meaningful as $/yr | — | [U] | Sustaining capex including turnarounds and catalyst is about $1.3/bbl (Valero 2026 guidance: about $1.4B sustaining on about 3.0 MMb/d, X02 [CO]), about $90M/yr at R200. Discretionary $20–100M/yr [U]. MPC→CVR $4.2B for two refineries with $1.158B LTM EBITDA (E063). DR $35M tank returns 5–20% depending on assumptions [DR-ILL]. Wynnewood renewable diesel reverted to hydrocarbon (E077). | Annual–decadal scenario ensembles (DR's three cases), replacement-capital trap, permit envelope. **Few decisions per episode**, so statistical power is the binding issue (§4). | E063, E077, E081, X02. | Subsumes all pools: it changes the hardware envelope. |
| — | **(12) Specialty qualification and customer retention** | $0–10M [U] | 0–0.14 | [U] | Niche streams only: anode coke, propylene, BTX, base oils at integrated sites. | Monthly. | DR §1 [DR]. | — |

**R200 totals and cross-checks [DER].**
- Naive sum of mean-pool VaS (pools 1–9, 12) ≈ **$105–375M/yr** ($1.5–5.4/bbl).
- After de-duplication I estimate 60–75% of that, i.e. **$70–280M/yr ($1.0–4.0/bbl)**. The main overlaps are 1↔2↔3↔8
  (the LP-mediated molecule chain) and 4↔5↔7 (the asset-integrity complex).
- **Decision-capturable after de-duplication: ≈ $35–140M/yr, i.e. $0.5–2.0/bbl, or 5–25% of EBITDA.**
- Cross-check 1: the EU 25th–75th percentile spread was $4.8/bbl in 2015 (X23, [industry], EU only, includes structural
  factors). Capturable-by-decisions is about 10–40% of that.
- Cross-check 2: McKinsey VCO $0.5–1/bbl (molecule chain) plus reliability $0.3–0.7/bbl gives about $0.8–1.7/bbl, which
  is coherent.
- Market-capture KPIs (MPC 105% for FY2025 and 114% for Q4 2025, X03; PSX 99% for Q2 2025, X04) swing ±10–15 points
  mainly with secondary-product prices and differentials. **Capture rate is not a decision KPI.**

---

## 2. Ranked value-pool table: S30 (30 kb/d asphalt / lubes / solvents)

Confidence is lower than for R200 throughout. Most rows rest on [U] inputs. The only scale anchors are Calumet SPS [CO]
and DR-ILL.

| Rank | Pool | VaS $/yr | $/bbl crude | Capturable share → $/yr | Dominant terms | Fidelity / clock | Key sources | Overlap notes |
|---|---|---|---|---|---|---|---|---|
| 1 | **(12) Specialty qualification and customer retention** | Franchise premium $42–105M. VaS $2–21M | 0.2–2.0 | 30–60% [U] → $1–13M | Specialty 12 kb/d × premium over fuels $10–25/bbl × 350 d gives the premium pool [DER, U]. DR: specialty $25 vs fuels $7. VaS is 5–20% of the premium at risk from churn, spec drift or a slow qualification pipeline. DR: qualification scarcity worth +$8/bbl on 5 kb/d is about +$14.6M/yr [DR-ILL]. | Monthly–multi-year. **Customer state machine** (qualified / probation / lost; switching hazard driven by spec deviations and delivery reliability; requalification lead time). Product-property **variance** propagated from crude and unit variability (VI, viscosity, flash, pour, penetration, color). | E064, E081 [DR]. X09 Calumet [CO]. | Couples to (1) crude consistency, (4) supply reliability, (3) giveaway vs off-spec risk. |
| 2 | **(10) RVO / SRE (regime pool)** | Gross $21–50M/yr if about 9 kb/d is fuels | 2.0–4.8 | Controllability low. Outcome is binary or half (EPA) | 9 kb/d × 42 × 365 × 15% ≈ 20.7M RINs × $1.0–2.4 [DER, U]. Under pass-through (X24) a grant is close to a windfall. EPA 2025-08-22 decisions: 175 petitions, 63 full, 77 half, 28 denied, 7 ineligible (R5). Scales linearly with fuels share; near zero for a pure asphalt/lube site. | Annual compliance clock. Petition outcome as a stochastic policy event with a versioned regime. | R5, X05 HF Sinclair $313M SRE in Q4 2025, X06 CVR $488M multi-year [CO]. | Couples to (8) (product routing) and (11) (closure economics). |
| 3 | **(1) Feedstock selection and consistency** | $5–21M | 0.5–2.0 | 20–50% (requalification limits switching) → $1–10M | 10.5 MMbbl × $0.5–2.0/bbl [U]. Narrow crude windows: naphthenic crudes for lubes, asphalt-grade heavy for asphalt. | Monthly. Assay variability → product-spec distribution. | E064, E066 [DR]. | Strong coupling with (12). |
| 4 | **(8)+(9) Marketing, logistics, seasonal asphalt storage, working capital** | $5–18M | 0.5–1.7 | 30–60% → $2–10M | Asphalt about 9 kb/d is made year-round but sold mostly in the paving season, so storage and timing matter. Price seasonality [U]. Rail and truck freight are a large share [U]. Working capital: 30–60 d × 30 kb/d × $60–90 = $54–162M; carry at 7% = $4–11M; trimming 10–25% saves $0.4–3M [DER, U days]. | Daily–seasonal. Storage-optionality model; customer delivery windows. | X09: Calumet's Shreveport turnaround unwind expected to release about $30M of working capital [CO, snippet]. | Couples to (5) (pre-turnaround build) and (12). |
| 5 | **(4) Reliability** (single-train; few redundancies) | $2–10M plus customer-loss tail | 0.2–1.0 | 20–50% → $0.4–5M | 2–5 availability points × 10.5 MMbbl × $10–20/bbl [U]. An outage of the vacuum unit or lube hydrotreater stops specialty output, which feeds churn hazard in (12). | Event-driven, multi-year. | E075 [DR]. | Couples to (12). |
| 6 | **(5) Turnaround** (often whole-site) | $1–8M | 0.1–0.8 | 30–60% | Spend $1–3/bbl annualized [U] × 10–25%. | Multi-year. | X09 (Shreveport full turnaround 2025) [CO]. | Couples to (9) and (12). |
| 7–10 | **(6) Energy; (2) Planning/LP; (3) Spec giveaway; (7) Catalyst** | $1.3–5M; $1–5M; $1–5M; $0.5–3M | 0.05–0.5 each | 30–70% [U] | Energy $2.5–5/bbl × 5–10% (solvent extraction and dewaxing are energy-intensive) [U]. LP $0.1–0.5/bbl; DR notes thin planning staff at small refiners [DR qualitative]. Giveaway on viscosity, flash, VI, penetration and color trades against off-spec risk in (12). Lube catalyst [U]. | Daily (energy, giveaway), monthly (LP), years (catalyst). | X20; DR AI §. | Giveaway couples to (12); LP overlaps (1) and (8). |
| special | **(11) Capital, M&A, closure, conversion** | Existential, per decision | — | [U] | Conversion (Calumet Great Falls → Montana Renewables, DR). Fixed compliance capex "disproportionately burden[s] a small refinery" (DR). | Decadal ensembles. | DR regulation § [DR]. | Subsumes all. |

**S30 summary [DER, low confidence].**
- The franchise premium ($42–105M/yr) is about the size of the whole EBITDA, so **the franchise is the asset**.
- Decision-capturable value ≈ $8–50M/yr ($0.8–4.8/bbl). That is a **higher $/bbl than R200**, though not more $ in total.
- Excluding the SRE regime pool: **$6–40M/yr**.
- Ranking is weakly supported. Pools 1 and 3 could swap depending on fuels share. No public churn, premium-distribution or
  qualification-lead-time data was found.

---

## 3. Dominance, sensitivity, double counting

1. **What the evidence can rank (R200).** The three tier-A pools (crude/valuation, reliability, blending) each have VaS of
   $15–70M with overlapping ranges.
   - The evidence **cannot order them strictly**.
   - It **can** separate tier A from tier C (catalyst, standalone LP increment, inventory mean). Each tier-A lower bound is
     at or above each tier-C midpoint.
   - Tier B (turnaround, marketing/logistics, energy) overlaps both tiers.
   - Grouped by mechanism, two **complexes** dominate:
     - The *LP-mediated molecule chain* (1+2+3+8): ≈ $50–160M VaS after de-duplication.
     - The *asset-integrity complex* (4+5+7): ≈ $35–110M.
     - Together they hold ≈ 75–85% of de-duplicated mean-pool VaS.
2. **Sensitivities that can flip ranks.**
   - Octane value ($1.2 to $3.5/ON-bbl) moves pool 3 by about 3×.
   - Market tightness multiplies outage value (+$6–12/bbl in tight markets, X10). Reliability is pro-cyclical in $.
   - Heavy–light differential width scales pool 1 (DR: ±$5/bbl moves the heavy advantage from $8 to $9.50).
   - Coastal vs landlocked location drives pool 8 by 3–10× [U].
   - RIN price (±50% intra-year in 2026) dominates the pool-10 variance.
3. **Variance and regime pools are larger than operating pools but are a different kind of number.**
   - Inventory price exposure ±$40–80M; price lag up to −$10/bbl in one quarter; unhedged RVO ±$70–440M; SRE windfalls
     ($313M in one HF Sinclair quarter; $488M multi-year at CVR); M&A at 10⁸–10⁹.
   - Adding them to mean pools would be a category error.
   - A gym that rewards raw P&L would make speculation on these the dominant learned behaviour, which is a Goodhart path
     beyond E092.
4. **Double-count flags.**
   - Pool 2's vendor "$0.5–1/bbl" figure and McKinsey's VCO figure each re-claim pools 1, 3 and 8. I booked only the
     increment.
   - The H₂ shadow value is booked under 1/2, not 6.
   - Fouling throughput loss is booked under 4, not 6.
   - Turnaround inventory build is booked under 9, not 5.
   - Export RVO is booked under 10, but it is *realized* by pool-8 decisions.

---

## 4. Fidelity per decision clock, and statistical power (gym implications)

**Share of naive capturable value by clock [DER, using pool midpoints; pool 10 and pool 11 excluded].**
- *Hourly–daily* (blending, most of energy, some logistics): ≈ 25%.
- *Monthly* (crude, LP increment, most of marketing, inventory): ≈ 40%.
- *Multi-year asset clocks* (reliability, turnaround, catalyst): ≈ 35%.
- **No single clock holds a majority.** A gym built only for hourly control would miss about 75% of the money. One built
  only for monthly LP would miss about 60%.
- The split is robust to de-duplication because most overlaps sit within one clock (1↔2 are both monthly; 4↔5↔7 are all
  multi-year).

**Fidelity required.** The money sits in *constraint and shadow-price* fidelity and *degradation-state* fidelity, not in
molecular kinetics.
- Pools 1, 2, 3 and 8 need a plant truth that differs from the planner model in a structured way (E082, E091). If the
  mismatch is zero, these pools are worth nothing in-sim.
- Pools 4, 5 and 7 need hazard and degradation processes with multi-year memory.
- S30's dominant pool needs a *commercial* state model plus property-variance propagation.
- R6's "Lubes / asphalt: niche, keep simple" is adequate for yields. It is **insufficient for spec variance → churn**,
  which is where S30's money is.

**Power: simulated refinery-years needed to tell two policies apart** at α = 0.05 and power 0.8, so n ≈ (2.8 σ/δ)² [DER;
σ values are assumptions, U]:
- *Blending.* δ = $0.10/bbl on 100 kb/d = $10k/d. σ_diff ≈ $40k/d, so n ≈ 125 days. Autocorrelation ×2–5 makes it
  **0.7–1.7 refinery-years**.
- *Reliability.* Outages modelled as compound Poisson: λ = 4/yr, mean $5M, CV 1.5, so σ ≈ $18M/yr. To detect δ = $10M/yr:
  - **25–50 refinery-years per arm** with partial common random numbers.
  - Each episode must last ≥6–10 years so that deferred maintenance shows up (E092).
- *Turnaround and capital.* About 2–4 decisions per 10–20-year episode, with outcome σ dominated by price scenarios:
  - **300–2,000 refinery-years per policy pair.**
  - That implies **≥10³ refinery-years per machine-day**, about 90 s per refinery-year.
  - That speed is reachable with a multi-rate design: L0/L1 monthly steps with event-driven hazards, and the hourly L1/L2
    loop only inside daily-ops sub-episodes.
  - It is not reachable with an always-hourly L2 loop (8,760 steps/yr would require about 10 ms per step including the
    LP).
  - This bears on U05 and PQ-1/PQ-2.

---

## 5. H-000 verdict (coordination and epistemics across clocks vs single-system optimization)

**Verdict: NOT FALSIFIED. Supported at mechanism level for the top-tier pools. Quantitative attribution is BLOCKED by
missing data.**

**For H-000:**
1. The value of the largest pool (1) is set by shadow prices of constraints owned by other functions: coker, naphtha
   outlet, H₂, SRU (E067; DR light-crude case where a $3 discount becomes −$110k/d).
2. Solomon attributes TADI operational-phase gaps (90% vs 129%) and a >30% (≈12-day) reduction to "better planning and
   coordination … in all departments" (X13).
3. Solomon cases attribute benefits to work processes (>60% reactive maintenance; 90% of benefit no/low-capital) rather
   than to new tools (X11, X12).
4. The consultant VCO framing (X18) and the practitioner "active crude selection" framing (dedicated staff, pre-approval
   of crudes, X16) are organizational and cross-functional.
5. The RFS export exclusion (X36) creates a concrete commercial × compliance coupling. If a netback comparison omits RVO,
   the export-vs-domestic decision is mis-scored by up to the per-barrel RIN obligation, about $6–15/bbl of obligated
   product at 2026 prices [DER].
   - This is a **mechanism**. I found no evidence of how often real organizations make this error.

**Against, or limiting, H-000:**
1. Pool 3 (giveaway) is largely single-system: blend control method, certification, analyzers, property models (X14).
2. Energy (6) and catalyst (7) are mostly unit-level.
3. The falsifier clause "already captured by incumbent tools" is **itself falsified** for blending as of 2010 (a gap
   above $0.55/bbl persisted despite widespread blend optimizers) and for reliability (McKinsey). Persistence of a gap,
   however, does not prove the cause is coordination.
4. No public source decomposes plan-vs-actual or benchmark gaps by root cause: stale or unshared constraints vs model
   error vs execution vs market.

**Refined hypothesis offered to the plan:**
- The top-tier pools are **multi-clock, cross-owner couplings** where the coupling variable is a shadow price or a
  degradation or constraint state.
- The gym must make that coupling observable and scoreable.
- Single-system skills (blending, energy) are real, are worth about 25–35% of capturable value, and are the **most
  statistically tractable**: they detect in under 2 refinery-years. That makes them good calibration rungs, but they are
  not the main prize.

---

## 6. CANDIDATE CLAIMS

**P02-c01. Decision-capturable value at R200**
- *Type:* quantitative forecast of achievable improvement.
- *Statement:* For a median-performing 200 kb/d complex U.S. fuels refinery, de-duplicated value capturable by better
  decisions within existing hardware over 1–4 years is **$0.5–2.0/bbl ($35–140M/yr), about 5–25% of EBITDA**.
- *Scope:* R200 as defined in §0; 2025–26 margin environment; excludes pools 10 and 11 and tail events.
- *Evidence:* X10–X18, X19, X23, X28; DR E081.
- *Inference:* sum of pool capturable ranges × de-duplication factor 0.6–0.75; cross-checked against the EU percentile
  spread and McKinsey VCO + reliability.
- *Assumptions:* median baseline; the quartile figures transfer to U.S. 2026; vendor and benchmarker cases are discounted
  for selection.
- *Bounded alternative check:* the gap could be mostly structural, i.e. hardware and location. The Solomon "90%
  no/low-capital" figure and the McKinsey median-vs-TQ framing (same-size peers) argue against "mostly structural". The EU
  spread includes structural factors, which is why capturable is set at only 10–40% of it.
- *Reversal:* a plant-level backcast or benchmark dataset showing median-to-TQ decision-attributable gaps below
  $0.3/bbl, or above $3/bbl.
- *Materiality:* high. It sets the gym's reward scale and sizes the wedge.
- *Uncertainty basis:* mostly [CONS] and [BENCH] marketing figures with unseen methods; ranges span about 4×.

**P02-c02. Tiering, not strict ranking**
- *Type:* observation (ranking).
- *Statement:* At R200, crude selection/valuation, reliability/maintenance and blending/giveaway form a top tier (VaS
  $15–70M each). The evidence separates tiers but **cannot strictly order the pools within tier A**.
- *Scope:* R200.
- *Evidence:* §1 table.
- *Inference:* interval comparison.
- *Assumptions:* as in c01.
- *Bounded alternative check:* turnaround could join tier A in a heavy turnaround year, since the McKinsey +5% EBITDA
  figure puts it at $21–42M [U]. That is recorded as an overlap of the tiers, not a contradiction.
- *Reversal:* a source giving per-pool quartile gaps from one benchmark population.
- *Materiality:* high for prioritizing simulator fidelity.
- *Uncertainty basis:* overlapping intervals and heterogeneous sources.

**P02-c03. Variance and regime pools need a different scoring rule**
- *Type:* causal / design-relevant observation.
- *Statement:* Inventory and price-lag (±$40–80M/yr), RIN timing (±$70–440M), SRE outcomes (up to about $0.3–0.5B per
  event) and M&A dwarf operating pools in magnitude, but have near-zero expected decision edge (hedging, timing) or are
  policy-set (SRE). **A gym scored on raw P&L would reward speculation on these over operating skill.**
- *Scope:* R200 and S30 gym design.
- *Evidence:* E073, E074, X05, X06, X08, X24–X27.
- *Inference:* efficient-market expectation for hedges; KMS pass-through.
- *Assumptions:* no informational edge in the price process unless the gym grants one.
- *Bounded alternative check:* physical traders do earn from information, e.g. basis knowledge. That is booked under pool
  8 as netback; it is not hedging.
- *Reversal:* evidence that refiners earn persistent positive mean returns on hedging or RIN timing. I found none.
- *Materiality:* high, a Goodhart guard (E092).
- *Uncertainty basis:* RIN price sources conflict (X26 vs X27).

**P02-c04. Blending gap persisted despite optimizers**
- *Type:* observation.
- *Statement:* The gasoline property giveaway gap between the average refiner and the top quartile was above $0.55/bbl of
  gasoline (above $1.30/bbl bottom vs top) as of the Solomon 2010 study, despite widespread blend optimizers. For R200
  that is about $20–47M/yr.
- *Scope:* North and South America, 2010 vintage, as quoted by Valero/Honeywell authors.
- *Evidence:* X14, with X15 consistent (≥0.5 ON and 0.4 psi typical in 2015).
- *Inference:* scaling to a 36.5 MMbbl/yr pool.
- *Assumptions:* 2010 $/bbl roughly transfers. Octane value is higher in 2023–26.
- *Bounded alternative check:* the gap may have narrowed since 2010 as NIR and online blending spread. I found no newer
  public figure.
- *Reversal:* a post-2020 benchmark showing average-vs-TQ gasoline giveaway below $0.2/bbl.
- *Materiality:* medium-high. It is the most tractable early gym skill.
- *Uncertainty basis:* single quoted benchmark; vendor-authored context.

**P02-c05. Reliability VaS triangulates**
- *Type:* quantitative estimate.
- *Statement:* Median-to-TQ reliability and maintenance VaS at R200 is about **$25–70M/yr ($0.35–1.0/bbl)**. It rises in
  tight markets (+$6–12/bbl on lost barrels) and excludes catastrophic tails.
- *Evidence:* X10 (consultant, $20–50M mid-size), X11 and X12 ($34M gap; $24M potential), plus a bottom-up availability
  model.
- *Inference:* triangulation across three independent framings.
- *Assumptions:* 1–3 availability points; $8–15/bbl unit-specific lost contribution.
- *Bounded alternative check:* the sources share a consulting-sale incentive. The bottom-up estimate is independent of
  that and lands in the same range.
- *Reversal:* published mechanical-availability quartile values implying less than 1 point median-to-TQ.
- *Materiality:* high.
- *Uncertainty basis:* availability-point inputs [U].

**P02-c06. Turnaround duration gaps are attributed to coordination**
- *Type:* causal (attributed).
- *Statement:* Turnaround duration gaps between better and poorer performers are concentrated in operational phases
  (TADI 90% vs 129%) and are attributed by Solomon to cross-department planning and coordination. That is worth $4–20M/yr
  at R200 on duration alone.
- *Evidence:* X13.
- *Inference:* scaled by $0.5–1.5M/day.
- *Assumptions:* about one major-unit turnaround per year.
- *Bounded alternative check:* attribution is Solomon's interpretation, not a controlled analysis. Mechanical-phase gaps
  of 5 days are attributed to execution.
- *Reversal:* evidence that operational-phase gaps are driven by unit design rather than planning.
- *Materiality:* medium. It is direct H-000 support.
- *Uncertainty basis:* single benchmarker blog from 2019.

**P02-c07. The largest pool is valued by other owners' shadow prices**
- *Type:* causal (mechanism).
- *Statement:* Pool 1, the largest, is valued by shadow prices of constraints owned by other functions. The RFS export
  exclusion (40 CFR 80.1407(f)) creates a commercial × compliance coupling worth up to about $6–15/bbl of obligated
  product at 2026 RIN prices if omitted from netback comparison.
- *Evidence:* E067, E081 light-crude case, X36, X24–X26.
- *Inference:* arithmetic.
- *Assumptions:* RIN price $1.0–2.4; a 14–16% total standard [DER].
- *Bounded alternative check:* most refiners' LPs may already include RVO in netbacks. If so, this is a mechanism the gym
  must model, not an observed failure.
- *Reversal:* evidence that standard practice prices RVO into all product dispositions.
- *Materiality:* medium.
- *Uncertainty basis:* failure frequency unknown [U].

**P02-c08. S30's money is in its franchise**
- *Type:* quantitative estimate / design-relevant.
- *Statement:* For a 30 kb/d specialty refiner, the franchise premium ($42–105M/yr) is about the size of its EBITDA.
  Decision-capturable value is about $8–50M/yr ($0.8–4.8/bbl, higher per barrel than R200). It is dominated by
  qualification and retention, SRE (fuels-share dependent) and feedstock consistency. The required fidelity is a
  **customer-qualification state model plus product-property variance**, beyond R6's "keep simple" lubes/asphalt rung.
- *Evidence:* X09, E064, E081, R5 SRE decisions.
- *Assumptions:* slate split and premium ranges [U].
- *Bounded alternative check:* S30 economics could be mostly crude-differential driven, like a small fuels plant. Calumet
  SPS gross profit of $14/bbl with a specialty mix and DR's 40% premium-drop sensitivity argue against that.
- *Reversal:* specialty churn or premium data showing franchise risk below 5% of the premium.
- *Materiality:* high for owner intent E009.
- *Uncertainty basis:* mostly [U] inputs.

**P02-c09. Power drives simulator speed**
- *Type:* derivation, a forecast of requirements.
- *Statement:* Distinguishing policies needs about 1–2 refinery-years (blending), 25–50 (reliability, with ≥6–10-year
  episodes) and 300–2,000 (turnaround and capital) per policy pair. **Asset and capital pools therefore require ≥10³
  simulated refinery-years per machine-day, which is achievable only with multi-rate fidelity.**
- *Evidence:* §4, R6 fidelity ladder.
- *Assumptions:* σ values [U]; α = 0.05; power 0.8.
- *Bounded alternative check:* variance reduction (common random numbers, control variates) could cut n by 2–5×. That
  would not change the ordering.
- *Reversal:* measured σ from a prototype simulator differing by more than 3×.
- *Materiality:* high (U05, PQ-1, PQ-2).
- *Uncertainty basis:* assumed σ.

**P02-c10. Value is spread across clocks**
- *Type:* quantitative estimate.
- *Statement:* Capturable value splits about 25% hourly–daily, 40% monthly and 35% multi-year (§1, §4). No clock holds a
  majority, so a single-clock gym forfeits most of the value. For U03, any single-clock-first choice must be explicitly
  framed as a wedge.
- *Assumptions:* pool-to-clock allocation [U]; reliability decisions are weekly but realize their value over years.
- *Alternative check:* with high octane value the daily share could reach about 35%, still short of a majority.
- *Reversal:* a credible re-estimate placing more than 50% in one clock.
- *Materiality:* medium-high. *Uncertainty:* compounding of pool ranges.

**P02-c11. Capture rate must not be rewarded**
- *Type:* observation.
- *Statement:* Capture percentages (MPC 105% FY2025 and 114% Q4; PSX 99% Q2 2025, X03, X04) are dominated by market
  structure, so the gym must not reward capture rate as a decision KPI.
- *Alternative check:* capture also embeds decision effects, which only a simulator counterfactual can separate.
- *Reversal:* a disclosed decomposition attributing most capture variance to controllables.
- *Materiality:* medium. *Uncertainty:* qualitative.

**P02-c12. Gross RIN obligation is mostly not controllable**
- *Type:* quantitative / causal.
- *Statement:* R200's gross RVO is about $335–890M/yr ($4.8–12.7/bbl), but it is largely passed through to wholesale
  prices. The controllable mean is about $5–30M/yr [U]. SRE matters only at or below 75 kb/d (X24–X27, X06; standard
  14–16% [DER]).
- *Alternative check:* pass-through can be imperfect in thin regional markets (Lade & Bushnell; Li & Stock, via X24).
- *Reversal:* evidence of incomplete wholesale pass-through in 2024–26.
- *Materiality:* medium. *Uncertainty:* conflicting RIN quotes.

**P02-c13. Energy is mid-tier**
- *Type:* quantitative estimate.
- *Statement:* Energy spend at R200 is about $119–179M/yr, but VaS is only $15–35M and capturable $4–15M. That puts it
  below tier A, because much of the EII gap is configurational (X19, X20, X21 [U], X22).
- *Alternative check:* at gas of $6+/MMBtu the pool roughly doubles and could enter tier A.
- *Reversal:* quartile EII data showing operational measures close more than 50% of the median-to-TQ gap.
- *Materiality:* medium. *Uncertainty:* EII bands come from a secondary deck.

---

## 7. NULL OR BLOCKED PARTS (competent null within the increment)

- **Within-tier ranking is blocked.** I cannot strictly order crude, reliability and blending. The decisive missing data
  is a single benchmark population reporting median-to-TQ gaps for all three in $/bbl. Solomon holds this but publishes
  only marketing excerpts.
- **H-000 quantitative attribution is blocked.** The decisive missing data is plant backcast logs with root-cause tags
  (stale or unshared constraint / model error / execution / market) across several refineries.
- **Unverifiable pools.** Catalyst (pool 7), demurrage and nominations (part of 8), and the S30 rows are mostly [U].
  Decisive data: catalyst spend per bbl from 10-K cost breakdowns (rarely disclosed), port laytime statistics, and
  specialty churn and premium distributions.
- **Not estimated.** Pool 11 is not estimated in $/yr. That is deliberate (low-frequency, per-decision NPV), not a gap.

---

## Sources (all accessed 2026-11-27)

- X01 Valero 2025 FY results and call: margin $12.29/bbl; cash opex $5.3/bbl [CO, snippet].
  https://www.ogj.com/general-interest/companies/news/55354182/valeros-refining-segment-drives-higher-2025-earnings ;
  https://www.roic.ai/quote/VLO/transcripts/2025-year/4-quarter
- X02 Valero 1Q26 guidance: 2026 capital $1.7B, sustaining about $1.4B including turnarounds and catalyst [CO, snippet].
  https://s23.q4cdn.com/587626645/files/doc_earnings/2026/q1/generic/VLO-Guidance-1Q26.pdf
- X03 MPC 4Q 2025 release: capture 105% FY and 114% Q4; opex $5.70/bbl; Q4 turnaround $410M; 2026 guide $1.35B [CO,
  snippet]. https://s2.q4cdn.com/142437514/files/doc_financials/2025/q4/MPC-4Q-2025-Earnings-Release.pdf
- X04 PSX Q2 2025: capture 99%; controllable cost $5.46/bbl [CO, snippet].
  https://www.businesswire.com/news/home/20250725262078/en/Phillips-66-Reports-Second-Quarter-Results
- X05 HF Sinclair FY2025: opex $7.67/bbl; Q4 SRE +$313M [CO, snippet].
  https://www.businesswire.com/news/home/20260218265777/en/HF-Sinclair-Reports-2025-Fourth-Quarter-and-Unaudited-Full-Year-Results-and-Announces-Regular-Cash-Dividend
- X06 CVR Energy: Q3/Q4 2025 net RIN $4.45 and $4.49/bbl; Wynnewood SRE benefit $488M [CO, snippet].
  https://www.fool.com/earnings/call-transcripts/2026/04/21/cvr-energy-cvi-q4-2025-earnings-transcript/ ;
  https://www.businesswire.com/news/home/20250828083276/en/CVR-Energy-Provides-Update-After-Latest-U.S.-EPA-Small-Refinery-Exemption-Decision
- X07 PBF 2025 RIN about $680M [secondary analysis site, U]. https://www.panabee.com/news/pbf-energy-earnings-2025-annual
- X08 Par Pacific Q4/FY2025: Hawaii price lag +$0.40/bbl; Wyoming FIFO −$2.49/bbl; deferred turnaround $101.2M [CO,
  snippet]. https://www.parpacific.com/press-releases/par-pacific-reports-fourth-quarter-and-2025-results
- X09 Calumet Q4/FY2025: SPS adjusted gross profit $14.13/bbl; 67,433 b/d; adjusted EBITDA $291.8M; Shreveport
  turnaround about $30M working-capital release [CO, snippet].
  https://www.barchart.com/story/news/465354/calumet-reports-fourth-quarter-and-fiscal-year-2025-results ;
  https://www.nasdaq.com/articles/calumet-cuts-debt-and-grows-q2-earnings
- X10 McKinsey, "The case for doubling down on refinery reliability now": $20–50M/yr mid-size median vs TQ; $6–12/bbl
  outage margin uplift [CONS, snippet; fetch timed out].
  https://www.mckinsey.com/industries/oil-and-gas/our-insights/the-case-for-doubling-down-on-refinery-reliability-now
- X11 Solomon case: net gap $34M (2020) → $20M (2021); mechanical downtime −41% [BENCH, fetched].
  https://www.solomoninsight.com/resources/refinery-operator-increases-mechanical-availability,-reduces-34m-usd/yr-gap-in-lost-production-by-14m-usd-in-1-year
- X12 Solomon case (2023-09-12): $24M/yr potential; 90% no/low-capital; >60% reactive maintenance; Q4→Q2 mechanical
  availability [BENCH, fetched].
  https://www.solomoninsight.com/resources/newly-acquired-underperforming-refinery-improves-to-second-quartile-performance-with-savings-of-24m-usd/yr
- X13 Solomon blog (2019-10-24): TADI 111.9% average vs 79.2% better performers; operational phases 90% vs 129%; >30%
  (≈12 d) reduction from planning and coordination [BENCH, fetched].
  https://www.solomoninsight.com/blog/refiners-should-focus-on-both-operational-mechanical-phases-of-turnarounds-to-reduce-downtime
- X14 Seiver (Valero) & Stefurak (Honeywell), "Strategies for Achieving Optimal Gasoline Blending", quoting Solomon June
  2010: >$0.55/bbl average vs TQ, >$1.30/bbl bottom vs TQ; blending >50% of APC savings, >$20M/yr [BENCH via VEND,
  fetched PDF].
  https://process.honeywell.com/content/dam/process/en/documents/document-lists/doc-list-refining-case-studies/WhitePaper_Valero_OptimizedGasolineBlending.pdf
- X15 Seiver, "Minimising gasoline specification give-away", PTQ 2015: ≥0.5 ON and 0.4 psi; $1.20/ON-bbl; $1.00/psi-bbl
  [practitioner, fetched]. https://www.digitalrefining.com/article/1001209/minimising-gasoline-specification-give-away
- X16 Knudsen (Statoil) & Maleki (Frontline Systems), HP Oct 2015: active crude selection $0.5–1/bbl vs passive [VEND
  co-author, preview fetched].
  https://www.hydrocarbonprocessing.com/magazine/2015/october-2015/special-report-process-control-and-information-systems/improve-refinery-margins-with-new-crude-selection-concept
- X17 K. Y. Wan (Trindent), HP May 2024: assay QC "tens of cents per barrel" [CONS, snippet].
  https://read.nxtbook.com/gulf_energy_information/hydrocarbon_processing/may_2024/po_wan_trindent_consulting_.html
- X18 McKinsey, value-chain optimization: "at least 50 cents to $1 per barrel" [CONS, snippet; fetch timed out].
  https://www.mckinsey.com/industries/oil-and-gas/our-insights/improving-refinery-margins-through-value-chain-optimization
- X19 EIA, Fuel Consumed at Refineries (U.S., annual): 2024 still gas 213,576 kbbl; natural gas 1,031,147 MMcf; purchased
  electricity 43,640 GWh; purchased steam 104,116 Mlb; catalyst coke 70,837 kbbl [GOV, fetched].
  https://www.eia.gov/dnav/pet/pet_pnp_capfuel_dcu_nus_a.htm
- X20 Worrell & Galitsky, LBNL-56183 (2005): energy ≈ half of cash opex; ≈20% economic efficiency potential [GOV-lab,
  snippet]. https://eta-publications.lbl.gov/publications/energy-efficiency-improvement-and-6 ;
  https://escholarship.org/uc/item/15w780mf
- X21 Solomon EII 2024 quartile bands 56–78 / 78–86 / 86–98 / 98–147, from a secondary refiner deck surfaced in search.
  URL not pinned [U].
- X22 CONCAWE (2012): energy ≈60% of EU refinery cash opex [industry, snippet]. https://www.concawe.eu/?p=27734
- X23 EU refining fitness check (2015): 25th–75th percentile spread $2.1 → $4.8/bbl [industry, snippet].
  https://www.slideshare.net/KoenSlegers/refining-forum-15062015-results-refining-fitness-check
- X24 Knittel, Meiselman & Stock, JAERE 4(4) 2017: wholesale RIN pass-through pooled 1.01 (SE 0.12), within 2 business
  days [ACAD, snippet]. https://www.nber.org/papers/w21343.pdf
- X25 EPA Set 2 fact sheet EPA-420-F-26-007: 2026/2027 total 26.81/27.02 B RINs including 0.99/1.04 SRE reallocation
  [GOV, fetched PDF]. https://www.epa.gov/system/files/documents/2026-03/set-2-detailed-fact-sheet.pdf
- X26 EIA Today in Energy (2026-06-10): D4 $2.41, D6 $2.37 as of 2026-06-04 [GOV, fetched].
  https://www.eia.gov/todayinenergy/detail.php?id=67765
- X27 Fastmarkets (Oct 2026): D6 about 176–181¢, D4 about 194.75¢ [trade press, snippet].
  https://www.fastmarkets.com/insights/d6-rins-fall-further-than-d4-as-the-conventional-balance-looks-more-comfortable/ .
  Argus: 100–110¢ "since October", **conflicting** [trade press, snippet].
  https://www.argusmedia.com/en/news-and-insights/latest-market-news/2771328-viewpoint-rin-market-awaits-us-policy-clarity
- X28 AIChE 2019 Spring Meeting 47b: hydrocarbon-loss programs $2–10M/yr for an average refinery [practitioner,
  snippet].
  https://aiche.org/conferences/aiche-spring-meeting-and-global-congress-on-process-safety/2019/proceeding/paper/47b-mass-balance-and-loss-control-study-process-identify-and-quantify-losses-refinery-and-best
- X29 Emerson citing Solomon: below-TQ refineries see "2–14% more downtime"; a 250 kb/d lower-quartile refinery spends
  $10–30M/yr more on maintenance [BENCH via VEND, snippet; not confirmed on the fetched Emerson page, U].
  https://emerson.com/en-us/industries/automation/downstream-hydrocarbons/refining/refinersguide/ensuring-refinery-reliability
- X31 OGJ: Sunoco Sarnia blending optimization $0.08/bbl [press/VEND, snippet].
  https://www.ogj.com/home/article/17242543/blend-control-system-all-but-eliminates-reblends-for-canadian-refiner
- X33 Planning-process slide deck: "10–15c/bbl" from improved planning, unsourced [U, snippet].
  https://www.slideshare.net/aruncs28/22-the-planning-processppt
- X34 Tanker earnings 2025 (Aframax TCE about $23–49k/d; MR $19–36k/d), used as a demurrage-rate proxy [trade press,
  snippet, U]. https://www.hellenicshippingnews.com/tanker-market-fragmented-with-performance-varying/
- X36 40 CFR 80.1407(f): exported gasoline and diesel excluded from RVO volume [GOV, snippet].
  https://www.ecfr.gov/current/title-40/chapter-I/subchapter-C/part-80/subpart-M/section-80.1407
- Internal: DR (E060–E081; worked stress tests are illustrative). R6 §5, §7.3–7.5, §8 and the fidelity ladder (several
  parameters [R]). R5 (SRE decisions of 2025-08-22; hindcast HC-11).
