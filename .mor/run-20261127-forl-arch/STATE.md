# MOR run state — 20261127-forl-arch

- Decision contract: MOR_CASE.md §0 (primary question, owner, horizon, scope, loss function, constraints).
- Case file: MOR_CASE.md (E001–E115, U01–U12, PQ-1..PQ-7).
- Relationship to Brenner session RS-20261128-how-should-frankenoilrefining: Brenner B1–B5 cover PQ-1..PQ-7 design
  passes. MOR generation passes below are deliberately assigned to pivotal subquestions Brenner does not cover, so
  they add method independence rather than duplicate passes.

## Assignments (generation)

| ASSIGNMENT_ID | Operator | Pivotal subquestion | Status |
|---|---|---|---|
| P00-BASELINE | Baseline claim mapper | Minimum load-bearing claims + pivotal unknowns for the primary question | dispatched |
| P01-AN-mining-to-refining-transfer | Analogy / conceptual blend | Which FrankenMining mechanisms transfer to refining verbatim, with adaptation, or break? | dispatched |
| P02-FQ-value-pools | Fermi / quantitative | Where is the money in refining management, per decision class, and what fidelity does each pool demand? | dispatched |
| P03-PT-trust-legal-incentive | Perspective-taking + legal/normative + game-theoretic | Who must trust outputs, at what evidence bar; what legal, antitrust and incentive limits bind autonomous agents? | dispatched |
| P04-RC-prior-art-falsifier | Reference class | What prior refinery twins / autonomy / AI-optimization efforts exist, with what outcomes; does any already answer Q-001? | dispatched |

## Progress

- All five generation passes returned `MATERIAL_INCREMENT` (P00–P04 in `raw/`).
- Corrections folded into MOR_CASE in place (E027, E029, E032, E047, E056, E088, E100, E104, §0 citations); U13 added.
- Normalized: 137 canonical claims C001–C137 (135 AUDIT_PENDING, 2 preliminary NON_MATERIAL); evidence E116–E219
  appended by the normalizer. MOR_CASE restructured to the validator's heading contract (pre-restructure copy in
  `repro/`). `validate_mor_run.py --phase normalized`: 0 errors, 0 warnings.
- Audit dispatched to four fresh auditors: AUD01 substrate (35), AUD02 gym (33), AUD03 authority/legal (36),
  AUD04 value/wedge/prior art (33) → `audit/AUD0N-*.jsonl`.

- Audits complete (AUD01–AUD04, 137 records, 0 REJECTED). Merged deterministically into MOR_CLAIMS.jsonl
  (normalized copy kept at `repro/MOR_CLAIMS.normalized.jsonl`; merge input `MOR_CLAIMS.next.jsonl` kept). Final
  statuses: VERIFIED 68, PARTIALLY_SUPPORTED 61, HYPOTHESIS 5, NON_MATERIAL 3. `--phase audited`: 0 errors, 0 warnings.
- Auditor findings on evidence rows applied to MOR_CASE as dated "Audit note 2026-11-27" suffixes (22 rows).
- Conflict detection + synthesis dispatched to a fresh agent (no access to the Brenner workspace, for independence).

- Conflicts: one genuine conflict (D001, C031 vs C056 on the entry evidence class of incumbent outputs), RESOLVED_A
  by one source read (`audit/CONFLICTS.md`); 20 apparent tensions dissolved.
- Report written: `MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md` (83.7 KB). It flags three NEW, unaudited
  recommendations (N1–N3); they stay labelled as such and must not be cited as audited.
- Final snapshots in `final/`; `--phase final`: 0 errors, 0 warnings. **Run complete 2026-11-27.**
