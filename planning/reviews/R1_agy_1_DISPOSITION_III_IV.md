# R1_agy_1 disposition: Parts III and IV (files 03–07)

- **Review:** `planning/reviews/R1_agy_1.md` (Gemini; 32 proposals: 10 critical, 12 high, 8 medium, 2 low).
- **Integrator scope:** `planning/plan_parts/03_partIII_a.md` (§13–§15), `04_partIII_b.md` (§16–§19),
  `05_partIII_c.md` (§20–§23), `06_partIII_d.md` (§24–§27) and `07_partIV.md` (§28–§33). No other file was edited.
- **State check before editing (resumed session).** Grep for every new anchor (`η^stoich`, `Q_cooler`, `F_SS`,
  `OPEN-SP-12`, `9 ApplyMove`, …) found 0 hits in 03–07, so nothing was double-applied. The only lead edit present
  was the Gazette rename. Part V (`08_partV.md`) already carried group G1's merged `forl-gym-contract` traits and the
  Class-9 `(Role, SeatId, MoveId)` ordering, so 06 was aligned to that text.
- **Check:** `python3 assemble.py --check-only` → sections found 72; missing []; duplicates []; out-of-order [];
  appendices A–L; 18,302 lines. Headings and §-numbers unchanged.
- **Counts:** applied 22 · partially applied 4 · other part only 6 · rejected 0 · lead question 0. "Applied" means
  everything aimed at 03–07 went in (a worked number in the rationale may have been corrected); the other-part
  portions are under Cross-part follow-ups.

## 1. Disposition per proposal

| ID | Sev. | Verdict | Reason (one line) | Files and sections touched |
|---|---|---|---|---|
| R1-agy_1-01 | crit | partially applied | Nesting double-count and jet charge confirmed and applied. Two slips in the proposal fixed: D3 is not BBD-eligible, so its P_D4* = min(P_D4, P_D3) is wrong; the two-price example gives $18.8/bbl, not $20.9. π_jet left fitted, not forced to 0 | 07 §29.3 (29.1) and worked example; §30.4 (30.7) and a new TOY worked check |
| R1-agy_1-02 | crit | applied | Arthur's ratio is RR6's own *intrinsic* surface ratio; read as flue gas it gives 80% CO at 700 °C and 2.4× less carbon heat. Mode card, catalyst cooler and riser steam added | 04 §17.3 |
| R1-agy_1-03 | crit | applied | SO₂ was missing although four unit families emit it; trace↔bulk coupling had no exact rule. Carry is per bulk species, not per element, so settlement is single-species and exact. COS/CS₂ left out of the basis with a fail-closed default | 03 §13.9, §14.3, §14.4, §14.8, §14.12 (OPEN-SP-12, -13); 04 §16.2.3 |
| R1-agy_1-04 | crit | applied | F/S = exp((e^{−κτ} − 1)χ + A) is unbounded above for negative χ, so the linear carry bound fails with positive probability. Cap added; the proposal's claim that (28.4) jumps act on χ is dropped ((28.4) acts on x_t) | 07 §28.5 (28.1), (28.7), new "Why the cap" |
| R1-agy_1-05 | crit | other part only | Part X gate rows | — |
| R1-agy_1-06 | crit | other part only | Part VII G-M0-FIDELITY | — |
| R1-agy_1-07 | crit | applied | 06 portion only. Part V §34.7 now holds the merged traits (G1). §25.3's duplicate block becomes a cross-reference that names every method, so no feature is lost | 06 §25.3 (block and loop step 5) |
| R1-agy_1-08 | crit | applied | "Raise y until Aᵀy ≥ c" need not terminate on mixed-sign balance rows. Replaced by the repair-free bound; the Farkas form was re-derived and agrees; worked perturbed-dual check added | 06 §26.6 (header, steps 2 and 4, toy oracle) |
| R1-agy_1-09 | crit | applied | 06 portion; 09 §42.6 is a follow-up. K-layer forl-recon cannot run world branches (FE-02, INV-OWN-02). Replays go to forl-arena, which is layer **V** (§60.3), not E as the proposal says; five-way while live → 314 | 06 §27.7 (comment, `access` field, step 1) |
| R1-agy_1-10 | crit | other part only | Part VII / App. I rights rows | — |
| R1-agy_1-11 | high | applied | The sign error is real. Index arithmetic corrected: 10% ethanol at 2.3 psi in an 8.0 psi base gives 7.49 psi by RVP^1.25, not 7.35. Boost size kept [U]. BOB vs finished E10 split added | 03 §14.10 (row, new paragraph); 05 §20.6 (row, new paragraph) |
| R1-agy_1-12 | high | applied | The 56.1056 divisor gives mmol: the number is right, the unit was wrong. The floor now depends on the evidence: REM bound if O is unmeasured, a warning if O is measured, 105 only on synthetic fixtures | 03 §14.4, §14.12 (OPEN-SP-10 row) |
| R1-agy_1-13 | high | applied | Ceiling 3·min(r/2,1)/(r+1) re-derived; 0.411 > 0.136 at r = 0.1 and −0.020 / −4.42 at r = 5 / 10 recomputed. W_O is not pinned yet (OPEN-SP-11), so ratios come from the §14.5 table, not a hard-coded 64.058 | 04 §18.7, §18.8, §19.6; 05 §22.5 |
| R1-agy_1-14 | high | applied | INV-PS-05 contradicted reformer coke on catalyst (§13.3, §17.8, `ReformerRegen`) and co-processing CO₂ (§18.2). Restated as "no slack coke or CO₂" | 04 §16.2.4, §17.15 |
| R1-agy_1-15 | high | applied | RR6 §1.6: the criterion is S_BN,mix > max I_N, so I_N·V is wrong; ADR-026 sets traces in nmol, not µg/ng | 04 §16.2.3, §17.6 |
| R1-agy_1-16 | high | applied | 03–07 were clean except one blind-rename casualty: D7's note in 07 called FA's own subsystem "Gazette". Restored; the assembler's keep-list protects the restored line ("Docket: Evidence") | 07 DRAFTER NOTES item 1 |
| R1-agy_1-17 | high | applied | 06 portion; 852 is a follow-up. Slate codes → §60.9's 931–934. 405 stays with Warrant (§43.4). 211 is registered, so not "new". The mining-code map now cites §60.9 | 06 §26.12, §27.9 |
| R1-agy_1-18 | high | applied | 06 portion; Part X and App. L are follow-ups. FE-17: Clarabel is proposed, not primary, until OPEN-OWN-17. KILL-M3-SOLVER keeps the admitted backend. SLP subproblems are LPs | 06 §26.0, §26.5 |
| R1-agy_1-19 | high | other part only | Part X registry | — |
| R1-agy_1-20 | high | other part only | Appendix A.2 | — |
| R1-agy_1-21 | high | partially applied | Computable benchmarks, StudyDecl thresholds and an OR for withholding and side channels are adopted. The price-taking π_competitive is rejected: Calvano's Δ normalizes against Nash, and a price-taking base would flag every Cournot oligopoly. Withholding is measured against the cast's own best response | 07 §33.5 |
| R1-agy_1-22 | high | other part only | Part X / VII; ADR-028 already splits G-M4-CALIB | — |
| R1-agy_1-23 | med | applied | (330·45 + 140·95)/470 = 59.9; the heel is 6.4% of the final volume. Verdict unchanged (> 55, < 77). Duplicate `cohorts` folded into `state.origin` | 05 §20.3, §20.10 (INV-TANK-02) |
| R1-agy_1-24 | med | applied | Class 9 ApplyMove with Part V's `(Role, SeatId, MoveId)` wording; the trace gains step 5; G-CLK-ORDER also permutes seat order | 06 §25.4 |
| R1-agy_1-25 | med | applied | 07 portion. §49.3's 4-field `RightsLabel` is canonical (lead ruling on D10); 07 now cross-references it | 07 §28.10, DRAFTER NOTES item 2 |
| R1-agy_1-26 | med | applied | 04 portion. Passport fields listed by reference to §42.4; `GapCause` home is forl-recon §27.7 (G1's correction, consistent with 06) | 04 §16.2.7 |
| R1-agy_1-27 | med | applied | 03 portion; Part VIII is a follow-up. §54.3 drops `generated_id` | 03 §15.4 |
| R1-agy_1-28 | med | partially applied | §62.6's 58 B / 256-bit key adopted. The 10-variant `SlotPhase` stays in 07: it is the complete machine, and §62.6's 8 variants lack `PlannedAtFa` and `Replan` | 07 §31.10 |
| R1-agy_1-29 | med | applied | 03 and 06 portions. Lead ruling: the fork clause becomes G-SP-03b. The doubled "G-SP-03a (G-SP-03a)" is fixed; KILL-SP-TRACT now matches Part X | 03 §13.5, §13.9, §13.10; 06 §24.9, §24.0, §25.8, notes |
| R1-agy_1-30 | med | applied | Gemini targeted 08/09 only; G1 found 05 §22.8 placing the Hse seat in M1 Ops seasons. Moved to M2. G1's suggested "HSE seat in Planning seasons" was not used: Hse is not a Planning seat | 05 §22.8 |
| R1-agy_1-31 | low | partially applied | Units are right in spirit, wrong in detail. Pour/cloud: RR6 gives °R, and any absolute scale cancels. Flash: K [U], though RR6 labels it °F (the °F reading puts a pole at 42.6 °F). "Polymerization optional, outside 7" is rejected for the lead's ruling (8 families, `Poly` in `UnitKind`) | 03 §13.1, §13.4, §13.14, §14.10; 04 §16.2.8, §17.11; 06 §24.0, §24.3, §24.6 |
| R1-agy_1-32 | low | applied | 04 and 06 portions; App. F.8/G.2 are follow-ups. `SimDurationNs` is the §25.1 type. OPEN-TIE-02 is updated because fsci-sparse replaces the 128/64-capped numerics | 04 §16.2.2, notes; 06 §27.11 |

## 2. Domain checks performed

| # | Claim | Check | Result |
|---|---|---|---|
| D1 | RFS categories nest; a four-term Σσ_k·P_k double-counts | 40 CFR 80.1427(a)(2) as quoted in (30.5); laminar-LP argument; recomputed | **True.** TOY set: nested 42 × 0.22155 = $9.31/bbl vs additive $16.51 (1.77×). Plan's 2026 data: nested $13.4 vs additive $18.8 (Gemini's $20.9 wrong). The greedy fill is optimal for E(cell), E(BBD) ⊂ E(adv) ⊂ E(tot) without D7. Gemini's P_D4* wrong (D3 ∉ E(BBD)). Source of the slip: RR6 §9.5 "RIN cost ≈ Σ_d std_d·P_RIN,d" |
| D2 | Jet fuel is not obligated | RR6 §9.5 (obligation on gasoline + diesel); plan §30.4 already says so | **True** for jet. Heating oil, bunker and other products marked [U] per product |
| D3 | Arthur's 2512·e^{−6240/T} is intrinsic, not flue gas | RR6 §4.1 ("intrinsic CO/CO₂ ratio … CO afterburning"); recomputed | **True.** 2.91 / 4.12 / 5.00 at 650 / 700 / 730 °C; carbon heat 13.8 vs 32.8 MJ/kg C (2.4×). Full- and partial-burn flue bands kept [U] |
| D4 | Riser steam and catalyst-cooler terms missing | RR6 §4.1 balance; plan §19.3 credits cooler steam | **True** (structural); magnitudes [U] |
| D5 | SO₂ absent from defined species | §13.3 closure table, §17.3 ports, §18.7, §19.6 | **True.** Width recomputed: (180 × 18 + 27 × 2) × 8 = 26,352 B |
| D6 | Trace-scale hydrolysis cannot close against µmol H₂O | ADR-026 grains (µmol bulk, nmol traces) | **True.** Worked example: 300 nmol MgCl₂ → 600 HCl + 300 Mg(OH)₂ − 600 H₂O; H 1,200 = 600 + 600; O 600 = 600 |
| D7 | Schwartz–Smith forwards break the carry bound | F/S = exp((e^{−κτ} − 1)χ + A(τ)) | **True** (negative χ coefficient; Gaussian χ) |
| D8 | Coordinate dual repair fails with mixed signs; repair-free bound is sound | Derivation; Farkas re-derived; toy | **True.** Bound U = bᵀy + hᵀz + Σ(u·r⁺ + l·r⁻) is sound; perturbed dual (2, 0.9) gives 35.0 ≥ 34. The proposal's Farkas expression is algebraically equal to the re-derived one |
| D9 | `blame_gap` five-way split lives in the wrong layer | §60.3 rows (forl-recon K deps stream/balance/claim; forl-arena V; forl-truth reverse deps) | **True**; forl-arena is V, not E |
| D10 | E10 raises RVP ~1 psi; the index predicts a drop | Recomputed index; standard blending knowledge | Sign **true**; index 7.49 psi (not 7.35); boost size [U] |
| D11 | TAN worked example 1,000× unit slip; carboxylic floor too strict | Recomputed; D664 scope (titratable acidity) | Unit slip **true** (number right, divisor unit wrong); 6.42 kg O, 0.114 wt% confirmed; non-carboxylic acidity share [U] |
| D12 | Claus quadratic leaves stoichiometric range | Reaction 2H₂S + SO₂ → 3S; recomputed | **True**; ceiling 0.136 at r = 0.1, 0.5 at r = 5, 0.273 at r = 10 |
| D13 | SO₂/S ratio drift | §14.5 pins only W_S and W_H (OPEN-SP-11) | **True**; 64.058/32.06 = 1.998; all worked values (0.40, 12.0, 151 kg, 0.50 t) unchanged |
| D14 | INV-PS-05 contradicts reformer coke and HEFA CO₂ | §13.3, §17.8 (3–7 wt% coke at CCR), §18.2, `ReformerRegen` | **True** |
| D15 | I_N must not be volume-averaged | RR6 §1.6 (Wiehe & Kennedy 2000; criterion vs max I_N) | **True** |
| D16 | Tank example omits its heel | Recomputed | **True**: 59.9 vs 60.9; heel 6.38% of 470 kbbl |
| D17 | Pour index °R, flash index K | RR6 §1.5 (pour °R per Hu & Burns; flash "°F"); unit conversion | Pour: **true**, and scale-invariant for any absolute unit. Flash: K is the consistent reading (°F pole at 42.6 °F; K form ≡ 4345.2/(T_°F + 383)). RR6's "°F" label is suspect; kept [U] with a fail-closed card load |
| D18 | Fork arithmetic behind G-SP-03b | Recomputed | 64 × 720 / 40 core-s × 3,600/8,760 = 473.4 refinery-years per core-hour; 7.9 s at 300, 23.7 s at 100 |
| D19 | Calvano Δ normalization | Calvano et al. normalize by Bertrand–Nash and monopoly profits | Gemini's price-taking benchmark would change the normalization; rejected (see -21) |

## 3. Cross-part follow-ups

Anchors are quoted from the files as they stood on 2026-11-28; if another integrator has already applied an item,
skip it. "Gemini diff" means the `+` lines of that block in `planning/reviews/R1_agy_1.md`, which I checked against
the plan's logic but not against the current text of the target file.

1. **`13_partX.md` §64.5, §66.4, §66.5 (R1-agy_1-05).** Apply the Gemini diff (R1_agy_1.md L188–207). Anchors:
   the `| G-VV-RGX-01 |`, `| G-GYM-02 |` and `| G-WAR-04 |` rows.
2. **`10_partVII_appI.md` §49.8 (R1-agy_1-06), §49.3 and App. I (R1-agy_1-10), §52.2 (R1-agy_1-22 part 2).**
   Gemini diffs at R1_agy_1.md L226–249, L442–473 and L922–939.
3. **`13_partX.md` (R1-agy_1-18).**
   - Anchor `| KILL-M3-SOLVER | M3 | G-M3-SIMPLEX fails | Clarabel permanent | — |`. Replacement:
     `| KILL-M3-SOLVER | M3 | G-M3-SIMPLEX fails | keep the admitted cold backend permanently (fsci-opt, or Clarabel only if OPEN-OWN-17 admits it; FE-17) | — |`.
   - Anchor `≥ 5× warm-start speedup over cold Clarabel` (G-M3-SIMPLEX row). Replacement:
     `≥ 5× warm-start speedup over the admitted cold backend (cold Clarabel only if OPEN-OWN-17 admits it)`, matching
     06 §26.5.
   - The G-VV-RG2-02 row: Gemini diff at L794–795.
4. **`15_appendices.md` App. L.3 (R1-agy_1-18).** Gemini diff at L816–817.
5. **`13_partX.md` (R1-agy_1-19).** Gemini diff at L835–839. Anchor `| G-WAR-07 | §41 (M5 row) | M5 | — | **cited only**; …`.
   Part VI §47.6 (L1298) does define the gate, so the row is wrong.
6. **`15_appendices.md` App. A.2 (R1-agy_1-20).** Gemini diff at L860–866.
7. **`13_partX.md` G-M4-CALIB (R1-agy_1-22 part 1).** Superseded by ADR-028 (scoped calibration exit). Reconcile the
   row with ADR-028; do not apply Gemini's pooled-instances wording without the lead.
8. **`12_partIX.md` §60.9 (R1-agy_1-17).**
   - Add after the `| 821, 822, 831, 832, 841, 851 | …` row:
     `| **852** | **pre_closing_control** (an acquirer-side effect directing target operations before closing; INV-CAP-02) | Commercial | **7** | forl-capital | §32.6; C105/C106 |`.
     Part IV §32.6 has used the code since D7, and it is missing from the registry.
   - The 201/205 collision with Part II §11.2 is the registry owner's to settle. G1 handles the 02 side; do not mint
     212/213 here without that ruling.
9. **`12_partIX.md` §62.6 (R1-agy_1-28).** Anchor
   `pub enum SlotPhase { Prepared, Imported, Reviewed, Planned, Committed, Refused, Indeterminate, Drift }  // B3 §6`.
   Replacement:
   `pub enum SlotPhase { Planned, Prepared, Imported, Reviewed, PlannedAtFa, Committed, Refused, Replan, Indeterminate, Drift }  // B3 §6; FA exit 7 → Replan (§31.10)`.
10. **`12_partIX.md` §61.4 (R1-agy_1-08, consistency).** After the sentence that begins
    `**Algorithm (DESIGN).** The problem is `max cᵀx` subject to `Ax ≤ b`, `0 ≤ x ≤ u`.`, add:
    "§26.6 states the same bound in general form (Ax = b with free y, Gx ≤ h with z ≥ 0, l ≤ x ≤ u):
    U = bᵀy + hᵀz + Σⱼ[uⱼ·max(0, rⱼ) + lⱼ·min(0, rⱼ)]; the two coincide for l = 0 with equalities split."
11. **`12_partIX.md` §60.3 (R1-agy_1-31; lead ruling on D4).** Anchor
    ``| forl-unitops | K | Pipestill | `UnitKernel`; 22 `UnitKind`s by rung; `ConstraintPassport` |``. Replacement text:
    ``25 `UnitKind`s by rung (R1's 22 plus `Desalter`, `GasPlant`, `Poly`, DESIGN, lead ruling)``.
12. **`09_partVI.md` §42.4 (R1-agy_1-26, -32).** Anchor
    `    pub staleness_budget_ns: i64,        // per origin; reading past it wakes the owner`. Replacement:
    `    pub staleness_budget_ns: SimDurationNs, // per origin (§25.1 type); reading past it wakes the owner`.
13. **`09_partVI.md` §42.6 (R1-agy_1-09).** After the bullet list under ``### 42.6 `blame_gap <kpi> <period>`: the five-way split``,
    add: "The replays run in `forl-arena` (V) after the season closes and are `EvaluationOnly`; forl-recon (K) only
    combines branch KPIs (§27.7). A five-way request from a seat whose season is live is refused with 314
    `sealed_truth_access`. Live seats and real sites get the passport audit and the three-way `PlanCertificate`
    split."
14. **`09_partVI.md` (R1-agy_1-29, -30).** Gemini diffs at L1272–1273 (§41.10 cost line → G-SP-03b) and
    L1290–1293 (§46.2: Ops seasons at M2).
15. **`11_partVIII.md` §53.5, §54, §54.7 (R1-agy_1-27).** Gemini diff at L1150–1175 (`forl-blend` → `forl-stream`,
    `pseudo-packs` → `assay`, the `fs-math`/`fs-ivl` direct-dependency sentence). Verify the feature name against
    §60.4 first.
16. **`02_partII.md`, `08_partV.md`, `10_partVII_appI.md`, `09_partVI.md`, `11_partVIII.md`, `12_partIX.md`
    (R1-agy_1-25, -26, -32).** `RightsLabel`, `ForecastSlot` and `ForecastRegistration` dedup, and `SimDuration` →
    `SimDurationNs` (02 L601/683/870; 08 `horizon: SimTimeNs`): Gemini diffs at L1016–1061, L1083–1130 and L1367.
    G1 has done the 02/08 parts; check before applying.
17. **`15_appendices.md` App. F.8, G.2 (R1-agy_1-32).** Gemini diff at L1344–1350 (`7ccdef62` → `a99a6eccb5`).
18. **`15_appendices.md` App. C (source errata found in this pass; append to §C.4's residual-doubts paragraph or
    an errata list):**
    - "RR6 §9.5 writes RIN cost per gallon ≈ Σ_d std_d·P_RIN,d; with nested standards that double-counts (Part IV
      (30.7), R1-agy_1-01)."
    - "RR6 §1.5 labels the flash-index form −6.1188 + 2414/(T − 42.6) as °F; the constants fit kelvin (°F pole at
      42.6 °F; K form ≡ 4345.2/(T_°F + 383)). [U] until an ORC fixture pins it (§14.10)."

## 4. Questions for the lead (none contradicts the spine)

- **Class-9 priority (R1-agy_1-24, also Part V).** "First valid claim commits in `(Role, SeatId)` order" is
  deterministic, but it gives earlier roles priority on a contested tank or budget. The alternative is to refuse
  every contested claim at that tick. 06 keeps Part V's rule and adds a seat-permutation sensitivity report to
  G-CLK-ORDER (OPEN-CLK-01). Please confirm.
- **Flash-index unit (R1-agy_1-31).** The plan now says K [U] against RR6's °F. An ORC row (owner: the ORC registry)
  is needed before the card can load.

## 5. Agreement summary

**Wholeheartedly agree:** -02 (FCC CO/CO₂), -03 (SO₂ and trace coupling), -04 (carry cap), -08 (dual bound), -09
(blame_gap layering), -13 (Claus clamp), -14 (INV-PS-05), -15 (StreamState drift), -16 (Gazette, with one restored
straggler), -17 (Slate codes), -18 (FE-17), -23 (heel), -29 (G-SP-03b), -32 (duration type, OPEN-TIE-02), and the
other-part items -05, -19, -20.

**Somewhat agree:** -01 (right diagnosis; the proposal's P_D4* and its $20.9 are wrong, and π_jet should stay
fitted), -07 (right merge; Part V already carries it), -11 (right sign; its 7.35 psi is 7.49), -12 (the divisor is a
unit slip, not a wrong number), -21 (keep the Nash benchmark), -24 (wording aligned with Part V; priority question
above), -25/-26/-27 (dedup right; crate homes follow lead rulings and G1), -28 (key yes; enum home inverted), -31
(pour units yes; flash in K only [U]), -06/-10 (plausible; not verified here), -30 (applied to a 05 instance it
missed).

**Disagree:** -31's "Polymerization optional M2+, outside the 7" (the lead ruled 8 families and `Poly` in
`UnitKind`); -21's price-taking π_competitive; -22 part 1 as written (ADR-028 already scopes G-M4-CALIB); -01's
"π_jet = 0" by fiat.
