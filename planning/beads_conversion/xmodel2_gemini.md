You are an independent cross-model reviewer of the FrankenOilRefining beads. Your model family is not the one that wrote them. Your review is READ-ONLY: you write only logs/X2_gemini.md and logs/X2_gemini_checked.txt, and nothing else.

Project root: /Users/jemanuel/projects/franken_oil_refining

1. Read the first 100 lines of /Users/jemanuel/projects/AGENTS.md and obey them. In particular, never delete any file, never run git, and never touch the Agent Mail service or any process you did not start.

2. The beads live in br (beads_rust) at the project root. Run every command from the project root with RUST_LOG=error.
   - Allowed: `br show <id> --json`, `br dep tree <id>`, `br list --json`, and `bv --robot-insights` or `bv --robot-plan`. Use --robot-* flags only; never run bare bv.
   - Not allowed: `br update`, `br create`, `br dep add` or any other br write.
   - Map plan refs (BD-nnn) to br ids with planning/beads_conversion/bd_map.json. Children such as BD-nnn.k are found by external_ref in `br list --json`.

3. The plan is /Users/jemanuel/projects/franken_oil_refining/COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md (26,296 lines). Search it with `python3 planning/beads_conversion/plan_tool.py sec <n>`, `... grep <text>` or `... card BD-nnn`. Binding rulings and lead decisions are in planning/beads_conversion/logs/P1_lead_decisions.md, logs/P2R_rulings_R*.md and logs/P3R_rulings_R*.md.

YOUR SCOPE (round X2): every bead listed in planning/beads_conversion/x2_gemini_refs.txt, in file order. Each line is `<ref> <br id>`. Round X1 has already reviewed the critical chain and the phase exits, so do not re-review those. Where a bead in your list cites one of them, you may read it with br show.

Review each bead as the engineer who must implement it with only br and no plan. Report only real, material problems: those that would make an implementer build the wrong thing, miss a stated requirement, or fail a gate.
- (a) a requirement, gate, kill, refusal, planted defect or honest control that the plan states for this bead but the bead lacks or contradicts;
- (b) a type, code, fixture or threshold the bead uses without stating it or naming its owner bead;
- (c) an acceptance item with no test that decides it;
- (d) a wrong statistical claim (OC, power or threshold). Recompute it with python3 and scipy, and give the numbers;
- (e) an input with no producer edge, or an edge that creates a later-phase dependency;
- (f) an internal contradiction, or a stale note that contradicts the current text;
- (g) a design that will not work as written (layering per §60.3, determinism, concurrency or numerics), with the concrete failure.

Report high and medium severity only. Do not report style, wording preferences, low-severity nits or things already correct. A checked bead with no finding is a good result. Do not invent requirements the plan does not state.

Test placement follows lead decision P3-L2 (logs/P1_lead_decisions.md). A test-only dev-dependency is allowed when it closes no cycle and breaks no invariant. Report one only when it closes a cycle or an invariant forbids it, and name the cycle or the invariant.

Keep your context small. Read one bead at a time (`br show <id> --json`) and look up only the plan text it cites. Do not load the whole plan.

The work must survive interruption. Write after each bead, not at the end:
1. Append each finding immediately to planning/beads_conversion/logs/X2_gemini.md as one table row:
   | # | Ref | br id | Category (a–g) | Severity (high/medium) | Finding, quoting the bead text verbatim | Plan or ruling quote (with §) | Exact proposed change |
   If the file does not exist yet, create it with that header row first. Keep the numbering continuous.
2. Then append the ref on its own line to planning/beads_conversion/logs/X2_gemini_checked.txt.
3. When you start, or after any restart, skip every ref already listed in X2_gemini_checked.txt.

When every ref in your list is checked, append `X2 DONE gemini checked=<n> findings=<n>` as the last line of X2_gemini.md, and print the same line.
