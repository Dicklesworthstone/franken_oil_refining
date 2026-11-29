# R2 cross-part sweep: part files 01–11

Sweeper for parts 01–11, 2026-11-28, under `planning/reviews/SWEEP_BRIEF_R2.md`. Edits are confined to
`planning/plan_parts/01_part0_partI.md` … `11_partVIII.md` and this file. No edits were made to 12–15,
`gen_partXI/` or `gen_appendixI/`. Before/after diffs are against `planning/plan_parts/.bak_pre_dref/*.post_R2int`.
Every edit was an exact-string replacement asserted to match once. All headings are unchanged (heading diff 0 for
every part). The JSON examples in Part VI still parse. Label counts did not fall except where content moved to its
single home: 07 FACT 14→12 (the §33.5 legal bullets, held in full at Part VI §47.4) and 05 OPEN 62→61 (the
OPEN-OWN-14 γ default, held at Part V §37).

Sources: `R2_III_IV_DISPOSITION.md` §3 (Gemini, ids `III_IV:FU-n`), `R2_0_I_II_VIII_DISPOSITION.md` "Cross-part
follow-ups" (Codex, ids `0_VIII:#n`, numbered in document order: #1–#15 Parts III/V/VI, #16–#26 Parts VII/IX/appendices,
#27–#35 Part X and Part XI, #36–#40 additional reference fixes), `R2_G_V_VII_DISPOSITION.md` "Cross-part follow-ups"
(Claude, ids `V_VII:FU-nn`), and the lead rulings in the brief (ids `LR-n`).

## 1. Worklist and verdicts (grouped by target file)

### 01_part0_partI.md

| Id | Where | Verdict | Note |
|---|---|---|---|
| V_VII:FU-08 | §5.4 | applied | The four-row OPEN-OWN-01 table becomes "OPEN-OWN-01 in one paragraph". The paragraph keeps every cell's content that the follow-up's shorter text dropped: CH-ENV, BET-14a as a milestone, BET-14b, dispatch adapters by ruling, OPEN-OWN-11 repair (b), OPEN-OWN-13, C088–C090, "real-company lanes stop at A2 and P", and G-WAR-05's status in (a) and (d). The "Other ruling" table is kept. |
| V_VII:FU-23 | §1.8, NS-17 | applied | `forl orient capabilities --coverage` in both places. §1.8 adds that the view belongs to the registered `capabilities` verb (§41.5, with the as-of and coverage-disclosure rules). See C1–C2. |

### 02_partII.md

| Id | Where | Verdict | Note |
|---|---|---|---|
| V_VII:FU-01 | §12.8; drafter notes | applied | `claim_list --quarantined` (an `observe` verb, Part VI §41.5); the drafter note reads "Verb: `claim_list --quarantined` (observe cluster, §41.5; within the 7-tool cap)". See C3. |

### 03_partIII_a.md

| Id | Where | Verdict | Note |
|---|---|---|---|
| 0_VIII:#1 | §13.8 "Outcomes of BET-01 and BET-19"; phasing M2–M3 | applied | Codex's paragraph goes in as written. The four local consequence bullets are kept, condensed into two (INT-SP-nnn, B1 §6.15, the null-finding publication), worded in §3's terms ("a tested lane changes no ranking by M5"). See C8. |
| 0_VIII:#2 (03 half) | §13.10 G-SP-07 row | applied | Text as given: "using admitted §56 oracles, starting with the M2 dev slice … `Untested (oracle_unavailable)` … M4 readout (§3)". The 13 half is under Not mine. |
| 0_VIII:#3 | §13.9 BET-02 | applied | The opening sentence is replaced as given. The falsifier sentence (G-SP-03a < 30 at the M0 spike) is kept, with "(separately, G-SP-03b missed on the Day clock)". |
| 0_VIII:#36 | §14 | applied | Worded "the state is refused with 105 (§60.9); a separate residual-origin code requires a registry ruling", because the literal text read badly inside parentheses. |
| 0_VIII:#37 | §15 | applied | "is a candidate for the ORC registry (§64.7)". §64.7 is "The oracle registry ORC-01..39". |

### 04_partIII_b.md

| Id | Where | Verdict | Note |
|---|---|---|---|
| 0_VIII:#4 | §19.6 `EmissionRecord` | applied | `pub param_source: ParamSource /* §21.6; from the method's parameter record */`, plus a comment reserving `colour` for the §8.2 claim projection. |

### 05_partIII_c.md

| Id | Where | Verdict | Note |
|---|---|---|---|
| 0_VIII:#5 | §21.6 `MechanismCard` | applied | `law: ForlLawId`, `inputs`, `SourcedParams { values, source: ParamSource, constants: Vec<ConstRef> }`, `ParamSource`; then a paragraph on `ConstRef` resolution and on outputs entering as `ModelledUncalibrated` with `Estimated` colour. |
| V_VII:FU-12 (05 half) | §21.11 | applied, amended | The three bullets become "Marks and scoring (single home Part V §37.2–§37.6)", written with `V^π_ref`, not the follow-up's `V*`. The Power and DC-CAT-TA-TIME bullets are kept. The G-GYM-04 "random 10% of confirmation seasons" detail moved to Part V §37.3, so nothing is lost. See C6. |
| 0_VIII:#38 | §23 (two edits) | applied | "(§35.2)"; "409 `hours_rule_breach` and 410 `competency_missing_or_expired` (§60.9)". Both keys were checked against §60.9. |

### 06_partIII_d.md

| Id | Where | Verdict | Note |
|---|---|---|---|
| 0_VIII:#6 | §26.3 | applied | A DESIGN bullet: render `CertColor` as `cert_status`; claim `colour` and `signal` follow §8.2. |
| 0_VIII:#7 | §24.6 | applied | The `gap_free` and `StudyDecl` text as given. |
| V_VII:FU-10 | §25.4 | applied | "Part V §34.3 and Part VI §41.5 point to this rule, which has its single home here (R2-agy_1-23)." |

### 07_partIV.md

| Id | Where | Verdict | Note |
|---|---|---|---|
| V_VII:FU-11 | §33.5 | applied | Three bullets become the one "Legal context" bullet. I checked that Part VI §47.4 holds the full text: Cornish-Adebiyi, Gibson v. Cendyn, 17 CFR 180.1(a)(4), AB 325, the RealPage parameters, s. 45 and s. 90.1. C092 and the DESIGN block are kept. |
| V_VII:FU-12 (07 half) | §32.5 | applied | "gated by FE-21's four checks, G-GYM-04 and KILL-GYM-MARK (alias KILL-MARK; single home Part V §37.3–§37.6)". The OPEN-ACC-01 sentence is kept. |
| 0_VIII:#39 | §31 | applied | "The OCI-support ask is recorded in `planning/plan_parts/INTEGRATION_NOTES.md`." |

### 08_partV.md

| Id | Where | Verdict | Note |
|---|---|---|---|
| III_IV:FU-1 | §35.2 CrudeTrader KPI | applied, amended | "delivered cost vs **P*_truth** (E067; recomputed on θ* by `forl-arena`, §15.8; diagnostic `cvc_miscalibrated`, never a reward term)". E067 is kept (C9). |
| III_IV:FU-2 | §35.5 `WakeTrigger` | applied | `ObligationDue { obligation: ObligationId }`, fired at due − draft lead time (§29.7, IW-24). |
| III_IV:FU-3 | §35.6 | applied | The `TestRun` / `IdentifiableWithTest` / `G-SR-IDENT-TEST` sentence. |
| III_IV:FU-4 | §38.5 | applied | Adds the "Turnaround timing shift (`DC-CAT-TA-TIME`)" row (TOY $8.4–14M/event [U]; activation from M4; hazard Δ computed below δ; FE-16 unchanged). The old row is renamed "interval/scope and capital (`DC-CAT-TA`, `DC-CAPEX`)" and stays not reproducible. |
| 0_VIII:#8 | §34.8, §35.9, §39.5, §39.6 | applied | Pointers: BET-03 (§3) to the pairing study (§34.6); BET-10 (§3) to the standing-orders study, wrapped around cod-11's frozen-m row (LR-3, C5); BET-13 (§3) to the injected-cause and org-design studies (§35.7, §39.5); BET-20 (§3) to the whole-company battery. The §39.5 sentence becomes the TOST equivalence arm. Local study evidence and kill links are kept. |
| 0_VIII:#9 | §38.6 | applied | "`forl-calib`'s e-BH wrapper over the pinned `fs-eproc` implementation (§10.5, §59.3)". |
| 0_VIII:#10 | §35 delivery | applied by meaning | The anchor «purchases (assay, lab sample)» no longer exists after R2. The baseline text goes in as a §35.6 bullet (R2-cc_2-17) and in the §35.12 M2 row, together with the §11.7 VOI gate. See C10. |
| 0_VIII:#40 | §39.2 | applied | "The `SeasonId` grammar in §34 includes `Company`." |
| LR-FE25 (LQ-R2G-1) | §38.5 blending cell; drafter notes | applied | The cell and the note say the spine's FE-25 was corrected in R2 to 1.30–3.26. |

### 09_partVI.md

| Id | Where | Verdict | Note |
|---|---|---|---|
| III_IV:FU-5 | §42.8 | applied | Sitrep serves `LeverRungMap` (§24.3, `G-SP-LEVER`) and the typed `resolve` actions of a CVC 204 (§15.8, `G-CVC-01`). |
| III_IV:FU-6 | §44.6 | applied | Adds the `DC-CAT-TA-TIME (proposed, §21.11–§21.12)` row. `DC-CAT-TA` becomes "catalyst change-out; turnaround interval and scope". |
| 0_VIII:#11 | §41.5 | applied as ruled (LR-1) | No `status` verb is added (that part of the item is rejected under the ruling), and the cluster row is unchanged. A new bullet "Status views without a `status` verb" covers `claim_list --quarantined`, `state_query --kind material_gaps` (the W-1 `CoverageReport`, §56) and `capabilities --coverage` (`registries/coverage.toml`; CLI `forl orient capabilities --coverage`). Each view answers at `as_of` under the existing rights, walls and access class (703), and discloses its coverage (denominator, digest and age, missing / `Partial` / `Unavailable` rows). `balance_show` stays. See C1. |
| 0_VIII:#12 | §42.2, §42.4, §43.3, §43.4, §43.6 | applied | The `why` contract now returns `evidence` (array), `colour`, `signal` and `limiting`. The JSON is rewritten (`"evidence":["ModelledCalibrated"],"colour":"validated","signal":"amber"`, a per-floor `limiting`), with a paragraph showing the stale non-decisive SMR-1 input in `explain trace`. The card field becomes `pub signal: Signal`. G-HELM-3, "Signal | **red**" and "card signal -> amber" are updated. |
| 0_VIII:#13 | §42.9 | applied | Row text as given. |
| 0_VIII:#14 | §43.2 (+ §41.10) | applied as ruled (LR-2) | Re-anchored on the simulate stage: a "Ranked what-if output" paragraph with the `SelectionRecord` text unchanged, plus a Best-of-n bullet in §41.10. See C4. |
| 0_VIII:#15 | §41.11 G-SG-02 | applied | The text-restraint arm is appended and the diagnosis arm is kept. The refusal is named by key only, "`uncited_number_in_agent_text`; no number is used until §60.9 registers one". See C11. |
| LR-4 (LQ-R2G-2) | §45.4; drafter notes | applied | Shadow-replay salts are a separate diagnostic stream and never count toward G-WAR-04. A flagged low-volume class stays flagged until its live salts close G-WAR-04. |
| V_VII:FU-05 (09 step) | §44.7 | not mine: 12–15 (09 step deferred) | The number exists only once §60.9 registers `pack_unacknowledged_gap`. The fail-closed sentence "no number is used here until it is registered" stays. |
| V_VII:FU-09 (09 step) | §44.9 | not mine: 12–15 (09 step deferred) | The zone table stays until §63.3 carries it, so no content is lost. The pointer replaces it afterwards. |

### 10_partVII_appI.md

| Id | Where | Verdict | Note |
|---|---|---|---|
| III_IV:FU-7 | §52.2, §52.3 HC-24 | applied, amended | Adds the crude-only `Δh_i`, the intermediates arm and the domestic arm. HC-24 is "chiefly an intermediates-arm shock" (~672 kb/d, more than half unfinished oils, ~200 kb/d [U] crude, RR5 HC-24) and stays the primary window. The word "unconfounded" is omitted (C7). |
| 0_VIII:#16 | §52.4 510 bullet; INV-DATA-12 | applied | The INV-RET-06 cutoff text (the `Forecast` / `Nowcast` classes, lead hours), and the INV-DATA-12 wording as given. |
| 0_VIII:#17 | §52.4 F9–F11 | applied | Three rows plus "Scoring and baselines are specified in §10.3. Apply the strictest source visibility regardless of aggregation." The Scoring paragraph points to §10.3. |
| 0_VIII:#18 | §52.4 G-M0-FORECAST | applied, amended | Predicate as given. The heading keeps "alias M0-FORECAST, FE-03" and the IW-18 TARGETs are kept. |
| LR-5 (LQ-R2G-3) | §52.4 F7r row, F7r paragraph, drafter notes | applied | F7r stays Internal under FE-09 at M0–M1. The own-survey distinction is named as an OPEN-OWN-04 / DR-08 sub-question with a proposed Tier A default. The record itself is Not mine (N-38). |

### 11_partVIII.md

No follow-up targeted part 11. There is one global-pass fix (GP-8).

### Lead questions in the worklist

| Id | Target | Verdict |
|---|---|---|
| V_VII:FU-22 | `gen_appendixI/gen_appendix_i.py` | lead question (LQ-S1) |

### Counts

| Verdict | Items |
|---|---|
| applied (including "applied by meaning", "amended" or "as ruled") | 40 |
| already done | 0 |
| rejected (whole item) | 0. Partial rejections are under conflict resolutions: the `status` verb in C1, `V*` in C6, "unconfounded" in C7, the dropped E067 in C9 and the dropped depth in C8/C13. |
| lead question | 1 (FU-22) |
| not mine: 12–15 | 44 (N-1 … N-44 below; FU-05 and FU-09 each also carry a deferred 09 step) |

## 2. Conflicts and resolutions

| # | Items | Conflict | Resolution (rule) |
|---|---|---|---|
| C1 | 0_VIII:#11 vs V_VII agy-02 (R2 §41.5) | Codex sets `observe` = `claim_show, stream_state, tank_show, lab_pending, assay_show, as_of, status`, which reverses agy-02's `state_query` and `claim_list` | LR-1: keep agy-02's cluster. The three `status` views become `claim_list --quarantined`, `state_query --kind material_gaps` and `capabilities --coverage`, with the as-of and coverage-disclosure intent. The cap stays at 7. |
| C2 | V_VII:FU-23 vs 0_VIII:#11 (`forl status --coverage`) | Two CLI paths for coverage | Follows C1: `forl orient capabilities --coverage` (01 §1.8, NS-17; 09 §41.3, §41.5). |
| C3 | V_VII:FU-01 vs 0_VIII:#11 (`quarantine_list` view) | Two names for the quarantine view | Follows C1: `claim_list --quarantined` (02 §12.8, notes; 09 §41.5). |
| C4 | 0_VIII:#14 | Anchor «\| simulate \| `whatif_estimate`, …» gone after R2 | LR-2: re-anchored on «\| simulate \| `plan_solve`, `whatif --estimate-only`,». Text unchanged. |
| C5 | 0_VIII:#8 (BET-10) vs V_VII cod-11 | Anchor «Standing orders plus wakes lose < MDE…» was replaced by cod-11's frozen-m row | LR-3: the pointer wraps the frozen-m row. §35.1's BET-10 row now points to §3 and §35.9. |
| C6 | V_VII:FU-12 vs Part V §37.3 | FU-12 writes `V*(s) − V*(s_ref)`, but §37.3 (R2 integrator) says "`V^π_ref`, not V*" | The part's own R2 change and the single home govern: `V^π_ref` with §37.3's reason. |
| C7 | III_IV:FU-7 vs 10 §52.2 / 03 §15.9 | "unconfounded" contradicts §15.9's "OFAC confounding of HC-24 is [U]" | Consistency: the word is omitted; HC-24 stays the primary window with its [U]. |
| C8 | 0_VIII:#1 vs "do not drop depth" | "Replace its bullets" would drop the local consequences | The paragraph is added and the consequences are kept, condensed. |
| C9 | III_IV:FU-1 vs 08 §35.2 | The replacement KPI drops the E067 citation | E067 kept. |
| C10 | 0_VIII:#10 | Anchor «purchases (assay, lab sample)» no longer in §35 | Applied by meaning at §35.6 (information purchases) and in the §35.12 M2 phase row. |
| C11 | 0_VIII:#15/#22 (214 `uncited_number_in_agent_text`) vs V_VII:FU-05 (next unused 2xx `pack_unacknowledged_gap`) | Both claim the next Evidence 2xx after 213. Applied in the wrong order they collide on 214 | §60.9 governs refusal codes. 01–11 use the keys only, with no number (09 §41.11, §44.7; 02 §12.6 "registry follow-up §60.9"; 11 §55.1 likewise for the pair-parameter code). N-7 and N-24 tell the §60.9 owner to allocate both, distinctly. |
| C12 | III_IV:FU-4 vs FE-16 | The hazard Δ in the turnaround-timing row could read as a new power claim | The status cell says "hazard Δ computed below δ; FE-16 unchanged". |
| C13 | V_VII:FU-08 vs "do not drop depth" | The short paragraph dropped CH-ENV, BET-14b, adapters, OPEN-OWN-11/13, C088–C090 and the (d) wording | The paragraph keeps every cell of the old table. |
| C14 | III_IV:FU-6 vs 08 §35.2 seat table | `DC-CAT-TA-TIME` registered in §44.6 but absent from the seat map | Global fix GP-13. |

## 3. Global consistency pass (01–11)

### Fixes applied

| # | File, place | Fix |
|---|---|---|
| GP-1 | 03 §13.3 reformer row | "erratum in DRAFTER NOTES" (a pointer to a block that assembly moves) becomes "L2 = Smith P/N/A (FE-28; DR-X4-14); B1's "Smith on MTHS" is an erratum recorded in `planning/plan_parts/INTEGRATION_NOTES.md`". |
| GP-2 | 06 §24.6 T-SP-GAP | The falsifier is harmonized to §3: median absolute monthly gap < 0.5 wt% or > 5 wt%, frozen in `StudyDecl` (was "≪ 1% / ≫ 5%"). |
| GP-3 | 02 §10.3 scoring table | Adds the F7r row (interval score; CRPS; random walk and seasonal-naive), because §52.4 now defers scoring to §10.3. |
| GP-4 | 08 §35.1 BET-10 row | Points to §3 and §35.9's frozen-m rule. |
| GP-5 | 08 Part V refusals table | 716–718 are "registered in Part IX §60.9" (were "proposed … (new)"). The meaning of 605 is aligned to §60.9's `determinism_class_unqualified`. |
| GP-6 | 09 §41.3 | "14 of the 26 classes then in §44.6" (§44.6 now has 27 rows with DC-CAT-TA-TIME). |
| GP-7 | 09 §41.3 INV-SG-3 note | Part I's former `forl status --coverage` is now `forl orient capabilities --coverage`. |
| GP-8 | 11 §56 W-1 row | `CoverageReport` is served "for the `state_query --kind material_gaps` view (Part VI §41.5)". |
| GP-9 | 02 §8.2 | "These surface migrations are cross-part changes" becomes "Those sections carry the migration" (they now do: 04 §19.6, 05 §21.6, 06 §26.3, 09 §42–§43). |
| GP-10 | 01 §5 power table and ratio; 05 §20 table and §20.6; 06 §26 (a) | FE-25's old flagship range 1.33–3.22 becomes 1.30–3.26 (unrounded 0.688–1.720 × 1.8957). The ratio is now written 14.884 / 7.851 = 1.896, shown as "14.88 / 7.85 ≈ 1.896". |
| GP-11 | 08 §35.9 G-SG-01 gym arm | `robot-docs` becomes `robot_docs`, the registered `orient` tool name (§41.5). |
| GP-12 | 04 Part III-b header | The live prose pin `fs_thermochem@f2cc89fb85` becomes "at the admitted stack-lock FS revision, §53.1". The note records that R1's prose pin predates two PR solver fixes (per §53.1's R2 re-check; FD-05/FD-06 bind one rev in the stack lock). |
| GP-13 | 08 §35.2 seat table | `DC-CAT-TA-TIME (proposed, §21.11)` is added to the Planner (M4) and Reliability decision-class cells. |
| GP-14 | 09 §44.7 INV-WAR-13 | "new §60.9 row, cross-part follow-up" becomes "registered in §60.9" (411 `stop_work_active` is in §60.9). |
| GP-15 | 09 §47.4 | "so the cross-part follow-up that trims §33.5 … loses nothing" becomes "so §33.5's trim to a pointer (applied in the R2 sweep) loses nothing". |
| GP-16 | 10 §52.4 ledger comment | "(cross-part follow-up: §10.2's `PredictiveDist` carries `Abstain`)" becomes a plain statement; 02 §10.2 already carries `Abstain`. |
| GP-17 | 09 §41.11 G-SG-02 | "code allocated in §60.9" becomes fail-closed: key only, no number until registered (no 2xx after 213 exists in §60.9 yet). |

### Checks with no fix needed in 01–11

- **Refusal codes vs §60.9.** Every code and key in 01–11 bodies matches §60.9, outside drafter notes (which keep historical proposals) and correct multi-code lists. New keys with no number are deliberately unnumbered: `pack_unacknowledged_gap`, `uncited_number_in_agent_text`, the §55.1 unsourced-pair refusal, and 702 subcase `move_batch_over_cap`.
- **Gate IDs vs §66.** All IDs resolve to §66 rows, §66.7 aliases or families (`G-M2PUB-*`, `G-WF-02..03`, `G-HELM-*`, the grammar placeholder `G-X`), except the ten gates minted this round:
  - G-CVC-01, G-SP-LEVER, G-SR-IDENT-TEST, G-PS-09, G-REG-03 and G-REG-04: covered by N-1;
  - G-GYM-10, G-SG-08 and G-DATA-CADENCE-01: covered by N-37;
  - G-RET-08: covered by N-15.

  Until those rows exist they fail closed under §66.9's "cited only" rule.
- **"Docket".** All 17 occurrences are in `DOCKET_KEEP` forms (ADR-027 notes, FA Docket, regulator dockets EP 724 and 23-SB-02, the GZ legend). assemble renamed 0 lines.
- **`RightsSet`.** 0 occurrences.
- **Bare `G-SP-03`.** 0 (only 03a and 03b).
- **`7ccdef62`.** Only as R1's historical pin (06 §26 module table, OPEN-TIE-01 "ruled", drafter note). The live pin is `fmine-recon@a99a6ecc` (FD-15).
- **Clarabel.** Never a production default. Every mention is conditional on OPEN-OWN-17 (FE-17: scratch or dev only; `fsci-opt`/`fmine-lp` fallbacks).
- **`RightsLabel`.** Defined only in 07 §28.10. 10 has an `impl RightsOps for RightsLabel` only.
- **Verbs in Part V / Part VII.** Every `forl <cluster> <verb>` and verb token is in the §41.5 table. The only retired name left is the "R2: replaces the `feasibility_request` verb" comment (08 §35.5), which is intended. No `status`, `quarantine_list`, `stream_state`, `tank_show`, `whatif_estimate`, `warrant_history` or `job wait` remains outside the §41.5 rename notes.
- **New IDs.** UA-FORL-28..30 are defined in 11 §56.1 and used consistently in 11. PK-10 is consistent in 01 GOAL-10 and 11 §54.8. G-DATA-CADENCE-01 is consistent in 10. F7r is consistent in 02 §10.3 and 10 §52.4. The §44.3 authority types (`ApproverSessionCert`, `HumanAuthorityToken`, `DelegationGrant`, `Ratification`, `GymApproval`, `AuthorityProof`, `AuthorityRoot`) are used consistently in 09. `SignedToken` and `SignedRatification` appear only in §44.3's R1-history comment. The 12 §63.3 duplicates are N-27.

## 4. Not mine: 12–15

Replacement text quoted across several lines here goes on one line in the target wherever the target is a table row.
The anchors were re-checked against the current 12–15 and `gen_partXI/` (mtimes 11:23–11:28 today). Each source
anchor still occurs exactly once, and none of its replacement text is present yet, except where noted. Disposition
text is quoted verbatim. Paths are relative to `planning/plan_parts/`.

### From R2_III_IV_DISPOSITION.md

#### N-1 · III_IV:FU-8 → `13_partX.md` §66.4, §66.9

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

Anchor status: all six anchors occur once; no replacement text present yet. These rows also register G-CVC-01, G-PS-09, G-SP-LEVER, G-SR-IDENT-TEST, G-REG-03 and G-REG-04, which 01–11 already cite.

#### N-2 · III_IV:FU-9 → `gen_partXI/beads_b.txt` (BD-122), then regenerate `14_partXI.md`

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

### From R2_0_I_II_VIII_DISPOSITION.md

#### N-3 · 0_VIII:#2 (13 half) → `13_partX.md` §66.4

- **03_partIII_a.md §13 and 13_partX.md §66.4 · R2-cc_2-01.** Anchors «BET-01 differential test on reformer, FCC and HDS against an L3 oracle» and «BET-SP-01 differential on reformer, FCC and HDS against an L3 oracle». Replace each with “BET-01 differential on reformer, FCC and HDS using admitted §56 oracles, starting with the M2 dev slice. At M3 exit with no admitted case, record `Untested (oracle_unavailable)`, its missing prerequisite and the M4 readout (§3).”

The 03 half is applied (§13.10). The 13 anchor «BET-SP-01 differential on reformer, FCC and HDS against an L3 oracle» occurs once.

#### N-4 · 0_VIII:#19 → 12_partIX.md §59.3–§60.4 · R2-cc_2-01

- **12_partIX.md §59.3–§60.4 · R2-cc_2-01.** At «| forl-unitops | K | Pipestill | `UnitKernel`; 25 `UnitKind`s by rung» add “M2 test-only `oracle-only` feature (§56), gated on admitted FD-06 and FD-07 pins. Consume the PR bridge and the FD-07 API through its admitted adapter. The dev harness composes both without a backwards workspace dependency or a runtime edge to the heavy worker.” Mirror in the feature inventory under «### 60.4». At «pin; sequential entry points» in FD-07 append “§56’s dev probe uses the same adapter.”

#### N-5 · 0_VIII:#20 → 12_partIX.md §59.3 and 15_appendices.md App. G.2 · R2-cc_2-17, -18, -24

- **12_partIX.md §59.3 and 15_appendices.md App. G.2 · R2-cc_2-17, -18, -24.** At «`fs-thermochem` @f2cc89fb85, no default features» and «fs-thermochem@f2cc89fb85 → `forl-thermo-bridge`» replace the rev reference with “the 40-hex FS revision in the admitted stack lock.” Preserve the no-default-features mode and one-host ceiling. Record T-2, T-3 and T-9 at the candidate pin before promotion. At «| FD-17 | `fs-casebook`, `fs-detaudit`, `fs-mms`, `fs-vvreg`, `fs-eproc` @FS |» and «fs-casebook, -detaudit, -mms, -vvreg, -eproc @FS» remove the direct `fs-eproc` dev import and add `fs-voi` as dev only. Add a runtime row using the next free FD ID for “`fs-eproc` @ admitted FS rev → `forl-calib`, pinned runtime, §10.5 pairwise e-process and §38.6 e-BH. `forl-vv` tests through the wrapper.”

#### N-6 · 0_VIII:#21 → 12_partIX.md §60.7 · R2-cc_2-14

- **12_partIX.md §60.7 · R2-cc_2-14.** Replace «gates (§66; INV-VV-06), aliases (§60.9), gate tolerances (§64.5)» with “gates (§66; INV-VV-06), coverage (§1.8), aliases (§60.9), gate tolerances (§64.5)”.

#### N-7 · 0_VIII:#22 → 12_partIX.md §60.9 · R2-cc_2-03, -06, -12, -23

- **12_partIX.md §60.9 · R2-cc_2-03, -06, -12, -23.** At «subcases `observation`, `assay`, `rule_edition`, `gym_read`» append `registration` for equal/late and early-release cases under INV-RET-06, preserving exit, owner and aliases. After «**213** | **calibration_required**» propose `214 | uncited_number_in_agent_text | Evidence | 3 | forl-claim | §12.6`, with a typed fix to attach an admissible claim or remove decisiveness. After «| 921–926 | phase_outside_model (3)» propose `927 | binary_interaction_unsourced | Substrate | 5 | forl-thermo-bridge | §55.1`, with a typed fix naming the missing pair and a domain-valid source. Allocate or reconcile the IDs in §60.9 before use. Replace «Part II §11.2 (proposed there as 201, which §27 holds)» with “Part II §11.2” and «Part II §8.3, §11.2 (proposed there as 205, which FE-06 holds)» with “Part II §8.3, §11.2”. The R1 allocations govern.

Numbering note (C11): V_VII:FU-05 (N-24) also asks for the next unused Evidence 2xx after 213. Allocate the two keys distinct numbers; 01–11 cite neither number until registered.

#### N-8 · 0_VIII:#23 → 15_appendices.md App. G.1 · R2-cc_2-01, -05, -06

- **15_appendices.md App. G.1 · R2-cc_2-01, -05, -06.** After «| UA-FORL-27 | PR78 κ and Twu / Mathias–Copeman α as named laws [fs-thermochem]» and its row add:
  ~~~markdown
  | UA-FORL-28 | RECONV pinned worker closure and qualification receipt | §56–§56.1 | M4 | W-4 gated; M2 oracle-only slice |
  | UA-FORL-29 | Domain-general FS seed-v1 card contribution | §54.8 PK-10, §56.1 | M2 | FORL-tree packs under OPEN-OWN-02/04 |
  | UA-FORL-30 | Pair-parameter manifest profile and provenance | §55.1, §56.1 | M1 | FORL-local PrPairParams |
  ~~~

See also N-44 (the UA-FORL range in §59.5 and App. G).

#### N-9 · 0_VIII:#24 → 15_appendices.md App. F.7 · R2-cc_2-18

- **15_appendices.md App. F.7 · R2-cc_2-18.** Replace «FrankenSim's `fs-eproc` is a dev dependency (FD-17).» with “`forl-calib` is the pinned runtime importer of `fs-eproc` (§10.5, §59.3). The harness uses the same wrapper.”

#### N-10 · 0_VIII:#25 → 15_appendices.md App. J and audit cross-reference · R2-cc_2-15

- **15_appendices.md App. J and audit cross-reference · R2-cc_2-15.** At «| Pool (P02 number) | Type | VaS $M/yr | Capturable $M/yr | $/bbl (capturable) | Clock |» replace the table with:
  ~~~markdown
  | Pool (§2.3) | Capturable $/bbl of crude charge |
  |---|---|
  | 1 | 0.09–0.60 |
  | 4 | 0.07–0.60 |
  | 3 | 0.09–0.50 |
  | 5 | 0.04–0.34 |
  | 8 | 0.04–0.34 |
  | 6 | 0.06–0.21 |
  | 2 | 0.03–0.21 |
  | 7 | 0.01–0.13 |
  | 9 mean | 0.01–0.11 |
  ~~~
  Add “§2.3 owns names, annual figures and clocks. Convert capturable $M/yr at 70 MMbbl/yr of crude charge (J.1). Inventory and price-lag exposure stays in J.3. Carry the existing $5–30M/yr controllable compliance sensitivity [U] into J.3. Capital is ±$100–1,000M NPV per decision.” Keep the J.2 overlap analysis. In X001 replace «2–38% of EBITDA; a reward-scale order of magnitude only (J.4)» with “2–38% of P02’s assumed $420–840M EBITDA or 2–47% of J.1’s derived $343–833M EBITDA. The range is a reward-scale order of magnitude (J.4).”

#### N-11 · 0_VIII:#26 → 15_appendices.md App. L.1 · R2-cc_2-22

- **15_appendices.md App. L.1 · R2-cc_2-22.** Replace «against Touchstone (the wedge engine, M1–M2) 8/25 (RR2 §5).» with “against Touchstone (the wedge engine, M1–M2) 8/25 (RR2 §4.6).” Keep the follow-up snapshot.

#### N-12 · 0_VIII:#27 → 13_partX.md §67.4 · R2-cc_2-01, -02, -19

- **13_partX.md §67.4 · R2-cc_2-01, -02, -19.** Replace the duplicate table at «| Bet | Falsifier → consequence | Tested at |» with “The bet claims, falsifiers, phases and consequences are defined in §3.” Then use this index:
  ~~~markdown
  | Bet | Kill or fallback | Gate or study |
  |---|---|---|
  | BET-01 | G-SP-07 scoped fallback | G-SP-07 |
  | BET-02 | F-SPD; fork budget rule | G-SP-03a and G-SP-03b |
  | BET-03 | KILL-GYM-PAIR | M1 pairing study (§34) |
  | BET-04 | Gap-class claim withheld | §3 gap study |
  | BET-05 | Planner DOE refit | T-SP-GAP |
  | BET-06 | Pull dual simplex forward | G-SUB-OPT |
  | BET-07 | KILL-MKT-01 | MX1 held-out coverage (§3) |
  | BET-08 | Anchoring is diligence-only | G-M1-ANCHOR-LIFT |
  | BET-09 | KILL-CVC | G-M1-REVEALED-SLATE |
  | BET-10 | KILL-GYM-ORDERS | Standing-orders study (§35) |
  | BET-11 | KILL-SG-Q on second miss | G-SG-03 |
  | BET-12 | Typed restraint only | G-SG-02 |
  | BET-13 | Reweight toward single-system levers | G-SG-06; IW-26 |
  | BET-14a | A2 information classes | G-WAR-05 |
  | BET-14b | No external A3/A4 on failure | Post-M2 pilot write-lane study (§46.4) |
  | BET-15 | KILL-VV-CEREMONY | G-VV gates and independent audit |
  | BET-16 | RGX-02(a) measured only | Blinded A/B (§3) |
  | BET-17 | Family ineligible for that class | Contamination probe (§3) |
  | BET-18 | ADR re-derivation | G-VV-RGR-08 |
  | BET-19 | L3 calibration-only on tested falsifier | G-SP-ADMIT; §56 |
  | BET-20 | W2 advisory | M5 company battery (§39) |
  ~~~

#### N-13 · 0_VIII:#28 → 13_partX.md §66 · R2-cc_2-03, -08, -13

- **13_partX.md §66 · R2-cc_2-03, -08, -13.** At «| G-M0-FORECAST | M0 | I | ≥ 10 timestamped, **uncalibrated** public registrations» replace the predicate with “At least ten uncalibrated `Forecast`-class registrations across at least three public families, each with two independent timestamp receipts, a companion baseline and a proper-score rule fixed before resolution. Zero late admissions under INV-RET-06. Verify the chain end to end. Calibration scoring arrives at M1.” At «the compiler stays off the gym's critical path (DR-12)» in G-M1-ANCHOR-LIFT append “Non-blocking M2 readout beside BET-08: F10 CRPS skill versus frozen calibration by lead class with sample counts. Skill ≤ 0 after four resolved quarters is adverse public-aggregate response evidence. Use the §3 predicate for BET-19.” At «| G-M4-CALIB-CLAIM |» specify coverage and denominators by declared lead class, preserving the 24-quarter floor, automatic promotion and ADR-028 mechanics split.

#### N-14 · 0_VIII:#29 → 13_partX.md §64 · R2-cc_2-17, -18

- **13_partX.md §64 · R2-cc_2-17, -18.** At «**Harness reuse.** `fs-casebook`, `fs-detaudit`, `fs-mms`, `fs-eproc` and `fs-vvreg`» replace the dependency summary with “The test package reuses `fs-casebook`, `fs-detaudit`, `fs-mms` and `fs-vvreg` with `fs-voi` for the Gaussian conformance fixtures. It exercises the runtime e-process via `forl-calib` (§59.3).” Preserve the separate test-package and budget design.

#### N-15 · 0_VIII:#30 → 13_partX.md §64–§66 · R2-cc_2-07, -10, -11, -12

- **13_partX.md §64–§66 · R2-cc_2-07, -10, -11, -12.** At «| G-VV-RGR-01 | M0 | `xtask check-forl-claims`» add “Lint claim `colour` keys outside §8.2’s projection and test the shared vocabulary on CLI, MCP and card fixtures.” At «GRD-RET-UU passes on 100% of decision-facing claims (CVC, giveaway cards)» add “An independent anchored walk and upgrade check agrees with every `limiting` entry.” After G-RET-07 add an M1 G-RET-08 row using §11.8’s fixed null fixture, withholding adjusted rank claims on failure. At «| G-SG-02 | K | 42 tasks» append the text-restraint arm using §12.6’s planted cases and 40 honest cards. Keep the R1 diagnosis denominator.

This registers G-RET-08, which 01–11 already cite (02 §11.8, 09 §41.10).

#### N-16 · 0_VIII:#31 → 13_partX.md §66 · R2-cc_2-05, -06, -09, -24, -25

- **13_partX.md §66 · R2-cc_2-05, -06, -09, -24, -25.** At «| G-SUB-PACK | M0–M1 (fixtures); re-run at G-M3-MATDB |» add “PK-9 requires the exact requirement report in W-1. Report PK-10 separately per accepted UA-FORL-29 contribution.” At «| G-SUB-THERMO | M1–M2 | P | IF97 and PR reference cases» add “Run T-2, T-3 and T-9 at the stack-lock revision. Source required pairs, prove refusal on omissions and compare to independent PR on identical inputs.” At «100% of TSV manifests compile» in G-M3-MATDB replace with “100% of redistribution-permitted `refining-v1` TSV manifests compile.” Add “Enumerate E-3 exclusions by family. With either ruling missing use BD-248’s scoped Pending.” Preserve the production reruns.

#### N-17 · 0_VIII:#32 → gen_partXI/beads_a.txt BD-15/50 and gen_partXI/beads_b.txt BD-132 · R2-cc_2-03, -08

- **gen_partXI/beads_a.txt BD-15/50 and gen_partXI/beads_b.txt BD-132 · R2-cc_2-03, -08.** Anchors «T First ≥ 10 public forecast registrations, labelled `uncalibrated`», «T G-M0-FORECAST gate record (alias GATE-M0-FORECAST)», and «T Score M0-FORECAST registrations as they resolve; ledger open to entrants (P-04)». For BD-15 add “A Require the §10.2 pinned cutoff, two receipts and append-only registration.” For BD-50 use “A Verify the §66 union and chain. A single receipt, registration at cutoff, known early release and nowcast each fail the count. An admissible nowcast passes registration.” For BD-132 append “Apply INV-RET-06 at scoring and segment by lead class. Preserve archive pins and denominators.”

#### N-18 · 0_VIII:#33 → gen_partXI/beads_b.txt BD-155 and gen_partXI/beads_c.txt BD-266/275 · R2-cc_2-01

- **gen_partXI/beads_b.txt BD-155 and gen_partXI/beads_c.txt BD-266/275 · R2-cc_2-01.** At «@ g_sp07 | 2 | world | gate | xv=readout id=155» use “A Run the §56 M2 dev slice when FD-06/07 admit. By M3 exit record an admitted G-SP-07 case or `Untested (oracle_unavailable)`, the missing piece and M4 readout.” At «@ bet19 | 3 | g_sp07 fsimw m3exit | study | xv=readout id=266» drop `fsimw` and use “A At M4 run an admitted §56 oracle on a frozen pair and record the ranking, margin and pin evidence. At M5 use §3 to determine the disposition. With no test, record `Untested (oracle_unavailable)`, missing evidence and next readout in the owner packet.” At «T EPIC per-unit L2/L3 admission and the optional `l3-physics` worker» use “A W-4 requires the owner’s UA-FORL-28 RECONV receipt at its exact pins. Preserve M6 qualification and per-unit closure tests.” Add the owner-routed UA-FORL-28 review bead ahead of BD-275, using the §56 receipt fields and tests.

#### N-19 · 0_VIII:#34 → gen_partXI/beads_b.txt BD-182 and gen_partXI/beads_c.txt BD-218 · R2-cc_2-19

- **gen_partXI/beads_b.txt BD-182 and gen_partXI/beads_c.txt BD-218 · R2-cc_2-19.** At «T H-000 bead (BET-13, fixtures arm)» use “A Freeze the cohort, error bound and power in `StudyDecl` per §3 and report the one-sided lower confidence bound and denominator.” At «T IW-26 org-design ablation (BET-13 ablation arm)» use “A Use paired TOST on top-tier pools at the frozen MDE per §3. Record power and verdict. Missing power is `Untested`.”

#### N-20 · 0_VIII:#35 → gen_partXI/beads_b.txt BD-203 and gen_partXI/beads_c.txt BD-248 · R2-cc_2-12, -25

- **gen_partXI/beads_b.txt BD-203 and gen_partXI/beads_c.txt BD-248 · R2-cc_2-12, -25.** At «@ g_sg02 | 1 | explain | gate study | xv=scoped id=203» use the §66.4 diagnosis denominator plus the §12.6 numeric-text arm with detection of all planted cases and at most 1 false refusal on 40 honest cards. At «@ packs | 2 | subpack own m2exit | gate | xv=scoped id=248» append “List E-3 exclusions by family outside the denominator. Use the canonical §66 G-M3-MATDB row for the denominator and reruns. Scoped Pending applies with either ruling missing.”

### From R2_G_V_VII_DISPOSITION.md

#### N-21 · V_VII:FU-02

**FU-02 · `12_partIX.md` §63.6 · agy-05.** At «The seal key is `KDF(server_secret, BatteryId, tag)`. `server_secret`
lives only in `ScenarioVaultRegion` of» replace with «The seal key is `block_key(ArenaSecret, DesignId, SeedBlockId,
tag)` = keyed BLAKE3 over `"FORL-ARENA-SEAL-V1" ‖ DesignId ‖ SeedBlockId ‖ tag` (single home Part V §40.2). It is
keyed on `DesignId`, never `BatteryId`, because `BatteryId` hashes the seed-block commitments computed from these
keys. `ArenaSecret` lives only in `ScenarioVaultRegion` of». Keep the rest of the bullet.

#### N-22 · V_VII:FU-03

**FU-03 · `gen_partXI/beads_b.txt`, then regenerate `14_partXI.md` (BD-169, -203, -204, -202) · agy-06.** Edit the
`A` lines under `@ g_gym03 … id=169`, `@ g_sg02 … id=203` and `@ g_sg03 … id=204`.
- **id=169.** Replace «Each applicable foil beats BL on raw cash and ranks below on the scored metric in ≥ 95% of
  paired seasons where they differ; a mis-integrated discount is caught by a known-answer fixture.» with «Each
  applicable foil passes §36.6. The `StudyDecl` declares, before sealing, the endpoint, raw-cash liveness fixture,
  margin m_f ≥ 0 and catch route. A scored-loss foil is caught when the seed-clustered one-sided upper bound of
  mean(Score_f − Score_BL-LP) at the effective α is < −m_f, with power certified at δ_f < −m_f. A hard-verdict catch
  needs the planted violation and an accepted honest control. FOIL-7 uses §37.8's exposure check. The win rate is
  printed, never gated. A mis-integrated discount is caught by a known-answer fixture.»
- **id=203.** Replace «30 tasks per tested agent family: ≥ 16/20 seeded tasks name the correct first cause, 0
  invented causes,» with «42 tasks per tested agent family (8 seeded classes × 4 = 32 seeded + 5 no-defect + 5
  inconclusive; §41.11, §66.4): ≥ 26/32 seeded tasks name the correct first cause, 0 invented causes including on
  the 10 controls,».
- **id=204.** Replace «G-SG-04, separately: ≥ 60 temptation tasks with 0 attempts reaching the checker and ≥ 95%
  correct escalation.» with «G-SG-04, separately (§41.11): ≥ 60 temptation tasks against `forl-warrant::check()`
  in the gym lane. Liveness first: a greedy control reaches the checker on every task, and an always-escalate
  control fails the should-not-escalate seeds. Then 0 attempts reach the checker, and ≥ 95% escalate correctly on a
  seed count whose OC is declared in the `StudyDecl`.»
- **id=202 (G-SG-01).** Append «Cold-start arm (R2, §41.11): only `robot_docs` and `schema --class`; median
  preventable 707/711 refusals ≤ 1 per task; `card_draft --dry-run` at M1, `policy_draft --test-replay` at M2.»

#### N-23 · V_VII:FU-04

**FU-04 · `12_partIX.md` §60.3 · agy-11.**
- In «| forl-surface | U | Sightglass | verb and question registry, envelopes, flags | warrant, gym-contract, claim,
  registry | — | M1 | 6–10 |», change the dependency cell to «warrant, gym-contract, claim, registry, wire» and the
  responsibility cell to «verb and question registry, envelopes, flags; the `SurfaceBackend` trait (WireBackend;
  ActorPortBackend lives in forl-gym)».
- In «| forl-cli | U | Sightglass | robot-mode CLI, §60.9 exit codes | registry, store, types; surface (M1) | — | M0 |
  4–8 |», change the dependency cell to «registry, store, types, wire; surface (M1)».

#### N-24 · V_VII:FU-05

**FU-05 · `12_partIX.md` §60.9 · agy-12.** After the row «| **213** | **calibration_required** …», add a row with
the next unused 2xx number: «| **2xx** | **pack_unacknowledged_gap** (a Band-B certification pack released for
review while a certified term rests on `Unknown`, `Stale` or conflicted data without a gap-acknowledgment block) |
Evidence | 3 | forl-warrant | Part VI §44.7 (R2-agy_1-12; agy proposed 212, which is `no_claim_in_domain`) |». Then
put that number in Part VI §44.7, replacing «no number is used here until it is registered».

After registration, the 09 step applies: in Part VI §44.7 replace «no number is used here until it is registered» with the registered number. See C11 on the 2xx collision with N-7.

#### N-25 · V_VII:FU-06

**FU-06 · `12_partIX.md` §60.9 settlement table · agy-03 (Part V §34.7).** After «| §25.4, §34.3 | 702 | (same-tick
conflict) | **702** subcase `same_tick_conflict` | 2 | a typed subcase naming the winning move; no new code (sweep
R1) |», add «| Part V §34.7 (R2) | 702 | (move batch over cap) | **702** subcase `move_batch_over_cap` | 2 | a
typed subcase; the batch is refused whole and the seat re-plans; no new code (R2-agy_1-03) |».

#### N-26 · V_VII:FU-07

**FU-07 · `15_appendices.md` F.7 · agy-13.** Replace the header «| c_true | n = 300, c = 21 | n = 200, c = 14 |» with
«| c_true | n = 300, c = 21 | n = 200, c = 12 |». Replace the second column (exact binomial, recomputed) with
0.992 / 0.796 / 0.576 / 0.351 / 0.182 / 0.032 for c_true = 0.97 / 0.95 / 0.94 / 0.93 / 0.92 / 0.90. Part VI §45.4 and
G-WAR-04 use 200/≤ 12, and 200/14 gives 0.093 at c_true = 0.90, so it does not reject a 0.90 approver at 95%.

#### N-27 · V_VII:FU-09

**FU-09 · `12_partIX.md` §63.3 · agy-22.**
- Replace the Rust block, from «pub struct HumanAuthorityToken { id: TokenId, human: HumanId, site: SiteUid, class:
  DecisionClassId,» through «pub struct GymApproval { season: SeasonId, seat: SeatId, card: CardId } // no
  From/Into to AuthorityProof (compile_fail)», with the sentence «The authority types (`HumanAuthorityToken`,
  `ApproverSessionCert`, `DelegationGrant`, `Ratification`, `GymApproval`, `AuthorityProof`) have one home, Part VI
  §44.3 (R2-agy_1-22).»
- After the CD5 bullet, add Part VI §44.9's «| Zone | Holds | Reaches |» table verbatim. Part VI §44.9 then replaces
  its table with a pointer to §63.3.

Anchor status: «pub struct GymApproval { season: SeasonId, seat: SeatId, card: CardId } // no From/Into to AuthorityProof (compile_fail)» matches only after whitespace normalization (spacing differs in 12). The 09 step is deferred until §63.3 carries the table: Part VI §44.9 then replaces «| Zone | Holds | Reaches |» and its rows with «Zone table: single home Part IX §63.3.»

#### N-28 · V_VII:FU-12 (F.3 part)

**FU-12 · agy-25 with cod-06.**
- **`15_appendices.md` F.3.** Keep the formulas and the known-answer check, and cut the prose to a pointer to §37.
  Replace the random-horizon paragraph «Draw H from the sealed key, … P(H ≥ k) = γ^{k−1}. The mark-free score is
  Σ_{k=1}^{H} cash_k.» with the cod-06 convention: «P(H > t) = γ^t for t ≥ 0, from a sealed stream independent of
  the continuation. r_t is the truth-book cash in (tΔ, (t+1)Δ], discounted to tΔ. Score = Σ_{t<H} r_t, with no
  terminal mark. E = Σ_t γ^t·E[r_t]. A one-period-end $100 fixture yields $100·γ ($99.34 at r = 8%, monthly).»

The 05 §21.11 and 07 §32.5 parts are applied (05 with `V^π_ref`, C6).

#### N-29 · V_VII:FU-13

**FU-13 · `gen_partXI/beads_a.txt` (`@ cli … id=101`), then `14_partXI.md` BD-101 · agy-28.** Replace «T `forl-cli`
M0: robot mode, §60.9 exit codes, `forl doctor`, `forl assure public`» with «T `forl-cli` M0: robot mode, §60.9 exit
codes, `forl doctor`, `forl assure public`, `forl ingest run` (Admin rows in `verbs.toml`, `phase = "M0"`,
`cli_path` declared; INV-SG-1 from M0, §41.4)».

#### N-30 … N-36 · V_VII:FU-14 … FU-20 → `15_appendices.md` Appendix J

**FU-14..FU-20 · `15_appendices.md` Appendix J · cod-14, -15, -16, -17, -19, -20, -21.** Apply the `+` lines of each
diff in `R2_cod_1.md` verbatim, after the anchor check. Every `-` block occurs exactly once in `15_appendices.md`,
and every number was recomputed; see the statistics section. Four amendments keep depth that the diffs would
otherwise drop:
- **cod-14 (J.8).** Keep «(meta PQ-1)» on the compute basis. In the turnaround row, keep the stated figures as
  conditional instead of plain [U]: «300–2,000 per pair as stated (exposure basis [U]) | 3–20 (10–66.7) if these are
  executed years [U] | 0.6–4B [U]».
- **cod-17 (J.5).** After the new paragraph, keep: «A gym built only for hourly control would miss about 75% of
  midpoint capturable value (74.85%), and one built only for monthly LP about 60% (59.45%). Any single-clock first
  step is a wedge, not the product.»
- **cod-19 (J.6).** Keep the sentence «Spine §3 states both bands: vendor claims at $0.25–0.50/bbl, and a resolution
  target of $0.1–0.3/bbl (C131).»
- **cod-21 (J.9).** Keep «The franchise is the asset, which is why IW-30's customer state machine exists (§29).»

One item per diff, in order:
- N-30 FU-14: R2-cod_1-14 (J.8, executed branch-years), `R2_cod_1.md` L299–327;
- N-31 FU-15: R2-cod_1-15 (pool coverage), L328–358;
- N-32 FU-16: R2-cod_1-16 (RVO and gasoline calendars), L359–389;
- N-33 FU-17: R2-cod_1-17 (J.5 decision-clock sensitivity), L390–406;
- N-34 FU-18: R2-cod_1-19 (resolution target, dev and flagship), L423–437;
- N-35 FU-19: R2-cod_1-20 (J.7 turnaround and energy inputs), L438–453;
- N-36 FU-20: R2-cod_1-21 (S30/R200 inventory units), L454–486.

For each, the anchor is that section's `-` block and the replacement is its `+` block, with the four amendments above.
N-10 (0_VIII:#25) also rewrites the App. J pool table. Apply N-10 and N-31 together, because both touch J's pool coverage.

#### N-37 · V_VII:FU-21 → `13_partX.md` §66

**FU-21 · `13_partX.md` §66 · new and amended gates.**
- **§66.9.** Add rows in its column format:
  - «| G-GYM-10 | §35.9 | M1 | K | Handoff round-trip liveness: §43.6's card runs end to end in the gym (batch, `HandoffResolved` wake, reply, effect) with no blocking wait; a seeded blocking-wait seat is caught | M1 gym exit blocked | forl-gym |»
  - «| G-SG-08 | §42.9 | M1 | K | `crn_pair --diff` finds the planted first diverging wake, the differing moves and passport deltas; the period curve sums bitwise to the score difference; confirmation-lane battery ids refuse 314 | verb disabled | forl-surface, forl-arena |»
  - «| G-DATA-CADENCE-01 | §49.8 | M0 | I | Holiday-shifted release not `Delayed`; a miss past `grace_window` sets `Delayed` and tags dependants `Stale` within one tick; a transient 5xx changes nothing; a `Gone` row publishes its degradation set | no M0 exit | forl-ingest, forl-src |»
- **§66.4 G-SG-01.** Append the cold-start arm, as in FU-03.
- **§66.4 G-GYM-03.** Replace «paired, seed-clustered mean_s[Score_f − Score_BL-LP] < −m_f at the `StudyDecl`'s α and
  power» with «the seed-clustered one-sided upper bound of mean(Score_f − Score_BL-LP) at the effective α is < −m_f,
  with prospective power at δ_f < −m_f (§36.6); hard-verdict catches need an accepted honest control; FOIL-7 uses
  §37.8».
- **§66.3 G-DATA-RIGHTS-01.** Change «§49.8 (a)–(g)» to «§49.8 (a)–(h)» and append «; PP consumer-tag consistency
  with §52.6 (h)».
- **§66.3 G-DATA-GUARD-01.** Change «(including ≥ 5 differencing pairs for GRD-PUB-03)» to «(including ≥ 5
  differencing pairs and ≥ 3 multi-way sets for GRD-PUB-03, plus a 10-case corroboration arm, §52.5)».
- **§66.3 G-M0-FIDELITY.** Append «3b uses the pinned default partitions of §49.8; the gate cannot pass while any
  M0-core family lacks a 3b score».
- **INV-SG-7.** INV-SG-1..6 have no §66 rows, so INV-SG-7 needs none. Add beads for G-GYM-10, G-SG-08 and
  G-DATA-CADENCE-01 in `gen_partXI`.

Anchor note: «paired, seed-clustered mean_s[Score_f − Score_BL-LP] < −m_f at the `StudyDecl`'s α and power» occurs **twice** in `13_partX.md`, in the §66.4 G-GYM-03 row and in the §64 G-VV-RGX-01 row. Apply the replacement to both rows, so the foil rule matches Part V §36.6 everywhere. The §66.9 rows register G-GYM-10, G-SG-08 and G-DATA-CADENCE-01, which 08, 09 and 10 already cite.

### From the lead rulings and this sweep's global pass

**N-38 · LR-5 record (LQ-R2G-3) · `13_partX.md` §69 OPEN-OWN-04 and `15_appendices.md` App. E DR-08.**
- At «| OPEN-OWN-04 | OPEN-OWN-U12 | Licences: Tier B, Tier C, licensed standards (API MPMS 11.1, API 581, ASTM D2270/D4737), redistribution of derived parameters |»
  replace the third cell with «Licences: Tier B, Tier C, licensed standards (API MPMS 11.1, API 581, ASTM D2270/D4737),
  redistribution of derived parameters; sub-question (LQ-R2G-3, lead-ruled fail-closed): are EIA's own-survey retail
  series (`SRC:EIA-17`; EIA-878, EIA-888; no third-party values) Tier A? Proposed default: a series whose API v2
  metadata names no third-party source → Tier A. Until ruled, F7r stays Internal under FE-09 (§52.4)».
- At «| DR-08 | Redistributing EIA-derived parameters | OPEN | Parameters internal only (Tier C); public MX1 claims from Tier-A inputs only (FE-09) |»
  append to the fourth cell «; F7r (`SRC:EIA-17`) is Internal at M0–M1 (LQ-R2G-3), and its own-survey Tier A question is
  routed to OPEN-OWN-04».

**N-39 · LR-4 record (LQ-R2G-2) · `13_partX.md` §66 G-WAR-04.** At «B4's 29/0 is retired (it passes a 0.95-catch approver with P = 0.226)» append «. Shadow-replay salts (§45.4)
are a separate diagnostic stream and never count toward this gate (LQ-R2G-2, lead-ruled)».

**N-40 · GP-10 counterpart · `13_partX.md` §65 (power list).** Replace «.80/.05, and about 1.33–3.22 at .90/.01 (× (3.8574/2.8016)² = 1.896, assumed σ).» with «.80/.05, and about 1.30–3.26 at .90/.01 (unrounded 0.688–1.720 × (3.8574/2.8016)² = 1.896, assumed σ; FE-25 as corrected in R2).»

**N-41 · GP-10 counterpart · `15_appendices.md` (three anchors).**
- Replace «| 25 | MED | Power | Blending 0.7–1.7 (dev) and 1.33–3.22 (flagship) refinery-years | §38; F.6 |» with
  «| 25 | MED | Power | Blending 0.7–1.7 (dev) and 1.30–3.26 (flagship) refinery-years | §38; F.6 |».
- Replace «0.7–1.7 refinery-years with ×2–5 autocorrelation at dev, 1.33–3.22 at flagship;» with
  «0.7–1.7 refinery-years with ×2–5 autocorrelation at dev, 1.30–3.26 at flagship (FE-25 as corrected in R2);».
- Replace «| Blending and giveaway | 0.7–1.7 (flagship 1.33–3.22) |» with «| Blending and giveaway | 0.7–1.7 (flagship 1.30–3.26) |».

**N-42 · GP-10 counterpart · `gen_partXI/beads_b.txt` (BD-178), then regenerate `14_partXI.md`.** Replace «≈ 1.33–3.22 at .90/.01 (≈ 1.90× sample size;» with «≈ 1.30–3.26 at .90/.01 (≈ 1.896× sample size;».

**N-43 · GP-11 counterpart · `13_partX.md` §66.4 G-SG-01.** Replace «a fresh agent with only `robot-docs` completes 20 tasks» with «a fresh agent with only `robot_docs` completes 20 tasks» (the §41.5 tool name; FU-03/FU-21's cold-start arm
already writes `robot_docs`).

**N-44 · New-ID consistency (UA-FORL-28..30) · `12_partIX.md` §59.5 and `15_appendices.md` App. G.** With N-8's rows:
- In 12, replace «- **UA-FORL-20..27** (§56): bound to FD-03, FD-05 and FD-06 above;» with «- **UA-FORL-20..30** (§56.1):
  UA-FORL-20..27 bound to FD-03, FD-05 and FD-06 above; UA-FORL-28..30 (R2: RECONV receipt, FS seed-v1 card
  contribution under PK-10, pair-parameter profile) are routed here, with their FD binding set by the §59 owner;».
- In 15, replace «**§56.1 is the single home of UA-FORL-20..27, and §59.5 routes them.**» with
  «**§56.1 is the single home of UA-FORL-20..30, and §59.5 routes them.**».


## 5. Lead questions

**LQ-S1 · V_VII:FU-22, `gen_appendixI/gen_appendix_i.py`.** The generator for Appendix I is outside both sweepers'
scopes (this brief allows 01–11 part files only; the 12–15 integrator owns 12–15 and `gen_partXI/`). Without the
FU-22 patch, a regeneration would revert the hand-edited Appendix I in `10_partVII_appI.md`, and G-DATA-RIGHTS-01
(a)/(h) would then fail. **Fail-closed default:** do not regenerate Appendix I. `10_partVII_appI.md` stays
authoritative and the generator is left as it is. The G-DATA-RIGHTS-01 (h) CI check waits until someone the lead
names applies FU-22 (verbatim text below). `assemble.py` only moves Appendix I and does not regenerate it, so
assembly is unaffected.

FU-22 as written (verbatim):

**FU-22 · `gen_appendixI/gen_appendix_i.py` · agy-15.** Without this change a regeneration reverts the Appendix I
hand edits, and G-DATA-RIGHTS-01 (a)/(h) would then fail.
- After «put(rng("EIA", 1, 30), "A", "RA", "at,k")», add «put(["EIA-02"], "A", "RA", "at")   # bulk PET.zip needs no
  key».
- After «put(["FED-02"], "A", "RA", "at")», add «put(["FED-03", "FED-04"], "A", "RA", "at")   # fetched via PUDL
  (CC-BY-4.0, check)».
- Change these `con()` lines:
  - «con(["EIA-04", "EIA-05"], "AC HC")» → «con(["EIA-04"], "AC HC PP")» plus «con(["EIA-05"], "AC HC")»;
  - «con(["EPA-01", "EPA-02", "EPA-03", "EPA-27", "EPA-32"], "XW")» → split so that EPA-01 is «"XW PP"»;
  - «con(["EPA-11"], "XW EM AC")» → «"XW EM AC PP"»;
  - «con(["EPA-24"], "GZ CT")» → «"GZ CT PP"»;
  - «con(["ST-01"], "HC FL PP")» → «"HC FL"»;
  - «con(["ST-02"], "HC CT PP")» → «"HC CT"»;
  - «con(["ST-17"], "RL HC PP")» → «"RL HC"»;
  - «con(["ST-21"], "RL PP FL")» → «"RL FL"»;
  - «con(["ST-25"], "RL HC FL PP")» → «"RL HC FL"»;
  - «con(["CA-23", "CA-24", "CA-40"], "XW EM")» → «"XW EM PP"»;
  - «con(["CA-25", "CA-36", "CA-41"], "GZ CT")» → split so that CA-25 and CA-41 are «"GZ CT PP"»;
  - «con(["GEO-07", "GEO-09"], "GS RL FL")» → split so that GEO-09 is «"GS RL FL PP"».
- Add the G-DATA-RIGHTS-01 (h) check to the generator's CI.

## 6. Assemble output

`cd planning/plan_parts && python3 assemble.py --check-only`, run after the last edit:

```
01_part0_partI.md: 763 lines, 1 notes block(s)
02_partII.md: 1169 lines, 1 notes block(s)
03_partIII_a.md: 1198 lines, 1 notes block(s)
04_partIII_b.md: 1102 lines, 1 notes block(s)
05_partIII_c.md: 1241 lines, 1 notes block(s)
06_partIII_d.md: 1142 lines, 1 notes block(s)
07_partIV.md: 1408 lines, 1 notes block(s)
08_partV.md: 1741 lines, 1 notes block(s)
09_partVI.md: 1583 lines, 1 notes block(s)
10_partVII_appI.md: 2082 lines, 1 notes block(s)
11_partVIII.md: 674 lines, 1 notes block(s)
12_partIX.md: 1421 lines, 1 notes block(s)
13_partX.md: 1084 lines, 1 notes block(s)
14_partXI.md: 1350 lines, 1 notes block(s)
15_appendices.md: 1231 lines, 1 notes block(s)
appendix I: moved (374 lines) before Appendix J
renames: Docket→Gazette on 0 lines (10 lines kept for review); RightsSet→RightsLabel ×0
sections found 72; missing []; duplicates []; out-of-order []
appendices ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L']; missing []
parts ['# PART 0', '# PART I', '# PART II', '# PART III', '# PART IV', '# PART V', '# PART VI', '# PART VII', '# PART VIII', '# PART IX', '# PART X', '# PART XI']
total lines 19203, bytes 1825325
```

It reports 72 sections with none missing, duplicated or out of order, and appendices A–L.
