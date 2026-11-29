# R4-G1 disposition: Parts 0, I, II and VIII

Integrator R4-G1 (Claude). Files edited: `planning/plan_parts/01_part0_partI.md`, `02_partII.md`, `11_partVIII.md`.
No other plan file, no spine and no generator was touched. Inputs: all 23 proposals of `R4_cod_1.md`; the 01/02/11
portions of `R4_agy_1.md` and `R4_cc_J.md`; lead rulings 1, 3, 5, 6, 7, 8 and 9 of `INTEGRATOR_BRIEF_R4.md`.
FS facts were re-read at `frankensim@819d36bd96` with `git show`. Other parts were checked by grep only.

## 1. Ruling 1: the ADR register (§0.8)

- `## 0.8 Architecture decision register` sits in 01 after the §0.7 table and before `# PART I`. It runs 196 lines,
  from 01:259 to 01:454: an intro paragraph, then 28 entries in two groups (R1 ADR-001..017 and lead ADR-018..028).
  Each entry gives the decision, why, what was rejected, status and where it applies.
- Sources: the R1 table (`R1_unified_crate_map_and_schema.md` lines 17–33) with R1 §1.1, §1.5 (INV-OWN-01..10),
  §2, §3.3, §3.4 and §7; spine §6 and §9 (FE-01..33); and plan text located by grep. No reason was inferred.
- **Reasons:**
  - 20 ADRs carry a fully recorded reason: 001, 002, 004–008, 010, 013, 016, 017, 019–023 and 025–028.
  - 2 carry a recorded part plus an explicit [U] remainder:
    - ADR-009: ownership rules INV-OWN-01/10 are recorded; the reason for the name is [U];
    - ADR-024: B1's `Tick` meant seconds; any further reason is [U].
  - 6 have a *Why* that reads "reason not recorded in the source [U]": 003, 011, 012, 014, 015 and 018. Where it
    helps, each gives its basis or the rule it serves.
  - The *Rejected* cell is also [U] for ADR-011, 012 and 017.
- **Statuses** name their amendments:
  - FE-02: ADR-002, 010;
  - FE-06: 005, 007;
  - FE-07: 016;
  - FE-12: 001, 015;
  - FE-30: 004;
  - FD-15: 011;
  - FE-17: 012;
  - FE-24: 013;
  - ADR-024: 003;
  - ADR-027: 015;
  - R3-cc_A-03: 009;
  - R4 lead rulings 3 and 9: 010.
- **Cross-repository form** is `<repo>:ADR-nnn` (R1 §0). The next number is ADR-029. R1's reserved ADR-101..105 and
  ADR-201..208 are noted; the plan cites none of them.
- **Docket keep-pattern:** both lines that name "Docket" (ADR-027) match `DOCKET_KEEP`, so the rename count stays 0.
- **R1 pointers re-pointed in my files:**
  - 01: §0.1 item 5 (ADR-008); §0.2 item 1 (crate table → §60.3); the §0.3 intro (R1 §3 → ADR-006/007, §60.9);
    the §0.3 ADR row (single register, next id, `<repo>:ADR-nnn`); exit codes (ADR-005); §0.5 (ADR-015/027).
  - 02: the opening (§0.5; ADR-002 for layers); §9.2 (ADR-003); §9.6 (R1 §2 → ADR-010 with rulings 3/9);
    §11 refusals row (ADR-005, §0.8).
  - 11: the ADR-022 rule line; §54.2 pack prefix (ADR-001).
  - R1 §4.x schema pointers stay; they cite schema text, not ADR content.
- The other parts' pointers are follow-ups F1–F14, F17 and F18 (§4).

## 2. Disposition rows

### R4_cod_1 (23 proposals: 13 accepted, 10 adapted, 0 rejected outright)

| Id | Sev. | Verdict | Reason | Sections |
|---|---|---|---|---|
| cod-01 | High | Accept | A self-assigned `recorded` cannot prove lead class. The proven commit time is the later of the ledger time and each receipt's latest possible issuance time (token time plus stated accuracy), or the season-log position in the gym (C030). The class is frozen at admission. The planted one-late-receipt fixture is added to PO-RET-04 and to the local G-M0-FORECAST row | 02 §10.2 `lead`, §10.10 INV-RET-06, PO-RET-04, G-M0-FORECAST |
| cod-02 | High | Accept | Under the leaderboard rule, an all-abstain entrant could inherit the baseline's calibration. Author calibration now counts only the author's own fills, with stratum counts, a frozen fill fraction and an author-resolution minimum. G-RET-04 gets both controls. `CalibRecord` gains `by_stratum`. The leaderboard denominator rule (DR-X3-13) is kept | 02 §10.4, §10.6 struct, §10.10 G-RET-04 |
| cod-03 | High | Adapt | Verified: the post-hoc floor is improper (0.03991 truthful vs 0.02996 at p = 0). `PairwiseRace` needs a finite `LossSpan` and refuses out-of-span differences (fs-eproc `:164–174`, `:195–206`, `:229–238`). Adapted: `p_min` stays a per-family design choice but binds the *submission*; the binary log score is kept as an optional registered pmf score; spans are named (Brier 1; bounded log −ln p_min; CRPS needs a registered outcome support). An unqualified race keeps its scores | 02 §10.2 `rule`, §10.3 F5/F8, §10.5 |
| cod-04 | High | Adapt | Verified: the 18–21-of-24 band passes 0.80 coverage only 69.7% of the time, 0.65 coverage 20.8% and 0.90 coverage 42.8%. The interval rule is adopted. Recomputation adds a finding: a fixed-n 95% CP interval cannot fit inside [0.72, 0.88] below n = 105, and OC ≥ 0.9 at p = .80 needs n ≈ 350. The text therefore says 24 quarters is a minimum look, and the independent unit must be finer than the quarter or the claim stays open. ADR-028 is unchanged. Lead question LQ-4 | 02 §10.6 |
| cod-05 | High | Accept | Verified that FS's translated residual already includes −p·c (`peng_robinson.rs:138–146`; `residual_enthalpy_j_mol` uses `z_tr_minus_one`, `:1220–1225`). PH now sums the phases, never applies the shift twice, and converts mass units once. T-4 gets a two-phase known answer and a double-shift bad control | 11 §55.1 PH bullet; G-SUB-THERMO T-4 row |
| cod-06 | High | Accept | Verified: FS `live_digest` hashes length-framed (pack id, content hash, kind) under its own domain; FORL entries carry more fields. Parity now compares inventories and query answers, records both digests, and adds planted controls | 11 §54.8 digest rules, PK-7; §56 W-1 row |
| cod-07 | High | Adapt | Accepted the evidence binding. The adaptation uses the plan's existing FORL-side `ForlParamUncertainty` (§54.3; FS parameters carry none, UA-FORL-21) rather than a new "sidecar", and only existing codes (106; 203 = `property_uncertainty_unknown`, INV-FLG-10). FS `PropertyUsageReceipt` digests are kept where FS emits one | 11 §55.1 card adapter |
| cod-08 | High | Accept | A "100%" pass over an empty set must not be possible. The eligible set is now frozen and must be nonempty; counts are printed per family; an empty set is a scoped Pending; an omitted manifest fails; a family claim needs PK-9 | 11 §54.8 G-M3-MATDB paragraph |
| cod-09 | High | Adapt | Accepted: before M4, freeze the case list, the reference direction and the precision rule; a sub-margin or wrong-direction flip earns no credit; readout at M4, disposition at M5. Not adopted: Codex's clause that an incomplete planned set makes the overall bet `Untested` with no correction. That would let BET-19 dodge its falsifier, so it stays falsifiable when ≥ 1 lane was tested. "Changes a ranking" is read as the claim's qualifying correction. The spine wording clarification is LQ-1 | 01 §3 BET-19 |
| cod-10 | High | Adapt | Accepted the separate G-SP-03b verdict and the rule that F-SPD fires only below 30. Not adopted: falsifying at < 300. Meta BET-2 and FE-03 set the falsifier at < 30 and the spine binds it (ruling 7). Readings of 30 to < 300 are recorded as neither pass nor falsification, with rate claims unclaimed. LQ-5 | 01 §3 BET-02 |
| cod-11 | High | Accept | §35.9's bound-based rule (FE-19; R2-cod_1-11) now sits in the canonical row, unresolved region included | 01 §3 BET-10 |
| cod-12 | High | Adapt | Verified: 26/40 wins is critical, α = .04035, power .94556 at .75; a uniformly small saving would pass. Adapted: the claim is "median paired tokens-to-correct"; a task wins only if its ratio is < 0.75; incorrect or unfinished attempts are bounded in the `StudyDecl`; accuracy is a separate verdict. §41.11, §66.4 and BD-204 are follow-up C9 | 01 §3 BET-11 |
| cod-13 | High | Accept | The score binds the activation mask; the end-to-end arm keeps its own record; an all-lever claim needs its own powered confirmation. R3-cc_C-06 is kept | 01 §6.2 step 7 |
| cod-14 | Med | Adapt | Kept meta BET-8's claim text (ruling 7). Added: a matched difference is sensitivity only; directional lift needs a held-out observable that beats unanchored and permuted-anchor controls; F10 stays nonblocking | 01 §3 BET-08 |
| cod-15 | Med | Accept | §12.8's parity step needs a comparator role that cannot promote the assertion. It is added to §8.3, GRD-RET-IMPORT and the `ReviewState::Quarantined` comment | 02 §8.3, §8.5, §12.2 |
| cod-16 | Med | Accept | §9.1 allows `recorded` before `available`, so the physical-period mode now tests availability, vintage and rights at the anchor. The withheld-result fixture goes into the §9.3 text and the local G-RET-02 row | 02 §9.3, §9.9 G-RET-02 |
| cod-17 | Med | Accept | Verified that C126 reads "each of" four vendor groups, ≥ 70%, HYPOTHESIS, with "commoditised" to be scored separately. Brier at .70 is .49 if 3/4 ship and .09 if 4/4 ship. A point probability is frozen before scoring | 01 §1.5; 02 §10.3 F9 |
| cod-18 | Med | Adapt | Accepted the registered families and baselines, matched losses, completeness and the exclusion of F9. The kill's subject stays "the archetype ensemble" (not "entrant"), because the kill is about FORL's world models | 02 §10.10 KILL-RET-LEDGER |
| cod-19 | Med | Adapt | Brier scores and prices are not element entries. The spine §2 wording was kept and scoped to physical quantities (flows, inventories, transfers), and decision outputs are routed to typed evidence (§7). Spine wording is LQ-2 | 01 title block, §0.4 sentence 2, GOAL-02 |
| cod-20 | Med | Accept | $40–80M is per shock, not per year (App. J.3). The TOY annual SD is now labelled an assumption. $21.0M/yr on the 70 MMbbl basis vs $21.9M at 365 days (App. J.6) | 01 §2.3 pool 9, §2.5, §2.6 |
| cod-21 | Med | Accept | Replacing only the assay leaves the price path internal (DR-08). "The numbers do not change" was wrong: the tariff replaces a number. The trace-versus-decide distinction now cites §12.2 | 02 §8.6 |
| cod-22 | Med | Accept | A one-unit change on a nonbinding limit cannot move the value. The proof now has sensitive witnesses (in a case where the leaf binds) and inert controls, consistent with G-VV-RGR-04 | 01 §0.2 item 4; §0.7 row |
| cod-23 | Med | Adapt | Accepted the numerator, denominator and interval, plus a consequence above the kill. The "fresh holdout" is defined as held-out origins the failed readout did not use, because ~10 effective years exist (§28.6) | 01 §3 BET-07 |

### R4_cc_J portions in 01/02/11

| Id | Sev. | Verdict | Reason | Sections |
|---|---|---|---|---|
| cc_J-02 | High | Adapt | Ruling 1 moves the home from §0.3.1 to §0.8 and requires the decision/why/rejected/status/applies form for all 28 ADRs. cc_J's four sampled paragraphs were used only where sources support them. Its ADR-006 "four kinds fail differently" argument and ADR-014 "mint only when acceptance differs" rule are not in R1 or the spine, so ADR-006 carries OPEN-R1-02's reason and ADR-014's *Why* is [U]. The §0.3 row and `<repo>:ADR-nnn` were applied | 01 §0.3, §0.8 |
| cc_J-06 | Med | Accept (01 portion) | The §1.7 cell now gives the reason (siblings move; a fork expands a copy and breaks the one-revision pin; why in §0.8), plus an OPEN-OWN-15 attribution note | 01 §1.7 |
| cc_J-10 | Low | Adapt (11 portion) | The why paragraph was added. Its K-layer reason was trimmed to verified facts: INV-OWN-02/FE-02 (no `Cx`) and §61.5 replay; the unverified "every cut and blend result is C0/C1" was dropped. O-nn → ORC-nn; the gate is G-VV-RG2-01 with the GATE-M1-ORACLES pointer; "ORC-18 is source-only until G-SUB-THERMO" matches §64.7 | 11 §54.7 |
| cc_J-01 | High | Consequence applied | Rulings 3 and 9: `ChannelValue` stays in K-layer `forl-gym-contract`, `KnowledgeState` lives in K0 `forl-claim` and the stamps in S0 `forl-types`. A graph assertion proves no plannermodel → truth path. This is stated in 02 §9.6 and in ADR-010's status. §24/§60 belong to R4-G2/G3 | 02 §9.6; 01 §0.8 ADR-010 |
| cc_J-03 (ruling 5, FE-26) | Med | Aligned | M4 is "dev-lane scored (`gate_eligible=false`, no leaderboard or promotion claim)"; M5 is battery-scored | 01 §1.8 row 14, §2.6 capital row and σ_b bullet, NS-11 |
| cc_J-04 (ruling 5, FE-13) | Med | Aligned | BET-14b names DC-WO and DC-DQ's CMMS requests via `cmms-req`, pointing to §46.4 as the class-list home (not §3; the OPEN-OWN-01 paragraph already names §46.4). BET-14a: only the six-month unsigned-grant condition falsifies; a G-WAR-05 Fail does not | 01 §3 BET-14a/14b |

### R4_agy_1

No proposal targets 01, 02 or 11. agy-13 cites 01's Reliability clock (6–10 yr) as the correct reference; no change
needed. agy-09 (FE-26 stale lines) targets 07 and 15 (R4-G2/G3).

## 3. Recomputations (python3; script and output in the scratchpad, results reproduced here)

| # | Check | Result |
|---|---|---|
| 1 | Floored log, true q = .01, floor .05 | E[loss] truthful 0.03991; forecast 0 → 0.02996 (improper) |
| 2 | 24 quarters, accept 18–21 hits | P(pass) at p = .65 / .80 / .90: 0.207512 / 0.696554 / 0.428270 |
| 3 | Fixed-n 95% Clopper–Pearson wholly inside [0.72, 0.88] | none passable for n < 105 (first: n = 105, k = 85); P(pass | .80) = 0.308 (n = 150), 0.612 (200), 0.856 (300), 0.919 (350, k = 269–295); P(pass | .65) ≈ 0 throughout |
| 4 | Sign test, 40 non-tied pairs, one-sided 5% | critical 26 wins; α = 0.04035; power at .75 = 0.94556 |
| 5 | C126 Brier at p = .70 | 0.49 (o = 0, three of four ship); 0.09 (o = 1) |
| 6 | Gain conversion | 200,000 × 350 = 70.0M bbl; $0.30 × 70M = $21.0M/yr; $0.30 × 200,000 × 365 = $21.9M/yr; 4 MMbbl × $10/$20 = $40/$80M per shock |
| 7 | Expected max of 50 iid N(0,1) | 2.24907; × $40M = $89.96M (TOY "≈ $90M" holds) |
| 8 | Péneloux term, propane | 3 MPa × 4.739282e-6 m³/mol = 14.2178 J/mol = 322.43 J/kg (M = 0.0440956; in the ≤ 5 MPa box) |
| 9 | BET-10 example | estimate $0.02, upper bound $0.14, m = $0.10: neither upper < m nor lower > m, so unresolved |

## 4. Cross-part follow-ups (for the lead mini-sweep)

Anchors are quoted from the part files as they stood at check time.

**Ruling 1: R1 pointers that stand in for ADR content**

| # | File | Exact anchor | Replacement | Id |
|---|---|---|---|---|
| F1 | 03_partIII_a.md §14 | `**The ADR-026 freeze test (DESIGN; R1 ADR-017; spec for G-SP-01).**` | `**The ADR-026 freeze test (DESIGN; ADR-026 under the ADR-017 registry lock, §0.8; spec for G-SP-01).**` (the 10⁵-step test is ADR-026's freeze condition; ADR-017 is only the lock) | ruling 1 |
| F2 | 06_partIII_d.md | `\| M0 \| ADR-024; R1 ADR-003; DR-14 \|` | `\| M0 \| ADR-024; ADR-003 (§0.8); DR-14 \|` | ruling 1 |
| F3 | 07_partIV.md | `B6's X0–X3 are aliases (R1 ADR-008).` | `B6's X0–X3 are aliases (ADR-008, §0.8).` | ruling 1 |
| F4 | 09_partVI.md | `Sightglass owns no domain law (layer U, R1 ADR-002).` | `Sightglass owns no domain law (layer U, ADR-002, §0.8).` | ruling 1 |
| F5 | 09_partVI.md | `\| **DESIGN** \| DR-X5-16; R1 ADR-013 \|` | `\| **DESIGN** \| DR-X5-16; ADR-013 (§0.8) \|` | ruling 1 |
| F6 | 09_partVI.md | `(R1 ADR-001 wire names)` | `(ADR-001 wire names, §0.8)` | ruling 1 |
| F7 | 09_partVI.md | ``| Seats | `forl-gym-contract` `ActorPort` (R1 ADR-010),`` | ``| Seats | `forl-gym-contract` `ActorPort` (ADR-010, §0.8),`` | ruling 1 |
| F8 | 09_partVI.md | `// R1 §3.5 family default or listed exception` | `// ADR-005 (§0.8): family default or listed exception` | ruling 1 |
| F9 | 09_partVI.md | `exit codes 0–9 (R1 §3.5)` | `exit codes 0–9 (ADR-005, §0.8; §60.9)` | ruling 1 |
| F10 | 12_partIX.md | `\| **DESIGN** \| R1 ADR-003; INT-cc2-4 \|` | `\| **DESIGN** \| ADR-003 (§0.8); INT-cc2-4 \|` | ruling 1 |
| F11 | 12_partIX.md §59.3 FD-15 | `(lead ruling; **supersedes R1 ADR-011's `7ccdef62`**)` | keep, and append `; ADR-011's status: §0.8` | ruling 1 |
| F12 | 13_partX.md §64.5 | `(oracle ids per R1 ADR-008: O-nn → ORC-nn; phasing in §64.7)` | `(oracle ids per ADR-008, §0.8: O-nn → ORC-nn; phasing in §64.7)` | ruling 1 |
| F13 | 13_partX.md §64.6 | `B7's D1..D8 are renamed PD-01..08 (R1 ADR-008).` | `B7's D1..D8 are renamed PD-01..08 (ADR-008, §0.8).` | ruling 1 |
| F14 | 13_partX.md §64.8 | `(single homes §61.5 and §62.6; R1 ADR-001)` | `(single homes §61.5 and §62.6; ADR-001, §0.8)` | ruling 1 |
| F15 | 13_partX.md §69.2 OPEN-OWN-02 / OPEN-OWN-10 | — | **already applied** by R4-G3 (`Naming rationale in ADR-001 (§0.8)`; `chemistry:ADR-010`) | cc_J-02, cc_J-13 |
| F16 | 03 §13.8; 15 App. G; 12 §60.9 INT production | — | **already point to §0.8** (cc_J-06, -12, -05 applied by R4-G2/G3) | cc_J-06/-12/-05 |
| F17 | gen_partXI/beads_a.txt (renders 14:312, 14:687, 14:1020, 14:1031) | `T Rust 10⁵-step HT/SRU/FCC C0 property test (R1 ADR-017)` and the WP-M0-04 line's `R1 ADR-017 property test` | `(ADR-026 freeze test under the ADR-017 lock, §0.8)` and `ADR-026 property test (§0.8)`; also beads_b.txt BD-282 `(R1 ADR-017, ADR-026)` → `(ADR-017 and ADR-026, §0.8)`; then regenerate 14 | ruling 1 |
| F18 | gen_partXI/tmpl.md (renders 14:20, 14:657) | `spelling as alias (R1 §3).` and `\| **DESIGN** \| R1 §3 \|` | `spelling as alias (ADR-006 and ADR-007, §0.8; §60.9).` and `\| **DESIGN** \| ADR-007 (§0.8); §60.9 \|` | ruling 1 |

**R4_cod_1 portions outside 01/02/11**

| # | File | Exact anchor | Replacement | Id |
|---|---|---|---|---|
| C1 | 13_partX.md §66.3 G-M0-FORECAST | `Zero late admissions under INV-RET-06.` | `Zero late admissions under INV-RET-06; the `Forecast` class comes from the proven commit time (the latest of ledger `recorded` and both receipts' latest issuance times), and a planted pre-start registration with one post-start receipt counts only as a `Nowcast`.` Mirror in gen BD-050 (`nowcast examples fail the count` → add the one-late-receipt case) and BD-132 (`scores use the lead class frozen at admission`) | cod-01 |
| C2 | 13_partX.md G-RET-04 register row | `M0 forecasts scored; entrant calibration curves with sample counts; every scored question has a baseline` | `M0 forecasts scored; entrant calibration curves from author fills only, with eligible, resolved, author-filled and baseline-filled counts per stratum; an all-abstain and an easy-strata-only entrant earn no author calibration against a calibrated honest control (§10.4)`; BD-265/BD-287: baseline-filled slots never enter author calibration | cod-02 |
| C3 | 13_partX.md §66.6 G-M4-CALIB-CLAIM | `80% interval coverage in [0.72, 0.88] by declared lead class, with numerator and denominator printed for each class, over ≥ 24 resolved prospective quarterly forecasts (B5)` | `a registered sequential confidence interval for 80% interval coverage lying wholly inside [0.72, 0.88], per family, version and declared lead class, with raw hits, quarter count and interval printed per scope; ≥ 24 resolved prospective quarters are the minimum look; the independent unit (or quarter-cluster method) and the operating characteristic at nominal 0.80 are declared before coverage is observed (§10.6)`; the same for BD-287 (`passes only with ≥ 24 distinct resolved prospective quarters and 80% interval coverage in [0.72, 0.88]`) and the §68 OPEN-DEL-04 row | cod-04 |
| C4 | 12_partIX.md §62.4 | `pub struct CatalogueManifest { id: Digest32, fs_rev: GitRev, packs: Vec<(PackId, ContentHash)>,` | `packs: Vec<(PackId, PackKind, ContentHash)>,` with the comment `// the (id, kind, hash) inventory PK-7/W-1 compare (§54.8); never compared with the FS seal`. BD-100/BD-327: "compare inventories and query answers; record the FS seal and catalogue digest separately" | cod-06 |
| C5 | 13_partX.md G-M3-MATDB row | `100% of redistribution-permitted `refining-v1` TSV manifests compile with the pinned `xtask matdb-pack`` | `100% of a frozen, nonempty eligible (redistribution-permitted) `refining-v1` manifest set compiles with the pinned `xtask matdb-pack``, and append `Print planned, eligible, compiled and consumer-qualified counts per family; an empty eligible set is scoped Pending, never a pass; an omitted eligible manifest fails; a family claim needs PK-9 (§54.8)`. Mirror in BD-248 | cod-08 |
| C6 | gen BD-266 (14_partXI.md WP-M4) | `At M4 run an admitted §56 oracle on a frozen pair and record ranking, margin and pin evidence.` | prepend `Before the M4 readout freeze the unit and case list, the reference direction and the precision rule; a sub-margin or wrong-direction flip earns no credit (§3).` | cod-09 |
| C7 | 13_partX.md §67.4 bet index | `\| BET-02 \| F-SPD; fork budget rule \| G-SP-03a and G-SP-03b \|` | `\| BET-02 \| below 300: rate claims unclaimed; below 30: F-SPD; fork budget rule \| G-SP-03a and G-SP-03b, separate verdicts \|` | cod-10 |
| C8 | 09_partVI.md §41.11 G-SG-03 and BET-11 rows | `tokens-to-correct −25% and accuracy within a 5-point non-inferiority margin; sign test α = 0.05 has power 0.946 at a 75% win rate (X5 §2.1)` and `cuts tokens-to-correct ≥ 25% at non-inferior accuracy` | `a task is a win only when its paired token ratio (question-first / verbs-only, with the `StudyDecl`'s bounded treatment of incorrect or unfinished attempts) is < 0.75; sign test α = 0.05 (≥ 26 of 40 wins) has power 0.946 at a 75% win rate (X5 §2.1); accuracy within a 5-point non-inferiority margin is its own verdict` and `cuts median paired tokens-to-correct ≥ 25% at non-inferior accuracy` | cod-12 |
| C9 | 13_partX.md §66.4 G-SG-03; gen BD-204 | `` `ask` stays only if it wins on tokens within a ≤ 5-point accuracy margin `` | `` a win is a paired token ratio < 0.75; `ask` stays only if it wins the sign test and meets the ≤ 5-point accuracy margin `` | cod-12 |
| C10 | gen BD-269 | `Apply G-M5-W2: on a registered fresh block compare the qualified W2 whole-company cast to integrated BL-LP at the MDE and §37.7 acceptance.` | append `The score binds the activation mask (agent or reference policy per seat and lever); the all-agent arm is its own record; an all-lever claim needs a powered confirmation under the all-agent mask (§6.2).` | cod-13 |
| C11 | 13_partX.md G-M1-ANCHOR-LIFT | `τ ≥ 0.95 with gaps inside the MDE means anchoring is diligence-only.` | append ` A matched difference is sensitivity only; directional predictive lift needs a registered held-out observable on which valid anchors beat unanchored and permuted-anchor controls (§3 BET-08).` | cod-14 |
| C12 | 13_partX.md G-RET-02 register row | `late rule edition, late assay); as-of replay bit-identical` | `late rule edition, late assay; a result recorded before a close but withheld pending QA stays out of that close and enters the first eligible anchored view after release, §9.3); as-of replay bit-identical` | cod-16 |
| C13 | 13_partX.md §67 KILL-RET-LEDGER | `after four resolved quarters, ensemble skill vs seasonal-naive ≤ 0 on every family` | `after four resolved quarters, on the pre-registered recurring families and lead classes, the archetype ensemble's mean matched loss ≥ the registered primary baseline's in every tested segment (complete set only; incomplete → pending; F9 excluded; §10.10)` | cod-18 |
| C14 | 07_partIV.md §28.6 BET-07 row; gen BD-136 | `HYPOTHESIS; falsifier < 85%; kill below 75%` and `< 85% falsifies; < 75% after the regime amendment fires KILL-MKT-01` | append `; at 75 to < 85% the regime amendment is re-tested only on held-out origins the failed readout did not use, and MX1 results for the affected families are not qualified claims meanwhile (§3)`; BD-136 prints numerator, denominator and interval | cod-23 |
| C15 | 13_partX.md §66.5 G-M2P-PARITY | `RCN0 parity with the site's own reconciliation, every delta explained` | append `; the incumbent case is a pinned parity comparator and stays quarantined (§8.3, §12.8)` | cod-15 |

Total: 31 follow-up rows. Of these, F15 and F16 are already applied, so 29 remain open.

## 5. Lead questions

- **LQ-1 (cod-09).** Spine §6 BET-19 says "falsifier: no lane changes any ranking by M5". The plan now reads
  "changes a ranking" as the claim's qualifying correction (toward the admitted oracle, > $0.25/bbl).
  - Should the spine say "no tested lane makes a qualifying correction"?
  - I rejected Codex's rule that an incomplete planned set makes the whole bet `Untested`. Confirm?
- **LQ-2 (cod-19).** Spine §2 sentence 2 says "every reported quantity decomposes into exact integer element-amount
  ledger entries". §0.4, the title block and GOAL-02 now scope this to physical quantities. Should the spine match?
- **LQ-3 (ADR-022/ADR-011).** Spine §6's ADR-022 text still uses `fmine-recon@7ccdef62` as its example pin, but FD-15
  supersedes it with `a99a6eccb5`. The register records the supersession under ADR-011. Should the spine note it?
- **LQ-4 (cod-04 / ADR-028).** Under the interval rule, a quarter-level independent unit can never pass at 24 (a CP
  interval fits the band only from n = 105). A calibrated model needs about 350 effective independent resolutions for
  OC 0.9.
  - Should the lead fix the declared unit now (e.g. family × week, with a cluster correction)?
  - Or accept that G-M4-CALIB-CLAIM may stay open through M6?
- **LQ-5 (cod-10).** BET-02 keeps meta/FE-03's falsifier (< 30) and records 30 to < 300 as neither pass nor
  falsification. Should the falsifier instead be < 300, as Codex proposed, which changes a spine-bound falsifier?
- **LQ-6 (register).** Six ADRs (003, 011, 012, 014, 015, 018) have no recorded reason in R1 or the spine; the
  reason-for-name parts of ADR-009 and ADR-024 are also [U]. Should the lead record reasons by a new ADR or an owner
  ruling, or leave them [U]?
  - ADR-014's UA-FORL-21 beside UA-FCHEM-11 has no recorded acceptance difference.

## 6. Check output

`cd planning/plan_parts && python3 assemble.py --check-only` (final run):

```text
appendix I: moved (374 lines) before Appendix J
renames: Docket→Gazette on 0 lines (12 lines kept for review); RightsSet→RightsLabel ×0
sections found 72; missing []; duplicates []; out-of-order []
appendices ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L']; missing []
parts ['# PART 0', '# PART I', '# PART II', '# PART III', '# PART IV', '# PART V', '# PART VI', '# PART VII', '# PART VIII', '# PART IX', '# PART X', '# PART XI']
total lines 20724, bytes 2114006
```

- The kept-line count rose from 10 to 12 because of the two ADR-027 register lines; both match `DOCKET_KEEP`.
- Headings in 01/02/11 are unchanged against `.bak_pre_dref/*.pre_R4`, except for the added `## 0.8`.
- No label count fell (FACT, DESIGN, HYPOTHESIS, TARGET, OPEN, TOY, [U]).

## 7. Agreement lists

- **Wholeheartedly agree:** cod-01, -02, -05, -06, -08, -11, -13, -15, -16, -17, -20, -21, -22; cc_J-06 (01 portion);
  ruling 1's register; rulings 3/9 as applied in §9.6; ruling 5's FE-26/FE-13 alignment.
- **Somewhat agree:**
  - cod-03 (kept `p_min` as a submission constraint);
  - cod-04 (the interval rule is right, but at quarter granularity it cannot pass; LQ-4);
  - cod-07 (used the existing `ForlParamUncertainty`);
  - cod-12 (the claim is restated as a median);
  - cod-14 and cod-19 (kept meta/spine wording and scoped it);
  - cod-18 (the kill's subject stays the archetype ensemble);
  - cod-23 (defined "fresh holdout");
  - cc_J-02 (ruling-1 form; drafted reasons not in the sources became [U]);
  - cc_J-10 (one unverified reason dropped).
- **Disagree:**
  - cod-09's clause that an incomplete planned set makes BET-19 `Untested` overall;
  - cod-10's move of BET-02's falsifier from < 30 to < 300 (contradicts meta BET-2/FE-03 under ruling 7).

  The rest of both proposals was adopted.
