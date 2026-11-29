# R2_cc_1 disposition: Parts III and IV (files 03–07)

- **Review:** `planning/reviews/R2_cc_1.md` (23 proposals: 0 critical, 11 high, 10 medium, 2 low).
- **Integrator scope:** `planning/plan_parts/03_partIII_a.md` (§13–§15), `04_partIII_b.md` (§16–§19),
  `05_partIII_c.md` (§20–§23), `06_partIII_d.md` (§24–§27) and `07_partIV.md` (§28–§33). No other part file was
  edited. Backups exist at `planning/plan_parts/.bak_pre_dref/*.pre_R2`.
- **Guards verified:**
  - Headings (`# PART`, `## <n>.`, `###`) in `03`–`07`: 0 diffs against `.pre_R2`.
  - Refusal codes: 0 new codes minted (canonical registry remains `12_partIX.md` §60.9).
  - Round-1 resolutions preserved: RFS additive cost `$18.8/bbl` (`07` §30.4), E10 RVP `7.49 psi` (`03` §14.10), RVO
    gross `$311–942M` (C076), Class-9 role-order conflict rule with `702 same_tick_conflict` (`06` §25.4), and
    `RightsLabel` single home (`07` §28.10).
  - Spine alignment (`planning/PLAN_SPINE.md` §3, §6 ADR-018..028, §9 FE-01..33): 0 contradictions; 0 lead questions.
- **Counts:** applied 23 · partially applied 0 · rejected 0 · lead question 0 · other part only 0. Every Parts III–IV
  portion went in; out-of-scope mirrors in Parts V, VI, VII, X and XI are listed under Cross-part follow-ups with exact
  quoted anchors.

## 1. Disposition per proposal

| ID | Sev. | Verdict | Reason (one line) | Sections touched |
|---|---|---|---|---|
| R2-cc_1-01 | high | applied | CrudeTrader cannot be graded on its own planner P*; switched KPI to `P*_truth` recomputed in `forl-arena` (V) plus diagnostic `cvc_miscalibrated` | 03 §15.8 |
| R2-cc_1-02 | high | applied | Resolved three-way disclosed-L0 conflict (03/04/06): shared model form, θ* parameter offsets through T-SP-GAP and `IdentCert`, `parameter_gap_only`, no model-form credit | 03 §13.4, §13.13; 04 §16.1, §16.2.8, §17.4; 06 §24.0, §24.3, §24.13 |
| R2-cc_1-03 | high | applied | Added `HtService::FccGasoline` (6 services) with HDS/olefin selectivity, mercaptan floor, ΔRON/ΔMON and `G-PS-09`, matching App. J.1 R200 and DR | 04 §16.2.1, §18.1, §18.2 |
| R2-cc_1-04 | high | applied | Added non-RFS program cost `PC`, own-rack D6 `RINsep` (`$5.04–7.52/bbl` E10), `INV-MKT-09`, and all four `T_*` definitions; tightened E10 0.9× petroleum-fraction RVO and fixture basis | 07 §29.3 |
| R2-cc_1-05 | high | applied | Fixed inverted phasing: CFR-CA M1 fixture-only until a Canadian archetype enters; LCFS/Cap-and-Invest pulled to M1 if `G-REG-03` admits a CA/WA outlet | 06 §24.8, §24.11; 07 top map, §30.5, §30.8 |
| R2-cc_1-06 | high | applied | Moved CVC incremental solves onto multiperiod `ProcessingWindow` with arrival-month state, forward prices, `committed` base parcels, and `INV-CVC-03` auditability | 03 §15.8, §15.10 |
| R2-cc_1-07 | high | applied | Split REVEALED-SLATE into crude-only, intermediates (`FeedKind`), and domestic (PSM `crq`) arms; grounded HC-24's split in RR5 HC-24 (>half unfinished oils; ~200 kb/d crude [U]) | 03 §15.9 |
| R2-cc_1-08 | high | applied | Added `IdentDesign` (`Passive`, `WithTests`), `IdentVerdict::IdentifiableWithTest`, and `G-SR-IDENT-TEST` so `TestRun` VOI maps to certified gap claims | 06 §24.7, §24.11 |
| R2-cc_1-09 | high | applied | Split timing shift (`DC-CAT-TA-TIME`, proposed; ±Δ ≤ Δ_max with hazard Δ < δ) from interval/scope deferral (`DC-CAT-TA`); added C072 price-exposure caveat and §32.5 pointer | 05 §21.11, §21.12; 07 §32.5 |
| R2-cc_1-10 | high | applied | Made `G-SP-04` configuration-aware (`FuelsCrack` bottoms outlet) and directional (H₂ binding on both slates passes); folded `G-PS-05` into `G-SP-04` | 03 §13.10; 04 §18.8; 06 §24.11 |
| R2-cc_1-11 | high | applied | Added agent-visible `LeverRungMap` and `G-SP-LEVER` to replace undefined "L1 by need" on HCU, visbreaker, SDA and alky | 04 §17.1, §17.4, §17.6, §17.7, §17.10; 06 §24.3, §24.11 |
| R2-cc_1-12 | med | applied | Added `cap`, `credits` and `ComplianceAccount` so `AnnualAverage` limits (Tier 3 sulfur, benzene) bind multiperiod rather than per batch; added `G-REG-04` (below cap) | 05 §20.6; 07 §30.2, §30.6 |
| R2-cc_1-13 | med | applied | Added typed `resolve: Vec<ResolvingAction>` and `G-CVC-01` for CVC 204; harmonized lower-edge `PriceTo` to `$81.35` (`$0.55/bbl`, `$330k`) per R2-cc_1-14 | 03 §15.8, §15.10 |
| R2-cc_1-14 | med | applied | Recomputed CVC degenerate coker-λ range including quality-risk λ dependence: `[82.00, 83.00]` (width `$1.00` vs old `$0.70`, 30% too narrow) | 03 §15.8 |
| R2-cc_1-15 | med | applied | Recomputed tank fill-order path: `w = 0.298` fails `w > 0.64` regardless of order; heavy-first cuts incompatible transient 11× (7.5 vs 82.5 kbbl) but cannot clear flag | 05 §20.3 |
| R2-cc_1-16 | med | applied | Harmonized §13.9 (single home) and §25.8 across n = 180 (8.5 s), interim 100 (36 s), and n = 920 (≥ 107.5 s kernel-only); separated daily LPs from BL-LP's 12 monthly solves | 03 §13.9; 06 §25.8 |
| R2-cc_1-17 | med | applied | Scoped accounting neutrality to pre-tax skill; added `cash_tax` column (`$12.6M` 2027 deferral at 21%, reversed in 2028; tax-LIFO bars LCM [U: IRC §472(b)(2)]) | 07 §31.1, §31.3, §31.11 |
| R2-cc_1-18 | med | applied | Deduplicated `Obligation` into `forl-contract` §29.7 (single home) with `DueRule`, `LimitSpec`, `certifier` and `status`; §22.5 now points there | 05 §22.5; 07 §29.7 |
| R2-cc_1-19 | med | applied | Deduplicated giveaway example to §20.6 (single home), struck erroneous `FACT-derived` label (ADR-021), and kept §24.10's unique `n = 6` vs `n = 3` power line | 03 §13.6; 06 §24.10(a) |
| R2-cc_1-20 | med | applied | Distinguished 15 ppm US ULSD per-gallon standard [U until G-REG-01 loads 40 CFR 1090] from a 10 ppm refinery target covering pipeline pickup (the giveaway margin) | 04 §18.2 |
| R2-cc_1-21 | med | applied | Unified `PlannerModel.receipt` on `FitReceipt` (single home §24.5), separating it from §13.7's unit-card `CalibrationReceipt` | 03 §13.6; 06 §24.5 |
| R2-cc_1-22 | low | applied | Fixed processing-gain arithmetic to match the stated 6% (RR6 L1183): `200,000 × $90 × 6% = $1.08M/day` (≈ `$1.1M/day`), not 5% (`$0.90M/day`) | 03 §13.2 |
| R2-cc_1-23 | low | applied | Fixed HT ageing wording: `+3.4 °C` takes `3.4/3 = 1.1` to `3.4/0.5 = 6.8` months at `0.5–3 °C/month` (exact `3.42 °C` → `1.14–6.84` months), not "inside ... for a month or so" | 04 §18.2 |

## 2. Recomputations

Every disputed number and new TOY sizing was recomputed independently in Python before editing:

| # | Quantity | Formula / inputs | Recomputed value | Verdict |
|---|---|---|---|---|
| 1 | D6 RIN separation per bbl of E10 and BOB (`R2-cc_1-04`) | E10 = 10 vol% ethanol × 42 gal/bbl = `4.20` D6 RINs/bbl finished E10; per bbl BOB = `4.20 / 0.9 = 4.6667` RINs/bbl BOB. Prices: `$1.20` (TOY §30.4) and `$1.79` [U]. 100 kb/d BOB = `466,667` RINs/d | Finished E10: **`$5.04/bbl`** (`$1.20`) and **`$7.52/bbl`** (`$1.79`). BOB basis: **`$5.60/bbl`** (`$560,000/d`, **`$204.40M/yr`**) and **`$8.35/bbl`** (`$835,333/d`, **`$304.90M/yr`**) | Confirmed; tightened E10 fixture to separate finished-E10 vs BOB volume basis and noted 0.9× petroleum-fraction RVO on E10 |
| 2 | Non-RFS CA program sizing (`R2-cc_1-05`) | Cap-and-Invest [U]: `8.887 kg CO₂/gal × 42 / 1000 = 0.3733 t/bbl` × `$25–30/t`; LCFS [U]: `15 g/MJ × (119.5 × 42 = 5,019 MJ/bbl) / 10⁶ = 0.0753 t/bbl` × `$60/t` | Cap-and-Invest **`$9.33–11.20/bbl`** + LCFS **`$4.52/bbl`** = **`$13.85–15.71/bbl`** (`$14–16/bbl`) | Confirmed |
| 3 | CVC P* range width and `PriceTo` (`R2-cc_1-13`, `-14`) | Base `P* = 88.90 + 0.35 − 3.10 − 1.45 − 1.80 − 0.40 = 82.50`. Base coker `λ = 0.95`, range `[0.60, 1.30]` (`∓0.35`). Quality risk `= draws × λ = 0.40` → `draws = 0.40 / 0.95 = 0.42105`. Over `[0.60, 1.30]`, QR runs `0.2526–0.5474` (`∓0.1474`). Best alternative headroom `0.40`, `δ = 0.25` → need `D_i < P* − 0.65` | `P*_low = 82.50 − 0.35 − 0.1474 =` **`82.0026`** (`82.00`), `P*_high =` **`82.9974`** (`83.00`), width **`$0.995 ≈ $1.00`** vs old `$0.70` (old is **29.6%** too narrow). `PriceTo` point = `82.50 − 0.65 =` **`$81.85`** (`$0.05/bbl`, `$30k` on 600 kbbl); corrected lower edge = `82.00 − 0.65 =` **`$81.35`** (`$0.55/bbl`, **`$330k`** on 600 kbbl; exact `$328.4k` from `82.0026`), replacing old `$81.50` | Confirmed; harmonized `-13` to **`$81.35`** |
| 4 | Processing gain 6% vs 5% (`R2-cc_1-22`) | RR6 L1183 ("roughly 6%"); 200 kb/d × `$90/bbl` | At 5%: `$900,000/d` (`$0.90M/d`). At 6%: **`$1,080,000/d`** (**`$1.08M/d`**, ≈ `$1.1M/d`) | Confirmed |
| 5 | Hydrotreater ageing band (`R2-cc_1-23`) | `E = 100 kJ/mol`, `E/R = 12,027.2 K`, `T₁ = 623.15 K`, `a = 0.9` → `T₂ = 626.57 K`, `ΔT = 3.42 °C` (`3.4 °C`); RR6 L610 band `0.5–3 °C/month` | `3.4 / 3.0 =` **`1.13 months`**, `3.4 / 0.5 =` **`6.80 months`** (exact `3.42`: `1.14–6.84 months`) | Confirmed |
| 6 | Tank fill-order compatibility (`R2-cc_1-15`) | 30 kbbl light heel (`S_BN = 45, I_N = 20`), +300 kbbl light (`45, 20`), +140 kbbl heavy (`95, 55`). `S_BN,mix = 45 + 50w`; `I_N,max = 55`; 1.4× margin `= 77` | End state `w = 140/470 = 0.2979`, `S_BN,mix = 59.89` (R1-agy_1-23 preserved). Compatible iff `w > 0.20`; clears 1.4× iff `w > 0.64` (total light `< 78.75 kbbl`, extra light `< 48.75 kbbl`). Incompatible transient `0 < w ≤ 0.20`: heavy-first = `30 × 0.2/0.8 =` **`7.50 kbbl`**; light-first = `330 × 0.2/0.8 =` **`82.50 kbbl`** (**`11.0×`**) | Confirmed; noted light heel still leaves the 7.5 kbbl initial transient even at `w > 0.64` |
| 7 | Binding compute budget (`R2-cc_1-16`) | `n = 180`: `193.5 µs × 8,760`; interim `100 ry/core-hr`; `n = 920`: `12,277 µs × 8,760`; daily LPs `365 × 10–100 ms`; monthly BL-LP `12 × 10–100 ms` | `n = 180`: `1.70 s` kernel (`2,124 ry/ch`), **`8.48 s`** at ×5. Interim 100: **`36.0 s/ry`**. `n = 920`: **`107.55 s`** kernel (`33.5 ry/ch`), **`537.7 s`** at ×5. Daily LPs: **`3.65–36.50 s/yr`**; monthly BL-LP: **`0.12–1.20 s/yr`** | Confirmed |
| 8 | FCC post-treater TOY sizing (`R2-cc_1-03`) | 40 kb/d post-treater, 0.4 RON saved, 100 kb/d gasoline pool, `$3.5/ON-bbl` | `0.4 × 40/100 = 0.16 ON` → `0.16 × 3.5 × 100,000 =` **`$56,000/d`** (**`$20.44M/yr`**) | Confirmed |
| 9 | Turnaround timing shift TOY (`R2-cc_1-09`) | 70 kb/d FCC × 40 d × `$3–5/bbl` [U] | **`$8.4–14.0M/event`** | Confirmed |
| 10 | LIFO cash-tax TOY (`R2-cc_1-17`) | 2027 reserve `$60.0M` × 21% federal rate [U on state]; 2028 FIFO end `$228M` vs pre-LCM LIFO `$266M` (`−$38M` reserve; Δreserve `−$98M`) | 2027 deferral **`$12.60M`**; 2028 decrement + price fall reverse it (tax-LIFO bars LCM write-downs [U: IRC §472(b)(2)]) | Confirmed |

## 3. Cross-part follow-ups

Anchors below were verified against the live part files on 2026-11-28 (note that Parts V–VII were being integrated in
parallel; re-verify line context before applying).

### FU-1 · `planning/plan_parts/08_partV.md` §35.2 — CrudeTrader priced KPI (`R2-cc_1-01`)
- **Target file:** `planning/plan_parts/08_partV.md`
- **Anchor:**
  ```markdown
  | CrudeTrader | — / daily, monthly | accept/decline spot cargo; sell surplus; term contracts; nominations; stylized hedges; **buy assay** | DC-CRUDE, DC-SPOT, DC-HEDGE, DC-NOM (DC-NOM-AFFIDAVIT is a principal act, FE-14) | credit limits; contract terms; compatibility before commingling (E066); position limits (C066) | delivered cost vs P* (E067); assay-surprise cost; demurrage | M1 |
  ```
- **Replacement:**
  ```markdown
  | CrudeTrader | — / daily, monthly | accept/decline spot cargo; sell surplus; term contracts; nominations; stylized hedges; **buy assay** | DC-CRUDE, DC-SPOT, DC-HEDGE, DC-NOM (DC-NOM-AFFIDAVIT is a principal act, FE-14) | credit limits; contract terms; compatibility before commingling (E066); position limits (C066) | delivered cost vs **P*_truth** (recomputed on θ* by `forl-arena`, §15.8; diagnostic `cvc_miscalibrated` never a reward term); assay-surprise cost; demurrage | M1 |
  ```

### FU-2 · `planning/plan_parts/08_partV.md` §35.5 — `WakeTrigger::ObligationDue` (`R2-cc_1-18`)
- **Target file:** `planning/plan_parts/08_partV.md`
- **Anchor:**
  ```rust
                         OrderExpiring { order: StandingOrderId }, OrderFallbackFired { order: StandingOrderId } }
  ```
- **Replacement:**
  ```rust
                         OrderExpiring { order: StandingOrderId }, OrderFallbackFired { order: StandingOrderId },
                         ObligationDue { obligation: ObligationId } /* fired at due − draft lead time (§29.7, IW-24) */ }
  ```

### FU-3 · `planning/plan_parts/08_partV.md` §35.6 — `TestRun` VOI tied to `IdentifiableWithTest` (`R2-cc_1-08`)
- **Target file:** `planning/plan_parts/08_partV.md`
- **Anchor:**
  ```markdown
  - A purchase that changes no decision has VOI = −price and shows up in the conduct columns.
  ```
- **Replacement:**
  ```markdown
  - A purchase that changes no decision has VOI = −price and shows up in the conduct columns. For `TestRun` purchases,
    gap-learning claims (BET-04) count only on parameters marked `IdentifiableWithTest` in `IdentCert` (§24.7), and the
    `TestRun` VOI column is that lever's measurement (`G-SR-IDENT-TEST`).
  ```

### FU-4 · `planning/plan_parts/08_partV.md` §38.5 — Turnaround timing shift row (`R2-cc_1-09`)
- **Target file:** `planning/plan_parts/08_partV.md`
- **Anchor:**
  ```markdown
  | Turnaround/capital | none stated | "300–2,000 per policy pair" | — | **Not reproducible** (C072); no claim |
  ```
- **Replacement:**
  ```markdown
  | Turnaround timing shift (`DC-CAT-TA-TIME`, proposed; ±Δ ≤ Δ_max, scope/interval fixed, §21.11) | TOY `$8.4–14M/event` [U]; price-driven window margin | Battery-dependent (CRN-paired like planning levers, subject to C072 price-exposure caveat) | Battery-dependent | Price-driven; activation per §38.5 rule at M4 (hazard Δ < δ) |
  | Turnaround interval/scope & capital (`DC-CAT-TA`, `DC-CAPEX`) | none stated | "300–2,000 per policy pair" | — | **Not reproducible** (C072); no claim |
  ```

### FU-5 · `planning/plan_parts/09_partVI.md` §42.8 — Sitrep serves `LeverRungMap` and CVC `resolve` actions (`R2-cc_1-11`, `R2-cc_1-13`)
- **Target file:** `planning/plan_parts/09_partVI.md`
- **Anchor:**
  ```markdown
  - **Wake deltas (IW-13).** Each wake opens with "since your last wake": new observations, plus the open cards,
    standing orders and passports they invalidate, from a dependency index that links cards and orders to the
    observations and passports they cite.
  ```
- **Replacement:**
  ```markdown
  - **Wake deltas (IW-13).** Each wake opens with "since your last wake": new observations, plus the open cards,
    standing orders and passports they invalidate, from a dependency index that links cards and orders to the
    observations and passports they cite. Sitrep also serves the world's `LeverRungMap` (§24.3, `G-SP-LEVER`) and,
    for any `Unresolved` (204) CVC, its typed `resolve` actions with EVSI or Δheadroom (§15.8, `G-CVC-01`).
  ```

### FU-6 · `planning/plan_parts/09_partVI.md` §44.6 — Register `DC-CAT-TA-TIME` (`R2-cc_1-09`)
- **Target file:** `planning/plan_parts/09_partVI.md`
- **Anchor:**
  ```markdown
  | DC-CAT-TA | catalyst change-out; turnaround timing and scope | 0–1 | 3 | C | A1–A2 | — | never | HA-MOC-APPROVE; HA-PSSR; HA-PTW-ISSUE | none |
  ```
- **Replacement:**
  ```markdown
  | DC-CAT-TA-TIME (proposed, §21.11–§21.12) | turnaround timing shift (±Δ ≤ Δ_max inside a fixed cycle, scope and interval fixed; hazard Δ computed below δ) | 1 | 2–3 | C | A1–A2 | — | never | HA-MOC-APPROVE | none |
  | DC-CAT-TA | catalyst change-out; turnaround interval and scope | 0–1 | 3 | C | A1–A2 | — | never | HA-MOC-APPROVE; HA-PSSR; HA-PTW-ISSUE | none |
  ```

### FU-7 · `planning/plan_parts/10_partVII_appI.md` §52.2–§52.3 — REVEALED-SLATE commodity arms and HC-24 note (`R2-cc_1-07`)
- **Target file:** `planning/plan_parts/10_partVII_appI.md`
- **Anchor 1 (§52.2):**
  ```markdown
     - the response `Δh_i`, the change in site *i*'s heavy share of imported crude over the window;
  ```
- **Replacement 1:**
  ```markdown
     - the response `Δh_i`, the change in site *i*'s heavy share of imported **crude** lines only (EIA-814 product code
       [U on field]), with a separate **intermediates arm** (unfinished oils, residual fuel oil, VGO against `FeedKind`
       cards, §15.7) and a **domestic arm** on PADD-month PSM `crq` (`SRC:EIA-04`) (§15.9);
  ```
- **Anchor 2 (§52.2):**
  ```markdown
       otherwise HC-24 (Russia 2022, a blanket ban) is the primary window and HC-13 is reported as OFAC-confounded **[U]**;
  ```
- **Replacement 2:**
  ```markdown
       otherwise HC-24 (Russia 2022, a blanket ban — chiefly an intermediates-arm shock because >half of the ~672 kb/d
       total petroleum volume was unfinished oils and only 3% of US crude imports, ~200 kb/d [U], RR5 HC-24, entering
       the crude arm at its crude volume only; §15.9) is the primary intermediates/unconfounded window and HC-13 is
       reported as OFAC-confounded **[U]**;
  ```
- **Anchor 3 (§52.3):**
  ```markdown
  | 24 | Russia import ban, 2022-03-08 | Russia = 8% of 2021 US petroleum imports; 25 days of distillate supply in Oct 2022 | EIA-08, FED-15, EIA-03 | 2 | ban date | slate shifts; PADD 1 distillate |
  ```
- **Replacement 3:**
  ```markdown
  | 24 | Russia import ban, 2022-03-08 | Russia = 8% of 2021 US petroleum imports (20% of products, 3% of crude, >half unfinished oils, RR5 HC-24); 25 days of distillate supply in Oct 2022 | EIA-08, FED-15, EIA-03 | 2 | ban date | intermediates-arm and crude-arm slate shifts (§15.9); PADD 1 distillate |
  ```

### FU-8 · `planning/plan_parts/13_partX.md` §66.4 and §66.9 — Register new gates and update G-SP-04 / G-PS-05 / G-M1-REVEALED-SLATE (`R2-cc_1-03`, `-05`, `-07`, `-08`, `-10`, `-11`, `-12`, `-13`)
- **Target file:** `planning/plan_parts/13_partX.md`
- **Anchor 1 (§66.4 G-SP-04):**
  ```markdown
  | G-SP-04 | K | Light-sweet ↔ heavy-sour swap moves the binding constraints to H₂, SRU and coker as expected; one assay authority feeds every consumer (G-VV-RG3-04) | stop gym release | forl-assay, forl-flowsheet |
  ```
- **Replacement 1 (`R2-cc_1-10`):**
  ```markdown
  | G-SP-04 | K | On each M1 archetype, light-sweet → heavy-sour raises the summed shadow price of the sulfur chain (SRU, amine, H₂) and of the site's bottoms outlet (coker; on `FuelsCrack`, FCC-feed CCR/metals or fuel-oil sales), with ≥ 1 binding on heavy-sour (binding on both slates passes); G-VV-RG3-04 slack case unchanged; one assay authority feeds every consumer. Absorbs G-PS-05 as its sulfur-chain arm (§13.10, §18.8) | stop gym release | forl-assay, forl-flowsheet |
  ```
- **Anchor 2 (§66.4 G-M1-REVEALED-SLATE):**
  ```markdown
  | G-M1-REVEALED-SLATE | R | A pre-registered Spearman test of CVC `P*` on held-out EIA-814 months of site heavy-share changes, against capacity-only, ownership/licence/OFAC and transport baselines (FE-33). §52.2 is authoritative for the baselines and their data status (OFAC licence holders **[U]**; `SRC:FED-28` Jones Act status unknown); a baseline without a verified feed is never silently dropped | lift ≤ 0 → KILL-CVC | forl-archetype, forl-public |
  ```
- **Replacement 2 (`R2-cc_1-07`):**
  ```markdown
  | G-M1-REVEALED-SLATE | R | A pre-registered Spearman test of CVC `P*` on held-out EIA-814 **crude** lines only (separate intermediates arm against `FeedKind` cards for HC-24 unfinished oils/resid, plus a domestic PADD-month PSM `crq` arm, §15.9), against capacity-only, ownership/licence/OFAC and transport baselines (FE-33). §52.2 is authoritative for baselines and data status; a baseline without a verified feed is never silently dropped | lift ≤ 0 → KILL-CVC | forl-archetype, forl-public |
  ```
- **Anchor 3 (§66.9 G-CRUDE-01):**
  ```markdown
  | G-CRUDE-01 | §15 | M1 | P | Every Layer-A synthetic crude reproduces ORC-05/06/07/11 through the full §15.4 pipeline and carries its basis-card digest | that synthetic is not released to the gym | forl-assay |
  ```
- **Replacement 3 (`R2-cc_1-13`):**
  ```markdown
  | G-CRUDE-01 | §15 | M1 | P | Every Layer-A synthetic crude reproduces ORC-05/06/07/11 through the full §15.4 pipeline and carries its basis-card digest | that synthetic is not released to the gym | forl-assay |
  | G-CVC-01 | §15.8, §15.10 | M1 | K | Every CVC 204 carries ≥ 1 typed resolving action (`PriceTo`, `Purchase`, `Resize`, `DeferTo`) with a computed value; on seeded `Unresolved` fixtures an agent acting only on the top action resolves ≥ `StudyDecl`'s declared share | CVC 204 surface blocks release | forl-plan, forl-surface |
  ```
- **Anchor 4 (§66.9 G-PS-05 and G-PS-08):**
  ```markdown
  | G-PS-05 | §18.8 | M1 | K | On each M1 archetype the heavy-sour slate makes at least one SRU, amine or H₂ passport bind where the light-sweet slate binds none (the sulfur-chain arm of G-SP-04) | stop gym release (G-SP-04 rule) | forl-unitops, forl-flowsheet |
  | G-PS-08 | §18.9 | M1 | K | In a Planning battery, higher HT severity shortens time to end of run monotonically and moves the DC-CAT-TA date as the card predicts | HT levers leave the battery | forl-unitops, forl-integrity |
  ```
- **Replacement 4 (`R2-cc_1-03`, `-10`):**
  ```markdown
  | G-PS-05 | §18.8 | M1 | K | *Pointer to G-SP-04's sulfur-chain arm (§13.10)*: heavy-sour makes ≥ 1 SRU/amine/H₂ passport bind and raises their summed shadow price over light-sweet; H₂ binding on both slates passes (not a second gate) | G-SP-04 stop rule | forl-unitops, forl-flowsheet |
  | G-PS-08 | §18.9 | M1 | K | In a Planning battery, higher HT severity shortens time to end of run monotonically and moves the DC-CAT-TA date as the card predicts | HT levers leave the battery | forl-unitops, forl-integrity |
  | G-PS-09 | §18.2 | M1 | K | On an archetype with `HtService::FccGasoline`, relaxing the post-treater sulfur target lowers pool octane loss monotonically and moves the blend optimum | post-treater lever leaves the battery | forl-unitops, forl-stream |
  ```
- **Anchor 5 (§66.9 G-SR-IDENT):**
  ```markdown
  | G-SR-IDENT | §24.11 | M1 | K | Every world in a battery carries an `IdentCert` before freeze | battery does not freeze | forl-world |
  ```
- **Replacement 5 (`R2-cc_1-08`, `-11`):**
  ```markdown
  | G-SP-LEVER | §24.3, §24.11 | M1 | I | Every active lever has a `LeverRungMap` row; a lever whose curvature-bearing unit is at disclosed L0 must be `decision_only` or freeze is refused (forces HCU L1 promotion for conversion/mode levers) | battery freeze refused | forl-world, forl-arena |
  | G-SR-IDENT | §24.7, §24.11 | M1 | K | Every world in a battery carries an `IdentCert` evaluated on `Passive` and `WithTests` designs before freeze | battery does not freeze | forl-world |
  | G-SR-IDENT-TEST | §24.7, §24.11 | M1 | K | On a seeded world with one passive-unidentifiable gap, buying the listed `TestRun` reaches detection within τ and omitting it never does | `TestRun` stays priced with no gap claim | forl-world, forl-arena |
  ```
- **Anchor 6 (§66.9 G-REG-02):**
  ```markdown
  | G-REG-02 | §30.2 | M1 | I | A jurisdiction pack loads only if every `ParamKey` its units and products reference resolves (no `rule_parameter_missing` at season start) | season refused | forl-rulebook |
  ```
- **Replacement 6 (`R2-cc_1-05`, `-12`):**
  ```markdown
  | G-REG-02 | §30.2 | M1 | I | A jurisdiction pack loads only if every `ParamKey` its units and products reference resolves (no `rule_parameter_missing` at season start) | season refused | forl-rulebook |
  | G-REG-03 | §24.8, §30.5 | M1 | I | An archetype enters a scored battery only if every program in force at its declared sales destinations has a `Final` edition loaded (else restrict to uncovered outlets or swap on the IMP-1-failure path) | archetype leaves the battery | forl-rulebook, forl-archetype |
  | G-REG-04 | §30.2, §30.6 | M1 | K | `AnnualAverage` limits via `ComplianceAccount`: a fixture year with every batch above the average standard (but below the per-gallon cap) passes on banked credits and is refused without them | annual-average ABT lever disabled | forl-rulebook, forl-plan |
  ```

### FU-9 · `planning/plan_parts/gen_partXI/beads_b.txt` (`14_partXI.md` BD-122) — Configuration-aware G-SP-04 (`R2-cc_1-10`)
- **Target file:** `planning/plan_parts/gen_partXI/beads_b.txt` (regenerated into `14_partXI.md`)
- **Anchor (in `14_partXI.md` L950):**
  ```markdown
  | BD-122 | 1 | G-SP-04 swap-crude-slate acceptance | BD-120, BD-108 | Light-sweet ↔ heavy-sour moves binding constraints from naphtha/reformer to H₂/SRU/coker; every consumer's assay digest updates; zero stale caches. Liveness: a planted stale cached assay vector fails. | gate |
  ```
- **Replacement:**
  ```markdown
  | BD-122 | 1 | G-SP-04 swap-crude-slate acceptance | BD-120, BD-108 | Light-sweet → heavy-sour raises summed shadow price of sulfur chain (SRU/amine/H₂) and site bottoms outlet (coker, or FCC CCR/metals / fuel oil on `FuelsCrack`), ≥ 1 binding on heavy-sour (H₂ binding on both passes); G-VV-RG3-04 slack control unchanged; every consumer's assay digest updates; zero stale caches. Liveness: a planted stale cached assay vector fails. | gate |
  ```

## 4. Assemble check output

```text
$ cd planning/plan_parts && python3 assemble.py --check-only
01_part0_partI.md: 757 lines, 1 notes block(s)
02_partII.md: 1168 lines, 1 notes block(s)
03_partIII_a.md: 1194 lines, 1 notes block(s)
04_partIII_b.md: 1100 lines, 1 notes block(s)
05_partIII_c.md: 1243 lines, 1 notes block(s)
06_partIII_d.md: 1139 lines, 1 notes block(s)
07_partIV.md: 1423 lines, 1 notes block(s)
08_partV.md: 1729 lines, 1 notes block(s)
09_partVI.md: 1534 lines, 1 notes block(s)
10_partVII_appI.md: 2023 lines, 1 notes block(s)
11_partVIII.md: 673 lines, 1 notes block(s)
12_partIX.md: 1421 lines, 1 notes block(s)
13_partX.md: 1084 lines, 1 notes block(s)
14_partXI.md: 1350 lines, 1 notes block(s)
15_appendices.md: 1231 lines, 1 notes block(s)
appendix I: moved (373 lines) before Appendix J
renames: Docket→Gazette on 0 lines (10 lines kept for review); RightsSet→RightsLabel ×0
sections found 72; missing []; duplicates []; out-of-order []
appendices ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L']; missing []
parts ['# PART 0', '# PART I', '# PART II', '# PART III', '# PART IV', '# PART V', '# PART VI', '# PART VII', '# PART VIII', '# PART IX', '# PART X', '# PART XI']
total lines 19083, bytes 1810212
```

## 5. Agreement summary

- **Wholeheartedly agree:** `01` (P\*_truth scoring), `02` (disclosed-L0 θ\* reconciliation), `03` (FCC gasoline
  post-treater), `05` (G-REG-03 program phasing vs M1 archetypes), `06` (multiperiod CVC window, committed cargoes and
  INV-CVC-03), `07` (REVEALED-SLATE crude/intermediates/domestic arms; verified directly in RR5 HC-24), `08`
  (`IdentCert` trajectories and `TestRun` identifiability), `10` (configuration-aware G-SP-04 and G-PS-05 fold-in),
  `11` (`LeverRungMap` and G-SP-LEVER), `12` (`AnnualAverage` `ComplianceAccount` and G-REG-04), `14` (CVC λ range
  width), `15` (tank fill-order transient vs end-state math), `16` (compute budget across n = 180 / 100 / 920), `17`
  (LIFO cash-tax column apart from pre-tax skill), `18` (`Obligation` deduplication), `19` (giveaway deduplication and
  ADR-021 label fix), `20` (15 ppm US ULSD spec vs 10 ppm refinery target), `21` (`FitReceipt` vs `CalibrationReceipt`),
  `22` (6% processing-gain arithmetic), `23` (1.1–6.8 month HT ageing band).
- **Somewhat agree:** `04` (netback gap and D6 separation math are right, but the proposed fixture equation mixed 1-bbl
  BOB and 1-bbl finished-E10 bases and omitted the 0.9× petroleum-fraction RVO rule on finished E10; tightened in
  place), `09` (splitting price-driven turnaround timing shifts from interval/scope deferral is right, but the 777× CRN
  analogy needs C072's price-exposure caveat and `DC-CAT-TA-TIME` must be marked `proposed` until registered in §44.6;
  tightened in place), `13` (typed CVC 204 resolving actions are right, but the diff still printed `$81.50` rather than
  `$81.35` after `-14`'s corrected `[82.00, 83.00]` range and left out clause 2 of `G-CVC-01`; harmonized in place).
- **Disagree:** None on core direction; the only specific details not adopted verbatim are the three tightenings noted
  under "Somewhat agree" above.
