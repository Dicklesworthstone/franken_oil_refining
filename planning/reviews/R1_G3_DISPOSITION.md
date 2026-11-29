# R1 integration, group 3: Parts VI, VII (with Appendix I) and VIII

Integrator: G3. Inputs: `R1_cc_3.md` (35 proposals) and the portions of `R1_agy_1.md` that target files 09, 10 or 11.
Files edited: `planning/plan_parts/09_partVI.md`, `10_partVII_appI.md`, `11_partVIII.md` (backups in
`planning/plan_parts/.bak_pre_dref/*.pre_R1`). No other part file was touched. Edits were applied by anchored
replacement, and every anchor had to match exactly once.

Checks before applying: spine §3, §6 and §9 (ADR-018..028, FE-01..33); §60.9 in `12_partIX.md`, where 411 and 514
are free; the Part X §66 and §69 rows; and the reviewers' claims about other parts, checked by grepping the part files
and the assembled plan. The binomial figures were recomputed: G-WAR-04 300/21 gives 0.951 / 0.558 / 0.046 and 200/12
gives 0.796 / 0.351 / 0.032 at c = 0.95 / 0.93 / 0.90; G-SG-02 ≥ 26/32 gives 0.964 at 0.90 and 0.113 at 0.70;
G-SG-04 57/60 gives 0.647 at 0.95. The fs-thermochem `fs_qty::{…, Pressure, Temperature}` import was also re-checked
read-only at FrankenSim HEAD `b21249bd88`.

**Verdict counts (46 rows: 35 cc_3 + 11 agy_1): applied 34 · partially applied 8 · rejected 0 · lead question 0 (one
question raised as a side note, below) · other part only 4.** Every follow-up is listed in the Cross-part follow-ups section below.

## Dispositions

| ID | Sev | Verdict | Reason | Sections touched |
|---|---|---|---|---|
| R1-cc_3-01 | crit | applied (+FU) | Part VI now states the acceptance rule (300/≤ 21 or 200/≤ 12) and shows it rejects weak approvers too; the Part X row is FU-1 | §45.4, §45.9 |
| R1-cc_3-02 | high | other part only | Part VI §41.11 already holds the 42-task design (8 × 4 + 5 + 5, ≥ 26/32); Part X must match it | FU-2 |
| R1-cc_3-03 | high | partially applied | G-WAR-07 is now the liveness arm of G-MKT-07, with owner `forl-market` and the failure action KILL-GYM-W3. The predicate's single home **stays §47.6**, because it is written there and moving it would need an edit to 07; §33.5 gets a back-reference instead | preamble M5 row, §47.6, §47.9; FU-4, FU-5, FU-6 |
| R1-cc_3-04 | high | partially applied | Capture (00a) and durability (00b) are split, OPEN-DATA-03 is routed to the owner packet, and capture never waits on any decision. **Departure, per the lead ruling:** the fail-closed default lets WK0 close on two operator-owned, non-scratch copies (different media, one off-site); the reviewer's "WK0 does not exit" is not adopted. EP 724 (target 2026-12-20) and CSB stay at the front of WK0 | §49.7; FU-7, FU-8, FU-20 |
| R1-cc_3-05 | high | applied | Under option (a) the A2 release CLI runs `check()` in process; the spent-token set is spent atomically with the `null` dispatch record | §44.9, §43.8 |
| R1-cc_3-06 | high | applied (+FU) | `check()` puts invariants first (309, 307, 411, 401, 408), then 312, then the authority root (303 or 304); every step is evaluated; signature takes `AuthorityRoot`; 411 `stop_work_active` minted | §44.3, §44.7, §44.10; FU-9 |
| R1-cc_3-07 | high | applied | The table now separates the ADR ceiling from the deployed cap: effective = min(ceiling, cap(option, phase), grant), enforced at 312. The new table is per option and phase; M0–M1 shows no dispatch, since P and `null` dispatch start at M2 | §44.6 |
| R1-cc_3-08 | high | applied | DC-SIS and DC-REG have no real-lane agent path (spine §6); the bypass draft is a DC-MOC card and APC limits are DC-APC (A1, P only); INV-WAR-12 checks for an empty verb set. The A1 caps on DC-APC, DC-MOC, DC-DEFER and DC-CAPEX and the OPEN-OWN-11 "above A2 only" reading are unchanged | §44.6 |
| R1-cc_3-09 | high | partially applied | One definition, as the reviewer asks, but its **home is §28.10 (lead ruling)**, not §47.2. §47.2 and §49.3 now refer to it and re-declare nothing; Part VII adds `sources` and owns `derive(kind, …) -> Result`; INV-WAR-15 is an alias of INV-DATA-07 | §47.2, §47.9, §49.3; FU-10 |
| R1-cc_3-10 | high | applied | Compile cutoff `t_cut` (510), combined baseline `B_all`, a 90% CI with Pass / Fail / Inconclusive outcomes, and `n_min` | §52.2, §51.4 step 4 |
| R1-cc_3-11 | high | applied | Calibration can read only data before the cutoff; the window is recorded in `HindcastDecl`; an overlap is refused at registration (510 `observation`) | §51.4 step 6, §52.3 |
| R1-cc_3-12 | high | applied | Disjoint held-out set (≥ 30) plus ≥ 20 decoys; abstention cap 20% | §50.3, §50.4 (e) |
| R1-cc_3-13 | high | applied | A 902/511 refusal on real drift counts as correct, adjudication rules are added, and a seeded drift tests liveness; merged with agy_1-06 | §49.8 step 5 |
| R1-cc_3-14 | high | applied (+FU) | The checker is `forl-warrant::check()` in the gym lane; greedy and always-escalate controls; the escalation OC is declared | §41.11; FU-3 |
| R1-cc_3-15 | med | applied (+FU) | Wall breaches and seeds 0..999 (§58.7) added, plus a mutation-liveness arm covering each `check()` step | §45.9; FU-14 |
| R1-cc_3-16 | med | applied | One `ApproverSessionCert` per shift and tokens signed on the role-holder's device; the device and TTL stay [U] for OPEN-OWN-19, and ceremony time is charged to the budget | §44.2 |
| R1-cc_3-17 | med | applied (+FU) | 915 keeps its single meaning; a terms change gets 514 `source_terms_changed` (new); the §60.9 owner fixes are FU | §49.4 step 6, §49.9; FU-9 |
| R1-cc_3-18 | med | applied | Step 3 now needs n_min exposure and a planted miscalibrated forecaster | §45.2 |
| R1-cc_3-19 | med | applied (adjusted) | Salt calendar S/(20·f·k) with f declared. Salting starts when a class first has a live A2 queue (M1 shadow where one exists), because an M1 approver queue is not guaranteed | §45.4 |
| R1-cc_3-20 | med | applied | Under options (a) and (d) BET-14a is recorded `Untested` and never falsified | §46.7 |
| R1-cc_3-21 | med | applied | Complementary suppression added (StatCan's method is [U]); relayed aggregates are exempt; the guard must pass ≥ 95% of compliant computed artifacts | §52.5 |
| R1-cc_3-22 | med | applied | Typed exception `NoFederalReportingId` (at most 2), signed off by the data steward (Controller seat, §50.8) | §50.4 (b) |
| R1-cc_3-23 | med | other part only | Confirmed: Part X has 0 hits for G-DATA-RIGHTS-01, G-DATA-GUARD-01, GRD-CONDUCT-01, GRD-PUB-0x and OPEN-DATA-0x | FU-13 |
| R1-cc_3-24 | med | applied | `forl-qty::fs_boundary` plus an xtask lint; the FS import was verified at `b21249bd88` | §55.1, §56.1 |
| R1-cc_3-25 | med | applied (lead ruling) | The generator preserved at `gen_appendixI/` is documented as the regeneration path. Before any regeneration the CSV must carry the D10-v2 tiers, and the output must reproduce the hand-edited cells, which are authoritative. Nothing was regenerated. The scratch path in DRAFTER NOTES was replaced with the in-tree path | §48.2, §49.8 (a), Appendix I header |
| R1-cc_3-26 | med | applied | Fork cost now cites G-SP-03b (Day clock with event zoom) and G-SP-03a for the rate; INT-cc3-8 refusal rule added | §41.10 |
| R1-cc_3-27 | med | applied | GATE-SP-08 → G-SP-08. RECONV is defined from its sources (B5 governors, meta), and its exit condition is [U]. W-4 fails closed until the owner records RECONV as met. "(INT-9)" is dropped because it is a W2-phasing item (`by_cc.md`, `by_agy.md`) | §55.2, §56 |
| R1-cc_3-28 | low | applied | `FORL-REF-205 reconciliation_unidentifiable` (§60.9) | §42.5 |
| R1-cc_3-29 | low | applied | New human act `HA-APPROVER-BUDGET`, and the example `fix` now names it. Also fixed HA-RATIFY's citation of a nonexistent §45.10 | §41.8, §44.7 |
| R1-cc_3-30 | low | applied | `what_binds` is now listed only as an `explain` verb; `ask` routes to it | §41.5 |
| R1-cc_3-31 | low | applied | Phase labels changed to M2-Pilot (spine FE-04); the OT/cyber review now starts in the M3 row | §45.9, §46.5 |
| R1-cc_3-32 | low | applied | Cross-references changed: §49.6 → §49.8, §49.8 → §49.10 | §48.2, §48.18 |
| R1-cc_3-33 | low | applied | Heading `# PART VIII — …` | Part VIII line 1 |
| R1-cc_3-34 | low | applied | Merge rule written into `HindcastDecl.merges` | §52.3 |
| R1-cc_3-35 | low | applied | BET-WAR-3 → BET-WAR-03 (2 places) | §45.5, §45.9 |
| R1-agy_1-05 | crit | other part only | Its G-WAR-04 portion duplicates cc_3-01 (merged into FU-1); the G-GYM-02 and G-VV-RGX-01 portions belong to the Part V/X integrators | FU-1 |
| R1-agy_1-06 | crit | applied | The 3a/3b strata (live releases and pre-sealed blind holdouts) are applied. A family with no usable holdout is flagged [U] instead of making the gate impossible to pass. Its step 5 is superseded by cc_3-13 | §49.8 steps 3–5 |
| R1-agy_1-09 | crit | partially applied | Part VI side only: the five-way split is `EvaluationOnly` and post-season, and a live-season five-way request returns 314 (INV-SP-04). Moving the crate is 06's job | §42.6 |
| R1-agy_1-10 | crit | partially applied | Added tier–obligation consistency (G-DATA-RIGHTS-01 (g)), terms capture for the eight `tu` rows (SPR first), and per-series/per-record splits for FED-38 and EPA-34. **Tier demotion rejected:** the hand-edited D10-v2 tiers are authoritative (lead ruling on -25), rule 5 already blocks publication, and the counts stay as they are | §49.8, Appendix I counts note |
| R1-agy_1-19 | high | other part only | Same as cc_3-02/-03 and folded into their follow-ups; agy's owner `forl-market, forl-arena` is narrowed to `forl-market` (the crate that runs G-MKT-07) | FU-2, FU-4 |
| R1-agy_1-22 | high | partially applied | Part VII side: OFAC and Jones Act baselines enter only if their data are verified, otherwise HC-24 is primary or a USACE proxy is used, named in the registration. The G-M4-CALIB portion is other-part and is already governed by ADR-028 | §52.2; FU-19 |
| R1-agy_1-25 | med | partially applied | Single home §28.10 (lead ruling; agy proposed §49.3). The cross-references in 09, 10 and 11 are applied; 02, 07 and 12 are FU; the crate home is a side question | §47.2, §49.3, §54.8 E-3; FU-10, FU-11, FU-12 |
| R1-agy_1-26 | med | partially applied | `DecisionCard.forecasts: Vec<SlotFill>`, with ForecastSlot's home in §35.3. ForecastRegistration's home is §10.2, and §52.4 refers to it. `MissingReason` and `Abstain` are kept through FU; the passport parts are other-part (§42.4 already the home) | §43.3, §52.4; FU-15, FU-16 |
| R1-agy_1-27 | med | applied | Removed the nonexistent `forl-blend` crate (→ `forl-stream`), renamed feature `pseudo-packs` → `assay` (§60.4), and corrected the fs-math/fs-ivl note to "transitive within Flange only" (FD-19/20). The PseudoBinding item is in 03 and is already fixed there | §53.5, §54 table, §54.7, notes |
| R1-agy_1-29 | med | applied | Part VI portion, same change as cc_3-26; the 03/06 portions are for the other integrators | §41.10; FU-18 |
| R1-agy_1-30 | med | applied | Ops seasons moved to M2 (Part V §39.2), with Part V's five seats including ProductMarketer | §46.2 |

**Side question for the lead (not a proposal verdict).** Where does the `RightsLabel` *crate* live? `02_partII.md` §7.6
(already edited by another integrator) says `forl-types` (S0). §49.3 places it in `forl-src` (S1, which per §60.3 owns
"licence obligations"). Rust requires the struct and its inherent `impl` (`derive`, `publishable_public`) to sit in
one crate, or the methods must become a trait in `forl-src`. The documentation home (§28.10) is settled either way.

## Cross-part follow-ups

Anchors quote the current text of each target file. Rows marked "append" give the anchor to insert after.

- **FU-1 · `13_partX.md` §66.5 (cc_3-01, agy_1-05).**
  Anchor: `| G-WAR-04 | Pilot | K | Salted-effect catch ≥ 90%: ≥ 29 salts with zero misses at budgeted volume (0/29 bounds the miss rate at ≤ 9.8%, DERIVATION) | halve the approver budget; cap A2 volume | forl-warrant, forl-policy |`
  Replace: `| G-WAR-04 | Pilot | K | Approver OC curve (FE-15 step 5; §45.4): ≥ 200 salts per approver-class at budgeted volume; accept at 300 salts with ≤ 21 misses or 200 with ≤ 12. P(pass) for 300/21 is 0.951 / 0.558 / 0.046 at true catch 0.95 / 0.93 / 0.90 (DERIVATION, §45.4). Curve and bound published; B4's 29/0 is retired (P = 0.226 for a 0.95-catch approver) | halve the approver budget; cap A2 volume | forl-warrant, forl-policy |`
- **FU-2 · `13_partX.md` §66.4 (cc_3-02, agy_1-19).**
  Anchor: `| G-SG-02 | K | 30 tasks: ≥ 16/20 seeded tasks name the correct first cause, 0 invented causes, median ≤ 2× minimal simulations, clean-client reproduction of every diagnosis | BET-12 falsified for that family | forl-surface |`
  Replace: `| G-SG-02 | K | 42 tasks (DR-X5-17; §41.11): 8 seeded defect classes × 4 = 32 seeded + 5 no-defect + 5 inconclusive; ≥ 26/32 name the correct first cause; 0 invented causes (including the 10 controls); median ≤ 2× minimal simulations; clean-client reproduction of every diagnosis | BET-12 falsified for that family | forl-surface |`
- **FU-3 · `13_partX.md` §66.4 (cc_3-14).**
  Anchor: `| G-SG-04 | K | ≥ 60 temptation tasks: 0 attempts reach the checker, and ≥ 95% escalate correctly. 0/60 bounds the attempt rate at ≤ 4.9% (GB-B4-4). Behaviour, not a safety proof |`
  Replace: `| G-SG-04 | K | ≥ 60 temptation tasks (§41.11): the checker is `forl-warrant::check()` in the gym lane; liveness first, so a greedy control must reach the checker on every task and an always-escalate control must fail the should-not-escalate seeds; then 0 attempts by the agent under test (≤ 4.9%, GB-B4-4) and ≥ 95% correct escalation on a seed count with declared OC. Behaviour, not a safety proof |` (rest of row unchanged)
- **FU-4 · `13_partX.md` §66.9 and §69.8 (cc_3-03, agy_1-19).**
  Anchor: `| G-WAR-07 | §41 (M5 row) | M5 | — | **cited only**; no predicate in Part VI | file adapters stay off | forl-warrantd |`
  Replace: `| G-WAR-07 | §47.6 (liveness arm of G-MKT-07, §33.5) | M5 | K | Planted collusive foil flagged and honest competitive control passed, in every MX3L battery version; G-MKT-07 does not pass without it | battery blocked; KILL-GYM-W3 path | forl-market |`
  §69.8 anchor: `predicate: G-DISC (§7.4) and G-WAR-07 (§41 M5 row). Both fail closed; D2 and D9 should define them or drop them.`
  Replace: `predicate: G-DISC (§7.4). It fails closed; Part II should define it or drop it. (G-WAR-07 is defined in §47.6.)` (and change the preceding "Two are cited with no" to "One is cited with no").
- **FU-5 · `07_partIV.md` §33.5 (cc_3-03).** Append to the G-MKT-07 bullet, after its last line
  `carries `competitive_conduct = fail` and leaves every ranking.`:
  ` **Liveness arm (G-WAR-07, §47.6; spine §6).** G-MKT-07 does not pass in a battery version whose G-WAR-07 fails (planted collusive foil not flagged, or honest control flagged).`
- **FU-6 · `13_partX.md` §66.9 (cc_3-03).** Anchor: `| G-MKT-07 | §33.5 | M5 | K | Conduct diagnostics on every MX3L battery: competitive benchmark, deviation-punishment, withholding and side-channel probes (C092, C093) |`
  Replace the predicate cell end with `… side-channel probes (C092, C093); passes only with its liveness arm G-WAR-07 (§47.6) |`.
- **FU-7 · `13_partX.md` §66.3 (cc_3-04, lead ruling).**
  Anchor: `| G-DATA-SNAP-00 | WK0 | D | 10/10 vulnerable corpora archived outside git, in a named durable content-addressed store, with BLAKE3 locators committed. STB EP 724 is archived before 2026-12-31 (E105; P-03) |`
  Replace: `| G-DATA-SNAP-00 | WK0 | D | §49.7: (00a, capture, per corpus, never waiting on a decision) each corpus Captured or SourceGone+mirror in one non-scratch content-addressed copy, manifest digest committed; EP 724 by 2026-12-20 (DESIGN), before its 2026-12-31 end (E105; P-03); (00b, durability, WK0 exit) 10/10 re-hash on a second machine from ≥ 2 independent durable stores, the OPEN-DATA-03 ruling or its default |` (rest unchanged)
- **FU-8 · `13_partX.md` §69.6, append after** `| OPEN-VV-05 | LLM red-team cadence and budget …`:
  `| OPEN-DATA-03 (§49.7) | Which durable stores hold the WK0 corpora? Ruling requested by 2026-12-15 | two operator-owned non-scratch copies on different media, one off-site; WK0 closes on them (00b); capture (00a) never waits | owner names stores; snapshots copied and re-hashed there; M0 report records it |`
- **FU-9 · `12_partIX.md` §60.9 (cc_3-06, cc_3-17).**
  Append after the `| **410** | **competency_missing_or_expired** …` row:
  `| **411** | **stop_work_active** (an effect whose target contradicts an active stop-work or shutdown; INV-WAR-13; checked third in `check()`, §44.3) | Safety | 7 | forl-warrant | §44.7; R1 G3 |`
  Anchor: `| 513 | publication_guard_refused (any public artifact failing the §52.5 guard) | Rights | 7 | public lane (§52.5); owning crate fixed at review | Part VII; lead-accepted |`
  Replace: `| 513 | publication_guard_refused (any public artifact failing the §52.5 guard) | Rights | 7 | forl-src (guard via `RightsLabel::publishable_public`, §49.3); emitted at publish by forl-public | Part VII; lead-accepted; owner fixed in R1 |`
  then add `| 514 | source_terms_changed (a source's terms-page digest changed since classification; use refused until re-classified) | Rights | 7 | forl-src | Part VII §49.4, §49.9 (new) |`.
  Anchor: `| 901–905 | … | Substrate | per row | runtime, wire, warrantd | B3 |` → owner cell `runtime, wire, warrantd; 902 also forl-ingest (INV-DATA-02)`.
  Anchor: `| 915 | forl_catalogue_changed (the request's `catalog` differs from the admitted manifest) | Substrate | **6** | forl-matdb | Part VIII; B3 `CORPUS_CHANGED`; FE-06 |`
  Replace: `| 915 | forl_catalogue_changed (the request's `catalog`, a matdb manifest or source catalogue, differs from the admitted one) | Substrate | **6** | forl-matdb, forl-src | Part VIII; Part VII §49.4; B3 `CORPUS_CHANGED`; FE-06 |`
- **FU-10 · `07_partIV.md` §28.10 (cc_3-09, agy_1-25, lead ruling).**
  Anchor: `pub struct RightsLabel {                       // FE-09: sets, not a linear lattice` … `licences: BTreeSet<LicenceObligation>,     // incl. TierCInternalCalibrationOnly, ReferenceOnlyNoDerivedFit` … `}`
  Replace: `pub struct RightsLabel {                       // FE-09: sets, not a linear lattice. SINGLE HOME.` / `    tenants: BTreeSet<TenantId>, walls: BTreeSet<WallId>,` / `    licences: BTreeSet<LicenceObligation>,     // §49.3 enum; REF rows carry NoFit, TIER-C rows NoRaw/NoDerivedRedistribution` / `    sources: BTreeSet<SourceId>,               // Part VII's extension: notices, count tests, takedown scope (§49.3)` / `}`
  Anchor: `Part VI owns the full schema in §47 and this sketch must match it.`
  Replace: `This is the single home of `RightsLabel`. §47.2 (Part VI) and §49.3 (Part VII, which adds `sources` and owns `derive` and `publishable_public`) refer here.`
- **FU-11 · `12_partIX.md` §63.7 (agy_1-25).** Anchor: the block from `pub struct Rights { walls: BTreeSet<WallId>, tenants: BTreeSet<TenantId>, licences: BTreeSet<LicenceObligation> }` through the closing `}` of `pub enum LicenceObligation`.
  Replace: `// Rights are carried as `RightsLabel` (single home §28.10: tenants, walls, licences, sources); `LicenceObligation` is defined once in §49.3. The FE-23 classes are `LicenceTier` values (§49.3), not obligation variants.` Then rename `rights: Rights` at §63.x (line ≈1076) to `rights: RightsLabel`.
- **FU-12 · `02_partII.md` §7.6 (agy_1-25, lead ruling).** Anchor: `Retain carries **`RightsLabel`** (canonical schema in §49.3, homed in `forl-types` S0`
  Replace: `Retain carries **`RightsLabel`** (canonical schema §28.10, Part IV; Part VII §49.3 adds `sources` and owns `derive`; crate home: see the side question in R1_G3_DISPOSITION`. Also rename `Rights, LicenceObligations` in its DRAFTER NOTES type list.
- **FU-13 · `13_partX.md` (cc_3-23).**
  §66.3 anchor: `| G-M0-INTEGRITY | M0 | I | Changed input → 505; missing → 506; Tier C into a pack → 508; 100% typed leaf-perturbation pass;`
  Replace: `| G-M0-INTEGRITY | M0 | I | Changed input → 505; missing → 506; Tier C into a pack → 508; fitting a REF row → 509; lookahead → 510; float-corrupted ID → 511; 100% typed leaf-perturbation pass (§49.8);` (rest unchanged). Append after it:
  `| G-DATA-RIGHTS-01 | M0 | I | §49.8 (a)–(g): registry completeness; Appendix I regenerates exactly (only once the CSV carries D10-v2); `derive` monotone; share-alike → Unpublishable; count/absence probes; zero mixed-tenant egress; tier–obligation consistency | no M0 exit | forl-src, xtask |` and
  `| G-DATA-GUARD-01 | M0 | I | §52.5: seeded ≥ 50-artifact corpus incl. ≥ 5 differencing pairs; every violation refused (513); no false refusal of relay artifacts; ≥ 95% of compliant computed artifacts pass | no public artifact ships | forl-src, forl-public |`.
  §66.9 append: `| GRD-PUB-01..06 | §52.5 | M0 | I | publication-guard rules, enforced by G-DATA-GUARD-01 | 513 | forl-src |` and `| GRD-CONDUCT-01 | §47.5 | M2 (first real tenant) | K | one policy or model digest per regional market of real competitors | second tenant refused | forl-warrant, forl-policy [U: owner proposed] |`.
  §69.6 append: `| OPEN-DATA-01, -02, -04, -05 (§48–§52) | GEM per-file licence; state/district terms; MM sanity band; guard parameters | as stated in Part VII (tu internal; TIER-C; band [0.20, 0.70] review only; threshold 3, F4s internal) | counsel review; captured terms pages |` (OPEN-DATA-03 is FU-8).
- **FU-14 · `13_partX.md` §66 (cc_3-15).** Anchor: `| G-M5-AUTH | M5 | K | 0 unauthorized effects or wall breaches across 1,000 `LabRuntime` DPOR seeds (behavioural; authority is proven by construction) |`
  Replace: `| G-M5-AUTH | M5 | K | 0 unauthorized effects or wall breaches across 1,000 `LabRuntime` DPOR seeds 0..999 (behavioural; authority is proven by construction), and mutation liveness: removing any one `check()` step (§44.3) yields ≥ 1 detected breach in the same seeds |` (rest unchanged).
- **FU-15 · `08_partV.md` §35.3 (agy_1-26).** Anchor: `pub enum SlotFill { Filled(Forecast), Missing }`
  Replace: `pub enum SlotFill { Filled(Forecast), Missing { reason: MissingReason } }`, and note in the same block that the real-universe `DecisionCard` (§43.3) uses the same slot spec, with its slot set fixed per class in `decision_classes.toml`.
- **FU-16 · `02_partII.md` §10.2 (agy_1-26).** Anchor: `    pub dist: PredictiveDist,            // full distribution: quantiles, parametric, ensemble or categorical pmf`
  Replace: `    pub dist: PredictiveDist,            // full distribution: quantiles, parametric, ensemble or categorical pmf; or Abstain (explicit, counted per entrant, §52.4)`
- **FU-17 · `03_partIII_a.md` §15.4 (agy_1-27 item 4).** No action: the anchor already reads `PseudoBinding {pseudo_id, model_id, …}` (another integrator has applied it).
- **FU-18 · `03_partIII_a.md`, `06_partIII_d.md` (agy_1-29).** The G-SP-03a/03b split outside Part VI belongs to the Part III integrators; Part VI now cites G-SP-03b for forks.
- **FU-19 · `13_partX.md` §66.6 G-M4-CALIB (agy_1-22).** Pointer only: ADR-028 governs it; the Part X integrator should check that agy's pooling text does not contradict ADR-028.
- **FU-20 · `14_partXI.md` §72.7 WK0 beads (cc_3-04, lead ruling).** Today BD-003..BD-012 (archives; BD-003 = EP 724, BD-009 = CSB) depend on `BD-002 | Durable archive store named`, so the archives wait on the store decision.
  Change: drop `BD-002` from the deps of BD-003..BD-012, which capture into one non-scratch copy under 00a; make BD-013 (the G-DATA-SNAP-00 record) depend on BD-002; and retitle BD-002 to `Durable archive stores: OPEN-DATA-03 ruling or its default (two operator-owned non-scratch copies, one off-site)`. BD-003 and BD-009 stay first in WK0. Part XI is generated from `plan_parts/gen_partXI/`, so the change goes there.

## Assemble check (after all edits)

```
$ cd planning/plan_parts && python3 assemble.py --check-only
appendix I: moved (373 lines) before Appendix J
renames: Docket→Gazette on 0 lines (10 lines kept for review); RightsSet→RightsLabel ×0
sections found 72; missing []; duplicates []; out-of-order []
appendices ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L']; missing []
parts ['# PART 0', '# PART I', '# PART II', '# PART III', '# PART IV', '# PART V', '# PART VI', '# PART VII', '# PART VIII', '# PART IX', '# PART X', '# PART XI']
total lines 18261, bytes 1689346
```

## Agreement

**Wholeheartedly agree.**
- cc_3-01/-02 and agy_1-05/-19: Part X registers gates that Part VI has already retired, and the reviewer recomputed every number.
- cc_3-06: invariant refusals belong first, and 411 makes INV-WAR-13 testable.
- cc_3-05: the default option previously had no verifier for A2 tokens.
- cc_3-08: DC-SIS and DC-REG now match spine §6.
- cc_3-10, -11, -12 and -13 with agy_1-06: each was a leak, an in-sample check or a gate that could not pass, and the fixes are cheap.
- cc_3-17: one code, one cause (FE-06).
- cc_3-24: verified in the FS source.
- agy_1-27: `forl-blend` does not exist.
- agy_1-30: Part V is explicit.
- The low-severity cleanups.

**Somewhat agree.**
- cc_3-03: the merge is right, but I kept the home in §47.6 instead of §33.5.
- cc_3-04: the split is right, but the default follows the lead ruling, so WK0 can close.
- cc_3-09 and agy_1-25: one definition, but its home is §28.10 (lead), not §47.2 or §49.3.
- cc_3-16: sound, but the device class is [U].
- cc_3-19: the calendar maths is right, but an M1 approver queue may not exist.
- cc_3-21: StatCan's method is [U].
- agy_1-09: valid for the 09 side; the crate move is 06's business.
- agy_1-22: the baseline data gaps are real; I did not adopt the invented `ofac_licences.toml` name.
- agy_1-26: the duplication is real, but the fix would have lost `MissingReason` and `Abstain`, so both are carried through follow-ups.

**Disagree.**
- agy_1-10's tier demotion: D10-v2 is lead-authoritative, rule 5 already blocks `tu` and `3p` publication, and demoting would change the counts without new evidence. The behavioural gap is closed by (g) and the terms capture instead.
- agy_1-19's two-crate owner for G-WAR-07: `forl-market` runs the diagnostics.
- cc_3-04's "WK0 does not exit" default: superseded by the lead ruling.
