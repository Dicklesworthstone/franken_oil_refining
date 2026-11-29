# Stage 2 log — G13 (phase M4)

Elaborator G13. Work packages WP-M4-01, WP-M4-02, WP-M4-03, WP-M4-04, WP-M4-06, WP-M4-05 (plan order). Descriptions in
`planning/beads_conversion/desc_r1/`; applied with `br update --description-file` and `--acceptance-criteria` (from
`## Acceptance Criteria`, or `## Success Criteria` for WP epics). No plan file was edited, no `.beads/` file touched,
and no file was deleted.

## Beads (BD id · br id · non-empty lines · children · structural changes)

| BD | br id | Lines | Children | Structural changes |
|---|---|---|---|---|
| BD-260 | forl-integ-bjlt | 150 | BD-260.1 forl-integ-1-cxjc (129), BD-260.2 forl-integ-2-4aqo (128), BD-260.3 forl-integ-3-yagw (125), BD-260.4 forl-integ-4-wrnl (118) | EPIC split ×4; children parent-child to the epic, chained .1→.2→.3→.4; each child blocks on the epic's upstream (forl-truth-ee90, forl-unitops-2e00, forl-m3exit-2smt); BD-260.4 holds acceptance |
| BD-351 | forl-integ-pstar-1xu8 | 112 | — | none |
| BD-261 | forl-foil1-kq49 | 123 | — | none |
| BD-314 | forl-iw23-17j3 | 133 | — | none |
| BD-315 | forl-upsetplaus-hce5 | 128 | — | none |
| BD-262 | forl-marks4-rsu3 | 138 | — | none |
| BD-263 | forl-sched-rq5k | 124 | BD-263.1 forl-sched-1-k18k (97), BD-263.2 forl-sched-2-gj82 (97), BD-263.3 forl-sched-3-tnw4 (110) | EPIC split ×3; chained; each child blocks on forl-plan-mzv9, forl-opt-ebv9, forl-tank-n3v3, forl-m3exit-2smt; BD-263.3 holds acceptance and `gate:G-M4-SCHED`, `kill:KILL-M4-MILP` |
| BD-323 | forl-reconvreview-esnt | 123 | — | none |
| BD-264 | forl-capital-xxvk | 119 | BD-264.1 forl-capital-1-hyup (97), BD-264.2 forl-capital-2-twza (83), BD-264.3 forl-capital-3-3q3e (99), BD-264.4 forl-capital-4-o4xg (118) | EPIC split ×4; chained; each child blocks on forl-treas-fsl9, forl-market-3ol2, forl-integ-bjlt, forl-marks4-rsu3; BD-264.4 holds acceptance and `gate:G-CAP-01`, `gate:G-M4-CAP`, `kill:KILL-CAP-01` |
| BD-346 | forl-capitalpilot-vbmq | 118 | — | none |
| BD-265 | forl-calib4-kx5a | 129 | — | none |
| BD-287 | forl-calib4c-cwub | 110 | — | none |
| BD-266 | forl-bet19-dcob | 107 | — | none |
| BD-267 | forl-wf-rha7 | 127 | BD-267.1 forl-wf-1-wyop (96), BD-267.2 forl-wf-2-pjxz (110), BD-267.3 forl-wf-3-saye (105), BD-267.4 forl-wf-4-7ahh (110) | EPIC split ×4; chained; each child blocks on forl-clock-7oz, forl-registry-lrm, forl-claim-gg2, forl-m3exit-2smt, forl-gymc-j7ly; BD-267.4 also blocks on forl-integ-bjlt (maintenance-candidate hazards for KILL-WF-01); BD-267.4 holds acceptance and `kill:KILL-WF-01` |
| BD-347 | forl-studio-ym6i | 132 | BD-347.1 forl-studio-1-4n9p (92), BD-347.2 forl-studio-2-2rqi (101) | Non-epic split ×2 (two crates' gate arms plus a realism study); children parent-child to WP-M4-04 (forl-wp-m4-04-3is); BD-347 blocks on both; .2 blocks on .1. BD-347.1 blocks on forl-sched-rq5k, forl-wf-rha7, forl-events-44ph, forl-integ-bjlt. BD-347.2 blocks on forl-integ-bjlt, forl-upsetplaus-hce5 and, added for real needs, forl-arch-4hia (BD-188, archetypes for G-TA-02), forl-forecastfeeds-klb (BD-312, `EIA-03` vintages), forl-g-sg03-q2i2 (BD-204, the M1 G-SG-04 classifier fixtures the §44.3 rerun reuses). Gate labels stay on BD-347 |
| BD-364 | forl-xt07-mjpj | 126 | — | none (edge to BD-268 stays `related`) |
| BD-365 | forl-xt08-27nl | 129 | — | none (edge to BD-268 stays `related`) |
| BD-368 | forl-xt11-5jv1 | 128 | — | none (edge to BD-268 stays `related`) |
| BD-371 | forl-atlas-fr7t | 118 | — | none (edge to BD-268 stays `related`) |
| BD-334 | forl-m4records-4lf7 | 109 | BD-334.1 forl-m4records-1-5qfd (87), BD-334.2 forl-m4records-2-k61o (81), BD-334.3 forl-m4records-3-jpel (100) | Non-epic split ×3 (integrity, workforce/HSE, V&V tiers + PD matrix: sixteen gate keys across ~10 owner crates); children parent-child to WP-M4-05 (forl-wp-m4-05-999); BD-334 blocks on all three; children run in parallel (no sibling edge, no real dependency between them). .1 blocks on forl-integ-bjlt, forl-marks4-rsu3; .2 on forl-wf-rha7; .3 on forl-foil1-kq49, forl-sched-rq5k, forl-bet19-dcob, forl-pdm1-sxx2, forl-marks4-rsu3. All 16 gate labels stay on BD-334 |
| BD-268 | forl-m4exit-hqae | 199 | — | none; §70.9 and the full §70.17 M4 inventory, gate-to-producer M4 rows and kill-to-decider M4 rows reproduced verbatim |

WP epics (description and acceptance from `## Success Criteria`; check_br does not cover them):
WP-M4-01 forl-wp-m4-01-581 (81), WP-M4-02 forl-wp-m4-02-q1w (60), WP-M4-03 forl-wp-m4-03-2w1 (76), WP-M4-04
forl-wp-m4-04-3is (71), WP-M4-06 forl-wp-m4-06-8u9 (67), WP-M4-05 forl-wp-m4-05-999 (58).

Totals: 21 plan beads, 20 children, 6 WP epics. No plan dependency was removed or redirected. `br dep cycles` = 0 after
every structural change. No `BD-nnn.t1` harness bead was needed: every WP has a gate-producing bead with an E2E script.

## Plan inconsistencies found and how they were handled

1. **Workforce coupling.** §23.12 OPEN-WF-01 default: "hours rules hard; fatigue model diagnostic only, no truth coupling
   until validated"; §23.10 M4 row: "error-hazard coupling in truth"; §23.11 KILL-WF-01 ranks "with and without
   coupling". Handled: coupling runs only under a `DevHypothesis` setting on dev batteries (KILL-WF-01, G-WF-03
   liveness), labelled HYPOTHESIS with `Elicited` coefficients; scored and published paths run with coupling off
   (BD-267.2, BD-267.4, BD-334.2).
2. **ORC-15 values.** §70.9: "G-M4-SCHED (Lee et al. Examples 1–4 [U: citation detail in §26], mass < 1e-9)"; no
   objective values are stated. Handled: BD-263.3 reproduces the cited paper's values once pinned; none invented.
3. **MARKED-SEASON-CHECKS** is produced "(§37.5 predicate)" but has no §66 row with that key (the §66.6 row is titled
   "Marked-season checks"). Handled in BD-262 by binding the §37.5 predicate and the §66.6 row.
4. **W-4** has no §66 row; its predicate comes from §56 RECONV, and §56 places W-4 at M5–M6 while the review is at M4.
   Handled in BD-323: the M4 receipt records the owner review; W-4 use stays M5–M6.
5. **G-INTEG-04** is "*Pointer to G-VV-RGX-01.*" (§66.9). Handled: no separate key; run inside BD-334.3's RGX-01 arm.
6. **Layering.** forl-integrity (K) cannot import forl-events (E), yet condition–hazard composition needs both; and
   the turnaround studio composes K and E crates. Handled: composition in `forl-world` (E); BD-347's placement is
   marked Guidance.
7. **G-WF-04 phase.** §23.11: "| G-WF-04 | Throughput ... | M1 |"; §66.9: "M1 (warrant arm); M4 (workforce arm)".
   Handled: BD-334.2 produces the M4 port.
8. **BD-323** acceptance says "ADR disposition per §56", but §56 names no single ADR. Handled: ADR-022 (firewall,
   UA-FORL asks) and ADR-019 (rung admission) cited; flagged for the lead.
9. **[U] thresholds.** KILL-INTEG-PSTAR's minimum fraction, G-INTEG-06 band levels and KILL-WF-01's seed-noise band
   width are [U]. Handled: each frozen per study before viewing; Pending when absent.
10. **Track gates.** The §70.17 gate-to-producer index lists "| M4 | G-XT-07 | BD-364 | Pass |" (also G-XT-08, G-XT-11,
    G-XT-09:M4), while the M4 inventory and §70.2 rule 12 say "observed: recorded if available, never blocks (FE-04)".
    Handled: BD-268 and the track beads follow the inventory; edges stay `related`.
11. **PD-07 producer.** BD-298's plan row: "BD-268 adds PD-07 after the FOIL-1 slice"; the gate-to-producer index binds
    PD-07 to BD-334. Handled: BD-334.3 produces PD-07; BD-268 records the 8/8 matrix.
12. **KILL-GYM-MARK.** The kill-to-decider index names BD-216 (M2) as decider, while §70.9 lists it among M4 kills.
    Handled: BD-262's M4 rerun record is copied into BD-268's exit record.
13. **G-TA-02 owner crate** forl-archetype is not among WP-M4-04's crates. Handled: BD-347.2 depends on BD-188.
14. **§67.2 row shape.** The KILL-INTEG-PSTAR, KILL-WF-01 and KILL-CAP-01 rows have four cells under a five-column
    header ("Stays unclaimed" missing). Handled: reproduced verbatim in BD-268; no cell invented.

## Open questions for the lead

- KILL-WF-01: is a `DevHypothesis` coupling arm on dev batteries an acceptable reading of OPEN-WF-01 until validation,
  and who sets the seed-noise band width?
- G-TA-01 arm (a): which PSPLIB J30 instances have cleared terms? Until then arm (a) is Pending and G-TA-01 cannot Pass.
- BD-323: which ADR should carry the W-4 disposition?
- Should the BD-334 children carry sibling ordering edges? They are left parallel because none consumes another's output.
