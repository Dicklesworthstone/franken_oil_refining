# Round-4 closing sweep: worklist, lead rulings 8, 9 and 13, consistency pass

Scope: `planning/plan_parts/01`–`15` (14 regenerated only) and `gen_partXI/` data files (`gen.py` untouched).
Snapshots: `.bak_pre_dref/*.pre_R4sweep` and `.bak_pre_dref/gen_partXI.pre_R4sweep/`. Every edit went through an
anchor-count-must-be-1 helper; no anchor was edited blind. No file was deleted; `PLAN_SPINE.md` was not edited; no new
refusal code, gate id or other id was minted (a before/after id scan over 01–15 and `gen_partXI/` shows 0 new and 0
dropped ids). Every heading is unchanged and no label (FACT / DESIGN / HYPOTHESIS / TARGET / OPEN / TOY / [U]) count
fell in any file.

## 1. Worklist and verdicts

Totals: **62 items: 35 applied, 20 already done, 7 adapted, 0 rejected.**

### 1.1 R4_G1_DISPOSITION §4 (33 rows)

| # | Target | Verdict | Note |
|---|---|---|---|
| F1 | 03 §14 freeze-test heading | applied | "ADR-026 under the ADR-017 registry lock, §0.8" |
| F2 | 06 M0 row | applied | `ADR-003 (§0.8)` |
| F3 | 07 B6 aliases | applied | `(ADR-008, §0.8)` |
| F4–F9 | 09 (layer U; DR-X5-16; wire names; `ActorPort`; family default; exit codes) | applied | six pointers re-pointed to §0.8 |
| F10 | 12 `INT-cc2-4` row | applied | |
| F11 | 12 FD-15 | applied | appended `; ADR-011's status: §0.8` |
| F12–F14 | 13 §64.5, §64.6, §64.8 | applied | |
| F15 | 13 §69.2 | already done | G3 applied it |
| F16 | 03 §13.8; 15 App. G; 12 §60.9 | already done | spot-checked: all point to §0.8 |
| F17 | beads_a WP-M0-04 + c0prop title; beads_b BD-282 | applied | regenerated |
| F18 | tmpl lines 20 and 274 | applied | regenerated |
| C1 | 13 G-M0-FORECAST; BD-050; BD-132 | applied | proven-commit sentence; one-late-receipt `Nowcast` case; lead class frozen at admission |
| C2 | 13 G-RET-04; BD-265; BD-287 | adapted | applied as written, and also mirrored into **BD-299** (`retm1`), the actual G-RET-04 producer, which G1 did not name |
| C3 | 13 §66.6 G-M4-CALIB-CLAIM; BD-287; "§68 OPEN-DEL-04 row" | adapted | superseded in wording by lead ruling 13 (§2.3 below). §68 has no OPEN-DEL-04 row; applied to the §69.6 calibration row in 13 and to tmpl's §70 lines 165 and 219 instead |
| C4 | 12 §62.4 `CatalogueManifest`; BD-100; BD-327 | adapted | `PackKind` is an FS type, so the comment adds "kind converted from FS at Flange (INV-OWN-08)"; bead mirrors applied |
| C5 | 13 G-M3-MATDB; BD-248 | applied | frozen nonempty eligible set; per-family counts |
| C6 | BD-266 | applied | prepended freeze sentence |
| C7 | 13 §67.4 BET-02 row | applied | three readouts (ruling 14) |
| C8 | 09 §41.11 G-SG-03 and BET-11 rows | applied | paired ratio < 0.75; ≥ 26 of 40; accuracy its own verdict; "median paired tokens-to-correct" |
| C9 | 13 G-SG-03; BD-204 | applied | |
| C10 | BD-269 | applied | activation-mask sentence |
| C11 | 13 G-M1-ANCHOR-LIFT; BD-194 | applied | sensitivity-only sentence |
| C12 | 13 G-RET-02 | applied | also mirrored into BD-292 (`retm0`, G-RET-02's producer) |
| C13 | 13 KILL-RET-LEDGER | applied | |
| C14 | 07 §28.6 BET-07; BD-136 | applied | BD-136 also prints numerator, denominator and interval |
| C15 | 13 G-M2P-PARITY; BD-231 | applied | quarantined pinned comparator |

### 1.2 R4_G2_DISPOSITION §3 (FU-G2-01..09)

| Id | Verdict | Note |
|---|---|---|
| FU-G2-01 (BD-164 `iw06`) | already done | G3 applied; spot-checked |
| FU-G2-02 (15 App. F.3) | already done | spot-checked: margined and r = 0 residual, §37.8 carry sum |
| FU-G2-03 (12 §60.3 `forl-types`/`forl-warrant`) | already done | `ValuationPolicyRef`, `WoCriticality`, `SceFlags` present in S0 |
| FU-G2-04 (12 §60.9 `FixKind` routing) | already done | spot-checked: `registries/fix_routes.toml`, INV-SG-7 |
| FU-G2-05 (15 App. C.5 row 26) | already done | BET-14b with DC-WO and DC-DQ CMMS requests |
| FU-G2-06 (§60.3 gym-contract/observe/plannermodel; BD-144, BD-147) | adapted | G3's rows kept; ruling 9 moves `KnowledgeState` out of gym-contract to K0 `forl-claim` (§2.2) |
| FU-G2-07 (BET-14b in 01, 13, tmpl, BD-272) | already done | 01 §3, 13 G-WAR-05, tmpl M2/M5 rows, BD-272 all carry the CMMS classes |
| FU-G2-08 (01 §1.7 ADR-022 row) | already done | points to §0.8 |
| FU-G2-09 (simulation-skip guard id) | adapted | settled by ruling 8: two 405 subcases, not G-HELM-7, no new id (§2.1) |

### 1.3 R4_G3_DISPOSITION "Cross-part follow-ups" (20 rows)

| Row | Verdict | Note |
|---|---|---|
| 06 §24.5 step 2 | applied | world builder publishes the frozen DOE `PlannerDocument` (BD-149); `ConstraintPassport` from `forl-unitops`; §60.5 proves no path to `forl-truth` |
| 06 §24.4–§24.5, 08 §34.7/§35.3 home statements | adapted | written to ruling 9 instead of "gym-contract is the single home of `KnowledgeState`" |
| 06 drafter note (planner DOE) | applied | deps plan, gym-contract, opt; DOE published across the Actor seam |
| 06 §26.5 BET-06 | applied | 365 frozen cases with §61.2 validity checks; best admitted backend; 36.5 s total; invalid solves stay in the denominator; supersession sentence kept |
| 10 §49.7 corpus 5 | applied | kept the 415-layer snapshot provenance and the three layer families |
| 04 §19.10 G-EMS-03 | applied | frozen RY2023 envelope; §66.9 strata, calibration/holdout, preregistered bands; BD-332 |
| 04 §19.10 `ReportingGap` | applied | BD-304's 10⁵-step M1 fixture first, then every season |
| 08 §37.8 | already done | Verified |
| 05 §20.5, §21.9 | already done | Verified |
| 09 §44.3 `VerifiedEffect` | already done | Verified |
| 09 §41.8, §41.11 `FixKind` | already done | Verified |
| 08 §35.2–§35.3 `site: SiteId` | already done | Verified; 0 hits plan-wide |
| 07 §32.1, 08 §35.12 capital seat | already done | Verified |
| 07 drafter note (capital seat) | applied | M4 dev lane `gate_eligible=false`, M5 batteries (FE-26) |
| 01 §0.3 and §0.8 | already done | Verified |
| 09 §46.4–§46.7 | already done | Verified |
| 01 §3 BET-14b | already done | G1 applied; six-month falsifier kept |
| 03 §13.8, 01 §1.7 | already done | Verified |
| 09 §43.4 guard row | adapted | ruling 8 replaces "covered by existing G-HELM-7 and 405" (§2.1); "Exercised by BD-196" kept |
| 11 §54.7 | already done | Verified |

## 2. Lead-ruling edits

### 2.1 Ruling 8: simulation-skip guard = two subcases of 405

- 09 §43.1 Lifecycle row: the skip rule names `simulate_skipped_with_effect` and `loss_matrix_unsimulated` (lead
  ruling R4-8). The separate "(one scenario set, G-HELM-7)" clause stays as G-HELM-7's own check.
- 09 §43.3 `SimulationRecord` comment: names both 405 subcases.
- 09 §43.4 "Simulation-skip guard" row rewritten: two subcases of 405, the feasibility-witness refusal; no new code or
  gate id; G-HELM-7 keeps its own row (§66.7); "Exercised by BD-196"; response "refuse the card with 405 and the
  subcase".
- 12 §60.9 401–408 row: 405 names both subcases; "G-HELM-7 stays mining's scenario-set guard (§66.7)". A settlement
  row was added after the 702 `move_batch_over_cap` row: `Part VI §43.4 (R4)`, 405 subcases, exit 7, "no new code or
  gate id; not G-HELM-7" (no new code).
- 13 §66.4 G-SG-09: BD-196 exercises the two 405 subcases "beside G-HELM-7's own scenario-set check".
- BD-196 (beads_b): rewritten to the two subcases; `Skipped(NoExecutionEffect)` on a no-effect card passes; a missing
  feasibility witness still refuses plain 405; mismatched scenario sets still fail G-HELM-7; an honest simulated card
  passes. G-HELM-7's §66.7 row is unchanged.

### 2.2 Ruling 9: `KnowledgeState` in K0 `forl-claim`, `NoAuthorityFlags` in S0 `forl-types`

`forl-contract`'s §60.3 row already lists `types, qty, claim, rulebook`, so `Obligation.status` reaches
`KnowledgeState` through `claim` and `flags` reaches `NoAuthorityFlags` through `types`. No new edge was needed.
- **12 §60.3 crate rows.**
  - `forl-types` gains `NoAuthorityFlags`: plain data, five hard-false fields, no bool constructor, enforced by
    `forl-warrant::check()`.
  - `forl-claim` gains `ClaimState` and `KnowledgeState`, beside the stamps.
  - `forl-gym-contract` keeps `ChannelValue`, whose `KnowledgeState` is K0 `forl-claim`'s.
  - `forl-warrant`'s `check()` enforces the S0 struct.
  - `forl-contract`'s obligation status comes through `claim` and its flags through `types`. **The gym-contract and
    warrant K1→K1 edges that G3 had added to this row were removed**, because ruling 9 rules out a new K1→K1 edge
    (LQ-6).
- **06 §24.4.** The home comment now says `KnowledgeState` is in K0 `forl-claim` beside `ClaimState` and
  `ChannelValue` is in `forl-gym-contract`, citing lead rulings 3 and 9. The `ChannelValue` line comment now names
  `forl-gym-contract`. §24.5 step 2 is as in §1.3.
- **08.** The `ActorPort` comment and the §35.3 `KnowledgeState` home comment follow ruling 9.
- **07 §29.7 `Obligation`.** A comment now gives `status` from K0 `forl-claim` via `claim`, `flags` from S0
  `forl-types` (enforced by `forl-warrant::check()`) and `SeatId` from S0, and says no K1→K1 edge is needed.
- **09 line 73.** The `NoAuthorityFlags` text reads "a plain S0 `forl-types` struct that `forl-warrant::check()`
  enforces".
- **02.** The §10/§11 flags paragraph is updated, and drafter notes 5 and 7 are annotated with ruling 9. §9.6
  already matched.
- **15 glossary.** The `KnowledgeState` and `NoAuthorityFlags` entries now state their homes.
- **Beads.**
  - BD-029 owns `NoAuthorityFlags`.
  - BD-046 owns `ClaimState` and `KnowledgeState` and tests §11.1's projection.
  - BD-080's title reads "`check()` enforcing S0 `NoAuthorityFlags`".
  - BD-140 owns only `ChannelValue`.
  - BD-144's title is updated.
  - BD-138's deps go from `qty claim rulebook gymc war` to `qty claim rulebook`, and its acceptance is rewritten.
    The bead graph drops from 1053 to 1051 edges.

### 2.3 Ruling 13: calibration unit

- **02 §10.6.** The paragraph is rewritten to the fixed unit: the resolved forecast interval per (family, version,
  lead class), clustered by calendar quarter.
  - The interval is a cluster-robust sequential interval: either a cluster bootstrap over quarters, or
    n_eff = n / (1 + (m̄ − 1) ρ̂) with ρ̂ at its dev-lane upper 90% bound. The choice is frozen before any coverage
    is observed.
  - At least 24 resolved quarters are still required, and the claim passes only if the interval lies wholly inside
    [0.72, 0.88]. Otherwise it stays open, with the named uncalibrated fallback.
  - Each readout prints the hits, n, n_eff and the quarter count.
  - G1's figures are kept (69.7 / 20.8 / 42.8%; n_eff = 105; ≈ 350), with "it stays there from 346" added.
- **13 §66.6 G-M4-CALIB-CLAIM.** The predicate is rewritten to the same rule, and the §69.6 row now promotes on that
  interval.
- **01 §0.8 ADR-028.** The status now records that ruling 13 fixes the unit.
- **BD-287.** Its acceptance carries the unit, the interval choice frozen before observation, ≥ 24 quarters, the
  wholly-inside pass rule, and per-scope prints of hits, n, n_eff and quarters. It also says baseline-filled slots
  never enter author calibration.
- **tmpl §70.** Line 165 now reads "cluster-robust sequential interval … wholly inside [0.72, 0.88]". Line 219 says
  several forecasts on one quarter count once toward the span, while each resolved interval is a unit clustered by
  quarter.

### 2.4 Rulings 10–12, 14, 15 (alignment)

- **Ruling 10.**
  - 03 §13.8 now reads: "BET-19 fails (no tested lane makes a qualifying correction, toward the admitted oracle at
    > $0.25/bbl on a frozen pair, by M5)".
  - In 01's BET-19 row, the basis "wording clarification requested" becomes "spine §6 as clarified by R4 lead ruling
    10".
  - BD-266 gains the freeze sentence (C6).
  - 03:412 "a rung that changes no ranking is not admitted" is G-SP-ADMIT test 4, not BET-19, and was left.
- **Ruling 11.** 03 §13.1's "bottom-up" (Ledger-up) verdict row is scoped to physical quantities (flows, inventories, transfers):
  "decision outputs carry typed evidence instead (spine §2; R4 lead ruling 11)". No other unscoped "every reported
  quantity" remains.
- **Ruling 12.**
  - Every live pin reads `a99a6eccb5`.
  - Remaining `7ccdef62` hits are supersession provenance: 01:358, 06 §27 tables and notes, 12 FD-15, 13 OPEN-TIE-01
    and 15 App. F.
  - tmpl drafter note 11 now adds "(since corrected: L-7 pins fmine-recon@a99a6eccb5, FD-15)".
- **Ruling 14.** BET-02's three readouts are already in 01 and now in 13 §67.4 (C7).
- **Ruling 15.** Already in §0.8; no 01–15 text contradicts it.

## 3. Consistency pass (01–15)

Fixes:
1. **13 OPEN-OWN-01 (c).** The BET-14b class list now names DC-LAB, DC-SCHED, DC-WO and DC-DQ's CMMS requests.
2. **09 §46.7 BET-14b row.** "§3 is the single home" sat beside a full class list. It now reads "the bet's single
   home is §3, the class lists' is §46.4".
3. **08 drafter note 9.** "Capital seat M4, scored M5" now reads "dev-lane scored (`gate_eligible=false`),
   battery-scored M5 (FE-26)". The 07 drafter note was fixed under §1.3.
4. **04 drafter note (after §19.10).** "pinned libm" is annotated as settled: §16.9 uses `fs-math` strict `det` functions, and
   platform `libm` is banned by L-8.
5. **03 line 188.** The "R1 §3.1 grammar" pointer that stood in for ADR content now reads "ADR-006, §0.8; grammar in
   §60.9".
6. **01 ADR-010 and 02 §9.6.** The crate-graph assertion lives in §60.5 (its lint) over §60.3's graph, and both
   pointers now say so.
7. **tmpl drafter note 11.** The stale `7ccdef62` remark is annotated (ruling 12).
8. **Reflows.** Lines over-long after edits were reflowed in 01, 02, 03 (×2), 04 and 12 (C4 comment).

Checked with no fix needed:
- **No hits:** `site: SiteId`, `gap_to_edge_q05`, `RightsSet` (assemble reports ×0), Clarabel as a production
  default, 702 with exit 2, spot P\* as the default valuation, a G-WAR-05 failure that "falsifies BET-14a", and
  `KnowledgeState` homed in `forl-observe`.
- **Docket:** 0 renames outside `DOCKET_KEEP` (12 kept).
- **FE-25 1.33–3.22:** appears only in the 08 drafter note that records its correction.
- **`forl-plannermodel` → `forl-observe`:** appears only in the planted negative test and the (updated) 06 drafter
  note.
- **Remaining "R1 ADR/§" pointers:**
  - 01:1057, 06:1240 and 15:1248 are historical drafter notes.
  - 12:534 and 12:1502 are supersession provenance.
  - The R1 §4.x and §1.2 citations sit beside full local content.
- **§0.8 vs spine §6/§9:**
  - ADR-007 carries FE-06's amendment.
  - ADR-018/019/021/026/028 statuses agree with the spine apart from LQ-4.
  - ADR-022/023 and the SEV-0 wording are LQ-1 to LQ-3.

## 4. Recomputations (python3, scipy)

- **Band.** 24 independent quarters, band [0.72, 0.88]: P(pass) is 0.2075, 0.6966 and 0.4283 at true coverage 0.65,
  0.80 and 0.90.
- **Clopper–Pearson.** The first n whose 95% interval can lie inside the band is 105 (k = 85).
- **Operating characteristic at 0.80.** It first reaches 0.9 at n = 334 (0.9037) and is non-monotone after that. It
  stays ≥ 0.9 from n = 346, with 0.919 at n = 350 and 0.856 at n = 300. Ruling 13 gives ≈ 346; the plan says ≈ 350
  and "stays there from 346".
- **Design effect.** n = 288 and m̄ = 12 give n_eff = 137.1 at ρ = 0.1 and 67.0 at ρ = 0.3. This is an
  illustration, not written into the plan.
- **G-SG-03 sign test, 40 pairs.** The critical value is ≥ 26 wins, α = 0.04035, and power is 0.94556 at a 75% win
  rate. This matches "≥ 26 of 40" and "power 0.946".
- **Bead graph.** 1053 → 1051 edges, from BD-138's two dropped deps.

## 5. Lead questions

- **LQ-1.** Spine §6 ADR-022 ("Consume, never fork") does not carry `attribution = lead_default` until
  OPEN-OWN-15, which §0.8 records. Should the spine add it?
- **LQ-2.** Spine §6 ADR-023 says it "feeds Docket reporting", and spine §4's Part III row reads "§30 Docket". Under
  ADR-027 both should be Gazette.
- **LQ-3.** Spine §6 Verification says "A fooled gate is SEV-0". ADR-008 renames this to INC0, which the plan uses
  (01 drafter note 3).
- **LQ-4.** Spine ADR-028 does not carry ruling 13's fixed unit and wholly-inside interval rule. The plan's §0.8
  ADR-028, §10.6 and §66.6 now do. Should the spine match?
- **LQ-5 (formatting).**
  - Spine ADR-027 and ADR-028 sit at top-level bullets, outside the indented "Lead ADRs" sub-list where ADR-026 sits.
  - Spine ADR-026 still cites "(R1 ADR-017)", where the plan now cites ADR-026 under the ADR-017 lock (§0.8).
- **LQ-6.** Please confirm the removal of `forl-contract`'s K1→K1 edges to `forl-gym-contract` and `forl-warrant`.
  G3 had added them in §60.3 and in BD-138 (deps `gymc war`). Ruling 9 makes them unnecessary: `Obligation` reaches
  `KnowledgeState` via `claim` and `NoAuthorityFlags` via `types`. Both checks pass without them.

## 6. Check outputs (run in `planning/plan_parts` after the final regeneration)

`python3 gen_partXI/gen.py 14_partXI.md` → exit 0

```
beads 347 edges 1051 wps 47 chain 51 roots 18
lines 1707
```

`python3 assemble.py --check-only` → **exit 0**

```
renames: Docket→Gazette on 0 lines (12 lines kept for review); RightsSet→RightsLabel ×0
sections found 72; missing []; duplicates []; out-of-order []
appendices ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L']; missing []
parts ['# PART 0', '# PART I', ... '# PART XI']
total lines 20760, bytes 2125978
```

`python3 check_beads.py` → **exit 0**

```
beads 347 edges 1051 by_phase {'WK0': 41, 'M0': 80, 'M1': 139, 'M2': 22, 'M2-PILOT': 9, 'M2-PUBLIC': 7, 'M3': 18, 'M4': 16, 'M5': 8, 'M6': 7}
dups [] unknown_deps [] cycles 0 weak_acceptance []
deps_on_later_phase 0 []
```

`python3 check_gates.py` → **exit 0**

```
register gates 228 ...; aliases 30; index ids 224; beads 347; gate= keys 284
missing_producer 0 []
late_or_absent_producer 0 []
alias_and_canonical 0 []
ghost_index_ids 0 []
gate_key_not_in_index 0 []
warning_unphased_rows 0 []
warning_gate_not_named_in_producer_row 0 of 284 keys []
```

## 7. Changed lines against `*.pre_R4sweep` (`diff` added `>` / removed `<`)

| File | + | − |
|---|---|---|
| 01_part0_partI.md | 7 | 4 |
| 02_partII.md | 24 | 18 |
| 03_partIII_a.md | 7 | 6 |
| 04_partIII_b.md | 8 | 6 |
| 05_partIII_c.md | 0 | 0 |
| 06_partIII_d.md | 17 | 12 |
| 07_partIV.md | 7 | 3 |
| 08_partV.md | 7 | 5 |
| 09_partVI.md | 16 | 15 |
| 10_partVII_appI.md | 1 | 1 |
| 11_partVIII.md | 0 | 0 |
| 12_partIX.md | 13 | 9 |
| 13_partX.md | 16 | 16 |
| 14_partXI.md (regenerated) | 44 | 43 |
| 15_appendices.md | 3 | 1 |
| gen_partXI/beads_a.txt | 8 | 8 |
| gen_partXI/beads_b.txt | 12 | 12 |
| gen_partXI/beads_c.txt | 6 | 6 |
| gen_partXI/tmpl.md | 6 | 5 |
| gen_partXI/gen.py | 0 | 0 |
