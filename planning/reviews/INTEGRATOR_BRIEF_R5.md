# Round-5 integrator brief (confirmation round)

You integrate round-5 review revisions into the plan's part files in place. Be meticulous. This is the
planning-workflow integration step: "integrate these revisions to the markdown plan in-place … at the end, tell me
which changes you wholeheartedly agree with, which you somewhat agree with, and which you disagree with."

## What round 5 found

- **Gemini (whole plan):** "nearly at steady state". 4 STRUCTURAL items, all residuals inside round 4's own
  contracts.
- **Codex (Parts III–VII):** "the main design is converging". 9 items tagged STRUCTURAL, all local edge-case
  correctness. The lead recomputed every Codex number and all of them reproduce.
- **No reviewer proposes a new crate, phase, gate id, refusal id or feature tier.**
- **Self-containment:** 10 of 24 fresh beads are READY, up from 4 of 24 in round 4.
- **Justification:** JUSTIFIED 5, THIN 4, MISSING 0, INCONSISTENT 3 of 12.

The work is closing residuals, not redesign. Keep every fix local: one home, plus its mirrors.

## Hard rules

- First read the first 100 lines of `/Users/jemanuel/projects/AGENTS.md`.
- **Never delete any file or directory.** Never touch `~/.local/share/coding-agent-search` or `/private/tmp/claude-501`.
  Signal no process you did not start.
- Edit **only** your group's files. The other group is editing the other files concurrently. Never edit
  `planning/PLAN_SPINE.md`; spine issues go to the lead as questions.
- Keep every heading. Keep the labels FACT / DESIGN / HYPOTHESIS / TARGET / OPEN / TOY / [U]. Never invent a citation.
  Do not drop features or depth.
- Recompute every number you change, using python3.
- Backups are `planning/plan_parts/.bak_pre_dref/*.pre_R5` and `.bak_pre_dref/gen_partXI.pre_R5/`.

## Groups

| Group | Files (edit only these) | Integrator | Inputs | Disposition |
|---|---|---|---|---|
| R5-A | `01_part0_partI.md` … `11_partVIII.md` | Claude | all 12 of `R5_cod_1.md`; the 01–11 portions of `R5_agy_1.md`, `R5_cc_J2.md` and `R5_cc_S2.md` | `R5_A_DISPOSITION.md` |
| R5-B | `12_partIX.md`, `13_partX.md`, `15_appendices.md`, `gen_partXI/` including `gen.py` (then regenerate `14_partXI.md`) | Codex | all of `R5_cc_S2.md`; the 12–15 and generator portions of `R5_agy_1.md`, `R5_cc_J2.md` and `R5_cod_1.md` (its §66 and bead mirrors); **ruling 16** | `R5_B_DISPOSITION.md` |

For a multi-file proposal, apply only the portion in your files. Write every other portion as a "Cross-part
follow-up" with the target file, an exact quoted anchor, the replacement text and the proposal id. The lead applies
those follow-ups at close.

## Lead rulings (binding)

16. **Kills are decided by beads (R5-cc_S2, finding 1). R5-B.**
    - Every kill in §67.2 gets a deciding bead: a `kill=KILL-X[,KILL-Y]` key on the bead's `@` line in
      `gen_partXI/beads_*.txt`.
    - The decider is the bead that runs the trigger's measurement, at or before the kill's phase. Prefer an existing
      bead that already produces the gate the trigger reads. Add a bead only when no existing bead measures the
      trigger, and justify each one.
    - `gen.py` renders "Decides KILL-X (§67.2 trigger)" into that bead's acceptance cell, just as ruling 2 renders
      gate keys.
    - Every §67.2 Phase cell must carry a phase. A bare § home ("§55", "§32.7") moves into the Trigger cell, and the
      Phase cell gets the phase of that home's gate or bead.
    - `check_gates.py` (lead tool, read-only to you) now reports `warning_kill_undecided` (41 now),
      `warning_kill_not_named_in_decider_row`, `warning_kill_decider_late`, `warning_kill_key_not_in_register` and
      `warning_kill_phase_unparsed` (16 now). **All five must reach 0.**
    - Also add a §71.2 rule and a §72 convention sentence stating the kill-decider rule.
17. **G-GYM-05 has one empirical pass rule (R5-cod_1-03 and R5-cc_S2, finding 2).** The rule is §38.6's: a one-sided
    exact 95% upper bound on the false-promotion rate ≤ 2α over the 400 dev campaigns. α stays the campaign's
    error-control target. Align §66.5, BD-215 and every mirror. Use Codex's verified operating characteristic:
    at true 5%, the bound rule accepts 98.10% of audits and the observed-fraction reading 55.91%.
18. **Credit-price domain (R5-cod_1-04).**
    - A dynamic credit-price card must keep C_t ≥ 0. Adopt the admissible behaviour Codex proposes at zero.
    - The (30.7) retirement LP refuses a negative price input with an existing code. Prefer a subcase of the
      domain-law code that §60.9 already uses for out-of-domain inputs; do not mint a code.
    - M1's flat discounted fallback stays as it is.
19. **Research-report citations use RR1–RR6** (Part 0's convention, 296 uses). The two bare "R4 §" research
    citations become "RR4 §": §0.8 ADR-014 and §35.5. In §0.8, "lead rationale recorded in R4" becomes "lead
    rationale recorded in review round 4".
20. **Ruling 15a stands.** Apply R5-cc_J2-08: ADR-018's gates-over-dates grounding comes from B5 §7, B5 §9.1
    (HYPOTHESIS) and App. L.1 E030. Chemistry's own reason stays [U].
21. **Rounds 1–4 rulings stand** (`INTEGRATOR_BRIEF_R4.md` rulings 1–15a) unless a round-5 proposal shows one is wrong.
    If it does, say so in your disposition and apply the narrowest correction.
22. **No new code or gate id.** A new bead is allowed only under ruling 16 or for an undecided P0 source ingest
    (R5-cc_S2: NRC FED-26). Give each one a pinned next-free id, a phase at or before its consumers, and real
    dependency edges.

## When done

1. Run `cd planning/plan_parts && python3 assemble.py --check-only`. It must report 72 sections, appendices A–L, and
   nothing missing, duplicated or out of order.
2. R5-B also runs `python3 gen_partXI/gen.py 14_partXI.md && python3 check_beads.py && python3 check_gates.py`.
   All must exit 0. Both gate-naming warnings and all five kill warnings must be 0, with 0 cycles and 0
   later-phase dependencies.
3. Write your disposition file in `planning/reviews/`. It must contain:
   - one row per proposal touched (id, severity, STRUCTURAL/MARGINAL, verdict, reason, sections);
   - recomputations;
   - cross-part follow-ups;
   - lead questions;
   - check outputs;
   - the three agreement lists.
4. Print exactly: `PASS INTEGRATE DONE reviews/<your disposition file>`.

## Lead rulings added at integration (R5-B lead questions)

23. **BET-01 case count (R5-B LQ-1).** BD-155 preregisters three things by digest before any oracle evidence: the
    frame (crude pairs and modes drawn from the §15 library), the null (flip rate ≤ 10%, the bet's threshold) and the
    alternative flip rate. The case count n is the smallest n at which a one-sided exact binomial test at α = 0.05
    rejects the null with power ≥ 0.8 at that alternative. TOY (lead recomputation; it does not set the
    alternative):

    | Alternative | n | Reject at X ≥ |
    |---|---|---|
    | 0.20 | 78 | 13 |
    | 0.25 | 40 | 8 |
    | 0.30 | 25 | 6 |

    If the frame cannot supply n cases, BET-01 records `Untested (underpowered)` with the shortfall. It never
    passes on fewer cases.
24. **Lubes, asphalt and IW-30 (LQ-2).** These specialty claims stay `Pending`. The closing sweep attaches them to the
    WP that ships the M2′ L1 unit cards, found by grep. Their oracles and deep-research case #8 become a named OPEN
    item; do not invent them.
25. **The M6 1.5% arm and KILL-M6-L3 limits (LQ-3).** Recorded as an OPEN decision at the M5 split. Until then the
    admitted L1/L2 path governs (Codex's proposal, accepted).
26. **Seed-noise band and BD-349's blinded rule (LQ-4).** The deciding bead preregisters both, by digest, before any
    rating or ranking is viewed. The band is the 95% interval of the rank statistic over the preregistered seed
    panel. The values themselves are execution evidence.
27. **The three §52.6 M0 products without a producer (LQ-5).** Add one bead, the next free id, to WP-M0-06: "§52.6 M0
    public product views".
    - It covers the crude-quality tracker (EIA-814 relay via BD-064), the PADD and Canadian-region tightness
      dashboards (BD-312, BD-067) and the compliance-credit cost tracker (BD-312's credit tapes; CA-41 with notice).
    - Deps: BD-073, BD-297, BD-064, BD-312, BD-067.
    - Acceptance: each view renders relayed values only, carries its rights tier and notice, and passes BD-297's
      GRD-PUB-01..06 corpus. A planted Tier-C value is refused (the liveness pair).
    - §52.6 names it.
28. **The checker (LQ-6).** Done by the lead.
    - Gate naming (warning 5) and the five kill checks (6) are now **failures**, and a fault injection was confirmed
      (exit 1).
    - New warning 7, `gate_row_without_liveness` (R5-cc_S2-10), has a baseline of 75 of 284 keys. It stays a warning:
      evidence-only gates exist. It becomes the main target for bead polishing.
