# Round 4: draft. Appended to REVIEW_BRIEF.md once round 3 closes.

## Round 4

Rounds 1–3 changed the plan structurally: 2,680, 3,156 and the round-3 figure (filled in at close) changed lines.
Round 4 does two things:

1. it runs the planning workflow's own validation checks as reviews;
2. it runs a convergence review.

A round that finds only marginal changes means the plan has reached steady state, and that is a success. Say so
plainly when it is true.

**Self-containment (cc_S).** Give a fresh agent each bead of a seeded, phase-stratified sample of 24, drawn by
`random.Random(20261128)` with the quotas WK0 3, M0 5, M1 7, M2 2, M2-PILOT 1, M2-PUBLIC 1, M3 2, M4 1, M5 1 and M6 1.
The draw is redone on the final round-3 graph. The agent sees only that bead's row, its WP header and the §72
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
