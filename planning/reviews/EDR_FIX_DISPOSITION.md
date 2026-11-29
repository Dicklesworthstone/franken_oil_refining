# EDR residual-fix disposition (F-01..F-17 from `EDR_CONFIRM_agy.md`)

Date: 2026-11-28. Brief: `planning/reviews/FIX_BRIEF_EDR_CONFIRM.md`. Review: `planning/reviews/EDR_CONFIRM_agy.md`.

I checked every finding against the current text before editing it. All 17 quotations matched the plan as it stood,
with one location slip: BD-215's source is `gen_partXI/beads_c.txt`, not `beads_b.txt`. No finding was wrong, so none
was skipped.

- **Totals:** 11 applied, 6 adapted, 0 skipped.
- **Edits:** 139 exact-match replacements, each asserting its occurrence count, made by
  `scratchpad/edrfix/apply_edrfix.py` (134) and `apply_edrfix2.py`/`apply_edrfix3.py` (5).
- **Part 14:** regenerated with `python3 gen_partXI/gen.py 14_partXI.md`.
- **Backups:** every file went to `plan_parts/.bak_pre_dref/<file>.pre_EDRfix` with `cp -n` before its first edit. The
  four generator sources are saved as `gen_partXI_<file>.pre_EDRfix`.
- **Not touched:** no file was deleted, and git was not used. `PLAN_SPINE.md`, `check_*.py` and `assemble.py` are
  unchanged. DRAFTER NOTES blocks are left as they were, since they are not plan text.

**Recomputations.** All numbers were recomputed with python3 and scipy (`scratchpad/edrfix/recompute.py`, output in
`recompute.out`), and every printed figure matches:

- the hindcast designs for n = 5..9;
- G-GYM-05 at R = 400, 1,000 and 1,200;
- FOIL-7 at 30 and 41 seeds;
- the calibration TOST at ±8 and ±5 points;
- G-SP-07;
- IF97 p·v.

## Dispositions

| ID | Verdict | Files and sections | What changed; recomputed numbers |
|---|---|---|---|
| F-01 | applied | `13_partX.md` §66.6 G-M4-CALIB-CLAIM; `gen_partXI/beads_c.txt` BD-287 → `14_partXI.md` §72.7 | The interval is computed under a declared `SamplingModel`: a cluster bootstrap over quarters or a cluster-level confidence sequence (FE-36, §10.6). The design effect n_eff = n / (1 + (m̄ − 1) ρ̂) is now a planning sizing diagnostic only and never enters the interval. Readouts print the *planning* n_eff. Reviewer's text, plus the `EDR F-01` cite. |
| F-02 | adapted (lead ruling 1) | `02_partII.md` §10.6; `09_partVI.md` §45.2 step 3, §45.3 qualification bullet, §45.10 intro and Rust block | **Home.** §10.6 is the single home, as the lead ruled; the reviewer had proposed §45.10. **§10.6.** It now holds one merged sketch: `CalibrationQualification` with the 7 shared fields under one type set (`CalibFunctional`, `RiskStratum`, `Margin { functional, tolerance }`, `ErrorContract`, `SupportSpec`, `SamplingModel`, `ConfidenceSetMethod`), plus `CalibrationMonitor { monitor, eprocess, alpha, alarm_at, law }`, which keeps every field either version had. **§45.10.** Its struct pair is replaced by a comment citing §10.6. Its intro now says the two types live in §10.6 while §45.10 keeps the promotion-step-3 usage. **Citations.** §45.2 and §45.3 now cite "§10.6; design §45.10". **Numbers.** The default margin is ±8 points by 90% CP TOST. At n = 300 P(pass) is 0.9172 for a calibrated forecaster, with edges of 0.0395 (0.72) and 0.0493 (0.88). At ±5 points, n = 750 gives 0.9145 and n = 300 gives 0.3848. All match the existing text. |
| F-03 | adapted | `12_partIX.md` §57.1 verdict row; `gen_partXI/beads_a.txt` BD-054 → `14_partXI.md`; `15_appendices.md` App. A.2 `StreamState`, App. C.1 DR-01 | Element amounts, including other/ash in µg, are the conserved columns. Defined-species amounts are exact balance columns that change only through Δn = Nξ with A·N = 0 (§13.3, §14.13; FE-35). This follows the reviewer's text with one difference: §57.1's row label "Conserved ledgers" is kept, per the keep-labels convention. The other/ash µg unit was confirmed against §13 (`03_partIII_a.md` L16, L45). |
| F-04 | applied (lead ruling 2) | `06_partIII_d.md` §24.7 (4), §24.11, §24.12, §27.5 | `EquivalenceReport` → `EquivalenceClassReport`, 7 occurrences. 0 remain anywhere in 01–15 or the generator sources. |
| F-05 | adapted (lead ruling 3) | `10_partVII_appI.md` §52.3 (HC table, Waves, G-M1-HINDCAST-W1, KILL-M1-ARCH, G-M2PUB-HINDCAST), §51.7 gates table; `13_partX.md` §66.4 row, §67.2 KILL-M1-ARCH; `06_partIII_d.md` §24.8 kill text, §24.11 table; `gen_partXI/beads_b.txt` BD-313, BD-193; `gen_partXI/tmpl.md` M1 exit gates and kills → `14_partXI.md` | **Outcome: redesigned, no exception.** The declared hindcast families (HC-01..28) can supply the needed n, so §66.1's rule is met by the smallest passing design. **Design.** ≥ 6 of 7 scored shocks in band. P(pass) is 0.8503 at p_good = 0.90, 0.5767 at 0.80 and 0.0625 at p_bad = 0.50. The old ≥ 4/5 gave 0.9185 / 0.1875. No cutoff at n = 5 or 6 meets both bounds: 5/5 gives 0.5905 / 0.0312, 5/6 gives 0.8857 / 0.1094 and 6/6 gives 0.5314 / 0.0156. **Membership.** Two Wave-2 events move into Wave 1: HC-02 (Katrina–Rita, trails FED-31, EIA-03, FED-32) and HC-20 (Colonial ransomware, trail EIA-03). Their trails are already Wave-1 inputs, so no bead edge changes. Wave 1 now has 7 scored shocks and 9 IDs; Wave 2 has 11 IDs; the total is still 20. **Downstream gates.** G-M2PUB-HINDCAST stays at ≥ 14/18, now made of 7 + 11, with 0.9718 / 0.7164 / 0.0154. KILL-M1-ARCH stays at "≥ 2 misses", now out of 7. It fires with P = 0.1497 at 0.90 (was 0.0815) and 0.9375 at 0.50. |
| F-06 | adapted | `12_partIX.md` §60.2 lab-layering note, §60.3 rows, §60.4 M1, M2 and M3 rows | **§60.3 edges added:** calib → `src` (M2 `data-fitness`, A09); observe → `lab`; world → `lab`; gym → `lab`; policy → `calib` (M2 `assurance`, A10); compile → `gym-contract`, `lab`, `calib`; surface → `compile` (M3 feature, A01). **§60.4.** The surface → compile late edge is listed in the M1 row, where `forl-surface` is created, as `matdb → assay` is in M0. The `surface: compile` feature is listed in the M3 row, and `calib: data-fitness` reads `forl-src` in M2. This placement is the adaptation: the reviewer had put both in M3, against the table's convention. **§60.2.** The consumer sentence now names observe and world. **Audit (python3) of the 71 rows:** 0 layer violations, 0 K-tier upward edges, 0 cycles. |
| F-07 | applied | `15_appendices.md` App. A.2 Licence classes | `TierCInternalCalibrationOnly` is an output restriction: never packed or redistributed. Internal fits need an affirmative `UseGrant` with `Fit` (FE-37, §49.3). |
| F-08 | applied | `15_appendices.md` App. A.2 Requirement | `ViolatedForced` needs an `Unavoidable` `AvoidabilityWitness`. A current infeasibility certificate alone gives only `ForcedAtCurrentState` (FE-40, §37.7, FX-EDR-13). The DR-X3-8 cite is kept. |
| F-09 | applied | `15_appendices.md` App. E.2 F8; App. A.2 Pool types | FE-34 amendment notes as the reviewer wrote them: exposure stays in `OwnerValue` within the mandate, and pool types label `AttributionColumns`. The F8 row now cites §37.8, J.3 and J.6; J.3 exists. |
| F-10 | applied | `10_partVII_appI.md` §51.8 failure modes | The WIP budget is ≤ 15% of active allocation (agent-hours and compute over a rolling 7-day window) on work ≥ 2 phases ahead (FE-41, §70.2 rule 2). |
| F-11 | applied | `07_partIV.md` §31.12; `15_appendices.md` App. F.14 FX-EDR-02, FX-EDR-20; `13_partX.md` §64.5 G-VV-RG5-01 | FX-EDR-06's arms now point to G-ACC-01, the gate that owns §31.12. G-SP-01, which owns §14.13's FE-35 arm, is added to F.14 for FX-EDR-02 and FX-EDR-20. G-VV-RG5-01 now names FX-EDR-02 in its counts-above-2⁵³ planted case. |
| F-12 | applied (lead ruling 4) | `13_partX.md` §66.5 G-GYM-05, §66.4 G-GYM-03; `08_partV.md` §38.8; `gen_partXI/beads_c.txt` BD-215 → `14_partXI.md`; `gen_partXI/tmpl.md` M2 exit row (mirror) | **G-GYM-05 at α = .01:** R = 1,200, ≤ 15 false promotions. CP upper is 0.01918 at 15 and 0.02018 at 16. P(pass) is 0.8455 at .01 and 0.0331 at .02. For comparison, 400 gives 0.4325 / 0.0410 and 1,000 gives 0.7925 / 0.0376. **FOIL-7:** at ε = $8M and 30 seeds (SE 2.9212), P(pass) is 0.8630 (α .05) and 0.6599 (α .01). At 41 seeds (SE 2.4988), it is 0.8093 at α .01. The template's M2 exit row now reads "400 at α = .05 (1,200 at α = .01)". |
| F-13 | adapted | `12_partIX.md` §60.9 phases sentence; Raised-by cells of `reservation_conflict`, `epoch_stale`, `probe_effect_to_live_sink` | **Phases sentence (reviewer's text):** `reservation_conflict` and `epoch_stale` ship at M0 on the CLI path and at M2 on the daemon. `probe_effect_to_live_sink` and `obligation_queue_overflow` ship at M1 on `forl-warrant` and at M2 on the daemon, matching §44.10 INV-WAR-16, -17 and -19. **Raised-by cells (added):** the three rows now name `forl-warrant` with its phase beside `forl-warrantd` (M2), so the table matches the sentence. |
| F-14 | applied (lead ruling 5) | `12_partIX.md` §60.4 M2 row | G-XT-10's gym-lane arm is registered in M2 (BD-367). Its conditional real-lane deployment arm binds a real target package only on the M2-PILOT branch. Every other mirror already said this: §0.8, §45.11, §66.10, tmpl §70.2 rule 12, WP-M2-06/BD-367. |
| F-15 | applied (lead ruling 6) | `15_appendices.md` App. C.5 heading, intro and rows 34/35/36/39; App. D.1 row 14; App. A intro | **App. C.5:** the heading reads FE-01..41, and the severities now match spine §9: FE-34/35/36 CRIT; FE-37/38/39/40 HIGH; FE-41 MED. **App. D.1 IW-23:** CSB is for mechanisms and challenge scenarios only, never a denominator (FE-40); NRC is added as an exposure source (§48.5). **Additional edits:** one intro sentence, and App. A's intro range (FE-01..33 → FE-01..41, ADR-018..028 → ADR-018..029), since the glossary now cites both. |
| F-16 | adapted | `09_partVI.md` §43.9 (2); `13_partX.md` G-WAR-04, G-SEC-01, G-M2PUB-HINDCAST, G-SG-01, G-SP-07 | **Rename:** `ReservationRequest` → `ReserveRequest`, the §44.11 name; 0 remain. **As written:** the honest controls for G-WAR-04 (§45.4) and G-SEC-01 (§44.11 NACK liveness), and the H₀/H₁ labels for G-SP-07 (0.0419 at 0.10, 0.8180 at 0.25). **Adapted:** G-M2PUB-HINDCAST's controls now use §52.3's own wording (a lookahead read refuses with 510; an exaggerated PADD response fails the mechanical control; the historical control stays in its signed band). G-SG-01's planted and honest controls are worded to fit the existing 702 re-read task. |
| F-17 | applied (lead ruling 7) | 01 §0.4, §0.6, §0.8; 02 §10.5, §11.2; 03 §14.13; 04 §19.11; 05 §20.13 (2); 07 §28.5, §29.10, §31.3; 08 §37.7, §37.8; 09 §42.6, §43.5, §44.5, §44.9, §44.11, §45.3, §45.10; 10 §49.3, §49.6, §51.3, §52.4, §52.5; 11 Part VIII intro, §54.2, §54.6, §54.7, §54.9, §55.2, §55.3; 12 §57.4, §59.6, §60.2, §60.9; 13 §64.7, §64.10, §66.4; 15 App. A.2, F.7, F.14; tmpl §70.6; beads_a; beads_b | **Stale notes:** the six the reviewer named, plus three of the same kind: 07 `regime_law_not_embeddable`, 02 §10.5's "proposed" key, and 10's "doc comment is a follow-up". Each now points to the § that holds the text, for example "804 subcase in §60.9", "§66.9's G-PS-04" and "§60.3 lists 75 crates". **Group IDs:** all 64 body hits of `EDR-A`..`EDR-F` are gone, replaced by neutral wording or the owning §; "lead ruling on EDR-x's question" became "lead ruling at EDR close". `EDR <finding id>` and `EDR-n` brief-item citations are kept. **IF97:** p·v = 611.657 × 1.00021e−3 = 0.6117854 → **0.611785 J/kg**, with the first person removed. A clause was added: it agrees with IF97's 0.611783 within the rounding of v, ±3.06 × 10⁻⁶ J/kg. |

## Check outputs

1. `python3 gen_partXI/gen.py 14_partXI.md && python3 check_beads.py && python3 check_gates.py && python3 assemble.py --check-only` (from `planning/plan_parts`), **exit 0**:

```
beads 377 edges 1206 wps 52 chain 52 roots 18
beads 377 edges 1206 by_phase {'WK0': 42, 'M0': 84, 'M1': 145, 'M2': 25, 'M2-PILOT': 9, 'M2-PUBLIC': 8, 'M3': 25, 'M4': 21, 'M5': 11, 'M6': 7}
dups [] unknown_deps [] cycles 0 weak_acceptance []
deps_on_later_phase 0 []
register gates 240 {...}; aliases 30; index ids 236; beads 377; gate= keys 300
missing_producer 0 []   late_or_absent_producer 0 []   alias_and_canonical 0 []   ghost_index_ids 0 []
gate_key_not_in_index 0 []   warning_unphased_rows 0 []   warning_gate_not_named_in_producer_row 0 of 300 keys []
kills 41; decider keys 41; warning_kill_* all 0
warning_gate_row_without_liveness 55 of 300 keys   (56 before this fix)
promoted_failures False
sections found 72; missing []; duplicates []; out-of-order []
appendices ['A'..'L']; missing []
total lines 25864, bytes 2778833   (25840 / 2772933 before)
```

2. `python3 …/scratchpad/check_edr_coverage.py . ../reviews`, **exit 0**:

```
findings+tracks 105, fixtures 20, track gates 12; missing from plan: 0 []
```

   Per-ID citation counts against the pre-fix run: no ID fell. GA-03 went from 11 to 12, FX-EDR-02 from 26 to 27, and
   FX-EDR-13 from 8 to 9.

3. **Final grep** (`scratchpad/edrfix/final_grep.py`) for each finding's old text across 01–15 and the generator
   sources, with DRAFTER NOTES excluded. Only intentional or unrelated matches survive:

   - F-03: 01 §0.5 L511 and 03 §13.10 L1093 quote "defined species are conserved" as the *rejected* wording, and
     BD-054's "defined species in µmol" now sits under "balanced columns".
   - F-05: 10 §52.3 and 13 §66.4 cite the old ≥ 4/5 as the *earlier* design. The "≥ 2 of 5 seeded regions" matches in
     07 §28 and BD-264 belong to G-MKT-04 and are unrelated.
   - F-02: `pub struct CalibrationQualification` and `pub struct CalibrationMonitor` each occur exactly once, in §10.6.
   - Every other finding (F-01, F-04, F-06..F-16) has 0 body matches. F-17 has 0 body matches for `EDR-[A-F]` and the
     stale follow-up notes; 5 matches remain inside DRAFTER NOTES, kept by design.

   Headings: 0 dropped. Every file keeps its heading count; the one heading changed is App. C.5's, as ruled.

## Lead questions

1. **F-05 event choice.** Please confirm HC-02 (Katrina–Rita) and HC-20 (Colonial ransomware) as the two Wave-1
   additions. Alternatives whose trails are already Wave-1 inputs are HC-03 and HC-18. The redesign also raises
   KILL-M1-ARCH's false-kill rate at p_good = 0.90 from 0.081 to 0.150. Should the kill be decoupled to ≥ 3 of 7
   misses? That would fire 0.026 at 0.90, 0.148 at 0.80 and 0.773 at 0.50.
2. **F-02 redundant fields.** `CalibrationMonitor` keeps both `monitor: Monitor` and `eprocess: EProcessRef`, and both
   `alpha` and `alarm_at` (= 1/alpha), because the ruling said to keep every field. Should the redundant pairs be
   collapsed?
3. **F-16 G-SG-01 honest control.** The control ("a scripted reference client using only `robot_docs` passes
   ≥ 36/40") is new design content with no counterpart in G-SG-01's home row (§41, `09_partVI.md` L435). Mirror it
   there, or keep it §66-only?
