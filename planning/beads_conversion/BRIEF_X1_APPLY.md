# Verify and apply the cross-model findings (X1)

Codex and Gemini reviewed the critical-chain and exit beads read-only. Their findings are in `logs/X1_codex.md` and
`logs/X1_gemini.md`. A finding from another model is a claim, not a fact. Verify each one independently before changing
anything.

## Rules

- Follow `BRIEF_P1_RULINGS.md`: its hard rules, the ruling principles in precedence order, concurrency and optimistic
  writes (`br update --if-unchanged`). Change beads only with br. Never delete files. No git. Never edit plan files.
  Do not fork subagents.
- Binding rulings: the P1, P2R and P3R rulings (`logs/*_rulings_*.md`) and the lead decisions P3-L1 to P3-L5 in
  `logs/P1_lead_decisions.md`. P3-L2 is the one test-dependency policy: a test target may not take a dev-dependency
  that an invariant forbids, or one that depends back on the crate under test. Such a test moves to the dependent
  crate's own target or to a `forl-vv` phase feature, keeping every case.
- DO NOT OVERSIMPLIFY. DO NOT LOSE ANY FEATURE. Fix a finding by adding, sharpening or relocating. Never delete a
  requirement, test case, planted defect, honest control, fallback or refusal.
- Be economical. Read only the beads a finding names (`br show <id> --json`) and the plan text it cites
  (`plan_tool.py sec|grep|card`). Do not re-review beads for other problems.

## For each finding

1. Re-read the cited bead text and the plan or ruling text. Recompute any statistical claim with python3 and scipy.
2. Classify it:
   - CONFIRMED: real; fix it.
   - PARTLY: real in part; fix that part.
   - REJECTED: wrong, or already fixed; give the reason, quoting the source.
   - LEAD: needs a lead or owner decision; record both quotes, leave the bead unchanged.
3. When a finding says "also echoed in" another bead (a parent epic or a sibling), fix the echo too.
4. If the fix needs a plan change, write an erratum row (§, verbatim old text, new text, reason) in your errata file.

## Output

- Write `logs/X1_applied_<codex|gemini>.md`, one row per finding: #, ref, verdict, what changed (or why not), and the
  beads touched.
- Write `logs/X1_errata_<codex|gemini>.md` if any errata are needed.
- Then run `python3 planning/beads_conversion/check_br.py --ids <refs touched>`. It must report 0 errors, G7 included.
  `br dep cycles --json` must be empty.
- Print `PASS X1 <codex|gemini> findings=<n> confirmed=<n> partly=<n> rejected=<n> lead=<n> beads_changed=<n>`,
  followed by at most 6 lines.
