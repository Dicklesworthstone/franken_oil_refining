# RC-15.1: README and AGENTS.md say what the repository shows

`docs_statements.json` is the output of `scripts/e2e/rc_15_docs_truth.sh --statements` at `87169c6`. Each row names the
file, the statement or path, the command that decides it and the verdict. All 105 rows pass.

- **The build and the refusal count.** These need cargo, which this check does not run. README's "the workspace compiles"
  rests on `evidence/RC-01/e2e.jsonl`, and its 11 open refusal sites on `evidence/RC-02.1/lints.jsonl`. Both are dated
  runs of 2026-12-22 on a clean clone on the build host.
- **Absolute paths.** `xtask scan volume-paths` exited 0 at `87169c6` on the same clone.
- **GitHub description.** Two drafts are posted on the bead. Only the owner changes the description.
- **The commands in the two documents** are RC-15.2's part. They were not run here.
