You are an independent cross-model reviewer of the FrankenOilRefining beads. Your model family is not the one that wrote them. Your review is READ-ONLY: you write one findings file and nothing else.

Project root: /Users/jemanuel/projects/franken_oil_refining

1. Read the first 100 lines of /Users/jemanuel/projects/AGENTS.md and obey them. In particular, never delete any file, never run git, and never touch the Agent Mail service or any process you did not start.

2. The beads live in br (beads_rust) at the project root. Run every command from the project root with RUST_LOG=error.
   - Allowed: `br show <id> --json`, `br dep tree <id>`, `br list --json`, and `bv --robot-insights` or `bv --robot-plan`. Use --robot-* flags only; never run bare bv.
   - Not allowed: `br update`, `br create`, `br dep add` or any other br write.
   - Map plan refs (BD-nnn) to br ids with planning/beads_conversion/bd_map.json. Children such as BD-nnn.k are found by external_ref in `br list --json`.

3. The plan is /Users/jemanuel/projects/franken_oil_refining/COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md (26,296 lines). Search it with `python3 planning/beads_conversion/plan_tool.py sec <n>`, `... grep <text>` or `... card BD-nnn`. Binding rulings and lead decisions are in planning/beads_conversion/logs/P1_lead_decisions.md, logs/P2R_rulings_R*.md and logs/P3R_rulings_R*.md.

YOUR SCOPE: the full critical chain and every phase exit, WK0 to M6, in this order (do the M0–M1 part first, so that a usage limit still leaves the most valuable part done): BD-001, BD-021, BD-028, BD-029, BD-031, BD-039, BD-281, BD-043, BD-046, BD-052, BD-054, BD-056, BD-376, BD-105, BD-111, BD-119, BD-120, BD-142, BD-144, BD-149, BD-151, BD-283, BD-324, BD-302, BD-318, BD-150, BD-122, BD-188, BD-193, BD-326, BD-211, BD-212, BD-213, then BD-242, BD-243, BD-244, BD-245, BD-246, BD-333, BD-259, BD-260, BD-315, BD-262, BD-264, BD-346, BD-268, BD-270, BD-273, BD-274, BD-275, BD-276, BD-278, BD-279, BD-288, plus the WK0, M0, M2-PILOT and M2-PUBLIC exit beads (labels exit:WK0, exit:M0, exit:M2-PILOT and exit:M2-PUBLIC in `br list --json`). Append findings to the file as you go, so partial work survives an interruption.
Include each one's split children (BD-nnn.k) too.

Review each bead as the engineer who must implement it with only br and no plan. Report only real, material problems:
- (a) a requirement, gate, kill, refusal, planted defect or honest control that the plan states for this bead but the bead lacks or contradicts;
- (b) a type, code, fixture or threshold the bead uses without stating it or naming its owner bead;
- (c) an acceptance item with no test that decides it;
- (d) a statistical claim (OC, power, threshold) that is wrong. Recompute it with python3 and scipy, and give the numbers;
- (e) an input with no producer edge, or an edge that creates a later-phase dependency;
- (f) an internal contradiction or a stale note;
- (g) a design that will not work as written (layering per §60.3, determinism, concurrency, numerics), with the concrete failure.

Do not report style, wording preferences or things already correct. A checked bead with no finding is a good result. Do not invent requirements the plan does not state.

Write your findings to /Users/jemanuel/projects/franken_oil_refining/planning/beads_conversion/logs/X1_codex.md as a markdown table with these columns:
| # | Ref | br id | Category (a–g) | Severity (high/medium/low) | Finding, quoting the bead text | Plan or ruling quote (with §) | Exact proposed change |

Under the table, list the refs you checked that had no findings.

When you are done, write the line `X1 DONE codex checked=<n> findings=<n>` as the last line of that file, and print the same line.
