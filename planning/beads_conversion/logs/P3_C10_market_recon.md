# P3 polish: C10_market_recon

Round P3, slice C10_market_recon (41 refs from `slices_p3.json`: forl-recon, forl-market, forl-calib-market and the
M2-PILOT beads). Focus: the market factor model, `registries/factors.toml` (803) and the pooled-panel unit-root test
are consistent; Tieout reconciliation and G-M1-RECON's OC are consistent; KILL-CVC fires on the point lift; market
calibration is consistent with forl-calib; and the recon beads are the right size. Binding rulings applied:
BRIEF_P1_RULINGS principles 1–8; P1 S4 G09-I2 (KILL-CVC on the point lift), G09-I3 (pooled panel unit-root test),
G09-I5 (IMP-1 hook as a run-time input), G09-I6 (factors.toml erratum), G09-I7 (computed OCs), G09-I8 (BD-307 labels and
test placement); G08-I14 (G-MKT-01 harness in forl-vv); P2R R3-1 and R3-2; the P2R lead decisions. Descriptions are in
`desc_P3/<ref>.md` (including the new `BD-176.4.md` and `BD-307.1.md`). Private helpers (`c10_*.py`) are in the session
scratchpad. Every br write used `--if-unchanged`; two conflicts came from this slice's own edge and title writes, and
the live text was diffed against the draft before the token was refreshed.

## Focus findings

1. **Factor model, factors.toml and the unit-root arm (BD-133.x, BD-135, BD-137, WP-M1-06).** Refusals 801–804 and
   803's `incidence_basis_conflict` subcase are consistent across the slice. §28.10 now names `registries/factors.toml`
   (G09-I6 erratum applied), so BD-133.2's "the lead confirmed the name" was replaced with the plan citation. The
   G09-I3 reading had a gap. §66.4 says "the unit-root test on the generated-crack ensemble". If the series were the
   $/bbl crack levels of (28.11), an honest kernel would fail, because a dollar crack scales with the crude level and
   inherits ξ (FACT, B6 T1: the $3-2-1 crack's ADF t = −1.03). §28.6's 0.1/2.0/11.6% figures are regime-OU, that is
   log-ratio, paths. Binding reading (principles 1 and 8): the arm runs on ln(P_product/P_anchor). The `StudyDecl`
   declares the panel before the run: N independent paths on distinct market-axis `WorldIndex` keys, T, the test
   family, deterministic terms, lag rule and critical-value source, and P(pass) at p_good and p_bad. Anything missing
   refuses 715.
   - Computed OC for the Guidance binomial-count test (exact binomial). At N = 100, it rejects iff ≥ 5 per-path 1% ADF
     rejections: P(pass | random walk) = 0.0034 (0.051 if the per-path size were 0.02), and P(pass | honest at power
     0.884) ≈ 1.000. At N = 200 (threshold 7), a per-path size of 0.02 gives 0.109 > 0.10, so N is declared, not
     maximised.
   - The moment arms' "within MC error (declared z)" also needed a family-wise reading. P(all K cells pass | honest) =
     (2Φ(z) − 1)^K, which is 0.763 at z = 3 and K = 100 and so fails §66.1's 0.80. K and z are now declared together.
     Šidák z_K = 3.08, 3.28 and 3.47 at K = 50, 100 and 200; at n = 10⁵ a 0.02-sd bias passes with P ≤ 0.012.
2. **Market calibration vs forl-calib (BD-135, BD-136).** BD-135 never said which `EvidenceClass` its fits carry.
   §8.1: "A model or kernel output → `ModelledUncalibrated`; `ModelledCalibrated` only through a calibration record
   (§10.6)". BD-135 now labels fits, paths and the predictive-ADF record `ModelledUncalibrated`, with `Elicited` for
   tilts and sparse factors. Only forl-calib's `CalibrationVerifier` admits `ModelledCalibrated`, through 206
   `calibration_not_positively_qualified`. BD-135 uses forl-calib's CRPS, WQS and coverage kernels and never
   re-implements them (§60.3 deps `market, calib`). The predictive ADF gets a computed OC: one family passes with 0.90
   at p_good, and K families all required pass with 0.9^K (0.729 at K = 3). For K ≥ 3 a family-wise rule is declared,
   or the run refuses 715. BD-136 counts hits with forl-calib's coverage kernel and decides BET-07 and KILL-MKT-01 on the
   point coverage, as G09-I2 does for KILL-CVC.
3. **Tieout and G-M1-RECON's OC (BD-177).** The §66.4 OC (n = 200, 170–190 hits; KILL outside [160, 194]) is a
   binomial count over n = replicates. BD-177's statistic pooled "replicates × quantities", whose indicators are
   correlated within a replicate, so the computed OC did not apply to it. Binding reading: the predicate counts one
   coverage indicator per replicate for a declared focal quantity, and other quantities are diagnostics. A pooled
   denominator needs a declared replicate-clustered OC, or the run refuses 715. Other changes:
   - The power arm has its own computed OC: at n_power = 200 and ≥ 170 detections, P(pass) is 0.990 at 0.90, 0.549 at
     0.85 and 0.043 at 0.80.
   - The kill is decided on the point count: Fired iff hits ≤ 159 or ≥ 195.
   - Replicate generation runs through forl-world in the e2e script, never inside the forl-recon test target
     (INV-OWN-02). Intervals are committed before the sealed truth is opened.
4. **KILL-CVC on the point lift.** BD-192 and BD-213 (C11) already decide it on the point lift (G09-I2). The seam
   inside this slice was missing: §67.3 says "**KILL-CVC → M2-PILOT** carries crude valuation. Without a pilot
   (OPEN-OWN-03 default), CVC stays a labelled card", but no M2-PILOT bead mentioned it.
   - BD-232 now reads BD-192's KILL-CVC record at each registration, citing the point-lift rule without re-deriving it.
     On Fired it registers crude valuation (CVC `P*` on the site's own assays, §15.10) as a candidate finding class. It
     never back-fills.
   - BD-235's exit record carries a cascade row with four dispositions. WP-M2-03 states both.
5. **Granularity of the recon beads.**
   - BD-176.2 held the estimator and the whole statistical layer (well over one session). Split: the new BD-176.4 holds
     the global test on df = rank(V), measurement test and GLR, raw-bias MDB and MDL, commit gate 210, and the 205 VOI.
     Every requirement, golden value and test moved; none was dropped.
   - BD-307 mixed three crates. The new BD-307.1 holds G-REG-02 in forl-rulebook (same command as G09-I8), so it runs
     once BD-139 closes.
   - BD-181's and BD-307's tests were placed by crate. forl-recon tests read recorded branch tables and never link
     forl-arena (INV-OWN-02). The FX-EDR-13 arm runs in forl-gym, the crate whose code it exercises (G09-I8 principle),
     with a new edge BD-307 → BD-162.

## Changed beads

| Ref | br id | Change | Class |
|---|---|---|---|
| BD-137 | forl-g-mkt02-tqgk | Unit-root arm on log crack ratios (binding reading); panel parameters declared or 715; computed OC for the Guidance binomial-count test; family-wise K and z with P(all pass) ≥ 0.80; `KernelAdmission` and `admit_kernel` (601 `gate_run_scope_mismatch` on battery load); BD-173 named as consumer; 7 new tests; `study` log fields; label `log:study`; br priority P1 → P0 (C06 request) | substantive |
| BD-173 | forl-g-mkt01-5ypl | Edge → BD-137 (G-MKT-02 Fail → "no battery on that kernel"; brings BD-135's calibration); MX1 arm only on an admitted `KernelId`, else Pending and 601; absent or Pending KILL-MKT-01 keeps `mx1_board_admitted` false; 2 tests | structural |
| BD-135 | forl-calmkt-2n70 | `ModelledUncalibrated` outputs (§8.1); `ModelledCalibrated` only via forl-calib's `CalibrationVerifier`; scoring from forl-calib, no fork; predictive-ADF OC (0.9^K) with a family-wise rule for K ≥ 3, declared or 715; 206 and 715 rows; 4 tests; br priority P1 → P0 (C06 request) | substantive |
| BD-136 | forl-bet07-6ad3 | Verdict and KILL-MKT-01 decided on point coverage, interval printed; hits from forl-calib's coverage kernel; class stays `ModelledUncalibrated`; 2 tests | substantive |
| BD-177 | forl-g-recon-v21i | One coverage indicator per replicate for a declared focal quantity (the unit of the §66.4 OC); pooled denominator needs a clustered OC or 715; power-arm OC and separate power replicates; kill on point count (159/160/194/195); replicate generation outside the forl-recon target, sealed truth opened after intervals are committed; 4 tests | substantive |
| BD-176.2 | forl-recon-2-ztw5 | Split: keeps operators, conserved rows, incidence covariance, WLS with Crowe classification, bilinear S/H₂ and 114/115/201; statistical layer moved to BD-176.4; retitled; Crowe and offset/drift/calibration tests added | structural |
| BD-176.4 | forl-recon-4-ekb7 | **New** (P0, parent-child WP-M1-09, blocks on BD-176.2, BD-176.1, BD-056, BD-054, BD-046): global test df = rank(V), z and GLR, OPEN-TIE-03, raw-bias MDB 6.86, MDL 699/60.81/73.6, commit gate 210, 205 with contrast and VOI; `cargo test -p forl-recon --test bd_176_4`, `scripts/e2e/bd_176_4_gross_error.sh` | structural |
| BD-176.3 | forl-recon-3-wmwj | Edge → BD-176.4; input line for the `GrossErrorCertificate` | structural |
| BD-176 | forl-recon-n4th | Edge → BD-176.4; four-child chain BD-176.1 → .2 → .4 → .3 → BD-176 in text and acceptance | structural |
| BD-176.1 | forl-recon-1-p76h | C01 request: BD-024's L-7 roster row quoted, §69.7 exits (8/2/5, no `FORL-REF`), tests `lint_l7_exits_69_7` and `lint_l7_roster_row` | substantive |
| BD-181 | forl-blame-rjpj | Binding layering reading: the forl-recon test runs on recorded `BranchTable`s and never links forl-arena, forl-world or forl-truth; replays on forl-arena's dev lane in the e2e script; tests `no_world_in_recon_tests` and `branch_table_digest_bound` | substantive |
| BD-307 | forl-regtie-vlo4 | Split G-REG-02 into BD-307.1 (edge → BD-307.1); FX-EDR-13 arm moved to `cargo test -p forl-gym --test bd_307_fx_edr_13` with edge → BD-162; labels, the plan edge to BD-139 and the G09-I8 placements are unchanged | structural |
| BD-307.1 | forl-regtie-1-z2hc | **New** (P1, parent-child WP-M1-09, blocks on BD-139): G-REG-02 arms, planted defects, honest control, 812 and 510 `rule_edition`, `GateRunRef`; `cargo test -p forl-rulebook --test bd_307_reg02` (G09-I8 command), `scripts/e2e/bd_307_1_reg02.sh`; labels `gate:G-REG-02`, `log:gate` | structural |
| BD-232 | forl-p-fwd-wmrq | KILL-CVC read at each registration (state and digest; absent → Pending); on Fired, crude valuation is a registered candidate finding class (§67.3, §15.10); no back-fill; not a blocking edge; test `kill_cvc_cascade_registration` | substantive |
| BD-235 | forl-p-exit-3ntt | KILL-CVC cascade row citing BD-192's digest (reached via BD-213), with four dispositions, non-blocking when Pending; test `kill_cvc_cascade_row`; unsigned arm carries "CVC stays a labelled card" | substantive |
| WP-M2-03 | forl-wp-m2-03-yeu | §67.3 cascade in shared background, success criterion and both e2e arms | substantive |
| WP-M1-09 | forl-wp-m1-09-8rc | Child lists (BD-176.4, BD-307.1), order and critical path, BD-307 → BD-162, per-crate test placement, KILL-M1-RECON unit | substantive |
| WP-M1-06 | forl-wp-m1-06-6av | Unit-root on log ratios and family-wise moment rule in success criteria; BD-137 → BD-173 consumer; evidence-class line; KILL-MKT-01 on point coverage; C12 request: BD-138 split recorded (BD-138.3 also after BD-139, as in br) | substantive |
| BD-134 | forl-imp1-0w1o | C11 request: `Imp1InputSet` recorded per run; hindcast compiles get their own IMP-1 run at the cutoff on the contemporaneous census, never reusing the present-census verdict; 3 tests (the 510 rejection is asserted by BD-313 on this record, since BD-313 → BD-188.1 → BD-134) | substantive |
| BD-133.2 | forl-market-2-pq71 | "the lead confirmed the name" → §28.10 verbatim since the G09-I6 erratum, §60.7 tree row | marginal |
| BD-270 | forl-mx3l-izmd | C15 request: br priority P3 → P2 (critical path BD-268 → BD-270 → BD-273 → BD-274); C07 request: seat-type homes (BD-140, BD-029; BD-159 runner) | marginal |
| BD-270.1 | forl-mx3l-1-u2pc | C07 request: seat-type homes; br priority P3 → P2 (BD-273, P2, blocks on BD-270.5, whose chain starts here) | marginal |
| BD-270.2 | forl-mx3l-2-5389 | C12 request: BD-217 cited as owning bead of `TradingEffectTags` and INV-CON-03 (crate unchanged); br priority P3 → P2 | marginal |
| BD-270.3 | forl-mx3l-3-z1eb | br priority P3 → P2 (same chain into BD-273) | marginal |
| BD-270.4 | forl-mx3l-4-avkj | br priority P3 → P2 (same chain) | marginal |
| BD-270.5 | forl-mx3l-5-l42i | br priority P3 → P2 (BD-273 blocks on it directly; G7 last child) | marginal |

Edges added: BD-173 → BD-137; BD-176.4 → BD-176.2, BD-176.1, BD-056, BD-054, BD-046 (create); BD-176.3 → BD-176.4;
BD-176 → BD-176.4; BD-307.1 → BD-139 (create); BD-307 → BD-307.1; BD-307 → BD-162. Before each edge, reachability was
checked: none was implied and no reverse path existed. `br dep cycles --json` is empty after every structural change.
The edge BD-232 → BD-192 was **not** added. The pilot beads BD-228…BD-234 deliberately do not wait on M1, and a
blocking edge would delay the forward-quarter registrations. BD-232 instead reads the record fail-closed, and BD-235
already reaches BD-192 through BD-213.

## Unchanged beads

| Ref | br id | Reason |
|---|---|---|
| BD-133 | forl-market-3ol2 | Integration step; factor model, 801–804, INV-MKT-03 and children list are consistent; the unit-root reading lives in BD-137 |
| BD-133.1 | forl-market-1-tyy7 | FACT lines (ADF t = −1.03; log ratios cointegrated) already support the BD-137 reading; large, but splitting `JointRegimeLaw`/`RegimeClock` checks is left as a question (below) |
| BD-174 | forl-g-mkt03-ql7f | G-MKT-03 IMP-1 on every season; 801 and the witness fields match BD-134; the hindcast input set is BD-134's |
| BD-178 | forl-iw07-gzvj | IW-07 runs on fixture LIMS, analyzer and CoA exports (no world in the recon target); consumes BD-176, which integrates BD-176.4 |
| BD-182 | forl-h000-ujwh | BET-13 fixtures arm reads BD-181's recorded attributions; unaffected by the layering reading |
| BD-228 | forl-p-agree-60ah | G-DATA-01 trigger and salting field consistent with BD-232 |
| BD-229 | forl-p-deploy-dxpb | G-DATA-02/G-SEC-02; deployment admission already reads `recon` from BD-176 |
| BD-230 | forl-p-import-rosl | G-DATA-03 tenant walls; no market or recon seam |
| BD-231 | forl-p-rcn0-hw70 | `rcn0-parity`; parity before findings; consistent with BD-232 |
| BD-233 | forl-p-war04-azyu | G-WAR-04 OC (0.9514/0.5577/0.0458) is computed and stated |
| BD-234 | forl-p-war05-cni9 | Observed at BD-235; no seam with this round's changes |
| BD-251 | forl-mx2-gki9 | MX2/MX3s EPIC; G-MKT-04 in its last child BD-251.3, G7 edges intact |
| BD-251.1 | forl-mx2-1-vgsg | MX3s regional clearing LP with scripted competitors; no seam with this round's changes |
| BD-251.2 | forl-mx2-2-e8u5 | `MX2Band.interior_slope` from MX3s (28.10); 804 `path_outside_kernel_box` consistent with BD-133 |
| BD-251.3 | forl-mx2-3-gnuc | G-MKT-04 (0.10 USD/bbl) and BET-MKT-02 record; last child, consumers block on it (G7) |
| BD-331 | forl-conductfirst-z1h3 | GRD-CONDUCT-01 (301) consistent with WP-M2-03 and BD-270.1 |
| BD-336 | forl-m5records-iva3 | M5 records; the forl-vv command without `--features vv-m5` follows C03's crate convention, left to C03 |

## Requests

Applied (rows marked in `P3_requests.md`): C01 row for BD-176.1; C06 row raising BD-135 and BD-137 to P0; C11 row for
BD-134 (part (3) adapted: BD-134 cannot depend on BD-313 without a cycle, and BD-313's own request covers the
rejection); C15 row for BD-270 (extended to BD-270.1–.5 to remove the inversion under BD-273); C07 row for BD-270 and
BD-270.1; C12 row for BD-270.2; C12 row for WP-M1-06.

Appended for beads outside this slice: BD-131 (consumer lines for BD-135 and BD-136, scoring kernels, class); BD-183.1
(call `admit_kernel` when serving MX1); BD-192 (outputs BD-232 and BD-235, §67.3); BD-139 (outputs: BD-307.1); BD-162
(outputs: BD-307's FX-EDR-13 arm); BD-183 (`BranchTable` handed to the forl-recon combiner).

## Plan errors and errata proposed

- §66.4 G-MKT-02 row: "the unit-root test on the generated-crack ensemble rejects at 1%" does not name the series.
  Proposed erratum: "on the generated log crack ratios ln(P_product/P_anchor)". On $/bbl levels the arm fails an honest
  kernel (FACT ADF t = −1.03 on the data's $3-2-1 crack).
- §66.4 G-MKT-02 row: "within MC error (declared z)" is per cell, and with K cells the honest pass probability is
  (2Φ(z) − 1)^K. Proposed erratum: "z declared with K so that P(all cells pass | honest) ≥ 0.80 (§66.1)".
- §66.4 G-M1-RECON row: the OC is stated for n = 200 indicators. Proposed erratum: "one indicator per replicate on a
  declared focal quantity".
- §67.3: "KILL-CVC → M2-PILOT carries crude valuation", but no §72.7 bead in WP-M2-03 carries it, and BD-192 lists it as
  out of scope. Proposed: name BD-232 as the registering bead.

## Questions for the lead

1. Predictive ADF (BD-135): is the per-family 5–95% band kept with a declared family-wise rule (this round's reading),
   or should §28.6 state a Šidák band? At K = 3 the plain band passes an honest kernel with only 0.729.
2. KILL-CVC → M2-PILOT: is registering crude valuation as a BD-232 finding class enough, or is a separate pilot
   crude-valuation bead wanted? And should BD-232 block on BD-192 (rejected here, to keep the pilot timeline)?
3. BD-307: add `crate:forl-gym` for the FX-EDR-13 arm? The label set was fixed by G09-I8, so it was not changed.
4. BD-133.1 is large (factor specs, `JointRegimeLaw`, `RegimeClock`, load checks). Should it be split into a BD-133.3
   for the regime law and clock? It was not split here because its tests are tightly shared.
5. BD-177: which focal quantity should the default `StudyDecl` declare? Guidance: the monthly loss L̂.

## Checks

- `python3 planning/beads_conversion/check_br.py --ids <41 slice refs>,BD-176.4,BD-307.1`: errors 0; descriptions
  checked 40, failing 0.
- `br dep cycles --json`: count 0.
- `bv --robot-priority`: no recommendation for any slice id after the changes.
