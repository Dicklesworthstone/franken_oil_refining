# EDR residual-fix brief (from the agy confirmation review)

The confirmation review `reviews/EDR_CONFIRM_agy.md` found 17 residuals (F-01..F-17), mostly at the seam between
01–11 and 12–15/gen. Apply all of them in place. Each finding quotes the evidence and gives an exact old → new fix.

## Rules

- First read the first 100 lines of `/Users/jemanuel/projects/AGENTS.md`.
- **Never delete any file.** No git.
- You may edit every part file `planning/plan_parts/01–15` except `14_partXI.md`, which is generated. You may also
  edit `gen_partXI/beads_*.txt` and `tmpl.md`, then regenerate 14 with `python3 gen_partXI/gen.py 14_partXI.md`.
- Never edit `PLAN_SPINE.md`, `check_*.py` or `assemble.py`.
- **Backups:** before your first edit of a file, copy it to `.bak_pre_dref/<file>.pre_EDRfix` (use `cp -n`, so an
  existing backup is never overwritten).
- **Conventions:**
  - Keep headings and labels.
  - Cite the review as `EDR <id>`.
  - Recompute any number with python3 and scipy.
- **Verify before editing.** For each finding, check the current text first; the reviewer may have misread it. If a
  finding is wrong, record why and skip it.

## Lead rulings for the findings that need one

1. **F-02, the single home for calibration types.** `CalibrationQualification` and `CalibrationMonitor` live in
   **§10.6**, the forecast and calibration ledger owned by `forl-calib`.
   - Merge the two definitions into one Rust sketch, keeping every field either has, with one consistent shape.
   - §45.10 keeps only its promotion-step-3 usage. It cites §10.6 and adds no second struct.
   - The default margin is ±8 points, tested by a 90% CP TOST: n = 300 passes a calibrated forecaster with 0.917
     and a forecaster at the edge with 0.039. A declared ±5 margin needs 750 per stratum (0.914).
2. **F-04 and F-16, type names.**
   - The canonical name is `EquivalenceClassReport`. Rename `EquivalenceReport` everywhere.
   - The reservation request type takes §44.11's name, since §44.11 is the FE-39 home. Rename the other spelling
     everywhere.
3. **F-05, `G-M1-HINDCAST-W1`.** Apply §66.1's redesign rule: P(pass) must be ≤ 0.10 at p_bad and ≥ 0.80 at p_good.
   - If the declared hindcast families can supply a design that meets the rule, adopt the smallest such n and
     threshold.
   - If the available history cannot supply that n, declare an exception in the row: give the reason, keep the
     operating characteristic printed, and label the gate's evidence as weak.
   - Recompute the numbers either way.
4. **F-12, missing operating characteristics.** Add the α = .01 designs to the canonical §66 rows, to §38.8 where it
   restates them, and to BD-215:
   - G-GYM-05: R = 1,200 campaigns, pass at ≤ 15; P(pass) 0.846 at .01 and 0.033 at .02.
   - FOIL-7: 41 seeds, P(pass) 0.809.
5. **F-14, A10's two arms.**
   - The gym-lane arm is on the shared M2 branch (BD-367).
   - The real-lane arm is M2-PILOT, conditional on a signed pilot.
   - Make §60.4 and every mirror say this.
6. **F-15, consistency with the spine.** App. C.5's heading and the FE-34..41 severities must match `PLAN_SPINE.md`
   §9 exactly: FE-34, FE-35 and FE-36 are CRIT; FE-37, FE-38, FE-39 and FE-40 are HIGH; FE-41 is MED. App. D.1's
   IW-23 must not list CSB as a hazard base rate. The CSB corpus is for mechanism discovery and challenge generation
   only (FE-40).
7. **F-17, process residue.**
   - Remove leaked integrator group IDs (`EDR-A` … `EDR-F`) and stale "pending EDR-x" or follow-up notes from the plan
     text. Use neutral wording ("the integration", or the § that now holds the text).
   - Keep the `EDR <finding id>` citations.
   - Fix the 1-ulp IF97 rounding slip as given.
8. **Everything else** (F-01, F-03, F-06..F-11, F-13): apply the reviewer's fix as written, unless verification shows
   it is wrong.
   - F-06: crate dependencies go in §60.3 and the milestone features in §60.4, respecting layering.
   - F-11: re-point each fixture to the gate that owns its home section.

## Checks and output

1. From `planning/plan_parts`, run:

   ```
   python3 gen_partXI/gen.py 14_partXI.md && python3 check_beads.py && python3 check_gates.py && python3 assemble.py --check-only
   ```

   Every command must exit 0.
2. Run:

   ```
   python3 <session-scratchpad>/check_edr_coverage.py . ../reviews
   ```

   It must report missing 0.
3. Run a final grep across 01–15 for each residual's old text, and report any that survive.
4. Write `planning/reviews/EDR_FIX_DISPOSITION.md`. It needs:
   - one row per finding: id, verdict (applied / adapted / skipped with reason), files and sections, and the recomputed
     numbers;
   - the check outputs;
   - any lead questions.
5. Print exactly `PASS FIX DONE reviews/EDR_FIX_DISPOSITION.md`.
