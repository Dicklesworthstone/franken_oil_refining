# Round-1 cross-part follow-up sweep — brief

Each round-1 integrator edited only its own part files and recorded every change it needed in other files as a
"Cross-part follow-up". You apply all of them, one file at a time. You are the only agent editing part files
during this sweep.

## Hard rules

- First read lines 1–100 of `/Users/jemanuel/projects/AGENTS.md`.
- Never delete any file or directory.
- Never touch `~/.local/share/coding-agent-search` or `/private/tmp/claude-501`.
- Signal no process you did not start.
- Before editing a part file, copy it to `planning/plan_parts/.bak_pre_dref/<file>.pre_sweep1`.

## Inputs

The disposition files, each with a "Cross-part follow-ups" section:
- `planning/reviews/R1_G1_DISPOSITION.md` (Parts 0, I, II, V; Gemini integrator)
- `planning/reviews/R1_agy_1_DISPOSITION_III_IV.md` (Parts III–IV)
- `planning/reviews/R1_G3_DISPOSITION.md` (Parts VI–VIII)
- `planning/reviews/R1_G4_DISPOSITION.md` (Parts IX, X, appendices; owns §60.9 refusals and §66 gate register)
- `planning/reviews/R1_cod_1_DISPOSITION.md` (Part XI)

Binding context:
- `planning/PLAN_SPINE.md` §3, §6 (ADR-018..028) and §9.
- `planning/plan_parts/LEAD_INTEGRATION_LOG.md`.

## Procedure

1. Collect every follow-up into one worklist, grouped by target file. Note conflicts where two follow-ups change
   the same line or the same ID differently.
2. Resolve conflicts with these rules:
   - §60.9 (`12_partIX.md`) is canonical for refusal codes.
   - §66 (`13_partX.md`) is canonical for gate IDs and aliases.
   - The spine beats any part.
   - Where it is still unclear, pick the option that keeps the plan consistent with the most parts, and record it
     as a "lead question".
3. Apply the follow-ups file by file.
   - Many anchors were quoted before other edits landed, so match them by meaning.
   - If a follow-up is already satisfied, mark it "already done".
   - If a follow-up is wrong (the cited ID or section does not exist), mark it "rejected" with the reason.
   - Part XI is generated, so do not edit `14_partXI.md` by hand. Edit `planning/plan_parts/gen_partXI/`
     (`beads_*.txt`, `tmpl.md`).
   - After editing the generator sources, regenerate with
     `cd planning/plan_parts && python3 gen_partXI/gen.py 14_partXI.md`, then run `python3 check_beads.py`, which
     must exit 0.
4. Run a global consistency pass after the follow-ups. Grep the part files for:
   - refusal codes used with a meaning that differs from §60.9;
   - gate IDs absent from §66 and not listed as an alias;
   - "Docket" outside the kept forms (see `assemble.py` `DOCKET_KEEP`);
   - `RightsSet`;
   - bare `G-SP-03` without a/b;
   - `7ccdef62` presented as the live pin;
   - "Clarabel" presented as a production default (OPEN-OWN-17 is fail-closed).

   Fix what you find, and list each fix.
5. Run `cd planning/plan_parts && python3 assemble.py`. It must report 72 sections with none missing, duplicated or
   out of order, and appendices A–L. It writes the plan file.

## Output

`planning/reviews/R1_SWEEP.md` containing:
- the worklist with a verdict per item (applied / already done / rejected / lead question);
- the conflicts and how you resolved them;
- the fixes from the global pass;
- the outputs of `check_beads.py` and `assemble.py`.

Then reply in at most 150 words.

## Lead rulings added after the integrators reported

- **`RightsLabel` home (G3 question):** the `RightsLabel` struct and its reference members (tenant, wall and
  licence-obligation IDs) live in `forl-types` (S0). Every derived artifact in every layer carries the label, and
  `forl-src` is S1 and depends on `forl-store`. K-layer crates must not depend on the store. `forl-src` keeps the
  full `LicenceObligation` records, the catalogue and the derivation logic. Update the §60 crate table and the
  §28.10 definition note to match.
- **FU-20 (WK0 archival order):** the EP 724, CSB and RR5 WK0 snapshot capture beads must not wait on the store
  bead (BD-002). Capture writes content-addressed files with a checksum manifest to the archive directory
  (`registries/archive_snapshots.toml` lists them), and ingestion into the store is a later bead that depends on
  both. Apply this in `gen_partXI/` and regenerate.
- **New refusal codes minted by G3:** 411 `stop_work_active` and 514 (terms change). Add their rows to §60.9 with
  the family, exit and owner the G3 disposition gives, unless G4's §60.9 already assigns those numbers. If it does,
  renumber in Parts VI and VII and record the change.
- **XI lead calls, accepted:** BD-242 observes the M2′ gates and the pilot exit but does not block on them (FE-04).
  BD-021 waits on BD-001 (P-02).
- **Same-tick conflicts (III–IV question; OPEN-CLK-01):** accepted. At Class 9, when two seats' moves conflict on
  the same resource in one tick, the first claim wins in canonical role order. Rules:
  - The role order is a registered table (`registries/priority.toml`) with safety roles first (Hse, then
    Reliability, …).
  - The losing move is refused with a typed conflict refusal that names the winning move id.
  - The order is a declared gym parameter, so a study can test how sensitive outcomes are to it.
  - Part VI §41–§47 and Part V must describe the same rule.
- **Flash-point blending index unit (III–IV question):** keep it [U]. The implementation takes the formula and its
  temperature unit together from one cited source (RR6's form). A golden test must reproduce that source's
  published worked example before any blending gate relies on the index. Never pick the unit separately from the
  formula.
- **G4 lead questions (answered):**
  1. *RightsLabel home:* the canonical definition is Part IV §28.10, and the type lives in `forl-types` (see above).
     Part VII and Part VI reference §28.10; neither names itself as the home.
  2. *Spine FE-23 enum swap:* fixed in the spine by the lead. `EvidenceLane` = {PublicObserved, ArchetypeSimulated,
     SyntheticTruth, PilotObserved}; `EventObservationClass` = {ObservedRegulatorOrSatellite, ReportedDisclosure,
     InferredFromAggregates}. Make every part and Appendix A.2 match.
  3. *Spine FE-17 "R1 commercial classes":* fixed in the spine to "REV1 commercial classes". REV1 is the
     reversibility class, not the R1 reconciliation. Apply R1-cc_2-21 everywhere: §69.6 DR-13 and OPEN-OWN-01
     option (c).
  4. *931 for inequality-active cases:* wrong reason. Mint **935 `opt_backend_not_admitted`** (Substrate, exit
     **4**, owner `forl-opt`). It means an inequality-active reconciliation or QP was requested while no QP backend
     is admitted (OPEN-OWN-17); the payload names the owner ruling. 935 is unused (verified). Replace 931 in
     OPEN-NUM-01, §61.6 and the Part X wording, and in any Part III §26/§27 text that refuses inequality-active
     cases.
  5. *GRD-CONDUCT-01 owner crate:* `forl-warrant` checks it at grant issuance against the per-region tenant
     registry (`registries/tenants.toml`). `forl-market` supplies the region mapping. Add the owner in Part VI §47
     and in Part X's register row.
