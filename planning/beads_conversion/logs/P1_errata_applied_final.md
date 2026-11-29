# P1 errata applied · final integration (handoff blocks, lead decisions 1–7)

Source: every block in `P1_errata_handoff.md` (31 blocks). Backups: `plan_parts/.bak_pre_dref/<basename>.pre_P1h` for
05, 07, 08, 09, 10, 12, 14, 15, INTEGRATION_NOTES.md, gen.py, tmpl.md, beads_{a,b,c}.txt, beads_export.json and the
assembled plan. Paths are relative to `planning/plan_parts/` unless they start with `gen_partXI/`, which is also under
`plan_parts/`. Each old text was checked against the current file before its edit. Blocks I2 had already applied were
verified in place and not re-applied.

Totals: blocks=31 applied=22 adapted=8 rejected=1; br beads changed=4.

## Handoff blocks

| # | Block | Status | File:line | Note |
|---|---|---|---|---|
| 1 | I3 · S1 E20 (BET-VV-04) → §67.4 | applied | 13_partX.md:993, :1019 | Applied earlier by I2 and verified; not re-applied |
| 2 | I3 · S1 E52 (`LaneTag`, `GuardCheck`) → §60.3 | applied | 12_partIX.md:718 | Applied earlier by I2 and verified; not re-applied |
| 3 | I3 · note on S2 24 vs S3 E33 (G-SP-01) | applied | 13_partX.md:649; 03_partIII_a.md:473 | Lead decision 6: S3 E33 wins. I2's "INV-SP-01/03/05/13" stands and matches §13.10, so S2 24 stays rejected. No edit |
| 4 | I3 · note on S2 22 (τ_ret), extra places | adapted | 05_partIII_c.md:16; 15_appendices.md:184, :660 | Used the given wording "every origin with share ≥ τ_ret is kept/retained". At :660 I also wrote "one truncation at threshold τ_ret" to match §14.7, where truncation is below τ_ret, and rewrapped the paragraph. 03_partIII_a.md:887/890 quote FE-01 and stay |
| 5 | I3 · S2 57 → BD-072 | applied | gen_partXI/beads_a.txt (BD-072) | Informational. BD-072's acceptance is already strict (≥ 122 matched, 100% Canadian), so no edit was needed |
| 6 | I3 · S2 60 (3b) → §66.3 G-M0-FIDELITY | applied | 13_partX.md:642 | Applied earlier by I2 and verified; not re-applied |
| 7 | I3 · S3 E35 (G-PS-03 scope) → §66.9 | applied | 13_partX.md:810 | Applied earlier by I2 and verified; not re-applied |
| 8 | I3 · S3 E59 → BD-158 `A` line | adapted | gen_partXI/beads_b.txt:314 | Dropped the self-reference "BD-158," inside BD-158's own row. Wrote "Owns INV-WAR-13, INV-WAR-17, INV-WAR-19 and INV-WAR-20 (§44.10; forl-warrant `full`, M1), with the `ObligationQueue` as a forl-store collection (P1 S3 G08-Q7)." |
| 9 | I3 · S4 7 (`registries/factors.toml`) → §60.7 | adapted | 12_partIX.md:862; 07_partIV.md:435–436 | Lead decision 1 confirms the name, so "name proposed" was dropped. Tree entry: "gates (BD-086), factors (BD-133.2; §28.10),". In §28.10 the sentence "The file name is proposed … until the lead confirms or renames it." became "…refuses 803 `factor_unregistered`; §60.7; P1 S4 G09-I6)" |
| 10 | I1 · S3 E48 (FIRST-CONTRAST home) → gen.py | applied | gen_partXI/gen.py:12; 14_partXI.md:1507 | `"FIRST-CONTRAST": "66.4"`. BD-185 now renders "Produces FIRST-CONTRAST (§66.4 predicate)" |
| 11 | I1 · S1 E21 (KILL-VV-COST kill-index row) → gen.py | applied | gen_partXI/gen.py:15, :389; 14_partXI.md:765 | Added a `KILL_INDEX_OVERRIDES` dict (kill → phase cell, decision record), validated against §67.2. The row reads as given. The tmpl.md note under the index stays |
| 12 | I1 · P1 edges the bead source cannot hold | adapted | gen_partXI/tmpl.md:409; 14_partXI.md:961 | Lead decision 4: the edges stay in `br` only and gen.py's ordering rule is unchanged. Added the §72.2 paragraph "Bead-level edges held in `br` only" with all 21 edges, the §72.1-order reason, `br` as the authority, and the §72.7 rows showing the work-package-ordered subset. Adapted: I re-checked I1's "each would make a WP-level cycle", and it holds for 11 of the 21 only. The other 10 (BD-072, -078, -084, -085, -292, -297, -316 → BD-086; BD-059 → BD-083; BD-144, -179 → BD-354) invert the WP order without closing a cycle, so the paragraph lists them in two groups. All 21 point to a WP listed later. Also added "a re-import (§72.4 pass 2) keeps them" |
| 13 | I1 · edges now in the plan that `br` may lack | applied | br | Verified in br: BD-235→BD-213, BD-104→BD-043, BD-213→BD-138, BD-224→BD-283, and BD-281.1 as BD-281's child. No br change |
| 14 | I1 · S2 22 (τ_ret wording) → I3 files | applied | 05_partIII_c.md:16; 15_appendices.md:184, :660 | Same edits as block 4. §14.7 already agreed |
| 15 | I1 · S2 58 (credit tracker producer) → §52.6 Delivery | adapted | 10_partVII_appI.md:2173 | BD-352's plan row delivers all three views and says "§52.6 names this bead", so keeping "[U: assign an executing WP]" for two of them would contradict §72.7. Wrote "BD-352 (WP-M0-06) delivers the imported crude-quality tracker, the tightness dashboards and the compliance-credit cost tracker. The credit tracker's producer is BD-312.4 (a child task of BD-312, WP-M0-05). Each view's full source and rights receipts are [U: verify them before the view activates]." |
| 16 | I1 · S4 31 (RD stress fixtures, BTC) → §32 and App. F.14 | adapted | 07_partIV.md:2008; 15_appendices.md:990 | §32.4: a paragraph after the candidates table, "Renewable-diesel stress fixtures (DESIGN; BD-237, binding; P1 S4 G11-I4)": +$0.90, −$0.65 and +$1.60/gal per edition set (RFS, LCFS, 45Z and BTC); BTC's expansion is [U]; derivations [U]. F.14 holds the twenty EDR counterexamples (FX-EDR-01..20, cited across the plan), so a row would need an id that breaks that range. A note after the table ("Binding fixtures outside the EDR set") carries the same values without an FX-EDR id |
| 17 | I1 · notes for the lead (S4 25, S4 32) | applied | gen_partXI/beads_b.txt:591; gen_partXI/beads_c.txt:352 | Lead decision 3: BD-349 and BD-351 set to `xv=observed`, matching BD-350, and the export now reads "observed". S4 32 asked for no edit |
| 18 | I3 · S5 (no other-file changes needed) | applied | 12_partIX.md:1117 | Verified that the §60.9 row 213 `hypothesis_coupling_outside_dev` exists for 05_partIII_c.md:1547. No edit |
| 19 | I1 · S5 notes for the lead | applied | br; gen_partXI/gen.py:21; 14_partXI.md:559 | Edges BD-355→BD-354, BD-249→BD-130 and BD-288→BD-275 are in br. S5 37 (lead decision 2) is done through an `XV_OVERRIDES` dict (BD id → verdict cell, validated). The BD-275 M6 inventory row now reads "…(named fallback: calibrated L1/L2 path runs, L3 calibration-only; claims withheld)". S5 3 needed no edit |
| 20 | I2 · applied the I3 handoffs that target I2's files | applied | 13_partX.md; 12_partIX.md | Informational. Its four items were verified (blocks 1, 2, 6, 7) and not re-applied |
| 21 | I2 · S1 E15 (INV-INTEG-06 phase) | applied | 05_partIII_c.md:958 | "\| M0 (type, BD-043), M4 (RBI) \|" |
| 22 | I2 · S1 E18 (fix-route owner) → BD-032 | adapted | gen_partXI/beads_a.txt:140 | ⟦surface⟧ and ⟦seatverbs⟧ render as BD-196 and BD-339, so the given "(fix routes, BD-196/BD-339; §60.7)" would print the ids twice. Wrote "⟦surface⟧ (questions), ⟦surface⟧ and ⟦seatverbs⟧ (fix routes; §60.7)" |
| 23 | I2 · S1 E34 (OPEN-DATA-03 = OPEN-DEL-02) → §70.16 | applied | gen_partXI/tmpl.md:274 | As given |
| 24 | I2 · S1 E35 (outreach from WK0) → §L.2 | applied | 15_appendices.md:1346 | As given |
| 25 | I2 · S3 E26 (`lane_not_served`) → §41.5 | applied | 09_partVI.md:200 | As given. The 715 row is at 12_partIX.md:1146 |
| 26 | I2 · S3 E38 (`PositionMandate` home) → §31.5, §37.8 | applied | 07_partIV.md:1600–1601; 08_partV.md:1382 | Text as given. The §31.5 comment continues on an aligned second comment line |
| 27 | I2 · S3 E33 (G-SP-01 + INV-SP-13) → BD-152 | applied | gen_partXI/beads_b.txt:282 | As given |
| 28 | I2 · S4 18 (G-SG-03 power) → BD-204 | applied | gen_partXI/beads_b.txt:572 | As given. Recomputed: n = 40, critical value 26, P(pass) 0.0403 at 50% and 0.9456 at 75% |
| 29 | I2 · S4 24 (`custody_adr_missing`) → §44.1 | applied | 09_partVI.md:1073 | As given |
| 30 | I2 · S4 15 (KILL-M1-ARCH fallback gate id) | rejected | 13_partX.md:941 | Lead decision 5: the fallback stays the named evidence check `kill_m1_arch_fallback_acceptance` (BD-193). No G-M1-ARCH-FALLBACK is minted and I2's §67.2 text is kept |
| 31 | I2 · §60.9 reconciled keys → bead texts | adapted | gen_partXI/beads_a.txt:291, :426; gen_partXI/beads_b.txt:109, :118 | Lead decision 7. BD-059, BD-125 and BD-282 as given. BD-083 as given, plus "(⟦ssfreeze⟧)" after "forl-store's append hook", because the hook belongs to BD-059 (P1 S2 G03-Q10) and not to the signer |

## br changes (step B; `br update --description-file … --acceptance-criteria … --if-unchanged <updated_at>`)

Description files: `planning/beads_conversion/desc_lead/BD-{059,125,282,083}.md`. The acceptance field was re-extracted
with `extract_ac.py` from each file. `check_br.py --ids BD-059,BD-125,BD-282,BD-083` reports 0 errors.

- **BD-059** (`forl-ssfreeze-o4q`):
  - Every 506 `registry_lock_unratified` (exit 5) and 502 `migration_lock_held` (exit 6) mention is now 304
    `freeze_without_ruling` (Authority, exit 7). This covers the refusal contract, the acceptance checklist, the e2e
    step 4 assertion and the failure modes (merged into one bullet that names all four §60.9 guarded operations), and
    the P1-ruling note, which now says how §60.9 reconciled the three proposals.
  - The old spellings are noted as aliases.
  - Tests renamed: `migration_lock_held_refuses` → `production_write_refuses_304_freeze_without_ruling` and
    `guarded_ops_refuse_506_registry_lock_unratified` → `guarded_ops_refuse_304_freeze_without_ruling`.
  - The "no code assigned" open question is marked resolved.
  - The `key_class_not_durable` bullet now says it is raised by the forl-store append hook only, with §60.9's fix
    text, and points the production-key case to BD-083's `custody_adr_missing`.
  - The Provenance quote matches the new plan row. Every guarded operation, every test and the OPEN-OWN-18 payload is
    kept.
- **BD-125** (`forl-ledger-lkzl`):
  - The production-lane refusal is now 304 `freeze_without_ruling` (exit 7) in the design, the acceptance checklist,
    the `production_write_refused` test, e2e step (4) and the failure modes.
  - Test renamed: `ledger_prod_write_migration_lock` → `ledger_prod_write_304_freeze_without_ruling`.
  - The "FORL-REF code unassigned" open question is marked resolved, the aliases are noted, and the Provenance quote is
    updated.
- **BD-282** (`forl-c0freeze-w46w`):
  - It already cited 502 `schema_change_without_migration` (exit 6) in its tests and failure modes. That key is now
    also in the post-freeze guard design, the acceptance checklist, the planted test line and the failure modes.
  - The "exit 6 natural, confirm with the lead" guidance is now a statement.
  - The pre-ruling write cites 304 `freeze_without_ruling`, the "code unassigned" open question is marked resolved,
    and the Provenance quote is updated.
- **BD-083** (`forl-signer-i9a`):
  - The production-key request used 304 `key_class_not_durable`, which §60.9 now gives only to the forl-store append
    hook. It is rewritten to 304 `custody_adr_missing` (forl-signer; `create_production_key`, `run_production_ceremony`,
    `activate_signature_slot`; the payload names the refused operation; fix `HumanAct(owner ruling OPEN-OWN-19)`) in
    the scope, design, acceptance checklist, tests, e2e step 6 and failure modes.
  - `key_class_not_durable` now has its own bullet (forl-store append hook, BD-059), and the acceptance checklist has
    an item linking this bead's tag to BD-059's hook and test.
  - Test renamed: `production_key_304` → `production_ops_304_custody_adr_missing`, which covers the three operations.
  - The two "plan gap" open questions are marked resolved, and the Provenance quote is updated.
- No `br dep add` or label changes were needed. The full `check_br.py --quiet` reports errors 0, warnings 123 (the
  same as before) and descriptions 542/0 failing.

## Regeneration and checks (step C)

- gen.py: beads 377, edges 1236, 52 WPs.
- check_beads: 0 cycles and 0 later-phase deps.
- check_gates: missing, late and ghost are all 0, and `promoted_failures False`.
- assemble.py: 72 sections; no missing, duplicate or out-of-order sections.
- export_beads (`python3 export_beads.py ../plan_parts/gen_partXI beads_export.json`; the script needs both arguments):
  the export differs from the pre_P1h copy only in the acceptance of BD-032, -059, -083, -125, -152, -158, -204 and -282
  and in the `exit_verdict` of BD-349 and BD-351.

## For the lead (not changed: outside the four br beads this job may touch)

- **Stale plan quotes in br.** The br descriptions of BD-032, BD-152, BD-185 and BD-204 still quote their pre-errata
  plan wording: "BD-196 (questions and fix routes)"; "INV-SP-01/03/05 green" ×3; "FIRST-CONTRAST (§70.5" ×2; "power .95"
  ×2.
- **Old spellings in br test names.** 20 other br beads still use `oc_undeclared` or `study_value_undeclared` inside
  test names such as `oc_undeclared_refuses_715`. `rename_keys.py` matches on `\b`, so it does not rewrite a key
  embedded in a longer identifier. The beads are BD-072, -078, -086, -136, -173, -177, -182, -184, -191.2, -192,
  -194, -218, -267.4, -299.1/.2/.3, -307, -315, -330.4 and -351.
