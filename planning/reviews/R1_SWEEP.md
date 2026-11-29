# Round-1 cross-part follow-up sweep: R1_SWEEP

Date: 2026-11-28. Brief: `planning/reviews/SWEEP_BRIEF_R1.md`, including every lead ruling added after the
integrators reported. Inputs: the five dispositions (G1; III–IV, agy_1; G3; G4; cod_1).

Every part file was backed up before its first edit, to `planning/plan_parts/.bak_pre_dref/<file>.pre_sweep1`. The
files backed up are 01, 02, 03, 05, 06, 07, 08, 09, 10, 11, 12, 13, 14 and 15, plus the five generator sources as
`gen_partXI_*.pre_sweep1`. 04 needed no edit. Nothing was deleted.

Part XI was edited only through `gen_partXI/` (`beads_a.txt`, `beads_b.txt`, `beads_c.txt`, `tmpl.md`) and then
regenerated.

Headings and labels were checked against the backups by script. Every `# PART`, `## n.` and `## Appendix` count is
unchanged. The FACT, DESIGN, HYPOTHESIS, TARGET, OPEN, TOY and [U] counts are unchanged or higher, with one
deliberate exception: Part X lost one [U], on the GRD-CONDUCT-01 row, which read "[U]: Part VI names no owner crate".
The lead's owner ruling resolves that uncertainty.

## Totals

| Source | Items | Applied | Already done | Rejected | Left as a lead question |
|---|---|---|---|---|---|
| G1 (11 blocks, 27 sub-items) | 27 | 16 | 10 | 1 | 0 |
| III–IV (agy_1) | 18 | 8 | 10 | 0 | 0 |
| G3 FU-1..20 | 20 | 13 | 7 | 0 | 0 |
| G4 table rows | 28 | 26 | 2 | 0 | 0 |
| cod_1 | 5 | 2 | 3 | 0 | 0 |
| Lead rulings in the brief | 10 | 9 | 1 | 0 | 0 |
| **Total** | **108** | **74** | **33** | **1** | **0** |

No item was left unapplied pending the lead. The six questions in the last section concern how I applied certain
items.

## Worklist by source, with verdicts

### G1 (R1_G1_DISPOSITION.md)

| # | Target | Item | Verdict |
|---|---|---|---|
| 1a | 13 §64.5 | G-VV-RGX-01 per §36.6 (R1-cc_1-02) | already done |
| 1b | 13 §66.4 | G-GYM-02/-03 per §36.5–§36.6 (R1-cc_1-02/-16) | already done |
| 2a | 12 §60.9 | rows 212 `no_claim_in_domain`, 213 `calibration_required` | already done |
| 2b | 12 §60.9 | 707 key `card_missing_required_fixed_slot` | already done |
| 2c | 12 §57.4 | `SimDurationNs` struct | already done |
| 2d | 12 §60.3 | forl-types row adds `SimDurationNs`, `RightsLabel` | applied (row says single home §28.10, per lead) |
| 2e | 12 §63.7 | drop the duplicate `Rights`/`LicenceObligation` block | applied, pointing to §28.10 (forl-types) and §49.3 `RightsOps`, per lead; G1's "canonical in §49.3" superseded |
| 3a | 09 §41.5 | Controller row: DC-RIN-TRADE; DC-RIN-RETIRE on Hse | applied |
| 3b | 09 §43.3 | `forecasts: Vec<(FixedSlotId, SlotFill)>` | applied |
| 3c | 09 §43.3 | remove the `ForecastSlot` struct | already done |
| 3d | 09 §43.4 | 707 guard row text | applied |
| 3e | 09 §43.5 | "scored at the declared baseline (§10.4)" | applied |
| 3f | 09 §43.7 | selective-forecasting row → baseline | applied |
| 3g | 09 §46.2 | M1/M2 season rows | applied to M1 (follows §39.2: Hse (RVO) active; Controller reference-cast on the C0 ledger); M2 already done |
| 3h | 09 §47.2 | pointer to the canonical `RightsLabel` | applied, pointing to §28.10 in forl-types (lead), not §49.3 |
| 4a | 06 §25.3 | trait block → pointer to §34.7 | already done |
| 4b | 06 §25.4 | Class 8 wording; Class 9 ApplyMove row | applied, with the lead's Class-9 rule (priority.toml; 702 `same_tick_conflict` naming the winner) |
| 5 | 04 §16.2.7 | `ConstraintPassport` → §42.4; `GapCause` → forl-recon §27.7 | already done |
| 6 | 05 §22.8 | Hse in Planning seasons (RVO) at M1, Ops at M2 | applied |
| 7 | 07 §28.10 | replace the struct with a pointer to §49.3 | **rejected**: superseded by the lead ruling that §28.10 is the single home. The struct stays there, now with forl-types and `LicenceObligationId` members |
| 8a | 10 §49.3 | header comment: type homed in forl-types | applied, adapted to the lead ruling (forl-src S1 keeps records, catalogue and derivation) |
| 8b | 10 §52.4 | `ForecastRegistration` → pointer to §10.2 | already done |
| 9a | 11 §54.5 | `obligations: LicenceObligations` → `rights: RightsLabel` | applied (comment cites §28.10 and §49.3) |
| 9b | 08/11 L1 | em dash in the PART V and PART VIII headings | already done |
| 10a | XI BD-160 | 707 per declared fixed slot; `Missing` is legal | applied (beads_b.txt) |
| 10b | XI §70.2, §70.7, BD-087 | SEV-0 → INC0 | applied (tmpl.md ×2, beads_a.txt) |
| 11 | 15 App. J | RVO 311–942 (C076) | applied (pool row and J.3 line) |

### III–IV (R1_agy_1_DISPOSITION_III_IV.md §3)

| # | Target | Item | Verdict |
|---|---|---|---|
| 1 | 13 §64.5/§66.4/§66.5 | agy_1-05 rows | already done. G4 rejected agy-05's "BL-LP > BL-RAND", following Part V §36.5 |
| 2 | 10 §49.8, §49.3/App. I, §52.2 | strata 3a/3b; tier–obligation consistency; OFAC baseline | already done: (3a)/(3b), §49.8 (g) and the HC-24 fallback are present. G3's rejection of the tier demotion and of the `ofac_licences.toml` name stands |
| 3 | 13 | KILL-M3-SOLVER; G-M3-SIMPLEX; G-VV-RG2-02 | already done |
| 4 | 15 L.3 | FE-17 wording | already done |
| 5 | 13 §66.9 | G-WAR-07 row | row already done; owner narrowed to `forl-market` (applied; G3 and cod_1 agree) |
| 6 | 15 A.2 | FE-23 enums | applied, with the lead-corrected FE-23 order |
| 7 | 13 G-M4-CALIB | reconcile with ADR-028 | already done (split into -MECH and -CLAIM; pooling not adopted) |
| 8 | 12 §60.9 | 852 `pre_closing_control` | already done; 07 §30.7 (813) and §32.6 (852) now read "(exit 7; §60.9)" (G4 rows) |
| 9 | 12 §62.6 | `SlotPhase` enum | already done |
| 10 | 12 §61.4 | general-form bound sentence | applied |
| 11 | 12 §60.3 | forl-unitops: 25 `UnitKind`s | applied |
| 12 | 09 §42.4 | `staleness_budget_ns: SimDurationNs` | applied |
| 13 | 09 §42.6 | replays in forl-arena (V); recon (K) combines | applied (the 314 `sealed_truth_access` sentence was already present) |
| 14 | 09 §41.10, §46.2 | G-SP-03b cost line; Ops at M2 | already done |
| 15 | 11 §53.5, §54, §54.7 | forl-blend → forl-stream; `assay` feature; fs-math/fs-ivl | already done |
| 16 | 02/08/09/10/11/12 | RightsLabel / ForecastSlot / ForecastRegistration dedup; `SimDurationNs` | applied where still open (02 §7.6, 09 §47.2, 10 §49.3, 11 §54.5, 12 §57.4/§62.3/§63.7); the rest already done by G1 |
| 17 | 15 F.8, G.2 | pin `a99a6eccb5` | already done |
| 18 | 15 C.4 | source errata (RR6 §9.5; RR6 §1.5 flash) | applied; the flash item is worded per the lead ruling (unit [U]; formula and unit come together from one cited source; golden test) |

The two III–IV questions for the lead (Class-9 priority and the flash unit) were answered in the brief. They are
applied under the lead rulings below.

### G3 (R1_G3_DISPOSITION.md, FU-1..20)

| FU | Target | Verdict |
|---|---|---|
| 1 | 13 G-WAR-04 OC curve | already done |
| 2 | 13 G-SG-02 (42 tasks) | already done |
| 3 | 13 G-SG-04 liveness-first text | applied |
| 4 | 13 G-WAR-07 row and the drafter note | already done |
| 5 | 07 §33.5 G-MKT-07 liveness arm | applied |
| 6 | 13 G-MKT-07 "passes only with G-WAR-07" | applied |
| 7 | 13 G-DATA-SNAP-00 two arms (00a/00b) | applied |
| 8 | 13 §69.6 OPEN-DATA-03 | applied: the existing OPEN-DATA-01..05 row's 03 default is aligned (00b on two operator-owned copies; ruling by 2026-12-15; capture never waits) rather than adding a duplicate row |
| 9 | 12 §60.9: 411, 513 owner, 514, 901–905 owner, 915 | 411 applied (Safety, 7, forl-warrant; plus the mapping row and the G-WAR-01 phase bullet); 513 owner applied as `RightsOps::publishable_public`; 514, 901–905 and 915 already done |
| 10 | 07 §28.10 single home | applied per lead (forl-types; `licences: BTreeSet<LicenceObligationId>`; `sources`; catalogue-free `union`) |
| 11 | 12 §63.7; `rights: RightsLabel` | applied (§63.7, §57.4 VcfRuleCard and §62.3 LogRecord) |
| 12 | 02 §7.6 and the notes type list | applied; crate home per lead |
| 13 | 13 G-M0-INTEGRITY, G-DATA-RIGHTS-01, G-DATA-GUARD-01, GRD-PUB, GRD-CONDUCT, §69.6 | applied: 915 added to G-M0-INTEGRITY (509–511 already present); RIGHTS (a)–(g); GUARD differencing pairs and the 95% honest pass; GRD-CONDUCT owner per lead. GRD-PUB-01..06 already present |
| 14 | 13 G-M5-AUTH mutation liveness | already done |
| 15 | 08 §35.3 `SlotFill` | applied the DecisionCard note (§43.3 uses the same slot types; slot set in `registries/decision_classes.toml`). The `MissingReason` name was not adopted, because §10.4 already defines `Missing { reason: AbstainReason }` |
| 16 | 02 §10.2 `dist` Abstain comment | applied |
| 17 | 03 §15.4 PseudoBinding | already done |
| 18 | 03/06 G-SP-03a/b split | already done (no bare citation remains in 03 or 06) |
| 19 | 13 G-M4-CALIB vs ADR-028 | already done |
| 20 | XI WK0 archive order | applied per lead; see the FU-20 lead ruling below |

### G4 (R1_G4_DISPOSITION.md table)

| Target | Item | Verdict |
|---|---|---|
| 09 §44.10 | G-WAR-01: INV-WAR-1, -5, -7 at M0; INV-WAR-3 arm at M1 | applied |
| 09 §43.4 | 707 "(a fixed forecast slot has no entry; §10.4)" | applied |
| XI | INV-WAR-1, -5 and -7 green (INV-WAR-3 arm at M1) | applied (beads_a.txt) |
| XI | "INV-WAR-3 arm" spelling | applied |
| XI | G-M4-CALIB-MECH / -CLAIM ids | applied (beads_c.txt titles; tmpl.md L30, L181, L239, L251–252, L277; WP-M4-03 gate list in the global pass) |
| 08 §34.6 | 30,079× from the printed SDs (B7's 30,334× from unrounded inputs) | applied |
| 06 §26.5 | G-M3-SIMPLEX "against the admitted cold backend" | applied |
| 07 §30.7 | 813 "(exit 7; §60.9)" | applied |
| 07 §32.6 | 852 "(exit 7; §60.9)" | applied |
| 07/10 | one home for `RightsLabel` | applied per lead (§28.10; forl-types) |
| 01 | conduit C1 → CD1 | applied |
| 05 | conduit C5 → CD5 (×3) | applied |
| 09 | conduits C1/C2/C3/C5 → CD1/CD2/CD3/CD5 (12 rows) | applied: 17 lines, 22 tokens, with "DR-I-C2" excluded |
| 11 | RECONV | already done (§55 defines RECONV fail-closed) |
| PLAN_SPINE | FE-17 "R1 commercial classes"; FE-23 parenthetical | already done (the lead fixed the spine; parts aligned under the lead rulings) |

(15 table rows; 28 items once the multi-row entries are counted: 05 ×3 and 09 ×12.)

### cod_1 (R1_cod_1_DISPOSITION.md)

| # | Item | Verdict |
|---|---|---|
| 1 | 13 G-M4-CALIB two rows | already done (as G-M4-CALIB-MECH and -CLAIM) |
| 2 | 13 G-WAR-07 row | already done |
| 3 | 13 drafter note on G-DISC/G-WAR-07 | already done |
| 4 | 13 G-M0-INTEGRITY "wrong catalogue → 915 (FE-06)" | applied |
| 5 | re-assemble | applied (final `assemble.py` below) |

### Lead rulings in the brief

| Ruling | Verdict and where |
|---|---|
| `RightsLabel` home | applied. **07 §28.10** is the single definition: `tenants`, `walls`, `licences: BTreeSet<LicenceObligationId>`, `sources`, with a catalogue-free `union`. The type lives in forl-types (S0). **12 §60.3**: forl-types carries `RightsLabel`; forl-src (S1) keeps the full `LicenceObligation` records, the catalogue and the obligation-aware derivation (`RightsOps`: `derive`, `publishable_public`); forl-claim carries the label with no store edge. **12 §63.7**: K crates use only `union`. **10 §49.3**: `RightsOps` is an extension trait over `forl-types::RightsLabel`, and `LicenceObligation` records are keyed by `LicenceObligationId`. **02 §7.6, 09 §47.2 and 11 §54.5** refer to §28.10 |
| FU-20 WK0 archive order | applied in gen_partXI. The ten capture beads (BD-003..BD-012) have no deps and write content-addressed files plus a checksum manifest listed in `registries/archive_snapshots.toml` (00a). BD-002 is retitled to "Durable archive stores: OPEN-DATA-03 ruling or its default…" and capture never waits on it. **New BD-289** "Ingest the ten WK0 captures into the named durable stores (G-DATA-SNAP-00 arm 00b)" depends on BD-002 and BD-003..BD-012. BD-013 (the G-DATA-SNAP-00 record) depends on BD-289 and records both arms. EP 724's DESIGN capture target is 2026-12-20. tmpl.md rule 9, the Day-one row, the first-wave paragraph, the OPEN-DEL-02 row and the Ships/Exit rows were updated |
| 411 / 514 | 411 `stop_work_active` row added (Safety, 7, forl-warrant; INV-WAR-13; §44.7). 514 `source_terms_changed` was already in §60.9 with G3's meaning, so no renumbering was needed |
| XI lead calls (BD-242 observes M2′ gates and the pilot exit; BD-021 waits on BD-001) | already done (verified in the regenerated 14) |
| Same-tick conflicts (OPEN-CLK-01) | applied. **06 §25.4** Class 9: the role order is `registries/priority.toml` with safety roles first (Hse, then Reliability, …); the first claim wins; the loser is refused with FORL-REF-702 subcase `same_tick_conflict`, whose payload names the winning `MoveId`. A DESIGN bullet records the order as a declared gym parameter whose digest is in the StudyDecl. The OPEN-CLK-01 rows in 06, 12 §57.8 and 13 §69 match. **08 §34.3/§34.5** and **09 §41.5** state the same rule; the §34.5 test adds the refusal and a reproducible alternative order. **12 §60.9** gives 702 the subcase key and a mapping row |
| Flash-index unit | applied. **03 §14.10** and **15 F.11, C.4**: the unit stays [U]; the formula and its unit come together from RR6 §1.5's form (°F; Wickey–Chittenden 1963, [R] in RR6); a golden test must reproduce the source's worked example before any blending gate relies on the index, and until then the card does not load. The kelvin doubt is recorded, not resolved by relabelling |
| FE-23 enums | applied: 02 §7.5, 12 §62.6 comment, 15 A.2, XI BD-046 (beads_a.txt; it had said EventObservationClass keeps PublicObserved and PilotObserved), and the 10 §51 table (global pass) |
| REV1 commercial classes | applied. 13 §69.6 DR-13, OPEN-OWN-01 (c) and OPEN-OWN-11 already read REV1; the 05 §20.8 and XI §70 seats rows were fixed in the global pass |
| 935 `opt_backend_not_admitted` | applied: 12 §60.9 row (Substrate, **4**, forl-opt; the payload names the owner ruling) plus a mapping row; §61.3 reconciliation row; §61.6 OPEN-NUM-01; 13 §69.4. No Part III §26/§27 text refuses inequality-active cases with 931 (06's 931 is correctly `opt_not_converged`) |
| GRD-CONDUCT-01 owner | applied: 09 §47.5 (owner paragraph and guard-table row) and the 13 §66.9 row: `forl-warrant` at grant issuance against `registries/tenants.toml`, with `forl-market` supplying the region mapping. 07 §33's one-tenant bullet cites it |

## Conflicts and how they were resolved

1. **RightsLabel home** (G1: §49.3 in forl-types; G3: §28.10; III–IV: dedup only). The lead ruling settles it:
   §28.10 holds the definition and the type lives in forl-types. Rust allows inherent impls only in the defining
   crate, so the forl-types struct carries only a catalogue-free `union`. forl-src supplies `RightsOps` (`derive`,
   `publishable_public`) as an extension trait. This is recorded as lead question 2.
2. **Hse at M1** (05 §22.8 III–IV text: "Hse seat in Ops seasons"; the old 09 §46.2 M1 row: Controller in Planning
   seasons). Part V §39.2 wins, because it is the most specific statement and G1 aligned to it: at M1, Hse (RVO) is
   an active Planning seat and Ops seasons start at M2; the Controller is reference-cast on the C0 ledger.
3. **Missing forecast slot** (G3/old 09: "scored as missing", `MissingReason`; G1/§10.4: scored at the declared
   baseline, `AbstainReason`). §10.4 is the canonical home and wins.
4. **ForecastSlot home** (agy_1-26: §35.3; G1: §10.4). §10.4 wins, as G1 already argued; §35.3 and §43.3 point to
   it.
5. **RVO gross range** (G4-era text: $308–941M; G1: $311–942M). C076's 311–942 is used (Appendix J); the upper end
   uses the unrounded 2.4528 B gal.
6. **Class-9 loser refusal** (G1: "conflicting claims refuse 702"; lead: "a typed conflict refusal naming the winning
   move id"). I used a new 702 subcase, `same_tick_conflict` (exit 2), with the winner's MoveId in the payload. This
   keeps §60.9's single 702 meaning ("move precheck failed") and needs no new code. Recorded as lead question 1.
7. **G-WAR-07 owner** (agy_1-19: two crates; G3 and cod_1: forl-market). forl-market runs the diagnostics; two
   integrators agree.
8. **G-M4-CALIB** (agy_1-22: pooled instances; ADR-028: split). The spine wins: -MECH and -CLAIM, with no pooling.
9. **FU-20 ingestion order** (G3: BD-013 depends on BD-002; lead: ingestion is a later bead that depends on both).
   The lead wins: BD-289 is minted, and BD-013 depends on BD-289. Recorded as lead question 3.
10. **931 for inequality-active cases** (G4-era §61.6/OPEN-NUM-01). Lead ruling: 935.

## Global consistency pass

Each scan reads assembled bodies (DRAFTER NOTES blocks excluded, via `assemble.split_notes`) from all 15 part files.

| Scan | Result |
|---|---|
| Refusal codes vs §60.9 | Script maps code → key from §60.9 (with the B4/R1 order for 301–313, 401–408 and 701–714) and checks every "NNN key" use: **0 mismatches**. Every `FORL-REF-NNN` and "refuse(s) with NNN" use resolves to a registered code: **0 unregistered**. Context checks of 201, 205, 113, 507, 513, 604, 915, 931 and 944 found only registry-consistent or non-refusal numbers (quantities, line numbers, mining-code maps) |
| Gate IDs vs §66 | 2 real gaps found and **fixed** (see fix 9). Remaining hits: mining ids already declared "not FORL ids" in §66.7 (G-MUST-*, G-HELM-1..7), family references (GATE-M2P-*, G-M2PUB-*, "G-WAR gates") and the grammar placeholder G-X |
| "Docket" outside DOCKET_KEEP | 0 lines to rename; the 10 kept lines are the ADR-027 naming note or regulator dockets (STB EP 724, CEC 23-SB-02) |
| `RightsSet` | 0 |
| Bare `G-SP-03` | 13's alias definitions (correct). 5 in Part XI **fixed** (fix 3) |
| `7ccdef62` as the live pin | one stale default in 06 **fixed** (fix 7); all others state that FD-15 supersedes it |
| Clarabel as a production default | 3 places **fixed** (fixes 4–6); the rest are qualified (FE-17, OPEN-OWN-17, scratch or admission) or are facts about Clarabel (QDLDL default [U]; no warm basis) |
| Leftovers (`MissingReason`, `LicenceObligations`, `ForecastSlot`, "scored as missing", conduit C1–C5, bare G-M4-CALIB) | 1 conduit and 1 CALIB **fixed** (fixes 10–11); the other names survive only in drafter notes or as the §66.7 alias |

Fixes made in the global pass:

1. **10 §51 source table:** "PublicObserved, Reported" → `ReportedDisclosure` on 2 rows (FE-23).
2. **09 §41.5 ProductMarketer row:** DC-BLEND and HA-COA-RELEASE belong to the Scheduler (§35.2), so the row now
   lists DC-SPOT and DC-HEDGE.
3. **XI bare G-SP-03:** the WP-M0-09 gate list, the BD-094 and BD-153 titles, the §70.4 spike paragraph and the
   notes item 10 now name G-SP-03a and G-SP-03b.
4. **XI Spike B (BD-096 and §70.4):** previously "365 Clarabel solves". It now runs 365 solves on each candidate
   cold backend (`fsci-opt`, `fmine-lp`; Clarabel 0.11.1 in scratch only), and BET-06 is judged on the best
   admitted backend (§66.3), matching Part 0 §2 and BET-06.
5. **XI BD-249 (G-M3-SIMPLEX trigger):** "over cold Clarabel" → "over the admitted cold backend". A comparison
   against unadmitted Clarabel may run in scratch, but never as the gate.
6. **03 §15.4 step 6 (REM completion):** Newton on the dual is the default; Clarabel's exponential cone is used only
   once OPEN-OWN-17 admits it (FE-17).
7. **06 §27.11 OPEN-TIE-01 row:** the default column still described the pre-ruling behaviour at `7ccdef62`. It now
   records the FD-15 ruling (`a99a6eccb5`, lifted with provenance and an upstream-diff test, ADR-022) and marks the
   old default as retired.
8. **REV1:** 05 §20.8 and the XI §70 seats row, "R1 commercial classes" → "REV1 commercial classes".
9. **13 §66.9:** registered two gates that were minted in Part III but missing from the register:
   - **G-SP-ADMIT** (§13.5; A; per unit and class; the five-condition admission test; owner forl-unitops,
     forl-arena);
   - **G-CRUDE-01** (§15; M1; P; Layer-A synthetics reproduce ORC-05/06/07/11 with a basis-card digest; owner
     forl-assay).
10. **15 App. B, H-B4-D row:** "conduit C5" → CD5.
11. **XI WP-M4-03 gate list:** G-M4-CALIB → G-M4-CALIB-MECH and G-M4-CALIB-CLAIM.

## Generator, checker and assembler output

```text
$ cd planning/plan_parts && python3 gen_partXI/gen.py 14_partXI.md
beads 289 edges 673 wps 47 chain 44 roots 17

$ python3 check_beads.py          # exit 0
beads 289 edges 673 by_phase {'WK0': 40, 'M0': 67, 'M1': 111, 'M2': 26, 'M2′': 6, 'M3': 17, 'M4': 10, 'M5': 6, 'M6': 6}
dups [] unknown_deps [] cycles 0 weak_acceptance []
deps_on_later_phase 0 []

$ python3 assemble.py             # exit 0
01_part0_partI.md: 735 lines, 1 notes block(s)
02_partII.md: 1089 lines, 1 notes block(s)
03_partIII_a.md: 1169 lines, 1 notes block(s)
04_partIII_b.md: 1083 lines, 1 notes block(s)
05_partIII_c.md: 1234 lines, 1 notes block(s)
06_partIII_d.md: 1129 lines, 1 notes block(s)
07_partIV.md: 1382 lines, 1 notes block(s)
08_partV.md: 1539 lines, 1 notes block(s)
09_partVI.md: 1405 lines, 1 notes block(s)
10_partVII_appI.md: 1968 lines, 1 notes block(s)
11_partVIII.md: 613 lines, 1 notes block(s)
12_partIX.md: 1421 lines, 1 notes block(s)
13_partX.md: 1084 lines, 1 notes block(s)
14_partXI.md: 1350 lines, 1 notes block(s)
15_appendices.md: 1231 lines, 1 notes block(s)
appendix I: moved (373 lines) before Appendix J
renames: Docket→Gazette on 0 lines (10 lines kept for review); RightsSet→RightsLabel ×0
sections found 72; missing []; duplicates []; out-of-order []
appendices ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L']; missing []
parts ['# PART 0', '# PART I', '# PART II', '# PART III', '# PART IV', '# PART V', '# PART VI', '# PART VII', '# PART VIII', '# PART IX', '# PART X', '# PART XI']
total lines 18446, bytes 1728591
wrote /Users/jemanuel/projects/franken_oil_refining/COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md and /Users/jemanuel/projects/franken_oil_refining/planning/plan_parts/INTEGRATION_NOTES.md
```

Part XI moved from 288 beads, 681 edges and 7 roots (cod_1) to 289 beads, 673 edges and 17 roots. The ten WK0
capture beads became roots under FU-20, which explains the jump in roots, and BD-289 was added.

## Lead questions

1. **Same-tick loser code.** I used 702 subcase `same_tick_conflict` (exit 2, with the payload naming the winning
   MoveId), not a dedicated code. Should conflicts get their own code, for example in the 7xx Gym family?
2. **`RightsLabel` methods.** The forl-types struct carries only a catalogue-free `union`. The obligation-aware
   `derive` and `publishable_public` are forl-src's `RightsOps` extension trait, because Rust keeps inherent impls in
   the defining crate. Is that split acceptable?
3. **BD-289.** I minted this ingestion bead for FU-20. It depends on BD-002 and BD-003..BD-012, and BD-013 depends on
   it. Please confirm the id and scope.
4. **M1 seats.** 05 §22.8 and 09 §46.2 now follow Part V §39.2: Hse (RVO) is an active Planning seat at M1, and the
   Controller is reference-cast on the C0 ledger. Please confirm.
5. **New §66.9 rows.** The kind letters and owner crates for G-SP-ADMIT (A; forl-unitops, forl-arena) and G-CRUDE-01
   (P; forl-assay) are my inference from Part III. Please confirm them.
6. **GRD-CONDUCT-01 kind.** I kept I (integrity), where G3 proposed K; the owner follows the lead ruling.
