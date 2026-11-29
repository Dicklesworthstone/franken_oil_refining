# Polishing round P1: rule on every open question and plan inconsistency from stage 2

During stage 2, the elaborators logged each quoted plan inconsistency and each open question for the lead in
`planning/beads_conversion/logs/stage2_*.md`. Round P1 resolves every item in your slice of those logs. Each item is
either resolved in the beads, or routed to the owner with the plan's default applied. Every ruling is recorded.

## Hard rules

- Read the first 100 lines of `/Users/jemanuel/projects/AGENTS.md` first.
- **Never delete any file.** No git. Never edit plan files: you write errata, and the lead applies them.
- Change beads only with the `br` CLI. Run every command from `/Users/jemanuel/projects/franken_oil_refining` with
  `RUST_LOG=error` and `--lock-timeout 60000`. Use `bv --robot-*` only; never run bare `bv`.
- **Do not oversimplify. Do not lose any feature.** A ruling may add, sharpen or reconcile. It never deletes a
  requirement, arm, denominator, planted defect, honest control, fallback or refusal that the plan states.
- Look up every fact with `planning/beads_conversion/plan_tool.py` (`card`, `sec`, `gate`, `kill`, `grep`, `spine`).
  People appear only by role.

## Ruling principles, in order of precedence

1. **Where the plan conflicts with itself:**
   - The spine (`planning/PLAN_SPINE.md` FE-01..FE-41, ADRs, lead rulings) wins over Part text.
   - Next comes the canonical home:
     - §66 canonical gate rows for gate predicates;
     - §67.2 for kill triggers;
     - §60.9 for refusal codes and exits;
     - §60.3 for crate ownership and dependencies;
     - §10.6 for calibration types;
     - the EDR-3 homes for the other governing types.
   - Last come the defining Part's detailed text, then summaries and tables.
   - A lead erratum already applied to the plan wins over everything else. Check
     `planning/plan_parts/LEAD_INTEGRATION_LOG.md`, the rows from "EDR round closed" onward.
2. **Missing refusal code.**
   - Never mint a new numeric code. Use the registered code of the right family (§60.9) and give it a new
     snake_case **subcase key**. This is how `reservation_conflict` → 306, `avoidability_witness_missing` → 704
     and `execution_projection_missing` → 933 were done.
   - The exit code is the family row's exit.
   - Record it in the bead (Failure modes and Tests) and as an erratum for the §60.9 table.
3. **Missing dependency edge.** A consumer that really needs a producer's artifact gets a blocking edge, provided
   it creates no cycle (`br dep cycles --json` stays empty) and no dependency on a later phase. If the edge would
   create a cycle, or point to a later phase, make the artifact a run-time input instead: the consumer reads it, and
   the result stays `Pending` until it exists. State that in both beads. Never remove a plan edge.
4. **Unowned invariant, type, registry or check.** Assign it to the bead whose crate owns it under §60.3, or that
   first produces it. Add it to that bead's scope, design, acceptance and tests. If no bead fits, create a child task
   under the right WP epic. Use the stage-2 conventions: template headings, external ref `BD-nnn.k` (next free k),
   labels, `parent-child`, blocking edges.
5. **Missing operating characteristic.**
   - If the design (n, threshold, p_good and p_bad) is stated or implied, compute P(pass) at both ends with python3
     and scipy, apply the §66.1 redesign rule (P ≤ 0.10 at p_bad and ≥ 0.80 at p_good, unless the row declares an
     exception), and record the numbers.
   - If the design is not stated, mark it `[U]` and add a fail-closed requirement: the `StudyDecl` must declare the
     OC before the run, or the run refuses (a subcase under the study-law family), with a test.
6. **Unstated thresholds, tolerances and bands.** Keep them `TARGET` or `[U]` and never invent values. Add the
   fail-closed rule: an undeclared value is refused before the run, never defaulted. A suggestion is allowed if
   labelled `Guidance (not a plan requirement):`.
7. **Owner-level questions** (OPEN-OWN-*, rights and licensing, pilot terms, policy for α budgets across claims,
   anything the plan routes to the owner). Do not decide them. Apply the plan's stated default, make the bead's
   behaviour under that default explicit, and add the item to your owner list.
8. **Ambiguous wording.** Choose the reading that is stricter for claims (fail-closed, fewer false promotions).
   State it in the bead as the binding reading. Add an erratum proposing plan wording.

## Process

For each item in your slice:

1. Find it in the log and re-read the beads it touches (`br show <id> --json`) and the plan text.
2. Decide under the principles above.
3. Apply it with `br`. For a large change, write `planning/beads_conversion/desc_p1/<ref>.md` and run
   `br update --description-file`. If the checklist changed, also run `--acceptance-criteria "$(python3
   planning/beads_conversion/extract_ac.py <file>)"`. Small changes go through `br update` options,
   `br dep add`, or `br comments add`.
4. Keep the bead's template headings intact. Every bead must still pass `check_br.py --ids <ref>`.

## Output

- `planning/beads_conversion/logs/P1_rulings_<slice>.md` gets one row per item, with these columns: item id
  (log file plus item number), the question in one line, the ruling, the principle number, the plan quote that
  grounds it, and the beads changed (ref and br id).
- `planning/beads_conversion/logs/P1_errata_<slice>.md` lists proposed plan-text corrections: file or §, old text,
  new text, and reason.
- `planning/beads_conversion/logs/P1_owner_<slice>.md` lists the owner questions: the item, the default applied,
  and what the owner must decide.

Then run `python3 planning/beads_conversion/check_br.py --ids <every ref you touched>`. It must report 0 errors, and
`br dep cycles --json` must be empty.

Print exactly `PASS P1 <slice> items=<n> resolved=<n> owner=<n> errata=<n> beads_changed=<n>`, then a summary of at
most 8 lines.

## Concurrency (other agents write beads at the same time)

- **Optimistic writes.** For every description or acceptance rewrite, first read the bead's `updated_at` with `br show <id> --json`.
  Then run `br update <id> --if-unchanged <updated_at> …`. If br reports a conflict, re-read the bead, re-apply
  your change to the new text, and retry. Never overwrite a newer version blindly.
- **Groups still elaborating.** Some groups may still be in stage 2; `groups_done.json` lists the groups that are
  finished.
  - Do not modify a bead of an unfinished group. Append the intended change to
    `planning/beads_conversion/logs/P1_deferred.md` instead: ref, br id, the exact change and the reason.
  - Adding a blocking edge whose consumer belongs to an unfinished group counts as modifying that bead, so it is
    deferred too.
