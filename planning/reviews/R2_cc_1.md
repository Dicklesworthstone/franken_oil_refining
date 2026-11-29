# R2 review — pane cc_1 — Parts III and IV (§13–§33): domain realism and long-run value

Scope: `planning/plan_parts/03_partIII_a.md`, `04_partIII_b.md`, `05_partIII_c.md`, `06_partIII_d.md`,
`07_partIV.md`, read in full. Cross-part checks ran against the assembled plan (18,446 lines). Binding brief:
`planning/PLAN_SPINE.md` §3, §6 (ADR-018..028) and §9 (FE-01..33). Round-1 dispositions checked:
`R1_agy_1_DISPOSITION_III_IV.md`, `R1_SWEEP.md`, `R1_G1/G3/G4_DISPOSITION.md`, `R1_cod_1_DISPOSITION.md`. None of the
proposals below re-proposes a round-1 item. The settled items, among them RFS nesting and the jet charge, BOB/E10
boost, the tank-heel 59.9/60.9 inclusion, I_N not volume-averaged, the Claus clamp, poly as the 8th family and the
G-SP-03a/b split, are taken as given.

No spine decision is re-opened. Every `-` line below is copied byte-for-byte from the part file at the cited line.
Line numbers are as of 2026-11-28.

## Summary

| Severity | Count | Proposals |
|---|---|---|
| critical | 0 | — |
| high | 11 | 01–11 |
| medium | 10 | 12–21 |
| low | 2 | 22–23 |

The top three are:
- **R2-cc_1-04.** The netback misses self-separated RINs and every non-RFS program, so channel choice is mis-scored
  by $5–16/bbl.
- **R2-cc_1-01.** The CrudeTrader is scored against its own P\*, which is a self-graded KPI.
- **R2-cc_1-09.** Splitting turnaround *timing* from interval and scope makes part of the "may never be powered" 35%
  powerable.

**Arithmetic I recomputed and found correct (no proposal):**
- Integer apportionment and the TAN example; the HDS ledger and 0.0972% shrinkage; Refutas and RVP blends.
- ORC-05; the G&H coker; the HT example (12.3 ppmw, +3.42 °C); catalyst ΔT_req +7.05 / +16.4 / +30.0 °C.
- FCC make-up $2.56–19.2M/yr; fouling 1,025–1,281 MMBtu/d, $1.3–2.5M/yr and 64–80 t CO₂/d.
- Corrosion posterior 0.237 ± 0.051; Weibull 0.904; TADI $4–20M/yr; MPC $1.23/bbl; availability $5.6–31.5M/yr.
- CVC 82.50 and the $0.20 lead; Spearman 0.31 / 0.21.
- SMR 241 t/d H₂ and 1,315 t/d CO₂; SRU 0.4 and 12 t/d SO₂; fuel-gas SO₂ 151 kg/d; flare 50.8 and 0.30 t/d.
- CWT 66,567.3; O-27 251,607 t; sulfur 27,982 and 560 t/d; reconciliation V = 62,231, γ = 0.643, MDB 699 / 73.6.
- Price lag +9.59 / +4.23 / −6.94; C070 $5.88–16.13/bbl; RVO 1.23M RINs/day, $2.28M/day, $833M/yr, $112M/yr.
- Nested RVO $9.31 versus $16.51; LIFO $60.0M / $38.0M / $12.0M; H₂/SRU 70.77 / 65.98.
- Demurrage $1–19M/yr; inventory carrying $14–32M/yr.

Recomputations that *disagree* with the plan are in 14, 15, 16, 22 and 23. New TOY sizings are in 03, 04, 05 and 09.

---

## High

### R2-cc_1-01 · The CrudeTrader is scored against its own P\*

- **Target:** `03_partIII_a.md` §15.8, "Surface and authority (B4)". Anchor: "is scored on delivered cost versus
  P*, assay-surprise".
- **Category:** correctness (scoring). **Severity:** high.
- **Rationale:**
  - P\* is the CVC's *output*. The seat computes it on its own planner model, which is fitted at θ_nom or from stale
    state and never at θ\* (§13.6, INV-SP-12).
  - A KPI of "delivered cost versus P\*" therefore improves when the card is *optimistic*: pick the high dual
    extreme of the degenerate coker λ, or keep a stale vector that over-values heavy crude. Every purchase then looks
    like headroom. That is the failure the CVC exists to prevent (NS-01: "a single breakeven with no uncertainty").
  - Part V carries the KPI as a priced KPI ("delivered cost vs P\* (E067)", §35.2 seat table, assembled L8129).
    §40.4's `kpi-dominated` flag shows priced KPIs can drive Δ, so this is not cosmetic.
  - The fix uses P\* recomputed on truth. It also gives the CVC's value claim a measurement path inside the gym:
    range coverage of the truth P\*, the private-world twin of G-M1-REVEALED-SLATE.
  - Part V's §35.2 row should mirror this change. It is out of my scope and not quoted here.
- **Change:**

```diff
 and the purchase stays A2 (a named human approves). In the gym, the CrudeTrader seat buys assays (an information
-purchase), runs a compatibility check before commingling, and is scored on delivered cost versus P*, assay-surprise
-cost and demurrage. The Scheduler owns segregation. Public CVC products are §52's.
+purchase), runs a compatibility check before commingling, and is scored on the paired truth value of its purchases
+against BL-LP (§34). Its priced KPIs are delivered cost versus **P\*_truth**, assay-surprise cost and demurrage.
+P\*_truth is recomputed by `forl-arena` on θ\* at the realised prices of the parcel's processing window, never taken
+from the seat's own card. A calibration column records, per parcel, whether the card's `p_star` range covered
+P\*_truth, and the signed error. A seat whose coverage falls below the range's declared level is flagged
+`cvc_miscalibrated`; the flag is a diagnostic and never a reward term. The Scheduler owns segregation. Public CVC
+products are §52's.
```

### R2-cc_1-02 · Disclosed-L0 families: θ\* gaps "only", "shared vector" or "No"? Three parts disagree

- **Target:** the same question gets three answers:
  - `04_partIII_b.md` §16.1 says "θ* gaps only", and §17.4 says "**Sealed:** vector perturbation θ* only".
  - `03_partIII_a.md` §13.4 says "the planner and truth share that unit's vector".
  - `06_partIII_d.md` §24.13 OPEN-SR-02 answers "No; no maintenance credit"; §24.3 is ambiguous.
- **Category:** consistency. **Severity:** high: a world builder cannot implement all three.
- **Rationale:**
  - The conflict:
    - 04 seals a θ\* perturbation on the vector of each of the eight families.
    - 03 says the planner's vector *is* truth's, so there is no gap at all.
    - 06 rules that disclosed families get no seeded parameter gaps.
  - I recommend parameter offsets and no model-form gap, for four reasons:
    1. It is what 04's sealed design already says.
    2. A perfectly known HCU, alky or isom is unrealistic. Their vectors drift with catalyst activity and acid
       strength, and planners chase that drift with test runs (§24.1: "Planners keep the LP current by updating
       delta-base vectors after test runs and turnarounds").
    3. The score is a paired *truth* value (§34 rule 2), so a learned offset earns value whatever the label says.
       "No credit" can only govern *claims*.
    4. T-SP-GAP and `IdentCert` (§24.6–§24.7) already decide whether an offset is learnable, and the OPEN-SR-01
       `gap_free` rule handles offsets that are too small.
  - 03's "An agent cannot earn skill on such a unit" is also too strong. Decision value on the unit (alky olefin
    allocation against prices, isom recycle) is still scored. Only model-maintenance claims are excluded.
- **Change:**

```diff
# 03_partIII_a.md §13.4
-Disclosed L0 truth means the planner and truth share that unit's vector. An agent cannot earn skill on such a unit,
-and the scorecard says so (DR-X4-1).
+Disclosed L0 truth means the planner and truth share that unit's model *form*; θ* may offset its vector's parameters
+(§24.6). Such a unit earns no model-form credit. Decision value on it is still scored, and any parameter-gap claim
+needs that unit's T-SP-GAP and `IdentCert` (DR-X4-1; DR-X4-15). The scorecard labels it `parameter_gap_only`.

# 04_partIII_b.md §16.1
-| Disclosed L0 truth | Isom, alky, hydrocracker, visbreaker, SDA, lubes, asphalt (meta's seven) plus polymerization (§17.11): vectors plus element closure, θ* gaps only, no model-maintenance credit | **DESIGN** | DR-X4-1; INT-7 |
+| Disclosed L0 truth | Isom, alky, hydrocracker, visbreaker, SDA, lubes, asphalt (meta's seven) plus polymerization (§17.11): vectors plus element closure, θ* parameter offsets only (no model-form gap), each through T-SP-GAP and `IdentCert`; no model-form credit; label `parameter_gap_only` | **DESIGN** | DR-X4-1; DR-X4-15; INT-7 |

# 04_partIII_b.md §17.4
-**Sealed:** vector perturbation θ* only. **Credit:** none (L0 truth).
+**Sealed:** vector-parameter offset θ* only (T-SP-GAP and `IdentCert` per §24.6–§24.7). **Credit:** no model-form
+credit; parameter-gap gains carry `parameter_gap_only` (L0 truth).

# 06_partIII_d.md §24.3
-| L0 disclosed truth | eight secondary families (named in §16.2.8 and §17; polymerization is in no M1 archetype) | **DESIGN** Truth equals the agent's own form, so these units earn no model-maintenance credit | DR-X4-1 |
+| L0 disclosed truth | eight secondary families (named in §16.2.8 and §17; polymerization is in no M1 archetype) | **DESIGN** Truth has the agent's own form; θ* offsets parameters only. No model-form credit; parameter gaps pass T-SP-GAP and `IdentCert` like any unit and are labelled `parameter_gap_only` | DR-X4-1; DR-X4-15 |

# 06_partIII_d.md §24.13
-| OPEN-SR-02 (new) | Do disclosed L0 families get seeded parameter gaps? | No; no maintenance credit (DR-X4-1) |
+| OPEN-SR-02 (new) | Do disclosed L0 families get seeded parameter gaps? | Yes: parameter offsets only, no model-form gap; each passes T-SP-GAP (units under 1 wt% are `gap_free`) and `IdentCert`; gains labelled `parameter_gap_only`, no model-maintenance claim (DR-X4-1; DR-X4-15) |
```

### R2-cc_1-03 · The FCC gasoline post-treater, the main Tier 3 unit, is missing from the unit catalogue

- **Target:** `04_partIII_b.md`. Anchors:
  - §16.2.1: "`Ht(HtService::{Naphtha, Kero, Diesel, Vgo, Resid})`".
  - §18.1 row: "Hydrotreaters (5 services)".
  - §18.2: "One `Ht(HtService)` kind covers naphtha".
- **Category:** feature / correctness (domain). **Severity:** high.
- **Rationale:**
  - The plan's own reference asset (App. J.1, R200) lists "FCC post-treater ~40 kb/d". DR's product table says FCC
    gasoline is constrained by "Sulfur/olefins; post-treatment can reduce octane" (`deep-research-result-chatgpt.md`
    L192).
  - Yet `HtService` has no FCC-gasoline service. §18.2's L1 kernel is lumped-sulfur only, with no coupling to olefin
    saturation and octane. So R200 cannot be assembled from the unit catalogue.
  - The gym also cannot represent the refinery's main gasoline-sulfur trade: post-treater severity (octane loss, H₂)
    against VGO-pretreat severity. The octane side is what §20.6's giveaway lever prices at $3.5/ON-bbl.
  - TOY, inputs [U]: a 40 kb/d post-treater losing 1.0 RON at full severity versus 0.6 RON at a relaxed target
    saves 0.4 × 40/100 = 0.16 ON on a 100 kb/d pool. That is 0.16 × 3.5 × 100,000 = $56k/d (≈ $20M/yr), the same
    order as the headline giveaway lever.
  - Proposed gate, G-PS-09 (new):
    - On an archetype with a post-treater, relaxing its sulfur target monotonically lowers pool octane loss and moves
      the blend optimum.
    - On fail, the post-treater lever leaves the battery, mirroring §18.9's HT gate rule ("fail → HT levers leave
      the battery").
- **Change:**

```diff
# §16.2.1
-`Ht(HtService::{Naphtha, Kero, Diesel, Vgo, Resid})`, `Lube(LubeService::{Extraction, SolventDewax, HydroDewax,
+`Ht(HtService::{Naphtha, FccGasoline, Kero, Diesel, Vgo, Resid})`, `Lube(LubeService::{Extraction, SolventDewax, HydroDewax,

# §18.1 catalogue row
-| Hydrotreaters (5 services) | L1 nth-order HDS on lumped S + WABT/EOR; `SRefractory` carried | vectors, fixed H₂/bbl | activity, WABT, bed ΔP | product S, EOR WABT, H₂ | **DESIGN** |
+| Hydrotreaters (6 services) | L1 nth-order HDS on lumped S + WABT/EOR; `SRefractory` carried; FCC gasoline adds HDS/olefin-saturation selectivity and ΔRON/ΔMON | vectors, fixed H₂/bbl | activity, WABT, bed ΔP | product S, EOR WABT, H₂, octane loss (FCC gasoline) | **DESIGN** |

# §18.2
-**What they do.** One `Ht(HtService)` kind covers naphtha (reformer and isom feed to < 0.5 ppm S), kerosene/jet,
+**What they do.** One `Ht(HtService)` kind covers naphtha (reformer and isom feed to < 0.5 ppm S), FCC gasoline
+(selective post-treat, below), kerosene/jet,
 diesel (ultra-low-sulfur diesel to 10 ppm), VGO (FCC pretreat) and residue services; 300–400 °C, 30–150 bar
 (RR6 §4.3). **Decisions:** WABT (severity), feed rate (liquid hourly space velocity, LHSV), H₂/oil ratio, wash-water
 injection, product sulfur target (giveaway against specification), catalyst change timing.
+
+**FCC gasoline post-treat (`HtService::FccGasoline`; DESIGN; coefficients [U] until an ORC row pins them).**
+Selective HDS of FCC naphtha, usually after a light/heavy cut-naphtha split. The L0 vector at severity carries ΔRON,
+ΔMON, Δolefins and H₂ alongside ΔS. The L1 kernel adds two terms to the nth-order HDS:
+- olefin saturation coupled through a selectivity factor (the ratio of HDS rate to olefin-hydrogenation rate);
+- a recombination-mercaptan floor on S_out.
+
+**Decisions:** sulfur target (against the averaged limit, §30.6), severity and the split cut point. Octane loss
+enters blending (§20.6) as a property of the component. **G-PS-09 (new):** relaxing the target lowers pool octane
+loss monotonically and moves the blend optimum; fail → the post-treater lever leaves the battery.
```

### R2-cc_1-04 · Netback (29.1): no self-separated RINs, no non-RFS programs, four undefined T-terms

- **Target:** `07_partIV.md` §29.3. Anchor: "N_{p,c,d} = P_d − T_linehaul − T_terminal − T_loss − T_quality −
  T_credit − RVO_{p,c}".
- **Category:** correctness / feature (commercial realism, long-run value). **Severity:** high.
- **Rationale:** the formula has three gaps.
  - **(a) RIN separation.**
    - US refineries ship BOB, and ethanol is blended at the terminal (§20.6; DR L193: "blending commonly occurs
      terminal-side"). Whoever owns the ethanol when it is blended separates its D6 RINs [U: 40 CFR 80.1429].
    - A refiner that blends at its own rack collects 0.10 × 42 = 4.2 RINs per bbl of finished E10 (4.67 per bbl of
      BOB). At §30.4's TOY D6 price of $1.20 that is $5.04/bbl; at the [U] $1.79 it is $7.52/bbl.
    - On a 100 kb/d BOB pool that is 466,667 RINs/day: $560k/d, about $204M/yr at $1.20.
    - In the 2026 example, σ_tot − σ_adv = 0.1000. So own-rack E10 roughly covers the D6-eligible share of that
      barrel's obligation. This is the merchant (RIN-short) versus blender-integrated (RIN-long) split that drives
      real refiners' RIN exposure.
    - (29.1) has no such term. Selling BOB to an unaffiliated blender and selling own-rack E10 are therefore
      mis-scored against each other by $5–7.5/bbl, the same order as the RVO error that (29.1) exists to prevent.
  - **(b) Programs other than RFS.**
    - LCFS, CFP and CFS deficits, and the Cap-and-Invest and CCA fuel-supplier obligations, are per-bbl costs at the
      destination [U on coverage of fuel suppliers per program].
    - (29.1) has only the RVO term. See 05 for the size and the phase problem.
  - **(c) Undefined terms.**
    - T_terminal, T_loss, T_quality and T_credit appear nowhere else in the plan (assembled grep: one hit each).
    - "T_credit" can be read as counterparty credit or as a regulatory credit, and a fresh agent cannot tell which.
- **Change:**

```diff
 (29.1) Netback per barrel of product p sold into channel c at destination d (E072):
          N_{p,c,d} = P_d − T_linehaul − T_terminal − T_loss − T_quality − T_credit − RVO_{p,c}
+                     − Σ_{g ∈ G(d)} PC_{g,p,t} + RINsep_{p,c}
        RVO_{p,c} = RVOcost_t (nested; (30.7))   for obligated product sold domestically: gasoline (incl. BOB) and
                                                 motor-vehicle, nonroad, locomotive and marine diesel ($/bbl; §30.4)
                  = 0                            for exported product (40 CFR 80.1407(f)(5); C070 VER)
                  = 0                            for non-obligated product: jet fuel, heating oil, residual bunker
                                                 fuel, LPG, naphtha and petrochemical feed, asphalt, petcoke, sulfur
                                                 [U per product against 40 CFR 80.1407; R1-agy_1-01]
+       T_terminal = throughput and additive fees; T_loss = transit and handling loss valued at P_d;
+       T_quality = differential to the destination's spec; T_credit = counterparty credit and payment-term cost
+                   (never a regulatory credit)
+       PC_{g,p,t} = per-bbl compliance cost of each non-RFS program g in force at d (LCFS-CA, OR CFP, WA CFS,
+                   Cap-and-Invest, WA CCA, CFR; §30.5), a `Formula` edition; 0 where none applies
+       RINsep_{p,c} = n_sep,p · P_D6,t when the seller owns the ethanol at blending in channel c (own-rack E10:
+                   n_sep = 0.10 × 42 = 4.2 RINs per finished bbl [U: 40 CFR 80.1429]); 0 for BOB sold to an
+                   unaffiliated blender. Separated RINs post as RIN lots by D-code (§30.4; lifecycle `Separated`
+                   at M3, §31.4); the ethanol is a blend-component cost (§20.7).
+       INV-MKT-09 (new): RINsep is credited only against a finished-E10 price series whose RIN incidence is
+                   declared with (30.7)'s π, never against a BOB series (no double count, cf. INV-MKT-07).
 (29.2) Window differential (INV-MKT-06): diff_w = E_kernel[ avg_{t∈w} I_t ] − E_kernel[ avg_{t∈ref} I_t ] ± tol
```

Add after the code block, before the C070 example:

```diff
+**Worked example (TOY prices from §30.4; DER).** 100 kb/d of BOB sold as own-rack E10 separates
+100,000 × 4.2/0.9 = 466,667 D6 RINs/day: $560k/d at $1.20 ($204M/yr) and $835k/d at $1.79 [U]. Selling the same BOB
+to an unaffiliated blender separates none. Channel choice is therefore worth $5.0–7.5 per finished bbl before
+ethanol and blending costs. Fixture: on the same barrel, the two channels differ by exactly n_sep·P_D6 − ethanol
+cost − blending fee.
+
 **Worked example (C070 VER, magnitudes derived there).** A netback that omits the RVO over-scores domestic sales
```

### R2-cc_1-05 · Program phasing is inverted against M1's archetypes: LCFS and Cap-and-Invest at M2, CFR at M1

- **Target:** `07_partIV.md` §30.5. Anchors:
  - "| `LCFS-CA`, `US-CA` (California LCFS) | … | M2 (OPEN-MKT-05) |"
  - "| `CFR-CA`, … | M1, with CER apportionment |"
  - "Cap-and-Invest … | M2 |"
  - OPEN-MKT-05.

  Also `06_partIII_d.md` §24.8, anchor "battery unless it passes."
- **Category:** consistency / correctness. **Severity:** high.
- **Rationale:**
  - **The PADD 5 side.**
    - M1 includes a PADD 5 cracking archetype once IMP-1 admits it (§24.8). PADD 5 refining sits in CA, WA, HI and
      AK [U on the archetype's state].
    - CA and WA product goes to LCFS/CFS and Cap-and-Invest/CCA destinations, all phased M2 here. A PADD 5
      archetype admitted at M1 would therefore be scored with those costs missing.
    - TOY sizing, every input [U]:
      - Cap-and-Invest on gasoline combustion: 8.887 kg CO₂/gal × 42 = 0.373 t/bbl, × $25–30/t = $9.3–11.2/bbl.
      - LCFS: a 15 g/MJ CI gap × 5,019 MJ/bbl (119.5 MJ/gal × 42) = 0.075 t/bbl, × $60/t = $4.5/bbl.
      - Together $14–16/bbl. That exceeds the RVO error §29.3 calls "wrong by more than most crude differentials".
  - **The CFR side.**
    - CFR is phased M1, but all three M1 archetypes are US, and Canadian methods run A2 + P (OPEN-OWN-21).
    - CFR obligations fall on Canadian primary suppliers [U], so CFR has no scored consumer at M1.
  - **Fix.** Phase follows archetype admission, through a new admission gate. A PADD 5 archetype that cannot meet it
    is swapped on the same path as an IMP-1 failure.
- **Change:**

```diff
# 07_partIV.md §30.5
-| `LCFS-CA`, `US-CA` (California LCFS) | deficits and credits by CI pathway; 2025 amendments | `SRC:ST-10`, `SRC:ST-11` | M2 (OPEN-MKT-05) |
+| `LCFS-CA`, `US-CA` (California LCFS) | deficits and credits by CI pathway; 2025 amendments | `SRC:ST-10`, `SRC:ST-11` | M1 if an admitted archetype sells into `US-CA` (G-REG-03); otherwise M2 (OPEN-MKT-05) |
-| `CFR-CA`, `CA` (Canada Clean Fuel Regulations) | credits by compliance category; obligations [U] | `SRC:CA-25` (~CAD 142/credit Q2-2025, secondary) | M1, with CER apportionment |
+| `CFR-CA`, `CA` (Canada Clean Fuel Regulations) | credits by compliance category; obligations [U] | `SRC:CA-25` (~CAD 142/credit Q2-2025, secondary) | M1 fixture-only (no M1 archetype is Canadian); scored when a Canadian archetype is admitted, with CER apportionment |
-| Cap-and-Invest, `US-CA`; Washington CCA; Québec system | allowances and auctions | `SRC:ST-13`, `SRC:CA-41` (CC-BY) | M2 |
+| Cap-and-Invest, `US-CA`; Washington CCA; Québec system | allowances and auctions; fuel-supplier coverage [U per program] | `SRC:ST-13`, `SRC:CA-41` (CC-BY) | M1 with LCFS-CA or WA CFS when G-REG-03 requires it; otherwise M2 |
-- **OPEN-MKT-05** (OPEN-B6-5) Canadian programs at M1. Default: CFR and CER apportionment only; provincial LCFS M2.
+- **OPEN-MKT-05** (OPEN-B6-5) Canadian programs at M1. Default: CFR and CER apportionment as fixtures only (no M1
+  archetype is Canadian); provincial LCFS M2. Program phase otherwise follows G-REG-03.

# 06_partIII_d.md §24.8
 - **OPEN (DR-03).** No one has computed IMP-1 for the PADD 5 cracker. Fail-closed default: PADD 5 is out of the M1
   battery unless it passes.
+- **DESIGN (minted G-REG-03, program coverage).** An archetype enters a scored battery only if every program in force
+  at its declared sales destinations (RFS, LCFS/CFP/CFS, Cap-and-Invest/CCA, CFR; §30.5) has a `Final` edition
+  loaded at that milestone. Otherwise its destinations are restricted to uncovered outlets (export or out-of-program),
+  or it is swapped on the IMP-1-failure path. Fail → the archetype leaves the battery; no netback is scored
+  without its program costs.
```

### R2-cc_1-06 · The CVC values a cargo at `as_of`, but the cargo is run weeks later, after other cargoes

- **Target:** `03_partIII_a.md` §15.8. Anchors:
  - "pub as_of: SimTimeNs,"
  - "Slate solves with and without the parcel"
  - INV-CVC-02.
- **Category:** correctness / architecture (crude selection, long-run value). **Severity:** high.
- **Rationale:** a refinery planner would raise four objections.
  - **(i) Plan state.** A waterborne cargo bought today is processed weeks later [U: typically 4–8 weeks]. The
    binding λ that matters is the *arrival-month* plan state, not today's. A coker turnaround, or a seasonal RVP
    edition boundary in that month, can flip the heavy-sour ranking. The coker λ is the largest Σλ·A term in the
    worked example (0.95 of 1.45).
  - **(ii) Prices.** Products are sold at processing-window prices. §29.3 shows that window choice alone swings
    margin by $16.5/bbl. That exposure belongs to IW-06's variance pool, not to P\*.
  - **(iii) Committed cargoes.** The incremental run must hold parcels already bought for that window. Otherwise two
    cargoes each look cheap against the same empty coker.
  - **(iv) Auditability.** There is no identity tying the printed terms to the run, so an agent cannot audit the
    card.
- **Change:**

```diff
# struct
     pub parcel: CrudeOfferRef, pub card: CrudeGradeCardId, pub site: SiteUid, pub as_of: SimTimeNs,
+    pub window: ProcessingWindow,                      // arrival → tank exit: plan periods and forward prices used
+    pub committed: Vec<CrudeOfferRef>,                 // parcels already bought for that window (held in the base run)

# incremental runs
-non-unique under degeneracy. The CVC therefore computes P* by **incremental runs**: Slate solves with and without the
-parcel. It reports a **range** from IPM analytic-center duals and the extreme duals, and it applies three screens:
+non-unique under degeneracy. The CVC therefore computes P* by **incremental runs**: multiperiod Slate solves over the
+parcel's `window`, with and without the parcel. Each solve uses the arrival-month plan state, including planned
+turnarounds and seasonal spec editions, at forward product prices from the season's curve. The base already holds
+`committed`. Exposure between the purchase's pricing window and processing goes to IW-06's variance pool, never into
+P\*. It reports a **range** from IPM analytic-center duals and the extreme duals, and it applies three screens:

# invariants
 - **INV-CVC-02.** The integrity and fouling columns never enter the ranking while DR-04 is OPEN, unless
   G-M1-REVEALED-SLATE's with/without comparison shows lift.
+- **INV-CVC-03 (new).** The `terms` sum to the incremental run's Δobjective per bbl within a declared tolerance.
+  Any remainder is printed as a `nonadditive` term, never folded into another term, so an agent can audit the card.
```

### R2-cc_1-07 · G-M1-REVEALED-SLATE scores crude valuation on a shock that was mostly intermediates

- **Target:** `03_partIII_a.md` §15.9, pre-registration table. Anchors: "| Response | change in each site's import
  heavy share" and "HC-24: Russian imports ~672 kb/d in 2021 (derived)".
- **Category:** correctness / public data. **Severity:** high, because the gate decides KILL-CVC.
- **Rationale:**
  - **The figure counts total petroleum.** Part VII's HC-24 row (§52.3) gives Russia as "8% of 2021 US petroleum imports"
    (assembled L12196). Crude was about 200 kb/d of the 672 [U]. Most of the rest was unfinished oils and residual
    fuel oil run in cokers and FCCs [U].
  - **The response mixes commodities.** The predictor ranks *crude* parcels, but the response is an API-cut "import
    heavy share" over all lines. HC-24 can therefore pass or kill the CVC on intermediates. EIA-814 lines carry a
    product code [U on field name].
  - **Fix part 1: commodity arms.**
    - Restrict the response to crude lines.
    - Score intermediates in their own arm against `FeedKind` cards (§15.7 already values purchased VGO and AR).
  - **Fix part 2: a domestic arm.**
    - Add a PADD-month arm on PSM `crq` API and sulfur (`SRC:EIA-04`, monthly from 1981, already in §48). This
      addresses RR5 gap 3 ("imports only, not domestic slates").
    - It adds months to the sample, which partly answers OPEN-CVC-01's power concern.
    - Licence and cadence: EIA public domain, about 2 months' lag, first-release vintage per Part I's rules.
  - The fix is compatible with R2-agy_1's headroom-eligibility filter, which filters *units*; this one fixes the
    *commodity*.
- **Change:**

```diff
-| Response | change in each site's import heavy share (kbbl-weighted share below a pre-registered API cut; also a sulfur variant) across a declared shock window |
+| Response | change in each site's import heavy share across a declared shock window (kbbl-weighted share below a pre-registered API cut; also a sulfur variant), on **crude** lines only (EIA-814 product code [U on field]). A separate **intermediates arm** (unfinished oils, residual fuel oil, VGO) is scored against `FeedKind` cards (§15.7). A **domestic arm** tests PADD-month Δ API and Δ sulfur of total crude input (PSM `crq`, `SRC:EIA-04`) against the archetype-weighted P\* ranking |
-| Shocks | HC-13: Venezuelan imports 505 kb/d in 2018 → ~0 by May 2019; ~200 kb/d Jan 2026 → 701 kb/d Jul → 655 kb/d Aug. HC-24: Russian imports ~672 kb/d in 2021 (derived) → the 2022 ban |
+| Shocks | HC-13: Venezuelan imports 505 kb/d in 2018 → ~0 by May 2019; ~200 kb/d Jan 2026 → 701 kb/d Jul → 655 kb/d Aug. HC-24: Russian imports ~672 kb/d in 2021 (derived) → the 2022 ban; this is total petroleum, with crude about 200 kb/d and most of the rest unfinished oils and residual fuel oil [U]. HC-24 is therefore chiefly an intermediates-arm shock and enters the crude arm only at its crude volume |
```

### R2-cc_1-08 · `IdentCert` has no declared operating trajectory, and test runs never enter it

- **Target:** `06_partIII_d.md` §24.7. Anchors:
  - "pub enum IdentVerdict { Identifiable, ContrastOnly, ByDesignUnidentifiable }"
  - Step 1, "for the agent's actual channels, at their real cadence and delay"
  - Step 5 and G-SR-IDENT.
  - §24.5 step 4: "such as the last post-turnaround test run".
- **Category:** architecture / feature (model maintenance, long-run value). **Severity:** high.
- **Rationale:**
  - **The trajectory is unstated.** J_t = ∂E[y_t]/∂θ_g depends on the operating trajectory, and step 1 does not say
    which one.
  - **A passive trajectory under-identifies.** BL-LP holds severity steady. On that trajectory many gaps come out
    `ContrastOnly` or `ByDesignUnidentifiable`, though a real planner would identify them with a **test run**: a
    deliberate severity or feed step with a lab schedule. That is the mechanism §24.1 names ("Planners keep the LP
    current … after test runs").
  - **Test runs earn no gap claim today.** `TestRun` is already a priced `InfoPurchase` (§35.6), and its VOI is
    measured by forks. But no certificate says which gaps a test run makes identifiable.
    - G-SR-IDENT therefore excludes exactly the gaps test runs exist to learn.
    - The model-maintenance value of a test run can never be claimed.
  - **The fix** makes `IdentCert` design-explicit. It also gives test-run value its measurement path: the VOI column
    restricted to `IdentifiableWithTest` parameters.
- **Change:**

```diff
-pub enum IdentVerdict { Identifiable, ContrastOnly, ByDesignUnidentifiable }
+pub enum IdentVerdict { Identifiable, IdentifiableWithTest(Vec<TestRunKind>), ContrastOnly, ByDesignUnidentifiable }
+pub enum IdentDesign { Passive /* BL-LP's trajectory on the battery's streams */,
+                       WithTests(Vec<TestRunKind>) /* Passive plus each priced TestRun at its declared excitation */ }

 1. For the k seeded gap parameters θ_g, perturb truth one parameter at a time on the trusted side. Over the horizon,
-   form J_t = ∂E[y_t]/∂θ_g for the agent's actual channels, at their real cadence and delay.
+   form J_t = ∂E[y_t]/∂θ_g for the agent's actual channels, at their real cadence and delay, along each declared
+   `IdentDesign`: `Passive` always, and `WithTests` for every `TestRun` the battery prices (§35.6: setpoint step,
+   duration, lab schedule).

 5. Rank k with no flagged pair gives `Identifiable`. Otherwise the certificate publishes the determined contrasts and
-   returns `ContrastOnly` or `ByDesignUnidentifiable`.
+   returns `ContrastOnly` or `ByDesignUnidentifiable`. A parameter that fails under `Passive` but passes under
+   `WithTests` is `IdentifiableWithTest`, listing the tests that identify it and their detection times.

 - **DESIGN (minted G-SR-IDENT).** Every world in a battery carries an `IdentCert` before the battery freezes. Any
-  claim of "learned the gap" (BET-04) is scored only on parameters the certificate marks identifiable within the
-  season.
+  claim of "learned the gap" (BET-04) is scored only on parameters the certificate marks identifiable within the
+  season. A claim on an `IdentifiableWithTest` parameter counts only for an agent that bought one of the listed tests,
+  and that test's VOI column (§35.6) is the lever's measurement. **G-SR-IDENT-TEST (new):** on a seeded world with
+  one passive-unidentifiable parameter, an agent that buys the listed test reaches detection within its certified
+  τ and one that does not never does. Fail → `TestRun` stays priced but carries no gap claim.
```

### R2-cc_1-09 · Split turnaround *timing* (price-driven, powerable) from interval and scope (failure-driven)

- **Target:** `05_partIII_c.md`. Anchors:
  - §21.12 row: "| Catalyst change-out; turnaround timing and scope | DC-CAT-TA |".
  - §21.11: "may never be powered".

  Related: `07_partIV.md` §32.5, "three levers: interval …, scope …, and timing".
- **Category:** architecture (turnarounds; long-run value). **Severity:** high.
- **Rationale:**
  - **Bundling inherits the worst power.** DC-CAT-TA bundles timing with interval and scope. §21.11 then applies
    Reliability's power verdict to all of it: 25–51 refinery-years per arm, and CRN cuts failure-driven variance only
    1.3–1.6×.
  - **Timing alone is price-driven.** Take a timing shift inside a fixed cycle with fixed scope, such as moving a
    planned FCC turnaround a few weeks into a weaker-crack window.
    - Its value is the upgrade margin forgone in the outage window, which is price-driven, and CRN pairs it at the
      777× ratio.
    - §38.5's activation rule ("a lever is active only if its planned MDE … ≤ its declared δ") can then admit it on
      its own, at M4 when turnaround mechanics arrive. FE-16 and DR-I-M3 are unchanged; what changes is that the lever
      no longer waits on KILL-GYM-MARK's long raw seasons.
  - **Size.** TOY: an FCC of 70 kb/d down 40 days, with a $3–5/bbl upgrade-margin difference between windows [U],
    gives 70,000 × 40 × (3–5) = $8.4–14M per event. That matches the TADI and availability values verified above.
  - **Guard.** The shift Δ must be at most Δ_max, where `forl-integrity`'s hazard change over Δ is below the lever's
    δ, computed and not assumed. A larger shift is a deferral: FOIL-1 territory, needing FE-21's four checks.
  - **Public check.** WPSR (`SRC:EIA-03`) weekly PADD utilization shows the industry's spring and autumn maintenance
    troughs [U on shape]. A forecast-ledger-style hindcast (§52.4) can compare those troughs with the timing that
    policies choose on archetype populations.
  - **Payoff.** This makes part of the "about 35% of capturable value" in C073 powerable without waiting on
    KILL-GYM-MARK.
- **Change:**

```diff
# 05_partIII_c.md §21.12
-| Catalyst change-out; turnaround timing and scope | DC-CAT-TA | Reliability, Planner, UnitEngineer | A1–A2 | HA-MOC-APPROVE, HA-PSSR |
+| Turnaround timing shift: ±Δ ≤ Δ_max inside a fixed cycle, scope and interval fixed (market-observable value; hazard Δ computed below δ) | DC-CAT-TA-TIME | Planner, Reliability | A1–A2 | HA-MOC-APPROVE |
+| Catalyst change-out; turnaround interval and scope | DC-CAT-TA | Reliability, Planner, UnitEngineer | A1–A2 | HA-MOC-APPROVE, HA-PSSR |

# 05_partIII_c.md §21.11, after the Power bullet
   these levers, about 35% of capturable value (C073, VER), may never be powered. Until a battery's `StudyDecl` powers
   them, Reliability results are dev-lane only and no claim is made.
+- **DESIGN (new; DC-CAT-TA-TIME).** A *timing shift* is a separate lever. It moves a planned turnaround by ±Δ inside
+  its cycle, with scope and interval fixed. Its value is the margin forgone in the outage window, which is
+  price-driven, so CRN pairs it like planning levers (777×, B2 TOY), and §38.5's activation rule can admit it as soon
+  as turnaround mechanics exist (M4; FE-16 and DR-I-M3 unchanged), without waiting on KILL-GYM-MARK's long seasons.
+  Δ_max is the largest shift whose `forl-integrity` hazard change stays below the lever's δ. A larger shift is a
+  deferral, which needs FE-21's four checks. TOY: a 70 kb/d FCC down 40 days with a $3–5/bbl window difference [U]
+  is worth $8.4–14M per event. Public hindcast: WPSR PADD utilization troughs (`SRC:EIA-03`) [U on shape].
```

### R2-cc_1-10 · G-SP-04 cannot pass on a cracking archetype, and G-PS-05 can fail a correct world

- **Target:** `03_partIII_a.md` §13.10, G-SP-04 row ("moves the H₂, SRU and coker bindings"); `04_partIII_b.md`
  §18.8, G-PS-05 ("where the light-sweet slate binds none").
- **Category:** correctness (gates) / dedupe. **Severity:** high: one gate cannot pass, the other can fail on a
  correct world.
- **Rationale:**
  - **(a) No coker on a cracker.** G-SP-04 requires the swap to move "the H₂, SRU and coker bindings". But M1
    includes a PADD 5 *cracking* plant, `ArchetypeClass::FuelsCrack` (§24.8). In the industry taxonomy a cracking
    refinery has an FCC and no coker [U for this archetype]. On it, the coker arm cannot pass.
  - **(b) H₂ can bind on both slates.** G-PS-05 requires the light-sweet slate to bind *none* of SRU, amine or H₂.
    H₂ often binds on light slates too: paraffinic naphtha gives less reformer H₂ per bbl (lower N + 2A) while
    ULSD and HT demand stay [U on magnitude]. A physically correct world then fails.
  - **(c) Two gates, one predicate.** The registry calls G-PS-05 "the sulfur-chain arm of G-SP-04" (assembled
    L15124), yet it has its own stop rule.
  - **Fix:** one directional, configuration-aware predicate in G-SP-04, with G-VV-RG3-04's slack case as the
    control. G-PS-05 becomes a pointer to it.
- **Change:**

```diff
# 03_partIII_a.md §13.10
-| G-SP-04 Swap-slate acceptance | light-sweet ↔ heavy-sour moves the H₂, SRU and coker bindings as DR describes; one assay authority feeds every consumer | stop gym release |
+| G-SP-04 Swap-slate acceptance | on each M1 archetype, light-sweet → heavy-sour raises the summed shadow price of the sulfur chain (SRU, amine, H₂) and of the bottoms outlet present on that site (coker; on a `FuelsCrack` site, FCC-feed CCR/metals or fuel-oil sales), with ≥ 1 of them binding on heavy-sour (a binding on both slates passes); G-VV-RG3-04's slack case leaves them unchanged; one assay authority feeds every consumer. G-PS-05 (§18.8) is this row's sulfur-chain arm, not a second gate | stop gym release |

# 04_partIII_b.md §18.8
-H₂, SRU and coker. **G-PS-05 Sulfur and hydrogen swap.** On each M1 archetype the heavy-sour slate makes at least one
-SRU, amine or H₂ passport bind where the light-sweet slate binds none; fail → stop gym release (GATE-SP-04 rule).
+H₂, SRU and coker. **G-PS-05 Sulfur and hydrogen swap** is G-SP-04's sulfur-chain arm (§13.10): on each M1 archetype
+the heavy-sour slate makes at least one SRU, amine or H₂ passport bind and raises their summed shadow price over the
+light-sweet slate's. H₂ binding on both slates passes. Predicate, slack control and stop rule are G-SP-04's.
```

### R2-cc_1-11 · "L1 by need" names no trigger, and no surface says which levers can earn

- **Target:** `04_partIII_b.md`:
  - §17.1 row: "| Hydrocracker | L0 disclosed; L1 when a battery needs it |".
  - §17.4: "L1 (by need, M2+)".

  `06_partIII_d.md` §24.3, the "L0 disclosed truth" row.
- **Category:** architecture / agent-native. **Severity:** high.
- **Rationale:**
  - **No trigger.** "When a battery needs it" names no trigger, owner or gate. The same "by need" appears for
    visbreaker, SDA and alky (§17.6, §17.7, §17.10).
  - **The mode lever becomes forecasting only.** Planning lists "mode selection (max distillate or gasoline)" as a
    lever (assembled L369). On delta-base L0 truth the HCU's conversion response is the agent's own linear form, with
    no over-cracking curvature. A battery that activates mode selection on such a site measures price-forecasting
    skill only, not the operating judgement a planner means by mode selection. It says nothing to show this.
  - **Credit rules are scattered.** A fresh agent cannot tell from the surface which levers can earn what. The rules
    sit in prose across §13.4, §16.1, §24.3 and §24.6.
  - **Fix: a `LeverRungMap`.**
    - One row per `LeverId`, the same ids as Part V's `StudyDecl.active_levers`.
    - Published on an Actor channel and in the `forl orient` sitrep.
    - It turns "by need" into a rule a freeze can check.
- **Change:**

```diff
# 04_partIII_b.md §17.1
-| Hydrocracker | L0 disclosed; L1 when a battery needs it | delta-base at conversion | catalyst WABT | H₂ supply, reactor ΔT | **DESIGN** |
+| Hydrocracker | L0 disclosed; L1 before any `StudyDecl` activates a conversion or mode lever on it as more than `decision_only` (§24.3 `LeverRungMap`; G-SP-LEVER) | delta-base at conversion | catalyst WABT | H₂ supply, reactor ΔT | **DESIGN** |

# 04_partIII_b.md §17.4
-consumed. L1 (by need, M2+): conversion-indexed yield curves + hydrogen atom balance + WABT deactivation. L2:
+consumed. L1 (M2+; triggered by G-SP-LEVER, §24.3): conversion-indexed yield curves + hydrogen atom balance + WABT deactivation. L2:

# 06_partIII_d.md §24.3, after the L0-disclosed row
 | L0 disclosed truth | eight secondary families (named in §16.2.8 and §17; polymerization is in no M1 archetype) | **DESIGN** Truth equals the agent's own form, so these units earn no model-maintenance credit | DR-X4-1 |
+
+**`LeverRungMap` (DESIGN; new; agent-visible).** Each sealed world publishes, per `LeverId` (Part V `active_levers`):
+`{ units: Vec<UnitId>, truth_rung: Rung, gaps: { parameter | model_form | none }, ident: IdentVerdict,
+credit: full | parameter_gap_only | decision_only }`. It is served on an Actor channel and in `forl orient sitrep`.
+**G-SP-LEVER (new):** every active lever has a row. A lever whose curvature-bearing unit is at disclosed L0 must be
+declared `decision_only`, or the battery's freeze is refused; a mode or conversion lever on the HCU therefore forces
+its L1 promotion.
```

---

## Medium

### R2-cc_1-12 · `AnnualAverage` limits have no running account and no credit ledger (Tier 3 sulfur, benzene)

- **Target:** `07_partIV.md`:
  - §30.2 `LimitSpec`: "trigger: Option<TriggerSpec>, deadline_rules".
  - §30.6: "Tier 3's 10 ppm annual-average gasoline sulfur standard is [U]".

  `05_partIII_c.md` §20.6 `SpecSet`: "regulatory: Vec<RuleEditionId>".
- **Category:** feature / correctness. **Severity:** medium.
- **Rationale:**
  - **The law exists, the account does not.** `LimitSpec` admits `AnnualAverage`, but nothing carries the running
    average. `SpecSet` binds "at lifting", per batch. An annual-average edition is therefore either applied per batch,
    which over-constrains (10 ppm on every batch), or not at all.
  - **The rules being modelled.** Tier 3 gasoline sulfur is an annual average with a per-gallon cap [U: 80 ppm at
    the refinery gate] and an averaging, banking and trading credit program in 40 CFR 1090 [U on subpart]. The MSAT2
    benzene average works the same way [U: 0.62 vol%].
  - **Why it matters.** Averaging and credits make post-treater severity (R2-cc_1-03) a multi-period decision with a
    credit price. That is where the sulfur lever's value is.
  - **Proposed gate, G-REG-04 (new).** A fixture year in which every batch is above the average standard, but the
    year complies through banked credits, passes. The same year with no credits is refused.
- **Change:**

```diff
# 07_partIV.md §30.2
-    trigger: Option<TriggerSpec>, deadline_rules: Vec<DeadlineRule> }
+    trigger: Option<TriggerSpec>, deadline_rules: Vec<DeadlineRule>,
+    cap: Option<Bound> /* per-gallon cap beside an average */, credits: Option<ProgramId> /* ABT credit program */ }
+pub struct ComplianceAccount { program: ProgramId, param: ParamKey, year: CivilYear, volume_weighted: Claim<Fixed>,
+    credits: Vec<CreditLotId> /* generated | used | banked | expired */ }   // Slate multiperiod state; G-REG-04

# 07_partIV.md §30.6
 is restated here (e.g. Tier 3's 10 ppm annual-average gasoline sulfur standard is [U] in this plan's sources). The
 seasonal RVP transition is an edition boundary the Planner must plan across (§26).
+An `AnnualAverage` limit binds on a `ComplianceAccount`, not on each batch: the volume-weighted running value plus
+the credit balance, carried as multiperiod state by Slate. Only the per-gallon `cap` binds at lifting. Sulfur and
+benzene credits (40 CFR 1090 [U on subpart]) are lots in the same credit ledger as RINs. **G-REG-04 (new):** a
+fixture year with every batch above the average standard passes on banked credits and is refused without them.

# 05_partIII_c.md §20.6
-    regulatory: Vec<RuleEditionId>,           // Gazette §30: e.g. sulfur, RVP season, benzene
+    regulatory: Vec<RuleEditionId>,           // Gazette §30: per-batch caps (sulfur cap, RVP season); AnnualAverage editions bind via ComplianceAccount (§30.6)
```

### R2-cc_1-13 · A CVC `Unresolved` (204) should return typed next moves, not just "the binding rows"

- **Target:** `03_partIII_a.md` §15.8. Anchors: "pub rank: RankVerdict" and "lists the binding rows instead of a
  recommendation".
- **Category:** feature (agent-native). **Severity:** medium.
- **Rationale:**
  - **The refusal is not actionable.** A 204 tells the agent *that* the ranking is unresolved but not *what to do*.
    The agent has to read prose. Elsewhere the plan makes refusals actionable ("the agent can buy its way out of the
    refusal", §24.10).
  - **Resolving actions exist and are computable.** Worked example: the lead is 0.20, δ = 0.25, and the alternative's
    headroom is 0.40.
    - `PriceTo`: the highest delivered price at which INV-CVC-01 holds.
      - On point estimates, 82.50 − 0.40 − 0.25 = **$81.85**: a $0.05/bbl concession, or $30k on 600 kbbl.
      - On the range's lower edge, 82.15 − 0.65 = **$81.50**: $0.40/bbl, or $240k.
      - $81.35 if R2-cc_1-14's corrected range is adopted.
    - `Purchase(Assay | CompatibilityTest)`, with the card's EVSI.
    - `Resize{kbbl}`: a smaller parcel moves off the degenerate coker λ.
    - `DeferTo{window}`.
  - **Proposed gate, G-CVC-01 (new).**
    - Every CVC 204 carries at least one resolving action with a computed value.
    - On the seeded `Unresolved` fixtures, an agent that acts only on the surface's top action resolves at least the
      `StudyDecl`'s declared share.
- **Change:**

```diff
     pub rank: RankVerdict,                             // Resolved | Unresolved (204) within δ = $0.25/bbl
+    pub resolve: Vec<ResolvingAction>,                 // when Unresolved: PriceTo{d_resolve} | Purchase(InfoPurchase)
+                                                       // | Resize{kbbl} | DeferTo{window}, each with EVSI or Δheadroom

# worked example, after its last line
 > separately and does not change the ranking.
+> `resolve` lists `PriceTo{81.85}` on point estimates ($0.05/bbl, $30k on 600 kbbl) and `PriceTo{81.50}` on the
+> range's lower edge ($0.40/bbl), then `Purchase(Assay)` with its EVSI, then `Resize`. **G-CVC-01 (new):** every
+> CVC 204 carries at least one resolving action with a computed value.
```

### R2-cc_1-14 · The CVC's P\* range ignores the coker λ inside its own quality-risk term

- **Target:** `03_partIII_a.md` §15.8 worked decomposition. Anchors: "quality risk (lot-variability draws on the card
  × coker λ) | −0.40" and "so P* ∈ [82.15, 82.85]".
- **Category:** correctness (arithmetic). **Severity:** medium.
- **Rationale:**
  - **The quality-risk term depends on λ.** It is defined as draws × coker λ: 0.40 at λ = 0.95, so 0.421 per λ-$.
  - **Recomputation.** Over the stated degenerate range λ ∈ [0.60, 1.30], quality risk runs 0.253–0.547. So:
    - P\*_low = 82.50 − 0.35 − 0.147 = 82.00.
    - P\*_high = 82.50 + 0.35 + 0.147 = 83.00.
  - **Effect.** The printed range [82.15, 82.85] is 30% too narrow (0.70 against 1.00). The ranking stays
    `Unresolved`. But an implementation copying the example would under-state the range of every card whose
    quality-risk term is priced on a degenerate dual.
- **Change:**

```diff
 > reports `Unresolved` and lists the binding rows instead of a recommendation. The coker λ is degenerate over
-> $0.60–1.30/bbl, so P* ∈ [82.15, 82.85]. The `Elicited` integrity column from §21's example (−$0.085/bbl) is shown
+> $0.60–1.30/bbl. Every λ-dependent term moves with it, and quality risk is draws × coker λ (0.253–0.547), so
+> P* ∈ [82.00, 83.00] (82.50 ∓ 0.35 ∓ 0.147; DER). The `Elicited` integrity column from §21's example
+> (−$0.085/bbl) is shown
 > separately and does not change the ranking.
```

### R2-cc_1-15 · Tank-compatibility example: changing the order of addition cannot clear this case

- **Target:** `05_partIII_c.md` §20.3 worked example. Anchor: "The scheduler must segregate, change the order of
  addition, or reject the cargo."
- **Category:** correctness (domain). **Severity:** medium.
- **Rationale:** recomputed with the example's numbers: heel and light grade S_BN 45 and I_N 20; heavy grade S_BN 95
  and I_N 55; heavy fraction w.
  - **The mix.** S_BN,mix = 45(1 − w) + 95w = 45 + 50w.
  - **When it is compatible.** With heavy present, I_N,max = 55, so the mix is compatible only for w > 0.20. It
    clears the 1.4× margin (77) only for w > 0.64. The planned end state has w = 140/470 = 0.298. It fails the margin
    whatever the order.
  - **The transient in each order.** Any fill into the light heel passes through 0 < w ≤ 0.20.
    - Heavy first: incompatible for the first 7.5 kbbl of heavy (7.5/37.5 = 0.20).
    - Light first: incompatible for 82.5 kbbl (82.5/412.5 = 0.20), 11× more.
  - **What the order can and cannot do.** Heavy first shrinks the transient (Wiehe's guidance to add the
    higher-S_BN oil first). It cannot clear the flag. Only three things clear it:
    - segregation;
    - a different ratio: heavy above 64% of the tank, i.e. at most 48.75 kbbl of light on top of heel plus heavy;
    - rejection.
  - **Why it matters.** As written, a scheduler agent is told a remedy that cannot work.
- **Change:**

```diff
-1.4 × I_N,max = 77 (RR6 §1.6), so the blend is flagged. The scheduler must segregate, change the order of addition,
-or reject the cargo. Because `S_BN·V` and the I_N inputs are whole-stream accounts (DR-X4-4), the check is exact on
+1.4 × I_N,max = 77 (RR6 §1.6), so the blend is flagged. With heavy fraction w, S_BN,mix = 45 + 50w (DER): the end
+state (w = 140/470 = 0.298) clears the margin only above w = 0.64, and every state with 0 < w ≤ 0.20 is outright
+incompatible. Into the light heel, heavy-first passes through 7.5 kbbl of such states and light-first through
+82.5 kbbl (11×). Order of addition therefore shrinks the transient but cannot clear the flag. Only segregation, a
+different ratio (heavy above 64% of the tank) or rejection does. Because `S_BN·V` and the I_N inputs are
+whole-stream accounts (DR-X4-4), the check is exact on
```

### R2-cc_1-16 · Which compute binds? §13.9 and §25.8 disagree, and both miss the n = 920 case

- **Target:** `03_partIII_a.md` §13.9, "Requirement side" ("so physics does not bind"; "**the binding compute** for
  the gym, not the physics"). `06_partIII_d.md` §25.8, "Rolling-LP baseline" row ("the LP is as costly as the
  physics").
- **Category:** consistency / correctness / dedupe. **Severity:** medium, because it sets engineering priority.
- **Rationale:**
  - **What each section says.**
    - §13.9 calls the LP "the binding compute … not the physics", citing 8.5 s per refinery-year: the n = 180 kernel,
      193.5 µs × 8,760 × 5.
    - §25.8 calls the LP "as costly as the physics", citing 36 core-s per refinery-year: the interim budget of 100
      refinery-years per core-hour.
  - **What each misses.** Neither covers n = 920. There the kernel alone is 12,277 µs × 8,760 = 107.5 s (33.5
    refinery-years per core-hour, §13.9's own table). With the ×5 overhead it is ≈ 538 s, so **physics binds**
    against a scripted policy.
  - **The solve count.** The "365 ×" figure assumes a daily re-solve. BL-LP's plan is a *monthly* LP (Part V §36.3),
    which is 12 solves, or 0.12–1.2 s. The daily count belongs to the blend and schedule LPs.
  - **Rounding.** §13.9's 4–37 s is §25.8's 3.65–36.5 s, rounded.
  - **The truth.** Against an LLM agent (0.5–3 h wall) neither binds. Against scripted policies, which binds depends
    on the basis size.
  - **Single home: §13.9.** §25.8 keeps the row as a cross-reference.
- **Change:**

```diff
# 03_partIII_a.md §13.9
 **Requirement side (B1; DER).** An LLM agent making daily decisions spends 365 × 5–30 s ≈ 0.5–3 h wall per agent-year,
-while L1 hourly at ×5 overhead costs about 8.5 s per refinery-year, so physics does not bind. Forks of 64 × 30 days at
-L1 daily take 0.24 s on 8 cores. L1 hourly takes 5.6 s, which is marginal, and L2 daily takes 9.6 s, which fails. Forks
-default to daily physics. A rolling LP baseline at 365 × (10–100 ms) = 4–37 s per episode-year is **the binding
-compute** for the gym, not the physics. That puts solver speed (§26) on the critical path.
+while L1 hourly costs 8.5 s per refinery-year at n = 180 (193.5 µs × 8,760 × 5 overhead), 36 s at the interim
+100 refinery-years per core-hour (§25.8) and ≥ 107.5 s kernel-only at n = 920 (≈ 538 s with overhead). Physics never
+binds against an LLM agent; against scripted policies it binds at n = 920. Forks of 64 × 30 days at
+L1 daily take 0.24 s on 8 cores. L1 hourly takes 5.6 s, which is marginal, and L2 daily takes 9.6 s, which fails. Forks
+default to daily physics. Daily blend and schedule LPs at 365 × (10–100 ms) = 3.65–36.5 s per episode-year match
+physics at the interim budget and bind only at n = 180; BL-LP's monthly plan is 12 solves (Part V §36.3). Solver speed
+(§26) and physics rate (G-SP-03a) are therefore both on the critical path. This paragraph is the single home for
+these figures.

# 06_partIII_d.md §25.8
-| Rolling-LP baseline | 365 × 10–100 ms = 3.65–36.5 s per episode-year | **DESIGN (derived)** At 100, physics costs 36 core-s per refinery-year, so the LP is as costly as the physics |
+| Rolling-LP baseline | daily blend/schedule LPs 3.65–36.5 s per episode-year; BL-LP's monthly plan 12 solves (§13.9 is the single home) | **DESIGN (derived)** Which binds depends on the basis: at the interim 100, physics costs 36 core-s per refinery-year, about the LP's upper bound; at n = 920, physics (≥ 107.5 s kernel-only) binds |
```

### R2-cc_1-17 · Accounting policy is not tax-neutral: LIFO's cash-tax effect is real value, kept apart from skill

- **Target:** `07_partIV.md`:
  - §31.1 row: "| Value scores | never depend on accounting policy".
  - §31.3: "the score shows none of them (§31.1)".
  - §31.11 row: "a policy-swap test (FIFO ↔ LIFO) leaves skill unchanged".
- **Category:** correctness / feature (Treasury, long-run value). **Severity:** medium.
- **Rationale:**
  - **What is right.** Keeping book effects out of skill is correct for *pre-tax* value.
  - **What is wrong.** US refiners elect LIFO largely for **cash tax**, and the LIFO conformity rule ties book to tax
    [U: IRC §472(c)].
    - In §31.3's own example, the 2027 reserve of $60.0M defers ≈ $12.6M of federal tax at 21% [U on state add-ons].
    - The 2028 decrement reverses part of it.
  - **The missing decision.** Year-end inventory management to avoid LIFO liquidations is a real Controller and
    Scheduler decision with cash consequences.
  - **What follows.** Company and Capital seasons that report cash need a `cash_tax` column. The swap test must be
    stated on pre-tax skill only, or it would hide a real cash effect.
- **Change:**

```diff
# §31.1
-| Value scores | never depend on accounting policy; accounting changes covenants, liquidity and Controller KPIs | DR-I-A2; BET-B6-5 |
+| Value scores | pre-tax value scores never depend on accounting policy; accounting changes covenants, liquidity, cash tax and Controller KPIs. Company and Capital seasons report a `cash_tax` column (tax-LIFO layers, liquidation recapture; IRC §472(c) conformity [U]) apart from skill, like an IW-06 pool | DR-I-A2; BET-B6-5 |

# §31.3, end of the worked example
-three numbers; the score shows none of them (§31.1).
+three numbers; the pre-tax score shows none of them (§31.1). Tax is not policy-neutral: the 2027 $60.0M reserve
+defers ≈ $12.6M of federal tax at 21% [U on state rates], and the 2028 decrement reverses part of it. That cash
+effect is reported in the `cash_tax` column, never as skill.

# §31.11
-| Accounting policy leaks into skill | score computed on truth marks; a policy-swap test (FIFO ↔ LIFO) leaves skill unchanged |
+| Accounting policy leaks into skill | score computed on truth marks; a policy-swap test (FIFO ↔ LIFO) leaves pre-tax skill unchanged and moves only the `cash_tax` column |
```

### R2-cc_1-18 · Two different `Obligation` structs in `forl-contract`

- **Target:** `05_partIII_c.md` §22.5, "pub struct Obligation {                       //
  forl-contract::ObligationRegister (IW-24)". `07_partIV.md` §29.7, "pub struct Obligation { id: ObligationId,
  source: ObligationSource".
- **Category:** consistency / dedupe / agent-native. **Severity:** medium.
- **Rationale:**
  - **Two structs, one crate.** Both live in `forl-contract` with disjoint fields:
    - 05: `basis: ObligationBasis` (Permit | Rule), `limit: Limit`, `deadline: Option<DeadlineRule>`, `certifier`,
      `status`.
    - 07: `source` (Contract | Program | Handoff), `limit: LimitSpec`, `due: SimTimeNs`, `owner_seat`, `flags`.
  - **Neither is complete.** A permit obligation has no owner seat. A contract obligation has no certifier. A
    recurring report cannot be expressed by a single `due: SimTimeNs`.
  - **The fix.**
    - Single home: §29.7, which carries the union.
    - `limit` becomes Gazette's `LimitSpec`, whose averaging law covers 05's "max, rolling, 30-day avg".
    - §22.5 keeps a cross-reference plus its permit-specific monitoring notes.
  - **Agent-native addition.** Part VI's register already requires a "draft lead time" (assembled L10299), but
    `WakeTrigger` (§35.5) has no obligation trigger. Add an `ObligationDue` wake at due − lead so a seat is woken to
    draft, not told after the miss. That is a Part V edit, named here.
- **Change:**

```diff
# 05_partIII_c.md §22.5
-pub struct Obligation {                       // forl-contract::ObligationRegister (IW-24)
-    id: ObligationId,                         // "OBL-<source>-<seq>"
-    basis: ObligationBasis,     // Permit { site: SiteUid, permit: ExternalIdLink, condition } | Rule(RuleEditionId)
-    quantity: PropertyKey, limit: Limit,      // value, unit, averaging time, statistic (max, rolling, 30-day avg)
-    monitoring: MonitoringMethod,             // CEMS | stack test | passive sampler 325A/B | DMR grab | parametric
-    deadline: Option<DeadlineRule>, report: Option<ReportKindId>,
-    certifier: Option<HumanActId>,            // HA-TITLEV-ACC, HA-RFS-COMPLIANCE, ...
-    status: KnowledgeState }
+// `Obligation` is defined once in `forl-contract` (§29.7). Permit obligations use `source: Permit { .. }`,
+// `monitor: CEMS | stack test | passive sampler 325A/B | DMR grab | parametric` and
+// `certifier: HA-TITLEV-ACC, HA-RFS-COMPLIANCE, ...`.

# 07_partIV.md §29.7
-pub struct Obligation { id: ObligationId, source: ObligationSource /* Contract(ContractId) | Program(ProgramId,
-    RuleEditionId) | Handoff(HandoffId) */, limit: LimitSpec, monitor: MonitorRule, due: SimTimeNs,
-    basis: CitationRef, owner_seat: SeatId, flags: NoAuthorityFlags }
+pub struct Obligation {                       // forl-contract::ObligationRegister (IW-24); single home (§22.5 refers here)
+    id: ObligationId,                         // "OBL-<source>-<seq>"
+    source: ObligationSource,                 // Contract(ContractId) | Program(ProgramId, RuleEditionId) | Handoff(HandoffId)
+                                              // | Permit { site: SiteUid, permit: ExternalIdLink, condition }
+    quantity: PropertyKey, limit: LimitSpec,  // averaging law per §30.2 (PerUnit | Rolling | AnnualAverage | PerBatch)
+    monitor: MonitorRule,                     // CEMS | stack test | passive sampler 325A/B | DMR grab | parametric | ledger
+    due: DueRule,                             // At(SimTimeNs) | Recurring(DeadlineRule); draft lead time (IW-24)
+    report: Option<ReportKindId>, certifier: Option<HumanActId>,
+    basis: CitationRef, owner_seat: SeatId, status: KnowledgeState, flags: NoAuthorityFlags }
+// Part V §35.5 adds `WakeTrigger::ObligationDue { obligation: ObligationId }`, fired at due − draft lead time.
```

### R2-cc_1-19 · The giveaway example appears three times, with conflicting evidence labels

- **Target:**
  - `05_partIII_c.md` §20.6, "Worked example (TOY: illustrative b and σ_lab …)". This is the proposed home; no edit.
  - `06_partIII_d.md` §24.10(a), "Pricing a learnable gap: the giveaway".
  - `03_partIII_a.md` §13.6, "What the gap is worth (TOY; corrected)".
- **Category:** dedupe / consistency. **Severity:** medium.
- **Rationale:**
  - **The duplication.** The same L = G·s·V example, the same b = 0.15, σ_lab = 0.2, k = 16, z = 1.65, the same
    $70k / $81k / $29k / $52.5k/d, and the same power figures appear in full in 05 and 06. 03 restates the headline.
  - **The label conflict.**
    - 06 labels the $70k/d "**FACT-derived**".
    - 03 says "Both are illustrative; neither is a claim (ADR-021)".
    - 05 marks the inputs as DR's illustrative s and V.
    - ADR-021 favours 03 and 05.
  - **What only 06 has.** The paired-season power (n = 6 → 0.899; n = 3 → 0.367). The fix keeps it.
- **Change:**

```diff
# 06_partIII_d.md §24.10(a)
-**(a) Pricing a learnable gap: the giveaway (GB-B1-2 as corrected by DR-X4-19).** The daily loss is L = G·s·V. G is
-the octane given away, s = $0.35/bbl per 0.1 octane ($3.5 per octane-number per barrel of **gasoline pool**, not crude
-charge), and V = 100 kb/d of pool (DR:614; E081).
-
-- **FACT-derived.** G = 0.2 gives L = 0.2 × 3.5 × 100,000 = $70,000/d.
-- **DESIGN.** The agent holds a margin m = |b̂ − b| + z·σ_est, with σ_est = σ_lab/√k. Take b = 0.15, σ_lab = 0.2,
-  k = 16 (σ_est = 0.05) and z = 1.65.
-  - An agent that ignores b holds m = 0.15 + 0.0825 = 0.2325, costing $81,375/d.
-  - An agent that has learned b holds m = 0.0825, costing $28,875/d.
-  - Recovery by bias learning is **$52,500/d**. B1's $139k/d compared k = 1 with k = 16 and so credited lab averaging to
-    model maintenance (X4 L17).
-- **TOY.** X4 also notes that GB-B1-2 omits irreducible batch variance.
-- **TOY (DR-X4-19).** Showing the recovery in paired seasons needs n = 6 seasons (power 0.899), not n = 3 (power 0.367).
-- **TOY (FE-25; C072).** Blending and giveaway contrasts need about 0.7–1.7 refinery-years at dev .80/.05, and about
-  1.33–3.22 at flagship .90/.01. These rest on an assumed σ.
+**(a) Pricing a learnable gap: the giveaway.** Single home: §20.6 (inputs, margin rule, the $52.5k/d bias-learning
+recovery and the 0.7–1.7 / 1.33–3.22 refinery-year power), all TOY and illustrative (ADR-021). Added here only:
+showing the recovery in paired seasons needs n = 6 seasons (power 0.899), not n = 3 (power 0.367) (TOY; DR-X4-19).

# 03_partIII_a.md §13.6
-**What the gap is worth (TOY; corrected).** GB-B1-2's giveaway recovery is $52.5k/d, not $139k/d (DR-X4-19). DR's
-giveaway row is a 100 kb/d pool at 0.2 octane over spec and $0.35/bbl per 0.1 octane, which gives $70k/d (0.3 →
-$105k/d). Both are illustrative; neither is a claim (ADR-021).
+**What the gap is worth (TOY).** The giveaway gap is priced once, in §20.6: bias learning recovers $52.5k/d, not
+B1's $139k/d (DR-X4-19). Illustrative, not a claim (ADR-021).
```

### R2-cc_1-20 · "Ultra-low-sulfur diesel to 10 ppm" conflates the US spec with a refinery target

- **Target:** `04_partIII_b.md` §18.2. Anchor: "diesel (ultra-low-sulfur diesel to 10 ppm)".
- **Category:** correctness (domain). **Severity:** medium.
- **Rationale:**
  - **The spec.** The US per-gallon ULSD standard is 15 ppm [U until G-REG-01 loads 40 CFR 1090]. 10 ppm is the EU
    EN 590 limit [U], or a refinery's own target that leaves margin for pipeline pickup.
  - **The risk.** As written, a fixture author will load 10 ppm as the spec. That collapses §18.2's own decision,
    "product sulfur target (giveaway against specification)". The gap between target and spec *is* the giveaway.
  - **The value.** The gap is real catalyst life. §18.2's example needs +3.4 °C WABT to hold 10 ppm after a 10%
    activity loss.
- **Change:**

```diff
-diesel (ultra-low-sulfur diesel to 10 ppm), VGO (FCC pretreat) and residue services; 300–400 °C, 30–150 bar
+diesel (ULSD: a 15 ppm US per-gallon standard [U until G-REG-01 loads 40 CFR 1090]; refineries target below it, e.g.
+the 10 ppm of the example below, to cover pipeline pickup, and that margin is the giveaway), VGO (FCC pretreat) and
+residue services; 300–400 °C, 30–150 bar
```

### R2-cc_1-21 · `PlannerModel.receipt`: `FitReceipt` in §13.6, `CalibrationReceipt` in §24.5

- **Target:** `03_partIII_a.md` §13.6, "pub receipt: FitReceipt,". `06_partIII_d.md` §24.5, "pub receipt:
  CalibrationReceipt }" and "pub struct CalibrationReceipt {".
- **Category:** consistency. **Severity:** medium.
- **Rationale:**
  - **The clash.** One struct field, two types. On top of that, `CalibrationReceipt {doe, targets, fit, benchmark}`
    is already the *unit-card* calibrate-down receipt in §13.7 step 5. Three meanings share two names.
  - **The fix.**
    - The planner fit receipt is `FitReceipt` with §24.5's fields, which the §24.5 step 5 evaluator reads as
      `receipt.theta_point`.
    - The single home is §24.5.
    - §13.7 keeps `CalibrationReceipt` for unit cards.
- **Change:**

```diff
# 03_partIII_a.md §13.6
-    pub receipt: FitReceipt,                   // DOE digest; checked against the seal commitment
+    pub receipt: FitReceipt,                   // §24.5 is the single home: {doc, observations, theta_point, residual, method}

# 06_partIII_d.md §24.5
-                          pub receipt: CalibrationReceipt }
+                          pub receipt: FitReceipt }   // not §13.7's unit-card CalibrationReceipt
-pub struct CalibrationReceipt { pub doc: Digest32 /* PlannerDocument */, pub observations: Vec<Digest32>,
+pub struct FitReceipt { pub doc: Digest32 /* PlannerDocument */, pub observations: Vec<Digest32>,
```

---

## Low

### R2-cc_1-22 · Processing gain: the text says 6%, the arithmetic uses 5%

- **Target:** `03_partIII_a.md` §13.2. Anchor: "200,000 × $90 × 5%".
- **Category:** correctness (arithmetic). **Severity:** low.
- **Rationale:**
  - The sentence cites "about 6% of crude input by volume, RR6". RR6 L1183 says "roughly 6%".
  - The product uses 5%: 200,000 × 90 × 0.05 = $0.90M. At the stated 6% it is 200,000 × 90 × 0.06 = $1.08M/day.
- **Change:**

```diff
-would mis-state about $0.9M/day at 200 kb/d (200,000 × $90 × 5%; illustrative, B1).
+would mis-state about $1.1M/day at 200 kb/d (200,000 × $90 × 6% = $1.08M; illustrative, B1).
```

### R2-cc_1-23 · HT example: 3.4 °C is not "inside" a 0.5–3 °C/month band "for a month or so"

- **Target:** `04_partIII_b.md` §18.2 worked example. Anchor: "inside RR6's 0.5–3 °C/month band for a month or so".
- **Category:** correctness (wording). **Severity:** low.
- **Rationale:**
  - 3.4 °C exceeds a month's deactivation even at the band's top: 3.4/3 = 1.1 months.
  - At the band's bottom it is 3.4/0.5 = 6.8 months.
  - The correct reading is "about 1–7 months of ageing".
- **Change:**

```diff
-3.4 °C, inside RR6's 0.5–3 °C/month band for a month or so of ageing. Severity consumes catalyst life and moves the
+3.4 °C, which RR6's 0.5–3 °C/month band accumulates in about 1.1–6.8 months of ageing (3.4/3; 3.4/0.5). Severity consumes catalyst life and moves the
```

---

## Cross-part requests (outside my `-` scope; named so the integrator can route them)

- **Part V §35.2 CrudeTrader row:** "delivered cost vs P\* (E067)" → "vs P\*_truth", plus a `cvc_miscalibrated`
  diagnostic (R2-cc_1-01).
- **Part V §35.5 `WakeTrigger`:** add `ObligationDue { obligation }` (R2-cc_1-18).
- **Part V §38.5 lever table:** add a "Turnaround timing shift (DC-CAT-TA-TIME)" row with status "price-driven;
  activation per rule" (R2-cc_1-09).
- **Part VI `forl orient sitrep`:** serve `LeverRungMap` (R2-cc_1-11) and CVC `resolve` actions (R2-cc_1-13).
- **Part X §66 registry:** mint the new gates: G-PS-09, G-REG-03, G-REG-04, G-SR-IDENT-TEST, G-SP-LEVER and
  G-CVC-01. Also fold G-PS-05 into G-SP-04 (R2-cc_1-10).

PASS REVIEW DONE reviews/R2_cc_1.md
