# Round P3R: rule on the open questions, plan errors and requests from polishing round P3

Round P3 polished all 626 beads in 16 crate slices. Each log `logs/P3_C*.md` records questions for the lead and quoted
plan errors. Cross-slice change requests are in `logs/P3_requests.md`; a row with no `APPLIED` or `REJECTED` mark is
open. P3R resolves every one of these items in your group.

## Method

Follow `planning/beads_conversion/BRIEF_P2_RULINGS.md` (and through it `BRIEF_P1_RULINGS.md`: hard rules, the eight
ruling principles in precedence order, process, concurrency, optimistic writes, G7). The differences:

- **Inputs:**
  - the `logs/P3_C*.md` logs of your group's slices: all "questions for the lead", "plan errors" and anything marked
    for the lead;
  - the open request rows assigned to your group in `p3r_groups.json` (`rows.<group>`, by line number in
    `logs/P3_requests.md`).
- **Binding earlier rulings** (never contradict one; if an item seems to need that, record a lead question with both
  quotes and leave the bead):
  - the P1 and P2R rulings (`logs/P1_rulings_S*.md`, `logs/P2R_rulings_R*.md`);
  - the lead decisions in `logs/P1_lead_decisions.md`, including the new section **"P3 lead decisions"**: P3-L1 phase
    priorities, P3-L2 one test-dependency policy, P3-L3 no epic-count edits;
  - the plan errata already applied (`planning/plan_parts/LEAD_INTEGRATION_LOG.md`).
- **Applying a request:** use the stated change only after checking it against the plan, the rulings and P3-L2. Then
  append ` APPLIED P3R-<group>` or ` REJECTED P3R-<group>: <reason>` to the end of that row. Edit only that row's line
  (other rulers edit other rows at the same time): re-read the file just before writing and change exactly one line.
  - A row that names refs in several groups: apply it to all of them, using optimistic writes.
- **P3-L2 sweep:** for each bead in your group whose test plan uses a dev-dependency or a moved test target, check it
  against P3-L2 and fix any breach (move the test, keep every case).
- **Errata:** quote old text verbatim from the current assembled plan (`plan_tool.py`). Erratum candidates noted in
  the logs (for example the §66.4 and §67.3 ones from C10, the §69.7 one from C01 and the §72.7 and §72.2 ones from
  C16) become rows in your errata file if confirmed.

## Groups

- **R1:** C01_xtask, C02_s0_core, C03_vv_verify, C04_unitops_flowsheet, C05_materials_integrity
- **R2:** C06_world_truth, C07_gym, C08_arena_baselines, C09_ingest_public, C10_market_recon, C11_archetype_claims
- **R3:** C12_plan_opt_rules, C13_treasury_capital_workforce, C14_surfaces, C15_authority_workers,
  C16_graph_hygiene_epics, plus the unmapped C16 lead row (line 98)

## Output

Write `logs/P3R_rulings_<group>.md`, `logs/P3R_errata_<group>.md` and `logs/P3R_owner_<group>.md`, with the same
columns as in P2R. Then run `python3 planning/beads_conversion/check_br.py --ids <refs you touched>`: it must report
0 errors, G7 included. `br dep cycles --json` must be empty.

Print exactly `PASS P3R <group> items=<n> resolved=<n> owner=<n> errata=<n> requests_applied=<n> requests_rejected=<n> beads_changed=<n>`,
followed by at most 8 lines.
