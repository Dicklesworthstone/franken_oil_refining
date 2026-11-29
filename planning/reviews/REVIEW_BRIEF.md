# Plan review rounds — brief for reviewers

Plan under review: `/Users/jemanuel/projects/franken_oil_refining/COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md`
(assembled from `planning/plan_parts/NN_*.md`; part files are the source of truth and are what integrators edit).
Binding brief the plan was drafted under: `planning/PLAN_SPINE.md` (read §3, §6 and §9 first — owner intent, binding
decisions and the 33 accepted fresh-eyes amendments). Do not re-open a spine decision unless you show it is wrong with
evidence; say so explicitly when you do.

## The review prompt (planning-workflow, verbatim)

> Carefully review this entire plan for me and come up with your best revisions in terms of better architecture, new
> features, changed features, etc. to make it better, more robust/reliable, more performant, more compelling/useful,
> etc. For each proposed change, give me your detailed analysis and rationale/justification for why it would make the
> project better along with the git-diff style change versus the original plan shown below:

The "plan shown below" is the file above, restricted to your assigned scope (table). Read your scope in full; read
other parts as needed for consistency. Also look specifically for: contradictions between parts (IDs, phases, names,
numbers); places where one part restates another at length (propose the single home and a cross-reference); claims
without a source or label; gates that cannot pass or cannot fail; anything a fresh implementing agent could not act on.

## Output contract

- Write only `planning/reviews/R<round>_<pane>.md`. Never edit the plan or its parts. Never delete files.
- Number each proposal `R<round>-<pane>-NN`. For each: target (part file + section + a short quoted anchor), category
  (architecture / feature / correctness / consistency / dedupe / clarity), severity (critical / high / medium / low),
  rationale, and a git-diff style change (`-` old lines quoted exactly from the part file, `+` new lines).
- Order by severity. Prefer 15–40 strong proposals over many weak ones. A checked "no structural changes needed in
  this scope" is a valid result.
- Invented citations are a hard failure; mark anything unverified **[U]**.
- Print exactly: `PASS REVIEW DONE reviews/R<round>_<pane>.md`.

## Round 1 assignments

| Pane | Model family | Scope |
|---|---|---|
| agy_1 | Gemini | whole plan, with emphasis on Parts III–IV (the refinery and the world outside the fence) |
| cc_1 (drafted Part X) | Claude | Parts 0, I, II, V (thesis, epistemic core, gym) |
| cc_3 (drafted appendices) | Claude | Parts VI, VII, VIII (surface and authority, public data, matdb) |
| cc_2 (drafted Part XI) | Claude | Parts IX, X and appendices (substrate, verification, appendices) |
| cod_1 | Codex (low quota) | Part XI §70–§72 only: is the delivery plan dependency-closed and executable? |

No pane reviews a part it drafted.

Round 1 note: Part XI (§70–§72, file `14_partXI.md`) was still being drafted when round 1 started. Panes other than
cod_1 treat it as out of scope; cod_1 reviews it once the lead says it is final. Plan length at round-1 start: 17,702
lines (assembled 2026-11-27). Reading tip: review the part files for your scope (they are the source of truth and
what your `-` lines must quote), and use the assembled plan to check cross-part consistency.

## Round 2

The plan has absorbed round 1: 151 proposals from five reviewers, integrated per part and then swept across parts
(`reviews/R1_*_DISPOSITION.md`, `reviews/R1_SWEEP.md`). Before you propose a change, check those dispositions: do
not re-propose something round 1 already applied or rejected unless you can show its disposition was wrong.

**Emphasis this round.** Round 1 found consistency defects. This round, weigh most heavily:
1. **Agent-native operation.** Is this the most agent-intuitive, agent-ergonomic, agent-legible system for an AI
   agent to run a refining company end to end? Ask whether a fresh agent can tell from the surface (verbs, sitreps,
   refusals, decision cards, `what_binds`) what to do next and why, and whether anything forces it to read prose to
   act.
2. **Long-run value.** Does the plan's architecture actually let agents earn more from refining assets over the
   long term? Check margin capture, crude selection, turnarounds and reliability, capital, and the commercial
   world. Where is value left on the table, or claimed without a measurement path?
3. **Public data.** Are the US and Canadian government and regulator sources (EIA, FERC, EPA, CER, StatCan, state
   and provincial agencies) used to their full value, and is each one's licence and refresh cadence honoured?
4. **Dedupe.** The plan is about 18k lines. Name places where one part restates another at length, and propose the
   single home plus a cross-reference. Cutting duplication is welcome; cutting depth is not.
5. **New features or architecture** that would make the system clearly better, each with a concrete design and the
   gate that would prove it.

### Round 2 assignments (every part gets a reviewer who has not reviewed or drafted it)

| Pane | Model family | Scope |
|---|---|---|
| agy_1 | Gemini | Parts V, VI, VII (gym, surface and authority, public data), plus whole-plan agent-ergonomics (emphasis 1) |
| cc_1 | Claude | Parts III and IV (the refinery and the world outside the fence): domain realism and long-run value |
| cc_2 | Claude | Parts 0, I, II and VIII (thesis, epistemic core, materials data) |
| cc_3 | Claude | Parts IX, X and XI (substrate, verification, delivery) |
| cod_1 | Codex (if quota allows) | Part V §35–§37 statistics (power, TOST, foils, random horizon) and Appendix J arithmetic only |

Write `planning/reviews/R2_<pane>.md` and print `PASS REVIEW DONE reviews/R2_<pane>.md`.

## Round 3

The plan has absorbed round 2 (`reviews/R2_*_DISPOSITION.md`, `R2_SWEEP_01_11.md`): 124 proposals, 49 new beads
(338 in total), four new refusal codes (214, 215, 719, 927), new seat verbs (`plan_solve`, `recon_run`,
`state_query`, `claim_list`), structured refusal fixes, and gate-to-producer binding (`check_gates.py`). Round 2
still changed about 3,160 lines, so the plan is not at steady state. Assembled length: 19,535 lines.

**This round changes the cut.** Rounds 1 and 2 reviewed parts. Round 3 adds **scenario traces** that cross every
part, which find what per-part review cannot: a step in a real workflow that no verb, type, refusal, gate or bead
actually covers, or two parts that disagree on that step.

**Scenario trace method** (cc_A, cc_B, cc_C). For each assigned north-star scenario (Part I §6.1; NS-12 also §6.2):
1. Write the scenario as a numbered sequence of the agent's (or human's) actual steps, starting from a fresh
   agent's first `forl` call with no prior context.
2. For each step, name what the plan provides: the verb and arguments (§41), the response or sitrep field it
   reads, the types and engines that compute it (Parts III–IV), the authority path and decision class (Part VI
   §43–§44), the refusal codes it may hit and their `fix` (§60.9), the claim or evidence lane (Part II), the gate
   that proves it works (§66), and the bead that builds it (§72), with phases.
3. Mark each step **covered** (every element exists and the parts agree), **gap** (an element is missing), or
   **conflict** (two parts disagree). Quote the lines.
4. Turn each gap or conflict into a proposal under the output contract above (git-diff against the part file).
   A trace in which every step is covered is a valid, valuable result. Say so, and include the trace.
5. Also ask: at the step where the most money is made or lost, does the agent have what it needs to decide well,
   and does a gate measure whether it did?

Put the traces in an appendix of your review file. Put the proposals first, ordered by severity.

### Round 3 assignments

| Reviewer | Model family | Scope |
|---|---|---|
| cc_A | Claude (subagent) | Scenario traces NS-01 crude trader, NS-02 planner month close, NS-03 blender and lab, NS-10 controller month-end |
| cc_B | Claude (subagent) | Scenario traces NS-06 reliability deferral, NS-07 turnaround, NS-09 RFS compliance, NS-11 capital allocator (RD conversion) |
| cc_C | Claude (subagent) | Scenario traces NS-04 AI researcher, NS-05 speculating agent, NS-08 public-data analyst, NS-12 whole agent-run company |
| agy_1 | Gemini | Whole plan, canonical prompt. Emphasis: contradictions introduced by round 2 (verbs, codes, gate ids, phases, numbers), dedupe, and whether Part XI can be executed as written |
| cod_1 | Codex | Parts III and IV (files 03–07), never yet reviewed by Codex: domain realism, units and arithmetic (recompute every number you can), solver and identifiability claims |

Write `planning/reviews/R3_<reviewer>.md` and print `PASS REVIEW DONE reviews/R3_<reviewer>.md`.

## Round 4

Rounds 1–3 changed the plan structurally: 2,680, 3,156 and 2,507 changed lines (round 3; assembled length now 20,278 lines, 347 beads, 228 gates).
Round 4 does two things:

1. it runs the planning workflow's own validation checks as reviews;
2. it runs a convergence review.

A round that finds only marginal changes means the plan has reached steady state, and that is a success. Say so
plainly when it is true.

**Self-containment (cc_S).** Give a fresh agent each bead of a seeded, phase-stratified sample of 24, drawn by
`random.Random(20261128)` with the quotas WK0 3, M0 5, M1 7, M2 2, M2-PILOT 1, M2-PUBLIC 1, M3 2, M4 1, M5 1 and M6 1.
The draw on the final round-3 graph gives: BD-007 BD-008 BD-028 BD-039 BD-075 BD-078 BD-079 BD-096 BD-116 BD-122 BD-147 BD-179 BD-203 BD-304 BD-311 BD-220 BD-328 BD-228 BD-332 BD-246 BD-250 BD-347 BD-273 BD-278. The agent sees only that bead's row, its WP header and the §72
conventions. For each bead, answer:

- Could an implementing agent start tomorrow?
- Which types, crates, files, fixtures and acceptance commands are named, and which are missing?
- Does the acceptance test actually fail when the bead is not done?

Then read the plan sections the bead cites and record which missing facts the plan holds but the bead lacks. Those
are bead-text proposals for `gen_partXI/` (quote `14_partXI.md`).

**Justification (cc_J).** Sample 20 architectural decisions with `random.Random(20261129)`, covering the ADRs in spine
§6, the FE amendments in §9, and the decisions marked DESIGN in the part files. Record for each one:

- Does the plan give a paragraph of *why*?
- Is the stated alternative real?
- Is the decision consistent everywhere it is cited?

Propose the missing rationale, or the correction.

**Convergence (agy_1, cod_1).**

- **agy_1 (Gemini)** reviews the whole plan with the canonical prompt in a fresh session. Its emphasis is anything
  round 3 introduced or left inconsistent: new verbs, codes, gates, phases and numbers. Report "no structural change
  needed" where that is the honest result.
- **cod_1 (Codex)** reviews Parts 0, I, II and VIII (files 01, 02 and 11) as a reviewer for the first time, covering
  thesis strength, falsifiers, the epistemic core and FrankenSim leverage. Recompute every number it can.

### Round 4 assignments

| Reviewer | Model family | Scope |
|---|---|---|
| cc_S | Claude (subagent) | Self-containment check, 24 seeded beads |
| cc_J | Claude (subagent) | Justification check, 20 seeded decisions |
| agy_1 | Gemini | Whole plan, canonical prompt; round-3 contradictions; convergence |
| cod_1 | Codex | Parts 0, I, II and VIII (01, 02, 11) |

Write `planning/reviews/R4_<reviewer>.md` and print `PASS REVIEW DONE reviews/R4_<reviewer>.md`.

## Round 5 (confirmation)

Round 4 changed 1,568 lines. About 200 of those are the new §0.8 ADR register, and about 210 are the mechanical
gate-name rendering in Part XI, which leaves roughly 1,150 design-level lines. Parts III–VII each changed by 1% or
less. The plan is now 20,760 lines, with 347 beads, 1,051 edges and 228 gates; check_gates has 0 findings and the
gate-naming warning is 0. Round 5 asks one question: **is the plan at steady state?**

- Classify every proposal as **STRUCTURAL** (it changes an architecture, a contract, a phase, a gate, a falsifier or
  a number another part depends on) or **MARGINAL** (wording, a cross-reference, a local clarification).
- A review with no STRUCTURAL item is a successful result. Do not manufacture findings. Do not re-propose anything
  settled in `R4_*_DISPOSITION.md`, `R4_SWEEP.md` or `INTEGRATOR_BRIEF_R4.md` rulings 1–15.

| Reviewer | Model family | Scope |
|---|---|---|
| agy_1 | Gemini | The whole plan, fresh session, canonical prompt. Look for anything round 4 introduced or left inconsistent: the §0.8 register against its citing sites, 405's subcases, the `KnowledgeState` home, the calibration unit, the `exposure_pnl` residual, `SeatScope` |
| cod_1 | Codex | Parts III–VII (files 03–10). Recompute every number you can: kernels, ledgers, market, netbacks, the season and gym statistics |
| cc_S2 | Claude (subagent) | Self-containment re-check on a **fresh** 24-bead sample. Same protocol as round 4, so the READY share is comparable (round 4: 4 of 24) |
| cc_J2 | Claude (subagent) | Justification re-check on 12 fresh decisions: `random.Random(20261131)`, excluding round 4's 20, stratified ADR / FE / DESIGN ≥ 3 each |

cc_S2's sample is drawn with `random.Random(20261130)`, using round 4's phase quotas and excluding round 4's 24
beads: BD-004 BD-011 BD-280 BD-048 BD-058 BD-069 BD-073 BD-297 BD-126 BD-140 BD-155 BD-171 BD-180 BD-187 BD-324
BD-215 BD-218 BD-229 BD-236 BD-251 BD-259 BD-267 BD-270 BD-276.

Write `planning/reviews/R5_<reviewer>.md` and print `PASS REVIEW DONE reviews/R5_<reviewer>.md`. Every proposal
carries its STRUCTURAL or MARGINAL tag next to its severity.
