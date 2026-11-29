# P1 errata applied · I1 (§70–§72 sources)

Files: `plan_parts/gen_partXI/tmpl.md` and `plan_parts/gen_partXI/beads_{a,b,c}.txt` (paths below are relative to
`planning/plan_parts/gen_partXI/`). Backups: `plan_parts/.bak_pre_dref/{tmpl.md,beads_a.txt,beads_b.txt,beads_c.txt,beads_export.json}.pre_P1`.
`14_partXI.md` regenerated; check_beads and check_gates pass (377 beads, 1236 edges, 0 cycles, 0 later-phase deps,
missing/late/ghost 0, `promoted_failures False`); `beads_export.json` refreshed. Line numbers are the `@`/`#` line of the
bead or WP, or the tmpl.md line. Handoff blocks are in `P1_errata_handoff.md` under "I1 ·". Slices S1–S5.

## S1

- S1 E1 · adapt · beads_a.txt:212 · BD-043 `gate=G-SUB-RESOLVE:qty xv=scoped`, "I Pass or registered scoped disposition"; the index row is generated from it, and the inventory row carries gen.py's scoped text "Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld)"; BD-104 deps add BD-043 (the join).
- S1 E2 · apply · beads_a.txt:210 · WP-M0-02 gates cell as given.
- S1 E3 · adapt · beads_a.txt:192 · child beads are not `@` rows (brief), so BD-281's text says "The child task BD-281.1 first runs §66.2's runtime clauses on BD-039's candidate lock … This bead re-runs that suite on the committed lock; a clause without a passing run reads Pending." The BD-281.1 edge stays in br.
- S1 E6 · apply · beads_a.txt:221 · BD-045 deps add BD-033, with the `JobBudgetDecl` parity text.
- S1 E21 · adapt · tmpl.md:302 · the kill-index row is written by gen.py; added under the index: "KILL-VV-COST is measured from WK0 by ⟦ci⟧ and binds from M1 (§67.2): its decision record reads NotFired or Pending at WK0, and Fired, NotFired or Pending from M1." The row change went to the handoff file (gen.py).
- S1 E22 · apply · beads_a.txt:176 · WP-M0-01 owner set adds forl-store (G-STORE-01, BD-294).
- S1 E24 · apply · beads_a.txt:546 · BD-104 deps add BD-036; text cites BD-036's evaluator over scoped `GateRunRef`s (§70.15).
- S1 E25 · apply · beads_a.txt:153 · BD-375 deps add BD-012; the ASY-12 basis cites the captured terms page.
- S1 E26 · apply · beads_a.txt:460, :532 · BD-089 deps add BD-022; BD-325 deps add BD-022, BD-037.
- S1 E27 · adapt · beads_a.txt:198 · the edge cannot be placed (BD-099's WP is later in file order and it would make a WP cycle); wrote "The M0 bridges under test come from ⟦fsimw⟧; that blocking edge is held in `br` only, because ⟦fsimw⟧'s WP is listed after this one (§72.1 order). A bridge the manifest or the selected closure excludes reads NotApplicable; a manifest bridge not yet installed reads Pending." The edge went to the handoff file.
- S1 E29 · apply · beads_a.txt:43 · BD-011 "§49.7 Order 3 (`WK0-08`)".
- S1 E30 · apply · beads_a.txt:39 · BD-010 `published` in the capture record, mapped to `AvailabilityInterval`.
- S1 E31 · adapt · beads_a.txt:7 · BD-002: "two independent devices on different media, operator-owned, one off-site, neither on scratch (§49.7; scratch storage such as `$BIG_SCRATCH` never counts)" (matches §72.2 rule 9).
- S1 E36 · apply · beads_a.txt:84 · BD-019 adds App. K.5's item (five watch items).
- S1 E37 · adapt · beads_a.txt:88 · BD-020: "the §25.1 `TimeTriad` (`sim: SimTimeNs`, `civil`, `stamp`) and the `SimTimeNs`, `SimDurationNs` and `UtcInstant` types (ADR-024)" (the triad's fields, as §25.1 defines them).
- S1 E39 · adapt · beads_a.txt:64 · merged with S2 4 and the lead's TSA decision: "two independent RFC 3161 receipts (§52.4) and a public commit hash (OPEN-DEL-01 default); a one-TSA-plus-git record is stored as `SingleTsaPlusGit`, labelled, and never counted … A receipt whose CMS signature cannot be verified does not count; the verifying crate stays [U] until admitted, with the pinned `openssl ts` reference as the differential oracle."
- S1 E41 · adapt · tmpl.md:26, :138 · M1 kill cell: "KILL-SP-TRACT (⟦m1exit⟧) → freeze unit breadth" (the cell pairs kills with fallbacks; §67.2); §70.5 Kills row gets the same kill with its §67.2 trigger.
- S1 E43 · apply · tmpl.md:180 · "FE-17 governs:" prefix; later replaced by S5 13's fuller rewrite of the same cell.
- S1 E44 · adapt · tmpl.md:86, :216; beads_c.txt:155 · rule 10 as given; §70.11 note as given; the M2-PILOT inventory is generated, so BD-235 deps add BD-213 and the row renders "BD-213 | M1 exit review … | the earlier exit record closed". BD-003 (beads_a.txt:11) also says "(absolute; the day count is derived when read)". br edge in the handoff file.
- S1 E48 · apply · tmpl.md:51 · alloc line extended as given.
- S1 E54 · apply · beads_a.txt:153 · BD-375 liveness: 508 `use_grant_missing` and 508 `use_action_not_granted` (§49.3 rule 1).
- S1 E55 · apply · beads_a.txt:210 · WP-M0-02 owner set adds xtask.
- S1 E56 · adapt · beads_a.txt:94, :102 · BD-021 L-11 as given; BD-023 title: "(layer direction, L-1; L-4 confinement, INV-OWN-01 and INV-RT-02: only forl-runtime names asupersync, only forl-qty names fs-qty)", plus an L-4 liveness clause.
- S1 E58 · adapt · beads_a.txt:212 · as given, plus "one scoped `GateRunRef` per ISA, scoped to BD-281's selected-closure digest and path … Missing evidence on an ISA reads Pending, and BD-104 joins this arm with BD-281's record"; citations "(§60.3; FX-EDR-10)" and "the single §57.4 definition".
- S1 E59 · apply · beads_a.txt:126 · BD-029 adds `RightsLabel` and the S0 `WorkMeter`/`Stop`/`WorkUnits`.
- S1 E60 · adapt · beads_a.txt:172 · as given, plus "⟦ci⟧'s KILL-VV-COST record reads NotFired or Pending here; the kill binds from M1 (§67.2)" (agrees with E21/E67).
- S1 E61 · apply · beads_a.txt:55 · BD-013 records 00a and 00b copy evidence and links BD-038's appended receipt.
- S1 E62 · apply · tmpl.md:266 · "…, and ⟦m0exit⟧ depends on it directly" (renders BD-104).
- S1 E63 · adapt · beads_a.txt:23 · as given, plus "a missing Basic Plus file leaves the row `Partial`".
- S1 E64 · apply · beads_a.txt:19 · BD-005 FOIA quarantine-only sub-manifest.
- S1 E65 · apply · beads_a.txt:68 · BD-015 F8 conditioned on BD-375's `Analyze` basis.
- S1 E66 · apply · beads_a.txt:80 · BD-018 refuses negative, missing or undeclared values.
- S1 E67 · adapt · beads_a.txt:114 · as given, plus "Sum core-hours across the batch and, from M1, fire above 32" so the firing sentence agrees with binding from M1.
- S1 E68 · adapt · beads_a.txt:162 · as given, plus "reported per kind, with a combined share only under a conversion declared before the run" (E48) and "recording whether an M0 gate is open" in the BET-18 liveness.
- S1 E69 · apply · beads_a.txt:202 · BD-041 Pending while the source is unconfigured.
- S1 E70 · apply · beads_a.txt:166 · BD-038 outcomes 505, 506 (two subcases) and 601 `same_machine_rehash` (all already in §60.9).
- S1 E71 · adapt · beads_a.txt:122 · as given, plus "The receipt carries the §62.6 field set, including `job_budget`, under the `forl.receipt.v1` tag; ⟦wire⟧ later decodes it as a regression fixture (§62.6)" (ruling G02-12).
- S1 E72 · adapt · tmpl.md:367 · as given, plus "(a digest that does not reproduce is a finding, never an edit)".
- S1 E74 · apply · tmpl.md:266, :380 · §70.15 sentence as given (+ "(FE-41)"); §72.2 rule 6 mirrors it: "each a scoped record keyed by scope digest, never a new issue".

## S2

- S2 1 · apply · beads_a.txt:247 · BD-051 `Assertion{origin}`.
- S2 2 · apply · beads_a.txt:231 · BD-047 `PublicObserved` `Observation`.
- S2 4 · adapt · beads_a.txt:64 · merged into BD-014 with S1 E39 (quoted there).
- S2 22 · adapt · beads_a.txt:265 · acceptance as given ("share ≥ τ_ret … an origin at exactly τ_ret is retained"); title "spill at or above τ_ret". §20.1 and the appendix copies went to the handoff file; §14.7 already agrees.
- S2 33 · adapt · tmpl.md:428 · "ISO week, allocation-log source, share on active allocation per kind and any declared combination (§70.2 rule 2), warning or kill state; diagnostic columns: closes, ahead closes, exempt closes" (agrees with E48/E68).
- S2 38 · apply · beads_a.txt:277 · BD-057 "shipped" defined per phase.
- S2 53 · apply · beads_a.txt:323 · BD-064 reconciles to the company file's total.
- S2 58 · adapt · beads_a.txt:382 · "relays BD-312.4's credit tapes (`EPA-24`, `CA-25`, `CA-41`; BD-312.4 is a child task of ⟦forecastfeeds⟧)"; the §52.6 Delivery change went to the handoff file.
- S2 62 · apply · beads_a.txt:484 · BD-296 title (a)–(i) and arms; the §70.17 row follows.
- S2 63 · adapt · beads_a.txt:536 · title "Refusals that teach (meta P-17; §41.8)", which keeps the meta tag as S3 E1/E58 do.
- S2 64 · adapt · beads_a.txt:536 · as given, keeping "showing the typed fix applied and the call succeeding".
- S2 65 · apply · beads_b.txt:600 · BD-207 harmless edit passes.
- S2 66 · apply · beads_b.txt:586 · BD-299 title; the §70.17 row follows.
- S2 67 · apply · beads_b.txt:620 · BD-326 held-out genesis defined.

## S3

- S3 E1 · apply · beads_b.txt:23 · BD-109 "(meta P-15; §14.11, §55)".
- S3 E3 · adapt · beads_b.txt:643 · "I observed (ADR-029; Pass needed only for the track's own claim)", the S4 34/35 wording; applied to all 14 G-XT producers (BD-358–BD-371) so the index agrees.
- S3 E5 · apply · beads_b.txt:15 · BD-107 TOY §15.6 pair.
- S3 E31 · apply · beads_b.txt:289 · BD-154 BET-SP-06.
- S3 E32 · apply · beads_b.txt:183 · BD-129 lint L-9.
- S3 E37 · adapt · beads_b.txt:320 · `gate=G-HSE-03:in-season` and "I Pass on the in-season arm; composite G-HSE-03 after :fixture (BD-306) and :in-season"; BD-213 reads the composite.
- S3 E40 · apply · beads_b.txt:353 · BD-166 §36.5 reading.
- S3 E48 · handoff · beads_b.txt:452 · the "(§70.5 predicate)" text comes from gen.py `OTHER_PREDICATES`; change "70.5" → "66.4" (handoff file).
- S3 E58 · apply · beads_b.txt:341 · BD-163 "(meta P-08; App. D.3 item 4)".

## S4

- S4 3 · adapt · beads_b.txt:154 · as given, plus "and a random-walk or PD-06 generator fails it" (the §66.4 planted generators).
- S4 5 · adapt · beads_b.txt:158, :162, :650 · arm keys as gate flags: BD-139 `G-REG-06:edge-tuples`, BD-138 `G-REG-06:transaction` with the §29.5 arms (FX-EDR-18 planted defect, `PermittedUnderGrant` honest control); BD-213 deps add BD-138 and read "G-REG-06 reads Pass only when both scoped records … pass".
- S4 11 · apply · beads_b.txt:408 · WP-M1-09 crates cell.
- S4 21 · adapt · beads_c.txt:79 · deps add BD-283; acceptance as given plus "(its version read from ⟦fork⟧'s receipt and equal to the version ⟦g_sp03⟧ measured)".
- S4 25 · apply · beads_c.txt:87 · BD-350 `xv=observed`; the export now reads `exit_verdict` "observed".
- S4 28 · adapt · beads_c.txt:96 · as given, with the NotApplicable clause in parentheses and "and all admitted scope stamps" kept.
- S4 30 · adapt · tmpl.md:170 · a "**Shared M2 branch.**" paragraph under §70.7, not a new §70.x number (it would renumber §70.8–§70.17): "⟦m2exit⟧ requires or observes each one as its §70.17 inventory lists (the `M2 shared` rows of the gate index), and the track producers among them (WP-M2-06) are observed, never blocking (ADR-029)."
- S4 31 · adapt · beads_c.txt:174 · "BTC editions (BTC: expansion [U], defined by the lead at first use)"; the §32 and F.14 mirrors went to the handoff file.
- S4 32 · adapt · beads_c.txt:216 · BD-374 (`speccards`) added to BD-242's O line, so the inventory row is generated as observed; it is direct, so there is no "reaches the exit through BD-236".
- S4 34 · apply · beads_c.txt:204 · BD-366 "I observed (ADR-029; Pass needed only for the track's own claim)".
- S4 35 · apply · beads_c.txt:209 · BD-367, same I line.
- S4 36 · apply · beads_c.txt:216 · "G-M2P-PROG (produced by ⟦p_fwd⟧; recorded through the ⟦p_exit⟧ pilot exit)" (renders BD-232, BD-235).

## S5

- S5 1 · apply · beads_c.txt:231 · BD-245 title adds "(decider of record ⟦faprep⟧; BD-245.2 writes the M3-scoped refresh record)" (renders BD-126); the §70.17 M3 row follows.
- S5 2 · adapt · beads_c.txt:314 (BD-358 …) · the M3 G-XT rows already read observed from S3 E3/S4 34–35; kept one wording for all 14 G-XT rows: "observed (ADR-029; Pass needed only for the track's own claim)".
- S5 3 · adapt · beads_c.txt:339 · the prerequisite column is the transitive reduction, so "M3-03" is right there; the gates cell now says "M3 exit record (its beads depend on WP-M3-01, WP-M3-02 and WP-M3-03 directly; the reduced prerequisite column shows M3-03, which depends on the other two; WP-M3-05's track producers are observed)".
- S5 4 · apply · beads_c.txt:268 · WP-M3-03 name as given.
- S5 5 · adapt · tmpl.md:457 · the quoted row is the §72.5 phase-count table (generated), so a note follows it: "A phase range counts every bead of the phase; the §70.17 inventory, not this table, says which ones the exit needs. In M3, BD-247, BD-254–BD-256, BD-258, BD-355 and BD-356 are M3 beads but not exit prerequisites, and the track producers BD-358, BD-359, BD-361, BD-363 and BD-370 are observed." BD-257 is left out because it is a dep of BD-259; BD-355/356 were added from the graph.
- S5 7 · apply · beads_c.txt:306 · BD-355 deps add BD-354.
- S5 9 · apply · beads_c.txt:252 · BD-249 deps add BD-130.
- S5 13 · apply · tmpl.md:180 · as given; §70.1 M3 row (tmpl.md:29) and the deviation note (tmpl.md:490) now say "keep the admitted M1 backend" too.
- S5 14 · apply · beads_c.txt:295 · BD-257 "BET-WAR-03".
- S5 16 · adapt · beads_c.txt:341 · as given; the next clause "children are added to the epic's WP in the bead DSL, regenerated and imported by BD-036" became "The children of record (BD-260.1–.4, BD-263.1–.3, BD-264.1–.4, BD-267.1–.4, BD-347.1–.2, BD-334.1–.3) keep their refs, so ⟦beadimp⟧'s re-import creates no duplicates" (ruling G12-I18).
- S5 26 · adapt · beads_c.txt:424 (BD-364 …) · same as S5 2 for the M4 rows.
- S5 27 · apply · beads_b.txt:625 · "⟦m4records⟧ (BD-334.3) produces PD-07 after the FOIL-1 slice, and ⟦m4exit⟧ records the 8/8 matrix".
- S5 28 · apply · beads_c.txt:411 · WP-M4-04 crates as given.
- S5 31 · apply · beads_c.txt:510 · BD-274 title as given (the exit heading and M6 inventory row follow); its acceptance now says "⟦adopt5⟧ decides KILL-M5-SCALE on the §67.2 below-band trigger …, and this exit records that decision"; WP-M5-03 gates (beads_c.txt:508) "M5 exit record, recording KILL-M5-SCALE (decided by BD-335)".
- S5 32 · apply · beads_c.txt:455, :476 · WP-M5-01 adds "G-M5-ADOPT and KILL-M5-SCALE (BD-335)"; WP-M5-02 drops KILL-M5-SCALE.
- S5 35 · apply · beads_c.txt:517 · "the other §16.2.8 L2/L3 models".
- S5 37 · adapt · beads_c.txt:517 · BD-275 `xv=scoped` plus the BD-288 edge make the row; gen.py writes the generic "Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld)". The named fallback ("the calibrated L1/L2 path runs", offline oracles calibration-only) is in BD-275's acceptance.
- S5 38 · apply · beads_c.txt:547 · BD-288 deps add BD-275.
- S5 39 · apply · tmpl.md:213 · as given.

## Other P1 edges written into deps (P1 rulings, edges already in br)

BD-058 += BD-045, BD-376; BD-059 += BD-034; BD-060 += BD-032; BD-070 += BD-064, BD-069; BD-071 += BD-067;
BD-080 += BD-025; BD-084 += BD-083; BD-100 += BD-086; BD-102 += BD-086; BD-116 += BD-060; BD-300 += BD-118, BD-120;
BD-158 += BD-034; BD-160 += BD-131; BD-330 += BD-124. Edges that cannot be placed in file order (WP cycles) are listed
in the handoff file.
