# Apply the P3R errata to the plan (lead-delegated)

The P3R rulers wrote proposed plan corrections to `logs/P3R_errata_R1.md`, `logs/P3R_errata_R2.md` and
`logs/P3R_errata_R3.md`. You apply them to the plan sources for the lead, so the plan and the beads agree again.

## Method

Follow `planning/beads_conversion/BRIEF_P1_ERRATA.md` exactly: its hard rules, the per-erratum decision (apply, adapt,
already, reject, handoff), keeping the plan consistent and the rule on new refusal subcases. These differences apply:

- **Backups:** `cp -n <file> planning/plan_parts/.bak_pre_dref/<basename>.pre_P3R` before your first edit of each
  file.
- **Inputs:** the three `P3R_errata_R*.md` files and `logs/P3R_errata_lead.md` (lead decision P3-L4 in
  `logs/P1_lead_decisions.md`). Handle every row whose target (its first named §) is in your files.
  The matching rulings are in `logs/P3R_rulings_R*.md`.
- **Already-applied work is binding:** the P1 and P2R errata (`LEAD_INTEGRATION_LOG.md`, and
  `logs/P1_errata_applied_*.md` and `logs/P2R_errata_applied.md`). If a P3R row conflicts with one, reject it and
  quote both.
- **Priority cells (§72.7):** rows that change a bead's priority are applied in `gen_partXI/beads_*.txt`, in the
  `pri` field. Then §72.5's statistics must still match what `gen.py` prints. Never hand-edit `14_partXI.md`.
- **Edges (§72.7 deps and §72.2's paragraph on edges held in br only):**
  - An edge that keeps WP order goes into the deps field.
  - An edge that breaks WP order goes into the §72.2 paragraph instead.
  - Update §72.5's edge count to whatever `gen.py` and `check_beads.py` report.
- **Handoffs** go to `logs/P3R_errata_handoff.md`, not the P1 file.
- **Logs:** write `logs/P3R_errata_applied_<I1|I2|I3>.md`.

## Your files

The same split as P1:

- **I1:** `gen_partXI/tmpl.md` and `gen_partXI/beads_{a,b,c}.txt`, then regenerate and check
  (`gen.py 14_partXI.md`, `check_beads.py`, `check_gates.py`, then `export_beads.py`). All must pass.
- **I2:** `12_partIX.md` (§57–§63, including §60.3 and §60.9) and `13_partX.md` (§64–§69).
- **I3:** every other part file, plus `planning/PLAN_SPINE.md` if a row targets the spine. A spine change needs a
  reason that quotes the ruling.

Do not run `assemble.py`; the lead runs it. Print
`PASS ERRATA P3R <I> handled=<n> applied=<n> adapted=<n> already=<n> rejected=<n> handoff=<n>`, followed by at most
6 lines.
