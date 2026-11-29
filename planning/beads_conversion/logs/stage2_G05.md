# Stage 2 log · G05 (WP-M0-08 Crosscheck M0, WP-M0-10 Flange M0 CLI and integrity gate, WP-M1-13 Crosscheck M1)

I am elaborator G05. I wrote every description into `planning/beads_conversion/desc_r1/` and applied each one with
`br update --description-file` and `--acceptance-criteria "$(extract_ac.py …)"`. New children were created with
`br create … --parent <WP epic> --external-ref BD-nnn.k`. Every br command ran from the project root with
`RUST_LOG=error` and `--lock-timeout 60000`.

What I did not do:
- I edited no plan file and no `.beads/` file, and I deleted nothing.
- I used no git and never ran bare `bv`.

Every requirement was looked up with `plan_tool.py`. Where a plan line had to be read verbatim, I used a read-only
`sed -n` on the assembled plan.

The work had two interruptions:
- Fork attempts hit the concurrent-subagent limit, and the coordinator later forbade forks, so all work ran on the main
  thread.
- The usage limit was reached. After the reset I checked each remaining bead's draft against `br show --json` before
  writing it. The drafts written before the reset had all been applied. Work resumed at BD-325's integration parent,
  then BD-102, BD-103, BD-311, BD-299 and onward in plan order.

## Per-bead lines (non-empty lines written)

| BD | br id | lines | children (br id, lines) | structural changes |
|---|---|---|---|---|
| BD-086 | forl-vv-f8t8 | 262 | — | none |
| BD-087 | forl-live2-gn38 | 210 | — | none (decides KILL-VV-FOOLED) |
| BD-088 | forl-claimslint-h6zb | 184 | — | none |
| BD-353 | forl-fxcorpus-0j39 | 189 | — | none |
| BD-317 | forl-pdm0-uwwd | 171 | — | none (gates PD-08:M0, PD-01:M0) |
| BD-089 | forl-rg0-twde | 122 | — | none |
| BD-090 | forl-detcls-xlte | 165 | — | none |
| BD-061 | forl-c0isa-eec1 | 171 | — | none |
| BD-293 | forl-numrec-y0gh | 133 | — | none (gate G-NUM-01) |
| BD-091 | forl-intlint-h1hd | 114 | — | none |
| BD-092 | forl-liclint-45jd | 133 | — | none |
| BD-296 | forl-rightsrec-yjzb | 195 | — | none (gate G-DATA-RIGHTS-01) |
| BD-093 | forl-oracreg-iy6d | 155 | — | none |
| BD-098 | forl-mdbman-5grk | 141 | — | none |
| BD-099 | forl-fsimw-bqjt | 133 | — | none |
| BD-100 | forl-subpack-cmav | 156 | — | none (gate G-SUB-PACK:M0) |
| BD-101 | forl-cli-x26s | 179 | BD-101.1 (forl-wp-m0-10-sl9.1, 172); BD-101.2 (forl-wp-m0-10-sl9.2, 133); BD-101.3 (forl-wp-m0-10-sl9.3, 147) | split into 3 (see below) |
| BD-325 | forl-vvm0-1cnf | 198 | BD-325.1 (forl-wp-m0-10-sl9.4, 216); BD-325.2 (forl-wp-m0-10-sl9.5, 191); BD-325.3 (forl-wp-m0-10-sl9.6, 147) | split into 3 (see below) |
| BD-102 | forl-teach-alyx | 167 | — | none |
| BD-103 | forl-g-integ-0kwf | 229 | — | none (gate G-M0-INTEGRITY) |
| BD-311 | forl-rtm1-o6hu | 193 | — | none (gate G-RT-01:M1) |
| BD-299 | forl-retm1-fs1t | 207 | BD-299.1 (forl-wp-m1-13-b5v.1, 152); BD-299.2 (forl-wp-m1-13-b5v.2, 160); BD-299.3 (forl-wp-m1-13-b5v.3, 153) | split into 3 (see below) |
| BD-349 | forl-retmap-enom | 136 | — | none (decides KILL-RET-MAP) |
| BD-206 | forl-rg2-aoh3 | 168 | — | none |
| BD-207 | forl-verify-8bvt | 180 | — | none |
| BD-308 | forl-secrec-iafj | 185 | — | none (gate G-SEC-01) |
| BD-208 | forl-conf-3iew | 181 | — | none |
| BD-209 | forl-rgx-ya4e | 185 | — | none (decides KILL-VV-EXPLOIT; BET-16 readout) |
| BD-210 | forl-c1mat-tzrp | 163 | — | none |
| BD-326 | forl-vvm1-j36o | 233 | BD-326.1 (forl-wp-m1-13-b5v.4, 164); BD-326.2 (forl-wp-m1-13-b5v.5, 167); BD-326.3 (forl-wp-m1-13-b5v.6, 137); BD-326.4 (forl-wp-m1-13-b5v.7, 156); BD-326.5 (forl-wp-m1-13-b5v.8, 156); BD-326.6 (forl-wp-m1-13-b5v.9, 160) | split into 6 (see below) |
| BD-298 | forl-pdm1-sxx2 | 192 | — | none (gates PD-01:M1, PD-02..06, PD-08:M1) |
| BD-211 | forl-bet15-7ly4 | 175 | — | none (decides KILL-VV-MUTANT; BET-15 readout) |
| BD-212 | forl-kvc-we7m | 176 | — | none (decides KILL-VV-CEREMONY) |

**WP epics.** The WP epic descriptions are applied without `--acceptance-criteria`, because they have no AC section:

| Epic file | br id | Non-empty lines |
|---|---|---|
| WP-M0-08 | forl-wp-m0-08-sk0 | 110 |
| WP-M0-10 | forl-wp-m0-10-sl9 | 122 |
| WP-M1-13 | forl-wp-m1-13-b5v | 153 |

**Totals:** 33 plan beads and 15 children.

## Structural changes

Four non-epic plan beads were split under the brief's "split any other bead" rule. In each case the plan bead stays a
`task` and becomes the integration step. It keeps all of its gate and kill labels, and it blocks on its children. The
children are parent-child to the WP epic, not to the plan bead.

Every child depends on all of its parent's blocking dependencies. `br dep cycles --json` returned 0 cycles after every
change.

No plan dependency was removed or redirected.

- **BD-101 → 3 children.** The three deliverables are:
  - the generated CLI and exit codes;
  - `forl doctor`;
  - `forl warrant release`.

  BD-101.2 and BD-101.3 depend on BD-101.1, which provides the generated CLI. BD-101.2 and BD-101.3 have no edge
  between them, because they are independent.
- **BD-325 → 3 children.** The children are the result tiers, the RGR controls and the RGO controls. They are
  independent gate families. They have no sibling edges and are ordered only through the integration parent.
- **BD-299 → 3 children.** The children are:
  - G-RET-04;
  - G-RET-05 and G-RET-06, with the false-alarm readout;
  - G-RET-07, G-RET-08 and G-DISC.

  They are independent families with no sibling edges. The parent records KILL-RET-ALARM.
- **BD-326 → 6 children.** The children are the RG0, RG1/RG2, RG3/RG4, RG5/RGV, RGX and RGR tier families. They are
  independent and have no sibling edges. The parent holds all 36 gate labels and derives the M1 phase registry.
- No `.t1` test bead was added. Every WP already has a bead that runs its gates end to end:
  - BD-325 and BD-103 for WP-M0-10;
  - BD-326 for WP-M1-13;
  - for WP-M0-08, BD-087 (the liveness harness), with its gates recorded by BD-325.

## Plan inconsistencies found and how I handled each

The plan was not edited. Each item below is reported and handled in the bead's text.

1. **BD-296, arm (i).** The title says "G-DATA-RIGHTS-01 gate record and `xtask gen-appendix-i` (§49.8 (a)–(h))", and the
   acceptance says "Arms (a)–(h) of §49.8 as written". However, §49.3 cites "*Fixtures (G-DATA-RIGHTS-01 (i), §49.8)*",
   and §49.8/§66.3 include arm (i). Handling: arm (i) is kept as a gating arm, so no feature is lost.
2. **BD-102, "P-17".** "Refusals that teach (P-17)": the P-17 text is not in the plan. Only the title tag appears (§70.17,
   §72.7). Handling: the rules are taken from §41.8 and §60.9.
3. **BD-102, families without an M0 raiser.** "Each refusal family has a doc test…", but the 4xx, 7xx and 8xx families
   have no M0 raiser. Handling: they are recorded as deferred at M0, and their doc tests are added at the phase that
   installs them.
4. **BD-325, WP crates.** BD-325 sits in WP-M0-10 (crates forl-matdb, forl-fsim-worker, forl-cli), but its gates belong
   to `forl-vv`. Handling: it uses the §71.2 rule 1 standing exception, and the WP crate labels are unchanged.
5. **BD-207, the harmless edit.** The acceptance says "Omitted, fake and harmless-edit bundles are each caught (607)",
   but §63.5 says "The first two must refuse and the harmless change must pass". Handling: the harmless edit is the
   honest control and must pass, following §63.5 and §64.8.
6. **BD-299, title range.** The title says "G-RET-04..07 calibration and claim gates", but the bead also produces
   G-RET-08 and G-DISC (export keys, §66.9). Handling: all six gates are kept and labelled.
7. **BD-209, BET-16.** The title names BET-16, but the export lists no gate key for the bead. BET-16 is a §3 bet. Handling:
   it is recorded as a bet readout (Pass, Falsified or `Untested`) and not as a gate.
8. **Exit verdicts (§70.17).** BD-325's verdict is "Pass" and BD-326's is "Per-arm verdict; scoped only where
   registered". Handling: each verdict is followed as written. This is a difference in kind between the beads, not an
   error.

## Open questions for the lead

Each item gives the default I chose, or what remains open.

1. **Refusal code for INV-VV-06 and registry-load rejections** (BD-086, BD-093). §60.9 has none. Default: a typed load
   error with the lint id. No new code was minted.
2. **Lockfile digest algorithm for INT-* records** (BD-091). Default: BLAKE3 (`fs-blake3` pin).
3. **CLI envelope schema name** (BD-101.1). Default: `forl.envelope.v1`.
4. **Refusal code for a planned card-rate overrun in `forl doctor`** (BD-101.2). Default: the 311
   `approver_budget_exhausted` row with a planning subcase, if BD-031 registers one.
5. **Phase-registry file** (BD-325, BD-326). Default: the generated section of `forl-claims.json`.
6. **Refusal code for a malformed close reason** (BD-325.2). Default: a lint failure in the RGR lane.
7. **The `det` golden set for G-NUM-01** (BD-293). It is not enumerated. Default: every `fs-math` `det` function called
   from a C0/C1 module.
8. **Presence of the K-factor slice at M0 and M1** (BD-317, BD-206, BD-298). This is [U]. PD-01 may stay locked as
   `NotApplicable`, with the slice named.
9. **G-RET-04, G-RET-05 and G-RET-08 statistics** (BD-299.1–.3). The plan gives no OC values, no fill minimums and no
   "declared number of resolutions". These must be computed and frozen before each run. None are invented.
10. **Blinded card readout panel** (BD-349). The panel size and rejection threshold are [U] in the acceptance and must be
    declared in the `StudyDecl` before ratings open.
11. **"Held-out genesis"** (BD-326.4). This appears only in BD-326's acceptance. Reading: the RGV genesis state is drawn
    from data withheld from calibration, under the RGV-03 as-of rule.
12. **RGR-10 auditor role** (BD-326.6). The plan says "a separate actor" but names no role.
13. **KILL-VV-MUTANT family bounds** (BD-211). The plan gives no numeric per-family bounds. The denominator for the
    fallback's "< 10%" is not stated. Default: preregistered per-family bounds, with the 10% measured per family.
14. **KILL-VV-CEREMONY LOC arm** (BD-212). "Cap hit" is not defined. Default: one crossing episode counts as one hit. The
    "full due set" is read from the M0 and M1 phase registries.
15. **RGV-01 bands** (BD-326.4). They are **[U]** until pinned, so they record `NotApplicable`, never `Green`.
16. **Optional upstream BD-126** (BD-326). BD-126 is non-blocking (FE-10). If its prequal is absent, the RG0-06:M1,
    RG2-04:M1, RG3-06:M1 and RG4-03:M1 arms are locked, not failed.
