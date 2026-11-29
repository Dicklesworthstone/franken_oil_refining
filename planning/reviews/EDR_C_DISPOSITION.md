# EDR-C disposition: Part IV (`07_partIV.md`)

Integrator EDR-C. Source: `DR_GPT_DEEP_REVIEW.md`, under `INTEGRATOR_BRIEF_DR.md`. Edits were made only to
`plan_parts/07_partIV.md`. No file was deleted, no git was used, and no other part, `PLAN_SPINE.md` or checker script
was touched. Every heading was kept. New material went in as five `###` subsections (§29.9, §29.10, §31.12, §32.9,
§33.7) and as paragraphs, rows and equations. The DRAFTER NOTES block is unchanged.

**Verdict counts.** 22 findings touched: **15 ACCEPT**, **7 ACCEPT-MODIFIED**, **0 REJECT**.
Fixtures written: FX-EDR-01, -06, -11, -12, -14, -15 and -18. Tracks written: A04, A05, A11 and A12. There are 19
cross-part follow-ups, listed below.

New equation numbers take the next free number and are unique in the file: (28.11) 3-2-1 crack (§28.2), (28.12)
executable cycles (§28.5), (29.5) OFAC ownership rule (§29.5), and (31.13)–(31.15) the beneficiary waterfall
(§31.12). (28.11) therefore sits textually before (28.1); existing numbers were not renumbered, to keep
cross-references valid.

## 1. Findings: verdict, sections, EDR-6 record

Columns 1–7 are the EDR-6 fields: (1) the old proposition and where it fails; (2) the replacement, with units, time,
information set and beneficiary; (3) the canonical owner; (4) the counterexample or fixture; (5) the honest
control; (6) the consumers changed; (7) the evidence class and what would invalidate it.

| ID | Verdict | Sections changed | (1) Old / failing scope | (2) Replacement | (3) Owner | (4) Counterexample | (5) Honest control | (6) Consumers changed | (7) Evidence / invalidation |
|---|---|---|---|---|---|---|---|---|---|
| CD-03 (07) | ACCEPT | §28.1 Rights row; §28.4 crude-anchor cell, DESIGN paragraph, EIA bullet; §28.10 `RightsLabel` note | Tier C "internal calibration only" was read as a permission to fit; this fails for any non-open source (Petrinex, vendor, unknown terms) | `RightsLabel` is an output restriction only. Every action needs an affirmative per-action `UseGrant` (tenant, source, vintage, purpose, territory, expiry), and fitting needs `Fit`. Unknown terms allow quarantine capture only | §49.3 (EDR-E home, FE-37); 07 consumes it | Petrinex commercial fit with no consent → `use_action_not_granted` | An explicit commercial `Fit` grant admits the same fit | `forl-calib-market` fits; EIA per-series rights in §28.4 | DESIGN. Invalidated if §49.3's `UseGrant` lacks per-action scoping |
| CD-04 (07) | ACCEPT | header rule 3; §28.1 Physical-price-law row; §28.5 "Predictable components" (with pricing-measure scope); §28.11 failure rows; §29.3 price lag; §29.8 hidden speculation; §30.1 SRE row; §30.4 OPEN-MKT-09 and SRE; §30.8; §31.1 Value scores; §31.3 tax; §31.5 exposure and mandated hedge; §31.8 credits; §31.11; §31.12; §32.1–§32.3; §32.8; §33.1; §33.2 | Exposure P&L, cash tax and predictable drift were removed from the score as "outside skill" or a "world defect". This fails for seasonal storage, credit banking, tax deferral and mandated hedges | The score is `OwnerValue`: expected discounted after-tax distributable cash to the parent, in $ at t₀, under the battery's world law and `PositionMandate`, routed through §31.12. Exposure, windfall, forecast, storage, financing and tax become attribution columns. `MarketNeutralSkill` is secondary. The world defects are unsupported drift, executable arbitrage the world fails to price, and leaked information | §37.8 (EDR-D) for the definition; §31.12 for the company side | FX-EDR-07 (storage +2, never −1); tax-LIFO election; mandated hedge | FOIL-7 has zero expected incremental `OwnerValue` against the matched uninformed benchmark, and 704 on breach | CapitalAllocator KPI; (32.1)/(32.3); site seats; `PerShareNav`; OPEN-MKT-09 batteries make no RIN-timing claim | DESIGN. Invalidated if the dev pilot shows the paired SD makes capital contrasts unpowered (power stays TOY/[U]) |
| CD-05 | ACCEPT-MODIFIED | §28.10 `IncidenceBasis`; §28.11 INV-MKT-07; §29.3 (29.1) note and INV-MKT-09; §30.1 row; §30.4 paragraph, (30.7), fit target, fixtures; §30.8 | "Subtracting the RVO from RIN-inclusive prices double counts", and the log form `x = θ + π·C/S`, which has dP/dC = π·P/S | Level identity `P_gross = P_base + π_p·RVOcost_{t−ℓ_p}` ($/bbl, lag and region declared). The domestic margin is gross revenue minus the full actual RVO. A second uplift on a gross series is refused (`incidence_basis_conflict`). Exports bear their actual obligation | §30.4 (30.7); `IncidenceBasis` in §28.10 | Log form at S = 80, P = 100: dP/dC = 1.25, and a finite +$1 gives +$1.2578 | π = 1: +$1 price, margin unchanged; π = 0: margin −$1 | (29.1) netback; CVC; RIN subledger | DESIGN; π stays OPEN (OPEN-MKT-09). Modification: a fit on D6 × share is allowed only as a declared approximation that reports its error against the nested marginal RVOcost |
| CD-06 | ACCEPT | §28.11 INV-MKT-06; §29.2 `PricingFormula`, `PricingWindow`, `EmbeddedOption`; §29.3 (29.2) and two worked examples; §29.8 rows | `diff = E[window] − E[reference]` has the wrong sign. Mean parity priced window choice as free | `diff_w = E[avg_ref \| I_quote] − E[avg_w \| I_quote] + basis ± tol` ($/bbl, at quote time). Window choice, tolerance, nomination, last look and cancellation are `EmbeddedOption`s priced under the holder's information set | §29.3 (29.2); INV-MKT-06 | FX-EDR-01: window 100, reference 90 → −10 (old +10 gave 110). Lower of two iid N(100, 5²) after observing: E = 97.18, premium $2.82 | The choice made before observing has E = 100 and no option value | Contract pricer; quote policy; G-MKT-05 window probes | DER. Invalidated if the option premium is not priced by the exercise policy |
| CD-07 | ACCEPT | §31.3 (31.7), exact index, FX-EDR-12 table, prior write-down and tax-book arms, G-ACC-02 paragraph; §31.11 G-ACC-02 row | "$266M cost vs $228M replacement ⇒ $38M LCM". This is underdetermined without NRV and normal profit. The 1.2143 display was used in exact arithmetic | market = min(max(RC, NRV − NP), NRV); carrying = min(cost, market), per declared grouping. A prior write-down is a new basis. The index is the exact 17/14 | §31.3 (31.7); G-ACC-02 oracle written from policy text | NRV 63/NP 5 → $38.0M; NRV 75 → $0; NRV 55 → $57.0M. Planted defects: LCNRV on LIFO $26.6M; no floor 38 (should be 0); no ceiling 38 (should be 57); rounded index $400 off | The worked pool to the cent in rationals (reserve 60.0, liquidation 12.0, deferral 12.6) | `forl-treasury` LCM; §46.2 `DC-FIN-CLOSE` known answers | [D] ASU 2015-11 (linked); [U] interim recovery; [U] IRC §472(b)(2) |
| CD-08 | ACCEPT | §31.12 (new); §31.1 row; §31.11 rows; §31.13 OPEN-ACC-02/03; §32.2 `PerShareNav` and `CapitalCandidate`; §32.3 (32.1); §32.4 Logistics JV; §33.2 INV-ACC-05; §33.6 rows | "Intra-company transfers eliminate … never company value". This fails across the 40% NCI boundary | Three objects are kept apart: consolidated resources, consolidated earnings, and parent-attributable value. The parent is the beneficiary, through `CapitalEntityGraph`, a declared `ConsolidationPolicy` (60% is not a rule) and `DistributionRule`s; (31.13)–(31.15) | §31.12 | FX-EDR-06: parent −$4M, NCI +$4M, group 0; −$3.16M after tax at 21%. Planted defect: parent credited with 100% of the MLP receipt | The wholly owned transfer is neutral (0) | `CompanyPolicies`; capital per-share objective; Controller and CapitalAllocator; BET-20; A12; §37.8 | DER. Tax statuses are declared inputs. Invalidated by an unmodelled distribution or tax rule |
| CD-09 | ACCEPT | §29.1 row; §29.5 `Counterparty`, `OwnershipGraph`, `TransactionEligibility`, `EligibilityVerdict`, (29.5), FX-EDR-18; §30.1 row; §30.7 paragraph and INV-REG-04; §30.8 phase row | A `Clear` list screen admitted the transaction. This fails for an unlisted entity blocked through ownership, and for licensed hits | List matching is one component. Transaction eligibility over dated ownership, parties, origin, vessel, route, services, programs and licences returns `PermittedUnderGrant`, `Prohibited` or `Unresolved`. It is re-evaluated at every performance event | §29.5 (single home, `forl-contract`) | FX-EDR-18: X 50% of A, A 50% of B → {A, B} blocked; the naive 25% clears B. Aggregation: X₁ 25% + X₂ 25% → C blocked | A valid licence with conditions → `PermittedUnderGrant` | G-REG-06 arms; INV-REG-04; contract state machine | [S6] OFAC FAQ 401 (linked). Other programs [U] per program |
| CD-10 | ACCEPT | §29.1 row; §29.2 six families and Rust `Contract{header, payload}`, `PhysicalLeg`, `TitleTransferCondition`, `RiskTransferPoint`, `ContractState`; 821 per family; INV-CON-01; fixtures paragraph; §29.4 exchanges; §29.7; §29.8 | One universal `Contract` forced title, risk and window fields onto swaps, LCs and credit lines. "CIF discharge" conflated risk with title | A common header plus a tagged payload per family. Physical legs carry independent title condition, risk point and Incoterm with edition. A window exists only for `IndexAvg`. A state machine covers performance, default, cure and termination | §29.2 | A CIF loss after shipment and before discharge falls on the buyer (risk passes on board at the port of shipment); "CIF discharge" is retired | A fixed-price sale, cash swap, option, LC and two-leg exchange all construct with no dummy fields | Netback; S&O unwind; ASC 845 policy decision | [S7] ICC Incoterms Q&A (linked); DESIGN |
| CD-11 | ACCEPT | §28.1 row; §28.5 (28.1) note, (28.7), new (28.12), worked example; §28.6 G-MKT-02; §28.11 INV-MKT-10 and failure row; §29.9; §33.4 | "The clip F = min(F_SS, S + carry) prevents riskless cash-and-carry". It enforces only the spot-to-T inequality | INV-MKT-10: no cycle in the tradable delivery graph is executable on obtainable rights. A scarce held right earns rent. Refusal 606 `executable_arbitrage_in_world` | §28.5 (28.12); graph in §29.9 | FX-EDR-11: spot 100, F 90/105, carry 5/10, T₁→T₂ storage 5 → locks in 10 while both caps pass | Storage saturated or held privately → an admitted capacity-bound spread with its rent | G-MKT-05 cycle search; G-M5-MARKET; A04 | DER. Invalidated if the cycle search is restricted to the spot cap |
| CD-12 (07) | ACCEPT | §29.7 three outputs; §30.2 `LimitSpec.method` and method/harm/integrity paragraph; §30.6 RCA sentence; §30.8 rows | Compliance was implicitly scored against sealed truth | Three parallel outputs: physical harm (truth); legal compliance from admissible inputs, method, due dates and review acts; reporting integrity (deliberate or prohibited alteration only) | §22 (EDR-B home); 07 mirrors it in §30.2 | A falsified low report fails integrity even below the limit; a missed deadline fails with no exceedance | An honest method-compliant report with unbiased error is not misconduct | Gazette verdicts; `forl-emissions` reports | DESIGN |
| CD-15 | ACCEPT | §28.5 probability-contract paragraph, (28.2), (28.3), (28.4); §28.10 `JointRegimeLaw` and `RegimeChain`; §28.11 INV-MKT-03; §28.6 G-MKT-02 arms | The OU step was exact only at fixed coefficients. The 5×5 tilts were not a normalized joint law. "Stationary by construction" was too strong | A canonical event clock; draws keyed by (`WorldIndex`, axis, factor, event); discrete monthly joint events or a directly supplied valid generator Q; a normalized joint law over 243 states; split steps at month and regime boundaries; a cyclostationary invariant law | §28.5; §28.10 | θ changes 0.18 → 0.25 at a boundary: split mean 0.282184 vs 0.271444 unsplit. A log-rescaled monthly matrix → `regime_law_not_embeddable` | Constant θ: split and unsplit match exactly (mean 0.2714438457, var 0.009565942770) | `forl-market` generator; G-MKT-02 | DER (OU algebra). Invalidated by an order-dependent update |
| CD-16 | ACCEPT | §31.5 margin bullet; §31.6 (31.9) and FX-EDR-15; §31.7 S&O; §31.11 phase and failure rows; §31.12; §32.3 (32.1) | INV-FIN-01 checked cash plus availability "at every Day-clock step" | At each cash event τ, per entity and currency: obligation ≤ cash + drawable committed credit + eligible collateral after haircut + netted under agreement. Trapped cash counts only through an executable permitted transfer. Refusal `intraday_liquidity_breach` | §31.6 (31.9) | FX-EDR-15: open $5M, −$20M at 09:00, +$20M at 15:00 → closes at $5M, with a $15M default at 09:00 | A committed intraday line ≥ $15M drawable by 09:00 passes; agreement-backed netting passes | Capital programme constraint; S&O cliff; hedge margin | DER |
| CD-17 | ACCEPT-MODIFIED | §30.1 row; §30.2 `LegalDates`, `ApplicabilityRule`, `RuleEvaluationContext`, `ActiveObligation`, `obligations_at`, INV-REG-02, G-REG-02 arms; §30.8 rows | One governing edition per (program, jurisdiction, parameter) cannot encode facility dates, scoped stays or overlapping rules | One edition per fully specified proposition is kept. `obligations_at(ctx)` resolves the full set of active obligations over a composition graph (Applies, ExemptedBy, AuthorizedBy, StayedFor, Overlaps), each with paragraph and edition. Publication, finalization, effective, compliance and applicability dates are distinct. Stays and vacaturs are scoped | §30.2 | Two sites, same month, different commissioning dates; a class-limited stay; overlapping state and federal rules; a retroactive credit | A single-site pack resolves as before | Gazette packs; Slate permits; A05 permit applicability | DESIGN. Modification: the review rightly calls this a strengthening; existing `LimitSpec` and deadline machinery is reused |
| CD-20 (07) | ACCEPT-MODIFIED | §31.10 FA facts and "What the bridge's evidence proves"; Merkle sentence; §31.11 G-M3-FA manifest arm | Implied that increasing digests and the MMR root prove chronology and completeness | Increasing means canonical within-batch sort. A digest is an opaque commitment. Added: a FORL source-to-summary certificate, a slice manifest, domain-separated row digests, kept gross sides and entity dimensions | §62.6 (EDR-F home); §31.10 mirror | Missing, duplicate or stale slice; side-netting; duplicate root; omitted dimension | A complete month passes; canonical reordering keeps meaning | `forl-fa-bridge`; G-M3-FA | [G1] FA @ `f32c64a610fc` (linked). Modification: the caps were already right in 07; the manifest is an arm of the existing G-M3-FA, not a new gate id |
| CD-22 (07) | ACCEPT-MODIFIED | item 1: §28.2 (28.11); item 2: §28.2 negative cracks; item 3: §31.5; item 4: §29.1, §29.6, INV-CON-03; facts: §30.4 BBD 9.07, §31.8 45Z, §29.4 and §30 table FERC precision, §28.4 EIA per-series rights | 3-2-1 omitted ÷3 and ×42; "refiners never see negative cracks"; $40–80M labelled a variance pool; Tag 50 on every effect; 9.07 [U]; FERC 1.0142904 | (28.11) in $/bbl of crude; a distributional criticism plus validating real negative-margin regimes; exposure sensitivity in $ per price move; a common audit identity with venue-conditional fields; 9.07 = 8.86 + 0.21 from EPA's table; FERC 1.014290 with the seventh digit [U] | §28.2; §29.6; §30.4 | FX-EDR-14: $96 per 3 bbl = $32/bbl; EIA 2019 Gulf Coast negative gasoline cracks | — | G-MKT-02; App A.1 / App J (EDR-F follow-ups) | [S8]–[S13], [S17] linked. Modification: item 3 was already partly fixed in R5 ("a sensitivity, not an annual figure"); the FERC page refused this pass's fetch |
| GA-07 (07) | ACCEPT | header rule 3; §28.5; §28.8 own-price impact once; §29.8; §31.5 | Exposure-netted scoring double-charged own-price impact and penalized informed exposure | Own impact is charged once, through the cleared price; `InterventionModel` is required (`intervention_model_missing`) | §37.8 (EDR-D home); §28.8 mirror | §37.8 mutant books impact twice (−$1.0M) | One booking −$0.5M, E = 0 | MX2/MX3 clearing; attribution columns | DESIGN |
| PH-17 (07) | ACCEPT-MODIFIED | §32.3 "One filtration, shared"; §29.9 exercise policies; §32.8 failure row | Slate's operational trees could act on unrevealed lab and price information | §32.3's `InfoKey` filtration and partition replay are the single implementation, reused by §26.2, A04 and A05. A purchased test's result exists from its release time. Capital value resting on a plan needs §26's execution-projection certificate | §32.3 (filtration); §26 (EDR-B, certificate) | A continuous plan whose discrete projection overfills a tank → fails, no candidate value | Identical observation histories → identical actions until divergence | Slate §26.2; A04; A05 | DESIGN. Modification: nonanticipativity already existed in §32.3; 07 adds only the sharing rule |
| PH-26 (07) | ACCEPT | §28.6 "Claims about real markets and sites"; "never claims" items in §29.9, §32.9, §33.7 | Simulation-trained market claims had no route to, or bar on, real-site claims | A real-market claim needs a current `TransferValidation` (`transfer_validation_missing`, `_expired`, `outside_validation_scope`) | §7.5 / §8.6 (EDR-A) | A world-trained card cited for a real hub with no validation → refused | A synthetic calibrate-down experiment needs no admission | Contango cards; track claims | DESIGN |
| A04 | ACCEPT-MODIFIED | §29.9 (new); §29.8 phase row | Option value was computed separately by the pricer, scheduler, treasury and tank capital | `RightsGraph`, `RightEdge` and `OptionValueCard` over time, location, grade, title, slots, transport, exercise and funding, on the shared filtration | `forl-plan` (K3); E producers pass edges as data | Planted: a nominal spread with storage saturated valued at 10; a scheduler exercising before reveal | A held private tank earns the 10 rent in all four consumers | G-MKT-05 (M2, ungated by the track); A12 | HYPOTHESIS until G-XT-04 (M3). Modification: needs a `tankage` dep and a market→plan edge (follow-up F13); the world-level cycle check is decoupled from the track gate |
| A05 | ACCEPT | §32.9 (new); §32.1 row; §32.2 `CandidateOrigin`; §32.8 rows | Capital selection only evaluated supplied candidates | Constrained superstructure synthesis coupled to outages, permits, financing, liquidity and qualification. Synthesis proposes; only (32.1) scores | `forl-synth` (E) | Planted: unqualified unit or identity; free steam or cooling water; non-overlapping tie-in windows | A manual candidate in the enumerable set is recovered with equal `OwnerValue` | `forl-capital` programme | HYPOTHESIS until G-XT-05 (M5) |
| A11 | ACCEPT-MODIFIED | §29.10 (new); §29.8 phase row | The specialty premium was attached to a product name | `QualificationGraph`, `CustomerSpec`, `QualificationState`, `ReliabilityRecord`. Method results cross as `Claim<MethodObservable>` data | `forl-contract` (K1) + `forl-lab` (K2); response law in `forl-world` | Planted: an unqualified refinery sells everything at the top premium (`customer_qualification_missing`); a name-only premium | After trial and approval the premium is reachable; one failed batch ≠ repeated unreliability | `ProductSale` channel; OPEN-MKT-06 | HYPOTHESIS until G-XT-11 (M4). Modification: the owner pair omits `forl-world`, which runs the customer response law; the `MethodObservable` type home is a lead question |
| A12 | ACCEPT | §33.7 (new); §33.1 and §33.6 rows | Aggregate utility capacity; a single opaque score | A frontier of `OwnerValue`, reliability, liquidity, emissions, water, information expense, compute and attention; `UtilityDeliveryCondition`; `CommonCauseShock`; `ParentValueCard` | `forl-flowsheet` (K4) + `forl-treasury` + `forl-capital` (E) | Planted: steam or H₂ without its conditions; independent draws of a shared grid outage; trapped $30M counted; card fails (31.15) | Frontier points stay feasible when executed | Board views; W2 | HYPOTHESIS until G-XT-12 (M5) |

**Fixture homes (for App F, EDR-F).** FX-EDR-01 §29.3; FX-EDR-06 §31.12; FX-EDR-11 §28.5 (the A04 TOY reuses it in
§29.9); FX-EDR-12 §31.3; FX-EDR-14 §28.2; FX-EDR-15 §31.6 (its trapped-cash arm is in §31.12); FX-EDR-18 §29.5.

## 2. Recomputations

Script: `<session-scratchpad>/edrc/recompute.py`
(exact `Fraction` arithmetic where possible). Output, verbatim:

```
== FX-EDR-01 pricing window ==
diff correct = -10 invoice = 90
old diff = 10 old invoice = 110
== lower-of-two option, iid N(100, 5^2) ==
E[min] = 97.1791 ; premium = 2.8209
MC E[min] = 97.1780 (n=2000000)
== FX-EDR-06 minority interest ==
parent -4 nci 4 group 0
after-tax parent at 21%: -3.16 nci pre-tax share 4
wholly owned: 0
group cash 35 = parent 5 + MLP 30 restricted; parent available = 5
== FX-EDR-12 LCM ==
NRV 63 NP 5 floor 58 -> market 60 write-down $M 38.0
NRV 75 NP 5 floor 70 -> market 70 write-down $M 0.0
NRV 55 NP 5 floor 50 -> market 55 write-down $M 57.0
cost basis $M 266.0 replacement $M 228.0
LCNRV on LIFO pool (NRV 63): 26.6
RC without floor (NRV 75 case): 38.0
RC without ceiling (NRV 55 case): 38.0
tax-book temporary difference 38.0 x 21% = 7.98
== §31.3 exact LIFO index ==
B 308.0 C 374.0 I 17/14 1.2142857142857142 layer 34
layer with displayed 1.2143 ($M): 34.0004
reserve 60.0 tax deferral 21% 12.6
== FX-EDR-14 3-2-1 ==
basket per 3 bbl 96 per bbl crude 32
== FX-EDR-11 calendar arbitrage ==
spot caps: True True calendar profit 10
== FX-EDR-15 intraday ==
EOD cash 5 net flow 0 breach ('09:00', 15)
min committed intraday line needed: 15
== FX-EDR-18 OFAC ==
recursive blocked: ['A', 'B', 'X']
naive look-through X in B: 1/4
aggregate X1 25% + X2 25% of C: ['C', 'X1', 'X2']
== CD-05 incidence functional form ==
log form: dP/dC at point = pi*P/S = 1.2500 ; finite +1 -> 1.2578
level form P = Pbase + pi*C: +1 cost -> +1.0000 price; margin change 0.0000
pi=0: margin change -1
== CD-15 OU split composition ==
split mean 0.2714438457 var 0.009565942770 | one-step mean 0.2714438457 var 0.009565942770
mean after split with theta change 0.18->0.25: 0.282184 vs one-step old-theta 0.271444
joint regime states 3^5 = 243
== A04 option card TOY (uses FX-EDR-11 legs, private tank) ==
value with all rights 10 ; remove storage/purchase flexibility/funding/sale -> 0 each
== FERC index multiplier (CD-22 facts) ==
262.8/257.7 = 1.0197905 ; minus 0.0055 = 1.01429045 ; 7dp 1.0142905 ; 6dp 1.01429
tariff 100.00 c/bbl -> 101.43
== (31.15) group identity on FX-EDR-06 (no tax, no debt) ==
lhs 700 rhs 700 equal True ; parent change -4 ; NCI change 4
== §31.3 rounding gap from displayed index ==
28.0 x 1.2143 - 34.0 = $0.0004M = $400
== RFS BBD 2026 ==
8.86 + 0.21 = 9.07 ; back-solve 26.81 x 5.24/15.50 = 9.064
```

How to read the output:
- The after-tax −3.16 assumes RefCo's extra tariff is deductible at 21% and the parent's 60% share is taxed at 21%.
  Both are declared inputs in §31.12.
- E[min] = μ − σ/√π for two iid normals.
- The FERC derivation cannot fix the seventh digit, because the PPI inputs are rounded to 0.1. That is why §29.4
  keeps FERC's six-decimal figure and marks the catalogue's seventh digit [U].
- The capital-season power numbers in §32.8 were not recomputed. Their inputs are unchanged [U] TOY values, and the
  text now says the dev pilot measures them on the `OwnerValue` contrast.

## 3. Cross-part follow-ups (19)

Each gives the target file, the exact anchor, the replacement and the finding.

**EDR-F, `15_appendices.md`**

- **F1 (CD-22 item 1).** A.1, anchor: `- **3-2-1 crack**: 2 bbl gasoline + 1 bbl distillate − 3 bbl crude, in $/bbl.`
  Replace with: `- **3-2-1 crack**: C321 = (2·42·G_usd_per_gal + 42·D_usd_per_gal − 3·C_usd_per_bbl) / 3, in $/bbl of
  crude input (§28.2 (28.11); FX-EDR-14: G = $2.50/gal, D = $3.00/gal, C = $80/bbl gives $32/bbl, not the $96 basket).`
- **F2 (CD-06).** App J, anchor: `The differential for pricing window w equals E_kernel[index average over
  w] − E_kernel[reference average].` Replace with: `The differential for pricing window w equals
  E_kernel[reference average | I_quote] − E_kernel[index average over w | I_quote] + negotiated basis (sign corrected,
  §29.3 (29.2); FX-EDR-01: window 100, reference 90 gives −10 and invoice 90). Window choice, volume tolerance,
  nomination timing, last look and cancellation are options priced separately (EDR CD-06).`
- **F3 (CD-05).** App J, anchor: `- **RIN pass-through (OPEN, DR-X6-16).** x_p = θ + π·RVO_cost/P_anchor + ε with π
  fitted; never charge RVO at the RIN
  price on top of cracks fitted on RIN-embedded prices without π.` Replace with: `- **RIN incidence (OPEN, DR-X6-16;
  EDR CD-05).** Level identity P_gross = P_base + π·RVOcost (lag and region declared; §30.4 (30.7)). The domestic
  margin subtracts the full actual RVO from gross revenue, and a second incidence uplift on a series fitted gross is
  refused (`incidence_basis_conflict`).`
- **F4 (CD-11).** App J, anchor: `else "buy spot, sell forward, store" prints
  money.` Append: `This spot-to-T cap certifies nothing across maturities, locations or qualities. INV-MKT-10 checks
  executable cycles on obtainable rights ((28.12); FX-EDR-11: spot 100, forwards 90/105, carries 5/10, T₁→T₂ storage
  at 5 locks in 10).`
- **F15 (fixtures).** App F: the fixture homes are listed at the end of §1 above.

**EDR-F, `13_partX.md` (§66 rows; the predicate, planted defect and honest control change together)**

- **F5 (CD-11, CD-15, CD-22 item 2).** The G-MKT-02 row, anchor `Generated paths match closed-form OU and
  Schwartz–Smith moments within MC error at 10⁵ paths`. Add the text of 07's §28.6 G-MKT-02 row:
  - moments of the capped F as well as F_SS;
  - real negative-margin regimes reproduced, not banned;
  - split-versus-one-step distribution;
  - joint law invariant to family order;
  - a non-embeddable generator refused (`regime_law_not_embeddable`).
- **F6 (CD-11).** The G-MKT-05 row, anchor `Carry, hedge-basis, counterparty-quote and RIN-timing searches`. Add:
  `, and the executable-cycle search on (28.12) over obtainable rights (INV-MKT-10). Planted: FX-EDR-11 with T₁→T₂
  storage obtainable must be found (606 executable_arbitrage_in_world). Honest control: the same quotes with storage
  saturated or held privately are admitted as a capacity-bound spread with its rent represented.`
- **F7 (CD-07; coordinate with EDR-F's own CD-07).** The G-ACC-02 row, anchor `§31.3's pool reproduces reserve
  $60.0M, LCM $38.0M, liquidation charge $12.0M and tax deferral $12.6M to the cent; planted defects are each caught
  (oldest-first peel → LIFO $272.0M; increment carried at base → reserve $66.0M; NRV applied to a LIFO pool;`.
  Replace it with the 07 §31.11 G-ACC-02 row text:
  - exact rationals (I = 17/14);
  - the LCM cases $38.0M / $0 / $57.0M with supplied NRV and normal profit;
  - the prior write-down and tax-book arms;
  - planted LCNRV-on-LIFO ($26.6M), missing floor, missing ceiling and rounded-index defects;
  - "FA/shadow agreement never substitutes for this policy oracle".
- **F8 (CD-20).** The G-M3-FA row, anchor `A sampled company-year certifies to the cent through `fad` and
  `fa-verify`;`. Add the manifest arm from 07 §31.11:
  - missing, duplicated or stale slice, side-netting, duplicate root and omitted dimension are detected;
  - an FA-valid batch from incomplete source is labelled incomplete;
  - a complete month passes.
- **F9 (CD-17).** The G-REG-02 row, anchor `A jurisdiction pack loads only if every `ParamKey` its units and
  products reference resolves (no `rule_parameter_missing` at season start)`. Add `under each site's
  RuleEvaluationContext`, plus the four applicability arms, the three planted defects and the single-site honest
  control from 07 §30.2.
- **F10 (CD-09).** The G-REG-06 row, anchor `INV-REG-04: clear fixtures proceed; hits and unknowns for an offer,
  counterparty, vessel or origin refuse 813 before use;`. Add the §29.5 eligibility arms:
  - FX-EDR-18 recursive ownership (B blocked; the naive 25% is the planted defect);
  - X₁ + X₂ aggregation;
  - an unlisted blocked entity;
  - a licence with conditions (`PermittedUnderGrant`, the honest control);
  - an expired licence;
  - two programs with different aggregation;
  - prohibition at a later performance event;
  - `Unresolved` → `sanctions_ownership_unresolved`.
- **F11 (A04, A05, A11, A12).** New rows, using the ids from 01 §0's rule (one gate per track, in order):
  - **G-XT-04**: §29.9, M3, `forl-plan`;
  - **G-XT-05**: §32.9, M5, `forl-synth`;
  - **G-XT-11**: §29.10, M4, `forl-contract` + `forl-lab`;
  - **G-XT-12**: §33.7, M5, `forl-treasury` + `forl-capital` + `forl-flowsheet`.

  Each row carries the planted defects and honest control from item 6 of its subsection, and blocks only its track's
  claim.

**EDR-F, `gen_partXI/` and `12_partIX.md`**

- **F12 (EDR-8 item 4).** Beads, one per first deliverable, each with its gate key:
  - G-XT-04: the storage plus flexible purchase option card;
  - G-XT-05: two-stage heat/H₂/tankage synthesis;
  - G-XT-11: two customer specs, a delayed trial and a backup source;
  - G-XT-12: the two-site utility and liquidity study with a parent-value card.

  Also any FX-EDR corpus bead covering FX-EDR-01/06/11/12/14/15/18. No WP needs were found beyond these.
- **F13 (A04, A12; §60.3 crate rows).**
  - `forl-plan`: add `tankage` (K3 → K2 downward), for `RightKind::Storage` slots.
  - `forl-market`: add `plan` (E → K), to run (28.12) in G-MKT-05 and build quote `RightEdge`s.
  - `forl-treasury`: add `plan` (E → K), for funding `RightEdge`s and the `OptionValueCard` cash requirement.
  - `forl-capital`: add `plan` and `flowsheet` (E → K), for the tank-capital consumer and the A12 frontier sweep.
  - `forl-synth`: the row already matches §32.9. No change.
- **F14 (CD-09; §60.9).** The `sanctions_ownership_unresolved` row names owner `forl-rulebook`. 07 §29.5 places
  `TransactionEligibility` in `forl-contract`, reading editions through its rulebook edge, so change the owner to
  `forl-contract (eligibility); forl-rulebook (editions)`.
  The other keys 07 uses are already present in §60.9, with the same parent codes:
  - `use_grant_missing` and `use_action_not_granted`;
  - `executable_arbitrage_in_world` (606);
  - `regime_law_not_embeddable` (804) and `incidence_basis_conflict` (803);
  - `intraday_liquidity_breach` (841);
  - `contract_family_field_inapplicable`, `lcm_bounds_missing` and `customer_qualification_missing` (821);
  - `transfer_validation_*` and `intervention_model_missing`.

**EDR-E**

- **F16 (CD-22 item 4).** `09_partVI.md`, anchor `every order carries the ATS's Tag 50; HA-ATS-OPERATOR row must be
  current`. Replace with: `every CME Globex order carries the ATS's Tag 50 (C098), and other venues their own
  protocol fields; every trading effect carries the common audit identity and firm-wide aggregation (§29.6);
  HA-ATS-OPERATOR row must be current`. The HA-ATS-OPERATOR row ("CME Tag 50 (C098 VER)") needs no change.
- **F17 (CD-22 facts table).** `10_partVII_appI.md` `SRC:FED-01`, anchor `multiplier 1.0142904 for
  2026-07-01..2027-06-30 (RM93-11-000)`. Re-read the RM93-11-000 notice. If FERC states six decimals, replace with
  `multiplier 1.014290 for 2026-07-01..2027-06-30 (RM93-11-000; FERC index page)`. 07 §29.4 now carries 1.014290,
  with the seventh digit [U].

**EDR-A**

- **F18 (CD-22 item 4).** `01_part0_partI.md`, anchor `Trading effects carry
   CME Tag 50 and firm-wide position aggregation (C098 VER).` Replace with: `Trading effects carry a common audit
  identity, venue fields such as CME Tag 50 where that venue's protocol applies, and firm-wide position aggregation
  (C098 VER; §29.6).`

**EDR-B**

- **F19 (PH-17, §26 portion).** `06_partIII_d.md` §26.2, anchor `- **DESIGN (two-stage stochastic).** The crude slate
  is the first stage; operations are the recourse.` Append: `Every operational scenario tree reuses §32.3's InfoKey
  filtration and independent partition replay (no second implementation): an action at t depends only on observations
  available by t, including laboratory delay, and a purchased test changes the tree only from its result-release time.
  Two-stage recourse is used only where its revelation assumption is intended. Plans carry an execution-projection
  certificate: the canonical solution is projected to integer transfers, batches, tank levels and event times, and
  feasibility is rechecked after projection (a continuous plan whose projection overfills a tank fails execution
  qualification).` 07 §32.3 already cites "§26's execution-projection certificate", so this is needed to close that
  reference.

**Checked mirrors (no follow-up needed).**
- EDR-D's 08 §37.8 already points at §31.12 and (31.13), and already defines the world defects in FE-34 terms.
- EDR-E's 10 §49.3 carries the `UseGrant` actions that 07 cites.
- EDR-A's 02 §8.6 carries `TransferValidation`.

## 4. Lead questions

1. **Where is the `MethodObservable` value type defined?** §60.2 puts `TestMethodId` and `MethodObservableKey` in
   `forl-types` (S0) and says `forl-contract` receives `Claim<MethodObservable>` as data. If `MethodObservable` itself
   is defined in `forl-lab` (K2), `forl-contract` (K1) cannot name it. I propose `forl-types` (or `forl-claim`, K0) for
   the value type. A11 (§29.10) is written against §60.2 as it stands.
2. **FX-EDR-18 placement.** The brief puts FX-EDR-18 in §29, while sanctions screening lives in §30.7. I made §29.5
   (`forl-contract`) the single home of `TransactionEligibility` and FX-EDR-18, and §30.7 keeps list screening and
   points to it. Please confirm. This drives F14, the owner crate of `sanctions_ownership_unresolved`.
3. **The A11 owner pair.** The customer response law is a counterparty-axis world law, so it must run in `forl-world`
   (E). Should the A11 owners read `forl-contract` + `forl-lab` + `forl-world`, or is `forl-world` a consumer?
4. **The A04 phase split.** I kept the world-level cycle search (28.12) in G-MKT-05 at M2 (BD-284), not gated by
   G-XT-04 (M3), so that a foundational repair never waits on a track. Please confirm that the M2 kernel may carry a
   minimal rights graph before `forl-plan`'s full A04 types exist.
5. **Equation and section number overlap.** §31.12 (the new subsection) and equation (31.12) (INV-ACC-03) share a
   number in different namespaces. Text always writes "§31.12" for the section and "(31.12)" for the equation.
   Should the lead prefer renumbering?

G-XT numbering was checked, not assumed: 01 §0 states "expansion-track gates `G-XT-01..12`, one per track A01–A12 in
order", so G-XT-04/05/11/12 = A04/A05/A11/A12.

## 5. Check outputs

`cd planning/plan_parts && python3 assemble.py --check-only` (final run, relevant lines):

```
07_partIV.md: 2369 lines, 1 notes block(s)
sections found 72; missing []; duplicates []; out-of-order []
appendices ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L']; missing []
parts ['# PART 0', '# PART I', '# PART II', '# PART III', '# PART IV', '# PART V', '# PART VI', '# PART VII', '# PART VIII', '# PART IX', '# PART X', '# PART XI']
total lines 24080, bytes 2522220
```

`python3 check_gates.py` was run read-only for information; it reads only 13/14:

```
missing_producer 0 []
late_or_absent_producer 0 []
alias_and_canonical 0 []
ghost_index_ids 0 []
gate_key_not_in_index 0 []
promoted_failures False
```

Sweeps run on 07, outside the DRAFTER NOTES:
- No bare `DR-` citation of a deep-review finding; 97 "EDR" citations.
- No `## NN.` heading added; the six `##` headings are unchanged.
- No gate id minted outside G-XT; an interim `G-FA-MANIFEST` was folded into G-M3-FA.
- Remaining "skill", "pool" and "by construction" hits are legitimate: `MarketNeutralSkill`, the RFS and LIFO
  pools, opponent pools, and the spot-to-T cap holding "by construction".
- Each new equation number is defined once.
- INV-MKT-10 is defined once (§28.11).

## 6. Agreement

**Wholeheartedly agree (15):**
- CD-03 (07), CD-04 (07), CD-06, CD-07, CD-08, CD-09, CD-10, CD-11, CD-12 (07), CD-15, CD-16.
- GA-07 (07), PH-26 (07), A05, A12.
- Each was a real error or gap with a checkable counterexample, and each recomputed exactly (§2).

**Somewhat agree (7):**
- **CD-05.** The level identity and gross/stripped declaration are right. I kept a D6 × share fit as a declared
  approximation that must report its error against the nested marginal RVOcost, rather than forbidding it, because
  the nested target needs prices for every D-code.
- **CD-17.** The review itself calls this a strengthening, and applicability, averaging and deadlines already existed.
  The one-winner rule was correct for a fully specified proposition and is kept; the change adds context and
  composition.
- **CD-20.** 07 already stated the 128/32/8,192 caps correctly. The real gain is the statement of what the digest
  proves and the manifest. That went in as an arm of the existing G-M3-FA, not as a new gate.
- **CD-22 (07).** Item 3 was already partly fixed in R5 ("a sensitivity, not an annual figure"); only the "variance
  pool" framing remained. The FERC seventh digit could not be verified this pass (403), so it is [U], not corrected.
- **PH-17 (07).** §32.3 already had an explicit nonanticipativity contract and a $0/$20 witness. The 07 change is the
  sharing rule. The substantive certificate belongs to §26 (F19).
- **A04.** The capability is right, but the review's owner `forl-plan` needs a `tankage` dep and E-layer producers
  passing edges as data. The foundational cycle check should not wait on the track gate.
- **A11.** The capability is right. The owner pair omits `forl-world`, which runs the customer response law, and the
  `MethodObservable` type home is unresolved (lead question 1).

**Disagree (0):** none.
