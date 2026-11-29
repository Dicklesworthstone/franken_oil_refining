# Bead polishing brief (rounds P1…Pn)

The FrankenOilRefining plan now lives in `br` as about 440 self-contained beads: plan beads BD-001..BD-377, the
children of split beads, WP and phase epics, and the program epic `PLAN-FORL`. This round, a fresh reviewer checks a
slice of them **super carefully** and revises them in plan space, before any implementation starts.

## Hard rules

1. First read the first 100 lines of `/Users/jemanuel/projects/AGENTS.md`. **Never delete any file.** No git. Never
   edit plan files.
2. **Use only the `br` CLI to change beads.**
   - Run every `br` command from `/Users/jemanuel/projects/franken_oil_refining`, with `RUST_LOG=error` and
     `--lock-timeout 60000`.
   - Use `bv --robot-*` to diagnose the graph (`--robot-insights`, `--robot-suggest`, `--robot-plan`,
     `--robot-priority`, `--robot-alerts`). **Never run bare `bv`.**
3. **DO NOT OVERSIMPLIFY. DO NOT LOSE ANY FEATURES OR FUNCTIONALITY.**
   - A revision may add, sharpen, correct or restructure.
   - It never deletes a requirement, arm, denominator, planted defect, honest control, fallback or refusal, unless
     the plan itself does not contain it. In that case, record the plan quote that proves it.
4. **The plan is the authority for requirements.** Check any doubtful fact with `planning/beads_conversion/plan_tool.py`
   (`card`, `sec`, `gate`, `kill`, `grep`, `spine`). Keep the plan's labels (FACT, DESIGN, HYPOTHESIS, TARGET,
   OPEN, TOY, [U]). Mark your own suggestions `Guidance (not a plan requirement):`. People appear by role only.

## What to check on every bead in your slice

1. **Makes sense.** Is it coherent, correct against the plan, and implementable as written by an agent who has
   never seen the plan? Pick its least obvious sentence and ask "could I implement this?" If not, expand it.
2. **Optimal.** Could the scope, decomposition, ordering or design make the system work better for its users? The
   users are the refinery owner and operators, the agents in the gym, and the reviewers and auditors. If so, revise
   it, citing the plan.
3. **Self-contained.**
   - Governing definitions are stated inline, not merely cited.
   - Numbers, thresholds and operating characteristics match the plan. Recompute statistics with python3/scipy when
     in doubt.
   - Every dependency bullet says what is consumed.
4. **Tests.**
   - Comprehensive unit and property tests, with every refusal path.
   - At least one end-to-end script, with steps, assertions and exit codes.
   - Detailed structured logging: every §72.3 field for each of its profiles, the evidence path and how to diagnose
     a failure from the logs alone.
   - Planted defects and honest controls for every gate.
5. **Graph.**
   - Missing dependencies: a bead uses something another bead produces but has no edge. Use
     `bv --robot-suggest` and your reading.
   - Wrong or excess dependencies, wrong priorities (`bv --robot-priority`), and granularity (beads too big for one
     focused session, or trivially small).
   - Labels: phase, wp, crate, gate, kill, log, exempt, conditional, exit.
   - Conditional beads stay deferred.
6. **Consistency across beads.** Type names, crate names, refusal codes, file paths and gate ids are the same
   everywhere. A producer's outputs match its consumers' inputs.

## How to change a bead

- **Large changes:** write the new description to `planning/beads_conversion/desc_<round>/<ref>.md`, starting from
  `br show <id> --json`. Then run `br update <id> --description-file …`, and `--acceptance-criteria "$(python3
  planning/beads_conversion/extract_ac.py <file>)"` if the checklist changed.
- **Small changes:** use `br update` with `--title`, `-p`, `--add-label` or `--remove-label`; `br dep add|remove`;
  or `br comments add <id> "<note>"` for reviewer notes that should travel with the bead.
- **New beads:** follow the stage-2 conventions in `BRIEF_STAGE2_ELABORATE.md` (template headings, external ref
  `BD-nnn.k` or `BD-nnn.tk`, labels, parent-child to the WP epic or the EPIC parent).
- **Structure:** after any structural change, `br dep cycles --json` must be empty.

## Log and finish

1. Write `planning/beads_conversion/logs/<round>_<slice>.md`:
   - one row per bead changed: ref, br id, a change summary, and a class (`structural` for scope, deps, split,
     merge or new bead; `substantive` for a requirement, test or design change; `marginal` for wording);
   - beads reviewed and left unchanged, with a one-line reason;
   - plan errors you found, quoted (report them, do not fix the plan);
   - questions for the lead.
2. Run `python3 planning/beads_conversion/check_br.py --ids <your refs>`. It must report 0 errors for your slice.
3. Print exactly:

   ```
   PASS POLISH <round> <slice> reviewed=<n> changed=<n> structural=<n> substantive=<n> marginal=<n>
   ```

   Follow it with at most 8 lines of summary.

## Rulings already made (do not undo them)

Round P1 settled every stage-2 open question and plan inconsistency. Its records are in
`logs/P1_rulings_S*.md`, `logs/P1_errata_S*.md` and `logs/P1_owner_S*.md`. The lead also applied errata to the plan
(`planning/plan_parts/LEAD_INTEGRATION_LOG.md`, the rows from "EDR round closed" onward).

- **A ruling is binding.** This covers a refusal subcase key under a registered code, an added edge, an ownership
  assignment, a binding reading, a computed OC and a fail-closed rule. Do not revert one or contradict it.
- **If a ruling looks wrong,** quote it and the plan text in "questions for the lead", and leave the bead as it is.
- **Grep the rulings files for each bead's ref** before changing it.

## Concurrency (other polishers write beads at the same time)

- **Optimistic writes.** Before any description or acceptance rewrite, read `updated_at` from `br show <id> --json`.
  Then apply the change with `br update <id> --if-unchanged <updated_at> …`. On a conflict, re-read the bead, merge
  your change into the new text, and retry.
- **Only change beads in your slice.** For a bead outside your slice:
  - You may add a blocking edge **from** a bead in your slice to it.
  - For any other change it needs, append a request to `planning/beads_conversion/logs/<round>_requests.md` with the
    target ref, br id, the exact change and the reason. The next round applies these.
- **Use private helper scripts only** (name them with your slice). Never edit a shared helper.

## Round focus

Every round runs the full checklist above. Each round also has its own emphasis:

- **P2 (thematic slices across phases).**
  - Make the same subsystem consistent from M0 to M6. For example, a crate's types, refusal subcases and log
    profiles stay the same through every phase that touches it.
  - Check producer-to-consumer contracts across phases.
  - Check that early-phase beads leave the seams later phases rely on.
  - Look for missing tests and logging.
- **P3 (critical-path and crate slices).** Use `bv --robot-plan`, `--robot-insights` (bottlenecks, articulation
  points, k-core) and `--robot-priority`.
  - Priorities match graph centrality and the phase.
  - Granularity suits one focused session.
  - No bead blocks more than it should.
- **P4 and after.**
  - Fresh eyes and a different model family.
  - Polish until changes are marginal.

## P3 specifics (crate slices)

Your slice is every bead whose primary crate falls in your crate group, across all phases. The list is in
`slices_p3.json`. Beyond the general checklist, check the following.

1. **Crate API ownership.**
   - Each type, trait, registry and refusal raiser in your crates has exactly one owning bead, and every other bead
     cites that owner.
   - A type first appears in the phase that first needs it, and later beads extend it without forking it.
   - Grep all beads for each type name, not just those in your slice.
2. **Layering (§60.3).**
   - Each crate's dependencies and its K/S class follow the §60.3 table (`plan_tool.py sec 60.3`).
   - A bead that makes a crate import something §60.3 forbids is a finding. Fix it, or rule it under
     `BRIEF_P1_RULINGS.md` principle 4.
3. **Granularity.**
   - A bead too large for one focused agent session (as a rough guide, more than about 1,500 lines of Rust plus tests,
     or more than about 3 independent deliverables) is split into children under the stage-2 conventions.
   - For an EPIC bead, the last child keeps the acceptance, gates and kills, and every consumer also blocks on the last
     child (check G7).
   - For a task bead, the parent blocks on its children, and the children are parent-child to the WP epic.
   - Trivially small beads may be noted for merging. Never merge across phases, and never drop a requirement.
4. **Priorities.** Run `bv --robot-priority`, restricted to your ids. A bead's priority should reflect its phase,
   whether it is on the critical path, and how many beads it unblocks; adjust with `br update -p`. Log each change
   with a reason.
5. **Test naming per crate.**
   - Cargo targets are consistent within a crate (`cargo test -p <crate> --test <name>`, or `--lib`).
   - E2e paths follow `scripts/e2e/bd_<nnn>_<slug>.sh`.
   - Log profiles match §72.3.
6. **Requests.** Use `logs/P3_requests.md`, not the P2 file.

## P4 specifics (plan-order slices; the implementer's read)

Your slice is a run of consecutive work packages in plan order (`slices_p4.json`). It includes their WP epics; the
program and phase epics belong to the lead.

Read each bead as the agent who will implement it tomorrow, with only br and the code, and no plan. Binding rulings
now include `logs/P3R_rulings_R*.md` and lead decisions P3-L1 to P3-L5 in `logs/P1_lead_decisions.md`.

1. **Self-containment.**
   - Every type, registry row, refusal key, gate key, fixture, oracle (ORC-*), source id and threshold the bead uses
     is either stated in the bead with its content, or attributed to its owner by BD ref and br id.
   - A bare "see §x" that carries a requirement the implementer needs is a finding: quote the requirement into the
     bead.
   - An implementer cannot resolve "per the ruling", "as the lead decided" or "P2R R3-12" either. State the rule
     itself, keeping the citation only as provenance.
2. **Acceptance ↔ tests.**
   - Every acceptance item has at least one named test, or named evidence check, that decides it.
   - Every test asserts something an acceptance item, a gate, a kill or a refusal row requires.
   - Planted defects and honest controls are named, along with their expected outcome.
   - A gate bead states its decision rule with n, the threshold and the OC numbers, and its NotApplicable and
     Pending conditions.
3. **Inputs really arrive.** Everything the bead consumes comes from a bead it blocks on (directly or transitively;
   check with `br dep tree`), or is declared a run-time input with its Pending behaviour. Everything it claims to
   output names a consumer that exists. Missing edges are added as in principle 3. Never create a cycle or a
   later-phase dependency.
4. **No contradictions or stale notes.**
   - Fix statements that contradict each other inside a bead.
   - Fix statements that contradict a ruling.
   - Replace leftover "erratum proposed", "lead question" or "open" notes on matters a ruling has since settled with
     the settled rule.
   - A truly open item names its owner question (OPEN-*), the default applied and the fail-closed behaviour.
5. **Implementability.** The design gives concrete signatures for the bead's public API (type names, fields,
   function names, error and refusal returns), the crate and module, and the cargo test targets. Fill gaps from the
   plan. Do not invent requirements the plan does not state; a suggestion may be added only when it is labelled
   `Guidance (not a plan requirement):`.
6. **Split children.** Check that siblings do not overlap or leave gaps, that the parent's acceptance is fully
   covered, and that G7 holds.
7. **Requests.** Use `logs/P4_requests.md`. A request that changes a fact, such as a code, owner, threshold or edge,
   must quote the plan or ruling it rests on.
