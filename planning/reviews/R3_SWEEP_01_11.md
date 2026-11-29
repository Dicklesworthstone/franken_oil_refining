# Round 3 mini-sweep: parts 01–11

Date: 2026-11-28. Scope: `planning/plan_parts/01_part0_partI.md` through `11_partVIII.md`, following
`SWEEP_BRIEF_R3.md` and lead rulings 1–19 (`INTEGRATOR_BRIEF_R3.md`). Before the sweep, all eleven files matched
`.bak_pre_dref/*.pre_R3sweep` byte for byte. Nothing was deleted. I edited no file outside 01–11 except this one.
Every edit was an exact, count-checked replacement.

Verdict key:
- **A**: applied; the change was absent and I made it.
- **C**: completed; the substance was already present and I added the residual, usually a gate id or a subcase.
- **D**: already done; verified on disk with no edit.
- **K**: kept the round-3 text against the follow-up. No item needed K. Three items were adapted instead (see §2).

DRAFTER NOTES blocks are historical (assemble.py moves them out), so they were scanned but not edited.

## 1. Worklist and verdicts

### 1.1 R3_III_IV_DISPOSITION → 08–10 (2)

| # | Item | Verdict | Where |
|---|---|---|---|
| FU-18 | Qualifying design (R3-cod_1-11) | A | 08 §35.6: gap-learning claims count only after the agent completes one qualifying design; every listed purchase is delivered, executed and released; the completed design's `TestRun` VOI column measures the lever (`G-SR-IDENT-TEST`). |
| FU-19 | IMP-1 restatement (R3-cod_1-17) | A | 08 §39.3 IMP-1 bullet: §28.7's single predicate. That is the signed per-season slack lower-tail bound to the edge of the flat regime, less the worst feasible action toward it, which must exceed the margin. A validated bounded-impact model is the alternate case. The old `s·range_frac < g − margin` witness is gone from 08 and stays in 07 only as the history in §28.7. |

### 1.2 R3_G_C → 03–10 (26)

| Target | Item | Verdict | Note |
|---|---|---|---|
| 03 | cc_A-01: Y valued at (29.1) netback; forward-curve wording; spot audit sub-line; P\* 82.50/86.10 kept | D | §15.8 card at lines 1169–1190 |
| 03 | cc_A-10: `claim: ClaimRef` | D | |
| 03 | cc_A-13: 212 `assay_missing` row | D | |
| 03 | agy_1-10: median gap < 0.5 wt% or > 5 wt% falsifier | D | |
| 05 | cc_A-03: typed `InternalMovementEvent` | D | §20.5 |
| 05 | cc_A-04: CoA state machine and `OffSpecCase`, cite the CoA gate | C | Gate id **G-TANK-05** added in the §20.9 M1 row and the §20.10 row |
| 05 | cc_A-06: first-powered-lever sentence, cite the gate id | C | **G-GYM-12** (§66.9; BD-340) in §20.6 and §20.9 |
| 05 | cc_B-04: studio gates in §21.10 and §21.12 | C | **G-TA-01/02** (§66.6; BD-347) in §21.10, the §21.12 M4 row and the §21.13 rows |
| 05 | agy_1-26: IW-02 → IW-01 | D | |
| 05 | agy_1-28: stale `proposed` labels in §20.3, §20.5, §21.11, §21.12, §23.4, §23.10 | D | |
| 06 | cc_A-01: sale columns at N_{k,h,d}, spot as sensitivity | D | §26.2 |
| 06 | cc_A-09: five-way `blame_gap` is post-season and `EvaluationOnly` | D | |
| 06 | agy_1-15: `pdlp` fallback; pin `fmine-recon@a99a6eccb5` | D | |
| 07 | cc_C-03: FOIL-7 `≤ 0` wording replaced; (37.4) cited | D | |
| 07 | cc_C-04: `PositionMandate` | D | |
| 07 | ruling 3: internal movement is the second join; title-drift check counts both arms | D | §31.2, §31.11 |
| 07 | cc_B-06: lipid-feedstock and RD rows | D | §28.4 |
| 07 | cc_B-09: one `TurnaroundPlan` | D | §32.2, §32.5 |
| 07 | agy_1-15: 811 is an alias of 510 | D | §30.1, §30.2, §30.8 |
| 07 | agy_1-28: drop `proposed` for DC-CAT-TA-TIME in §32.5 | D | |
| 08 | agy_1-26: §37.10 → §37.9 | D | Anchor absent |
| 08 | cc_B-01: no change; keep the capital numbers in step | D | δ, σ and MC SE in 01 §2.6 match §38.5 |
| 08 | cc_C-07: narrowed BET-20 claim as a mixed cast | **A** | Appended to §39.5 with ruling 15 and G-M5-W2 |
| 09 | cc_A-06: b̂_k in `recon_run` | D | |
| 09 | cc_B-03: the classifier assigns the class | D | §44.3 (302 subcase added under G-D, below) |
| 10 | cc_C-15 | D | |

### 1.3 R3_G_B → 01, 02, 11 (21)

| G-B line | Item / target | Verdict | Note |
|---|---|---|---|
| L406 | agy_1-07, 02 §11.7 VOI gate | C | id **G-GYM-11** (§66.9, BD-330); see CF-2 |
| L543 | agy_1-10, 01 §3 bets | D | |
| L698 | agy_1-14, 02 §12.6 | D | |
| L717 | agy_1-14, 01 §1.8 | D | |
| L797 | agy_1-15, 01 §1.8 | D | Already present in adapted form |
| L904 | agy_1-17, 02 §11.7 | D | |
| L1361 | agy_1-26, 01 §0.3 | D | |
| L1472 | agy_1-28, 02 §8.5 | D | |
| L1574 | agy_1-28, 11 §56 oracle-only slice | D | |
| L1589 | agy_1-29, 01 §1.7 | D | |
| L1794 | cc_A-04/-06, 01 NS-03 | C | **G-GYM-12** and **G-TANK-05** (§66.9; BD-340/341); see CF-1 |
| L1964 | cc_A-09, 01 §6.1 | D | |
| L2164 | cc_B-01, 01 §2.3 | D | |
| L2392 | cc_B-07, 01 NS-07 | C | **G-TA-01/02** (§66.6; BD-347) |
| L2662 | cc_C-03, 01 §2.5 | D | |
| L2768 | cc_C-05, 01 §6.2 step 2 | C | Residual: a shared product desk (ProductMarketer at `SeatScope::Company`, §33.3), also in §1.8 domain 15 |
| L2790 | cc_C-06, 01 §6.2 step 3 | D | |
| L2808 | cc_C-07, 01 §3 bets | D | |
| L2949 | cc_C-11, 01 §6.2 step 5 | D | |
| L2980 | cc_C-14, 01 NS-04 | C | **G-SG-10** (entrant surface) added |
| L2995 | cc_C-15, 01 NS-08 | D | |

### 1.4 R3_G_B → 03–07, which G-A2 was to apply

I checked 43 of 43 blocks for n-gram coverage (`scratchpad/gb_check.py`). All 43 are present, so G-A2 missed none.

### 1.5 R3_G_A2 → 01, 02, 08–11

G-A2 left no open items for these files. I re-verified its §8.6/§15.8 confirmation in §3.

### 1.6 R3_G_D "Not mine: 01–11" (first table, 20 rows)

| # | Anchor | Verdict | Applied text / note |
|---|---|---|---|
| 1 | 01 NS-01 P\* correctness gate | A | "G-CVC-02 (P\* correctness; §66.9; BD-191)" |
| 2 | 01 NS-03 lever and CoA gates | A | = G-B L1794 |
| 3 | 01 NS-09 RFS hard-limit gate | A | "G-REG-05 (RFS hard limits; §66.9; BD-139)" |
| 4 | 01 NS-07 studio gates | A | = G-B L2392 |
| 5 | 01 NS-10 "M3 · GATE-M3-FA; G-ACC-01" | A | "M1 · G-TANK-06 (movement journal); M3 · GATE-M3-FA; G-ACC-01/02" |
| 6 | 01 §2.6 σ_b | A | Capital row and σ_b bullet: the BD-346 Capital pilot measures between-seed σ_b separately from the nested MC error; M5 scores once the evidence qualifies (FE-26) |
| 7 | 02 §8.6 reconcile with §15.8 | C | Numbers already agreed. Added the netback leg and the unrounded values; see §3 and CF-5 |
| 8 | 02 §11.7 / 08 §35.6, §35.12 | A | G-GYM-11 (§66.9; BD-330); FD-17 stays dev-only |
| 9 | 03 §15.8 flag | A | "the flag never enters reward. Its range coverage is G-CVC-02's release predicate (§15.10, §66.9; BD-191; …)" |
| 10 | 05 §20.6 first-powered-lever gate | A | G-GYM-12 (§66.9; BD-340; distinct from G-GYM-11) |
| 11 | 05 §20.9–10 CoA gate and seam | A | G-TANK-05 and G-TANK-06 in the M1 row, the G-TANK-05 row, and a new G-TANK-06 row in §20.10 |
| 12 | 05 §21.12 IW-23 | A | Dropped from the M2/M2′ row (the specialty lane stays); "IW-23 internal priors (BD-314, ahead of G-INTEG-06)" in the M4 row; §21 IW-23 DESIGN bullet aligned |
| 13 | 05 §21.11 studio sentence | A (adapted) | See CF-4 |
| 14 | "05 §19.10" G-EMS-03 | A | The anchor is in 04 §19.10 (CF-3): "G-EMS-03 (M2-PUBLIC; BD-332, observed at the shared M2 exit, never blocking)" |
| 15 | 07 §30.6/§30.7 | A | (30.6) header: G-REG-05 case. INV-REG-04: G-REG-06 (BD-139), with 510 for an edition unavailable at decision time |
| 16 | 08 §35.6 FU-18 | A | Same edit as FU-18 |
| 17 | 08 §39.3 FU-19 | A | Same edit as FU-19 |
| 18 | 09 §44.3 302 | A | "(302, subcase `class_misdeclared`, §60.9; exit 7)" |
| 19 | 09 §41.5 ModelUpdate | A | "refuses 702 `model_update_receipt_missing` (exit 2) with the `recon_run` fix (G-SG-09, §66.9; BD-339)" |
| 20 | 10 §52.6 packet owner | A | "BD-342 owns the WK0 OPEN-DATA-02 packet …"; dates, digests and notices kept |

### 1.7 R3_G_D "Not mine: 01–11" (second table, 10 rows)

| # | Anchor | Verdict | Note |
|---|---|---|---|
| 1 | 02 §11.7 gate header | A | Same edit as table 1 #8 |
| 2 | 03 §15.10 | A | "**G-CVC-02, P\* correctness (§66.9; BD-191; …):**" |
| 3 | 05 §20.6 | A | Same edit as table 1 #10 |
| 4 | 05 §20.9/§20.10 | A | Same edit as table 1 #11 |
| 5 | 05 §21.11–12 | A | §21.12 M4 row plus the §21.13 rows renamed G-TA-01 and G-TA-02 (§66.6; BD-347) |
| 6 | 07 §30.8 | A | M1 row: "G-REG-05 (RFS hard limits; §66.9; BD-139; R3-cc_B-13)" and "G-REG-06, BD-139" |
| 7 | 07 §31.10 | A | §31.3 heading paragraph and §31.10 row: G-ACC-02 (§66.6; BD-246). §31.11 M3 row too |
| 8 | 08 §35.12 | A | M2 row G-GYM-11; M3 row G-ACC-02; M1 row G-SG-09; M5 row "BET-20 (G-M5-W2)" |
| 9 | 08 §38.5 | A | "G-GYM-12 (§66.9; BD-340) measures σ_diff" |
| 10 | 10 §52.2 | A | "G-CVC-02 (§66.9; BD-191) qualifies the engine's P\* accuracy" |

### 1.8 Counts

| Verdict | Rows |
|---|---|
| A | 32 (27 unique; 5 rows repeat another row's edit) |
| C | 9 |
| D | 38, plus 43/43 G-B → 03–07 blocks verified |
| K | 0 |

Total: 79 rows.

**Back-filled gate ids:** 52 occurrences covering all 13 ids. By file: 01 +11, 02 +1, 03 +2, 05 +15, 07 +9,
08 +10, 09 +3, 10 +1. By id:

| Id | Added |
|---|---|
| G-GYM-11 | 4 |
| G-GYM-12 | 4 |
| G-CVC-02 | 4 |
| G-TANK-05 | 3 |
| G-TANK-06 | 5 |
| G-SG-09 | 4 |
| G-SG-10 | 2 |
| G-REG-05 | 3 |
| G-REG-06 | 2 |
| G-ACC-02 | 4 |
| G-TA-01 | 5 |
| G-TA-02 | 5 |
| G-M5-W2 | 7 |

**Subcase names:** 11 occurrences added. I minted no new refusal numbers.

| Code | Subcase | Where |
|---|---|---|
| 201 | `zero_testable_redundancy` | 06 §27.4 and the failure table |
| 211 | `canonical_feasible_witness_missing` | 06 §26.6 and the §26 refusal table |
| 302 | `class_misdeclared`, exit 7 | 05, 09 |
| 403 | `stale_quality_generation` / `coverage_exhausted` | 05 §20.6 and the §20.10 row |
| 702 | `model_update_receipt_missing`, exit 2 | 08 refusal list, 08 §34 table, `ModelUpdate` comment; 09 §41.5 |
| 212 | `assay_missing` | 03 (already present) |

The 201 and 211 edits replaced the old "a §60.9 follow-up, not minted here" text.

## 2. Conflicts and resolutions

- **CF-1.** G-B L1794 (NS-03) put the M2 VOI id on the giveaway lever. The §66.9 register settles it:
  - G-GYM-12 is the M1 first-powered-lever gate (BD-340);
  - G-GYM-11 is the M2 VOI baseline gate (BD-330).
  - I used G-GYM-12. G-GYM-11 now appears only for VOI (02 §11.7; 08 §35.6, §35.12; 05 §20.6, where it is named as distinct from the lever gate).
- **CF-2.** G-B's provisional "G-GYM-VOI" became G-D's final G-GYM-11.
- **CF-3.** G-D's "05 §19.10 G-EMS-03" anchor is in 04_partIII_b.md, which holds §19. I matched it by meaning and applied it there.
- **CF-4.** G-D asked for a new studio sentence after "The schedule solver is a bounded MILP". That paragraph is §21.10's IW-08 text, and it already said "Until the turnaround known-answer gate passes … inactive". Inserting the new sentence would have stated the rule twice. Instead I named the gates in place and used §66.6's own failure consequences:
  - until G-TA-01 passes, the studio is `ModelledUncalibrated` and DC-CAT-TA-TIME is inactive;
  - until G-TA-02 passes, DC-CAT-TA-TIME results stay `ModelConditional`.
- **CF-5.** G-D's first table says §8.6 is to reconcile; its second table says the item is closed by verification. The live numbers did agree. I kept G-A2's FOB basis and the spot sensitivity, and made §8.6 state what §15.8's table states:
  - netback P\* $82.50 and $86.10; headrooms $0.60 and $0.40; heavy sour leads by $0.20, inside δ, so the card reads `Unresolved`;
  - spot-priced P\* $89.02 and $94.01 (unrounded 89.0170 and 94.0135); light sweet leads by $1.1965 (≈ $1.20) = 4.79 δ, so the card would read `Resolved` for the wrong crude.
  - §15.8 itself says "4.79 δ ≈ 4.8 δ", so the two sections now match exactly.
- **CF-6.** 01's round-3 BET-20 text said the claim was "sized from the M4 W1 Company pilot's σ". 08 §39.5 (R3-cc_C-13) and §66.6 G-M5-W2 instead measure σ_paired in a disjoint W2 dev pilot and use W1 only as the budgeting prior. I restated 01 in three places (BET-20 row, §6.2 step 7, NS-12) to match the canonical home. This is not a reversal: the W1 pilot is kept as the prior.
- **CF-7.** G-C (08 #2) asked for no change to §37.8's Regime row. Rulings 4 and 14 score the regime-stratified capital decision. I kept the Regime row. Three generic statements still said "regime pools excluded" without qualification, which read as contradicting the regime-stratified row:
  - 07 intro;
  - 08 intro item 5;
  - 08 pool-typing row.
  - I qualified each to "realized regime pools", while a capital decision averaged over sealed regime draws is skill (§37.8).
- **CF-8.** FU-18 and G-D's first-table #16 word the same edit differently. I applied the owning disposition's (III_IV) wording; it contains G-D's meaning.
- **CF-9.** For G-D's first-table #12 I kept the specialty lane at M2/M2′. §22.8's separate M2/M2′ mention of "IW-23 ST-25 priors" is outside the anchor, so I left it (LQ-1).

## 3. §8.6 recomputation (python3; `scratchpad/r3sweep_86.py`, Decimal)

Inputs, the same in 02 §8.6 and 03 §15.8:
- FOB $81.90 (heavy sour) and $85.70 (light sweet);
- netback P\* $82.50 and $86.10;
- obligated domestic yields 0.70 and 0.85 bbl/bbl [U];
- displayed nested RVOcost $9.31, exact $9.30510 = 42 × (0.006·3.00 + 0.045·2.00 + 0.009·1.95 + 0.08·1.20);
- δ = $0.25.

| Quantity | Heavy sour | Light sweet | Result |
|---|---|---|---|
| RVO deduction (× $9.31) | 6.5170 | 7.9135 | |
| Netback headroom | 0.60 | 0.40 | Heavy sour leads by **$0.20 = 0.8 δ**, so `Unresolved` |
| Spot-priced P\* | **89.0170** | **94.0135** | |
| Spot headroom | 7.1170 | 8.3135 | Light sweet leads by **$1.1965 = 4.786 δ (4.79 δ)**, falsely `Resolved` |
| Flip (swing from netback to spot ranking) | | | $0.20 + $1.1965 = **$1.3965 = 5.586 δ** |
| Spot value overstatement for heavy sour | | | 95.4170 vs 88.90 = $6.5170 = **26.07 δ** |

Sensitivity check at the exact RVOcost of $9.30510:
- spot P\* 89.0136 and 94.0093;
- light sweet lead $1.1958 = 4.78 δ.
- The conclusion is unchanged.

G-A2's figures (82.50/86.10 netback, 89.02/94.01 spot, $1.1965 = 4.79 δ) are confirmed against the live 02 and 03.

## 4. Consistency-pass fixes (beyond the worklist)

1. **Entrant verb group (ruling 7).** 01 NS-04 listed only 5 of §41.5's 7 `arena` verbs. It now lists all seven: `battery_list`, `entrant_register`, `study_declare`, `season_run`, `confirm_commit`, `score_show`, `board_show`.
2. **BET-20 sizing.** The three places in CF-6 now match §39.5 and G-M5-W2.
3. **Regime-stratified decision row (rulings 4, 14).** The three qualifications in CF-7.
4. **Stale `proposed` labels.** 09 §44.6 rows for DC-ROSTER and DC-CAT-TA-TIME now read "ratified, R3-agy_1-28", per G-A2's stripped list. 01 §1.8 domain 11 now reads "Planner holds staffing (§23; OPEN-WF-04)" and "DC-ROSTER (§23, §44.6)". DC-PRA stays proposed, since it is not ratified.
5. **Stale pointers.** Three "(§39.6)" pointers in 08 now point to §39.5, the home of the approval-channel information boundary, the never-delegable acts and the Company-season token estimate. §39.6 is "Kills, bets and failure modes".
6. **Spot-priced P\* presented as the default (ruling 1).** These now read "(29.1) netbacks (§29.3)", with spot only as a sensitivity:
   - 08 BL-LP row;
   - 09 §41.5;
   - 10 §52.2.
7. **Refusal subcases versus §60.9.** The 702, 201, 211, 403 and 302 back-fills in §1.8. 702 `same_tick_conflict` reads exit 6 and `move_batch_over_cap` reads exit 2 everywhere.
8. **Approver information boundary (ruling 5).** 09 §43.7: the approver sees "the agent's evidence pack and the public lane, never `SealedTruth` or the seat's own forecast".
9. **Gate-table completeness.** 05 §20.10 gained a G-TANK-06 row. The gate was cited in §20.9 but missing from the gate table, and the row's text follows §66.9.
10. **Line wrapping.** Edited lines were rewrapped with no change to their content.

Verified clean, with no fix needed:
- **`exposure_pnl` (37.4)/(37.5):** 01 lines 271, 491, 495, 713, 770; 07 lines 648, 1087; 08 §37.
- **Internal-movement event:** `LedgerMovementEvent` = `Custody(CustodyMovementEvent)` | `Internal(InternalMovementEvent)` in 05 §20.5, 07 §31.2 and §31.11. 01 NS-10 uses the prose "internal-movement events".
- **Company crude desk and `plan_solve --scope company`:** consistent across 01 §6.2, 07 §33, 08 §39.5 and 09 §41.5/§42.8, with the product desk now included.
- **08 §37.8 regime-stratified decision row:** agrees with 01 §2.3/§2.6 and 07 §32.8.
- **Decision class declared by the agent:** none found.
- **Approver that sees sealed truth:** none found.
- **Old items:**
  - Docket appears only in DOCKET_KEEP lines (assemble: 0 renames, 10 kept);
  - RightsSet 0;
  - bare G-SP-03 0;
  - G-M4-CALIB only as `-MECH`/`-CLAIM`;
  - Clarabel appears only as "QDLDL as Clarabel's default is [U]", never as a production default;
  - FE-25 1.33–3.22 0;
  - no 702 `same_tick_conflict` with exit 2.
- **Gate scan (`scratchpad/scan_gates.py`):** every id in 01–11 is in §66 or is an alias. The only unmatched tokens are family references (G-HELM-n, G-MUST-n, G-SP-0n, GATE-SP and similar).
- **Snapshot diff:** headings are unchanged in all 11 files. No label count (FACT, DESIGN, HYPOTHESIS, TARGET, OPEN, TOY, [U]) decreased. Code-fence counts are unchanged.

## 5. Not mine: 12–15 (2)

| # | File and exact anchor | Replacement | Why |
|---|---|---|---|
| NM-1 | `13_partX.md` §66.9: «\| G-TANK-06 \| §20.8, §31 \| M1 \| K \|» | «\| G-TANK-06 \| §20.5, §20.10, §31.2 \| M1 \| K \|» | §20.8 is decision classes and seats. The internal-movement event is homed in §20.5, its gate row is now in §20.10, and §31.2 holds the second ledger join. |
| NM-2 (optional, clarity) | `12_partIX.md` §60.9 phases: «851 (`blame_gap` residual, §27.7)» | «851 (`decomposition_residual`, raised for a `blame_gap` residual, §27.7)» | §60.9's name for 851 is `decomposition_residual` (06 §27.7 and 07 INV-CAP-01 use that name). The meaning already matches. |

I also checked these, and none needs a 12–15 edit:
- BD-314's title (`gen_partXI/beads_c.txt` L298; its acceptance already says Tier C internal, phase M4);
- G-SG-10's home "§41, §40";
- Appendix J.3's pool wording.

## 6. Lead questions

- **LQ-1.** 05 §22.8's M2/M2′ row still lists "IW-23 ST-25 priors", but BD-314 now ingests IW-23 at M4, ahead of G-INTEG-06 (R3-agy_1-06). Should the row move to M4 as §21.12 did? Or is an earlier HSE-only ST-25 reading intended, which would need a bead before M4? I left it to avoid dropping a feature.
- **LQ-2.** Ruling 1 says "§29.1 netback". The plan uses equation (29.1), homed in §29.3; §29.1 is the verdict table. I wrote "(29.1) netback (§29.3)" throughout. Please confirm that reading.

## 7. Check outputs (planning/plan_parts)

```text
$ python3 assemble.py --check-only        # exit 0
renames: Docket→Gazette on 0 lines (10 lines kept for review); RightsSet→RightsLabel ×0
sections found 72; missing []; duplicates []; out-of-order []
appendices ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L']; missing []
parts ['# PART 0', '# PART I', '# PART II', '# PART III', '# PART IV', '# PART V', '# PART VI', '# PART VII', '# PART VIII', '# PART IX', '# PART X', '# PART XI']

$ python3 check_beads.py                   # exit 0
beads 347 edges 1024 by_phase {'WK0': 41, 'M0': 80, 'M1': 139, 'M2': 22, 'M2-PILOT': 9, 'M2-PUBLIC': 7, 'M3': 18, 'M4': 16, 'M5': 8, 'M6': 7}
dups [] unknown_deps [] cycles 0 weak_acceptance []
deps_on_later_phase 0 []

$ python3 check_gates.py                   # exit 0
register gates 228 {'WK0': 2, 'M0': 48, 'M1': 113, 'M2': 11, 'M2-PILOT': 10, 'M2-PUBLIC': 8, 'M3': 9, 'M4': 16, 'M5': 7, 'M6': 4}; aliases 30; index ids 224; beads 347; gate= keys 284
missing_producer 0 []
late_or_absent_producer 0 []
alias_and_canonical 0 []
ghost_index_ids 0 []
gate_key_not_in_index 0 []
warning_unphased_rows 0 []
```

Scratchpad tools (kept), in
`<session-scratchpad>/`:
- `r3sweep_86.py`
- `dump_reg.py` and `gate_reg.json`
- `scan_gates.py`
- `gb_check.py`
- `refusal_pairs.txt`
