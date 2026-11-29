# Stage 2 · G08 fork F2 (marks, scoring, casts, market gates) · report saved by the lead

| BD | br id | lines | children | structural |
|---|---|---|---|---|
| BD-163 | forl-marks-o3bu | 246 | — | none |
| BD-164 | forl-iw06-2tyi | 119 | .1, .2 | integration step; blocks on both children; holds the plan acceptance |
| BD-164.1 | forl-iw06-1-d9m8 | 166 | — | new (forl-gym, forl-marks) |
| BD-164.2 | forl-iw06-2-fnb6 | 185 | — | new (forl-baselines, forl-gym) |
| BD-165 | forl-iw27-ruhh | 172 | — | none |
| BD-166 | forl-base-gh0h | 169 | — | none |
| BD-167 | forl-foils-kkky | 157 | — | none |
| BD-173 | forl-g-mkt01-5ypl | 158 | — | none |
| BD-174 | forl-g-mkt03-ql7f | 202 | — | none |

## Plan inconsistencies
1. BD-166 acceptance "Each cast beats naive policies on the battery's own streams" vs §36.5 ("BL-LP > BL-RAND is not one";
   nondominated ranks "published, not required"; BL-SQ "not assumed to dominate anything"). Read through §36.5: only
   certified-bound orderings are required (BL-ORACLE ≥ BL-LP, BL-ORACLE ≥ BL-RAND).
2. BD-167: "FOIL-1 is refused by a W1 manifest" has no §60.9 code; made a manifest-load refusal under INV-VV-07 (fix
   names BD-261).
3. §60.3 puts AttributionColumns, ControlVariateSpec, ControlMean in forl-arena (V), but BD-183 (arena) is not upstream of
   BD-164 and BD-140 reserves AttributionColumns in forl-gym-contract. Computation placed in E crates, types in
   forl-gym-contract, arena consumes.
4. BL-ORACLE plans "on plant truth", but forl-baselines' §60.3 deps give it no path to truth.
5. G-MKT-01 "value differences inside the CIs" ambiguous; with three casts Kendall τ ∈ {±1, ±1/3}, so τ ≥ 0.8 means
   identical orders; no OC given although §66.1 requires one (to be declared in the StudyDecl).
6. G-MKT-03's sloped-interior fixture gives no slack value (only its sign).
7. FOIL-7 split across BD-167 (registry, lever scope) and BD-164.2 (policy body, ε rule); BD-169 joins them.
8. "(P-08)" in BD-163's title = App. D.3 must-not-omit item 4.

## Open questions
- Rule items 1, 3, 4, 5; assign a code for item 2.
- FOIL-7 per-battery ε and planted-world excess (ε = $8M only in the TOY example).
- Who supplies IW-27's frozen tail bound B per battery?
- IMP-1 tail level and margin per battery (0.02 only in TOY).
- G-MKT-01 harness: forl-market or forl-vv vv-m1 if casts cannot be a dev-dependency?
