# EDR confirmation review brief (fresh eyes, read-only)

The plan has just integrated an external deep review (`reviews/DR_GPT_DEEP_REVIEW.md`: 93 findings and the
expansion tracks A01–A12). The lead's rulings are in `PLAN_SPINE.md` FE-34 to FE-41 and ADR-029, and in
`reviews/INTEGRATOR_BRIEF_DR.md` EDR-1 to EDR-15. Six integrators edited the part files in `planning/plan_parts/`
(01–15; 14 is generated from `gen_partXI/`). Each wrote a disposition in `reviews/EDR_*_DISPOSITION.md`.

Your job is to check whether the integration is **correct, complete and consistent**. You do not re-review the
whole plan.

## Rules

- **Read-only.** Write only your output file, `planning/reviews/EDR_CONFIRM_<you>.md`. Never edit plan files.
- **Never delete files.** No git.
- Read the first 100 lines of `/Users/jemanuel/projects/AGENTS.md` first.
- Read large files in parts: `grep -n '^#'` first, then ranges.
- Every claim you make quotes the plan text it refers to, with its file and § number.

## What to check

1. **Governing definitions.** For FE-34 to FE-41, find the canonical home section (EDR-3 table) and confirm that it
   states the replacement proposition fully.
   - Then grep the whole plan for **surviving contradictions** of the old proposition. Search for:
     - "world defect", "outside skill", "variance pool", "exposure is not skill" and "mean_pool_delta" used as the
       ranked score;
     - "clean streak" and "restart rule";
     - "n_eff" in a zero-failure formula;
     - "imports ≤ runs";
     - "period end plus maximum publication lag";
     - "TierCInternalCalibrationOnly" used as a usage grant;
     - "defined species … conserved";
     - f64 quotas;
     - "+10" for the pricing differential;
     - "probability 2".
   - List every contradiction that survives, with a quote.
2. **Fixtures.**
   - FX-EDR-01..20: each appears in its home section, in App. F with a derivation, and in a §66 gate row.
   - Recompute each numeric value with python3. Report any mismatch.
3. **Tracks.** For A01–A12, check the following:
   - the track has its home subsection with the nine EDR-5 fields;
   - its owner crate is in the §60.3 crate map and respects the layering;
   - G-XT-nn is in §66 with a planted defect, an honest control and a fallback;
   - a producing bead exists at or before the phase;
   - no existing phase exit depends on the track.
4. **Cross-group seams.** Check that the same type names (EDR-2) are used consistently across files. Report any
   section that defines a contract its EDR-3 home also defines, giving two definitions where there should be one.
5. **Over-correction.** Check that no feature or depth was lost. Then check every item on the review's preserve list
   (EDR-9) and confirm that each one still holds. Quote any place where an integrator weakened one.
6. **Gates and statistics.** For each gate whose predicate changed, check the following, recomputing the numbers:
   - the operating characteristic (p_good, p_bad, P(pass) at both) is present and correct;
   - there is a planted defect and an honest control.

## Output format

Write `EDR_CONFIRM_<you>.md` with these parts:

1. A verdict: integration complete / complete with residuals / incomplete.
2. A numbered findings list. Each finding gives: severity (CRITICAL/HIGH/MEDIUM/LOW), STRUCTURAL or MARGINAL, file and
   §, the quoted evidence, and the exact proposed fix (old text → new text).
3. Recomputations.
4. A coverage table for FE-34..41, FX-EDR-01..20 and A01..A12, with one status for each: OK / residual / missing.

Then print exactly: `PASS REVIEW DONE reviews/EDR_CONFIRM_<you>.md`
