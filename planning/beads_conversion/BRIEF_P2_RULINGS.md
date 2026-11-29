# Round P2R: rule on the open questions, plan errors and requests from polishing round P2

Round P2 polished all 605 beads in 15 thematic slices. Its logs are `logs/P2_T*.md`, and each one records:
- "questions for the lead";
- quoted "plan errors";
- cross-slice change requests, in `logs/P2_requests.md`. A row there that does not end in `APPLIED <slice>` is unapplied.

Round P2R resolves every one of these items in your slice.

## Method

Follow `planning/beads_conversion/BRIEF_P1_RULINGS.md` exactly: its hard rules, the eight ruling principles in order of
precedence, the process and the concurrency rules. The differences are:
- **Inputs:** the P2 logs and requests named in your prompt, not the stage-2 logs.
- **Binding earlier rulings:** the P1 rulings (`logs/P1_rulings_S*.md`), the P1 lead decisions
  (`logs/P1_lead_decisions.md`) and the plan errata already applied (`planning/plan_parts/LEAD_INTEGRATION_LOG.md`)
  are binding. Never contradict one. If an item seems to require that, record it as a lead question in your rulings
  file with both quotes, and leave the bead as it is.
- **Last children of split EPIC beads:** a bead that blocks on a split EPIC bead must also block on the EPIC's last
  child, which holds its acceptance. This is check G7 in `check_br.py`. Keep it true for any edge you add.
- **Unapplied requests:** apply each unapplied request whose target ref is in your slice, then append
  `APPLIED P2R-<slice>` to its row. Apply it only after checking it against the plan and the rulings. If it is wrong,
  append `REJECTED P2R-<slice>: <reason>` instead.
- **Plan errors:** each confirmed plan error becomes an erratum row in your errata file (file or §, old text, new text,
  reason). Quote the old text verbatim from the current assembled plan
  (`COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md`; use `plan_tool.py`). If it is not an error, record why.
- **Stale "report to lead" notes:** where a bead still says "report to lead" or "open question for the lead" about an
  item you rule on, replace the note with the ruling.

## Output

Write three files in `planning/beads_conversion/logs/`:
- `P2R_rulings_<slice>.md`: one row per item, with these columns: source (log file plus item, or request row), the
  question in one line, the ruling, the principle, the plan quote, and the beads changed.
- `P2R_errata_<slice>.md`
- `P2R_owner_<slice>.md`

Then run `python3 planning/beads_conversion/check_br.py --ids <refs you touched>`. It must report 0 errors, G7
included, and `br dep cycles --json` must be empty.

Print exactly `PASS P2R <slice> items=<n> resolved=<n> owner=<n> errata=<n> requests_applied=<n> requests_rejected=<n> beads_changed=<n>`,
followed by at most 8 lines.
