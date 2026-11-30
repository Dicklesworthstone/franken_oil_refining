# Verify and apply the X2 cross-model findings (one batch)

Codex reviewed the beads that round X1 did not cover, read-only, and wrote its findings to `logs/X2_codex.md`. Your
prompt gives you a batch: a range of finding numbers. A finding from another model is a claim, not a fact, so
verify each one before changing anything.

## Rules

Everything in `BRIEF_X1_APPLY.md` applies here: its rules, the per-finding method, the verdicts (CONFIRMED, PARTLY,
REJECTED, LEAD), the echo rule and the errata rule. The differences are listed below.

- **More binding decisions.** Lead decisions X1-L1 and X1-L2 (in `logs/P1_lead_decisions.md`) and the X1 plan
  errata (the "X1 cross-model findings applied" row of `planning/plan_parts/LEAD_INTEGRATION_LOG.md`) are now binding
  as well.
- **Work bead by bead.** Group your batch's findings by ref. For each bead:
  1. run `br show <id> --json` once;
  2. decide every finding on that bead;
  3. write the bead once, with `br update <id> --if-unchanged <updated_at> --description-file
     planning/beads_conversion/desc_X2/<ref>.md --lock-timeout 60000`.

  Add edges with `br dep add <consumer> <producer>`. Never add an edge that closes a cycle or points to a later phase.
  Keep G7 true: a consumer of a split epic must also block on the epic's last child.
- **Test placement (P3-L2).** A test-only dev-dependency is legal when it closes no cycle and breaks no invariant.
  Reject a placement finding that names neither a cycle nor an invariant.
- **Be economical.** Read only the bead and the plan text a finding cites (`plan_tool.py sec|grep|card`). Recompute
  a statistical claim (category d) with python3 and scipy only when a number would change. Do not re-review beads
  for anything else.
- **Resumable.** If `logs/X2_applied.md` already has a row for a finding number, skip that finding.

## Output

Append to the shared files. Create each file with a header row if it does not exist yet.

- `logs/X2_applied.md`: one row per finding, with these columns:
  | # | Ref | Verdict | What changed (or why not) | Edges added |
- `logs/X2_errata.md`: one row per proposed plan erratum, with these columns:
  | Id `X2-E<n>` | § | Verbatim old text | New text | Reason |
  Continue the numbering from the rows already in the file.
- LEAD items go to `logs/X2_lead.md`, with both quotes. Leave the bead unchanged.

Then run `python3 planning/beads_conversion/check_br.py --ids <refs you touched>`. It must report 0 errors.
`br dep cycles --json` must be empty.

Finish with exactly this line:
`PASS X2 batch=<k> findings=<n> confirmed=<n> partly=<n> rejected=<n> lead=<n> beads_changed=<n> edges=<n> errata=<n>`
followed by at most 4 lines.

## Economy and no-loss guard (batch 2 onward)

- **Check quotes by grep.** Check a finding's plan quote with `python3 planning/beads_conversion/plan_tool.py grep
  "<a distinctive 6–10 word phrase>"`. Read a whole section only when the phrase is not found, or when the fix needs
  the surrounding text.
- **Pull each description once.** Extract each bead's description to `desc_X2/<ref>.old.md`, edit a copy, and write
  it once. Do not print whole beads to the terminal.
- **Edit by targeted replacement.** Make every change as an insertion or an exact old→new replacement, never as a
  rewrite of the whole description.
- **No-loss check.** Before each `br update`, compare the old and new descriptions. Every non-empty line of the old
  description must still appear in the new one, unless a finding you confirmed replaces that line. List each
  replaced line, old → new, in the "What changed" cell. If the check fails, fix the edit; do not write.
- **Echo search (batch 5 onward).** When a confirmed fix replaces a wrong term, type, code or value, run `RUST_LOG=error
  br search "<that term>" --json` once. Apply the same fix to every other bead that repeats the same error, and log an
  echo row (`| <#> echo | <ref> | CONFIRMED (echo) | … |`). Do not leave a known stale term in sibling beads. The
  batch 4 `CrossHost` echoes are already fixed: `HostScope::OneHost` until a measured cross-ISA comparison supports
  `CrossIsa` (erratum X2-E9).
