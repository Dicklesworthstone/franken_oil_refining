# P3R errata applied, I1 (gen_partXI: tmpl.md and beads_{a,b,c}.txt)

Method: `BRIEF_P3R_ERRATA.md` through `BRIEF_P1_ERRATA.md`. Every old text was found exactly once in the sources
(bead cells are written with ⟦key⟧ references, which render as the quoted BD ids). The claims were checked against the
cited `P3R_rulings_R*.md` rulings. `LEAD_INTEGRATION_LOG.md` has no P3R entry, so no row is `already`. No row conflicts
with the P1 or P2R applied errata. Backups: `plan_parts/.bak_pre_dref/{tmpl.md,beads_a.txt,beads_b.txt,beads_c.txt,
beads_export.json}.pre_P3R`. `X/` = `plan_parts/gen_partXI/`; bead line numbers point to the `@` line.

Rows handled: every R1, R2 and R3 row whose first § is §70–§72. The lead row L-E1 (§49.3) and every other row belong
to I2 or I3.

Checks after the batch: gen.py 377 beads, 1265 edges (was 1256; +9), 52 WPs, chain 54, roots 18; check_beads 0 dups,
0 unknown deps, 0 cycles, 0 later-phase deps, no weak acceptance; check_gates missing 0, late 0, alias+canonical 0,
ghost 0, drift 0, gate= keys 304, `promoted_failures False`; export_beads 377 beads, 1265 dep edges. §72.5 now
reads "P0 173, P1 125, P2 47, P3 31, P4 1" (was P0 170, P1 121, P2 48, P3 33, P4 5).

## R1

- R1 E20 · adapt · X/beads_a.txt:257, X/beads_b.txt:39 · BD-053 pri 2 → 1. Ruling 33 also adds the blocking edge
  BD-111 → BD-053 ("A blocking edge BD-111 → BD-053 is added (acyclic, M1 → M0)"), which E20's reason relies on and
  which keeps WP order, so BD-111's deps cell gains `isomer` (BD-053). No separate row filed it.
- R1 E21 · apply · X/beads_c.txt:348 · BD-260 pri 3 → 2.
- R1 E22 · apply · X/beads_c.txt:370 · BD-262 pri 3 → 2.
- R1 E23 · apply · X/beads_c.txt:517 · BD-275 pri 4 → 3.
- R1 E24 · apply · X/beads_c.txt:521 · BD-276 pri 4 → 3.
- R1 E25 · apply · X/beads_c.txt:530 · BD-278 pri 4 → 3.
- R1 E26 · apply · X/beads_c.txt:540 · BD-279 pri 4 → 3.

## R2

- R2 E5 · apply · X/beads_b.txt:374 · BD-170 deps add `base` (BD-166; same WP, earlier row).
- R2 E6 · apply · X/beads_b.txt:395 · BD-175 deps add `base` (BD-166).
- R2 E9 · adapt · X/beads_b.txt:341, X/beads_b.txt:650, X/tmpl.md:137 · the gate index is generated from `gate=`
  keys, so BD-163 gains `gate=G-GYM-04:M1` and the `gate` log profile (P1 S1 E1 precedent, BD-043). The generator
  renders "| M1 | G-GYM-04:M1 | BD-163 | Pass |" in bead order (among the WP-M1-08 producers), not after the G-MKT-02
  row, and a gate key cannot carry the "(market-mark admission arm)" note. gen.py requires a gate producer on its
  phase exit, so BD-213 (M1 exit) deps add `marks` (BD-163) and the M1 inventory gains its row. BD-163's acceptance
  adds, per ruling R2-13: "G-GYM-04's M1 market-mark admission arm (§66.5) runs in this suite: every run writes a
  `GateRunRef` with `arm: Some(:M1)`, whatever its verdict, and an `AdmissionId` is minted only from a passing record
  and cites its digest; a dimension without one refuses 716. Liveness: §66.5's planted linear-beyond-outlet mark and
  shortage-only stock-out charge fail." Consistency: the §70 M1 "Exit gates" row (tmpl.md:137) now lists "G-GYM-04's
  M1 market-mark admission arm (BD-163)".
- R2 E11 · apply · X/tmpl.md:423 · BD-168 joins the first held-edge group (checked: WP-M1-10 already reaches
  WP-M1-08).
- R2 E19 · apply · X/beads_b.txt:154 · BD-137 acceptance as given (the pipe is written raw in the DSL; gen.py escapes it).
- R2 E29 · apply · X/beads_c.txt:192 · BD-240 deps add `g_gym04` (BD-216; M2 shared before M2-PUBLIC, earlier row).
- R2 E30 · apply · X/beads_c.txt:209 · BD-367 deps add `verify` (BD-207, M1).
- R2 E31 · apply · X/tmpl.md:437 · child-sourced examples extended as given; paragraph rewrapped.

## R3

- R3 E3 · apply · X/beads_c.txt:252 · BD-249 acceptance as given. Consistency (ruling 1: "The §26.5 benchmark is an
  observed input, not a producer"): the C line, which renders the §72.2 rule 6 trigger row, now reads "… triggers,
  and so does an observed M2 warm-start and SLP benchmark miss against an M3 budget frozen before its run (§26.5; an
  observed input, not a producer); … NotTriggered only when both receipts show no miss and no such observed miss is
  recorded". Producers stay BD-097 and BD-130. §26.5 and §61.1 are R3 E1/E2 (I2, I3).
- R3 E17 · apply · X/beads_c.txt:274 · BD-253 acceptance adds the TUI human-seat sentence before the generated
  "Produces" clause.
- R3 E20 · apply · X/beads_c.txt:70 · BD-286 liveness names 303, 304 and 607 with `key_class = NonDurableDev`.
- R3 E21 · apply · X/beads_b.txt:370 · BD-169 deps add `reqs` (BD-162).
- R3 E22 · apply · X/tmpl.md:427 · BD-373 → BD-162 joins the row-order group (checked: BD-373's row precedes BD-162's).
- R3 E23 · apply · X/tmpl.md:417 · "These P1, P2, P2R, P3 and P3R blocking edges"; paragraph rewrapped.
- R3 E24 · apply · X/tmpl.md:430 · split-task-bead clause added to the stage-2 group.
- R3 E25 · apply · X/beads_b.txt:183 · BD-129 deps add `loc` (BD-027, WK0).
- R3 E26 · apply · X/beads_b.txt:483 · BD-192 deps add `dr04` (BD-143); R2 ruling row 90 added the br edge.
- R3 E27 · adapt · X/tmpl.md (`{{GRAPH}}`; no hand edit) · the count is generated: "**edges:** 1265", not 1258. The
  nine edges are R1 E20 (BD-111 → BD-053), R2 E5, E6, E9 (BD-213 → BD-163), E29, E30 and R3 E21, E25, E26.
- R3 E28 · adapt · X/tmpl.md:12 (`{{NEDGES}}`) · the §70 summary row renders "1265 edges"; the drafter-notes result
  line follows.
- R3 E29 · apply · X/beads_c.txt:223 · BD-243 pri 2 → 1.
- R3 E30 · apply · X/beads_c.txt:227 · BD-244 pri 2 → 1.
- R3 E31 · apply · X/beads_c.txt:231 · BD-245 pri 2 → 1.
- R3 E32 · apply · X/beads_c.txt:236 · BD-246 pri 2 → 1.
- R3 E33 · apply · X/beads_c.txt:278 · BD-333 pri 2 → 1.
- R3 E34 · apply · X/beads_b.txt:121 · BD-126 pri 2 → 1.
- R3 E35 · apply · X/beads_c.txt:389 · BD-264 pri 3 → 2.
- R3 E36 · apply · X/beads_c.txt:394 · BD-346 pri 3 → 2.
- R3 E37 · apply · X/beads_c.txt:488 · BD-273 pri 3 → 2.
- R3 E38 · apply · X/beads_a.txt:518 · BD-099 pri 1 → 0.
- R3 E39 · apply · X/beads_b.txt:162 · BD-138 pri 1 → 0.
- R3 E40 · apply · X/beads_b.txt:179 · BD-377 pri 1 → 0.
- R3 E41 · adapt · X/tmpl.md (`{{GRAPH}}`), X/beads_c.txt:467 · the priorities line is generated, so the proposed
  "recounted by the lead …" sentence would go stale; it renders "P0 173, P1 125, P2 47, P3 31, P4 1". E41 counts "the
  R1 and R2 rows for BD-260, BD-262, BD-270", but R2 filed no BD-270 row (R2 ruling row 96: "Applied as satisfied:
  all six are already p2 in `br`"; P3_C10 moved the epic BD-270 to br P2). By ruling 39 and the epic rule of R1 E23
  (P3-L1), BD-270's cell moves 3 → 2, below the M5 exit's P1, so plan and br agree. Revert this one cell if the lead
  rules otherwise.

## Handoff

- `logs/P3R_errata_handoff.md`: `plan_parts/INTEGRATION_NOTES.md:1037` still states "1256 edges" (R3 E27/E28
  consistency).

## br notes for the lead (no `.beads/` access here)

- Plan edges whose br presence the rulings confirm: BD-170, BD-175 → BD-166 (R2 E5/E6), BD-240 → BD-216 (R2 row 59),
  BD-367 → BD-207 (R2 row 80), BD-169 → BD-162 (R3 ruling 35), BD-129 → BD-027 (R3 ruling 41), BD-192 → BD-143 (R2
  row 90), BD-111 → BD-053 (R1 ruling 33).
- Not confirmed by any ruling, so please check with `check_br.py`: BD-213 → BD-163 (added because gen.py requires a
  gate producer on its exit; it is already a transitive ancestor), and BD-163's `log:gate` label. R2-13 says the
  `gate:G-GYM-04:M1` label is in br.
- BD-270: plan cell now 2; P3_C10 records br P3 → P2 for the epic.
