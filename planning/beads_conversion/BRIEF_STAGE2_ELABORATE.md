# Stage 2 brief: elaborate the br beads so they are fully self-contained

The plan `COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md` (25,840 lines) has been imported into `br`: one issue per
plan bead (BD-001..BD-377), one epic per work package (WP-*), one per phase (PHASE-*) and a program epic (PLAN-FORL).
The dependency graph is exactly the plan's. Each bead's description is a short stage-1 card.

Your job is to replace the stage-1 card of every bead in your group with an **elaborated, self-contained
description**. It must be so complete that an implementing agent never needs to open the plan. Split the beads that
are too big into subtasks. Every bead must carry a concrete test plan with detailed logging.

## Hard rules

1. First read the first 100 lines of `/Users/jemanuel/projects/AGENTS.md`. **Never delete any file.** No git. Never
   edit plan files (`planning/plan_parts/*`, `planning/PLAN_SPINE.md`, the assembled plan).
2. **Modify beads only with the `br` CLI** (`br update`, `br create`, `br dep add|remove`, `br comments add`, `br
   label`). Never edit `.beads/` files directly. Run every `br` command from `/Users/jemanuel/projects/franken_oil_refining`
   with `RUST_LOG=error` and `--lock-timeout 60000` (other agents write concurrently). Never run bare `bv`; only
   `bv --robot-*`.
3. **Only plan facts are requirements.** Every requirement, number, threshold, id, path, type name, refusal code and
   data source must come from the plan; find it with `plan_tool.py`. Keep the plan's labels where they apply
   (FACT / DESIGN / HYPOTHESIS / TARGET / OPEN / TOY / [U]); an [U] or TARGET value stays [U] or TARGET. Your own
   implementation suggestions are welcome, but put them under a line starting `Guidance (not a plan requirement):`.
   Never invent a statistic, URL, file name or code the plan does not state.
4. **No personal data.** People appear by role (plan §72.2 rule 10). The user's name or email never appears.
5. **Do not weaken anything.** Keep every arm, denominator, planted defect, honest control, fallback and refusal.
   Do not oversimplify. Do not lose features.

## Tools (all read-only over the plan)

Run from `planning/beads_conversion/`:

```
python3 plan_tool.py card BD-123      # plan fields, WP header, deps/dependents with br ids, verbatim gate and kill rows
python3 plan_tool.py sec 49.7 66.3    # print sections; ranges work: sec 59.2-59.3
python3 plan_tool.py toc 60           # headings under a section
python3 plan_tool.py gate G-M0-FIDELITY
python3 plan_tool.py kill KILL-M0-1
python3 plan_tool.py grep 'TestMethodId' --max 40
python3 plan_tool.py spine FE-35      # governing definitions FE-01..FE-41 and ADRs in planning/PLAN_SPINE.md
```

`bd_map.json` maps BD-nnn, WP-*, PHASE-* and PLAN-FORL to br ids. `br show <id> --json` shows the current bead.

Sections every agent will need: §0.1 (labels), §0.2 (what "implemented" means), §60.2–§60.3 (layers and crate map),
§60.7 (repository layout), §60.9 (refusal registry and exit codes), §66.1 (gate semantics, operating-characteristic
rule), §67.1 (kill semantics), §72.2 (bead rules: close with evidence, refusals are outcomes, budgets, the ARCHIVE
pattern, conditional beads), §72.3 (logging profiles and their required fields), Appendix F (fixtures).

## Per bead, in plan order

1. `plan_tool.py card BD-nnn`. Read the WP home sections, every section the acceptance cites, the governing spine
   entries it depends on, its gate rows (§66 and the defining Part), its kill rows (§67.2), the refusal codes it
   can emit (§60.9), its owner crates' rows (§60.3), its fixtures (App. F) and its logging profiles (§72.3).
2. Write the description to `planning/beads_conversion/desc_r1/BD-nnn.md` with **exactly these headings**, in this
   order (the checker matches them literally):

```
# BD-nnn · <plan title>
> Phase … · WP-… (<WP name>) · Owner crates … · Plan priority P… · Codenames … · Plan home §…

## Purpose and value
## Background and governing rules
## Scope
## Design and contracts
## Inputs and dependencies
## Outputs and downstream consumers
## Acceptance Criteria
## Gates, statistics and kill criteria
## Test plan
### Unit and property tests
### End-to-end scripts
### Logging and evidence
## Failure modes, refusals and edge cases
## Open questions, owner rulings and risks
## Definition of done
## Provenance
```

### What each section must contain

- **Purpose and value.** What the bead delivers, why the project needs it and which thesis claim or downstream
  capability depends on it. Two to six sentences.
- **Background and governing rules.** The domain knowledge an implementer lacks: refining terms, data-source facts
  (publisher, series ids, vintages and URLs exactly as the plan gives them), statistical concepts. **State every
  governing definition inline** (FE-nn, ADR-nnn, INV-*, P-nn), giving its meaning in one to four sentences, not just
  its id.
- **Scope.** In-scope deliverables (crates, modules, files, types, registries, CLI verbs, MCP tools, docs) and
  out-of-scope items, naming the bead that owns each.
- **Design and contracts.** Types (Rust sketches where the plan gives them), algorithms, invariants, determinism and
  numeric rules, units, file formats, registry rows, CLI and exit-code contracts, layering constraints (which crate
  may import which, §60.2), budgets (cores, memory, wall time; §72.2 rule 8).
- **Inputs and dependencies.** One bullet per blocking dependency: `BD-xxx (<br id>)`, followed by exactly what this
  bead consumes from it. Name external inputs (archived corpora, owner rulings, receipts).
- **Outputs and downstream consumers.** One bullet per direct dependent: `BD-yyy (<br id>)`, followed by what it needs
  from this bead.
- **Acceptance Criteria.** A Markdown checklist (`- [ ]`). Break the plan's acceptance cell into checkable items with
  its full wording preserved. Add one item per gate this bead produces (predicate, scope, denominator, threshold) and
  per kill it decides, and the closing-evidence item (§72.2 rule 3).
- **Gates, statistics and kill criteria.** For each gate: the predicate verbatim, its arms, n and threshold, the
  operating characteristic (p_good, p_bad, P(pass) at both) where the plan gives one, the planted defect that must
  fail, the honest control that must pass, the fallback (Fail →), the owner crate and the `GateRunRef` it records.
  For each kill: the trigger, the pre-named fallback and what stays unclaimed. If the bead has neither, write `None:`
  with the reason (for example, the bead is a prerequisite of G-X, produced by BD-yyy).
- **Test plan.**
  - *Unit and property tests:* named tests, normally `cargo test -p <first owner crate> --test bd_nnn` (§72.2
    rule 3), or the named evidence check, receipt verifier or adjudication for non-Rust beads. List the test cases:
    happy path, each refusal path, boundaries, property and metamorphic tests where they fit, the planted and honest
    fixtures under `tests/fixtures/bd_nnn/` and any FX-* or App. F fixture.
  - *End-to-end scripts:* at least one script, `scripts/e2e/bd_nnn_<slug>.sh` (or an `xtask` subcommand if the plan
    names one). Give its steps, inputs, expected outputs, exit codes and the assertion each step makes. It must run
    without mocks against real fixtures or archived bytes where the plan allows.
  - *Logging and evidence:* the bead's logging profiles (its `log:` labels) with **every required field** from
    §72.3, the JSONL path under `evidence/BD-nnn/`, digests, and how a failure is diagnosed from the logs alone.
- **Failure modes, refusals and edge cases.** Every typed refusal the bead can emit: code, key, exit code and
  subcase (§60.9), with the triggering input. Then edge cases and how the bead behaves on each. A refusal that is
  the specified behaviour passes (§72.2 rule 4); clamping, defaulting or fabricating to avoid one fails.
- **Open questions, owner rulings and risks.** OPEN-* and OPEN-OWN-* items, [U] values, TARGETs, the defaults that
  apply until a ruling, risks and mitigations.
- **Definition of done.** The exact closing proof: tests green, evidence paths, digests, `GateRunRef`s, receipts.
  A close never asserts a current qualification (§72.2 rule 3).
- **Provenance.** Plan bead id and key, WP, the plan sections used (§ list), the plan's acceptance cell **verbatim**
  in a quote block, and the exit verdict rule if any.

Length is whatever completeness needs: usually 90–250 lines; gate, exit and EPIC beads are longer. The checker
floors are 60 non-empty lines (80 for gate and exit beads).

3. Apply it:

```
cd /Users/jemanuel/projects/franken_oil_refining
RUST_LOG=error br update <br-id> --description-file planning/beads_conversion/desc_r1/BD-nnn.md --lock-timeout 60000
RUST_LOG=error br update <br-id> --acceptance-criteria "$(python3 planning/beads_conversion/extract_ac.py planning/beads_conversion/desc_r1/BD-nnn.md)" --lock-timeout 60000
```

   `extract_ac.py` copies your Acceptance Criteria checklist into br's acceptance field.

4. Check it: `python3 planning/beads_conversion/check_br.py --ids BD-nnn` must show no `D` error for that bead.

## Splitting beads (granularity)

- **Beads titled `EPIC …` must be split** before work starts (plan §72.2 rule 7).
  - The plan bead stays as the parent; it is already type `epic`.
  - Create two to eight child tasks, each with the full template, using:

    ```
    br create "<BD-nnn.k title>" -t task -p <pri> --slug <plankey>-<k> --external-ref BD-nnn.k \
      -l <the parent's phase/wp/crate labels> \
      --deps parent-child:<parent id>,blocks:<earlier sibling or upstream id> \
      --description-file desc_r1/BD-nnn.k.md
    ```

  - Order the children with blocking edges. The **last child keeps the epic's acceptance and its gate and kill
    keys**: give it the `gate:`/`kill:` labels, and the parent's description says which child holds them.
  - Each child must depend on the upstream beads it really needs. That is at least the parent's blocking
    dependencies; add them with `br dep add <child> <upstream>`.
  - Downstream beads keep depending on the parent epic, which closes when all its children close.
- **Split any other bead** whose scope is clearly more than one focused agent session, for example several crates
  or several unrelated deliverables. Use the same conventions, but keep the plan bead as a `task`: it becomes the
  integration step and depends (blocks) on its children. Its children are linked with `parent-child` to the WP epic,
  not to the plan bead, because a blocking edge plus a parent-child edge between the same two beads would loop.
  Do not split for its own sake: most plan beads are already the right size.
- **Missing tests.** If a WP has no bead that runs its gates end to end, add one test bead
  (`BD-nnn.t1 · E2E harness for …`) that depends on the implementation beads and that the gate-producing bead
  depends on. Record it in your log.
- **Never** remove or redirect a plan dependency without a written reason in your log. Never create a blocking
  cycle: run `br dep cycles --json` after every structural change.

## Your log

Write `planning/beads_conversion/logs/stage2_<group>.md`. It needs:

- one line per bead: BD id, br id, lines written, children created, structural changes;
- every plan inconsistency you found (quote it) and how you handled it. Report plan errors; do not fix the plan;
- open questions for the lead.

## Finish

Run `python3 planning/beads_conversion/check_br.py --ids <all your BD ids, comma-separated>`. Your beads must have
0 `D` errors and the run must show 0 `G` errors. Then print exactly:

```
PASS STAGE2 <group> <n beads> <n children>
```

followed by a summary of at most 8 lines.

## Epics in your group

Also replace the description of every **WP epic** in your group (and, for G01, the program epic `PLAN-FORL` and the
ten phase epics `PHASE-*`). Write it to `desc_r1/<WP id>.md` with these headings:

```
# <WP id> · <name>
## Purpose
## How the beads fit together        (the order of work, the critical path, what can run in parallel)
## Shared background                 (definitions, data sources and rules every bead in the WP relies on)
## Success Criteria                  (the WP's gates as scoped GateRunRefs; every child closed with evidence)
## WP-level end-to-end scenario      (one script that exercises the WP's beads together, with its logging)
## Provenance
```

**G01 only.** The program epic `PLAN-FORL` is the constitution every implementer reads first. It needs:
- the thesis in a few paragraphs;
- the lanes (A, E, P, G) and universes;
- the phase map;
- the governing definitions FE-01..FE-41 (one to three sentences each) and the ADR register (one line each);
- the layers and crate map summary (§60.2–§60.3);
- the refusal registry families and exit codes (§60.9);
- gate and kill semantics (§66.1, §67.1);
- the bead rules (§72.2) and logging profiles (§72.3), reproduced in full;
- how to pick up, claim and close work with `br`.

Each phase epic needs:
- the phase's purpose;
- its exit criteria, verbatim from the exit bead;
- its work packages;
- its critical path;
- the owner rulings it waits on.

**Plan beads of type `epic` (titles starting `EPIC`).** Their description keeps every plan-bead heading above and
adds a `## Success Criteria` section (br lint requires it for epics) right after `## Acceptance Criteria`. It states
which child holds the epic's acceptance, gates and kills, and that the epic closes when every child has closed with
evidence.
