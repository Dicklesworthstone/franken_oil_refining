# Drafter brief — COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md

Root: `/Users/jemanuel/projects/franken_oil_refining` (all paths below are relative to it unless absolute).

## Read first, in this order

1. `planning/PLAN_SPINE.md` — **binding**, in full. Section numbers, codenames, ADR-018..026, label rules, required
   elements (§7), the domain list (§8), fresh-eyes amendments (§9) and drafter rules (§10).
2. `planning/brenner/distillations/meta_synthesis.md` — in full (50 KB). It is the adjudicated design. Where a B pass
   disagrees with it, the meta wins unless the spine says otherwise.
3. `planning/brenner/analyses/R1_unified_crate_map_and_schema.md` — the sections your row names, plus §3 (ID scheme)
   and §5 (codenames). Use its names, IDs and key schema exactly.
4. Your row's sources below. Read large files in parts: `grep -n '^#'` first, then line ranges.

Shared references you may use as needed:
- Brenner passes `planning/brenner/analyses/B1_simulation_spine.md`, `B2_gym.md`, `B3_substrate_and_consumption.md`,
  `B4_autonomy_authority_legibility.md`, `B5_wedge_data_premortem.md`, `B6_commercial_world.md`,
  `B7_verification_gauntlet.md`; cross-exams `X1..X7_*.md`; adjudications `ADJ_cc1_X3_X5_X6.md`,
  `ADJ_cc2_X1_X4.md`, `ADJ_cc3_X2_X7.md`; family distillations `planning/brenner/distillations/by_cc.md`,
  `by_cod.md`, `by_agy.md`; `planning/brenner/distillations/disagreement_register.md`;
  `planning/brenner/intake/question_of_record.md`.
- MOR: `MOR_CASE.md` (E001–E219; decision contract; U01–U13), `MOR_CLAIMS.jsonl` (C001–C137, audited; use the
  `statement` field, which is the audited wording, and the `status`), `MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md`,
  raw passes `.mor/run-20261127-forl-arch/raw/P00..P04*.md`.
- Idea wizard: `planning/idea_wizard/IDEA_WIZARD_30_5_15.md` (§4 best five, §5 next ten, §8 must-not-omit).
- Research (cite as RR1..RR6): `planning/research/R1_frankensim_and_matdb_survey.md`, `R2_franken_mining_digest.md`,
  `R3_accounting_fit.md`, `R4_runtime_suite_and_siblings.md`, `R5_public_data_catalog_us_canada.md` (+ `.csv`),
  `R6_refining_methods_sota.md`.
- Owner's deep-research documents: `deep_research_prompt.md`, `deep-research-result-chatgpt.md`.
- Worked example: `/Users/jemanuel/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md`
  (9,496 lines; Part 0 L20, Part I L213, Part II L515, Part III L1098, Part IV L5614, Part V L7164, Part VI L7541,
  appendices L8376). Sibling: `/Users/jemanuel/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`.
  Match their depth: data models, algorithms, equations, tables, worked examples, gates, kills, failure modes.

## Assignments

| Drafter | Output (`planning/plan_parts/`) | Sections (spine §4) | Lines | Primary sources beyond the three above |
|---|---|---|---|---|
| D1 | `01_part0_partI.md` | Header, Part 0 (0.1–0.7), Part I (§1–§6) | 650 | question_of_record; MOR_CASE decision contract + E001–E012; MOR report (summary, F1–F16, R001–R0xx); raw P02 (value pools) and P04 (prior art); IW §0, §4, §8; RR2 (mining lessons, E030/E031); RR6 §1–§3 (what incumbent tools do); deep-research-result-chatgpt.md; mining plan L1–515 as the model |
| D2 | `02_partII.md` | Part II (§7–§12) | 600 | R1 §4.6; B5 §4 (evidence lanes, quad stamp); B1 seal sections; B4 §6.9–6.10; MOR C031, C056, C137 and `.mor/run-20261127-forl-arch/audit/CONFLICTS.md` (D001); IW-18; RR2 (mining epistemic core); mining plan L515–1098 as the model |
| D3 | `03_partIII_a.md` | §13–§15 | 900 | B1 in full; X4; ADJ_cc2 §3; R1 §4.2–4.5; register DR-01, DR-02, DR-04, LC-1; B5 and X1 on D2 crude valuation; RR6 (assays, crude characterization, compatibility); RR1 (thermo); MOR C054, C061; IW-01 (TAN, salts) |
| D4 | `04_partIII_b.md` | §16–§19 | 900 | B1 (unit ladder, unit cards, appendices); X4; R1 §4.4 (`UnitKind`), §4.5; RR6 (unit models, kinetics, SOTA per unit); RR1 (fs-thermochem); RR5 (GHGRP Subpart Y/C/P for emissions); deep-research-result-chatgpt.md; ADR-023 `forl-emissions` |
| D5 | `05_partIII_c.md` | §20–§23 | 900 | B1 (tankage, cohorts, custody); B2 (reliability season); B4 (MOC/PSSR); IW-01, IW-14, IW-24, IW-30; raw P02 (reliability, turnaround, blending pools) and MOR C067–C069; raw P03 (PSM, MOC legal floor); RR5 (CSB, OSHA, ECHO, PHMSA); RR6 (blending, reliability practice); register DR-02, DR-04; ADR-023 `forl-workforce`; mining plan §19 Muster (L3714) as the model for people |
| D6 | `06_partIII_d.md` | §24–§27 | 900 | B1 (seal, planner model, gaps); B2 (clocks); B3 (solvers, checker); B5 (archetype compiler); X2, X3, X4; ADJ_cc1, ADJ_cc2, ADJ_cc3; R1 crates clock/truth/observe/events/plannermodel/archetype/world/whatif/plan/opt/balance/recon; MOR C008, C041, C044, C054; mining plan §15 Pushback (L2218) and §20 Touchstone (L3944) as models; `/Users/jemanuel/projects/franken_mining/crates/fmine-recon` |
| D7 | `07_partIV.md` | Part IV (§28–§33) | 1000 | B6 in full; X6; ADJ_cc1 §3; R1 §4.8; RR3 (accounting fit); `/Users/jemanuel/projects/franken_accounting/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENACCOUNTING.md`; MOR C066, C070, C074–C079, C091–C094, C097; raw P03 (antitrust); IW-06, IW-24; mining plan §21–§23 (L4260–5356) as models |
| D8 | `08_partV.md` | Part V (§34–§40) | 1000 | B2 in full; X3; ADJ_cc1 §1; B7 (foils, RGX); R1 §4.10; MOR C016, C017, C044, C066, C072, C075, C082, C095, C116, C131, C134; IW-06, IW-12, IW-26, IW-27; chemistry plan Part IV (Bench) as a model |
| D9 | `09_partVI.md` | Part VI (§41–§47) | 900 | B4 in full; X5; ADJ_cc1 §2; raw P03; MOR C084–C102, C110, C118; R1 §3.5 (refusals), §4.9 (authority); IW-12, IW-13, IW-14, IW-24; RR4 (fastmcp, surfaces); mining plan §22 Helm I (L4800) and §30 Adit (L6731) as models |
| D10 | `10_partVII_appI.md` | Part VII (§48–§52) and **Appendix I** (public data source catalogue) | 900 + 250 | **RR5 report and CSV (primary)**; B5 in full; X1; ADJ_cc2 §2; R1 §4.7; MOR C014, C137 and E105; IW-18; the owner's explicit request: free detailed US and Canadian data from government, regulators and other entities (FERC, DOE/EIA, …) |
| D11 | `11_partVIII.md` | Part VIII (§53–§56) | 550 | RR1 in full; B3 §3 (matdb, packs); X2; ADJ_cc3 §1; R1 §4.11, §4.12; MOR C018–C020, C053; `/Users/jemanuel/projects/frankensim/COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md` and `COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md`; FrankenSim `fs-matdb` sources (read-only); chemistry plan Part V (Stockroom) as a model |
| D12 | `12_partIX.md` | Part IX (§57–§63) | 800 | B3 in full; X2; ADJ_cc3 §1; R1 §1 (crate map; add ADR-023 crates), §3.5; RR4 in full; MOR C008, C010, C015, C021, C041; register DR-14, DR-15, DR-17, DR-19; mining plan Part IV (L5614–7164) as the model |
| D13 | `13_partX.md` | Part X (§64–§69) | 800 | B7 in full; X7; ADJ_cc3 §2; meta PQ-9, §5, §6, §7; every G-/KILL- id in B1–B7 and R1 §3 (grep); MOR report; mining plan Part V (L7164–7541) as the model |
| D14 | `14_partXI.md` | Part XI (§70–§72) | 900 | meta §4 and §8 (P-01..P-25); B5 §9 and every pass's milestone section; R1 §1.3 creation schedule; mining plan Part VI (L7541–8376; 357 beads) as the model; IW §4–§5 (bead-shaped ideas) |
| D15 | `15_appendices.md` | Appendices A, B, C, D, E, F, G, H, J, K, L (not I) | 900 | R1 §6 (glossary), §4.12 (UA); verdict tables of B1–B7 and the ADJ files; disagreement register; IW file; MOR report and claims; math in B1, B2, B6, B7 appendices and meta; raw P02 (economics); raw P04 and MOR C119–C126 (prior art); RR2 and mining plan Appendix K (L9244) for lessons |

## Rules

- Follow spine §10. Write only your output file. Never edit sources, never delete files, no git.
- Use the spine's section headings exactly. Content, not summaries of content. Dense, cited, labelled.
- When a source number is TOY or failed to reproduce (meta §7 risk 3), say so; never upgrade it.
- If two sources conflict and the spine/meta does not settle it, follow the meta, state the conflict as **OPEN** with
  a fail-closed default, and list it in DRAFTER NOTES.
- End with the fenced `DRAFTER NOTES` block.
- When finished, reply (subagents) with ≤150 words: file, line count, sections covered, top 3 issues for the lead.
  Panes print exactly: `PASS DRAFT DONE plan_parts/<file>`.
